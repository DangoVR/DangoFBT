# DangoFBT architecture

## 1. Desktop and headless processes

DangoFBT uses NSH Mixed Mode. `App.tsx` composes the interface, and three coarse-grained `ext/*` native modules connect it to the Rust workspace through `crates/dangofbt-native-core`: `ext/dangofbt-native` (engine session, Fluent localization, mobile glue, updater helper), `ext/dangofbt-viewport-nshm` (`SoftwareViewport` and `dangofbt.viewport3d`), and `ext/dangofbt-steamvr-nshm` (`SteamVrNative`, SteamVR overlays, and OpenVR driver hooks on Windows and Linux).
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
├── nsh.json                       # NSH Mixed app manifest pinning the three `ext/*` native modules
├── theme.json                     # Default DangoFBT dark/light shadcn cssVars tokens (`dango-dark` / `hanami`)
├── App.tsx / App.test.tsx         # NSH TSX root entry & headless integration test
├── src/                           # NSH TSX presentation layer (NO domain math, NO wire protocols)
│   ├── ui/                        # Styled wrappers around `nsh/base` + 10 DangoFBT palettes + SVG icons
│   ├── store/                     # `signal()` mirrors over `dangofbt-native` + Fluent rich-text helper
│   └── pages/                     # Disjoint page slices: home, onboarding, calibration, tracker, settings, checklist
├── ext/                           # Coarse-grained NSH native modules (excluded from root `Cargo.toml`)
│   ├── dangofbt-native/           # `#[native_module("dangofbt-native")]`: engine session, Fluent i18n, mobile glue, updater helper, Windows cdylib entry
│   ├── dangofbt-viewport-nshm/    # `#[native_module("dangofbt-viewport-nshm")]`: `SoftwareViewport` + `dangofbt.viewport3d` (D3D11 / `GpuView`)
│   └── dangofbt-steamvr-nshm/     # `#[native_module("dangofbt-steamvr-nshm")]` (`windows`/`linux`): SteamVR overlay, guidance, OpenVR driver hooks
├── android/                       # Android Java runtime glue (`dev.dangovr.dangofbt.android.*`) + `dangofbt-android-glue.jar`
└── crates/
    ├── dangofbt-domain/           # Leaf: 61-bone topology, typed spaces, IDs, `TransportPolicy`, clocks, commands (`#![forbid(unsafe_code)]`)
    ├── dangofbt-solver/           # HeadingEstimator (6-axis drift stabilization), Filtering, 61-bone FK/CCD-IK, StepMounting, HeightCal (`#![forbid(unsafe_code)]`)
    ├── dangofbt-state/            # Registries, WOM/timeout watchdogs, Checklist, JSON/YAML migrations (`#![forbid(unsafe_code)]`)
    ├── dangofbt-engine/           # Deterministic Sans-I/O `TrackingCore`, replay journal and 3-slot `PosePool` (`#![forbid(unsafe_code)]`)
    ├── dangofbt-protocol/         # Feature-gated Sans-I/O codecs: `udp`, `hid-{legacy,v3,legacy-ext,forward}`, `solarxr`, `ipc`, `osc-wire`, `osc`, `vmc`, `serial-ota`, `bvh` (`#![forbid(unsafe_code)]`)
    ├── dangofbt-host-core/        # Runtime substrate: `Control`, `CoreHandle`, `IngressPort`, `IngressTransport`/`EgressBridge`, `game_routing`, `recording`, `server_logs`, `network_profile`, `pose_waker`
    ├── dangofbt-transport-udp/    # Wi-Fi UDP 6969 & discovery 35903 tracker ingress
    ├── dangofbt-transport-slimenrf/ # SlimeNRF USB HID receiver & firmware worker (`legacy`, `v3`, `legacy-ext`, `hid`)
    ├── dangofbt-transport-hid-forward/ # Authenticated QUIC devices, discovery, machine identity and link metrics
    ├── dangofbt-bridge-solarxr/   # SolarXR RPC, desktop `AF_UNIX`/Winsock IPC (`ipc`), and WebSocket (`ws`) bridges
    ├── dangofbt-bridge-osc/       # VRChat OSC, OSCQuery HTTP + mDNS/Bonjour, binding trial, and config warnings
    ├── dangofbt-bridge-vmc/       # VMC pose bridge
    ├── dangofbt-device-tools/     # ESP ArduinoOTA firmware manager and USB serial console (`serial`)
    ├── dangofbt-steamvr/          # SteamVR status, bundled driver management, and in-process bindings provider integration
    ├── dangofbt-host/             # Feature-gated host assembly & facade (`RunningServer`, `ServerBuilder`, `EngineHandle`, `BridgeSupervisor`), BVH/config/Discord/gamepad, and `dangofbt-server` CLI
    ├── dangofbt-native-core/      # Shared non-NSH native substrate: `runtime_singleton`, `hooks`, `replay_mailbox`, `wire_core`, `viewport_presenter`, `ui_prefs`, DEFLATE Fluent `i18n`
    ├── dangofbt-bindings-provider/ # In-process OpenVR input library
    ├── openvr-chaperone/          # Pure-std OpenVR `openvrpaths.vrpath` and `chaperone_info.vrchap` universe lookup
    ├── dangofbt-openvr-driver/    # OpenVR tracker driver and C++ ABI adapter
    ├── dangofbt-overlay/          # Dashboard and guidance layout, localized panels and 3D demonstrations
    └── dangofbt-viewport/         # Custom `wgpu = "30"` + `gltf` rigid-mesh/line renderer & camera (`#![forbid(unsafe_code)]`)
```

On Windows and Linux, the `panel` feature of `dangofbt-overlay` uses [vr-overlay-rs](https://github.com/DangoVR/vr-overlay-rs). `openvr-overlay` manages the OpenVR session, placement, textures and controllers. `nsh-overlay` renders windowless NSH views and routes input. `openvr-desktop-mirror` captures the desktop window and forwards pointer events. The bindings provider uses `openvr-actions` for SteamVR input and application registration.

**Strict Acyclic Invariants**:
- `dangofbt-domain`, `dangofbt-solver`, `dangofbt-engine`, and `dangofbt-protocol` are **100% Sans-I/O** (no Tokio, no sockets, no filesystem I/O, `#![forbid(unsafe_code)]`; enforced by `scripts/check_boundaries.py`). Root `Cargo.toml` sets `dangofbt-protocol` to `default-features = false` so crates compile only the wire codecs they enable. `dangofbt-state` owns local JSON/YAML profile persistence (`std::fs`) while remaining free of network/async dependencies.
- Wire types (generated SolarXR FlatBuffers, OSC packets, raw HID bytes, serde JSON DTOs) are private to `dangofbt-protocol` and `dangofbt-state`; they NEVER appear in `dangofbt-domain` or `EngineHandle`.
- Domain transports, protocol bridges, and device tools (`dangofbt-transport-*`, `dangofbt-bridge-*`, `dangofbt-device-tools`, `dangofbt-steamvr`) depend on `dangofbt-host-core` and feature-selected `dangofbt-protocol` codecs rather than on each other; `dangofbt-host` wires them behind optional Cargo features.
- **Capability & Transport Extensibility**: `EngineHandle` (given to UI and RPC readers) can read snapshots and submit user `Command`s; only `RunningServer::mint_ingress` and `CoreHandle::mint_ingress` (via `IngressContext` / `EgressContext`) grant `IngressPort` to hardware drivers and bidirectional pose bridges. Additional transports and bridges attach before startup via `RunningServer::builder(options)` (`ServerBuilder::with_ingress(impl IngressTransport)` / `with_egress(impl EgressBridge)`). External transports persist devices under `HardwareTrackerId::External` (`ext:<scheme>:<id>`) and declare watchdog, checklist, AutoBone, and routing capabilities through `TransportOrigin::External(TransportPolicy)` (starting from `TransportPolicy::physical_imu()` or `TransportPolicy::external_bridge(...)`).
- The three `ext/*` NSH native modules share one runtime singleton, hook registry, replay mailbox, viewport presenter, and Fluent catalog via `dangofbt-native-core` without pulling `nsh-*` crates into the workspace. `ext/dangofbt-steamvr-nshm` declares `"targets": ["windows", "linux"]` in `nsh.json` and compiles as a minimal stub on other targets for `nsh check`.

---

## 3. Core Domain, Clocks & Subtle Behavioral Invariants

### 3.1 Four Strictly Decoupled Clocks
1. **Hardware Arrival Clock (`CaptureTime`)**: Stamped as soon as a UDP datagram or 64-byte USB HID report arrives, *before* channel queuing. Drives **Transport Liveness & WOM**:
     - UDP (`6969` big-endian): `5 s` silence → `TimedOut`; `15 s` configurable → `Disconnected`.
     - SlimeNRF HID (`1209:7690`, `4E76:D2xx`; `HELLO_DONGLE` packet 204 with 500 ms negotiation retry, 1 s legacy fallback grace, and 10 s v3 keepalive; `Basic` 205 negotiates the protocol version — `>= 3` for v3 variable bundles, `2` for legacy — while buffered legacy reports fall back after the negotiation grace period): after `2 s` packet silence, classify as `Sleeping` iff last packet arrived within `[wom_deadline - 3 s, ∞)`, else `TimedOut`.
2. **Skeleton Solver Clock (`PoseTime`, 500 Hz Active / 10 Hz Idle)**:
   - Dedicated thread on an absolute monotonic `2 ms` grid (`100 ms` when zero active bone inputs). Windows waits for either new input or a one-shot high-resolution timer, falling back to a condition variable if the timer is unavailable. Timer-only wakes align to the most recent slot. Input batches that miss a slot by `> 0.5 ms` skip it without a catch-up burst. The engine replay API can reproduce recorded admission batches; the headless daemon does not write a replay journal.
   - Ordered zero-allocation passes over `[BoneState; 61]`:
     1. *Input passes*: `Filtering` (pose-time resampling, up to `50 ms` smoothing, up to `30 ms` × `1.4` arm prediction per sample, up to half the previous lead, `25°` total lead cap) → `HeadPositionFallback` → `Fallback` → `Spine` → `Neck` → `DirectLink` → `Arms` → `Fingers` → `Toes` → `Constraint`.
     2. *FK + Pre-IK Velocity*: `head = parent.tail + parent.rot * head_offset`, `tail = head + rot * tail_offset`.
     3. *FK passes*: `Localizer` (mocap mode) → `FootPlant` → `ToeSnap`.
     4. *Target passes*: `PositionalTracker` → `SkatingCorrection` → `FloorClip`. A hand position drives arm IK only when the shoulder, upper arm and forearm on that side all lack tracked rotations. Hand rotation can still supply a missing forearm rotation. With a tracked headset and floor clipping enabled, the solver checks leg support before skating correction. During a straight-legged bow, it adjusts untracked torso segments to absorb up to `4 cm` of penetration shared by both feet. When both folded knees and feet hover near the floor, it can straighten those segments to lower the hips by up to `3 cm`. Explicit leg positions take priority.
     5. *IK*: Two-bone limbs use an analytical solve with constrained refinement. Small ankle targets ease in the knee correction over the first `2 mm`. For an extended leg resting on its heel, floor contact sets a minimum height without fixing horizontal reach. The shin pivots around the tracked knee first. At the knee limit, the whole leg pivots at the hip for the remaining lift. Explicit position targets retain the full solve. Remaining chains use constrained CCD (`2 mm` stop or `100` iterations).
     6. *Post-IK*: `UpperLegsTwist` (**updates `output_orientation` only; `head`/`tail` endpoints stay untouched!**) → `PostIkVelocity`.
   - **Synchronized 6-Axis Heading Pass (`50 Hz`, `ALIGN_LAG = 60 ms`)**: Every 10 solver ticks, `step_heading_slot` samples raw tracker orientations, accelerations, and positions from `TimedHistory` at `PoseTime - 60 ms` (admitting reliable 6DoF `Driver` HMD trackers into scratch as an optical reference) and runs `HeadingEstimator` (Factors A/B/D/E/C) after `solver.step`, updating `TrackerCalibration::accumulated_yaw_rad`, `continuous_calibration_sigma_deg`, `mounting_mismatch_deg`, and persisted sensor-frame `jointAxes` (`devices.json`, captured during mounting calibration and preserved across Continuous Calibration toggles, Yaw/Full resets, and brief disconnects).
3. **3D Viewport Clock (Demand Rendering / Up to 40 Hz Pose Staging)**:
   - A skeleton presenter briefly borrows the latest pose through `EngineHandle::with_latest_pose` and copies the bones into `StagedSkeletonPose` only if they changed visually. A 25 ms minimum interval limits staging; it does not guarantee a frame rate. [`PosePool`](../crates/dangofbt-engine/src/pose_pool.rs) uses three `RwLock<PoseFrame>` slots with atomic reservations and permits at most two reader pins.
   - Active views sample at 25 ms intervals (66 ms when throttled). A changed scene requests one frame through `ComponentContext::redraw` on Windows or `GpuWaker` on other platforms, then waits for NSH to consume it. Camera input and layout changes invalidate the view directly. A paused view or held guide stops sampling. Hiding or minimizing the desktop window unmounts the previews. Debug fast mode changes overview cadence, not viewport cadence.
4. **UI & External Bridge Clocks**:
   - TSX overview deltas use a 10 Hz normal cadence, plus immediate polls for selected transitions such as command refresh. Fast mode requests 90 Hz host projection, with periodic NSH polling on a 16 ms timer per listener. Background mode gates bridge checks to 1 Hz, though the NSH timer wakes every 250 ms.
   - OSC/VMC use a topology subscription with lag resync and read the latest solved pose. Desktop IPC listens concurrently on primary `DangoFBTRpc` and non-fatal compatibility `SlimeVRRpc` (Unix/Winsock `AF_UNIX`, little-endian `u32` total length up to 256 KiB). SolarXR WebSocket listens on default `:21115` with a non-fatal compatibility listener on `:21110`, sharing the same `DriverRegistry`. See [SOLARXR_RPC.md](SOLARXR_RPC.md) for the wire contract.
   - SteamVR, VRChat OSC and the editor share the [game pose solver](../crates/dangofbt-domain/src/game_pose.rs). It rebuilds the chest and waist from the neck, compensates for changes in standing leg length and adjusts the shoulder and hip spans. Wrist targets and foot and knee support weights come from the same physical frame. The solver limits pelvis motion and reduces the adjustment across the connected chain when contacts conflict.
   - [Game routing](../crates/dangofbt-host-core/src/game_routing.rs) selects a live draft, the active avatar’s proportions or the wearer’s general proportions. Switching avatars clears the draft. Driver and OSC share a mapping for the same solve and settings. Each output selects its routed points. Wrist loss and recovery fade the elbow correction over 80 ms before applying binding offsets. SteamVR derives adjusted velocities from successive output poses and corrects point-only velocities by `ω × r`. VMC, data feeds, controller fallback and motion recordings keep the physical pose.
   - The seekable BVH recorder writes an initial T-pose reference frame using the active user proportions and downsamples solved frames to ~125 Hz (8 ms minimum interval) in order rather than polling the latest pose. It patches the frame count and mean motion interval on close.

The [iPadOS transport](IPADOS.md#driverkit-user-client) feeds the same `HidReceiverLoop` through a DriverKit user client on hardware or an opt-in receiver in the simulator. The process-wide server owns the worker and joins it before closing ingress. The embedded [USBDriverKit extension](../ios/SlimeNRF/SlimeNRF.cpp) keeps one interrupt read pending across bounded client polls and owns the USB buffers and HID control requests. The [iPadOS Bonjour adapter](../crates/dangofbt-bridge-osc/src/oscquery_http/bonjour.rs) runs on the OSCQuery worker. It delegates service registration, browsing and resolution to system DNS-SD and feeds the shared OSC port lookup and target selection code.

#### Remote HID receivers

The optional `transport-hid-forward` feature connects an authenticated QUIC peer to the same `HidReceiverLoop` as USB. The host registers a dormant service at startup. Enabling a role or browsing starts the worker. Off with browsing stopped drains it. Each USB handle has one owner. A local open claims the USB serial and the negotiated v3 hardware ID, stopping and joining a displaced remote worker before publishing its own routes. Both paths release the same session and firmware resources on disconnect.

`dangofbt-host-core::mdns` provides platform DNS-SD for OSCQuery and HID discovery. Their service instances and lifetimes are independent. The forwarding driver uses `mio` with `quinn-proto`, while blocking HID reads, writes and receiver loops run outside the packet loop. The desktop and Android UI subscribes to changed summaries through the existing overview poll. Raw traffic stays in Rust.

For a remote report the host records ingress time as `CaptureTime`. A four-timestamp clock filter maps the relay's monotonic read time to `PoseTime`. During convergence the decoder uses arrival time. Newness is checked per input channel. Late samples may fill history, but cannot rewind the current sample or advance step mounting. The heading estimator uses the largest fresh delay of participating HID rotations plus one 20 ms step, with a floor of 60 ms and a delay cap of 200 ms. It holds the previous target if the new target would move backwards. Local timing, AutoBone timing and the v3 checkpoint layout stay unchanged. [Protocol and operating limits](HID_FORWARDING.md)

### 3.2 3D Rendering and Platform Presentation
[Viewport3D](../src/components/Viewport3D.tsx) handles layout, gestures, keyboard input and accessibility. The native modules ([`dangofbt-native`](../ext/dangofbt-native/Cargo.toml), [`dangofbt-viewport-nshm`](../ext/dangofbt-viewport-nshm/Cargo.toml), [`dangofbt-steamvr-nshm`](../ext/dangofbt-steamvr-nshm/Cargo.toml)) and SteamVR overlay pin the same [NSH v0.11.0](https://github.com/longbridge/nsh/releases/tag/v0.11.0) crates as the release CLI’s generated runner. A second copy of `nsh-core` would give the extension and runner incompatible registry types.
- [Scene](../ext/dangofbt-viewport-nshm/src/viewport_scene.rs) owns the camera and samples a live skeleton, a selected tracker or a procedural calibration example. Multiple guide cameras share a run clock. TSX sends settings and cumulative input so coalescing intermediate pointer events does not discard motion.
- Both renderers consume the same [geometry and instance data](../crates/dangofbt-viewport/src/scene_buffers.rs) and WGSL shaders. Views share static assets on the same device and output format. Each view owns its camera, dynamic buffers and depth/MSAA attachments.
- [Windows desktop](../ext/dangofbt-viewport-nshm/src/windows_viewport.rs) uses a native component on the window’s existing D3D11 device. It records commands on a deferred context and restores the host state on submission. Direct2D draws the resolved texture as a bitmap inside the current clip. Unrelated repaints reuse that bitmap. NSH routes component updates through view damage tracking so moving the skeleton does not invalidate unrelated UI. The Windows build translates WGSL to Shader Model 5.0 with Naga and compiles it with FXC.
- [Linux, macOS and Android](../ext/dangofbt-viewport-nshm/src/gpu_viewport.rs) encode into the NSH `GpuView` target. NSH owns device creation, submission, polling, clipping and presentation.
- [SteamVR overlays](STEAMVR.md#open-dangofbt-in-the-steamvr-dashboard) run in a child process of the same executable. `ext/dangofbt-steamvr-nshm` dispatches `--overlay` before NSH checks for an existing desktop instance. The child mirrors the desktop while SteamVR shows the window in the dashboard or in the world. Calibration guides and tracker alerts use a separate NSH surface outside the dashboard. The desktop sends localized cues and validates selections. Bone poses stay in Rust.
- [Skeleton checks](STEAMVR.md#check-your-skeleton-in-vr) pair the physical pose with the driver’s headset validity and controller poses from the same solve. The driver and overlay share the saved room calibration. The overlay maps room coordinates through raw tracking space to SteamVR’s current standing origin at draw time. A trigger press identifies the displayed sample. The desktop transforms the physical contact point into the selected segment’s local frame before saving it. Only readings and controls cross the NSH bridge.
- The Windows SteamVR guide still uses `GpuView`. NSH retires idle GPU devices after 30 seconds, while the [NSH engine patch](../scripts/patches/nsh-gpu-memory.patch) selects FXC, limits the DX12 descriptor heap to 4,096 non-sampler bindings and uses 4–16 MiB allocation blocks. Restore `VALIDATION_INDIRECT_CALL` before introducing indirect commands.
- The renderer draws directly at the pixel dimensions NSH supplies, up to 4,096 pixels per edge. The nominal 48 MiB attachment budget guides the choice between 4× and 1× MSAA. It does not cap GPU memory use. NSH owns the output surfaces separately.
- The app limits software projections and offscreen previews to 2,048 pixels per edge and 1,572,864 pixels total. These limits do not apply to NSH targets.
- A render failure triggers a bounded software projection immediately. Hosts that never report a GPU result get the same fallback after 1.5 seconds of nonzero layout. A GPU frame supersedes the projection, which shares the same input, pose and IMU data.

[Windows packaging](../scripts/package-windows.ps1) pairs a small `DangoFBT.exe` with `dangofbt_native.dll` in the same process. On first launch, Windows can page in the first 16 MiB of a new executable, including unused code. The DLL keeps the renderer, NSH and tracking engine demand-paged. `ext/dangofbt-native`'s `windows-desktop` feature assembles all three `nshm` modules (`dangofbt-native`, `dangofbt-viewport-nshm`, `dangofbt-steamvr-nshm`), the base UI parts, and the Windows D3D11 viewport component into `dangofbt_native.dll` behind `dangofbt_main()`.

#### Measuring Windows preview performance

The [Windows resource measurements](WINDOWS_PERFORMANCE.md) compare foreground and minimized windows with the 3D preview on and off, using both physical and simulated trackers.

Record the desktop process’s peak working set at the checklist, after opening the skeleton, and after resizing with the skeleton visible. Keep the adapter, scene, locale, scale and cache conditions matched. Check the mesh and radial grid in the window so a software fallback cannot pass as a GPU measurement. Report private commit, GPU allocations and the SteamVR panel process separately.

### 3.3 Localization & Persistence Compatibility
- Windows packages ship one full variable Noto Sans SC UI font. The [desktop](../scripts/patches/nsh-windows-font.patch) and SteamVR panel share its TTF file. Development builds and other platforms keep the WOFF2 source. Both have the same glyph coverage and weight range, including for user-defined tracker names.
- **Fluent `.ftl` in Rust**: The [build script](../crates/dangofbt-native-core/build.rs) compresses each of the 30 `assets/i18n/*/translation.ftl` catalogs separately. [The formatter](../crates/dangofbt-native-core/src/i18n.rs) decompresses a locale on first use, retaining only its parsed patterns. A readable `<locale>/translation.ftl` in the override directory replaces that locale. Runtime brand terms (`-app-name = DangoFBT`, `-bundled-driver-name = dangofbt`), plural rules, selectors, attributes and rich text resolve in Rust.
- **Persistence & Upgrade Migration**: The app stores versioned split JSON under `<config_root>/dangofbt` (automatically and non-destructively copying existing legacy `slimevr-rust` config on first launch via `config_migration.rs`) and supports explicit atomic import of SlimeVR Classic `vrconfig.yml` (`modelVersion >= 14`) and v22 directories into both the running engine and disk store with rollback on failure. Writes coalesce adjacent same-profile snapshots in `SaveQueue` and use per-document atomic replacement with `500 ms` debounce and a `2 s` max dirty window.
- **Step mounting**: The engine pairs each device’s acceleration with its attitude at observation time. The solver keeps provisional results in one attempt, then checks device identity and alignment at application. `StepProgress` carries instructions and per-bone outcomes to both the page and the quick-reset modal. The recorded motion never crosses QuickJS. See [Step mounting](../README.md#step-mounting) for the calibration procedure.
- **Local AutoBone (`AutoBone` optimizer)**: Runs locally via `ext/dangofbt-native` and NSH UI (`BodyProportionsAutoPage`), backed by `dangofbt_solver::autobone` and `dangofbt-host`'s persistent worker, and is also exposed over SolarXR WebSocket RPC (`AutoBoneProcessRequest` / `AutoBoneApplyRequest` / `AutoBoneCancelRecordingRequest` / `AutoBoneEpochResponse`).
