# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = 載入中…
websocket-connection_lost = 伺服器當機了！
websocket-connection_lost-desc = { -app-name } 伺服器程式似乎當機了。請檢查日誌並重新啟動程式
startup-port-in-use = 追蹤器連接埠已被占用
startup-port-busy = 請先關閉使用此連接埠的程式，再試一次。
startup-slimevr-running = SlimeVR Server 正在使用此連接埠。關閉後，SlimeVR 的追蹤會中斷。
startup-close-slimevr = 關閉 SlimeVR Server 並重試
startup-closing-slimevr = 正在關閉 SlimeVR Server…
startup-close-slimevr-failed = 無法關閉 SlimeVR Server，請手動結束程式後再試一次。
websocket-timedout = 無法連接到伺服器
websocket-timedout-desc = { -app-name } 伺服器程式似乎已當機或逾時。請檢查日誌並重新啟動程式
websocket-report-question = 傳送錯誤報告以協助我們修正此問題。
websocket-report-send = 傳送報告
websocket-report-sent = 報告已傳送，謝謝！
websocket-error-close = 退出 { -app-name }
websocket-error-logs = 開啟日誌資料夾

## Update notification
version_update-title = 有可用的新版本：{ $version }
version_update-description = 按下「{ version_update-update }」將為你下載 { -app-name } 安裝程式。
version_update-update = 更新
version_update-close = 關閉

## Tips
tips-find_tracker = 若你不確定手上的追蹤器是哪一個，搖一搖它，對應的項目會被高亮顯示出來。
tips-do_not_move_heels = 測量過程中，請勿移動腳跟！
tips-file_select = 拖曳檔案或 <u>瀏覽檔案</u> 以使用。
tips-failed_webgl = 初始化 WebGL 失敗。

## Units
unit-meter = 公尺
unit-foot = 英尺
unit-inch = 英吋
unit-cm = 公分

## Dropdown
dropdown_select-all = 全部選擇
dropdown_unselect-all = 全部取消選擇

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = 顯示密碼
input-password-hide = 隱藏密碼

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = 取消選取檔案
file_input-clear_folder = 取消選取資料夾

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = 開啟文件
titlebar-search = 搜尋
titlebar-settings = 開啟設定
titlebar-update = 下載更新
titlebar-minimize = 最小化
titlebar-maximize = 最大化
titlebar-close = 關閉
titlebar-profiles = 設定檔
titlebar-profiles-tooltip = 切換系統設定檔與使用者設定檔
titlebar-profiles-settings = 設定
titlebar-profiles-user = 使用者
titlebar-profiles-manage = 管理設定檔

## Body parts
body_part-NONE = 未分配
body_part-HEAD = 頭部
body_part-NECK = 頸部
body_part-RIGHT_SHOULDER = 右肩
body_part-RIGHT_UPPER_ARM = 右上臂
body_part-RIGHT_LOWER_ARM = 右前臂
body_part-RIGHT_HAND = 右手
body_part-RIGHT_UPPER_LEG = 右大腿
body_part-RIGHT_LOWER_LEG = 右腳踝
body_part-RIGHT_FOOT = 右腳
body_part-UPPER_CHEST = 上胸
body_part-LOWER_CHEST = 下胸
body_part-UPPER_WAIST = 上腰
body_part-LOWER_WAIST = 下腰
body_part-HIP = 臀部
body_part-LEFT_SHOULDER = 左肩
body_part-LEFT_UPPER_ARM = 左上臂
body_part-LEFT_LOWER_ARM = 左前臂
body_part-LEFT_HAND = 左手
body_part-LEFT_UPPER_LEG = 左大腿
body_part-LEFT_LOWER_LEG = 左腳踝
body_part-LEFT_FOOT = 左腳
body_part-LEFT_THUMB_METACARPAL = 左拇指掌骨
body_part-LEFT_THUMB_PROXIMAL = 左拇指近端
body_part-LEFT_THUMB_DISTAL = 左拇指遠端
body_part-LEFT_INDEX_PROXIMAL = 左食指近端
body_part-LEFT_INDEX_INTERMEDIATE = 左食指中端
body_part-LEFT_INDEX_DISTAL = 左食指遠端
body_part-LEFT_MIDDLE_PROXIMAL = 左中指近端
body_part-LEFT_MIDDLE_INTERMEDIATE = 左中指中端
body_part-LEFT_MIDDLE_DISTAL = 左中指遠端
body_part-LEFT_RING_PROXIMAL = 左無名指近端
body_part-LEFT_RING_INTERMEDIATE = 左無名指中端
body_part-LEFT_RING_DISTAL = 左無名指遠端
body_part-LEFT_LITTLE_PROXIMAL = 左小指近端
body_part-LEFT_LITTLE_INTERMEDIATE = 左小指中端
body_part-LEFT_LITTLE_DISTAL = 左小指遠端
body_part-RIGHT_THUMB_METACARPAL = 右拇指掌骨
body_part-RIGHT_THUMB_PROXIMAL = 右拇指近端
body_part-RIGHT_THUMB_DISTAL = 右拇指遠端
body_part-RIGHT_INDEX_PROXIMAL = 右食指近端
body_part-RIGHT_INDEX_INTERMEDIATE = 右食指中端
body_part-RIGHT_INDEX_DISTAL = 右食指遠端
body_part-RIGHT_MIDDLE_PROXIMAL = 右中指近端
body_part-RIGHT_MIDDLE_INTERMEDIATE = 右中指中端
body_part-RIGHT_MIDDLE_DISTAL = 右中指遠端
body_part-RIGHT_RING_PROXIMAL = 右無名指近端
body_part-RIGHT_RING_INTERMEDIATE = 右無名指中端
body_part-RIGHT_RING_DISTAL = 右無名指遠端
body_part-RIGHT_LITTLE_PROXIMAL = 右小指近端
body_part-RIGHT_LITTLE_INTERMEDIATE = 右小指中端
body_part-RIGHT_LITTLE_DISTAL = 右小指遠端
body_part-LEFT_BIG_TOE = 左腳大腳趾
body_part-LEFT_INDEX_TOE = 左腳第二腳趾
body_part-LEFT_MIDDLE_TOE = 左腳第三腳趾
body_part-LEFT_RING_TOE = 左腳第四腳趾
body_part-LEFT_LITTLE_TOE = 左腳小腳趾
body_part-RIGHT_TOES = 右腳趾
body_part-RIGHT_BIG_TOE = 右腳大腳趾
body_part-RIGHT_INDEX_TOE = 右腳第二腳趾
body_part-RIGHT_MIDDLE_TOE = 右腳第三腳趾
body_part-RIGHT_RING_TOE = 右腳第四腳趾
body_part-RIGHT_LITTLE_TOE = 右腳小腳趾

## Proportions
skeleton_bone-NONE = 無
skeleton_bone-NECK = 頸部長度
skeleton_bone-NECK-desc = 這是從頭中央到脖子底部的距離。
    若要調整，請上下點頭（如同意、肯定般的樣子），或將頭倒向兩側肩膀，檢查
    其他追蹤器的數值跳動並變更此參數，直到數值跳動小到可以忽略不計。
skeleton_bone-torso_group = 軀幹長度
skeleton_bone-torso_group-desc = 這是從脖子底部到臀部的距離。
    若要調整，請站立並調整此參數，直到虛擬的臀部與實際臀部對齊。
skeleton_bone-UPPER_CHEST = 上胸長度
skeleton_bone-UPPER_CHEST-desc = 這是從脖子根部到胸部中央的距離。
    調整時，請先正確調整「{ skeleton_bone-torso_group }」，然後在各種姿勢下
    （坐下、彎腰、躺下等）修改此數值，直到您的虛擬脊椎與真實脊椎貼合。
skeleton_bone-LOWER_CHEST = 下胸長度
skeleton_bone-LOWER_CHEST-desc = 這是從胸部中央到脊椎中央的距離。
    調整時，請先正確調整「{ skeleton_bone-torso_group }」，然後在各種姿勢下
    （坐下、彎腰、躺下等）修改此數值，直到您的虛擬脊椎與真實脊椎貼合。
skeleton_bone-UPPER_WAIST = 上腰長度
skeleton_bone-UPPER_WAIST-desc = 這是從脊椎中央到肚臍略上方的距離。
    調整時，請先正確調整「{ skeleton_bone-torso_group }」，然後在各種姿勢下
    （坐下、彎腰、躺下等）修改此數值，直到您的虛擬脊椎與真實脊椎貼合。
skeleton_bone-LOWER_WAIST = 下腰長度
skeleton_bone-LOWER_WAIST-desc = 這是從肚臍略上方到肚臍略下方的距離。
    調整時，請先正確調整「{ skeleton_bone-torso_group }」，然後在各種姿勢下
    （坐下、彎腰、躺下等）修改此數值，直到您的虛擬脊椎與真實脊椎貼合。
skeleton_bone-HIP = 臀部長度
skeleton_bone-HIP-desc = 這是從肚臍略下方到髖部的距離。
    調整時，請先正確設定「{ skeleton_bone-torso_group }」，然後在各種姿勢下
    （坐下、彎腰、躺下等）修改此數值，直到您的虛擬脊椎與真實脊椎貼合。
skeleton_bone-HIPS_WIDTH = 臀部寬度
skeleton_bone-HIPS_WIDTH-desc = 這是兩腿之間的起始距離。
    若要調整，請站直進行完整重置後，修改到虛擬的腿部與實際腿部對齊。
skeleton_bone-leg_group = 腿部長度
skeleton_bone-leg_group-desc = 這是從髖部到腳部的距離。
    調整時，請先正確調整「{ skeleton_bone-torso_group }」，然後修改此數值，
    直到您的虛擬腳部與真實腳部處於同一高度。
skeleton_bone-UPPER_LEG = 大腿長度
skeleton_bone-UPPER_LEG-desc = 這是從髖部到膝蓋的距離。
    調整時，請先正確調整「{ skeleton_bone-leg_group }」，然後修改此數值，
    直到您的虛擬膝蓋與真實膝蓋處於同一高度。
skeleton_bone-LOWER_LEG = 小腿長度
skeleton_bone-LOWER_LEG-desc = 這是從膝蓋到腳踝的距離。
    調整時，請先正確調整「{ skeleton_bone-leg_group }」，然後修改此數值，
    直到您的虛擬膝蓋與真實膝蓋處於同一高度。
skeleton_bone-FOOT_DISTANCE = 腳踝高度
skeleton_bone-FOOT_DISTANCE-desc = 從腳踝樞軸到地面的垂直距離。
skeleton_bone-FOOT_LENGTH = 腳部長度
skeleton_bone-FOOT_LENGTH-desc = 這是從腳踝到腳趾的距離。
    若要調整，請踮起腳尖，修改此數值，直到虛擬的腳部與實際腳部對齊。
skeleton_bone-FOOT_SHIFT = 腳部偏移
skeleton_bone-FOOT_SHIFT-desc = 這是從膝蓋到腳踝的水平距離。
    用於移動腳部錨點位置以適配不同的虛擬形象骨架。
    調整時，在遊戲內校準後將腳尖向下壓。如果腿跟著下移，則調大此值；
    如果腿向上抬，則調小此值。更改後請務必重新校準。
skeleton_bone-SHOULDERS_DISTANCE = 肩膀距離
skeleton_bone-SHOULDERS_DISTANCE-desc = 這是從脖子根部到肩膀的垂直距離。
    調整時，請先將「{ skeleton_bone-UPPER_ARM }」設為 0，然後修改此數值，
    直到您的虛擬手肘追蹤器在垂直方向上與真實肩膀對齊。
skeleton_bone-SHOULDERS_WIDTH = 肩膀寬度
skeleton_bone-SHOULDERS_WIDTH-desc = 這是雙肩之間的水平距離。
    調整時，請先將「{ skeleton_bone-UPPER_ARM }」設為 0，然後修改此數值，
    直到您的虛擬手肘追蹤器在水平方向上與真實肩膀對齊。
skeleton_bone-arm_group = 手臂長度
skeleton_bone-arm_group-desc = 這是從肩膀到手腕的距離。
    調整時，請先正確調整「{ skeleton_bone-SHOULDERS_DISTANCE }」，將「{ skeleton_bone-HAND }」
    設為 0，然後修改此數值直到您的手部追蹤器與手腕對齊。
skeleton_bone-UPPER_ARM = 上臂長度
skeleton_bone-UPPER_ARM-desc = 這是從肩膀到手肘的距離。
    調整時，請先正確調整「{ skeleton_bone-arm_group }」，然後修改此數值，
    直到您的手肘追蹤器與真實手肘對齊。
skeleton_bone-LOWER_ARM = 前臂長度
skeleton_bone-LOWER_ARM-desc = 這是從手肘到手腕的距離。
    調整時，請先正確調整「{ skeleton_bone-arm_group }」，然後修改此數值，
    直到您的手肘追蹤器與真實手肘對齊。
skeleton_bone-HAND = 手部長度
skeleton_bone-HAND-desc = 這是從手腕到指關節的距離。
    調整時，請先正確調整「{ skeleton_bone-arm_group }」，然後修改此數值，
    直到您的手部追蹤器在垂直方向上與真實指關節對齊。

## Tracker reset buttons
reset-reset_all = 重置軀幹比例
reset-reset_all_warning-reset = 重置軀幹比例
reset-reset_all_warning-cancel = 取消
reset-full = 完整重置
reset-mounting = 配戴重置
reset-mounting-feet = 重置腳部配戴
reset-mounting-toes = 腳趾校正
reset-mounting-fingers = 重置手指配戴
reset-yaw = 左右偏擺重置
reset-error-mounting-need_full_reset = 配戴校正前需要完整重置
reset-error-yaw-need_full_reset = 左右偏擺重置前需要完整重置
reset-error-need_positional_head = 踏步配戴校正需要搭配 VR 頭戴顯示器或是可定位的追蹤器
reset-error-no_trackers = 沒有可用的追蹤器
reset-error-no_feet_tracker = 未指定/沒有腳部追蹤器

## Navigation bar
navbar-home = 首頁
navbar-devices = Devices
navbar-body_proportions = 軀幹比例
navbar-trackers_assign = 追蹤器分配
navbar-mounting = 配戴校正
navbar-onboarding = 快速設定
navbar-recordings = 錄製與回放
navbar-settings = 詳細設定
navbar-connect_trackers = 連接追蹤器

## Biovision hierarchy recording
bvh-start_recording = 錄製 BVH 檔案
bvh-stop_recording = 儲存 BVH 紀錄
bvh-recording = 錄製中…
bvh-open_error = 無法開啟 BVH 檔案。請檢查儲存路徑和寫入權限。
bvh-save_title = 儲存 BVH 紀錄

## Motion recording and playback
motion-title = 動作錄製與回放
motion-record = 開始錄製
motion-open = 開啟動作紀錄
motion-recent = 最近錄製
motion-forget = 從最近錄製清單中移除 { $name }
motion-open-folder = 開啟所在資料夾
motion-folder-error = 無法開啟所在資料夾。
motion-open-error = 無法開啟 { $name }。
motion-record-description = 記錄追蹤器資料、設定變更和校正操作。
motion-open-description = 回放 .dangofbt_rec 檔案，跳至各項操作查看動作。
motion-starting = 正在啟動錄製…
motion-recording = 錄製中 · { $time }
motion-saving = 正在儲存動作紀錄…
motion-saved = 已儲存動作紀錄 · { $time }
motion-error = 錄製失敗 · { $time }
motion-background = 切換到其他頁面後仍會繼續錄製。可在頂端的控制列停止並儲存。
motion-stop = 停止並儲存
motion-hide = 返回追蹤畫面
motion-review = 檢視動作紀錄
motion-info = 追蹤器：{ $count } · { $build } · { $platform }
motion-back = 關閉動作紀錄
motion-incomplete = 錄製中斷，只能播放已復原的部分。
motion-offline = 離線回放
motion-comparison = 這段動作是在其他版本或平台上錄製的。比對動作時，可能會看到些微差異。
motion-timeline = 播放位置
motion-prev = 上一影格
motion-next = 下一影格
motion-play = 播放
motion-pause = 暫停
motion-rewind = 快退 { $seconds } 秒
motion-forward = 快轉 { $seconds } 秒
motion-speed = 播放速度
motion-events = 事件
motion-inspect = 檢視詳細資料
motion-excerpt = 剪輯
motion-no-events = 這段動作紀錄中沒有事件。
motion-in = 設定起點
motion-out = 設定終點
motion-export = 另存片段為…
motion-exported = 已儲存片段。

## Tracking pause
tracking-unpaused = 暫停追蹤
tracking-paused = 解除暫停追蹤

## Widget: Developer settings
widget-developer_mode = 開發者選項
widget-developer_mode-high_contrast = 高對比 UI
widget-developer_mode-precise_rotation = 顯示精確旋轉
widget-developer_mode-fast_data_feed = 快速資料更新
widget-developer_mode-raw_slime_rotation = 顯示原始旋轉

## Widget: IMU Visualizer
widget-imu_visualizer = 旋轉
widget-imu_visualizer-preview = 預覽
widget-imu_visualizer-hide = 隱藏
widget-imu_visualizer-rotation_raw = 原始旋轉
widget-imu_visualizer-rotation_preview = 預覽
widget-imu_visualizer-acceleration = 加速度
widget-imu_visualizer-position = 位置
widget-imu_visualizer-continuous_calibration = 持續校正

## Tracker status
tracker-status-none = 無
tracker-status-busy = 忙碌
tracker-status-error = 錯誤
tracker-status-disconnected = 連線中斷
tracker-status-occluded = 被遮擋
tracker-status-ok = 已連線
tracker-status-timed_out = 已逾時
tracker-status-sleeping = 睡眠中

## Tracker status columns
tracker-table-column-name = 名稱
tracker-table-column-type = 類型
tracker-table-column-battery = 電量
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = 溫度 ℃
tracker-table-column-linear-acceleration = 加速度 X/Y/Z
tracker-table-column-rotation = 旋轉 X/Y/Z
tracker-table-column-position = 位置 X/Y/Z
tracker-table-column-continuous_calibration = 持續校正
tracker-table-column-url = URL
tracker-table-column-pairing_id = 配對序號

## Tracker rotation
tracker-rotation-front = 前
tracker-rotation-front_left = 左前方
tracker-rotation-front_right = 右前方
tracker-rotation-left = 左
tracker-rotation-right = 右
tracker-rotation-back = 後
tracker-rotation-back_left = 左後方
tracker-rotation-back_right = 右後方
tracker-rotation-custom = 自訂
tracker-rotation-mounting_reset = （使用配戴校正的方位）
tracker-mounting-angle = 配戴角
tracker-mounting-angle-value = 配戴角 { $angle }
tracker-mounting-angle-reference = 後方 0° · 左側 +90° · 右側 −90° · 前方 ±180°
tracker-heading-correction = 航向修正
preview-tracker-mounts = 黃色朝外，青色指向裝置頂部。位置僅供示意。

## Tracker information
tracker-infos-manufacturer = 製造商
tracker-infos-display_name = 顯示名稱
tracker-infos-custom_name = 自訂名稱
tracker-infos-url = 追蹤器 URL
tracker-infos-hardware_identifier = 硬體 ID
tracker-infos-mac_address = MAC 位址
tracker-infos-imu = 慣性測量單元 (IMU)
tracker-infos-board_type = 主板
tracker-infos-network_version = 通訊協定版本
tracker-infos-pairing_id = 配對序號
tracker-infos-magnetometer = 磁力計
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] 已停用
    [ENABLED] 已啟用
    *[NOT_SUPPORTED] 不支援
    }
tracker-infos-packet_loss = 封包遺失
tracker-infos-packets_lost = 已遺失封包
tracker-infos-packets_received = 已接收封包

## Tracker settings
tracker-settings-back = 返回追蹤器列表
tracker-settings-title = 追蹤器設定
tracker-settings-assignment_section = 分配追蹤器
tracker-settings-assignment_section-description = 這個追蹤器分配到的身體部位
tracker-settings-mounting_section = 配戴方式
tracker-settings-mounting_section-description = 這個追蹤器要配戴在哪裡？
tracker-settings-mounting_section-edit = 編輯配戴方式
tracker-settings-use_mag = 允許使用這個追蹤器的磁力計

# Multiline!
tracker-settings-use_mag-description = 當允許使用磁力計時，此追蹤器是否應使用其磁力計來減少漂移？<b>切換此選項時請勿關閉追蹤器！</b>

    您需要先允許使用磁力計，<magSetting>點此前往設定</magSetting>。
tracker-settings-use_mag-label = 允許使用這個追蹤器的磁力計

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = 骨骼位移
tracker-settings-bone_offset_section-description = 骨骼相對於此追蹤器的偏移量，單位為公尺。
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = 追蹤器名稱
tracker-settings-name_section-description = 給它起一個可愛的名字吧 owo
tracker-settings-name_section-placeholder = ↖★煞氣a黑貓☆↘的美味右腿
tracker-settings-name_section-label = 追蹤器名稱
tracker-settings-name_section-save_error = 無法儲存追蹤器名稱。
tracker-settings-forget = 忘記追蹤器
tracker-settings-forget-description = 中斷追蹤器連線並將其從 { -app-name } 中移除，同時清除已儲存的設定（身體部位、穿戴方向、名稱）。若追蹤器仍處於開機狀態，它會出現在首頁的新追蹤器列表中以便重新新增。
tracker-settings-forget-label = 忘記追蹤器
tracker-settings-forget-modal-title = 要忘記此追蹤器嗎？
tracker-settings-forget-modal-cancel = 取消
tracker-settings-forget-modal-confirm = 忘記追蹤器
tracker-settings-imu_graphs-title = 即時追蹤器資料
tracker-settings-imu_graphs-raw_accel = 原始加速度
tracker-settings-imu_graphs-linear_accel = 線性加速度
tracker-settings-imu_graphs-raw_rotation = 原始旋轉
tracker-settings-imu_graphs-rotation = 旋轉
tracker-settings-imu_graphs-live-pause = 暫停即時更新
tracker-settings-imu_graphs-live-resume = 繼續即時更新
tracker-settings-update-unavailable-v2 = 未找到可用版本
tracker-settings-update-incompatible = 電路板不相容，無法更新。
tracker-settings-update-low-battery = 無法更新，電池電量低於 50%
tracker-settings-update-up_to_date = 已為最新版本
tracker-settings-update-blocked = 目前沒有可用的更新；沒有其他可用版本。
tracker-settings-update = 立即更新
tracker-settings-update-title = 韌體版本
tracker-settings-current-version = 目前版本
tracker-settings-latest-version = 最新版本
tracker-settings-build-date = 建置日期
tracker-settings-bootloader = 啟動載入程式
device-firmware-target = 目標板
device-firmware-size = 韌體大小
device-firmware-ota = OTA 協定版本
device-firmware-flash-base = 快閃記憶體基底位址
device-firmware-refresh = 重新整理韌體資訊
device-firmware-pending = 正在重新整理…
device-firmware-success = 資訊已更新
device-firmware-failed = 重新整理失敗

## Dongle settings
dongle-infos-model = 型號
dongle-infos-hardware_revision = 硬體版本
dongle-status-connected = 已連接
dongle-status-disconnected = 連線中斷
dongle-detail-open_serial_console = 裝置主控台 ({ $port })
dongle-settings-back = 返回追蹤器列表
dongle-settings-title = 接收器設定
dongle-settings-name_section = 接收器名稱
dongle-settings-name_section-description = 給它起一個可愛的名字吧 owo
dongle-settings-name_section-placeholder = 阿喵的那隻 usb
dongle-settings-update = 立即更新
dongle-settings-update-title = 韌體版本
dongle-settings-paired_trackers = 已配對的追蹤器
dongle-settings-paired_trackers-empty = 追蹤器尚未配對至此接收器。
dongle-settings-pair = 配對追蹤器
dongle-settings-forget_tracker = 忘記
dongle-settings-forget_tracker_aria = 移除 { $name }
dongle-settings-telemetry-title = 即時遙測
dongle-settings-telemetry-select_trackers = 選擇追蹤器
dongle-settings-telemetry-select_trackers-summary = { $count } / { $total } 個追蹤器
dongle-settings-telemetry-show_min_max = 最小/最大
dongle-settings-telemetry-chart_rssi = 訊號強度 (RSSI) · dBm
dongle-settings-telemetry-chart_loss = 封包遺失率 · %
dongle-settings-telemetry-chart_gaps = 封包遺失間隔 · 相對於 TPS 的封包間隔
dongle-settings-telemetry-footnote = 封包遺失間隔會顯示封包更新頻率晚於追蹤器的 TPS 的區間，越寬越深的標記表示更長的封包遺失間隔。

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = 暫停即時遙測
dongle-settings-telemetry-live-resume = 恢復即時遙測

## Tracker part card info
tracker-part_card-unassigned = 未分配

## Body assignment menu
body_assignment_menu = 將這個追蹤器配戴在哪裡？
body_assignment_menu-description = 選擇要將此追蹤器分配到的身體部位。除了逐個設定外，你也可以一次設定所有追蹤器。
body_assignment_menu-manage_trackers = 管理所有追蹤器

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>警告：</b>將追蹤器戴在頸部有致命危險，綁太緊可能會阻礙頭部
    血液循環，進而導致窒息。
tracker_selection_menu-neck_warning-done = 我已瞭解其風險
tracker_selection_menu-neck_warning-cancel = 取消

## Mounting menu
mounting_selection_menu = 你想將此追蹤器戴在哪裡？
mounting_selection_menu-close = 關閉

## Sidebar settings
settings-advanced_section = 進階設定
settings-sidebar-profiles = 設定檔
settings-profiles-settings = 系統設定檔
settings-profiles-settings-description = 包含您的追蹤器、輸出、重設、快捷鍵與其他所有設定。切換後立即套用。
settings-profiles-user = 使用者設定檔
settings-profiles-user-description = 佩戴追蹤器的使用者資料：身高與身體比例。
settings-profiles-new_settings = 新增設定檔
settings-profiles-new_user = 新增設定檔
settings-profiles-default_name = 設定檔 { $n }
settings-profiles-start_from = 建立來源
settings-profiles-start_from-defaults = 預設值
settings-profiles-start_from-copy = { $name } 的複本
settings-profiles-name = 設定檔名稱
settings-profiles-create = 建立
settings-profiles-save = 儲存
settings-profiles-cancel = 取消
settings-profiles-rename = 重新命名
settings-profiles-duplicate = 複製
settings-profiles-delete = 刪除
settings-profiles-delete-active = 請先選擇其他設定檔，再刪除此設定檔
settings-profiles-delete_action = 刪除
settings-profiles-delete_confirm = 要刪除「{ $name }」嗎？此操作無法復原。
settings-profiles-copy_name = { $name } 複本
settings-profiles-error-invalid_kind = 缺少設定檔類型。
settings-profiles-error-invalid_name = 名稱只能包含字母、數字、空格、- 與 _，且不得超過 64 個字元。
settings-profiles-error-already_exists = 已有同名的設定檔。
settings-profiles-error-not_found = 此設定檔已不存在。
settings-profiles-error-is_active = 無法刪除目前正在使用的設定檔，請先切換至其他設定檔。
settings-sidebar-search = 搜尋設定與頁面
settings-sidebar-search-empty = 找不到符合搜尋條件的項目
settings-sidebar-search-hint = 輸入關鍵字以搜尋所有設定與頁面
settings-sidebar-search-navigate = 導覽
settings-sidebar-search-open = 開啟
settings-sidebar-search-close = 關閉
settings-search-section-page = 頁面
settings-search-manual_proportions = 手動調整軀幹比例
settings-sidebar-general = 一般設定
settings-sidebar-outputs = 輸出
settings-sidebar-routing = 骨骼路由
settings-sidebar-driver = SteamVR / Monado 驅動程式
settings-sidebar-resets = 重置
settings-sidebar-continuous_calibration = 持續校正
settings-sidebar-tracking = 追蹤
settings-sidebar-trackers = 追蹤器
settings-sidebar-interface = 使用者介面
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = 動捕與 VMC
settings-sidebar-utils = 工具
settings-sidebar-serial = 裝置主控台
settings-sidebar-logs = 日誌
settings-sidebar-appearance = 外觀
settings-sidebar-home = 主畫面
settings-sidebar-checklist = 追蹤清單
settings-sidebar-behavior = 行為
settings-sidebar-firmware-tool = DIY 韌體工具
settings-sidebar-vrc_warnings = VRChat 配置警告
settings-sidebar-advanced = 進階

## Bone routing settings
settings-routing = 骨骼路由
settings-routing-description = 選擇每個輸出方法要傳送哪些資料。
    SteamVR/Monado、VRChat OSC、VMC 可以個別接收不同組合的身體部位。
settings-routing-mode = 路由模式
settings-routing-automatic-label = 自動調整路由
settings-routing-automatic-description = 自動將每個骨骼傳送至最佳輸出，避免重複傳送。關閉後可手動為每個骨骼選擇輸出。
settings-routing-bone = 骨骼
settings-routing-cell-required = 此輸出方法為必要
settings-routing-cell-unavailable = 在此平台無法使用此輸出方法
settings-routing-cell-duplicate = 骨骼已被路由到多個輸出方法，可能導致應用程式出現重複的追蹤器
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    *[other] 已
    }被路由到多個輸出方法（{ $outputs }），可能導致應用程式出現重複的追蹤器。
settings-routing-outputs = 輸出方法
settings-routing-bones = 骨骼
settings-routing-bones-description = 關閉自動路由後，可手動為各輸出選擇骨骼。
settings-routing-legend-sent = 已傳送
settings-routing-legend-not_sent = 支援但未傳送
settings-routing-legend-unsupported = 不支援
settings-routing-legend-editable = 可切換
settings-routing-output-driver = SteamVR / Monado 驅動程式
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $routed } / { $accepts } 骨骼已路由
settings-routing-output-badge-sending = 發送中
settings-routing-output-sending-description = 已連接，正在透過此輸出方法傳送骨骼資料。
settings-routing-output-badge-stopped = 未執行
settings-routing-output-stopped-description = SteamVR 或 Monado 驅動程式未連接。
settings-routing-output-badge-idle = 待機中
settings-routing-output-idle-description = 已啟用，但尚未找到遠端節點。
settings-routing-output-badge-off = 關閉
settings-routing-output-off-description = 在設定中已被關閉。
settings-routing-output-badge-empty = 沒有路由
settings-routing-output-empty-description = 已啟用，但沒有骨骼路由到這個輸出方法。
settings-routing-output-badge-unavailable = 無法使用
settings-routing-output-unavailable-description = 輸出方法不支援這個平台。
settings-routing-group-spine = 脊椎與軀幹
settings-routing-group-legs = 腿部
settings-routing-group-arms = 手臂
settings-routing-group-fingers = 手指
settings-routing-row-left_fingers = 左手手指
settings-routing-row-right_fingers = 右手手指
settings-routing-group-toes = 腳趾
settings-routing-row-left_toes = 左腳腳趾
settings-routing-row-right_toes = 右腳腳趾
settings-routing-hands-warning = 連接相容的控制器時，{ -app-name } 會提供已追蹤的手指關節資料。未連接控制器時，SteamVR 會改用虛擬手。
settings-routing-hands-question = 要將這隻手的資料傳送至 SteamVR 嗎？
settings-routing-hands-warning-cancel = 取消
settings-routing-hands-warning-done = 路由手部追蹤器
settings-routing-skeletal_hands = 將這隻手的資料傳送至 SteamVR 以追蹤手指。相容的控制器仍可正常操作，並為未追蹤的關節提供資料。
settings-routing-legs-foot_merge_note = 對於虛擬追蹤器輸出，每條腿的小腿（腳踝）與腳部追蹤器會融合為一個腳部追蹤器輸出，因此輸出的虛擬追蹤器數量可能少於實際佩戴數量。VMC 仍會分別輸出小腿與腳部骨骼。
settings-routing-virtual_hand_suppressed-note = 控制器追蹤回退時，手指追蹤仍可用。控制器中斷連線後，需要同側的手腕 IMU 和至少一個手指感測器才能啟用虛擬手。

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado 驅動程式
settings-driver-description = SlimeVR 驅動程式的設定，用於 SteamVR 與 Monado 等。
settings-driver-output_group = 輸出
settings-driver-data_group = 送出的資料
settings-driver-enable = 啟用
settings-driver-enable-description = 透過 SlimeVR 驅動程式與 SteamVR 或 Monado 收發追蹤器資料。若關閉此選項，它們將完全無法連線至 { -app-name }。
settings-driver-status-title = 狀態
settings-driver-status-connection = 驅動程式連接狀態
settings-driver-status-badge-connected = 已連接
settings-driver-status-badge-waiting = 等待中
settings-driver-status-badge-disabled = 關閉
settings-driver-status-badge-unavailable = 無法使用
settings-driver-status-badge-not_sending = 未傳送
settings-driver-status-connection-connected = 驅動程式已連接並接收追蹤器資訊。
settings-driver-status-connection-input_only = 虛擬追蹤器輸出已關閉，頭顯與控制器輸入仍可使用。
settings-driver-status-connection-no_trackers = 驅動程式已連接，但目前未輸出任何虛擬追蹤器。
settings-driver-status-connection-waiting = 等待 SteamVR/Monado 透過 SlimeVR 驅動程式連接追蹤器。
settings-driver-status-connection-disabled = 已關閉，不使用此方法連接。
settings-driver-status-connection-unavailable = 輸出方法在此平台上無法使用。
settings-driver-status-trackers = 輸出追蹤器
settings-driver-status-trackers-count = { $count } 個虛擬追蹤器
settings-driver-status-trackers-off = 已關閉向 SteamVR 傳送追蹤器，頭顯與控制器輸入仍可使用。
settings-driver-status-trackers-empty-auto = 目前沒有可自動輸出的虛擬追蹤器，請檢查追蹤器部位分配與「骨骼路由」。
settings-driver-status-trackers-empty-manual = 目前沒有可輸出的虛擬追蹤器，請檢查「骨骼路由」中已選骨骼與手部追蹤設定。
settings-driver-foot_merge_note = 每條腿的小腿（腳踝）與腳部追蹤器會融合為一個腳部追蹤器輸出，因此 SteamVR / Monado 顯示的追蹤器數量可能少於實際佩戴數量。
settings-driver-bones = 傳送的骨骼
settings-driver-bones-description = 在骨骼路由中，哪些骨骼會以此方法輸出。
settings-driver-bones-link = 開啟骨骼路由
settings-driver-velocity = 傳送速度
settings-driver-velocity-description = 傳送直線速度與角速度到驅動程式，以允許 SteamVR/Monado 預測姿勢，與保持支援此資料類型的應用程式的相容性。
settings-driver-keep_output_on_exit = 退出時保持 SteamVR 追蹤器輸出
settings-driver-keep_output_on_exit-description = 退出或升級重啟應用時，在 SteamVR 中保持虛擬追蹤器連線與最後姿態，避免遊戲內追蹤器斷開重置。僅對內建的 { -app-name } OpenVR 驅動生效。
settings-driver-controller_fallback-group = 控制器追蹤回退
settings-driver-controller_fallback-description = 當控制器光學追蹤遺失或偏離時，使用已校準的上臂、前臂與手部 IMU 追蹤器驅動 SteamVR 控制器。需要內建的 { -app-name } OpenVR 驅動程式。
settings-driver-controller_fallback-beta_badge = 測試版
settings-driver-controller_fallback-beta_notice = 此功能目前仍處於測試階段，尚未完整驗證實際可用性。若出現控制器姿態異常，請關閉此開關。
settings-driver-controller_fallback-enable = 啟用控制器追蹤回退
settings-driver-controller_fallback-enable-description = 每側支援的手部需配備已校準的上臂、前臂與手部 IMU 追蹤器，並搭配 6DoF 頭顯。握持已追蹤的控制器執行一次完全重設，即可配對剛體偏移。
settings-driver-controller_fallback-deadzone = 姿態死區
settings-driver-controller_fallback-deadzone-description = IMU 與控制器位置之間的距離閾值，超出後即由回退機制接管。
settings-driver-controller_fallback-interpolation = 平滑交接
settings-driver-controller_fallback-interpolation-description = 在插值範圍內進入或退出回退接管時，平滑混合控制器的位置與旋轉。
settings-driver-controller_fallback-interpolation_range = 插值範圍
settings-driver-controller_fallback-interpolation_range-description = 套用交接平滑混合的最大距離；超過此距離的跳變會立即切換。
steamvr-fingers-reconnect-left = 請關閉左控制器後再重新開啟，以啟用手指追蹤。
steamvr-fingers-reconnect-right = 請關閉右控制器後再重新開啟，以啟用手指追蹤。
steamvr-fingers-reconnect-both = 請關閉左右控制器後再重新開啟，以啟用手指追蹤。
settings-driver-controller_fallback-left_hand = 左控制器
settings-driver-controller_fallback-right_hand = 右控制器
settings-driver-controller_fallback-virtual_hand_suppressed = 已暫停虛擬手腕追蹤器，避免重複輸出。手指追蹤仍可用。
settings-driver-controller_fallback-hook-peer_unsupported = 目前連線的驅動程式不支援控制器追蹤回退擴充功能。請切換至內建的 { -app-name } OpenVR 驅動程式。
settings-driver-controller_fallback-hook-runtime_unsupported = 此平台架構不支援控制器姿態攔截功能。
settings-driver-controller_fallback-hook-install_failed = 無法在目前的 SteamVR 工作階段中安裝控制器姿態掛鉤。
settings-driver-controller_fallback-state-unavailable = 無法使用
settings-driver-controller_fallback-state-checking = 檢查中
settings-driver-controller_fallback-state-needs_full_reset = 需要完全重設
settings-driver-controller_fallback-state-pairing = 配對中
settings-driver-controller_fallback-state-armed = 待命監控
settings-driver-controller_fallback-state-overriding = 回退接管中
settings-driver-controller_fallback-state-recovering = 恢復交接中
settings-driver-controller_fallback-state-suspended = 已暫停
settings-driver-controller_fallback-state_desc-unavailable = 此手部目前未啟用回退機制。
settings-driver-controller_fallback-state_desc-checking = 正在於待命前驗證控制器座標系與 SteamVR 的一致性。
settings-driver-controller_fallback-state_desc-needs_full_reset = 請握持已追蹤的控制器執行一次完全重設以配對偏移。
settings-driver-controller_fallback-state_desc-pairing = 請短暫保持穩定以鎖定控制器與手部之間的偏移。
settings-driver-controller_fallback-state_desc-armed = 正在監控控制器光學追蹤，遺失時將隨時接管。
settings-driver-controller_fallback-state_desc-overriding = 正在使用您的手臂與手部 IMU 追蹤器驅動控制器姿態。
settings-driver-controller_fallback-state_desc-recovering = 正在平滑混合並交回原生控制器追蹤。
settings-driver-controller_fallback-state_desc-suspended = 因追蹤已暫停或 IMU 資料過期而暫時掛起。
settings-driver-controller_fallback-availability-missing_hand_imu = 請為此手部分配一個實體 IMU 追蹤器。
settings-driver-controller_fallback-availability-missing_arm_imu = 請為此側分配實體上臂與前臂 IMU 追蹤器。
settings-driver-controller_fallback-availability-needs_imu_calibration = 請先執行一次完全重設，以校準手臂與手部 IMU。
settings-driver-controller_fallback-availability-source_unavailable = 此側有一個或多個手臂／手部 IMU 追蹤器處於離線或不可用狀態。
settings-driver-controller_fallback-availability-no_positional_head = 正在等待即時的 6DoF 頭顯位置資料。
settings-driver-controller_fallback-availability-depends_on_controller = 手臂鏈依賴 SteamVR 控制器輸入；請分配實體 IMU 以避免回饋迴路。
settings-driver-controller_fallback-availability-paused = 目前追蹤已暫停。
settings-driver-controller_fallback-availability-reset_in_progress = 正在執行重設。
settings-driver-controller_fallback-reason-tracking_lost = 原生控制器追蹤遺失；改由 IMU 驅動。
settings-driver-controller_fallback-reason-stalled = 原生控制器姿態串流停滯；改由 IMU 驅動。
settings-driver-controller_fallback-reason-diverged = 控制器姿態偏離超出死區；改由 IMU 驅動。
settings-driver-controller_fallback-reason-awaiting_native_motion = 請在追蹤視野內輕微移動控制器，以確認光學追蹤已恢復。
settings-driver-controller_fallback-reason-native_model_disagreement = 原生控制器移動平順，但與 IMU 姿態不一致；請執行完全重設重新校準。
settings-driver-controller_fallback-reason-transform_mismatch = 控制器座標系自我檢查與 SteamVR 原始姿態不符；為安全起見已停用接管。
settings-driver-controller_fallback-reason-no_controller = 未偵測到此手部已連線的 SteamVR 控制器。
settings-driver-controller_fallback-reason-space_unknown = 正在等待 SteamVR 站立遊玩空間的座標變換。
settings-driver-controller_fallback-reason-source_stale = 手臂／手部 IMU 姿態串流已過期；已交回原生追蹤。
settings-driver-controller_fallback-reason-budget_exhausted = 短暫遮擋補償已達時限，正在等待控制器恢復即時追蹤。
settings-driver-controller_fallback-mode-two_imu_armed = 正在監測控制器追蹤狀態，短暫遮擋時可由上臂和前臂 IMU 接手。
settings-driver-controller_fallback-mode-two_imu_overriding = 控制器暫時被遮擋，正由上臂和前臂 IMU 接手追蹤。

## Tracker mechanics
settings-general-mounting_method = 配戴校正方法
settings-general-mounting_method-pose_only = 僅用於姿勢型配戴校正。
settings-general-mounting_method-description = 校正追蹤器的配戴方向時，要使用哪種校正方法來進行。
settings-general-tracker_mechanics-filtering = 濾波
settings-general-tracker_mechanics-filtering-smoothing-strength = 平滑強度
settings-general-tracker_mechanics-filtering-smoothing-strength-description = 平滑追蹤器運動。設為 0 可停用。
settings-general-tracker_mechanics-filtering-prediction-strength = 預測強度
settings-general-tracker_mechanics-filtering-prediction-strength-description = 補償延遲。設為 0 可停用。
settings-general-fk_settings-reset_behaviour_group = 重置行為
settings-general-tracker_mechanics-yaw-reset-smooth-time = 左右偏擺重置平滑過渡時間
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = 進行左右偏移重置時，平滑化追蹤器的旋轉角度。0 秒會關閉此選項。
settings-general-tracker_mechanics-save_mounting_reset = 儲存自動配戴重置的校正
settings-general-tracker_mechanics-save_mounting_reset-description = 儲存自動配戴重置的校正，重新啟動 { -app-name } 後不需要再進行校正。
    本設定適用於動捕服，因為多次穿戴後追蹤器的位置不會變化。<b>不建議一般使用者使用！</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = 躺姿自動偏擺重置
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = 偵測到平躺或側躺時，自動改用頭頂與骨骼縱軸的水平方向執行偏擺重置。
    側躺重置時請保持腿部伸直、頭部保持中立。
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = 在搭載 M 系列晶片的 iPad 實機上，前往「設定」→「一般」→「驅動程式」，開啟 SlimeNRF。
hid-forward-title = 遠端接收器連線
hid-forward-description = 透過網路接收或轉發 SlimeNRF USB 接收器。
hid-forward-host = 接收
hid-forward-relay = 轉送
hid-forward-host-help = 使用連接在其他裝置上的接收器。開始監聽後，在兩端完成配對。
hid-forward-relay-help = 將本機的 USB 接收器轉送至受信任的主機。主機可以控制接收器並更新韌體。
hid-forward-name = 裝置名稱
hid-forward-port = UDP 連接埠
hid-forward-port-error = 請輸入 1 到 65535 之間的連接埠號碼。
hid-forward-target = 主機位址或配對連結
hid-forward-search = 尋找主機
hid-forward-searching = 正在尋找區域網路中的主機…
hid-forward-verify = 核對兩台裝置上的驗證碼，僅在相符時配對。
hid-forward-match = 驗證碼相符
hid-forward-reject = 拒絕
hid-forward-wait = 等待對方確認…
hid-forward-link-help = 手動配對時可輸入此位址，也可私下傳送一次性配對連結。建立新連結會讓舊連結失效。
hid-forward-copy = 複製配對連結
hid-forward-cancel-link = 取消連結
hid-forward-trusted = 受信任的裝置
hid-forward-forget = 忘記「{ $name }」？
hid-forward-remote = 遠端
hid-forward-network = 網路封包遺失率 { $loss }
hid-forward-radio = 無線封包遺失率 { $loss }
hid-forward-jitter = 抖動 { $time }
hid-forward-redundancy = 冗餘模式 { $mode }
hid-forward-permission = 區域網路存取權
hid-forward-permission-help = 允許存取區域網路，以尋找裝置並連線至主機。
hid-forward-allow = 允許存取
hid-forward-awake = 轉送時保持螢幕開啟
hid-forward-awake-help = 低延遲 Wi-Fi 僅在螢幕亮起且應用程式位於前景時生效。
hid-forward-active = 使用中的追蹤器和轉送的接收器共 { $count } 個
hid-forward-invalid-target = 請輸入有效的主機位址和連接埠，或配對連結。
hid-forward-denied = 配對要求遭拒或已過期。請在兩台裝置上重新開始。
hid-forward-pin-changed = 主機身分已變更。請先確認裝置，再移除已儲存的身分。
hid-forward-interfaces = 可用網路介面
hid-forward-redundancy-mode = 運動資料冗餘
hid-forward-redundancy-mode-help = 自動模式僅在偵測到網路封包遺失時啟用冗餘副本。可在高干擾 Wi-Fi 或測試時強制指定等級。
hid-forward-redundancy-auto = 自動
hid-forward-redundancy-off = 關閉
hid-forward-redundancy-copy1 = 強制 Copy-1
hid-forward-redundancy-copy2 = 強制 Copy-2
hid-forward-battery = 背景電池策略
hid-forward-battery-restricted = 受省電限制
hid-forward-battery-unrestricted = 無限制
hid-forward-battery-restricted-help = 系統省電最佳化可能會在關閉螢幕後暫停或中斷轉發。請允許背景無限制執行，以維持關閉螢幕時的穩定轉發。
hid-forward-battery-unrestricted-help = 已允許背景無限制執行。部分機型在關閉螢幕後仍可能降低 Wi-Fi 回應速度或限制 USB 供電。
hid-forward-battery-allow = 允許無限制
hid-forward-service-inactive = Android 前景追蹤服務未執行。請重新開啟應用程式，或在系統設定中允許通知與背景執行。
settings-general-tracker_mechanics-magnetometer_group = 磁力計
settings-general-tracker_mechanics-connection_group = 連線
settings-general-tracker_mechanics-use_mag_on_all_trackers = 在支援的 Wi-Fi 追蹤器上啟用磁力計
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = 磁場穩定時，使用磁力計可減少漂移。可在個別追蹤器的設定中關閉。HID 追蹤器的磁力計狀態由韌體回報，不受此開關影響。<b>切換時請勿關閉追蹤器電源！</b>
settings-general-tracker_mechanics-trackers_over_usb = 透過 USB 連接的追蹤器
settings-general-tracker_mechanics-trackers_over_usb-description = 透過 USB 接收 HID 追蹤器的資料，請確保連接的追蹤器已啟用<b>「透過 HID 連接」</b>的功能。
settings-general-tracker_mechanics-timeout_delay = 逾時延遲
settings-general-tracker_mechanics-timeout_delay-description = 追蹤器離線時，標記成「{ tracker-status-disconnected }」的時間。
settings-continuous_calibration-description = 6 軸追蹤器靜止時獨立補償航向漂移，運動時參考關節活動和軀幹平移。快速轉身或受撞擊時暫停腿部校正。啟用磁力計或用作光學參考的追蹤器保留自身航向。
settings-continuous_calibration-enabled-label = 啟用持續校正
settings-continuous_calibration-enabled-label-description = 自動補償 6 軸追蹤器的航向漂移。關閉後會清除已學習的航向修正值。
settings-continuous_calibration-status_group = 狀態
settings-continuous_calibration-status-correction = 校正狀態
settings-continuous_calibration-status-position = 目前偵測到的姿勢
settings-continuous_calibration-position-unknown = 未識別
settings-continuous_calibration-position-standing = 站立
settings-continuous_calibration-position-sitting = 坐姿
settings-continuous_calibration-position-flat = 在地上或平躺
settings-continuous_calibration-position-kneeling = 跪姿
settings-continuous_calibration-trackers-missing = 缺少以下部位的追蹤器：{ $parts }。
settings-continuous_calibration-status-badge-disabled = 已關閉
settings-continuous_calibration-status-badge-correcting = 運作中
settings-continuous_calibration-status-badge-not_correcting = 未校正
settings-continuous_calibration-status-text-disabled = 啟用持續校正可自動補償 6 軸追蹤器的航向漂移。
settings-continuous_calibration-status-text-correcting = 運動中難以判斷漂移時，保留上一次的修正量。
settings-continuous_calibration-trackers_group = 使用中的追蹤器
settings-continuous_calibration-tracker-tracking = 即時追蹤
settings-continuous_calibration-tracker-bypass-mag = 磁力計旁路
settings-continuous_calibration-tracker-bypass-ref = 光學參考
settings-continuous_calibration-tracker-none = 尚未連線已指派身體部位的追蹤器。
settings-continuous_calibration-tracker-sigma = 不確定度 ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = 配戴偏差 ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = 在此姿勢下不會校正移動中的追蹤器。
settings-continuous_calibration-status-pose-name = { $pose }。
settings-continuous_calibration-status-badge-pose-ready = 就緒
settings-continuous_calibration-status-badge-pose-not_recorded = 未錄製
settings-continuous_calibration-status-badge-pose-disabled = 已關閉
settings-continuous_calibration-status-badge-pose-unknown = 未識別
settings-continuous_calibration-status-pose-ready = 可以使用此姿勢校正移動中的追蹤器。
settings-continuous_calibration-status-pose-not_recorded = 請先錄製此姿勢，以便在此姿勢下校正移動中的追蹤器。
settings-continuous_calibration-status-pose-disabled = 此姿勢已關閉，因此不會在該姿勢下校正移動中的追蹤器。
settings-continuous_calibration-status-pose-unknown = 您目前的姿勢不符合任何已錄製姿勢，因此不會校正移動中的追蹤器。
settings-continuous_calibration-status-largest_correction = 最大校正量
settings-continuous_calibration-status-largest_correction-part = { $part }（自上次重設以來）。
settings-continuous_calibration-status-largest_correction-none = 自上次重設以來尚未校正任何追蹤器。
settings-continuous_calibration-status-largest_correction-off = 持續校正關閉時不會進行任何校正。
settings-continuous_calibration-poses_group = 放鬆姿勢
settings-continuous_calibration-poses_group-description = 持續校準需要了解您在各種遊玩姿勢下雙腿自然放鬆時的狀態，請錄製您常用的姿勢。僅會使用腿部與軀幹資料，手臂和手可以隨意擺放。
settings-continuous_calibration-pose-standing = 站立
settings-continuous_calibration-pose-standing-description = 自然放鬆站立，雙腿保持平時站姿。
settings-continuous_calibration-pose-sitting = 坐在椅子上
settings-continuous_calibration-pose-sitting-description = 放鬆坐在椅子上，雙腳自然接觸地面。
settings-continuous_calibration-pose-flat = 坐在地上或仰臥
settings-continuous_calibration-pose-flat-description = 放鬆坐在地上，雙腿向前伸展。
settings-continuous_calibration-badge-recorded = 已錄製
settings-continuous_calibration-badge-not_recorded = 未錄製
settings-continuous_calibration-badge-default = 預設
settings-continuous_calibration-record = 錄製
settings-continuous_calibration-record_again = 重新錄製
settings-continuous_calibration-toggle-record_first = 請先錄製此姿勢
settings-continuous_calibration-debug-label = 除錯資訊
settings-continuous_calibration-debug-description = 在回報與持續校正相關的問題時，請附上以下設定參數。
settings-continuous_calibration-debug-copy-label = 複製設定參數進剪貼簿
settings-continuous_calibration-debug-copy-short = 複製

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = 取消
settings-continuous_calibration-recorder-step-trackers = 追蹤器
settings-continuous_calibration-recorder-step-full_reset = 完整重設
settings-continuous_calibration-recorder-step-mounting = 穿戴方向校準
settings-continuous_calibration-recorder-step-feet_mounting = 腳部校準
settings-continuous_calibration-recorder-step-record = 錄製姿勢
settings-continuous_calibration-recorder-trackers-intro = 持續校準需要一個胸部、腰部或髖部追蹤器，加上雙大腿與雙腳踝追蹤器。
settings-continuous_calibration-recorder-trackers-assign = 指派追蹤器
settings-continuous_calibration-recorder-full_reset-intro = 姿勢需要基於已校準的追蹤器進行測量，因此請先執行完整重設。
settings-continuous_calibration-recorder-mounting-intro = 腿部朝向取決於追蹤器的穿戴方向，因此請先完成穿戴方向校準。
settings-continuous_calibration-recorder-feet_mounting-intro = 腳部角度取決於腳部追蹤器的穿戴方向，且腳部需要單獨進行校準。
settings-continuous_calibration-recorder-arms = 手臂和手可以隨意擺放。
settings-continuous_calibration-recorder-record-step-0 = 1. 點擊「開始」，然後擺好姿勢。
settings-continuous_calibration-recorder-record-step-1 = 2. 保持靜止，當所有追蹤器都穩定後即會自動儲存該姿勢。
settings-continuous_calibration-recorder-start = 開始
settings-continuous_calibration-recorder-start_over = 重新開始
settings-continuous_calibration-recorder-try_again = 重試
settings-continuous_calibration-recorder-redo_preparation = 重新準備
settings-continuous_calibration-recorder-live-hold = 請保持姿勢，讓追蹤器保持靜止。
settings-continuous_calibration-recorder-live-wrong_pose = 姿勢不正確。
settings-continuous_calibration-recorder-live-detected = 偵測到：{ $position }。
settings-continuous_calibration-recorder-live-not_still = 部分追蹤器未能保持靜止。
settings-continuous_calibration-recorder-live-missing = 缺少部分追蹤器。
settings-continuous_calibration-recorder-live-not_calibrated = 請先重設您的追蹤器。
settings-continuous_calibration-recorder-part-upper_body = 上半身
settings-continuous_calibration-recorder-state-still = 靜止
settings-continuous_calibration-recorder-state-moving = 移動中

## Keybinds Page
settings-keybinds-description = 變更不同捷徑的快捷鍵
keybind_config-keybind_name = 快捷鍵
keybind_config-keybind_value = 組合鍵
keybind_config-keybind_delay = 延遲（秒）
settings-keybinds_full-reset = 完整重設
settings-keybinds_yaw-reset = 偏航重設
settings-keybinds_mounting-reset = 重設穿戴方向
settings-keybinds_feet-mounting-reset = 重設腳部穿戴方向
settings-keybinds_pause-tracking = 暫停追蹤
settings-keybinds_reset-all-button = 重置全部設定
settings-keybinds-system-managed-description = 你的桌面環境會管理全域快捷鍵，因此需要從系統設定中更改。
settings-keybinds-open-system-settings-button = 開啟系統設定
settings-keybinds-system-managed-hint = 在系統設定中設定
settings-keybinds-unsupported-description = 此平台不支援全域快捷鍵。
settings-sidebar-keybinds = 快捷鍵
settings-keybinds-recorder-modal-title = 指定快捷鍵給
settings-keybinds-recorder-modal-unbind-button = 取消設定
settings-keybinds-recorder-modal-done-button = 完成
settings-keybinds-recorder-modal-cancel-button = 取消
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = 已被 { $name } 使用
settings-keybinds-click-to-record = 點擊以錄製快捷鍵
settings-keybinds-change-shortcut = 點擊以變更快捷鍵
settings-keybinds-reset-single = 重置快捷鍵回預設設定
settings-reset-single = 將本設定重設回預設值
settings-keybinds-recorder-hint-recording = 請按住要設定的鍵盤按鍵後放開
settings-keybinds-error-unsupported-key = 該按鍵無法設定為快捷鍵
settings-keybinds-error-add-modifier = 設定時請同時按住 Ctrl、Alt 或 Super

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = 地板限制

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = 腳滑補正
settings-general-fk_settings-leg_tweak-toe_snap = 腳趾跟地
settings-general-fk_settings-leg_tweak-foot_plant = 腳底貼地
settings-general-fk_settings-leg_tweak-skating_correction-amount = 腳滑補正量
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = 數值越高修正力度越強，但在部分動作中可能會降低準確度。
settings-general-fk_settings-leg_tweak-skating_correction-description = 修正腳部滑動現象，但在某些動作中可能會略微降低準確度。
settings-general-fk_settings-leg_tweak-floor_clip-description = 當腳部穿透地面時自動將其抬升，防止穿模。
settings-general-fk_settings-leg_tweak-toe_snap-description = 未使用腳部追蹤器時，在踮起腳尖時自動估算腳部旋轉。
settings-general-fk_settings-leg_tweak-foot_plant-description = 未使用腳部追蹤器時，讓接觸地面的雙腳保持與地面平行。
settings-general-fk_settings-leg_fk = 腿部追蹤
settings-general-fk_settings-knee_separation = 膝蓋張開角度
settings-general-fk_settings-knee_separation-description = 正值讓雙膝向外張開，負值讓雙膝向內靠攏。角度按每側大腿計算。
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = 強制重置腳部配戴
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = 使用普通的配戴重置時，強制重置腳部配戴。
settings-general-fk_settings-leg_fk-mounting_foot_yaw = 姿勢校準腳部外八角度
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = 進行姿勢配戴重置時假設的雙腳外旋角度，預設值為 0 度。
settings-general-fk_settings-constraints_group = 約束
settings-general-fk_settings-enforce_joint_constraints = 限制關節轉動範圍
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = 避免關節旋轉超出極限
settings-general-fk_settings-position_group = 定位追蹤
settings-general-fk_settings-ik = 定位資料
settings-general-fk_settings-ik-use_position-description = 在逆向運動學 (IK) 中使用追蹤器提供的位置資料。啟用後請務必執行完整重設並在遊戲內重新校準。
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = 重置頭戴顯示器上下旋轉
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = 進行重置時將頭戴顯示器的上下旋轉一併重置，若將頭戴顯示器戴在額頭以進行虛擬直播或動作捕捉時可以使用，進行 VR 時請勿使用。
settings-general-fk_settings-arms_mounting_reset_mode = 手臂配戴重置模式
settings-general-fk_settings-arms_mounting_reset_mode-description = 更改配戴重置時，手臂預期的姿勢。
settings-general-fk_settings-arms_mounting_reset_mode-back = 向後彎折
settings-general-fk_settings-arms_mounting_reset_mode-back-description = 重置時上臂向後，前臂向前，建議在 VR 中使用。
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T-pose
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = 重置時雙臂向兩側伸展。
settings-general-fk_settings-arms_mounting_reset_mode-forward = 向前伸平
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = 重置時雙臂向前伸展，建議在虛擬直播中使用。
settings-general-fk_settings-skeleton_settings-ratios = 骨架比例
settings-general-fk_settings-skeleton_settings-ratios-description = 微調骨架的運動行為。修改這些參數後可能需要重新調整身體比例。
settings-general-fk_settings-skeleton_settings-spine_curvature = 脊椎彎曲度
settings-general-fk_settings-skeleton_settings-spine_curvature-description = 彎腰時脊椎彎曲而非保持筆直的程度。數值較低時動作較硬挺，數值較高時動作較靈活。
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = 下脊椎無追蹤器時，從上脊椎推測其餘的脊椎追蹤器位置
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = 缺少脊椎追蹤器時，控制估算脊椎時依賴下方追蹤器而非上方追蹤器的程度。數值較低可增強髖部獨立性，數值較高可提升躺下時的穩定性。
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = 從上腿部的旋轉推測下腿部的旋轉
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = 大腿扭轉跟隨小腿的程度。動作捕捉建議設低，VR 遊玩建議設高。
settings-general-fk_settings-knee_alignment = 小腿內外翻補償
settings-general-fk_settings-knee_alignment-description = 針對站立與屈膝 90° 姿勢分別補償小腿外翻或內翻偏移。正值向外展開腳踝，負值向內收攏腳踝。
settings-general-fk_settings-knee_alignment-standing_left = 左小腿補償（站立）
settings-general-fk_settings-knee_alignment-standing_left-description = 站直時左小腿的向外 (+) 或向內 (-) 傾斜補償角度。
settings-general-fk_settings-knee_alignment-standing_right = 右小腿補償（站立）
settings-general-fk_settings-knee_alignment-standing_right-description = 站直時右小腿的向外 (+) 或向內 (-) 傾斜補償角度。
settings-general-fk_settings-knee_alignment-bent_left = 左小腿補償（屈膝 90°）
settings-general-fk_settings-knee_alignment-bent_left-description = 屈膝 90°（如坐姿）時左小腿的向外 (+) 或向內 (-) 偏移角度。
settings-general-fk_settings-knee_alignment-bent_right = 右小腿補償（屈膝 90°）
settings-general-fk_settings-knee_alignment-bent_right-description = 屈膝 90°（如坐姿）時右小腿的向外 (+) 或向內 (-) 偏移角度。
settings-general-fk_settings-self_localization-title = 動作捕捉模式
settings-general-fk_settings-self_localization-description = 無法取得頭部位置時，估算身體位移。有實測的頭部位置時，優先使用實測值。不開啟動作捕捉模式也能錄製 BVH 和使用 VMC。

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = 追蹤器操作
settings-general-gesture_control-description = 使用敲擊追蹤器的方法觸發重置。敲擊軀幹所配戴的最高的追蹤器會啟用左右偏擺重置，敲擊左腳配戴最高的追蹤器會觸發完整重置，敲擊右腳配戴最高的追蹤器會觸發配戴重置。請注意，需要在 0.3 秒內滿足敲擊次數才會觸發。

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    *[other] { $amount } 次敲擊
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers = { $amount } 個追蹤器
settings-general-gesture_control-BUTTON = 按鍵
settings-general-gesture_control-TAP = 輕拍
settings-general-gesture_control-BOTH = 兩者皆可
settings-general-gesture_control-column-action = 操作
settings-general-gesture_control-column-tracker = 追蹤器
settings-general-gesture_control-column-method = 觸發方式
settings-general-gesture_control-column-taps = 敲擊次數
settings-general-gesture_control-column-delay = 延遲
settings-general-gesture_control-yawReset-name = 左右偏擺重置
settings-general-gesture_control-fullReset-name = 完整重置
settings-general-gesture_control-mountingReset-name = 配戴校正

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = 超過輕拍閾值的追蹤器數量
settings-general-gesture_control-numberTrackersOverThreshold-description = 如果輕拍偵測無法正常運作，請調高此數值。請勿調得比實際所需更高，以免造成誤觸。

## Appearance settings
settings-interface-appearance = 外觀
settings-interface-appearance-text_group = 文字
settings-interface-appearance-language_group = 語言
settings-utils-advanced-developer_group = 開發者
settings-general-interface-dev_mode = 開發人員模式
settings-general-interface-dev_mode-description = 本功能會提供更深入的資料，也能與已連線的追蹤器進行更進一步的控制。
settings-general-interface-theme = 佈景主題色彩
settings-general-interface-theme-description = 整個介面使用的配色方案。
settings-general-interface-lang = 選擇語言
settings-general-interface-lang-description = 更改所使用的介面語言。
settings-general-interface-lang-placeholder = 選擇要使用的語言

# Keep the font name untranslated
settings-interface-appearance-font = UI 字體
settings-interface-appearance-font-description = 本設定會修改 UI 所使用的字體。
settings-interface-appearance-font-placeholder = 預設字體
settings-interface-appearance-font-os_font = 作業系統字體
settings-interface-appearance-font-dangofbt_font = 預設字體
settings-interface-appearance-font_size = 文字縮放
settings-interface-appearance-font_size-description = 本設定會影響整個 UI 的文字大小，除了本設定面板以外。

## Notification settings
settings-general-interface-feedback_sound = 聲音回饋
settings-general-interface-feedback_sound-description = 啟用本選項後，觸發重置時會發出提示音。
settings-general-interface-feedback_sound-volume = 聲音回饋音量
settings-general-interface-feedback_sound-volume-description = 重置提示音的音量大小。
settings-general-interface-connected_trackers_warning = 已連接追蹤器警告
settings-general-interface-connected_trackers_warning-description = 啟用本選項後，每次當退出 { -app-name } 時仍有追蹤器連接著會顯示通知，提醒你在使用完畢時關閉追蹤器電源來節省電池電量。

## Behavior settings
settings-interface-behavior = 行為
settings-interface-notifications = 通知
settings-interface-behavior-desktop_group = 桌面
settings-interface-behavior-input_group = 輸入
settings-interface-behavior-privacy_group = 隱私
settings-general-interface-use_tray = 最小化到系統列
settings-general-interface-use_tray-description = 本選項可以讓你在關閉視窗時不會關閉 { -app-name } 的伺服器程式，讓你在不受圖形介面的打擾下繼續使用追蹤器。
settings-general-interface-discord_presence = 在 Discord 上分享活動
settings-general-interface-discord_presence-description = 在 Discord 上顯示你正在使用 { -app-name }，以及使用中的追蹤器的數量。
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] 正在使用 { -app-name }
    *[other] 正在使用 { $amount } 個追蹤器
    }
settings-interface-behavior-error_tracking = 透過 Sentry.io 收集錯誤資訊
settings-interface-behavior-error_tracking-label = 向開發者傳送錯誤資訊
settings-interface-behavior-error_tracking-summary = 分享錯誤報告和診斷資料，協助我們發現並修復問題。
settings-interface-behavior-error_tracking-unconfigured = 未設定錯誤回報位址，不會將錯誤報告傳送至 SlimeVR 或任何外部伺服器。
settings-interface-behavior-error_tracking-no_personal_data = <b>我們不會收集個人資訊</b>，例如您的 IP 位址或無線網路憑證。{ -app-name } 重視您的隱私！
settings-interface-behavior-error_tracking-collects = 為了提供最佳的使用體驗，我們會收集：
settings-interface-behavior-error_tracking-collects-errors = 錯誤報告與效能指標
settings-interface-behavior-error_tracking-collects-system = 作業系統與追蹤器硬體資訊
settings-interface-behavior-error_tracking-collects-recordings = { -app-name } 介面操作錄影（文字欄位會予以隱藏）
settings-interface-behavior-error_tracking-collects-usage = 您使用了哪些功能
settings-interface-behavior-error_tracking-collects-proportions = 您的身體比例資料，以協助我們改進自動身體比例功能
settings-interface-behavior-error_tracking-footer = 這些資料僅會連結至隨機 ID，不會關聯到您的身分，並協助我們偵測 { -app-name } 的錯誤與問題。資料是透過 Sentry.io 收集。
settings-interface-behavior-error_tracking-details = 我們收集的資料
settings-interface-behavior-bvh_directory = BVH 紀錄儲存目錄
settings-interface-behavior-bvh_directory-description = 留空即可在每次錄製時選擇儲存檔案。變更從下次錄製起生效。
settings-interface-behavior-bvh_directory-label = 存放 BVH 紀錄的目錄
settings-interface-behavior-bvh_directory-browse = 選擇資料夾…
settings-interface-behavior-bvh_directory-clear = 清除
settings-interface-behavior-bvh_directory-placeholder = 每次儲存時詢問位置
settings-interface-behavior-skeleton_mesh = 骨骼預覽樣式
settings-interface-behavior-skeleton_mesh-description = 繪製預覽圖時以 3D 造形取代線條，低階機器請關閉此選項。
settings-interface-behavior-skeleton_mesh-label = 使用 3D 造形
settings-interface-behavior-skeleton_mesh-lines = 線形
settings-interface-behavior-skeleton_mesh-mesh = 3D 造形
settings-interface-behavior-controller_nav = 遊戲控制器操作
settings-interface-behavior-controller_nav-description = 使用遊戲控制器選擇項目操作，十字鍵或左搖桿移動游標，A 鍵選擇，B 鍵返回，只有在連接控制器時才會使用。按住 Ctrl 或是 Alt 加上鍵盤方向鍵會以相同方式移動游標。

## Serial settings
settings-serial = 裝置主控台

# This cares about multilines
settings-serial-description = 這裡用於顯示 USB 序列埠與 HID 裝置主控台的即時資訊，可能有助於瞭解韌體或硬體是否發生問題。
settings-serial-connection_lost = 裝置連線已中斷，正在重新連線…
settings-serial-busy = 該裝置目前被韌體更新占用，主控台將會在韌體更新完成後恢復連線
settings-serial-opening = 正在連線裝置…
settings-serial-open_failed = 無法開啟裝置主控台，請檢查沒有其他應用程式正在占用，並確認您持有存取該裝置的權限。
settings-serial-no_port = 未選擇裝置
settings-serial-reboot = 重新啟動
settings-serial-factory_reset = 恢復出廠設定

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>警告：</b>本選項會將該追蹤器恢復出廠設定，
    亦即其 Wi-Fi 與追蹤器校正的設定<b>將會全部刪除</b>。
settings-serial-factory_reset-warning-ok = 我已瞭解以上風險
settings-serial-factory_reset-warning-cancel = 取消
settings-serial-serial_select = 選擇裝置
settings-serial-get_wifi_scan = 取得 Wi-Fi 掃描
settings-serial-enter_pairing = 進入配對
settings-serial-exit_pairing = 離開配對
settings-serial-calibrate = 校正
settings-serial-six_side_calibrate = 六面校正
settings-serial-dfu = 進入 DFU 模式
settings-serial-meow = 喵～！
settings-serial-save_logs = 儲存到檔案
settings-serial-send_command = 傳送
settings-serial-send_command-placeholder = 輸入指令…
settings-serial-history = 歷史指令
settings-serial-disconnect = 中斷連線
settings-serial-connect = 連線
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF 接收器
settings-serial-kind-slimenrf_tracker = SlimeNRF 追蹤器
settings-serial-kind-native_nrf = 原生 nRF USB
settings-serial-kind-esp_bridge = ESP 序列埠橋接
settings-serial-kind-other = USB 序列埠
settings-serial-send_command-warning = <b>警告：</b>執行主控台指令可能會導致資料遺失或追蹤器變磚。
settings-serial-send_command-warning-ok = 我已瞭解以上風險
settings-serial-send_command-warning-cancel = 取消
settings-serial-search = 搜尋輸出
settings-serial-commands = 指令
settings-serial-module = 模組
settings-serial-module-all = 所有模組
settings-serial-keep_open = 背景保持連線
settings-serial-keep_open-tooltip = 切換頁面時保持裝置主控台開啟並持續記錄日誌。
settings-serial-port-offline_history = 離線 · { $count } 行
settings-serial-topbar-active = 主控台：{ $port }
settings-serial-topbar-reconnecting = 主控台：{ $port }（重新連線中…）
settings-serial-topbar-disconnect = 中斷裝置主控台連線
settings-serial-event-connected = 已連線至 { $port }（{ $baud } baud）
settings-serial-event-reconnected = 已重新連線至 { $port }（{ $baud } baud）
settings-serial-event-disconnected = 已中斷連線
settings-serial-event-connection_lost = 連線已中斷（{ $reason }），正在重新連線…
settings-serial-event-reconnect_failed = 無法重新連線至 { $port }：{ $reason }
settings-serial-event-open_failed = 無法開啟 { $port }：{ $reason }
settings-serial-event-scan_failed = 無法列舉主控台裝置：{ $reason }
settings-serial-event-paused_for_tool = 其他工具正在使用該裝置，已暫停
settings-serial-event-resumed_after_tool = 已恢復連線至 { $port }（{ $baud } baud）

## Logs settings
settings-logs = 日誌
settings-logs-description = 即時檢視日誌。當您尋求協助時，請匯出日誌並將 .zip 檔案附加到您的訊息中。
settings-logs-tab-live = 即時
settings-logs-tab-files = 檔案（{ $count }）
settings-logs-copy = 複製顯示的日誌
settings-logs-export_all = 匯出所有日誌 (.zip)
settings-logs-export-title = 匯出日誌
settings-logs-export-all = 所有日誌檔案 (.zip)
settings-logs-export-all-description = 包含所有日誌檔案，用於回報問題
settings-logs-export-source = 僅 { $source } 檔案 (.zip)
settings-logs-export-selected = 匯出選取的 { $count } 個檔案 (.zip)
settings-logs-sources = 來源
settings-logs-module = 模組
settings-logs-module-all = 所有模組
settings-logs-source-all = 全部
settings-logs-source-dangofbt_server = 伺服器
settings-logs-source-gui = 介面
settings-logs-source-openvr_driver = OpenVR 驅動程式
settings-logs-source-bindings_provider = SteamVR 快捷鍵
settings-logs-level = 等級
settings-logs-level-debug = 除錯
settings-logs-level-info = 資訊
settings-logs-level-warn = 警告
settings-logs-level-error = 錯誤
settings-logs-logger = 記錄器
settings-logs-logger-all = 全部
settings-logs-search = 搜尋訊息
settings-logs-filters = 篩選條件
settings-logs-details-show = 顯示詳細資料
settings-logs-details-hide = 隱藏詳細資料
settings-logs-new_lines = { $count } 筆新日誌
settings-logs-status-live = 即時
settings-logs-status-paused = 已暫停
settings-logs-status-file = 檔案
settings-logs-lines = 共 { $total } 行
settings-logs-lines-filtered = 顯示 { $shown } / { $total } 行
settings-logs-pause = 暫停
settings-logs-resume = 繼續
settings-logs-clear = 清除檢視
settings-logs-open_folder = 開啟日誌資料夾
settings-logs-back = 返回檔案列表
settings-logs-viewing = 正在檢視 { $name }
settings-logs-files-empty = 尚無日誌檔案。
settings-logs-files-current = 目前
settings-logs-files-part = 第 { $part } 部分
settings-logs-files-count = { $count } 個檔案
settings-logs-files-view = 檢視
settings-logs-files-save = 儲存
settings-logs-order-oldest_first = 時間正序
settings-logs-order-newest_first = 時間倒序
settings-logs-jump_latest = 跳至最新

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = 請在 VRChat 的動作選單中開啟「OSC > 已啟用」。即使由 SteamVR 負責追蹤，也能接收化身資訊。
settings-osc-vrchat-output_group = 輸出
settings-osc-vrchat-network_group = 網路
settings-osc-vrchat-enable = OSC 追蹤器
settings-osc-vrchat-enable-description = 透過 OSC 將追蹤器的位置與方向傳送至 VRChat，適用於 VRChat 一體機版。
settings-osc-vrchat-avatar = 接收化身資訊
settings-osc-vrchat-avatar-description = 頭戴裝置高度和雙腕間距來自追蹤資料，並非根據化身骨架計算。
settings-osc-vrchat-avatar-id = 化身 ID
settings-osc-vrchat-eye-height = 化身眼睛高度（縮放後）
settings-osc-vrchat-headset-height = 頭戴裝置高度（追蹤空間）
settings-osc-vrchat-wrist-distance = 雙腕間距
settings-osc-vrchat-wrist-hint = 請在 VRChat 的「追蹤與 IK」設定中允許透過 OSC 分享頭部和手腕的追蹤資料。
settings-osc-vrchat-waiting = 尚未收到
settings-driver-tracker-output = 將追蹤器資料傳送至 SteamVR
settings-driver-tracker-output-description = 關閉此選項後，仍會接收頭戴式裝置和控制器的輸入。
settings-routing-dual-title = 兩種追蹤器輸出方式
settings-routing-dual-auto = 自動路由會優先使用 SteamVR。在手動模式下，若透過兩個連線傳送同一身體部位的資料，VRChat 可能會顯示重複的追蹤器。
settings-routing-dual-overlap = 兩種輸出方式都設為傳送相同身體部位的資料。VRChat 可能會顯示兩組追蹤器。
settings-routing-only-driver = 僅使用 SteamVR
settings-routing-only-osc = 僅使用 OSC
settings-routing-keep-both = 保留兩種輸出方式
settings-osc-vrchat-network = 連接埠
settings-osc-vrchat-network-port_in =
    .label = 輸入埠
    .placeholder = 輸入埠（預設：9001）
settings-osc-vrchat-network-port_out =
    .label = 輸出埠
    .placeholder = 輸出埠（預設：9000）
settings-osc-vrchat-network-address = 網路位址
settings-osc-vrchat-network-address-description-v1 = 設定收發追蹤器資料的 IP 位址，使用 VRChat 不須更改。
settings-osc-vrchat-network-address-placeholder = VRChat IP 位址

## VRChat OSC status
settings-osc-vrchat-status-title = 狀態
settings-osc-vrchat-status-input = 輸入
settings-osc-vrchat-status-tracking = 旋轉
settings-osc-vrchat-status-output = 輸出
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = 尚未監聽
settings-osc-vrchat-status-input-listening = 在 { $port } 埠上監聽
settings-osc-vrchat-status-input-last-data = 最後從 VRChat 接收資料：{ $elapsed }。
settings-osc-vrchat-status-input-no-data = 尚未從 VRChat 接收資料。
settings-osc-vrchat-status-tracking-received = 最後接收姿勢：{ $elapsed }。
settings-osc-vrchat-status-tracking-disabled = VRChat 已連接，但沒有傳送頭部與手腕追蹤資料。請在 VRChat 設定中開啟 OSC 追蹤資料。
    <OscTrackingLink>開啟方法看這裡。</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = 正在等待 VRChat 連接。
settings-osc-vrchat-status-output-idle = 無目標
settings-osc-vrchat-status-output-waiting = 目標 { $address }:{ $port } ({ $source })
settings-osc-vrchat-status-output-sending = 正在傳送資料到 { $address }:{ $port } ({ $source })
settings-osc-vrchat-status-output-target = 目標 { $address }:{ $port } ({ $source })
settings-osc-vrchat-status-output-last-frame = 最後傳送幀資料：{ $elapsed }
settings-osc-vrchat-status-output-no-frame = 尚未傳送幀資料。
settings-osc-vrchat-status-source-manual = 手動
settings-osc-vrchat-status-source-auto = 自動偵測
settings-osc-vrchat-status-oscquery-disabled = OSCQuery 已關閉（手動網路模式）
settings-osc-vrchat-status-oscquery-advertising = 在 { $port } 埠廣播
settings-osc-vrchat-status-oscquery-searching = 尚未找到 VRChat 客戶端。
settings-osc-vrchat-status-oscquery-manual = 目前使用手動設定的網路參數。
settings-osc-vrchat-status-oscquery-discovered-title = 已發現的 VRChat 客戶端：
settings-osc-vrchat-status-oscquery-switch = 切換
settings-osc-vrchat-status-oscquery-active = 使用中
settings-osc-vrchat-status-network-mode = 網路模式
settings-osc-vrchat-status-network-mode-auto = 自動
settings-osc-vrchat-status-network-mode-manual = 手動
settings-osc-vrchat-status-network-mode-manual_only = 僅網路模式設定為手動時使用。
settings-osc-vrchat-status-network-mode-description = 自動模式會透過 OSCQuery 尋找 VRChat 客戶端，手動模式會使用已設定的位址與埠號。
settings-osc-vrchat-status-network-manual-description = 手動設定本地端的輸入埠號與 VRChat OSC 目標。
settings-osc-vrchat-status-badge-idle = 閒置
settings-osc-vrchat-status-badge-listening = 監聽中
settings-osc-vrchat-status-badge-ready = 就緒
settings-osc-vrchat-status-badge-found = 已找到
settings-osc-vrchat-status-badge-searching = 搜尋中
settings-osc-vrchat-status-badge-disabled = 停用
settings-osc-vrchat-status-badge-error = 錯誤
settings-osc-vrchat-status-badge-received = 已接收
settings-osc-vrchat-status-badge-not-sent = 未傳送
settings-osc-vrchat-status-badge-unknown = 不明

## VMC OSC settings
settings-osc-vmc = 虛擬動作捕捉 (VMC)
settings-osc-vmc-description = 透過 VMC（Virtual Motion Capture）協定將 { -app-name } 的骨骼資料傳送給其他應用程式，也可接收其他應用程式傳來的骨骼資料。
settings-mocap-position_group = 動捕定位
settings-mocap-bvh_group = BVH 錄製
settings-osc-vmc-output_group = VMC 即時傳輸
settings-osc-vmc-network_group = 網路
settings-osc-vmc-enable = 啟用 VMC
settings-osc-vmc-enable-description = 切換資料的傳送和接收。
settings-osc-vmc-network = 連接埠
settings-osc-vmc-network-description = 設定用於監聽和傳送 VMC 資料的連接埠。
settings-osc-vmc-network-port_in =
    .label = 輸入埠
    .placeholder = 輸入埠（預設：39540）
settings-osc-vmc-network-port_out =
    .label = 輸出埠
    .placeholder = 輸出埠（預設：39539）
settings-osc-vmc-network-address = 網路地址
settings-osc-vmc-network-address-description = 設定用來發送 VMC 資料的位址。
settings-osc-vmc-network-address-placeholder = IPv4 位址
settings-osc-vmc-avatar_group = 化身
settings-osc-vmc-vrm = VRM 模型
settings-osc-vmc-vrm-description = 載入 VRM 或 GLB 模型後，VMC 會使用該模型的骨骼比例。
settings-osc-vmc-vrm-untitled_model = 未命名模型
settings-osc-vmc-vrm-file_select = 拖曳檔案或 <u>瀏覽檔案</u> 以載入模型
settings-osc-vmc-anchor_hip = 臀部錨定
settings-osc-vmc-anchor_hip-description = 坐著直播時固定臀部位置。關閉後，臀部會隨身體移動。
settings-osc-vmc-mirror_tracking = 鏡像追蹤
settings-osc-vmc-mirror_tracking-description = 將追蹤的結果水平鏡像。
settings-osc-vmc-status-input = 輸入
settings-osc-vmc-status-output = 輸出
settings-osc-vmc-status-vrm = VRM 模型
settings-osc-vmc-status-input-idle = 未監聽
settings-osc-vmc-status-input-listening = 在 { $port } 埠監聽中
settings-osc-vmc-status-input-last-data = 最後接收資料：{ $elapsed }。
settings-osc-vmc-status-input-no-data = 尚未收到資料。
settings-osc-vmc-status-output-idle = 無目標
settings-osc-vmc-status-output-waiting = 目標 { $address }:{ $port }，未傳送幀資料
settings-osc-vmc-status-output-sending = 正在傳送資料到 { $address }:{ $port }
settings-osc-vmc-status-output-target = 目標 { $address }:{ $port }
settings-osc-vmc-status-output-last-frame = 最後傳送幀資料：{ $elapsed }。
settings-osc-vmc-status-output-no-frame = 尚未傳送幀資料。
settings-osc-vmc-status-vrm-none = 沒有載入模型，使用推測的骨骼位移。
settings-osc-vmc-status-vrm-loaded = 已載入模型，使用模型的骨骼位移。
settings-osc-vmc-status-title = 狀態
settings-osc-vmc-status-badge-idle = 閒置
settings-osc-vmc-status-badge-listening = 監聽中
settings-osc-vmc-status-badge-ready = 就緒
settings-osc-vmc-status-badge-disabled = 停用
settings-osc-vmc-status-badge-error = 錯誤

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = 輸入埠與輸出埠不能相同！
settings-osc-common-network-port_banned_error = 無法使用 { $port } 連接埠！

## Advanced settings
settings-utils-advanced = 進階
settings-utils-advanced-danger_zone = 危險領域
settings-utils-advanced-danger_zone-description = 這些行為將會刪除設定，且無法復原。
settings-utils-advanced-reset-gui = 重置 UI 設定
settings-utils-advanced-reset-gui-description = 將 UI 設定恢復成預設值。
settings-utils-advanced-reset-gui-label = 重置 UI 設定
settings-utils-advanced-reset-server = 重置追蹤設定
settings-utils-advanced-reset-server-description = 切換回預設設定檔並還原其預設追蹤設定。
settings-utils-advanced-reset-server-label = 重置追蹤設定
settings-utils-advanced-reset-all = 重置全部設定
settings-utils-advanced-reset-all-description = 還原介面的預設設定，並切換回預設設定檔及其預設追蹤設定。
settings-utils-advanced-reset-all-label = 重置全部設定
settings-utils-advanced-reset_warning = <b>警告：</b>這會將您的{ $type ->
    [gui] 介面
    [server] 追蹤
    *[all] 所有
    }設定重設為預設值。{ $type ->
    [gui] {""}
    *[other] 您將會被切換回預設設定與使用者設定檔。
    }
    確定要執行此操作嗎？
settings-utils-advanced-reset_warning-reset = 重置設定
settings-utils-advanced-reset_warning-cancel = 取消
settings-utils-advanced-folders_group = 資料夾
settings-utils-advanced-open_data-v1 = 設定資料夾
settings-utils-advanced-open_data-description-v1 = 在檔案管理器中開啟 { -app-name } 的設定資料夾，該資料夾包含程式的設定。
settings-utils-advanced-open_data-label = 打開資料夾
settings-utils-advanced-open_logs = 紀錄檔資料夾
settings-utils-advanced-open_logs-description = 在檔案管理器中開啟 { -app-name } 的紀錄檔資料夾，該資料夾包含程式的紀錄檔。
settings-utils-advanced-open_logs-label = 打開資料夾

## Home Screen
settings-home-list-layout = 追蹤器清單檢視方式
settings-home-list-layout-desc = 請從以下選項選擇一個主畫面的檢視方式
settings-home-list-layout-grid = 格狀
settings-home-list-layout-table = 表格
settings-home-table_columns = 表格欄位
settings-home-table_columns-desc = 選擇哪些欄位要顯示在追蹤器表格上
settings-home-table_columns-move_up = 將「{ $column }」左移
settings-home-table_columns-move_down = 將「{ $column }」右移
settings-home-display_group = 顯示
settings-home-tracker_display = 追蹤器資訊
settings-home-tracker_display-desc = 選擇哪些額外資訊要顯示在追蹤器上
settings-home-tracker_display-battery_runtime_estimate = 預估電池續航時間
settings-home-tracker_display-battery_voltage = 電池電壓
settings-home-tracker_display-numeric_signal = 訊號強度數值
settings-home-tracker_display-status_details = 追蹤器狀態詳情
settings-home-sidebar = 顯示右側欄
settings-home-sidebar-desc = 在桌面端主介面右側顯示追蹤檢查清單與 3D 骨架預覽區域。

## Tracking Checklist
settings-tracking_checklist-active_steps = 啟用的檢查項目
settings-tracking_checklist-active_steps-desc = 選擇要在追蹤檢查清單中顯示的項目。關閉某個項目後會持續隱藏直到您重新開啟，不同於僅在本次工作階段有效的「略過」。

## Setup/onboarding menu
onboarding-skip = 跳過設定
onboarding-continue = 繼續
onboarding-previous_step = 上一步
onboarding-setup_warning = <b>警告：</b>若要有良好的追蹤效果，必須進行初始設定，
    若是第一次使用 { -app-name }，請繼續進行設定。
onboarding-setup_warning-skip = 跳過設定
onboarding-setup_warning-cancel = 繼續設定

## Quiz
onboarding-quiz_continue = 繼續
onboarding-quiz_back = 向後彎折
onboarding-quiz-slimeset-title = 你要連接的追蹤器為哪種形式？
onboarding-quiz-slimeset-official-sets = SlimeVR 追蹤器
onboarding-quiz-slimeset-thirdparty-sets = 第三方或是 DIY 追蹤器
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 與 V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi 追蹤器
onboarding-quiz-slimeset-answer-dongle = 使用接收器的追蹤器
onboarding-quiz-usage-title = 你使用追蹤器的用途為何？
onboarding-quiz-usage-description = 如果你計畫將 { -app-name } 用於多個用途，稍後可以在相關設定中調整。
onboarding-quiz-usage-answer-VRC = VR 遊戲（如 VRChat）
onboarding-quiz-usage-answer-mocap_vtubing = 動作捕捉與虛擬直播
onboarding-quiz-runtime-title = 遊玩遊戲時會透過 SteamVR 或是在頭戴顯示器執行（單機）？
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = 單機
onboarding-quiz-mocap_preferences-title = 動作捕捉偏好
onboarding-quiz-mocap_preferences-desc = 你將會怎麼使用 { -app-name } 於動作捕捉或虛擬直播上
onboarding-quiz-mocap_preferences-playspace-title = 你的活動空間為何？
onboarding-quiz-mocap_preferences-playspace-desc = 若為站姿，{ -app-name } 會嘗試追蹤行走姿勢，不會將你維持在同一個位置。
onboarding-quiz-mocap_preferences-playspace-sitting = 坐姿
onboarding-quiz-mocap_preferences-playspace-standing = 站姿
onboarding-quiz-mocap_preferences-vrm_model-title = 你有 VRM 模型嗎？（可選用）
onboarding-quiz-mocap_preferences-vrm_model-desc = 載入 VRM 模型可以提昇追蹤品質，以及使用 VMC 協定的應用程式的相容性。
onboarding-quiz-mocap_preferences-head_tracker-title = 你的頭上有配戴追蹤器或是 VR 頭戴顯示器嗎？
onboarding-quiz-mocap_preferences-head_tracker-yes = 確定
onboarding-quiz-mocap_preferences-head_tracker-no = 沒有
onboarding-quiz-mocap_preferences-head_tracker_location-title = 頭部的追蹤器配戴在哪裡？
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = 前額
onboarding-quiz-mocap_preferences-head_tracker_location-face = 臉上

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = 返回
onboarding-wifi_creds-v2 = 透過 Wi-Fi 連接

# This cares about multilines
onboarding-wifi_creds-description-v2 = 大多數追蹤器（例如 SlimeVR 1.0、1.1 與 1.2 追蹤器）都使用 Wi-Fi 連線至伺服器。
    請輸入您裝置目前連線的 Wi-Fi 網路憑證。
onboarding-wifi_creds-continue = 以 Wi-Fi 繼續
onboarding-wifi_creds-submit = 送出！
onboarding-wifi_creds-retry = 重試
onboarding-wifi_creds-ssid-label = Wi-Fi 名稱
onboarding-wifi_creds-ssid =
    .placeholder = 請輸入 Wi-Fi 名稱
onboarding-wifi_creds-ssid-required = 必須填寫 Wi-Fi 名稱
onboarding-wifi_creds-ssid-scan =
    .placeholder = 選擇 Wi-Fi 網路
onboarding-wifi_creds-network_band_tip = 追蹤器只能使用 2.4GHz 的 Wi-Fi 網路。如果你的網路不在列表當中，請確保你的 Wi-Fi AP 有開啟 2.4GHz 頻段。
onboarding-wifi_creds-scan_idle = 為了掃描附近的 Wi-Fi 網路，請使用 USB 連接一個追蹤器。
onboarding-wifi_creds-scanning = 正在掃描 Wi-Fi 網路……
onboarding-wifi_creds-scan_unsupported = 此追蹤器的韌體尚未支援掃描 Wi-Fi 網路，請手動輸入網路名稱。
onboarding-wifi_creds-scan_failed = 追蹤器上進行 Wi-Fi 掃描失敗。
onboarding-wifi_creds-scan_error_no_device = USB 上找不到追蹤器以進行 Wi-Fi 網路掃描。
onboarding-wifi_creds-scan_error_no_logs = 無法在進行 Wi-Fi 掃描時，從追蹤器讀取序列埠輸出。
onboarding-wifi_creds-rescan = 重新掃描
onboarding-wifi_creds-enter_manually = 看不到你的網路嗎？進行手動輸入
onboarding-wifi_creds-use_scanned = 從已掃描的網路中選擇
onboarding-wifi_creds-password =
    .label = 密碼
    .placeholder = 輸入您的 Wi-Fi 密碼
onboarding-wifi_creds-dongle-title = 透過接收器連接
onboarding-wifi_creds-dongle-description = 如果你的追蹤器有接收器，將其插入你的裝置即可開始使用。
onboarding-wifi_creds-dongle-wip = 本部分目前仍在開發階段，將來會推出管理接收器連接追蹤器的專屬頁面。
onboarding-wifi_creds-dongle-continue = 使用接收器繼續
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = 找不到硬體的 udev 存取規則
install-info_udev-rules_warning = 需要加入 udev 的存取規則才能存取追蹤器的序列埠以及連接接收器。請將以下指令複製貼上進終端機以新增 udev 存取規則。
install-info_udev-rules_modal_button = 關閉
install-info_udev-rules_modal-dont-show-again_checkbox = 不要再顯示

## Setup start
onboarding-home = 歡迎來到 { -app-name }
onboarding-stage-connect = Connect trackers
onboarding-stage-assign = Assign body parts
onboarding-stage-mounting = Calibrate mounting
onboarding-stage-usage = Usage
onboarding-stage-proportions = Body proportions
onboarding-wizard-position = Stage { $current }/{ $total } · { $stage }
onboarding-wizard-ready = { $stage }, complete
onboarding-wizard-locked = Complete the earlier stages first, or choose Skip setup.
onboarding-wizard-skipped = Skipped completed stages: { $count }. Review { $stage }
onboarding-wizard-summary = { $ready }/{ $total } stages complete · Trackers online: { $online }, assigned: { $assigned }
onboarding-wizard-resume = Continue: { $stage }
onboarding-wizard-review = Review body proportions
onboarding-wizard-add = Add trackers or a receiver
onboarding-wizard-add-type = Add another tracker type
onboarding-wizard-usb = Receiver detected
onboarding-wizard-wifi = Wi-Fi tracker detected
onboarding-wizard-detected = Trackers online: { $count } · { $stage }
onboarding-wizard-fit-title = Adjust your avatar too?
onboarding-wizard-fit = Keep these measurements when you change avatars. If the white trackers in VRChat miss your avatar’s joints, use Game offsets to line them up.
onboarding-wizard-adjust = Adjust game offsets now
onboarding-wizard-finish = Finish setup
onboarding-home-start = 來開始設定吧！

## Tracker connection setup
onboarding-connect_tracker-title = 連接追蹤器
onboarding-connect_tracker-description = 在下方輸入您的 Wi-Fi 網路資訊並送出一次。之後您透過 USB 連接的每個追蹤器都會自動套用此憑證。
onboarding-connect_tracker-learn_more = 了解更多資訊
onboarding-connect_tracker-issue-serial = 我在連接時碰到問題了！
onboarding-connect_tracker-usb = USB 追蹤器
onboarding-connect_tracker-tracker_mac_name = Wi-Fi 追蹤器 ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB 追蹤器 ({ $port })
onboarding-connect_tracker-network_profile-ignore = 我已知曉，而且防火牆已配置好了
onboarding-connect_tracker-waiting_first_title = 正在等待第一個追蹤器
onboarding-connect_tracker-waiting_first_desc = 使用 USB 插入一個追蹤器以開始。
onboarding-connect_tracker-scan_results_title = 選擇網路並輸入密碼
onboarding-connect_tracker-scan_results_desc = 在左側輸入 Wi-Fi 憑證資訊以連接追蹤器。
onboarding-connect_tracker-all_caught_up = 設定完成，你可隨時連接更多追蹤器
onboarding-connect_tracker-shake_tip = 不知道手上的追蹤器是哪一個嗎？搖一搖它就會在清單中顯示出來。
onboarding-connect_tracker-close = 關閉
onboarding-connect_tracker-connection_status-serial_init = 正在連線到序列埠裝置
onboarding-connect_tracker-connection_status-obtaining_mac_address = 正在取得追蹤器的 MAC 位址
onboarding-connect_tracker-connection_status-provisioning = 正在傳送 Wi-Fi 認證資訊
onboarding-connect_tracker-connection_status-connecting = 正在傳送 Wi-Fi 資訊
onboarding-connect_tracker-connection_status-looking_for_server = 正在尋找伺服器
onboarding-connect_tracker-connection_status-connection_error = 無法連線到 Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = 未尋找到可用的伺服器
onboarding-connect_tracker-connection_status-done = 已連線到伺服器
onboarding-connect_tracker-connection_status-no_serial_log = 無法從追蹤器取得紀錄訊息
onboarding-connect_tracker-connection_status-no_serial_device_found = 無法透過 USB 找到追蹤器
onboarding-connect_tracker-connection_error-desc = 請確保 Wi-Fi 的 SSID 與密碼輸入正確，且 2.4GHz 網路已啟用。
onboarding-connect_tracker-could_not_find_server-desc = 追蹤器已連接到 Wi-Fi，但找不到本地網路的 { -app-name } 伺服器，請檢查防火牆設定。
onboarding-connect_serial-error-modal-no_serial_log = 追蹤器電源開了嗎？
onboarding-connect_serial-error-modal-no_serial_log-desc = 請確認追蹤器電源已開啟，並連接到這台電腦上

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] 沒有已連線的追蹤器
    *[other] { $amount } 個追蹤器已連線
    }
onboarding-connect_tracker-setting_up = 設定 ({ $amount })
onboarding-connect_tracker-next = 所有的追蹤器都連接好了

## Tracker assignment setup
onboarding-assign_trackers-title = 分配追蹤器
onboarding-assign_trackers-description = 讓我們選擇每個追蹤器的配戴位置。請點擊您想放置追蹤器的部位。
onboarding-assign_trackers-drag_description = 點選部位以指派追蹤器。拖曳到空位可移動，拖曳到另一台追蹤器上可互換位置。
onboarding-assign_trackers-reset_assignments = 重置所有分配

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned = { $assigned }/{ $trackers } 個追蹤器已分配
onboarding-assign_trackers-all_assigned-title = 全部的追蹤器已經分配！
onboarding-assign_trackers-all_assigned-description = 你已經準備好進行下一個步驟了
onboarding-assign_trackers-no_trackers-title = 沒有連接的追蹤器
onboarding-assign_trackers-no_trackers-description = 連接追蹤器以分配到身體部位
onboarding-assign_trackers-no_trackers-connect = 連接追蹤器
onboarding-assign_trackers-show_all = 顯示所有身體部位
onboarding-assign_trackers-show_all-short = 顯示所有部位
onboarding-assign_trackers-tap_modal-title = 點選以分配
onboarding-assign_trackers-tap_modal-description = 敲擊要分配的追蹤器兩下，或是點選對應的按鈕，此外也可以從清單拖曳追蹤器到身體部位上。
onboarding-assign_trackers-tap_modal-cancel = 取消
onboarding-assign_trackers-mobile-idle_title = 剩下 { $remaining } 個追蹤器
onboarding-assign_trackers-mobile-idle_hint = 選擇身體上的位置，或是開啟以下清單
onboarding-assign_trackers-mobile-idle_hint-open = 選擇一個追蹤器，然後選擇要指定身體位置
onboarding-assign_trackers-mobile-choose_tracker = 選擇 { $part } 的追蹤器
onboarding-assign_trackers-mobile-choose_tracker-hint = 或是在追蹤器上敲兩下
onboarding-assign_trackers-mobile-choose_tracker-current = 目前為 { $tracker }
onboarding-assign_trackers-mobile-choose_spot = 選擇 { $tracker } 的配戴位置
onboarding-assign_trackers-mobile-choose_spot-hint = 請在上方的身體選擇一個位置
onboarding-assign_trackers-mobile-unassign = 取消分配 { $part }
onboarding-assign_trackers-role-controller = 控制器
onboarding-assign_trackers-role-fallback = 回退
onboarding-assign_trackers-tab-body = 身體
onboarding-assign_trackers-tab-fingers = 手指
onboarding-assign_trackers-tab-toes = 腳趾
onboarding-assign_trackers-side-right = 右
onboarding-assign_trackers-side-left = 左

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = 身體側邊

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = 鏡像顯示
onboarding-assign_trackers-finger-thumb = 大拇指
onboarding-assign_trackers-finger-index = 食指
onboarding-assign_trackers-finger-middle = 中指
onboarding-assign_trackers-finger-ring = 無名指
onboarding-assign_trackers-finger-little = 小指
onboarding-assign_trackers-toes-middle = 中間腳趾
onboarding-assign_trackers-toe-big = 大腳趾
onboarding-assign_trackers-toe-index = 第二腳趾
onboarding-assign_trackers-toe-middle = 第三腳趾
onboarding-assign_trackers-toe-ring = 第四腳趾
onboarding-assign_trackers-toe-little = 小腳趾
onboarding-assign_trackers-joint-distal = 遠端指骨
onboarding-assign_trackers-joint-intermediate = 中端指骨
onboarding-assign_trackers-joint-proximal = 近端指骨
onboarding-assign_trackers-joint-metacarpal = 掌骨

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part }已經分配，但仍需要分配{ $missing }！

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    *[other] { $parts }仍需要追蹤器
    }

## Tracker mounting method choose
onboarding-choose_mounting = 要使用哪一種配戴校正方式？

# Multiline text
onboarding-choose_mounting-description = 配戴校正可以校正追蹤器放在身上的位置。

## Mounting method
mounting_method_modal-title = 你要如何進行追蹤器的校正？
mounting_method_modal-description = 配戴校正會校正追蹤器配戴在身上時的位置，這個設定之後可以在設定頁面中修改。

# Italicized text
mounting_method-preparation = 跨步和姿勢校準前，請先站直並執行完整重設。
mounting_method-recommended = 推薦使用
mounting_method-select = 選擇
mounting_method-step = 踏步配戴校正
mounting_method-step-description = 先往前踏一步。引導式校正可能會提示你做其他動作。
mounting_method-step-needs_positional_head = 需要頭戴顯示器，或是能進行空間定位的追蹤器。
mounting_method-pose = 姿勢型配戴校正
mounting_method-pose-description = 保持滑雪姿勢來進行校正。
mounting_method-manual = 進行手動設定
mounting_method-manual-description = 手動為每個追蹤器選擇配戴方位。

## Tracker step mounting setup
onboarding-step_mounting-title = 踏步配戴校正
onboarding-step_mounting-description = 為了讓您的追蹤器正常運作，我們需要為追蹤器指定穿戴方向，使其與您實際配戴追蹤器的方式對齊。
onboarding-step_mounting-step-title = 踏步配戴校正
onboarding-step_mounting-step-0 = 1. 點選「配戴校正」按鈕。
onboarding-step_mounting-step-1 = 2. 先用左腳向正前方踏出一步，右腳跟上，與左腳並排。雙腳與髖同寬，雙臂自然下垂，站直不動。

## Step mounting calibration
step_mounting-title = 踏步配戴校正

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = 先用左腳向正前方踏出一步，右腳跟上，與左腳並排。雙腳與髖同寬，雙臂自然下垂，站直不動。
step_mounting-instructions-RECORDING = 停止後請保持姿勢，測量尚在進行中。
step_mounting-instructions-NEED_MORE_MOVEMENT = 依提示完成下一個動作，恢復直立、雙臂自然下垂，然後保持靜止。
step_mounting-instructions-PROCESSING = 請稍後，正在計算配戴偏移……
step_mounting-status-WAITING_FOR_MOVEMENT = 等待動作中……
step_mounting-status-RECORDING = 測量踏步動作中……
step_mounting-status-NEED_MORE_MOVEMENT = 請再踏一步或退回原位……
step_mounting-status-PROCESSING = 處理中……
step_mounting-status-DONE = 完成！
step_mounting-status-ERROR_NO_DATA = 偵測不到任何動作，請再試一次。
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = 動作測得的方向不一致。請依示範完成動作，保持朝向不變，恢復直立後重試。
step_mounting-status-ERROR_TIMEOUT = 等待動作逾時，請再試一次。
step_mounting-cancel = 取消
step_mounting-close = 關閉
step_mounting-recording = 最近 8 次校正的感測器資料僅儲存在本機。請在記錄資料夾中尋找 step-*.tsv。
step_mounting-open-error = 無法開啟記錄資料夾。
step_mounting-next = 下一步
step_mounting-retry = 再試一次
step_mounting-intro = 向前踏一步，校正追蹤器的配戴方向。若資訊不足，系統會逐一提示需要補充的動作。
step_mounting-quick-intro = 面向正前方，站穩後等待開始提示。開啟音效時，你會聽到提示音。左腳先向前踏出一步，右腳跟上，與左腳並排。雙腳與髖同寬，雙臂自然下垂，站直不動。無須再做其他動作。
step_mounting-quick-partial = 只有缺少可用資料的追蹤器保留了原本的配戴方向。請選擇「引導式」重試。
step_mounting-space = 留出舒適踏步及抬臂的空間，並始終位於頭戴裝置可追蹤的區域內。
step_mounting-stance = 雙腳平行、與髖同寬，身體直立，雙臂自然下垂，目視前方。保持靜止，等到提示後再動。
step_mounting-ready = 可以開始。按下開始時請保持直立站姿。
step_mounting-checking = 正在檢查追蹤器及頭戴裝置是否就緒…
step_mounting-keep-facing = 始終面向同一方向，動作中不要轉頭查看畫面。
step_mounting-prepare-next = 下一個動作
step_mounting-prepare-repeat = 剛才的動作沒辨識清楚，請準備再做一次
step_mounting-countdown = 保持靜止，{ $seconds } 秒後開始
step_mounting-start-now = 現在開始
step_mounting-repeat-now = 現在請再做一次
step_mounting-motion-Stand-title = 直立站穩，保持靜止
step_mounting-motion-Stand-description = 雙腳平行、與髖同寬，腳掌平放，雙臂自然下垂，目視前方。等到下一個提示後再動。
step_mounting-motion-Step-title = 舒適地踏出一步
step_mounting-motion-Step-description = 先用左腳向正前方踏出一步，右腳跟上，與左腳並排。雙腳與髖同寬，雙臂自然下垂，站直不動。
step_mounting-side-warning = 偵測到右側先動。如果你先踏出的是左腳，請檢查這些追蹤器的指派。
step_mounting-side-arm = 下次踏步仍是右側先動時自動對調
step_mounting-side-disarm = 取消自動對調
step_mounting-side-swapped = 已對調左右兩側。請先完整重設，再重新校正。
step_mounting-side-undo = 復原對調
step_mounting-motion-Step-again = 剛才的位移不足以測量。保持朝向不變，在安全的前提下再舒適地向前或向後踏一步，雙腳並排站好，然後保持靜止。
step_mounting-motion-Bend-title = 淺屈膝一次
step_mounting-motion-Bend-description = 雙腳平行、雙臂下垂，直立站穩片刻。輕輕屈膝，讓膝蓋朝腳尖正前方前移（避免外八），腳跟貼地。站直後再停穩片刻。
step_mounting-shin-weak = 小腿方向尚不明確
step_mounting-shin-next-run = 下次校正時，始終面向前方。屈膝時讓小腿隨膝蓋朝腳尖方向前傾，腳跟貼地，動作前後都要直立站穩片刻。
step_mounting-motion-Heels-title = 抬起並放下腳跟
step_mounting-motion-Heels-description = 腳趾貼地，雙腳慢慢踮起一次，稍停後一起放下。站穩一秒，等下一則提示。
step_mounting-motion-Arms-title = 雙臂伸直向前抬起
step_mounting-arm-stance = 完整重設和踏步時，雙臂垂在身體兩側，手腕伸直，盡量不要擺臂。
step_mounting-motion-Arms-description = 保持手腕伸直，雙臂向正前方平舉至肩高，不要向兩側展開。再將雙臂放回身體兩側，站穩不動。
step_mounting-motion-Lean-title = 軀幹向前傾
step_mounting-motion-Lean-description = 雙腳平放，從髖部向前傾斜軀幹，不要轉身。隨後完全恢復直立，雙臂下垂並保持靜止。
step_mounting-replay = 重播動作
step_mounting-body-progress = 已測好的部位：{ $ready } / { $total }
step_mounting-body-results = 各部位結果
step_mounting-issue-Pending = 等待目前動作
step_mounting-issue-Missing = 暫無新資料，請重新連接此追蹤器
step_mounting-issue-Gap = 連續取樣不足
step_mounting-issue-Moving = 恢復直立並保持靜止
step_mounting-issue-Weak = 方向尚不明確
step_mounting-issue-Inconsistent = 動作方向不一致
step_mounting-issue-Ready = 已測好，本輪保留
step_mounting-issue-Applied = 已套用
step_mounting-issue-AppliedEstimate = 已套用（估算）
step_mounting-issue-Unavailable = 未套用，追蹤器或部位指派已變更
step_mounting-unapplied-Pending = 未變更，動作尚未完成
step_mounting-unapplied-Missing = 未變更，缺少追蹤器新資料
step_mounting-unapplied-Gap = 未變更，連續取樣不足
step_mounting-unapplied-Moving = 未變更，結束時未直立站穩
step_mounting-unapplied-Weak = 未變更，方向尚不明確
step_mounting-unapplied-Inconsistent = 未變更，測得的方向不一致
step_mounting-unapplied-Ready = 已測好，但未套用
step_mounting-unapplied-Unavailable = 未變更，追蹤器或部位指派已變更
step_mounting-result-applied = 已為 { $total } 個部位中的 { $applied } 個套用配戴校正。
step_mounting-result-partial = 已為 { $total } 個部位中的 { $applied } 個套用配戴校正，其餘保持原樣。
step_mounting-result-none = 未套用任何配戴校正。請檢查有問題的部位後重新開始。
step_mounting-verify-title = 檢查校正結果
step_mounting-verify-description = 先抬左膝，再抬右膝，然後分別翹起左右腳尖。檢查模型上的膝蓋是否朝前。若動的是另一側，請核對左右部位指派後再校正。
step_mounting-verify-arms = 先抬左臂，再抬右臂。檢查模型上同側的手臂和手是否跟著抬起。如果動的是另一側，請核對手臂和手的部位指派。
step_mounting-start-new = 重新開始校正
step_mounting-error-start = 無法開始配戴校正。
step_mounting-error-cancel = 無法取消配戴校正。
step_mounting-error-reset = 無法執行完整重設。
step_mounting-error-directions = 動作測得的方向不一致。請依示範完成動作，保持朝向不變，恢復直立後重試。
step_mounting-status-ERROR_HEAD_TRACKING = 頭戴裝置追蹤已變更或中斷。請留在可追蹤區域內，等待追蹤穩定後重新開始。本輪未套用配戴校正。
overlay-repeat-motion = 重做目前的動作
overlay-retry-unapplied = 重測遺漏部位
overlay-details = 詳細資訊
overlay-next = 下一項
overlay-previous = 上一項
overlay-saving = 正在儲存校正結果…
overlay-save-failed = 無法儲存校正結果。
overlay-input-unavailable = 控制器無法使用。請在電腦上操作。
overlay-display = 顯示設定
overlay-low-battery = 電量不足
overlay-pin = 固定在空間中
overlay-unpin = 跟隨頭部
overlay-drag = 瞄準浮動面板的標題，按住扳機拖曳。
overlay-distance = 距離
overlay-height = 高度
overlay-size = 大小
overlay-opacity = 不透明度
overlay-defaults = 還原預設值
overlay-display-error = 無法儲存顯示設定。
overlay-action-error = 無法執行此操作。請檢查裝置。
overlay-swap-armed = 再做一次這個步驟，確認互換。
overlay-back = 返回
overlay-paused = 測量已暫停
overlay-pause = 暫停測量
overlay-resume = 繼續測量
overlay-retry-save = 重新儲存
overlay-height-calibration = 測量身高
settings-general-step_mounting_algorithm = 踏步校正演算法
settings-general-step_mounting_algorithm-description = 選擇如何根據動作判斷追蹤器的配戴方向。
settings-general-step_mounting_algorithm-enhanced = 引導式
settings-general-step_mounting_algorithm-enhanced-description = 結合踏步位移與追蹤器旋轉，僅為尚未測好的部位提示補充動作。
settings-general-step_mounting_algorithm-quick = 快速跨步
settings-general-step_mounting_algorithm-quick-description = 只需踏出一步，即可估算各追蹤器的配戴方向。即使可信度較低，也會套用估算結果。
settings-general-step_mounting_algorithm-quick-warning = 快速跨步的結果可能不夠準確。
settings-general-step_mounting_algorithm-classic = 經典
settings-general-step_mounting_algorithm-classic-description = 與上游 SlimeVR 一致：在至少 3 秒視窗內二次積分加速度並比對起止位移向量。
settings-general-fk_settings-constraint_mode = 關節約束方案
settings-general-fk_settings-constraint_mode-description = 選擇解剖學分軸約束或 SlimeVR 經典約束，方便在盤腿坐等姿勢下對比測試。
settings-general-fk_settings-constraint_mode-anatomical = 改進版（解剖學分軸）
settings-general-fk_settings-constraint_mode-anatomical-description = 解耦腳踝左右扭轉與內外翻、膝蓋扭轉隨屈膝角聯動、分離手肘側折與前臂旋轉，並在貼地與 IK 後重新約束腳踝。
settings-general-fk_settings-constraint_mode-classic = 經典
settings-general-fk_settings-constraint_mode-classic-description = 與上游 SlimeVR 約束錐角一致（腳踝 55°、膝蓋 65°、IK 後不再重約束腳踝）。

## Tracker manual mounting setup
onboarding-manual_mounting = 手動配戴
onboarding-manual_mounting-description = 點選每個追蹤器並選擇它們的配戴方式
onboarding-manual_mounting-next = 下一步
onboarding-manual_mounting-automatic-title = 已使用自動配戴設定
onboarding-manual_mounting-automatic-description = 本追蹤器已套用自動配戴校正，選擇以變更為手動設定。
onboarding-manual_mounting-assign_link-title = 看不到追蹤器嗎？
onboarding-manual_mounting-assign_link-description = 只有分配到身體部位的追蹤器才會在此處顯示

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = 配戴校正
onboarding-automatic_mounting-description = 為了讓您的追蹤器正常運作，我們需要為追蹤器指定穿戴方向，使其與您實際配戴追蹤器的方式對齊。
onboarding-automatic_mounting-manual_mounting = 進行手動設定
onboarding-automatic_mounting-next = 下一步
onboarding-automatic_mounting-prev_step = 上一步
onboarding-automatic_mounting-done-title = 配戴方向已校正。
onboarding-automatic_mounting-done-description = 你的配戴方向校準完成！
onboarding-automatic_mounting-done-restart = 再試一次
onboarding-automatic_mounting-mounting_reset-title = 配戴重置
onboarding-automatic_mounting-mounting_reset-step-0 = 像滑雪一樣屈膝半蹲，上身微微前傾。{ $feet ->
    [tiptoe] 前腳掌貼地，抬起腳跟。
    *[flat] 雙腳跟貼地。
    }{ $arms ->
    [forward] 雙臂向前平舉，與肩同高。
    [tpose_up] 雙臂向兩側平舉，與肩同高。
    [tpose_down] 雙臂自然垂在身體兩側。
    *[back] 雙肘後收，前臂朝前。
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. 按下「配戴重置」按鈕並等待 3 秒鐘，追蹤器的配戴方向將被重置。
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 平視前方，雙腳與髖同寬，腳尖朝前。前腳掌貼地，抬起腳跟。也可以坐在椅子上做。
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. 按下「腳部校正」按鈕並等待 3 秒鐘，追蹤器的配戴方向將被重置。
onboarding-automatic_mounting-preparation-title = 準備
onboarding-automatic_mounting-preparation-v2-step-0 = 1. 請按下「完整重置」按鈕。
onboarding-automatic_mounting-preparation-v2-step-1 = 2. 站直，雙臂放在身體兩側，確保向前直視。
onboarding-automatic_mounting-preparation-v2-step-2 = 3. 保持姿勢直到 3 秒倒數結束。
onboarding-automatic_mounting-preparation-v2-done = 看來您最近已經執行過一次完整重置了！
onboarding-automatic_mounting-preparation-example-front = 身體打直，保持兩腿平行，雙臂向兩側伸展，並向前看。
onboarding-automatic_mounting-preparation-example-side = 側面姿勢，保持直立不要頃斜。
onboarding-automatic_mounting-preparation-example-wrong = 雙腿或雙臂請勿打開。
onboarding-automatic_mounting-return-home = 完成

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = 返回使用縮放比例
onboarding-manual_proportions-fine_tuning_button = 自動微調軀幹比例
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = 請連接 VR 頭戴顯示器以使用此功能
onboarding-manual_proportions-arms_from_controllers = 依控制器位置設定臂長
onboarding-manual_proportions-arms_from_controllers-tip = 點擊後在倒數結束前握持控制器水平伸直雙臂，自動測量並設定上臂與前臂長度。
onboarding-manual_proportions-arms_from_controllers-disabled_tip = 請連接 VR 頭戴顯示器與至少一個定位控制器以測量手臂長度。
onboarding-manual_proportions-export = 匯出軀幹比例
onboarding-manual_proportions-import = 匯入軀幹比例
onboarding-manual_proportions-normal_increment = 正常調整
onboarding-manual_proportions-precise_increment = 精確調整
onboarding-manual_proportions-grouped_proportions = 分組調整軀幹比例
onboarding-manual_proportions-all_proportions = 全部軀幹比例
onboarding-manual_proportions-estimated_height = 預估的使用者身高

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = 返回重置教學
onboarding-automatic_proportions-title = 測量你的身體比例
onboarding-automatic_proportions-description = 為了讓您的追蹤器正常運作，我們需要知道您的骨骼長度。這個簡短的校準流程將會為您測量。
onboarding-automatic_proportions-prev_step = 上一步
onboarding-automatic_proportions-put_trackers_on-title = 請戴好追蹤器
onboarding-automatic_proportions-put_trackers_on-description = 為了校準你的軀幹比例，我們將使用你剛才分配的追蹤器。戴上你所有的追蹤器，你可以在右邊的圖中看到追蹤器的對應部位。
onboarding-automatic_proportions-put_trackers_on-next = 我所有的追蹤器都戴好了！
onboarding-automatic_proportions-requirements-title = 使用需求

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = 您至少有足夠的追蹤器來追蹤雙腳（通常需要 5 個追蹤器）。
    您已開啟並穿戴好追蹤器與頭戴式裝置。
    您的追蹤器與頭戴式裝置皆已連線至 { -app-name } 伺服器且運作正常（例如沒有卡頓、斷線等狀況）。
    您的頭戴式裝置正將定位資料回報給 { -app-name } 伺服器（通常代表正在執行 SteamVR，並透過 SlimeVR 的 SteamVR 驅動程式連線至 { -app-name }）。
    您的追蹤運作正常且能準確反映您的動作（例如您已執行過完整重置，且在踢腿、彎腰、坐下等動作時會朝正確方向移動）。
onboarding-automatic_proportions-requirements-next = 我已閱讀使用需求
onboarding-automatic_proportions-start_recording-title = 準備擺動作囉
onboarding-automatic_proportions-start_recording-description = 我們現在要記錄一些特定的姿勢和動作，將會在下一個畫面中提示。當按鈕被按下時，準備好開始！
onboarding-automatic_proportions-start_recording-next = 開始錄製
onboarding-automatic_proportions-recording-title = REC
onboarding-automatic_proportions-recording-description-p0 = 正在錄製中……
onboarding-automatic_proportions-recording-description-p1 = 請做出以下動作:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = 挺直身子站好，然後活動脖子，使頭部沿逆時針或順時針方向繞一圈；
    上半身前傾然後屈膝半蹲，保持住這個姿勢不動，然後轉頭看向左邊，再轉頭看向右邊；
    站直身體，沿逆時針方向扭腰，使你的上半身朝向左前方，然後彎下腰，使上半身傾向左前方的地面；
    站直身體，沿順時針方向扭腰，使你的上半身朝向右前方，然後彎下腰，使上半身傾向右前方的地面；
    扭扭腰轉圈圈，就如同你在轉呼啦圈一樣！
    如果進度條還沒走完，可以重複以上動作直到錄製結束。
onboarding-automatic_proportions-recording-processing = 正在處理結果

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer = 倒數 { $time } 秒
onboarding-automatic_proportions-verify_results-title = 檢查結果
onboarding-automatic_proportions-verify_results-description = 請檢查以下測量結果，看起來是正確的嗎？
onboarding-automatic_proportions-verify_results-results = 錄製結果
onboarding-automatic_proportions-verify_results-processing = 正在處理結果
onboarding-automatic_proportions-verify_results-redo = 重新錄製
onboarding-automatic_proportions-verify_results-confirm = 看起來沒問題
onboarding-automatic_proportions-done-title = 身體資料已測量並儲存。
onboarding-automatic_proportions-done-description = 你的身體比例校正已完成！
onboarding-automatic_proportions-error_modal-v2 = <b>警告：</b>推算軀幹比例時發生錯誤！
    這有可能是配戴校正的問題，請確保追蹤功能運作正常之後再試一次。
    <docs>請檢閱文件</docs>或加入我們的 <discord>Discord</discord> 以尋求幫助 ^_^
onboarding-automatic_proportions-error_modal-confirm = 瞭解！
onboarding-automatic_proportions-smol_warning = 你設定的身高 { $height } 小於可接受的最小身高 { $minHeight }。
    <b>請重新進行測量，並確保數值是正確的。</b>
onboarding-automatic_proportions-smol_warning-cancel = 返回

## User height calibration
onboarding-user_height-title = 你的身高是多少？
onboarding-user_height-need_head_tracker = 進行校正需要具備定位功能的頭戴顯示器與控制器。
onboarding-user_height-calculate = 自動計算我的身高
onboarding-user_height-error_bounds = 輸入數值太高或太低
onboarding-user_height-error_format = 輸入格式錯誤
onboarding-user_height-next_step = 繼續並儲存
onboarding-user_height-manual-proportions = 手動調整軀幹比例
onboarding-user_height-calibration-title = 校正進度
onboarding-user_height-calibration-RECORDING_FLOOR = 將一支控制器輕放在地上半秒。看到起身提示後再站起來。
onboarding-user_height-calibration-WAITING_FOR_RISE = 慢慢站直，然後目視前方。
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = 回到站姿並向前看
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = 確保你的頭部保持水平
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = 不要朝地板看
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = 不要朝高處看
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = 控制器前端朝上了。請放平控制器，或讓前端輕觸地面。
onboarding-user_height-calibration-RECORDING_HEIGHT = 站直，保持靜止 1 秒。
onboarding-user_height-calibration-DONE = 完成！
onboarding-user_height-calibration-ERROR_TIMEOUT = 測量逾時。請檢查 VR 地面高度，確認頭戴裝置和控制器的追蹤正常後再試一次。
onboarding-user_height-calibration-ERROR_TOO_HIGH = 偵測到的使用者身高太高，請再試一次。
onboarding-user_height-calibration-ERROR_TOO_SMALL = 偵測到的使用者身高太低，請確保在校正結尾時維持站直並向前看的姿勢。
onboarding-user_height-calibration-error = 校正失敗
onboarding-user_height-manual-tip = 調整身高時，請嘗試使用不同的姿勢來確保骨架與你的身體吻合。
onboarding-user_height-reset-warning = <b>警告：</b> 這會將軀幹比例重置為僅基於身高的比例。
    你確定要執行此操作嗎？

## Home
home-settings = 主畫面設定
home-settings-close = 關閉
home-connection_group-wifi = Wi-Fi 追蹤器
home-connection_group-driver = VR 裝置
home-connection_group-vmc = VMC 追蹤器
home-connection_group-vrc = VRChat OSC 追蹤器
home-new_trackers-count = { $count } 個新追蹤器
home-new_trackers-pill = { $count } 個新裝置
home-new_trackers-add = 新增
home-new_trackers-add_all = 全部新增
home-new_trackers-adding = 連線中…
home-new_trackers-ignore = 略過直到 { -app-name } 重新啟動
home-new_trackers-official_board = SlimeVR 追蹤器
home-no_trackers-title = 追蹤器尚未連接
home-no_trackers-description = 連接追蹤器或是打開既有的追蹤器來開始使用
home-no_trackers-connect = 連接追蹤器
home-no_trackers-guide = 閱讀設定指南

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = 即時遙測
tracker-connection-dongle_settings = 接收器設定
tracker-connection-collapse = 收合群組
tracker-connection-expand = 展開群組

## Trackers Still On notification
trackers_still_on-modal-title = 有追蹤器的電源還開著
trackers_still_on-modal-description = 至少有一個追蹤器的電源還開著。
    確定要退出 { -app-name } 嗎？
trackers_still_on-modal-confirm = 退出 { -app-name }
trackers_still_on-modal-cancel = 先不要…

## Firmware tool globals
firmware_tool-next_step = 下一步
firmware_tool-previous_step = 上一步
firmware_tool-ok = 看起來 OK
firmware_tool-retry = 重試
firmware_tool-select_all = 全選追蹤器
firmware_tool-loading = 載入中…

## Firmware tool Steps
firmware_tool = DIY 韌體工具
firmware_tool-description = 本工具可以配置與燒錄 DIY 追蹤器
firmware_tool-not_available = 唉呀，現在韌體工具無法使用。請稍後再來！
firmware_tool-not_compatible = 韌體工具與這個版本的伺服器不相容。請更新伺服器！
firmware_tool-select_source = 選擇要燒錄的韌體
firmware_tool-select_source-description = 選擇要在電路板上燒錄的韌體
firmware_tool-select_source-error = 無法載入韌體來源
firmware_tool-select_source-board_type = 電路板類型
firmware_tool-select_source-firmware = 韌體來源
firmware_tool-select_source-version = 韌體版本
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = 開發版
firmware_tool-select_source-latest = 最新版本
firmware_tool-select_source-prerelease = 預先發行版
firmware_tool-select_source-not_selected = 未選擇來源
firmware_tool-select_source-no_boards = 此來源沒有可用的開發板
firmware_tool-select_source-no_versions = 此來源沒有可用的版本
firmware_tool-board_defaults = 設定電路板
firmware_tool-board_defaults-description = 設定與硬體相關的腳位或配置
firmware_tool-board_defaults-add = 新增

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = 移除
firmware_tool-board_defaults-reset = 恢復預設值
firmware_tool-board_defaults-error-required = 必填欄位
firmware_tool-board_defaults-error-format = 格式無效
firmware_tool-board_defaults-error-format-number = 不是數字
firmware_tool-flash_method_step = 燒錄方法
firmware_tool-flash_method_step-description = 選擇要使用的燒錄方法
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = 使用 OTA 線上更新。你的追蹤器會透過 Wi-Fi 來更新韌體，只支援已經設定好的追蹤器。
firmware_tool-flash_method_step-ota-info = 即將使用你的 Wi-Fi 憑證來燒錄韌體，並確保一切正常。
    <b>我們不會儲存你的 Wi-Fi 憑證！</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = 透過 USB 連線來更新追蹤器。
firmware_tool-flashbtn_step = 進入燒錄模式
firmware_tool-flashbtn_step-description = 在進入下一步前，請先進行以下操作
firmware_tool-flashbtn_step-board_SLIMEVR = 關閉追蹤器電源，移除外殼（若有的話），並用 USB 線連接到這台電腦上，然後根據你持有的 SlimeVR 追蹤器主板的版本，進行下述操作：
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = 將追蹤器上方第二個 FLASH 方形接點與微控制器的金屬遮罩短路，同時開啟追蹤器開關。追蹤器指示燈應該會短暫閃爍並熄滅。
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = 將追蹤器上方的 FLASH 圓形接點與微控制器的金屬遮罩短路，同時開啟追蹤器開關。追蹤器指示燈應該會短暫閃爍並熄滅。
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = 按住追蹤器上方的 FLASH 按鈕，同時開啟追蹤器開關。追蹤器指示燈應該會短暫閃爍並熄滅。
firmware_tool-flashbtn_step-board_OTHER = 在燒錄前，你可能需要將追蹤器切換進 Bootloader（開機載入程式）。
    多數狀況下，在燒錄開始前按下 BOOT 按鈕即可開始燒錄。
    如果燒錄進度開始時就已逾時，表示追蹤器未能進入 Bootloader 模式，
    請參考追蹤器主板燒錄韌體的說明文件，以得知進入 Bootloader 模式的方法。
firmware_tool-flash_method_ota-title = 透過 Wi-Fi 燒錄
firmware_tool-flash_method_ota-devices = 偵測到的 OTA 裝置：
firmware_tool-flash_method_ota-no_devices = 找不到可以使用 OTA 更新的主板，請確認所選擇的主板類型
firmware_tool-flash_method_serial-title = 透過 USB 燒錄
firmware_tool-flash_method_serial-wifi = Wi-Fi 認證資訊：
firmware_tool-flash_method_serial-devices-label = 偵測到的序列埠裝置：
firmware_tool-flash_method_serial-devices-placeholder = 選擇一個序列埠裝置
firmware_tool-flash_method_serial-unknown_device = { $name }（不明）
firmware_tool-flash_method_serial-no_devices = 偵測不到相容的序列埠裝置，請確認追蹤器已連接
firmware_tool-build_step = 建置中
firmware_tool-build_step-description = 韌體正在建置中，請稍後
firmware_tool-flashing_step = 燒錄中
firmware_tool-flashing_step-description = 追蹤器燒錄中，請遵循畫面上的指示
firmware_tool-flashing_step-warning-v2 = 除非特別指示，燒錄中請勿移除或是關閉追蹤器，否則可能導致主板無法使用
firmware_tool-flashing_step-flash_more = 燒錄更多追蹤器
firmware_tool-flashing_step-exit = 離開

## firmware tool build status
firmware_tool-build-QUEUED = 等待建置中…
firmware_tool-build-CREATING_BUILD_FOLDER = 正在建立建置資料夾
firmware_tool-build-DOWNLOADING_SOURCE = 正在下載原始碼
firmware_tool-build-EXTRACTING_SOURCE = 正在解壓縮原始碼
firmware_tool-build-BUILDING = 正在建置韌體
firmware_tool-build-SAVING = 正在儲存建置
firmware_tool-build-DONE = 建置完成
firmware_tool-build-ERROR = 無法建置韌體

## Firmware update status
firmware_update-status-DOWNLOADING = 正在下載韌體
firmware_update-status-NEED_MANUAL_REBOOT-v2 = 請關閉追蹤器的電源再打開
firmware_update-status-AUTHENTICATING = 正在向 MCU 進行驗證
firmware_update-status-UPLOADING = 正在上傳韌體
firmware_update-status-SYNCING_WITH_MCU = 正在與 MCU 同步
firmware_update-status-REBOOTING = 正在套用更新
firmware_update-status-PROVISIONING = 正在設定 Wi-Fi 認證資訊
firmware_update-status-DONE = 更新完成！
firmware_update-status-ERROR_DEVICE_NOT_FOUND = 找不到裝置
firmware_update-status-ERROR_TIMEOUT = 更新流程已逾時
firmware_update-status-ERROR_DOWNLOAD_FAILED = 無法下載韌體
firmware_update-status-ERROR_AUTHENTICATION_FAILED = 無法通過 MCU 驗證
firmware_update-status-ERROR_UPLOAD_FAILED = 無法上傳韌體
firmware_update-status-ERROR_PROVISIONING_FAILED = 無法設定 Wi-Fi 認證資訊
firmware_update-status-ERROR_UNSUPPORTED_METHOD = 更新方法不支援
firmware_update-status-ERROR_UNKNOWN = 發生不明錯誤

## Dedicated Firmware Update Page
firmware_update-title = 韌體更新
firmware_update-devices = 可用裝置
firmware_update-devices-description = 請選擇要更新到最新版本 SlimeVR 韌體的追蹤器
firmware_update-no_devices = 請確認要更新的追蹤器電源已開啟並連接到 Wi-Fi
firmware_update-changelog-title = 更新到 { $version }
firmware_update-looking_for_devices = 正在尋找要更新的裝置…
firmware_update-retry = 重試
firmware_update-update = 更新所選的追蹤器
firmware_update-exit = 離開

## Tray Menu
tray_menu-show = 顯示
tray_menu-hide = 隱藏
tray_menu-quit = 離開

## First exit modal
tray_or_exit_modal-title = 關閉視窗的動作是什麼？

# Multiline text
tray_or_exit_modal-description = 你可以選擇在關閉視窗時，一併退出伺服器程式，或是將視窗最小化到系統列圖示中。

    本設定之後也可以在使用者介面設定中更改。
tray_or_exit_modal-radio-exit = 退出 { -app-name }
tray_or_exit_modal-radio-tray = 最小化到系統列
tray_or_exit_modal-submit = 儲存
tray_or_exit_modal-cancel = 取消

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = VRChat 設定警告
vrc_config-page-desc = 這裡列出與 { -app-name } 不相容的 VRChat 設定。請依照警告在 VRChat 中調整相關選項。
vrc_config-page-help = 找不到設定在哪裡嗎？
vrc_config-page-help-desc = 請查閱<a>本主題的相關文件</a>
vrc_config-page-big_menu = 追蹤 & IK（主選單）
vrc_config-page-big_menu-desc = 主選單中與 IK （逆向運動學）相關的設定
vrc_config-page-wrist_menu = 追蹤 & IK（快速選單）
vrc_config-page-wrist_menu-desc = 快速選單中與 IK （逆向運動學）相關的設定
vrc_config-on = 開啟
vrc_config-off = 關閉
vrc_config-setting_name = VRChat 設定名稱
vrc_config-recommended_value = 建議設定
vrc_config-current_value = 目前設定
vrc_config-mute = 消除警告
vrc_config-mute-btn = 消除
vrc_config-unmute-btn = 復歸
vrc_config-legacy_mode = 使用傳統 IK 解決方案
vrc_config-disable_shoulder_tracking = 停用肩膀追蹤
vrc_config-tracker_model = FBT 追蹤器形狀
vrc_config-avatar_measurement_type = 角色測量
vrc_config-calibration_visuals = 顯示 FBT 校正範圍
vrc_config-user_height = 用戶真實身高
vrc_config-spine_mode = FBT 脊椎模式
vrc_config-spine_mode-UNKNOWN = 不明
vrc_config-spine_mode-LOCK_HIP = 鎖定髖部
vrc_config-spine_mode-LOCK_HEAD = 鎖定頭部
vrc_config-spine_mode-LOCK_BOTH = 兩者皆鎖定
vrc_config-tracker_model-UNKNOWN = 不明
vrc_config-tracker_model-AXIS = 軸
vrc_config-tracker_model-BOX = 箱型
vrc_config-tracker_model-SPHERE = 球型
vrc_config-tracker_model-SYSTEM = 系統
vrc_config-avatar_measurement_type-UNKNOWN = 不明
vrc_config-avatar_measurement_type-HEIGHT = 身高
vrc_config-avatar_measurement_type-ARM_SPAN = 臂展

## Error collection consent modal
error_collection_modal-title = 我們可以蒐集錯誤資訊嗎？
error_collection_modal-subtitle = 分享錯誤報告能協助我們更快發現並修復問題。
error_collection_modal-change_later = 您稍後可以在設定頁面的「行為」區塊中變更此設定。
error_collection_modal-confirm = 我同意
error_collection_modal-cancel = 我不想要

## Crash screen
crash_screen-title = 已發生問題
crash_screen-description = 介面發生崩潰，重新載入通常可以修正問題。若您要回報此問題，請包含以下錯誤代碼。
crash_screen-event_id = 錯誤代碼：{ $id }
crash_screen-copy = 複製錯誤代碼
crash_screen-reload = 重新載入

## Tracking checklist section
tracking_checklist = 追蹤清單
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = 追蹤清單設定
tracking_checklist-settings-close = 關閉

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = 收合檢查清單
tracking_checklist-expand = 展開檢查清單
tracking_checklist-status-incomplete = 準備工作未完成
tracking_checklist-status-partial = 你有 { $count } 項警告！
tracking_checklist-status-complete = 已經準備好使用 { -app-name } 了！
tracking_checklist-MOUNTING_METHOD = 選擇配戴校正的方法
tracking_checklist-MOUNTING_METHOD-desc = 選擇追蹤器校正配戴在身上的位置的方法。
tracking_checklist-MOUNTING_METHOD-settings_desc = 當您尚未選擇穿戴校準方式時顯示。
tracking_checklist-MOUNTING_CALIBRATION = 進行配戴校正
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = 當您的追蹤器需要進行穿戴校準時顯示。
tracking_checklist-FEET_MOUNTING_CALIBRATION = 進行腳部的配戴校正
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = 當您的腳部追蹤器需要進行穿戴校準時顯示。
tracking_checklist-FULL_RESET = 進行完整重置
tracking_checklist-FULL_RESET-desc = 有追蹤器需要進行重置
tracking_checklist-FULL_RESET-settings_desc = 當部分追蹤器需要執行完整重置時顯示。
tracking_checklist-STEAMVR_DISCONNECTED = 連線至 SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR 尚未執行，或您尚未將頭戴式裝置連線至 SteamVR。
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = 當 SteamVR 未執行或 SlimeVR 驅動程式未載入時顯示。
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = 由於先前的 SteamVR 當機，驅動程式已被 SteamVR 封鎖。
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = SteamVR 設定中已停用該驅動程式。
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = 未安裝驅動程式。
tracking_checklist-STEAMVR_DISCONNECTED-open = 啟動 SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = 啟用驅動程式
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = 已啟用驅動程式。請手動啟動 SteamVR；如果已在執行，請重新啟動 SteamVR。
tracking_checklist-STEAMVR_HANDS_ENABLED = 手部追蹤器已開啟
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = 已開啟 SteamVR 的手部追蹤器，這會導致 VR 控制器按鍵的輸入無法在 SteamVR 與遊戲中使用。
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = 當您的手部追蹤被導向至 SteamVR / Monado，並會取代實體控制器輸入時顯示。
tracking_checklist-STEAMVR_HANDS_ENABLED-go = 關閉手部追蹤器
tracking_checklist-STEAMVR_OSC_TRACKERS = 檢查 SteamVR 與 OSC 輸出
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = 已連線至 SteamVR 驅動程式。若只使用 SteamVR 追蹤器，請關閉 OSC 追蹤器，以免 VRChat 重複顯示追蹤器。
tracking_checklist-STANDABLE_INSTALLED = 已安裝 Standable
tracking_checklist-STANDABLE_INSTALLED-desc = Standable 與 { -app-name } 同時使用時會導致追蹤問題。為了確保沒有相關問題發生，請從 Steam 完整移除 Standable。必須先關閉 SteamVR 才能從 Steam 移除 Standable。
tracking_checklist-STANDABLE_INSTALLED-settings_desc = 當偵測到已安裝 Standable 時顯示，因為它常會導致 { -app-name } 發生追蹤問題。
tracking_checklist-TRACKERS_REST_CALIBRATION = 校正追蹤器
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = 追蹤器尚未進行校正。請將以黃色標記的追蹤器放置在平面上幾秒鐘。
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = 當您的追蹤器仍須靜置於平穩表面進行校準時顯示。
tracking_checklist-TRACKER_ERROR = 追蹤器出現錯誤
tracking_checklist-TRACKER_ERROR-desc = 有追蹤器發生錯誤，請重啟黃色標記的追蹤器。
tracking_checklist-TRACKER_ERROR-settings_desc = 當追蹤器回報錯誤且需要重新啟動時顯示。
tracking_checklist-VRCHAT_SETTINGS = 調整 VRChat 設定
tracking_checklist-VRCHAT_SETTINGS-desc = VRChat 的設定有問題，這會影響到在 VRChat 使用 { -app-name } 的體驗。
tracking_checklist-VRCHAT_SETTINGS-settings_desc = 當您的 VRChat 設定可能會影響追蹤效果時顯示。
tracking_checklist-VRCHAT_SETTINGS-open = 前往 VRChat 警告
tracking_checklist-UNASSIGNED_HMD = VR 頭戴裝置尚未分配給頭部
tracking_checklist-UNASSIGNED_HMD-desc = VR 頭戴顯示器應被分配為頭部追蹤器。
tracking_checklist-UNASSIGNED_HMD-settings_desc = 當您的 VR 頭戴式裝置尚未指派至頭部時顯示。
tracking_checklist-NETWORK_PROFILE_PUBLIC = 變更網路設定檔
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one]
    網路設定檔目前設定為「公開」({ $adapters })。
    為了確保 { -app-name } 運作正常，不建議使用此設定。
    <PublicFixLink>修正方法看這裡。</PublicFixLink>
    *[many]
    有多個網路卡的網路設定檔目前設定為「公開」：
    { $adapters }
    為了確保 { -app-name } 運作正常，不建議使用此設定。
    <PublicFixLink>修正方法看這裡。</PublicFixLink>

    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = 開啟控制台
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = 當網路介面卡設為「公用」（可能會阻擋追蹤器連線）時顯示。
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = 調整持續校正設定
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = 啟用持續校正以減少 6 軸 IMU 航向漂移
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = 當尚未啟用持續校正時顯示。
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = 開啟持續校正設定
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = 啟用 VRChat OSC 追蹤資料
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = 已連線至 VRChat，但未回傳您的頭部與手部追蹤資料。請在 VRChat 設定中開啟 OSC 追蹤資料開關。<OscTrackingLink>查看開啟方法。</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = 當已連線至 VRChat 但未回傳頭部與手部追蹤資料時顯示。
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = 開啟 VRChat OSC 設定
tracking_checklist-ignore = 忽略
preview-recenter_mocap = 重設動捕中心
preview-disable_render = 停用預覽
preview-disabled_render = 預覽已停用
preview-render_mode = 變更渲染模式
preview-reset_camera = 重設相機
preview-tracking = 3D 追蹤預覽
preview-camera_controls = 按方向鍵旋轉視角，按住 Shift 再按方向鍵平移。用加號和減號鍵縮放，按 Home 鍵重設相機。
toolbar-mounting_calibration = 配戴校正
toolbar-mounting_calibration-pick_method = 選擇配戴校正方法
toolbar-mounting_calibration-default = 身體
toolbar-mounting_calibration-feet = 腳部
toolbar-mounting_calibration-toes = 腳趾
toolbar-mounting_calibration-fingers = 手指
toolbar-drift_reset = 漂移重置
toolbar-assigned_trackers = { $count } 個追蹤器已分配
toolbar-unassigned_trackers = { $count } 個追蹤器尚未分配

## Native app
titlebar-restore = 還原視窗
navbar-checklist = 檢查清單
navbar-more = 更多
navbar-vr_mode = VR 模式
sidebar-skeleton = 3D 骨架
sidebar-skeleton-unavailable = 無法使用骨架預覽
sidebar-resize = 調整右側欄寬度
settings-sidebar-resize = 調整設定選單寬度
proportions-preview-resize = 調整 3D 預覽寬度
sidebar-hide = 隱藏右側欄
sidebar-show = 顯示右側欄
bvh-save_path = BVH 檔案路徑
home-connection_group-hid = HID 追蹤器
home-connection_group-dongle = 接收器 #{ $id }
home-no_assigned_trackers-title = 沒有已指派的追蹤器
home-no_assigned_trackers-description = 指派追蹤器後，它們就會顯示在此列表中。
tracker-table-column-signal = 延遲 / 訊號強度
tracker-connection-rssi_series = { $tracker } · 訊號強度
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = 尚無近期無線遙測資料
tracker-continuous_calibration-locked = 持續校正已鎖定
tracking_checklist-FIRMWARE_UPDATE = 更新追蹤器韌體

## Native settings
settings-section-select = 選擇設定區塊
settings-host-feature_unavailable = 此主機不支援 { $feature }。
settings-host-service_unavailable = 此主機未提供設定服務。
settings-profiles-active_badge = 使用中
settings-profiles-no_active = 未選擇設定檔
settings-interface-behavior-start_on_boot = 登入時啟動
settings-interface-behavior-performance = 效能
settings-interface-behavior-fast_mode = 高更新率模式
settings-interface-behavior-fast_mode-description = 更頻繁地更新即時介面。
settings-home-trackers = 顯示追蹤器
settings-home-trackers-assigned = 已指派的追蹤器
settings-home-trackers-all = 全部追蹤器
settings-keybinds-delay_ms = 延遲（毫秒）
settings-keybinds-edit = 編輯
settings-keybinds-empty = 目前沒有已註冊的快捷鍵動作。
settings-keybinds-record = 錄製快捷鍵
settings-keybinds-unbound = 未綁定
settings-tracking-filtering-description = 在減少抖動與降低追蹤延遲之間取得平衡。
settings-tracking-position_constraints = 位置與約束
settings-trackers-calibration_group = 磁力計與校準
settings-trackers-calibration_mode = 校準模式
settings-trackers-drift_compensation = 漂移補償
settings-value-seconds = { $label }（秒）
settings-resets-delays = 重設延遲
settings-resets-delays-description = 每次重設前留出擺好姿勢的時間。
settings-resets-tap = 輕敲重設
settings-resets-tap-description = 在支援的追蹤器上啟用重設手勢。
settings-routing-cell-fixed = 固定
settings-routing-cell-na = 不適用
settings-routing-output-driver_short = 驅動
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = 傳送頭部資料
settings-osc-vrchat-send_toes = 傳送腳趾資料
settings-osc-vrchat-use_oscquery = 使用 OSCQuery 探索
settings-osc-vmc-avatar-pick = 選擇虛擬形象（.vrm 或 .glb）…
settings-osc-vmc-avatar-clear = 清除虛擬形象
settings-osc-vmc-avatar-none = 未載入 VRM 虛擬形象
vrc_config-badge-matches = 符合建議
vrc_config-badge-muted = 已忽略
vrc_config-badge-review = 待檢查
vrc_config-empty = 沒有需要檢查的設定。
settings-serial-auto = 自動
settings-serial-baud = { $baud } 波特
settings-serial-connect_tracker = 透過 USB 連接裝置並在主控台中選擇它。
settings-serial-connection_failed = 裝置主控台連線失敗
settings-serial-device_disconnected = 所選追蹤器已中斷連線。
settings-serial-device_info = 裝置資訊
settings-serial-factory_reset-confirm = 要將「{ $tracker }」恢復原廠設定嗎？
settings-serial-factory_reset-loss = 追蹤器的 Wi-Fi 憑證與校準資料將會清除。
settings-serial-unavailable = 此主機不提供裝置主控台。
settings-serial-waiting_output = 正在等待主控台輸出。
settings-logs-level-all = 所有等級
settings-logs-level-trace = 追蹤 (Trace)
settings-logs-matches_empty = 所選等級沒有符合的日誌項目。
settings-logs-unavailable = 此主機不支援即時日誌串流。
settings-config-title = 設定
settings-config-description = 檢視目前設定，或開啟包含設定檔的資料夾。
settings-config-inspect = 檢視原始 JSON
settings-config-refresh = 重新整理原始 JSON
settings-config-hide = 隱藏 JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = 顯示 { -app-name }
tray-quit = 結束 { -app-name }
tray-tooltip = { -app-name } 伺服器
exit_warning-title = 仍有追蹤器處於連線狀態
exit_warning-description = 目前有 { $count } 個追蹤器處於連線狀態。關閉 { -app-name } 將停止追蹤。
exit_warning-confirm = 仍要結束
exit_warning-minimize = 最小化至系統匣
exit_warning-cancel = 取消
exit_warning-disable = 以後不再提示追蹤器仍已連線
settings-continuous_calibration-unavailable = 不可用
settings-continuous_calibration-use_pose = 使用此姿勢
settings-continuous_calibration-reset_pose = 重設姿勢
settings-continuous_calibration-hide_poses = 隱藏靜止姿勢選項
settings-continuous_calibration-loading = 正在載入持續校正設定…
settings-continuous_calibration-settings_unavailable = 持續校正設定無法使用。
settings-continuous_calibration-save_error = 無法儲存持續校正設定。
settings-continuous_calibration-debug-report = 診斷報告
settings-continuous_calibration-debug-copied = 已複製
settings-continuous_calibration-debug-copy_requested = 已請求複製
settings-continuous_calibration-debug-copy_failed = 無法複製，請選取報告手動複製。
settings-continuous_calibration-debug-no_corrections = 尚未回報任何追蹤器校正資料。
settings-continuous_calibration-recorder-get_into_position = 請擺好姿勢
settings-continuous_calibration-recorder-cancelled = 已取消姿勢錄製。
settings-continuous_calibration-recorder-unavailable = 姿勢錄製不可用。
settings-continuous_calibration-recorder-already_running = 已有姿勢錄製正在進行中。
settings-continuous_calibration-recorder-start_error = 無法開始姿勢錄製。
settings-continuous_calibration-recorder-cancel_error = 無法取消姿勢錄製。
tracking_checklist-checking = 正在檢查追蹤設定…
tracking_checklist-status-checking = 檢查中
tracking_checklist-status-clear = 無需操作
tracking_checklist-status-required = 必要
tracking_checklist-status-blocked = 受前置步驟阻擋
tracking_checklist-status-warning = 建議
tracking_checklist-muted_session = 本次工作階段已忽略
tracking_checklist-muted_permanent = 已永久忽略
tracking_checklist-mute_session = 本次工作階段忽略
tracking_checklist-mute_permanent = 永久忽略
tracking_checklist-muted_steps = 已忽略步驟（{ $count }）
tracking_checklist-muted_empty = 沒有已忽略的步驟。
tracking_checklist-permanent_unavailable = 永久忽略不可用。本次工作階段的忽略設定將在工作階段結束後失效。
tracking_checklist-error-open_network = 無法開啟網路設定。
tracking_checklist-error-run_action = 無法執行此操作。
tracking_checklist-error-save_mute = 無法儲存此檢查清單的忽略設定。
vr_mode-unavailable_count = 不可用：{ $count }
vr_mode-status_summary = 追蹤器狀態摘要
onboarding-assign_trackers-update_error = 無法更新追蹤器指派。
onboarding-assign_trackers-stale = 追蹤器或使用中的設定檔已變更，請重新選擇追蹤器。
onboarding-assign_trackers-replace_title = 要替換指派給「{ $part }」的追蹤器嗎？
onboarding-assign_trackers-replace_desc = { $tracker } 將會取消指派。
onboarding-assign_trackers-replace_confirm = 替換追蹤器
onboarding-assign_trackers-changed = 已指派的追蹤器已變更，請重新選擇身體部位。
onboarding-assign_trackers-reset_desc = 所有已指派的追蹤器都將變為未指派狀態。
onboarding-save_error = 無法儲存設定，請再試一次。
onboarding-confirm_error = 無法開啟設定確認畫面。
onboarding-wifi-unavailable = 此工作階段不支援透過 USB 設定 Wi-Fi。
onboarding-wifi-generic_error = 無法透過 USB 設定追蹤器。
onboarding-wifi-password_min = 請輸入至少 8 個位元組，或將密碼留空以連線至開放式網路。
calibration-unit-metric = 公制（公分）
calibration-unit-imperial = 英制（英尺、英寸）
calibration-height-measure_vr = 在 VR 中測量
calibration-height-measured = 已測量並套用身高。
calibration-height-no_progress = 已請求身高校準，目前尚未回報即時進度。
calibration-height-manual = 手動輸入身高
calibration-height-feet = 英尺
calibration-height-inches = 英寸
calibration-height-cm = 公分
calibration-height-apply = 套用身高
calibration-height-unavailable = 此工作階段無法套用輸入的身高。
calibration-height-devices_required = 若要在 VR 中測量身高，請連接頭戴式裝置和至少一支支援位置追蹤的控制器。
calibration-height-replace_title = 要替換自訂身體比例嗎？
calibration-height-replace_desc = 依身高縮放將會以根據身高計算的比例替換您的自訂骨骼長度。
calibration-height-replace_confirm = 替換身體比例
calibration-height-apply_error = 無法套用您的身高。
calibration-height-start_error = 無法開始身高校準。
calibration-height-cancel_error = 無法取消身高校準。
calibration-height-standing = 站立身高
calibration-height-eye = 站立時的眼睛高度
calibration-height-estimated = 估算值
calibration-height-manual_source = 手動輸入
calibration-height-measured_source = 在 VR 中測量
calibration-height-unknown = 來源不明
calibration-height-from_skeleton = 依骨架推算
calibration-height-tip = 調整後會自動儲存。重新縮放前，骨骼長度不會改變。
calibration-height-clear = 清除站立身高
calibration-height-save = 儲存目前顯示的數值
calibration-height-scale_standing = 依站立身高縮放
calibration-height-scale_eye = 依眼睛高度縮放
calibration-height-scale_warning = 這會依站立身高重設骨骼長度。實測或手動輸入的眼睛高度會維持不變。
calibration-height-reset_title = 要重設骨骼長度嗎？
calibration-height-eye_saved = 已測得眼睛高度，骨骼長度未變更。
calibration-height-skeleton = 骨架高度
calibration-height-macro_hip = 胯高
calibration-height-macro_hip_hint = 鎖定眼高，在腿長與軀幹之間分配長度。
calibration-height-macro_knee = 膝高
calibration-height-macro_knee_hint = 鎖定總腿長，調整大腿與小腿分配。
calibration-height-eye_details = 眼高與校準詳情
calibration-height-eye_locked = 站立身高僅作參考，骨架繼續沿用已儲存的眼高。
calibration-height-use_standing_estimate = 改用身高估算
calibration-height-eye_mismatch = 骨架眼高（{ $skeletonCm } cm）與已儲存眼高（{ $eyeCm } cm）不一致。
calibration-height-match_eye = 對齊骨架到眼高
calibration-height-adopt_skeleton_eye = 採用骨架眼高
calibration-height-reset_standard = 恢復標準體型
calibration-height-open_game_offsets = 遊戲偏移
calibration-height-symptoms_title = 哪裡不對？（按順序排查）
calibration-height-symptom_1 = 1. 站直時腳懸空或穿地 — 在 VR 中重測眼高。
calibration-height-symptom_2 = 2. 直腿前傾時腳往前滑 — 調低胯高。
calibration-height-symptom_3 = 3. 前傾正常，但半蹲時腳往前滑 — 調高膝高。
calibration-height-symptom_4 = 4. 這裡的物理骨架沒問題，只有遊戲形象不對 — 去調遊戲偏移。
calibration-guide-title = How to adjust proportions
calibration-guide-output_active = Game offsets are active
calibration-guide-physical-title = Match your body
calibration-guide-physical = Measure your height in VR or enter it. Adjust hip height, then knee height, then measure arm reach. Keep these measurements when you switch avatars.
calibration-guide-game-title = Align your avatar in VRChat
calibration-guide-game = Choose a foot anchor in Game offsets. Adjust legs, torso and arms until the white spheres line up with your avatar’s joints, then confirm calibration in VRChat.
calibration-guide-points-title = Fine-tune individual points
calibration-guide-points = If a sphere stays off by a fixed distance, adjust that binding point. Save the change for this avatar if needed.
calibration-guide-height-title = Set your height
calibration-guide-height = Measure eye height in VR or enter your standing height.
calibration-guide-legs-title = Check your legs
calibration-guide-legs = Use the three-point measurement or adjust hip height first, then knee height. Your eye height stays fixed.
calibration-guide-arms-title = Measure arm reach
calibration-guide-arms = Extend your arms with the controllers in hand to measure your reach for elbow tracking.
calibration-guide-advanced = Use Manual for tape measurements or imported lengths. AutoBone estimates bone lengths from a movement recording.
calibration-guide-hip_fix = Feet slide forward when you bend? Lower hip height.
calibration-guide-knee_fix = Feet slide forward when you squat? Raise knee height.
calibration-proportions-tab_scaled = 身高與腿長
calibration-proportions-tab_manual = 手動調整
calibration-proportions-tab_auto = 自動微調（測試版）
calibration-quick_measure-open = 手柄快測腿長
calibration-quick_measure-title = 手柄快測腿長（地面 → 膝外側 → 胯外側）
calibration-quick_measure-desc = 用同一隻手柄的主體（追蹤中心附近）對準各部位並儘量保持相近握姿。可以轉身；傾角差 20° 以內最佳，20°–35° 仍會保留結果並顯示提示。
calibration-quick_measure-use_room_floor = 直接使用 SteamVR 房間地面（免彎腰觸地）
calibration-quick_measure-use_room_floor_hint = 房間地面已校準準確時，可直接以 0 cm 作為地面，站著只測膝蓋與胯部兩點。
calibration-quick_measure-room_floor_active = 房間地面（0.0 cm）
calibration-quick_measure-step_floor = 1. 地面
calibration-quick_measure-step_floor_hint = 自然握持手柄，將手柄主體/追蹤環中心平齊靠近地面。
calibration-quick_measure-step_knee = 2. 膝蓋外側
calibration-quick_measure-step_knee_hint = 站直，用同一握姿將手柄同一部位平齊對準膝蓋外側關節線。
calibration-quick_measure-step_hip = 3. 胯部外側
calibration-quick_measure-step_hip_hint = 保持相近握姿，平齊對準胯外側股骨大轉子凸起處。
calibration-quick_measure-capture = 採樣
calibration-quick_measure-capture_again = 補採一次核驗
calibration-quick_measure-undo_last = 復原上次
calibration-quick_measure-clear_step = 重測
calibration-quick_measure-captured_count = 已採 { $count } 次
calibration-quick_measure-live_tilt_ok = 目前握姿傾角差：{ $tiltDeg }° · 良好
calibration-quick_measure-live_tilt_warn = 目前握姿傾角差：{ $tiltDeg }° · 略有偏斜（仍可採樣）
calibration-quick_measure-live_tilt_bad = 目前握姿傾角差：{ $tiltDeg }° · 偏斜過大（超 35°）
calibration-quick_measure-preview_title = 測量預覽（鎖定當前眼高）
calibration-quick_measure-soft_warn_badge = 建議核對
calibration-quick_measure-inferred_torso = 軀幹（按眼高推算）
calibration-quick_measure-tilt_summary = 最大握姿傾角差：{ $tiltDeg }°
calibration-quick_measure-warn_tilt = 握姿傾角變化了 { $tiltDeg }°（超過 20°），可能引入約 1–2 cm 誤差。若右側骨架比例合適可直接套用，或重測該點。
calibration-quick_measure-warn_spread = 同點多次採樣相差 { $spreadCm } cm（已取中位數）。可直接套用，或補採/重測提高精度。
calibration-quick_measure-apply = 套用胯高與膝高
calibration-quick_measure-applied = 已套用手柄測得的胯高與膝高。
calibration-quick_measure-error_tilt = 手柄傾角偏離了 { $tiltDeg }°（上限 35°），請將手腕調回接近基準握姿後重測。
calibration-quick_measure-error_spread = { $point }多次採樣相差 { $spreadCm } cm（上限 3.0 cm），請復原上次或重測該點。
calibration-quick_measure-error_controller = 請使用與觸地時同一隻手柄。
calibration-quick_measure-error_implausible = 測得高度與當前眼高不匹配，請確認地面與觸點位置後重試。
calibration-quick_measure-error_no_controller = 未讀取到手柄追蹤位置，請確認手柄可見後重試。
calibration-quick_measure-error_tracking = 目前無法讀取手柄追蹤資料，請檢查頭顯和手柄連線。
calibration-quick_measure-error_orientation = 無法讀取手柄姿態，請保持手柄穩定後重試。
calibration-quick_measure-point_knee = 膝蓋外側
calibration-quick_measure-point_hip = 胯部外側
calibration-quick_measure-a11y_capture = 採樣：{ $point }
calibration-quick_measure-a11y_cancel = 取消採樣 { $point }（還剩 { $seconds } 秒）
calibration-quick_measure-a11y_clear = 清除 { $point } 採樣
calibration-quick_measure-arms_only_note = 手柄測臂僅估算大臂與小臂長度，不測肩寬。
calibration-autobone-keep_skeleton = 維持骨架高度
calibration-autobone-keep_desc = 關閉此選項後，系統會根據動作估算眼睛高度。站立身高不會改變。
calibration-autobone-eye_updated = 按下「套用」後，會儲存估算出的眼睛高度 { $heightCm } 公分。
calibration-autobone-eye_fallback = 動作不足，無法估算眼睛高度，已保留原值。
calibration-proportions-grouped = 分組與比例
calibration-proportions-precise = 精確長度
calibration-proportions-adjust_ratios = 調整比例：{ $group }
calibration-proportions-ratios_desc = 調整某一項比例會在不改變該組總長度的情況下，重新分配組內其他骨骼的長度。
calibration-proportions-reset_title = 要重設身體比例嗎？
calibration-proportions-reset_desc = 您的自訂骨骼長度將被替換為依目前設定身高計算的預設值。
calibration-proportions-reset_button = 重設為預設值…
calibration-proportions-import = 匯入 JSON…
calibration-proportions-export = 匯出 JSON…
calibration-proportions-empty = 使用中的設定檔尚未回報任何身體測量資料。
calibration-proportions-grouped_hint = 調整整組的總長度，或調整組內各部位的比例分配。
calibration-proportions-precise_hint = 以公分為單位輸入各項測量數值。
calibration-proportions-editing_unavailable = 此工作階段不支援編輯身體比例。
calibration-proportions-save_error = 無法儲存此測量數值。
calibration-proportions-reset_error = 無法重設身體比例。
calibration-proportions-import_error = 無法匯入 body-proportions.json。
calibration-proportions-export_error = 無法匯出 body-proportions.json。
calibration-proportions-export_title = 匯出身體比例
calibration-proportions-export_format = 匯出格式
calibration-proportions-export_format_current = 目前骨架
calibration-proportions-export_format_v21 = v21（舊版）
calibration-proportions-export_saved = 已儲存至 { $path }。
calibration-proportions-import_applied = 已套用身體比例。
calibration-proportions-import_converted = 已轉換並套用身體比例。舊版頭部、控制器及追蹤器偏移在目前骨架中沒有對應項目，改用目前骨架的幾何設定。
calibration-proportions-export_v21_note = v21 會將腰部分段與腳踝高度合併為舊版長度，無法保留獨立的腰部比例與腳踝支點。
calibration-measured_heights-title = 輸入實測關鍵高度（胯高 / 膝高）
calibration-measured_heights-desc = 輸入捲尺測得的地面到關節高度（公分），保留頸長與踝高，自動換算大腿、小腿與軀幹長度。
calibration-measured_heights-hip = 胯高
calibration-measured_heights-knee = 膝高
calibration-measured_heights-eye = 眼高
calibration-measured_heights-preview = 大腿 { $thighCm } 公分 · 小腿 { $shinCm } 公分 · 軀幹 { $torsoCm } 公分
calibration-measured_heights-invalid = 請檢查輸入數值：膝高須低於胯高、胯高須低於眼高，且換算後的大腿、小腿與軀幹長度須在有效範圍內。
calibration-measured_heights-apply = 套用實測高度
calibration-measured_heights-reset = 重設輸入
calibration-measured_heights-applied = 已將實測高度套用至大腿、小腿與軀幹。
calibration-autobone-unavailable_desc = 第一階段伺服器重寫相容層可回報 AutoBone 可用性，但不會執行 AutoBone。姿勢錄製與完整多輪次最佳化預計於第二階段推出。
calibration-autobone-alternative = 請使用身高縮放骨架，或手動調整各項測量數值。
calibration-autobone-scaled = 依身高縮放比例
calibration-autobone-readiness-title = 追蹤器就緒狀態
calibration-autobone-intro = 如果膝蓋朝向不對，請先校正佩戴方向。身高設錯也會影響比例估算。
calibration-autobone-beta_badge = 測試版
calibration-autobone-beta_notice = 自動微調目前仍處於測試階段，估算效果可能不佳。建議優先使用「身高與腿長」或「手動調整」，並在 VR 比對中核對結果。
calibration-autobone-readiness-ready = 所有必要追蹤器皆已穩定傳輸資料，可以開始錄製。
calibration-autobone-readiness-not_ready = 請檢查頭部位置和旋轉（Driver 或 OSC），並為軀幹、左右大腿和左右小腿分配追蹤器。不能使用 VMC 整套骨架。
calibration-autobone-readiness-head_pos = 頭部位置
calibration-autobone-readiness-head_rot = 頭部旋轉
calibration-autobone-readiness-torso = 軀幹追蹤器
calibration-autobone-readiness-legs = 大腿與小腿
calibration-autobone-readiness-paused = 請先恢復追蹤，再開始 AutoBone。
calibration-autobone-readiness-busy = 請先等待身高測量或穿戴校準完成。
calibration-autobone-preserve_height-label = 維持目前站立身高
calibration-autobone-preserve_height-desc = 身高正確時請保持開啟。若身高有誤，可先更正，或關閉此選項嘗試依動作估算身高。套用前請核對結果。
calibration-autobone-guide-title = 錄製步驟（40 秒）
calibration-autobone-guide-step_1 = 1. 站直，目視前方，保持 4 秒。
calibration-autobone-guide-step_2 = 2. 雙腳腳掌貼地，輕輕下蹲，依序朝左右膝蓋伸手，再下蹲一次。
calibration-autobone-guide-step_3 = 3. 回到起始站姿，保持靜止直到倒數結束。
calibration-autobone-start = 開始錄製
calibration-autobone-recording-title = 正在錄製動作
calibration-autobone-cue-timer = 剩餘 { $seconds } 秒
calibration-autobone-recording-knees = 在舒適範圍內下蹲兩次，每次都要站直。
calibration-autobone-recording-left = 身體稍微向左轉，朝左膝伸手，然後站直。
calibration-autobone-recording-right = 身體稍微向右轉，朝右膝伸手，然後站直。
calibration-autobone-recording-lower = 如果感覺舒適，臀部再下沉一點，然後站直。
calibration-autobone-recording-repeat = 再輕輕下蹲兩次，腳跟不要離地。
calibration-autobone-recording-return = 現在回到起始站姿。即使提早結束，也請保持靜止直到錄製停止。
calibration-autobone-recording-phase-startNeutral = 站直，目視前方。
calibration-autobone-recording-phase-endNeutral = 保持起始站姿，不要動，直到錄製結束。
calibration-autobone-recording-timer = { $elapsed } / { $total } 秒
calibration-autobone-recording-frames = 已同步 { $frames } 幀
calibration-autobone-recording-coverage = 頭部高度變化 { $hmdCm } cm · 雙膝中較小的屈膝幅度 { $kneeDeg }°
calibration-autobone-recording-torso = 軀幹前傾 { $torsoDeg }°
calibration-autobone-recording-finish_early = 提前結束
calibration-autobone-processing-title = 正在最佳化身體比例
calibration-autobone-processing-step = 第 { $step } / { $total } 次迭代 · 腳踝 RMS { $rmsCm } cm
calibration-autobone-review-title = 檢視 AutoBone 估算結果
calibration-autobone-review-weak = 部分長度主要依一般比例估算，或已達允許的上下限。若與實際不符，請檢查身高和佩戴方向後重新錄製。
calibration-autobone-review-subtitle = 腳底滑動越小，表示比例越符合這段動作。請核對各段長度，按下套用後才會儲存。
calibration-autobone-review-contact = 估算出的腳踝位置有變化。若雙腳一直留在原地，請核對並套用新的各段長度。若有跨步，請重新錄製。
calibration-autobone-summary-hip = 胯高（總腿長）
calibration-autobone-summary-knee = 膝高（小腿）
calibration-autobone-summary-reliable = 可信
calibration-autobone-summary-recheck = 建議重測
calibration-autobone-review-details = 查看 { $count } 項骨骼明細
calibration-autobone-metric-fk_slide-label = 純 FK 腳部滑移（本次錄製）
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = 估算腳踝偏移（固定腳踝高度模型）
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm（p90 { $p90Cm } cm）
calibration-autobone-metric-samples-label = 錄製涵蓋範圍
calibration-autobone-metric-samples-value = 可用 { $usable } / { $total } 幀 · { $bands } 個脊椎區段
calibration-autobone-height-updated = 估算站立身高：{ $heightCm } cm（將於套用時一併儲存）。
calibration-autobone-height-fallback = 由於本次錄製對視線高度的約束不足，站立身高維持不變。
calibration-autobone-support-dataDriven = 資料驅動
calibration-autobone-support-bandCoupled = 依整段估算
calibration-autobone-support-priorGuided = 依一般比例估算
calibration-autobone-support-clamped = 已達上下限
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm（{ $deltaCm } cm）
calibration-autobone-apply = 套用比例
calibration-autobone-redo = 重新錄製
calibration-autobone-discard = 捨棄
calibration-autobone-applied = 已將 AutoBone 比例套用至您的設定檔。
calibration-autobone-retry = 重試
calibration-autobone-dismiss = 關閉
calibration-autobone-action_error = 無法完成該 AutoBone 操作。
calibration-autobone-failure-title = AutoBone 無法完成
calibration-autobone-failure-WorkerUnavailable = AutoBone 背景工作程序無法使用。
calibration-autobone-failure-MissingTrackers = 錄製期間必要的頭部、軀幹或腿部追蹤器中斷傳輸。
calibration-autobone-failure-InterruptedByReset = 錄製因骨架重設而中斷。
calibration-autobone-failure-InterruptedByPause = 錄製因追蹤暫停而中斷。
calibration-autobone-failure-InterruptedByConfigChange = 由於設定檔設定或追蹤器指派變更，AutoBone 已中斷。
calibration-autobone-failure-SourceChanged = 錄製期間有一個或多個追蹤器來源變更或重新連線。
calibration-autobone-failure-HmdTrackingUnstable = 頭戴式顯示器追蹤出現異常跳動，請確認追蹤穩定後再試一次。
calibration-autobone-failure-InsufficientData = 擷取到的同步幀數不足。
calibration-autobone-failure-InsufficientMovement = 未偵測到足夠的深蹲、屈膝或軀幹動作幅度。
calibration-autobone-failure-HighResidual = 估算的比例與錄製動作的吻合度改善不足。請檢查身高設定和綁帶的固定方式。
calibration-autobone-failure-FkRegression = 使用新的長度後，預估的腳底滑動幅度反而更大。請檢查身高設定和綁帶的固定方式。
calibration-autobone-failure-InfeasibleBounds = 錄製的幾何結果與骨骼物理限制衝突。
calibration-autobone-failure-NumericalFailure = 最佳化過程中出現不穩定的數值。
calibration-autobone-failure-Cancelled = AutoBone 校準已取消。
calibration-autobone-failure-WorkerFailed = AutoBone 背景工作程序發生未預期的失敗。
calibration-mounting-blocker-full_reset = 在開始穿戴方向校準前，請先站直、目視前方並執行一次完整重設。
calibration-mounting-blocker-no_trackers = 在進行穿戴方向校準前，請先連接並指派至少一個作用中的追蹤器。
calibration-mounting-blocker-positional_head = 跨步穿戴校準需要支援位置追蹤的頭戴式裝置或頭部追蹤器。
calibration-mounting-auto_hint = 開始倒數計時並保持姿勢，直到倒數結束。
calibration-mounting-fingers = 手腕保持平直，手指沿前臂方向伸直。
calibration-mounting-toes = 腳趾伸直貼地，不要蜷曲。
glove_calibration-title = 手套校正
glove_calibration-prepare = 請先執行完整重置，再校正手指配戴方向。接下來的兩個步驟會同時記錄所有正在追蹤的手。
glove_calibration-trackers = 同一隻手需要手腕和至少一個指節的追蹤資料。請檢查追蹤器的連線和指派設定。
glove_calibration-open-hint = 第 1 步，共 2 步。張開手，伸直手指，保持到倒數結束。
glove_calibration-open = 記錄張手姿勢
glove_calibration-fist-hint = 第 2 步，共 2 步。握緊拳頭，保持到倒數結束。記錄成功後會儲存校正結果。
glove_calibration-fist = 記錄握拳姿勢並儲存
glove_calibration-clear-hint = 清除目前使用者雙手的手套校正資料？清除後需要重新記錄兩種姿勢。
glove_calibration-clear = 清除校正
glove_calibration-cleared = 已清除手套校正資料。
glove_calibration-saved = 已套用手套校正。暫時追蹤器的校正僅在本次連線期間有效。
glove_calibration-recapture = 請重新記錄張手姿勢，兩次記錄使用同一組追蹤器。
glove_calibration-bend = 手指彎曲幅度不足。請握緊拳頭後再試一次。
calibration-mounting-front = 正面
calibration-mounting-side = 側面
calibration-mounting-feet_detail = 腳部特寫
calibration-mounting-alignment = 平視前方，不要低頭看腳。雙腳與髖同寬，兩膝間距與雙腳一致，膝蓋朝向腳尖。
calibration-mounting-live = 我的姿勢
calibration-mounting-step_hint = 開始前請面朝前方站立不動。接著筆直向前邁出一步並停下保持靜止，系統將會計算您的追蹤器穿戴方向。
calibration-mounting-step_start = 開始跨步穿戴校準
calibration-mounting-step_canceled = 已取消跨步穿戴校準。
calibration-mounting-step_no_progress = 已請求跨步穿戴校準，目前尚未回報即時進度。
calibration-mounting-manual-no_orientation = 未回報方向
calibration-mounting-manual-hint = 聚焦方向後可使用方向鍵選擇，或直接輸入自訂角度。
calibration-mounting-manual-gamepad_hint = 使用方向鍵或十字鍵選擇方向，確認即可套用。
calibration-mounting-manual-custom_yaw = 自訂偏航角（度）
calibration-mounting-manual-apply = 套用方向
calibration-mounting-manual-keep = 姿勢校正和跨步校正時保留此方向
calibration-mounting-manual-fixed = 方向已固定
calibration-mounting-manual-unfixed = 未固定
calibration-mounting-manual-fixed_hint = 姿勢校準和跨步校準將跳過此追蹤器。
calibration-mounting-manual-unfixed_hint = 下次姿勢校準或跨步校準可更新此朝向。
calibration-mounting-manual-assign_first = 請先將此追蹤器分配到身體部位，再調整配戴朝向。
calibration-mounting-manual-lock_current = 固定目前朝向
calibration-mounting-manual-unlock = 解除固定
calibration-mounting-manual-unavailable = 此工作階段不支援變更穿戴方向。
calibration-mounting-manual-save_error = 無法儲存穿戴方向。
calibration-mounting-select_error = 無法選擇穿戴校準方式。
tracker-detail-unavailable = 追蹤器已不可用
tracker-detail-hardware_radio = 硬體與無線資訊
tracker-detail-voltage = 電池電壓
tracker-detail-charging = 充電中
tracker-detail-rssi = 訊號強度 (RSSI)
tracker-detail-mcu = 微控制器 (MCU)
tracker-detail-enable_mag_first = 請先在「追蹤器」設定中啟用磁力計。
tracker-detail-save_offset = 儲存偏移
tracker-detail-forget_unavailable = 不支援移除 Wi-Fi 裝置。
tracker-detail-extra_unavailable = 其他追蹤器控制項不可用。
tracker-detail-info_error = 無法載入追蹤器資訊。
tracker-detail-telemetry_error = 無法載入追蹤器遙測資料。
dongle-detail-unavailable = 接收器已不可用
dongle-detail-save_name = 儲存名稱
dongle-detail-rename_unavailable = 不支援重新命名此接收器。
dongle-detail-info_error = 無法載入接收器資訊。
dongle-detail-paired_unavailable = 已配對追蹤器詳細資訊不可用。
dongle-detail-telemetry_error = 無法載入接收器遙測資料。
dongle-detail-tracker_details = 追蹤器詳細資訊
firmware-update-title = 韌體更新
firmware-update-description = 透過 Wi-Fi 或 USB 更新相容的追蹤器。在更新完成前，請保持裝置供電並維持連線。
firmware-update-unavailable = 此主機不支援韌體更新。
firmware-update-available = 可用更新
firmware-update-checking = 正在檢查已連線追蹤器的相容版本…
firmware-update-none = 已連線的追蹤器沒有可用的相容更新。
firmware-update-local_file = 選擇本機韌體 (.bin)…
firmware-update-local_selected = 已選擇映像檔：{ $name }
firmware-update-unknown_version = 未知版本
firmware-update-version_change = { $current } → { $available }
firmware-update-queue_selected = 加入更新佇列
firmware-update-queue_title = 更新佇列
firmware-update-retry = 重試
firmware-transport-ota = ESP OTA（TCP 連接埠 { $port }）
firmware-transport-serial = 序列埠（{ $port }）
firmware-stage-queued = 排隊中
firmware-stage-downloading = 正在下載韌體
firmware-stage-connecting = 正在連線
firmware-stage-authenticating = 正在驗證
firmware-stage-waiting-for-bootloader = 正在等待啟動載入程式
firmware-stage-uploading = 正在上傳
firmware-stage-verifying = 正在驗證韌體
firmware-stage-rebooting = 正在重新啟動追蹤器
firmware-stage-provisioning = 正在設定 Wi-Fi
firmware-stage-complete = 已完成
firmware-stage-failed = 失敗
firmware-tool-intro = 為您的追蹤器開發板和 IMU 建置或選擇韌體，然後透過支援的連線方式燒錄。
firmware-tool-unavailable = 此主機不支援韌體建置與燒錄。
firmware-tool-step-configure = 設定
firmware-tool-step-build = 建置
firmware-tool-step-target = 選擇裝置
firmware-tool-step-flash = 燒錄
firmware-tool-current = （目前）
firmware-tool-board_imu = 開發板與 IMU
firmware-tool-loading_sources = 正在載入韌體來源…
firmware-tool-reload_sources = 重新載入韌體來源
firmware-tool-no_sources = 沒有可用的韌體來源。
firmware-tool-choose_source = 選擇韌體來源
firmware-tool-choose_board = 選擇開發板
firmware-tool-choose_imu = 選擇 IMU
firmware-tool-build_button = 建置韌體
firmware-tool-select_local_bin = 選擇本機 .bin 映像檔…
firmware-tool-back_configure = 返回設定
firmware-tool-retry_build = 重試建置
firmware-tool-choose_device = 選擇裝置
firmware-tool-built_image = 已建置映像檔：{ $label }
firmware-tool-no_targets = 找不到相容的目標裝置。請透過 USB 連接開發板，或開啟支援 OTA 的追蹤器。
firmware-tool-boot_button_hint = 燒錄前請使用開發板上的 Boot 按鈕進入啟動載入模式。
firmware-tool-unknown_board_hint = 無法透過此連接埠偵測開發板型號。請確認已連接的開發板與映像檔相符。
firmware-tool-wifi_after_flash = 燒錄後設定 Wi-Fi
firmware-tool-wifi_usb_hint = 憑證僅透過 USB 傳送至追蹤器，不會傳送給建置服務。
firmware-tool-keep_powered = 燒錄期間請保持裝置供電並維持連線。
firmware-tool-change_config = 變更設定
firmware-tool-flash_wifi = 透過 Wi-Fi 燒錄
firmware-tool-flash_usb = 透過 USB 燒錄
firmware-tool-retry_flash = 重試燒錄
firmware-tool-build_another = 建置其他映像檔

# Diagnostic charts

charts-history_window = 歷史時間視窗
charts-now = 現在
charts-no_samples = 此時間視窗內無取樣資料
charts-latest_samples = 最新取樣
charts-seconds_ago = { $seconds } 秒前
charts-telemetry_unavailable = 即時遙測不可用
charts-telemetry_waiting = 正在等待追蹤器遙測資料
charts-receiver_unavailable = 接收器遙測不可用
charts-receiver_waiting = 正在等待接收器遙測資料
charts-rotation_euler = { $label }（歐拉角）
charts-gyro_mag = 陀螺儀 / 磁力計
charts-radio_rssi_loss = 無線 RSSI / 掉包率
charts-min_max = 最小/最大
charts-series_loss = 遺失率
charts-column_gap = 封包間隔
charts-packet_gaps = 封包間隔與遺失
charts-no_receiver_history = 無接收器歷史紀錄
charts-no_gaps = 此時間視窗內未觀測到封包間隔
charts-gaps_summary = 此視窗內共 { $count } 次間隔 · 短條：延遲 · 長條：遺失
charts-packets_dropped = 遺失 { $count } 個
charts-no_confirmed_loss = 無確認封包遺失
charts-gap_timeline_label = 封包間隔時間軸。使用方向鍵檢視事件。
charts-observed_outage = 觀測到中斷
tracker-detail-assign_error = 無法變更追蹤器指派。
tracker-detail-mag_error = 無法變更磁力計使用設定。
tracker-detail-offset_error = 無法儲存骨骼偏移。
tracker-detail-forget_error = 無法移除該 Wi-Fi 追蹤器。
tracker-detail-mag_unsupported = 此追蹤器沒有磁力計。
dongle-detail-rename_error = 無法重新命名接收器。
calibration-mounting-calibrate_error = 無法校準穿戴方向。
calibration-mounting-full_reset_error = 無法執行完整重設。
calibration-mounting-countdown = 穿戴校準倒數計時
calibration-mounting-stand_upright_hint = 按下前請保持直立並面向正前方。
calibration-proportions-autobone = 自動微調 (AutoBone，測試版)
settings-reset_default = 重設為預設值
preview-enable_render = 啟用 3D 預覽
preview-hidden_click_to_enable = 點擊以重新啟用 3D 預覽
tracker-rotation-raw = 原始旋轉
tracker-rotation-output = 輸出旋轉
tracker-settings-model_preview-hide = 隱藏
tracker-settings-model_preview-show = 顯示 3D 預覽
widget-skeleton_visualizer-pause = 暫停
widget-skeleton_visualizer-resume = 繼續
onboarding-assign_trackers-undo = 復原
onboarding-assign_trackers-reset_confirm_count = 將會取消指派全部 { $count } 個已指派的追蹤器。您可在重設後立即點擊「復原」來恢復。
onboarding-assign_trackers-reset_undone = 已恢復先前的追蹤器指派。

# SlimeVR Config Import & Serial Console Controls
official-import-title = 從 SlimeVR 匯入
official-import-description = 匯入身體比例、追蹤器分配、配戴方向、持續校正開關和 OSC/VMC 輸出設定。SlimeVR v21 獨立版和 Steam 版請選擇 vrconfig.yml，v22 獨立版請使用包含 global.json 的設定資料夾。
official-import-rescan = 重新掃描
official-import-choose_file = 選擇檔案…
official-import-file_too_large = 所選的設定檔過大，無法讀取。…
official-import-mode-new_profile = 匯入至新設定檔
official-import-mode-new_profile_desc = 建立並切換至獨立的匯入設定檔，而非覆蓋您目前使用中的設定檔。
official-import-profile_name = 新設定檔名稱
official-import-profile_name_placeholder = 已匯入
official-import-detected_heading = 偵測到的 SlimeVR 設定
official-import-detected_scanning = 正在掃描標準 SlimeVR 設定資料夾…
official-import-detected_empty = 在標準位置未偵測到 SlimeVR 設定資料夾。請選擇 vrconfig.yml 或 v22 JSON 檔案，或在下方輸入資料夾路徑。
official-import-badge-classic = vrconfig.yml (格式 { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = 匯入
official-import-path_placeholder = 輸入 vrconfig.yml 或 SlimeVR v22 設定資料夾路徑…
official-import-import_path = 匯入路徑
official-import-summary-height = 身高 { $heightCm } cm（{ $bones } 個自訂骨骼）
official-import-summary-bones_only = { $bones } 個自訂骨骼
official-import-summary-trackers = 已指派 { $assigned }/{ $total } 個追蹤器
official-import-result-title = 已匯入至設定檔「{ $settingsProfile }」與使用者「{ $userProfile }」
official-import-serial-autoscroll = 自動捲動
official-import-serial-copy = 複製
official-import-serial-copied = 已複製
official-import-serial-set_wifi = 設定 Wi-Fi…
official-import-serial-wifi_title = 設定追蹤器 Wi-Fi
official-import-serial-wifi_desc = 透過 USB 序列埠將 Wi-Fi 網路憑證傳送至已連接的 ESP 追蹤器。
official-import-serial-wifi_ssid = 網路名稱 (SSID)
official-import-serial-wifi_password = 密碼

# First-close tray choice & desktop preferences
tray_first_close-title = 關閉 { -app-name }？
tray_first_close-description = 選擇關閉 { -app-name } 視窗時的行為。您之後可在「設定 → 行為 → 關閉行為」中變更。
tray_first_close-minimize = 最小化至系統匣
tray_first_close-quit = 結束 { -app-name }
tray_first_close-remember = 記住我的選擇
settings-interface-behavior-close_behavior = 關閉行為
settings-interface-behavior-close_behavior-description = 選擇按下主視窗關閉按鈕時的動作。
settings-interface-behavior-close_behavior-ask = 每次詢問
settings-interface-behavior-close_behavior-minimize = 最小化至系統匣
settings-interface-behavior-close_behavior-quit = 直接結束
settings-sidebar-about = 關於
settings-sidebar-about_updates = 關於與更新
settings-about-description = 專案資訊、應用程式更新、建置資訊、免責聲明與開源授權。
settings-about-project = 專案
settings-about-build_time = 建置時間
settings-about-git_sha = 建置提交 (SHA)
settings-about-disclaimer-title = 免責聲明
settings-about-disclaimer-body = { -app-name } 是基於 SlimeVR Server 重寫、修改並更名的第三方版本。本專案與 SlimeVR 無隸屬關係，也未獲其認可或支援。SlimeVR 不對本版本出現的問題負責。如遇問題，請向本專案回報。相關名稱及商標歸各自擁有者所有。
settings-interface-behavior-gamepad_navigation = 遊戲手把導覽
settings-interface-behavior-gamepad_navigation-description = 允許已連線的遊戲手把導覽 { -app-name } 介面。
settings-sidebar-maintenance = 附加元件維護
settings-maintenance-description = 管理 SteamVR 驅動程式、控制器快捷鍵和維護工具。
settings-maintenance-driver-title = SteamVR OpenVR 驅動程式
settings-maintenance-driver-update_failed_title = SteamVR OpenVR 驅動程式註冊失敗
settings-maintenance-driver-update_running = 結束 SteamVR 後，選取「{ firmware_tool-retry }」以安裝與目前版本的 { -app-name } 相符的驅動程式。
settings-maintenance-driver-update_missing = 未偵測到 SteamVR 設定。請先啟動一次 SteamVR，結束後選取「{ firmware_tool-retry }」，以便 { -app-name } 註冊驅動程式。
settings-maintenance-driver-update_failed = { -app-name } 無法更新 SteamVR 驅動程式。
settings-maintenance-driver-update_ignore = 忽略
settings-maintenance-driver-update_ignore_hint = 如果暫時不需要使用 SteamVR（例如搭配一體機透過 OSC 使用），可以選取「{ settings-maintenance-driver-update_ignore }」略過驅動程式註冊。之後可隨時在「{ navbar-settings } → { settings-sidebar-maintenance }」中點選「{ settings-maintenance-driver-register }」手動註冊。
settings-maintenance-driver-description = 無需系統管理員權限，即可管理內建的 { -bundled-driver-name } 驅動程式，並在 { -bundled-driver-name } 與 SlimeVR 驅動程式之間切換。
settings-maintenance-steamvr-runtime = SteamVR 執行階段
settings-maintenance-driver-rust = 內建驅動程式（{ -bundled-driver-name }）
settings-maintenance-driver-official = SlimeVR 驅動程式
settings-maintenance-driver-conflict = 同時啟用了 { -bundled-driver-name } 與 SlimeVR 驅動程式。請切換為其中之一，以免產生重複的虛擬追蹤器。
settings-maintenance-driver-actions = 驅動程式操作
settings-maintenance-driver-actions-description = 若 SteamVR 目前正在執行，變更將於重新啟動 SteamVR 後生效。
settings-maintenance-driver-register = 註冊並啟用
settings-maintenance-driver-unregister = 取消註冊
settings-maintenance-driver-registered = 已註冊
settings-maintenance-driver-version_bundled = 隨附 v{ $version }
settings-maintenance-driver-version_mismatch = 已註冊 v{ $registered } · 隨附 v{ $bundled }
settings-maintenance-driver-register_only = 註冊
settings-maintenance-driver-flatpak = 應用程式啟動時會為原生版 Steam 和 Flatpak 版 Steam 註冊驅動程式。取消註冊可停止自動註冊。再次註冊可恢復自動註冊。
settings-maintenance-driver-possible_conflict = { -bundled-driver-name } 與 SlimeVR 驅動程式均已註冊。請在 SteamVR 中只啟用其中一個，以免產生重複的追蹤器。
settings-maintenance-driver-switch_rust = 使用 { -bundled-driver-name }
settings-maintenance-driver-switch_official = 切換至 SlimeVR 驅動程式
settings-maintenance-state-running = 執行中
settings-maintenance-state-not_running = 未執行
settings-maintenance-state-enabled = 已啟用
settings-maintenance-state-disabled = 已停用
settings-maintenance-state-blocked = 已封鎖
settings-maintenance-state-not_installed = 未安裝
settings-maintenance-bindings-title = SteamVR 控制器快捷鍵
settings-maintenance-bindings-status = 快捷鍵服務
settings-maintenance-bindings-autostart = 隨 SteamVR 自動啟用
settings-maintenance-bindings-autostart-description = 在 SteamVR 的控制器綁定中選擇 { -app-name }，為重置、配戴校正和暫停追蹤指派按鍵。
settings-maintenance-bindings-actions = 進階診斷
settings-maintenance-bindings-start = 啟動
settings-maintenance-bindings-stop = 停止
settings-maintenance-bindings-restart = 重新啟動
settings-maintenance-bindings-disable = 停用
settings-maintenance-bindings-state-running = 執行中
settings-maintenance-bindings-state-waiting_for_steamvr = 等待 SteamVR
settings-maintenance-bindings-state-stopped = 已停止
settings-maintenance-bindings-state-disabled = 已停用
settings-maintenance-bindings-state-failed = 失敗
settings-maintenance-bindings-retry-paused = 已停止自動重試。請重新啟動快捷鍵服務或 SteamVR 後再試。
settings-maintenance-bindings-unresponsive = OpenVR 沒有回應。若持續無回應，請重新啟動 { -app-name }。
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR 未執行。啟動 SteamVR 後，快捷鍵會自動啟用。
settings-maintenance-bindings-feedback-steamvr_required = 如需手動啟用快捷鍵，請先啟動 SteamVR。
settings-maintenance-tools-title = 系統維護工具
settings-maintenance-tools-description = Windows 防火牆例外與 ESP USB 轉序列埠驅動程式需要系統管理員權限，並會在獨立的可見主控台視窗中執行，以避免靜默提權與防毒軟體誤報。
settings-maintenance-tools-external = 外部工具
settings-maintenance-tools-external-description = 啟動隨附的互動式工具主控台，或開啟應用程式資料夾。
settings-maintenance-tools-open_script = 開啟工具主控台
settings-maintenance-tools-open_app_dir = 開啟應用程式資料夾
settings-maintenance-backup-title = 備份與還原
settings-maintenance-backup-mobile_title = 設定備份
settings-maintenance-backup-description = 將設定檔、追蹤器指派與應用程式設定匯出為可攜式 .zip 封存檔，或從先前的備份還原。
settings-maintenance-backup-mobile_description = 從桌面版匯出的可攜式 .zip 備份還原你的設定檔、追蹤器指派與應用程式設定。
settings-maintenance-backup-include_media = 包含 VRM 模型與自訂音效
settings-maintenance-backup-include_media-description = 將已儲存的 VRM 虛擬形象與自訂提示音訊加入備份封存檔（會增加檔案大小）。
settings-maintenance-backup-actions = 設定封存檔
settings-maintenance-backup-actions-description = 還原備份前會先自動儲存一份目前設定的安全副本。
settings-maintenance-backup-export = 匯出備份 (.zip)
settings-maintenance-backup-import = 匯入備份 (.zip)
settings-maintenance-backup-save_title = 匯出設定備份
settings-maintenance-backup-open_title = 匯入設定備份
settings-maintenance-backup-filter = 設定備份 (.zip)
settings-maintenance-backup-too_large = 所選備份超過 { $maxMb } MB 上限。
settings-maintenance-backup-exported = 已將 { $files } 個檔案匯出至 { $path }。
settings-maintenance-backup-exported_count = 已匯出設定備份（共 { $files } 個檔案）。
settings-maintenance-backup-import-confirm_title = 還原設定備份？
settings-maintenance-backup-import-confirm_body = 此備份建立於 { $date }（{ -app-name } { $version }），包含 { $files } 個檔案（含 { $media } 個媒體檔案）。還原前將自動備份目前設定。
settings-maintenance-backup-import-confirm_action = 還原備份
settings-maintenance-backup-import-cancel = 取消
settings-maintenance-backup-imported = 已從備份還原 { $files } 個檔案，並已自動儲存原設定的安全副本。
settings-maintenance-backup-imported_partial = 已從備份還原 { $files } 個檔案，但部分本機應用程式儲存空間項目無法還原：{ $error }。已自動儲存原設定的安全副本。
settings-maintenance-unregister_all-title = 取消登錄所有系統整合
settings-maintenance-unregister_all-description = 在移除此安裝前做好準備：取消登錄 SteamVR 驅動程式、停用隨 SteamVR 啟動、關閉登入時啟動，並在安全時清理 Flatpak 主機橋接檔案。你的校準、設定檔與個人資料絕不會被刪除。
settings-maintenance-unregister_all-description_login_only = 在移除此安裝前做好準備：關閉登入時啟動。你的校準、設定檔與個人資料絕不會被刪除。
settings-maintenance-unregister_all-field = 解除安裝前清理
settings-maintenance-unregister_all-field-description = 移除系統與 SteamVR 登錄項目，同時完整保留所有個人資料與設定檔。
settings-maintenance-unregister_all-action = 取消登錄所有整合
settings-maintenance-unregister_all-confirm_title = 取消登錄所有系統整合？
settings-maintenance-unregister_all-confirm_body = 此操作將取消登錄 SteamVR OpenVR 驅動程式、停用隨 SteamVR 啟動、關閉登入時啟動，並在 SteamVR 關閉時移除 Flatpak 主機橋接目錄。你的使用者設定檔、校準與個人資料都會維持不變。
settings-maintenance-unregister_all-confirm_body_login_only = 此操作將關閉登入時啟動。你的使用者設定檔、校準與個人資料都會維持不變。
settings-maintenance-unregister_all-confirm_action = 全部取消登錄
settings-maintenance-unregister_all-success = 已取消登錄所有系統整合。你的設定檔、校準與個人資料未被修改。
settings-maintenance-unregister_all-partial = 部分系統整合無法取消登錄：{ $details }。其餘步驟已完成，且你的個人資料未被修改。
settings-maintenance-unregister_all-failed = 無法取消登錄系統整合：{ $details }。你的設定檔、校準與個人資料未被修改。
settings-maintenance-unregister_all-step-driver = SteamVR 驅動程式
settings-maintenance-unregister_all-step-steamvr_autolaunch = 隨 SteamVR 啟動
settings-maintenance-unregister_all-step-launch_at_login = 登入時啟動
settings-shortcuts-registration_failed = 系統無法註冊一或多個全域快捷鍵。
settings-interface-behavior-start_with_steamvr = 隨 SteamVR 啟動
settings-interface-behavior-start_with_steamvr-description = 將 { -app-name } 註冊為 SteamVR 啟動疊加層應用程式，以便在 SteamVR 啟動時自動啟動。
settings-interface-behavior-close_with_steamvr = 隨 SteamVR 關閉
settings-interface-behavior-close_with_steamvr-description = 在工作階段期間 SteamVR 關閉後，自動結束 { -app-name }。
settings-interface-behavior-steamvr_overlay = SteamVR 覆蓋層應用程式
settings-interface-behavior-steamvr_overlay-description = SteamVR 儀表板會顯示 { -app-name } 的桌面視窗。
settings-interface-behavior-steamvr_tracker_alerts = 追蹤器離線提醒
settings-interface-behavior-steamvr_tracker_alerts-description = 追蹤器離線或重新連線時，在頭戴式顯示器中顯示提醒。
settings-interface-behavior-steamvr_hid_tracker_alerts = 包括 HID 追蹤器
settings-interface-behavior-steamvr_low_battery_alerts = 追蹤器低電量提醒
settings-interface-behavior-steamvr_calibration_guide = VR 校正引導
settings-interface-behavior-steamvr_calibration_guide-description = 在頭戴式裝置中顯示校正步驟。即使關閉覆蓋層應用程式，也可以從桌面啟動校正並在頭戴式裝置中查看引導。

## Windows installer
installer-group-steamvr = SteamVR 整合：
installer-group-system = 系統選項（僅防火牆和 ESP 需要系統管理員權限）：
installer-task-steamvr_keep = 保持現有 SteamVR 驅動程式不變（VR 執行期間安全）
installer-task-steamvr_install = 安裝 / 更新並啟用 { -bundled-driver-name } 驅動程式（若有 SlimeVR 驅動程式則停用）
installer-task-firewall = 新增 / 更新 Windows 防火牆例外
installer-task-esp = 安裝 ESP USB 驅動程式（僅 Wi-Fi 版追蹤器需要，接收器版無需安裝）
installer-uninstall-title = 解除安裝 { -app-name }
installer-uninstall-desc = 請選擇解除安裝 { -app-name } 時要一併清除的附加項目。預設會保留您的個人設定與校準資料。
installer-uninstall-purge-label = 刪除所有個人設定與應用程式資料
installer-uninstall-purge-hint = 將刪除校準設定檔、身體比例、VRM 模型、已安裝外掛以及以下目錄中的本機資料：
installer-uninstall-firewall-label = 移除 { -app-name } Windows 防火牆規則
installer-uninstall-firewall-hint = 需要系統管理員權限確認。拒絕授權不會取消解除安裝。
installer-uninstall-continue = 解除安裝
installer-uninstall-purge-confirm = 確定要永久刪除所有 { -app-name } 設定、校準設定檔、身體比例、VRM 模型與外掛嗎？此操作無法復原。

## Upstream parity & quality additions
settings-serial-clear_pairing = 清除配對
settings-serial-clear_pairing-confirm = 確定要清除「{ $tracker }」上的配對嗎？
settings-serial-clear_pairing-loss = 此裝置上儲存的配對追蹤器綁定將會被清除。
home-sort-label = 排序方式
home-sort-default = 預設（依裝置分組）
home-sort-body_part = 身體部位
home-sort-asc = 升序
home-sort-desc = 降序
tracker-warmup-label = 溫度穩定狀態
tracker-warmup-startup_hold-short = 請保持靜止 ({ $secs }s)
tracker-warmup-startup_hold-detail = 請繼續保持追蹤器靜止 { $secs } 秒，以便開機後陀螺儀零偏穩定。
tracker-warmup-cold_start-short = 低溫冷啟動
tracker-warmup-cold_start-detail = 偵測到低溫冷啟動。請關閉追蹤器，待其回溫至室溫後再重新開機。
tracker-warmup-warming_up-short = 預熱中 ({ $mins }m)
tracker-warmup-warming_up-detail = 溫度穩定性尚未確認（已執行 { $mins } 分鐘）。僅供參考提示，校準不會因此等待。
tracker-warmup-stable-short = 溫度已穩定
tracker-warmup-stable-detail = IMU 溫度已趨於穩定（變化小於 0.5 °C）。僅供參考提示。
settings-osc-vmc-avatar-add = 新增 VRM
settings-osc-vmc-avatar-remove = 移除 { $name }
settings-interface-appearance-date_format = 日期格式
settings-interface-appearance-date_format-description = 控制日誌檢視器、「關於」資訊與韌體建置日期的顯示格式。
settings-interface-appearance-date_format-auto = 自動（{ $sample }）
settings-interface-sounds-custom_title = 自訂提示音效
settings-interface-sounds-custom_description = 為各項提示音效選擇自訂音訊檔案（WAV、OGG、FLAC 或 MP3）。
settings-interface-sounds-default = 內建預設
settings-interface-sounds-choose = 選擇
settings-interface-sounds-preview = 試聽音效
settings-interface-sounds-reset = 重置
settings-interface-sounds-slot-full_reset = 完整重置
settings-interface-sounds-slot-yaw_reset = 偏擺重置
settings-interface-sounds-slot-mounting_reset = 配戴重置
settings-interface-sounds-slot-countdown = 倒數計時提示音
settings-interface-sounds-slot-tracking_pause = 暫停追蹤
settings-interface-sounds-slot-tracking_play = 恢復追蹤
settings-interface-sounds-slot-mew = 重設提示音
tracker-status-fallback = 回退保持
tracker-detail-drift_rate = 偏擺漂移率
tracker-detail-mounting_axis_offset = 安裝軸偏角
tracker-detail-accel_calibration_anomaly = IMU 校準異常
tracker-detail-accel_calibration_anomaly_hint = 靜止時偵測到偏高的線性加速度殘留（加速度計/陀螺儀失配），建議重新對該追蹤器執行校準，或與其他追蹤器互換驗證。
settings-routing-fallback-label = 斷線時保持軀幹與腿部路由輸出
settings-routing-fallback-description = 當同一鏈路仍有線上兄弟追蹤器時，為軀幹與腿部保持 SteamVR 與 VRChat OSC 輸出；手臂與手肘鏈會自動停用回退以交由遊戲 IK 接手。
settings-general-tracker_mechanics-filtering-adaptive_smoothing = 速度自適應平滑
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = 在快速移動時減少平滑延遲，於緩慢移動或靜止時維持穩定濾波。
settings-continuous_calibration-pause_not_upright-label = 非站/坐姿時暫停動態置中
settings-continuous_calibration-pause_not_upright-description = 保留靜止偏擺鎖定，但在跪姿或平躺時暫停移動中的偏擺置中。
settings-sidebar-diagnostics = 連線診斷
settings-diagnostics-description = 檢視目前工作階段的連線健康狀態、取樣率、封包遺失、偏擺漂移與斷線或凍結事件紀錄。
settings-diagnostics-summary-title = 工作階段摘要
settings-diagnostics-uptime = 工作階段時間
settings-diagnostics-active = 作用中追蹤器
settings-diagnostics-fallback = 回退輸出中
settings-diagnostics-drops = 斷線與異常
settings-diagnostics-trackers-title = 追蹤器連線狀態
settings-diagnostics-trackers-empty = 目前工作階段尚未偵測到追蹤器。
settings-diagnostics-unavailable = 目前的主機環境不支援連線診斷。
settings-diagnostics-frozen = 資料凍結
settings-diagnostics-metric-rssi = 訊號 { $value }
settings-diagnostics-metric-ping = 延遲 { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = 遺失 { $value }
settings-diagnostics-tracker-drops = 斷線 { $count } 次
settings-diagnostics-events-title = 工作階段連線事件
settings-diagnostics-events-count = 顯示最近 { $count } 筆事件
settings-diagnostics-events-empty = 目前工作階段未記錄斷線、逾時或凍結事件。
settings-diagnostics-clear_events = 清除事件
settings-diagnostics-reason-disconnected = 已中斷連線
settings-diagnostics-reason-timed_out = 連線逾時
settings-diagnostics-reason-error = 連線錯誤
settings-diagnostics-reason-occluded = 訊號遮蔽
settings-diagnostics-reason-frozen = 旋轉資料凍結
settings-diagnostics-reason-reconnected = 已重新連線
settings-about-licenses-title = 開源授權
settings-about-licenses-description = 檢視本專案授權條款、上游 SlimeVR-Server 版權聲明、內嵌字型與 OpenVR SDK 授權。
settings-about-licenses-show = 檢視授權
settings-about-licenses-group-project = 本專案授權
settings-about-licenses-group-upstream = 上游與第三方授權
settings-about-licenses-copy = 複製
settings-about-licenses-copied = 已複製
settings-about-licenses-close = 關閉
settings-interface-appearance-fallback_font = 自訂回退字型
settings-interface-appearance-fallback_font-description = 以逗號分隔的字型名稱，在主介面字型缺字時依序回退。留空則使用預設回退堆疊。
settings-interface-appearance-fallback_font-placeholder = 例如 Sarasa Gothic TC, Microsoft JhengHei UI
linux_udev-banner-title = 未偵測到 Linux USB / HID udev 規則
linux_udev-banner-description = 缺少 /etc/udev/rules.d 權限規則時，SlimeNRF 接收器與 USB 追蹤器可能無法正常開啟。
linux_udev-banner-show_steps = 檢視安裝指令
linux_udev-banner-hide_steps = 收起指令
linux_udev-banner-dismiss = 忽略
settings-section-prev = 上一欄設定
settings-section-next = 下一欄設定
settings-pull_next-hint = 繼續上拉切換至 { $section }
settings-pull_next-release = 放開切換至 { $section }
settings-pull_prev-hint = 繼續下拉切換至 { $section }
settings-scroll_prev-hint = 繼續向上捲動切換至 { $section }
settings-scroll_next-hint = 繼續向下捲動切換至 { $section }
android-notification-connected = 已連線 { $count } 個追蹤器
android-notification-idle = 未連線追蹤器 · 背景執行中
android-notification-exit = 結束
android-notification-permission-title = 背景通知權限
android-notification-permission-desc = 允許通知後，{ -app-name } 在背景執行時會在 Android 通知列顯示已連線追蹤器數量與「結束」按鈕。
android-notification-permission-status-granted = 已允許
android-notification-permission-status-default = 未授權
android-notification-permission-status-denied = 已拒絕
android-notification-permission-request = 允許通知
android-notification-permission-open_settings = 開啟應用程式設定
tracker-status-ok-resting = 已連線（靜置中）
tracker-status-ok-entering_sleep = 已連線（即將休眠）
tracker-status-ok-calibrating = 已連線（校準中）
tracker-firmware-section-title = 韌體狀態
tracker-firmware-tracker_rest = 追蹤器靜止
tracker-firmware-fusion_rest = 融合靜止
tracker-firmware-power = 電源事件
tracker-firmware-calibration = 校準狀態
tracker-firmware-rest-rest = 靜置
tracker-firmware-rest-not_rest = 運動
tracker-firmware-rest-unknown = 未知
tracker-firmware-fusion_rest-rest_detected = 靜止
tracker-firmware-fusion_rest-not_rest_detected = 運動
tracker-firmware-fusion_rest-unknown = 未知
tracker-firmware-fusion_rest-unavailable = 不可用
tracker-firmware-power-will_wom = 即將進入運動喚醒
tracker-firmware-power-will_wom_forced = 即將進入運動喚醒（強制）
tracker-firmware-power-will_shutdown = 即將關機
tracker-firmware-power-boot = 已啟動
tracker-firmware-power-wake = 已喚醒
tracker-firmware-power-will_reboot = 即將重啟
tracker-firmware-power-wom_cancelled = 休眠取消
tracker-firmware-power-watchdog_reset = 看門狗重置
tracker-firmware-cal-kind-imu_zro = IMU 零偏
tracker-firmware-cal-kind-accel_poses = 加速度六面
tracker-firmware-cal-kind-mag_manual = 磁力計手動
tracker-firmware-cal-kind-mag_online = 磁力計線上
tracker-firmware-cal-kind-gyro_sens = 陀螺儀靈敏度
tracker-firmware-cal-kind-tcal_boot = 溫補開機
tracker-firmware-cal-kind-tcal_runtime = 溫補執行
tracker-firmware-cal-event-accepted = 已受理
tracker-firmware-cal-event-begin = 已開始
tracker-firmware-cal-event-step = 進行中
tracker-firmware-cal-event-end = 已結束
tracker-firmware-cal-event-rejected = 已拒絕
tracker-firmware-cal-outcome-success = 成功
tracker-firmware-cal-outcome-failed = 失敗
tracker-firmware-cal-outcome-cancelled = 已取消
tracker-firmware-cal-outcome-skipped = 已略過
tracker-firmware-cal-outcome-unknown = 未知
charts-avg = 均值
charts-radio_window = 無線歷史時間視窗
common-unavailable = 無法使用
settings-continuous_calibration-bypass-label = 略過調整
settings-continuous_calibration-bypass-description = 暫停套用和更新修正值，方便比較校正前後的姿態。已有的修正值會保留。
settings-continuous_calibration-status-badge-bypassed = 已略過
settings-continuous_calibration-status-text-bypassed = 目前不套用航向修正，已有的修正值保持不變。
settings-continuous_calibration-tracker-bypassed = 已略過
tracker-continuous_calibration-bypassed = 持續校正已略過
home-continuous_calibration_bypassed_banner = 持續校正已略過調整 — 點擊前往管理
tracker-firmware-fusion_backend-unknown = 融合
game-offsets-title = 遊戲偏移
game-offsets-tab-proportions = 1. Game proportions
game-offsets-tab-points = 2. Binding points
game-offsets-turn-on = Turn on
game-offsets-enable-layer = Enable layer
game-offsets-tip-leg = 建議優先微調腳踝高度（通常往負方向）與腳踝前後偏移；模型大腿偏長時可調低膝蓋高度。
game-offsets-tip-torso = 建議優先調整軀幹比例（常見範圍為 80% 到 90%），再依需求微調胸部前後位置。
game-offsets-tip-arm = Raise the elbow to shorten the upper arm without moving the wrist.
game-offsets-tip-hip = Move the hip point up or forward with positive values.
game-offsets-tip-chest = Move the chest point forward if it sits inside the avatar.
game-offsets-tip-knee = Positive height moves the point toward the hip.
game-offsets-tip-foot = Positive values move the point up or toward the toes.
game-offsets-tip-elbow = Positive height moves the point toward the shoulder.
game-offsets-workflow = 1. Align trackers → 2. Calibrate → 3. Sit or squat
game-offsets-modes-conflict = Review settings
game-offsets-modes-ok = Recommended
game-offsets-modes-unknown = Not read
game-offsets-description = 開啟後，拖曳滑桿即可即時調整遊戲中的追蹤點。取消或離開此頁會還原已儲存的值。
game-offsets-enabled = 啟用遊戲偏移
game-offsets-foot-anchor = 腳部輸出錨點
game-offsets-foot-anchor-desc = 選擇 SteamVR 與 VRChat 腳部追蹤點在足部的位置。即使關閉遊戲偏移也會生效，更改後需在遊戲中重新校準。
game-offsets-foot-anchor-instep = 腳背近腳踝
game-offsets-foot-anchor-ankle = 腳踝中心（推薦）
game-offsets-foot-anchor-classic = 經典前腳掌（SlimeVR）
game-offsets-edit = 調整遊戲偏移
game-offsets-hip = 臀部
game-offsets-chest = 胸部
game-offsets-knee = 膝部
game-offsets-elbow = 肘部
game-offsets-foot = 腳部
game-offsets-link = 左右連動
game-offsets-up = 上下偏移
game-offsets-forward = 前後偏移
game-offsets-knee-hint = 上下偏移為正時靠近臀部，兩軸隨大腿轉動。
game-offsets-elbow-hint = 上下偏移為正時靠近肩部，兩軸隨上臂轉動。
game-offsets-foot-hint = 從腳部骨段末端起算，正值會讓追蹤點往腳背上方或腳尖移動。
game-offsets-torso-hint = 正值會讓追蹤點沿軀幹向上或向前移動。
game-offsets-reset = 重置目前的點
game-offsets-reset-pair = 重置兩側
game-offsets-apply = 儲存偏移
game-offsets-original = 原始點
game-offsets-draft = 預覽點
game-offsets-live = 即時
game-offsets-front = 正面
game-offsets-side = 側面
game-offsets-lift = 抬膝
game-offsets-example = 範例姿勢
game-offsets-detail = 局部放大
game-offsets-unrouted = 此點未指派給任何遊戲輸出
game-offsets-invalid = 請輸入 −{ $cm } 到 +{ $cm } 公分之間的數值。
game-offsets-failed = 無法套用偏移，請重試。
game-offsets-unavailable = 連線至追蹤伺服器後即可調整偏移。
game-offsets-saved = 已儲存偏移，啟用後才會套用至遊戲。
game-offsets-recalibrate = 位置已變更，請在遊戲中重新校正全身追蹤。
game-offsets-dirty = 有未儲存的變更
game-offsets-pick = 請選取骨架上的追蹤點，或使用上方的按鈕。
game-offsets-proportions-enabled = 遊戲內身體比例
game-offsets-points-enabled = 綁定點偏移
game-offsets-chain = 遊戲內骨架
game-offsets-arm = 手臂比例
game-offsets-arm-length = 手臂總長
game-offsets-elbow-shift = 手肘位置
game-offsets-arm-hint = 適用於 VRChat 的 Height 模式。設為正值時，上臂縮短，前臂等量延長，手腕位置不變。
game-offsets-arm-saved = 已儲存：{ $percent }%
game-offsets-arm-reset = 重置手臂比例
game-offsets-leg = 腿部比例
game-offsets-knee-shift = 膝蓋高度
game-offsets-hip-anchor = 髖部輸出參考
game-offsets-hip-anchor-desc = 0% 腿根中心，50% 骨盆，100% 下腰。超過 50% 後，髖部追蹤點會部分跟隨下腰旋轉。
game-offsets-hip-anchor-legs = 腿根中心
game-offsets-hip-anchor-pelvis = 骨盆
game-offsets-hip-anchor-waist = 下腰
game-offsets-hip-anchor-custom = 自訂
game-offsets-hip-position = 髖部參考位置
game-offsets-chest-anchor = 胸部輸出參考
game-offsets-chest-anchor-desc = 選擇胸部追蹤點的位置後，可單獨調整旋轉權重。
game-offsets-chest-anchor-upper = 上胸
game-offsets-chest-anchor-center = 胸部中心
game-offsets-chest-anchor-lower = 下胸
game-offsets-chest-rotation = 下胸旋轉權重
game-offsets-chest-rotation-desc = 0% 跟隨上胸旋轉，100% 跟隨下胸旋轉。
game-offsets-ankle-mode = 腳踝偏移方式
game-offsets-ankle-mode-desc = 偏移方向預設跟隨小腿。只移動腳部追蹤點時，偏移方向跟隨腳掌，膝蓋位置和腿長不變。
game-offsets-ankle-mode-skeleton = 調整遊戲內骨架
game-offsets-ankle-mode-tracker = 只移動腳部追蹤點
game-offsets-ankle-height = 腳踝高度
game-offsets-ankle-shift = 腳踝前後
game-offsets-leg-length = 腿部總長
game-offsets-leg-hint = 調整腿部總長時，軀幹會相應縮短或伸長，站立眼高不變。降低膝蓋高度（−）適合大腿偏長、小腿偏短的模型，調高（+）相反：雙腳落地時調整膝蓋位置，屈腿或抬腳時同步調整膝蓋與懸空腳踝。腳踝高度和前後的正值分別表示向上和向前偏移。
game-offsets-torso = 軀幹比例
game-offsets-torso-length = 軀幹總長
game-offsets-chest-shift = 胸部長度
game-offsets-shoulder-width = 肩寬
game-offsets-hip-width = 髖寬
game-offsets-chest-shift-hint = 軀幹總長獨立縮放上半身，不改變腿長，可同步微調臀部、膝蓋與腳踝的整體高度，不會額外屈膝。胸部長度為正時延長胸部，等量縮短腰部。
game-offsets-torso-reset = 重置軀幹比例
game-offsets-general = 通用比例
game-offsets-avatar = 此化身的比例
game-offsets-avatar-save = 儲存為此化身專用
game-offsets-avatar-reveal-id = 顯示完整模型 ID
game-offsets-avatar-mask-id = 打碼隱藏模型 ID
game-offsets-avatar-remark = 編輯模型備註
game-offsets-avatar-remark-placeholder = 輸入模型名稱備註（留空清除）
game-offsets-avatar-remark-save = 儲存備註
game-offsets-no-avatar = 未辨識到化身，目前使用通用比例。
game-offsets-clear-avatar = 清除辨識結果
game-offsets-clear-hint = 清除後仍會保留已儲存的設定檔，並繼續偵測化身切換。
game-offsets-discarded = 化身或設定檔已變更，未儲存的修改已捨棄。
game-offsets-edit-general = 編輯通用比例
game-offsets-override-kept = 儲存後，此化身仍會使用專屬比例。
game-offsets-profiles = 已儲存的化身設定檔
game-offsets-empty-profiles = 尚未儲存任何化身設定檔。
game-offsets-copy = 將比例複製到草稿
game-offsets-save-all = 儲存化身專屬與共用設定的變更
game-offsets-shared-dirty = 適用於所有化身的共用設定有未儲存的變更
game-offsets-modes = 上次在 VRChat 中儲存的設定
game-offsets-reread = 重新讀取
game-offsets-modes-hint = 身高模式按真實身高縮放模型（使用者真實身高與模型身高設定會影響垂直映射）。胸部追蹤器的旋轉在三種模式下都生效，只有同時鎖定頭部和髖部（Lock Both）才會採用胸部位置。
game-offsets-status-off = 未開啟
game-offsets-status-active = 已生效
game-offsets-status-layers-off = 圖層已關閉
game-offsets-status-layer-muted = 目前圖層關閉
game-offsets-status-disabled-hint = 遊戲偏移目前未開啟。開啟上方總開關後，調整才會傳送到 SteamVR 或 VRChat。
game-offsets-status-layers-off-hint = 下方的遊戲骨架比例與綁定點偏移均已關閉。
game-offsets-status-layer-muted-hint = 目前所選圖層未開啟，拖曳這些滑桿暫不會影響遊戲輸出。
game-offsets-status-no-route-hint = 如果追蹤點和模型關節對不上，可以微調遊戲偏移。
game-offsets-status-targets = 輸出目標：{ $targets }
game-offsets-scope-general = 目前作用域：通用比例
game-offsets-scope-general-for-avatar = 目前作用域：通用比例（{ $id } 未儲存獨立設定）
game-offsets-scope-avatar = 目前作用域：目前模型獨立比例（{ $id }）
game-offsets-scope-general-overridden = 目前作用域：編輯通用比例（{ $id } 仍使用獨立設定）
game-offsets-vrc-workflow-hint = VRChat 校準順序：先進入全身校準介面（顯示白色追蹤球），拖曳滑桿讓白球貼合模型關節，再確認校準。站立時的靜態偏移會被校準吸收，效果主要體現在坐、蹲、跪等姿態；校準後再調整則會相對已綁定姿態整體偏移。
game-offsets-open_proportions = 手動調整身體比例
game-offsets-leave_title = 有未儲存的遊戲偏移變更
game-offsets-leave_desc = 離開目前檢視會捨棄未儲存的遊戲偏移修改，是否儲存後再切換？
game-offsets-leave_save = 儲存並切換
game-offsets-leave_discard = 捨棄並切換
game-offsets-shared = 所有化身共用圖層開關和腳部輸出錨點。綁定點偏移預設為共用。
game-offsets-avatar-points = 此化身專用綁定點
game-offsets-avatar-points-desc = 只為此化身儲存綁定點偏移。關閉後恢復共用偏移。
game-offsets-leg-reset = 重置腿部比例
game-offsets-leg-adjusted = 已調整{ $side }膝位置
game-offsets-leg-fallback = 無法判斷{ $side }膝位置，沿用原本的膝關節位置。
game-offsets-bend = 屈臂
game-offsets-reach = 伸臂
game-offsets-arm-missing = 未追蹤到{ $side }手腕，沿用原本的手肘位置。
game-offsets-arm-ambiguous = 無法判斷{ $side }肘朝向，沿用原本的手肘位置。
game-offsets-arm-gap = { $side }手腕超出遊戲中手臂的可及範圍 { $cm } 公分，手肘已調至極限位置。
game-offsets-arm-adjusted = 已調整{ $side }肘位置
body-check-title = 在 VR 中檢查骨架
body-check-stop = 停止 VR 檢查
body-check-joint = 關節測量
body-check-mount = 追蹤器位置
body-check-controller = 測量用控制器
body-check-knee = { $side }膝
body-check-ankle = { $side }腳踝
body-check-elbow = { $side }肘
body-check-wrist = { $side }手腕
body-check-hip = { $side }髖關節
body-check-tip = 接觸點（公分）
body-check-axes = 以控制器原點為基準，+X 向右、+Y 向上、+Z 向後。請將白點對準接觸點。
body-check-how = 關閉儀表板，將白點移到關節或追蹤器上，再扣下該控制器的扳機。重新開啟儀表板即可查看測量結果。
body-check-colors = 青色線條代表骨架，琥珀色圓點代表追蹤器的估計位置，綠色圓點代表實測位置。
body-check-live = 即時
body-check-mark = 上次測量
body-check-values = 探針 { $probe } 公分 · 目標 { $target } 公分 · 差值 { $delta } 公分
body-check-save = 儲存追蹤器位置
body-check-clear = 使用估計位置
body-check-saved = 正在使用實測位置
body-check-unavailable = 請使用 Windows 或 Linux 版套件，並啟用 SteamVR 驅動程式。
body-check-waiting = 正在等候 SteamVR 覆蓋層。請啟動 SteamVR 並連接驅動程式。
body-check-head = 正在等候頭戴式顯示器恢復追蹤。請繼續追蹤並檢查 SteamVR 驅動程式。
body-check-hand = 請將選取的控制器移入視野內。
body-check-tracker = 請連接追蹤器，將其指派給此身體部位，並完成重設。
body-check-busy = 請完成校正以繼續 VR 檢查。
body-check-error = 測量失敗。請檢查選取的追蹤器，然後再試一次。
body-check-physical = 實體骨架（青色）
body-check-game = 遊戲內骨架（粉紅色虛線）
body-check-bindings = 綁定點（黃色方塊）
body-check-length-help = 使用同一支控制器的同一個接觸點。量四肢時，標記同側骨段兩端；量寬度時，標記雙肩或兩側髖關節；量軀幹時，標記上胸頂端和骨盆底端（髖部）。
body-check-repeat-help = 每個點測量至少 3 次即可檢查穩定性，取最近 5 次的中位數。測量一律以實體骨架為準。
body-check-single = 單次測量
body-check-repeat = 已複測
body-check-stable = 穩定
body-check-unstable = 測量不一致
body-check-stats = 各端點最少測了 { $count } 次 · 最大差距 { $spread }
body-check-difference = 左右相差 { $delta }
body-check-preview = 在 VR 中預覽身體比例
body-check-preview-help = 青色為目前的骨架，粉紅色為建議的骨架。關閉預覽後會還原遊戲骨架和綁定點的顯示設定。
body-check-marked = 已標記：{ $joints }
body-check-remeasure = 請確認兩個關節的標記位置，再重新測量。
body-check-reset = 清除標記
body-check-confirm = 確認採用建議值，四肢長度同時套用至左右兩側
body-check-apply = 套用身體比例
body-check-applied = 身體比例已更新。
body-check-active = VR 檢查進行中
body-check-panel-tab = VR 檢查
body-check-preview-tab = 3D 預覽
body-check-open-panel = 顯示面板
body-check-hide-panel = 隱藏面板
body-check-distance_breakdown = 3D 距離 { $distance } 公分 · 水平 { $horizontal } 公分
body-check-tape = 自由測距（按住扳機）
body-check-tape-target = 測量目標骨段
body-check-tape-free = 僅自由測距（捲尺）
body-check-tape-live = 測距中（放開扳機鎖定）
body-check-tape-last = 上次測距
body-check-tape-dragging = 拉距中
body-check-tape-axes = 垂直高度差 { $dy } 公分 · 水平距離 { $horizontal } 公分
body-check-tape-history = 最近紀錄
body-check-tape-how = 關閉儀表板，將白點放到起點並按住扳機，移動到終點（如髖寬、肩寬、大腿或小腿兩端）後放開即可測出 3D 直線距離，頭顯內會同步顯示連線與公分讀數。建議先調好手柄接觸點，使白點落在手柄貼靠身體的位置。

## App updates
settings-about-build_number = 建置編號
settings-about-updates-title = 應用程式更新
settings-about-updates-description = 在不中斷追蹤的情況下檢查新的 { -app-name } 版本。
settings-about-source = { -app-name } 原始碼
settings-about-releases = 應用程式發布頁面
settings-about-firmware = SlimeNRF 韌體
settings-about-tracker_source = 追蹤器原始碼
settings-about-receiver_source = 接收器原始碼
settings-about-firmware_releases = 韌體發布頁面
settings-about-link_failed = 無法開啟連結，請改為複製網址。
settings-about-updates-running = 目前執行的版本：{ $version }
settings-about-updates-channel = 訂閱的頻道
settings-about-updates-channel-stable = 穩定版
settings-about-updates-channel-beta = 測試版
settings-about-updates-channel-nightly = 主線版
settings-about-updates-switch = 切換至 { $version }
settings-about-updates-keep = 保留目前版本
settings-about-updates-switch_install = 切換並重新啟動
settings-about-updates-switch_hint = 無論是否切換，都會繼續訂閱 { $channel } 頻道。
settings-about-updates-switch_backup = 舊版可能無法讀取目前的設定。切換前，{ -app-name } 會將設定和設定檔備份至 channel-backups/。
settings-about-updates-channel-deferred = 目前更新完成後將套用頻道切換。
settings-about-updates-auto_check = 啟動時檢查更新
settings-about-updates-auto_check-description = 啟動時自動檢查更新，有新版本時彈窗提醒。
settings-about-updates-distribution = 安裝類型
settings-about-updates-distribution-windows_installed = Windows 安裝程式
settings-about-updates-distribution-standalone = 可攜版壓縮檔
settings-about-updates-distribution-standalone_mixed = 含使用者檔案的可攜資料夾
settings-about-updates-distribution-standalone_readonly = 無法寫入的可攜位置
settings-about-updates-distribution-managed = 套件管理員（{ $format }）
settings-about-updates-managed-system = 系統
settings-about-updates-distribution-mobile = 行動應用程式套件
settings-about-updates-distribution-development = 開發建置
settings-about-updates-distribution-unknown = 手動安裝
settings-about-updates-check = 檢查更新
settings-about-updates-checking = 正在檢查更新…
settings-about-updates-status-unavailable = 此建置未啟用自動更新檢查。
settings-about-updates-status-up_to_date = 目前執行的已是 { $channel } 頻道的最新版本。
settings-about-updates-status-no_platform = { $channel } 頻道已發布 { $version }，但尚未提供適用於此平台的套件。
settings-about-updates-status-available = { $channel } 頻道有新版本 { $version } 可供更新。
settings-about-updates-status-downloading = 正在下載 { $version }…
settings-about-updates-status-ready = 版本 { $version } 已驗證完成，可以安裝。
settings-about-updates-status-installing = 正在準備安裝 { $version } 並重新啟動…
settings-about-updates-status-failed = 更新失敗：{ $reason }
settings-about-updates-notes_title = 版本資訊
settings-about-updates-notes_empty = 此版本未附帶版本資訊。
settings-about-updates-download = 下載更新
settings-about-updates-cancel = 取消下載
settings-about-updates-retry = 重試
settings-about-updates-install_restart = 更新並重新啟動
settings-about-updates-status-unpublished = 已訂閱 { $channel } 頻道，該頻道尚未發布任何版本。
settings-about-updates-status-older = 目前執行的是 { $current }，{ $channel } 頻道提供的是 { $version }。請先備份設定，舊版可能無法讀取這些設定。
settings-about-updates-open_download = 開啟發布頁面
settings-about-updates-wait = 等待下次更新
settings-about-updates-switch_download = 下載切換用的安裝檔
settings-about-updates-android_older = Android 可能會阻擋安裝。請保留目前的應用程式，等待相容的版本。
settings-about-updates-portable_older = 請將壓縮檔解壓縮到新資料夾。
settings-about-updates-manual_mixed = 此資料夾包含封裝壓縮檔以外的額外檔案（{ $files }）。請下載並將 { $version } 解壓縮到新的資料夾，以免覆寫您的檔案。
settings-about-updates-manual_readonly = 應用程式無法在此位置更新。請下載並將 { $version } 解壓縮到可寫入的位置，或以系統管理員權限更新。
settings-about-updates-manual_managed = 請透過 { $format } 更新。
settings-about-updates-manual_unknown = 無法辨識此目錄結構，已停用自動取代。請下載 { $version } 並解壓縮到獨立的資料夾。
settings-about-updates-blocked = 重新啟動以更新前，請先完成進行中的工作：{ $reason }
settings-about-updates-blocker-bvh = 正在錄製 BVH
settings-about-updates-blocker-motion = 正在錄製動作
settings-about-updates-blocker-calibration = 正在校準
settings-about-updates-blocker-firmware = 正在更新韌體
settings-about-updates-blocker-steamvr = SteamVR 工作階段執行中
settings-about-updates-confirm_trackers-title = 重新啟動以安裝 { $version }？
settings-about-updates-confirm_trackers-body = 目前有 { $count } 個追蹤器連線中。更新將暫停追蹤並重新啟動 { -app-name }。
settings-about-updates-confirm_trackers-confirm = 更新並重新啟動
settings-about-updates-confirm_trackers-cancel = 繼續追蹤
settings-about-updates-previous_error-title = 前次更新未能完成
settings-about-updates-previous_error-dismiss = 忽略
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = 已下載 { $received }
settings-about-updates-package_status = 原生外殼 { $shellVersion }（建置 { $shellBuild }）· 更新套件 { $packageVersion }（建置 { $packageBuild }）
settings-about-updates-fast_ota_badge = 快速更新
settings-about-updates-fast_ota_notice = 輕量套件更新，無需執行安裝程式，快速重新啟動即可生效。
settings-about-updates-package_next_launch = 已就緒 — 將於下次啟動時生效。
settings-about-updates-package_ready_notice = 更新套件已下載，下次啟動時將自動生效。
settings-about-updates-staged_package_notice = 來自 { $channel } 頻道的更新套件 { $version } 已下載，將於下次啟動時生效。
settings-about-updates-extensions_staged = 已暫存 { $count } 個擴充功能更新，將於下次啟動時生效。
app_update-title = 軟體更新
app_update-ready-title = 更新已就緒
app_update-target_version = 目標版本 { $version }
app_update-download_size = 需下載 { $size }
app_update-later = 稍後再說
app_update-downloading-heading = 正在下載更新…
app_update-downloading-continue_running = 下載和校驗期間，{ -app-name } 將繼續執行。
app_update-download_background = 背景下載
app_update-ready-question = 是否立即重新啟動並使用新版？
app_update-ready-later_hint = 暫不重新啟動時，已下載的更新會保留，稍後可隨時安裝。
app_update-ready-not_now = 暫不重啟
app_update-restart_later = 稍後重啟
app_update-ready-restart_now = 立即重啟並安裝
app_update-steamvr_deferred_notice = SteamVR 正在執行。{ -app-name } 將立即更新並重新啟動；如需更新 OpenVR 驅動程式，將在關閉 SteamVR 後自動完成。
topbar-update-available = 更新 { $version }
topbar-announcements = 公告中心
topbar-announcements-unread = 公告中心（{ $count } 則未讀）
announcements-title = 公告中心
announcements-unread_badge = { $count } 則未讀
announcements-mark_all_read = 全部標為已讀
announcements-refresh = 重新整理
announcements-close = 關閉
announcements-unread_section = 未讀 ({ $count })
announcements-read_section = 已讀公告 ({ $count })
announcements-collapse = 收合
announcements-expand = 展開
announcements-mark_read = 標為已讀
announcements-read_badge = 已讀
announcements-new_badge = 新
announcements-back = 返回
announcements-empty = 目前沒有公告。
announcements-loading = 正在載入公告…
announcements-error = 無法重新整理公告：{ $error }
announcements-retry = 重試
announcements-category-event = 活動
announcements-category-notice = 通知
announcements-category-update = 更新
announcements-category-maintenance = 維護
announcements-action_error = 無法儲存已讀狀態：{ $error }
settings-sidebar-plugins = 外掛程式
settings-plugins-panels_description = 已啟用外掛程式提供的設定面板。
settings-plugins-panel_error = 外掛程式面板轉譯失敗：{ $error }
settings-plugins-panel_retry = 重試
settings-plugins-page_unavailable = 此外掛程式頁面無法使用。
settings-plugins-page_back = 返回首頁
settings-plugins-enabled = 已啟用
settings-plugins-runtime-title = 已載入的 NSH 擴充功能
settings-plugins-runtime-empty = 此工作階段未載入任何 NSH 擴充功能。
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = 重新整理
settings-plugins-state-running = 執行中
settings-plugins-state-trial = 試用中
settings-plugins-state-incompatible = 不相容
settings-plugins-state-failed = 載入失敗
settings-plugins-state-unknown = 不明
settings-plugins-state-disabled = 已停用
settings-plugins-state-paused = 已暫停
settings-plugins-requires-extension = 已暫停：需要啟用 { $id } 後才能運作。
settings-plugins-state-pending = 下次啟動時生效
settings-plugins-runtime-restart_hint = 安裝、更新、啟用、停用或解除安裝擴充功能將在 { -app-name } 重新啟動後生效。
settings-plugins-runtime-restart = 立即重新啟動
settings-plugins-uninstall = 解除安裝
settings-plugins-uninstall-cancel = 取消
settings-plugins-uninstall-confirm = 解除安裝 { $id }？它的檔案將從這台裝置上刪除。
settings-plugins-install-title = 安裝擴充功能
settings-plugins-install-description = 把簽名的擴充功能套件拖到這裡，或選擇一個檔案。擴充功能能做 { -app-name } 能做的一切，請只安裝你信任的簽署者簽發的套件。確認後立即生效。
settings-plugins-install-drop_hint = 把擴充功能套件（.nshpkg）拖到這裡
settings-plugins-install-choose = 選擇擴充功能套件…
settings-plugins-install-filter = NSH 擴充功能套件（.nshpkg）
settings-plugins-install-confirm = 安裝 { $name }？
settings-plugins-install-confirm_detail = { $id }，版本 { $version }（組建 { $build }）。簽署根 { $signer }。確認後立即生效。
settings-plugins-install = 安裝
settings-plugins-runtime-dev_restart_hint = 請手動重新啟動 { -app-name } 以套用擴充功能變更。
settings-plugins-restart-blocked_update = 請等待應用程式更新完成後再重新啟動。
settings-plugins-state-uninstalling = 重啟後移除
settings-plugins-state-disabling = 重啟後停用
settings-plugins-state-updating = 重啟後更新
settings-plugins-install-too_large = 所選檔案超過 { $maxMb } MiB 套件大小上限。

## Device management
devices-title = Devices
devices-beta-badge = 測試版
devices-beta-notice = 裝置管理目前仍處於測試階段，接收器控制、感測器校正與韌體更新仍在持續完善中。執行刷寫、重設或取消配對前請先確認裝置狀態。
devices-tab-overview = Overview
devices-refresh = Refresh
devices-wifi-connect = Set up Wi-Fi
devices-remote = Remote receivers
devices-console = 裝置主控台
devices-loading = Looking for devices…
devices-empty = No devices found
devices-empty-hint = Connect a receiver or tracker via USB, or set up a Wi-Fi tracker.
devices-receivers = Receivers
devices-missing-receiver = Trackers without a connected receiver
devices-wired = USB devices
devices-direct-usb = Direct USB
devices-wifi = Wi-Fi trackers
devices-external = External trackers
devices-external-hint = These trackers are read-only here. Use the app that provides them to change their settings.
devices-remote-forwarded = Forwarded over the network
devices-details = View details for { $name }
devices-family-custom = SlimeNRF custom
devices-family-v3 = SlimeNRF v3
devices-family-legacy = SlimeNRF legacy
devices-family-usb = SlimeNRF USB
devices-family-wifi = ESP Wi-Fi
devices-family-uf2 = UF2 bootloader
devices-family-opendfu = OpenDFU bootloader
devices-family-external = External
devices-requires-usb = Requires a wired USB connection
devices-requires-desktop = 需要桌面版裝置主控台
devices-unsupported = Device doesn’t support this action
devices-blocked = Blocked by policy
devices-error-busy = The device is busy. Try again when the current task finishes.
devices-error-invalid = Check the values you entered and try again.
devices-error-rejected = The device rejected the request.
devices-error-connection = Couldn’t communicate with the device. Check the connection and try again.
devices-error-cooldown = Wait { $seconds } s before retrying the wireless firmware update.
devices-error-offline = The device is offline. Reconnect it and try again.
devices-error-changed = The device or connection changed. Refresh the list and select the device again.
devices-error-timeout = The device didn’t respond in time. Try again.
devices-error-action = Couldn’t complete the device action.
devices-online-count = Trackers online: { $count }
devices-identify = Identify
devices-identify-all = Identify all ({ $count })
devices-sleep-all = 全部休眠 · 運動喚醒（{ $count } 台在線）
devices-reboot = Restart
devices-reboot-warning = Tracking will pause while receiver { $serial } restarts.
devices-update-mode = Enter update mode
devices-update-mode-warning = Receiver { $serial } will stop receiving tracker data until it leaves firmware update mode.
devices-relay-diagnostics = Request relay diagnostics
devices-clear-all = Clear all pairings
devices-clear-all-warning = Receiver { $serial } will forget all paired trackers. You’ll need to pair them again.
devices-command-sent = Command sent: { $action }
devices-pair = Pair trackers
devices-pair-physical = Use the button on the receiver to start pairing.
devices-pair-clear-only = For this receiver, the app can only clear existing pairings. Use the receiver to pair new trackers.
devices-pair-unavailable = Pairing isn’t available on this receiver.
devices-pair-offline = Reconnect the receiver to pair trackers.
devices-pair-guide = Start pairing on the receiver, then put each tracker in pairing mode.
devices-pair-count = Number of trackers to pair
devices-pair-unlimited = No limit
devices-pair-start = Start pairing
devices-pair-stop = Stop pairing
devices-pair-active = Pairing… Newly paired: { $count }
devices-pair-target = Target: { $count }
devices-pair-slot = Slot { $slot }
devices-pair-identify-slot = Identify tracker in slot { $slot }
devices-pair-completed = Pairing complete
devices-pair-failed = Pairing failed. Check that the receiver is connected and try again.
devices-channel-manage = Channel settings
devices-channel-current = Current channel: { $channel }
devices-channel-advanced = Advanced settings
devices-channel-local = Change only the receiver’s channel
devices-channel-auto = Automatic channel selection
devices-channel-auto-hint = Let the receiver choose a channel automatically.
devices-channel-local-warning = Only the receiver will switch channels. Trackers on the old channel may lose their connection.
devices-channel-coordinated-hint = Channel changes apply to this receiver and its online trackers.
devices-channel-range = Channel number ({ $min }–{ $max })
devices-channel-apply = Apply channel
devices-channel-clear = Clear channel setting
devices-scan-title = Channel scan (RSSI)
devices-scan-warning = Scanning may briefly interrupt tracking on this receiver.
devices-scan-start = Scan channels
devices-scan-failed = Channel scan failed: { $reason }
devices-scan-count = Samples: { $count }
devices-scan-progress = Scanning channel { $channel }
devices-scan-axes = Peak signal strength by channel (dBm)
devices-scan-sample = Channel { $channel }, peak signal strength { $peak } dBm
devices-scan-recommended = Recommended channel: { $channel }
devices-scan-excluded = Excluded channels: { $channels }
devices-scan-apply = Switch to channel { $channel }
devices-scan-traffic = Taller bars indicate stronger signals. Your own trackers can affect the readings.

## Tracker controls
devices-tracker-controls = Tracker controls
devices-tracker-write-only-settings = 追蹤器進階設定（僅傳送）
devices-sleep = 休眠（運動喚醒）
devices-shutdown = 關機
devices-shutdown-warning = 追蹤器將關機進入深度省電狀態並停止傳送資料，需手動重新開機才能恢復追蹤。此指令僅對目前正在工作的追蹤器生效，不會關閉已進入運動喚醒（WoM）休眠的追蹤器；如需關閉，請先喚醒並稍等片刻後再傳送。
devices-wom-minutes = Sleep after inactivity (minutes)
devices-wom-query = Read from tracker
devices-wom-set = Set timeout
devices-wom-reset = Restore default
devices-wom-reset-warning = The tracker will use its default sleep timeout instead of your custom setting.
devices-scan-imu = Rescan motion sensors
devices-fusion-reset = Reset sensor fusion
devices-fusion-reset-warning = { $name } will recalculate its orientation. Tracking may shift briefly.
devices-tracker-reboot-warning = Tracking will pause while { $name } restarts.
devices-tracker-dfu-warning = { $name } will stop tracking and enter firmware update mode.
devices-unpair = Unpair
devices-unpair-warning = { $name } will disconnect from this receiver. Pair it again to resume tracking.
devices-tracker-factory-warning = This will erase the settings and calibration data on { $name }. You’ll need to set it up again.

## Sensor calibration
devices-tab-calibration = Sensor calibration
devices-cal-intro = Choose a tracker to see which calibrations it supports over the current connection.
devices-cal-target = Tracker to calibrate
devices-cal-choose = Choose a tracker
devices-cal-empty = No trackers found. Connect a tracker to get started.
devices-cal-missing = The selected tracker is no longer listed. Choose another tracker.
devices-cal-online = Online
devices-cal-offline = Offline
devices-cal-external = External
devices-cal-usb = Direct USB
devices-cal-wifi = Wi-Fi
devices-cal-wireless = Wireless
devices-cal-managed-elsewhere = Calibrate this tracker in the app that manages it.
devices-cal-reconnect = Reconnect this tracker to calibrate it.
devices-cal-desktop = Use the desktop app’s USB console for these calibrations.
devices-cal-unavailable = Sensor calibration is unavailable on this connection.
devices-cal-requires-usb = Connect the tracker directly to your computer over USB to use these features:
devices-cal-bias = Gyro bias
devices-cal-accelerometer = Accelerometer
devices-cal-rotation = Automatic gyro sensitivity
devices-cal-manual = Manual gyro sensitivity
devices-cal-mag-switch = Magnetometer control
devices-cal-auto-mag = Automatic magnetometer calibration
devices-cal-manual-mag = Manual magnetometer calibration
devices-cal-temperature = T-Cal settings
devices-cal-heating = Heated T-Cal
devices-cal-curves = Temperature curves
devices-cal-batch = Gyro bias calibration for multiple trackers
devices-cal-batch-still = Place all selected trackers on a stable surface. Keep them still until the last tracker finishes. Each tracker calibrates in turn.
devices-cal-batch-all = Calibrate all
devices-cal-batch-selected = Calibrate selected ({ $count })
devices-cal-queued = Queued
devices-cal-idle = Not started
devices-cal-preparing = Preparing
devices-cal-sent = Request sent
devices-cal-usb-sent = Request sent over USB
devices-cal-received = Receiver acknowledged the request
devices-cal-accepted = Tracker accepted the request
devices-cal-phase = Calibrating · Phase { $phase } · Detail { $detail }
devices-cal-applied = Calibration applied
devices-cal-heat-applied = Temperature model applied in memory. Saving is still pending.
devices-cal-complete = Done
devices-cal-storage-warning = Calibration applied, but the tracker couldn’t save it.
devices-cal-save-failed = The tracker couldn’t save the calibration.
devices-cal-rejected = Tracker declined the calibration request.
devices-cal-failed = Calibration failed.
devices-cal-uncertain = Couldn’t confirm the calibration result.
devices-cal-request-failed = Couldn’t send the request. Check the tracker connection and try again.
devices-cal-poll-error = Couldn’t read the latest calibration progress.
devices-cal-stop-error = Couldn’t stop monitoring calibration.
devices-cal-stop = Stop monitoring
devices-cal-stop-batch = Stop monitoring and skip the rest
devices-cal-stopped = Monitoring stopped. The tracker may still be calibrating.
devices-cal-dismiss = Dismiss
devices-cal-start = Start calibration
devices-cal-zro = Gyro zero-rate offset (ZRO)
devices-cal-still = Place the tracker on a stable surface before starting. Keep it still until calibration finishes.
devices-cal-accel = Accelerometer calibration (18 poses)
devices-cal-accel-guide = 任選 18 個不同的朝向，順序不限，例如 6 個面和 12 條邊。每次保持靜止，等追蹤器記錄後再換姿勢。
devices-cal-poses = { $count } of 18 poses
devices-cal-hold = Keep the tracker still.
devices-cal-gyro = Gyro sensitivity
devices-cal-gyro-axis = Gyro sensitivity · { $axis } axis
devices-cal-board-axis = Use the X, Y and Z axes on the circuit board, regardless of how you wear the tracker. Calibrate one axis at a time.
devices-cal-revolutions = Full turns
devices-cal-spin = Keep the tracker still until prompted. Rotate it around the { $axis } axis in one direction for { $count ->
    [one] one full turn
    *[other] { $count } full turns
    }, then hold it still again.
devices-cal-turn-range = Enter a whole number from 1 to 100.
devices-cal-rotate-now = Start rotating the tracker now.
devices-cal-next-axis = Select { $axis } axis
devices-cal-offsets = Enter the angular error for X, Y and Z in hundredths of a degree (1 = 0.01°). Use whole numbers from −32768 to 32767. All three values apply together.
devices-cal-gyro-apply = Apply offsets
devices-cal-gyro-reset = Reset gyro sensitivity
devices-cal-gyro-reset-warning = This clears the sensitivity adjustments for all three axes.
devices-cal-switch-note = If the tracker doesn’t report a setting, the switch shows your last choice. You can still select “Turn off” when the current state is unknown.
devices-cal-send-off = Turn off
devices-cal-mag = Magnetometer calibration
devices-cal-mag-toggle = Use magnetometer
devices-cal-mag-auto = Calibrate magnetometer automatically
devices-cal-mag-guide = Move away from magnets and metal objects. Start calibration, then slowly turn the tracker in all directions until calibration finishes.
devices-cal-mag-clear = Clear magnetometer calibration
devices-cal-clear-confirm = Clear calibration
devices-cal-clear-warning = This removes the tracker’s magnetometer calibration. You’ll need to calibrate the magnetometer again.
devices-cal-tcal = Temperature calibration (T-Cal)
devices-cal-compensation = Compensate for temperature changes
devices-cal-auto-sampling = Collect temperature samples automatically
devices-cal-on-boot = Calibrate temperature on startup
devices-cal-heat = Heated T-Cal
devices-cal-heat-confirm = Start heated T-Cal
devices-cal-heat-warning = This experimental calibration heats the tracker. Take it off and leave it still on a stable surface. A wider temperature range doesn’t guarantee better accuracy.
devices-cal-read-curve = Read temperature curves
devices-cal-curve-summary = { $min }–{ $max } °C · Samples: { $count }
devices-cal-curve-axis = { $axis } axis
devices-cal-curve-slope = Slope: { $value } (°/s)/°C
devices-cal-curve-linear-error = Linear fit, sum of squared residuals: { $value }
devices-cal-curve-mls-error = MLS fit, sum of squared residuals: { $value }
devices-cal-curve-bias = Bias range: { $value } °/s
devices-cal-curve-raw = Measured bias
devices-cal-curve-linear = Linear fit
devices-cal-curve-mls = Moving least squares (MLS)
devices-cal-curve-extension = Extrapolation
devices-cal-curve-empty = No temperature samples to plot.
devices-cal-export-svg = Export as SVG
devices-cal-exported = Temperature curves exported.
devices-cal-curve-export-error = Couldn’t save the SVG file. Choose another location and try again.
devices-cal-battery = Battery calibration
devices-cal-reset = Reset calibration
devices-cal-reset-confirm = Reset selected calibrations
devices-cal-reset-warning = This clears the following calibration data on the tracker: { $scopes }. You can’t undo this.
devices-cal-confirm-target = { $name }: { $action }?
devices-cal-cancel = Cancel

## Firmware updates
devices-tab-firmware = Firmware update
devices-fw-refresh-error = Couldn’t refresh the device list or update queue. Try refreshing again.
devices-fw-wired-only = This receiver requires a USB connection for firmware updates. Use OpenDFU.
devices-fw-desktop = Use the desktop app to update firmware over USB.
devices-fw-empty-queue = No updates in the queue.
devices-fw-files = Firmware files
devices-fw-cancel = Cancel
devices-fw-cancelled = Cancelled
devices-fw-activation = Firmware activation hasn’t been confirmed. Check the version after the device restarts.
devices-fw-reconcile = Check activation again
devices-fw-uf2-unverified = The UF2 drive disconnected before the copy could be confirmed. Check the firmware version after restart.
devices-fw-wireless = Wireless updates
devices-fw-application = Application firmware
devices-fw-bootloader = Bootloader
devices-fw-caution = Caution
devices-fw-boot-caution = Update the bootloader one device at a time. Check the board model before choosing a file.
devices-fw-wireless-empty = No connected devices support this type of wireless update.
devices-fw-receivers = Receivers
devices-fw-trackers = Trackers
devices-fw-order = Trackers update first, then receivers.
devices-fw-unknown-board = Unknown board
devices-fw-wifi-single = Update one Wi-Fi tracker at a time using a .bin file.
devices-fw-via = Via receiver { $serial }
devices-fw-missing = No firmware file selected for this device
devices-fw-local-single = Choose one local file…
devices-fw-local-batch = Match local files to devices…
devices-fw-mixed = For different board models or device types, choose the files together to match each device.
devices-fw-ambiguous = Multiple files match { $device }. Choose just one for this device.
devices-fw-skipped = Skipped { $name }: no selected device matches this file.
devices-fw-wifi-bin = The download contains no .bin file for a Wi-Fi update.
devices-fw-channel = Update channel
devices-fw-channel-release = Releases
devices-fw-channel-trackerCi = Tracker CI builds
devices-fw-channel-receiverCi = Receiver CI builds
devices-fw-channel-bootloaderRelease = Bootloader releases
devices-fw-channel-bootloaderCi = Bootloader CI builds
devices-fw-check = List available versions
devices-fw-no-versions = No versions found on this channel.
devices-fw-version = Version
devices-fw-file = Firmware file
devices-fw-search = Search by file name
devices-fw-matching = Only show file names that match the board model
devices-fw-no-files = No files match these filters.
devices-fw-download = Download
devices-fw-use-file = Use this file
devices-fw-ready = Ready: { $ready } of { $selected } selected
devices-fw-review = Review updates
devices-fw-usb-title = USB updates
devices-fw-usb-guide = 請透過 USB 連接裝置。使用 UF2 時，請先進入韌體更新模式（DFU），再等待磁碟機出現。
devices-fw-usb-receiver = Receiver { $serial }
devices-fw-usb-tracker = Tracker { $id }
devices-fw-usb-enter = Enter DFU mode
devices-fw-usb-exit = Exit DFU mode
devices-fw-usb-reboot-warning = Changing modes restarts the device and interrupts tracking. Keep the USB cable connected.
devices-fw-usb-reboot = Restart device
devices-fw-usb-sent = Restart request sent to { $device }.
devices-fw-usb-single = Choose UF2 for this device…
devices-fw-usb-batch = Choose UF2 for a batch…
devices-fw-usb-uf2-only = Choose a .uf2 file for this device.
devices-fw-usb-unconfirmed = The device didn’t confirm the operation. Check its status before trying again.
devices-fw-usb-opendfu = 使用 OpenDFU 時，請讓接收器進入 DFU 模式。確認主機板型號和 USB 連接埠後，選擇對應的 .hex 檔案。
devices-fw-usb-hex = Choose .hex file…
devices-fw-usb-tool = Open serial tool
devices-fw-esp-serial = ESP over serial
devices-fw-batch-preparing = Preparing update
devices-fw-batch-writing = Writing firmware
devices-fw-batch-restarting = Activating firmware
devices-fw-batch-complete = Batch complete
devices-fw-batch-stopped = Batch stopped
devices-fw-batch-stop = Stop batch
devices-fw-batch-safety = Keep each device connected while writing. Stop the batch before connecting any device you don’t want to update.
devices-fw-review-title = Review firmware updates
devices-fw-source-local = Local file
devices-fw-source-release = Release
devices-fw-source-ci = CI build
devices-fw-boot-warning = This replaces the bootloader. The wrong file or a power loss during the update can prevent the device from starting.
devices-fw-batch-warning = This writes the selected firmware to this device, then automatically to each newly connected UF2 device with the same board ID. Stop the batch or leave this tab to end automatic updates.
devices-fw-esp-warning = Check that the .bin file matches the ESP board. Keep the device powered and connected until the update finishes.
devices-fw-batch-confirm = Start batch update
devices-fw-confirm = Queue updates
devices-fw-prepare-error = Couldn’t prepare the firmware update.
devices-fw-direct = Connect the tracker directly to the receiver without a relay, then try again.
devices-fw-cooldown = The previous transfer was stopped. Wait a moment before trying again.
devices-fw-network-error = Couldn’t reach the firmware source. Check your network connection and try again.
devices-fw-retry = Check the device connection and firmware file, then try again.

## Device developer tools
devices-tab-dev-tools = Developer tools
devices-dev-desktop-only = Developer tools are available only in the desktop app.
devices-dev-tab-hidlog = HID packets (.hidlog)
devices-dev-tab-capture = Raw capture (.slimecap)
devices-dev-tab-vqf = Offline VQF replay
devices-dev-hid-pause = Pause updates
devices-dev-hid-resume = Resume updates
devices-dev-hid-export = Export recent logs
devices-dev-hid-start = Start recording
devices-dev-hid-stop = Stop recording
devices-dev-hid-recording = Recording
devices-dev-hid-saved = Saved .hidlog file · Records: { $records } · Reports: { $reports } · Bytes: { $bytes } · Dropped: { $dropped }
devices-dev-hid-serial = Receiver serial number
devices-dev-hid-slot = Tracker slot
devices-dev-hid-all = All
devices-dev-hid-category = Packet type
devices-dev-hid-direction = Direction
devices-dev-hid-slot-error = Enter a whole number from 0 to 255 or leave the slot blank to show all trackers.
devices-dev-hid-counts = Total: { $total } · Dropped: { $dropped }
devices-dev-hid-empty = No packets match the current filters.
devices-dev-raw-source = Receiver
devices-dev-raw-empty = No receivers found
devices-dev-raw-refresh = Refresh
devices-dev-raw-target = Capture from
devices-dev-raw-single = One tracker
devices-dev-raw-all = All paired trackers
devices-dev-raw-slot = Tracker slot
devices-dev-raw-rate = Sample rate
devices-dev-raw-start = Start capture
devices-dev-raw-stop = Stop capture
devices-dev-raw-confirm-title = Capture from all paired trackers?
devices-dev-raw-interruption = Capturing raw data from multiple trackers at high rates temporarily interrupts normal ESB tracking.
devices-dev-raw-confirm = Continue
devices-dev-raw-cancel = Cancel
devices-dev-raw-save = Save raw capture (.slimecap)
devices-dev-raw-samples = Samples: { $count }
devices-dev-raw-track = Preview track
devices-dev-raw-tracks = Tracks: { $count }
devices-dev-raw-gyro = Gyroscope
devices-dev-raw-quaternion = Integrated gyro quaternion
devices-dev-raw-accel = Acceleration
devices-dev-raw-magnitude = Raw acceleration magnitude
devices-dev-raw-temperature = Temperature
devices-dev-raw-vqf = Open in VQF replay
devices-dev-vqf-load = Load recording
devices-dev-vqf-zip = Export CSV and metadata (.zip)
devices-dev-vqf-retry = Retry
devices-dev-vqf-saved = Saved to { $path }
devices-dev-vqf-loading = Loading recording…
devices-dev-vqf-computing = Computing VQF results…
devices-dev-vqf-exporting = Exporting recording…
devices-dev-vqf-track = Replay track
devices-dev-vqf-samples = Samples: { $count }
devices-dev-vqf-frames = Frames: { $frames } · Segments: { $segments }
devices-dev-vqf-metric = Chart metric
devices-dev-vqf-euler = Euler angles
devices-dev-vqf-roll = Roll
devices-dev-vqf-pitch = Pitch
devices-dev-vqf-yaw = Yaw
devices-dev-vqf-gyro-bias = Gyro bias
devices-dev-vqf-temperature = Temperature
devices-dev-vqf-norm = Magnetic field magnitude
devices-dev-vqf-heading = Heading difference
devices-dev-vqf-linear = Linear acceleration magnitude
devices-dev-vqf-still = At rest
devices-dev-vqf-disturbed = Magnetic disturbance
devices-dev-vqf-unavailable = No data for this metric.
devices-dev-vqf-auto = Auto-select A/B
devices-dev-vqf-drift = Calculate interval drift
devices-dev-vqf-continuous = Continuous
devices-dev-vqf-gap = Gap in data
devices-dev-vqf-settings = VQF settings
devices-dev-vqf-import = Import YAML
devices-dev-vqf-preset = Export YAML
devices-dev-vqf-effective = Active profile:
devices-dev-vqf-gyro = Gyro correction
devices-dev-vqf-none = None
devices-dev-vqf-offset = Bias correction
devices-dev-vqf-thermal = Temperature compensation
devices-dev-vqf-accel = Apply accelerometer calibration
devices-dev-vqf-mag = Apply magnetometer calibration
devices-dev-vqf-use-mag = Use magnetometer
devices-dev-vqf-mode9d = Show 9D orientation
devices-dev-vqf-time = Filter time constants
devices-dev-vqf-bias = Gyro bias estimation
devices-dev-vqf-rest = Rest detection
devices-dev-vqf-magnetic = Magnetic disturbance rejection
devices-dev-vqf-apply = Apply settings
devices-dev-vqf-reset = Restore initial settings
devices-fw-opendfu-open = OpenDFU
devices-dev-hid-dir-in = IN
devices-dev-hid-dir-out = OUT

# Device management interactive RSSI, action confirmations, 3D calibration, firmware & dev-tools polish
devices-scan-running = Scanning 2.4 GHz channels…
devices-scan-quiet = Quiet
devices-scan-quiet-limit = Quiet ≤ −85 dBm
devices-scan-moderate = Moderate
devices-scan-strong = Strong interference
devices-scan-inspect = Hover, tap or use ← → to inspect.
devices-scan-channel = Channel #{ $channel } ({ $frequency } MHz)
devices-scan-peak = Peak { $peak } dBm
devices-scan-current = Current
devices-scan-best = Recommended
devices-scan-fill = Click, tap or press Enter to fill.
devices-scan-unmeasured = Not sampled
devices-scan-skipped = Excluded
devices-scan-wifi = Wi-Fi { $channel }
devices-cal-send-on = Turn on
devices-cal-write-only-note = The tracker doesn’t report these settings. Select Turn on or Turn off to send the command.
devices-cal-write-only = The tracker doesn’t report these settings. Highlighted buttons show the last commands sent.
devices-cal-3d-poses = { $covered } / 18 poses
devices-cal-3d-patches = { $percent }% · { $covered } / { $total } patches
devices-cal-3d-turns = { $turns } / { $target } turns
devices-cal-3d-rate = { $rate } °/s
devices-cal-3d-accel-legend = Green: covered · Cyan: holding steady · Gray: pending
devices-cal-3d-mag-legend = 綠色 已涵蓋 · 青色 即時方向與軌跡 · 灰色 待收集
devices-cal-3d-gyro-legend = X 軸 紅色 · Y 軸 綠色 · Z 軸 藍色。開始轉動後，3D 軸會對準實際旋轉方向。
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } 將進入運動喚醒（WoM）休眠，移動後會自動喚醒恢復追蹤。
devices-sleep-all-warning = { $count } 台追蹤器將進入運動喚醒（WoM）休眠，移動後會自動喚醒恢復追蹤。
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = 線上 { $online } · 已選取 { $selected }
devices-fw-select-all = 選取所有線上裝置
devices-fw-clear-selection = 取消全選
devices-fw-reading = 正在讀取韌體資訊…
devices-fw-unavailable = 無法取得韌體資訊
devices-fw-offline = 休眠 / 離線
devices-fw-matched-label = 已匹配
devices-fw-sleeping =
    { $count ->
    [one] 有 1 台追蹤器正在休眠。喚醒後，系統會自動偵測追蹤器，屆時即可進行無線更新。
    *[other] 有 { $count } 台追蹤器正在休眠。喚醒後，系統會自動偵測追蹤器，屆時即可進行無線更新。
    }
devices-fw-receiver-group =
    { $count ->
    [one] Receiver { $serial } · 1 tracker
    *[other] Receiver { $serial } · { $count } trackers
    }
devices-fw-matched = Matched: { $name }
devices-fw-auto-download = Download and match selected devices
devices-fw-download-use = Download and use
devices-fw-matching-boards = Show only matching boards
devices-fw-usb-empty = 請透過 USB 連接已進入 UF2 或 OpenDFU 模式的裝置。
devices-fw-usb-dfu-section = Restart connected devices in DFU mode
devices-fw-esb-ota = ESB OTA
devices-fw-wifi-ota = Wi-Fi OTA
devices-fw-uf2 = UF2
devices-fw-sha256 = SHA-256: { $hash }
devices-dev-hid-show-hex = Show raw hex
devices-dev-hid-copy-packet = Copy packet #{ $seq }
devices-dev-hid-copy-visible = Copy visible packets
devices-dev-hid-copied = Copied
devices-dev-hid-copy-error = Couldn’t copy to the clipboard.
devices-dev-raw-datacollect-hint = Connected receivers: { $serials }. Their current firmware exposes neither the HID 0xFF00 nor Raw CDC capture interface. Flash receiver firmware built with CONFIG_DATA_COLLECT enabled, then refresh.
devices-dev-vqf-frame-a = Frame A
devices-dev-vqf-frame-b = Frame B
devices-dev-vqf-on = On
devices-dev-vqf-off = Off
devices-tab-active = { $label } · 進行中
devices-dismiss = 關閉
devices-row-more = { $name } 的更多操作
devices-pair-slots = 已配對的槽位：{ $used } / { $max }
devices-channel-invalid-range = 請輸入 { $min } 到 { $max } 之間的整數。
devices-channel-invalid-excluded = 接收器已排除頻道 { $channel }。
devices-channel-filled = 已填入頻道 { $channel }。請套用頻道設定以切換頻道。
devices-channel-clear-warning = 這會清除固定頻道設定，改回自動選擇頻道或使用預設頻道。追蹤器可能會短暫斷線後重新連線。
devices-fw-select-first = 請先在左側選取至少一部裝置，再下載並比對韌體。
devices-fw-clear-finished = 清除已完成的項目
devices-fw-active-title = 進行中的韌體更新
devices-fw-group-trackers =
    { $count ->
       *[other] { $count } 台追蹤器
    }
devices-cal-batch-select-all = 全選
devices-cal-batch-clear = 取消全選
devices-cal-batch-progress = 批次進度：{ $current } / { $total } 台
devices-cal-manual-section = 手動調整靈敏度偏移量
devices-cal-mag-disabled-hint = 磁力計目前已關閉。請先開啟磁力計，再進行校準。
devices-cal-3d-idle = 尚未開始 · 開始校準後即會記錄進度
devices-cal-3d-recording = 正在記錄進度
devices-cal-3d-done = 已達到目標涵蓋率
devices-cal-phase-identify = 正在識別追蹤器…
devices-cal-phase-wait-still = 請讓追蹤器保持靜止…
devices-cal-phase-retrim = 正在重新微調感測器…
devices-cal-phase-collect = 正在收集校準樣本…
devices-cal-phase-wait-pose = 請將追蹤器擺成第 { $pose } 個姿勢並保持靜止（共 18 個）
devices-cal-phase-capture-pose = 正在記錄第 { $pose } 個姿勢（共 18 個）…
devices-cal-phase-pose-done = 已記錄 { $count } 個姿勢，共 18 個
devices-cal-phase-retry = 正在重試目前的校準步驟…
devices-cal-phase-wait-rotation = 請開始繞著所選的軸旋轉追蹤器
devices-cal-phase-record-rotation = 正在記錄旋轉資料…
devices-cal-phase-fit = 正在計算校準參數…
devices-cal-phase-freeze = 正在鎖定校準模型…
devices-cal-phase-validate = 正在驗證校準結果…
devices-cal-phase-probation = 正在檢查穩定性…
devices-cal-phase-apply-pending = 正在套用校準結果…
devices-cal-phase-confirm = 正在確認校準結果…
devices-cal-phase-storage = 正在將校準結果儲存至快閃記憶體…
devices-cal-phase-coverage = 正在測量磁場涵蓋率…
devices-dev-hid-paused = 已暫停
devices-dev-hid-clear = 清空清單
devices-dev-hid-reset-filters = 重設篩選條件
devices-dev-hid-cat-pose = 姿態 (pose)
devices-dev-hid-cat-info = 裝置資訊 (info)
devices-dev-hid-cat-status = 狀態 (status)
devices-dev-hid-cat-registration = 註冊 (registration)
devices-dev-hid-cat-command = 指令 (command)
devices-dev-hid-cat-commandAck = 指令確認 (commandAck)
devices-dev-hid-cat-trackerEvent = 追蹤器事件 (trackerEvent)
devices-dev-hid-cat-firmwareInfo = 韌體資訊 (firmwareInfo)
devices-dev-hid-cat-ota = 無線更新 (ota)
devices-dev-hid-cat-console = 主控台 (console)
devices-dev-hid-cat-other = 其他 (other)
devices-dev-raw-recording = 正在擷取資料
devices-dev-raw-copy-path = 複製路徑
devices-dev-raw-slot-paired = 槽位 #{ $slot } · { $name }
devices-dev-vqf-unsaved = 有尚未套用的變更
devices-dev-vqf-discard = 捨棄變更
devices-dev-vqf-yaml-dirty-hint = 匯入或匯出 YAML 前，請先套用或捨棄尚未套用的變更。
devices-dev-vqf-legend-lines = 曲線：
devices-dev-vqf-legend-bands = 區間背景：
devices-pair-full = 所有 { $max } 個槽位均已占用。請先清除此接收器的全部配對以釋放槽位。
devices-pair-identify-hint = 停止配對後即可識別新配對的追蹤器。
devices-channel-use-current = 顯示接收器回報的頻道
devices-cal-retry = 重試
devices-cal-mag-unconfirmed = 追蹤器未確認磁力計設定的變更。請檢查開關狀態後重試。
devices-fw-receiver-selected = 已選取接收器
devices-dev-raw-slot-offline = 槽位 #{ $slot } · { $name }（離線）
devices-dev-raw-disconnected = { $serial } 已中斷連線
devices-dev-raw-manual-slot = 手動輸入槽位
devices-dev-vqf-replace = 載入其他錄製檔案將捨棄尚未套用的 VQF 設定。
devices-dev-vqf-discard-load = 捨棄並載入
devices-fw-cancel-batch = 取消整批更新
devices-pair-target-reached = 已達到目標數量。點擊「停止配對」即可結束。
devices-wifi-forget-warning = 忘記此 Wi-Fi 裝置會移除裝置上的所有感測器，並清除每個感測器已儲存的身體部位指派、佩戴方向與名稱。
devices-shutdown-all = 全部關機（{ $count } 台在線）
devices-shutdown-tracker-warning = { $name } 將關機進入深度省電狀態，需手動重新開機才能恢復追蹤。此指令只會關閉目前正在工作的追蹤器，不會關閉已進入運動喚醒（WoM）休眠的追蹤器；如需關閉，請先喚醒並稍等片刻待其重連後再傳送。
devices-shutdown-all-warning = { $count } 台目前工作的追蹤器將關機進入深度省電狀態，需手動重新開機才能恢復追蹤。已進入運動喚醒（WoM）休眠的追蹤器不會被關閉；如需關閉，請先喚醒並稍等片刻待其重連後再傳送。
devices-receiver-sleep-all-warning = { $receiver }：{ $count } 台在線追蹤器將進入運動喚醒（WoM）休眠，移動後會自動喚醒。
devices-receiver-sleep-one-warning = { $receiver }：{ $name } 將進入運動喚醒（WoM）休眠，移動後會自動喚醒。
devices-receiver-shutdown-all-warning = { $receiver }：{ $count } 台目前工作的追蹤器將關機進入深度省電狀態，需手動重新開機才能恢復追蹤。已進入運動喚醒（WoM）休眠的追蹤器不會被關閉；如需關閉，請先喚醒並稍等片刻待其重連後再傳送。
devices-receiver-shutdown-one-warning = { $receiver }：{ $name } 將關機進入深度省電狀態，需手動重新開機才能恢復追蹤。此指令僅對目前工作的追蹤器生效，已進入運動喚醒（WoM）休眠的追蹤器需先喚醒並等待重連後再傳送。
home-receiver-sleep-all-tooltip = 全部休眠 · 運動喚醒（{ $count } 台在線）
home-receiver-shutdown-all-tooltip = 全部關機 · 深度省電（{ $count } 台在線）
devices-test-mode = 測試模式（固定發包率、不休眠）
devices-test-mode-hint = 讓追蹤器以固定發包率持續發送資料並禁止休眠，直到關閉、重啟或關機。填 0 使用韌體預設的 100 TPS。
devices-test-mode-tps = 目標發包率（TPS，0 為預設）
devices-test-mode-tps-default = 預設 (100)
devices-test-mode-tps-preset = { $tps } TPS
devices-test-mode-enable = 開啟測試模式
devices-test-mode-disable = 關閉測試模式
devices-test-mode-all-policy-note = 選擇「全部追蹤器」會啟用接收器的全域測試策略，後續重連的追蹤器也會自動保持測試模式，直到手動關閉。
devices-tdma = TDMA 時分複用排程
devices-tdma-off-warning = 關閉 TDMA 排程可能會增加無線封包衝突與延遲。
devices-meow = Meow（除錯回應）
devices-batch-commands = 批次與除錯指令
devices-batch-targets = 目標追蹤器
devices-batch-target-all = 全部在線（{ $count } 台）
devices-batch-target-selected = 已選 { $selected } / { $online } 台在線
devices-batch-no-online = 此接收器目前沒有可接收指令的在線追蹤器。
devices-batch-section-power = 電源與運動喚醒
devices-batch-section-debug = 診斷與除錯指令
devices-batch-section-settings = 感測器與溫補設定（僅下發）
devices-batch-section-maintenance = 維護與重設
devices-batch-reboot-warning = { $count } 台追蹤器重啟期間會暫停追蹤。
devices-batch-fusion-warning = { $count } 台追蹤器將重新計算朝向，追蹤姿態可能會短暫偏移。
devices-batch-dfu-warning = { $count } 台追蹤器將停止追蹤並進入韌體更新模式。
devices-batch-wom-reset-warning = { $count } 台追蹤器將恢復預設的運動喚醒休眠逾時。
devices-batch-reset-cal-warning = 將清除 { $count } 台追蹤器上的以下校準資料：{ $scopes }。此操作無法復原。
devices-batch-mag-eligible = 磁力計指令僅會發送給已選中且支援磁力計的追蹤器（目前 { $count } 台可用）。
devices-batch-sent-count = 已向 { $count } 台追蹤器發送「{ $action }」。
devices-batch-partial-failure = 已向 { $ok } / { $total } 台追蹤器發送「{ $action }」。
devices-batch-test-all-sent = 已更新接收器全域測試模式：{ $action }。

settings-plugins-device_action-unknown_actor = 某個擴充套件
settings-plugins-device_action-confirm_title = 允許執行「{ $action }」嗎？
settings-plugins-device_action-confirm_description = { $actor } 要求在 { $target } 上執行「{ $action }」。
settings-plugins-device_action-confirm_allow = 允許

## UI progressive disclosure & guided workflows
devices-more-tools = 更多工具
devices-return-to-detail = 返回 { $name } 詳情
devices-fw-mode-wireless = 無線更新 (OTA)
devices-fw-mode-wired = 有線更新 (USB / DFU)
devices-fw-switch-wired = 改用 USB 有線更新
devices-fw-step-select-devices = 1. 勾選在線裝置
devices-fw-step-choose-firmware = 2. 配對韌體
devices-fw-step-review-queue = 3. 核對並更新
devices-fw-more-sources = 更多來源與進階選項
devices-fw-advanced-options = 進階選項
devices-fw-latest-release = 最新穩定版：{ $version }
devices-fw-bootloader-mode = 更新開機載入程式 (Bootloader，進階)
devices-fw-bootloader-back = 返回應用韌體更新
devices-fw-history = 更新紀錄（{ $count }）
devices-fw-wired-step1 = 1. 連接裝置並進入更新模式
devices-fw-wired-step2 = 2. 選擇韌體
devices-fw-wired-step3 = 3. 寫入與確認
devices-fw-wired-mode-single = 單台裝置更新
devices-fw-wired-mode-batch = UF2 批次連刷（多台追蹤器）
devices-fw-wired-ready-devices = 已進入更新模式的裝置
devices-fw-wired-online-devices = 已透過 USB 連接的裝置（可一鍵進入 DFU）
devices-fw-wired-physical-hint = 若裝置未在線，請接上 USB 線後快速雙擊硬體 Reset 鍵（ESP 主板按住 Boot 鍵插線），等待上方辨識。
devices-fw-wired-waiting-dfu = 已向 { $device } 傳送進入 DFU 指令，正在等待 USB 磁碟或 DFU 連接埠出現…
devices-fw-wired-online-match = 下載並準備刷入
devices-fw-wired-pre-dfu-matched = 已依進 DFU 前的 { $device } 型號自動配對
devices-fw-wired-select-variant = { $board } 對應多個硬體變體，請確認實際型號後再刷入：
devices-fw-wired-batch-count = 本次批次已成功刷入 { $count } 台
devices-fw-wired-batch-next = 可拔下已完成的追蹤器，直接接上下一台進入 UF2 模式的同型號追蹤器。
devices-fw-wired-no-target = 請先在第 1 步連接並選擇已進入更新模式的 USB 裝置。
devices-fw-wired-release-loading = 正在取得最新線上發布版…
devices-fw-wired-select-local = 選擇本地檔案…
devices-cal-recommended-section = 推薦日常校準
devices-cal-advanced-section = 進階與實驗性校準

tracker-detail-core-config = 核心設定
tracker-detail-health-summary = 健康與硬體摘要
tracker-detail-advanced-diagnostics = 進階診斷與即時圖表
tracker-detail-calibrate-accel-cta = 前往校準加速度計
dongle-detail-channel-toggle = 頻道設定與干擾掃描
dongle-detail-advanced-diagnostics = 進階硬體參數與射頻即時圖表
dongle-detail-batch-commands = 批次與除錯指令…
devices-batch-advanced-section = 進階設定與工程除錯

calibration-proportions-step1-physical = 真實身體比例
calibration-proportions-step2-avatar = 虛擬形象對齊
calibration-proportions-advanced-manual = 進階微調 / 匯入匯出
calibration-proportions-symptoms-btn = 症狀排查
calibration-proportions-assistants-title = 自動測量助手
calibration-proportions-assistants-desc = 無須離開滑桿，直接用以下方式自動測算腿部或臂展比例。
calibration-proportions-assistant-quick-leg-desc = 用單支控制器依序輕觸地面、膝蓋與髖部測算腿長。
calibration-proportions-assistant-autobone-desc = 錄製一段踏步與屈膝動作，自動擬合骨骼比例。
calibration-proportions-assistant-arms-desc = 依頭戴裝置與控制器即時位置一鍵測算臂展。
calibration-proportions-back-scaled = 返回身高與髖膝滑桿
calibration-proportions-transfer-tools = 匯入 / 匯出與工具
body-check-tip-offset-section = 探針尖端偏移校準

home-display-settings = 顯示設定
home-assign-unassigned-cta = 去指派部位
toolbar-mounting-mode-step = 步態
toolbar-mounting-mode-pose = 姿勢
toolbar-mounting-mode-manual = 手動
home-reset-cue-full = 請雙腳併攏自然站立，平視前方保持不動。
home-reset-cue-yaw = 請面向正前方，保持頭部水平不動。
home-reset-cue-mounting-pose = 請保持雙膝微屈前傾的滑雪姿勢不動。
home-reset-cue-feet = 請雙腳平放地面、腳尖朝正前方保持不動。
home-reset-cue-fingers = 請伸直五指並保持手掌平放不動。
home-reset-cue-toes = 請雙腳平放地面，腳趾自然朝前保持不動。
calibration-autobone-dev_only = 由於自動微調目前效果不佳，預設已隱藏且不建議使用。如需測試，請前往設定開啟「開發者模式」，日常建議直接使用「真實身體比例」或「手動調整」。
game-offsets-dev-migration-notice-title = 部分進階虛擬形象對齊項已重設
game-offsets-dev-migration-notice-desc = 總腿長、肩寬、髖寬、髖部輸出參考以及綁定點微調現僅於開啟「開發者模式」後顯示。升級設定時已將先前設定的這些項目清除並恢復預設，其餘軀幹、腳踝、膝蓋、手臂與胸部設定均已保留。
game-offsets-dev-migration-open-dev = 前往開發者設定
game-offsets-dev-migration-dismiss = 我知道了
game-offsets-shared-basic = 所有模型共用開關狀態和腳部輸出錨點。
