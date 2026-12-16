# Architecture Specification — DangoFBT (`TSX + Rust` Single-Process NSH)

## 1. Executive Architectural Decisions

### 1.1 Why `TSX + Rust` (`nshm` Mixed Mode) — And Where the Exact Line Sits
SlimeVR (`server-rewrite`) has two halves with radically different workloads:
- **Backend & Real-Time Math (~43.5k LoC Kotlin + C++)**: Hardware UDP/HID/Serial I/O, 500 Hz 61-bone FK/CCD-IK solver, Stay Aligned, calibration state machines, OSC/VMC/SolarXR external protocols, and disk profile migrations.
- **UI Presentation (~54.5k LoC across 304 `.tsx` files)**: 17 onboarding screens, 19 settings pages, searchable preferences, tracker cards/tables, wizards, checklists, and 10 Tailwind themes.

We adopt **NSH Mixed Mode (`App.tsx` + `ext/dangofbt-native` linking the pure-Rust workspace)** with a **Rust-Heavy Core / Thin TSX View** split:
1. **Single-Process Direct Engine**: NSH desktop/mobile widgets and QuickJS share a process with the Rust engine; the app has no internal WebSocket or FlatBuffers hop.
2. **Zero High-Frequency JS Crossing**:
   - **3D viewports (`dangofbt.viewport3d`)** run in Rust on Windows, Linux, macOS, and Android. Live skeletons read `PosePool`; IMU views read native tracker data. Calibration examples sample `GuideMotion` on the native clock with a fixed reference body and camera. They share the live skeleton's mesh and projected fallback, but never consume or publish wearer poses. Bone transforms do not enter QuickJS.
   - **Overview & Settings State** crosses to TSX as subscriber-relative deltas, with upserts and removals keyed by tracker or dongle ID. Unchanged snapshots emit no delta; subscribers still check for changes.
   - **2D Diagnostics** stream source-timestamped Raw Rotation, Adjusted Rotation, Raw Acceleration, and Linear Acceleration IMU samples decimated at the native boundary, plus display-density receiver RSSI/loss/gap series (`sampleVisibleSeries`) backed by full retained history.
3. **Native TSX Presentation**: NSH signals and retained views preserve the separation between screen composition and Rust domain state. Shared components use the semantic tokens in `theme.json`.
4. **Headless Host**: The `dangofbt-server` binary in `dangofbt-host` runs without NSH, QuickJS or `wgpu`. It accepts `--config-dir`, `--udp-port`, `--ws-port`, `--no-ipc`, and `--no-compat`; enable Cargo features `hid,serial` for USB HID and serial. `ReplayJournal` and `ReplayRunner` are engine library APIs, not CLI commands.

---

## 2. Workspace Crate Graph & Dependency Rules

```text
DangoFBT/
├── Cargo.toml                     # Pure-Rust workspace (compiles & tests standalone via `cargo test`)
├── nsh.json                       # NSH Mixed app manifest ("dependencies": { "dangofbt-native": ... })
├── theme.json                     # Default DangoFBT dark/light shadcn cssVars tokens (`dango-dark` / `hanami`)
├── App.tsx / App.test.tsx         # NSH TSX root entry & headless integration test
├── src/                           # NSH TSX presentation layer (NO domain math, NO wire protocols)
│   ├── ui/                        # Styled wrappers around `nsh/base` + 4 DangoFBT palettes + SVG icons
│   ├── store/                     # `signal()` mirrors over `dangofbt-native` + Fluent rich-text helper
│   └── pages/                     # Disjoint page slices: home, onboarding, calibration, tracker, settings, checklist
├── ext/
│   └── dangofbt-native/           # `#[native_module("dangofbt-native")]` + `GpuRegistry`
├── android/                       # Android Java runtime glue (`dev.dangovr.dangofbt.android.*`) + `dangofbt-android-glue.jar`
└── crates/
    ├── dangofbt-domain/           # Leaf: 61-bone topology, typed spaces, IDs, clocks, commands (`#![forbid(unsafe_code)]`)
    ├── dangofbt-solver/           # HeadingEstimator (6-axis drift stabilization), Filtering, 61-bone FK/CCD-IK, StepMounting, HeightCal (`#![forbid(unsafe_code)]`)
    ├── dangofbt-state/            # Registries, WOM/timeout watchdogs, Checklist, JSON/YAML migrations (`#![forbid(unsafe_code)]`)
    ├── dangofbt-engine/           # Deterministic Sans-I/O `TrackingCore`, replay journal and 3-slot `PosePool` (`#![forbid(unsafe_code)]`)
    ├── dangofbt-protocol/         # Sans-I/O codecs: UDP 6969, HID v2/v3, SolarXR FlatBuffers, OSC/OSCQuery, VMC/VRM, BVH
    ├── dangofbt-host/             # Runtime threads, pose publication, HID/serial and network I/O, CLI
    ├── dangofbt-bindings-provider/ # In-process OpenVR input library
    ├── dangofbt-openvr-driver/    # OpenVR tracker driver and C++ ABI adapter
    ├── openvr-overlay/            # Standalone OpenVR session, panel placement, textures and controller input
    ├── nsh-overlay/               # Windowless NSH root, input, GPU sharing and RGBA composition
    ├── dangofbt-overlay/          # Dashboard and guidance layout, localized panels and 3D demonstrations
    └── dangofbt-viewport/         # Custom `wgpu = "30"` + `gltf` rigid-mesh/line renderer & camera (`#![forbid(unsafe_code)]`)
```

**Strict Acyclic Invariants**:
- `dangofbt-domain`, `dangofbt-solver`, `dangofbt-engine`, and `dangofbt-protocol` are **100% Sans-I/O** (no Tokio, no sockets, no filesystem I/O, no `unsafe` in handwritten Rust; enforced by `scripts/check_boundaries.py`). `dangofbt-state` owns local JSON/YAML profile persistence (`std::fs`) while remaining free of network/async dependencies.
- Wire types (generated SolarXR FlatBuffers, OSC packets, raw HID bytes, serde JSON DTOs) are private to `dangofbt-protocol` and `dangofbt-state`; they NEVER appear in `dangofbt-domain` or `EngineHandle`.
- Capability separation: `EngineHandle` (given to UI and RPC readers) can read snapshots and submit user `Command`s; only `RunningServer::mint_ingress` grants `IngressPort` to hardware drivers and bidirectional pose bridges (SteamVR driver, VRChat OSC input, VMC input).

---

## 3. Core Domain, Clocks & Subtle Behavioral Invariants

### 3.1 Four Strictly Decoupled Clocks
1. **Hardware Arrival Clock (`CaptureTime`)**: Stamped as soon as a UDP datagram or 64-byte USB HID report arrives, *before* channel queuing. Drives **Transport Liveness & WOM**:
     - UDP (`6969` big-endian): `5 s` silence → `TimedOut`; `15 s` configurable → `Disconnected`.
     - SlimeNRF HID (`1209:7690`, `4E76:D2xx`; `SERVER_HELLO` `00 CC 03 01 00`; byte 1 == `205` selects v3 variable bundle, else legacy 16B×4): after `2 s` packet silence, classify as `Sleeping` iff last packet arrived within `[wom_deadline - 3 s, ∞)`, else `TimedOut`.
2. **Skeleton Solver Clock (`PoseTime`, 500 Hz Active / 10 Hz Idle)**:
   - Dedicated thread on an absolute monotonic `2 ms` grid (`100 ms` when zero active bone inputs). Slots lagging by `> 0.5 ms` are skipped without catch-up bursts. The engine replay API can reproduce recorded admission batches; the headless daemon does not write a replay journal.
   - Ordered zero-allocation passes over `[BoneState; 61]`:
     1. *Input passes*: `Filtering` (pose-time resampling, up to `50 ms` smoothing, up to `30 ms` × `1.4` arm prediction per sample, up to half the previous lead, `25°` total lead cap) → `HeadPositionFallback` → `Fallback` → `Spine` → `Neck` → `DirectLink` → `Arms` → `Fingers` → `Toes` → `Constraint`.
     2. *FK + Pre-IK Velocity*: `head = parent.tail + parent.rot * head_offset`, `tail = head + rot * tail_offset`.
     3. *FK passes*: `Localizer` (mocap mode) → `FootPlant` → `ToeSnap`.
     4. *Target passes*: `PositionalTracker` → `SkatingCorrection` → `FloorClip`.
     5. *IK*: Two-bone limbs use an analytical solve with constrained refinement. Small ankle targets ease in the knee correction over the first `2 mm`. For an extended leg resting on its heel, floor contact sets a minimum height without fixing horizontal reach. The shin pivots around the tracked knee first. At the knee limit, the whole leg pivots at the hip for the remaining lift. Explicit position targets retain the full solve. Remaining chains use constrained CCD (`2 mm` stop or `100` iterations).
     6. *Post-IK*: `UpperLegsTwist` (**updates `output_orientation` only; `head`/`tail` endpoints stay untouched!**) → `PostIkVelocity`.
   - **Synchronized 6-Axis Heading Pass (`50 Hz`, `ALIGN_LAG = 60 ms`)**: Every 10 solver ticks, `step_heading_slot` samples raw tracker orientations, accelerations, and positions from `TimedHistory` at `PoseTime - 60 ms` (admitting reliable 6DoF `Driver` HMD trackers into scratch as an optical reference) and runs `HeadingEstimator` (Factors A/B/D/E/C) after `solver.step`, updating `TrackerCalibration::accumulated_yaw_rad`, `continuous_calibration_sigma_deg`, `mounting_mismatch_deg`, and persisted sensor-frame `jointAxes` (`devices.json`, captured during mounting calibration and preserved across Continuous Calibration toggles, Yaw/Full resets, and brief disconnects).
3. **3D Viewport Clock (Demand Rendering / Up to 40 Hz Pose Staging)**:
   - A skeleton presenter briefly borrows the latest pose through `EngineHandle::with_latest_pose` and copies the bones into `StagedSkeletonPose` only if they changed visually. A 25 ms minimum interval limits staging; it does not guarantee a frame rate. [`PosePool`](../crates/dangofbt-engine/src/pose_pool.rs#L22) uses three `RwLock<PoseFrame>` slots with atomic reservations and permits at most two reader pins.
   - Active views sample at 25 ms intervals (66 ms when throttled). A changed scene requests one frame through `GpuWaker` and waits for NSH to consume it. Camera input and layout changes invalidate the view directly. A paused view or held guide stops sampling. Hiding or minimizing the desktop window unmounts the previews. Debug fast mode changes overview cadence, not viewport cadence.
4. **UI & External Bridge Clocks**:
   - TSX overview deltas use a 10 Hz normal cadence, plus immediate polls for selected transitions such as command refresh. Fast mode requests 90 Hz host projection, with periodic NSH polling on a 16 ms timer per listener. Background mode gates bridge checks to 1 Hz, though the NSH timer wakes every 250 ms.
   - OSC/VMC use a topology subscription with lag resync and read the latest solved pose. Desktop IPC listens concurrently on primary `DangoFBTRpc` and non-fatal compatibility `SlimeVRRpc` (Unix/Winsock `AF_UNIX`, little-endian `u32` total length up to 256 KiB). SolarXR WebSocket listens on default `:21115` with a non-fatal compatibility listener on `:21110`, sharing the same `DriverRegistry`. See [SOLARXR_RPC.md](SOLARXR_RPC.md) for the wire contract.
   - The seekable BVH recorder queues solved frames in order rather than polling the latest pose. It patches the frame count and mean interval on close.

### 3.2 3D Rendering and Platform Presentation
[Viewport3D](../src/components/Viewport3D.tsx) uses NSH `gpuView` on Windows, Linux, macOS and Android. [NSH v0.10.0](https://github.com/longbridge/nsh/releases/tag/v0.10.0) includes `GpuWaker`. The [native extension](../ext/dangofbt-native/Cargo.toml) and SteamVR overlay pin the same `0.10.0` crates from crates.io as the release CLI’s generated runner. A second copy of `nsh-core` would give the extension and runner incompatible registry types.
- [Scene](../ext/dangofbt-native/src/viewport_scene.rs) owns the camera and samples a live skeleton, a selected tracker or a procedural calibration example. Multiple guide cameras share a run clock. TSX sends settings and cumulative input so coalescing intermediate pointer events does not discard motion.
- [Viewport](../ext/dangofbt-native/src/gpu_viewport.rs) encodes into the host's target. NSH owns device creation, submission, polling, clipping and presentation. Windows uses Direct2D without a child window; NSH chooses shared textures or readback.
- SteamVR panels run in a child process of the same executable. The native module dispatches `--overlay` before NSH checks for an existing desktop instance. The desktop sends localized panel state and validates selections. The child owns its OpenVR client, NSH root, playback clock and guide renderer. Bone poses stay in Rust.
- [The renderer](../crates/dangofbt-viewport/src/gpu_renderer.rs) shares glTF geometry, textures and pipelines between views on the same host device and output format. Each view owns its camera, instance buffers and depth/MSAA attachments. The last view releases shared scene resources. NSH controls the lifetime of the device.
- `scripts/package-windows.ps1` builds with a [local NSH engine patch](../scripts/patches/nsh-gpu-memory.patch). The preview device uses baseline features, at most 4,096 non-sampler bindings and 4–16 MiB allocation blocks. After the last view unmounts, the render thread polls until submissions and callbacks finish. It then sleeps for up to 30 seconds, retaining the device and queue for a return from settings or calibration. Reopening during that interval avoids adapter and device initialization but still rebuilds the scene. A lost device cannot be reused. On timeout the thread releases the device; shutdown interrupts the wait. For the same policy in `nsh run` or `nsh test --target windows`, run `.\scripts\prepare-nsh-gpu.ps1` first, then remove `target\nsh-gpu.toml` afterwards. The Cargo checkout stays untouched.
- The Windows preview uses the system FXC compiler. All draws are direct, so the device skips wgpu’s indirect validation compute pipeline. Restore `VALIDATION_INDIRECT_CALL` before introducing indirect commands. Shader Model 6 features require changing the compiler and bundling DXC again.
- The renderer draws directly at the pixel dimensions NSH supplies, up to 4,096 pixels per edge. The nominal 48 MiB attachment budget guides the choice between 4× and 1× MSAA. It does not cap GPU memory use. NSH owns the output surfaces separately.
- The app limits software projections and offscreen previews to 2,048 pixels per edge and 1,572,864 pixels total. These limits do not apply to NSH targets.
- A render failure triggers a bounded software projection immediately. Hosts that never report a GPU result get the same fallback after 1.5 seconds of nonzero layout. A GPU frame supersedes the projection, which shares the same input, pose and IMU data.

### 3.3 Localization & Persistence Compatibility
- **Fluent `.ftl` in Rust**: `ext/dangofbt-native` parses `assets/i18n/*/translation.ftl` (30 locales + optional `override.ftl`), injecting runtime brand terms (`-app-name = DangoFBT`, `-bundled-driver-name = dangofbt`) and returning structured `UiLocaleSpan[]` so plural rules, selectors, `.label`/`.placeholder` attributes, and `<docs>` rich links work identically without duplicating FTL parsers in QuickJS.
- **Persistence & Upgrade Migration**: The app stores versioned split JSON under `<config_root>/dangofbt` (automatically and non-destructively copying existing legacy `slimevr-rust` config on first launch via `config_migration.rs`) and supports explicit atomic import of SlimeVR classic `vrconfig.yml` (`modelVersion >= 14`) and v22 directories into both the running engine and disk store with rollback on failure. Writes coalesce adjacent same-profile snapshots in `SaveQueue` and use per-document atomic replacement with `500 ms` debounce and a `2 s` max dirty window.
- **Step mounting**: The engine pairs each device’s acceleration with its attitude at observation time. The solver keeps provisional results in one attempt, then checks device identity and alignment at application. `StepProgress` carries instructions and per-bone outcomes to both the page and the quick-reset modal. The recorded motion never crosses QuickJS. The calibration guide describes the independent heading and bone-length measurements.
- **Local AutoBone (`AutoBone` optimizer)**: Runs locally via `ext/dangofbt-native` and NSH UI (`BodyProportionsAutoPage`), backed by `dangofbt_solver::autobone` and `dangofbt-host`'s persistent worker, and is also exposed over SolarXR WebSocket RPC (`AutoBoneProcessRequest` / `AutoBoneApplyRequest` / `AutoBoneCancelRecordingRequest` / `AutoBoneEpochResponse`).
