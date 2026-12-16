use std::ffi::{CString, c_int, c_void};
use std::os::unix::ffi::OsStrExt;

use dangofbt_overlay::{Menu, Panel};
use pangocairo::{cairo, functions, pango};

use super::{
    Context, DARK, DrawResult, FOOTER, HEIGHT, INK, PRIMARY, STATUS_STRIP, WIDTH, color, divider,
    rounded,
};
use crate::pointer::{HEADROOM, TEXT_LEFT, TEXT_WIDTH, TOOL_BOTTOM};

#[link(name = "fontconfig")]
unsafe extern "C" {
    fn FcConfigAppFontAddDir(config: *mut c_void, dir: *const u8) -> c_int;
}

pub(super) fn register_fonts() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Cannot locate overlay: {e}"))?;
    let fonts = exe.with_file_name("overlay-fonts");
    if !fonts
        .try_exists()
        .map_err(|e| format!("{}: {e}", fonts.display()))?
    {
        return Ok(());
    }

    let dir = CString::new(fonts.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
    // SAFETY: null selects the current config, and dir stays NUL-terminated through the call.
    if unsafe { FcConfigAppFontAddDir(std::ptr::null_mut(), dir.as_ptr().cast()) } == 0 {
        return Err(format!("Fontconfig could not load {}", fonts.display()));
    }
    Ok(())
}

pub(super) fn paragraph(cr: &Context, text: &str, width: f32, locale: &str) -> pango::Layout {
    let context = functions::create_context(cr);
    let language = match locale {
        "" | "zh-Hans" => "zh-CN",
        "zh-Hant" => "zh-TW",
        "en-x-owo" => "en",
        other => other,
    };
    context.set_language(Some(&pango::Language::from_string(language)));
    // A Latin product name can precede the first Arabic or Hebrew word.
    let rtl = text
        .chars()
        .any(|ch| matches!(ch, '\u{0590}'..='\u{06ff}' | '\u{200f}'));
    if rtl {
        context.set_base_dir(pango::Direction::Rtl);
    }
    let layout = pango::Layout::new(&context);
    layout.set_auto_dir(!rtl);
    layout.set_text(text);
    layout.set_width((width * pango::SCALE as f32) as i32);
    layout.set_alignment(pango::Alignment::Center);
    layout.set_wrap(pango::WrapMode::WordChar);
    layout
}

fn measure(layout: &pango::Layout, size: f32, weight: pango::Weight) -> (f32, f32) {
    let mut font = pango::FontDescription::new();
    font.set_family("Sans");
    font.set_weight(weight);
    font.set_absolute_size(f64::from(size) * f64::from(pango::SCALE));
    layout.set_font_description(Some(&font));
    let (w, h) = layout.pixel_size();
    (w as f32, h as f32)
}

fn draw(
    cr: &Context,
    layout: &pango::Layout,
    [x, y]: [f32; 2],
    ink: u32,
    outline: bool,
) -> Result<(), cairo::Error> {
    if outline {
        cr.move_to(f64::from(x), f64::from(y));
        functions::layout_path(cr, layout);
        color(cr, DARK, 1.0);
        cr.set_line_width(3.0);
        cr.set_line_join(cairo::LineJoin::Round);
        cr.stroke()?;
    }
    cr.move_to(f64::from(x), f64::from(y));
    color(cr, ink, 1.0);
    functions::show_layout(cr, layout);
    cr.status()
}

pub(super) struct Label {
    pub(super) rect: [f32; 4],
    layout: pango::Layout,
    origin: [f32; 2],
}

impl Label {
    pub(super) fn fit(
        cr: &Context,
        text: &str,
        rect: [f32; 4],
        (size, padding): (u32, f32),
        locale: &str,
    ) -> DrawResult<Self> {
        let [left, top, right, bottom] = rect;
        let width = right - left - 2.0 * padding;
        let layout = paragraph(cr, text, width, locale);
        for pixels in (14..=size).rev().step_by(2) {
            let (w, h) = measure(&layout, pixels as f32, pango::Weight::Semibold);
            if w <= width && h <= bottom - top - 14.0 {
                return Ok(Self {
                    rect,
                    layout,
                    origin: [left + padding, (top + bottom - h) * 0.5],
                });
            }
        }
        Err(format!("overlay label does not fit: {text}").into())
    }

    pub(super) fn draw(&self, cr: &Context, ink: u32, outline: bool) -> Result<(), cairo::Error> {
        draw(cr, &self.layout, self.origin, ink, outline)
    }
}

pub(super) fn metrics(cr: &Context, menu: &Menu, locale: &str) -> DrawResult<()> {
    let count = menu.metrics.len().min(3);
    if count == 0 {
        return Ok(());
    }
    let [left, top, right, bottom] = STATUS_STRIP;
    let width = (right - left) / count as f32;
    let mid = (top + bottom) * 0.5;
    rounded(cr, STATUS_STRIP, 22.0);
    color(cr, DARK, 1.0);
    cr.fill()?;
    for (i, metric) in menu.metrics.iter().take(count).enumerate() {
        let x = left + i as f32 * width;
        if i > 0 {
            divider(cr, x, top + 36.0, bottom - 36.0)?;
        }
        for (text, y, end, size, ink) in [
            (&metric.label, top + 14.0, mid, 34, INK),
            (&metric.value, mid, bottom - 14.0, 54, PRIMARY),
        ] {
            Label::fit(cr, text, [x, y, x + width, end], (size, 18.0), locale)?
                .draw(cr, ink, false)?;
        }
    }
    Ok(())
}

pub(super) fn prompt(cr: &Context, panel: &Panel) -> DrawResult<()> {
    let home = panel.menu.is_some();
    let tools = !panel.tools.is_empty();
    let split = panel.motion.is_some();
    let footer = !panel.buttons.is_empty() || (!tools && !panel.input_hint.is_empty());
    let width = if split {
        TEXT_WIDTH
    } else if home || tools {
        FOOTER[2] - FOOTER[0]
    } else {
        1104.0
    };
    let start = if home {
        30.0
    } else if tools {
        TOOL_BOTTOM + 32.0
    } else if split {
        68.0
    } else {
        48.0
    };
    let end = if home {
        STATUS_STRIP[1] - 20.0
    } else if split && !tools {
        652.0
    } else if footer {
        FOOTER[1] - 36.0
    } else {
        HEIGHT as f32 - 48.0
    };
    let center = if home || tools || split {
        (start + end) * 0.5
    } else {
        HEADROOM as f32 + if footer { 185.0 } else { 250.0 }
    };
    let gap = if split { 24.0 } else { 12.0 };
    let title = paragraph(cr, &panel.prompt.title, width, &panel.locale);
    let detail = (!panel.prompt.detail.is_empty())
        .then(|| paragraph(cr, &panel.prompt.detail, width, &panel.locale));
    for percent in (40..=100).rev().step_by(5) {
        let scale = percent as f32 / 100.0;
        let (tw, th) = measure(&title, 64.0 * scale, pango::Weight::Semibold);
        let (w, h) = match &detail {
            Some(line) => {
                let (w, h) = measure(line, 48.0 * scale, pango::Weight::Normal);
                (tw.max(w), th + gap + h)
            }
            None => (tw, th),
        };
        if w > width || h > end - start {
            continue;
        }
        let top = (center - h * 0.5).min(end - h);
        if !home && !tools && !split && !footer {
            rounded(cr, [216.0, top - 32.0, 1384.0, top + h + 32.0], 32.0);
        } else {
            let y = if home || tools || split {
                10.0
            } else {
                (top - 36.0).min(HEADROOM as f32 + 10.0)
            };
            rounded(cr, [12.0, y, 1588.0, HEIGHT as f32 - 10.0], 36.0);
        }
        let opacity = panel.placement.bounded().opacity_percent;
        color(cr, 0x21252b, 0.94 * f64::from(opacity) / 100.0);
        cr.fill()?;
        let x = if split {
            TEXT_LEFT
        } else {
            (WIDTH as f32 - width) * 0.5
        };
        draw(cr, &title, [x, top], PRIMARY, opacity < 100)?;
        if let Some(line) = &detail {
            draw(cr, line, [x, top + th + gap], INK, opacity < 100)?;
        }
        return Ok(());
    }
    Err("Guided cue exceeds the readable text area".into())
}
