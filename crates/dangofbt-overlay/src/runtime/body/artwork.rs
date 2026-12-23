use std::sync::LazyLock;

use super::WorldTexture;

const INK: [u8; 3] = [8, 23, 42];
const CYAN: [u8; 3] = [110, 238, 255];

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

const SPANS: [u32; 10] = [1, 2, 3, 4, 6, 8, 12, 16, 24, 36];
const SPAN_METERS: f32 = 0.018;
const BONE_HYSTERESIS_METERS: f32 = 0.004;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BoneStyle {
    Physical,
    Game,
    Both,
}

fn bones(style: BoneStyle) -> [WorldTexture; SPANS.len()] {
    SPANS.map(|span| {
        let half = (span * 8) as f32;
        image((span + 1) * 16, 16, |x, y| {
            let joint = (x.abs() - half).hypot(y) - 5.7;
            let shaft = y.abs().max(x.abs() - half) - 2.6;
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
    let index = bone_index(length, previous);
    let images = match style {
        BoneStyle::Physical => &PHYSICAL,
        BoneStyle::Game => &GAME,
        BoneStyle::Both => &BOTH,
    };
    (index, &images[index])
}
