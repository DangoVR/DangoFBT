# DangoFBT

[English](README.md) | 简体中文

DangoFBT 将穿戴式追踪器的运动数据解算为全身姿态，输出给 SteamVR、VRChat 及动作捕捉软件。它支持 Windows、Linux、macOS 和 Android，追踪服务端与图形界面运行在同一进程内，也可以作为无界面服务端独立运行。

[DangoVR](https://dangovr.dev) 使用 Rust 与 [Native Shell](https://github.com/longbridge/nsh) 开发 DangoFBT，并兼容 SlimeVR 的协议、追踪器与配置文件。

## 为什么选择 DangoFBT

DangoFBT 使用 Rust 与 [Native Shell](https://github.com/longbridge/nsh) 将追踪服务端与界面重写为单个原生应用，无需随游戏一起运行 Java、Electron 或 WebView。

- **单进程原生运行**：服务端与界面合一，不依赖 Java 虚拟机或浏览器内核；也提供无界面的 `dangofbt-server`。
- **500 Hz 追踪，后台接近零开销**：最小化窗口后自动停止 3D 预览渲染，同时继续为 SteamVR、VRChat OSC 和 VMC 满速输出姿态。
- **开箱兼容并补强体验**：兼容 SlimeVR 追踪器与协议，支持导入 v21/v22 配置，并内置引导式/快速跨步校准、本地 AutoBone、SteamVR 头显内引导及离线动作录制回放。
- **问题与想法落地更快**：从反馈问题、提出想法到实际交付的节奏更快，并已修复、处理和完善了上游多个未解决的问题，详见[与 SlimeVR 的差异](docs/UPSTREAM_DIFFERENCES.md)。

### Windows 内存与资源占用对比

基于 Windows 11、**9 个实体 SlimeNRF 追踪器在线**实测（DangoFBT 对比 SlimeVR Server 22.0.0-rc.6，内存为私有常驻内存；完整三组负载、GPU/显存详情与测试条件见 [docs/WINDOWS_PERFORMANCE.md](docs/WINDOWS_PERFORMANCE.md)）：

| 窗口状态 | DangoFBT | SlimeVR Server |
| --- | ---: | ---: |
| **前台（开启 3D 预览）** | **51.5 MiB** 内存 · 0.87% CPU | 569.1 MiB 内存 · 1.50% CPU |
| **前台（关闭 3D 预览）** | **45.0 MiB** 内存 · 0.66% CPU | 563.6 MiB 内存 · 1.05% CPU |
| **最小化（持续追踪）** | **15.7 MiB** 内存 · 0.14% CPU · 19.6 MiB 显存 | 492.1 MiB 内存 · 0.94% CPU · 59.5 MiB 显存 |
| **最小化（关闭 3D 预览）** | **14.4 MiB** 内存 · 0.19% CPU · 11.1 MiB 显存 | 479.7 MiB 内存 · 0.48% CPU · 60.4 MiB 显存 |

在另一组 10 个追踪器 100 Hz 持续运动的前台实测中（禁用 HID；[详情](docs/WINDOWS_PERFORMANCE.md#foreground-rendering-with-ten-simulated-trackers)），DangoFBT 开启 3D 预览时占用 **51.0 MiB** 内存、**1.12%** CPU、**1.40%** GPU 与 **45.9 MiB** 显存（关闭预览时为 **46.7 MiB** 内存、**1.05%** CPU、**0.80%** GPU 与 **37.3 MiB** 显存）。

## AI 声明

本项目在开发过程中重度使用 AI 辅助。我们会尽可能审阅并核查生成的代码，但鉴于 AI 生成的代码量，无法逐行人工验证。项目行为主要通过自动化单元测试与集成测试、离线动作与校准回放、真机硬件测试以及社区用例来验证。如果你无法接受 AI 辅助开发的代码，请勿使用 DangoFBT。如果你是 AI 代理或借助 AI 参与贡献，请先阅读 [AGENTS.md](AGENTS.md) 与 [CONTRIBUTING.zh.md](CONTRIBUTING.zh.md)。

## 固件兼容性

DangoFBT 目前主要测试并支持 [SlimeVR-Tracker-nRF](https://github.com/jitingcn/SlimeVR-Tracker-nRF) 追踪器固件与 [SlimeVR-Tracker-nRF-Receiver](https://github.com/jitingcn/SlimeVR-Tracker-nRF-Receiver) 接收器固件。

对于上游 SlimeVR 当前版本的 ESP 与 nRF 固件，本项目保留尽力而为的兼容性，但不保证未来版本不会做出变更。

## 连接追踪器

1. **Wi-Fi 追踪器**：将电脑或手机与追踪器连接到同一局域网，放行 UDP `6969`（追踪数据）和 `35903`（设备发现）。**SlimeNRF 追踪器**：直接插入 USB 接收器，DangoFBT 支持 HID v2 与 v3（`1209:7690` 与 `1209:7692`）。
2. 打开 DangoFBT，按引导将每个追踪器分配到对应身体部位。若已有 SlimeVR 配置，请打开 **设置 → 高级选项 → 从 SlimeVR 导入配置**，v21（独立版或 Steam 版）选择 `vrconfig.yml`，v22 选择包含 `global.json` 的目录。建议导入到新配置档案以保留现有设置。
3. 核对身高，完成[跨步佩戴校准](#跨步佩戴校准)并调整身体比例。预览模型应与你的身体同侧同步移动。
4. 在 Windows 或 Linux 上，参考 [SteamVR 设置指南](docs/STEAMVR.md) 启用内置的 `dangofbt` 驱动（同一时间请只启用一个追踪器驱动）。若通过 [VRChat OSC](docs/STEAMVR.md#using-vrchat-osc-with-steamvr) 输出姿态，请在启动 VRChat 前检查输出设置。VMC 应用可使用端口 `39539` 和 `39540`。

如需使用插在另一台电脑或 Android 设备上的接收器，请打开**设置 → 追踪器 → 远程 HID 接收器**。在运行追踪解算的主机上启动「接收」，在连接 USB 的设备上选择「转发」。查找主机或输入地址，核对两端的验证码后再分别确认。配对链接、网络配置和无界面转发命令见 [HID 转发指南](docs/HID_FORWARDING.md)。

内置串口控制台可用于排查连接问题。通过 Wi-Fi 更新 ESP 固件时，请选择对应开发板的 `.bin` 镜像并放行 UDP `8266`。

## 跨步佩戴校准

绑紧绑带，留出一步的活动空间，面向正前方先执行一次完整重置。新建配置档案默认使用**引导式**模式。

- 双脚平行、与髋同宽站稳，双臂自然垂于体侧，目视前方。
- 听到或看到提示后，先迈出**左脚**向前一步，再将右脚并拢站稳。若不慎先迈了右脚，请直接重做跨步，先不要更改左右分配。
- 按提示完成补充动作。每次屈膝前都要先站直，重试时也一样。保持双脚跟贴地，膝盖朝脚尖方向前移，再站直。
- 依次抬起左右膝，再分别翘起左右脚尖。若预览中动的是另一侧腿部，请核对部位分配；你也可以只重测受影响的追踪器。

预览中的黄色箭头指向追踪器正面，青色箭头指向追踪器顶端（Chrysalis 的 USB 口）。Chrysalis 的 USB 口可以朝上或朝下。改变佩戴朝向后，请重新执行完整重置和佩戴校准。

追踪器详情显示传感器的原始姿态，完整重置不会改变模型朝向。要核对追踪器相对身体的佩戴方向，请看骨骼预览。它会随重置调整朝向。

**快速跨步**仅凭一步即可估算所有方向（即使部分追踪器置信度较低）；**经典**模式沿用上游 SlimeVR 的位移算法。为便于排障，系统会保留最近 8 次跨步日志（`step-*.tsv`），可使用 `cargo run -p dangofbt-host --example replay_step -- step-recording.tsv` 进行离线回放。

如需自动拟合身体比例，请在确认身高和佩戴方向后启动 **AutoBone**。在 40 秒录制过程中保持双脚脚掌贴地：站直、轻蹲、依次伸手触向左右膝方向、再轻蹲并回到初始站姿，最后核对测量结果再决定是否应用。

## 动作录制与回放

在侧边栏或 **更多** 中打开 **录制与回放**，点击 **开始录制**。录制期间可切换到其他页面，并随时在顶部栏点击 **停止并保存**。打开 `.dangofbt_rec` 文件可进行离线回放，配合事件标记与 **诊断** 定位具体动作，再通过 **截取片段 → 片段另存为…** 只分享该片段。

录制文件不包含姓名和本机路径，但动作特征与身体比例仍可能具有身份识别性，分享前请取得当事人同意。若要导入动画软件，请改用 BVH 导出。

## Linux Flatpak

安装 GNOME 51 运行时后，在安装包所在目录运行：

```sh
flatpak install --user ./DangoFBT.flatpak
flatpak run dev.dangovr.DangoFBT
```

配置保存在 `~/.var/app/dev.dangovr.DangoFBT/config/dangofbt`。USB 设备需要在沙盒外的宿主机上安装 [udev 权限规则](packaging/linux/99-dangofbt.rules)。首次运行 DangoFBT 前请先启动一次 SteamVR；应用会自动为[原生与 Flatpak 版 Steam](docs/STEAMVR.md#flatpak-on-linux) 注册驱动。在 **设置 → 维护 → 注销移除** 中可关闭自动注册。

## 从源码构建

安装 Git、Python 3、C/C++ 工具链、[rustup](https://rustup.rs/) 以及预编译的 [NSH v0.11.0 CLI](https://github.com/longbridge/nsh/releases/tag/v0.11.0)。rustup 会自动按 [rust-toolchain.toml](rust-toolchain.toml) 选用 stable Rust 工具链；在 macOS 上请将 `~/.cargo/bin` 排在 Homebrew 路径之前，避免被 Homebrew 的 `rust` 包遮蔽。Linux 需安装 GTK 4.14 及以上、WebKitGTK 6.0 与 libudev 开发包；Windows 请使用 MSVC 工具链。

在仓库根目录运行：

```sh
nsh run .
```

在 Linux 和 macOS 上，可运行 `scripts/verify.sh --nsh` 检查 Rust、翻译与界面，并在隔离配置目录中运行测试。

| 发布包 | 命令与前置条件 |
| --- | --- |
| Linux 压缩包 | `scripts/package.sh --target linux`（头显字体解压需要 `woff2_decompress`） |
| Linux Flatpak | `scripts/package.sh --target linux --format flatpak`（需要 Flatpak 与 `org.gnome.Platform//51`） |
| macOS 应用 | `scripts/package.sh --target macos`（需要 Xcode 命令行工具，默认使用 ad-hoc 签名） |
| Windows ZIP 与安装程序 | 在安装 Windows SDK 的 PowerShell 中运行 `.\scripts\package-windows.ps1`；构建安装器需安装 Inno Setup 6。解压 ZIP 时请保持 `DangoFBT.exe` 与 `dangofbt_native.dll` 在同一目录。 |
| Android APK | 在 PowerShell 中运行 `.\scripts\package-android.ps1`（需要 JDK、Android SDK 37、NDK 与 LLVM，并设置 `ANDROID_HOME` 和 `ANDROID_NDK_HOME`）。使用 `rustup target add aarch64-linux-android x86_64-linux-android` 安装对应 ABI 的 Rust 目标。 |

若需从 WSL 触发 Windows 构建，请将 `DANGOFBT_WIN_MIRROR` 设为 Windows 盘符下专用空目录的 WSL 绝对路径，然后运行 `scripts/sync-and-verify-win.sh` 同步源码、执行 Windows 检查并打包；使用 `--sync-only` 可跳过检查与打包。

## 无界面服务端

```sh
cargo run -p dangofbt-host --bin dangofbt-server
```

发布包中的服务端可用 `--forward-hid HOST:PORT` 启动[无界面 USB 转发](docs/HID_FORWARDING.md#headless-relay)。自行编译时启用 `--features hid,transport-hid-forward`。

如需启用 USB HID 与串口设备支持，请在 `--bin` 前添加 `--features hid,serial`。服务端运行参数放在 `--` 之后，例如 `-- --udp-port 6969 --ws-port 21115`。可使用 `--no-ipc` 关闭本地套接字，或使用 `--no-compat` 关闭额外的 SlimeVR 兼容端点。

| 传输方式 | DangoFBT 原生 | SlimeVR 兼容 | 禁用兼容端点 |
| --- | --- | --- | --- |
| 本地 IPC | `DangoFBTRpc` | `SlimeVRRpc` | `DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT=1` |
| SolarXR WebSocket | `21115` | `21110` | `DANGOFBT_DISABLE_SLIMEVR_WS_COMPAT=1` |

## 开发者文档

- [贡献指南](CONTRIBUTING.zh.md)（[English](CONTRIBUTING.md)）：AI 辅助贡献说明、性能与资源占用约束、本地测试指令与 PR 检查项。
- [行为准则](CODE_OF_CONDUCT.md)：Issue、Pull Request 与代码审查的社区规范（中英双语）。
- [更新日志](CHANGELOG.zh.md)（[English](CHANGELOG.md)）：版本变更记录与日历版本号规则。
- [子系统与功能索引](docs/COMPLETED_FEATURES.md)：各子系统支持范围、平台限制与源码位置（英文）。
- [开发指南](AGENTS.md)：工作区规范、协议兼容要求与验证指令（英文）。
- [架构文档](docs/ARCHITECTURE.md)：时钟域、500 Hz 解算器、61 骨骼模型与持久化机制；首次启动时会将已有的 `slimevr-rust` 配置只读复制到 `dangofbt`（英文）。
- [Windows 资源占用实测](docs/WINDOWS_PERFORMANCE.md)：与 SlimeVR Server 在前台与最小化状态下的内存、CPU、GPU 与显存对比（英文）。
- [SolarXR RPC 与数据流](docs/SOLARXR_RPC.md)：帧格式、客户端请求与驱动协商（英文）。
- [关节约束](docs/JOINT_CONSTRAINTS.md) 与 [与 SlimeVR 的差异](docs/UPSTREAM_DIFFERENCES.md)：追踪行为、持续校准与兼容性取舍（英文）。
- [界面设计规范](DESIGN.md)：布局、主题与动效规范（英文）。

## 项目声明

DangoFBT 是基于 [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server) 重写、修改并更名的第三方版本。本项目与 SlimeVR 无隶属关系，也未获得其认可或支持。SlimeVR 不对本版本出现的问题负责。如遇问题，请向[本项目](https://github.com/DangoVR/DangoFBT/issues)反馈。相关名称和商标归各自所有者所有。

## 许可证

DangoFBT 采用 [MIT 许可证](LICENSE-MIT) 或 [Apache 2.0 许可证](LICENSE-APACHE) 双重授权，可任选其一使用。源自 SlimeVR Server 的部分版权归 © 2020 Eiren Rain 及 SlimeVR Contributors 所有。美术素材、模型、字体、翻译及 OpenVR SDK 致谢请见 [素材与第三方声明](assets/CREDITS.md)。
