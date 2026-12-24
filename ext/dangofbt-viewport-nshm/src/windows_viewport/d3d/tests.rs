use super::*;
use crate::viewport_scene::Scene;
use crate::viewport_scene::tests::{assert_front_overview, game_config, knee_edits};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;

fn pixels(renderer: &Renderer, texture: &ID3D11Texture2D) -> Result<Vec<[u8; 4]>> {
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    let context = &renderer.immediate;
    // SAFETY: The staging texture has the resolved image's dimensions and format. Copying
    // rows before unmapping excludes padding and keeps all access inside the map's lifetime.
    unsafe {
        texture.GetDesc(&mut desc);
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let copy = create(|out| {
            renderer
                .shared
                .device
                .CreateTexture2D(&desc, None, Some(out))
        })?;
        context.CopyResource(&copy, texture);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        context.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
        let mut result = Vec::with_capacity((desc.Width * desc.Height) as usize);
        for y in 0..desc.Height {
            let row = map.pData.byte_add((y * map.RowPitch) as usize);
            result.extend_from_slice(std::slice::from_raw_parts(row.cast(), desc.Width as usize));
        }
        context.Unmap(&copy, 0);
        Ok(result)
    }
}

#[test]
fn warp_draws_mesh_grid_lines_and_tracker_when_reusing_a_view() -> Result<()> {
    // SAFETY: WARP supplies the adapter and feature levels, and fills the device out pointer.
    let device = unsafe {
        create(|out| {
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
        })?
    };
    let mut renderer = Renderer::new(&device).expect("create preview");
    let mut buffers = SceneBuffers::new(renderer.geometry());
    let mut scene = Scene::default();
    let mut draw = |config: &str, width| -> Result<Vec<[u8; 4]>> {
        scene.configure(config);
        let target = ViewportTargetSpec {
            width,
            height: 320,
            scale_factor: 1.0,
        };
        if scene.game_overlay().next().is_some() {
            scene.prepare_draw(std::time::Instant::now(), target);
        }
        let camera = scene.camera();
        let (projection, floor) = if let Some(imu) = scene.imu() {
            (
                buffers.imu(renderer.geometry(), &imu, imu.model_kind, camera, target),
                Floor::Imu,
            )
        } else {
            buffers.set_joint_accent(scene.joint_accent());
            buffers.skeleton(
                renderer.geometry(),
                scene.pose(),
                scene.height(),
                scene.style(),
                camera.position(),
            );
            for overlay in scene.game_overlay() {
                buffers.game_overlay(overlay, camera, target);
            }
            (
                camera.view_projection_matrix(width as f32 / 320.0),
                Floor::Radial([0.0, 0.0]),
            )
        };
        let texture = renderer.render(target, &buffers, projection, floor)?;
        pixels(&renderer, &texture)
    };
    let body = draw(r#"{"scene":"skeleton"}"#, 240)?;
    assert!(body.iter().any(|p| p[3] == 255 && p[..3] != [0; 3]));
    assert!(
        body.as_chunks::<240>().0[160..]
            .iter()
            .any(|row| row[..80].iter().any(|p| (1..255).contains(&p[3]))),
        "missing radial grid"
    );
    assert!(
        body.iter()
            .all(|p| p[..3].iter().all(|&v| v <= p[3].saturating_add(1)))
    );
    let lines = draw(r#"{"scene":"skeleton","styleMode":"lines"}"#, 240)?;
    assert!(
        lines
            .iter()
            .any(|p| p[3] == 255 && p[0].abs_diff(p[2]) > 20)
    );
    let mut config = game_config("Hip", "front", true);
    config["gamePoint"]["points"][0] = serde_json::json!({"up": 6, "forward": -8});
    let game = draw(&config.to_string(), 320)?;
    let [b, g, r, _] = game[160 * 320 + 167];
    assert!(r < 110 && g > 190 && b > 220, "missing original ring");
    for y in [138, 117] {
        let [b, g, r, _] = game[y * 320 + 160];
        assert!(r > 220 && g > 175 && b < 110, "missing connector or dot");
    }
    let imu = draw(r#"{"scene":"imu","imuModel":"Hid"}"#, 320)?;
    assert!(imu.iter().filter(|p| p[3] == 255).count() > 100);
    assert_eq!(draw(r#"{"scene":"skeleton"}"#, 240)?, body);
    let mut config = game_config("RightUpperLeg", "lift", true);
    config["gamePoint"]["kneeShiftCm"] = 5.into();
    let lift = draw(&config.to_string(), 320)?;
    assert!(
        lift.iter()
            .filter(|&&[b, g, r, _]| r > 230 && g < 150 && b > 165)
            .count()
            > 240,
        "missing game leg"
    );
    let mut config = knee_edits();
    config["gamePoint"]["bone"] = "Hip".into();
    let overview = draw(&config.to_string(), 320)?;
    assert_front_overview(&scene, |i| {
        let [b, g, r, _] = overview[i];
        [r, g, b]
    });
    Ok(())
}
