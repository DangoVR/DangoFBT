use std::sync::LazyLock;

use super::WorldTexture;

const INK: [u8; 3] = [8, 23, 42];
const CYAN: [u8; 3] = [110, 238, 255];
const GOLD: [u8; 3] = [255, 214, 48];
const IVORY: [u8; 3] = [255, 252, 245];

pub(super) const TAPE_LABEL_WIDTH: u32 = 224;
pub(super) const TAPE_LABEL_HEIGHT: u32 = 56;

fn image(width: u32, height: u32, pixel: impl Fn(f32, f32) -> [u8; 4]) -> WorldTexture {
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            rgba.extend(pixel(
                x as f32 + 0.5 - width as f32 * 0.5,
                y as f32 + 0.5 - height as f32 * 0.5,
            ));
        }
    }
    WorldTexture {
        width,
        height,
        rgba,
    }
}

// Signed distance in texels, with a dark rim for bright scenes.
fn outlined(distance: f32, rim: f32, color: [u8; 3]) -> [u8; 4] {
    let [r, g, b] = if distance < 0.0 { color } else { INK };
    let alpha = (rim + 0.5 - distance).clamp(0.0, 1.0);
    [r, g, b, (alpha * 255.0) as u8]
}

pub(super) static ESTIMATED: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(48, 48, |x, y| {
        outlined(x.hypot(y) - 18.0, 4.0, [255, 179, 40])
    })
});
pub(super) static MEASURED: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(48, 48, |x, y| {
        outlined(x.hypot(y) - 18.0, 4.0, [49, 240, 130])
    })
});
pub(super) static PROBE: LazyLock<WorldTexture> =
    LazyLock::new(|| image(48, 48, |x, y| outlined(x.hypot(y) - 17.0, 5.0, [255; 3])));
pub(super) static PROBE_OK: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(48, 48, |x, y| {
        outlined(x.hypot(y) - 17.0, 5.0, [66, 232, 148])
    })
});
pub(super) static PROBE_WARN: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(48, 48, |x, y| {
        outlined(x.hypot(y) - 17.0, 5.0, [255, 209, 71])
    })
});
pub(super) static PROBE_ERROR: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(48, 48, |x, y| {
        outlined(x.hypot(y) - 17.0, 5.0, [255, 107, 139])
    })
});
pub(super) static RING_TARGET: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(128, 128, |x, y| {
        outlined((x.hypot(y) - 54.0).abs() - 3.5, 2.5, CYAN)
    })
});
pub(super) static RING_OK: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(128, 128, |x, y| {
        outlined((x.hypot(y) - 54.0).abs() - 3.5, 2.5, [66, 232, 148])
    })
});
pub(super) static RING_WARN: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(128, 128, |x, y| {
        outlined((x.hypot(y) - 54.0).abs() - 3.5, 2.5, [255, 209, 71])
    })
});
pub(super) static RING_ERROR: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(128, 128, |x, y| {
        outlined((x.hypot(y) - 54.0).abs() - 3.5, 2.5, [255, 107, 139])
    })
});
pub(super) static TARGET: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(64, 64, |x, y| {
        outlined((x.hypot(y) - 26.0).abs() - 2.5, 2.0, CYAN)
    })
});
pub(super) static BINDING: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(48, 48, |x, y| {
        outlined(
            (x.abs().max(y.abs()) - 16.0).abs() - 3.0,
            2.5,
            [255, 237, 70],
        )
    })
});
pub(super) static MARK: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(64, 64, |x, y| {
        let diamond = (x.abs() + y.abs() - 24.0).abs() * std::f32::consts::FRAC_1_SQRT_2;
        outlined(diamond - 2.5, 2.0, [255, 94, 177])
    })
});
pub(super) static TAPE_ANCHOR: LazyLock<WorldTexture> = LazyLock::new(|| {
    image(64, 64, |x, y| {
        outlined((x.hypot(y) - 22.0).abs() - 3.0, 2.0, GOLD)
    })
});

const SPANS: [u32; 10] = [1, 2, 3, 4, 6, 8, 12, 16, 24, 36];
const SPAN_METERS: f32 = 0.018;
const BONE_HYSTERESIS_METERS: f32 = 0.004;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BoneStyle {
    Physical,
    Game,
    Both,
    Tape,
}

fn bones(style: BoneStyle) -> [WorldTexture; SPANS.len()] {
    SPANS.map(|span| {
        let half = (span * 8) as f32;
        image((span + 1) * 16, 16, |x, y| {
            let joint = (x.abs() - half).hypot(y) - 5.7;
            let shaft = y.abs().max(x.abs() - half) - 2.6;
            if style == BoneStyle::Tape {
                if joint <= shaft {
                    return outlined(joint, 1.5, IVORY);
                }
                return outlined(shaft, 1.5, GOLD);
            }
            if style != BoneStyle::Physical {
                let dash = ((x + half).rem_euclid(24.0) - 12.0).abs() - 6.0;
                let distance = shaft.max(dash).min(joint + 1.5);
                if style == BoneStyle::Game || distance <= 0.0 {
                    return outlined(distance, 1.0, [255, 134, 201]);
                }
            }
            if joint <= shaft {
                outlined(joint, 1.5, CYAN)
            } else {
                outlined(shaft, 1.5, [48, 170, 255])
            }
        })
    })
}

fn bucket_threshold(index: usize) -> f32 {
    (SPANS[index] + SPANS[index + 1]) as f32 * 0.5 * SPAN_METERS
}

pub(super) fn bone_index(length: f32, previous: Option<usize>) -> usize {
    const BOUNDARY_EPS: f32 = 1e-5;
    if let Some(prev) = previous.filter(|&index| index < SPANS.len()) {
        let above_lower = prev == 0
            || length >= bucket_threshold(prev - 1) - BONE_HYSTERESIS_METERS - BOUNDARY_EPS;
        let below_upper = prev + 1 == SPANS.len()
            || length <= bucket_threshold(prev) + BONE_HYSTERESIS_METERS + BOUNDARY_EPS;
        if above_lower && below_upper {
            return prev;
        }
    }
    let spans = length / SPAN_METERS;
    SPANS
        .windows(2)
        .position(|pair| spans < (pair[0] + pair[1]) as f32 * 0.5)
        .unwrap_or(SPANS.len() - 1)
}

pub(super) fn bone(
    length: f32,
    style: BoneStyle,
    previous: Option<usize>,
) -> (usize, &'static WorldTexture) {
    static PHYSICAL: LazyLock<[WorldTexture; SPANS.len()]> =
        LazyLock::new(|| bones(BoneStyle::Physical));
    static GAME: LazyLock<[WorldTexture; SPANS.len()]> = LazyLock::new(|| bones(BoneStyle::Game));
    static BOTH: LazyLock<[WorldTexture; SPANS.len()]> = LazyLock::new(|| bones(BoneStyle::Both));
    static TAPE: LazyLock<[WorldTexture; SPANS.len()]> = LazyLock::new(|| bones(BoneStyle::Tape));
    let index = bone_index(length, previous);
    let images = match style {
        BoneStyle::Physical => &PHYSICAL,
        BoneStyle::Game => &GAME,
        BoneStyle::Both => &BOTH,
        BoneStyle::Tape => &TAPE,
    };
    (index, &images[index])
}

fn glyph_5x7(ch: char) -> (usize, [u8; 7]) {
    match ch {
        '0' => (
            5,
            [
                0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
            ],
        ),
        '1' => (
            5,
            [
                0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
            ],
        ),
        '2' => (
            5,
            [
                0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
            ],
        ),
        '3' => (
            5,
            [
                0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
            ],
        ),
        '4' => (
            5,
            [
                0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
            ],
        ),
        '5' => (
            5,
            [
                0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
            ],
        ),
        '6' => (
            5,
            [
                0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110,
            ],
        ),
        '7' => (
            5,
            [
                0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
            ],
        ),
        '8' => (
            5,
            [
                0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
            ],
        ),
        '9' => (
            5,
            [
                0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
            ],
        ),
        '.' => (2, [0b00, 0b00, 0b00, 0b00, 0b00, 0b11, 0b11]),
        'c' => (
            5,
            [
                0b00000, 0b00000, 0b01110, 0b10000, 0b10000, 0b10001, 0b01110,
            ],
        ),
        'm' => (
            5,
            [
                0b00000, 0b00000, 0b11010, 0b10101, 0b10101, 0b10001, 0b10001,
            ],
        ),
        _ => (2, [0; 7]),
    }
}

static TAPE_LABEL_BG: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let w = TAPE_LABEL_WIDTH;
    let h = TAPE_LABEL_HEIGHT;
    let half_w = w as f32 * 0.5 - 2.0;
    let half_h = h as f32 * 0.5 - 2.0;
    let radius = 14.0_f32;
    image(w, h, |x, y| {
        let qx = (x.abs() - (half_w - radius)).max(0.0);
        let qy = (y.abs() - (half_h - radius)).max(0.0);
        let dist = qx.hypot(qy) - radius;
        if dist > 1.0 {
            return [0, 0, 0, 0];
        }
        let edge_alpha = (1.0 - dist).clamp(0.0, 1.0);
        if dist > -2.5 {
            [GOLD[0], GOLD[1], GOLD[2], (edge_alpha * 255.0) as u8]
        } else {
            [INK[0], INK[1], INK[2], (edge_alpha * 232.0) as u8]
        }
    })
    .rgba
});

/// Renders a high-contrast rounded pill label such as `"38.4 cm"` for the VR tape midpoint.
pub(super) fn tape_label(mm: i32) -> WorldTexture {
    let clamped = mm.clamp(0, 9999);
    let text = format!("{}.{} cm", clamped / 10, clamped % 10);
    let w = TAPE_LABEL_WIDTH;
    let h = TAPE_LABEL_HEIGHT;
    let mut tex = WorldTexture {
        width: w,
        height: h,
        rgba: TAPE_LABEL_BG.clone(),
    };

    const SCALE: usize = 4;
    const GAP: usize = 4;
    let total_px: usize = text
        .chars()
        .enumerate()
        .map(|(i, ch)| glyph_5x7(ch).0 * SCALE + if i > 0 { GAP } else { 0 })
        .sum();
    let mut cursor_x = (w as usize).saturating_sub(total_px) / 2;
    let origin_y = (h as usize).saturating_sub(7 * SCALE) / 2;

    for ch in text.chars() {
        let (cols, rows) = glyph_5x7(ch);
        let color = if ch == 'c' || ch == 'm' { GOLD } else { IVORY };
        for (ry, &bits) in rows.iter().enumerate() {
            for cx in 0..cols {
                if (bits >> (cols - 1 - cx)) & 1 == 0 {
                    continue;
                }
                let x0 = cursor_x + cx * SCALE;
                let y0 = origin_y + ry * SCALE;
                for dy in 0..SCALE {
                    let py = y0 + dy;
                    if py >= h as usize {
                        continue;
                    }
                    for dx in 0..SCALE {
                        let px = x0 + dx;
                        if px >= w as usize {
                            continue;
                        }
                        let off = (py * w as usize + px) * 4;
                        tex.rgba[off..off + 4]
                            .copy_from_slice(&[color[0], color[1], color[2], 255]);
                    }
                }
            }
        }
        cursor_x += cols * SCALE + GAP;
    }

    tex
}
