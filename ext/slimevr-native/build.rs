use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let i18n_root = manifest_dir.join("../../assets/i18n");
    println!("cargo:rerun-if-changed=../../assets/i18n");

    let mut locales = Vec::new();
    if let Ok(entries) = fs::read_dir(&i18n_root) {
        for entry in entries.flatten() {
            let ftl = entry.path().join("translation.ftl");
            if ftl.is_file()
                && let Ok(name) = entry.file_name().into_string()
            {
                println!("cargo:rerun-if-changed=../../assets/i18n/{name}/translation.ftl");
                locales.push(name);
            }
        }
    }
    locales.sort_unstable();

    let mut out = String::from("pub(crate) const EMBEDDED_I18N_CATALOGS: &[(&str, &str)] = &[\n");
    for locale in &locales {
        let _ = writeln!(
            out,
            "    ({locale:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../assets/i18n/{locale}/translation.ftl\"))),"
        );
    }
    out.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("embedded_i18n.rs"), out).expect("write embedded_i18n.rs");
}
