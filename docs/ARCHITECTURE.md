# Architecture Specification — SlimeVR-Rust (`TSX + Rust` Single-Process NSH)

## 1. Executive Architectural Decisions

### 1.1 Why `TSX + Rust` (`nshm` Mixed Mode) — And Where the Exact Line Sits
SlimeVR (`server-rewrite`) has two halves with radically different workloads:
- **Backend & Real-Time Math (~43.5k LoC Kotlin + C++)**: Hardware UDP/HID/Serial I/O, 500 Hz 61-bone FK/CCD-IK solver, Stay Aligned, calibration state machines, OSC/VMC/SolarXR external protocols, and disk profile migrations.
- **UI Presentation (~54.5k LoC across 304 `.tsx` files)**: 17 onboarding screens, 19 settings pages, searchable preferences, tracker cards/tables, wizards, checklists, and 10 Tailwind themes.

We adopt **NSH Mixed Mode (`App.tsx` + `ext/slimevr-native` linking the pure-Rust workspace)** with a **Rust-Heavy Core / Thin TSX View** split:
1. **Single-Process Direct Engine**: No JVM, no Electron/Chromium, no internal WebSocket, no internal FlatBuffers serialization. The packaged binary runs native OS widgets (`Win32/Direct2D`, `GTK4`, `AppKit`, `Android Views`) + a tiny QuickJS context (~few MiB) + our Rust engine in the **same process**.
2. **Zero High-Frequency JS Crossing**:
   - **3D Skeleton & IMU Viewports (`slimevr.viewport3d`)** are registered in Rust via `#[native_components(windows|linux|macos|android)]`. They read the 3-slot lock-free `ArcSwap<PoseFrame>` directly in Rust at 40 Hz and render with `wgpu` at 30/60 Hz. **Not a single bone quaternion ever enters QuickJS.**
   - **Overview & Settings State** crosses to TSX only as coalesced **10 Hz** (or 90 Hz developer fast-mode) **subscriber-relative delta batches** (`upserts` + `removed` keyed by stable tracker ID). Idle screens cause **0 JS calls/sec**.
   - **2D Scopes & Radio Charts** buffer 250 Hz / 100 ms samples in Rust bounded rings and push pre-decimated plot slices at **20 fps** only while the Tracker/Dongle detail page is mounted (`Stop` token cancels immediately on unmount).
3. **Massive Porting Leverage & 120 ms HMR**: Keeping the 304 UI files in TSX with Tailwind semantic tokens (`theme.json`) preserves upstream screen organization, layout classes, and form logic (adapting React hooks to NSH's run-once `signal()`/`computed()`/`<If>`/`<Each>`/`<List>`), while giving UI developers ~120 ms hot reload without recompiling Rust.
4. **Pure-Rust Headless Escape Hatch**: `crates/slimevr-host` builds `slimevr-server` (`--headless` / `replay`) with **zero NSH, zero QuickJS, and zero `wgpu` dependencies**.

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
    ├── slimevr-host/              # Runtime threads, 3-slot ArcSwap pool, hidapi/serial/Tokio sockets, Android service, CLI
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
   - Dedicated thread on an absolute monotonic `2 ms` grid (`100 ms` when zero active bone inputs). Slots lagging by `> 0.5 ms` (`< 1.5 ms` spacing) are skipped without catch-up bursts and recorded in replay journals so live and offline runs match.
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
   - External bridges (`SlimeVRRpc` Unix/Winsock `AF_UNIX` stream with LE `u32` total-length prefix up to 256 KiB; SolarXR WebSocket `:21110`; VRChat OSC `9000/9001` + OSCQuery HTTP + mDNS `224.0.0.251:5353`; VMC `39539/39540`): use `BridgeOutputReader` which guarantees **ordered reliable topology transitions** (`BridgeTopology` with explicit lag-resync) paired with coalesced latest poses at each client's requested interval.
   - Seekable BVH recorder: reads from a dedicated ordered `BvhFrameTap` (never latest-value polling) and patches frame count + mean interval on close.

### 3.2 3D Rendering & 4-Platform Presentation (`slimevr-viewport` + `ext/slimevr-native`)
- **Why custom `wgpu = "29"` + `gltf` instead of `threers`**:
  - SlimeVR only draws two simple rigid scenes (`body.glb` 61 unskinned rigid parts / 4px colored lines + radial fade grid; `tracker.gltf` / `extension.gltf` / `butterfly_slime.gltf` + axes + 2 arrows).
  - `threers` `v0.1.2` requires `rust-version = "1.99"`, `wgpu 30` with vendored patches, and owns its own `CommandEncoder` submission, conflicting with NSH's `wgpu = "29"` (`rust-version = "1.97"`).
  - Furthermore, on NSH `v0.7.2` `nsh-gpu` does not exist, and on NSH `main` (`1fd5b20`) `MountItem::GpuView` is **unimplemented on Windows and Android**.
- **Unified Native Component (`"slimevr.viewport3d"`)**:
  - **Windows (Tier-1)**: Offscreen `wgpu` MSAA render → 2-slot async mapped readback → `NativeComponent::draw` updates a retained **Direct2D bitmap**. Clips cleanly under NSH popovers/dialogs/menus (avoiding Win32 child-`HWND` airspace bugs). Note: because NSH Windows `NativeComponent::pointer` forwards left-button presses, wire camera pan to `Shift + Left-Drag` (and optional HUD pan toggle) in addition to wheel zoom and left-drag orbit, plus verify right-drag on the wrapper `<View>`.
  - **Linux (Tier-1)**: GTK4 `NativeComponent` presenting double-buffered `GdkMemoryTexture` from async offscreen `wgpu` (works identically on Wayland & X11; optional `gpu_view()` fast-path when running on NSH `main`).
  - **macOS**: `NSView` + `CAMetalLayer` direct `wgpu::Surface` presentation.
  - **Android**: Same-process `ForegroundService` owns `RunningServer`, USB permissions (`UsbManager`), and Wi-Fi/CPU wake locks; UI `NshComponent` mounts a `TextureView` (`ANativeWindow` Vulkan surface, with 2-slot `Bitmap` fallback), incrementing `Generation` on Activity rotation/pause without disturbing tracking.

### 3.3 Localization & Persistence Compatibility
- **Fluent `.ftl` in Rust**: `ext/slimevr-native` embeds `fluent-bundle` + `unic-langid` over upstream `gui/app/public/i18n/*/translation.ftl` (25+ locales + optional `override.ftl`), returning structured `UiLocaleSpan[]` so plural rules, selectors, `.label`/`.placeholder` attributes, and `<docs>`/`<discord>` rich links work identically without duplicating FTL parsers in QuickJS.
- **Config Compatibility**: Exact read/write compatibility with `global.json` (v1), `settings/<profile>.json` (v2), `user/<profile>.json` (v1), `devices.json` (v2), and one-time `vrconfig.yml` (`modelVersion >= 14`) import. Temp-file + fsync + atomic rename per document, flushing old profile before switching selector, with `500 ms` debounce and `2 s` max dirty window.
- **AutoBone**: The current screens match `server-rewrite` (`476d8158`) parity (RPC schema reservation, availability state, and UI wizard screens). Full AutoBone pose recording + epoch gradient-descent optimization is isolated behind `slimevr-solver::autobone` for later implementation.
