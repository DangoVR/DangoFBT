# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = 서버에 연결하는 중...
websocket-connection_lost = 서버와의 연결이 끊어졌어요. 다시 연결하는 중...
websocket-connection_lost-desc = { -app-name } 서버에 오류가 발생한 것 같습니다. 로그를 확인하고 프로그램을 재시작해 주세요
startup-port-in-use = 트래커 포트 사용 중
startup-port-busy = 이 포트를 사용하는 앱을 종료한 후 다시 시도해 주세요.
startup-slimevr-running = SlimeVR Server가 이 포트를 사용하고 있습니다. 종료하면 SlimeVR의 트래킹이 중단됩니다.
startup-close-slimevr = SlimeVR Server 종료 후 다시 시도
startup-closing-slimevr = SlimeVR Server 종료 중…
startup-close-slimevr-failed = SlimeVR Server를 종료할 수 없습니다. 직접 종료한 후 다시 시도해 주세요.
websocket-timedout = 서버에 연결할 수 없습니다
websocket-timedout-desc = { -app-name } 서버에 오류가 발생했거나 연결 시간이 초과된 것 같습니다. 로그를 확인하고 프로그램을 재시작해 주세요
websocket-report-question = 오류 보고서를 보내 문제 해결에 도움을 주세요.
websocket-report-send = 보고서 보내기
websocket-report-sent = 보고서가 전송되었습니다. 감사합니다!
websocket-error-close = { -app-name } 종료
websocket-error-logs = 로그 폴더 열기

## Update notification
version_update-title = 새로운 버전 발견: { $version }
version_update-description = "{ version_update-update }"를 클릭하면 { -app-name } 설치 프로그램이 다운로드됩니다.
version_update-update = 업데이트
version_update-close = 닫기

## Tips
tips-find_tracker = 어떤 트래커가 어디에 대응되는지 모르겠나요? 트래커를 흔들면 해당 트래커에 해당되는 항목이 강조 표시돼요.
tips-do_not_move_heels = 기록하는 동안 발뒤꿈치가 움직이지 않도록 조심하세요!
tips-file_select = 파일을 <u>열거나</u>, 여기에 드래그&드롭하세요.
tips-failed_webgl = WebGL 초기화에 실패했습니다.

## Units
unit-meter = 미터
unit-foot = 피트
unit-inch = 인치
unit-cm = cm

## Dropdown
dropdown_select-all = 모두 선택
dropdown_unselect-all = 모두 선택 해제

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = 비밀번호 표시
input-password-hide = 비밀번호 숨기기

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = 파일 지우기
file_input-clear_folder = 폴더 지우기

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = 문서 열기
titlebar-search = 검색
titlebar-settings = 설정 열기
titlebar-update = 업데이트 다운로드
titlebar-minimize = 최소화
titlebar-maximize = 최대화
titlebar-close = 닫기
titlebar-profiles = 프로필
titlebar-profiles-tooltip = 설정 및 사용자 프로필 전환
titlebar-profiles-settings = 설정
titlebar-profiles-user = 사용자
titlebar-profiles-manage = 프로필 관리

## Body parts
body_part-NONE = 할당되지 않음
body_part-HEAD = 머리
body_part-NECK = 목
body_part-RIGHT_SHOULDER = 오른쪽 어깨
body_part-RIGHT_UPPER_ARM = 오른쪽 팔 위
body_part-RIGHT_LOWER_ARM = 오른쪽 팔 아래
body_part-RIGHT_HAND = 오른손
body_part-RIGHT_UPPER_LEG = 오른쪽 다리 위
body_part-RIGHT_LOWER_LEG = 오른쪽 다리 아래
body_part-RIGHT_FOOT = 오른발
body_part-UPPER_CHEST = 가슴 위
body_part-LOWER_CHEST = 하부 가슴
body_part-UPPER_WAIST = 상부 허리
body_part-LOWER_WAIST = 하부 허리
body_part-HIP = 골반
body_part-LEFT_SHOULDER = 오른쪽 어깨
body_part-LEFT_UPPER_ARM = 왼쪽 팔 위
body_part-LEFT_LOWER_ARM = 왼쪽 팔 아래
body_part-LEFT_HAND = 왼손
body_part-LEFT_UPPER_LEG = 왼쪽 다리 위
body_part-LEFT_LOWER_LEG = 왼쪽 다리 아래
body_part-LEFT_FOOT = 왼발
body_part-LEFT_THUMB_METACARPAL = 왼쪽 엄지 중수골
body_part-LEFT_THUMB_PROXIMAL = 왼쪽 엄지 근위부
body_part-LEFT_THUMB_DISTAL = 왼쪽 엄지 원위부
body_part-LEFT_INDEX_PROXIMAL = 왼쪽 검지 근위부
body_part-LEFT_INDEX_INTERMEDIATE = 왼쪽 검지 중간부
body_part-LEFT_INDEX_DISTAL = 왼쪽 검지 원위부
body_part-LEFT_MIDDLE_PROXIMAL = 왼쪽 중지 근위부
body_part-LEFT_MIDDLE_INTERMEDIATE = 왼쪽 중지 중간부
body_part-LEFT_MIDDLE_DISTAL = 왼쪽 중지 원위부
body_part-LEFT_RING_PROXIMAL = 왼쪽 약지 근위부
body_part-LEFT_RING_INTERMEDIATE = 왼쪽 약지 중간부
body_part-LEFT_RING_DISTAL = 왼쪽 약지 원위부
body_part-LEFT_LITTLE_PROXIMAL = 왼쪽 소지 근위부
body_part-LEFT_LITTLE_INTERMEDIATE = 왼쪽 소지 중간부
body_part-LEFT_LITTLE_DISTAL = 왼쪽 소지 원위부
body_part-RIGHT_THUMB_METACARPAL = 오른쪽 엄지 중수골
body_part-RIGHT_THUMB_PROXIMAL = 오른쪽 엄지 근위부
body_part-RIGHT_THUMB_DISTAL = 오른쪽 엄지 원위부
body_part-RIGHT_INDEX_PROXIMAL = 오른쪽 검지 근위부
body_part-RIGHT_INDEX_INTERMEDIATE = 오른쪽 검지 중간부
body_part-RIGHT_INDEX_DISTAL = 오른쪽 검지 원위부
body_part-RIGHT_MIDDLE_PROXIMAL = 오른쪽 중지 근위부
body_part-RIGHT_MIDDLE_INTERMEDIATE = 오른쪽 중지 중간부
body_part-RIGHT_MIDDLE_DISTAL = 오른쪽 중지 원위부
body_part-RIGHT_RING_PROXIMAL = 오른쪽 약지 근위부
body_part-RIGHT_RING_INTERMEDIATE = 오른쪽 약지 중간부
body_part-RIGHT_RING_DISTAL = 오른쪽 약지 원위부
body_part-RIGHT_LITTLE_PROXIMAL = 오른쪽 소지 근위부
body_part-RIGHT_LITTLE_INTERMEDIATE = 오른쪽 소지 중간부
body_part-RIGHT_LITTLE_DISTAL = 오른쪽 소지 원위부
body_part-LEFT_BIG_TOE = 왼쪽 엄지발가락
body_part-LEFT_INDEX_TOE = 왼쪽 둘째발가락
body_part-LEFT_MIDDLE_TOE = 왼쪽 셋째발가락
body_part-LEFT_RING_TOE = 왼쪽 넷째발가락
body_part-LEFT_LITTLE_TOE = 왼쪽 새끼발가락
body_part-RIGHT_TOES = 오른쪽 발가락
body_part-RIGHT_BIG_TOE = 오른쪽 엄지발가락
body_part-RIGHT_INDEX_TOE = 오른쪽 둘째발가락
body_part-RIGHT_MIDDLE_TOE = 오른쪽 셋째발가락
body_part-RIGHT_RING_TOE = 오른쪽 넷째발가락
body_part-RIGHT_LITTLE_TOE = 오른쪽 새끼발가락

## Proportions
skeleton_bone-NONE = 없음
skeleton_bone-NECK = 목 길이
skeleton_bone-NECK-desc = 머리 중앙에서 목 아래쪽까지의 거리입니다.
    조절하려면 고개를 끄덕이듯 위아래로 움직이거나 좌우로 기울이면서
    다른 트래커의 움직임이 거의 느껴지지 않을 때까지 값을 조정하세요.
skeleton_bone-torso_group = 몸통 길이
skeleton_bone-torso_group-desc = 목 아래에서 엉덩이까지의 거리입니다.
    조절하려면 똑바로 선 상태에서 가상의 엉덩이가 실제 엉덩이와
    일직선이 될 때까지 값을 조정하세요.
skeleton_bone-UPPER_CHEST = 가슴 위쪽 길이
skeleton_bone-UPPER_CHEST-desc = 목 아래에서 가슴 중앙까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-torso_group }"를 알맞게 맞춘 다음, 다양한 자세
    (앉기, 허리 굽히기, 눕기 등)를 취하며 가상의 척추가 실제 척추와 일치할 때까지 값을 조정하세요.
skeleton_bone-LOWER_CHEST = 하부 가슴 길이
skeleton_bone-LOWER_CHEST-desc = 가슴 중앙에서 척추 중앙까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-torso_group }"를 알맞게 맞춘 다음, 다양한 자세
    (앉기, 허리 굽히기, 눕기 등)를 취하며 가상의 척추가 실제 척추와 일치할 때까지 값을 조정하세요.
skeleton_bone-UPPER_WAIST = 상부 허리 길이
skeleton_bone-UPPER_WAIST-desc = 척추 중앙에서 배꼽 바로 위쪽까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-torso_group }"를 알맞게 맞춘 다음, 다양한 자세
    (앉기, 허리 굽히기, 눕기 등)를 취하며 가상의 척추가 실제 척추와 일치할 때까지 값을 조정하세요.
skeleton_bone-LOWER_WAIST = 하부 허리 길이
skeleton_bone-LOWER_WAIST-desc = 배꼽 바로 위에서 배꼽 바로 아래까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-torso_group }"를 알맞게 맞춘 다음, 다양한 자세
    (앉기, 허리 굽히기, 눕기 등)를 취하며 가상의 척추가 실제 척추와 일치할 때까지 값을 조정하세요.
skeleton_bone-HIP = 골반 길이
skeleton_bone-HIP-desc = 배꼽 바로 아래에서 엉덩이까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-torso_group }"를 알맞게 설정한 다음, 다양한 자세
    (앉기, 허리 굽히기, 눕기 등)를 취하며 가상의 척추가 실제 척추와 일치할 때까지 값을 조정하세요.
skeleton_bone-HIPS_WIDTH = 골반 너비
skeleton_bone-HIPS_WIDTH-desc = 양다리가 시작되는 지점 사이의 거리입니다.
    조절하려면 다리를 곧게 편 상태에서 전체 초기화를 실행한 뒤,
    가상의 다리가 실제 다리와 수평으로 일치할 때까지 값을 조정하세요.
skeleton_bone-leg_group = 다리 길이
skeleton_bone-leg_group-desc = 엉덩이에서 발까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-torso_group }"를 알맞게 맞춘 다음,
    가상의 발 높이가 실제 발 높이와 같아질 때까지 값을 조정하세요.
skeleton_bone-UPPER_LEG = 위쪽 다리 길이
skeleton_bone-UPPER_LEG-desc = 엉덩이에서 무릎까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-leg_group }"를 알맞게 맞춘 다음,
    가상의 무릎 높이가 실제 무릎 높이와 같아질 때까지 값을 조정하세요.
skeleton_bone-LOWER_LEG = 아래쪽 다리 길이
skeleton_bone-LOWER_LEG-desc = 무릎에서 발목까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-leg_group }"를 알맞게 맞춘 다음,
    가상의 무릎 높이가 실제 무릎 높이와 같아질 때까지 값을 조정하세요.
skeleton_bone-FOOT_DISTANCE = 발목 높이
skeleton_bone-FOOT_DISTANCE-desc = 발목 피벗에서 바닥까지의 수직 거리입니다.
skeleton_bone-FOOT_LENGTH = 발 크기
skeleton_bone-FOOT_LENGTH-desc = 발목에서 발끝까지의 거리입니다.
    조절하려면 까치발을 든 상태에서 가상의 발이 제자리에 고정될 때까지 값을 조정하세요.
skeleton_bone-FOOT_SHIFT = 발 밀림
skeleton_bone-FOOT_SHIFT-desc = 무릎에서 발목까지의 수평 거리입니다.
    다양한 아바타 본 구조에 맞게 발의 기준점을 이동시킵니다.
    조절하려면 게임 내에서 캘리브레이션한 뒤 발을 아래로 기울여 보세요. 이때 다리가 아래로 내려가면
    값을 높이고, 위로 올라가면 값을 낮추세요. 값을 변경한 후에는 반드시 다시 캘리브레이션하세요.
skeleton_bone-SHOULDERS_DISTANCE = 어깨 거리
skeleton_bone-SHOULDERS_DISTANCE-desc = 목 아래에서 어깨까지의 수직 거리입니다.
    조절하려면 "{ skeleton_bone-UPPER_ARM }"을 0으로 설정한 뒤, 가상의 팔꿈치 트래커가
    실제 어깨와 수직으로 정렬될 때까지 값을 조정하세요.
skeleton_bone-SHOULDERS_WIDTH = 어깨 너비
skeleton_bone-SHOULDERS_WIDTH-desc = 양쪽 어깨 사이의 수평 거리입니다.
    조절하려면 "{ skeleton_bone-UPPER_ARM }"을 0으로 설정한 뒤, 가상의 팔꿈치 트래커가
    실제 어깨와 수평으로 정렬될 때까지 값을 조정하세요.
skeleton_bone-arm_group = 팔 길이
skeleton_bone-arm_group-desc = 어깨에서 손목까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-SHOULDERS_DISTANCE }"를 알맞게 맞추고 "{ skeleton_bone-HAND }"를
    0으로 설정한 뒤, 손 트래커가 손목과 정렬될 때까지 값을 조정하세요.
skeleton_bone-UPPER_ARM = 위쪽 팔 거리
skeleton_bone-UPPER_ARM-desc = 어깨에서 팔꿈치까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-arm_group }"를 알맞게 맞춘 다음,
    팔꿈치 트래커가 실제 팔꿈치와 정렬될 때까지 값을 조정하세요.
skeleton_bone-LOWER_ARM = 아래쪽 팔 길이
skeleton_bone-LOWER_ARM-desc = 팔꿈치에서 손목까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-arm_group }"를 알맞게 맞춘 다음,
    팔꿈치 트래커가 실제 팔꿈치와 정렬될 때까지 값을 조정하세요.
skeleton_bone-HAND = 손 길이
skeleton_bone-HAND-desc = 손목에서 손가락 관절까지의 거리입니다.
    조절하려면 먼저 "{ skeleton_bone-arm_group }"를 알맞게 맞춘 다음,
    손 트래커가 손가락 관절과 수직으로 정렬될 때까지 값을 조정하세요.

## Tracker reset buttons
reset-reset_all = 모든 신체 비율 초기화
reset-reset_all_warning-reset = 신체 비율 초기화
reset-reset_all_warning-cancel = 취소
reset-full = 전체 정렬
reset-mounting = 착용 방향 정렬
reset-mounting-feet = 발 캘리브레이션
reset-mounting-toes = 발가락 캘리브레이션
reset-mounting-fingers = 손가락 캘리브레이션
reset-yaw = Yaw 정렬
reset-error-mounting-need_full_reset = 장착 초기화 전에 전체 초기화가 필요합니다
reset-error-yaw-need_full_reset = 수평 회전(Yaw) 초기화 전에 전체 초기화가 필요합니다
reset-error-need_positional_head = 스텝 장착 초기화에는 VR 헤드셋 또는 위치 추적 트래커가 필요합니다
reset-error-no_trackers = 사용 가능한 트래커가 없습니다
reset-error-no_feet_tracker = 할당되었거나 사용 가능한 발 트래커가 없습니다

## Navigation bar
navbar-home = 홈
navbar-devices = Devices
navbar-body_proportions = 신체 비율
navbar-trackers_assign = 트래커 위치
navbar-mounting = 착용 방향 정렬
navbar-onboarding = 설정 마법사
navbar-recordings = 기록 및 재생
navbar-settings = 설정
navbar-connect_trackers = 트래커 연결

## Biovision hierarchy recording
bvh-start_recording = BVH 기록
bvh-stop_recording = BVH 녹화 저장
bvh-recording = 기록중...
bvh-open_error = BVH 파일을 열 수 없습니다. 저장 경로와 쓰기 권한을 확인하세요.
bvh-save_title = BVH 녹화 저장

## Motion recording and playback
motion-title = 동작 기록
motion-record = 기록 시작
motion-open = 기록 열기
motion-recent = 최근 기록
motion-forget = 최근 기록 목록에서 { $name } 제거
motion-open-folder = 기록 파일이 있는 폴더 열기
motion-folder-error = 폴더를 열 수 없습니다.
motion-open-error = { $name } 파일을 열 수 없습니다.
motion-record-description = 트래커 데이터, 설정 변경 내역, 캘리브레이션 정보를 기록합니다.
motion-open-description =
    .dangofbt_rec 파일을 재생하고 각 조작 시점의 동작을 확인합니다.
motion-starting = 기록을 시작하는 중…
motion-recording = 기록 중 · { $time }
motion-saving = 기록을 저장하는 중…
motion-saved = 기록 저장 완료 · { $time }
motion-error = 기록 실패 · { $time }
motion-background = 다른 페이지로 이동해도 기록은 계속됩니다. 상단 표시줄에서 기록을 중지하고 저장할 수 있습니다.
motion-stop = 중지하고 저장
motion-hide = 트래킹으로 돌아가기
motion-review = 기록 확인
motion-info = 트래커 { $count }개 · { $build } · { $platform }
motion-back = 기록 닫기
motion-incomplete = 기록이 중단되었습니다. 복구된 구간만 재생할 수 있습니다.
motion-offline = 오프라인 재생
motion-comparison = 다른 빌드 또는 플랫폼에서 기록한 동작입니다. 동작을 비교할 때 약간의 차이가 있을 수 있습니다.
motion-timeline = 재생 위치
motion-prev = 이전 프레임
motion-next = 다음 프레임
motion-play = 재생
motion-pause = 일시 정지
motion-rewind = { $seconds }초 뒤로
motion-forward = { $seconds }초 앞으로
motion-speed = 재생 속도
motion-events = 이벤트
motion-inspect = 상세 정보
motion-excerpt = 구간 자르기
motion-no-events = 이 기록에는 이벤트가 없습니다.
motion-in = 시작점 설정
motion-out = 종료점 설정
motion-export = 클립을 다른 이름으로 저장…
motion-exported = 클립을 저장했습니다.

## Tracking pause
tracking-unpaused = 트래킹 일시 중지
tracking-paused = 트래킹 재개

## Widget: Developer settings
widget-developer_mode = 개발자 모드
widget-developer_mode-high_contrast = 고대비
widget-developer_mode-precise_rotation = 회전 자세히 보기
widget-developer_mode-fast_data_feed = 빠른 데이터 피드
widget-developer_mode-raw_slime_rotation = 원시 회전값 보기

## Widget: IMU Visualizer
widget-imu_visualizer = 회전
widget-imu_visualizer-preview = 미리보기
widget-imu_visualizer-hide = 숨기기
widget-imu_visualizer-rotation_raw = Raw
widget-imu_visualizer-rotation_preview = 미리보기
widget-imu_visualizer-acceleration = 가속도
widget-imu_visualizer-position = 위치
widget-imu_visualizer-continuous_calibration = 연속 캘리브레이션

## Tracker status
tracker-status-none = 알 수 없음
tracker-status-busy = 바쁨
tracker-status-error = 오류
tracker-status-disconnected = 연결되지 않음
tracker-status-occluded = 사용할 수 없음
tracker-status-ok = 연결됨
tracker-status-timed_out = 시간 초과
tracker-status-sleeping = 절전 중

## Tracker status columns
tracker-table-column-name = 이름
tracker-table-column-type = 타입
tracker-table-column-battery = 배터리
tracker-table-column-ping = 핑
tracker-table-column-tps = TPS
tracker-table-column-temperature = 온도 °C
tracker-table-column-linear-acceleration = X/Y/Z 가속도
tracker-table-column-rotation = X/Y/Z 회전
tracker-table-column-position = X/Y/Z 위치
tracker-table-column-continuous_calibration = 연속 캘리브레이션
tracker-table-column-url = URL
tracker-table-column-pairing_id = 페어링 ID

## Tracker rotation
tracker-rotation-front = 앞쪽
tracker-rotation-front_left = 왼쪽 앞
tracker-rotation-front_right = 오른쪽 앞
tracker-rotation-left = 왼쪽
tracker-rotation-right = 오른쪽
tracker-rotation-back = 뒤쪽
tracker-rotation-back_left = 왼쪽 뒤
tracker-rotation-back_right = 오른쪽 뒤
tracker-rotation-custom = 사용자 지정
tracker-rotation-mounting_reset = (장착 초기화 방향 사용 중)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = 제조사
tracker-infos-display_name = 표시되는 이름
tracker-infos-custom_name = 사용자 정의 이름
tracker-infos-url = 트래커 URL
tracker-infos-hardware_identifier = 하드웨어 ID
tracker-infos-mac_address = MAC 주소
tracker-infos-imu = IMU 센서
tracker-infos-board_type = 메인보드
tracker-infos-network_version = 프로토콜 버전
tracker-infos-pairing_id = 페어링 ID
tracker-infos-magnetometer = 자력계
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] 비활성화됨
    [ENABLED] 활성화됨
    *[NOT_SUPPORTED] 지원되지 않음
    }
tracker-infos-packet_loss = 패킷 손실
tracker-infos-packets_lost = 손실된 패킷
tracker-infos-packets_received = 수신된 패킷

## Tracker settings
tracker-settings-back = 트래커 목록으로 돌아가기
tracker-settings-title = 트래커 설정
tracker-settings-assignment_section = 트래커 위치 지정
tracker-settings-assignment_section-description = 트래커가 위치한 신체 부위
tracker-settings-mounting_section = 착용 방향
tracker-settings-mounting_section-description = 트래커는 어디에 착용하나요?
tracker-settings-mounting_section-edit = 방향 수정
tracker-settings-use_mag = 이 트래커에서 자력계 활성화하기

# Multiline!
tracker-settings-use_mag-description = 지자기 센서 사용이 허용된 경우 이 트래커가 드리프트를 줄이기 위해 지자기 센서를 사용할까요? <b>이 옵션을 전환하는 동안 트래커의 전원을 끄지 마세요!</b>

    먼저 지자기 센서 사용을 허용해야 합니다. <magSetting>여기를 클릭하여 설정으로 이동</magSetting>하세요.
tracker-settings-use_mag-label = 자력계 활성화

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = 본 오프셋
tracker-settings-bone_offset_section-description = 이 트래커로부터의 본 오프셋(단위: 미터)입니다.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = 트래커 이름
tracker-settings-name_section-description = 귀여운 이름을 지어주세요! >_<
tracker-settings-name_section-placeholder = 나이트비스트의 왼쪽 다리
tracker-settings-name_section-label = 트래커 이름
tracker-settings-name_section-save_error = 트래커 이름을 저장할 수 없습니다.
tracker-settings-forget = 트래커 삭제
tracker-settings-forget-description = 트래커 연결을 해제하고 저장된 설정(신체 부위, 장착 방향, 이름)과 함께 { -app-name }에서 제거합니다. 트래커 전원이 켜져 있으면 홈 화면의 새 트래커 목록에 다시 나타나므로 언제든 다시 추가할 수 있습니다.
tracker-settings-forget-label = 트래커 삭제
tracker-settings-forget-modal-title = 이 트래커 등록을 해제할까요?
tracker-settings-forget-modal-cancel = 취소
tracker-settings-forget-modal-confirm = 트래커 등록 해제
tracker-settings-imu_graphs-title = 실시간 트래커 데이터
tracker-settings-imu_graphs-raw_accel = 원시 가속도
tracker-settings-imu_graphs-linear_accel = 선형 가속도
tracker-settings-imu_graphs-raw_rotation = 원시 회전
tracker-settings-imu_graphs-rotation = 회전
tracker-settings-imu_graphs-live-pause = 실시간 피드 일시 정지
tracker-settings-imu_graphs-live-resume = 실시간 피드 재개
tracker-settings-update-unavailable-v2 = 릴리스를 찾을 수 없습니다
tracker-settings-update-incompatible = 업데이트할 수 없습니다. 호환되지 않는 보드 또는 펌웨어 버전입니다
tracker-settings-update-low-battery = 업데이트할 수 없습니다. 배터리가 50% 미만입니다
tracker-settings-update-up_to_date = 최신 버전
tracker-settings-update-blocked = 업데이트를 사용할 수 없습니다. 다른 릴리스가 없습니다.
tracker-settings-update = 지금 업데이트
tracker-settings-update-title = 펌웨어 버전
tracker-settings-current-version = 현재 버전
tracker-settings-latest-version = 최신 버전
tracker-settings-build-date = 빌드 날짜
tracker-settings-bootloader = 부트로더
device-firmware-target = 대상 보드
device-firmware-size = 펌웨어 크기
device-firmware-ota = OTA 프로토콜
device-firmware-flash-base = 플래시 기준 주소
device-firmware-refresh = 펌웨어 정보 새로 고침
device-firmware-pending = 새로 고치는 중…
device-firmware-success = 정보를 새로 고쳤습니다
device-firmware-failed = 새로 고침 실패

## Dongle settings
dongle-infos-model = 모델
dongle-infos-hardware_revision = 하드웨어 리비전
dongle-status-connected = 연결됨
dongle-status-disconnected = 연결되지 않음
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = 트래커 목록으로 돌아가기
dongle-settings-title = 동글 설정
dongle-settings-name_section = 동글 이름
dongle-settings-name_section-description = 귀여운 별명을 지어 주세요 :3
dongle-settings-name_section-placeholder = Futura의 USB 동글
dongle-settings-update = 지금 업데이트
dongle-settings-update-title = 펌웨어 버전
dongle-settings-paired_trackers = 페어링된 트래커
dongle-settings-paired_trackers-empty = 이 동글에 아직 페어링된 트래커가 없습니다.
dongle-settings-pair = 트래커 페어링
dongle-settings-forget_tracker = 등록 해제
dongle-settings-forget_tracker_aria = { $name } 등록 해제
dongle-settings-telemetry-title = 실시간 텔레메트리
dongle-settings-telemetry-select_trackers = 트래커 선택
dongle-settings-telemetry-select_trackers-summary = 트래커 { $total }개 중 { $count }개
dongle-settings-telemetry-show_min_max = 최소/최대
dongle-settings-telemetry-chart_rssi = 신호 강도 (RSSI) · dBm
dongle-settings-telemetry-chart_loss = 패킷 손실률 · %
dongle-settings-telemetry-chart_gaps = 손실 간격 이벤트 · TPS 기준 패킷 간격
dongle-settings-telemetry-footnote = 손실 간격 이벤트는 트래커의 TPS 속도 대비 패킷 업데이트가 지연된 구간을 표시합니다. 색이 더 진하고 너비가 넓을수록 신호 끊김이 길었음을 나타냅니다.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = 실시간 피드 일시 정지
dongle-settings-telemetry-live-resume = 실시간 피드 재개

## Tracker part card info
tracker-part_card-unassigned = 할당되지 않음

## Body assignment menu
body_assignment_menu = 트래커가 어디에 있나요?
body_assignment_menu-description = 이 트래커를 할당할 위치를 선택하세요. 또는, 모든 트래커를 한 번에 설정할 수도 있어요.
body_assignment_menu-manage_trackers = 모든 트래커 설정

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>경고:</b> 목 트래커는 너무 세게 조정하면 위험해요.
    스트랩이 머리의 혈액 순환을 방해할 수 있어요!
tracker_selection_menu-neck_warning-done = 위험성을 이해했어요.
tracker_selection_menu-neck_warning-cancel = 취소

## Mounting menu
mounting_selection_menu = 트래커가 어디에 있나요?
mounting_selection_menu-close = 닫기

## Sidebar settings
settings-advanced_section = 고급 설정
settings-sidebar-profiles = 프로필
settings-profiles-settings = 설정 프로필
settings-profiles-settings-description = 트래커, 출력, 초기화, 단축키 및 기타 모든 설정 구성입니다. 전환 시 즉시 적용됩니다.
settings-profiles-user = 사용자 프로필
settings-profiles-user-description = 트래커를 착용하는 사용자의 키와 신체 비율입니다.
settings-profiles-new_settings = 새 프로필
settings-profiles-new_user = 새 프로필
settings-profiles-default_name = 프로필 { $n }
settings-profiles-start_from = 시작 기준
settings-profiles-start_from-defaults = 기본값
settings-profiles-start_from-copy = { $name }의 사본
settings-profiles-name = 프로필 이름
settings-profiles-create = 만들기
settings-profiles-save = 저장
settings-profiles-cancel = 취소
settings-profiles-rename = 이름 변경
settings-profiles-duplicate = 복제
settings-profiles-delete = 삭제
settings-profiles-delete-active = 이 프로필을 삭제하려면 다른 프로필을 먼저 선택하세요
settings-profiles-delete_action = 삭제
settings-profiles-delete_confirm = "{ $name }"을(를) 삭제할까요? 이 작업은 되돌릴 수 없습니다.
settings-profiles-copy_name = { $name } 사본
settings-profiles-error-invalid_kind = 프로필 유형이 지정되지 않았습니다.
settings-profiles-error-invalid_name = 이름에는 문자, 숫자, 공백, - 및 _만 사용할 수 있으며 최대 64자까지 입력할 수 있습니다.
settings-profiles-error-already_exists = 같은 이름의 프로필이 이미 존재합니다.
settings-profiles-error-not_found = 이 프로필은 더 이상 존재하지 않습니다.
settings-profiles-error-is_active = 선택된 프로필은 삭제할 수 없습니다. 다른 프로필을 먼저 선택하세요.
settings-sidebar-search = 설정 및 페이지 검색
settings-sidebar-search-empty = 검색 결과가 없습니다
settings-sidebar-search-hint = 검색어를 입력해 모든 설정과 페이지를 찾으세요
settings-sidebar-search-navigate = 이동
settings-sidebar-search-open = 열기
settings-sidebar-search-close = 닫기
settings-search-section-page = 페이지
settings-search-manual_proportions = 수동 신체 비율
settings-sidebar-general = 일반
settings-sidebar-outputs = 출력
settings-sidebar-routing = 본 라우팅
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = 초기화
settings-sidebar-continuous_calibration = 연속 캘리브레이션
settings-sidebar-tracking = 트래킹
settings-sidebar-trackers = 트래커
settings-sidebar-interface = 인터페이스
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = 모캡 및 VMC
settings-sidebar-utils = 유틸리티
settings-sidebar-serial = 시리얼 콘솔
settings-sidebar-logs = 로그
settings-sidebar-appearance = 모양
settings-sidebar-home = 홈 화면
settings-sidebar-checklist = 트래킹 체크리스트
settings-sidebar-behavior = 동작
settings-sidebar-firmware-tool = DIY 펌웨어 도구
settings-sidebar-vrc_warnings = VRChat 설정 경고
settings-sidebar-advanced = 고급

## Bone routing settings
settings-routing = 본 라우팅
settings-routing-description = 각 출력이 전송할 항목을 선택하세요.
    SteamVR/Monado, VRChat OSC 및 VMC에 각각 다른 신체 부위 조합을 전송할 수 있습니다.
settings-routing-mode = 라우팅 모드
settings-routing-automatic-label = 자동 라우팅
settings-routing-automatic-description = 중복 전송되지 않도록 각 본을 최적의 출력으로 보냅니다. 끄면 모든 본의 출력을 직접 선택할 수 있습니다.
settings-routing-bone = 본
settings-routing-cell-required = 이 출력에 필수 항목입니다
settings-routing-cell-unavailable = 이 플랫폼에서는 사용할 수 없는 출력입니다
settings-routing-cell-duplicate = 본이 여러 출력으로 라우팅되어 애플리케이션에 중복 트래커가 표시될 수 있습니다
settings-routing-duplicate-warning = { $bones }이(가) 여러 출력({ $outputs })으로 라우팅되어 애플리케이션에 중복 트래커가 표시될 수 있습니다.
settings-routing-outputs = 출력
settings-routing-bones = 본
settings-routing-bones-description = 자동 라우팅을 끄면 각 출력에 포함할 본을 직접 선택할 수 있습니다.
settings-routing-legend-sent = 전송됨
settings-routing-legend-not_sent = 지원됨 (전송 안 함)
settings-routing-legend-unsupported = 지원되지 않음
settings-routing-legend-editable = 전환 가능
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $accepts }개 중 { $routed }개 본 라우팅됨
settings-routing-output-badge-sending = 전송 중
settings-routing-output-sending-description = 연결되어 본 데이터를 수신하는 중입니다.
settings-routing-output-badge-stopped = 실행 중이 아님
settings-routing-output-stopped-description = SteamVR 또는 Monado 드라이버가 연결되지 않았습니다.
settings-routing-output-badge-idle = 대기 중
settings-routing-output-idle-description = 활성화되었지만 원격 엔드포인트를 찾지 못했습니다.
settings-routing-output-badge-off = 꺼짐
settings-routing-output-off-description = 해당 설정에서 비활성화되어 있습니다.
settings-routing-output-badge-empty = 라우팅된 본 없음
settings-routing-output-empty-description = 활성화되었지만 라우팅된 본이 없습니다.
settings-routing-output-badge-unavailable = 사용 불가
settings-routing-output-unavailable-description = 이 플랫폼에서는 사용할 수 없는 출력입니다.
settings-routing-group-spine = 척추 및 상체
settings-routing-group-legs = 다리
settings-routing-group-arms = 팔
settings-routing-group-fingers = 손가락
settings-routing-row-left_fingers = 왼손 손가락
settings-routing-row-right_fingers = 오른손 손가락
settings-routing-group-toes = 발가락
settings-routing-row-left_toes = 왼발 발가락
settings-routing-row-right_toes = 오른발 발가락
settings-routing-hands-warning = 호환 컨트롤러가 연결되어 있으면 { -app-name }에서 트래킹 중인 손가락 관절의 데이터를 제공합니다. 컨트롤러가 없으면 대신 가상 손을 사용합니다.
settings-routing-hands-question = 이 손을 SteamVR로 라우팅할까요?
settings-routing-hands-warning-cancel = 취소
settings-routing-hands-warning-done = 손 라우팅
settings-routing-skeletal_hands = 손가락을 트래킹하려면 해당 손을 SteamVR로 라우팅하세요. 호환 컨트롤러는 기존 조작 기능을 유지하고 트래킹되지 않는 관절의 데이터를 제공합니다.
settings-routing-legs-foot_merge_note = 가상 트래커 출력에서는 각 다리의 종아리(발목)와 발 트래커가 하나의 발 트래커로 통합되므로 착용한 수보다 적은 가상 트래커가 출력될 수 있습니다. VMC는 종아리와 발 본을 계속 따로 전송합니다.
settings-routing-virtual_hand_suppressed-note = 컨트롤러 트래킹 폴백 중에도 손가락 트래킹은 계속됩니다. 컨트롤러 없이 가상 손을 사용하려면 같은 손에 손목 IMU와 손가락 센서가 필요합니다.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = SteamVR 및 Monado에서 함께 사용하는 SlimeVR 드라이버 설정입니다.
settings-driver-output_group = 출력
settings-driver-data_group = 전송 데이터
settings-driver-enable = 활성화
settings-driver-enable-description = SlimeVR 드라이버를 통해 SteamVR 또는 Monado로 트래커 데이터를 주고받습니다. 이 옵션을 끄면 { -app-name }에 전혀 연결할 수 없습니다.
settings-driver-status-title = 상태
settings-driver-status-connection = 드라이버 연결
settings-driver-status-badge-connected = 연결됨
settings-driver-status-badge-waiting = 대기 중
settings-driver-status-badge-disabled = 꺼짐
settings-driver-status-badge-unavailable = 사용 불가
settings-driver-status-badge-not_sending = 전송 안 함
settings-driver-status-connection-connected = 드라이버가 연결되어 트래커 데이터를 수신하고 있습니다.
settings-driver-status-connection-input_only = 가상 트래커 출력은 꺼져 있으며 헤드셋과 컨트롤러 입력은 유지됩니다.
settings-driver-status-connection-no_trackers = 드라이버가 연결되었지만 전송 중인 가상 트래커가 없습니다.
settings-driver-status-connection-waiting = SlimeVR 드라이버를 통해 SteamVR 또는 Monado가 연결되기를 기다리는 중입니다.
settings-driver-status-connection-disabled = 꺼져 있으므로 연결할 수 없습니다.
settings-driver-status-connection-unavailable = 이 플랫폼에는 해당 출력이 없습니다.
settings-driver-status-trackers = 가상 트래커
settings-driver-status-trackers-count = 가상 트래커 { $count }개
settings-driver-status-trackers-off = SteamVR로의 트래커 출력이 꺼져 있습니다. 헤드셋과 컨트롤러 입력은 유지됩니다.
settings-driver-status-trackers-empty-auto = 자동으로 전송할 가상 트래커가 없습니다. 트래커 부위 할당과 본 라우팅을 확인하세요.
settings-driver-status-trackers-empty-manual = 현재 전송 중인 가상 트래커가 없습니다. 본 라우팅의 선택된 본과 손 추적 설정을 확인하세요.
settings-driver-foot_merge_note = 각 다리의 종아리(발목)와 발 트래커는 하나의 발 트래커로 통합되므로 SteamVR / Monado에 표시되는 트래커 수가 착용한 수보다 적을 수 있습니다.
settings-driver-bones = 전송할 본
settings-driver-bones-description = 이 출력에서 전송할 본은 본 라우팅에서 설정합니다.
settings-driver-bones-link = 본 라우팅 열기
settings-driver-velocity = 속도 데이터 전송
settings-driver-velocity-description = 드라이버에 선속도 및 각속도 데이터를 전송합니다. SteamVR/Monado 트래커 포즈 예측과 이 데이터를 필요로 하는 애플리케이션과의 호환성을 지원합니다.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = 컨트롤러 트래킹 폴백
settings-driver-controller_fallback-description = 광학 컨트롤러 트래킹이 끊기거나 벗어날 때 보정된 팔과 손 IMU 트래커로 SteamVR 컨트롤러를 구동합니다. 기본 제공되는 { -app-name } OpenVR 드라이버가 필요합니다.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = 컨트롤러 트래킹 폴백 활성화
settings-driver-controller_fallback-enable-description = 지원되는 각 손에 보정된 상완, 전완, 손 IMU 트래커와 6DoF 헤드셋이 필요합니다. 트래킹 중인 컨트롤러를 쥔 상태로 전체 리셋을 실행해 강체 오프셋을 페어링하세요.
settings-driver-controller_fallback-deadzone = 포즈 데드존
settings-driver-controller_fallback-deadzone-description = 폴백이 제어권을 넘겨받기 전까지 허용되는 IMU와 컨트롤러 위치 간의 거리 임계값입니다.
settings-driver-controller_fallback-interpolation = 부드러운 전환
settings-driver-controller_fallback-interpolation-description = 보간 범위 내에서 폴백으로 진입하거나 복귀할 때 컨트롤러의 위치와 회전을 부드럽게 블렌딩합니다.
settings-driver-controller_fallback-interpolation_range = 보간 범위
settings-driver-controller_fallback-interpolation_range-description = 전환 블렌딩이 적용되는 최대 거리입니다. 이보다 큰 급격한 변화는 즉시 전환됩니다.
steamvr-fingers-reconnect-left = 손가락 추적을 활성화하려면 왼쪽 컨트롤러의 전원을 껐다가 다시 켜세요.
steamvr-fingers-reconnect-right = 손가락 추적을 활성화하려면 오른쪽 컨트롤러의 전원을 껐다가 다시 켜세요.
steamvr-fingers-reconnect-both = 손가락 추적을 활성화하려면 양쪽 컨트롤러의 전원을 껐다가 다시 켜세요.
settings-driver-controller_fallback-left_hand = 왼쪽 컨트롤러
settings-driver-controller_fallback-right_hand = 오른쪽 컨트롤러
settings-driver-controller_fallback-virtual_hand_suppressed = 포즈 중복을 막기 위해 가상 손목 트래커를 일시 중지했습니다. 손가락 트래킹은 계속 사용할 수 있습니다.
settings-driver-controller_fallback-hook-peer_unsupported = 연결된 드라이버가 컨트롤러 트래킹 폴백 확장을 지원하지 않습니다. 기본 제공되는 { -app-name } OpenVR 드라이버로 전환하세요.
settings-driver-controller_fallback-hook-runtime_unsupported = 이 플랫폼 아키텍처에서는 컨트롤러 포즈 가로채기가 지원되지 않습니다.
settings-driver-controller_fallback-hook-install_failed = 이 SteamVR 세션에 컨트롤러 포즈 후크를 설치할 수 없습니다.
settings-driver-controller_fallback-state-unavailable = 사용 불가
settings-driver-controller_fallback-state-checking = 확인 중
settings-driver-controller_fallback-state-needs_full_reset = 전체 리셋 필요
settings-driver-controller_fallback-state-pairing = 페어링 중
settings-driver-controller_fallback-state-armed = 대기 중
settings-driver-controller_fallback-state-overriding = 폴백 활성
settings-driver-controller_fallback-state-recovering = 복귀 전환 중
settings-driver-controller_fallback-state-suspended = 일시 중단됨
settings-driver-controller_fallback-state_desc-unavailable = 이 손에는 폴백이 활성화되어 있지 않습니다.
settings-driver-controller_fallback-state_desc-checking = 대기 상태로 전환하기 전에 SteamVR과 컨트롤러 좌표계를 검증하고 있습니다.
settings-driver-controller_fallback-state_desc-needs_full_reset = 트래킹 중인 컨트롤러를 쥔 채로 전체 리셋을 실행해 오프셋을 페어링하세요.
settings-driver-controller_fallback-state_desc-pairing = 컨트롤러와 손 사이의 오프셋을 고정할 수 있도록 잠시 움직이지 말고 유지하세요.
settings-driver-controller_fallback-state_desc-armed = 광학 컨트롤러 트래킹을 모니터링 중이며, 끊기면 즉시 인계할 준비가 되었습니다.
settings-driver-controller_fallback-state_desc-overriding = 팔과 손 IMU 트래커로 컨트롤러 포즈를 구동하고 있습니다.
settings-driver-controller_fallback-state_desc-recovering = 네이티브 컨트롤러 트래킹으로 부드럽게 블렌딩하여 되돌리는 중입니다.
settings-driver-controller_fallback-state_desc-suspended = 트래킹이 일시 중지되었거나 IMU 데이터가 오래되어 일시 중단되었습니다.
settings-driver-controller_fallback-availability-missing_hand_imu = 이 손에 물리적 IMU 트래커를 할당하세요.
settings-driver-controller_fallback-availability-missing_arm_imu = 이쪽에 물리적 상완 및 전완 IMU 트래커를 할당하세요.
settings-driver-controller_fallback-availability-needs_imu_calibration = 먼저 전체 리셋을 완료해 팔과 손 IMU를 보정하세요.
settings-driver-controller_fallback-availability-source_unavailable = 하나 이상의 팔/손 IMU 트래커가 오프라인이거나 사용할 수 없습니다.
settings-driver-controller_fallback-availability-no_positional_head = 유효한 6DoF 헤드셋 위치 데이터를 기다리는 중입니다.
settings-driver-controller_fallback-availability-depends_on_controller = 팔 체인이 SteamVR 컨트롤러에 의존하고 있습니다. 피드백 루프를 피하려면 물리적 IMU를 할당하세요.
settings-driver-controller_fallback-availability-paused = 트래킹이 현재 일시 중지되어 있습니다.
settings-driver-controller_fallback-availability-reset_in_progress = 리셋이 진행 중입니다.
settings-driver-controller_fallback-reason-tracking_lost = 네이티브 컨트롤러 트래킹이 손실되어 IMU로 구동합니다.
settings-driver-controller_fallback-reason-stalled = 네이티브 컨트롤러 포즈 스트림이 멈춰 IMU로 구동합니다.
settings-driver-controller_fallback-reason-diverged = 컨트롤러 포즈가 데드존을 벗어나 IMU로 구동합니다.
settings-driver-controller_fallback-reason-awaiting_native_motion = 광학 트래킹 복구를 확인하려면 시야 내에서 컨트롤러를 살짝 움직이세요.
settings-driver-controller_fallback-reason-native_model_disagreement = 네이티브 컨트롤러가 부드럽게 움직이고 있으나 IMU 포즈와 일치하지 않습니다. 전체 리셋으로 다시 보정하세요.
settings-driver-controller_fallback-reason-transform_mismatch = 컨트롤러 좌표계 자체 검사가 SteamVR 원본 포즈와 일치하지 않아 안전을 위해 오버라이드가 비활성화되었습니다.
settings-driver-controller_fallback-reason-no_controller = 이 손에 연결된 SteamVR 컨트롤러가 감지되지 않았습니다.
settings-driver-controller_fallback-reason-space_unknown = SteamVR 스탠딩 플레이 공간 변환을 기다리는 중입니다.
settings-driver-controller_fallback-reason-source_stale = 팔/손 IMU 포즈 스트림이 오래되어 네이티브 트래킹으로 넘겼습니다.
settings-driver-controller_fallback-reason-budget_exhausted = 일시적 가림 보정 시간이 끝났습니다. 컨트롤러의 실시간 추적이 재개되기를 기다리는 중입니다.
settings-driver-controller_fallback-mode-two_imu_armed = 컨트롤러가 잠시 가려지면 위팔과 아래팔 IMU가 추적을 이어받을 수 있도록 모니터링 중입니다.
settings-driver-controller_fallback-mode-two_imu_overriding = 컨트롤러가 잠시 가려져 위팔과 아래팔 IMU로 추적 중입니다.

## Tracker mechanics
settings-general-mounting_method = 장착 방향 캘리브레이션 방식
settings-general-mounting_method-pose_only = 포즈 장착 방향 캘리브레이션에서만 사용됩니다.
settings-general-mounting_method-description = 트래커의 장착 방향을 캘리브레이션할 때 사용할 방식을 선택합니다.
settings-general-tracker_mechanics-filtering = 필터링
settings-general-tracker_mechanics-filtering-smoothing-strength = 스무딩 강도
settings-general-tracker_mechanics-filtering-smoothing-strength-description = 움직임을 부드럽게 보정합니다. 0으로 설정하면 비활성화됩니다.
settings-general-tracker_mechanics-filtering-prediction-strength = 예측 강도
settings-general-tracker_mechanics-filtering-prediction-strength-description = 지연 시간을 보정합니다. 0으로 설정하면 비활성화됩니다.
settings-general-fk_settings-reset_behaviour_group = 초기화 동작
settings-general-tracker_mechanics-yaw-reset-smooth-time = Yaw 정렬할 때 부드럽게 움직이는 시간 (비활성화: 0초)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = 요(Yaw) 초기화 시 트래커 회전을 부드럽게 전환합니다. 0초로 설정하면 비활성화됩니다.
settings-general-tracker_mechanics-save_mounting_reset = 자동 착용 방향 정렬 보정값 저장
settings-general-tracker_mechanics-save_mounting_reset-description = 트래커의 착용 방향 정렬 보정값을 저장합니다. 트래커들의 위치가 고정된
    모션 캡처 슈트 같은 것을 사용할 때 유용해요. <b>일반 사용자들에게는 권장되지 않아요!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = 누운 자세 자동 Yaw 정렬
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = 반듯하게 눕거나 옆으로 누웠을 때 머리와 뼈대 장축을 사용해 수평 방향을 자동으로 맞춥니다.
    옆으로 누워 정렬할 때는 다리를 곧게 펴고 턱을 수평으로 유지하세요.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = M 시리즈 칩이 탑재된 iPad에서는 설정 → 일반 → 드라이버에서 SlimeNRF를 켜세요.
hid-forward-title = 원격 수신기 연결
hid-forward-description = 네트워크를 통해 SlimeNRF USB 수신기를 수신하거나 전달합니다.
hid-forward-host = 수신
hid-forward-relay = 전달
hid-forward-host-help = 다른 기기에 연결된 수신기를 사용합니다. 수신 대기를 시작한 다음 두 기기를 페어링하세요.
hid-forward-relay-help = 이 기기의 USB 수신기를 신뢰하는 호스트로 전달합니다. 호스트는 수신기를 제어하고 펌웨어를 업데이트할 수 있습니다.
hid-forward-name = 기기 이름
hid-forward-port = UDP 포트
hid-forward-port-error = 1~65535 사이의 포트 번호를 입력하세요.
hid-forward-target = 호스트 주소 또는 페어링 링크
hid-forward-search = 호스트 찾기
hid-forward-searching = 네트워크에서 호스트를 찾는 중…
hid-forward-verify = 두 기기에 표시된 코드가 일치할 때만 페어링하세요.
hid-forward-match = 코드가 일치함
hid-forward-reject = 거부
hid-forward-wait = 상대 기기에서 확인 대기 중…
hid-forward-link-help = 수동으로 페어링하려면 이 주소를 입력하거나 일회용 링크를 비공개로 보내세요. 새 링크를 만들면 이전 링크가 만료됩니다.
hid-forward-copy = 페어링 링크 복사
hid-forward-cancel-link = 링크 취소
hid-forward-trusted = 신뢰하는 기기
hid-forward-forget = { $name } 기기를 삭제할까요?
hid-forward-remote = 원격
hid-forward-network = 네트워크 손실 { $loss }
hid-forward-radio = 무선 손실 { $loss }
hid-forward-jitter = 지터 { $time }
hid-forward-redundancy = 중복 전송 { $mode }
hid-forward-permission = 로컬 네트워크 액세스
hid-forward-permission-help = 네트워크에서 기기를 찾고 호스트에 연결하려면 액세스를 허용하세요.
hid-forward-allow = 액세스 허용
hid-forward-awake = 전달 중 화면 켜 두기
hid-forward-awake-help = 저지연 Wi-Fi는 화면이 켜져 있고 앱이 포그라운드에 있을 때만 작동합니다.
hid-forward-active = 사용 중인 트래커와 전달 중인 수신기 총 { $count }개
hid-forward-invalid-target = 올바른 호스트 주소와 포트 또는 페어링 링크를 입력하세요.
hid-forward-denied = 페어링이 거부되었거나 만료되었습니다. 두 기기에서 다시 시작하세요.
hid-forward-pin-changed = 호스트 식별 정보가 변경되었습니다. 저장된 정보를 삭제하기 전에 기기를 확인하세요.
hid-forward-interfaces = 사용 가능한 인터페이스
hid-forward-redundancy-mode = 모션 중복 전송
hid-forward-redundancy-mode-help = 자동 모드는 네트워크 손실이 감지될 때만 패킷 복제를 활성화합니다. 간섭이 심한 Wi-Fi나 테스트 시 고정 단계를 강제할 수 있습니다.
hid-forward-redundancy-auto = 자동
hid-forward-redundancy-off = 끔
hid-forward-redundancy-copy1 = Copy-1 강제
hid-forward-redundancy-copy2 = Copy-2 강제
hid-forward-battery = 백그라운드 배터리 사용
hid-forward-battery-restricted = 최적화됨
hid-forward-battery-unrestricted = 제한 없음
hid-forward-battery-restricted-help = 배터리 최적화가 켜져 있으면 화면이 꺼질 때 전달이 일시 중지되거나 끊길 수 있습니다. 화면이 꺼진 상태에서도 안정적으로 전달하려면 백그라운드 제한 없음을 허용하세요.
hid-forward-battery-unrestricted-help = 백그라운드 제한 없음이 활성화되었습니다. 일부 기기는 화면이 꺼진 동안 Wi-Fi 지연 시간이나 USB 전원을 여전히 제한할 수 있습니다.
hid-forward-battery-allow = 제한 없음 허용
hid-forward-service-inactive = Android 포그라운드 추적 서비스가 실행되고 있지 않습니다. 앱을 다시 열거나 시스템 설정에서 알림과 백그라운드 활동을 허용하세요.
settings-general-tracker_mechanics-magnetometer_group = 지자기 센서 · Wi-Fi 트래커
settings-general-tracker_mechanics-connection_group = 연결
settings-general-tracker_mechanics-use_mag_on_all_trackers = 자력계를 지원하는 모든 IMU 트래커에서 자력계 활성화
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = 호환되는 펌웨어가 설치된 모든 트래커에서 지자기 센서를 사용하여 자기장이 안정적인 환경에서 드리프트를 줄입니다.
    개별 트래커 설정에서 트래커별로 끌 수 있습니다. <b>이 옵션을 전환하는 동안에는 트래커 전원을 끄지 마세요!</b>
settings-general-tracker_mechanics-trackers_over_usb = USB 연결 트래커
settings-general-tracker_mechanics-trackers_over_usb-description = USB를 통해 HID 트래커 데이터를 수신할 수 있도록 합니다. 연결된 트래커에서 <b>HID 연결</b>이 활성화되어 있는지 확인하세요!
settings-general-tracker_mechanics-timeout_delay = 연결 시간 초과
settings-general-tracker_mechanics-timeout_delay-description = 연결이 끊긴 후 트래커를 '{ tracker-status-disconnected }' 상태로 표시하기까지의 대기 시간입니다.
settings-continuous_calibration-description = 각 6축 트래커가 정지 상태에서 자신의 요(Yaw) 드리프트를 보정합니다. 움직이는 동안에는 관절의 움직임과 몸통의 병진 이동을 이용합니다. 급회전이나 충격이 있을 때는 다리 보정을 일시 중지합니다. 지자기 센서나 광학 참조를 사용하는 트래커는 자체 방향을 유지합니다.
settings-continuous_calibration-enabled-label = 연속 캘리브레이션 활성화
settings-continuous_calibration-enabled-label-description = 모든 독립 6축 IMU 트래커의 요 드리프트 자동 보정을 켜거나 끕니다. 끄면 학습된 방향 보정값이 지워집니다.
settings-continuous_calibration-status_group = 상태
settings-continuous_calibration-status-correction = 보정
settings-continuous_calibration-status-position = 현재 감지된 자세
settings-continuous_calibration-position-unknown = 인식되지 않음
settings-continuous_calibration-position-standing = 서 있는 자세
settings-continuous_calibration-position-sitting = 앉아 있는 자세
settings-continuous_calibration-position-flat = 바닥에 있음
settings-continuous_calibration-position-kneeling = 무릎 꿇은 자세
settings-continuous_calibration-trackers-missing = 트래커가 없는 부위: { $parts }.
settings-continuous_calibration-status-badge-disabled = 꺼짐
settings-continuous_calibration-status-badge-correcting = 작동 중
settings-continuous_calibration-status-badge-not_correcting = 보정 안 함
settings-continuous_calibration-status-text-disabled = 연속 캘리브레이션을 활성화하면 6축 IMU의 요 드리프트를 자동으로 보정합니다.
settings-continuous_calibration-status-text-correcting = 움직임으로 인해 드리프트를 측정하기 어려울 때는 마지막 보정값을 유지합니다.
settings-continuous_calibration-trackers_group = 활성 트래커
settings-continuous_calibration-tracker-tracking = 추적 중
settings-continuous_calibration-tracker-bypass-mag = 지자기 센서
settings-continuous_calibration-tracker-bypass-ref = 광학 참조
settings-continuous_calibration-tracker-none = 할당된 트래커가 아직 연결되지 않았습니다.
settings-continuous_calibration-tracker-sigma = 불확도 ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = 착용 편차 ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = 이 자세에서는 움직이는 트래커가 보정되지 않습니다.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = 준비됨
settings-continuous_calibration-status-badge-pose-not_recorded = 기록 안 됨
settings-continuous_calibration-status-badge-pose-disabled = 꺼짐
settings-continuous_calibration-status-badge-pose-unknown = 인식되지 않음
settings-continuous_calibration-status-pose-ready = 이 자세로 움직이는 트래커를 보정할 수 있습니다.
settings-continuous_calibration-status-pose-not_recorded = 이 자세에서 움직이는 트래커를 보정할 수 있도록 먼저 포즈를 기록하세요.
settings-continuous_calibration-status-pose-disabled = 이 자세가 꺼져 있어 해당 자세에서는 움직이는 트래커가 보정되지 않습니다.
settings-continuous_calibration-status-pose-unknown = 현재 자세가 기록된 포즈와 일치하지 않아 움직이는 트래커가 보정되지 않습니다.
settings-continuous_calibration-status-largest_correction = 최대 보정량
settings-continuous_calibration-status-largest_correction-part = { $part } (마지막 초기화 이후).
settings-continuous_calibration-status-largest_correction-none = 마지막 초기화 이후 보정된 트래커가 없습니다.
settings-continuous_calibration-status-largest_correction-off = 연속 캘리브레이션이 꺼져 있는 동안에는 보정되지 않습니다.
settings-continuous_calibration-poses_group = 편안한 포즈
settings-continuous_calibration-poses_group-description = 정렬 유지는 플레이 시 취하는 각 자세에서 다리가 어떻게 놓이는지 알아야 합니다. 자주 사용하는 포즈를 기록하세요. 다리와 상체만 사용되므로 팔과 손은 편한 위치에 두어도 됩니다.
settings-continuous_calibration-pose-standing = 서기
settings-continuous_calibration-pose-standing-description = 다리를 평소 자연스러운 간격으로 두고 편하게 서세요.
settings-continuous_calibration-pose-sitting = 의자에 앉기
settings-continuous_calibration-pose-sitting-description = 발이 바닥에 닿도록 의자에 편하게 앉으세요.
settings-continuous_calibration-pose-flat = 바닥에 앉기 또는 똑바로 눕기
settings-continuous_calibration-pose-flat-description = 다리를 앞으로 뻗고 바닥에 편하게 앉으세요.
settings-continuous_calibration-badge-recorded = 기록됨
settings-continuous_calibration-badge-not_recorded = 기록 안 됨
settings-continuous_calibration-badge-default = 기본값
settings-continuous_calibration-record = 기록
settings-continuous_calibration-record_again = 다시 기록
settings-continuous_calibration-toggle-record_first = 이 포즈를 먼저 기록하세요
settings-continuous_calibration-debug-label = 디버깅
settings-continuous_calibration-debug-description = 연속 캘리브레이션 관련 문제를 제보할 때 설정 정보를 함께 첨부해 주세요.
settings-continuous_calibration-debug-copy-label = 설정을 클립보드에 복사
settings-continuous_calibration-debug-copy-short = 복사

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = 취소
settings-continuous_calibration-recorder-step-trackers = 트래커
settings-continuous_calibration-recorder-step-full_reset = 전체 초기화
settings-continuous_calibration-recorder-step-mounting = 장착 방향 캘리브레이션
settings-continuous_calibration-recorder-step-feet_mounting = 발 캘리브레이션
settings-continuous_calibration-recorder-step-record = 포즈 기록
settings-continuous_calibration-recorder-trackers-intro = 정렬 유지를 사용하려면 가슴, 허리 또는 골반 트래커 1개와 양쪽 허벅지 및 양쪽 발목 트래커가 필요합니다.
settings-continuous_calibration-recorder-trackers-assign = 트래커 할당
settings-continuous_calibration-recorder-full_reset-intro = 포즈는 캘리브레이션된 트래커를 기준으로 측정되므로 먼저 트래커 전체 초기화를 실행해야 합니다.
settings-continuous_calibration-recorder-mounting-intro = 다리 방향은 트래커의 장착 방향을 기준으로 측정되므로 먼저 장착 방향 캘리브레이션이 필요합니다.
settings-continuous_calibration-recorder-feet_mounting-intro = 발 각도는 발 트래커의 장착 방향을 기준으로 측정되며, 발은 별도의 캘리브레이션이 필요합니다.
settings-continuous_calibration-recorder-arms = 팔과 손은 편한 위치에 두어도 됩니다.
settings-continuous_calibration-recorder-record-step-0 = 1. "시작"을 누른 다음 해당 자세를 취하세요.
settings-continuous_calibration-recorder-record-step-1 = 2. 가만히 계세요. 모든 트래커가 정지하면 포즈가 자동으로 저장됩니다.
settings-continuous_calibration-recorder-start = 시작
settings-continuous_calibration-recorder-start_over = 처음부터 다시
settings-continuous_calibration-recorder-try_again = 다시 시도
settings-continuous_calibration-recorder-redo_preparation = 준비 다시 하기
settings-continuous_calibration-recorder-live-hold = 자세를 유지하고 트래커를 움직이지 마세요.
settings-continuous_calibration-recorder-live-wrong_pose = 잘못된 자세입니다.
settings-continuous_calibration-recorder-live-detected = 감지됨: { $position }.
settings-continuous_calibration-recorder-live-not_still = 일부 트래커가 정지 상태를 유지하지 않았습니다.
settings-continuous_calibration-recorder-live-missing = 일부 트래커가 감지되지 않습니다.
settings-continuous_calibration-recorder-live-not_calibrated = 먼저 트래커를 초기화해야 합니다.
settings-continuous_calibration-recorder-part-upper_body = 상체
settings-continuous_calibration-recorder-state-still = 정지
settings-continuous_calibration-recorder-state-moving = 움직이는 중

## Keybinds Page
settings-keybinds-description = 다양한 단축키의 키 바인딩을 변경합니다
keybind_config-keybind_name = 단축키
keybind_config-keybind_value = 키 조합
keybind_config-keybind_delay = 지연 시간 (초)
settings-keybinds_full-reset = 전체 초기화
settings-keybinds_yaw-reset = 요(Yaw) 초기화
settings-keybinds_mounting-reset = 장착 방향 초기화
settings-keybinds_feet-mounting-reset = 발 장착 방향 초기화
settings-keybinds_pause-tracking = 트래킹 일시정지
settings-keybinds_reset-all-button = 모든 설정 초기화
settings-keybinds-system-managed-description = 데스크톱 환경에서 전역 단축키를 직접 관리하므로 시스템 설정에서 변경해야 합니다.
settings-keybinds-open-system-settings-button = 시스템 설정 열기
settings-keybinds-system-managed-hint = 시스템 설정에서 지정
settings-keybinds-unsupported-description = 이 플랫폼에서는 전역 단축키가 지원되지 않습니다.
settings-sidebar-keybinds = 단축키
settings-keybinds-recorder-modal-title = 단축키 지정:
settings-keybinds-recorder-modal-unbind-button = 할당 해제
settings-keybinds-recorder-modal-done-button = 완료
settings-keybinds-recorder-modal-cancel-button = 취소
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = '{ $name }'에서 이미 사용 중입니다
settings-keybinds-click-to-record = 클릭하여 단축키 입력
settings-keybinds-change-shortcut = 클릭하여 단축키 변경
settings-keybinds-reset-single = 단축키를 기본값으로 초기화
settings-reset-single = 이 설정을 기본값으로 초기화
settings-keybinds-recorder-hint-recording = 원하는 키를 누른 상태에서 떼세요
settings-keybinds-error-unsupported-key = 이 키는 단축키에 사용할 수 없습니다
settings-keybinds-error-add-modifier = 해당 키와 함께 Ctrl, Alt 또는 Super 키를 누르세요

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = 플로어 클립

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = 스케이팅 보정
settings-general-fk_settings-leg_tweak-toe_snap = 토 스냅
settings-general-fk_settings-leg_tweak-foot_plant = 풋 플랜트
settings-general-fk_settings-leg_tweak-skating_correction-amount = 스케이팅 보정 강도
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = 값이 높을수록 보정이 강하게 적용되지만, 특정 동작에서 정확도가 떨어질 수 있습니다.
settings-general-fk_settings-leg_tweak-skating_correction-description = 발이 미끄러지는 현상을 보정하지만, 특정 동작에서 정확도가 떨어질 수 있습니다.
settings-general-fk_settings-leg_tweak-floor_clip-description = 발이 바닥을 뚫고 내려갈 때 위로 올려 바닥 관통을 방지합니다.
settings-general-fk_settings-leg_tweak-toe_snap-description = 발 트래커를 사용하지 않을 때 발끝으로 서면 발의 회전을 추정합니다.
settings-general-fk_settings-leg_tweak-foot_plant-description = 발 트래커를 사용하지 않을 때 발이 바닥에 닿으면 지면과 수평을 유지합니다.
settings-general-fk_settings-leg_fk = 발 트래킹
settings-general-fk_settings-knee_separation = 무릎 벌림 각도
settings-general-fk_settings-knee_separation-description = 양수는 양쪽 무릎을 벌리고 음수는 모읍니다. 각도는 양쪽 허벅지에 각각 적용됩니다.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = 발 장착 방향 강제 캘리브레이션
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = 신체 장착 방향 캘리브레이션 시 발 장착 방향 캘리브레이션도 함께 강제로 수행합니다.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = 자세 착용 정렬 시 발 외회전 각도
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = 자세 착용 방향 정렬 중 가정하는 발끝 바깥쪽 회전 각도입니다. 기본값은 0도입니다.
settings-general-fk_settings-constraints_group = 제약 조건
settings-general-fk_settings-enforce_joint_constraints = 골격 가동 범위 제한
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = 관절의 회전 각도를 제한합니다
settings-general-fk_settings-position_group = 위치 트래킹
settings-general-fk_settings-ik = 위치 데이터
settings-general-fk_settings-ik-use_position-description = 위치 데이터를 제공하는 트래커의 위치 정보를 IK에 사용합니다. 이 기능을 켜면 전체 초기화를 실행하고 게임 내에서도 다시 캘리브레이션하세요.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = HMD 자세 초기화
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = 전체 초기화 시 VR 헤드셋의 수직 회전도 함께 초기화합니다. 버튜빙(VTubing)이나 모션 캡처를 위해 이마에 착용할 때 유용합니다. 일반 VR 사용 시에는 켜지 마세요.
settings-general-fk_settings-arms_mounting_reset_mode = 팔 장착 방향 초기화 모드
settings-general-fk_settings-arms_mounting_reset_mode-description = 장착 방향 초기화 시 기준이 되는 팔 자세를 변경합니다.
settings-general-fk_settings-arms_mounting_reset_mode-back = 뒤로
settings-general-fk_settings-arms_mounting_reset_mode-back-description = 상완은 뒤로, 하완은 앞으로 향하는 자세를 기준으로 합니다. VR 사용 시 권장됩니다.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T 포즈
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = 양팔을 옆으로 나란히 벌린 자세를 기준으로 합니다.
settings-general-fk_settings-arms_mounting_reset_mode-forward = 앞으로
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = 양팔을 앞으로 나란히 뻗은 자세를 기준으로 합니다. 버튜빙(VTubing)에 권장됩니다.
settings-general-fk_settings-skeleton_settings-ratios = 골격 비율
settings-general-fk_settings-skeleton_settings-ratios-description = 스켈레톤의 동작 방식을 세부 조정합니다. 이 설정을 변경한 후에는 신체 비율(본 길이)을 다시 조정해야 할 수 있습니다.
settings-general-fk_settings-skeleton_settings-spine_curvature = 척추 굽힘 정도
settings-general-fk_settings-skeleton_settings-spine_curvature-description = 몸을 숙일 때 척추가 곧게 유지되지 않고 얼마나 굽어지는지 조절합니다. 값이 낮으면 뻣뻣하고 곧은 움직임이, 높으면 유연한 움직임이 됩니다.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = 상단에서 하단 기준으로 누락된 척추 트래커 추정
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = 척추 트래커가 없을 때 상단 트래커 대신 하단 트래커에 얼마나 의존하여 추정할지 설정합니다. 값을 낮추면 골반의 독립적인 움직임이 커지고, 높이면 누워 있을 때의 안정성이 높아집니다.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = 종아리 회전에 맞춰 허벅지 비틀림 보간
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = 허벅지의 회전이 종아리를 얼마나 따라갈지 설정합니다. 모션 캡처에는 낮은 값을, VR에는 높은 값을 권장합니다.
settings-general-fk_settings-knee_alignment = 정강이 정렬 보정
settings-general-fk_settings-knee_alignment-description = 서 있는 자세와 무릎을 90° 굽힌 자세에 대해 외반슬(X다리) 또는 내반슬(O다리) 정강이 기울기를 각각 보정합니다. 양수는 발목을 바깥쪽으로, 음수는 안쪽으로 기울입니다.
settings-general-fk_settings-knee_alignment-standing_left = 왼쪽 정강이(서 있을 때)
settings-general-fk_settings-knee_alignment-standing_left-description = 똑바로 서 있을 때 왼쪽 정강이의 바깥쪽(+) 또는 안쪽(-) 기울기 보정값입니다.
settings-general-fk_settings-knee_alignment-standing_right = 오른쪽 정강이(서 있을 때)
settings-general-fk_settings-knee_alignment-standing_right-description = 똑바로 서 있을 때 오른쪽 정강이의 바깥쪽(+) 또는 안쪽(-) 기울기 보정값입니다.
settings-general-fk_settings-knee_alignment-bent_left = 왼쪽 정강이(90° 굽힘)
settings-general-fk_settings-knee_alignment-bent_left-description = 앉아 있을 때처럼 무릎을 90° 굽혔을 때 왼쪽 정강이의 바깥쪽(+) 또는 안쪽(-) 기울기입니다.
settings-general-fk_settings-knee_alignment-bent_right = 오른쪽 정강이(90° 굽힘)
settings-general-fk_settings-knee_alignment-bent_right-description = 앉아 있을 때처럼 무릎을 90° 굽혔을 때 오른쪽 정강이의 바깥쪽(+) 또는 안쪽(-) 기울기입니다.
settings-general-fk_settings-self_localization-title = Mocap 모드
settings-general-fk_settings-self_localization-description = 머리 위치를 알 수 없을 때 몸의 이동량을 추정합니다. 측정된 머리 위치가 있으면 우선 사용합니다. 이 모드를 꺼도 BVH와 VMC를 사용할 수 있습니다.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = 트래커 동작
settings-general-gesture_control-description = 트래커를 탭하면 쉽게 트래커를 정렬할 수 있어요. 몸통에서 가장 높은 트래커는 Yaw 정렬에 사용되고 왼쪽 다리에서 가장 높은 트래커는 전체 정렬에 사용되며, 오른쪽 다리에서 가장 높은 트래커는 착용 방향 정렬에 사용돼요. 탭할 때의 간격은 0.6초 이내여야 해요.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    *[other] { $amount } 탭
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers = { $amount } 트래커
settings-general-gesture_control-BUTTON = 버튼
settings-general-gesture_control-TAP = 탭
settings-general-gesture_control-BOTH = 모두 사용
settings-general-gesture_control-column-action = 동작
settings-general-gesture_control-column-tracker = 트래커
settings-general-gesture_control-column-method = 방식
settings-general-gesture_control-column-taps = 탭 횟수
settings-general-gesture_control-column-delay = 지연 시간
settings-general-gesture_control-yawReset-name = 요(Yaw) 초기화
settings-general-gesture_control-fullReset-name = 전체 초기화
settings-general-gesture_control-mountingReset-name = 장착 방향 캘리브레이션

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = 임계값을 초과한 탭 트래커 수
settings-general-gesture_control-numberTrackersOverThreshold-description = 탭 감지가 잘 작동하지 않으면 이 값을 높이세요. 오작동을 방지하려면 작동에 필요한 수준 이상으로 높이지 마세요.

## Appearance settings
settings-interface-appearance = 모양
settings-interface-appearance-text_group = 텍스트
settings-interface-appearance-language_group = 언어
settings-utils-advanced-developer_group = 개발자
settings-general-interface-dev_mode = 개발자 모드
settings-general-interface-dev_mode-description = 이 모드는 더 많은 데이터가 필요하거나 고급 수준에서 연결된 트래커와 상호 작용하는 경우에 유용할 수 있어요.
settings-general-interface-theme = 컬러 테마
settings-general-interface-theme-description = 전체 인터페이스에 사용되는 색상 테마입니다.
settings-general-interface-lang = 언어 선택
settings-general-interface-lang-description = 사용하고 싶은 기본 언어를 선택하세요.
settings-general-interface-lang-placeholder = 사용할 언어를 선택하세요

# Keep the font name untranslated
settings-interface-appearance-font = GUI 글꼴
settings-interface-appearance-font-description = 이렇게 하면 인터페이스에서 사용하는 글꼴이 변경돼요.
settings-interface-appearance-font-placeholder = 기본 글꼴
settings-interface-appearance-font-os_font = OS 글꼴
settings-interface-appearance-font-dangofbt_font = 기본 글꼴
settings-interface-appearance-font_size = 글꼴 크기 조정
settings-interface-appearance-font_size-description = 변경하면 이 설정 패널을 제외하고 모든 인터페이스의 글꼴 크기가 달라져요.

## Notification settings
settings-general-interface-feedback_sound = 피드백 사운드
settings-general-interface-feedback_sound-description = 이 옵션을 켜면 트래커를 정렬할 때 효과음을 재생해요
settings-general-interface-feedback_sound-volume = 피드백 사운드 음량
settings-general-interface-feedback_sound-volume-description = 초기화 알림음의 음량입니다.
settings-general-interface-connected_trackers_warning = 작동 중인 트래커 경고
settings-general-interface-connected_trackers_warning-description = 이 옵션은 트래커가 연결되어 있는 채로 { -app-name }을 종료하려고 할 때 팝업을 표시합니다. 그렇게 하면 실수로 트래커를 끄지 않아 배터리가 방전되는 일을 예방할 수 있어요.

## Behavior settings
settings-interface-behavior = 동작
settings-interface-notifications = 알림
settings-interface-behavior-desktop_group = 데스크톱
settings-interface-behavior-input_group = 입력
settings-interface-behavior-privacy_group = 개인정보 보호
settings-general-interface-use_tray = 작업 표시줄로 최소화
settings-general-interface-use_tray-description = { -app-name } 서버를 닫지 않고 창만 닫을 수 있게 하여 사용 시 항상 GUI를 띄워 놓을 필요가 없게 해요.
settings-general-interface-discord_presence = Discord에서 활동 공유
settings-general-interface-discord_presence-description = Discord 활동 상태에 { -app-name }을 사용 중이라는 것과 사용 중인 트래커의 개수를 같이 표시합니다.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] { -app-name } 사용 중
    *[other] 트래커 { $amount }개 사용 중
    }
settings-interface-behavior-error_tracking = Sentry.io 를 통한 오류 수집
settings-interface-behavior-error_tracking-label = 개발자에게 오류 보내기
settings-interface-behavior-error_tracking-summary = 버그를 찾아 수정할 수 있도록 오류 보고서 및 진단 데이터를 공유합니다.
settings-interface-behavior-error_tracking-unconfigured = 오류 보고 대상이 설정되지 않아 SlimeVR이나 외부 서버로 오류 보고서가 전송되지 않습니다.
settings-interface-behavior-error_tracking-no_personal_data = <b>IP 주소나 무선 네트워크 자격 증명과 같은 개인정보는 수집하지 않습니다.</b> { -app-name }은(는) 사용자의 개인정보를 소중히 여깁니다!
settings-interface-behavior-error_tracking-collects = 최상의 사용자 경험을 제공하기 위해 다음 정보를 수집합니다:
settings-interface-behavior-error_tracking-collects-errors = 오류 보고서 및 성능 지표
settings-interface-behavior-error_tracking-collects-system = 운영체제 및 트래커 하드웨어 정보
settings-interface-behavior-error_tracking-collects-recordings = { -app-name } 인터페이스 화면 녹화 (텍스트 입력란은 가려짐)
settings-interface-behavior-error_tracking-collects-usage = 사용한 기능 목록
settings-interface-behavior-error_tracking-collects-proportions = 자동 신체 비율 측정 기능 개선을 위한 신체 비율 데이터
settings-interface-behavior-error_tracking-footer = 이 데이터는 사용자의 신원이 아닌 무작위 ID에 연결되며, { -app-name }의 버그와 문제를 감지하는 데 사용됩니다. 데이터는 Sentry.io를 통해 수집됩니다.
settings-interface-behavior-error_tracking-details = 수집 항목 안내
settings-interface-behavior-bvh_directory = BVH 녹화 저장 폴더
settings-interface-behavior-bvh_directory-description = 매번 파일을 선택하려면 비워 두세요. 변경 사항은 다음 녹화부터 적용됩니다.
settings-interface-behavior-bvh_directory-label = BVH 녹화 저장 폴더
settings-interface-behavior-bvh_directory-browse = 폴더 선택…
settings-interface-behavior-bvh_directory-clear = 지우기
settings-interface-behavior-bvh_directory-placeholder = 매번 저장 위치 묻기
settings-interface-behavior-skeleton_mesh = 스켈레톤 미리보기 스타일
settings-interface-behavior-skeleton_mesh-description = 신체 미리보기를 단순한 선 대신 입체적인 3D 도형으로 그립니다. 저사양 PC에서는 이 옵션을 끄세요.
settings-interface-behavior-skeleton_mesh-label = 3D 도형 사용
settings-interface-behavior-skeleton_mesh-lines = 선
settings-interface-behavior-skeleton_mesh-mesh = 3D 도형
settings-interface-behavior-controller_nav = 게임 컨트롤러 탐색
settings-interface-behavior-controller_nav-description = 컨트롤러가 연결된 상태에서 게임 컨트롤러로 인터페이스 포커스를 이동합니다. 방향 패드 또는 왼쪽 스틱으로 항목 간 이동, A 버튼으로 선택, B 버튼으로 뒤로 가기를 할 수 있습니다. Ctrl 또는 Alt 키를 누른 상태에서 방향키를 눌러도 동일하게 이동할 수 있습니다.

## Serial settings
settings-serial = 시리얼 콘솔

# This cares about multilines
settings-serial-description = 이 라이브 피드에서 시리얼 디바이스와 통신할 수 있어요.
    펌웨어가 제대로 작동하는지 알아야 할 때 유용할 거예요.
settings-serial-connection_lost = 시리얼 연결이 끊어졌습니다. 다시 연결하는 중...
settings-serial-busy = 펌웨어 업데이트에서 포트를 사용 중입니다. 완료 후 콘솔이 다시 시작됩니다
settings-serial-opening = 시리얼 포트를 여는 중...
settings-serial-open_failed = 시리얼 포트를 열 수 없습니다. 다른 프로그램이 사용 중이지 않은지, 접근 권한이 있는지 확인하세요.
settings-serial-no_port = 선택된 시리얼 장치가 없습니다
settings-serial-reboot = 재부팅
settings-serial-factory_reset = 공장 초기화

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>주의:</b> 트래커의 모든 설정이 초기화돼요.
    계속하면 Wi-Fi와 캘리브레이션 정보도 <b>모두 삭제됩니다!</b>
settings-serial-factory_reset-warning-ok = 네! 알고 있어요.
settings-serial-factory_reset-warning-cancel = 취소
settings-serial-serial_select = 시리얼 포트 선택
settings-serial-get_wifi_scan = WiFi 검색
settings-serial-enter_pairing = 페어링 모드 진입
settings-serial-exit_pairing = 페어링 모드 종료
settings-serial-calibrate = 캘리브레이션
settings-serial-six_side_calibrate = 6면 캘리브레이션
settings-serial-dfu = DFU 모드 진입
settings-serial-meow = 야옹!
settings-serial-save_logs = 파일에 저장
settings-serial-send_command = 전송
settings-serial-send_command-placeholder = 명령어 입력...
settings-serial-history = Command history
settings-serial-disconnect = 연결 해제
settings-serial-connect = 연결
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>경고:</b> 시리얼 명령어를 실행하면 데이터가 손실되거나 트래커가 작동 불능 상태가 될 수 있습니다.
settings-serial-send_command-warning-ok = 네! 알고 있어요.
settings-serial-send_command-warning-cancel = 취소
settings-serial-search = 출력 검색
settings-serial-commands = 명령어
settings-serial-module = 모듈
settings-serial-module-all = 모든 모듈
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
settings-logs = 로그
settings-logs-description = 실시간으로 로그를 확인합니다. 도움을 요청할 때는 로그를 내보낸 후 .zip 파일을 메시지에 첨부해 주세요.
settings-logs-tab-live = 실시간
settings-logs-tab-files = 파일 ({ $count })
settings-logs-copy = 표시된 줄 복사
settings-logs-export_all = 모든 로그 내보내기 (.zip)
settings-logs-export-title = 로그 내보내기
settings-logs-export-all = 모든 로그 파일 (.zip)
settings-logs-export-all-description = 버그 제보용 전체 로그 파일
settings-logs-export-source = { $source } 파일만 (.zip)
settings-logs-export-selected = 선택한 파일 { $count }개 내보내기 (.zip)
settings-logs-sources = 소스
settings-logs-module = 모듈
settings-logs-module-all = 모든 모듈
settings-logs-source-all = 전체
settings-logs-source-dangofbt_server = 서버
settings-logs-source-gui = GUI
settings-logs-source-openvr_driver = OpenVR 드라이버
settings-logs-source-bindings_provider = SteamVR 단축키
settings-logs-level = 레벨
settings-logs-level-debug = 디버그
settings-logs-level-info = 정보
settings-logs-level-warn = 경고
settings-logs-level-error = 오류
settings-logs-logger = 로거
settings-logs-logger-all = 전체
settings-logs-search = 메시지 검색
settings-logs-filters = 필터
settings-logs-details-show = 세부 정보 표시
settings-logs-details-hide = 세부 정보 숨기기
settings-logs-new_lines = 새 줄 { $count }개
settings-logs-status-live = 실시간
settings-logs-status-paused = 일시정지됨
settings-logs-status-file = 파일
settings-logs-lines = 총 { $total }줄
settings-logs-lines-filtered = 총 { $total }줄 중 { $shown }줄
settings-logs-pause = 일시정지
settings-logs-resume = 재개
settings-logs-clear = 화면 지우기
settings-logs-open_folder = 로그 폴더 열기
settings-logs-back = 파일 목록으로 돌아가기
settings-logs-viewing = { $name } 보는 중
settings-logs-files-empty = 아직 로그 파일이 없습니다.
settings-logs-files-current = 현재
settings-logs-files-part = 파트 { $part }
settings-logs-files-count = 파일 { $count }개
settings-logs-files-view = 보기
settings-logs-files-save = 저장
settings-logs-order-oldest_first = 오래된 순
settings-logs-order-newest_first = 최신 순
settings-logs-jump_latest = 최신으로 이동

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = VRChat 액션 메뉴에서 'OSC > 활성화됨'을 켜세요. SteamVR로 트래킹할 때도 아바타 정보를 받을 수 있습니다.
settings-osc-vrchat-output_group = 출력
settings-osc-vrchat-network_group = 네트워크
settings-osc-vrchat-enable = OSC 트래커
settings-osc-vrchat-enable-description = OSC를 통해 트래커의 위치와 방향을 VRChat에 전송합니다. 헤드셋에서 PC 없이 VRChat을 실행할 때 사용하세요.
settings-osc-vrchat-avatar = 아바타 정보 수신
settings-osc-vrchat-avatar-description = 헤드셋 높이와 양 손목 사이 거리는 아바타 골격이 아닌 트래킹 데이터로 계산합니다.
settings-osc-vrchat-avatar-id = 아바타 ID
settings-osc-vrchat-eye-height = 아바타 눈높이(크기 조정 후)
settings-osc-vrchat-headset-height = 헤드셋 높이(트래킹 공간)
settings-osc-vrchat-wrist-distance = 양 손목 사이 거리
settings-osc-vrchat-wrist-hint = VRChat의 '트래킹 및 IK' 설정에서 OSC를 통한 머리와 손목의 트래킹 데이터 공유를 허용하세요.
settings-osc-vrchat-waiting = 아직 받지 못함
settings-driver-tracker-output = SteamVR로 트래커 데이터 전송
settings-driver-tracker-output-description = 이 옵션을 꺼도 헤드셋과 컨트롤러의 입력은 계속 받습니다.
settings-routing-dual-title = 트래커 출력 두 개
settings-routing-dual-auto = 자동 라우팅에서는 SteamVR을 우선합니다. 수동 모드에서 두 연결로 같은 신체 부위의 데이터를 보내면 VRChat에 트래커가 중복으로 표시될 수 있습니다.
settings-routing-dual-overlap = 두 출력 모두 같은 신체 부위의 데이터를 보내도록 설정되어 있습니다. VRChat에 트래커가 두 세트로 표시될 수 있습니다.
settings-routing-only-driver = SteamVR만 사용
settings-routing-only-osc = OSC만 사용
settings-routing-keep-both = 두 출력 모두 유지
settings-osc-vrchat-network = 네트워크 포트
settings-osc-vrchat-network-port_in =
    .label = 들어오는 포트
    .placeholder = Port in (기본값: 9001)
settings-osc-vrchat-network-port_out =
    .label = 나가는 포트
    .placeholder = Port out (기본값: 9000)
settings-osc-vrchat-network-address = 네트워크 주소
settings-osc-vrchat-network-address-description-v1 = OSC 데이터를 보낼 주소, VRChat에서 사용하려면 그냥 두세요.
settings-osc-vrchat-network-address-placeholder = VRChat IP 주소

## VRChat OSC status
settings-osc-vrchat-status-title = 상태
settings-osc-vrchat-status-input = 입력
settings-osc-vrchat-status-tracking = 회전
settings-osc-vrchat-status-output = 출력
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = 수신 대기 안 함
settings-osc-vrchat-status-input-listening = 포트 {$port}에서 수신 대기 중
settings-osc-vrchat-status-input-last-data = 마지막 VRChat 데이터 수신: {$elapsed}.
settings-osc-vrchat-status-input-no-data = 아직 VRChat에서 수신된 데이터가 없습니다.
settings-osc-vrchat-status-tracking-received = 마지막 포즈 수신: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat이 연결되었지만 머리/손목 트래킹 데이터를 보내지 않고 있습니다. VRChat 설정에서 OSC 트래킹 데이터 옵션을 켜세요. <OscTrackingLink>활성화 방법 보기.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = VRChat 연결을 기다리는 중입니다.
settings-osc-vrchat-status-output-idle = 대상 없음
settings-osc-vrchat-status-output-waiting = 대상 {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = {$address}:{$port} ({$source})로 전송 중
settings-osc-vrchat-status-output-target = 대상 {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = 마지막 프레임 전송: {$elapsed}
settings-osc-vrchat-status-output-no-frame = 아직 전송된 프레임이 없습니다.
settings-osc-vrchat-status-source-manual = 수동
settings-osc-vrchat-status-source-auto = 자동 감지
settings-osc-vrchat-status-oscquery-disabled = OSCQuery 꺼짐
settings-osc-vrchat-status-oscquery-advertising = 포트 {$port}에서 브로드캐스트 중
settings-osc-vrchat-status-oscquery-searching = 아직 VRChat 클라이언트를 찾지 못했습니다.
settings-osc-vrchat-status-oscquery-manual = 수동으로 지정한 네트워크 설정을 사용 중입니다.
settings-osc-vrchat-status-oscquery-discovered-title = 발견된 VRChat 클라이언트:
settings-osc-vrchat-status-oscquery-switch = 전환
settings-osc-vrchat-status-oscquery-active = 사용 중
settings-osc-vrchat-status-network-mode = 네트워크 모드
settings-osc-vrchat-status-network-mode-auto = 자동
settings-osc-vrchat-status-network-mode-manual = 수동
settings-osc-vrchat-status-network-mode-manual_only = 네트워크 모드가 수동일 때만 사용됩니다.
settings-osc-vrchat-status-network-mode-description = 자동 모드는 OSCQuery를 통해 VRChat을 찾습니다. 수동 모드는 설정된 주소와 포트를 사용합니다.
settings-osc-vrchat-status-network-manual-description = 로컬 입력 포트와 VRChat OSC 대상을 수동으로 설정합니다.
settings-osc-vrchat-status-badge-idle = 유휴
settings-osc-vrchat-status-badge-listening = 수신 대기 중
settings-osc-vrchat-status-badge-ready = 준비됨
settings-osc-vrchat-status-badge-found = 발견됨
settings-osc-vrchat-status-badge-searching = 검색 중
settings-osc-vrchat-status-badge-disabled = 비활성화됨
settings-osc-vrchat-status-badge-error = 오류
settings-osc-vrchat-status-badge-received = 수신됨
settings-osc-vrchat-status-badge-not-sent = 전송 안 됨
settings-osc-vrchat-status-badge-unknown = 알 수 없음

## VMC OSC settings
settings-osc-vmc = 가상 모션 캡처 (VMC)
settings-osc-vmc-description = { -app-name }의 골격 데이터를 보내고 다른 앱에서 이 데이터를 수신하기 위해 VMC(Virtual Motion Capture) 프로토콜 설정을 변경합니다.
settings-mocap-position_group = 모캡 위치 추정
settings-mocap-bvh_group = BVH 녹화
settings-osc-vmc-output_group = VMC 스트리밍
settings-osc-vmc-network_group = 네트워크
settings-osc-vmc-enable = VMC 활성화
settings-osc-vmc-enable-description = 활성화해서 데이터 송수신
settings-osc-vmc-network = 네트워크 포트
settings-osc-vmc-network-description = VMC와 데이터를 송수신할 포트 설정
settings-osc-vmc-network-port_in =
    .label = 들어오는 포트
    .placeholder = 들어오는 포트 (기본: 39540)
settings-osc-vmc-network-port_out =
    .label = 나가는 포트
    .placeholder = 나가는 포트 (기본: 39539)
settings-osc-vmc-network-address = 네트워크 주소
settings-osc-vmc-network-address-description = 데이터를 받을 VMC 클라이언트의 주소
settings-osc-vmc-network-address-placeholder = IPv4 주소
settings-osc-vmc-avatar_group = 아바타
settings-osc-vmc-vrm = VRM 모델
settings-osc-vmc-vrm-description = VRM 또는 GLB 모델을 불러오면 해당 모델의 뼈대 비율을 VMC에 사용할 수 있습니다.
settings-osc-vmc-vrm-untitled_model = 이름 없는 모델
settings-osc-vmc-vrm-file_select = 모델을 <u>열거나,</u> 여기에 드래그&드롭하세요.
settings-osc-vmc-anchor_hip = 골반에 앵커 설정
settings-osc-vmc-anchor_hip-description = 앉아서 방송할 때 골반 위치를 고정합니다. 끄면 몸의 움직임에 따라 골반도 이동합니다.
settings-osc-vmc-mirror_tracking = 움직임 좌우 반전
settings-osc-vmc-mirror_tracking-description = 움직임을 수평 방향으로 반전시킵니다.
settings-osc-vmc-status-input = 입력
settings-osc-vmc-status-output = 출력
settings-osc-vmc-status-vrm = VRM 모델
settings-osc-vmc-status-input-idle = 수신 대기 안 함
settings-osc-vmc-status-input-listening = 포트 {$port}에서 수신 대기 중
settings-osc-vmc-status-input-last-data = 마지막 데이터 수신: {$elapsed}.
settings-osc-vmc-status-input-no-data = 아직 수신된 데이터가 없습니다.
settings-osc-vmc-status-output-idle = 대상 없음
settings-osc-vmc-status-output-waiting = 대상 {$address}:{$port}, 아직 전송된 프레임 없음
settings-osc-vmc-status-output-sending = {$address}:{$port}로 전송 중
settings-osc-vmc-status-output-target = 대상 {$address}:{$port}
settings-osc-vmc-status-output-last-frame = 마지막 프레임 전송: {$elapsed}.
settings-osc-vmc-status-output-no-frame = 아직 전송된 프레임이 없습니다.
settings-osc-vmc-status-vrm-none = 로드된 모델이 없어 추정된 본 오프셋을 사용합니다.
settings-osc-vmc-status-vrm-loaded = 모델이 로드되어 해당 모델의 본 오프셋을 사용합니다.
settings-osc-vmc-status-title = 상태
settings-osc-vmc-status-badge-idle = 유휴
settings-osc-vmc-status-badge-listening = 수신 대기 중
settings-osc-vmc-status-badge-ready = 준비됨
settings-osc-vmc-status-badge-disabled = 비활성화됨
settings-osc-vmc-status-badge-error = 오류

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = 입력 포트와 출력 포트는 같을 수 없습니다!
settings-osc-common-network-port_banned_error = { $port } 포트는 사용할 수 없습니다!

## Advanced settings
settings-utils-advanced = 고급
settings-utils-advanced-danger_zone = 위험 구역
settings-utils-advanced-danger_zone-description = 이 작업은 설정을 삭제하며 되돌릴 수 없습니다.
settings-utils-advanced-reset-gui = GUI 설정 초기화하기
settings-utils-advanced-reset-gui-description = 인터페이스 관련 설정을 원래대로 되돌려요.
settings-utils-advanced-reset-gui-label = GUI 설정 초기화
settings-utils-advanced-reset-server = 트래킹 설정 초기화하기
settings-utils-advanced-reset-server-description = 기본 프로필로 전환하고 기본 트래킹 설정을 복원합니다.
settings-utils-advanced-reset-server-label = 트래킹 설정 초기화
settings-utils-advanced-reset-all = 모든 설정 초기화하기
settings-utils-advanced-reset-all-description = 인터페이스 기본 설정을 복원하고 기본 트래킹 설정이 적용된 기본 프로필로 전환합니다.
settings-utils-advanced-reset-all-label = 모든 설정 초기화
settings-utils-advanced-reset_warning = <b>경고:</b> 이 작업을 수행하면 { $type ->
    [gui] GUI
    [server] 트래킹
    *[all] 모든
    } 설정이 기본값으로 초기화됩니다.{ $type ->
    [gui] {""}
    *[other] {" "}기본 설정 및 사용자 프로필로 되돌아갑니다.
    }
    정말 계속하시겠습니까?
settings-utils-advanced-reset_warning-reset = 설정 초기화
settings-utils-advanced-reset_warning-cancel = 취소
settings-utils-advanced-folders_group = 폴더
settings-utils-advanced-open_data-v1 = 설정 폴더
settings-utils-advanced-open_data-description-v1 = 파일 탐색기에서 설정 파일이 포함된 { -app-name } 설정 폴더를 엽니다
settings-utils-advanced-open_data-label = 폴더 열기
settings-utils-advanced-open_logs = 로그 폴더
settings-utils-advanced-open_logs-description = 파일 탐색기에서 앱 로그가 포함된 { -app-name } 로그 폴더를 엽니다
settings-utils-advanced-open_logs-label = 폴더 열기

## Home Screen
settings-home-list-layout = 트래커 목록 레이아웃
settings-home-list-layout-desc = 홈 화면의 레이아웃을 선택합니다
settings-home-list-layout-grid = 그리드
settings-home-list-layout-table = 테이블
settings-home-table_columns = 테이블 열
settings-home-table_columns-desc = 트래커 테이블에 표시할 열을 선택합니다
settings-home-table_columns-move_up = { $column } 왼쪽으로 이동
settings-home-table_columns-move_down = { $column } 오른쪽으로 이동
settings-home-display_group = 표시
settings-home-tracker_display = 트래커 정보
settings-home-tracker_display-desc = 트래커에 표시할 추가 정보를 선택합니다
settings-home-tracker_display-battery_runtime_estimate = 예상 배터리 사용 시간
settings-home-tracker_display-battery_voltage = 배터리 전압
settings-home-tracker_display-numeric_signal = 신호 강도 수치
settings-home-tracker_display-status_details = 트래커 상태 세부 정보
settings-home-sidebar = 오른쪽 패널 표시
settings-home-sidebar-desc = 데스크톱 홈 화면에 트래킹 체크리스트 및 3D 스켈레톤 미리보기 패널을 표시합니다.

## Tracking Checklist
settings-tracking_checklist-active_steps = 활성화된 단계
settings-tracking_checklist-active_steps-desc = 트래킹 체크리스트에 표시할 단계를 선택합니다. 현재 세션에만 적용되는 '무시'와 달리, 단계를 끄면 다시 켤 때까지 계속 숨겨집니다.

## Setup/onboarding menu
onboarding-skip = 설정 건너뛰기
onboarding-continue = 계속하기
onboarding-previous_step = 이전 단계
onboarding-setup_warning = <b>주의:</b> 더 좋은 추적을 위해서는 초기 설정이 필요해요.
    { -app-name }을 처음 사용하는 경우에도 필요합니다.
onboarding-setup_warning-skip = 설정 건너뛰기
onboarding-setup_warning-cancel = 설정 계속하기

## Quiz
onboarding-quiz_continue = 계속하기
onboarding-quiz_back = 뒤쪽
onboarding-quiz-slimeset-title = 어떤 종류의 트래커를 연결하시나요?
onboarding-quiz-slimeset-official-sets = SlimeVR 트래커
onboarding-quiz-slimeset-thirdparty-sets = 서드파티 또는 DIY 트래커
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 및 V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi 기반 트래커
onboarding-quiz-slimeset-answer-dongle = 동글 기반 트래커
onboarding-quiz-usage-title = 트래커를 어떤 용도로 사용하시나요?
onboarding-quiz-usage-description = { -app-name }을(를) 여러 용도로 사용할 계획이라면 관련 설정을 나중에 변경할 수 있습니다.
onboarding-quiz-usage-answer-VRC = VR 게임 (예: VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = 모션 캡처 및 버튜빙
onboarding-quiz-runtime-title = 게임을 SteamVR로 실행하시나요, 아니면 헤드셋 자체(스탠드얼론)에서 실행하시나요?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = 스탠드얼론
onboarding-quiz-mocap_preferences-title = 모션 캡처 환경 설정
onboarding-quiz-mocap_preferences-desc = 모션 캡처나 버튜빙에서 { -app-name } 사용 방식을 지정하세요
onboarding-quiz-mocap_preferences-playspace-title = 사용 자세가 어떻게 되나요?
onboarding-quiz-mocap_preferences-playspace-desc = 서서 사용하는 경우, { -app-name }이(가) 한 자리에 고정하지 않고 걷는 움직임도 함께 트래킹합니다.
onboarding-quiz-mocap_preferences-playspace-sitting = 앉은 자세
onboarding-quiz-mocap_preferences-playspace-standing = 선 자세
onboarding-quiz-mocap_preferences-vrm_model-title = VRM 모델이 있으신가요? (선택 사항)
onboarding-quiz-mocap_preferences-vrm_model-desc = VRM 모델을 로드하면 트래킹 품질과 VMC를 사용하는 애플리케이션과의 호환성이 향상됩니다.
onboarding-quiz-mocap_preferences-head_tracker-title = 머리에 트래커나 VR 헤드셋을 착용하고 계신가요?
onboarding-quiz-mocap_preferences-head_tracker-yes = 확인
onboarding-quiz-mocap_preferences-head_tracker-no = 아니요
onboarding-quiz-mocap_preferences-head_tracker_location-title = 머리 트래커를 어디에 착용하셨나요?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = 이마
onboarding-quiz-mocap_preferences-head_tracker_location-face = 얼굴

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = 돌아가기
onboarding-wifi_creds-v2 = Wi-Fi를 사용하는 트래커

# This cares about multilines
onboarding-wifi_creds-description-v2 = 대부분의 트래커(SlimeVR 1.0, 1.1, 1.2 트래커 등)는 Wi-Fi를 사용해 서버에 연결합니다.
    현재 기기가 연결된 Wi-Fi 네트워크의 정보를 입력하세요.
onboarding-wifi_creds-continue = Wi-Fi로 계속하기
onboarding-wifi_creds-submit = 저장!
onboarding-wifi_creds-retry = 재시도
onboarding-wifi_creds-ssid-label = Wi-Fi 이름
onboarding-wifi_creds-ssid =
    .placeholder = Wi-Fi 이름을 입력하세요
onboarding-wifi_creds-ssid-required = Wi-Fi 이름을 입력하세요
onboarding-wifi_creds-ssid-scan =
    .placeholder = Wi-Fi 네트워크 선택
onboarding-wifi_creds-network_band_tip = 트래커는 2.4GHz Wi-Fi 네트워크만 사용할 수 있습니다. 목록에 네트워크가 보이지 않으면 공유기에서 2.4GHz 대역이 활성화되어 있는지 확인하세요.
onboarding-wifi_creds-scan_idle = 주변 Wi-Fi 네트워크를 검색하려면 USB로 트래커를 연결하세요.
onboarding-wifi_creds-scanning = Wi-Fi 네트워크 검색 중...
onboarding-wifi_creds-scan_unsupported = 이 트래커의 펌웨어에서는 아직 Wi-Fi 검색을 지원하지 않습니다. 네트워크 이름을 직접 입력하세요.
onboarding-wifi_creds-scan_failed = 트래커에서 Wi-Fi 검색에 실패했습니다.
onboarding-wifi_creds-scan_error_no_device = Wi-Fi 네트워크를 검색할 수 있는 USB 연결 트래커를 찾지 못했습니다.
onboarding-wifi_creds-scan_error_no_logs = Wi-Fi 검색 중 트래커의 시리얼 로그를 읽지 못했습니다.
onboarding-wifi_creds-rescan = 다시 검색
onboarding-wifi_creds-enter_manually = 네트워크가 보이지 않나요? 직접 입력하기
onboarding-wifi_creds-use_scanned = 검색된 네트워크에서 선택하기
onboarding-wifi_creds-password =
    .label = 암호
    .placeholder = Wi-Fi 비밀번호 입력
onboarding-wifi_creds-dongle-title = 동글을 사용하는 트래커
onboarding-wifi_creds-dongle-description = 트래커에 동글이 함께 제공되었다면 기기에 동글을 꽂기만 하면 바로 사용할 수 있습니다!
onboarding-wifi_creds-dongle-wip = 이 항목은 아직 개발 중입니다. 동글로 연결되는 트래커를 관리하는 전용 페이지가 곧 추가될 예정입니다.
onboarding-wifi_creds-dongle-continue = 동글로 계속하기
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = 하드웨어 udev 접근 규칙을 찾을 수 없음
install-info_udev-rules_warning = 시리얼 콘솔 접근 및 동글 연결을 위해 udev 접근 규칙이 필요합니다. 다음 명령어를 터미널에 붙여넣어 udev 규칙을 추가하세요.
install-info_udev-rules_modal_button = 닫기
install-info_udev-rules_modal-dont-show-again_checkbox = 다시 표시하지 않음

## Setup start
onboarding-home = { -app-name }에 어서오세요!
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
onboarding-home-start = 설정하러 가보죠!

## Tracker connection setup
onboarding-connect_tracker-title = 트래커 연결
onboarding-connect_tracker-description = 아래에 Wi-Fi 네트워크 정보를 입력하고 한 번 제출하세요. 지금이나 나중에 USB로 연결하는 모든 트래커에 이 정보가 자동으로 적용됩니다.
onboarding-connect_tracker-learn_more = 자세히 알아보기
onboarding-connect_tracker-issue-serial = 연결하는 데 문제가 생겼어요!
onboarding-connect_tracker-usb = USB 트래커
onboarding-connect_tracker-tracker_mac_name = Wi-Fi 트래커 ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB 트래커 ({ $port })
onboarding-connect_tracker-network_profile-ignore = 방화벽을 직접 설정했으며 내용을 정확히 알고 있습니다
onboarding-connect_tracker-waiting_first_title = 첫 번째 트래커 대기 중
onboarding-connect_tracker-waiting_first_desc = 시작하려면 USB로 트래커 하나를 연결하세요.
onboarding-connect_tracker-scan_results_title = 네트워크 선택 및 비밀번호 입력
onboarding-connect_tracker-scan_results_desc = 트래커를 연결하려면 왼쪽에 Wi-Fi 정보를 입력하세요.
onboarding-connect_tracker-all_caught_up = 모두 완료되었습니다. 언제든 트래커를 더 연결할 수 있습니다
onboarding-connect_tracker-shake_tip = 어느 트래커가 어떤 것인지 헷갈리시나요? 트래커를 흔들면 목록에서 해당 항목이 강조 표시됩니다.
onboarding-connect_tracker-close = 닫기
onboarding-connect_tracker-connection_status-serial_init = 시리얼 디바이스에 연결 중
onboarding-connect_tracker-connection_status-obtaining_mac_address = 트래커의 MAC 주소를 가져오는 중
onboarding-connect_tracker-connection_status-provisioning = Wi-Fi 자격 증명 전송 중
onboarding-connect_tracker-connection_status-connecting = Wi-Fi 연결 시도 중
onboarding-connect_tracker-connection_status-looking_for_server = 서버 찾는 중
onboarding-connect_tracker-connection_status-connection_error = Wi-Fi에 연결할 수 없음
onboarding-connect_tracker-connection_status-could_not_find_server = 서버를 찾을 수 없음
onboarding-connect_tracker-connection_status-done = 서버에 연결됨
onboarding-connect_tracker-connection_status-no_serial_log = 트래커에서 로그를 가져올 수 없습니다
onboarding-connect_tracker-connection_status-no_serial_device_found = USB에서 트래커를 찾을 수 없습니다
onboarding-connect_tracker-connection_error-desc = Wi-Fi 이름(SSID)과 비밀번호가 올바르게 입력되었는지, 그리고 2.4GHz 네트워크가 활성화되어 있는지 확인하세요.
onboarding-connect_tracker-could_not_find_server-desc = 트래커가 Wi-Fi에 연결되었지만 로컬 네트워크에서 { -app-name } 서버를 찾지 못했습니다. 방화벽 설정을 확인하세요.
onboarding-connect_serial-error-modal-no_serial_log = 트래커 전원이 켜져 있나요?
onboarding-connect_serial-error-modal-no_serial_log-desc = 트래커의 전원이 켜져 있고 컴퓨터에 연결되어 있는지 확인하세요.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] 연결된 트래커가 없어요.
    *[other] 트래커 { $amount }개가 연결되었어요.
    }
onboarding-connect_tracker-setting_up = 설정 중 ({ $amount })
onboarding-connect_tracker-next = 트래커를 모두 연결했어요

## Tracker assignment setup
onboarding-assign_trackers-title = 트래커 위치 지정
onboarding-assign_trackers-description = 각 트래커를 어디에 착용할지 선택하세요. 트래커를 배치할 신체 부위를 클릭하세요.
onboarding-assign_trackers-drag_description = 신체 부위를 클릭해 트래커를 배정하세요. 빈칸으로 드래그하면 이동하고, 다른 트래커 위로 드래그하면 서로 자리가 바뀝니다.
onboarding-assign_trackers-reset_assignments = 모든 할당 초기화

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned = 트래커 { $trackers }개 중 { $assigned }개 연결됨
onboarding-assign_trackers-all_assigned-title = 모든 트래커 할당 완료!
onboarding-assign_trackers-all_assigned-description = 다음 단계로 넘어갈 준비가 되었습니다
onboarding-assign_trackers-no_trackers-title = 연결된 트래커 없음
onboarding-assign_trackers-no_trackers-description = 신체 부위에 할당하려면 먼저 트래커를 연결하세요
onboarding-assign_trackers-no_trackers-connect = 트래커 연결
onboarding-assign_trackers-show_all = 모든 신체 부위 표시
onboarding-assign_trackers-show_all-short = 모든 부위 표시
onboarding-assign_trackers-tap_modal-title = 탭하여 할당
onboarding-assign_trackers-tap_modal-description = 할당하려는 트래커를 두 번 가볍게 두드리거나 버튼을 한 번 누르세요. 목록에서 트래커를 끌어다 놓을 수도 있습니다.
onboarding-assign_trackers-tap_modal-cancel = 취소
onboarding-assign_trackers-mobile-idle_title = 할당할 트래커 { $remaining }개 남음
onboarding-assign_trackers-mobile-idle_hint = 신체의 부위를 누르거나 아래 목록을 여세요
onboarding-assign_trackers-mobile-idle_hint-open = 트래커를 선택한 다음 신체에서 해당 부위를 누르세요
onboarding-assign_trackers-mobile-choose_tracker = { $part }에 사용할 트래커 선택
onboarding-assign_trackers-mobile-choose_tracker-hint = 또는 몸에 착용한 트래커를 두 번 두드리세요
onboarding-assign_trackers-mobile-choose_tracker-current = 현재: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = { $tracker }의 위치 선택
onboarding-assign_trackers-mobile-choose_spot-hint = 위 신체 그림에서 부위를 누르세요
onboarding-assign_trackers-mobile-unassign = { $part } 할당 해제
onboarding-assign_trackers-role-controller = 컨트롤러
onboarding-assign_trackers-role-fallback = 폴백
onboarding-assign_trackers-tab-body = 신체
onboarding-assign_trackers-tab-fingers = 손가락
onboarding-assign_trackers-tab-toes = 발가락
onboarding-assign_trackers-side-right = 오른쪽
onboarding-assign_trackers-side-left = 왼쪽

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = 신체 좌우

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = 좌우 반전
onboarding-assign_trackers-finger-thumb = 엄지
onboarding-assign_trackers-finger-index = 검지
onboarding-assign_trackers-finger-middle = 중지
onboarding-assign_trackers-finger-ring = 약지
onboarding-assign_trackers-finger-little = 새끼손가락
onboarding-assign_trackers-toes-middle = 가운데 발가락
onboarding-assign_trackers-toe-big = 엄지발가락
onboarding-assign_trackers-toe-index = 둘째 발가락
onboarding-assign_trackers-toe-middle = 가운뎃발가락
onboarding-assign_trackers-toe-ring = 넷째 발가락
onboarding-assign_trackers-toe-little = 새끼발가락
onboarding-assign_trackers-joint-distal = 끝마디
onboarding-assign_trackers-joint-intermediate = 중간마디
onboarding-assign_trackers-joint-proximal = 첫마디
onboarding-assign_trackers-joint-metacarpal = 손허리뼈

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part }의 트래커는 할당되었지만 { $missing }에도 할당해야 합니다!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required = { $parts }에 트래커 할당이 필요합니다

## Tracker mounting method choose
onboarding-choose_mounting = 착용 방향 보정을 위해 어떤 방법을 사용할까요?

# Multiline text
onboarding-choose_mounting-description = 착용 방향 정렬은 트래커가 몸에 착용된 방향을 찾아 수정하도록 도와줘요.

## Mounting method
mounting_method_modal-title = 트래커 장착 방향을 어떻게 캘리브레이션할까요?
mounting_method_modal-description = 장착 방향은 신체에 착용한 트래커의 방향을 보정합니다. 나중에 설정에서 변경할 수 있습니다.

# Italicized text
mounting_method-preparation = 걸음 또는 자세 보정 전에 똑바로 서서 전체 초기화를 실행하세요.
mounting_method-recommended = 권장
mounting_method-select = 선택
mounting_method-step = 스텝 장착 방향
mounting_method-step-description = 먼저 앞으로 한 걸음 내디디세요. 동작 안내 모드에서는 추가 동작을 요청할 수 있습니다.
mounting_method-step-needs_positional_head = 위치 추적이 지원되는 헤드셋 또는 트래커가 필요합니다.
mounting_method-pose = 자세 장착 방향
mounting_method-pose-description = 스키 자세를 유지하여 트래커를 캘리브레이션합니다.
mounting_method-manual = 수동 장착 방향
mounting_method-manual-description = 각 트래커의 장착 방향을 직접 선택합니다.

## Tracker step mounting setup
onboarding-step_mounting-title = 스텝 장착 방향 캘리브레이션
onboarding-step_mounting-description = 트래커가 올바르게 작동하려면 실제 착용 위치에 맞게 트래커의 장착 방향을 설정해야 합니다.
onboarding-step_mounting-step-title = 스텝 장착 방향 캘리브레이션
onboarding-step_mounting-step-0 = 1. "장착 방향 캘리브레이션" 버튼을 누르세요.
onboarding-step_mounting-step-1 = 2. 왼발을 먼저 앞으로 곧게 한 걸음 내딛고 오른발을 왼발 옆에 나란히 놓으세요. 두 발을 골반 너비로 벌리고 팔을 내린 채 똑바로 서서 움직이지 마세요.

## Step mounting calibration
step_mounting-title = 스텝 장착 방향 캘리브레이션

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = 왼발을 먼저 앞으로 곧게 한 걸음 내딛고 오른발을 왼발 옆에 나란히 놓으세요. 두 발을 골반 너비로 벌리고 팔을 내린 채 똑바로 서서 움직이지 마세요.
step_mounting-instructions-RECORDING = 멈춘 뒤에도 계속 가만히 계세요. 아직 기록 중입니다.
step_mounting-instructions-NEED_MORE_MOVEMENT = 다음 안내에 따라 동작을 한 뒤 팔을 내리고 다시 똑바로 서서 가만히 계세요.
step_mounting-instructions-PROCESSING = 잠시 기다려 주세요. 장착 방향 오프셋을 계산하는 중입니다...
step_mounting-status-WAITING_FOR_MOVEMENT = 움직임 대기 중...
step_mounting-status-RECORDING = 걸음 기록 중...
step_mounting-status-NEED_MORE_MOVEMENT = 한 걸음 더 움직이거나 제자리로 돌아오세요...
step_mounting-status-PROCESSING = 처리 중...
step_mounting-status-DONE = 완료!
step_mounting-status-ERROR_NO_DATA = 움직임을 감지하지 못했습니다. 다시 시도하세요.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = 동작마다 측정된 방향이 달랐습니다. 다시 시도할 때는 몸을 돌리지 말고 안내된 동작을 한 뒤 다시 똑바로 서세요.
step_mounting-status-ERROR_TIMEOUT = 움직임 대기 시간이 초과되었습니다. 다시 시도하세요.
step_mounting-cancel = 취소
step_mounting-close = 닫기
step_mounting-recording = 최근 8회분의 센서 기록은 이 기기에 저장됩니다. 로그 폴더에서 step-*.tsv 파일을 찾으세요.
step_mounting-open-error = 로그 폴더를 열 수 없습니다.
step_mounting-next = 다음 단계
step_mounting-retry = 다시 시도
step_mounting-intro = 앞으로 한 걸음 내디뎌 트래커 장착 방향을 보정합니다. 데이터가 더 필요하면 안내에 따라 동작을 하나씩 더 하세요.
step_mounting-quick-intro = 정면을 보고 가만히 서서 시작 신호를 기다리세요. 효과음이 켜져 있으면 신호음이 들립니다. 왼발을 먼저 앞으로 곧게 한 걸음 내딛고 오른발을 왼발 옆에 나란히 놓으세요. 두 발을 골반 너비로 벌리고 팔을 내린 채 똑바로 서서 움직이지 마세요. 더 움직일 필요는 없습니다.
step_mounting-quick-partial = 사용 가능한 데이터가 없는 트래커만 이전 설정을 유지했습니다. 설정에서 ‘동작 안내’를 시도해 보세요.
step_mounting-space = 편하게 한 걸음 내딛고 팔을 올릴 수 있도록 주변을 치우세요. 헤드셋 추적 범위를 벗어나지 마세요.
step_mounting-stance = 두 발을 골반 너비로 나란히 벌리고 똑바로 서세요. 양팔에 힘을 빼고 몸 옆으로 내린 채 정면을 바라보세요. 움직이라는 신호가 올 때까지 가만히 계세요.
step_mounting-ready = 준비가 끝났습니다. 똑바로 선 자세를 유지한 채 시작을 누르세요.
step_mounting-checking = 트래커와 헤드셋의 준비 상태 확인 중…
step_mounting-keep-facing = 계속 같은 방향을 바라보세요. 움직이는 동안 화면을 보려고 고개를 돌리지 마세요.
step_mounting-prepare-next = 다음 동작
step_mounting-prepare-repeat = 방금 한 동작을 제대로 감지하지 못했습니다. 같은 동작을 반복할 준비를 하세요.
step_mounting-countdown = 움직이지 마세요. { $seconds }초 후에 시작합니다
step_mounting-start-now = 지금 시작하세요
step_mounting-repeat-now = 지금 같은 동작을 반복하세요
step_mounting-motion-Stand-title = 똑바로 서서 가만히 있기
step_mounting-motion-Stand-description = 두 발을 골반 너비로 나란히 벌리고 발바닥 전체를 바닥에 붙이세요. 양팔을 내리고 정면을 바라보며 다음 안내가 나올 때까지 움직이지 마세요.
step_mounting-motion-Step-title = 편하게 한 걸음 내딛기
step_mounting-motion-Step-description = 왼발을 먼저 앞으로 곧게 한 걸음 내딛고 오른발을 왼발 옆에 나란히 놓으세요. 두 발을 골반 너비로 벌리고 팔을 내린 채 똑바로 서서 움직이지 마세요.
step_mounting-side-warning = 오른쪽이 먼저 움직였습니다. 왼발을 먼저 내디뎠다면 다음 할당을 확인하세요.
step_mounting-side-arm = 다음 걸음에서도 반복되면 좌우 바꾸기
step_mounting-side-disarm = 자동 전환 취소
step_mounting-side-swapped = 좌우를 바꿨습니다. 전체 초기화 후 다시 보정하세요.
step_mounting-side-undo = 좌우 바꾸기 실행 취소
step_mounting-motion-Step-again = 걸음이 너무 짧아 측정하지 못했습니다. 안전하다면 방향을 바꾸지 말고 앞이나 뒤로 편하게 한 걸음 더 내디디세요. 두 발을 나란히 놓고 가만히 서세요.
step_mounting-motion-Bend-title = 무릎 살짝 굽히기
step_mounting-motion-Bend-description = 팔을 내리고 가만히 서세요. 뒤꿈치를 바닥에 붙인 채 무릎 앞쪽이 발끝 위로 오도록 무릎을 살짝 굽히세요. 다시 똑바로 서서 잠시 멈추세요.
step_mounting-shin-weak = 정강이 방향이 불분명합니다
step_mounting-shin-next-run = 다음에 보정할 때는 정면을 보고 무릎을 굽히기 전후에 똑바로 서서 잠시 멈추세요. 뒤꿈치를 바닥에 붙인 채 무릎을 발끝 위까지 앞으로 내미세요.
step_mounting-motion-Heels-title = 뒤꿈치 들었다 내리기
step_mounting-motion-Heels-description = 발끝을 바닥에 붙인 채 양쪽 뒤꿈치를 한 번 천천히 드세요. 잠시 멈췄다가 동시에 내리세요. 1초 동안 가만히 서서 다음 신호를 기다리세요.
step_mounting-motion-Arms-title = 양팔을 곧게 펴서 앞으로 올리기
step_mounting-arm-stance = 초기화할 때와 한 걸음 내디딜 때는 양팔을 몸 옆으로 내리고 손목을 곧게 펴세요. 팔을 흔들지 마세요.
step_mounting-motion-Arms-description = 손목을 곧게 펴고 양팔을 쭉 뻗어 어깨 높이까지 앞으로 올리세요. 옆으로 벌리지 마세요. 양팔을 몸 옆으로 내리고 가만히 계세요.
step_mounting-motion-Lean-title = 상체 앞으로 숙이기
step_mounting-motion-Lean-description = 발바닥 전체를 바닥에 붙이고 몸을 돌리지 않은 채 고관절을 굽혀 상체를 앞으로 숙이세요. 다시 몸을 완전히 펴고 팔을 내린 채 가만히 서세요.
step_mounting-replay = 동작 다시 보기
step_mounting-body-progress = 준비된 신체 부위: 전체 { $total }곳 중 { $ready }곳
step_mounting-body-results = 신체 부위별 결과
step_mounting-issue-Pending = 안내된 동작 대기 중
step_mounting-issue-Missing = 최근 데이터가 없습니다. 이 트래커를 다시 연결하세요
step_mounting-issue-Gap = 연속으로 수집된 데이터가 부족합니다
step_mounting-issue-Moving = 다시 똑바로 서서 가만히 계세요
step_mounting-issue-Weak = 방향이 불분명합니다
step_mounting-issue-Inconsistent = 측정된 방향이 일치하지 않습니다
step_mounting-issue-Ready = 준비 완료. 이번 보정에 쓸 결과를 보관 중입니다
step_mounting-issue-Applied = 적용됨
step_mounting-issue-AppliedEstimate = 적용됨(추정값)
step_mounting-issue-Unavailable = 미적용. 트래커 또는 할당이 변경되었습니다
step_mounting-unapplied-Pending = 변경 없음. 동작을 마치지 않았습니다
step_mounting-unapplied-Missing = 변경 없음. 최근 트래커 데이터가 없습니다
step_mounting-unapplied-Gap = 변경 없음. 연속으로 수집된 데이터가 부족합니다
step_mounting-unapplied-Moving = 변경 없음. 동작 후 똑바로 선 자세가 안정되지 않았습니다
step_mounting-unapplied-Weak = 변경 없음. 방향이 불분명했습니다
step_mounting-unapplied-Inconsistent = 변경 없음. 측정된 방향이 일치하지 않았습니다
step_mounting-unapplied-Ready = 추정값을 구했지만 적용하지 않았습니다
step_mounting-unapplied-Unavailable = 변경 없음. 트래커 또는 할당이 변경되었습니다
step_mounting-result-applied = 전체 신체 부위 { $total }곳 중 { $applied }곳에 장착 방향을 적용했습니다.
step_mounting-result-partial = 전체 신체 부위 { $total }곳 중 { $applied }곳에 장착 방향을 적용했습니다. 나머지는 그대로입니다.
step_mounting-result-none = 장착 방향을 변경하지 않았습니다. 해당 신체 부위를 확인한 후 처음부터 다시 시작하세요.
step_mounting-verify-title = 결과 확인
step_mounting-verify-description = 왼쪽 무릎을 먼저 들고 다음으로 오른쪽 무릎을 드세요. 두 무릎이 모두 정면을 향하는지 확인하세요. 한쪽씩 발끝을 들어 보세요. 모델에서 반대쪽이 움직이면 다시 보정하기 전에 할당을 확인하세요.
step_mounting-verify-arms = 왼팔을 먼저 들고 다음으로 오른팔을 드세요. 모델에서 같은 쪽 팔과 손이 움직이는지 확인하세요. 반대쪽이 움직이면 팔과 손의 할당을 확인하세요.
step_mounting-start-new = 캘리브레이션 다시 시작
step_mounting-error-start = 장착 방향 캘리브레이션을 시작하지 못했습니다.
step_mounting-error-cancel = 장착 방향 캘리브레이션을 취소하지 못했습니다.
step_mounting-error-reset = 전체 초기화를 실행하지 못했습니다.
step_mounting-error-directions = 동작마다 측정된 방향이 달랐습니다. 다시 시도할 때는 몸을 돌리지 말고 안내된 동작을 한 뒤 다시 똑바로 서세요.
step_mounting-status-ERROR_HEAD_TRACKING = 헤드셋 추적 상태가 바뀌거나 추적이 중단되었습니다. 추적 범위 안에서 추적이 안정될 때까지 기다렸다가 다시 시작하세요. 장착 방향은 변경되지 않았습니다.
overlay-repeat-motion = 이 동작 다시 하기
overlay-retry-unapplied = 누락된 부위 다시 측정
overlay-details = 자세히
overlay-next = 다음
overlay-previous = 이전
overlay-saving = 보정 결과 저장 중…
overlay-save-failed = 보정 결과를 저장할 수 없습니다.
overlay-input-unavailable = 컨트롤러를 사용할 수 없습니다. 데스크톱에서 진행하세요.
overlay-display = 표시 설정
overlay-low-battery = 배터리 부족
overlay-pin = 공간에 고정
overlay-unpin = 머리 따라가기
overlay-drag = 떠 있는 패널의 제목을 가리키고 트리거를 누른 채 옮기세요.
overlay-distance = 거리
overlay-height = 높이
overlay-size = 크기
overlay-opacity = 불투명도
overlay-defaults = 기본값 복원
overlay-display-error = 표시 설정을 저장할 수 없습니다.
overlay-action-error = 이 작업을 수행할 수 없습니다. 기기를 확인하세요.
overlay-swap-armed = 서로 바꾸려면 이 단계를 한 번 더 수행하세요.
overlay-back = 뒤로
overlay-paused = 측정 일시 정지됨
overlay-pause = 측정 일시 정지
overlay-resume = 측정 재개
overlay-retry-save = 다시 저장
overlay-height-calibration = 키 측정
settings-general-step_mounting_algorithm = 스텝 장착 방향 알고리즘
settings-general-step_mounting_algorithm-description = 걸음 동작에서 트래커 방향을 추정하는 스텝 장착 방향 방식을 선택합니다.
settings-general-step_mounting_algorithm-enhanced = 동작 안내
settings-general-step_mounting_algorithm-enhanced-description = 걸음의 이동 거리와 방향, 트래커의 회전을 함께 고려합니다. 방향이 불확실할 때만 추가 동작을 안내합니다.
settings-general-step_mounting_algorithm-quick = 빠른 스텝
settings-general-step_mounting_algorithm-quick-description = 한 걸음으로 각 트래커의 방향을 추정하고 신뢰도가 낮아도 추정값을 적용합니다.
settings-general-step_mounting_algorithm-quick-warning = 빠른 스텝은 정확도가 떨어질 수 있습니다.
settings-general-step_mounting_algorithm-classic = 클래식
settings-general-step_mounting_algorithm-classic-description = 업스트림 SlimeVR과 동일: 최소 3초 구간에서 가속도를 이중 적분해 시작점과 끝점의 변위를 비교합니다.
settings-general-fk_settings-constraint_mode = 관절 제한 프로필
settings-general-fk_settings-constraint_mode-description = 해부학적 분리 제한과 업스트림 SlimeVR 제한 원뿔 중 선택하여 A/B 비교를 수행합니다.
settings-general-fk_settings-constraint_mode-anatomical = 개선됨 (해부학적)
settings-general-fk_settings-constraint_mode-anatomical-description = 발목 요 회전을 내번/외번과 분리하고, 무릎 비틀림을 굽힘 각도에 연동하며, 팔꿈치 좌우 굽힘과 전완 회전을 분리하고 IK 이후 발 제한을 다시 적용합니다.
settings-general-fk_settings-constraint_mode-classic = 클래식
settings-general-fk_settings-constraint_mode-classic-description = 업스트림 SlimeVR 제한 원뿔과 동일(발목 55° 원뿔, 무릎 65° 원뿔, IK 후 발목 재제한 없음).

## Tracker manual mounting setup
onboarding-manual_mounting = 수동으로 착용 방향 설정
onboarding-manual_mounting-description = 트래커를 클릭한 다음, 트래커가 바라보는 방향을 선택해주세요
onboarding-manual_mounting-next = 다음 단계
onboarding-manual_mounting-automatic-title = 자동 설정됨
onboarding-manual_mounting-automatic-description = 장착 방향 캘리브레이션으로 설정된 항목입니다. 방향을 직접 지정하려면 항목을 선택하세요.
onboarding-manual_mounting-assign_link-title = 트래커가 보이지 않나요?
onboarding-manual_mounting-assign_link-description = 신체 부위에 할당된 트래커만 여기에 표시됩니다

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = 착용 방향 정렬
onboarding-automatic_mounting-description = 트래커가 작동하려면 실제 착용 위치에 맞게 트래커의 장착 방향을 설정해야 합니다.
onboarding-automatic_mounting-manual_mounting = 수동으로 착용 방향 설정
onboarding-automatic_mounting-next = 다음 단계
onboarding-automatic_mounting-prev_step = 이전 단계
onboarding-automatic_mounting-done-title = 착용 방향이 정렬되었어요
onboarding-automatic_mounting-done-description = 트래커의 착용 방향이 잘 설정되었어요!
onboarding-automatic_mounting-done-restart = 다시 처음으로 돌아가기
onboarding-automatic_mounting-mounting_reset-title = 착용 방향 정렬
onboarding-automatic_mounting-mounting_reset-step-0 = 1. 다리를 굽히고 상체를 앞으로 숙여 "스키" 자세를 취하세요{ $feet ->
    [tiptoe] (발끝으로 선 상태 유지)
    *[flat] { "" }
    }. { $arms ->
    [forward] 양팔을 앞으로 곧게 뻗으세요.
    [tpose_up] 양팔을 양옆으로 90도로 뻗으세요.
    [tpose_down] 양팔을 몸 옆으로 자연스럽게 내리세요.
    *[back] 양팔은 굽힌 상태를 유지하세요.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. "착용 방향 재설정" 버튼을 누르고 착용 방향이 재설정될 때 까지 3초간 기다려주세요.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. 두 발이 정면을 향하도록 하고 발끝으로 서세요. 의자에 앉아서 진행할 수도 있습니다.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. "발 캘리브레이션" 버튼을 누르고 트래커의 장착 방향이 초기화될 때까지 3초간 기다리세요.
onboarding-automatic_mounting-preparation-title = 준비
onboarding-automatic_mounting-preparation-v2-step-0 = 1. "전체 초기화" 버튼을 누르세요.
onboarding-automatic_mounting-preparation-v2-step-1 = 2. 양팔을 몸 옆에 내리고 정면을 바라보며 똑바로 서세요.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. 3초 타이머가 끝날 때까지 자세를 유지하세요.
onboarding-automatic_mounting-preparation-v2-done = 최근에 이미 전체 초기화를 완료하신 것 같습니다!
onboarding-automatic_mounting-preparation-example-front = 다리를 나란히 두고 양팔을 몸 옆에 내린 채 정면을 바라보며 똑바로 서세요.
onboarding-automatic_mounting-preparation-example-side = 옆에서 보았을 때 몸을 기울이지 말고 곧게 펴세요.
onboarding-automatic_mounting-preparation-example-wrong = 다리나 팔을 벌리지 마세요.
onboarding-automatic_mounting-return-home = 완료

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = 자동 스케일 비율로 돌아가기
onboarding-manual_proportions-fine_tuning_button = 신체 비율을 자동으로 조정
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = 신체 비율 자동 조정 기능을 이용하려면 VR 헤드셋을 연결해 주세요
onboarding-manual_proportions-arms_from_controllers = 컨트롤러 위치로 팔 길이 설정
onboarding-manual_proportions-arms_from_controllers-tip = 카운트다운이 끝나기 전에 컨트롤러를 쥔 채 팔을 곧게 뻗어 상완과 전완 길이를 설정합니다.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = 팔 길이를 측정하려면 VR 헤드셋과 최소 1개의 추적 중인 컨트롤러를 연결하세요.
onboarding-manual_proportions-export = 신체 비율 내보내기
onboarding-manual_proportions-import = 신체 비율 가져오기
onboarding-manual_proportions-normal_increment = 보통 단위
onboarding-manual_proportions-precise_increment = 정밀 단위
onboarding-manual_proportions-grouped_proportions = 그룹별 비율
onboarding-manual_proportions-all_proportions = 모든 비율
onboarding-manual_proportions-estimated_height = 추정 사용자 신장

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = 정렬 튜토리얼로 돌아가기
onboarding-automatic_proportions-title = 신체 비율을 측정해보세요
onboarding-automatic_proportions-description = 트래커가 작동하려면 본 길이를 알아야 합니다. 이 간단한 캘리브레이션을 통해 자동으로 측정할 수 있습니다.
onboarding-automatic_proportions-prev_step = 뒤로
onboarding-automatic_proportions-put_trackers_on-title = 트래커를 착용하세요
onboarding-automatic_proportions-put_trackers_on-description = 비율을 조정하기 위해 방금 할당한 트래커를 사용할 거예요. 모든 트래커를 착용하면 오른쪽 그림에서 어떤 것이 있는지 알 수 있어요.
onboarding-automatic_proportions-put_trackers_on-next = 트래커를 모두 착용했어요
onboarding-automatic_proportions-requirements-title = 요구사항

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = 발을 추적하기에 충분한 수의 트래커(일반적으로 5개 이상)를 보유하고 있습니다.
    트래커와 헤드셋을 켜고 몸에 착용한 상태입니다.
    트래커와 헤드셋이 { -app-name } 서버에 연결되어 정상적으로 작동하고 있습니다(끊김, 연결 끊김 등 없음).
    헤드셋이 { -app-name } 서버로 위치 데이터를 전송하고 있습니다(일반적으로 SteamVR이 실행 중이며 SlimeVR의 SteamVR 드라이버를 통해 { -app-name }에 연결되어 있음을 의미합니다).
    트래킹이 정상 작동하며 움직임을 정확하게 반영합니다(예: 전체 초기화를 수행했으며 발차기, 허리 숙이기, 앉기 등의 동작 시 올바른 방향으로 움직임).
onboarding-automatic_proportions-requirements-next = 요구사항을 모두 읽었어요
onboarding-automatic_proportions-start_recording-title = 움직일 준비를 해요
onboarding-automatic_proportions-start_recording-description = 이제 몇 가지 특정 포즈와 동작을 기록할 거예요. 다음 화면에서 메시지가 표시되면 버튼을 눌러서 시작하세요!
onboarding-automatic_proportions-start_recording-next = 기록 시작하기
onboarding-automatic_proportions-recording-title = 녹화 중
onboarding-automatic_proportions-recording-description-p0 = 기록하는 중...
onboarding-automatic_proportions-recording-description-p1 = 아래에 표시된 동작을 따라 하세요

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = 자리에서 똑바로 일어나서, 머리를 원을 그리듯이 움직이세요.
    등을 앞으로 구부리고 스쿼트를 하듯이 몸을 낮추세요. 그대로 왼쪽을 바라본 다음 오른쪽을 바라보세요.
    상체를 왼쪽(시계 반대 방향)으로 비틀어서 바닥을 향해 손을 뻗으세요.
    상체를 오른쪽(시계 방향)으로 비틀어서 바닥을 향해 손을 뻗으세요.
    훌라후프를 사용하는 것처럼 골반을 원을 그리며 굴리세요.
    아직 기록이 끝나기 전까지 시간이 남아 있다면, 위처럼 여러 가지로 움직이세요.
onboarding-automatic_proportions-recording-processing = 결과 처리 중

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    *[other] { $time } 초 남음
    }
onboarding-automatic_proportions-verify_results-title = 결과를 확인하세요
onboarding-automatic_proportions-verify_results-description = 아래 결과를 한번 보세요, 어때요?
onboarding-automatic_proportions-verify_results-results = 기록 결과
onboarding-automatic_proportions-verify_results-processing = 결과 처리중
onboarding-automatic_proportions-verify_results-redo = 다시 기록하기
onboarding-automatic_proportions-verify_results-confirm = 정확해요!
onboarding-automatic_proportions-done-title = 몸을 측정하고 저장했어요
onboarding-automatic_proportions-done-description = 신체 비율 보정이 완료되었어요!
onboarding-automatic_proportions-error_modal-v2 = <b>경고:</b> 신체 비율을 추정하는 동안 오류가 발생했어요..!
    이는 착용 방향 정렬 문제일 수 있어요. 다시 시도하기 전에 추적이 제대로 작동하는지 확인해보세요.
    <docs>설명서</docs>를 읽어보거나 <discord>Discord 서버</discord>에 가입해서 도와달라고 해 보세요! ^_^
onboarding-automatic_proportions-error_modal-confirm = 이해했어요!
onboarding-automatic_proportions-smol_warning = 당신의 설정된 키({ $height })는 프로그램이 허용하는 최소 키({ $minHeight })보다 작습니다.
    <b>측정을 다시 수행하고 측정값들이 올바른지 확인해 주세요.</b>
onboarding-automatic_proportions-smol_warning-cancel = 돌아가기

## User height calibration
onboarding-user_height-title = 키가 어떻게 되시나요?
onboarding-user_height-need_head_tracker = 캘리브레이션을 진행하려면 위치 추적이 가능한 헤드셋과 컨트롤러가 필요합니다.
onboarding-user_height-calculate = 내 키 자동 계산하기
onboarding-user_height-error_bounds = 입력 값이 너무 크거나 작습니다
onboarding-user_height-error_format = 잘못된 입력 형식입니다
onboarding-user_height-next_step = 저장하고 계속하기
onboarding-user_height-manual-proportions = 수동 비율 설정
onboarding-user_height-calibration-title = 캘리브레이션 진행 상황
onboarding-user_height-calibration-RECORDING_FLOOR = 컨트롤러 하나를 바닥에 0.5초 동안 놓으세요. 일어서라는 신호를 기다리세요.
onboarding-user_height-calibration-WAITING_FOR_RISE = 천천히 일어선 뒤 정면을 바라보세요.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = 다시 일어나서 정면을 바라보세요
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = 고개가 수평이 되도록 유지하세요
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = 바닥을 내려다보지 마세요
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = 위쪽을 너무 올려다보지 마세요
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = 컨트롤러가 위를 향하고 있습니다. 바닥에 평평하게 놓거나 끝부분을 바닥에 대세요.
onboarding-user_height-calibration-RECORDING_HEIGHT = 몸을 곧게 펴고 서서 1초 동안 가만히 계세요.
onboarding-user_height-calibration-DONE = 완료!
onboarding-user_height-calibration-ERROR_TIMEOUT = 측정 시간이 초과되었습니다. VR 바닥 높이와 헤드셋 및 컨트롤러의 추적 상태를 확인한 후 다시 시도하세요.
onboarding-user_height-calibration-ERROR_TOO_HIGH = 감지된 신장이 너무 큽니다. 다시 시도하세요.
onboarding-user_height-calibration-ERROR_TOO_SMALL = 감지된 신장이 너무 작습니다. 캘리브레이션 마지막 단계에서 허리를 펴고 정면을 바라보았는지 확인하세요.
onboarding-user_height-calibration-error = 캘리브레이션 실패
onboarding-user_height-manual-tip = 키를 조정하면서 다양한 자세를 취해 보고 스켈레톤이 실제 신체와 잘 맞는지 확인하세요.
onboarding-user_height-reset-warning = <b>경고:</b> 신체 비율이 키를 기준으로 초기화됩니다.
    계속하시겠습니까?

## Home
home-settings = 홈 화면 설정
home-settings-close = 닫기
home-connection_group-wifi = Wi-Fi 트래커
home-connection_group-driver = VR 기기
home-connection_group-vmc = VMC 트래커
home-connection_group-vrc = VRChat OSC 트래커
home-new_trackers-count = 새 트래커 { $count }개
home-new_trackers-pill = 신규 { $count }개
home-new_trackers-add = 추가
home-new_trackers-add_all = 모두 추가
home-new_trackers-adding = 연결 중…
home-new_trackers-ignore = { -app-name } 재시작 전까지 무시
home-new_trackers-official_board = SlimeVR 트래커
home-no_trackers-title = 연결된 트래커 없음
home-no_trackers-description = 시작하려면 새 트래커를 연결하거나 기존 트래커의 전원을 켜세요
home-no_trackers-connect = 트래커 연결
home-no_trackers-guide = 설정 가이드 보기

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = 실시간 텔레메트리
tracker-connection-dongle_settings = 동글 설정
tracker-connection-collapse = 그룹 접기
tracker-connection-expand = 그룹 펼치기

## Trackers Still On notification
trackers_still_on-modal-title = 트래커가 아직 켜져 있어요!
trackers_still_on-modal-description = 하나 이상의 트래커가 여전히 켜져 있는 것으로 보여요. { -app-name }을 종료할까요?
trackers_still_on-modal-confirm = { -app-name } 종료
trackers_still_on-modal-cancel = 돌아가기

## Firmware tool globals
firmware_tool-next_step = 다음 단계
firmware_tool-previous_step = 이전 단계
firmware_tool-ok = 좋아요
firmware_tool-retry = 재시도
firmware_tool-select_all = 모든 트래커 선택
firmware_tool-loading = 로딩 중...

## Firmware tool Steps
firmware_tool = DIY 펌웨어 도구
firmware_tool-description = DIY 트래커를 설정하고 펌웨어를 쓸 수 있습니다
firmware_tool-not_available = 앗, 지금은 펌웨어 툴을 사용할 수 없어요. 나중에 다시 오세요!
firmware_tool-not_compatible = 이 서버 버전은 펌웨어 도구를 지원하지 않습니다. 서버를 업데이트해 주세요!
firmware_tool-select_source = 플래싱할 펌웨어 선택
firmware_tool-select_source-description = 보드에 플래싱할 펌웨어를 선택하세요
firmware_tool-select_source-error = 펌웨어 소스를 불러올 수 없습니다
firmware_tool-select_source-board_type = 보드 종류
firmware_tool-select_source-firmware = 펌웨어 소스
firmware_tool-select_source-version = 펌웨어 버전
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = 개발 버전
firmware_tool-select_source-latest = 최신 버전
firmware_tool-select_source-prerelease = 프리릴리스
firmware_tool-select_source-not_selected = 선택된 소스 없음
firmware_tool-select_source-no_boards = 이 소스에서 사용 가능한 보드가 없습니다
firmware_tool-select_source-no_versions = 이 소스에서 사용 가능한 버전이 없습니다
firmware_tool-board_defaults = 보드 설정
firmware_tool-board_defaults-description = 하드웨어에 맞는 핀 또는 설정을 지정하세요
firmware_tool-board_defaults-add = 추가

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = 제거
firmware_tool-board_defaults-reset = 기본값으로 초기화
firmware_tool-board_defaults-error-required = 필수 항목
firmware_tool-board_defaults-error-format = 잘못된 형식
firmware_tool-board_defaults-error-format-number = 숫자가 아닙니다
firmware_tool-flash_method_step = 펌웨어 플래시 방식
firmware_tool-flash_method_step-description = 펌웨어를 트래커에 플래시할 방법을 선택해 주세요
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = 무선(OTA) 방식을 사용합니다. 트래커가 Wi-Fi를 통해 펌웨어를 업데이트합니다. 이미 설정된 트래커에서만 작동합니다.
firmware_tool-flash_method_step-ota-info = 트래커를 플래싱하고 정상 동작을 확인하기 위해 Wi-Fi 자격 증명을 사용합니다.
    <b>Wi-Fi 자격 증명은 저장되지 않습니다!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = USB 케이블을 사용하여 트래커를 업데이트합니다.
firmware_tool-flashbtn_step = BOOT 버튼 누르기
firmware_tool-flashbtn_step-description = 다음 단계로 진행하기 전 몇 가지 작업을 해야 해요
firmware_tool-flashbtn_step-board_SLIMEVR = 트래커를 끄고, 케이스를 제거하고 (만약 있다면), 이 컴퓨터에 USB 케이블을 연결한 후 SlimeVR 보드 버전에 따라 해당하는 작업을 수행해 주세요:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = 보드 윗면 가장자리에서 두 번째 직사각형 FLASH 패드와 마이크로컨트롤러의 금속 실드를 쇼트(단락)시킨 상태에서 트래커의 전원을 켜세요. 트래커 LED가 짧게 깜빡여야 합니다.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = 보드 윗면의 원형 FLASH 패드와 마이크로컨트롤러의 금속 실드를 쇼트(단락)시킨 상태에서 트래커의 전원을 켜세요. 트래커 LED가 짧게 깜빡여야 합니다.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = 보드 윗면의 FLASH 버튼을 누른 상태에서 트래커의 전원을 켜세요. 트래커 LED가 짧게 깜빡여야 합니다.
firmware_tool-flashbtn_step-board_OTHER = 펌웨어를 쓰기 전에 트래커를 부트로더 모드에 진입시켜야 해요.
    대부분의 경우 이는 펌웨어 쓰기 작업이 시작되기 전 보드에 있는 BOOT 버튼을 누르면 가능합니다.
    펌웨어 쓰기 작업 초반에 시간 초과가 발생한다면 트래커가 부트로더 모드에 진입하지 않아서일 확률이 높아요.
    트래커를 부트로더 모드로 진입시키는 방법은 가지고 계신 보드의 펌웨어 쓰기 도움말을 참고해 주세요
firmware_tool-flash_method_ota-title = Wi-Fi로 플래싱
firmware_tool-flash_method_ota-devices = 감지된 OTA 장치:
firmware_tool-flash_method_ota-no_devices = OTA를 이용하여 업데이트할 수 있는 보드가 없습니다. 올바른 보드 버전을 선택했는지 확인해 주세요
firmware_tool-flash_method_serial-title = USB로 플래싱
firmware_tool-flash_method_serial-wifi = Wi-Fi 이름과 비밀번호:
firmware_tool-flash_method_serial-devices-label = 감지된 Serial 장치:
firmware_tool-flash_method_serial-devices-placeholder = Serial 장치 선택
firmware_tool-flash_method_serial-unknown_device = { $name } (인식되지 않음)
firmware_tool-flash_method_serial-no_devices = 호환되는 Serial 장치가 감지되지 않았습니다. 트래커와 컴퓨터가 연결되어 있는지 확인해 주세요
firmware_tool-build_step = 빌드 중
firmware_tool-build_step-description = 펌웨어를 빌드하는 중입니다. 잠시만 기다려 주세요
firmware_tool-flashing_step = 펌웨어 쓰는 중
firmware_tool-flashing_step-description = 트래커에 펌웨어를 쓰는 중입니다. 화면의 지시를 따라 주세요
firmware_tool-flashing_step-warning-v2 = 안내가 있기 전까지는 업로드 중에 트래커의 연결을 해제하거나 전원을 끄지 마세요. 보드를 사용할 수 없게 될 수 있습니다.
firmware_tool-flashing_step-flash_more = 더 많은 트래커에 펌웨어 쓰기
firmware_tool-flashing_step-exit = 나가기

## firmware tool build status
firmware_tool-build-QUEUED = 빌드 대기 중...
firmware_tool-build-CREATING_BUILD_FOLDER = 빌드 폴더 만드는 중
firmware_tool-build-DOWNLOADING_SOURCE = 소스 코드 다운로드 중
firmware_tool-build-EXTRACTING_SOURCE = 소스 코드 압축 해제 중
firmware_tool-build-BUILDING = 펌웨어 빌드 중
firmware_tool-build-SAVING = 빌드 저장 중
firmware_tool-build-DONE = 빌드 완료
firmware_tool-build-ERROR = 펌웨어를 빌드할 수 없음

## Firmware update status
firmware_update-status-DOWNLOADING = 펌웨어 다운로드 중
firmware_update-status-NEED_MANUAL_REBOOT-v2 = 트래커의 전원을 껐다가 다시 켜 주세요
firmware_update-status-AUTHENTICATING = MCU와 인증 중
firmware_update-status-UPLOADING = 펌웨어 업로드 중
firmware_update-status-SYNCING_WITH_MCU = MCU와 동기화 중
firmware_update-status-REBOOTING = 업데이트 적용 중
firmware_update-status-PROVISIONING = Wi-Fi 자격 증명 설정 중
firmware_update-status-DONE = 업데이트 완료!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = 장치를 찾을 수 없음
firmware_update-status-ERROR_TIMEOUT = 업데이트 시간 초과
firmware_update-status-ERROR_DOWNLOAD_FAILED = 펌웨어를 다운로드할 수 없음
firmware_update-status-ERROR_AUTHENTICATION_FAILED = MCU와 인증할 수 없습니다
firmware_update-status-ERROR_UPLOAD_FAILED = 펌웨어를 업로드할 수 없음
firmware_update-status-ERROR_PROVISIONING_FAILED = Wi-Fi 자격 증명을 설정할 수 없음
firmware_update-status-ERROR_UNSUPPORTED_METHOD = 업데이트 방법이 지원되지 않음
firmware_update-status-ERROR_UNKNOWN = 알 수 없는 오류

## Dedicated Firmware Update Page
firmware_update-title = 펌웨어 업데이트
firmware_update-devices = 사용 가능한 장치
firmware_update-devices-description = 최신 버전의 SlimeVR 펌웨어로 업데이트하려는 트래커들을 선택하십시오.
firmware_update-no_devices = 업데이트하고자 하는 트래커들의 전원이 켜져 있고, Wi-Fi에 연결되어 있는지 확인해 주세요!
firmware_update-changelog-title = { $version }으로 업데이트 중
firmware_update-looking_for_devices = 업데이트할 장치들 찾는 중
firmware_update-retry = 재시도
firmware_update-update = 선택된 트래커들 업데이트
firmware_update-exit = 나가기

## Tray Menu
tray_menu-show = 열기
tray_menu-hide = 숨기기
tray_menu-quit = 종료

## First exit modal
tray_or_exit_modal-title = 닫기 버튼이 무엇을 하도록 할까요?

# Multiline text
tray_or_exit_modal-description = 이 옵션은 닫기 버튼을 누를 때 서버를 종료할지 또는 시스템 트레이로 최소화할지를 결정합니다.

    언제든지 설정의 인터페이스 탭에서 변경하실 수 있어요!
tray_or_exit_modal-radio-exit = { -app-name } 종료하기
tray_or_exit_modal-radio-tray = 작업 표시줄로 최소화
tray_or_exit_modal-submit = 저장
tray_or_exit_modal-cancel = 취소

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = VRChat 설정 경고
vrc_config-page-desc = 이 페이지에서는 VRChat 설정 상태와 { -app-name } 환경에서 호환되지 않는 설정을 보여줍니다. 최적의 { -app-name } 사용 경험을 위해 여기에 표시되는 경고를 모두 수정하는 것이 좋습니다.
vrc_config-page-help = 설정을 찾을 수 없나요?
vrc_config-page-help-desc = 관련 <a>안내 문서를 확인해 보세요!</a>
vrc_config-page-big_menu = 트래킹 및 IK (큰 메뉴)
vrc_config-page-big_menu-desc = 큰 설정 메뉴의 IK 관련 설정입니다
vrc_config-page-wrist_menu = 트래킹 및 IK (손목 메뉴)
vrc_config-page-wrist_menu-desc = 작은 설정 메뉴(손목 메뉴)의 IK 관련 설정입니다
vrc_config-on = 켜짐
vrc_config-off = 꺼짐
vrc_config-setting_name = VRChat 설정 이름
vrc_config-recommended_value = 권장 값
vrc_config-current_value = 현재 값
vrc_config-mute = 경고 끄기
vrc_config-mute-btn = 끄기
vrc_config-unmute-btn = 다시 켜기
vrc_config-legacy_mode = 레거시 IK 계산 사용
vrc_config-disable_shoulder_tracking = 어깨 트래킹 비활성화
vrc_config-tracker_model = FBT 트래커 모델
vrc_config-avatar_measurement_type = 아바타 측정 기준
vrc_config-calibration_visuals = 캘리브레이션 시각화 표시
vrc_config-user_height = 사용자 실제 키
vrc_config-spine_mode = FBT 척추 모드
vrc_config-spine_mode-UNKNOWN = 알 수 없음
vrc_config-spine_mode-LOCK_HIP = 골반 고정
vrc_config-spine_mode-LOCK_HEAD = 머리 고정
vrc_config-spine_mode-LOCK_BOTH = 둘 다 고정
vrc_config-tracker_model-UNKNOWN = 알 수 없음
vrc_config-tracker_model-AXIS = 축
vrc_config-tracker_model-BOX = 상자
vrc_config-tracker_model-SPHERE = 구체
vrc_config-tracker_model-SYSTEM = 시스템
vrc_config-avatar_measurement_type-UNKNOWN = 알 수 없음
vrc_config-avatar_measurement_type-HEIGHT = 키
vrc_config-avatar_measurement_type-ARM_SPAN = 양팔 너비

## Error collection consent modal
error_collection_modal-title = 오류를 수집해도 될까요?
error_collection_modal-subtitle = 오류 정보를 공유해 주시면 버그를 더 빠르게 찾아 수정하는 데 도움이 됩니다.
error_collection_modal-change_later = 이 설정은 나중에 설정 페이지의 '동작' 섹션에서 변경할 수 있습니다.
error_collection_modal-confirm = 동의해요
error_collection_modal-cancel = 원하지 않음

## Crash screen
crash_screen-title = 문제가 발생했습니다
crash_screen-description = 인터페이스에 오류가 발생해 중단되었습니다. 보통 새로고침하면 해결됩니다. 이 문제를 보고할 때는 아래 오류 ID를 함께 첨부해 주세요.
crash_screen-event_id = 오류 ID: { $id }
crash_screen-copy = 오류 ID 복사
crash_screen-reload = 새로고침

## Tracking checklist section
tracking_checklist = 트래킹 체크리스트
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = 트래킹 체크리스트 설정
tracking_checklist-settings-close = 닫기

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = 체크리스트 접기
tracking_checklist-expand = 체크리스트 펼치기
tracking_checklist-status-incomplete = 준비 미완료
tracking_checklist-status-partial = 경고 { $count }개가 있습니다!
tracking_checklist-status-complete = { -app-name } 사용 준비가 완료되었습니다!
tracking_checklist-MOUNTING_METHOD = 장착 방향 캘리브레이션 방법 선택
tracking_checklist-MOUNTING_METHOD-desc = 트래커가 신체에 장착된 방향을 기준으로 캘리브레이션하는 방법을 선택하세요.
tracking_checklist-MOUNTING_METHOD-settings_desc = 장착 방향 캘리브레이션 방법을 선택하지 않았을 때 표시됩니다.
tracking_checklist-MOUNTING_CALIBRATION = 장착 방향 캘리브레이션 실행
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = 트래커의 장착 방향 캘리브레이션이 필요할 때 표시됩니다.
tracking_checklist-FEET_MOUNTING_CALIBRATION = 발 장착 방향 캘리브레이션 실행
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = 발 트래커의 장착 방향 캘리브레이션이 필요할 때 표시됩니다.
tracking_checklist-FULL_RESET = 전체 초기화 실행
tracking_checklist-FULL_RESET-desc = 일부 트래커를 초기화해야 합니다.
tracking_checklist-FULL_RESET-settings_desc = 일부 트래커에 전체 초기화가 필요할 때 표시됩니다.
tracking_checklist-STEAMVR_DISCONNECTED = SteamVR에 연결
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR가 실행 중이 아니거나 헤드셋이 아직 SteamVR에 연결되지 않았습니다.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = SteamVR가 실행 중이 아니거나 SlimeVR 드라이버가 로드되지 않았을 때 표시됩니다.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = 이전 SteamVR 충돌로 인해 SteamVR에서 드라이버가 차단되었습니다.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = SteamVR 설정에서 드라이버가 비활성화되어 있습니다.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = 드라이버가 설치되어 있지 않습니다.
tracking_checklist-STEAMVR_DISCONNECTED-open = SteamVR 실행
tracking_checklist-STEAMVR_DISCONNECTED-enable = 드라이버 활성화
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = 드라이버를 활성화했습니다. SteamVR을 직접 실행하세요. 이미 실행 중이라면 다시 시작하세요.
tracking_checklist-STEAMVR_HANDS_ENABLED = 손 트래커 켜짐
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = SteamVR 가상 손 트래커가 활성화되어 있습니다. 이 상태에서는 SteamVR 및 게임 내 버튼 입력이 작동하지 않습니다.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = 손 트래킹이 실제 컨트롤러 입력을 대체하는 방식으로 SteamVR/Monado에 라우팅될 때 표시됩니다.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = 비활성화
tracking_checklist-STEAMVR_OSC_TRACKERS = SteamVR 및 OSC 출력 확인
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = SteamVR 드라이버가 연결되어 있습니다. SteamVR 트래커만 사용한다면 VRChat에서 트래커가 중복으로 표시되지 않도록 OSC 트래커를 끄세요.
tracking_checklist-STANDABLE_INSTALLED = Standable이 설치되어 있음
tracking_checklist-STANDABLE_INSTALLED-desc = Standable을 { -app-name } 환경에서 함께 사용하면 트래킹 문제가 자주 발생합니다. 문제가 발생하지 않도록 Steam에서 Standable을 완전히 제거하는 것이 좋습니다.
    Steam에서 Standable을 제거하기 전에 먼저 SteamVR를 종료해야 합니다.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Standable이 설치되어 있을 때 표시됩니다. { -app-name } 사용 시 트래킹 문제를 자주 일으키기 때문입니다.
tracking_checklist-TRACKERS_REST_CALIBRATION = 트래커 캘리브레이션
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = 트래커 캘리브레이션이 완료되지 않았습니다. 노란색으로 강조된 트래커를 평평하고 안정적인 바닥에 몇 초간 내려놓아 주세요.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = 트래커 캘리브레이션을 위해 안정적인 바닥에 내려놓아야 할 때 표시됩니다.
tracking_checklist-TRACKER_ERROR = 오류가 있는 트래커
tracking_checklist-TRACKER_ERROR-desc = 일부 트래커에 오류가 발생했습니다. 노란색으로 강조된 트래커를 다시 시작해 주세요.
tracking_checklist-TRACKER_ERROR-settings_desc = 트래커에서 오류가 보고되어 재시작이 필요할 때 표시됩니다.
tracking_checklist-VRCHAT_SETTINGS = VRChat 설정 구성
tracking_checklist-VRCHAT_SETTINGS-desc = 잘못 구성된 VRChat 설정이 있습니다! 트래킹 품질에 악영향을 줄 수 있습니다.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = VRChat 설정이 트래킹 성능에 영향을 줄 수 있을 때 표시됩니다.
tracking_checklist-VRCHAT_SETTINGS-open = VRChat 경고로 이동
tracking_checklist-UNASSIGNED_HMD = VR 헤드셋이 머리에 할당되지 않음
tracking_checklist-UNASSIGNED_HMD-desc = VR 헤드셋을 머리 트래커로 할당해야 합니다.
tracking_checklist-UNASSIGNED_HMD-settings_desc = VR 헤드셋이 머리에 할당되지 않았을 때 표시됩니다.
tracking_checklist-NETWORK_PROFILE_PUBLIC = 네트워크 프로필 변경
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] 현재 네트워크 프로필이 공용({ $adapters })으로 설정되어 있습니다.
    { -app-name }의 원활한 작동을 위해 권장되지 않는 설정입니다.
    <PublicFixLink>여기에서 해결 방법을 확인하세요.</PublicFixLink>
    *[other] 일부 네트워크 어댑터가 공용으로 설정되어 있습니다:
    { $adapters }
    { -app-name }의 원활한 작동을 위해 권장되지 않는 설정입니다.
    <PublicFixLink>여기에서 해결 방법을 확인하세요.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = 제어판 열기
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = 네트워크 어댑터가 공용으로 설정되어 트래커 연결이 차단될 수 있을 때 표시됩니다.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = 연속 캘리브레이션 설정
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = 연속 캘리브레이션을 활성화하여 6축 IMU의 요 드리프트 줄이기
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = 연속 캘리브레이션이 활성화되지 않았을 때 표시됩니다.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = 연속 캘리브레이션 설정 열기
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = VRChat OSC 트래킹 데이터 활성화
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat이 연결되었지만 머리와 손 트래킹 데이터를 다시 전송하지 않고 있습니다. VRChat 설정에서 OSC 트래킹 데이터 토글을 켜 주세요. <OscTrackingLink>활성화 방법 보기</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = VRChat이 연결되었지만 머리와 손 트래킹 데이터를 반환하지 않을 때 표시됩니다.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = VRChat OSC 설정으로 이동
tracking_checklist-ignore = 무시
preview-recenter_mocap = 모캡 모드 중심 재설정
preview-disable_render = 렌더링 비활성화
preview-disabled_render = 렌더링 비활성화됨
preview-render_mode = 렌더링 모드 변경
preview-reset_camera = 카메라 초기화
preview-tracking = 3D 트래킹 미리 보기
preview-camera_controls = 방향키로 시점을 회전하고 Shift를 누른 채 방향키로 이동합니다. 더하기와 빼기 키로 확대하거나 축소하고 Home 키로 카메라를 초기화합니다.
toolbar-mounting_calibration = 착용 방향 정렬
toolbar-mounting_calibration-pick_method = 장착 캘리브레이션 방식 선택
toolbar-mounting_calibration-default = 신체
toolbar-mounting_calibration-feet = 발
toolbar-mounting_calibration-toes = 발가락
toolbar-mounting_calibration-fingers = 손가락
toolbar-drift_reset = 드리프트 초기화
toolbar-assigned_trackers = 할당된 트래커 { $count }개
toolbar-unassigned_trackers = 할당되지 않은 트래커 { $count }개

## Native app
titlebar-restore = 창 복원
navbar-checklist = 체크리스트
navbar-more = 더보기
navbar-vr_mode = VR 모드
sidebar-skeleton = 3D 스켈레톤
sidebar-skeleton-unavailable = 스켈레톤 미리보기를 사용할 수 없음
sidebar-resize = 오른쪽 패널 크기 조절
settings-sidebar-resize = 설정 메뉴 크기 조절
proportions-preview-resize = 3D 미리보기 크기 조절
sidebar-hide = 오른쪽 패널 숨기기
sidebar-show = 오른쪽 패널 표시
bvh-save_path = BVH 파일 경로
home-connection_group-hid = HID 트래커
home-connection_group-dongle = 동글 #{ $id }
home-no_assigned_trackers-title = 할당된 트래커 없음
home-no_assigned_trackers-description = 이 목록에 표시하려면 트래커를 할당하세요.
tracker-table-column-signal = 핑 / RSSI
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = 최근 무선 텔레메트리 없음
tracker-continuous_calibration-locked = 연속 캘리브레이션 잠금됨
tracking_checklist-FIRMWARE_UPDATE = 트래커 펌웨어 업데이트

## Native settings
settings-section-select = 설정 섹션
settings-host-feature_unavailable = 이 호스트에서는 { $feature } 기능을 사용할 수 없습니다.
settings-host-service_unavailable = 이 호스트는 설정 서비스를 제공하지 않습니다.
settings-profiles-active_badge = 사용 중
settings-profiles-no_active = 활성 프로필 없음
settings-interface-behavior-start_on_boot = 로그인 시 자동 시작
settings-interface-behavior-performance = 성능
settings-interface-behavior-fast_mode = 빠른 모드
settings-interface-behavior-fast_mode-description = 실시간 인터페이스를 더 자주 새로고침합니다.
settings-home-trackers = 트래커 표시
settings-home-trackers-assigned = 할당된 트래커
settings-home-trackers-all = 모든 트래커
settings-keybinds-delay_ms = 지연 시간 (밀리초)
settings-keybinds-edit = 편집
settings-keybinds-empty = 등록된 단축키 동작이 없습니다.
settings-keybinds-record = 단축키 입력
settings-keybinds-unbound = 할당 안 됨
settings-tracking-filtering-description = 떨림 감소와 트래킹 지연 시간 사이의 균형을 조절합니다.
settings-tracking-position_constraints = 위치 및 제약 조건
settings-trackers-calibration_group = 지자기 센서 및 캘리브레이션
settings-trackers-calibration_mode = 캘리브레이션 모드
settings-trackers-drift_compensation = 드리프트 보정
settings-value-seconds = { $label } (초)
settings-resets-delays = 초기화 지연 시간
settings-resets-delays-description = 초기화 전에 자세를 잡을 수 있는 대기 시간입니다.
settings-resets-tap = 탭하여 초기화
settings-resets-tap-description = 지원되는 트래커에서 초기화 제스처를 활성화합니다.
settings-routing-cell-fixed = 고정
settings-routing-cell-na = 해당 없음
settings-routing-output-driver_short = 드라이버
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = 머리 전송
settings-osc-vrchat-send_toes = 발가락 전송
settings-osc-vrchat-use_oscquery = OSCQuery로 검색
settings-osc-vmc-avatar-pick = 아바타 선택 (.vrm 또는 .glb)…
settings-osc-vmc-avatar-clear = 아바타 지우기
settings-osc-vmc-avatar-none = 로드된 VRM 아바타 없음
vrc_config-badge-matches = 일치
vrc_config-badge-muted = 알림 꺼짐
vrc_config-badge-review = 확인 필요
vrc_config-empty = 확인할 설정이 없습니다.
settings-serial-auto = 자동
settings-serial-baud = { $baud } 보드
settings-serial-connect_tracker = USB로 트래커를 연결하고 직렬 포트를 선택하세요.
settings-serial-connection_failed = 직렬 연결 실패
settings-serial-device_disconnected = 선택한 트래커의 연결이 끊어졌습니다.
settings-serial-device_info = 장치 정보
settings-serial-factory_reset-confirm = { $tracker }을(를) 공장 초기화하시겠습니까?
settings-serial-factory_reset-loss = 트래커의 Wi-Fi 정보와 캘리브레이션 데이터가 삭제됩니다.
settings-serial-unavailable = 이 호스트는 시리얼 콘솔을 지원하지 않습니다.
settings-serial-waiting_output = 시리얼 출력을 기다리는 중입니다.
settings-logs-level-all = 모든 레벨
settings-logs-level-trace = 추적
settings-logs-matches_empty = 선택한 레벨과 일치하는 로그 항목이 없습니다.
settings-logs-unavailable = 이 호스트에서는 로그 스트리밍을 사용할 수 없습니다.
settings-config-title = 구성
settings-config-description = 현재 구성을 보거나 구성 파일이 있는 폴더를 엽니다.
settings-config-inspect = 원본 JSON 보기
settings-config-refresh = 원본 JSON 새로 고침
settings-config-hide = JSON 숨기기

## Desktop tray, close guard, and Wave 8 UI
tray-show = { -app-name } 표시
tray-quit = { -app-name } 종료
tray-tooltip = { -app-name } 서버
exit_warning-title = 트래커가 아직 연결되어 있습니다
exit_warning-description = 현재 트래커 { $count }개가 연결되어 있습니다. { -app-name } 종료 시 트래킹이 중지됩니다.
exit_warning-confirm = 그래도 종료
exit_warning-minimize = 트레이로 최소화
exit_warning-cancel = 취소
exit_warning-disable = 트래커가 연결되어 있을 때 다시 경고하지 않기
settings-continuous_calibration-unavailable = 사용 불가
settings-continuous_calibration-use_pose = 포즈 사용
settings-continuous_calibration-reset_pose = 포즈 초기화
settings-continuous_calibration-hide_poses = 휴식 포즈 옵션 숨기기
settings-continuous_calibration-loading = 연속 캘리브레이션 설정을 불러오는 중…
settings-continuous_calibration-settings_unavailable = 연속 캘리브레이션 설정을 사용할 수 없습니다.
settings-continuous_calibration-save_error = 연속 캘리브레이션 설정을 저장하지 못했습니다.
settings-continuous_calibration-debug-report = 진단 보고서
settings-continuous_calibration-debug-copied = 복사됨
settings-continuous_calibration-debug-copy_requested = 복사 요청됨
settings-continuous_calibration-debug-copy_failed = 복사할 수 없습니다. 보고서를 선택하여 직접 복사하세요.
settings-continuous_calibration-debug-no_corrections = 보고된 트래커 보정 데이터가 없습니다.
settings-continuous_calibration-recorder-get_into_position = 자세를 취하세요
settings-continuous_calibration-recorder-cancelled = 포즈 기록이 취소되었습니다.
settings-continuous_calibration-recorder-unavailable = 포즈 기록을 사용할 수 없습니다.
settings-continuous_calibration-recorder-already_running = 포즈 기록이 이미 진행 중입니다.
settings-continuous_calibration-recorder-start_error = 포즈 기록을 시작할 수 없습니다.
settings-continuous_calibration-recorder-cancel_error = 포즈 기록을 취소할 수 없습니다.
tracking_checklist-checking = 트래킹 설정 확인 중…
tracking_checklist-status-checking = 확인 중
tracking_checklist-status-clear = 조치 필요 없음
tracking_checklist-status-required = 필수
tracking_checklist-status-blocked = 이전 단계에 의해 차단됨
tracking_checklist-status-warning = 권장
tracking_checklist-muted_session = 이번 세션 동안 무시됨
tracking_checklist-muted_permanent = 영구 무시됨
tracking_checklist-mute_session = 이번 세션 동안 무시
tracking_checklist-mute_permanent = 영구 무시
tracking_checklist-muted_steps = 무시된 단계 ({ $count })
tracking_checklist-muted_empty = 무시된 단계가 없습니다.
tracking_checklist-permanent_unavailable = 영구 무시는 사용할 수 없습니다. 세션 무시는 세션이 끝날 때까지 유지됩니다.
tracking_checklist-error-open_network = 네트워크 설정을 열 수 없습니다.
tracking_checklist-error-run_action = 이 작업을 실행할 수 없습니다.
tracking_checklist-error-save_mute = 이 체크리스트 무시 설정을 저장할 수 없습니다.
vr_mode-unavailable_count = 사용 불가: { $count }
vr_mode-status_summary = 트래커 상태 요약
onboarding-assign_trackers-update_error = 트래커 할당을 업데이트할 수 없습니다.
onboarding-assign_trackers-stale = 트래커 또는 현재 프로필이 변경되었습니다. 트래커를 다시 선택하세요.
onboarding-assign_trackers-replace_title = { $part }에 할당된 트래커를 교체하시겠습니까?
onboarding-assign_trackers-replace_desc = { $tracker }의 할당이 해제됩니다.
onboarding-assign_trackers-replace_confirm = 트래커 교체
onboarding-assign_trackers-changed = 할당된 트래커가 변경되었습니다. 신체 부위를 다시 선택하세요.
onboarding-assign_trackers-reset_desc = 할당된 모든 트래커의 할당이 해제됩니다.
onboarding-save_error = 설정을 저장할 수 없습니다. 다시 시도하세요.
onboarding-confirm_error = 설정 확인 창을 열 수 없습니다.
onboarding-wifi-unavailable = 이 세션에서는 USB Wi-Fi 설정을 사용할 수 없습니다.
onboarding-wifi-generic_error = USB를 통해 트래커를 구성할 수 없습니다.
onboarding-wifi-password_min = 8바이트 이상 입력하거나, 개방형 네트워크인 경우 비밀번호를 비워 두세요.
calibration-unit-metric = 미터법 (cm)
calibration-unit-imperial = 야드파운드법 (ft, in)
calibration-height-measure_vr = VR에서 측정
calibration-height-measured = 키가 측정되어 적용되었습니다.
calibration-height-no_progress = 키 캘리브레이션을 요청했습니다. 아직 실시간 진행 상황이 보고되지 않았습니다.
calibration-height-manual = 키 직접 입력
calibration-height-feet = 피트
calibration-height-inches = 인치
calibration-height-cm = 센티미터
calibration-height-apply = 키 적용
calibration-height-unavailable = 이 세션에서는 입력한 키를 적용할 수 없습니다.
calibration-height-devices_required = VR에서 키를 측정하려면 헤드셋과 위치 추적이 가능한 컨트롤러를 하나 이상 연결하세요.
calibration-height-replace_title = 사용자 지정 신체 비율을 교체하시겠습니까?
calibration-height-replace_desc = 키에 맞춰 비율을 조정하면 사용자 지정 본 길이가 키 기반 기본 비율로 대체됩니다.
calibration-height-replace_confirm = 비율 교체
calibration-height-apply_error = 키를 적용할 수 없습니다.
calibration-height-start_error = 키 캘리브레이션을 시작할 수 없습니다.
calibration-height-cancel_error = 키 캘리브레이션을 취소할 수 없습니다.
calibration-height-standing = 서 있을 때의 키
calibration-height-eye = 서 있을 때의 눈높이
calibration-height-estimated = 추정값
calibration-height-manual_source = 직접 입력
calibration-height-measured_source = VR에서 측정
calibration-height-unknown = 출처 알 수 없음
calibration-height-from_skeleton = 스켈레톤 기준
calibration-height-tip = 조정한 값은 자동으로 저장됩니다. 크기를 다시 조절하기 전까지 뼈 길이는 바뀌지 않습니다.
calibration-height-clear = 서 있을 때의 키 지우기
calibration-height-save = 표시된 값 저장
calibration-height-scale_standing = 서 있을 때의 키에 맞춰 크기 조절
calibration-height-scale_eye = 눈높이에 맞춰 크기 조절
calibration-height-scale_warning = 서 있을 때의 키에 맞춰 뼈 길이를 초기화합니다. 측정하거나 직접 입력한 눈높이는 그대로 유지됩니다.
calibration-height-reset_title = 뼈 길이를 초기화할까요?
calibration-height-eye_saved = 눈높이를 측정했습니다. 뼈 길이는 바뀌지 않았습니다.
calibration-height-skeleton = 골격 높이
calibration-height-macro_hip = Hip height
calibration-height-macro_hip_hint = Shifts length between legs and torso while keeping eye height fixed.
calibration-height-macro_knee = Knee height
calibration-height-macro_knee_hint = Shifts knee position while keeping total leg length fixed.
calibration-height-eye_details = Eye height & calibration
calibration-height-eye_locked = Standing height is saved for reference. Your skeleton follows your saved eye height.
calibration-height-use_standing_estimate = Use standing height estimate
calibration-height-eye_mismatch = Skeleton eye height ({ $skeletonCm } cm) differs from saved eye height ({ $eyeCm } cm).
calibration-height-match_eye = Match skeleton to eye height
calibration-height-adopt_skeleton_eye = 스켈레톤 눈높이 사용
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
calibration-autobone-keep_skeleton = 골격 높이 유지
calibration-autobone-keep_desc = 이 옵션을 끄면 움직임을 바탕으로 눈높이를 추정합니다. 서 있을 때의 키는 그대로 유지됩니다.
calibration-autobone-eye_updated = 적용을 누르면 추정한 눈높이 { $heightCm }cm가 저장됩니다.
calibration-autobone-eye_fallback = 움직임이 부족해 눈높이를 추정할 수 없어 기존 값을 유지했습니다.
calibration-proportions-grouped = 그룹 / 비율
calibration-proportions-precise = 정밀 길이
calibration-proportions-adjust_ratios = 비율 조정: { $group }
calibration-proportions-ratios_desc = 비율을 변경하면 이 그룹의 전체 길이를 유지한 채 다른 부위의 길이가 재분배됩니다.
calibration-proportions-reset_title = 신체 비율을 초기화하시겠습니까?
calibration-proportions-reset_desc = 사용자 지정 본 길이가 설정된 키에 맞는 기본값으로 대체됩니다.
calibration-proportions-reset_button = 기본값으로 초기화…
calibration-proportions-import = JSON 가져오기…
calibration-proportions-export = JSON 내보내기…
calibration-proportions-empty = 현재 프로필에 보고된 신체 측정 데이터가 없습니다.
calibration-proportions-grouped_hint = 그룹의 전체 길이나 각 부위 간의 비율을 조정하세요.
calibration-proportions-precise_hint = 각 측정값을 센티미터 단위로 입력하세요.
calibration-proportions-editing_unavailable = 이 세션에서는 측정값 편집을 사용할 수 없습니다.
calibration-proportions-save_error = 이 측정값을 저장할 수 없습니다.
calibration-proportions-reset_error = 신체 비율을 초기화할 수 없습니다.
calibration-proportions-import_error = body-proportions.json을 가져올 수 없습니다.
calibration-proportions-export_error = body-proportions.json을 내보낼 수 없습니다.
calibration-proportions-export_title = 신체 비율 내보내기
calibration-proportions-export_format = 내보내기 형식
calibration-proportions-export_format_current = 현재 골격
calibration-proportions-export_format_v21 = v21 (이전 형식)
calibration-proportions-export_saved = { $path }에 저장했습니다.
calibration-proportions-import_applied = 신체 비율을 적용했습니다.
calibration-proportions-import_converted = 신체 비율을 변환하여 적용했습니다. 이전 형식의 머리, 컨트롤러 및 트래커 오프셋에는 대응하는 항목이 없어 현재 골격의 형상을 사용합니다.
calibration-proportions-export_v21_note = v21은 허리 구간과 발목 높이를 이전 형식의 길이로 합칩니다. 개별 허리 비율과 발목 회전축은 보존되지 않습니다.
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
calibration-autobone-unavailable_desc = 1단계 서버 재작성 호환 계층에서는 AutoBone 사용 가능 여부만 보고할 수 있으며, AutoBone을 실행하지는 않습니다. 포즈 기록과 전체 다중 에포크 최적화는 2단계에 구현될 예정입니다.
calibration-autobone-alternative = 키를 기준으로 스켈레톤 비율을 조정하거나 각 측정값을 수동으로 조정하세요.
calibration-autobone-scaled = 키 기준 비율 조정
calibration-autobone-readiness-title = 트래커 준비 상태
calibration-autobone-intro = 무릎 방향이 잘못됐다면 먼저 장착 방향을 보정하세요. 키 설정이 틀리면 추정값도 달라집니다.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = 필수 트래커가 모두 데이터를 전송 중이며 기록을 시작할 수 있습니다.
calibration-autobone-readiness-not_ready = AutoBone을 사용하려면 활성화된 VR 헤드셋 또는 머리 트래커(Driver / OSC), 몸통 트래커, 양쪽 허벅지 및 종아리 트래커가 필요합니다. VMC 스켈레톤은 제외됩니다.
calibration-autobone-readiness-head_pos = 머리 위치
calibration-autobone-readiness-head_rot = 머리 회전
calibration-autobone-readiness-torso = 몸통 트래커
calibration-autobone-readiness-legs = 허벅지 및 종아리
calibration-autobone-readiness-paused = AutoBone을 시작하기 전에 트래킹을 재개하세요.
calibration-autobone-readiness-busy = 먼저 키 측정이나 장착 방향 캘리브레이션이 완료될 때까지 기다려 주세요.
calibration-autobone-preserve_height-label = 현재 키 유지
calibration-autobone-preserve_height-desc = 기본적으로 설정된 키를 고정합니다. 이 옵션을 끄면 기록된 동작이 키를 충분히 제약할 때 AutoBone이 키도 함께 추정합니다.
calibration-autobone-guide-title = 기록 단계 (40초)
calibration-autobone-guide-step_1 = 1. 똑바로 서서 4초 동안 정면을 바라보세요.
calibration-autobone-guide-step_2 = 2. 양쪽 발바닥을 바닥에 붙인 채 가볍게 스쿼트를 하세요. 양쪽 무릎을 향해 번갈아 손을 뻗은 뒤 다시 스쿼트를 하세요.
calibration-autobone-guide-step_3 = 3. 처음 자세로 돌아가 타이머가 끝날 때까지 가만히 서세요.
calibration-autobone-start = 기록 시작
calibration-autobone-recording-title = 동작 기록 중
calibration-autobone-cue-timer = { $seconds }초 남음
calibration-autobone-recording-knees = 무리가 가지 않는 깊이로 스쿼트를 두 번 하세요. 매번 똑바로 일어서세요.
calibration-autobone-recording-left = 몸을 왼쪽으로 살짝 돌려 왼쪽 무릎을 향해 손을 뻗으세요. 다시 똑바로 서세요.
calibration-autobone-recording-right = 몸을 오른쪽으로 살짝 돌려 오른쪽 무릎을 향해 손을 뻗으세요. 다시 똑바로 서세요.
calibration-autobone-recording-lower = 무리가 없다면 엉덩이를 조금 더 낮춘 뒤 똑바로 서세요.
calibration-autobone-recording-repeat = 발뒤꿈치를 바닥에 붙인 채 가볍게 스쿼트를 두 번 더 하세요.
calibration-autobone-recording-return = 지금 처음 자세로 돌아가세요. 일찍 종료하더라도 가만히 서세요.
calibration-autobone-recording-phase-startNeutral = 똑바로 서서 정면을 바라보세요.
calibration-autobone-recording-phase-endNeutral = 기본 자세로 돌아와 움직이지 말고 유지하세요…
calibration-autobone-recording-timer = { $elapsed } / { $total }초
calibration-autobone-recording-frames = 동기화된 프레임 { $frames }개
calibration-autobone-recording-coverage = 머리 ΔY { $hmdCm } cm · 무릎 굽힘 { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = 조기 종료
calibration-autobone-processing-title = 신체 비율 최적화 중
calibration-autobone-processing-step = 반복 { $step } / { $total } · 발목 RMS { $rmsCm } cm
calibration-autobone-review-title = AutoBone 추정 결과 검토
calibration-autobone-review-weak = 일부 길이는 일반적인 비율을 따르거나 허용 범위의 한계에 도달했습니다. 실제와 다르면 키와 장착 방향을 확인한 뒤 다시 기록하세요.
calibration-autobone-review-subtitle = 발이 덜 미끄러질수록 이번 동작에 더 잘 맞습니다. 적용하기 전에 길이를 확인하세요. 아직 프로필은 변경되지 않았습니다.
calibration-autobone-review-contact = 추정된 발목 위치가 달라졌습니다. 두 발이 계속 제자리에 있었다면 각 부위의 새 길이를 확인하고 적용하세요. 발을 옮겼다면 다시 기록하세요.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = 순수 FK 발 미끄러짐 (이번 기록)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = 추정 발목 이동량 (고정 발목 높이 모델)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = 기록 범위
calibration-autobone-metric-samples-value = 유효 { $usable } / { $total } 프레임 · 척추 구간 { $bands }개
calibration-autobone-height-updated = 추정 키: { $heightCm } cm (적용 시 함께 저장됩니다).
calibration-autobone-height-fallback = 이번 기록이 눈높이를 충분히 제약하지 않아 현재 키를 그대로 유지했습니다.
calibration-autobone-support-dataDriven = 데이터 기반
calibration-autobone-support-bandCoupled = 구간 결합
calibration-autobone-support-priorGuided = 사전 정보 기반
calibration-autobone-support-clamped = 범위 제한
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = 비율 적용
calibration-autobone-redo = 다시 기록
calibration-autobone-discard = 버리기
calibration-autobone-applied = AutoBone 비율이 프로필에 적용되었습니다.
calibration-autobone-retry = 다시 시도
calibration-autobone-dismiss = 닫기
calibration-autobone-action_error = 해당 AutoBone 작업을 완료할 수 없습니다.
calibration-autobone-failure-title = AutoBone을 완료할 수 없음
calibration-autobone-failure-WorkerUnavailable = AutoBone 백그라운드 워커를 사용할 수 없습니다.
calibration-autobone-failure-MissingTrackers = 기록 중 필요한 머리, 몸통 또는 다리 트래커의 데이터 전송이 중단되었습니다.
calibration-autobone-failure-InterruptedByReset = 스켈레톤 초기화로 인해 기록이 중단되었습니다.
calibration-autobone-failure-InterruptedByPause = 트래킹이 일시 정지되어 기록이 중단되었습니다.
calibration-autobone-failure-InterruptedByConfigChange = 프로필 설정이나 트래커 할당이 변경되어 AutoBone이 중단되었습니다.
calibration-autobone-failure-SourceChanged = 기록 중 하나 이상의 트래커 소스가 변경되었거나 다시 연결되었습니다.
calibration-autobone-failure-HmdTrackingUnstable = 헤드셋 트래킹이 예기치 않게 튀었습니다. 트래킹 안정성을 확인한 후 다시 시도하세요.
calibration-autobone-failure-InsufficientData = 충분한 동기화 프레임이 수집되지 않았습니다.
calibration-autobone-failure-InsufficientMovement = 스쿼트, 무릎 굽힘 또는 몸통 움직임이 충분히 감지되지 않았습니다.
calibration-autobone-failure-HighResidual = 추정한 신체 비율과 기록된 동작 사이의 오차가 충분히 줄지 않았습니다. 입력한 키와 스트랩 착용 상태를 확인하세요.
calibration-autobone-failure-FkRegression = 새 길이로 계산한 발 미끄러짐이 이전보다 커졌습니다. 입력한 키와 스트랩 착용 상태를 확인하세요.
calibration-autobone-failure-InfeasibleBounds = 기록된 기하 구조가 신체 본 길이 제한과 충돌합니다.
calibration-autobone-failure-NumericalFailure = 최적화 중 불안정한 수치 값이 발생했습니다.
calibration-autobone-failure-Cancelled = AutoBone 캘리브레이션이 취소되었습니다.
calibration-autobone-failure-WorkerFailed = AutoBone 백그라운드 워커가 예기치 않게 실패했습니다.
calibration-mounting-blocker-full_reset = 장착 방향 캘리브레이션을 시작하기 전에 똑바로 서서 정면을 바라본 상태로 전체 초기화를 실행하세요.
calibration-mounting-blocker-no_trackers = 장착 방향 캘리브레이션을 하기 전에 활성 트래커를 하나 이상 연결하고 할당하세요.
calibration-mounting-blocker-positional_head = 스텝 장착 캘리브레이션을 사용하려면 위치 추적이 가능한 헤드셋 또는 머리 트래커가 필요합니다.
calibration-mounting-auto_hint = 카운트다운을 시작하고 끝날 때까지 자세를 유지하세요.
calibration-mounting-fingers = 손목을 곧게 펴고 손가락이 팔뚝과 일직선이 되도록 뻗으세요.
calibration-mounting-toes = 발가락을 구부리지 말고 곧게 펴서 바닥에 붙이세요.
glove_calibration-title = 장갑 캘리브레이션
glove_calibration-prepare = 먼저 전체 초기화를 실행하고 손가락 트래커의 장착 방향을 보정하세요. 다음 두 단계 모두 트래킹 중인 모든 손을 사용합니다.
glove_calibration-trackers = 같은 손에 손목 트래커 1개와 손가락 트래커 1개 이상을 연결하세요. 각 트래커의 할당과 트래킹 상태를 확인하세요.
glove_calibration-open-hint = 1/2단계. 손을 펼치고 손가락을 곧게 펴세요. 카운트다운이 끝날 때까지 움직이지 마세요.
glove_calibration-open = 손을 편 자세 기록
glove_calibration-fist-hint = 2/2단계. 주먹을 쥐고 카운트다운이 끝날 때까지 유지하세요. 이 단계가 끝나면 캘리브레이션이 저장됩니다.
glove_calibration-fist = 주먹 쥔 자세 기록 및 저장
glove_calibration-clear-hint = 이 프로필에 저장된 양손의 장갑 캘리브레이션을 삭제할까요? 두 자세를 모두 다시 기록해야 합니다.
glove_calibration-clear = 캘리브레이션 삭제
glove_calibration-cleared = 장갑 캘리브레이션을 삭제했습니다.
glove_calibration-saved = 장갑 캘리브레이션을 적용했습니다. 임시 트래커에서는 이번 세션 동안만 유지됩니다.
glove_calibration-recapture = 손을 편 자세를 다시 기록하세요. 두 자세 모두 같은 트래커를 사용하세요.
glove_calibration-bend = 손가락이 충분히 구부러지지 않았습니다. 주먹을 더 꽉 쥐고 다시 시도하세요.
calibration-mounting-front = 정면
calibration-mounting-side = 측면
calibration-mounting-feet_detail = 발 확대
calibration-mounting-alignment = 정면을 바라보세요. 두 발을 골반 너비로 벌리고 무릎도 같은 간격으로 유지하세요. 무릎은 발끝과 같은 방향을 향하게 하세요.
calibration-mounting-live = 내 자세
calibration-mounting-step_hint = 시작하기 전에 정면을 보고 가만히 서 있으세요. 앞으로 한 걸음 똑바로 내디딘 후 멈춰서 트래커 방향이 계산되는 동안 움직이지 마세요.
calibration-mounting-step_start = 스텝 장착 캘리브레이션 시작
calibration-mounting-step_canceled = 스텝 장착 캘리브레이션이 취소되었습니다.
calibration-mounting-step_no_progress = 스텝 장착 캘리브레이션을 요청했습니다. 아직 실시간 진행 상황이 보고되지 않았습니다.
calibration-mounting-manual-no_orientation = 보고된 방향 없음
calibration-mounting-manual-hint = 방향이 선택된 상태에서 화살표 키를 사용하거나 사용자 지정 각도를 입력하세요.
calibration-mounting-manual-gamepad_hint = 화살표 키 또는 십자 패드(D-pad)로 방향을 선택한 다음 확인을 눌러 적용하세요.
calibration-mounting-manual-custom_yaw = 사용자 지정 요 각도(도)
calibration-mounting-manual-apply = 장착 방향 적용
calibration-mounting-manual-keep = 자세 및 걸음 보정 시 이 방향 유지
calibration-mounting-manual-fixed = 방향 고정
calibration-mounting-manual-unfixed = 고정되지 않음
calibration-mounting-manual-fixed_hint = 자세 및 스텝 장착 보정에서 이 트래커를 건너뜁니다.
calibration-mounting-manual-unfixed_hint = 자세 또는 스텝 장착 보정 시 이 방향이 업데이트될 수 있습니다.
calibration-mounting-manual-assign_first = 장착 방향을 편집하려면 먼저 신체 부위에 할당하세요.
calibration-mounting-manual-lock_current = 현재 방향 고정
calibration-mounting-manual-unlock = 고정 해제
calibration-mounting-manual-unavailable = 이 세션에서는 장착 방향을 변경할 수 없습니다.
calibration-mounting-manual-save_error = 장착 방향을 저장할 수 없습니다.
calibration-mounting-select_error = 장착 방향 설정 방식을 선택할 수 없습니다.
tracker-detail-unavailable = 트래커를 더 이상 사용할 수 없습니다
tracker-detail-hardware_radio = 하드웨어 및 무선
tracker-detail-voltage = 배터리 전압
tracker-detail-charging = 충전 중
tracker-detail-rssi = 신호 강도 (RSSI)
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = 먼저 트래커 설정에서 지자기 센서 사용을 활성화하세요.
tracker-detail-save_offset = 오프셋 저장
tracker-detail-forget_unavailable = Wi-Fi 장치 연결 해제를 사용할 수 없습니다.
tracker-detail-extra_unavailable = 추가 트래커 제어 기능을 사용할 수 없습니다.
tracker-detail-info_error = 트래커 정보를 불러올 수 없습니다.
tracker-detail-telemetry_error = 트래커 텔레메트리 데이터를 불러올 수 없습니다.
dongle-detail-unavailable = 동글을 더 이상 사용할 수 없습니다
dongle-detail-save_name = 이름 저장
dongle-detail-rename_unavailable = 이 동글의 이름을 변경할 수 없습니다.
dongle-detail-info_error = 동글 정보를 불러올 수 없습니다.
dongle-detail-paired_unavailable = 페어링된 트래커 세부 정보를 사용할 수 없습니다.
dongle-detail-telemetry_error = 수신기 텔레메트리 데이터를 불러올 수 없습니다.
dongle-detail-tracker_details = 트래커 세부 정보
firmware-update-title = 펌웨어 업데이트
firmware-update-description = Wi-Fi 또는 USB를 통해 호환되는 트래커를 업데이트합니다. 업데이트가 완료될 때까지 전원을 켜고 연결 상태를 유지하세요.
firmware-update-unavailable = 이 호스트에서는 펌웨어 업데이트를 사용할 수 없습니다.
firmware-update-available = 사용 가능한 업데이트
firmware-update-checking = 연결된 트래커의 호환 릴리스를 확인하는 중…
firmware-update-none = 연결된 트래커에 사용할 수 있는 호환 업데이트가 없습니다.
firmware-update-local_file = 로컬 펌웨어 선택 (.bin)…
firmware-update-local_selected = 선택된 이미지: { $name }
firmware-update-unknown_version = 알 수 없는 버전
firmware-update-version_change = { $current } → { $available }
firmware-update-queue_selected = 선택한 업데이트 대기열에 추가
firmware-update-queue_title = 업데이트 대기열
firmware-update-retry = 다시 시도
firmware-transport-ota = ESP OTA (TCP 포트 { $port })
firmware-transport-serial = 시리얼 ({ $port })
firmware-stage-queued = 대기 중
firmware-stage-downloading = 펌웨어 다운로드 중
firmware-stage-connecting = 연결 중
firmware-stage-authenticating = 인증 중
firmware-stage-waiting-for-bootloader = 부트로더 대기 중
firmware-stage-uploading = 업로드 중
firmware-stage-verifying = 펌웨어 검증 중
firmware-stage-rebooting = 트래커 재부팅 중
firmware-stage-provisioning = Wi-Fi 설정 중
firmware-stage-complete = 완료
firmware-stage-failed = 실패
firmware-tool-intro = 트래커의 보드와 IMU에 맞는 펌웨어를 빌드하거나 선택한 후 지원되는 연결 방식을 통해 플래시하세요.
firmware-tool-unavailable = 이 호스트에서는 펌웨어 빌드 및 플래시를 사용할 수 없습니다.
firmware-tool-step-configure = 구성
firmware-tool-step-build = 빌드
firmware-tool-step-target = 장치 선택
firmware-tool-step-flash = 플래시
firmware-tool-current = (현재)
firmware-tool-board_imu = 보드 및 IMU
firmware-tool-loading_sources = 펌웨어 소스를 불러오는 중…
firmware-tool-reload_sources = 펌웨어 소스 다시 불러오기
firmware-tool-no_sources = 사용 가능한 펌웨어 소스가 없습니다.
firmware-tool-choose_source = 펌웨어 소스 선택
firmware-tool-choose_board = 보드 선택
firmware-tool-choose_imu = IMU 선택
firmware-tool-build_button = 펌웨어 빌드
firmware-tool-select_local_bin = 로컬 .bin 이미지 선택…
firmware-tool-back_configure = 구성으로 돌아가기
firmware-tool-retry_build = 빌드 다시 시도
firmware-tool-choose_device = 장치 선택
firmware-tool-built_image = 빌드된 이미지: { $label }
firmware-tool-no_targets = 호환되는 대상을 찾을 수 없습니다. USB로 보드를 연결하거나 OTA 지원 트래커의 전원을 켜세요.
firmware-tool-boot_button_hint = 플래싱 전에 부트 버튼을 사용해 보드를 부트로더 모드로 전환하세요.
firmware-tool-unknown_board_hint = 이 포트에서는 보드 유형을 감지할 수 없습니다. 연결된 보드가 이미지와 일치하는지 확인하세요.
firmware-tool-wifi_after_flash = 플래싱 후 Wi-Fi 설정
firmware-tool-wifi_usb_hint = Wi-Fi 자격 증명은 빌드 서비스가 아닌 USB를 통해 트래커로 전송됩니다.
firmware-tool-keep_powered = 플래싱하는 동안 장치의 전원과 연결을 유지하세요.
firmware-tool-change_config = 구성 변경
firmware-tool-flash_wifi = Wi-Fi로 플래싱
firmware-tool-flash_usb = USB로 플래싱
firmware-tool-retry_flash = 플래싱 다시 시도
firmware-tool-build_another = 다른 이미지 빌드

# Diagnostic charts

charts-history_window = 기록 구간
charts-now = 현재
charts-no_samples = 이 구간에 샘플 데이터가 없습니다
charts-latest_samples = 최신 샘플
charts-seconds_ago = { $seconds }초 전
charts-telemetry_unavailable = 실시간 텔레메트리를 사용할 수 없습니다
charts-telemetry_waiting = 트래커 텔레메트리 대기 중
charts-receiver_unavailable = 수신기 텔레메트리를 사용할 수 없습니다
charts-receiver_waiting = 수신기 텔레메트리 대기 중
charts-rotation_euler = { $label } (오일러 각)
charts-gyro_mag = 자이로스코프 / 지자기 센서
charts-radio_rssi_loss = 무선 RSSI / 손실
charts-min_max = 최소/최대
charts-series_loss = 손실
charts-column_gap = 간격
charts-packet_gaps = 패킷 간격 및 손실
charts-no_receiver_history = 수신기 기록 없음
charts-no_gaps = 이 구간에서 관찰된 간격이 없습니다
charts-gaps_summary = 이 구간에서 간격 { $count }건 · 짧은 막대: 지연 · 긴 막대: 손실
charts-packets_dropped = { $count }개 손실
charts-no_confirmed_loss = 확인된 패킷 손실 없음
charts-gap_timeline_label = 패킷 간격 타임라인입니다. 방향키를 사용하여 이벤트를 확인하세요.
charts-observed_outage = 관찰된 중단
tracker-detail-assign_error = 트래커 할당을 변경할 수 없습니다.
tracker-detail-mag_error = 지자기 센서 사용 설정을 변경할 수 없습니다.
tracker-detail-offset_error = 본 오프셋을 저장할 수 없습니다.
tracker-detail-forget_error = Wi-Fi 트래커를 제거할 수 없습니다.
tracker-detail-mag_unsupported = 이 트래커에는 지자기 센서가 없습니다.
dongle-detail-rename_error = 동글의 이름을 변경할 수 없습니다.
calibration-mounting-calibrate_error = 장착 방향을 캘리브레이션할 수 없습니다.
calibration-mounting-full_reset_error = 전체 초기화를 실행할 수 없습니다.
calibration-mounting-countdown = 장착 방향 카운트다운
calibration-mounting-stand_upright_hint = 누르기 전에 똑바로 서서 정면을 바라보세요.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = 기본값으로 초기화
preview-enable_render = 렌더링 활성화
preview-hidden_click_to_enable = 클릭하여 3D 미리보기 다시 켜기
tracker-rotation-raw = 원본 회전
tracker-rotation-output = 출력 회전
tracker-settings-model_preview-hide = 숨기기
tracker-settings-model_preview-show = 3D 미리보기 표시
widget-skeleton_visualizer-pause = 일시 정지
widget-skeleton_visualizer-resume = 재개
onboarding-assign_trackers-undo = 실행 취소
onboarding-assign_trackers-reset_confirm_count = 할당된 트래커 { $count }개의 할당이 모두 해제됩니다. 직후에 실행 취소할 수 있습니다.
onboarding-assign_trackers-reset_undone = 이전 할당이 복원되었습니다.

# SlimeVR Config Import & Serial Console Controls
official-import-title = SlimeVR에서 가져오기
official-import-description = 신체 비율, 트래커 할당과 장착 방향, 연속 보정 사용 여부, OSC/VMC 출력 설정을 가져옵니다. SlimeVR v21(독립 실행형 또는 Steam 버전)은 vrconfig.yml을, v22 독립 실행형은 global.json이 있는 설정 폴더를 지정하세요.
official-import-rescan = 다시 스캔
official-import-choose_file = 파일 선택…
official-import-file_too_large = 선택한 설정 파일이 너무 커서 읽을 수 없습니다.…
official-import-mode-new_profile = 새 프로필로 가져오기
official-import-mode-new_profile_desc = 현재 사용 중인 프로필을 덮어쓰지 않고 별도의 가져온 프로필을 만들어 전환합니다.
official-import-profile_name = 새 프로필 이름
official-import-profile_name_placeholder = 가져옴
official-import-detected_heading = 감지된 SlimeVR 설정
official-import-detected_scanning = 표준 SlimeVR 설정 폴더를 스캔하는 중…
official-import-detected_empty = 표준 위치에서 SlimeVR 설정 폴더를 찾지 못했습니다. vrconfig.yml 또는 v22 JSON 파일을 선택하거나 아래에 폴더 경로를 입력하세요.
official-import-badge-classic = vrconfig.yml (형식 { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = 가져오기
official-import-path_placeholder = vrconfig.yml 또는 SlimeVR v22 설정 폴더 경로…
official-import-import_path = 경로 가져오기
official-import-summary-height = 키 { $heightCm } cm (사용자 지정 본 { $bones }개)
official-import-summary-bones_only = 사용자 지정 본 { $bones }개
official-import-summary-trackers = 트래커 { $assigned }/{ $total }개 할당됨
official-import-result-title = 설정 "{ $settingsProfile }" 및 사용자 "{ $userProfile }"(으)로 가져왔습니다
official-import-serial-autoscroll = 자동 스크롤
official-import-serial-copy = 복사
official-import-serial-copied = 복사됨
official-import-serial-set_wifi = Wi-Fi 설정…
official-import-serial-wifi_title = 트래커 Wi-Fi 설정
official-import-serial-wifi_desc = 연결된 ESP 트래커로 USB 시리얼을 통해 Wi-Fi 네트워크 자격 증명을 전송합니다.
official-import-serial-wifi_ssid = 네트워크 SSID
official-import-serial-wifi_password = 비밀번호

# First-close tray choice & desktop preferences
tray_first_close-title = { -app-name }을(를) 닫으시겠습니까?
tray_first_close-description = { -app-name } 창을 닫을 때의 동작을 선택하세요. 나중에 설정 → 동작 → 닫기 동작에서 변경할 수 있습니다.
tray_first_close-minimize = 트레이로 최소화
tray_first_close-quit = { -app-name } 종료
tray_first_close-remember = 내 선택 기억하기
settings-interface-behavior-close_behavior = 닫기 동작
settings-interface-behavior-close_behavior-description = 기본 창 닫기 버튼을 클릭했을 때의 동작을 선택합니다.
settings-interface-behavior-close_behavior-ask = 매번 묻기
settings-interface-behavior-close_behavior-minimize = 트레이로 최소화
settings-interface-behavior-close_behavior-quit = 바로 종료
settings-sidebar-about = 정보
settings-sidebar-about_updates = 정보 및 업데이트
settings-about-description = 프로젝트 정보, 앱 업데이트, 빌드 정보, 면책 조항 및 라이선스입니다.
settings-about-project = 프로젝트
settings-about-build_time = 빌드 시간
settings-about-git_sha = 빌드 커밋 (SHA)
settings-about-disclaimer-title = 면책 조항
settings-about-disclaimer-body = { -app-name }는 SlimeVR Server를 수정하여 재작성하고 다른 이름으로 배포하는 버전입니다. 제3자가 개발한 버전으로, SlimeVR과 제휴 관계가 없으며 SlimeVR의 지원이나 승인을 받지 않습니다. SlimeVR은 이 버전의 문제에 책임을 지지 않습니다. 문제는 이 프로젝트에 보고해 주세요. 모든 관련 명칭과 상표는 각 소유자에게 있습니다.
settings-interface-behavior-gamepad_navigation = 게임패드 탐색
settings-interface-behavior-gamepad_navigation-description = 연결된 게임패드로 { -app-name } 인터페이스를 탐색할 수 있도록 허용합니다.
settings-sidebar-maintenance = 부가 기능 유지 관리
settings-maintenance-description = SteamVR 드라이버, 컨트롤러 단축키 및 유지 관리 도구를 관리합니다.
settings-maintenance-driver-title = SteamVR OpenVR 드라이버
settings-maintenance-driver-update_failed_title = SteamVR OpenVR 드라이버 등록 실패
settings-maintenance-driver-update_running = SteamVR을 종료하고 ‘{ firmware_tool-retry }’를 선택하여 { -app-name } 버전에 맞는 드라이버를 설치하세요.
settings-maintenance-driver-update_missing = SteamVR 설정을 찾지 못했습니다. SteamVR을 한 번 실행한 뒤 종료하고 ‘{ firmware_tool-retry }’를 선택하면 { -app-name }에서 드라이버를 등록할 수 있습니다.
settings-maintenance-driver-update_failed = { -app-name }에서 SteamVR 드라이버를 업데이트하지 못했습니다.
settings-maintenance-driver-update_ignore = 무시
settings-maintenance-driver-update_ignore_hint = 지금 SteamVR이 필요하지 않다면(예: 스탠드얼론 헤드셋에서 OSC 사용) ‘{ settings-maintenance-driver-update_ignore }’를 선택해 드라이버 등록을 건너뛸 수 있습니다. 나중에 { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }에서 수동으로 등록할 수 있습니다.
settings-maintenance-driver-description = 관리자 권한 없이 번들된 { -bundled-driver-name } 드라이버를 관리하고 { -bundled-driver-name }와(과) SlimeVR 드라이버 간에 전환합니다.
settings-maintenance-steamvr-runtime = SteamVR 런타임
settings-maintenance-driver-rust = 번들 드라이버 ({ -bundled-driver-name })
settings-maintenance-driver-official = SlimeVR 드라이버
settings-maintenance-driver-conflict = { -bundled-driver-name } 드라이버와 SlimeVR 드라이버가 모두 활성화되어 있습니다. 가상 트래커가 중복되지 않도록 하나만 선택해 전환하세요.
settings-maintenance-driver-actions = 드라이버 작업
settings-maintenance-driver-actions-description = SteamVR이 현재 실행 중인 경우 SteamVR을 다시 시작한 후 변경 사항이 적용됩니다.
settings-maintenance-driver-register = 등록 및 활성화
settings-maintenance-driver-unregister = 등록 해제
settings-maintenance-driver-registered = 등록됨
settings-maintenance-driver-version_bundled = 번들 v{ $version }
settings-maintenance-driver-version_mismatch = 등록됨 v{ $registered } · 번들 v{ $bundled }
settings-maintenance-driver-register_only = 등록
settings-maintenance-driver-flatpak = 드라이버는 시작 시 네이티브 Steam과 Flatpak Steam 모두에 등록됩니다. 등록을 해제하면 자동 등록이 중지됩니다. 다시 등록하면 자동 등록이 재개됩니다.
settings-maintenance-driver-possible_conflict = { -bundled-driver-name } 드라이버와 SlimeVR 드라이버가 모두 등록되어 있습니다. 트래커가 중복되지 않도록 SteamVR에서 둘 중 하나만 활성화하세요.
settings-maintenance-driver-switch_rust = { -bundled-driver-name } 사용
settings-maintenance-driver-switch_official = SlimeVR 드라이버로 전환
settings-maintenance-state-running = 실행 중
settings-maintenance-state-not_running = 실행 안 됨
settings-maintenance-state-enabled = 활성화됨
settings-maintenance-state-disabled = 비활성화됨
settings-maintenance-state-blocked = 차단됨
settings-maintenance-state-not_installed = 설치되지 않음
settings-maintenance-bindings-title = SteamVR 컨트롤러 단축키
settings-maintenance-bindings-status = 단축키 서비스
settings-maintenance-bindings-autostart = SteamVR 시작 시 자동으로 활성화
settings-maintenance-bindings-autostart-description = SteamVR 컨트롤러 바인딩에서 { -app-name }을(를) 선택하고 정렬, 장착 방향 캘리브레이션, 트래킹 일시 중지에 버튼을 할당하세요.
settings-maintenance-bindings-actions = 고급 진단
settings-maintenance-bindings-start = 시작
settings-maintenance-bindings-stop = 중지
settings-maintenance-bindings-restart = 재시작
settings-maintenance-bindings-disable = 비활성화
settings-maintenance-bindings-state-running = 실행 중
settings-maintenance-bindings-state-waiting_for_steamvr = SteamVR 대기 중
settings-maintenance-bindings-state-stopped = 중지됨
settings-maintenance-bindings-state-disabled = 비활성화됨
settings-maintenance-bindings-state-failed = 실패
settings-maintenance-bindings-retry-paused = 자동 재시도가 중단되었습니다. 다시 시도하려면 단축키 서비스 또는 SteamVR을 재시작하세요.
settings-maintenance-bindings-unresponsive = OpenVR이 응답하지 않습니다. 문제가 계속되면 { -app-name } 앱을 재시작하세요.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR이 실행 중이 아닙니다. SteamVR이 시작되면 단축키가 자동으로 활성화됩니다.
settings-maintenance-bindings-feedback-steamvr_required = 단축키를 수동으로 활성화하려면 먼저 SteamVR을 실행하세요.
settings-maintenance-tools-title = 시스템 유지 관리 도구
settings-maintenance-tools-description = Windows 방화벽 예외 설정 및 ESP USB-to-Serial 드라이버에는 관리자 권한이 필요하며, 백그라운드 권한 상승으로 인한 백신 오탐을 방지하기 위해 별도의 표시되는 콘솔 창에서 실행됩니다.
settings-maintenance-tools-external = 외부 도구
settings-maintenance-tools-external-description = 번들된 대화형 도구 콘솔을 실행하거나 애플리케이션 폴더를 엽니다.
settings-maintenance-tools-open_script = 도구 콘솔 열기
settings-maintenance-tools-open_app_dir = 앱 폴더 열기
settings-maintenance-backup-title = 백업 및 복원
settings-maintenance-backup-mobile_title = 구성 백업
settings-maintenance-backup-description = 프로필, 트래커 할당 및 앱 설정을 이동 가능한 .zip 아카이브로 내보내거나 이전 백업에서 복원합니다.
settings-maintenance-backup-mobile_description = 데스크톱에서 만든 이동 가능한 .zip 백업에서 프로필, 트래커 할당 및 앱 설정을 복원합니다.
settings-maintenance-backup-include_media = VRM 모델 및 사용자 지정 사운드 포함
settings-maintenance-backup-include_media-description = 저장된 VRM 아바타와 사용자 지정 피드백 오디오 파일을 백업에 추가합니다(파일 크기가 커집니다).
settings-maintenance-backup-actions = 구성 아카이브
settings-maintenance-backup-actions-description = 백업을 복원하기 전에 현재 설정의 안전 사본이 자동으로 저장됩니다.
settings-maintenance-backup-export = 백업 내보내기 (.zip)
settings-maintenance-backup-import = 백업 가져오기 (.zip)
settings-maintenance-backup-save_title = 구성 백업 내보내기
settings-maintenance-backup-open_title = 구성 백업 가져오기
settings-maintenance-backup-filter = 구성 백업 (.zip)
settings-maintenance-backup-too_large = 선택한 백업이 { $maxMb } MB 제한을 초과합니다.
settings-maintenance-backup-exported = { $files }개 파일을 { $path }에 내보냈습니다.
settings-maintenance-backup-exported_count = 구성 백업({ $files }개 파일)을 내보냈습니다.
settings-maintenance-backup-import-confirm_title = 구성 백업을 복원할까요?
settings-maintenance-backup-import-confirm_body = 이 백업은 { $date }({ -app-name } { $version })에 생성되었으며 { $files }개 파일(미디어 { $media }개)을 포함합니다. 복원 전에 현재 설정이 자동으로 백업됩니다.
settings-maintenance-backup-import-confirm_action = 백업 복원
settings-maintenance-backup-import-cancel = 취소
settings-maintenance-backup-imported = 백업에서 { $files }개 파일을 복원했습니다. 이전 설정의 안전 사본이 자동으로 저장되었습니다.
settings-maintenance-backup-imported_partial = 백업에서 { $files }개 파일을 복원했지만 일부 로컬 앱 저장소 항목을 복원하지 못했습니다: { $error }. 이전 설정의 안전 사본이 자동으로 저장되었습니다.
settings-maintenance-unregister_all-title = 모든 시스템 통합 등록 해제
settings-maintenance-unregister_all-description = 제거를 준비하기 위해 SteamVR 드라이버 등록 해제, SteamVR 자동 실행 비활성화, 로그인 시 실행 해제 및 안전할 때 Flatpak 호스트 브리지 파일 정리를 수행합니다. 보정, 프로필 및 사용자 데이터는 삭제되지 않습니다.
settings-maintenance-unregister_all-description_login_only = 제거를 준비하기 위해 로그인 시 실행 해제를 수행합니다. 보정, 프로필 및 사용자 데이터는 삭제되지 않습니다.
settings-maintenance-unregister_all-field = 제거 전 정리
settings-maintenance-unregister_all-field-description = 모든 개인 데이터와 프로필을 유지하면서 OS 및 SteamVR 등록을 제거합니다.
settings-maintenance-unregister_all-action = 모든 통합 등록 해제
settings-maintenance-unregister_all-confirm_title = 모든 시스템 통합을 등록 해제할까요?
settings-maintenance-unregister_all-confirm_body = SteamVR OpenVR 드라이버를 등록 해제하고, SteamVR과 함께 시작 및 로그인 시 실행을 끄며, SteamVR이 종료된 경우 Flatpak 호스트 브리지 디렉터리를 제거합니다. 사용자 프로필, 보정 및 개인 데이터는 그대로 유지됩니다.
settings-maintenance-unregister_all-confirm_body_login_only = 로그인 시 실행을 끕니다. 사용자 프로필, 보정 및 개인 데이터는 그대로 유지됩니다.
settings-maintenance-unregister_all-confirm_action = 모두 등록 해제
settings-maintenance-unregister_all-success = 모든 시스템 통합을 등록 해제했습니다. 프로필, 보정 및 개인 데이터는 변경되지 않았습니다.
settings-maintenance-unregister_all-partial = 일부 시스템 통합을 등록 해제하지 못했습니다: { $details }. 나머지 단계는 완료되었으며 개인 데이터는 변경되지 않았습니다.
settings-maintenance-unregister_all-failed = 시스템 통합을 등록 해제하지 못했습니다: { $details }. 프로필, 보정 및 개인 데이터는 변경되지 않았습니다.
settings-maintenance-unregister_all-step-driver = SteamVR 드라이버
settings-maintenance-unregister_all-step-steamvr_autolaunch = SteamVR과 함께 시작
settings-maintenance-unregister_all-step-launch_at_login = 로그인 시 실행
settings-shortcuts-registration_failed = 하나 이상의 전역 단축키를 시스템에 등록할 수 없습니다.
settings-interface-behavior-start_with_steamvr = SteamVR과 함께 시작
settings-interface-behavior-start_with_steamvr-description = { -app-name }을(를) SteamVR 시작 오버레이 앱으로 등록하여 SteamVR이 시작될 때 자동으로 실행되도록 합니다.
settings-interface-behavior-close_with_steamvr = SteamVR과 함께 종료
settings-interface-behavior-close_with_steamvr-description = 세션 중 SteamVR이 종료되면 { -app-name }을(를) 자동으로 종료합니다.
settings-interface-behavior-steamvr_overlay = SteamVR 오버레이 앱
settings-interface-behavior-steamvr_overlay-description = SteamVR 대시보드에 데스크톱의 { -app-name } 창을 표시합니다.
settings-interface-behavior-steamvr_tracker_alerts = 트래커 연결 끊김 알림
settings-interface-behavior-steamvr_tracker_alerts-description = 트래커 연결이 끊기거나 다시 연결되면 VR에서 알림을 표시합니다.
settings-interface-behavior-steamvr_hid_tracker_alerts = HID 트래커 포함
settings-interface-behavior-steamvr_low_battery_alerts = 트래커 배터리 부족 알림
settings-interface-behavior-steamvr_calibration_guide = VR 보정 가이드
settings-interface-behavior-steamvr_calibration_guide-description = 헤드셋에 보정 절차를 표시합니다. 오버레이 앱을 꺼도 데스크톱에서 보정을 시작할 수 있습니다.

## Windows installer
installer-group-steamvr = SteamVR 통합:
installer-group-system = 시스템 옵션 (방화벽과 ESP에만 관리자 권한 필요):
installer-task-steamvr_keep = 기존 SteamVR 드라이버 유지 (VR 실행 중에도 안전)
installer-task-steamvr_install = { -bundled-driver-name } 드라이버 설치 / 업데이트 및 활성화 (SlimeVR 드라이버가 있는 경우 비활성화)
installer-task-firewall = Windows 방화벽 예외 추가 / 업데이트
installer-task-esp = ESP USB 드라이버 설치 (Wi-Fi 트래커에만 필요, 수신기 사용 시 불필요)
installer-uninstall-title = { -app-name } 제거
installer-uninstall-desc = { -app-name } 제거 시 함께 삭제할 추가 항목을 선택하세요. 기본값으로 개인 설정과 보정 데이터는 유지됩니다.
installer-uninstall-purge-label = 모든 개인 설정 및 앱 데이터 삭제
installer-uninstall-purge-hint = 보정 프로필, 신체 비율, VRM 모델, 설치된 플러그인 및 다음 폴더의 로컬 데이터를 삭제합니다:
installer-uninstall-firewall-label = { -app-name } Windows 방화벽 규칙 제거
installer-uninstall-firewall-hint = 관리자 권한 확인이 필요합니다. 권한 요청을 거부해도 제거는 취소되지 않습니다.
installer-uninstall-continue = 제거
installer-uninstall-purge-confirm = 모든 { -app-name } 설정, 보정 프로필, 신체 비율, VRM 모델 및 플러그인을 영구적으로 삭제하시겠습니까? 이 작업은 되돌릴 수 없습니다.

## Upstream parity & quality additions
settings-serial-clear_pairing = 페어링 초기화
settings-serial-clear_pairing-confirm = { $tracker }의 페어링을 초기화하시겠습니까?
settings-serial-clear_pairing-loss = 이 기기에 저장된 페어링된 트래커 연결 정보가 삭제됩니다.
home-sort-label = 트래커 정렬
home-sort-default = 기본값(장치별)
home-sort-body_part = 신체 부위
home-sort-asc = 오름차순
home-sort-desc = 내림차순
tracker-warmup-label = 온도 안정 상태
tracker-warmup-startup_hold-short = 정지 유지 ({ $secs }초)
tracker-warmup-startup_hold-detail = 시작 후 자이로 바이어스가 안정될 수 있도록 트래커를 { $secs }초 더 정지 상태로 유지하세요.
tracker-warmup-cold_start-short = 저온 시동
tracker-warmup-cold_start-detail = 저온 시동이 감지되었습니다. 트래커 전원을 끄고 실온으로 따뜻해진 뒤 다시 켜세요.
tracker-warmup-warming_up-short = 예열 중 ({ $mins }분)
tracker-warmup-warming_up-detail = 온도 안정화가 아직 확인되지 않았습니다({ $mins }분 작동 중). 참고용 정보이며 보정은 이를 기다리지 않습니다.
tracker-warmup-stable-short = 온도 안정됨
tracker-warmup-stable-detail = IMU 온도가 안정화되었습니다(변화 < 0.5 °C). 참고용 정보입니다.
settings-osc-vmc-avatar-add = VRM 추가
settings-osc-vmc-avatar-remove = { $name } 제거
settings-interface-appearance-date_format = 날짜 형식
settings-interface-appearance-date_format-description = 로그, 정보 화면 및 펌웨어 빌드 날짜에 표시되는 날짜 형식을 제어합니다.
settings-interface-appearance-date_format-auto = 자동 ({ $sample })
settings-interface-sounds-custom_title = 사용자 지정 알림음
settings-interface-sounds-custom_description = 개별 알림 신호에 사용할 사용자 지정 오디오 파일(WAV, OGG, FLAC 또는 MP3)을 선택합니다.
settings-interface-sounds-default = 내장 기본값
settings-interface-sounds-choose = 선택
settings-interface-sounds-preview = 소리 미리 듣기
settings-interface-sounds-reset = 초기화
settings-interface-sounds-slot-full_reset = 전체 정렬
settings-interface-sounds-slot-yaw_reset = Yaw 정렬
settings-interface-sounds-slot-mounting_reset = 착용 방향 정렬
settings-interface-sounds-slot-countdown = 카운트다운 알림음
settings-interface-sounds-slot-tracking_pause = 트래킹 일시 중지
settings-interface-sounds-slot-tracking_play = 트래킹 재개
settings-interface-sounds-slot-mew = 정렬 완료음
tracker-status-fallback = 폴백 유지
tracker-detail-drift_rate = Yaw 드리프트 속도
tracker-detail-mounting_axis_offset = 장착 축 오프셋
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = 연결 끊김 시 몸통 및 다리 경로 유지
settings-routing-fallback-description = 같은 체인에 활성 상태인 형제 트래커가 남아 있으면 몸통과 다리의 SteamVR 및 VRChat OSC 출력을 유지합니다. 팔과 팔꿈치는 게임 내 IK가 처리하도록 제외됩니다.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = 속도 적응형 스무딩
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = 빠른 움직임에서는 스무딩 지연을 줄이고 느리거나 정지 상태에서는 부드러운 필터링을 유지합니다.
settings-continuous_calibration-pause_not_upright-label = 서기/앉기 외 자세에서 동적 중앙 정렬 일시 중지
settings-continuous_calibration-pause_not_upright-description = 정지 Yaw 잠금은 유지하면서 무릎 꿇기나 눕기 자세 중 이동식 Yaw 중앙 정렬을 일시 중지합니다.
settings-sidebar-diagnostics = 연결 진단
settings-diagnostics-description = 현재 세션의 실시간 연결 상태, 전송률, 패킷 손실, Yaw 드리프트 및 연결 끊김·멈춤 이벤트를 확인합니다.
settings-diagnostics-summary-title = 세션 요약
settings-diagnostics-uptime = 세션 가동 시간
settings-diagnostics-active = 활성 트래커
settings-diagnostics-fallback = 폴백 활성
settings-diagnostics-drops = 끊김 및 문제
settings-diagnostics-trackers-title = 트래커 연결 상태
settings-diagnostics-trackers-empty = 이번 세션에서 아직 감지된 트래커가 없습니다.
settings-diagnostics-unavailable = 현재 호스트에서는 연결 진단을 사용할 수 없습니다.
settings-diagnostics-frozen = 데이터 멈춤
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = 핑 { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = 손실 { $value }
settings-diagnostics-tracker-drops = 끊김 { $count }회
settings-diagnostics-events-title = 세션 연결 이벤트
settings-diagnostics-events-count = 최근 이벤트 { $count }건 표시
settings-diagnostics-events-empty = 이번 세션에 기록된 연결 끊김, 시간 초과 또는 멈춤 이벤트가 없습니다.
settings-diagnostics-clear_events = 이벤트 지우기
settings-diagnostics-reason-disconnected = 연결 끊김
settings-diagnostics-reason-timed_out = 시간 초과
settings-diagnostics-reason-error = 오류
settings-diagnostics-reason-occluded = 가려짐
settings-diagnostics-reason-frozen = 회전 데이터 멈춤
settings-diagnostics-reason-reconnected = 다시 연결됨
settings-about-licenses-title = 오픈소스 라이선스
settings-about-licenses-description = 이 프로젝트의 라이선스, 상위 SlimeVR-Server 저작권 고지, 내장 글꼴 및 OpenVR SDK 라이선스를 확인합니다.
settings-about-licenses-show = 라이선스 보기
settings-about-licenses-group-project = 이 프로젝트
settings-about-licenses-group-upstream = 상위 프로젝트 및 서드파티
settings-about-licenses-copy = 복사
settings-about-licenses-copied = 복사됨
settings-about-licenses-close = 닫기
settings-interface-appearance-fallback_font = 사용자 지정 대체 글꼴
settings-interface-appearance-fallback_font-description = 기본 UI 글꼴에 없는 문자를 표시할 대체 글꼴 이름을 쉼표로 구분해 입력합니다. 비워 두면 기본값을 사용합니다.
settings-interface-appearance-fallback_font-placeholder = 예: Malgun Gothic, Noto Sans KR
linux_udev-banner-title = Linux USB / HID udev 규칙을 찾을 수 없음
linux_udev-banner-description = /etc/udev/rules.d에 권한 규칙이 없으면 SlimeNRF 수신기와 USB 트래커를 열지 못할 수 있습니다.
linux_udev-banner-show_steps = 설치 명령 보기
linux_udev-banner-hide_steps = 명령 숨기기
linux_udev-banner-dismiss = 무시
settings-section-prev = 이전 설정 섹션
settings-section-next = 다음 설정 섹션
settings-pull_next-hint = 위로 당겨서 { $section }(으)로 이동
settings-pull_next-release = 놓아서 { $section }(으)로 이동
settings-pull_prev-hint = 아래로 당겨 { $section }(으)로 전환
settings-scroll_prev-hint = 위로 계속 스크롤하여 { $section }(으)로 전환
settings-scroll_next-hint = 아래로 계속 스크롤하여 { $section }(으)로 전환
android-notification-connected = 트래커 { $count }개 연결됨
android-notification-idle = 연결된 트래커 없음 · 백그라운드 실행 중
android-notification-exit = 종료
android-notification-permission-title = 백그라운드 알림 권한
android-notification-permission-desc = 알림을 허용하면 { -app-name }가 백그라운드에서 실행되는 동안 연결된 트래커 수와 종료 버튼이 Android 알림창에 표시됩니다.
android-notification-permission-status-granted = 허용됨
android-notification-permission-status-default = 허용 안 됨
android-notification-permission-status-denied = 차단됨
android-notification-permission-request = 알림 허용
android-notification-permission-open_settings = 앱 설정 열기
tracker-status-ok-resting = 연결됨 (정지)
tracker-status-ok-entering_sleep = 연결됨 (절전 진입 중)
tracker-status-ok-calibrating = 연결됨 (보정 중)
tracker-firmware-section-title = 펌웨어 상태
tracker-firmware-tracker_rest = 트래커 정지
tracker-firmware-fusion_rest = 퓨전 정지
tracker-firmware-power = 전원 이벤트
tracker-firmware-calibration = 보정 상태
tracker-firmware-rest-rest = 정지
tracker-firmware-rest-not_rest = 이동 중
tracker-firmware-rest-unknown = 알 수 없음
tracker-firmware-fusion_rest-rest_detected = 정지
tracker-firmware-fusion_rest-not_rest_detected = 활성
tracker-firmware-fusion_rest-unknown = 알 수 없음
tracker-firmware-fusion_rest-unavailable = 사용 불가
tracker-firmware-power-will_wom = 절전 예정
tracker-firmware-power-will_wom_forced = 강제 절전 예정
tracker-firmware-power-will_shutdown = 종료 예정
tracker-firmware-power-boot = 부팅됨
tracker-firmware-power-wake = 깨어남
tracker-firmware-power-will_reboot = 재부팅 예정
tracker-firmware-power-wom_cancelled = 절전 취소됨
tracker-firmware-power-watchdog_reset = 워치독 재설정
tracker-firmware-cal-kind-imu_zro = IMU ZRO
tracker-firmware-cal-kind-accel_poses = Accel 6-Side
tracker-firmware-cal-kind-mag_manual = Mag Manual
tracker-firmware-cal-kind-mag_online = Mag Online
tracker-firmware-cal-kind-gyro_sens = Gyro Sens
tracker-firmware-cal-kind-tcal_boot = TCAL Boot
tracker-firmware-cal-kind-tcal_runtime = TCAL Runtime
tracker-firmware-cal-event-accepted = 대기 중
tracker-firmware-cal-event-begin = 시작됨
tracker-firmware-cal-event-step = 진행 중
tracker-firmware-cal-event-end = 완료됨
tracker-firmware-cal-event-rejected = 거부됨
tracker-firmware-cal-outcome-success = 성공
tracker-firmware-cal-outcome-failed = 실패
tracker-firmware-cal-outcome-cancelled = 취소됨
tracker-firmware-cal-outcome-skipped = 건너뜀
tracker-firmware-cal-outcome-unknown = 알 수 없음
charts-avg = Avg
charts-radio_window = Radio history window
common-unavailable = Unavailable
settings-continuous_calibration-bypass-label = 보정 적용 일시 중지
settings-continuous_calibration-bypass-description = 저장된 캘리브레이션 값을 지우거나 변경하지 않고 학습된 보정값의 적용을 일시 중지하여 보정 전 자세와 비교할 수 있습니다.
settings-continuous_calibration-status-badge-bypassed = 적용 일시 중지
settings-continuous_calibration-status-text-bypassed = 보정 적용이 일시 중지되었습니다. 저장된 캘리브레이션 값은 변경 없이 유지됩니다.
settings-continuous_calibration-tracker-bypassed = 적용 일시 중지
tracker-continuous_calibration-bypassed = 연속 캘리브레이션 보정 적용 일시 중지
home-continuous_calibration_bypassed_banner = 연속 캘리브레이션 보정 적용이 일시 중지되었습니다. 클릭하여 설정 열기
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = 게임용 오프셋
game-offsets-tab-proportions = 1. Game proportions
game-offsets-tab-points = 2. Binding points
game-offsets-turn-on = Turn on
game-offsets-enable-layer = Enable layer
game-offsets-tip-leg = 발목 높이(보통 음수 방향)와 앞뒤 오프셋을 먼저 조정하고, 아바타 허벅지가 길면 무릎 높이를 낮추세요.
game-offsets-tip-torso = 상체 비율(보통 80%에서 90%)을 먼저 줄이는 것이 가장 효과적인 첫 조정입니다.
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
game-offsets-description = 켜면 슬라이더를 움직이는 즉시 게임에 반영됩니다. 취소하거나 이 페이지를 나가면 저장한 값으로 돌아갑니다.
game-offsets-enabled = 게임에 오프셋 적용
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = 게임용 오프셋 조정
game-offsets-hip = 골반
game-offsets-chest = 가슴
game-offsets-knee = 무릎
game-offsets-elbow = 팔꿈치
game-offsets-foot = 발
game-offsets-link = 좌우 연동
game-offsets-up = 위 / 아래
game-offsets-forward = 앞 / 뒤
game-offsets-knee-hint = 상하 값이 양수이면 골반 쪽으로 이동합니다. 두 축 모두 허벅지와 함께 회전합니다.
game-offsets-elbow-hint = 상하 값이 양수이면 어깨 쪽으로 이동합니다. 두 축 모두 위팔과 함께 회전합니다.
game-offsets-foot-hint = 발 뼈대 끝을 기준으로 양수이면 발등 위쪽이나 발끝 쪽으로 이동합니다.
game-offsets-torso-hint = 양수이면 몸통을 기준으로 위나 앞으로 이동합니다.
game-offsets-reset = 이 지점 초기화
game-offsets-reset-pair = 양쪽 초기화
game-offsets-apply = 오프셋 저장
game-offsets-original = 원래 위치
game-offsets-draft = 미리 보기
game-offsets-live = 실시간
game-offsets-front = 정면
game-offsets-side = 측면
game-offsets-lift = 무릎 들기
game-offsets-example = 예시 자세
game-offsets-detail = 확대
game-offsets-unrouted = 이 지점에 지정된 게임 출력이 없습니다
game-offsets-invalid = −{ $cm }~+{ $cm }cm 사이의 값을 입력하세요.
game-offsets-failed = 오프셋을 적용하지 못했습니다. 다시 시도하세요.
game-offsets-unavailable = 오프셋을 조정하려면 트래킹 서버에 연결하세요.
game-offsets-saved = 오프셋을 저장했습니다. 게임에서 사용하려면 켜세요.
game-offsets-recalibrate = 위치가 변경되었습니다. 게임에서 전신 트래킹을 다시 보정하세요.
game-offsets-dirty = 저장하지 않은 변경 사항
game-offsets-pick = 뼈대에서 지점을 선택하거나 위의 버튼을 사용하세요.
game-offsets-proportions-enabled = 게임 내 신체 비율
game-offsets-points-enabled = 바인딩 지점 오프셋
game-offsets-chain = 게임 내 골격
game-offsets-arm = 팔 비율
game-offsets-arm-length = 팔 전체 길이
game-offsets-elbow-shift = 팔꿈치 위치
game-offsets-arm-hint = VRChat의 Height 모드에서 사용합니다. 양수로 설정하면 위팔이 짧아지고 그만큼 아래팔이 길어집니다. 손목 위치는 그대로 유지됩니다.
game-offsets-arm-saved = 저장된 값: { $percent }%
game-offsets-arm-reset = 팔 비율 초기화
game-offsets-leg = 다리 비율
game-offsets-knee-shift = 무릎 높이
game-offsets-hip-anchor = 골반 출력 기준
game-offsets-hip-anchor-desc = 0% 양쪽 고관절의 중간, 50% 골반, 100% 허리 아래쪽. 50%를 넘으면 허리 아래쪽의 회전이 일부 반영됩니다.
game-offsets-hip-anchor-legs = 양쪽 고관절의 중간
game-offsets-hip-anchor-pelvis = 골반
game-offsets-hip-anchor-waist = 허리 아래쪽
game-offsets-hip-anchor-custom = 사용자 지정
game-offsets-hip-position = 골반 기준 위치
game-offsets-chest-anchor = 가슴 출력 기준
game-offsets-chest-anchor-desc = 가슴 트래커 위치를 선택한 뒤 회전 비율을 따로 조절할 수 있습니다.
game-offsets-chest-anchor-upper = 가슴 위쪽
game-offsets-chest-anchor-center = 가슴 중앙
game-offsets-chest-anchor-lower = 가슴 아래쪽
game-offsets-chest-rotation = 가슴 아래쪽 회전 비율
game-offsets-chest-rotation-desc = 0%에서는 가슴 위쪽, 100%에서는 가슴 아래쪽의 회전을 따릅니다.
game-offsets-ankle-mode = 발목 오프셋 방식
game-offsets-ankle-mode-desc = 기본적으로 종아리 방향을 따릅니다. 발 트래커만 이동하면 발 방향을 따르며 무릎 위치와 다리 길이는 그대로입니다.
game-offsets-ankle-mode-skeleton = 게임 내 골격 조정
game-offsets-ankle-mode-tracker = 발 트래커만 이동
game-offsets-ankle-height = 발목 높이
game-offsets-ankle-shift = 발목 앞뒤
game-offsets-leg-length = 다리 전체 길이
game-offsets-leg-hint = 다리 길이를 바꾸면 상체가 이를 보정해 서 있을 때의 눈높이가 그대로 유지됩니다. 무릎 높이를 낮추면(−) 허벅지가 길고 종아리가 짧은 아바타에 맞으며(높이면 + 반대), 발이 바닥에 닿아 있을 때는 무릎 위치를, 구부리거나 들어 올릴 때는 무릎과 공중의 발을 함께 이동합니다. 발목 높이와 앞뒤 값이 양수이면 각각 위쪽과 앞쪽으로 이동합니다.
game-offsets-torso = 몸통 비율
game-offsets-torso-length = 상체 길이
game-offsets-chest-shift = 가슴 길이
game-offsets-shoulder-width = 어깨너비
game-offsets-hip-width = 골반 너비
game-offsets-chest-shift-hint = 상체 길이는 다리 길이와 독립적으로 상체 비율을 조절해, 무릎을 억지로 굽히지 않고 골반·무릎·발목 높이를 함께 이동합니다. 가슴 길이를 양수로 설정하면 가슴이 길어지고 그만큼 허리가 짧아집니다.
game-offsets-torso-reset = 몸통 비율 초기화
game-offsets-general = 공통 비율
game-offsets-avatar = 이 아바타의 비율
game-offsets-avatar-save = 이 아바타용으로 저장
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = 인식된 아바타가 없어 공통 비율을 사용합니다.
game-offsets-clear-avatar = 인식 결과 지우기
game-offsets-clear-hint = 인식 결과를 지워도 저장된 프로필은 유지되며 아바타 변경을 계속 감지합니다.
game-offsets-discarded = 아바타 또는 프로필이 바뀌어 저장하지 않은 변경 사항을 버렸습니다.
game-offsets-edit-general = 공통 비율 편집
game-offsets-override-kept = 저장한 후에도 이 아바타에는 전용 비율이 적용됩니다.
game-offsets-profiles = 저장된 아바타 프로필
game-offsets-empty-profiles = 저장된 아바타 프로필이 없습니다.
game-offsets-copy = 편집 중인 설정에 비율 복사
game-offsets-save-all = 아바타 전용 설정과 공통 설정의 변경 사항 저장
game-offsets-shared-dirty = 모든 아바타에 적용되는 공통 설정에 저장하지 않은 변경 사항이 있습니다
game-offsets-modes = VRChat에서 마지막으로 저장한 설정
game-offsets-reread = 다시 읽기
game-offsets-modes-hint = Height 모드는 키에 맞춰 아바타 크기를 조절합니다. 가슴의 회전과 위치를 모두 사용하는 모드는 Lock Both뿐입니다.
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
game-offsets-shared = 모든 아바타가 레이어 스위치와 발 출력 위치를 공유합니다. 바인딩 지점 오프셋도 기본적으로 공유합니다.
game-offsets-avatar-points = 이 아바타 전용 바인딩 지점
game-offsets-avatar-points-desc = 이 아바타에만 오프셋을 저장합니다. 끄면 공용 오프셋으로 돌아갑니다.
game-offsets-leg-reset = 다리 비율 초기화
game-offsets-leg-adjusted = { $side } 무릎 위치를 조정했습니다
game-offsets-leg-fallback = { $side } 무릎 위치를 정할 수 없어 원래 무릎 위치를 사용합니다.
game-offsets-bend = 팔 굽히기
game-offsets-reach = 팔 뻗기
game-offsets-arm-missing = { $side } 손목이 추적되지 않습니다. 원래 팔꿈치 위치를 사용합니다.
game-offsets-arm-ambiguous = { $side } 팔꿈치 방향을 확인할 수 없습니다. 원래 팔꿈치 위치를 사용합니다.
game-offsets-arm-gap = { $side } 손목이 게임 속 팔이 닿는 범위를 { $cm }cm 벗어났습니다. 팔꿈치 위치를 가동 범위의 끝으로 조정했습니다.
game-offsets-arm-adjusted = { $side } 팔꿈치 위치를 조정했습니다
body-check-title = VR에서 골격 확인
body-check-stop = VR 확인 중지
body-check-joint = 관절 측정
body-check-mount = 트래커 위치
body-check-controller = 측정용 컨트롤러
body-check-knee = { $side } 무릎
body-check-ankle = { $side } 발목
body-check-elbow = { $side } 팔꿈치
body-check-wrist = { $side } 손목
body-check-hip = { $side } 고관절
body-check-tip = 접촉점(cm)
body-check-axes = 컨트롤러 원점 기준으로 +X는 오른쪽, +Y는 위쪽, +Z는 뒤쪽입니다. 흰색 점을 접촉점에 맞추세요.
body-check-how = 대시보드를 닫으세요. 흰색 점을 관절이나 트래커에 맞춘 후 해당 컨트롤러의 트리거를 당기세요. 대시보드를 다시 열어 측정값을 확인하세요.
body-check-colors = 청록색 선은 골격을 나타냅니다. 주황색 점은 추정한 트래커 위치, 녹색 점은 측정한 위치입니다.
body-check-live = 실시간
body-check-mark = 최근 측정값
body-check-values = 측정점 { $probe }cm · 목표 { $target }cm · 차이 { $delta }cm
body-check-save = 트래커 위치 저장
body-check-clear = 추정 위치 사용
body-check-saved = 측정한 위치 사용 중
body-check-unavailable = SteamVR 드라이버를 활성화한 Windows 또는 Linux 패키지를 사용하세요.
body-check-waiting = SteamVR 오버레이를 기다리는 중입니다. SteamVR을 시작하고 드라이버를 연결하세요.
body-check-head = 헤드셋이 추적되기를 기다리는 중입니다. 추적을 재개하고 SteamVR 드라이버를 확인하세요.
body-check-hand = 선택한 컨트롤러를 시야 안으로 옮기세요.
body-check-tracker = 트래커를 연결하고 이 신체 부위에 할당한 후 초기화를 완료하세요.
body-check-busy = VR 확인을 계속하려면 보정을 완료하세요.
body-check-error = 측정에 실패했습니다. 선택한 트래커를 확인하고 다시 시도하세요.
body-check-physical = 실제 골격(청록색)
body-check-game = 게임 내 골격(분홍색 파선)
body-check-bindings = 바인딩 지점(노란색 사각형)
body-check-length-help = 같은 컨트롤러의 같은 접촉점을 사용하세요. 팔과 다리는 왼쪽이나 오른쪽 한쪽에서 측정할 부위의 양 끝을 표시하세요. 너비는 양쪽 어깨나 양쪽 고관절을 표시하세요. 몸통 길이는 가슴 위쪽의 상단과 골반 하단을 표시하세요.
body-check-repeat-help = 측정값이 일정한지 확인하려면 각 지점을 3회 이상 측정하세요. 지점마다 최근 측정값 5개를 사용합니다. 측정에는 항상 실제 골격을 사용합니다.
body-check-single = 1회 측정
body-check-repeat = 반복 측정
body-check-stable = 안정적
body-check-unstable = 일정하지 않음
body-check-stats = 지점별 최소 측정 횟수: { $count }회 · 가장 큰 측정값 범위: { $spread }
body-check-difference = 좌우 차이: { $delta }
body-check-preview = VR에서 신체 비율 미리 보기
body-check-preview-help = 청록색으로 표시된 현재 골격 위에 변경할 골격이 분홍색으로 겹쳐 보입니다. 미리 보기를 끄면 게임용 골격과 바인딩 지점 설정이 원래대로 돌아갑니다.
body-check-marked = 표시한 관절: { $joints }
body-check-remeasure = 두 관절에 표시한 지점을 확인하고 다시 측정하세요.
body-check-reset = 표시 지우기
body-check-confirm = 제안된 변경 사항을 적용합니다. 팔과 다리 길이는 양쪽에 모두 적용됩니다.
body-check-apply = 신체 비율 적용
body-check-applied = 신체 비율을 업데이트했습니다.
body-check-active = VR 확인 중
body-check-panel-tab = VR 확인
body-check-preview-tab = 3D 미리보기
body-check-open-panel = 패널 열기
body-check-hide-panel = 패널 숨기기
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
settings-about-build_number = 빌드
settings-about-updates-title = 앱 업데이트
settings-about-updates-description = 트래킹을 중단하지 않고 새 { -app-name } 릴리스를 확인합니다.
settings-about-source = { -app-name } 소스 코드
settings-about-releases = 앱 릴리스
settings-about-firmware = SlimeNRF 펌웨어
settings-about-tracker_source = 트래커 소스 코드
settings-about-receiver_source = 수신기 소스 코드
settings-about-firmware_releases = 펌웨어 릴리스
settings-about-link_failed = 링크를 열 수 없습니다. 대신 주소를 복사하세요.
settings-about-updates-running = 실행 중인 버전: { $version }
settings-about-updates-channel = 구독 중인 채널
settings-about-updates-channel-stable = 안정 버전
settings-about-updates-channel-beta = 베타
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = { $version }(으)로 전환
settings-about-updates-keep = 현재 버전 유지
settings-about-updates-switch_install = 전환 후 다시 시작
settings-about-updates-switch_hint = 전환 여부와 관계없이 { $channel } 채널 구독은 유지됩니다.
settings-about-updates-switch_backup = 이전 버전에서는 설정을 읽지 못할 수 있습니다. 전환 전에 { -app-name }가 설정과 프로필을 channel-backups/에 백업합니다.
settings-about-updates-channel-deferred = 현재 업데이트가 완료된 후 채널 변경이 적용됩니다.
settings-about-updates-auto_check = 시작할 때 업데이트 확인
settings-about-updates-auto_check-description = 시작 시 자동으로 업데이트를 확인하고 새 버전이 있으면 알려줍니다.
settings-about-updates-distribution = 설치 유형
settings-about-updates-distribution-windows_installed = Windows 설치 프로그램
settings-about-updates-distribution-standalone = 포터블 압축 파일
settings-about-updates-distribution-standalone_mixed = 사용자 파일이 포함된 포터블 폴더
settings-about-updates-distribution-standalone_readonly = 쓰기 불가 포터블 위치
settings-about-updates-distribution-managed = 패키지 관리자 ({ $format })
settings-about-updates-managed-system = 시스템
settings-about-updates-distribution-mobile = 모바일 앱 패키지
settings-about-updates-distribution-development = 개발 빌드
settings-about-updates-distribution-unknown = 수동 설치
settings-about-updates-check = 업데이트 확인
settings-about-updates-checking = 업데이트 확인 중…
settings-about-updates-status-unavailable = 이 빌드에서는 자동 업데이트 확인이 활성화되어 있지 않습니다.
settings-about-updates-status-up_to_date = { $channel } 채널의 최신 버전을 실행 중입니다.
settings-about-updates-status-no_platform = { $channel } 채널에 { $version } 버전이 있지만 이 플랫폼용 패키지는 아직 없습니다.
settings-about-updates-status-available = { $channel } 채널에서 { $version } 버전을 사용할 수 있습니다.
settings-about-updates-status-downloading = { $version } 다운로드 중…
settings-about-updates-status-ready = { $version } 버전의 검증이 완료되어 설치할 수 있습니다.
settings-about-updates-status-installing = { $version } 설치 및 재시작 준비 중…
settings-about-updates-status-failed = 업데이트에 실패했습니다: { $reason }
settings-about-updates-notes_title = 릴리스 노트
settings-about-updates-notes_empty = 이 릴리스에는 릴리스 노트가 포함되어 있지 않습니다.
settings-about-updates-download = 업데이트 다운로드
settings-about-updates-cancel = 다운로드 취소
settings-about-updates-retry = 재시도
settings-about-updates-install_restart = 업데이트 및 재시작
settings-about-updates-status-unpublished = { $channel } 채널을 구독했습니다. 아직 출시된 버전이 없습니다.
settings-about-updates-status-older = 현재 { $current } 버전을 실행 중입니다. { $channel } 채널에서 제공하는 버전은 { $version }입니다. 이전 버전에서 설정을 읽지 못할 수 있으니 먼저 설정을 백업하세요.
settings-about-updates-open_download = 릴리스 페이지 열기
settings-about-updates-wait = 다음 업데이트 기다리기
settings-about-updates-switch_download = 전환용 파일 다운로드
settings-about-updates-android_older = Android에서 설치를 차단할 수 있습니다. 앱을 삭제하지 말고 호환되는 버전이 나올 때까지 기다리세요.
settings-about-updates-portable_older = 새 폴더에 압축을 푸세요.
settings-about-updates-manual_mixed = 이 폴더에는 배포 압축 파일 외의 추가 파일({ $files })이 포함되어 있습니다. 기존 파일이 덮어쓰이지 않도록 { $version } 버전을 다운로드해 새 폴더에 압축을 해제하세요.
settings-about-updates-manual_readonly = 이 위치에서는 앱을 업데이트할 수 없습니다. { $version } 버전을 다운로드해 쓰기 가능한 위치에 압축을 해제하거나 관리자 권한으로 업데이트하세요.
settings-about-updates-manual_managed = { $format } 경로로 업데이트하세요.
settings-about-updates-manual_unknown = 인식되지 않은 폴더 구조에서는 자동 교체가 비활성화되어 있습니다. { $version } 버전을 다운로드해 별도의 폴더에 압축을 해제하세요.
settings-about-updates-blocked = 업데이트를 위해 재시작하기 전에 진행 중인 작업을 완료하세요: { $reason }
settings-about-updates-blocker-bvh = BVH 기록 진행 중
settings-about-updates-blocker-motion = 동작 기록 진행 중
settings-about-updates-blocker-calibration = 보정 진행 중
settings-about-updates-blocker-firmware = 펌웨어 업데이트 진행 중
settings-about-updates-blocker-steamvr = SteamVR 세션 활성 상태
settings-about-updates-confirm_trackers-title = 재시작하여 { $version } 버전을 설치할까요?
settings-about-updates-confirm_trackers-body = 현재 트래커 { $count }개가 연결되어 있습니다. 업데이트하면 트래킹이 일시 중지되고 { -app-name }가 재시작됩니다.
settings-about-updates-confirm_trackers-confirm = 업데이트 및 재시작
settings-about-updates-confirm_trackers-cancel = 트래킹 계속하기
settings-about-updates-previous_error-title = 이전 업데이트가 완료되지 않았습니다
settings-about-updates-previous_error-dismiss = 무시
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = { $received } 다운로드됨
settings-about-updates-package_status = 셸 { $shellVersion }(빌드 { $shellBuild }) · 패키지 { $packageVersion }(빌드 { $packageBuild })
settings-about-updates-fast_ota_badge = 빠른 업데이트
settings-about-updates-fast_ota_notice = 가벼운 패키지 업데이트입니다. 설치 프로그램 없이 빠르게 재시작하여 적용됩니다.
settings-about-updates-package_next_launch = 준비 완료 — 다음 실행 시 적용됩니다.
settings-about-updates-package_ready_notice = 이 업데이트가 다운로드되었으며 다음 실행 시 자동으로 적용됩니다.
settings-about-updates-staged_package_notice = { $channel } 채널의 패키지 { $version }이(가) 이미 다운로드되었으며 다음 실행 시 적용됩니다.
settings-about-updates-extensions_staged = 확장 기능 업데이트 { $count }개가 준비되었으며 다음 실행 시 적용됩니다.
app_update-title = 소프트웨어 업데이트
app_update-ready-title = 업데이트 준비 완료
app_update-target_version = 대상 버전 { $version }
app_update-download_size = 다운로드 크기 { $size }
app_update-later = 나중에
app_update-downloading-heading = 업데이트 다운로드 중…
app_update-downloading-continue_running = 다운로드 및 검증 중에도 { -app-name }는 계속 실행됩니다.
app_update-download_background = 백그라운드에서 다운로드
app_update-ready-question = 지금 다시 시작하여 새 버전을 설치할까요?
app_update-ready-later_hint = 나중에 다시 시작해도 다운로드된 업데이트는 유지되며 언제든 설치할 수 있습니다.
app_update-ready-not_now = 나중에
app_update-restart_later = 나중에 다시 시작
app_update-ready-restart_now = 다시 시작 및 설치
app_update-steamvr_deferred_notice = SteamVR가 실행 중입니다. { -app-name }는 지금 업데이트 후 다시 시작되며, OpenVR 드라이버 변경 사항은 SteamVR 종료 후 자동으로 적용됩니다.
topbar-update-available = 업데이트 { $version }
topbar-announcements = 공지사항
topbar-announcements-unread = 공지사항 (읽지 않음 { $count }개)
announcements-title = 공지사항
announcements-unread_badge = 읽지 않음 { $count }개
announcements-mark_all_read = 모두 읽음으로 표시
announcements-refresh = 새로고침
announcements-close = 닫기
announcements-unread_section = 읽지 않음 ({ $count })
announcements-read_section = 읽은 공지 ({ $count })
announcements-collapse = 접기
announcements-expand = 펼치기
announcements-mark_read = 읽음으로 표시
announcements-read_badge = 읽음
announcements-new_badge = 새 글
announcements-back = 뒤로
announcements-empty = 아직 공지사항이 없습니다.
announcements-loading = 공지사항을 불러오는 중…
announcements-error = 공지사항을 새로고칠 수 없습니다: { $error }
announcements-retry = 다시 시도
announcements-category-event = 이벤트
announcements-category-notice = 공지
announcements-category-update = 업데이트
announcements-category-maintenance = 점검
announcements-action_error = 읽음 상태를 저장할 수 없습니다: { $error }
settings-sidebar-plugins = 플러그인
settings-plugins-panels_description = 활성 플러그인이 제공하는 설정 패널입니다.
settings-plugins-panel_error = 플러그인 패널을 표시하지 못했습니다: { $error }
settings-plugins-panel_retry = 다시 시도
settings-plugins-page_unavailable = 이 플러그인 페이지를 사용할 수 없습니다.
settings-plugins-page_back = 홈으로 돌아가기
settings-plugins-enabled = 활성화됨
settings-plugins-runtime-title = 로드된 NSH 확장
settings-plugins-runtime-empty = 이 세션에는 로드된 NSH 확장이 없습니다.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = 새로 고침
settings-plugins-state-running = 실행 중
settings-plugins-state-trial = 체험 중
settings-plugins-state-incompatible = 호환되지 않음
settings-plugins-state-failed = 실패
settings-plugins-state-unknown = 알 수 없음
settings-plugins-state-disabled = 비활성화됨
settings-plugins-state-paused = 일시정지됨
settings-plugins-requires-extension = 일시정지됨 — { $id } 확장이 활성화되어 있어야 합니다.
settings-plugins-state-pending = 다음 시작 시 적용
settings-plugins-runtime-restart_hint = 확장 기능 설치, 업데이트, 활성화, 비활성화 또는 제거는 { -app-name } 재시작 후 적용됩니다.
settings-plugins-runtime-restart = 지금 다시 시작
settings-plugins-uninstall = 제거
settings-plugins-uninstall-cancel = 취소
settings-plugins-uninstall-confirm = { $id }을(를) 제거할까요? 해당 파일이 이 기기에서 삭제됩니다.
settings-plugins-install-title = 확장 기능 설치
settings-plugins-install-description = 서명된 확장 기능 패키지를 여기에 놓거나 파일을 선택하세요. 확장 기능은 { -app-name }이(가) 할 수 있는 모든 일을 할 수 있으므로 신뢰하는 서명자가 서명한 것만 설치하세요. 확인 즉시 활성화됩니다.
settings-plugins-install-drop_hint = 확장 기능 패키지(.nshpkg)를 여기에 놓으세요
settings-plugins-install-choose = 패키지 선택…
settings-plugins-install-filter = NSH 확장 기능 패키지(.nshpkg)
settings-plugins-install-confirm = { $name }을(를) 설치할까요?
settings-plugins-install-confirm_detail = { $id }, 버전 { $version }(빌드 { $build }). 서명 루트 { $signer }. 확인 즉시 활성화됩니다.
settings-plugins-install = 설치
settings-plugins-runtime-dev_restart_hint = 확장 기능 변경 사항을 적용하려면 { -app-name }을(를) 수동으로 재시작하세요.
settings-plugins-restart-blocked_update = 재시작하기 전에 앱 업데이트가 완료될 때까지 기다려 주세요.
settings-plugins-state-uninstalling = 재시작 시 제거됨
settings-plugins-state-disabling = 재시작 시 비활성화됨
settings-plugins-state-updating = 재시작 시 업데이트됨
settings-plugins-install-too_large = 선택한 파일이 패키지 크기 제한({ $maxMb } MiB)을 초과합니다.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = 장치 관리는 현재 베타 단계이며 수신기 제어, 센서 보정 및 펌웨어 업데이트가 계속 다듬어지고 있습니다. 플래싱, 초기화 또는 페어링 해제 전에 장치 상태를 확인하세요.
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
devices-tracker-write-only-settings = 고급 트래커 명령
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
devices-cal-accel-guide = 트래커를 순서에 상관없이 서로 다른 18가지 방향으로 놓으세요. 예를 들어 6개 면과 12개 모서리를 이용할 수 있습니다. 각 자세가 기록될 때까지 가만히 둔 뒤 방향을 바꾸세요.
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
devices-fw-usb-guide = 기기를 USB로 연결하세요. UF2를 사용하는 경우 펌웨어 업데이트 모드(DFU)로 전환하고 드라이브가 나타날 때까지 기다리세요.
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
devices-fw-usb-opendfu = OpenDFU를 사용하는 경우 수신기를 DFU 모드로 전환하세요. 보드 모델과 USB 포트를 확인한 후 알맞은 .hex 파일을 선택하세요.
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
devices-cal-3d-mag-legend = 녹색: 수집 완료 · 청록색: 현재 방향과 궤적 · 회색: 미수집
devices-cal-3d-gyro-legend = X축: 빨간색 · Y축: 녹색 · Z축: 파란색. 트래커를 돌리기 시작하면 3D 축이 실제 회전 방향에 맞춰 정렬됩니다.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = 온라인 { $online }대 · 선택 { $selected }대
devices-fw-select-all = 온라인 기기 모두 선택
devices-fw-clear-selection = 선택 해제
devices-fw-reading = 펌웨어 정보 읽는 중…
devices-fw-unavailable = 펌웨어 정보를 가져올 수 없음
devices-fw-offline = 절전 모드 / 오프라인
devices-fw-matched-label = 일치
devices-fw-sleeping =
    { $count ->
    [one] 트래커 1대가 절전 모드입니다. 절전 모드를 해제하면 트래커가 자동으로 감지되어 무선으로 업데이트할 수 있습니다.
    *[other] 트래커 { $count }대가 절전 모드입니다. 절전 모드를 해제하면 트래커가 자동으로 감지되어 무선으로 업데이트할 수 있습니다.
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
devices-fw-usb-empty = UF2 또는 OpenDFU 모드의 기기를 USB로 연결하세요.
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
devices-tab-active = { $label } · 진행 중
devices-dismiss = 닫기
devices-row-more = { $name } 추가 작업
devices-pair-slots = 페어링된 슬롯: { $used } / { $max }
devices-channel-invalid-range = { $min } 이상 { $max } 이하의 정수를 입력하세요.
devices-channel-invalid-excluded = 수신기에서 제외한 채널입니다(채널 { $channel }).
devices-channel-filled = 채널 입력 완료: { $channel }. 채널을 전환하려면 설정을 적용하세요.
devices-channel-clear-warning = 채널 고정을 해제하고 자동 채널 선택 또는 기본 채널로 돌아갑니다. 트래커 연결이 잠시 끊겼다가 다시 연결될 수 있습니다.
devices-fw-select-first = 펌웨어를 다운로드하고 기기와 대조하려면 왼쪽에서 기기를 한 대 이상 선택하세요.
devices-fw-clear-finished = 완료된 항목 지우기
devices-fw-active-title = 진행 중인 펌웨어 업데이트
devices-fw-group-trackers =
    { $count ->
    *[other] 트래커 { $count }대
    }
devices-cal-batch-select-all = 모두 선택
devices-cal-batch-clear = 선택 해제
devices-cal-batch-progress = 일괄 처리 진행 상황: { $current } / { $total }대
devices-cal-manual-section = 감도 오프셋 수동 조정
devices-cal-mag-disabled-hint = 자력계가 꺼져 있습니다. 보정하기 전에 자력계를 켜세요.
devices-cal-3d-idle = 시작 전 · 보정을 시작하면 진행 상황이 기록됩니다
devices-cal-3d-recording = 진행 상황 기록 중
devices-cal-3d-done = 목표 측정 범위에 도달했습니다
devices-cal-phase-identify = 트래커 식별 중…
devices-cal-phase-wait-still = 트래커를 움직이지 마세요…
devices-cal-phase-retrim = 센서 미세 조정 다시 실행 중…
devices-cal-phase-collect = 보정용 샘플 수집 중…
devices-cal-phase-wait-pose = 트래커를 지정된 자세로 놓고 움직이지 마세요({ $pose } / 18)
devices-cal-phase-capture-pose = 자세 기록 중({ $pose } / 18)…
devices-cal-phase-pose-done = 자세 18개 중 { $count }개 기록 완료
devices-cal-phase-retry = 보정 단계 재시도 중…
devices-cal-phase-wait-rotation = 선택한 축을 중심으로 트래커를 돌리기 시작하세요
devices-cal-phase-record-rotation = 회전 기록 중…
devices-cal-phase-fit = 보정값 계산 중…
devices-cal-phase-freeze = 보정 모델 고정 중…
devices-cal-phase-validate = 보정 결과 검증 중…
devices-cal-phase-probation = 안정성 확인 중…
devices-cal-phase-apply-pending = 보정값 적용 중…
devices-cal-phase-confirm = 보정 결과 확인 중…
devices-cal-phase-storage = 플래시 메모리에 보정값 저장 중…
devices-cal-phase-coverage = 자기장 측정 범위 확인 중…
devices-dev-hid-paused = 일시 정지됨
devices-dev-hid-clear = 목록 지우기
devices-dev-hid-reset-filters = 필터 초기화
devices-dev-hid-cat-pose = 자세
devices-dev-hid-cat-info = 기기 정보
devices-dev-hid-cat-status = 상태
devices-dev-hid-cat-registration = 등록
devices-dev-hid-cat-command = 명령
devices-dev-hid-cat-commandAck = 명령 수신 확인(ACK)
devices-dev-hid-cat-trackerEvent = 트래커 이벤트
devices-dev-hid-cat-firmwareInfo = 펌웨어 정보
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = 콘솔
devices-dev-hid-cat-other = 기타
devices-dev-raw-recording = 데이터 수집 중
devices-dev-raw-copy-path = 경로 복사
devices-dev-raw-slot-paired = 슬롯 #{ $slot } · { $name }
devices-dev-vqf-unsaved = 적용하지 않은 변경 사항이 있습니다
devices-dev-vqf-discard = 변경 사항 취소
devices-dev-vqf-yaml-dirty-hint = YAML을 가져오거나 내보내기 전에 보류 중인 변경 사항을 적용하거나 취소하세요.
devices-dev-vqf-legend-lines = 선:
devices-dev-vqf-legend-bands = 배경 영역:
devices-pair-full = { $max }개 슬롯이 모두 사용 중입니다. 슬롯을 비우려면 트래커 페어링을 해제하세요.
devices-pair-identify-hint = 새 트래커를 식별하려면 페어링을 중지하세요.
devices-channel-use-current = 보고된 채널 표시
devices-cal-retry = 다시 시도
devices-cal-mag-unconfirmed = 트래커가 지자기 센서 변경을 확인하지 않았습니다. 스위치를 확인하고 다시 시도하세요.
devices-fw-receiver-selected = 수신기 선택됨
devices-dev-raw-slot-offline = 슬롯 #{ $slot } · { $name } (오프라인)
devices-dev-raw-disconnected = { $serial } 연결 끊김
devices-dev-raw-manual-slot = 수동 슬롯
devices-dev-vqf-replace = 다른 녹화 파일을 불러오면 적용하지 않은 VQF 설정이 삭제됩니다.
devices-dev-vqf-discard-load = 버리고 불러오기
devices-fw-cancel-batch = 일괄 업데이트 취소
devices-pair-target-reached = 목표 수에 도달했습니다. “페어링 중지”를 선택해 완료하세요.
devices-wifi-forget-warning = 이 Wi-Fi 장치를 지우면 장치의 모든 센서가 제거되고 저장된 신체 부위 할당, 장착 방향 및 이름이 모두 삭제됩니다.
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

settings-plugins-device_action-unknown_actor = 확장 프로그램
settings-plugins-device_action-confirm_title = "{ $action }" 작업을 허용하시겠습니까?
settings-plugins-device_action-confirm_description = { $actor }이(가) { $target }에서 "{ $action }" 작업을 실행하려고 합니다.
settings-plugins-device_action-confirm_allow = 허용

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
calibration-autobone-dev_only = AutoBone은 현재 추정 결과가 불안정해 기본으로 숨겨져 있습니다. 테스트하려면 설정에서 개발자 모드를 켜거나, 키/다리 비율 또는 수동 조정을 사용하세요.
game-offsets-dev-migration-notice-title = 고급 아바타 정렬 옵션이 초기화되었습니다
game-offsets-dev-migration-notice-desc = 전체 다리 길이, 어깨 너비, 골반 너비, 골반 출력 기준 및 바인딩 포인트 미세 조정은 이제 개발자 모드에서만 표시됩니다. 이전에 저장한 해당 항목 값은 기본값으로 초기화되었으며, 상체·발목·무릎·팔·가슴 설정은 유지되었습니다.
game-offsets-dev-migration-open-dev = 개발자 설정 열기
game-offsets-dev-migration-dismiss = 확인
game-offsets-shared-basic = 활성화 스위치와 발 출력 기준은 모든 아바타에서 공유됩니다.
