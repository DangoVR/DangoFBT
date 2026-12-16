# DangoFBT (by DangoVR)

> **Third-party project Disclaimer:** DangoFBT (by [DangoVR](https://dangovr.dev)) is an independent third-party Rust + NSH rewrite compatible with the SlimeVR ecosystem. It is **not** produced, endorsed, affiliated with, or supported by SlimeVR B.V. or the SlimeVR project. See the [disclaimer](#disclaimer) below.
>
> **第三方项目声明：** DangoFBT（由 [DangoVR](https://dangovr.dev) 开发）是面向 SlimeVR 生态的独立第三方 Rust + NSH 重写实现，与 SlimeVR B.V. 及 SlimeVR 项目**没有任何从属、合作、背书或支持关系**。请勿向 SlimeVR 社区反馈本项目的故障或寻求支持。

- **Website:** [https://dangovr.dev](https://dangovr.dev)
- **Repository:** [https://github.com/DangoVR/DangoFBT](https://github.com/DangoVR/DangoFBT)
- **Organization:** [https://github.com/DangoVR](https://github.com/DangoVR)

An open-source full-body VR tracking server inspired by [`SlimeVR/SlimeVR-Server`](https://github.com/SlimeVR/SlimeVR-Server) (`server-rewrite` branch, reference commit `476d8158`), built in **Rust** and **Native Shell (`longbridge/nsh`)** using a **TSX + Rust (`nshm` Mixed) single-process architecture**.

## Key Properties

- **Single-process desktop & mobile app**: NSH views talk in-process to `dangofbt-host` through `ext/dangofbt-native`. Windows and Linux are primary desktop targets. Apple silicon verification is pending for NSH v0.10.0. `scripts/package-android.ps1` builds an Android APK (`dev.dangovr.dangofbt`) for `arm64-v8a` and `x86_64`.
- **Rust tracking and device I/O**: Wi-Fi UDP (`6969`), discovery (`35903`), SlimeNRF USB HID (`0x1209:0x7690`/`0x7692`, v2/v3), serial console, local `.bin` ESP OTA (`8266`), a 500 Hz 61-bone FK/CCD-IK solver, 6-axis Continuous Calibration, [VRChat OSC with automatic port discovery](docs/STEAMVR.md#using-vrchat-osc-with-steamvr), VMC (`39539`/`39540`), and BVH recording.
- **Dual-IPC & Dual-WS ecosystem compatibility**:
  - **Desktop IPC (`AF_UNIX`)**: The bundled `dangofbt` OpenVR tracker driver and existing SlimeVR/Monado clients can connect to `DangoFBTRpc` or the optional `SlimeVRRpc` compatibility listener (`DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT=1` disables it). SteamVR controller shortcuts run inside DangoFBT and send commands directly to the engine.
  - **SolarXR WebSocket**: Primary port `:21115` with an automatic non-fatal compatibility listener on `:21110` (disableable with `DANGOFBT_DISABLE_SLIMEVR_WS_COMPAT=1`).
- **Seamless automatic upgrade from `SlimeVR-Rust`**:
  - Configuration directory `dangofbt` automatically copies existing settings, profiles, devices, custom sounds, and VRM models non-destructively from legacy `slimevr-rust` on first launch.
  - SteamVR driver registration (`dangofbt`), SteamVR autolaunch (`dev.dangovr.dangofbt.server`), Windows Firewall rules (`DangoFBT`), and persisted UI theme IDs migrate automatically without touching any separately installed official `slimevr` driver.
- **Native pose delivery**: The 3D viewport reads the latest solved 61-bone pose directly from a preallocated three-slot Rust `PosePool` using an original procedural 3D mannequin. Pose frames never cross QuickJS.
- **Original DangoFBT UI & Audio**: Native NSH TSX interface with 4 original WCAG-verified palettes (`dango-dark`, `hanami`, `daikazoku`, `oled`), colorblind-safe telemetry charts, and pure-code synthesized PCM marimba/chime feedback cues.
- **Headless CLI**: `cargo run -p dangofbt-host --bin dangofbt-server` starts the standalone server without NSH, QuickJS, or GPU dependencies (supports `--udp-port`, `--ws-port`, `--no-ipc`, `--no-compat`). Add `--features hid,serial` before `--bin` for USB HID and serial. To replay a step calibration, use `cargo run -p dangofbt-host --example replay_step -- <recording.tsv>`.

## Linux Flatpak

Install the local bundle with `flatpak install --user ./DangoFBT.flatpak`, then run `flatpak run dev.dangovr.DangoFBT`. The app uses GNOME 51, stores settings under `~/.var/app/dev.dangovr.DangoFBT/config/dangofbt` (automatically migrating legacy `io.slimevr_rust.SlimeVR` / `slimevr-rust` config read-only on first run), and requests device access for HID receivers and serial trackers.

To build the app, install the prebuilt [NSH v0.10.0 CLI](https://github.com/longbridge/nsh/releases/tag/v0.10.0). `nsh --version` should print `nsh 0.10.0 (138a434)`. Linux packaging also requires `woff2_decompress` (the `woff2` package) to prepare the headset fonts. For Flatpak, install `org.gnome.Platform//51` from Flathub and run `scripts/package.sh --target linux --format flatpak`. Both the `.flatpak` and `.tar.gz` are written to `.nsh/out/`.

Run SteamVR once, then launch DangoFBT. It registers the `dangofbt` driver (and cleans up any legacy Flatpak-owned `slimevr_rust` registration) for [native and Flatpak Steam](docs/STEAMVR.md#flatpak-on-linux). Use **Settings → Maintenance → Unregister** to stop automatic registration. USB access also requires the [udev rules](packaging/linux/99-dangofbt.rules) on the host.

## Navigation

| Document | Purpose |
|---|---|
| [`DESIGN.md`](DESIGN.md) | 4 DangoFBT palettes, `src/ui/` contract, breakpoints, audio & motion inventory |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Crate boundaries, data structures, clock invariants, and platform viewport design |
| [`docs/COMPLETED_FEATURES.md`](docs/COMPLETED_FEATURES.md) | Completed capabilities organized by subsystem |
| [`docs/UPSTREAM_DIFFERENCES.md`](docs/UPSTREAM_DIFFERENCES.md) | Confirmed upstream fixes, intentional improvements, and current behavior differences |
| [`docs/STEAMVR.md`](docs/STEAMVR.md) | SteamVR controller shortcuts, the bundled `dangofbt` OpenVR driver and dual IPC listeners |
| [`docs/SOLARXR_RPC.md`](docs/SOLARXR_RPC.md) | SolarXR FlatBuffers RPC, data feeds, dual-IPC/WS transports, and `DGFB`/`SLRS` extensions |
| [`assets/CREDITS.md`](assets/CREDITS.md) | Asset provenance, font licenses, and OpenVR SDK notices |

## Licensing

Dual-licensed under MIT (`LICENSE-MIT`) and Apache 2.0 (`LICENSE-APACHE`), preserving unmodified upstream SlimeVR copyright attribution (`Copyright (c) 2020 Eiren Rain and SlimeVR Contributors`) when redistributing.

## Disclaimer

**English:** DangoFBT (by DangoVR) is an independent third-party rewrite compatible with the SlimeVR ecosystem. It is **not** produced, endorsed, affiliated with, or supported by SlimeVR B.V. or the SlimeVR project. All trademarks (including "SlimeVR") belong to their respective owners and are used solely for factual compatibility descriptions. Underlying protocol design and reference behavior originate from [`SlimeVR/SlimeVR-Server`](https://github.com/SlimeVR/SlimeVR-Server) by [Eiren Rain](https://github.com/Eirenliel) and the [SlimeVR Contributors](https://github.com/SlimeVR/SlimeVR-Server/graphs/contributors) under MIT / Apache-2.0 (see `LICENSE-MIT` and `LICENSE-APACHE`). Please do **not** report bugs or request support for DangoFBT in SlimeVR channels; file issues at [DangoVR/DangoFBT](https://github.com/DangoVR/DangoFBT/issues). For the official supported software, visit the [SlimeVR project](https://github.com/SlimeVR).

**中文：** DangoFBT（由 DangoVR 开发）是面向 SlimeVR 生态的独立第三方重写实现，与 SlimeVR B.V. 及 SlimeVR 项目**没有任何从属、合作、背书或支持关系**。文中出现的 “SlimeVR” 等商标归其各自所有者所有，仅用于客观描述协议、驱动与硬件兼容性。本软件参考并遵循了 Eiren Rain 及 SlimeVR 贡献者在 MIT / Apache-2.0 协议下开源的 [`SlimeVR/SlimeVR-Server`](https://github.com/SlimeVR/SlimeVR-Server)（完整许可见 `LICENSE-MIT` / `LICENSE-APACHE`）。请勿向 SlimeVR 社区反馈本项目的故障或寻求支持，问题反馈请提交至 [DangoVR/DangoFBT](https://github.com/DangoVR/DangoFBT/issues)；如需使用上游版本，请访问 [SlimeVR 项目](https://github.com/SlimeVR)。
