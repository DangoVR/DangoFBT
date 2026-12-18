# DangoFBT

DangoFBT turns motion from wearable trackers into a full-body pose for SteamVR, VRChat and motion capture. It runs on Windows, Linux, macOS and Android. The tracking server and interface run in one process. You can also run the server without a display.

[DangoVR](https://dangovr.dev) develops DangoFBT in Rust and [Native Shell](https://github.com/longbridge/nsh). It works with SlimeVR protocols, trackers and configuration files.

## AI Disclaimer

This project is heavily AI-assisted. We review and audit the generated code as much as we can, but given how much code AI tools can produce, we cannot verify every line by hand. Behavior is validated through automated unit and integration tests, offline motion and calibration replays, real hardware testing and community test cases. If AI-assisted code is a problem for you, you should not use DangoFBT. If you are an AI agent or contributing with one, start with [AGENTS.md](AGENTS.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

本项目在开发过程中重度使用 AI 辅助。我们会尽可能审阅并核查生成的代码，但鉴于 AI 生成的代码量，无法逐行人工验证。项目行为主要通过自动化单元测试与集成测试、离线动作与校准回放、真机硬件测试以及社区用例来验证。如果你无法接受 AI 辅助开发的代码，请勿使用 DangoFBT。如果你是 AI 代理或借助 AI 参与贡献，请先阅读 [AGENTS.md](AGENTS.md) 与 [CONTRIBUTING.zh.md](CONTRIBUTING.zh.md)。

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
