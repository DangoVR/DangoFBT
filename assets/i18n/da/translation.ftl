# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Tilslutter til serveren
websocket-connection_lost = Forbindelse mistet til serveren. Forsøger at oprette forbindelse igen...
websocket-connection_lost-desc = Det ser ud til, at { -app-name }-serveren er gået ned. Tjek logfilerne, og genstart programmet.
startup-port-in-use = Trackerporten er i brug
startup-port-busy = Luk den app, der bruger porten, og prøv igen.
startup-slimevr-running = SlimeVR Server bruger denne port. Hvis du lukker programmet, afbrydes sporingen i SlimeVR.
startup-close-slimevr = Luk SlimeVR Server og prøv igen
startup-closing-slimevr = Lukker SlimeVR Server…
startup-close-slimevr-failed = Kunne ikke lukke SlimeVR Server. Luk programmet manuelt, og prøv igen.
websocket-timedout = Kunne ikke oprette forbindelse til serveren
websocket-timedout-desc = Det ser ud til, at { -app-name }-serveren er gået ned eller fik timeout. Tjek logfilerne, og genstart programmet.
websocket-report-question = Hjælp os med at rette dette ved at sende en fejlrapport.
websocket-report-send = Send rapport
websocket-report-sent = Rapport sendt. Tak!
websocket-error-close = Afslut { -app-name }
websocket-error-logs = Åbn logmappen

## Update notification
version_update-title = Ny version tilgængelig: { $version }
version_update-description = Hvis du klikker på "{ version_update-update }", downloades installationsprogrammet til { -app-name } for dig.
version_update-update = Opdater
version_update-close = Luk

## Tips
tips-find_tracker = Ikke sikker på, hvilken tracker er hvilken? Ryst trackeren, og den vil fremhæve det tilsvarende element.
tips-do_not_move_heels = Sørg for, at dine hæle ikke bevæger sig under optagelsen!
tips-file_select = Træk og slip filer for at bruge, eller <u>gennemse</u>.
tips-failed_webgl = Kunne ikke initialisere WebGL.

## Units
unit-meter = Meter
unit-foot = Fod
unit-inch = Tomme
unit-cm = cm

## Dropdown
dropdown_select-all = Vælg alle
dropdown_unselect-all = Fravælg alle

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Vis adgangskode
input-password-hide = Skjul adgangskode

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Ryd fil
file_input-clear_folder = Ryd mappe

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Åbn dokumentation
titlebar-search = Søg
titlebar-settings = Åbn indstillinger
titlebar-update = Download opdatering
titlebar-minimize = Minimer
titlebar-maximize = Maksimer
titlebar-close = Tæt
titlebar-profiles = Profiler
titlebar-profiles-tooltip = Skift indstillings- og brugerprofiler
titlebar-profiles-settings = Indstillinger
titlebar-profiles-user = Bruger
titlebar-profiles-manage = Administrer profiler

## Body parts
body_part-NONE = Ikke tildelt
body_part-HEAD = Hoved
body_part-NECK = Nakke
body_part-RIGHT_SHOULDER = Højre skulder
body_part-RIGHT_UPPER_ARM = Højre overarm
body_part-RIGHT_LOWER_ARM = Højre underarm
body_part-RIGHT_HAND = Højre hånd
body_part-RIGHT_UPPER_LEG = Højre lår
body_part-RIGHT_LOWER_LEG = Højre ankel
body_part-RIGHT_FOOT = Højre fod
body_part-UPPER_CHEST = Øvre bryst
body_part-LOWER_CHEST = Nedre bryst
body_part-UPPER_WAIST = Øvre talje
body_part-LOWER_WAIST = Nedre talje
body_part-HIP = Hofte
body_part-LEFT_SHOULDER = Venstre skulder
body_part-LEFT_UPPER_ARM = Venstre overarm
body_part-LEFT_LOWER_ARM = Venstre underarm
body_part-LEFT_HAND = Venstre hånd
body_part-LEFT_UPPER_LEG = Venstre lår
body_part-LEFT_LOWER_LEG = Venstre ankel
body_part-LEFT_FOOT = Venstre fod
body_part-LEFT_THUMB_METACARPAL = Venstre tommelfinger metakarpal
body_part-LEFT_THUMB_PROXIMAL = Venstre tommelfinger proksimal
body_part-LEFT_THUMB_DISTAL = Venstre tommelfinger distal
body_part-LEFT_INDEX_PROXIMAL = Venstre pegefinger proksimal
body_part-LEFT_INDEX_INTERMEDIATE = Venstre pegefinger intermediær
body_part-LEFT_INDEX_DISTAL = Venstre pegefinger distal
body_part-LEFT_MIDDLE_PROXIMAL = Venstre langfinger proksimal
body_part-LEFT_MIDDLE_INTERMEDIATE = Venstre langfinger intermediær
body_part-LEFT_MIDDLE_DISTAL = Venstre langfinger distal
body_part-LEFT_RING_PROXIMAL = Venstre ringfinger proksimal
body_part-LEFT_RING_INTERMEDIATE = Venstre ringfinger intermediær
body_part-LEFT_RING_DISTAL = Venstre ringfinger distal
body_part-LEFT_LITTLE_PROXIMAL = Venstre lillefinger proksimal
body_part-LEFT_LITTLE_INTERMEDIATE = Venstre lillefinger intermediær
body_part-LEFT_LITTLE_DISTAL = Venstre lillefinger distal
body_part-RIGHT_THUMB_METACARPAL = Højre tommelfinger metakarpal
body_part-RIGHT_THUMB_PROXIMAL = Højre tommelfinger proksimal
body_part-RIGHT_THUMB_DISTAL = Højre tommelfinger distal
body_part-RIGHT_INDEX_PROXIMAL = Højre pegefinger proksimal
body_part-RIGHT_INDEX_INTERMEDIATE = Højre pegefinger intermediær
body_part-RIGHT_INDEX_DISTAL = Højre pegefinger distal
body_part-RIGHT_MIDDLE_PROXIMAL = Højre langfinger proksimal
body_part-RIGHT_MIDDLE_INTERMEDIATE = Højre langfinger intermediær
body_part-RIGHT_MIDDLE_DISTAL = Højre langfinger distal
body_part-RIGHT_RING_PROXIMAL = Højre ringfinger proksimal
body_part-RIGHT_RING_INTERMEDIATE = Højre ringfinger intermediær
body_part-RIGHT_RING_DISTAL = Højre ringfinger distal
body_part-RIGHT_LITTLE_PROXIMAL = Højre lillefinger proksimal
body_part-RIGHT_LITTLE_INTERMEDIATE = Højre lillefinger intermediær
body_part-RIGHT_LITTLE_DISTAL = Højre lillefinger distal
body_part-LEFT_BIG_TOE = Venstre storetå
body_part-LEFT_INDEX_TOE = Venstre anden tå
body_part-LEFT_MIDDLE_TOE = Venstre midterste tå
body_part-LEFT_RING_TOE = Venstre fjerde tå
body_part-LEFT_LITTLE_TOE = Venstre lilletå
body_part-RIGHT_TOES = Højre tæer
body_part-RIGHT_BIG_TOE = Højre storetå
body_part-RIGHT_INDEX_TOE = Højre anden tå
body_part-RIGHT_MIDDLE_TOE = Højre midterste tå
body_part-RIGHT_RING_TOE = Højre fjerde tå
body_part-RIGHT_LITTLE_TOE = Højre lilletå

## Proportions
skeleton_bone-NONE = Ingen
skeleton_bone-NECK = Hals længde
skeleton_bone-NECK-desc = Dette er afstanden fra midten af dit hoved til bunden af din hals.
    For at justere den skal du bevæge hovedet op og ned, som om du nikker, eller vippe hovedet
    til venstre og højre og ændre værdien, indtil enhver bevægelse i andre trackere er ubetydelig.
skeleton_bone-torso_group = Overkropslængde
skeleton_bone-torso_group-desc = Dette er afstanden fra bunden af din hals til dine hofter.
    For at justere den skal du stå oprejst og ændre værdien, indtil dine virtuelle hofter
    flugter med dine rigtige hofter.
skeleton_bone-UPPER_CHEST = Øvre brystlængde
skeleton_bone-UPPER_CHEST-desc = Dette er afstanden fra bunden af din hals til midten af dit bryst.
    For at justere den skal du først indstille "{ skeleton_bone-torso_group }" korrekt og derefter ændre den i forskellige stillinger
    (siddende, foroverbøjet, liggende osv.), indtil din virtuelle rygsøjle passer med din rigtige.
skeleton_bone-LOWER_CHEST = Nedre brystlængde
skeleton_bone-LOWER_CHEST-desc = Dette er afstanden fra midten af dit bryst til midten af din rygsøjle.
    For at justere den skal du først indstille "{ skeleton_bone-torso_group }" korrekt og derefter ændre den i forskellige stillinger
    (siddende, foroverbøjet, liggende osv.), indtil din virtuelle rygsøjle passer med din rigtige.
skeleton_bone-UPPER_WAIST = Øvre taljelængde
skeleton_bone-UPPER_WAIST-desc = Dette er afstanden fra midten af din rygsøjle til lidt over din navle.
    For at justere den skal du først indstille "{ skeleton_bone-torso_group }" korrekt og derefter ændre den i forskellige stillinger
    (siddende, foroverbøjet, liggende osv.), indtil din virtuelle rygsøjle passer med din rigtige.
skeleton_bone-LOWER_WAIST = Nedre taljelængde
skeleton_bone-LOWER_WAIST-desc = Dette er afstanden fra lidt over din navle til lidt under den.
    For at justere den skal du først indstille "{ skeleton_bone-torso_group }" korrekt og derefter ændre den i forskellige stillinger
    (siddende, foroverbøjet, liggende osv.), indtil din virtuelle rygsøjle passer med din rigtige.
skeleton_bone-HIP = Hoftelængde
skeleton_bone-HIP-desc = Dette er afstanden fra lidt under din navle til dine hofter.
    For at justere den skal du først indstille "{ skeleton_bone-torso_group }" korrekt og derefter ændre den i forskellige stillinger
    (siddende, foroverbøjet, liggende osv.), indtil din virtuelle rygsøjle passer med din rigtige.
skeleton_bone-HIPS_WIDTH = Hoftebredde
skeleton_bone-HIPS_WIDTH-desc = Dette er afstanden mellem toppen af dine ben.
    For at justere den skal du udføre en fuld nulstilling med strakte ben og ændre værdien,
    indtil dine virtuelle ben flugter vandret med dine rigtige ben.
skeleton_bone-leg_group = Benlængde
skeleton_bone-leg_group-desc = Dette er afstanden fra dine hofter til dine fødder.
    For at justere den skal du først indstille "{ skeleton_bone-torso_group }" korrekt og derefter ændre værdien,
    indtil dine virtuelle fødder er i samme højde som dine rigtige fødder.
skeleton_bone-UPPER_LEG = Øvre benlængde
skeleton_bone-UPPER_LEG-desc = Dette er afstanden fra dine hofter til dine knæ.
    For at justere den skal du først indstille "{ skeleton_bone-leg_group }" korrekt og derefter ændre værdien,
    indtil dine virtuelle knæ er i samme højde som dine rigtige knæ.
skeleton_bone-LOWER_LEG = Underbenslængde
skeleton_bone-LOWER_LEG-desc = Dette er afstanden fra dine knæ til dine ankler.
    For at justere den skal du først indstille "{ skeleton_bone-leg_group }" korrekt og derefter ændre værdien,
    indtil dine virtuelle knæ er i samme højde som dine rigtige knæ.
skeleton_bone-FOOT_DISTANCE = Ankelhøjde
skeleton_bone-FOOT_DISTANCE-desc = Den lodrette afstand fra dit ankelled til gulvet.
skeleton_bone-FOOT_LENGTH = Fodlængde
skeleton_bone-FOOT_LENGTH-desc = Dette er afstanden fra dine ankler til dine tæer.
    For at justere den skal du stå på tæer og ændre værdien, indtil dine virtuelle fødder bliver på plads.
skeleton_bone-FOOT_SHIFT = Fodskift
skeleton_bone-FOOT_SHIFT-desc = Denne værdi er den vandrette afstand fra dit knæ til din ankel.
    Den flytter ankerpunktet for dine fødder for at tage højde for forskellige avatarskeletter.
    For at justere den skal du vippe en fod nedad efter kalibrering i spillet. Hvis dit ben bevæger sig nedad,
    skal du øge værdien; hvis dit ben bevæger sig opad, skal du mindske den. Husk at kalibrere igen efter ændring.
skeleton_bone-SHOULDERS_DISTANCE = Skulder Afstand
skeleton_bone-SHOULDERS_DISTANCE-desc = Dette er den lodrette afstand fra bunden af din hals til dine skuldre.
    For at justere den skal du sætte "{ skeleton_bone-UPPER_ARM }" til 0 og ændre værdien,
    indtil dine virtuelle albue-trackere flugter lodret med dine rigtige skuldre.
skeleton_bone-SHOULDERS_WIDTH = Skulder Bredde
skeleton_bone-SHOULDERS_WIDTH-desc = Dette er den vandrette afstand mellem dine skuldre.
    For at justere den skal du sætte "{ skeleton_bone-UPPER_ARM }" til 0 og ændre værdien,
    indtil dine virtuelle albue-trackere flugter vandret med dine rigtige skuldre.
skeleton_bone-arm_group = Armlængde
skeleton_bone-arm_group-desc = Dette er afstanden fra dine skuldre til dine håndled.
    For at justere den skal du først indstille "{ skeleton_bone-SHOULDERS_DISTANCE }" korrekt, sætte "{ skeleton_bone-HAND }"
    til 0 og derefter ændre værdien, indtil dine hånd-trackere flugter med dine håndled.
skeleton_bone-UPPER_ARM = Overarmslængde
skeleton_bone-UPPER_ARM-desc = Dette er afstanden fra dine skuldre til dine albuer.
    For at justere den skal du først indstille "{ skeleton_bone-arm_group }" korrekt og derefter ændre værdien,
    indtil dine albue-trackere flugter med dine rigtige albuer.
skeleton_bone-LOWER_ARM = Nedre armlængde
skeleton_bone-LOWER_ARM-desc = Dette er afstanden fra dine albuer til dine håndled.
    For at justere den skal du først indstille "{ skeleton_bone-arm_group }" korrekt og derefter ændre værdien,
    indtil dine albue-trackere flugter med dine rigtige albuer.
skeleton_bone-HAND = Håndlængde
skeleton_bone-HAND-desc = Dette er afstanden fra dine håndled til dine knoer.
    For at justere den skal du først indstille "{ skeleton_bone-arm_group }" korrekt og derefter ændre værdien,
    indtil dine hånd-trackere flugter lodret med dine knoer.

## Tracker reset buttons
reset-reset_all = Nulstil alle proportioner
reset-reset_all_warning-reset = Nulstil proportioner
reset-reset_all_warning-cancel = Annuller
reset-full = Fuld nulstilling
reset-mounting = Nulstil Montage
reset-mounting-feet = Fodkalibrering
reset-mounting-toes = Tåkalibrering
reset-mounting-fingers = Fingerkalibrering
reset-yaw = Yaw Nulstil
reset-error-mounting-need_full_reset = Kræver fuld nulstilling før monteringskalibrering
reset-error-yaw-need_full_reset = Kræver fuld nulstilling før yaw-nulstilling
reset-error-need_positional_head = Skridtmontering kræver et VR-headset eller en tracker med positionssporing
reset-error-no_trackers = Ingen tracker tilgængelig
reset-error-no_feet_tracker = Ingen fodtracker tildelt / tilgængelig

## Navigation bar
navbar-home = Hjem
navbar-devices = Devices
navbar-body_proportions = Kropsforhold
navbar-trackers_assign = Tracker opgave
navbar-mounting = Montage Kalibrering
navbar-onboarding = Opsætningsguide
navbar-recordings = Optagelser
navbar-settings = Indstillinger
navbar-connect_trackers = Tilslut trackere

## Biovision hierarchy recording
bvh-start_recording = Optag BVH
bvh-stop_recording = Gem BVH-optagelse
bvh-recording = Optager...
bvh-open_error = Kan ikke åbne BVH-filen. Kontrollér stien og skrivetilladelserne.
bvh-save_title = Gem BVH-optagelse

## Motion recording and playback
motion-title = Bevægelsesoptagelser
motion-record = Start optagelse
motion-open = Åbn optagelse
motion-recent = Seneste optagelser
motion-forget = Fjern { $name } fra listen over seneste optagelser
motion-open-folder = Åbn mappen med optagelsen
motion-folder-error = Kunne ikke åbne mappen.
motion-open-error = Kunne ikke åbne { $name }.
motion-record-description = Optag trackerdata, ændringer i indstillinger og kalibreringer.
motion-open-description = Afspil en .dangofbt_rec-fil, og gennemgå hver handling.
motion-starting = Starter optagelsen…
motion-recording = Optager · { $time }
motion-saving = Gemmer optagelsen…
motion-saved = Optagelse gemt · { $time }
motion-error = Optagelsen mislykkedes · { $time }
motion-background = Optagelsen fortsætter på andre sider. Brug den øverste bjælke til at stoppe og gemme den.
motion-stop = Stop og gem
motion-hide = Tilbage til sporing
motion-review = Gennemse optagelse
motion-info = Trackere: { $count } · { $build } · { $platform }
motion-back = Luk optagelse
motion-incomplete = Optagelsen blev afbrudt. Kun den del, der kunne gendannes, er tilgængelig.
motion-offline = Offlineafspilning
motion-comparison = Optagelsen er lavet med en anden programversion eller på en anden platform. Du kan sammenligne bevægelserne, men der kan være små forskelle.
motion-timeline = Afspilningsposition
motion-prev = Forrige billede
motion-next = Næste billede
motion-play = Afspil
motion-pause = Pause
motion-rewind = { $seconds } sek. tilbage
motion-forward = { $seconds } sek. frem
motion-speed = Hastighed
motion-events = Hændelser
motion-inspect = Undersøg
motion-excerpt = Klip
motion-no-events = Der er ingen hændelser i denne optagelse.
motion-in = Angiv start
motion-out = Angiv slutning
motion-export = Gem klip som…
motion-exported = Klippet er gemt.

## Tracking pause
tracking-unpaused = Sæt sporing på pause
tracking-paused = Genoptag sporing

## Widget: Developer settings
widget-developer_mode = Udviklertilstand
widget-developer_mode-high_contrast = Høj kontrast
widget-developer_mode-precise_rotation = Præcis rotation
widget-developer_mode-fast_data_feed = Hurtig datatilførsel
widget-developer_mode-raw_slime_rotation = Rå rotation

## Widget: IMU Visualizer
widget-imu_visualizer = Rotation
widget-imu_visualizer-preview = Forhåndsvisning
widget-imu_visualizer-hide = Skjul
widget-imu_visualizer-rotation_raw = Rå
widget-imu_visualizer-rotation_preview = Forhåndsvisning
widget-imu_visualizer-acceleration = Acceleration
widget-imu_visualizer-position = Position
widget-imu_visualizer-continuous_calibration = Kontinuerlig kalibrering

## Tracker status
tracker-status-none = Ingen status
tracker-status-busy = Travl
tracker-status-error = Fejl
tracker-status-disconnected = Afbrudt
tracker-status-occluded = Okkluderet
tracker-status-ok = Okay
tracker-status-timed_out = Timeout
tracker-status-sleeping = I dvale

## Tracker status columns
tracker-table-column-name = Navn
tracker-table-column-type = Type
tracker-table-column-battery = Batteri
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Temp. °C
tracker-table-column-linear-acceleration = Accel. X/Y/Z
tracker-table-column-rotation = Rotation X/Y/Z
tracker-table-column-position = Position X/Y/Z
tracker-table-column-continuous_calibration = Kontinuerlig kalibrering
tracker-table-column-url = URL
tracker-table-column-pairing_id = Parrings-ID

## Tracker rotation
tracker-rotation-front = Forrest
tracker-rotation-front_left = Forrest-venstre
tracker-rotation-front_right = Forrest-højre
tracker-rotation-left = Venstre
tracker-rotation-right = Højre
tracker-rotation-back = Tilbage
tracker-rotation-back_left = Bagest-venstre
tracker-rotation-back_right = Bagest-højre
tracker-rotation-custom = Brugerdefineret
tracker-rotation-mounting_reset = (bruger retning fra monteringsnulstilling)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Fabrikant
tracker-infos-display_name = Display navn
tracker-infos-custom_name = Brugerdefineret navn
tracker-infos-url = Tracker-URL
tracker-infos-hardware_identifier = Hardware-ID
tracker-infos-mac_address = MAC-adresse
tracker-infos-imu = IMU-sensor
tracker-infos-board_type = Hovedkort
tracker-infos-network_version = Protokolversion
tracker-infos-pairing_id = Parrings-ID
tracker-infos-magnetometer = Magnetometer
tracker-infos-magnetometer-status-v1 =
    { $status ->
    *[NOT_SUPPORTED] Ikke understøttet
    [DISABLED] Deaktiveret
    [ENABLED] Aktiveret
    }
tracker-infos-packet_loss = Pakketab
tracker-infos-packets_lost = Tabte pakker
tracker-infos-packets_received = Modtagne pakker

## Tracker settings
tracker-settings-back = Gå tilbage til trackerlisten
tracker-settings-title = Tracker indstillinger
tracker-settings-assignment_section = Opgave
tracker-settings-assignment_section-description = Hvilken del af kroppen trackeren er tildelt.
tracker-settings-mounting_section = Monteringsposition
tracker-settings-mounting_section-description = Hvor er trackeren monteret?
tracker-settings-mounting_section-edit = Rediger montering
tracker-settings-use_mag = Tillad magnetometer på denne tracker

# Multiline!
tracker-settings-use_mag-description = Skal denne tracker bruge sit magnetometer til at reducere afdrift, når brug af magnetometer er tilladt? <b>Sluk ikke din tracker, mens du skifter denne indstilling!</b>

    Du skal først tillade brug af magnetometer, <magSetting>klik her for at gå til indstillingen</magSetting>.
tracker-settings-use_mag-label = Tillad magnetometer

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Knogleforskydning
tracker-settings-bone_offset_section-description = Knogleforskydning fra denne tracker i meter.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Tracker navn
tracker-settings-name_section-description = Giv den et sødt kælenavn :)
tracker-settings-name_section-placeholder = NightyBeast's venstre ben
tracker-settings-name_section-label = Tracker navn
tracker-settings-name_section-save_error = Kunne ikke gemme trackerens navn.
tracker-settings-forget = Glem tracker
tracker-settings-forget-description = Afbryder forbindelsen til trackeren og fjerner den fra { -app-name } sammen med dens gemte indstillinger (kropsdel, montering, navn). Hvis den stadig er tændt, vises den under nye trackere på startsiden, så du kan tilføje den igen.
tracker-settings-forget-label = Glem tracker
tracker-settings-forget-modal-title = Glem denne tracker?
tracker-settings-forget-modal-cancel = Annuller
tracker-settings-forget-modal-confirm = Glem tracker
tracker-settings-imu_graphs-title = Live trackerdata
tracker-settings-imu_graphs-raw_accel = Rå acceleration
tracker-settings-imu_graphs-linear_accel = Lineær acceleration
tracker-settings-imu_graphs-raw_rotation = Rå rotation
tracker-settings-imu_graphs-rotation = Rotation
tracker-settings-imu_graphs-live-pause = Sæt live-visning på pause
tracker-settings-imu_graphs-live-resume = Genoptag live-visning
tracker-settings-update-unavailable-v2 = Ingen udgivelser fundet
tracker-settings-update-incompatible = Kan ikke opdatere. Inkompatibelt kort eller firmwareversion
tracker-settings-update-low-battery = Kan ikke opdatere. Batteri under 50 %
tracker-settings-update-up_to_date = Opdateret
tracker-settings-update-blocked = Opdatering ikke tilgængelig; ingen anden udgivelse tilgængelig.
tracker-settings-update = Opdater nu
tracker-settings-update-title = Firmwareversion
tracker-settings-current-version = Nuværende
tracker-settings-latest-version = Seneste
tracker-settings-build-date = Byggedato
tracker-settings-bootloader = Bootloader
device-firmware-target = Målkort
device-firmware-size = Firmwarestørrelse
device-firmware-ota = OTA-protokol
device-firmware-flash-base = Flash-basisadresse
device-firmware-refresh = Opdater firmwareoplysninger
device-firmware-pending = Opdaterer…
device-firmware-success = Oplysninger opdateret
device-firmware-failed = Opdatering mislykkedes

## Dongle settings
dongle-infos-model = Model
dongle-infos-hardware_revision = Hardwarerevision
dongle-status-connected = Forbundet
dongle-status-disconnected = Afbrudt
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Gå tilbage til trackerlisten
dongle-settings-title = Dongleindstillinger
dongle-settings-name_section = Donglenavn
dongle-settings-name_section-description = Giv den et sødt kælenavn :)
dongle-settings-name_section-placeholder = Futuras USB-dims
dongle-settings-update = Opdater nu
dongle-settings-update-title = Firmwareversion
dongle-settings-paired_trackers = Parrede trackere
dongle-settings-paired_trackers-empty = Ingen trackere er parret med denne dongle endnu.
dongle-settings-pair = Par tracker
dongle-settings-forget_tracker = Glem
dongle-settings-forget_tracker_aria = Glem { $name }
dongle-settings-telemetry-title = Live telemetri
dongle-settings-telemetry-select_trackers = Vælg trackere
dongle-settings-telemetry-select_trackers-summary = { $count } af { $total } trackere
dongle-settings-telemetry-show_min_max = Min/Maks
dongle-settings-telemetry-chart_rssi = Signalstyrke (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Pakketab · %
dongle-settings-telemetry-chart_gaps = Tabshændelser · TPS-relative pakkehuller
dongle-settings-telemetry-footnote = Tabshændelser markerer områder, hvor pakkeopdateringer blev forsinket i forhold til trackerens TPS-rate. Mørkere og bredere markeringer angiver længere udfald.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Sæt live-feed på pause
dongle-settings-telemetry-live-resume = Genoptag live-feed

## Tracker part card info
tracker-part_card-unassigned = Ikke tildelt

## Body assignment menu
body_assignment_menu = Hvor vil du have denne tracker til at være?
body_assignment_menu-description = Vælg en placering, hvor du ønsker, at denne tracker skal tildeles. Alternativt kan du vælge at administrere alle trackere på én gang i stedet for én efter én.
body_assignment_menu-manage_trackers = Administrer alle trackere

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Advarsel:</b> En halstracker kan være dødbringende, hvis den justeres for stramt,
    Remmen kunne fjerne blodcirkulationen til dit hoved!
tracker_selection_menu-neck_warning-done = Jeg forstår risiciene
tracker_selection_menu-neck_warning-cancel = Annuller

## Mounting menu
mounting_selection_menu = Hvor vil du have denne tracker til at være?
mounting_selection_menu-close = Luk

## Sidebar settings
settings-advanced_section = Avancerede indstillinger
settings-sidebar-profiles = Profiler
settings-profiles-settings = Indstillingsprofiler
settings-profiles-settings-description = Din opsætning: trackere, outputs, nulstillinger, genvejstaster og alle andre indstillinger. Skift træder i kraft med det samme.
settings-profiles-user = Brugerprofiler
settings-profiles-user-description = Personen, der bærer trackerne: højde og kropsproportioner.
settings-profiles-new_settings = Ny profil
settings-profiles-new_user = Ny profil
settings-profiles-default_name = Profil { $n }
settings-profiles-start_from = Start fra
settings-profiles-start_from-defaults = Standardindstillinger
settings-profiles-start_from-copy = Kopi af { $name }
settings-profiles-name = Profilnavn
settings-profiles-create = Opret
settings-profiles-save = Gem
settings-profiles-cancel = Annuller
settings-profiles-rename = Omdøb
settings-profiles-duplicate = Dupliker
settings-profiles-delete = Slet
settings-profiles-delete-active = Vælg en anden profil for at slette denne
settings-profiles-delete_action = Slet
settings-profiles-delete_confirm = Slet "{ $name }"? Dette kan ikke fortrydes.
settings-profiles-copy_name = { $name } kopi
settings-profiles-error-invalid_kind = Profiltypen mangler.
settings-profiles-error-invalid_name = Navne må kun indeholde bogstaver, tal, mellemrum, - og _, op til 64 tegn.
settings-profiles-error-already_exists = Der findes allerede en profil med dette navn.
settings-profiles-error-not_found = Denne profil findes ikke længere.
settings-profiles-error-is_active = Den valgte profil kan ikke slettes. Vælg en anden først.
settings-sidebar-search = Søg i indstillinger og sider
settings-sidebar-search-empty = Intet matcher din søgning
settings-sidebar-search-hint = Skriv for at søge i alle indstillinger og sider
settings-sidebar-search-navigate = Naviger
settings-sidebar-search-open = Åbn
settings-sidebar-search-close = Luk
settings-search-section-page = Side
settings-search-manual_proportions = Manuelle proportioner
settings-sidebar-general = Generel
settings-sidebar-outputs = Outputs
settings-sidebar-routing = Knoglerouting
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Nulstillinger
settings-sidebar-continuous_calibration = Kontinuerlig kalibrering
settings-sidebar-tracking = Tracking
settings-sidebar-trackers = Trackere
settings-sidebar-interface = Brugergrænseflade
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap og VMC
settings-sidebar-utils = Hjælpeprogrammer
settings-sidebar-serial = Seriel konsol
settings-sidebar-logs = Logfiler
settings-sidebar-appearance = Udseende
settings-sidebar-home = Startskærm
settings-sidebar-checklist = Tracking-tjekliste
settings-sidebar-behavior = Adfærd
settings-sidebar-firmware-tool = DIY-firmwareværktøj
settings-sidebar-vrc_warnings = VRChat-konfigurationsadvarsler
settings-sidebar-advanced = Avanceret

## Bone routing settings
settings-routing = Knoglerouting
settings-routing-description = Vælg, hvad hvert output sender.
    SteamVR/Monado, VRChat OSC og VMC kan hver få et forskelligt sæt kropsdele.
settings-routing-mode = Routingtilstand
settings-routing-automatic-label = Automatisk routing
settings-routing-automatic-description = Sender hver knogle til det bedste output, så intet sendes dobbelt. Slå det fra for selv at vælge outputs for hver knogle.
settings-routing-bone = Knogle
settings-routing-cell-required = Påkrævet for dette output
settings-routing-cell-unavailable = Output er ikke tilgængeligt på denne platform
settings-routing-cell-duplicate = Knoglen er routet til flere outputs, hvilket kan vise duplikerede trackere i programmer
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] er
    *[other] er
    } routet til flere outputs ({ $outputs }), hvilket kan vise duplikerede trackere i programmer.
settings-routing-outputs = Outputs
settings-routing-bones = Knogler
settings-routing-bones-description = Slå Automatisk fra for selv at vælge knogler til hvert output.
settings-routing-legend-sent = Sendt
settings-routing-legend-not_sent = Understøttet, ikke sendt
settings-routing-legend-unsupported = Ikke understøttet
settings-routing-legend-editable = Kan slås til/fra
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $routed } af { $accepts } knogler routet
settings-routing-output-badge-sending = Sender
settings-routing-output-sending-description = Forbundet og modtager knogler.
settings-routing-output-badge-stopped = Kører ikke
settings-routing-output-stopped-description = SteamVR- eller Monado-driver er ikke forbundet.
settings-routing-output-badge-idle = Inaktiv
settings-routing-output-idle-description = Aktiveret, men der er ikke fundet noget fjernendepunkt.
settings-routing-output-badge-off = Fra
settings-routing-output-off-description = Deaktiveret i dets indstillinger.
settings-routing-output-badge-empty = Intet routet
settings-routing-output-empty-description = Aktiveret, men ingen knogler er routet til det.
settings-routing-output-badge-unavailable = Ikke tilgængelig
settings-routing-output-unavailable-description = Output er ikke tilgængeligt på denne platform.
settings-routing-group-spine = Rygsøjle og overkrop
settings-routing-group-legs = Ben
settings-routing-group-arms = Arme
settings-routing-group-fingers = Fingre
settings-routing-row-left_fingers = Venstre fingre
settings-routing-row-right_fingers = Højre fingre
settings-routing-group-toes = Tæer
settings-routing-row-left_toes = Venstre tæer
settings-routing-row-right_toes = Højre tæer
settings-routing-hands-warning = Når en kompatibel controller er tilsluttet, leverer { -app-name } data for de fingerled, der spores. Uden en controller bruges en virtuel hånd i stedet.
settings-routing-hands-question = Vil du sende denne hånds data til SteamVR?
settings-routing-hands-warning-cancel = Annuller
settings-routing-hands-warning-done = Rout hænder
settings-routing-skeletal_hands = Send håndens data til SteamVR for at spore fingrene. På kompatible controllere virker knapperne som før, og controlleren leverer data for de led, der ikke spores.
settings-routing-legs-foot_merge_note = Ved output af virtuelle trackere samles ankel- (underben-) og fodtrackere til én fodtracker pr. ben, så der kan sendes færre virtuelle trackere, end du har på. VMC sender stadig underben og fod hver for sig.
settings-routing-virtual_hand_suppressed-note = Fingersporing fortsætter under reservesporing af controlleren. Uden controller kræver en virtuel hånd en IMU på håndleddet og en fingersensor på samme hånd.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Indstillinger for SlimeVR-driveren, som bruges af både SteamVR og Monado.
settings-driver-output_group = Output
settings-driver-data_group = Sendte data
settings-driver-enable = Aktiver
settings-driver-enable-description = Send dine trackere til og modtag trackere fra SteamVR eller Monado via SlimeVR-driveren. Hvis dette er slået fra, kan de slet ikke oprette forbindelse til { -app-name }.
settings-driver-status-title = Status
settings-driver-status-connection = Driverforbindelse
settings-driver-status-badge-connected = Forbundet
settings-driver-status-badge-waiting = Venter
settings-driver-status-badge-disabled = Fra
settings-driver-status-badge-unavailable = Ikke tilgængelig
settings-driver-status-badge-not_sending = Sender ikke
settings-driver-status-connection-connected = En driver er forbundet og modtager dine trackere.
settings-driver-status-connection-input_only = Output af virtuelle trackere er slået fra; headset- og controller-input forbliver aktivt.
settings-driver-status-connection-no_trackers = En driver er forbundet, men ingen virtuelle trackere bliver sendt.
settings-driver-status-connection-waiting = Venter på, at SteamVR eller Monado opretter forbindelse via SlimeVR-driveren.
settings-driver-status-connection-disabled = Slået fra, så intet kan oprette forbindelse.
settings-driver-status-connection-unavailable = Dette output findes ikke på denne platform.
settings-driver-status-trackers = Virtuelle trackere
settings-driver-status-trackers-count =
    { $count ->
    [one] 1 virtuel tracker
    *[other] { $count } virtuelle trackere
    }
settings-driver-status-trackers-off = Tracker-output til SteamVR er slået fra. Headset- og controller-input forbliver aktivt.
settings-driver-status-trackers-empty-auto = Ingen virtuelle trackere er klar til automatisk afsendelse endnu. Tjek trackertildelinger og «Knoglerouting».
settings-driver-status-trackers-empty-manual = Ingen virtuelle trackere sendes i øjeblikket. Tjek valgte knogler i «Knoglerouting» og indstillinger for håndsporing.
settings-driver-foot_merge_note = Ankel- (underben-) og fodtrackere samles til én fodtracker pr. ben, så SteamVR / Monado viser muligvis færre trackere, end du har på.
settings-driver-bones = Sendte knogler
settings-driver-bones-description = Hvilke knogler dette output sender, konfigureres under Knoglerouting.
settings-driver-bones-link = Åbn Knoglerouting
settings-driver-velocity = Send hastighed
settings-driver-velocity-description = Send data for lineær hastighed og vinkelhastighed til driveren. Muliggør positurforudsigelse for trackere i SteamVR/Monado og kompatibilitet med programmer, der forventer disse data.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Reservesporing af controllere
settings-driver-controller_fallback-description = Styr SteamVR-controllere fra kalibrerede arm- og hånd-IMU-trackere, når optisk controllersporing mistes eller afviger. Kræver den medfølgende { -app-name } OpenVR-driver.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Aktivér reservesporing af controllere
settings-driver-controller_fallback-enable-description = Kræver kalibrerede overarms-, underarms- og hånd-IMU-trackere på hver understøttet hånd samt et 6DoF-headset. Kør en fuld nulstilling, mens du holder dine sporede controllere, for at parre den faste forskydning.
settings-driver-controller_fallback-deadzone = Dødzone for positur
settings-driver-controller_fallback-deadzone-description = Afstandstærskel mellem IMU- og controllerposition, før reservesporing tager over.
settings-driver-controller_fallback-interpolation = Glidende overdragelse
settings-driver-controller_fallback-interpolation-description = Blander controllerens position og rotation glidende, når reservesporing aktiveres og forlades inden for interpolationsområdet.
settings-driver-controller_fallback-interpolation_range = Interpolationsområde
settings-driver-controller_fallback-interpolation_range-description = Maksimal afstand, hvorover glidende overdragelse anvendes. Spring større end dette skifter øjeblikkeligt.
steamvr-fingers-reconnect-left = Sluk og tænd den venstre controller igen for at aktivere fingersporing.
steamvr-fingers-reconnect-right = Sluk og tænd den højre controller igen for at aktivere fingersporing.
steamvr-fingers-reconnect-both = Sluk og tænd begge controllere igen for at aktivere fingersporing.
settings-driver-controller_fallback-left_hand = Venstre controller
settings-driver-controller_fallback-right_hand = Højre controller
settings-driver-controller_fallback-virtual_hand_suppressed = Den virtuelle håndledstracker er sat på pause for at undgå dobbeltsporing. Fingersporing er stadig tilgængelig.
settings-driver-controller_fallback-hook-peer_unsupported = Den tilsluttede driver understøtter ikke udvidelser til reservesporing af controllere. Skift til den medfølgende { -app-name } OpenVR-driver.
settings-driver-controller_fallback-hook-runtime_unsupported = Opfangning af controllerpositur understøttes ikke på denne platformsarkitektur.
settings-driver-controller_fallback-hook-install_failed = Kunne ikke installere SteamVR-hooket til controllerpositur i denne session.
settings-driver-controller_fallback-state-unavailable = Utilgængelig
settings-driver-controller_fallback-state-checking = Kontrollerer
settings-driver-controller_fallback-state-needs_full_reset = Kræver fuld nulstilling
settings-driver-controller_fallback-state-pairing = Parrer
settings-driver-controller_fallback-state-armed = Klar
settings-driver-controller_fallback-state-overriding = Reservesporing aktiv
settings-driver-controller_fallback-state-recovering = Overdrager tilbage
settings-driver-controller_fallback-state-suspended = Sat på pause
settings-driver-controller_fallback-state_desc-unavailable = Reservesporing er ikke aktiv for denne hånd.
settings-driver-controller_fallback-state_desc-checking = Bekræfter controllerens koordinatsystem mod SteamVR, før der gøres klar.
settings-driver-controller_fallback-state_desc-needs_full_reset = Kør en fuld nulstilling, mens du holder den sporede controller, for at parre forskydningen.
settings-driver-controller_fallback-state_desc-pairing = Hold hånden kortvarigt i ro for at låse forskydningen mellem controller og hånd.
settings-driver-controller_fallback-state_desc-armed = Overvåger optisk controllersporing; klar til at tage over ved udfald.
settings-driver-controller_fallback-state_desc-overriding = Styrer controllerens positur fra dine arm- og hånd-IMU-trackere.
settings-driver-controller_fallback-state_desc-recovering = Skifter glidende tilbage til indbygget controllersporing.
settings-driver-controller_fallback-state_desc-suspended = Midlertidigt sat på pause, mens sporing er sat på pause, eller IMU-data er forældede.
settings-driver-controller_fallback-availability-missing_hand_imu = Tildel en fysisk IMU-tracker til denne hånd.
settings-driver-controller_fallback-availability-missing_arm_imu = Tildel fysiske overarms- og underarms-IMU-trackere på denne side.
settings-driver-controller_fallback-availability-needs_imu_calibration = Fuldfør først en fuld nulstilling for at kalibrere arm- og hånd-IMU'erne.
settings-driver-controller_fallback-availability-source_unavailable = En eller flere arm-/hånd-IMU-trackere er offline eller utilgængelige.
settings-driver-controller_fallback-availability-no_positional_head = Venter på en aktiv 6DoF-headsetposition.
settings-driver-controller_fallback-availability-depends_on_controller = Armkæden afhænger af en SteamVR-controller; tildel fysiske IMU'er for at undgå en feedback-sløjfe.
settings-driver-controller_fallback-availability-paused = Sporing er i øjeblikket sat på pause.
settings-driver-controller_fallback-availability-reset_in_progress = Nulstilling er i gang.
settings-driver-controller_fallback-reason-tracking_lost = Indbygget controllersporing mistet; styrer fra IMU'er.
settings-driver-controller_fallback-reason-stalled = Indbygget controllers positurstrøm gik i stå; styrer fra IMU'er.
settings-driver-controller_fallback-reason-diverged = Controllerpositur afveg ud over dødzonen; styrer fra IMU'er.
settings-driver-controller_fallback-reason-awaiting_native_motion = Bevæg controlleren let i synsfeltet for at bekræfte, at optisk sporing er genoprettet.
settings-driver-controller_fallback-reason-native_model_disagreement = Den indbyggede controller bevæger sig jævnt, men er uenig med IMU-posituren; genkalibrer med en fuld nulstilling.
settings-driver-controller_fallback-reason-transform_mismatch = Selvkontrol af controllerens koordinatsystem stemte ikke overens med SteamVR's rå positurer; tilsidesættelse deaktiveret af sikkerhedshensyn.
settings-driver-controller_fallback-reason-no_controller = Ingen tilsluttet SteamVR-controller fundet for denne hånd.
settings-driver-controller_fallback-reason-space_unknown = Venter på SteamVR-transformation for stående legeområde.
settings-driver-controller_fallback-reason-source_stale = Positurstrømmen fra arm-/hånd-IMU blev forældet; gav styringen tilbage til indbygget sporing.
settings-driver-controller_fallback-reason-budget_exhausted = Tidsgrænsen for kortvarig tildækning er nået. Venter på, at controlleren spores igen.
settings-driver-controller_fallback-mode-two_imu_armed = IMU’erne på overarmen og underarmen er klar til at overtage ved kortvarig tildækning.
settings-driver-controller_fallback-mode-two_imu_overriding = IMU’erne på overarmen og underarmen står for sporingen under kortvarig tildækning.

## Tracker mechanics
settings-general-mounting_method = Metode til monteringskalibrering
settings-general-mounting_method-pose_only = Bruges kun ved positurbaseret monteringskalibrering.
settings-general-mounting_method-description = Hvilken metode til monteringskalibrering der skal bruges til at kalibrere dine trackeres monteringsorientering.
settings-general-tracker_mechanics-filtering = Filtrering
settings-general-tracker_mechanics-filtering-smoothing-strength = Udglatningsstyrke
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Udglatter bevægelser. Sæt til 0 for at deaktivere.
settings-general-tracker_mechanics-filtering-prediction-strength = Forudsigelsesstyrke
settings-general-tracker_mechanics-filtering-prediction-strength-description = Kompenserer for forsinkelse. Sæt til 0 for at deaktivere.
settings-general-fk_settings-reset_behaviour_group = Nulstillingsadfærd
settings-general-tracker_mechanics-yaw-reset-smooth-time = Udglatningstid ved yaw-nulstilling
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Udglatter trackernes rotationer ved en yaw-nulstilling. 0s deaktiverer udglatning.
settings-general-tracker_mechanics-save_mounting_reset = Gem automatisk monteringskalibrering
settings-general-tracker_mechanics-save_mounting_reset-description = Gemmer den automatiske monteringskalibrering for trackerne mellem genstarter. Nyttigt,
    hvis du bruger en dragt, hvor trackerne ikke flytter sig mellem sessioner. <b>Anbefales ikke til almindelige brugere!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Automatisk liggende yaw-nulstilling
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Justerer automatisk vandret yaw ved hjælp af hovedets og knoglernes længdeakser, når du ligger på ryggen eller på siden.
    Hold benene strakte og hagen neutral, når du nulstiller på siden.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = På en iPad med en chip i M-serien skal du slå SlimeNRF til under Indstillinger → Generelt → Drivere.
hid-forward-title = Eksterne modtagere
hid-forward-description = Modtag eller videresend SlimeNRF USB-modtagere over netværket.
hid-forward-host = Modtag
hid-forward-relay = Videresend
hid-forward-host-help = Brug modtagere på en anden enhed. Start lytning, og par de to enheder.
hid-forward-relay-help = Videresend dine USB-modtagere til en vært, du har tillid til. Værten kan styre dem og opdatere deres firmware.
hid-forward-name = Enhedsnavn
hid-forward-port = UDP-port
hid-forward-port-error = Indtast en port fra 1 til 65535.
hid-forward-target = Værtsadresse eller parringslink
hid-forward-search = Find værter
hid-forward-searching = Søger efter værter på netværket…
hid-forward-verify = Sammenlign koderne på begge enheder. Par kun, hvis koderne er ens.
hid-forward-match = Koderne er ens
hid-forward-reject = Afvis
hid-forward-wait = Venter på den anden enhed…
hid-forward-link-help = Brug adressen til manuel parring, eller send et engangslink privat. Et nyt link ophæver det forrige.
hid-forward-copy = Kopiér parringslink
hid-forward-cancel-link = Annuller link
hid-forward-trusted = Betroede enheder
hid-forward-forget = Glem »{ $name }«?
hid-forward-remote = Ekstern
hid-forward-network = Netværkstab { $loss }
hid-forward-radio = Radiotab { $loss }
hid-forward-jitter = Jitter { $time }
hid-forward-redundancy = Redundans { $mode }
hid-forward-permission = Adgang til lokalt netværk
hid-forward-permission-help = Tillad adgang for at finde enheder og oprette forbindelse til en vært på netværket.
hid-forward-allow = Tillad adgang
hid-forward-awake = Hold skærmen tændt under videresendelse
hid-forward-awake-help = Wi-Fi med lav forsinkelse virker kun, når appen er i forgrunden, og skærmen er tændt.
hid-forward-active = Aktive trackere og videresendte modtagere · { $count }
hid-forward-invalid-target = Indtast en gyldig værtsadresse og port eller et parringslink.
hid-forward-denied = Parringen er afvist eller udløbet. Start forfra på begge enheder.
hid-forward-pin-changed = Værtens identitet er ændret. Kontrollér enheden, før du sletter den gemte identitet.
hid-forward-interfaces = Tilgængelige netværksgrænseflader
hid-forward-redundancy-mode = Bevægelsesredundans
hid-forward-redundancy-mode-help = Auto aktiverer kun pakkekopier, når netværkstab registreres. Tving et fast niveau ved forstyrret Wi-Fi eller test.
hid-forward-redundancy-auto = Auto
hid-forward-redundancy-off = Fra
hid-forward-redundancy-copy1 = Tving Copy-1
hid-forward-redundancy-copy2 = Tving Copy-2
hid-forward-battery = Batteriforbrug i baggrunden
hid-forward-battery-restricted = Optimeret
hid-forward-battery-unrestricted = Ubegrænset
hid-forward-battery-restricted-help = Batterioptimering kan sætte videresendelse på pause eller afbryde den, når skærmen slukker. Tillad ubegrænset baggrundsdrift for stabil videresendelse med slukket skærm.
hid-forward-battery-unrestricted-help = Ubegrænset baggrundsdrift er aktiveret. Visse enheder kan stadig begrænse Wi-Fi-latens eller USB-strøm, når skærmen er slukket.
hid-forward-battery-allow = Tillad ubegrænset
hid-forward-service-inactive = Androids forgrundstjeneste til sporing kører ikke. Åbn appen igen, eller tillad notifikationer og baggrundsaktivitet i systemindstillingerne.
settings-general-tracker_mechanics-magnetometer_group = Magnetometer · Wi-Fi-trackere
settings-general-tracker_mechanics-connection_group = Forbindelse
settings-general-tracker_mechanics-use_mag_on_all_trackers = Brug magnetometer på alle IMU-trackere, der understøtter det
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Bruger magnetometeret på alle trackere med kompatibel firmware, hvilket reducerer drift i stabile magnetiske miljøer.
    Kan deaktiveres pr. tracker i trackerens indstillinger. <b>Sluk venligst ikke nogen af trackerne, mens du slår dette til eller fra!</b>
settings-general-tracker_mechanics-trackers_over_usb = Trackere via USB
settings-general-tracker_mechanics-trackers_over_usb-description = Aktiverer modtagelse af HID-trackerdata via USB. Sørg for, at tilsluttede trackere har <b>forbindelse via HID</b> aktiveret!
settings-general-tracker_mechanics-timeout_delay = Timeout-forsinkelse
settings-general-tracker_mechanics-timeout_delay-description = Hvor lang tid der går, før en tracker markeres som '{ tracker-status-disconnected }', når forbindelsen mistes.
settings-continuous_calibration-description = Hver 6-akset tracker korrigerer sin egen yaw-drift i ro. Under bevægelse bruger kalibreringen ledbevægelser og overkroppens forskydning. Hurtige drejninger og stød sætter benkorrektionerne på pause. Trackere med magnetometer eller optisk reference bevarer deres egen retning.
settings-continuous_calibration-enabled-label = Aktiver kontinuerlig kalibrering
settings-continuous_calibration-enabled-label-description = Slå automatisk yaw-driftkorrektion til eller fra for alle 6-aksede IMU-trackere uden retningsreference. Når du slår funktionen fra, slettes de indlærte retningskorrektioner.
settings-continuous_calibration-status_group = Status
settings-continuous_calibration-status-correction = Korrektion
settings-continuous_calibration-status-position = Aktuelt registreret stilling
settings-continuous_calibration-position-unknown = Ikke genkendt
settings-continuous_calibration-position-standing = Stående
settings-continuous_calibration-position-sitting = Siddende
settings-continuous_calibration-position-flat = På gulvet
settings-continuous_calibration-position-kneeling = Knælende
settings-continuous_calibration-trackers-missing = Ingen tracker til: { $parts }.
settings-continuous_calibration-status-badge-disabled = Fra
settings-continuous_calibration-status-badge-correcting = Aktiv
settings-continuous_calibration-status-badge-not_correcting = Korrigerer ikke
settings-continuous_calibration-status-text-disabled = Aktiver kontinuerlig kalibrering for automatisk at stabilisere yaw-drift i 6-aksede IMU'er.
settings-continuous_calibration-status-text-correcting = Kalibreringen bevarer den seneste korrektion, når bevægelse gør det svært at måle drift.
settings-continuous_calibration-trackers_group = Aktive trackere
settings-continuous_calibration-tracker-tracking = Sporer
settings-continuous_calibration-tracker-bypass-mag = Magnetometer
settings-continuous_calibration-tracker-bypass-ref = Optisk reference
settings-continuous_calibration-tracker-none = Ingen tildelte trackere er tilsluttet endnu.
settings-continuous_calibration-tracker-sigma = Usikkerhed ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Montering ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Trackere i bevægelse korrigeres ikke i denne positur.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Klar
settings-continuous_calibration-status-badge-pose-not_recorded = Ikke optaget
settings-continuous_calibration-status-badge-pose-disabled = Slået fra
settings-continuous_calibration-status-badge-pose-unknown = Ikke genkendt
settings-continuous_calibration-status-pose-ready = Trackere i bevægelse kan korrigeres med denne stilling.
settings-continuous_calibration-status-pose-not_recorded = Optag denne stilling, så trackere i bevægelse kan korrigeres i den.
settings-continuous_calibration-status-pose-disabled = Denne stilling er slået fra, så trackere i bevægelse korrigeres ikke i den.
settings-continuous_calibration-status-pose-unknown = Din position matcher ikke nogen stilling, så trackere i bevægelse korrigeres ikke.
settings-continuous_calibration-status-largest_correction = Største korrektion
settings-continuous_calibration-status-largest_correction-part = { $part }, siden din seneste nulstilling.
settings-continuous_calibration-status-largest_correction-none = Ingen tracker er blevet korrigeret siden din seneste nulstilling.
settings-continuous_calibration-status-largest_correction-off = Intet korrigeres, mens kontinuerlig kalibrering er slået fra.
settings-continuous_calibration-poses_group = Afslappede stillinger
settings-continuous_calibration-poses_group-description = Stay Aligned skal vide, hvordan dine ben hviler i hver stilling, du spiller i. Optag dem, du bruger. Kun dine ben og din overkrop bruges; dine arme og hænder kan være hvor som helst.
settings-continuous_calibration-pose-standing = Stående
settings-continuous_calibration-pose-standing-description = Stå afslappet med dine ben i deres naturlige stilling.
settings-continuous_calibration-pose-sitting = Siddende på en stol
settings-continuous_calibration-pose-sitting-description = Sid afslappet på en stol med fødderne på gulvet.
settings-continuous_calibration-pose-flat = Siddende på gulvet eller liggende på ryggen
settings-continuous_calibration-pose-flat-description = Sid afslappet på gulvet med benene strakt ud foran dig.
settings-continuous_calibration-badge-recorded = Optaget
settings-continuous_calibration-badge-not_recorded = Ikke optaget
settings-continuous_calibration-badge-default = Standard
settings-continuous_calibration-record = Optag
settings-continuous_calibration-record_again = Optag igen
settings-continuous_calibration-toggle-record_first = Optag denne stilling først
settings-continuous_calibration-debug-label = Fejlfinding
settings-continuous_calibration-debug-description = Medtag dine indstillinger, når du rapporterer problemer med kontinuerlig kalibrering.
settings-continuous_calibration-debug-copy-label = Kopiér indstillinger til udklipsholder
settings-continuous_calibration-debug-copy-short = Kopiér

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Annuller
settings-continuous_calibration-recorder-step-trackers = Trackere
settings-continuous_calibration-recorder-step-full_reset = Fuld nulstilling
settings-continuous_calibration-recorder-step-mounting = Monteringskalibrering
settings-continuous_calibration-recorder-step-feet_mounting = Fodkalibrering
settings-continuous_calibration-recorder-step-record = Optag stilling
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned kræver en bryst-, talje- eller hoftetracker samt begge lår og begge ankler.
settings-continuous_calibration-recorder-trackers-assign = Tildel trackere
settings-continuous_calibration-recorder-full_reset-intro = Stillinger måles ud fra kalibrerede trackere, så dine trackere skal have en fuld nulstilling først.
settings-continuous_calibration-recorder-mounting-intro = Dine bens retninger måles ud fra, hvordan trackerne er monteret, så de skal kalibreres først.
settings-continuous_calibration-recorder-feet_mounting-intro = Dine fødders vinkler måles ud fra, hvordan fodtrackerne er monteret, og dine fødder har deres egen kalibrering.
settings-continuous_calibration-recorder-arms = Arme og hænder kan være hvor som helst.
settings-continuous_calibration-recorder-record-step-0 = 1. Tryk på "Start", og indtag derefter stillingen.
settings-continuous_calibration-recorder-record-step-1 = 2. Hold dig i ro. Stillingen gemmes, så snart alle dine trackere er i ro.
settings-continuous_calibration-recorder-start = Start
settings-continuous_calibration-recorder-start_over = Start forfra
settings-continuous_calibration-recorder-try_again = Prøv igen
settings-continuous_calibration-recorder-redo_preparation = Gentag forberedelse
settings-continuous_calibration-recorder-live-hold = Hold stillingen, og hold dine trackere i ro.
settings-continuous_calibration-recorder-live-wrong_pose = Forkert stilling.
settings-continuous_calibration-recorder-live-detected = Registreret: { $position }.
settings-continuous_calibration-recorder-live-not_still = Nogle trackere holdt sig ikke i ro.
settings-continuous_calibration-recorder-live-missing = Nogle trackere mangler.
settings-continuous_calibration-recorder-live-not_calibrated = Dine trackere skal nulstilles først.
settings-continuous_calibration-recorder-part-upper_body = Overkrop
settings-continuous_calibration-recorder-state-still = I ro
settings-continuous_calibration-recorder-state-moving = I bevægelse

## Keybinds Page
settings-keybinds-description = Skift tastaturgenveje til forskellige funktioner
keybind_config-keybind_name = Tastaturgenvej
keybind_config-keybind_value = Kombination
keybind_config-keybind_delay = Forsinkelse (sekunder)
settings-keybinds_full-reset = Fuld nulstilling
settings-keybinds_yaw-reset = Yaw-nulstilling
settings-keybinds_mounting-reset = Monteringsnulstilling
settings-keybinds_feet-mounting-reset = Fodmonteringsnulstilling
settings-keybinds_pause-tracking = Sæt sporing på pause
settings-keybinds_reset-all-button = Nulstil alle
settings-keybinds-system-managed-description = Dit skrivebordsmiljø administrerer selv globale genveje, så de skal ændres i dine systemindstillinger.
settings-keybinds-open-system-settings-button = Åbn systemindstillinger
settings-keybinds-system-managed-hint = Angives i systemindstillinger
settings-keybinds-unsupported-description = Globale tastaturgenveje understøttes ikke på denne platform.
settings-sidebar-keybinds = Tastaturgenveje
settings-keybinds-recorder-modal-title = Tildel tastaturgenvej til
settings-keybinds-recorder-modal-unbind-button = Fjern binding
settings-keybinds-recorder-modal-done-button = Færdig
settings-keybinds-recorder-modal-cancel-button = Annuller
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Bruges allerede af { $name }
settings-keybinds-click-to-record = Klik for at registrere genvej
settings-keybinds-change-shortcut = Klik for at ændre genvej
settings-keybinds-reset-single = Nulstil tastaturgenvej til standard
settings-reset-single = Nulstil denne indstilling til standard
settings-keybinds-recorder-hint-recording = Hold de ønskede taster nede, og slip dem derefter
settings-keybinds-error-unsupported-key = Den tast kan ikke bruges i en genvej
settings-keybinds-error-add-modifier = Hold Ctrl, Alt eller Super nede sammen med den tast

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Gulvbegrænsning

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Skate korrektion
settings-general-fk_settings-leg_tweak-toe_snap = Tå snap
settings-general-fk_settings-leg_tweak-foot_plant = Fodfæste
settings-general-fk_settings-leg_tweak-skating_correction-amount = Skate korrektionsstyrke
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = En højere værdi giver kraftigere korrektion på bekostning af nøjagtighed under visse bevægelser.
settings-general-fk_settings-leg_tweak-skating_correction-description = Korrigerer for glidende fødder, men kan mindske nøjagtigheden under visse bevægelser.
settings-general-fk_settings-leg_tweak-floor_clip-description = Forhindrer fødder i at gå gennem gulvet ved at løfte dem op, når det sker.
settings-general-fk_settings-leg_tweak-toe_snap-description = Når du ikke bruger fodtrackere, gætter den dine fødders rotation, når du går op på tæer.
settings-general-fk_settings-leg_tweak-foot_plant-description = Når du ikke bruger fodtrackere, holder den dine fødder parallelle med gulvet, når de rører det.
settings-general-fk_settings-leg_fk = Bensporing
settings-general-fk_settings-knee_separation = Knæenes spredningsvinkel
settings-general-fk_settings-knee_separation-description = Positive værdier øger afstanden mellem knæene, negative mindsker den. Vinklen gælder for hvert lår.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Gennemtving fodmonteringskalibrering
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Gennemtving fodmonteringskalibrering under kropsmonteringskalibrering.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Føddernes udadgående vinkel ved poseringskalibrering
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Antaget udadgående drejningsvinkel for fødderne under monteringskalibrering i posering. Standard er 0 grader.
settings-general-fk_settings-constraints_group = Begrænsninger
settings-general-fk_settings-enforce_joint_constraints = Skeletbegrænsninger
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Forhindrer led i at rotere ud over deres grænse
settings-general-fk_settings-position_group = Positionssporing
settings-general-fk_settings-ik = Positionsdata
settings-general-fk_settings-ik-use_position-description = Bruger positionsdata til IK fra trackere, der leverer det. Når dette aktiveres, skal du huske at lave en fuld nulstilling og genkalibrere i spillet.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Nulstil HMD-orientering
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Nulstil et VR-headsets lodrette rotation ved en fuld nulstilling. Nyttigt, når det bæres på panden til VTubing eller mocap. Aktivér ikke dette til VR.
settings-general-fk_settings-arms_mounting_reset_mode = Tilstand for armmonteringsnulstilling
settings-general-fk_settings-arms_mounting_reset_mode-description = Skift hvilken armstilling der forventes ved monteringsnulstilling.
settings-general-fk_settings-arms_mounting_reset_mode-back = Bagud
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Forventer, at dine overarme peger bagud, og dine underarme peger fremad. Anbefales til VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T-pose
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Forventer, at dine arme er løftet ud til siderne.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Fremad
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Forventer, at dine arme er løftet fremad. Anbefales til VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Skeletforhold
settings-general-fk_settings-skeleton_settings-ratios-description = Juster skelettets opførsel. Du skal muligvis justere dine proportioner efter at have ændret disse.
settings-general-fk_settings-skeleton_settings-spine_curvature = Rygsøjlens krumning
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Hvor meget rygsøjlen krummer ved bøjning i stedet for at forblive lige. Brug en lavere værdi for stivere bevægelser eller en højere værdi for mere fleksible bevægelser.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Estimér manglende rygsøjletrackere fra øvre til nedre
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Ved manglende rygsøjletrackere angiver dette, hvor meget der skal lægges vægt på de nedre trackere i forhold til de øvre. Brug en lavere værdi for mere hofteisolation eller en højere værdi for øget stabilitet i liggende stilling.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Interpolér lårenes vridning med underbenenes
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Hvor meget vridningen af dine lår følger dine underben. Brug en lavere værdi til motion capture eller en højere værdi til VR.
settings-general-fk_settings-knee_alignment = Justering af underbenskompensation
settings-general-fk_settings-knee_alignment-description = Kompenserer kalveknæ (valgus) eller hjulben (varus) hældning i underbenet særskilt for stående og 90° bøjede knæ. Positive værdier vipper anklerne udad; negative indad.
settings-general-fk_settings-knee_alignment-standing_left = Venstre underben (stående)
settings-general-fk_settings-knee_alignment-standing_left-description = Udadgående (+) eller indadgående (-) hældningsforskydning for venstre skinneben ved retstående.
settings-general-fk_settings-knee_alignment-standing_right = Højre underben (stående)
settings-general-fk_settings-knee_alignment-standing_right-description = Udadgående (+) eller indadgående (-) hældningsforskydning for højre skinneben ved retstående.
settings-general-fk_settings-knee_alignment-bent_left = Venstre underben (90° bøjet)
settings-general-fk_settings-knee_alignment-bent_left-description = Udadgående (+) eller indadgående (-) hældning for venstre skinneben, når knæet er bøjet 90° (f.eks. siddende).
settings-general-fk_settings-knee_alignment-bent_right = Højre underben (90° bøjet)
settings-general-fk_settings-knee_alignment-bent_right-description = Udadgående (+) eller indadgående (-) hældning for højre skinneben, når knæet er bøjet 90° (f.eks. siddende).
settings-general-fk_settings-self_localization-title = Mocap-tilstand
settings-general-fk_settings-self_localization-description = Anslår kroppens forskydning, når hovedets position er ukendt. Den målte hovedposition har forrang. Tilstanden er valgfri for både BVH og VMC.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Trackerhandlinger
settings-general-gesture_control-description = Gør det muligt at udløse nulstillinger ved at banke gentagne gange på en tracker eller trykke på dens knap.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] tryk
    *[other] tryk
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 tracker
    *[other] { $amount } trackere
    }
settings-general-gesture_control-BUTTON = Knap
settings-general-gesture_control-TAP = Tryk
settings-general-gesture_control-BOTH = Begge
settings-general-gesture_control-column-action = Handling
settings-general-gesture_control-column-tracker = Tracker
settings-general-gesture_control-column-method = Metode
settings-general-gesture_control-column-taps = Tryk
settings-general-gesture_control-column-delay = Forsinkelse
settings-general-gesture_control-yawReset-name = Yaw-nulstilling
settings-general-gesture_control-fullReset-name = Fuld nulstilling
settings-general-gesture_control-mountingReset-name = Monteringskalibrering

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Trackere over grænseværdi for tryk
settings-general-gesture_control-numberTrackersOverThreshold-description = Øg denne værdi, hvis registrering af tryk ikke virker. Øg den ikke mere end højst nødvendigt for at undgå falske registreringer.

## Appearance settings
settings-interface-appearance = Udseende
settings-interface-appearance-text_group = Tekst
settings-interface-appearance-language_group = Sprog
settings-utils-advanced-developer_group = Udvikler
settings-general-interface-dev_mode = Udviklertilstand
settings-general-interface-dev_mode-description = Denne tilstand kan være nyttig, hvis du har brug for dybdegående data eller for at interagere med tilsluttede trackere på et mere avanceret niveau.
settings-general-interface-theme = Farvetema
settings-general-interface-theme-description = Farverne, der bruges i hele brugergrænsefladen.
settings-general-interface-lang = Vælg sprog
settings-general-interface-lang-description = Skift det standardsprog, du vil bruge.
settings-general-interface-lang-placeholder = Vælg det sprog, der skal bruges

# Keep the font name untranslated
settings-interface-appearance-font = Brugergrænsefladens skrifttype
settings-interface-appearance-font-description = Dette ændrer den skrifttype, der bruges i brugergrænsefladen.
settings-interface-appearance-font-placeholder = Standardskrifttype
settings-interface-appearance-font-os_font = Systemskrifttype
settings-interface-appearance-font-dangofbt_font = Standardskrifttype
settings-interface-appearance-font_size = Basal skriftskalering
settings-interface-appearance-font_size-description = Dette påvirker skriftstørrelsen i hele brugergrænsefladen undtagen dette indstillingspanel.

## Notification settings
settings-general-interface-feedback_sound = Feedback lyd
settings-general-interface-feedback_sound-description = Denne indstilling afspiller en lyd, når du nulstiller
settings-general-interface-feedback_sound-volume = Feedback lydstyrke
settings-general-interface-feedback_sound-volume-description = Hvor høj nulstillingslyden er.
settings-general-interface-connected_trackers_warning = Advarsel om tilsluttede trackere
settings-general-interface-connected_trackers_warning-description = Denne indstilling viser et pop op-vindue, hver gang du prøver at afslutte { -app-name }, mens en eller flere trackere er tilsluttet. Den minder dig om at slukke dine trackere, når du er færdig, for at spare på batteriet.

## Behavior settings
settings-interface-behavior = Adfærd
settings-interface-notifications = Notifikationer
settings-interface-behavior-desktop_group = Skrivebord
settings-interface-behavior-input_group = Input
settings-interface-behavior-privacy_group = Privatliv
settings-general-interface-use_tray = Minimer til systembakken
settings-general-interface-use_tray-description = Gør det muligt at lukke vinduet uden at lukke { -app-name }-serveren, så du kan fortsætte med at bruge den, uden at brugergrænsefladen er i vejen.
settings-general-interface-discord_presence = Del aktivitet på Discord
settings-general-interface-discord_presence-description = Fortæller din Discord-klient, at du bruger { -app-name }, samt antallet af IMU-trackere, du bruger.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Bruger { -app-name }
    [one] Bruger 1 tracker
    *[other] Bruger { $amount } trackere
    }
settings-interface-behavior-error_tracking = Fejlindsamling via Sentry.io
settings-interface-behavior-error_tracking-label = Send fejl til udviklere
settings-interface-behavior-error_tracking-summary = Del fejlrapporter og diagnosticeringsdata, så fejl kan blive fundet og rettet.
settings-interface-behavior-error_tracking-unconfigured = Der er ikke konfigureret noget slutpunkt til fejlrapportering. Fejlrapporter sendes ikke til SlimeVR eller nogen ekstern server.
settings-interface-behavior-error_tracking-no_personal_data = <b>Vi indsamler ikke personlige oplysninger</b> såsom din IP-adresse eller trådløse loginoplysninger. { -app-name } værner om dit privatliv!
settings-interface-behavior-error_tracking-collects = For at give den bedste brugeroplevelse indsamler vi:
settings-interface-behavior-error_tracking-collects-errors = Fejlrapporter og ydeevnemålinger
settings-interface-behavior-error_tracking-collects-system = Oplysninger om styresystem og trackerhardware
settings-interface-behavior-error_tracking-collects-recordings = Optagelser af { -app-name }-brugergrænsefladen (tekstfelter er skjult)
settings-interface-behavior-error_tracking-collects-usage = Hvilke funktioner du bruger
settings-interface-behavior-error_tracking-collects-proportions = Dine kropsproportioner for at hjælpe os med at forbedre automatiske proportioner
settings-interface-behavior-error_tracking-footer = Disse data er knyttet til et tilfældigt ID og ikke til din identitet, og de hjælper os med at opdage fejl og problemer med { -app-name }. De indsamles via Sentry.io.
settings-interface-behavior-error_tracking-details = Hvad vi indsamler
settings-interface-behavior-bvh_directory = Mappe til lagring af BVH-optagelser
settings-interface-behavior-bvh_directory-description = Lad feltet stå tomt for at vælge en fil hver gang. Ændringer gælder fra næste optagelse.
settings-interface-behavior-bvh_directory-label = Mappe til BVH-optagelser
settings-interface-behavior-bvh_directory-browse = Vælg mappe…
settings-interface-behavior-bvh_directory-clear = Ryd
settings-interface-behavior-bvh_directory-placeholder = Spørg hver gang, hvor der skal gemmes
settings-interface-behavior-skeleton_mesh = Stil for skeletforhåndsvisning
settings-interface-behavior-skeleton_mesh-description = Tegn kropsforhåndsvisningen med solide 3D-former i stedet for simple linjer. Slå dette fra på svagere enheder.
settings-interface-behavior-skeleton_mesh-label = Brug 3D-former
settings-interface-behavior-skeleton_mesh-lines = Linjer
settings-interface-behavior-skeleton_mesh-mesh = 3D-former
settings-interface-behavior-controller_nav = Navigation med spilcontroller
settings-interface-behavior-controller_nav-description = Flyt fokus rundt i brugerfladen med en spilcontroller: D-pad eller venstre styrepind flytter mellem kontrolelementer, A aktiverer, B går tilbage, kun mens en controller er tilsluttet. Ved at holde Ctrl eller Alt nede sammen med piletasterne flyttes fokus altid på samme måde.

## Serial settings
settings-serial = Seriel konsol

# This cares about multilines
settings-serial-description = Dette er et live-informationsfeed for seriel kommunikation via USB.
    Det kan være nyttigt til fejlfinding af firmware- eller hardwareproblemer.
settings-serial-connection_lost = Forbindelsen til seriel port blev afbrudt. Genopretter forbindelse...
settings-serial-busy = Porten bruges af en firmwareopdatering; konsollen fortsætter bagefter
settings-serial-opening = Åbner den serielle port...
settings-serial-open_failed = Kunne ikke åbne den serielle port. Kontrollér, at intet andet program bruger den, og at du har tilladelse til at tilgå den.
settings-serial-no_port = Ingen seriel enhed valgt
settings-serial-reboot = Genstart
settings-serial-factory_reset = Nulstil til fabriksindstillinger

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Advarsel:</b> Dette nulstiller trackeren til fabriksindstillingerne.
    Hvilket betyder, at alle Wi-Fi- og kalibreringsindstillinger <b>går tabt!</b>
settings-serial-factory_reset-warning-ok = Jeg ved hvad jeg laver
settings-serial-factory_reset-warning-cancel = Annuller
settings-serial-serial_select = Vælg en seriel port
settings-serial-get_wifi_scan = Hent Wi-Fi-scanning
settings-serial-enter_pairing = Start parring
settings-serial-exit_pairing = Afslut parring
settings-serial-calibrate = Kalibrer
settings-serial-six_side_calibrate = 6-sidet kalibrering
settings-serial-dfu = Gå i DFU-tilstand
settings-serial-meow = Mjav!
settings-serial-save_logs = Gem til fil
settings-serial-send_command = Send
settings-serial-send_command-placeholder = Kommando...
settings-serial-history = Command history
settings-serial-disconnect = Afbryd
settings-serial-connect = Forbind
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Advarsel:</b> Kørsel af serielle kommandoer kan føre til datatab eller gøre trackerne ubrugelige.
settings-serial-send_command-warning-ok = Jeg ved hvad jeg laver
settings-serial-send_command-warning-cancel = Annuller
settings-serial-search = Søg i output
settings-serial-commands = Kommandoer
settings-serial-module = Modul
settings-serial-module-all = Alle moduler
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
settings-logs = Logs
settings-logs-description = Følg loggene live. Når du beder om hjælp, skal du eksportere dem og vedhæfte .zip-filen til din besked.
settings-logs-tab-live = Live
settings-logs-tab-files = Filer ({ $count })
settings-logs-copy = Kopiér viste linjer
settings-logs-export_all = Eksportér alle logs (.zip)
settings-logs-export-title = Eksportér logs
settings-logs-export-all = Alle logfiler (.zip)
settings-logs-export-all-description = Alle logfiler, til fejlrapporter
settings-logs-export-source = Kun { $source }-filer (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Eksportér 1 valgt fil (.zip)
    *[other] Eksportér { $count } valgte filer (.zip)
    }
settings-logs-sources = Kilder
settings-logs-module = Modul
settings-logs-module-all = Alle moduler
settings-logs-source-all = Alle
settings-logs-source-dangofbt_server = Server
settings-logs-source-gui = GUI
settings-logs-source-openvr_driver = OpenVR-driver
settings-logs-source-bindings_provider = SteamVR-genveje
settings-logs-level = Niveau
settings-logs-level-debug = Debug
settings-logs-level-info = Info
settings-logs-level-warn = Advarsel
settings-logs-level-error = Fejl
settings-logs-logger = Logger
settings-logs-logger-all = Alle
settings-logs-search = Søg i beskeder
settings-logs-filters = Filtre
settings-logs-details-show = Vis detaljer
settings-logs-details-hide = Skjul detaljer
settings-logs-new_lines =
    { $count ->
    [one] 1 ny linje
    *[other] { $count } nye linjer
    }
settings-logs-status-live = Live
settings-logs-status-paused = Sat på pause
settings-logs-status-file = Fil
settings-logs-lines =
    { $total ->
    [one] 1 linje
    *[other] { $total } linjer
    }
settings-logs-lines-filtered = { $shown } af { $total } linjer
settings-logs-pause = Sæt på pause
settings-logs-resume = Genoptag
settings-logs-clear = Ryd visning
settings-logs-open_folder = Åbn logmappen
settings-logs-back = Tilbage til filer
settings-logs-viewing = Viser { $name }
settings-logs-files-empty = Ingen logfiler endnu.
settings-logs-files-current = aktuel
settings-logs-files-part = Del { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 fil
    *[other] { $count } filer
    }
settings-logs-files-view = Vis
settings-logs-files-save = Gem
settings-logs-order-oldest_first = Ældste først
settings-logs-order-newest_first = Nyeste først
settings-logs-jump_latest = Gå til seneste

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = Slå OSC > Enabled til i handlingsmenuen i VRChat. Du kan modtage oplysninger om din avatar, selv når SteamVR står for sporingen.
settings-osc-vrchat-output_group = Output
settings-osc-vrchat-network_group = Netværk
settings-osc-vrchat-enable = OSC-trackere
settings-osc-vrchat-enable-description = Send trackernes position og orientering til VRChat via OSC. Brug denne indstilling, når du kører VRChat direkte på headsettet.
settings-osc-vrchat-avatar = Modtag oplysninger om avataren
settings-osc-vrchat-avatar-description = Headsettets højde og afstanden mellem håndleddene kommer fra sporingsdata, ikke fra avatarens skelet.
settings-osc-vrchat-avatar-id = Avatar-ID
settings-osc-vrchat-eye-height = Avatarens øjenhøjde (efter skalering)
settings-osc-vrchat-headset-height = Headsettets højde (i sporingsområdet)
settings-osc-vrchat-wrist-distance = Afstand mellem håndleddene
settings-osc-vrchat-wrist-hint = Tillad deling af sporingsdata for hoved og håndled via OSC under Tracking & IK i VRChat.
settings-osc-vrchat-waiting = Endnu ikke modtaget
settings-driver-tracker-output = Send trackerdata til SteamVR
settings-driver-tracker-output-description = Du modtager stadig data fra headset og controllere, når du slår dette fra.
settings-routing-dual-title = To udgange til trackerdata
settings-routing-dual-auto = Automatisk routing prioriterer SteamVR. Hvis du i manuel tilstand sender data for samme kropsdel via begge forbindelser, kan VRChat vise den samme tracker to gange.
settings-routing-dual-overlap = Begge udgange er indstillet til at sende data for de samme kropsdele. VRChat kan vise to sæt trackere.
settings-routing-only-driver = Brug kun SteamVR
settings-routing-only-osc = Brug kun OSC
settings-routing-keep-both = Behold begge udgange
settings-osc-vrchat-network = Netværksporte
settings-osc-vrchat-network-port_in =
    .label = Port ind
    .placeholder = Port ind (standard: 9001)
settings-osc-vrchat-network-port_out =
    .label = Port ud
    .placeholder = Port ud (standard: 9000)
settings-osc-vrchat-network-address = Netværksadresse
settings-osc-vrchat-network-address-description-v1 = Vælg hvilken adresse data skal sendes til. Kan efterlades uændret for VRChat.
settings-osc-vrchat-network-address-placeholder = VRChat IP-adresse

## VRChat OSC status
settings-osc-vrchat-status-title = Status
settings-osc-vrchat-status-input = Input
settings-osc-vrchat-status-tracking = Rotation
settings-osc-vrchat-status-output = Output
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Lytter ikke
settings-osc-vrchat-status-input-listening = Lytter på port {$port}
settings-osc-vrchat-status-input-last-data = Seneste data fra VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = Ingen data modtaget fra VRChat endnu.
settings-osc-vrchat-status-tracking-received = Seneste positur modtaget: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat er forbundet, men sender ikke sporingsdata for hoved/håndled. Slå indstillingen for OSC-sporingsdata til i VRChats indstillinger. <OscTrackingLink>Se, hvordan du aktiverer det.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Venter på, at VRChat opretter forbindelse.
settings-osc-vrchat-status-output-idle = Intet mål
settings-osc-vrchat-status-output-waiting = Mål {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Sender til {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Mål {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Seneste frame sendt: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Ingen frame sendt endnu.
settings-osc-vrchat-status-source-manual = manuel
settings-osc-vrchat-status-source-auto = automatisk registreret
settings-osc-vrchat-status-oscquery-disabled = OSCQuery fra
settings-osc-vrchat-status-oscquery-advertising = Annoncerer på port {$port}
settings-osc-vrchat-status-oscquery-searching = Ingen VRChat-klienter fundet endnu.
settings-osc-vrchat-status-oscquery-manual = De manuelle netværksindstillinger er i brug.
settings-osc-vrchat-status-oscquery-discovered-title = Fundne VRChat-klienter:
settings-osc-vrchat-status-oscquery-switch = Skift
settings-osc-vrchat-status-oscquery-active = Aktiv
settings-osc-vrchat-status-network-mode = Netværkstilstand
settings-osc-vrchat-status-network-mode-auto = Automatisk
settings-osc-vrchat-status-network-mode-manual = Manuel
settings-osc-vrchat-status-network-mode-manual_only = Bruges kun, når netværkstilstanden er manuel.
settings-osc-vrchat-status-network-mode-description = Automatisk tilstand finder VRChat via OSCQuery. Manuel tilstand bruger den konfigurerede adresse og porte.
settings-osc-vrchat-status-network-manual-description = Konfigurer den lokale inputport og VRChat OSC-målet manuelt.
settings-osc-vrchat-status-badge-idle = Inaktiv
settings-osc-vrchat-status-badge-listening = Lytter
settings-osc-vrchat-status-badge-ready = Klar
settings-osc-vrchat-status-badge-found = Fundet
settings-osc-vrchat-status-badge-searching = Søger
settings-osc-vrchat-status-badge-disabled = Deaktiveret
settings-osc-vrchat-status-badge-error = Fejl
settings-osc-vrchat-status-badge-received = Modtaget
settings-osc-vrchat-status-badge-not-sent = Ikke sendt
settings-osc-vrchat-status-badge-unknown = Ukendt

## VMC OSC settings
settings-osc-vmc = Virtuel motion capture (VMC)
settings-osc-vmc-description = Skift indstillinger, der er specifikke for VMC-protokollen (Virtual Motion Capture) for at sende { -app-name }s data og modtage data fra andre apps.
settings-mocap-position_group = Position i mocap
settings-mocap-bvh_group = BVH-optagelse
settings-osc-vmc-output_group = VMC-streaming
settings-osc-vmc-network_group = Netværk
settings-osc-vmc-enable = Aktivér VMC
settings-osc-vmc-enable-description = Skift afsendelse og modtagelse af data.
settings-osc-vmc-network = Netværksporte
settings-osc-vmc-network-description = Vælg portene til at lytte og sende data via VMC
settings-osc-vmc-network-port_in =
    .label = Port ind
    .placeholder = Port ind (standard: 39540)
settings-osc-vmc-network-port_out =
    .label = Port ud
    .placeholder = Port ud (standard: 39539)
settings-osc-vmc-network-address = Netværksadresse
settings-osc-vmc-network-address-description = Vælg hvilken adresse du vil sende data på via VMC
settings-osc-vmc-network-address-placeholder = IPv4-adresse
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = VRM-model
settings-osc-vmc-vrm-description = Indlæs en VRM- eller GLB-model for at bruge modellens skeletproportioner i VMC.
settings-osc-vmc-vrm-untitled_model = Unavngiven model
settings-osc-vmc-vrm-file_select = Træk og slip en model, du vil bruge, eller <u>gennemse</u>
settings-osc-vmc-anchor_hip = Forankr ved hofterne
settings-osc-vmc-anchor_hip-description = Holder hofterne på plads, når du streamer siddende. Slå funktionen fra, så hofterne følger dine bevægelser.
settings-osc-vmc-mirror_tracking = Spejlvend sporing
settings-osc-vmc-mirror_tracking-description = Spejlvend sporingen vandret.
settings-osc-vmc-status-input = Input
settings-osc-vmc-status-output = Output
settings-osc-vmc-status-vrm = VRM-model
settings-osc-vmc-status-input-idle = Lytter ikke
settings-osc-vmc-status-input-listening = Lytter på port {$port}
settings-osc-vmc-status-input-last-data = Seneste data modtaget: {$elapsed}.
settings-osc-vmc-status-input-no-data = Ingen data modtaget endnu.
settings-osc-vmc-status-output-idle = Intet mål
settings-osc-vmc-status-output-waiting = Mål {$address}:{$port}, ingen frame sendt endnu
settings-osc-vmc-status-output-sending = Sender til {$address}:{$port}
settings-osc-vmc-status-output-target = Mål {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Seneste frame sendt: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Ingen frame sendt endnu.
settings-osc-vmc-status-vrm-none = Ingen model indlæst, bruger estimerede knogleforskydninger.
settings-osc-vmc-status-vrm-loaded = Model indlæst, bruger dens knogleforskydninger.
settings-osc-vmc-status-title = Status
settings-osc-vmc-status-badge-idle = Inaktiv
settings-osc-vmc-status-badge-listening = Lytter
settings-osc-vmc-status-badge-ready = Klar
settings-osc-vmc-status-badge-disabled = Deaktiveret
settings-osc-vmc-status-badge-error = Fejl

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Ind- og udgangsportene kan ikke være ens!
settings-osc-common-network-port_banned_error = Porten { $port } kan ikke bruges!

## Advanced settings
settings-utils-advanced = Avanceret
settings-utils-advanced-danger_zone = Farezone
settings-utils-advanced-danger_zone-description = Disse handlinger sletter dine indstillinger og kan ikke fortrydes.
settings-utils-advanced-reset-gui = Nulstil GUI-indstillinger
settings-utils-advanced-reset-gui-description = Gendan standardindstillingerne for brugerfladen.
settings-utils-advanced-reset-gui-label = Nulstil GUI
settings-utils-advanced-reset-server = Nulstil sporingsindstillinger
settings-utils-advanced-reset-server-description = Skift tilbage til standardprofilerne, og gendan deres standardsporingsindstillinger.
settings-utils-advanced-reset-server-label = Nulstil sporing
settings-utils-advanced-reset-all = Nulstil alle indstillinger
settings-utils-advanced-reset-all-description = Gendan standardindstillingerne for brugerfladen, og skift tilbage til standardprofilerne med deres standardsporingsindstillinger.
settings-utils-advanced-reset-all-label = Nulstil alt
settings-utils-advanced-reset_warning = <b>Advarsel:</b> Dette nulstiller { $type ->
    [gui] dine GUI-indstillinger
    [server] dine sporingsindstillinger
    *[all] alle dine indstillinger
    } til standardværdierne.{ $type ->
    [gui] {""}
    *[other] {" "}Du bliver skiftet tilbage til standardindstillingerne og brugerprofilerne.
    }
    Er du sikker på, at du vil gøre dette?
settings-utils-advanced-reset_warning-reset = Nulstil indstillinger
settings-utils-advanced-reset_warning-cancel = Annuller
settings-utils-advanced-folders_group = Mapper
settings-utils-advanced-open_data-v1 = Konfigurationsmappe
settings-utils-advanced-open_data-description-v1 = Åbn konfigurationsmappen for { -app-name } i stifinderen, som indeholder konfigurationen
settings-utils-advanced-open_data-label = Åbn mappe
settings-utils-advanced-open_logs = Logmappe
settings-utils-advanced-open_logs-description = Åbn logmappen for { -app-name } i stifinderen, som indeholder appens logs
settings-utils-advanced-open_logs-label = Åbn mappe

## Home Screen
settings-home-list-layout = Layout for trackerliste
settings-home-list-layout-desc = Vælg et af de mulige layouts til startskærmen
settings-home-list-layout-grid = Gitter
settings-home-list-layout-table = Tabel
settings-home-table_columns = Tabelkolonner
settings-home-table_columns-desc = Vælg, hvilke kolonner der vises i trackertabellen
settings-home-table_columns-move_up = Flyt { $column } til venstre
settings-home-table_columns-move_down = Flyt { $column } til højre
settings-home-display_group = Visning
settings-home-tracker_display = Trackerinfo
settings-home-tracker_display-desc = Vælg, hvilke ekstra detaljer der vises på trackere
settings-home-tracker_display-battery_runtime_estimate = Estimeret batteritid
settings-home-tracker_display-battery_voltage = Batterispænding
settings-home-tracker_display-numeric_signal = Numerisk signalstyrke
settings-home-tracker_display-status_details = Detaljer om trackerens status
settings-home-sidebar = Vis højre panel
settings-home-sidebar-desc = Vis panelet med tracking-tjeklisten og 3D-skeletforhåndsvisningen på startskærmen på skrivebordet.
settings-home-sidebar_layout = Layout for højre panel
settings-home-sidebar_layout-desc = Vælg om tjeklisten og 3D-forhåndsvisningen deler panelet ligeligt eller udfylder hele panelet skiftevis.
settings-home-sidebar_layout-split = Opdelt (50/50)
settings-home-sidebar_layout-full = Fuldt panel (udvid aktiv)
settings-home-preview_height = Vis højde i 3D-forhåndsvisning
settings-home-preview_height-desc = Viser mærket med anslået eller stående højde øverst til venstre i 3D-skeletvisningen.

## Tracking Checklist
settings-tracking_checklist-active_steps = Aktive trin
settings-tracking_checklist-active_steps-desc = Vælg, hvilke trin der vises i tjeklisten for sporing. Hvis du slår et trin fra, skjules det, indtil du slår det til igen, i modsætning til Ignorer, som kun gælder for den aktuelle session.

## Setup/onboarding menu
onboarding-skip = Spring opsætning over
onboarding-continue = Fortsæt
onboarding-previous_step = Forrige trin
onboarding-setup_warning = <b>Advarsel:</b> Den indledende opsætning er nødvendig for god tracking,
    det er nødvendigt, hvis det er første gang, du bruger { -app-name }.
onboarding-setup_warning-skip = Spring opsætning over
onboarding-setup_warning-cancel = Fortsæt konfigurationen

## Quiz
onboarding-quiz_continue = Fortsæt
onboarding-quiz_back = Tilbage
onboarding-quiz-slimeset-title = Hvilken type trackere vil du forbinde?
onboarding-quiz-slimeset-official-sets = SlimeVR-trackere
onboarding-quiz-slimeset-thirdparty-sets = Tredjeparts- eller gør-det-selv-trackere
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 og V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi-baseret tracker
onboarding-quiz-slimeset-answer-dongle = Dongle-baseret tracker
onboarding-quiz-usage-title = Hvad bruger du dine trackere til?
onboarding-quiz-usage-description = Hvis du planlægger at bruge { -app-name } til flere formål, kan du ændre de relevante indstillinger senere.
onboarding-quiz-usage-answer-VRC = VR-spil (f.eks. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Mocap og VTubing
onboarding-quiz-runtime-title = Kører du spil via SteamVR eller direkte på selve headsettet (standalone)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Standalone
onboarding-quiz-mocap_preferences-title = Mocap-præferencer
onboarding-quiz-mocap_preferences-desc = Angiv, hvordan du planlægger at bruge { -app-name } til mocap eller VTubing
onboarding-quiz-mocap_preferences-playspace-title = Hvad er dit spilleområde?
onboarding-quiz-mocap_preferences-playspace-desc = Hvis du står op, vil { -app-name } forsøge at spore gåbevægelser i stedet for at fastgøre dig på ét sted.
onboarding-quiz-mocap_preferences-playspace-sitting = Siddende
onboarding-quiz-mocap_preferences-playspace-standing = Stående
onboarding-quiz-mocap_preferences-vrm_model-title = Har du en VRM-model? (Valgfrit)
onboarding-quiz-mocap_preferences-vrm_model-desc = Indlæsning af en VRM-model vil forbedre sporingskvaliteten og kompatibiliteten med programmer, der bruger VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Har du en tracker eller et VR-headset på hovedet?
onboarding-quiz-mocap_preferences-head_tracker-yes = Ja
onboarding-quiz-mocap_preferences-head_tracker-no = Nej
onboarding-quiz-mocap_preferences-head_tracker_location-title = Hvor er din hovedtracker placeret?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Pande
onboarding-quiz-mocap_preferences-head_tracker_location-face = Ansigt

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Gå tilbage
onboarding-wifi_creds-v2 = Trackere, der bruger Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = De fleste trackere (såsom de SlimeVR 1.0-, 1.1- og 1.2-trackere) bruger Wi-Fi til at oprette forbindelse til serveren.
    Brug loginoplysningerne til det Wi-Fi-netværk, din enhed er forbundet til i øjeblikket.
onboarding-wifi_creds-continue = Fortsæt med Wi-Fi
onboarding-wifi_creds-submit = Færdig!
onboarding-wifi_creds-retry = Prøv igen
onboarding-wifi_creds-ssid-label = Wi-Fi-navn
onboarding-wifi_creds-ssid =
    .placeholder = Indtast Wi-Fi-navn
onboarding-wifi_creds-ssid-required = Wi-Fi-navn er påkrævet
onboarding-wifi_creds-ssid-scan =
    .placeholder = Vælg Wi-Fi-netværk
onboarding-wifi_creds-network_band_tip = Trackere kan kun bruge 2,4 GHz Wi-Fi-netværk. Hvis dit netværk ikke vises på listen, skal du sikre dig, at et 2,4 GHz-bånd er aktiveret på din router.
onboarding-wifi_creds-scan_idle = Tilslut en tracker via USB for at scanne efter Wi-Fi-netværk i nærheden.
onboarding-wifi_creds-scanning = Scanner efter Wi-Fi-netværk...
onboarding-wifi_creds-scan_unsupported = Wi-Fi-scanning understøttes endnu ikke på denne trackers firmware. Indtast dit netværksnavn manuelt.
onboarding-wifi_creds-scan_failed = Wi-Fi-scanning mislykkedes på trackeren.
onboarding-wifi_creds-scan_error_no_device = Kunne ikke finde en tracker via USB til at scanne efter Wi-Fi-netværk.
onboarding-wifi_creds-scan_error_no_logs = Kunne ikke læse serielle logfiler fra trackeren under Wi-Fi-scanning.
onboarding-wifi_creds-rescan = Scan igen
onboarding-wifi_creds-enter_manually = Kan du ikke se dit netværk? Indtast det manuelt
onboarding-wifi_creds-use_scanned = Vælg blandt scannede netværk i stedet
onboarding-wifi_creds-password =
    .label = Kodeord
    .placeholder = Indtast din Wi-Fi-adgangskode
onboarding-wifi_creds-dongle-title = Trackere, der bruger en dongle
onboarding-wifi_creds-dongle-description = Hvis dine trackere fulgte med en dongle, skal du bare sætte den i din enhed, så er du klar!
onboarding-wifi_creds-dongle-wip = Denne sektion er under udvikling. Der kommer snart en dedikeret side til at administrere trackere, der forbindes via en dongle.
onboarding-wifi_creds-dongle-continue = Fortsæt med en dongle
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Hardware-adgangsregler til udev ikke fundet
install-info_udev-rules_warning = Adgangsregler via udev er påkrævet for adgang til seriel konsol og dongle-forbindelse. Indsæt følgende kommando i din terminal for at tilføje udev-reglerne.
install-info_udev-rules_modal_button = Tæt
install-info_udev-rules_modal-dont-show-again_checkbox = Vis ikke igen

## Setup start
onboarding-home = Velkommen til { -app-name }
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
onboarding-home-start = Lad os komme i gang!

## Tracker connection setup
onboarding-connect_tracker-title = Tilslut trackere
onboarding-connect_tracker-description = Indtast dit Wi-Fi-netværk nedenfor, og send én gang. Hver tracker, du tilslutter via USB nu eller senere, vil automatisk bruge disse oplysninger.
onboarding-connect_tracker-learn_more = Læs mere
onboarding-connect_tracker-issue-serial = Jeg har problemer med at oprette forbindelse!
onboarding-connect_tracker-usb = USB-tracker
onboarding-connect_tracker-tracker_mac_name = Wi-Fi-tracker ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB-tracker ({ $port })
onboarding-connect_tracker-network_profile-ignore = Jeg har konfigureret min firewall og ved, hvad jeg laver
onboarding-connect_tracker-waiting_first_title = Venter på din første tracker
onboarding-connect_tracker-waiting_first_desc = Tilslut en via USB for at komme i gang.
onboarding-connect_tracker-scan_results_title = Vælg netværk, og indtast adgangskode
onboarding-connect_tracker-scan_results_desc = Indtast dine Wi-Fi-oplysninger til venstre for at forbinde dine trackere.
onboarding-connect_tracker-all_caught_up = Alt er klar. Tilslut flere når som helst
onboarding-connect_tracker-shake_tip = Er du usikker på, hvilken tracker der er hvilken? Ryst en tracker for at se den lyse op på listen.
onboarding-connect_tracker-close = Tæt
onboarding-connect_tracker-connection_status-serial_init = Tilslutter seriel enhed
onboarding-connect_tracker-connection_status-obtaining_mac_address = Henter trackerens MAC-adresse
onboarding-connect_tracker-connection_status-provisioning = Sender Wi-Fi-oplysninger
onboarding-connect_tracker-connection_status-connecting = Forsøger at oprette forbindelse til Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = Leder efter server
onboarding-connect_tracker-connection_status-connection_error = Kan ikke oprette forbindelse til Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Kunne ikke finde serveren
onboarding-connect_tracker-connection_status-done = Tilsluttet serveren
onboarding-connect_tracker-connection_status-no_serial_log = Kunne ikke hente logfiler fra trackeren
onboarding-connect_tracker-connection_status-no_serial_device_found = Kunne ikke finde en tracker via USB
onboarding-connect_tracker-connection_error-desc = Sørg for, at dit Wi-Fi-SSID og din adgangskode er indtastet korrekt, og at dit 2,4 GHz-netværk er aktivt.
onboarding-connect_tracker-could_not_find_server-desc = Trackeren oprettede forbindelse til Wi-Fi, men kunne ikke finde { -app-name }-serveren på dit lokale netværk. Tjek dine firewallindstillinger.
onboarding-connect_serial-error-modal-no_serial_log = Er trackeren tændt?
onboarding-connect_serial-error-modal-no_serial_log-desc = Sørg for, at trackeren er tændt og tilsluttet din computer.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Ingen trackere tilsluttet
    [one] En tracker tilsluttet
    *[other] { $amount } trackere tilsluttet
    }
onboarding-connect_tracker-setting_up = Konfigurerer ({ $amount })
onboarding-connect_tracker-next = Jeg har tilsluttet alle mine trackere

## Tracker assignment setup
onboarding-assign_trackers-title = Tildel trackere
onboarding-assign_trackers-description = Lad os vælge, hvor hver tracker skal sidde. Klik på et sted på kroppen, hvor du vil placere en tracker.
onboarding-assign_trackers-drag_description = Klik på en kropsdel for at tildele en tracker. Træk den til en ledig plads for at flytte den eller over på en anden tracker for at bytte plads.
onboarding-assign_trackers-reset_assignments = Nulstil alle tildelinger

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } af en tracker tildelt
    *[other] { $assigned } af { $trackers } trackere tildelt
    }
onboarding-assign_trackers-all_assigned-title = Alle trackere er tildelt!
onboarding-assign_trackers-all_assigned-description = Du er klar til at gå videre til næste trin
onboarding-assign_trackers-no_trackers-title = Ingen trackere forbundet
onboarding-assign_trackers-no_trackers-description = Forbind en tracker for at begynde at tildele den til en kropsdel
onboarding-assign_trackers-no_trackers-connect = Forbind trackere
onboarding-assign_trackers-show_all = Vis alle kropsdele
onboarding-assign_trackers-show_all-short = Vis alle dele
onboarding-assign_trackers-tap_modal-title = Tryk for at tildele
onboarding-assign_trackers-tap_modal-description = Bank to gange på den tracker, du vil tildele, eller tryk én gang på dens knap. Du kan også trække en tracker fra listen i stedet.
onboarding-assign_trackers-tap_modal-cancel = Annuller
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] 1 tracker tilbage at tildele
    *[other] { $remaining } trackere tilbage at tildele
    }
onboarding-assign_trackers-mobile-idle_hint = Tryk på et sted på kroppen, eller åbn listen nedenfor
onboarding-assign_trackers-mobile-idle_hint-open = Vælg en tracker, og tryk derefter på dens placering på kroppen
onboarding-assign_trackers-mobile-choose_tracker = Vælg en tracker til { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Eller dobbeltbank på den på din krop
onboarding-assign_trackers-mobile-choose_tracker-current = Aktuelt { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Vælg en placering til { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Tryk på et sted på kroppen ovenfor
onboarding-assign_trackers-mobile-unassign = Fjern tildeling for { $part }
onboarding-assign_trackers-role-controller = Controller
onboarding-assign_trackers-role-fallback = Reserve
onboarding-assign_trackers-tab-body = Krop
onboarding-assign_trackers-tab-fingers = Fingre
onboarding-assign_trackers-tab-toes = Tæer
onboarding-assign_trackers-side-right = Højre
onboarding-assign_trackers-side-left = Venstre

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Kropsside

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Spejlvendt visning
onboarding-assign_trackers-finger-thumb = Tommelfinger
onboarding-assign_trackers-finger-index = Pegefinger
onboarding-assign_trackers-finger-middle = Langfinger
onboarding-assign_trackers-finger-ring = Ringfinger
onboarding-assign_trackers-finger-little = Lillefinger
onboarding-assign_trackers-toes-middle = Midterste tæer
onboarding-assign_trackers-toe-big = Storetå
onboarding-assign_trackers-toe-index = Anden tå
onboarding-assign_trackers-toe-middle = Midterste tå
onboarding-assign_trackers-toe-ring = Fjerde tå
onboarding-assign_trackers-toe-little = Lilletå
onboarding-assign_trackers-joint-distal = Distal
onboarding-assign_trackers-joint-intermediate = Medial
onboarding-assign_trackers-joint-proximal = Proksimal
onboarding-assign_trackers-joint-metacarpal = Metakarpal

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part } er tildelt, men du skal også tildele { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } mangler stadig en tracker
    *[other] { $parts } mangler stadig trackere
    }

## Tracker mounting method choose
onboarding-choose_mounting = Hvilken monteringskalibreringsmetode vil du bruge?

# Multiline text
onboarding-choose_mounting-description = Monteringsretning korrigerer for, hvordan trackerne er placeret på din krop.

## Mounting method
mounting_method_modal-title = Hvordan vil du kalibrere dine trackere?
mounting_method_modal-description = Monteringsretning korrigerer for, hvordan trackerne er placeret på din krop. Du kan ændre dette senere i indstillingerne.

# Italicized text
mounting_method-preparation = Stå oprejst, og foretag en fuld nulstilling før kalibrering med skridt eller positur.
mounting_method-recommended = Anbefalet
mounting_method-select = Vælg
mounting_method-step = Skridtmontering
mounting_method-step-description = Start med et skridt fremad. Ved guidet kalibrering kan du blive bedt om at lave flere bevægelser.
mounting_method-step-needs_positional_head = Kræver et headset eller en tracker med positionssporing.
mounting_method-pose = Positurmontering
mounting_method-pose-description = Hold en skistilling for at kalibrere dine trackere.
mounting_method-manual = Manuel montering
mounting_method-manual-description = Vælg monteringsretningen manuelt for hver tracker.

## Tracker step mounting setup
onboarding-step_mounting-title = Kalibrering af skridtmontering
onboarding-step_mounting-description = For at dine trackere kan fungere, skal vi tildele dem en monteringsretning, så de passer til deres fysiske placering på din krop.
onboarding-step_mounting-step-title = Kalibrering af skridtmontering
onboarding-step_mounting-step-0 = 1. Tryk på knappen "Monteringskalibrering".
onboarding-step_mounting-step-1 = 2. Tag et skridt lige frem med venstre fod, og før højre fod op på linje med den venstre. Stå stille med ret ryg, fødderne i hoftebredde og armene ned langs siden.

## Step mounting calibration
step_mounting-title = Kalibrering af skridtmontering

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Tag et skridt lige frem med venstre fod, og før højre fod op på linje med den venstre. Stå stille med ret ryg, fødderne i hoftebredde og armene ned langs siden.
step_mounting-instructions-RECORDING = Hold dig i ro, når du er stoppet — vi optager stadig.
step_mounting-instructions-NEED_MORE_MOVEMENT = Følg den næste bevægelse, der vises. Ret dig op igen med armene ned langs siden, og stå stille.
step_mounting-instructions-PROCESSING = Vent et øjeblik, beregner din monteringsforskydning...
step_mounting-status-WAITING_FOR_MOVEMENT = Venter på bevægelse...
step_mounting-status-RECORDING = Optager dit skridt...
step_mounting-status-NEED_MORE_MOVEMENT = Tag et skridt mere, eller træd tilbage...
step_mounting-status-PROCESSING = Behandler...
step_mounting-status-DONE = Færdig!
step_mounting-status-ERROR_NO_DATA = Kunne ikke registrere nogen bevægelse. Prøv igen.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Bevægelserne viste forskellige retninger. Følg den viste bevægelse uden at dreje dig, ret dig op igen, og prøv igen.
step_mounting-status-ERROR_TIMEOUT = Tiden udløb under venten på bevægelse. Prøv igen.
step_mounting-cancel = Annuller
step_mounting-close = Luk
step_mounting-recording = De seneste 8 sensoroptagelser gemmes på denne enhed. Se efter step-*.tsv i logmappen.
step_mounting-open-error = Kunne ikke åbne logmappen.
step_mounting-next = Næste trin
step_mounting-retry = Prøv igen
step_mounting-intro = Kalibrer trackernes retning med ét skridt frem. Hvis der mangler målinger, får du vist én ekstra bevægelse ad gangen.
step_mounting-quick-intro = Se lige frem, og stå stille indtil startsignalet (en tone, hvis lyden er slået til). Tag et skridt lige frem med venstre fod, og før højre fod op på linje med den venstre. Stå stille med ret ryg, fødderne i hoftebredde og armene ned langs siden. Du behøver ikke bevæge dig mere.
step_mounting-quick-partial = Kun trackere uden brugbare data beholdt deres indstilling. Prøv »Guidet« i indstillingerne.
step_mounting-space = Gør plads til at tage et behageligt skridt og løfte armene. Bliv inden for headsettets sporingsområde.
step_mounting-stance = Stå oprejst med fødderne parallelt i hoftebredde og armene afslappet ned langs siden. Se lige frem, og stå stille, indtil du får besked på at bevæge dig.
step_mounting-ready = Klar til at starte. Bliv stående i denne stilling, når du trykker på Start.
step_mounting-checking = Tjekker, om trackere og headset er klar…
step_mounting-keep-facing = Bliv ved med at se i samme retning. Drej ikke hovedet for at se på skærmen, mens du bevæger dig.
step_mounting-prepare-next = Næste bevægelse
step_mounting-prepare-repeat = Den sidste bevægelse var utydelig. Gør dig klar til at gentage den.
step_mounting-countdown = Stå stille. Starter om { $seconds } s
step_mounting-start-now = Start nu
step_mounting-repeat-now = Gentag bevægelsen nu
step_mounting-motion-Stand-title = Stå stille med ret ryg
step_mounting-motion-Stand-description = Hold begge fødder fladt på gulvet og parallelt i hoftebredde. Lad armene hænge ned langs siden, og se lige frem. Vent med at bevæge dig, til du får næste besked.
step_mounting-motion-Step-title = Tag ét behageligt skridt
step_mounting-motion-Step-description = Tag et skridt lige frem med venstre fod, og før højre fod op på linje med den venstre. Stå stille med ret ryg, fødderne i hoftebredde og armene ned langs siden.
step_mounting-side-warning = Højre side bevægede sig først. Hvis du trådte frem med venstre fod først, så tjek disse tildelinger.
step_mounting-side-arm = Byt side, hvis det gentager sig ved næste skridt
step_mounting-side-disarm = Annuller automatisk ombytning
step_mounting-side-swapped = Venstre og højre er byttet om. Foretag en fuld nulstilling, og kalibrer igen.
step_mounting-side-undo = Fortryd ombytning
step_mounting-motion-Step-again = Skridtet var for kort til at måle. Tag endnu et behageligt skridt frem eller tilbage uden at vende dig, hvis det er sikkert. Stil fødderne på linje, og stå stille.
step_mounting-motion-Bend-title = Bøj let i knæene
step_mounting-motion-Bend-description = Stå stille med armene ned langs siden. Bøj let i knæene, så knæskallerne kommer frem over tæerne. Hold hælene i gulvet. Ret dig op igen, og stå stille et øjeblik.
step_mounting-shin-weak = Skinnebenets retning er uklar
step_mounting-shin-next-run = Se lige frem, næste gang du kalibrerer. Stå stille med ret ryg før og efter knæbøjningen. Før knæene frem over tæerne, og hold hælene i gulvet.
step_mounting-motion-Heels-title = Løft og sænk hælene
step_mounting-motion-Heels-description = Hold tæerne i gulvet. Løft langsomt begge hæle én gang, hold en kort pause, og sænk dem samtidig. Stå stille et sekund, og vent på næste besked.
step_mounting-motion-Arms-title = Løft begge strakte arme lige frem
step_mounting-arm-stance = Hold armene ned langs siden og håndleddene lige under nulstillingen og skridtet. Undgå at svinge med armene.
step_mounting-motion-Arms-description = Hold håndleddene lige. Løft begge strakte arme lige frem til skulderhøjde, ikke ud til siderne. Sænk armene ned langs siden, og stå stille.
step_mounting-motion-Lean-title = Læn overkroppen frem
step_mounting-motion-Lean-description = Hold fødderne fladt på gulvet. Bøj frem i hofterne uden at dreje overkroppen. Ret dig helt op igen med armene ned langs siden, og stå stille.
step_mounting-replay = Vis bevægelsen igen
step_mounting-body-progress = Kropsdele klar: { $ready } af { $total }
step_mounting-body-results = Resultater for hver kropsdel
step_mounting-issue-Pending = Venter på den viste bevægelse
step_mounting-issue-Missing = Ingen nye målinger. Tilslut denne tracker igen
step_mounting-issue-Gap = For få målinger i træk
step_mounting-issue-Moving = Ret dig op igen, og stå stille
step_mounting-issue-Weak = Retningen er uklar
step_mounting-issue-Inconsistent = Målingerne viser forskellige retninger
step_mounting-issue-Ready = Klar. Gemt til denne kalibrering
step_mounting-issue-Applied = Anvendt
step_mounting-issue-AppliedEstimate = Anvendt (skøn)
step_mounting-issue-Unavailable = Ikke anvendt. Trackeren eller tildelingen er ændret
step_mounting-unapplied-Pending = Uændret. Bevægelsen blev ikke fuldført
step_mounting-unapplied-Missing = Uændret. Ingen nye målinger fra trackeren
step_mounting-unapplied-Gap = Uændret. For få sammenhængende målinger
step_mounting-unapplied-Moving = Uændret. Du stod ikke stille og oprejst til sidst
step_mounting-unapplied-Weak = Uændret. Retningen var uklar
step_mounting-unapplied-Inconsistent = Uændret. Målingerne viste forskellige retninger
step_mounting-unapplied-Ready = Skønnet er klar, men ikke anvendt
step_mounting-unapplied-Unavailable = Uændret. Trackeren eller tildelingen er ændret
step_mounting-result-applied = Monteringskalibreringen blev anvendt på { $applied } af { $total } kropsdele.
step_mounting-result-partial = Monteringskalibreringen blev anvendt på { $applied } af { $total } kropsdele. Resten er uændrede.
step_mounting-result-none = Ingen monteringsindstillinger blev ændret. Tjek de berørte kropsdele, og start igen.
step_mounting-verify-title = Tjek resultatet
step_mounting-verify-description = Løft først venstre knæ og derefter højre. Tjek, at begge knæ peger fremad. Løft tæerne på én fod ad gangen. Hvis den modsatte side af modellen bevæger sig, så tjek tildelingerne, før du kalibrerer igen.
step_mounting-verify-arms = Løft først venstre arm og derefter højre. Tjek, at samme arm og hånd bevæger sig på modellen. Hvis den anden side bevæger sig, så tjek tildelingerne for arme og hænder.
step_mounting-start-new = Start ny kalibrering
step_mounting-error-start = Kunne ikke starte monteringskalibreringen.
step_mounting-error-cancel = Kunne ikke annullere monteringskalibreringen.
step_mounting-error-reset = Kunne ikke udføre en fuld nulstilling.
step_mounting-error-directions = Bevægelserne viste forskellige retninger. Følg den viste bevægelse uden at dreje dig, ret dig op igen, og prøv igen.
step_mounting-status-ERROR_HEAD_TRACKING = Sporingen af headsettet ændrede sig eller stoppede. Bliv inden for sporingsområdet, vent på stabil sporing, og start igen. Ingen monteringsindstillinger blev ændret.
overlay-repeat-motion = Gentag bevægelsen
overlay-retry-unapplied = Mål det manglende igen
overlay-details = Detaljer
overlay-next = Næste
overlay-previous = Forrige
overlay-saving = Gemmer kalibreringen…
overlay-save-failed = Kunne ikke gemme kalibreringen.
overlay-input-unavailable = Controllerne er ikke tilgængelige. Brug skrivebordet.
overlay-display = Visning
overlay-low-battery = Lavt batteriniveau
overlay-pin = Fastgør i rummet
overlay-unpin = Følg hovedet
overlay-drag = Peg på det svævende panels titel, og hold aftrækkeren inde for at flytte det.
overlay-distance = Afstand
overlay-height = Højde
overlay-size = Størrelse
overlay-opacity = Opacitet
overlay-defaults = Standardværdier
overlay-display-error = Kunne ikke gemme visningsindstillingerne.
overlay-action-error = Handlingen er ikke tilgængelig. Tjek dine enheder.
overlay-swap-armed = Gentag skridtet for at bekræfte, at venstre og højre skal byttes om.
overlay-back = Tilbage
overlay-paused = Måling sat på pause
overlay-pause = Sæt måling på pause
overlay-resume = Genoptag måling
overlay-retry-save = Prøv at gemme igen
overlay-height-calibration = Mål højde
settings-general-step_mounting_algorithm = Algoritme til skridtmontering
settings-general-step_mounting_algorithm-description = Vælg, hvordan skridtmontering estimerer trackerens retning ud fra dit skridt.
settings-general-step_mounting_algorithm-enhanced = Guidet
settings-general-step_mounting_algorithm-enhanced-description = Bruger både skridtets forskydning og trackernes rotation. Beder kun om ekstra bevægelser, hvis retningen er uklar.
settings-general-step_mounting_algorithm-quick = Hurtigt skridt
settings-general-step_mounting_algorithm-quick-description = Ét skridt er nok. Den anslåede retning for hver tracker bruges, selv når skønnet er usikkert.
settings-general-step_mounting_algorithm-quick-warning = Hurtigt skridt kan give mindre præcise resultater.
settings-general-step_mounting_algorithm-classic = Klassisk
settings-general-step_mounting_algorithm-classic-description = Svarer til upstream SlimeVR: dobbeltintegrerer acceleration over et vindue på mindst 3 s og sammenligner forskydningen mellem start- og slutpunkt.
settings-general-fk_settings-constraint_mode = Profil for ledbegrænsning
settings-general-fk_settings-constraint_mode-description = Vælg mellem afkoblet anatomisk begrænsning og upstream SlimeVR-begrænsningskegler til A/B-sammenligning.
settings-general-fk_settings-constraint_mode-anatomical = Forbedret (Anatomisk)
settings-general-fk_settings-constraint_mode-anatomical-description = Afkobler anklens drejning (yaw) fra inversion/eversion, kobler knævridning til fleksion, adskiller albuens sidebøjning fra underarmens rotation og genbegrænser fødderne efter IK.
settings-general-fk_settings-constraint_mode-classic = Klassisk
settings-general-fk_settings-constraint_mode-classic-description = Matcher upstream SlimeVR-begrænsningskegler (55° ankelkegle, 65° knækegle, ingen genbegrænsning af ankel efter IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Manuel montering
onboarding-manual_mounting-description = Klik på hver tracker og vælg hvilken vej de er monteret
onboarding-manual_mounting-next = Næste trin
onboarding-manual_mounting-automatic-title = Automatisk monteret
onboarding-manual_mounting-automatic-description = En monteringskalibrering har indstillet disse. Vælg en for at indstille dens retning manuelt.
onboarding-manual_mounting-assign_link-title = Mangler der en tracker?
onboarding-manual_mounting-assign_link-description = Kun trackere, der er tildelt en kropsdel, vises her

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Montage Kalibrering
onboarding-automatic_mounting-description = For at dine trackere kan fungere, skal vi tildele dem en monteringsretning, så de stemmer overens med, hvordan dine trackere sidder fysisk.
onboarding-automatic_mounting-manual_mounting = Manuel montering
onboarding-automatic_mounting-next = Næste trin
onboarding-automatic_mounting-prev_step = Forrige trin
onboarding-automatic_mounting-done-title = Monteringsretninger kalibreret.
onboarding-automatic_mounting-done-description = Din monteringskalibrering er fuldført!
onboarding-automatic_mounting-done-restart = Prøv igen
onboarding-automatic_mounting-mounting_reset-title = Montage Kalibrering
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Gå ned i en "ski"-stilling med bøjede ben og overkroppen lænet fremad{ $feet ->
    [tiptoe] , mens du står på tæer
    *[flat] { "" }
    }. { $arms ->
    [forward] Stræk armene lige frem foran dig.
    [tpose_up] Stræk armene ud til siderne i 90 grader.
    [tpose_down] Lad armene hænge ned langs siderne.
    *[back] Hold armene bøjede.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Tryk på knappen "Monteringskalibrering", og vent 3 sekunder, før trackernes monteringsretninger nulstilles.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Stå på tæer med begge fødder pegende lige frem. Alternativt kan du gøre det siddende på en stol.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Tryk på knappen "Fodkalibrering", og vent 3 sekunder, før trackernes monteringsretninger nulstilles.
onboarding-automatic_mounting-preparation-title = Forberedelse
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Tryk på knappen "Fuld nulstilling".
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Stå oprejst med armene ned langs siderne. Sørg for at kigge lige frem.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Hold stillingen, indtil timeren på 3 sekunder er udløbet.
onboarding-automatic_mounting-preparation-v2-done = Det ser ud til, at du allerede har udført en fuld nulstilling for nylig!
onboarding-automatic_mounting-preparation-example-front = Stå oprejst med parallelle ben, armene langs siderne, og kig lige frem.
onboarding-automatic_mounting-preparation-example-side = Set fra siden skal du stå ret og ikke læne dig.
onboarding-automatic_mounting-preparation-example-wrong = Spred ikke benene eller armene.
onboarding-automatic_mounting-return-home = Færdig

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Gå tilbage til skalerede proportioner
onboarding-manual_proportions-fine_tuning_button = Finjuster proportioner automatisk
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Tilslut venligst et VR-headset for at bruge automatisk finjustering
onboarding-manual_proportions-arms_from_controllers = Indstil arme ud fra controllere
onboarding-manual_proportions-arms_from_controllers-tip = Stræk armene lige ud mens du holder dine controllere inden nedtællingen slutter for at indstille over- og underarmslængde.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Tilslut et VR-headset og mindst én sporet controller for at måle armlængden.
onboarding-manual_proportions-export = Eksportér proportioner
onboarding-manual_proportions-import = Importér proportioner
onboarding-manual_proportions-normal_increment = Normalt trin
onboarding-manual_proportions-precise_increment = Præcist trin
onboarding-manual_proportions-grouped_proportions = Grupperede proportioner
onboarding-manual_proportions-all_proportions = Alle proportioner
onboarding-manual_proportions-estimated_height = Estimeret brugerhøjde

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Gå tilbage til manuelle proportioner
onboarding-automatic_proportions-title = Mål din krop
onboarding-automatic_proportions-description = For at dine trackere kan fungere, skal vi kende længden på dine knogler. Denne korte kalibrering måler det for dig.
onboarding-automatic_proportions-prev_step = Forrige trin
onboarding-automatic_proportions-put_trackers_on-title = Tag dine trackere på
onboarding-automatic_proportions-put_trackers_on-description = Til at kalibrere dine proportioner bruger vi de trackere, du lige har tildelt. Tag alle dine trackere på – du kan se, hvilke der hører til hvor, på figuren til højre.
onboarding-automatic_proportions-put_trackers_on-next = Jeg har alle mine trackere på
onboarding-automatic_proportions-requirements-title = Krav

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Du har mindst nok trackere til at spore dine fødder (typisk 5 trackere).
    Du har tændt for og taget dine trackere og dit headset på.
    Dine trackere og dit headset er forbundet til { -app-name }-serveren og fungerer korrekt (f.eks. ingen hakken, afbrydelser osv.).
    Dit headset sender positionsdata til { -app-name }-serveren (det betyder typisk, at SteamVR kører og er forbundet til { -app-name } via SteamVR-driveren fra SlimeVR).
    Din sporing fungerer og afspejler dine bevægelser præcist (f.eks. har du udført en fuld nulstilling, og de bevæger sig i den rigtige retning, når du sparker, bøjer dig frem, sidder osv.).
onboarding-automatic_proportions-requirements-next = Jeg har læst kravene
onboarding-automatic_proportions-start_recording-title = Gør dig klar til at bevæge dig
onboarding-automatic_proportions-start_recording-description = Vi skal nu optage nogle bestemte stillinger og bevægelser. De bliver vist på næste skærmbillede. Vær klar til at starte, når du trykker på knappen!
onboarding-automatic_proportions-start_recording-next = Start optagelse
onboarding-automatic_proportions-recording-title = OPTAGER
onboarding-automatic_proportions-recording-description-p0 = Optagelse i gang...
onboarding-automatic_proportions-recording-description-p1 = Foretag de bevægelser, der er vist nedenfor:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Stå helt ret og rul hovedet i en cirkel.
    Bøj ryggen fremad og gå ned i hug. Mens du sidder på hug, kig til venstre og derefter til højre.
    Drej overkroppen til venstre (mod uret), og ræk derefter ned mod gulvet.
    Drej overkroppen til højre (med uret), og ræk derefter ned mod gulvet.
    Drej hofterne i en cirkelbevægelse, som om du bruger en hulahopring.
    Hvis der er tid tilbage af optagelsen, kan du gentage disse trin, indtil den er færdig.
onboarding-automatic_proportions-recording-processing = Behandler resultatet

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] { $time } sekund tilbage
    *[other] { $time } sekunder tilbage
    }
onboarding-automatic_proportions-verify_results-title = Bekræft resultater
onboarding-automatic_proportions-verify_results-description = Tjek resultaterne nedenfor, ser de korrekte ud?
onboarding-automatic_proportions-verify_results-results = Optagelsesresultater
onboarding-automatic_proportions-verify_results-processing = Behandler resultatet
onboarding-automatic_proportions-verify_results-redo = prøv igen
onboarding-automatic_proportions-verify_results-confirm = De er korrekte
onboarding-automatic_proportions-done-title = Krop målt og gemt.
onboarding-automatic_proportions-done-description = Kalibreringen af dine kropsproportioner er fuldført!
onboarding-automatic_proportions-error_modal-v2 = <b>Advarsel:</b> Der opstod en fejl under estimeringen af proportioner!
    Dette skyldes sandsynligvis en fejl i monteringskalibreringen. Sørg for, at din sporing fungerer korrekt, før du prøver igen.
    <docs>Se dokumentationen</docs>, eller bliv medlem af vores <discord>Discord</discord> for at få hjælp ^_^
onboarding-automatic_proportions-error_modal-confirm = Forstået!
onboarding-automatic_proportions-smol_warning = Din indstillede højde på { $height } er mindre end den mindste tilladte højde på { $minHeight }.
    <b>Foretag venligst målingerne igen, og sørg for, at de er korrekte.</b>
onboarding-automatic_proportions-smol_warning-cancel = Gå tilbage

## User height calibration
onboarding-user_height-title = Hvad er din højde?
onboarding-user_height-need_head_tracker = Et headset og controllere med positionssporing er påkrævet for at udføre kalibreringen.
onboarding-user_height-calculate = Beregn min højde automatisk
onboarding-user_height-error_bounds = Indtastningen er for høj eller for lav
onboarding-user_height-error_format = Forkert indtastningsformat
onboarding-user_height-next_step = Fortsæt og gem
onboarding-user_height-manual-proportions = Manuelle proportioner
onboarding-user_height-calibration-title = Kalibreringsstatus
onboarding-user_height-calibration-RECORDING_FLOOR = Lad én controller hvile på gulvet i et halvt sekund. Vent på signalet til at rejse dig.
onboarding-user_height-calibration-WAITING_FOR_RISE = Rejs dig langsomt, og se derefter lige frem.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Rejs dig op igen, og kig lige frem
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Sørg for, at dit hoved holdes vandret
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Kig ikke ned på gulvet
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Kig ikke for højt op
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Controlleren peger opad. Læg den fladt på gulvet, eller lad spidsen hvile på gulvet.
onboarding-user_height-calibration-RECORDING_HEIGHT = Stå stille med ret ryg i ét sekund.
onboarding-user_height-calibration-DONE = Fuldført!
onboarding-user_height-calibration-ERROR_TIMEOUT = Tiden til målingen er udløbet. Tjek gulvniveauet i VR og sporingen af headset og controller, og prøv igen.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Den registrerede brugerhøjde er for høj, prøv igen.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Den registrerede brugerhøjde er for lav. Sørg for at stå ret og kigge lige frem i slutningen af kalibreringen.
onboarding-user_height-calibration-error = Kalibrering mislykkedes
onboarding-user_height-manual-tip = Mens du justerer din højde, kan du prøve forskellige stillinger og se, hvordan skelettet passer til din krop.
onboarding-user_height-reset-warning = <b>Advarsel:</b> Dette nulstiller dine proportioner, så de baseres på din højde.
    Er du sikker på, at du vil gøre dette?

## Home
home-settings = Indstillinger for startside
home-settings-close = Tæt
home-connection_group-wifi = Wi-Fi-trackere
home-connection_group-driver = VR-enheder
home-connection_group-vmc = VMC-trackere
home-connection_group-vrc = VRChat OSC-trackere
home-new_trackers-count =
    { $count ->
    [one] { $count } ny tracker
    *[other] { $count } nye trackere
    }
home-new_trackers-pill = { $count } nye
home-new_trackers-add = Tilføj
home-new_trackers-add_all = Tilføj alle
home-new_trackers-adding = Forbinder…
home-new_trackers-ignore = Ignorer, indtil { -app-name } genstartes
home-new_trackers-official_board = SlimeVR-tracker
home-no_trackers-title = Ingen trackere forbundet
home-no_trackers-description = Forbind en tracker, eller tænd dine eksisterende trackere for at komme i gang
home-no_trackers-connect = Tilslut trackere
home-no_trackers-guide = Se opsætningsvejledning

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Live-telemetri
tracker-connection-dongle_settings = Dongle-indstillinger
tracker-connection-collapse = Skjul gruppe
tracker-connection-expand = Udvid gruppe

## Trackers Still On notification
trackers_still_on-modal-title = Trackere er stadig tændt
trackers_still_on-modal-description = En eller flere trackere er stadig tændt.
    Vil du stadig afslutte { -app-name }?
trackers_still_on-modal-confirm = Afslut { -app-name }
trackers_still_on-modal-cancel = Vent lidt...

## Firmware tool globals
firmware_tool-next_step = Næste trin
firmware_tool-previous_step = Forrige trin
firmware_tool-ok = Ser godt ud
firmware_tool-retry = Prøv igen
firmware_tool-select_all = Vælg alle trackere
firmware_tool-loading = Tilslutter til serveren

## Firmware tool Steps
firmware_tool = DIY-firmwareværktøj
firmware_tool-description = Giver dig mulighed for at konfigurere og flashe dine DIY-trackere
firmware_tool-not_available = Ups, firmwareværktøjet er ikke tilgængeligt i øjeblikket. Kom tilbage senere!
firmware_tool-not_compatible = Firmwareværktøjet er ikke kompatibelt med denne version af serveren. Opdater venligst din server!
firmware_tool-select_source = Vælg den firmware, der skal flashes
firmware_tool-select_source-description = Vælg den firmware, du vil flashe på dit kort
firmware_tool-select_source-error = Kunne ikke indlæse kilder
firmware_tool-select_source-board_type = Korttype
firmware_tool-select_source-firmware = Firmwarekilde
firmware_tool-select_source-version = Firmwareversion
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Udvikling
firmware_tool-select_source-latest = Seneste
firmware_tool-select_source-prerelease = Forhåndsudgivelse
firmware_tool-select_source-not_selected = Ingen kilde valgt
firmware_tool-select_source-no_boards = Ingen tilgængelige kort for denne kilde
firmware_tool-select_source-no_versions = Ingen tilgængelige versioner for denne kilde
firmware_tool-board_defaults = Konfigurer dit kort
firmware_tool-board_defaults-description = Indstil pins eller indstillinger i forhold til din hardware
firmware_tool-board_defaults-add = Tilføj

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Fjern
firmware_tool-board_defaults-reset = Gendan standard
firmware_tool-board_defaults-error-required = Påkrævet felt
firmware_tool-board_defaults-error-format = Ugyldigt format
firmware_tool-board_defaults-error-format-number = Ikke et tal
firmware_tool-flash_method_step = Flash-metode
firmware_tool-flash_method_step-description = Vælg den flash-metode, du vil bruge
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Brug over-the-air-metoden. Din tracker bruger Wi-Fi til at opdatere sin firmware. Virker kun på trackere, der allerede er sat op.
firmware_tool-flash_method_step-ota-info = Vi bruger dine Wi-Fi-loginoplysninger til at flashe trackeren og bekræfte, at alt fungerede korrekt.
    <b>Vi gemmer ikke dine Wi-Fi-loginoplysninger!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Brug et USB-kabel til at opdatere din tracker.
firmware_tool-flashbtn_step = Tryk på boot-knappen
firmware_tool-flashbtn_step-description = Før du går til næste trin, er der et par ting, du skal gøre
firmware_tool-flashbtn_step-board_SLIMEVR = Sluk for trackeren, fjern kabinettet (hvis der er et), tilslut USB-kablet til din computer, og følg derefter de relevante trin for din SlimeVR-kortrevision:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Tænd for trackeren, mens du kortslutter den anden rektangulære FLASH-loddepude fra kanten på oversiden af kortet til mikrocontrollerens metalskjold. Trackerens LED bør give et kort blink.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Tænd for trackeren, mens du kortslutter den runde FLASH-loddepude på oversiden af kortet til mikrocontrollerens metalskjold. Trackerens LED bør give et kort blink.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Tænd for trackeren, mens du trykker FLASH-knappen på oversiden af kortet ned. Trackerens LED bør give et kort blink.
firmware_tool-flashbtn_step-board_OTHER = Før du flasher, skal du sandsynligvis sætte trackeren i bootloader-tilstand.
    Som regel betyder det, at du skal trykke på boot-knappen på kortet, før flash-processen starter.
    Hvis flash-processen får timeout i starten, betyder det sandsynligvis, at trackeren ikke var i bootloader-tilstand.
    Se dit korts flash-vejledning for at finde ud af, hvordan du aktiverer bootloader-tilstand.
firmware_tool-flash_method_ota-title = Flasher via Wi-Fi
firmware_tool-flash_method_ota-devices = Fundne OTA-enheder:
firmware_tool-flash_method_ota-no_devices = Der er ingen kort, der kan opdateres via OTA; sørg for, at du har valgt den rigtige korttype
firmware_tool-flash_method_serial-title = Flasher via USB
firmware_tool-flash_method_serial-wifi = Wi-Fi-loginoplysninger:
firmware_tool-flash_method_serial-devices-label = Fundne serielle enheder:
firmware_tool-flash_method_serial-devices-placeholder = Vælg en seriel enhed
firmware_tool-flash_method_serial-unknown_device = { $name } (ukendt)
firmware_tool-flash_method_serial-no_devices = Der blev ikke fundet nogen kompatible serielle enheder; sørg for, at trackeren er tilsluttet
firmware_tool-build_step = Bygger
firmware_tool-build_step-description = Firmwaren bygges, vent venligst
firmware_tool-flashing_step = Flasher
firmware_tool-flashing_step-description = Dine trackere flashes; følg venligst instruktionerne på skærmen
firmware_tool-flashing_step-warning-v2 = Frakobl eller sluk ikke trackeren under overførslen, medmindre du bliver bedt om det, da det kan gøre dit kort ubrugeligt
firmware_tool-flashing_step-flash_more = Flash flere trackere
firmware_tool-flashing_step-exit = Afslut

## firmware tool build status
firmware_tool-build-QUEUED = Venter på at bygge...
firmware_tool-build-CREATING_BUILD_FOLDER = Opretter build-mappen
firmware_tool-build-DOWNLOADING_SOURCE = Downloader kildekoden
firmware_tool-build-EXTRACTING_SOURCE = Udpakker kildekoden
firmware_tool-build-BUILDING = Bygger firmwaren
firmware_tool-build-SAVING = Gemmer buildet
firmware_tool-build-DONE = Build fuldført
firmware_tool-build-ERROR = Kunne ikke bygge firmwaren

## Firmware update status
firmware_update-status-DOWNLOADING = Downloader firmwaren
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Sluk din tracker og tænd den igen
firmware_update-status-AUTHENTICATING = Godkender med MCU'en
firmware_update-status-UPLOADING = Overfører firmwaren
firmware_update-status-SYNCING_WITH_MCU = Synkroniserer med MCU'en
firmware_update-status-REBOOTING = Anvender opdateringen
firmware_update-status-PROVISIONING = Indstiller Wi-Fi-loginoplysninger
firmware_update-status-DONE = Opdatering fuldført!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Kunne ikke finde enheden
firmware_update-status-ERROR_TIMEOUT = Opdateringsprocessen fik timeout
firmware_update-status-ERROR_DOWNLOAD_FAILED = Kunne ikke downloade firmwaren
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Kunne ikke godkende med MCU'en
firmware_update-status-ERROR_UPLOAD_FAILED = Kunne ikke overføre firmwaren
firmware_update-status-ERROR_PROVISIONING_FAILED = Kunne ikke indstille Wi-Fi-loginoplysningerne
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Opdateringsmetoden understøttes ikke
firmware_update-status-ERROR_UNKNOWN = Ukendt fejl

## Dedicated Firmware Update Page
firmware_update-title = Firmwareopdatering
firmware_update-devices = Tilgængelige enheder
firmware_update-devices-description = Vælg de trackere, du vil opdatere til den nyeste version af SlimeVR-firmware.
firmware_update-no_devices = Sørg for, at de trackere, du vil opdatere, er TÆNDT og forbundet til Wi-Fi!
firmware_update-changelog-title = Opdaterer til { $version }
firmware_update-looking_for_devices = Søger efter enheder at opdatere...
firmware_update-retry = Prøv igen
firmware_update-update = Opdater valgte trackere
firmware_update-exit = Afslut

## Tray Menu
tray_menu-show = Vis
tray_menu-hide = Skjul
tray_menu-quit = Afslut

## First exit modal
tray_or_exit_modal-title = Hvad skal luk-knappen gøre?

# Multiline text
tray_or_exit_modal-description = Vælg, om serveren skal afsluttes eller minimeres til systembakken, når du klikker på luk-knappen.

    Du kan ændre dette senere i grænsefladeindstillingerne!
tray_or_exit_modal-radio-exit = Afslut ved lukning
tray_or_exit_modal-radio-tray = Minimer til systembakken
tray_or_exit_modal-submit = Gem
tray_or_exit_modal-cancel = Annuller

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Advarsler for VRChat-konfiguration
vrc_config-page-desc = Denne side viser status for dine VRChat-indstillinger og hvilke indstillinger der er inkompatible med { -app-name }. Det anbefales stærkt, at du løser alle advarsler, der vises her, for at få den bedste brugeroplevelse med { -app-name }.
vrc_config-page-help = Kan du ikke finde indstillingerne?
vrc_config-page-help-desc = Se vores <a>dokumentation om dette emne!</a>
vrc_config-page-big_menu = Tracking og IK (Stor menu)
vrc_config-page-big_menu-desc = Indstillinger relateret til IK i den store indstillingsmenu
vrc_config-page-wrist_menu = Tracking og IK (Håndledsmenu)
vrc_config-page-wrist_menu-desc = Indstillinger relateret til IK i den lille indstillingsmenu (håndledsmenu)
vrc_config-on = Til
vrc_config-off = Fra
vrc_config-setting_name = Navn på VRChat-indstilling
vrc_config-recommended_value = Anbefalet værdi
vrc_config-current_value = Nuværende værdi
vrc_config-mute = Dæmp advarsel
vrc_config-mute-btn = Dæmp
vrc_config-unmute-btn = Fjern dæmpning
vrc_config-legacy_mode = Brug ældre IK-beregning
vrc_config-disable_shoulder_tracking = Deaktiver skuldertracking
vrc_config-tracker_model = FBT-trackermodel
vrc_config-avatar_measurement_type = Avatarmåling
vrc_config-calibration_visuals = Vis kalibreringsgrafik
vrc_config-user_height = Brugerens reelle højde
vrc_config-spine_mode = FBT-rygsøjletilstand
vrc_config-spine_mode-UNKNOWN = Ukendt
vrc_config-spine_mode-LOCK_HIP = Lås hoften
vrc_config-spine_mode-LOCK_HEAD = Lås hovedet
vrc_config-spine_mode-LOCK_BOTH = Lås begge
vrc_config-tracker_model-UNKNOWN = Ukendt
vrc_config-tracker_model-AXIS = Akse
vrc_config-tracker_model-BOX = Boks
vrc_config-tracker_model-SPHERE = Kugle
vrc_config-tracker_model-SYSTEM = System
vrc_config-avatar_measurement_type-UNKNOWN = Ukendt
vrc_config-avatar_measurement_type-HEIGHT = Højde
vrc_config-avatar_measurement_type-ARM_SPAN = Armspænd

## Error collection consent modal
error_collection_modal-title = Må vi indsamle fejl?
error_collection_modal-subtitle = Deling af fejl hjælper os med at finde og rette fejl hurtigere.
error_collection_modal-change_later = Du kan ændre denne indstilling senere i afsnittet Adfærd på indstillingssiden.
error_collection_modal-confirm = Jeg accepterer
error_collection_modal-cancel = Det ønsker jeg ikke

## Crash screen
crash_screen-title = Noget gik galt
crash_screen-description = Grænsefladen gik ned. Genindlæsning løser det som regel. Hvis du rapporterer dette problem, bedes du inkludere fejl-id'et nedenfor.
crash_screen-event_id = Fejl-id: { $id }
crash_screen-copy = Kopiér fejl-id
crash_screen-reload = Genindlæs

## Tracking checklist section
tracking_checklist = Tjekliste for tracking
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Indstillinger for trackingtjekliste
tracking_checklist-settings-close = Tæt

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Fold tjekliste sammen
tracking_checklist-expand = Udvid tjekliste
tracking_checklist-status-incomplete = Ikke klar endnu
tracking_checklist-status-partial =
    { $count ->
    [one] Du har 1 advarsel!
    *[other] Du har { $count } advarsler!
    }
tracking_checklist-status-complete = Du er klar til at bruge { -app-name }!
tracking_checklist-MOUNTING_METHOD = Vælg en metode til monteringskalibrering
tracking_checklist-MOUNTING_METHOD-desc = Vælg, hvordan dine trackere kalibreres i forhold til, hvordan de er monteret på din krop.
tracking_checklist-MOUNTING_METHOD-settings_desc = Vises, når du endnu ikke har valgt en metode til monteringskalibrering.
tracking_checklist-MOUNTING_CALIBRATION = Udfør en monteringskalibrering
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Vises, når dine trackere trænger til en monteringskalibrering.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Udfør en monteringskalibrering af fødder
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Vises, når dine fodtrackere trænger til en monteringskalibrering.
tracking_checklist-FULL_RESET = Udfør en fuld nulstilling
tracking_checklist-FULL_RESET-desc = Nogle trackere skal nulstilles.
tracking_checklist-FULL_RESET-settings_desc = Vises, når nogle af dine trackere har brug for en fuld nulstilling.
tracking_checklist-STEAMVR_DISCONNECTED = Opret forbindelse til SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR kører ikke, eller du har endnu ikke forbundet dit headset til SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Vises, når SteamVR ikke kører, eller SlimeVR-driveren ikke indlæses.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Driveren er blevet blokeret af SteamVR på grund af et tidligere SteamVR-nedbrud.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Driveren er deaktiveret i SteamVR-indstillingerne.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Driveren er ikke installeret.
tracking_checklist-STEAMVR_DISCONNECTED-open = Start SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Aktiver driver
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Driveren er aktiveret. Start SteamVR manuelt, eller genstart det, hvis det allerede kører.
tracking_checklist-STEAMVR_HANDS_ENABLED = Håndtrackere slået til
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Du har aktiveret virtuelle SteamVR-håndtrackere. Dette vil medføre, at knapinput ikke virker i SteamVR og i spil.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Vises, når dine hænder dirigeres til SteamVR/Monado på en måde, der erstatter input fra dine rigtige controllere.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Deaktiver dem
tracking_checklist-STEAMVR_OSC_TRACKERS = Tjek output via SteamVR og OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = SteamVR-driveren er tilsluttet. Hvis du kun bruger SteamVR-trackere, skal du slå OSC-trackere fra, så trackerne ikke vises to gange i VRChat.
tracking_checklist-STANDABLE_INSTALLED = Standable er installeret
tracking_checklist-STANDABLE_INSTALLED-desc = Standable forårsager ofte trackingproblemer, når det bruges sammen med { -app-name }. Standable bør afinstalleres helt i Steam for at undgå problemer.
    Du skal lukke SteamVR, før du afinstallerer Standable i Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Vises, når Standable er installeret, fordi det ofte forårsager trackingproblemer med { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Kalibrer dine trackere
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Du udførte ikke trackerkalibrering. Lad dine trackere (fremhævet med gult) hvile på en stabil overflade i et par sekunder.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Vises, når dine trackere stadig skal hvile på en stabil overflade for at kalibrere.
tracking_checklist-TRACKER_ERROR = Trackere med fejl
tracking_checklist-TRACKER_ERROR-desc = Nogle af dine trackere har en fejl. Genstart venligst de trackere, der er fremhævet med gult.
tracking_checklist-TRACKER_ERROR-settings_desc = Vises, når en tracker rapporterer en fejl og skal genstartes.
tracking_checklist-VRCHAT_SETTINGS = Konfigurer VRChat-indstillinger
tracking_checklist-VRCHAT_SETTINGS-desc = Du har fejlkonfigurerede VRChat-indstillinger! Dette kan påvirke din tracking negativt.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Vises, når dine VRChat-indstillinger kan forringe din tracking.
tracking_checklist-VRCHAT_SETTINGS-open = Gå til VRChat-advarsler
tracking_checklist-UNASSIGNED_HMD = VR-headset ikke tildelt til hoved
tracking_checklist-UNASSIGNED_HMD-desc = VR-headsettet bør tildeles som hovedtracker.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Vises, når dit VR-headset ikke er tildelt til hovedet.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Skift din netværksprofil
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Din netværksprofil er i øjeblikket indstillet til Offentlig ({ $adapters }).
    Dette anbefales ikke, hvis { -app-name } skal fungere korrekt.
    <PublicFixLink>Se hvordan du retter det her.</PublicFixLink>
    *[other] Nogle af dine netværksadaptere er indstillet til offentlig:
    { $adapters }
    Dette anbefales ikke, hvis { -app-name } skal fungere korrekt.
    <PublicFixLink>Se hvordan du retter det her.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Åbn Kontrolpanel
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Vises, når en netværksadapter er indstillet til Offentlig, hvilket kan forhindre trackere i at oprette forbindelse.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Konfigurer kontinuerlig kalibrering
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Aktiver kontinuerlig kalibrering for at reducere yaw-drift i 6-aksede IMU'er
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Vises, når kontinuerlig kalibrering ikke er aktiveret.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Åbn indstillinger for kontinuerlig kalibrering
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Aktiver VRChat OSC-trackingdata
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat er forbundet, men sender ikke dine hoved- og håndtrackingdata tilbage. Slå indstillingen for OSC-trackingdata til i VRChats indstillinger. <OscTrackingLink>Se hvordan du aktiverer det.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Vises, når VRChat er forbundet, men ikke sender dine hoved- og håndtrackingdata tilbage.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Gå til VRChat OSC-indstillinger
tracking_checklist-ignore = Ignorer
preview-recenter_mocap = Centrer mocap-tilstand igen
preview-disable_render = Deaktiver gengivelse
preview-disabled_render = Gengivelse deaktiveret
preview-render_mode = Skift gengivelsestilstand
preview-reset_camera = Nulstil kamera
preview-tracking = 3D-visning af sporing
preview-camera_controls = Drej visningen med piletasterne, og flyt den med Skift og piletasterne. Zoom med plus og minus. Tryk på Home for at nulstille kameraet.
toolbar-mounting_calibration = Montage Kalibrering
toolbar-mounting_calibration-pick_method = Vælg monteringsmetode
toolbar-mounting_calibration-default = Krop
toolbar-mounting_calibration-feet = Fødder
toolbar-mounting_calibration-toes = Tæer
toolbar-mounting_calibration-fingers = Fingre
toolbar-drift_reset = Driftnulstilling
toolbar-assigned_trackers =
    { $count ->
    [one] { $count } tracker tildelt
    *[other] { $count } trackere tildelt
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] { $count } tracker ikke tildelt
    *[other] { $count } trackere ikke tildelt
    }

## Native app
titlebar-restore = Gendan vindue
navbar-checklist = Tjekliste
navbar-more = Mere
navbar-vr_mode = VR-tilstand
sidebar-skeleton = 3D-skelet
sidebar-skeleton-unavailable = Skeletforhåndsvisning ikke tilgængelig
sidebar-resize = Tilpas bredden på højre panel
settings-sidebar-resize = Tilpas bredden på indstillingsmenuen
proportions-preview-resize = Tilpas bredden på 3D-forhåndsvisningen
sidebar-hide = Skjul højre panel
sidebar-show = Vis højre panel
bvh-save_path = BVH-filsti
home-connection_group-hid = HID-trackere
home-connection_group-dongle = Dongle #{ $id }
home-no_assigned_trackers-title = Ingen tildelte trackere
home-no_assigned_trackers-description = Tildel dine trackere for at vise dem i denne liste.
tracker-table-column-signal = Ping / signalstyrke
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Ingen nyere radiotelemetri
tracker-continuous_calibration-locked = Kontinuerlig kalibrering låst
tracking_checklist-FIRMWARE_UPDATE = Opdater tracker-firmware

## Native settings
settings-section-select = Indstillingsafsnit
settings-host-feature_unavailable = { $feature } er ikke tilgængelig på denne vært.
settings-host-service_unavailable = Denne vært leverer ikke en indstillingstjeneste.
settings-profiles-active_badge = Aktiv
settings-profiles-no_active = Ingen aktiv profil
settings-interface-behavior-start_on_boot = Start, når jeg logger ind
settings-interface-behavior-performance = Ydeevne
settings-interface-behavior-fast_mode = Hurtig tilstand
settings-interface-behavior-fast_mode-description = Opdater live-grænsefladen oftere.
settings-home-trackers = Vis trackere
settings-home-trackers-assigned = Tildelte trackere
settings-home-trackers-all = Alle trackere
settings-keybinds-delay_ms = Forsinkelse (millisekunder)
settings-keybinds-edit = Rediger
settings-keybinds-empty = Ingen genvejshandlinger er registreret.
settings-keybinds-record = Optag genvej
settings-keybinds-unbound = Ikke tilknyttet
settings-tracking-filtering-description = Afbalancer reduceret rysten i forhold til trackingforsinkelse.
settings-tracking-position_constraints = Position og begrænsninger
settings-trackers-calibration_group = Magnetometer og kalibrering
settings-trackers-calibration_mode = Kalibreringstilstand
settings-trackers-drift_compensation = Driftkompensation
settings-value-seconds = { $label } (sekunder)
settings-resets-delays = Forsinkelser for nulstilling
settings-resets-delays-description = Tid til at komme i position før hver nulstilling.
settings-resets-tap = Tryk for at nulstille
settings-resets-tap-description = Aktiver nulstillingsbevægelser på understøttede trackere.
settings-routing-cell-fixed = Fast
settings-routing-cell-na = I/T
settings-routing-output-driver_short = Driver
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Send hoved
settings-osc-vrchat-send_toes = Send tæer
settings-osc-vrchat-use_oscquery = Find med OSCQuery
settings-osc-vmc-avatar-pick = Vælg avatar (.vrm eller .glb)…
settings-osc-vmc-avatar-clear = Ryd avatar
settings-osc-vmc-avatar-none = Ingen VRM-avatar indlæst
vrc_config-badge-matches = Stemmer overens
vrc_config-badge-muted = Dæmpet
vrc_config-badge-review = Til gennemsyn
vrc_config-empty = Ingen indstillinger at kontrollere.
settings-serial-auto = Automatisk
settings-serial-baud = { $baud } baud
settings-serial-connect_tracker = Tilslut en tracker via USB, og vælg dens serielle port.
settings-serial-connection_failed = Seriel forbindelse mislykkedes
settings-serial-device_disconnected = Den valgte tracker blev afbrudt.
settings-serial-device_info = Enhedsoplysninger
settings-serial-factory_reset-confirm = Gendan fabriksindstillinger for { $tracker }?
settings-serial-factory_reset-loss = Trackerens Wi-Fi-oplysninger og kalibrering bliver slettet.
settings-serial-unavailable = Denne vært tilbyder ikke en seriel konsol.
settings-serial-waiting_output = Venter på serielt output.
settings-logs-level-all = Alle niveauer
settings-logs-level-trace = Trace
settings-logs-matches_empty = Ingen logposter matcher det valgte niveau.
settings-logs-unavailable = Logstreaming er ikke tilgængelig på denne vært.
settings-config-title = Konfiguration
settings-config-description = Se den aktuelle konfiguration, eller åbn mappen med dens filer.
settings-config-inspect = Vis rå JSON
settings-config-refresh = Opdater rå JSON
settings-config-hide = Skjul JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Vis { -app-name }
tray-quit = Afslut { -app-name }
tray-tooltip = { -app-name }-server
exit_warning-title = Trackere er stadig tilsluttet
exit_warning-description =
    { $count ->
    [one] 1 tracker er i øjeblikket tilsluttet. Hvis du lukker { -app-name }, stopper tracking.
    *[other] { $count } trackere er i øjeblikket tilsluttet. Hvis du lukker { -app-name }, stopper tracking.
    }
exit_warning-confirm = Afslut alligevel
exit_warning-minimize = Minimer til systembakken
exit_warning-cancel = Annuller
exit_warning-disable = Advar mig ikke igen, når trackere er tilsluttet
settings-continuous_calibration-unavailable = Ikke tilgængelig
settings-continuous_calibration-use_pose = Brug positur
settings-continuous_calibration-reset_pose = Nulstil positur
settings-continuous_calibration-hide_poses = Skjul indstillinger for hvilepositurer
settings-continuous_calibration-loading = Indlæser indstillinger for kontinuerlig kalibrering…
settings-continuous_calibration-settings_unavailable = Indstillinger for kontinuerlig kalibrering er ikke tilgængelige.
settings-continuous_calibration-save_error = Kunne ikke gemme indstillinger for kontinuerlig kalibrering.
settings-continuous_calibration-debug-report = Diagnostikrapport
settings-continuous_calibration-debug-copied = Kopieret
settings-continuous_calibration-debug-copy_requested = Kopiering anmodet
settings-continuous_calibration-debug-copy_failed = Kunne ikke kopiere. Marker rapporten for at kopiere den manuelt.
settings-continuous_calibration-debug-no_corrections = Ingen trackerkorrektioner rapporteret.
settings-continuous_calibration-recorder-get_into_position = Stil dig i position
settings-continuous_calibration-recorder-cancelled = Optagelse af positur blev annulleret.
settings-continuous_calibration-recorder-unavailable = Optagelse af positur er ikke tilgængelig.
settings-continuous_calibration-recorder-already_running = En optagelse af positur er allerede i gang.
settings-continuous_calibration-recorder-start_error = Kunne ikke starte optagelse af positur.
settings-continuous_calibration-recorder-cancel_error = Kunne ikke annullere optagelse af positur.
tracking_checklist-checking = Kontrollerer trackingopsætning…
tracking_checklist-status-checking = Kontrollerer
tracking_checklist-status-clear = Ingen handling nødvendig
tracking_checklist-status-required = Påkrævet
tracking_checklist-status-blocked = Blokeret af et tidligere trin
tracking_checklist-status-warning = Anbefalet
tracking_checklist-muted_session = Ignoreret i denne session
tracking_checklist-muted_permanent = Ignoreret permanent
tracking_checklist-mute_session = Ignorer i denne session
tracking_checklist-mute_permanent = Ignorer permanent
tracking_checklist-muted_steps = Ignorerede trin ({ $count })
tracking_checklist-muted_empty = Ingen ignorerede trin.
tracking_checklist-permanent_unavailable = Permanent ignorering er ikke tilgængelig. Sessionsignoreringer varer, indtil sessionen slutter.
tracking_checklist-error-open_network = Kunne ikke åbne netværksindstillinger.
tracking_checklist-error-run_action = Kunne ikke udføre denne handling.
tracking_checklist-error-save_mute = Kunne ikke gemme denne ignorering i tjeklisten.
vr_mode-unavailable_count = Ikke tilgængelige: { $count }
vr_mode-status_summary = Oversigt over trackerstatus
onboarding-assign_trackers-update_error = Kunne ikke opdatere trackertildelinger.
onboarding-assign_trackers-stale = Trackeren eller den aktive profil blev ændret. Vælg trackeren igen.
onboarding-assign_trackers-replace_title = Erstat trackeren tildelt til { $part }?
onboarding-assign_trackers-replace_desc = { $tracker } vil ikke længere være tildelt.
onboarding-assign_trackers-replace_confirm = Erstat tracker
onboarding-assign_trackers-changed = Den tildelte tracker blev ændret. Vælg kropsdelen igen.
onboarding-assign_trackers-reset_desc = Alle tildelte trackere vil ikke længere være tildelt.
onboarding-save_error = Kunne ikke gemme opsætningen. Prøv igen.
onboarding-confirm_error = Kunne ikke åbne opsætningsbekræftelsen.
onboarding-wifi-unavailable = USB Wi-Fi-klargøring er ikke tilgængelig i denne session.
onboarding-wifi-generic_error = Kunne ikke konfigurere trackeren via USB.
onboarding-wifi-password_min = Indtast mindst 8 bytes, eller lad adgangskoden være tom for et åbent netværk.
calibration-unit-metric = Metrisk (cm)
calibration-unit-imperial = Imperisk (fod, tommer)
calibration-height-measure_vr = Mål i VR
calibration-height-measured = Højde målt og anvendt.
calibration-height-no_progress = Højdekalibrering blev anmodet. Der er endnu ikke rapporteret nogen live-fremdrift.
calibration-height-manual = Indtast højde manuelt
calibration-height-feet = Fod
calibration-height-inches = Tommer
calibration-height-cm = Centimeter
calibration-height-apply = Anvend højde
calibration-height-unavailable = Anvendelse af en indtastet højde er ikke tilgængelig i denne session.
calibration-height-devices_required = For at måle din højde i VR skal du tilslutte et headset og mindst én controller med positionssporing.
calibration-height-replace_title = Erstat brugerdefinerede kropsproportioner?
calibration-height-replace_desc = Skalering efter højde erstatter dine brugerdefinerede knoglelængder med højdebaserede proportioner.
calibration-height-replace_confirm = Erstat proportioner
calibration-height-apply_error = Kunne ikke anvende din højde.
calibration-height-start_error = Kunne ikke starte højdekalibrering.
calibration-height-cancel_error = Kunne ikke annullere højdekalibrering.
calibration-height-standing = Stående kropshøjde
calibration-height-eye = Øjenhøjde i stående stilling
calibration-height-estimated = Anslået
calibration-height-manual_source = Indtastet manuelt
calibration-height-measured_source = Målt i VR
calibration-height-unknown = Ukendt kilde
calibration-height-from_skeleton = Fra skelet
calibration-height-tip = Justeringer gemmes automatisk. Knoglelængderne ændres først, når du skalerer igen.
calibration-height-clear = Ryd stående kropshøjde
calibration-height-save = Gem den viste værdi
calibration-height-scale_standing = Skalér efter stående kropshøjde
calibration-height-scale_eye = Skalér efter øjenhøjde
calibration-height-scale_warning = Knoglelængderne nulstilles ud fra din stående kropshøjde. Målte og manuelt indtastede øjenhøjder ændres ikke.
calibration-height-reset_title = Nulstil knoglelængderne?
calibration-height-eye_saved = Øjenhøjden er målt. Knoglelængderne er uændrede.
calibration-height-skeleton = Skelettets højde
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
calibration-height-adopt_skeleton_eye = Brug skelettets øjenhøjde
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
calibration-autobone-keep_skeleton = Behold skelettets højde
calibration-autobone-keep_desc = Slå dette fra for at anslå øjenhøjden ud fra dine bevægelser. Din stående kropshøjde ændres ikke.
calibration-autobone-eye_updated = Når du vælger »Anvend proportioner«, gemmes en anslået øjenhøjde på { $heightCm } cm.
calibration-autobone-eye_fallback = Der var ikke nok bevægelse til at anslå øjenhøjden, så den er uændret.
calibration-proportions-grouped = Grupperet / forhold
calibration-proportions-precise = Præcise længder
calibration-proportions-adjust_ratios = Juster forhold: { $group }
calibration-proportions-ratios_desc = Ændring af et forhold omfordeler de øvrige længder i denne gruppe uden at ændre dens samlede længde.
calibration-proportions-reset_title = Nulstil kropsproportioner?
calibration-proportions-reset_desc = Dine brugerdefinerede knoglelængder erstattes af standardværdierne for din indstillede højde.
calibration-proportions-reset_button = Nulstil til standardværdier…
calibration-proportions-import = Importer JSON…
calibration-proportions-export = Eksporter JSON…
calibration-proportions-empty = Der er ikke rapporteret nogen kropsmål for den aktive profil.
calibration-proportions-grouped_hint = Juster den samlede længde af en gruppe, eller hvordan dens enkelte dele er fordelt.
calibration-proportions-precise_hint = Indtast individuelle mål i centimeter.
calibration-proportions-editing_unavailable = Redigering af mål er ikke tilgængelig i denne session.
calibration-proportions-save_error = Kunne ikke gemme dette mål.
calibration-proportions-reset_error = Kunne ikke nulstille kropsproportioner.
calibration-proportions-import_error = Kunne ikke importere body-proportions.json.
calibration-proportions-export_error = Kunne ikke eksportere body-proportions.json.
calibration-proportions-export_title = Eksportér kropsproportioner
calibration-proportions-export_format = Eksportformat
calibration-proportions-export_format_current = Nuværende skelet
calibration-proportions-export_format_v21 = v21 (ældre)
calibration-proportions-export_saved = Gemt i { $path }.
calibration-proportions-import_applied = Kropsproportioner anvendt.
calibration-proportions-import_converted = Kropsproportioner er konverteret og anvendt. Ældre forskydninger for hoved, controllere og trackere har ingen tilsvarende værdier; det nuværende skelets geometri bruges i stedet.
calibration-proportions-export_v21_note = v21 samler taljesegmenter og ankelhøjde i de ældre længder. Separate taljeforhold og anklers drejepunkter bevares ikke.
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
calibration-autobone-unavailable_desc = Kompatibilitetslaget i fase 1 af serveromskrivningen kan rapportere tilgængeligheden af AutoBone, men kører ikke AutoBone. Posituroptagelse og fuld optimering over flere epoker er planlagt til fase 2.
calibration-autobone-alternative = Skaler skelettet ud fra din højde, eller juster individuelle mål manuelt.
calibration-autobone-scaled = Skalerede proportioner
calibration-autobone-readiness-title = Trackerparathed
calibration-autobone-intro = Hvis knæene peger forkert, skal du først kalibrere monteringen. Forkert højde kan påvirke resultatet.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Alle påkrævede trackere sender data og er klar til optagelse.
calibration-autobone-readiness-not_ready = AutoBone kræver et aktivt VR-headset eller en hovedtracker (Driver / OSC), en torsotracker samt trackere på både lår og underben. VMC-skeletter er udelukket.
calibration-autobone-readiness-head_pos = Hovedposition
calibration-autobone-readiness-head_rot = Hovedrotation
calibration-autobone-readiness-torso = Torsotracker
calibration-autobone-readiness-legs = Lår og underben
calibration-autobone-readiness-paused = Genoptag sporingen, før du starter AutoBone.
calibration-autobone-readiness-busy = Vent på, at højde- eller monteringskalibreringen bliver færdig først.
calibration-autobone-preserve_height-label = Behold nuværende stående højde
calibration-autobone-preserve_height-desc = Hold som standard din indstillede højde fast. Slå fra for også at lade AutoBone estimere højden, når den optagede bevægelse indsnævrer den tilstrækkeligt.
calibration-autobone-guide-title = Optagelsestrin (40 sekunder)
calibration-autobone-guide-step_1 = 1. Stå oprejst og kig lige frem i 4 sekunder.
calibration-autobone-guide-step_2 = 2. Hold begge fødder fladt på gulvet. Lav en let knæbøjning, ræk skiftevis mod hvert knæ, og lav endnu en knæbøjning.
calibration-autobone-guide-step_3 = 3. Vend tilbage til udgangsstillingen, og stå stille, til tiden er gået.
calibration-autobone-start = Start optagelse
calibration-autobone-recording-title = Optager bevægelse
calibration-autobone-cue-timer = { $seconds } s tilbage
calibration-autobone-recording-knees = Lav to knæbøjninger, så dybt som det føles behageligt. Ret dig op efter hver.
calibration-autobone-recording-left = Drej lidt til venstre, og ræk mod venstre knæ. Ret dig op igen.
calibration-autobone-recording-right = Drej lidt til højre, og ræk mod højre knæ. Ret dig op igen.
calibration-autobone-recording-lower = Sænk hofterne lidt mere, hvis det føles rart, og ret dig op.
calibration-autobone-recording-repeat = Lav to lette knæbøjninger mere. Hold hælene i gulvet.
calibration-autobone-recording-return = Gå tilbage til udgangsstillingen nu. Stå stille, selv hvis du slutter tidligt.
calibration-autobone-recording-phase-startNeutral = Stå oprejst og kig lige frem.
calibration-autobone-recording-phase-endNeutral = Vend tilbage til neutral stilling og stå stille…
calibration-autobone-recording-timer = { $elapsed } / { $total } s
calibration-autobone-recording-frames = { $frames } synkroniserede frames
calibration-autobone-recording-coverage = Hoved ΔY { $hmdCm } cm · Knæbøjning { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Afslut tidligt
calibration-autobone-processing-title = Optimerer kropsproportioner
calibration-autobone-processing-step = Iteration { $step } / { $total } · Ankel-RMS { $rmsCm } cm
calibration-autobone-review-title = Gennemse AutoBone-estimater
calibration-autobone-review-weak = Nogle længder bygger på typiske proportioner eller har nået en grænse. Hvis de ser forkerte ud, så tjek højde og montering, og optag igen.
calibration-autobone-review-subtitle = Mindre glidning viser en bedre tilpasning til denne optagelse. Tjek længderne, før du anvender dem. Profilen er uændret.
calibration-autobone-review-contact = De beregnede ankelpositioner varierede. Hvis fødderne blev på samme sted, så tjek og anvend de nye længder. Hvis du tog et skridt, så optag igen.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Ren FK-fodglidning (denne optagelse)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Estimeret ankelforskydning (model med fast ankelhøjde)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Optagelsesdækning
calibration-autobone-metric-samples-value = { $usable } / { $total } frames · { $bands } rygsøjlesegmenter
calibration-autobone-height-updated = Estimeret stående højde: { $heightCm } cm (gemmes, når du anvender).
calibration-autobone-height-fallback = Stående højde blev holdt uændret, fordi denne optagelse ikke gav tilstrækkelig afgrænsning af øjenhøjden.
calibration-autobone-support-dataDriven = Datadrevet
calibration-autobone-support-bandCoupled = Segmentkoblet
calibration-autobone-support-priorGuided = Priorstyret
calibration-autobone-support-clamped = Begrænset
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Anvend proportioner
calibration-autobone-redo = Optag igen
calibration-autobone-discard = Kassér
calibration-autobone-applied = AutoBone-proportioner anvendt på din profil.
calibration-autobone-retry = Prøv igen
calibration-autobone-dismiss = Luk
calibration-autobone-action_error = Kunne ikke fuldføre den AutoBone-handling.
calibration-autobone-failure-title = AutoBone kunne ikke fuldføres
calibration-autobone-failure-WorkerUnavailable = AutoBone-baggrundsprocessen er ikke tilgængelig.
calibration-autobone-failure-MissingTrackers = Påkrævede hoved-, torso- eller bentrackere holdt op med at sende data under optagelsen.
calibration-autobone-failure-InterruptedByReset = Optagelsen blev afbrudt af en skeletnulstilling.
calibration-autobone-failure-InterruptedByPause = Optagelsen blev afbrudt, fordi sporingen blev sat på pause.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone blev afbrudt, fordi profilindstillinger eller tildelinger blev ændret.
calibration-autobone-failure-SourceChanged = En eller flere trackerkilder ændrede sig eller oprettede forbindelse igen under optagelsen.
calibration-autobone-failure-HmdTrackingUnstable = Headsettets sporing sprang uventet; kontrollér sporingsstabiliteten, og prøv igen.
calibration-autobone-failure-InsufficientData = Der blev ikke optaget nok synkroniserede frames.
calibration-autobone-failure-InsufficientMovement = Der blev ikke registreret nok squat-, knæbøjnings- eller torsobevægelse.
calibration-autobone-failure-HighResidual = De nye længder mindskede ikke forskellen mellem modellen og optagelsen nok. Tjek den angivne højde, og se efter, om remmene sidder rigtigt.
calibration-autobone-failure-FkRegression = Ifølge beregningerne ville fødderne glide mere med de nye længder. Tjek den angivne højde, og se efter, om remmene sidder rigtigt.
calibration-autobone-failure-InfeasibleBounds = Den optagede geometri var i konflikt med fysiske knoglegrænser.
calibration-autobone-failure-NumericalFailure = Optimeringen stødte på ustabile numeriske værdier.
calibration-autobone-failure-Cancelled = AutoBone-kalibreringen blev annulleret.
calibration-autobone-failure-WorkerFailed = AutoBone-baggrundsprocessen fejlede uventet.
calibration-mounting-blocker-full_reset = Stå oprejst, kig lige frem, og kør en fuld nulstilling, før du starter monteringskalibrering.
calibration-mounting-blocker-no_trackers = Tilslut og tildel mindst én aktiv tracker, før du kalibrerer montering.
calibration-mounting-blocker-positional_head = Skridtmontering kræver et headset eller en hovedtracker med positionssporing.
calibration-mounting-auto_hint = Start nedtællingen, og hold positionen, indtil den slutter.
calibration-mounting-fingers = Hold håndleddene lige, og stræk fingrene i forlængelse af underarmene.
calibration-mounting-toes = Hold tæerne fladt mod gulvet uden at krumme dem.
glove_calibration-title = Kalibrering af handsker
glove_calibration-prepare = Udfør først en fuld nulstilling, og kalibrer fingertrackernes montering. Begge trin nedenfor bruger alle hænder, der spores.
glove_calibration-trackers = Tilslut en håndledstracker og mindst én fingertracker på samme hånd. Tjek deres tildelinger og sporingsstatus.
glove_calibration-open-hint = 1 af 2. Åbn hænderne, og stræk fingrene. Hold hænderne i ro, indtil nedtællingen slutter.
glove_calibration-open = Registrer åbne hænder
glove_calibration-fist-hint = 2 af 2. Knyt hænderne, og hold dem knyttede, indtil nedtællingen slutter. Så gemmes kalibreringen.
glove_calibration-fist = Registrer knyttede hænder og gem
glove_calibration-clear-hint = Vil du slette den gemte handskekalibrering for begge hænder i denne profil? Du skal registrere begge stillinger igen.
glove_calibration-clear = Slet kalibrering
glove_calibration-cleared = Handskekalibreringen er slettet.
glove_calibration-saved = Handskekalibreringen er anvendt. Midlertidige trackere beholder den kun i denne session.
glove_calibration-recapture = Registrer de åbne hænder igen. Brug de samme trackere til begge stillinger.
glove_calibration-bend = Du bøjede ikke fingrene nok. Knyt hænderne hårdere, og prøv igen.
calibration-mounting-front = Forfra
calibration-mounting-side = Fra siden
calibration-mounting-feet_detail = Fødder tæt på
calibration-mounting-alignment = Se lige frem. Hold hoftebreddes afstand mellem fødderne og samme afstand mellem knæene. Lad knæene pege i samme retning som tæerne.
calibration-mounting-live = Din stilling
calibration-mounting-step_hint = Stå stille og vend fremad, før du starter. Tag ét skridt lige frem, stop, og stå stille, mens dine tracker-retninger beregnes.
calibration-mounting-step_start = Start skridtmontering
calibration-mounting-step_canceled = Skridtmontering annulleret.
calibration-mounting-step_no_progress = Skridtmontering blev anmodet. Der er endnu ikke rapporteret nogen live-fremdrift.
calibration-mounting-manual-no_orientation = Ingen orientering rapporteret
calibration-mounting-manual-hint = Brug piletasterne, når en retning er i fokus, eller indtast en brugerdefineret vinkel.
calibration-mounting-manual-gamepad_hint = Brug piletasterne eller D-pad til at vælge en retning. Bekræft for at anvende.
calibration-mounting-manual-custom_yaw = Brugerdefineret yaw (grader)
calibration-mounting-manual-apply = Anvend orientering
calibration-mounting-manual-keep = Behold denne retning ved kalibrering med positur eller skridt
calibration-mounting-manual-fixed = Fast retning
calibration-mounting-manual-unfixed = Ikke fastlåst
calibration-mounting-manual-fixed_hint = Kalibrering med positur og skridt springer denne tracker over.
calibration-mounting-manual-unfixed_hint = Kalibrering med positur eller skridt kan opdatere denne retning.
calibration-mounting-manual-assign_first = Tildel denne tracker til en kropsdel for at redigere dens montering.
calibration-mounting-manual-lock_current = Fastlås nuværende retning
calibration-mounting-manual-unlock = Frigiv fast retning
calibration-mounting-manual-unavailable = Ændring af monteringsorientering er ikke tilgængelig i denne session.
calibration-mounting-manual-save_error = Kunne ikke gemme monteringsorienteringen.
calibration-mounting-select_error = Kunne ikke vælge monteringsmetoden.
tracker-detail-unavailable = Trackeren er ikke længere tilgængelig
tracker-detail-hardware_radio = Hardware og radio
tracker-detail-voltage = Batterispænding
tracker-detail-charging = Oplader
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Aktiver brug af magnetometer i Tracker-indstillinger først.
tracker-detail-save_offset = Gem forskydning
tracker-detail-forget_unavailable = Det er ikke muligt at glemme Wi-Fi-enheder.
tracker-detail-extra_unavailable = Yderligere trackerstyringer er ikke tilgængelige.
tracker-detail-info_error = Kunne ikke indlæse trackeroplysninger.
tracker-detail-telemetry_error = Kunne ikke indlæse trackertelemetri.
dongle-detail-unavailable = Donglen er ikke længere tilgængelig
dongle-detail-save_name = Gem navn
dongle-detail-rename_unavailable = Omdøbning af denne dongle er ikke tilgængelig.
dongle-detail-info_error = Kunne ikke indlæse dongleoplysninger.
dongle-detail-paired_unavailable = Oplysninger om parrede trackere er ikke tilgængelige.
dongle-detail-telemetry_error = Kunne ikke indlæse modtagertelemetri.
dongle-detail-tracker_details = Trackerdetaljer
firmware-update-title = Firmwareopdatering
firmware-update-description = Opdater kompatible trackere via Wi-Fi eller USB. Hold dem tændt og tilsluttet, indtil opdateringen er færdig.
firmware-update-unavailable = Firmwareopdateringer er ikke tilgængelige på denne vært.
firmware-update-available = Tilgængelige opdateringer
firmware-update-checking = Søger efter kompatible udgivelser til tilsluttede trackere…
firmware-update-none = Der er ingen kompatible opdateringer tilgængelige for tilsluttede trackere.
firmware-update-local_file = Vælg lokal firmware (.bin)…
firmware-update-local_selected = Valgt image: { $name }
firmware-update-unknown_version = Ukendt version
firmware-update-version_change = { $current } til { $available }
firmware-update-queue_selected = Sæt valgte opdateringer i kø
firmware-update-queue_title = Opdateringskø
firmware-update-retry = Prøv igen
firmware-transport-ota = ESP OTA (TCP-port { $port })
firmware-transport-serial = Seriel ({ $port })
firmware-stage-queued = I kø
firmware-stage-downloading = Downloader firmware
firmware-stage-connecting = Opretter forbindelse
firmware-stage-authenticating = Godkender
firmware-stage-waiting-for-bootloader = Venter på bootloader
firmware-stage-uploading = Uploader
firmware-stage-verifying = Bekræfter firmware
firmware-stage-rebooting = Genstarter tracker
firmware-stage-provisioning = Konfigurerer Wi-Fi
firmware-stage-complete = Fuldført
firmware-stage-failed = Mislykkedes
firmware-tool-intro = Byg eller vælg firmware til din trackers kort og IMU, og flash den derefter via en understøttet forbindelse.
firmware-tool-unavailable = Bygning og flashing af firmware er ikke tilgængelig på denne vært.
firmware-tool-step-configure = Konfigurer
firmware-tool-step-build = Byg
firmware-tool-step-target = Vælg enhed
firmware-tool-step-flash = Flash
firmware-tool-current = (aktuel)
firmware-tool-board_imu = Board og IMU
firmware-tool-loading_sources = Indlæser firmwarekilder…
firmware-tool-reload_sources = Genindlæs firmwarekilder
firmware-tool-no_sources = Ingen firmwarekilder er tilgængelige.
firmware-tool-choose_source = Vælg en firmwarekilde
firmware-tool-choose_board = Vælg dit board
firmware-tool-choose_imu = Vælg en IMU
firmware-tool-build_button = Byg firmware
firmware-tool-select_local_bin = Vælg lokalt .bin-image…
firmware-tool-back_configure = Tilbage til konfiguration
firmware-tool-retry_build = Prøv at bygge igen
firmware-tool-choose_device = Vælg en enhed
firmware-tool-built_image = Bygget image: { $label }
firmware-tool-no_targets = Intet kompatibelt mål fundet. Tilslut dit board via USB, eller tænd en kompatibel OTA-tracker.
firmware-tool-boot_button_hint = Sæt boardet i bootloader-tilstand ved hjælp af dets boot-knap, før du flasher.
firmware-tool-unknown_board_hint = Boardtypen kan ikke registreres via denne port. Kontroller, at det tilsluttede board passer til imaget.
firmware-tool-wifi_after_flash = Konfigurer Wi-Fi efter flashing
firmware-tool-wifi_usb_hint = Legitimationsoplysninger sendes til trackeren via USB, ikke til byggetjenesten.
firmware-tool-keep_powered = Hold enheden tilsluttet strøm og forbundet under flashing.
firmware-tool-change_config = Skift konfiguration
firmware-tool-flash_wifi = Flash via Wi-Fi
firmware-tool-flash_usb = Flash via USB
firmware-tool-retry_flash = Prøv at flashe igen
firmware-tool-build_another = Byg et andet image

# Diagnostic charts

charts-history_window = Historikvindue
charts-now = Nu
charts-no_samples = Ingen målinger i dette vindue
charts-latest_samples = Seneste målinger
charts-seconds_ago = { $seconds } s siden
charts-telemetry_unavailable = Live-telemetri er utilgængelig
charts-telemetry_waiting = Venter på trackertelemetri
charts-receiver_unavailable = Modtagertelemetri er utilgængelig
charts-receiver_waiting = Venter på modtagertelemetri
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Gyroskop / magnetometer
charts-radio_rssi_loss = Radio RSSI / tab
charts-min_max = Min/maks
charts-series_loss = Tab
charts-column_gap = Hul
charts-packet_gaps = Pakkehuller og -tab
charts-no_receiver_history = Ingen modtagerhistorik
charts-no_gaps = Ingen observerede huller i dette vindue
charts-gaps_summary =
    { $count ->
    [one] 1 hul i dette vindue · Korte søjler: forsinket · Høje søjler: tabt
    *[other] { $count } huller i dette vindue · Korte søjler: forsinket · Høje søjler: tabt
    }
charts-packets_dropped = { $count } tabt
charts-no_confirmed_loss = intet bekræftet pakketab
charts-gap_timeline_label = Tidslinje for pakkehuller. Brug piletasterne til at inspicere hændelser.
charts-observed_outage = observeret udfald
tracker-detail-assign_error = Kunne ikke ændre trackertildelingen.
tracker-detail-mag_error = Kunne ikke ændre brugen af magnetometer.
tracker-detail-offset_error = Kunne ikke gemme knogleforskydningen.
tracker-detail-forget_error = Kunne ikke glemme Wi-Fi-trackeren.
tracker-detail-mag_unsupported = Denne tracker har ikke et magnetometer.
dongle-detail-rename_error = Kunne ikke omdøbe donglen.
calibration-mounting-calibrate_error = Kunne ikke kalibrere montering.
calibration-mounting-full_reset_error = Kunne ikke udføre en fuld nulstilling.
calibration-mounting-countdown = Nedtælling til montering
calibration-mounting-stand_upright_hint = Stå oprejst og kig lige frem, før du trykker.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Nulstil til standard
preview-enable_render = Aktiver rendering
preview-hidden_click_to_enable = Klik for at genaktivere 3D-forhåndsvisning
tracker-rotation-raw = Rå rotation
tracker-rotation-output = Outputrotation
tracker-settings-model_preview-hide = Skjul
tracker-settings-model_preview-show = Vis 3D-forhåndsvisning
widget-skeleton_visualizer-pause = Pause
widget-skeleton_visualizer-resume = Genoptag
onboarding-assign_trackers-undo = Fortryd
onboarding-assign_trackers-reset_confirm_count = Alle { $count } tildelte trackere vil få fjernet deres tildeling. Du kan fortryde dette umiddelbart bagefter.
onboarding-assign_trackers-reset_undone = Tidligere tildelinger gendannet.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Importer fra SlimeVR
official-import-description = Importér kropsproportioner, trackertildelinger, monteringsretninger, indstillingen for løbende kalibrering og OSC/VMC-udgange. Vælg vrconfig.yml til SlimeVR v21 (selvstændig eller Steam) eller mappen med global.json til den selvstændige v22.
official-import-rescan = Scan igen
official-import-choose_file = Vælg fil…
official-import-file_too_large = Den valgte konfigurationsfil er for stor til at blive læst.…
official-import-mode-new_profile = Importer til en ny profil
official-import-mode-new_profile_desc = Opret og skift til en separat importeret profil i stedet for at overskrive din aktive profil.
official-import-profile_name = Nyt profilnavn
official-import-profile_name_placeholder = importeret
official-import-detected_heading = Fundne SlimeVR-installationer
official-import-detected_scanning = Scanner standardkonfigurationsmapper til SlimeVR…
official-import-detected_empty = Der blev ikke fundet nogen SlimeVR-konfigurationsmapper på standardplaceringerne. Vælg en vrconfig.yml- eller v22 JSON-fil, eller indtast en mappesti nedenfor.
official-import-badge-classic = vrconfig.yml (format { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Importer
official-import-path_placeholder = Sti til vrconfig.yml eller SlimeVR v22-konfigurationsmappe…
official-import-import_path = Importsti
official-import-summary-height = Højde { $heightCm } cm ({ $bones } tilpassede knogler)
official-import-summary-bones_only = { $bones } tilpassede knogler
official-import-summary-trackers = { $assigned }/{ $total } trackere tildelt
official-import-result-title = Importeret til indstillingsprofil "{ $settingsProfile }" og brugerprofil "{ $userProfile }"
official-import-serial-autoscroll = Autorul
official-import-serial-copy = Kopier
official-import-serial-copied = Kopieret
official-import-serial-set_wifi = Konfigurer Wi-Fi…
official-import-serial-wifi_title = Konfigurer tracker-Wi-Fi
official-import-serial-wifi_desc = Send Wi-Fi-netværksoplysninger via USB-seriel til den tilsluttede ESP-tracker.
official-import-serial-wifi_ssid = Netværks-SSID
official-import-serial-wifi_password = Adgangskode

# First-close tray choice & desktop preferences
tray_first_close-title = Luk { -app-name }?
tray_first_close-description = Vælg, hvad der sker, når du lukker { -app-name }-vinduet. Du kan ændre dette senere under Indstillinger → Adfærd → Lukkeadfærd.
tray_first_close-minimize = Minimer til systembakken
tray_first_close-quit = Afslut { -app-name }
tray_first_close-remember = Husk mit valg
settings-interface-behavior-close_behavior = Lukkeadfærd
settings-interface-behavior-close_behavior-description = Vælg, hvad der sker, når du klikker på hovedvinduets lukkeknap.
settings-interface-behavior-close_behavior-ask = Spørg hver gang
settings-interface-behavior-close_behavior-minimize = Minimer til systembakken
settings-interface-behavior-close_behavior-quit = Afslut direkte
settings-sidebar-about = Om
settings-sidebar-about_updates = Om og opdateringer
settings-about-description = Projektoplysninger, appopdateringer, build-metadata, ansvarsfraskrivelse og licenser.
settings-about-project = Projekt
settings-about-source = Kildekode til { -app-name }
settings-about-releases = Appudgivelser
settings-about-firmware = SlimeNRF-firmware
settings-about-tracker_source = Kildekode til trackeren
settings-about-receiver_source = Kildekode til modtageren
settings-about-firmware_releases = Firmwareudgivelser
settings-about-link_failed = Linket kan ikke åbnes. Kopiér adressen i stedet.
settings-about-build_time = Byggetidspunkt
settings-about-git_sha = Bygge-commit (SHA)
settings-about-disclaimer-title = Ansvarsfraskrivelse
settings-about-disclaimer-body = { -app-name } er en tredjepartsversion af SlimeVR Server, der er omskrevet, ændret og udgivet under et andet navn. Denne version er ikke tilknyttet SlimeVR og er hverken godkendt eller understøttet af SlimeVR. SlimeVR er ikke ansvarlig for problemer med denne version. Indberet dem til dette projekt. Alle navne og varemærker tilhører deres respektive ejere.
settings-interface-behavior-gamepad_navigation = Gamepad-navigation
settings-interface-behavior-gamepad_navigation-description = Tillad tilsluttede gamepads at navigere i { -app-name }-grænsefladen.
settings-sidebar-maintenance = Vedligeholdelse af tilføjelser
settings-maintenance-description = Administrer SteamVR-drivere, genveje på controllere og vedligeholdelsesværktøjer.
settings-maintenance-driver-title = SteamVR OpenVR-driver
settings-maintenance-driver-update_failed_title = Registrering af SteamVR OpenVR-driver mislykkedes
settings-maintenance-driver-update_running = Luk SteamVR, og vælg »{ firmware_tool-retry }« for at installere den rigtige version af { -app-name }-driveren.
settings-maintenance-driver-update_missing = SteamVR-konfigurationen blev ikke fundet. Start SteamVR én gang, luk det igen, og vælg »{ firmware_tool-retry }«, så { -app-name } kan registrere driveren.
settings-maintenance-driver-update_failed = { -app-name } kunne ikke opdatere SteamVR-driveren.
settings-maintenance-driver-update_ignore = Ignorer
settings-maintenance-driver-update_ignore_hint = Hvis du ikke har brug for SteamVR lige nu (f.eks. ved brug af OSC med et standalone-headset), kan du vælge »{ settings-maintenance-driver-update_ignore }« for at springe driverregistreringen over. Du kan registrere manuelt senere under { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Administrer den medfølgende { -bundled-driver-name }-driver, og skift mellem { -bundled-driver-name } og SlimeVR-driveren uden administratorrettigheder.
settings-maintenance-steamvr-runtime = SteamVR-runtime
settings-maintenance-driver-rust = Medfølgende driver ({ -bundled-driver-name })
settings-maintenance-driver-official = SlimeVR-driver
settings-maintenance-driver-conflict = Både { -bundled-driver-name } og SlimeVR-driveren er aktiveret. Skift til én af dem for at undgå duplikerede virtuelle trackere.
settings-maintenance-driver-actions = Driverhandlinger
settings-maintenance-driver-actions-description = Ændringer træder i kraft efter genstart af SteamVR, hvis det kører i øjeblikket.
settings-maintenance-driver-register = Registrer og aktiver
settings-maintenance-driver-unregister = Afregistrer
settings-maintenance-driver-registered = Registreret
settings-maintenance-driver-version_bundled = Medfølgende v{ $version }
settings-maintenance-driver-version_mismatch = Registreret v{ $registered } · Medfølgende v{ $bundled }
settings-maintenance-driver-register_only = Registrer
settings-maintenance-driver-flatpak = Driveren registreres ved opstart til både den native version af Steam og Steam via Flatpak. Afregistrer for at stoppe automatisk registrering. Registrer igen for at slå den til igen.
settings-maintenance-driver-possible_conflict = Både { -bundled-driver-name } og SlimeVR-driveren er registreret. Aktivér kun én af dem i SteamVR for at undgå duplikerede trackere.
settings-maintenance-driver-switch_rust = Brug { -bundled-driver-name }
settings-maintenance-driver-switch_official = Skift til SlimeVR
settings-maintenance-state-running = Kører
settings-maintenance-state-not_running = Kører ikke
settings-maintenance-state-enabled = Aktiveret
settings-maintenance-state-disabled = Deaktiveret
settings-maintenance-state-blocked = Blokeret
settings-maintenance-state-not_installed = Ikke installeret
settings-maintenance-bindings-title = Genveje på SteamVR-controllere
settings-maintenance-bindings-status = Genvejstjeneste
settings-maintenance-bindings-autostart = Aktivér automatisk, når SteamVR starter
settings-maintenance-bindings-autostart-description = Vælg { -app-name } under controllerbindinger i SteamVR for at tildele knapper til nulstilling, monteringskalibrering og pause af sporing.
settings-maintenance-bindings-actions = Avanceret diagnosticering
settings-maintenance-bindings-start = Start
settings-maintenance-bindings-stop = Stop
settings-maintenance-bindings-restart = Genstart
settings-maintenance-bindings-disable = Deaktiver
settings-maintenance-bindings-state-running = Kører
settings-maintenance-bindings-state-waiting_for_steamvr = Venter på SteamVR
settings-maintenance-bindings-state-stopped = Stoppet
settings-maintenance-bindings-state-disabled = Deaktiveret
settings-maintenance-bindings-state-failed = Mislykkedes
settings-maintenance-bindings-retry-paused = De automatiske forsøg er stoppet. Genstart genvejstjenesten eller SteamVR for at prøve igen.
settings-maintenance-bindings-unresponsive = OpenVR svarer ikke. Genstart { -app-name }, hvis problemet fortsætter.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR kører ikke. Genvejene aktiveres automatisk, når SteamVR starter.
settings-maintenance-bindings-feedback-steamvr_required = Start SteamVR først for at aktivere genvejene manuelt.
settings-maintenance-tools-title = Systemvedligeholdelsesværktøjer
settings-maintenance-tools-description = Undtagelser i Windows Firewall og ESP USB-til-seriel-drivere kræver administratorrettigheder og kører i et separat synligt konsolvindue for at undgå lydløs rettighedsforøgelse og falske positiver i antivirus.
settings-maintenance-tools-external = Eksterne værktøjer
settings-maintenance-tools-external-description = Start den medfølgende interaktive værktøjskonsol, eller åbn programmappen.
settings-maintenance-tools-open_script = Åbn værktøjskonsol
settings-maintenance-tools-open_app_dir = Åbn programmappe
settings-maintenance-backup-title = Sikkerhedskopiering og gendannelse
settings-maintenance-backup-mobile_title = Sikkerhedskopi af konfiguration
settings-maintenance-backup-description = Eksporter dine profiler, tracker-tildelinger og appindstillinger til et flytbart .zip-arkiv, eller gendan en tidligere sikkerhedskopi.
settings-maintenance-backup-mobile_description = Gendan dine profiler, tracker-tildelinger og appindstillinger fra en flytbar .zip-sikkerhedskopi oprettet på computeren.
settings-maintenance-backup-include_media = Inkluder VRM-modeller og brugerdefinerede lyde
settings-maintenance-backup-include_media-description = Tilføj gemte VRM-avatarer og brugerdefinerede lydfiler til sikkerhedskopien (øger filstørrelsen).
settings-maintenance-backup-actions = Konfigurationsarkiv
settings-maintenance-backup-actions-description = Når du gendanner en sikkerhedskopi, gemmes der først automatisk en sikkerhedskopi af dine nuværende indstillinger.
settings-maintenance-backup-export = Eksporter sikkerhedskopi (.zip)
settings-maintenance-backup-import = Importer sikkerhedskopi (.zip)
settings-maintenance-backup-save_title = Eksporter konfigurationssikkerhedskopi
settings-maintenance-backup-open_title = Importer konfigurationssikkerhedskopi
settings-maintenance-backup-filter = Konfigurationssikkerhedskopi (.zip)
settings-maintenance-backup-too_large = Den valgte sikkerhedskopi overskrider grænsen på { $maxMb } MB.
settings-maintenance-backup-exported = Eksporterede { $files } fil(er) til { $path }.
settings-maintenance-backup-exported_count = Eksporterede konfigurationssikkerhedskopi ({ $files } fil(er)).
settings-maintenance-backup-import-confirm_title = Gendan konfigurationssikkerhedskopi?
settings-maintenance-backup-import-confirm_body = Denne sikkerhedskopi blev oprettet { $date } ({ -app-name } { $version }) og indeholder { $files } fil(er) ({ $media } mediefil(er)). Nuværende indstillinger sikkerhedskopieres automatisk før gendannelse.
settings-maintenance-backup-import-confirm_action = Gendan sikkerhedskopi
settings-maintenance-backup-import-cancel = Annuller
settings-maintenance-backup-imported = Gendannede { $files } fil(er) fra sikkerhedskopien. Der blev automatisk gemt en sikkerhedskopi af dine tidligere indstillinger.
settings-maintenance-backup-imported_partial = Gendannede { $files } fil(er) fra sikkerhedskopien, men nogle lokale applagerposter kunne ikke gendannes: { $error }. Der blev automatisk gemt en sikkerhedskopi af dine tidligere indstillinger.
settings-maintenance-unregister_all-title = Afregistrer alle systemintegrationer
settings-maintenance-unregister_all-description = Forbered denne installation til fjernelse ved at afregistrere SteamVR-driveren, deaktivere automatisk start med SteamVR, slå Start ved login fra og rydde Flatpak-værtsbrofiler, når det er sikkert. Din kalibrering, dine profiler og brugerdata slettes aldrig.
settings-maintenance-unregister_all-description_login_only = Forbered denne installation til fjernelse ved at slå Start ved login fra. Din kalibrering, dine profiler og brugerdata slettes aldrig.
settings-maintenance-unregister_all-field = Oprydning før afinstallation
settings-maintenance-unregister_all-field-description = Fjerner OS- og SteamVR-registreringer, mens alle personlige data og profiler bevares intakte.
settings-maintenance-unregister_all-action = Afregistrer alle integrationer
settings-maintenance-unregister_all-confirm_title = Afregistrer alle systemintegrationer?
settings-maintenance-unregister_all-confirm_body = Dette vil afregistrere SteamVR OpenVR-driveren, deaktivere Start med SteamVR, slå Start ved login fra og fjerne Flatpak-værtsbromapper, når SteamVR er lukket. Dine brugerprofiler, kalibreringer og personlige data forbliver urørte.
settings-maintenance-unregister_all-confirm_body_login_only = Dette vil slå Start ved login fra. Dine brugerprofiler, kalibreringer og personlige data forbliver urørte.
settings-maintenance-unregister_all-confirm_action = Afregistrer alle
settings-maintenance-unregister_all-success = Alle systemintegrationer er blevet afregistreret. Dine profiler, kalibreringer og personlige data blev ikke ændret.
settings-maintenance-unregister_all-partial = Nogle systemintegrationer kunne ikke afregistreres: { $details }. De øvrige trin blev fuldført, og dine personlige data blev ikke ændret.
settings-maintenance-unregister_all-failed = Kunne ikke afregistrere systemintegrationer: { $details }. Dine profiler, kalibreringer og personlige data blev ikke ændret.
settings-maintenance-unregister_all-step-driver = SteamVR-driver
settings-maintenance-unregister_all-step-steamvr_autolaunch = Start med SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Start ved login
settings-shortcuts-registration_failed = En eller flere globale genveje kunne ikke registreres af systemet.
settings-interface-behavior-start_with_steamvr = Start med SteamVR
settings-interface-behavior-start_with_steamvr-description = Registrer { -app-name } som en SteamVR-opstartsoverlay-app, så den starter automatisk, når SteamVR starter.
settings-interface-behavior-close_with_steamvr = Luk med SteamVR
settings-interface-behavior-close_with_steamvr-description = Afslut automatisk { -app-name }, når SteamVR lukker under en session.
settings-interface-behavior-steamvr_overlay = SteamVR-overlayapp
settings-interface-behavior-steamvr_overlay-description = SteamVR-panelet viser { -app-name }-vinduet fra skrivebordet.
settings-interface-behavior-steamvr_tracker_alerts = Besked om afbrudt forbindelse til trackere
settings-interface-behavior-steamvr_tracker_alerts-description = Vis en besked i VR, når en tracker mister forbindelsen eller bliver tilsluttet igen.
settings-interface-behavior-steamvr_hid_tracker_alerts = Medtag HID-trackere
settings-interface-behavior-steamvr_low_battery_alerts = Advarsler om lavt batteriniveau på trackere
settings-interface-behavior-steamvr_calibration_guide = Kalibreringsguide i VR
settings-interface-behavior-steamvr_calibration_guide-description = Vis kalibreringstrin i headsettet. Du kan starte kalibreringen på computeren, selv når overlayappen er slået fra.

## Windows installer
installer-group-steamvr = SteamVR-integration:
installer-group-system = Systemvalg (firewall og ESP kræver administratorrettigheder):
installer-task-steamvr_keep = Behold eksisterende SteamVR-driver uændret (sikkert, mens VR kører)
installer-task-steamvr_install = Installer / opdater og aktiver { -bundled-driver-name }-driver (deaktiverer SlimeVR-driveren, hvis den findes)
installer-task-firewall = Tilføj / opdater undtagelser i Windows Firewall
installer-task-esp = Installer USB-drivere til ESP (kun til Wi-Fi-trackere, ikke nødvendige med modtager)
installer-uninstall-title = Afinstaller { -app-name }
installer-uninstall-desc = Vælg eventuelle ekstra elementer, der skal fjernes ved afinstallation af { -app-name }. Dine indstillinger og kalibreringsdata bevares som standard.
installer-uninstall-purge-label = Slet alle personlige indstillinger og appdata
installer-uninstall-purge-hint = Fjerner kalibreringsprofiler, kropsproportioner, VRM-modeller, installerede plugins og lokale data i:
installer-uninstall-firewall-label = Fjern Windows Firewall-regler for { -app-name }
installer-uninstall-firewall-hint = Kræver administratorbekræftelse. Hvis du afviser prompten, annulleres afinstallationen ikke.
installer-uninstall-continue = Afinstaller
installer-uninstall-purge-confirm = Er du sikker på, at du vil slette alle indstillinger, kalibreringsprofiler, kropsproportioner, VRM-modeller og plugins for { -app-name } permanent? Dette kan ikke fortrydes.

## Upstream parity & quality additions
settings-serial-clear_pairing = Ryd parring
settings-serial-clear_pairing-confirm = Ryd parring på { $tracker }?
settings-serial-clear_pairing-loss = Parrede tracker-bindinger gemt på denne enhed vil blive slettet.
home-sort-label = Sortér trackere
home-sort-default = Standard (efter enhed)
home-sort-body_part = Kropsdel
home-sort-asc = Stigende
home-sort-desc = Faldende
tracker-warmup-label = Termisk parathed
tracker-warmup-startup_hold-short = Hold stille ({ $secs }s)
tracker-warmup-startup_hold-detail = Hold trackeren stille i { $secs } sekunder mere, så gyroskopets bias kan falde til ro efter opstart.
tracker-warmup-cold_start-short = Koldstart
tracker-warmup-cold_start-detail = Koldstart registreret. Sluk trackeren, lad den varme op til stuetemperatur, og tænd den igen.
tracker-warmup-warming_up-short = Varmer op ({ $mins }m)
tracker-warmup-warming_up-detail = Temperaturstabilitet endnu ikke bekræftet (kørt i { $mins } min). Kun til information; kalibrering venter ikke på dette.
tracker-warmup-stable-short = Temperatur stabil
tracker-warmup-stable-detail = IMU-temperaturen er stabiliseret (ændring < 0,5 °C). Kun til information.
settings-osc-vmc-avatar-add = Tilføj VRM
settings-osc-vmc-avatar-remove = Fjern { $name }
settings-interface-appearance-date_format = Datoformat
settings-interface-appearance-date_format-description = Styrer hvordan datoer vises i logfiler, Om-info og firmware-builddatoer.
settings-interface-appearance-date_format-auto = Automatisk ({ $sample })
settings-interface-sounds-custom_title = Brugerdefinerede feedbacklyde
settings-interface-sounds-custom_description = Vælg brugerdefinerede lydfiler (WAV, OGG, FLAC eller MP3) til de enkelte feedbacksignaler.
settings-interface-sounds-default = Indbygget standard
settings-interface-sounds-choose = Vælg
settings-interface-sounds-preview = Forhåndslyt
settings-interface-sounds-reset = Nulstil
settings-interface-sounds-slot-full_reset = Fuld nulstilling
settings-interface-sounds-slot-yaw_reset = Yaw-nulstilling
settings-interface-sounds-slot-mounting_reset = Nulstil montage
settings-interface-sounds-slot-countdown = Nedtællingstik
settings-interface-sounds-slot-tracking_pause = Sæt sporing på pause
settings-interface-sounds-slot-tracking_play = Genoptag sporing
settings-interface-sounds-slot-mew = Nulstillingslyd
tracker-status-fallback = Reserve
tracker-detail-drift_rate = Yaw-driftrate
tracker-detail-mounting_axis_offset = Monteringsakse-afvigelse
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Bevar torso- og benruter ved afbrydelse
settings-routing-fallback-description = Holder SteamVR- og VRChat OSC-output aktive for torso- og benkæder, så længe aktive søskendetrackere findes, og deaktiverer automatisk for arm/albue så spillets IK tager over.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Hastighedstilpasset udjævning
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Reducerer udjævningsforsinkelse ved hurtige bevægelser og bevarer jævn filtrering ved langsom bevægelse eller stilstand.
settings-continuous_calibration-pause_not_upright-label = Sæt centrering på pause uden for stående/siddende
settings-continuous_calibration-pause_not_upright-description = Beholder hvile-yaw-lås aktiv, men pauser dynamisk yaw-centrering under knælende eller liggende stilling.
settings-sidebar-diagnostics = Forbindelsesdiagnostik
settings-diagnostics-description = Live forbindelsesstatus, telemetrirater, pakketab, yaw-drift samt afbrydelses- og frysehændelser for den aktuelle session.
settings-diagnostics-summary-title = Sessionsoversigt
settings-diagnostics-uptime = Sessionsoppetid
settings-diagnostics-active = Aktive trackere
settings-diagnostics-fallback = Reserve aktiv
settings-diagnostics-drops = Udfald og problemer
settings-diagnostics-trackers-title = Tracker-forbindelsesstatus
settings-diagnostics-trackers-empty = Ingen trackere fundet i denne session endnu.
settings-diagnostics-unavailable = Forbindelsesdiagnostik er ikke tilgængelig fra den aktuelle vært.
settings-diagnostics-frozen = Frosset
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Tab { $value }
settings-diagnostics-tracker-drops = { $count } udfald
settings-diagnostics-events-title = Sessionshændelser for forbindelse
settings-diagnostics-events-count = Viser { $count } seneste hændelser
settings-diagnostics-events-empty = Ingen afbrydelser, timeouts eller frysehændelser registreret i denne session.
settings-diagnostics-clear_events = Ryd hændelser
settings-diagnostics-reason-disconnected = Afbrudt
settings-diagnostics-reason-timed_out = Timeout
settings-diagnostics-reason-error = Fejl
settings-diagnostics-reason-occluded = Skjult
settings-diagnostics-reason-frozen = Rotation frosset
settings-diagnostics-reason-reconnected = Genforbundet
settings-about-licenses-title = Open source-licenser
settings-about-licenses-description = Se licensvilkår for dette projekt, meddelelser fra SlimeVR-Server, medfølgende skrifttyper og OpenVR SDK.
settings-about-licenses-show = Vis licenser
settings-about-licenses-group-project = Dette projekt
settings-about-licenses-group-upstream = Upstream og tredjeparter
settings-about-licenses-copy = Kopiér
settings-about-licenses-copied = Kopieret
settings-about-licenses-close = Luk
settings-interface-appearance-fallback_font = Tilpassede reserveskrifttyper
settings-interface-appearance-fallback_font-description = Kommaseparerede skrifttyper tilføjet efter hovedskrifttypen til manglende tegn. Lad feltet være tomt for standard.
settings-interface-appearance-fallback_font-placeholder = f.eks. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Linux USB / HID udev-regler ikke fundet
linux_udev-banner-description = SlimeNRF-modtagere og USB-trackere kan mislykkes med at åbne uden udev-tilladelser i /etc/udev/rules.d.
linux_udev-banner-show_steps = Installationskommando
linux_udev-banner-hide_steps = Skjul kommando
linux_udev-banner-dismiss = Afvis
settings-section-prev = Forrige indstillingssektion
settings-section-next = Næste indstillingssektion
settings-pull_next-hint = Træk op for at skifte til { $section }
settings-pull_next-release = Slip for at skifte til { $section }
settings-pull_prev-hint = Træk ned for at skifte til { $section }
settings-scroll_prev-hint = Bliv ved med at rulle op for at skifte til { $section }
settings-scroll_next-hint = Bliv ved med at rulle ned for at skifte til { $section }
android-notification-connected = { $count } trackere forbundet
android-notification-idle = Ingen trackere forbundet · kører i baggrunden
android-notification-exit = Afslut
android-notification-permission-title = Tilladelse til baggrundsnotifikationer
android-notification-permission-desc = Tillad notifikationer, så Android viser antallet af forbundne trackere og en Afslut-knap, mens { -app-name } kører i baggrunden.
android-notification-permission-status-granted = Tilladt
android-notification-permission-status-default = Ikke tilladt
android-notification-permission-status-denied = Blokeret
android-notification-permission-request = Tillad notifikationer
android-notification-permission-open_settings = Åbn appindstillinger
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
settings-continuous_calibration-bypass-label = Sæt korrektioner på pause
settings-continuous_calibration-bypass-description = Sætter anvendelsen af indlærte korrektioner på pause uden at slette eller ændre gemte kalibreringsværdier, så du kan sammenligne med den ukorrigerede stilling.
settings-continuous_calibration-status-badge-bypassed = Sat på pause
settings-continuous_calibration-status-text-bypassed = Korrektionerne er midlertidigt sat på pause. Gemte kalibreringsværdier forbliver uændrede.
settings-continuous_calibration-tracker-bypassed = Sat på pause
tracker-continuous_calibration-bypassed = Kontinuerlig kalibrering sat på pause
home-continuous_calibration_bypassed_banner = Kontinuerlig kalibrering er sat på pause. Klik for at administrere
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Forskydninger til spil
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
game-offsets-description = Når funktionen er slået til, vises ændringer straks i spillet. Annuller eller forlad siden for at gendanne de gemte værdier.
game-offsets-enabled = Brug forskydninger i spillet
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Rediger forskydninger til spil
game-offsets-hip = Hofte
game-offsets-chest = Bryst
game-offsets-knee = Knæ
game-offsets-elbow = Albuer
game-offsets-foot = Fødder
game-offsets-link = Sammenkobl begge sider
game-offsets-up = Op / ned
game-offsets-forward = Frem / tilbage
game-offsets-knee-hint = En positiv højdeværdi flytter punktet mod hoften. Begge akser drejer med låret.
game-offsets-elbow-hint = En positiv højdeværdi flytter punktet mod skulderen. Begge akser drejer med overarmen.
game-offsets-foot-hint = Start ved enden af fodsegmentet. Positive værdier flytter punktet opad eller mod tæerne.
game-offsets-torso-hint = Positive værdier flytter punktet opad eller fremad i forhold til overkroppen.
game-offsets-reset = Nulstil dette punkt
game-offsets-reset-pair = Nulstil begge sider
game-offsets-apply = Gem forskydninger
game-offsets-original = Oprindelig
game-offsets-draft = Forhåndsvisning
game-offsets-live = Live
game-offsets-front = Forfra
game-offsets-side = Fra siden
game-offsets-lift = Løftet knæ
game-offsets-example = Eksempel på stilling
game-offsets-detail = Nærbillede
game-offsets-unrouted = Intet spiloutput for dette punkt
game-offsets-invalid = Angiv en værdi mellem −{ $cm } og +{ $cm } cm.
game-offsets-failed = Kunne ikke anvende forskydningerne. Prøv igen.
game-offsets-unavailable = Opret forbindelse til trackingserveren for at redigere forskydninger.
game-offsets-saved = Forskydningerne er gemt. Slå dem til for at bruge dem i spillet.
game-offsets-recalibrate = Positionen er ændret. Kalibrer helkropssporingen igen i spillet.
game-offsets-dirty = Ikke-gemte ændringer
game-offsets-pick = Vælg et punkt på skelettet, eller brug knapperne ovenfor.
game-offsets-proportions-enabled = Proportioner i spillet
game-offsets-points-enabled = Forskydninger af bindingspunkter
game-offsets-chain = Skelet i spillet
game-offsets-arm = Armens proportioner
game-offsets-arm-length = Samlet armlængde
game-offsets-elbow-shift = Albuens placering
game-offsets-arm-hint = Til Height i VRChat. Positive værdier forkorter overarmen og forlænger underarmen tilsvarende. Håndleddet bliver på samme sted.
game-offsets-arm-saved = Gemt: { $percent } %
game-offsets-arm-reset = Nulstil armens proportioner
game-offsets-leg = Benets proportioner
game-offsets-knee-shift = Knæhøjde
game-offsets-hip-anchor = Referencepunkt for hoften
game-offsets-hip-anchor-desc = 0% Midt mellem hofteleddene, 50% Bækken, 100% Lænd. Over 50% følger trackeren en del af lændens rotation.
game-offsets-hip-anchor-legs = Midt mellem hofteleddene
game-offsets-hip-anchor-pelvis = Bækken
game-offsets-hip-anchor-waist = Lænd
game-offsets-hip-anchor-custom = Brugerdefineret
game-offsets-hip-position = Hoftens referenceposition
game-offsets-chest-anchor = Referencepunkt for brystet
game-offsets-chest-anchor-desc = Vælg brysttrackerens position. Derefter kan du justere rotationen separat.
game-offsets-chest-anchor-upper = Øvre bryst
game-offsets-chest-anchor-center = Midt på brystet
game-offsets-chest-anchor-lower = Nedre bryst
game-offsets-chest-rotation = Vægtning af det nedre brysts rotation
game-offsets-chest-rotation-desc = Ved 0% følger trackeren det øvre brysts rotation, ved 100% det nedre brysts.
game-offsets-ankle-mode = Ankelforskydning
game-offsets-ankle-mode-desc = Forskydningen følger som standard underbenet. Flytter du kun fodtrackeren, følger den foden uden at ændre knæets position eller benlængden.
game-offsets-ankle-mode-skeleton = Juster skelettet i spillet
game-offsets-ankle-mode-tracker = Flyt kun fodtrackeren
game-offsets-ankle-height = Ankelhøjde
game-offsets-ankle-shift = Ankel frem / tilbage
game-offsets-leg-length = Samlet benlængde
game-offsets-leg-hint = Overkroppen udligner ændringer i benlængden, så øjenhøjden i stående stilling forbliver uændret. Lavere knæhøjde (−) passer til avatarer med længere lår og kortere underben (højere + modsat), og flytter knæet når foden er i gulvet samt både knæ og fri fod ved bøjning eller løft. Positive værdier forskyder anklen opad eller fremad.
game-offsets-torso = Overkroppens proportioner
game-offsets-torso-length = Overkropslængde
game-offsets-chest-shift = Brystkassens længde
game-offsets-shoulder-width = Skulderbredde
game-offsets-hip-width = Hoftebredde
game-offsets-chest-shift-hint = Overkropslængde skalerer overkroppen uafhængigt af benlængden og flytter hofte, knæ og ankler samlet uden at tvinge knæene til at bøje. Positive værdier for brystkasselængde forlænger brystkassen og forkorter taljestykket tilsvarende.
game-offsets-torso-reset = Nulstil overkroppens proportioner
game-offsets-general = Generelle proportioner
game-offsets-avatar = Denne avatars proportioner
game-offsets-avatar-save = Gem for denne avatar
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Ingen avatar genkendt. De generelle proportioner bruges.
game-offsets-clear-avatar = Nulstil avatargenkendelse
game-offsets-clear-hint = Dine gemte profiler bevares, og { -app-name } registrerer stadig, når du skifter avatar.
game-offsets-discarded = Avataren eller profilen er ændret. Ikke-gemte ændringer blev kasseret.
game-offsets-edit-general = Rediger generelle proportioner
game-offsets-override-kept = Denne avatar bruger stadig sine egne proportioner, når du har gemt ændringerne.
game-offsets-profiles = Gemte avatarprofiler
game-offsets-empty-profiles = Ingen gemte avatarprofiler.
game-offsets-copy = Kopiér proportioner til kladden
game-offsets-save-all = Gem avatarens og de fælles ændringer
game-offsets-shared-dirty = Ikke-gemte ændringer for alle avatarer
game-offsets-modes = Sidst gemt i VRChat
game-offsets-reread = Læs igen
game-offsets-modes-hint = Height skalerer avataren efter din kropshøjde. Kun Lock Both bruger både brystkassens position og rotation.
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
game-offsets-shared = Alle avatarer deler lagkontakter og fodtrackernes position. Som standard deler de også bindingspunkternes forskydninger.
game-offsets-avatar-points = Egne bindingspunkter for denne avatar
game-offsets-avatar-points-desc = Gem kun forskydningerne for denne avatar. Slå fra for at bruge de fælles forskydninger igen.
game-offsets-leg-reset = Nulstil benets proportioner
game-offsets-leg-adjusted = { $side }: Knæet er justeret
game-offsets-leg-fallback = { $side }: Knæet kan ikke placeres. Knæets oprindelige placering bruges.
game-offsets-bend = Bøjede arme
game-offsets-reach = Strakte arme
game-offsets-arm-missing = { $side }: Håndleddet spores ikke. Albuens oprindelige placering bruges.
game-offsets-arm-ambiguous = { $side }: Albuens retning er uklar. Albuens oprindelige placering bruges.
game-offsets-arm-gap = { $side }: Håndleddet er { $cm } cm uden for armens rækkevidde i spillet. Albuen er justeret til yderstillingen.
game-offsets-arm-adjusted = { $side }: Albuen er justeret
body-check-title = Kontrollér skelet i VR
body-check-stop = Stop VR-kontrol
body-check-joint = Ledmålinger
body-check-mount = Trackerens position
body-check-controller = Controller til måling
body-check-knee = { $side } knæ
body-check-ankle = { $side } ankel
body-check-elbow = { $side } albue
body-check-wrist = { $side } håndled
body-check-hip = { $side } hofte
body-check-tip = Kontaktpunkt (cm)
body-check-axes = Fra controllerens nulpunkt peger +X mod højre, +Y opad og +Z bagud. Placér den hvide prik på kontaktpunktet.
body-check-how = Luk kontrolpanelet. Placér den hvide prik på leddet eller trackeren, og tryk på den samme controllers aftrækker. Åbn kontrolpanelet igen for at se målingen.
body-check-colors = De turkise linjer viser dit skelet. De ravgule prikker viser trackernes anslåede positioner, og de grønne viser de målte positioner.
body-check-live = Live
body-check-mark = Seneste måling
body-check-values = Sonde { $probe } cm · Mål { $target } cm · Forskel { $delta } cm
body-check-save = Gem trackerens position
body-check-clear = Brug anslået position
body-check-saved = Den målte position er i brug
body-check-unavailable = Brug pakken til Windows eller Linux med SteamVR-driveren aktiveret.
body-check-waiting = Venter på SteamVR-overlayet. Start SteamVR, og tilslut driveren.
body-check-head = Venter på sporing af headsettet. Genoptag sporingen, og kontrollér SteamVR-driveren.
body-check-hand = Flyt den valgte controller ind i synsfeltet.
body-check-tracker = Tilslut en tracker, tildel den til denne kropsdel, og fuldfør nulstillingen.
body-check-busy = Afslut kalibreringen for at fortsætte VR-kontrollen.
body-check-error = Målingen mislykkedes. Kontrollér den valgte tracker, og prøv igen.
body-check-physical = Fysisk skelet (cyan)
body-check-game = Skelet i spillet (lyserøde stiplede linjer)
body-check-bindings = Bindingspunkter (gule kvadrater)
body-check-length-help = Brug samme controller og kontaktpunkt. Markér begge ender af låret, underbenet, overarmen eller underarmen på samme side af kroppen. Mål bredden ved at markere begge skuldre eller begge hofteled. Mål overkroppens længde ved at markere toppen af det øvre bryst og bunden af bækkenet (Hofte).
body-check-repeat-help = Mål hvert punkt mindst 3 gange for at se, om målingerne stemmer overens. De seneste 5 målinger for hvert punkt bruges. Målingerne tager altid udgangspunkt i det fysiske skelet.
body-check-single = Én måling
body-check-repeat = Gentaget
body-check-stable = Stabil
body-check-unstable = Uensartet
body-check-stats = Færrest målinger pr. punkt: { $count } · Største variationsbredde: { $spread }
body-check-difference = Forskel mellem siderne: { $delta }
body-check-preview = Forhåndsvis proportioner i VR
body-check-preview-help = Det foreslåede skelet vises med lyserødt oven på dit nuværende skelet i cyan. Slå forhåndsvisningen fra for at gendanne skelettet i spillet og indstillingerne for bindingspunkterne.
body-check-marked = Markeret: { $joints }
body-check-remeasure = Kontrollér markeringerne ved begge led, og mål igen.
body-check-reset = Ryd markeringer
body-check-confirm = Anvend de foreslåede ændringer. Længderne på arme og ben gælder for begge sider.
body-check-apply = Anvend proportioner
body-check-applied = Kroppens proportioner er opdateret.
body-check-active = VR-kontrol aktiv
body-check-panel-tab = VR-kontrol
body-check-preview-tab = 3D-forhåndsvisning
body-check-open-panel = Vis panel
body-check-hide-panel = Skjul panel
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
settings-about-updates-title = Appopdateringer
settings-about-updates-description = Søg efter nye { -app-name }-udgivelser uden at afbryde sporing.
settings-about-updates-running = Du kører { $version }
settings-about-updates-channel = Kanal, du abonnerer på
settings-about-updates-channel-stable = Stabil
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Skift til { $version }
settings-about-updates-keep = Behold nuværende version
settings-about-updates-switch_install = Skift og genstart
settings-about-updates-switch_hint = Du abonnerer fortsat på { $channel } uanset dit valg.
settings-about-updates-switch_backup = Ældre versioner kan muligvis ikke læse dine indstillinger. Før skiftet sikkerhedskopierer { -app-name } indstillinger og profiler til channel-backups/.
settings-about-updates-channel-deferred = Kanalskift træder i kraft, når den igangværende opdatering er færdig.
settings-about-updates-auto_check = Søg efter opdateringer ved opstart
settings-about-updates-auto_check-description = Søg efter opdateringer ved opstart og giv besked, når en ny version er klar.
settings-about-updates-distribution = Installationstype
settings-about-updates-distribution-windows_installed = Windows-installationsprogram
settings-about-updates-distribution-standalone = Portabelt arkiv
settings-about-updates-distribution-standalone_mixed = Portabel mappe med brugerfiler
settings-about-updates-distribution-standalone_readonly = Ikke-skrivbar portabel placering
settings-about-updates-distribution-managed = Pakkehåndtering ({ $format })
settings-about-updates-managed-system = System
settings-about-updates-distribution-mobile = Mobilapppakke
settings-about-updates-distribution-development = Udviklingsbuild
settings-about-updates-distribution-unknown = Manuel installation
settings-about-updates-check = Søg efter opdateringer
settings-about-updates-checking = Søger efter opdateringer…
settings-about-updates-status-unavailable = Automatiske opdateringstjek er ikke aktiveret i dette build.
settings-about-updates-status-up_to_date = Du kører den nyeste version på kanalen { $channel }.
settings-about-updates-status-no_platform = Version { $version } er tilgængelig på { $channel }, men har endnu ingen pakke til denne platform.
settings-about-updates-status-unpublished = Du abonnerer på { $channel }. Der er endnu ingen udgivelser på kanalen.
settings-about-updates-status-older = Du kører { $current }. Kanalen { $channel } tilbyder { $version }. Tag først en sikkerhedskopi af indstillingerne. Ældre versioner kan måske ikke læse dem.
settings-about-updates-status-available = Version { $version } er tilgængelig på kanalen { $channel }.
settings-about-updates-status-downloading = Downloader { $version }…
settings-about-updates-status-ready = Version { $version } er verificeret og klar til installation.
settings-about-updates-status-installing = Forbereder installation af { $version } og genstart…
settings-about-updates-status-failed = Opdateringen mislykkedes: { $reason }
settings-about-updates-notes_title = Udgivelsesnoter
settings-about-updates-notes_empty = Der er ingen udgivelsesnoter for denne udgivelse.
settings-about-updates-download = Download opdatering
settings-about-updates-cancel = Annuller download
settings-about-updates-retry = Prøv igen
settings-about-updates-install_restart = Opdater og genstart
settings-about-updates-open_download = Åbn udgivelsessiden
settings-about-updates-wait = Vent på næste opdatering
settings-about-updates-switch_download = Hent for at skifte
settings-about-updates-android_older = Android kan blokere installationen. Behold appen, og vent på en kompatibel version.
settings-about-updates-portable_older = Pak arkivet ud i en ny mappe.
settings-about-updates-manual_mixed = Denne mappe indeholder ekstra filer ({ $files }) uden for det pakkede arkiv. Download og udpak { $version } i en ny mappe, så dine filer ikke bliver overskrevet.
settings-about-updates-manual_readonly = Appen kan ikke opdatere på denne placering. Download og udpak { $version } til en skrivbar placering, eller opdater med administratorrettigheder.
settings-about-updates-manual_managed = Opdater via { $format }.
settings-about-updates-manual_unknown = Automatisk udskiftning er deaktiveret for ukendte mappestrukturer. Download { $version } og udpak den i en separat mappe.
settings-about-updates-blocked = Afslut igangværende opgaver før genstart for at opdatere: { $reason }
settings-about-updates-blocker-bvh = BVH-optagelse i gang
settings-about-updates-blocker-motion = Bevægelsesoptagelse i gang
settings-about-updates-blocker-calibration = Kalibrering i gang
settings-about-updates-blocker-firmware = Firmwareopdatering i gang
settings-about-updates-blocker-steamvr = Aktiv SteamVR-session
settings-about-updates-confirm_trackers-title = Genstart for at installere { $version }?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] 1 tracker er forbundet i øjeblikket. Opdatering sætter sporing på pause og genstarter { -app-name }.
    *[other] { $count } trackere er forbundet i øjeblikket. Opdatering sætter sporing på pause og genstarter { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = Opdater og genstart
settings-about-updates-confirm_trackers-cancel = Fortsæt sporing
settings-about-updates-previous_error-title = Forrige opdatering blev ikke gennemført
settings-about-updates-previous_error-dismiss = Afvis
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = { $received } downloadet
settings-about-updates-package_status = Skal { $shellVersion } (build { $shellBuild }) · Pakke { $packageVersion } (build { $packageBuild })
settings-about-updates-fast_ota_badge = Hurtig opdatering
settings-about-updates-fast_ota_notice = Let pakkeopdatering. Træder i kraft ved en hurtig genstart uden installationsprogram.
settings-about-updates-package_next_launch = Klar — anvendes ved næste start.
settings-about-updates-package_ready_notice = Denne opdatering er downloadet og anvendes automatisk ved næste start.
settings-about-updates-staged_package_notice = Pakken { $version } fra { $channel } er allerede downloadet og aktiveres ved næste start.
settings-about-updates-extensions_staged =
    { $count ->
    [one] 1 udvidelsesopdatering er klargjort og anvendes ved næste start.
    *[other] { $count } udvidelsesopdateringer er klargjort og anvendes ved næste start.
    }
app_update-title = Softwareopdatering
app_update-ready-title = Opdatering klar
app_update-target_version = Målversion { $version }
app_update-download_size = Downloadstørrelse { $size }
app_update-later = Senere
app_update-downloading-heading = Downloader opdatering…
app_update-downloading-continue_running = { -app-name } fortsætter med at køre under download og verificering.
app_update-download_background = Download i baggrunden
app_update-ready-question = Genstart nu for at installere den nye version?
app_update-ready-later_hint = Hvis du venter, forbliver den downloadede opdatering klar til installation når som helst.
app_update-ready-not_now = Ikke nu
app_update-restart_later = Genstart senere
app_update-ready-restart_now = Genstart og installer
app_update-steamvr_deferred_notice = SteamVR kører. { -app-name } opdateres og genstarter nu; hvis OpenVR-driveren er ændret, færdiggøres opdateringen, når SteamVR lukkes.
topbar-update-available = Opdater { $version }
topbar-announcements = Meddelelser
topbar-announcements-unread = Meddelelser ({ $count } ulæste)
announcements-title = Meddelelser
announcements-unread_badge = { $count } ulæste
announcements-mark_all_read = Markér alle som læst
announcements-refresh = Opdater
announcements-close = Luk
announcements-unread_section = Ulæste ({ $count })
announcements-read_section = Læste ({ $count })
announcements-collapse = Skjul
announcements-expand = Vis
announcements-mark_read = Markér som læst
announcements-read_badge = Læst
announcements-new_badge = Ny
announcements-back = Tilbage
announcements-empty = Ingen meddelelser endnu.
announcements-loading = Indlæser meddelelser…
announcements-error = Kunne ikke opdatere meddelelser: { $error }
announcements-retry = Prøv igen
announcements-category-event = Begivenhed
announcements-category-notice = Bemærkning
announcements-category-update = Opdatering
announcements-category-maintenance = Vedligeholdelse
announcements-action_error = Kunne ikke gemme læsestatus: { $error }
settings-sidebar-plugins = Plugins
settings-plugins-panels_description = Indstillingspaneler leveret af aktive plugins.
settings-plugins-panel_error = Pluginpanelet kunne ikke vises: { $error }
settings-plugins-panel_retry = Prøv igen
settings-plugins-page_unavailable = Denne pluginside er ikke tilgængelig.
settings-plugins-page_back = Tilbage til Hjem
settings-plugins-enabled = Aktiveret
settings-plugins-runtime-title = Indlæste NSH-udvidelser
settings-plugins-runtime-empty = Der er ikke indlæst nogen NSH-udvidelser i denne session.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Opdater
settings-plugins-state-running = Kører
settings-plugins-state-trial = Prøve
settings-plugins-state-incompatible = Inkompatibel
settings-plugins-state-failed = Mislykkedes
settings-plugins-state-unknown = Ukendt
settings-plugins-state-disabled = Deaktiveret
settings-plugins-state-paused = Sat på pause
settings-plugins-requires-extension = Sat på pause — kræver, at { $id } er aktiveret.
settings-plugins-state-pending = Slås til ved næste start
settings-plugins-runtime-restart_hint = Installation, opdatering, aktivering, deaktivering eller afinstallation af en udvidelse træder i kraft efter genstart af { -app-name }.
settings-plugins-runtime-restart = Genstart nu
settings-plugins-uninstall = Afinstaller
settings-plugins-uninstall-cancel = Annuller
settings-plugins-uninstall-confirm = Afinstaller { $id }? Filerne fjernes fra denne enhed.
settings-plugins-install-title = Installer udvidelse
settings-plugins-install-description = Slip en signeret udvidelsespakke her, eller vælg en fil. En udvidelse kan alt det, { -app-name } kan, så installér kun pakker signeret af en, du stoler på. Den aktiveres med det samme efter bekræftelse.
settings-plugins-install-drop_hint = Slip en udvidelsespakke (.nshpkg) her
settings-plugins-install-choose = Vælg pakke…
settings-plugins-install-filter = NSH-udvidelsespakke (.nshpkg)
settings-plugins-install-confirm = Installer { $name }?
settings-plugins-install-confirm_detail = { $id }, version { $version } (build { $build }). Signeret under { $signer }. Aktiveres med det samme efter bekræftelse.
settings-plugins-install = Installer
settings-plugins-runtime-dev_restart_hint = Genstart { -app-name } manuelt for at anvende udvidelsesændringer.
settings-plugins-restart-blocked_update = Vent på, at appopdateringen er færdig, før du genstarter.
settings-plugins-state-uninstalling = Fjernes ved genstart
settings-plugins-state-disabling = Deaktiveres ved genstart
settings-plugins-state-updating = Opdateres ved genstart
settings-plugins-install-too_large = Den valgte fil overstiger pakkestørrelsesgrænsen på { $maxMb } MiB.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Enhedshåndtering er i øjeblikket i beta, og modtagerstyring, sensorkalibrering og firmwareopdateringer finpudses stadig. Tjek enhedens status før flash, nulstilling eller fjernelse af parring.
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
devices-tracker-write-only-settings = Avancerede trackerkommandoer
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
devices-cal-accel-guide = Hold trackeren stille i 18 forskellige stillinger i vilkårlig rækkefølge. Brug f.eks. de 6 flader og 12 kanter. Vent, til hver stilling er registreret, før du skifter.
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
devices-fw-reconcile-offline = Modtageren genstarter stadig eller er afbrudt. Vent et øjeblik og tjek igen.
devices-fw-reconcile-same-build = Modtageren er online med { $version }, som matcher den tidligere build. Hvis du geninstallerede den samme firmware, er opdateringen allerede fuldført.
devices-fw-reconcile-same-build-generic = Modtageren er online med den samme firmware-build som før. Hvis du geninstallerede den samme firmware, er opdateringen allerede fuldført.
devices-fw-reconcile-unconfirmed = Aktiveringen kunne stadig ikke bekræftes. Tjek modtagerens firmwareversion nedenfor eller prøv igen.
devices-fw-reconcile-dismiss = Marker som tjekket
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
devices-fw-usb-guide = Tilslut enheden via USB. Hvis du bruger UF2, skal du aktivere firmwareopdateringstilstand (DFU) og vente på, at drevet vises.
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
devices-fw-usb-opendfu = Hvis du bruger OpenDFU, skal du sætte modtageren i DFU-tilstand. Vælg den .hex-fil, der passer til kortet og USB-porten.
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
devices-cal-3d-mag-legend = Grøn: dækket · Cyan: aktuel retning og spor · Grå: resterende
devices-cal-3d-gyro-legend = X: rød · Y: grøn · Z: blå. Når du begynder at dreje trackeren, retter 3D-aksen sig ind efter drejeretningen.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = { $online } online · { $selected } valgt
devices-fw-select-all = Vælg alle online
devices-fw-clear-selection = Ryd markering
devices-fw-reading = Læser firmwareoplysninger…
devices-fw-unavailable = Firmwareoplysninger er ikke tilgængelige
devices-fw-offline = I dvale / offline
devices-fw-matched-label = Match fundet
devices-fw-sleeping =
    { $count ->
    [one] En tracker er i dvale. Væk den, så den automatisk kan registreres til trådløs opdatering.
    *[other] { $count } trackere er i dvale. Væk dem, så de automatisk kan registreres til trådløs opdatering.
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
devices-fw-usb-empty = Tilslut en USB-enhed i UF2- eller OpenDFU-tilstand.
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
devices-tab-active = { $label } · I gang
devices-dismiss = Luk
devices-row-more = Flere handlinger for { $name }
devices-pair-slots = Brugte parringspladser: { $used } / { $max }
devices-channel-invalid-range = Indtast et heltal fra { $min } til { $max }.
devices-channel-invalid-excluded = Modtageren har udelukket kanal { $channel }.
devices-channel-filled = Kanal { $channel } er indsat i feltet. Anvend kanalvalget for at skifte.
devices-channel-clear-warning = Dette fjerner det faste kanalvalg. Modtageren vælger igen kanal automatisk eller bruger standardkanalen. Trackerne kan kortvarigt miste forbindelsen og oprette den igen.
devices-fw-select-first = Vælg mindst én enhed til venstre for at hente firmware og finde den version, der passer til hver enhed.
devices-fw-clear-finished = Fjern afsluttede opdateringer
devices-fw-active-title = Igangværende firmwareopdateringer
devices-fw-group-trackers =
    { $count ->
    [one] { $count } tracker
    *[other] { $count } trackere
    }
devices-cal-batch-select-all = Vælg alle
devices-cal-batch-clear = Fravælg alle
devices-cal-batch-progress = Enhed { $current } af { $total }
devices-cal-manual-section = Manuel justering af følsomhedsforskydninger
devices-cal-mag-disabled-hint = Magnetometeret er slået fra. Slå det til, før du kalibrerer.
devices-cal-3d-idle = Ikke startet · Start kalibreringen for at registrere fremskridt
devices-cal-3d-recording = Registrerer fremskridt
devices-cal-3d-done = Målet for dækning er nået
devices-cal-phase-identify = Identificerer trackeren…
devices-cal-phase-wait-still = Hold trackeren stille…
devices-cal-phase-retrim = Finjusterer sensoren igen…
devices-cal-phase-collect = Indsamler målinger til kalibrering…
devices-cal-phase-wait-pose = Placer trackeren i stilling { $pose } af 18, og hold den stille
devices-cal-phase-capture-pose = Registrerer stilling { $pose } af 18…
devices-cal-phase-pose-done = Har registreret { $count } af 18 stillinger
devices-cal-phase-retry = Prøver kalibreringstrinnet igen…
devices-cal-phase-wait-rotation = Begynd at dreje trackeren om den valgte akse
devices-cal-phase-record-rotation = Registrerer rotation…
devices-cal-phase-fit = Beregner kalibreringsværdier…
devices-cal-phase-freeze = Låser kalibreringsmodellen…
devices-cal-phase-validate = Kontrollerer kalibreringen…
devices-cal-phase-probation = Kontrollerer stabiliteten…
devices-cal-phase-apply-pending = Anvender kalibreringen…
devices-cal-phase-confirm = Bekræfter kalibreringen…
devices-cal-phase-storage = Gemmer kalibreringen i flashhukommelsen…
devices-cal-phase-coverage = Måler dækningen af magnetfeltet…
devices-dev-hid-paused = Sat på pause
devices-dev-hid-clear = Ryd listen
devices-dev-hid-reset-filters = Nulstil filtre
devices-dev-hid-cat-pose = Stilling
devices-dev-hid-cat-info = Info
devices-dev-hid-cat-status = Status
devices-dev-hid-cat-registration = Registrering
devices-dev-hid-cat-command = Kommando
devices-dev-hid-cat-commandAck = Kommandokvittering (ACK)
devices-dev-hid-cat-trackerEvent = Trackerhændelse
devices-dev-hid-cat-firmwareInfo = Firmwareoplysninger
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Konsol
devices-dev-hid-cat-other = Andet
devices-dev-raw-recording = Indsamler data
devices-dev-raw-copy-path = Kopiér sti
devices-dev-raw-slot-paired = Plads nr. { $slot } · { $name }
devices-dev-vqf-unsaved = Ændringerne er ikke anvendt
devices-dev-vqf-discard = Kassér ændringer
devices-dev-vqf-yaml-dirty-hint = Anvend eller kassér ændringerne, før du importerer eller eksporterer YAML.
devices-dev-vqf-legend-lines = Linjer:
devices-dev-vqf-legend-bands = Områder:
devices-pair-full = Alle { $max } pladser er i brug. Fjern parringen af en tracker for at frigøre en plads.
devices-pair-identify-hint = Stop parring for at identificere de nye trackere.
devices-channel-use-current = Vis rapporteret kanal
devices-cal-retry = Prøv igen
devices-cal-mag-unconfirmed = Trackeren bekræftede ikke ændringen af magnetometeret. Tjek kontakten, og prøv igen.
devices-fw-receiver-selected = Modtager valgt
devices-dev-raw-slot-offline = Plads #{ $slot } · { $name } (offline)
devices-dev-raw-disconnected = { $serial } frakoblet
devices-dev-raw-manual-slot = Manuel plads
devices-dev-vqf-replace = Indlæsning af en anden optagelse kasserer dine ikke-anvendte VQF-indstillinger.
devices-dev-vqf-discard-load = Kassér og indlæs
devices-fw-cancel-batch = Annuller batch
devices-pair-target-reached = Målet er nået. Vælg “Stop parring” for at afslutte.
devices-wifi-forget-warning = Hvis du glemmer denne Wi-Fi-enhed, fjernes alle dens sensorer, og deres gemte kropsplaceringer, monteringsretninger og navne slettes.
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

settings-plugins-device_action-unknown_actor = En udvidelse
settings-plugins-device_action-confirm_title = Tillad "{ $action }"?
settings-plugins-device_action-confirm_description = { $actor } vil udføre "{ $action }" på { $target }.
settings-plugins-device_action-confirm_allow = Tillad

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
