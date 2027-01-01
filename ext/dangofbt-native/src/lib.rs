//! Native Shell bindings for the DangoFBT engine and Fluent localization.
//!
//! Overview callbacks carry only low-rate UI state. Native viewport rendering lives in
//! `dangofbt-viewport-nshm`, SteamVR desktop overlay/driver integration lives in
//! `dangofbt-steamvr-nshm`, device management and HID forwarding live in `dangofbt-devices-nshm`,
//! desktop developer raw tools live in `dangofbt-devtools-nshm`, desktop shell integrations live
//! in `dangofbt-desktop-nshm`, and shared process-wide runtime state lives in
//! `dangofbt-native-core`.

#[cfg(target_os = "android")]
pub mod android_platform;
pub mod engine_bridge;
#[cfg(any(target_os = "ios", test))]
mod ios_hid;
#[cfg(target_os = "linux")]
mod linux_pointer;
#[cfg(target_os = "linux")]
mod linux_single_instance;
pub mod nsh_exports;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(windows, any(feature = "windows-desktop", test))
))]
mod shell_reconcile;
#[cfg(all(windows, feature = "windows-desktop"))]
mod windows_single_instance;

pub use dangofbt_native_core::{i18n, runtime_singleton, viewport_presenter};
use nsh_core::element::{AssetFile, AssetKind};

/// Native Shell import specifier for the engine and localization modules.
pub const MODULE_SPECIFIER: &str = "dangofbt-native";
/// App id matching `nsh.json` `id`, used to locate the NSH extension store.
pub const APP_ID: &str = env!("DANGOFBT_APP_ID");

/// Registers the `dangofbt-native` exports used by TSX.
#[nsh_core::element::native_module("dangofbt-native")]
fn native(registry: &mut nsh_core::element::Registry) {
    #[cfg(target_os = "android")]
    android_platform::register_mobile_hooks();
    #[cfg(target_os = "ios")]
    ios_hid::register_mobile_hooks();
    #[cfg(target_os = "linux")]
    linux_single_instance::enforce_before_launch(APP_ID);
    #[cfg(target_os = "linux")]
    if !nsh_core::element::DECLARATIONS && !std::env::args_os().any(|arg| arg == "--overlay") {
        shell_reconcile::reconcile_before_launch(false);
    }
    #[cfg(target_os = "macos")]
    if !nsh_core::element::DECLARATIONS {
        shell_reconcile::reconcile_before_launch(true);
    }
    #[cfg(target_os = "linux")]
    linux_pointer::install();

    #[cfg(not(all(windows, feature = "windows-desktop")))]
    {
        const NOTO_SOURCE: Option<&'static str> =
            if cfg!(any(test, debug_assertions)) || nsh_core::element::DECLARATIONS {
                Some(env!("DANGOFBT_NOTO_WOFF2"))
            } else {
                None
            };
        registry.assets(&[AssetFile {
            uri: "asset:/assets/fonts/NotoSansSC-UI[wght].woff2",
            source: NOTO_SOURCE,
            kind: AssetKind::Font,
        }]);
    }

    registry
        .module::<nsh_exports::NativeI18n>()
        .class::<nsh_exports::DangoFbtEngineSession>();
}

/// Runs the packaged desktop and its overlay entry point on the calling thread.
#[cfg(all(windows, feature = "windows-desktop"))]
#[unsafe(no_mangle)]
pub extern "C" fn dangofbt_main() -> i32 {
    dangofbt_steamvr_nshm::run_overlay_if_requested();
    if windows_single_instance::try_forward(APP_ID) {
        return 0;
    }
    shell_reconcile::reconcile_before_launch(false);

    use nsh_base::parts::{Part, core, fields, overlays, select};

    let mut registry = __nsh_native_module();
    registry.assets(&[AssetFile {
        uri: "asset:/assets/fonts/NotoSansSC-UI[wght].ttf",
        source: None,
        kind: AssetKind::Font,
    }]);
    nsh_platform_windows::set_ui_sets(vec![
        nsh_base::registry_of([core as Part, overlays, select, fields]),
        registry,
        dangofbt_viewport_nshm::registry(),
        dangofbt_steamvr_nshm::registry(),
        dangofbt_devices_nshm::registry(),
        dangofbt_devtools_nshm::registry(),
        dangofbt_desktop_nshm::registry(),
    ]);
    nsh_platform_windows::set_components(dangofbt_viewport_nshm::register_windows_components);
    let code = i32::from(nsh_windows_app::main() != std::process::ExitCode::SUCCESS);
    // Ensure background tracking server and overlay helper finish tearing down even if
    // `WM_ENDSESSION` outran NSH's 200 ms JS quit listener window.
    let _ = runtime_singleton::shutdown_runtime();
    code
}

#[cfg(test)]
mod noto_font_tests {
    use std::path::Path;

    fn read_u16(data: &[u8], offset: usize) -> Option<u16> {
        Some(u16::from_be_bytes(
            data.get(offset..offset + 2)?.try_into().ok()?,
        ))
    }

    fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
        Some(u32::from_be_bytes(
            data.get(offset..offset + 4)?.try_into().ok()?,
        ))
    }

    fn sfnt_table<'a>(ttf: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
        let num_tables = usize::from(read_u16(ttf, 4)?);
        for i in 0..num_tables {
            let rec = 12 + i * 16;
            if ttf.get(rec..rec + 4)? == tag {
                let offset = usize::try_from(read_u32(ttf, rec + 8)?).ok()?;
                let length = usize::try_from(read_u32(ttf, rec + 12)?).ok()?;
                return ttf.get(offset..offset + length);
            }
        }
        None
    }

    fn cmap_has_char(cmap: &[u8], ch: char) -> bool {
        let cp = u32::from(ch);
        let Some(num_subtables) = read_u16(cmap, 2).map(usize::from) else {
            return false;
        };
        let mut fmt4: Option<&[u8]> = None;
        let mut fmt12: Option<&[u8]> = None;
        for i in 0..num_subtables {
            let rec = 4 + i * 8;
            let Some(offset) = read_u32(cmap, rec + 4).and_then(|o| usize::try_from(o).ok()) else {
                continue;
            };
            let Some(sub) = cmap.get(offset..) else {
                continue;
            };
            match read_u16(sub, 0) {
                Some(12) => fmt12 = Some(sub),
                Some(4) => fmt4 = Some(sub),
                _ => {}
            }
        }
        if let Some(sub) = fmt12
            && let Some(groups) = read_u32(sub, 12).and_then(|n| usize::try_from(n).ok())
        {
            for g in 0..groups {
                let base = 16 + g * 12;
                let (Some(start), Some(end), Some(gid)) = (
                    read_u32(sub, base),
                    read_u32(sub, base + 4),
                    read_u32(sub, base + 8),
                ) else {
                    break;
                };
                if cp >= start && cp <= end {
                    return gid.saturating_add(cp - start) != 0;
                }
            }
            return false;
        }
        if let Some(sub) = fmt4
            && let Ok(cp16) = u16::try_from(cp)
            && let Some(seg_count) = read_u16(sub, 6).map(|n| usize::from(n / 2))
        {
            let end_base = 14;
            let start_base = 16 + seg_count * 2;
            let delta_base = start_base + seg_count * 2;
            let range_base = delta_base + seg_count * 2;
            for seg in 0..seg_count {
                let Some(end) = read_u16(sub, end_base + seg * 2) else {
                    break;
                };
                if cp16 > end {
                    continue;
                }
                let Some(start) = read_u16(sub, start_base + seg * 2) else {
                    break;
                };
                if cp16 < start {
                    return false;
                }
                let range_off = read_u16(sub, range_base + seg * 2).unwrap_or(0);
                let delta = read_u16(sub, delta_base + seg * 2).unwrap_or(0);
                let gid = if range_off == 0 {
                    cp16.wrapping_add(delta)
                } else {
                    let glyph_pos = range_base
                        + seg * 2
                        + usize::from(range_off)
                        + usize::from(cp16 - start) * 2;
                    let raw = read_u16(sub, glyph_pos).unwrap_or(0);
                    if raw == 0 { 0 } else { raw.wrapping_add(delta) }
                };
                return gid != 0;
            }
        }
        false
    }

    #[test]
    fn bundled_noto_family_matches_theme() {
        let font = std::fs::read(env!("DANGOFBT_NOTO_WOFF2")).expect("read bundled Noto Sans SC");
        assert_eq!(
            nsh_core::font_family(&font).ok().as_deref(),
            Some("Noto Sans SC UI")
        );
    }

    #[test]
    fn bundled_noto_covers_cjk_translations_and_standard_sets() {
        let font_path = Path::new(env!("DANGOFBT_NOTO_WOFF2"));
        let raw = std::fs::read(font_path).expect("read bundled Noto Sans SC");
        let ttf = nsh_core::font_data(&raw).expect("decode WOFF2 to TTF");
        let cmap = sfnt_table(&ttf, b"cmap").expect("TTF cmap table");

        let repo_root = font_path
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .expect("repo root from font path");
        let mut missing = Vec::new();
        for locale in ["zh-Hans", "zh-Hant", "ja"] {
            let ftl = repo_root
                .join("assets/i18n")
                .join(locale)
                .join("translation.ftl");
            let text = std::fs::read_to_string(&ftl).expect("read translation catalog");
            for ch in text.chars().filter(|&c| c >= ' ') {
                if !cmap_has_char(cmap, ch) && !missing.contains(&ch) {
                    missing.push(ch);
                }
            }
        }
        // Spot-check GB2312, kTGHZ2013 (BMP + Plane 2), Big5 L1, JIS L1, Kana, and ASCII.
        for ch in [
            '浅', '镕', '喆', '堃', '啰', '玥', '𬺓', '體', '繁', '駅', '辻', 'あ', 'ア', 'A', '0',
        ] {
            if !cmap_has_char(cmap, ch) && !missing.contains(&ch) {
                missing.push(ch);
            }
        }
        assert!(
            missing.is_empty(),
            "missing glyphs in bundled NotoSansSC-UI[wght].woff2: {missing:?}"
        );
    }
}
