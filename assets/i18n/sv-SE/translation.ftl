# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Ansluter till server
websocket-connection_lost = Anslutning förlorad till server. Försöker återansluta
websocket-connection_lost-desc = Det verkar som att { -app-name } servern kraschade. Kolla loggen och starta om programmet.
startup-port-in-use = Porten för spårare används redan
startup-port-busy = Stäng appen som använder porten och försök igen.
startup-slimevr-running = SlimeVR Server använder den här porten. Om du stänger programmet avbryts spårningen i SlimeVR.
startup-close-slimevr = Stäng SlimeVR Server och försök igen
startup-closing-slimevr = Stänger SlimeVR Server…
startup-close-slimevr-failed = Det gick inte att stänga SlimeVR Server. Stäng programmet manuellt och försök igen.
websocket-timedout = Kunde ej koppla till servern.
websocket-timedout-desc = Det verkar som att { -app-name } servern kraschade eller löpte ur tidsgränsen. Kolla loggen och starta om programmet.
websocket-report-question = Hjälp oss att åtgärda detta genom att skicka en felrapport.
websocket-report-send = Skicka rapport
websocket-report-sent = Rapport skickad. Tack!
websocket-error-close = Stäng { -app-name }
websocket-error-logs = Öppna loggmappen

## Update notification
version_update-title = Ny version tillgänglig: { $version }
version_update-description = Att trycka på "{ version_update-update }" kommer ladda ner { -app-name } installatorn för dig
version_update-update = Updatera
version_update-close = Stäng

## Tips
tips-find_tracker = Osäker vilken spårare är vilken? Dela en spårare och den kommer markera motsvarande spårare.
tips-do_not_move_heels = Se till att dina hälar inte rör sig under inspelningen!
tips-file_select = Dra och släpp filer som du vill använda, eller <u>bläddra</u>.
tips-failed_webgl = Misslyckades att initiera WebGL.

## Units
unit-meter = Meter
unit-foot = Fot
unit-inch = Tum
unit-cm = cm

## Dropdown
dropdown_select-all = Markera alla
dropdown_unselect-all = Avmarkera alla

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Visa lösenord
input-password-hide = Dölj lösenord

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Rensa fil
file_input-clear_folder = Rensa mapp

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Öppna dokumentation
titlebar-search = Sök
titlebar-settings = Öppna inställningar
titlebar-update = Ladda ned uppdatering
titlebar-minimize = Minimera
titlebar-maximize = Maximera
titlebar-close = Stäng
titlebar-profiles = Profiler
titlebar-profiles-tooltip = Byt inställnings- och användarprofiler
titlebar-profiles-settings = Inställningar
titlebar-profiles-user = Användare
titlebar-profiles-manage = Hantera profiler

## Body parts
body_part-NONE = Ej tilldelad
body_part-HEAD = Huvud
body_part-NECK = Nacke
body_part-RIGHT_SHOULDER = Höger axel
body_part-RIGHT_UPPER_ARM = Höger överarm
body_part-RIGHT_LOWER_ARM = Höger underarm
body_part-RIGHT_HAND = Höger hand
body_part-RIGHT_UPPER_LEG = Höger lår
body_part-RIGHT_LOWER_LEG = Höger vrist
body_part-RIGHT_FOOT = Höger fot
body_part-UPPER_CHEST = Över bröst
body_part-LOWER_CHEST = Nedre bröst
body_part-UPPER_WAIST = Övre midja
body_part-LOWER_WAIST = Nedre midja
body_part-HIP = Höft
body_part-LEFT_SHOULDER = Vänster axel
body_part-LEFT_UPPER_ARM = Vänster överarm
body_part-LEFT_LOWER_ARM = Väster underarm
body_part-LEFT_HAND = Vänster hand
body_part-LEFT_UPPER_LEG = Vänster lår
body_part-LEFT_LOWER_LEG = Vänster vrist
body_part-LEFT_FOOT = Vänster fot
body_part-LEFT_THUMB_METACARPAL = Vänster tumme metacarpalben
body_part-LEFT_THUMB_PROXIMAL = Vänster tumme proximal falang
body_part-LEFT_THUMB_DISTAL = Vänster tumme distal falang
body_part-LEFT_INDEX_PROXIMAL = Vänster pekfinger proximal falang
body_part-LEFT_INDEX_INTERMEDIATE = Vänster pekfinger mellanfalang
body_part-LEFT_INDEX_DISTAL = Vänster pekfinger distal falang
body_part-LEFT_MIDDLE_PROXIMAL = Vänster långfinger proximal falang
body_part-LEFT_MIDDLE_INTERMEDIATE = Vänster långfinger mellanfalang
body_part-LEFT_MIDDLE_DISTAL = Vänster långfinger distal falang
body_part-LEFT_RING_PROXIMAL = Vänster ringfinger proximal falang
body_part-LEFT_RING_INTERMEDIATE = Vänster ringfinger mellanfalang
body_part-LEFT_RING_DISTAL = Vänster ringfinger distal falang
body_part-LEFT_LITTLE_PROXIMAL = Vänster ringfinger proximal falang
body_part-LEFT_LITTLE_INTERMEDIATE = Vänster lillfinger mellanfalang
body_part-LEFT_LITTLE_DISTAL = Vänster lillfinger distal falang
body_part-RIGHT_THUMB_METACARPAL = Höger tumme metacarpalben
body_part-RIGHT_THUMB_PROXIMAL = Höger tumme proximal falang
body_part-RIGHT_THUMB_DISTAL = Höger tumme distal falang
body_part-RIGHT_INDEX_PROXIMAL = Höger pekfinger proximal falang
body_part-RIGHT_INDEX_INTERMEDIATE = Höger pekfinger mellanfalang
body_part-RIGHT_INDEX_DISTAL = Höger pekfinger distal falang
body_part-RIGHT_MIDDLE_PROXIMAL = Höger långfinger proximal falang
body_part-RIGHT_MIDDLE_INTERMEDIATE = Höger långfinger mellanfalang
body_part-RIGHT_MIDDLE_DISTAL = Höger långfinger distal falang
body_part-RIGHT_RING_PROXIMAL = Höger ringfinger proximal falang
body_part-RIGHT_RING_INTERMEDIATE = Höger ringfinger mellanfalang
body_part-RIGHT_RING_DISTAL = Höger ringfinger distal falang
body_part-RIGHT_LITTLE_PROXIMAL = Höger ringfinger proximal falang
body_part-RIGHT_LITTLE_INTERMEDIATE = Höger lillfinger mellanfalang
body_part-RIGHT_LITTLE_DISTAL = Höger lillfinger distal falang
body_part-LEFT_BIG_TOE = Vänster stortå
body_part-LEFT_INDEX_TOE = Vänster pektå
body_part-LEFT_MIDDLE_TOE = Vänster mellantå
body_part-LEFT_RING_TOE = Vänster ringtå
body_part-LEFT_LITTLE_TOE = Vänster lilltå
body_part-RIGHT_TOES = Höger tår
body_part-RIGHT_BIG_TOE = Höger stortå
body_part-RIGHT_INDEX_TOE = Höger pektå
body_part-RIGHT_MIDDLE_TOE = Höger mellantå
body_part-RIGHT_RING_TOE = Höger ringtå
body_part-RIGHT_LITTLE_TOE = Höger lilltå

## Proportions
skeleton_bone-NONE = Ingen
skeleton_bone-NECK = Halsens längd
skeleton_bone-NECK-desc = Detta är distansen från mittpunkten av ditt huvud till din nackes bas.
    För att justera det, skaka ditt huvud upp och ner, som om att du säger ja eller luta ditt
    huvud höger eller vänster och modifiera det tills någon rörelse i andra rörelsesensorer är obetydlig.
skeleton_bone-torso_group = Bållängd
skeleton_bone-torso_group-desc = Detta är distansen från din nackes bas till dina höfter.
    För att justera det, modifiera det stående rakt upp tills dina virtuella höfter
    matchar dina riktiga.
skeleton_bone-UPPER_CHEST = Övre bröstkorgens längd
skeleton_bone-UPPER_CHEST-desc = Detta är avståndet från basen av nacken till mitten av bröstkorgen.
    För att justera det, ställ först in "{ skeleton_bone-torso_group }" ordentligt och ändra det sedan i olika ställningar
    (sittande, framåtböjd, liggande osv.) tills din virtuella ryggrad stämmer överens med din verkliga.
skeleton_bone-LOWER_CHEST = Nedre bröstlängd
skeleton_bone-LOWER_CHEST-desc = Detta är avståndet från mitten av bröstkorgen till mitten av ryggraden.
    För att justera det, ställ först in "{ skeleton_bone-torso_group }" ordentligt och ändra det sedan i olika ställningar
    (sittande, framåtböjd, liggande osv.) tills din virtuella ryggrad stämmer överens med din verkliga.
skeleton_bone-UPPER_WAIST = Övre midjelängd
skeleton_bone-UPPER_WAIST-desc = Detta är avståndet från mitten av ryggraden till strax ovanför naveln.
    För att justera det, ställ först in "{ skeleton_bone-torso_group }" ordentligt och ändra det sedan i olika ställningar
    (sittande, framåtböjd, liggande osv.) tills din virtuella ryggrad stämmer överens med din verkliga.
skeleton_bone-LOWER_WAIST = Nedre midjelängd
skeleton_bone-LOWER_WAIST-desc = Detta är avståndet från strax ovanför naveln till strax nedanför den.
    För att justera det, ställ först in "{ skeleton_bone-torso_group }" ordentligt och ändra det sedan i olika ställningar
    (sittande, framåtböjd, liggande osv.) tills din virtuella ryggrad stämmer överens med din verkliga.
skeleton_bone-HIP = Höftlängd
skeleton_bone-HIP-desc = Detta är avståndet från strax nedanför naveln till höfterna.
    För att justera det, ställ först in "{ skeleton_bone-torso_group }" ordentligt och ändra det sedan i olika ställningar
    (sittande, framåtböjd, liggande osv.) tills din virtuella ryggrad stämmer överens med din verkliga.
skeleton_bone-HIPS_WIDTH = Höftbredd
skeleton_bone-HIPS_WIDTH-desc = Detta är distansen mellan början på dina ben.
    För att justera det, utför en full återställning med dina ben raka och modifiera den
    tills dina virtuella ben matchar med dina riktiga horisontellt.
skeleton_bone-leg_group = Benlängd
skeleton_bone-leg_group-desc = Detta är avståndet från höfterna till fötterna.
    För att justera det, ställ först in "{ skeleton_bone-torso_group }" ordentligt och ändra det sedan
    tills dina virtuella fötter är på samma nivå som dina verkliga.
skeleton_bone-UPPER_LEG = Längd på övre delen av benet
skeleton_bone-UPPER_LEG-desc = Detta är avståndet från höfterna till knäna.
    För att justera det, ställ först in "{ skeleton_bone-leg_group }" ordentligt och ändra det sedan
    tills dina virtuella knän är på samma nivå som dina verkliga.
skeleton_bone-LOWER_LEG = Längd på underben
skeleton_bone-LOWER_LEG-desc = Detta är avståndet från knäna till fotlederna.
    För att justera det, ställ först in "{ skeleton_bone-leg_group }" ordentligt och ändra det sedan
    tills dina virtuella knän är på samma nivå som dina verkliga.
skeleton_bone-FOOT_DISTANCE = Fotledshöjd
skeleton_bone-FOOT_DISTANCE-desc = Det vertikala avståndet från fotledens vridpunkt till golvet.
skeleton_bone-FOOT_LENGTH = Fot Längd
skeleton_bone-FOOT_LENGTH-desc = Detta är distansen från dina höftleder till dina tår.
    För att justera det, gå på tå och modifiera det tills dina virtuella fötter stannar på plats.
skeleton_bone-FOOT_SHIFT = Fotförskjutning
skeleton_bone-FOOT_SHIFT-desc = Detta värde är det horisontella avståndet från knäet till fotleden.
    Det flyttar fötternas ankarpunkt för att anpassas till olika skelettstrukturer.
    För att justera det, vinkla en fot nedåt efter kalibrering i spelet. Om benet åker nedåt när du gör det,
    öka värdet; om benet åker uppåt, minska det. Kom ihåg att kalibrera om efter att du ändrat det.
skeleton_bone-SHOULDERS_DISTANCE = Avstånd mellan axlar
skeleton_bone-SHOULDERS_DISTANCE-desc = Detta är det vertikala avståndet från basen av nacken till axlarna.
    För att justera det, sätt "{ skeleton_bone-UPPER_ARM }" till 0 och ändra värdet tills dina virtuella armbågsspårare
    ligger vertikalt i linje med dina verkliga axlar.
skeleton_bone-SHOULDERS_WIDTH = Axlarnas bredd
skeleton_bone-SHOULDERS_WIDTH-desc = Detta är det horisontella avståndet mellan dina axlar.
    För att justera det, sätt "{ skeleton_bone-UPPER_ARM }" till 0 och ändra värdet tills dina virtuella armbågsspårare
    ligger horisontellt i linje med dina verkliga axlar.
skeleton_bone-arm_group = Armlängd
skeleton_bone-arm_group-desc = Detta är avståndet från axlarna till handlederna.
    För att justera det, ställ först in "{ skeleton_bone-SHOULDERS_DISTANCE }" ordentligt, sätt "{ skeleton_bone-HAND }"
    till 0 och ändra det sedan tills dina handspårare ligger i linje med dina handleder.
skeleton_bone-UPPER_ARM = Längd på överarm
skeleton_bone-UPPER_ARM-desc = Detta är avståndet från axlarna till armbågarna.
    För att justera det, ställ först in "{ skeleton_bone-arm_group }" ordentligt och ändra det sedan tills
    dina armbågsspårare ligger i linje med dina verkliga armbågar.
skeleton_bone-LOWER_ARM = Längd på underarm
skeleton_bone-LOWER_ARM-desc = Detta är avståndet från armbågarna till handlederna.
    För att justera det, ställ först in "{ skeleton_bone-arm_group }" ordentligt och ändra det sedan tills
    dina armbågsspårare ligger i linje med dina verkliga armbågar.
skeleton_bone-HAND = Handlängd
skeleton_bone-HAND-desc = Detta är avståndet från handlederna till knogarna.
    För att justera det, ställ först in "{ skeleton_bone-arm_group }" ordentligt och ändra det sedan tills dina
    handspårare ligger vertikalt i linje med dina knogar.

## Tracker reset buttons
reset-reset_all = Återställ alla proportioner
reset-reset_all_warning-reset = Återställ proportioner
reset-reset_all_warning-cancel = Avbryt
reset-full = Fullständig återställning
reset-mounting = Återställning av montering
reset-mounting-feet = Fotkalibrering
reset-mounting-toes = Tåkalibrering
reset-mounting-fingers = Fingerkalibrering
reset-yaw = Återställning av gir
reset-error-mounting-need_full_reset = En fullständig återställning krävs före monteringskalibrering
reset-error-yaw-need_full_reset = En fullständig återställning krävs före yaw-återställning
reset-error-need_positional_head = Stegmontering kräver ett VR-headset eller en positionsspårare
reset-error-no_trackers = Ingen spårare tillgänglig
reset-error-no_feet_tracker = Ingen fotspårare tilldelad / tillgänglig

## Navigation bar
navbar-home = Hem
navbar-devices = Devices
navbar-body_proportions = Kroppsproportioner
navbar-trackers_assign = Tracker Uppgift
navbar-mounting = Kalibrering av montering
navbar-onboarding = Inställningsguide
navbar-recordings = Inspelningar
navbar-settings = Inställningar
navbar-connect_trackers = Anslut spårare

## Biovision hierarchy recording
bvh-start_recording = Spela in BVH
bvh-stop_recording = Spara BVH-inspelning
bvh-recording = Inspelning...
bvh-open_error = Det går inte att öppna BVH-filen. Kontrollera sökvägen och skrivbehörigheterna.
bvh-save_title = Spara BVH-inspelning

## Motion recording and playback
motion-title = Rörelseinspelningar
motion-record = Starta inspelning
motion-open = Öppna inspelning
motion-recent = Senaste inspelningar
motion-forget = Ta bort { $name } från listan över senaste inspelningar
motion-open-folder = Öppna mappen med inspelningen
motion-folder-error = Det gick inte att öppna mappen.
motion-open-error = Det gick inte att öppna { $name }.
motion-record-description = Spela in data från spårare, ändringar av inställningar och kalibreringar.
motion-open-description = Spela upp en .dangofbt_rec-fil och granska varje åtgärd.
motion-starting = Startar inspelningen…
motion-recording = Spelar in · { $time }
motion-saving = Sparar inspelningen…
motion-saved = Inspelningen sparades · { $time }
motion-error = Inspelningen misslyckades · { $time }
motion-background = Inspelningen fortsätter på andra sidor. Använd fältet längst upp för att stoppa och spara inspelningen.
motion-stop = Stoppa och spara
motion-hide = Tillbaka till spårning
motion-review = Granska inspelningen
motion-info = Spårare: { $count } · { $build } · { $platform }
motion-back = Stäng inspelningen
motion-incomplete = Inspelningen avbröts. Endast den del som kunde återställas är tillgänglig.
motion-offline = Offlineuppspelning
motion-comparison = Inspelningen gjordes med en annan programversion eller på en annan plattform. Du kan jämföra rörelserna, men räkna med små skillnader.
motion-timeline = Uppspelningsposition
motion-prev = Föregående bildruta
motion-next = Nästa bildruta
motion-play = Spela upp
motion-pause = Pausa
motion-rewind = { $seconds } s bakåt
motion-forward = { $seconds } s framåt
motion-speed = Hastighet
motion-events = Händelser
motion-inspect = Inspektera
motion-excerpt = Klipp
motion-no-events = Det finns inga händelser i den här inspelningen.
motion-in = Ange startpunkt
motion-out = Ange slutpunkt
motion-export = Spara klipp som…
motion-exported = Klippet sparades.

## Tracking pause
tracking-unpaused = Pausa spårning
tracking-paused = Avbryt spårning

## Widget: Developer settings
widget-developer_mode = Utvecklarläge
widget-developer_mode-high_contrast = Hög kontrast
widget-developer_mode-precise_rotation = Exakt rotation
widget-developer_mode-fast_data_feed = Snabb dataflöde
widget-developer_mode-raw_slime_rotation = Rå rotation

## Widget: IMU Visualizer
widget-imu_visualizer = Rotation
widget-imu_visualizer-preview = Förhandsvisa
widget-imu_visualizer-hide = Göm
widget-imu_visualizer-rotation_raw = Rå rotation
widget-imu_visualizer-rotation_preview = Förhandsgranska rotation
widget-imu_visualizer-acceleration = Acceleration
widget-imu_visualizer-position = Position
widget-imu_visualizer-continuous_calibration = Kontinuerlig kalibrering

## Tracker status
tracker-status-none = Ingen status
tracker-status-busy = Upptagen
tracker-status-error = Fel
tracker-status-disconnected = Frånkopplad
tracker-status-occluded = Ocklusivt
tracker-status-ok = Okej
tracker-status-timed_out = Tid ute
tracker-status-sleeping = Viloläge

## Tracker status columns
tracker-table-column-name = Namn
tracker-table-column-type = Typ
tracker-table-column-battery = Batteri
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Temperatur i Celsius:
tracker-table-column-linear-acceleration = Accel. X/Y/Z
tracker-table-column-rotation = Rotation X/Y/Z
tracker-table-column-position = Position X/Y/Z
tracker-table-column-continuous_calibration = Kontinuerlig kalibrering
tracker-table-column-url = WEBBADRESS
tracker-table-column-pairing_id = Parnings-ID

## Tracker rotation
tracker-rotation-front = Fram
tracker-rotation-front_left = Fram-vänster
tracker-rotation-front_right = Fram-höger
tracker-rotation-left = Vänster
tracker-rotation-right = Höger
tracker-rotation-back = Bak
tracker-rotation-back_left = Bak-väster
tracker-rotation-back_right = Bak-höger
tracker-rotation-custom = Egenanpassad
tracker-rotation-mounting_reset = (använder orientering från monteringsåterställning)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Tillverkare
tracker-infos-display_name = Visa namn
tracker-infos-custom_name = Anpassat namn
tracker-infos-url = URL för spårare
tracker-infos-hardware_identifier = Hårdvaru-ID
tracker-infos-mac_address = MAC-adress
tracker-infos-imu = IMU-sensor
tracker-infos-board_type = Huvudkrets
tracker-infos-network_version = Protokollsversion
tracker-infos-pairing_id = Parnings-ID
tracker-infos-magnetometer = Magnetometer
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] Avaktiverad
    [ENABLED] Aktiverad
    *[NOT_SUPPORTED] Ej stödd
    }
tracker-infos-packet_loss = Paketförlust
tracker-infos-packets_lost = Förlorade paket
tracker-infos-packets_received = Mottagna paket

## Tracker settings
tracker-settings-back = Gå tillbaka till trackerslistan
tracker-settings-title = Inställningar för spårare
tracker-settings-assignment_section = Uppdrag
tracker-settings-assignment_section-description = Vilken del av kroppen som spåraren är kopplad till.
tracker-settings-mounting_section = Monteringsriktning
tracker-settings-mounting_section-description = Var är spårningsenheten monterad?
tracker-settings-mounting_section-edit = Redigera montering
tracker-settings-use_mag = Aktivera magnetometer på denna sensorn.

# Multiline!
tracker-settings-use_mag-description = Ska denna spårare använda sin magnetometer för att minska drift när användning av magnetometer är tillåten? <b>Stäng inte av spåraren medan du ändrar detta!</b>

    Du måste tillåta användning av magnetometer först, <magSetting>klicka här för att gå till inställningen</magSetting>.
tracker-settings-use_mag-label = Tillåt magnetometer

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Benförskjutning
tracker-settings-bone_offset_section-description = Benets förskjutning från denna spårare, i meter.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Sensorns namn
tracker-settings-name_section-description = Ge den ett gulligt smeknamn :)
tracker-settings-name_section-placeholder = Bokstensmannens vänstra ben
tracker-settings-name_section-label = Sensorns namn
tracker-settings-name_section-save_error = Kunde inte spara spårarens namn.
tracker-settings-forget = Glöm spårning
tracker-settings-forget-description = Kopplar från spåraren och tar bort den från { -app-name }, tillsammans med dess sparade inställningar (kroppsdel, montering, namn). Om den fortfarande är påslagen visas den under nya spårare på startsidan så att du kan lägga till den igen.
tracker-settings-forget-label = Glöm spårning
tracker-settings-forget-modal-title = Glöm denna spårare?
tracker-settings-forget-modal-cancel = Avbryt
tracker-settings-forget-modal-confirm = Glöm spårare
tracker-settings-imu_graphs-title = Realtidsdata för spårare
tracker-settings-imu_graphs-raw_accel = Rå acceleration
tracker-settings-imu_graphs-linear_accel = Linjär acceleration
tracker-settings-imu_graphs-raw_rotation = Rå rotation
tracker-settings-imu_graphs-rotation = Rotation
tracker-settings-imu_graphs-live-pause = Pausa realtidsflöde
tracker-settings-imu_graphs-live-resume = Återuppta realtidsflöde
tracker-settings-update-unavailable-v2 = Inga versioner hittades
tracker-settings-update-incompatible = Kan inte uppdatera. Inkompatibelt kretskort eller inkompatibel firmware-version
tracker-settings-update-low-battery = Kan ej uppdatera. Batteriet är under 50%
tracker-settings-update-up_to_date = Uppdaterad
tracker-settings-update-blocked = Uppdatering är inte tillgänglig; ingen annan version finns.
tracker-settings-update = Uppdatera nu
tracker-settings-update-title = Mjukvaroversion
tracker-settings-current-version = Nuvarande
tracker-settings-latest-version = Senaste
tracker-settings-build-date = Byggdatum
tracker-settings-bootloader = Bootloader
device-firmware-target = Målkort
device-firmware-size = Storlek på fast programvara
device-firmware-ota = OTA-protokoll
device-firmware-flash-base = Flashminnets basadress
device-firmware-refresh = Uppdatera information om fast programvara
device-firmware-pending = Uppdaterar…
device-firmware-success = Informationen uppdaterad
device-firmware-failed = Kunde inte uppdatera informationen

## Dongle settings
dongle-infos-model = Modell
dongle-infos-hardware_revision = Revision av hårdvara
dongle-status-connected = Ansluten
dongle-status-disconnected = Frånkopplad
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Gå tillbaka till trackerslistan
dongle-settings-title = Dongelinställningar
dongle-settings-name_section = Dongelnamn
dongle-settings-name_section-description = Ge den ett gulligt smeknamn :3
dongle-settings-name_section-placeholder = Futuras usb-pryl
dongle-settings-update = Uppdatera nu
dongle-settings-update-title = Mjukvaroversion
dongle-settings-paired_trackers = Parkopplade spårare
dongle-settings-paired_trackers-empty = Inga spårare har parkopplats med denna dongel än.
dongle-settings-pair = Parkoppla spårare
dongle-settings-forget_tracker = Glöm
dongle-settings-forget_tracker_aria = Glöm { $name }
dongle-settings-telemetry-title = Realtidstelemetri
dongle-settings-telemetry-select_trackers = Välj spårare
dongle-settings-telemetry-select_trackers-summary = { $count } av { $total } spårare
dongle-settings-telemetry-show_min_max = Min/Max
dongle-settings-telemetry-chart_rssi = Signalstyrka (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Paketförlust · %
dongle-settings-telemetry-chart_gaps = Bortfallsluckor · TPS-relativa paketluckor
dongle-settings-telemetry-footnote = Bortfallsluckor markerar områden där paketuppdateringar fördröjdes i förhållande till spårarens TPS-frekvens. Mörkare och bredare markeringar indikerar längre avbrott.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Pausa realtidsflöde
dongle-settings-telemetry-live-resume = Återuppta realtidsflöde

## Tracker part card info
tracker-part_card-unassigned = Ej tilldelad

## Body assignment menu
body_assignment_menu = Var vill du att den här trackern ska vara?
body_assignment_menu-description = Välj en plats där du vill att denna tracker ska tilldelas. Alternativt kan du välja att hantera alla trackers på en gång istället för en och en.
body_assignment_menu-manage_trackers = Hantera alla spårare

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Varning:</b> En halsboja kan vara livsfarlig om den sitter för hårt,
    då kan remmen skära av blodcirkulationen till huvudet!
tracker_selection_menu-neck_warning-done = Jag förstår riskerna
tracker_selection_menu-neck_warning-cancel = Avbryt

## Mounting menu
mounting_selection_menu = Var vill du att den här trackern ska vara?
mounting_selection_menu-close = Stäng

## Sidebar settings
settings-advanced_section = Avancerade inställningar
settings-sidebar-profiles = Profiler
settings-profiles-settings = Inställningsprofiler
settings-profiles-settings-description = Din konfiguration: spårare, utdata, återställningar, snabbtangenter och alla andra inställningar. Byte tillämpas direkt.
settings-profiles-user = Användarprofiler
settings-profiles-user-description = Personen som bär spårarna: längd och kroppsproportioner.
settings-profiles-new_settings = Ny profil
settings-profiles-new_user = Ny profil
settings-profiles-default_name = Profil { $n }
settings-profiles-start_from = Utgå från
settings-profiles-start_from-defaults = Standardvärden
settings-profiles-start_from-copy = Kopia av { $name }
settings-profiles-name = Profilnamn
settings-profiles-create = Skapa
settings-profiles-save = Spara
settings-profiles-cancel = Avbryt
settings-profiles-rename = Byt namn
settings-profiles-duplicate = Duplicera
settings-profiles-delete = Ta bort
settings-profiles-delete-active = Välj en annan profil för att ta bort denna
settings-profiles-delete_action = Ta bort
settings-profiles-delete_confirm = Ta bort "{ $name }"? Detta kan inte ångras.
settings-profiles-copy_name = { $name } kopia
settings-profiles-error-invalid_kind = Profiltypen saknas.
settings-profiles-error-invalid_name = Namn får endast innehålla bokstäver, siffror, mellanslag, - och _, upp till 64 tecken.
settings-profiles-error-already_exists = Det finns redan en profil med detta namn.
settings-profiles-error-not_found = Denna profil finns inte längre.
settings-profiles-error-is_active = Den valda profilen kan inte tas bort. Välj en annan profil först.
settings-sidebar-search = Sök bland inställningar och sidor
settings-sidebar-search-empty = Inget matchar din sökning
settings-sidebar-search-hint = Skriv för att söka bland alla inställningar och sidor
settings-sidebar-search-navigate = Navigera
settings-sidebar-search-open = Öppna
settings-sidebar-search-close = Stäng
settings-search-section-page = Sida
settings-search-manual_proportions = Manuella proportioner
settings-sidebar-general = Allmänt
settings-sidebar-outputs = Utdata
settings-sidebar-routing = Benroutning
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Återställningar
settings-sidebar-continuous_calibration = Kontinuerlig kalibrering
settings-sidebar-tracking = Spårning
settings-sidebar-trackers = Spårare
settings-sidebar-interface = Gränssnitt
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap och VMC
settings-sidebar-utils = Verktyg
settings-sidebar-serial = Seriell konsol
settings-sidebar-logs = Loggar
settings-sidebar-appearance = Utseende
settings-sidebar-home = Startsida
settings-sidebar-checklist = Checklista för spårning
settings-sidebar-behavior = Beteende
settings-sidebar-firmware-tool = DIY Mjukvaroverktyg
settings-sidebar-vrc_warnings = VRChat Config varningar
settings-sidebar-advanced = Avancerat

## Bone routing settings
settings-routing = Benroutning
settings-routing-description = Välj vad varje utdata ska skicka.
    SteamVR/Monado, VRChat OSC och VMC kan få varsin uppsättning kroppsdelar.
settings-routing-mode = Dirigeringsläge
settings-routing-automatic-label = Automatisk dirigering
settings-routing-automatic-description = Skickar varje ben till den bästa utgången så att inget skickas två gånger. Stäng av detta för att själv välja utgångar för varje ben.
settings-routing-bone = Ben
settings-routing-cell-required = Obligatoriskt för den här utgången
settings-routing-cell-unavailable = Utgången är inte tillgänglig på den här plattformen
settings-routing-cell-duplicate = Benet dirigeras till flera utgångar, vilket kan visa duplicerade spårare i program
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] dirigeras
    *[other] dirigeras
    } till flera utgångar ({ $outputs }), vilket kan visa duplicerade spårare i program.
settings-routing-outputs = Utgångar
settings-routing-bones = Ben
settings-routing-bones-description = Stäng av Automatisk för att själv välja ben för varje utgång.
settings-routing-legend-sent = Skickas
settings-routing-legend-not_sent = Stöds, skickas inte
settings-routing-legend-unsupported = Stöds inte
settings-routing-legend-editable = Kan växlas
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $routed } av { $accepts } ben dirigerade
settings-routing-output-badge-sending = Skickar
settings-routing-output-sending-description = Ansluten och tar emot ben.
settings-routing-output-badge-stopped = Körs inte
settings-routing-output-stopped-description = SteamVR- eller Monado-drivrutinen är inte ansluten.
settings-routing-output-badge-idle = Inaktiv
settings-routing-output-idle-description = Aktiverad, men ingen fjärrslutpunkt har hittats.
settings-routing-output-badge-off = Av
settings-routing-output-off-description = Inaktiverad i sina inställningar.
settings-routing-output-badge-empty = Inget dirigerat
settings-routing-output-empty-description = Aktiverad, men inga ben har dirigerats dit.
settings-routing-output-badge-unavailable = Otillgänglig
settings-routing-output-unavailable-description = Utgången är inte tillgänglig på den här plattformen.
settings-routing-group-spine = Ryggrad och bål
settings-routing-group-legs = Ben
settings-routing-group-arms = Armar
settings-routing-group-fingers = Fingrar
settings-routing-row-left_fingers = Vänster fingrar
settings-routing-row-right_fingers = Höger fingrar
settings-routing-group-toes = Tår
settings-routing-row-left_toes = Vänster tår
settings-routing-row-right_toes = Höger tår
settings-routing-hands-warning = När en kompatibel handkontroll är ansluten skickar { -app-name } data för de fingerleder som spåras. Utan handkontroll används en virtuell hand i stället.
settings-routing-hands-question = Vill du skicka data för den här handen till SteamVR?
settings-routing-hands-warning-cancel = Avbryt
settings-routing-hands-warning-done = Dirigera händer
settings-routing-skeletal_hands = Skicka handens data till SteamVR för att spåra fingrarna. Kompatibla handkontroller behåller sina funktioner och skickar data för leder som inte spåras.
settings-routing-legs-foot_merge_note = För utdata med virtuella trackers slås vrist- (underben-) och fottrackers ihop till en fottracker per ben, så färre virtuella trackers kan skickas än du bär. VMC skickar fortfarande underbens- och fotben separat.
settings-routing-virtual_hand_suppressed-note = Fingerspårning fortsätter under reservspårning av handkontrollen. Utan handkontroll behöver en virtuell hand en IMU på handleden och en fingersensor på samma hand.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Inställningar för SlimeVR-drivrutinen, som används av både SteamVR och Monado.
settings-driver-output_group = Utgång
settings-driver-data_group = Data som skickas
settings-driver-enable = Aktivera
settings-driver-enable-description = Skicka dina spårare till och ta emot spårare från SteamVR eller Monado via SlimeVR-drivrutinen. Om detta är avstängt kan de inte ansluta till { -app-name } alls.
settings-driver-status-title = Status
settings-driver-status-connection = Drivrutinsanslutning
settings-driver-status-badge-connected = Ansluten
settings-driver-status-badge-waiting = Väntar
settings-driver-status-badge-disabled = Av
settings-driver-status-badge-unavailable = Otillgänglig
settings-driver-status-badge-not_sending = Skickar inte
settings-driver-status-connection-connected = En drivrutin är ansluten och tar emot dina spårare.
settings-driver-status-connection-input_only = Utdata för virtuella trackers är avstängd; indata från headset och handkontroller förblir aktiva.
settings-driver-status-connection-no_trackers = En drivrutin är ansluten, men inga virtuella trackers skickas.
settings-driver-status-connection-waiting = Väntar på att SteamVR eller Monado ska ansluta via SlimeVR-drivrutinen.
settings-driver-status-connection-disabled = Avstängd, så inget kan ansluta.
settings-driver-status-connection-unavailable = Den här utgången finns inte på den här plattformen.
settings-driver-status-trackers = Virtuella trackers
settings-driver-status-trackers-count =
    { $count ->
    [one] 1 virtuell tracker
    *[other] { $count } virtuella trackers
    }
settings-driver-status-trackers-off = Utdata för trackers till SteamVR är avstängd. Indata från headset och handkontroller förblir aktiva.
settings-driver-status-trackers-empty-auto = Inga virtuella trackers är tillgängliga för automatisk sändning just nu. Kontrollera trackertilldelningar och «Benroutning».
settings-driver-status-trackers-empty-manual = Inga virtuella trackers skickas just nu. Kontrollera valda ben i «Benroutning» och inställningar för handspårning.
settings-driver-foot_merge_note = Vrist- (underben-) och fottrackers slås ihop till en fottracker per ben, så SteamVR / Monado kan visa färre trackers än du bär.
settings-driver-bones = Ben som skickas
settings-driver-bones-description = Vilka ben den här utgången skickar konfigureras i Bendirigering.
settings-driver-bones-link = Öppna Bendirigering
settings-driver-velocity = Skicka hastighet
settings-driver-velocity-description = Skicka linjär hastighet och vinkelhastighet till drivrutinen. Möjliggör positionsförutsägelse för spårare i SteamVR/Monado samt kompatibilitet med program som förväntar sig dessa data.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Reservspårning för handkontroller
settings-driver-controller_fallback-description = Styr SteamVR-handkontroller från kalibrerade arm- och hand-IMU-trackers när optisk handkontrollspårning tappas eller avviker. Kräver den medföljande { -app-name } OpenVR-drivrutinen.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Aktivera reservspårning för handkontroller
settings-driver-controller_fallback-enable-description = Kräver kalibrerade IMU-trackers för överarm, underarm och hand på varje hand som stöds samt ett 6DoF-headset. Utför en fullständig återställning medan du håller dina spårade handkontroller för att para ihop den fasta förskjutningen.
settings-driver-controller_fallback-deadzone = Dödzon för pose
settings-driver-controller_fallback-deadzone-description = Avståndströskel mellan IMU- och handkontrollposition innan reservspårningen tar över.
settings-driver-controller_fallback-interpolation = Mjuk överlämning
settings-driver-controller_fallback-interpolation-description = Blandar handkontrollens position och rotation mjukt när reservspårning aktiveras och lämnas inom interpolationsintervallet.
settings-driver-controller_fallback-interpolation_range = Interpolationsintervall
settings-driver-controller_fallback-interpolation_range-description = Maximalt avstånd över vilket överlämningsblandning tillämpas. Hopp större än detta växlar omedelbart.
steamvr-fingers-reconnect-left = Stäng av och sätt på vänster handkontroll igen för att aktivera fingerspårning.
steamvr-fingers-reconnect-right = Stäng av och sätt på höger handkontroll igen för att aktivera fingerspårning.
steamvr-fingers-reconnect-both = Stäng av och sätt på båda handkontrollerna igen för att aktivera fingerspårning.
settings-driver-controller_fallback-left_hand = Vänster handkontroll
settings-driver-controller_fallback-right_hand = Höger handkontroll
settings-driver-controller_fallback-virtual_hand_suppressed = Den virtuella handledsspåraren är pausad för att undvika dubbla poser. Fingerspårning är fortfarande tillgänglig.
settings-driver-controller_fallback-hook-peer_unsupported = Den anslutna drivrutinen stöder inte tillägg för reservspårning av handkontroller. Byt till den medföljande { -app-name } OpenVR-drivrutinen.
settings-driver-controller_fallback-hook-runtime_unsupported = Infångning av handkontrollpose stöds inte på den här plattformsarkitekturen.
settings-driver-controller_fallback-hook-install_failed = Kunde inte installera SteamVR-kroken för handkontrollpose i den här sessionen.
settings-driver-controller_fallback-state-unavailable = Otillgänglig
settings-driver-controller_fallback-state-checking = Kontrollerar
settings-driver-controller_fallback-state-needs_full_reset = Kräver fullständig återställning
settings-driver-controller_fallback-state-pairing = Parkopplar
settings-driver-controller_fallback-state-armed = Redo
settings-driver-controller_fallback-state-overriding = Reserv aktiv
settings-driver-controller_fallback-state-recovering = Lämnar tillbaka
settings-driver-controller_fallback-state-suspended = Pausad
settings-driver-controller_fallback-state_desc-unavailable = Reservspårning är inte aktiv för den här handen.
settings-driver-controller_fallback-state_desc-checking = Verifierar handkontrollens koordinatsystem mot SteamVR innan aktivering.
settings-driver-controller_fallback-state_desc-needs_full_reset = Utför en fullständig återställning medan du håller den spårade handkontrollen för att para ihop förskjutningen.
settings-driver-controller_fallback-state_desc-pairing = Håll stilla en kort stund för att låsa förskjutningen mellan handkontroll och hand.
settings-driver-controller_fallback-state_desc-armed = Övervakar optisk handkontrollspårning; redo att ta över vid bortfall.
settings-driver-controller_fallback-state_desc-overriding = Styr handkontrollens pose från dina arm- och hand-IMU-trackers.
settings-driver-controller_fallback-state_desc-recovering = Blandar mjukt tillbaka till inbyggd handkontrollspårning.
settings-driver-controller_fallback-state_desc-suspended = Tillfälligt pausad medan spårningen är pausad eller IMU-data är inaktuella.
settings-driver-controller_fallback-availability-missing_hand_imu = Tilldela en fysisk IMU-tracker till den här handen.
settings-driver-controller_fallback-availability-missing_arm_imu = Tilldela fysiska IMU-trackers för överarm och underarm på den här sidan.
settings-driver-controller_fallback-availability-needs_imu_calibration = Slutför en fullständig återställning för att kalibrera arm- och hand-IMU:er först.
settings-driver-controller_fallback-availability-source_unavailable = En eller flera arm-/hand-IMU-trackers är offline eller otillgängliga.
settings-driver-controller_fallback-availability-no_positional_head = Väntar på en aktiv 6DoF-headsetposition.
settings-driver-controller_fallback-availability-depends_on_controller = Armkedjan är beroende av en SteamVR-handkontroll; tilldela fysiska IMU:er för att undvika en återkopplingsloop.
settings-driver-controller_fallback-availability-paused = Spårningen är för närvarande pausad.
settings-driver-controller_fallback-availability-reset_in_progress = Återställning pågår.
settings-driver-controller_fallback-reason-tracking_lost = Inbyggd handkontrollspårning förlorad; styr från IMU:er.
settings-driver-controller_fallback-reason-stalled = Poseströmmen från inbyggd handkontroll har stannat; styr från IMU:er.
settings-driver-controller_fallback-reason-diverged = Handkontrollens pose avvek utanför dödzonen; styr från IMU:er.
settings-driver-controller_fallback-reason-awaiting_native_motion = Rör handkontrollen lätt i synfältet för att bekräfta att optisk spårning har återställts.
settings-driver-controller_fallback-reason-native_model_disagreement = Den inbyggda handkontrollen rör sig mjukt men stämmer inte överens med IMU-posen; kalibrera om med en fullständig återställning.
settings-driver-controller_fallback-reason-transform_mismatch = Självkontrollen av handkontrollens koordinatsystem matchade inte SteamVR:s råposer; överstyrning inaktiverad av säkerhetsskäl.
settings-driver-controller_fallback-reason-no_controller = Ingen ansluten SteamVR-handkontroll upptäcktes för den här handen.
settings-driver-controller_fallback-reason-space_unknown = Väntar på SteamVR-transform för stående spelutrymme.
settings-driver-controller_fallback-reason-source_stale = Poseströmmen från arm-/hand-IMU blev inaktuell; lämnade tillbaka till inbyggd spårning.
settings-driver-controller_fallback-reason-budget_exhausted = Tidsgränsen för kortvarig skymning har nåtts. Väntar på att handkontrollen ska spåras igen.
settings-driver-controller_fallback-mode-two_imu_armed = IMU:erna på överarmen och underarmen är redo att ta över om handkontrollen skyms kortvarigt.
settings-driver-controller_fallback-mode-two_imu_overriding = IMU:erna på överarmen och underarmen sköter spårningen medan handkontrollen är skymd.

## Tracker mechanics
settings-general-mounting_method = Metod för monteringskalibrering
settings-general-mounting_method-pose_only = Används endast vid monteringskalibrering med pose.
settings-general-mounting_method-description = Vilken metod för monteringskalibrering som ska användas för att kalibrera dina spårares monteringsriktning.
settings-general-tracker_mechanics-filtering = Filtrering
settings-general-tracker_mechanics-filtering-smoothing-strength = Utjämningsstyrka
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Jämnar ut rörelser. Ange 0 för att inaktivera.
settings-general-tracker_mechanics-filtering-prediction-strength = Förutsägelsestyrka
settings-general-tracker_mechanics-filtering-prediction-strength-description = Kompenserar för fördröjning. Ange 0 för att inaktivera.
settings-general-fk_settings-reset_behaviour_group = Återställningsbeteende
settings-general-tracker_mechanics-yaw-reset-smooth-time = Tid för utjämning av Yaw reset (0s avaktiverar utjämning)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Jämnar ut spårarnas rotationer vid en yaw-återställning. 0 s inaktiverar utjämning.
settings-general-tracker_mechanics-save_mounting_reset = Spara automatisk montering återställning kalibrering
settings-general-tracker_mechanics-save_mounting_reset-description = Sparar de automatiska kalibreringarna för återställning av montering för trackers mellan omstarter. Användbart när du bär en dräkt där trackers inte flyttas mellan sessionerna. <b>Rekommenderas inte för normala användare!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Automatisk liggande gir-återställning
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Riktar automatiskt in horisontell gir med hjälp av huvudets och benens längdaxlar när du ligger på rygg eller på sidan.
    Håll benen raka och hakan neutral vid återställning på sidan.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = På en iPad med ett chip i M-serien aktiverar du SlimeNRF under Inställningar → Allmänt → Drivrutiner.
hid-forward-title = Fjärranslutna mottagare
hid-forward-description = Ta emot eller vidarebefordra SlimeNRF USB-mottagare över nätverket.
hid-forward-host = Ta emot
hid-forward-relay = Vidarebefordra
hid-forward-host-help = Använd mottagare som är anslutna till en annan enhet. Börja lyssna och parkoppla enheterna.
hid-forward-relay-help = Vidarebefordra dina USB-mottagare till en betrodd värd. Värden kan styra dem och uppdatera deras fasta programvara.
hid-forward-name = Enhetsnamn
hid-forward-port = UDP-port
hid-forward-port-error = Ange en port mellan 1 och 65535.
hid-forward-target = Värdadress eller parkopplingslänk
hid-forward-search = Sök efter värdar
hid-forward-searching = Söker efter värdar i nätverket…
hid-forward-verify = Jämför koderna på båda enheterna. Parkoppla endast om de stämmer överens.
hid-forward-match = Koderna stämmer
hid-forward-reject = Avvisa
hid-forward-wait = Väntar på den andra enheten…
hid-forward-link-help = Använd adressen för manuell parkoppling eller skicka en engångslänk privat. En ny länk upphäver den förra.
hid-forward-copy = Kopiera parkopplingslänk
hid-forward-cancel-link = Återkalla länk
hid-forward-trusted = Betrodda enheter
hid-forward-forget = Glöm ”{ $name }”?
hid-forward-remote = Fjärransluten
hid-forward-network = Nätverksförlust { $loss }
hid-forward-radio = Radioförlust { $loss }
hid-forward-jitter = Jitter { $time }
hid-forward-redundancy = Redundans { $mode }
hid-forward-permission = Åtkomst till det lokala nätverket
hid-forward-permission-help = Tillåt åtkomst för att hitta enheter och ansluta till en värd i nätverket.
hid-forward-allow = Tillåt åtkomst
hid-forward-awake = Håll skärmen på under vidarebefordran
hid-forward-awake-help = Wi-Fi med låg fördröjning fungerar bara när appen är i förgrunden och skärmen är på.
hid-forward-active = Aktiva spårare och vidarebefordrade mottagare · { $count }
hid-forward-invalid-target = Ange en giltig värdadress och port eller en parkopplingslänk.
hid-forward-denied = Parkopplingen nekades eller löpte ut. Börja om på båda enheterna.
hid-forward-pin-changed = Värdens identitet har ändrats. Kontrollera enheten innan du tar bort den sparade identiteten.
hid-forward-interfaces = Tillgängliga gränssnitt
hid-forward-redundancy-mode = Rörelseredundans
hid-forward-redundancy-mode-help = Automatiskt aktiverar paketkopior endast när nätverksförlust upptäcks. Tvinga en fast nivå för stört Wi-Fi eller testning.
hid-forward-redundancy-auto = Automatiskt
hid-forward-redundancy-off = Av
hid-forward-redundancy-copy1 = Tvinga Copy-1
hid-forward-redundancy-copy2 = Tvinga Copy-2
hid-forward-battery = Batterianvändning i bakgrunden
hid-forward-battery-restricted = Optimerad
hid-forward-battery-unrestricted = Obegränsad
hid-forward-battery-restricted-help = Batterioptimering kan pausa eller koppla från vidarebefordran när skärmen släcks. Tillåt obegränsad bakgrundsanvändning för stabil vidarebefordran med släckt skärm.
hid-forward-battery-unrestricted-help = Obegränsad bakgrundsanvändning är aktiverad. Vissa enheter kan ändå begränsa Wi-Fi-latens eller USB-ström när skärmen är släckt.
hid-forward-battery-allow = Tillåt obegränsad
hid-forward-service-inactive = Androids förgrundstjänst för spårning körs inte. Öppna appen igen eller tillåt aviseringar och bakgrundsaktivitet i systeminställningarna.
settings-general-tracker_mechanics-magnetometer_group = Magnetometer · Wi-Fi-spårare
settings-general-tracker_mechanics-connection_group = Anslutning
settings-general-tracker_mechanics-use_mag_on_all_trackers = Använd magnetometern på alla IMU-sensorer som stödjer det
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Använder magnetometern på alla spårare som har kompatibel fast programvara för det, vilket minskar drift i stabila magnetiska miljöer.
    Kan inaktiveras per spårare i spårarens inställningar. <b>Stäng inte av några spårare medan du växlar detta!</b>
settings-general-tracker_mechanics-trackers_over_usb = Spårare via USB
settings-general-tracker_mechanics-trackers_over_usb-description = Aktiverar mottagning av HID-spårardata via USB. Se till att anslutna spårare har <b>anslutning via HID</b> aktiverat!
settings-general-tracker_mechanics-timeout_delay = Timeout-fördröjning
settings-general-tracker_mechanics-timeout_delay-description = Hur lång tid det tar innan en spårare markeras som "{ tracker-status-disconnected }" när anslutningen tappas.
settings-continuous_calibration-description = Varje 6-axlig spårare korrigerar sin egen yaw-drift i vila. Under rörelse använder kalibreringen ledrörelser och bålens förflyttning. Snabba vändningar och stötar pausar benkorrigeringarna. Spårare med magnetometer eller optisk referens behåller sin egen riktning.
settings-continuous_calibration-enabled-label = Aktivera kontinuerlig kalibrering
settings-continuous_calibration-enabled-label-description = Slå på eller av automatisk yaw-driftkorrigering för alla 6-axliga IMU-spårare utan riktningsreferens. När du stänger av funktionen raderas inlärda riktningskorrigeringar.
settings-continuous_calibration-status_group = Status
settings-continuous_calibration-status-correction = Korrigering
settings-continuous_calibration-status-position = Aktuell detekterad position
settings-continuous_calibration-position-unknown = Känns inte igen
settings-continuous_calibration-position-standing = Stående
settings-continuous_calibration-position-sitting = Sittande
settings-continuous_calibration-position-flat = På golvet
settings-continuous_calibration-position-kneeling = Knästående
settings-continuous_calibration-trackers-missing = Ingen spårare för: { $parts }.
settings-continuous_calibration-status-badge-disabled = Av
settings-continuous_calibration-status-badge-correcting = Aktiv
settings-continuous_calibration-status-badge-not_correcting = Korrigerar inte
settings-continuous_calibration-status-text-disabled = Aktivera kontinuerlig kalibrering för att automatiskt stabilisera yaw-drift i 6-axliga IMU:er.
settings-continuous_calibration-status-text-correcting = Kalibreringen behåller den senaste korrigeringen när rörelse gör det svårt att mäta drift.
settings-continuous_calibration-trackers_group = Aktiva trackrar
settings-continuous_calibration-tracker-tracking = Spårar
settings-continuous_calibration-tracker-bypass-mag = Magnetometer
settings-continuous_calibration-tracker-bypass-ref = Optisk referens
settings-continuous_calibration-tracker-none = Inga tilldelade trackrar anslutna ännu.
settings-continuous_calibration-tracker-sigma = Osäkerhet ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Montering ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Spårare i rörelse korrigeras inte i den här posen.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Redo
settings-continuous_calibration-status-badge-pose-not_recorded = Inte inspelad
settings-continuous_calibration-status-badge-pose-disabled = Avstängd
settings-continuous_calibration-status-badge-pose-unknown = Ej igenkänd
settings-continuous_calibration-status-pose-ready = Spårare i rörelse kan korrigeras med den här posen.
settings-continuous_calibration-status-pose-not_recorded = Spela in den här posen så att spårare i rörelse kan korrigeras i den.
settings-continuous_calibration-status-pose-disabled = Den här posen är avstängd, så spårare i rörelse korrigeras inte i den.
settings-continuous_calibration-status-pose-unknown = Din position matchar inte någon pose, så spårare i rörelse korrigeras inte.
settings-continuous_calibration-status-largest_correction = Största korrigering
settings-continuous_calibration-status-largest_correction-part = { $part }, sedan din senaste återställning.
settings-continuous_calibration-status-largest_correction-none = Ingen spårare har korrigerats sedan din senaste återställning.
settings-continuous_calibration-status-largest_correction-off = Inget korrigeras medan kontinuerlig kalibrering är avstängd.
settings-continuous_calibration-poses_group = Avslappnade poser
settings-continuous_calibration-poses_group-description = Stay Aligned behöver veta hur dina ben vilar i varje pose du spelar i. Spela in de du använder. Endast dina ben och din bål används; dina armar och händer kan vara var som helst.
settings-continuous_calibration-pose-standing = Stående
settings-continuous_calibration-pose-standing-description = Stå avslappnad med benen i sin naturliga ställning.
settings-continuous_calibration-pose-sitting = Sittande på en stol
settings-continuous_calibration-pose-sitting-description = Sitt avslappnad på en stol med fötterna i golvet.
settings-continuous_calibration-pose-flat = Sittande på golvet eller liggande på rygg
settings-continuous_calibration-pose-flat-description = Sitt avslappnad på golvet med benen framför dig.
settings-continuous_calibration-badge-recorded = Inspelad
settings-continuous_calibration-badge-not_recorded = Inte inspelad
settings-continuous_calibration-badge-default = Standard
settings-continuous_calibration-record = Spela in
settings-continuous_calibration-record_again = Spela in igen
settings-continuous_calibration-toggle-record_first = Spela in den här posen först
settings-continuous_calibration-debug-label = Avbuggning
settings-continuous_calibration-debug-description = Bifoga dina inställningar när du rapporterar problem med kontinuerlig kalibrering.
settings-continuous_calibration-debug-copy-label = Kopiera inställningar till urklipp
settings-continuous_calibration-debug-copy-short = Kopiera

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Avbryt
settings-continuous_calibration-recorder-step-trackers = Spårare
settings-continuous_calibration-recorder-step-full_reset = Fullständig återställning
settings-continuous_calibration-recorder-step-mounting = Monteringskalibrering
settings-continuous_calibration-recorder-step-feet_mounting = Fotkalibrering
settings-continuous_calibration-recorder-step-record = Spela in pose
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned behöver en bröst-, midje- eller höftspårare samt båda låren och båda fotlederna.
settings-continuous_calibration-recorder-trackers-assign = Tilldela spårare
settings-continuous_calibration-recorder-full_reset-intro = Poser mäts utifrån kalibrerade spårare, så dina spårare behöver en fullständig återställning först.
settings-continuous_calibration-recorder-mounting-intro = Dina bens riktning mäts utifrån hur spårarna är monterade, så de måste kalibreras först.
settings-continuous_calibration-recorder-feet_mounting-intro = Dina fötters vinklar mäts utifrån hur fotspårarna är monterade, och dina fötter har en egen kalibrering.
settings-continuous_calibration-recorder-arms = Armar och händer kan vara var som helst.
settings-continuous_calibration-recorder-record-step-0 = 1. Tryck på "Starta" och inta sedan posen.
settings-continuous_calibration-recorder-record-step-1 = 2. Håll dig stilla. Posen sparas så snart alla dina spårare är stilla.
settings-continuous_calibration-recorder-start = Starta
settings-continuous_calibration-recorder-start_over = Börja om
settings-continuous_calibration-recorder-try_again = Försök igen
settings-continuous_calibration-recorder-redo_preparation = Gör om förberedelsen
settings-continuous_calibration-recorder-live-hold = Håll posen och håll dina spårare stilla.
settings-continuous_calibration-recorder-live-wrong_pose = Fel pose.
settings-continuous_calibration-recorder-live-detected = Detekterad: { $position }.
settings-continuous_calibration-recorder-live-not_still = Vissa spårare hölls inte stilla.
settings-continuous_calibration-recorder-live-missing = Vissa spårare saknas.
settings-continuous_calibration-recorder-live-not_calibrated = Dina spårare måste återställas först.
settings-continuous_calibration-recorder-part-upper_body = Överkropp
settings-continuous_calibration-recorder-state-still = Stilla
settings-continuous_calibration-recorder-state-moving = Rör sig

## Keybinds Page
settings-keybinds-description = Ändra snabbtangenter för olika kortkommandon
keybind_config-keybind_name = Snabbtangent
keybind_config-keybind_value = Kombination
keybind_config-keybind_delay = Fördröjning (sekunder)
settings-keybinds_full-reset = Fullständig återställning
settings-keybinds_yaw-reset = Yaw-återställning
settings-keybinds_mounting-reset = Monteringsåterställning
settings-keybinds_feet-mounting-reset = Fotmonteringsåterställning
settings-keybinds_pause-tracking = Pausa spårning
settings-keybinds_reset-all-button = Återställ allt
settings-keybinds-system-managed-description = Ditt skrivbord hanterar globala kortkommandon självt, så de måste ändras i systeminställningarna.
settings-keybinds-open-system-settings-button = Öppna systeminställningar
settings-keybinds-system-managed-hint = Ställs in i systeminställningar
settings-keybinds-unsupported-description = Globala snabbtangenter stöds inte på den här plattformen.
settings-sidebar-keybinds = Snabbtangenter
settings-keybinds-recorder-modal-title = Tilldela snabbtangent för
settings-keybinds-recorder-modal-unbind-button = Ta bort bindning
settings-keybinds-recorder-modal-done-button = Klar
settings-keybinds-recorder-modal-cancel-button = Avbryt
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backsteg
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Används redan av { $name }
settings-keybinds-click-to-record = Klicka för att spela in kortkommando
settings-keybinds-change-shortcut = Klicka för att ändra kortkommando
settings-keybinds-reset-single = Återställ snabbtangent till standard
settings-reset-single = Återställ den här inställningen till standard
settings-keybinds-recorder-hint-recording = Håll ned tangenterna du vill använda och släpp dem sedan
settings-keybinds-error-unsupported-key = Den tangenten kan inte användas i ett kortkommando
settings-keybinds-error-add-modifier = Håll ned Ctrl, Alt eller Super tillsammans med den tangenten

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Golvklämma

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Korrigering av skridskoåkning
settings-general-fk_settings-leg_tweak-toe_snap = Snäppning av tå
settings-general-fk_settings-leg_tweak-foot_plant = Fotväxt
settings-general-fk_settings-leg_tweak-skating_correction-amount = Styrka vid korrigering av skridskoåkning
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Ett högre värde ger kraftigare korrigering på bekostnad av noggrannheten under vissa rörelser.
settings-general-fk_settings-leg_tweak-skating_correction-description = Korrigerar fotglidning, men kan minska noggrannheten under vissa rörelser.
settings-general-fk_settings-leg_tweak-floor_clip-description = Förhindrar att fötterna går igenom golvet genom att flytta upp dem när det händer.
settings-general-fk_settings-leg_tweak-toe_snap-description = När fottrackers inte används gissas rotationen på dina fötter när du står på tå.
settings-general-fk_settings-leg_tweak-foot_plant-description = När fottrackers inte används hålls dina fötter parallella med marken när de nuddar den.
settings-general-fk_settings-leg_fk = Spårning av ben
settings-general-fk_settings-knee_separation = Knänas spridningsvinkel
settings-general-fk_settings-knee_separation-description = Positiva värden ökar avståndet mellan knäna och negativa minskar det. Vinkeln gäller för varje lår.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Tvinga monteringskalibrering för fötter
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Tvinga monteringskalibrering för fötter under monteringskalibrering av kroppen.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Fötternas utåtvinkel vid posikalibrering
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Antagen utåtriktad vridningsvinkel på fötterna vid monteringskalibrering i posering. Standard är 0 grader.
settings-general-fk_settings-constraints_group = Begränsningar
settings-general-fk_settings-enforce_joint_constraints = Skelettbegränsningar
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Förhindra leder från att rotera förbi dess gränser
settings-general-fk_settings-position_group = Positionsspårning
settings-general-fk_settings-ik = Positionsdata
settings-general-fk_settings-ik-use_position-description = Använder positionsdata för IK från trackers som tillhandahåller det. När du aktiverar detta, se till att göra en fullständig återställning och kalibrera om i spelet.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Återställ HMD-orientering
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Återställ ett VR-headsets vertikala rotation vid en fullständig återställning. Användbart när headsetet bärs på pannan för VTubing eller mocap. Aktivera inte för vanlig VR.
settings-general-fk_settings-arms_mounting_reset_mode = Läge för monteringsåterställning av armar
settings-general-fk_settings-arms_mounting_reset_mode-description = Ändra vilken armposition som förväntas vid monteringsåterställning.
settings-general-fk_settings-arms_mounting_reset_mode-back = Bakåt
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Förväntar att dina överarmar pekar bakåt och dina underarmar pekar framåt. Rekommenderas för VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T-pose
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Förväntar att dina armar hålls ut åt sidorna.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Framåt
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Förväntar att dina armar hålls sträckta framåt. Rekommenderas för VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Skelettets proportioner
settings-general-fk_settings-skeleton_settings-ratios-description = Finjustera skelettets beteende. Du kan behöva justera dina proportioner efter att ha ändrat dessa.
settings-general-fk_settings-skeleton_settings-spine_curvature = Ryggradens krökning
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Hur mycket ryggraden kröks när du böjer dig i stället för att förbli rak. Använd ett lägre värde för stelare rörelser eller ett högre för mer följsamma rörelser.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Uppskatta saknade ryggradstrackers uppifrån och ned
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Vid saknade ryggradstrackers, hur mycket beräkningen ska förlita sig på de nedre trackerna i stället för de övre. Använd ett lägre värde för mer höftisolering eller ett högre för ökad stabilitet när du ligger ned.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Interpolera lårens vridning med underbenens
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Hur mycket vridningen i dina lår följer dina underben. Använd ett lägre värde för motion capture eller ett högre för VR.
settings-general-fk_settings-knee_alignment = Justering av underbenets inriktning
settings-general-fk_settings-knee_alignment-description = Kompenserar kobenthet (valgus) eller hjulbenthet (varus) underbenslutning separat för stående och 90° böjda knän. Positiva värden lutar fotlederna utåt; negativa inåt.
settings-general-fk_settings-knee_alignment-standing_left = Vänster underben (stående)
settings-general-fk_settings-knee_alignment-standing_left-description = Utåt- (+) eller inåt- (-) lutningsjustering för vänster skenben vid rakt stående.
settings-general-fk_settings-knee_alignment-standing_right = Höger underben (stående)
settings-general-fk_settings-knee_alignment-standing_right-description = Utåt- (+) eller inåt- (-) lutningsjustering för höger skenben vid rakt stående.
settings-general-fk_settings-knee_alignment-bent_left = Vänster underben (90° böjt)
settings-general-fk_settings-knee_alignment-bent_left-description = Utåt- (+) eller inåt- (-) lutning för vänster skenben när knät är böjt 90° (till exempel sittande).
settings-general-fk_settings-knee_alignment-bent_right = Höger underben (90° böjt)
settings-general-fk_settings-knee_alignment-bent_right-description = Utåt- (+) eller inåt- (-) lutning för höger skenben när knät är böjt 90° (till exempel sittande).
settings-general-fk_settings-self_localization-title = Mocap-läge
settings-general-fk_settings-self_localization-description = Uppskattar kroppens förflyttning när huvudets position är okänd. Huvudets uppmätta position har företräde. Läget är valfritt för både BVH och VMC.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Tracker-åtgärder
settings-general-gesture_control-description = Gör att återställningar kan utlösas genom att trycka på en tracker. Den tracker som sitter högst upp på din bål används för Yaw Reset, den tracker som sitter högst upp på ditt vänstra ben används för Full Reset och den tracker som sitter högst upp på ditt högra ben används för Mounting Reset. Taps måste ske inom tidsgränsen 0,3 sekunder gånger antalet taps som ska erkännas.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] 1 knackning
    *[other] { $amount } knackningar
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 tracker
    *[other] { $amount } trackers
    }
settings-general-gesture_control-BUTTON = Knapp
settings-general-gesture_control-TAP = Knackning
settings-general-gesture_control-BOTH = Båda
settings-general-gesture_control-column-action = Åtgärd
settings-general-gesture_control-column-tracker = Tracker
settings-general-gesture_control-column-method = Metod
settings-general-gesture_control-column-taps = Knackningar
settings-general-gesture_control-column-delay = Fördröjning
settings-general-gesture_control-yawReset-name = Yaw-återställning
settings-general-gesture_control-fullReset-name = Fullständig återställning
settings-general-gesture_control-mountingReset-name = Monteringskalibrering

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Knackningstrackers över tröskelvärde
settings-general-gesture_control-numberTrackersOverThreshold-description = Öka detta värde om knackningsdetekteringen inte fungerar. Öka det inte mer än nödvändigt för att undvika falska utslag.

## Appearance settings
settings-interface-appearance = Utseende
settings-interface-appearance-text_group = Text
settings-interface-appearance-language_group = Språk
settings-utils-advanced-developer_group = Utvecklare
settings-general-interface-dev_mode = Utvecklarläge
settings-general-interface-dev_mode-description = Det här läget kan vara användbart om du behöver djupgående data eller vill interagera med anslutna trackers på en mer avancerad nivå.
settings-general-interface-theme = Färg tema
settings-general-interface-theme-description = Färgerna som används i hela gränssnittet.
settings-general-interface-lang = Välj språk
settings-general-interface-lang-description = Ändra det standardspråk som du vill använda.
settings-general-interface-lang-placeholder = Välj det språk du vill använda

# Keep the font name untranslated
settings-interface-appearance-font = GUI-teckensnitt
settings-interface-appearance-font-description = Detta ändrar det teckensnitt som används av gränssnittet.
settings-interface-appearance-font-placeholder = Standardteckensnitt
settings-interface-appearance-font-os_font = OS-teckensnitt
settings-interface-appearance-font-dangofbt_font = Standardteckensnitt
settings-interface-appearance-font_size = Skalning av basteckensnitt
settings-interface-appearance-font_size-description = Detta påverkar teckenstorleken i hela gränssnittet utom i denna inställningspanel.

## Notification settings
settings-general-interface-feedback_sound = Feedback-ljud
settings-general-interface-feedback_sound-description = Detta alternativ spelar upp ett ljud när en återställning utlöses.
settings-general-interface-feedback_sound-volume = Volym för återkopplingsljud
settings-general-interface-feedback_sound-volume-description = Hur högt återställningsljudet är.
settings-general-interface-connected_trackers_warning = Varning för uppkopplade spårare
settings-general-interface-connected_trackers_warning-description = Detta alternativ kommer att visa ett popup-fönster varje gång du försöker lämna { -app-name } medan du har en eller flera anslutna trackers. Det påminner dig om att stänga av dina trackers när du är klar för att spara batteritid.

## Behavior settings
settings-interface-behavior = Beteende
settings-interface-notifications = Aviseringar
settings-interface-behavior-desktop_group = Skrivbord
settings-interface-behavior-input_group = Inmatning
settings-interface-behavior-privacy_group = Integritet
settings-general-interface-use_tray = Minimera till systemfältet
settings-general-interface-use_tray-description = Låter dig stänga fönstret utan att stänga { -app-name }-servern så att du kan fortsätta använda den utan att GUI stör dig.
settings-general-interface-discord_presence = Dela aktivitet på Discord
settings-general-interface-discord_presence-description = Berättar för din Discord-klient att du använder { -app-name } tillsammans med antalet IMU-trackers du använder.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Använder { -app-name }
    [one] Använder 1 tracker
    *[other] Använder { $amount } trackers
    }
settings-interface-behavior-error_tracking = Error samling via Sentry.io
settings-interface-behavior-error_tracking-label = Skicka errors till utväcklare
settings-interface-behavior-error_tracking-summary = Dela felrapporter och diagnostikdata så att buggar kan hittas och åtgärdas.
settings-interface-behavior-error_tracking-unconfigured = Ingen slutpunkt för felrapportering är konfigurerad. Felrapporter skickas inte till SlimeVR eller någon extern server.
settings-interface-behavior-error_tracking-no_personal_data = <b>Vi samlar inte in personuppgifter</b> som din IP-adress eller trådlösa inloggningsuppgifter. { -app-name } värnar om din integritet!
settings-interface-behavior-error_tracking-collects = För att ge dig den bästa användarupplevelsen samlar vi in:
settings-interface-behavior-error_tracking-collects-errors = Felrapporter och prestandamätvärden
settings-interface-behavior-error_tracking-collects-system = Information om operativsystem och tracker-hårdvara
settings-interface-behavior-error_tracking-collects-recordings = Inspelningar av { -app-name }-gränssnittet (textfält döljs)
settings-interface-behavior-error_tracking-collects-usage = Vilka funktioner du använder
settings-interface-behavior-error_tracking-collects-proportions = Dina kroppsproportioner, för att hjälpa oss förbättra automatiska proportioner
settings-interface-behavior-error_tracking-footer = Denna data kopplas till ett slumpmässigt ID, inte till din identitet, och hjälper oss att upptäcka buggar och problem med { -app-name }. Den samlas in via Sentry.io.
settings-interface-behavior-error_tracking-details = Vad vi samlar in
settings-interface-behavior-bvh_directory = Mapp för att spara BVH-inspelningar
settings-interface-behavior-bvh_directory-description = Lämna fältet tomt för att välja en fil varje gång. Ändringarna gäller från och med nästa inspelning.
settings-interface-behavior-bvh_directory-label = Mapp för BVH-inspelningar
settings-interface-behavior-bvh_directory-browse = Välj mapp…
settings-interface-behavior-bvh_directory-clear = Rensa
settings-interface-behavior-bvh_directory-placeholder = Fråga var filen ska sparas varje gång
settings-interface-behavior-skeleton_mesh = Stil för skelettförhandsvisning
settings-interface-behavior-skeleton_mesh-description = Rita kroppsförhandsvisningen med solida 3D-former i stället för enkla linjer. Stäng av detta på svagare datorer.
settings-interface-behavior-skeleton_mesh-label = Använd 3D-former
settings-interface-behavior-skeleton_mesh-lines = Linjer
settings-interface-behavior-skeleton_mesh-mesh = 3D-former
settings-interface-behavior-controller_nav = Navigering med handkontroll
settings-interface-behavior-controller_nav-description = Flytta fokus i gränssnittet med en handkontroll: styrkorset eller vänster styrspak flyttar mellan kontroller, A aktiverar och B går tillbaka, men bara när en handkontroll är ansluten. Att hålla ned Ctrl eller Alt med piltangenterna flyttar alltid fokus på samma sätt.

## Serial settings
settings-serial = Seriell konsol

# This cares about multilines
settings-serial-description = Detta är en live informationsflöde för seriell kommunikation. Kan vara användbart för att felsöka problem med firmware eller maskinvara.
settings-serial-connection_lost = Seriell anslutning bröts. Återansluter...
settings-serial-busy = Porten används av en firmware-uppdatering; konsolen återupptas efteråt
settings-serial-opening = Öppnar serieporten...
settings-serial-open_failed = Kunde inte öppna serieporten. Kontrollera att inget annat program använder den och att du har behörighet att komma åt den.
settings-serial-no_port = Ingen seriell enhet vald
settings-serial-reboot = Omstart
settings-serial-factory_reset = Fabriksåterställning

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Varning:</b> Detta återställer trackern till fabriksinställningarna.
    Det innebär att Wi-Fi- och kalibreringsinställningar <b>kommer att gå förlorade!</b>
settings-serial-factory_reset-warning-ok = Jag vet vad jag gör
settings-serial-factory_reset-warning-cancel = Avbryt
settings-serial-serial_select = Välj en serieport
settings-serial-get_wifi_scan = Hämta WiFi-skanning
settings-serial-enter_pairing = Starta parkoppling
settings-serial-exit_pairing = Avsluta parkoppling
settings-serial-calibrate = Kalibrera
settings-serial-six_side_calibrate = 6-sidig kalibrering
settings-serial-dfu = Gå till DFU-läge
settings-serial-meow = Mjau!
settings-serial-save_logs = Spara till fil
settings-serial-send_command = Skicka
settings-serial-send_command-placeholder = Kommando...
settings-serial-history = Command history
settings-serial-disconnect = Koppla från
settings-serial-connect = Anslut
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Varning:</b> Att köra seriekommandon kan leda till dataförlust eller göra trackerna obrukbara.
settings-serial-send_command-warning-ok = Jag vet vad jag gör
settings-serial-send_command-warning-cancel = Avbryt
settings-serial-search = Sök i utdata
settings-serial-commands = Kommandon
settings-serial-module = Modul
settings-serial-module-all = Alla moduler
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
settings-logs = Loggar
settings-logs-description = Följ loggarna i realtid. När du ber om hjälp, exportera dem och bifoga .zip-filen i ditt meddelande.
settings-logs-tab-live = Realtid
settings-logs-tab-files = Filer ({ $count })
settings-logs-copy = Kopiera visade rader
settings-logs-export_all = Exportera alla loggar (.zip)
settings-logs-export-title = Exportera loggar
settings-logs-export-all = Alla loggfiler (.zip)
settings-logs-export-all-description = Varje loggfil, för felrapporter
settings-logs-export-source = Endast { $source }-filer (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Exportera 1 vald fil (.zip)
    *[other] Exportera { $count } valda filer (.zip)
    }
settings-logs-sources = Källor
settings-logs-module = Modul
settings-logs-module-all = Alla moduler
settings-logs-source-all = Alla
settings-logs-source-dangofbt_server = Server
settings-logs-source-gui = GUI
settings-logs-source-openvr_driver = OpenVR-drivrutin
settings-logs-source-bindings_provider = SteamVR-genvägar
settings-logs-level = Nivå
settings-logs-level-debug = Felsökning
settings-logs-level-info = Info
settings-logs-level-warn = Varning
settings-logs-level-error = Fel
settings-logs-logger = Loggare
settings-logs-logger-all = Alla
settings-logs-search = Sök i meddelanden
settings-logs-filters = Filter
settings-logs-details-show = Visa detaljer
settings-logs-details-hide = Dölj detaljer
settings-logs-new_lines =
    { $count ->
    [one] 1 ny rad
    *[other] { $count } nya rader
    }
settings-logs-status-live = Realtid
settings-logs-status-paused = Pausad
settings-logs-status-file = Fil
settings-logs-lines =
    { $total ->
    [one] 1 rad
    *[other] { $total } rader
    }
settings-logs-lines-filtered = { $shown } av { $total } rader
settings-logs-pause = Pausa
settings-logs-resume = Återuppta
settings-logs-clear = Rensa vy
settings-logs-open_folder = Öppna loggmapp
settings-logs-back = Tillbaka till filer
settings-logs-viewing = Visar { $name }
settings-logs-files-empty = Inga loggfiler ännu.
settings-logs-files-current = aktuell
settings-logs-files-part = Del { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 fil
    *[other] { $count } filer
    }
settings-logs-files-view = Visa
settings-logs-files-save = Spara
settings-logs-order-oldest_first = Äldsta först
settings-logs-order-newest_first = Nyaste först
settings-logs-jump_latest = Hoppa till senaste

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = Slå på OSC > Enabled i åtgärdsmenyn i VRChat. Du kan ta emot information om avataren även när SteamVR sköter spårningen.
settings-osc-vrchat-output_group = Utdata
settings-osc-vrchat-network_group = Nätverk
settings-osc-vrchat-enable = OSC-spårare
settings-osc-vrchat-enable-description = Skicka spårarnas position och orientering till VRChat via OSC. Använd det här alternativet när du kör VRChat direkt på headsetet.
settings-osc-vrchat-avatar = Ta emot information om avataren
settings-osc-vrchat-avatar-description = Headsetets höjd och avståndet mellan handlederna kommer från spårningsdata, inte från avatarens skelett.
settings-osc-vrchat-avatar-id = Avatar-ID
settings-osc-vrchat-eye-height = Avatarens ögonhöjd (efter skalning)
settings-osc-vrchat-headset-height = Headsetets höjd (i spårningsutrymmet)
settings-osc-vrchat-wrist-distance = Avstånd mellan handlederna
settings-osc-vrchat-wrist-hint = Tillåt delning av spårningsdata för huvud och handleder via OSC under Tracking & IK i VRChat.
settings-osc-vrchat-waiting = Ännu inte mottaget
settings-driver-tracker-output = Skicka data från spårare till SteamVR
settings-driver-tracker-output-description = Du fortsätter att ta emot data från headsetet och handkontrollerna när du stänger av det här alternativet.
settings-routing-dual-title = Två utgångar för spårningsdata
settings-routing-dual-auto = Automatisk dirigering prioriterar SteamVR. Om du skickar data för samma kroppsdel via båda anslutningarna i manuellt läge kan VRChat visa samma spårare två gånger.
settings-routing-dual-overlap = Båda utgångarna är inställda på att skicka data för samma kroppsdelar. VRChat kan visa två uppsättningar spårare.
settings-routing-only-driver = Använd bara SteamVR
settings-routing-only-osc = Använd bara OSC
settings-routing-keep-both = Behåll båda utgångarna
settings-osc-vrchat-network = Nätverksportar
settings-osc-vrchat-network-port_in =
    .label = Port in
    .placeholder = Inkommande port (standard: 9001)
settings-osc-vrchat-network-port_out =
    .label = Port Ut
    .placeholder = Port ut (default: 9000)
settings-osc-vrchat-network-address = Nätverksadress
settings-osc-vrchat-network-address-description-v1 = Välj vilken adress du vill skicka data till. Kan lämnas orörd för VRChat.
settings-osc-vrchat-network-address-placeholder = VRChat IP-adress

## VRChat OSC status
settings-osc-vrchat-status-title = Status
settings-osc-vrchat-status-input = Inkommande
settings-osc-vrchat-status-tracking = Rotation
settings-osc-vrchat-status-output = Utgående
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Lyssnar inte
settings-osc-vrchat-status-input-listening = Lyssnar på port {$port}
settings-osc-vrchat-status-input-last-data = Senaste data från VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = Ingen data har tagits emot från VRChat ännu.
settings-osc-vrchat-status-tracking-received = Senaste pose mottagen: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat är anslutet, men skickar ingen spårningsdata för huvud/handled. Slå på reglaget för OSC-spårningsdata i VRChats inställningar. <OscTrackingLink>Se hur du aktiverar det.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Väntar på att VRChat ska ansluta.
settings-osc-vrchat-status-output-idle = Inget mål
settings-osc-vrchat-status-output-waiting = Mål {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Skickar till {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Mål {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Senaste bildruta skickad: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Ingen bildruta har skickats ännu.
settings-osc-vrchat-status-source-manual = manuell
settings-osc-vrchat-status-source-auto = automatiskt upptäckt
settings-osc-vrchat-status-oscquery-disabled = OSCQuery av
settings-osc-vrchat-status-oscquery-advertising = Annonserar på port {$port}
settings-osc-vrchat-status-oscquery-searching = Inga VRChat-klienter har hittats ännu.
settings-osc-vrchat-status-oscquery-manual = De manuella nätverksinställningarna används.
settings-osc-vrchat-status-oscquery-discovered-title = Upptäckta VRChat-klienter:
settings-osc-vrchat-status-oscquery-switch = Byt
settings-osc-vrchat-status-oscquery-active = Aktiv
settings-osc-vrchat-status-network-mode = Nätverksläge
settings-osc-vrchat-status-network-mode-auto = Automatiskt
settings-osc-vrchat-status-network-mode-manual = Manuellt
settings-osc-vrchat-status-network-mode-manual_only = Används endast när nätverksläget är manuellt.
settings-osc-vrchat-status-network-mode-description = Automatiskt läge upptäcker VRChat via OSCQuery. Manuellt läge använder den konfigurerade adressen och portarna.
settings-osc-vrchat-status-network-manual-description = Konfigurera den lokala ingångsporten och VRChat OSC-målet manuellt.
settings-osc-vrchat-status-badge-idle = Inaktiv
settings-osc-vrchat-status-badge-listening = Lyssnar
settings-osc-vrchat-status-badge-ready = Redo
settings-osc-vrchat-status-badge-found = Hittad
settings-osc-vrchat-status-badge-searching = Söker
settings-osc-vrchat-status-badge-disabled = Inaktiverad
settings-osc-vrchat-status-badge-error = Fel
settings-osc-vrchat-status-badge-received = Mottaget
settings-osc-vrchat-status-badge-not-sent = Ej skickat
settings-osc-vrchat-status-badge-unknown = Okänd

## VMC OSC settings
settings-osc-vmc = Virtuell rörelsefångst (VMC)
settings-osc-vmc-description = Ändra inställningar specifika för VMC-protokollet (Virtual Motion Capture) för att skicka bendata från { -app-name } och ta emot bendata från andra appar.
settings-mocap-position_group = Positionering i mocap
settings-mocap-bvh_group = BVH-inspelning
settings-osc-vmc-output_group = VMC-strömning
settings-osc-vmc-network_group = Nätverk
settings-osc-vmc-enable = Aktivera VMC
settings-osc-vmc-enable-description = Växla mellan sändning och mottagning av data.
settings-osc-vmc-network = Nätverksportar
settings-osc-vmc-network-description = Ställ in portarna för att lyssna på och skicka data via VMC.
settings-osc-vmc-network-port_in =
    .label = Port in
    .placeholder = Port in (standard: 39540)
settings-osc-vmc-network-port_out =
    .label = Port ut
    .placeholder = Port ut (standard: 39539)
settings-osc-vmc-network-address = Nätverksadress
settings-osc-vmc-network-address-description = Välj vilken adress du vill skicka ut data till via VMC.
settings-osc-vmc-network-address-placeholder = IPv4-adress
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = VRM-modell
settings-osc-vmc-vrm-description = Läs in en VRM- eller GLB-modell för att använda modellens skelettproportioner i VMC.
settings-osc-vmc-vrm-untitled_model = Namnlös modell
settings-osc-vmc-vrm-file_select = Dra och släpp en modell att använda, eller <u>bläddra</u>
settings-osc-vmc-anchor_hip = Förankring vid höfterna
settings-osc-vmc-anchor_hip-description = Håller höfterna på plats när du strömmar sittande. Stäng av för att låta höfterna följa dina rörelser.
settings-osc-vmc-mirror_tracking = Spegla spårning
settings-osc-vmc-mirror_tracking-description = Spegla spårning horisontellt.
settings-osc-vmc-status-input = Indata
settings-osc-vmc-status-output = Utdata
settings-osc-vmc-status-vrm = VRM-modell
settings-osc-vmc-status-input-idle = Lyssnar inte
settings-osc-vmc-status-input-listening = Lyssnar på port {$port}
settings-osc-vmc-status-input-last-data = Senast mottagna data: {$elapsed}.
settings-osc-vmc-status-input-no-data = Ingen data har tagits emot ännu.
settings-osc-vmc-status-output-idle = Inget mål
settings-osc-vmc-status-output-waiting = Mål {$address}:{$port}, ingen bildruta skickad ännu
settings-osc-vmc-status-output-sending = Skickar till {$address}:{$port}
settings-osc-vmc-status-output-target = Mål {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Senast skickade bildruta: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Ingen bildruta skickad ännu.
settings-osc-vmc-status-vrm-none = Ingen modell inläst, använder uppskattade benförskjutningar.
settings-osc-vmc-status-vrm-loaded = Modell inläst, använder dess benförskjutningar.
settings-osc-vmc-status-title = Status
settings-osc-vmc-status-badge-idle = Inaktiv
settings-osc-vmc-status-badge-listening = Lyssnar
settings-osc-vmc-status-badge-ready = Redo
settings-osc-vmc-status-badge-disabled = Inaktiverad
settings-osc-vmc-status-badge-error = Fel

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = In- och utporten kan inte vara samma!
settings-osc-common-network-port_banned_error = Porten { $port } kan inte användas!

## Advanced settings
settings-utils-advanced = Avancerad
settings-utils-advanced-danger_zone = Farozon
settings-utils-advanced-danger_zone-description = Dessa åtgärder raderar dina inställningar och kan inte ångras.
settings-utils-advanced-reset-gui = Återställ GUI-inställningar
settings-utils-advanced-reset-gui-description = Återställ standardinställningarna för gränssnittet
settings-utils-advanced-reset-gui-label = Återställ GUI
settings-utils-advanced-reset-server = Återställ spårnings-inställningarna
settings-utils-advanced-reset-server-description = Växla tillbaka till standardprofilerna och återställ deras standardinställningar för spårning.
settings-utils-advanced-reset-server-label = Återställ spårning
settings-utils-advanced-reset-all = Återställ alla inställningar
settings-utils-advanced-reset-all-description = Återställ standardinställningarna för gränssnittet och växla tillbaka till standardprofilerna med deras standardinställningar för spårning.
settings-utils-advanced-reset-all-label = Återställ allt
settings-utils-advanced-reset_warning = <b>Varning:</b> Detta kommer att återställa { $type ->
    [gui] dina gränssnittsinställningar
    [server] dina spårningsinställningar
    *[all] alla dina inställningar
    } till standardvärdena.{ $type ->
    [gui] {""}
    *[other] {" "}Du kommer att växlas tillbaka till standardinställningarna och användarprofilerna.
    }
    Är du säker på att du vill göra detta?
settings-utils-advanced-reset_warning-reset = Återställ inställningar
settings-utils-advanced-reset_warning-cancel = Avbryt
settings-utils-advanced-folders_group = Mappar
settings-utils-advanced-open_data-v1 = Config mapp
settings-utils-advanced-open_data-description-v1 = Öppna { -app-name }'s config mapp i filutforskaren, som innehåller konfigurationen.
settings-utils-advanced-open_data-label = Öppna mapp
settings-utils-advanced-open_logs = Logg-mapp
settings-utils-advanced-open_logs-description = Öppna { -app-name }'s config mapp i filutforskaren, som innehåller appens loggar
settings-utils-advanced-open_logs-label = Öppna mapp

## Home Screen
settings-home-list-layout = Layout för spårarlistan
settings-home-list-layout-desc = Välj en av de tillgängliga layouterna för hemskärmen
settings-home-list-layout-grid = Rutnät
settings-home-list-layout-table = Tabell
settings-home-table_columns = Tabellkolumner
settings-home-table_columns-desc = Välj vilka kolumner som ska visas i spårartabellen
settings-home-table_columns-move_up = Flytta { $column } åt vänster
settings-home-table_columns-move_down = Flytta { $column } åt höger
settings-home-display_group = Visning
settings-home-tracker_display = Spårarinformation
settings-home-tracker_display-desc = Välj vilka extra detaljer som ska visas på spårarna
settings-home-tracker_display-battery_runtime_estimate = Uppskattad batteritid
settings-home-tracker_display-battery_voltage = Batterispänning
settings-home-tracker_display-numeric_signal = Numerisk signalstyrka
settings-home-tracker_display-status_details = Detaljer om spårarens status
settings-home-sidebar = Visa höger panel
settings-home-sidebar-desc = Visa panelen med checklista för spårning och 3D-skelettförhandsvisning på startsidan på skrivbordet.
settings-home-sidebar_layout = Layout för högerpanelen
settings-home-sidebar_layout-desc = Välj om checklistan och 3D-förhandsvisningen delar panelen jämnt eller fyller hela panelen en i taget.
settings-home-sidebar_layout-split = Delad (50/50)
settings-home-sidebar_layout-full = Hela panelen (expandera aktiv)
settings-home-preview_height = Visa längd i 3D-förhandsvisning
settings-home-preview_height-desc = Visar märket med uppskattad eller stående längd uppe till vänster i 3D-skelettvisningen.

## Tracking Checklist
settings-tracking_checklist-active_steps = Aktiva steg
settings-tracking_checklist-active_steps-desc = Välj vilka steg som ska visas i spårningschecklistan. Om du stänger av ett steg döljs det tills du slår på det igen, till skillnad från Ignorera som bara gäller för den aktuella sessionen.

## Setup/onboarding menu
onboarding-skip = Hoppa över inställning
onboarding-continue = Fortsätt
onboarding-previous_step = Föregående steget
onboarding-setup_warning = <b>Varning:</b> Den inledande installationen krävs för bra spårning,
    den behövs om det är första gången du använder { -app-name }.
onboarding-setup_warning-skip = Hoppa över inställning
onboarding-setup_warning-cancel = Fortsätt inställning

## Quiz
onboarding-quiz_continue = Fortsätt
onboarding-quiz_back = Tillbaka
onboarding-quiz-slimeset-title = Vilken typ av spårare ansluter du?
onboarding-quiz-slimeset-official-sets = SlimeVR-spårare
onboarding-quiz-slimeset-thirdparty-sets = Tredjeparts- eller DIY-spårare
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 och V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi-baserad spårare
onboarding-quiz-slimeset-answer-dongle = Dongelbaserad spårare
onboarding-quiz-usage-title = Vad ska du använda dina spårare till?
onboarding-quiz-usage-description = Om du planerar att använda { -app-name } för flera ändamål kan du ändra de berörda inställningarna senare.
onboarding-quiz-usage-answer-VRC = VR-spel (t.ex. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Mocap och VTubing
onboarding-quiz-runtime-title = Kör du spel via SteamVR eller direkt på själva headsetet (fristående)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Fristående
onboarding-quiz-mocap_preferences-title = Mocap-inställningar
onboarding-quiz-mocap_preferences-desc = Ange hur du planerar att använda { -app-name } för mocap eller VTubing
onboarding-quiz-mocap_preferences-playspace-title = Vilket är ditt spelutrymme?
onboarding-quiz-mocap_preferences-playspace-desc = Om du står upp kommer { -app-name } att försöka spåra gångrörelser i stället för att förankra dig på en plats.
onboarding-quiz-mocap_preferences-playspace-sitting = Sittande
onboarding-quiz-mocap_preferences-playspace-standing = Stående
onboarding-quiz-mocap_preferences-vrm_model-title = Har du en VRM-modell? (Valfritt)
onboarding-quiz-mocap_preferences-vrm_model-desc = Att läsa in en VRM-modell förbättrar spårningskvaliteten och kompatibiliteten med program som använder VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Har du en spårare eller ett VR-headset på huvudet?
onboarding-quiz-mocap_preferences-head_tracker-yes = Ja
onboarding-quiz-mocap_preferences-head_tracker-no = Nej
onboarding-quiz-mocap_preferences-head_tracker_location-title = Var sitter din huvudspårare?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Panna
onboarding-quiz-mocap_preferences-head_tracker_location-face = Ansikte

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Gå tillbaka
onboarding-wifi_creds-v2 = Spårare som använder Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = De flesta spårare (som de SlimeVR 1.0-, 1.1- och 1.2-spårarna) använder Wi-Fi för att ansluta till servern.
    Använd uppgifterna för det Wi-Fi-nätverk som din enhet för närvarande är ansluten till.
onboarding-wifi_creds-continue = Fortsätt med Wi-Fi
onboarding-wifi_creds-submit = Överlämna!
onboarding-wifi_creds-retry = Försök igen
onboarding-wifi_creds-ssid-label = Wi-Fi namn
onboarding-wifi_creds-ssid =
    .placeholder = Fyll i Wi-Fi namn
onboarding-wifi_creds-ssid-required = Wi-Fi namn är nödvändigt
onboarding-wifi_creds-ssid-scan =
    .placeholder = Välj Wi-Fi-nätverk
onboarding-wifi_creds-network_band_tip = Endast 2,4 GHz Wi-Fi-nätverk kan användas av spårare. Om ditt nätverk inte visas i listan, kontrollera att 2,4 GHz-bandet är aktiverat på din router.
onboarding-wifi_creds-scan_idle = Anslut en spårare via USB för att söka efter Wi-Fi-nätverk i närheten.
onboarding-wifi_creds-scanning = Söker efter Wi-Fi-nätverk...
onboarding-wifi_creds-scan_unsupported = Wi-Fi-skanning stöds inte i den här spårarens firmware ännu. Ange nätverksnamnet manuellt.
onboarding-wifi_creds-scan_failed = Wi-Fi-skanningen misslyckades på spåraren.
onboarding-wifi_creds-scan_error_no_device = Kunde inte hitta någon spårare via USB för att söka efter Wi-Fi-nätverk.
onboarding-wifi_creds-scan_error_no_logs = Kunde inte läsa seriella loggar från spåraren under Wi-Fi-skanningen.
onboarding-wifi_creds-rescan = Sök igen
onboarding-wifi_creds-enter_manually = Ser du inte ditt nätverk? Ange det manuellt
onboarding-wifi_creds-use_scanned = Välj bland skannade nätverk i stället
onboarding-wifi_creds-password =
    .label = Lösenord
    .placeholder = Ange ditt Wi-Fi-lösenord
onboarding-wifi_creds-dongle-title = Spårare som använder en dongel
onboarding-wifi_creds-dongle-description = Om dina spårare levererades med en dongel ansluter du den till din enhet så är du redo att köra!
onboarding-wifi_creds-dongle-wip = Detta avsnitt är under utveckling. En särskild sida för att hantera spårare som ansluter via dongel kommer snart.
onboarding-wifi_creds-dongle-continue = Fortsätt med en dongel
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Åtkomstregler för hårdvara (udev) hittades inte
install-info_udev-rules_warning = Åtkomstregler via udev krävs för åtkomst till seriekonsolen och anslutning via dongel. Klistra in följande kommando i din terminal för att lägga till udev-reglerna.
install-info_udev-rules_modal_button = Stäng
install-info_udev-rules_modal-dont-show-again_checkbox = Visa inte igen

## Setup start
onboarding-home = Välkommen till { -app-name }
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
onboarding-home-start = Låt oss komma igång!

## Tracker connection setup
onboarding-connect_tracker-title = Ansluta spårare
onboarding-connect_tracker-description = Ange ditt Wi-Fi-nätverk nedan och skicka en gång. Varje spårare du ansluter via USB, nu eller senare, kommer automatiskt att använda dessa uppgifter.
onboarding-connect_tracker-learn_more = Läs mer
onboarding-connect_tracker-issue-serial = Jag har problem med att ansluta!
onboarding-connect_tracker-usb = USB spårare
onboarding-connect_tracker-tracker_mac_name = Wi-Fi-spårare ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB-spårare ({ $port })
onboarding-connect_tracker-network_profile-ignore = Jag har konfigurerat min brandvägg och vet vad jag gör
onboarding-connect_tracker-waiting_first_title = Väntar på din första spårare
onboarding-connect_tracker-waiting_first_desc = Anslut en via USB för att komma igång.
onboarding-connect_tracker-scan_results_title = Välj nätverk och ange lösenord
onboarding-connect_tracker-scan_results_desc = Ange dina Wi-Fi-uppgifter till vänster för att ansluta dina spårare.
onboarding-connect_tracker-all_caught_up = Allt är klart. Anslut fler när som helst
onboarding-connect_tracker-shake_tip = Osäker på vilken spårare som är vilken? Skaka en spårare för att se den lysa upp i listan.
onboarding-connect_tracker-close = Stäng
onboarding-connect_tracker-connection_status-serial_init = Anslutning till seriell enhet
onboarding-connect_tracker-connection_status-obtaining_mac_address = Hämtar spårarens MAC-adress
onboarding-connect_tracker-connection_status-provisioning = Skicka Wi-Fi-autentiseringsuppgifter
onboarding-connect_tracker-connection_status-connecting = Försöker ansluta till Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = Söker server
onboarding-connect_tracker-connection_status-connection_error = Det går inte att ansluta till Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Kunde inte hitta servern
onboarding-connect_tracker-connection_status-done = Ansluten till servern
onboarding-connect_tracker-connection_status-no_serial_log = Kunde inte få en logg från trackern.
onboarding-connect_tracker-connection_status-no_serial_device_found = Kunde inte hitta en tracker från usb
onboarding-connect_tracker-connection_error-desc = Kontrollera att ditt Wi-Fi-namn (SSID) och lösenord är korrekt angivna och att ditt 2,4 GHz-nätverk är aktivt.
onboarding-connect_tracker-could_not_find_server-desc = Spåraren anslöt till Wi-Fi, men kunde inte hitta { -app-name }-servern på ditt lokala nätverk. Kontrollera dina brandväggsinställningar.
onboarding-connect_serial-error-modal-no_serial_log = Är trackern påslagen?
onboarding-connect_serial-error-modal-no_serial_log-desc = Säkerställ att trackern är på och är kopplad till din dator.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Inga spårare anslutna
    [one] En spårare ansluten
    *[other] { $amount } spårare anslutna
    }
onboarding-connect_tracker-setting_up = Konfigurerar ({ $amount })
onboarding-connect_tracker-next = Jag har anslutit alla mina spårare

## Tracker assignment setup
onboarding-assign_trackers-title = Utse trackers
onboarding-assign_trackers-description = Låt oss välja vilken spårare som ska sitta var. Klicka på en plats där du vill placera en spårare.
onboarding-assign_trackers-drag_description = Klicka på en kroppsdel för att tilldela en spårare. Dra den till en ledig plats för att flytta den eller till en annan spårare för att byta plats.
onboarding-assign_trackers-reset_assignments = Återställ alla tilldelningar

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $assigned } av { $trackers ->
    [one] 1 spårare
    *[other] { $trackers } spårare
    } har tilldelats
onboarding-assign_trackers-all_assigned-title = Alla spårare har tilldelats!
onboarding-assign_trackers-all_assigned-description = Du är redo att gå vidare till nästa steg
onboarding-assign_trackers-no_trackers-title = Inga spårare anslutna
onboarding-assign_trackers-no_trackers-description = Anslut en spårare för att börja tilldela den till en kroppsdel
onboarding-assign_trackers-no_trackers-connect = Anslut spårare
onboarding-assign_trackers-show_all = Visa alla kroppsdelar
onboarding-assign_trackers-show_all-short = Visa alla delar
onboarding-assign_trackers-tap_modal-title = Knacka för att tilldela
onboarding-assign_trackers-tap_modal-description = Knacka två gånger på spåraren du vill tilldela, eller tryck en gång på dess knapp. Du kan också dra en spårare från listan i stället.
onboarding-assign_trackers-tap_modal-cancel = Avbryt
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] 1 spårare kvar att tilldela
    *[other] { $remaining } spårare kvar att tilldela
    }
onboarding-assign_trackers-mobile-idle_hint = Tryck på en plats på kroppen eller öppna listan nedan
onboarding-assign_trackers-mobile-idle_hint-open = Välj en spårare och tryck sedan på dess plats på kroppen
onboarding-assign_trackers-mobile-choose_tracker = Välj en spårare för { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Eller dubbelknacka på den på din kropp
onboarding-assign_trackers-mobile-choose_tracker-current = Nuvarande: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Välj en plats för { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Tryck på en plats på kroppen ovan
onboarding-assign_trackers-mobile-unassign = Ta bort tilldelning för { $part }
onboarding-assign_trackers-role-controller = Kontroll
onboarding-assign_trackers-role-fallback = Reserv
onboarding-assign_trackers-tab-body = Kropp
onboarding-assign_trackers-tab-fingers = Fingrar
onboarding-assign_trackers-tab-toes = Tår
onboarding-assign_trackers-side-right = Höger
onboarding-assign_trackers-side-left = Vänster

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Kroppssida

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Spegla vy
onboarding-assign_trackers-finger-thumb = Tumme
onboarding-assign_trackers-finger-index = Pekfinger
onboarding-assign_trackers-finger-middle = Långfinger
onboarding-assign_trackers-finger-ring = Ringfinger
onboarding-assign_trackers-finger-little = Lillfinger
onboarding-assign_trackers-toes-middle = Mellantår
onboarding-assign_trackers-toe-big = Stortå
onboarding-assign_trackers-toe-index = Andra tå
onboarding-assign_trackers-toe-middle = Mellantå
onboarding-assign_trackers-toe-ring = Fjärde tå
onboarding-assign_trackers-toe-little = Lilltå
onboarding-assign_trackers-joint-distal = Distal
onboarding-assign_trackers-joint-intermediate = Medial
onboarding-assign_trackers-joint-proximal = Proximal
onboarding-assign_trackers-joint-metacarpal = Metakarpal

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part } är tilldelad, men du måste också tilldela { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } behöver fortfarande en spårare
    *[other] { $parts } behöver fortfarande spårare
    }

## Tracker mounting method choose
onboarding-choose_mounting = Vilken kalibrerings-metod ska man använda?

# Multiline text
onboarding-choose_mounting-description = Monteringsriktningen korrigerar för placeringen av trackers på din kropp.

## Mounting method
mounting_method_modal-title = Hur vill du kalibrera dina spårare?
mounting_method_modal-description = Monteringsriktning korrigerar för spårarnas placering på din kropp. Du kan ändra detta senare i inställningarna.

# Italicized text
mounting_method-preparation = Stå upprätt och gör en fullständig återställning före kalibrering med steg eller pose.
mounting_method-recommended = Rekommenderas
mounting_method-select = Välj
mounting_method-step = Stegmontering
mounting_method-step-description = Börja med ett steg framåt. Vid guidad kalibrering kan du bli ombedd att göra fler rörelser.
mounting_method-step-needs_positional_head = Kräver ett headset eller en tracker med positionsspårning.
mounting_method-pose = Posemontering
mounting_method-pose-description = Håll en skidposition för att kalibrera dina trackers.
mounting_method-manual = Manuell montering
mounting_method-manual-description = Välj monteringsriktning manuellt för varje tracker.

## Tracker step mounting setup
onboarding-step_mounting-title = Stegkalibrering av montering
onboarding-step_mounting-description = För att dina trackers ska fungera måste vi tilldela dem en monteringsriktning så att de riktas in efter din fysiska montering.
onboarding-step_mounting-step-title = Stegkalibrering av montering
onboarding-step_mounting-step-0 = 1. Tryck på knappen "Monteringskalibrering".
onboarding-step_mounting-step-1 = 2. Ta ett steg rakt fram med vänster fot och flytta fram höger fot i höjd med den vänstra. Stå stilla med rak rygg, fötterna höftbrett isär och armarna längs sidorna.

## Step mounting calibration
step_mounting-title = Stegkalibrering av montering

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Ta ett steg rakt fram med vänster fot och flytta fram höger fot i höjd med den vänstra. Stå stilla med rak rygg, fötterna höftbrett isär och armarna längs sidorna.
step_mounting-instructions-RECORDING = Stå stilla när du har stannat, vi spelar fortfarande in.
step_mounting-instructions-NEED_MORE_MOVEMENT = Följ nästa rörelse som visas. Räta på dig igen med armarna längs sidorna och stå stilla.
step_mounting-instructions-PROCESSING = Vänta, beräknar din monteringsförskjutning...
step_mounting-status-WAITING_FOR_MOVEMENT = Väntar på rörelse...
step_mounting-status-RECORDING = Spelar in ditt steg...
step_mounting-status-NEED_MORE_MOVEMENT = Ta ett steg till eller gå tillbaka...
step_mounting-status-PROCESSING = Bearbetar...
step_mounting-status-DONE = Klar!
step_mounting-status-ERROR_NO_DATA = Kunde inte upptäcka någon rörelse. Försök igen.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Rörelserna gav olika riktningar. Följ rörelsen som visas utan att vrida dig, räta på dig och försök igen.
step_mounting-status-ERROR_TIMEOUT = Tidsgränsen överskreds i väntan på rörelse. Försök igen.
step_mounting-cancel = Avbryt
step_mounting-close = Stäng
step_mounting-recording = De senaste 8 sensorinspelningarna sparas på den här enheten. Leta efter step-*.tsv i loggmappen.
step_mounting-open-error = Kunde inte öppna loggmappen.
step_mounting-next = Nästa steg
step_mounting-retry = Försök igen
step_mounting-intro = Kalibrera trackrarnas riktning med ett steg framåt. Om det behövs fler mätningar får du se en extra rörelse i taget.
step_mounting-quick-intro = Titta rakt fram och stå stilla tills du får startsignalen (en ton om ljudet är på). Ta ett steg rakt fram med vänster fot och flytta fram höger fot i höjd med den vänstra. Stå stilla med rak rygg, fötterna höftbrett isär och armarna längs sidorna. Inga fler rörelser behövs.
step_mounting-quick-partial = Bara trackrar utan användbara data behöll sin tidigare inställning. Prova ”Guidad” i inställningarna.
step_mounting-space = Gör plats så att du kan ta ett bekvämt steg och lyfta armarna. Håll dig inom headsetets spårningsområde.
step_mounting-stance = Stå upprätt med fötterna parallella och höftbrett isär. Låt armarna hänga avslappnat längs sidorna. Titta rakt fram och stå stilla tills du får en uppmaning att röra dig.
step_mounting-ready = Redo att börja. Stå kvar i den här ställningen när du trycker på Starta.
step_mounting-checking = Kontrollerar att trackrarna och headsetet är redo…
step_mounting-keep-facing = Fortsätt att titta åt samma håll. Vrid inte på huvudet för att titta på skärmen medan du rör dig.
step_mounting-prepare-next = Nästa rörelse
step_mounting-prepare-repeat = Den senaste rörelsen var otydlig. Gör dig redo att upprepa den.
step_mounting-countdown = Stå stilla. Startar om { $seconds } s
step_mounting-start-now = Börja nu
step_mounting-repeat-now = Upprepa rörelsen nu
step_mounting-motion-Stand-title = Stå stilla med rak rygg
step_mounting-motion-Stand-description = Håll båda fötterna plant mot golvet, parallella och höftbrett isär. Låt armarna hänga längs sidorna och titta rakt fram. Vänta på nästa instruktion innan du rör dig.
step_mounting-motion-Step-title = Ta ett bekvämt steg
step_mounting-motion-Step-description = Ta ett steg rakt fram med vänster fot och flytta fram höger fot i höjd med den vänstra. Stå stilla med rak rygg, fötterna höftbrett isär och armarna längs sidorna.
step_mounting-side-warning = Höger sida rörde sig först. Om du tog första steget med vänster fot, kontrollera de här tilldelningarna.
step_mounting-side-arm = Byt sida om det händer igen vid nästa steg
step_mounting-side-disarm = Avbryt automatiskt byte
step_mounting-side-swapped = Vänster och höger har bytt plats. Gör en fullständig återställning och kalibrera igen.
step_mounting-side-undo = Ångra byte
step_mounting-motion-Step-again = Steget var för kort för att mätas. Ta ett nytt bekvämt steg framåt eller bakåt utan att vända dig om det är säkert. Ställ fötterna i höjd med varandra och stå stilla.
step_mounting-motion-Bend-title = Böj lätt på knäna
step_mounting-motion-Bend-description = Stå stilla med armarna längs sidorna. Böj lätt på knäna så att knäskålarna kommer fram över tårna. Håll hälarna i golvet. Räta på dig igen och stå stilla en stund.
step_mounting-shin-weak = Oklart åt vilket håll underbenet pekar
step_mounting-shin-next-run = Titta rakt fram nästa gång du kalibrerar. Stå stilla med rak rygg före och efter knäböjningen. För knäna fram över tårna med hälarna i golvet.
step_mounting-motion-Heels-title = Lyft och sänk hälarna
step_mounting-motion-Heels-description = Håll kvar tårna i golvet. Lyft långsamt båda hälarna en gång, pausa och sänk dem sedan samtidigt. Stå stilla i en sekund och vänta på nästa instruktion.
step_mounting-motion-Arms-title = Lyft båda armarna raka framåt
step_mounting-arm-stance = Håll armarna längs sidorna och handlederna raka under återställningen och när du tar steget. Undvik att pendla med armarna.
step_mounting-motion-Arms-description = Håll handlederna raka. Lyft båda armarna raka framåt till axelhöjd, inte ut åt sidorna. Sänk armarna längs sidorna och stå stilla.
step_mounting-motion-Lean-title = Luta överkroppen framåt
step_mounting-motion-Lean-description = Håll fötterna plant mot golvet. Böj dig framåt i höfterna utan att vrida överkroppen. Räta på dig helt igen med armarna längs sidorna och stå stilla.
step_mounting-replay = Visa rörelsen igen
step_mounting-body-progress = Kroppsdelar klara: { $ready } av { $total }
step_mounting-body-results = Resultat per kroppsdel
step_mounting-issue-Pending = Väntar på rörelsen som visas
step_mounting-issue-Missing = Inga nya mätvärden. Anslut den här trackern igen
step_mounting-issue-Gap = För få mätvärden i följd
step_mounting-issue-Moving = Räta på dig igen och stå stilla
step_mounting-issue-Weak = Oklar riktning
step_mounting-issue-Inconsistent = Mätningarna visar olika riktningar
step_mounting-issue-Ready = Klar. Sparad för den här kalibreringen
step_mounting-issue-Applied = Tillämpad
step_mounting-issue-AppliedEstimate = Tillämpad (uppskattning)
step_mounting-issue-Unavailable = Inte tillämpad. Trackern eller tilldelningen har ändrats
step_mounting-unapplied-Pending = Oförändrad. Rörelsen slutfördes inte
step_mounting-unapplied-Missing = Oförändrad. Inga nya mätvärden från trackern
step_mounting-unapplied-Gap = Oförändrad. För få sammanhängande mätvärden
step_mounting-unapplied-Moving = Oförändrad. Du stod inte stilla och upprätt på slutet
step_mounting-unapplied-Weak = Oförändrad. Riktningen var oklar
step_mounting-unapplied-Inconsistent = Oförändrad. Mätningarna visade olika riktningar
step_mounting-unapplied-Ready = Uppskattningen är klar men har inte tillämpats
step_mounting-unapplied-Unavailable = Oförändrad. Trackern eller tilldelningen har ändrats
step_mounting-result-applied = Monteringskalibreringen tillämpades på { $applied } av { $total } kroppsdelar.
step_mounting-result-partial = Monteringskalibreringen tillämpades på { $applied } av { $total } kroppsdelar. Övriga är oförändrade.
step_mounting-result-none = Inga monteringsinställningar ändrades. Kontrollera de berörda kroppsdelarna och börja om.
step_mounting-verify-title = Kontrollera resultatet
step_mounting-verify-description = Lyft först vänster knä och sedan höger. Kontrollera att båda knäna pekar framåt. Lyft tårna på en fot i taget. Om motsatt sida av modellen rör sig ska du kontrollera tilldelningarna innan du kalibrerar igen.
step_mounting-verify-arms = Lyft först vänster arm och sedan höger. Kontrollera att samma arm och hand rör sig på modellen. Om den andra sidan rör sig ska du kontrollera tilldelningarna för armar och händer.
step_mounting-start-new = Starta ny kalibrering
step_mounting-error-start = Kunde inte starta monteringskalibreringen.
step_mounting-error-cancel = Kunde inte avbryta monteringskalibreringen.
step_mounting-error-reset = Kunde inte göra en fullständig återställning.
step_mounting-error-directions = Rörelserna gav olika riktningar. Följ rörelsen som visas utan att vrida dig, räta på dig och försök igen.
step_mounting-status-ERROR_HEAD_TRACKING = Spårningen av headsetet ändrades eller upphörde. Håll dig inom spårningsområdet, vänta tills spårningen är stabil och börja sedan om. Inga monteringsinställningar ändrades.
overlay-repeat-motion = Gör om rörelsen
overlay-retry-unapplied = Mät om det som saknas
overlay-details = Detaljer
overlay-next = Nästa
overlay-previous = Föregående
overlay-saving = Sparar kalibreringen…
overlay-save-failed = Kunde inte spara kalibreringen.
overlay-input-unavailable = Handkontrollerna är inte tillgängliga. Använd skrivbordet.
overlay-display = Visning
overlay-low-battery = Låg batterinivå
overlay-pin = Fäst i rummet
overlay-unpin = Följ huvudet
overlay-drag = Peka på den flytande panelens rubrik och håll in avtryckaren för att flytta den.
overlay-distance = Avstånd
overlay-height = Höjd
overlay-size = Storlek
overlay-opacity = Opacitet
overlay-defaults = Standardvärden
overlay-display-error = Kunde inte spara visningsinställningarna.
overlay-action-error = Åtgärden är inte tillgänglig. Kontrollera dina enheter.
overlay-swap-armed = Upprepa steget för att bekräfta sidbytet.
overlay-back = Tillbaka
overlay-paused = Mätning pausad
overlay-pause = Pausa mätning
overlay-resume = Återuppta mätning
overlay-retry-save = Försök spara igen
overlay-height-calibration = Mät kroppslängd
settings-general-step_mounting_algorithm = Algoritm för stegmontering
settings-general-step_mounting_algorithm-description = Välj hur stegmontering uppskattar trackerns riktning utifrån ditt steg.
settings-general-step_mounting_algorithm-enhanced = Guidad
settings-general-step_mounting_algorithm-enhanced-description = Använder både förflyttningen under steget och trackrarnas rotation. Ber bara om extra rörelser om riktningen är oklar.
settings-general-step_mounting_algorithm-quick = Snabbt steg
settings-general-step_mounting_algorithm-quick-description = Ett steg räcker. Den uppskattade riktningen för varje tracker används även när uppskattningen är osäker.
settings-general-step_mounting_algorithm-quick-warning = Snabbt steg kan ge mindre exakta resultat.
settings-general-step_mounting_algorithm-classic = Klassisk
settings-general-step_mounting_algorithm-classic-description = Motsvarar uppströms SlimeVR: dubbelintegrerar acceleration över ett fönster på minst 3 s och jämför förflyttningen mellan start- och slutpunkt.
settings-general-fk_settings-constraint_mode = Profil för ledbegränsningar
settings-general-fk_settings-constraint_mode-description = Välj mellan frikopplade anatomiska gränser och begränsningskoner från uppströms SlimeVR för A/B-jämförelse.
settings-general-fk_settings-constraint_mode-anatomical = Förbättrad (anatomisk)
settings-general-fk_settings-constraint_mode-anatomical-description = Frikopplar fotledens girning från inversion/eversion, kopplar knävridning till böjning, separerar armbågens sidoböjning från underarmsrotation och begränsar fötterna på nytt efter IK.
settings-general-fk_settings-constraint_mode-classic = Klassisk
settings-general-fk_settings-constraint_mode-classic-description = Motsvarar begränsningskonerna i uppströms SlimeVR (55° fotledskon, 65° knäkon, ingen ny fotledsbegränsning efter IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Manuell montering
onboarding-manual_mounting-description = Klicka på varje tracker och välj vilket håll de är monterade på
onboarding-manual_mounting-next = Nästa steg
onboarding-manual_mounting-automatic-title = Automatiskt monterade
onboarding-manual_mounting-automatic-description = Dessa ställdes in av en monteringskalibrering. Välj en för att ange dess riktning manuellt.
onboarding-manual_mounting-assign_link-title = Saknas en tracker?
onboarding-manual_mounting-assign_link-description = Endast trackers som är tilldelade en kroppsdel visas här

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Monterings-Kalibrering
onboarding-automatic_mounting-description = För att dina trackers ska fungera måste vi tilldela dem en monteringsriktning så att de riktas in efter din fysiska montering.
onboarding-automatic_mounting-manual_mounting = Manuell montering
onboarding-automatic_mounting-next = Nästa steg
onboarding-automatic_mounting-prev_step = Föregående steg
onboarding-automatic_mounting-done-title = Monterings orientering kalibrerad.
onboarding-automatic_mounting-done-description = Din monterings kalibrering är klar!
onboarding-automatic_mounting-done-restart = Försök igen
onboarding-automatic_mounting-mounting_reset-title = Monterings-återställning
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Sitt på huk i en "skidåkningspose" med böjda ben och överkroppen lutad framåt{ $feet ->
    [tiptoe] , samtidigt som du står på tå
    *[flat] { "" }
    }. { $arms ->
    [forward] Sträck armarna rakt fram framför dig.
    [tpose_up] Sträck armarna rakt ut åt sidorna i 90 grader.
    [tpose_down] Låt armarna hänga ner längs sidorna.
    *[back] Håll armarna böjda.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Tryck på "Återställ montering" knappen och vänta 3 sekunder innan trackerns montering kommer att återställas.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Stå på tå med båda fötterna pekande framåt. Alternativt kan du göra detta sittande på en stol.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Tryck på knappen "Fotkalibrering" och vänta i 3 sekunder innan trackernas monteringsriktning återställs.
onboarding-automatic_mounting-preparation-title = Förberedning
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Tryck på "Full återställning" knappen.
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Stå rakt upp med dina armar vid sidan av dig. Kom ihåg att kolla framåt.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Håll positioner tills 3s timern går ut.
onboarding-automatic_mounting-preparation-v2-done = Det verkar som att du redan har utfört en fullständig återställning nyligen!
onboarding-automatic_mounting-preparation-example-front = Stå rakt upp med benen parallella, armarna längs sidorna och titta rakt fram.
onboarding-automatic_mounting-preparation-example-side = Sett från sidan ska du stå rakt och inte luta dig.
onboarding-automatic_mounting-preparation-example-wrong = Sära inte på benen eller armarna.
onboarding-automatic_mounting-return-home = Klar

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Gå tillbaka till skalade proportioner
onboarding-manual_proportions-fine_tuning_button = Finjustera automatiskt proportioner
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Var vänlig anslut ett VR-headset för att använda automatisk finjustering
onboarding-manual_proportions-arms_from_controllers = Ställ in armar från kontroller
onboarding-manual_proportions-arms_from_controllers-tip = Sträck ut armarna rakt medan du håller kontrollerna innan nedräkningen slutar för att ställa in över- och underarmslängd.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Anslut ett VR-headset och minst en spårad kontroll för att mäta armlängden.
onboarding-manual_proportions-export = Exportera proportioner
onboarding-manual_proportions-import = Importera proportioner
onboarding-manual_proportions-normal_increment = Normal ökning
onboarding-manual_proportions-precise_increment = Detaljerad ökning
onboarding-manual_proportions-grouped_proportions = Grupperad ökning
onboarding-manual_proportions-all_proportions = Alla proportioner
onboarding-manual_proportions-estimated_height = Uppskattad användarlängd

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Gå tillbaka till manuella proportioner
onboarding-automatic_proportions-title = Mät din kropp
onboarding-automatic_proportions-description = För att dina trackers ska fungera behöver vi veta längden på dina ben. Denna korta kalibrering kommer att mäta den åt dig.
onboarding-automatic_proportions-prev_step = Föregående steg
onboarding-automatic_proportions-put_trackers_on-title = Sätt på alla dina trackers
onboarding-automatic_proportions-put_trackers_on-description = För att kalibrera proportionerna ska vi använda de trackers du just tilldelade. Sätt på dig alla dina trackers, du kan se vilka som är vilka i figuren till höger.
onboarding-automatic_proportions-put_trackers_on-next = Jag har på mig alla trackers
onboarding-automatic_proportions-requirements-title = Krav

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Du har åtminstone tillräckligt många trackers för att spåra dina fötter (vanligtvis 5 trackers).
    Du har på dig dina trackers och ditt headset.
    Dina trackers och ditt headset är anslutna till { -app-name }-servern och fungerar som de ska (t.ex. inget hackande, inga frånkopplingar osv.).
    Ditt headset skickar positionsdata till { -app-name }-servern (detta innebär vanligtvis att SteamVR körs och är anslutet till { -app-name } via SlimeVR:s SteamVR-drivrutin).
    Din spårning fungerar och återger dina rörelser korrekt (du har t.ex. utfört en fullständig återställning och de rör sig åt rätt håll när du sparkar, böjer dig framåt, sätter dig ner osv.).
onboarding-automatic_proportions-requirements-next = Jag har läst kraven
onboarding-automatic_proportions-start_recording-title = Gör dig redo att röra på dig
onboarding-automatic_proportions-start_recording-description = Vi kommer nu att spela in några specifika poser och rörelser. Dessa kommer att visas på nästa skärm. Var redo att starta när du trycker på knappen!
onboarding-automatic_proportions-start_recording-next = Starta inspelning
onboarding-automatic_proportions-recording-title = REC
onboarding-automatic_proportions-recording-description-p0 = Inspelning pågår...
onboarding-automatic_proportions-recording-description-p1 = Gör rörelserna som visas nedan:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Stå rakt upp och rulla huvudet i en cirkel.
    Böj ryggen framåt och sätt dig på huk. Medan du sitter på huk, titta åt vänster och sedan åt höger.
    Vrid överkroppen åt vänster (moturs) och sträck dig ner mot golvet.
    Vrid överkroppen åt höger (medurs) och sträck dig ner mot golvet.
    Rulla höfterna i en cirkelrörelse som om du använder en rockring.
    Om det finns tid kvar av inspelningen kan du upprepa dessa steg tills den är klar.
onboarding-automatic_proportions-recording-processing = Bearbetar resultatet

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] 1 sekund kvar
    *[other] { $time } sekunder kvar
    }
onboarding-automatic_proportions-verify_results-title = Verifiera resultat
onboarding-automatic_proportions-verify_results-description = Kontrollera resultaten nedan, ser de korrekta ut?
onboarding-automatic_proportions-verify_results-results = Inspelningsresultat
onboarding-automatic_proportions-verify_results-processing = Bearbetar resultatet
onboarding-automatic_proportions-verify_results-redo = Gör om inspelningen
onboarding-automatic_proportions-verify_results-confirm = De stämmer
onboarding-automatic_proportions-done-title = Kroppen uppmätt och sparad.
onboarding-automatic_proportions-done-description = Kalibreringen av dina kroppsproportioner är klar!
onboarding-automatic_proportions-error_modal-v2 = <b>Varning:</b> Ett fel uppstod när proportionerna skulle beräknas!
    Detta beror troligen på ett problem med monteringskalibreringen. Se till att din spårning fungerar som den ska innan du försöker igen.
    Vänligen <docs>läs dokumentationen</docs> eller gå med i vår <discord>Discord</discord> för hjälp ^_^
onboarding-automatic_proportions-error_modal-confirm = Uppfattat!
onboarding-automatic_proportions-smol_warning = Din angivna längd på { $height } är mindre än den lägsta godkända längden på { $minHeight }.
    <b>Gör om mätningarna och kontrollera att de är korrekta.</b>
onboarding-automatic_proportions-smol_warning-cancel = Gå tillbaka

## User height calibration
onboarding-user_height-title = Hur lång är du?
onboarding-user_height-need_head_tracker = Ett headset och handkontroller med positionsspårning krävs för att utföra kalibreringen.
onboarding-user_height-calculate = Beräkna min längd automatiskt
onboarding-user_height-error_bounds = Inmatat värde är för högt eller för lågt
onboarding-user_height-error_format = Felaktigt inmatningsformat
onboarding-user_height-next_step = Fortsätt och spara
onboarding-user_height-manual-proportions = Manuella proportioner
onboarding-user_height-calibration-title = Kalibreringsförlopp
onboarding-user_height-calibration-RECORDING_FLOOR = Låt en handkontroll vila på golvet i en halv sekund. Vänta på signalen att resa dig.
onboarding-user_height-calibration-WAITING_FOR_RISE = Res dig långsamt och titta sedan rakt fram.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Ställ dig upp igen och titta framåt
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Se till att huvudet är rakt och vågrätt
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Titta inte ner i golvet
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Titta inte för högt upp
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Handkontrollen pekar uppåt. Lägg den plant på golvet eller låt spetsen vila mot golvet.
onboarding-user_height-calibration-RECORDING_HEIGHT = Stå stilla med rak rygg i en sekund.
onboarding-user_height-calibration-DONE = Lyckades!
onboarding-user_height-calibration-ERROR_TIMEOUT = Tiden för mätningen gick ut. Kontrollera golvnivån i VR och spårningen av headsetet och handkontrollen. Försök sedan igen.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Den uppmätta längden är för hög, försök igen.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Den uppmätta längden är för låg. Se till att stå rakt och titta framåt i slutet av kalibreringen.
onboarding-user_height-calibration-error = Kalibreringen misslyckades
onboarding-user_height-manual-tip = Medan du justerar din längd kan du prova olika poser och se hur skelettet stämmer överens med din kropp.
onboarding-user_height-reset-warning = <b>Varning:</b> Detta återställer dina proportioner så att de baseras på din längd.
    Är du säker på att du vill göra detta?

## Home
home-settings = Inställningar för startsidan
home-settings-close = Stäng
home-connection_group-wifi = Wi-Fi-trackers
home-connection_group-driver = VR-enheter
home-connection_group-vmc = VMC-trackers
home-connection_group-vrc = VRChat OSC-trackers
home-new_trackers-count =
    { $count ->
    [one] { $count } ny tracker
    *[other] { $count } nya trackers
    }
home-new_trackers-pill = { $count } nya
home-new_trackers-add = Lägg till
home-new_trackers-add_all = Lägg till alla
home-new_trackers-adding = Ansluter…
home-new_trackers-ignore = Ignorera tills { -app-name } startar om
home-new_trackers-official_board = SlimeVR Tracker
home-no_trackers-title = Inga trackers anslutna
home-no_trackers-description = Anslut en tracker eller slå på dina befintliga trackers för att komma igång
home-no_trackers-connect = Ansluta spårare
home-no_trackers-guide = Visa installationsguide

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Realtidstelemetri
tracker-connection-dongle_settings = Dongle-inställningar
tracker-connection-collapse = Fäll ihop grupp
tracker-connection-expand = Expandera grupp

## Trackers Still On notification
trackers_still_on-modal-title = Trackers är fortfarande på
trackers_still_on-modal-description = En eller flera trackers är fortfarande på.
    Vill du ändå avsluta { -app-name }?
trackers_still_on-modal-confirm = Stäng { -app-name }
trackers_still_on-modal-cancel = Vänta...

## Firmware tool globals
firmware_tool-next_step = Nästa steg
firmware_tool-previous_step = Föregående steg
firmware_tool-ok = Ser bra ut
firmware_tool-retry = Försök igen
firmware_tool-select_all = Välj alla trackers
firmware_tool-loading = Ansluter till server

## Firmware tool Steps
firmware_tool = DIY-firmwareverktyg
firmware_tool-description = Gör att du kan konfigurera och flasha dina DIY-trackers
firmware_tool-not_available = Hoppsan, firmwareverktyget är inte tillgängligt för tillfället. Kom tillbaka senare!
firmware_tool-not_compatible = Firmwareverktyget är inte kompatibelt med denna version av servern. Uppdatera din server!
firmware_tool-select_source = Välj firmware att flasha
firmware_tool-select_source-description = Välj den firmware du vill flasha på ditt kort
firmware_tool-select_source-error = Kunde inte läsa in källor
firmware_tool-select_source-board_type = Korttyp
firmware_tool-select_source-firmware = Firmware-källa
firmware_tool-select_source-version = Firmware-version
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Utveckling
firmware_tool-select_source-latest = Senaste
firmware_tool-select_source-prerelease = Förhandsversion
firmware_tool-select_source-not_selected = Ingen källa vald
firmware_tool-select_source-no_boards = Inga tillgängliga kort för denna källa
firmware_tool-select_source-no_versions = Inga tillgängliga versioner för denna källa
firmware_tool-board_defaults = Konfigurera ditt kort
firmware_tool-board_defaults-description = Ställ in stift eller inställningar för din hårdvara
firmware_tool-board_defaults-add = Lägg till

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Ta bort
firmware_tool-board_defaults-reset = Återställ till standard
firmware_tool-board_defaults-error-required = Obligatoriskt fält
firmware_tool-board_defaults-error-format = Ogiltigt format
firmware_tool-board_defaults-error-format-number = Inte ett tal
firmware_tool-flash_method_step = Flashningsmetod
firmware_tool-flash_method_step-description = Välj vilken flashningsmetod du vill använda
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Använd trådlös metod (OTA). Din tracker använder Wi-Fi för att uppdatera sin firmware. Fungerar endast på trackers som redan har konfigurerats.
firmware_tool-flash_method_step-ota-info = Vi använder dina Wi-Fi-uppgifter för att flasha trackern och bekräfta att allt fungerade korrekt.
    <b>Vi lagrar inte dina Wi-Fi-uppgifter!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Använd en USB-kabel för att uppdatera din tracker.
firmware_tool-flashbtn_step = Tryck på boot-knappen
firmware_tool-flashbtn_step-description = Innan du går vidare till nästa steg finns det några saker du behöver göra
firmware_tool-flashbtn_step-board_SLIMEVR = Stäng av trackern, ta bort höljet (om det finns något), anslut USB-kabeln till datorn och följ sedan stegen för din revision av SlimeVR-kortet:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Slå på trackern samtidigt som du kortsluter den andra rektangulära FLASH-kontaktytan från kanten på ovansidan av kortet mot mikrokontrollerns metallskärm. Trackerns lysdiod bör blinka kort.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Slå på trackern samtidigt som du kortsluter den runda FLASH-kontaktytan på ovansidan av kortet mot mikrokontrollerns metallskärm. Trackerns lysdiod bör blinka kort.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Slå på trackern samtidigt som du håller in FLASH-knappen på ovansidan av kortet. Trackerns lysdiod bör blinka kort.
firmware_tool-flashbtn_step-board_OTHER = Innan du flashar behöver du troligen försätta trackern i bootloader-läge.
    Oftast innebär det att du trycker på boot-knappen på kortet innan flashningen startar.
    Om flashningen får timeout i början beror det troligen på att trackern inte var i bootloader-läge.
    Se flashningsinstruktionerna för ditt kort för att lära dig hur du går in i bootloader-läge.
firmware_tool-flash_method_ota-title = Flashar via Wi-Fi
firmware_tool-flash_method_ota-devices = Upptäckta OTA enheter:
firmware_tool-flash_method_ota-no_devices = Det finns inga kort som kan uppdateras med OTA, se till att du valde rätt kort-typ
firmware_tool-flash_method_serial-title = Flashar via USB
firmware_tool-flash_method_serial-wifi = Wi-Fi information:
firmware_tool-flash_method_serial-devices-label = Upptäckta seriell enheter:
firmware_tool-flash_method_serial-devices-placeholder = Välj en seriell enhet.
firmware_tool-flash_method_serial-unknown_device = { $name } (ej igenkänd)
firmware_tool-flash_method_serial-no_devices = Det finns inga kompatibla upptäckta seriella enheter, se till att trackern är inkopplad
firmware_tool-build_step = Bygger
firmware_tool-build_step-description = Mjukvaran byggs, var vänlig vänta
firmware_tool-flashing_step = Flashar nu
firmware_tool-flashing_step-description = Dina trackers flashar, var vänlig och följ instruktionerna på skärmen.
firmware_tool-flashing_step-warning-v2 = Koppla inte ur eller stäng av trackern under processen, om du inte uppmanats att göra det. Det kan göra ditt kort ej användbart.
firmware_tool-flashing_step-flash_more = Flasha fler trackers
firmware_tool-flashing_step-exit = Stäng

## firmware tool build status
firmware_tool-build-QUEUED = Väntar på att byggas...
firmware_tool-build-CREATING_BUILD_FOLDER = Skapar bygges-filen
firmware_tool-build-DOWNLOADING_SOURCE = Laddar ner källkoden
firmware_tool-build-EXTRACTING_SOURCE = Extraherar källkoden
firmware_tool-build-BUILDING = Bygger mjukvaran.
firmware_tool-build-SAVING = Sparar bygget.
firmware_tool-build-DONE = Byggning färdig
firmware_tool-build-ERROR = Kunde ej bygga mjukvaran

## Firmware update status
firmware_update-status-DOWNLOADING = Laddar ner mjukvaran
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Var vänlig och stäng av och på trackern
firmware_update-status-AUTHENTICATING = Autentiserar med MCU:n
firmware_update-status-UPLOADING = Laddar upp mjukvaran
firmware_update-status-SYNCING_WITH_MCU = Synkroniserar med MCU:n
firmware_update-status-REBOOTING = Tillämpar uppdateringen
firmware_update-status-PROVISIONING = Ställer in Wi-Fi informationen
firmware_update-status-DONE = Uppdatering klar!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Kunde inte hitta enheten
firmware_update-status-ERROR_TIMEOUT = Uppdateringsprocessen är i timeout
firmware_update-status-ERROR_DOWNLOAD_FAILED = Kunde inte ladda ner mjukvaran
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Kunde inte autentisera med MCU:n
firmware_update-status-ERROR_UPLOAD_FAILED = Kunde inte ladda upp mjukvaran
firmware_update-status-ERROR_PROVISIONING_FAILED = Kunde inte ställa in Wi-Fi informationen
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Uppdaterings-metoden är inte stödd
firmware_update-status-ERROR_UNKNOWN = Okänd errror

## Dedicated Firmware Update Page
firmware_update-title = Mjukvaro-uppdatering
firmware_update-devices = Tillgängliga enheter
firmware_update-devices-description = Välj de trackers du vill uppdatera till den senaste versionen av SlimeVR-firmware.
firmware_update-no_devices = Se till att de trackers du vill uppdatera är PÅ och anslutna till Wi-Fi!
firmware_update-changelog-title = Uppdaterar till { $version }
firmware_update-looking_for_devices = Söker efter enheter att uppdatera...
firmware_update-retry = Försök igen
firmware_update-update = Uppdatera valda spårare
firmware_update-exit = Stäng

## Tray Menu
tray_menu-show = Visa
tray_menu-hide = Göm
tray_menu-quit = Avsluta

## First exit modal
tray_or_exit_modal-title = Vad ska stängningsknappen göra?

# Multiline text
tray_or_exit_modal-description = Detta gör att du kan välja om du vill avsluta servern eller minimera den till facket när du trycker på stäng-knappen. Du kan ändra detta senare i gränssnittsinställningarna!
tray_or_exit_modal-radio-exit = Avsluta vid stängning
tray_or_exit_modal-radio-tray = Minimera till systemfältet
tray_or_exit_modal-submit = Spara
tray_or_exit_modal-cancel = Avbryt

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Konfigurationsvarningar för VRChat
vrc_config-page-desc = Den här sidan visar status för dina VRChat-inställningar och vilka inställningar som är inkompatibla med { -app-name }. Vi rekommenderar starkt att du åtgärdar alla varningar som visas här för bästa användarupplevelse med { -app-name }.
vrc_config-page-help = Hittar inte inställningen?
vrc_config-page-help-desc = Kolla vår <a>dokumentation på detta området!</a>
vrc_config-page-big_menu = Tracking & IK (stora menyn)
vrc_config-page-big_menu-desc = Inställningar relaterade till IK i stora inställnings-menyn
vrc_config-page-wrist_menu = Tracking & IK (handleds-meny)
vrc_config-page-wrist_menu-desc = Inställningar relaterade till IK i lilla inställnings-menyn (handleds-meny)
vrc_config-on = På
vrc_config-off = Av
vrc_config-setting_name = VRChat inställningsnamn
vrc_config-recommended_value = Rekommenderat värde
vrc_config-current_value = Nuvarande värde
vrc_config-mute = Tysta Varning
vrc_config-mute-btn = Stäng av ljud
vrc_config-unmute-btn = Sätt på ljud
vrc_config-legacy_mode = Använd gammal IK Solving
vrc_config-disable_shoulder_tracking = Avaktivera axel-spårning
vrc_config-tracker_model = FBT Spårnings-modell
vrc_config-avatar_measurement_type = Avatar-mätning
vrc_config-calibration_visuals = Visa visuella kalibrerings-element
vrc_config-user_height = Användarens riktiga längd
vrc_config-spine_mode = FBT-ryggradsläge
vrc_config-spine_mode-UNKNOWN = Okänd
vrc_config-spine_mode-LOCK_HIP = Lås höften
vrc_config-spine_mode-LOCK_HEAD = Lås huvudet
vrc_config-spine_mode-LOCK_BOTH = Lås båda
vrc_config-tracker_model-UNKNOWN = Okänd
vrc_config-tracker_model-AXIS = Vridaxel
vrc_config-tracker_model-BOX = Låda
vrc_config-tracker_model-SPHERE = Sfär
vrc_config-tracker_model-SYSTEM = System
vrc_config-avatar_measurement_type-UNKNOWN = Okänd
vrc_config-avatar_measurement_type-HEIGHT = Längd
vrc_config-avatar_measurement_type-ARM_SPAN = Armspann

## Error collection consent modal
error_collection_modal-title = Kan vi samla errors?
error_collection_modal-subtitle = Att dela felrapporter hjälper oss att hitta och åtgärda buggar snabbare.
error_collection_modal-change_later = Du kan ändra den här inställningen senare under avsnittet Beteende på inställningssidan.
error_collection_modal-confirm = Jag tillåter.
error_collection_modal-cancel = Jag vill inte

## Crash screen
crash_screen-title = Något gick fel
crash_screen-description = Gränssnittet kraschade. Att ladda om brukar lösa det. Om du rapporterar problemet, bifoga fel-ID:t nedan.
crash_screen-event_id = Fel-ID: { $id }
crash_screen-copy = Kopiera fel-ID
crash_screen-reload = Ladda om

## Tracking checklist section
tracking_checklist = Checklista för spårning
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Inställningar för spårningschecklista
tracking_checklist-settings-close = Stäng

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Fäll ihop checklista
tracking_checklist-expand = Expandera checklista
tracking_checklist-status-incomplete = Inte redo än
tracking_checklist-status-partial =
    { $count ->
    [one] Du har 1 varning!
    *[other] Du har { $count } varningar!
    }
tracking_checklist-status-complete = Du är redo att använda { -app-name }!
tracking_checklist-MOUNTING_METHOD = Välj en metod för monteringskalibrering
tracking_checklist-MOUNTING_METHOD-desc = Välj hur dina spårare ska kalibreras efter hur de är monterade på kroppen.
tracking_checklist-MOUNTING_METHOD-settings_desc = Visas när du inte har valt en metod för monteringskalibrering.
tracking_checklist-MOUNTING_CALIBRATION = Utför en monteringskalibrering
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Visas när dina spårare behöver en monteringskalibrering.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Utför en monteringskalibrering för fötter
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Visas när dina fotspårare behöver en monteringskalibrering.
tracking_checklist-FULL_RESET = Utför en fullständig återställning
tracking_checklist-FULL_RESET-desc = Vissa spårare behöver återställas.
tracking_checklist-FULL_RESET-settings_desc = Visas när vissa av dina spårare behöver en fullständig återställning.
tracking_checklist-STEAMVR_DISCONNECTED = Anslut till SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR körs inte, eller så har du ännu inte anslutit ditt headset till SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Visas när SteamVR inte körs eller SlimeVR-drivrutinen inte läses in.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Drivrutinen har blockerats av SteamVR på grund av en tidigare SteamVR-krasch.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Drivrutinen är inaktiverad i SteamVR-inställningarna.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Drivrutinen är inte installerad.
tracking_checklist-STEAMVR_DISCONNECTED-open = Starta SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Aktivera drivrutin
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Drivrutinen är aktiverad. Starta SteamVR manuellt eller starta om det om det redan körs.
tracking_checklist-STEAMVR_HANDS_ENABLED = Handspårare aktiverade
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Du har aktiverat de virtuella handspårarna i SteamVR. Detta gör att knapptryckningar inte fungerar i SteamVR och i spel.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Visas när dina händer dirigeras till SteamVR/Monado på ett sätt som ersätter indata från dina riktiga handkontroller.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Inaktivera dem
tracking_checklist-STEAMVR_OSC_TRACKERS = Kontrollera utdata via SteamVR och OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = SteamVR-drivrutinen är ansluten. Om du bara använder SteamVR-spårare bör du stänga av OSC-spårare så att spårarna inte visas två gånger i VRChat.
tracking_checklist-STANDABLE_INSTALLED = Standable är installerat
tracking_checklist-STANDABLE_INSTALLED-desc = Standable orsakar ofta spårningsproblem när det används tillsammans med { -app-name }. Standable bör avinstalleras helt i Steam för att undvika problem.
    Du måste stänga SteamVR innan du avinstallerar Standable i Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Visas när Standable är installerat, eftersom det ofta orsakar spårningsproblem med { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Kalibrera dina spårare
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Du utförde inte spårarkalibrering. Låt dina spårare (markerade i gult) vila på en stabil yta i några sekunder.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Visas när dina spårare fortfarande behöver vila på en stabil yta för att kalibreras.
tracking_checklist-TRACKER_ERROR = Spårare med fel
tracking_checklist-TRACKER_ERROR-desc = Vissa av dina spårare har ett fel. Starta om spårarna som är markerade i gult.
tracking_checklist-TRACKER_ERROR-settings_desc = Visas när en spårare rapporterar ett fel och behöver startas om.
tracking_checklist-VRCHAT_SETTINGS = Konfigurera VRChat-inställningar
tracking_checklist-VRCHAT_SETTINGS-desc = Du har felkonfigurerade VRChat-inställningar! Detta kan påverka din spårning negativt.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Visas när dina VRChat-inställningar kan försämra din spårning.
tracking_checklist-VRCHAT_SETTINGS-open = Gå till VRChat-varningar
tracking_checklist-UNASSIGNED_HMD = VR-headset inte tilldelat till Huvud
tracking_checklist-UNASSIGNED_HMD-desc = VR-headsetet bör tilldelas som en huvudspårare.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Visas när ditt VR-headset inte är tilldelat till huvudet.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Ändra din nätverksprofil
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Din nätverksprofil är för närvarande inställd på Offentlig ({ $adapters }).
    Detta rekommenderas inte för att { -app-name } ska fungera korrekt.
    <PublicFixLink>Se hur du åtgärdar det här.</PublicFixLink>
    *[other] Vissa av dina nätverkskort är inställda på offentlig:
    { $adapters }
    Detta rekommenderas inte för att { -app-name } ska fungera korrekt.
    <PublicFixLink>Se hur du åtgärdar det här.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Öppna Kontrollpanelen
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Visas när ett nätverkskort är inställt på Offentligt, vilket kan hindra spårare från att ansluta.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Konfigurera kontinuerlig kalibrering
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Aktivera kontinuerlig kalibrering för att minska yaw-drift i 6-axliga IMU:er
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Visas när kontinuerlig kalibrering inte är aktiverad.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Öppna inställningar för kontinuerlig kalibrering
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Aktivera OSC-spårningsdata i VRChat
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat är anslutet, men skickar inte tillbaka dina spårningsdata för huvud och händer. Slå på reglaget för OSC-spårningsdata i VRChats inställningar. <OscTrackingLink>Se hur du aktiverar det.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Visas när VRChat är anslutet men inte skickar tillbaka dina spårningsdata för huvud och händer.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Gå till VRChats OSC-inställningar
tracking_checklist-ignore = Ignorera
preview-recenter_mocap = Centrera om mocap-läge
preview-disable_render = Inaktivera rendering
preview-disabled_render = Rendering inaktiverad
preview-render_mode = Byt renderingsläge
preview-reset_camera = Återställ kamera
preview-tracking = Förhandsvisning av spårning i 3D
preview-camera_controls = Rotera vyn med piltangenterna och flytta den med Skift och piltangenterna. Zooma med plus och minus. Tryck på Home för att återställa kameran.
toolbar-mounting_calibration = Monterings-återställning
toolbar-mounting_calibration-pick_method = Välj monteringsmetod
toolbar-mounting_calibration-default = Kropp
toolbar-mounting_calibration-feet = Fötter
toolbar-mounting_calibration-toes = Tår
toolbar-mounting_calibration-fingers = Fingrar
toolbar-drift_reset = Driftåterställning
toolbar-assigned_trackers =
    { $count ->
    [one] { $count } spårare tilldelad
    *[other] { $count } spårare tilldelade
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] { $count } spårare otilldelad
    *[other] { $count } spårare otilldelade
    }

## Native app
titlebar-restore = Återställ fönster
navbar-checklist = Checklista
navbar-more = Mer
navbar-vr_mode = VR-läge
sidebar-skeleton = 3D-skelett
sidebar-skeleton-unavailable = Skelettförhandsvisning inte tillgänglig
sidebar-resize = Ändra storlek på höger panel
settings-sidebar-resize = Ändra storlek på inställningsmenyn
proportions-preview-resize = Ändra storlek på 3D-förhandsvisningen
sidebar-hide = Dölj höger panel
sidebar-show = Visa höger panel
bvh-save_path = Sökväg till BVH-fil
home-connection_group-hid = HID-spårare
home-connection_group-dongle = Dongel #{ $id }
home-no_assigned_trackers-title = Inga tilldelade spårare
home-no_assigned_trackers-description = Tilldela dina spårare för att visa dem i den här listan.
tracker-table-column-signal = Ping / Signalstyrka
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Ingen aktuell radiotelemetri
tracker-continuous_calibration-locked = Kontinuerlig kalibrering låst
tracking_checklist-FIRMWARE_UPDATE = Uppdatera spårarfirmware

## Native settings
settings-section-select = Inställningsavsnitt
settings-host-feature_unavailable = { $feature } är inte tillgängligt på den här värden.
settings-host-service_unavailable = Den här värden tillhandahåller ingen inställningstjänst.
settings-profiles-active_badge = Aktiv
settings-profiles-no_active = Ingen aktiv profil
settings-interface-behavior-start_on_boot = Starta när jag loggar in
settings-interface-behavior-performance = Prestanda
settings-interface-behavior-fast_mode = Snabbläge
settings-interface-behavior-fast_mode-description = Uppdatera livegränssnittet oftare.
settings-home-trackers = Visa spårare
settings-home-trackers-assigned = Tilldelade spårare
settings-home-trackers-all = Alla spårare
settings-keybinds-delay_ms = Fördröjning (millisekunder)
settings-keybinds-edit = Redigera
settings-keybinds-empty = Inga genvägsåtgärder är registrerade.
settings-keybinds-record = Spela in genväg
settings-keybinds-unbound = Obunden
settings-tracking-filtering-description = Balansera minskat skak mot spårningsfördröjning.
settings-tracking-position_constraints = Position och begränsningar
settings-trackers-calibration_group = Magnetometer och kalibrering
settings-trackers-calibration_mode = Kalibreringsläge
settings-trackers-drift_compensation = Driftkompensation
settings-value-seconds = { $label } (sekunder)
settings-resets-delays = Återställningsfördröjningar
settings-resets-delays-description = Tid att inta position före varje återställning.
settings-resets-tap = Knacka för att återställa
settings-resets-tap-description = Aktivera återställningsgester på spårare som stöds.
settings-routing-cell-fixed = Fast
settings-routing-cell-na = Ej tillämpligt
settings-routing-output-driver_short = Drivrutin
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Skicka huvud
settings-osc-vrchat-send_toes = Skicka tår
settings-osc-vrchat-use_oscquery = Upptäck med OSCQuery
settings-osc-vmc-avatar-pick = Välj avatar (.vrm eller .glb)…
settings-osc-vmc-avatar-clear = Rensa avatar
settings-osc-vmc-avatar-none = Ingen VRM-avatar inläst
vrc_config-badge-matches = Matchar
vrc_config-badge-muted = Tystad
vrc_config-badge-review = Granska
vrc_config-empty = Inga inställningar att kontrollera.
settings-serial-auto = Auto
settings-serial-baud = { $baud } baud
settings-serial-connect_tracker = Anslut en spårare via USB och välj dess serieport.
settings-serial-connection_failed = Seriell anslutning misslyckades
settings-serial-device_disconnected = Den valda spåraren kopplades från.
settings-serial-device_info = Enhetsinfo
settings-serial-factory_reset-confirm = Fabriksåterställ { $tracker }?
settings-serial-factory_reset-loss = Spårarens Wi-Fi-uppgifter och kalibrering kommer att raderas.
settings-serial-unavailable = Den här värden tillhandahåller ingen seriekonsol.
settings-serial-waiting_output = Väntar på seriell utdata.
settings-logs-level-all = Alla nivåer
settings-logs-level-trace = Spårning
settings-logs-matches_empty = Inga loggposter matchar den valda nivån.
settings-logs-unavailable = Loggströmning är inte tillgänglig på den här värden.
settings-config-title = Konfiguration
settings-config-description = Visa den aktuella konfigurationen eller öppna mappen som innehåller dess filer.
settings-config-inspect = Visa rå JSON
settings-config-refresh = Uppdatera rå JSON
settings-config-hide = Dölj JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Visa { -app-name }
tray-quit = Avsluta { -app-name }
tray-tooltip = { -app-name } Server
exit_warning-title = Spårare är fortfarande anslutna
exit_warning-description =
    { $count ->
    [one] 1 spårare är för närvarande ansluten. Om du stänger { -app-name } stoppas spårningen.
    *[other] { $count } spårare är för närvarande anslutna. Om du stänger { -app-name } stoppas spårningen.
    }
exit_warning-confirm = Avsluta ändå
exit_warning-minimize = Minimera till systemfältet
exit_warning-cancel = Avbryt
exit_warning-disable = Varna mig inte igen när spårare är anslutna
settings-continuous_calibration-unavailable = Inte tillgänglig
settings-continuous_calibration-use_pose = Använd pose
settings-continuous_calibration-reset_pose = Återställ pose
settings-continuous_calibration-hide_poses = Dölj alternativ för vilopose
settings-continuous_calibration-loading = Läser in inställningar för kontinuerlig kalibrering…
settings-continuous_calibration-settings_unavailable = Inställningar för kontinuerlig kalibrering är inte tillgängliga.
settings-continuous_calibration-save_error = Kunde inte spara inställningar för kontinuerlig kalibrering.
settings-continuous_calibration-debug-report = Diagnostikrapport
settings-continuous_calibration-debug-copied = Kopierat
settings-continuous_calibration-debug-copy_requested = Kopiering begärd
settings-continuous_calibration-debug-copy_failed = Kunde inte kopiera. Markera rapporten för att kopiera den manuellt.
settings-continuous_calibration-debug-no_corrections = Inga spårarkorrigeringar har rapporterats.
settings-continuous_calibration-recorder-get_into_position = Inta position
settings-continuous_calibration-recorder-cancelled = Poseinspelningen avbröts.
settings-continuous_calibration-recorder-unavailable = Poseinspelning är inte tillgänglig.
settings-continuous_calibration-recorder-already_running = En poseinspelning pågår redan.
settings-continuous_calibration-recorder-start_error = Kunde inte starta poseinspelningen.
settings-continuous_calibration-recorder-cancel_error = Kunde inte avbryta poseinspelningen.
tracking_checklist-checking = Kontrollerar spårningskonfigurationen…
tracking_checklist-status-checking = Kontrollerar
tracking_checklist-status-clear = Ingen åtgärd krävs
tracking_checklist-status-required = Krävs
tracking_checklist-status-blocked = Blockerad av ett tidigare steg
tracking_checklist-status-warning = Rekommenderas
tracking_checklist-muted_session = Tystad för den här sessionen
tracking_checklist-muted_permanent = Tystad permanent
tracking_checklist-mute_session = Tysta för den här sessionen
tracking_checklist-mute_permanent = Tysta permanent
tracking_checklist-muted_steps = Tystade steg ({ $count })
tracking_checklist-muted_empty = Inga tystade steg.
tracking_checklist-permanent_unavailable = Permanent tystning är inte tillgänglig. Sessionstystningar gäller tills sessionen avslutas.
tracking_checklist-error-open_network = Kunde inte öppna nätverksinställningarna.
tracking_checklist-error-run_action = Kunde inte köra den här åtgärden.
tracking_checklist-error-save_mute = Kunde inte spara tystningen i checklistan.
vr_mode-unavailable_count = Otillgängliga: { $count }
vr_mode-status_summary = Statusöversikt för spårare
onboarding-assign_trackers-update_error = Kunde inte uppdatera spårartilldelningarna.
onboarding-assign_trackers-stale = Spåraren eller den aktiva profilen har ändrats. Välj spåraren igen.
onboarding-assign_trackers-replace_title = Ersätta spåraren som är tilldelad { $part }?
onboarding-assign_trackers-replace_desc = Tilldelningen för { $tracker } tas bort.
onboarding-assign_trackers-replace_confirm = Ersätt spårare
onboarding-assign_trackers-changed = Den tilldelade spåraren har ändrats. Välj kroppsdelen igen.
onboarding-assign_trackers-reset_desc = Tilldelningen tas bort för alla tilldelade spårare.
onboarding-save_error = Kunde inte spara konfigurationen. Försök igen.
onboarding-confirm_error = Kunde inte öppna bekräftelsen för konfigurationen.
onboarding-wifi-unavailable = Wi-Fi-konfigurering via USB är inte tillgänglig i den här sessionen.
onboarding-wifi-generic_error = Kunde inte konfigurera spåraren via USB.
onboarding-wifi-password_min = Ange minst 8 byte, eller lämna lösenordet tomt för ett öppet nätverk.
calibration-unit-metric = Metriskt (cm)
calibration-unit-imperial = Imperiskt (ft, in)
calibration-height-measure_vr = Mät i VR
calibration-height-measured = Längd uppmätt och tillämpad.
calibration-height-no_progress = Längdkalibrering har begärts. Inga realtidsframsteg har rapporterats.
calibration-height-manual = Ange längd manuellt
calibration-height-feet = Fot
calibration-height-inches = Tum
calibration-height-cm = Centimeter
calibration-height-apply = Tillämpa längd
calibration-height-unavailable = Det går inte att tillämpa en angiven längd i den här sessionen.
calibration-height-devices_required = För att mäta din längd i VR behöver du ansluta ett VR-headset och minst en handkontroll med positionsspårning.
calibration-height-replace_title = Ersätta anpassade kroppsproportioner?
calibration-height-replace_desc = Skalning efter längd ersätter dina anpassade benlängder med längdbaserade proportioner.
calibration-height-replace_confirm = Ersätt proportioner
calibration-height-apply_error = Kunde inte tillämpa din längd.
calibration-height-start_error = Kunde inte starta längdkalibreringen.
calibration-height-cancel_error = Kunde inte avbryta längdkalibreringen.
calibration-height-standing = Kroppslängd i stående ställning
calibration-height-eye = Ögonhöjd i stående ställning
calibration-height-estimated = Uppskattad
calibration-height-manual_source = Angiven manuellt
calibration-height-measured_source = Uppmätt i VR
calibration-height-unknown = Okänd källa
calibration-height-from_skeleton = Från skelett
calibration-height-tip = Justeringar sparas automatiskt. Benlängderna ändras först när du skalar om skelettet.
calibration-height-clear = Rensa stående kroppslängd
calibration-height-save = Spara det visade värdet
calibration-height-scale_standing = Skala efter stående kroppslängd
calibration-height-scale_eye = Skala efter ögonhöjd
calibration-height-scale_warning = Benlängderna återställs utifrån din kroppslängd i stående ställning. Uppmätta och manuellt angivna ögonhöjder ändras inte.
calibration-height-reset_title = Återställa benlängderna?
calibration-height-eye_saved = Ögonhöjden har mätts. Benlängderna är oförändrade.
calibration-height-skeleton = Skelettets höjd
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
calibration-height-adopt_skeleton_eye = Använd skelettets ögonhöjd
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
calibration-autobone-keep_skeleton = Behåll skelettets höjd
calibration-autobone-keep_desc = Stäng av detta för att uppskatta ögonhöjden utifrån dina rörelser. Din kroppslängd i stående ställning ändras inte.
calibration-autobone-eye_updated = När du väljer ”Tillämpa proportioner” sparas en uppskattad ögonhöjd på { $heightCm } cm.
calibration-autobone-eye_fallback = Det var för lite rörelse för att uppskatta ögonhöjden, så den är oförändrad.
calibration-proportions-grouped = Grupperade / proportioner
calibration-proportions-precise = Exakta längder
calibration-proportions-adjust_ratios = Justera proportioner: { $group }
calibration-proportions-ratios_desc = Om du ändrar en proportion omfördelas övriga längder i gruppen utan att den totala längden ändras.
calibration-proportions-reset_title = Återställa kroppsproportioner?
calibration-proportions-reset_desc = Dina anpassade benlängder ersätts med standardvärdena för din inställda längd.
calibration-proportions-reset_button = Återställ till standard…
calibration-proportions-import = Importera JSON…
calibration-proportions-export = Exportera JSON…
calibration-proportions-empty = Inga kroppsmått har rapporterats för den aktiva profilen.
calibration-proportions-grouped_hint = Justera den totala längden för en grupp eller hur dess enskilda delar fördelas.
calibration-proportions-precise_hint = Ange enskilda mått i centimeter.
calibration-proportions-editing_unavailable = Redigering av mått är inte tillgänglig i den här sessionen.
calibration-proportions-save_error = Kunde inte spara det här måttet.
calibration-proportions-reset_error = Kunde inte återställa kroppsproportionerna.
calibration-proportions-import_error = Kunde inte importera body-proportions.json.
calibration-proportions-export_error = Kunde inte exportera body-proportions.json.
calibration-proportions-export_title = Exportera kroppsproportioner
calibration-proportions-export_format = Exportformat
calibration-proportions-export_format_current = Nuvarande skelett
calibration-proportions-export_format_v21 = v21 (äldre)
calibration-proportions-export_saved = Sparat i { $path }.
calibration-proportions-import_applied = Kroppsproportionerna har tillämpats.
calibration-proportions-import_converted = Kroppsproportionerna har konverterats och tillämpats. Äldre förskjutningar för huvud, kontroller och trackers har inga motsvarigheter; det nuvarande skelettets geometri används i stället.
calibration-proportions-export_v21_note = v21 slår ihop midjesegment och ankelhöjd till äldre längder. Separata midjeförhållanden och anklarnas vridpunkter bevaras inte.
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
calibration-autobone-unavailable_desc = Kompatibilitetslagret för serveromskrivningen i fas 1 kan rapportera AutoBone-tillgänglighet, men kör inte AutoBone. Poseinspelning och fullständig optimering över flera epoker planeras för fas 2.
calibration-autobone-alternative = Skala skelettet med hjälp av din längd eller justera enskilda mått manuellt.
calibration-autobone-scaled = Skalade proportioner
calibration-autobone-readiness-title = Spårarnas beredskap
calibration-autobone-intro = Om knäna pekar åt fel håll, kalibrera monteringen först. Fel längd kan påverka uppskattningarna.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Alla nödvändiga spårare strömmar data och är redo för inspelning.
calibration-autobone-readiness-not_ready = AutoBone kräver ett aktivt VR-headset eller en huvudspårare (drivrutin / OSC), en bålspårare samt spårare på både lår och underben. VMC-skelett är exkluderade.
calibration-autobone-readiness-head_pos = Huvudposition
calibration-autobone-readiness-head_rot = Huvudrotation
calibration-autobone-readiness-torso = Bålspårare
calibration-autobone-readiness-legs = Lår och underben
calibration-autobone-readiness-paused = Återuppta spårningen innan du startar AutoBone.
calibration-autobone-readiness-busy = Vänta tills längd- eller monteringskalibreringen är klar först.
calibration-autobone-preserve_height-label = Behåll nuvarande stående längd
calibration-autobone-preserve_height-desc = Behåll din inställda längd fast som standard. Stäng av för att låta AutoBone även uppskatta din längd när den inspelade rörelsen begränsar den tillräckligt väl.
calibration-autobone-guide-title = Inspelningssteg (40 sekunder)
calibration-autobone-guide-step_1 = 1. Stå rak och titta rakt fram i 4 sekunder.
calibration-autobone-guide-step_2 = 2. Håll båda fötterna plant mot golvet. Gör en lätt knäböj, sträck dig mot ett knä i taget och gör sedan en knäböj till.
calibration-autobone-guide-step_3 = 3. Återgå till utgångsläget och stå stilla tills tiden är ute.
calibration-autobone-start = Starta inspelning
calibration-autobone-recording-title = Spelar in rörelse
calibration-autobone-cue-timer = { $seconds } s kvar
calibration-autobone-recording-knees = Gör två knäböj så djupt som känns bekvämt. Res dig efter varje knäböj.
calibration-autobone-recording-left = Vrid dig lite åt vänster och sträck dig mot vänster knä. Räta på dig igen.
calibration-autobone-recording-right = Vrid dig lite åt höger och sträck dig mot höger knä. Räta på dig igen.
calibration-autobone-recording-lower = Sänk höfterna lite till om det känns bra och räta sedan på dig.
calibration-autobone-recording-repeat = Gör två lätta knäböj till. Håll hälarna i golvet.
calibration-autobone-recording-return = Återgå till utgångsläget nu. Stå stilla även om du avslutar tidigt.
calibration-autobone-recording-phase-startNeutral = Stå rak och titta rakt fram.
calibration-autobone-recording-phase-endNeutral = Återgå till neutral position och stå stilla…
calibration-autobone-recording-timer = { $elapsed } / { $total } s
calibration-autobone-recording-frames = { $frames } synkroniserade bildrutor
calibration-autobone-recording-coverage = Huvud ΔY { $hmdCm } cm · Knäböjning { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Avsluta i förtid
calibration-autobone-processing-title = Optimerar kroppsproportioner
calibration-autobone-processing-step = Iteration { $step } / { $total } · Vrist-RMS { $rmsCm } cm
calibration-autobone-review-title = Granska AutoBone-uppskattningar
calibration-autobone-review-weak = Vissa längder bygger på vanliga proportioner eller har nått ett gränsvärde. Om de verkar fel, kontrollera kroppslängden och monteringen och spela in igen.
calibration-autobone-review-subtitle = Mindre glidning tyder på bättre anpassning till den här inspelningen. Kontrollera längderna innan du använder dem. Profilen är oförändrad.
calibration-autobone-review-contact = Fotledernas beräknade positioner varierade. Om fötterna stod kvar på samma ställe kan du granska och använda de nya längderna. Om du tog ett steg, spela in igen.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Ren FK-fotglidning (denna inspelning)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Uppskattad vristförskjutning (modell med fast vristhöjd)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Inspelningens täckning
calibration-autobone-metric-samples-value = { $usable } / { $total } bildrutor · { $bands } ryggradssegment
calibration-autobone-height-updated = Uppskattad stående längd: { $heightCm } cm (sparas när du tillämpar).
calibration-autobone-height-fallback = Stående längd behölls oförändrad eftersom denna inspelning inte gav tillräckligt starka begränsningar för ögonhöjden.
calibration-autobone-support-dataDriven = Datadriven
calibration-autobone-support-bandCoupled = Segmentkopplad
calibration-autobone-support-priorGuided = Priorstyrd
calibration-autobone-support-clamped = Begränsad
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Tillämpa proportioner
calibration-autobone-redo = Spela in igen
calibration-autobone-discard = Kassera
calibration-autobone-applied = AutoBone-proportioner har tillämpats på din profil.
calibration-autobone-retry = Försök igen
calibration-autobone-dismiss = Stäng
calibration-autobone-action_error = Det gick inte att slutföra AutoBone-åtgärden.
calibration-autobone-failure-title = AutoBone kunde inte slutföras
calibration-autobone-failure-WorkerUnavailable = AutoBones bakgrundsprocess är inte tillgänglig.
calibration-autobone-failure-MissingTrackers = Nödvändiga spårare för huvud, bål eller ben slutade strömma under inspelningen.
calibration-autobone-failure-InterruptedByReset = Inspelningen avbröts av en skelettåterställning.
calibration-autobone-failure-InterruptedByPause = Inspelningen avbröts eftersom spårningen pausades.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone avbröts eftersom profilinställningar eller spårartilldelningar ändrades.
calibration-autobone-failure-SourceChanged = En eller flera spårarkällor ändrades eller återanslöts under inspelningen.
calibration-autobone-failure-HmdTrackingUnstable = Headsetets spårning hoppade oväntat; kontrollera spårningsstabiliteten och försök igen.
calibration-autobone-failure-InsufficientData = Inte tillräckligt många synkroniserade bildrutor fångades.
calibration-autobone-failure-InsufficientMovement = Otillräcklig rörelse i knäböj, knäböjning eller bål upptäcktes.
calibration-autobone-failure-HighResidual = De nya längderna förbättrade inte modellens anpassning till inspelningen tillräckligt. Kontrollera den angivna kroppslängden och att remmarna sitter rätt.
calibration-autobone-failure-FkRegression = Enligt beräkningarna skulle fötterna glida mer med de nya längderna. Kontrollera den angivna kroppslängden och att remmarna sitter rätt.
calibration-autobone-failure-InfeasibleBounds = Den inspelade geometrin stod i konflikt med fysiska begränsningar för benlängder.
calibration-autobone-failure-NumericalFailure = Optimeringen stötte på instabila numeriska värden.
calibration-autobone-failure-Cancelled = AutoBone-kalibreringen avbröts.
calibration-autobone-failure-WorkerFailed = AutoBones bakgrundsprocess misslyckades oväntat.
calibration-mounting-blocker-full_reset = Stå rakt, titta rakt fram och kör en fullständig återställning innan du startar monteringskalibreringen.
calibration-mounting-blocker-no_trackers = Anslut och tilldela minst en aktiv spårare innan du kalibrerar monteringen.
calibration-mounting-blocker-positional_head = Stegmontering kräver ett headset eller en huvudspårare med positionsspårning.
calibration-mounting-auto_hint = Starta nedräkningen och håll posen tills den tar slut.
calibration-mounting-fingers = Håll handlederna raka och sträck ut fingrarna i linje med underarmarna.
calibration-mounting-toes = Håll tårna platt mot golvet utan att kröka dem.
glove_calibration-title = Handskkalibrering
glove_calibration-prepare = Gör först en fullständig återställning och kalibrera fingerspårarnas montering. Båda stegen nedan gäller alla händer som spåras.
glove_calibration-trackers = Anslut en handledsspårare och minst en fingerspårare på samma hand. Kontrollera spårarnas tilldelningar och spårningsstatus.
glove_calibration-open-hint = 1 av 2. Öppna händerna och sträck ut fingrarna. Håll händerna stilla tills nedräkningen är klar.
glove_calibration-open = Registrera öppna händer
glove_calibration-fist-hint = 2 av 2. Knyt händerna och håll dem knutna tills nedräkningen är klar. Då sparas kalibreringen.
glove_calibration-fist = Registrera knutna händer och spara
glove_calibration-clear-hint = Vill du ta bort den sparade handskkalibreringen för båda händerna i den här profilen? Du måste registrera båda poserna igen.
glove_calibration-clear = Rensa kalibrering
glove_calibration-cleared = Handskkalibreringen har rensats.
glove_calibration-saved = Handskkalibreringen har tillämpats. Tillfälliga spårare behåller den bara under den här sessionen.
glove_calibration-recapture = Registrera de öppna händerna igen. Använd samma spårare för båda poserna.
glove_calibration-bend = Du böjde inte fingrarna tillräckligt. Knyt händerna hårdare och försök igen.
calibration-mounting-front = Framifrån
calibration-mounting-side = Från sidan
calibration-mounting-feet_detail = Fötter i närbild
calibration-mounting-alignment = Titta rakt fram. Håll fötterna höftbrett isär och knäna lika långt ifrån varandra. Låt knäna peka åt samma håll som tårna.
calibration-mounting-live = Din pose
calibration-mounting-step_hint = Stå stilla och vänd dig framåt innan du börjar. Ta ett steg rakt fram, stanna och håll dig stilla medan spårarnas orientering beräknas.
calibration-mounting-step_start = Starta stegmontering
calibration-mounting-step_canceled = Stegmontering avbruten.
calibration-mounting-step_no_progress = Stegmontering har begärts. Inga realtidsframsteg har rapporterats.
calibration-mounting-manual-no_orientation = Ingen orientering rapporterad
calibration-mounting-manual-hint = Använd piltangenterna när en riktning är fokuserad, eller ange en anpassad vinkel.
calibration-mounting-manual-gamepad_hint = Använd piltangenterna eller styrkorset för att välja riktning. Bekräfta för att tillämpa.
calibration-mounting-manual-custom_yaw = Anpassad yaw (grader)
calibration-mounting-manual-apply = Tillämpa orientering
calibration-mounting-manual-keep = Behåll den här riktningen vid kalibrering med pose eller steg
calibration-mounting-manual-fixed = Låst riktning
calibration-mounting-manual-unfixed = Inte låst
calibration-mounting-manual-fixed_hint = Poserings- och stegkalibrering hoppar över denna tracker.
calibration-mounting-manual-unfixed_hint = Poserings- eller stegkalibrering kan uppdatera denna riktning.
calibration-mounting-manual-assign_first = Tilldela denna tracker till en kroppsdel för att redigera monteringen.
calibration-mounting-manual-lock_current = Lås nuvarande riktning
calibration-mounting-manual-unlock = Släpp låst riktning
calibration-mounting-manual-unavailable = Ändringar av monteringsorientering är inte tillgängliga i den här sessionen.
calibration-mounting-manual-save_error = Kunde inte spara monteringsorienteringen.
calibration-mounting-select_error = Kunde inte välja monteringsmetod.
tracker-detail-unavailable = Spåraren är inte längre tillgänglig
tracker-detail-hardware_radio = Hårdvara och radio
tracker-detail-voltage = Batterispänning
tracker-detail-charging = Laddar
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Aktivera användning av magnetometer i spårarinställningarna först.
tracker-detail-save_offset = Spara offset
tracker-detail-forget_unavailable = Det går inte att glömma Wi-Fi-enheter.
tracker-detail-extra_unavailable = Ytterligare spårarkontroller är inte tillgängliga.
tracker-detail-info_error = Kunde inte läsa in spårarinformation.
tracker-detail-telemetry_error = Kunde inte läsa in spårartelemetri.
dongle-detail-unavailable = Dongeln är inte längre tillgänglig
dongle-detail-save_name = Spara namn
dongle-detail-rename_unavailable = Det går inte att byta namn på den här dongeln.
dongle-detail-info_error = Kunde inte läsa in dongelinformation.
dongle-detail-paired_unavailable = Detaljer för parkopplade spårare är inte tillgängliga.
dongle-detail-telemetry_error = Kunde inte läsa in mottagartelemetri.
dongle-detail-tracker_details = Spårardetaljer
firmware-update-title = Firmwareuppdatering
firmware-update-description = Uppdatera kompatibla spårare via Wi-Fi eller USB. Håll dem påslagna och anslutna tills uppdateringen är klar.
firmware-update-unavailable = Firmwareuppdateringar är inte tillgängliga på den här värden.
firmware-update-available = Tillgängliga uppdateringar
firmware-update-checking = Söker efter kompatibla versioner för anslutna spårare…
firmware-update-none = Inga kompatibla uppdateringar finns tillgängliga för anslutna spårare.
firmware-update-local_file = Välj lokal firmware (.bin)…
firmware-update-local_selected = Vald avbildning: { $name }
firmware-update-unknown_version = Okänd version
firmware-update-version_change = { $current } till { $available }
firmware-update-queue_selected = Lägg valda uppdateringar i kö
firmware-update-queue_title = Uppdateringskö
firmware-update-retry = Försök igen
firmware-transport-ota = ESP OTA (TCP-port { $port })
firmware-transport-serial = Seriell ({ $port })
firmware-stage-queued = I kö
firmware-stage-downloading = Laddar ner firmware
firmware-stage-connecting = Ansluter
firmware-stage-authenticating = Autentiserar
firmware-stage-waiting-for-bootloader = Väntar på bootloader
firmware-stage-uploading = Laddar upp
firmware-stage-verifying = Verifierar firmware
firmware-stage-rebooting = Startar om spåraren
firmware-stage-provisioning = Konfigurerar Wi-Fi
firmware-stage-complete = Slutförd
firmware-stage-failed = Misslyckades
firmware-tool-intro = Bygg eller välj firmware för spårarens kort och IMU och flasha den sedan via en anslutning som stöds.
firmware-tool-unavailable = Det går inte att bygga eller flasha firmware på den här värden.
firmware-tool-step-configure = Konfigurera
firmware-tool-step-build = Bygg
firmware-tool-step-target = Välj enhet
firmware-tool-step-flash = Flasha
firmware-tool-current = (nuvarande)
firmware-tool-board_imu = Kort och IMU
firmware-tool-loading_sources = Läser in firmwarekällor…
firmware-tool-reload_sources = Läs in firmwarekällor igen
firmware-tool-no_sources = Inga firmwarekällor är tillgängliga.
firmware-tool-choose_source = Välj en firmwarekälla
firmware-tool-choose_board = Välj ditt kort
firmware-tool-choose_imu = Välj en IMU
firmware-tool-build_button = Bygg firmware
firmware-tool-select_local_bin = Välj lokal .bin-avbildning…
firmware-tool-back_configure = Tillbaka till konfiguration
firmware-tool-retry_build = Försök bygga igen
firmware-tool-choose_device = Välj en enhet
firmware-tool-built_image = Byggd avbildning: { $label }
firmware-tool-no_targets = Inget kompatibelt mål hittades. Anslut kortet via USB eller slå på en spårare som stöder OTA.
firmware-tool-boot_button_hint = Försätt kortet i bootloader-läge med dess boot-knapp innan du flashar.
firmware-tool-unknown_board_hint = Korttypen kan inte identifieras via den här porten. Kontrollera att det anslutna kortet stämmer överens med avbildningen.
firmware-tool-wifi_after_flash = Konfigurera Wi-Fi efter flashning
firmware-tool-wifi_usb_hint = Inloggningsuppgifterna skickas till spåraren via USB, inte till byggtjänsten.
firmware-tool-keep_powered = Håll enheten påslagen och ansluten under flashningen.
firmware-tool-change_config = Ändra konfiguration
firmware-tool-flash_wifi = Flasha via Wi-Fi
firmware-tool-flash_usb = Flasha via USB
firmware-tool-retry_flash = Försök flasha igen
firmware-tool-build_another = Bygg en annan avbildning

# Diagnostic charts

charts-history_window = Historikfönster
charts-now = Nu
charts-no_samples = Inga mätvärden i det här fönstret
charts-latest_samples = Senaste mätvärden
charts-seconds_ago = för { $seconds } s sedan
charts-telemetry_unavailable = Realtidstelemetri är inte tillgänglig
charts-telemetry_waiting = Väntar på spårartelemetri
charts-receiver_unavailable = Mottagartelemetri är inte tillgänglig
charts-receiver_waiting = Väntar på mottagartelemetri
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Gyroskop / magnetometer
charts-radio_rssi_loss = Radio-RSSI / paketförlust
charts-min_max = Min/Max
charts-series_loss = Förlust
charts-column_gap = Lucka
charts-packet_gaps = Paketluckor och tappade paket
charts-no_receiver_history = Ingen mottagarhistorik
charts-no_gaps = Inga observerade luckor i det här fönstret
charts-gaps_summary =
    { $count ->
    [one] 1 lucka i det här fönstret · Korta staplar: fördröjda · Höga staplar: tappade
    *[other] { $count } luckor i det här fönstret · Korta staplar: fördröjda · Höga staplar: tappade
    }
charts-packets_dropped = { $count } tappade
charts-no_confirmed_loss = ingen bekräftad paketförlust
charts-gap_timeline_label = Tidslinje för paketluckor. Använd piltangenterna för att granska händelser.
charts-observed_outage = observerat avbrott
tracker-detail-assign_error = Det gick inte att ändra spårarens tilldelning.
tracker-detail-mag_error = Det gick inte att ändra användningen av magnetometern.
tracker-detail-offset_error = Det gick inte att spara benförskjutningen.
tracker-detail-forget_error = Det gick inte att glömma Wi-Fi-spåraren.
tracker-detail-mag_unsupported = Den här spåraren har ingen magnetometer.
dongle-detail-rename_error = Det gick inte att byta namn på dongeln.
calibration-mounting-calibrate_error = Det gick inte att kalibrera monteringen.
calibration-mounting-full_reset_error = Det gick inte att köra en fullständig återställning.
calibration-mounting-countdown = Nedräkning för montering
calibration-mounting-stand_upright_hint = Stå rakt och titta rakt fram innan du trycker.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Återställ till standard
preview-enable_render = Aktivera rendering
preview-hidden_click_to_enable = Klicka för att aktivera 3D-förhandsvisningen igen
tracker-rotation-raw = Rå rotation
tracker-rotation-output = Utgående rotation
tracker-settings-model_preview-hide = Dölj
tracker-settings-model_preview-show = Visa 3D-förhandsvisning
widget-skeleton_visualizer-pause = Pausa
widget-skeleton_visualizer-resume = Återuppta
onboarding-assign_trackers-undo = Ångra
onboarding-assign_trackers-reset_confirm_count = Tilldelningen för alla { $count } spårare kommer att rensas. Du kan ångra detta direkt efteråt.
onboarding-assign_trackers-reset_undone = Tidigare tilldelningar återställda.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Importera från SlimeVR
official-import-description = Importera kroppsproportioner, spårartilldelningar, monteringsriktningar, inställningen för kontinuerlig kalibrering och OSC/VMC-utdata. Välj vrconfig.yml för SlimeVR v21 (fristående eller Steam) eller inställningsmappen med global.json för fristående v22.
official-import-rescan = Skanna igen
official-import-choose_file = Välj fil…
official-import-file_too_large = Den valda konfigurationsfilen är för stor för att läsas.…
official-import-mode-new_profile = Importera till en ny profil
official-import-mode-new_profile_desc = Skapa och byt till en separat importerad profil i stället för att skriva över din aktiva profil.
official-import-profile_name = Nytt profilnamn
official-import-profile_name_placeholder = importerad
official-import-detected_heading = Identifierade SlimeVR-installationer
official-import-detected_scanning = Skannar standardmappar för SlimeVR-konfiguration…
official-import-detected_empty = Inga konfigurationsmappar för SlimeVR hittades på standardplatserna. Välj en vrconfig.yml- eller v22 JSON-fil, eller ange en mappsökväg nedan.
official-import-badge-classic = vrconfig.yml (format { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Importera
official-import-path_placeholder = Sökväg till vrconfig.yml eller konfigurationsmapp för SlimeVR v22…
official-import-import_path = Importsökväg
official-import-summary-height = Längd { $heightCm } cm ({ $bones } anpassade ben)
official-import-summary-bones_only = { $bones } anpassade ben
official-import-summary-trackers = { $assigned }/{ $total } spårare tilldelade
official-import-result-title = Importerat till inställningarna "{ $settingsProfile }" och användaren "{ $userProfile }"
official-import-serial-autoscroll = Rulla automatiskt
official-import-serial-copy = Kopiera
official-import-serial-copied = Kopierad
official-import-serial-set_wifi = Ställ in Wi-Fi…
official-import-serial-wifi_title = Konfigurera spårarens Wi-Fi
official-import-serial-wifi_desc = Skicka inloggningsuppgifter för Wi-Fi-nätverket via USB-seriell anslutning till den anslutna ESP-spåraren.
official-import-serial-wifi_ssid = Nätverkets SSID
official-import-serial-wifi_password = Lösenord

# First-close tray choice & desktop preferences
tray_first_close-title = Stänga { -app-name }?
tray_first_close-description = Välj vad som ska hända när du stänger fönstret för { -app-name }. Du kan ändra detta senare under Inställningar → Beteende → Stängningsbeteende.
tray_first_close-minimize = Minimera till systemfältet
tray_first_close-quit = Avsluta { -app-name }
tray_first_close-remember = Kom ihåg mitt val
settings-interface-behavior-close_behavior = Stängningsbeteende
settings-interface-behavior-close_behavior-description = Välj vad som ska hända när du klickar på huvudfönstrets stängknapp.
settings-interface-behavior-close_behavior-ask = Fråga varje gång
settings-interface-behavior-close_behavior-minimize = Minimera till systemfältet
settings-interface-behavior-close_behavior-quit = Avsluta direkt
settings-sidebar-about = Om
settings-sidebar-about_updates = Om och uppdateringar
settings-about-description = Projektinformation, appuppdateringar, byggmetadata, ansvarsfriskrivning och licenser.
settings-about-project = Projekt
settings-about-build_time = Byggtid
settings-about-git_sha = Bygg-commit (SHA)
settings-about-disclaimer-title = Ansvarsfriskrivning
settings-about-disclaimer-body = { -app-name } är en tredjepartsversion av SlimeVR Server som har skrivits om, ändrats och getts ut under ett annat namn. Versionen saknar anknytning till SlimeVR och är varken godkänd eller stödd av SlimeVR. SlimeVR ansvarar inte för problem med den här versionen. Rapportera dem till det här projektet. Alla namn och varumärken tillhör sina respektive ägare.
settings-interface-behavior-gamepad_navigation = Navigering med handkontroll
settings-interface-behavior-gamepad_navigation-description = Tillåt anslutna handkontroller att navigera i gränssnittet för { -app-name }.
settings-sidebar-maintenance = Underhåll av tillägg
settings-maintenance-description = Hantera SteamVR-drivrutiner, genvägar på handkontroller och underhållsverktyg.
settings-maintenance-driver-title = SteamVR OpenVR-drivrutin
settings-maintenance-driver-update_failed_title = Registrering av SteamVR OpenVR-drivrutin misslyckades
settings-maintenance-driver-update_running = Stäng SteamVR och välj ”{ firmware_tool-retry }” för att installera rätt version av drivrutinen för { -app-name }.
settings-maintenance-driver-update_missing = SteamVR-konfigurationen hittades inte. Starta SteamVR en gång, stäng det sedan och välj ”{ firmware_tool-retry }” så att { -app-name } kan registrera drivrutinen.
settings-maintenance-driver-update_failed = { -app-name } kunde inte uppdatera SteamVR-drivrutinen.
settings-maintenance-driver-update_ignore = Ignorera
settings-maintenance-driver-update_ignore_hint = Om du inte behöver SteamVR just nu (till exempel om du använder OSC med ett fristående headset) väljer du ”{ settings-maintenance-driver-update_ignore }” för att hoppa över drivrutinsregistreringen. Du kan registrera manuellt senare i { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Hantera den medföljande drivrutinen { -bundled-driver-name } och växla mellan { -bundled-driver-name } och SlimeVR-drivrutinen utan administratörsbehörighet.
settings-maintenance-steamvr-runtime = SteamVR-körtid
settings-maintenance-driver-rust = Medföljande drivrutin ({ -bundled-driver-name })
settings-maintenance-driver-official = SlimeVR-drivrutin
settings-maintenance-driver-conflict = Både { -bundled-driver-name } och SlimeVR-drivrutinen är aktiverade. Byt till en av dem för att undvika dubbla virtuella spårare.
settings-maintenance-driver-actions = Drivrutinsåtgärder
settings-maintenance-driver-actions-description = Ändringar träder i kraft efter omstart av SteamVR om det körs just nu.
settings-maintenance-driver-register = Registrera och aktivera
settings-maintenance-driver-unregister = Avregistrera
settings-maintenance-driver-registered = Registrerad
settings-maintenance-driver-version_bundled = Medföljande v{ $version }
settings-maintenance-driver-version_mismatch = Registrerad v{ $registered } · Medföljande v{ $bundled }
settings-maintenance-driver-register_only = Registrera
settings-maintenance-driver-flatpak = Drivrutinen registreras vid start för både Steam installerat direkt och Steam via Flatpak. Avregistrera för att stoppa automatisk registrering. Registrera igen för att slå på den igen.
settings-maintenance-driver-possible_conflict = Både { -bundled-driver-name } och SlimeVR-drivrutinen är registrerade. Aktivera bara en av dem i SteamVR för att undvika dubbla spårare.
settings-maintenance-driver-switch_rust = Använd { -bundled-driver-name }
settings-maintenance-driver-switch_official = Byt till SlimeVR
settings-maintenance-state-running = Körs
settings-maintenance-state-not_running = Körs inte
settings-maintenance-state-enabled = Aktiverad
settings-maintenance-state-disabled = Inaktiverad
settings-maintenance-state-blocked = Blockerad
settings-maintenance-state-not_installed = Inte installerad
settings-maintenance-bindings-title = Genvägar på SteamVR-handkontroller
settings-maintenance-bindings-status = Genvägstjänst
settings-maintenance-bindings-autostart = Aktivera automatiskt när SteamVR startar
settings-maintenance-bindings-autostart-description = Välj { -app-name } under handkontrollbindningar i SteamVR för att tilldela knappar för återställning, monteringskalibrering och paus av spårning.
settings-maintenance-bindings-actions = Avancerad diagnostik
settings-maintenance-bindings-start = Starta
settings-maintenance-bindings-stop = Stoppa
settings-maintenance-bindings-restart = Starta om
settings-maintenance-bindings-disable = Inaktivera
settings-maintenance-bindings-state-running = Körs
settings-maintenance-bindings-state-waiting_for_steamvr = Väntar på SteamVR
settings-maintenance-bindings-state-stopped = Stoppad
settings-maintenance-bindings-state-disabled = Inaktiverad
settings-maintenance-bindings-state-failed = Misslyckades
settings-maintenance-bindings-retry-paused = De automatiska försöken har stoppats. Starta om genvägstjänsten eller SteamVR för att försöka igen.
settings-maintenance-bindings-unresponsive = OpenVR svarar inte. Starta om { -app-name } om problemet kvarstår.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR körs inte. Genvägarna aktiveras automatiskt när SteamVR startar.
settings-maintenance-bindings-feedback-steamvr_required = Starta SteamVR först för att aktivera genvägarna manuellt.
settings-maintenance-tools-title = Verktyg för systemunderhåll
settings-maintenance-tools-description = Undantag i Windows-brandväggen och ESP USB-till-seriell-drivrutiner kräver administratörsbehörighet och körs i ett separat synligt konsolfönster för att undvika tyst behörighetshöjning och falsklarm från antivirusprogram.
settings-maintenance-tools-external = Externa verktyg
settings-maintenance-tools-external-description = Öppna den medföljande interaktiva verktygskonsolen eller öppna programmappen.
settings-maintenance-tools-open_script = Öppna verktygskonsolen
settings-maintenance-tools-open_app_dir = Öppna programmappen
settings-maintenance-backup-title = Säkerhetskopiering och återställning
settings-maintenance-backup-mobile_title = Säkerhetskopia av konfiguration
settings-maintenance-backup-description = Exportera dina profiler, trackertilldelningar och appinställningar till ett flyttbart .zip-arkiv eller återställ en tidigare säkerhetskopia.
settings-maintenance-backup-mobile_description = Återställ dina profiler, trackertilldelningar och appinställningar från en flyttbar .zip-säkerhetskopia skapad på datorn.
settings-maintenance-backup-include_media = Inkludera VRM-modeller och egna ljud
settings-maintenance-backup-include_media-description = Lägg till sparade VRM-avatarer och egna ljudfiler i säkerhetskopieringsarkivet (ökar filstorleken).
settings-maintenance-backup-actions = Konfigurationsarkiv
settings-maintenance-backup-actions-description = När du återställer en säkerhetskopia sparas först en säkerhetskopia av dina nuvarande inställningar automatiskt.
settings-maintenance-backup-export = Exportera säkerhetskopia (.zip)
settings-maintenance-backup-import = Importera säkerhetskopia (.zip)
settings-maintenance-backup-save_title = Exportera konfigurationssäkerhetskopia
settings-maintenance-backup-open_title = Importera konfigurationssäkerhetskopia
settings-maintenance-backup-filter = Konfigurationssäkerhetskopia (.zip)
settings-maintenance-backup-too_large = Den valda säkerhetskopian överskrider gränsen på { $maxMb } MB.
settings-maintenance-backup-exported = Exporterade { $files } fil(er) till { $path }.
settings-maintenance-backup-exported_count = Exporterade konfigurationssäkerhetskopia ({ $files } fil(er)).
settings-maintenance-backup-import-confirm_title = Återställ konfigurationssäkerhetskopia?
settings-maintenance-backup-import-confirm_body = Denna säkerhetskopia skapades { $date } ({ -app-name } { $version }) och innehåller { $files } fil(er) ({ $media } mediefil(er)). Nuvarande inställningar säkerhetskopieras automatiskt före återställning.
settings-maintenance-backup-import-confirm_action = Återställ säkerhetskopia
settings-maintenance-backup-import-cancel = Avbryt
settings-maintenance-backup-imported = Återställde { $files } fil(er) från säkerhetskopian. En säkerhetskopia av dina tidigare inställningar sparades automatiskt.
settings-maintenance-backup-imported_partial = Återställde { $files } fil(er) från säkerhetskopian, men vissa poster i appens lokala lagring kunde inte återställas: { $error }. En säkerhetskopia av dina tidigare inställningar sparades automatiskt.
settings-maintenance-unregister_all-title = Avregistrera alla systemintegrationer
settings-maintenance-unregister_all-description = Förbered den här installationen för borttagning genom att avregistrera SteamVR-drivrutinen, inaktivera automatisk start med SteamVR, stänga av start vid inloggning och rensa Flatpak-värdbryggfiler när det är säkert. Din kalibrering, dina profiler och användardata tas aldrig bort.
settings-maintenance-unregister_all-description_login_only = Förbered den här installationen för borttagning genom att stänga av start vid inloggning. Din kalibrering, dina profiler och användardata tas aldrig bort.
settings-maintenance-unregister_all-field = Rensning före avinstallation
settings-maintenance-unregister_all-field-description = Tar bort OS- och SteamVR-registreringar medan alla personliga data och profiler förblir intakta.
settings-maintenance-unregister_all-action = Avregistrera alla integrationer
settings-maintenance-unregister_all-confirm_title = Avregistrera alla systemintegrationer?
settings-maintenance-unregister_all-confirm_body = Detta avregistrerar SteamVR OpenVR-drivrutinen, inaktiverar Starta med SteamVR, stänger av Starta när jag loggar in och tar bort Flatpak-värdbryggmappar när SteamVR är stängt. Dina användarprofiler, kalibreringar och personliga data förblir orörda.
settings-maintenance-unregister_all-confirm_body_login_only = Detta stänger av Starta när jag loggar in. Dina användarprofiler, kalibreringar och personliga data förblir orörda.
settings-maintenance-unregister_all-confirm_action = Avregistrera alla
settings-maintenance-unregister_all-success = Alla systemintegrationer har avregistrerats. Dina profiler, kalibreringar och personliga data har inte ändrats.
settings-maintenance-unregister_all-partial = Vissa systemintegrationer kunde inte avregistreras: { $details }. Övriga steg slutfördes och dina personliga data har inte ändrats.
settings-maintenance-unregister_all-failed = Kunde inte avregistrera systemintegrationer: { $details }. Dina profiler, kalibreringar och personliga data har inte ändrats.
settings-maintenance-unregister_all-step-driver = SteamVR-drivrutin
settings-maintenance-unregister_all-step-steamvr_autolaunch = Starta med SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Starta när jag loggar in
settings-shortcuts-registration_failed = Ett eller flera globala kortkommandon kunde inte registreras av systemet.
settings-interface-behavior-start_with_steamvr = Starta med SteamVR
settings-interface-behavior-start_with_steamvr-description = Registrera { -app-name } som en SteamVR-överläggsapp vid start så att den startas automatiskt när SteamVR startar.
settings-interface-behavior-close_with_steamvr = Stäng med SteamVR
settings-interface-behavior-close_with_steamvr-description = Avsluta { -app-name } automatiskt när SteamVR stängs under en session.
settings-interface-behavior-steamvr_overlay = Överlagringsapp för SteamVR
settings-interface-behavior-steamvr_overlay-description = SteamVR-panelen visar { -app-name }-fönstret från skrivbordet.
settings-interface-behavior-steamvr_tracker_alerts = Varningar när trackrar tappar anslutningen
settings-interface-behavior-steamvr_tracker_alerts-description = Visa en varning i VR när en tracker tappar anslutningen eller ansluts igen.
settings-interface-behavior-steamvr_hid_tracker_alerts = Ta med HID-trackrar
settings-interface-behavior-steamvr_low_battery_alerts = Varningar för låg batterinivå i trackrar
settings-interface-behavior-steamvr_calibration_guide = Kalibreringsguide i VR
settings-interface-behavior-steamvr_calibration_guide-description = Visa kalibreringsinstruktioner i headsetet. Du kan starta kalibreringen från skrivbordet även när överlagringsappen är avstängd.

## Windows installer
installer-group-steamvr = SteamVR-integration:
installer-group-system = Systemalternativ (brandvägg och ESP kräver administratörsbehörighet):
installer-task-steamvr_keep = Behåll befintlig SteamVR-drivrutin oförändrad (säkert medan VR körs)
installer-task-steamvr_install = Installera / uppdatera och aktivera drivrutinen { -bundled-driver-name } (inaktiverar SlimeVR-drivrutinen om den finns)
installer-task-firewall = Lägg till / uppdatera undantag i Windows-brandväggen
installer-task-esp = Installera USB-drivrutiner för ESP (endast för Wi-Fi-trackers, behövs inte med mottagare)
installer-uninstall-title = Avinstallera { -app-name }
installer-uninstall-desc = Välj vilka ytterligare objekt som ska tas bort när { -app-name } avinstalleras. Dina inställningar och kalibreringsdata behålls som standard.
installer-uninstall-purge-label = Ta bort alla personliga inställningar och appdata
installer-uninstall-purge-hint = Tar bort kalibreringsprofiler, kroppsproportioner, VRM-modeller, installerade tillägg och lokala data i:
installer-uninstall-firewall-label = Ta bort Windows-brandväggsregler för { -app-name }
installer-uninstall-firewall-hint = Kräver administratörsbekräftelse. Att neka frågan avbryter inte avinstallationen.
installer-uninstall-continue = Avinstallera
installer-uninstall-purge-confirm = Är du säker på att du vill ta bort alla inställningar, kalibreringsprofiler, kroppsproportioner, VRM-modeller och tillägg för { -app-name } permanent? Detta kan inte ångras.

## Upstream parity & quality additions
settings-serial-clear_pairing = Rensa parning
settings-serial-clear_pairing-confirm = Rensa parning på { $tracker }?
settings-serial-clear_pairing-loss = Parade spårarbindningar som sparats på den här enheten kommer att raderas.
home-sort-label = Sortera spårare
home-sort-default = Standard (per enhet)
home-sort-body_part = Kroppsdel
home-sort-asc = Stigande
home-sort-desc = Fallande
tracker-warmup-label = Termisk stabilitet
tracker-warmup-startup_hold-short = Håll stilla ({ $secs }s)
tracker-warmup-startup_hold-detail = Håll spåraren stilla i { $secs } sekunder till så att gyroskopets bias hinner stabiliseras efter start.
tracker-warmup-cold_start-short = Kallstart
tracker-warmup-cold_start-detail = Kallstart upptäckt. Stäng av spåraren, låt den värmas upp till rumstemperatur och slå på den igen.
tracker-warmup-warming_up-short = Värmer upp ({ $mins }m)
tracker-warmup-warming_up-detail = Temperaturstabilitet är ännu inte bekräftad (körd i { $mins } min). Endast informativ; kalibreringen väntar inte på detta.
tracker-warmup-stable-short = Temperatur stabil
tracker-warmup-stable-detail = IMU-temperaturen har stabiliserats (ändring < 0,5 °C). Endast informativ.
settings-osc-vmc-avatar-add = Lägg till VRM
settings-osc-vmc-avatar-remove = Ta bort { $name }
settings-interface-appearance-date_format = Datumformat
settings-interface-appearance-date_format-description = Styr hur datum visas i loggar, Om-information och byggdatum för fast programvara.
settings-interface-appearance-date_format-auto = Automatiskt ({ $sample })
settings-interface-sounds-custom_title = Anpassade återkopplingsljud
settings-interface-sounds-custom_description = Välj anpassade ljudfiler (WAV, OGG, FLAC eller MP3) för enskilda ljudsignaler.
settings-interface-sounds-default = Inbyggd standard
settings-interface-sounds-choose = Välj
settings-interface-sounds-preview = Förhandslyssna
settings-interface-sounds-reset = Återställ
settings-interface-sounds-slot-full_reset = Fullständig återställning
settings-interface-sounds-slot-yaw_reset = Återställning av gir
settings-interface-sounds-slot-mounting_reset = Återställning av montering
settings-interface-sounds-slot-countdown = Nedräkningston
settings-interface-sounds-slot-tracking_pause = Pausa spårning
settings-interface-sounds-slot-tracking_play = Återuppta spårning
settings-interface-sounds-slot-mew = Återställningssignal
tracker-status-fallback = Reserv
tracker-detail-drift_rate = Yaw-drifttakt
tracker-detail-mounting_axis_offset = Monteringsaxelavvikelse
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Behåll bål- och benrutter vid frånkoppling
settings-routing-fallback-description = Håller SteamVR- och VRChat OSC-utdata aktiva för bål- och benkedjor så länge aktiva syskontrackers finns kvar; inaktiveras automatiskt för armar och armbågar så spelets IK tar över.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Hastighetsanpassad utjämning
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Minskar utjämningsfördröjning vid snabba rörelser och bevarar jämn filtrering vid långsam rörelse eller stillhet.
settings-continuous_calibration-pause_not_upright-label = Pausa centrering utanför stående/sittande
settings-continuous_calibration-pause_not_upright-description = Behåller vilolåset aktivt, men pausar rörlig yaw-centrering vid knästående eller liggande.
settings-sidebar-diagnostics = Anslutningsdiagnostik
settings-diagnostics-description = Aktuell anslutningsstatus, telemetrihastighet, paketförlust, yaw-drift samt frånkopplings- och fryshändelser för sessionen.
settings-diagnostics-summary-title = Sessionsöversikt
settings-diagnostics-uptime = Sessionens drifttid
settings-diagnostics-active = Aktiva trackers
settings-diagnostics-fallback = Reserv aktiv
settings-diagnostics-drops = Avbrott & problem
settings-diagnostics-trackers-title = Anslutningsstatus för trackers
settings-diagnostics-trackers-empty = Inga trackers har upptäckts i denna session ännu.
settings-diagnostics-unavailable = Anslutningsdiagnostik är inte tillgänglig från den aktuella värden.
settings-diagnostics-frozen = Frusen
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Förlust { $value }
settings-diagnostics-tracker-drops = { $count } avbrott
settings-diagnostics-events-title = Anslutningshändelser i sessionen
settings-diagnostics-events-count = Visar { $count } senaste händelser
settings-diagnostics-events-empty = Inga frånkopplingar, timeouts eller frysningar har registrerats i denna session.
settings-diagnostics-clear_events = Rensa händelser
settings-diagnostics-reason-disconnected = Frånkopplad
settings-diagnostics-reason-timed_out = Timeout
settings-diagnostics-reason-error = Fel
settings-diagnostics-reason-occluded = Skymd
settings-diagnostics-reason-frozen = Rotation frusen
settings-diagnostics-reason-reconnected = Återansluten
settings-about-licenses-title = Öppen källkodslicenser
settings-about-licenses-description = Visa licensvillkor för detta projekt, meddelanden från uppströms SlimeVR-Server, medföljande typsnitt och OpenVR SDK.
settings-about-licenses-show = Visa licenser
settings-about-licenses-group-project = Detta projekt
settings-about-licenses-group-upstream = Uppströms och tredje part
settings-about-licenses-copy = Kopiera
settings-about-licenses-copied = Kopierad
settings-about-licenses-close = Stäng
settings-interface-appearance-fallback_font = Anpassade reservtypsnitt
settings-interface-appearance-fallback_font-description = Kommaseparerade typsnittsfamiljer som läggs till efter huvudtypsnittet för saknade tecken. Lämna tomt för standard.
settings-interface-appearance-fallback_font-placeholder = t.ex. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Linux USB / HID udev-regler hittades inte
linux_udev-banner-description = SlimeNRF-mottagare och USB-trackers kanske inte kan öppnas utan udev-behörigheter i /etc/udev/rules.d.
linux_udev-banner-show_steps = Installationskommando
linux_udev-banner-hide_steps = Dölj kommando
linux_udev-banner-dismiss = Stäng
settings-section-prev = Föregående inställningsavsnitt
settings-section-next = Nästa inställningsavsnitt
settings-pull_next-hint = Dra uppåt för att byta till { $section }
settings-pull_next-release = Släpp för att byta till { $section }
settings-pull_prev-hint = Dra nedåt för att byta till { $section }
settings-scroll_prev-hint = Fortsätt rulla uppåt för att byta till { $section }
settings-scroll_next-hint = Fortsätt rulla nedåt för att byta till { $section }
android-notification-connected = { $count } spårare anslutna
android-notification-idle = Inga spårare anslutna · körs i bakgrunden
android-notification-exit = Avsluta
android-notification-permission-title = Behörighet för bakgrundsaviseringar
android-notification-permission-desc = Tillåt aviseringar så att Android visar antal anslutna spårare och en Avsluta-knapp medan { -app-name } körs i bakgrunden.
android-notification-permission-status-granted = Tillåten
android-notification-permission-status-default = Inte tillåten
android-notification-permission-status-denied = Blockerad
android-notification-permission-request = Tillåt aviseringar
android-notification-permission-open_settings = Öppna appinställningar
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
settings-continuous_calibration-bypass-label = Pausa korrigeringar
settings-continuous_calibration-bypass-description = Pausar tillämpningen av inlärda korrigeringar utan att radera eller ändra sparade kalibreringsvärden, så att du kan jämföra med den okorrigerade posen.
settings-continuous_calibration-status-badge-bypassed = Pausad
settings-continuous_calibration-status-text-bypassed = Korrigeringarna är tillfälligt pausade. Sparade kalibreringsvärden förblir oförändrade.
settings-continuous_calibration-tracker-bypassed = Pausad
tracker-continuous_calibration-bypassed = Kontinuerlig kalibrering pausad
home-continuous_calibration_bypassed_banner = Kontinuerlig kalibrering är pausad. Klicka för att hantera
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Offset för spel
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
game-offsets-description = När detta är på syns ändringarna direkt i spelet. Avbryt eller lämna sidan för att återställa sparade värden.
game-offsets-enabled = Använd offsetvärden i spelet
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Redigera offset för spel
game-offsets-hip = Höft
game-offsets-chest = Bröst
game-offsets-knee = Knän
game-offsets-elbow = Armbågar
game-offsets-foot = Fötter
game-offsets-link = Koppla ihop båda sidor
game-offsets-up = Upp / ned
game-offsets-forward = Framåt / bakåt
game-offsets-knee-hint = Ett positivt höjdvärde flyttar punkten mot höften. Båda axlarna vrids med låret.
game-offsets-elbow-hint = Ett positivt höjdvärde flyttar punkten mot axeln. Båda axlarna vrids med överarmen.
game-offsets-foot-hint = Börja vid fotsegmentets ände. Positiva värden flyttar punkten uppåt eller mot tårna.
game-offsets-torso-hint = Positiva värden flyttar punkten uppåt eller framåt i förhållande till bålen.
game-offsets-reset = Återställ punkten
game-offsets-reset-pair = Återställ båda sidor
game-offsets-apply = Spara offsetvärden
game-offsets-original = Original
game-offsets-draft = Förhandsvisning
game-offsets-live = Live
game-offsets-front = Framifrån
game-offsets-side = Från sidan
game-offsets-lift = Lyft knä
game-offsets-example = Exempelställning
game-offsets-detail = Närbild
game-offsets-unrouted = Punkten skickas inte till något spel
game-offsets-invalid = Ange ett värde mellan −{ $cm } och +{ $cm } cm.
game-offsets-failed = Det gick inte att tillämpa offsetvärdena. Försök igen.
game-offsets-unavailable = Anslut till spårningsservern för att redigera offsetvärden.
game-offsets-saved = Offsetvärdena har sparats. Aktivera dem för att använda dem i spelet.
game-offsets-recalibrate = Positionen har ändrats. Kalibrera helkroppsspårningen på nytt i spelet.
game-offsets-dirty = Osparade ändringar
game-offsets-pick = Välj en punkt på skelettet eller använd knapparna ovan.
game-offsets-proportions-enabled = Kroppsproportioner i spelet
game-offsets-points-enabled = Offset för fästpunkter
game-offsets-chain = Skelett i spelet
game-offsets-arm = Armens proportioner
game-offsets-arm-length = Total armlängd
game-offsets-elbow-shift = Armbågens position
game-offsets-arm-hint = För läget Height i VRChat. Positiva värden förkortar överarmen och förlänger underarmen lika mycket. Handleden ligger kvar på samma plats.
game-offsets-arm-saved = Sparat värde: { $percent } %
game-offsets-arm-reset = Återställ armens proportioner
game-offsets-leg = Benets proportioner
game-offsets-knee-shift = Knähöjd
game-offsets-hip-anchor = Referenspunkt för höften
game-offsets-hip-anchor-desc = 0 % Mitt mellan höftlederna, 50 % Bäcken, 100 % Ländrygg. Över 50 % följer spåraren delvis ländryggens rotation.
game-offsets-hip-anchor-legs = Mitt mellan höftlederna
game-offsets-hip-anchor-pelvis = Bäcken
game-offsets-hip-anchor-waist = Ländrygg
game-offsets-hip-anchor-custom = Anpassad
game-offsets-hip-position = Höftens referensläge
game-offsets-chest-anchor = Referenspunkt för bröstet
game-offsets-chest-anchor-desc = Välj bröstspårarens läge. Sedan kan du justera rotationen separat.
game-offsets-chest-anchor-upper = Övre delen
game-offsets-chest-anchor-center = Mitt på bröstet
game-offsets-chest-anchor-lower = Nedre delen
game-offsets-chest-rotation = Vikt för nedre bröstets rotation
game-offsets-chest-rotation-desc = Vid 0 % följer spåraren rotationen i bröstkorgens övre del, vid 100 % i den nedre.
game-offsets-ankle-mode = Förskjutning av fotleden
game-offsets-ankle-mode-desc = Förskjutningen följer normalt underbenet. Om du bara flyttar fotspåraren följer förskjutningen foten utan att ändra knäets läge eller benlängden.
game-offsets-ankle-mode-skeleton = Justera skelettet i spelet
game-offsets-ankle-mode-tracker = Flytta bara fotspåraren
game-offsets-ankle-height = Fotledshöjd
game-offsets-ankle-shift = Fotled framåt / bakåt
game-offsets-leg-length = Total benlängd
game-offsets-leg-hint = Överkroppen kompenserar för benlängden så att ögonhöjden i stående ställning förblir oförändrad. Lägre knähöjd (−) passar avatarer med längre lår och kortare underben (högre + tvärtom), och flyttar knät när foten står i golvet samt både knä och fri fot vid böjning eller lyft. Positiva värden flyttar fotleden uppåt eller framåt.
game-offsets-torso = Bålens proportioner
game-offsets-torso-length = Överkroppslängd
game-offsets-chest-shift = Bröstkorgens längd
game-offsets-shoulder-width = Axelbredd
game-offsets-hip-width = Höftbredd
game-offsets-chest-shift-hint = Överkroppslängd skalar överkroppen oberoende av benlängden och flyttar höft, knän och fotleder tillsammans utan att tvinga knäna att böjas. Positiva värden för bröstkorgslängd förlänger bröstkorgen och förkortar midjan lika mycket.
game-offsets-torso-reset = Återställ bålens proportioner
game-offsets-general = Allmänna proportioner
game-offsets-avatar = Den här avatarens proportioner
game-offsets-avatar-save = Spara för den här avataren
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Ingen avatar har känts igen. Allmänna proportioner används.
game-offsets-clear-avatar = Nollställ avatarigenkänningen
game-offsets-clear-hint = Du behåller dina sparade profiler och { -app-name } registrerar fortfarande när du byter avatar.
game-offsets-discarded = Avataren eller profilen har ändrats. Osparade ändringar har tagits bort.
game-offsets-edit-general = Redigera allmänna proportioner
game-offsets-override-kept = Den här avataren använder fortfarande sina egna proportioner efter att du har sparat ändringarna.
game-offsets-profiles = Sparade avatarprofiler
game-offsets-empty-profiles = Inga sparade avatarprofiler.
game-offsets-copy = Kopiera proportioner till utkastet
game-offsets-save-all = Spara ändringar för avataren och gemensamma ändringar
game-offsets-shared-dirty = Osparade ändringar för alla avatarer
game-offsets-modes = Senast sparat i VRChat
game-offsets-reread = Läs in igen
game-offsets-modes-hint = Height skalar avataren efter din kroppslängd. Endast Lock Both använder både bröstkorgens position och rotation.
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
game-offsets-shared = Alla avatarer delar lagerreglagen och fotspårarnas lägen. Som standard delar de även fästpunkternas offsetvärden.
game-offsets-avatar-points = Egna fästpunkter för den här avataren
game-offsets-avatar-points-desc = Spara offsetvärden bara för den här avataren. Stäng av för att återgå till gemensamma värden.
game-offsets-leg-reset = Återställ benets proportioner
game-offsets-leg-adjusted = { $side } knä har justerats
game-offsets-leg-fallback = { $side } knä kan inte placeras. Knäets ursprungliga position används.
game-offsets-bend = Böjda armar
game-offsets-reach = Utsträckta armar
game-offsets-arm-missing = { $side } handled spåras inte. Armbågens ursprungliga position används.
game-offsets-arm-ambiguous = { $side } armbåge har oklar riktning. Armbågens ursprungliga position används.
game-offsets-arm-gap = { $side } handled är { $cm } cm utanför armens räckvidd i spelet. Armbågen har justerats till sitt ytterläge.
game-offsets-arm-adjusted = { $side } armbåge har justerats
body-check-title = Kontrollera skelettet i VR
body-check-stop = Avsluta VR-kontrollen
body-check-joint = Ledmätningar
body-check-mount = Sensorns position
body-check-controller = Handkontroll för mätning
body-check-knee = { $side } knä
body-check-ankle = { $side } fotled
body-check-elbow = { $side } armbåge
body-check-wrist = { $side } handled
body-check-hip = { $side } höft
body-check-tip = Kontaktpunkt (cm)
body-check-axes = Från handkontrollens origo: +X åt höger, +Y uppåt, +Z bakåt. Placera den vita punkten på kontaktpunkten.
body-check-how = Stäng kontrollpanelen. Placera den vita punkten på leden eller sensorn och tryck in avtryckaren på den handkontrollen. Öppna kontrollpanelen igen för att se mätvärdet.
body-check-colors = Turkosa linjer visar ditt skelett. Bärnstensfärgade punkter visar sensorernas beräknade positioner och gröna punkter visar uppmätta positioner.
body-check-live = Realtid
body-check-mark = Senaste mätning
body-check-values = Mätpunkt { $probe } cm · Mål { $target } cm · Skillnad { $delta } cm
body-check-save = Spara sensorns position
body-check-clear = Använd beräknad position
body-check-saved = Uppmätt position används
body-check-unavailable = Använd paketet för Windows eller Linux med SteamVR-drivrutinen aktiverad.
body-check-waiting = Väntar på SteamVR-överlägget. Starta SteamVR och anslut drivrutinen.
body-check-head = Väntar på att headsetet ska spåras. Återuppta spårningen och kontrollera SteamVR-drivrutinen.
body-check-hand = Flytta in den valda handkontrollen i synfältet.
body-check-tracker = Anslut en sensor, tilldela den till den här kroppsdelen och slutför återställningen.
body-check-busy = Slutför kalibreringen för att fortsätta VR-kontrollen.
body-check-error = Mätningen misslyckades. Kontrollera den valda sensorn och försök igen.
body-check-physical = Fysiskt skelett (cyan)
body-check-game = Skelett i spelet (rosa streckade linjer)
body-check-bindings = Fästpunkter (gula kvadrater)
body-check-length-help = Använd samma handkontroll och kontaktpunkt. Markera båda ändarna av låret, underbenet, överarmen eller underarmen på samma sida av kroppen. Mät bredden genom att markera båda axlarna eller båda höftlederna. Mät bålens längd genom att markera överkanten av övre bröstkorgen och underkanten av bäckenet (Höft).
body-check-repeat-help = Mät varje punkt minst 3 gånger för att se om mätvärdena stämmer överens. De senaste 5 mätvärdena för varje punkt används. Mätningarna utgår alltid från det fysiska skelettet.
body-check-single = Ett mätvärde
body-check-repeat = Upprepad
body-check-stable = Stabil
body-check-unstable = Ojämn
body-check-stats = Färst mätvärden per punkt: { $count } · Största variationsbredd: { $spread }
body-check-difference = Skillnad mellan sidorna: { $delta }
body-check-preview = Förhandsvisa proportioner i VR
body-check-preview-help = Det föreslagna skelettet visas i rosa ovanpå ditt nuvarande skelett i cyan. Stäng av förhandsvisningen för att återställa skelettet i spelet och inställningarna för fästpunkterna.
body-check-marked = Markerat: { $joints }
body-check-remeasure = Kontrollera markeringarna vid båda lederna och mät igen.
body-check-reset = Rensa markeringar
body-check-confirm = Tillämpa de föreslagna ändringarna. Arm- och benlängderna gäller för båda sidorna.
body-check-apply = Tillämpa proportionerna
body-check-applied = Kroppsproportionerna har uppdaterats.
body-check-active = VR-kontroll aktiv
body-check-panel-tab = VR-kontroll
body-check-preview-tab = 3D-förhandsvisning
body-check-open-panel = Visa panel
body-check-hide-panel = Dölj panel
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
settings-about-build_number = Bygge
settings-about-updates-title = Appuppdateringar
settings-about-updates-description = Sök efter nya { -app-name }-versioner utan att avbryta spårningen.
settings-about-source = Källkod för { -app-name }
settings-about-releases = Appversioner
settings-about-firmware = Firmware för SlimeNRF
settings-about-tracker_source = Spårarens källkod
settings-about-receiver_source = Mottagarens källkod
settings-about-firmware_releases = Firmwareversioner
settings-about-link_failed = Det gick inte att öppna länken. Kopiera adressen i stället.
settings-about-updates-running = Aktiv version: { $version }
settings-about-updates-channel = Kanal du prenumererar på
settings-about-updates-channel-stable = Stabil
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Byt till { $version }
settings-about-updates-keep = Behåll nuvarande version
settings-about-updates-switch_install = Byt och starta om
settings-about-updates-switch_hint = Du fortsätter att prenumerera på { $channel } oavsett vad du väljer.
settings-about-updates-switch_backup = Äldre versioner kanske inte kan läsa inställningarna. Före bytet säkerhetskopierar { -app-name } inställningar och profiler till channel-backups/.
settings-about-updates-channel-deferred = Kanalbytet träder i kraft när den pågående uppdateringen är klar.
settings-about-updates-auto_check = Sök efter uppdateringar vid start
settings-about-updates-auto_check-description = Sök efter uppdateringar vid start och meddela när en ny version är redo.
settings-about-updates-distribution = Installationstyp
settings-about-updates-distribution-windows_installed = Windows-installationsprogram
settings-about-updates-distribution-standalone = Portabelt arkiv
settings-about-updates-distribution-standalone_mixed = Portabel mapp med användarfiler
settings-about-updates-distribution-standalone_readonly = Ej skrivbar portabel plats
settings-about-updates-distribution-managed = Pakethanterare ({ $format })
settings-about-updates-managed-system = System
settings-about-updates-distribution-mobile = Mobilapppaket
settings-about-updates-distribution-development = Utvecklingsbygge
settings-about-updates-distribution-unknown = Manuell installation
settings-about-updates-check = Sök efter uppdateringar
settings-about-updates-checking = Söker efter uppdateringar…
settings-about-updates-status-unavailable = Automatisk uppdateringskontroll är inte aktiverad i det här bygget.
settings-about-updates-status-up_to_date = Du kör den senaste versionen på kanalen { $channel }.
settings-about-updates-status-no_platform = Version { $version } finns på { $channel }, men saknar ännu paket för den här plattformen.
settings-about-updates-status-available = Version { $version } är tillgänglig på kanalen { $channel }.
settings-about-updates-status-downloading = Laddar ned { $version }…
settings-about-updates-status-ready = Version { $version } har verifierats och är redo att installeras.
settings-about-updates-status-installing = Förbereder installation av { $version } och omstart…
settings-about-updates-status-failed = Uppdateringen misslyckades: { $reason }
settings-about-updates-notes_title = Versionsanteckningar
settings-about-updates-notes_empty = Inga versionsanteckningar följde med den här versionen.
settings-about-updates-download = Ladda ned uppdatering
settings-about-updates-cancel = Avbryt nedladdning
settings-about-updates-retry = Försök igen
settings-about-updates-install_restart = Uppdatera och starta om
settings-about-updates-status-unpublished = Du prenumererar på kanalen { $channel }. Inga versioner har publicerats där än.
settings-about-updates-status-older = Du kör version { $current }. I kanalen { $channel } finns version { $version }. Säkerhetskopiera inställningarna först. Äldre versioner kanske inte kan läsa dem.
settings-about-updates-open_download = Öppna versionssidan
settings-about-updates-wait = Vänta på nästa uppdatering
settings-about-updates-switch_download = Hämta för att byta
settings-about-updates-android_older = Android kan blockera installationen. Behåll appen och vänta på en kompatibel version.
settings-about-updates-portable_older = Packa upp arkivet i en ny mapp.
settings-about-updates-manual_mixed = Den här mappen innehåller extra filer ({ $files }) utanför det paketerade arkivet. Ladda ned och packa upp { $version } i en ny mapp så att dina filer inte skrivs över.
settings-about-updates-manual_readonly = Appen kan inte uppdatera på den här platsen. Ladda ned och packa upp { $version } till en skrivbar plats eller uppdatera med administratörsbehörighet.
settings-about-updates-manual_managed = Uppdatera via { $format }.
settings-about-updates-manual_unknown = Automatisk ersättning är inaktiverad för okända mappstrukturer. Ladda ned { $version } och packa upp den i en separat mapp.
settings-about-updates-blocked = Avsluta pågående arbete innan du startar om för att uppdatera: { $reason }
settings-about-updates-blocker-bvh = BVH-inspelning pågår
settings-about-updates-blocker-motion = Rörelseinspelning pågår
settings-about-updates-blocker-calibration = Kalibrering pågår
settings-about-updates-blocker-firmware = Firmware-uppdatering pågår
settings-about-updates-blocker-steamvr = Aktiv SteamVR-session
settings-about-updates-confirm_trackers-title = Starta om för att installera { $version }?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] 1 spårare är ansluten just nu. Uppdateringen pausar spårningen och startar om { -app-name }.
    *[other] { $count } spårare är anslutna just nu. Uppdateringen pausar spårningen och startar om { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = Uppdatera och starta om
settings-about-updates-confirm_trackers-cancel = Fortsätt spåra
settings-about-updates-previous_error-title = Föregående uppdatering slutfördes inte
settings-about-updates-previous_error-dismiss = Stäng
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = { $received } nedladdat
settings-about-updates-package_status = Skal { $shellVersion } (bygge { $shellBuild }) · Paket { $packageVersion } (bygge { $packageBuild })
settings-about-updates-fast_ota_badge = Snabbuppdatering
settings-about-updates-fast_ota_notice = Lätt paketuppdatering. Tillämpas vid en snabb omstart utan installationsprogram.
settings-about-updates-package_next_launch = Klar — tillämpas vid nästa start.
settings-about-updates-package_ready_notice = Den här uppdateringen har hämtats och tillämpas automatiskt vid nästa start.
settings-about-updates-staged_package_notice = Paketet { $version } från { $channel } har redan hämtats och aktiveras vid nästa start.
settings-about-updates-extensions_staged =
    { $count ->
    [one] 1 tilläggsuppdatering är förberedd och tillämpas vid nästa start.
    *[other] { $count } tilläggsuppdateringar är förberedda och tillämpas vid nästa start.
    }
app_update-title = Programuppdatering
app_update-ready-title = Uppdatering redo
app_update-target_version = Målversion { $version }
app_update-download_size = Hämtningsstorlek { $size }
app_update-later = Senare
app_update-downloading-heading = Hämtar uppdatering…
app_update-downloading-continue_running = { -app-name } fortsätter att köras under hämtning och verifiering.
app_update-download_background = Hämta i bakgrunden
app_update-ready-question = Starta om nu för att installera den nya versionen?
app_update-ready-later_hint = Om du väntar sparas den hämtade uppdateringen och kan installeras när som helst.
app_update-ready-not_now = Inte nu
app_update-restart_later = Starta om senare
app_update-ready-restart_now = Starta om och installera
app_update-steamvr_deferred_notice = SteamVR körs. { -app-name } uppdateras och startas om nu; om OpenVR-drivrutinen ändrats slutförs uppdateringen när SteamVR stängs.
topbar-update-available = Uppdatera { $version }
topbar-announcements = Meddelanden
topbar-announcements-unread = Meddelanden ({ $count } olästa)
announcements-title = Meddelanden
announcements-unread_badge = { $count } olästa
announcements-mark_all_read = Markera alla som lästa
announcements-refresh = Uppdatera
announcements-close = Stäng
announcements-unread_section = Olästa ({ $count })
announcements-read_section = Lästa ({ $count })
announcements-collapse = Fäll ihop
announcements-expand = Expandera
announcements-mark_read = Markera som läst
announcements-read_badge = Läst
announcements-new_badge = Ny
announcements-back = Tillbaka
announcements-empty = Inga meddelanden ännu.
announcements-loading = Läser in meddelanden…
announcements-error = Kunde inte uppdatera meddelanden: { $error }
announcements-retry = Försök igen
announcements-category-event = Händelse
announcements-category-notice = Notis
announcements-category-update = Uppdatering
announcements-category-maintenance = Underhåll
announcements-action_error = Kunde inte spara lässtatus: { $error }
settings-sidebar-plugins = Plugins
settings-plugins-panels_description = Inställningspaneler som tillhandahålls av aktiva plugins.
settings-plugins-panel_error = Pluginpanelen kunde inte renderas: { $error }
settings-plugins-panel_retry = Försök igen
settings-plugins-page_unavailable = Den här pluginsidan är inte tillgänglig.
settings-plugins-page_back = Tillbaka till Hem
settings-plugins-enabled = Aktiverad
settings-plugins-runtime-title = Laddade NSH-tillägg
settings-plugins-runtime-empty = Inga NSH-tillägg har laddats i den här sessionen.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Uppdatera
settings-plugins-state-running = Körs
settings-plugins-state-trial = Prov
settings-plugins-state-incompatible = Inkompatibel
settings-plugins-state-failed = Misslyckades
settings-plugins-state-unknown = Okänd
settings-plugins-state-disabled = Inaktiverad
settings-plugins-state-paused = Pausad
settings-plugins-requires-extension = Pausad — kräver att { $id } är aktiverad.
settings-plugins-state-pending = Aktiveras vid nästa start
settings-plugins-runtime-restart_hint = Installation, uppdatering, aktivering, inaktivering eller avinstallation av ett tillägg träder i kraft efter att { -app-name } startats om.
settings-plugins-runtime-restart = Starta om nu
settings-plugins-uninstall = Avinstallera
settings-plugins-uninstall-cancel = Avbryt
settings-plugins-uninstall-confirm = Avinstallera { $id }? Filerna tas bort från den här enheten.
settings-plugins-install-title = Installera tillägg
settings-plugins-install-description = Släpp ett signerat tilläggspaket här eller välj en fil. Ett tillägg kan göra allt som { -app-name } kan, så installera bara paket som signerats av någon du litar på. Det aktiveras direkt efter bekräftelse.
settings-plugins-install-drop_hint = Släpp ett tilläggspaket (.nshpkg) här
settings-plugins-install-choose = Välj paket…
settings-plugins-install-filter = NSH-tilläggspaket (.nshpkg)
settings-plugins-install-confirm = Installera { $name }?
settings-plugins-install-confirm_detail = { $id }, version { $version } (bygge { $build }). Signerat under { $signer }. Aktiveras direkt efter bekräftelse.
settings-plugins-install = Installera
settings-plugins-runtime-dev_restart_hint = Starta om { -app-name } manuellt för att tillämpa tilläggsändringar.
settings-plugins-restart-blocked_update = Vänta tills appuppdateringen är klar innan du startar om.
settings-plugins-state-uninstalling = Tas bort vid omstart
settings-plugins-state-disabling = Inaktiveras vid omstart
settings-plugins-state-updating = Uppdateras vid omstart
settings-plugins-install-too_large = Den valda filen överskrider paketstorleksgränsen på { $maxMb } MiB.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Enhetshantering är för närvarande i beta medan mottagarstyrning, sensorkalibrering och uppdateringar av fast programvara fortfarande finjusteras. Kontrollera enhetsstatus före flashning, återställning eller borttagning av parkoppling.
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
devices-tracker-write-only-settings = Avancerade spårarkommandon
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
devices-cal-accel-guide = Håll spåraren stilla i 18 olika lägen i valfri ordning. Använd till exempel de 6 sidorna och 12 kanterna. Vänta tills varje läge har registrerats innan du byter.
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
devices-fw-reconcile-offline = Mottagaren startar fortfarande om eller är frånkopplad. Vänta en stund och kontrollera igen.
devices-fw-reconcile-same-build = Mottagaren är online med { $version }, vilket motsvarar föregående bygge. Om du installerade om samma firmware är uppdateringen redan klar.
devices-fw-reconcile-same-build-generic = Mottagaren är online med samma firmware-bygge som tidigare. Om du installerade om samma firmware är uppdateringen redan klar.
devices-fw-reconcile-unconfirmed = Aktiveringen kunde fortfarande inte bekräftas. Kontrollera mottagarens firmwareversion nedan eller försök igen.
devices-fw-reconcile-dismiss = Markera som kontrollerad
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
devices-fw-usb-guide = Anslut enheten via USB. För UF2 aktiverar du läget för uppdatering av fast programvara (DFU) och väntar tills enheten visas som en disk.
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
devices-fw-usb-opendfu = För OpenDFU sätter du mottagaren i DFU-läge. Välj rätt .hex-fil för kretskortet och USB-porten.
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
devices-cal-3d-mag-legend = Grönt: täckt · Cyan: aktuell riktning och spår · Grått: återstår
devices-cal-3d-gyro-legend = X: röd · Y: grön · Z: blå. När du börjar vrida spåraren anpassas 3D-axeln efter vridriktningen.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = Anslutna: { $online } · Valda: { $selected }
devices-fw-select-all = Markera alla anslutna
devices-fw-clear-selection = Avmarkera alla
devices-fw-reading = Läser information om fast programvara…
devices-fw-unavailable = Information om fast programvara saknas
devices-fw-offline = I viloläge / frånkopplad
devices-fw-matched-label = Träffar
devices-fw-sleeping =
    { $count ->
    [one] En spårare är i viloläge. Väck den så att den upptäcks automatiskt för trådlös uppdatering.
    *[other] { $count } spårare är i viloläge. Väck dem så att de upptäcks automatiskt för trådlös uppdatering.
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
devices-fw-usb-empty = Anslut en USB-enhet i UF2- eller OpenDFU-läge.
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
devices-tab-active = { $label } · Pågår
devices-dismiss = Stäng
devices-row-more = Fler åtgärder för { $name }
devices-pair-slots = Använda parkopplingsplatser: { $used } / { $max }
devices-channel-invalid-range = Ange ett heltal från { $min } till { $max }.
devices-channel-invalid-excluded = Mottagaren har uteslutit kanal { $channel }.
devices-channel-filled = Kanal { $channel } har fyllts i. Tillämpa kanalvalet för att byta kanal.
devices-channel-clear-warning = Det fasta kanalvalet tas bort. Mottagaren återgår till att välja kanal automatiskt eller använda standardkanalen. Spårarna kan tappa anslutningen en kort stund och sedan ansluta igen.
devices-fw-select-first = Välj minst en enhet till vänster för att ladda ned fast programvara och hitta rätt version för varje enhet.
devices-fw-clear-finished = Ta bort slutförda uppdateringar
devices-fw-active-title = Pågående uppdateringar av fast programvara
devices-fw-group-trackers =
    { $count ->
    [one] { $count } spårare
    *[other] { $count } spårare
    }
devices-cal-batch-select-all = Markera alla
devices-cal-batch-clear = Avmarkera alla
devices-cal-batch-progress = Enhet { $current } av { $total }
devices-cal-manual-section = Manuell justering av känslighetsförskjutningar
devices-cal-mag-disabled-hint = Magnetometern är avstängd. Slå på den innan du kalibrerar.
devices-cal-3d-idle = Inte startad · Starta kalibreringen för att registrera förloppet
devices-cal-3d-recording = Registrerar förloppet
devices-cal-3d-done = Målet för täckning har uppnåtts
devices-cal-phase-identify = Identifierar spåraren…
devices-cal-phase-wait-still = Håll spåraren stilla…
devices-cal-phase-retrim = Finjusterar sensorn på nytt…
devices-cal-phase-collect = Samlar in mätvärden för kalibrering…
devices-cal-phase-wait-pose = Placera spåraren i läge { $pose } av 18 och håll den stilla
devices-cal-phase-capture-pose = Registrerar läge { $pose } av 18…
devices-cal-phase-pose-done = Har registrerat { $count } av 18 lägen
devices-cal-phase-retry = Försöker utföra kalibreringssteget igen…
devices-cal-phase-wait-rotation = Börja rotera spåraren runt den valda axeln
devices-cal-phase-record-rotation = Registrerar rotationen…
devices-cal-phase-fit = Beräknar kalibreringsvärden…
devices-cal-phase-freeze = Låser kalibreringsmodellen…
devices-cal-phase-validate = Kontrollerar kalibreringen…
devices-cal-phase-probation = Kontrollerar stabiliteten…
devices-cal-phase-apply-pending = Tillämpar kalibreringen…
devices-cal-phase-confirm = Bekräftar kalibreringen…
devices-cal-phase-storage = Sparar kalibreringen i flashminnet…
devices-cal-phase-coverage = Mäter täckningen av magnetfältet…
devices-dev-hid-paused = Pausad
devices-dev-hid-clear = Rensa listan
devices-dev-hid-reset-filters = Återställ filter
devices-dev-hid-cat-pose = Läge
devices-dev-hid-cat-info = Info
devices-dev-hid-cat-status = Status
devices-dev-hid-cat-registration = Registrering
devices-dev-hid-cat-command = Kommando
devices-dev-hid-cat-commandAck = Kommandobekräftelse (ACK)
devices-dev-hid-cat-trackerEvent = Spårarhändelse
devices-dev-hid-cat-firmwareInfo = Information om fast programvara
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Konsol
devices-dev-hid-cat-other = Övrigt
devices-dev-raw-recording = Samlar in data
devices-dev-raw-copy-path = Kopiera sökväg
devices-dev-raw-slot-paired = Plats nr { $slot } · { $name }
devices-dev-vqf-unsaved = Ändringarna har inte tillämpats
devices-dev-vqf-discard = Förkasta ändringar
devices-dev-vqf-yaml-dirty-hint = Tillämpa eller förkasta ändringarna innan du importerar eller exporterar YAML.
devices-dev-vqf-legend-lines = Linjer:
devices-dev-vqf-legend-bands = Områden:
devices-pair-full = Alla { $max } platser används. Ta bort parkopplingen för en tracker för att frigöra en plats.
devices-pair-identify-hint = Stoppa parkopplingen för att identifiera de nya trackerna.
devices-channel-use-current = Visa rapporterad kanal
devices-cal-retry = Försök igen
devices-cal-mag-unconfirmed = Trackern bekräftade inte ändringen av magnetometern. Kontrollera reglaget och försök igen.
devices-fw-receiver-selected = Mottagare vald
devices-dev-raw-slot-offline = Plats #{ $slot } · { $name } (offline)
devices-dev-raw-disconnected = { $serial } frånkopplad
devices-dev-raw-manual-slot = Manuell plats
devices-dev-vqf-replace = Om du laddar en annan inspelning kastas dina oanvända VQF-inställningar.
devices-dev-vqf-discard-load = Kasta och ladda
devices-fw-cancel-batch = Avbryt grupp
devices-pair-target-reached = Målet är nått. Välj ”Stoppa parkoppling” för att avsluta.
devices-wifi-forget-warning = Om du glömmer den här Wi-Fi-enheten tas alla dess sensorer bort och deras sparade kroppstilldelningar, monteringsriktningar och namn raderas.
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

settings-plugins-device_action-unknown_actor = Ett tillägg
settings-plugins-device_action-confirm_title = Tillåt "{ $action }"?
settings-plugins-device_action-confirm_description = { $actor } vill köra "{ $action }" på { $target }.
settings-plugins-device_action-confirm_allow = Tillåt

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
