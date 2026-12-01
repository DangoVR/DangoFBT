# Architecture Specification — SlimeVR-Rust (`TSX + Rust` Single-Process NSH)

## 1. Executive Architectural Decisions

### 1.1 Why `TSX + Rust` (`nshm` Mixed Mode) — And Where the Exact Line Sits
SlimeVR (`server-rewrite`) has two halves with radically different workloads:
- **Backend & Real-Time Math (~43.5k LoC Kotlin + C++)**: Hardware UDP/HID/Serial I/O, 500 Hz 61-bone FK/CCD-IK solver, Stay Aligned, calibration state machines, OSC/VMC/SolarXR external protocols, and disk profile migrations.
- **UI Presentation (~54.5k LoC across 304 `.tsx` files)**: 17 onboarding screens, 19 settings pages, searchable preferences, tracker cards/tables, wizards, checklists, and 10 Tailwind themes.

We adopt **NSH Mixed Mode (`App.tsx` + `ext/slimevr-native` linking the pure-Rust workspace)** with a **Rust-Heavy Core / Thin TSX View** split:
1. **Single-Process Direct Engine**: NSH desktop widgets and QuickJS share a process with the Rust engine; the app has no internal WebSocket or FlatBuffers hop. Android is a planned target.
2. **Zero High-Frequency JS Crossing**:
   - **3D Skeleton & IMU Viewports (`slimevr.viewport3d`)** are registered in Rust for Windows, Linux and macOS. They read the 3-slot `ArcSwap<PoseFrame>` directly in Rust. Bone transforms do not enter QuickJS.
   - **Overview & Settings State** crosses to TSX only as coalesced **10 Hz** (or 90 Hz developer fast-mode) **subscriber-relative delta batches** (`upserts` + `removed` keyed by stable tracker ID). Idle screens cause **0 JS calls/sec**.
   - **2D Diagnostics** currently sample the low-rate TSX overview when the Tracker/Dongle detail pages are active. This stream is not raw IMU capture; distinct raw sources remain open.
3. **Native TSX Presentation**: NSH signals and retained views preserve the separation between screen composition and Rust domain state. Shared components use the semantic tokens in `theme.json`.
4. **Headless Host**: The `slimevr-server` binary in `slimevr-host` runs without NSH, QuickJS or `wgpu`. It accepts `--config-dir`, `--udp-port` and `--no-ipc`; enable Cargo features `hid,serial` for USB HID and serial. `ReplayJournal` and `ReplayRunner` are engine library APIs, not CLI commands.

---

## 2. Workspace Crate Graph & Dependency Rules

```text
slimevr-rust/
├── Cargo.toml                     # Pure-Rust workspace (compiles & tests standalone via `cargo test`)
├── nsh.json                       # NSH Mixed app manifest ("dependencies": { "slimevr-native": ... })
├── theme.json                     # Default SlimeVR dark/light shadcn cssVars tokens
├── App.tsx / App.test.tsx         # NSH TSX root entry & headless integration test
├── src/                           # NSH TSX presentation layer (NO domain math, NO wire protocols)
│   ├── ui/                        # Styled wrappers around `nsh/base` + 10 theme presets + SVG icons
│   ├── store/                     # `signal()` mirrors over `slimevr-native` + Fluent rich-text helper
│   └── pages/                     # Disjoint page slices: home, onboarding, calibration, tracker, settings, checklist
├── ext/
│   └── slimevr-native/            # `#[native_module("slimevr-native")]` + `#[native_components(...)]`
└── crates/
    ├── slimevr-domain/            # Leaf: 61-bone topology, typed spaces, IDs, clocks, commands (`#![forbid(unsafe_code)]`)
    ├── slimevr-solver/            # Stay Aligned, Filtering, 61-bone FK/CCD-IK, StepMounting, HeightCal (`#![forbid(unsafe_code)]`)
    ├── slimevr-state/             # Registries, WOM/timeout watchdogs, Checklist, JSON/YAML migrations (`#![forbid(unsafe_code)]`)
    ├── slimevr-engine/            # Deterministic Sans-I/O `TrackingCore` + replay journal (`#![forbid(unsafe_code)]`)
    ├── slimevr-protocol/          # Sans-I/O codecs: UDP 6969, HID v2/v3, SolarXR FlatBuffers, OSC/OSCQuery, VMC/VRM, BVH
    ├── slimevr-host/              # Runtime threads, 3-slot ArcSwap pool, HID/serial and network I/O, CLI
    └── slimevr-viewport/          # Custom `wgpu = "29"` + `gltf` rigid-mesh/line renderer & camera (`#![forbid(unsafe_code)]`)
```

**Strict Acyclic Invariants**:
- `slimevr-domain`, `slimevr-solver`, `slimevr-state`, `slimevr-engine`, and `slimevr-protocol` are **100% Sans-I/O** (no Tokio, no sockets, no filesystem paths, no `unsafe` in handwritten Rust).
- Wire types (generated SolarXR FlatBuffers, OSC packets, raw HID bytes, serde JSON DTOs) are private to `slimevr-protocol` and `slimevr-state`; they NEVER appear in `slimevr-domain` or `EngineHandle`.
- Capability separation: `EngineHandle` (given to UI and RPC readers) can read snapshots and submit user `Command`s; only `RunningServer::mint_ingress` grants `IngressPort` to hardware drivers and bidirectional pose bridges (SteamVR driver, VRChat OSC input, VMC input).

---

## 3. Core Domain, Clocks & Subtle Behavioral Invariants

### 3.1 Four Strictly Decoupled Clocks
1. **Hardware Arrival Clock (`CaptureTime`)**: Stamped as soon as a UDP datagram or 64-byte USB HID report arrives, *before* channel queuing. Drives:
   - **Stay Aligned clock**: Evaluates every **distinct `RawRotation`** (raw wire quaternion before twin-polarity sign flip) and caps per-update elapsed time at **`500 ms`** so sleep gaps do not accumulate into large jumps. After a `ContinuityGap`, rebases the timing anchor with **0 yaw budget** on the resumed sample while preserving `accumulated_yaw_rad`. Candidate yaw steps (`0`, `+budget`, `-budget`) are scored on each candidate's own calibrated quaternion using **non-periodic scalar weighted absolute angular residuals** (`10.0 * rest + 2.0 * center + 1.0 * neighbor`; never wrap weighted cost into `Angle`!).
   - **Transport Liveness & WOM**:
     - UDP (`6969` big-endian): `5 s` silence → `TimedOut`; `15 s` configurable → `Disconnected`.
     - SlimeNRF HID (`1209:7690`, `4E76:D2xx`; `SERVER_HELLO` `00 CC 03 01 00`; byte 1 == `205` selects v3 variable bundle, else legacy 16B×4): after `2 s` packet silence, classify as `Sleeping` iff last packet arrived within `[wom_deadline - 3 s, ∞)`, else `TimedOut`.
2. **Skeleton Solver Clock (`PoseTime`, 500 Hz Active / 10 Hz Idle)**:
   - Dedicated thread on an absolute monotonic `2 ms` grid (`100 ms` when zero active bone inputs). Slots lagging by `> 0.5 ms` are skipped without catch-up bursts. The engine replay API can reproduce recorded admission batches; the headless daemon does not write a replay journal.
   - Ordered zero-allocation passes over `[BoneState; 61]`:
     1. *Input passes*: `Filtering` (pose-time resampling, up to `50 ms` smoothing, up to `30 ms` × `1.4` arm prediction, `0.8 s` log extrapolation cap) → `HeadPositionFallback` → `Fallback` → `Spine` → `Neck` → `DirectLink` → `Arms` → `Fingers` → `Toes` → `Constraint`.
     2. *FK + Pre-IK Velocity*: `head = parent.tail + parent.rot * head_offset`, `tail = head + rot * tail_offset`.
     3. *FK passes*: `Localizer` (mocap mode) → `FootPlant` → `ToeSnap`.
     4. *Target passes*: `PositionalTracker` → `SkatingCorrection` → `FloorClip`.
     5. *IK*: Constrained CCD IK (`2 mm` stop or `100` iterations).
     6. *Post-IK*: `UpperLegsTwist` (**updates `output_orientation` only; `head`/`tail` endpoints stay untouched!**) → `PostIkVelocity`.
3. **3D Viewport Clock (40 Hz Pose Staging / 30 or 60 fps Display)**:
   - Active viewport copies `[BoneState; 61]` into its own `StagedSkeletonPose` inside `EngineHandle::with_latest_pose` at 40 Hz and immediately drops the borrow so a backgrounded/stalled window can NEVER pin all 3 `ArcSwap` solver slots. Draws at 30 fps idle, 60 fps hovered/interacting, or display rate in fast mode; 0 fps when hidden/minimized.
4. **UI & External Bridge Clocks**:
   - TSX overview delta stream: **10 Hz** normal (`90 Hz` debug fast mode).
   - OSC/VMC use a topology subscription with lag resync and read the latest solved pose. `SlimeVRRpc` uses Unix/Winsock `AF_UNIX` and a little-endian `u32` total length up to 256 KiB. The WebSocket on `:21110` sends periodic data feeds; `SlimeVRRpc` handles driver sessions.
   - The seekable BVH recorder queues solved frames in order rather than polling the latest pose. It patches the frame count and mean interval on close.

### 3.2 3D Rendering and Platform Presentation
- **Why custom `wgpu = "29"` + `gltf` instead of `threers`**:
  - SlimeVR only draws two simple rigid scenes (`body.glb` 61 unskinned rigid parts / 4px colored lines + radial fade grid; `tracker.gltf` / `extension.gltf` / `butterfly_slime.gltf` + axes + 2 arrows).
  - `threers` `v0.1.2` requires `rust-version = "1.99"`, `wgpu 30` with vendored patches, and owns its own `CommandEncoder` submission, conflicting with NSH's `wgpu = "29"` (`rust-version = "1.97"`).
  - Furthermore, on NSH `v0.7.2` `nsh-gpu` does not exist, and on NSH `main` (`1fd5b20`) `MountItem::GpuView` is **unimplemented on Windows and Android**.
- **Unified Native Component (`"slimevr.viewport3d"`)**:
  - **Windows (Tier 1)**: Offscreen `wgpu` renders into shared DXGI textures on the DX12 path, with readback available when sharing is unavailable. Direct2D presents into the retained native component without a child `HWND`, so popovers and dialogs can overlay the viewport.
  - **Linux (Tier-1)**: GTK4 `NativeComponent` presenting double-buffered `GdkMemoryTexture` from async offscreen `wgpu` (works identically on Wayland & X11; optional `gpu_view()` fast-path when running on NSH `main`).
  - **macOS (compile-verified)**: `NSView` + `CAMetalLayer` with a direct `wgpu::Surface`. Native runtime and packaging remain unverified.
  - **Android (planned)**: A same-process `ForegroundService` will own `RunningServer`, USB permissions and Wi-Fi/CPU wake locks. The planned viewport mounts a `TextureView`, with a `Bitmap` fallback.

### 3.3 Localization & Persistence Compatibility
- **Fluent `.ftl` in Rust**: `ext/slimevr-native` embeds `fluent-bundle` + `unic-langid` over upstream `gui/app/public/i18n/*/translation.ftl` (25+ locales + optional `override.ftl`), returning structured `UiLocaleSpan[]` so plural rules, selectors, `.label`/`.placeholder` attributes, and `<docs>`/`<discord>` rich links work identically without duplicating FTL parsers in QuickJS.
- **Persistence**: The app writes versioned split JSON and supports explicit import of classic `vrconfig.yml` (`modelVersion >= 14`) and v22 directories. Writes use per-document atomic replacement, with `500 ms` debounce and a `2 s` max dirty window. Imported fields can diverge between disk and the running engine; see configuration gaps.
- **AutoBone**: Neither implementation has a working optimizer.
