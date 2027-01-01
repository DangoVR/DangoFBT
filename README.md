<div align="center">
  <img src="assets/icons/icon-rounded.png" width="96" alt="DangoFBT icon">
  <h1>DangoFBT</h1>
  <p>A native Rust full-body tracking server and app for SteamVR, VRChat, and VMC, compatible with SlimeVR trackers, protocols, and configurations.</p>
  <p>
    <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-2ea44f" alt="License: MIT or Apache-2.0"></a>
    <a href="https://github.com/longbridge/nsh"><img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Native%20Shell-dea584" alt="Stack: Rust and Native Shell"></a>
    <a href="#build-from-source"><img src="https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android%20%7C%20iPadOS-0969da" alt="Platforms: Windows, Linux, macOS, Android, iPadOS"></a>
  </p>
  <p>
    <b>English</b> | <a href="README.zh.md">简体中文</a>
  </p>
  <p>
    <a href="#highlights">Highlights</a> ·
    <a href="#compare-with-slimevr">Compare with SlimeVR</a> ·
    <a href="#connect-your-trackers">Quick start</a> ·
    <a href="#build-from-source">Build from source</a> ·
    <a href="CHANGELOG.md">Changelog</a>
  </p>
</div>

## Why DangoFBT

[DangoVR](https://dangovr.dev) builds DangoFBT in Rust and [Native Shell](https://github.com/longbridge/nsh) so the tracking server and desktop interface run in one native process with no JVM, Electron, or WebView alongside your games. It runs on Windows, Linux, macOS, Android, and iPadOS, and works directly with SlimeVR trackers, protocols, and v21 or v22 configuration files.

## Highlights

### Native Rust app, solver improvements, and continuous calibration

The tracking server and UI share one Rust and Native Shell process with no JVM, Electron, or WebView. Minimizing the window stops 3D preview rendering while background tracking continues for SteamVR, VRChat OSC, and VMC.

- Solves a 61-bone skeleton with analytical 2-bone limb IK, anatomical per-axis joint constraints, and ankle-pivot foot-sole and limb-thickness contact.
- Places SteamVR and VRChat foot trackers at **Ankle center (Recommended)** by default, with one-click switching to **Instep near ankle** or **Classic forefoot (SlimeVR)** under **Foot output position** even when game offsets are off.
- Runs 50 Hz 6-axis Continuous Calibration on by default with no pose recording. It applies per-tracker rest lock, lying and seated slow-drift compensation, and a bypass toggle.
- Handles seated and lying yaw resets without trusting a pillow-tilted headset, and gives knees temporary support above the floor when kneeling on a bed.

### Guided calibration, VR measurements, and per-avatar game proportions

Mounting, physical measurements, and game avatar tuning live in one workflow with side-by-side 3D previews and in-headset SteamVR tools.

- Includes **Guided** (default) and **Quick Step** mounting alongside **Classic**, with left-first swap checks and undo.
- Groups proportions into a 4-tab **Body Proportions** workspace (**Height & legs**, **Manual**, **AutoBone**, and **Game offsets**) next to an unobstructed 3D preview.
- Adds 3-point controller quick leg measurement (with live tilt guidance and optional SteamVR room-floor mode) and a 40-second local **AutoBone** routine that unlocks **Finish Early** from 16 seconds once squats, straight-leg forward hip hinges, and neutral return are covered.
- Keeps **Check skeleton in VR** active across tabs for repeated joint probing and the **Free tape (hold trigger)** 3D distance ruler with an in-headset centimeter readout.
- Saves the ten 3D **Game proportions** per VRChat avatar, keeps the eight **Binding point offsets** and switches shared across avatars in your wearer profile, and updates SteamVR and VRChat OSC live as you drag sliders.

### SlimeVR and SlimeNRF hardware support

DangoFBT connects to existing Wi-Fi and nRF trackers on desktop, Android, and iPadOS, and bundles serial diagnostics, Wi-Fi setup, and ESP firmware updates on desktop.

- Supports Wi-Fi UDP trackers (ports `6969` and `35903`) and SlimeNRF USB HID v2 and v3 hardware. Desktop and Android USB OTG support `1209:7690`–`7693` and `4E76:D2xx` receivers (including input-only v2 receivers) plus opt-in direct trackers (`1209:7692`). M-series iPadOS via USBDriverKit supports `1209:7690` and `1209:7692`, with physical hardware verified on v2 receivers (see the [iPadOS guide](docs/IPADOS.md)).
- Includes a desktop **USB Serial Console** with ANSI color and in-place refresh that preserves Win32 DTR and RTS line states on non-ESP ports and guards against unintended 1200-baud DFU resets.
- On desktop, provisions Wi-Fi over UTF-8 base64 `SET BWIFI` (preserving spaces, quotes, and non-ASCII credentials). Updates ESP firmware by sending an OTA invitation over UDP `8266` and uploading the `.bin` image over a per-transfer TCP callback from the tracker.
- Detects stationary IMU calibration anomalies, tracks IMU temperature warmup status, plots 5-minute radio RSSI and loss history, and imports SlimeVR v21 and v22 configs without modifying the originals.

<table>
  <tr>
    <td width="340" align="center"><img src="docs/images/hid-receive.png" width="320" alt="Remote receivers Receive view on desktop"><br><br><img src="docs/images/hid-forward.png" width="170" alt="Remote receivers Forward view on Android"></td>
    <td>
      <h3>Remote receivers over QUIC</h3>
      <p>Plug a SlimeNRF USB receiver into another computer or Android phone and relay its packets to your tracking host over LAN or across networks.</p>
      <ul>
        <li>Transfers original HID reports and firmware commands over encrypted, mutually authenticated QUIC with exclusive USB ownership on the relay.</li>
        <li>Pairs through local network discovery or a manual host address with 8-character code verification on both screens, or through a one-time <code>dhid://</code> link.</li>
        <li>Runs as a headless USB relay with <code>dangofbt-server --forward-hid HOST:PORT</code> and maps out-of-order samples without rewinding live poses.</li>
        <li>Reports network loss and radio loss separately on the receiver card, and keeps saved tracker names and assignments when you plug the receiver back into the host directly.</li>
      </ul>
    </td>
  </tr>
</table>

## Compare with SlimeVR

Feature differences below compare DangoFBT against upstream SlimeVR v22 ([details](docs/UPSTREAM_DIFFERENCES.md)).

| Area | DangoFBT | Upstream SlimeVR |
| --- | --- | --- |
| **Architecture and resource use** | The Rust tracker server and Native Shell desktop UI share one process. The optional SteamVR overlay runs in a separate process. See the [Windows resource comparison](#windows-resource-comparison). | The Electron or WebView UI connects to a separate Java 25 server over WebSocket. |
| **Tracking solver and physics** | 61-bone solver with analytical 2-bone IK, anatomical per-axis joint limits, ankle-pivot foot-sole and limb-thickness contact, selectable **Foot output position** (**Ankle center (Recommended)**, **Instep near ankle**, or **Classic forefoot (SlimeVR)**), kneeling-on-bed support, and multi-contact headset-free localizer. | Iterative CCD-IK, deviation-cone limits, floor-level foot bone that outputs the foot tip, and single-bone headset-free localizer. |
| **Continuous calibration** | Enabled by default with no pose recording required. Runs a 50 Hz 6-axis heading estimator with rest lock, lying and seated slow-drift compensation, relative joint-axis learning, and a bypass toggle. | Stay Aligned starts disabled and uses pose-specific calibration recordings (with a default kneeling preset). |
| **Calibration and proportions** | **Guided** (default), **Quick Step**, and **Classic** mounting with offline step-log replay. Unified 4-tab **Body Proportions** workspace with 3-point controller quick leg measure, 40-second local **AutoBone** (**Finish Early** from 16 s once squats, straight-leg forward hip hinges, and neutral return are covered), **Check skeleton in VR** with **Free tape (hold trigger)**, and per-avatar 3D **Game proportions** (with eight shared **Binding point offsets**). | Single displacement walk fit and static pose guides. SlimeVR v22 has no local AutoBone optimizer. |
| **SteamVR, VRChat, and VMC** | Bundled `dangofbt` driver (coexists with `slimevr`), in-process 28-locale bindings, Start and Close with SteamVR, native finger and toe tracking with mixed controller-and-glove skeletal input and independent per-hand standalone virtual hands (Partial with 1 to 2 IMUs per finger, or Full with wrist and all 15 finger segments), 2-IMU and 3-IMU controller fallback, dashboard mirror and in-VR guides, decoupled VRChat OSC avatar info, keep SteamVR tracker output on exit, session handoff, and a 32-model VRM and GLB library. | `slimevr` driver, separate English-only bindings tool, wrist-only virtual hands without mixed controller skeletal injection, coupled OSC switch, and single VRM upload slot. |
| **Hardware and remote receivers** | Desktop and Android USB OTG HID v2 and v3 (`1209:7690`–`7693`, `4E76:D2xx`, opt-in `1209:7692`), plus M-series iPadOS USBDriverKit (`1209:7690`, `1209:7692`, hardware-verified on v2 receivers). QUIC remote USB receivers (desktop and Android app, or headless relay). Desktop-only ANSI color and in-place serial console preserving Win32 DTR and RTS with a 1200-baud DFU guard, base64 `SET BWIFI`, desktop ESP OTA, stationary IMU anomaly detection, and read-only v21 and v22 config import. | Local Wi-Fi UDP, desktop and Android USB HID, ESP and Zephyr serial parsers without ANSI rendering or Win32 DTR and RTS preservation, and quoted `SET WIFI` provisioning. |
| **Recordings and replay** | Offline `.dangofbt_rec` capture and replay with timeline markers, event inspection, same-frame **Game proportions** comparison, redacted clip export, and 125 Hz BVH export. | BVH animation export only. |
| **Desktop app and extensions** | 10 themes, bundled variable CJK UI font, 30 locales with RTL, Home table with sortable, hideable, resizable, and reorderable columns, drag-to-assign body map, **Search settings and pages** (`Mod+K`), signed app updater, Ed25519-signed announcement center, and signed NSH extension plugins. | Home table supports sorting and column visibility but not resizing or reordering. No built-in extension API or signed announcement feed. |

See [differences from SlimeVR](docs/UPSTREAM_DIFFERENCES.md) for every protocol fix and solver change, and the [subsystem reference](docs/COMPLETED_FEATURES.md) for limits and source locations.

### Windows resource comparison

#### DangoFBT desktop, 2026-12-25

The Windows 11 release ZIP (`bae7e510`) ran on a separate Win32 desktop with HID and SteamVR off. Ten simulated trackers each sent motion data over UDP at 100 Hz. Values are medians across five runs. Tracking continued while the window was minimized.

| Window | Private working set (MiB) | CPU (%) | GPU 3D (%) | Dedicated VRAM (MiB) |
| --- | ---: | ---: | ---: | ---: |
| Home (3D preview on) | 57.4 | 0.46 | 0.84 | 49.8 |
| Home (3D preview off) | 53.9 | 0.36 | 0.42 | 39.7 |
| In-app VR | 56.2 | 0.19 | 0.08 | 40.2 |
| Minimized after Home (preview on) | 19.2 | 0.11 | 0.00 | 19.3 |
| Minimized after Home (preview off) | 17.7 | 0.12 | 0.00 | 10.9 |
| Minimized after in-app VR | 15.1 | 0.10 | 0.00 | 22.5 |

See the [Windows performance report](docs/WINDOWS_PERFORMANCE.md) for counter definitions and separate SteamVR measurements.

#### Historical comparison with SlimeVR Server, 2026-12-18

This Windows 11 comparison used **9 physical SlimeNRF trackers** instead of simulated UDP trackers. Each pair shows **DangoFBT / SlimeVR Server** for DangoFBT `0.1.0` (`acbfea4`) and SlimeVR Server `22.0.0-rc.6` (`0f649034`). RAM is the private working set. VRAM is dedicated GPU memory. Both apps continued tracking while minimized.

| Window state | RAM (MiB) | CPU (%) | GPU 3D (%) | VRAM (MiB) |
| --- | ---: | ---: | ---: | ---: |
| **Foreground (3D preview on)** | **51.5** / 569.1 | **0.87** / 1.50 | 2.01 / 0.34 | 71.0 / 60.3 |
| **Foreground (3D preview off)** | **45.0** / 563.6 | **0.66** / 1.05 | 0.32 / 0.32 | **34.1** / 60.4 |
| **Minimized (preview was on)** | **15.7** / 492.1 | **0.14** / 0.94 | 0.00 / 0.00 | **19.6** / 59.5 |
| **Minimized (preview was off)** | **14.4** / 479.7 | **0.19** / 0.48 | 0.00 / 0.00 | **11.1** / 60.4 |

## Connect your trackers

1. For Wi-Fi trackers, connect your computer or mobile device to the same network as the trackers and allow UDP `6969` for tracker data and `35903` for discovery. For SlimeNRF, plug in the USB receiver. Desktop and Android USB OTG support HID v2 and v3 receivers (`1209:7690`–`7693`, `4E76:D2xx`) and opt-in direct trackers (`1209:7692`). M-series iPadOS via USBDriverKit supports `1209:7690` and `1209:7692` (physical hardware is currently verified on v2 receivers; see the [iPadOS guide](docs/IPADOS.md)).
2. Open DangoFBT and assign each tracker to a body part. To reuse an existing SlimeVR configuration, open **Settings → Advanced → Import from SlimeVR**, choose `vrconfig.yml` for v21 (standalone or Steam) or the folder containing `global.json` for v22, and import into a new profile to keep your current settings.
3. Calibrate [tracker mounting](#step-mounting), choose gaming or motion capture, then check your [height and body proportions](#height-and-body-proportions). Confirm that the preview moves on the same side as your body.
4. On Windows or Linux, follow the [SteamVR setup guide](docs/STEAMVR.md) to enable the bundled `dangofbt` driver. Run one tracker driver at a time. Before opening VRChat, verify output settings if you send poses over [VRChat OSC](docs/STEAMVR.md#using-vrchat-osc-with-steamvr). VMC applications use ports `39539` and `39540`.

If DangoFBT reports **Tracker port in use** at startup, close the app using the port and select **Retry**. On desktop, if DangoFBT identifies SlimeVR Server as the owner, you can select **Close SlimeVR Server and retry**. This stops tracking in SlimeVR. Changing firewall rules won’t free the port.

To add trackers or revisit a stage, go to **Settings → Advanced → Setup Wizard** and select **Open**. The wizard checks your connected devices and saved settings before suggesting where to resume. If it restores all your assignments, select **Assign** to review them.

To use a receiver plugged into another computer or Android device, open **Settings → Remote receivers**. Start **Receive** on the tracking host, choose **Forward** on the USB device, and confirm that the codes match on both screens. See [HID forwarding](docs/HID_FORWARDING.md) for pairing links, network setup, and the headless relay.

On desktop, use the built-in **USB Serial Console** to diagnose connection problems or provision Wi-Fi. For ESP firmware updates over Wi-Fi on desktop, select a `.bin` image for your board. DangoFBT sends an OTA invitation over UDP `8266` and uploads the `.bin` image over a per-transfer TCP callback from the tracker, so allow UDP `8266` and the incoming tracker TCP callback in your firewall.

## Step mounting

Tighten the straps, clear space for one step, face forward, and run a full reset. **Guided** is the default for new profiles.

- Stand still with your feet parallel under your hips and your arms at your sides. Look straight ahead. In **Guided** and **Quick Step**, the time to take your step starts when the step prompt appears. If you shift your weight or shuffle in place, wait for the prompt and take a full step.
- When prompted, step forward with your **left** foot, bring your right foot alongside it, and stop. If you led with your right foot, repeat the step before changing any assignments.
- If you look away or tilt your head and the standing prompt returns, face forward and stand still. **Guided** and **Quick Step** discard the interrupted stride. Wait for the next step prompt, then step again without pressing **Retry**.
- For a knee bend, stand upright first, keep your heels down, and move your knees forward over your toes. Stand back up without bringing your knees together or spreading them apart.
- For a heel raise, keep your toes in place. Lift both heels slowly, pause, then lower them together and wait for the next prompt.
- Verify the result by lifting each knee in turn, then raising your toes one foot at a time. If the other leg moves in the preview, check the assignments.

If you lean forward steadily during the knee bend, **Guided** reuses that measurement and skips the separate torso lean. If prompted to repeat an action, move both sides as usual. **Guided** keeps the side it measured successfully and checks the other side again. Trackers without a reliable measurement keep their previous mounting, and you can retry just those trackers.

In the preview, the yellow arrow points out of the tracker face and the cyan arrow points toward its top edge (the USB port on Chrysalis). You can wear a Chrysalis with the port up or down. If you turn a tracker over, repeat the full reset and mounting calibration.

**Tracker details** shows the raw sensor orientation, so a full reset does not turn that model. Use the skeleton preview to verify body mounting after a reset.

**Quick Step** estimates every direction from one stride even when uncertain. **Classic** uses the upstream SlimeVR displacement algorithm. DangoFBT retains the latest eight step logs as `step-*.tsv`. Replay a log with `cargo run -p dangofbt-host --example replay_step -- step-recording.tsv`.

## Height and body proportions

Adjust your real measurements in **Height & legs**. Check standing height first. If your feet slide forward when you bend at the hips with straight legs, lower hip height. If they slide forward only when you squat, raise knee height. Measure arm span last. If your feet stay in place in the preview but the avatar does not match, use [Game offsets](docs/STEAMVR.md#adjust-virtual-tracker-positions) for that avatar.

**Standing height** is the distance from the floor to the top of your head, and **Standing eye height** is the distance to your eyes. Enter either value or measure eye height with a headset and controller. DangoFBT shows an estimate until you enter a height. Editing **Standing height** when eye height is estimated scales your bone lengths proportionally while keeping custom ratios. Saving a manual or VR-measured **Standing eye height** scales the skeleton to match. When both values are stored, editing **Standing height** saves it for reference and you can choose **Scale from standing height** or **Scale from eye height** to rescale. You can also [measure individual segments in VR](docs/STEAMVR.md#check-your-skeleton-in-vr).

For automatic body proportions, start **AutoBone** after checking your height and mounting. Keep both heels flat through the 40-second recording. Stand tall, do two half-squats, keep your legs nearly straight and hinge forward at the hips toward each knee, repeat the half-squats as prompted, and return to your starting stance. **Finish Early** unlocks from 16 seconds once squats, straight-leg forward hip hinges, and neutral return are covered. Review the preview before applying.

## Motion recordings

Open **Recordings** in the sidebar or under **More**, then select **Start recording**. Recording continues if you leave the page. Use **Stop and save** in the top bar when done. Open a `.dangofbt_rec` file to replay it offline, use event markers and **Inspect** to locate a movement, and use **Clip → Save clip as…** to share only that segment.

Pause on a movement and choose **General proportions** or a saved avatar under **Game proportions**. The pink skeleton shows how those proportions fit the recorded pose, and the solid points include the current wearer's binding offsets. Compare two choices on the same frame, or select **Original** to view the physical pose alone. Replay previews do not change your live tracking settings.

Recordings and clips omit personal names, local paths, and avatar IDs, but movement and body measurements can still identify someone. Get permission before sharing.

### BVH export and VMC streaming

For animation software, open **Settings → Mocap and VMC** and choose **Record BVH**. Set a default directory or choose a file each time. You can stop the recording here, on the Home sidebar, or in VR mode. Changing the directory affects the next recording.

Enable **Mocap mode** to estimate movement when no head position is available. Measured head positions take priority. BVH and VMC work independently with either source. For seated streaming, leave hip anchoring on. Turn it off to send movement to VMC. This setting does not affect the BVH file.

## Linux Flatpak

Install the GNOME 51 runtime, then run these commands from the directory containing the bundle:

```sh
flatpak install --user ./DangoFBT.flatpak
flatpak run dev.dangovr.DangoFBT
```

Settings live in `~/.var/app/dev.dangovr.DangoFBT/config/dangofbt`. USB devices require [udev rules](packaging/linux/99-dangofbt.rules) on the host outside the sandbox. Launch SteamVR once before starting DangoFBT so the app can register its driver for [native and Flatpak Steam](docs/STEAMVR.md#flatpak-on-linux). Select **Settings → Add-on Maintenance → Unregister** to stop automatic registration.

## Build from source

Install Git, Python 3, a C/C++ toolchain, [rustup](https://rustup.rs/), and the prebuilt [NSH v0.12.0 CLI](https://github.com/longbridge/nsh/releases/tag/v0.12.0). Rustup selects [the pinned Rust toolchain](rust-toolchain.toml). We recommend installing [huacnlee/cargo](https://github.com/huacnlee/cargo) as a drop-in Cargo replacement (also used by CI) so the root workspace, `ext/*` modules, `tools/dangofbt-release`, and git worktrees share one `~/.cargo/targets/shared-deps/` build cache with automatic disk management; stock rustup Cargo also works. On macOS, keep `~/.cargo/bin` ahead of Homebrew on `PATH` so Homebrew's `rust` formula does not shadow rustup. On Linux, install the development packages for GTK 4.14 or later, WebKitGTK 6.0, and libudev. On Windows, use the MSVC toolchain.

Run from the repository root:

```sh
nsh run .
```

On Linux and macOS, `scripts/verify.sh --nsh` checks Rust, translations, and the interface, then runs tests with an isolated configuration.

| Package | Command and prerequisites |
| --- | --- |
| Linux archive | `scripts/package.sh --target linux` with `woff2_decompress` for headset fonts |
| Linux Flatpak | `scripts/package.sh --target linux --format flatpak` with `woff2_decompress`, Flatpak, and `org.gnome.Platform//51` |
| macOS app | `scripts/package.sh --target macos` with Xcode command line tools (default signature is ad hoc) |
| iPadOS development build | `scripts/package-ipados.sh simulator` on Apple silicon. For a physical M-series iPad, follow the [USB driver and signing guide](docs/IPADOS.md). |
| Windows ZIP and installer | `.\scripts\package-windows.ps1` in PowerShell with the Windows SDK (add Inno Setup 6 for the installer). Keep `DangoFBT.exe` and `dangofbt_native.dll` together when extracting the ZIP. |
| Android APK | `.\scripts\package-android.ps1` in PowerShell with a JDK, Android SDK 37, NDK, and LLVM (`ANDROID_HOME` and `ANDROID_NDK_HOME` set). Install ABI targets with `rustup target add aarch64-linux-android x86_64-linux-android`. |

For Windows builds from WSL, set `DANGOFBT_WIN_MIRROR` to the absolute WSL path of a dedicated, initially empty directory on a Windows drive, then run `scripts/sync-and-verify-win.sh`. Pass `--sync-only` to skip checks and packaging.

## Headless server

```sh
cargo run -p dangofbt-host --bin dangofbt-server
```

Add `--features hid,serial` before `--bin` for USB HID and serial devices. Pass server options after `--`, such as `-- --udp-port 6969 --ws-port 21115`. Pass `--no-ipc` to disable local sockets or `--no-compat` to disable the SlimeVR compatibility endpoints.

The packaged server includes the [headless USB relay](docs/HID_FORWARDING.md#headless-relay). For a source build, enable `--features hid,transport-hid-forward` and pass `-- --forward-hid HOST:PORT`.

| Transport | DangoFBT | SlimeVR compatibility | Disable compatibility |
| --- | --- | --- | --- |
| Local IPC | `DangoFBTRpc` | `SlimeVRRpc` | `DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT=1` |
| SolarXR WebSocket | `21115` | `21110` | `DANGOFBT_DISABLE_SLIMEVR_WS_COMPAT=1` |

## Firmware compatibility

DangoFBT is tested primarily against the [SlimeVR-Tracker-nRF](https://github.com/jitingcn/SlimeVR-Tracker-nRF) tracker firmware and [SlimeVR-Tracker-nRF-Receiver](https://github.com/jitingcn/SlimeVR-Tracker-nRF-Receiver) receiver firmware.

Current versions of upstream SlimeVR ESP and nRF firmware are supported on a best-effort basis, with no guarantee that compatibility will remain unchanged in future releases.

## AI disclaimer

This project is heavily AI-assisted. We review and audit the generated code as much as we can, but given how much code AI tools can produce, we cannot verify every line by hand. Behavior is validated through automated unit and integration tests, offline motion and calibration replays, real hardware testing, and community test cases. If AI-assisted code is a problem for you, you should not use DangoFBT. If you are an AI agent or contributing with one, start with [AGENTS.md](AGENTS.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

## Developer references

| Guide | Contents |
| --- | --- |
| [Contributing guide](CONTRIBUTING.md) ([简体中文](CONTRIBUTING.zh.md)) | AI-assisted contributions, performance and resource limits, local checks, and pull request rules |
| [Code of conduct](CODE_OF_CONDUCT.md) | Community standards for issues, pull requests, and reviews |
| [Changelog](CHANGELOG.md) ([简体中文](CHANGELOG.zh.md)) | Release history and calendar versioning rules |
| [Development guide](AGENTS.md) | Workspace conventions, protocol compatibility constraints, and verification commands |
| [Feature index](docs/COMPLETED_FEATURES.md) | Subsystem capabilities, operating limits, and source locations |
| [Architecture](docs/ARCHITECTURE.md) | Clocks, 61-bone solver, rendering, and persistence (copies existing `slimevr-rust` profiles into `dangofbt` on first launch without changing originals) |
| [Windows resource use](docs/WINDOWS_PERFORMANCE.md) | Foreground and minimized RAM, CPU, GPU, and VRAM comparisons against SlimeVR Server |
| [SolarXR RPC and data feeds](docs/SOLARXR_RPC.md) | Framing, client requests, and driver capability negotiation |
| [SteamVR integration](docs/STEAMVR.md) | Bundled driver, controller shortcuts, dashboard mirror, VR skeleton check, and VRChat OSC |
| [Joint constraints](docs/JOINT_CONSTRAINTS.md) and [differences from SlimeVR](docs/UPSTREAM_DIFFERENCES.md) | Solver behavior, continuous calibration, protocol fixes, and compatibility choices |
| [Remote receivers](docs/HID_FORWARDING.md) | QUIC pairing, trust model, network diagnostics, and headless USB relay |
| [iPadOS guide](docs/IPADOS.md) | Simulator smoke tests, USBDriverKit matching, and device signing |
| [Plugin guide](docs/PLUGINS.md) | Signed NSH extension architecture, Host API 1.1 contract, and starter template |
| [Release runbook](docs/RELEASE_RUNBOOK.md) | Ed25519 manifest keys, split-trust GitHub Actions signing, and channel promotion |
| [Interface design](DESIGN.md) | Layouts, themes, typography, and motion rules |

## Project disclaimer

DangoFBT is a third-party version of [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server), rewritten, modified and released under a different name. It is not affiliated with, endorsed by, or supported by SlimeVR. SlimeVR is not responsible for issues with this version. Please [report them to DangoFBT](https://github.com/DangoVR/DangoFBT/issues). All names and trademarks belong to their respective owners.

DangoFBT 是基于 SlimeVR Server 重写、修改并更名的第三方版本。本项目与 SlimeVR 无隶属关系，也未获得其认可或支持。SlimeVR 不对本版本出现的问题负责。如遇问题，请向[本项目](https://github.com/DangoVR/DangoFBT/issues)反馈。相关名称和商标归各自所有者所有。

## License

DangoFBT is available under the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your choice. Portions from SlimeVR Server are copyright © 2020 Eiren Rain and SlimeVR Contributors. See [asset credits](assets/CREDITS.md) for artwork, models, fonts, translations, and the OpenVR SDK.
