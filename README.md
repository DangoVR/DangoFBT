# SlimeVR-Rust (`server-rewrite` → Rust + NSH)

Clean-room rewrite of [`SlimeVR/SlimeVR-Server`](https://github.com/SlimeVR/SlimeVR-Server) (`server-rewrite` branch, reference commit `6b28bb1a`) built in **Rust** and **Native Shell (`longbridge/nsh`)** using the **TSX + Rust (`nshm` Mixed) single-process architecture**.

## Key Properties

- **Single-process direct coupling**: Eliminates the Electron (Chromium) + Java 25 JVM dual-process WebSocket/FlatBuffers UI loop. UI screens run on NSH's native view engine (Win32/Direct2D, GTK4, AppKit, Android Views) and talk in-process to `slimevr-host` via `ext/slimevr-native`.
- **100% Rust real-time & hardware core**: All UDP (`6969`), SlimeNRF USB HID (`v2` & `v3`), serial console/ESP flash/OTA, 500 Hz 61-bone FK/CCD-IK solver, Stay Aligned, VRChat OSC/OSCQuery/mDNS, VMC/VRM, SteamVR `SlimeVRRpc` (`AF_UNIX`), external SolarXR WebSocket (`:21110`), config persistence, Fluent `.ftl` evaluation, and `wgpu` 3D rendering live in pure Rust crates.
- **Zero pose-rate JS crossing**: 40/60 Hz 61-bone poses flow directly from `slimevr-host`'s 3-slot `ArcSwap<PoseFrame>` pool into `slimevr-viewport` (`wgpu`) inside Rust without touching QuickJS.
- **Hot-reloadable TSX UI**: 304 upstream React/Tailwind components (17 onboarding steps, 19 settings pages, home cards/table, checklists, 10 palettes) map cleanly onto NSH TSX + Tailwind tokens (`src/ui/`, `src/pages/`) with ~120 ms HMR.
- **Headless CLI**: `cargo run -p slimevr-host --bin slimevr-server` builds a standalone daemon/replay binary with zero NSH, QuickJS, or GPU dependencies.

## Navigation

| Document | Purpose |
|---|---|
| [`DESIGN.md`](DESIGN.md) | Theme tokens (10 palettes), `src/ui/` contract, breakpoints, motion inventory |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Detailed crate boundaries, data structures, 4-clock invariants, 4-platform 3D design |

## Licensing

Dual-licensed under MIT (`LICENSE-MIT`) and Apache 2.0 (`LICENSE-APACHE`), preserving upstream SlimeVR copyright attribution requirements when redistributing.
