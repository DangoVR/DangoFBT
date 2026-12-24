use openvr_overlay::{Application, Config, DashboardConfig, Geometry, InputConfig, Overlay};

use crate::Placement;

pub(super) const WIDTH: u32 = 1600;
pub(super) const HEIGHT: u32 = 860;
pub(super) const HEADROOM: u32 = 360;

pub(super) fn geometry(centered: bool, placement: Placement) -> Geometry {
    let placement = placement.bounded();
    let width = 1.133_333 * (f32::from(placement.width_percent) / 100.0);
    // The transparent headroom is outside the cue. Pinned surfaces share one origin.
    let center_y = 0.5 * width * HEADROOM as f32 / WIDTH as f32;
    let cue_y = if centered || placement.pinned {
        center_y
    } else {
        center_y - 0.30
    };
    Geometry {
        width,
        height: width * HEIGHT as f32 / WIDTH as f32,
        y: cue_y + f32::from(placement.height_cm) / 100.0,
        z: -f32::from(placement.distance_cm) / 100.0,
    }
}

pub(super) fn resources() -> Result<std::path::PathBuf, String> {
    if let Some(dir) = std::env::var_os("DANGOFBT_OVERLAY_RESOURCES") {
        return Ok(dir.into());
    }
    let mut path = std::env::current_exe().map_err(|e| e.to_string())?;
    path.pop();
    Ok(path)
}

pub(super) fn connect(
    application: Application,
    centered: bool,
    placement: Placement,
    dashboard: bool,
) -> Result<Option<Overlay>, String> {
    let resources = resources()?;
    let manifest = resources.join("dashboard.vrmanifest");
    let icon = resources.join("dango-dashboard.png");
    let actions = resources.join("input/actions.json");
    let config = Config {
        key: if dashboard {
            c"dev.dangofbt.guided"
        } else {
            c"dev.dangofbt.preview"
        },
        name: c"DangoFBT Guided",
        pixels: [WIDTH, HEIGHT],
        dashboard: dashboard.then_some(DashboardConfig {
            key: c"dev.dangovr.dangofbt.dashboard",
            name: c"DangoFBT",
            manifest: &manifest,
            icon: &icon,
        }),
        input: Some(
            InputConfig::new(
                &actions,
                c"/actions/guided",
                c"/actions/guided/in/aim",
                c"/actions/guided/in/click",
            )
            .with_haptic(c"/actions/guided/out/haptic")
            .with_scroll(c"/actions/guided/in/scroll"),
        ),
    };
    let geometry = geometry(centered, placement);
    match application {
        Application::Background => {
            Overlay::connect_as(application, config, geometry, placement.pinned)
        }
        Application::Overlay => Overlay::connect(config, geometry, placement.pinned).map(Some),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, Panel};
    use openvr_overlay::Hit;

    // Facing world -X with a translated tracking origin.
    const HEAD: [[f32; 4]; 3] = [
        [0.0, 0.0, 1.0, 2.0],
        [0.0, 1.0, 0.0, 1.6],
        [-1.0, 0.0, 0.0, 3.0],
    ];

    #[test]
    #[ignore = "requires the NSH CLI to build the panel"]
    fn centered_panel_tracks_the_gaze_axis_and_trigger() {
        let panel = geometry(true, Placement::default());
        let [u, v] = panel.project(&HEAD, &HEAD).unwrap();
        assert!((u - 0.5).abs() < 0.001);
        assert!((v * HEIGHT as f32 - (HEADROOM + 250) as f32).abs() < 0.5);
        let mut tip = HEAD;
        tip[1][3] -= 0.115;
        let [u, v] = panel.project(&HEAD, &tip).unwrap();
        let controls = Panel {
            buttons: vec![Button {
                action: String::from("exit"),
                label: String::new(),
            }],
            ..Panel::default()
        };
        let view = crate::panel::tests::mounted(&controls);
        assert_eq!(view.surface.hit([u, v]), Hit::Control);
    }

    #[test]
    fn scaled_cue_stays_on_its_adjusted_axis_at_both_distance_limits() {
        for (centered, distance_cm, height_cm, width_percent, cue_y, dx, expected_u) in [
            (true, 0, 40, 150, 0.30, 0.46, 0.75),
            (false, 300, -40, 50, -0.60, -0.079333, 0.25),
        ] {
            let panel = geometry(
                centered,
                Placement {
                    distance_cm,
                    height_cm,
                    width_percent,
                    ..Placement::default()
                },
            );
            let mut tip = HEAD;
            tip[1][3] += cue_y;
            tip[2][2] = dx;
            let [u, v] = panel.project(&HEAD, &tip).unwrap();
            assert!((u - expected_u).abs() < 0.001);
            assert!((v * HEIGHT as f32 - (HEADROOM + 250) as f32).abs() < 0.5);
        }
    }

    #[test]
    fn pinning_keeps_the_same_ray_target_when_centering_changes() {
        let placement = Placement {
            pinned: true,
            height_cm: -10,
            ..Placement::default()
        };
        let centered = geometry(true, placement);
        let cue = geometry(false, placement);
        assert_eq!(centered.project(&HEAD, &HEAD), cue.project(&HEAD, &HEAD));
    }

    #[test]
    #[ignore = "requires the NSH CLI to build the panel"]
    fn original_lower_right_aim_still_clicks_exit() {
        let geometry = geometry(false, Placement::default());
        let mut tip = HEAD;
        tip[0][3] = 1.5;
        tip[1][3] = 1.3;
        tip[2][3] = 2.716667;
        tip[0][2] = 0.9961;
        tip[1][2] = 0.0882;
        let point = geometry.project(&HEAD, &tip);
        let [u, v] = point.unwrap();
        assert!((u - 0.75).abs() < 0.001);
        assert!((v * HEIGHT as f32 - 735.0).abs() < 0.5);
        let buttons = ["retry", "full_reset", "exit"].map(|action| Button {
            action: action.to_owned(),
            label: String::new(),
        });
        let panel = Panel {
            buttons: buttons.into(),
            ..Panel::default()
        };
        let mut view = crate::panel::tests::mounted(&panel);
        assert_eq!(
            crate::panel::tests::click(&mut view, &panel, [u, v]).as_deref(),
            Some("exit")
        );

        tip[0][2] = -1.0;
        assert!(geometry.project(&HEAD, &tip).is_none());
        tip[0][2] = 1.0;
        tip[0][3] = 0.4;
        assert!(geometry.project(&HEAD, &tip).is_none());
    }
}
