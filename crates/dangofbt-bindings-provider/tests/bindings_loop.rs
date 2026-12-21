use std::path::Path;

use dangofbt_bindings_provider::{ACTION_SET_PATH, APP_KEY, BindingAction, materialize_resources};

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
