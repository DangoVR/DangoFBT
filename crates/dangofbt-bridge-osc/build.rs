fn main() {
    #[cfg(target_vendor = "apple")]
    if matches!(
        std::env::var("CARGO_CFG_TARGET_OS").as_deref(),
        Ok("ios" | "macos")
    ) {
        // macOS runs the DNS-SD integration test against the same system API.
        let source = "src/oscquery_http/bonjour.c";
        println!("cargo:rerun-if-changed={source}");
        cc::Build::new().file(source).compile("dango_bonjour");
    }
}
