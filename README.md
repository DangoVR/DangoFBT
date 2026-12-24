# DangoFBT

English | [简体中文](README.zh.md)

DangoFBT turns motion from wearable trackers into a full-body pose for SteamVR, VRChat and motion capture. It runs on Windows, Linux, macOS and Android. The tracking server and interface run in one process. You can also run the server without a display.

[DangoVR](https://dangovr.dev) develops DangoFBT in Rust and [Native Shell](https://github.com/longbridge/nsh). It works with SlimeVR protocols, trackers and configuration files.

## Why DangoFBT

DangoFBT rewrites the tracking server and interface as a single native Rust application using [Native Shell](https://github.com/longbridge/nsh), with no Java, Electron or WebView runtime running alongside your games.

- **Single native app:** Server and UI run in one process — no bundled JVM or browser engine, plus an optional headless `dangofbt-server` binary.
- **500 Hz tracking, minimal background load:** Minimizing the window shuts down 3D preview rendering while keeping full-speed tracking for SteamVR, VRChat OSC and VMC.
- **Drop-in ecosystem support:** Works with SlimeVR trackers and protocols, imports v21/v22 SlimeVR configs, and adds Guided and Quick Step mounting, local AutoBone, in-headset SteamVR calibration and offline motion recordings.
- **Faster turnaround from idea to release:** Bug reports and practical ideas ship quickly, and DangoFBT already fixes and completes multiple open upstream issues (see [differences from SlimeVR](docs/UPSTREAM_DIFFERENCES.md)).

### Windows memory and resource comparison

Measured on Windows 11 with **9 physical SlimeNRF trackers online** (DangoFBT vs. SlimeVR Server 22.0.0-rc.6, private resident memory; full workloads, GPU/VRAM details and test conditions in [docs/WINDOWS_PERFORMANCE.md](docs/WINDOWS_PERFORMANCE.md)):

| Window state | DangoFBT | SlimeVR Server |
| --- | ---: | ---: |
| **Foreground (3D preview on)** | **51.5 MiB** RAM · 0.87% CPU | 569.1 MiB RAM · 1.50% CPU |
| **Foreground (3D preview off)** | **45.0 MiB** RAM · 0.66% CPU | 563.6 MiB RAM · 1.05% CPU |
| **Minimized (tracking active)** | **15.7 MiB** RAM · 0.14% CPU · 19.6 MiB VRAM | 492.1 MiB RAM · 0.94% CPU · 59.5 MiB VRAM |
| **Minimized (3D preview off)** | **14.4 MiB** RAM · 0.19% CPU · 11.1 MiB VRAM | 479.7 MiB RAM · 0.48% CPU · 60.4 MiB VRAM |

In a separate foreground test under continuous 100 Hz motion (10 simulated trackers, HID disabled; [details](docs/WINDOWS_PERFORMANCE.md#foreground-rendering-with-ten-simulated-trackers)), DangoFBT uses **51.0 MiB** RAM, **1.12%** CPU, **1.40%** GPU and **45.9 MiB** VRAM with the 3D preview on (**46.7 MiB** RAM, **1.05%** CPU, **0.80%** GPU and **37.3 MiB** VRAM with the preview off).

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

To use a receiver plugged into another computer or Android device, open **Settings → Trackers → Remote HID receivers**. Start **Receive** on the tracking host, then choose **Forward** on the USB device and compare the codes on both screens. See [HID forwarding](docs/HID_FORWARDING.md) for pairing links, network setup and the headless relay.

The serial console can help diagnose connection problems. For ESP firmware updates over Wi-Fi, select a `.bin` image for your board and allow UDP 8266.

## Step mounting

Tighten the straps, clear enough room for a step and do a full reset facing forward. **Guided** is the default for new profiles.

- Stand still with your feet parallel under your hips and your arms at your sides. Look straight ahead.
- When prompted, step forward with your **left** foot, bring your right foot alongside it and stop. If you led with your right foot, repeat the step before changing any assignments.
- For a knee bend, keep your heels down and move your knees forward over your toes. Stand up again without bringing your knees together or spreading them apart.
- For a heel raise, keep your toes in place. Lift both heels slowly, pause, then lower them together. Stand still and wait for the next prompt.
- Check the result by lifting each knee in turn, then raising your toes one foot at a time. If the other leg moves in the preview, check the assignments.

If you lean forward steadily during the knee bend, Guided can use that measurement and skip the separate torso lean. If you lose your balance, stand still and repeat the movement only if prompted. Trackers without a reliable measurement keep their previous mounting. You can retry just those trackers.

The yellow arrow points out of the tracker face. The cyan arrow points toward its top edge (the USB port on Chrysalis). You can wear a Chrysalis with the port up or down. If you turn a tracker over, repeat the full reset and mounting calibration.

Tracker Details shows the raw sensor orientation, so a full reset won’t turn the model. Use the skeleton preview to check how the tracker sits on your body. This view follows the reset.

**Quick Step** estimates every direction from one stride, even when the estimate is uncertain. **Classic** uses the upstream SlimeVR displacement algorithm. For troubleshooting, the latest eight step logs are retained as `step-*.tsv`. Replay a log with `cargo run -p dangofbt-host --example replay_step -- step-recording.tsv`.

**Standing height** is the distance from the floor to the top of your head. **Standing eye height** is the distance to your eyes. You can enter either value or measure eye height with a headset and controller. DangoFBT shows an estimate when you haven’t entered your height. Saving either measurement keeps your current bone lengths. To replace them, choose which height to scale from and confirm. You can also [measure individual segments in VR](docs/STEAMVR.md#check-your-skeleton-in-vr).

For automatic body proportions, start **AutoBone** after checking your height and mounting. Keep both feet flat through the 40-second recording. Stand tall, squat gently, reach toward each knee in turn, squat again and return to your starting stance. Review the measurements before applying them.

## Motion recordings

Open **Recordings** in the sidebar or under **More**, then choose **Start recording**. You can leave the page and use **Stop and save** in the top bar. Open a `.dangofbt_rec` file to replay it offline. Use markers and **Inspect** to locate a movement, then **Clip → Save clip as…** to share just that segment.

Pause on a movement and choose **General proportions** or a saved avatar under **Game proportions**. The pink skeleton shows how those proportions fit the recorded pose. The solid points include the current wearer’s binding offsets. Compare two choices at the same frame, or select **Original** to see the physical pose alone. These previews do not change your live tracking settings.

Recordings and clips omit personal names, local paths and avatar IDs, but movement and body measurements can still identify someone. Get permission before sharing. For animation software, use BVH export instead.

## Linux Flatpak

With the GNOME 51 runtime installed, run these commands from the directory containing the bundle:

```sh
flatpak install --user ./DangoFBT.flatpak
flatpak run dev.dangovr.DangoFBT
```

Settings live in `~/.var/app/dev.dangovr.DangoFBT/config/dangofbt`. USB devices need [udev permissions](packaging/linux/99-dangofbt.rules) on the host, outside the sandbox. Run SteamVR once before launching DangoFBT. The app registers its driver for [native and Flatpak Steam](docs/STEAMVR.md#flatpak-on-linux). **Settings → Maintenance → Unregister** stops automatic registration.

## Build from source

Install Git, Python 3, a C/C++ toolchain, [rustup](https://rustup.rs/) and the prebuilt [NSH v0.11.0 CLI](https://github.com/longbridge/nsh/releases/tag/v0.11.0). Rustup uses [the pinned Rust toolchain](rust-toolchain.toml); on macOS, keep `~/.cargo/bin` ahead of Homebrew on `PATH` so Homebrew's `rust` formula does not shadow it. On Linux, install the development packages for GTK 4.14 or later, WebKitGTK 6.0 and libudev. On Windows, use the MSVC toolchain.

Run from the repository root:

```sh
nsh run .
```

On Linux and macOS, `scripts/verify.sh --nsh` checks Rust, translations and the interface, then runs tests with an isolated app configuration.

| Package | Command and prerequisites |
| --- | --- |
| Linux archive | `scripts/package.sh --target linux` with `woff2_decompress` for the headset fonts |
| Linux Flatpak | `scripts/package.sh --target linux --format flatpak` with Flatpak and `org.gnome.Platform//51` |
| macOS app | `scripts/package.sh --target macos` with Xcode command line tools. The default signature is ad hoc. |
| iPadOS development build | Run `scripts/package-ipados.sh simulator` on Apple silicon. For a physical M-series iPad, follow the [USB driver and signing guide](docs/IPADOS.md). |
| Windows ZIP and installer | Run `.\scripts\package-windows.ps1` in PowerShell with the Windows SDK installed. Install Inno Setup 6 to build the installer. Keep `DangoFBT.exe` and `dangofbt_native.dll` together when extracting the ZIP. |
| Android APK | Run `.\scripts\package-android.ps1` in PowerShell with a JDK, Android SDK 37, NDK and LLVM. Set `ANDROID_HOME` and `ANDROID_NDK_HOME`. Install the Rust targets for your ABIs with `rustup target add aarch64-linux-android x86_64-linux-android`. |

For Windows builds from WSL, set `DANGOFBT_WIN_MIRROR` to the absolute WSL path of a dedicated, initially empty directory on a Windows drive. `scripts/sync-and-verify-win.sh` synchronizes the sources, runs Windows checks and builds the package. Use `--sync-only` to skip checks and packaging.

## Headless server

```sh
cargo run -p dangofbt-host --bin dangofbt-server
```

For USB HID and serial devices, add `--features hid,serial` before `--bin`. Pass server options after `--`, for example `-- --udp-port 6969 --ws-port 21115`. Use `--no-ipc` to disable local sockets or `--no-compat` to disable the additional SlimeVR endpoints.

The packaged server includes the [headless USB relay](docs/HID_FORWARDING.md#headless-relay). For a source build use `--features hid,transport-hid-forward` and pass `--forward-hid HOST:PORT` after `--`.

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
- [Windows resource use](docs/WINDOWS_PERFORMANCE.md): foreground and minimized memory, CPU, GPU and VRAM comparisons against SlimeVR Server.
- [SolarXR RPC and data feeds](docs/SOLARXR_RPC.md): framing, client requests and driver negotiation.
- [Joint constraints](docs/JOINT_CONSTRAINTS.md) and [differences from SlimeVR](docs/UPSTREAM_DIFFERENCES.md): tracking behavior, continuous calibration and compatibility choices.
- [Interface design](DESIGN.md): layouts, themes and motion.

## Project disclaimer

DangoFBT is a third-party version of [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server), rewritten, modified and released under a different name. It is not affiliated with, endorsed by, or supported by SlimeVR. SlimeVR is not responsible for issues with this version. Please [report them to DangoFBT](https://github.com/DangoVR/DangoFBT/issues). All names and trademarks belong to their respective owners.

DangoFBT 是基于 SlimeVR Server 重写、修改并更名的第三方版本。本项目与 SlimeVR 无隶属关系，也未获得其认可或支持。SlimeVR 不对本版本出现的问题负责。如遇问题，请向[本项目](https://github.com/DangoVR/DangoFBT/issues)反馈。相关名称和商标归各自所有者所有。

## License

DangoFBT is available under the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your choice. Portions from SlimeVR Server are copyright © 2020 Eiren Rain and SlimeVR Contributors. See [asset credits](assets/CREDITS.md) for artwork, models, fonts, translations and the OpenVR SDK.
