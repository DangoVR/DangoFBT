use std::env;
use std::fs;
use std::path::Path;

fn extract_json_string_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let after_key = json.split_once(&needle)?.1;
    let after_colon = after_key.trim_start().strip_prefix(':')?.trim_start();
    let rest = after_colon.strip_prefix('"')?;
    let mut out = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return (!out.trim().is_empty()).then_some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let nsh_path = Path::new(&manifest_dir).join("../../nsh.json");
    println!("cargo:rerun-if-changed=../../nsh.json");
    let nsh_json = fs::read_to_string(&nsh_path).ok();
    let app_name = nsh_json
        .as_deref()
        .and_then(|json| extract_json_string_field(json, "name"))
        .unwrap_or_else(|| "DangoFBT".to_owned());
    let app_id = nsh_json
        .as_deref()
        .and_then(|json| extract_json_string_field(json, "id"))
        .unwrap_or_else(|| "dev.dangovr.dangofbt".to_owned());
    let app_version = nsh_json
        .as_deref()
        .and_then(|json| extract_json_string_field(json, "version"))
        .unwrap_or_else(|| env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_owned()));
    println!("cargo:rustc-env=DANGOFBT_APP_NAME={app_name}");
    println!("cargo:rustc-env=DANGOFBT_APP_ID={app_id}");
    println!("cargo:rustc-env=DANGOFBT_APP_VERSION={app_version}");

    #[cfg(target_vendor = "apple")]
    if std::env::var_os("CARGO_FEATURE_MDNS").is_some()
        && matches!(
            std::env::var("CARGO_CFG_TARGET_OS").as_deref(),
            Ok("ios" | "macos")
        )
    {
        // macOS runs the DNS-SD integration test against the same system API.
        let source = "src/mdns/bonjour.c";
        println!("cargo:rerun-if-changed={source}");
        cc::Build::new().file(source).compile("dango_bonjour");
    }
}
