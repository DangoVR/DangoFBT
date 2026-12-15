use super::*;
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
            Width: 400,
            Height: 400,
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
        let mut silhouette = |phase| -> Result<Vec<(usize, usize)>, String> {
            context.ClearRenderTargetView(&view, &[1.0, 0.0, 0.0, 1.0]);
            guide.draw(&context, &target, Motion::Bend, phase)?;
            context.CopyResource(&staging, &target);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .unwrap();
            let mut pixels = Vec::new();
            for y in 0..400 {
                let row = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
                for x in 0..400 {
                    if *row.add(4 * x).cast::<[u8; 4]>() != [0, 0, 255, 255] {
                        pixels.push((x, y));
                    }
                }
            }
            context.Unmap(&staging, 0);
            assert!(
                pixels
                    .iter()
                    .all(|(x, y)| (24..384).contains(x) && (18..378).contains(y))
            );
            assert!(pixels.len() > 1000, "the body must be visible");
            Ok(pixels)
        };
        let standing = silhouette(0.0)?;
        assert_ne!(standing, silhouette(0.5)?);
        assert_eq!(standing, silhouette(1.0)?);
    }
    Ok(())
}
