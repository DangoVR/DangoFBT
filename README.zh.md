<div align="center">
  <img src="assets/icons/icon-rounded.png" width="96" alt="DangoFBT 图标">
  <h1>DangoFBT</h1>
  <p>面向 SteamVR、VRChat 与 VMC 的原生 Rust 全身追踪服务端与应用，兼容 SlimeVR 追踪器、协议与配置文件。</p>
  <p>
    <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-2ea44f" alt="许可证：MIT 或 Apache-2.0"></a>
    <a href="https://github.com/longbridge/nsh"><img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Native%20Shell-dea584" alt="技术栈：Rust 与 Native Shell"></a>
    <a href="#从源码构建"><img src="https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android%20%7C%20iPadOS-0969da" alt="支持平台：Windows、Linux、macOS、Android、iPadOS"></a>
  </p>
  <p>
    <a href="README.md">English</a> | <b>简体中文</b>
  </p>
  <p>
    <a href="#核心亮点">核心亮点</a> ·
    <a href="#与-slimevr-对比">与 SlimeVR 对比</a> ·
    <a href="#连接追踪器">快速上手</a> ·
    <a href="#从源码构建">从源码构建</a> ·
    <a href="CHANGELOG.zh.md">更新日志</a>
  </p>
</div>

## 为什么选择 DangoFBT

[DangoVR](https://dangovr.dev) 使用 Rust 与 [Native Shell](https://github.com/longbridge/nsh) 将追踪服务端与界面合一为单个原生进程，玩游戏时无需在后台常驻 Java、Electron 或 WebView。它支持 Windows、Linux、macOS、Android 与 iPadOS，并兼容 SlimeVR 追踪器、协议以及 v21、v22 配置文件。

## 核心亮点

### 单进程原生应用、解算改进与默认开启的持续校准

追踪服务端与界面运行在同一个 Rust 与 Native Shell 进程内，无需常驻 Java、Electron 或 WebView。窗口最小化后会自动停止 3D 预览渲染，后台继续为 SteamVR、VRChat OSC 和 VMC 提供追踪数据。

- 61 骨骼解算管线采用解析式双骨 IK、解剖学分轴关节约束，以及基于踝关节支点的足底与肢体厚度接触。
- SteamVR 与 VRChat 脚部追踪点默认输出在 **脚踝中心（推荐）**，可在 **脚部输出锚点** 中一键切换为 **脚背近脚踝** 或 **经典前脚掌（SlimeVR）**，关闭游戏偏移时同样生效。
- 默认开启 50 Hz 6 轴持续校准，无需录制站、坐、躺、跪姿势；支持单追踪器静止锁定、卧姿与坐姿慢漂移补偿以及一键绕过对比。
- 坐姿与卧姿偏航重置避免以靠在枕头上发生倾斜的头显作为航向基准，在床上跪姿时为膝盖提供高于房间地面的临时支撑。

### 引导式校准、VR 骨架比对与按模型保存的游戏骨架比例

佩戴校准、物理比例测量与游戏形象微调集中在同一工作流中，配合无遮挡 3D 预览与头显内 SteamVR 工具完成调整。

- 提供 **引导式**（默认）、**快速跨步** 与 **经典** 三种跨步校准，支持左脚优先的左右互换检查与撤销。
- 统一的四标签 **身体比例** 工作区（**身高与腿长**、**手动调整**、**自动微调**、**游戏偏移**），右侧全程保留无遮挡 3D 骨架预览。
- 支持手柄三点快测腿长（含实时握姿倾角提示与可选 SteamVR 房间地面模式），以及本地 40 秒 **AutoBone** 自动微调（完成浅蹲、直腿髋部前倾并回到起始站姿后，最快 16 秒解锁 **提前结束录制**）。
- 切换标签时保持 **在 VR 中比对骨架** 在线，支持重复关节标点与 **自由测距（按住扳机）** 3D 卷尺及头显内厘米读数。
- 10 项 3D **游戏骨架比例** 可按 VRChat 模型独立保存，8 项 **绑定点偏移** 及开关由当前佩戴者档案下所有模型共用；拖动滑条时实时更新 SteamVR 与 VRChat OSC 输出。

### 完整的 SlimeVR 与 SlimeNRF 硬件支持

直接兼容现有 Wi-Fi 与 nRF 追踪器，支持桌面端、Android 与 iPadOS，并在桌面端内置串口诊断、Wi-Fi 配网与 ESP 固件更新工具。

- 支持 Wi-Fi UDP 追踪器（`6969` 数据端口与 `35903` 发现端口）以及 SlimeNRF USB HID v2、v3 设备。桌面端与 Android USB OTG 支持 `1209:7690`–`7693`、`4E76:D2xx` 接收器（含仅支持输入的 v2 接收器）以及可选直连追踪器（`1209:7692`）；M 系列芯片 iPadOS 通过 USBDriverKit 支持 `1209:7690` 与 `1209:7692`（真机已验证 v2 接收器，详见 [iPadOS 指南](docs/IPADOS.md)）。
- 桌面端内置支持 ANSI 颜色与原地刷新的 **串口控制台**，在 Windows 非 ESP 端口上保留原有 DTR 和 RTS 电平，并防护误触发 1200 波特率 DFU。
- 桌面端支持 UTF-8 Base64 `SET BWIFI` 配网（支持空格、引号与非 ASCII 字符），并支持为 ESP 追踪器无线升级固件：先通过 UDP `8266` 发送 OTA 邀请，再由追踪器回连本次传输专用的 TCP 端口上传 `.bin` 镜像。
- 提供静止 IMU 校准异常检测、追踪 IMU 温度预热状态与 5 分钟无线 RSSI/丢包曲线，并支持只读导入 SlimeVR v21 和 v22 配置。

<table>
  <tr>
    <td width="340" align="center"><img src="docs/images/hid-receive.png" width="320" alt="桌面端远程接收器接收界面"><br><br><img src="docs/images/hid-forward.png" width="170" alt="Android 端远程接收器转发界面"></td>
    <td>
      <h3>基于 QUIC 的远程接收器转发</h3>
      <p>可将 SlimeNRF USB 接收器插在另一台电脑或 Android 手机上，经由局域网或跨网加密通道转发至追踪主机。</p>
      <ul>
        <li>通过双向认证加密的 QUIC 通道转发原始 HID 报文与固件控制指令，由转发端独占 USB 设备访问权。</li>
        <li>支持局域网自动发现或手动输入地址并在两端核对 8 位验证码配对，也支持一次性 <code>dhid://</code> 配对链接。</li>
        <li>支持 <code>dangofbt-server --forward-hid HOST:PORT</code> 无界面转发模式；乱序到达的采样可补齐历史而不回退实时姿态。</li>
        <li>接收器卡片分别显示网络丢包与无线丢包；将接收器插回主机本地 USB 后自动保留原有名称与部位分配。</li>
      </ul>
    </td>
  </tr>
</table>

## 与 SlimeVR 对比

下表中的功能差异对比上游 SlimeVR v22（[详情](docs/UPSTREAM_DIFFERENCES.md)）。

| 维度 | DangoFBT | 上游 SlimeVR |
| --- | --- | --- |
| **架构与资源占用** | Rust 追踪服务与 Native Shell 桌面界面共用一个进程。可选的 SteamVR 叠加层独立运行。见 [Windows 资源占用对比](#windows-资源占用对比)。 | Electron 或 WebView 界面通过 WebSocket 与独立的 Java 25 服务端通信。 |
| **追踪解算与物理** | 61 骨骼解算、解析式双骨 IK、解剖学分轴约束、基于踝关节支点的足底与肢体厚度接触、可选 **脚部输出锚点**（**脚踝中心（推荐）**、**脚背近脚踝** 或 **经典前脚掌（SlimeVR）**）、床上跪姿支撑、多接触点无头显定位。 | 迭代式 CCD-IK、锥形关节限制、地面起点足骨固定输出脚尖位置、单骨无头显定位。 |
| **持续校准** | 默认开启且无需录制姿势；50 Hz 6 轴航向估计，含静止锁定、卧姿与坐姿慢漂移补偿、相对关节轴学习与绕过开关。 | Stay Aligned 默认关闭，使用按姿势录制的校准样本（内置默认跪姿预设）。 |
| **校准与身体比例** | **引导式**（默认）、**快速跨步** 与 **经典** 校准并支持离线跨步日志回放；四标签 **身体比例** 工作区、手柄三点快测腿长、40 秒本地 **自动微调**（完成浅蹲、直腿髋部前倾与回正后最快 16 秒解锁 **提前结束录制**）、**在 VR 中比对骨架** 与 **自由测距（按住扳机）**、按模型保存的 10 项 3D **游戏骨架比例**（以及全模型共用的 8 项 **绑定点偏移**）。 | 单一位移步态校准与静态姿势指引；SlimeVR v22 不含本地 AutoBone 优化器。 |
| **SteamVR、VRChat 与 VMC** | 内置 `dangofbt` 驱动（可与 `slimevr` 共存）、进程内 28 语言手柄快捷键、随 SteamVR 启停、原生手指与脚趾追踪、手柄与手套混合骨骼输入及左右手独立的虚拟手（单指 1 至 2 颗 IMU 支持局部虚拟手，手腕加全部 15 段手指支持完整虚拟手）、2-IMU 与 3-IMU 手柄回退、仪表板镜像与头显内引导、独立 VRChat OSC 模型信息监听、退出时保持 SteamVR 追踪器输出、会话续接与 32 模型 VRM/GLB 库。 | `slimevr` 驱动、独立英文按键绑定进程、仅含手腕姿态的虚拟手（无手柄混合骨骼注入）、单一耦合 OSC 开关、单槽位 VRM 上传。 |
| **硬件与远程接收器** | 桌面端与 Android USB OTG 支持 HID v2/v3（`1209:7690`–`7693`、`4E76:D2xx`、可选直连 `1209:7692`），M 系列芯片 iPadOS 通过 USBDriverKit 支持 `1209:7690` 与 `1209:7692`（真机已验证 v2 接收器）；QUIC 远程 USB 接收器（桌面/Android 应用及无界面转发）；桌面端内置支持 ANSI 颜色与原地刷新、保留 Win32 DTR/RTS 并防护 1200 波特率 DFU 的串口控制台、Base64 `SET BWIFI` 配网、ESP 无线固件更新、静止 IMU 异常检测与只读导入 v21/v22 配置。 | 本地 Wi-Fi UDP、桌面端与 Android USB HID；具备 ESP/Zephyr 串口解析但无 ANSI 原地渲染或 Win32 DTR/RTS 保护；带引号的 `SET WIFI` 配网。 |
| **录制与回放** | 离线 `.dangofbt_rec` 录制回放、事件标记与诊断、同帧对比 **游戏骨架比例**、脱敏片段裁剪导出及 125 Hz BVH 导出。 | 仅支持 BVH 动画导出。 |
| **桌面应用与扩展** | 10 套主题、内置可变中文字体、30 种语言与 RTL、支持排序、显示切换、列宽调整与列重排的首页表格、拖拽分配部位、**搜索设置和页面**（`Mod+K`）、签名自动更新、Ed25519 签名公告中心与 NSH 扩展插件体系。 | 首页表格支持排序与列显示切换，但不支持调整列宽或重排列序；无内置桌面扩展接口或签名公告中心。 |

协议修复与算法细节见[与 SlimeVR 的差异](docs/UPSTREAM_DIFFERENCES.md)，各子系统边界与源码位置见[子系统与功能索引](docs/COMPLETED_FEATURES.md)。

### Windows 资源占用对比

#### 2026-12-25：DangoFBT `bae7e510` 桌面端

在 Windows 11 的独立 Win32 桌面上运行 DangoFBT 便携版（Release ZIP），按进程 ID 采样。10 个模拟追踪器持续运动，各以 100 Hz 通过 UDP 发送数据。HID 和 SteamVR 均已关闭，窗口最小化后仍持续追踪。表中各项取 5 轮实测的中位数。

| 窗口状态 | 私有工作集（MiB） | CPU（%） | GPU 3D（%） | 专用显存（MiB） |
| --- | ---: | ---: | ---: | ---: |
| 首页（开启 3D 预览） | 57.4 | 0.46 | 0.84 | 49.8 |
| 首页（关闭 3D 预览） | 53.9 | 0.36 | 0.42 | 39.7 |
| 应用内 VR 模式 | 56.2 | 0.19 | 0.08 | 40.2 |
| 最小化（此前开启预览） | 19.2 | 0.11 | 0.00 | 19.3 |
| 最小化（此前关闭预览） | 17.7 | 0.12 | 0.00 | 10.9 |
| 最小化（此前使用应用内 VR 模式） | 15.1 | 0.10 | 0.00 | 22.5 |

性能计数器的统计口径和 SteamVR 叠加层实测结果见 [Windows 资源占用实测](docs/WINDOWS_PERFORMANCE.md)。

#### 2026-12-18：DangoFBT 与 SlimeVR Server 历史对比

这组 Windows 11 测试使用 **9 个实体 SlimeNRF 追踪器**，负载与上表不同。每组数值按 **DangoFBT `0.1.0`（`acbfea4`） / SlimeVR Server `22.0.0-rc.6`（`0f649034`）** 排列。内存和显存分别为私有工作集和专用显存的中位数。两款应用最小化后均持续追踪。

| 窗口状态 | 内存（MiB） | CPU（%） | GPU 3D（%） | 显存（MiB） |
| --- | ---: | ---: | ---: | ---: |
| **前台（开启 3D 预览）** | **51.5** / 569.1 | **0.87** / 1.50 | 2.01 / 0.34 | 71.0 / 60.3 |
| **前台（关闭 3D 预览）** | **45.0** / 563.6 | **0.66** / 1.05 | 0.32 / 0.32 | **34.1** / 60.4 |
| **最小化（此前开启预览）** | **15.7** / 492.1 | **0.14** / 0.94 | 0.00 / 0.00 | **19.6** / 59.5 |
| **最小化（此前关闭预览）** | **14.4** / 479.7 | **0.19** / 0.48 | 0.00 / 0.00 | **11.1** / 60.4 |

## 连接追踪器

1. **Wi-Fi 追踪器**：将电脑或移动设备与追踪器连入同一局域网，放行 UDP `6969`（追踪数据）和 `35903`（设备发现）。**SlimeNRF 追踪器**：插入 USB 接收器。桌面端与 Android USB OTG 支持 HID v2 和 v3 接收器（`1209:7690`–`7693`、`4E76:D2xx`）以及可选直连追踪器（`1209:7692`）；M 系列芯片 iPadOS 通过 USBDriverKit 支持 `1209:7690` 与 `1209:7692`（真机目前已完成 v2 接收器验证，详见 [iPadOS 指南](docs/IPADOS.md)）。
2. 打开 DangoFBT，将每个追踪器分配到对应身体部位。若已有 SlimeVR 配置，请打开 **设置 → 高级选项 → 从 SlimeVR 导入配置**，v21（独立版或 Steam 版）选择 `vrconfig.yml`，v22 选择包含 `global.json` 的目录，并导入到新配置档案以保留现有设置。
3. 核对[身高](#身高与身体比例)，完成[跨步佩戴校准](#跨步佩戴校准)并调整身体比例。确认预览模型与你的身体同侧同步移动。
4. 在 Windows 或 Linux 上，按 [SteamVR 设置指南](docs/STEAMVR.md) 启用内置的 `dangofbt` 驱动（同一时间只启用一个追踪器驱动）。若通过 [VRChat OSC](docs/STEAMVR.md#using-vrchat-osc-with-steamvr) 输出姿态，请在启动 VRChat 前检查输出设置。VMC 应用使用端口 `39539` 和 `39540`。

如需使用插在另一台电脑或 Android 设备上的接收器，请打开 **设置 → 远程接收器连接**。在运行追踪解算的主机上启动 **接收**，在连接 USB 的设备上选择 **转发**，核对两端验证码一致后再分别确认。配对链接、网络配置和无界面转发命令见 [HID 转发指南](docs/HID_FORWARDING.md)。

在桌面端，可使用内置的 **串口控制台** 排查连接问题或配置 Wi-Fi。桌面端通过 Wi-Fi 更新 ESP 固件时，请选择对应开发板的 `.bin` 镜像；DangoFBT 会先通过 UDP `8266` 发送 OTA 邀请，再由追踪器回连本次传输专用的 TCP 端口上传 `.bin` 镜像，因此请在防火墙中放行 UDP `8266` 与追踪器发起的入站 TCP 回连。

## 跨步佩戴校准

绑紧绑带，留出一步的活动空间，面向正前方先执行一次完整重置。新建配置档案默认使用 **引导式** 模式。

- 双脚平行、与髋同宽站稳，双臂自然垂于体侧，目视前方。
- 收到提示后，先迈出 **左脚** 向前一步，再将右脚并拢站稳。若不慎先迈了右脚，请直接重做跨步，先不要更改左右分配。
- 屈膝前先站直，保持双脚跟贴地，膝盖朝脚尖方向前移后再站直，不要内扣或外撇膝盖。
- 抬脚跟时保持脚尖不动，缓慢同时抬起双脚跟，停顿后一起放下，站稳等待下一步提示。
- 依次抬起左右膝，再分别翘起左右脚尖验证结果。若预览中动的是另一侧腿部，请核对部位分配。

若屈膝时稳定向前倾身，**引导式** 会复用该测量结果并跳过单独的躯干前倾步骤。若失去平衡，请站稳并仅在提示时重做。未获得可靠读数的追踪器会保留原有朝向，你可以只重测这些追踪器。

预览中的黄色箭头指向追踪器正面，青色箭头指向顶端（Chrysalis 的 USB 口）。Chrysalis 的 USB 口可朝上或朝下佩戴；翻面或改变朝向后，请重新执行完整重置与佩戴校准。

**追踪器详情** 显示传感器的原始姿态，完整重置不会转动该模型。核对追踪器相对身体的佩戴方向请看骨骼预览，它会随重置更新。

**快速跨步** 仅凭一步即可估算所有方向（即使部分读数不够确定）；**经典** 模式沿用上游 SlimeVR 的位移算法。系统保留最近 8 次跨步日志（`step-*.tsv`），可用 `cargo run -p dangofbt-host --example replay_step -- step-recording.tsv` 离线回放。

## 身高与身体比例

**身高** 指地面到头顶的距离，**站立眼高** 指地面到眼睛的距离。你可以手动输入任一数值，或在 VR 中使用头显与手柄测量眼高；未输入时 DangoFBT 会显示估算值。当眼高仍为估算值时，修改 **身高** 会保留自定义比例并按新身高整体等比缩放骨长；保存手动输入或 VR 实测的 **站立眼高** 时，骨架也会随之等比缩放对齐。当同时保存了身高和手动/VR 实测眼高时，修改身高仅作参考，你可以在界面中选择 **按身高缩放** 或 **按眼高缩放** 来决定缩放基准。你也可以[在 VR 中逐段测量骨骼](docs/STEAMVR.md#check-your-skeleton-in-vr)。

如需自动拟合身体比例，请在确认身高和佩戴方向后启动 **自动微调**。40 秒录制期间保持双脚脚跟贴地：站直，先浅蹲两次，再保持双腿接近伸直，从髋部向左右膝方向依次前倾，按提示继续完成浅蹲并回到初始站姿。覆盖浅蹲、直腿前倾与回正动作后，最快 16 秒可点击 **提前结束录制**。查看预览后再决定是否应用。

## 动作录制与回放

在侧边栏或 **更多** 中打开 **录制与回放**，点击 **开始录制**。录制期间可切换到其他页面，完成后在顶部栏点击 **停止并保存**。打开 `.dangofbt_rec` 文件可离线回放，配合事件标记与 **诊断** 定位具体动作，再通过 **截取片段 → 片段另存为…** 只导出该片段。

在任意帧暂停后，可选择**通用比例**或在**游戏骨架比例**下切换已保存的模型配置。粉色骨架展示该组比例在当前姿态下的拟合效果，实心点叠加了当前佩戴者的绑定点偏移。你可以在同一帧对比两组方案，或选回**原始点**单独查看物理姿态。回放预览不会修改实时追踪设置。

录制文件和裁剪片段不包含姓名、本机路径与模型 ID，但动作特征和身体尺寸仍可能识别身份，分享前请征得当事人同意。

### BVH 导出与 VMC 实时传输

要把动作导入动画软件，打开 **设置 → 动捕与 VMC**，点击 **录制 BVH 文件**。可以指定默认目录，也可以每次选择文件。录制后可在本页、首页侧栏或 VR 模式停止。录制中更改目录只影响下一段。

没有头部位置数据时，开启 **动作捕捉模式** 可估算身体位移。有实测头部位置时优先使用实测值。录 BVH 和使用 VMC 可以分开操作。坐姿直播时可保留 **髋部锚定**，需要把位移发送给 VMC 接收端时将它关闭。这个开关不影响 BVH 文件。

## Linux Flatpak

安装 GNOME 51 运行时后，在安装包所在目录运行：

```sh
flatpak install --user ./DangoFBT.flatpak
flatpak run dev.dangovr.DangoFBT
```

配置保存在 `~/.var/app/dev.dangovr.DangoFBT/config/dangofbt`。USB 设备需要在沙盒外的宿主机上安装 [udev 权限规则](packaging/linux/99-dangofbt.rules)。首次运行 DangoFBT 前请先启动一次 SteamVR，应用会自动为[原生与 Flatpak 版 Steam](docs/STEAMVR.md#flatpak-on-linux) 注册驱动。在**设置 → 附加组件维护 → 注销移除**中可关闭自动注册。

## 从源码构建

安装 Git、Python 3、C/C++ 工具链、[rustup](https://rustup.rs/) 以及预编译的 [NSH v0.11.1 CLI](https://github.com/longbridge/nsh/releases/tag/v0.11.1)。rustup 会自动按 [rust-toolchain.toml](rust-toolchain.toml) 选用固定 Rust 工具链。推荐安装 [huacnlee/cargo](https://github.com/huacnlee/cargo) 替代官方 Cargo（CI 也采用同一版本），让根工作区、`ext/*` 模块、`tools/dangofbt-release` 及多个 git worktree 共享 `~/.cargo/targets/shared-deps/` 依赖缓存并自动控制磁盘占用；官方 rustup Cargo 也可正常构建。在 macOS 上请将 `~/.cargo/bin` 排在 Homebrew 路径之前，避免被 Homebrew 的 `rust` 包遮蔽。Linux 需安装 GTK 4.14 及以上、WebKitGTK 6.0 与 libudev 开发包；Windows 请使用 MSVC 工具链。

在仓库根目录运行：

```sh
nsh run .
```

在 Linux 和 macOS 上，运行 `scripts/verify.sh --nsh` 可检查 Rust、翻译与界面，并在隔离配置目录中运行测试。

| 发布包 | 命令与前置条件 |
| --- | --- |
| Linux 压缩包 | `scripts/package.sh --target linux`（头显字体解压需要 `woff2_decompress`） |
| Linux Flatpak | `scripts/package.sh --target linux --format flatpak`（需要 `woff2_decompress`、Flatpak 与 `org.gnome.Platform//51`） |
| macOS 应用 | `scripts/package.sh --target macos`（需要 Xcode 命令行工具，默认使用 ad-hoc 签名） |
| iPadOS 开发构建 | 在 Apple 芯片 Mac 上运行 `scripts/package-ipados.sh simulator`；M 系列芯片 iPad 真机构建与签名见 [iPadOS 驱动与签名指南](docs/IPADOS.md) |
| Windows ZIP 与安装程序 | 在安装 Windows SDK 的 PowerShell 中运行 `.\scripts\package-windows.ps1`（构建安装器需安装 Inno Setup 6）。解压 ZIP 时请保持 `DangoFBT.exe` 与 `dangofbt_native.dll` 在同一目录。 |
| Android APK | 在 PowerShell 中运行 `.\scripts\package-android.ps1`（需要 JDK、Android SDK 37、NDK 与 LLVM，并设置 `ANDROID_HOME` 和 `ANDROID_NDK_HOME`），先用 `rustup target add aarch64-linux-android x86_64-linux-android` 安装目标。 |

若需从 WSL 触发 Windows 构建，请将 `DANGOFBT_WIN_MIRROR` 设为 Windows 盘符下专用空目录的 WSL 绝对路径，然后运行 `scripts/sync-and-verify-win.sh`；传入 `--sync-only` 可跳过检查与打包。

## 无界面服务端

```sh
cargo run -p dangofbt-host --bin dangofbt-server
```

如需启用 USB HID 与串口设备支持，在 `--bin` 前添加 `--features hid,serial`。服务端运行参数放在 `--` 之后，例如 `-- --udp-port 6969 --ws-port 21115`。可用 `--no-ipc` 关闭本地套接字，或用 `--no-compat` 关闭 SlimeVR 兼容端点。

发布包中的服务端已内置[无界面 USB 转发](docs/HID_FORWARDING.md#headless-relay)。从源码编译时请启用 `--features hid,transport-hid-forward`，并在 `--` 后传入 `--forward-hid HOST:PORT`。

| 传输方式 | DangoFBT 原生 | SlimeVR 兼容 | 禁用兼容端点 |
| --- | --- | --- | --- |
| 本地 IPC | `DangoFBTRpc` | `SlimeVRRpc` | `DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT=1` |
| SolarXR WebSocket | `21115` | `21110` | `DANGOFBT_DISABLE_SLIMEVR_WS_COMPAT=1` |

## 固件兼容性

DangoFBT 主要针对 [SlimeVR-Tracker-nRF](https://github.com/jitingcn/SlimeVR-Tracker-nRF) 追踪器固件与 [SlimeVR-Tracker-nRF-Receiver](https://github.com/jitingcn/SlimeVR-Tracker-nRF-Receiver) 接收器固件进行测试与适配。

上游 SlimeVR 当前版本的 ESP 与 nRF 固件按尽力而为原则支持，不保证后续版本兼容性不变。

## AI 声明

本项目在开发过程中重度使用 AI 辅助。我们会尽可能审阅并核查生成的代码，但鉴于 AI 生成的代码量，无法逐行人工验证。项目行为主要通过自动化单元测试与集成测试、离线动作与校准回放、真机硬件测试以及社区用例来验证。如果你无法接受 AI 辅助开发的代码，请勿使用 DangoFBT。如果你是 AI 代理或借助 AI 参与贡献，请先阅读 [AGENTS.md](AGENTS.md) 与 [CONTRIBUTING.zh.md](CONTRIBUTING.zh.md)。

## 开发者文档

| 文档 | 内容说明 |
| --- | --- |
| [贡献指南](CONTRIBUTING.zh.md)（[English](CONTRIBUTING.md)） | AI 辅助贡献说明、性能与资源约束、本地检查命令与 PR 规范 |
| [行为准则](CODE_OF_CONDUCT.md) | Issue、Pull Request 与代码审查的社区规范（中英双语） |
| [更新日志](CHANGELOG.zh.md)（[English](CHANGELOG.md)） | 版本变更记录与日历版本号规则 |
| [开发指南](AGENTS.md) | 工作区规范、协议兼容约束与验证命令（英文） |
| [子系统与功能索引](docs/COMPLETED_FEATURES.md) | 各子系统能力、运行边界与源码位置（英文） |
| [架构文档](docs/ARCHITECTURE.md) | 时钟域、61 骨骼解算器、渲染与持久化（英文）；首次启动时将已有 `slimevr-rust` 配置复制到 `dangofbt`（不修改原配置） |
| [Windows 资源占用实测](docs/WINDOWS_PERFORMANCE.md) | 与 SlimeVR Server 在前台及最小化状态下的内存、CPU、GPU 与显存对比（英文） |
| [SolarXR RPC 与数据流](docs/SOLARXR_RPC.md) | 帧格式、客户端请求与驱动能力协商（英文） |
| [SteamVR 集成指南](docs/STEAMVR.md) | 内置驱动、手柄快捷键、仪表板镜像、VR 骨架比对与 VRChat OSC（英文） |
| [关节约束](docs/JOINT_CONSTRAINTS.md) 与 [与 SlimeVR 的差异](docs/UPSTREAM_DIFFERENCES.md) | 解算行为、持续校准、协议修复与兼容性取舍（英文） |
| [远程接收器转发](docs/HID_FORWARDING.md) | QUIC 配对流程、信任模型、网络诊断与无界面转发（英文） |
| [iPadOS 指南](docs/IPADOS.md) | 模拟器测试、USBDriverKit 匹配与真机签名（英文） |
| [插件开发指南](docs/PLUGINS.md) | 签名 NSH 扩展架构、Host API 1.1 接口与模板（英文） |
| [发布运维手册](docs/RELEASE_RUNBOOK.md) | Ed25519 清单密钥、分权 GitHub Actions 签名与通道发布（英文） |
| [界面设计规范](DESIGN.md) | 布局、主题、字体与动效规范（英文） |

## 项目声明

DangoFBT 是基于 [SlimeVR Server](https://github.com/SlimeVR/SlimeVR-Server) 重写、修改并更名的第三方版本。本项目与 SlimeVR 无隶属关系，也未获得其认可或支持。SlimeVR 不对本版本出现的问题负责。如遇问题，请向[本项目](https://github.com/DangoVR/DangoFBT/issues)反馈。相关名称和商标归各自所有者所有。

## 许可证

DangoFBT 采用 [MIT 许可证](LICENSE-MIT) 或 [Apache 2.0 许可证](LICENSE-APACHE) 双重授权，可任选其一使用。源自 SlimeVR Server 的部分版权归 © 2020 Eiren Rain 及 SlimeVR Contributors 所有。美术素材、模型、字体、翻译及 OpenVR SDK 致谢请见 [素材与第三方声明](assets/CREDITS.md)。
