# DangoFBT development guide

If `AGENTS.local.md` exists at the repository root, read it before starting work. Keep machine-specific paths, tool overrides and personal workflow instructions there. Git ignores this optional file.

## Getting started

Follow [Build from source](README.md#build-from-source) for prerequisites and packaging, and run commands from the repository root. Use the README's NSH CLI version so the generated runner and native extension share one `nsh-core` runtime. [huacnlee/cargo](https://github.com/huacnlee/cargo) is recommended locally and used in CI (with `build.gc.enabled = false` during CI builds and post-build cache trimming) to share compiled dependencies across the root workspace, `ext/*`, and `tools/dangofbt-release`.

For the tracking server alone, start with `cargo test -p dangofbt-host`. For the app, run `nsh run .` or `scripts/verify.sh --nsh` from the repository root.

## Documentation map

| Task | Reference |
|---|---|
| Find a feature and its source files | [Feature index](docs/COMPLETED_FEATURES.md) |
| Change tracking, timing, data flow or rendering | [Architecture](docs/ARCHITECTURE.md) |
| Change layouts, fonts or motion | [Interface design](DESIGN.md) |
| Work on external clients and drivers | [SolarXR protocol](docs/SOLARXR_RPC.md), [SteamVR integration](docs/STEAMVR.md) |
| Work on remote HID receiver forwarding | [Remote receivers](docs/HID_FORWARDING.md) |
| Build, test, or sign for iPadOS | [iPadOS guide](docs/IPADOS.md) |
| Build or extend NSH plugins | [Plugin guide](docs/PLUGINS.md) |
| Sign, stage, promote, or roll back releases | [Release runbook](docs/RELEASE_RUNBOOK.md) |
| Compare tracking behavior with SlimeVR | [Joint constraints](docs/JOINT_CONSTRAINTS.md), [Upstream differences](docs/UPSTREAM_DIFFERENCES.md) |

## Scope and references

- Use [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server/tree/10c9c5fb) and [SlimeVR OpenVR Driver](https://github.com/SlimeVR/SlimeVR-OpenVR-Driver/tree/7e6a3a4b3264f2b7dba01bde289c2aa23a370ad6) as read-only references. Keep changes in this repository.
- Preserve [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and the upstream notices. Update [asset credits](assets/CREDITS.md) when adding or replacing bundled assets.
- When working in parallel, agree on one owner for the root `Cargo.toml`, `Cargo.lock`, `nsh.json`, `nsh.lock`, `ext/*/src/lib.rs` and top-level `App.tsx` routes.

## Architecture and platform constraints

- **Rust vs. TSX ownership**: Rust (`crates/*`, `ext/*`) owns domain state, I/O, math, 3D rendering, `.ftl` parsing, and persistence; TSX (`App.tsx`, `src/*`) owns screen composition, navigation, transient drafts, and read-only `signal()` mirrors hydrated by `dangofbt-native` delta callbacks. **Never** pass 40/60 Hz 61-bone poses or 250 Hz raw IMU streams across QuickJS.
- **External protocol compatibility**: Preserve primary `AF_UNIX` `DangoFBTRpc` + compatibility `SlimeVRRpc` (including Winsock `AF_UNIX`, LE `u32` total-length prefix), `:21115` + `:21110` SolarXR WebSocket, UDP `6969`, discovery `35903`, OTA `8266`, SlimeNRF HID `v2`/`v3` (`0x1209:0x7690`, `0x1209:0x7692`, `0x4E76:0xD2xx`), VRChat OSC `9000/9001` + OSCQuery + mDNS, and VMC `39539/39540`.
- **Windows serial line-control safety**: `serialport-rs` drops DTR/RTS on open; non-ESP ports must open via Win32 `OpenOptions` in `crates/dangofbt-device-tools/src/windows_serial.rs` preserving existing DCB line states.
- **3D viewports**: Use the [window's D3D11 device](ext/dangofbt-viewport-nshm/src/windows_viewport.rs) on Windows desktop and [NSH `GpuView`](ext/dangofbt-viewport-nshm/src/gpu_viewport.rs) elsewhere. Both consume the same scene buffers. Leave clipping and presentation to NSH. A child `HWND` would cover interface overlays.
- **macOS profiles**: New installs use `~/Library/Application Support/dev.dangovr.dangofbt`. Preserve existing `dangofbt` profiles under `$XDG_CONFIG_HOME` or `~/.config`. SlimeVR configuration discovery is read-only.
- **Rust module hygiene**: Keep I/O runtime primitives in `dangofbt-host-core`, protocol transports, bridges, and tools in their domain crates (`dangofbt-transport-*`, `dangofbt-bridge-*`, `dangofbt-device-tools`, `dangofbt-steamvr`), and `dangofbt-host` as the assembly facade (`runtime.rs`, `runtime/handle.rs`, `runtime/server.rs`, `bridges.rs`); share non-NSH native state in `dangofbt-native-core` beneath `ext/dangofbt-native` (`nsh_exports.rs` facade), `ext/dangofbt-viewport-nshm`, and `ext/dangofbt-steamvr-nshm`. Keep `config.rs`, `world.rs` + `world/commands.rs`, and those facades focused with cohesive sibling submodules; group related state into internal sub-structs for split borrows rather than hot-path `Box<dyn Trait>`; place new `dangofbt-engine` tests under `crates/dangofbt-engine/src/tests/`.

## Verification and contribution

- Run the tests for affected crates or screens.
- For native bridge changes, run `for m in ext/*/Cargo.toml; do cargo test --manifest-path "$m"; done` and `nsh check .`. When touching release inputs or `ext/*` modules, also run `cargo test --manifest-path tools/dangofbt-release/Cargo.toml`.
- For GPU changes, run `cargo test -p dangofbt-viewport --features gpu` (set `VK_ICD_FILENAMES` to a software Vulkan ICD if the default driver crashes).
- Use `scripts/verify.sh` on Linux and macOS and `scripts/sync-and-verify-win.sh` with `DANGOFBT_WIN_MIRROR` from WSL (see `--help` for flags). Run one Windows build at a time per mirror and close `DangoFBT.exe` if it locks the output.
- Enable hooks with `git config core.hooksPath .githooks` (enforces staged `rustfmt`, Clippy, and Conventional Commits).
- Document intentional differences from SlimeVR in [Upstream differences](docs/UPSTREAM_DIFFERENCES.md), and separate documentation-only commits from code commits.
