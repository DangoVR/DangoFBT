# DangoFBT

[English](README.md) | 简体中文

DangoFBT 将穿戴式追踪器的运动数据解算为全身姿态，输出给 SteamVR、VRChat 及动作捕捉软件。它支持 Windows、Linux、macOS 和 Android，追踪服务端与图形界面运行在同一进程内，也可以作为无界面服务端独立运行。

[DangoVR](https://dangovr.dev) 使用 Rust 与 [Native Shell](https://github.com/longbridge/nsh) 开发 DangoFBT，并兼容 SlimeVR 的协议、追踪器与配置文件。

## 为什么选择 DangoFBT

全身追踪软件在游玩期间需要长期与 SteamVR、游戏、头显悬浮面板和推流工具同时运行，任何额外的运行时和后台界面开销都会直接挤占内存、显存与 CPU 余量。DangoFBT 在保持兼容 SlimeVR 追踪器、协议与配置的前提下，将追踪引擎与界面重写为单一原生应用，重点解决以下问题：

- **无额外运行时依赖（Rust + NSH）：** 追踪解算、设备 I/O、本地化与 3D 渲染全部编译为原生 Rust 代码，配合 [Native Shell](https://github.com/longbridge/nsh) 调用各平台原生视图（Windows Win32/Direct2D、Linux GTK 4、macOS AppKit、Android 原生视图）在同一进程内运行。无需 Java/JVM、无需 Electron/Chromium 浏览器进程树，也不使用 WebView 渲染界面——消除了 JVM 内存与 GC 开销、前后端双进程冗余，以及界面与服务端之间内部 WebSocket/FlatBuffers 序列化开销。若完全不需要界面，可直接运行不依赖 NSH、QuickJS 与 `wgpu` 的无界面服务端 `dangofbt-server`。
- **更低的内存、显存与 CPU 占用：** 500 Hz 61 骨骼解算器采用零分配管线，结果写入预分配的三槽 Rust `PosePool`，由原生 3D 视口直接读取；骨骼姿态与 250 Hz 原始 IMU 数据流从不跨越 QuickJS。在 Windows 桌面端，3D 预览直接复用窗口现有的 D3D11 设备而无需再建独立 GPU 上下文；安装包将小型 `DangoFBT.exe` 与 `dangofbt_native.dll` 分离以保持未用代码按需分页加载；桌面端与 SteamVR 面板共享同一份 Noto Sans SC UI 字体文件；30 种内置 Fluent 语言包逐语种压缩，首次使用时按需解压与解析。
- **前台与后台资源行为对比：** VR 玩家在游玩时通常会将追踪软件最小化到系统托盘。DangoFBT 会在窗口隐藏或空闲时自动收紧界面与 GPU 开销，同时保持后台满频追踪：

| 运行状态 | 追踪解算器 | 3D 预览与 GPU | 界面与遥测 | 可选功能 |
| --- | --- | --- | --- | --- |
| **前台（活跃追踪）** | 500 Hz 零分配 61 骨骼解算 + 50 Hz 持续校准 | 按需重绘（姿态提交上限 40 Hz）；Windows 复用窗口 D3D11 设备 | 按订阅者增量下发总览状态（默认 10 Hz）及原生降采样 IMU 图表 | 保持已启用的 VR 输出（SteamVR、OSC、VMC）；SteamVR 面板按需运行 |
| **后台 / 最小化到托盘（活跃追踪）** | 保持完整 500 Hz 追踪，持续输出至 SteamVR、OSC、VMC 与 SolarXR | 卸载 3D 预览并释放预览渲染状态，后台无视口采样唤醒 | 总览桥接检查降频至 1 Hz；非活跃日志页暂停轮询并释放 JS 日志镜像 | 仅保留已启用的输出；隐藏 SteamVR 面板后立即释放其渲染资源 |
| **空闲（无活跃骨骼输入）** | 解算器从 500 Hz 降频至 10 Hz（`100 ms` 节拍） | 暂停/空闲视图停止采样；Windows SteamVR `GpuView` 空闲 30 秒后回收 GPU 设备 | 状态未变化时不向 TSX 发送增量 | 未启用的功能（如 Discord RPC、BVH 录制）零线程、零管道、零帧缓冲占用 |

- **兼容现有生态并带来实用追踪改进：** 直接兼容现有 SlimeVR Wi-Fi 与 SlimeNRF HID（`v2`/`v3`）追踪器，支持只读导入 SlimeVR v21（`vrconfig.yml`）与 v22（`global.json`）配置，同时提供 DangoFBT 原生与 SlimeVR 兼容的 IPC/WebSocket 端点；并内置引导式与快速跨步佩戴校准、解剖学分轴关节约束、两段肢体解析 IK、本地 AutoBone、SteamVR 头显内仪表盘与校准引导、随 SteamVR 自动启停，以及离线 `.dangofbt_rec` 动作录制与回放。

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

内置串口控制台可用于排查连接问题。通过 Wi-Fi 更新 ESP 固件时，请选择对应开发板的 `.bin` 镜像并放行 UDP `8266`。

## 跨步佩戴校准

绑紧绑带，留出一步的活动空间，面向正前方先执行一次完整重置。新建配置档案默认使用**引导式**模式。

- 双脚平行、与髋同宽站稳，双臂自然垂于体侧，目视前方。
- 听到或看到提示后，先迈出**左脚**向前一步，再将右脚并拢站稳。若不慎先迈了右脚，请直接重做跨步，先不要更改左右分配。
- 按提示完成补充动作。浅屈膝时保持双脚跟贴地，膝盖朝脚尖方向前移。
- 依次抬起左右膝，再分别翘起左右脚尖。若预览中动的是另一侧腿部，请核对部位分配；你也可以只重测受影响的追踪器。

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

安装 Git、Python 3、C/C++ 工具链、[rustup](https://rustup.rs/) 以及预编译的 [NSH v0.10.0 CLI](https://github.com/longbridge/nsh/releases/tag/v0.10.0)。rustup 会自动按 [rust-toolchain.toml](rust-toolchain.toml) 选用固定 Rust 工具链。Linux 需安装 GTK 4.14 及以上、WebKitGTK 6.0 与 libudev 开发包；Windows 请使用 MSVC 工具链。

在仓库根目录运行：

```sh
python3 scripts/prepare-nsh-reactivity.py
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
- [SolarXR RPC 与数据流](docs/SOLARXR_RPC.md)：帧格式、客户端请求与驱动协商（英文）。
- [关节约束](docs/JOINT_CONSTRAINTS.md) 与 [与 SlimeVR 的差异](docs/UPSTREAM_DIFFERENCES.md)：追踪行为、持续校准与兼容性取舍（英文）。
- [界面设计规范](DESIGN.md)：布局、主题与动效规范（英文）。

## 项目声明

DangoFBT 是基于 [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server) 重写、修改并更名的第三方版本。本项目与 SlimeVR 无隶属关系，也未获得其认可或支持。SlimeVR 不对本版本出现的问题负责。如遇问题，请向[本项目](https://github.com/DangoVR/DangoFBT/issues)反馈。相关名称和商标归各自所有者所有。

## 许可证

DangoFBT 采用 [MIT 许可证](LICENSE-MIT) 或 [Apache 2.0 许可证](LICENSE-APACHE) 双重授权，可任选其一使用。源自 SlimeVR Server 的部分版权归 © 2020 Eiren Rain 及 SlimeVR Contributors 所有。美术素材、模型、字体、翻译及 OpenVR SDK 致谢请见 [素材与第三方声明](assets/CREDITS.md)。
