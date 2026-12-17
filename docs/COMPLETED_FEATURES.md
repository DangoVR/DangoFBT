# DangoFBT subsystem reference

Use this guide to find the code behind a feature, its operating limits and the settings that change its behavior. Paths start at the repository root. For setup, see [Connect your trackers](../README.md#connect-your-trackers). For process boundaries and timing, see [Architecture](ARCHITECTURE.md).

## Trackers and firmware

### Wi-Fi trackers

The UDP listener defaults to port `6969` and uses big-endian `i32 type, i64 seq` framing. It handles the `Hey OVR =D 5` handshake even in bundles, acknowledges `SENSOR_INFO` and updates status and `completed_rest_calibration` without replacing other sensor data. The decoder recognizes more packet types than the live server processes.

The host tracks sequence loss per peer, pings trackers, converts acceleration by protocol and applies a global magnetometer override and per-tracker settings. Discovery allowlists expire after 5 s. Dismissal lasts for the session. **Forget** removes the saved device. The listener can rebind when `trackerPort` changes unless the port is pinned. The watchdog expires a silent peer after `5 s + udpTimeoutDelay` without deleting its identity.

`crates/dangofbt-protocol/src/udp.rs`, `crates/dangofbt-host/src/udp_server.rs`, `crates/dangofbt-host/src/runtime.rs`

### SlimeNRF USB HID

Receivers use `1209:7690` or `4E76:D2xx`. Direct trackers (`1209:7692`) require opt-in. After `SERVER_HELLO`, the host handles legacy reports (four 16-byte packets) and v3 bundles, including short HIDAPI reads of 1–64 bytes. After 30 consecutive empty reads the host reopens a receiver. Direct trackers stay open (`empty_read_limit: None`).

The host tracks v3 sequence loss per channel, reports `ContinuityGap` and magnetometer status, and distinguishes wake-on-motion sleep from a timeout. It records the v2/v3 pairing slot (`pairingId`) and reports `SlimeVR` as the manufacturer only for matching board IDs.

`crates/dangofbt-protocol/src/hid.rs`, `crates/dangofbt-host/src/hid_receiver.rs`, `crates/dangofbt-host/src/hid_hardware.rs`

### USB serial console and ESP Wi-Fi setup

The UTF-8 console defaults to 115200 baud. It interprets ANSI SGR and EL sequences, updates lines in place and supports search, pause, clear and plain-text copy within a bounded history. Automatic selection requires a single recognized port. After a disconnect, the console retries the same port and VID/PID for up to 12 s. On Windows it preserves DTR/RTS on non-ESP ports and guards against accidental 1200-baud DFU.

The console distinguishes ESP bridges (including `1A86:7522`, `1A86:5523` and `1A86:55D4`), SmolSlime nRF receivers (`1209:7690`, `4E76:D200` through `4E76:D2FF`), direct trackers (`1209:7692`) and generic native-USB nRF ports. Receiver commands include `pair`, `exit`, `dfu` and `meow`. Tracker commands include `calibrate` and `6-side`. Clearing pairing requires confirmation.

Wi-Fi setup parses `[WSCAN]` results, handles a 15 s remote lease and sends base64-encoded UTF-8 credentials with `SET BWIFI`. Progress is per port. Verification requires a credential acknowledgement and a fresh UDP connection from the matching MAC address.

`crates/dangofbt-protocol/src/serial_ota.rs`, `crates/dangofbt-host/src/serial_console.rs`, `crates/dangofbt-host/src/windows_serial.rs`, `src/pages/settings/UtilitiesSettings.tsx`, `src/pages/onboarding/liveWifiProvisioner.ts`, `src/pages/onboarding/WifiProvisioningStep.tsx`

### ESP network firmware updates

Only online ESP trackers with at least 20% battery qualify. Select a local `.bin` and confirm compatibility to queue or retry an upload. Changing the image name or `releaseId` clears that confirmation.

ArduinoOTA sends an invitation over UDP `8266`. The tracker connects back to a per-transfer TCP port. The uploader supports MD5 authentication, sends 2,048-byte chunks and requires a final `OK`. The job stays in `Rebooting` until the tracker reconnects over UDP, then becomes `Complete`. It fails after 60 s without a reconnection.

`crates/dangofbt-host/src/esp_ota.rs`, `crates/dangofbt-host/src/firmware_manager.rs`, `src/pages/firmware/`

### Windows network profiles

On Windows, `INetworkListManager` (`CLSID_NetworkListManager`) identifies connected adapters on `PUBLIC` networks. `TrackingChecklist` lists their names under `NETWORK_PROFILE_PUBLIC` and links to `ms-settings:network`.

`crates/dangofbt-host/src/network_profile.rs`, `crates/dangofbt-state/src/checklist.rs`

## Tracking and calibration

### Tracker status, assignments and offsets

`OK`, `Sleeping` and `TimedOut` count as active states. An `Occluded` tracker remains present but inactive. `TempWarmupHistory` uses measured temperatures for `StartupHold`, `ColdStart` (BMI160 below 15 °C), `WarmingUp` and `Stable` (less than 0.5 °C variation over at least 120 s).

TPS uses a monotonic 1 s window. UDP and HID v3 report `packets_received`, `packets_lost` and `packet_loss_pct` over 5 s. The cumulative counters `total_packets_received` and `total_packets_lost` never decrease within a session.

`ResetTrackerAssignments` restores hardware and driver roles atomically, preferring present trackers. A disconnected tracker does not block reassignment. A returning driver can reclaim `Head` unless the user explicitly unassigned it. Assignment selects a default mounting direction by body part (`BACK`, `LEFT`, `RIGHT`, `FRONT_LEFT`, `FRONT_RIGHT` or `FRONT`). Reassignment, manual mounting changes and imported mounting edits invalidate the affected continuous calibration.

The registry preserves custom names and hardware metadata. `SetTrackerMagnetometer` saves the choice and sends it to UDP trackers. Headsets and controllers have default `boneOffset` values. The editor saves per-bone overrides via `SetTrackerBoneOffset`. The solver adds the rotated offset to the position, uses reliable positional references and chooses the quaternion sign nearest the previous sample.

`crates/dangofbt-engine/src/world.rs`, `crates/dangofbt-engine/src/world/commands.rs`, `crates/dangofbt-state/src/registry.rs`, `src/pages/tracker/`

### Continuous calibration

At 50 Hz with a 60 ms alignment delay, the solver uses independent rest lock, bounded knee/elbow/ankle corrections and synchronized torso translation. Closed-chain displacement is a read-only diagnostic. Mounting Calibration can learn sensor-frame axes from buffered motion or subsequent movement. With `save_mounting_reset`, the app saves them in `devices.json`. They survive calibration toggles, yaw resets, full resets and brief disconnects. The solver checks persisted axes after a full reset. The UI shows heading uncertainty and mounting mismatch. **Bypass adjustment** freezes learning and removes corrections for comparison.

[Solver timing](ARCHITECTURE.md#31-four-strictly-decoupled-clocks), `crates/dangofbt-solver/src/heading/`, `crates/dangofbt-engine/src/world/heading.rs`, `crates/dangofbt-state/src/config/devices.rs`, `src/pages/continuous-calibration/`

### 61-bone solver

`TrackingCore::advance` runs at 500 Hz with active inputs and 10 Hz when idle. Pausing freezes the whole pose. `Filtering` resamples inputs, skips identical poses and holds the last valid pose during occlusion. Reassignment clears the previous positional reference.

1. Nine input passes handle fallback, limbs and [joint constraints](JOINT_CONSTRAINTS.md). They cap downward neck pitch at 0.68 times the reference pitch, decouple the chest from an untracked neck and blend shin-local varus/valgus compensation with knee flexion.
2. Forward kinematics computes bone positions and pre-IK velocity. `FOOT_DISTANCE` places the ankle pivot while keeping the foot output orientation horizontal at rest. `BoneCollider` uses a `FootObb` and scaled torso and limb capsules without heap allocation. Shin clearance stays below `foot_distance`.
3. Headset-free motion capture tracks contact at the feet, palms, bent knees, elbows, pelvis and back. It handles sitting upright on a chair and rolling continuously. Recentering preserves head height.
4. `FootPlant`, `ToeSnap`, `PositionalTracker`, forefoot-anchored `SkatingCorrection` and `FloorClip` adjust the pose and targets. Knee spacing preserves positional targets. Soft foot separation uses `FootObb` width. Proportions calibration temporarily suppresses leg tweaks.
5. Two-bone limbs use an analytical solution with constrained refinement. Other chains use constrained CCD until the error reaches 2 mm or the solver completes 100 iterations. `FloorClip` can apply one bounded pass after IK. `UpperLegsTwist` changes only the output orientation. The solver then computes post-IK velocity.

`crates/dangofbt-solver/src/skeleton.rs`, `crates/dangofbt-solver/src/skeleton/colliders.rs`, `crates/dangofbt-solver/src/skeleton/leg_tweaks.rs`, `crates/dangofbt-engine/src/world.rs`, `crates/dangofbt-engine/src/core.rs`

### Resets and pause

Full reset and yaw reset use the upright YXZ reference yaw. Smoothed yaw uses `yawResetSmoothTime`, quadratic easing and conjugation by `heading_alignment`. With `autoLyingYawReset`, the torso takes priority over head tilt from a pillow. Supine alignment uses the longitudinal `+Y` axis. Side-lying correction propagates the rotation through bent limbs and pointed feet while preserving the chain. VRChat yaw handling includes a gimbal-lock bypass.

Pose mounting has separate rules for feet and digits. Outward foot yaw ranges from 0° to 30° and defaults to 0°. `ClearMounting` applies to all registered trackers. Completion does not require a quaternion change.

Home supports reset countdowns. Keyboard shortcuts, tracker taps and buttons can also trigger actions. Initial and delta overviews publish `tracking_paused`. The engine reports completed resets through `last_reset`, and the desktop plays a synthesized cue or the selected custom sound.

`crates/dangofbt-solver/src/resets.rs`, `crates/dangofbt-engine/src/world/tap_detection.rs`

### Fingers and toes

Fingers and toes have separate mounting actions. Glove calibration measures the open hand and fist relative to the controller or wrist IMU. One or two IMUs per finger drive missing joints, including thumb opposition. SteamVR combines measured fingers with compatible controllers during pose fallback and recovery, or switches each side independently to a standalone hand with Partial or Full tracking and VRChat bindings.

[Calibration and routing](STEAMVR.md#hand-and-finger-tracking)

### Step mounting

A full reset supplies a reference for each wearable. **Guided** separates leg twist from bending, keeps reliable fits and skips redundant movements. **Quick Step** estimates directions from one stride and offers a retry. Both use a left-first stride to detect likely reversed pairs. A matching repeat allows an optional swap that the user can undo. **Classic** uses the upstream displacement algorithm.

The calibration page and quick reset share motion examples. Offline replay compares all three algorithms and diagnoses Guided movements against the original prompts.

[Calibration guide](../README.md#step-mounting), `crates/dangofbt-solver/src/calibration/`, `src/pages/calibration/StepMountingPage.tsx`

### Height and proportions

Height calibration checks each controller independently for floor contact, then measures standing eye height. The desktop and SteamVR show the same pose for each step. Manual proportions (17 bones including `FOOT_DISTANCE`) support upstream `body-proportions.json` and native `bones` imports and exports. Local AutoBone synchronizes HMD (`Driver`/`VrChatOsc`) and body (`Udp`/`HidLegacy`/`HidV3`/`Driver`) sources at 60 ms lag. It checks both knees, preserves poorly constrained lengths, and fits spine bands, pelvis width and leg lengths with fixed foot geometry using weighted Huber IRLS and a scaled active-set QP. It preserves height by default and checks for worse FK slide. The review shows uncertain foot contact, support grades and before/after errors. Only **Apply** changes the profile.

`crates/dangofbt-solver/src/autobone.rs`, `crates/dangofbt-engine/src/world/autobone.rs`, `src/pages/calibration/BodyProportionsAutoPage.tsx`

## SteamVR and external connections

### SteamVR dashboard on Windows and Linux

The active tab shows the interactive desktop window on Windows and X11. The quick menu stays available in games and when window capture is unavailable. The wearer can pin the floating panel in the room.

[VR menu](STEAMVR.md#open-the-vr-menu)

### SteamVR calibration on Windows and Linux

Either controller can replay an example, redo a Guided movement, inspect per-part advice, remeasure missing parts or confirm and undo a left/right swap. AutoBone shows the estimates before applying them. The panel remembers its position, size and background opacity.

[Usage](STEAMVR.md#guided-calibration-in-a-headset), `crates/dangofbt-overlay/`, `ext/dangofbt-native/src/overlay/`

### SteamVR controller shortcuts

The Windows/Linux host connects to SteamVR on a background thread. Active presses trigger yaw reset, full reset, mounting calibration, feet-only calibration or pause/resume directly in the engine. Automatic activation follows the SteamVR session, with manual controls under **Maintenance → SteamVR controller shortcuts → Advanced diagnostics** and logs under **Diagnostics → Logs**.

`crates/dangofbt-bindings-provider/`, `crates/dangofbt-host/src/bindings_provider.rs`, `src/pages/settings/MaintenanceSettings.tsx`

### OpenVR tracker driver

The Windows and Linux driver uses a Rust `AF_UNIX` client behind a C++17 `openvr_driver.h` adapter that exports `HmdDriverFactory`. It builds virtual trackers from `BoneRoutingSettingsResponse`, `SkeletonUpdate` and `BoneBatteryUpdate`. A separate worker polls the headset, controllers and physical trackers every 2 ms, applies universe transforms from `chaperone_info.vrchap` and excludes devices from DangoFBT, SlimeVR and Standable to avoid feedback. The Rust core handles reconnects and unloads.

Release packages include the `dangofbt` driver, icons and render models. Registration selects one provider (`dangofbt` or `slimevr`) and removes legacy `slimevr_rust` registrations. `RunningServer` integration tests exercise the IPC connection.

`crates/dangofbt-openvr-driver/`, `crates/dangofbt-host/src/steamvr_driver.rs`, `crates/dangofbt-host/src/steamvr_status.rs`, `scripts/steamvr-driver.sh`, `scripts/steamvr-driver.ps1`

### SolarXR RPC, data feeds and driver sessions

Desktop IPC uses `DangoFBTRpc` on Unix and Winsock `AF_UNIX`. WebSocket clients use `:21115` by default. The optional SlimeVR compatibility listeners are `SlimeVRRpc` and `:21110`. IPC frames start with a little-endian `u32` total length and have a 256 KiB limit. See the [SolarXR contract](SOLARXR_RPC.md) for socket paths, Linux fallbacks when `XDG_RUNTIME_DIR` is unset, wire versions and field masks.

Both transports support periodic masked feeds, driver sessions with hardware-ID ownership, delayed nonblocking resets with progress and cancellation, and live routing broadcasts including empty rows and distinct `enabled` and `active` flags. Clients can use `TrackingPauseStateRequest` and `TrackingPauseStateResponse`, edit trackers, respond to device discovery and read checklist and telemetry data. `DriverBonePose` preserves separate `rotation` and `orientation` values and optional linear and angular velocities.

`crates/dangofbt-protocol/src/solarxr.rs`, `crates/dangofbt-protocol/src/ipc.rs`, `crates/dangofbt-host/src/solarxr_rpc.rs`, `crates/dangofbt-host/src/solarxr_ws.rs`

### Bone routing, VRChat OSC, OSCQuery and VMC

VRChat avatar ID and eye height reception defaults on, independently of tracker output. [Switching between SteamVR and OSC](STEAMVR.md#using-vrchat-osc-with-steamvr) preserves driver input and per-bone assignments. Automatic routing prioritizes SteamVR. Manual routing warns about overlapping parts.

VRChat OSC sends and receives poses, aligns head yaw on full and yaw resets and reports connection status and local VRChat warnings. Warning mutes persist. OSCQuery discovers `VRChat-Client*` via `_osc._udp` and `_oscjson._tcp`, reads `OSC_PORT` from `HOST_INFO`, advertises enabled inputs and reports mDNS availability.

VMC gives device scale precedence for `/Pos/Local` and scales avatar bones and `/Pos` by user and VRM height. It initializes targets on `/VMC/Ext/Req`, computes hip position relative to the floor when hip anchoring is off and reports live status. The avatar library extracts humanoid glTF JSON from `.vrm` and `.glb` uploads. It stores up to 32 `<id>.json` files in `<config_dir>/vrm_models/`. Users can add and remove models and select an active avatar per profile.

`crates/dangofbt-state/src/routing.rs`, `crates/dangofbt-host/src/bridges.rs`, `crates/dangofbt-host/src/oscquery_http.rs`, `crates/dangofbt-host/src/vrc_warnings.rs`, `ext/dangofbt-native/src/nsh_exports.rs`, `src/pages/settings/IntegrationsSettings.tsx`

## Recording and storage

### Motion recordings

Record a `.dangofbt_rec` file during tracking or calibration. Replay it offline, inspect events and save a self-contained clip. BVH remains an animation export.

[Record and replay](../README.md#motion-recordings), `crates/dangofbt-host/src/recording.rs`, `crates/dangofbt-host/src/bridges/recording.rs`

### BVH animation export

The recorder writes head-rooted `.bvh` files in ZXY Euler order. Bone geometry uses `tail_offset(parent) + head_offset(child)`. An ordered frame tap supplies raw post-twist local rotations and solver timestamps.

Without a default folder, the sidebar and VR mode open the system save dialog. Cancel leaves recording stopped. `on_bvh_start` opens the file before acknowledging the request. `create_new` prevents overwrites by trying suffixes such as `-1` and `-2`. On close, the recorder patches the header and calls `sync_data()`. Write failures and queue overflows close the file, clear recorder state and surface `bvhError` in the UI.

`crates/dangofbt-protocol/src/bvh.rs`, `crates/dangofbt-host/src/bridges.rs`, `App.tsx`, `src/pages/shell/Sidebar.tsx`, `src/pages/vr-mode/VrModePage.tsx`

### Configuration and profiles

The store uses `global.json` v1, `settings/<name>.json` v2, `user/<name>.json` v2 and `devices.json` v2. The v1 user profile migration separates `FOOT_DISTANCE` from `LOWER_LEG` once. `DevicesConfig` preserves unknown keys and gives explicit canonical keys precedence over aliases. Recovery from `.json.bak` covers both active and inactive profiles.

The engine keeps `ProfileCatalog` and `EngineHandle::persistent_snapshot` in sync across active profile renames. Duplicating or renaming preserves Stay Aligned poses, VMC avatars, VRChat warning mutes and active selection. Writes are debounced and atomic per document. Desktop **Quit** drains pending saves. UI preferences live separately. An `all` reset applies them after the server reset. A `gui` reset saves them before replacing the live preferences.

The importer discovers SlimeVR Classic `vrconfig.yml` files with `modelVersion` 14 or later and SlimeVR v22 configuration directories. It updates `World` and `ConfigStore` together and rolls back if persistence fails.

`crates/dangofbt-state/src/config.rs`, `crates/dangofbt-state/src/legacy_import.rs`, `crates/dangofbt-host/src/config_import.rs`, `ext/dangofbt-native/src/runtime_singleton.rs`, `src/desktop/trayAndLifecycle.ts`

## Desktop interface and diagnostics

### Desktop shell and localization

The app uses its icon in the window, taskbar and system tray and supports `minimizeToTray`, close warnings, single-instance launch, reset volume controls and Discord Rich Presence. Global shortcuts and login auto-start depend on the platform. Gamepad focus navigation uses XInput on Windows and native input on Linux.

Quick Search (`Ctrl+K`) opens Home, checklist, calibration and onboarding destinations and highlights individual settings. Back restores the wizard context (`alonePage`), including **Skip** in the mounting chooser. Compact VR mode includes motion capture recentering, height calibration and checklist warning badges.

The interface offers ten themes, 80–150% scaling, bundled Noto Sans SC and 30 Fluent locales with fallback. `src/brand.ts` and `crates/dangofbt-host/src/brand.rs` supply brand values. Fluent resolves `-app-name` and `-bundled-driver-name` at runtime. `scripts/i18n_tool.py` validates catalogs, generates templates, syncs keys and checks for hardcoded text.

Windows builds include a packaged app, ZIP and Inno Setup installer. The installer detects the OS display language and supports 28 languages with `.isl` catalogs and `installer-*` messages for SteamVR and system tasks.

`nsh.json`, `theme.json`, `src/brand.ts`, `src/desktop/`, `src/themes/`, `src/components/QuickSearchDialog.tsx`, `src/store/router.ts`, `src/pages/vr-mode/VrModePage.tsx`, `crates/dangofbt-host/src/brand.rs`, `crates/dangofbt-host/src/gamepad.rs`, `ext/dangofbt-native/src/i18n.rs`, `packaging/windows/languages/`, `scripts/package-windows.ps1`, `scripts/i18n_tool.py`

### Right-to-left layouts

Changing the interface language moves navigation, checklists, settings and dialogs together. Physical left and right stay fixed on the body map and in 3D.

[Design](../DESIGN.md)

### 3D viewports (`dangofbt.viewport3d`)

The desktop and mobile apps share calibration demonstrations, live skeletons and IMU models. The skeleton supports rigid meshes, 4 px region-colored lines, a radial grid, five presets and HMD follow. The IMU shows acceleration and magnetometer arrows and selects a model from hardware metadata. Drag to orbit, Shift-drag or middle/right drag to pan, and scroll to zoom. Touch supports pinch, two-finger pan and double-tap reset.

`src/components/Viewport3D.tsx`, `ext/dangofbt-native/src/viewport_scene.rs`, `ext/dangofbt-native/src/windows_viewport.rs`, `ext/dangofbt-native/src/gpu_viewport.rs`, `crates/dangofbt-viewport/src/`

### Settings navigation

Below 800 px, a dropdown replaces the settings sidebar. Onboarding uses a separate 900 px breakpoint for two columns. Switching sections replaces only the content pane, preserving sidebar scroll position. Selected and hovered links share a theme fill independent of keyboard focus.

`App.tsx`, `src/ui/Navigation.tsx`, `src/pages/settings/SettingsLayout.tsx`, `src/pages/settings/SettingsLayout.test.tsx`

### Setup, tracker views and logs

The app remembers when you finish or skip setup. The wizard configures motion capture, headset attitude, arm mounting, OSC preferences and VRM uploads. Startup includes `/connecting`, `/error-reporting-consent` and recovery from port binding errors. Settings sections vary by platform. `dateFormat` controls timestamps and firmware dates. Custom sounds support per-slot preview and fallback.

Home cards and tables remember sorting, including flat `body-order`. A dot and tooltip show warmup. The motion glow ignores jitter below `MOTION_EPSILON = 1e-4`. The app includes assignment and mounting controls, a tracking checklist, tracker and receiver details, and scaled or manual proportions. IMU graphs show Raw Rotation, Adjusted Rotation, Raw Acceleration and Linear Acceleration separately. Native code reduces the sample count while preserving source timestamps.

The log viewer reads the live server ring, session files, local panic reports (`dangofbt-crash-*.log`), external driver logs and historical shortcut logs. Rotation keeps ten session files and ten crash reports. The viewer reads up to 4 MiB or 10,000 lines per file. Export saves the current file or selected sources, including historical files, and displays the destination path.

`App.tsx`, `src/pages/`, `src/lib/dateFormat.ts`, `src/desktop/audio.ts`, `crates/dangofbt-host/src/runtime.rs`, `ext/dangofbt-native/src/runtime_singleton.rs`, `crates/dangofbt-host/src/server_logs.rs`

## Platform integration

### Linux distribution and desktop preferences

`scripts/package.sh` stages `dev.dangovr.DangoFBT.desktop` and `99-dangofbt.rules`. The native `check_linux_udev_rules` check reports USB permission setup. Desktop preferences remember the first-close tray choice (`trayBehaviorConfigured`), offer quit confirmation with connected trackers, allow disabling gamepad navigation (`gamepadNavigation`) and show global shortcut registration status.

`packaging/linux/`, `scripts/package.sh`, `src/desktop/trayAndLifecycle.ts`, `src/pages/settings/AppAndProfilesSettings.tsx`, `ext/dangofbt-native/src/nsh_exports.rs`

### macOS Bonjour discovery

The OSCQuery responder shares UDP `5353` with Bonjour. It prefers the IPv4 link-local route when selecting the LAN interface, then falls back to the multicast route. It requests direct mDNS replies on an ephemeral port so it does not compete with Bonjour for responses.

`crates/dangofbt-host/src/oscquery_http.rs`

### macOS configuration and Local Network

New profiles use `~/Library/Application Support/dev.dangovr.dangofbt`. Existing XDG DangoFBT profiles stay in place. Explicit config overrides bypass migration. The bundle declares LAN usage and Bonjour services `_oscjson._tcp` and `_osc._udp`.

`nsh.json`, `crates/dangofbt-host/src/config_migration.rs`

### Android tracking, navigation and packaging

`TrackingForegroundService` runs in the app process with `dataSync`, `WakeLock` and `MulticastLock`. `UsbOtgBridge` and `AndroidUsbOtgSupervisor` enumerate SlimeNRF receivers (`1209:7690`, `4E76:D2xx`) and direct trackers (`1209:7692`), request USB permission and pass reports to `HidReceiverLoop`.

Android uses NSH `GpuView` and `BackHandler`. Layouts respect safe areas in onboarding, sheets and menus. Compact layouts adapt the Home reset strip, mounting dialog, height stepper, action wrapping and license tabs. Setup supports standalone OSC. `platformCapabilities.ts` hides SteamVR, global shortcuts, tray and login options, Discord, gamepad navigation, USB serial and firmware flashing, and desktop file dialogs.

`nsh.json` declares Android permissions and `targetSdk: 37`. The packaging scripts build `x86_64` and `arm64-v8a` APKs.

`android/`, `nsh.json`, `ext/dangofbt-native/src/android_platform.rs`, `src/lib/platformCapabilities.ts`, `src/ui/Overlays.tsx`, `src/ui/Navigation.tsx`, `scripts/build-android-glue.sh`, `scripts/package-android.ps1`

## Runtime behavior and resource limits

### GPU resources and memory budget

Views share scene resources per host device and format until the last view drops. The GPU renders directly at the NSH target size, up to 4,096 pixels per edge. The 48 MiB nominal attachment budget guides 4×/1× MSAA selection and excludes host output surfaces. Software projection takes over on render failure or when the GPU does not respond.

`crates/dangofbt-viewport/src/frame.rs`, `crates/dangofbt-viewport/src/gpu_renderer.rs`, `ext/dangofbt-native/src/gpu_viewport.rs`

### Redraws and overview subscriptions

Unchanged previews reuse the last image. Sample deadbands and quaternion comparisons avoid repeated Euler conversions. `World` caches Stay Aligned posture and `calibration_status_rev`. `AdmissionRing::sealed` allocates only when `seal()` needs it.

Overview subscribers share one aligned polling task per session. Changes in visibility or fast mode wake the timer immediately. Listeners release reference-counted fast-mode leases when they stop or unmap. Commands publish the updated overview and catalog before sending replies.

Desktop IPC waits on `poll` or `WSAPoll`. UDP pings and magnetometer reconciliation use deadlines and generations with a single lock per lookup. A background thread handles session log writes through a bounded queue.

`crates/dangofbt-engine/src/`, `crates/dangofbt-host/src/`, `ext/dangofbt-native/src/engine_bridge.rs`, `ext/dangofbt-native/src/nsh_exports.rs`

### Rust errors and native code

`ConfigError` exposes the file path and retains the error source chain in host diagnostics. `ProfileScope`, `ProfileMutation` and `ProfileIoFailure` describe profile creation, deletion and off-thread I/O results. The native extension enforces the workspace `unsafe_op_in_unsafe_fn` and `undocumented_unsafe_blocks` lints. Linux, macOS and Windows share the `ImuSample` visual-change rules in `viewport_presenter.rs`.

`crates/dangofbt-state/src/config.rs`, `crates/dangofbt-engine/src/`, `crates/dangofbt-host/src/runtime.rs`, `ext/dangofbt-native/Cargo.toml`, `ext/dangofbt-native/src/viewport_presenter.rs`

### Save queue and firmware limits

`SaveQueue` combines adjacent `SaveJob::Snapshot` requests for the same profile in place. It preserves durable receipts and never combines writes across profile edits, imports or switches.

`FirmwareManager` limits staged images to 32 MiB and protects active, retryable and selected artifacts from eviction. It keeps 32 terminal jobs and prunes finished worker handles. `RunningServer::shutdown` cancels queued jobs and joins the OTA workers.

`crates/dangofbt-host/src/runtime.rs`, `crates/dangofbt-host/src/firmware_manager.rs`

### Driver, VMC and chart caches

`DriverPeer` caches bone routing by `(persisted_generation, overview_rev, tracked_physical_bones)` and battery updates by `overview_rev`. It pins a `PoseFrame` only long enough for one copy. The VMC encoder writes borrowed `OscArgRef` fields directly into reusable datagram buffers for messages and bundles.

`createLiveDongleDetailSource` refreshes device metadata once per second. `sampleVisibleSeries` samples the visible range at display density while preserving `null` gaps and the full underlying history.

`crates/dangofbt-host/src/solarxr_rpc.rs`, `crates/dangofbt-protocol/src/osc.rs`, `crates/dangofbt-protocol/src/vmc.rs`, `src/pages/tracker/liveDetailSources.ts`
