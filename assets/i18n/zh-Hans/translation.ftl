# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = 正在连接到服务器
websocket-connection_lost = 与服务器的连接丢失，正在尝试重新连接...
websocket-connection_lost-desc = 看起来 { -app-name } 服务器崩溃了。检查日志并重新启动程序
startup-port-in-use = 追踪器端口被占用
startup-port-busy = 请先关闭占用此端口的程序，再重试。
startup-slimevr-running = SlimeVR Server 正在使用此端口。关闭后，SlimeVR 的追踪会中断。
startup-close-slimevr = 关闭 SlimeVR Server 并重试
startup-closing-slimevr = 正在关闭 SlimeVR Server…
startup-close-slimevr-failed = 无法关闭 SlimeVR Server，请手动退出后重试。
websocket-timedout = 无法连接到服务器
websocket-timedout-desc = 看起来 { -app-name } 服务器崩溃或超时了。检查日志并重新启动程序
websocket-report-question = 发送错误报告以帮助我们修复此问题。
websocket-report-send = 发送报告
websocket-report-sent = 报告已发送，谢谢！
websocket-error-close = 退出 { -app-name }
websocket-error-logs = 打开日志文件夹

## Update notification
version_update-title = 新版本可用：{ $version }
version_update-description = 点击“{ version_update-update }”将为您下载 { -app-name } 安装程序。
version_update-update = 更新
version_update-close = 关闭

## Tips
tips-find_tracker = 不确定哪个追踪器是哪个？在现实中摇动一个追踪器，对应的那个将在屏幕上高亮显示。
tips-do_not_move_heels = 确保你的脚跟在录制的时候不会发生移动!
tips-file_select = 拖放文档或 <u>浏览文档</u> 以使用
tips-failed_webgl = WebGL初始化失败

## Units
unit-meter = 米
unit-foot = 英尺
unit-inch = 英寸
unit-cm = 厘米

## Dropdown
dropdown_select-all = 全选
dropdown_unselect-all = 取消全选

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = 显示密码
input-password-hide = 隐藏密码

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = 清除文件
file_input-clear_folder = 清除文件夹

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = 打开使用文档
titlebar-search = 搜索
titlebar-settings = 打开设置
titlebar-update = 下载更新
titlebar-minimize = 最小化
titlebar-maximize = 最大化
titlebar-close = 关闭
titlebar-profiles = 配置档案
titlebar-profiles-tooltip = 切换设置档案与用户档案
titlebar-profiles-settings = 设置
titlebar-profiles-user = 用户
titlebar-profiles-manage = 管理配置档案

## Body parts
body_part-NONE = 未分配
body_part-HEAD = 头部
body_part-NECK = 颈部
body_part-RIGHT_SHOULDER = 右肩
body_part-RIGHT_UPPER_ARM = 右大臂
body_part-RIGHT_LOWER_ARM = 右小臂
body_part-RIGHT_HAND = 右手
body_part-RIGHT_UPPER_LEG = 右大腿
body_part-RIGHT_LOWER_LEG = 右小腿
body_part-RIGHT_FOOT = 右脚
body_part-UPPER_CHEST = 上胸
body_part-LOWER_CHEST = 下胸
body_part-UPPER_WAIST = 上腰
body_part-LOWER_WAIST = 下腰
body_part-HIP = 髋部
body_part-LEFT_SHOULDER = 左肩
body_part-LEFT_UPPER_ARM = 左大臂
body_part-LEFT_LOWER_ARM = 左小臂
body_part-LEFT_HAND = 左手
body_part-LEFT_UPPER_LEG = 左大腿
body_part-LEFT_LOWER_LEG = 左小腿
body_part-LEFT_FOOT = 左脚
body_part-LEFT_THUMB_METACARPAL = 左拇指掌骨
body_part-LEFT_THUMB_PROXIMAL = 左拇指近端
body_part-LEFT_THUMB_DISTAL = 左拇指远端
body_part-LEFT_INDEX_PROXIMAL = 左食指近端
body_part-LEFT_INDEX_INTERMEDIATE = 左食指中端
body_part-LEFT_INDEX_DISTAL = 左食指远端
body_part-LEFT_MIDDLE_PROXIMAL = 左中指近端
body_part-LEFT_MIDDLE_INTERMEDIATE = 左中指中端
body_part-LEFT_MIDDLE_DISTAL = 左中指远端
body_part-LEFT_RING_PROXIMAL = 左环指近端
body_part-LEFT_RING_INTERMEDIATE = 左环指中端
body_part-LEFT_RING_DISTAL = 左环指远端
body_part-LEFT_LITTLE_PROXIMAL = 左小指近端
body_part-LEFT_LITTLE_INTERMEDIATE = 左小指中端
body_part-LEFT_LITTLE_DISTAL = 左小指远端
body_part-RIGHT_THUMB_METACARPAL = 右拇指掌骨
body_part-RIGHT_THUMB_PROXIMAL = 右拇指近端
body_part-RIGHT_THUMB_DISTAL = 右拇指远端
body_part-RIGHT_INDEX_PROXIMAL = 右食指近端
body_part-RIGHT_INDEX_INTERMEDIATE = 右食指中端
body_part-RIGHT_INDEX_DISTAL = 右食指远端
body_part-RIGHT_MIDDLE_PROXIMAL = 右中指近端
body_part-RIGHT_MIDDLE_INTERMEDIATE = 右中指中端
body_part-RIGHT_MIDDLE_DISTAL = 右中指远端
body_part-RIGHT_RING_PROXIMAL = 右环指近端
body_part-RIGHT_RING_INTERMEDIATE = 右环指中端
body_part-RIGHT_RING_DISTAL = 右环指远端
body_part-RIGHT_LITTLE_PROXIMAL = 右小指近端
body_part-RIGHT_LITTLE_INTERMEDIATE = 右小指中端
body_part-RIGHT_LITTLE_DISTAL = 右小指远端
body_part-LEFT_BIG_TOE = 左大脚趾
body_part-LEFT_INDEX_TOE = 左二脚趾
body_part-LEFT_MIDDLE_TOE = 左中脚趾
body_part-LEFT_RING_TOE = 左四脚趾
body_part-LEFT_LITTLE_TOE = 左小脚趾
body_part-RIGHT_TOES = 右脚趾
body_part-RIGHT_BIG_TOE = 右大脚趾
body_part-RIGHT_INDEX_TOE = 右二脚趾
body_part-RIGHT_MIDDLE_TOE = 右中脚趾
body_part-RIGHT_RING_TOE = 右四脚趾
body_part-RIGHT_LITTLE_TOE = 右小脚趾

## Proportions
skeleton_bone-NONE = 无
skeleton_bone-NECK = 颈部长度
skeleton_bone-NECK-desc = 从头部中心到脖子根部的距离。
    调节时，上下点头或左右倾斜头部，并修改此参数，
    使头部移动时其他追踪器位置保持不变。
skeleton_bone-torso_group = 躯干长度
skeleton_bone-torso_group-desc = 从脖子根部到臀部的距离。
    调节时，直立并修改此参数，使虚拟臀部与真实的臀部对齐。
skeleton_bone-UPPER_CHEST = 上胸长度
skeleton_bone-UPPER_CHEST-desc = 从脖子根部到胸部中部的距离。
    调节时，请先正确设置“{ skeleton_bone-torso_group }”，然后在各种姿势下（坐下、弯腰、躺下等）
    微调此参数，直到虚拟脊柱与您的真实脊柱贴合。
skeleton_bone-LOWER_CHEST = 下胸长度
skeleton_bone-LOWER_CHEST-desc = 从胸部中部到脊柱中部的距离。
    调节时，请先正确设置“{ skeleton_bone-torso_group }”，然后在各种姿势下（坐下、弯腰、躺下等）
    微调此参数，直到虚拟脊柱与您的真实脊柱贴合。
skeleton_bone-UPPER_WAIST = 上腰长度
skeleton_bone-UPPER_WAIST-desc = 从脊柱中部到肚脐略上方位置的距离。
    调节时，请先正确设置“{ skeleton_bone-torso_group }”，然后在各种姿势下（坐下、弯腰、躺下等）
    微调此参数，直到虚拟脊柱与您的真实脊柱贴合。
skeleton_bone-LOWER_WAIST = 下腰长度
skeleton_bone-LOWER_WAIST-desc = 从肚脐略上方到肚脐略下方的距离。
    调节时，请先正确设置“{ skeleton_bone-torso_group }”，然后在各种姿势下（坐下、弯腰、躺下等）
    微调此参数，直到虚拟脊柱与您的真实脊柱贴合。
skeleton_bone-HIP = 髋部长度
skeleton_bone-HIP-desc = 从肚脐略下方到髋部的距离。
    调节时，请先正确设置“{ skeleton_bone-torso_group }”，然后在各种姿势下（坐下、弯腰、躺下等）
    微调此参数，直到虚拟脊柱与您的真实脊柱贴合。
skeleton_bone-HIPS_WIDTH = 髋部宽度
skeleton_bone-HIPS_WIDTH-desc = 两腿根部之间的距离。
    调节时，先在站直时进行一次完全重置，再修改此参数，
    使虚拟腿部与真实的腿部位置在水平方向上对齐。
skeleton_bone-leg_group = 腿部长度
skeleton_bone-leg_group-desc = 从髋部到脚部的距离。
    调节时，请先正确设置“{ skeleton_bone-torso_group }”，然后修改此参数，
    直到虚拟脚部与您的真实脚部处于同一高度。
skeleton_bone-UPPER_LEG = 大腿长度
skeleton_bone-UPPER_LEG-desc = 从髋部到膝盖的距离。
    调节时，请先正确设置“{ skeleton_bone-leg_group }”，然后修改此参数，
    直到虚拟膝盖与您的真实膝盖处于同一高度。
skeleton_bone-LOWER_LEG = 小腿长度
skeleton_bone-LOWER_LEG-desc = 从膝盖到脚踝的距离。
    调节时，请先正确设置“{ skeleton_bone-leg_group }”，然后修改此参数，
    直到虚拟膝盖与您的真实膝盖处于同一高度。
skeleton_bone-FOOT_DISTANCE = 脚踝高度
skeleton_bone-FOOT_DISTANCE-desc = 赤脚平站，从地面垂直量到踝关节中心。可以取内外踝两处凸骨中心的平均高度，不要量到追踪器。
skeleton_bone-FOOT_LENGTH = 脚部长度
skeleton_bone-FOOT_LENGTH-desc = 从脚踝到脚趾的距离。
    调节时，踮起脚尖并修改此参数，
    使虚拟脚部位置与真实脚部位置对齐。
skeleton_bone-FOOT_SHIFT = 脚部偏移
skeleton_bone-FOOT_SHIFT-desc = 从膝盖到脚踝的水平距离。
    用于调整脚部锚点位置以适配不同的虚拟形象骨架。
    调节时，在游戏中校准后将脚尖向下压。如果腿跟着下移，则调大此值；
    如果腿向上抬，则调小此值。更改后请务必重新校准。
skeleton_bone-SHOULDERS_DISTANCE = 肩膀距离
skeleton_bone-SHOULDERS_DISTANCE-desc = 从脖子根部到肩膀的垂直距离。
    调节时，先将“{ skeleton_bone-UPPER_ARM }”设为 0，然后修改此参数，
    直到虚拟手肘追踪器在垂直方向上与真实肩膀对齐。
skeleton_bone-SHOULDERS_WIDTH = 肩膀宽度
skeleton_bone-SHOULDERS_WIDTH-desc = 双肩之间的水平距离。
    调节时，先将“{ skeleton_bone-UPPER_ARM }”设为 0，然后修改此参数，
    直到虚拟手肘追踪器在水平方向上与真实肩膀对齐。
skeleton_bone-arm_group = 手臂长度
skeleton_bone-arm_group-desc = 从肩膀到手腕的距离。
    调节时，请先正确设置“{ skeleton_bone-SHOULDERS_DISTANCE }”，并将“{ skeleton_bone-HAND }”设为 0，
    然后修改此参数，直到虚拟手部追踪器与真实手腕对齐。
skeleton_bone-UPPER_ARM = 上臂长度
skeleton_bone-UPPER_ARM-desc = 从肩膀到手肘的距离。
    调节时，请先正确设置“{ skeleton_bone-arm_group }”，然后修改此参数，
    直到虚拟手肘追踪器与真实手肘对齐。
skeleton_bone-LOWER_ARM = 前臂距离
skeleton_bone-LOWER_ARM-desc = 从手肘到手腕的距离。
    调节时，请先正确设置“{ skeleton_bone-arm_group }”，然后修改此参数，
    直到虚拟手肘追踪器与真实手肘对齐。
skeleton_bone-HAND = 手部长度
skeleton_bone-HAND-desc = 从手腕到指关节的距离。
    调节时，请先正确设置“{ skeleton_bone-arm_group }”，然后修改此参数，
    直到虚拟手部追踪器在垂直方向上与真实指关节对齐。

## Tracker reset buttons
reset-reset_all = 重置身体比例
reset-reset_all_warning-reset = 重置身体比例
reset-reset_all_warning-cancel = 取消
reset-full = 完整重置
reset-mounting = 重置佩戴
reset-mounting-feet = 重置脚部佩戴
reset-mounting-toes = 脚趾校准
reset-mounting-fingers = 重置手指佩戴
reset-yaw = 重置航向轴
reset-error-mounting-need_full_reset = 佩戴校准前需要先执行完整重置
reset-error-yaw-need_full_reset = 航向轴重置前需要先执行完整重置
reset-error-need_positional_head = 跨步校准需要 VR 头显或支持空间定位的追踪器
reset-error-no_trackers = 没有可用的追踪器
reset-error-no_feet_tracker = 未分配或没有可用的脚部追踪器

## Navigation bar
navbar-home = 主界面
navbar-devices = 设备管理
navbar-body_proportions = 身体比例
navbar-trackers_assign = 追踪器分配
navbar-mounting = 佩戴校准
navbar-onboarding = 向导
navbar-recordings = 录制与回放
navbar-settings = 设置
navbar-connect_trackers = 连接追踪器

## Biovision hierarchy recording
bvh-start_recording = 录制 BVH 文件
bvh-stop_recording = 保存 BVH 记录
bvh-recording = 录制中...
bvh-open_error = 无法打开 BVH 文件。请检查保存路径和写入权限。
bvh-save_title = 保存 BVH 记录

## Motion recording and playback
motion-title = 动作录制与回放
motion-record = 开始录制
motion-open = 打开录制文件
motion-recent = 最近录制
motion-forget = 从最近录制中移除 { $name }
motion-open-folder = 打开所在文件夹
motion-folder-error = 无法打开所在文件夹。
motion-open-error = 无法打开 { $name }。
motion-record-description = 记录追踪数据、设置变更和校准操作。
motion-open-description = 回放 .dangofbt_rec 文件，定位操作并检查动作。
motion-starting = 正在开始录制…
motion-recording = 录制中 · { $time }
motion-saving = 正在保存录制文件…
motion-saved = 录制已保存 · { $time }
motion-error = 录制失败 · { $time }
motion-background = 切换到其他页面后会继续录制。可在顶部栏停止并保存。
motion-stop = 停止并保存
motion-hide = 返回追踪
motion-review = 回放录制
motion-info = 追踪器：{ $count } · { $build } · { $platform }
motion-back = 关闭录制文件
motion-incomplete = 录制中断，只能回放已恢复的部分。
motion-offline = 离线回放
motion-comparison = 录制时的版本或平台与当前环境不同，重算结果可能略有差异。
motion-timeline = 回放进度
motion-prev = 上一帧
motion-next = 下一帧
motion-play = 播放
motion-pause = 暂停
motion-rewind = 快退 { $seconds } 秒
motion-forward = 快进 { $seconds } 秒
motion-speed = 倍速
motion-events = 事件
motion-inspect = 诊断
motion-excerpt = 截取片段
motion-no-events = 此录制中没有事件。
motion-in = 设为起点
motion-out = 设为终点
motion-export = 片段另存为…
motion-exported = 片段已保存。

## Tracking pause
tracking-unpaused = 暂停追踪
tracking-paused = 解除暂停追踪

## Widget: Developer settings
widget-developer_mode = 开发者选项
widget-developer_mode-high_contrast = 高对比度
widget-developer_mode-precise_rotation = 显示精确旋转
widget-developer_mode-fast_data_feed = 快速数据更新
widget-developer_mode-raw_slime_rotation = 显示原始旋转

## Widget: IMU Visualizer
widget-imu_visualizer = 旋转
widget-imu_visualizer-preview = 预览
widget-imu_visualizer-hide = 隐藏
widget-imu_visualizer-rotation_raw = 原始旋转
widget-imu_visualizer-rotation_preview = 预览
widget-imu_visualizer-acceleration = 加速度
widget-imu_visualizer-position = 位置
widget-imu_visualizer-continuous_calibration = 持续校准

## Tracker status
tracker-status-none = 无状态
tracker-status-busy = 繁忙
tracker-status-error = 错误
tracker-status-disconnected = 断开连接
tracker-status-occluded = 被遮挡
tracker-status-ok = 已连接
tracker-status-timed_out = 连接超时
tracker-status-sleeping = 休眠中

## Tracker status columns
tracker-table-column-name = 名字
tracker-table-column-type = 类型
tracker-table-column-battery = 电量
tracker-table-column-ping = 延迟
tracker-table-column-tps = TPS
tracker-table-column-temperature = 温度 °C
tracker-table-column-linear-acceleration = 加速度 X/Y/Z
tracker-table-column-rotation = 旋转 X/Y/Z
tracker-table-column-position = 位置 X/Y/Z
tracker-table-column-continuous_calibration = 持续校准
tracker-table-column-url = 地址
tracker-table-column-pairing_id = 配对序号

## Tracker rotation
tracker-rotation-front = 前
tracker-rotation-front_left = 左前
tracker-rotation-front_right = 右前
tracker-rotation-left = 左
tracker-rotation-right = 右
tracker-rotation-back = 后
tracker-rotation-back_left = 左后
tracker-rotation-back_right = 右后
tracker-rotation-custom = 自定义
tracker-rotation-mounting_reset = （使用佩戴校准方向）
tracker-mounting-angle = 佩戴角
tracker-mounting-angle-value = 佩戴角 { $angle }
tracker-mounting-angle-reference = 后方 0° · 左侧 +90° · 右侧 −90° · 前方 ±180°
tracker-heading-correction = 航向修正
preview-tracker-mounts = 黄色朝外，青色指向设备顶部。位置仅作示意。

## Tracker information
tracker-infos-manufacturer = 制造商
tracker-infos-display_name = 显示名称
tracker-infos-custom_name = 自定义名称
tracker-infos-url = 追踪器地址
tracker-infos-hardware_identifier = 硬件ID
tracker-infos-mac_address = MAC 地址
tracker-infos-imu = IMU型号
tracker-infos-board_type = 主板型号
tracker-infos-network_version = 协议版本
tracker-infos-pairing_id = 配对序号
tracker-infos-magnetometer = 磁力计
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] 已禁用
    [ENABLED] 已启用
    *[NOT_SUPPORTED] 不支持
    }
tracker-infos-packet_loss = 丢包
tracker-infos-packets_lost = 包丢失
tracker-infos-packets_received = 包已接收

## Tracker settings
tracker-settings-back = 返回追踪器列表
tracker-settings-title = 追踪器设置
tracker-settings-assignment_section = 分配追踪器
tracker-settings-assignment_section-description = 该追踪器要被分配到身体的哪个部位？
tracker-settings-mounting_section = 佩戴位置
tracker-settings-mounting_section-description = 该追踪器被佩戴在哪里？
tracker-settings-mounting_section-edit = 编辑佩戴
tracker-settings-use_mag = 允许使用这个追踪器的磁力计

# Multiline!
tracker-settings-use_mag-description = 当允许使用磁力计时，此追踪器是否应启用磁力计以减轻漂移？<b>切换此选项时请勿关闭追踪器电源！</b>

    您需要先允许使用磁力计，<magSetting>点击此处前往设置</magSetting>。
tracker-settings-use_mag-label = 允许使用这个追踪器的磁力计

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = 骨骼偏移
tracker-settings-bone_offset_section-description = 骨骼相对于此追踪器的偏移量（单位：米）。
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = 追踪器名称
tracker-settings-name_section-description = 给它起一个可爱的名字吧=w=~
tracker-settings-name_section-placeholder = CC 封印着漆黑之力的漆黑左臂
tracker-settings-name_section-label = 追踪器名称
tracker-settings-name_section-save_error = 无法保存追踪器名称。
tracker-settings-forget = 忘记追踪器
tracker-settings-forget-description = 断开此追踪器连接并将其从 { -app-name } 中移除，同时清除其已保存的设置（身体部位、佩戴方向、名称）。如果追踪器仍处于开机状态，它将重新出现在主页的新追踪器列表中供您再次添加。
tracker-settings-forget-label = 忘记追踪器
tracker-settings-forget-modal-title = 忘记此追踪器？
tracker-settings-forget-modal-cancel = 取消
tracker-settings-forget-modal-confirm = 忘记追踪器
tracker-settings-imu_graphs-title = 实时追踪器数据
tracker-settings-imu_graphs-raw_accel = 原始加速度
tracker-settings-imu_graphs-linear_accel = 线性加速度
tracker-settings-imu_graphs-raw_rotation = 原始旋转
tracker-settings-imu_graphs-rotation = 旋转
tracker-settings-imu_graphs-live-pause = 暂停实时刷新
tracker-settings-imu_graphs-live-resume = 恢复实时刷新
tracker-settings-update-unavailable-v2 = 未找到可用版本
tracker-settings-update-incompatible = 电路板不兼容，无法升级。
tracker-settings-update-low-battery = 无法更新。当前电池电量低于 50%
tracker-settings-update-up_to_date = 已是最新
tracker-settings-update-blocked = 暂无可用更新；没有其他可用版本。
tracker-settings-update = 立即更新
tracker-settings-update-title = 固件版本
tracker-settings-current-version = 当前版本
tracker-settings-latest-version = 最新版本
tracker-settings-build-date = 构建日期
tracker-settings-bootloader = 引导程序
device-firmware-target = 目标板
device-firmware-size = 固件大小
device-firmware-ota = OTA 协议版本
device-firmware-flash-base = 闪存基址
device-firmware-refresh = 刷新固件信息
device-firmware-pending = 正在刷新…
device-firmware-success = 信息已刷新
device-firmware-failed = 刷新失败

## Dongle settings
dongle-infos-model = 型号
dongle-infos-hardware_revision = 硬件版本
dongle-status-connected = 已连接
dongle-status-disconnected = 断开连接
dongle-detail-open_serial_console = 设备控制台 ({ $port })
dongle-settings-back = 返回追踪器列表
dongle-settings-title = 接收器设置
dongle-settings-name_section = 接收器名称
dongle-settings-name_section-description = 给它起个可爱的昵称吧 :3
dongle-settings-name_section-placeholder = 我的 USB 接收器
dongle-settings-update = 立即更新
dongle-settings-update-title = 固件版本
dongle-settings-paired_trackers = 已配对追踪器
dongle-settings-paired_trackers-empty = 此接收器尚未配对任何追踪器。
dongle-settings-pair = 配对追踪器
dongle-settings-forget_tracker = 忘记
dongle-settings-forget_tracker_aria = 移除 { $name }
dongle-settings-telemetry-title = 实时遥测
dongle-settings-telemetry-select_trackers = 选择追踪器
dongle-settings-telemetry-select_trackers-summary = 已选 { $count } / { $total } 个追踪器
dongle-settings-telemetry-show_min_max = 最大/最小值
dongle-settings-telemetry-chart_rssi = 信号强度 (RSSI) · dBm
dongle-settings-telemetry-chart_loss = 丢包率 · %
dongle-settings-telemetry-chart_gaps = 丢包间隔事件 · 相对 TPS 的数据包间隔
dongle-settings-telemetry-footnote = 丢包间隔事件标记了相对于追踪器 TPS 速率出现数据包延迟的时段。颜色越深、宽度越宽表示中断持续时间越长。

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = 暂停实时刷新
dongle-settings-telemetry-live-resume = 恢复实时刷新

## Tracker part card info
tracker-part_card-unassigned = 未分配

## Body assignment menu
body_assignment_menu = 你想将此追踪器戴在哪里？
body_assignment_menu-description = 选择要将此追踪器分配到的位置，或者你也可以选择一次管理所有追踪器，而不是逐个管理。
body_assignment_menu-manage_trackers = 管理所有追踪器

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>警告：</b> 颈部追踪器在调整得过紧时有致命风险
    绑带可能会阻断你头部的血液循环！
tracker_selection_menu-neck_warning-done = 我已知晓风险
tracker_selection_menu-neck_warning-cancel = 取消

## Mounting menu
mounting_selection_menu = 你想将此追踪器戴在哪里？
mounting_selection_menu-close = 关闭

## Sidebar settings
settings-advanced_section = 高级设置
settings-sidebar-profiles = 配置档案
settings-profiles-settings = 设置档案
settings-profiles-settings-description = 保存追踪器、输出、重置、快捷键及其他设置。切换后立即生效。
settings-profiles-user = 用户档案
settings-profiles-user-description = 保存佩戴者的身高和身体比例。
settings-profiles-new_settings = 新建档案
settings-profiles-new_user = 新建档案
settings-profiles-default_name = 档案 { $n }
settings-profiles-start_from = 基于以下内容创建
settings-profiles-start_from-defaults = 默认设置
settings-profiles-start_from-copy = { $name } 的副本
settings-profiles-name = 档案名称
settings-profiles-create = 创建
settings-profiles-save = 保存
settings-profiles-cancel = 取消
settings-profiles-rename = 重命名
settings-profiles-duplicate = 复制
settings-profiles-delete = 删除
settings-profiles-delete-active = 请先选择其他档案，再删除此档案
settings-profiles-delete_action = 删除
settings-profiles-delete_confirm = 删除“{ $name }”？此操作无法撤销。
settings-profiles-copy_name = { $name } 副本
settings-profiles-error-invalid_kind = 缺少档案类型。
settings-profiles-error-invalid_name = 名称只能包含字母、数字、空格、- 和 _，且不超过 64 个字符。
settings-profiles-error-already_exists = 已有同名档案。
settings-profiles-error-not_found = 此档案已不存在。
settings-profiles-error-is_active = 无法删除当前正在使用的档案，请先切换到其他档案。
settings-sidebar-search = 搜索设置和页面
settings-sidebar-search-empty = 没有匹配的结果
settings-sidebar-search-hint = 输入关键词以搜索所有设置与页面
settings-sidebar-search-navigate = 导航
settings-sidebar-search-open = 打开
settings-sidebar-search-close = 关闭
settings-search-section-page = 页面
settings-search-manual_proportions = 手动身体比例
settings-sidebar-general = 通用设置
settings-sidebar-outputs = 输出
settings-sidebar-routing = 骨骼路由
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = 重置
settings-sidebar-continuous_calibration = 持续校准
settings-sidebar-tracking = 追踪
settings-sidebar-trackers = 追踪器
settings-sidebar-interface = 交互界面
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = 动捕与 VMC
settings-sidebar-utils = 工具
settings-sidebar-serial = 设备控制台
settings-sidebar-logs = 日志
settings-sidebar-appearance = 外观
settings-sidebar-home = 主界面
settings-sidebar-checklist = 追踪检查清单
settings-sidebar-behavior = 行为
settings-sidebar-firmware-tool = DIY固件工具
settings-sidebar-vrc_warnings = VRChat设置警告
settings-sidebar-advanced = 高级选项

## Bone routing settings
settings-routing = 骨骼路由
settings-routing-description = 选择每个输出端要发送的骨骼。
    SteamVR / Monado、VRChat OSC 和 VMC 可以各自发送不同的身体部位组合。
settings-routing-mode = 路由模式
settings-routing-automatic-label = 自动路由
settings-routing-automatic-description = 自动为每个骨骼选择输出，避免重复发送。关闭后可手动选择输出。
settings-routing-bone = 骨骼
settings-routing-cell-required = 此输出需要该骨骼
settings-routing-cell-unavailable = 此平台不支持该输出
settings-routing-cell-duplicate = 该骨骼已路由到多个输出端，可能导致应用中出现重复的追踪器
settings-routing-duplicate-warning = { $bones } 已路由到多个输出端（{ $outputs }），这可能导致应用中出现重复的追踪器。
settings-routing-outputs = 输出端
settings-routing-bones = 骨骼输出
settings-routing-bones-description = 关闭自动路由后，可以为各输出选择骨骼。
settings-routing-legend-sent = 已发送
settings-routing-legend-not_sent = 支持但未发送
settings-routing-legend-unsupported = 不支持
settings-routing-legend-editable = 可切换
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = 已路由 { $routed } / { $accepts } 根骨骼
settings-routing-output-badge-sending = 发送中
settings-routing-output-sending-description = 已连接并正在接收骨骼数据。
settings-routing-output-badge-stopped = 未运行
settings-routing-output-stopped-description = SteamVR 或 Monado 驱动未连接。
settings-routing-output-badge-idle = 空闲
settings-routing-output-idle-description = 已启用，但尚未发现远程目标。
settings-routing-output-badge-off = 关
settings-routing-output-off-description = 已在对应设置中禁用。
settings-routing-output-badge-empty = 未路由骨骼
settings-routing-output-empty-description = 已启用，但没有向其路由任何骨骼。
settings-routing-output-badge-unavailable = 不可用
settings-routing-output-unavailable-description = 此平台不支持该输出。
settings-routing-group-spine = 躯干
settings-routing-group-legs = 腿部
settings-routing-group-arms = 手臂
settings-routing-group-fingers = 手指
settings-routing-row-left_fingers = 左手手指
settings-routing-row-right_fingers = 右手手指
settings-routing-group-toes = 脚趾
settings-routing-row-left_toes = 左脚脚趾
settings-routing-row-right_toes = 右脚脚趾
settings-routing-hands-warning = 连接兼容手柄时，{ -app-name } 提供已追踪的手指关节数据。未连接手柄时，SteamVR 会改用虚拟手。
settings-routing-hands-question = 要将这只手的数据发送到 SteamVR 吗？
settings-routing-hands-warning-cancel = 取消
settings-routing-hands-warning-done = 路由手部
settings-routing-skeletal_hands = 将这只手的数据发送到 SteamVR 以追踪手指。兼容手柄仍可正常操作，并为未追踪的关节提供数据。
settings-routing-legs-foot_merge_note = 对于虚拟追踪器输出，每条腿的小腿和脚部追踪器会融合为一个脚部追踪器输出，因此输出的虚拟追踪器数量可能少于实际佩戴数量。VMC 仍会分别输出小腿和脚部骨骼。
settings-routing-virtual_hand_suppressed-note = 手柄追踪回退时，手指追踪仍可用。手柄断开后，需要同侧的手腕 IMU 和至少一个手指传感器才能启用虚拟手。

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = 适用于 SteamVR 和 Monado 的 SlimeVR 驱动设置。
settings-driver-output_group = 输出
settings-driver-data_group = 发送的数据
settings-driver-enable = 启用
settings-driver-enable-description = 通过 SlimeVR 驱动向 SteamVR 或 Monado 发送并接收追踪器数据。关闭后，它们将完全无法连接到 { -app-name }。
settings-driver-status-title = 状态
settings-driver-status-connection = 驱动连接
settings-driver-status-badge-connected = 已连接
settings-driver-status-badge-waiting = 等待连接
settings-driver-status-badge-disabled = 关
settings-driver-status-badge-unavailable = 不可用
settings-driver-status-badge-not_sending = 未发送
settings-driver-status-connection-connected = 驱动已连接并正在接收追踪器数据。
settings-driver-status-connection-input_only = 虚拟追踪器输出已关闭，头显和手柄输入仍可用。
settings-driver-status-connection-no_trackers = 驱动已连接，但当前未输出任何虚拟追踪器。
settings-driver-status-connection-waiting = 正在等待 SteamVR 或 Monado 通过 SlimeVR 驱动连接。
settings-driver-status-connection-disabled = 已关闭，因此无法建立连接。
settings-driver-status-connection-unavailable = 此平台不支持该输出。
settings-driver-status-trackers = 输出追踪器
settings-driver-status-trackers-count = { $count } 个虚拟追踪器
settings-driver-status-trackers-off = 已关闭向 SteamVR 发送追踪器，头显和手柄输入仍可用。
settings-driver-status-trackers-empty-auto = 当前没有可自动输出的虚拟追踪器，请检查追踪器部位分配和“骨骼路由”。
settings-driver-status-trackers-empty-manual = 当前没有可输出的虚拟追踪器，请检查“骨骼路由”中的已选骨骼和手部追踪设置。
settings-driver-foot_merge_note = 每条腿的小腿和脚部追踪器会融合为一个脚部追踪器输出，因此 SteamVR / Monado 中显示的追踪器数量可能少于实际佩戴数量。
settings-driver-bones = 发送的骨骼
settings-driver-bones-description = 此输出发送哪些骨骼可在“骨骼路由”中配置。
settings-driver-bones-link = 打开骨骼路由
settings-driver-velocity = 发送速度数据
settings-driver-velocity-description = 向驱动发送线速度和角速度数据，以支持 SteamVR / Monado 姿态预测并兼容需要速度数据的应用。
settings-driver-keep_output_on_exit = 退出时保持 SteamVR 追踪器输出
settings-driver-keep_output_on_exit-description = 退出或升级重启应用时，在 SteamVR 中保持虚拟追踪器连接与最后姿态，避免游戏内追踪器断开重置。仅对内置的 { -app-name } OpenVR 驱动生效。
settings-driver-controller_fallback-group = 手柄追踪回退
settings-driver-controller_fallback-description = 当手柄光学追踪丢失或偏离时，使用已校准的手臂与手部 IMU 追踪器接管 SteamVR 手柄姿态。需要内置的 { -app-name } OpenVR 驱动。
settings-driver-controller_fallback-beta_badge = 测试版
settings-driver-controller_fallback-beta_notice = 该功能目前仍处于测试阶段，尚未完整验证实际可用性。如出现手柄姿态异常，请关闭此开关。
settings-driver-controller_fallback-enable = 启用手柄追踪回退
settings-driver-controller_fallback-enable-description = 每只手需配备已校准的大臂、小臂与手部 IMU 追踪器及 6DoF 头显。握持已追踪的手柄执行一次完全重置即可配对刚体偏置。
settings-driver-controller_fallback-deadzone = 位置偏离死区
settings-driver-controller_fallback-deadzone-description = IMU 估算手部位置与手柄位置偏离超过该距离阈值时触发回退接管。
settings-driver-controller_fallback-interpolation = 平滑交接过渡
settings-driver-controller_fallback-interpolation-description = 在插值范围内进入或退出回退接管时，对位置和旋转进行平滑混合过渡。
settings-driver-controller_fallback-interpolation_range = 插值生效范围
settings-driver-controller_fallback-interpolation_range-description = 允许平滑交接的最大位置距离；超出该距离时直接切换。
steamvr-fingers-reconnect-left = 请关闭左手柄再重新开启，以启用手指追踪。
steamvr-fingers-reconnect-right = 请关闭右手柄再重新开启，以启用手指追踪。
steamvr-fingers-reconnect-both = 请关闭左右手柄再重新开启，以启用手指追踪。
settings-driver-controller_fallback-left_hand = 左手柄
settings-driver-controller_fallback-right_hand = 右手柄
settings-driver-controller_fallback-virtual_hand_suppressed = 已暂停虚拟手腕追踪器，避免重复输出。手指追踪仍可用。
settings-driver-controller_fallback-hook-peer_unsupported = 当前连接的驱动不支持手柄追踪回退扩展，请切换为内置的 { -app-name } OpenVR 驱动。
settings-driver-controller_fallback-hook-runtime_unsupported = 当前平台架构不支持手柄姿态拦截钩子。
settings-driver-controller_fallback-hook-install_failed = 无法在当前 SteamVR 会话中安装手柄姿态钩子。
settings-driver-controller_fallback-state-unavailable = 不可用
settings-driver-controller_fallback-state-checking = 自检中
settings-driver-controller_fallback-state-needs_full_reset = 需要完全重置
settings-driver-controller_fallback-state-pairing = 配对中
settings-driver-controller_fallback-state-armed = 待命监控
settings-driver-controller_fallback-state-overriding = 回退接管中
settings-driver-controller_fallback-state-recovering = 恢复交接中
settings-driver-controller_fallback-state-suspended = 已暂停
settings-driver-controller_fallback-state_desc-unavailable = 该手部当前未启用手柄回退。
settings-driver-controller_fallback-state_desc-checking = 正在校验手柄坐标系与 SteamVR 原始姿态的一致性。
settings-driver-controller_fallback-state_desc-needs_full_reset = 请握持已追踪的手柄执行一次完全重置，以标定手柄相对手部的偏置。
settings-driver-controller_fallback-state_desc-pairing = 请保持手部短暂稳定，以锁定手柄刚体偏置。
settings-driver-controller_fallback-state_desc-armed = 正在监控手柄原生追踪状态，丢失时将自动接管。
settings-driver-controller_fallback-state_desc-overriding = 正在使用手臂与手部 IMU 驱动手柄姿态。
settings-driver-controller_fallback-state_desc-recovering = 原生追踪已恢复，正在平滑交接回原生手柄姿态。
settings-driver-controller_fallback-state_desc-suspended = 追踪已暂停或 IMU 数据过期，已暂时挂起。
settings-driver-controller_fallback-availability-missing_hand_imu = 请为该手部分配物理手部 IMU 追踪器。
settings-driver-controller_fallback-availability-missing_arm_imu = 请为该侧分配物理大臂与小臂 IMU 追踪器。
settings-driver-controller_fallback-availability-needs_imu_calibration = 请先执行一次完全重置以校准手臂与手部 IMU。
settings-driver-controller_fallback-availability-source_unavailable = 该侧部分手臂或手部 IMU 离线或不可用。
settings-driver-controller_fallback-availability-no_positional_head = 正在等待有效的 6DoF 头显位置数据。
settings-driver-controller_fallback-availability-depends_on_controller = 手臂链依赖 SteamVR 手柄输入，请改用物理 IMU 以避免反馈环路。
settings-driver-controller_fallback-availability-paused = 当前已暂停追踪。
settings-driver-controller_fallback-availability-reset_in_progress = 正在执行重置。
settings-driver-controller_fallback-reason-tracking_lost = 原生手柄追踪丢失，已切换为 IMU 接管。
settings-driver-controller_fallback-reason-stalled = 原生手柄姿态流停滞，已切换为 IMU 接管。
settings-driver-controller_fallback-reason-diverged = 手柄位置偏离超过死区，已切换为 IMU 接管。
settings-driver-controller_fallback-reason-awaiting_native_motion = 请在追踪视野内轻微移动手柄以确认光学追踪恢复。
settings-driver-controller_fallback-reason-native_model_disagreement = 原生手柄仍在平滑移动但与 IMU 姿态差异较大，建议执行完全重置重新校准。
settings-driver-controller_fallback-reason-transform_mismatch = 手柄坐标自检未通过，为安全起见已禁用接管。
settings-driver-controller_fallback-reason-no_controller = 未检测到该侧已连接的 SteamVR 手柄。
settings-driver-controller_fallback-reason-space_unknown = 正在等待 SteamVR 站立空间坐标变换。
settings-driver-controller_fallback-reason-source_stale = 手臂/手部 IMU 姿态超时过期，已交回原生追踪。
settings-driver-controller_fallback-reason-budget_exhausted = 短时遮挡补偿已达时限，正在等待控制器恢复实时追踪。
settings-driver-controller_fallback-mode-two_imu_armed = 正在监测控制器追踪状态，短时遮挡时可由上臂和前臂 IMU 接管。
settings-driver-controller_fallback-mode-two_imu_overriding = 控制器暂时被遮挡，正由上臂和前臂 IMU 接管追踪。

## Tracker mechanics
settings-general-mounting_method = 佩戴校准方式
settings-general-mounting_method-pose_only = 仅在姿势校准时使用。
settings-general-mounting_method-description = 选择用于校准追踪器佩戴方向的方法。
settings-general-tracker_mechanics-filtering = 滤波
settings-general-tracker_mechanics-filtering-smoothing-strength = 平滑强度
settings-general-tracker_mechanics-filtering-smoothing-strength-description = 平滑追踪器运动。设为 0 可禁用。
settings-general-tracker_mechanics-filtering-prediction-strength = 预测强度
settings-general-tracker_mechanics-filtering-prediction-strength-description = 补偿延迟。设为 0 可禁用。
settings-general-fk_settings-reset_behaviour_group = 重置行为
settings-general-tracker_mechanics-yaw-reset-smooth-time = 重置航向轴平滑过渡时长（0s时关闭平滑瞬移到位）
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = 执行航向轴重置时平滑过渡追踪器旋转。设为 0 秒可禁用平滑。
settings-general-tracker_mechanics-save_mounting_reset = 保存佩戴重置结果
settings-general-tracker_mechanics-save_mounting_reset-description = 在{ -app-name }服务器关闭时保留追踪器自动佩戴重置结果。适用于一体式动捕服等
    追踪器佩戴位置保持不变的场景。<b>不建议普通用户使用！</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = 躺姿自动航向重置
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = 检测到平躺或侧躺时，自动改用头顶与骨骼纵轴的水平方向执行航向重置。侧躺重置时请保持腿部伸直、头部平直不低头。
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = 在搭载 M 系列芯片的 iPad 真机上，前往“设置”→“通用”→“驱动程序”，开启 SlimeNRF。
hid-forward-title = 远程接收器连接
hid-forward-description = 通过网络接收或转发 SlimeNRF USB 接收器。
hid-forward-host = 接收
hid-forward-relay = 转发
hid-forward-host-help = 使用接在其他设备上的接收器。开始监听后，在两端完成配对。
hid-forward-relay-help = 将本机的 USB 接收器转发到受信任的主机。主机可以控制接收器并更新固件。
hid-forward-name = 设备名称
hid-forward-port = UDP 端口
hid-forward-port-error = 请输入 1 到 65535 之间的端口号。
hid-forward-target = 主机地址或配对链接
hid-forward-search = 查找主机
hid-forward-searching = 正在查找局域网内的主机…
hid-forward-verify = 核对两台设备上的验证码，仅在一致时配对。
hid-forward-match = 验证码一致
hid-forward-reject = 拒绝
hid-forward-wait = 等待对方确认…
hid-forward-link-help = 手动配对时可输入此地址，也可私下发送一次性配对链接。创建新链接会使旧链接失效。
hid-forward-copy = 复制配对链接
hid-forward-cancel-link = 作废链接
hid-forward-trusted = 受信任的设备
hid-forward-forget = 忘记“{ $name }”？
hid-forward-remote = 远程
hid-forward-network = 网络丢包 { $loss }
hid-forward-radio = 无线丢包 { $loss }
hid-forward-jitter = 抖动 { $time }
hid-forward-redundancy = 冗余模式 { $mode }
hid-forward-permission = 局域网访问权限
hid-forward-permission-help = 允许访问局域网，以查找设备并连接主机。
hid-forward-allow = 允许访问
hid-forward-awake = 转发时保持屏幕常亮
hid-forward-awake-help = 低延迟 Wi-Fi 仅在屏幕亮起且应用位于前台时生效。
hid-forward-active = 活跃追踪器和已转发接收器共 { $count } 个
hid-forward-invalid-target = 请输入有效的主机地址和端口，或配对链接。
hid-forward-denied = 配对请求被拒绝或已过期。请在两台设备上重新开始。
hid-forward-pin-changed = 主机身份已更改。请先核实设备，再移除已保存的身份。
hid-forward-interfaces = 可用网络接口
hid-forward-redundancy-mode = 运动数据冗余
hid-forward-redundancy-mode-help = 自动模式仅在检测到网络丢包时启用冗余副本。可在高干扰 Wi-Fi 或测试时强制指定等级。
hid-forward-redundancy-auto = 自动
hid-forward-redundancy-off = 关闭
hid-forward-redundancy-copy1 = 强制 Copy-1
hid-forward-redundancy-copy2 = 强制 Copy-2
hid-forward-battery = 后台电池策略
hid-forward-battery-restricted = 受省电限制
hid-forward-battery-unrestricted = 无限制
hid-forward-battery-restricted-help = 系统省电优化可能会在息屏后暂停或断开转发。请允许后台无限制运行以保持息屏稳定转发。
hid-forward-battery-unrestricted-help = 已允许后台无限制运行。部分机型在息屏后仍可能降低 Wi-Fi 响应速度或限制 USB 供电。
hid-forward-battery-allow = 允许无限制
hid-forward-service-inactive = Android 前台追踪服务未运行。请重新打开应用，或在系统设置中允许通知与后台运行。
settings-general-tracker_mechanics-magnetometer_group = 磁力计
settings-general-tracker_mechanics-connection_group = 连接
settings-general-tracker_mechanics-use_mag_on_all_trackers = 在支持的 Wi-Fi 追踪器上启用磁力计
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = 磁场稳定时，使用磁力计可减少漂移。可在单个追踪器的设置中关闭。HID 追踪器的磁力计状态由固件上报，不受此开关影响。<b>切换时请勿关闭追踪器电源！</b>
settings-general-tracker_mechanics-trackers_over_usb = 通过USB连接的追踪器
settings-general-tracker_mechanics-trackers_over_usb-description = 通过 USB 接收 HID 追踪器数据。请确保追踪器已启用<b>通过 HID 连接</b>。
settings-general-tracker_mechanics-timeout_delay = 断开连接超时
settings-general-tracker_mechanics-timeout_delay-description = 连接丢失后，等待多久将追踪器标记为“{ tracker-status-disconnected }”。
settings-continuous_calibration-description = 6 轴追踪器静止时独立补偿航向漂移，运动时参考关节活动和躯干平移。快速转身或受冲击时暂停腿部校准。启用磁力计或用作光学参考的追踪器保留自身航向。
settings-continuous_calibration-enabled-label = 启用持续校准
settings-continuous_calibration-enabled-label-description = 自动补偿 6 轴追踪器的航向漂移。关闭后会清除已学习的航向修正值。
settings-continuous_calibration-status_group = 状态
settings-continuous_calibration-status-correction = 校正状态
settings-continuous_calibration-status-position = 当前检测到的姿势
settings-continuous_calibration-position-unknown = 未识别
settings-continuous_calibration-position-standing = 站立
settings-continuous_calibration-position-sitting = 坐姿
settings-continuous_calibration-position-flat = 坐在地上或平躺
settings-continuous_calibration-position-kneeling = 跪姿
settings-continuous_calibration-trackers-missing = 缺少以下部位的追踪器：{ $parts }。
settings-continuous_calibration-status-badge-disabled = 已关闭
settings-continuous_calibration-status-badge-correcting = 运行中
settings-continuous_calibration-status-badge-not_correcting = 未校正
settings-continuous_calibration-status-text-disabled = 启用持续校准可自动补偿 6 轴追踪器的航向漂移。
settings-continuous_calibration-status-text-correcting = 运动中难以判断漂移时，保留上一次的修正量。
settings-continuous_calibration-trackers_group = 活动追踪器
settings-continuous_calibration-tracker-tracking = 实时追踪
settings-continuous_calibration-tracker-bypass-mag = 磁力计旁路
settings-continuous_calibration-tracker-bypass-ref = 光学参考
settings-continuous_calibration-tracker-none = 暂未连接已分配身体部位的追踪器。
settings-continuous_calibration-tracker-sigma = 不确定度 ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = 佩戴偏差 ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = 在此姿势下不会校正移动中的追踪器。
settings-continuous_calibration-status-pose-name = { $pose }。
settings-continuous_calibration-status-badge-pose-ready = 就绪
settings-continuous_calibration-status-badge-pose-not_recorded = 未录制
settings-continuous_calibration-status-badge-pose-disabled = 已禁用
settings-continuous_calibration-status-badge-pose-unknown = 未识别
settings-continuous_calibration-status-pose-ready = 可以使用此姿势校正移动中的追踪器。
settings-continuous_calibration-status-pose-not_recorded = 请先录制此姿势，以便在此姿势下校正移动中的追踪器。
settings-continuous_calibration-status-pose-disabled = 此姿势已被关闭，因此不会在该姿势下校正移动中的追踪器。
settings-continuous_calibration-status-pose-unknown = 您当前的姿态不匹配任何已录制姿势，因此不会校正移动中的追踪器。
settings-continuous_calibration-status-largest_correction = 最大校正量
settings-continuous_calibration-status-largest_correction-part = { $part }（自上次重置以来）。
settings-continuous_calibration-status-largest_correction-none = 自上次重置以来尚未校正任何追踪器。
settings-continuous_calibration-status-largest_correction-off = 持续校准关闭时不进行任何校正。
settings-continuous_calibration-poses_group = 放松姿势
settings-continuous_calibration-poses_group-description = 持续校准需要了解您在各种游玩姿势下双腿自然放松时的状态，请录制您常用的姿势。仅使用腿部和躯干数据，手臂和手可以随意摆放。
settings-continuous_calibration-pose-standing = 站立
settings-continuous_calibration-pose-standing-description = 自然放松站立，双腿保持平时站姿。
settings-continuous_calibration-pose-sitting = 坐在椅子上
settings-continuous_calibration-pose-sitting-description = 放松坐在椅子上，双脚自然接触地面。
settings-continuous_calibration-pose-flat = 坐在地上或仰卧
settings-continuous_calibration-pose-flat-description = 放松坐在地上，双腿向前伸展。
settings-continuous_calibration-badge-recorded = 已录制
settings-continuous_calibration-badge-not_recorded = 未录制
settings-continuous_calibration-badge-default = 默认
settings-continuous_calibration-record = 录制
settings-continuous_calibration-record_again = 重新录制
settings-continuous_calibration-toggle-record_first = 请先录制此姿势
settings-continuous_calibration-debug-label = 调试
settings-continuous_calibration-debug-description = 在报告持续校准相关问题时，请包含您的以下设置信息
settings-continuous_calibration-debug-copy-label = 复制设置信息到剪贴板
settings-continuous_calibration-debug-copy-short = 复制

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = 取消
settings-continuous_calibration-recorder-step-trackers = 追踪器
settings-continuous_calibration-recorder-step-full_reset = 完整重置
settings-continuous_calibration-recorder-step-mounting = 佩戴校准
settings-continuous_calibration-recorder-step-feet_mounting = 脚部校准
settings-continuous_calibration-recorder-step-record = 录制姿势
settings-continuous_calibration-recorder-trackers-intro = 持续校准需要一个胸部、腰部或髋部追踪器，加上双大腿和双脚踝追踪器。
settings-continuous_calibration-recorder-trackers-assign = 分配追踪器
settings-continuous_calibration-recorder-full_reset-intro = 姿势需要基于已校准的追踪器进行测量，因此请先执行一次完整重置。
settings-continuous_calibration-recorder-mounting-intro = 腿部朝向取决于追踪器的佩戴方向，因此请先完成佩戴校准。
settings-continuous_calibration-recorder-feet_mounting-intro = 脚部角度取决于脚部追踪器的佩戴方向，脚部需要单独进行佩戴校准。
settings-continuous_calibration-recorder-arms = 手臂和手可以随意摆放。
settings-continuous_calibration-recorder-record-step-0 = 1. 点击“开始”，然后摆好姿势。
settings-continuous_calibration-recorder-record-step-1 = 2. 保持静止，当所有追踪器稳定后将自动保存该姿势。
settings-continuous_calibration-recorder-start = 开始
settings-continuous_calibration-recorder-start_over = 重新开始
settings-continuous_calibration-recorder-try_again = 重试
settings-continuous_calibration-recorder-redo_preparation = 重新准备
settings-continuous_calibration-recorder-live-hold = 请保持姿势，不要移动追踪器。
settings-continuous_calibration-recorder-live-wrong_pose = 姿势不正确。
settings-continuous_calibration-recorder-live-detected = 检测到：{ $position }。
settings-continuous_calibration-recorder-live-not_still = 部分追踪器未能保持静止。
settings-continuous_calibration-recorder-live-missing = 缺少部分追踪器。
settings-continuous_calibration-recorder-live-not_calibrated = 请先重置您的追踪器。
settings-continuous_calibration-recorder-part-upper_body = 上半身
settings-continuous_calibration-recorder-state-still = 静止
settings-continuous_calibration-recorder-state-moving = 移动中

## Keybinds Page
settings-keybinds-description = 更改 { -app-name } 操作的快捷键。
keybind_config-keybind_name = 快捷键
keybind_config-keybind_value = 组合键
keybind_config-keybind_delay = 延迟（秒）
settings-keybinds_full-reset = 完整重置
settings-keybinds_yaw-reset = 重置航向轴
settings-keybinds_mounting-reset = 重置佩戴
settings-keybinds_feet-mounting-reset = 重置脚部佩戴
settings-keybinds_pause-tracking = 暂停追踪
settings-keybinds_reset-all-button = 重置所有设置
settings-keybinds-system-managed-description = 您的桌面环境自行管理全局快捷键，因此需要在系统设置中更改。
settings-keybinds-open-system-settings-button = 打开系统设置
settings-keybinds-system-managed-hint = 在系统设置中配置
settings-keybinds-unsupported-description = 此平台不支持全局快捷键。
settings-sidebar-keybinds = 快捷键
settings-keybinds-recorder-modal-title = 分配快捷键：
settings-keybinds-recorder-modal-unbind-button = 取消绑定
settings-keybinds-recorder-modal-done-button = 完成
settings-keybinds-recorder-modal-cancel-button = 取消
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = 已用于“{ $name }”
settings-keybinds-click-to-record = 点击录制快捷键
settings-keybinds-change-shortcut = 点击更改快捷键
settings-keybinds-reset-single = 恢复默认快捷键
settings-reset-single = 将此设置恢复为默认值
settings-keybinds-recorder-hint-recording = 按住所需的按键，然后松开。
settings-keybinds-error-unsupported-key = 此键无法用于快捷键
settings-keybinds-error-add-modifier = 请配合 Ctrl、Alt 或 Super 键一起按下

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = 地板限制

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = 脚滑矫正
settings-general-fk_settings-leg_tweak-toe_snap = 脚趾着地
settings-general-fk_settings-leg_tweak-foot_plant = 脚掌着地
settings-general-fk_settings-leg_tweak-skating_correction-amount = 脚滑矫正量
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = 数值越高校正力度越强，但在部分动作中可能会降低准确度。
settings-general-fk_settings-leg_tweak-skating_correction-description = 校正脚部滑动现象，但在某些动作中可能会略微降低准确度。
settings-general-fk_settings-leg_tweak-floor_clip-description = 当脚部穿入地面时自动将其抬升，防止穿模。
settings-general-fk_settings-leg_tweak-toe_snap-description = 未使用脚部追踪器时，在踮起脚尖时自动估算脚部旋转。
settings-general-fk_settings-leg_tweak-foot_plant-description = 未使用脚部追踪器时，让接触地面的双脚保持与地面平行。
settings-general-fk_settings-leg_fk = 腿部追踪
settings-general-fk_settings-knee_separation = 膝盖分开角度
settings-general-fk_settings-knee_separation-description = 正值让双膝向外分开，负值让双膝向内靠拢。角度按每侧大腿计算。
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = 强制脚部佩戴重置
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = 在进行普通佩戴重置时强制进行脚部佩戴重置。
settings-general-fk_settings-leg_fk-mounting_foot_yaw = 姿势校准脚部外八角度
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = 进行姿势佩戴重置时假设的双脚外旋角度，默认值为 0 度。
settings-general-fk_settings-constraints_group = 约束
settings-general-fk_settings-enforce_joint_constraints = 限制关节转动范围
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = 避免关节旋转超过人体骨骼角度限制
settings-general-fk_settings-position_group = 位置追踪
settings-general-fk_settings-ik = 位置数据
settings-general-fk_settings-ik-use_position-description = 在逆向运动学（IK）中使用追踪器提供的位置数据。启用后请务必执行完整重置并在游戏内重新校准。
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = 重置头显姿态
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = 在执行完整重置时同时重置 VR 头显的俯仰与翻滚角度。适合在 VTubing 或动捕时将头显/设备戴在额头使用；常规 VR 游玩请勿启用。
settings-general-fk_settings-arms_mounting_reset_mode = 手臂佩戴校准姿势
settings-general-fk_settings-arms_mounting_reset_mode-description = 更改佩戴重置时期望的手臂姿势。
settings-general-fk_settings-arms_mounting_reset_mode-back = 向后
settings-general-fk_settings-arms_mounting_reset_mode-back-description = 上臂向后、小臂向前。推荐 VR 游玩使用。
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T 字姿势
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = 双臂向身体两侧平举。
settings-general-fk_settings-arms_mounting_reset_mode-forward = 向前
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = 双臂向前平举。推荐 VTubing 使用。
settings-general-fk_settings-skeleton_settings-ratios = 骨架比例
settings-general-fk_settings-skeleton_settings-ratios-description = 微调骨架的运动行为。修改这些参数后可能需要重新调整身体比例。
settings-general-fk_settings-skeleton_settings-spine_curvature = 脊柱弯曲度
settings-general-fk_settings-skeleton_settings-spine_curvature-description = 控制弯腰时脊柱的弯曲程度。较低值动作更挺直，较高值动作更柔韧。
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = 从上到下推算缺失的躯干追踪器
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = 缺少脊柱追踪器时，控制估算脊柱时偏向下方追踪器还是上方追踪器。较低值可增强髋部独立性，较高值可提升躺下时的稳定性。
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = 按小腿扭转推算大腿扭转
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = 控制大腿扭转跟随小腿的程度。动捕建议设低，VR 游玩建议设高。
settings-general-fk_settings-knee_alignment = 小腿内外翻补偿
settings-general-fk_settings-knee_alignment-description = 针对站立与屈膝 90° 姿势分别补偿小腿外翻或内翻偏移。正值向外展开脚踝，负值向内收拢脚踝。
settings-general-fk_settings-knee_alignment-standing_left = 左小腿补偿（站立）
settings-general-fk_settings-knee_alignment-standing_left-description = 站直时左小腿的向外 (+) 或向内 (-) 倾斜补偿角度。
settings-general-fk_settings-knee_alignment-standing_right = 右小腿补偿（站立）
settings-general-fk_settings-knee_alignment-standing_right-description = 站直时右小腿的向外 (+) 或向内 (-) 倾斜补偿角度。
settings-general-fk_settings-knee_alignment-bent_left = 左小腿补偿（屈膝 90°）
settings-general-fk_settings-knee_alignment-bent_left-description = 屈膝 90°（如坐姿）时左小腿的向外 (+) 或向内 (-) 偏移角度。
settings-general-fk_settings-knee_alignment-bent_right = 右小腿补偿（屈膝 90°）
settings-general-fk_settings-knee_alignment-bent_right-description = 屈膝 90°（如坐姿）时右小腿的向外 (+) 或向内 (-) 偏移角度。
settings-general-fk_settings-self_localization-title = 动作捕捉模式
settings-general-fk_settings-self_localization-description = 无法获取头部位置时，估算身体位移。有实测头部位置时，优先使用实测值。不开启动作捕捉模式也能录制 BVH 和使用 VMC。

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = 追踪器操作
settings-general-gesture_control-description = 启用敲击追踪器触发重置。敲击躯干配戴最高的追踪器会触发重置航向轴，敲击左腿配戴最高的追踪器会触发完整重置，敲击右腿配戴最高的追踪器会触发重置佩戴。请注意，需要在 0.6 秒内满足敲击次数才会触发。

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    *[other] { $amount }次敲击
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers = { $amount } 个追踪器
settings-general-gesture_control-BUTTON = 按键
settings-general-gesture_control-TAP = 轻拍
settings-general-gesture_control-BOTH = 两者皆可
settings-general-gesture_control-column-action = 操作
settings-general-gesture_control-column-tracker = 追踪器
settings-general-gesture_control-column-method = 触发方式
settings-general-gesture_control-column-taps = 轻拍次数
settings-general-gesture_control-column-delay = 延迟
settings-general-gesture_control-yawReset-name = 敲击重置航向轴
settings-general-gesture_control-fullReset-name = 敲击完整重置
settings-general-gesture_control-mountingReset-name = 敲击重置佩戴

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = 超过敲击判定阈值的追踪器数量
settings-general-gesture_control-numberTrackersOverThreshold-description = 如果轻拍检测不灵敏可适当调高此值，但请勿设得过高以免误触发。

## Appearance settings
settings-interface-appearance = 外观
settings-interface-appearance-text_group = 文字
settings-interface-appearance-language_group = 语言
settings-utils-advanced-developer_group = 开发者
settings-general-interface-dev_mode = 开发者模式
settings-general-interface-dev_mode-description = 如果你需要深入的资料或对连接的追踪器进行进阶调整，开启此模式将会非常有用。
settings-general-interface-theme = 主题颜色
settings-general-interface-theme-description = 整个界面使用的配色方案。
settings-general-interface-lang = 选择语言
settings-general-interface-lang-description = 更改要使用的默认语言
settings-general-interface-lang-placeholder = 选择要使用的语言

# Keep the font name untranslated
settings-interface-appearance-font = 字体
settings-interface-appearance-font-description = 修改使用的字体。
settings-interface-appearance-font-placeholder = 默认字体
settings-interface-appearance-font-os_font = 系统字体
settings-interface-appearance-font-dangofbt_font = 默认字体
settings-interface-appearance-font_size = 字体缩放
settings-interface-appearance-font_size-description = 这会影响除此设置面板外所有界面的字体大小。

## Notification settings
settings-general-interface-feedback_sound = 声音反馈
settings-general-interface-feedback_sound-description = 开启此选项会在触发重置时发出提示音
settings-general-interface-feedback_sound-volume = 提示音音量
settings-general-interface-feedback_sound-volume-description = 重置提示音的音量大小。
settings-general-interface-connected_trackers_warning = 已连接追踪器警告
settings-general-interface-connected_trackers_warning-description = 启用本选项后，每次当退出 { -app-name } 时仍有追踪器连接着会显示通知，提醒你在使用完毕时关闭追踪器电源来节省电池电量。

## Behavior settings
settings-interface-behavior = 行为
settings-interface-notifications = 通知
settings-interface-behavior-desktop_group = 桌面
settings-interface-behavior-input_group = 输入
settings-interface-behavior-privacy_group = 隐私
settings-general-interface-use_tray = 最小化至任务栏
settings-general-interface-use_tray-description = 关闭 { -app-name } 窗口时，{ -app-name } 服务器将会隐藏至任务栏图标而不会直接退出，可以继续使用。
settings-general-interface-discord_presence = 向Discord发送状态
settings-general-interface-discord_presence-description = 告诉你的Discord客户端你正在使用{ -app-name }，同时显示你正在使用的IMU追踪器数量。
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] 正在使用 { -app-name }
    *[other] 正在使用 { $amount } 个追踪器
    }
settings-interface-behavior-error_tracking = 通过 Sentry.io 收集错误信息
settings-interface-behavior-error_tracking-label = 向开发人员发送错误信息
settings-interface-behavior-error_tracking-summary = 分享错误报告和诊断数据，帮助发现并修复问题。
settings-interface-behavior-error_tracking-unconfigured = 未配置错误上报地址，不会向 SlimeVR 或任何外部服务器发送错误报告。
settings-interface-behavior-error_tracking-no_personal_data = <b>我们不会收集个人隐私信息</b>（例如您的 IP 地址或无线网络凭据）。{ -app-name } 重视您的隐私！
settings-interface-behavior-error_tracking-collects = 为了提供更好的使用体验，我们会收集：
settings-interface-behavior-error_tracking-collects-errors = 错误报告和性能指标
settings-interface-behavior-error_tracking-collects-system = 操作系统和追踪器硬件信息
settings-interface-behavior-error_tracking-collects-recordings = { -app-name } 界面操作录屏（文本输入框内容会被隐藏）
settings-interface-behavior-error_tracking-collects-usage = 您使用了哪些功能
settings-interface-behavior-error_tracking-collects-proportions = 您的身体比例数据，以帮助改进自动身体比例功能
settings-interface-behavior-error_tracking-footer = 这些数据仅关联到一个随机 ID，不会关联到您的真实身份，用于帮助我们排查 { -app-name } 的问题。数据通过 Sentry.io 收集。
settings-interface-behavior-error_tracking-details = 收集的数据说明
settings-interface-behavior-bvh_directory = BVH 记录保存目录
settings-interface-behavior-bvh_directory-description = 留空则每次录制时选择保存文件。更改从下次录制起生效。
settings-interface-behavior-bvh_directory-label = BVH 记录保存目录
settings-interface-behavior-bvh_directory-browse = 选择文件夹…
settings-interface-behavior-bvh_directory-clear = 清除
settings-interface-behavior-bvh_directory-placeholder = 每次保存时询问位置
settings-interface-behavior-skeleton_mesh = 骨架预览样式
settings-interface-behavior-skeleton_mesh-description = 使用立体 3D 形状而不是简单线条绘制骨架预览。低配设备可关闭此项。
settings-interface-behavior-skeleton_mesh-label = 使用 3D 模型
settings-interface-behavior-skeleton_mesh-lines = 线条
settings-interface-behavior-skeleton_mesh-mesh = 3D 形状
settings-interface-behavior-controller_nav = 游戏手柄导航
settings-interface-behavior-controller_nav-description = 连接游戏手柄时，可用方向键或左摇杆移动焦点，A 键确认，B 键返回。按住 Ctrl 或 Alt 配合方向键也可进行相同操作。

## Serial settings
settings-serial = 设备控制台

# This cares about multilines
settings-serial-description = 这里用于显示 USB 串口与 HID 设备控制台的实时信息流。
    如果你需要了解固件或硬件是否出现问题，这将会很有用。
settings-serial-connection_lost = 设备连接已断开，正在重连…
settings-serial-busy = 该设备正被固件更新占用，更新完成后设备控制台将自动恢复
settings-serial-opening = 正在连接设备…
settings-serial-open_failed = 无法打开设备控制台。请检查是否有其他程序占用该设备以及您是否具备访问权限。
settings-serial-no_port = 未选择设备
settings-serial-reboot = 重新启动
settings-serial-factory_reset = 恢复出厂设置

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>警告：</b> 这会将追踪器重置为出厂设置。
    这意味着 Wi-Fi 凭据和校准数据 <b>都将丢失！</b>
settings-serial-factory_reset-warning-ok = 我已知晓
settings-serial-factory_reset-warning-cancel = 取消
settings-serial-serial_select = 选择设备
settings-serial-get_wifi_scan = 扫描可用WiFi
settings-serial-enter_pairing = 进入配对模式
settings-serial-exit_pairing = 退出配对模式
settings-serial-calibrate = 校准
settings-serial-six_side_calibrate = 六面校准
settings-serial-dfu = 进入 DFU 模式
settings-serial-meow = 喵！
settings-serial-save_logs = 保存到文件
settings-serial-send_command = 发送
settings-serial-send_command-placeholder = 输入指令...
settings-serial-history = 历史指令
settings-serial-disconnect = 断开连接
settings-serial-connect = 连接
settings-serial-transport-hid = HID 控制台
settings-serial-transport-cdc = USB 串口（CDC）
settings-serial-kind-slimenrf_receiver = SlimeNRF 接收器
settings-serial-kind-slimenrf_tracker = SlimeNRF 追踪器
settings-serial-kind-native_nrf = 原生 nRF USB
settings-serial-kind-esp_bridge = ESP 串口桥接
settings-serial-kind-other = USB 串口
settings-serial-send_command-warning = <b>警告：</b>运行控制台指令可能导致数据丢失或使追踪器无法正常工作。
settings-serial-send_command-warning-ok = 我已知晓
settings-serial-send_command-warning-cancel = 取消
settings-serial-search = 搜索输出
settings-serial-commands = 命令
settings-serial-module = 模块
settings-serial-module-all = 所有模块
settings-serial-keep_open = 后台保持连接
settings-serial-keep_open-tooltip = 切换页面时保持设备控制台打开并继续记录日志。
settings-serial-port-offline_history = 离线 · { $count } 行
settings-serial-topbar-active = 控制台：{ $port }
settings-serial-topbar-reconnecting = 控制台：{ $port }（重连中…）
settings-serial-topbar-disconnect = 断开设备控制台
settings-serial-event-connected = 已连接到 { $port }（{ $baud } baud）
settings-serial-event-reconnected = 已重新连接到 { $port }（{ $baud } baud）
settings-serial-event-disconnected = 已断开连接
settings-serial-event-connection_lost = 连接已断开（{ $reason }），正在重连…
settings-serial-event-reconnect_failed = 无法重新连接 { $port }：{ $reason }
settings-serial-event-open_failed = 无法打开 { $port }：{ $reason }
settings-serial-event-scan_failed = 无法枚举控制台设备：{ $reason }
settings-serial-event-paused_for_tool = 其他工具正在使用该设备，已暂停
settings-serial-event-resumed_after_tool = 已恢复连接到 { $port }（{ $baud } baud）

## Logs settings
settings-logs = 日志
settings-logs-description = 实时查看运行日志。寻求帮助时，请导出日志并将 .zip 文件附在您的消息中。
settings-logs-tab-live = 实时
settings-logs-tab-files = 文件（{ $count }）
settings-logs-copy = 复制显示的日志
settings-logs-export_all = 导出全部日志 (.zip)
settings-logs-export-title = 导出日志
settings-logs-export-all = 全部日志文件 (.zip)
settings-logs-export-all-description = 包含所有日志文件，便于提交问题反馈
settings-logs-export-source = 仅 { $source } 文件 (.zip)
settings-logs-export-selected = 导出选中的 { $count } 个文件 (.zip)
settings-logs-sources = 来源
settings-logs-module = 模块
settings-logs-module-all = 全部模块
settings-logs-source-all = 全部
settings-logs-source-dangofbt_server = 服务器
settings-logs-source-gui = 界面
settings-logs-source-openvr_driver = OpenVR 驱动
settings-logs-source-bindings_provider = SteamVR 快捷键
settings-logs-level = 日志级别
settings-logs-level-debug = 调试
settings-logs-level-info = 信息
settings-logs-level-warn = 警告
settings-logs-level-error = 错误
settings-logs-logger = 记录器
settings-logs-logger-all = 全部
settings-logs-search = 搜索日志消息
settings-logs-filters = 筛选
settings-logs-details-show = 显示详情
settings-logs-details-hide = 隐藏详情
settings-logs-new_lines = { $count } 条新日志
settings-logs-status-live = 实时
settings-logs-status-paused = 已暂停
settings-logs-status-file = 文件
settings-logs-lines = 共 { $total } 行
settings-logs-lines-filtered = 显示 { $shown } / { $total } 行
settings-logs-pause = 暂停
settings-logs-resume = 继续
settings-logs-clear = 清空视图
settings-logs-open_folder = 打开日志文件夹
settings-logs-back = 返回文件列表
settings-logs-viewing = 正在查看 { $name }
settings-logs-files-empty = 暂无日志文件。
settings-logs-files-current = 当前
settings-logs-files-part = 第 { $part } 部分
settings-logs-files-count = { $count } 个文件
settings-logs-files-view = 查看
settings-logs-files-save = 保存
settings-logs-order-oldest_first = 时间正序
settings-logs-order-newest_first = 时间倒序
settings-logs-jump_latest = 跳到最新

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = 请在 VRChat 的圆盘菜单中打开“选项 > OSC > 启用”。使用 SteamVR 追踪时也能接收模型信息。
settings-osc-vrchat-output_group = 输出
settings-osc-vrchat-network_group = 网络
settings-osc-vrchat-enable = OSC 追踪器
settings-osc-vrchat-enable-description = 通过 OSC 向 VRChat 发送追踪器姿态，适用于一体机模式。
settings-osc-vrchat-avatar = 接收模型信息
settings-osc-vrchat-avatar-description = 头显高度和双腕间距来自追踪系统，不代表模型的骨骼尺寸。
settings-osc-vrchat-avatar-id = 模型 ID
settings-osc-vrchat-eye-height = 模型眼高（缩放后）
settings-osc-vrchat-headset-height = 头显高度（追踪空间）
settings-osc-vrchat-wrist-distance = 双腕间距
settings-osc-vrchat-wrist-hint = 请在 VRChat 的“动捕与 IK”中打开“通过 OSC 共享头显和手柄信息”。
settings-osc-vrchat-waiting = 尚未收到
settings-driver-tracker-output = 向 SteamVR 发送追踪器
settings-driver-tracker-output-description = 关闭后仍可接收头显和手柄数据。
settings-routing-dual-title = 两路追踪器输出
settings-routing-dual-auto = 自动路由优先使用 SteamVR。切换到手动路由后，如果两路都发送同一部位，VRChat 中可能出现两套追踪器。
settings-routing-dual-overlap = SteamVR 和 OSC 都会发送相同的身体部位，VRChat 中可能出现两套追踪器。
settings-routing-only-driver = 只用 SteamVR 输出
settings-routing-only-osc = 只用 OSC 输出
settings-routing-keep-both = 保留两路输出
settings-osc-vrchat-network = 网络端口
settings-osc-vrchat-network-port_in =
    .label = 输入端口
    .placeholder = 输入端口（默认 9001）
settings-osc-vrchat-network-port_out =
    .label = 输出端口
    .placeholder = 输出端口（默认 9000）
settings-osc-vrchat-network-address = 网络地址
settings-osc-vrchat-network-address-description-v1 = 选择传输OSC数据的IP地址。用于VRChat时无需修改。
settings-osc-vrchat-network-address-placeholder = VRChat IP 地址

## VRChat OSC status
settings-osc-vrchat-status-title = 状态
settings-osc-vrchat-status-input = 输入
settings-osc-vrchat-status-tracking = 头部和手腕追踪
settings-osc-vrchat-status-output = 输出
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = 未监听
settings-osc-vrchat-status-input-listening = 正在监听端口 { $port }
settings-osc-vrchat-status-input-last-data = 上次收到 VRChat 数据：{ $elapsed }。
settings-osc-vrchat-status-input-no-data = 尚未收到来自 VRChat 的数据。
settings-osc-vrchat-status-tracking-received = 上次收到姿态：{ $elapsed }。
settings-osc-vrchat-status-tracking-disabled = 已连接到 VRChat，但未收到头部/手腕追踪数据。请在 VRChat 设置中开启 OSC 追踪数据开关。<OscTrackingLink>查看开启方法。</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = 正在等待 VRChat 连接。
settings-osc-vrchat-status-output-idle = 无目标
settings-osc-vrchat-status-output-waiting = 目标 { $address }:{ $port }（{ $source }）
settings-osc-vrchat-status-output-sending = 正在发送至 { $address }:{ $port }（{ $source }）
settings-osc-vrchat-status-output-target = 目标 { $address }:{ $port }（{ $source }）
settings-osc-vrchat-status-output-last-frame = 上次发送帧：{ $elapsed }
settings-osc-vrchat-status-output-no-frame = 尚未发送帧。
settings-osc-vrchat-status-source-manual = 手动
settings-osc-vrchat-status-source-auto = 自动检测
settings-osc-vrchat-status-oscquery-disabled = OSCQuery 已关闭
settings-osc-vrchat-status-oscquery-advertising = 正在端口 { $port } 上广播
settings-osc-vrchat-status-oscquery-searching = 尚未发现 VRChat 客户端。
settings-osc-vrchat-status-oscquery-manual = 正在使用手动网络设置。
settings-osc-vrchat-status-oscquery-discovered-title = 已发现的 VRChat 客户端：
settings-osc-vrchat-status-oscquery-switch = 切换
settings-osc-vrchat-status-oscquery-active = 当前使用
settings-osc-vrchat-status-network-mode = 网络模式
settings-osc-vrchat-status-network-mode-auto = 自动
settings-osc-vrchat-status-network-mode-manual = 手动
settings-osc-vrchat-status-network-mode-manual_only = 仅在网络模式为手动时生效。
settings-osc-vrchat-status-network-mode-description = 自动模式通过 OSCQuery 发现 VRChat。手动模式使用指定的地址和端口。
settings-osc-vrchat-status-network-manual-description = 手动配置本地输入端口和 VRChat OSC 目标地址。
settings-osc-vrchat-status-badge-idle = 空闲
settings-osc-vrchat-status-badge-listening = 监听中
settings-osc-vrchat-status-badge-ready = 就绪
settings-osc-vrchat-status-badge-found = 已发现
settings-osc-vrchat-status-badge-searching = 搜索中
settings-osc-vrchat-status-badge-disabled = 已禁用
settings-osc-vrchat-status-badge-error = 错误
settings-osc-vrchat-status-badge-received = 已接收
settings-osc-vrchat-status-badge-not-sent = 未发送
settings-osc-vrchat-status-badge-unknown = 未知

## VMC OSC settings
settings-osc-vmc = 虚拟动作捕捉（VMC）
settings-osc-vmc-description = 通过 VMC（Virtual Motion Capture）协议向其他应用发送 { -app-name } 的骨骼数据，也可接收其他应用发来的骨骼数据。
settings-mocap-position_group = 动捕定位
settings-mocap-bvh_group = BVH 录制
settings-osc-vmc-output_group = VMC 实时传输
settings-osc-vmc-network_group = 网络
settings-osc-vmc-enable = 启用 VMC
settings-osc-vmc-enable-description = 切换数据的发送和接收
settings-osc-vmc-network = 网络端口
settings-osc-vmc-network-description = 设置用于监听和发送 VMC 数据的连接端口
settings-osc-vmc-network-port_in =
    .label = 输入端口
    .placeholder = 输入端口 (默认: 39540)
settings-osc-vmc-network-port_out =
    .label = 输出端口
    .placeholder = 输出端口 (默认: 39539)
settings-osc-vmc-network-address = 网络地址
settings-osc-vmc-network-address-description = 设置用来发送 VMC 数据的地址
settings-osc-vmc-network-address-placeholder = IPv4 地址
settings-osc-vmc-avatar_group = 虚拟形象
settings-osc-vmc-vrm = VRM 模型
settings-osc-vmc-vrm-description = 加载 VRM 或 GLB 模型后，VMC 将使用该模型的骨骼比例。
settings-osc-vmc-vrm-untitled_model = 无标题模型
settings-osc-vmc-vrm-file_select = 拖曳文件或 <u>浏览文件</u> 以加载模型
settings-osc-vmc-anchor_hip = 髋部锚定
settings-osc-vmc-anchor_hip-description = 坐姿直播时固定髋部位置。关闭后，髋部会随身体移动。
settings-osc-vmc-mirror_tracking = 镜像追踪
settings-osc-vmc-mirror_tracking-description = 水平镜像追踪结果
settings-osc-vmc-status-input = 输入
settings-osc-vmc-status-output = 输出
settings-osc-vmc-status-vrm = VRM 模型
settings-osc-vmc-status-input-idle = 未监听
settings-osc-vmc-status-input-listening = 正在监听端口 { $port }
settings-osc-vmc-status-input-last-data = 上次收到数据：{ $elapsed }。
settings-osc-vmc-status-input-no-data = 尚未收到任何数据。
settings-osc-vmc-status-output-idle = 无目标
settings-osc-vmc-status-output-waiting = 目标 { $address }:{ $port }，尚未发送帧
settings-osc-vmc-status-output-sending = 正在发送至 { $address }:{ $port }
settings-osc-vmc-status-output-target = 目标 { $address }:{ $port }
settings-osc-vmc-status-output-last-frame = 上次发送帧：{ $elapsed }。
settings-osc-vmc-status-output-no-frame = 尚未发送帧。
settings-osc-vmc-status-vrm-none = 未加载模型，使用估算的骨骼偏移。
settings-osc-vmc-status-vrm-loaded = 模型已加载，正在使用其骨骼偏移。
settings-osc-vmc-status-title = 状态
settings-osc-vmc-status-badge-idle = 空闲
settings-osc-vmc-status-badge-listening = 监听中
settings-osc-vmc-status-badge-ready = 就绪
settings-osc-vmc-status-badge-disabled = 已禁用
settings-osc-vmc-status-badge-error = 错误

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = 输入端口和输出端口不能相同！
settings-osc-common-network-port_banned_error = 无法使用端口{ $port } !

## Advanced settings
settings-utils-advanced = 高级选项
settings-utils-advanced-danger_zone = 危险区域
settings-utils-advanced-danger_zone-description = 以下操作会删除您的设置且无法撤销。
settings-utils-advanced-reset-gui = 重置GUI设置
settings-utils-advanced-reset-gui-description = 恢复界面设置的初始配置。
settings-utils-advanced-reset-gui-label = 重置GUI设置
settings-utils-advanced-reset-server = 重置追踪设置
settings-utils-advanced-reset-server-description = 切回默认档案并恢复其默认追踪设置。
settings-utils-advanced-reset-server-label = 重置追踪设置
settings-utils-advanced-reset-all = 重置所有设置
settings-utils-advanced-reset-all-description = 恢复界面默认设置，并切回默认档案且恢复其默认追踪设置。
settings-utils-advanced-reset-all-label = 重置所有设置
settings-utils-advanced-reset_warning = <b>警告：</b>此操作会将{ $type ->
    [gui] 界面
    [server] 追踪
    *[all] 所有
    }设置恢复为默认值。{ $type ->
    [gui] { "" }
    *[other] 您将被切换回默认的设置档案和用户档案。
    }
    确定要继续吗？
settings-utils-advanced-reset_warning-reset = 重置设置
settings-utils-advanced-reset_warning-cancel = 取消
settings-utils-advanced-folders_group = 文件夹
settings-utils-advanced-open_data-v1 = 配置文件夹
settings-utils-advanced-open_data-description-v1 = 在文件管理器中打开{ -app-name }的配置文件夹，查看配置文件。
settings-utils-advanced-open_data-label = 打开文件夹
settings-utils-advanced-open_logs = 日志文件夹
settings-utils-advanced-open_logs-description = 在文件管理器中打开{ -app-name }的日志文件夹，查看{ -app-name }的日志文件。
settings-utils-advanced-open_logs-label = 打开文件夹

## Home Screen
settings-home-list-layout = 追踪器列表布局
settings-home-list-layout-desc = 选择主界面的显示布局
settings-home-list-layout-grid = 网格
settings-home-list-layout-table = 列表
settings-home-table_columns = 表格列
settings-home-table_columns-desc = 选择追踪器表格中要显示的列
settings-home-table_columns-move_up = 将「{ $column }」左移
settings-home-table_columns-move_down = 将「{ $column }」右移
settings-home-display_group = 显示
settings-home-tracker_display = 追踪器信息
settings-home-tracker_display-desc = 选择追踪器上显示的额外详情
settings-home-tracker_display-battery_runtime_estimate = 预计剩余续航
settings-home-tracker_display-battery_voltage = 电池电压
settings-home-tracker_display-numeric_signal = 数值化信号强度
settings-home-tracker_display-status_details = 追踪器状态详情
settings-home-sidebar = 显示右侧栏
settings-home-sidebar-desc = 在桌面端主界面右侧显示追踪检查清单和 3D 骨架预览区域。

## Tracking Checklist
settings-tracking_checklist-active_steps = 启用的检查项
settings-tracking_checklist-active_steps-desc = 选择要在追踪检查清单中显示的项目。关闭后会一直隐藏，直到重新开启。

## Setup/onboarding menu
onboarding-skip = 跳过设置
onboarding-continue = 继续
onboarding-previous_step = 上一步
onboarding-setup_warning = <b>警告：</b> 需要进行设置以得到良好的追踪质量，
    如果这是您第一次使用 { -app-name } 则需要先进行设置。
onboarding-setup_warning-skip = 跳过设置
onboarding-setup_warning-cancel = 继续设置

## Quiz
onboarding-quiz_continue = 继续
onboarding-quiz_back = 返回
onboarding-quiz-slimeset-title = 将要连接什么类型的追踪器？
onboarding-quiz-slimeset-official-sets = SlimeVR 追踪器
onboarding-quiz-slimeset-thirdparty-sets = 第三方或DIY追踪器
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 和 V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly (蝴蝶)
onboarding-quiz-slimeset-answer-wifi = Wi-Fi 追踪器
onboarding-quiz-slimeset-answer-dongle = USB 接收器追踪器
onboarding-quiz-usage-title = 将使用{ -app-name }进行何种应用？
onboarding-quiz-usage-description = 如果打算将{ -app-name }用至不同用途，可之后在设置中进行修改。
onboarding-quiz-usage-answer-VRC = VR游戏（如VRChat）
onboarding-quiz-usage-answer-mocap_vtubing = 动作捕捉与虚拟偶像直播
onboarding-quiz-runtime-title = 将通过SteamVR运行游戏，还是在直接在头显上运行？
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = 一体机
onboarding-quiz-mocap_preferences-title = 动作捕捉偏好
onboarding-quiz-mocap_preferences-desc = 设置使用{ -app-name }进行动作捕捉或虚拟偶像直播的方式
onboarding-quiz-mocap_preferences-playspace-title = 您的使用姿势是？
onboarding-quiz-mocap_preferences-playspace-desc = 如果选择站立使用，{ -app-name }会试图追踪你的行走动作，而不是固定在原地。
onboarding-quiz-mocap_preferences-playspace-sitting = 坐姿
onboarding-quiz-mocap_preferences-playspace-standing = 站姿
onboarding-quiz-mocap_preferences-vrm_model-title = 您有 VRM 模型吗？（可选）
onboarding-quiz-mocap_preferences-vrm_model-desc = 加载 VRM 模型可以提升追踪质量以及与支持 VMC 应用的兼容性。
onboarding-quiz-mocap_preferences-head_tracker-title = 你头上戴着追踪器或VR头显吗？
onboarding-quiz-mocap_preferences-head_tracker-yes = 是
onboarding-quiz-mocap_preferences-head_tracker-no = 没有
onboarding-quiz-mocap_preferences-head_tracker_location-title = 您的头部追踪器佩戴在哪里？
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = 额头
onboarding-quiz-mocap_preferences-head_tracker_location-face = 面部

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = 返回
onboarding-wifi_creds-v2 = 通过 Wi-Fi 连接

# This cares about multilines
onboarding-wifi_creds-description-v2 = 大多数追踪器（如 SlimeVR 1.0、1.1 和 1.2 追踪器）通过 Wi-Fi 连接到服务器。
    请填写您设备当前所连接 Wi-Fi 网络的凭据。
onboarding-wifi_creds-continue = 继续使用 Wi-Fi
onboarding-wifi_creds-submit = 提交！
onboarding-wifi_creds-retry = 重试
onboarding-wifi_creds-ssid-label = Wi-Fi 名称
onboarding-wifi_creds-ssid =
    .placeholder = 输入 SSID
onboarding-wifi_creds-ssid-required = Wi-Fi 名称为必填项
onboarding-wifi_creds-ssid-scan =
    .placeholder = 选择 Wi-Fi 网络
onboarding-wifi_creds-network_band_tip = 追踪器仅支持 2.4GHz Wi-Fi 网络。如果列表中没有您的网络，请确保路由器已开启 2.4GHz 频段。
onboarding-wifi_creds-scan_idle = 请通过 USB 插入一个追踪器以扫描附近的 Wi-Fi 网络。
onboarding-wifi_creds-scanning = 正在扫描 Wi-Fi 网络…
onboarding-wifi_creds-scan_unsupported = 此追踪器的固件暂不支持 Wi-Fi 扫描，请手动输入网络名称。
onboarding-wifi_creds-scan_failed = 追踪器扫描 Wi-Fi 失败。
onboarding-wifi_creds-scan_error_no_device = 未找到通过 USB 连接的追踪器，无法扫描 Wi-Fi 网络。
onboarding-wifi_creds-scan_error_no_logs = Wi-Fi 扫描期间无法读取追踪器的串口日志。
onboarding-wifi_creds-rescan = 重新扫描
onboarding-wifi_creds-enter_manually = 没看到您的网络？手动输入
onboarding-wifi_creds-use_scanned = 改为从扫描结果中选择
onboarding-wifi_creds-password =
    .label = 密码
    .placeholder = 输入您的 Wi-Fi 密码
onboarding-wifi_creds-dongle-title = 通过接收器连接
onboarding-wifi_creds-dongle-description = 如果你的追踪器附带接收器，将其插入电脑即可直接开始使用！
onboarding-wifi_creds-dongle-wip = 此部分仍在开发中。将来会推出用于管理接收器连接追踪器的专属页面。
onboarding-wifi_creds-dongle-continue = 继续，使用接收器
onboarding-dongle-plug = 插入 USB 接收器，然后打开追踪器。
onboarding-dongle-manual = 请按照接收器随附的说明进行配对。
onboarding-dongle-ready = 已配对 { $count } 台追踪器
onboarding-dongle-skip = 跳过配对

## Install info
install-info_udev-rules_modal_title = 未找到硬件udev访问规则
install-info_udev-rules_warning = 通过udev设置访问规则是串口控制台访问和USB接收器连接的必需条件。将以下命令粘贴到终端并执行，以添加udev规则。
install-info_udev-rules_modal_button = 关闭
install-info_udev-rules_modal-dont-show-again_checkbox = 不再显示

## Setup start
onboarding-home = 欢迎来到 { -app-name }
onboarding-stage-connect = 连接硬件
onboarding-stage-assign = 分配部位
onboarding-stage-mounting = 佩戴校准
onboarding-stage-usage = 使用场景
onboarding-stage-proportions = 身体比例
onboarding-wizard-position = 阶段 { $current }/{ $total } · { $stage }
onboarding-wizard-ready = { $stage }，已完成
onboarding-wizard-locked = 请先完成前面的步骤，或选择「跳过设置」。
onboarding-wizard-skipped = 已跳过 { $count } 个已完成的阶段，复查「{ $stage }」
onboarding-wizard-summary = 已完成 { $ready }/{ $total } 个阶段 · { $online } 个追踪器在线，已分配 { $assigned } 个
onboarding-wizard-resume = 继续：{ $stage }
onboarding-wizard-review = 复查身体比例
onboarding-wizard-add = 添加追踪器或接收器
onboarding-wizard-add-type = 添加其他类型的追踪器
onboarding-wizard-usb = 已检测到接收器
onboarding-wizard-wifi = 已检测到 Wi-Fi 追踪器
onboarding-wizard-detected = { $count } 个追踪器在线，继续{ $stage }
onboarding-wizard-fit-title = 要为游戏模型调整吗？
onboarding-wizard-fit = 换模型时保留这组身体比例。如果 VRChat 里的白球对不上模型关节，请用「游戏偏移」调整。
onboarding-wizard-adjust = 现在调整游戏偏移
onboarding-wizard-finish = 完成向导
onboarding-home-start = 我准备好了！

## Tracker connection setup
onboarding-connect_tracker-title = 连接追踪器
onboarding-connect_tracker-description = 在下方输入您的 Wi-Fi 信息并提交一次。此后您通过 USB 连接的每个追踪器都会自动使用该凭据。
onboarding-connect_tracker-learn_more = 了解更多
onboarding-connect_tracker-issue-serial = QAQ 我在连接时遇到问题！
onboarding-connect_tracker-usb = USB 追踪器
onboarding-connect_tracker-tracker_mac_name = Wi-Fi 追踪器（{ $suffix }）
onboarding-connect_tracker-tracker_port_name = USB 追踪器（{ $port }）
onboarding-connect_tracker-network_profile-ignore = 我已配置好防火墙，知道自己在做什么
onboarding-connect_tracker-waiting_first_title = 正在等待首个追踪器
onboarding-connect_tracker-waiting_first_desc = 请通过 USB 插入一个追踪器以开始。
onboarding-connect_tracker-scan_results_title = 选择网络并输入密码
onboarding-connect_tracker-scan_results_desc = 在左侧输入您的 Wi-Fi 凭据以连接追踪器。
onboarding-connect_tracker-all_caught_up = 全部处理完成，随时可插入更多追踪器
onboarding-connect_tracker-shake_tip = 不确定哪个是哪个？晃动追踪器即可看到它在列表中高亮显示。
onboarding-connect_tracker-close = 关闭
onboarding-connect_tracker-connection_status-serial_init = 正在连接到串口设备
onboarding-connect_tracker-connection_status-obtaining_mac_address = 正在获取追踪器的 MAC 地址
onboarding-connect_tracker-connection_status-provisioning = 正在发送 Wi-Fi 凭据
onboarding-connect_tracker-connection_status-connecting = 正在发送 Wi-Fi 凭据
onboarding-connect_tracker-connection_status-looking_for_server = 正在寻找服务器
onboarding-connect_tracker-connection_status-connection_error = 无法连接到 Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = 未找到到服务器
onboarding-connect_tracker-connection_status-done = 已连接到服务器
onboarding-connect_tracker-connection_status-no_serial_log = 无法从追踪器获取串口日志
onboarding-connect_tracker-connection_status-no_serial_device_found = 无法通过USB找到追踪器
onboarding-connect_tracker-connection_error-desc = 请确认 Wi-Fi 名称和密码输入正确，且 2.4GHz 网络处于开启状态。
onboarding-connect_tracker-could_not_find_server-desc = 追踪器已连接至 Wi-Fi，但在局域网内未能找到 { -app-name } 服务器，请检查防火墙设置。
onboarding-connect_serial-error-modal-no_serial_log = 追踪器开关是否打开？
onboarding-connect_serial-error-modal-no_serial_log-desc = 请确保追踪器已经开启并连接到电脑

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] 没有已连接的追踪器
    *[other] { $amount } 个追踪器已连接
    }
onboarding-connect_tracker-setting_up = 正在配网（{ $amount }）
onboarding-connect_tracker-next = 所有的追踪器都连接好了

## Tracker assignment setup
onboarding-assign_trackers-title = 分配追踪器
onboarding-assign_trackers-description = 选择每个追踪器的佩戴位置。点击您想放置追踪器的身体部位。
onboarding-assign_trackers-drag_description = 点击部位分配追踪器。拖到空位可移动，拖到另一台追踪器上可互换。
onboarding-assign_trackers-reset_assignments = 重置所有分配

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned = { $assigned }/{ $trackers } 个追踪器已分配
onboarding-assign_trackers-all_assigned-title = 所有追踪器已分配完毕！
onboarding-assign_trackers-all_assigned-description = 您已准备好进入下一步
onboarding-assign_trackers-no_trackers-title = 未连接追踪器
onboarding-assign_trackers-no_trackers-description = 连接追踪器后即可开始分配身体部位
onboarding-assign_trackers-no_trackers-connect = 连接追踪器
onboarding-assign_trackers-show_all = 显示所有身体部位
onboarding-assign_trackers-show_all-short = 显示全部部位
onboarding-assign_trackers-tap_modal-title = 轻拍分配
onboarding-assign_trackers-tap_modal-description = 轻拍要分配的追踪器两下，或按一次按钮。您也可以直接从列表中拖放追踪器。
onboarding-assign_trackers-tap_modal-cancel = 取消
onboarding-assign_trackers-mobile-idle_title = 还有 { $remaining } 个追踪器待分配
onboarding-assign_trackers-mobile-idle_hint = 点击身体上的部位，或打开下方列表
onboarding-assign_trackers-mobile-idle_hint-open = 选择一个追踪器，再点击身体上对应的部位
onboarding-assign_trackers-mobile-choose_tracker = 为“{ $part }”选择追踪器
onboarding-assign_trackers-mobile-choose_tracker-hint = 或直接轻拍身上的追踪器两下
onboarding-assign_trackers-mobile-choose_tracker-current = 当前：{ $tracker }
onboarding-assign_trackers-mobile-choose_spot = 为“{ $tracker }”选择位置
onboarding-assign_trackers-mobile-choose_spot-hint = 请点击上方身体图中的部位
onboarding-assign_trackers-mobile-unassign = 取消分配“{ $part }”
onboarding-assign_trackers-role-controller = 手柄
onboarding-assign_trackers-role-fallback = 回退
onboarding-assign_trackers-tab-body = 身体
onboarding-assign_trackers-tab-fingers = 手指
onboarding-assign_trackers-tab-toes = 脚趾
onboarding-assign_trackers-side-right = 右
onboarding-assign_trackers-side-left = 左

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = 身体侧

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = 镜像显示
onboarding-assign_trackers-finger-thumb = 拇指
onboarding-assign_trackers-finger-index = 食指
onboarding-assign_trackers-finger-middle = 中指
onboarding-assign_trackers-finger-ring = 无名指
onboarding-assign_trackers-finger-little = 小指
onboarding-assign_trackers-toes-middle = 中间脚趾
onboarding-assign_trackers-toe-big = 大脚趾
onboarding-assign_trackers-toe-index = 二脚趾
onboarding-assign_trackers-toe-middle = 中脚趾
onboarding-assign_trackers-toe-ring = 四脚趾
onboarding-assign_trackers-toe-little = 小脚趾
onboarding-assign_trackers-joint-distal = 远节
onboarding-assign_trackers-joint-intermediate = 中节
onboarding-assign_trackers-joint-proximal = 近节
onboarding-assign_trackers-joint-metacarpal = 掌骨

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = 已分配“{ $part }”，但您还需要分配“{ $missing }”！

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required = { $parts } 仍需要分配追踪器

## Tracker mounting method choose
onboarding-choose_mounting = 选择佩戴校准方式

# Multiline text
onboarding-choose_mounting-description = 佩戴方向校准用于确定您身上的追踪器的朝向。

## Mounting method
mounting_method_modal-title = 您希望如何校准追踪器佩戴方向？
mounting_method_modal-description = 佩戴方向校准用于修正追踪器绑在身上的朝向，稍后也可在设置中更改。

# Italicized text
mounting_method-preparation = 跨步和姿势校准前，请先站直并执行完整重置。
mounting_method-recommended = 推荐
mounting_method-select = 选择
mounting_method-step = 跨步校准
mounting_method-step-description = 先向前迈一步。引导式校准可能会提示你做其他动作。
mounting_method-step-needs_positional_head = 需要 VR 头显或支持空间定位的追踪器。
mounting_method-pose = 姿势校准
mounting_method-pose-description = 保持滑雪姿势以校准追踪器。
mounting_method-manual = 手动佩戴
mounting_method-manual-description = 手动为每个追踪器选择佩戴朝向。

## Tracker step mounting setup
onboarding-step_mounting-title = 跨步佩戴校准
onboarding-step_mounting-description = 为了让追踪器正常工作，我们需要校准每个追踪器的佩戴方向，使其与物理佩戴朝向一致。
onboarding-step_mounting-step-title = 跨步佩戴校准
onboarding-step_mounting-step-0 = 1. 点击“佩戴校准”按钮。
onboarding-step_mounting-step-1 = 2. 左脚先向正前方迈一步，右脚跟上，与左脚并排。双脚与髋同宽，双臂自然下垂，站直不动。

## Step mounting calibration
step_mounting-title = 跨步佩戴校准

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = 左脚先向正前方迈一步，右脚跟上，与左脚并排。双脚与髋同宽，双臂自然下垂，站直不动。
step_mounting-instructions-RECORDING = 停稳后请保持静止，正在记录数据。
step_mounting-instructions-NEED_MORE_MOVEMENT = 按提示完成下一个动作，恢复直立、双臂自然下垂，然后保持静止。
step_mounting-instructions-PROCESSING = 请稍候，正在计算佩戴方向偏移…
step_mounting-status-WAITING_FOR_MOVEMENT = 正在等待移动…
step_mounting-status-RECORDING = 正在记录跨步动作…
step_mounting-status-NEED_MORE_MOVEMENT = 请再走一步或退回原位…
step_mounting-status-PROCESSING = 正在处理…
step_mounting-status-DONE = 完成！
step_mounting-status-ERROR_NO_DATA = 未检测到移动，请重试。
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = 动作测得的方向不一致。请按示范完成动作，保持朝向不变，恢复直立后重试。
step_mounting-status-ERROR_TIMEOUT = 等待移动超时，请重试。
step_mounting-cancel = 取消
step_mounting-close = 关闭
step_mounting-recording = 最近 8 次校准的传感器数据仅保存在本机。请在日志文件夹中查找 step-*.tsv。
step_mounting-open-error = 无法打开日志文件夹。
step_mounting-next = 下一步
step_mounting-retry = 重试
step_mounting-intro = 向前迈一步，校准追踪器的佩戴方向。若信息不足，系统会逐个提示需要补充的动作。
step_mounting-quick-intro = 面向正前方，站稳后等待开始提示。开启音效时，你会听到提示音。左脚先向前迈一步，右脚跟上，与左脚并排。双脚与髋同宽，双臂自然下垂，站直不动。无需再做其他动作。
step_mounting-quick-partial = 只有缺少可用数据的追踪器保留了原来的佩戴方向。请选择“引导式”重试。
step_mounting-space = 留出舒适迈步和抬臂的空间，并始终处于头显可追踪的区域内。
step_mounting-stance = 双脚平行、与髋同宽，身体直立，双臂自然下垂，目视前方。保持静止，等到提示后再动。
step_mounting-ready = 可以开始。点击开始时请保持直立站姿。
step_mounting-checking = 正在检查追踪器和头显是否就绪…
step_mounting-keep-facing = 始终面向同一方向，动作中不要转头查看屏幕。
step_mounting-prepare-next = 下一个动作
step_mounting-prepare-repeat = 刚才的动作没识别清楚，请准备再做一次
step_mounting-countdown = 保持静止，{ $seconds } 秒后开始
step_mounting-start-now = 现在开始
step_mounting-repeat-now = 现在请再做一次
step_mounting-motion-Stand-title = 直立站稳，保持静止
step_mounting-motion-Stand-description = 双脚平行、与髋同宽，脚掌平放，双臂自然下垂，目视前方。等到下一个提示后再动。
step_mounting-motion-Step-title = 舒适地迈出一步
step_mounting-motion-Step-description = 左脚先向正前方迈一步，右脚跟上，与左脚并排。双脚与髋同宽，双臂自然下垂，站直不动。
step_mounting-side-warning = 检测到右侧先动。如果你先迈的是左脚，请检查这些追踪器的分配。
step_mounting-side-arm = 下次迈步仍是右侧先动时自动对调
step_mounting-side-disarm = 取消自动对调
step_mounting-side-swapped = 已对调左右两侧。请先完整重置，再重新校准。
step_mounting-side-undo = 撤销对调
step_mounting-motion-Step-again = 刚才的位移不足以测量。保持朝向不变，在安全的前提下再舒适地向前或向后迈一步，双脚并排站好，然后保持静止。
step_mounting-motion-Bend-title = 浅屈膝一次
step_mounting-motion-Bend-description = 双脚平行、双臂下垂，直立站稳片刻。轻轻屈膝，让膝盖朝脚尖正前方前移（避免外八），脚跟贴地。站直后再停稳片刻。
step_mounting-shin-weak = 小腿方向尚不明确
step_mounting-shin-next-run = 下次校准时，始终面向前方。屈膝时让小腿随膝盖朝脚尖方向前倾，脚跟贴地，动作前后都要直立站稳片刻。
step_mounting-motion-Heels-title = 抬起并放下脚跟
step_mounting-motion-Heels-description = 脚趾贴地，双脚慢慢踮起一次，稍停后一起放下。站稳一秒，等下一条提示。
step_mounting-motion-Arms-title = 双臂伸直向前抬起
step_mounting-arm-stance = 完整重置和迈步时，双臂垂在身体两侧，手腕伸直，尽量不要摆臂。
step_mounting-motion-Arms-description = 保持手腕伸直，双臂向正前方平举到肩高，不要向两侧展开。再把双臂放回身体两侧，站稳不动。
step_mounting-motion-Lean-title = 躯干向前倾
step_mounting-motion-Lean-description = 双脚平放，从髋部向前倾斜躯干，不要转身。随后完全恢复直立，双臂下垂并保持静止。
step_mounting-replay = 重播动作
step_mounting-body-progress = 已测好的部位：{ $ready } / { $total }
step_mounting-body-results = 各部位结果
step_mounting-issue-Pending = 等待当前动作
step_mounting-issue-Missing = 暂无新数据，请重新连接此追踪器
step_mounting-issue-Gap = 连续采样不足
step_mounting-issue-Moving = 恢复直立并保持静止
step_mounting-issue-Weak = 方向尚不明确
step_mounting-issue-Inconsistent = 动作方向不一致
step_mounting-issue-Ready = 已测好，本轮保留
step_mounting-issue-Applied = 已应用
step_mounting-issue-AppliedEstimate = 已应用（估算）
step_mounting-issue-Unavailable = 未应用，追踪器或部位分配已改变
step_mounting-unapplied-Pending = 未改动，动作尚未完成
step_mounting-unapplied-Missing = 未改动，缺少追踪器新数据
step_mounting-unapplied-Gap = 未改动，连续采样不足
step_mounting-unapplied-Moving = 未改动，结束时未直立站稳
step_mounting-unapplied-Weak = 未改动，方向尚不明确
step_mounting-unapplied-Inconsistent = 未改动，测得的方向不一致
step_mounting-unapplied-Ready = 已测好，但未应用
step_mounting-unapplied-Unavailable = 未改动，追踪器或部位分配已改变
step_mounting-result-applied = 已为 { $total } 个部位中的 { $applied } 个应用佩戴校准。
step_mounting-result-partial = 已为 { $total } 个部位中的 { $applied } 个应用佩戴校准，其余保持原样。
step_mounting-result-none = 未应用任何佩戴校准。请检查有问题的部位后重新开始。
step_mounting-verify-title = 检查校准结果
step_mounting-verify-description = 先抬左膝，再抬右膝，然后分别翘起左右脚尖。检查模型上的膝盖是否朝前。若动的是另一侧，请核对左右部位分配后再校准。
step_mounting-verify-arms = 先抬左臂，再抬右臂。检查模型上同侧的手臂和手是否跟着抬起。如果动的是另一侧，请核对手臂和手的部位分配。
step_mounting-start-new = 重新开始校准
step_mounting-error-start = 无法开始佩戴校准。
step_mounting-error-cancel = 无法取消佩戴校准。
step_mounting-error-reset = 无法执行完整重置。
step_mounting-error-directions = 动作测得的方向不一致。请按示范完成动作，保持朝向不变，恢复直立后重试。
step_mounting-status-ERROR_HEAD_TRACKING = 头显追踪已变化或中断。请留在可追踪区域内，等待追踪稳定后重新开始。本轮未应用佩戴校准。
overlay-repeat-motion = 重做当前动作
overlay-retry-unapplied = 重测遗漏部位
overlay-details = 详情
overlay-next = 下一项
overlay-previous = 上一项
overlay-saving = 正在保存校准结果…
overlay-save-failed = 无法保存校准结果。
overlay-input-unavailable = 控制器不可用。请在电脑上操作。
overlay-display = 显示设置
overlay-low-battery = 电量低
overlay-pin = 固定在空间中
overlay-unpin = 跟随头部
overlay-drag = 指向悬浮面板的标题，按住扳机拖动。
overlay-distance = 距离
overlay-height = 高度
overlay-size = 大小
overlay-opacity = 不透明度
overlay-defaults = 恢复默认值
overlay-display-error = 无法保存显示设置。
overlay-action-error = 无法执行此操作。请检查设备。
overlay-swap-armed = 再做一次这一步，确认互换。
overlay-back = 返回
overlay-paused = 测量已暂停
overlay-pause = 暂停测量
overlay-resume = 继续测量
overlay-retry-save = 重新保存
overlay-height-calibration = 测量身高
settings-general-step_mounting_algorithm = 跨步校准算法
settings-general-step_mounting_algorithm-description = 选择如何根据动作判断追踪器的佩戴方向。
settings-general-step_mounting_algorithm-enhanced = 引导式
settings-general-step_mounting_algorithm-enhanced-description = 结合跨步位移与追踪器旋转，仅为尚未测好的部位提示补充动作。
settings-general-step_mounting_algorithm-quick = 快速跨步
settings-general-step_mounting_algorithm-quick-description = 只需迈一步，即可估算各追踪器的佩戴方向。即使置信度较低，也会应用估算结果。
settings-general-step_mounting_algorithm-quick-warning = 快速跨步的结果可能不够准确。
settings-general-step_mounting_algorithm-classic = 经典
settings-general-step_mounting_algorithm-classic-description = 与上游 SlimeVR 一致：在至少 3 秒窗口内二次积分加速度并比对起止位移向量。
settings-general-fk_settings-constraint_mode = 关节约束方案
settings-general-fk_settings-constraint_mode-description = 选择解剖学分轴约束或 SlimeVR 经典约束，便于在盘腿坐等场景下对比测试。
settings-general-fk_settings-constraint_mode-anatomical = 改进版（解剖学分轴）
settings-general-fk_settings-constraint_mode-anatomical-description = 解耦脚踝左右扭转与内外翻、膝盖扭转随屈膝角联动、分离肘部侧折与前臂旋转，并在贴地与 IK 后重新约束脚踝。
settings-general-fk_settings-constraint_mode-classic = 经典
settings-general-fk_settings-constraint_mode-classic-description = 与上游 SlimeVR 约束锥角一致（脚踝 55°、膝盖 65°、IK 后不再重约束脚踝）。

## Tracker manual mounting setup
onboarding-manual_mounting = 手动佩戴
onboarding-manual_mounting-description = 逐个选择追踪器，指定佩戴方向或输入角度。
onboarding-manual_mounting-next = 下一步
onboarding-manual_mounting-automatic-title = 自动校准方向
onboarding-manual_mounting-automatic-description = 这些追踪器已通过佩戴校准设定方向。选择其中一项即可手动调整其朝向。
onboarding-manual_mounting-assign_link-title = 找不到追踪器？
onboarding-manual_mounting-assign_link-description = 此处仅显示已分配到身体部位的追踪器

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = 佩戴校准
onboarding-automatic_mounting-description = 为了让追踪器正常工作，我们需要为您的追踪器校准佩戴方向，使其与实际佩戴方式对齐。
onboarding-automatic_mounting-manual_mounting = 手动设置佩戴方向
onboarding-automatic_mounting-next = 下一步
onboarding-automatic_mounting-prev_step = 上一步
onboarding-automatic_mounting-done-title = 佩戴方向已校准。
onboarding-automatic_mounting-done-description = 你的佩戴方向校准完成！
onboarding-automatic_mounting-done-restart = 再试一次
onboarding-automatic_mounting-mounting_reset-title = 佩戴重置
onboarding-automatic_mounting-mounting_reset-step-0 = 像滑雪一样屈膝半蹲，上身微微前倾。{ $feet ->
    [tiptoe] 前脚掌贴地，抬起脚跟。
    *[flat] 脚跟保持贴地。
    }{ $arms ->
    [forward] 双臂向前平举，与肩同高。
    [tpose_up] 双臂向两侧平举，与肩同高。
    [tpose_down] 双臂自然垂于体侧。
    *[back] 双肘后收，前臂朝前。
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 按下佩戴重置按钮并等待 3 秒钟，然后追踪器的佩戴方向将被重置。
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 平视前方，双脚与髋同宽，脚尖朝前。前脚掌贴地，抬起脚跟。也可以坐在椅子上做。
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. 点击“脚部校准”按钮并等待 3 秒，追踪器的佩戴方向将会重置。
onboarding-automatic_mounting-preparation-title = 准备
onboarding-automatic_mounting-preparation-v2-step-0 = 1. 按下“完全重置”按钮。
onboarding-automatic_mounting-preparation-v2-step-1 = 2. 站直并向前看，双臂放在身体两侧。
onboarding-automatic_mounting-preparation-v2-step-2 = 3. 保持姿势，直到 3 秒计时结束。
onboarding-automatic_mounting-preparation-v2-done = 完整重置仍有效。如果移动过追踪器，请站直后再重置一次。
onboarding-automatic_mounting-preparation-example-front = 站直，双腿平行，双臂自然垂于身体两侧，目视前方。
onboarding-automatic_mounting-preparation-example-side = 从侧面看保持身体笔直，不要前倾或后仰。
onboarding-automatic_mounting-preparation-example-wrong = 请勿张开双腿或双臂。
onboarding-automatic_mounting-return-home = 完成

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = 返回使用缩放比例
onboarding-manual_proportions-fine_tuning_button = 自动微调身体比例
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = 请连接 VR头戴显示器 以使用自动微调
onboarding-manual_proportions-arms_from_controllers = 按手柄位置设臂长
onboarding-manual_proportions-arms_from_controllers-tip = 点击后在倒计时结束前握持手柄水平伸直手臂，自动测量并设置大臂与小臂长度。
onboarding-manual_proportions-arms_from_controllers-disabled_tip = 请连接 VR 头戴显示器与至少一个定位手柄以测量手臂长度。
onboarding-manual_proportions-export = 导出身体比例
onboarding-manual_proportions-import = 导入身体比例
onboarding-manual_proportions-normal_increment = 正常调整
onboarding-manual_proportions-precise_increment = 精细调整
onboarding-manual_proportions-grouped_proportions = 分组身体比例
onboarding-manual_proportions-all_proportions = 所有身体比例
onboarding-manual_proportions-estimated_height = 估测用户身高

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = 返回重置教程
onboarding-automatic_proportions-title = 测量你的身体比例
onboarding-automatic_proportions-description = 为了让追踪器正常工作，我们需要了解您的骨骼长度。这个简短的校准将为您测量它们。
onboarding-automatic_proportions-prev_step = 上一步
onboarding-automatic_proportions-put_trackers_on-title = 穿戴好追踪器
onboarding-automatic_proportions-put_trackers_on-description = 为了校准你的身体比例，我们将使用你刚才分配的追踪器。戴上你所有的追踪器，你可以在右边的图中看到哪个追踪器对应哪个。
onboarding-automatic_proportions-put_trackers_on-next = 所有的追踪器都已开启！
onboarding-automatic_proportions-requirements-title = 准备工作

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = 你需要足够的追踪器以追踪脚部（通常至少为 5 个）。
    你已经穿戴好并打开追踪器和头戴设备的电源。
    你的追踪器和头戴设备都已经连接到 { -app-name } 服务器并正常工作（没有卡顿、断联等问题）。
    你的头戴设备正在向 { -app-name } 服务器回报位置信息（通常需要 SteamVR 正在运行且通过 SlimeVR 的 SteamVR 驱动连接到 { -app-name }）。
    你的追踪器正常工作并能反应实际运动（进行过完整重置和佩戴重置，踢腿、弯腰、坐下等动作时虚拟骨骼向正确的方向弯曲）。
onboarding-automatic_proportions-requirements-next = 我已阅读
onboarding-automatic_proportions-start_recording-title = 准备录制运动
onboarding-automatic_proportions-start_recording-description = 我们现在要记录一些特定的姿势和动作。这些将在下一个屏幕中提示。当按钮被按下时，准备好开始！
onboarding-automatic_proportions-start_recording-next = 开始录制
onboarding-automatic_proportions-recording-title = 录制中
onboarding-automatic_proportions-recording-description-p0 = 录制中...
onboarding-automatic_proportions-recording-description-p1 = 依次做出以下动作:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = 挺直身子站好，然后活动脖子，使头部沿逆时针或顺时针方向绕一圈；
    上半身前倾然后屈膝半蹲，保持住这个姿势不动，然后转头看向左边，再转头看向右边；
    站直身体，沿逆时针方向扭腰，使你的上半身朝向左前方，然后弯下腰，使上半身倾向左前方的地面；
    站直身体，沿顺时针方向扭腰，使你的上半身朝向右前方，然后弯下腰，使上半身倾向右前方的地面；
    扭扭腰转圈圈，就如同你在转呼啦圈一样!
    如果进度条还没走完，可以重复以上动作直到录制结束。
onboarding-automatic_proportions-recording-processing = 正在处理结果

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer = 剩余{ $time }秒
onboarding-automatic_proportions-verify_results-title = 校验结果
onboarding-automatic_proportions-verify_results-description = 检查下面的结果，它们看起来是正确的吗？
onboarding-automatic_proportions-verify_results-results = 录制结果
onboarding-automatic_proportions-verify_results-processing = 正在处理结果
onboarding-automatic_proportions-verify_results-redo = 重新录制
onboarding-automatic_proportions-verify_results-confirm = 他们是正确的！
onboarding-automatic_proportions-done-title = 身体数据已测量并保存。
onboarding-automatic_proportions-done-description = 你的身体比例校准已完成！
onboarding-automatic_proportions-error_modal-v2 = <b>警告：</b> 估算身体比例时发生错误！
    这可能是因为佩戴校准存在问题，请确保追踪器工作正常后再试一次。
    <docs>请查看文档</docs> 或加入我们的 <discord>Discord</discord> 频道寻求帮助 ^_^
onboarding-automatic_proportions-error_modal-confirm = 了解！
onboarding-automatic_proportions-smol_warning = 您配置的身高 { $height } 小于可接受的最小身高 { $minHeight }。
    <b>请重新进行测量并确保测量结果是正确的。</b>
onboarding-automatic_proportions-smol_warning-cancel = 返回

## User height calibration
onboarding-user_height-title = 你的身高是多少？
onboarding-user_height-need_head_tracker = 进行校准需要具备定位功能的头戴显示器与控制器。
onboarding-user_height-calculate = 自动计算我的身高
onboarding-user_height-error_bounds = 输入的身高过高或过低
onboarding-user_height-error_format = 输入格式有误
onboarding-user_height-next_step = 保存并继续
onboarding-user_height-manual-proportions = 手动调整躯干比例
onboarding-user_height-calibration-title = 校准进度
onboarding-user_height-calibration-RECORDING_FLOOR = 将一只手柄轻放在地面上，保持半秒。看到站立提示再起身。
onboarding-user_height-calibration-WAITING_FOR_RISE = 慢慢站直，目视前方。
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = 回到站姿并向前看
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = 确保你的头部水平
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = 不要往地面看
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = 不要往高处看
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = 手柄前端抬得太高了。放平手柄，或让前端轻触地面。
onboarding-user_height-calibration-RECORDING_HEIGHT = 站直，保持静止 1 秒。
onboarding-user_height-calibration-DONE = 完成！
onboarding-user_height-calibration-ERROR_TIMEOUT = 测量超时。请检查 VR 地面高度，确保头显和手柄都能正常追踪，再试一次。
onboarding-user_height-calibration-ERROR_TOO_HIGH = 检测到的用户身高数值过大，请重试。
onboarding-user_height-calibration-ERROR_TOO_SMALL = 检测到的用户身高数值过小。请确保在校准结束时身体站直并平视前方。
onboarding-user_height-calibration-error = 校准失败
onboarding-user_height-manual-tip = 在调整身高时，尝试不同姿势，看看骨架是否与你的身体动作匹配。
onboarding-user_height-reset-warning = <b>警告：</b> 这会将您的身体比例重置为仅基于身高的默认比例。
    您确定要执行此操作吗？

## Home
home-settings = 主界面设置
home-settings-close = 关闭
home-connection_group-wifi = Wi-Fi 追踪器
home-connection_group-driver = VR 设备
home-connection_group-vmc = VMC 追踪器
home-connection_group-vrc = VRChat OSC 追踪器
home-new_trackers-count = { $count } 个新追踪器
home-new_trackers-pill = { $count } 个新设备
home-new_trackers-add = 添加
home-new_trackers-add_all = 全部添加
home-new_trackers-adding = 连接中…
home-new_trackers-ignore = 忽略至下次启动 { -app-name }
home-new_trackers-official_board = SlimeVR 追踪器
home-no_trackers-title = 未连接追踪器
home-no_trackers-description = 连接新追踪器或开启已有的追踪器。
home-no_trackers-connect = 连接追踪器
home-no_trackers-guide = 查看设置指南

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = 实时遥测
tracker-connection-dongle_settings = 接收器设置
tracker-connection-collapse = 收起分组
tracker-connection-expand = 展开分组

## Trackers Still On notification
trackers_still_on-modal-title = 有追踪器的电源还开着
trackers_still_on-modal-description = 至少有一个追踪器的电源还开着。
    确定要退出 { -app-name } 吗？
trackers_still_on-modal-confirm = 退出 { -app-name }
trackers_still_on-modal-cancel = 等会…

## Firmware tool globals
firmware_tool-next_step = 下一步
firmware_tool-previous_step = 上一步
firmware_tool-ok = 看起来不错
firmware_tool-retry = 重试
firmware_tool-select_all = 全选追踪器
firmware_tool-loading = 加载中...

## Firmware tool Steps
firmware_tool = DIY固件工具
firmware_tool-description = 允许您配置和烧录 DIY 追踪器固件
firmware_tool-not_available = 哦不，固件工具目前不可用。稍后再来！
firmware_tool-not_compatible = 固件工具与此版本的服务端不兼容。请更新您的服务端！
firmware_tool-select_source = 选择要刷写的固件
firmware_tool-select_source-description = 选择要在电路板上刷写的固件
firmware_tool-select_source-error = 无法加载固件源代码
firmware_tool-select_source-board_type = 电路板类型
firmware_tool-select_source-firmware = 固件来源
firmware_tool-select_source-version = 固件版本
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = 开发版
firmware_tool-select_source-latest = 最新版本
firmware_tool-select_source-prerelease = 预发布版
firmware_tool-select_source-not_selected = 未选择来源
firmware_tool-select_source-no_boards = 此来源无可用的开发板
firmware_tool-select_source-no_versions = 此来源无可用的版本
firmware_tool-board_defaults = 配置电路板
firmware_tool-board_defaults-description = 设置引脚与其他和硬件相关的配置
firmware_tool-board_defaults-add = 新增

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = 移除
firmware_tool-board_defaults-reset = 恢复默认设置
firmware_tool-board_defaults-error-required = 必填字段
firmware_tool-board_defaults-error-format = 格式无效
firmware_tool-board_defaults-error-format-number = 不是数字
firmware_tool-flash_method_step = 固件烧录方式
firmware_tool-flash_method_step-description = 请选择您要使用的固件烧录方式
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = 选择无线OTA更新方式。你的追踪器将会使用Wi-Fi来更新固件。只在已设置完成的追踪器上生效。
firmware_tool-flash_method_step-ota-info = 将会使用你的Wi-Fi凭证来刷写追踪器的固件并确保一切正常。<b>我们不会存储你的Wi-Fi凭证!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = 使用USB线连接来更新你的追踪器。
firmware_tool-flashbtn_step = 按下启动/Boot按钮
firmware_tool-flashbtn_step-description = 在进入下一步之前，您需要做几件事情。
firmware_tool-flashbtn_step-board_SLIMEVR = 关闭追踪器，拆下外壳（如果有的话），使用 USB 数据线连接到计算机，然后根据您的 SlimeVR 电路板版本执行以下步骤之一：
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = 保持短接电路板正面边缘第二个矩形 FLASH 焊盘和单片机模块的金属屏蔽罩，同时打开追踪器电源。追踪器的指示灯将会短暂闪烁。
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = 保持短接电路板正面圆形 FLASH 焊盘和单片机模块的金属屏蔽罩，同时打开追踪器电源。追踪器的指示灯将会短暂闪烁。
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = 按住电路板正面的 FLASH 按钮的同时打开追踪器电源。追踪器的指示灯将会短暂闪烁。
firmware_tool-flashbtn_step-board_OTHER = 在烧录固件之前，您可能需要将追踪器置于bootloader模式。
    通常这意味着在开始固件烧录过程之前，按下板上的引导/boot按钮。
    如果固件烧录过程在开始时超时，这通常表示追踪器没有处于bootloader模式。
    请参考您的追踪器电路板的固件烧录说明，了解如何进入bootloader模式。
firmware_tool-flash_method_ota-title = 通过Wi-Fi刷写
firmware_tool-flash_method_ota-devices = 检测到的 OTA 设备：
firmware_tool-flash_method_ota-no_devices = 没有可以使用 OTA 更新的电路板，请确保选择了正确的电路板类型
firmware_tool-flash_method_serial-title = 通过USB刷写
firmware_tool-flash_method_serial-wifi = Wi-Fi 凭证：
firmware_tool-flash_method_serial-devices-label = 检测到的串口设备：
firmware_tool-flash_method_serial-devices-placeholder = 选择串口设备
firmware_tool-flash_method_serial-unknown_device = { $name }（未识别）
firmware_tool-flash_method_serial-no_devices = 未检测到兼容的串口设备，请确保追踪器已插入
firmware_tool-build_step = 构建中
firmware_tool-build_step-description = 固件正在构建中，请稍候
firmware_tool-flashing_step = 固件烧录中
firmware_tool-flashing_step-description = 正在向追踪器烧录固件，请按照屏幕上的指示操作
firmware_tool-flashing_step-warning-v2 = 除非特别指示，在固件传输过程中请勿断开或关闭追踪器，否则可能会导致您的电路板无法使用
firmware_tool-flashing_step-flash_more = 烧录更多的追踪器
firmware_tool-flashing_step-exit = 退出

## firmware tool build status
firmware_tool-build-QUEUED = 正在等待构建…
firmware_tool-build-CREATING_BUILD_FOLDER = 正在创建 build 文件夹
firmware_tool-build-DOWNLOADING_SOURCE = 正在下载源代码
firmware_tool-build-EXTRACTING_SOURCE = 正在解压源代码
firmware_tool-build-BUILDING = 正在构建固件
firmware_tool-build-SAVING = 正在保存构建结果
firmware_tool-build-DONE = 构建完成
firmware_tool-build-ERROR = 无法构建固件

## Firmware update status
firmware_update-status-DOWNLOADING = 正在下载固件
firmware_update-status-NEED_MANUAL_REBOOT-v2 = 请关闭您的追踪器，然后再重新打开
firmware_update-status-AUTHENTICATING = 正在与 MCU 验证身份
firmware_update-status-UPLOADING = 正在传输固件
firmware_update-status-SYNCING_WITH_MCU = 正在与 MCU 同步
firmware_update-status-REBOOTING = 正在重启追踪器
firmware_update-status-PROVISIONING = 正在设置 Wi-Fi 凭据
firmware_update-status-DONE = 更新完成！
firmware_update-status-ERROR_DEVICE_NOT_FOUND = 未找到设备
firmware_update-status-ERROR_TIMEOUT = 更新过程超时
firmware_update-status-ERROR_DOWNLOAD_FAILED = 无法下载固件
firmware_update-status-ERROR_AUTHENTICATION_FAILED = 无法通过 MCU 身份验证
firmware_update-status-ERROR_UPLOAD_FAILED = 无法传输固件
firmware_update-status-ERROR_PROVISIONING_FAILED = 无法设置 Wi-Fi 凭据
firmware_update-status-ERROR_UNSUPPORTED_METHOD = 更新方式不被支持
firmware_update-status-ERROR_UNKNOWN = 未知错误

## Dedicated Firmware Update Page
firmware_update-title = 固件更新
firmware_update-devices = 可用设备
firmware_update-devices-description = 请选择要更新到最新版本 SlimeVR 固件的追踪器
firmware_update-no_devices = 请确保您要更新的追踪器已打开并连接到 Wi-Fi！
firmware_update-changelog-title = 更新至{ $version }
firmware_update-looking_for_devices = 正在寻找要更新的设备...
firmware_update-retry = 重试
firmware_update-update = 更新选定的追踪器
firmware_update-exit = 退出

## Tray Menu
tray_menu-show = 显示窗口
tray_menu-hide = 隐藏窗口
tray_menu-quit = 退出 { -app-name }

## First exit modal
tray_or_exit_modal-title = 选择关闭按钮的功能

# Multiline text
tray_or_exit_modal-description = 你可以选择在按下关闭按钮时，是退出 { -app-name } 服务器，还是仅将窗口最小化至任务栏图标。
    你也可以在设置-交互界面中修改这个选项
tray_or_exit_modal-radio-exit = 退出 { -app-name }
tray_or_exit_modal-radio-tray = 最小化至任务栏
tray_or_exit_modal-submit = 保存
tray_or_exit_modal-cancel = 取消

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = VRChat设置警告
vrc_config-page-desc = 这里列出了与 { -app-name } 不兼容的 VRChat 设置。请根据警告在 VRChat 中调整相应选项。
vrc_config-page-help = 找不到设置信息？
vrc_config-page-help-desc = 请查阅 <a>此处的说明文档</a>
vrc_config-page-big_menu = 追踪与IK（大菜单）
vrc_config-page-big_menu-desc = 大菜单中与IK相关的设置
vrc_config-page-wrist_menu = 追踪与IK（手上菜单）
vrc_config-page-wrist_menu-desc = 手上菜单（小菜单）中与IK相关的配置
vrc_config-on = 开
vrc_config-off = 关
vrc_config-setting_name = VRChat设置名称
vrc_config-recommended_value = 推荐值
vrc_config-current_value = 当前值
vrc_config-mute = 消除警告
vrc_config-mute-btn = 消除
vrc_config-unmute-btn = 取消消除
vrc_config-legacy_mode = 使用旧版IK解算
vrc_config-disable_shoulder_tracking = 禁用肩膀追踪
vrc_config-tracker_model = 全追追踪器模型
vrc_config-avatar_measurement_type = 虚拟形象测量
vrc_config-calibration_visuals = 显示全追校准范围
vrc_config-user_height = 用户真实身高
vrc_config-spine_mode = 全追脊柱模式
vrc_config-spine_mode-UNKNOWN = 未知
vrc_config-spine_mode-LOCK_HIP = 锁定髋部
vrc_config-spine_mode-LOCK_HEAD = 锁定头部
vrc_config-spine_mode-LOCK_BOTH = 两者都锁定
vrc_config-tracker_model-UNKNOWN = 未知
vrc_config-tracker_model-AXIS = 十字轴
vrc_config-tracker_model-BOX = 方盒
vrc_config-tracker_model-SPHERE = 球体
vrc_config-tracker_model-SYSTEM = 系统模型
vrc_config-avatar_measurement_type-UNKNOWN = 未知
vrc_config-avatar_measurement_type-HEIGHT = 身高
vrc_config-avatar_measurement_type-ARM_SPAN = 臂展

## Error collection consent modal
error_collection_modal-title = 我们可以收集错误信息吗？
error_collection_modal-subtitle = 分享错误报告能帮助我们更快发现和修复问题。
error_collection_modal-change_later = 您稍后可在设置的“行为”页面中更改此选项。
error_collection_modal-confirm = 我同意
error_collection_modal-cancel = 还是算了

## Crash screen
crash_screen-title = 出错了
crash_screen-description = 界面发生崩溃，重新加载通常可以解决。如需反馈此问题，请附上下方的错误 ID。
crash_screen-event_id = 错误 ID：{ $id }
crash_screen-copy = 复制错误 ID
crash_screen-reload = 重新加载

## Tracking checklist section
tracking_checklist = 追踪检查清单
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = 确认身高与身体比例
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = 当前按默认身高 1.65 米估算，填入实际身高有助于减少脚底悬空或滑步。
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = 设置身高与比例
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = 游戏偏移未生效
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = 游戏偏移已开启，但游戏骨架比例和绑定点微调都已关闭。
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = 检查游戏偏移
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = 请在游戏中重新校准
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = 追踪点位置已更改，请在 VRChat 或其他 SteamVR 游戏中重新校准全身追踪。
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = 知道了
tracking_checklist-settings = 追踪检查清单设置
tracking_checklist-settings-close = 关闭

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = 收起检查清单
tracking_checklist-expand = 展开检查清单
tracking_checklist-status-incomplete = 准备工作未完成
tracking_checklist-status-partial = 你有 { $count } 个警告！
tracking_checklist-status-complete = 已经准备好使用 { -app-name }！
tracking_checklist-MOUNTING_METHOD = 选择佩戴校准方式
tracking_checklist-MOUNTING_METHOD-desc = 选择如何校准追踪器在您身上的佩戴方向。
tracking_checklist-MOUNTING_METHOD-settings_desc = 当您尚未选择佩戴校准方法时显示。
tracking_checklist-MOUNTING_CALIBRATION = 进行佩戴校准
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = 当您的追踪器需要进行佩戴校准时显示。
tracking_checklist-FEET_MOUNTING_CALIBRATION = 进行脚部佩戴校准
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = 当您的脚部追踪器需要进行佩戴校准时显示。
tracking_checklist-FULL_RESET = 进行完整重置
tracking_checklist-FULL_RESET-desc = 有些追踪器需要进行重置
tracking_checklist-FULL_RESET-settings_desc = 当部分追踪器需要执行完整重置时显示。
tracking_checklist-STEAMVR_DISCONNECTED = 连接到 SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR 未运行，或您尚未将头显连接到 SteamVR。
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = 当 SteamVR 未运行或 SlimeVR 驱动未加载时显示。
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = 由于上次 SteamVR 崩溃，SlimeVR 驱动已被 SteamVR 拦截。
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = SlimeVR 驱动在 SteamVR 设置中被禁用了。
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = 未安装 SlimeVR 驱动。
tracking_checklist-STEAMVR_DISCONNECTED-open = 启动 SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = 启用驱动
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = 已启用驱动。请手动启动 SteamVR；如果已在运行，请重启 SteamVR。
tracking_checklist-STEAMVR_HANDS_ENABLED = 已启用虚拟手部追踪器
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = 你已经启用了SteamVR的虚拟手部追踪器。这会导致SteamVR和游戏中的按键输入无法使用。
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = 当手部被路由到 SteamVR / Monado 并可能替代真实手柄输入时显示。
tracking_checklist-STEAMVR_HANDS_ENABLED-go = 禁用手部路由
tracking_checklist-STEAMVR_OSC_TRACKERS = 检查 SteamVR 和 OSC 输出
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = SteamVR 驱动已连接。如果只用 SteamVR 追踪，请关闭 OSC 追踪器，避免 VRChat 出现重复的追踪器。
tracking_checklist-STANDABLE_INSTALLED = 已安装 Standable
tracking_checklist-STANDABLE_INSTALLED-desc = Standable 与 { -app-name } 同时使用时经常导致追踪异常。建议在 Steam 中彻底卸载 Standable 以避免问题。
    在 Steam 中卸载 Standable 前请先关闭 SteamVR。
tracking_checklist-STANDABLE_INSTALLED-settings_desc = 检测到已安装 Standable 时显示，因为它经常导致 { -app-name } 追踪异常。
tracking_checklist-TRACKERS_REST_CALIBRATION = 校准追踪器
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = 您尚未执行追踪器校准。请将（黄色高亮显示的）追踪器放置在平稳表面上，并静置数秒。
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = 当您的追踪器仍需静置在平稳表面进行校准时显示。
tracking_checklist-TRACKER_ERROR = 追踪器出现错误
tracking_checklist-TRACKER_ERROR-desc = 有追踪器发生错误，请重启黄色高亮标记的追踪器。
tracking_checklist-TRACKER_ERROR-settings_desc = 当有追踪器报告错误并需要重启时显示。
tracking_checklist-VRCHAT_SETTINGS = 调整 VRChat 设置
tracking_checklist-VRCHAT_SETTINGS-desc = VRChat 的设置有问题！这会影响到在 VRChat 中使用 { -app-name } 的体验。
tracking_checklist-VRCHAT_SETTINGS-settings_desc = 当您的 VRChat 设置可能影响追踪效果时显示。
tracking_checklist-VRCHAT_SETTINGS-open = 前往 VRChat 警告页面
tracking_checklist-UNASSIGNED_HMD = 头显未分配为头部追踪器
tracking_checklist-UNASSIGNED_HMD-desc = 请将 VR 头显分配为头部追踪器。
tracking_checklist-UNASSIGNED_HMD-settings_desc = 当您的 VR 头显尚未分配到头部时显示。
tracking_checklist-NETWORK_PROFILE_PUBLIC = 更改网络配置文件类型
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] 您当前的网络配置文件为“公用”（{ $adapters }）。
    这可能导致 { -app-name } 无法正常工作。
    <PublicFixLink>点击此处查看修复方法。</PublicFixLink>
    *[many] 您有多个网络适配器被设为“公用”：
    { $adapters }
    这可能导致 { -app-name } 无法正常工作。
    <PublicFixLink>点击此处查看修复方法。</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = 打开控制面板
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = 当网络适配器被设为“公用”（可能阻止追踪器连接）时显示。
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = 调整持续校准设置
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = 启用持续校准以减少 6 轴 IMU 航向漂移
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = 当尚未启用持续校准时显示。
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = 打开持续校准设置
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = 启用 VRChat OSC 追踪数据
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = 已连接到 VRChat，但未回传头部和手部追踪数据。请在 VRChat 设置中打开 OSC 追踪数据开关。<OscTrackingLink>查看开启方法。</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = 当已连接到 VRChat 但未回传头部和手部追踪数据时显示。
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = 前往 VRChat OSC 设置
tracking_checklist-ignore = 忽略
preview-recenter_mocap = 重置动捕中心
preview-disable_render = 禁用预览
preview-disabled_render = 预览已禁用
preview-render_mode = 切换渲染模式
preview-reset_camera = 重置视角
preview-tracking = 3D 追踪预览
preview-camera_controls = 按方向键旋转视角，按住 Shift 再按方向键平移。用加号和减号键缩放，按 Home 键重置视角。
toolbar-mounting_calibration = 佩戴校准
toolbar-mounting_calibration-pick_method = 选择佩戴校准方式
toolbar-mounting_calibration-default = 身体
toolbar-mounting_calibration-feet = 脚部
toolbar-mounting_calibration-toes = 脚趾
toolbar-mounting_calibration-fingers = 手指
toolbar-drift_reset = 漂移重置
toolbar-assigned_trackers = { $count } 个已分配的追踪器
toolbar-unassigned_trackers = { $count } 个未分配的追踪器

## Native app
titlebar-restore = 还原窗口
navbar-checklist = 检查清单
navbar-more = 更多
navbar-vr_mode = VR 模式
sidebar-skeleton = 3D 骨架
sidebar-skeleton-unavailable = 无法显示骨架预览
sidebar-resize = 调整右侧栏宽度
settings-sidebar-resize = 调整设置菜单宽度
proportions-preview-resize = 调整 3D 预览宽度
sidebar-hide = 隐藏右侧栏
sidebar-show = 显示右侧栏
bvh-save_path = BVH 文件路径
home-connection_group-hid = HID 追踪器
home-connection_group-dongle = 接收器 #{ $id }
home-no_assigned_trackers-title = 未分配追踪器
home-no_assigned_trackers-description = 分配追踪器后，它们就会显示在此列表中。
tracker-table-column-signal = 延迟 / 信号强度
tracker-connection-rssi_series = { $tracker } · 信号强度
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = 暂无近期无线数据
tracker-continuous_calibration-locked = 持续校准已锁定
tracking_checklist-FIRMWARE_UPDATE = 更新追踪器固件

## Native settings
settings-section-select = 选择设置页面
settings-host-feature_unavailable = 此设备不支持{ $feature }。
settings-host-service_unavailable = 此设备未提供设置服务。
settings-profiles-active_badge = 当前使用
settings-profiles-no_active = 未选择档案
settings-interface-behavior-start_on_boot = 登录时启动
settings-interface-behavior-performance = 性能
settings-interface-behavior-fast_mode = 高刷新模式
settings-interface-behavior-fast_mode-description = 提高实时界面的刷新频率。
settings-home-trackers = 显示追踪器
settings-home-trackers-assigned = 已分配的追踪器
settings-home-trackers-all = 全部追踪器
settings-keybinds-delay_ms = 延迟（毫秒）
settings-keybinds-edit = 编辑
settings-keybinds-empty = 暂无可绑定快捷键的操作。
settings-keybinds-record = 录制快捷键
settings-keybinds-unbound = 未绑定
settings-tracking-filtering-description = 在减少抖动和降低追踪延迟之间取得平衡。
settings-tracking-position_constraints = 位置与约束
settings-trackers-calibration_group = 磁力计与校准
settings-trackers-calibration_mode = 校准方式
settings-trackers-drift_compensation = 漂移补偿
settings-value-seconds = { $label }（秒）
settings-resets-delays = 重置延迟
settings-resets-delays-description = 重置前留出时间摆好姿势。
settings-resets-tap = 敲击重置
settings-resets-tap-description = 在支持的追踪器上启用敲击重置。
settings-routing-cell-fixed = 固定
settings-routing-cell-na = 不适用
settings-routing-output-driver_short = 驱动
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = 发送头部数据
settings-osc-vrchat-send_toes = 发送脚趾数据
settings-osc-vrchat-use_oscquery = 使用 OSCQuery 自动发现
settings-osc-vmc-avatar-pick = 选择模型（.vrm 或 .glb）…
settings-osc-vmc-avatar-clear = 清除模型
settings-osc-vmc-avatar-none = 未加载 VRM 虚拟形象
vrc_config-badge-matches = 符合建议
vrc_config-badge-muted = 已忽略
vrc_config-badge-review = 待检查
vrc_config-empty = 没有要检查的设置。
settings-serial-auto = 自动
settings-serial-baud = { $baud } 波特
settings-serial-connect_tracker = 通过 USB 连接设备并在控制台中选择它。
settings-serial-connection_failed = 设备控制台连接失败
settings-serial-device_disconnected = 所选追踪器已断开。
settings-serial-device_info = 设备信息
settings-serial-factory_reset-confirm = 将“{ $tracker }”恢复出厂设置？
settings-serial-factory_reset-loss = 此操作会清除追踪器的 Wi-Fi 信息和校准数据。
settings-serial-unavailable = 此设备不支持设备控制台。
settings-serial-waiting_output = 等待控制台输出。
settings-logs-level-all = 所有级别
settings-logs-level-trace = 跟踪
settings-logs-matches_empty = 所选级别没有日志。
settings-logs-unavailable = 此设备不支持实时日志。
settings-config-title = 配置
settings-config-description = 查看当前配置，或打开配置文件所在的文件夹。
settings-config-inspect = 查看 JSON
settings-config-refresh = 刷新 JSON
settings-config-hide = 隐藏 JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = 显示 { -app-name }
tray-quit = 退出 { -app-name }
tray-tooltip = { -app-name } 服务器
exit_warning-title = 仍有追踪器处于连接状态
exit_warning-description = 当前有 { $count } 个追踪器已连接。关闭 { -app-name } 将停止追踪。
exit_warning-confirm = 仍然退出
exit_warning-minimize = 最小化到托盘
exit_warning-cancel = 取消
exit_warning-disable = 以后不再提示追踪器仍已连接
settings-continuous_calibration-unavailable = 不可用
settings-continuous_calibration-use_pose = 启用此姿势
settings-continuous_calibration-reset_pose = 重置姿势
settings-continuous_calibration-hide_poses = 隐藏静息姿势选项
settings-continuous_calibration-loading = 正在加载持续校准设置…
settings-continuous_calibration-settings_unavailable = 持续校准设置不可用。
settings-continuous_calibration-save_error = 无法保存持续校准设置。
settings-continuous_calibration-debug-report = 诊断报告
settings-continuous_calibration-debug-copied = 已复制
settings-continuous_calibration-debug-copy_requested = 已请求复制
settings-continuous_calibration-debug-copy_failed = 无法复制，请手动选中报告进行复制。
settings-continuous_calibration-debug-no_corrections = 尚未报告追踪器校正数据。
settings-continuous_calibration-recorder-get_into_position = 请摆好姿势
settings-continuous_calibration-recorder-cancelled = 姿势录制已取消。
settings-continuous_calibration-recorder-unavailable = 姿势录制不可用。
settings-continuous_calibration-recorder-already_running = 已有姿势录制正在进行中。
settings-continuous_calibration-recorder-start_error = 无法开始姿势录制。
settings-continuous_calibration-recorder-cancel_error = 无法取消姿势录制。
tracking_checklist-checking = 正在检查追踪设置…
tracking_checklist-status-checking = 检查中
tracking_checklist-status-clear = 无需操作
tracking_checklist-status-required = 必需
tracking_checklist-status-blocked = 受前置步骤阻塞
tracking_checklist-status-warning = 建议
tracking_checklist-muted_session = 本次会话已忽略
tracking_checklist-muted_permanent = 已永久忽略
tracking_checklist-mute_session = 本次会话忽略
tracking_checklist-mute_permanent = 永久忽略
tracking_checklist-muted_steps = 已忽略步骤（{ $count }）
tracking_checklist-muted_empty = 没有已忽略的步骤。
tracking_checklist-permanent_unavailable = 永久忽略不可用。本次会话忽略将在退出后失效。
tracking_checklist-error-open_network = 无法打开网络设置。
tracking_checklist-error-run_action = 无法执行此操作。
tracking_checklist-error-save_mute = 无法保存该检查项忽略设置。
vr_mode-unavailable_count = 不可用：{ $count }
vr_mode-status_summary = 追踪器状态概览
onboarding-assign_trackers-update_error = 无法更新追踪器分配。
onboarding-assign_trackers-stale = 追踪器或当前配置文件已变更，请重新选择追踪器。
onboarding-assign_trackers-replace_title = 替换分配到“{ $part }”的追踪器？
onboarding-assign_trackers-replace_desc = { $tracker } 将取消分配。
onboarding-assign_trackers-replace_confirm = 替换追踪器
onboarding-assign_trackers-changed = 已分配的追踪器已变更，请重新选择身体部位。
onboarding-assign_trackers-reset_desc = 所有已分配的追踪器都将取消分配。
onboarding-save_error = 无法保存设置，请重试。
onboarding-confirm_error = 无法打开确认对话框。
onboarding-wifi-unavailable = 当前会话不支持通过 USB 配置 Wi-Fi。
onboarding-wifi-generic_error = 无法通过 USB 配置追踪器。
onboarding-wifi-password_min = 请输入至少 8 字节密码，或留空以连接开放网络。
calibration-unit-metric = 公制（厘米）
calibration-unit-imperial = 英制（英尺、英寸）
calibration-height-measure_vr = 在 VR 中测量
calibration-height-measured = 身高已测量并应用。
calibration-height-no_progress = 已请求身高校准，尚未收到实时进度。
calibration-height-manual = 手动输入身高
calibration-height-feet = 英尺
calibration-height-inches = 英寸
calibration-height-cm = 厘米
calibration-height-apply = 应用身高
calibration-height-unavailable = 当前会话无法应用手动输入的身高。
calibration-height-devices_required = 在 VR 中测量需要能追踪位置的头显和至少一只手柄。
calibration-height-replace_title = 替换自定义身体比例？
calibration-height-replace_desc = 按身高缩放将用基于身高的默认比例替换您的自定义骨骼长度。
calibration-height-replace_confirm = 替换比例
calibration-height-apply_error = 无法应用您的身高。
calibration-height-start_error = 无法开始身高校准。
calibration-height-cancel_error = 无法取消身高校准。
calibration-height-standing = 身高
calibration-height-eye = 站立眼高
calibration-height-estimated = 估算值
calibration-height-manual_source = 手动输入
calibration-height-measured_source = VR 实测
calibration-height-unknown = 来源未知
calibration-height-from_skeleton = 按骨架推算
calibration-height-tip = 先在 VR 中测量，或输入站立身高。
calibration-height-clear = 清除身高
calibration-height-save = 保存显示值
calibration-height-scale_standing = 按身高缩放
calibration-height-scale_eye = 按眼高缩放
calibration-height-scale_warning = 将改用身高估算眼高，并按现有比例等比缩放骨架。
calibration-height-reset_title = 重置骨长？
calibration-height-eye_saved = 已测得眼高，骨架已按比例缩放对齐。
calibration-height-skeleton = 骨架身高
calibration-height-macro_hip = 胯高
calibration-height-macro_hip_hint = 锁定眼高，在腿长与躯干之间分配长度。
calibration-height-macro_knee = 膝高
calibration-height-macro_knee_hint = 锁定总腿长，调整大腿与小腿分配。
calibration-height-eye_details = 眼高与校准详情
calibration-height-eye_locked = 站立身高仅作参考，骨架继续沿用已保存的眼高。
calibration-height-use_standing_estimate = 改用身高估算
calibration-height-eye_mismatch = 骨架眼高（{ $skeletonCm } cm）与已保存眼高（{ $eyeCm } cm）不一致。
calibration-height-match_eye = 对齐骨架到眼高
calibration-height-adopt_skeleton_eye = 采纳骨架眼高
calibration-height-reset_standard = 恢复标准体型
calibration-height-open_game_offsets = 游戏偏移
calibration-height-symptoms_title = 哪里不对？
calibration-height-symptom_1 = 站直时脚悬空或穿地
calibration-height-symptom_2 = 直腿前倾时脚前后滑
calibration-height-symptom_3 = 半蹲或坐下时脚前后滑
calibration-height-symptom_4 = 预览里脚很稳，只有游戏模型对不上
calibration-guide-title = 身体比例怎么调？
calibration-guide-output_active = 游戏偏移已生效
calibration-guide-physical-title = 按真实体型调整
calibration-guide-physical = 先测量或输入身高，再依次调胯高、膝高，最后测臂长。换模型时保留这些数据。
calibration-guide-game-title = 在 VRChat 中对齐模型
calibration-guide-game = 在游戏偏移中选好脚部锚点。进入 VRChat 全身校准，依次调游戏骨架的腿、躯干和手臂，白球对准模型关节后再扣扳机确认。
calibration-guide-points-title = 微调单个绑定点
calibration-guide-points = 如果某个白球始终偏离固定距离，再微调对应的绑定点。需要时可单独为这个模型保存。
calibration-guide-height-title = 确定身高
calibration-guide-height = 在 VR 中测量眼高，或输入站立身高。
calibration-guide-legs-title = 核对腿长
calibration-guide-legs = 用手柄做三点测腿，或先调胯高，再调膝高。调整时眼高不变。
calibration-guide-arms-title = 测量臂长
calibration-guide-arms = 双手握住手柄自然展开，测量臂长，让手肘追踪更准确。
calibration-guide-advanced = 用软尺实测或导入数据时选手动微调。AutoBone 可以根据录制的动作估算各段骨长。
calibration-guide-hip_fix = 直腿前倾时脚往前滑，调低胯高。
calibration-guide-knee_fix = 半蹲时脚往前滑，调高膝高。
calibration-proportions-tab_scaled = 身高与腿长（推荐）
calibration-proportions-tab_manual = 手动微调
calibration-proportions-tab_auto = 自动录制（AutoBone）
calibration-quick_measure-open = 手柄快测腿长
calibration-quick_measure-title = 手柄快测腿长（地面 → 膝外侧 → 胯外侧）
calibration-quick_measure-desc = 用同一只手柄的主体（追踪中心附近）对准各部位并尽量保持相近握姿。可以转身；倾角差 20° 以内最佳，20°–35° 仍会保留结果并给出提示。
calibration-quick_measure-use_room_floor = 直接使用 SteamVR 房间地面（免弯腰触地）
calibration-quick_measure-use_room_floor_hint = 房间地面已校准准确时，可直接以 0 cm 作为地面，站着只测膝盖和胯部两点。
calibration-quick_measure-room_floor_active = 房间地面（0.0 cm）
calibration-quick_measure-step_floor = 1. 地面
calibration-quick_measure-step_floor_hint = 自然握持手柄，将手柄主体/追踪环中心平齐靠近地面。
calibration-quick_measure-step_knee = 2. 膝盖外侧
calibration-quick_measure-step_knee_hint = 站直，用同一握姿将手柄同一部位平齐对准膝盖外侧关节线。
calibration-quick_measure-step_hip = 3. 胯部外侧
calibration-quick_measure-step_hip_hint = 保持相近握姿，平齐对准胯外侧股骨大转子凸起处。
calibration-quick_measure-capture = 采样
calibration-quick_measure-capture_again = 补采一次核验
calibration-quick_measure-undo_last = 撤销上次
calibration-quick_measure-clear_step = 重测
calibration-quick_measure-captured_count = 已采 { $count } 次
calibration-quick_measure-live_tilt_ok = 当前握姿倾角差：{ $tiltDeg }° · 良好
calibration-quick_measure-live_tilt_warn = 当前握姿倾角差：{ $tiltDeg }° · 略有偏斜（仍可采样）
calibration-quick_measure-live_tilt_bad = 当前握姿倾角差：{ $tiltDeg }° · 偏斜过大（超 35°）
calibration-quick_measure-preview_title = 测量预览（锁定当前眼高）
calibration-quick_measure-soft_warn_badge = 建议核对
calibration-quick_measure-inferred_torso = 躯干（按眼高推算）
calibration-quick_measure-tilt_summary = 最大握姿倾角差：{ $tiltDeg }°
calibration-quick_measure-warn_tilt = 握姿倾角变化了 { $tiltDeg }°（超过 20°），可能引入约 1–2 cm 误差。若右侧骨架比例合适可直接应用，或重测该点。
calibration-quick_measure-warn_spread = 同点多次采样相差 { $spreadCm } cm（已取中位数）。可直接使用，或补采/重测提高精度。
calibration-quick_measure-apply = 应用胯高与膝高
calibration-quick_measure-applied = 已应用手柄测得的胯高与膝高。
calibration-quick_measure-error_tilt = 手柄倾角偏离了 { $tiltDeg }°（上限 35°），请将手腕调回接近基准握姿后重测。
calibration-quick_measure-error_spread = { $point }多次采样相差 { $spreadCm } cm（上限 3.0 cm），请撤销上次或重测该点。
calibration-quick_measure-error_controller = 请使用与触地时同一只手柄。
calibration-quick_measure-error_implausible = 测得高度与当前眼高不匹配，请确认地面和触点位置后重试。
calibration-quick_measure-error_no_controller = 未读取到手柄追踪位置，请确认手柄可见后重试。
calibration-quick_measure-error_tracking = 当前无法读取手柄追踪数据，请检查头显和手柄连接。
calibration-quick_measure-error_orientation = 无法读取手柄姿态，请保持手柄稳定后重试。
calibration-quick_measure-point_knee = 膝盖外侧
calibration-quick_measure-point_hip = 胯部外侧
calibration-quick_measure-a11y_capture = 采样：{ $point }
calibration-quick_measure-a11y_cancel = 取消采样 { $point }（还剩 { $seconds } 秒）
calibration-quick_measure-a11y_clear = 清除 { $point } 采样
calibration-quick_measure-arms_only_note = 手柄测臂仅估算大臂与小臂长度，不测肩宽。
calibration-autobone-keep_skeleton = 保持骨架身高
calibration-autobone-keep_desc = 关闭后会根据动作估算眼高，不改变已保存的身高。
calibration-autobone-eye_updated = 应用后将保存估算眼高 { $heightCm } 厘米。
calibration-autobone-eye_fallback = 动作幅度不足以估算眼高，已保留原值。
calibration-proportions-grouped = 分组与比例
calibration-proportions-precise = 精确长度
calibration-proportions-adjust_ratios = 调整比例：{ $group }
calibration-proportions-ratios_desc = 调整某一项比例将在不改变该组总长度的前提下重新分配组内其他骨骼长度。
calibration-proportions-reset_title = 重置身体比例？
calibration-proportions-reset_desc = 您的自定义骨骼长度将被替换为当前身高的默认值。
calibration-proportions-reset_button = 恢复默认值…
calibration-proportions-import = 导入 JSON…
calibration-proportions-export = 导出 JSON…
calibration-proportions-empty = 当前配置文件尚未报告身体测量数据。
calibration-proportions-grouped_hint = 调整整组骨骼的总长度，或调整组内各段的比例分配。
calibration-proportions-precise_hint = 以厘米为单位输入各项骨骼长度。
calibration-proportions-editing_unavailable = 当前会话不支持编辑身体比例。
calibration-proportions-save_error = 无法保存此测量值。
calibration-proportions-reset_error = 无法重置身体比例。
calibration-proportions-import_error = 无法导入 body-proportions.json。
calibration-proportions-export_error = 无法导出 body-proportions.json。
calibration-proportions-export_title = 导出身体比例
calibration-proportions-export_format = 导出格式
calibration-proportions-export_format_current = 当前骨架
calibration-proportions-export_format_v21 = v21（旧版）
calibration-proportions-export_saved = 已保存至 { $path }。
calibration-proportions-import_applied = 已应用身体比例。
calibration-proportions-import_converted = 已转换并应用身体比例。旧版头部、控制器和追踪器偏移在当前骨架中没有对应项，改用当前骨架的几何设置。
calibration-proportions-export_v21_note = v21 会将腰部分段和脚踝高度合并为旧版长度，无法保留独立的腰部比例和脚踝支点。
calibration-measured_heights-title = 输入实测关键高度（胯高 / 膝高）
calibration-measured_heights-desc = 输入卷尺测得的地面到关节高度（厘米），保留颈长与踝高，自动换算大腿、小腿与躯干长度。
calibration-measured_heights-hip = 胯高
calibration-measured_heights-knee = 膝高
calibration-measured_heights-eye = 眼高
calibration-measured_heights-preview = 大腿 { $thighCm } 厘米 · 小腿 { $shinCm } 厘米 · 躯干 { $torsoCm } 厘米
calibration-measured_heights-invalid = 请检查输入数值：膝高须低于胯高、胯高须低于眼高，且换算后的大腿、小腿与躯干长度须在有效范围内。
calibration-measured_heights-apply = 应用实测高度
calibration-measured_heights-reset = 重置输入
calibration-measured_heights-applied = 已将实测高度应用至大腿、小腿与躯干。
calibration-autobone-unavailable_desc = 当前会话暂不可运行 AutoBone 优化。
calibration-autobone-alternative = 请使用身高自动缩放骨架，或手动调整各项骨骼尺寸。
calibration-autobone-scaled = 按身高缩放
calibration-autobone-readiness-title = 追踪器就绪状态
calibration-autobone-intro = 如果膝盖朝向不对，请先做佩戴校准。身高设错也会影响比例估算。
calibration-autobone-beta_badge = 测试版
calibration-autobone-beta_notice = 自动微调目前仍处于测试阶段，估算效果可能不佳。建议优先使用「身高与腿长」或「手动调整」，并在 VR 比对中核对结果。
calibration-autobone-readiness-ready = 所有必需追踪器已稳定传输数据，可以开始录制。
calibration-autobone-readiness-not_ready = 请检查头部位置和旋转（Driver 或 OSC），并为躯干、左右大腿和左右小腿分配追踪器。不能使用 VMC 整套骨架。
calibration-autobone-readiness-head_pos = 头部位置
calibration-autobone-readiness-head_rot = 头部旋转
calibration-autobone-readiness-torso = 躯干追踪器
calibration-autobone-readiness-legs = 双侧大腿与小腿
calibration-autobone-readiness-paused = 请先恢复追踪，再开始 AutoBone。
calibration-autobone-readiness-busy = 请等待身高测量或佩戴校准完成后再开始。
calibration-autobone-preserve_height-label = 保持当前身高不变
calibration-autobone-preserve_height-desc = 身高准确时请保持开启。若身高有误，可先更正，或关闭此选项尝试根据动作估算身高。应用前请核对结果。
calibration-autobone-guide-title = 录制步骤（40 秒）
calibration-autobone-guide-step_1 = 1. 站直，目视前方，保持静止 4 秒。
calibration-autobone-guide-step_2 = 2. 保持双脚脚跟贴地，先浅蹲两次，再双腿尽量伸直分别朝左膝、右膝方向前倾。
calibration-autobone-guide-step_3 = 3. 恢复起始站姿，保持静止直到录制结束。
calibration-autobone-start = 开始录制
calibration-autobone-recording-title = 正在录制动作
calibration-autobone-cue-timer = 还剩 { $seconds } 秒
calibration-autobone-recording-knees = 保持脚跟贴地慢慢浅蹲两次，每次蹲完站直。
calibration-autobone-recording-left = 双腿尽量伸直，以胯为轴朝左膝方向前倾，再站直。
calibration-autobone-recording-right = 双腿尽量伸直，以胯为轴朝右膝方向前倾，再站直。
calibration-autobone-recording-lower = 保持脚跟贴地再稍蹲低一点，再做一次直腿前倾，然后慢慢站直。
calibration-autobone-recording-repeat = 再做两次浅蹲，脚跟贴地。
calibration-autobone-recording-return = 恢复刚开始的站姿，双脚留在原地。
calibration-autobone-recording-phase-startNeutral = 站直，目视前方，双脚平放，保持静止。
calibration-autobone-recording-phase-endNeutral = 保持静止，直到录制结束。
calibration-autobone-recording-timer = { $elapsed } / { $total } 秒
calibration-autobone-recording-frames = 已同步 { $frames } 帧
calibration-autobone-recording-coverage = 头部高度变化 { $hmdCm } cm · 两膝中较小的屈膝幅度 { $kneeDeg }°
calibration-autobone-recording-torso = 躯干前倾 { $torsoDeg }°
calibration-autobone-recording-finish_early = 提前结束录制
calibration-autobone-processing-title = 正在优化身体比例
calibration-autobone-processing-step = 第 { $step } / { $total } 轮 · 踝点 RMS { $rmsCm } cm
calibration-autobone-review-title = 核对 AutoBone 测量结果
calibration-autobone-review-weak = 部分长度主要按常见比例估算，或已达到允许的上下限。如果与实际不符，请检查身高和佩戴方向后重新录制。
calibration-autobone-review-subtitle = 对比调整前后的脚部滑动估算值，数值越小越好。点击“应用比例”后才会保存。
calibration-autobone-review-contact = 估算的脚踝位置有偏差，身体比例不准也可能造成这种情况。若双脚一直在原地，核对结果后即可应用；若挪过脚，请重新录制。
calibration-autobone-summary-hip = 胯高（总腿长）
calibration-autobone-summary-knee = 膝高（小腿）
calibration-autobone-summary-reliable = 可信
calibration-autobone-summary-recheck = 建议重测
calibration-autobone-review-details = 查看 { $count } 项骨骼明细
calibration-autobone-metric-fk_slide-label = 本次录制纯 FK 端点滑移（不含显示滤波与 IK）
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = 估计踝点偏移（固定踝高假设）
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm（P90 { $p90Cm } cm）
calibration-autobone-metric-samples-label = 录制覆盖度
calibration-autobone-metric-samples-value = 有效 { $usable } / { $total } 帧 · { $bands } 个脊柱自由段
calibration-autobone-height-updated = 估计站立身高：{ $heightCm } cm（点击应用时将同步保存）。
calibration-autobone-height-fallback = 本次动作对眼高约束不足，已自动回退为保持当前身高不变。
calibration-autobone-support-dataDriven = 数据驱动
calibration-autobone-support-bandCoupled = 按整段估算
calibration-autobone-support-priorGuided = 按常见比例估算
calibration-autobone-support-clamped = 已达上下限
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm（{ $deltaCm } cm）
calibration-autobone-apply = 应用比例
calibration-autobone-redo = 重新录制
calibration-autobone-discard = 放弃结果
calibration-autobone-applied = 已将 AutoBone 比例应用到当前档案。
calibration-autobone-retry = 重试
calibration-autobone-dismiss = 关闭
calibration-autobone-action_error = 无法完成该 AutoBone 操作。
calibration-autobone-failure-title = AutoBone 未能完成
calibration-autobone-failure-WorkerUnavailable = AutoBone 后台工作线程不可用。
calibration-autobone-failure-MissingTrackers = 录制期间必需的头部、躯干或腿部追踪器中断。
calibration-autobone-failure-InterruptedByReset = 录制因执行骨架重置而中断。
calibration-autobone-failure-InterruptedByPause = 录制因追踪暂停而中断。
calibration-autobone-failure-InterruptedByConfigChange = 因配置文件或追踪器分配变更，AutoBone 状态已重置。
calibration-autobone-failure-SourceChanged = 录制期间追踪器来源发生切换或重连。
calibration-autobone-failure-HmdTrackingUnstable = 检测到头显位置跳变，请确认追踪稳定后重试。
calibration-autobone-failure-InsufficientData = 有效姿势不足。请检查追踪器连接，录制开始和结束时都要站稳。
calibration-autobone-failure-InsufficientMovement = 动作幅度不足。双膝一起弯曲，在舒适的范围内再蹲低一点。
calibration-autobone-failure-HighResidual = 调整后估算的脚踝位置偏差仍然较大，改善不足。请核对身高和追踪器佩戴方向后重新录制。
calibration-autobone-failure-FkRegression = 用新比例回放这段动作时，脚部滑动反而更大，已保留原比例。请核对身高和佩戴方向后再试。
calibration-autobone-failure-InfeasibleBounds = 这组动作与当前身高和骨骼长度不匹配。请先核对身高和脚踝高度。
calibration-autobone-failure-NumericalFailure = 无法算出稳定的比例。请先试着浅蹲，确认预览中双膝都向前弯，再重新录制。
calibration-autobone-failure-Cancelled = AutoBone 校准已取消。
calibration-autobone-failure-WorkerFailed = AutoBone 后台计算发生意外失败。
calibration-mounting-blocker-full_reset = 请站直并目视前方，在开始佩戴校准前先执行一次完整重置。
calibration-mounting-blocker-no_trackers = 在开始佩戴校准前，请先连接并分配至少一个活跃追踪器。
calibration-mounting-blocker-positional_head = 跨步校准需要支持位置追踪的 VR 头显或头部追踪器。
calibration-mounting-auto_hint = 开始倒计时并保持姿势直到倒计时结束。
calibration-mounting-fingers = 手腕保持平直，手指沿前臂方向伸直。
calibration-mounting-toes = 脚趾伸直贴地，不要蜷曲。
glove_calibration-title = 手套校准
glove_calibration-prepare = 请先执行完整重置，再校准手指佩戴方向。接下来的两步会同时采集所有正在追踪的手。
glove_calibration-trackers = 同一只手需要手腕和至少一个指节的追踪数据。请检查追踪器的连接和分配。
glove_calibration-open-hint = 第 1 步，共 2 步。张开手，伸直手指，保持到倒计时结束。
glove_calibration-open = 采集张手姿势
glove_calibration-fist-hint = 第 2 步，共 2 步。握紧拳头，保持到倒计时结束。采集成功后会保存校准结果。
glove_calibration-fist = 采集握拳姿势并保存
glove_calibration-clear-hint = 清除当前用户双手的手套校准数据？清除后需要重新采集两种姿势。
glove_calibration-clear = 清除校准
glove_calibration-cleared = 已清除手套校准数据。
glove_calibration-saved = 已应用手套校准。临时追踪器的校准仅在本次会话中有效。
glove_calibration-recapture = 请重新采集张手姿势，两次采集使用同一组追踪器。
glove_calibration-bend = 手指弯曲幅度不足。请握紧拳头后重试。
calibration-mounting-front = 正面
calibration-mounting-side = 侧面
calibration-mounting-feet_detail = 脚部特写
calibration-mounting-alignment = 平视前方，不要低头看脚。双脚与髋同宽，两膝间距与双脚一致，膝盖朝向脚尖。
calibration-mounting-live = 我的姿势
calibration-mounting-step_hint = 开始前请面朝前方站立不动。随后笔直向前迈出一步并停下保持静止，等待系统计算追踪器朝向。
calibration-mounting-step_start = 开始跨步校准
calibration-mounting-step_canceled = 跨步校准已取消。
calibration-mounting-step_no_progress = 已请求跨步校准，尚未收到实时进度。
calibration-mounting-manual-no_orientation = 未报告朝向
calibration-mounting-manual-hint = 聚焦方向后可使用方向键选择，或直接输入自定义角度。
calibration-mounting-manual-gamepad_hint = 使用方向键或手柄十字键选择方向，确认以应用。
calibration-mounting-manual-custom_yaw = 自定义偏航角（度）
calibration-mounting-manual-apply = 应用朝向
calibration-mounting-manual-keep = 姿势校准和跨步校准时保留此朝向
calibration-mounting-manual-fixed = 朝向已固定
calibration-mounting-manual-unfixed = 未固定
calibration-mounting-manual-fixed_hint = 姿势校准和跨步校准将跳过此追踪器。
calibration-mounting-manual-unfixed_hint = 下次姿势校准或跨步校准可更新此朝向。
calibration-mounting-manual-assign_first = 请先将此追踪器分配到身体部位，再调整佩戴朝向。
calibration-mounting-manual-lock_current = 固定当前朝向
calibration-mounting-manual-unlock = 解除固定
calibration-mounting-manual-unavailable = 当前会话不支持修改佩戴朝向。
calibration-mounting-manual-save_error = 无法保存佩戴朝向。
calibration-mounting-select_error = 无法选择佩戴校准方式。
tracker-detail-unavailable = 追踪器已不可用
tracker-detail-hardware_radio = 硬件与无线信息
tracker-detail-voltage = 电池电压
tracker-detail-charging = 充电中
tracker-detail-rssi = 信号强度 (RSSI)
tracker-detail-mcu = 微控制器 (MCU)
tracker-detail-enable_mag_first = 请先在“追踪器”设置中启用磁力计。
tracker-detail-save_offset = 保存偏移
tracker-detail-forget_unavailable = 不支持移除 Wi-Fi 设备。
tracker-detail-extra_unavailable = 其他追踪器控制项不可用。
tracker-detail-info_error = 无法加载追踪器信息。
tracker-detail-telemetry_error = 无法加载追踪器遥测数据。
dongle-detail-unavailable = 接收器已不可用
dongle-detail-save_name = 保存名称
dongle-detail-rename_unavailable = 不支持重命名此接收器。
dongle-detail-info_error = 无法加载接收器信息。
dongle-detail-paired_unavailable = 已配对追踪器详情不可用。
dongle-detail-telemetry_error = 无法加载接收器遥测数据。
dongle-detail-tracker_details = 追踪器详情
firmware-update-title = 固件更新
firmware-update-description = 通过 Wi-Fi 或 USB 更新兼容的追踪器。在更新完成前请保持设备通电并连接。
firmware-update-unavailable = 此主机不支持固件更新。
firmware-update-available = 可用更新
firmware-update-checking = 正在检查已连接追踪器的兼容版本…
firmware-update-none = 已连接的追踪器没有可用更新。
firmware-update-local_file = 选择本地固件 (.bin)…
firmware-update-local_selected = 已选固件镜像：{ $name }
firmware-update-unknown_version = 未知版本
firmware-update-version_change = { $current } → { $available }
firmware-update-queue_selected = 加入更新队列
firmware-update-queue_title = 更新队列
firmware-update-retry = 重试
firmware-transport-ota = ESP OTA（TCP 端口 { $port }）
firmware-transport-serial = 串口（{ $port }）
firmware-stage-queued = 排队中
firmware-stage-downloading = 正在下载固件
firmware-stage-connecting = 正在连接
firmware-stage-authenticating = 正在验证
firmware-stage-waiting-for-bootloader = 等待进入引导程序
firmware-stage-uploading = 正在上传
firmware-stage-verifying = 正在校验固件
firmware-stage-rebooting = 正在重启追踪器
firmware-stage-provisioning = 正在配置 Wi-Fi
firmware-stage-complete = 已完成
firmware-stage-failed = 失败
firmware-tool-intro = 为您的追踪器主板和 IMU 构建或选择固件，然后通过支持的连接方式刷入。
firmware-tool-unavailable = 此主机不支持固件构建与刷写。
firmware-tool-step-configure = 配置
firmware-tool-step-build = 构建
firmware-tool-step-target = 选择设备
firmware-tool-step-flash = 刷写
firmware-tool-current = （当前）
firmware-tool-board_imu = 主板与 IMU
firmware-tool-loading_sources = 正在加载固件源…
firmware-tool-reload_sources = 重新加载固件源
firmware-tool-no_sources = 没有可用的固件源。
firmware-tool-choose_source = 选择固件源
firmware-tool-choose_board = 选择主板
firmware-tool-choose_imu = 选择 IMU
firmware-tool-build_button = 构建固件
firmware-tool-select_local_bin = 选择本地 .bin 固件…
firmware-tool-back_configure = 返回配置
firmware-tool-retry_build = 重试构建
firmware-tool-choose_device = 选择设备
firmware-tool-built_image = 已准备固件：{ $label }
firmware-tool-no_targets = 未找到兼容目标。请通过 USB 连接主板或开启支持 OTA 的追踪器。
firmware-tool-boot_button_hint = 刷写前请按主板上的 Boot 按钮进入引导加载模式。
firmware-tool-unknown_board_hint = 无法通过此端口检测主板型号，请确认已连接的主板与固件镜像匹配。
firmware-tool-wifi_after_flash = 刷写后配置 Wi-Fi
firmware-tool-wifi_usb_hint = Wi-Fi 凭据仅通过 USB 发送给追踪器，不会发送到构建服务。
firmware-tool-keep_powered = 刷写过程中请保持设备通电并连接。
firmware-tool-change_config = 更改配置
firmware-tool-flash_wifi = 通过 Wi-Fi 刷写
firmware-tool-flash_usb = 通过 USB 刷写
firmware-tool-retry_flash = 重试刷写
firmware-tool-build_another = 构建其他固件

# Diagnostic charts

charts-history_window = 历史时间窗口
charts-now = 现在
charts-no_samples = 当前时间窗口内无采样数据
charts-latest_samples = 最新采样
charts-seconds_ago = { $seconds } 秒前
charts-telemetry_unavailable = 实时遥测不可用
charts-telemetry_waiting = 正在等待追踪器遥测数据
charts-receiver_unavailable = 接收器遥测不可用
charts-receiver_waiting = 正在等待接收器遥测数据
charts-rotation_euler = { $label }（欧拉角）
charts-gyro_mag = 陀螺仪 / 磁力计
charts-radio_rssi_loss = 无线信号强度 / 丢包率
charts-min_max = 最小/最大
charts-series_loss = 丢包率
charts-column_gap = 丢包间隔
charts-packet_gaps = 数据包间隔与丢包
charts-no_receiver_history = 暂无接收器历史记录
charts-no_gaps = 当前窗口内未观测到丢包间隔
charts-gaps_summary = 当前窗口内共 { $count } 次间隔 · 短条：延迟 · 长条：丢包
charts-packets_dropped = 丢包 { $count } 个
charts-no_confirmed_loss = 未确认丢包
charts-gap_timeline_label = 数据包间隔时间线，可使用方向键查看事件。
charts-observed_outage = 观测到中断
tracker-detail-assign_error = 无法更改追踪器分配。
tracker-detail-mag_error = 无法更改磁力计设置。
tracker-detail-offset_error = 无法保存骨骼偏移。
tracker-detail-forget_error = 无法移除该 Wi-Fi 追踪器。
tracker-detail-mag_unsupported = 此追踪器没有磁力计。
dongle-detail-rename_error = 无法重命名接收器。
calibration-mounting-calibrate_error = 无法执行佩戴校准。
calibration-mounting-full_reset_error = 无法执行完整重置。
calibration-mounting-countdown = 佩戴校准倒计时
calibration-mounting-stand_upright_hint = 按下前请保持直立并面向正前方。
calibration-proportions-autobone = 自动微调 (AutoBone，测试版)
settings-reset_default = 恢复默认值
preview-enable_render = 启用 3D 预览
preview-hidden_click_to_enable = 点击重新开启 3D 预览
tracker-rotation-raw = 原始旋转
tracker-rotation-output = 输出旋转
tracker-settings-model_preview-hide = 隐藏
tracker-settings-model_preview-show = 显示 3D 预览
widget-skeleton_visualizer-pause = 暂停
widget-skeleton_visualizer-resume = 继续
onboarding-assign_trackers-undo = 撤销
onboarding-assign_trackers-reset_confirm_count = 将取消全部 { $count } 个已分配追踪器的绑定，重置后可随时点击“撤销”恢复。
onboarding-assign_trackers-reset_undone = 已恢复上一次分配。

# SlimeVR Config Import & Serial Console Controls
official-import-title = 从 SlimeVR 导入配置
official-import-description = 导入身体比例、追踪器分配、佩戴朝向、持续校准开关和 OSC/VMC 输出设置。SlimeVR v21 独立版和 Steam 版请选择 vrconfig.yml，v22 独立版请使用包含 global.json 的配置目录。
official-import-rescan = 重新扫描
official-import-choose_file = 选择文件…
official-import-file_too_large = 所选配置文件过大，无法读取。…
official-import-mode-new_profile = 导入为新配置文件
official-import-mode-new_profile_desc = 新建并切换到独立的导入配置文件，而不覆盖当前正在使用的配置文件。
official-import-profile_name = 新配置文件名称
official-import-profile_name_placeholder = 已导入
official-import-detected_heading = 检测到的 SlimeVR 配置
official-import-detected_scanning = 正在扫描标准 SlimeVR 配置目录…
official-import-detected_empty = 未在标准目录检测到 SlimeVR 配置。请选择 vrconfig.yml 或 v22 JSON 文件，或在下方输入配置目录路径。
official-import-badge-classic = vrconfig.yml (格式 { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = 导入
official-import-path_placeholder = 输入 vrconfig.yml 或 SlimeVR v22 配置文件夹路径…
official-import-import_path = 导入路径
official-import-summary-height = 身高 { $heightCm } cm（{ $bones } 项自定义骨骼）
official-import-summary-bones_only = { $bones } 项自定义骨骼
official-import-summary-trackers = 已分配 { $assigned }/{ $total } 个追踪器
official-import-result-title = 已导入至设置配置「{ $settingsProfile }」与用户配置「{ $userProfile }」
official-import-serial-autoscroll = 自动滚动
official-import-serial-copy = 复制
official-import-serial-copied = 已复制
official-import-serial-set_wifi = 配置 Wi-Fi…
official-import-serial-wifi_title = 通过串口配置 Wi-Fi
official-import-serial-wifi_desc = 通过 USB 串口向已连接的 ESP 追踪器发送 Wi-Fi 凭据。
official-import-serial-wifi_ssid = Wi-Fi 名称 (SSID)
official-import-serial-wifi_password = 密码

# First-close tray choice & desktop preferences
tray_first_close-title = 关闭 { -app-name }？
tray_first_close-description = 请选择关闭 { -app-name } 窗口时的行为，之后可随时在“设置 → 行为 → 关闭行为”中修改。
tray_first_close-minimize = 最小化到托盘
tray_first_close-quit = 退出 { -app-name }
tray_first_close-remember = 记住我的选择
settings-interface-behavior-close_behavior = 关闭行为
settings-interface-behavior-close_behavior-description = 选择点击主窗口关闭按钮时的操作。
settings-interface-behavior-close_behavior-ask = 每次询问
settings-interface-behavior-close_behavior-minimize = 最小化到托盘
settings-interface-behavior-close_behavior-quit = 直接退出
settings-sidebar-about = 关于
settings-sidebar-about_updates = 关于与更新
settings-about-description = 项目信息、应用更新、构建信息、免责声明与开源许可。
settings-about-project = 项目名称
settings-about-build_time = 构建时间
settings-about-git_sha = 构建提交 (SHA)
settings-about-disclaimer-title = 免责声明
settings-about-disclaimer-body = { -app-name } 是基于 SlimeVR Server 重写、修改并更名的第三方版本。本项目与 SlimeVR 无隶属关系，也未获得其认可或支持。SlimeVR 不对本版本出现的问题负责。如遇问题，请向本项目反馈。相关名称和商标归各自所有者所有。
settings-interface-behavior-gamepad_navigation = 手柄导航
settings-interface-behavior-gamepad_navigation-description = 允许已连接的游戏手柄导航 { -app-name } 界面。
settings-sidebar-maintenance = 附加组件维护
settings-maintenance-description = 管理 SteamVR 驱动、手柄快捷键和维护工具。
settings-maintenance-driver-title = SteamVR OpenVR 驱动
settings-maintenance-driver-update_failed_title = SteamVR OpenVR 驱动注册失败
settings-maintenance-driver-update_running = 退出 SteamVR 后，选择“{ firmware_tool-retry }”以安装与当前版本的 { -app-name } 匹配的驱动。
settings-maintenance-driver-update_missing = 未检测到 SteamVR 配置。请先启动一次 SteamVR，退出后选择“{ firmware_tool-retry }”，以便 { -app-name } 注册驱动。
settings-maintenance-driver-update_failed = { -app-name } 未能更新 SteamVR 驱动。
settings-maintenance-driver-update_ignore = 忽略
settings-maintenance-driver-update_ignore_hint = 如果暂不需要使用 SteamVR（例如搭配一体机通过 OSC 使用），可以选择“{ settings-maintenance-driver-update_ignore }”跳过驱动注册。之后可随时在“{ navbar-settings } → { settings-sidebar-maintenance }”中点击“{ settings-maintenance-driver-register }”手动注册。
settings-maintenance-driver-description = 无需管理员权限即可管理自带的 { -bundled-driver-name } 驱动，或在 { -bundled-driver-name } 与 SlimeVR 驱动之间切换。
settings-maintenance-steamvr-runtime = SteamVR 运行状态
settings-maintenance-driver-rust = 自带驱动（{ -bundled-driver-name }）
settings-maintenance-driver-official = SlimeVR 驱动
settings-maintenance-driver-conflict = 检测到 { -bundled-driver-name } 与 SlimeVR 驱动同时启用，建议切换为其中之一以免出现重复虚拟追踪器。
settings-maintenance-driver-actions = 驱动操作
settings-maintenance-driver-actions-description = 若 SteamVR 正在运行，驱动切换将在重启 SteamVR 后生效。
settings-maintenance-driver-register = 注册并启用
settings-maintenance-driver-unregister = 注销移除
settings-maintenance-driver-registered = 已注册
settings-maintenance-driver-version_bundled = 随附 v{ $version }
settings-maintenance-driver-version_mismatch = 已注册 v{ $registered } · 随附 v{ $bundled }
settings-maintenance-driver-register_only = 注册
settings-maintenance-driver-flatpak = 应用启动时会为原生版 Steam 和 Flatpak 版 Steam 注册驱动。注销驱动可停止自动注册。再次注册可恢复自动注册。
settings-maintenance-driver-possible_conflict = { -bundled-driver-name } 与 SlimeVR 驱动均已注册。在 SteamVR 中仅启用其中一个，以免出现重复追踪器。
settings-maintenance-driver-switch_rust = 切换为 { -bundled-driver-name }
settings-maintenance-driver-switch_official = 切换回 SlimeVR 驱动
settings-maintenance-state-running = 运行中
settings-maintenance-state-not_running = 未运行
settings-maintenance-state-enabled = 已启用
settings-maintenance-state-disabled = 已禁用
settings-maintenance-state-blocked = 已被拦截
settings-maintenance-state-not_installed = 未安装
settings-maintenance-bindings-title = SteamVR 手柄快捷键
settings-maintenance-bindings-status = 快捷键服务
settings-maintenance-bindings-autostart = 随 SteamVR 自动启用
settings-maintenance-bindings-autostart-description = 在 SteamVR 的控制器绑定中选择 { -app-name }，为重置、佩戴校准和暂停追踪分配按键。
settings-maintenance-bindings-actions = 高级诊断
settings-maintenance-bindings-start = 启动
settings-maintenance-bindings-stop = 关闭
settings-maintenance-bindings-restart = 重启
settings-maintenance-bindings-disable = 禁用
settings-maintenance-bindings-state-running = 运行中
settings-maintenance-bindings-state-waiting_for_steamvr = 等待 SteamVR
settings-maintenance-bindings-state-stopped = 已停止
settings-maintenance-bindings-state-disabled = 已禁用
settings-maintenance-bindings-state-failed = 服务异常
settings-maintenance-bindings-retry-paused = 已停止自动重试。请重启快捷键服务或 SteamVR 后再试。
settings-maintenance-bindings-unresponsive = OpenVR 无响应。如长时间未恢复，请重启 { -app-name }。
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR 未运行。启动 SteamVR 后，快捷键将自动启用。
settings-maintenance-bindings-feedback-steamvr_required = 如需手动启用快捷键，请先启动 SteamVR。
settings-maintenance-tools-title = 系统维护工具
settings-maintenance-tools-description = Windows 防火墙例外与 ESP 串口驱动需要管理员权限；为避免后台静默提权引发杀毒软件误报，相关操作将在独立可见的维护终端中按需执行。
settings-maintenance-tools-external = 外部工具入口
settings-maintenance-tools-external-description = 打开随包附带的交互式维护工具终端，或打开应用所在目录。
settings-maintenance-tools-open_script = 打开维护工具终端
settings-maintenance-tools-open_app_dir = 打开应用目录
settings-maintenance-backup-title = 备份与恢复
settings-maintenance-backup-mobile_title = 配置备份
settings-maintenance-backup-description = 将配置文件、追踪器分配和应用设置导出为便携 .zip 归档，或从之前的备份恢复。
settings-maintenance-backup-mobile_description = 从桌面端导出的便携 .zip 备份恢复你的配置文件、追踪器分配和应用设置。
settings-maintenance-backup-include_media = 包含 VRM 模型与自定义音效
settings-maintenance-backup-include_media-description = 将已保存的 VRM 虚拟形象和自定义提示音频一并加入备份归档（会增大文件体积）。
settings-maintenance-backup-actions = 配置归档
settings-maintenance-backup-actions-description = 恢复备份前会自动保存一份当前设置的安全副本。
settings-maintenance-backup-export = 导出备份 (.zip)
settings-maintenance-backup-import = 导入备份 (.zip)
settings-maintenance-backup-save_title = 导出配置备份
settings-maintenance-backup-open_title = 导入配置备份
settings-maintenance-backup-filter = 配置备份 (.zip)
settings-maintenance-backup-too_large = 所选备份超过了 { $maxMb } MB 上限。
settings-maintenance-backup-exported = 已将 { $files } 个文件导出至 { $path }。
settings-maintenance-backup-exported_count = 已导出配置备份（共 { $files } 个文件）。
settings-maintenance-backup-import-confirm_title = 恢复配置备份？
settings-maintenance-backup-import-confirm_body = 此备份创建于 { $date }（{ -app-name } { $version }），包含 { $files } 个文件（其中 { $media } 个媒体文件）。恢复前会自动备份当前设置。
settings-maintenance-backup-import-confirm_action = 恢复备份
settings-maintenance-backup-import-cancel = 取消
settings-maintenance-backup-imported = 已从备份恢复 { $files } 个文件，并已自动保存原设置的安全副本。
settings-maintenance-backup-imported_partial = 已从备份恢复 { $files } 个文件，但部分本地应用存储未能恢复：{ $error }。已自动保存原设置的安全副本。
settings-maintenance-unregister_all-title = 注销全部系统集成
settings-maintenance-unregister_all-description = 为移除当前安装做好准备：注销 SteamVR 驱动、关闭随 SteamVR 启动、关闭开机自启动，并在安全时清理 Flatpak 宿主桥接文件。你的校准数据、配置和个人文件绝不会被删除。
settings-maintenance-unregister_all-description_login_only = 为移除当前安装做好准备：关闭开机自启动。你的校准数据、配置和个人文件绝不会被删除。
settings-maintenance-unregister_all-field = 卸载前清理
settings-maintenance-unregister_all-field-description = 移除系统与 SteamVR 注册项，同时完整保留所有个人数据与配置文件。
settings-maintenance-unregister_all-action = 注销全部集成
settings-maintenance-unregister_all-confirm_title = 注销全部系统集成？
settings-maintenance-unregister_all-confirm_body = 此操作将注销 SteamVR OpenVR 驱动、关闭随 SteamVR 启动、关闭开机自启动，并在 SteamVR 关闭时清理 Flatpak 宿主桥接目录。你的用户配置文件、校准与个人数据均保持不变。
settings-maintenance-unregister_all-confirm_body_login_only = 此操作将关闭开机自启动。你的用户配置文件、校准与个人数据均保持不变。
settings-maintenance-unregister_all-confirm_action = 全部注销
settings-maintenance-unregister_all-success = 已注销全部系统集成。你的配置文件、校准和个人数据未被修改。
settings-maintenance-unregister_all-partial = 部分系统集成未能注销：{ $details }。其余步骤已完成，你的个人数据未被修改。
settings-maintenance-unregister_all-failed = 未能注销系统集成：{ $details }。你的配置文件、校准和个人数据未被修改。
settings-maintenance-unregister_all-step-driver = SteamVR 驱动
settings-maintenance-unregister_all-step-steamvr_autolaunch = 随 SteamVR 启动
settings-maintenance-unregister_all-step-launch_at_login = 开机自启动
settings-shortcuts-registration_failed = 一个或多个全局快捷键未能被系统注册。
settings-interface-behavior-start_with_steamvr = 随 SteamVR 启动
settings-interface-behavior-start_with_steamvr-description = 将 { -app-name } 注册为 SteamVR 启动叠加层应用，在 SteamVR 启动时自动启动服务器。
settings-interface-behavior-close_with_steamvr = 随 SteamVR 关闭
settings-interface-behavior-close_with_steamvr-description = 在本次会话中检测到 SteamVR 关闭后自动退出 { -app-name }。
settings-interface-behavior-steamvr_overlay = SteamVR 叠加层
settings-interface-behavior-steamvr_overlay-description = 在 SteamVR 仪表板中操作 { -app-name }，在头显中接收追踪器提醒。
settings-interface-behavior-steamvr_tracker_alerts = 追踪器离线与重连提醒
settings-interface-behavior-steamvr_tracker_alerts-description = 离线 2 秒后提醒一次，恢复连接 2 秒后再提醒一次。
settings-interface-behavior-steamvr_hid_tracker_alerts = HID 追踪器离线与重连提醒
settings-interface-behavior-steamvr_low_battery_alerts = 追踪器低电量提醒
settings-interface-behavior-steamvr_calibration_guide = VR 校准引导
settings-interface-behavior-steamvr_calibration_guide-description = 从桌面开始校准后，在头显中查看操作步骤。关闭 SteamVR 叠加层后仍可使用。

## Windows installer
installer-group-steamvr = SteamVR 集成：
installer-group-system = 系统选项（仅防火墙和 ESP 需要管理员权限）：
installer-task-steamvr_keep = 保持现有 SteamVR 驱动不变（VR 运行期间安全）
installer-task-steamvr_install = 安装 / 更新并启用 { -bundled-driver-name } 驱动（如已启用 SlimeVR 驱动则自动禁用）
installer-task-firewall = 添加 / 更新 Windows 防火墙例外
installer-task-esp = 安装 ESP USB 驱动（仅 Wi-Fi 版追踪器需要，接收器版无需安装）
installer-uninstall-title = 卸载 { -app-name }
installer-uninstall-desc = 请选择卸载 { -app-name } 时需要一并清理的附加项。默认会保留您的个人设置和校准数据。
installer-uninstall-purge-label = 删除所有个人设置与应用数据
installer-uninstall-purge-hint = 将删除校准配置、身体比例、VRM 模型、已安装插件以及以下目录中的本地数据：
installer-uninstall-firewall-label = 移除 { -app-name } Windows 防火墙规则
installer-uninstall-firewall-hint = 需要管理员权限确认。拒绝授权不会中断卸载。
installer-uninstall-continue = 卸载
installer-uninstall-purge-confirm = 确定要永久删除所有 { -app-name } 设置、校准配置、身体比例、VRM 模型与插件吗？此操作无法撤销。

## Upstream parity & quality additions
settings-serial-clear_pairing = 清除配对
settings-serial-clear_pairing-confirm = 清除“{ $tracker }”上的配对信息？
settings-serial-clear_pairing-loss = 此操作会清除该设备上保存的配对绑定信息，但不会重置其他设置。
home-sort-label = 排序方式
home-sort-default = 默认（按设备分组）
home-sort-body_part = 身体部位
home-sort-asc = 升序
home-sort-desc = 降序
tracker-warmup-label = 温度稳定状态
tracker-warmup-startup_hold-short = 请保持静止 ({ $secs }s)
tracker-warmup-startup_hold-detail = 请继续保持追踪器静止 { $secs } 秒，以便开机后陀螺仪零偏稳定。
tracker-warmup-cold_start-short = 低温冷启动
tracker-warmup-cold_start-detail = 检测到低温冷启动。请关闭追踪器，待其回温至室温后再重新开机。
tracker-warmup-warming_up-short = 预热中 ({ $mins }分钟)
tracker-warmup-warming_up-detail = 温度稳定性尚未确认（已运行 { $mins } 分钟）。仅供提示参考，不会阻塞追踪或校准。
tracker-warmup-stable-short = 温度已稳定
tracker-warmup-stable-detail = IMU 温度已趋于稳定（变化小于 0.5 °C），仅供提示参考。
settings-osc-vmc-avatar-add = 添加 VRM
settings-osc-vmc-avatar-remove = 移除 { $name }
settings-interface-appearance-date_format = 日期格式
settings-interface-appearance-date_format-description = 控制日志查看器、“关于”构建时间及固件编译日期的显示格式。
settings-interface-appearance-date_format-auto = 自动（{ $sample }）
settings-interface-sounds-custom_title = 自定义提示音
settings-interface-sounds-custom_description = 为各项提示音效选择自定义音频文件（支持 WAV、OGG、FLAC 或 MP3）。
settings-interface-sounds-default = 内置默认音效
settings-interface-sounds-choose = 选择文件
settings-interface-sounds-preview = 试听音效
settings-interface-sounds-reset = 恢复默认
settings-interface-sounds-slot-full_reset = 完全重置
settings-interface-sounds-slot-yaw_reset = 偏航重置
settings-interface-sounds-slot-mounting_reset = 佩戴朝向重置
settings-interface-sounds-slot-countdown = 倒计时提示音
settings-interface-sounds-slot-tracking_pause = 暂停追踪
settings-interface-sounds-slot-tracking_play = 恢复追踪
settings-interface-sounds-slot-mew = 重置提示音
tracker-status-fallback = 回退保持
tracker-detail-drift_rate = 偏航漂移率
tracker-detail-mounting_axis_offset = 安装轴偏角
tracker-detail-accel_calibration_anomaly = IMU 校准异常
tracker-detail-accel_calibration_anomaly_hint = 静止时检测到偏高的线性加速度残留（加速度计/陀螺仪失配），建议重新对该追踪器执行校准，或与其他追踪器互换验证。
settings-routing-fallback-label = 断线时保持躯干与腿部路由输出
settings-routing-fallback-description = 当同一链路仍有在线兄弟追踪器时，为躯干和腿部保持 SteamVR 与 VRChat OSC 输出；手臂/手肘链会自动关闭回退以交由游戏 IK 处理。
settings-general-tracker_mechanics-filtering-adaptive_smoothing = 速度自适应平滑
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = 在快速运动时减小平滑延迟，静止或慢速移动时保持稳态滤波效果。
settings-continuous_calibration-pause_not_upright-label = 非站/坐姿时暂停动态回正
settings-continuous_calibration-pause_not_upright-description = 保留静止锁定效果，但在跪姿或躺姿下暂停移动中的偏航中心回正。
settings-sidebar-diagnostics = 连接诊断
settings-diagnostics-description = 查看当前会话的实时连接健康度、采样频率、丢包、偏航漂移与断线/卡死事件记录。
settings-diagnostics-summary-title = 会话概览
settings-diagnostics-uptime = 会话运行时长
settings-diagnostics-active = 在线追踪器
settings-diagnostics-fallback = 回退输出中
settings-diagnostics-drops = 掉线与异常
settings-diagnostics-trackers-title = 追踪器连接状态
settings-diagnostics-trackers-empty = 当前会话暂未检测到追踪器。
settings-diagnostics-unavailable = 当前主机服务暂不支持连接诊断。
settings-diagnostics-frozen = 数据卡死
settings-diagnostics-metric-rssi = 信号 { $value }
settings-diagnostics-metric-ping = 延迟 { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = 丢包 { $value }
settings-diagnostics-tracker-drops = 掉线 { $count } 次
settings-diagnostics-events-title = 会话连接事件
settings-diagnostics-events-count = 显示最近 { $count } 条事件
settings-diagnostics-events-empty = 当前会话暂无断线、超时或卡死事件记录。
settings-diagnostics-clear_events = 清除事件
settings-diagnostics-reason-disconnected = 已断开
settings-diagnostics-reason-timed_out = 响应超时
settings-diagnostics-reason-error = 连接错误
settings-diagnostics-reason-occluded = 被遮挡
settings-diagnostics-reason-frozen = 旋转数据卡死
settings-diagnostics-reason-reconnected = 已重连
settings-about-licenses-title = 开源许可
settings-about-licenses-description = 查看本项目许可协议、上游 SlimeVR-Server 版权声明、内嵌字体与 OpenVR SDK 许可。
settings-about-licenses-show = 查看许可
settings-about-licenses-group-project = 本项目许可
settings-about-licenses-group-upstream = 上游与第三方许可
settings-about-licenses-copy = 复制
settings-about-licenses-copied = 已复制
settings-about-licenses-close = 关闭
settings-interface-appearance-fallback_font = 自定义回退字体
settings-interface-appearance-fallback_font-description = 以逗号分隔的字体族名称，在主界面字体缺字时按顺序回退。留空则使用默认回退栈。
settings-interface-appearance-fallback_font-placeholder = 例如 Sarasa Gothic SC, Microsoft YaHei UI
linux_udev-banner-title = 未检测到 Linux USB / HID udev 规则
linux_udev-banner-description = 缺少 /etc/udev/rules.d 权限规则时，SlimeNRF 接收器与 USB 追踪器可能无法正常打开。
linux_udev-banner-show_steps = 查看安装命令
linux_udev-banner-hide_steps = 收起命令
linux_udev-banner-dismiss = 忽略
settings-section-prev = 上一栏设置
settings-section-next = 下一栏设置
settings-pull_next-hint = 继续上拉切换到 { $section }
settings-pull_next-release = 松开切换到 { $section }
settings-pull_prev-hint = 继续下拉切换到 { $section }
settings-scroll_prev-hint = 继续向上滚动切换到 { $section }
settings-scroll_next-hint = 继续向下滚动切换到 { $section }
android-notification-connected = 已连接 { $count } 个追踪器
android-notification-idle = 未连接追踪器 · 后台运行中
android-notification-exit = 退出
android-notification-permission-title = 后台通知权限
android-notification-permission-desc = 允许通知后，{ -app-name } 在后台运行时会在 Android 通知栏显示已连接追踪器数量与「退出」按钮。
android-notification-permission-status-granted = 已允许
android-notification-permission-status-default = 未授权
android-notification-permission-status-denied = 已拒绝
android-notification-permission-request = 允许通知
android-notification-permission-open_settings = 打开应用设置
tracker-status-ok-resting = 已连接（静置中）
tracker-status-ok-entering_sleep = 已连接（即将休眠）
tracker-status-ok-calibrating = 已连接（校准中）
tracker-firmware-section-title = 固件状态
tracker-firmware-tracker_rest = 追踪器静止
tracker-firmware-fusion_rest = 融合静止
tracker-firmware-power = 电源事件
tracker-firmware-calibration = 校准状态
tracker-firmware-rest-rest = 静置
tracker-firmware-rest-not_rest = 运动
tracker-firmware-rest-unknown = 未知
tracker-firmware-fusion_rest-rest_detected = 静止
tracker-firmware-fusion_rest-not_rest_detected = 运动
tracker-firmware-fusion_rest-unknown = 未知
tracker-firmware-fusion_rest-unavailable = 不可用
tracker-firmware-power-will_wom = 即将进入运动唤醒
tracker-firmware-power-will_wom_forced = 即将进入运动唤醒（强制）
tracker-firmware-power-will_shutdown = 即将关机
tracker-firmware-power-boot = 已启动
tracker-firmware-power-wake = 已唤醒
tracker-firmware-power-will_reboot = 即将重启
tracker-firmware-power-wom_cancelled = 休眠取消
tracker-firmware-power-watchdog_reset = 看门狗复位
tracker-firmware-cal-kind-imu_zro = IMU 零偏
tracker-firmware-cal-kind-accel_poses = 加速度六面
tracker-firmware-cal-kind-mag_manual = 磁力计手动
tracker-firmware-cal-kind-mag_online = 磁力计在线
tracker-firmware-cal-kind-gyro_sens = 陀螺仪灵敏度
tracker-firmware-cal-kind-tcal_boot = 温补开机
tracker-firmware-cal-kind-tcal_runtime = 温补运行
tracker-firmware-cal-event-accepted = 已受理
tracker-firmware-cal-event-begin = 已开始
tracker-firmware-cal-event-step = 进行中
tracker-firmware-cal-event-end = 已结束
tracker-firmware-cal-event-rejected = 已拒绝
tracker-firmware-cal-outcome-success = 成功
tracker-firmware-cal-outcome-failed = 失败
tracker-firmware-cal-outcome-cancelled = 已取消
tracker-firmware-cal-outcome-skipped = 已跳过
tracker-firmware-cal-outcome-unknown = 未知
charts-avg = 均值
charts-radio_window = 无线历史时间窗口
common-unavailable = 不可用
settings-continuous_calibration-bypass-label = 绕过调整
settings-continuous_calibration-bypass-description = 暂停应用和更新修正值，方便对比校准前后的姿态。已有修正值会保留。
settings-continuous_calibration-status-badge-bypassed = 已绕过
settings-continuous_calibration-status-text-bypassed = 当前不应用航向修正，已有修正值保持不变。
settings-continuous_calibration-tracker-bypassed = 已绕过
tracker-continuous_calibration-bypassed = 持续校准已绕过
home-continuous_calibration_bypassed_banner = 持续校准已绕过调整 — 点击前往管理
tracker-firmware-fusion_backend-unknown = 融合
game-offsets-title = 游戏偏移
game-offsets-tab-proportions = 1. 游戏骨架比例
game-offsets-tab-points = 2. 绑定点微调
game-offsets-turn-on = 开启游戏偏移
game-offsets-enable-layer = 开启当前图层
game-offsets-tip-leg = 建议优先微调脚踝高度（通常往负方向）与脚踝前后偏移；模型大腿偏长时可调低膝盖高度。
game-offsets-tip-torso = 建议优先调整躯干比例（常见范围为 80% 到 90%），再按需微调胸部前后位置。
game-offsets-tip-arm = 调高肘部可缩短上臂，手腕位置不变。
game-offsets-tip-hip = 正值让髋部绑定点向上或向前移动。
game-offsets-tip-chest = 胸部白球陷入模型时，向前微调。
game-offsets-tip-knee = 上下偏移为正时，膝部绑定点靠近髋部。
game-offsets-tip-foot = 正值让脚部绑定点向上或向脚尖移动。
game-offsets-tip-elbow = 上下偏移为正时，肘部绑定点靠近肩部。
game-offsets-workflow = 1. 对齐白球 → 2. 游戏内校准 → 3. 坐下或下蹲
game-offsets-modes-conflict = 设置有冲突
game-offsets-modes-ok = 符合推荐值
game-offsets-modes-unknown = 尚未读取
game-offsets-description = 开启后，拖动滑条即可实时调整游戏中的追踪点。取消或离开此页会恢复已保存的值。
game-offsets-enabled = 启用游戏偏移
game-offsets-foot-anchor = 脚部输出锚点
game-offsets-foot-anchor-desc = 选择 SteamVR 与 VRChat 脚部追踪点在足部的位置。即使关闭游戏偏移也会生效，更改后需在游戏中重新校准。
game-offsets-foot-anchor-instep = 脚背近脚踝
game-offsets-foot-anchor-ankle = 脚踝中心（推荐）
game-offsets-foot-anchor-classic = 经典前脚掌（SlimeVR）
game-offsets-edit = 调整游戏偏移
game-offsets-hip = 髋部
game-offsets-chest = 胸部
game-offsets-knee = 膝部
game-offsets-elbow = 肘部
game-offsets-foot = 脚部
game-offsets-link = 左右联动
game-offsets-up = 上下偏移
game-offsets-forward = 前后偏移
game-offsets-knee-hint = 上下偏移为正时靠近髋部，方向跟随大腿转动。
game-offsets-elbow-hint = 上下偏移为正时靠近肩部，方向跟随上臂转动。
game-offsets-foot-hint = 基于所选脚部输出锚点进行微调，正值朝脚背上方或脚尖方向移动。
game-offsets-torso-hint = 正值沿躯干向上或向前移动。
game-offsets-reset = 重置当前点
game-offsets-reset-pair = 重置双侧
game-offsets-apply = 保存偏移
game-offsets-original = 原始点
game-offsets-draft = 预览点
game-offsets-live = 实时
game-offsets-front = 正面
game-offsets-side = 侧面
game-offsets-lift = 抬膝
game-offsets-example = 示例姿势
game-offsets-detail = 局部放大
game-offsets-unrouted = 该点未分配到游戏输出
game-offsets-invalid = 请输入 −{ $cm } 到 +{ $cm } 厘米之间的数值。
game-offsets-failed = 无法应用偏移，请重试。
game-offsets-unavailable = 连接追踪服务后可调整偏移。
game-offsets-saved = 已保存偏移，开启后才会用于游戏。
game-offsets-recalibrate = 位置已更改，请在游戏中重新校准全身追踪。
game-offsets-dirty = 有未保存的更改
game-offsets-pick = 点击骨架上的点，或用上方按钮选择部位。
game-offsets-proportions-enabled = 游戏骨架比例
game-offsets-points-enabled = 绑定点偏移
game-offsets-chain = 游戏骨架
game-offsets-arm = 手臂比例
game-offsets-arm-length = 总臂长
game-offsets-elbow-shift = 肘部位置
game-offsets-arm-hint = 适用于 VRChat 身高缩放模式。肘部位置为正时，上臂缩短，前臂等量加长，手腕位置不变。
game-offsets-arm-saved = 已保存：{ $percent }%
game-offsets-arm-reset = 重置手臂比例
game-offsets-leg = 腿部比例
game-offsets-knee-shift = 膝盖高度
game-offsets-hip-anchor = 髋部输出参考
game-offsets-hip-anchor-desc = 0% 腿根中心，50% 骨盆，100% 下腰。超过 50% 后，髋部追踪点会部分跟随下腰旋转。
game-offsets-hip-anchor-legs = 腿根中心
game-offsets-hip-anchor-pelvis = 骨盆
game-offsets-hip-anchor-waist = 下腰
game-offsets-hip-anchor-custom = 自定义
game-offsets-hip-position = 髋部参考位置
game-offsets-chest-anchor = 胸部输出参考
game-offsets-chest-anchor-desc = 选择胸部追踪点的位置后，可单独调整旋转权重。
game-offsets-chest-anchor-upper = 上胸
game-offsets-chest-anchor-center = 胸部中心
game-offsets-chest-anchor-lower = 下胸
game-offsets-chest-rotation = 下胸旋转权重
game-offsets-chest-rotation-desc = 0% 跟随上胸旋转，100% 跟随下胸旋转。
game-offsets-ankle-mode = 脚踝偏移方式
game-offsets-ankle-mode-desc = 默认偏移方向跟随小腿。只移脚部追踪点时，偏移方向跟随脚掌，膝盖位置和腿长不变。
game-offsets-ankle-mode-skeleton = 调整游戏骨架
game-offsets-ankle-mode-tracker = 只移脚部追踪点
game-offsets-ankle-height = 脚踝高度
game-offsets-ankle-shift = 脚踝前后
game-offsets-leg-length = 总腿长
game-offsets-leg-hint = 调整总腿长时，躯干会相应缩短或伸长，站立眼高不变。降低膝盖高度（−）适合大腿偏长、小腿偏短的模型，调高（+）相反：双脚落地时调整膝盖位置，屈腿或抬脚时同步调整膝盖与悬空脚踝。脚踝高度和前后的正值分别表示向上和向前偏移。
game-offsets-torso = 躯干比例
game-offsets-torso-length = 躯干总长
game-offsets-chest-shift = 胸段长度
game-offsets-shoulder-width = 肩宽
game-offsets-hip-width = 髋宽
game-offsets-chest-shift-hint = 躯干总长独立缩放上半身，不改变腿长，可同步微调髋部、膝盖和脚踝的整体高度，不会额外屈膝。胸段长度为正时加长胸段，等量缩短腰段。
game-offsets-torso-reset = 重置躯干比例
game-offsets-general = 通用比例
game-offsets-avatar = 当前模型的比例
game-offsets-avatar-save = 仅为当前模型保存
game-offsets-avatar-reveal-id = 显示完整模型 ID
game-offsets-avatar-mask-id = 打码隐藏模型 ID
game-offsets-avatar-remark = 编辑模型备注
game-offsets-avatar-remark-placeholder = 输入模型名称备注（留空清除）
game-offsets-avatar-remark-save = 保存备注
game-offsets-no-avatar = 未识别到模型，使用通用比例。
game-offsets-clear-avatar = 清除识别结果
game-offsets-clear-hint = 清除后保留已保存的比例，继续监听模型切换。
game-offsets-discarded = 模型或配置已切换，未保存的修改已取消。
game-offsets-edit-general = 编辑通用比例
game-offsets-override-kept = 保存后，当前模型仍使用自己的比例。
game-offsets-profiles = 已保存的模型比例
game-offsets-empty-profiles = 还没有保存模型比例。
game-offsets-copy = 将比例复制到草稿
game-offsets-save-all = 保存当前模型比例和共用修改
game-offsets-shared-dirty = 有未保存的共用修改
game-offsets-modes = VRChat 上次保存的设置
game-offsets-reread = 重新读取
game-offsets-modes-hint = 身高模式按真实身高缩放模型（用户真实身高与模型身高设置会影响垂直映射）。胸部追踪器的旋转在三种模式下都生效，只有同时锁定头部和髋部（Lock Both）才会采用胸部位置。
game-offsets-status-off = 未开启
game-offsets-status-active = 已生效
game-offsets-status-layers-off = 图层已关闭
game-offsets-status-layer-muted = 当前图层关闭
game-offsets-status-disabled-hint = 调整只在预览中显示。
game-offsets-status-layers-off-hint = 两个图层均已关闭，至少开启一个才能生效。
game-offsets-status-layer-muted-hint = 当前图层的调整不会发往游戏。
game-offsets-status-no-route-hint = 如果追踪点和模型关节对不上，可以微调游戏偏移。
game-offsets-status-targets = 输出目标：{ $targets }
game-offsets-scope-general = 通用
game-offsets-scope-general-for-avatar = 通用 · { $id }
game-offsets-scope-avatar = 当前模型 · { $id }
game-offsets-scope-general-overridden = 编辑通用比例 · { $id } 仍使用独立配置
game-offsets-vrc-workflow-hint = VRChat 校准顺序：先进入全身校准界面（显示白色追踪球），拖动滑条让白球贴合模型关节，再确认校准。站立时的静态偏移会被校准吸收，效果主要体现在坐、蹲、跪等姿态；校准后再调整则会相对已绑定姿态整体偏移。
game-offsets-open_proportions = 手动调整身体比例
game-offsets-leave_title = 有未保存的游戏偏移更改
game-offsets-leave_desc = 离开当前视图将放弃未保存的游戏偏移修改，是否保存后再切换？
game-offsets-leave_save = 保存并切换
game-offsets-leave_discard = 放弃并切换
game-offsets-shared = 所有模型共用图层开关和脚部输出锚点。绑定点偏移默认共用。
game-offsets-avatar-points = 当前模型独立绑定点
game-offsets-avatar-points-desc = 仅为当前模型保存绑定点偏移。关闭后恢复共用偏移。
game-offsets-leg-reset = 重置腿部比例
game-offsets-leg-adjusted = 已调整{ $side }膝位置
game-offsets-leg-fallback = 无法确定{ $side }膝位置，沿用原关节。
game-offsets-bend = 屈臂
game-offsets-reach = 伸手
game-offsets-arm-missing = { $side }手腕无定位，沿用原肘部位置。
game-offsets-arm-ambiguous = 无法确定{ $side }肘弯曲方向，沿用原肘部位置。
game-offsets-arm-gap = { $side }手腕超出游戏手臂可达范围 { $cm } 厘米，肘部已调至极限位置。
game-offsets-arm-adjusted = 已调整{ $side }肘位置
body-check-title = 在 VR 中比对骨架
body-check-stop = 结束比对
body-check-joint = 关节测量
body-check-mount = 追踪器位置
body-check-controller = 测量用手柄
body-check-knee = { $side }膝
body-check-ankle = { $side }踝
body-check-elbow = { $side }肘
body-check-wrist = { $side }腕
body-check-hip = { $side }髋
body-check-tip = 手柄接触点（厘米）
body-check-axes = 以手柄追踪原点为基准，+X 向右、+Y 向上、+Z 向后。将白点调到手柄接触身体的位置。
body-check-how = 关闭仪表板，把白点对准关节或追踪器，按下这只手柄的扳机。重新打开仪表板查看读数。
body-check-colors = 青线表示身体骨架。追踪器的估算位置用琥珀色标出，实测位置用绿色标出。
body-check-live = 实时
body-check-mark = 上次测量
body-check-values = 手柄 { $probe } 厘米 · 目标 { $target } 厘米 · 高度差 { $delta } 厘米
body-check-save = 保存追踪器位置
body-check-clear = 恢复估算位置
body-check-saved = 已使用实测位置
body-check-unavailable = 请使用 Windows 或 Linux 发行包并启用 SteamVR 驱动。
body-check-waiting = 正在等待 SteamVR 叠加层。请启动 SteamVR 并连接驱动。
body-check-head = 等待头显定位。请恢复追踪并检查 SteamVR 驱动连接。
body-check-hand = 请将所选手柄移到能被追踪的位置。
body-check-tracker = 请连接追踪器，分配到所选骨段，并完成重置。
body-check-busy = 校准结束后将恢复骨架比对。
body-check-error = 测量失败。请检查所选追踪器后重试。
body-check-physical = 物理骨架（青色）
body-check-game = 游戏骨架（粉色虚线）
body-check-bindings = 绑定点（黄色方框）
body-check-length-help = 手柄和接触点要保持一致。量四肢时，标记同侧骨段两端；量宽度时，标记双肩或两侧髋关节；量躯干时，标记上胸顶端和骨盆底端（髋部）。
body-check-repeat-help = 每个点测 3 次以上可判断稳定性，取最近 5 次的中位数。测量始终以物理骨架为准。
body-check-single = 单次测量
body-check-repeat = 已复测
body-check-stable = 稳定
body-check-unstable = 测量不一致
body-check-stats = 各端点最少测了 { $count } 次 · 最大极差 { $spread }
body-check-difference = 左右相差 { $delta }
body-check-preview = 在 VR 中预览身体比例
body-check-preview-help = 青色为当前骨架，粉色为建议骨架。关闭预览后恢复游戏骨架和绑定点的显示设置。
body-check-marked = 已标记：{ $joints }
body-check-remeasure = 请核对两端的关节标记并重新测量。
body-check-reset = 清空标记
body-check-confirm = 确认采用建议值，四肢长度同时应用于左右两侧
body-check-apply = 应用身体比例
body-check-applied = 身体比例已更新。
body-check-active = VR 比对中
body-check-panel-tab = VR 比对
body-check-preview-tab = 3D 预览
body-check-open-panel = 展开面板
body-check-hide-panel = 收起面板
body-check-distance_breakdown = 3D 距离 { $distance } 厘米 · 水平 { $horizontal } 厘米
body-check-tape = 自由测距（按住扳机）
body-check-tape-target = 测量目标骨段
body-check-tape-free = 仅自由测距（卷尺）
body-check-tape-live = 测距中（松开扳机锁定）
body-check-tape-last = 上次测距
body-check-tape-dragging = 拉距中
body-check-tape-axes = 垂直高度差 { $dy } 厘米 · 水平距离 { $horizontal } 厘米
body-check-tape-history = 最近记录
body-check-tape-how = 关闭仪表板，把白点放到起点并按住扳机，移动到终点（如髋宽、肩宽、大腿或小腿两端）后松开即可测出 3D 直线距离，头显内会同步显示连线与厘米读数。建议先调好手柄接触点，使白点落在手柄贴靠身体的位置。

## App updates
settings-about-build_number = 构建号
settings-about-updates-title = 应用更新
settings-about-updates-description = 在不中断追踪的情况下检查新的 { -app-name } 版本。
settings-about-source = { -app-name } 源码
settings-about-releases = 应用发布页
settings-about-firmware = SlimeNRF 固件
settings-about-tracker_source = 追踪器源码
settings-about-receiver_source = 接收器源码
settings-about-firmware_releases = 固件发布页
settings-about-link_failed = 无法打开链接，请复制地址。
settings-about-updates-running = 正在运行 { $version }
settings-about-updates-channel = 订阅渠道
settings-about-updates-channel-stable = 稳定版
settings-about-updates-channel-beta = 测试版
settings-about-updates-channel-nightly = 主线版
settings-about-updates-switch = 切换到 { $version }
settings-about-updates-keep = 保留当前版本
settings-about-updates-switch_install = 切换并重启
settings-about-updates-switch_hint = 无论是否切换，都会继续订阅 { $channel } 渠道。
settings-about-updates-switch_backup = 旧版本可能无法读取当前设置。切换前，{ -app-name } 会将设置和配置档案备份到 channel-backups/。
settings-about-updates-channel-deferred = 当前更新完成后将切换发布通道。
settings-about-updates-auto_check = 启动时检查更新
settings-about-updates-auto_check-description = 启动时自动检查更新，有新版本时弹窗提醒。
settings-about-updates-distribution = 安装方式
settings-about-updates-distribution-windows_installed = Windows 安装程序
settings-about-updates-distribution-standalone = 便携版压缩包
settings-about-updates-distribution-standalone_mixed = 包含用户文件的便携目录
settings-about-updates-distribution-standalone_readonly = 不可写便携位置
settings-about-updates-distribution-managed = 包管理器（{ $format }）
settings-about-updates-managed-system = 系统
settings-about-updates-distribution-mobile = 移动应用安装包
settings-about-updates-distribution-development = 开发构建
settings-about-updates-distribution-unknown = 手动安装
settings-about-updates-check = 检查更新
settings-about-updates-checking = 正在检查更新…
settings-about-updates-status-unavailable = 此构建未启用自动检查更新。
settings-about-updates-status-up_to_date = 当前已是 { $channel } 通道的最新版本。
settings-about-updates-status-no_platform = { $channel } 通道已发布 { $version }，但暂未提供适用于当前平台的安装包。
settings-about-updates-status-available = { $channel } 通道有新版本 { $version } 可用。
settings-about-updates-status-downloading = 正在下载 { $version }…
settings-about-updates-status-ready = 版本 { $version } 已校验完成，可以安装。
settings-about-updates-status-installing = 正在准备安装 { $version } 并重启…
settings-about-updates-status-failed = 更新失败：{ $reason }
settings-about-updates-notes_title = 更新日志
settings-about-updates-notes_empty = 此版本未包含更新日志。
settings-about-updates-download = 下载更新
settings-about-updates-cancel = 取消下载
settings-about-updates-retry = 重试
settings-about-updates-install_restart = 更新并重启
settings-about-updates-status-unpublished = 已订阅 { $channel } 渠道，该渠道暂未发布任何版本。
settings-about-updates-status-older = 正在运行 { $current }，{ $channel } 渠道提供的是 { $version }。请先备份设置，旧版本可能无法读取这些设置。
settings-about-updates-open_download = 打开发布页
settings-about-updates-wait = 等下一版
settings-about-updates-switch_download = 下载切换安装包
settings-about-updates-android_older = Android 可能会阻止安装。请保留当前应用，等待兼容版本。
settings-about-updates-portable_older = 请将压缩包解压到新文件夹。
settings-about-updates-manual_mixed = 此目录包含安装包之外的额外文件（{ $files }）。请下载 { $version } 并解压到新目录，以免覆盖你的文件。
settings-about-updates-manual_readonly = 应用无法在当前位置更新。请下载 { $version } 并解压到可写位置，或使用管理员权限更新。
settings-about-updates-manual_managed = 请通过 { $format } 更新。
settings-about-updates-manual_unknown = 无法识别当前目录结构，已禁用自动替换。请下载 { $version } 并解压到单独的目录。
settings-about-updates-blocked = 重启更新前请先完成正在进行的操作：{ $reason }
settings-about-updates-blocker-bvh = 正在录制 BVH
settings-about-updates-blocker-motion = 正在录制动作
settings-about-updates-blocker-calibration = 正在校准
settings-about-updates-blocker-firmware = 正在更新固件
settings-about-updates-blocker-steamvr = SteamVR 会话正在运行
settings-about-updates-confirm_trackers-title = 重启以安装 { $version }？
settings-about-updates-confirm_trackers-body = 当前已连接 { $count } 个追踪器。更新将暂停追踪并重启 { -app-name }。
settings-about-updates-confirm_trackers-confirm = 更新并重启
settings-about-updates-confirm_trackers-cancel = 继续追踪
settings-about-updates-previous_error-title = 上次更新未能完成
settings-about-updates-previous_error-dismiss = 忽略
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = 已下载 { $received }
settings-about-updates-package_status = 原生外壳 { $shellVersion }（构建 { $shellBuild }）· 更新包 { $packageVersion }（构建 { $packageBuild }）
settings-about-updates-fast_ota_badge = 快速更新
settings-about-updates-fast_ota_notice = 轻量更新包，无需运行安装程序，快速重启即可生效。
settings-about-updates-package_next_launch = 已就绪 — 将在下次启动时生效。
settings-about-updates-package_ready_notice = 更新包已下载，下次启动时将自动生效。
settings-about-updates-staged_package_notice = 来自 { $channel } 渠道的更新包 { $version } 已下载，将在下次启动时生效。
settings-about-updates-extensions_staged = 已暂存 { $count } 个扩展更新，将在下次启动时生效。
app_update-title = 软件更新
app_update-ready-title = 更新已就绪
app_update-target_version = 目标版本 { $version }
app_update-download_size = 需下载 { $size }
app_update-later = 稍后再说
app_update-downloading-heading = 正在下载更新…
app_update-downloading-continue_running = 下载和校验期间，{ -app-name } 将继续运行。
app_update-download_background = 后台下载
app_update-ready-question = 是否立即重启并使用新版？
app_update-ready-later_hint = 暂不重启时，已下载的更新会保留，稍后可随时安装。
app_update-ready-not_now = 暂不重启
app_update-restart_later = 稍后重启
app_update-ready-restart_now = 立即重启并安装
app_update-steamvr_deferred_notice = SteamVR 正在运行。{ -app-name } 将立即更新并重启；如需更新 OpenVR 驱动，将在关闭 SteamVR 后自动完成。
topbar-update-available = 更新 { $version }
topbar-announcements = 公告中心
topbar-announcements-unread = 公告中心（{ $count } 条未读）
announcements-title = 公告中心
announcements-unread_badge = { $count } 条未读
announcements-mark_all_read = 全部标为已读
announcements-refresh = 刷新
announcements-close = 关闭
announcements-unread_section = 未读 ({ $count })
announcements-read_section = 已读公告 ({ $count })
announcements-collapse = 收起
announcements-expand = 展开
announcements-mark_read = 标为已读
announcements-read_badge = 已读
announcements-new_badge = 新
announcements-back = 返回
announcements-empty = 暂无公告。
announcements-loading = 正在加载公告…
announcements-error = 无法刷新公告：{ $error }
announcements-retry = 重试
announcements-category-event = 活动
announcements-category-notice = 通知
announcements-category-update = 更新
announcements-category-maintenance = 维护
announcements-action_error = 无法保存已读状态：{ $error }
settings-sidebar-plugins = 插件
settings-plugins-panels_description = 已启用插件提供的设置面板。
settings-plugins-panel_error = 插件面板渲染失败：{ $error }
settings-plugins-panel_retry = 重试
settings-plugins-page_unavailable = 此插件页面不可用。
settings-plugins-page_back = 返回主界面
settings-plugins-enabled = 启用
settings-plugins-runtime-title = 已加载的 NSH 扩展
settings-plugins-runtime-empty = 当前会话未加载任何 NSH 扩展。
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = 刷新
settings-plugins-state-running = 运行中
settings-plugins-state-trial = 试用中
settings-plugins-state-incompatible = 不兼容
settings-plugins-state-failed = 加载失败
settings-plugins-state-unknown = 未知
settings-plugins-state-disabled = 已禁用
settings-plugins-state-paused = 已暂停
settings-plugins-requires-extension = 已暂停：需要启用 { $id } 后才能工作。
settings-plugins-state-pending = 下次启动时生效
settings-plugins-runtime-restart_hint = 安装、更新、启用、禁用或卸载扩展将在 { -app-name } 重启后生效。
settings-plugins-runtime-restart = 立即重启
settings-plugins-uninstall = 卸载
settings-plugins-uninstall-cancel = 取消
settings-plugins-uninstall-confirm = 卸载 { $id }？它的文件将从本机删除。
settings-plugins-install-title = 安装扩展
settings-plugins-install-description = 把签名的扩展包拖到这里，或选择一个文件。扩展能做 { -app-name } 能做的一切，请只安装你信任的签名者签发的包。确认后立即生效。
settings-plugins-install-drop_hint = 把扩展包（.nshpkg）拖到这里
settings-plugins-install-choose = 选择扩展包…
settings-plugins-install-filter = NSH 扩展包（.nshpkg）
settings-plugins-install-confirm = 安装 { $name }？
settings-plugins-install-confirm_detail = { $id }，版本 { $version }（构建 { $build }）。签名根 { $signer }。确认后立即生效。
settings-plugins-install = 安装
settings-plugins-runtime-dev_restart_hint = 请手动重启 { -app-name } 以应用扩展更改。
settings-plugins-restart-blocked_update = 请等待应用更新完成后再重启。
settings-plugins-state-uninstalling = 重启后卸载
settings-plugins-state-disabling = 重启后禁用
settings-plugins-state-updating = 重启后更新
settings-plugins-install-too_large = 所选文件超过 { $maxMb } MiB 扩展包大小限制。

## Device management
devices-title = 设备管理
devices-beta-badge = 测试版
devices-beta-notice = 设备管理目前仍处于测试阶段，接收器控制、传感器校准和固件更新仍在持续完善中。执行刷写、重置或取消配对前请先确认设备状态。
devices-tab-overview = 概览
devices-refresh = 刷新
devices-wifi-connect = 配置 Wi-Fi
devices-remote = 远程接收器
devices-console = 设备控制台
devices-loading = 正在查找设备…
devices-empty = 未找到设备
devices-empty-hint = 通过 USB 连接接收器或追踪器，或为追踪器配置 Wi-Fi。
devices-receivers = 接收器
devices-missing-receiver = 未检测到对应接收器的追踪器
devices-wired = USB 设备
devices-direct-usb = USB 直连
devices-wifi = Wi-Fi 追踪器
devices-external = 外部追踪器
devices-external-hint = 此处只能查看这些追踪器。如需更改设置，请前往提供追踪数据的应用。
devices-remote-forwarded = 网络转发
devices-details = 查看 { $name } 的详情

devices-family-custom = SlimeNRF 定制版
devices-family-v3 = SlimeNRF v3
devices-family-legacy = SlimeNRF 旧版
devices-family-usb = SlimeNRF USB
devices-family-wifi = ESP Wi-Fi
devices-family-uf2 = UF2 引导程序
devices-family-opendfu = OpenDFU 引导程序
devices-family-external = 外部设备

devices-requires-usb = 需通过 USB 有线连接
devices-requires-desktop = 需使用桌面版设备控制台
devices-unsupported = 设备不支持此操作
devices-blocked = 策略不允许此操作
devices-error-busy = 设备正忙，请等当前任务完成后再试。
devices-error-invalid = 请检查输入的值后重试。
devices-error-rejected = 设备拒绝了请求。
devices-error-connection = 无法与设备通信，请检查连接后重试。
devices-error-cooldown = 请等待 { $seconds } 秒后再重试无线固件更新。
devices-error-offline = 设备已离线，请重新连接后再试。
devices-error-changed = 设备或连接已变更，请刷新列表并重新选择设备。
devices-error-timeout = 设备响应超时，请重试。
devices-error-action = 未能完成设备操作。

devices-online-count = 在线追踪器：{ $count } 台
devices-identify = 识别
devices-identify-all = 全部识别（{ $count } 台在线）
devices-sleep-all = 全部休眠 · 运动唤醒（{ $count } 台在线）
devices-reboot = 重启
devices-reboot-warning = 接收器 { $serial } 重启期间会暂停追踪。
devices-update-mode = 进入更新模式
devices-update-mode-warning = 接收器 { $serial } 进入固件更新模式后，将停止接收追踪数据，直到退出该模式。
devices-relay-diagnostics = 获取中继诊断信息
devices-clear-all = 清除所有配对
devices-clear-all-warning = 接收器 { $serial } 将清除所有追踪器的配对记录。之后需要逐一重新配对。
devices-command-sent = 已发送命令：{ $action }

devices-pair = 配对追踪器
devices-pair-physical = 请按接收器上的按钮开始配对。
devices-pair-clear-only = 对于此接收器，应用只能清除已有配对。要配对新追踪器，请在接收器上操作。
devices-pair-unavailable = 此接收器目前无法配对。
devices-pair-offline = 请重新连接接收器后再配对追踪器。
devices-pair-guide = 先让接收器开始配对，再让各台追踪器进入配对模式。
devices-pair-count = 要配对的追踪器数量
devices-pair-unlimited = 不限数量
devices-pair-start = 开始配对
devices-pair-stop = 停止配对
devices-pair-active = 正在配对，已新增 { $count } 台
devices-pair-target = 目标：{ $count } 台
devices-pair-slot = 配对槽位 { $slot }
devices-pair-identify-slot = 识别槽位 { $slot } 的追踪器
devices-pair-completed = 配对完成
devices-pair-failed = 配对失败，请检查接收器连接后重试。

devices-channel-manage = 信道设置
devices-channel-current = 当前信道：{ $channel }
devices-channel-advanced = 高级设置
devices-channel-local = 仅更改接收器的信道
devices-channel-auto = 自动选择信道
devices-channel-auto-hint = 由接收器自动选择信道。
devices-channel-local-warning = 只有接收器会切换信道。留在原信道的追踪器可能会断开连接。
devices-channel-coordinated-hint = 信道更改会同时应用于此接收器及其在线追踪器。
devices-channel-range = 信道编号（{ $min } 至 { $max }）
devices-channel-apply = 应用信道
devices-channel-clear = 清除信道设置

devices-scan-title = 信道扫描（RSSI）
devices-scan-warning = 扫描期间，此接收器的追踪可能会短暂中断。
devices-scan-start = 扫描信道
devices-scan-failed = 信道扫描失败：{ $reason }
devices-scan-count = 采样数：{ $count }
devices-scan-progress = 正在扫描信道 { $channel }
devices-scan-axes = 各信道的信号强度峰值（dBm）
devices-scan-sample = 信道 { $channel }，信号强度峰值 { $peak } dBm
devices-scan-recommended = 推荐信道：{ $channel }
devices-scan-excluded = 已排除的信道：{ $channels }
devices-scan-apply = 切换到信道 { $channel }
devices-scan-traffic = 柱形越高，信号越强。你自己的追踪器也可能影响测量结果。

## Tracker controls
devices-tracker-controls = 追踪器控制
devices-tracker-write-only-settings = 高级追踪器设置（仅下发）
devices-sleep = 休眠（运动唤醒）
devices-shutdown = 关机
devices-shutdown-warning = 追踪器将关机进入深度省电状态并停止发送数据，需手动重新开机才能恢复追踪。此指令只对当前在线工作的追踪器生效，不会关闭已进入运动唤醒（WoM）休眠的追踪器；如需关闭，请先唤醒并稍等片刻后再发送。
devices-wom-minutes = 自动休眠等待时间（分钟）
devices-wom-query = 从追踪器读取
devices-wom-set = 设置休眠时间
devices-wom-reset = 恢复默认值
devices-wom-reset-warning = 追踪器将清除自定义休眠时间，恢复默认设置。
devices-scan-imu = 重新检测运动传感器
devices-fusion-reset = 重置传感器融合
devices-fusion-reset-warning = { $name } 将重新计算朝向，追踪姿态可能会短暂偏移。
devices-tracker-reboot-warning = { $name } 重启期间会暂停追踪。
devices-tracker-dfu-warning = { $name } 将停止追踪并进入固件更新模式。
devices-unpair = 取消配对
devices-unpair-warning = { $name } 将与此接收器断开连接。要恢复追踪，需重新配对。
devices-tracker-factory-warning = 此操作会清除 { $name } 上的设置和校准数据。之后需要重新设置追踪器。

## Sensor calibration
devices-tab-calibration = 传感器校准
devices-cal-intro = 选择追踪器，查看当前连接方式支持的校准项目。
devices-cal-target = 要校准的追踪器
devices-cal-choose = 选择追踪器
devices-cal-empty = 未找到追踪器。请先连接追踪器。
devices-cal-missing = 所选追踪器已不在列表中，请重新选择。
devices-cal-online = 在线
devices-cal-offline = 离线
devices-cal-external = 外部接入
devices-cal-usb = USB 直连
devices-cal-wifi = Wi-Fi
devices-cal-wireless = 无线
devices-cal-managed-elsewhere = 请在管理此追踪器的应用中进行校准。
devices-cal-reconnect = 请重新连接此追踪器后再校准。
devices-cal-desktop = 请在桌面版的 USB 控制台中进行这些校准。
devices-cal-unavailable = 当前连接方式不支持传感器校准。
devices-cal-requires-usb = 要使用以下功能，请用 USB 线将追踪器直接连接到电脑：

devices-cal-bias = 陀螺仪零偏
devices-cal-accelerometer = 加速度计
devices-cal-rotation = 自动校准陀螺仪灵敏度
devices-cal-manual = 手动调整陀螺仪灵敏度
devices-cal-mag-switch = 磁力计开关
devices-cal-auto-mag = 磁力计自动校准
devices-cal-manual-mag = 磁力计手动校准
devices-cal-temperature = 温度校准设置
devices-cal-heating = 加热校准
devices-cal-curves = 温度曲线

devices-cal-batch = 批量校准陀螺仪零偏
devices-cal-batch-still = 将所有选中的追踪器放在平稳的表面上。追踪器会依次校准，请保持静止，直到最后一台校准结束。
devices-cal-batch-all = 全部校准
devices-cal-batch-selected = 校准所选追踪器（{ $count } 台）
devices-cal-queued = 排队中
devices-cal-idle = 未开始
devices-cal-preparing = 准备中
devices-cal-sent = 请求已发送
devices-cal-usb-sent = 已通过 USB 发送请求
devices-cal-received = 接收器已确认收到请求
devices-cal-accepted = 追踪器已接受请求
devices-cal-phase = 校准中 · 阶段 { $phase } · 详情 { $detail }
devices-cal-applied = 校准已生效
devices-cal-heat-applied = 温度模型已在内存中生效，尚待保存。
devices-cal-complete = 已完成
devices-cal-storage-warning = 校准已生效，但追踪器未能保存校准数据。
devices-cal-save-failed = 追踪器未能保存校准数据。
devices-cal-rejected = 追踪器拒绝了校准请求。
devices-cal-failed = 校准失败。
devices-cal-uncertain = 无法确认校准结果。
devices-cal-request-failed = 无法发送请求，请检查追踪器连接后重试。
devices-cal-poll-error = 无法获取最新的校准进度。
devices-cal-stop-error = 无法停止监测校准进度。
devices-cal-stop = 停止监测
devices-cal-stop-batch = 停止监测并跳过剩余追踪器
devices-cal-stopped = 已停止监测，追踪器可能仍在校准。
devices-cal-dismiss = 关闭

devices-cal-start = 开始校准
devices-cal-zro = 陀螺仪零偏校准（ZRO）
devices-cal-still = 开始前将追踪器放在平稳的表面上，保持静止直到校准结束。
devices-cal-accel = 加速度计校准（18 个姿势）
devices-cal-accel-guide = 任选 18 个不同的朝向，顺序不限，例如 6 个面和 12 条棱。每次保持静止，等追踪器记录后再换姿势。
devices-cal-poses = 姿势 { $count } / 18
devices-cal-hold = 请保持追踪器静止。
devices-cal-gyro = 陀螺仪灵敏度
devices-cal-gyro-axis = 陀螺仪灵敏度 · { $axis } 轴
devices-cal-board-axis = 请以电路板上的 X、Y、Z 轴为准，逐轴校准，无需考虑追踪器的佩戴方向。
devices-cal-revolutions = 旋转圈数
devices-cal-spin = 先保持静止。看到旋转提示后，绕 { $axis } 轴朝同一方向转满 { $count } 圈（每圈 360°），然后再次保持静止。
devices-cal-turn-range = 请输入 1 到 100 之间的整数。
devices-cal-rotate-now = 现在开始旋转追踪器。
devices-cal-next-axis = 选择 { $axis } 轴
devices-cal-offsets = 分别输入 X、Y、Z 三轴的角度误差，单位为百分之一度（1 = 0.01°）。请输入 −32768 到 32767 之间的整数，三轴数值会同时生效。
devices-cal-gyro-apply = 应用偏移量
devices-cal-gyro-reset = 重置陀螺仪灵敏度
devices-cal-gyro-reset-warning = 将清除全部三个轴的灵敏度调整值。

devices-cal-switch-note = 如果追踪器未上报设置，开关会显示你上次的选择。当前状态未知时，也可以选择“关闭”。
devices-cal-send-off = 关闭
devices-cal-mag = 磁力计校准
devices-cal-mag-toggle = 启用磁力计
devices-cal-mag-auto = 自动校准磁力计
devices-cal-mag-guide = 请远离磁铁和金属物体。开始校准后，向各个方向缓慢转动追踪器，直到校准结束。
devices-cal-mag-clear = 清除磁力计校准数据
devices-cal-clear-confirm = 清除校准数据
devices-cal-clear-warning = 将清除此追踪器的磁力计校准数据。清除后需要重新校准磁力计。

devices-cal-tcal = 温度校准（T-Cal）
devices-cal-compensation = 启用温度补偿
devices-cal-auto-sampling = 自动采集温度样本
devices-cal-on-boot = 开机时进行温度校准
devices-cal-heat = 加热校准
devices-cal-heat-confirm = 开始加热校准
devices-cal-heat-warning = 此实验性校准会使追踪器升温。请取下追踪器，放在平稳的表面上并保持静止。覆盖更宽的温度范围并不保证精度更高。
devices-cal-read-curve = 读取温度曲线
devices-cal-curve-summary = { $min }–{ $max } °C · { $count } 个样本
devices-cal-curve-axis = { $axis } 轴
devices-cal-curve-slope = 斜率：{ $value } (°/s)/°C
devices-cal-curve-linear-error = 线性拟合残差平方和：{ $value }
devices-cal-curve-mls-error = MLS 拟合残差平方和：{ $value }
devices-cal-curve-bias = 零偏范围：{ $value } °/s
devices-cal-curve-raw = 实测零偏
devices-cal-curve-linear = 线性拟合
devices-cal-curve-mls = 移动最小二乘拟合（MLS）
devices-cal-curve-extension = 外推曲线
devices-cal-curve-empty = 暂无可绘制曲线的温度样本。
devices-cal-export-svg = 导出为 SVG
devices-cal-exported = 温度曲线已导出。
devices-cal-curve-export-error = 无法保存 SVG 文件，请换个位置重试。

devices-cal-battery = 电池校准
devices-cal-reset = 重置校准
devices-cal-reset-confirm = 重置所选校准项
devices-cal-reset-warning = 将清除追踪器上的以下校准数据：{ $scopes }。此操作无法撤销。
devices-cal-confirm-target = { $name }：确认{ $action }？
devices-cal-cancel = 取消

## Firmware updates
devices-tab-firmware = 固件更新
devices-fw-refresh-error = 设备列表或更新队列刷新失败，请重新刷新。
devices-fw-wired-only = 此接收器只能通过 USB 更新固件，请使用 OpenDFU。
devices-fw-desktop = 请在桌面版中通过 USB 更新固件。
devices-fw-empty-queue = 更新队列为空。
devices-fw-files = 固件文件
devices-fw-cancel = 取消
devices-fw-cancelled = 已取消
devices-fw-activation = 尚未确认新固件是否生效。请在设备重启后检查固件版本。
devices-fw-reconcile = 重新检查是否生效
devices-fw-uf2-unverified = UF2 磁盘已断开，无法确认文件是否复制完成。请在设备重启后检查固件版本。

devices-fw-wireless = 无线更新
devices-fw-application = 应用固件
devices-fw-bootloader = 引导程序
devices-fw-caution = 注意
devices-fw-boot-caution = 每次只能更新一台设备的引导程序。选择文件前请核对主板型号。
devices-fw-wireless-empty = 当前连接的设备均不支持此类无线更新。
devices-fw-receivers = 接收器
devices-fw-trackers = 追踪器
devices-fw-order = 先更新追踪器，再更新接收器。
devices-fw-unknown-board = 主板型号未知
devices-fw-wifi-single = 通过 Wi-Fi 更新时，每次只能选择一台追踪器，请使用 .bin 文件。
devices-fw-via = 通过接收器 { $serial } 连接
devices-fw-missing = 尚未为此设备选择固件
devices-fw-local-single = 选择单个本地文件…
devices-fw-local-batch = 批量匹配本地文件…
devices-fw-mixed = 所选设备的主板型号或设备类型不同，请一次选取所需文件，按设备匹配。
devices-fw-ambiguous = 有多个文件与 { $device } 匹配，请只为此设备选择一个文件。
devices-fw-skipped = 已跳过 { $name }，所选设备均与此文件不匹配。
devices-fw-wifi-bin = 下载的文件中没有可用于 Wi-Fi 更新的 .bin 文件。

devices-fw-channel = 更新渠道
devices-fw-channel-release = 发布版
devices-fw-channel-trackerCi = 追踪器 CI 构建版
devices-fw-channel-receiverCi = 接收器 CI 构建版
devices-fw-channel-bootloaderRelease = 引导程序发布版
devices-fw-channel-bootloaderCi = 引导程序 CI 构建版
devices-fw-check = 查看可用版本
devices-fw-no-versions = 此渠道暂无可用版本。
devices-fw-version = 版本
devices-fw-file = 固件文件
devices-fw-search = 按文件名搜索
devices-fw-matching = 仅显示文件名与主板型号匹配的文件
devices-fw-no-files = 没有符合筛选条件的文件。
devices-fw-download = 下载
devices-fw-use-file = 使用此文件
devices-fw-ready = 已就绪 { $ready } 台，共选中 { $selected } 台
devices-fw-review = 核对更新

devices-fw-usb-title = USB 更新
devices-fw-usb-guide = 请用 USB 连接设备。使用 UF2 时，请先进入固件更新模式（DFU），等待磁盘出现。
devices-fw-usb-receiver = 接收器 { $serial }
devices-fw-usb-tracker = 追踪器 { $id }
devices-fw-usb-enter = 进入 DFU 模式
devices-fw-usb-exit = 退出 DFU 模式
devices-fw-usb-reboot-warning = 切换模式会重启设备，追踪将暂时中断。请勿拔出 USB 线。
devices-fw-usb-reboot = 重启设备
devices-fw-usb-sent = 已向 { $device } 发送重启请求。
devices-fw-usb-single = 为此设备选择 UF2 文件…
devices-fw-usb-batch = 为批量更新选择 UF2 文件…
devices-fw-usb-uf2-only = 请为此设备选择 .uf2 文件。
devices-fw-usb-unconfirmed = 设备未确认操作结果，请先检查设备状态再重试。
devices-fw-usb-opendfu = 使用 OpenDFU 时，请让接收器进入 DFU 模式。核对主板型号和 USB 端口后，选择对应的 .hex 文件。
devices-fw-usb-hex = 选择 .hex 文件…
devices-fw-usb-tool = 打开串口工具
devices-fw-esp-serial = ESP 串口

devices-fw-batch-preparing = 正在准备更新
devices-fw-batch-writing = 正在写入固件
devices-fw-batch-restarting = 正在启用新固件
devices-fw-batch-complete = 批量更新已完成
devices-fw-batch-stopped = 批量更新已停止
devices-fw-batch-stop = 停止批量更新
devices-fw-batch-safety = 写入期间请勿断开设备。连接不需要更新的设备前，请先停止批量更新。

devices-fw-review-title = 核对固件更新
devices-fw-source-local = 本地文件
devices-fw-source-release = 发布版
devices-fw-source-ci = CI 构建版
devices-fw-boot-warning = 此操作会替换引导程序。选错文件或更新时断电可能导致设备无法启动。
devices-fw-batch-warning = 所选固件会先写入此设备，随后自动写入每台新接入且主板 ID 相同的 UF2 设备。停止批量更新或离开此标签页即可结束自动写入。
devices-fw-esp-warning = 请核对 .bin 文件是否与 ESP 主板匹配。更新完成前，请保持设备供电和连接。
devices-fw-batch-confirm = 开始批量更新
devices-fw-confirm = 加入更新队列

devices-fw-prepare-error = 无法准备固件更新。
devices-fw-direct = 请让追踪器直连接收器，不经过中继，然后重试。
devices-fw-cooldown = 上次传输已中止，请稍候再试。
devices-fw-network-error = 无法访问固件来源，请检查网络连接后重试。
devices-fw-retry = 请检查设备连接和固件文件后重试。

## Device developer tools
devices-tab-dev-tools = 开发者工具
devices-dev-desktop-only = 开发者工具仅在桌面版中可用。
devices-dev-tab-hidlog = HID 数据包（.hidlog）
devices-dev-tab-capture = 原始数据采集（.slimecap）
devices-dev-tab-vqf = VQF 离线回放

devices-dev-hid-pause = 暂停刷新
devices-dev-hid-resume = 继续刷新
devices-dev-hid-export = 导出最近的日志
devices-dev-hid-start = 开始录制
devices-dev-hid-stop = 停止录制
devices-dev-hid-recording = 录制中
devices-dev-hid-saved = 已保存为 .hidlog 文件 · 记录：{ $records } 条 · HID 报告：{ $reports } 条 · 大小：{ $bytes } 字节 · 丢弃：{ $dropped }
devices-dev-hid-serial = 接收器序列号
devices-dev-hid-slot = 追踪器槽位
devices-dev-hid-all = 全部
devices-dev-hid-category = 数据包类型
devices-dev-hid-direction = 传输方向
devices-dev-hid-slot-error = 请输入 0 到 255 之间的整数，留空则显示所有追踪器。
devices-dev-hid-counts = 总数：{ $total } · 丢弃：{ $dropped }
devices-dev-hid-empty = 暂无符合筛选条件的数据包。

devices-dev-raw-source = 接收器
devices-dev-raw-empty = 未找到接收器
devices-dev-raw-refresh = 刷新
devices-dev-raw-target = 采集对象
devices-dev-raw-single = 单个追踪器
devices-dev-raw-all = 所有已配对的追踪器
devices-dev-raw-slot = 追踪器槽位
devices-dev-raw-rate = 采样率
devices-dev-raw-start = 开始采集
devices-dev-raw-stop = 停止采集
devices-dev-raw-confirm-title = 采集所有已配对追踪器的数据？
devices-dev-raw-interruption = 同时高速采集多个追踪器的原始数据会暂时中断正常的 ESB 追踪。
devices-dev-raw-confirm = 继续
devices-dev-raw-cancel = 取消
devices-dev-raw-save = 保存原始数据（.slimecap）

devices-dev-raw-samples = 样本数：{ $count }
devices-dev-raw-track = 预览轨道
devices-dev-raw-tracks = 轨道数：{ $count }
devices-dev-raw-gyro = 陀螺仪
devices-dev-raw-quaternion = 陀螺仪积分四元数
devices-dev-raw-accel = 加速度
devices-dev-raw-magnitude = 原始加速度模长
devices-dev-raw-temperature = 温度
devices-dev-raw-vqf = 在 VQF 回放中打开

devices-dev-vqf-load = 加载录制文件
devices-dev-vqf-zip = 导出 CSV 和元数据（.zip）
devices-dev-vqf-retry = 重试
devices-dev-vqf-saved = 已保存到 { $path }
devices-dev-vqf-loading = 正在加载录制文件…
devices-dev-vqf-computing = 正在计算 VQF 结果…
devices-dev-vqf-exporting = 正在导出录制数据…
devices-dev-vqf-track = 回放轨道
devices-dev-vqf-samples = 样本数：{ $count }
devices-dev-vqf-frames = 帧数：{ $frames } · 分段数：{ $segments }

devices-dev-vqf-metric = 图表指标
devices-dev-vqf-euler = 欧拉角
devices-dev-vqf-roll = 横滚角
devices-dev-vqf-pitch = 俯仰角
devices-dev-vqf-yaw = 偏航角
devices-dev-vqf-gyro-bias = 陀螺仪零偏
devices-dev-vqf-temperature = 温度
devices-dev-vqf-norm = 磁场强度
devices-dev-vqf-heading = 航向角差
devices-dev-vqf-linear = 线性加速度模长
devices-dev-vqf-still = 静止
devices-dev-vqf-disturbed = 磁场干扰
devices-dev-vqf-unavailable = 该指标暂无数据。
devices-dev-vqf-auto = 自动选取 A/B 点
devices-dev-vqf-drift = 计算区间漂移
devices-dev-vqf-continuous = 数据连续
devices-dev-vqf-gap = 数据有中断

devices-dev-vqf-settings = VQF 设置
devices-dev-vqf-import = 导入 YAML
devices-dev-vqf-preset = 导出 YAML
devices-dev-vqf-effective = 当前配置：
devices-dev-vqf-gyro = 陀螺仪补偿
devices-dev-vqf-none = 不补偿
devices-dev-vqf-offset = 零偏补偿
devices-dev-vqf-thermal = 温度补偿
devices-dev-vqf-accel = 应用加速度计校准
devices-dev-vqf-mag = 应用磁力计校准
devices-dev-vqf-use-mag = 使用磁力计
devices-dev-vqf-mode9d = 显示九轴姿态
devices-dev-vqf-time = 滤波时间常数
devices-dev-vqf-bias = 陀螺仪零偏估计
devices-dev-vqf-rest = 静止检测
devices-dev-vqf-magnetic = 磁场干扰抑制
devices-dev-vqf-apply = 应用设置
devices-dev-vqf-reset = 恢复初始设置
devices-fw-opendfu-open = OpenDFU
devices-dev-hid-dir-in = 接收（IN）
devices-dev-hid-dir-out = 发送（OUT）

# Device management interactive RSSI, action confirmations, 3D calibration, firmware & dev-tools polish
devices-scan-running = 正在扫描 2.4 GHz 信道…
devices-scan-quiet = 较干净
devices-scan-quiet-limit = 较干净 ≤ −85 dBm
devices-scan-moderate = 中等
devices-scan-strong = 干扰较强
devices-scan-inspect = 悬停、轻触或用左右键查看。
devices-scan-channel = 信道 #{ $channel }（{ $frequency } MHz）
devices-scan-peak = 峰值 { $peak } dBm
devices-scan-current = 当前
devices-scan-best = 推荐
devices-scan-fill = 点击或按回车键填入信道。
devices-scan-unmeasured = 未采样
devices-scan-skipped = 已排除
devices-scan-wifi = Wi-Fi { $channel }
devices-cal-send-on = 开启
devices-cal-write-only-note = 追踪器不会主动回传这些开关状态，点击即可直接下发。
devices-cal-write-only = 追踪器不会上报这些设置的当前状态。高亮按钮表示上次发送的指令。
devices-cal-3d-poses = 已覆盖 { $covered } / 18 个姿势
devices-cal-3d-patches = 已覆盖 { $percent }%（{ $covered } / { $total } 个区域）
devices-cal-3d-turns = { $turns } / { $target } 圈
devices-cal-3d-rate = { $rate } °/s
devices-cal-3d-accel-legend = 绿色 已覆盖 · 青色 稳定对准中 · 灰色 待采集
devices-cal-3d-mag-legend = 绿色 已覆盖 · 青色 实时方向与轨迹 · 灰色 待采集
devices-cal-3d-gyro-legend = X 轴 红色 · Y 轴 绿色 · Z 轴 蓝色。开始转动后，3D 轴会对准实际旋转方向。
devices-cal-3d-reset = 重置 3D 进度
devices-cal-3d-wireless = 追踪器通过无线接收器实时传输数据后，即可查看 3D 校准进度。
devices-sleep-warning = { $name } 将进入运动唤醒（WoM）休眠，移动后会自动唤醒恢复追踪。
devices-sleep-all-warning = { $count } 台追踪器将进入运动唤醒（WoM）休眠，移动后会自动唤醒恢复追踪。
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = 在线 { $online } · 已选 { $selected }
devices-fw-select-all = 全选在线
devices-fw-clear-selection = 清空选择
devices-fw-reading = 正在读取固件信息…
devices-fw-unavailable = 未获取到固件信息
devices-fw-offline = 休眠 / 离线
devices-fw-matched-label = 已匹配
devices-fw-sleeping = 有 { $count } 台追踪器处于休眠状态。唤醒后，系统会自动识别这些追踪器，届时即可进行无线更新。
devices-fw-receiver-group = 接收器 { $serial } · { $count } 台追踪器
devices-fw-matched = 已匹配：{ $name }
devices-fw-auto-download = 自动下载并匹配所选设备
devices-fw-download-use = 下载并使用
devices-fw-matching-boards = 仅显示匹配的开发板
devices-fw-usb-empty = 请通过 USB 连接已进入 UF2 或 OpenDFU 模式的设备。
devices-fw-usb-dfu-section = 让已连接设备进入 DFU 模式
devices-fw-esb-ota = ESB 无线更新
devices-fw-wifi-ota = Wi-Fi 无线更新
devices-fw-uf2 = UF2
devices-fw-sha256 = SHA-256：{ $hash }
devices-dev-hid-show-hex = 显示原始 Hex
devices-dev-hid-copy-packet = 复制数据包 #{ $seq }
devices-dev-hid-copy-visible = 复制当前列表
devices-dev-hid-copied = 已复制
devices-dev-hid-copy-error = 无法复制到剪贴板。
devices-dev-raw-datacollect-hint = 已连接的接收器：{ $serials }。当前固件未提供 HID 0xFF00 或 Raw CDC 原始数据采集接口。请刷入启用了 CONFIG_DATA_COLLECT 的接收器固件，然后刷新。
devices-dev-vqf-frame-a = A 帧
devices-dev-vqf-frame-b = B 帧
devices-dev-vqf-on = 开
devices-dev-vqf-off = 关
devices-tab-active = { $label } · 进行中
devices-dismiss = 关闭
devices-row-more = { $name } 的更多操作
devices-pair-slots = 已用槽位：{ $used } / { $max }
devices-channel-invalid-range = 请输入 { $min } 到 { $max } 之间的整数。
devices-channel-invalid-excluded = 信道 { $channel } 已被接收器排除。
devices-channel-filled = 已填入信道 { $channel }，点击“应用信道”生效。
devices-channel-clear-warning = 将清除已固定的信道设置，恢复默认或自动选道。追踪器可能会短暂重连。
devices-fw-select-first = 请先在左侧勾选要更新的设备，再下载并匹配固件。
devices-fw-clear-finished = 清除已完成
devices-fw-active-title = 正在进行的固件更新
devices-fw-group-trackers = { $count } 台追踪器
devices-cal-batch-select-all = 全选
devices-cal-batch-clear = 清空
devices-cal-batch-progress = 批量进度：{ $current } / { $total }
devices-cal-manual-section = 手动微调灵敏度偏移
devices-cal-mag-disabled-hint = 磁力计当前处于关闭状态，建议先开启磁力计再开始校准。
devices-cal-3d-idle = 未开始 · 点击“开始校准”后开始记录进度
devices-cal-3d-recording = 正在记录进度
devices-cal-3d-done = 已达到覆盖目标
devices-cal-phase-identify = 正在识别追踪器…
devices-cal-phase-wait-still = 请保持追踪器静止…
devices-cal-phase-retrim = 正在执行传感器微调…
devices-cal-phase-collect = 正在采集校准样本…
devices-cal-phase-wait-pose = 请摆出第 { $pose } / 18 个姿势并保持静止
devices-cal-phase-capture-pose = 正在记录第 { $pose } / 18 个姿势…
devices-cal-phase-pose-done = 已记录 { $count } / 18 个姿势
devices-cal-phase-retry = 正在重试当前步骤…
devices-cal-phase-wait-rotation = 请开始绕选定轴旋转
devices-cal-phase-record-rotation = 正在记录旋转数据…
devices-cal-phase-fit = 正在计算校准参数…
devices-cal-phase-freeze = 正在锁定校准模型…
devices-cal-phase-validate = 正在校验校准结果…
devices-cal-phase-probation = 正在验证稳定性…
devices-cal-phase-apply-pending = 正在应用校准…
devices-cal-phase-confirm = 正在确认校准结果…
devices-cal-phase-storage = 正在保存校准到闪存…
devices-cal-phase-coverage = 正在采集磁场覆盖…
devices-dev-hid-paused = 已暂停
devices-dev-hid-clear = 清空列表
devices-dev-hid-reset-filters = 重置筛选
devices-dev-hid-cat-pose = 姿态 (pose)
devices-dev-hid-cat-info = 设备信息 (info)
devices-dev-hid-cat-status = 状态 (status)
devices-dev-hid-cat-registration = 注册 (registration)
devices-dev-hid-cat-command = 指令 (command)
devices-dev-hid-cat-commandAck = 指令确认 (commandAck)
devices-dev-hid-cat-trackerEvent = 追踪器事件 (trackerEvent)
devices-dev-hid-cat-firmwareInfo = 固件信息 (firmwareInfo)
devices-dev-hid-cat-ota = 无线更新 (ota)
devices-dev-hid-cat-console = 控制台 (console)
devices-dev-hid-cat-other = 其他 (other)
devices-dev-raw-recording = 采集中
devices-dev-raw-copy-path = 复制路径
devices-dev-raw-slot-paired = 槽位 #{ $slot } · { $name }
devices-dev-vqf-unsaved = 有未应用的修改
devices-dev-vqf-discard = 放弃修改
devices-dev-vqf-yaml-dirty-hint = 导入或导出 YAML 前，请先应用或放弃当前未应用的修改。
devices-dev-vqf-legend-lines = 曲线：
devices-dev-vqf-legend-bands = 区间背景：
devices-pair-full = 所有 { $max } 个槽位均已占用。请先清除此接收器的全部配对以释放槽位。
devices-pair-identify-hint = 停止配对后即可识别新配对的追踪器。
devices-channel-use-current = 显示接收器上报的信道
devices-cal-retry = 重试
devices-cal-mag-unconfirmed = 追踪器未确认磁力计设置的更改。请检查开关状态后重试。
devices-fw-receiver-selected = 已选中接收器
devices-dev-raw-slot-offline = 槽位 #{ $slot } · { $name }（离线）
devices-dev-raw-disconnected = { $serial } 已断开连接
devices-dev-raw-manual-slot = 手动输入槽位
devices-dev-vqf-replace = 加载其他录制文件将丢弃尚未应用的 VQF 设置。
devices-dev-vqf-discard-load = 放弃更改并加载
devices-fw-cancel-batch = 取消整批更新
devices-pair-target-reached = 已达到目标数量。点击“停止配对”即可结束。
devices-wifi-forget-warning = 忘记此 Wi-Fi 设备会移除设备上的所有传感器，并清除每个传感器已保存的身体部位分配、佩戴方向和名称。
devices-shutdown-all = 全部关机（{ $count } 台在线）
devices-shutdown-tracker-warning = { $name } 将关机进入深度省电状态，需手动重新开机才能恢复追踪。此指令只会关闭当前正在工作的追踪器，不会关闭已进入运动唤醒（WoM）休眠的追踪器；如需关闭，请先唤醒并稍等片刻待其重连后再发送。
devices-shutdown-all-warning = { $count } 台当前工作的追踪器将关机进入深度省电状态，需手动重新开机才能恢复追踪。已进入运动唤醒（WoM）休眠的追踪器不会被关闭；如需关闭，请先唤醒并稍等片刻待其重连后再发送。
devices-receiver-sleep-all-warning = { $receiver }：{ $count } 台在线追踪器将进入运动唤醒（WoM）休眠，移动后会自动唤醒。
devices-receiver-sleep-one-warning = { $receiver }：{ $name } 将进入运动唤醒（WoM）休眠，移动后会自动唤醒。
devices-receiver-shutdown-all-warning = { $receiver }：{ $count } 台当前工作的追踪器将关机进入深度省电状态，需手动重新开机才能恢复追踪。已进入运动唤醒（WoM）休眠的追踪器不会被关闭；如需关闭，请先唤醒并稍等片刻待其重连后再发送。
devices-receiver-shutdown-one-warning = { $receiver }：{ $name } 将关机进入深度省电状态，需手动重新开机才能恢复追踪。此指令仅对当前工作的追踪器生效，已进入运动唤醒（WoM）休眠的追踪器需先唤醒并等待重连后再发送。
home-receiver-sleep-all-tooltip = 全部休眠 · 运动唤醒（{ $count } 台在线）
home-receiver-shutdown-all-tooltip = 全部关机 · 深度省电（{ $count } 台在线）
devices-test-mode = 测试模式（固定发包率、不休眠）
devices-test-mode-hint = 让追踪器以固定发包率持续发送数据并禁止休眠，直到关闭、重启或关机。填 0 使用固件默认的 100 TPS。
devices-test-mode-tps = 目标发包率（TPS，0 为默认）
devices-test-mode-tps-default = 默认 (100)
devices-test-mode-tps-preset = { $tps } TPS
devices-test-mode-enable = 开启测试模式
devices-test-mode-disable = 关闭测试模式
devices-test-mode-all-policy-note = 选择“全部追踪器”会启用接收器的全局测试策略，后续重连的追踪器也会自动保持测试模式，直到手动关闭。
devices-tdma = TDMA 时分复用调度
devices-tdma-off-warning = 关闭 TDMA 调度可能会增加无线丢包冲突与延迟。
devices-meow = Meow（调试响应）
devices-batch-commands = 批量与调试指令
devices-batch-targets = 目标追踪器
devices-batch-target-all = 全部在线（{ $count } 台）
devices-batch-target-selected = 已选 { $selected } / { $online } 台在线
devices-batch-no-online = 此接收器当前没有可接收指令的在线追踪器。
devices-batch-section-power = 电源与运动唤醒
devices-batch-section-debug = 诊断与调试指令
devices-batch-section-settings = 传感器与温补设置（仅下发）
devices-batch-section-maintenance = 维护与重置
devices-batch-reboot-warning = { $count } 台追踪器重启期间会暂停追踪。
devices-batch-fusion-warning = { $count } 台追踪器将重新计算朝向，追踪姿态可能会短暂偏移。
devices-batch-dfu-warning = { $count } 台追踪器将停止追踪并进入固件更新模式。
devices-batch-wom-reset-warning = { $count } 台追踪器将恢复默认的运动唤醒休眠超时。
devices-batch-reset-cal-warning = 将清除 { $count } 台追踪器上的以下校准数据：{ $scopes }。此操作无法撤销。
devices-batch-mag-eligible = 磁力计指令仅会发送给已选中且支持磁力计的追踪器（当前 { $count } 台可用）。
devices-batch-sent-count = 已向 { $count } 台追踪器发送“{ $action }”。
devices-batch-partial-failure = 已向 { $ok } / { $total } 台追踪器发送“{ $action }”。
devices-batch-test-all-sent = 已更新接收器全局测试模式：{ $action }。

settings-plugins-device_action-unknown_actor = 某个扩展
settings-plugins-device_action-confirm_title = 允许执行“{ $action }”吗？
settings-plugins-device_action-confirm_description = { $actor } 请求在 { $target } 上执行“{ $action }”。
settings-plugins-device_action-confirm_allow = 允许

## UI progressive disclosure & guided workflows
devices-more-tools = 更多工具
devices-return-to-detail = 返回 { $name } 详情
devices-fw-mode-wireless = 无线更新 (OTA)
devices-fw-mode-wired = 有线更新 (USB / DFU)
devices-fw-switch-wired = 改用 USB 有线更新
devices-fw-step-select-devices = 1. 勾选在线设备
devices-fw-step-choose-firmware = 2. 匹配固件
devices-fw-step-review-queue = 3. 核对并更新
devices-fw-more-sources = 更多来源与高级选项
devices-fw-advanced-options = 高级选项
devices-fw-latest-release = 最新稳定版：{ $version }
devices-fw-bootloader-mode = 更新引导程序 (Bootloader，高级)
devices-fw-bootloader-back = 返回应用固件更新
devices-fw-history = 更新记录（{ $count }）
devices-fw-wired-step1 = 1. 连接设备并进入更新模式
devices-fw-wired-step2 = 2. 选择固件
devices-fw-wired-step3 = 3. 写入与确认
devices-fw-wired-mode-single = 单台设备更新
devices-fw-wired-mode-batch = UF2 批量连刷（多台追踪器）
devices-fw-wired-ready-devices = 已进入更新模式的设备
devices-fw-wired-online-devices = 已通过 USB 连接的设备（可一键进入 DFU）
devices-fw-wired-physical-hint = 若设备未在线，请插上 USB 线后快速双击硬件 Reset 键（ESP 主板按住 Boot 键插线），等待上方识别。
devices-fw-wired-waiting-dfu = 已向 { $device } 发送进入 DFU 指令，正在等待 USB 磁盘或 DFU 端口出现…
devices-fw-wired-online-match = 下载并准备刷入
devices-fw-wired-pre-dfu-matched = 已按进 DFU 前的 { $device } 型号自动匹配
devices-fw-wired-select-variant = { $board } 对应多个硬件变体，请确认你的实际型号后再刷入：
devices-fw-wired-batch-count = 本次批量已成功刷入 { $count } 台
devices-fw-wired-batch-next = 可拔下已完成的追踪器，直接接入下一台进入 UF2 模式的同型号追踪器。
devices-fw-wired-no-target = 请先在第 1 步连接并选择已进入更新模式的 USB 设备。
devices-fw-wired-release-loading = 正在获取最新在线发布版…
devices-fw-wired-select-local = 选择本地文件…
devices-cal-recommended-section = 推荐日常校准
devices-cal-advanced-section = 高级与实验性校准

tracker-detail-core-config = 核心配置
tracker-detail-health-summary = 健康与硬件摘要
tracker-detail-advanced-diagnostics = 高级诊断与实时图表
tracker-detail-calibrate-accel-cta = 去校准加速度计
dongle-detail-channel-toggle = 信道设置与干扰扫描
dongle-detail-advanced-diagnostics = 高级硬件参数与射频实时图表
dongle-detail-batch-commands = 批量与调试指令…
devices-batch-advanced-section = 高级设置与工程调试

calibration-proportions-step1-physical = 真实身体比例
calibration-proportions-step2-avatar = 虚拟形象对齐
calibration-proportions-advanced-manual = 高级微调 / 导入导出
calibration-proportions-symptoms-btn = 症状排查
calibration-proportions-assistants-title = 自动测量助手
calibration-proportions-assistants-desc = 无需离开滑块，直接用以下方式自动测算腿部或臂展比例。
calibration-proportions-assistant-quick-leg-desc = 用单只手柄依次轻触地面、膝盖与髋部测算腿长。
calibration-proportions-assistant-autobone-desc = 录制一段踏步与屈膝动作，自动拟合骨骼比例。
calibration-proportions-assistant-arms-desc = 根据头显与手柄实时位置一键测算臂展。
calibration-proportions-back-scaled = 返回身高与髋膝滑块
calibration-proportions-transfer-tools = 导入 / 导出与工具
body-check-tip-offset-section = 探针尖端偏移校准

home-display-settings = 显示设置
home-assign-unassigned-cta = 去分配部位
toolbar-mounting-mode-step = 步态
toolbar-mounting-mode-pose = 姿势
toolbar-mounting-mode-manual = 手动
home-reset-cue-full = 请双脚并拢自然站立，平视前方保持不动。
home-reset-cue-yaw = 请面向正前方，保持头部水平不动。
home-reset-cue-mounting-pose = 请保持双膝微屈前倾的滑雪姿势不动。
home-reset-cue-feet = 请双脚平放地面、脚尖朝正前方保持不动。
home-reset-cue-fingers = 请伸直五指并保持手掌平放不动。
home-reset-cue-toes = 请双脚平放地面，脚趾自然朝前保持不动。
calibration-autobone-dev_only = 由于自动微调目前效果不佳，默认已隐藏且不建议使用。如需测试，请前往设置开启「开发者模式」，日常建议直接使用「真实身体比例」或「手动调整」。
game-offsets-dev-migration-notice-title = 部分高级虚拟形象对齐项已重置
game-offsets-dev-migration-notice-desc = 总腿长、肩宽、髋宽、髋部输出参考以及绑定点微调现仅在开启「开发者模式」后显示。升级配置时已将此前设置的这些项目清除并恢复默认，其余躯干、脚踝、膝盖、手臂与胸部设定均已保留。
game-offsets-dev-migration-open-dev = 前往开发者设置
game-offsets-dev-migration-dismiss = 我知道了
game-offsets-shared-basic = 所有模型共用开关状态和脚部输出锚点。
