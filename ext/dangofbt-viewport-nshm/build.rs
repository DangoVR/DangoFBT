use std::env;
use std::fs;
use std::path::PathBuf;

#[cfg(windows)]
#[path = "build/windows_shaders.rs"]
mod windows_shaders;

fn crate_dir() -> PathBuf {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let source_marker = PathBuf::from(&manifest).join("nsh-source-dir");
    match fs::read_to_string(&source_marker) {
        Ok(dir) => {
            println!("cargo:rerun-if-changed={}", source_marker.display());
            PathBuf::from(dir.trim())
        }
        Err(_) => PathBuf::from(manifest),
    }
}

fn main() {
    let dir = crate_dir();
    println!("cargo:rerun-if-changed={}", dir.join("build.rs").display());

    #[cfg(windows)]
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        println!(
            "cargo:rerun-if-changed={}",
            dir.join("build/windows_shaders.rs").display()
        );
        let shaders = dir
            .parent()
            .and_then(std::path::Path::parent)
            .map_or_else(|| dir.join("../.."), PathBuf::from)
            .join("crates/dangofbt-viewport/src/shaders.rs");
        println!("cargo:rerun-if-changed={}", shaders.display());
        let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
        windows_shaders::build(&out_dir);
    }
}
