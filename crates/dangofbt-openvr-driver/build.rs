fn main() {
    println!("cargo:rerun-if-changed=cpp/driver_ffi.h");
    println!("cargo:rerun-if-changed=cpp/openvr_adapter.cpp");
    println!("cargo:rerun-if-changed=../../third_party/openvr/headers/openvr_driver.h");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "linux" && target_os != "windows" {
        return;
    }

    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .file("cpp/openvr_adapter.cpp")
        .include("cpp");

    if target_env == "msvc" {
        if std::env::var("PROFILE").as_deref() == Ok("release") {
            println!("cargo:rustc-link-arg-cdylib=/Brepro");
            // MSVC embeds a checkout-dependent suffix in anonymous-namespace RTTI.
            build.flag("/GR-");
        }
        build
            .include("../../third_party/openvr/headers")
            .flag("/std:c++17")
            .flag("/EHsc")
            .define("NOMINMAX", None);
    } else {
        build
            .flag("-isystem")
            .flag("../../third_party/openvr/headers")
            .flag("-std=c++17")
            .flag("-fPIC")
            .flag("-Wall")
            .flag("-Wextra");
    }

    build.compile("openvr_adapter");

    if target_os == "windows" {
        println!("cargo:rustc-link-lib=ws2_32");
    }
}
