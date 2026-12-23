# DangoFBT 贡献指南

[English](CONTRIBUTING.md) | 简体中文

欢迎任何形式的贡献——包括缺陷修复、性能优化、硬件与协议改进、翻译、文档完善以及问题反馈。

请遵循**一个 Pull Request 只做一件事**的原则。范围清晰、聚焦单一目标的改动更易于审查、验证与合并。

在编写代码前，请先阅读 [AGENTS.md](AGENTS.md) 了解工作区规范与兼容性约束，阅读 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) 了解进程边界与时钟模型，并在 [docs/COMPLETED_FEATURES.md](docs/COMPLETED_FEATURES.md) 中查找对应功能的实现位置。参与项目讨论与协作请遵守[行为准则](CODE_OF_CONDUCT.md)。

## AI 辅助贡献

DangoFBT 欢迎 AI 辅助开发。与禁止使用 LLM 或编辑器自动补全的项目不同，我们接受借助 AI 工具完成的贡献——包括编辑器代码补全、由 LLM 生成（甚至 100% 由 AI 编写）的 Pull Request，以及由 AI 辅助发现的缺陷与根因分析。

我们看重的不是代码由谁敲出，而是问题是否真实存在、修复是否聚焦且合理，以及最终结果是否经过充分验证。**提交者始终对最终的 Pull Request 或 Issue 负责。**

提交 Pull Request 前，请确认：

- **问题真实存在且改动确有必要。** 追踪到缺陷的根本原因，而不是仅凭报错猜测或引入无实际需求的抽象层。
- **符合 DangoFBT 的架构与规范。** 遵守 [AGENTS.md](AGENTS.md) 与 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) 中的 crate 边界、外部协议兼容性及平台约束。
- **已经自行审阅并完成测试。** 运行所有受影响层级的检查（单元测试与集成测试、架构边界与翻译检查、无头 NSH 测试；若涉及硬件、驱动或界面交互，需进行真机或 VR 环境验证）。涉及界面与 3D 视口改动时，鼓励在 PR 描述中附带截图或短视频。
- **改动聚焦于单一任务。** 为解决根因所需的重构（如迁移调用方、删除废弃内部路径，同时保持对外与协议兼容）属于合理范围；请避免无关清理、大面积重排格式，也不要用无意义的重试、吞掉错误或防御性脚手架掩盖问题本身。

同样欢迎由 AI 辅助完成的缺陷排查与 Issue 报告。提交 Issue 时请提供可核查的依据：受影响的版本或 commit、排查到的具体文件路径或符号、复现步骤，以及在合适的情况下附上最小复现用例、日志或裁剪后的录制文件（`.dangofbt_rec` 或 `step-*.tsv`；分享前请留意[录制隐私说明](README.zh.md#动作录制与回放)）。在可行时，直接提交带测试的修复 PR 或失败的回归测试往往比长篇讨论更高效。

建议在提交 Issue、Pull Request 和提交信息中通过 `Assisted-by` 或 `Co-authored-by` 披露 AI 辅助信息（参考格式：`Assisted-by: [Agent Name]:[Model Version] [Tool1] [Tool2]`），但不做强制要求。

## 性能与资源占用

DangoFBT 需要在桌面端和 Android 上与 VR 运行时、游戏和推流软件并行运行。低 CPU 唤醒频率、有界的内存与显存占用、快速启动以及紧凑的二进制体积是核心设计要求，而非事后锦上添花。

设计改动时请遵守以下原则：

- **禁止高频数据跨 JS 边界。** 绝不要把 40/60 Hz 的 61 骨骼姿态、250 Hz 原始 IMU 数据流或原始校准录制数据传入 QuickJS。3D 视口（`dangofbt.viewport3d`）和校准示范直接在 Rust 中读取 `PosePool` 与原生追踪器状态；传给 TSX 的只能是面向订阅者的增量快照，以及在原生边界降采样后的诊断序列。
- **热路径零分配。** 500 Hz 骨骼解算器（`dangofbt-solver`、`dangofbt-engine`）、三槽 `PosePool` 以及硬件/驱动入口应避免逐帧堆分配。优先使用内部子结构体配合拆分借用（split borrows），不要在热路径引入 `Box<dyn Trait>` 动态分发。
- **有界缓存与按需分配。** 环形缓冲区、日志、图表、队列和录制数据都必须有明确上限。功能专属缓冲区仅在功能启用期间分配（例如仅在录制 BVH 时预留帧存储，永久移除追踪器时释放其遥测数据）。
- **空闲、隐藏窗口与未启用功能节制。** 未启用或未配置的功能不得启动后台线程、定时器、套接字或管道。无活跃输入时解算器会从 500 Hz 降频至 10 Hz；桌面窗口隐藏或最小化时会卸载 3D 预览并将总览检查限频至 1 Hz；暂停的视图停止采样；非活跃日志标签页暂停轮询。
- **按需驱动 3D 渲染。** 仅在姿态、相机或布局变化时重绘视口。同设备、同输出格式的视图共享静态网格与缓冲区；调整视口尺寸时先释放旧渲染目标再分配新附件；Windows 端不得使用子 `HWND`（会遮挡界面浮层）。
- **控制启动开销、内置资产与依赖体积。** 内置 Fluent 语言包逐语种独立压缩，首次使用时按需解压解析；Windows 安装包在桌面端与 SteamVR 面板间共享同一份完整字体文件。若现有工作区 crate 或小规模定向实现即可满足需求，不要引入重量级依赖或开启未使用的 Cargo feature。保持无界面服务端 `dangofbt-server` 不依赖 NSH、QuickJS 与 `wgpu`。

### 性能变更测量

如果 PR 涉及热路径、内存占用、启动流程或 GPU 渲染器，请在 PR 描述中附上修改前后的对比数据及一致的测试条件：

- **Windows 3D 预览与桌面内存：** 按 [Measuring Windows preview performance](docs/ARCHITECTURE.md#measuring-windows-preview-performance) 的对齐条件记录（检查清单页、打开骨骼视图后、显示骨骼时缩放窗口后的峰值工作集；确认画面中存在网格与径向参考栅格，避免把软件回退误当 GPU 数据；分别汇报 private commit、GPU 分配和 SteamVR 面板进程占用）。
- **解算器与校准改动：** 在 `crates/dangofbt-engine/src/tests/` 或 `crates/dangofbt-solver/` 中补充确定性测试，并用 `cargo run -p dangofbt-host --example replay_step -- step-recording.tsv` 对比跨步校准日志的回放结果。

## 架构与兼容性约束

完整规则见 [AGENTS.md](AGENTS.md)，核心红线包括：

- **Rust 与 TSX 职责划分：** Rust（`crates/*` 及三个粗粒度 `ext/*` `nshm` 模块：`ext/dangofbt-native`、`ext/dangofbt-viewport-nshm`、`ext/dangofbt-steamvr-nshm`）负责领域状态、I/O、数学计算、3D 渲染、`.ftl` 解析与持久化；TSX（`App.tsx`、`src/*`）仅负责页面编排、导航、瞬态表单草稿以及只读 NSH `signal()` 镜像。NSH TSX 中禁止使用 React hooks（`useState`、`useEffect` 等）与浏览器 DOM 全局对象（`window`、`document`），也不要在组件参数位置直接解构 `props`。
- **核心 crate 保持 Sans-I/O：** `dangofbt-domain`、`dangofbt-solver`、`dangofbt-engine` 与 `dangofbt-protocol` 不得包含套接字、文件系统 I/O、`std::process::Command`、异步运行时或手写 `unsafe`。I/O 留在 `dangofbt-host-core`、各 `dangofbt-{transport,bridge,device-tools,steamvr}*` 领域 crate 及 `dangofbt-host`，本地配置持久化留在 `dangofbt-state`。
- **外部协议与硬件兼容：** 保持主 `AF_UNIX` 端点 `DangoFBTRpc` 及兼容端点 `SlimeVRRpc`、SolarXR WebSocket `:21115` 及兼容 `:21110`、UDP `6969`、发现端口 `35903`、OTA `8266`、SlimeNRF HID v2/v3（`1209:7690`、`1209:7692`、`4E76:D2xx`）、VRChat OSC `9000/9001` + OSCQuery/mDNS、VMC `39539/39540`、Windows 非 ESP 串口保留 DTR/RTS（`crates/dangofbt-device-tools/src/windows_serial.rs`）以及 SlimeVR 配置只读导入。
- **界面样式与本地化：** 使用 `theme.json` 中的语义色标与 `src/ui/` 中的封装控件（业务页面中禁止直接写十六进制色值或直接导入 `nsh/base`）。所有面向用户的文案写入 `assets/i18n/` 下的 Fluent `.ftl` 文件，并保持布局兼容 RTL 语言。

## 本地开发与测试

请先按[从源码构建](README.zh.md#从源码构建)安装前置依赖（Git、Python 3、C/C++ 工具链、遵循 [rust-toolchain.toml](rust-toolchain.toml) 的 rustup 以及固定版本的 NSH v0.10.1 CLI）。

### 首次环境准备

启用仓库内置 Git hooks（校验 Conventional Commits 标题，并在提交前对暂存文件运行 `rustfmt` 与 `clippy`）：

```sh
git config core.hooksPath .githooks
```

本地快速迭代时若需临时跳过 clippy 钩子，可设置 `DANGOFBT_HOOK_SKIP_CLIPPY=1`。

### 一键验证脚本（Linux 与 macOS）

```sh
scripts/verify.sh           # 工作区与原生桥接检查、clippy、测试、边界检查与 i18n 检查
scripts/verify.sh --nsh     # 额外运行 nsh check、overlay 测试与隔离配置的无头 nsh test
scripts/verify.sh --fmt     # 额外检查 cargo fmt --check
scripts/verify.sh --package # 额外构建当前平台的发布包
```

各参数可自由组合（例如 `scripts/verify.sh --nsh --fmt`）。

### 分项本地检查指令

每个 `ext/*` crate（`ext/dangofbt-native`、`ext/dangofbt-viewport-nshm`、`ext/dangofbt-steamvr-nshm`）均使用独立的 Cargo 工作区。Cargo 从 [vr-overlay-rs](https://github.com/DangoVR/vr-overlay-rs) 拉取叠加层、桌面捕获和输入库。请按实际修改范围运行对应指令：

```sh
# 核心 Rust 工作区
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p dangofbt-host --features hid,serial

# NSH 原生模块（修改 ext/* 或共享 Rust crate 后运行）
for manifest in ext/*/Cargo.toml; do
  cargo clippy --manifest-path "$manifest" --all-targets -- -D warnings
  cargo test --manifest-path "$manifest"
done

# 架构边界与 Fluent 翻译检查
python3 -m unittest scripts/test_check_boundaries.py
python3 scripts/check_boundaries.py
python3 -m unittest scripts/test_i18n_tool.py
python3 scripts/i18n_tool.py check --strict
python3 scripts/i18n_tool.py scan-hardcoded --strict

# NSH 类型检查与隔离配置无头界面测试（不影响本机 ~/.config/dangofbt）
nsh check .
DANGOFBT_CONFIG_DIR="$(mktemp -d)" \
  DANGOFBT_DISABLE_IPC=1 \
  DANGOFBT_DISABLE_HID=1 \
  DANGOFBT_UDP_PORT=0 \
  DANGOFBT_BIND_LOOPBACK=1 nsh test .
```

### GPU 视口与 SteamVR Overlay 测试

```sh
# GPU 视口测试
cargo test -p dangofbt-viewport --features gpu

# 若当前环境默认 Vulkan 驱动无法运行无头测试（例如 WSL2 或 CI），
# 可将 VK_ICD_FILENAMES 指向软件 Vulkan ICD（如 Lavapipe）：
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json cargo test -p dangofbt-viewport --features gpu

# DangoFBT SteamVR Overlay
nsh check crates/dangofbt-overlay/ui
cargo test -p dangofbt-overlay --features panel
```

### 格式化单个 Rust 文件

如需只格式化单个 `.rs` 文件而不改动其子模块：

```sh
rustfmt --config-path rustfmt.toml --emit stdout < "$f" > "$f.tmp" && mv "$f.tmp" "$f"
```

### 在 WSL 中同步并验证 Windows 构建

将 `DANGOFBT_WIN_MIRROR` 指向 Windows 盘符下的专用空目录（使用 WSL 绝对路径），且同一镜像目录一次只运行一个构建任务：

```sh
DANGOFBT_WIN_MIRROR=/mnt/d/path-to-win-mirror scripts/sync-and-verify-win.sh
```

常用参数：`--no-package`（仅同步并验证，不打包安装器）、`--sync-only`（纯文档变更）、`--clear-ffi`（修改任意 `ext/*/src/` 下的原生导出后使用）。若 `.nsh\out\DangoFBT\` 被运行中的 `DangoFBT.exe` 占用，请先关闭应用再重新构建。

## 提交、Pull Request 与文档

### 提交信息规范

遵循 [Conventional Commits](https://www.conventionalcommits.org/)（`<type>[(<scope>)][!]: <description>`），由 `.githooks/commit-msg` 自动校验：

- 允许的类型：`feat`、`fix`、`docs`、`style`、`refactor`、`perf`、`test`、`build`、`ci`、`chore`、`revert`。
- 纯文档改动与代码改动分开提交。
- 建议在提交信息尾部通过 `Assisted-by` 或 `Co-authored-by` 披露 AI 辅助信息（参考格式：`Assisted-by: [Agent Name]:[Model Version] [Tool1] [Tool2]`），但不做强制要求。

示例：

```text
feat(engine): add yaw reset smoothing
fix(hid): keep packet loss counts in 5s rolling window
perf(viewport): release old targets before allocating resize attachments
docs: update the SteamVR setup guide
```

### Pull Request 检查项

- 说明改了什么以及为什么要这样改。
- 列出实际执行过的验证指令，以及在硬件、头显或具体操作系统上的验证情况。
- 界面、布局或 3D 视口改动请附带截图或短视频。
- 性能或资源占用改动请附带修改前后的对比数据。
- 按需同步配套文档：
  - 与 SlimeVR 刻意不同的行为改动：[docs/UPSTREAM_DIFFERENCES.md](docs/UPSTREAM_DIFFERENCES.md)
  - 面向用户的可见变更：同步更新 [CHANGELOG.md](CHANGELOG.md) 的 `## [Unreleased]` 与 [CHANGELOG.zh.md](CHANGELOG.zh.md) 的 `## [未发布]`（版本号在发布时分配，不要在 PR 中提前写版本号）
  - 新增或替换字体、模型、图标或第三方素材：[assets/CREDITS.md](assets/CREDITS.md)

## 许可证

向 DangoFBT 提交贡献即表示你同意你的贡献在 [MIT License](LICENSE-MIT) 与 [Apache License 2.0](LICENSE-APACHE) 双重许可下发布，且不附加其他条款。
