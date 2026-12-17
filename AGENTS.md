# DangoFBT development guide

If `AGENTS.local.md` exists at the repository root, read it before starting work. Keep machine-specific paths, tool overrides and personal workflow instructions there. Git ignores this optional file.

## Getting started

Follow [Build from source](README.md#build-from-source) for prerequisites and platform-specific packaging. Run commands from the repository root. Rustup selects the toolchain in [rust-toolchain.toml](rust-toolchain.toml). Use the NSH CLI version specified in the README so the generated runner and native extension share the same runtime.

For the tracking server alone, start with `cargo test -p dangofbt-host`. For the app, run `python3 scripts/prepare-nsh-reactivity.py` before the first `nsh run .` or `nsh test .` in a new checkout.

## Documentation map

| Task | Reference |
|---|---|
| Find a feature and its source files | [Feature index](docs/COMPLETED_FEATURES.md) |
| Change tracking, timing, data flow or rendering | [Architecture](docs/ARCHITECTURE.md) |
| Change layouts, fonts or motion | [Interface design](DESIGN.md) |
| Work on external clients and drivers | [SolarXR protocol](docs/SOLARXR_RPC.md), [SteamVR integration](docs/STEAMVR.md) |
| Compare tracking behavior with SlimeVR | [Joint constraints](docs/JOINT_CONSTRAINTS.md), [Upstream differences](docs/UPSTREAM_DIFFERENCES.md) |

## Scope and references

- Use [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server/tree/476d8158) and [SlimeVR OpenVR Driver](https://github.com/SlimeVR/SlimeVR-OpenVR-Driver/tree/e189960bd7fe48474c5f5b331b93511f682421d3) as read-only references. Keep changes in this repository.
- Preserve [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and the upstream notices. Update [asset credits](assets/CREDITS.md) when adding or replacing bundled assets.
- When working in parallel, agree on one owner for the root `Cargo.toml`, `Cargo.lock`, `nsh.json`, `ext/dangofbt-native/src/lib.rs` and top-level `App.tsx` routes.

## Architecture and platform constraints

- **Rust vs. TSX ownership**: Rust (`crates/*`) owns domain state, I/O, math, 3D rendering, `.ftl` parsing, and persistence; TSX (`App.tsx`, `src/*`) owns screen composition, navigation, transient drafts, and read-only `signal()` mirrors hydrated by `dangofbt-native` delta callbacks. **Never** pass 40/60 Hz 61-bone poses or 250 Hz raw IMU streams across QuickJS.
- **External protocol compatibility**: Preserve primary `AF_UNIX` `DangoFBTRpc` + compatibility `SlimeVRRpc` (including Winsock `AF_UNIX`, LE `u32` total-length prefix), `:21115` + `:21110` SolarXR WebSocket, UDP `6969`, discovery `35903`, OTA `8266`, SlimeNRF HID `v2`/`v3` (`0x1209:0x7690`/`0x7692`), VRChat OSC `9000/9001` + OSCQuery + mDNS, and VMC `39539/39540`.
- **Windows serial line-control safety**: `serialport-rs` drops DTR/RTS on open; non-ESP ports must open via Win32 `OpenOptions` in `crates/dangofbt-host/src/windows_serial.rs` preserving existing DCB line states.
- **3D viewports**: Use the [window's D3D11 device](ext/dangofbt-native/src/windows_viewport.rs) on Windows desktop and [NSH `GpuView`](ext/dangofbt-native/src/gpu_viewport.rs) elsewhere. Both consume the same scene buffers. Leave clipping and presentation to NSH. A child `HWND` would cover interface overlays.
- **macOS profiles**: New installs use `~/Library/Application Support/dev.dangovr.dangofbt`. Preserve existing `dangofbt` profiles under `$XDG_CONFIG_HOME` or `~/.config`. SlimeVR configuration discovery is read-only.
- **Rust module hygiene**: Keep `config.rs`, `world.rs` + `world/commands.rs`, `bridges.rs`, `runtime.rs`, and `ext/dangofbt-native/src/nsh_exports.rs` as focused facades/dispatchers with cohesive sibling submodules; group related state into internal sub-structs for split borrows rather than hot-path `Box<dyn Trait>`; place new `dangofbt-engine` tests under `crates/dangofbt-engine/src/tests/`.

## Verification and contribution

- Run the tests for the affected crate or screen. `cargo test --workspace` excludes `ext/dangofbt-native` and `crates/nsh-overlay`. For a native bridge change, also run `cargo test --manifest-path ext/dangofbt-native/Cargo.toml` and `nsh check .`.
- On Linux and macOS, `scripts/verify.sh` runs Rust checks, Clippy, tests, boundary checks and translation checks. Add `--nsh` for the interface and isolated NSH tests, `--package` to build a release, or `--fmt` to check formatting.
- For GPU changes, run `cargo test -p dangofbt-viewport --features gpu`. If your default Vulkan driver cannot run the tests, point `VK_ICD_FILENAMES` at an installed software Vulkan driver manifest.
- For Windows builds from WSL, set `DANGOFBT_WIN_MIRROR` to a dedicated Windows build directory in WSL path syntax. Run `scripts/sync-and-verify-win.sh` with `--sync-only` for documentation or `--clear-ffi` after changing native exports. Run one build at a time per mirror. If the app locks the output, close it before rebuilding.
- Enable repository hooks with `git config core.hooksPath .githooks`. To format a single Rust file without touching its child modules, set `f` to the file path and run `rustfmt --config-path rustfmt.toml --emit stdout < "$f" > "$f.tmp" && mv "$f.tmp" "$f"`.
- Document intentional differences from SlimeVR in [Upstream differences](docs/UPSTREAM_DIFFERENCES.md). Keep documentation organized by topic. Use Conventional Commits and separate documentation-only changes from code changes.
