# SlimeVR-Rust (`server-rewrite` → Rust + NSH)

> **Third-party project Notice:** This is an independent third-party Rust + NSH rewrite compatible with the SlimeVR ecosystem. It is **not** produced, endorsed, affiliated with, or supported by SlimeVR B.V. or the SlimeVR project. See the [disclaimer](#disclaimer) below.

Rewrite of [`SlimeVR/SlimeVR-Server`](https://github.com/SlimeVR/SlimeVR-Server) (`server-rewrite` branch, reference commit `476d8158`) built in **Rust** and **Native Shell (`longbridge/nsh`)** using the **TSX + Rust (`nshm` Mixed) single-process architecture**.

## Key Properties

- **Single-process direct coupling**: Eliminates the Electron (Chromium) + Java 25 JVM dual-process WebSocket/FlatBuffers loop. UI screens run on NSH's native view engine (Win32/Direct2D, GTK4, AppKit, Android Views) and talk in-process to `slimevr-host` via `ext/slimevr-native`.
- **100% Rust real-time & hardware core**: All UDP (`6969`), SlimeNRF USB HID (`v2` & `v3`), serial console/ESP flash/OTA, 500 Hz 61-bone FK/CCD-IK solver, Stay Aligned, VRChat OSC/OSCQuery/mDNS, VMC/VRM, SteamVR `SlimeVRRpc` (`AF_UNIX`), external SolarXR WebSocket (`:21110`), config persistence, Fluent `.ftl` evaluation, and `wgpu` 3D rendering live in pure Rust crates.
- **Zero pose-rate JS crossing**: 40/60 Hz 61-bone poses flow directly from `slimevr-host`'s 3-slot `ArcSwap<PoseFrame>` pool into `slimevr-viewport` (`wgpu`) inside Rust without touching QuickJS.
- **Native TSX UI**: Upstream React/Tailwind components (onboarding, settings, home cards/table, checklists, 10 palettes) map onto NSH TSX + Tailwind tokens (`src/ui/`, `src/pages/`).
- **Headless CLI**: `cargo run -p slimevr-host --bin slimevr-server` builds a standalone daemon/replay binary with zero NSH, QuickJS, or GPU dependencies.

## Navigation

| Document | Purpose |
|---|---|
| [`DESIGN.md`](DESIGN.md) | Theme tokens (10 palettes), `src/ui/` contract, breakpoints, motion inventory |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Crate boundaries, data structures, 4-clock invariants, 4-platform 3D viewport design |
| [`docs/COMPLETED_FEATURES.md`](docs/COMPLETED_FEATURES.md) | Completed capabilities organized by subsystem |
| [`docs/UPSTREAM_DIFFERENCES.md`](docs/UPSTREAM_DIFFERENCES.md) | Confirmed upstream bug fixes and intentional architectural/UX improvements vs `SlimeVR Server` |

## Licensing

Dual-licensed under MIT (`LICENSE-MIT`) and Apache 2.0 (`LICENSE-APACHE`), preserving upstream SlimeVR copyright attribution requirements when redistributing.

## Disclaimer

This project is an independent third-party rewrite compatible with the SlimeVR ecosystem. It is **not** produced, endorsed, affiliated with, or supported by SlimeVR B.V. or the SlimeVR project. The original [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server) is the work of [Eiren Rain](https://github.com/Eirenliel) and the [SlimeVR Contributors](https://github.com/SlimeVR/SlimeVR-Server/graphs/contributors) under the MIT and Apache 2.0 licenses kept unmodified in this directory (`LICENSE-MIT`, `LICENSE-APACHE`). "SlimeVR" is a trademark or registered trademark of SlimeVR B.V. and is referenced here solely for factual compatibility descriptions. Any issues with this build are not the responsibility of the SlimeVR project; for the official supported software, visit the [SlimeVR project](https://github.com/SlimeVR).
