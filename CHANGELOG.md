# Changelog

English | [简体中文](CHANGELOG.zh.md)

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project uses
[Calendar Versioning](https://calver.org/#scheme) with [SemVer](https://semver.org/) prerelease
suffixes:

- Stable releases use `YY.M.PATCH`. `YY` is the two-digit UTC year, `M` is the unpadded UTC month
  from `1` to `12`, and `PATCH` is the monthly stable counter starting at `0` (`26.12.0`, `26.12.1`,
  `27.1.0`).
- Beta builds use `YY.M.PATCH-beta.N`. The core matches the stable version the build would take if
  promoted then. `N` starts at `1`, continues across month boundaries, and resets when a stable
  release ships.
- Main previews display the first eight characters of the commit SHA, for example
  `main#73df2b77`. Packages use `YY.M.PATCH-main.B`, where `B` is the app build number.
- Pre-release numbers never predict the eventual stable version. Versions are assigned at publish
  time, never before.

## [Unreleased]

## [27.1.0-beta.11] - 2027-01-02

### Added

- Added continuous 3D posture guide animations (with procedural floor, ring, controller, and
  limb cues plus Pause/Resume and Replay controls) and synchronized SteamVR guidance panels
  with 3D room-space markers for leg/arm measurement and mounting calibration.
- Added wrist-aligned T-pose arm-length measurement with optional Forward Reach (shoulder width)
  and 90-degree Bent Elbows (upper/lower arm ratio) refinement steps, plus conditional **Arm
  Length** and **Upper Arm Length** sliders on scaled body proportions whenever worn arm or
  physical wrist trackers are active.
- Added desktop **Home** display settings for **Right panel layout** (switch between 50/50 split
  and full-panel expand mode) and **Show height in 3D preview** (toggle the top-left height pill).

### Changed

- Simplified primary views (**Home**, **Sidebar**, **Receiver** and **Tracker Details**, **Body
  Proportions**, and **Devices** calibration) with two-layer progressive disclosure, and split
  **Firmware** updates into dedicated **Wireless updates** and step-guided **Wired updates
  (USB / DFU)** tabs with board-matched filtering.
- Changed the default chest output anchor to **Center** (50% chest rotation), exposed **Hip
  Width** on the initial physical proportions screen, switched avatar alignment's default tab to
  **Torso**, gated **AutoBone** and advanced game-offset controls behind **Developer Mode**,
  and migrated developer-only game offsets with a one-time notice when Developer Mode is off.
- Displayed assigned body parts beside assigned trackers across **Devices Overview**,
  **Calibration**, and **Firmware** lists, and kept calibration movement highlighting focused on
  individual batch cards instead of the lower target panel.
- Reduced steady-state RAM usage and idle background work by restoring QuickJS debug-table
  stripping, dropping pinned `.nshpkg` source maps, switching the raw HID packet log buffer to
  on-demand capture with automatic idle reclaim, compacting embedded Fluent localization tables,
  lazily loading the firmware board catalog, merging duplicate 500 ms serial/OpenDFU scans into
  one OS pass, pausing background device polling and unmounting 3D viewports while the window is
  hidden, and relaxing idle gamepad polling to 500 ms.

### Fixed

- Fixed Windows `SO_RCVTIMEO` UDP datagram loss across Wi-Fi trackers, VRChat OSC, and VMC by
  polling sockets with `WSAPoll` before non-blocking reads.
- Improved SlimeNRF wireless ESB OTA reliability: preferred standard receiver firmware over
  `DataCollect_CDC` during auto-match with inline choosers for genuinely ambiguous targets, kept
  the online device list stable across active transfers and reboots, raised receiver activation
  confirmation from 3 s to 8 s, and added clear status feedback with a **Mark as checked** action
  when rechecking an online receiver running the same build.
- Prevented foot skating in scaled game poses when torso scaling is active, improved 6-point
  bilateral sway and deep forward bow floor locking, and reconciled active standing floor height
  after physical standing height or scaled proportion edits.
- Reconciled superseded Fast OTA package artifacts and official bundled extensions on full shell
  installs and downward channel switches, and serialized updater update operations without
  blocking update checks.
- Restricted the wired DFU reboot list to locally USB-connected devices, resolved percentage
  dialog heights so scrollable receiver telemetry dialogs keep their layout, and center-aligned
  inline header badges.

## [27.1.0-beta.10] - 2027-01-01

### Added

- Added per-avatar hip references with smooth preset interpolation, independent chest rotation
  and position tuning, foot tracker and ankle offset modes, and shared or per-avatar binding
  offsets across all eight tracking points in live output, previews, and replay.
- Bundled signed official **SlimeNRF Manager** (`dev.dangovr.dangofbt.slimenrf`) and **SlimeNRF
  DevTools** (`dev.dangovr.dangofbt.slimenrf.devtools`) `.nshpkg` extensions on Plugin Host API
  2.0 with extension-owned localization, native hot-reload, and transactional disable backups.
- Added signed `.nshpkg` Fast OTA package updates, official extension update feeds, and
  automatic zstd delta patches for incremental updates.
- Added transactional configuration backup and system integration cleanup in Settings (and the
  Windows portable toolbox), upgraded the Windows installer uninstall lifecycle with data
  retention options and SteamVR cleanup, and added Linux SteamVR uninstall and autostart
  cleanup.
- Added startup detection for tracker UDP port (`6969`) conflicts with SlimeVR Server and an
  option to close SlimeVR Server cleanly from the prompt.
- Recognized 32 DangoFBT tracker and 16 receiver UF2 firmware targets and routed Holyiot
  receiver updates to wired OpenDFU.

### Changed

- **Main** replaces Nightly. Install this Beta from [Releases](https://github.com/DangoVR/DangoFBT/releases)
  before switching to Main. After a push to `main` passes CI, the release workflow automatically
  signs and publishes the latest qualifying build. Main downloads and release notes are available
  on the update server instead of GitHub Releases.
- **Settings → About** lets you switch between Main, Beta, and Stable without waiting for a
  higher version. On Windows Setup and writable standalone copies, confirm the switch to back up
  your profiles and install the selected version, or keep your current installation and follow
  the new channel. Added project and firmware links in About.
- **Settings → Mocap and VMC** now brings together mocap positioning, BVH recording, and VMC
  streaming. The BVH folder moved here from Behaviour, recording controls are shared across
  Settings, Home, and VR mode, and new folders are created on the first recording.
- Redesigned onboarding into a resumable five-stage setup wizard (reopenable from **Settings →
  Advanced**), separated physical body measurements from optional avatar fitting and game
  offsets, and linked calibration symptoms directly to their controls.
- Enabled only **Yaw reset** by default for tracker tap actions (with a 1-second delay) while
  preserving existing saved profile choices.
- Upgraded DangoFBT and its native extensions to **NSH 0.12.0**, scoped settings drafts to the
  active profile, and moved signed announcement verification to WebCrypto.

### Fixed

- Stabilized seated leg motion and prevented joint flips when legs lift or head and foot
  constraints oppose each other; kept the pelvis steady during seated leg lifts without
  misclassifying hanging shins as kneeling; preserved thigh and calf clearance when retargeting
  side-lying poses without widening hip sockets or pulling crossed feet apart.
- Fixed an issue with joint limits enabled that could make your hips rock or turn as you raised
  or lowered a leg while lying on your back or stomach. This could happen when your chest and
  hips faced different directions.
- Improved step calibration recovery: separated stance, step, and recording timeouts, discarded
  short shuffles, restarted the active motion after a head turn or tilt, let quiet HID trackers
  rejoin without reusing stale poses across gaps, and preserved valid per-side guided
  measurements on partial timeout.
- Preserved explicit BVH recording filenames and recognized configured directories before first
  creation across Home and VR mode.
- Localized destructive device action confirmation dialogs, hid Uninstall on official
  `dev.dangovr.dangofbt.*` extensions outside Developer Mode, and tore down active captures
  cleanly when disabling SlimeNRF DevTools.

## [26.12.0-beta.9] - 2026-12-30

### Added

- Added confirmed Wake-on-Motion (WoM) sleep and deep-sleep shutdown quick buttons to **Home**
  receiver headers with live target re-verification.
- Added a **Batch Commands** dialog on receivers (including sticky all-target test mode even when
  no trackers are awake) and **Tracker Details** debug controls for fixed-rate test mode, TDMA,
  Meow, power/WoM, sensor and temperature-calibration settings, and scope-filtered calibration
  resets.
- Synced 8-level tracker motion outline glow across **Devices Overview**, **Receiver Details**,
  **Calibration**, and **Firmware** (including multi-sensor Wi-Fi devices), and auto-dismissed
  completed sensor calibration banners across tab switches.

### Changed

- Replaced single-tracker wireless unpair on SlimeNRF receivers with confirmed remote shutdown,
  added **Shut down all** beside **Sleep all (WoM)** with a reminder that remote shutdown only
  powers off awake trackers, enforced binary HID command capability gating without legacy console
  fallback, and extended wireless relay command timeouts to 12 seconds.

### Fixed

- Reduced foot skating, OpenVR SSW/ASW reprojection jitter, and torso/leg ripple: coasted damped
  headset velocity through OpenVR pose rewinds corroborated by lockstep controllers, slewed brief
  head optical relock snaps, added a critically-damped Head SSW staircase filter, ramped the
  rotation-prediction differentiation floor toward 8 ms on sustained 200 Hz HID streams, held
  planted foot anchors across wide bilateral hip sway and bowed squats, smoothed floor-contact
  onset and straight-leg IK extension/pole transitions, stabilized straight-leg virtual knee pole
  under forward ankle shift in game proportions, and applied two-pole velocity smoothing to torso
  and leg virtual trackers before SteamVR prediction.
- Fixed **Pause tracking** allowing chest rotation to move the neck or shift frozen body bones by
  restoring the frozen body before head/neck imputation, skipping supine foot twists, gloves, and
  mocap travel while paused, and suspending Continuous Calibration heading updates until tracking
  resumes (#12).
- Supported SlimeNRF USB receivers using non-default HID usage pages (such as `0xFF00` on
  third-party receivers) behind a parseability probe while preferring `0x0001` when present,
  filtering HID console frames, and preserving the first packet.
- Stopped wireless sensor calibration observation immediately on terminal failure and handled
  out-of-order storage warnings without dropping late completion outcomes.
- Fixed Windows installer upgrades failing to close DangoFBT while SteamVR stays open by giving
  the SteamVR overlay helper a hidden Restart Manager window, binding it to a `KILL_ON_JOB_CLOSE`
  Job Object, awaiting runtime teardown on exit, and gracefully closing running desktop and
  overlay processes during installation.
- Waited for in-flight in-process server shutdown before starting a new engine session so rapid
  teardown/relaunch cycles do not fail with a transient `shutting-down` startup error.

## [26.12.0-beta.8] - 2026-12-28

### Added

- Added a **Devices** workspace (Beta) for SlimeNRF receivers and trackers with a unified
  overview, live pairing, RF channel control and RSSI scan, guided sensor calibration with 3D
  guides, wireless ESB OTA and wired firmware updates (UF2, OpenDFU, ESP serial), HID console
  support, developer tools (`.hidlog`, `.slimecap`, VQF replay), and plugin API 1.2 device
  panels.
- Added per-port command history in **Device Console** (up to 100 entries per port) with
  Up/Down arrow recall, mouse-wheel recall over the input, unsent draft preservation, and a
  clickable recent-commands menu.
- Added keyword filtering to dropdown `Select` pickers.

### Changed

- Renamed USB Serial Console to **Device Console** across Settings, Devices, Receiver Details,
  and the top bar to reflect both USB serial (CDC) and HID consoles, and kept keyboard focus in
  the command input across consecutive sends.
- Home, Tracker Assignment, and Receiver Detail views now display each receiver's hardware
  model alongside its ID (for example `SlimeNRF Receiver ProMicro #...`) when no custom name is
  set. Sorting Home by body part now keeps a **Receivers** section visible below the tracker
  list with connection status, detail links, remote HID indicators, and live radio metrics
  charts.
- Upgraded to NSH 0.11.1 and `vr-overlay-rs` v0.2.1, and subsetted the bundled `NotoSansSC-UI`
  font to standard CJK and non-Han character sets to reduce package size.
- Bumped the `.dango` recording checkpoint format to v4 for updated solver and reset state.

### Fixed

- Improved low-TPS SlimeNRF HID tap detection across sparse quiet gaps and added a 40 ms
  simultaneous shock veto window to reduce false triggers from body impacts.
- Stabilized bilateral and half-kneeling hip height under game proportions, removed mid-load
  dips under combined leg scaling and knee shift, and smoothed knee contact support
  transitions.
- Anchored locked feet through deep squats and stand-up cycles without floating ankles, and
  scaled skating-correction release smoothing with foot velocity to reduce landing whip.
- Eliminated supine and seated foot toe-out after a lying yaw reset while keeping standing
  posture straight.
- Fixed Settings log and file list scroll-edge measurement so pull-to-switch between settings
  sections follows actual scroll bounds.

## [26.12.0-beta.7] - 2026-12-27

### Added

- **Settings → SteamVR / Monado** now shows the active virtual tracker count, sent bone list,
  and a **Not sending** status (distinguishing input-only headset and controller mode from having
  no active trackers). Added a note in **SteamVR / Monado** and **Bone Routing → Legs**
  explaining that ankle (lower leg) and foot trackers combine into one virtual foot tracker per
  leg (while VMC still sends lower leg and foot bones separately).

### Fixed

- Aligned SteamVR controller wrist orientation with each controller render model's OpenXR palm
  pose (falling back to OpenXR grip orientation, then the controller preset) without moving the
  default wrist target, controller rays, or floor measurement axes. Repeat **Glove calibration**
  if you previously calibrated finger sensors against a controller as the wrist reference.
- Input-only SlimeNRF v2 USB receivers now fall back cleanly to passive reads when HID output
  probes are rejected (such as Windows `ERROR_INVALID_FUNCTION`) without downgrading writable
  handles on transient stalls. Desktop and Android USB OTG also ignore SlimeNRF auxiliary HID
  usage pages (`0xFF00` data collection and `0xFF01` HID console) and require a real HID
  interface on Android so UF2 bootloaders are never claimed.
- Supported SlimeNRF wireless receivers using non-standard `1209:7690`–`7693` PIDs across
  desktop, Android USB OTG, Linux udev rules, and remote receivers (normalizing forwarded
  receiver PIDs to `7690` for older hosts while keeping direct USB trackers gated behind
  **Trackers over USB**).
- Included stationary telemetry-alive and WoM-sleeping SlimeNRF HID trackers in **Full Reset**
  baseline seeding and **Step Mounting** (**Guided**, **Quick Step**, and **Classic**) instead of
  dropping them after 1.5 s without rotation updates. Left/right swap suggestions and undo now
  survive WoM sleep, rebooted trackers clear pre-reboot rotation history so stale poses cannot be
  reused, and **Classic** rejects mid-motion dropouts whose trailing acceleration did not settle.
- Kept tracker motion highlights visible as a crisp static outline when OS reduced motion is
  enabled (including Windows **Animation effects** off / performance mode). Motion detection now
  uses a 500 ms sliding window combining 100 ms lookback and per-step deltas for consistent
  feedback across 10/30/90 Hz rates and rapid shakes, and finger and toe assignment buttons now
  show motion outlines too.

## [26.12.0-beta.6] - 2026-12-26

### Added

- Scale **Torso length** independently of leg length (75%–125%) and adjust **Ankle height** and
  **Ankle forward / back** (±10 cm) in **Body Proportions → Game offsets** without pulling the
  hip or knee out of place.
- Mask displayed VRChat avatar IDs by default and add custom remarks in **Game offsets** and
  **Integrations**, with a toggle to reveal the full ID when needed.
- Desktop builds automatically sync signed extension revocation lists (CRL) from the update feed
  on startup, on **Plugins** refresh, and before installing a `.nshpkg`.

### Changed

- **Ankle center (Recommended)** is now the default **Foot output position**.
- **Check skeleton in VR** is now available globally across the Body Proportions workspace with
  **Free tape (hold trigger)** selected by default and a quick action bar along the bottom.
- Removed the duplicate standalone **Game offsets** settings page; use the **Game offsets** tab
  under **Body Proportions** instead.
- Marked **AutoBone** and **Controller tracking fallback** as **Beta** with accuracy caveats.
- Muted the VRChat **FBT spine mode** warning by default (existing profiles migrate once while
  preserving explicit unmutes).
- Beta and Nightly installations keep their subscribed release channel when applying a newer
  Stable release through an in-app update.
- Windows installer remembers the chosen language on upgrades, selects the SteamVR driver install
  task by default unless `vrserver.exe` is running, and only enables the firewall task when
  required rules are missing or legacy rules remain. In-app docs links, ESP driver downloads, and
  Linux Pressure Vessel IPC paths now use `dangovr.dev` / `dev.dangovr.DangoFBT`.

### Fixed

- Comparing both skeletons in VR no longer makes the entire overlay blink when SteamVR runs out
  of slots. As you turn your head, DangoFBT reuses slots from bones and markers outside both
  eyes’ fields of view.
- Stabilized the analytical knee IK pole and straight-leg compression travel so legs no longer
  snap or jitter near full extension.
- Stabilized the pelvis when the knees turn far apart in a seated pose, preserved the gap between
  facing soles, kept side-by-side raised ankles from crossing under leg scaling, and kept each
  big toe aligned with its foot.
- Adjusting game knee height shifts both knee and ankle on bent or lifted legs while keeping
  planted feet pinned, and floor clipping lifts straight legs from the hip instead of bending
  the knees when lying face down.
- Fixed an intermittent Windows shutdown race when relaunching the embedded server and serialized
  GPU viewport readback callbacks.

## [26.12.0-beta.5] - 2026-12-25

### Added

- Set tracker offline and low battery alerts separately in **Settings → Behaviour → Desktop**.
  HID trackers still report low battery, but disconnect and reconnect alerts require **Include HID trackers**.

### Changed

- **SteamVR overlay app** is off by default for new profiles. Existing choices are preserved.
  The in-VR calibration guide stays on by default. Tracker alerts are smaller and appear below the center of the view.
- Windows releases idle dashboard textures, loads the bundled Chinese font directly from disk,
  and spends less CPU and GPU time animating the tracker list.
- Updated the welcome mascot and dango family illustrations with refreshed vector artwork and onboarding framing.

### Fixed

- Continuous Calibration no longer counts delayed HID samples twice or mistakes a smooth yaw reset for movement.
- Keep extended knees from flipping when adjusting game proportions and release foot support sooner when lifting a foot.
- Keep both skeletons, the measuring tape, and its readout visible together during a VR skeleton check.

## [26.12.0-beta.4] - 2026-12-25

### Added

- Forward a SlimeNRF USB receiver from another computer or Android device to the tracking host over
  an authenticated QUIC link. Pair in **Settings → Remote receivers** by local discovery, manual
  address, or one-time link, or run `dangofbt-server --forward-hid HOST:PORT`. Saved tracker
  assignments follow the receiver when you plug it back into the host.
- Pick any active host network interface for the pairing address, and set host **Motion
  redundancy** (**Auto**, **Off**, **Force Copy-1**, or **Force Copy-2**) for noisy Wi-Fi or
  testing. Android now checks **Background battery usage** and prompts to **Allow unrestricted**
  for screen-off USB forwarding.
- Measure any 3D distance in **Check skeleton in VR** with **Free tape (hold trigger)**. Hold the
  trigger between two points to view the 3D ruler and total centimeter distance in the headset,
  while the desktop panel also shows vertical and horizontal distances. Apply the result directly
  to hip width, shoulder width, or limb lengths.
- Choose where SteamVR and VRChat place foot trackers with **Foot output position** (**Instep near
  ankle (Recommended)**, **Ankle joint**, or **Classic forefoot (SlimeVR)**). **Check skeleton in
  VR** also adds **Foot Shift** measurement and a flat-sole foot silhouette.
- Run **Full Reset**, **Yaw Reset**, and **Mounting Calibration** directly from **Game offsets**
  without discarding unsaved edits.
- Enter tape-measured **Hip height**, **Knee height**, and **Eye height** (in cm) inside the
  collapsible **Enter measured heights (Hip / Knee)** panel in **Body Proportions → Manual** to
  compute thigh, shin, and torso lengths in one step.
- Display an **IMU calibration anomaly** warning in **Tracker details** when linear acceleration
  persists while a tracker is still. The warning catches accelerometer or gyroscope miscalibration
  before it causes waist or limb twist during spins.
- Drag to resize the **Home** sidebar, **Settings** menu, and **Body Proportions** 3D preview pane,
  and find more settings and pages in **Search settings and pages**.
- Retain per-port USB serial console logs across disconnects and page switches, keep a port open in
  the background with a top-bar indicator, and match SlimeNRF dongles by USB serial number with a
  direct serial console shortcut.
- Control floated SteamVR dashboard tabs with controller rays, clicks, drags, and scroll after
  closing the dashboard, with a steadier desktop mirror and in-VR guide, and view the bundled
  OpenVR driver version in SteamVR status.
- Forward raw SlimeNRF HID reports over local IPC (`DangoFBTRpc` and `SlimeVRRpc`) for external
  companion tools.

### Changed

- Unified **Body Proportions** into a four-tab workspace (**Height & legs**, **Manual**,
  **AutoBone**, and **Game offsets**) with a shared side-by-side 3D preview. **Check skeleton in
  VR** stays active across tab switches, and displayed height updates after manual or VR edits.
- Redesigned **Game offsets** with grouped **Game proportions** and **Binding point offsets** layer
  switches, a sticky save and cancel bar, and a leave confirmation (**Save & switch**, **Discard &
  switch**, or **Cancel**) for unsaved changes.
- Widened **Game proportions → Total leg length** to cover 75% to 125% instead of 90% to 110%,
  added a 5 mm planted-contact tolerance so standing adjustments keep feet on the floor, and added
  an inline status banner with VRChat calibration-order guidance. *(Profiles saved with Total leg
  length outside 90% to 110% are not backward-compatible with earlier beta releases.)*
- Relaxed **Quick Measure Legs** grip-tilt tolerances (warning at 20°, limit at 35°) and sample
  spread limits (warning at 1.5 cm, limit at 3.0 cm), and added live tilt feedback, **Use SteamVR
  room floor (skip floor touch)**, and single-sample undo.
- Enabled continuous calibration by default and removed it from the tracking checklist. Hid the
  network profile checklist item by default when using USB receivers.
- Named unassigned HID trackers by localized prefix, short hardware ID, and pairing index (for
  example, `Tracker XXXXX (#N)`). Renamed **Remote HID receivers** to **Remote receivers** because
  forwarding works over any network, not only a local network, and renamed **Settings → About** to
  **Settings → About & Updates** on desktop.
- Synced the configured release channel automatically on startup when you install a build from a
  different channel (for example, Beta over Nightly).
- Closed the Windows installer automatically once installation finishes.

### Fixed

- Fixed a restart failure on Windows 10 builds (such as 2004, Build 19041) where stale local IPC
  sockets blocked relaunch, with automatic cleanup and a fallback socket path.
- Improved leg accuracy and finish speed in **Guided** step mounting. Oblique strides now defer to
  knee bend and heel raise, verified bend and heel angles take priority over stride estimates, and
  guided leg angles align to stride heading. Qualifying movements can finish early after a 600 ms
  settled hold, reducing unnecessary waiting after a motion completes.
- Preserved the full-reset mounting baseline when you tilt or turn your head after a full reset, so
  mounting calibration no longer asks for another full reset.
- Reduced upward chest arching when lying on your back without an upper-chest tracker, and reduced
  lateral chest-to-hip skew when lying flat on your back or stomach without affecting side-lying
  poses, torso curves, or leg swings.
- Stabilized **Game proportions** leg tracking with lengthened legs during kneeling and W-sit
  postures, and prevented seated knee-hugging poses from locking skating correction, collapsing
  floor clearance, or crossing the knees under leg-length and knee-height changes.
- Softened deep-flexion knee limits, foot-shift knee alignment, and toe-pitch behavior.
- Hardened SlimeVR v21 body-proportions import and guarded against placeholder 0.05 m foot lengths.
- Filtered SlimeNRF Raw Data CDC ports out of serial console discovery, and fixed **Setup Wizard**
  illustration sizing and framing across window sizes.

## [26.12.0-beta.3] - 2026-12-23

### Added

- Choose **Stable**, **Beta**, or **Nightly** in **Settings → About**. The desktop app checks for
  updates at startup, verifies signed manifests, shows release notes, and downloads updates in the
  background with one-click restart and install. Windows Setup and Linux standalone updates can
  update the app while SteamVR is running and apply driver changes after SteamVR closes. macOS
  standalone updates apply directly because macOS has no SteamVR driver.
- Open the bell button in the top bar to read signed announcements in **Announcements**, with
  unread count badges and offline caching.
- Drop a signed `.nshpkg` into **Settings → Plugins** to install it, and enable, disable, update,
  or remove installed plugins there. Plugins can add sidebar pages, tracker or receiver detail
  cards, and settings panels inside **Settings → Plugins**.
- Adjust **Game proportions** and **Binding point offsets** in 3D for SteamVR and VRChat OSC
  without changing measured body proportions. The 7 **Game proportions** can be saved per VRChat
  avatar, while the 8 **Binding point offsets** and switches apply across all avatars in the
  profile. Drag sliders for a live preview, and compare avatar fits in VR or side by side during
  motion replay.
- Keep **Check skeleton in VR** active beside **Body Proportions** while editing proportions live,
  and mark repeated controller contacts to check spread and preview proposed bone lengths before
  applying.
- Connect SlimeNRF USB receivers to M-series iPads over USB with the bundled USBDriverKit extension
  and automatic OSCQuery discovery.
- Connect Linux clients over the `@SlimeVRRpc` abstract namespace socket alongside `DangoFBTRpc`
  and `SlimeVRRpc`.

### Changed

- Simplified **Body Proportions** around standing and VR height tools, eye-height-preserving **Hip
  height** and **Knee height** sliders, a 3-point controller quick-measure wizard (floor, lateral
  knee, and lateral hip), and a four-step troubleshooting guide. **AutoBone** now uses five-segment
  torso lean coverage and can finish early at 16 seconds after half-squats and straight-leg leans.
- Simplified Windows Setup to two SteamVR choices and three optional tasks (firewall rules, ESP USB
  drivers for Wi-Fi trackers, and a desktop shortcut). Upgrades close and restart DangoFBT
  automatically and reuse unchanged SteamVR driver files. Windows portable installs still require
  closing SteamVR before updating.
- Displayed each tracker's mounting state (calibrated, manual, or uncalibrated) in **Tracker
  details**, with contextual hints, a quick mounting lock toggle, and clearer manual-mounting
  actions.
- Downsampled BVH exports to 125 Hz and added an initial rest T-pose frame matching the recording's
  active body proportions.
- Aligned SlimeNRF Butterfly v3 USB HID framing and protocol negotiation across desktop and Android
  USB OTG.
- Upgraded the desktop app and SteamVR overlay to Native Shell (NSH) 0.11.0, and capped the bundled
  OpenVR driver log at 12 MB on startup.

### Fixed

- Waited for SteamVR readiness before starting background clients on Windows, and fixed local IPC
  handoff across in-app updates so the SteamVR driver reconnects without restarting SteamVR.
- Reduced foot sliding during weight shifts, single-leg stance, and turns in place, improved knee
  support when kneeling on a bed or straightening up, smoothed recovery after playspace floor
  shifts, and reduced pose update stalls.
- Fixed seated and supine yaw resets for extended, reclined, or pre-drifted legs so knees no longer
  cross when extending, and eased sideways knee bend and torso drift when lying down.
- Fixed pose-based shoulder mounting yaw across arm poses, prevented reverse elbow bends near full
  extension, and kept game elbows smooth when wrists reach past the avatar's arm length.
- Cross-checked guided leg movements against stride cues, skipped redundant movements when earlier
  measurements agree, and handled natural leg wobble, coupled heel twist, and quiet legacy HID
  baselines without getting stuck.
- Kept the **Tracker details** model in the raw sensor frame across full resets while the skeleton
  preview still follows the reset, and allowed **Full Reset** to recenter resting HID trackers.
- Fixed repeated standing-height edits so they scale custom bone ratios proportionally, saved
  calibrated floor handoff from VR eye-height measurements, and rejected negative proportions on
  load.
- Capped Windows desktop mirror capture to 30 Hz, kept the 3D calibration guide mounted across
  steps, stabilized VR skeleton comparison bones, followed SteamVR playspace moves during VR
  checks, and reduced SteamVR driver update stalls.
- Fixed narrow modal dialog widths, widened **Search settings and pages**, and replaced the
  connected-trackers exit checkbox with a dedicated disable-warning toggle so dismissing it does
  not change the close-to-tray preference.

## [26.12.0-beta.2] - 2026-12-19

### Changed

- Displayed the mounted tracker case and physical directional arrows in **Tracker details** so
  sensor orientation is visible at a glance.
- Sorted step mounting results by body part.
- Scoped hand IK priority per arm so VR controllers no longer pull arms that already have tracked
  elbows.

### Fixed

- Kept the floating SteamVR desktop mirror window visible outside the dashboard and kept Windows
  capture running across dashboard switches.
- Recovered stalled SteamVR overlay panels and calibration cues, fixed overlay shutdown order, and
  stopped the overlay from relaunching SteamVR after SteamVR quits.
- Rejected reversed knee bends (rising up instead of bending down) during **Guided** step mounting.
- Limited mixed hand-tracking support to controller-and-glove pairs so standard VR controllers
  reconnect cleanly.
- Preserved lying posture while torso trackers sleep, preserved leg turns during drift correction,
  and reset quiet foot trackers cleanly.
- Preserved measured floor heights and folded-leg posture during floor correction, and synced
  displayed height in manual editing and **AutoBone** to current bone lengths.

## [26.12.0-beta.1] - 2026-12-18

First public beta release. Earlier internal test builds before `26.12.0-beta.1` are consolidated
into this baseline.

### Added

- Single-process Rust and Native Shell (NSH) full-body tracking app for Windows, Linux (standalone
  archive and Flatpak), macOS, and Android, alongside headless `dangofbt-server` and demand-driven
  3D skeleton, IMU, and calibration viewports.
- Wi-Fi tracker support over UDP (`6969` data and `35903` discovery), ESP Wi-Fi provisioning
  (`SET BWIFI`), over-the-air `.bin` firmware updates (`8266`), SlimeNRF USB HID receiver and
  direct tracker support (`v2` and `v3`, including Android USB OTG), and a UTF-8 ANSI USB serial
  console.
- 500 Hz 61-bone skeleton solver with analytical two-bone limb IK, anatomical and classic joint
  constraints, skating correction, floor clipping, headset-free motion capture, and 50 Hz
  continuous calibration.
- **Guided**, **Quick Step**, and **Classic** step mounting, pose mounting, height measurement,
  local **AutoBone** body-proportion fitting, manual proportion editing, and finger and toe
  calibration.
- Bundled SteamVR `dangofbt` OpenVR tracker driver, controller shortcuts, Start and Close with
  SteamVR options, and a Windows and Linux SteamVR dashboard and in-headset calibration overlay.
- VRChat OSC (`9000` and `9001`) with OSCQuery and mDNS discovery, VMC (`39539` and `39540`) with a
  multi-VRM avatar library, SolarXR WebSocket (`:21115` with `:21110` compatibility), and local IPC
  (`DangoFBTRpc` with `SlimeVRRpc` compatibility).
- Motion recordings (`.dangofbt_rec`) with offline replay, timeline markers, clip export, and BVH
  animation export.
- Read-only configuration import from SlimeVR v21 (`vrconfig.yml`) and v22 (`global.json`),
  multi-profile management, 10 color themes (5 dark and 5 light), and 30 interface languages with
  bundled Noto Sans SC font and right-to-left layout support.
