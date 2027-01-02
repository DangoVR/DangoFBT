# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Đang kết nối với máy chủ
websocket-connection_lost = Kết nối với máy chủ đã mất. Đang kết nối lại...
websocket-connection_lost-desc = Máy chủ { -app-name } bị dừng. Hãy kiểm tra nhật ký logs và khởi động lại chương trình.
startup-port-in-use = Cổng dành cho tracker đang được sử dụng
startup-port-busy = Đóng ứng dụng đang dùng cổng này rồi thử lại.
startup-slimevr-running = SlimeVR Server đang dùng cổng này. Nếu bạn đóng ứng dụng, việc theo dõi chuyển động trong SlimeVR sẽ bị gián đoạn.
startup-close-slimevr = Đóng SlimeVR Server và thử lại
startup-closing-slimevr = Đang đóng SlimeVR Server…
startup-close-slimevr-failed = Không thể đóng SlimeVR Server. Hãy đóng ứng dụng theo cách thủ công rồi thử lại.
websocket-timedout = Không thể tìm thấy máy chủ
websocket-timedout-desc = Có vẻ như máy chủ { -app-name } đã bị sập hoặc hết thời gian chờ. Vui lòng kiểm tra nhật ký logs và khởi động lại chương trình.
websocket-report-question = Hãy gửi báo cáo lỗi để giúp chúng tôi khắc phục sự cố này.
websocket-report-send = Gửi báo cáo
websocket-report-sent = Đã gửi báo cáo. Cảm ơn bạn!
websocket-error-close = Thoát { -app-name }
websocket-error-logs = Mở thư mục nhật ký

## Update notification
version_update-title = Đã có phiên bản mới: { $version }
version_update-description = Nhấp vào "{ version_update-update }" sẽ tải xuống trình cài đặt { -app-name } cho bạn.
version_update-update = Cập nhật
version_update-close = Đóng

## Tips
tips-find_tracker = Không rõ tracker nào đang được chọn? Di chuyển nó và trong menu sẽ sáng lên tracker đó
tips-do_not_move_heels = Không di chuyển gót chân trong khi đo
tips-file_select = Kéo và thả tệp để sử dụng hoặc <u>duyệt</u>.
tips-failed_webgl = Không thể khởi tạo WebGL.

## Units
unit-meter = Mét
unit-foot = Foot
unit-inch = Inch
unit-cm = cm

## Dropdown
dropdown_select-all = Chọn tất cả
dropdown_unselect-all = Bỏ chọn tất cả

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Hiện mật khẩu
input-password-hide = Ẩn mật khẩu

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Xóa tệp
file_input-clear_folder = Xóa thư mục

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Mở tài liệu
titlebar-search = Tìm kiếm
titlebar-settings = Mở cài đặt
titlebar-update = Tải bản cập nhật
titlebar-minimize = Thu nhỏ
titlebar-maximize = Phóng to
titlebar-close = Đóng
titlebar-profiles = Hồ sơ
titlebar-profiles-tooltip = Chuyển đổi hồ sơ cài đặt và người dùng
titlebar-profiles-settings = Cài đặt
titlebar-profiles-user = Người dùng
titlebar-profiles-manage = Quản lý hồ sơ

## Body parts
body_part-NONE = Chưa được gán
body_part-HEAD = Đầu
body_part-NECK = Cổ
body_part-RIGHT_SHOULDER = Vai phải
body_part-RIGHT_UPPER_ARM = Bắp tay phải
body_part-RIGHT_LOWER_ARM = Cẳng tay phải
body_part-RIGHT_HAND = Tay phải
body_part-RIGHT_UPPER_LEG = Bắp chân phải
body_part-RIGHT_LOWER_LEG = Cẳng chân phải
body_part-RIGHT_FOOT = Bàn chân phải
body_part-UPPER_CHEST = Ngực trên
body_part-LOWER_CHEST = Ngực dưới
body_part-UPPER_WAIST = Eo trên
body_part-LOWER_WAIST = Eo dưới
body_part-HIP = Hông
body_part-LEFT_SHOULDER = Vai trái
body_part-LEFT_UPPER_ARM = Bắp tay trái
body_part-LEFT_LOWER_ARM = Cẳng tay trái
body_part-LEFT_HAND = Tay trái
body_part-LEFT_UPPER_LEG = Bắp chân trái
body_part-LEFT_LOWER_LEG = Cẳng chân trái
body_part-LEFT_FOOT = Bàn chân trái
body_part-LEFT_THUMB_METACARPAL = Xương bàn ngón cái trái
body_part-LEFT_THUMB_PROXIMAL = Đốt gần ngón cái trái
body_part-LEFT_THUMB_DISTAL = Đốt xa ngón cái trái
body_part-LEFT_INDEX_PROXIMAL = Đốt gần ngón trỏ trái
body_part-LEFT_INDEX_INTERMEDIATE = Đốt giữa ngón trỏ trái
body_part-LEFT_INDEX_DISTAL = Đốt xa ngón trỏ trái
body_part-LEFT_MIDDLE_PROXIMAL = Đốt gần ngón giữa trái
body_part-LEFT_MIDDLE_INTERMEDIATE = Đốt giữa ngón giữa trái
body_part-LEFT_MIDDLE_DISTAL = Đốt xa ngón giữa trái
body_part-LEFT_RING_PROXIMAL = Đốt gần ngón áp út trái
body_part-LEFT_RING_INTERMEDIATE = Đốt giữa ngón áp út trái
body_part-LEFT_RING_DISTAL = Đốt xa ngón áp út trái
body_part-LEFT_LITTLE_PROXIMAL = Đốt gần ngón út trái
body_part-LEFT_LITTLE_INTERMEDIATE = Đốt giữa ngón út trái
body_part-LEFT_LITTLE_DISTAL = Đốt xa ngón út trái
body_part-RIGHT_THUMB_METACARPAL = Xương bàn ngón cái phải
body_part-RIGHT_THUMB_PROXIMAL = Đốt gần ngón cái phải
body_part-RIGHT_THUMB_DISTAL = Đốt xa ngón cái phải
body_part-RIGHT_INDEX_PROXIMAL = Đốt gần ngón trỏ phải
body_part-RIGHT_INDEX_INTERMEDIATE = Đốt giữa ngón trỏ phải
body_part-RIGHT_INDEX_DISTAL = Đốt xa ngón trỏ phải
body_part-RIGHT_MIDDLE_PROXIMAL = Đốt gần ngón giữa phải
body_part-RIGHT_MIDDLE_INTERMEDIATE = Đốt giữa ngón giữa phải
body_part-RIGHT_MIDDLE_DISTAL = Đốt xa ngón giữa phải
body_part-RIGHT_RING_PROXIMAL = Đốt gần ngón áp út phải
body_part-RIGHT_RING_INTERMEDIATE = Đốt giữa ngón áp út phải
body_part-RIGHT_RING_DISTAL = Đốt xa ngón áp út phải
body_part-RIGHT_LITTLE_PROXIMAL = Đốt gần ngón út phải
body_part-RIGHT_LITTLE_INTERMEDIATE = Đốt giữa ngón út phải
body_part-RIGHT_LITTLE_DISTAL = Đốt xa ngón út phải
body_part-LEFT_BIG_TOE = Ngón chân cái trái
body_part-LEFT_INDEX_TOE = Ngón chân trỏ trái
body_part-LEFT_MIDDLE_TOE = Ngón chân giữa trái
body_part-LEFT_RING_TOE = Ngón chân áp út trái
body_part-LEFT_LITTLE_TOE = Ngón chân út trái
body_part-RIGHT_TOES = Các ngón chân phải
body_part-RIGHT_BIG_TOE = Ngón chân cái phải
body_part-RIGHT_INDEX_TOE = Ngón chân trỏ phải
body_part-RIGHT_MIDDLE_TOE = Ngón chân giữa phải
body_part-RIGHT_RING_TOE = Ngón chân áp út phải
body_part-RIGHT_LITTLE_TOE = Ngón chân út phải

## Proportions
skeleton_bone-NONE = Chưa được gán
skeleton_bone-NECK = Chiều dài cổ
skeleton_bone-NECK-desc = Đây là khoảng cách từ giữa đầu đến gốc cổ của bạn.
    Để điều chỉnh, hãy gật đầu lên xuống hoặc nghiêng đầu sang trái và phải,
    sau đó thay đổi giá trị cho đến khi các tracker khác gần như không bị dịch chuyển.
skeleton_bone-torso_group = Chiều dài thân trên
skeleton_bone-torso_group-desc = Đây là khoảng cách từ gốc cổ đến hông của bạn.
    Để điều chỉnh, hãy đứng thẳng và thay đổi giá trị cho đến khi hông ảo
    khớp với hông thật của bạn.
skeleton_bone-UPPER_CHEST = Độ dài ngực trên
skeleton_bone-UPPER_CHEST-desc = Đây là khoảng cách từ gốc cổ đến giữa ngực của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-torso_group }" trước, sau đó thay đổi giá trị ở nhiều tư thế
    (ngồi, cúi người, nằm, v.v.) cho đến khi cột sống ảo khớp với cột sống thật của bạn.
skeleton_bone-LOWER_CHEST = Chiều dài ngực dưới
skeleton_bone-LOWER_CHEST-desc = Đây là khoảng cách từ giữa ngực đến giữa cột sống của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-torso_group }" trước, sau đó thay đổi giá trị ở nhiều tư thế
    (ngồi, cúi người, nằm, v.v.) cho đến khi cột sống ảo khớp với cột sống thật của bạn.
skeleton_bone-UPPER_WAIST = Chiều dài eo trên
skeleton_bone-UPPER_WAIST-desc = Đây là khoảng cách từ giữa cột sống đến vị trí ngay trên rốn của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-torso_group }" trước, sau đó thay đổi giá trị ở nhiều tư thế
    (ngồi, cúi người, nằm, v.v.) cho đến khi cột sống ảo khớp với cột sống thật của bạn.
skeleton_bone-LOWER_WAIST = Chiều dài eo dưới
skeleton_bone-LOWER_WAIST-desc = Đây là khoảng cách từ ngay trên rốn đến ngay dưới rốn của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-torso_group }" trước, sau đó thay đổi giá trị ở nhiều tư thế
    (ngồi, cúi người, nằm, v.v.) cho đến khi cột sống ảo khớp với cột sống thật của bạn.
skeleton_bone-HIP = Khoảng cách hông
skeleton_bone-HIP-desc = Đây là khoảng cách từ ngay dưới rốn đến hông của bạn.
    Để điều chỉnh, hãy đặt đúng "{ skeleton_bone-torso_group }" trước, sau đó thay đổi giá trị ở nhiều tư thế
    (ngồi, cúi người, nằm, v.v.) cho đến khi cột sống ảo khớp với cột sống thật của bạn.
skeleton_bone-HIPS_WIDTH = Chiều rộng hông
skeleton_bone-HIPS_WIDTH-desc = Đây là khoảng cách giữa phần đầu hai chân của bạn.
    Để điều chỉnh, hãy đứng thẳng chân và thực hiện đặt lại toàn bộ, sau đó thay đổi giá trị
    cho đến khi hai chân ảo khớp với chân thật của bạn theo phương ngang.
skeleton_bone-leg_group = Chiều dài chân
skeleton_bone-leg_group-desc = Đây là khoảng cách từ hông đến bàn chân của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-torso_group }" trước, sau đó thay đổi giá trị
    cho đến khi bàn chân ảo ngang bằng với bàn chân thật của bạn.
skeleton_bone-UPPER_LEG = Chiều dài bắp chân
skeleton_bone-UPPER_LEG-desc = Đây là khoảng cách từ hông đến đầu gối của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-leg_group }" trước, sau đó thay đổi giá trị
    cho đến khi đầu gối ảo ngang bằng với đầu gối thật của bạn.
skeleton_bone-LOWER_LEG = Chiều dài cẳng chân
skeleton_bone-LOWER_LEG-desc = Đây là khoảng cách từ đầu gối đến mắt cá chân của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-leg_group }" trước, sau đó thay đổi giá trị
    cho đến khi đầu gối ảo ngang bằng với đầu gối thật của bạn.
skeleton_bone-FOOT_DISTANCE = Chiều cao cổ chân
skeleton_bone-FOOT_DISTANCE-desc = Khoảng cách thẳng đứng từ khớp xoay cổ chân xuống mặt sàn.
skeleton_bone-FOOT_LENGTH = Chiều dài bàn chân
skeleton_bone-FOOT_LENGTH-desc = Đây là khoảng cách từ mắt cá chân đến đầu ngón chân của bạn.
    Để điều chỉnh, hãy kiễng chân và thay đổi giá trị cho đến khi bàn chân ảo giữ nguyên vị trí.
skeleton_bone-FOOT_SHIFT = Sai số bàn chân
skeleton_bone-FOOT_SHIFT-desc = Giá trị này là khoảng cách ngang từ đầu gối đến mắt cá chân của bạn.
    Nó dịch chuyển điểm neo của bàn chân để phù hợp với các khung xương khác nhau.
    Để điều chỉnh, hãy chúc mũi chân xuống sau khi hiệu chỉnh trong game. Nếu chân bị hạ xuống,
    hãy tăng giá trị này; nếu chân bị nâng lên, hãy giảm xuống. Nhớ hiệu chỉnh lại sau khi thay đổi.
skeleton_bone-SHOULDERS_DISTANCE = Khoảng cách vai
skeleton_bone-SHOULDERS_DISTANCE-desc = Đây là khoảng cách dọc từ gốc cổ đến vai của bạn.
    Để điều chỉnh, hãy đặt "{ skeleton_bone-UPPER_ARM }" về 0 và thay đổi giá trị cho đến khi
    tracker khuỷu tay ảo thẳng hàng theo chiều dọc với vai thật của bạn.
skeleton_bone-SHOULDERS_WIDTH = Chiều rộng vai
skeleton_bone-SHOULDERS_WIDTH-desc = Đây là khoảng cách ngang giữa hai vai của bạn.
    Để điều chỉnh, hãy đặt "{ skeleton_bone-UPPER_ARM }" về 0 và thay đổi giá trị cho đến khi
    tracker khuỷu tay ảo thẳng hàng theo chiều ngang với vai thật của bạn.
skeleton_bone-arm_group = Chiều dài cánh tay
skeleton_bone-arm_group-desc = Đây là khoảng cách từ vai đến cổ tay của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-SHOULDERS_DISTANCE }" trước, đặt "{ skeleton_bone-HAND }"
    về 0 rồi thay đổi giá trị cho đến khi tracker bàn tay khớp với cổ tay của bạn.
skeleton_bone-UPPER_ARM = Chiều dài bắp tay
skeleton_bone-UPPER_ARM-desc = Đây là khoảng cách từ vai đến khuỷu tay của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-arm_group }" trước, sau đó thay đổi giá trị
    cho đến khi tracker khuỷu tay khớp với khuỷu tay thật của bạn.
skeleton_bone-LOWER_ARM = Chiều dài cẳng tay
skeleton_bone-LOWER_ARM-desc = Đây là khoảng cách từ khuỷu tay đến cổ tay của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-arm_group }" trước, sau đó thay đổi giá trị
    cho đến khi tracker khuỷu tay khớp với khuỷu tay thật của bạn.
skeleton_bone-HAND = Chiều dài bàn tay
skeleton_bone-HAND-desc = Đây là khoảng cách từ cổ tay đến khớp ngón tay của bạn.
    Để điều chỉnh, hãy chỉnh đúng "{ skeleton_bone-arm_group }" trước, sau đó thay đổi giá trị
    cho đến khi tracker bàn tay thẳng hàng theo chiều dọc với khớp ngón tay của bạn.

## Tracker reset buttons
reset-reset_all = Đặt lại tất cả bộ phận
reset-reset_all_warning-reset = Đặt lại tỷ lệ
reset-reset_all_warning-cancel = Hủy
reset-full = Đặt lại
reset-mounting = Đặt lại hướng gắn tracker
reset-mounting-feet = Hiệu chỉnh bàn chân
reset-mounting-toes = Hiệu chỉnh ngón chân
reset-mounting-fingers = Hiệu chỉnh ngón tay
reset-yaw = Đặt lại chiều quay lệch
reset-error-mounting-need_full_reset = Cần đặt lại toàn bộ trước khi hiệu chỉnh hướng đeo
reset-error-yaw-need_full_reset = Cần đặt lại toàn bộ trước khi đặt lại hướng yaw
reset-error-need_positional_head = Hiệu chỉnh bước chân cần kính VR hoặc tracker có định vị vị trí
reset-error-no_trackers = Không có tracker nào khả dụng
reset-error-no_feet_tracker = Chưa gán hoặc không có tracker bàn chân nào khả dụng

## Navigation bar
navbar-home = Trang chủ
navbar-devices = Devices
navbar-body_proportions = Tỉ lệ cơ thể
navbar-trackers_assign = Phân bố tracker
navbar-mounting = Cân chỉnh hướng gắn tracker
navbar-onboarding = Trình thiết lập
navbar-recordings = Bản ghi
navbar-settings = Cài đặt
navbar-connect_trackers = Kết nối tracker

## Biovision hierarchy recording
bvh-start_recording = Ghi BVH
bvh-stop_recording = Lưu bản ghi BVH
bvh-recording = Đang ghi...
bvh-open_error = Không thể mở tệp BVH. Hãy kiểm tra đường dẫn và quyền ghi.
bvh-save_title = Lưu bản ghi BVH

## Motion recording and playback
motion-title = Bản ghi chuyển động
motion-record = Bắt đầu ghi
motion-open = Mở bản ghi
motion-recent = Bản ghi gần đây
motion-forget = Bỏ { $name } khỏi danh sách bản ghi gần đây
motion-open-folder = Mở thư mục chứa bản ghi
motion-folder-error = Không thể mở thư mục.
motion-open-error = Không thể mở { $name }.
motion-record-description = Ghi dữ liệu tracker, thay đổi cài đặt và các lần hiệu chỉnh.
motion-open-description = Phát lại tệp .dangofbt_rec và kiểm tra từng thao tác.
motion-starting = Đang bắt đầu ghi…
motion-recording = Đang ghi · { $time }
motion-saving = Đang lưu bản ghi…
motion-saved = Đã lưu bản ghi · { $time }
motion-error = Ghi không thành công · { $time }
motion-background = Ứng dụng vẫn tiếp tục ghi khi bạn chuyển trang. Dùng thanh trên cùng để dừng và lưu bản ghi.
motion-stop = Dừng và lưu
motion-hide = Quay lại màn hình theo dõi
motion-review = Xem lại bản ghi
motion-info = Số tracker: { $count } · { $build } · { $platform }
motion-back = Đóng bản ghi
motion-incomplete = Quá trình ghi bị gián đoạn. Bạn chỉ có thể phát lại phần đã khôi phục được.
motion-offline = Phát lại ngoại tuyến
motion-comparison = Bản ghi này được tạo trên bản dựng hoặc nền tảng khác. Khi so sánh chuyển động, bạn có thể thấy một số khác biệt nhỏ.
motion-timeline = Vị trí phát
motion-prev = Khung hình trước
motion-next = Khung hình tiếp theo
motion-play = Phát
motion-pause = Tạm dừng
motion-rewind = Lùi { $seconds } giây
motion-forward = Tiến { $seconds } giây
motion-speed = Tốc độ phát
motion-events = Sự kiện
motion-inspect = Xem chi tiết
motion-excerpt = Cắt đoạn
motion-no-events = Bản ghi này không có sự kiện nào.
motion-in = Đặt điểm đầu
motion-out = Đặt điểm cuối
motion-export = Lưu đoạn trích dưới dạng…
motion-exported = Đã lưu đoạn trích.

## Tracking pause
tracking-unpaused = Tạm dừng tracking
tracking-paused = Bỏ dừng theo dõi

## Widget: Developer settings
widget-developer_mode = Chế độ nhà phát triển
widget-developer_mode-high_contrast = Chế độ tương phản cao
widget-developer_mode-precise_rotation = Hiển thị góc quay chính xác
widget-developer_mode-fast_data_feed = Tăng tốc độ gửi dữ liệu
widget-developer_mode-raw_slime_rotation = Sử dụng giá trị góc quay thực cho tracker

## Widget: IMU Visualizer
widget-imu_visualizer = Góc quay
widget-imu_visualizer-preview = Xem trước
widget-imu_visualizer-hide = Ẩn
widget-imu_visualizer-rotation_raw = Gốc
widget-imu_visualizer-rotation_preview = Qua xử lí
widget-imu_visualizer-acceleration = Gia tốc
widget-imu_visualizer-position = Vị trí
widget-imu_visualizer-continuous_calibration = Hiệu chuẩn liên tục

## Tracker status
tracker-status-none = Không có trạng thái
tracker-status-busy = Bận
tracker-status-error = Lỗi
tracker-status-disconnected = Đã ngắt kết nối
tracker-status-occluded = Nghẽn
tracker-status-ok = Đã kết nối
tracker-status-timed_out = Hết thời gian chờ
tracker-status-sleeping = Đang ngủ

## Tracker status columns
tracker-table-column-name = Tên
tracker-table-column-type = Loại
tracker-table-column-battery = Pin
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Nhiệt độ (°C)
tracker-table-column-linear-acceleration = Tốc độ X/Y/Z
tracker-table-column-rotation = Góc quay X/Y/Z
tracker-table-column-position = Tọa độ X/Y/Z
tracker-table-column-continuous_calibration = Hiệu chuẩn liên tục
tracker-table-column-url = Đường dẫn
tracker-table-column-pairing_id = ID ghép nối

## Tracker rotation
tracker-rotation-front = Trước
tracker-rotation-front_left = Phía trước-Bên trái
tracker-rotation-front_right = Phía trước-Bên phải
tracker-rotation-left = Trái
tracker-rotation-right = Phải
tracker-rotation-back = Sau
tracker-rotation-back_left = Phía sau-Bên trái
tracker-rotation-back_right = Phía sau-Bên phải
tracker-rotation-custom = Tùy chọn
tracker-rotation-mounting_reset = (đang dùng hướng đặt lại khi đeo)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Nhà sản xuất
tracker-infos-display_name = Tên hiển thị
tracker-infos-custom_name = Tên gọi
tracker-infos-url = Đường dẫn
tracker-infos-hardware_identifier = ID phần cứng
tracker-infos-mac_address = Địa chỉ MAC
tracker-infos-imu = Cảm biến IMU (IMU Sensor)
tracker-infos-board_type = Bảng mạch chính
tracker-infos-network_version = Phiên bản giao thức
tracker-infos-pairing_id = ID ghép nối
tracker-infos-magnetometer = Từ kế
tracker-infos-magnetometer-status-v1 =
    { $status ->
    *[NOT_SUPPORTED] Không hỗ trợ
    [DISABLED] Đã tắt
    [ENABLED] Đã bật
    }
tracker-infos-packet_loss = Mất gói tin
tracker-infos-packets_lost = Gói tin bị mất
tracker-infos-packets_received = Gói tin đã nhận

## Tracker settings
tracker-settings-back = Quay lại danh sách tracker
tracker-settings-title = Cài đặt
tracker-settings-assignment_section = Vị trí
tracker-settings-assignment_section-description = Vị trí của tracker trên cơ thể
tracker-settings-mounting_section = Vị trí đặt
tracker-settings-mounting_section-description = Tracker được đặt ở đâu?
tracker-settings-mounting_section-edit = Thay đổi chỗ đặt
tracker-settings-use_mag = Cho phép dùng từ kế trên tracker này

# Multiline!
tracker-settings-use_mag-description = Tracker này có nên dùng từ kế để giảm trôi khi được phép sử dụng từ kế không? <b>Không tắt nguồn tracker khi đang bật/tắt tùy chọn này!</b>

    Bạn cần cho phép sử dụng từ kế trước, <magSetting>nhấn vào đây để đi tới cài đặt</magSetting>.
tracker-settings-use_mag-label = Cho phép từ kế

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Độ lệch xương
tracker-settings-bone_offset_section-description = Độ lệch của xương tính từ tracker này, theo đơn vị mét.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Tên tracker
tracker-settings-name_section-description = Đặt cho nó một cái tên đẹp :3
tracker-settings-name_section-placeholder = Chân trái của JINODK
tracker-settings-name_section-label = Tên tracker
tracker-settings-name_section-save_error = Không thể lưu tên tracker.
tracker-settings-forget = Quên thiết bị
tracker-settings-forget-description = Ngắt kết nối tracker và xóa khỏi { -app-name }, cùng với các cài đặt đã lưu (bộ phận cơ thể, hướng đeo, tên). Nếu tracker vẫn đang bật, nó sẽ hiện lại trong mục tracker mới ở trang chủ để bạn có thể thêm lại.
tracker-settings-forget-label = Quên thiết bị
tracker-settings-forget-modal-title = Quên tracker này?
tracker-settings-forget-modal-cancel = Hủy
tracker-settings-forget-modal-confirm = Quên tracker
tracker-settings-imu_graphs-title = Dữ liệu tracker trực tiếp
tracker-settings-imu_graphs-raw_accel = Gia tốc thô
tracker-settings-imu_graphs-linear_accel = Gia tốc tuyến tính
tracker-settings-imu_graphs-raw_rotation = Góc xoay thô
tracker-settings-imu_graphs-rotation = Góc xoay
tracker-settings-imu_graphs-live-pause = Tạm dừng cập nhật trực tiếp
tracker-settings-imu_graphs-live-resume = Tiếp tục cập nhật trực tiếp
tracker-settings-update-unavailable-v2 = Không tìm thấy bản phát hành nào
tracker-settings-update-incompatible = Không thể cập nhật. Bo mạch hoặc phiên bản firmware không tương thích
tracker-settings-update-low-battery = Không thể cập nhật. Pin dưới 50%
tracker-settings-update-up_to_date = Đã mới nhất
tracker-settings-update-blocked = Không có bản cập nhật; không tìm thấy bản phát hành khác.
tracker-settings-update = Cập nhật ngay
tracker-settings-update-title = Phiên bản firmware
tracker-settings-current-version = Hiện tại
tracker-settings-latest-version = Mới nhất
tracker-settings-build-date = Ngày biên dịch
tracker-settings-bootloader = Bootloader
device-firmware-target = Bo mạch đích
device-firmware-size = Kích thước firmware
device-firmware-ota = Giao thức OTA
device-firmware-flash-base = Địa chỉ cơ sở bộ nhớ flash
device-firmware-refresh = Làm mới thông tin firmware
device-firmware-pending = Đang làm mới…
device-firmware-success = Đã làm mới thông tin
device-firmware-failed = Không thể làm mới thông tin

## Dongle settings
dongle-infos-model = Kiểu máy
dongle-infos-hardware_revision = Revision phần cứng
dongle-status-connected = Đã kết nối
dongle-status-disconnected = Đã ngắt kết nối
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Quay lại danh sách tracker
dongle-settings-title = Cài đặt dongle
dongle-settings-name_section = Tên dongle
dongle-settings-name_section-description = Đặt cho nó một biệt danh dễ thương nào :3
dongle-settings-name_section-placeholder = Cục USB của Futura
dongle-settings-update = Cập nhật ngay
dongle-settings-update-title = Phiên bản firmware
dongle-settings-paired_trackers = Tracker đã ghép nối
dongle-settings-paired_trackers-empty = Chưa có tracker nào được ghép nối với dongle này.
dongle-settings-pair = Ghép nối tracker
dongle-settings-forget_tracker = Quên
dongle-settings-forget_tracker_aria = Quên { $name }
dongle-settings-telemetry-title = Dữ liệu đo trực tiếp
dongle-settings-telemetry-select_trackers = Chọn tracker
dongle-settings-telemetry-select_trackers-summary = { $count } / { $total } tracker
dongle-settings-telemetry-show_min_max = Tối thiểu/Tối đa
dongle-settings-telemetry-chart_rssi = Cường độ tín hiệu (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Mất gói tin · %
dongle-settings-telemetry-chart_gaps = Sự kiện gián đoạn gói · Khoảng trễ gói theo TPS
dongle-settings-telemetry-footnote = Sự kiện gián đoạn gói đánh dấu các khoảng thời gian gói tin bị trễ so với tốc độ TPS của tracker. Vùng đánh dấu càng đậm và rộng thì thời gian gián đoạn càng lâu.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Tạm dừng cập nhật trực tiếp
dongle-settings-telemetry-live-resume = Tiếp tục cập nhật trực tiếp

## Tracker part card info
tracker-part_card-unassigned = Chưa gán vị trí

## Body assignment menu
body_assignment_menu = Bạn muốn gán tracker này cho bộ phận nào?
body_assignment_menu-description = Chọn vị trí bạn muốn gán tracker, ngoài ra bạn cũng có thể quản lí vị trí tất cả các tracker cùng một lúc
body_assignment_menu-manage_trackers = Quản lí tất cả tracker

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Cảnh báo:</b> Tracker ở cổ rất nguy hiểm và có thể gây tử vong nếu điều chỉnh quá chặt,
    Dây đeo có thể cắt lưu thông máu đến đầu của bạn!
tracker_selection_menu-neck_warning-done = Tôi hiểu những rủi ro
tracker_selection_menu-neck_warning-cancel = Hủy

## Mounting menu
mounting_selection_menu = Bạn muốn gắn tracker này cho bộ phận nào?
mounting_selection_menu-close = Đóng

## Sidebar settings
settings-advanced_section = Cài đặt nâng cao
settings-sidebar-profiles = Hồ sơ
settings-profiles-settings = Hồ sơ cài đặt
settings-profiles-settings-description = Thiết lập của bạn: tracker, đầu ra, đặt lại, phím tắt và mọi cài đặt khác. Chuyển đổi sẽ áp dụng ngay lập tức.
settings-profiles-user = Hồ sơ người dùng
settings-profiles-user-description = Người đeo tracker: chiều cao và tỉ lệ cơ thể.
settings-profiles-new_settings = Hồ sơ mới
settings-profiles-new_user = Hồ sơ mới
settings-profiles-default_name = Hồ sơ { $n }
settings-profiles-start_from = Bắt đầu từ
settings-profiles-start_from-defaults = Mặc định
settings-profiles-start_from-copy = Bản sao của { $name }
settings-profiles-name = Tên hồ sơ
settings-profiles-create = Tạo
settings-profiles-save = Lưu
settings-profiles-cancel = Hủy
settings-profiles-rename = Đổi tên
settings-profiles-duplicate = Nhân bản
settings-profiles-delete = Xóa
settings-profiles-delete-active = Hãy chọn hồ sơ khác để xóa hồ sơ này
settings-profiles-delete_action = Xóa
settings-profiles-delete_confirm = Xóa "{ $name }"? Thao tác này không thể hoàn tác.
settings-profiles-copy_name = { $name } (bản sao)
settings-profiles-error-invalid_kind = Thiếu loại hồ sơ.
settings-profiles-error-invalid_name = Tên chỉ được chứa chữ cái, chữ số, dấu cách, dấu - và _, tối đa 64 ký tự.
settings-profiles-error-already_exists = Đã tồn tại hồ sơ có tên này.
settings-profiles-error-not_found = Hồ sơ này không còn tồn tại.
settings-profiles-error-is_active = Không thể xóa hồ sơ đang chọn. Hãy chọn hồ sơ khác trước.
settings-sidebar-search = Tìm kiếm cài đặt và trang
settings-sidebar-search-empty = Không có kết quả nào khớp với tìm kiếm của bạn
settings-sidebar-search-hint = Nhập để tìm kiếm mọi cài đặt và trang
settings-sidebar-search-navigate = Điều hướng
settings-sidebar-search-open = Mở
settings-sidebar-search-close = Đóng
settings-search-section-page = Trang
settings-search-manual_proportions = Tỷ lệ cơ thể thủ công
settings-sidebar-general = Cài đặt chung
settings-sidebar-outputs = Đầu ra
settings-sidebar-routing = Định tuyến xương
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Đặt lại
settings-sidebar-continuous_calibration = Hiệu chuẩn liên tục
settings-sidebar-tracking = Theo dõi
settings-sidebar-trackers = Cấu hình Tracker
settings-sidebar-interface = Giao diện
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap và VMC
settings-sidebar-utils = Công cụ
settings-sidebar-serial = Cổng Serial
settings-sidebar-logs = Nhật ký
settings-sidebar-appearance = Giao diện
settings-sidebar-home = Màn hình chính
settings-sidebar-checklist = Danh sách kiểm tra theo dõi
settings-sidebar-behavior = Hành vi
settings-sidebar-firmware-tool = Công cụ Firmware DIY
settings-sidebar-vrc_warnings = Cảnh báo cấu hình VRChat
settings-sidebar-advanced = Cài đặt mở rộng

## Bone routing settings
settings-routing = Định tuyến xương
settings-routing-description = Chọn dữ liệu mà mỗi đầu ra sẽ gửi.
    SteamVR/Monado, VRChat OSC và VMC có thể nhận các nhóm bộ phận cơ thể khác nhau.
settings-routing-mode = Chế độ định tuyến
settings-routing-automatic-label = Định tuyến tự động
settings-routing-automatic-description = Tự động gửi từng xương đến đầu ra phù hợp nhất để không có dữ liệu nào bị gửi hai lần. Tắt tùy chọn này để tự chọn đầu ra cho từng xương.
settings-routing-bone = Xương
settings-routing-cell-required = Bắt buộc đối với đầu ra này
settings-routing-cell-unavailable = Đầu ra không khả dụng trên nền tảng này
settings-routing-cell-duplicate = Xương đang được định tuyến đến nhiều đầu ra, điều này có thể khiến ứng dụng hiển thị bộ theo dõi trùng lặp
settings-routing-duplicate-warning = { $bones } đang được định tuyến đến nhiều đầu ra ({ $outputs }), điều này có thể khiến ứng dụng hiển thị bộ theo dõi trùng lặp.
settings-routing-outputs = Đầu ra
settings-routing-bones = Xương
settings-routing-bones-description = Tắt định tuyến tự động để tự chọn xương cho từng đầu ra.
settings-routing-legend-sent = Đã gửi
settings-routing-legend-not_sent = Có hỗ trợ, chưa gửi
settings-routing-legend-unsupported = Không hỗ trợ
settings-routing-legend-editable = Có thể bật/tắt
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = Đã định tuyến { $routed } / { $accepts } xương
settings-routing-output-badge-sending = Đang gửi
settings-routing-output-sending-description = Đã kết nối và đang nhận dữ liệu xương.
settings-routing-output-badge-stopped = Chưa chạy
settings-routing-output-stopped-description = Trình điều khiển SteamVR hoặc Monado chưa kết nối.
settings-routing-output-badge-idle = Nhàn rỗi
settings-routing-output-idle-description = Đã bật, nhưng chưa tìm thấy điểm cuối từ xa.
settings-routing-output-badge-off = Tắt
settings-routing-output-off-description = Đã tắt trong cài đặt của đầu ra này.
settings-routing-output-badge-empty = Chưa định tuyến gì
settings-routing-output-empty-description = Đã bật, nhưng chưa có xương nào được định tuyến đến đầu ra này.
settings-routing-output-badge-unavailable = Không khả dụng
settings-routing-output-unavailable-description = Đầu ra này không khả dụng trên nền tảng này.
settings-routing-group-spine = Cột sống & thân trên
settings-routing-group-legs = Chân
settings-routing-group-arms = Tay
settings-routing-group-fingers = Ngón tay
settings-routing-row-left_fingers = Ngón tay trái
settings-routing-row-right_fingers = Ngón tay phải
settings-routing-group-toes = Ngón chân
settings-routing-row-left_toes = Ngón chân trái
settings-routing-row-right_toes = Ngón chân phải
settings-routing-hands-warning = Khi có tay cầm tương thích kết nối, { -app-name } cung cấp dữ liệu cho các khớp ngón tay được theo dõi. Nếu không có tay cầm, hệ thống sẽ dùng bàn tay ảo thay thế.
settings-routing-hands-question = Gửi dữ liệu bàn tay này đến SteamVR?
settings-routing-hands-warning-cancel = Hủy
settings-routing-hands-warning-done = Định tuyến bàn tay
settings-routing-skeletal_hands = Để theo dõi ngón tay, hãy gửi dữ liệu bàn tay đến SteamVR. Tay cầm tương thích vẫn giữ các chức năng điều khiển và cung cấp dữ liệu cho các khớp không được theo dõi.
settings-routing-legs-foot_merge_note = Với các đầu ra tracker ảo, tracker cẳng chân và bàn chân được gộp thành một tracker bàn chân cho mỗi chân, nên số tracker ảo xuất ra có thể ít hơn số tracker bạn đeo. VMC vẫn gửi riêng xương cẳng chân và bàn chân.
settings-routing-virtual_hand_suppressed-note = Tính năng theo dõi ngón tay vẫn hoạt động khi bật chế độ theo dõi tay cầm dự phòng. Khi không có tay cầm, bàn tay ảo cần một IMU ở cổ tay và một cảm biến ngón tay trên cùng bàn tay.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Cài đặt cho trình điều khiển SlimeVR, dùng chung cho cả SteamVR và Monado.
settings-driver-output_group = Đầu ra
settings-driver-data_group = Dữ liệu được gửi
settings-driver-enable = Bật
settings-driver-enable-description = Gửi các bộ theo dõi của bạn tới và nhận lại từ SteamVR hoặc Monado thông qua trình điều khiển SlimeVR. Nếu tắt, chúng sẽ không thể kết nối với { -app-name } được nữa.
settings-driver-status-title = Trạng thái
settings-driver-status-connection = Kết nối trình điều khiển
settings-driver-status-badge-connected = Đã kết nối
settings-driver-status-badge-waiting = Đang chờ
settings-driver-status-badge-disabled = Tắt
settings-driver-status-badge-unavailable = Không khả dụng
settings-driver-status-badge-not_sending = Không gửi
settings-driver-status-connection-connected = Trình điều khiển đã kết nối và đang nhận dữ liệu bộ theo dõi của bạn.
settings-driver-status-connection-input_only = Đầu ra tracker ảo đang tắt; dữ liệu kính VR và tay cầm vẫn hoạt động.
settings-driver-status-connection-no_trackers = Trình điều khiển đã kết nối, nhưng chưa có tracker ảo nào được gửi.
settings-driver-status-connection-waiting = Đang chờ SteamVR hoặc Monado kết nối thông qua trình điều khiển SlimeVR.
settings-driver-status-connection-disabled = Đã tắt nên không thể thiết lập kết nối nào.
settings-driver-status-connection-unavailable = Đầu ra này không tồn tại trên nền tảng này.
settings-driver-status-trackers = Tracker ảo
settings-driver-status-trackers-count = { $count } tracker ảo
settings-driver-status-trackers-off = Đã tắt gửi tracker sang SteamVR. Dữ liệu kính VR và tay cầm vẫn hoạt động.
settings-driver-status-trackers-empty-auto = Hiện chưa có tracker ảo nào sẵn sàng gửi tự động. Hãy kiểm tra phần gán tracker và «Định tuyến xương».
settings-driver-status-trackers-empty-manual = Hiện chưa có tracker ảo nào được gửi. Hãy kiểm tra các xương đã chọn trong «Định tuyến xương» và cài đặt theo dõi tay.
settings-driver-foot_merge_note = Tracker cẳng chân và bàn chân được gộp thành một tracker bàn chân cho mỗi chân, nên SteamVR / Monado có thể hiển thị ít tracker hơn số bạn đeo.
settings-driver-bones = Các xương được gửi
settings-driver-bones-description = Những xương mà đầu ra này gửi được cấu hình trong mục Định tuyến xương.
settings-driver-bones-link = Mở Định tuyến xương
settings-driver-velocity = Gửi vận tốc
settings-driver-velocity-description = Gửi dữ liệu vận tốc tuyến tính và vận tốc góc đến trình điều khiển. Cho phép SteamVR/Monado dự đoán tư thế bộ theo dõi và tương thích với các ứng dụng yêu cầu dữ liệu này.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Dự phòng theo dõi tay cầm
settings-driver-controller_fallback-description = Điều khiển tay cầm SteamVR bằng các tracker IMU cánh tay và bàn tay đã hiệu chuẩn khi mất hoặc lệch theo dõi quang học. Yêu cầu driver OpenVR tích hợp sẵn của { -app-name }.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Bật dự phòng theo dõi tay cầm
settings-driver-controller_fallback-enable-description = Yêu cầu tracker IMU Bắp tay, Cẳng tay và Bàn tay đã hiệu chuẩn cho mỗi tay được hỗ trợ cùng một kính 6DoF. Thực hiện Đặt lại toàn bộ khi đang cầm tay cầm được theo dõi để ghép độ lệch cố định.
settings-driver-controller_fallback-deadzone = Vùng chết tư thế
settings-driver-controller_fallback-deadzone-description = Ngưỡng khoảng cách giữa vị trí từ IMU và vị trí tay cầm trước khi chế độ dự phòng tiếp quản.
settings-driver-controller_fallback-interpolation = Chuyển giao mượt mà
settings-driver-controller_fallback-interpolation-description = Hòa trộn mượt vị trí và góc xoay tay cầm khi bắt đầu và kết thúc chế độ dự phòng trong phạm vi nội suy.
settings-driver-controller_fallback-interpolation_range = Phạm vi nội suy
settings-driver-controller_fallback-interpolation_range-description = Khoảng cách tối đa áp dụng hòa trộn chuyển giao. Bước nhảy lớn hơn ngưỡng này sẽ chuyển ngay lập tức.
steamvr-fingers-reconnect-left = Để bật tính năng theo dõi ngón tay, hãy tắt rồi bật lại tay cầm trái.
steamvr-fingers-reconnect-right = Để bật tính năng theo dõi ngón tay, hãy tắt rồi bật lại tay cầm phải.
steamvr-fingers-reconnect-both = Để bật tính năng theo dõi ngón tay, hãy tắt rồi bật lại cả hai tay cầm.
settings-driver-controller_fallback-left_hand = Tay cầm trái
settings-driver-controller_fallback-right_hand = Tay cầm phải
settings-driver-controller_fallback-virtual_hand_suppressed = Đã tạm dừng tracker cổ tay ảo để tránh trùng lặp tư thế. Bạn vẫn có thể theo dõi ngón tay.
settings-driver-controller_fallback-hook-peer_unsupported = Driver đang kết nối không hỗ trợ phần mở rộng Dự phòng theo dõi tay cầm. Hãy chuyển sang driver OpenVR tích hợp sẵn của { -app-name }.
settings-driver-controller_fallback-hook-runtime_unsupported = Không hỗ trợ chặn và thay thế tư thế tay cầm trên kiến trúc nền tảng này.
settings-driver-controller_fallback-hook-install_failed = Không thể cài đặt hook tư thế tay cầm SteamVR trong phiên này.
settings-driver-controller_fallback-state-unavailable = Không khả dụng
settings-driver-controller_fallback-state-checking = Đang kiểm tra
settings-driver-controller_fallback-state-needs_full_reset = Cần đặt lại toàn bộ
settings-driver-controller_fallback-state-pairing = Đang ghép nối
settings-driver-controller_fallback-state-armed = Sẵn sàng
settings-driver-controller_fallback-state-overriding = Dự phòng đang hoạt động
settings-driver-controller_fallback-state-recovering = Đang bàn giao lại
settings-driver-controller_fallback-state-suspended = Tạm ngưng
settings-driver-controller_fallback-state_desc-unavailable = Chế độ dự phòng hiện không hoạt động cho tay này.
settings-driver-controller_fallback-state_desc-checking = Đang xác minh hệ tọa độ tay cầm với SteamVR trước khi sẵn sàng.
settings-driver-controller_fallback-state_desc-needs_full_reset = Thực hiện Đặt lại toàn bộ khi đang cầm tay cầm được theo dõi để ghép độ lệch.
settings-driver-controller_fallback-state_desc-pairing = Giữ yên tay trong giây lát để khóa độ lệch giữa tay cầm và bàn tay.
settings-driver-controller_fallback-state_desc-armed = Đang giám sát theo dõi quang học của tay cầm; sẵn sàng tiếp quản khi mất tín hiệu.
settings-driver-controller_fallback-state_desc-overriding = Đang điều khiển tư thế tay cầm từ các tracker IMU cánh tay và bàn tay của bạn.
settings-driver-controller_fallback-state_desc-recovering = Đang chuyển mượt trở lại theo dõi tay cầm gốc.
settings-driver-controller_fallback-state_desc-suspended = Tạm thời dừng do quá trình theo dõi bị tạm dừng hoặc dữ liệu IMU đã cũ.
settings-driver-controller_fallback-availability-missing_hand_imu = Hãy gán một tracker IMU vật lý cho bàn tay này.
settings-driver-controller_fallback-availability-missing_arm_imu = Hãy gán tracker IMU vật lý cho Bắp tay và Cẳng tay ở bên này.
settings-driver-controller_fallback-availability-needs_imu_calibration = Hãy hoàn tất Đặt lại toàn bộ để hiệu chuẩn các IMU cánh tay và bàn tay trước.
settings-driver-controller_fallback-availability-source_unavailable = Một hoặc nhiều tracker IMU cánh tay/bàn tay đang ngoại tuyến hoặc không khả dụng.
settings-driver-controller_fallback-availability-no_positional_head = Đang chờ dữ liệu vị trí trực tiếp của kính 6DoF.
settings-driver-controller_fallback-availability-depends_on_controller = Chuỗi cánh tay đang phụ thuộc vào tay cầm SteamVR; hãy gán IMU vật lý để tránh vòng lặp phản hồi.
settings-driver-controller_fallback-availability-paused = Quá trình theo dõi hiện đang tạm dừng.
settings-driver-controller_fallback-availability-reset_in_progress = Đang tiến hành đặt lại.
settings-driver-controller_fallback-reason-tracking_lost = Mất theo dõi tay cầm gốc; đang điều khiển bằng IMU.
settings-driver-controller_fallback-reason-stalled = Luồng tư thế tay cầm gốc bị đứng; đang điều khiển bằng IMU.
settings-driver-controller_fallback-reason-diverged = Tư thế tay cầm lệch quá vùng chết; đang điều khiển bằng IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = Di chuyển nhẹ tay cầm trong vùng quan sát để xác nhận theo dõi quang học đã phục hồi.
settings-driver-controller_fallback-reason-native_model_disagreement = Tay cầm gốc đang di chuyển mượt nhưng không khớp với tư thế IMU; hãy hiệu chuẩn lại bằng Đặt lại toàn bộ.
settings-driver-controller_fallback-reason-transform_mismatch = Tự kiểm tra hệ tọa độ tay cầm không khớp với tư thế thô của SteamVR; đã tắt ghi đè để đảm bảo an toàn.
settings-driver-controller_fallback-reason-no_controller = Không phát hiện tay cầm SteamVR nào được kết nối cho tay này.
settings-driver-controller_fallback-reason-space_unknown = Đang chờ phép biến đổi không gian chơi đứng của SteamVR.
settings-driver-controller_fallback-reason-source_stale = Luồng tư thế IMU cánh tay/bàn tay đã quá hạn; đã trả quyền điều khiển về theo dõi gốc.
settings-driver-controller_fallback-reason-budget_exhausted = Đã hết thời gian bù khi bị che khuất tạm thời. Đang chờ bộ điều khiển được theo dõi trực tiếp trở lại.
settings-driver-controller_fallback-mode-two_imu_armed = IMU ở bắp tay và cẳng tay sẵn sàng tiếp quản khi bộ điều khiển bị che khuất trong chốc lát.
settings-driver-controller_fallback-mode-two_imu_overriding = IMU ở bắp tay và cẳng tay đang theo dõi khi bộ điều khiển tạm thời bị che khuất.

## Tracker mechanics
settings-general-mounting_method = Phương pháp hiệu chỉnh hướng đeo
settings-general-mounting_method-pose_only = Chỉ dùng khi hiệu chỉnh hướng đeo theo tư thế.
settings-general-mounting_method-description = Chọn phương pháp hiệu chỉnh hướng đeo để hiệu chỉnh hướng gắn của các bộ theo dõi.
settings-general-tracker_mechanics-filtering = Lọc nhiễu
settings-general-tracker_mechanics-filtering-smoothing-strength = Mức độ làm mượt
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Làm mượt chuyển động. Đặt thành 0 để tắt.
settings-general-tracker_mechanics-filtering-prediction-strength = Mức độ dự đoán
settings-general-tracker_mechanics-filtering-prediction-strength-description = Bù độ trễ. Đặt thành 0 để tắt.
settings-general-fk_settings-reset_behaviour_group = Hành vi đặt lại
settings-general-tracker_mechanics-yaw-reset-smooth-time = Thời gian thiết lập lại chiều quay lệch (0s tắt làm mượt)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Làm mượt góc xoay của bộ theo dõi khi thực hiện đặt lại yaw. 0 giây để tắt làm mượt.
settings-general-tracker_mechanics-save_mounting_reset = Lưu thiết bị đã giao tự động
settings-general-tracker_mechanics-save_mounting_reset-description = Lưu thiết bị đã giao tự động cho các thiết bị giữa các lần khởi động lại. Có ích
    khi mặc một bộ đồ { -app-name } mà trình theo dõi không di chuyển giữa các phiên. <b>Không được khuyến khích cho người dùng bình thường!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Tự động đặt lại hướng ngang khi nằm
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Tự động căn chỉnh góc xoay ngang bằng trục dọc của đầu và xương khi nằm ngửa hoặc nằm nghiêng.
    Giữ chân duỗi thẳng và cằm tự nhiên khi đặt lại ở tư thế nằm nghiêng.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = Trên iPad dùng chip dòng M, hãy bật SlimeNRF trong Cài đặt → Cài đặt chung → Trình điều khiển.
hid-forward-title = Kết nối bộ thu từ xa
hid-forward-description = Nhận hoặc chuyển tiếp bộ thu USB SlimeNRF qua mạng.
hid-forward-host = Nhận
hid-forward-relay = Chuyển tiếp
hid-forward-host-help = Dùng bộ thu cắm vào thiết bị khác. Bắt đầu lắng nghe rồi ghép đôi hai thiết bị.
hid-forward-relay-help = Chuyển tiếp bộ thu USB đến máy chủ đáng tin cậy. Máy chủ có thể điều khiển và cập nhật phần sụn của bộ thu.
hid-forward-name = Tên thiết bị
hid-forward-port = Cổng UDP
hid-forward-port-error = Nhập cổng từ 1 đến 65535.
hid-forward-target = Địa chỉ máy chủ hoặc liên kết ghép đôi
hid-forward-search = Tìm máy chủ
hid-forward-searching = Đang tìm máy chủ trong mạng…
hid-forward-verify = So sánh mã trên cả hai thiết bị. Chỉ ghép đôi nếu hai mã giống nhau.
hid-forward-match = Mã trùng khớp
hid-forward-reject = Từ chối
hid-forward-wait = Đang chờ thiết bị kia…
hid-forward-link-help = Dùng địa chỉ này để ghép đôi thủ công hoặc gửi riêng liên kết dùng một lần. Liên kết mới sẽ hủy liên kết trước.
hid-forward-copy = Sao chép liên kết ghép đôi
hid-forward-cancel-link = Hủy liên kết
hid-forward-trusted = Thiết bị đáng tin cậy
hid-forward-forget = Quên “{ $name }”?
hid-forward-remote = Từ xa
hid-forward-network = Mất gói mạng { $loss }
hid-forward-radio = Mất gói vô tuyến { $loss }
hid-forward-jitter = Độ biến thiên trễ { $time }
hid-forward-redundancy = Dự phòng { $mode }
hid-forward-permission = Quyền truy cập mạng nội bộ
hid-forward-permission-help = Cho phép truy cập để tìm thiết bị và kết nối với máy chủ trong mạng.
hid-forward-allow = Cho phép truy cập
hid-forward-awake = Giữ màn hình sáng khi chuyển tiếp
hid-forward-awake-help = Wi-Fi độ trễ thấp chỉ hoạt động khi ứng dụng ở nền trước và màn hình đang sáng.
hid-forward-active = Bộ theo dõi đang hoạt động và bộ thu được chuyển tiếp · { $count }
hid-forward-invalid-target = Nhập địa chỉ và cổng máy chủ hợp lệ hoặc liên kết ghép đôi.
hid-forward-denied = Yêu cầu ghép đôi bị từ chối hoặc đã hết hạn. Hãy bắt đầu lại trên cả hai thiết bị.
hid-forward-pin-changed = Danh tính máy chủ đã thay đổi. Hãy xác minh thiết bị trước khi xóa danh tính đã lưu.
hid-forward-interfaces = Giao diện khả dụng
hid-forward-redundancy-mode = Dự phòng dữ liệu chuyển động
hid-forward-redundancy-mode-help = Chế độ tự động chỉ bật bản sao gói tin khi phát hiện mất gói mạng. Ép mức cố định khi Wi-Fi nhiễu hoặc để kiểm thử.
hid-forward-redundancy-auto = Tự động
hid-forward-redundancy-off = Tắt
hid-forward-redundancy-copy1 = Ép Copy-1
hid-forward-redundancy-copy2 = Ép Copy-2
hid-forward-battery = Mức dùng pin trong nền
hid-forward-battery-restricted = Đã tối ưu hóa
hid-forward-battery-unrestricted = Không hạn chế
hid-forward-battery-restricted-help = Tối ưu hóa pin có thể tạm dừng hoặc ngắt chuyển tiếp khi tắt màn hình. Hãy cho phép chạy nền không hạn chế để chuyển tiếp ổn định khi tắt màn hình.
hid-forward-battery-unrestricted-help = Đã bật chạy nền không hạn chế. Một số thiết bị vẫn có thể giới hạn độ trễ Wi-Fi hoặc nguồn USB khi màn hình tắt.
hid-forward-battery-allow = Cho phép không hạn chế
hid-forward-service-inactive = Dịch vụ theo dõi nền trước của Android không chạy. Hãy mở lại ứng dụng hoặc cho phép thông báo và hoạt động nền trong cài đặt hệ thống.
settings-general-tracker_mechanics-magnetometer_group = Từ kế · Bộ theo dõi Wi-Fi
settings-general-tracker_mechanics-connection_group = Kết nối
settings-general-tracker_mechanics-use_mag_on_all_trackers = Dùng từ kế trên tất cả bộ theo dõi IMU hỗ trợ
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Sử dụng từ kế trên tất cả các bộ theo dõi có firmware tương thích, giúp giảm trôi hướng trong môi trường từ trường ổn định.
    Có thể tắt riêng cho từng bộ theo dõi trong phần cài đặt của nó. <b>Vui lòng không tắt nguồn bất kỳ bộ theo dõi nào khi đang bật/tắt tùy chọn này!</b>
settings-general-tracker_mechanics-trackers_over_usb = Bộ theo dõi qua USB
settings-general-tracker_mechanics-trackers_over_usb-description = Bật nhận dữ liệu bộ theo dõi HID qua USB. Hãy đảm bảo các bộ theo dõi đang kết nối đã bật <b>kết nối qua HID</b>!
settings-general-tracker_mechanics-timeout_delay = Thời gian chờ ngắt kết nối
settings-general-tracker_mechanics-timeout_delay-description = Khoảng thời gian chờ trước khi bộ theo dõi bị đánh dấu là '{ tracker-status-disconnected }' khi mất kết nối.
settings-continuous_calibration-description = Mỗi bộ theo dõi 6 trục tự hiệu chỉnh độ trôi góc xoay ngang (yaw) khi đứng yên. Khi chuyển động, hệ thống dựa vào chuyển động của khớp và chuyển động tịnh tiến của thân. Khi xoay nhanh hoặc có va đập, hiệu chỉnh chân sẽ tạm dừng. Bộ theo dõi dùng từ kế hoặc tham chiếu quang học giữ hướng riêng của chúng.
settings-continuous_calibration-enabled-label = Bật hiệu chuẩn liên tục
settings-continuous_calibration-enabled-label-description = Bật hoặc tắt tính năng tự động hiệu chỉnh độ trôi yaw cho mọi bộ theo dõi IMU 6 trục độc lập. Khi tắt, các giá trị hiệu chỉnh hướng đã học sẽ bị xóa.
settings-continuous_calibration-status_group = Trạng thái
settings-continuous_calibration-status-correction = Hiệu chỉnh
settings-continuous_calibration-status-position = Tư thế hiện tại được nhận diện
settings-continuous_calibration-position-unknown = Không nhận diện được
settings-continuous_calibration-position-standing = Đứng
settings-continuous_calibration-position-sitting = Ngồi
settings-continuous_calibration-position-flat = Trên sàn
settings-continuous_calibration-position-kneeling = Quỳ
settings-continuous_calibration-trackers-missing = Không có bộ theo dõi cho: { $parts }.
settings-continuous_calibration-status-badge-disabled = Tắt
settings-continuous_calibration-status-badge-correcting = Đang hoạt động
settings-continuous_calibration-status-badge-not_correcting = Không hiệu chỉnh
settings-continuous_calibration-status-text-disabled = Bật hiệu chuẩn liên tục để tự động hiệu chỉnh độ trôi yaw của IMU 6 trục.
settings-continuous_calibration-status-text-correcting = Hệ thống giữ giá trị hiệu chỉnh gần nhất khi chuyển động khiến độ trôi khó đo.
settings-continuous_calibration-trackers_group = Tracker đang hoạt động
settings-continuous_calibration-tracker-tracking = Đang theo dõi
settings-continuous_calibration-tracker-bypass-mag = Từ kế
settings-continuous_calibration-tracker-bypass-ref = Tham chiếu quang học
settings-continuous_calibration-tracker-none = Chưa có tracker nào được gán kết nối.
settings-continuous_calibration-tracker-sigma = Độ bất định ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Gắn lệch ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Các bộ theo dõi đang di chuyển sẽ không được hiệu chỉnh ở tư thế này.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Sẵn sàng
settings-continuous_calibration-status-badge-pose-not_recorded = Chưa ghi
settings-continuous_calibration-status-badge-pose-disabled = Đã tắt
settings-continuous_calibration-status-badge-pose-unknown = Không nhận diện được
settings-continuous_calibration-status-pose-ready = Có thể hiệu chỉnh các bộ theo dõi đang di chuyển bằng tư thế này.
settings-continuous_calibration-status-pose-not_recorded = Hãy ghi lại tư thế này để có thể hiệu chỉnh các bộ theo dõi đang di chuyển khi ở tư thế đó.
settings-continuous_calibration-status-pose-disabled = Tư thế này đang tắt, nên các bộ theo dõi đang di chuyển sẽ không được hiệu chỉnh khi ở tư thế này.
settings-continuous_calibration-status-pose-unknown = Tư thế của bạn không khớp với tư thế nào đã lưu, nên các bộ theo dõi đang di chuyển không được hiệu chỉnh.
settings-continuous_calibration-status-largest_correction = Mức hiệu chỉnh lớn nhất
settings-continuous_calibration-status-largest_correction-part = { $part }, kể từ lần đặt lại gần nhất.
settings-continuous_calibration-status-largest_correction-none = Chưa có bộ theo dõi nào được hiệu chỉnh kể từ lần đặt lại gần nhất.
settings-continuous_calibration-status-largest_correction-off = Không có gì được hiệu chỉnh khi hiệu chuẩn liên tục đang tắt.
settings-continuous_calibration-poses_group = Tư thế thả lỏng
settings-continuous_calibration-poses_group-description = Giữ căn chỉnh cần biết tư thế tự nhiên của chân bạn trong từng tư thế bạn hay chơi. Hãy ghi lại những tư thế bạn sử dụng. Chỉ dữ liệu chân và thân trên được dùng; tay và bàn tay có thể đặt tùy ý.
settings-continuous_calibration-pose-standing = Đứng
settings-continuous_calibration-pose-standing-description = Đứng thả lỏng với hai chân ở tư thế tự nhiên.
settings-continuous_calibration-pose-sitting = Ngồi trên ghế
settings-continuous_calibration-pose-sitting-description = Ngồi thả lỏng trên ghế, hai bàn chân chạm sàn.
settings-continuous_calibration-pose-flat = Ngồi trên sàn hoặc nằm ngửa
settings-continuous_calibration-pose-flat-description = Ngồi thả lỏng trên sàn với hai chân duỗi về phía trước.
settings-continuous_calibration-badge-recorded = Đã ghi
settings-continuous_calibration-badge-not_recorded = Chưa ghi
settings-continuous_calibration-badge-default = Mặc định
settings-continuous_calibration-record = Ghi
settings-continuous_calibration-record_again = Ghi lại
settings-continuous_calibration-toggle-record_first = Hãy ghi tư thế này trước
settings-continuous_calibration-debug-label = Gỡ lỗi
settings-continuous_calibration-debug-description = Vui lòng gửi kèm cài đặt của bạn khi báo cáo sự cố liên quan đến hiệu chuẩn liên tục.
settings-continuous_calibration-debug-copy-label = Sao chép cài đặt vào bảng nhớ tạm
settings-continuous_calibration-debug-copy-short = Sao chép

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Hủy
settings-continuous_calibration-recorder-step-trackers = Bộ theo dõi
settings-continuous_calibration-recorder-step-full_reset = Đặt lại toàn bộ
settings-continuous_calibration-recorder-step-mounting = Hiệu chỉnh hướng đeo
settings-continuous_calibration-recorder-step-feet_mounting = Hiệu chỉnh bàn chân
settings-continuous_calibration-recorder-step-record = Ghi tư thế
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned cần có bộ theo dõi ở ngực, eo hoặc hông cùng với cả hai đùi và cả hai mắt cá chân.
settings-continuous_calibration-recorder-trackers-assign = Gán bộ theo dõi
settings-continuous_calibration-recorder-full_reset-intro = Các tư thế được đo dựa trên bộ theo dõi đã hiệu chỉnh, vì vậy bạn cần đặt lại toàn bộ các bộ theo dõi trước.
settings-continuous_calibration-recorder-mounting-intro = Hướng chân của bạn được đo từ cách đeo các bộ theo dõi, vì vậy chúng cần được hiệu chỉnh hướng đeo trước.
settings-continuous_calibration-recorder-feet_mounting-intro = Góc bàn chân của bạn được đo từ cách đeo các bộ theo dõi bàn chân và bàn chân có bước hiệu chỉnh riêng.
settings-continuous_calibration-recorder-arms = Cánh tay và bàn tay có thể đặt ở bất kỳ vị trí nào.
settings-continuous_calibration-recorder-record-step-0 = 1. Nhấn "Bắt đầu", sau đó vào tư thế.
settings-continuous_calibration-recorder-record-step-1 = 2. Giữ yên. Tư thế sẽ được lưu ngay khi tất cả bộ theo dõi đứng yên.
settings-continuous_calibration-recorder-start = Bắt đầu
settings-continuous_calibration-recorder-start_over = Làm lại từ đầu
settings-continuous_calibration-recorder-try_again = Thử lại
settings-continuous_calibration-recorder-redo_preparation = Chuẩn bị lại
settings-continuous_calibration-recorder-live-hold = Giữ nguyên tư thế và giữ cho các bộ theo dõi đứng yên.
settings-continuous_calibration-recorder-live-wrong_pose = Sai tư thế.
settings-continuous_calibration-recorder-live-detected = Đã phát hiện: { $position }.
settings-continuous_calibration-recorder-live-not_still = Một số bộ theo dõi chưa đứng yên.
settings-continuous_calibration-recorder-live-missing = Thiếu một số bộ theo dõi.
settings-continuous_calibration-recorder-live-not_calibrated = Các bộ theo dõi cần được đặt lại trước.
settings-continuous_calibration-recorder-part-upper_body = Thân trên
settings-continuous_calibration-recorder-state-still = Đứng yên
settings-continuous_calibration-recorder-state-moving = Đang di chuyển

## Keybinds Page
settings-keybinds-description = Thay đổi phím tắt cho các thao tác khác nhau
keybind_config-keybind_name = Phím tắt
keybind_config-keybind_value = Tổ hợp phím
keybind_config-keybind_delay = Độ trễ (giây)
settings-keybinds_full-reset = Đặt lại toàn bộ
settings-keybinds_yaw-reset = Đặt lại hướng xoay (Yaw)
settings-keybinds_mounting-reset = Đặt lại hướng đeo
settings-keybinds_feet-mounting-reset = Đặt lại hướng đeo chân
settings-keybinds_pause-tracking = Tạm dừng theo dõi
settings-keybinds_reset-all-button = Đặt lại tất cả
settings-keybinds-system-managed-description = Môi trường màn hình của bạn tự quản lý phím tắt toàn cục, vì vậy bạn phải thay đổi chúng trong cài đặt hệ thống.
settings-keybinds-open-system-settings-button = Mở cài đặt hệ thống
settings-keybinds-system-managed-hint = Thiết lập trong cài đặt hệ thống
settings-keybinds-unsupported-description = Phím tắt toàn cục không được hỗ trợ trên nền tảng này.
settings-sidebar-keybinds = Phím tắt
settings-keybinds-recorder-modal-title = Gán phím tắt cho
settings-keybinds-recorder-modal-unbind-button = Hủy gán
settings-keybinds-recorder-modal-done-button = Xong
settings-keybinds-recorder-modal-cancel-button = Hủy
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Đã được dùng bởi { $name }
settings-keybinds-click-to-record = Nhấp để ghi phím tắt
settings-keybinds-change-shortcut = Nhấp để đổi phím tắt
settings-keybinds-reset-single = Đặt lại phím tắt về mặc định
settings-reset-single = Đặt lại cài đặt này về mặc định
settings-keybinds-recorder-hint-recording = Nhấn giữ các phím bạn muốn, sau đó thả ra
settings-keybinds-error-unsupported-key = Phím này không thể dùng trong phím tắt
settings-keybinds-error-add-modifier = Hãy giữ phím Ctrl, Alt hoặc Super cùng với phím đó

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Ngăn xuyên sàn

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Sửa trượt
settings-general-fk_settings-leg_tweak-toe_snap = Đoán hướng xoay chân
settings-general-fk_settings-leg_tweak-foot_plant = Cân bằng chân
settings-general-fk_settings-leg_tweak-skating_correction-amount = Mức độ sửa
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Giá trị cao hơn sẽ hiệu chỉnh mạnh hơn nhưng có thể làm giảm độ chính xác trong một số chuyển động nhất định.
settings-general-fk_settings-leg_tweak-skating_correction-description = Khắc phục hiện tượng trượt chân, nhưng có thể làm giảm độ chính xác trong một số chuyển động.
settings-general-fk_settings-leg_tweak-floor_clip-description = Ngăn bàn chân xuyên qua sàn bằng cách nâng bàn chân lên khi xảy ra hiện tượng này.
settings-general-fk_settings-leg_tweak-toe_snap-description = Khi không dùng bộ theo dõi bàn chân, hệ thống sẽ ước tính góc xoay của bàn chân khi bạn kiễng chân.
settings-general-fk_settings-leg_tweak-foot_plant-description = Khi không dùng bộ theo dõi bàn chân, giữ cho bàn chân song song với mặt đất khi chạm đất.
settings-general-fk_settings-leg_fk = Track chân
settings-general-fk_settings-knee_separation = Góc mở đầu gối
settings-general-fk_settings-knee_separation-description = Giá trị dương làm hai đầu gối cách xa nhau, giá trị âm đưa chúng lại gần nhau. Góc áp dụng cho từng đùi.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Bắt buộc hiệu chỉnh hướng đeo chân
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Bắt buộc hiệu chỉnh hướng đeo chân khi thực hiện hiệu chỉnh hướng đeo toàn thân.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Góc xoay bàn chân ra ngoài khi hiệu chuẩn tư thế
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Góc hướng bàn chân ra ngoài giả định trong quá trình hiệu chuẩn hướng gắn theo tư thế. Mặc định là 0 độ.
settings-general-fk_settings-constraints_group = Ràng buộc
settings-general-fk_settings-enforce_joint_constraints = Giới hạn khớp xương
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Ngăn các khớp xoay vượt quá giới hạn tự nhiên
settings-general-fk_settings-position_group = Theo dõi vị trí
settings-general-fk_settings-ik = Dữ liệu vị trí
settings-general-fk_settings-ik-use_position-description = Sử dụng dữ liệu vị trí từ các bộ theo dõi hỗ trợ cho IK. Khi bật tùy chọn này, hãy nhớ đặt lại toàn bộ và hiệu chỉnh lại trong trò chơi.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Đặt lại tư thế kính VR
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Đặt lại góc xoay dọc của kính VR khi thực hiện đặt lại toàn bộ. Hữu ích khi đeo kính trên trán để VTubing hoặc mocap. Không bật khi chơi VR thông thường.
settings-general-fk_settings-arms_mounting_reset_mode = Chế độ đặt lại hướng đeo tay
settings-general-fk_settings-arms_mounting_reset_mode-description = Thay đổi tư thế cánh tay dùng cho thao tác đặt lại hướng đeo.
settings-general-fk_settings-arms_mounting_reset_mode-back = Ra sau
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Cánh tay trên hướng ra sau và cẳng tay hướng về trước. Khuyên dùng cho VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = Tư thế chữ T
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Hai cánh tay giang ngang sang hai bên.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Về trước
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Hai cánh tay giơ thẳng về phía trước. Khuyên dùng cho VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Tỷ lệ khung xương
settings-general-fk_settings-skeleton_settings-ratios-description = Tinh chỉnh cách hoạt động của bộ xương. Bạn có thể cần điều chỉnh lại tỷ lệ cơ thể sau khi thay đổi các thông số này.
settings-general-fk_settings-skeleton_settings-spine_curvature = Độ cong cột sống
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Mức độ cong của cột sống khi cúi người thay vì giữ thẳng. Dùng giá trị thấp để chuyển động cứng cáp hơn hoặc giá trị cao để linh hoạt hơn.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Ước tính bộ theo dõi cột sống bị thiếu từ trên xuống dưới
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Đối với các bộ theo dõi cột sống bị thiếu, mức độ ưu tiên dựa vào các bộ theo dõi phía dưới thay vì phía trên. Dùng giá trị thấp để tách biệt chuyển động hông tốt hơn hoặc giá trị cao để ổn định hơn khi nằm.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Nội suy độ xoắn đùi theo cẳng chân
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Mức độ xoay xoắn của đùi đi theo chuyển động của cẳng chân. Dùng giá trị thấp cho ghi hình chuyển động (mocap) hoặc giá trị cao cho VR.
settings-general-fk_settings-knee_alignment = Bù căn chỉnh cẳng chân
settings-general-fk_settings-knee_alignment-description = Bù độ nghiêng cẳng chân dạng chân chữ X (valgus) hoặc chân vòng kiềng (varus) riêng cho tư thế đứng và gập gối 90°. Giá trị dương nghiêng cổ chân ra ngoài; giá trị âm nghiêng vào trong.
settings-general-fk_settings-knee_alignment-standing_left = Cẳng chân trái (khi đứng)
settings-general-fk_settings-knee_alignment-standing_left-description = Độ bù nghiêng ống chân trái ra ngoài (+) hoặc vào trong (-) khi đứng thẳng.
settings-general-fk_settings-knee_alignment-standing_right = Cẳng chân phải (khi đứng)
settings-general-fk_settings-knee_alignment-standing_right-description = Độ bù nghiêng ống chân phải ra ngoài (+) hoặc vào trong (-) khi đứng thẳng.
settings-general-fk_settings-knee_alignment-bent_left = Cẳng chân trái (gập 90°)
settings-general-fk_settings-knee_alignment-bent_left-description = Độ nghiêng ống chân trái ra ngoài (+) hoặc vào trong (-) khi gập gối 90° (như khi ngồi).
settings-general-fk_settings-knee_alignment-bent_right = Cẳng chân phải (gập 90°)
settings-general-fk_settings-knee_alignment-bent_right-description = Độ nghiêng ống chân phải ra ngoài (+) hoặc vào trong (-) khi gập gối 90° (như khi ngồi).
settings-general-fk_settings-self_localization-title = Chế độ Mocap
settings-general-fk_settings-self_localization-description = Ước tính độ dịch chuyển của cơ thể khi không có dữ liệu về vị trí đầu. Hệ thống ưu tiên vị trí đầu đo được. Bạn vẫn có thể dùng BVH và VMC khi tắt chế độ này.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Thao tác trên bộ theo dõi
settings-general-gesture_control-description = Cho phép chạm vào tracker để đặt lại vị trí, chạm hai lần vào tracker cao nhất ở thân để đặt lại nhanh, chạm hai lần vào tracker cao nhất ở chân trái để đặt lại, chạm hai lần vào tracker cao nhất ở chân phải để đặt lại vị trí gắn tracker. Cử chỉ chỉ được tiếp nhận khi thời gian giữa hai lần chạm ngắn hơn 0.6 giây.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] 1 tap
    *[other] { $amount } lần
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers = { $amount } trackers
settings-general-gesture_control-BUTTON = Nút bấm
settings-general-gesture_control-TAP = Chạm gõ
settings-general-gesture_control-BOTH = Cả hai
settings-general-gesture_control-column-action = Thao tác
settings-general-gesture_control-column-tracker = Bộ theo dõi
settings-general-gesture_control-column-method = Phương thức
settings-general-gesture_control-column-taps = Số lần gõ
settings-general-gesture_control-column-delay = Độ trễ
settings-general-gesture_control-yawReset-name = Đặt lại hướng xoay (Yaw)
settings-general-gesture_control-fullReset-name = Đặt lại toàn bộ
settings-general-gesture_control-mountingReset-name = Hiệu chỉnh hướng đeo

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Số bộ theo dõi vượt ngưỡng gõ
settings-general-gesture_control-numberTrackersOverThreshold-description = Tăng giá trị này nếu tính năng phát hiện gõ không hoạt động. Không tăng cao hơn mức cần thiết để tránh kích hoạt nhầm.

## Appearance settings
settings-interface-appearance = Giao diện
settings-interface-appearance-text_group = Văn bản
settings-interface-appearance-language_group = Ngôn ngữ
settings-utils-advanced-developer_group = Nhà phát triển
settings-general-interface-dev_mode = Chế độ nhà phát triển
settings-general-interface-dev_mode-description = Hữu dụng nếu cần thêm thông tin chi tiết của tracker hay can thiệp sâu hơn vào tracker
settings-general-interface-theme = Màu giao diện
settings-general-interface-theme-description = Màu sắc được sử dụng trên toàn bộ giao diện.
settings-general-interface-lang = Thay đổi ngôn ngữ (Change language)
settings-general-interface-lang-description = Đổi ngôn ngữ hiển thị (Change the default language you want to use)
settings-general-interface-lang-placeholder = Chọn ngôn ngữ để sử dụng (Select the language to use)

# Keep the font name untranslated
settings-interface-appearance-font = Phông chữ cho GUI
settings-interface-appearance-font-description = Cài đặt này thay đổi phông chữ được sử dụng bởi giao diện.
settings-interface-appearance-font-placeholder = Phông chữ mặc định
settings-interface-appearance-font-os_font = Phông chữ hệ điều hành
settings-interface-appearance-font-dangofbt_font = Phông chữ mặc định
settings-interface-appearance-font_size = Tỷ lệ phông chữ cơ bản
settings-interface-appearance-font_size-description = Điều này ảnh hưởng đến kích thước phông chữ của toàn bộ giao diện ngoại trừ bảng cài đặt này.

## Notification settings
settings-general-interface-feedback_sound = Âm thanh phản hồi
settings-general-interface-feedback_sound-description = Tùy chọn này sẽ phát âm thanh khi thiết lập lại được kích hoạt.
settings-general-interface-feedback_sound-volume = Âm lượng phản hồi
settings-general-interface-feedback_sound-volume-description = Độ lớn của âm thanh báo đặt lại.
settings-general-interface-connected_trackers_warning = Cảnh báo với thiết bị đã kết nối
settings-general-interface-connected_trackers_warning-description = Tùy chọn này sẽ hiển thị cửa sổ bật lên mỗi khi bạn thử thoát khỏi { -app-name } trong khi có một hoặc nhiều thiết bị theo dõi được kết nối. Nó nhắc nhở bạn tắt trình theo dõi khi bạn hoàn tất để duy trì tuổi thọ pin.

## Behavior settings
settings-interface-behavior = Hành vi
settings-interface-notifications = Thông báo
settings-interface-behavior-desktop_group = Máy tính
settings-interface-behavior-input_group = Điều khiển
settings-interface-behavior-privacy_group = Quyền riêng tư
settings-general-interface-use_tray = Thu nhỏ vào khay hệ thống
settings-general-interface-use_tray-description = Cho phép bạn đóng cửa sổ mà không cần đóng máy chủ { -app-name } để bạn có thể tiếp tục sử dụng nó mà không bị GUI làm phiền.
settings-general-interface-discord_presence = Chia sẻ hoạt động trên Discord
settings-general-interface-discord_presence-description = Cho Discord của bạn biết rằng bạn đang sử dụng { -app-name } cùng với số lượng trình theo dõi IMU bạn đang sử dụng.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Đang dùng { -app-name }
    *[other] Đang dùng { $amount } bộ theo dõi
    }
settings-interface-behavior-error_tracking = Thu thập lỗi qua Sentry.io
settings-interface-behavior-error_tracking-label = Gửi báo cáo lỗi cho nhà phát triển
settings-interface-behavior-error_tracking-summary = Chia sẻ báo cáo lỗi và dữ liệu chẩn đoán để giúp phát hiện và sửa lỗi.
settings-interface-behavior-error_tracking-unconfigured = Chưa cấu hình máy chủ nhận báo cáo lỗi. Báo cáo lỗi không được gửi đến SlimeVR hay bất kỳ máy chủ bên ngoài nào.
settings-interface-behavior-error_tracking-no_personal_data = <b>Chúng tôi không thu thập thông tin cá nhân</b> như địa chỉ IP hoặc thông tin đăng nhập mạng không dây của bạn. { -app-name } tôn trọng quyền riêng tư của bạn!
settings-interface-behavior-error_tracking-collects = Để mang lại trải nghiệm tốt nhất, chúng tôi thu thập:
settings-interface-behavior-error_tracking-collects-errors = Báo cáo lỗi và chỉ số hiệu năng
settings-interface-behavior-error_tracking-collects-system = Thông tin hệ điều hành và phần cứng bộ theo dõi
settings-interface-behavior-error_tracking-collects-recordings = Bản ghi giao diện { -app-name } (các ô nhập văn bản được ẩn)
settings-interface-behavior-error_tracking-collects-usage = Các tính năng bạn sử dụng
settings-interface-behavior-error_tracking-collects-proportions = Tỷ lệ cơ thể của bạn, để giúp cải thiện tính năng tự động đo tỷ lệ
settings-interface-behavior-error_tracking-footer = Dữ liệu này được liên kết với một ID ngẫu nhiên chứ không phải danh tính của bạn, giúp chúng tôi phát hiện lỗi và sự cố của { -app-name }. Dữ liệu được thu thập qua Sentry.io.
settings-interface-behavior-error_tracking-details = Dữ liệu chúng tôi thu thập
settings-interface-behavior-bvh_directory = Thư mục lưu bản ghi BVH
settings-interface-behavior-bvh_directory-description = Để trống nếu bạn muốn chọn tệp mỗi lần ghi. Thay đổi sẽ áp dụng từ lần ghi tiếp theo.
settings-interface-behavior-bvh_directory-label = Thư mục cho bản ghi BVH
settings-interface-behavior-bvh_directory-browse = Chọn thư mục…
settings-interface-behavior-bvh_directory-clear = Xóa
settings-interface-behavior-bvh_directory-placeholder = Hỏi nơi lưu mỗi lần
settings-interface-behavior-skeleton_mesh = Kiểu xem trước bộ xương
settings-interface-behavior-skeleton_mesh-description = Vẽ hình xem trước cơ thể bằng các khối 3D đặc thay vì đường nét đơn giản. Hãy tắt tùy chọn này trên máy cấu hình yếu.
settings-interface-behavior-skeleton_mesh-label = Dùng khối 3D
settings-interface-behavior-skeleton_mesh-lines = Đường nét
settings-interface-behavior-skeleton_mesh-mesh = Khối 3D
settings-interface-behavior-controller_nav = Điều hướng bằng tay cầm chơi game
settings-interface-behavior-controller_nav-description = Di chuyển tiêu điểm trên giao diện bằng tay cầm chơi game: phím D-pad hoặc cần gạt trái di chuyển giữa các điều khiển, nút A để chọn, nút B để quay lại, chỉ hoạt động khi tay cầm đang được kết nối. Giữ Ctrl hoặc Alt cùng các phím mũi tên luôn điều hướng theo cách tương tự.

## Serial settings
settings-serial = Cổng Serial

# This cares about multilines
settings-serial-description = Đây là cổng giao tiếp Serial trực tiếp với tracker
    Hữu dụng nếu cần kiểm tra tracker có hoạt động như mong muốn hay không
settings-serial-connection_lost = Mất kết nối cổng serial. Đang kết nối lại...
settings-serial-busy = Cổng đang được sử dụng để cập nhật firmware, bảng điều khiển sẽ tiếp tục sau khi hoàn tất
settings-serial-opening = Đang mở cổng serial...
settings-serial-open_failed = Không thể mở cổng serial. Hãy kiểm tra xem có chương trình nào khác đang sử dụng cổng này không và bạn có quyền truy cập hay không.
settings-serial-no_port = Chưa chọn thiết bị serial
settings-serial-reboot = Khởi động lại
settings-serial-factory_reset = Khôi phục cài đặt gốc

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Lưu ý:</b> Thao tác này sẽ đặt lại trình theo dõi về cài đặt gốc.
    Đặt lại bao gồm tất cả các cài đặt Wi-Fi và hiệu chuẩn (Calibrate) <b>sẽ bị mất!</b>
settings-serial-factory_reset-warning-ok = Tôi biết mình đang làm gì
settings-serial-factory_reset-warning-cancel = Hủy
settings-serial-serial_select = Chọn cổng Serial
settings-serial-get_wifi_scan = Quét WiFi
settings-serial-enter_pairing = Vào chế độ ghép đôi
settings-serial-exit_pairing = Thoát chế độ ghép đôi
settings-serial-calibrate = Hiệu chỉnh
settings-serial-six_side_calibrate = Hiệu chỉnh 6 mặt
settings-serial-dfu = Vào chế độ DFU
settings-serial-meow = Meo!
settings-serial-save_logs = Lưu vào tệp
settings-serial-send_command = Gửi
settings-serial-send_command-placeholder = Lệnh...
settings-serial-history = Command history
settings-serial-disconnect = Ngắt kết nối
settings-serial-connect = Kết nối
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Cảnh báo:</b> Chạy các lệnh serial có thể dẫn đến mất dữ liệu hoặc làm hỏng (brick) bộ theo dõi.
settings-serial-send_command-warning-ok = Tôi biết mình đang làm gì
settings-serial-send_command-warning-cancel = Hủy
settings-serial-search = Tìm kiếm đầu ra
settings-serial-commands = Lệnh
settings-serial-module = Mô-đun
settings-serial-module-all = Tất cả mô-đun
settings-serial-keep_open = Keep open
settings-serial-keep_open-tooltip = Keep the serial connection open and recording logs when switching pages.
settings-serial-port-offline_history = offline · { $count } lines
settings-serial-topbar-active = Serial: { $port }
settings-serial-topbar-reconnecting = Serial: { $port } (reconnecting…)
settings-serial-topbar-disconnect = Disconnect serial console
settings-serial-event-connected = Connected to { $port } ({ $baud } baud)
settings-serial-event-reconnected = Reconnected to { $port } ({ $baud } baud)
settings-serial-event-disconnected = Disconnected
settings-serial-event-connection_lost = Connection lost ({ $reason }); reconnecting…
settings-serial-event-reconnect_failed = Reconnect failed for { $port }: { $reason }
settings-serial-event-open_failed = Could not open { $port }: { $reason }
settings-serial-event-scan_failed = Could not list serial ports: { $reason }
settings-serial-event-paused_for_tool = Paused while another tool uses the serial port
settings-serial-event-resumed_after_tool = Resumed connection to { $port } ({ $baud } baud)

## Logs settings
settings-logs = Nhật ký
settings-logs-description = Theo dõi nhật ký trực tiếp. Khi cần hỗ trợ, hãy xuất nhật ký và đính kèm tệp .zip vào tin nhắn của bạn.
settings-logs-tab-live = Trực tiếp
settings-logs-tab-files = Tệp ({ $count })
settings-logs-copy = Sao chép các dòng đang hiển thị
settings-logs-export_all = Xuất toàn bộ nhật ký (.zip)
settings-logs-export-title = Xuất nhật ký
settings-logs-export-all = Tất cả tệp nhật ký (.zip)
settings-logs-export-all-description = Mọi tệp nhật ký, dùng cho báo cáo lỗi
settings-logs-export-source = Chỉ các tệp của { $source } (.zip)
settings-logs-export-selected =
    { $count ->
    *[other] Xuất { $count } tệp đã chọn (.zip)
    }
settings-logs-sources = Nguồn
settings-logs-module = Mô-đun
settings-logs-module-all = Tất cả mô-đun
settings-logs-source-all = Tất cả
settings-logs-source-dangofbt_server = Máy chủ
settings-logs-source-gui = Giao diện (GUI)
settings-logs-source-openvr_driver = Trình điều khiển OpenVR
settings-logs-source-bindings_provider = Phím tắt SteamVR
settings-logs-level = Mức độ
settings-logs-level-debug = Gỡ lỗi (Debug)
settings-logs-level-info = Thông tin (Info)
settings-logs-level-warn = Cảnh báo
settings-logs-level-error = Lỗi
settings-logs-logger = Trình ghi nhật ký
settings-logs-logger-all = Tất cả
settings-logs-search = Tìm kiếm thông báo
settings-logs-filters = Bộ lọc
settings-logs-details-show = Hiện chi tiết
settings-logs-details-hide = Ẩn chi tiết
settings-logs-new_lines = { $count } dòng mới
settings-logs-status-live = Trực tiếp
settings-logs-status-paused = Đã tạm dừng
settings-logs-status-file = Tệp
settings-logs-lines = { $total } dòng
settings-logs-lines-filtered = { $shown } / { $total } dòng
settings-logs-pause = Tạm dừng
settings-logs-resume = Tiếp tục
settings-logs-clear = Xóa hiển thị
settings-logs-open_folder = Mở thư mục nhật ký
settings-logs-back = Quay lại danh sách tệp
settings-logs-viewing = Đang xem { $name }
settings-logs-files-empty = Chưa có tệp nhật ký nào.
settings-logs-files-current = hiện tại
settings-logs-files-part = Phần { $part }
settings-logs-files-count = { $count } tệp
settings-logs-files-view = Xem
settings-logs-files-save = Lưu
settings-logs-order-oldest_first = Cũ nhất trước
settings-logs-order-newest_first = Mới nhất trước
settings-logs-jump_latest = Tới mới nhất

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = Trong menu hành động của VRChat, chọn OSC > Bật. Bạn vẫn có thể nhận thông tin avatar khi dùng SteamVR để theo dõi chuyển động.
settings-osc-vrchat-output_group = Đầu ra
settings-osc-vrchat-network_group = Mạng
settings-osc-vrchat-enable = Bộ theo dõi OSC
settings-osc-vrchat-enable-description = Gửi vị trí và hướng của từng bộ theo dõi đến VRChat qua OSC. Dùng tùy chọn này khi chạy VRChat độc lập trên kính VR.
settings-osc-vrchat-avatar = Nhận thông tin avatar
settings-osc-vrchat-avatar-description = Độ cao của kính VR và khoảng cách giữa hai cổ tay được xác định từ dữ liệu theo dõi, không phải từ bộ xương của avatar.
settings-osc-vrchat-avatar-id = ID avatar
settings-osc-vrchat-eye-height = Độ cao tầm mắt của avatar (sau khi điều chỉnh tỉ lệ)
settings-osc-vrchat-headset-height = Độ cao của kính VR (trong không gian theo dõi)
settings-osc-vrchat-wrist-distance = Khoảng cách giữa hai cổ tay
settings-osc-vrchat-wrist-hint = Trong VRChat, hãy vào mục “Theo dõi và IK” và cho phép chia sẻ dữ liệu theo dõi đầu và cổ tay qua OSC.
settings-osc-vrchat-waiting = Chưa nhận được
settings-driver-tracker-output = Gửi dữ liệu bộ theo dõi đến SteamVR
settings-driver-tracker-output-description = Khi tắt tùy chọn này, bạn vẫn nhận được dữ liệu từ kính VR và tay cầm.
settings-routing-dual-title = Hai đầu ra cho bộ theo dõi
settings-routing-dual-auto = Chế độ định tuyến tự động ưu tiên SteamVR. Ở chế độ thủ công, nếu bạn gửi dữ liệu của cùng một bộ phận cơ thể qua cả hai kết nối, VRChat có thể hiển thị các bộ theo dõi trùng lặp.
settings-routing-dual-overlap = Cả hai đầu ra đều được đặt để gửi dữ liệu của cùng các bộ phận cơ thể. VRChat có thể hiển thị hai nhóm bộ theo dõi.
settings-routing-only-driver = Chỉ dùng SteamVR
settings-routing-only-osc = Chỉ dùng OSC
settings-routing-keep-both = Giữ cả hai đầu ra
settings-osc-vrchat-network = Cổng mạng
settings-osc-vrchat-network-port_in =
    .label = Cổng vào
    .placeholder = Cổng vào (Mặc định: 9001)
settings-osc-vrchat-network-port_out =
    .label = Cổng ra
    .placeholder = Cổng ra (Mặc định: 9000)
settings-osc-vrchat-network-address = Địa chỉ mạng
settings-osc-vrchat-network-address-description-v1 = Chọn địa chỉ để gửi dữ liệu đến. Có thể giữ nguyên cho VRChat.
settings-osc-vrchat-network-address-placeholder = Địa chỉ IP của VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = Trạng thái
settings-osc-vrchat-status-input = Đầu vào
settings-osc-vrchat-status-tracking = Góc quay
settings-osc-vrchat-status-output = Đầu ra
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Không lắng nghe
settings-osc-vrchat-status-input-listening = Đang lắng nghe trên cổng {$port}
settings-osc-vrchat-status-input-last-data = Dữ liệu gần nhất từ VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = Chưa nhận được dữ liệu từ VRChat.
settings-osc-vrchat-status-tracking-received = Tư thế nhận được gần nhất: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = Đã kết nối với VRChat, nhưng không nhận được dữ liệu theo dõi đầu/cổ tay. Hãy bật tùy chọn dữ liệu theo dõi OSC trong cài đặt của VRChat. <OscTrackingLink>Xem cách bật.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Đang chờ kết nối với VRChat.
settings-osc-vrchat-status-output-idle = Không có mục tiêu
settings-osc-vrchat-status-output-waiting = Mục tiêu {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Đang gửi tới {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Mục tiêu {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Khung hình gửi gần nhất: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Chưa gửi khung hình nào.
settings-osc-vrchat-status-source-manual = thủ công
settings-osc-vrchat-status-source-auto = tự động phát hiện
settings-osc-vrchat-status-oscquery-disabled = OSCQuery đã tắt
settings-osc-vrchat-status-oscquery-advertising = Đang quảng bá trên cổng {$port}
settings-osc-vrchat-status-oscquery-searching = Chưa tìm thấy ứng dụng VRChat nào.
settings-osc-vrchat-status-oscquery-manual = Đang dùng cấu hình mạng thủ công.
settings-osc-vrchat-status-oscquery-discovered-title = Các ứng dụng VRChat đã phát hiện:
settings-osc-vrchat-status-oscquery-switch = Chuyển
settings-osc-vrchat-status-oscquery-active = Đang dùng
settings-osc-vrchat-status-network-mode = Chế độ mạng
settings-osc-vrchat-status-network-mode-auto = Tự động
settings-osc-vrchat-status-network-mode-manual = Thủ công
settings-osc-vrchat-status-network-mode-manual_only = Chỉ áp dụng khi chế độ mạng là thủ công.
settings-osc-vrchat-status-network-mode-description = Chế độ tự động phát hiện VRChat qua OSCQuery. Chế độ thủ công sử dụng địa chỉ và các cổng đã cấu hình.
settings-osc-vrchat-status-network-manual-description = Cấu hình thủ công cổng đầu vào cục bộ và mục tiêu VRChat OSC.
settings-osc-vrchat-status-badge-idle = Nhàn rỗi
settings-osc-vrchat-status-badge-listening = Đang lắng nghe
settings-osc-vrchat-status-badge-ready = Sẵn sàng
settings-osc-vrchat-status-badge-found = Đã tìm thấy
settings-osc-vrchat-status-badge-searching = Đang tìm kiếm
settings-osc-vrchat-status-badge-disabled = Đã tắt
settings-osc-vrchat-status-badge-error = Lỗi
settings-osc-vrchat-status-badge-received = Đã nhận
settings-osc-vrchat-status-badge-not-sent = Chưa gửi
settings-osc-vrchat-status-badge-unknown = Không rõ

## VMC OSC settings
settings-osc-vmc = Bắt chuyển động ảo (VMC)
settings-osc-vmc-description = Thay đổi cài đặt cụ thể cho giao thức VMC (Virtual Motion Capture) để gửi dữ liệu thân của { -app-name } và nhận dữ liệu thân từ các ứng dụng khác.
settings-mocap-position_group = Định vị khi mocap
settings-mocap-bvh_group = Ghi BVH
settings-osc-vmc-output_group = Truyền dữ liệu VMC
settings-osc-vmc-network_group = Mạng
settings-osc-vmc-enable = Bật VMC
settings-osc-vmc-enable-description = Cho phép nhận và gửi dữ liệu OSC
settings-osc-vmc-network = Cổng mạng (Network ports)
settings-osc-vmc-network-description = Đặt các cổng để nghe và gửi dữ liệu qua VMC.
settings-osc-vmc-network-port_in =
    .label = Cổng vào (Port In)
    .placeholder = Cổng vào (mặc định: 39540)
settings-osc-vmc-network-port_out =
    .label = Cổng ra (Port out)
    .placeholder = Cổng ra (mặc định: 39539)
settings-osc-vmc-network-address = Địa chỉ mạng (Network address)
settings-osc-vmc-network-address-description = Chọn địa chỉ để gửi dữ liệu qua VMC.
settings-osc-vmc-network-address-placeholder = Địa chỉ IPv4
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = Model VRM
settings-osc-vmc-vrm-description = Tải mô hình VRM hoặc GLB để dùng tỷ lệ xương của mô hình cho VMC.
settings-osc-vmc-vrm-untitled_model = Mô hình chưa đặt tên
settings-osc-vmc-vrm-file_select = Kéo và thả mô hình để sử dụng hoặc <u>duyệt file</u>
settings-osc-vmc-anchor_hip = Cố định ở hông
settings-osc-vmc-anchor_hip-description = Giữ hông cố định khi bạn ngồi phát trực tiếp. Tắt tùy chọn này để hông di chuyển theo bạn.
settings-osc-vmc-mirror_tracking = Phản chiếu ngược theo dõi cơ thể
settings-osc-vmc-mirror_tracking-description = Phản chiếu theo dõi theo chiều ngang.
settings-osc-vmc-status-input = Đầu vào
settings-osc-vmc-status-output = Đầu ra
settings-osc-vmc-status-vrm = Mô hình VRM
settings-osc-vmc-status-input-idle = Không lắng nghe
settings-osc-vmc-status-input-listening = Đang lắng nghe trên cổng {$port}
settings-osc-vmc-status-input-last-data = Dữ liệu nhận được gần nhất: {$elapsed}.
settings-osc-vmc-status-input-no-data = Chưa nhận được dữ liệu nào.
settings-osc-vmc-status-output-idle = Không có mục tiêu
settings-osc-vmc-status-output-waiting = Mục tiêu {$address}:{$port}, chưa gửi khung hình nào
settings-osc-vmc-status-output-sending = Đang gửi tới {$address}:{$port}
settings-osc-vmc-status-output-target = Mục tiêu {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Khung hình gửi gần nhất: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Chưa gửi khung hình nào.
settings-osc-vmc-status-vrm-none = Chưa tải mô hình, đang sử dụng độ lệch xương ước tính.
settings-osc-vmc-status-vrm-loaded = Đã tải mô hình, đang sử dụng độ lệch xương của mô hình.
settings-osc-vmc-status-title = Trạng thái
settings-osc-vmc-status-badge-idle = Nhàn rỗi
settings-osc-vmc-status-badge-listening = Đang lắng nghe
settings-osc-vmc-status-badge-ready = Sẵn sàng
settings-osc-vmc-status-badge-disabled = Đã tắt
settings-osc-vmc-status-badge-error = Lỗi

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Cổng vào và cổng ra không được giống nhau!
settings-osc-common-network-port_banned_error = Không thể sử dụng cổng { $port }!

## Advanced settings
settings-utils-advanced = Cài đặt mở rộng
settings-utils-advanced-danger_zone = Khu vực nguy hiểm
settings-utils-advanced-danger_zone-description = Các thao tác này sẽ xóa cài đặt của bạn và không thể hoàn tác.
settings-utils-advanced-reset-gui = Đặt lại cài đặt GUI
settings-utils-advanced-reset-gui-description = Khôi phục cài đặt mặc định cho giao diện.
settings-utils-advanced-reset-gui-label = Đặt lại GUI
settings-utils-advanced-reset-server = Đặt lại cài đặt theo dõi
settings-utils-advanced-reset-server-description = Chuyển về hồ sơ mặc định và khôi phục cài đặt theo dõi mặc định của chúng.
settings-utils-advanced-reset-server-label = Đặt lại theo dõi
settings-utils-advanced-reset-all = Đặt lại tất cả cài đặt
settings-utils-advanced-reset-all-description = Khôi phục cài đặt mặc định cho giao diện, đồng thời chuyển về hồ sơ mặc định với các cài đặt theo dõi mặc định.
settings-utils-advanced-reset-all-label = Đặt lại tất cả
settings-utils-advanced-reset_warning = <b>Cảnh báo:</b> Thao tác này sẽ đặt lại { $type ->
    [gui] cài đặt giao diện
    [server] cài đặt theo dõi
    *[all] tất cả cài đặt
    } của bạn về mặc định.{ $type ->
    [gui] {""}
    *[other] {" "}Bạn sẽ được chuyển về hồ sơ cài đặt và hồ sơ người dùng mặc định.
    }
    Bạn có chắc chắn muốn thực hiện việc này không?
settings-utils-advanced-reset_warning-reset = Đặt lại cài đặt
settings-utils-advanced-reset_warning-cancel = Hủy
settings-utils-advanced-folders_group = Thư mục
settings-utils-advanced-open_data-v1 = Thư mục cấu hình
settings-utils-advanced-open_data-description-v1 = Mở thư mục cấu hình của { -app-name } trong trình quản lý tệp, nơi chứa các tệp cấu hình
settings-utils-advanced-open_data-label = Mở thư mục
settings-utils-advanced-open_logs = Thư mục nhật ký
settings-utils-advanced-open_logs-description = Mở thư mục nhật ký của { -app-name } trong trình quản lý tệp, nơi chứa các tệp nhật ký của ứng dụng
settings-utils-advanced-open_logs-label = Mở thư mục

## Home Screen
settings-home-list-layout = Bố cục danh sách bộ theo dõi
settings-home-list-layout-desc = Chọn một trong các bố cục hiển thị cho màn hình chính
settings-home-list-layout-grid = Lưới
settings-home-list-layout-table = Bảng
settings-home-table_columns = Các cột của bảng
settings-home-table_columns-desc = Chọn các cột hiển thị trong bảng bộ theo dõi
settings-home-table_columns-move_up = Chuyển { $column } sang trái
settings-home-table_columns-move_down = Chuyển { $column } sang phải
settings-home-display_group = Hiển thị
settings-home-tracker_display = Thông tin bộ theo dõi
settings-home-tracker_display-desc = Chọn các thông tin chi tiết bổ sung hiển thị trên bộ theo dõi
settings-home-tracker_display-battery_runtime_estimate = Thời lượng pin ước tính
settings-home-tracker_display-battery_voltage = Điện áp pin
settings-home-tracker_display-numeric_signal = Cường độ tín hiệu dạng số
settings-home-tracker_display-status_details = Chi tiết trạng thái bộ theo dõi
settings-home-sidebar = Hiện bảng bên phải
settings-home-sidebar-desc = Hiển thị bảng danh sách kiểm tra theo dõi và xem trước khung xương 3D trên màn hình chính máy tính.
settings-home-sidebar_layout = Bố cục bảng bên phải
settings-home-sidebar_layout-desc = Chọn chia đều bảng cho danh sách kiểm tra và xem trước 3D hay mở rộng đầy bảng từng mục một.
settings-home-sidebar_layout-split = Chia đôi (50/50)
settings-home-sidebar_layout-full = Đầy bảng (mở rộng mục đang chọn)
settings-home-preview_height = Hiển thị chiều cao trong xem trước 3D
settings-home-preview_height-desc = Hiển thị nhãn chiều cao ước tính hoặc chiều cao đứng ở góc trên bên trái của khung xem trước khung xương 3D.

## Tracking Checklist
settings-tracking_checklist-active_steps = Các bước đang bật
settings-tracking_checklist-active_steps-desc = Chọn các bước sẽ xuất hiện trong danh sách kiểm tra theo dõi. Tắt một bước sẽ ẩn bước đó cho đến khi bạn bật lại, khác với Bỏ qua chỉ có hiệu lực trong phiên hiện tại.

## Setup/onboarding menu
onboarding-skip = Bỏ qua cài đặt
onboarding-continue = Tiếp tục
onboarding-previous_step = Quay lại
onboarding-setup_warning = <b>Lưu ý:</b> Trình thiết lập ban đầu là cần thiết để theo dõi tốt,
    bước này cần thiết nếu đây là lần đầu tiên bạn sử dụng { -app-name }.
onboarding-setup_warning-skip = Bỏ qua cài đặt
onboarding-setup_warning-cancel = Tiếp tục thiết lập

## Quiz
onboarding-quiz_continue = Tiếp tục
onboarding-quiz_back = Khuỷu tay ra sau
onboarding-quiz-slimeset-title = Bạn đang kết nối loại bộ theo dõi nào?
onboarding-quiz-slimeset-official-sets = Bộ theo dõi SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = Bộ theo dõi bên thứ ba hoặc tự chế (DIY)
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 và V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Bộ theo dõi kết nối Wi-Fi
onboarding-quiz-slimeset-answer-dongle = Bộ theo dõi kết nối qua dongle
onboarding-quiz-usage-title = Bạn sử dụng bộ theo dõi cho mục đích gì?
onboarding-quiz-usage-description = Nếu bạn dự định sử dụng { -app-name } cho nhiều mục đích, bạn có thể thay đổi các cài đặt liên quan sau.
onboarding-quiz-usage-answer-VRC = Chơi game VR (ví dụ: VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Bắt chuyển động (Mocap) và VTubing
onboarding-quiz-runtime-title = Bạn chạy trò chơi qua SteamVR hay trực tiếp trên kính VR (độc lập)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Độc lập (Standalone)
onboarding-quiz-mocap_preferences-title = Tùy chọn Mocap
onboarding-quiz-mocap_preferences-desc = Chọn cách bạn dự định sử dụng { -app-name } cho mocap hoặc VTubing
onboarding-quiz-mocap_preferences-playspace-title = Tư thế sử dụng của bạn là gì?
onboarding-quiz-mocap_preferences-playspace-desc = Nếu chọn đứng, { -app-name } sẽ cố gắng theo dõi chuyển động đi lại thay vì cố định bạn tại một chỗ.
onboarding-quiz-mocap_preferences-playspace-sitting = Ngồi
onboarding-quiz-mocap_preferences-playspace-standing = Đứng
onboarding-quiz-mocap_preferences-vrm_model-title = Bạn có mô hình VRM không? (Tùy chọn)
onboarding-quiz-mocap_preferences-vrm_model-desc = Tải mô hình VRM sẽ cải thiện chất lượng theo dõi và khả năng tương thích với các ứng dụng dùng VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Bạn có đang đeo bộ theo dõi hoặc kính VR trên đầu không?
onboarding-quiz-mocap_preferences-head_tracker-yes = Có
onboarding-quiz-mocap_preferences-head_tracker-no = Không
onboarding-quiz-mocap_preferences-head_tracker_location-title = Bộ theo dõi trên đầu của bạn được đặt ở đâu?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Trán
onboarding-quiz-mocap_preferences-head_tracker_location-face = Mặt

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Quay lại
onboarding-wifi_creds-v2 = Bộ theo dõi dùng Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = Hầu hết các bộ theo dõi (như bộ theo dõi SlimeVR 1.0, 1.1 và 1.2) dùng Wi-Fi để kết nối với máy chủ.
    Hãy nhập thông tin đăng nhập của mạng Wi-Fi mà thiết bị của bạn đang kết nối.
onboarding-wifi_creds-continue = Tiếp tục với Wi-Fi
onboarding-wifi_creds-submit = Gửi
onboarding-wifi_creds-retry = Thử lại
onboarding-wifi_creds-ssid-label = Tên hiển thị
onboarding-wifi_creds-ssid =
    .placeholder = Nhập tên Wi-Fi
onboarding-wifi_creds-ssid-required = Cần nhập tên Wi-Fi
onboarding-wifi_creds-ssid-scan =
    .placeholder = Chọn mạng Wi-Fi
onboarding-wifi_creds-network_band_tip = Bộ theo dõi chỉ hỗ trợ mạng Wi-Fi 2.4GHz. Nếu mạng của bạn không xuất hiện trong danh sách, hãy đảm bảo bộ định tuyến đã bật băng tần 2.4GHz.
onboarding-wifi_creds-scan_idle = Cắm một bộ theo dõi qua USB để quét các mạng Wi-Fi xung quanh.
onboarding-wifi_creds-scanning = Đang quét mạng Wi-Fi...
onboarding-wifi_creds-scan_unsupported = Firmware của bộ theo dõi này chưa hỗ trợ quét Wi-Fi. Hãy nhập tên mạng thủ công.
onboarding-wifi_creds-scan_failed = Quét Wi-Fi trên bộ theo dõi thất bại.
onboarding-wifi_creds-scan_error_no_device = Không tìm thấy bộ theo dõi nào qua USB để quét mạng Wi-Fi.
onboarding-wifi_creds-scan_error_no_logs = Không thể đọc nhật ký cổng nối tiếp từ bộ theo dõi trong quá trình quét Wi-Fi.
onboarding-wifi_creds-rescan = Quét lại
onboarding-wifi_creds-enter_manually = Không thấy mạng của bạn? Nhập thủ công
onboarding-wifi_creds-use_scanned = Chọn từ danh sách mạng đã quét
onboarding-wifi_creds-password =
    .label = Mật khẩu
    .placeholder = Nhập mật khẩu Wi-Fi của bạn
onboarding-wifi_creds-dongle-title = Bộ theo dõi dùng dongle
onboarding-wifi_creds-dongle-description = Nếu bộ theo dõi của bạn đi kèm dongle, chỉ cần cắm nó vào thiết bị là bạn có thể bắt đầu sử dụng!
onboarding-wifi_creds-dongle-wip = Phần này đang được phát triển. Một trang riêng để quản lý các bộ theo dõi kết nối qua dongle sẽ sớm được ra mắt.
onboarding-wifi_creds-dongle-continue = Tiếp tục với dongle
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Không tìm thấy quy tắc truy cập phần cứng udev
install-info_udev-rules_warning = Cần có quy tắc truy cập qua udev để truy cập serial console và kết nối dongle. Hãy dán lệnh sau vào terminal để thêm quy tắc udev.
install-info_udev-rules_modal_button = Đóng
install-info_udev-rules_modal-dont-show-again_checkbox = Không hiển thị lại

## Setup start
onboarding-home = Chào mừng bạn đến với { -app-name }!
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
onboarding-home-start = Bắt đầu thiết lập!

## Tracker connection setup
onboarding-connect_tracker-title = Kết nối tracker
onboarding-connect_tracker-description = Nhập thông tin mạng Wi-Fi bên dưới và gửi một lần. Mọi tracker bạn kết nối qua USB, dù bây giờ hay sau này, đều sẽ tự động dùng thông tin đó.
onboarding-connect_tracker-learn_more = Tìm hiểu thêm
onboarding-connect_tracker-issue-serial = Có vấn đề với việc kết nối? Kiểm tra thông tin qua cổng Serial
onboarding-connect_tracker-usb = Tracker USB
onboarding-connect_tracker-tracker_mac_name = Tracker Wi-Fi ({ $suffix })
onboarding-connect_tracker-tracker_port_name = Tracker USB ({ $port })
onboarding-connect_tracker-network_profile-ignore = Tôi đã cấu hình tường lửa và biết rõ mình đang làm gì
onboarding-connect_tracker-waiting_first_title = Đang chờ tracker đầu tiên
onboarding-connect_tracker-waiting_first_desc = Cắm một tracker qua USB để bắt đầu.
onboarding-connect_tracker-scan_results_title = Chọn mạng và nhập mật khẩu
onboarding-connect_tracker-scan_results_desc = Nhập thông tin Wi-Fi ở bên trái để kết nối tracker của bạn.
onboarding-connect_tracker-all_caught_up = Đã thiết lập xong tất cả. Bạn có thể cắm thêm bất cứ lúc nào
onboarding-connect_tracker-shake_tip = Không biết cái nào là cái nào? Lắc nhẹ một tracker để thấy nó sáng nổi bật trong danh sách.
onboarding-connect_tracker-close = Đóng
onboarding-connect_tracker-connection_status-serial_init = Kết nối với thiết bị nối tiếp serial
onboarding-connect_tracker-connection_status-obtaining_mac_address = Đang lấy địa chỉ MAC của tracker
onboarding-connect_tracker-connection_status-provisioning = Đang gửi thông tin Wi-Fi
onboarding-connect_tracker-connection_status-connecting = Đang gửi thông tin Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = Đang tìm máy chủ
onboarding-connect_tracker-connection_status-connection_error = Không thể kết nối đến Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Không thể tìm thấy máy chủ
onboarding-connect_tracker-connection_status-done = Đã kết nối đến máy chủ
onboarding-connect_tracker-connection_status-no_serial_log = Không thể lấy nhật ký từ tracker
onboarding-connect_tracker-connection_status-no_serial_device_found = Không tìm thấy tracker qua USB
onboarding-connect_tracker-connection_error-desc = Hãy đảm bảo bạn đã nhập đúng tên Wi-Fi (SSID) và mật khẩu, đồng thời mạng 2.4GHz đang bật.
onboarding-connect_tracker-could_not_find_server-desc = Tracker đã kết nối Wi-Fi nhưng không tìm thấy máy chủ { -app-name } trong mạng nội bộ. Hãy kiểm tra cài đặt tường lửa của bạn.
onboarding-connect_serial-error-modal-no_serial_log = Tracker đã bật chưa?
onboarding-connect_serial-error-modal-no_serial_log-desc = Hãy đảm bảo tracker đã được bật và kết nối với máy tính của bạn.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Không có tracker đã giao
    [one] 1 tracker đã giao
    *[other] { $amount } tracker đã giao
    }
onboarding-connect_tracker-setting_up = Đang thiết lập ({ $amount })
onboarding-connect_tracker-next = Đã kết nối với tất cả tracker

## Tracker assignment setup
onboarding-assign_trackers-title = Gán tracker
onboarding-assign_trackers-description = Hãy chọn vị trí cho từng tracker. Nhấp vào vị trí trên cơ thể nơi bạn muốn gắn tracker.
onboarding-assign_trackers-drag_description = Nhấp vào một bộ phận cơ thể để gán tracker. Kéo tracker vào ô trống để di chuyển hoặc thả lên tracker khác để đổi chỗ.
onboarding-assign_trackers-reset_assignments = Đặt lại tất cả vị trí gán

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } trên 1 tracker đã giao
    *[other] { $assigned } trên { $trackers } tracker đã giao
    }
onboarding-assign_trackers-all_assigned-title = Đã gán tất cả tracker!
onboarding-assign_trackers-all_assigned-description = Bạn đã sẵn sàng chuyển sang bước tiếp theo
onboarding-assign_trackers-no_trackers-title = Chưa kết nối tracker nào
onboarding-assign_trackers-no_trackers-description = Kết nối một tracker để bắt đầu gán vào bộ phận cơ thể
onboarding-assign_trackers-no_trackers-connect = Kết nối tracker
onboarding-assign_trackers-show_all = Hiện tất cả bộ phận cơ thể
onboarding-assign_trackers-show_all-short = Hiện tất cả bộ phận
onboarding-assign_trackers-tap_modal-title = Gõ nhẹ để gán
onboarding-assign_trackers-tap_modal-description = Gõ nhẹ hai lần vào tracker bạn muốn gán, hoặc nhấn nút trên tracker một lần. Bạn cũng có thể kéo thả tracker từ danh sách.
onboarding-assign_trackers-tap_modal-cancel = Hủy
onboarding-assign_trackers-mobile-idle_title = Còn { $remaining } tracker chưa gán
onboarding-assign_trackers-mobile-idle_hint = Nhấn vào một vị trí trên cơ thể, hoặc mở danh sách bên dưới
onboarding-assign_trackers-mobile-idle_hint-open = Chọn một tracker, rồi nhấn vào vị trí tương ứng trên cơ thể
onboarding-assign_trackers-mobile-choose_tracker = Chọn tracker cho { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Hoặc gõ nhẹ hai lần vào tracker trên người bạn
onboarding-assign_trackers-mobile-choose_tracker-current = Hiện tại: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Chọn vị trí cho { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Nhấn vào một vị trí trên hình cơ thể phía trên
onboarding-assign_trackers-mobile-unassign = Bỏ gán { $part }
onboarding-assign_trackers-role-controller = Tay cầm
onboarding-assign_trackers-role-fallback = Dự phòng
onboarding-assign_trackers-tab-body = Cơ thể
onboarding-assign_trackers-tab-fingers = Ngón tay
onboarding-assign_trackers-tab-toes = Ngón chân
onboarding-assign_trackers-side-right = Phải
onboarding-assign_trackers-side-left = Trái

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Bên cơ thể

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Xem hình phản chiếu
onboarding-assign_trackers-finger-thumb = Ngón cái
onboarding-assign_trackers-finger-index = Ngón trỏ
onboarding-assign_trackers-finger-middle = Ngón giữa
onboarding-assign_trackers-finger-ring = Ngón áp út
onboarding-assign_trackers-finger-little = Ngón út
onboarding-assign_trackers-toes-middle = Các ngón chân giữa
onboarding-assign_trackers-toe-big = Ngón chân cái
onboarding-assign_trackers-toe-index = Ngón chân trỏ
onboarding-assign_trackers-toe-middle = Ngón chân giữa
onboarding-assign_trackers-toe-ring = Ngón chân áp út
onboarding-assign_trackers-toe-little = Ngón chân út
onboarding-assign_trackers-joint-distal = Đốt xa
onboarding-assign_trackers-joint-intermediate = Đốt giữa
onboarding-assign_trackers-joint-proximal = Đốt gần
onboarding-assign_trackers-joint-metacarpal = Xương bàn tay

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part } đã được gán nhưng bạn cũng cần gán thêm { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required = { $parts } vẫn cần được gán tracker

## Tracker mounting method choose
onboarding-choose_mounting = Bạn muốn dùng phương pháp hiểu chuần nào?

# Multiline text
onboarding-choose_mounting-description = Hướng lắp đặt chính xác cho vị trí của thiết bị theo dõi trên cơ thể của bạn.

## Mounting method
mounting_method_modal-title = Bạn muốn hiệu chỉnh hướng gắn tracker theo cách nào?
mounting_method_modal-description = Hướng gắn giúp hiệu chỉnh lại chiều đặt của tracker trên cơ thể bạn. Bạn có thể thay đổi cách này sau trong phần cài đặt.

# Italicized text
mounting_method-preparation = Trước khi hiệu chỉnh bằng bước chân hoặc tư thế, hãy đứng thẳng và đặt lại toàn bộ.
mounting_method-recommended = Khuyên dùng
mounting_method-select = Chọn
mounting_method-step = Hiệu chỉnh bước đi
mounting_method-step-description = Bắt đầu bằng một bước về phía trước. Chế độ có hướng dẫn có thể yêu cầu bạn thực hiện thêm động tác.
mounting_method-step-needs_positional_head = Cần có headset hoặc tracker hỗ trợ theo dõi vị trí.
mounting_method-pose = Hiệu chỉnh tư thế
mounting_method-pose-description = Giữ tư thế trượt tuyết để hiệu chỉnh tracker của bạn.
mounting_method-manual = Chọn hướng thủ công
mounting_method-manual-description = Tự chọn hướng gắn thủ công cho từng tracker.

## Tracker step mounting setup
onboarding-step_mounting-title = Hiệu chỉnh hướng gắn bằng bước đi
onboarding-step_mounting-description = Để tracker hoạt động đúng, chúng tôi cần gán hướng gắn cho các tracker nhằm căn khớp với cách bạn đeo chúng trên thực tế.
onboarding-step_mounting-step-title = Hiệu chỉnh hướng gắn bằng bước đi
onboarding-step_mounting-step-0 = 1. Nhấn nút "Hiệu chỉnh hướng gắn".
onboarding-step_mounting-step-1 = 2. Bước chân trái thẳng về phía trước một bước, rồi đưa chân phải lên ngang chân trái. Đứng thẳng và giữ yên, hai chân rộng bằng hông, hai tay buông dọc thân người.

## Step mounting calibration
step_mounting-title = Hiệu chỉnh hướng gắn bằng bước đi

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Bước chân trái thẳng về phía trước một bước, rồi đưa chân phải lên ngang chân trái. Đứng thẳng và giữ yên, hai chân rộng bằng hông, hai tay buông dọc thân người.
step_mounting-instructions-RECORDING = Giữ nguyên tư thế sau khi dừng lại, hệ thống vẫn đang ghi nhận.
step_mounting-instructions-NEED_MORE_MOVEMENT = Làm theo động tác tiếp theo trên màn hình, rồi đứng thẳng lại, buông tay và giữ yên.
step_mounting-instructions-PROCESSING = Vui lòng đợi, đang tính toán độ lệch hướng gắn...
step_mounting-status-WAITING_FOR_MOVEMENT = Đang chờ chuyển động...
step_mounting-status-RECORDING = Đang ghi lại bước đi của bạn...
step_mounting-status-NEED_MORE_MOVEMENT = Hãy bước thêm một bước hoặc bước lùi lại...
step_mounting-status-PROCESSING = Đang xử lý...
step_mounting-status-DONE = Xong!
step_mounting-status-ERROR_NO_DATA = Không phát hiện thấy chuyển động nào. Hãy thử lại.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Hướng đo được qua các động tác không nhất quán. Hãy thử lại, làm theo động tác hướng dẫn mà không xoay người, rồi đứng thẳng lại.
step_mounting-status-ERROR_TIMEOUT = Hết thời gian chờ chuyển động. Hãy thử lại.
step_mounting-cancel = Hủy
step_mounting-close = Đóng
step_mounting-recording = Thiết bị này lưu 8 bản ghi dữ liệu cảm biến gần nhất. Tìm các tệp step-*.tsv trong thư mục nhật ký.
step_mounting-open-error = Không mở được thư mục nhật ký.
step_mounting-next = Bước tiếp theo
step_mounting-retry = Thử lại
step_mounting-intro = Bước một bước về phía trước để hiệu chỉnh hướng gắn tracker. Nếu cần thêm dữ liệu, hãy làm từng động tác bổ sung theo hướng dẫn.
step_mounting-quick-intro = Nhìn thẳng và đứng yên đến khi có tín hiệu bắt đầu. Nếu bật âm thanh, bạn sẽ nghe thấy tiếng báo. Bước chân trái thẳng về phía trước một bước, rồi đưa chân phải lên ngang chân trái. Đứng thẳng và giữ yên, hai chân rộng bằng hông, hai tay buông dọc thân người. Không cần làm thêm động tác nào.
step_mounting-quick-partial = Chỉ những tracker không có dữ liệu dùng được mới giữ thiết lập cũ. Hãy thử “Có hướng dẫn” trong phần cài đặt.
step_mounting-space = Dọn chỗ để có thể bước thoải mái và giơ hai tay. Luôn ở trong vùng theo dõi của kính VR.
step_mounting-stance = Đứng thẳng, hai bàn chân song song và cách nhau một khoảng bằng chiều rộng hông. Thả lỏng hai tay dọc thân người, nhìn thẳng và đứng yên đến khi có tín hiệu di chuyển.
step_mounting-ready = Đã sẵn sàng. Giữ tư thế đứng thẳng này khi nhấn Bắt đầu.
step_mounting-checking = Đang kiểm tra xem tracker và kính VR đã sẵn sàng chưa…
step_mounting-keep-facing = Luôn nhìn về cùng một hướng. Đừng quay đầu nhìn màn hình khi đang di chuyển.
step_mounting-prepare-next = Động tác tiếp theo
step_mounting-prepare-repeat = Chưa nhận diện rõ động tác vừa rồi. Hãy chuẩn bị lặp lại động tác đó.
step_mounting-countdown = Giữ yên. Bắt đầu sau { $seconds } giây
step_mounting-start-now = Bắt đầu ngay
step_mounting-repeat-now = Lặp lại động tác này ngay
step_mounting-motion-Stand-title = Đứng thẳng và giữ yên
step_mounting-motion-Stand-description = Đặt hai bàn chân song song, rộng bằng hông, cả hai lòng bàn chân áp sát sàn. Buông tay, nhìn thẳng và chờ hướng dẫn tiếp theo rồi mới di chuyển.
step_mounting-motion-Step-title = Bước một bước thoải mái
step_mounting-motion-Step-description = Bước chân trái thẳng về phía trước một bước, rồi đưa chân phải lên ngang chân trái. Đứng thẳng và giữ yên, hai chân rộng bằng hông, hai tay buông dọc thân người.
step_mounting-side-warning = Bên phải di chuyển trước. Nếu bạn bước chân trái trước, hãy kiểm tra các vị trí đã gán này.
step_mounting-side-arm = Đổi bên nếu lặp lại ở bước tiếp theo
step_mounting-side-disarm = Hủy tự động đổi bên
step_mounting-side-swapped = Đã đổi bên trái và phải. Hãy đặt lại toàn bộ rồi hiệu chỉnh lại.
step_mounting-side-undo = Hoàn tác đổi bên
step_mounting-motion-Step-again = Bước vừa rồi quá ngắn để đo. Nếu an toàn, hãy bước thêm một bước thoải mái về trước hoặc sau mà không xoay người. Đặt hai chân ngang nhau và đứng yên.
step_mounting-motion-Bend-title = Hơi khuỵu gối
step_mounting-motion-Bend-description = Đứng yên, hai tay buông dọc thân người. Hơi khuỵu gối, đưa hai đầu gối về trước đến ngay trên mũi chân. Giữ gót chân sát sàn. Đứng thẳng lại và dừng một lát.
step_mounting-shin-weak = Chưa xác định rõ hướng cẳng chân
step_mounting-shin-next-run = Lần hiệu chỉnh sau, hãy nhìn thẳng và đứng thẳng, giữ yên một lát trước và sau khi khuỵu gối. Đưa đầu gối về trước đến ngay trên mũi chân, giữ gót chân sát sàn.
step_mounting-motion-Heels-title = Nhấc rồi hạ gót chân
step_mounting-motion-Heels-description = Giữ mũi chân trên sàn. Từ từ nhấc cả hai gót chân lên một lần, dừng một lát rồi hạ xuống cùng lúc. Đứng yên một giây và chờ tín hiệu tiếp theo.
step_mounting-motion-Arms-title = Duỗi thẳng hai tay và giơ ra trước
step_mounting-arm-stance = Khi đặt lại và khi bước, hãy buông hai tay dọc thân người và giữ thẳng cổ tay. Đừng đánh tay.
step_mounting-motion-Arms-description = Giữ thẳng cổ tay, duỗi thẳng hai tay và giơ ra trước đến ngang vai, không dang sang hai bên. Hạ tay xuống dọc thân người và giữ yên.
step_mounting-motion-Lean-title = Nghiêng thân trên về trước
step_mounting-motion-Lean-description = Giữ hai bàn chân áp sát sàn, gập người về trước ở khớp háng, không xoay người. Đứng thẳng hẳn lại, buông tay và giữ yên.
step_mounting-replay = Xem lại động tác
step_mounting-body-progress = Số bộ phận đã sẵn sàng: { $ready } trên { $total }
step_mounting-body-results = Kết quả theo bộ phận cơ thể
step_mounting-issue-Pending = Đang chờ bạn làm động tác được hướng dẫn
step_mounting-issue-Missing = Không có dữ liệu gần đây. Hãy kết nối lại tracker này
step_mounting-issue-Gap = Không đủ mẫu dữ liệu liên tục
step_mounting-issue-Moving = Đứng thẳng lại và giữ yên
step_mounting-issue-Weak = Hướng chưa rõ
step_mounting-issue-Inconsistent = Hướng đo được không nhất quán
step_mounting-issue-Ready = Đã sẵn sàng. Đã lưu kết quả cho lần hiệu chỉnh này
step_mounting-issue-Applied = Đã áp dụng
step_mounting-issue-AppliedEstimate = Đã áp dụng (ước tính)
step_mounting-issue-Unavailable = Chưa áp dụng vì tracker hoặc vị trí đã gán đã thay đổi
step_mounting-unapplied-Pending = Giữ nguyên vì chưa hoàn thành động tác
step_mounting-unapplied-Missing = Giữ nguyên vì không có dữ liệu gần đây từ tracker
step_mounting-unapplied-Gap = Giữ nguyên vì không đủ dữ liệu liên tục
step_mounting-unapplied-Moving = Giữ nguyên vì bạn chưa đứng thẳng và giữ yên sau động tác
step_mounting-unapplied-Weak = Giữ nguyên vì hướng chưa rõ
step_mounting-unapplied-Inconsistent = Giữ nguyên vì các hướng đo được không khớp nhau
step_mounting-unapplied-Ready = Đã có kết quả ước tính nhưng chưa áp dụng
step_mounting-unapplied-Unavailable = Giữ nguyên vì tracker hoặc vị trí đã gán đã thay đổi
step_mounting-result-applied = Đã áp dụng hướng gắn cho { $applied } trong số { $total } bộ phận cơ thể.
step_mounting-result-partial = Đã áp dụng hướng gắn cho { $applied } trong số { $total } bộ phận cơ thể. Các bộ phận còn lại giữ nguyên.
step_mounting-result-none = Không áp dụng thay đổi nào cho hướng gắn. Hãy kiểm tra các bộ phận liên quan và bắt đầu lại.
step_mounting-verify-title = Kiểm tra kết quả
step_mounting-verify-description = Nhấc đầu gối trái rồi đến đầu gối phải. Kiểm tra xem cả hai đầu gối có hướng về trước không. Lần lượt nhấc mũi chân từng bên. Nếu bên đối diện trên mô hình cử động, hãy kiểm tra các vị trí đã gán trước khi hiệu chỉnh lại.
step_mounting-verify-arms = Giơ tay trái rồi đến tay phải. Kiểm tra xem cánh tay và bàn tay cùng bên trên mô hình có cử động không. Nếu bên đối diện cử động, hãy kiểm tra các vị trí đã gán cho cánh tay và bàn tay.
step_mounting-start-new = Hiệu chỉnh từ đầu
step_mounting-error-start = Không thể bắt đầu hiệu chỉnh hướng gắn.
step_mounting-error-cancel = Không thể hủy hiệu chỉnh hướng gắn.
step_mounting-error-reset = Không thể đặt lại toàn bộ.
step_mounting-error-directions = Hướng đo được qua các động tác không nhất quán. Hãy thử lại, làm theo động tác hướng dẫn mà không xoay người, rồi đứng thẳng lại.
step_mounting-status-ERROR_HEAD_TRACKING = Trạng thái theo dõi kính VR đã thay đổi hoặc việc theo dõi đã dừng. Hãy ở trong vùng theo dõi, chờ tín hiệu ổn định rồi bắt đầu lại. Hướng gắn vẫn giữ nguyên.
overlay-repeat-motion = Làm lại động tác này
overlay-retry-unapplied = Đo lại các phần còn thiếu
overlay-details = Chi tiết
overlay-next = Tiếp theo
overlay-previous = Trước
overlay-saving = Đang lưu kết quả hiệu chỉnh…
overlay-save-failed = Không thể lưu kết quả hiệu chỉnh.
overlay-input-unavailable = Không dùng được tay cầm. Hãy thao tác trên máy tính.
overlay-display = Hiển thị
overlay-low-battery = Pin yếu
overlay-pin = Ghim trong phòng
overlay-unpin = Theo chuyển động đầu
overlay-drag = Trỏ vào tiêu đề bảng nổi và giữ cò để di chuyển bảng.
overlay-distance = Khoảng cách
overlay-height = Độ cao
overlay-size = Kích thước
overlay-opacity = Độ mờ đục
overlay-defaults = Khôi phục mặc định
overlay-display-error = Không thể lưu cài đặt hiển thị.
overlay-action-error = Không thể thực hiện thao tác này. Hãy kiểm tra thiết bị.
overlay-swap-armed = Lặp lại bước này để xác nhận đổi chỗ.
overlay-back = Quay lại
overlay-paused = Đã tạm dừng đo
overlay-pause = Tạm dừng đo
overlay-resume = Tiếp tục đo
overlay-retry-save = Thử lưu lại
overlay-height-calibration = Đo chiều cao
settings-general-step_mounting_algorithm = Thuật toán hiệu chỉnh bước đi
settings-general-step_mounting_algorithm-description = Chọn cách hiệu chỉnh bước đi ước tính hướng của tracker từ bước chân của bạn.
settings-general-step_mounting_algorithm-enhanced = Có hướng dẫn
settings-general-step_mounting_algorithm-enhanced-description = Kết hợp độ dịch chuyển của bước chân và chuyển động xoay của tracker. Chỉ yêu cầu thêm động tác khi hướng chưa rõ.
settings-general-step_mounting_algorithm-quick = Bước nhanh
settings-general-step_mounting_algorithm-quick-description = Chỉ cần bước một bước. Hướng ước tính của từng tracker sẽ được áp dụng ngay cả khi độ tin cậy thấp.
settings-general-step_mounting_algorithm-quick-warning = Bước nhanh có thể cho kết quả kém chính xác hơn.
settings-general-step_mounting_algorithm-classic = Cổ điển
settings-general-step_mounting_algorithm-classic-description = Giống SlimeVR gốc: tích phân hai lần gia tốc trong khoảng tối thiểu 3 giây và so sánh độ dịch chuyển giữa hai điểm đầu cuối.
settings-general-fk_settings-constraint_mode = Cấu hình giới hạn khớp
settings-general-fk_settings-constraint_mode-description = Chọn giữa giới hạn giải phẫu tách trục và hình nón giới hạn của SlimeVR gốc để so sánh A/B.
settings-general-fk_settings-constraint_mode-anatomical = Cải tiến (Giải phẫu)
settings-general-fk_settings-constraint_mode-anatomical-description = Tách xoay ngang cổ chân khỏi lật trong/ngoài, liên kết độ vặn gối với độ gập gối, tách gập ngang khuỷu tay khỏi xoay cẳng tay và giới hạn lại bàn chân sau IK.
settings-general-fk_settings-constraint_mode-classic = Cổ điển
settings-general-fk_settings-constraint_mode-classic-description = Giống hình nón giới hạn của SlimeVR gốc (nón cổ chân 55°, nón đầu gối 65°, không giới hạn lại cổ chân sau IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Cân chỉnh thủ công
onboarding-manual_mounting-description = Chọn từng tracker và chọn hướng nó được gắn
onboarding-manual_mounting-next = Tiếp tục
onboarding-manual_mounting-automatic-title = Đã tự động căn hướng
onboarding-manual_mounting-automatic-description = Các tracker này đã được đặt hướng qua hiệu chỉnh hướng gắn. Chọn một tracker để chỉnh hướng thủ công.
onboarding-manual_mounting-assign_link-title = Thiếu tracker?
onboarding-manual_mounting-assign_link-description = Chỉ những tracker đã gán vào bộ phận cơ thể mới hiển thị ở đây

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Cân chỉnh hướng gắn
onboarding-automatic_mounting-description = Để tracker hoạt động đúng, chúng tôi cần gán hướng gắn cho các tracker nhằm căn khớp với cách bạn đeo chúng trên thực tế.
onboarding-automatic_mounting-manual_mounting = Cân chỉnh thủ công
onboarding-automatic_mounting-next = Tiếp tục
onboarding-automatic_mounting-prev_step = Quay lại
onboarding-automatic_mounting-done-title = Đã cân chỉnh hướng gắn
onboarding-automatic_mounting-done-description = Cài đặt vị trí đã hoàn thành!
onboarding-automatic_mounting-done-restart = Thử lại
onboarding-automatic_mounting-mounting_reset-title = Đặt lại hướng gắn
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Khuỵu gối ở tư thế "trượt tuyết" với hai chân gập lại và thân trên nghiêng về phía trước{ $feet ->
    [tiptoe] , đồng thời kiễng chân trên các đầu ngón chân
    *[flat] { "" }
    }. { $arms ->
    [forward] Duỗi thẳng hai tay ra phía trước.
    [tpose_up] Dang thẳng hai tay sang hai bên một góc 90 độ.
    [tpose_down] Thả lỏng hai tay xuôi theo hai bên hông.
    *[back] Giữ hai tay gập lại.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Nhấn nút đặt lại và chờ 3 giây trước khi hệ thống cân chỉnh hướng gắn tracker
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Kiễng chân trên các đầu ngón chân với cả hai bàn chân hướng thẳng về phía trước. Ngoài ra, bạn cũng có thể thực hiện động tác này khi ngồi trên ghế.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Nhấn nút "Hiệu chỉnh chân" và đợi 3 giây để đặt lại hướng gắn của các tracker.
onboarding-automatic_mounting-preparation-title = Chuẩn bị tư thế
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Nhấn nút "Đặt lại hoàn toàn".
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Đứng thẳng với hai tay xuôi theo hai bên thân. Hãy nhìn thẳng về phía trước.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Giữ nguyên tư thế cho đến khi bộ đếm 3 giây kết thúc.
onboarding-automatic_mounting-preparation-v2-done = Có vẻ như bạn đã thực hiện đặt lại hoàn toàn gần đây rồi!
onboarding-automatic_mounting-preparation-example-front = Đứng thẳng, hai chân song song, hai tay xuôi theo hai bên thân, nhìn thẳng về phía trước.
onboarding-automatic_mounting-preparation-example-side = Nhìn từ bên cạnh, giữ người thẳng và không nghiêng ngả.
onboarding-automatic_mounting-preparation-example-wrong = Không dang rộng chân hoặc tay.
onboarding-automatic_mounting-return-home = Xong

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Quay lại Tỷ lệ theo thang đo
onboarding-manual_proportions-fine_tuning_button = Tự động tinh chỉnh tỷ lệ cơ thể
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Vui lòng kết nối headset VR để sử dụng tính năng tự động tinh chỉnh
onboarding-manual_proportions-arms_from_controllers = Đặt chiều dài tay theo tay cầm
onboarding-manual_proportions-arms_from_controllers-tip = Duỗi thẳng tay khi cầm tay cầm trước khi hết đếm ngược để đặt chiều dài bắp tay và cẳng tay.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Hãy kết nối kính VR và ít nhất một tay cầm được theo dõi để đo chiều dài tay.
onboarding-manual_proportions-export = Xuất tỷ lệ cơ thể
onboarding-manual_proportions-import = Nhập tỷ lệ cơ thể
onboarding-manual_proportions-normal_increment = Mức tăng thông thường
onboarding-manual_proportions-precise_increment = Mức tăng chi tiết
onboarding-manual_proportions-grouped_proportions = Tỷ lệ theo nhóm
onboarding-manual_proportions-all_proportions = Tất cả tỷ lệ
onboarding-manual_proportions-estimated_height = Chiều cao người dùng ước tính

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Quay lại cân chỉnh hướng gắn
onboarding-automatic_proportions-title = Đo kích thước cơ thể
onboarding-automatic_proportions-description = Để tracker hoạt động đúng, chúng tôi cần biết chiều dài xương của bạn. Quá trình hiệu chỉnh ngắn này sẽ đo giúp bạn.
onboarding-automatic_proportions-prev_step = Quay lại
onboarding-automatic_proportions-put_trackers_on-title = Đeo tracker lên người
onboarding-automatic_proportions-put_trackers_on-description = Để hiệu chỉnh tỷ lệ cơ thể, chúng tôi sẽ sử dụng các tracker bạn vừa gán. Hãy đeo tất cả tracker vào, bạn có thể xem vị trí tương ứng của từng tracker trong hình bên phải.
onboarding-automatic_proportions-put_trackers_on-next = Tiếp tục
onboarding-automatic_proportions-requirements-title = Yêu cầu

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Bạn có ít nhất đủ tracker để theo dõi bàn chân của mình (thường là 5 tracker).
    Bạn đã bật tracker và headset và đang đeo chúng.
    Tracker và headset của bạn đã được kết nối với máy chủ { -app-name } và đang hoạt động bình thường (ví dụ: không bị giật lag, mất kết nối, v.v.).
    Headset của bạn đang gửi dữ liệu vị trí đến máy chủ { -app-name } (thường có nghĩa là SteamVR đang chạy và kết nối với { -app-name } bằng driver SteamVR của SlimeVR).
    Hệ thống theo dõi của bạn đang hoạt động và phản ánh chính xác các chuyển động (ví dụ: bạn đã thực hiện đặt lại hoàn toàn và chúng di chuyển đúng hướng khi đá chân, cúi người, ngồi, v.v.).
onboarding-automatic_proportions-requirements-next = Tôi đã đọc các yêu cầu
onboarding-automatic_proportions-start_recording-title = Chuẩn bị đo
onboarding-automatic_proportions-start_recording-description = Phần mềm sẽ đo một số chuyển động, cử chỉ cụ thể, hãy chuẩn bị cho việc di chuyển theo yêu cầu trong phần tiếp theo
onboarding-automatic_proportions-start_recording-next = Bắt đầu
onboarding-automatic_proportions-recording-title = GHI
onboarding-automatic_proportions-recording-description-p0 = Đang ghi...
onboarding-automatic_proportions-recording-description-p1 = Thực hiện các thao tác sau:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Đứng thẳng, xoay đầu một vòng tròn.
    Cong lưng về phía trước và ngồi xổm. Trong khi ngồi xổm, nhìn sang trái, sau đó sang phải.
    Xoay phần thân trên của bạn sang trái (ngược chiều kim đồng hồ), sau đó đưa tay xuống đất.
    Xoay phần thân trên của bạn sang phải (theo chiều kim đồng hồ), sau đó với tay xuống đất.
    Xoay hông của bạn theo chuyển động tròn như thể bạn đang xoay vòng hula.
    Nếu còn thời gian, bạn có thể lặp lại các bước này cho đến khi kết thúc.
onboarding-automatic_proportions-recording-processing = Đang xử lí kết quả...

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] 1 second
    *[other] còn lại { $time } giây
    }
onboarding-automatic_proportions-verify_results-title = Kiểm tra kết quả
onboarding-automatic_proportions-verify_results-description = So sánh kết quả với chỉ số thực, Lưu ý: kết quả chỉ mang tính tương đối
onboarding-automatic_proportions-verify_results-results = Kết quả đo
onboarding-automatic_proportions-verify_results-processing = Đang xử lí kết quả...
onboarding-automatic_proportions-verify_results-redo = Thử lại
onboarding-automatic_proportions-verify_results-confirm = Kết quả tương đối chính xác
onboarding-automatic_proportions-done-title = Đã lưu chỉ số đo
onboarding-automatic_proportions-done-description = Quá trình đo đã hoàn tất
onboarding-automatic_proportions-error_modal-v2 = <b>Cảnh báo:</b> Đã xảy ra lỗi khi ước tính tỷ lệ cơ thể!
    Đây có thể là lỗi hiệu chỉnh hướng gắn. Hãy đảm bảo hệ thống theo dõi hoạt động bình thường trước khi thử lại.
    Vui lòng <docs>xem tài liệu</docs> hoặc tham gia <discord>Discord</discord> của chúng tôi để được hỗ trợ ^_^
onboarding-automatic_proportions-error_modal-confirm = Đã hiểu!
onboarding-automatic_proportions-smol_warning = Chiều cao { $height } bạn đã thiết lập nhỏ hơn chiều cao tối thiểu được chấp nhận là { $minHeight }.
    <b>Vui lòng đo lại và đảm bảo các số đo đều chính xác.</b>
onboarding-automatic_proportions-smol_warning-cancel = Quay lại

## User height calibration
onboarding-user_height-title = Chiều cao của bạn là bao nhiêu?
onboarding-user_height-need_head_tracker = Cần có headset và tay cầm hỗ trợ theo dõi vị trí để thực hiện hiệu chỉnh.
onboarding-user_height-calculate = Tự động tính chiều cao của tôi
onboarding-user_height-error_bounds = Giá trị nhập quá cao hoặc quá thấp
onboarding-user_height-error_format = Sai định dạng nhập
onboarding-user_height-next_step = Lưu và tiếp tục
onboarding-user_height-manual-proportions = Tỷ lệ cơ thể thủ công
onboarding-user_height-calibration-title = Tiến trình hiệu chỉnh
onboarding-user_height-calibration-RECORDING_FLOOR = Đặt một tay cầm trên sàn trong nửa giây. Chờ tín hiệu đứng dậy.
onboarding-user_height-calibration-WAITING_FOR_RISE = Từ từ đứng dậy, rồi nhìn thẳng về phía trước.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Đứng thẳng dậy và nhìn về phía trước
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Đảm bảo đầu bạn giữ ngang bằng
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Đừng nhìn xuống sàn
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Đừng ngước nhìn quá cao
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Tay cầm đang hướng lên trên. Hãy đặt tay cầm nằm phẳng trên sàn hoặc tựa đầu tay cầm xuống sàn.
onboarding-user_height-calibration-RECORDING_HEIGHT = Đứng thẳng và giữ yên trong một giây.
onboarding-user_height-calibration-DONE = Thành công!
onboarding-user_height-calibration-ERROR_TIMEOUT = Đã hết thời gian đo. Kiểm tra độ cao của sàn trong VR và trạng thái theo dõi của kính VR và tay cầm, rồi thử lại.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Chiều cao phát hiện được quá lớn, hãy thử lại.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Chiều cao phát hiện được quá nhỏ. Hãy đảm bảo bạn đứng thẳng và nhìn về phía trước khi kết thúc hiệu chỉnh.
onboarding-user_height-calibration-error = Hiệu chỉnh thất bại
onboarding-user_height-manual-tip = Khi điều chỉnh chiều cao, hãy thử các tư thế khác nhau để xem bộ xương khớp với cơ thể bạn như thế nào.
onboarding-user_height-reset-warning = <b>Cảnh báo:</b> Thao tác này sẽ đặt lại tỷ lệ cơ thể của bạn dựa theo chiều cao.
    Bạn có chắc chắn muốn thực hiện không?

## Home
home-settings = Cài đặt trang chủ
home-settings-close = Đóng
home-connection_group-wifi = Tracker Wi-Fi
home-connection_group-driver = Thiết bị VR
home-connection_group-vmc = Tracker VMC
home-connection_group-vrc = Tracker VRChat OSC
home-new_trackers-count = { $count } tracker mới
home-new_trackers-pill = { $count } mới
home-new_trackers-add = Thêm
home-new_trackers-add_all = Thêm tất cả
home-new_trackers-adding = Đang kết nối…
home-new_trackers-ignore = Bỏ qua cho đến khi { -app-name } khởi động lại
home-new_trackers-official_board = Tracker SlimeVR
home-no_trackers-title = Chưa kết nối tracker nào
home-no_trackers-description = Kết nối tracker mới hoặc bật các tracker hiện có của bạn để bắt đầu
home-no_trackers-connect = Kết nối tracker
home-no_trackers-guide = Xem hướng dẫn thiết lập

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Thông số đo từ xa trực tiếp
tracker-connection-dongle_settings = Cài đặt đầu thu
tracker-connection-collapse = Thu gọn nhóm
tracker-connection-expand = Mở rộng nhóm

## Trackers Still On notification
trackers_still_on-modal-title = Tracker vẫn còn bật
trackers_still_on-modal-description = Vẫn còn một hoặc nhiều tracker vẫn đang bật.
    Bạn vẫn muốn thoát khỏi { -app-name }?
trackers_still_on-modal-confirm = Thoát { -app-name }
trackers_still_on-modal-cancel = Vui lòng đợi...

## Firmware tool globals
firmware_tool-next_step = Bước tiếp theo
firmware_tool-previous_step = Bước trước
firmware_tool-ok = Ổn rồi
firmware_tool-retry = Thử lại
firmware_tool-select_all = Chọn tất cả bộ theo dõi
firmware_tool-loading = Đang kết nối với máy chủ

## Firmware tool Steps
firmware_tool = Công cụ Firmware DIY
firmware_tool-description = Cho phép bạn cấu hình và nạp firmware cho các bộ theo dõi DIY của mình
firmware_tool-not_available = Rất tiếc, công cụ firmware hiện không khả dụng. Vui lòng quay lại sau!
firmware_tool-not_compatible = Công cụ firmware không tương thích với phiên bản máy chủ này. Vui lòng cập nhật máy chủ của bạn!
firmware_tool-select_source = Chọn firmware để nạp
firmware_tool-select_source-description = Chọn firmware bạn muốn nạp lên bo mạch
firmware_tool-select_source-error = Không thể tải nguồn firmware
firmware_tool-select_source-board_type = Loại bo mạch
firmware_tool-select_source-firmware = Nguồn firmware
firmware_tool-select_source-version = Phiên bản firmware
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Phát triển (Dev)
firmware_tool-select_source-latest = Mới nhất
firmware_tool-select_source-prerelease = Tiền phát hành
firmware_tool-select_source-not_selected = Chưa chọn nguồn
firmware_tool-select_source-no_boards = Không có bo mạch nào khả dụng cho nguồn này
firmware_tool-select_source-no_versions = Không có phiên bản nào khả dụng cho nguồn này
firmware_tool-board_defaults = Cấu hình bo mạch của bạn
firmware_tool-board_defaults-description = Thiết lập chân cắm hoặc các tùy chỉnh phù hợp với phần cứng của bạn
firmware_tool-board_defaults-add = Thêm

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Xóa
firmware_tool-board_defaults-reset = Đặt lại về mặc định
firmware_tool-board_defaults-error-required = Trường bắt buộc
firmware_tool-board_defaults-error-format = Định dạng không hợp lệ
firmware_tool-board_defaults-error-format-number = Không phải là số
firmware_tool-flash_method_step = Phương thức nạp firmware
firmware_tool-flash_method_step-description = Vui lòng chọn phương thức nạp firmware bạn muốn sử dụng
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Sử dụng phương thức không dây (OTA). Bộ theo dõi sẽ dùng Wi-Fi để cập nhật firmware. Chỉ hoạt động trên các bộ theo dõi đã được thiết lập.
firmware_tool-flash_method_step-ota-info = Chúng tôi sử dụng thông tin Wi-Fi của bạn để nạp firmware cho bộ theo dõi và xác nhận mọi thứ hoạt động bình thường.
    <b>Chúng tôi không lưu trữ thông tin Wi-Fi của bạn!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Sử dụng cáp USB để cập nhật bộ theo dõi của bạn.
firmware_tool-flashbtn_step = Nhấn nút boot
firmware_tool-flashbtn_step-description = Trước khi sang bước tiếp theo, có vài việc bạn cần thực hiện
firmware_tool-flashbtn_step-board_SLIMEVR = Tắt bộ theo dõi, tháo vỏ (nếu có), kết nối cáp USB với máy tính, sau đó làm theo các bước phù hợp với phiên bản bo mạch SlimeVR của bạn:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Bật bộ theo dõi trong khi nối tắt chân hàn FLASH hình chữ nhật thứ hai tính từ mép ở mặt trên bo mạch với vỏ bọc kim loại của vi điều khiển. Đèn LED của bộ theo dõi sẽ nháy ngắn một lần.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Bật bộ theo dõi trong khi nối tắt chân hàn FLASH hình tròn ở mặt trên bo mạch với vỏ bọc kim loại của vi điều khiển. Đèn LED của bộ theo dõi sẽ nháy ngắn một lần.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Bật bộ theo dõi trong khi nhấn giữ nút FLASH ở mặt trên bo mạch. Đèn LED của bộ theo dõi sẽ nháy ngắn một lần.
firmware_tool-flashbtn_step-board_OTHER = Trước khi nạp firmware, bạn có thể cần đưa bộ theo dõi vào chế độ bootloader.
    Thông thường, điều này có nghĩa là nhấn nút boot trên bo mạch trước khi quá trình nạp bắt đầu.
    Nếu quá trình nạp bị hết thời gian chờ ngay lúc đầu, rất có thể bộ theo dõi chưa ở chế độ bootloader.
    Hãy tham khảo hướng dẫn nạp firmware của bo mạch để biết cách vào chế độ bootloader.
firmware_tool-flash_method_ota-title = Nạp firmware qua Wi-Fi
firmware_tool-flash_method_ota-devices = Thiết bị OTA được phát hiện:
firmware_tool-flash_method_ota-no_devices = Không có bo mạch nào có thể cập nhật qua OTA, hãy đảm bảo bạn đã chọn đúng loại bo mạch
firmware_tool-flash_method_serial-title = Nạp firmware qua USB
firmware_tool-flash_method_serial-wifi = Thông tin Wi-Fi:
firmware_tool-flash_method_serial-devices-label = Thiết bị nối tiếp được phát hiện:
firmware_tool-flash_method_serial-devices-placeholder = Chọn thiết bị nối tiếp
firmware_tool-flash_method_serial-unknown_device = { $name } (không xác định)
firmware_tool-flash_method_serial-no_devices = Không phát hiện thiết bị nối tiếp tương thích nào, hãy đảm bảo bộ theo dõi đã được cắm vào
firmware_tool-build_step = Đang biên dịch
firmware_tool-build_step-description = Đang biên dịch firmware, vui lòng đợi
firmware_tool-flashing_step = Đang nạp firmware
firmware_tool-flashing_step-description = Các bộ theo dõi của bạn đang được nạp firmware, vui lòng làm theo hướng dẫn trên màn hình
firmware_tool-flashing_step-warning-v2 = Không rút cáp hoặc tắt bộ theo dõi trong quá trình tải lên trừ khi được yêu cầu, nếu không bo mạch có thể bị hỏng
firmware_tool-flashing_step-flash_more = Nạp thêm bộ theo dõi
firmware_tool-flashing_step-exit = Thoát

## firmware tool build status
firmware_tool-build-QUEUED = Đang chờ biên dịch...
firmware_tool-build-CREATING_BUILD_FOLDER = Đang tạo thư mục biên dịch
firmware_tool-build-DOWNLOADING_SOURCE = Đang tải mã nguồn
firmware_tool-build-EXTRACTING_SOURCE = Đang giải nén mã nguồn
firmware_tool-build-BUILDING = Đang biên dịch firmware
firmware_tool-build-SAVING = Đang lưu bản biên dịch
firmware_tool-build-DONE = Biên dịch hoàn tất
firmware_tool-build-ERROR = Không thể biên dịch firmware

## Firmware update status
firmware_update-status-DOWNLOADING = Đang tải firmware
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Vui lòng tắt rồi bật lại bộ theo dõi của bạn
firmware_update-status-AUTHENTICATING = Đang xác thực với MCU
firmware_update-status-UPLOADING = Đang tải lên firmware
firmware_update-status-SYNCING_WITH_MCU = Đang đồng bộ với MCU
firmware_update-status-REBOOTING = Đang áp dụng bản cập nhật
firmware_update-status-PROVISIONING = Đang thiết lập thông tin Wi-Fi
firmware_update-status-DONE = Cập nhật hoàn tất!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Không tìm thấy thiết bị
firmware_update-status-ERROR_TIMEOUT = Quá trình cập nhật đã hết thời gian chờ
firmware_update-status-ERROR_DOWNLOAD_FAILED = Không thể tải firmware
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Không thể xác thực với MCU
firmware_update-status-ERROR_UPLOAD_FAILED = Không thể tải lên firmware
firmware_update-status-ERROR_PROVISIONING_FAILED = Không thể thiết lập thông tin Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Phương thức cập nhật không được hỗ trợ
firmware_update-status-ERROR_UNKNOWN = Lỗi không xác định

## Dedicated Firmware Update Page
firmware_update-title = Cập nhật firmware
firmware_update-devices = Thiết bị khả dụng
firmware_update-devices-description = Vui lòng chọn các bộ theo dõi bạn muốn cập nhật lên phiên bản firmware SlimeVR mới nhất.
firmware_update-no_devices = Hãy đảm bảo các bộ theo dõi bạn muốn cập nhật đang BẬT và đã kết nối Wi-Fi!
firmware_update-changelog-title = Đang cập nhật lên { $version }
firmware_update-looking_for_devices = Đang tìm thiết bị để cập nhật...
firmware_update-retry = Thử lại
firmware_update-update = Cập nhật bộ theo dõi đã chọn
firmware_update-exit = Thoát

## Tray Menu
tray_menu-show = Xem
tray_menu-hide = Ẩn
tray_menu-quit = Thoát

## First exit modal
tray_or_exit_modal-title = Nút đóng nên làm gì?

# Multiline text
tray_or_exit_modal-description = Điều này cho phép bạn chọn xem bạn muốn thoát khỏi chương trình hoặc thu nhỏ nó vào khay khi nhấn nút đóng.

    Bạn có thể thay đổi điều này sau trong cài đặt giao diện.
tray_or_exit_modal-radio-exit = Thoát khi đóng
tray_or_exit_modal-radio-tray = Thu nhỏ vào khay hệ thống
tray_or_exit_modal-submit = Lưu
tray_or_exit_modal-cancel = Hủy

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Cảnh báo cấu hình VRChat
vrc_config-page-desc = Trang này hiển thị trạng thái cài đặt VRChat của bạn và cho biết những thiết lập nào không tương thích với { -app-name }. Bạn nên khắc phục tất cả các cảnh báo hiển thị tại đây để có trải nghiệm tốt nhất với { -app-name }.
vrc_config-page-help = Không tìm thấy mục cài đặt?
vrc_config-page-help-desc = Hãy xem <a>tài liệu hướng dẫn của chúng tôi về chủ đề này!</a>
vrc_config-page-big_menu = Tracking & IK (Menu lớn)
vrc_config-page-big_menu-desc = Các cài đặt liên quan đến IK trong menu cài đặt lớn
vrc_config-page-wrist_menu = Tracking & IK (Menu cổ tay)
vrc_config-page-wrist_menu-desc = Các cài đặt liên quan đến IK trong menu cài đặt nhỏ (menu cổ tay)
vrc_config-on = Bật
vrc_config-off = Tắt
vrc_config-setting_name = Tên cài đặt VRChat
vrc_config-recommended_value = Giá trị khuyến nghị
vrc_config-current_value = Giá trị hiện tại
vrc_config-mute = Tắt cảnh báo
vrc_config-mute-btn = Tắt
vrc_config-unmute-btn = Bật lại
vrc_config-legacy_mode = Dùng giải thuật IK cũ
vrc_config-disable_shoulder_tracking = Tắt theo dõi vai
vrc_config-tracker_model = Mô hình bộ theo dõi FBT
vrc_config-avatar_measurement_type = Đo lường avatar
vrc_config-calibration_visuals = Hiển thị khung hiệu chuẩn
vrc_config-user_height = Chiều cao thực của người dùng
vrc_config-spine_mode = Chế độ cột sống FBT
vrc_config-spine_mode-UNKNOWN = Không rõ
vrc_config-spine_mode-LOCK_HIP = Khóa hông
vrc_config-spine_mode-LOCK_HEAD = Khóa đầu
vrc_config-spine_mode-LOCK_BOTH = Khóa cả hai
vrc_config-tracker_model-UNKNOWN = Không rõ
vrc_config-tracker_model-AXIS = Trục tọa độ
vrc_config-tracker_model-BOX = Hình hộp
vrc_config-tracker_model-SPHERE = Hình cầu
vrc_config-tracker_model-SYSTEM = Hệ thống
vrc_config-avatar_measurement_type-UNKNOWN = Không rõ
vrc_config-avatar_measurement_type-HEIGHT = Chiều cao
vrc_config-avatar_measurement_type-ARM_SPAN = Sải tay

## Error collection consent modal
error_collection_modal-title = Chúng tôi có thể thu thập dữ liệu lỗi không?
error_collection_modal-subtitle = Chia sẻ báo cáo lỗi giúp chúng tôi phát hiện và sửa lỗi nhanh hơn.
error_collection_modal-change_later = Bạn có thể thay đổi cài đặt này sau trong mục Hành vi của trang cài đặt.
error_collection_modal-confirm = Tôi đồng ý
error_collection_modal-cancel = Tôi không muốn

## Crash screen
crash_screen-title = Đã xảy ra sự cố
crash_screen-description = Giao diện đã gặp sự cố. Tải lại thường sẽ khắc phục được. Nếu bạn báo cáo lỗi này, hãy kèm theo mã lỗi bên dưới.
crash_screen-event_id = Mã lỗi: { $id }
crash_screen-copy = Sao chép mã lỗi
crash_screen-reload = Tải lại

## Tracking checklist section
tracking_checklist = Danh sách kiểm tra theo dõi
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Cài đặt danh sách kiểm tra theo dõi
tracking_checklist-settings-close = Đóng

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Thu gọn danh sách
tracking_checklist-expand = Mở rộng danh sách
tracking_checklist-status-incomplete = Chưa sẵn sàng
tracking_checklist-status-partial = Bạn có { $count } cảnh báo!
tracking_checklist-status-complete = Bạn đã sẵn sàng sử dụng { -app-name }!
tracking_checklist-MOUNTING_METHOD = Chọn phương pháp hiệu chuẩn cách đeo
tracking_checklist-MOUNTING_METHOD-desc = Chọn cách hiệu chuẩn bộ theo dõi theo hướng đeo trên cơ thể bạn.
tracking_checklist-MOUNTING_METHOD-settings_desc = Hiển thị khi bạn chưa chọn phương pháp hiệu chuẩn cách đeo.
tracking_checklist-MOUNTING_CALIBRATION = Thực hiện hiệu chuẩn cách đeo
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Hiển thị khi các bộ theo dõi của bạn cần hiệu chuẩn cách đeo.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Thực hiện hiệu chuẩn cách đeo cho chân
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Hiển thị khi bộ theo dõi ở chân cần hiệu chuẩn cách đeo.
tracking_checklist-FULL_RESET = Thực hiện đặt lại toàn bộ
tracking_checklist-FULL_RESET-desc = Một số bộ theo dõi cần được đặt lại.
tracking_checklist-FULL_RESET-settings_desc = Hiển thị khi một số bộ theo dõi của bạn cần đặt lại toàn bộ.
tracking_checklist-STEAMVR_DISCONNECTED = Kết nối với SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR chưa chạy hoặc bạn chưa kết nối kính VR với SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Hiển thị khi SteamVR chưa chạy hoặc trình điều khiển SlimeVR chưa được tải.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Trình điều khiển đã bị SteamVR chặn do sự cố SteamVR trước đó.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Trình điều khiển đang bị tắt trong cài đặt SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Trình điều khiển chưa được cài đặt.
tracking_checklist-STEAMVR_DISCONNECTED-open = Khởi chạy SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Bật trình điều khiển
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Đã bật trình điều khiển. Hãy khởi động SteamVR theo cách thủ công hoặc khởi động lại nếu SteamVR đang chạy.
tracking_checklist-STEAMVR_HANDS_ENABLED = Đã bật bộ theo dõi tay
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Bạn đã bật bộ theo dõi tay ảo trong SteamVR. Điều này sẽ khiến các nút bấm không hoạt động trong SteamVR và trong trò chơi.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Hiển thị khi dữ liệu tay được chuyển hướng sang SteamVR/Monado theo cách thay thế tín hiệu từ tay cầm thật.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Tắt chúng
tracking_checklist-STEAMVR_OSC_TRACKERS = Kiểm tra đầu ra SteamVR và OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = Đã kết nối với trình điều khiển SteamVR. Nếu chỉ dùng bộ theo dõi SteamVR, hãy tắt bộ theo dõi OSC để tránh hiển thị trùng lặp các bộ theo dõi trong VRChat.
tracking_checklist-STANDABLE_INSTALLED = Đã cài đặt Standable
tracking_checklist-STANDABLE_INSTALLED-desc = Standable thường xuyên gây ra lỗi theo dõi khi sử dụng cùng với { -app-name }. Bạn nên gỡ cài đặt hoàn toàn Standable trong Steam để tránh gặp sự cố.
    Bạn phải đóng SteamVR trước khi gỡ cài đặt Standable trong Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Hiển thị khi Standable đã được cài đặt, vì phần mềm này thường gây lỗi theo dõi với { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Hiệu chuẩn bộ theo dõi
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Bạn chưa thực hiện hiệu chuẩn bộ theo dõi. Vui lòng đặt các bộ theo dõi (được tô sáng màu vàng) nằm yên trên một bề mặt ổn định trong vài giây.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Hiển thị khi các bộ theo dõi của bạn vẫn cần đặt yên trên bề mặt ổn định để hiệu chuẩn.
tracking_checklist-TRACKER_ERROR = Bộ theo dõi gặp lỗi
tracking_checklist-TRACKER_ERROR-desc = Một số bộ theo dõi của bạn đang gặp lỗi. Vui lòng khởi động lại các bộ theo dõi được tô sáng màu vàng.
tracking_checklist-TRACKER_ERROR-settings_desc = Hiển thị khi một bộ theo dõi báo lỗi và cần được khởi động lại.
tracking_checklist-VRCHAT_SETTINGS = Cấu hình cài đặt VRChat
tracking_checklist-VRCHAT_SETTINGS-desc = Bạn đã cấu hình sai cài đặt VRChat! Điều này có thể ảnh hưởng xấu đến độ chính xác theo dõi.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Hiển thị khi cài đặt VRChat của bạn có thể làm giảm chất lượng theo dõi.
tracking_checklist-VRCHAT_SETTINGS-open = Đi tới Cảnh báo VRChat
tracking_checklist-UNASSIGNED_HMD = Kính VR chưa được gán cho Đầu
tracking_checklist-UNASSIGNED_HMD-desc = Kính VR cần được gán làm bộ theo dõi đầu.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Hiển thị khi kính VR của bạn chưa được gán vào vị trí đầu.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Thay đổi hồ sơ mạng
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [1] Hồ sơ mạng của bạn hiện đang đặt ở chế độ Công khai ({ $adapters }).
    Điều này không được khuyến nghị để { -app-name } hoạt động ổn định.
    <PublicFixLink>Xem cách khắc phục tại đây.</PublicFixLink>
    *[other] Một số bộ điều hợp mạng của bạn đang đặt ở chế độ công khai:
    { $adapters }
    Điều này không được khuyến nghị để { -app-name } hoạt động ổn định.
    <PublicFixLink>Xem cách khắc phục tại đây.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Mở Control Panel
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Hiển thị khi một bộ điều hợp mạng được đặt ở chế độ Công khai, điều này có thể ngăn tracker kết nối.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Thiết lập hiệu chuẩn liên tục
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Bật hiệu chuẩn liên tục để giảm độ trôi yaw của IMU 6 trục
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Hiển thị khi hiệu chuẩn liên tục chưa được bật.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Mở cài đặt hiệu chuẩn liên tục
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Bật dữ liệu theo dõi OSC của VRChat
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = Đã kết nối với VRChat, nhưng VRChat không gửi lại dữ liệu theo dõi đầu và tay của bạn. Hãy bật công tắc dữ liệu theo dõi OSC trong cài đặt của VRChat. <OscTrackingLink>Xem cách bật.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Hiển thị khi đã kết nối với VRChat nhưng không nhận được dữ liệu theo dõi đầu và tay gửi về.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Đi tới Cài đặt OSC của VRChat
tracking_checklist-ignore = Bỏ qua
preview-recenter_mocap = Đặt lại tâm chế độ Mocap
preview-disable_render = Tắt kết xuất
preview-disabled_render = Đã tắt kết xuất
preview-render_mode = Đổi chế độ kết xuất
preview-reset_camera = Đặt lại góc nhìn
preview-tracking = Xem trước theo dõi 3D
preview-camera_controls = Dùng các phím mũi tên để xoay góc nhìn, giữ Shift và nhấn các phím mũi tên để di chuyển góc nhìn. Dùng phím cộng và trừ để thu phóng. Nhấn Home để đặt lại góc nhìn.
toolbar-mounting_calibration = Đặt lại hướng gắn
toolbar-mounting_calibration-pick_method = Chọn kiểu hiệu chuẩn hướng đeo
toolbar-mounting_calibration-default = Cơ thể
toolbar-mounting_calibration-feet = Bàn chân
toolbar-mounting_calibration-toes = Ngón chân
toolbar-mounting_calibration-fingers = Ngón tay
toolbar-drift_reset = Đặt lại độ trôi
toolbar-assigned_trackers = { $count } tracker đã gán
toolbar-unassigned_trackers = { $count } tracker chưa gán

## Native app
titlebar-restore = Khôi phục cửa sổ
navbar-checklist = Danh sách kiểm tra
navbar-more = Thêm
navbar-vr_mode = Chế độ VR
sidebar-skeleton = Khung xương 3D
sidebar-skeleton-unavailable = Không thể xem trước khung xương
sidebar-resize = Đổi kích thước bảng bên phải
settings-sidebar-resize = Đổi kích thước menu cài đặt
proportions-preview-resize = Đổi kích thước xem trước 3D
sidebar-hide = Ẩn bảng bên phải
sidebar-show = Hiện bảng bên phải
bvh-save_path = Đường dẫn tệp BVH
home-connection_group-hid = Tracker HID
home-connection_group-dongle = Dongle #{ $id }
home-no_assigned_trackers-title = Chưa có tracker nào được gán
home-no_assigned_trackers-description = Hãy gán tracker của bạn để hiển thị chúng trong danh sách này.
tracker-table-column-signal = Độ trễ / Tín hiệu
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Chưa có dữ liệu sóng vô tuyến gần đây
tracker-continuous_calibration-locked = Hiệu chuẩn liên tục đã khóa
tracking_checklist-FIRMWARE_UPDATE = Cập nhật firmware tracker

## Native settings
settings-section-select = Mục cài đặt
settings-host-feature_unavailable = { $feature } không khả dụng trên thiết bị này.
settings-host-service_unavailable = Thiết bị này không cung cấp dịch vụ cài đặt.
settings-profiles-active_badge = Đang dùng
settings-profiles-no_active = Chưa chọn hồ sơ nào
settings-interface-behavior-start_on_boot = Khởi chạy khi đăng nhập
settings-interface-behavior-performance = Hiệu năng
settings-interface-behavior-fast_mode = Chế độ nhanh
settings-interface-behavior-fast_mode-description = Làm mới giao diện trực tiếp thường xuyên hơn.
settings-home-trackers = Hiển thị tracker
settings-home-trackers-assigned = Tracker đã gán
settings-home-trackers-all = Tất cả tracker
settings-keybinds-delay_ms = Độ trễ (mili giây)
settings-keybinds-edit = Chỉnh sửa
settings-keybinds-empty = Chưa có thao tác phím tắt nào được đăng ký.
settings-keybinds-record = Ghi phím tắt
settings-keybinds-unbound = Chưa gán
settings-tracking-filtering-description = Cân bằng giữa việc giảm rung nhiễu và độ trễ theo dõi.
settings-tracking-position_constraints = Vị trí và ràng buộc
settings-trackers-calibration_group = Từ kế và hiệu chuẩn
settings-trackers-calibration_mode = Chế độ hiệu chuẩn
settings-trackers-drift_compensation = Bù trôi
settings-value-seconds = { $label } (giây)
settings-resets-delays = Độ trễ khi đặt lại
settings-resets-delays-description = Thời gian để vào tư thế trước mỗi lần đặt lại.
settings-resets-tap = Chạm để đặt lại
settings-resets-tap-description = Bật cử chỉ đặt lại trên các tracker được hỗ trợ.
settings-routing-cell-fixed = Cố định
settings-routing-cell-na = Không áp dụng
settings-routing-output-driver_short = Driver
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Gửi dữ liệu đầu
settings-osc-vrchat-send_toes = Gửi dữ liệu ngón chân
settings-osc-vrchat-use_oscquery = Tự động tìm qua OSCQuery
settings-osc-vmc-avatar-pick = Chọn avatar (.vrm hoặc .glb)…
settings-osc-vmc-avatar-clear = Xóa avatar
settings-osc-vmc-avatar-none = Chưa tải avatar VRM nào
vrc_config-badge-matches = Phù hợp
vrc_config-badge-muted = Đã ẩn
vrc_config-badge-review = Cần kiểm tra
vrc_config-empty = Không có cài đặt nào cần kiểm tra.
settings-serial-auto = Tự động
settings-serial-baud = { $baud } baud
settings-serial-connect_tracker = Kết nối tracker qua USB và chọn cổng serial của thiết bị.
settings-serial-connection_failed = Kết nối serial thất bại
settings-serial-device_disconnected = Tracker đã chọn bị ngắt kết nối.
settings-serial-device_info = Thông tin thiết bị
settings-serial-factory_reset-confirm = Khôi phục cài đặt gốc cho { $tracker }?
settings-serial-factory_reset-loss = Thông tin Wi-Fi và dữ liệu hiệu chuẩn của tracker sẽ bị xóa.
settings-serial-unavailable = Thiết bị này không cung cấp bảng điều khiển serial.
settings-serial-waiting_output = Đang chờ dữ liệu xuất ra từ cổng serial.
settings-logs-level-all = Tất cả mức độ
settings-logs-level-trace = Truy vết
settings-logs-matches_empty = Không có mục nhật ký nào khớp với mức độ đã chọn.
settings-logs-unavailable = Thiết bị này không hỗ trợ phát luồng nhật ký trực tiếp.
settings-config-title = Cấu hình
settings-config-description = Xem cấu hình hiện tại hoặc mở thư mục chứa các tệp cấu hình.
settings-config-inspect = Xem JSON thô
settings-config-refresh = Làm mới JSON thô
settings-config-hide = Ẩn JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Hiển thị { -app-name }
tray-quit = Thoát { -app-name }
tray-tooltip = Máy chủ { -app-name }
exit_warning-title = Vẫn còn tracker đang kết nối
exit_warning-description = Hiện có { $count } tracker đang kết nối. Đóng { -app-name } sẽ dừng theo dõi.
exit_warning-confirm = Vẫn thoát
exit_warning-minimize = Thu nhỏ xuống khay hệ thống
exit_warning-cancel = Hủy
exit_warning-disable = Không cảnh báo lại khi vẫn còn tracker đang kết nối
settings-continuous_calibration-unavailable = Không khả dụng
settings-continuous_calibration-use_pose = Dùng tư thế này
settings-continuous_calibration-reset_pose = Đặt lại tư thế
settings-continuous_calibration-hide_poses = Ẩn tùy chọn tư thế nghỉ
settings-continuous_calibration-loading = Đang tải cài đặt hiệu chuẩn liên tục…
settings-continuous_calibration-settings_unavailable = Cài đặt hiệu chuẩn liên tục không khả dụng.
settings-continuous_calibration-save_error = Không thể lưu cài đặt hiệu chuẩn liên tục.
settings-continuous_calibration-debug-report = Báo cáo chẩn đoán
settings-continuous_calibration-debug-copied = Đã sao chép
settings-continuous_calibration-debug-copy_requested = Đã yêu cầu sao chép
settings-continuous_calibration-debug-copy_failed = Không thể sao chép. Hãy chọn nội dung báo cáo để sao chép thủ công.
settings-continuous_calibration-debug-no_corrections = Chưa có dữ liệu hiệu chỉnh tracker nào được báo cáo.
settings-continuous_calibration-recorder-get_into_position = Hãy vào tư thế
settings-continuous_calibration-recorder-cancelled = Đã hủy ghi tư thế.
settings-continuous_calibration-recorder-unavailable = Tính năng ghi tư thế không khả dụng.
settings-continuous_calibration-recorder-already_running = Đang có một quá trình ghi tư thế diễn ra.
settings-continuous_calibration-recorder-start_error = Không thể bắt đầu ghi tư thế.
settings-continuous_calibration-recorder-cancel_error = Không thể hủy ghi tư thế.
tracking_checklist-checking = Đang kiểm tra thiết lập theo dõi…
tracking_checklist-status-checking = Đang kiểm tra
tracking_checklist-status-clear = Không cần thao tác
tracking_checklist-status-required = Bắt buộc
tracking_checklist-status-blocked = Bị chặn bởi một bước trước đó
tracking_checklist-status-warning = Khuyến nghị
tracking_checklist-muted_session = Đã ẩn trong phiên này
tracking_checklist-muted_permanent = Đã ẩn vĩnh viễn
tracking_checklist-mute_session = Ẩn trong phiên này
tracking_checklist-mute_permanent = Ẩn vĩnh viễn
tracking_checklist-muted_steps = Các bước đã ẩn ({ $count })
tracking_checklist-muted_empty = Không có bước nào bị ẩn.
tracking_checklist-permanent_unavailable = Không thể ẩn vĩnh viễn. Tùy chọn ẩn trong phiên chỉ có hiệu lực đến khi phiên kết thúc.
tracking_checklist-error-open_network = Không thể mở cài đặt mạng.
tracking_checklist-error-run_action = Không thể thực hiện thao tác này.
tracking_checklist-error-save_mute = Không thể lưu tùy chọn ẩn cho mục kiểm tra này.
vr_mode-unavailable_count = Không khả dụng: { $count }
vr_mode-status_summary = Tóm tắt trạng thái tracker
onboarding-assign_trackers-update_error = Không thể cập nhật việc gán tracker.
onboarding-assign_trackers-stale = Tracker hoặc hồ sơ đang dùng đã thay đổi. Hãy chọn lại tracker.
onboarding-assign_trackers-replace_title = Thay thế tracker đã gán cho { $part }?
onboarding-assign_trackers-replace_desc = { $tracker } sẽ bị bỏ gán.
onboarding-assign_trackers-replace_confirm = Thay thế tracker
onboarding-assign_trackers-changed = Tracker được gán đã thay đổi. Hãy chọn lại bộ phận cơ thể.
onboarding-assign_trackers-reset_desc = Tất cả tracker đã gán sẽ bị bỏ gán.
onboarding-save_error = Không thể lưu thiết lập. Vui lòng thử lại.
onboarding-confirm_error = Không thể mở hộp thoại xác nhận thiết lập.
onboarding-wifi-unavailable = Không thể cấu hình Wi-Fi qua USB trong phiên này.
onboarding-wifi-generic_error = Không thể cấu hình tracker qua USB.
onboarding-wifi-password_min = Nhập ít nhất 8 byte, hoặc để trống mật khẩu đối với mạng mở.
calibration-unit-metric = Hệ mét (cm)
calibration-unit-imperial = Hệ Anh (ft, in)
calibration-height-measure_vr = Đo trong VR
calibration-height-measured = Đã đo và áp dụng chiều cao.
calibration-height-no_progress = Đã yêu cầu hiệu chuẩn chiều cao. Chưa có tiến trình trực tiếp nào được báo cáo.
calibration-height-manual = Nhập chiều cao thủ công
calibration-height-feet = Feet
calibration-height-inches = Inch
calibration-height-cm = Centimet
calibration-height-apply = Áp dụng chiều cao
calibration-height-unavailable = Không thể áp dụng chiều cao đã nhập trong phiên này.
calibration-height-devices_required = Để đo chiều cao trong VR, hãy kết nối kính VR và ít nhất một tay cầm có tính năng theo dõi vị trí.
calibration-height-replace_title = Thay thế tỷ lệ cơ thể tùy chỉnh?
calibration-height-replace_desc = Co giãn theo chiều cao sẽ thay thế độ dài xương tùy chỉnh của bạn bằng tỷ lệ dựa trên chiều cao.
calibration-height-replace_confirm = Thay thế tỷ lệ
calibration-height-apply_error = Không thể áp dụng chiều cao của bạn.
calibration-height-start_error = Không thể bắt đầu hiệu chuẩn chiều cao.
calibration-height-cancel_error = Không thể hủy hiệu chuẩn chiều cao.
calibration-height-standing = Chiều cao khi đứng
calibration-height-eye = Độ cao của mắt khi đứng
calibration-height-estimated = Ước tính
calibration-height-manual_source = Nhập thủ công
calibration-height-measured_source = Đo trong VR
calibration-height-unknown = Không rõ nguồn
calibration-height-from_skeleton = Theo khung xương
calibration-height-tip = Các thay đổi được lưu tự động. Chiều dài xương giữ nguyên cho đến khi bạn điều chỉnh lại tỷ lệ.
calibration-height-clear = Xóa chiều cao khi đứng
calibration-height-save = Lưu giá trị đang hiển thị
calibration-height-scale_standing = Chỉnh tỷ lệ theo chiều cao khi đứng
calibration-height-scale_eye = Chỉnh tỷ lệ theo độ cao của mắt
calibration-height-scale_warning = Thao tác này sẽ đặt lại chiều dài xương theo chiều cao khi đứng của bạn. Độ cao của mắt đã đo hoặc nhập thủ công sẽ giữ nguyên.
calibration-height-reset_title = Đặt lại chiều dài xương?
calibration-height-eye_saved = Đã đo độ cao của mắt. Chiều dài xương không thay đổi.
calibration-height-skeleton = Chiều cao bộ xương
calibration-height-macro_hip = Hip height
calibration-height-macro_hip_hint = Shifts length between legs and torso while keeping eye height fixed.
calibration-height-macro_knee = Knee height
calibration-height-macro_knee_hint = Shifts knee position while keeping total leg length fixed.
calibration-height-macro_arm_hint = Adjusts total shoulder-to-wrist length while keeping the upper/lower arm ratio fixed.
calibration-height-macro_upper_arm_hint = Shifts elbow position between upper and lower arm while keeping total arm length fixed.
calibration-height-eye_details = Eye height & calibration
calibration-height-eye_locked = Standing height is saved for reference. Your skeleton follows your saved eye height.
calibration-height-use_standing_estimate = Use standing height estimate
calibration-height-eye_mismatch = Skeleton eye height ({ $skeletonCm } cm) differs from saved eye height ({ $eyeCm } cm).
calibration-height-match_eye = Match skeleton to eye height
calibration-height-adopt_skeleton_eye = Dùng chiều cao tầm mắt khung xương
calibration-height-reset_standard = Reset to standard proportions
calibration-height-open_game_offsets = Game Offsets
calibration-height-symptoms_title = What looks off? (Quick fix guide)
calibration-height-symptom_1 = 1. Floating or sinking when standing straight — re-measure eye height in VR.
calibration-height-symptom_2 = 2. Feet slide forward when leaning forward with straight legs — lower Hip height.
calibration-height-symptom_3 = 3. Forward lean looks fine, but feet slide forward in a half-squat — raise Knee height.
calibration-height-symptom_4 = 4. Physical skeleton looks right here, but your game avatar looks off — adjust Game Offsets.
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
calibration-proportions-tab_scaled = Height & legs
calibration-proportions-tab_manual = Manual
calibration-proportions-tab_auto = AutoBone (Beta)
calibration-quick_measure-open = Quick Measure Legs
calibration-quick_measure-title = Controller Quick Measure (Floor → Knee → Hip)
calibration-quick_measure-desc = Align the controller body (near its tracking center) to each landmark with roughly the same grip. Turning in place is fine; tilts up to 20° are ideal and up to 35° are accepted with a note.
calibration-quick_measure-use_room_floor = Use SteamVR room floor (skip floor touch)
calibration-quick_measure-use_room_floor_hint = Uses your calibrated playspace floor (0 cm) so you only need to capture knee and hip while standing.
calibration-quick_measure-room_floor_active = Room floor (0.0 cm)
calibration-quick_measure-step_floor = 1. Floor
calibration-quick_measure-step_floor_hint = Hold the controller naturally and align its body/ring center near the floor.
calibration-quick_measure-step_knee = 2. Lateral knee
calibration-quick_measure-step_knee_hint = Stand straight and align the same part of the controller to the outside of your knee joint.
calibration-quick_measure-step_hip = 3. Lateral hip
calibration-quick_measure-step_hip_hint = Keep a similar grip and align to the bony bump on the outside of your hip.
calibration-quick_measure-capture = Capture
calibration-quick_measure-capture_again = Add verify sample
calibration-quick_measure-undo_last = Undo last
calibration-quick_measure-clear_step = Clear
calibration-quick_measure-captured_count = { $count } captured
calibration-quick_measure-live_tilt_ok = Grip tilt: { $tiltDeg }° · Good
calibration-quick_measure-live_tilt_warn = Grip tilt: { $tiltDeg }° · Slightly tilted (usable)
calibration-quick_measure-live_tilt_bad = Grip tilt: { $tiltDeg }° · Too tilted (> 35°)
calibration-quick_measure-preview_title = Measured preview (eye height locked)
calibration-quick_measure-soft_warn_badge = Check estimate
calibration-quick_measure-inferred_torso = Torso (inferred from eye height)
calibration-quick_measure-tilt_summary = Max grip tilt: { $tiltDeg }°
calibration-quick_measure-warn_tilt = Grip tilt changed by { $tiltDeg }° (over 20°), which may add ~1–2 cm error. Apply directly if the preview looks right, or recapture.
calibration-quick_measure-warn_spread = Repeat captures varied by { $spreadCm } cm (median used). Apply directly or recapture for tighter precision.
calibration-quick_measure-apply = Apply Hip & Knee Heights
calibration-quick_measure-applied = Hip and knee heights applied from controller measurement.
calibration-quick_measure-error_tilt = Grip tilted by { $tiltDeg }° (limit 35°). Adjust your wrist angle closer to the reference grip and recapture.
calibration-quick_measure-error_spread = { $point } captures differed by { $spreadCm } cm (limit 3.0 cm). Undo or clear and measure again.
calibration-quick_measure-error_controller = Switch back to the same controller you used on the floor.
calibration-quick_measure-error_implausible = Those heights look out of range for your eye height. Check floor height and try again.
calibration-quick_measure-error_no_controller = No tracked controller pose was found. Check that your controller is visible and try again.
calibration-quick_measure-error_tracking = Controller tracking is currently unavailable. Check your headset and controller connection.
calibration-quick_measure-error_orientation = Could not read controller orientation. Hold the controller steady and try again.
calibration-quick_measure-point_knee = Lateral knee
calibration-quick_measure-point_hip = Lateral hip
calibration-quick_measure-a11y_capture = Capture { $point }
calibration-quick_measure-a11y_cancel = Cancel { $point } capture ({ $seconds } s left)
calibration-quick_measure-a11y_clear = Clear { $point } samples
calibration-quick_measure-arms_only_note = Arm calibration estimates upper and lower arm lengths only (not shoulder width).
calibration-quick_measure-tip_floor = Key point: hold one controller upright and bring its tracking center level with the floor. Keep this grip angle for the next two points.
calibration-quick_measure-tip_knee = Key point: keep both legs straight (do not bend your knees; hinge slightly at the hip if needed) and align the controller tracking center with the outer knee joint line.
calibration-quick_measure-tip_hip = Key point: stand upright and align the same controller tracking center with the outer hip bone protrusion (greater trochanter).
calibration-quick_measure-tip_controller_center = Align the controller body/tracking center (not your fingertips or handle bottom), keeping wrist tilt within 20° across captures.
calibration-quick_measure-vr_preview_title = Leg preview: Hip { $hipCm } cm · Knee { $kneeCm } cm
calibration-quick_measure-vr_trigger_hint = In VR, point away from the panel at the target spot and pull the trigger to capture directly, or press the button below for a countdown.
calibration-quick_measure-vr_floor_room = Use Room Floor
calibration-quick_measure-vr_floor_manual = Touch Floor Instead
calibration-measure-vr_guide_toggle = Show VR guide panel and 3D room markers
calibration-arm_measure-title = Set Arm Length from Controllers
calibration-arm_measure-desc = Step 1 (T-pose) sets wrist-aligned arm reach so arms straighten cleanly. Optional Steps 2 and 3 also measure shoulder width and upper/lower arm split.
calibration-arm_measure-guide_a11y = Stand tall looking forward and extend both arms straight out to your sides at shoulder height while holding the controllers.
calibration-arm_measure-checklist_title = Posture and controller checklist
calibration-arm_measure-tip_stance = 1. Stand upright looking straight ahead with relaxed shoulders (do not shrug or tilt your head).
calibration-arm_measure-tip_extend = 2. Extend your arms straight out to the sides in a T-pose at shoulder height with straight elbows (one or both controllers supported).
calibration-arm_measure-tip_grip = 3. Hold the controllers naturally without forcing your fingers flat, and stay steady for about 0.5 s during capture.
calibration-arm_measure-status_checking = Checking headset and controller posture…
calibration-arm_measure-status_ready = Posture ready to measure
calibration-arm_measure-mode_none = No controller detected
calibration-arm_measure-mode_left = Single controller (Left)
calibration-arm_measure-mode_right = Single controller (Right)
calibration-arm_measure-mode_both = Both controllers
calibration-arm_measure-live_reach = Est. arm { $armCm } cm
calibration-arm_measure-live_asymmetry = L/R diff { $diffCm } cm
calibration-arm_measure-warn_asymmetry = Left and right arms differ slightly; stretch both arms out equally
calibration-arm_measure-issue_tracking_unavailable = Tracking data is currently unavailable. Check your headset and controllers.
calibration-arm_measure-issue_no_head = A positional (6DoF) headset is required.
calibration-arm_measure-issue_no_controller = No tracked controller detected. Wake at least one controller.
calibration-arm_measure-issue_head_tilted = Stand tall and look straight ahead without tilting your head.
calibration-arm_measure-issue_crossed = Left and right controllers appear crossed or swapped. Hold each on its own side.
calibration-arm_measure-issue_not_outward = Extend controllers straight out to your sides instead of in front of or below your torso.
calibration-arm_measure-issue_asymmetric = Left and right arm reaches differ too much. Extend both arms equally.
calibration-arm_measure-issue_out_of_range = Measured shoulder-to-controller distance is out of range. Stand straight and extend your arms.
calibration-arm_measure-issue_hands_off_level = Controllers are far from shoulder height. Raise your arms level with your shoulders.
calibration-arm_measure-start = Start measurement
calibration-arm_measure-remeasure = Measure again
calibration-arm_measure-sampling = Capturing steady samples…
calibration-arm_measure-countdown_cancel = Cancel ({ $seconds } s)
calibration-arm_measure-preview_title = Arm length preview
calibration-arm_measure-total_single_arm = Single arm total (upper + lower)
calibration-arm_measure-warn_spread = Hand movement spread was { $spreadCm } cm (median used). You can apply or measure again for tighter precision.
calibration-arm_measure-error_spread = Too much movement during capture ({ $spreadCm } cm). Hold your arms steady and retry.
calibration-arm_measure-error_invalid = Could not capture valid arm-length samples. Hold T-pose and try again.
calibration-arm_measure-apply = Apply upper and lower arm lengths
calibration-arm_measure-applied = Applied controller-measured upper and lower arm lengths.
calibration-arm_measure-vr_sampling = Hold pose steady while capturing…
calibration-arm_measure-vr_preview_title = Arm preview: Upper { $upperCm } cm · Lower { $lowerCm } cm
calibration-arm_measure-vr_ready = Posture ready · Est. arm { $armCm } cm
calibration-arm_measure-vr_trigger_hint = Match the 3D guide pose, aim away from the panel, and pull either trigger for a 0.5 s capture, or press the button below.
calibration-arm_measure-step_tpose = 1. T-Pose (Required)
calibration-arm_measure-step_forward = 2. Arms Forward (Optional)
calibration-arm_measure-step_bent = 3. 90° Bent Elbows (Optional)
calibration-arm_measure-step_tpose_hint = Extend arms straight out to your sides at shoulder height to measure total arm reach and keep T-pose straight.
calibration-arm_measure-step_forward_hint = Extend arms straight forward at shoulder height with relaxed shoulders (do not reach your shoulders forward) to separate shoulder width from arm length.
calibration-arm_measure-step_bent_hint = Let upper arms hang straight down at your sides and bend both elbows 90° forward to measure the upper/lower arm split.
calibration-arm_measure-tip_wrist_target = Measured to the wrist tracking target used by arm IK (controller grip angle does not add hand length). Hand length is adjusted separately in Manual Proportions.
calibration-arm_measure-optional_badge = Optional
calibration-arm_measure-captured_badge = Captured
calibration-arm_measure-capture_forward = Capture shoulder width
calibration-arm_measure-capture_bent = Capture upper/lower split
calibration-arm_measure-issue_not_forward = Extend your arms straight forward in front of your shoulders at shoulder height.
calibration-arm_measure-issue_not_bent = Drop your elbows to your sides and bend them 90° so your forearms point straight forward.
calibration-arm_measure-warn_shoulders_clamped = Estimated shoulder width hit the anatomical limit and was clamped. Keep your shoulders relaxed (not pushed forward) in Step 2, or clear Step 2.
calibration-arm_measure-warn_ratio_clamped = Upper/lower arm ratio hit the anatomical limit and was clamped. Keep upper arms vertical with a 90° elbow bend in Step 3, or clear Step 3.
calibration-arm_measure-apply_with_shoulders = Apply arm lengths and shoulder width
calibration-arm_measure-vr_step_tpose_title = 1/3 · T-Pose Arm Span
calibration-arm_measure-vr_step_forward_title = 2/3 · Arms Straight Forward (Optional)
calibration-arm_measure-vr_step_bent_title = 3/3 · 90° Bent Elbows (Optional)
calibration-arm_measure-vr_ready_bent = 90° elbow posture ready
calibration-arm_measure-vr_preview_with_shoulders = Preview: Upper { $upperCm } · Lower { $lowerCm } · Shoulders { $shouldersCm } cm
calibration-autobone-keep_skeleton = Giữ nguyên chiều cao bộ xương
calibration-autobone-keep_desc = Tắt tùy chọn này để ước tính độ cao của mắt từ chuyển động. Chiều cao khi đứng của bạn sẽ giữ nguyên.
calibration-autobone-eye_updated = Khi bạn chọn Áp dụng, hệ thống sẽ lưu độ cao ước tính của mắt là { $heightCm } cm.
calibration-autobone-eye_fallback = Không có đủ chuyển động để ước tính độ cao của mắt nên hệ thống giữ nguyên giá trị cũ.
calibration-proportions-grouped = Theo nhóm / tỷ lệ
calibration-proportions-precise = Độ dài chính xác
calibration-proportions-adjust_ratios = Điều chỉnh tỷ lệ: { $group }
calibration-proportions-ratios_desc = Khi thay đổi một tỷ lệ, các độ dài còn lại trong nhóm này sẽ được phân bổ lại mà không làm thay đổi tổng độ dài.
calibration-proportions-reset_title = Đặt lại tỷ lệ cơ thể?
calibration-proportions-reset_desc = Độ dài xương tùy chỉnh của bạn sẽ được thay thế bằng các giá trị mặc định theo chiều cao đã thiết lập.
calibration-proportions-reset_button = Đặt lại về mặc định…
calibration-proportions-import = Nhập JSON…
calibration-proportions-export = Xuất JSON…
calibration-proportions-empty = Chưa có số đo cơ thể nào được báo cáo cho hồ sơ đang hoạt động.
calibration-proportions-grouped_hint = Điều chỉnh tổng độ dài của một nhóm hoặc cách chia tỷ lệ các phần bên trong.
calibration-proportions-precise_hint = Nhập từng số đo theo đơn vị centimet.
calibration-proportions-editing_unavailable = Không thể chỉnh sửa số đo trong phiên này.
calibration-proportions-save_error = Không thể lưu số đo này.
calibration-proportions-reset_error = Không thể đặt lại tỷ lệ cơ thể.
calibration-proportions-import_error = Không thể nhập body-proportions.json.
calibration-proportions-export_error = Không thể xuất body-proportions.json.
calibration-proportions-export_title = Xuất tỉ lệ cơ thể
calibration-proportions-export_format = Định dạng xuất
calibration-proportions-export_format_current = Khung xương hiện tại
calibration-proportions-export_format_v21 = v21 (cũ)
calibration-proportions-export_saved = Đã lưu vào { $path }.
calibration-proportions-import_applied = Đã áp dụng tỉ lệ cơ thể.
calibration-proportions-import_converted = Đã chuyển đổi và áp dụng tỉ lệ cơ thể. Độ lệch đầu, tay cầm và tracker kiểu cũ không có giá trị tương đương; hình học của khung xương hiện tại được dùng thay thế.
calibration-proportions-export_v21_note = v21 gộp các đoạn eo và độ cao mắt cá vào độ dài kiểu cũ. Tỉ lệ eo riêng biệt và điểm xoay mắt cá không được giữ lại.
calibration-measured_heights-title = Enter measured heights (Hip / Knee)
calibration-measured_heights-desc = Enter tape-measured floor-to-joint heights in centimetres to compute thigh, shin, and torso lengths while keeping neck and ankle height.
calibration-measured_heights-hip = Hip height
calibration-measured_heights-knee = Knee height
calibration-measured_heights-eye = Eye height
calibration-measured_heights-preview = Thigh { $thighCm } cm · Shin { $shinCm } cm · Torso { $torsoCm } cm
calibration-measured_heights-invalid = Check your values: knee must be below hip, hip below eye height, and thigh, shin, and torso must stay within valid lengths.
calibration-measured_heights-apply = Apply heights
calibration-measured_heights-reset = Reset inputs
calibration-measured_heights-applied = Applied measured heights to thigh, shin, and torso.
calibration-autobone-unavailable_desc = Lớp tương thích của bản viết lại máy chủ Giai đoạn 1 có thể báo cáo trạng thái khả dụng của AutoBone, nhưng chưa chạy AutoBone. Tính năng ghi tư thế và tối ưu hóa đầy đủ qua nhiều vòng lặp được lên kế hoạch cho Giai đoạn 2.
calibration-autobone-alternative = Co giãn bộ khung xương theo chiều cao của bạn hoặc tự điều chỉnh từng số đo.
calibration-autobone-scaled = Tỷ lệ đã co giãn
calibration-autobone-readiness-title = Trạng thái sẵn sàng của tracker
calibration-autobone-intro = Nếu đầu gối hướng sai, hãy hiệu chỉnh cách đeo trước. Chiều cao sai sẽ làm lệch kết quả.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Tất cả tracker bắt buộc đều đang truyền dữ liệu ổn định và sẵn sàng để ghi.
calibration-autobone-readiness-not_ready = AutoBone yêu cầu kính VR hoặc tracker đầu đang hoạt động (Driver / OSC), một tracker thân, cùng tracker đùi và cẳng chân ở cả hai bên. Không hỗ trợ bộ xương VMC.
calibration-autobone-readiness-head_pos = Vị trí đầu
calibration-autobone-readiness-head_rot = Hướng xoay đầu
calibration-autobone-readiness-torso = Tracker thân
calibration-autobone-readiness-legs = Đùi và cẳng chân hai bên
calibration-autobone-readiness-paused = Hãy tiếp tục theo dõi trước khi bắt đầu AutoBone.
calibration-autobone-readiness-busy = Vui lòng đợi quá trình đo chiều cao hoặc cân chỉnh hướng gắn hoàn tất trước.
calibration-autobone-preserve_height-label = Giữ nguyên chiều cao đứng hiện tại
calibration-autobone-preserve_height-desc = Mặc định giữ cố định chiều cao bạn đã thiết lập. Tắt tùy chọn này để AutoBone ước tính luôn chiều cao khi chuyển động ghi lại có đủ dữ liệu ràng buộc.
calibration-autobone-guide-title = Các bước ghi chuyển động (40 giây)
calibration-autobone-guide-step_1 = 1. Đứng thẳng, nhìn về phía trước trong 4 giây.
calibration-autobone-guide-step_2 = 2. Giữ cả hai bàn chân áp sát sàn. Khuỵu gối nhẹ, lần lượt đưa tay về phía từng đầu gối rồi khuỵu gối lần nữa.
calibration-autobone-guide-step_3 = 3. Trở về tư thế ban đầu và đứng yên đến khi hết giờ.
calibration-autobone-start = Bắt đầu ghi
calibration-autobone-recording-title = Đang ghi chuyển động
calibration-autobone-cue-timer = Còn { $seconds } giây
calibration-autobone-recording-knees = Hạ người xuống hai lần vừa sức. Đứng thẳng lại sau mỗi lần.
calibration-autobone-recording-left = Xoay nhẹ người sang trái và đưa tay về phía đầu gối trái. Đứng thẳng lại.
calibration-autobone-recording-right = Xoay nhẹ người sang phải và đưa tay về phía đầu gối phải. Đứng thẳng lại.
calibration-autobone-recording-lower = Nếu thấy thoải mái, hạ hông thêm một chút rồi đứng thẳng.
calibration-autobone-recording-repeat = Khuỵu gối nhẹ thêm hai lần. Giữ gót chân sát sàn.
calibration-autobone-recording-return = Trở về tư thế ban đầu ngay. Giữ yên cả khi kết thúc sớm.
calibration-autobone-recording-phase-startNeutral = Đứng thẳng, nhìn về phía trước.
calibration-autobone-recording-phase-endNeutral = Quay lại tư thế đứng thẳng và giữ yên…
calibration-autobone-recording-timer = { $elapsed } / { $total } giây
calibration-autobone-recording-frames = Đã đồng bộ { $frames } khung hình
calibration-autobone-recording-coverage = Đầu ΔY { $hmdCm } cm · Gập gối { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Kết thúc sớm
calibration-autobone-processing-title = Đang tối ưu tỷ lệ cơ thể
calibration-autobone-processing-step = Lần lặp { $step } / { $total } · RMS cổ chân { $rmsCm } cm
calibration-autobone-review-title = Xem lại kết quả ước tính AutoBone
calibration-autobone-review-weak = Một số độ dài dựa vào tỉ lệ thông thường hoặc đã chạm giới hạn. Nếu thấy sai, hãy kiểm tra chiều cao và cách đeo rồi ghi lại.
calibration-autobone-review-subtitle = Chân càng ít trượt thì tỉ lệ càng phù hợp với lần ghi này. Kiểm tra độ dài trước khi áp dụng. Hồ sơ chưa thay đổi.
calibration-autobone-review-contact = Vị trí ước tính của hai mắt cá chân thay đổi trong lúc ghi. Nếu bạn vẫn giữ hai bàn chân tại chỗ, hãy kiểm tra và áp dụng độ dài mới của từng phần. Nếu bạn đã bước chân, hãy ghi lại.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Độ trượt bàn chân FK thuần (bản ghi này)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Độ lệch cổ chân ước tính (mô hình chiều cao cổ chân cố định)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Độ phủ dữ liệu ghi
calibration-autobone-metric-samples-value = { $usable } / { $total } khung hình khả dụng · { $bands } đoạn cột sống
calibration-autobone-height-updated = Chiều cao đứng ước tính: { $heightCm } cm (sẽ được lưu khi bấm Áp dụng).
calibration-autobone-height-fallback = Chiều cao đứng được giữ nguyên vì bản ghi này chưa đủ dữ liệu để xác định chính xác tầm mắt.
calibration-autobone-support-dataDriven = Dựa trên dữ liệu
calibration-autobone-support-bandCoupled = Liên kết theo đoạn
calibration-autobone-support-priorGuided = Theo giá trị tiên nghiệm
calibration-autobone-support-clamped = Giới hạn biên
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Áp dụng tỷ lệ
calibration-autobone-redo = Ghi lại
calibration-autobone-discard = Hủy bỏ
calibration-autobone-applied = Đã áp dụng tỷ lệ từ AutoBone vào hồ sơ của bạn.
calibration-autobone-retry = Thử lại
calibration-autobone-dismiss = Đóng
calibration-autobone-action_error = Không thể hoàn tất thao tác AutoBone này.
calibration-autobone-failure-title = AutoBone không thể hoàn tất
calibration-autobone-failure-WorkerUnavailable = Tiến trình xử lý nền của AutoBone hiện không khả dụng.
calibration-autobone-failure-MissingTrackers = Tracker đầu, thân hoặc chân bắt buộc đã ngừng truyền dữ liệu trong khi ghi.
calibration-autobone-failure-InterruptedByReset = Quá trình ghi bị gián đoạn do thao tác đặt lại bộ xương.
calibration-autobone-failure-InterruptedByPause = Quá trình ghi bị gián đoạn do theo dõi đang tạm dừng.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone bị gián đoạn do cài đặt hồ sơ hoặc cấu hình gán tracker đã thay đổi.
calibration-autobone-failure-SourceChanged = Một hoặc nhiều nguồn tracker đã thay đổi hoặc kết nối lại trong khi ghi.
calibration-autobone-failure-HmdTrackingUnstable = Tín hiệu theo dõi của kính VR bị nhảy đột ngột; hãy kiểm tra độ ổn định theo dõi rồi thử lại.
calibration-autobone-failure-InsufficientData = Chưa thu thập đủ số khung hình đồng bộ.
calibration-autobone-failure-InsufficientMovement = Chưa phát hiện đủ chuyển động ngồi xổm, gập gối hoặc thân người.
calibration-autobone-failure-HighResidual = Mức độ phù hợp giữa tỉ lệ ước tính và chuyển động đã ghi chưa cải thiện đủ. Hãy kiểm tra chiều cao đã nhập và cách đeo dây đai.
calibration-autobone-failure-FkRegression = Độ trượt bàn chân dự đoán tăng lên khi dùng các độ dài mới. Hãy kiểm tra chiều cao đã nhập và cách đeo dây đai.
calibration-autobone-failure-InfeasibleBounds = Dữ liệu hình học ghi được xung đột với giới hạn sinh lý của xương.
calibration-autobone-failure-NumericalFailure = Quá trình tối ưu gặp giá trị số học không ổn định.
calibration-autobone-failure-Cancelled = Quá trình hiệu chuẩn AutoBone đã bị hủy.
calibration-autobone-failure-WorkerFailed = Tiến trình xử lý nền của AutoBone gặp lỗi ngoài ý muốn.
calibration-mounting-blocker-full_reset = Đứng thẳng, nhìn thẳng về phía trước và thực hiện đặt lại toàn bộ trước khi bắt đầu hiệu chỉnh hướng đeo.
calibration-mounting-blocker-no_trackers = Kết nối và gán ít nhất một bộ theo dõi đang hoạt động trước khi hiệu chỉnh hướng đeo.
calibration-mounting-blocker-positional_head = Hiệu chỉnh hướng đeo theo bước yêu cầu kính VR hoặc bộ theo dõi đầu có hỗ trợ theo dõi vị trí.
calibration-mounting-auto_hint = Bắt đầu đếm ngược và giữ nguyên tư thế cho đến khi kết thúc.
calibration-mounting-fingers = Giữ thẳng cổ tay và duỗi các ngón tay thẳng hàng với cẳng tay.
calibration-mounting-toes = Duỗi thẳng các ngón chân và đặt sát sàn. Đừng co ngón chân.
glove_calibration-title = Hiệu chỉnh găng tay
glove_calibration-prepare = Trước tiên, hãy đặt lại toàn bộ và hiệu chỉnh hướng đeo tracker ngón tay. Cả hai bước sau đều sử dụng tất cả các bàn tay đang được theo dõi.
glove_calibration-trackers = Kết nối một tracker cổ tay và ít nhất một tracker ngón tay trên cùng một bàn tay. Kiểm tra vị trí được gán và trạng thái theo dõi của từng tracker.
glove_calibration-open-hint = Bước 1/2. Mở bàn tay và duỗi thẳng các ngón tay. Giữ yên cho đến khi đếm ngược kết thúc.
glove_calibration-open = Ghi tư thế mở bàn tay
glove_calibration-fist-hint = Bước 2/2. Nắm tay lại và giữ nguyên cho đến khi đếm ngược kết thúc. Hệ thống sẽ lưu kết quả hiệu chỉnh ở bước này.
glove_calibration-fist = Ghi tư thế nắm tay và lưu
glove_calibration-clear-hint = Xóa dữ liệu hiệu chỉnh găng tay của cả hai tay đã lưu trong hồ sơ này? Bạn sẽ cần ghi lại cả hai tư thế.
glove_calibration-clear = Xóa dữ liệu hiệu chỉnh
glove_calibration-cleared = Đã xóa dữ liệu hiệu chỉnh găng tay.
glove_calibration-saved = Đã áp dụng hiệu chỉnh găng tay. Tracker tạm thời chỉ giữ kết quả hiệu chỉnh trong phiên này.
glove_calibration-recapture = Ghi lại tư thế mở bàn tay. Dùng cùng một bộ tracker cho cả hai tư thế.
glove_calibration-bend = Các ngón tay chưa gập đủ. Hãy nắm tay chặt hơn rồi thử lại.
calibration-mounting-front = Mặt trước
calibration-mounting-side = Mặt bên
calibration-mounting-feet_detail = Cận cảnh bàn chân
calibration-mounting-alignment = Nhìn thẳng về phía trước. Đặt hai bàn chân rộng bằng hông. Giữ hai đầu gối cách nhau một khoảng tương tự và hướng cùng chiều với các mũi chân.
calibration-mounting-live = Tư thế của bạn
calibration-mounting-step_hint = Đứng yên và quay mặt về phía trước trước khi bắt đầu. Bước thẳng về phía trước một bước, dừng lại và đứng yên trong khi hệ thống tính toán hướng của các bộ theo dõi.
calibration-mounting-step_start = Bắt đầu hiệu chỉnh theo bước
calibration-mounting-step_canceled = Đã hủy hiệu chỉnh hướng đeo theo bước.
calibration-mounting-step_no_progress = Đã yêu cầu hiệu chỉnh hướng đeo theo bước. Chưa có tiến trình trực tiếp nào được báo cáo.
calibration-mounting-manual-no_orientation = Chưa có hướng được báo cáo
calibration-mounting-manual-hint = Dùng các phím mũi tên khi đang chọn một hướng, hoặc nhập góc tùy chỉnh.
calibration-mounting-manual-gamepad_hint = Dùng các phím mũi tên hoặc phím điều hướng D-pad để chọn hướng. Xác nhận để áp dụng.
calibration-mounting-manual-custom_yaw = Góc yaw tùy chỉnh (độ)
calibration-mounting-manual-apply = Áp dụng hướng
calibration-mounting-manual-keep = Giữ hướng này khi hiệu chỉnh bằng tư thế hoặc bước chân
calibration-mounting-manual-fixed = Đã cố định hướng
calibration-mounting-manual-unfixed = Chưa cố định
calibration-mounting-manual-fixed_hint = Hiệu chuẩn theo tư thế và bước chân sẽ bỏ qua thiết bị này.
calibration-mounting-manual-unfixed_hint = Hiệu chuẩn theo tư thế hoặc bước chân có thể cập nhật hướng này.
calibration-mounting-manual-assign_first = Hãy gán thiết bị này vào một bộ phận cơ thể để chỉnh hướng đeo.
calibration-mounting-manual-lock_current = Cố định hướng hiện tại
calibration-mounting-manual-unlock = Bỏ cố định hướng
calibration-mounting-manual-unavailable = Không thể thay đổi hướng đeo trong phiên này.
calibration-mounting-manual-save_error = Không thể lưu hướng đeo.
calibration-mounting-select_error = Không thể chọn phương thức hiệu chỉnh hướng đeo.
tracker-detail-unavailable = Bộ theo dõi không còn khả dụng
tracker-detail-hardware_radio = Phần cứng và vô tuyến
tracker-detail-voltage = Điện áp pin
tracker-detail-charging = Đang sạc
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Hãy bật sử dụng từ kế trong phần cài đặt Bộ theo dõi trước.
tracker-detail-save_offset = Lưu độ lệch
tracker-detail-forget_unavailable = Không thể quên các thiết bị Wi-Fi.
tracker-detail-extra_unavailable = Các điều khiển bộ theo dõi bổ sung hiện không khả dụng.
tracker-detail-info_error = Không thể tải thông tin bộ theo dõi.
tracker-detail-telemetry_error = Không thể tải dữ liệu đo từ xa của bộ theo dõi.
dongle-detail-unavailable = Dongle không còn khả dụng
dongle-detail-save_name = Lưu tên
dongle-detail-rename_unavailable = Không thể đổi tên dongle này.
dongle-detail-info_error = Không thể tải thông tin dongle.
dongle-detail-paired_unavailable = Chi tiết bộ theo dõi đã ghép nối không khả dụng.
dongle-detail-telemetry_error = Không thể tải dữ liệu đo từ xa của bộ thu.
dongle-detail-tracker_details = Chi tiết bộ theo dõi
firmware-update-title = Cập nhật firmware
firmware-update-description = Cập nhật các bộ theo dõi tương thích qua Wi-Fi hoặc USB. Hãy giữ thiết bị luôn có nguồn và được kết nối cho đến khi cập nhật hoàn tất.
firmware-update-unavailable = Cập nhật firmware không khả dụng trên máy này.
firmware-update-available = Bản cập nhật khả dụng
firmware-update-checking = Đang kiểm tra phiên bản tương thích cho các bộ theo dõi đã kết nối…
firmware-update-none = Không có bản cập nhật tương thích nào cho các bộ theo dõi đã kết nối.
firmware-update-local_file = Chọn firmware cục bộ (.bin)…
firmware-update-local_selected = Ảnh firmware đã chọn: { $name }
firmware-update-unknown_version = Phiên bản không xác định
firmware-update-version_change = { $current } lên { $available }
firmware-update-queue_selected = Xếp hàng các bản cập nhật đã chọn
firmware-update-queue_title = Hàng đợi cập nhật
firmware-update-retry = Thử lại
firmware-transport-ota = ESP OTA (cổng TCP { $port })
firmware-transport-serial = Serial ({ $port })
firmware-stage-queued = Đang xếp hàng
firmware-stage-downloading = Đang tải firmware
firmware-stage-connecting = Đang kết nối
firmware-stage-authenticating = Đang xác thực
firmware-stage-waiting-for-bootloader = Đang chờ bootloader
firmware-stage-uploading = Đang tải lên
firmware-stage-verifying = Đang xác minh firmware
firmware-stage-rebooting = Đang khởi động lại bộ theo dõi
firmware-stage-provisioning = Đang thiết lập Wi-Fi
firmware-stage-complete = Hoàn tất
firmware-stage-failed = Thất bại
firmware-tool-intro = Biên dịch hoặc chọn firmware cho bo mạch và IMU của bộ theo dõi, sau đó nạp qua kết nối được hỗ trợ.
firmware-tool-unavailable = Tính năng biên dịch và nạp firmware không khả dụng trên máy này.
firmware-tool-step-configure = Cấu hình
firmware-tool-step-build = Biên dịch
firmware-tool-step-target = Chọn thiết bị
firmware-tool-step-flash = Nạp
firmware-tool-current = (hiện tại)
firmware-tool-board_imu = Bo mạch và IMU
firmware-tool-loading_sources = Đang tải nguồn firmware…
firmware-tool-reload_sources = Tải lại nguồn firmware
firmware-tool-no_sources = Không có nguồn firmware nào khả dụng.
firmware-tool-choose_source = Chọn nguồn firmware
firmware-tool-choose_board = Chọn bo mạch
firmware-tool-choose_imu = Chọn IMU
firmware-tool-build_button = Biên dịch firmware
firmware-tool-select_local_bin = Chọn tệp ảnh .bin cục bộ…
firmware-tool-back_configure = Quay lại cấu hình
firmware-tool-retry_build = Thử biên dịch lại
firmware-tool-choose_device = Chọn thiết bị
firmware-tool-built_image = Ảnh đã biên dịch: { $label }
firmware-tool-no_targets = Không tìm thấy thiết bị đích tương thích. Hãy kết nối bo mạch qua USB hoặc bật một bộ theo dõi hỗ trợ OTA.
firmware-tool-boot_button_hint = Đưa bo mạch vào chế độ bootloader bằng nút boot trước khi nạp.
firmware-tool-unknown_board_hint = Không thể nhận diện loại bo mạch qua cổng này. Hãy kiểm tra để chắc chắn bo mạch đang kết nối khớp với ảnh firmware.
firmware-tool-wifi_after_flash = Thiết lập Wi-Fi sau khi nạp
firmware-tool-wifi_usb_hint = Thông tin đăng nhập Wi-Fi được gửi trực tiếp tới bộ theo dõi qua USB, không gửi tới dịch vụ biên dịch.
firmware-tool-keep_powered = Giữ thiết bị luôn có nguồn và được kết nối trong suốt quá trình nạp.
firmware-tool-change_config = Thay đổi cấu hình
firmware-tool-flash_wifi = Nạp qua Wi-Fi
firmware-tool-flash_usb = Nạp qua USB
firmware-tool-retry_flash = Thử nạp lại
firmware-tool-build_another = Biên dịch ảnh khác

# Diagnostic charts

charts-history_window = Cửa sổ lịch sử
charts-now = Hiện tại
charts-no_samples = Không có mẫu dữ liệu nào trong cửa sổ này
charts-latest_samples = Mẫu mới nhất
charts-seconds_ago = { $seconds } giây trước
charts-telemetry_unavailable = Dữ liệu đo từ xa trực tiếp không khả dụng
charts-telemetry_waiting = Đang chờ dữ liệu đo từ xa từ bộ theo dõi
charts-receiver_unavailable = Dữ liệu đo từ xa của bộ thu không khả dụng
charts-receiver_waiting = Đang chờ dữ liệu đo từ xa từ bộ thu
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Con quay hồi chuyển / từ kế
charts-radio_rssi_loss = RSSI vô tuyến / mất gói
charts-min_max = Tối thiểu/Tối đa
charts-series_loss = Mất gói
charts-column_gap = Gián đoạn
charts-packet_gaps = Gián đoạn và mất gói tin
charts-no_receiver_history = Không có lịch sử bộ thu
charts-no_gaps = Không ghi nhận gián đoạn nào trong cửa sổ này
charts-gaps_summary = { $count } lần gián đoạn trong cửa sổ này · Cột ngắn: trễ · Cột dài: mất gói
charts-packets_dropped = mất { $count } gói
charts-no_confirmed_loss = không có mất gói được xác nhận
charts-gap_timeline_label = Dòng thời gian gián đoạn gói tin. Dùng các phím mũi tên để kiểm tra sự kiện.
charts-observed_outage = mất kết nối được ghi nhận
tracker-detail-assign_error = Không thể thay đổi vị trí gán bộ theo dõi.
tracker-detail-mag_error = Không thể thay đổi thiết lập sử dụng từ kế.
tracker-detail-offset_error = Không thể lưu độ lệch xương.
tracker-detail-forget_error = Không thể quên bộ theo dõi Wi-Fi.
tracker-detail-mag_unsupported = Bộ theo dõi này không có từ kế.
dongle-detail-rename_error = Không thể đổi tên dongle.
calibration-mounting-calibrate_error = Không thể hiệu chỉnh hướng đeo.
calibration-mounting-full_reset_error = Không thể thực hiện đặt lại toàn bộ.
calibration-mounting-countdown = Đếm ngược hiệu chỉnh hướng đeo
calibration-mounting-stand_upright_hint = Đứng thẳng và nhìn về phía trước trước khi nhấn.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Đặt lại về mặc định
preview-enable_render = Bật hiển thị 3D
preview-hidden_click_to_enable = Nhấp để bật lại xem trước 3D
tracker-rotation-raw = Góc xoay thô
tracker-rotation-output = Góc xoay đầu ra
tracker-settings-model_preview-hide = Ẩn
tracker-settings-model_preview-show = Hiện xem trước 3D
widget-skeleton_visualizer-pause = Tạm dừng
widget-skeleton_visualizer-resume = Tiếp tục
onboarding-assign_trackers-undo = Hoàn tác
onboarding-assign_trackers-reset_confirm_count = Toàn bộ { $count } bộ theo dõi đã gán sẽ bị hủy gán. Bạn có thể hoàn tác ngay sau đó.
onboarding-assign_trackers-reset_undone = Đã khôi phục các vị trí gán trước đó.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Nhập từ SlimeVR
official-import-description = Nhập tỷ lệ cơ thể, vị trí và hướng đeo bộ theo dõi, tùy chọn hiệu chỉnh liên tục và đầu ra OSC/VMC. Với SlimeVR v21 (bản độc lập hoặc Steam), chọn vrconfig.yml. Với v22 bản độc lập, dùng thư mục cấu hình chứa global.json.
official-import-rescan = Quét lại
official-import-choose_file = Chọn tệp…
official-import-file_too_large = Tệp cấu hình đã chọn quá lớn để đọc.…
official-import-mode-new_profile = Nhập vào hồ sơ mới
official-import-mode-new_profile_desc = Tạo và chuyển sang một hồ sơ nhập riêng biệt thay vì ghi đè lên hồ sơ đang hoạt động của bạn.
official-import-profile_name = Tên hồ sơ mới
official-import-profile_name_placeholder = đã nhập
official-import-detected_heading = Bản cài đặt SlimeVR đã phát hiện
official-import-detected_scanning = Đang quét các thư mục cấu hình SlimeVR tiêu chuẩn…
official-import-detected_empty = Không phát hiện thư mục cấu hình SlimeVR nào ở các vị trí tiêu chuẩn. Hãy chọn tệp vrconfig.yml hoặc tệp JSON v22, hoặc nhập đường dẫn thư mục bên dưới.
official-import-badge-classic = vrconfig.yml (định dạng { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Nhập
official-import-path_placeholder = Đường dẫn tới vrconfig.yml hoặc thư mục cấu hình SlimeVR v22…
official-import-import_path = Đường dẫn nhập
official-import-summary-height = Chiều cao { $heightCm } cm ({ $bones } xương tùy chỉnh)
official-import-summary-bones_only = { $bones } xương tùy chỉnh
official-import-summary-trackers = Đã gán { $assigned }/{ $total } bộ theo dõi
official-import-result-title = Đã nhập vào hồ sơ cài đặt "{ $settingsProfile }" và hồ sơ người dùng "{ $userProfile }"
official-import-serial-autoscroll = Tự động cuộn
official-import-serial-copy = Sao chép
official-import-serial-copied = Đã sao chép
official-import-serial-set_wifi = Cài đặt Wi-Fi…
official-import-serial-wifi_title = Cấu hình Wi-Fi cho bộ theo dõi
official-import-serial-wifi_desc = Gửi thông tin mạng Wi-Fi qua cổng nối tiếp USB tới bộ theo dõi ESP đã kết nối.
official-import-serial-wifi_ssid = SSID mạng
official-import-serial-wifi_password = Mật khẩu

# First-close tray choice & desktop preferences
tray_first_close-title = Đóng { -app-name }?
tray_first_close-description = Chọn hành động khi bạn đóng cửa sổ { -app-name }. Bạn có thể thay đổi tùy chọn này sau trong Cài đặt → Hành vi → Hành vi khi đóng.
tray_first_close-minimize = Thu nhỏ xuống khay hệ thống
tray_first_close-quit = Thoát { -app-name }
tray_first_close-remember = Ghi nhớ lựa chọn của tôi
settings-interface-behavior-close_behavior = Hành vi khi đóng
settings-interface-behavior-close_behavior-description = Chọn hành động khi bạn nhấn nút đóng cửa sổ chính.
settings-interface-behavior-close_behavior-ask = Hỏi mỗi lần
settings-interface-behavior-close_behavior-minimize = Thu nhỏ xuống khay hệ thống
settings-interface-behavior-close_behavior-quit = Thoát ngay
settings-sidebar-about = Giới thiệu
settings-sidebar-about_updates = Giới thiệu và cập nhật
settings-about-description = Thông tin dự án, cập nhật ứng dụng, thông tin bản dựng, tuyên bố miễn trừ trách nhiệm và giấy phép.
settings-about-project = Dự án
settings-about-build_time = Thời gian dựng
settings-about-git_sha = Commit bản dựng (SHA)
settings-about-disclaimer-title = Miễn trừ trách nhiệm
settings-about-disclaimer-body = { -app-name } là bản viết lại có sửa đổi của SlimeVR Server, được phát hành dưới tên khác. Đây là phiên bản do bên thứ ba phát triển, không liên kết với SlimeVR và không được SlimeVR hỗ trợ hay chứng thực. SlimeVR không chịu trách nhiệm về các vấn đề của phiên bản này; hãy báo cáo cho dự án này. Mọi tên gọi và nhãn hiệu liên quan đều thuộc về chủ sở hữu tương ứng.
settings-interface-behavior-gamepad_navigation = Điều hướng bằng tay cầm
settings-interface-behavior-gamepad_navigation-description = Cho phép tay cầm đã kết nối điều hướng giao diện { -app-name }.
settings-sidebar-maintenance = Bảo trì tiện ích bổ sung
settings-maintenance-description = Quản lý trình điều khiển SteamVR, phím tắt trên tay cầm và công cụ bảo trì.
settings-maintenance-driver-title = Trình điều khiển SteamVR OpenVR
settings-maintenance-driver-update_failed_title = Đăng ký trình điều khiển SteamVR OpenVR thất bại
settings-maintenance-driver-update_running = Đóng SteamVR rồi chọn “{ firmware_tool-retry }” để cài đặt trình điều khiển phù hợp với phiên bản { -app-name } đang dùng.
settings-maintenance-driver-update_missing = Không tìm thấy cấu hình SteamVR. Hãy khởi động SteamVR một lần, sau đó đóng SteamVR và chọn “{ firmware_tool-retry }” để { -app-name } đăng ký trình điều khiển.
settings-maintenance-driver-update_failed = { -app-name } không thể cập nhật trình điều khiển SteamVR.
settings-maintenance-driver-update_ignore = Bỏ qua
settings-maintenance-driver-update_ignore_hint = Nếu bạn chưa cần SteamVR lúc này (ví dụ như dùng OSC với kính độc lập), hãy chọn “{ settings-maintenance-driver-update_ignore }” để bỏ qua việc đăng ký trình điều khiển. Bạn có thể đăng ký thủ công sau trong { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Quản lý trình điều khiển { -bundled-driver-name } đi kèm và chuyển đổi giữa { -bundled-driver-name } và trình điều khiển SlimeVR mà không cần quyền quản trị viên.
settings-maintenance-steamvr-runtime = Trạng thái chạy SteamVR
settings-maintenance-driver-rust = Trình điều khiển đi kèm ({ -bundled-driver-name })
settings-maintenance-driver-official = Trình điều khiển SlimeVR
settings-maintenance-driver-conflict = Cả trình điều khiển { -bundled-driver-name } và trình điều khiển SlimeVR đều đang được bật. Hãy chuyển sang chỉ dùng một trình điều khiển để tránh trùng lặp tracker ảo.
settings-maintenance-driver-actions = Thao tác trình điều khiển
settings-maintenance-driver-actions-description = Các thay đổi sẽ có hiệu lực sau khi khởi động lại SteamVR nếu SteamVR đang chạy.
settings-maintenance-driver-register = Đăng ký & Bật
settings-maintenance-driver-unregister = Hủy đăng ký
settings-maintenance-driver-registered = Đã đăng ký
settings-maintenance-driver-version_bundled = Đi kèm v{ $version }
settings-maintenance-driver-version_mismatch = Đã đăng ký v{ $registered } · Đi kèm v{ $bundled }
settings-maintenance-driver-register_only = Đăng ký
settings-maintenance-driver-flatpak = Trình điều khiển được đăng ký khi khởi động cho cả Steam được cài đặt trực tiếp và Steam qua Flatpak. Hủy đăng ký để ngừng đăng ký tự động. Đăng ký lại để bật lại tính năng này.
settings-maintenance-driver-possible_conflict = Cả trình điều khiển { -bundled-driver-name } và trình điều khiển SlimeVR đều đã được đăng ký. Chỉ bật một trong hai trong SteamVR để tránh tracker bị trùng lặp.
settings-maintenance-driver-switch_rust = Dùng { -bundled-driver-name }
settings-maintenance-driver-switch_official = Chuyển sang trình điều khiển SlimeVR
settings-maintenance-state-running = Đang chạy
settings-maintenance-state-not_running = Không chạy
settings-maintenance-state-enabled = Đã bật
settings-maintenance-state-disabled = Đã tắt
settings-maintenance-state-blocked = Bị chặn
settings-maintenance-state-not_installed = Chưa cài đặt
settings-maintenance-bindings-title = Phím tắt trên tay cầm SteamVR
settings-maintenance-bindings-status = Dịch vụ phím tắt
settings-maintenance-bindings-autostart = Tự động bật khi SteamVR khởi động
settings-maintenance-bindings-autostart-description = Chọn { -app-name } trong phần gán nút tay cầm của SteamVR để gán nút cho các thao tác đặt lại, hiệu chỉnh hướng đeo và tạm dừng tracking.
settings-maintenance-bindings-actions = Chẩn đoán nâng cao
settings-maintenance-bindings-start = Khởi động
settings-maintenance-bindings-stop = Dừng
settings-maintenance-bindings-restart = Khởi động lại
settings-maintenance-bindings-disable = Vô hiệu hóa
settings-maintenance-bindings-state-running = Đang chạy
settings-maintenance-bindings-state-waiting_for_steamvr = Đang chờ SteamVR
settings-maintenance-bindings-state-stopped = Đã dừng
settings-maintenance-bindings-state-disabled = Đã vô hiệu hóa
settings-maintenance-bindings-state-failed = Thất bại
settings-maintenance-bindings-retry-paused = Đã dừng tự động thử lại. Hãy khởi động lại dịch vụ phím tắt hoặc SteamVR để thử lại.
settings-maintenance-bindings-unresponsive = OpenVR không phản hồi. Nếu tình trạng này tiếp diễn, hãy khởi động lại { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR hiện không chạy. Các phím tắt sẽ tự động bật khi SteamVR khởi động.
settings-maintenance-bindings-feedback-steamvr_required = Để bật phím tắt theo cách thủ công, hãy khởi động SteamVR trước.
settings-maintenance-tools-title = Công cụ bảo trì hệ thống
settings-maintenance-tools-description = Ngoại lệ Tường lửa Windows và trình điều khiển ESP USB-to-Serial yêu cầu quyền Quản trị viên và sẽ chạy trong cửa sổ dòng lệnh riêng biệt hiển thị rõ ràng để tránh nâng quyền ngầm và báo nhầm từ phần mềm diệt virus.
settings-maintenance-tools-external = Công cụ bên ngoài
settings-maintenance-tools-external-description = Mở bảng điều khiển công cụ tương tác đi kèm hoặc mở thư mục ứng dụng.
settings-maintenance-tools-open_script = Mở bảng điều khiển công cụ
settings-maintenance-tools-open_app_dir = Mở thư mục ứng dụng
settings-maintenance-backup-title = Sao lưu & Khôi phục
settings-maintenance-backup-mobile_title = Sao lưu cấu hình
settings-maintenance-backup-description = Xuất hồ sơ, gán cảm biến và cài đặt ứng dụng ra tệp nén .zip di động, hoặc khôi phục từ bản sao lưu trước đó.
settings-maintenance-backup-mobile_description = Khôi phục hồ sơ, gán cảm biến và cài đặt ứng dụng từ bản sao lưu .zip di động được tạo trên máy tính.
settings-maintenance-backup-include_media = Bao gồm mô hình VRM và âm thanh tùy chỉnh
settings-maintenance-backup-include_media-description = Thêm hình đại diện VRM đã lưu và tệp âm thanh phản hồi tùy chỉnh vào tệp sao lưu (làm tăng kích thước tệp).
settings-maintenance-backup-actions = Tệp lưu trữ cấu hình
settings-maintenance-backup-actions-description = Trước khi khôi phục bản sao lưu, ứng dụng sẽ tự động lưu một bản sao an toàn cho cài đặt hiện tại của bạn.
settings-maintenance-backup-export = Xuất bản sao lưu (.zip)
settings-maintenance-backup-import = Nhập bản sao lưu (.zip)
settings-maintenance-backup-save_title = Xuất bản sao lưu cấu hình
settings-maintenance-backup-open_title = Nhập bản sao lưu cấu hình
settings-maintenance-backup-filter = Bản sao lưu cấu hình (.zip)
settings-maintenance-backup-too_large = Bản sao lưu đã chọn vượt quá giới hạn { $maxMb } MB.
settings-maintenance-backup-exported = Đã xuất { $files } tệp tới { $path }.
settings-maintenance-backup-exported_count = Đã xuất bản sao lưu cấu hình ({ $files } tệp).
settings-maintenance-backup-import-confirm_title = Khôi phục bản sao lưu cấu hình?
settings-maintenance-backup-import-confirm_body = Bản sao lưu này được tạo vào { $date } ({ -app-name } { $version }) và chứa { $files } tệp ({ $media } tệp phương tiện). Cài đặt hiện tại sẽ được tự động sao lưu trước khi khôi phục.
settings-maintenance-backup-import-confirm_action = Khôi phục bản sao lưu
settings-maintenance-backup-import-cancel = Hủy
settings-maintenance-backup-imported = Đã khôi phục { $files } tệp từ bản sao lưu. Một bản sao an toàn của cài đặt trước đó đã được lưu tự động.
settings-maintenance-backup-imported_partial = Đã khôi phục { $files } tệp từ bản sao lưu, nhưng không thể khôi phục một số mục bộ nhớ cục bộ của ứng dụng: { $error }. Một bản sao an toàn của cài đặt trước đó đã được lưu tự động.
settings-maintenance-unregister_all-title = Hủy đăng ký tất cả tích hợp hệ thống
settings-maintenance-unregister_all-description = Chuẩn bị gỡ cài đặt bản này bằng cách hủy đăng ký trình điều khiển SteamVR, tắt tự động khởi chạy cùng SteamVR, tắt Khởi chạy khi đăng nhập và dọn tệp cầu nối máy chủ Flatpak khi an toàn. Hiệu chuẩn, hồ sơ và dữ liệu người dùng của bạn không bao giờ bị xóa.
settings-maintenance-unregister_all-description_login_only = Chuẩn bị gỡ cài đặt bản này bằng cách tắt Khởi chạy khi đăng nhập. Hiệu chuẩn, hồ sơ và dữ liệu người dùng của bạn không bao giờ bị xóa.
settings-maintenance-unregister_all-field = Dọn dẹp trước khi gỡ cài đặt
settings-maintenance-unregister_all-field-description = Gỡ bỏ các đăng ký với hệ điều hành và SteamVR trong khi giữ nguyên toàn bộ dữ liệu cá nhân và hồ sơ.
settings-maintenance-unregister_all-action = Hủy đăng ký tất cả tích hợp
settings-maintenance-unregister_all-confirm_title = Hủy đăng ký tất cả tích hợp hệ thống?
settings-maintenance-unregister_all-confirm_body = Thao tác này sẽ hủy đăng ký trình điều khiển SteamVR OpenVR, tắt Khởi động cùng SteamVR, tắt Khởi chạy khi đăng nhập và xóa các thư mục cầu nối máy chủ Flatpak khi SteamVR đã đóng. Hồ sơ người dùng, hiệu chuẩn và dữ liệu cá nhân của bạn vẫn được giữ nguyên.
settings-maintenance-unregister_all-confirm_body_login_only = Thao tác này sẽ tắt Khởi chạy khi đăng nhập. Hồ sơ người dùng, hiệu chuẩn và dữ liệu cá nhân của bạn vẫn được giữ nguyên.
settings-maintenance-unregister_all-confirm_action = Hủy đăng ký tất cả
settings-maintenance-unregister_all-success = Đã hủy đăng ký tất cả tích hợp hệ thống. Hồ sơ, hiệu chuẩn và dữ liệu cá nhân của bạn không bị thay đổi.
settings-maintenance-unregister_all-partial = Không thể hủy đăng ký một số tích hợp hệ thống: { $details }. Các bước khác đã hoàn tất và dữ liệu cá nhân của bạn không bị thay đổi.
settings-maintenance-unregister_all-failed = Không thể hủy đăng ký tích hợp hệ thống: { $details }. Hồ sơ, hiệu chuẩn và dữ liệu cá nhân của bạn không bị thay đổi.
settings-maintenance-unregister_all-step-driver = Trình điều khiển SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = Khởi động cùng SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Khởi chạy khi đăng nhập
settings-shortcuts-registration_failed = Hệ thống không thể đăng ký một hoặc nhiều phím tắt toàn cục.
settings-interface-behavior-start_with_steamvr = Khởi động cùng SteamVR
settings-interface-behavior-start_with_steamvr-description = Đăng ký { -app-name } làm ứng dụng lớp phủ khởi động của SteamVR để tự động mở khi SteamVR khởi động.
settings-interface-behavior-close_with_steamvr = Đóng cùng SteamVR
settings-interface-behavior-close_with_steamvr-description = Tự động thoát { -app-name } sau khi SteamVR đóng trong phiên làm việc.
settings-interface-behavior-steamvr_overlay = Ứng dụng lớp phủ SteamVR
settings-interface-behavior-steamvr_overlay-description = Bảng điều khiển SteamVR hiển thị cửa sổ { -app-name } từ màn hình máy tính.
settings-interface-behavior-steamvr_tracker_alerts = Cảnh báo tracker mất kết nối
settings-interface-behavior-steamvr_tracker_alerts-description = Hiển thị cảnh báo trong VR khi tracker mất kết nối hoặc kết nối lại.
settings-interface-behavior-steamvr_hid_tracker_alerts = Bao gồm cả tracker HID
settings-interface-behavior-steamvr_low_battery_alerts = Cảnh báo pin yếu cho tracker
settings-interface-behavior-steamvr_calibration_guide = Hướng dẫn hiệu chỉnh trong VR
settings-interface-behavior-steamvr_calibration_guide-description = Hiển thị hướng dẫn hiệu chỉnh trong kính VR. Bạn có thể bắt đầu hiệu chỉnh từ màn hình máy tính ngay cả khi đã tắt ứng dụng lớp phủ.

## Windows installer
installer-group-steamvr = Tích hợp SteamVR:
installer-group-system = Tùy chọn hệ thống (tường lửa và ESP cần quyền quản trị viên):
installer-task-steamvr_keep = Giữ nguyên trình điều khiển SteamVR hiện có (an toàn khi VR đang chạy)
installer-task-steamvr_install = Cài đặt / cập nhật và bật trình điều khiển { -bundled-driver-name } (vô hiệu hóa trình điều khiển SlimeVR nếu có)
installer-task-firewall = Thêm / cập nhật ngoại lệ Tường lửa Windows
installer-task-esp = Cài trình điều khiển USB cho ESP (chỉ dành cho tracker Wi-Fi, không cần khi dùng đầu thu)
installer-uninstall-title = Gỡ cài đặt { -app-name }
installer-uninstall-desc = Chọn các mục bổ sung muốn xóa khi gỡ cài đặt { -app-name }. Theo mặc định, cài đặt và dữ liệu hiệu chuẩn của bạn sẽ được giữ lại.
installer-uninstall-purge-label = Xóa toàn bộ cài đặt cá nhân và dữ liệu ứng dụng
installer-uninstall-purge-hint = Xóa hồ sơ hiệu chuẩn, tỷ lệ cơ thể, mô hình VRM, plugin đã cài đặt và dữ liệu cục bộ trong:
installer-uninstall-firewall-label = Xóa quy tắc Tường lửa Windows của { -app-name }
installer-uninstall-firewall-hint = Cần xác nhận quyền quản trị viên. Từ chối yêu cầu sẽ không hủy quá trình gỡ cài đặt.
installer-uninstall-continue = Gỡ cài đặt
installer-uninstall-purge-confirm = Bạn có chắc chắn muốn xóa vĩnh viễn toàn bộ cài đặt, hồ sơ hiệu chuẩn, tỷ lệ cơ thể, mô hình VRM và plugin của { -app-name } không? Thao tác này không thể hoàn tác.

## Upstream parity & quality additions
settings-serial-clear_pairing = Xóa ghép nối
settings-serial-clear_pairing-confirm = Xóa ghép nối trên { $tracker }?
settings-serial-clear_pairing-loss = Các liên kết tracker đã ghép nối lưu trên thiết bị này sẽ bị xóa.
home-sort-label = Sắp xếp tracker
home-sort-default = Mặc định (theo thiết bị)
home-sort-body_part = Bộ phận cơ thể
home-sort-asc = Tăng dần
home-sort-desc = Giảm dần
tracker-warmup-label = Độ ổn định nhiệt
tracker-warmup-startup_hold-short = Giữ yên ({ $secs }s)
tracker-warmup-startup_hold-detail = Giữ tracker đứng yên thêm { $secs } giây nữa để độ trôi con quay hồi chuyển ổn định sau khi bật.
tracker-warmup-cold_start-short = Khởi động lạnh
tracker-warmup-cold_start-detail = Phát hiện khởi động lạnh. Hãy tắt tracker, để ấm lên nhiệt độ phòng rồi bật lại.
tracker-warmup-warming_up-short = Đang làm ấm ({ $mins }p)
tracker-warmup-warming_up-detail = Chưa xác nhận ổn định nhiệt độ (đã chạy { $mins } phút). Chỉ để tham khảo; hiệu chuẩn không chờ bước này.
tracker-warmup-stable-short = Nhiệt độ ổn định
tracker-warmup-stable-detail = Nhiệt độ IMU đã ổn định (thay đổi < 0,5 °C). Chỉ để tham khảo.
settings-osc-vmc-avatar-add = Thêm VRM
settings-osc-vmc-avatar-remove = Xóa { $name }
settings-interface-appearance-date_format = Định dạng ngày
settings-interface-appearance-date_format-description = Kiểm soát cách hiển thị ngày trong nhật ký, thông tin Giới thiệu và ngày biên dịch firmware.
settings-interface-appearance-date_format-auto = Tự động ({ $sample })
settings-interface-sounds-custom_title = Âm thanh phản hồi tùy chỉnh
settings-interface-sounds-custom_description = Chọn tệp âm thanh tùy chỉnh (WAV, OGG, FLAC hoặc MP3) cho từng tín hiệu phản hồi.
settings-interface-sounds-default = Mặc định tích hợp
settings-interface-sounds-choose = Chọn
settings-interface-sounds-preview = Nghe thử âm thanh
settings-interface-sounds-reset = Đặt lại
settings-interface-sounds-slot-full_reset = Đặt lại toàn bộ
settings-interface-sounds-slot-yaw_reset = Đặt lại chiều quay lệch
settings-interface-sounds-slot-mounting_reset = Đặt lại hướng gắn tracker
settings-interface-sounds-slot-countdown = Tiếng đếm ngược
settings-interface-sounds-slot-tracking_pause = Tạm dừng theo dõi
settings-interface-sounds-slot-tracking_play = Tiếp tục theo dõi
settings-interface-sounds-slot-mew = Chuông đặt lại
tracker-status-fallback = Dự phòng
tracker-detail-drift_rate = Tốc độ trôi Yaw
tracker-detail-mounting_axis_offset = Độ lệch trục gắn
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Giữ tuyến thân và chân khi mất kết nối
settings-routing-fallback-description = Giữ đầu ra SteamVR và VRChat OSC hoạt động cho chuỗi thân và chân khi vẫn còn tracker cùng chuỗi đang hoạt động; tự động tắt ở tay và khuỷu tay để IK của trò chơi xử lý.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Làm mượt thích ứng tốc độ
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Giảm độ trễ làm mượt khi chuyển động nhanh trong khi vẫn giữ lọc mượt khi di chuyển chậm hoặc đứng yên.
settings-continuous_calibration-pause_not_upright-label = Tạm dừng căn giữa ngoài tư thế đứng/ngồi
settings-continuous_calibration-pause_not_upright-description = Giữ khóa khi đứng yên nhưng tạm dừng căn giữa Yaw khi đang di chuyển ở tư thế quỳ hoặc nằm.
settings-sidebar-diagnostics = Chẩn đoán kết nối
settings-diagnostics-description = Tình trạng kết nối trực tiếp, tốc độ dữ liệu, mất gói, độ trôi Yaw và sự kiện ngắt kết nối hoặc treo trong phiên hiện tại.
settings-diagnostics-summary-title = Tóm tắt phiên
settings-diagnostics-uptime = Thời gian chạy phiên
settings-diagnostics-active = Tracker hoạt động
settings-diagnostics-fallback = Dự phòng bật
settings-diagnostics-drops = Rớt kết nối & lỗi
settings-diagnostics-trackers-title = Tình trạng kết nối tracker
settings-diagnostics-trackers-empty = Chưa phát hiện tracker nào trong phiên này.
settings-diagnostics-unavailable = Chẩn đoán kết nối không khả dụng từ máy chủ hiện tại.
settings-diagnostics-frozen = Đơ dữ liệu
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Mất { $value }
settings-diagnostics-tracker-drops = { $count } lần rớt
settings-diagnostics-events-title = Sự kiện kết nối trong phiên
settings-diagnostics-events-count = Hiển thị { $count } sự kiện gần đây
settings-diagnostics-events-empty = Không có sự kiện ngắt kết nối, quá hạn hoặc đơ nào được ghi nhận trong phiên này.
settings-diagnostics-clear_events = Xóa sự kiện
settings-diagnostics-reason-disconnected = Đã ngắt kết nối
settings-diagnostics-reason-timed_out = Quá thời gian
settings-diagnostics-reason-error = Lỗi
settings-diagnostics-reason-occluded = Bị che khuất
settings-diagnostics-reason-frozen = Đơ góc xoay
settings-diagnostics-reason-reconnected = Đã kết nối lại
settings-about-licenses-title = Giấy phép mã nguồn mở
settings-about-licenses-description = Xem điều khoản giấy phép của dự án này, thông báo từ SlimeVR-Server gốc, phông chữ tích hợp và OpenVR SDK.
settings-about-licenses-show = Xem giấy phép
settings-about-licenses-group-project = Dự án này
settings-about-licenses-group-upstream = Dự án gốc & Bên thứ ba
settings-about-licenses-copy = Sao chép
settings-about-licenses-copied = Đã sao chép
settings-about-licenses-close = Đóng
settings-interface-appearance-fallback_font = Phông chữ dự phòng tùy chỉnh
settings-interface-appearance-fallback_font-description = Danh sách họ phông chữ cách nhau bằng dấu phẩy dùng sau phông chữ chính khi thiếu ký tự. Để trống để dùng mặc định.
settings-interface-appearance-fallback_font-placeholder = vd. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Không phát hiện quy tắc udev USB / HID trên Linux
linux_udev-banner-description = Bộ thu SlimeNRF và tracker USB có thể không mở được nếu thiếu quyền udev trong /etc/udev/rules.d.
linux_udev-banner-show_steps = Lệnh cài đặt
linux_udev-banner-hide_steps = Ẩn lệnh
linux_udev-banner-dismiss = Bỏ qua
settings-section-prev = Mục cài đặt trước
settings-section-next = Mục cài đặt tiếp theo
settings-pull_next-hint = Kéo lên để chuyển sang { $section }
settings-pull_next-release = Thả ra để chuyển sang { $section }
settings-pull_prev-hint = Kéo xuống để chuyển sang { $section }
settings-scroll_prev-hint = Tiếp tục cuộn lên để chuyển sang { $section }
settings-scroll_next-hint = Tiếp tục cuộn xuống để chuyển sang { $section }
android-notification-connected = Đã kết nối { $count } tracker
android-notification-idle = Chưa kết nối tracker · đang chạy nền
android-notification-exit = Thoát
android-notification-permission-title = Quyền thông báo chạy nền
android-notification-permission-desc = Cho phép thông báo để Android hiển thị số tracker đang kết nối và nút Thoát khi { -app-name } chạy nền.
android-notification-permission-status-granted = Đã cho phép
android-notification-permission-status-default = Chưa cấp quyền
android-notification-permission-status-denied = Đã chặn
android-notification-permission-request = Cho phép thông báo
android-notification-permission-open_settings = Mở cài đặt ứng dụng
tracker-status-ok-resting = OK (Resting)
tracker-status-ok-entering_sleep = OK (Entering Sleep)
tracker-status-ok-calibrating = OK (Calibrating)
tracker-firmware-section-title = Firmware State
tracker-firmware-tracker_rest = Tracker Rest
tracker-firmware-fusion_rest = Fusion Rest
tracker-firmware-power = Power Event
tracker-firmware-calibration = Calibration
tracker-firmware-rest-rest = Resting
tracker-firmware-rest-not_rest = Moving
tracker-firmware-rest-unknown = Unknown
tracker-firmware-fusion_rest-rest_detected = Rest
tracker-firmware-fusion_rest-not_rest_detected = Active
tracker-firmware-fusion_rest-unknown = Unknown
tracker-firmware-fusion_rest-unavailable = Unavailable
tracker-firmware-power-will_wom = Will Sleep
tracker-firmware-power-will_wom_forced = Will Sleep (Forced)
tracker-firmware-power-will_shutdown = Shutting Down
tracker-firmware-power-boot = Booted
tracker-firmware-power-wake = Woke Up
tracker-firmware-power-will_reboot = Rebooting
tracker-firmware-power-wom_cancelled = Sleep Cancelled
tracker-firmware-power-watchdog_reset = Watchdog Reset
tracker-firmware-cal-kind-imu_zro = IMU ZRO
tracker-firmware-cal-kind-accel_poses = Accel 6-Side
tracker-firmware-cal-kind-mag_manual = Mag Manual
tracker-firmware-cal-kind-mag_online = Mag Online
tracker-firmware-cal-kind-gyro_sens = Gyro Sens
tracker-firmware-cal-kind-tcal_boot = TCAL Boot
tracker-firmware-cal-kind-tcal_runtime = TCAL Runtime
tracker-firmware-cal-event-accepted = Queued
tracker-firmware-cal-event-begin = Started
tracker-firmware-cal-event-step = Running
tracker-firmware-cal-event-end = Finished
tracker-firmware-cal-event-rejected = Rejected
tracker-firmware-cal-outcome-success = Success
tracker-firmware-cal-outcome-failed = Failed
tracker-firmware-cal-outcome-cancelled = Cancelled
tracker-firmware-cal-outcome-skipped = Skipped
tracker-firmware-cal-outcome-unknown = Unknown
charts-avg = Avg
charts-radio_window = Radio history window
common-unavailable = Unavailable
settings-continuous_calibration-bypass-label = Tạm bỏ qua hiệu chỉnh
settings-continuous_calibration-bypass-description = Tạm dừng áp dụng các giá trị hiệu chỉnh đã học mà không xóa hay thay đổi giá trị hiệu chuẩn đã lưu, để so sánh với tư thế chưa hiệu chỉnh.
settings-continuous_calibration-status-badge-bypassed = Đang bỏ qua
settings-continuous_calibration-status-text-bypassed = Tạm bỏ qua hiệu chỉnh; các giá trị hiệu chuẩn đã lưu được giữ nguyên.
settings-continuous_calibration-tracker-bypassed = Đang bỏ qua
tracker-continuous_calibration-bypassed = Đang bỏ qua hiệu chuẩn liên tục
home-continuous_calibration_bypassed_banner = Đang bỏ qua hiệu chuẩn liên tục. Nhấp để quản lý
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Độ lệch trong trò chơi
game-offsets-tab-proportions = 1. Game proportions
game-offsets-tab-points = 2. Binding points
game-offsets-turn-on = Turn on
game-offsets-enable-layer = Enable layer
game-offsets-tip-leg = Leg length keeps eye height fixed. For longer thighs, lower the knees.
game-offsets-tip-torso = Lengthen the chest to shorten the waist by the same amount.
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
game-offsets-description = Khi bật, các thay đổi có hiệu lực ngay trong trò chơi. Hủy hoặc rời khỏi trang này để khôi phục các giá trị đã lưu.
game-offsets-enabled = Dùng độ lệch trong trò chơi
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Chỉnh độ lệch trong trò chơi
game-offsets-hip = Hông
game-offsets-chest = Ngực
game-offsets-knee = Đầu gối
game-offsets-elbow = Khuỷu tay
game-offsets-foot = Bàn chân
game-offsets-link = Liên kết hai bên
game-offsets-up = Lên / xuống
game-offsets-forward = Trước / sau
game-offsets-knee-hint = Giá trị dương trên trục lên xuống đưa điểm về phía hông. Cả hai trục xoay theo đùi.
game-offsets-elbow-hint = Giá trị dương trên trục lên xuống đưa điểm về phía vai. Cả hai trục xoay theo bắp tay.
game-offsets-foot-hint = Tính từ cuối đoạn xương bàn chân. Giá trị dương đưa điểm lên trên hoặc về phía ngón chân.
game-offsets-torso-hint = Giá trị dương đưa điểm lên trên hoặc ra trước theo thân người.
game-offsets-reset = Đặt lại điểm này
game-offsets-reset-pair = Đặt lại hai bên
game-offsets-apply = Lưu độ lệch
game-offsets-original = Điểm gốc
game-offsets-draft = Xem trước
game-offsets-live = Trực tiếp
game-offsets-front = Mặt trước
game-offsets-side = Mặt bên
game-offsets-lift = Nâng gối
game-offsets-example = Tư thế mẫu
game-offsets-detail = Cận cảnh
game-offsets-unrouted = Điểm này chưa có đầu ra cho trò chơi
game-offsets-invalid = Nhập giá trị từ −{ $cm } đến +{ $cm } cm.
game-offsets-failed = Không thể áp dụng độ lệch. Hãy thử lại.
game-offsets-unavailable = Kết nối với máy chủ theo dõi để chỉnh độ lệch.
game-offsets-saved = Đã lưu độ lệch. Hãy bật để dùng trong trò chơi.
game-offsets-recalibrate = Vị trí đã thay đổi. Hãy hiệu chuẩn lại tính năng theo dõi toàn thân trong trò chơi.
game-offsets-dirty = Có thay đổi chưa lưu
game-offsets-pick = Chọn một điểm trên bộ xương hoặc dùng các nút phía trên.
game-offsets-proportions-enabled = Tỷ lệ cơ thể trong trò chơi
game-offsets-points-enabled = Độ lệch điểm gắn
game-offsets-chain = Bộ xương trong trò chơi
game-offsets-arm = Tỷ lệ tay
game-offsets-arm-length = Tổng chiều dài tay
game-offsets-elbow-shift = Vị trí khuỷu tay
game-offsets-arm-hint = Dùng cho chế độ Height trong VRChat. Giá trị dương làm bắp tay ngắn đi và cẳng tay dài thêm một đoạn bằng nhau. Cổ tay giữ nguyên vị trí.
game-offsets-arm-saved = Đã lưu: { $percent }%
game-offsets-arm-reset = Đặt lại tỷ lệ tay
game-offsets-leg = Tỷ lệ chân
game-offsets-knee-shift = Độ cao đầu gối
game-offsets-hip-anchor = Điểm tham chiếu của hông
game-offsets-hip-anchor-desc = 0% Trung điểm giữa hai khớp háng, 50% Xương chậu, 100% Thắt lưng. Trên 50%, điểm theo dõi xoay theo một phần góc xoay của thắt lưng.
game-offsets-hip-anchor-legs = Trung điểm giữa hai khớp háng
game-offsets-hip-anchor-pelvis = Xương chậu
game-offsets-hip-anchor-waist = Thắt lưng
game-offsets-hip-anchor-custom = Tùy chỉnh
game-offsets-hip-position = Vị trí tham chiếu của hông
game-offsets-chest-anchor = Điểm tham chiếu của ngực
game-offsets-chest-anchor-desc = Chọn vị trí điểm theo dõi ngực, sau đó có thể chỉnh góc xoay riêng.
game-offsets-chest-anchor-upper = Ngực trên
game-offsets-chest-anchor-center = Giữa ngực
game-offsets-chest-anchor-lower = Ngực dưới
game-offsets-chest-rotation = Trọng số góc xoay của ngực dưới
game-offsets-chest-rotation-desc = Ở mức 0%, điểm theo dõi xoay theo ngực trên. Ở mức 100%, điểm này xoay theo ngực dưới.
game-offsets-ankle-mode = Cách dịch chuyển mắt cá chân
game-offsets-ankle-mode-desc = Mặc định, hướng dịch chuyển theo cẳng chân. Khi chỉ dịch chuyển điểm theo dõi, hướng dịch chuyển theo bàn chân mà không làm thay đổi vị trí đầu gối hay chiều dài chân.
game-offsets-ankle-mode-skeleton = Điều chỉnh bộ xương trong trò chơi
game-offsets-ankle-mode-tracker = Chỉ dịch điểm theo dõi bàn chân
game-offsets-ankle-height = Độ cao mắt cá chân
game-offsets-ankle-shift = Mắt cá chân trước / sau
game-offsets-leg-length = Tổng chiều dài chân
game-offsets-leg-hint = Thân trên sẽ bù cho chiều dài chân để giữ nguyên độ cao mắt khi đứng. Giảm độ cao đầu gối (−) phù hợp với avatar có đùi dài và cẳng chân ngắn (tăng + ngược lại): dịch chuyển đầu gối khi chân chạm đất và dịch chuyển cả đầu gối lẫn bàn chân tự do khi gập hoặc nhấc chân. Giá trị dương dịch mắt cá chân lên trên hoặc về phía trước.
game-offsets-torso = Tỷ lệ thân người
game-offsets-torso-length = Chiều dài thân
game-offsets-chest-shift = Chiều dài phần ngực
game-offsets-shoulder-width = Chiều rộng vai
game-offsets-hip-width = Chiều rộng hông
game-offsets-chest-shift-hint = Chiều dài thân phóng to hoặc thu nhỏ thân trên độc lập với chiều dài chân, dịch chuyển đồng thời hông, đầu gối và mắt cá chân mà không ép gập gối. Với giá trị dương của chiều dài ngực, phần ngực dài thêm bao nhiêu thì phần eo ngắn đi bấy nhiêu.
game-offsets-torso-reset = Đặt lại tỷ lệ thân người
game-offsets-general = Tỷ lệ chung
game-offsets-avatar = Tỷ lệ của avatar này
game-offsets-avatar-save = Lưu cho avatar này
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Chưa nhận diện được avatar. Đang dùng tỷ lệ chung.
game-offsets-clear-avatar = Xóa kết quả nhận diện
game-offsets-clear-hint = Sau khi xóa, hệ thống vẫn giữ các hồ sơ đã lưu và tiếp tục theo dõi việc đổi avatar.
game-offsets-discarded = Avatar hoặc hồ sơ đã thay đổi. Các chỉnh sửa chưa lưu đã bị hủy.
game-offsets-edit-general = Chỉnh sửa tỷ lệ chung
game-offsets-override-kept = Sau khi lưu, avatar này vẫn sẽ dùng tỷ lệ riêng.
game-offsets-profiles = Hồ sơ avatar đã lưu
game-offsets-empty-profiles = Chưa lưu hồ sơ avatar nào.
game-offsets-copy = Sao chép tỷ lệ vào bản nháp
game-offsets-save-all = Lưu chỉnh sửa riêng cho avatar này và chỉnh sửa chung
game-offsets-shared-dirty = Có thay đổi chưa lưu áp dụng cho mọi avatar
game-offsets-modes = Cài đặt lưu lần cuối trong VRChat
game-offsets-reread = Đọc lại
game-offsets-modes-hint = Chế độ Height điều chỉnh kích thước avatar theo chiều cao cơ thể. Chỉ chế độ Lock Both dùng cả vị trí và góc xoay của ngực.
game-offsets-status-off = Off
game-offsets-status-active = Active
game-offsets-status-layers-off = Layers off
game-offsets-status-layer-muted = Layer off
game-offsets-status-disabled-hint = Game offsets are off. Turn on the switch above to send adjustments to SteamVR or VRChat.
game-offsets-status-layers-off-hint = Both Game proportions and Binding point offsets are turned off below.
game-offsets-status-layer-muted-hint = The selected layer is turned off below, so these controls will not affect game output yet.
game-offsets-status-no-route-hint = If the trackers don’t line up with your avatar’s joints, try adjusting the game offsets.
game-offsets-status-targets = Sending to { $targets }
game-offsets-scope-general = Scope: General proportions
game-offsets-scope-general-for-avatar = Scope: General proportions ({ $id } has no override)
game-offsets-scope-avatar = Scope: Avatar override ({ $id })
game-offsets-scope-general-overridden = Scope: Editing general ({ $id } still uses its own override)
game-offsets-vrc-workflow-hint = VRChat workflow: Enter FBT calibration (white tracker balls) first, adjust these sliders until the white balls match your avatar’s joints, then confirm calibration. Static standing shifts are absorbed by calibration, so the difference shows mainly when sitting, squatting, or kneeling. Adjusting after calibration shifts joints relative to the bound pose.
game-offsets-open_proportions = Body proportions
game-offsets-leave_title = Unsaved game offset changes
game-offsets-leave_desc = Leaving this view discards unsaved game offset edits. Save before switching?
game-offsets-leave_save = Save & switch
game-offsets-leave_discard = Discard & switch
game-offsets-shared = Mọi avatar dùng chung công tắc lớp và vị trí điểm theo dõi bàn chân. Theo mặc định, độ lệch điểm gắn cũng được dùng chung.
game-offsets-avatar-points = Điểm gắn riêng cho avatar này
game-offsets-avatar-points-desc = Chỉ lưu độ lệch cho avatar này. Tắt để trở lại độ lệch dùng chung.
game-offsets-leg-reset = Đặt lại tỷ lệ chân
game-offsets-leg-adjusted = { $side }: Đã điều chỉnh đầu gối
game-offsets-leg-fallback = { $side }: Không xác định được vị trí đầu gối. Dùng vị trí ban đầu của đầu gối.
game-offsets-bend = Gập tay
game-offsets-reach = Duỗi tay
game-offsets-arm-missing = { $side }: Không theo dõi được cổ tay. Dùng vị trí ban đầu của khuỷu tay.
game-offsets-arm-ambiguous = { $side }: Không xác định được hướng khuỷu tay. Dùng vị trí ban đầu của khuỷu tay.
game-offsets-arm-gap = { $side }: Cổ tay nằm ngoài tầm với của cánh tay trong trò chơi { $cm } cm. Đã điều chỉnh khuỷu tay đến vị trí giới hạn.
game-offsets-arm-adjusted = { $side }: Đã điều chỉnh khuỷu tay
body-check-title = Kiểm tra bộ xương trong VR
body-check-stop = Dừng kiểm tra trong VR
body-check-joint = Đo khớp
body-check-mount = Vị trí tracker
body-check-controller = Tay cầm dùng để đo
body-check-knee = { $side }: đầu gối
body-check-ankle = { $side }: cổ chân
body-check-elbow = { $side }: khuỷu tay
body-check-wrist = { $side }: cổ tay
body-check-hip = { $side }: hông
body-check-tip = Điểm tiếp xúc (cm)
body-check-axes = Tính từ gốc tọa độ của tay cầm: +X sang phải, +Y lên trên, +Z ra sau. Căn chấm trắng trùng với điểm tiếp xúc.
body-check-how = Đóng bảng điều khiển. Đặt chấm trắng lên khớp hoặc tracker rồi bóp cò trên tay cầm đó. Mở lại bảng điều khiển để xem kết quả đo.
body-check-colors = Các đường màu xanh lơ biểu thị bộ xương của bạn. Chấm màu hổ phách cho biết vị trí ước tính của tracker, còn chấm xanh lá cho biết vị trí đã đo.
body-check-live = Trực tiếp
body-check-mark = Lần đo gần nhất
body-check-values = Đầu đo { $probe } cm · Mục tiêu { $target } cm · Chênh lệch { $delta } cm
body-check-save = Lưu vị trí tracker
body-check-clear = Dùng vị trí ước tính
body-check-saved = Đang dùng vị trí đã đo
body-check-unavailable = Dùng gói dành cho Windows hoặc Linux và bật trình điều khiển SteamVR.
body-check-waiting = Đang chờ lớp phủ SteamVR. Hãy khởi động SteamVR và kết nối trình điều khiển.
body-check-head = Đang chờ theo dõi kính VR. Hãy tiếp tục theo dõi và kiểm tra trình điều khiển SteamVR.
body-check-hand = Đưa tay cầm đã chọn vào tầm nhìn.
body-check-tracker = Kết nối tracker, gán cho bộ phận cơ thể này rồi hoàn tất việc đặt lại.
body-check-busy = Hoàn tất hiệu chỉnh để tiếp tục kiểm tra trong VR.
body-check-error = Không đo được. Hãy kiểm tra tracker đã chọn và thử lại.
body-check-physical = Bộ xương thực (màu xanh lơ)
body-check-game = Bộ xương trong trò chơi (nét đứt màu hồng)
body-check-bindings = Điểm gắn (hình vuông màu vàng)
body-check-length-help = Dùng cùng một tay cầm và cùng một điểm tiếp xúc. Với tay hoặc chân, đánh dấu hai đầu của đoạn cần đo ở cùng một bên cơ thể. Để đo chiều rộng, đánh dấu hai vai hoặc hai khớp háng. Để đo chiều dài thân người, đánh dấu mép trên của phần ngực trên và mép dưới của xương chậu (hông).
body-check-repeat-help = Đo mỗi điểm ít nhất 3 lần để kiểm tra độ nhất quán. Mỗi điểm dùng kết quả của 5 lần đo gần nhất. Mọi phép đo đều dựa trên bộ xương thực.
body-check-single = Đã đo một lần
body-check-repeat = Đã đo nhiều lần
body-check-stable = Ổn định
body-check-unstable = Không nhất quán
body-check-stats = Số lần đo ít nhất mỗi điểm: { $count } · Khoảng dao động lớn nhất: { $spread }
body-check-difference = Chênh lệch hai bên: { $delta }
body-check-preview = Xem trước tỉ lệ cơ thể trong VR
body-check-preview-help = Bộ xương đề xuất màu hồng hiển thị chồng lên bộ xương hiện tại màu xanh lơ. Tắt chế độ xem trước để khôi phục bộ xương trong trò chơi và cài đặt điểm gắn.
body-check-marked = Đã đánh dấu: { $joints }
body-check-remeasure = Kiểm tra dấu ở cả hai khớp rồi đo lại.
body-check-reset = Xóa dấu
body-check-confirm = Áp dụng các thay đổi được đề xuất. Chiều dài tay và chân áp dụng cho cả hai bên.
body-check-apply = Áp dụng tỉ lệ
body-check-applied = Đã cập nhật tỉ lệ cơ thể.
body-check-active = Đang kiểm tra trong VR
body-check-panel-tab = Kiểm tra VR
body-check-preview-tab = Xem trước 3D
body-check-open-panel = Hiện bảng
body-check-hide-panel = Ẩn bảng
body-check-distance_breakdown = 3D distance { $distance } cm · Horizontal { $horizontal } cm
body-check-tape = Free tape (hold trigger)
body-check-tape-target = Target proportion
body-check-tape-free = Free ruler only
body-check-tape-live = Measuring (release trigger to lock)
body-check-tape-last = Last tape measurement
body-check-tape-dragging = Pulling
body-check-tape-axes = Vertical ΔY { $dy } cm · Horizontal { $horizontal } cm
body-check-tape-history = Recent
body-check-tape-how = Close the dashboard, hold the trigger at the start point, move the white dot to the end point (such as hip width, shoulder width, or limb length), and release to lock the 3D distance. Adjust the contact point offset so the white dot sits on the part of the controller touching your body.

## App updates
settings-about-build_number = Bản dựng
settings-about-updates-title = Cập nhật ứng dụng
settings-about-updates-description = Kiểm tra phiên bản { -app-name } mới mà không làm gián đoạn quá trình theo dõi.
settings-about-source = Mã nguồn { -app-name }
settings-about-releases = Các bản phát hành ứng dụng
settings-about-firmware = Firmware SlimeNRF
settings-about-tracker_source = Mã nguồn tracker
settings-about-receiver_source = Mã nguồn bộ thu
settings-about-firmware_releases = Các bản phát hành firmware
settings-about-link_failed = Không mở được liên kết. Hãy sao chép địa chỉ.
settings-about-updates-running = Đang chạy phiên bản { $version }
settings-about-updates-channel = Kênh đã đăng ký
settings-about-updates-channel-stable = Ổn định
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Chuyển sang { $version }
settings-about-updates-keep = Giữ phiên bản hiện tại
settings-about-updates-switch_install = Chuyển và khởi động lại
settings-about-updates-switch_hint = Bạn vẫn đăng ký kênh { $channel } dù chọn cách nào.
settings-about-updates-switch_backup = Phiên bản cũ có thể không đọc được cài đặt. Trước khi chuyển, { -app-name } sao lưu cài đặt và hồ sơ vào thư mục channel-backups/.
settings-about-updates-channel-deferred = Thay đổi kênh sẽ được áp dụng sau khi bản cập nhật hiện tại hoàn tất.
settings-about-updates-auto_check = Kiểm tra cập nhật khi khởi động
settings-about-updates-auto_check-description = Kiểm tra bản cập nhật khi khởi động và thông báo khi có phiên bản mới.
settings-about-updates-distribution = Loại cài đặt
settings-about-updates-distribution-windows_installed = Trình cài đặt Windows
settings-about-updates-distribution-standalone = Gói lưu trữ di động
settings-about-updates-distribution-standalone_mixed = Thư mục di động có tệp người dùng
settings-about-updates-distribution-standalone_readonly = Vị trí di động không thể ghi
settings-about-updates-distribution-managed = Trình quản lý gói ({ $format })
settings-about-updates-managed-system = Hệ thống
settings-about-updates-distribution-mobile = Gói ứng dụng di động
settings-about-updates-distribution-development = Bản dựng phát triển
settings-about-updates-distribution-unknown = Cài đặt thủ công
settings-about-updates-check = Kiểm tra cập nhật
settings-about-updates-checking = Đang kiểm tra cập nhật…
settings-about-updates-status-unavailable = Tính năng kiểm tra cập nhật tự động không được bật trong bản dựng này.
settings-about-updates-status-up_to_date = Bạn đang dùng phiên bản mới nhất trên kênh { $channel }.
settings-about-updates-status-no_platform = Phiên bản { $version } đã có trên kênh { $channel }, nhưng chưa có gói cho nền tảng này.
settings-about-updates-status-available = Phiên bản { $version } đã có trên kênh { $channel }.
settings-about-updates-status-downloading = Đang tải xuống { $version }…
settings-about-updates-status-ready = Phiên bản { $version } đã được xác minh và sẵn sàng cài đặt.
settings-about-updates-status-installing = Đang chuẩn bị cài đặt { $version } và khởi động lại…
settings-about-updates-status-failed = Cập nhật thất bại: { $reason }
settings-about-updates-notes_title = Ghi chú phát hành
settings-about-updates-notes_empty = Không có ghi chú phát hành nào cho phiên bản này.
settings-about-updates-download = Tải bản cập nhật
settings-about-updates-cancel = Hủy tải xuống
settings-about-updates-retry = Thử lại
settings-about-updates-install_restart = Cập nhật và khởi động lại
settings-about-updates-status-unpublished = Bạn đã đăng ký kênh { $channel }. Kênh này chưa có bản phát hành nào.
settings-about-updates-status-older = Bạn đang dùng phiên bản { $current }. Kênh { $channel } cung cấp phiên bản { $version }. Hãy sao lưu cài đặt trước vì các phiên bản cũ có thể không đọc được cài đặt này.
settings-about-updates-open_download = Mở trang phát hành
settings-about-updates-wait = Chờ bản cập nhật tiếp theo
settings-about-updates-switch_download = Tải về để chuyển phiên bản
settings-about-updates-android_older = Android có thể chặn quá trình cài đặt này. Hãy giữ lại ứng dụng và chờ phiên bản tương thích.
settings-about-updates-portable_older = Giải nén vào một thư mục mới.
settings-about-updates-manual_mixed = Thư mục này chứa tệp bổ sung ({ $files }) ngoài gói lưu trữ phát hành. Hãy tải xuống và giải nén { $version } vào thư mục mới để không ghi đè tệp của bạn.
settings-about-updates-manual_readonly = Ứng dụng không thể cập nhật tại vị trí này. Hãy tải xuống và giải nén { $version } vào vị trí có quyền ghi hoặc cập nhật bằng quyền quản trị viên.
settings-about-updates-manual_managed = Cập nhật qua { $format }.
settings-about-updates-manual_unknown = Tự động thay thế bị tắt đối với cấu trúc thư mục không nhận diện được. Hãy tải xuống { $version } và giải nén vào một thư mục riêng.
settings-about-updates-blocked = Hãy hoàn tất tác vụ đang chạy trước khi khởi động lại để cập nhật: { $reason }
settings-about-updates-blocker-bvh = Đang ghi BVH
settings-about-updates-blocker-motion = Đang ghi chuyển động
settings-about-updates-blocker-calibration = Đang cân chỉnh
settings-about-updates-blocker-firmware = Đang cập nhật firmware
settings-about-updates-blocker-steamvr = Phiên SteamVR đang hoạt động
settings-about-updates-confirm_trackers-title = Khởi động lại để cài đặt { $version }?
settings-about-updates-confirm_trackers-body = Hiện đang kết nối { $count } tracker. Cập nhật sẽ tạm dừng theo dõi và khởi động lại { -app-name }.
settings-about-updates-confirm_trackers-confirm = Cập nhật và khởi động lại
settings-about-updates-confirm_trackers-cancel = Tiếp tục theo dõi
settings-about-updates-previous_error-title = Bản cập nhật trước chưa hoàn tất
settings-about-updates-previous_error-dismiss = Bỏ qua
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = Đã tải xuống { $received }
settings-about-updates-package_status = Vỏ ứng dụng { $shellVersion } (bản dựng { $shellBuild }) · Gói { $packageVersion } (bản dựng { $packageBuild })
settings-about-updates-fast_ota_badge = Cập nhật nhanh
settings-about-updates-fast_ota_notice = Bản cập nhật gói gọn nhẹ. Áp dụng sau khi khởi động lại nhanh mà không cần trình cài đặt.
settings-about-updates-package_next_launch = Sẵn sàng — sẽ áp dụng ở lần khởi động tiếp theo.
settings-about-updates-package_ready_notice = Bản cập nhật này đã được tải xuống và sẽ tự động áp dụng ở lần khởi động tiếp theo.
settings-about-updates-staged_package_notice = Gói { $version } từ kênh { $channel } đã được tải xuống và sẽ kích hoạt ở lần khởi động tiếp theo.
settings-about-updates-extensions_staged = Đã chuẩn bị { $count } bản cập nhật tiện ích mở rộng và sẽ áp dụng ở lần khởi động tiếp theo.
app_update-title = Cập nhật phần mềm
app_update-ready-title = Bản cập nhật đã sẵn sàng
app_update-target_version = Phiên bản đích { $version }
app_update-download_size = Dung lượng tải xuống { $size }
app_update-later = Để sau
app_update-downloading-heading = Đang tải bản cập nhật…
app_update-downloading-continue_running = { -app-name } vẫn tiếp tục chạy trong khi tải xuống và xác minh.
app_update-download_background = Tải ở chế độ nền
app_update-ready-question = Khởi động lại ngay để cài đặt phiên bản mới?
app_update-ready-later_hint = Nếu chờ sau, bản cập nhật đã tải sẽ được giữ lại để cài bất cứ lúc nào.
app_update-ready-not_now = Chưa phải lúc này
app_update-restart_later = Khởi động lại sau
app_update-ready-restart_now = Khởi động lại và cài đặt
app_update-steamvr_deferred_notice = SteamVR đang chạy. { -app-name } sẽ cập nhật và khởi động lại ngay; nếu trình điều khiển OpenVR thay đổi, nó sẽ tự hoàn tất cập nhật sau khi bạn đóng SteamVR.
topbar-update-available = Cập nhật { $version }
topbar-announcements = Thông báo
topbar-announcements-unread = Thông báo ({ $count } chưa đọc)
announcements-title = Thông báo
announcements-unread_badge = { $count } chưa đọc
announcements-mark_all_read = Đánh dấu tất cả là đã đọc
announcements-refresh = Làm mới
announcements-close = Đóng
announcements-unread_section = Chưa đọc ({ $count })
announcements-read_section = Đã đọc ({ $count })
announcements-collapse = Thu gọn
announcements-expand = Mở rộng
announcements-mark_read = Đánh dấu đã đọc
announcements-read_badge = Đã đọc
announcements-new_badge = Mới
announcements-back = Quay lại
announcements-empty = Chưa có thông báo nào.
announcements-loading = Đang tải thông báo…
announcements-error = Không thể làm mới thông báo: { $error }
announcements-retry = Thử lại
announcements-category-event = Sự kiện
announcements-category-notice = Thông báo
announcements-category-update = Cập nhật
announcements-category-maintenance = Bảo trì
announcements-action_error = Không thể lưu trạng thái đã đọc: { $error }
settings-sidebar-plugins = Plugin
settings-plugins-panels_description = Các bảng cài đặt do plugin đang hoạt động cung cấp.
settings-plugins-panel_error = Không thể hiển thị bảng plugin: { $error }
settings-plugins-panel_retry = Thử lại
settings-plugins-page_unavailable = Trang plugin này không khả dụng.
settings-plugins-page_back = Quay lại Trang chủ
settings-plugins-enabled = Đã bật
settings-plugins-runtime-title = Phần mở rộng NSH đã tải
settings-plugins-runtime-empty = Không có phần mở rộng NSH nào được tải trong phiên này.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Làm mới
settings-plugins-state-running = Đang chạy
settings-plugins-state-trial = Dùng thử
settings-plugins-state-incompatible = Không tương thích
settings-plugins-state-failed = Thất bại
settings-plugins-state-unknown = Không rõ
settings-plugins-state-disabled = Đã tắt
settings-plugins-state-paused = Đã tạm dừng
settings-plugins-requires-extension = Đã tạm dừng — yêu cầu bật { $id }.
settings-plugins-state-pending = Sẽ bật ở lần khởi chạy tiếp theo
settings-plugins-runtime-restart_hint = Việc cài đặt, cập nhật, bật, tắt hoặc gỡ bỏ tiện ích mở rộng sẽ có hiệu lực sau khi khởi động lại { -app-name }.
settings-plugins-runtime-restart = Khởi động lại ngay
settings-plugins-uninstall = Gỡ cài đặt
settings-plugins-uninstall-cancel = Hủy
settings-plugins-uninstall-confirm = Gỡ cài đặt { $id }? Các tệp của nó sẽ bị xóa khỏi thiết bị này.
settings-plugins-install-title = Cài đặt phần mở rộng
settings-plugins-install-description = Thả gói phần mở rộng đã ký vào đây hoặc chọn một tệp. Phần mở rộng có thể làm mọi thứ mà { -app-name } làm được, vì vậy chỉ cài các gói được ký bởi người bạn tin tưởng. Gói sẽ kích hoạt ngay sau khi xác nhận.
settings-plugins-install-drop_hint = Thả gói phần mở rộng (.nshpkg) vào đây
settings-plugins-install-choose = Chọn gói…
settings-plugins-install-filter = Gói phần mở rộng NSH (.nshpkg)
settings-plugins-install-confirm = Cài đặt { $name }?
settings-plugins-install-confirm_detail = { $id }, phiên bản { $version } (bản dựng { $build }). Được ký dưới { $signer }. Kích hoạt ngay sau khi xác nhận.
settings-plugins-install = Cài đặt
settings-plugins-runtime-dev_restart_hint = Khởi động lại { -app-name } thủ công để áp dụng các thay đổi tiện ích mở rộng.
settings-plugins-restart-blocked_update = Vui lòng đợi bản cập nhật ứng dụng hoàn tất trước khi khởi động lại.
settings-plugins-state-uninstalling = Gỡ khi khởi động lại
settings-plugins-state-disabling = Tắt khi khởi động lại
settings-plugins-state-updating = Cập nhật khi khởi động lại
settings-plugins-install-too_large = Tệp đã chọn vượt quá giới hạn kích thước gói { $maxMb } MiB.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Quản lý thiết bị hiện đang ở giai đoạn beta; điều khiển bộ thu, hiệu chuẩn cảm biến và cập nhật firmware vẫn đang được hoàn thiện. Hãy kiểm tra trạng thái thiết bị trước khi nạp firmware, đặt lại hoặc hủy ghép nối.
devices-tab-overview = Overview
devices-refresh = Refresh
devices-wifi-connect = Set up Wi-Fi
devices-remote = Remote receivers
devices-console = Device console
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
devices-requires-desktop = Requires the desktop device console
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
devices-sleep-all = Put all to sleep ({ $count })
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
devices-tracker-write-only-settings = Lệnh nâng cao cho tracker
devices-sleep = Sleep
devices-shutdown = Shut down
devices-shutdown-warning = The tracker will power off into deep sleep and stop sending data until you turn it back on manually. This only affects an active tracker, not one already in Wake-on-Motion sleep; wake it and wait briefly before sending if needed.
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
devices-cal-accel-guide = Giữ yên tracker ở 18 hướng khác nhau theo thứ tự bất kỳ. Ví dụ, bạn có thể dùng 6 mặt và 12 cạnh. Chờ từng tư thế được ghi lại rồi mới đổi hướng.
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
devices-fw-reconcile-offline = Bộ thu vẫn đang khởi động lại hoặc đã ngắt kết nối. Hãy đợi một lát rồi kiểm tra lại.
devices-fw-reconcile-same-build = Bộ thu đang trực tuyến với { $version }, trùng với bản dựng trước đó. Nếu bạn cài lại cùng một firmware thì cập nhật đã hoàn tất.
devices-fw-reconcile-same-build-generic = Bộ thu đang trực tuyến với cùng bản dựng firmware như trước. Nếu bạn cài lại cùng một firmware thì cập nhật đã hoàn tất.
devices-fw-reconcile-unconfirmed = Vẫn chưa thể xác nhận kích hoạt. Hãy kiểm tra phiên bản firmware của bộ thu bên dưới hoặc thử lại.
devices-fw-reconcile-dismiss = Đánh dấu đã kiểm tra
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
devices-fw-usb-guide = Kết nối thiết bị qua USB. Nếu dùng UF2, hãy chuyển thiết bị sang chế độ cập nhật firmware (DFU) và đợi ổ đĩa xuất hiện.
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
devices-fw-usb-opendfu = Nếu dùng OpenDFU, hãy chuyển đầu thu sang chế độ DFU. Kiểm tra mẫu bo mạch và cổng USB rồi chọn tệp .hex tương ứng.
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
devices-cal-3d-mag-legend = Xanh lá: đã thu thập · Xanh lơ: hướng hiện tại và quỹ đạo · Xám: còn lại
devices-cal-3d-gyro-legend = X: đỏ · Y: xanh lá · Z: xanh dương. Khi bạn bắt đầu xoay tracker, trục 3D sẽ tự căn theo hướng xoay.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = { $online } trực tuyến · Đã chọn { $selected }
devices-fw-select-all = Chọn tất cả thiết bị trực tuyến
devices-fw-clear-selection = Bỏ chọn tất cả
devices-fw-reading = Đang đọc thông tin firmware…
devices-fw-unavailable = Không lấy được thông tin firmware
devices-fw-offline = Đang ngủ / Ngoại tuyến
devices-fw-matched-label = Đã khớp
devices-fw-sleeping =
    { $count ->
    [one] Có 1 tracker đang ngủ. Hãy đánh thức tracker để ứng dụng tự động nhận diện và bạn có thể cập nhật không dây.
    *[other] Có { $count } tracker đang ngủ. Hãy đánh thức các tracker để ứng dụng tự động nhận diện và bạn có thể cập nhật không dây.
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
devices-fw-usb-empty = Kết nối thiết bị đang ở chế độ UF2 hoặc OpenDFU qua USB.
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
devices-tab-active = { $label } · Đang thực hiện
devices-dismiss = Đóng
devices-row-more = Thao tác khác cho { $name }
devices-pair-slots = Số vị trí đã ghép đôi: { $used } / { $max }
devices-channel-invalid-range = Nhập số nguyên từ { $min } đến { $max }.
devices-channel-invalid-excluded = Bộ thu đã loại trừ kênh { $channel }.
devices-channel-filled = Đã điền kênh { $channel }. Nhấn nút áp dụng để chuyển sang kênh này.
devices-channel-clear-warning = Thao tác này sẽ bỏ ghim kênh và quay về chế độ chọn kênh tự động hoặc dùng kênh mặc định. Các tracker có thể ngắt kết nối trong giây lát rồi kết nối lại.
devices-fw-select-first = Chọn ít nhất một thiết bị ở bên trái để tải firmware xuống và đối chiếu với thiết bị.
devices-fw-clear-finished = Xóa các mục đã hoàn tất
devices-fw-active-title = Các bản cập nhật firmware đang thực hiện
devices-fw-group-trackers =
    { $count ->
    *[other] { $count } tracker
    }
devices-cal-batch-select-all = Chọn tất cả
devices-cal-batch-clear = Bỏ chọn tất cả
devices-cal-batch-progress = Thiết bị { $current } / { $total }
devices-cal-manual-section = Độ lệch độ nhạy chỉnh thủ công
devices-cal-mag-disabled-hint = Từ kế đang tắt. Hãy bật từ kế trước khi hiệu chuẩn.
devices-cal-3d-idle = Chưa bắt đầu · Nhấn nút bắt đầu hiệu chuẩn để ghi lại tiến trình
devices-cal-3d-recording = Đang ghi lại tiến trình
devices-cal-3d-done = Đã đạt mục tiêu về độ bao phủ
devices-cal-phase-identify = Đang nhận diện tracker…
devices-cal-phase-wait-still = Giữ yên tracker…
devices-cal-phase-retrim = Đang tinh chỉnh lại cảm biến…
devices-cal-phase-collect = Đang thu thập mẫu hiệu chuẩn…
devices-cal-phase-wait-pose = Đặt tracker ở tư thế thứ { $pose } trong 18 tư thế và giữ yên
devices-cal-phase-capture-pose = Đang ghi tư thế thứ { $pose } trong 18 tư thế…
devices-cal-phase-pose-done = Đã ghi { $count }/18 tư thế
devices-cal-phase-retry = Đang thử lại bước hiệu chuẩn này…
devices-cal-phase-wait-rotation = Bắt đầu xoay tracker quanh trục đã chọn
devices-cal-phase-record-rotation = Đang ghi dữ liệu xoay…
devices-cal-phase-fit = Đang tính các thông số hiệu chuẩn…
devices-cal-phase-freeze = Đang khóa mô hình hiệu chuẩn…
devices-cal-phase-validate = Đang kiểm tra kết quả hiệu chuẩn…
devices-cal-phase-probation = Đang kiểm tra độ ổn định…
devices-cal-phase-apply-pending = Đang áp dụng kết quả hiệu chuẩn…
devices-cal-phase-confirm = Đang xác nhận kết quả hiệu chuẩn…
devices-cal-phase-storage = Đang lưu kết quả hiệu chuẩn vào bộ nhớ flash…
devices-cal-phase-coverage = Đang đo độ bao phủ của dữ liệu từ trường…
devices-dev-hid-paused = Đã tạm dừng
devices-dev-hid-clear = Xóa danh sách
devices-dev-hid-reset-filters = Đặt lại bộ lọc
devices-dev-hid-cat-pose = Tư thế
devices-dev-hid-cat-info = Thông tin
devices-dev-hid-cat-status = Trạng thái
devices-dev-hid-cat-registration = Đăng ký
devices-dev-hid-cat-command = Lệnh
devices-dev-hid-cat-commandAck = Xác nhận lệnh (ACK)
devices-dev-hid-cat-trackerEvent = Sự kiện tracker
devices-dev-hid-cat-firmwareInfo = Thông tin firmware
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Bảng điều khiển
devices-dev-hid-cat-other = Khác
devices-dev-raw-recording = Đang thu dữ liệu
devices-dev-raw-copy-path = Sao chép đường dẫn
devices-dev-raw-slot-paired = Vị trí #{ $slot } · { $name }
devices-dev-vqf-unsaved = Thay đổi chưa áp dụng
devices-dev-vqf-discard = Hủy thay đổi
devices-dev-vqf-yaml-dirty-hint = Áp dụng hoặc hủy các thay đổi đang chờ trước khi nhập hoặc xuất YAML.
devices-dev-vqf-legend-lines = Đường biểu diễn:
devices-dev-vqf-legend-bands = Vùng tô màu:
devices-pair-full = Tất cả { $max } khe đã được sử dụng. Hãy hủy ghép nối một tracker để giải phóng khe.
devices-pair-identify-hint = Dừng ghép nối để nhận diện các tracker mới.
devices-channel-use-current = Hiện kênh đã báo cáo
devices-cal-retry = Thử lại
devices-cal-mag-unconfirmed = Tracker chưa xác nhận thay đổi cảm biến từ trường. Hãy kiểm tra công tắc và thử lại.
devices-fw-receiver-selected = Đã chọn bộ thu
devices-dev-raw-slot-offline = Khe #{ $slot } · { $name } (ngoại tuyến)
devices-dev-raw-disconnected = { $serial } đã ngắt kết nối
devices-dev-raw-manual-slot = Khe thủ công
devices-dev-vqf-replace = Tải bản ghi khác sẽ hủy các thiết lập VQF chưa áp dụng.
devices-dev-vqf-discard-load = Hủy và tải
devices-fw-cancel-batch = Hủy hàng loạt
devices-pair-target-reached = Đã đạt mục tiêu. Chọn “Dừng ghép nối” để hoàn tất.
devices-wifi-forget-warning = Quên thiết bị Wi-Fi này sẽ xóa toàn bộ cảm biến trên thiết bị và xóa các vị trí cơ thể, hướng đeo và tên đã lưu của chúng.
devices-shutdown-all = Shut down all ({ $count } online)
devices-shutdown-tracker-warning = { $name } will power off into deep sleep until you turn it back on manually. This only affects active trackers, not trackers already in Wake-on-Motion sleep; wake them and wait briefly to reconnect before sending.
devices-shutdown-all-warning = { $count } active trackers will power off into deep sleep until you turn them back on manually. Trackers already in Wake-on-Motion sleep will not be affected; wake them and wait briefly to reconnect before sending.
devices-receiver-sleep-all-warning = { $receiver }: { $count } online trackers will enter Wake-on-Motion sleep and resume when moved.
devices-receiver-sleep-one-warning = { $receiver }: { $name } will enter Wake-on-Motion sleep and resume when moved.
devices-receiver-shutdown-all-warning = { $receiver }: { $count } active trackers will power off into deep sleep until you turn them back on manually. Trackers already in Wake-on-Motion sleep will not be affected; wake them and wait briefly to reconnect before sending.
devices-receiver-shutdown-one-warning = { $receiver }: { $name } will power off into deep sleep until you turn it back on manually. Only active trackers are affected; trackers already in Wake-on-Motion sleep must be woken and reconnected first.
home-receiver-sleep-all-tooltip = Sleep all · Wake on Motion ({ $count } online)
home-receiver-shutdown-all-tooltip = Shut down all · Deep sleep ({ $count } online)
devices-test-mode = Test mode (fixed rate, no sleep)
devices-test-mode-hint = Keeps trackers transmitting at a fixed packet rate and suppresses sleep until disabled, rebooted, or powered off. Use 0 for the built-in 100 TPS default.
devices-test-mode-tps = Target packet rate (TPS, 0 = default)
devices-test-mode-tps-default = Default (100)
devices-test-mode-tps-preset = { $tps } TPS
devices-test-mode-enable = Enable test mode
devices-test-mode-disable = Disable test mode
devices-test-mode-all-policy-note = Targeting all trackers engages the receiver's sticky test-mode policy so reconnecting trackers also stay in test mode until you turn it off.
devices-tdma = TDMA radio scheduling
devices-tdma-off-warning = Turning off TDMA scheduling can increase wireless packet collisions and latency.
devices-meow = Meow
devices-batch-commands = Batch & debug commands
devices-batch-targets = Target trackers
devices-batch-target-all = All online ({ $count })
devices-batch-target-selected = Selected: { $selected } of { $online } online
devices-batch-no-online = No online trackers are ready to receive commands on this receiver.
devices-batch-section-power = Power & Wake on Motion
devices-batch-section-debug = Diagnostics & debug
devices-batch-section-settings = Sensor & T-Cal settings (write-only)
devices-batch-section-maintenance = Maintenance & resets
devices-batch-reboot-warning = Tracking will pause while { $count } trackers restart.
devices-batch-fusion-warning = { $count } trackers will recalculate their orientation. Tracking may shift briefly.
devices-batch-dfu-warning = { $count } trackers will stop tracking and enter firmware update mode.
devices-batch-wom-reset-warning = { $count } trackers will restore their default Wake-on-Motion sleep timeout.
devices-batch-reset-cal-warning = This clears { $scopes } calibration data on { $count } trackers. You can't undo this.
devices-batch-mag-eligible = Magnetometer commands apply only to selected trackers with a magnetometer ({ $count } eligible).
devices-batch-sent-count = Sent "{ $action }" to { $count } trackers.
devices-batch-partial-failure = Sent "{ $action }" to { $ok } of { $total } trackers.
devices-batch-test-all-sent = Receiver sticky test mode updated: { $action }.

settings-plugins-device_action-unknown_actor = Một tiện ích mở rộng
settings-plugins-device_action-confirm_title = Cho phép "{ $action }"?
settings-plugins-device_action-confirm_description = { $actor } muốn thực hiện "{ $action }" trên { $target }.
settings-plugins-device_action-confirm_allow = Cho phép

## UI progressive disclosure & guided workflows
devices-more-tools = More tools
devices-return-to-detail = Back to { $name } details
devices-fw-mode-wireless = Wireless (OTA)
devices-fw-mode-wired = Wired (USB / DFU)
devices-fw-switch-wired = Switch to Wired USB update
devices-fw-step-select-devices = 1. Select online devices
devices-fw-step-choose-firmware = 2. Match firmware
devices-fw-step-review-queue = 3. Review and update
devices-fw-more-sources = More sources & advanced options
devices-fw-advanced-options = Advanced options
devices-fw-latest-release = Latest release: { $version }
devices-fw-bootloader-mode = Update bootloader instead (advanced)
devices-fw-bootloader-back = Return to application firmware
devices-fw-history = Update history ({ $count })
devices-fw-wired-step1 = 1. Connect device and enter update mode
devices-fw-wired-step2 = 2. Choose firmware
devices-fw-wired-step3 = 3. Flash and verify
devices-fw-wired-mode-single = Single device
devices-fw-wired-mode-batch = Batch UF2 (multiple trackers)
devices-fw-wired-ready-devices = Ready in update mode
devices-fw-wired-online-devices = Connected devices (restart into DFU)
devices-fw-wired-physical-hint = If the device is offline, connect USB and double-press its Reset button (or hold Boot on ESP boards) until it appears above.
devices-fw-wired-waiting-dfu = Sent DFU restart to { $device }. Waiting for the USB drive or DFU port to appear…
devices-fw-wired-online-match = Download and stage firmware
devices-fw-wired-pre-dfu-matched = Matched automatically from { $device } before DFU
devices-fw-wired-select-variant = { $board } shares multiple hardware builds. Confirm the exact variant before flashing:
devices-fw-wired-batch-count = Flashed { $count } in this batch
devices-fw-wired-batch-next = Unplug the finished tracker and connect the next same-board tracker in UF2 mode.
devices-fw-wired-no-target = Select or connect a ready USB device in step 1 first.
devices-fw-wired-release-loading = Checking latest online releases…
devices-fw-wired-select-local = Choose local file…
devices-cal-recommended-section = Routine calibration
devices-cal-advanced-section = Advanced & experimental calibration

tracker-detail-core-config = Core setup
tracker-detail-health-summary = Health & hardware summary
tracker-detail-advanced-diagnostics = Advanced diagnostics & live charts
tracker-detail-calibrate-accel-cta = Calibrate accelerometer
dongle-detail-channel-toggle = Channel settings & RF scan
dongle-detail-advanced-diagnostics = Advanced hardware & RF live charts
dongle-detail-batch-commands = Batch & maintenance commands…
devices-batch-advanced-section = Advanced settings & debug tools

calibration-proportions-step1-physical = Physical proportions
calibration-proportions-step2-avatar = Avatar alignment
calibration-proportions-advanced-manual = Advanced fine-tuning
calibration-proportions-symptoms-btn = Symptoms guide
calibration-proportions-assistants-title = Guided measurement tools
calibration-proportions-assistants-desc = Measure your legs or arms automatically while keeping the hip and knee sliders visible above.
calibration-proportions-assistant-quick-leg-desc = Touch floor, knee, and hip with one VR controller.
calibration-proportions-assistant-autobone-desc = Record a short walking and squatting capture to estimate bone ratios.
calibration-proportions-assistant-arms-desc = Measure arm reach from your headset and controllers.
calibration-proportions-back-scaled = Back to height & legs
calibration-proportions-transfer-tools = Import / export & tools
body-check-tip-offset-section = Probe tip offset calibration

home-display-settings = Display settings
home-assign-unassigned-cta = Assign parts
toolbar-mounting-mode-step = Step
toolbar-mounting-mode-pose = Pose
toolbar-mounting-mode-manual = Manual
home-reset-cue-full = Stand straight with feet together and look straight ahead.
home-reset-cue-yaw = Face straight forward and hold your head level.
home-reset-cue-mounting-pose = Hold the ski squat pose with knees bent and shins angled forward.
home-reset-cue-feet = Stand flat with both feet pointing straight ahead.
home-reset-cue-fingers = Hold your hands flat with fingers straight and thumbs aligned.
home-reset-cue-toes = Keep both feet flat on the floor with toes pointing forward.
calibration-autobone-dev_only = AutoBone is hidden by default because its estimates are still unreliable. Enable Developer Mode in Settings if you want to test it, or use Height & legs and Manual adjustments instead.
game-offsets-dev-migration-notice-title = Advanced avatar alignment options were reset
game-offsets-dev-migration-notice-desc = Total leg length, shoulder width, hip width, hip output reference, and binding-point fine tuning now require Developer Mode. Previously saved values for those options were cleared to defaults. Your torso, ankle, knee, arm, and chest settings were kept.
game-offsets-dev-migration-open-dev = Open Developer Settings
game-offsets-dev-migration-dismiss = Got it
game-offsets-shared-basic = All avatars share the enabled switches and foot output position.
