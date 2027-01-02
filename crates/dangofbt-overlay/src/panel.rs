use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use nsh_overlay::Surface;
use nsh_overlay::engine::{Bundle, ColorScheme, EngineConfig, HostChannel, JsonValue, Locale};
use tiny_skia::PixmapRef;

use crate::demonstration::{self, Guide};
use crate::steamvr::{HEIGHT, WIDTH};
use crate::{Motion, Panel};

pub(super) struct PanelView {
    pub surface: Surface,
    host: HostChannel,
    pub guide: Guide,
    pressed: mpsc::Receiver<String>,
}

impl PanelView {
    pub(crate) fn open(locale: &str) -> Result<Self, String> {
        let dir = crate::steamvr::resources()?;
        let path = dir.join("overlay.js");
        let source =
            std::fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        #[cfg(windows)]
        {
            let (ttf, woff2) = if locale == "zh-Hans" {
                let font = dir.join("nsh/assets/assets/fonts/NotoSansSC-UI[wght].ttf");
                if font.try_exists().map_err(|e| e.to_string())? {
                    (Some(font), None)
                } else {
                    (None, Some(font.with_extension("woff2")))
                }
            } else {
                (None, None)
            };
            let view = Self::new(source, locale, ttf.as_deref().as_slice())?;
            if let Some(font) = woff2
                && font.try_exists().map_err(|e| e.to_string())?
            {
                view.surface
                    .register_font(std::fs::read(font).map_err(|e| e.to_string())?);
            }
            Ok(view)
        }
        #[cfg(target_os = "linux")]
        {
            let fonts = dir.join("overlay-fonts");
            let mut paths = Vec::new();
            if fonts.try_exists().map_err(|e| e.to_string())? {
                for entry in std::fs::read_dir(fonts).map_err(|e| e.to_string())? {
                    let font = entry.map_err(|e| e.to_string())?.path();
                    if font.extension().is_some_and(|ext| ext == "ttf") {
                        paths.push(font);
                    }
                }
            }
            let files: Vec<_> = paths.iter().map(|path| path.as_path()).collect();
            Self::new(source, locale, &files)
        }
    }

    fn new(source: String, locale: &str, fonts: &[&Path]) -> Result<Self, String> {
        let bundle =
            Bundle::source(source).with_capabilities_json(Some(r#"{"host":["press"]}"#))?;
        let mut config = EngineConfig::new(bundle);
        config.environment.pixel_ratio = 2.0;
        config.environment.color_scheme = ColorScheme::Dark;
        config.environment.locale = Locale::parse(locale).unwrap_or(Locale::EN_US);
        let (send, pressed) = mpsc::channel();
        let host = config.host.clone();
        host.handle("press", move |mut call| {
            if let JsonValue::String(action) = call.take_data() {
                let _ = send.send(action);
            }
        });
        let mut registry = nsh_base::registry_of([nsh_base::parts::core as nsh_base::parts::Part]);
        let guide = Guide::install(&mut registry);
        config.ui_sets.push(registry);
        let mut surface = Surface::with_font_files(config, [WIDTH, HEIGHT], fonts)?;
        surface.set_image_loader(demonstration::image);
        Ok(Self {
            surface,
            host,
            guide,
            pressed,
        })
    }

    pub(crate) fn update(&self, panel: &Panel) -> Result<(), String> {
        #[derive(serde::Serialize)]
        struct PanelPayload<'a> {
            surface: crate::Surface,
            prompt: &'a crate::Prompt,
            motion: Option<Motion>,
            buttons: &'a [crate::Button],
            tools: &'a [crate::Button],
            placement: crate::Placement,
            input_hint: &'a str,
        }
        let payload = PanelPayload {
            surface: panel.surface,
            prompt: &panel.prompt,
            motion: panel.motion,
            buttons: &panel.buttons,
            tools: &panel.tools,
            placement: panel.placement,
            input_hint: &panel.input_hint,
        };
        self.host.send(
            "panel",
            serde_json::to_value(payload).map_err(|e| e.to_string())?,
        )?;
        if matches!(panel.motion, None | Some(Motion::Height(_))) {
            let _ = self.guide.set(None, None)?;
        }
        Ok(())
    }

    pub(crate) fn discard_input(&mut self) {
        self.surface.cancel_input();
        self.pressed.try_iter().for_each(drop);
    }

    // A view sends only a button ID. The Rust host supplies the attempt and revision.
    pub(crate) fn selection(&self, panel: &Panel) -> Option<String> {
        self.pressed
            .try_iter()
            .find(|id| panel.controls().any(|button| button.action == *id))
    }

    pub(crate) fn preview(&mut self, panel: &Panel, path: &Path) -> Result<(), String> {
        self.update(panel)?;
        let _ = self.guide.set(panel.motion, None)?;
        let pixels = self.surface.snapshot(Duration::from_secs(15))?;
        let _ = self.guide.set(panel.motion, None)?;
        PixmapRef::from_bytes(pixels, WIDTH, HEIGHT)
            .expect("fixed size panel")
            .save_png(path)
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
pub(crate) mod tests;
