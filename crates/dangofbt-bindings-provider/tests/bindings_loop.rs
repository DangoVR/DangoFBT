use std::collections::{HashMap, VecDeque};
use std::path::Path;

use dangofbt_bindings_provider::{
    ACTION_SET_PATH, APP_KEY, BindingAction, DigitalActionState, OpenVrBackend, StepOutcome,
    VrEvent, materialize_resources, poll_actions,
};

#[derive(Default)]
struct FakeOpenVr {
    events: VecDeque<VrEvent>,
    states: HashMap<BindingAction, DigitalActionState>,
    update_error: Option<String>,
}

impl OpenVrBackend for FakeOpenVr {
    fn poll_event(&mut self) -> Option<VrEvent> {
        self.events.pop_front()
    }

    fn update_action_state(&mut self) -> Result<(), String> {
        self.update_error.take().map_or(Ok(()), Err)
    }

    fn digital_action_state(
        &mut self,
        action: BindingAction,
    ) -> Result<DigitalActionState, String> {
        Ok(self.states.get(&action).copied().unwrap_or_default())
    }
}

const PRESS: DigitalActionState = DigitalActionState {
    active: true,
    changed: true,
    state: true,
};

#[test]
fn dispatches_only_active_press_edges() {
    let mut backend = FakeOpenVr::default();
    let mut pressed = Vec::new();
    for state in [
        DigitalActionState {
            active: false,
            ..PRESS
        },
        PRESS,
        DigitalActionState {
            changed: false,
            ..PRESS
        },
        DigitalActionState {
            state: false,
            ..PRESS
        },
    ] {
        backend.states.insert(BindingAction::YawReset, state);
        assert_eq!(
            poll_actions(&mut backend, |action| pressed.push(action)),
            Ok(StepOutcome::Continue)
        );
    }
    assert_eq!(pressed, [BindingAction::YawReset]);

    pressed.clear();
    for action in BindingAction::ALL {
        backend.states.insert(action, PRESS);
    }
    poll_actions(&mut backend, |action| pressed.push(action)).unwrap();
    assert_eq!(pressed, BindingAction::ALL);
}

#[test]
fn quit_takes_priority_over_input() {
    let mut backend = FakeOpenVr {
        events: VecDeque::from([VrEvent::Other(1), VrEvent::Quit]),
        update_error: Some("session closed".into()),
        ..Default::default()
    };
    assert_eq!(
        poll_actions(&mut backend, |_| panic!("input after quit")),
        Ok(StepOutcome::Quit)
    );
}

#[test]
fn failed_update_returns_the_error_without_dispatching_stale_input() {
    let mut backend = FakeOpenVr {
        states: HashMap::from([(BindingAction::ToggleTracking, PRESS)]),
        update_error: Some("session lost".into()),
        ..Default::default()
    };
    assert_eq!(
        poll_actions(&mut backend, |_| panic!("stale input")),
        Err("session lost".into())
    );
}

#[test]
fn resources_use_independent_app_key_and_materialize() {
    let dir = std::env::temp_dir().join(format!("dangofbt-bindings-res-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for name in [
        "manifest.vrmanifest",
        "action_manifest.json",
        "bindings.png",
    ] {
        std::fs::write(dir.join(name), b"outdated").unwrap();
    }
    let action_manifest = materialize_resources(&dir.canonicalize().unwrap()).unwrap();
    assert!(action_manifest.is_absolute());
    let manifest_path = action_manifest.with_file_name("manifest.vrmanifest");
    let raw = std::fs::read_to_string(&manifest_path).unwrap();
    assert!(!raw.contains("3245490"));
    assert!(!raw.contains("dev.slimevr.BindingsProvider"));
    assert!(!raw.contains("io.slimevr-rust.bindings-provider"));
    let manifest: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let app = &manifest["applications"][0];
    assert_eq!(app["app_key"], APP_KEY);
    assert_eq!(app["launch_type"], "binary");
    assert_eq!(app["is_dashboard_overlay"], false);
    let binary_key = if cfg!(windows) {
        "binary_path_windows"
    } else {
        "binary_path_linux"
    };
    let binary = Path::new(app[binary_key].as_str().unwrap());
    assert!(binary.is_absolute());
    assert_eq!(
        binary.canonicalize().unwrap(),
        std::env::current_exe().unwrap().canonicalize().unwrap()
    );
    #[cfg(windows)]
    for path in [binary, action_manifest.as_path()] {
        assert!(!path.to_str().unwrap().starts_with(r"\\?\"));
    }
    for locale in ["en_us", "zh_cn", "zh_tw"] {
        assert_eq!(app["strings"][locale]["name"], "DangoFBT");
    }
    let sibling = |key: &str| manifest_path.with_file_name(app[key].as_str().unwrap());
    assert_eq!(
        std::fs::read(sibling("image_path")).unwrap(),
        include_bytes!("../resources/bindings.png").as_slice()
    );
    assert_eq!(sibling("action_manifest_path"), action_manifest);
    let actions: serde_json::Value =
        serde_json::from_slice(&std::fs::read(action_manifest).unwrap()).unwrap();
    assert_eq!(actions["action_sets"][0]["name"], ACTION_SET_PATH);
    let declared = actions["actions"].as_array().unwrap();
    assert_eq!(declared.len(), BindingAction::ALL.len());
    for action in BindingAction::ALL {
        assert!(declared.iter().any(|entry| entry["name"] == action.path()));
    }
    let locales = actions["localization"].as_array().unwrap();
    let english = locales
        .iter()
        .find(|labels| labels["language_tag"] == "en_US")
        .expect("English fallback");
    for tag in ["zh_CN", "zh_TW"] {
        assert!(locales.iter().any(|labels| labels["language_tag"] == tag));
    }
    let paths = std::iter::once(ACTION_SET_PATH).chain(BindingAction::ALL.map(BindingAction::path));
    for path in paths {
        for labels in locales {
            let tag = labels["language_tag"].as_str().unwrap();
            let label = labels[path].as_str().unwrap_or_default().trim();
            assert!(!label.is_empty() && label != path, "{tag}: {path}");
            if matches!(tag, "zh_CN" | "zh_TW") {
                assert_ne!(labels[path], english[path], "{tag}: {path}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
