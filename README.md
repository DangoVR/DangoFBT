# DangoFBT

English | [简体中文](README.zh.md)

DangoFBT turns motion from wearable trackers into a full-body pose for SteamVR, VRChat and motion capture. It runs on Windows, Linux, macOS and Android. The tracking server and interface run in one process. You can also run the server without a display.

[DangoVR](https://dangovr.dev) develops DangoFBT in Rust and [Native Shell](https://github.com/longbridge/nsh). It works with SlimeVR protocols, trackers and configuration files.

## Why DangoFBT

Full-body tracking software stays running alongside SteamVR, games, overlays and streaming tools, where extra runtimes and background UI work compete directly for RAM, VRAM and CPU headroom. DangoFBT addresses this by rewriting the tracking stack and interface as one native application while keeping compatibility with SlimeVR trackers, protocols and configs:

- **No extra runtimes (Rust + NSH):** The tracking engine, device I/O, localization and 3D renderer compile to native Rust, paired with [Native Shell](https://github.com/longbridge/nsh) native platform views (Win32/Direct2D on Windows, GTK 4 on Linux, AppKit on macOS and native Android views) inside a single process. There is no Java/JVM runtime, no Electron/Chromium browser process tree and no WebView-based UI layer — avoiding JVM GC overhead, multi-process duplication and internal WebSocket/FlatBuffers hops between UI and server. If you do not need a GUI at all, `dangofbt-server` runs standalone without NSH, QuickJS or `wgpu`.
- **Lower memory, VRAM and CPU footprint:** The 500 Hz 61-bone solver runs zero-allocation passes into a preallocated three-slot Rust `PosePool` that the native 3D viewport reads directly; bone poses and 250 Hz raw IMU streams never cross QuickJS. On Windows desktop, 3D previews draw onto the window's existing D3D11 device instead of creating a second GPU context, the paired `DangoFBT.exe` + `dangofbt_native.dll` layout keeps unused code demand-paged, the desktop app and SteamVR overlay share one Noto Sans SC UI font file, and the 30 embedded Fluent locales decompress and parse lazily on first use.
- **Foreground vs. background resource behavior:** VR users typically keep tracking software minimized to the system tray during play. DangoFBT scales down UI and GPU work automatically when hidden or idle while keeping tracking at full rate:

| State | Tracking solver | 3D preview & GPU | UI & telemetry | Optional features |
| --- | --- | --- | --- | --- |
| **Foreground (active tracking)** | 500 Hz zero-allocation 61-bone solver + 50 Hz continuous calibration | Demand-driven redraws (up to 40 Hz pose staging); Windows reuses the window's D3D11 device | Subscriber-relative overview deltas (10 Hz default) and native-decimated IMU charts | Active VR outputs (SteamVR, OSC, VMC); SteamVR overlay runs on demand |
| **Hidden / minimized to tray (active tracking)** | Full 500 Hz tracking continues for SteamVR, OSC, VMC and SolarXR | 3D previews unmount and release preview render state; no background viewport ticks | Overview bridge checks drop to 1 Hz; inactive log views suspend polling and release JS log mirrors | Only enabled outputs stay active; hiding the SteamVR panel releases its render resources |
| **Idle (no active bone inputs)** | Solver drops from 500 Hz to 10 Hz (`100 ms` grid) | Paused/idle views stop sampling; Windows SteamVR `GpuView` retires idle GPU devices after 30 s | Unchanged snapshots emit no delta to TSX | Disabled features (such as Discord RPC and BVH recording) hold zero threads, pipes or frame buffers |

- **Ecosystem compatibility with practical tracking upgrades:** Works with existing SlimeVR Wi-Fi and SlimeNRF HID (`v2`/`v3`) trackers, imports SlimeVR v21 (`vrconfig.yml`) and v22 (`global.json`) profiles read-only, exposes both DangoFBT and SlimeVR-compatible IPC/WebSocket endpoints, and adds Guided and Quick Step mounting, anatomical joint constraints, analytical two-bone limb IK, local AutoBone, in-headset SteamVR dashboard/guidance, Start/Close with SteamVR lifecycle options and offline `.dangofbt_rec` recording and replay.

## AI Disclaimer

This project is heavily AI-assisted. We review and audit the generated code as much as we can, but given how much code AI tools can produce, we cannot verify every line by hand. Behavior is validated through automated unit and integration tests, offline motion and calibration replays, real hardware testing and community test cases. If AI-assisted code is a problem for you, you should not use DangoFBT. If you are an AI agent or contributing with one, start with [AGENTS.md](AGENTS.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

## Firmware compatibility

DangoFBT is primarily tested with and targets the [SlimeVR-Tracker-nRF](https://github.com/jitingcn/SlimeVR-Tracker-nRF) tracker firmware and [SlimeVR-Tracker-nRF-Receiver](https://github.com/jitingcn/SlimeVR-Tracker-nRF-Receiver) receiver firmware.

Current versions of upstream SlimeVR ESP and nRF firmware are supported on a best-effort basis, with no guarantee that compatibility will remain unchanged in future releases.

## Connect your trackers

1. For Wi-Fi trackers, connect your computer or phone to the same network as the trackers. Allow UDP 6969 for tracker data and 35903 for discovery. For SlimeNRF, plug in the USB receiver. DangoFBT supports HID v2 and v3 (`1209:7690` and `1209:7692`).
2. Open DangoFBT and follow setup to assign each tracker to a body part. If you already have a SlimeVR configuration, open **Settings → Advanced → Import from SlimeVR**. Choose `vrconfig.yml` for v21 (standalone or Steam) or the folder containing `global.json` for v22. Import into a new profile to keep your current settings.
3. Check your height, calibrate [tracker mounting](#step-mounting) and adjust your body proportions. The preview should move on the same side as your body.
4. On Windows or Linux, follow the [SteamVR setup guide](docs/STEAMVR.md) to enable the bundled `dangofbt` driver. Use only one tracker driver at a time. To send tracker poses over [VRChat OSC](docs/STEAMVR.md#using-vrchat-osc-with-steamvr), check the output settings before opening VRChat. VMC applications can use ports 39539 and 39540.

The serial console can help diagnose connection problems. For ESP firmware updates over Wi-Fi, select a `.bin` image for your board and allow UDP 8266.

## Step mounting

Tighten the straps, clear enough room for a step and do a full reset facing forward. **Guided** is the default for new profiles.

- Stand still with your feet parallel under your hips and your arms at your sides. Look straight ahead.
- When prompted, step forward with your **left** foot, bring your right foot alongside it and stop. If you led with your right foot, repeat the step before changing any assignments.
- Follow any prompts for additional movements. For a knee bend, keep both heels down and move your knees forward over your toes.
- Lift each knee in turn, then raise your toes one foot at a time. If the other leg moves in the preview, check the assignments. You can repeat a measurement for just the affected trackers.

**Quick Step** estimates every direction from one stride, even when the estimate is uncertain. **Classic** uses the upstream SlimeVR displacement algorithm. For troubleshooting, the latest eight step logs are retained as `step-*.tsv`. Replay a log with `cargo run -p dangofbt-host --example replay_step -- step-recording.tsv`.

For automatic body proportions, start **AutoBone** after checking your height and mounting. Keep both feet flat through the 40-second recording. Stand tall, squat gently, reach toward each knee in turn, squat again and return to your starting stance. Review the measurements before applying them.

## Motion recordings

Open **Recordings** in the sidebar or under **More**, then choose **Start recording**. You can leave the page and use **Stop and save** in the top bar. Open a `.dangofbt_rec` file to replay it offline. Use markers and **Inspect** to locate a movement, then **Clip → Save clip as…** to share just that segment.

Recordings omit personal names and local paths, but movement and body measurements can still identify someone. Get permission before sharing. For animation software, use BVH export instead.

## Linux Flatpak

With the GNOME 51 runtime installed, run these commands from the directory containing the bundle:

```sh
flatpak install --user ./DangoFBT.flatpak
flatpak run dev.dangovr.DangoFBT
```

Settings live in `~/.var/app/dev.dangovr.DangoFBT/config/dangofbt`. USB devices need [udev permissions](packaging/linux/99-dangofbt.rules) on the host, outside the sandbox. Run SteamVR once before launching DangoFBT. The app registers its driver for [native and Flatpak Steam](docs/STEAMVR.md#flatpak-on-linux). **Settings → Maintenance → Unregister** stops automatic registration.

## Build from source

Install Git, Python 3, a C/C++ toolchain, [rustup](https://rustup.rs/) and the prebuilt [NSH v0.10.0 CLI](https://github.com/longbridge/nsh/releases/tag/v0.10.0). Rustup uses [the pinned Rust toolchain](rust-toolchain.toml). On Linux, install the development packages for GTK 4.14 or later, WebKitGTK 6.0 and libudev. On Windows, use the MSVC toolchain.

Run from the repository root:

```sh
python3 scripts/prepare-nsh-reactivity.py
nsh run .
```

On Linux and macOS, `scripts/verify.sh --nsh` checks Rust, translations and the interface, then runs tests with an isolated app configuration.

| Package | Command and prerequisites |
| --- | --- |
| Linux archive | `scripts/package.sh --target linux` with `woff2_decompress` for the headset fonts |
| Linux Flatpak | `scripts/package.sh --target linux --format flatpak` with Flatpak and `org.gnome.Platform//51` |
| macOS app | `scripts/package.sh --target macos` with Xcode command line tools. The default signature is ad hoc. |
| Windows ZIP and installer | Run `.\scripts\package-windows.ps1` in PowerShell with the Windows SDK installed. Install Inno Setup 6 to build the installer. Keep `DangoFBT.exe` and `dangofbt_native.dll` together when extracting the ZIP. |
| Android APK | Run `.\scripts\package-android.ps1` in PowerShell with a JDK, Android SDK 37, NDK and LLVM. Set `ANDROID_HOME` and `ANDROID_NDK_HOME`. Install the Rust targets for your ABIs with `rustup target add aarch64-linux-android x86_64-linux-android`. |

For Windows builds from WSL, set `DANGOFBT_WIN_MIRROR` to the absolute WSL path of a dedicated, initially empty directory on a Windows drive. `scripts/sync-and-verify-win.sh` synchronizes the sources, runs Windows checks and builds the package. Use `--sync-only` to skip checks and packaging.

## Headless server

```sh
cargo run -p dangofbt-host --bin dangofbt-server
```

For USB HID and serial devices, add `--features hid,serial` before `--bin`. Pass server options after `--`, for example `-- --udp-port 6969 --ws-port 21115`. Use `--no-ipc` to disable local sockets or `--no-compat` to disable the additional SlimeVR endpoints.

| Transport | DangoFBT | SlimeVR compatibility | Disable compatibility |
| --- | --- | --- | --- |
| Local IPC | `DangoFBTRpc` | `SlimeVRRpc` | `DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT=1` |
| SolarXR WebSocket | `21115` | `21110` | `DANGOFBT_DISABLE_SLIMEVR_WS_COMPAT=1` |

## Developer references

- [Contributing guide](CONTRIBUTING.md) ([简体中文](CONTRIBUTING.zh.md)): AI-assisted contributions, performance and resource guidelines, local testing commands and pull request expectations.
- [Code of conduct](CODE_OF_CONDUCT.md): community standards for issues, pull requests and reviews.
- [Changelog](CHANGELOG.md) ([简体中文](CHANGELOG.zh.md)): release history and calendar versioning rules.
- [Feature index](docs/COMPLETED_FEATURES.md): what each subsystem supports, platform limits and where to find the implementation.
- [Development guide](AGENTS.md): workspace conventions, compatibility requirements and verification commands.
- [Architecture](docs/ARCHITECTURE.md): tracking clocks, the 500 Hz solver, the 61-bone skeleton and persistence. On first launch, existing `slimevr-rust` profiles are copied into `dangofbt` without changing the originals.
- [SolarXR RPC and data feeds](docs/SOLARXR_RPC.md): framing, client requests and driver negotiation.
- [Joint constraints](docs/JOINT_CONSTRAINTS.md) and [differences from SlimeVR](docs/UPSTREAM_DIFFERENCES.md): tracking behavior, continuous calibration and compatibility choices.
- [Interface design](DESIGN.md): layouts, themes and motion.

## Project disclaimer

DangoFBT is a third-party version of [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server), rewritten, modified and released under a different name. It is not affiliated with, endorsed by, or supported by SlimeVR. SlimeVR is not responsible for issues with this version. Please [report them to DangoFBT](https://github.com/DangoVR/DangoFBT/issues). All names and trademarks belong to their respective owners.

DangoFBT 是基于 SlimeVR Server 重写、修改并更名的第三方版本。本项目与 SlimeVR 无隶属关系，也未获得其认可或支持。SlimeVR 不对本版本出现的问题负责。如遇问题，请向[本项目](https://github.com/DangoVR/DangoFBT/issues)反馈。相关名称和商标归各自所有者所有。

## License

DangoFBT is available under the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your choice. Portions from SlimeVR Server are copyright © 2020 Eiren Rain and SlimeVR Contributors. See [asset credits](assets/CREDITS.md) for artwork, models, fonts, translations and the OpenVR SDK.
