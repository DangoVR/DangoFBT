use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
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

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let mut out = String::from("const EMBEDDED_I18N_CATALOGS: &[(&str, EmbeddedSource)] = &[\n");
    for locale in &locales {
        let source = fs::read_to_string(i18n_root.join(locale).join("translation.ftl"))
            .unwrap_or_else(|err| panic!("read {locale}/translation.ftl: {err}"));
        let filename = format!("{locale}.ftl.deflate");
        let file = fs::File::create(out_dir.join(&filename)).expect("create compressed catalog");
        let mut encoder = flate2::write::DeflateEncoder::new(file, flate2::Compression::fast());
        encoder
            .write_all(source.as_bytes())
            .expect("compress catalog");
        encoder.finish().expect("finish compressed catalog");
        let _ = writeln!(
            out,
            "    ({locale:?}, EmbeddedSource {{ deflated: include_bytes!({filename:?}), len: {} }}),",
            source.len()
        );
    }
    out.push_str("];\n");

    fs::write(out_dir.join("embedded_i18n.rs"), out).expect("write embedded_i18n.rs");
}
