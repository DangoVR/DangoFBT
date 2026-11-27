//! `ext/slimevr-native`: In-process Native Shell (`nshm`) extension crate.
//!
//! Exports to TSX (`import { SlimeEngine, FluentI18n } from "slimevr-native"`):
//! 1. `SlimeEngine` (`#[module]` + `#[class] EngineSession`): attaches to the process-singleton
//!    `slimevr_host::RunningServer`, delivers 10 Hz (or 90 Hz fast-mode) subscriber-relative
//!    delta updates via `Stop`-managed callbacks, and submits typed async commands.
//! 2. `FluentI18n` (`#[module]`): evaluates upstream `translation.ftl` catalogs (25+ locales,
//!    plural selectors, `.label`/`.placeholder` attributes, `<docs>`/`<discord>` rich spans).
//! 3. Native components (`#[native_components(windows|linux|macos|android)]`):
//!    - `"slimevr.viewport3d"`: reads `EngineHandle::with_latest_pose` directly in Rust at
//!      40 Hz and draws at 30/60 Hz via `slimevr_viewport` (D2D bitmap on Windows, GTK4
//!      texture / `gpu_view` on Linux, `CAMetalLayer` on macOS, `TextureView` on Android).
//!      61-bone pose matrices NEVER cross QuickJS!

pub const MODULE_SPECIFIER: &str = "slimevr-native";
pub const VIEWPORT_COMPONENT: &str = "slimevr.viewport3d";
