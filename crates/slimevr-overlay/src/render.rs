use std::fs::File;
use std::path::Path;

use slimevr_overlay::Prompt;
use windows::Win32::Graphics::Direct2D::{Common::*, *};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, IDXGISurface};
use windows::core::{Interface, w};
use windows_numerics::Vector2;

const WIDTH: u32 = 1200;
const HEIGHT: u32 = 360;
const TEXT_WIDTH: f32 = WIDTH as f32 - 160.0;
const TEXT_HEIGHT: f32 = HEIGHT as f32 - 96.0;
const GAP: f32 = 12.0;
const TITLE_SIZE: f32 = 64.0;
const DETAIL_SIZE: f32 = 48.0;

const CANVAS: D2D1_COLOR_F = color(0x21252b, 0.94);
const PRIMARY: D2D1_COLOR_F = color(0x36d9d9, 1.0);
const INK: D2D1_COLOR_F = color(0xfff9f2, 1.0);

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
            })
        }
    }

    pub(super) fn draw(&self, prompt: &Prompt) -> Result<ID3D11Texture2D, String> {
        let text = Layout::fit(&self.write, prompt)?;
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
        // SAFETY: The target and all its brushes are local to this draw on the renderer thread.
        unsafe {
            let target = self
                .d2d
                .CreateDxgiSurfaceRenderTarget(&surface, &properties)
                .map_err(|e| format!("create Direct2D cue target: {e}"))?;
            let brush = target
                .CreateSolidColorBrush(&CANVAS, None)
                .map_err(|e| format!("create cue brush: {e}"))?;
            let top = (HEIGHT as f32 - text.height) * 0.5;
            let panel = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: 16.0,
                    top: top - 32.0,
                    right: WIDTH as f32 - 16.0,
                    bottom: HEIGHT as f32 - top + 32.0,
                },
                radiusX: 32.0,
                radiusY: 32.0,
            };
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            target.BeginDraw();
            target.Clear(None);
            target.FillRoundedRectangle(&panel, &brush);
            let mut origin = Vector2 {
                X: (WIDTH as f32 - TEXT_WIDTH) * 0.5,
                Y: top,
            };
            brush.SetColor(&PRIMARY);
            target.DrawTextLayout(origin, &text.title, &brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
            if let Some(detail) = text.detail {
                origin.Y += text.title_height + GAP;
                brush.SetColor(&INK);
                target.DrawTextLayout(origin, &detail, &brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
            }
            target
                .EndDraw(None, None)
                .map_err(|e| format!("draw Guided cue: {e}"))?;
            self.context.Flush();
        }
        Ok(texture)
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

struct Layout {
    title: IDWriteTextLayout,
    detail: Option<IDWriteTextLayout>,
    title_height: f32,
    height: f32,
}

impl Layout {
    fn fit(write: &IDWriteFactory, prompt: &Prompt) -> Result<Self, String> {
        let title = paragraph(
            write,
            &prompt.title,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            TITLE_SIZE,
        )?;
        let detail = (!prompt.detail.is_empty())
            .then(|| {
                paragraph(
                    write,
                    &prompt.detail,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DETAIL_SIZE,
                )
            })
            .transpose()?;
        for percent in (40..=100).rev().step_by(5) {
            let scale = percent as f32 / 100.0;
            let (title_width, title_height) = measure(&title, TITLE_SIZE, scale)?;
            let (width, height) = match &detail {
                Some(line) => {
                    let (width, height) = measure(line, DETAIL_SIZE, scale)?;
                    (title_width.max(width), title_height + GAP + height)
                }
                None => (title_width, title_height),
            };
            if width <= TEXT_WIDTH && height <= TEXT_HEIGHT {
                return Ok(Self {
                    title,
                    detail,
                    title_height,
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
) -> Result<IDWriteTextLayout, String> {
    let wide: Vec<_> = text.encode_utf16().collect();
    // SAFETY: DirectWrite copies the UTF-16 slice. The system collection supplies script
    // fallback, with simplified Chinese glyphs preferred for unified Han characters.
    unsafe {
        let format = write
            .CreateTextFormat(
                w!("Segoe UI"),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("zh-CN"),
            )
            .map_err(|e| format!("create cue text format: {e}"))?;
        format
            .SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)
            .map_err(|e| format!("center cue text: {e}"))?;
        format
            .SetWordWrapping(DWRITE_WORD_WRAPPING_EMERGENCY_BREAK)
            .map_err(|e| format!("wrap cue text: {e}"))?;
        write
            .CreateTextLayout(&wide, &format, TEXT_WIDTH, TEXT_HEIGHT)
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
            let layout = Layout::fit(&write, &prompt).unwrap();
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
            assert!(layout.title_height + GAP + hit.top + hit.height <= TEXT_HEIGHT);
        }
    }
}
