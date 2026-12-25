fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(target_os = "macos")]
    {
        if std::env::var_os("CARGO_CFG_TARGET_OS").as_deref() == Some(std::ffi::OsStr::new("macos"))
            && std::env::var_os("CARGO_FEATURE_SERIAL").is_some()
        {
            let source = "src/macos_usb_configuration.c";
            println!("cargo:rerun-if-changed={source}");
            cc::Build::new()
                .file(source)
                .compile("dangofbt_macos_usb_configuration");
            println!("cargo:rustc-link-lib=framework=IOKit");
            println!("cargo:rustc-link-lib=framework=CoreFoundation");
        }
    }
}
