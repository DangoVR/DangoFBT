use std::fs::File;
use std::path::Path;

use dangofbt_overlay::{HeightPose, Menu, Motion, Panel};
use dangofbt_viewport::guide::GuideMotion;
use windows::Win32::Graphics::Direct2D::{Common::*, *};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, IDXGISurface};
use windows::core::{Interface, w};
use windows_numerics::Vector2;

use crate::guide::Guide;
pub(super) use crate::pointer::GUIDE_RIGHT;
use crate::pointer::{
    Cursor, FOOTER, HEADROOM, HEIGHT, TEXT_LEFT, TEXT_WIDTH, TOOL_BOTTOM, WIDTH, controls,
};

const GUIDE_CENTER_Y: f32 = 360.0;
const TITLE_SIZE: f32 = 64.0;
const DETAIL_SIZE: f32 = 48.0;
const STATUS_STRIP: [f32; 4] = [FOOTER[0], 234.0, FOOTER[2], 440.0];

const CANVAS: D2D1_COLOR_F = color(0x21252b, 0.94);
const DIVIDER: D2D1_COLOR_F = color(0xfff9f2, 0.18);
const PRIMARY: D2D1_COLOR_F = color(0x36d9d9, 1.0);
const INK: D2D1_COLOR_F = color(0xfff9f2, 1.0);
const BUTTON: D2D1_COLOR_F = color(0x39414a, 1.0);
const DARK: D2D1_COLOR_F = color(0x10191c, 1.0);

const fn color(rgb: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (rgb >> 16) as f32 / 255.0,
        g: ((rgb >> 8) & 255) as f32 / 255.0,
        b: (rgb & 255) as f32 / 255.0,
        a,
    }
}

pub(super) struct Renderer {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    d2d: ID2D1Factory,
    write: IDWriteFactory,
    frames: Vec<Surface>,
    guide: Option<Guide>,
}

struct Surface {
    target: ID2D1RenderTarget,
    brush: ID2D1SolidColorBrush,
    texture: ID3D11Texture2D,
    picture: Option<(HeightPose, ID2D1Bitmap)>,
}

enum Visual {
    Rig(GuideMotion),
    Pose {
        pose: HeightPose,
        size: D2D_SIZE_U,
        bgra: Vec<u8>,
    },
}

impl Visual {
    fn prepare(motion: Motion) -> Result<Self, String> {
        Ok(Self::Rig(match motion {
            Motion::Stand => GuideMotion::Stand,
            Motion::Step => GuideMotion::Step,
            Motion::Bend => GuideMotion::Bend,
            Motion::ReachLeft => GuideMotion::ReachLeft,
            Motion::ReachRight => GuideMotion::ReachRight,
            Motion::Heels => GuideMotion::Heels,
            Motion::Arms => GuideMotion::Arms,
            Motion::Lean => GuideMotion::Lean,
            Motion::Height(pose) => return Self::pose(pose),
        }))
    }

    fn pose(pose: HeightPose) -> Result<Self, String> {
        let bytes: &[u8] = match pose {
            HeightPose::TouchFloor => {
                include_bytes!("../../../assets/images/user-height/touch-floor.webp")
            }
            HeightPose::PointDown => {
                include_bytes!("../../../assets/images/user-height/controller-ok.webp")
            }
            HeightPose::StandTall => {
                include_bytes!("../../../assets/images/user-height/stand-still.webp")
            }
            HeightPose::LookForward => {
                include_bytes!("../../../assets/images/user-height/look-forward-ok.webp")
            }
        };
        let mut decoder =
            image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
        let (width, height) = decoder.dimensions();
        let mut bgra = vec![0; width as usize * height as usize * 4];
        decoder.read_image(&mut bgra).map_err(|e| e.to_string())?;
        for pixel in bgra.as_chunks_mut::<4>().0 {
            let [r, g, b, a] = *pixel;
            let premultiply = |c: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
            *pixel = [premultiply(b), premultiply(g), premultiply(r), a];
        }
        Ok(Self::Pose {
            pose,
            size: D2D_SIZE_U { width, height },
            bgra,
        })
    }
}

pub(super) struct Scene {
    text: Layout,
    visual: Option<Visual>,
    buttons: Vec<Label>,
    metrics: Vec<[Label; 2]>,
    primary: bool,
    hint: Option<Label>,
    canvas: D2D1_COLOR_F,
}

struct Label {
    rect: [f32; 4],
    layout: IDWriteTextLayout,
    origin: Vector2,
}

impl Label {
    fn fit(
        write: &IDWriteFactory,
        text: &str,
        rect: [f32; 4],
        (size, padding): (u32, f32),
        locale: &str,
    ) -> Result<Self, String> {
        let [left, top, right, bottom] = rect;
        let width = right - left - padding * 2.0;
        let layout = paragraph(
            write,
            text,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            size as f32,
            width,
            locale,
        )?;
        for pixels in (14..=size).rev().step_by(2) {
            let (w, h) = measure(&layout, size as f32, pixels as f32 / size as f32)?;
            if w <= width && h <= bottom - top - 14.0 {
                return Ok(Self {
                    rect,
                    layout,
                    origin: Vector2 {
                        X: left + padding,
                        Y: (top + bottom - h) * 0.5,
                    },
                });
            }
        }
        Err(format!("overlay label does not fit: {text}"))
    }
}

fn control_labels(write: &IDWriteFactory, panel: &Panel) -> Result<Vec<Label>, String> {
    let mut labels = Vec::with_capacity(panel.buttons.len() + panel.tools.len());
    for (index, (button, rect)) in controls(panel).enumerate() {
        let style = if index < panel.buttons.len() {
            (44, 16.0)
        } else {
            (34, 10.0)
        };
        labels.push(Label::fit(
            write,
            &button.label,
            rect,
            style,
            &panel.locale,
        )?);
    }
    Ok(labels)
}

fn metric_labels(
    write: &IDWriteFactory,
    menu: &Menu,
    locale: &str,
) -> Result<Vec<[Label; 2]>, String> {
    let [left, top, right, bottom] = STATUS_STRIP;
    let count = menu.metrics.len().min(3);
    let width = (right - left) / count.max(1) as f32;
    let middle = (top + bottom) * 0.5;
    let mut labels = Vec::with_capacity(count);
    for (index, metric) in menu.metrics.iter().take(count).enumerate() {
        let x = left + index as f32 * width;
        labels.push([
            Label::fit(
                write,
                &metric.label,
                [x, top + 14.0, x + width, middle],
                (34, 18.0),
                locale,
            )?,
            Label::fit(
                write,
                &metric.value,
                [x, middle, x + width, bottom - 14.0],
                (54, 18.0),
                locale,
            )?,
        ]);
    }
    Ok(labels)
}

impl Renderer {
    pub(super) fn new(adapter_index: u32) -> Result<Self, String> {
        let mut device = None;
        // SAFETY: The adapter belongs to this DXGI factory, and all COM outputs are owned here.
        unsafe {
            let factory: IDXGIFactory1 =
                CreateDXGIFactory1().map_err(|e| format!("create DXGI factory: {e}"))?;
            let adapter = factory
                .EnumAdapters(adapter_index)
                .map_err(|e| format!("open SteamVR adapter {adapter_index}: {e}"))?;
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                Default::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
            .map_err(|e| format!("create D3D11 device on adapter {adapter_index}: {e}"))?;
            let device = device.ok_or("D3D11 returned no device")?;
            Ok(Self {
                context: device
                    .GetImmediateContext()
                    .map_err(|e| format!("get D3D11 context: {e}"))?,
                device,
                d2d: D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                    .map_err(|e| format!("create Direct2D factory: {e}"))?,
                write: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                    .map_err(|e| format!("create DirectWrite factory: {e}"))?,
                frames: Vec::with_capacity(3),
                guide: None,
            })
        }
    }

    pub(super) fn prepare(&mut self, panel: &Panel) -> Result<Scene, String> {
        let text = Layout::fit(&self.write, panel)?;
        let metrics = match &panel.menu {
            Some(menu) => metric_labels(&self.write, menu, &panel.locale)?,
            None => Vec::new(),
        };
        let buttons = control_labels(&self.write, panel)?;
        let hint = (buttons.is_empty() && !panel.input_hint.is_empty())
            .then(|| {
                Label::fit(
                    &self.write,
                    &panel.input_hint,
                    FOOTER,
                    (34, 10.0),
                    &panel.locale,
                )
            })
            .transpose()?;
        let visual = panel.motion.map(Visual::prepare).transpose()?;
        if matches!(visual, Some(Visual::Rig(_))) && self.guide.is_none() {
            self.guide = Some(Guide::new(&self.device)?);
        }
        Ok(Scene {
            text,
            buttons,
            metrics,
            visual,
            primary: !panel.buttons.is_empty(),
            hint,
            canvas: D2D1_COLOR_F {
                a: CANVAS.a * (f32::from(panel.placement.bounded().opacity_percent) / 100.0),
                ..CANVAS
            },
        })
    }

    fn surface(&self) -> Result<Surface, String> {
        let texture = self.texture(
            D3D11_USAGE_DEFAULT,
            (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
            0,
        )?;
        let surface: IDXGISurface = texture
            .cast()
            .map_err(|e| format!("access cue surface: {e}"))?;
        let properties = D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        // SAFETY: Only the renderer thread uses these surfaces or their brushes.
        unsafe {
            let target = self
                .d2d
                .CreateDxgiSurfaceRenderTarget(&surface, &properties)
                .map_err(|e| format!("create Direct2D cue target: {e}"))?;
            let brush = target
                .CreateSolidColorBrush(&CANVAS, None)
                .map_err(|e| format!("create cue brush: {e}"))?;
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            Ok(Surface {
                target,
                brush,
                texture,
                picture: None,
            })
        }
    }

    pub(super) fn draw(
        &mut self,
        scene: &Scene,
        slot: usize,
        phase: f32,
        cursor: Cursor,
    ) -> Result<ID3D11Texture2D, String> {
        // Advance the ring only after OpenVR has accepted a replacement texture.
        if slot == self.frames.len() {
            self.frames.push(self.surface()?);
        }
        let Surface {
            target,
            brush,
            texture,
            picture,
        } = &mut self.frames[slot];
        let art = if let Some(Visual::Pose { pose, size, bgra }) = &scene.visual {
            // A Direct2D bitmap belongs to one target in the rotating texture ring.
            let bitmap = match picture {
                Some((cached, bitmap)) if cached == pose => &*bitmap,
                _ => {
                    let properties = D2D1_BITMAP_PROPERTIES {
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                        },
                        dpiX: 96.0,
                        dpiY: 96.0,
                    };
                    // SAFETY: The pose holds height rows of width * 4 premultiplied bytes.
                    let bitmap = unsafe {
                        target.CreateBitmap(
                            *size,
                            Some(bgra.as_ptr().cast()),
                            size.width * 4,
                            &properties,
                        )
                    }
                    .map_err(|e| format!("create height illustration: {e}"))?;
                    &picture.insert((*pose, bitmap)).1
                }
            };
            let center_x = (12.0 + GUIDE_RIGHT) * 0.5;
            let scale = ((GUIDE_RIGHT - 84.0) / size.width as f32).min(640.0 / size.height as f32);
            let w = size.width as f32 * scale * 0.5;
            let h = size.height as f32 * scale * 0.5;
            Some((
                bitmap,
                D2D_RECT_F {
                    left: center_x - w,
                    top: GUIDE_CENTER_Y - h,
                    right: center_x + w,
                    bottom: GUIDE_CENTER_Y + h,
                },
            ))
        } else {
            None
        };
        let target = &*target;
        let brush = &*brush;
        let text = &scene.text;
        let split = scene.visual.is_some();
        let top = text.top;
        let panel = if scene.buttons.is_empty()
            && scene.hint.is_none()
            && !split
            && scene.metrics.is_empty()
        {
            rounded([216.0, top - 32.0, 1384.0, top + text.height + 32.0], 32.0)
        } else {
            rounded([12.0, text.canvas_top, 1588.0, HEIGHT as f32 - 10.0], 36.0)
        };
        // SAFETY: The D2D target is idle before the guide writes the same D3D11 surface.
        unsafe {
            target.BeginDraw();
            target.Clear(None);
            brush.SetColor(&scene.canvas);
            target.FillRoundedRectangle(&panel, brush);
            if split {
                brush.SetColor(&DIVIDER);
                target.FillRectangle(
                    &D2D_RECT_F {
                        left: GUIDE_RIGHT - 1.0,
                        top: 92.0,
                        right: GUIDE_RIGHT + 1.0,
                        bottom: 628.0,
                    },
                    brush,
                );
            }
            if let Some((bitmap, bounds)) = art {
                target.DrawBitmap(
                    bitmap,
                    Some(&bounds),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            }
            let mut origin = Vector2 {
                X: if split {
                    TEXT_LEFT
                } else {
                    (WIDTH as f32 - text.width) * 0.5
                },
                Y: top,
            };
            let draw_text = |at: Vector2, layout: &IDWriteTextLayout, color: &D2D1_COLOR_F| {
                if scene.canvas.a < CANVAS.a {
                    brush.SetColor(&DARK);
                    for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] {
                        let edge = Vector2 {
                            X: at.X + dx,
                            Y: at.Y + dy,
                        };
                        target.DrawTextLayout(edge, layout, brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
                    }
                }
                brush.SetColor(color);
                target.DrawTextLayout(at, layout, brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
            };
            draw_text(origin, &text.title, &PRIMARY);
            if let Some(detail) = &text.detail {
                origin.Y += text.title_height + text.gap;
                draw_text(origin, detail, &INK);
            }
            if !scene.metrics.is_empty() {
                brush.SetColor(&DARK);
                target.FillRoundedRectangle(&rounded(STATUS_STRIP, 22.0), brush);
                for (index, [caption, value]) in scene.metrics.iter().enumerate() {
                    if index != 0 {
                        let x = caption.rect[0];
                        brush.SetColor(&DIVIDER);
                        target.FillRectangle(
                            &D2D_RECT_F {
                                left: x - 1.0,
                                top: STATUS_STRIP[1] + 36.0,
                                right: x + 1.0,
                                bottom: STATUS_STRIP[3] - 36.0,
                            },
                            brush,
                        );
                    }
                    draw_text(caption.origin, &caption.layout, &INK);
                    draw_text(value.origin, &value.layout, &PRIMARY);
                }
            }
            if let Some(hint) = &scene.hint {
                draw_text(hint.origin, &hint.layout, &INK);
            }
            for (index, label) in scene.buttons.iter().enumerate() {
                let rect @ [left, y, _, bottom] = label.rect;
                let shape = rounded(rect, 22.0);
                let hovering = cursor.hover == Some(index);
                let primary = scene.primary && index == 0;
                brush.SetColor(if hovering && cursor.pressed {
                    &INK
                } else if primary {
                    &PRIMARY
                } else {
                    &BUTTON
                });
                target.FillRoundedRectangle(&shape, brush);
                if hovering {
                    let outline = rounded([left - 7.0, y - 7.0, rect[2] + 7.0, bottom + 7.0], 28.0);
                    brush.SetColor(&INK);
                    target.DrawRoundedRectangle(&outline, brush, 5.0, None);
                }
                brush.SetColor(if primary || (hovering && cursor.pressed) {
                    &DARK
                } else {
                    &INK
                });
                target.DrawTextLayout(
                    label.origin,
                    &label.layout,
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                );
            }
            target
                .EndDraw(None, None)
                .map_err(|e| format!("draw Guided panel: {e}"))?;
        }
        if let (Some(Visual::Rig(motion)), Some(guide)) = (&scene.visual, &mut self.guide) {
            guide.draw(&self.context, texture, *motion, phase)?;
        }
        // SAFETY: Paint the ray tips last so they remain visible over the model.
        unsafe {
            if cursor.points.iter().any(Option::is_some) {
                target.BeginDraw();
                for [x, y] in cursor.points.into_iter().flatten() {
                    let tip = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: x as f32,
                            Y: y as f32,
                        },
                        radiusX: 12.0,
                        radiusY: 12.0,
                    };
                    brush.SetColor(&INK);
                    target.FillEllipse(&tip, brush);
                    brush.SetColor(&DARK);
                    target.DrawEllipse(&tip, brush, 4.0, None);
                }
                target
                    .EndDraw(None, None)
                    .map_err(|e| format!("draw controller cursor: {e}"))?;
            }
            self.context.Flush();
        }
        Ok(texture.clone())
    }

    fn texture(
        &self,
        usage: D3D11_USAGE,
        bind: u32,
        access: u32,
    ) -> Result<ID3D11Texture2D, String> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: WIDTH,
            Height: HEIGHT,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: usage,
            BindFlags: bind,
            CPUAccessFlags: access,
            MiscFlags: 0,
        };
        let mut texture = None;
        // SAFETY: The descriptor and output slot remain valid for the call.
        unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut texture)) }
            .map_err(|e| format!("create cue texture: {e}"))?;
        texture.ok_or_else(|| "D3D11 returned no cue texture".into())
    }

    pub(super) fn save_preview(&self, source: &ID3D11Texture2D, path: &Path) -> Result<(), String> {
        let staging = self.texture(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)?;
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        let mut pixels = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
        // SAFETY: Both resources have the same shape. Only the active BGRA bytes of each
        // mapped row are read, and no view into the staging texture survives Unmap.
        unsafe {
            self.context.CopyResource(&staging, source);
            self.context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .map_err(|e| format!("map cue preview: {e}"))?;
            for y in 0..HEIGHT as usize {
                let row = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
                let bytes = std::slice::from_raw_parts(row, WIDTH as usize * 4);
                for &[b, g, r, a] in bytes.as_chunks::<4>().0 {
                    let straight = |c: u8| {
                        ((u16::from(c.min(a)) * 255 + u16::from(a) / 2) / u16::from(a.max(1))) as u8
                    };
                    pixels.extend_from_slice(&[straight(r), straight(g), straight(b), a]);
                }
            }
            self.context.Unmap(&staging, 0);
        }
        let file = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
        let mut encoder = png::Encoder::new(file, WIDTH, HEIGHT);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("write PNG header: {e}"))?;
        writer
            .write_image_data(&pixels)
            .map_err(|e| format!("write PNG pixels: {e}"))?;
        writer.finish().map_err(|e| format!("finish PNG: {e}"))
    }
}

fn rounded([left, top, right, bottom]: [f32; 4], radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left,
            top,
            right,
            bottom,
        },
        radiusX: radius,
        radiusY: radius,
    }
}

struct Layout {
    title: IDWriteTextLayout,
    detail: Option<IDWriteTextLayout>,
    title_height: f32,
    gap: f32,
    width: f32,
    height: f32,
    top: f32,
    canvas_top: f32,
}

impl Layout {
    fn fit(write: &IDWriteFactory, panel: &Panel) -> Result<Self, String> {
        let prompt = &panel.prompt;
        let split = panel.motion.is_some();
        let tools = !panel.tools.is_empty();
        let footer = !panel.buttons.is_empty() || (!tools && !panel.input_hint.is_empty());
        let home = panel.menu.is_some();
        let available = if split {
            TEXT_WIDTH
        } else if home || tools {
            FOOTER[2] - FOOTER[0]
        } else {
            1104.0
        };
        let gap = if split { 24.0 } else { 12.0 };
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
        let title = paragraph(
            write,
            &prompt.title,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            TITLE_SIZE,
            available,
            &panel.locale,
        )?;
        let detail = (!prompt.detail.is_empty())
            .then(|| {
                paragraph(
                    write,
                    &prompt.detail,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DETAIL_SIZE,
                    available,
                    &panel.locale,
                )
            })
            .transpose()?;
        for percent in (40..=100).rev().step_by(5) {
            let scale = percent as f32 / 100.0;
            let (title_width, title_height) = measure(&title, TITLE_SIZE, scale)?;
            let (width, height) = match &detail {
                Some(line) => {
                    let (width, height) = measure(line, DETAIL_SIZE, scale)?;
                    (title_width.max(width), title_height + gap + height)
                }
                None => (title_width, title_height),
            };
            if width <= available && height <= end - start {
                let top = (center - height * 0.5).min(end - height);
                return Ok(Self {
                    top,
                    canvas_top: if home || split || tools {
                        10.0
                    } else {
                        (top - 36.0).min(HEADROOM as f32 + 10.0)
                    },
                    title,
                    detail,
                    title_height,
                    gap,
                    width: available,
                    height,
                });
            }
        }
        Err("Guided cue exceeds the readable text area".into())
    }
}

fn paragraph(
    write: &IDWriteFactory,
    text: &str,
    weight: DWRITE_FONT_WEIGHT,
    size: f32,
    width: f32,
    locale: &str,
) -> Result<IDWriteTextLayout, String> {
    let wide: Vec<_> = text.encode_utf16().collect();
    let locale = windows::core::HSTRING::from(match locale {
        "" | "zh-Hans" => "zh-CN",
        "zh-Hant" => "zh-TW",
        "en-x-owo" => "en",
        other => other,
    });
    // SAFETY: DirectWrite copies the text and locale before either buffer is dropped.
    unsafe {
        let format = write
            .CreateTextFormat(
                w!("Segoe UI"),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                &locale,
            )
            .map_err(|e| format!("create cue text format: {e}"))?;
        // A Hebrew or Arabic cue can start with a number or a Latin product name.
        if wide.iter().any(|unit| (0x0590..=0x06ff).contains(unit)) {
            format
                .SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT)
                .map_err(|e| format!("set cue reading direction: {e}"))?;
        }
        format
            .SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)
            .map_err(|e| format!("center cue text: {e}"))?;
        format
            .SetWordWrapping(DWRITE_WORD_WRAPPING_EMERGENCY_BREAK)
            .map_err(|e| format!("wrap cue text: {e}"))?;
        write
            .CreateTextLayout(&wide, &format, width, HEIGHT as f32)
            .map_err(|e| format!("lay out cue text: {e}"))
    }
}

fn measure(layout: &IDWriteTextLayout, size: f32, scale: f32) -> Result<(f32, f32), String> {
    let mut metrics = DWRITE_TEXT_METRICS::default();
    // SAFETY: The full range covers every UTF-16 code unit, including surrogate pairs.
    unsafe {
        if scale < 1.0 {
            layout
                .SetFontSize(
                    size * scale,
                    DWRITE_TEXT_RANGE {
                        startPosition: 0,
                        length: u32::MAX,
                    },
                )
                .map_err(|e| format!("size cue text: {e}"))?;
        }
        layout
            .GetMetrics(&mut metrics)
            .map_err(|e| format!("measure cue text: {e}"))?;
    }
    Ok((metrics.width, metrics.height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_overlay::{Button, Metric, Prompt};

    #[test]
    fn full_stop_follows_the_cue_in_reading_order() {
        use std::cmp::Ordering::{Greater, Less};

        // SAFETY: All hit-test outputs live through the DirectWrite call.
        unsafe {
            let write = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).unwrap();
            for (text, expected) in [
                ("AutoBone جاهز.", Less),
                ("3 שניות.", Less),
                ("AutoBone is ready.", Greater),
            ] {
                let layout = paragraph(
                    &write,
                    text,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DETAIL_SIZE,
                    TEXT_WIDTH,
                    "en",
                )
                .unwrap();
                let left = |position| {
                    let mut hit = DWRITE_HIT_TEST_METRICS::default();
                    let (mut x, mut y) = (0.0, 0.0);
                    layout
                        .HitTestTextPosition(position, false, &mut x, &mut y, &mut hit)
                        .unwrap();
                    hit.left
                };
                let period = text.encode_utf16().count() as u32 - 1;
                assert_eq!(left(period).partial_cmp(&left(0)), Some(expected), "{text}");
            }
        }
    }

    #[test]
    fn long_review_grows_upward_and_leaves_room_for_controller_feedback() {
        // SAFETY: DirectWrite owns the returned factory and layouts.
        let write = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }.unwrap();
        let mut panel = Panel {
            prompt: Prompt {
                title: "Calibration results".into(),
                detail: "Left foot: 24 cm\nRight foot: 25 cm\nLeft leg: 82 cm\nRight leg: 82 cm\nTorso: 53 cm\nNeck: 10 cm".into(),
            },
            ..Panel::default()
        };
        let plain = Layout::fit(&write, &panel).unwrap();
        assert!(plain.height > 282.0);
        assert!(plain.top >= 32.0 && plain.top + plain.height + 32.0 <= HEIGHT as f32);

        panel.input_hint = "Die Controller sind nicht verfügbar. Verwende die Desktop-Anwendung, um die Kalibrierung fortzusetzen.".into();
        let review = Layout::fit(&write, &panel).unwrap();
        let hint = Label::fit(&write, &panel.input_hint, FOOTER, (34, 10.0), "de").unwrap();
        assert!(review.top + review.height < hint.origin.Y);
        assert!(hint.origin.Y >= 720.0);
    }

    #[test]
    fn home_keeps_long_localized_labels_inside_the_strip_and_both_rows() {
        let button = |id: &str| Button {
            action: id.into(),
            label: "Kalibrierung der Körperproportionen wiederholen".into(),
        };
        let panel = Panel {
            prompt: Prompt {
                title: "DangoFBT".into(),
                detail: "Profil für Ganzkörpertracking mit zusätzlichen Trackern".into(),
            },
            locale: "de".into(),
            menu: Some(Menu {
                metrics: vec![
                    Metric {
                        label: "Niedrigster Akkuladestand".into(),
                        value: "Derzeit nicht verfügbar".into(),
                    };
                    3
                ],
            }),
            buttons: ["a", "b", "c"].map(button).into(),
            tools: ["d", "e", "f", "g"].map(button).into(),
            ..Panel::default()
        };
        // SAFETY: The factory owns the layouts for the duration of the test.
        let write = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }.unwrap();
        let header = Layout::fit(&write, &panel).unwrap();
        assert!(header.top + header.height < STATUS_STRIP[1]);
        let metrics = metric_labels(&write, panel.menu.as_ref().unwrap(), &panel.locale).unwrap();
        let buttons = control_labels(&write, &panel).unwrap();
        assert!(buttons[3].rect[1] > STATUS_STRIP[3]);
        assert!(buttons[3].rect[3] < buttons[0].rect[1]);
        for label in metrics.iter().flatten().chain(&buttons) {
            let [left, top, right, bottom] = label.rect;
            let (w, h) = measure(&label.layout, TITLE_SIZE, 1.0).unwrap();
            assert!(label.origin.X >= left && label.origin.X + w <= right);
            assert!(label.origin.Y >= top && label.origin.Y + h <= bottom);
        }
    }

    #[test]
    fn wrapped_instruction_keeps_its_last_character_inside_the_panel() {
        let prompt = Prompt {
            title: "保持站立，双脚与肩同宽".into(),
            detail: "Keep your head level and take one step forward. 等待倒计时结束后再移动。"
                .repeat(3),
        };
        let last = prompt.detail.encode_utf16().count() as u32 - 1;
        // SAFETY: Only DirectWrite is used. All hit-test outputs live through the call.
        unsafe {
            let write = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).unwrap();
            let panel = Panel {
                prompt,
                motion: Some(Motion::Step),
                buttons: vec![Button {
                    action: "cancel".into(),
                    label: "Cancel".into(),
                }],
                tools: ["retry", "repeat", "replay", "settings"]
                    .map(|action| Button {
                        action: action.into(),
                        label: "Fehlende Körperteile erneut vermessen".into(),
                    })
                    .into(),
                ..Panel::default()
            };
            let layout = Layout::fit(&write, &panel).unwrap();
            assert!(layout.top >= TOOL_BOTTOM);
            let labels = control_labels(&write, &panel).unwrap();
            for (button, label) in panel.controls().zip(&labels).skip(1) {
                let rect = label.rect;
                let mut hit = DWRITE_HIT_TEST_METRICS::default();
                let (mut x, mut y) = (0.0, 0.0);
                label
                    .layout
                    .HitTestTextPosition(
                        button.label.encode_utf16().count() as u32 - 1,
                        false,
                        &mut x,
                        &mut y,
                        &mut hit,
                    )
                    .unwrap();
                assert!(!hit.isTrimmed.as_bool());
                assert!(label.origin.X + hit.left + hit.width <= rect[2]);
                assert!(label.origin.Y + hit.top + hit.height <= rect[3]);
            }
            let mut hit = DWRITE_HIT_TEST_METRICS::default();
            let (mut x, mut y) = (0.0, 0.0);
            layout
                .detail
                .unwrap()
                .HitTestTextPosition(last, false, &mut x, &mut y, &mut hit)
                .unwrap();
            assert!(!hit.isTrimmed.as_bool());
            assert!(hit.top > 0.0);
            assert!(hit.left + hit.width <= TEXT_WIDTH);
            assert!(
                layout.top + layout.title_height + layout.gap + hit.top + hit.height <= FOOTER[1]
            );
        }
    }
}
