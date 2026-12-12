# SlimeVR-Rust (`server-rewrite` → Rust + NSH)

> **Third-party project Notice:** This is an independent third-party Rust + NSH rewrite compatible with the SlimeVR ecosystem. It is **not** produced, endorsed, affiliated with, or supported by SlimeVR B.V. or the SlimeVR project. See the [disclaimer](#disclaimer) below.

Rewrite of [`SlimeVR/SlimeVR-Server`](https://github.com/SlimeVR/SlimeVR-Server) (`server-rewrite` branch, reference commit `476d8158`) built in **Rust** and **Native Shell (`longbridge/nsh`)** using the **TSX + Rust (`nshm` Mixed) single-process architecture**.

## Key Properties

- **Single-process desktop app**: NSH views talk in-process to `slimevr-host` through `ext/slimevr-native`. Windows and Linux are the primary targets. macOS builds, tests, and packages on Apple silicon. `scripts/package-android.ps1` builds an Android APK for arm64-v8a and x86_64.
- **Rust tracking and device I/O**: Wi-Fi UDP (`6969`), SlimeNRF USB HID (v2/v3), serial console, local `.bin` ESP OTA, a 500 Hz 61-bone FK/CCD-IK solver, Continuous Calibration, VRChat OSC/OSCQuery, VMC, and BVH recording. External interfaces include `SlimeVRRpc` (`AF_UNIX`) with a bundled Rust OpenVR tracker driver (`slimevr_rust`) and windowless SteamVR bindings provider, plus SolarXR over WebSocket (`:21110`).
- **Native pose delivery**: The skeleton viewport reads the latest solved 61-bone pose from a preallocated three-slot Rust `PosePool`. Pose frames do not cross QuickJS.
- **Native TSX UI**: Upstream React/Tailwind components (onboarding, settings, home cards/table, checklists, 10 palettes) map onto NSH TSX + Tailwind tokens (`src/ui/`, `src/pages/`).
- **Headless CLI**: `cargo run -p slimevr-host --bin slimevr-server` starts the standalone server without NSH, QuickJS or GPU dependencies. Add `--features hid,serial` before `--bin` for USB HID and serial. To replay a step calibration, use `cargo run -p slimevr-host --example replay_step -- <recording.tsv>`.

## Linux Flatpak

Install the local bundle with `flatpak install --user ./SlimeVR-Rust.flatpak`, then run `flatpak run io.slimevr_rust.SlimeVR`. The app uses GNOME 51, stores settings under `~/.var/app/io.slimevr_rust.SlimeVR/config/slimevr-rust`, and requests device access for HID receivers and serial trackers.

To build the bundle, install `org.gnome.Platform//51` from Flathub and run `scripts/package.sh --target linux --format flatpak`. Both the `.flatpak` and `.tar.gz` are written to `.nsh/out/`.

Run SteamVR once, then launch SlimeVR-Rust. It registers the driver for [native and Flatpak Steam](docs/STEAMVR.md#flatpak-on-linux). Use **Settings → Maintenance → Unregister** to stop automatic registration. USB access also requires the [udev rules](packaging/linux/99-slimevr-rust.rules) on the host.

## Navigation

| Document | Purpose |
|---|---|
| [`DESIGN.md`](DESIGN.md) | Theme tokens (10 palettes), `src/ui/` contract, breakpoints, motion inventory |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Crate boundaries, data structures, clock invariants and platform viewport design |
| [`docs/COMPLETED_FEATURES.md`](docs/COMPLETED_FEATURES.md) | Completed capabilities organized by subsystem |
| [`docs/UPSTREAM_DIFFERENCES.md`](docs/UPSTREAM_DIFFERENCES.md) | Confirmed upstream fixes, intentional improvements and current behavior differences |
| [`docs/STEAMVR.md`](docs/STEAMVR.md) | Plan for bundling a Rust bindings provider and OpenVR tracker driver |

## Licensing

Dual-licensed under MIT (`LICENSE-MIT`) and Apache 2.0 (`LICENSE-APACHE`), preserving upstream SlimeVR copyright attribution requirements when redistributing.

## Disclaimer

This project is an independent third-party rewrite compatible with the SlimeVR ecosystem. It is **not** produced, endorsed, affiliated with, or supported by SlimeVR B.V. or the SlimeVR project. The original [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server) is the work of [Eiren Rain](https://github.com/Eirenliel) and the [SlimeVR Contributors](https://github.com/SlimeVR/SlimeVR-Server/graphs/contributors) under the MIT and Apache 2.0 licenses kept unmodified in this directory (`LICENSE-MIT`, `LICENSE-APACHE`). "SlimeVR" is a trademark or registered trademark of SlimeVR B.V. and is referenced here solely for factual compatibility descriptions. Any issues with this build are not the responsibility of the SlimeVR project; for the official supported software, visit the [SlimeVR project](https://github.com/SlimeVR).
