# 更新日志

[English](CHANGELOG.md) | 简体中文

本项目的所有重要变更都会记录在本文件中。

格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，版本号采用结合
[SemVer](https://semver.org/lang/zh-CN/) 预发布后缀的
[日历版本号（Calendar Versioning）](https://calver.org/#scheme)：

- 正式版格式为 `YY.MM.BUILD`：`YY` 为发布时 UTC 年份的后两位，`MM` 为不补零的 UTC 月份
  （`1`–`12`），`BUILD` 为当月正式版计数，从 `0` 开始（例如 `26.12.0`、`26.12.1`、`27.1.0`）。
- 预发布版格式为 `YY.MM.BUILD-beta.N`：前缀为该构建若在当下转为正式版时应使用的版本号，`N`
  为自上一正式版以来的预发布计数；`N` 会跨月递增，仅在发布正式版后重置。
- 预发布版本号不预示最终正式版的版本号；版本号只在构建发布时分配，绝不提前确定。

## [未发布]

### 新增

- 基于 Rust 与 Native Shell（NSH）的单进程全身追踪应用，支持 Windows、Linux（压缩包与
  Flatpak）、macOS 与 Android，并提供可独立运行的无界面服务端 `dangofbt-server`
- Wi-Fi 追踪器支持（UDP `6969` 数据传输与 `35903` 发现）、ESP 串口配网（`SET BWIFI`）及局域网
  `.bin` 固件更新（`8266`）
- SlimeNRF USB HID 接收器与直连追踪器支持（`v2` 与 `v3`），包含 Android USB OTG 支持
- 内置 UTF-8 / ANSI USB 串口终端，支持 ESP 与 nRF 设备，并在 Windows 非 ESP 端口上保留 DTR/RTS
  线控状态
- 500 Hz 61 骨骼解算器，包含两段肢体解析 IK、解剖学分轴与经典关节约束、滑步抑制、地面裁切、
  无头显动捕模式及 50 Hz 持续校准
- 跨步佩戴校准（**引导式**、**快速跨步**与**经典**）、姿势校准、身高测量、本地 **AutoBone**
  身体比例拟合、手动骨骼比例编辑以及手指/脚趾校准
- 内置 SteamVR `dangofbt` OpenVR 追踪器驱动、手柄快捷键、随 SteamVR 自动启停选项，以及
  Windows / Linux 平台的 SteamVR 仪表盘与头显内校准引导面板
- VRChat OSC（`9000`/`9001`）与 OSCQuery/mDNS 自动发现及虚拟形象信息接收、VMC
  （`39539`/`39540`）与多 VRM 模型库、SolarXR WebSocket（`:21115`，兼容 `:21110`）以及本地 IPC
  （`DangoFBTRpc`，兼容 `SlimeVRRpc`）
- 按需渲染的 3D 骨骼、IMU 与校准示范视口，并提供有界软件渲染回退
- 动作录制与回放（`.dangofbt_rec`），支持离线回放、时间轴标记与片段裁剪导出，同时支持 BVH
  动画导出
- SlimeVR v21（`vrconfig.yml`）与 v22（`global.json`）配置只读导入、多配置档案管理，以及 30
  种界面语言（内置 Noto Sans SC UI 字体并支持 RTL 布局）
- 新增桌面端自动更新与交互式更新弹窗（默认开启启动检查：稳定版/测试版冷却 15 分钟，每夜构建版每次启动均检查；弹窗支持 Markdown 更新日志、后台下载进度与一键退出安装并重启），并在**设置 → 关于**支持切换稳定版/测试版/每夜构建版通道及顶栏新版本胶囊：校验 Ed25519 更新清单与 SHA-256 摘要，通过安装目录外的辅助程序以 `/APPUPDATE=1` 静默移交 Windows 安装程序升级，通过 `nsh/updater` 原地更新干净的便携版 ZIP/tar 压缩包，并对包含用户文件、只读或由包管理器维护的安装目录提供手动下载指引
- 顶栏新增签名**公告中心**（铃铛图标与红底未读数字角标、主从分栏与窄屏切换浏览、仅限 `https://` 链接的安全 Markdown 渲染、Ed25519 验签与本地已验签缓存、原子已读状态持久化），并在 `dangofbt-release` 中提供 `sign-announcements` / `verify-announcements` 命令
- 插件宿主 API 1.1（`sdk/dango-plugin-api.d.ts`、`examples/plugin-template`、`docs/PLUGINS.md`），支持插件注册侧栏页面、追踪器/接收器详情卡片与设置标签页，并在**设置 → 插件**中提供签名 `.nshpkg` 扩展包的安装、启用/停用、更新与卸载管理（支持拖放安装、根公钥验签以及 Windows/Linux 单实例启动保护）
- 新增发布校验与清单签名工具（`tools/dangofbt-release`）、分层信任 GitHub Actions 发布流水线
  （`.github/workflows/release.yml`）、发布操作手册（`docs/RELEASE_RUNBOOK.md`）、无界面
  `dangofbt-server` 打包脚本，以及跨平台发布签名钩子（Windows Authenticode 与
  `SignedUninstaller`、macOS Developer ID 签名/公证及 `.dmg`/`.zip`、Android 正式签名密钥库与
  APK/AAB、iPadOS 构建号与 DriverKit 权限校验）

### 变更

- **设置 → 关于**现一并显示整数构建号；更新通道与自动更新偏好按本机范围保存（不随佩戴者配置
  档案切换）。Windows 安装版与 Linux/macOS 便携版在 SteamVR 运行期间可立即更新应用并延迟 OpenVR
  驱动更新（SteamVR 关闭后自动补装）；Windows 便携版在 SteamVR 运行时仍会阻止目录替换；所有方式在录制、校准或固件刷写期间均阻止重启更新
- Windows 安装程序保留两项 SteamVR 选择。系统选项精简为添加防火墙例外、安装 ESP USB 驱动和
  创建桌面快捷方式。只有 Wi-Fi 版追踪器需要 ESP 驱动，接收器版无需安装。
- 升级时，Windows 安装程序会自动关闭正在运行的 DangoFBT，升级完成后重新启动。
  SteamVR 驱动文件没有变化时，继续使用原驱动。
- **在 VR 中比对骨架**现支持在保持比对开启状态下实时调整手动身体比例：宽屏下直接停靠在右侧栏并与 **3D 预览** 通过标签页切换，窄屏下关闭或收起浮框不会结束比对，顶部保留紧凑状态条与显式的**结束比对**按钮。

### 修复

- 完整重置不再改变追踪器详情中模型的朝向。骨骼预览仍会随重置调整朝向。
- 引导式跨步校准不再把起身动作误判为开始屈膝。
- 引导式跨步校准现能妥善处理腿部自然晃动、提踵耦合距下扭转、下蹲前的轻微起身调整、步态与位移夹角差异及低频旧版 HID 静止基线，避免腿和脚反复校准失败或卡住。
- 防脚滑现可在头显/追踪器微抖、单脚支撑、原地转身与 5/6 点无脚部追踪器配置下稳定贴地，并在提踵过渡时平滑淡出、游玩空间地面显著上移时自动恢复地面高度，同时保持屈膝与过伸腿部 IK 精度与连续性。
- 坐姿与仰卧偏航重置现可正确对齐椅姿伸腿、后仰坐姿、屈膝坐姿及重置前存在大偏航漂移的双腿，避免髋部滚转被折算为内扣偏航导致伸腿时膝盖交叉。
- 修复 Windows 端在 SteamVR 运行期间应用内更新重开后 OpenVR 驱动失联的问题：禁止 Windows `AF_UNIX` IPC 套接字与更新器交接子进程继承父进程句柄，并为驱动 IPC 写入增加超时与自动重连，确保更新重启后立即恢复连接与追踪。
- 修复通用 `Dialog` 宽度匹配规则导致仅指定 `max-w-*` 的弹窗被压缩到极窄宽度的问题，并同步加宽**搜索设置和页面**对话框及自适应结果列表高度。
