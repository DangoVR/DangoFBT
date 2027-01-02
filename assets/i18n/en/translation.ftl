-app-name = DangoFBT
-bundled-driver-name = dangofbt

# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Loading...
websocket-connection_lost = The server crashed!
websocket-connection_lost-desc = It looks like the { -app-name } server crashed. Check the logs and restart the program.
startup-port-in-use = Tracker port in use
startup-port-busy = Close the app using this port, then try again.
startup-slimevr-running = SlimeVR Server is using this port. Closing it will interrupt tracking in SlimeVR.
startup-close-slimevr = Close SlimeVR Server and retry
startup-closing-slimevr = Closing SlimeVR Server…
startup-close-slimevr-failed = Could not close SlimeVR Server. Quit it manually, then try again.
websocket-timedout = Could not connect to the server
websocket-timedout-desc = It looks like the { -app-name } server crashed or timed out. Check the logs and restart the program.
websocket-report-question = Help us fix this by sending an error report.
websocket-report-send = Send report
websocket-report-sent = Report sent. Thank you!
websocket-error-close = Exit { -app-name }
websocket-error-logs = Open the logs folder

## Update notification
version_update-title = New version available: { $version }
version_update-description = Clicking "{ version_update-update }" will download the { -app-name } installer for you.
version_update-update = Update
version_update-close = Close

## Tips
tips-find_tracker = Not sure which tracker is which? Shake a tracker and it will highlight the corresponding item.
tips-do_not_move_heels = Ensure your heels do not move during recording!
tips-file_select = Drag & drop files to use, or <u>browse</u>.
tips-failed_webgl = Failed to initialize WebGL.

## Units
unit-meter = Meter
unit-foot = Foot
unit-inch = Inch
unit-cm = cm


## Dropdown
dropdown_select-all = Select All
dropdown_unselect-all = Unselect All


## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Show password
input-password-hide = Hide password


## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Clear file
file_input-clear_folder = Clear folder


## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Open documentation
titlebar-search = Search
titlebar-settings = Open settings
titlebar-update = Download update
titlebar-minimize = Minimize
titlebar-maximize = Maximize
titlebar-close = Close
titlebar-profiles = Profiles
titlebar-profiles-tooltip = Switch settings and user profiles
titlebar-profiles-settings = Settings
titlebar-profiles-user = User
titlebar-profiles-manage = Manage profiles


## Body parts
body_part-NONE = Unassigned
body_part-HEAD = Head
body_part-NECK = Neck
body_part-RIGHT_SHOULDER = Right shoulder
body_part-RIGHT_UPPER_ARM = Right upper arm
body_part-RIGHT_LOWER_ARM = Right lower arm
body_part-RIGHT_HAND = Right hand
body_part-RIGHT_UPPER_LEG = Right thigh
body_part-RIGHT_LOWER_LEG = Right ankle
body_part-RIGHT_FOOT = Right foot
body_part-UPPER_CHEST = Upper chest
body_part-LOWER_CHEST = Lower chest
body_part-UPPER_WAIST = Upper waist
body_part-LOWER_WAIST = Lower waist
body_part-HIP = Hip
body_part-LEFT_SHOULDER = Left shoulder
body_part-LEFT_UPPER_ARM = Left upper arm
body_part-LEFT_LOWER_ARM = Left lower arm
body_part-LEFT_HAND = Left hand
body_part-LEFT_UPPER_LEG = Left thigh
body_part-LEFT_LOWER_LEG = Left ankle
body_part-LEFT_FOOT = Left foot
body_part-LEFT_THUMB_METACARPAL = Left thumb metacarpal
body_part-LEFT_THUMB_PROXIMAL = Left thumb proximal
body_part-LEFT_THUMB_DISTAL = Left thumb distal
body_part-LEFT_INDEX_PROXIMAL = Left index proximal
body_part-LEFT_INDEX_INTERMEDIATE = Left index intermediate
body_part-LEFT_INDEX_DISTAL = Left index distal
body_part-LEFT_MIDDLE_PROXIMAL = Left middle proximal
body_part-LEFT_MIDDLE_INTERMEDIATE = Left middle intermediate
body_part-LEFT_MIDDLE_DISTAL = Left middle distal
body_part-LEFT_RING_PROXIMAL = Left ring proximal
body_part-LEFT_RING_INTERMEDIATE = Left ring intermediate
body_part-LEFT_RING_DISTAL = Left ring distal
body_part-LEFT_LITTLE_PROXIMAL = Left little proximal
body_part-LEFT_LITTLE_INTERMEDIATE = Left little intermediate
body_part-LEFT_LITTLE_DISTAL = Left little distal
body_part-RIGHT_THUMB_METACARPAL = Right thumb metacarpal
body_part-RIGHT_THUMB_PROXIMAL = Right thumb proximal
body_part-RIGHT_THUMB_DISTAL = Right thumb distal
body_part-RIGHT_INDEX_PROXIMAL = Right index proximal
body_part-RIGHT_INDEX_INTERMEDIATE = Right index intermediate
body_part-RIGHT_INDEX_DISTAL = Right index distal
body_part-RIGHT_MIDDLE_PROXIMAL = Right middle proximal
body_part-RIGHT_MIDDLE_INTERMEDIATE = Right middle intermediate
body_part-RIGHT_MIDDLE_DISTAL = Right middle distal
body_part-RIGHT_RING_PROXIMAL = Right ring proximal
body_part-RIGHT_RING_INTERMEDIATE = Right ring intermediate
body_part-RIGHT_RING_DISTAL = Right ring distal
body_part-RIGHT_LITTLE_PROXIMAL = Right little proximal
body_part-RIGHT_LITTLE_INTERMEDIATE = Right little intermediate
body_part-RIGHT_LITTLE_DISTAL = Right little distal
body_part-LEFT_BIG_TOE = Left Big Toe
body_part-LEFT_INDEX_TOE = Left Index Toe
body_part-LEFT_MIDDLE_TOE = Left Middle Toe
body_part-LEFT_RING_TOE = Left Ring Toe
body_part-LEFT_LITTLE_TOE = Left Little Toe
body_part-RIGHT_TOES = Right Toes
body_part-RIGHT_BIG_TOE = Right Big Toe
body_part-RIGHT_INDEX_TOE = Right Index Toe
body_part-RIGHT_MIDDLE_TOE = Right Middle Toe
body_part-RIGHT_RING_TOE = Right Ring Toe
body_part-RIGHT_LITTLE_TOE = Right Little Toe

## Proportions
skeleton_bone-NONE = None
skeleton_bone-NECK = Neck Length
skeleton_bone-NECK-desc =
    This is the distance from the middle of your head to the base of your neck.
    To adjust it, move your head up and down as if you're nodding or tilt your head
    to the left and right and modify it until any movement in other trackers is negligible.
skeleton_bone-torso_group = Torso Length
skeleton_bone-torso_group-desc =
    This is the distance from the base of your neck to your hips.
    To adjust it, modify it standing up straight until your virtual hips line
    up with your real ones.
skeleton_bone-UPPER_CHEST = Upper Chest Length
skeleton_bone-UPPER_CHEST-desc =
    This is the distance from the base of your neck to the middle of your chest.
    To adjust it, adjust "{ skeleton_bone-torso_group }" properly first, then modify it in various positions
    (sitting down, bending over, lying down, etc.) until your virtual spine matches with your real one.
skeleton_bone-LOWER_CHEST = Lower Chest Length
skeleton_bone-LOWER_CHEST-desc =
    This is the distance from the middle of your chest to the middle of your spine.
    To adjust it, adjust "{ skeleton_bone-torso_group }" properly first, then modify it in various positions
    (sitting down, bending over, lying down, etc.) until your virtual spine matches with your real one.
skeleton_bone-UPPER_WAIST = Upper Waist Length
skeleton_bone-UPPER_WAIST-desc =
    This is the distance from the middle of your spine to a bit above your belly button.
    To adjust it, adjust "{ skeleton_bone-torso_group }" properly first, then modify it in various positions
    (sitting down, bending over, lying down, etc.) until your virtual spine matches with your real one.
skeleton_bone-LOWER_WAIST = Lower Waist Length
skeleton_bone-LOWER_WAIST-desc =
    This is the distance from a bit above your belly button to a bit below it.
    To adjust it, adjust "{ skeleton_bone-torso_group }" properly first, then modify it in various positions
    (sitting down, bending over, lying down, etc.) until your virtual spine matches with your real one.
skeleton_bone-HIP = Hip Length
skeleton_bone-HIP-desc =
    This is the distance from a bit below your belly button to your hips.
    To adjust it, set "{ skeleton_bone-torso_group }" properly first, then modify it in various positions
    (sitting down, bending over, lying down, etc.) until your virtual spine matches your real one.
skeleton_bone-HIPS_WIDTH = Hips Width
skeleton_bone-HIPS_WIDTH-desc =
    This is the distance between the start of your legs.
    To adjust it, perform a full reset with your legs straight and modify it until
    your virtual legs match up with your real ones horizontally.
skeleton_bone-leg_group = Leg Length
skeleton_bone-leg_group-desc =
    This is the distance from your hips to your feet.
    To adjust it, adjust "{ skeleton_bone-torso_group }" properly first, then modify it
    until your virtual feet are at the same level as your real ones.
skeleton_bone-UPPER_LEG = Upper Leg Length
skeleton_bone-UPPER_LEG-desc =
    This is the distance from your hips to your knees.
    To adjust it, adjust "{ skeleton_bone-leg_group }" properly first, then modify it
    until your virtual knees are at the same level as your real ones.
skeleton_bone-LOWER_LEG = Lower Leg Length
skeleton_bone-LOWER_LEG-desc =
    This is the distance from your knees to your ankles.
    To adjust it, adjust "{ skeleton_bone-leg_group }" properly first, then modify it
    until your virtual knees are at the same level as your real ones.
skeleton_bone-FOOT_DISTANCE = Ankle Height
skeleton_bone-FOOT_DISTANCE-desc =
    Stand barefoot on a flat floor. Measure straight up from the floor to the centre of your ankle joint, halfway between the two bony bumps. Don’t measure to the tracker.
skeleton_bone-FOOT_LENGTH = Foot Length
skeleton_bone-FOOT_LENGTH-desc =
    This is the distance from your ankles to your toes.
    To adjust it, tiptoe and modify it until your virtual feet stay in place.
skeleton_bone-FOOT_SHIFT = Foot Shift
skeleton_bone-FOOT_SHIFT-desc =
    This value is the horizontal distance from your knee to your ankle.
    It moves the anchor of your feet to account for different armatures.
    To adjust it, tilt a foot down after calibrating in-game. If your leg goes down when you do,
    increase it; if your leg goes up, decrease it. Make sure to re-calibrate after changing it.
skeleton_bone-SHOULDERS_DISTANCE = Shoulders Distance
skeleton_bone-SHOULDERS_DISTANCE-desc =
    This is the vertical distance from the base of your neck to your shoulders.
    To adjust it, set "{ skeleton_bone-UPPER_ARM }" to 0 and modify it until your virtual elbow trackers
    line up vertically with your real shoulders.
skeleton_bone-SHOULDERS_WIDTH = Shoulders Width
skeleton_bone-SHOULDERS_WIDTH-desc =
    This is the horizontal distance between your shoulders.
    To adjust it, set "{ skeleton_bone-UPPER_ARM }" to 0 and modify it until your virtual elbow trackers
    line up horizontally with your real shoulders.
skeleton_bone-arm_group = Arm Length
skeleton_bone-arm_group-desc =
    This is the distance from your shoulders to your wrists.
    To adjust it, adjust "{ skeleton_bone-SHOULDERS_DISTANCE }" properly first, set "{ skeleton_bone-HAND }"
    to 0 then modify it until your hand trackers line up with your wrists.
skeleton_bone-UPPER_ARM = Upper Arm Length
skeleton_bone-UPPER_ARM-desc =
    This is the distance from your shoulders to your elbows.
    To adjust it, adjust "{ skeleton_bone-arm_group }" properly first, then modify it until
    your elbow trackers line up with your real elbows.
skeleton_bone-LOWER_ARM = Lower Arm Length
skeleton_bone-LOWER_ARM-desc =
    This is the distance from your elbows to your wrists.
    To adjust it, adjust "{ skeleton_bone-arm_group }" properly first, then modify it until
    your elbow trackers line up with your real elbows.
skeleton_bone-HAND = Hand Length
skeleton_bone-HAND-desc =
    This is the distance from your wrists to your knuckles.
    To adjust it, adjust "{ skeleton_bone-arm_group }" properly first, then modify it until your
    hand trackers line up vertically with your knuckles.

## Tracker reset buttons
reset-reset_all = Reset all proportions
reset-reset_all_warning-reset = Reset proportions
reset-reset_all_warning-cancel = Cancel

reset-full = Full Reset
reset-mounting = Mounting Calibration
reset-mounting-feet = Feet Calibration
reset-mounting-toes = Toes Calibration
reset-mounting-fingers = Fingers Calibration
reset-yaw = Yaw Reset
reset-error-mounting-need_full_reset = Need a full reset before mounting
reset-error-yaw-need_full_reset = Need a full reset before yaw reset
reset-error-need_positional_head = Step mounting needs a VR headset or a positional tracker
reset-error-no_trackers = No tracker available
reset-error-no_feet_tracker = No feet tracker assigned / available

## Navigation bar
navbar-home = Home
navbar-devices = Devices
navbar-body_proportions = Body Proportions
navbar-trackers_assign = Tracker Assignment
navbar-mounting = Mounting Calibration
navbar-onboarding = Setup Wizard
navbar-recordings = Recordings
navbar-settings = Settings
navbar-connect_trackers = Connect Trackers

## Biovision hierarchy recording
bvh-start_recording = Record BVH
bvh-stop_recording = Save BVH recording
bvh-recording = Recording...
bvh-open_error = Can’t open the BVH file. Check the path and write permissions.
bvh-save_title = Save BVH recording

## Motion recording and playback
motion-title = Motion recordings
motion-record = Start recording
motion-open = Open recording
motion-recent = Recent recordings
motion-forget = Remove { $name } from recent recordings
motion-open-folder = Open containing folder
motion-folder-error = Could not open the folder.
motion-open-error = Could not open { $name }.
motion-record-description = Capture tracker data, settings and calibrations.
motion-open-description = Replay a .dangofbt_rec file and inspect each action.
motion-starting = Starting recording…
motion-recording = Recording · { $time }
motion-saving = Saving recording…
motion-saved = Recording saved · { $time }
motion-error = Recording failed · { $time }
motion-background = Recording continues on other pages. Use the top bar to stop and save.
motion-stop = Stop and save
motion-hide = Return to tracking
motion-review = Review recording
motion-info = Trackers: { $count } · { $build } · { $platform }
motion-back = Close recording
motion-incomplete = The recording was interrupted. Only the recovered portion is available.
motion-offline = Offline playback
motion-comparison = Recorded on another build or platform. Compare the motion, but expect small differences.
motion-timeline = Playback position
motion-prev = Previous frame
motion-next = Next frame
motion-play = Play
motion-pause = Pause
motion-rewind = Back { $seconds } s
motion-forward = Forward { $seconds } s
motion-speed = Speed
motion-events = Events
motion-inspect = Inspect
motion-excerpt = Clip
motion-no-events = No events in this recording.
motion-in = Set start
motion-out = Set end
motion-export = Save clip as…
motion-exported = Clip saved.

## Tracking pause
tracking-unpaused = Pause tracking
tracking-paused = Unpause tracking

## Widget: Developer settings
widget-developer_mode = Developer Mode
widget-developer_mode-high_contrast = High contrast
widget-developer_mode-precise_rotation = Precise rotation
widget-developer_mode-fast_data_feed = Fast data feed
widget-developer_mode-raw_slime_rotation = Raw rotation

## Widget: IMU Visualizer
widget-imu_visualizer = Tracking data
widget-imu_visualizer-preview = Preview
widget-imu_visualizer-hide = Hide
widget-imu_visualizer-rotation_raw = Raw rotation
widget-imu_visualizer-rotation_preview = Preview rotation
widget-imu_visualizer-acceleration = Acceleration
widget-imu_visualizer-position = Position
widget-imu_visualizer-continuous_calibration = Continuous Calibration

## Tracker status
tracker-status-none = No Status
tracker-status-busy = Busy
tracker-status-error = Error
tracker-status-disconnected = Disconnected
tracker-status-occluded = Occluded
tracker-status-ok = OK
tracker-status-timed_out = Timed out
tracker-status-sleeping = Sleeping

## Tracker status columns
tracker-table-column-name = Name
tracker-table-column-type = Type
tracker-table-column-battery = Battery
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Temp. °C
tracker-table-column-linear-acceleration = Accel. X/Y/Z
tracker-table-column-rotation = Rotation X/Y/Z
tracker-table-column-position = Position X/Y/Z
tracker-table-column-continuous_calibration = Continuous Calibration
tracker-table-column-url = URL
tracker-table-column-pairing_id = Pairing ID

## Tracker rotation
tracker-rotation-front = Front
tracker-rotation-front_left = Front-Left
tracker-rotation-front_right = Front-Right
tracker-rotation-left = Left
tracker-rotation-right = Right
tracker-rotation-back = Back
tracker-rotation-back_left = Back-Left
tracker-rotation-back_right = Back-Right
tracker-rotation-custom = Custom
tracker-rotation-mounting_reset = (using mounting reset orientation)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Manufacturer
tracker-infos-display_name = Display Name
tracker-infos-custom_name = Custom Name
tracker-infos-url = Tracker URL
tracker-infos-hardware_identifier = Hardware ID
tracker-infos-mac_address = MAC address
tracker-infos-imu = IMU Sensor
tracker-infos-board_type = Main board
tracker-infos-network_version = Protocol Version
tracker-infos-pairing_id = Pairing ID
tracker-infos-magnetometer = Magnetometer
tracker-infos-magnetometer-status-v1 = { $status ->
    *[NOT_SUPPORTED] Not supported
    [DISABLED] Disabled
    [ENABLED] Enabled
}

tracker-infos-packet_loss = Packet Loss
tracker-infos-packets_lost = Packets Lost
tracker-infos-packets_received = Packets Received

## Tracker settings
tracker-settings-back = Go back to trackers list
tracker-settings-title = Tracker settings
tracker-settings-assignment_section = Assignment
tracker-settings-assignment_section-description = What part of the body the tracker is assigned to.
tracker-settings-mounting_section = Mounting orientation
tracker-settings-mounting_section-description = Where is the tracker mounted?
tracker-settings-mounting_section-edit = Edit mounting
tracker-settings-use_mag = Allow magnetometer on this tracker
# Multiline!
tracker-settings-use_mag-description =
    Should this tracker use its magnetometer to reduce drift when magnetometer usage is allowed? <b>Do not shut down your tracker while toggling this!</b>

    You need to allow magnetometer usage first, <magSetting>click here to go to the setting</magSetting>.
tracker-settings-use_mag-label = Allow magnetometer
# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Bone offset
tracker-settings-bone_offset_section-description = Offset of the bone from this tracker, in meters.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Tracker name
tracker-settings-name_section-description = Give it a cute nickname :3
tracker-settings-name_section-placeholder = NightyBeast's left leg
tracker-settings-name_section-label = Tracker name
tracker-settings-name_section-save_error = Could not save the tracker name.
tracker-settings-forget = Forget tracker
tracker-settings-forget-description = Disconnects the tracker and removes it from { -app-name }, along with its saved settings (body part, mounting, name). If it's still on, it shows up under new trackers on the home page so you can add it back.
tracker-settings-forget-label = Forget tracker
tracker-settings-forget-modal-title = Forget this tracker?
tracker-settings-forget-modal-cancel = Cancel
tracker-settings-forget-modal-confirm = Forget tracker
tracker-settings-imu_graphs-title = Live tracker data
tracker-settings-imu_graphs-raw_accel = Raw acceleration
tracker-settings-imu_graphs-linear_accel = Linear acceleration
tracker-settings-imu_graphs-raw_rotation = Raw rotation
tracker-settings-imu_graphs-rotation = Rotation
tracker-settings-imu_graphs-live-pause = Pause live feed
tracker-settings-imu_graphs-live-resume = Resume live feed
tracker-settings-update-unavailable-v2 = No releases found
tracker-settings-update-incompatible = Cannot update. Incompatible board or firmware version
tracker-settings-update-low-battery = Cannot update. Battery lower than 50%
tracker-settings-update-up_to_date = Up to date
tracker-settings-update-blocked = Update not available; no other release available.
tracker-settings-update = Update now
tracker-settings-update-title = Firmware version
tracker-settings-current-version = Current
tracker-settings-latest-version = Latest
tracker-settings-build-date = Build Date
tracker-settings-bootloader = Bootloader
device-firmware-target = Board target
device-firmware-size = Firmware size
device-firmware-ota = OTA protocol
device-firmware-flash-base = Flash base address
device-firmware-refresh = Refresh firmware info
device-firmware-pending = Refreshing…
device-firmware-success = Info refreshed
device-firmware-failed = Refresh failed

## Dongle settings
dongle-infos-model = Model
dongle-infos-hardware_revision = Hardware Revision
dongle-status-connected = Connected
dongle-status-disconnected = Disconnected
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Go back to trackers list
dongle-settings-title = Dongle settings
dongle-settings-name_section = Dongle name
dongle-settings-name_section-description = Give it a cute nickname :3
dongle-settings-name_section-placeholder = Futura's usb thingie
dongle-settings-update = Update now
dongle-settings-update-title = Firmware version
dongle-settings-paired_trackers = Paired Trackers
dongle-settings-paired_trackers-empty = No trackers paired to this dongle yet.
dongle-settings-pair = Pair Tracker
dongle-settings-forget_tracker = Forget
dongle-settings-forget_tracker_aria = Forget { $name }
dongle-settings-telemetry-title = Live telemetry
dongle-settings-telemetry-select_trackers = Select trackers
dongle-settings-telemetry-select_trackers-summary = { $count } of { $total } trackers
dongle-settings-telemetry-show_min_max = Min/Max
dongle-settings-telemetry-chart_rssi = RSSI · dBm
dongle-settings-telemetry-chart_loss = Packet loss · %
dongle-settings-telemetry-chart_gaps = Loss gap events · TPS-relative packet gaps
dongle-settings-telemetry-footnote = Loss gap events mark regions where packet updates were delayed relative to the tracker's TPS rate. Darker and wider marks indicate longer drop durations.
# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Pause live feed
dongle-settings-telemetry-live-resume = Resume live feed


## Tracker part card info
tracker-part_card-unassigned = Unassigned

## Body assignment menu
body_assignment_menu = Where do you want this tracker to be?
body_assignment_menu-description = Choose a location where you want this tracker to be assigned. Alternatively, you can choose to manage all trackers at once instead of one by one.
body_assignment_menu-manage_trackers = Manage all trackers

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning =
    <b>Warning:</b> A neck tracker can be deadly if adjusted too tightly;
    the strap could cut off circulation to your head!
tracker_selection_menu-neck_warning-done = I understand the risks
tracker_selection_menu-neck_warning-cancel = Cancel

## Mounting menu
mounting_selection_menu = Which way is this tracker facing?
mounting_selection_menu-close = Close

## Sidebar settings
settings-advanced_section = Advanced settings
settings-sidebar-profiles = Profiles
settings-profiles-settings = Settings profiles
settings-profiles-settings-description = Your setup: trackers, outputs, resets, keybinds and every other setting. Switching applies it right away.
settings-profiles-user = User profiles
settings-profiles-user-description = The person wearing the trackers: height and body proportions.
settings-profiles-new_settings = New profile
settings-profiles-new_user = New profile
settings-profiles-default_name = Profile { $n }
settings-profiles-start_from = Start from
settings-profiles-start_from-defaults = Defaults
settings-profiles-start_from-copy = Copy of { $name }
settings-profiles-name = Profile name
settings-profiles-create = Create
settings-profiles-save = Save
settings-profiles-cancel = Cancel
settings-profiles-rename = Rename
settings-profiles-duplicate = Duplicate
settings-profiles-delete = Delete
settings-profiles-delete-active = Select another profile to delete this one
settings-profiles-delete_action = Delete
settings-profiles-delete_confirm = Delete "{ $name }"? This can't be undone.
settings-profiles-copy_name = { $name } copy
settings-profiles-error-invalid_kind = The profile type is missing.
settings-profiles-error-invalid_name = Names can only contain letters, numbers, spaces, - and _, up to 64 characters.
settings-profiles-error-already_exists = A profile with this name already exists.
settings-profiles-error-not_found = This profile doesn't exist anymore.
settings-profiles-error-is_active = The selected profile can't be deleted. Select another one first.
settings-sidebar-search = Search settings and pages
settings-sidebar-search-empty = Nothing matches your search
settings-sidebar-search-hint = Type to search every setting and page
settings-sidebar-search-navigate = Navigate
settings-sidebar-search-open = Open
settings-sidebar-search-close = Close
settings-search-section-page = Page
settings-search-manual_proportions = Manual Proportions
settings-sidebar-general = General
settings-sidebar-outputs = Outputs
settings-sidebar-routing = Bone Routing
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Resets
settings-sidebar-continuous_calibration = Continuous Calibration
settings-sidebar-tracking = Tracking
settings-sidebar-trackers = Trackers
settings-sidebar-interface = Interface
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap and VMC
settings-sidebar-utils = Utilities
settings-sidebar-serial = Device Console
settings-sidebar-logs = Logs
settings-sidebar-appearance = Appearance
settings-sidebar-home = Home Screen
settings-sidebar-checklist = Tracking checklist
settings-sidebar-behavior = Behaviour
settings-sidebar-firmware-tool = DIY Firmware Tool
settings-sidebar-vrc_warnings = VRChat Config Warnings
settings-sidebar-advanced = Advanced

## Bone routing settings
settings-routing = Bone Routing
settings-routing-description =
    Choose what each output sends.
    SteamVR/Monado, VRChat OSC and VMC can each get a different set of body parts.
settings-routing-mode = Routing mode
settings-routing-automatic-label = Automatic routing
settings-routing-automatic-description = Sends each bone to the best output so nothing is sent twice. Turn it off to choose the outputs for every bone yourself.
settings-routing-bone = Bone
settings-routing-cell-required = Mandatory for this output
settings-routing-cell-unavailable = Output is unavailable on this platform
settings-routing-cell-duplicate = Bone is routed to multiple outputs, which may show duplicate trackers in applications
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
        [one] is
        *[many] are
    } routed to multiple outputs ({ $outputs }), which may show duplicate trackers in applications.
settings-routing-outputs = Outputs
settings-routing-bones = Bones
settings-routing-bones-description = Turn off Automatic to pick the bones for each output yourself.
settings-routing-legend-sent = Sent
settings-routing-legend-not_sent = Supported, not sent
settings-routing-legend-unsupported = Not supported
settings-routing-legend-editable = Can be toggled
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $routed } of { $accepts } bones routed
settings-routing-output-badge-sending = Sending
settings-routing-output-sending-description = Connected and receiving bones.
settings-routing-output-badge-stopped = Not running
settings-routing-output-stopped-description = SteamVR or Monado driver not connected.
settings-routing-output-badge-idle = Idle
settings-routing-output-idle-description = Enabled, but a remote endpoint has not been found.
settings-routing-output-badge-off = Off
settings-routing-output-off-description = Disabled in its settings.
settings-routing-output-badge-empty = Nothing routed
settings-routing-output-empty-description = Enabled, but no bones have been routed to it.
settings-routing-output-badge-unavailable = Unavailable
settings-routing-output-unavailable-description = Output is unavailable on this platform.
settings-routing-group-spine = Spine & torso
settings-routing-group-legs = Legs
settings-routing-group-arms = Arms
settings-routing-group-fingers = Fingers
settings-routing-row-left_fingers = Left fingers
settings-routing-row-right_fingers = Right fingers
settings-routing-group-toes = Toes
settings-routing-row-left_toes = Left toes
settings-routing-row-right_toes = Right toes
settings-routing-hands-warning = When a compatible controller is connected, { -app-name } supplies data for the tracked finger joints. Without a controller, a virtual hand takes its place.
settings-routing-hands-question = Route this hand to SteamVR?
settings-routing-hands-warning-cancel = Cancel
settings-routing-hands-warning-done = Route hands
settings-routing-skeletal_hands = Route a hand to SteamVR for finger tracking. Compatible controllers keep their controls and supply data for untracked joints.
settings-routing-legs-foot_merge_note = For virtual tracker outputs, ankle (lower leg) and foot trackers combine into one foot tracker per leg, so fewer virtual trackers may be output than you wear. VMC still sends lower leg and foot bones separately.
settings-routing-virtual_hand_suppressed-note = Finger tracking continues during controller fallback. Without a controller, a virtual hand needs a wrist IMU and a finger sensor on the same hand.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Settings for the SlimeVR driver, used by SteamVR and Monado alike.
settings-driver-output_group = Output
settings-driver-data_group = Data sent
settings-driver-enable = Enable
settings-driver-enable-description = Send your trackers to and receive trackers from SteamVR or Monado through the SlimeVR driver. If this is off, they won't be able to connect to { -app-name } at all.
settings-driver-status-title = Status
settings-driver-status-connection = Driver connection
settings-driver-status-badge-connected = Connected
settings-driver-status-badge-waiting = Waiting
settings-driver-status-badge-disabled = Off
settings-driver-status-badge-unavailable = Unavailable
settings-driver-status-badge-not_sending = Not sending
settings-driver-status-connection-connected = A driver is connected and receiving your trackers.
settings-driver-status-connection-input_only = Virtual tracker output is off; headset and controller input remain active.
settings-driver-status-connection-no_trackers = A driver is connected, but no virtual trackers are being sent.
settings-driver-status-connection-waiting = Waiting for SteamVR or Monado to connect through the SlimeVR driver.
settings-driver-status-connection-disabled = Turned off, so nothing can connect.
settings-driver-status-connection-unavailable = This output does not exist on this platform.
settings-driver-status-trackers = Virtual trackers
settings-driver-status-trackers-count = { $count ->
    [one] 1 virtual tracker
   *[other] { $count } virtual trackers
}
settings-driver-status-trackers-off = Tracker output to SteamVR is turned off. Headset and controller input remain active.
settings-driver-status-trackers-empty-auto = No virtual trackers are currently available to send automatically. Check tracker assignments and Bone Routing.
settings-driver-status-trackers-empty-manual = No virtual trackers are currently being sent. Check selected bones in Bone Routing and hand tracking settings.
settings-driver-foot_merge_note = Ankle (lower leg) and foot trackers combine into one foot tracker per leg, so SteamVR / Monado may show fewer trackers than you wear.
settings-driver-bones = Bones sent
settings-driver-bones-description = Which bones this output sends is configured in Bone Routing.
settings-driver-bones-link = Open Bone Routing
settings-driver-velocity = Send velocity
settings-driver-velocity-description = Send linear and angular velocity data to the driver. Allows SteamVR/Monado tracker pose prediction and compatibility with applications that expect this data.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Controller tracking fallback
settings-driver-controller_fallback-description = Drive SteamVR controllers from calibrated arm and hand IMU trackers when optical controller tracking is lost or diverges. Requires the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Enable controller tracking fallback
settings-driver-controller_fallback-enable-description = Requires calibrated Upper Arm, Lower Arm, and Hand IMU trackers on each supported hand plus a 6DoF headset. Run a Full reset while holding your tracked controllers to pair the rigid offset.
settings-driver-controller_fallback-deadzone = Pose deadzone
settings-driver-controller_fallback-deadzone-description = Distance threshold between IMU and controller position before fallback takes over.
settings-driver-controller_fallback-interpolation = Smooth handover
settings-driver-controller_fallback-interpolation-description = Blend controller position and rotation smoothly when entering and leaving fallback within the interpolation range.
settings-driver-controller_fallback-interpolation_range = Interpolation range
settings-driver-controller_fallback-interpolation_range-description = Maximum distance across which handover blending is applied. Jumps larger than this snap immediately.
steamvr-fingers-reconnect-left = To enable finger tracking, turn the left controller off and back on.
steamvr-fingers-reconnect-right = To enable finger tracking, turn the right controller off and back on.
steamvr-fingers-reconnect-both = To enable finger tracking, turn both controllers off and back on.
settings-driver-controller_fallback-left_hand = Left controller
settings-driver-controller_fallback-right_hand = Right controller
settings-driver-controller_fallback-virtual_hand_suppressed = The virtual wrist tracker is paused to avoid duplicate poses. Finger tracking remains available.
settings-driver-controller_fallback-hook-peer_unsupported = The connected driver does not support Controller Tracking Fallback extensions. Switch to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-hook-runtime_unsupported = Controller pose interception is not supported on this platform architecture.
settings-driver-controller_fallback-hook-install_failed = Could not install the SteamVR controller pose hook in this session.
settings-driver-controller_fallback-state-unavailable = Unavailable
settings-driver-controller_fallback-state-checking = Checking
settings-driver-controller_fallback-state-needs_full_reset = Needs full reset
settings-driver-controller_fallback-state-pairing = Pairing
settings-driver-controller_fallback-state-armed = Armed
settings-driver-controller_fallback-state-overriding = Fallback active
settings-driver-controller_fallback-state-recovering = Handing back
settings-driver-controller_fallback-state-suspended = Suspended
settings-driver-controller_fallback-state_desc-unavailable = Fallback is not active for this hand.
settings-driver-controller_fallback-state_desc-checking = Verifying controller coordinate frame against SteamVR before arming.
settings-driver-controller_fallback-state_desc-needs_full_reset = Run a Full reset while holding the tracked controller to pair the offset.
settings-driver-controller_fallback-state_desc-pairing = Hold steady briefly to lock the controller-to-hand offset.
settings-driver-controller_fallback-state_desc-armed = Monitoring optical controller tracking; ready to take over on loss.
settings-driver-controller_fallback-state_desc-overriding = Driving the controller pose from your arm and hand IMU trackers.
settings-driver-controller_fallback-state_desc-recovering = Blending smoothly back to native controller tracking.
settings-driver-controller_fallback-state_desc-suspended = Temporarily paused while tracking is paused or IMU data is stale.
settings-driver-controller_fallback-availability-missing_hand_imu = Assign a physical IMU tracker to this hand.
settings-driver-controller_fallback-availability-missing_arm_imu = Assign physical Upper Arm and Lower Arm IMU trackers on this side.
settings-driver-controller_fallback-availability-needs_imu_calibration = Complete a Full reset to calibrate the arm and hand IMUs first.
settings-driver-controller_fallback-availability-source_unavailable = One or more arm/hand IMU trackers are offline or unavailable.
settings-driver-controller_fallback-availability-no_positional_head = Waiting for a live 6DoF headset position.
settings-driver-controller_fallback-availability-depends_on_controller = Arm chain depends on a SteamVR controller; assign physical IMUs to avoid a feedback loop.
settings-driver-controller_fallback-availability-paused = Tracking is currently paused.
settings-driver-controller_fallback-availability-reset_in_progress = Reset in progress.
settings-driver-controller_fallback-reason-tracking_lost = Native controller tracking lost; driving from IMUs.
settings-driver-controller_fallback-reason-stalled = Native controller pose stream stalled; driving from IMUs.
settings-driver-controller_fallback-reason-diverged = Controller pose diverged beyond deadzone; driving from IMUs.
settings-driver-controller_fallback-reason-awaiting_native_motion = Move the controller slightly in view to confirm optical tracking recovered.
settings-driver-controller_fallback-reason-native_model_disagreement = Native controller is moving smoothly but disagrees with IMU pose; recalibrate with a Full reset.
settings-driver-controller_fallback-reason-transform_mismatch = Controller frame self-check did not match SteamVR raw poses; override disabled for safety.
settings-driver-controller_fallback-reason-no_controller = No connected SteamVR controller detected for this hand.
settings-driver-controller_fallback-reason-space_unknown = Waiting for SteamVR standing playspace transform.
settings-driver-controller_fallback-reason-source_stale = Arm/hand IMU pose stream became stale; handed back to native tracking.
settings-driver-controller_fallback-reason-budget_exhausted = Short-occlusion limit reached; waiting for live controller tracking to return.
settings-driver-controller_fallback-mode-two_imu_armed = Monitoring with Upper Arm + Lower Arm IMUs for short occlusions.
settings-driver-controller_fallback-mode-two_imu_overriding = Driving short occlusion from Upper Arm + Lower Arm IMUs.

## Tracker mechanics
settings-general-mounting_method = Mounting calibration method
settings-general-mounting_method-pose_only = Only used by pose mounting calibration.
settings-general-mounting_method-description = What mounting calibration method to use to calibrate your trackers' mounting orientations.
settings-general-tracker_mechanics-filtering = Filtering
settings-general-tracker_mechanics-filtering-smoothing-strength = Smoothing strength
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Smooths out movement. Set to 0 to disable.
settings-general-tracker_mechanics-filtering-prediction-strength = Prediction strength
settings-general-tracker_mechanics-filtering-prediction-strength-description = Compensates for latency. Set to 0 to disable.
settings-general-fk_settings-reset_behaviour_group = Reset behaviour
settings-general-tracker_mechanics-yaw-reset-smooth-time = Yaw reset smooth time
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Smooths the trackers' rotations upon doing a yaw reset. 0s disables smoothing.
settings-general-tracker_mechanics-save_mounting_reset = Save automatic mounting calibration
settings-general-tracker_mechanics-save_mounting_reset-description =
    Saves the automatic mounting calibration for the trackers between restarts. Useful
    when wearing a suit where trackers don't move between sessions. <b>Not recommended for normal users!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Auto lying yaw reset
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description =
    Automatically align horizontal yaw using head and bone longitudinal axes when lying supine or on your side.
    Keep your legs straight and chin neutral when resetting on your side.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = On a physical M-series iPad, enable SlimeNRF in Settings → General → Drivers.
hid-forward-title = Remote receivers
hid-forward-description = Receive or forward SlimeNRF USB receivers over the network.
hid-forward-host = Receive
hid-forward-relay = Forward
hid-forward-host-help = Use receivers attached to another device. Start listening, then pair the two devices.
hid-forward-relay-help = Send this device’s USB receivers to a trusted host. The host can control them and update their firmware.
hid-forward-name = Device name
hid-forward-port = UDP port
hid-forward-port-error = Enter a port from 1 to 65535.
hid-forward-target = Host address or pairing link
hid-forward-search = Find hosts
hid-forward-searching = Looking for hosts on this network…
hid-forward-verify = Check the code on both devices. Pair only if they match.
hid-forward-match = Codes match
hid-forward-reject = Reject
hid-forward-wait = Waiting for the other device…
hid-forward-link-help = Use this address for manual pairing, or send a one-time link privately. A new link cancels the previous one.
hid-forward-copy = Copy pairing link
hid-forward-cancel-link = Cancel link
hid-forward-trusted = Trusted devices
hid-forward-forget = Forget { $name }?
hid-forward-remote = Remote
hid-forward-network = Network loss { $loss }
hid-forward-radio = Radio loss { $loss }
hid-forward-jitter = Jitter { $time }
hid-forward-redundancy = Redundancy { $mode }
hid-forward-permission = Local network access
hid-forward-permission-help = Allow access to find devices and connect to a host on your network.
hid-forward-allow = Allow access
hid-forward-awake = Keep screen on while forwarding
hid-forward-awake-help = Low-latency Wi-Fi works only while the app is in the foreground and the screen is on.
hid-forward-active = Active trackers and forwarded receivers · { $count }
hid-forward-invalid-target = Enter a valid host address and port or a pairing link.
hid-forward-denied = Pairing was rejected or expired. Start again on both devices.
hid-forward-pin-changed = The host identity changed. Verify the device before forgetting its saved identity.
hid-forward-interfaces = Available interfaces
hid-forward-redundancy-mode = Motion redundancy
hid-forward-redundancy-mode-help = Auto enables packet copies only when network loss is detected. Force a fixed level for noisy Wi-Fi or testing.
hid-forward-redundancy-auto = Auto
hid-forward-redundancy-off = Off
hid-forward-redundancy-copy1 = Force Copy-1
hid-forward-redundancy-copy2 = Force Copy-2
hid-forward-battery = Background battery usage
hid-forward-battery-restricted = Optimized
hid-forward-battery-unrestricted = Unrestricted
hid-forward-battery-restricted-help = Battery optimization can pause or disconnect forwarding when the screen turns off. Allow unrestricted background usage for reliable screen-off forwarding.
hid-forward-battery-unrestricted-help = Unrestricted background usage is enabled. Some devices may still limit Wi-Fi latency or USB power while the screen is off.
hid-forward-battery-allow = Allow unrestricted
hid-forward-service-inactive = The Android foreground tracking service is not running. Reopen the app or allow notifications and background activity in system settings.

settings-general-tracker_mechanics-magnetometer_group = Magnetometer
settings-general-tracker_mechanics-connection_group = Connection
settings-general-tracker_mechanics-use_mag_on_all_trackers = Enable magnetometers on supported Wi-Fi trackers
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Magnetometers reduce drift in stable magnetic fields. You can disable them per tracker. HID trackers report their own setting independently. <b>Keep trackers powered on while switching this setting.</b>
settings-general-tracker_mechanics-trackers_over_usb = Trackers over USB
settings-general-tracker_mechanics-trackers_over_usb-description =
    Enables receiving HID tracker data over USB. Make sure connected trackers have <b>connection over HID</b> enabled!
settings-general-tracker_mechanics-timeout_delay = Timeout delay
settings-general-tracker_mechanics-timeout_delay-description = How long until a tracker is marked as '{ tracker-status-disconnected }' when the connection is lost.

settings-continuous_calibration-description = Each 6-axis tracker corrects its own yaw drift at rest. During motion, calibration uses joint movement and torso translation. Fast turns and impacts pause leg corrections. Trackers using a magnetometer or optical reference keep their own heading.
settings-continuous_calibration-enabled-label = Enable Continuous Calibration
settings-continuous_calibration-enabled-label-description = Automatically correct yaw drift on 6-axis trackers. Turning this off clears learned heading corrections.
settings-continuous_calibration-status_group = Status
settings-continuous_calibration-status-correction = Correction
settings-continuous_calibration-status-position = Current detected position
settings-continuous_calibration-position-unknown = Not recognized
settings-continuous_calibration-position-standing = Standing
settings-continuous_calibration-position-sitting = Sitting
settings-continuous_calibration-position-flat = On the floor
settings-continuous_calibration-position-kneeling = Kneeling
settings-continuous_calibration-trackers-missing = No tracker for: { $parts }.
settings-continuous_calibration-status-badge-disabled = Off
settings-continuous_calibration-status-badge-correcting = Active
settings-continuous_calibration-status-badge-not_correcting = Not correcting
settings-continuous_calibration-status-text-disabled = Enable Continuous Calibration to correct yaw drift on 6-axis trackers.
settings-continuous_calibration-status-text-correcting = Calibration keeps the last correction when motion makes drift hard to measure.
settings-continuous_calibration-trackers_group = Active trackers
settings-continuous_calibration-tracker-tracking = Tracking
settings-continuous_calibration-tracker-bypass-mag = Magnetometer
settings-continuous_calibration-tracker-bypass-ref = Optical reference
settings-continuous_calibration-tracker-none = No assigned trackers connected yet.
settings-continuous_calibration-tracker-sigma = Uncertainty ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Mounting mismatch ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Moving trackers are not corrected in this pose.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Ready
settings-continuous_calibration-status-badge-pose-not_recorded = Not recorded
settings-continuous_calibration-status-badge-pose-disabled = Turned off
settings-continuous_calibration-status-badge-pose-unknown = Unrecognized
settings-continuous_calibration-status-pose-ready = Moving trackers can be corrected with this pose.
settings-continuous_calibration-status-pose-not_recorded = Record this pose so moving trackers can be corrected in it.
settings-continuous_calibration-status-pose-disabled = This pose is turned off, so moving trackers are not corrected in it.
settings-continuous_calibration-status-pose-unknown = Your position does not match any pose, so moving trackers are not corrected.
settings-continuous_calibration-status-largest_correction = Largest correction
settings-continuous_calibration-status-largest_correction-part = { $part }, since your last reset.
settings-continuous_calibration-status-largest_correction-none = No tracker was corrected since your last reset.
settings-continuous_calibration-status-largest_correction-off = Nothing is corrected while Continuous Calibration is off.
settings-continuous_calibration-poses_group = Relaxed poses
settings-continuous_calibration-poses_group-description = Continuous Calibration needs to know how your legs rest in each pose you play in. Record the ones you use. Only your legs and torso are used; your arms and hands can be anywhere.
settings-continuous_calibration-pose-standing = Standing
settings-continuous_calibration-pose-standing-description = Stand relaxed with your legs in their natural stance.
settings-continuous_calibration-pose-sitting = Sitting in a chair
settings-continuous_calibration-pose-sitting-description = Sit relaxed in a chair, feet touching the floor.
settings-continuous_calibration-pose-flat = Sitting on the floor or lying on your back
settings-continuous_calibration-pose-flat-description = Sit relaxed on the floor with your legs in front of you.
settings-continuous_calibration-badge-recorded = Recorded
settings-continuous_calibration-badge-not_recorded = Not recorded
settings-continuous_calibration-badge-default = Default
settings-continuous_calibration-record = Record
settings-continuous_calibration-record_again = Record again
settings-continuous_calibration-toggle-record_first = Record this pose first
settings-continuous_calibration-debug-label = Debugging
settings-continuous_calibration-debug-description = Please include your settings when reporting problems about Continuous Calibration.
settings-continuous_calibration-debug-copy-label = Copy settings to clipboard
settings-continuous_calibration-debug-copy-short = Copy

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Cancel
settings-continuous_calibration-recorder-step-trackers = Trackers
settings-continuous_calibration-recorder-step-full_reset = Full reset
settings-continuous_calibration-recorder-step-mounting = Mounting calibration
settings-continuous_calibration-recorder-step-feet_mounting = Feet calibration
settings-continuous_calibration-recorder-step-record = Record pose
settings-continuous_calibration-recorder-trackers-intro = Continuous Calibration needs a chest, waist or hip tracker plus both thighs and both ankles.
settings-continuous_calibration-recorder-trackers-assign = Assign trackers
settings-continuous_calibration-recorder-full_reset-intro = Poses are measured from calibrated trackers, so your trackers need a full reset first.
settings-continuous_calibration-recorder-mounting-intro = Your leg directions are measured from how the trackers are mounted, so they need calibrating first.
settings-continuous_calibration-recorder-feet_mounting-intro = Your foot angles are measured from how the feet trackers are mounted, and your feet have a calibration of their own.
settings-continuous_calibration-recorder-arms = Arms and hands can be anywhere.
settings-continuous_calibration-recorder-record-step-0 = 1. Press "Start", then get into the pose.
settings-continuous_calibration-recorder-record-step-1 = 2. Hold still. The pose is saved as soon as all your trackers are still.
settings-continuous_calibration-recorder-start = Start
settings-continuous_calibration-recorder-start_over = Start over
settings-continuous_calibration-recorder-try_again = Try again
settings-continuous_calibration-recorder-redo_preparation = Redo preparation
settings-continuous_calibration-recorder-live-hold = Hold the pose and keep your trackers still.
settings-continuous_calibration-recorder-live-wrong_pose = Wrong pose.
settings-continuous_calibration-recorder-live-detected = Detected: { $position }.
settings-continuous_calibration-recorder-live-not_still = Some trackers did not stay still.
settings-continuous_calibration-recorder-live-missing = Some trackers are missing.
settings-continuous_calibration-recorder-live-not_calibrated = Your trackers need a reset first.
settings-continuous_calibration-recorder-part-upper_body = Upper body
settings-continuous_calibration-recorder-state-still = Still
settings-continuous_calibration-recorder-state-moving = Moving

## Keybinds Page
settings-keybinds-description = Change keybinds for various shortcuts
keybind_config-keybind_name = Keybind
keybind_config-keybind_value = Combination
keybind_config-keybind_delay = Delay (seconds)
settings-keybinds_full-reset = Full reset
settings-keybinds_yaw-reset = Yaw reset
settings-keybinds_mounting-reset = Mounting reset
settings-keybinds_feet-mounting-reset = Feet mounting reset
settings-keybinds_pause-tracking = Pause tracking
settings-keybinds_reset-all-button = Reset all
settings-keybinds-system-managed-description = Your desktop manages global shortcuts itself, so they have to be changed from your system settings.
settings-keybinds-open-system-settings-button = Open system settings
settings-keybinds-system-managed-hint = Set in system settings
settings-keybinds-unsupported-description = Global keybinds are not supported on this platform.
settings-sidebar-keybinds = Keybinds
settings-keybinds-recorder-modal-title = Assign keybind for
settings-keybinds-recorder-modal-unbind-button = Unbind
settings-keybinds-recorder-modal-done-button = Done
settings-keybinds-recorder-modal-cancel-button = Cancel
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Already used by { $name }
settings-keybinds-click-to-record = Click to record shortcut
settings-keybinds-change-shortcut = Click to change shortcut
settings-keybinds-reset-single = Reset keybind to default
settings-reset-single = Reset this setting to its default
settings-keybinds-recorder-hint-recording = Hold the keys you want, then release them
settings-keybinds-error-unsupported-key = That key can't be used in a shortcut
settings-keybinds-error-add-modifier = Hold Ctrl, Alt, or Super with that key


## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Floor clip
# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Skating correction
settings-general-fk_settings-leg_tweak-toe_snap = Toe snap
settings-general-fk_settings-leg_tweak-foot_plant = Foot plant
settings-general-fk_settings-leg_tweak-skating_correction-amount = Skating correction strength
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = A higher value will result in more aggressive correction at the cost of accuracy during certain movements.
settings-general-fk_settings-leg_tweak-skating_correction-description = Corrects for foot sliding, but can decrease accuracy during certain movements.
settings-general-fk_settings-leg_tweak-floor_clip-description = Prevents feet clipping through the floor by shifting them up when they do.
settings-general-fk_settings-leg_tweak-toe_snap-description = When not using feet trackers, guesses the rotation of your feet when going on your tippy toes.
settings-general-fk_settings-leg_tweak-foot_plant-description = When not using feet trackers, keeps your feet parallel to the ground when they touch it.
settings-general-fk_settings-leg_fk = Leg tracking
settings-general-fk_settings-knee_separation = Knee separation angle
settings-general-fk_settings-knee_separation-description = Positive values move the knees apart, negative values bring them closer. The angle applies to each thigh.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Force feet mounting calibration
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Force feet mounting calibration during body mounting calibration.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Pose mounting foot outward angle
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = How far each foot points outward during pose mounting calibration. The default is 0 degrees.
settings-general-fk_settings-constraints_group = Constraints
settings-general-fk_settings-enforce_joint_constraints = Skeletal limits
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Prevents joints from rotating past their limit
settings-general-fk_settings-position_group = Position tracking
settings-general-fk_settings-ik = Position data
settings-general-fk_settings-ik-use_position-description = Uses position data from trackers that provide it for IK. When enabling this, make sure to full reset and recalibrate in game.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Reset HMD attitude
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Reset a VR headset's vertical rotation upon doing a full reset. Useful when wearing one on the forehead for VTubing or mocap. Do not enable for VR.
settings-general-fk_settings-arms_mounting_reset_mode = Arms mounting reset mode
settings-general-fk_settings-arms_mounting_reset_mode-description = Change which arm pose is expected for mounting reset.
settings-general-fk_settings-arms_mounting_reset_mode-back = Back
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Expects your upper arms going back and your lower arms going forward. Recommended for VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T-pose
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Expects your arms to be raised to the sides.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Forward
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Expects your arms to be raised forward. Recommended for VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Skeleton ratios
settings-general-fk_settings-skeleton_settings-ratios-description = Tweak the behaviour of the skeleton. You may need to adjust your proportions after changing these.
settings-general-fk_settings-skeleton_settings-spine_curvature = Spine curvature
settings-general-fk_settings-skeleton_settings-spine_curvature-description = How much the spine curves when bending instead of remaining straight. Use a lower value for stiffer movements or a higher one for more flexible movements.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Estimate missing spine trackers from upper to lower
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = For missing spine trackers, how much to rely on the lower trackers instead of the upper trackers. Use a lower value for more hip isolation or a higher one to increase stability lying down.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Interpolate the upper legs' twists with the lower legs'
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = How much the twist of your upper legs follows your lower legs. Use a lower value for motion capture or a higher one for VR.
settings-general-fk_settings-knee_alignment = Lower-leg alignment compensation
settings-general-fk_settings-knee_alignment-description = Compensates knock-knee (valgus) or bow-leg (varus) lower-leg roll independently for standing and 90° bent knees. Positive tilts ankles outward; negative tilts inward.
settings-general-fk_settings-knee_alignment-standing_left = Left lower leg (standing)
settings-general-fk_settings-knee_alignment-standing_left-description = Outward (+) or inward (-) left shin roll offset when standing straight.
settings-general-fk_settings-knee_alignment-standing_right = Right lower leg (standing)
settings-general-fk_settings-knee_alignment-standing_right-description = Outward (+) or inward (-) right shin roll offset when standing straight.
settings-general-fk_settings-knee_alignment-bent_left = Left lower leg (90° bent)
settings-general-fk_settings-knee_alignment-bent_left-description = Outward (+) or inward (-) left shin tilt when the knee is bent 90° (such as sitting).
settings-general-fk_settings-knee_alignment-bent_right = Right lower leg (90° bent)
settings-general-fk_settings-knee_alignment-bent_right-description = Outward (+) or inward (-) right shin tilt when the knee is bent 90° (such as sitting).
settings-general-fk_settings-self_localization-title = Mocap mode
settings-general-fk_settings-self_localization-description = Estimates how your body moves through space when head position is unavailable. Measured head position takes priority. This mode is optional for both BVH and VMC.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Tracker actions
settings-general-gesture_control-description = Allows resets to be triggered by tapping a tracker repetitively or pressing its button.
# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps = { $amount ->
    [one] 1 tap
    *[other] { $amount } taps
}
# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers = { $amount ->
    [one] 1 tracker
    *[other] { $amount } trackers
}
settings-general-gesture_control-BUTTON = Button
settings-general-gesture_control-TAP = Tap
settings-general-gesture_control-BOTH = Both
settings-general-gesture_control-column-action = Action
settings-general-gesture_control-column-tracker = Tracker
settings-general-gesture_control-column-method = Method
settings-general-gesture_control-column-taps = Taps
settings-general-gesture_control-column-delay = Delay
settings-general-gesture_control-yawReset-name = Yaw reset
settings-general-gesture_control-fullReset-name = Full reset
settings-general-gesture_control-mountingReset-name = Mounting calibration
# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Taps trackers over threshold
settings-general-gesture_control-numberTrackersOverThreshold-description = Increase this value if tap detection is not working. Do not increase it above what is needed to make it work in order to prevent false positives.

## Appearance settings
settings-interface-appearance = Appearance
settings-interface-appearance-text_group = Text
settings-interface-appearance-language_group = Language
settings-utils-advanced-developer_group = Developer
settings-general-interface-dev_mode = Developer mode
settings-general-interface-dev_mode-description = This mode can be useful if you need in-depth data or to interact with connected trackers on a more advanced level.
settings-general-interface-theme = Colour theme
settings-general-interface-theme-description = The colours used across the whole interface.
settings-general-interface-lang = Select language
settings-general-interface-lang-description = Change the default language.
settings-general-interface-lang-placeholder = Select the language to use
# Keep the font name untranslated
settings-interface-appearance-font = GUI font
settings-interface-appearance-font-description = This changes the font used by the interface.
settings-interface-appearance-font-placeholder = Default font
settings-interface-appearance-font-os_font = OS font
settings-interface-appearance-font-dangofbt_font = Default font
settings-interface-appearance-font_size = Base font scaling
settings-interface-appearance-font_size-description = This affects the font size of the whole interface except this settings panel.

## Notification settings
settings-general-interface-feedback_sound = Feedback sound
settings-general-interface-feedback_sound-description = This option plays a sound when a reset is triggered.
settings-general-interface-feedback_sound-volume = Feedback sound volume
settings-general-interface-feedback_sound-volume-description = How loud the reset sound is.
settings-general-interface-connected_trackers_warning = Connected trackers warning
settings-general-interface-connected_trackers_warning-description = This option will show a pop-up every time you try exiting { -app-name } while having one or more connected trackers. It reminds you to turn off your trackers when you are done to preserve battery life.

## Behavior settings
settings-interface-behavior = Behaviour
settings-interface-notifications = Notifications
settings-interface-behavior-desktop_group = Desktop
settings-interface-behavior-input_group = Input
settings-interface-behavior-privacy_group = Privacy
settings-general-interface-use_tray = Minimize to system tray
settings-general-interface-use_tray-description = Lets you close the window without closing the { -app-name } Server so you can continue using it without having the GUI bother you.
settings-general-interface-discord_presence = Share activity on Discord
settings-general-interface-discord_presence-description = Tells your Discord client that you are using { -app-name } along with the number of IMU trackers you are using.
settings-general-interface-discord_presence-message = { $amount ->
    [0] Using { -app-name }
    [one] Using 1 tracker
    *[other] Using { $amount } trackers
}
settings-interface-behavior-error_tracking = Error collection via Sentry.io
settings-interface-behavior-error_tracking-label = Send errors to developers
settings-interface-behavior-error_tracking-summary = Share error reports and diagnostic data so bugs can be found and fixed.
settings-interface-behavior-error_tracking-unconfigured = No error reporting endpoint is configured. Error reports are not sent to SlimeVR or any external server.
settings-interface-behavior-error_tracking-no_personal_data = <b>We do not collect personal information</b> such as your IP address or wireless credentials. { -app-name } values your privacy!
settings-interface-behavior-error_tracking-collects = To provide the best user experience, we collect:
settings-interface-behavior-error_tracking-collects-errors = Error reports and performance metrics
settings-interface-behavior-error_tracking-collects-system = Operating system and tracker hardware information
settings-interface-behavior-error_tracking-collects-recordings = Recordings of the { -app-name } interface (text fields are hidden)
settings-interface-behavior-error_tracking-collects-usage = Which features you use
settings-interface-behavior-error_tracking-collects-proportions = Your body proportions, to help us improve automatic proportions
settings-interface-behavior-error_tracking-footer = This data is linked to a random ID, not to your identity, and helps us detect bugs and issues with { -app-name }. It is collected via Sentry.io.
settings-interface-behavior-error_tracking-details = What we collect

settings-interface-behavior-bvh_directory = Directory to save BVH recordings
settings-interface-behavior-bvh_directory-description = Leave blank to choose a file each time. Changes apply to the next recording.
settings-interface-behavior-bvh_directory-label = Directory for BVH recordings
settings-interface-behavior-bvh_directory-browse = Choose folder…
settings-interface-behavior-bvh_directory-clear = Clear
settings-interface-behavior-bvh_directory-placeholder = Ask where to save each time
settings-interface-behavior-skeleton_mesh = Skeleton preview style
settings-interface-behavior-skeleton_mesh-description = Draw the body preview with solid 3D shapes instead of simple lines. Turn this off on low-end machines.
settings-interface-behavior-skeleton_mesh-label = Use 3D shapes
settings-interface-behavior-skeleton_mesh-lines = Lines
settings-interface-behavior-skeleton_mesh-mesh = 3D shapes
settings-interface-behavior-controller_nav = Game controller navigation
settings-interface-behavior-controller_nav-description = Move focus around the interface with a game controller: the D-pad or left stick move between controls, A activates, B goes back, only while a controller is connected. Holding Ctrl or Alt with the arrow keys always moves focus the same way.

## Serial settings
settings-serial = Device Console
# This cares about multilines
settings-serial-description =
    This is a live information feed for USB serial and HID device consoles.
    May be useful to debug firmware or hardware issues.
settings-serial-connection_lost = Connection to device lost. Reconnecting...
settings-serial-busy = The device is in use by a firmware update, the console will resume afterwards
settings-serial-opening = Connecting to device...
settings-serial-open_failed = Could not open the device console. Check that no other program is using it and that you have permission to access it.
settings-serial-no_port = No device selected
settings-serial-reboot = Reboot
settings-serial-factory_reset = Factory Reset
# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning =
    <b>Warning:</b> This will reset the tracker to factory settings.
    Which means Wi-Fi and calibration settings <b>will all be lost!</b>
settings-serial-factory_reset-warning-ok = I know what I'm doing
settings-serial-factory_reset-warning-cancel = Cancel
settings-serial-serial_select = Select a device
settings-serial-get_wifi_scan = Get Wi-Fi Scan
settings-serial-enter_pairing = Enter Pairing
settings-serial-exit_pairing = Exit Pairing
settings-serial-calibrate = Calibrate
settings-serial-six_side_calibrate = 6-Side Calibrate
settings-serial-dfu = Enter DFU
settings-serial-meow = Meow!
settings-serial-save_logs = Save To File
settings-serial-send_command = Send
settings-serial-send_command-placeholder = Command...
settings-serial-history = Command history
settings-serial-disconnect = Disconnect
settings-serial-connect = Connect
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning =
    <b>Warning:</b> Running console commands can lead to data loss or brick the trackers.
settings-serial-send_command-warning-ok = I know what I'm doing
settings-serial-send_command-warning-cancel = Cancel
settings-serial-search = Search output
settings-serial-commands = Commands
settings-serial-module = Module
settings-serial-module-all = All modules
settings-serial-keep_open = Keep open
settings-serial-keep_open-tooltip = Keep the device console open and recording logs when switching pages.
settings-serial-port-offline_history = offline · { $count } lines
settings-serial-topbar-active = Console: { $port }
settings-serial-topbar-reconnecting = Console: { $port } (reconnecting…)
settings-serial-topbar-disconnect = Disconnect device console
settings-serial-event-connected = Connected to { $port } ({ $baud } baud)
settings-serial-event-reconnected = Reconnected to { $port } ({ $baud } baud)
settings-serial-event-disconnected = Disconnected
settings-serial-event-connection_lost = Connection lost ({ $reason }); reconnecting…
settings-serial-event-reconnect_failed = Reconnect failed for { $port }: { $reason }
settings-serial-event-open_failed = Could not open { $port }: { $reason }
settings-serial-event-scan_failed = Could not list console devices: { $reason }
settings-serial-event-paused_for_tool = Paused while another tool uses the device
settings-serial-event-resumed_after_tool = Resumed connection to { $port } ({ $baud } baud)

## Logs settings
settings-logs = Logs
settings-logs-description = Follow the logs live. When you ask for help, export them and attach the .zip file to your message.
settings-logs-tab-live = Live
settings-logs-tab-files = Files ({ $count })
settings-logs-copy = Copy shown lines
settings-logs-export_all = Export all logs (.zip)
settings-logs-export-title = Export logs
settings-logs-export-all = All log files (.zip)
settings-logs-export-all-description = Every log file, for bug reports
settings-logs-export-source = { $source } files only (.zip)
settings-logs-export-selected =
    { $count ->
        [one] Export 1 selected file (.zip)
       *[other] Export { $count } selected files (.zip)
    }
settings-logs-sources = Sources
settings-logs-module = Module
settings-logs-module-all = All modules
settings-logs-source-all = All
settings-logs-source-dangofbt_server = Server
settings-logs-source-gui = GUI
settings-logs-source-openvr_driver = OpenVR driver
settings-logs-source-bindings_provider = SteamVR shortcuts
settings-logs-level = Level
settings-logs-level-debug = Debug
settings-logs-level-info = Info
settings-logs-level-warn = Warning
settings-logs-level-error = Error
settings-logs-logger = Logger
settings-logs-logger-all = All
settings-logs-search = Search messages
settings-logs-filters = Filters
settings-logs-details-show = Show details
settings-logs-details-hide = Hide details
settings-logs-new_lines =
    { $count ->
        [one] 1 new line
       *[other] { $count } new lines
    }
settings-logs-status-live = Live
settings-logs-status-paused = Paused
settings-logs-status-file = File
settings-logs-lines =
    { $total ->
        [one] 1 line
       *[other] { $total } lines
    }
settings-logs-lines-filtered = { $shown } of { $total } lines
settings-logs-pause = Pause
settings-logs-resume = Resume
settings-logs-clear = Clear view
settings-logs-open_folder = Open logs folder
settings-logs-back = Back to files
settings-logs-viewing = Viewing { $name }
settings-logs-files-empty = No log files yet.
settings-logs-files-current = current
settings-logs-files-part = Part { $part }
settings-logs-files-count =
    { $count ->
        [one] 1 file
       *[other] { $count } files
    }
settings-logs-files-view = View
settings-logs-files-save = Save
settings-logs-order-oldest_first = Oldest first
settings-logs-order-newest_first = Newest first
settings-logs-jump_latest = Jump to latest

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = In the VRChat Action Menu, turn on Options > OSC > Enabled. You can receive avatar information even when SteamVR handles tracking.
settings-osc-vrchat-output_group = Output
settings-osc-vrchat-network_group = Network
settings-osc-vrchat-enable = OSC trackers
settings-osc-vrchat-enable-description = Send tracker poses to VRChat over OSC. Use this for standalone VRChat.
settings-osc-vrchat-avatar = Receive avatar information
settings-osc-vrchat-avatar-description = Headset height and wrist distance come from your tracking system, not the avatar skeleton.
settings-osc-vrchat-avatar-id = Avatar ID
settings-osc-vrchat-eye-height = Avatar eye height (scaled)
settings-osc-vrchat-headset-height = Headset height (tracking space)
settings-osc-vrchat-wrist-distance = Distance between wrists
settings-osc-vrchat-wrist-hint = In VRChat, open Tracking & IK and allow sharing head and wrist tracking data over OSC.
settings-osc-vrchat-waiting = Not received yet
settings-driver-tracker-output = Send trackers to SteamVR
settings-driver-tracker-output-description = Turning this off keeps headset and controller input connected.
settings-routing-dual-title = Two tracker outputs
settings-routing-dual-auto = Automatic routing gives SteamVR priority. Sending the same body part over both connections in manual mode can make duplicate trackers appear in VRChat.
settings-routing-dual-overlap = Both outputs are set to send the same body parts. VRChat may show two sets of trackers.
settings-routing-only-driver = Use SteamVR only
settings-routing-only-osc = Use OSC only
settings-routing-keep-both = Keep both outputs
settings-osc-vrchat-network = Network ports
settings-osc-vrchat-network-port_in =
    .label = Port In
    .placeholder = Port in (default: 9001)
settings-osc-vrchat-network-port_out =
    .label = Port Out
    .placeholder = Port out (default: 9000)
settings-osc-vrchat-network-address = Network address
settings-osc-vrchat-network-address-description-v1 = Choose which address to send out data to. Can be left untouched for VRChat.
settings-osc-vrchat-network-address-placeholder = VRChat IP address

## VRChat OSC status
settings-osc-vrchat-status-title = Status
settings-osc-vrchat-status-input = Input
settings-osc-vrchat-status-tracking = Tracking data
settings-osc-vrchat-status-output = Output
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Not listening
settings-osc-vrchat-status-input-listening = Listening on port {$port}
settings-osc-vrchat-status-input-last-data = Last data from VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = No data received from VRChat yet.
settings-osc-vrchat-status-tracking-received = Last pose received: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat is connected, but isn't sending head/wrist tracking data. Turn on the OSC tracking data toggle in VRChat's settings. <OscTrackingLink>See how to enable it.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Waiting for VRChat to connect.
settings-osc-vrchat-status-output-idle = No target
settings-osc-vrchat-status-output-waiting = Target {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Sending to {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Target {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Last frame sent: {$elapsed}
settings-osc-vrchat-status-output-no-frame = No frame sent yet.
settings-osc-vrchat-status-source-manual = manual
settings-osc-vrchat-status-source-auto = auto-detected
settings-osc-vrchat-status-oscquery-disabled = OSCQuery off
settings-osc-vrchat-status-oscquery-advertising = Advertising on port {$port}
settings-osc-vrchat-status-oscquery-searching = No VRChat clients found yet.
settings-osc-vrchat-status-oscquery-manual = Manual network settings are in use.
settings-osc-vrchat-status-oscquery-discovered-title = Discovered VRChat clients:
settings-osc-vrchat-status-oscquery-switch = Switch
settings-osc-vrchat-status-oscquery-active = Active
settings-osc-vrchat-status-network-mode = Network mode
settings-osc-vrchat-status-network-mode-auto = Automatic
settings-osc-vrchat-status-network-mode-manual = Manual
settings-osc-vrchat-status-network-mode-manual_only = Only used while the network mode is manual.
settings-osc-vrchat-status-network-mode-description = Automatic mode discovers VRChat through OSCQuery. Manual mode uses the configured address and ports.
settings-osc-vrchat-status-network-manual-description = Configure the local input port and the VRChat OSC target manually.

settings-osc-vrchat-status-badge-idle = Idle
settings-osc-vrchat-status-badge-listening = Listening
settings-osc-vrchat-status-badge-ready = Ready
settings-osc-vrchat-status-badge-found = Found
settings-osc-vrchat-status-badge-searching = Searching
settings-osc-vrchat-status-badge-disabled = Disabled
settings-osc-vrchat-status-badge-error = Error
settings-osc-vrchat-status-badge-received = Received
settings-osc-vrchat-status-badge-not-sent = Not sent
settings-osc-vrchat-status-badge-unknown = Unknown

## VMC OSC settings
settings-osc-vmc = Virtual Motion Capture
settings-osc-vmc-description = Use VMC (Virtual Motion Capture) to send bone data from { -app-name } to other apps and receive their bone data.
settings-mocap-position_group = Mocap positioning
settings-mocap-bvh_group = BVH recording
settings-osc-vmc-output_group = VMC streaming
settings-osc-vmc-network_group = Network
settings-osc-vmc-enable = Enable VMC
settings-osc-vmc-enable-description = Toggle the sending and receiving of data.
settings-osc-vmc-network = Network ports
settings-osc-vmc-network-description = Set the ports for listening and sending data via VMC.
settings-osc-vmc-network-port_in =
    .label = Port In
    .placeholder = Port in (default: 39540)
settings-osc-vmc-network-port_out =
    .label = Port Out
    .placeholder = Port out (default: 39539)
settings-osc-vmc-network-address = Network address
settings-osc-vmc-network-address-description = Choose which address to send out data at via VMC.
settings-osc-vmc-network-address-placeholder = IPv4 address
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = VRM Model
settings-osc-vmc-vrm-description = Load a VRM or GLB model to use its bone proportions for VMC.
settings-osc-vmc-vrm-untitled_model = Untitled model
settings-osc-vmc-vrm-file_select = Drag & drop a model to use, or <u>browse</u>
settings-osc-vmc-anchor_hip = Anchor at hips
settings-osc-vmc-anchor_hip-description = Keeps the hips in place when you stream while seated. Turn this off to let the hips follow your movements.
settings-osc-vmc-mirror_tracking = Mirror tracking
settings-osc-vmc-mirror_tracking-description = Mirror the tracking horizontally.
settings-osc-vmc-status-input = Input
settings-osc-vmc-status-output = Output
settings-osc-vmc-status-vrm = VRM model
settings-osc-vmc-status-input-idle = Not listening
settings-osc-vmc-status-input-listening = Listening on port {$port}
settings-osc-vmc-status-input-last-data = Last data received: {$elapsed}.
settings-osc-vmc-status-input-no-data = No data received yet.
settings-osc-vmc-status-output-idle = No target
settings-osc-vmc-status-output-waiting = Target {$address}:{$port}, no frame sent yet
settings-osc-vmc-status-output-sending = Sending to {$address}:{$port}
settings-osc-vmc-status-output-target = Target {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Last frame sent: {$elapsed}.
settings-osc-vmc-status-output-no-frame = No frame sent yet.
settings-osc-vmc-status-vrm-none = No model loaded, using estimated bone offsets.
settings-osc-vmc-status-vrm-loaded = Model loaded, using its bone offsets.
settings-osc-vmc-status-title = Status
settings-osc-vmc-status-badge-idle = Idle
settings-osc-vmc-status-badge-listening = Listening
settings-osc-vmc-status-badge-ready = Ready
settings-osc-vmc-status-badge-disabled = Disabled
settings-osc-vmc-status-badge-error = Error

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = The in and out ports can't be the same!
settings-osc-common-network-port_banned_error = The port { $port } can't be used!

## Advanced settings
settings-utils-advanced = Advanced

settings-utils-advanced-danger_zone = Danger zone
settings-utils-advanced-danger_zone-description = These actions delete your settings and cannot be undone.

settings-utils-advanced-reset-gui = Reset GUI settings
settings-utils-advanced-reset-gui-description = Restore the default settings for the interface.
settings-utils-advanced-reset-gui-label = Reset GUI
settings-utils-advanced-reset-server = Reset tracking settings
settings-utils-advanced-reset-server-description = Switch back to the default profiles and restore their default tracking settings.
settings-utils-advanced-reset-server-label = Reset tracking
settings-utils-advanced-reset-all = Reset all settings
settings-utils-advanced-reset-all-description = Restore the default settings for the interface, and switch back to the default profiles with their default tracking settings.
settings-utils-advanced-reset-all-label = Reset all
settings-utils-advanced-reset_warning =
        <b>Warning:</b> This will reset { $type ->
            [gui] your GUI
            [server] your tracking
            *[all] all your
        } settings to the defaults.{ $type ->
            [gui] {""}
           *[other] {" "}You will be switched back to the default settings and user profiles.
        }
        Are you sure you want to do this?
settings-utils-advanced-reset_warning-reset = Reset settings
settings-utils-advanced-reset_warning-cancel = Cancel

settings-utils-advanced-folders_group = Folders
settings-utils-advanced-open_data-v1 = Config folder
settings-utils-advanced-open_data-description-v1 = Open { -app-name }'s config folder in file explorer, containing the configuration
settings-utils-advanced-open_data-label = Open folder
settings-utils-advanced-open_logs = Logs folder
settings-utils-advanced-open_logs-description = Open { -app-name }'s logs folder in file explorer, containing the logs of the app
settings-utils-advanced-open_logs-label = Open folder

## Home Screen
settings-home-list-layout = Trackers list layout
settings-home-list-layout-desc = Select one of the possible layouts of the home screen
settings-home-list-layout-grid = Grid
settings-home-list-layout-table = Table

settings-home-table_columns = Table columns
settings-home-table_columns-desc = Choose which columns are shown in the trackers table
settings-home-table_columns-move_up = Move { $column } left
settings-home-table_columns-move_down = Move { $column } right

settings-home-display_group = Display
settings-home-tracker_display = Tracker info
settings-home-tracker_display-desc = Choose which extra details are shown on trackers
settings-home-tracker_display-battery_runtime_estimate = Battery runtime estimate
settings-home-tracker_display-battery_voltage = Battery voltage
settings-home-tracker_display-numeric_signal = Numeric signal strength
settings-home-tracker_display-status_details = Tracker status details
settings-home-sidebar = Show right panel
settings-home-sidebar-desc = Show the tracking checklist and 3D skeleton preview panel on the desktop home screen.
settings-home-sidebar_layout = Right panel layout
settings-home-sidebar_layout-desc = Choose whether the tracking checklist and 3D preview split the panel evenly or expand to fill the panel one at a time.
settings-home-sidebar_layout-split = Split (50/50)
settings-home-sidebar_layout-full = Full panel (expand active)
settings-home-preview_height = Show height in 3D preview
settings-home-preview_height-desc = Show the estimated or standing height badge in the top-left corner of the 3D skeleton preview.

## Tracking Checklist
settings-tracking_checklist-active_steps = Active steps
settings-tracking_checklist-active_steps-desc = Choose which steps appear in the tracking checklist. Turning a step off hides it until you turn it back on, unlike Ignore, which only lasts for the current session.

## Setup/onboarding menu
onboarding-skip = Skip setup
onboarding-continue = Continue
onboarding-previous_step = Previous step
onboarding-setup_warning =
    <b>Warning:</b> The initial setup is required for good tracking,
    it is needed if this is your first time using { -app-name }.
onboarding-setup_warning-skip = Skip setup
onboarding-setup_warning-cancel = Continue setup

## Quiz
onboarding-quiz_continue = Continue
onboarding-quiz_back = Back


onboarding-quiz-slimeset-title = What type of trackers are you connecting?
onboarding-quiz-slimeset-official-sets = SlimeVR Trackers
onboarding-quiz-slimeset-thirdparty-sets = Third-party or DIY Trackers
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 & V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi-based tracker
onboarding-quiz-slimeset-answer-dongle = Dongle-based tracker

onboarding-quiz-usage-title = What are you using your trackers for?
onboarding-quiz-usage-description = If you plan on using { -app-name } for multiple purposes, you can change the affected settings later.
onboarding-quiz-usage-answer-VRC = VR Gaming (e.g. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Mocap and VTubing

onboarding-quiz-runtime-title = Do you run games via SteamVR, or on the headset itself (standalone)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Standalone

onboarding-quiz-mocap_preferences-title = Mocap Preferences
onboarding-quiz-mocap_preferences-desc = Specify how you plan to use { -app-name } for mocap or VTubing
onboarding-quiz-mocap_preferences-playspace-title = What is your playspace?
onboarding-quiz-mocap_preferences-playspace-desc = If standing, { -app-name } will try to track walking movement instead of anchoring you in one spot.
onboarding-quiz-mocap_preferences-playspace-sitting = Sitting
onboarding-quiz-mocap_preferences-playspace-standing = Standing
onboarding-quiz-mocap_preferences-vrm_model-title = Do you have a VRM model? (Optional)
onboarding-quiz-mocap_preferences-vrm_model-desc = Loading a VRM model will improve tracking quality and compatibility with applications that use VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Are you wearing a tracker or VR headset on your head?
onboarding-quiz-mocap_preferences-head_tracker-yes = Yes
onboarding-quiz-mocap_preferences-head_tracker-no = No
onboarding-quiz-mocap_preferences-head_tracker_location-title = Where is your head tracker located?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Forehead
onboarding-quiz-mocap_preferences-head_tracker_location-face = Face

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Go back
onboarding-wifi_creds-v2 = Trackers using Wi-Fi
# This cares about multilines
onboarding-wifi_creds-description-v2 =
    Most trackers (such as the SlimeVR 1.0, 1.1 and 1.2 trackers) use Wi-Fi to connect to the server.
    Use the credentials of the Wi-Fi network your device is currently connected to.
onboarding-wifi_creds-continue = Continue with Wi-Fi
onboarding-wifi_creds-submit = Submit!
onboarding-wifi_creds-retry = Retry
onboarding-wifi_creds-ssid-label = Wi-Fi name
onboarding-wifi_creds-ssid =
    .placeholder = Enter Wi-Fi name
onboarding-wifi_creds-ssid-required = Wi-Fi name is required
onboarding-wifi_creds-ssid-scan =
    .placeholder = Select Wi-Fi network
onboarding-wifi_creds-network_band_tip = Only 2.4GHz Wi-Fi networks can be used by trackers. If your network doesn't appear in the list, make sure a 2.4GHz band is enabled on your router.
onboarding-wifi_creds-scan_idle = Plug in a tracker via USB to scan for nearby Wi-Fi networks.
onboarding-wifi_creds-scanning = Scanning for Wi-Fi networks...
onboarding-wifi_creds-scan_unsupported = Wi-Fi scanning isn't supported on this tracker's firmware yet. Enter your network name manually.
onboarding-wifi_creds-scan_failed = Wi-Fi scan failed on the tracker.
onboarding-wifi_creds-scan_error_no_device = Could not find a tracker over USB to scan for Wi-Fi networks.
onboarding-wifi_creds-scan_error_no_logs = Could not read serial logs from the tracker during Wi-Fi scan.
onboarding-wifi_creds-rescan = Rescan
onboarding-wifi_creds-enter_manually = Don't see your network? Enter it manually
onboarding-wifi_creds-use_scanned = Choose from scanned networks instead
onboarding-wifi_creds-password =
    .label = Password
    .placeholder = Enter your Wi-Fi password

onboarding-wifi_creds-dongle-title = Trackers using a dongle
onboarding-wifi_creds-dongle-description =
    If your trackers came with a dongle, plug it into your device and you should be good to go!
onboarding-wifi_creds-dongle-wip = This section is a work in progress. A dedicated page to manage trackers that connect via a dongle will be made soon.
onboarding-wifi_creds-dongle-continue = Continue with a dongle
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Hardware udev access rules not found
install-info_udev-rules_warning = Access rules via udev are required for serial console access & dongle connection. Paste the following command into your terminal to add the udev rules.
install-info_udev-rules_modal_button = Close
install-info_udev-rules_modal-dont-show-again_checkbox = Don't show again
## Setup start
onboarding-home = Welcome to { -app-name }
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
onboarding-home-start = Let's get set up!


## Tracker connection setup
onboarding-connect_tracker-title = Let's connect your trackers
onboarding-connect_tracker-description = Enter your Wi-Fi network below and submit once. Every tracker you connect via USB, now or later, will automatically use those credentials.
onboarding-connect_tracker-learn_more = Learn more
onboarding-connect_tracker-issue-serial = I'm having trouble connecting!
onboarding-connect_tracker-usb = USB Tracker
onboarding-connect_tracker-tracker_mac_name = Wi-Fi Tracker ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB Tracker ({ $port })
onboarding-connect_tracker-network_profile-ignore = I configured my firewall and know what I'm doing
onboarding-connect_tracker-waiting_first_title = Waiting for your first tracker
onboarding-connect_tracker-waiting_first_desc = Plug one in over USB to get started.
onboarding-connect_tracker-scan_results_title = Select network & enter password
onboarding-connect_tracker-scan_results_desc = Enter your Wi-Fi credentials on the left to connect your trackers.
onboarding-connect_tracker-all_caught_up = All caught up. Plug in more any time
onboarding-connect_tracker-shake_tip = Not sure which tracker is which? Shake a tracker to see it light up in the list.
onboarding-connect_tracker-close = Close
onboarding-connect_tracker-connection_status-serial_init = Connecting to serial device
onboarding-connect_tracker-connection_status-obtaining_mac_address = Obtaining the tracker's MAC address
onboarding-connect_tracker-connection_status-provisioning = Sending Wi-Fi credentials
onboarding-connect_tracker-connection_status-connecting = Trying to connect to Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = Looking for server
onboarding-connect_tracker-connection_status-connection_error = Unable to connect to Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Could not find the server
onboarding-connect_tracker-connection_status-done = Connected to the Server
onboarding-connect_tracker-connection_status-no_serial_log = Could not get logs from the tracker
onboarding-connect_tracker-connection_status-no_serial_device_found = Could not find a tracker from USB
onboarding-connect_tracker-connection_error-desc = Make sure your Wi-Fi SSID and password are entered correctly and that your 2.4GHz network is active.
onboarding-connect_tracker-could_not_find_server-desc = The tracker connected to Wi-Fi, but could not find the { -app-name } server on your local network. Check your firewall settings.
onboarding-connect_serial-error-modal-no_serial_log = Is the tracker turned on?
onboarding-connect_serial-error-modal-no_serial_log-desc = Make sure the tracker is turned on and connected to your computer.
# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers = { $amount ->
    [0] No trackers
    [one] 1 tracker
    *[other] { $amount } trackers
} connected
onboarding-connect_tracker-setting_up = Setting up ({ $amount })
onboarding-connect_tracker-next = I connected all my trackers

## Tracker assignment setup
onboarding-assign_trackers-title = Assign trackers
onboarding-assign_trackers-description = Let's choose which tracker goes where. Click on a location where you want to place a tracker.
onboarding-assign_trackers-drag_description = Click a body part to assign a tracker. Drag to an empty slot to move, or onto another tracker to swap.
onboarding-assign_trackers-reset_assignments = Reset all assignments
# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned = { $assigned } of { $trackers ->
    [one] 1 tracker
    *[other] { $trackers } trackers
} assigned
onboarding-assign_trackers-all_assigned-title = All trackers assigned!
onboarding-assign_trackers-all_assigned-description = You're ready to move on to the next step
onboarding-assign_trackers-no_trackers-title = No trackers connected
onboarding-assign_trackers-no_trackers-description = Connect a tracker to start assigning it to a body part
onboarding-assign_trackers-no_trackers-connect = Connect trackers
onboarding-assign_trackers-show_all = Show all body parts
onboarding-assign_trackers-show_all-short = Show all parts
onboarding-assign_trackers-tap_modal-title = Tap to assign
onboarding-assign_trackers-tap_modal-description = Tap the tracker you want to assign twice, or press its button once. You can also drag a tracker from the list instead.
onboarding-assign_trackers-tap_modal-cancel = Cancel
onboarding-assign_trackers-mobile-idle_title = { $remaining ->
    [one] 1 tracker left to assign
   *[other] { $remaining } trackers left to assign
}
onboarding-assign_trackers-mobile-idle_hint = Press a spot on the body, or open the list below
onboarding-assign_trackers-mobile-idle_hint-open = Pick a tracker, then press its spot on the body
onboarding-assign_trackers-mobile-choose_tracker = Choose a tracker for { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Or double-tap it on your body
onboarding-assign_trackers-mobile-choose_tracker-current = Currently { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Choose a spot for { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Press a spot on the body above
onboarding-assign_trackers-mobile-unassign = Unassign { $part }
onboarding-assign_trackers-role-controller = Controller
onboarding-assign_trackers-role-fallback = Fallback
onboarding-assign_trackers-tab-body = Body
onboarding-assign_trackers-tab-fingers = Fingers
onboarding-assign_trackers-tab-toes = Toes
onboarding-assign_trackers-side-right = Right
onboarding-assign_trackers-side-left = Left
# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Body side
# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Mirror view
onboarding-assign_trackers-finger-thumb = Thumb
onboarding-assign_trackers-finger-index = Index finger
onboarding-assign_trackers-finger-middle = Middle finger
onboarding-assign_trackers-finger-ring = Ring finger
onboarding-assign_trackers-finger-little = Pinkie finger
onboarding-assign_trackers-toes-middle = Middle toes
onboarding-assign_trackers-toe-big = Big toe
onboarding-assign_trackers-toe-index = Index toe
onboarding-assign_trackers-toe-middle = Middle toe
onboarding-assign_trackers-toe-ring = Ring toe
onboarding-assign_trackers-toe-little = Little toe
onboarding-assign_trackers-joint-distal = Distal
onboarding-assign_trackers-joint-intermediate = Medial
onboarding-assign_trackers-joint-proximal = Proximal
onboarding-assign_trackers-joint-metacarpal = Metacarpal

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part } is assigned but you also need { $missing } to be assigned!
# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required = { $count ->
    [one] { $parts } still needs a tracker
   *[other] { $parts } still need trackers
}

## Tracker mounting method choose
onboarding-choose_mounting = Choose a mounting method
# Multiline text
onboarding-choose_mounting-description = Mounting orientation corrects for the placement of trackers on your body.

## Mounting method
mounting_method_modal-title = How do you want to calibrate your trackers?
mounting_method_modal-description = Mounting orientation corrects for the placement of trackers on your body. You can change this later in the settings.
# Italicized text
mounting_method-preparation = Before step or pose calibration, stand upright and run a full reset.
mounting_method-recommended = Recommended
mounting_method-select = Select
mounting_method-step = Step mounting
mounting_method-step-description = Start with a step forward. Guided may ask for additional movements.
mounting_method-step-needs_positional_head = Needs a headset or a tracker with position tracking.
mounting_method-pose = Pose mounting
mounting_method-pose-description = Hold a ski pose to calibrate your trackers.
mounting_method-manual = Manual mounting
mounting_method-manual-description = Choose the mounting orientation manually for each tracker.

## Tracker step mounting setup
onboarding-step_mounting-title = Step Mounting Calibration
onboarding-step_mounting-description = For your trackers to work, we need to assign a mounting orientation to your trackers to align them with your physical tracker mounting.
onboarding-step_mounting-step-title = Step Mounting Calibration
onboarding-step_mounting-step-0 = 1. Press the "Mounting Calibration" button.
onboarding-step_mounting-step-1 = 2. Step straight forward with your left foot, then bring your right foot alongside it. Stand upright with your feet hip-width apart and your arms down. Hold still.

## Step mounting calibration
step_mounting-title = Step Mounting Calibration
# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Step straight forward with your left foot, then bring your right foot alongside it. Stand upright with your feet hip-width apart and your arms down. Hold still.
step_mounting-instructions-RECORDING = Keep still once you've stopped, we're still recording.
step_mounting-instructions-NEED_MORE_MOVEMENT = Follow the next movement shown, return upright with arms down, and hold still.
step_mounting-instructions-PROCESSING = Hold on, calculating your mounting offset...
step_mounting-status-WAITING_FOR_MOVEMENT = Waiting for movement...
step_mounting-status-RECORDING = Recording your step...
step_mounting-status-NEED_MORE_MOVEMENT = Take another step or step back...
step_mounting-status-PROCESSING = Processing...
step_mounting-status-DONE = Done!
step_mounting-status-ERROR_NO_DATA = Couldn't detect any movement. Try again.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = The movements did not give a consistent direction. Follow the shown motion without turning, return upright, and try again.
step_mounting-status-ERROR_TIMEOUT = Timed out waiting for movement. Try again.
step_mounting-cancel = Cancel
step_mounting-close = Close
step_mounting-recording = The last 8 sensor recordings stay on this device. Look for step-*.tsv in the logs folder.
step_mounting-open-error = Couldn’t open the logs folder.
step_mounting-next = Next step
step_mounting-retry = Try again
step_mounting-intro = Calibrate tracker directions with one forward step. If more information is needed, follow one extra movement at a time.
step_mounting-quick-intro = Face forward and stand still until the start cue (a tone if sound is on). Step straight forward with your left foot, then bring your right foot alongside it. Stand upright with your feet hip-width apart and your arms down. Hold still. No more movements are needed.
step_mounting-quick-partial = Only trackers without usable data kept their previous alignment. Try Guided in Settings.
step_mounting-space = Clear enough floor space for a comfortable step and room to raise your arms. Stay within your headset’s tracking area.
step_mounting-stance = Start upright with feet parallel under your hips, arms relaxed at your sides, and look straight ahead. Hold still until prompted to move.
step_mounting-ready = Ready to start. Keep this upright stance when you press Start.
step_mounting-checking = Checking tracker and headset readiness…
step_mounting-keep-facing = Keep facing the same direction. Do not turn your head to check the screen while moving.
step_mounting-prepare-next = Next movement
step_mounting-prepare-repeat = The last movement was unclear. Get ready to repeat it.
step_mounting-countdown = Hold still. Start in { $seconds } s
step_mounting-start-now = Start now
step_mounting-repeat-now = Repeat this movement now
step_mounting-motion-Stand-title = Stand upright and hold still
step_mounting-motion-Stand-description = Keep both feet flat and parallel under your hips, arms down, and look straight ahead. Wait for the next instruction before moving.
step_mounting-motion-Step-title = Take one comfortable step
step_mounting-motion-Step-description = Step straight forward with your left foot, then bring your right foot alongside it. Stand upright with your feet hip-width apart and your arms down. Hold still.
step_mounting-side-warning = Right moved first. If you led with your left foot, check these assignments.
step_mounting-side-arm = Swap if repeated on the next step
step_mounting-side-disarm = Cancel automatic swap
step_mounting-side-swapped = Left and right swapped. Do a full reset and calibrate again.
step_mounting-side-undo = Undo swap
step_mounting-motion-Step-again = The step was too short to measure. Take another comfortable step without turning, forward or backward if safe. Bring both feet level and hold still.
step_mounting-motion-Bend-title = Make a shallow knee bend
step_mounting-motion-Bend-description = Stand still with feet parallel and arms down. Bend slightly, moving your kneecaps straight forward over your toes without splaying outward. Keep your heels flat, stand upright, and pause again.
step_mounting-shin-weak = Shin direction unclear
step_mounting-shin-next-run = Next time you calibrate, face forward and pause upright before and after the bend. Move your knees forward over your toes with your heels flat.
step_mounting-motion-Heels-title = Lift and lower your heels
step_mounting-motion-Heels-description = Keep your toes planted. Slowly raise both heels once, pause, then lower them together. Stand still for a second and wait for the next prompt.
step_mounting-motion-Arms-title = Raise both straight arms forward
step_mounting-arm-stance = Keep your arms by your sides and wrists straight during the reset and step. Avoid swinging your arms.
step_mounting-motion-Arms-description = With wrists straight, raise both arms straight forward to shoulder height, not out to the sides. Lower them to your sides and hold still.
step_mounting-motion-Lean-title = Lean your torso forward
step_mounting-motion-Lean-description = With feet flat, tip your torso forward at your hips without turning. Return fully upright with arms down and hold still.
step_mounting-replay = Replay movement
step_mounting-body-progress = Body parts ready: { $ready } of { $total }
step_mounting-body-results = Results by body part
step_mounting-issue-Pending = Waiting for the shown movement
step_mounting-issue-Missing = No recent samples; reconnect this tracker
step_mounting-issue-Gap = Too few continuous samples
step_mounting-issue-Moving = Return upright and hold still
step_mounting-issue-Weak = Direction unclear
step_mounting-issue-Inconsistent = No consistent direction
step_mounting-issue-Ready = Ready; kept for this run
step_mounting-issue-Applied = Applied
step_mounting-issue-AppliedEstimate = Applied (estimate)
step_mounting-issue-Unavailable = Not applied; tracker or assignment changed
step_mounting-unapplied-Pending = Unchanged; movement not completed
step_mounting-unapplied-Missing = Unchanged; no recent tracker samples
step_mounting-unapplied-Gap = Unchanged; not enough continuous data
step_mounting-unapplied-Moving = Unchanged; no stable upright finish
step_mounting-unapplied-Weak = Unchanged; direction was unclear
step_mounting-unapplied-Inconsistent = Unchanged; measured directions disagreed
step_mounting-unapplied-Ready = Estimate ready, but not applied
step_mounting-unapplied-Unavailable = Unchanged; tracker or assignment changed
step_mounting-result-applied = Mounting applied to { $applied } of { $total } body parts.
step_mounting-result-partial = Mounting applied to { $applied } of { $total } body parts. The others are unchanged.
step_mounting-result-none = No mounting changes were applied. Check the affected body parts and start again.
step_mounting-verify-title = Check the result
step_mounting-verify-description = Lift your left knee, then your right. Check that both knees point forward. Raise your toes one foot at a time. If the opposite side moves on the model, check the assignments before recalibrating.
step_mounting-verify-arms = Raise your left arm, then your right. Check that the same arm and hand move on the model. If the other side moves, check the arm and hand assignments.
step_mounting-start-new = Start new calibration
step_mounting-error-start = Couldn’t start mounting calibration.
step_mounting-error-cancel = Couldn’t cancel mounting calibration.
step_mounting-error-reset = Couldn’t run a full reset.
step_mounting-error-directions = The movements did not give a consistent direction. Follow the shown motion without turning, return upright, and try again.
step_mounting-status-ERROR_HEAD_TRACKING = Headset tracking changed or stopped. Stay inside its tracking area, wait for stable tracking, then start again. No mounting changes were applied.
overlay-repeat-motion = Redo movement
overlay-retry-unapplied = Remeasure missing parts
overlay-details = Details
overlay-next = Next
overlay-previous = Previous
overlay-saving = Saving calibration…
overlay-save-failed = Could not save calibration.
overlay-input-unavailable = Controllers unavailable. Use the desktop.
overlay-display = Display
overlay-low-battery = Low battery
overlay-pin = Pin in room
overlay-unpin = Follow head
overlay-drag = Hold the trigger on a floating panel’s title to move it.
overlay-distance = Distance
overlay-height = Height
overlay-size = Size
overlay-opacity = Opacity
overlay-defaults = Restore defaults
overlay-display-error = Could not save display settings.
overlay-action-error = Action unavailable. Check your devices.
overlay-swap-armed = Repeat the step to confirm the swap.
overlay-back = Back
overlay-paused = Measurement paused
overlay-pause = Pause measurement
overlay-resume = Resume measurement
overlay-retry-save = Retry save
overlay-height-calibration = Measure height
settings-general-step_mounting_algorithm = Step mounting algorithm
settings-general-step_mounting_algorithm-description = Choose how to estimate tracker direction from your movements.
settings-general-step_mounting_algorithm-enhanced = Guided
settings-general-step_mounting_algorithm-enhanced-description = Combines step displacement and tracker rotation. Requests only the extra movements needed for unresolved body parts.
settings-general-step_mounting_algorithm-quick = Quick Step
settings-general-step_mounting_algorithm-quick-description = Take one step. Each tracker uses the estimated direction, even when the estimate is uncertain.
settings-general-step_mounting_algorithm-quick-warning = Quick Step may be less accurate.
settings-general-step_mounting_algorithm-classic = Classic
settings-general-step_mounting_algorithm-classic-description = Matches upstream SlimeVR: double-integrates acceleration over a 3 s minimum window and compares endpoint displacement.
settings-general-fk_settings-constraint_mode = Joint constraint profile
settings-general-fk_settings-constraint_mode-description = Choose between decoupled anatomical limits and upstream SlimeVR constraint cones for A/B comparison.
settings-general-fk_settings-constraint_mode-anatomical = Improved (Anatomical)
settings-general-fk_settings-constraint_mode-anatomical-description = Decouples ankle yaw from inversion/eversion, couples knee twist to flexion, separates elbow sideways bend from forearm rotation, and re-constrains feet after IK.
settings-general-fk_settings-constraint_mode-classic = Classic
settings-general-fk_settings-constraint_mode-classic-description = Matches upstream SlimeVR constraint cones (55° ankle cone, 65° knee cone, no post-IK ankle re-constraint).

## Tracker manual mounting setup
onboarding-manual_mounting = Manual Mounting
onboarding-manual_mounting-description = Click on every tracker and select which way they are mounted
onboarding-manual_mounting-next = Next step
onboarding-manual_mounting-automatic-title = Automatically mounted
onboarding-manual_mounting-automatic-description = A mounting calibration set these. Pick one to set its direction by hand.
onboarding-manual_mounting-assign_link-title = Tracker missing?
onboarding-manual_mounting-assign_link-description = Only trackers assigned to a body part show up here

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Mounting Calibration
onboarding-automatic_mounting-description = For your trackers to work, we need to assign a mounting orientation to your trackers to align them with your physical tracker mounting.
onboarding-automatic_mounting-manual_mounting = Manual mounting
onboarding-automatic_mounting-next = Next step
onboarding-automatic_mounting-prev_step = Previous step
onboarding-automatic_mounting-done-title = Mounting orientations calibrated.
onboarding-automatic_mounting-done-description = Your mounting calibration is complete!
onboarding-automatic_mounting-done-restart = Try again
onboarding-automatic_mounting-mounting_reset-title = Mounting Calibration
onboarding-automatic_mounting-mounting_reset-step-0 =
    Bend your knees and lean slightly forward like a skier. { $feet ->
        [tiptoe] Lift both heels, toes on the floor.
       *[flat] Keep both heels down.
    } { $arms ->
        [forward] Reach straight ahead at shoulder height.
        [tpose_up] Stretch your arms out to the sides at shoulder height.
        [tpose_down] Let your arms hang at your sides.
       *[back] Pull your elbows back and point your forearms forward.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Press the "Mounting calibration" button and wait for 3 seconds before the trackers' mounting orientations will reset.

onboarding-automatic_mounting-mounting_reset-feet-step-0 = Look straight ahead. Place your feet hip-width apart, toes forward. Lift both heels, keeping your toes on the floor. You can also sit in a chair.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Press the "Feet calibration" button and wait for 3 seconds before the trackers' mounting orientations will reset.

onboarding-automatic_mounting-preparation-title = Preparation
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Press the "Full Reset" button.
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Stand upright with your arms to your sides. Make sure to look forward.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Hold the position until the 3s timer ends.
onboarding-automatic_mounting-preparation-v2-done = Your full reset is still valid. Reset again if you moved any trackers.
onboarding-automatic_mounting-preparation-example-front = Stand upright, legs parallel, arms at your sides, looking forward.
onboarding-automatic_mounting-preparation-example-side = From the side, stay straight and don't lean.
onboarding-automatic_mounting-preparation-example-wrong = Don't spread your legs or arms.
onboarding-automatic_mounting-return-home = Done

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Go back to Scaled Proportions
onboarding-manual_proportions-fine_tuning_button = Automatically fine tune proportions
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Please connect a VR headset to use automatic fine tuning
onboarding-manual_proportions-arms_from_controllers = Set arms from controllers
onboarding-manual_proportions-arms_from_controllers-tip = Extend your arms straight outward while holding your controllers before the countdown finishes to set upper and lower arm lengths.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Connect a VR headset and at least one tracked controller to measure arm length.
onboarding-manual_proportions-export = Export proportions
onboarding-manual_proportions-import = Import proportions
onboarding-manual_proportions-normal_increment = Normal increment
onboarding-manual_proportions-precise_increment = Precise increment
onboarding-manual_proportions-grouped_proportions = Grouped proportions
onboarding-manual_proportions-all_proportions = All proportions
onboarding-manual_proportions-estimated_height = Estimated user height

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Go back to Manual Proportions
onboarding-automatic_proportions-title = Measure your body
onboarding-automatic_proportions-description = For your trackers to work, we need to know the length of your bones. This short calibration will measure it for you.
onboarding-automatic_proportions-prev_step = Previous step

onboarding-automatic_proportions-put_trackers_on-title = Put on your trackers
onboarding-automatic_proportions-put_trackers_on-description = To calibrate your proportions, we're gonna use the trackers you just assigned. Put on all your trackers, you can see which are which in the figure to the right.
onboarding-automatic_proportions-put_trackers_on-next = I have all my trackers on

onboarding-automatic_proportions-requirements-title = Requirements
# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 =
    You have at least enough trackers to track your feet (generally 5 trackers).
    You have your trackers and headset on and are wearing them.
    Your trackers and headset are connected to the { -app-name } server and are working properly (ex. no stuttering, disconnecting, etc).
    Your headset is reporting positional data to the { -app-name } server (this generally means having SteamVR running and connected to { -app-name } using SlimeVR's SteamVR driver).
    Your tracking is working and is accurately representing your movements (ex. you have performed a full reset and they move the right direction when kicking, bending over, sitting, etc).
onboarding-automatic_proportions-requirements-next = I have read the requirements


onboarding-automatic_proportions-start_recording-title = Get ready to move
onboarding-automatic_proportions-start_recording-description = We're now going to record some specific poses and moves. These will be prompted in the next screen. Be ready to start when the button is pressed!
onboarding-automatic_proportions-start_recording-next = Start Recording

onboarding-automatic_proportions-recording-title = REC
onboarding-automatic_proportions-recording-description-p0 = Recording in progress...
onboarding-automatic_proportions-recording-description-p1 = Make the moves shown below:
# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps =
    Standing up straight, roll your head in a circle.
    Bend your back forward and squat. While squatting, look to your left, then to your right.
    Twist your upper body to the left (counter-clockwise), then reach down toward the ground.
    Twist your upper body to the right (clockwise), then reach down toward the ground.
    Roll your hips in a circular motion as if you're using a hula hoop.
    If there is time left on the recording, you can repeat these steps until it's finished.
onboarding-automatic_proportions-recording-processing = Processing the result
# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer = { $time ->
    [one] 1 second left
    *[other] { $time } seconds left
}

onboarding-automatic_proportions-verify_results-title = Verify results
onboarding-automatic_proportions-verify_results-description = Check the results below, do they look correct?
onboarding-automatic_proportions-verify_results-results = Recording results
onboarding-automatic_proportions-verify_results-processing = Processing the result
onboarding-automatic_proportions-verify_results-redo = Redo recording
onboarding-automatic_proportions-verify_results-confirm = They're correct

onboarding-automatic_proportions-done-title = Body measured and saved.
onboarding-automatic_proportions-done-description = Your body proportions' calibration is complete!
onboarding-automatic_proportions-error_modal-v2 =
    <b>Warning:</b> There was an error while estimating proportions!
    This is likely a mounting calibration issue. Make sure your tracking works properly before trying again.
    Please <docs>check the docs</docs> or join our <discord>Discord</discord> for help ^_^
onboarding-automatic_proportions-error_modal-confirm = Understood!

onboarding-automatic_proportions-smol_warning =
    Your configured height of { $height } is smaller than the minimum accepted height of { $minHeight }.
    <b>Please redo the measurements and ensure they are correct.</b>
onboarding-automatic_proportions-smol_warning-cancel = Go back


## User height calibration
onboarding-user_height-title = What is your height?
onboarding-user_height-need_head_tracker = A headset and controllers with positional tracking are required to perform the calibration.
onboarding-user_height-calculate = Calculate my height automatically
onboarding-user_height-error_bounds = Input too high or too low
onboarding-user_height-error_format = Wrong input format
onboarding-user_height-next_step = Continue and save
onboarding-user_height-manual-proportions = Manual Proportions
onboarding-user_height-calibration-title = Calibration Progress
onboarding-user_height-calibration-RECORDING_FLOOR = Rest one controller on the floor for half a second. Wait for the cue to stand up.
onboarding-user_height-calibration-WAITING_FOR_RISE = Stand up slowly, then look straight ahead.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Stand back up and look forward
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Make sure your head is levelled
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Do not look at the floor
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Do not look too high up
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = The controller is pointing up. Lay it flat or rest its tip on the floor.
onboarding-user_height-calibration-RECORDING_HEIGHT = Stand tall and hold still for one second.
onboarding-user_height-calibration-DONE = Success!
onboarding-user_height-calibration-ERROR_TIMEOUT = Measurement timed out. Check the VR floor level and tracking for your headset and controller, then try again.
onboarding-user_height-calibration-ERROR_TOO_HIGH = The detected user height is too high, try again.
onboarding-user_height-calibration-ERROR_TOO_SMALL = The detected user height is too small. Make sure to stand straight and look forward at the end of the calibration.
onboarding-user_height-calibration-error = Calibration Failed
onboarding-user_height-manual-tip = While adjusting your height, try different poses and see how the skeleton matches your body.
onboarding-user_height-reset-warning = <b>Warning:</b> This will reset your proportions to be based on your height.
    Are you sure you want to do this?

## Home
home-settings = Home Page Settings
home-settings-close = Close
home-connection_group-wifi = Wi-Fi Trackers
home-connection_group-driver = VR Devices
home-connection_group-vmc = VMC Trackers
home-connection_group-vrc = VRChat OSC Trackers
home-new_trackers-count = { $count ->
    [one] { $count } new tracker
    *[other] { $count } new trackers
}
home-new_trackers-pill = { $count } new
home-new_trackers-add = Add
home-new_trackers-add_all = Add all
home-new_trackers-adding = Connecting…
home-new_trackers-ignore = Ignore until { -app-name } restarts
home-new_trackers-official_board = SlimeVR Tracker
home-no_trackers-title = No trackers connected
home-no_trackers-description = Connect a tracker or turn on your existing trackers to get started
home-no_trackers-connect = Connect trackers
home-no_trackers-guide = View setup guide
# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Live telemetry
tracker-connection-dongle_settings = Dongle settings
tracker-connection-collapse = Collapse group
tracker-connection-expand = Expand group

## Trackers Still On notification
trackers_still_on-modal-title = Trackers still on
trackers_still_on-modal-description =
    One or more trackers are still on.
    Do you still want to exit { -app-name }?
trackers_still_on-modal-confirm = Exit { -app-name }
trackers_still_on-modal-cancel = Hold on...

## Firmware tool globals
firmware_tool-next_step = Next Step
firmware_tool-previous_step = Previous Step
firmware_tool-ok = Looks good
firmware_tool-retry = Retry
firmware_tool-select_all = Select all trackers

firmware_tool-loading = Loading...

## Firmware tool Steps
firmware_tool = DIY Firmware tool
firmware_tool-description =
    Allows you to configure and flash your DIY trackers
firmware_tool-not_available = Oops, the firmware tool is not available at the moment. Come back later!
firmware_tool-not_compatible = The firmware tool is not compatible with this version of the server. Please update your server!

firmware_tool-select_source = Select the firmware to flash
firmware_tool-select_source-description = Select the firmware you want to flash on your board
firmware_tool-select_source-error = Unable to load Sources
firmware_tool-select_source-board_type = Board Type
firmware_tool-select_source-firmware = Firmware Source
firmware_tool-select_source-version = Firmware Version
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Dev
firmware_tool-select_source-latest = Latest
firmware_tool-select_source-prerelease = Pre-release
firmware_tool-select_source-not_selected = No source selected
firmware_tool-select_source-no_boards = No available boards for this source
firmware_tool-select_source-no_versions = No available versions for this source

firmware_tool-board_defaults = Configure your board
firmware_tool-board_defaults-description = Set the pins or settings relative to your hardware
firmware_tool-board_defaults-add = Add
# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Remove
firmware_tool-board_defaults-reset = Reset to Default
firmware_tool-board_defaults-error-required = Required field
firmware_tool-board_defaults-error-format = Invalid format
firmware_tool-board_defaults-error-format-number = Not a number

firmware_tool-flash_method_step = Flashing Method
firmware_tool-flash_method_step-description =
    Please select the flashing method you want to use

firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Use the over-the-air method. Your tracker will use Wi-Fi to update its firmware. Only works on trackers that have been set up.
firmware_tool-flash_method_step-ota-info =
    We use your Wi-Fi credentials to flash the tracker and confirm that everything worked correctly.
    <b>We do not store your Wi-Fi credentials!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Use a USB cable to update your tracker.


firmware_tool-flashbtn_step = Press the boot button
firmware_tool-flashbtn_step-description = Before going to the next step, there are a few things you need to do

firmware_tool-flashbtn_step-board_SLIMEVR = Turn off the tracker, remove the case (if any), connect the USB cable to your computer, then follow the appropriate steps for your SlimeVR board revision:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Turn on the tracker while shorting the second rectangular FLASH pad from the edge on the top side of the board to the metal shield of the microcontroller. The tracker LED should do a short blink.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Turn on the tracker while shorting the circular FLASH pad on the top side of the board to the metal shield of the microcontroller. The tracker LED should do a short blink.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Turn on the tracker while pushing in the FLASH button on the top side of the board. The tracker LED should do a short blink.

firmware_tool-flashbtn_step-board_OTHER = Before flashing, you will probably need to put the tracker into bootloader mode.
    Most of the time, this means pressing the boot button on the board before the flashing process starts.
    If the flashing process times out at the start, it probably means that the tracker was not in bootloader mode.
    Refer to your board's flashing instructions to learn how to enter bootloader mode.

firmware_tool-flash_method_ota-title = Flashing over Wi-Fi
firmware_tool-flash_method_ota-devices = Detected OTA Devices:
firmware_tool-flash_method_ota-no_devices = There are no boards that can be updated using OTA, make sure you selected the correct board type
firmware_tool-flash_method_serial-title = Flashing over USB
firmware_tool-flash_method_serial-wifi = Wi-Fi Credentials:
firmware_tool-flash_method_serial-devices-label = Detected Serial Devices:
firmware_tool-flash_method_serial-devices-placeholder = Select a serial device
firmware_tool-flash_method_serial-unknown_device = { $name } (unrecognized)
firmware_tool-flash_method_serial-no_devices = There are no compatible serial devices detected, make sure the tracker is plugged in

firmware_tool-build_step = Building
firmware_tool-build_step-description =
    The firmware is building, please wait

firmware_tool-flashing_step = Flashing
firmware_tool-flashing_step-description =
    Your trackers are flashing, please follow the instructions on the screen
firmware_tool-flashing_step-warning-v2 = Do not unplug or turn off the tracker during the upload process unless told to, it may make your board unusable
firmware_tool-flashing_step-flash_more = Flash more trackers
firmware_tool-flashing_step-exit = Exit

## firmware tool build status
firmware_tool-build-QUEUED = Waiting to build...
firmware_tool-build-CREATING_BUILD_FOLDER = Creating the build folder
firmware_tool-build-DOWNLOADING_SOURCE = Downloading the source code
firmware_tool-build-EXTRACTING_SOURCE = Extracting the source code
firmware_tool-build-BUILDING = Building the firmware
firmware_tool-build-SAVING = Saving the build
firmware_tool-build-DONE = Build Complete
firmware_tool-build-ERROR = Unable to build the firmware

## Firmware update status
firmware_update-status-DOWNLOADING = Downloading the firmware
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Please turn your tracker off and on again
firmware_update-status-AUTHENTICATING = Authenticating with the MCU
firmware_update-status-UPLOADING = Uploading the firmware
firmware_update-status-SYNCING_WITH_MCU = Syncing with the MCU
firmware_update-status-REBOOTING = Applying the update
firmware_update-status-PROVISIONING = Setting Wi-Fi credentials
firmware_update-status-DONE = Update complete!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Could not find the device
firmware_update-status-ERROR_TIMEOUT = The update process timed out
firmware_update-status-ERROR_DOWNLOAD_FAILED = Could not download the firmware
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Could not authenticate with the MCU
firmware_update-status-ERROR_UPLOAD_FAILED = Could not upload the firmware
firmware_update-status-ERROR_PROVISIONING_FAILED = Could not set the Wi-Fi credentials
firmware_update-status-ERROR_UNSUPPORTED_METHOD = The update method is not supported
firmware_update-status-ERROR_UNKNOWN = Unknown error

## Dedicated Firmware Update Page
firmware_update-title = Firmware update
firmware_update-devices = Available Devices
firmware_update-devices-description = Please select the trackers you want to update to the latest version of SlimeVR firmware.
firmware_update-no_devices = Please make sure that the trackers you want to update are ON and connected to the Wi-Fi!
firmware_update-changelog-title = Updating to {$version}
firmware_update-looking_for_devices = Looking for devices to update...
firmware_update-retry = Retry
firmware_update-update = Update Selected Trackers
firmware_update-exit = Exit

## Tray Menu
tray_menu-show = Show
tray_menu-hide = Hide
tray_menu-quit = Quit

## First exit modal
tray_or_exit_modal-title = What should the close button do?
# Multiline text
tray_or_exit_modal-description = Choose whether to exit the server or minimize it to the tray when clicking the close button.

    You can change this later in the interface settings!
tray_or_exit_modal-radio-exit = Exit on close
tray_or_exit_modal-radio-tray = Minimize to system tray
tray_or_exit_modal-submit = Save
tray_or_exit_modal-cancel = Cancel

## Unknown device modal


# VRChat config warnings
vrc_config-page-title = VRChat configuration warnings
vrc_config-page-desc = Review the VRChat settings that conflict with { -app-name }. Follow the warnings below to change those settings in VRChat.
vrc_config-page-help = Can't find the settings?
vrc_config-page-help-desc = Check out our <a>documentation on this topic!</a>
vrc_config-page-big_menu = Tracking & IK (Big Menu)
vrc_config-page-big_menu-desc = Settings related to IK in the big settings menu
vrc_config-page-wrist_menu = Tracking & IK (Wrist Menu)
vrc_config-page-wrist_menu-desc = Settings related to IK in small settings menu (wrist menu)
vrc_config-on = On
vrc_config-off = Off
vrc_config-setting_name = VRChat Setting name
vrc_config-recommended_value = Recommended Value
vrc_config-current_value = Current Value
vrc_config-mute = Mute Warning
vrc_config-mute-btn = Mute
vrc_config-unmute-btn = Unmute
vrc_config-legacy_mode = Use Legacy IK Solving
vrc_config-disable_shoulder_tracking = Disable Shoulder Tracking
vrc_config-tracker_model = FBT Tracker Model
vrc_config-avatar_measurement_type = Avatar Measurement
vrc_config-calibration_visuals = Display Calibration Visuals
vrc_config-user_height = User Real Height

vrc_config-spine_mode = FBT Spine Mode
vrc_config-spine_mode-UNKNOWN = Unknown
vrc_config-spine_mode-LOCK_HIP = Lock Hip
vrc_config-spine_mode-LOCK_HEAD = Lock Head
vrc_config-spine_mode-LOCK_BOTH = Lock Both

vrc_config-tracker_model-UNKNOWN = Unknown
vrc_config-tracker_model-AXIS = Axis
vrc_config-tracker_model-BOX = Box
vrc_config-tracker_model-SPHERE = Sphere
vrc_config-tracker_model-SYSTEM = System

vrc_config-avatar_measurement_type-UNKNOWN = Unknown
vrc_config-avatar_measurement_type-HEIGHT = Height
vrc_config-avatar_measurement_type-ARM_SPAN = Arm Span

## Error collection consent modal
error_collection_modal-title = Can we collect errors?
error_collection_modal-subtitle = Sharing errors helps us find and fix bugs faster.
error_collection_modal-change_later = You can change this setting later in the Behaviour section of the settings page.
error_collection_modal-confirm = I agree
error_collection_modal-cancel = I don't want to

## Crash screen
crash_screen-title = Something went wrong
crash_screen-description = The interface crashed. Reloading usually fixes it. If you report this issue, include the error id below.
crash_screen-event_id = Error id: { $id }
crash_screen-copy = Copy error id
crash_screen-reload = Reload

## Tracking checklist section
tracking_checklist = Tracking Checklist
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Tracking Checklist Settings
tracking_checklist-settings-close = Close
# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Collapse checklist
tracking_checklist-expand = Expand checklist
tracking_checklist-status-incomplete = Setup incomplete
tracking_checklist-status-partial = {$count ->
    [one] You have 1 warning!
    *[many] You have {$count} warnings!
}
tracking_checklist-status-complete = Ready to track
tracking_checklist-MOUNTING_METHOD = Pick a mounting calibration method
tracking_checklist-MOUNTING_METHOD-desc = Choose how your trackers are calibrated to the way they are mounted on your body.
tracking_checklist-MOUNTING_METHOD-settings_desc = Shown when you have not picked a mounting calibration method.
tracking_checklist-MOUNTING_CALIBRATION = Perform a mounting calibration
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Shown when your trackers need a mounting calibration.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Perform a feet mounting calibration
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Shown when your feet trackers need a mounting calibration.
tracking_checklist-FULL_RESET = Perform a full reset
tracking_checklist-FULL_RESET-desc = Some trackers need a reset to be performed.
tracking_checklist-FULL_RESET-settings_desc = Shown when some of your trackers need a full reset.
tracking_checklist-STEAMVR_DISCONNECTED = Connect to SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR is not running, or you have not yet connected your headset to SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Shown when SteamVR is not running or the SlimeVR driver is not being loaded.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = The driver has been blocked by SteamVR due to a previous SteamVR crash.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = The driver is disabled in SteamVR settings.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = The driver is not installed.
tracking_checklist-STEAMVR_DISCONNECTED-open = Launch SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Enable driver
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Driver enabled. Start SteamVR manually, or restart it if it’s already running.
tracking_checklist-STEAMVR_HANDS_ENABLED = Hand trackers toggled on
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = You have enabled the SteamVR virtual hand trackers. This will cause button inputs to not work in SteamVR and in games.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Shown when your hands are routed to SteamVR/Monado in a way that replaces the input from your real controllers.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Disable them
tracking_checklist-STEAMVR_OSC_TRACKERS = Check SteamVR and OSC outputs
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = The SteamVR driver is connected. If you only use SteamVR trackers, turn off OSC trackers to avoid duplicates in VRChat.
tracking_checklist-STANDABLE_INSTALLED = Standable is installed
tracking_checklist-STANDABLE_INSTALLED-desc =
    Standable frequently causes tracking issues when used alongside { -app-name }. Standable should be fully uninstalled in Steam to ensure no issues arise.
    You must close SteamVR before uninstalling Standable in Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Shown when Standable is installed, because it often causes tracking issues with { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Calibrate your trackers
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = You didn't perform tracker calibration. Please let your trackers (highlighted in yellow) rest on a stable surface for a few seconds.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Shown when your trackers still need to rest on a stable surface to calibrate.
tracking_checklist-TRACKER_ERROR = Trackers with Errors
tracking_checklist-TRACKER_ERROR-desc = Some of your trackers have an error. Please restart the trackers highlighted in yellow.
tracking_checklist-TRACKER_ERROR-settings_desc = Shown when a tracker reports an error and needs to be restarted.
tracking_checklist-VRCHAT_SETTINGS = Configure VRChat settings
tracking_checklist-VRCHAT_SETTINGS-desc = You have misconfigured VRChat settings! This can negatively impact your tracking.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Shown when your VRChat settings could hurt your tracking.
tracking_checklist-VRCHAT_SETTINGS-open = Go to VRChat Warnings
tracking_checklist-UNASSIGNED_HMD = VR headset not assigned to Head
tracking_checklist-UNASSIGNED_HMD-desc = The VR headset should be assigned as a head tracker.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Shown when your VR headset is not assigned to the head.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Change your network profile
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc = {$count ->
    [one] Your network profile is currently set to Public ({$adapters}).
          This is not recommended for { -app-name } to function properly.
          <PublicFixLink>See how to fix it here.</PublicFixLink>
    *[many] Some of your network adapters are set to public:
            {$adapters}
            This is not recommended for { -app-name } to function properly.
            <PublicFixLink>See how to fix it here.</PublicFixLink>
}
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Open Control Panel
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Shown when a network adapter is set to Public, which can stop trackers from connecting.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Configure Continuous Calibration
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Enable Continuous Calibration to reduce 6-axis IMU yaw drift
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Shown when Continuous Calibration is not enabled.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Open Continuous Calibration settings
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Enable VRChat OSC tracking data
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat is connected, but isn't sending back your head and hand tracking data. Turn on the OSC tracking-data toggle in VRChat's settings. <OscTrackingLink>See how to enable it.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Shown when VRChat is connected but does not send back your head and hand tracking data.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Go to VRChat OSC Settings

tracking_checklist-ignore = Ignore

preview-recenter_mocap = Recenter Mocap Mode
preview-disable_render = Disable rendering
preview-disabled_render = Rendering disabled
preview-render_mode = Change rendering mode
preview-reset_camera = Reset camera
preview-tracking = 3D tracking preview
preview-camera_controls = Use the arrow keys to rotate the view, Shift and the arrow keys to pan, and plus and minus to zoom. Press Home to reset the camera.

toolbar-mounting_calibration = Mounting Calibration
toolbar-mounting_calibration-pick_method = Pick mounting method
toolbar-mounting_calibration-default = Body
toolbar-mounting_calibration-feet = Feet
toolbar-mounting_calibration-toes = Toes
toolbar-mounting_calibration-fingers = Fingers
toolbar-drift_reset = Drift Reset
toolbar-assigned_trackers = { $count ->
    [one] { $count } tracker assigned
    *[other] { $count } trackers assigned
}
toolbar-unassigned_trackers = { $count ->
    [one] { $count } tracker unassigned
    *[other] { $count } trackers unassigned
}

## Native app
titlebar-restore = Restore window
navbar-checklist = Checklist
navbar-more = More
navbar-vr_mode = VR mode
sidebar-skeleton = 3D skeleton
sidebar-skeleton-unavailable = Skeleton preview unavailable
sidebar-resize = Resize right panel
settings-sidebar-resize = Resize settings menu
proportions-preview-resize = Resize 3D preview
sidebar-hide = Hide right panel
sidebar-show = Show right panel
bvh-save_path = BVH file path
home-connection_group-hid = HID trackers
home-connection_group-dongle = Dongle #{ $id }
home-no_assigned_trackers-title = No assigned trackers
home-no_assigned_trackers-description = Assign your trackers to show them in this list.
tracker-table-column-signal = Ping / RSSI
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = No recent radio telemetry
tracker-continuous_calibration-locked = Continuous Calibration locked
tracking_checklist-FIRMWARE_UPDATE = Update tracker firmware

## Native settings
settings-section-select = Settings section
settings-host-feature_unavailable = { $feature } is unavailable on this host.
settings-host-service_unavailable = This host does not provide a settings service.
settings-profiles-active_badge = Active
settings-profiles-no_active = No active profile
settings-interface-behavior-start_on_boot = Start when I sign in
settings-interface-behavior-performance = Performance
settings-interface-behavior-fast_mode = Fast mode
settings-interface-behavior-fast_mode-description = Refresh the live interface more often.
settings-home-trackers = Show trackers
settings-home-trackers-assigned = Assigned trackers
settings-home-trackers-all = All trackers
settings-keybinds-delay_ms = Delay (milliseconds)
settings-keybinds-edit = Edit
settings-keybinds-empty = No shortcut actions are registered.
settings-keybinds-record = Record shortcut
settings-keybinds-unbound = Unbound
settings-tracking-filtering-description = Balance reduced jitter against tracking delay.
settings-tracking-position_constraints = Position and constraints
settings-trackers-calibration_group = Magnetometer and calibration
settings-trackers-calibration_mode = Calibration mode
settings-trackers-drift_compensation = Drift compensation
settings-value-seconds = { $label } (seconds)
settings-resets-delays = Reset delays
settings-resets-delays-description = Time to get into position before each reset.
settings-resets-tap = Tap to reset
settings-resets-tap-description = Enable reset gestures on supported trackers.
settings-routing-cell-fixed = Fixed
settings-routing-cell-na = N/A
settings-routing-output-driver_short = Driver
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Send head
settings-osc-vrchat-send_toes = Send toes
settings-osc-vrchat-use_oscquery = Discover with OSCQuery
settings-osc-vmc-avatar-pick = Choose avatar (.vrm or .glb)…
settings-osc-vmc-avatar-clear = Clear avatar
settings-osc-vmc-avatar-none = No VRM avatar loaded
vrc_config-badge-matches = Matches
vrc_config-badge-muted = Muted
vrc_config-badge-review = Review
vrc_config-empty = No settings to check.
settings-serial-auto = Auto
settings-serial-baud = { $baud } baud
settings-serial-connect_tracker = Connect a device by USB and select it in the console.
settings-serial-connection_failed = Console connection failed
settings-serial-device_disconnected = The selected tracker disconnected.
settings-serial-device_info = Device info
settings-serial-factory_reset-confirm = Factory reset { $tracker }?
settings-serial-factory_reset-loss = The tracker's Wi-Fi credentials and calibration will be erased.
settings-serial-unavailable = This host does not provide a device console.
settings-serial-waiting_output = Waiting for console output.
settings-logs-level-all = All levels
settings-logs-level-trace = Trace
settings-logs-matches_empty = No log entries match the selected level.
settings-logs-unavailable = Log streaming is unavailable on this host.
settings-config-title = Configuration
settings-config-description = View the current configuration or open the folder containing its files.
settings-config-inspect = View raw JSON
settings-config-refresh = Refresh raw JSON
settings-config-hide = Hide JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Show { -app-name }
tray-quit = Quit { -app-name }
tray-tooltip = { -app-name } Server
exit_warning-title = Trackers are still connected
exit_warning-description = { $count ->
    [one] 1 tracker is currently connected. Closing { -app-name } will stop tracking.
    *[other] { $count } trackers are currently connected. Closing { -app-name } will stop tracking.
}
exit_warning-confirm = Quit anyway
exit_warning-minimize = Minimize to tray
exit_warning-cancel = Cancel
exit_warning-disable = Don't warn me again when trackers are connected

settings-continuous_calibration-unavailable = Unavailable
settings-continuous_calibration-use_pose = Use pose
settings-continuous_calibration-reset_pose = Reset pose
settings-continuous_calibration-hide_poses = Hide resting-pose options
settings-continuous_calibration-loading = Loading Continuous Calibration settings…
settings-continuous_calibration-settings_unavailable = Continuous Calibration settings are unavailable.
settings-continuous_calibration-save_error = Couldn't save Continuous Calibration settings.
settings-continuous_calibration-debug-report = Diagnostic report
settings-continuous_calibration-debug-copied = Copied
settings-continuous_calibration-debug-copy_requested = Copy requested
settings-continuous_calibration-debug-copy_failed = Couldn't copy. Select the report to copy it manually.
settings-continuous_calibration-debug-no_corrections = No tracker corrections reported.
settings-continuous_calibration-recorder-get_into_position = Get into position
settings-continuous_calibration-recorder-cancelled = Pose recording was cancelled.
settings-continuous_calibration-recorder-unavailable = Pose recording is unavailable.
settings-continuous_calibration-recorder-already_running = A pose recording is already in progress.
settings-continuous_calibration-recorder-start_error = Couldn't start pose recording.
settings-continuous_calibration-recorder-cancel_error = Couldn't cancel pose recording.

tracking_checklist-checking = Checking tracking setup…
tracking_checklist-status-checking = Checking
tracking_checklist-status-clear = No action needed
tracking_checklist-status-required = Required
tracking_checklist-status-blocked = Blocked by an earlier step
tracking_checklist-status-warning = Recommended
tracking_checklist-muted_session = Muted for this session
tracking_checklist-muted_permanent = Muted permanently
tracking_checklist-mute_session = Mute for this session
tracking_checklist-mute_permanent = Mute permanently
tracking_checklist-muted_steps = Muted steps ({ $count })
tracking_checklist-muted_empty = No muted steps.
tracking_checklist-permanent_unavailable = Permanent mutes are unavailable. Session mutes last until the session ends.
tracking_checklist-error-open_network = Couldn't open network settings.
tracking_checklist-error-run_action = Couldn't run this action.
tracking_checklist-error-save_mute = Couldn't save this checklist mute.

vr_mode-unavailable_count = Unavailable: { $count }
vr_mode-status_summary = Tracker status summary

onboarding-assign_trackers-update_error = Could not update tracker assignments.
onboarding-assign_trackers-stale = The tracker or active profile changed. Select the tracker again.
onboarding-assign_trackers-replace_title = Replace the tracker assigned to { $part }?
onboarding-assign_trackers-replace_desc = { $tracker } will be unassigned.
onboarding-assign_trackers-replace_confirm = Replace tracker
onboarding-assign_trackers-changed = The assigned tracker changed. Select the body part again.
onboarding-assign_trackers-reset_desc = All assigned trackers will become unassigned.
onboarding-save_error = Could not save setup. Try again.
onboarding-confirm_error = Could not open the setup confirmation.
onboarding-wifi-unavailable = USB Wi-Fi provisioning is unavailable in this session.
onboarding-wifi-generic_error = Could not configure the tracker over USB.
onboarding-wifi-password_min = Enter at least 8 bytes, or leave the password empty for an open network.

calibration-unit-metric = Metric (cm)
calibration-unit-imperial = Imperial (ft, in)
calibration-height-measure_vr = Measure in VR
calibration-height-measured = Height measured and applied.
calibration-height-no_progress = Height calibration was requested. No live progress has been reported.
calibration-height-manual = Enter height manually
calibration-height-feet = Feet
calibration-height-inches = Inches
calibration-height-cm = Centimetres
calibration-height-apply = Apply height
calibration-height-unavailable = Applying an entered height is unavailable in this session.
calibration-height-devices_required = VR measurement needs a tracked headset and at least one tracked controller.
calibration-height-replace_title = Replace custom body proportions?
calibration-height-replace_desc = Scaling by height replaces your custom bone lengths with height-based proportions.
calibration-height-replace_confirm = Replace proportions
calibration-height-apply_error = Couldn't apply your height.
calibration-height-start_error = Couldn't start height calibration.
calibration-height-cancel_error = Couldn't cancel height calibration.
calibration-height-standing = Standing height
calibration-height-eye = Standing eye height
calibration-height-estimated = Estimated
calibration-height-manual_source = Entered manually
calibration-height-measured_source = Measured in VR
calibration-height-unknown = Source unknown
calibration-height-from_skeleton = From skeleton
calibration-height-tip = Measure in VR or enter your standing height first.
calibration-height-clear = Clear standing height
calibration-height-save = Save displayed value
calibration-height-scale_standing = Scale from standing height
calibration-height-scale_eye = Scale from eye height
calibration-height-scale_warning = This switches eye height back to an estimate from your standing height and scales your current proportions proportionally.
calibration-height-reset_title = Reset bone lengths?
calibration-height-eye_saved = Eye height measured and skeleton scaled to match.
calibration-height-skeleton = Skeleton height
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
calibration-height-adopt_skeleton_eye = Use skeleton eye height
calibration-height-reset_standard = Reset to standard proportions
calibration-height-open_game_offsets = Game Offsets
calibration-height-symptoms_title = What looks off?
calibration-height-symptom_1 = My feet float or sink when I stand straight
calibration-height-symptom_2 = My feet slide when I bend with straight legs
calibration-height-symptom_3 = My feet slide when I squat or sit
calibration-height-symptom_4 = My feet stay put in the preview, but my avatar looks off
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
calibration-proportions-tab_auto = AutoBone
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
calibration-autobone-keep_skeleton = Keep skeleton height
calibration-autobone-keep_desc = Turn this off to estimate eye height from motion. Your standing height stays the same.
calibration-autobone-eye_updated = Apply will save an estimated eye height of { $heightCm } cm.
calibration-autobone-eye_fallback = There wasn’t enough motion to estimate eye height, so it stayed the same.
calibration-proportions-grouped = Grouped / ratios
calibration-proportions-precise = Precise lengths
calibration-proportions-adjust_ratios = Adjust ratios: { $group }
calibration-proportions-ratios_desc = Changing a ratio redistributes the other lengths in this group without changing its total length.
calibration-proportions-reset_title = Reset body proportions?
calibration-proportions-reset_desc = Your custom bone lengths will be replaced by the defaults for your configured height.
calibration-proportions-reset_button = Reset to defaults…
calibration-proportions-import = Import JSON…
calibration-proportions-export = Export JSON…
calibration-proportions-empty = No body measurements have been reported for the active profile.
calibration-proportions-grouped_hint = Adjust the overall length of a group or how its individual parts are divided.
calibration-proportions-precise_hint = Enter individual measurements in centimetres.
calibration-proportions-editing_unavailable = Measurement editing is unavailable in this session.
calibration-proportions-save_error = Couldn't save this measurement.
calibration-proportions-reset_error = Couldn't reset body proportions.
calibration-proportions-import_error = Couldn't import body-proportions.json.
calibration-proportions-export_error = Couldn't export body-proportions.json.
calibration-proportions-export_title = Export body proportions
calibration-proportions-export_format = Export format
calibration-proportions-export_format_current = Current skeleton
calibration-proportions-export_format_v21 = v21 (legacy)
calibration-proportions-export_saved = Saved to { $path }.
calibration-proportions-import_applied = Body proportions applied.
calibration-proportions-import_converted = Body proportions converted and applied. Legacy head, controller, and tracker offsets have no equivalents; current skeleton geometry is used instead.
calibration-proportions-export_v21_note = v21 merges waist segments and ankle height into legacy lengths. Separate waist ratios and ankle pivots are not preserved.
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
calibration-autobone-unavailable_desc = AutoBone optimization is unavailable in this session.
calibration-autobone-alternative = Scale the skeleton using your height, or adjust individual measurements manually.
calibration-autobone-scaled = Scaled proportions
calibration-autobone-readiness-title = Tracker readiness
calibration-autobone-intro = If your knees point the wrong way, calibrate mounting first. An incorrect height can skew the estimates.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = All required trackers are streaming and ready to record.
calibration-autobone-readiness-not_ready = Check head position and rotation (Driver or OSC), then assign a torso tracker and trackers on both thighs and shins. VMC skeletons cannot be used.
calibration-autobone-readiness-head_pos = Head position
calibration-autobone-readiness-head_rot = Head rotation
calibration-autobone-readiness-torso = Torso tracker
calibration-autobone-readiness-legs = Upper & lower legs
calibration-autobone-readiness-paused = Resume tracking before starting AutoBone.
calibration-autobone-readiness-busy = Wait for height or mounting calibration to finish first.
calibration-autobone-preserve_height-label = Keep current standing height
calibration-autobone-preserve_height-desc = Keep this on if your height is correct. Otherwise correct it first or turn this off to estimate height from motion. Check the result before applying.
calibration-autobone-guide-title = Recording steps (40 seconds)
calibration-autobone-guide-step_1 = 1. Stand tall and look straight ahead for four seconds.
calibration-autobone-guide-step_2 = 2. Keep both heels flat. Do two half-squats, then hinge forward with nearly straight legs toward each knee.
calibration-autobone-guide-step_3 = 3. Return to your starting stance. Hold still until recording ends.
calibration-autobone-start = Start Recording
calibration-autobone-recording-title = Recording motion
calibration-autobone-cue-timer = { $seconds } s left
calibration-autobone-recording-knees = Do two half-squats while keeping both heels flat on the floor. Stand tall after each one.
calibration-autobone-recording-left = Keep your legs nearly straight, hinge at the hips to lean forward slightly toward your left knee, then stand tall.
calibration-autobone-recording-right = Keep your legs nearly straight, hinge at the hips to lean forward slightly toward your right knee, then stand tall.
calibration-autobone-recording-lower = Do one slightly deeper half-squat (heels flat) and one straight-leg forward lean, then stand tall.
calibration-autobone-recording-repeat = Do two more half-squats. Keep both heels flat.
calibration-autobone-recording-return = Stand as you did at the start. Keep your feet in place.
calibration-autobone-recording-phase-startNeutral = Stand tall, look straight ahead and keep both feet flat.
calibration-autobone-recording-phase-endNeutral = Hold still until recording ends.
calibration-autobone-recording-timer = { $elapsed } / { $total } s
calibration-autobone-recording-frames = { $frames } synced frames
calibration-autobone-recording-coverage = Head height change { $hmdCm } cm · Smaller knee range { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Finish Early
calibration-autobone-processing-title = Optimizing body proportions
calibration-autobone-processing-step = Iteration { $step } / { $total } · Ankle RMS { $rmsCm } cm
calibration-autobone-review-title = Review AutoBone estimates
calibration-autobone-review-weak = Some lengths rely on typical proportions or reached a limit. Check your height and mounting, then record again if they look wrong.
calibration-autobone-review-subtitle = Less foot slide means a better fit for this recording. Check the lengths before applying. Your profile has not changed.
calibration-autobone-review-contact = The estimated ankle positions varied. Inaccurate body proportions can cause this. If your feet stayed in place, review the lengths before applying. If you stepped, record again.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Pure-FK foot slide (this recording)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Estimated ankle shift (fixed ankle-height model)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Recording coverage
calibration-autobone-metric-samples-value = { $usable } / { $total } frames · { $bands } spine bands
calibration-autobone-height-updated = Estimated standing height: { $heightCm } cm (will be saved on Apply).
calibration-autobone-height-fallback = Standing height was kept unchanged because this recording did not strongly constrain eye height.
calibration-autobone-support-dataDriven = Data-driven
calibration-autobone-support-bandCoupled = Estimated as a group
calibration-autobone-support-priorGuided = Based on typical proportions
calibration-autobone-support-clamped = At a limit
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Apply Proportions
calibration-autobone-redo = Record Again
calibration-autobone-discard = Discard
calibration-autobone-applied = AutoBone proportions applied to your profile.
calibration-autobone-retry = Try Again
calibration-autobone-dismiss = Dismiss
calibration-autobone-action_error = Couldn't complete that AutoBone action.
calibration-autobone-failure-title = AutoBone could not complete
calibration-autobone-failure-WorkerUnavailable = AutoBone background worker is unavailable.
calibration-autobone-failure-MissingTrackers = Required head, torso, or leg trackers stopped streaming during recording.
calibration-autobone-failure-InterruptedByReset = Recording was interrupted by a skeleton reset.
calibration-autobone-failure-InterruptedByPause = Recording was interrupted because tracking was paused.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone was interrupted because profile settings or assignments changed.
calibration-autobone-failure-SourceChanged = One or more tracker sources changed or reconnected during recording.
calibration-autobone-failure-HmdTrackingUnstable = Headset tracking jumped unexpectedly; check tracking stability and try again.
calibration-autobone-failure-InsufficientData = Too few usable poses. Check tracker connections and stand still at the start and end.
calibration-autobone-failure-InsufficientMovement = Too little movement. Bend both knees together and lower your hips a little more if comfortable.
calibration-autobone-failure-HighResidual = The new lengths didn’t reduce the estimated ankle error enough. Check your height and tracker mounting before recording again.
calibration-autobone-failure-FkRegression = The new lengths increased estimated foot slide, so your proportions stayed the same. Check your height and tracker mounting before recording again.
calibration-autobone-failure-InfeasibleBounds = The recorded motion does not fit the allowed bone lengths. Check your height and ankle height.
calibration-autobone-failure-NumericalFailure = AutoBone could not find stable lengths. Try a shallow squat and check that both knees bend forward in the preview before recording again.
calibration-autobone-failure-Cancelled = AutoBone calibration was cancelled.
calibration-autobone-failure-WorkerFailed = AutoBone background worker failed unexpectedly.
calibration-mounting-blocker-full_reset = Stand upright, look straight ahead, and run a full reset before starting mounting calibration.
calibration-mounting-blocker-no_trackers = Connect and assign at least one active tracker before calibrating mounting.
calibration-mounting-blocker-positional_head = Step mounting requires a headset or head tracker with position tracking.
calibration-mounting-auto_hint = Start the countdown and hold the pose until it ends.
calibration-mounting-fingers = Keep your wrists straight and extend your fingers in line with your forearms.
calibration-mounting-toes = Keep your toes straight against the floor. Don’t curl them.
glove_calibration-title = Glove calibration
glove_calibration-prepare = Run a full reset and calibrate finger mounting first. Both steps below use all tracked hands.
glove_calibration-trackers = Connect a wrist tracker and at least one finger tracker on the same hand. Check their assignments and tracking status.
glove_calibration-open-hint = 1 of 2. Open your hands and straighten your fingers. Hold still until the countdown ends.
glove_calibration-open = Capture open hands
glove_calibration-fist-hint = 2 of 2. Make a fist and hold it until the countdown ends. This saves the calibration.
glove_calibration-fist = Capture fists and save
glove_calibration-clear-hint = Remove saved glove calibration for both hands in this profile? You’ll need to capture both poses again.
glove_calibration-clear = Clear calibration
glove_calibration-cleared = Glove calibration cleared.
glove_calibration-saved = Glove calibration applied. Temporary trackers keep it only for this session.
glove_calibration-recapture = Capture your open hands again with the same trackers for both poses.
glove_calibration-bend = Your fingers didn’t bend far enough. Close your fists more tightly and try again.
calibration-mounting-front = Front
calibration-mounting-side = Side
calibration-mounting-feet_detail = Foot close-up
calibration-mounting-alignment = Look straight ahead. Keep your feet hip-width apart and your knees the same distance apart, pointing in the direction of your toes.
calibration-mounting-live = Your pose
calibration-mounting-step_hint = Stand still and face forward before starting. Take one step straight ahead, stop, and hold still while your tracker orientations are calculated.
calibration-mounting-step_start = Start step mounting
calibration-mounting-step_canceled = Step mounting canceled.
calibration-mounting-step_no_progress = Step mounting was requested. No live progress has been reported.
calibration-mounting-manual-no_orientation = No orientation reported
calibration-mounting-manual-hint = Use the arrow keys when a direction is focused, or enter a custom angle.
calibration-mounting-manual-gamepad_hint = Use the arrow keys or D-pad to choose a direction. Confirm to apply.
calibration-mounting-manual-custom_yaw = Custom yaw (degrees)
calibration-mounting-manual-apply = Apply orientation
calibration-mounting-manual-keep = Keep this orientation during pose and step calibration
calibration-mounting-manual-fixed = Fixed orientation
calibration-mounting-manual-unfixed = Not fixed
calibration-mounting-manual-fixed_hint = Pose and step mounting calibration skip this tracker.
calibration-mounting-manual-unfixed_hint = Pose and step mounting calibration can update this orientation.
calibration-mounting-manual-assign_first = Assign this tracker to a body part to edit its mounting.
calibration-mounting-manual-lock_current = Fix current orientation
calibration-mounting-manual-unlock = Release fixed orientation
calibration-mounting-manual-unavailable = Mounting orientation changes are unavailable in this session.
calibration-mounting-manual-save_error = Couldn't save the mounting orientation.
calibration-mounting-select_error = Couldn't select the mounting method.

tracker-detail-unavailable = Tracker is no longer available
tracker-detail-hardware_radio = Hardware and radio
tracker-detail-voltage = Battery voltage
tracker-detail-charging = Charging
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Enable magnetometer use in Tracker settings first.
tracker-detail-save_offset = Save offset
tracker-detail-forget_unavailable = Forgetting Wi-Fi devices is unavailable.
tracker-detail-extra_unavailable = Additional tracker controls are unavailable.
tracker-detail-info_error = Could not load tracker information.
tracker-detail-telemetry_error = Could not load tracker telemetry.
dongle-detail-unavailable = Dongle is no longer available
dongle-detail-save_name = Save name
dongle-detail-rename_unavailable = Renaming this dongle is unavailable.
dongle-detail-info_error = Could not load dongle information.
dongle-detail-paired_unavailable = Paired tracker details are unavailable.
dongle-detail-telemetry_error = Could not load receiver telemetry.
dongle-detail-tracker_details = Tracker details

firmware-update-title = Firmware update
firmware-update-description = Update compatible trackers over Wi-Fi or USB. Keep them powered and connected until the update finishes.
firmware-update-unavailable = Firmware updates are unavailable on this host.
firmware-update-available = Available updates
firmware-update-checking = Checking connected trackers for compatible releases…
firmware-update-none = No compatible updates are available for connected trackers.
firmware-update-local_file = Choose local firmware (.bin)…
firmware-update-local_selected = Selected image: { $name }
firmware-update-unknown_version = Unknown version
firmware-update-version_change = { $current } to { $available }
firmware-update-queue_selected = Queue selected updates
firmware-update-queue_title = Update queue
firmware-update-retry = Retry
firmware-transport-ota = ESP OTA (TCP port { $port })
firmware-transport-serial = Serial ({ $port })
firmware-stage-queued = Queued
firmware-stage-downloading = Downloading firmware
firmware-stage-connecting = Connecting
firmware-stage-authenticating = Authenticating
firmware-stage-waiting-for-bootloader = Waiting for bootloader
firmware-stage-uploading = Uploading
firmware-stage-verifying = Verifying firmware
firmware-stage-rebooting = Rebooting tracker
firmware-stage-provisioning = Setting up Wi-Fi
firmware-stage-complete = Complete
firmware-stage-failed = Failed
firmware-tool-intro = Build or select firmware for your tracker's board and IMU, then flash it over a supported connection.
firmware-tool-unavailable = Firmware building and flashing are unavailable on this host.
firmware-tool-step-configure = Configure
firmware-tool-step-build = Build
firmware-tool-step-target = Choose device
firmware-tool-step-flash = Flash
firmware-tool-current = (current)
firmware-tool-board_imu = Board and IMU
firmware-tool-loading_sources = Loading firmware sources…
firmware-tool-reload_sources = Reload firmware sources
firmware-tool-no_sources = No firmware sources are available.
firmware-tool-choose_source = Choose a firmware source
firmware-tool-choose_board = Choose your board
firmware-tool-choose_imu = Choose an IMU
firmware-tool-build_button = Build firmware
firmware-tool-select_local_bin = Select local .bin image…
firmware-tool-back_configure = Back to configuration
firmware-tool-retry_build = Retry build
firmware-tool-choose_device = Choose a device
firmware-tool-built_image = Built image: { $label }
firmware-tool-no_targets = No compatible target found. Connect your board by USB or power on an eligible OTA tracker.
firmware-tool-boot_button_hint = Put the board into bootloader mode using its boot button before flashing.
firmware-tool-unknown_board_hint = The board type cannot be detected over this port. Check that the connected board matches the image.
firmware-tool-wifi_after_flash = Set up Wi-Fi after flashing
firmware-tool-wifi_usb_hint = Credentials are sent to the tracker over USB, not to the build service.
firmware-tool-keep_powered = Keep the device powered and connected during flashing.
firmware-tool-change_config = Change configuration
firmware-tool-flash_wifi = Flash over Wi-Fi
firmware-tool-flash_usb = Flash over USB
firmware-tool-retry_flash = Retry flash
firmware-tool-build_another = Build another image


# Diagnostic charts

charts-history_window = History window
charts-now = Now
charts-no_samples = No samples in this window
charts-latest_samples = Latest samples
charts-seconds_ago = { $seconds } s ago
charts-telemetry_unavailable = Live telemetry is unavailable
charts-telemetry_waiting = Waiting for tracker telemetry
charts-receiver_unavailable = Receiver telemetry is unavailable
charts-receiver_waiting = Waiting for receiver telemetry
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Gyroscope / magnetometer
charts-radio_rssi_loss = Radio RSSI / loss
charts-min_max = Min/Max
charts-series_loss = Loss
charts-column_gap = Gap
charts-packet_gaps = Packet gaps and drops
charts-no_receiver_history = No receiver history
charts-no_gaps = No observed gaps in this window
charts-gaps_summary =
    { $count ->
        [one] 1 gap in this window · Short bars: delayed · Tall bars: dropped
       *[other] { $count } gaps in this window · Short bars: delayed · Tall bars: dropped
    }
charts-packets_dropped = { $count } dropped
charts-no_confirmed_loss = no confirmed packet loss
charts-gap_timeline_label = Packet gap timeline. Use the arrow keys to inspect events.
charts-observed_outage = observed outage

tracker-detail-assign_error = Could not change the tracker assignment.
tracker-detail-mag_error = Could not change magnetometer use.
tracker-detail-offset_error = Could not save the bone offset.
tracker-detail-forget_error = Could not forget the Wi-Fi tracker.
tracker-detail-mag_unsupported = This tracker does not have a magnetometer.
dongle-detail-rename_error = Could not rename the dongle.
calibration-mounting-calibrate_error = Couldn't calibrate mounting.
calibration-mounting-full_reset_error = Couldn't run a full reset.
calibration-mounting-countdown = Mounting countdown
calibration-mounting-stand_upright_hint = Stand upright and face forward before pressing.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Reset to default
preview-enable_render = Enable rendering
preview-hidden_click_to_enable = Click to re-enable 3D preview
tracker-rotation-raw = Raw rotation
tracker-rotation-output = Output rotation
tracker-settings-model_preview-hide = Hide
tracker-settings-model_preview-show = Show 3D preview
widget-skeleton_visualizer-pause = Pause
widget-skeleton_visualizer-resume = Resume
onboarding-assign_trackers-undo = Undo
onboarding-assign_trackers-reset_confirm_count = All { $count } assigned trackers will be unassigned. You can undo this immediately after.
onboarding-assign_trackers-reset_undone = Previous assignments restored.



# SlimeVR Config Import & Serial Console Controls
official-import-title = Import from SlimeVR
official-import-description = Import body proportions, tracker assignments, mounting orientations, the Continuous Calibration setting and OSC/VMC outputs. For SlimeVR v21 (standalone or Steam), choose vrconfig.yml. For standalone v22, use the configuration folder containing global.json.
official-import-rescan = Rescan
official-import-choose_file = Choose File…
official-import-file_too_large = The selected configuration file is too large to read.…
official-import-mode-new_profile = Import into a new profile
official-import-mode-new_profile_desc = Create and switch to a separate imported profile instead of overwriting your active profile.
official-import-profile_name = New profile name
official-import-profile_name_placeholder = imported
official-import-detected_heading = Detected SlimeVR Installations
official-import-detected_scanning = Scanning standard SlimeVR configuration folders…
official-import-detected_empty = No SlimeVR configuration folders were detected in standard locations. Choose a vrconfig.yml or v22 JSON file, or enter a folder path below.
official-import-badge-classic = vrconfig.yml (format { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Import
official-import-path_placeholder = Path to vrconfig.yml or SlimeVR v22 config folder…
official-import-import_path = Import Path
official-import-summary-height = Height { $heightCm } cm ({ $bones } custom bones)
official-import-summary-bones_only = { $bones } custom bones
official-import-summary-trackers = { $assigned }/{ $total } trackers assigned
official-import-result-title = Imported into settings "{ $settingsProfile }" and user "{ $userProfile }"
official-import-serial-autoscroll = Auto-scroll
official-import-serial-copy = Copy
official-import-serial-copied = Copied
official-import-serial-set_wifi = Set Wi-Fi…
official-import-serial-wifi_title = Provision Tracker Wi-Fi
official-import-serial-wifi_desc = Send Wi-Fi network credentials over USB serial to the connected ESP tracker.
official-import-serial-wifi_ssid = Network SSID
official-import-serial-wifi_password = Password

# First-close tray choice & desktop preferences
tray_first_close-title = Close { -app-name }?
tray_first_close-description = Choose what happens when you close the { -app-name } window. You can change this later in Settings → Behavior → Close behavior.
tray_first_close-minimize = Minimize to tray
tray_first_close-quit = Quit { -app-name }
tray_first_close-remember = Remember my choice
settings-interface-behavior-close_behavior = Close behavior
settings-interface-behavior-close_behavior-description = Choose what happens when you click the main window close button.
settings-interface-behavior-close_behavior-ask = Ask every time
settings-interface-behavior-close_behavior-minimize = Minimize to tray
settings-interface-behavior-close_behavior-quit = Quit directly
settings-sidebar-about = About
settings-sidebar-about_updates = About & Updates
settings-about-description = Project details, app updates, build metadata, disclaimer, and licenses.
settings-about-project = Project
settings-about-source = { -app-name } source code
settings-about-releases = App releases
settings-about-firmware = SlimeNRF firmware
settings-about-tracker_source = Tracker source code
settings-about-receiver_source = Receiver source code
settings-about-firmware_releases = Firmware releases
settings-about-link_failed = Cannot open link. Copy the address instead.
settings-about-build_time = Build time
settings-about-git_sha = Build commit (SHA)
settings-about-disclaimer-title = Disclaimer
settings-about-disclaimer-body = { -app-name } is a third-party version of SlimeVR Server, rewritten, modified and released under a different name. It is not affiliated with, endorsed by, or supported by SlimeVR. SlimeVR is not responsible for issues with this version. Please report them to this project. All names and trademarks belong to their respective owners.
settings-interface-behavior-gamepad_navigation = Gamepad navigation
settings-interface-behavior-gamepad_navigation-description = Allow connected gamepads to navigate the { -app-name } interface.
settings-sidebar-maintenance = Add-on Maintenance
settings-maintenance-description = Manage SteamVR drivers, controller shortcuts and maintenance tools.
settings-maintenance-driver-title = SteamVR OpenVR Driver
settings-maintenance-driver-update_failed_title = SteamVR OpenVR driver registration failed
settings-maintenance-driver-update_running = Close SteamVR and select { firmware_tool-retry } to install the matching { -app-name } driver.
settings-maintenance-driver-update_missing = SteamVR configuration was not found. Start SteamVR once, then close it and select “{ firmware_tool-retry }” so { -app-name } can register the driver.
settings-maintenance-driver-update_failed = { -app-name } couldn’t update the SteamVR driver.
settings-maintenance-driver-update_ignore = Ignore
settings-maintenance-driver-update_ignore_hint = If you don’t need SteamVR right now (for example, using OSC with a standalone headset), select “{ settings-maintenance-driver-update_ignore }” to skip driver registration. You can register manually later in { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Manage the bundled { -bundled-driver-name } driver and switch between { -bundled-driver-name } and the SlimeVR driver without administrator privileges.
settings-maintenance-steamvr-runtime = SteamVR runtime
settings-maintenance-driver-rust = Bundled driver ({ -bundled-driver-name })
settings-maintenance-driver-official = SlimeVR driver
settings-maintenance-driver-conflict = Both the { -bundled-driver-name } and SlimeVR drivers are enabled. Switch to one to avoid duplicate virtual trackers.
settings-maintenance-driver-actions = Driver actions
settings-maintenance-driver-actions-description = Changes take effect after restarting SteamVR if it is currently running.
settings-maintenance-driver-register = Register & Enable
settings-maintenance-driver-unregister = Unregister
settings-maintenance-driver-registered = Registered
settings-maintenance-driver-version_bundled = Bundled v{ $version }
settings-maintenance-driver-version_mismatch = Registered v{ $registered } · Bundled v{ $bundled }
settings-maintenance-driver-register_only = Register
settings-maintenance-driver-flatpak = The driver is registered on startup for both native Steam and Flatpak Steam. Unregister to stop automatic registration. Register again to turn it back on.
settings-maintenance-driver-possible_conflict = Both { -bundled-driver-name } and the SlimeVR driver are registered. Enable only one in SteamVR to avoid duplicate trackers.
settings-maintenance-driver-switch_rust = Use { -bundled-driver-name }
settings-maintenance-driver-switch_official = Switch to SlimeVR
settings-maintenance-state-running = Running
settings-maintenance-state-not_running = Not running
settings-maintenance-state-enabled = Enabled
settings-maintenance-state-disabled = Disabled
settings-maintenance-state-blocked = Blocked
settings-maintenance-state-not_installed = Not installed
settings-maintenance-bindings-title = SteamVR controller shortcuts
settings-maintenance-bindings-status = Shortcut service
settings-maintenance-bindings-autostart = Enable automatically with SteamVR
settings-maintenance-bindings-autostart-description = Select { -app-name } in SteamVR’s controller bindings to assign buttons for resets, mounting calibration and pausing tracking.
settings-maintenance-bindings-actions = Advanced diagnostics
settings-maintenance-bindings-start = Start
settings-maintenance-bindings-stop = Stop
settings-maintenance-bindings-restart = Restart
settings-maintenance-bindings-disable = Disable
settings-maintenance-bindings-state-running = Running
settings-maintenance-bindings-state-waiting_for_steamvr = Waiting for SteamVR
settings-maintenance-bindings-state-stopped = Stopped
settings-maintenance-bindings-state-disabled = Disabled
settings-maintenance-bindings-state-failed = Failed
settings-maintenance-bindings-retry-paused = Automatic retries stopped. Restart shortcuts or SteamVR to try again.
settings-maintenance-bindings-unresponsive = OpenVR is not responding. If this continues, restart { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR is not running. Shortcuts will turn on automatically when SteamVR starts.
settings-maintenance-bindings-feedback-steamvr_required = Start SteamVR first to enable shortcuts manually.
settings-maintenance-tools-title = System Maintenance Tools
settings-maintenance-tools-description = Windows Firewall exceptions and ESP USB-to-Serial drivers require Administrator privileges and run in a separate visible console window to avoid silent elevation and antivirus false positives.
settings-maintenance-tools-external = External tools
settings-maintenance-tools-external-description = Launch the bundled interactive tools console or open the application folder.
settings-maintenance-tools-open_script = Open Tools Console
settings-maintenance-tools-open_app_dir = Open App Folder
settings-maintenance-backup-title = Backup & Restore
settings-maintenance-backup-mobile_title = Configuration Backup
settings-maintenance-backup-description = Export your profiles, tracker assignments, and app settings to a portable .zip archive, or restore a previous backup.
settings-maintenance-backup-mobile_description = Restore your profiles, tracker assignments, and app settings from a portable .zip backup created on desktop.
settings-maintenance-backup-include_media = Include VRM models and custom sounds
settings-maintenance-backup-include_media-description = Add saved VRM avatars and custom feedback audio files to the backup archive (increases file size).
settings-maintenance-backup-actions = Configuration archive
settings-maintenance-backup-actions-description = Restoring a backup automatically saves a safety copy of your current settings first.
settings-maintenance-backup-export = Export Backup (.zip)
settings-maintenance-backup-import = Import Backup (.zip)
settings-maintenance-backup-save_title = Export Configuration Backup
settings-maintenance-backup-open_title = Import Configuration Backup
settings-maintenance-backup-filter = Configuration backup (.zip)
settings-maintenance-backup-too_large = Selected backup exceeds the { $maxMb } MB limit.
settings-maintenance-backup-exported = Exported { $files } file(s) to { $path }.
settings-maintenance-backup-exported_count = Exported configuration backup ({ $files } file(s)).
settings-maintenance-backup-import-confirm_title = Restore configuration backup?
settings-maintenance-backup-import-confirm_body = This backup was created on { $date } ({ -app-name } { $version }) and contains { $files } file(s) ({ $media } media file(s)). Current settings will be backed up automatically before restoring.
settings-maintenance-backup-import-confirm_action = Restore Backup
settings-maintenance-backup-import-cancel = Cancel
settings-maintenance-backup-imported = Restored { $files } file(s) from backup. A safety copy of your previous settings was saved automatically.
settings-maintenance-backup-imported_partial = Restored { $files } file(s) from backup, but some local app storage entries could not be restored: { $error }. A safety copy of your previous settings was saved automatically.
settings-maintenance-unregister_all-title = Unregister All System Integrations
settings-maintenance-unregister_all-description = Prepare this installation for removal by unregistering the SteamVR driver, disabling SteamVR auto-launch, turning off Launch at Login, and cleaning Flatpak host bridge files when safe. Your calibration, profiles, and user data are never deleted.
settings-maintenance-unregister_all-description_login_only = Prepare this installation for removal by turning off Launch at Login. Your calibration, profiles, and user data are never deleted.
settings-maintenance-unregister_all-field = Pre-uninstall cleanup
settings-maintenance-unregister_all-field-description = Removes OS and SteamVR registrations while keeping all personal data and profiles intact.
settings-maintenance-unregister_all-action = Unregister All Integrations
settings-maintenance-unregister_all-confirm_title = Unregister all system integrations?
settings-maintenance-unregister_all-confirm_body = This will unregister the SteamVR OpenVR driver, disable Start with SteamVR, turn off Launch at Login, and remove Flatpak host bridge directories when SteamVR is closed. Your user profiles, calibration, and personal data remain untouched.
settings-maintenance-unregister_all-confirm_body_login_only = This will turn off Launch at Login. Your user profiles, calibration, and personal data remain untouched.
settings-maintenance-unregister_all-confirm_action = Unregister All
settings-maintenance-unregister_all-success = Unregistered all system integrations. Your profiles, calibration, and personal data were not modified.
settings-maintenance-unregister_all-partial = Some system integrations could not be unregistered: { $details }. Other steps completed, and your personal data was not modified.
settings-maintenance-unregister_all-failed = Could not unregister system integrations: { $details }. Your profiles, calibration, and personal data were not modified.
settings-maintenance-unregister_all-step-driver = SteamVR driver
settings-maintenance-unregister_all-step-steamvr_autolaunch = Start with SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Launch at Login
settings-shortcuts-registration_failed = One or more global shortcuts could not be registered by the system.
settings-interface-behavior-start_with_steamvr = Start with SteamVR
settings-interface-behavior-start_with_steamvr-description = Register { -app-name } as a SteamVR startup overlay app so it launches automatically when SteamVR starts.
settings-interface-behavior-close_with_steamvr = Close with SteamVR
settings-interface-behavior-close_with_steamvr-description = Automatically quit { -app-name } after SteamVR closes during a session.
settings-interface-behavior-steamvr_overlay = SteamVR overlay app
settings-interface-behavior-steamvr_overlay-description = The SteamVR dashboard shows the { -app-name } desktop window.
settings-interface-behavior-steamvr_tracker_alerts = Tracker offline alerts
settings-interface-behavior-steamvr_tracker_alerts-description = Show an alert in VR when a tracker disconnects or reconnects.
settings-interface-behavior-steamvr_hid_tracker_alerts = Include HID trackers
settings-interface-behavior-steamvr_low_battery_alerts = Low battery alerts for trackers
settings-interface-behavior-steamvr_calibration_guide = In-VR calibration guide
settings-interface-behavior-steamvr_calibration_guide-description = Show calibration instructions in your headset. You can start calibration on the desktop even with the overlay app off.

## Windows installer
installer-group-steamvr = SteamVR Integration:
installer-group-system = System options (firewall and ESP require administrator rights):
installer-task-steamvr_keep = Keep existing SteamVR driver unchanged (safe while VR is running)
installer-task-steamvr_install = Install / update and enable { -bundled-driver-name } driver (disables SlimeVR driver if present)
installer-task-firewall = Add / update Windows Firewall exceptions
installer-task-esp = Install ESP USB drivers (Wi-Fi trackers only, not needed with a receiver)
installer-uninstall-title = Uninstall { -app-name }
installer-uninstall-desc = Choose any additional items to remove when uninstalling { -app-name }. Your settings and calibration data are kept by default.
installer-uninstall-purge-label = Delete all personal settings and app data
installer-uninstall-purge-hint = Removes calibration profiles, proportions, VRM models, installed plugins, and local data in:
installer-uninstall-firewall-label = Remove { -app-name } Windows Firewall rules
installer-uninstall-firewall-hint = Requires administrator confirmation. Declining the prompt will not cancel uninstallation.
installer-uninstall-continue = Uninstall
installer-uninstall-purge-confirm = Are you sure you want to permanently delete all { -app-name } settings, calibration profiles, body proportions, VRM models, and plugins? This cannot be undone.

## Upstream parity & quality additions
settings-serial-clear_pairing = Clear Pairing
settings-serial-clear_pairing-confirm = Clear pairing on { $tracker }?
settings-serial-clear_pairing-loss = Paired tracker bonds stored on this device will be erased.
home-sort-label = Sort trackers
home-sort-default = Default (by device)
home-sort-body_part = Body Part
home-sort-asc = Ascending
home-sort-desc = Descending
tracker-warmup-label = Thermal readiness
tracker-warmup-startup_hold-short = Keep still ({ $secs }s)
tracker-warmup-startup_hold-detail = Keep the tracker still for { $secs } more seconds so gyro bias can settle after startup.
tracker-warmup-cold_start-short = Cold start
tracker-warmup-cold_start-detail = Cold start detected. Turn the tracker off, let it warm up to room temperature, then turn it on again.
tracker-warmup-warming_up-short = Warming up ({ $mins }m)
tracker-warmup-warming_up-detail = Temperature stability not yet confirmed (running for { $mins } min). Informational only; calibration does not wait for this.
tracker-warmup-stable-short = Temperature stable
tracker-warmup-stable-detail = IMU temperature has stabilized (< 0.5 °C change). Informational only.
settings-osc-vmc-avatar-add = Add VRM
settings-osc-vmc-avatar-remove = Remove { $name }
settings-interface-appearance-date_format = Date format
settings-interface-appearance-date_format-description = Controls how dates are displayed in logs, About info, and firmware build dates.
settings-interface-appearance-date_format-auto = Automatic ({ $sample })
settings-interface-sounds-custom_title = Custom feedback sounds
settings-interface-sounds-custom_description = Choose custom audio files (WAV, OGG, FLAC, or MP3) for individual feedback cues.
settings-interface-sounds-default = Built-in default
settings-interface-sounds-choose = Choose
settings-interface-sounds-preview = Preview sound
settings-interface-sounds-reset = Reset
settings-interface-sounds-slot-full_reset = Full reset
settings-interface-sounds-slot-yaw_reset = Yaw reset
settings-interface-sounds-slot-mounting_reset = Mounting reset
settings-interface-sounds-slot-countdown = Countdown tick
settings-interface-sounds-slot-tracking_pause = Pause tracking
settings-interface-sounds-slot-tracking_play = Resume tracking
settings-interface-sounds-slot-mew = Reset chime
tracker-status-fallback = Fallback
tracker-detail-drift_rate = Yaw drift rate
tracker-detail-mounting_axis_offset = Mounting axis offset
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Persist torso and leg routes on disconnect
settings-routing-fallback-description = Keep SteamVR and VRChat OSC outputs active for torso and leg chains while live sibling trackers remain, disabling automatically on arm/elbow chains so game IK takes over.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Velocity-adaptive smoothing
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Reduce smoothing lag during fast movement while preserving smooth filtering when slow or still.
settings-continuous_calibration-pause_not_upright-label = Pause centering outside standing/sitting
settings-continuous_calibration-pause_not_upright-description = Keep resting yaw locks active, but pause moving yaw centering while kneeling or lying down.
settings-sidebar-diagnostics = Connection Diagnostics
settings-diagnostics-description = Live connection health, telemetry rates, packet loss, yaw drift, and disconnect or freeze events for the current session.
settings-diagnostics-summary-title = Session summary
settings-diagnostics-uptime = Session uptime
settings-diagnostics-active = Active trackers
settings-diagnostics-fallback = Fallback active
settings-diagnostics-drops = Drops & issues
settings-diagnostics-trackers-title = Tracker connection health
settings-diagnostics-trackers-empty = No trackers detected in this session yet.
settings-diagnostics-unavailable = Connection diagnostics are not available from the current host.
settings-diagnostics-frozen = Frozen
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Loss { $value }
settings-diagnostics-tracker-drops = { $count } drops
settings-diagnostics-events-title = Session connection events
settings-diagnostics-events-count = Showing { $count } recent events
settings-diagnostics-events-empty = No disconnect, timeout, or freeze events recorded in this session.
settings-diagnostics-clear_events = Clear events
settings-diagnostics-reason-disconnected = Disconnected
settings-diagnostics-reason-timed_out = Timed out
settings-diagnostics-reason-error = Error
settings-diagnostics-reason-occluded = Occluded
settings-diagnostics-reason-frozen = Rotation frozen
settings-diagnostics-reason-reconnected = Reconnected
settings-about-licenses-title = Open-Source Licenses
settings-about-licenses-description = View license terms for this project, upstream SlimeVR-Server notices, bundled fonts, and OpenVR SDK.
settings-about-licenses-show = View licenses
settings-about-licenses-group-project = This Project
settings-about-licenses-group-upstream = Upstream & Third-Party
settings-about-licenses-copy = Copy
settings-about-licenses-copied = Copied
settings-about-licenses-close = Close
settings-interface-appearance-fallback_font = Custom fallback fonts
settings-interface-appearance-fallback_font-description = Comma-separated font families appended after the primary UI font for missing glyphs. Leave empty for defaults.
settings-interface-appearance-fallback_font-placeholder = e.g. Sarasa Gothic SC, Segoe UI Emoji
linux_udev-banner-title = Linux USB / HID udev rules not detected
linux_udev-banner-description = SlimeNRF receivers and USB trackers may fail to open without udev permissions in /etc/udev/rules.d.
linux_udev-banner-show_steps = Install command
linux_udev-banner-hide_steps = Hide command
linux_udev-banner-dismiss = Dismiss
settings-section-prev = Previous settings section
settings-section-next = Next settings section
settings-pull_next-hint = Pull up to switch to { $section }
settings-pull_next-release = Release to switch to { $section }
settings-pull_prev-hint = Pull down to switch to { $section }
settings-scroll_prev-hint = Keep scrolling up to switch to { $section }
settings-scroll_next-hint = Keep scrolling down to switch to { $section }
android-notification-connected =
    { $count ->
        [one] 1 tracker connected
       *[other] { $count } trackers connected
    }
android-notification-idle = No trackers connected · running in background
android-notification-exit = Exit
android-notification-permission-title = Background notification permission
android-notification-permission-desc = Allow notifications so Android shows the connected tracker count and an Exit button while { -app-name } runs in the background.
android-notification-permission-status-granted = Allowed
android-notification-permission-status-default = Not allowed
android-notification-permission-status-denied = Blocked
android-notification-permission-request = Allow notifications
android-notification-permission-open_settings = Open app settings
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
tracker-firmware-fusion_rest-not_rest_detected = Moving
tracker-firmware-fusion_rest-unknown = Unknown
tracker-firmware-fusion_rest-unavailable = Unavailable
tracker-firmware-power-will_wom = Entering WOM
tracker-firmware-power-will_wom_forced = Entering WOM (Forced)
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
settings-continuous_calibration-bypass-label = Bypass adjustment
settings-continuous_calibration-bypass-description = Pause corrections to compare the adjusted and unadjusted poses. Saved corrections stay unchanged.
settings-continuous_calibration-status-badge-bypassed = Bypassed
settings-continuous_calibration-status-text-bypassed = You’re seeing the unadjusted pose. Saved corrections stay unchanged.
settings-continuous_calibration-tracker-bypassed = Bypassed
tracker-continuous_calibration-bypassed = Continuous Calibration bypassed

home-continuous_calibration_bypassed_banner = Continuous Calibration is bypassed — click to manage
tracker-firmware-fusion_backend-unknown = Fusion

game-offsets-title = Game offsets
game-offsets-tab-proportions = 1. Game proportions
game-offsets-tab-points = 2. Binding points
game-offsets-turn-on = Turn on
game-offsets-enable-layer = Enable layer
game-offsets-tip-leg = Adjust ankle height (usually negative) and ankle forward/back first; lower knees if the avatar thighs are longer.
game-offsets-tip-torso = Shortening the torso (often 80% to 90%) is usually the most effective first adjustment.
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
game-offsets-description = When on, changes take effect in game as you drag. Cancel or leave this page to restore saved values.
game-offsets-enabled = Use game offsets
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Edit game offsets
game-offsets-hip = Hip
game-offsets-chest = Chest
game-offsets-knee = Knees
game-offsets-elbow = Elbows
game-offsets-foot = Feet
game-offsets-link = Link both sides
game-offsets-up = Up / down
game-offsets-forward = Forward / back
game-offsets-knee-hint = Positive moves toward the hip. Both axes turn with the thigh.
game-offsets-elbow-hint = Positive moves toward the shoulder. Both axes turn with the upper arm.
game-offsets-foot-hint = Offsets adjust relative to the selected foot output position. Positive moves up or toward the toes.
game-offsets-torso-hint = Positive moves up or forward with the torso.
game-offsets-reset = Reset this point
game-offsets-reset-pair = Reset both sides
game-offsets-apply = Save offsets
game-offsets-original = Original
game-offsets-draft = Preview
game-offsets-live = Live
game-offsets-front = Front
game-offsets-side = Side
game-offsets-lift = Knee raised
game-offsets-example = Example pose
game-offsets-detail = Close-up
game-offsets-unrouted = No game output for this point
game-offsets-invalid = Enter a value between −{ $cm } and +{ $cm } cm.
game-offsets-failed = Could not apply offsets. Try again.
game-offsets-unavailable = Connect to the tracking server to edit offsets.
game-offsets-saved = Offsets saved. Turn them on to use them in game.
game-offsets-recalibrate = Position changed. Recalibrate full-body tracking in your game.
game-offsets-dirty = Unsaved changes
game-offsets-pick = Select a point on the skeleton or use the buttons above.
game-offsets-proportions-enabled = Game proportions
game-offsets-points-enabled = Binding point offsets
game-offsets-chain = Game skeleton
game-offsets-arm = Arm proportions
game-offsets-arm-length = Total arm length
game-offsets-elbow-shift = Elbow position
game-offsets-arm-hint = For VRChat’s Height mode. A positive elbow setting shortens the upper arm and lengthens the forearm equally. The wrist stays in place.
game-offsets-arm-saved = Saved: { $percent }%
game-offsets-arm-reset = Reset arm proportions
game-offsets-leg = Leg proportions
game-offsets-knee-shift = Knee height
game-offsets-hip-anchor = Hip output reference
game-offsets-hip-anchor-desc = 0% Between hip joints, 50% Pelvis, 100% Lower back. Above 50%, the tracker follows part of the lower back’s rotation.
game-offsets-hip-anchor-legs = Between hip joints
game-offsets-hip-anchor-pelvis = Pelvis
game-offsets-hip-anchor-waist = Lower back
game-offsets-hip-anchor-custom = Custom
game-offsets-hip-position = Hip reference position
game-offsets-chest-anchor = Chest output reference
game-offsets-chest-anchor-desc = Choose the chest tracker position, then adjust rotation separately.
game-offsets-chest-anchor-upper = Upper chest
game-offsets-chest-anchor-center = Center of chest
game-offsets-chest-anchor-lower = Lower chest
game-offsets-chest-rotation = Lower chest rotation weight
game-offsets-chest-rotation-desc = At 0%, rotation follows the upper chest. At 100%, it follows the lower chest.
game-offsets-ankle-mode = Ankle offset mode
game-offsets-ankle-mode-desc = Offsets follow the shin by default. In tracker-only mode they follow the foot without moving the knee or changing leg length.
game-offsets-ankle-mode-skeleton = Adjust game skeleton
game-offsets-ankle-mode-tracker = Move foot tracker only
game-offsets-ankle-height = Ankle height
game-offsets-ankle-shift = Ankle forward / back
game-offsets-leg-length = Total leg length
game-offsets-leg-hint = The torso compensates for leg length to keep standing eye height unchanged. Lowering knee height (−) matches avatars with longer thighs and shorter shins (raising + is the opposite), shifting the knee while planted and both knee and free foot when bent or lifted. Positive ankle offsets move up or forward.
game-offsets-torso = Torso proportions
game-offsets-torso-length = Torso length
game-offsets-chest-shift = Chest length
game-offsets-shoulder-width = Shoulder width
game-offsets-hip-width = Hip width
game-offsets-chest-shift-hint = Torso length scales the upper body independently of leg length, shifting the hip, knees, and ankles together without forcing knee bend. Positive chest length lengthens the chest and shortens the waist by the same amount.
game-offsets-torso-reset = Reset torso proportions
game-offsets-general = General proportions
game-offsets-avatar = This avatar’s proportions
game-offsets-avatar-save = Save for this avatar
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = No avatar recognized. Using general proportions.
game-offsets-clear-avatar = Clear recognition
game-offsets-clear-hint = Clearing keeps saved profiles and continues listening for avatar changes.
game-offsets-discarded = The avatar or profile changed. Unsaved edits were discarded.
game-offsets-edit-general = Edit general proportions
game-offsets-override-kept = After saving, this avatar will still use its own proportions.
game-offsets-profiles = Saved avatar profiles
game-offsets-empty-profiles = No avatar profiles saved.
game-offsets-copy = Copy proportions to draft
game-offsets-save-all = Save avatar and shared edits
game-offsets-shared-dirty = Unsaved changes for all avatars
game-offsets-modes = Last saved in VRChat
game-offsets-reread = Read again
game-offsets-modes-hint = Height scales the avatar by stature (User Real Height vs. Avatar Height changes vertical mapping). Only Lock Both uses chest position as well as rotation.
game-offsets-status-off = Off
game-offsets-status-active = Active
game-offsets-status-layers-off = Layers off
game-offsets-status-layer-muted = Layer off
game-offsets-status-disabled-hint = Changes appear in the preview only.
game-offsets-status-layers-off-hint = Both layers are off. Enable one to use it in game.
game-offsets-status-layer-muted-hint = This layer won’t affect game output.
game-offsets-status-no-route-hint = If the trackers don’t line up with your avatar’s joints, try adjusting the game offsets.
game-offsets-status-targets = Sending to { $targets }
game-offsets-scope-general = General
game-offsets-scope-general-for-avatar = General · { $id }
game-offsets-scope-avatar = Avatar · { $id }
game-offsets-scope-general-overridden = Editing general · { $id } keeps its own settings
game-offsets-vrc-workflow-hint = VRChat workflow: Enter FBT calibration (white tracker balls) first, adjust these sliders until the white balls match your avatar’s joints, then confirm calibration. Static standing shifts are absorbed by calibration, so the difference shows mainly when sitting, squatting, or kneeling. Adjusting after calibration shifts joints relative to the bound pose.
game-offsets-open_proportions = Body proportions
game-offsets-leave_title = Unsaved game offset changes
game-offsets-leave_desc = Leaving this view discards unsaved game offset edits. Save before switching?
game-offsets-leave_save = Save & switch
game-offsets-leave_discard = Discard & switch
game-offsets-shared = All avatars share layer switches and foot output position. Binding point offsets are shared by default.
game-offsets-avatar-points = Binding points for this avatar
game-offsets-avatar-points-desc = Save offsets for this avatar only. Turn off to restore shared offsets.
game-offsets-leg-reset = Reset leg proportions
game-offsets-leg-adjusted = { $side } knee adjusted
game-offsets-leg-fallback = Cannot place the { $side } knee. Using the original joint.
game-offsets-bend = Bent arms
game-offsets-reach = Reach
game-offsets-arm-missing = { $side } wrist not tracked. Using the original elbow.
game-offsets-arm-ambiguous = { $side } elbow direction unclear. Using the original elbow.
game-offsets-arm-gap = { $side } wrist is { $cm } cm outside the game arm’s reach. Elbow adjusted to the limit.
game-offsets-arm-adjusted = { $side } elbow adjusted

body-check-title = Check skeleton in VR
body-check-stop = Stop VR check
body-check-joint = Joint measurements
body-check-mount = Tracker position
body-check-controller = Measuring controller
body-check-knee = { $side } knee
body-check-ankle = { $side } ankle
body-check-elbow = { $side } elbow
body-check-wrist = { $side } wrist
body-check-hip = { $side } hip
body-check-tip = Contact point (cm)
body-check-axes = From the controller origin: +X right, +Y up, +Z back. Align the white dot with the contact point.
body-check-how = Close the dashboard. Place the white dot on your joint or tracker, then squeeze that controller’s trigger. Reopen the dashboard to see the measurement.
body-check-colors = Cyan lines show your skeleton. Amber dots are estimated tracker positions. Green dots are measured positions.
body-check-live = Live
body-check-mark = Last measurement
body-check-values = Probe { $probe } cm · Target { $target } cm · Difference { $delta } cm
body-check-save = Save tracker position
body-check-clear = Use estimated position
body-check-saved = Measured position in use
body-check-unavailable = Use the Windows or Linux package with the SteamVR driver enabled.
body-check-waiting = Waiting for the SteamVR overlay. Start SteamVR and connect the driver.
body-check-head = Waiting for a tracked headset. Resume tracking and check the SteamVR driver.
body-check-hand = Move the selected controller into view.
body-check-tracker = Connect a tracker, assign it to this segment and complete the reset.
body-check-busy = Finish calibration to resume the VR check.
body-check-error = Measurement failed. Check the selected tracker and try again.
body-check-physical = Physical skeleton (cyan)
body-check-game = Game skeleton (pink dashes)
body-check-bindings = Binding points (yellow squares)
body-check-length-help = Use the same controller and contact point. Mark both ends of a limb segment on the same side. For width, mark both shoulders or both hip joints. For torso length, mark the top of the upper chest and the bottom of the pelvis (Hip).
body-check-repeat-help = Measure each point at least 3 times to check consistency. Each point uses the last 5 readings. Measurements always use the physical skeleton.
body-check-single = Single reading
body-check-repeat = Repeated
body-check-stable = Stable
body-check-unstable = Inconsistent
body-check-stats = Fewest readings per point: { $count } · Widest spread: { $spread }
body-check-difference = Side difference: { $delta }
body-check-preview = Preview proportions in VR
body-check-preview-help = Pink shows the proposed skeleton over your current skeleton in cyan. Turn off the preview to restore the game skeleton and binding point settings.
body-check-marked = Marked: { $joints }
body-check-remeasure = Check both joint marks and measure again.
body-check-reset = Clear marks
body-check-confirm = Apply the proposed changes. Limb lengths apply to both sides.
body-check-apply = Apply proportions
body-check-applied = Body proportions updated.
body-check-active = VR check active
body-check-panel-tab = VR check
body-check-preview-tab = 3D preview
body-check-open-panel = Show panel
body-check-hide-panel = Hide panel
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
settings-about-build_number = Build
settings-about-updates-title = App updates
settings-about-updates-description = Check for new { -app-name } releases without interrupting tracking.
settings-about-updates-running = Running { $version }
settings-about-updates-channel = Subscribed channel
settings-about-updates-channel-stable = Stable
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Switch to { $version }
settings-about-updates-keep = Keep current version
settings-about-updates-switch_install = Switch and restart
settings-about-updates-switch_hint = You’ll stay subscribed to { $channel } either way.
settings-about-updates-switch_backup = Older versions may not read your settings. Before switching, { -app-name } backs up settings and profiles in channel-backups/.
settings-about-updates-channel-deferred = Channel switch will apply after the current update finishes.
settings-about-updates-auto_check = Check on startup
settings-about-updates-auto_check-description = Check for updates on startup and prompt when a new version is ready.
settings-about-updates-distribution = Installation type
settings-about-updates-distribution-windows_installed = Windows installer
settings-about-updates-distribution-standalone = Portable archive
settings-about-updates-distribution-standalone_mixed = Portable folder with user files
settings-about-updates-distribution-standalone_readonly = Non-writable portable location
settings-about-updates-distribution-managed = Package manager ({ $format })
settings-about-updates-managed-system = System
settings-about-updates-distribution-mobile = Mobile app package
settings-about-updates-distribution-development = Development build
settings-about-updates-distribution-unknown = Manual installation
settings-about-updates-check = Check for updates
settings-about-updates-checking = Checking for updates…
settings-about-updates-status-unavailable = Automatic update checks are not enabled in this build.
settings-about-updates-status-up_to_date = You are running the latest version on the { $channel } channel.
settings-about-updates-status-no_platform = Version { $version } is available on { $channel }, but has no package for this platform yet.
settings-about-updates-status-unpublished = { $channel } has no releases yet. You’re subscribed.
settings-about-updates-status-older = Running { $current }. { $channel } offers { $version }. Back up settings first. Older versions may not read them.
settings-about-updates-status-available = Version { $version } is available on the { $channel } channel.
settings-about-updates-status-downloading = Downloading { $version }…
settings-about-updates-status-ready = Version { $version } is verified and ready to install.
settings-about-updates-status-installing = Preparing to install { $version } and restart…
settings-about-updates-status-failed = Update failed: { $reason }
settings-about-updates-notes_title = Release notes
settings-about-updates-notes_empty = No release notes were included for this release.
settings-about-updates-download = Download update
settings-about-updates-cancel = Cancel download
settings-about-updates-retry = Retry
settings-about-updates-install_restart = Update and restart
settings-about-updates-open_download = Open release page
settings-about-updates-wait = Wait for next update
settings-about-updates-switch_download = Download to switch
settings-about-updates-android_older = Android may block this installation. Keep the app and wait for a compatible release.
settings-about-updates-portable_older = Extract the archive to a new folder.
settings-about-updates-manual_mixed = This folder contains extra files ({ $files }) outside the packaged archive. Download and extract { $version } into a new folder so your files are not overwritten.
settings-about-updates-manual_readonly = The app cannot update in this location. Download and extract { $version } to a writable location or update with administrator permissions.
settings-about-updates-manual_managed = Update through { $format }.
settings-about-updates-manual_unknown = Automatic replacement is disabled for unrecognized layouts. Download { $version } and extract it to a separate folder.
settings-about-updates-blocked = Finish active work before restarting to update: { $reason }
settings-about-updates-blocker-bvh = BVH recording in progress
settings-about-updates-blocker-motion = Motion recording in progress
settings-about-updates-blocker-calibration = Calibration in progress
settings-about-updates-blocker-firmware = Firmware update in progress
settings-about-updates-blocker-steamvr = Active SteamVR session
settings-about-updates-confirm_trackers-title = Restart to install { $version }?
settings-about-updates-confirm_trackers-body = { $count ->
    [one] 1 tracker is currently connected. Updating will pause tracking and restart { -app-name }.
   *[other] { $count } trackers are currently connected. Updating will pause tracking and restart { -app-name }.
}
settings-about-updates-confirm_trackers-confirm = Update and restart
settings-about-updates-confirm_trackers-cancel = Keep tracking
settings-about-updates-previous_error-title = Previous update did not finish
settings-about-updates-previous_error-dismiss = Dismiss
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = { $received } downloaded
settings-about-updates-package_status = Shell { $shellVersion } (build { $shellBuild }) · Package { $packageVersion } (build { $packageBuild })
settings-about-updates-fast_ota_badge = Quick update
settings-about-updates-fast_ota_notice = Lightweight package update. Applies on a quick restart without running an installer.
settings-about-updates-package_next_launch = Ready — applies on next launch.
settings-about-updates-package_ready_notice = This update is downloaded and will apply automatically on the next launch.
settings-about-updates-staged_package_notice = Package { $version } from { $channel } is already downloaded and will activate on the next launch.
settings-about-updates-extensions_staged = { $count ->
    [one] 1 extension update is staged and will apply on next launch.
   *[other] { $count } extension updates are staged and will apply on next launch.
}
app_update-title = Software update
app_update-ready-title = Update ready
app_update-target_version = Target version { $version }
app_update-download_size = Download size { $size }
app_update-later = Later
app_update-downloading-heading = Downloading update…
app_update-downloading-continue_running = { -app-name } keeps running while downloading and verifying.
app_update-download_background = Download in background
app_update-ready-question = Restart now to install the new version?
app_update-ready-later_hint = If you wait, the downloaded update stays ready to install anytime.
app_update-ready-not_now = Not now
app_update-restart_later = Restart later
app_update-ready-restart_now = Restart and install
app_update-steamvr_deferred_notice = SteamVR is running. { -app-name } will update and restart now; if the OpenVR driver changed, it will finish updating after SteamVR closes.
topbar-update-available = Update { $version }
topbar-announcements = Announcements
topbar-announcements-unread = Announcements ({ $count } unread)
announcements-title = Announcements
announcements-unread_badge = { $count } unread
announcements-mark_all_read = Mark all as read
announcements-refresh = Refresh
announcements-close = Close
announcements-unread_section = Unread ({ $count })
announcements-read_section = Read ({ $count })
announcements-collapse = Collapse
announcements-expand = Expand
announcements-mark_read = Mark as read
announcements-read_badge = Read
announcements-new_badge = New
announcements-back = Back
announcements-empty = No announcements yet.
announcements-loading = Loading announcements…
announcements-error = Could not refresh announcements: { $error }
announcements-retry = Retry
announcements-category-event = Event
announcements-category-notice = Notice
announcements-category-update = Update
announcements-category-maintenance = Maintenance
announcements-action_error = Could not update announcement status: { $error }

settings-sidebar-plugins = Plugins
settings-plugins-panels_description = Settings panels contributed by active plugins.
settings-plugins-panel_error = Plugin panel failed to render: { $error }
settings-plugins-panel_retry = Retry
settings-plugins-page_unavailable = This plugin page is unavailable.
settings-plugins-page_back = Back to Home
settings-plugins-enabled = Enabled
settings-plugins-runtime-title = Loaded NSH extensions
settings-plugins-runtime-empty = No NSH extensions are loaded in this session.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Refresh
settings-plugins-state-running = Running
settings-plugins-state-trial = Trial
settings-plugins-state-incompatible = Incompatible
settings-plugins-state-failed = Failed
settings-plugins-state-unknown = Unknown
settings-plugins-state-disabled = Disabled
settings-plugins-state-paused = Paused
settings-plugins-requires-extension = Paused — requires { $id } to be enabled.
settings-plugins-state-pending = Starts on next launch
settings-plugins-runtime-restart_hint = Installing, updating, enabling, disabling, or uninstalling an extension takes effect after { -app-name } restarts.
settings-plugins-runtime-restart = Restart now
settings-plugins-uninstall = Uninstall
settings-plugins-uninstall-cancel = Cancel
settings-plugins-uninstall-confirm = Uninstall { $id }? Its files are removed from this device.
settings-plugins-install-title = Install extension
settings-plugins-install-description = Drop a signed extension package here, or choose a file. An extension can do anything { -app-name } can, so install only what a signer you trust signed. It activates immediately after you confirm.
settings-plugins-install-drop_hint = Drop an extension package (.nshpkg) here
settings-plugins-install-choose = Choose package…
settings-plugins-install-filter = NSH extension package (.nshpkg)
settings-plugins-install-confirm = Install { $name }?
settings-plugins-install-confirm_detail = { $id }, version { $version } (build { $build }). Signed under { $signer }. It activates immediately after you confirm.
settings-plugins-install = Install
settings-plugins-runtime-dev_restart_hint = Restart { -app-name } manually to apply extension changes.
settings-plugins-restart-blocked_update = Wait for the app update to finish before restarting.
settings-plugins-state-uninstalling = Removing on restart
settings-plugins-state-disabling = Disabling on restart
settings-plugins-state-updating = Updates on restart
settings-plugins-install-too_large = The selected file exceeds the { $maxMb } MiB package size limit.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Device management is currently in beta while receiver controls, sensor calibration, and firmware updates are still being refined. Check device status before flashing, resetting, or unpairing.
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
devices-unsupported = Device doesn't support this action
devices-blocked = Blocked by policy
devices-error-busy = The device is busy. Try again when the current task finishes.
devices-error-invalid = Check the values you entered and try again.
devices-error-rejected = The device rejected the request.
devices-error-connection = Couldn't communicate with the device. Check the connection and try again.
devices-error-cooldown = Wait { $seconds } s before retrying the wireless firmware update.
devices-error-offline = The device is offline. Reconnect it and try again.
devices-error-changed = The device or connection changed. Refresh the list and select the device again.
devices-error-timeout = The device didn't respond in time. Try again.
devices-error-action = Couldn't complete the device action.

devices-online-count = Trackers online: { $count }
devices-identify = Identify
devices-identify-all = Identify all ({ $count } online)
devices-sleep-all = Sleep all · WoM ({ $count } online)
devices-reboot = Restart
devices-reboot-warning = Tracking will pause while receiver { $serial } restarts.
devices-update-mode = Enter update mode
devices-update-mode-warning = Receiver { $serial } will stop receiving tracker data until it leaves firmware update mode.
devices-relay-diagnostics = Request relay diagnostics
devices-clear-all = Clear all pairings
devices-clear-all-warning = Receiver { $serial } will forget all paired trackers. You'll need to pair them again.
devices-command-sent = Command sent: { $action }

devices-pair = Pair trackers
devices-pair-physical = Use the button on the receiver to start pairing.
devices-pair-clear-only = For this receiver, the app can only clear existing pairings. Use the receiver to pair new trackers.
devices-pair-unavailable = Pairing isn't available on this receiver.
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
devices-channel-local = Change only the receiver's channel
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
devices-tracker-write-only-settings = Advanced tracker commands
devices-sleep = Sleep (Wake on Motion)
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
devices-tracker-factory-warning = This will erase the settings and calibration data on { $name }. You'll need to set it up again.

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
devices-cal-desktop = Use the desktop app's USB console for these calibrations.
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
devices-cal-storage-warning = Calibration applied, but the tracker couldn't save it.
devices-cal-save-failed = The tracker couldn't save the calibration.
devices-cal-rejected = Tracker declined the calibration request.
devices-cal-failed = Calibration failed.
devices-cal-uncertain = Couldn't confirm the calibration result.
devices-cal-request-failed = Couldn't send the request. Check the tracker connection and try again.
devices-cal-poll-error = Couldn't read the latest calibration progress.
devices-cal-stop-error = Couldn't stop monitoring calibration.
devices-cal-stop = Stop monitoring
devices-cal-stop-batch = Stop monitoring and skip the rest
devices-cal-stopped = Monitoring stopped. The tracker may still be calibrating.
devices-cal-dismiss = Dismiss

devices-cal-start = Start calibration
devices-cal-zro = Gyro zero-rate offset (ZRO)
devices-cal-still = Place the tracker on a stable surface before starting. Keep it still until calibration finishes.
devices-cal-accel = Accelerometer calibration (18 poses)
devices-cal-accel-guide = Hold the tracker still in 18 different orientations, in any order. For example, use the 6 faces and 12 edges. Wait for each pose to register before moving.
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

devices-cal-switch-note = If the tracker doesn't report a setting, the switch shows your last choice. You can still select "Turn off" when the current state is unknown.
devices-cal-send-off = Turn off
devices-cal-mag = Magnetometer calibration
devices-cal-mag-toggle = Use magnetometer
devices-cal-mag-auto = Calibrate magnetometer automatically
devices-cal-mag-guide = Move away from magnets and metal objects. Start calibration, then slowly turn the tracker in all directions until calibration finishes.
devices-cal-mag-clear = Clear magnetometer calibration
devices-cal-clear-confirm = Clear calibration
devices-cal-clear-warning = This removes the tracker's magnetometer calibration. You'll need to calibrate the magnetometer again.

devices-cal-tcal = Temperature calibration (T-Cal)
devices-cal-compensation = Compensate for temperature changes
devices-cal-auto-sampling = Collect temperature samples automatically
devices-cal-on-boot = Calibrate temperature on startup
devices-cal-heat = Heated T-Cal
devices-cal-heat-confirm = Start heated T-Cal
devices-cal-heat-warning = This experimental calibration heats the tracker. Take it off and leave it still on a stable surface. A wider temperature range doesn't guarantee better accuracy.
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
devices-cal-curve-export-error = Couldn't save the SVG file. Choose another location and try again.

devices-cal-battery = Battery calibration
devices-cal-reset = Reset calibration
devices-cal-reset-confirm = Reset selected calibrations
devices-cal-reset-warning = This clears the following calibration data on the tracker: { $scopes }. You can't undo this.
devices-cal-confirm-target = { $name }: { $action }?
devices-cal-cancel = Cancel

## Firmware updates
devices-tab-firmware = Firmware update
devices-fw-refresh-error = Couldn't refresh the device list or update queue. Try refreshing again.
devices-fw-wired-only = This receiver requires a USB connection for firmware updates. Use OpenDFU.
devices-fw-desktop = Use the desktop app to update firmware over USB.
devices-fw-empty-queue = No updates in the queue.
devices-fw-files = Firmware files
devices-fw-cancel = Cancel
devices-fw-cancelled = Cancelled
devices-fw-activation = Firmware activation hasn't been confirmed. Check the version after the device restarts.
devices-fw-reconcile = Check activation again
devices-fw-reconcile-offline = Receiver is still restarting or disconnected. Wait a moment and check again.
devices-fw-reconcile-same-build = Receiver is online running { $version }, which matches the previous build. If you reinstalled the same firmware, the update is already complete.
devices-fw-reconcile-same-build-generic = Receiver is online running the same firmware build as before. If you reinstalled the same firmware, the update is already complete.
devices-fw-reconcile-unconfirmed = Activation still couldn't be confirmed. Check the receiver's firmware version below or try again.
devices-fw-reconcile-dismiss = Mark as checked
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
devices-fw-usb-guide = Connect the device by USB. For UF2, enter firmware update mode (DFU) and wait for the drive to appear.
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
devices-fw-usb-unconfirmed = The device didn't confirm the operation. Check its status before trying again.
devices-fw-usb-opendfu = For OpenDFU, put the receiver in DFU mode. Choose the .hex file for the correct board and USB port.
devices-fw-usb-hex = Choose .hex file…
devices-fw-usb-tool = Open serial tool
devices-fw-esp-serial = ESP over serial

devices-fw-batch-preparing = Preparing update
devices-fw-batch-writing = Writing firmware
devices-fw-batch-restarting = Activating firmware
devices-fw-batch-complete = Batch complete
devices-fw-batch-stopped = Batch stopped
devices-fw-batch-stop = Stop batch
devices-fw-batch-safety = Keep each device connected while writing. Stop the batch before connecting any device you don't want to update.

devices-fw-review-title = Review firmware updates
devices-fw-source-local = Local file
devices-fw-source-release = Release
devices-fw-source-ci = CI build
devices-fw-boot-warning = This replaces the bootloader. The wrong file or a power loss during the update can prevent the device from starting.
devices-fw-batch-warning = This writes the selected firmware to this device, then automatically to each newly connected UF2 device with the same board ID. Stop the batch or leave this tab to end automatic updates.
devices-fw-esp-warning = Check that the .bin file matches the ESP board. Keep the device powered and connected until the update finishes.
devices-fw-batch-confirm = Start batch update
devices-fw-confirm = Queue updates

devices-fw-prepare-error = Couldn't prepare the firmware update.
devices-fw-direct = Connect the tracker directly to the receiver without a relay, then try again.
devices-fw-cooldown = The previous transfer was stopped. Wait a moment before trying again.
devices-fw-network-error = Couldn't reach the firmware source. Check your network connection and try again.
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
devices-cal-write-only-note = The tracker doesn't report these settings. Select Turn on or Turn off to send the command.
devices-cal-write-only = The tracker doesn't report these settings. Highlighted buttons show the last commands sent.
devices-cal-3d-poses = { $covered } / 18 poses
devices-cal-3d-patches = { $percent }% · { $covered } / { $total } patches
devices-cal-3d-turns = { $turns } / { $target } turns
devices-cal-3d-rate = { $rate } °/s
devices-cal-3d-accel-legend = Green: covered · Cyan: holding steady · Gray: pending
devices-cal-3d-mag-legend = Green: covered · Cyan: live direction and trail · Gray: remaining
devices-cal-3d-gyro-legend = X: red · Y: green · Z: blue. When you start turning, the 3D axis aligns with your rotation.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will enter Wake-on-Motion sleep and resume tracking when moved.
devices-sleep-all-warning = { $count } trackers will enter Wake-on-Motion sleep and resume tracking when moved.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = { $online } online · { $selected } selected
devices-fw-select-all = Select all online
devices-fw-clear-selection = Clear selection
devices-fw-reading = Reading firmware info…
devices-fw-unavailable = Firmware info unavailable
devices-fw-offline = Sleeping / offline
devices-fw-matched-label = Matched
devices-fw-sleeping =
    { $count ->
        [one] One tracker is asleep. Wake it for automatic detection and wireless updates.
       *[other] { $count } trackers are asleep. Wake them for automatic detection and wireless updates.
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
devices-fw-usb-empty = Connect a USB device in UF2 or OpenDFU mode.
devices-fw-usb-dfu-section = Restart connected devices in DFU mode
devices-fw-esb-ota = ESB OTA
devices-fw-wifi-ota = Wi-Fi OTA
devices-fw-uf2 = UF2
devices-fw-sha256 = SHA-256: { $hash }
devices-dev-hid-show-hex = Show raw hex
devices-dev-hid-copy-packet = Copy packet #{ $seq }
devices-dev-hid-copy-visible = Copy visible packets
devices-dev-hid-copied = Copied
devices-dev-hid-copy-error = Couldn't copy to the clipboard.
devices-dev-raw-datacollect-hint = Connected receivers: { $serials }. Their current firmware exposes neither the HID 0xFF00 nor Raw CDC capture interface. Flash receiver firmware built with CONFIG_DATA_COLLECT enabled, then refresh.
devices-dev-vqf-frame-a = Frame A
devices-dev-vqf-frame-b = Frame B
devices-dev-vqf-on = On
devices-dev-vqf-off = Off
devices-tab-active = { $label } · Active
devices-dismiss = Dismiss
devices-row-more = More actions for { $name }
devices-pair-slots = Paired slots: { $used } / { $max }
devices-channel-invalid-range = Enter a whole number from { $min } to { $max }.
devices-channel-invalid-excluded = Channel { $channel } is excluded by the receiver.
devices-channel-filled = Filled channel { $channel }. Click Apply channel to switch.
devices-channel-clear-warning = This clears the pinned channel setting and returns to automatic or default channel selection. Trackers may briefly reconnect.
devices-fw-select-first = Select at least one device on the left to download and match firmware.
devices-fw-clear-finished = Clear finished
devices-fw-active-title = Active firmware updates
devices-fw-group-trackers =
    { $count ->
        [one] 1 tracker
       *[other] { $count } trackers
    }
devices-cal-batch-select-all = Select all
devices-cal-batch-clear = Clear
devices-cal-batch-progress = Batch { $current } of { $total }
devices-cal-manual-section = Manual sensitivity offsets
devices-cal-mag-disabled-hint = Magnetometer is currently turned off. Turn it on before calibrating.
devices-cal-3d-idle = Not started · Click Start calibration to record progress
devices-cal-3d-recording = Recording progress
devices-cal-3d-done = Coverage target reached
devices-cal-phase-identify = Identifying tracker…
devices-cal-phase-wait-still = Keep the tracker still…
devices-cal-phase-retrim = Running sensor retrim…
devices-cal-phase-collect = Collecting calibration samples…
devices-cal-phase-wait-pose = Place tracker in pose { $pose } of 18 and hold still
devices-cal-phase-capture-pose = Recording pose { $pose } of 18…
devices-cal-phase-pose-done = Recorded { $count } of 18 poses
devices-cal-phase-retry = Retrying calibration step…
devices-cal-phase-wait-rotation = Start rotating around the selected axis
devices-cal-phase-record-rotation = Recording rotation…
devices-cal-phase-fit = Computing calibration…
devices-cal-phase-freeze = Locking calibration model…
devices-cal-phase-validate = Validating calibration…
devices-cal-phase-probation = Checking stability…
devices-cal-phase-apply-pending = Applying calibration…
devices-cal-phase-confirm = Confirming calibration…
devices-cal-phase-storage = Saving calibration to flash…
devices-cal-phase-coverage = Measuring magnetic coverage…
devices-dev-hid-paused = Paused
devices-dev-hid-clear = Clear list
devices-dev-hid-reset-filters = Reset filters
devices-dev-hid-cat-pose = Pose
devices-dev-hid-cat-info = Info
devices-dev-hid-cat-status = Status
devices-dev-hid-cat-registration = Registration
devices-dev-hid-cat-command = Command
devices-dev-hid-cat-commandAck = Command ACK
devices-dev-hid-cat-trackerEvent = Tracker event
devices-dev-hid-cat-firmwareInfo = Firmware info
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Console
devices-dev-hid-cat-other = Other
devices-dev-raw-recording = Capturing
devices-dev-raw-copy-path = Copy path
devices-dev-raw-slot-paired = Slot #{ $slot } · { $name }
devices-dev-vqf-unsaved = Unapplied changes
devices-dev-vqf-discard = Discard changes
devices-dev-vqf-yaml-dirty-hint = Apply or discard pending changes before importing or exporting YAML.
devices-dev-vqf-legend-lines = Lines:
devices-dev-vqf-legend-bands = Regions:
devices-pair-full = All { $max } slots are in use. Clear all pairings on this receiver to free slots.
devices-pair-identify-hint = Stop pairing to identify the new trackers.
devices-channel-use-current = Show reported channel
devices-cal-retry = Retry
devices-cal-mag-unconfirmed = The tracker didn’t confirm the magnetometer change. Check the switch and try again.
devices-fw-receiver-selected = Receiver selected
devices-dev-raw-slot-offline = Slot #{ $slot } · { $name } (offline)
devices-dev-raw-disconnected = { $serial } disconnected
devices-dev-raw-manual-slot = Manual slot
devices-dev-vqf-replace = Loading another recording will discard your unapplied VQF settings.
devices-dev-vqf-discard-load = Discard & Load
devices-fw-cancel-batch = Cancel batch
devices-pair-target-reached = Target reached. Select “Stop pairing” to finish.
devices-wifi-forget-warning = Forgetting this Wi-Fi device removes all its sensors and deletes their saved body assignments, mounting orientations, and names.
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

settings-plugins-device_action-unknown_actor = An extension
settings-plugins-device_action-confirm_title = Allow { $action }?
settings-plugins-device_action-confirm_description = { $actor } wants to execute "{ $action }" on { $target }.
settings-plugins-device_action-confirm_allow = Allow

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
devices-fw-wired-online-devices = USB-connected devices (restart into DFU)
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
