# Changelog

English | [简体中文](CHANGELOG.zh.md)

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Calendar Versioning](https://calver.org/#scheme)
with [SemVer](https://semver.org/) prerelease suffixes:

- Stable releases are `YY.MM.BUILD`: `YY` is the last two digits of the UTC year, `MM` is the
  unpadded UTC month (`1`–`12`) in which the release is published, and `BUILD` counts the stable
  releases of that month, starting at `0` (for example, `26.12.0`, `26.12.1`, `27.1.0`).
- Pre-releases are `YY.MM.BUILD-beta.N`: the core is the version the pre-release would carry if
  promoted to stable at that moment. `N` counts pre-releases since the last stable release; it
  carries across month boundaries and resets only when a stable release ships.
- Pre-release numbering never predicts the version of the eventual stable release, and versions are
  assigned when a build is published, never before.

## [Unreleased]

## [26.12.0-beta.4] - 2026-12-25

### Added

- Forward a SlimeNRF USB receiver from another computer or Android device to the tracking host
  over an authenticated QUIC link. Pair devices under **Settings → Remote receivers**
  using local discovery, a manual address, or a one-time pairing link, or run a headless relay with
  `dangofbt-server --forward-hid HOST:PORT`. Saved tracker assignments follow the receiver when
  you plug it back into the host.
- Pick any active host network interface to fill the pairing link address, and override host
  motion redundancy (**Auto**, **Off**, **Force Copy-1**, or **Force Copy-2**) for noisy Wi-Fi
  or testing.
- Check and allow unrestricted background battery usage in Android **Remote receivers**
  so USB forwarding stays active in the background and when the screen turns off.
- Measure arbitrary 3D distances in **Check skeleton in VR** with the new **Free tape** mode:
  hold the controller trigger from point A to point B to see a golden 3D ruler segment and
  midpoint centimetre readout in the headset, inspect vertical ΔY and horizontal span, and
  apply the distance directly to hip width, shoulder width, or limb lengths.
- Added a **Foot output anchor** selector for lower-body tracking output, along with `FOOT_SHIFT`
  measurement and a flat-sole foot silhouette in **Check skeleton in VR**.
- Run **Full Reset**, **Yaw Reset**, and **Mounting Calibration** directly from **Game offsets**
  without discarding unsaved drafts.
- Surface a stationary IMU calibration anomaly warning in **Tracker details** when sustained
  linear acceleration remains while the tracker is still, helping diagnose accelerometer or
  gyroscope miscalibration before it causes spin-induced waist or limb twist.
- Enter tape-measured **Hip**, **Knee**, and **Eye** heights (in cm) directly inside a collapsible
  **Measured key heights** panel in **Body proportions → Manual** to scale lower-body segments in
  one step.
- Added floating pointer input for the SteamVR overlay and stabilized the desktop mirror and
  in-VR calibration guidance.
- Retained per-port serial console logs, added background serial open mode, and matched SlimeNRF
  dongles by USB serial number.
- Added drag-to-resize split panes for the **Home** sidebar, **Settings** navigation menu, and
  **Body proportions** 3D preview, and expanded **Quick Search**.
- Added raw HID tap and `DFH1` desktop IPC forwarding frames on `DangoFBTRpc`/`SlimeVRRpc`.
- Versioned the bundled SteamVR OpenVR driver manifest and reported driver versions in SteamVR
  status.

### Changed

- Unified **Body proportions** into a 4-tab workspace (**Height & legs**, **Manual**,
  **AutoBone**, and **Game offsets**) that shares an unobstructed side-by-side 3D skeleton
  preview and keeps **Check skeleton in VR** active across tab switches.
- Synced the displayed height in **Body proportions** after manual or VR proportion updates.
- Redesigned **Game offsets** with grouped **Game proportions** and **Binding point offsets**
  layer controls, a sticky Save/Cancel bar in the workspace, and a leave confirmation prompt
  (**Save & switch**, **Discard & switch**, or **Cancel**) whenever navigating away with
  unsaved changes.
- Widened **Game proportions → Total leg length** from `90–110%` to `75–125%`, allowed `5 mm` of
  planted-contact conflict tolerance so proportion shifts apply reliably in natural standing
  without lifting planted feet off the floor, and added an inline status banner with VRChat
  calibration-order guidance. *(Profiles saved with `legPercent` outside `90–110%` are not
  backward-compatible with older beta releases.)*
- Relaxed **Quick Measure Legs** grip-tilt and repeat-spread tolerances (`20°` soft warning /
  `35°` hard limit; `1.5 cm` warning / `3.0 cm` limit), adding live tilt feedback, a SteamVR
  room-floor option to skip bending down, and single-sample undo.
- Enabled continuous calibration by default and removed it from the tracker checklist; hid the
  network profile type checklist item by default when using receiver connections.
- Named unassigned HID trackers by short hardware ID and pairing index with localized prefixes.
- Renamed **Remote HID receivers** to **Remote receivers** and clarified that forwarding works
  over any network, not only LAN.
- Automatically switched the configured update channel to match the installed build's channel
  when switching channels (for example, installing Beta over Nightly).
- Closed the Windows installer automatically after completion without waiting for a manual
  **Finish** click.

### Fixed

- Fixed Windows 10 builds (such as 2004 / Build 19041) failing to remove stale
  `%TEMP%\DangoFBTRpc` / `SlimeVRRpc` sockets (`os error 10048`) after restarting the app by
  probing `IO_REPARSE_TAG_AF_UNIX` via `FindFirstFileW` and falling back to
  `%TEMP%\dangofbt\DangoFBTRpc` if stale removal fails.
- Improved **Guided step mounting** leg accuracy and completion speed: deferred oblique stride
  legs to knee bend / heel raise, preserved verified Bend/Heels angles over Step 1 stride
  estimates, aligned Guided leg angles to the stride heading, and used mean-hold return limits
  with a `600 ms` settled early-finish guard to prevent post-motion waiting stalls.
- Preserved full-reset mounting baselines when tilting or turning the head after a full reset so
  mounting calibration no longer falsely requires another full reset.
- Attenuated supine upper-chest over-pitch arching when the upper chest is untracked so lying
  flat with a pitched-back waist no longer makes the chest bulge upward.
- Reduced supine/prone chest-to-hip lateral skew by fading active-spine negative extrapolation
  while lying flat and easing anatomically impossible horizontal pelvis Z-kinks between aligned
  upper-torso and straight-thigh sensors without affecting real C-curves, leg swings, or
  side-lying poses.
- Stabilized **Game proportions** leg tracking under longer leg scales and kneeling/W-sit
  postures by keeping the 32 ms foot-contact window active even when skating correction is off
  or released, smoothing support weights and 500 Hz mapped velocities, and preventing seated
  knee-hugging poses from locking skating correction, collapsing floor-clip IK across short
  hip-ankle chords, or crossing knees under leg-length and knee-height adjustments.
- Softened deep-flexion knee limits, `foot_shift` knee pole, and `toe_snap` pitch.
- Hardened SlimeVR v21 body-proportions import and guarded `0.05 m` foot-length stub values.
- Filtered SlimeNRF Raw Data CDC ports out of serial console discovery.
- Fixed onboarding wizard illustration sizing and framing across viewports.

## [26.12.0-beta.3] - 2026-12-23

### Added

- Choose Stable, Beta, or Nightly in **Settings → About**. The desktop app checks for updates
  on startup, shows release notes, and downloads updates in the background. Open the bell in
  the top bar to read announcements.
- Drag a signed `.nshpkg` file into **Settings → Plugins** to install it. You can enable,
  disable, update, or remove plugins there.
- Adjust game tracker offsets in 3D for SteamVR and VRChat OSC without changing your measured
  body proportions. Compare avatar fits in VR or side by side during replay.

### Changed

- Windows Setup reuses unchanged SteamVR drivers. If SteamVR is running, the installed app can
  update now and apply driver changes when SteamVR closes. Windows portable users still need
  to close SteamVR before updating.
- Measure hip and knee height with one controller and fine-tune proportions while checking
  your skeleton in VR. Guided calibration skips redundant movements when measurements agree.
- BVH exports now start with a T-pose and use 125 Hz motion data.
- Updated the desktop app and SteamVR overlay to Native Shell (NSH) 0.11.0.

### Fixed

- On Windows, DangoFBT now waits for SteamVR to be ready before connecting background clients.
  The driver reconnects after an in-app update without a SteamVR restart.
- Reduced foot sliding during weight shifts and knee jumps when kneeling or straightening up.
  Resetting yaw while seated or lying down is less likely to make the knees cross.
- Corrected USB communication with SlimeNRF Butterfly v3 receivers on desktop and Android.

## Feature and change history through beta.3

### Added

- Single-process Rust and Native Shell (NSH) full-body tracking application for Windows, Linux
  (archive and Flatpak), macOS, and Android, alongside the standalone headless `dangofbt-server`
- Wi-Fi tracker support over UDP (`6969` data, `35903` discovery), ESP Wi-Fi provisioning
  (`SET BWIFI`), and over-the-air `.bin` firmware updates (`8266`)
- SlimeNRF USB HID receiver and direct tracker support (`v2` and `v3`), including USB OTG on Android
- Built-in UTF-8 / ANSI USB serial console for ESP and nRF devices, with Win32 DTR/RTS preservation
  on non-ESP ports
- 500 Hz 61-bone skeleton solver with analytical two-bone limb IK, anatomical and classic joint
  constraints, skating correction, floor clipping, headset-free motion capture, and 50 Hz
  continuous calibration
- Step mounting (**Guided**, **Quick Step**, and **Classic**), pose mounting, height measurement,
  local **AutoBone** body-proportion fitting, manual proportion editing, and finger/toe calibration
- Bundled SteamVR `dangofbt` OpenVR tracker driver, controller shortcuts, Start/Close with SteamVR
  lifecycle options, and Windows/Linux SteamVR dashboard and in-headset calibration overlay
- VRChat OSC (`9000`/`9001`) with OSCQuery/mDNS discovery and avatar info, VMC (`39539`/`39540`)
  with a multi-VRM avatar library, SolarXR WebSocket (`:21115` with `:21110` compatibility), and
  local IPC (`DangoFBTRpc` with `SlimeVRRpc` and Linux `@SlimeVRRpc` abstract namespace socket
  compatibility)
- Demand-driven 3D skeleton, IMU, and calibration guide viewports with bounded software fallback
- Motion recordings (`.dangofbt_rec`) with offline replay, timeline markers, and clip export, plus
  BVH animation export
- Read-only configuration import from SlimeVR v21 (`vrconfig.yml`) and v22 (`global.json`),
  multi-profile management, and 30 interface languages with bundled Noto Sans SC UI font and RTL
  layout support
- In-app desktop updater with default-on automatic startup checks (15-minute cooldown on Stable/Beta,
  every launch on Nightly), interactive update modal (Markdown release notes, background download
  progress, one-click restart and install), **Settings → About** channel selector (Stable/Beta/Nightly),
  and top-bar update pill: verifies Ed25519 manifests and SHA-256 digests, hands off Windows Setup
  upgrades silently (`/APPUPDATE=1`) through an out-of-directory helper, updates clean portable ZIP/tar
  archives via `nsh/updater`, and falls back to manual download instructions for mixed, read-only, or
  package-managed installations
- Signed in-app **Announcement Center** in the top bar (bell button with unread count badge, responsive
  Master-Detail dialog, safe `https://`-only Markdown rendering, Ed25519 feed verification, verified
  disk cache, and atomic read-state persistence) alongside `dangofbt-release sign-announcements` and
  `verify-announcements` commands
- Plugin Host API 1.1 (`sdk/dango-plugin-api.d.ts`, `examples/plugin-template`, `docs/PLUGINS.md`)
  with sidebar pages, tracker/dongle detail cards, and settings tabs, plus **Settings → Plugins**
  extension store management for installing, enabling/disabling, updating, and removing signed
  `.nshpkg` packages (including file drag-and-drop, root-key verification, and Windows/Linux
  single-instance launch guards)
- Release verification and signing tooling (`tools/dangofbt-release`), split-trust GitHub Actions
  release workflow (`.github/workflows/release.yml`), release runbook (`docs/RELEASE_RUNBOOK.md`),
  headless `dangofbt-server` archive packaging, and cross-platform release signing hooks (Windows
  Authenticode and `SignedUninstaller`, macOS Developer ID/notarization `.dmg`/`.zip`, Android
  release keystore APK/AAB, and iPadOS build-number and DriverKit entitlement checks)

### Changed

- **Settings → About** displays the integer build number alongside version, commit SHA, and build
  time; updater preferences are stored at machine scope outside wearer profiles, Windows Setup and
  Linux/macOS standalone updates defer OpenVR driver updates until SteamVR closes (and auto-apply
  when SteamVR exits), while Windows Portable blocks replacement while SteamVR is running and all
  routes block during active recordings, calibration, or firmware flashing
- Windows Setup now offers two SteamVR choices and three optional tasks: firewall exceptions,
  ESP USB drivers for Wi-Fi trackers, and a desktop shortcut. Receiver users can skip the ESP drivers.
- Windows Setup closes and restarts DangoFBT if it is running during an upgrade. It reuses
  the SteamVR driver if its files are unchanged.
- **Check skeleton in VR** now keeps the SteamVR comparison overlay active while you edit manual
  body proportions in real time: on wide windows it docks beside the proportions list (sharing the
  right pane with **3D preview** tabs), and on narrow windows closing or hiding the floating panel
  leaves a non-blocking active bar with live readings and an explicit **Stop VR check** control.
- Simplified **Body Proportions** into a three-tier workflow: the default page now pairs standing
  height and VR height measurement with eye-height-conserving **Hip height** and **Knee height**
  sliders, an in-page same-grip 3-point controller quick-measure wizard (floor, lateral knee,
  lateral hip), collapsible eye-height details, a four-step troubleshooting guide, and a standalone
  shortcut to **Game Offsets**; **Manual Proportions** defaults to grouped editing, and **AutoBone**
  adds 5-segment torso-lean coverage (unlocking early finish at 16 s after half-squats and
  straight-leg forward leans) with floor-relative hip/knee summary rows and collapsible 9-bone
  details.
- **Tracker Details** now displays each tracker's mounting status (calibrated, manual, or
  uncalibrated) with contextual hints, a quick lock/unlock mounting toggle, and clearer
  manual-mounting action labels.
- BVH exports now downsample motion recordings to 125 Hz and prepend an initial rest T-pose frame
  matching the recording's active body proportions.
- Aligned SlimeNRF Butterfly v3 USB HID wire format, bounded protocol negotiation, and unified
  64-byte USB output framing across desktop and Android USB OTG.
- The bundled SteamVR OpenVR driver now truncates its log file on startup when it exceeds 12 MB.

### Fixed

- A full reset no longer turns the model in Tracker Details. The skeleton preview still follows
  the reset.
- Guided step calibration no longer accepts straightening up as the start of a knee bend.
- Guided step calibration now handles natural leg wobble, coupled subtalar heel twist, minor
  straightening before a knee bend, stride-to-travel agreement gaps, and quiet low-rate legacy HID
  baselines without getting stuck or rejecting clean leg and foot cues.
- Foot skating correction now holds steady under tracker jitter, single-leg stance, turns in place,
  and 5/6-tracker setups, blends smoothly across heel lift, deep torso bends, and kneeling
  transitions via a monotonic release gain, recovers from large upward playspace floor shifts,
  preserves angular-velocity filter prediction across 50 Hz heading calibration updates, and keeps
  bent or hyperextended leg IK exact without knee pops.
- Fixed body-height scaling and VR height measurement semantics: repeated standing-height edits with
  estimated eye height now proportionally scale the skeleton while preserving custom bone ratios,
  VR height measurement scales the skeleton to the measured eye height and records the calibrated
  floor for session handoff, and malformed negative proportions are rejected cleanly on load.
- Seated and supine yaw resets now align chair-angled, reclined, bent-knee, and pre-drifted legs
  without folding hip roll into inward yaw and crossing knees when extending legs.
- Windows `AF_UNIX` desktop IPC sockets and updater handoff child processes no longer inherit
  socket handles across in-app upgrades, so the SteamVR OpenVR driver reconnects automatically
  after updating while SteamVR is running, and driver IPC writes now time out and reconnect
  cleanly if a peer stalls.
- Fixed shared `Dialog` width detection so dialogs specifying `max-w-*` keep their responsive width
  instead of shrinking to minimum content width, and widened **Search settings and pages** with an
  adaptive-height results list.
- Fixed pose-based shoulder mounting yaw estimation so shoulder orientation stays laterally aligned
  across arm poses.
- Replaced the "remember my choice" checkbox on the connected-trackers exit warning with a dedicated
  "Don't warn me again when trackers are connected" toggle so dismissing the warning does not
  overwrite the close-to-tray preference.
- Throttled OpenVR driver tracker property retry bursts and moved `VRProperties` writes outside the
  devices mutex to reduce SteamVR lock contention.
- Improved SteamVR overlay stability: capped Windows desktop mirror capture to 30 Hz, kept the 3D
  calibration guide viewport mounted across steps, added span hysteresis to VR skeleton comparison
  bone rendering, and captured overlay stderr to a size-capped log file.
