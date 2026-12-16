use super::*;
use crate::pointer::{HEIGHT, WIDTH};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;

#[test]
fn animated_body_preserves_the_panel_and_reuses_depth() -> Result<(), String> {
    // SAFETY: WARP owns all resources. The matching staging texture stays mapped only while
    // reading its active pixels, using the runtime's row pitch rather than assuming packed rows.
    unsafe {
        let device = create("WARP device", |out| {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_WARP,
                Default::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(out),
                None,
                None,
            )
        })?;
        let context = device.GetImmediateContext().unwrap();
        let mut guide = Guide::new(&device)?;
        let mut desc = D3D11_TEXTURE2D_DESC {
            Width: WIDTH,
            Height: HEIGHT,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            ..Default::default()
        };
        let target = create("test panel", |out| {
            device.CreateTexture2D(&desc, None, Some(out))
        })?;
        let view = create("test view", |out| {
            device.CreateRenderTargetView(&target, None, Some(out))
        })?;
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let staging = create("test readback", |out| {
            device.CreateTexture2D(&desc, None, Some(out))
        })?;
        let mut silhouette = |motion, phase| -> Result<_, String> {
            context.ClearRenderTargetView(&view, &[1.0, 0.0, 0.0, 1.0]);
            guide.draw(&context, &target, motion, phase)?;
            context.CopyResource(&staging, &target);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .unwrap();
            let mut spans = [None; HEIGHT as usize];
            let mut coverage = 0;
            for (y, span) in spans.iter_mut().enumerate() {
                let row = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
                let pixels = std::slice::from_raw_parts(row.cast::<[u8; 4]>(), WIDTH as usize);
                for (x, pixel) in pixels.iter().enumerate() {
                    if *pixel != [0, 0, 255, 255] {
                        span.get_or_insert((x, x)).1 = x;
                        coverage += 1;
                    }
                }
            }
            context.Unmap(&staging, 0);
            assert!(coverage > 4000, "{motion:?} at {phase} barely visible");
            for (y, span) in spans.iter().enumerate() {
                if let Some((left, right)) = *span {
                    assert!(
                        left >= 12
                            && right < crate::render::GUIDE_RIGHT as usize - 10
                            && (10..712).contains(&y),
                        "{motion:?} at {phase} crossed the guide at row {y}, x={left}..={right}"
                    );
                }
            }
            let top = spans
                .iter()
                .position(Option::is_some)
                .expect("visible body");
            let bottom = spans.iter().rposition(Option::is_some).unwrap();
            Ok((bottom - top + 1, spans))
        };
        let standing = silhouette(Motion::Stand, 0.0)?;
        assert!((540..=620).contains(&standing.0), "height {}", standing.0);
        assert!(
            standing
                .1
                .iter()
                .flatten()
                .any(|&(left, right)| left <= 278 && right >= 278),
            "standing silhouette misses the center of the preview"
        );
        assert_eq!(standing, silhouette(Motion::Bend, 0.0)?);
        assert!(silhouette(Motion::Bend, 0.5)?.0 < standing.0);
        assert_eq!(standing, silhouette(Motion::Bend, 1.0)?);
        for phase in [0.0, 0.29, 0.5, 0.71, 1.0] {
            silhouette(Motion::Step, phase)?;
        }
        for motion in [
            Motion::Heels,
            Motion::Arms,
            Motion::Lean,
            Motion::ReachLeft,
            Motion::ReachRight,
        ] {
            silhouette(motion, 0.25)?;
            silhouette(motion, 0.5)?;
        }
    }
    Ok(())
}
