# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Laster...
websocket-connection_lost = Mistet server-tilkobling. Vennligst vent mens koblingen gjenopprettes...
websocket-connection_lost-desc = Det ser ut som at { -app-name } serveren har krasjet. Sjekk loggene og restart programmet.
startup-port-in-use = Porten for sporere er i bruk
startup-port-busy = Avslutt appen som bruker denne porten, og prøv igjen.
startup-slimevr-running = SlimeVR Server bruker denne porten. Hvis du avslutter programmet, avbrytes sporingen i SlimeVR.
startup-close-slimevr = Avslutt SlimeVR Server og prøv igjen
startup-closing-slimevr = Avslutter SlimeVR Server…
startup-close-slimevr-failed = Kunne ikke avslutte SlimeVR Server. Avslutt programmet manuelt og prøv igjen.
websocket-timedout = Klarte ikke å koble til serveren.
websocket-timedout-desc = Det ser ut som at { -app-name } serveren har krasjet eller har brukt for lang til på å koble til. Sjekk loggene og restart programmet.
websocket-report-question = Hjelp oss med å fikse dette ved å sende en feilrapport.
websocket-report-send = Send rapport
websocket-report-sent = Rapport sendt. Takk!
websocket-error-close = Avslutt { -app-name }
websocket-error-logs = Åpne loggmappen

## Update notification
version_update-title = Ny versjon tilgjengelig: { $version }
version_update-description = Å klikke "{ version_update-update }" laster ned { -app-name } installatøren for deg.
version_update-update = Oppdater
version_update-close = Lukk

## Tips
tips-find_tracker = Usikker på hvilken tracker som er hvilken? Rist en av dem! Den ristede trackeren vil bli fremhevet.
tips-do_not_move_heels = Sørg for at dine heler ikke beveger under opptaket!
tips-file_select = Dra og slipp filene for å enten bruke eller <u>gå igjennom</u>.
tips-failed_webgl = Feil ved initialisering av WebGL.

## Units
unit-meter = Meter
unit-foot = Fot
unit-inch = Tomme
unit-cm = cm

## Dropdown
dropdown_select-all = Velg alle
dropdown_unselect-all = Velg bort alle

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Vis passord
input-password-hide = Skjul passord

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Fjern fil
file_input-clear_folder = Fjern mappe

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Åpne dokumentasjon
titlebar-search = Søk
titlebar-settings = Åpne innstillinger
titlebar-update = Last ned oppdatering
titlebar-minimize = Minimer
titlebar-maximize = Maksimer
titlebar-close = Lukk
titlebar-profiles = Profiler
titlebar-profiles-tooltip = Bytt innstillings- og brukerprofiler
titlebar-profiles-settings = Innstillinger
titlebar-profiles-user = Bruker
titlebar-profiles-manage = Administrer profiler

## Body parts
body_part-NONE = Ikke tildelt
body_part-HEAD = Hode
body_part-NECK = Hals
body_part-RIGHT_SHOULDER = Høyre skulder
body_part-RIGHT_UPPER_ARM = Høyre overarm
body_part-RIGHT_LOWER_ARM = Høyre underarm
body_part-RIGHT_HAND = Høyre hånd
body_part-RIGHT_UPPER_LEG = Høyre lår
body_part-RIGHT_LOWER_LEG = Høyre ankel
body_part-RIGHT_FOOT = Høyre fot
body_part-UPPER_CHEST = Øvre bryst
body_part-LOWER_CHEST = Nedre bryst
body_part-UPPER_WAIST = Øvre midje
body_part-LOWER_WAIST = Nedre midje
body_part-HIP = Hofte
body_part-LEFT_SHOULDER = Venstre skulder
body_part-LEFT_UPPER_ARM = Venstre overarm
body_part-LEFT_LOWER_ARM = Venstre underarm
body_part-LEFT_HAND = Venstre hånd
body_part-LEFT_UPPER_LEG = Venstre lår
body_part-LEFT_LOWER_LEG = Venstre ankel
body_part-LEFT_FOOT = Venstre fot
body_part-LEFT_THUMB_METACARPAL = Venstre tommel mellomhånden
body_part-LEFT_THUMB_PROXIMAL = Venstre tommel proksimal
body_part-LEFT_THUMB_DISTAL = Venstre tommel lengst unna
body_part-LEFT_INDEX_PROXIMAL = Venstre innerste pekefinger
body_part-LEFT_INDEX_INTERMEDIATE = Venstre middels pekefinger
body_part-LEFT_INDEX_DISTAL = Venstre yterste pekefinger
body_part-LEFT_MIDDLE_PROXIMAL = Venstre innerste langfinger
body_part-LEFT_MIDDLE_INTERMEDIATE = Venstre middels langfinger
body_part-LEFT_MIDDLE_DISTAL = Venstre yterste langfinger
body_part-LEFT_RING_PROXIMAL = Venstre innerste ring
body_part-LEFT_RING_INTERMEDIATE = Venstre ringfinger midtre
body_part-LEFT_RING_DISTAL = Venstre ringfinger distal
body_part-LEFT_LITTLE_PROXIMAL = Venstre lillefinger proksimal
body_part-LEFT_LITTLE_INTERMEDIATE = Venstre lillefinger midtre
body_part-LEFT_LITTLE_DISTAL = Venstre lillefinger distal
body_part-RIGHT_THUMB_METACARPAL = Høyre tommel metakarpal
body_part-RIGHT_THUMB_PROXIMAL = Høyre tommel proksimal
body_part-RIGHT_THUMB_DISTAL = Høyre tommel distal
body_part-RIGHT_INDEX_PROXIMAL = Høyre pekefinger proksimal
body_part-RIGHT_INDEX_INTERMEDIATE = Høyre pekefinger midtre
body_part-RIGHT_INDEX_DISTAL = Høyre pekefinger distal
body_part-RIGHT_MIDDLE_PROXIMAL = Høyre langefinger proksimal
body_part-RIGHT_MIDDLE_INTERMEDIATE = Høyre langefinger midtre
body_part-RIGHT_MIDDLE_DISTAL = Høyre langefinger distal
body_part-RIGHT_RING_PROXIMAL = Høyre ringfinger proksimal
body_part-RIGHT_RING_INTERMEDIATE = Høyre ringfinger midtre
body_part-RIGHT_RING_DISTAL = Høyre ringfinger distal
body_part-RIGHT_LITTLE_PROXIMAL = Høyre lillefinger proksimal
body_part-RIGHT_LITTLE_INTERMEDIATE = Høyre lillefinger midtre
body_part-RIGHT_LITTLE_DISTAL = Høyre lillefinger distal
body_part-LEFT_BIG_TOE = Venstre storetå
body_part-LEFT_INDEX_TOE = Venstre andre tå
body_part-LEFT_MIDDLE_TOE = Venstre tredje tå
body_part-LEFT_RING_TOE = Venstre fjerde tå
body_part-LEFT_LITTLE_TOE = Venstre lilletå
body_part-RIGHT_TOES = Høyre tær
body_part-RIGHT_BIG_TOE = Høyre storetå
body_part-RIGHT_INDEX_TOE = Høyre andre tå
body_part-RIGHT_MIDDLE_TOE = Høyre tredje tå
body_part-RIGHT_RING_TOE = Høyre fjerde tå
body_part-RIGHT_LITTLE_TOE = Høyre lilletå

## Proportions
skeleton_bone-NONE = Ingen
skeleton_bone-NECK = Halslengde
skeleton_bone-NECK-desc = Dette er avstanden fra midten av hodet til bunnen av nakken.
    For å justere den, beveg hodet opp og ned som om du nikker, eller vipp hodet
    til venstre og høyre, og juster verdien til bevegelsen i andre sporere er minimal.
skeleton_bone-torso_group = Overkroppslengde
skeleton_bone-torso_group-desc = Dette er avstanden fra bunnen av nakken til hoftene.
    For å justere den, stå rett opp og ned og endre verdien til de virtuelle hoftene
    stemmer overens med dine virkelige hofter.
skeleton_bone-UPPER_CHEST = Øvre brystlengde
skeleton_bone-UPPER_CHEST-desc = Dette er avstanden fra bunnen av nakken til midten av brystet.
    For å justere den, må du først stille inn "{ skeleton_bone-torso_group }" riktig, og deretter endre verdien i ulike stillinger
    (sittende, fremoverbøyd, liggende osv.) til den virtuelle ryggraden din samsvarer med din virkelige.
skeleton_bone-LOWER_CHEST = Nedre brystlengde
skeleton_bone-LOWER_CHEST-desc = Dette er avstanden fra midten av brystet til midten av ryggraden.
    For å justere den, må du først stille inn "{ skeleton_bone-torso_group }" riktig, og deretter endre verdien i ulike stillinger
    (sittende, fremoverbøyd, liggende osv.) til den virtuelle ryggraden din samsvarer med din virkelige.
skeleton_bone-UPPER_WAIST = Øvre midjelengde
skeleton_bone-UPPER_WAIST-desc = Dette er avstanden fra midten av ryggraden til litt over navlen.
    For å justere den, må du først stille inn "{ skeleton_bone-torso_group }" riktig, og deretter endre verdien i ulike stillinger
    (sittende, fremoverbøyd, liggende osv.) til den virtuelle ryggraden din samsvarer med din virkelige.
skeleton_bone-LOWER_WAIST = Nedre midjelengde
skeleton_bone-LOWER_WAIST-desc = Dette er avstanden fra litt over navlen til litt under den.
    For å justere den, må du først stille inn "{ skeleton_bone-torso_group }" riktig, og deretter endre verdien i ulike stillinger
    (sittende, fremoverbøyd, liggende osv.) til den virtuelle ryggraden din samsvarer med din virkelige.
skeleton_bone-HIP = Hofte-lengde
skeleton_bone-HIP-desc = Dette er avstanden fra litt under navlen til hoftene.
    For å justere den, må du først stille inn "{ skeleton_bone-torso_group }" riktig, og deretter endre verdien i ulike stillinger
    (sittende, fremoverbøyd, liggende osv.) til den virtuelle ryggraden din samsvarer med din virkelige.
skeleton_bone-HIPS_WIDTH = Hofte-bredde
skeleton_bone-HIPS_WIDTH-desc = Dette er avstanden mellom der beina begynner.
    For å justere den, utfør en full tilbakestilling med rette bein og endre verdien til
    de virtuelle beina dine stemmer overens med dine virkelige horisontalt.
skeleton_bone-leg_group = Beinlengde
skeleton_bone-leg_group-desc = Dette er avstanden fra hoftene til føttene.
    For å justere den, må du først stille inn "{ skeleton_bone-torso_group }" riktig, og deretter endre verdien
    til de virtuelle føttene dine er på samme nivå som dine virkelige.
skeleton_bone-UPPER_LEG = Lår-lengde
skeleton_bone-UPPER_LEG-desc = Dette er avstanden fra hoftene til knærne.
    For å justere den, må du først stille inn "{ skeleton_bone-leg_group }" riktig, og deretter endre verdien
    til de virtuelle knærne dine er på samme nivå som dine virkelige.
skeleton_bone-LOWER_LEG = Leg-lengde
skeleton_bone-LOWER_LEG-desc = Dette er avstanden fra knærne til anklene.
    For å justere den, må du først stille inn "{ skeleton_bone-leg_group }" riktig, og deretter endre verdien
    til de virtuelle knærne dine er på samme nivå som dine virkelige.
skeleton_bone-FOOT_DISTANCE = Ankelhøyde
skeleton_bone-FOOT_DISTANCE-desc = Den loddrette avstanden fra ankelleddet til gulvet.
skeleton_bone-FOOT_LENGTH = Fot-lengde
skeleton_bone-FOOT_LENGTH-desc = Dette er avstanden fra anklene til tærne.
    For å justere den, stå på tå og endre verdien til de virtuelle føttene dine holder seg på plass.
skeleton_bone-FOOT_SHIFT = Fot-bytte
skeleton_bone-FOOT_SHIFT-desc = Denne verdien er den horisontale avstanden fra kneet til ankelen.
    Den flytter ankerpunktet for føttene for å ta hensyn til ulike skjeletter.
    For å justere den, vipp en fot nedover etter kalibrering i spillet. Hvis beinet går nedover når du gjør det,
    øk verdien; hvis beinet går oppover, reduser den. Husk å kalibrere på nytt etter at du har endret den.
skeleton_bone-SHOULDERS_DISTANCE = Skulder-distanse
skeleton_bone-SHOULDERS_DISTANCE-desc = Dette er den vertikale avstanden fra bunnen av nakken til skuldrene.
    For å justere den, sett "{ skeleton_bone-UPPER_ARM }" til 0 og endre verdien til de virtuelle albuesporerne
    stemmer overens vertikalt med dine virkelige skuldre.
skeleton_bone-SHOULDERS_WIDTH = Skulder-bredde
skeleton_bone-SHOULDERS_WIDTH-desc = Dette er den horisontale avstanden mellom skuldrene.
    For å justere den, sett "{ skeleton_bone-UPPER_ARM }" til 0 og endre verdien til de virtuelle albuesporerne
    stemmer overens horisontalt med dine virkelige skuldre.
skeleton_bone-arm_group = Armlengde
skeleton_bone-arm_group-desc = Dette er avstanden fra skuldrene til håndleddene.
    For å justere den, må du først stille inn "{ skeleton_bone-SHOULDERS_DISTANCE }" riktig, sette "{ skeleton_bone-HAND }"
    til 0 og deretter endre verdien til håndsporerne dine stemmer overens med håndleddene.
skeleton_bone-UPPER_ARM = Overarms-lengde
skeleton_bone-UPPER_ARM-desc = Dette er avstanden fra skuldrene til albuene.
    For å justere den, må du først stille inn "{ skeleton_bone-arm_group }" riktig, og deretter endre verdien
    til albuesporerne dine stemmer overens med dine virkelige albuer.
skeleton_bone-LOWER_ARM = Nedre arm-lengde
skeleton_bone-LOWER_ARM-desc = Dette er avstanden fra albuene til håndleddene.
    For å justere den, må du først stille inn "{ skeleton_bone-arm_group }" riktig, og deretter endre verdien
    til albuesporerne dine stemmer overens med dine virkelige albuer.
skeleton_bone-HAND = Håndlengde
skeleton_bone-HAND-desc = Dette er avstanden fra håndleddene til knokene.
    For å justere den, må du først stille inn "{ skeleton_bone-arm_group }" riktig, og deretter endre verdien
    til håndsporerne dine stemmer overens vertikalt med knokene.

## Tracker reset buttons
reset-reset_all = Nullstill alle proporsjoner
reset-reset_all_warning-reset = Tilbakestill proporsjoner
reset-reset_all_warning-cancel = Avbryt
reset-full = Nullstill
reset-mounting = Nullstill montering
reset-mounting-feet = Fotkalibrering
reset-mounting-toes = Tåkalibrering
reset-mounting-fingers = Fingerkalibrering
reset-yaw = Yaw-tilbakestilling
reset-error-mounting-need_full_reset = Full tilbakestilling kreves før monteringskalibrering
reset-error-yaw-need_full_reset = Full tilbakestilling kreves før yaw-tilbakestilling
reset-error-need_positional_head = Stegmontering krever et VR-headsett eller en posisjonssporer
reset-error-no_trackers = Ingen sporer tilgjengelig
reset-error-no_feet_tracker = Ingen fotsporer tildelt / tilgjengelig

## Navigation bar
navbar-home = Hjem
navbar-devices = Devices
navbar-body_proportions = Kropps proporsjoner
navbar-trackers_assign = Tracker tildeling
navbar-mounting = Monterings kalibrering
navbar-onboarding = Oppsetts veiviser
navbar-recordings = Opptak
navbar-settings = Innstillinger
navbar-connect_trackers = Koble til sporere

## Biovision hierarchy recording
bvh-start_recording = BVH-innspilling
bvh-stop_recording = Lagre BVH-opptak
bvh-recording = Spiller inn...
bvh-open_error = Kan ikke åpne BVH-filen. Kontroller filbanen og skrivetillatelsene.
bvh-save_title = Lagre BVH-opptak

## Motion recording and playback
motion-title = Bevegelsesopptak
motion-record = Start opptak
motion-open = Åpne opptak
motion-recent = Nylige opptak
motion-forget = Fjern { $name } fra listen over nylige opptak
motion-open-folder = Åpne mappen med opptaket
motion-folder-error = Kunne ikke åpne mappen.
motion-open-error = Kunne ikke åpne { $name }.
motion-record-description = Ta opp data fra sporere, endringer i innstillinger og kalibreringer.
motion-open-description = Spill av en .dangofbt_rec-fil og se nærmere på hver handling.
motion-starting = Starter opptaket…
motion-recording = Tar opp · { $time }
motion-saving = Lagrer opptaket…
motion-saved = Opptak lagret · { $time }
motion-error = Opptaket mislyktes · { $time }
motion-background = Opptaket fortsetter på andre sider. Bruk linjen øverst til å stoppe og lagre opptaket.
motion-stop = Stopp og lagre
motion-hide = Tilbake til sporing
motion-review = Se gjennom opptaket
motion-info = Sporere: { $count } · { $build } · { $platform }
motion-back = Lukk opptaket
motion-incomplete = Opptaket ble avbrutt. Bare den delen som kunne gjenopprettes, er tilgjengelig.
motion-offline = Frakoblet avspilling
motion-comparison = Opptaket ble gjort med en annen programversjon eller på en annen plattform. Du kan sammenligne bevegelsene, men regn med små forskjeller.
motion-timeline = Avspillingsposisjon
motion-prev = Forrige bilde
motion-next = Neste bilde
motion-play = Spill av
motion-pause = Sett på pause
motion-rewind = { $seconds } sek. tilbake
motion-forward = { $seconds } sek. frem
motion-speed = Hastighet
motion-events = Hendelser
motion-inspect = Undersøk
motion-excerpt = Klipp
motion-no-events = Det er ingen hendelser i dette opptaket.
motion-in = Angi startpunkt
motion-out = Angi sluttpunkt
motion-export = Lagre klipp som…
motion-exported = Klippet er lagret.

## Tracking pause
tracking-unpaused = Sett sporing på pause
tracking-paused = Gjenoppta sporing

## Widget: Developer settings
widget-developer_mode = Utvikler modus
widget-developer_mode-high_contrast = Høy kontrast
widget-developer_mode-precise_rotation = Nøyaktig rotering
widget-developer_mode-fast_data_feed = Rask data-feed
widget-developer_mode-raw_slime_rotation = Rå rotering

## Widget: IMU Visualizer
widget-imu_visualizer = Rotasjon
widget-imu_visualizer-preview = Forhåndsvis
widget-imu_visualizer-hide = Skjul
widget-imu_visualizer-rotation_raw = Rå
widget-imu_visualizer-rotation_preview = Forhåndsvisning
widget-imu_visualizer-acceleration = Akselerasjon
widget-imu_visualizer-position = Posisjon
widget-imu_visualizer-continuous_calibration = Kontinuerlig kalibrering

## Tracker status
tracker-status-none = Ingen status
tracker-status-busy = Opptatt
tracker-status-error = Feilmelding
tracker-status-disconnected = Frakoblet
tracker-status-occluded = Okkludert
tracker-status-ok = OK
tracker-status-timed_out = Tidsavbrudd
tracker-status-sleeping = Hviler

## Tracker status columns
tracker-table-column-name = Navn
tracker-table-column-type = Type
tracker-table-column-battery = Batteri
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Temp. °C
tracker-table-column-linear-acceleration = Aksel. X/Y/Z
tracker-table-column-rotation = Rotasjon X/Y/Z
tracker-table-column-position = Posisjon X/Y/Z
tracker-table-column-continuous_calibration = Kontinuerlig kalibrering
tracker-table-column-url = URL
tracker-table-column-pairing_id = Parings-ID

## Tracker rotation
tracker-rotation-front = Foran
tracker-rotation-front_left = Foran venstre
tracker-rotation-front_right = Foran høyre
tracker-rotation-left = Venstre
tracker-rotation-right = Høyre
tracker-rotation-back = Bak
tracker-rotation-back_left = Bak venstre
tracker-rotation-back_right = Bak høyre
tracker-rotation-custom = Egendefinert
tracker-rotation-mounting_reset = (bruker retning fra monteringskalibrering)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Produsent
tracker-infos-display_name = Vis navn
tracker-infos-custom_name = Tilpasset navn
tracker-infos-url = Sporer-URL
tracker-infos-hardware_identifier = Maskinvare-ID
tracker-infos-mac_address = MAC-adresse
tracker-infos-imu = IMU-sensor
tracker-infos-board_type = Hovedkort
tracker-infos-network_version = Protokollversjon
tracker-infos-pairing_id = Parings-ID
tracker-infos-magnetometer = Magnetometer
tracker-infos-magnetometer-status-v1 =
    { $status ->
    *[NOT_SUPPORTED] Ikke støttet
    [DISABLED] Deaktivert
    [ENABLED] Aktivert
    }
tracker-infos-packet_loss = Pakketap
tracker-infos-packets_lost = Tapte pakker
tracker-infos-packets_received = Mottatte pakker

## Tracker settings
tracker-settings-back = Gå tilbake til tracker-liste
tracker-settings-title = Tracker innstillinger
tracker-settings-assignment_section = Tildeling
tracker-settings-assignment_section-description = Kroppsdelen trackeren er blitt tildelt.
tracker-settings-mounting_section = Monterings posisjon
tracker-settings-mounting_section-description = Hvor er trackeren montert?
tracker-settings-mounting_section-edit = Endre montering
tracker-settings-use_mag = Tillat magnetometer på denne sporeren

# Multiline!
tracker-settings-use_mag-description = Skal denne sporeren bruke magnetometeret sitt for å redusere drift når bruk av magnetometer er tillatt? <b>Ikke slå av sporeren mens du endrer dette!</b>

    Du må tillate bruk av magnetometer først, <magSetting>klikk her for å gå til innstillingen</magSetting>.
tracker-settings-use_mag-label = Tillat magnetometer

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Knokkelforskyvning
tracker-settings-bone_offset_section-description = Forskyvningen til knokkelen fra denne sporeren, i meter.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Tracker navn
tracker-settings-name_section-description = Gi den et søtt kallenavn :)
tracker-settings-name_section-placeholder = ~Thͭiͪaͥsͣˢ~ venstre ben
tracker-settings-name_section-label = Tracker navn
tracker-settings-name_section-save_error = Kunne ikke lagre sporernavnet.
tracker-settings-forget = Glem sporer
tracker-settings-forget-description = Kobler fra sporeren og fjerner den fra { -app-name }, sammen med de lagrede innstillingene (kroppsdel, montering, navn). Hvis den fortsatt er på, dukker den opp under nye sporere på startsiden slik at du kan legge den til igjen.
tracker-settings-forget-label = Glem sporer
tracker-settings-forget-modal-title = Glemme denne sporeren?
tracker-settings-forget-modal-cancel = Avbryt
tracker-settings-forget-modal-confirm = Glem sporer
tracker-settings-imu_graphs-title = Sanntidsdata for sporer
tracker-settings-imu_graphs-raw_accel = Rå akselerasjon
tracker-settings-imu_graphs-linear_accel = Lineær akselerasjon
tracker-settings-imu_graphs-raw_rotation = Rå rotasjon
tracker-settings-imu_graphs-rotation = Rotasjon
tracker-settings-imu_graphs-live-pause = Sett sanntidsstrøm på pause
tracker-settings-imu_graphs-live-resume = Gjenoppta sanntidsstrøm
tracker-settings-update-unavailable-v2 = Ingen utgivelser funnet
tracker-settings-update-incompatible = Kan ikke oppdatere. Inkompatibelt kort eller fastvareversjon
tracker-settings-update-low-battery = Kan ikke oppdatere. Batterinivået er under 50 %
tracker-settings-update-up_to_date = Oppdatert
tracker-settings-update-blocked = Oppdatering ikke tilgjengelig; ingen annen utgivelse tilgjengelig.
tracker-settings-update = Oppdater nå
tracker-settings-update-title = Fastvareversjon
tracker-settings-current-version = Nåværende
tracker-settings-latest-version = Nyeste
tracker-settings-build-date = Byggedato
tracker-settings-bootloader = Oppstartslaster
device-firmware-target = Målkort
device-firmware-size = Fastvarestørrelse
device-firmware-ota = OTA-protokoll
device-firmware-flash-base = Basisadresse for flashminne
device-firmware-refresh = Oppdater fastvareinformasjon
device-firmware-pending = Oppdaterer…
device-firmware-success = Informasjon oppdatert
device-firmware-failed = Oppdatering mislyktes

## Dongle settings
dongle-infos-model = Modell
dongle-infos-hardware_revision = Maskinvarerevisjon
dongle-status-connected = Tilkoblet
dongle-status-disconnected = Frakoblet
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Gå tilbake til tracker-liste
dongle-settings-title = Dongleinnstillinger
dongle-settings-name_section = Donglenavn
dongle-settings-name_section-description = Gi den et søtt kallenavn :3
dongle-settings-name_section-placeholder = Futuras USB-dings
dongle-settings-update = Oppdater nå
dongle-settings-update-title = Fastvareversjon
dongle-settings-paired_trackers = Parede sporere
dongle-settings-paired_trackers-empty = Ingen sporere er paret med denne donglen ennå.
dongle-settings-pair = Par sporer
dongle-settings-forget_tracker = Glem
dongle-settings-forget_tracker_aria = Glem { $name }
dongle-settings-telemetry-title = Sanntidstelemetri
dongle-settings-telemetry-select_trackers = Velg sporere
dongle-settings-telemetry-select_trackers-summary = { $count } av { $total } trackere
dongle-settings-telemetry-show_min_max = Min/Maks
dongle-settings-telemetry-chart_rssi = Signalstyrke (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Pakketap · %
dongle-settings-telemetry-chart_gaps = Tapshullhendelser · TPS-relative pakkeopphold
dongle-settings-telemetry-footnote = Tapshullhendelser markerer områder der pakkeoppdateringer ble forsinket i forhold til trackerens TPS-rate. Mørkere og bredere markeringer indikerer lengre varighet på utfallet.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Pause sanntidsstrøm
dongle-settings-telemetry-live-resume = Gjenoppta sanntidsstrøm

## Tracker part card info
tracker-part_card-unassigned = Utilordnet

## Body assignment menu
body_assignment_menu = Hvor vil du plassere denne trackeren?
body_assignment_menu-description = Velg den plasseringen du vil tildele denne trackeren. Alternativt kan du velge å ordne alle trackere samtidig istedenfor å ordne dem én etter én.
body_assignment_menu-manage_trackers = Ordne alle trackere

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>NB:</b> Hals-trackeren kan være helseskadelig dersom den sitter for stramt,
    festet kan blokkere blodtilførselen til hodet ditt!
tracker_selection_menu-neck_warning-done = Jeg forstår risikoene
tracker_selection_menu-neck_warning-cancel = Avbryt

## Mounting menu
mounting_selection_menu = Hvor vil du at denne trackeren skal være?
mounting_selection_menu-close = Lukk

## Sidebar settings
settings-advanced_section = Avanserte innstillinger
settings-sidebar-profiles = Profiler
settings-profiles-settings = Innstillingsprofiler
settings-profiles-settings-description = Oppsettet ditt: trackere, utganger, nullstillinger, hurtigtaster og alle andre innstillinger. Bytting trer i kraft umiddelbart.
settings-profiles-user = Brukerprofiler
settings-profiles-user-description = Personen som har på seg trackerne: høyde og kroppsproporsjoner.
settings-profiles-new_settings = Ny profil
settings-profiles-new_user = Ny profil
settings-profiles-default_name = Profil { $n }
settings-profiles-start_from = Start fra
settings-profiles-start_from-defaults = Standardinnstillinger
settings-profiles-start_from-copy = Kopi av { $name }
settings-profiles-name = Profilnavn
settings-profiles-create = Opprett
settings-profiles-save = Lagre
settings-profiles-cancel = Avbryt
settings-profiles-rename = Gi nytt navn
settings-profiles-duplicate = Dupliser
settings-profiles-delete = Slett
settings-profiles-delete-active = Velg en annen profil for å slette denne
settings-profiles-delete_action = Slett
settings-profiles-delete_confirm = Slette "{ $name }"? Dette kan ikke angres.
settings-profiles-copy_name = { $name } kopi
settings-profiles-error-invalid_kind = Profiltypen mangler.
settings-profiles-error-invalid_name = Navn kan kun inneholde bokstaver, tall, mellomrom, - og _, opptil 64 tegn.
settings-profiles-error-already_exists = Det finnes allerede en profil med dette navnet.
settings-profiles-error-not_found = Denne profilen finnes ikke lenger.
settings-profiles-error-is_active = Den valgte profilen kan ikke slettes. Velg en annen først.
settings-sidebar-search = Søk i innstillinger og sider
settings-sidebar-search-empty = Ingen treff for søket ditt
settings-sidebar-search-hint = Skriv for å søke gjennom alle innstillinger og sider
settings-sidebar-search-navigate = Naviger
settings-sidebar-search-open = Åpne
settings-sidebar-search-close = Lukk
settings-search-section-page = Side
settings-search-manual_proportions = Manuelle proporsjoner
settings-sidebar-general = Generelle
settings-sidebar-outputs = Utganger
settings-sidebar-routing = Knokkelruting
settings-sidebar-driver = SteamVR- / Monado-driver
settings-sidebar-resets = Nullstillinger
settings-sidebar-continuous_calibration = Kontinuerlig kalibrering
settings-sidebar-tracking = Sporing
settings-sidebar-trackers = Trackere
settings-sidebar-interface = Grensesnitt
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap og VMC
settings-sidebar-utils = Verktøy
settings-sidebar-serial = Seriell konsoll
settings-sidebar-logs = Logger
settings-sidebar-appearance = Utseende
settings-sidebar-home = Hjemskjerm
settings-sidebar-checklist = Sjekkliste for sporing
settings-sidebar-behavior = Oppførsel
settings-sidebar-firmware-tool = DIY-fastvareverktøy
settings-sidebar-vrc_warnings = VRChat-konfigurasjonsadvarsler
settings-sidebar-advanced = Avansert

## Bone routing settings
settings-routing = Knokkelruting
settings-routing-description = Velg hva hver utgang sender.
    SteamVR/Monado, VRChat OSC og VMC kan hver få et forskjellig sett med kroppsdeler.
settings-routing-mode = Rutingsmodus
settings-routing-automatic-label = Automatisk ruting
settings-routing-automatic-description = Sender hver knokkel til den beste utgangen slik at ingenting sendes to ganger. Slå av for å velge utganger for hver knokkel selv.
settings-routing-bone = Knokkel
settings-routing-cell-required = Påkrevd for denne utgangen
settings-routing-cell-unavailable = Utgangen er ikke tilgjengelig på denne plattformen
settings-routing-cell-duplicate = Knokkelen er rutet til flere utganger, noe som kan vise dupliserte trackere i programmer
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] er
    *[other] er
    } rutet til flere utganger ({ $outputs }), noe som kan vise dupliserte trackere i programmer.
settings-routing-outputs = Utganger
settings-routing-bones = Knokler
settings-routing-bones-description = Slå av Automatisk for å velge knoklene for hver utgang selv.
settings-routing-legend-sent = Sendt
settings-routing-legend-not_sent = Støttet, ikke sendt
settings-routing-legend-unsupported = Ikke støttet
settings-routing-legend-editable = Kan slås av/på
settings-routing-output-driver = SteamVR- / Monado-driver
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $routed } av { $accepts } knokler rutet
settings-routing-output-badge-sending = Sender
settings-routing-output-sending-description = Tilkoblet og mottar knokler.
settings-routing-output-badge-stopped = Kjører ikke
settings-routing-output-stopped-description = SteamVR- eller Monado-driver er ikke tilkoblet.
settings-routing-output-badge-idle = Inaktiv
settings-routing-output-idle-description = Aktivert, men et eksternt endepunkt er ikke funnet.
settings-routing-output-badge-off = Av
settings-routing-output-off-description = Deaktivert i innstillingene.
settings-routing-output-badge-empty = Ingenting rutet
settings-routing-output-empty-description = Aktivert, men ingen knokler er rutet til den.
settings-routing-output-badge-unavailable = Utilgjengelig
settings-routing-output-unavailable-description = Utgangen er ikke tilgjengelig på denne plattformen.
settings-routing-group-spine = Ryggrad og overkropp
settings-routing-group-legs = Ben
settings-routing-group-arms = Armer
settings-routing-group-fingers = Fingre
settings-routing-row-left_fingers = Venstre fingre
settings-routing-row-right_fingers = Høyre fingre
settings-routing-group-toes = Tær
settings-routing-row-left_toes = Venstre tær
settings-routing-row-right_toes = Høyre tær
settings-routing-hands-warning = Når en kompatibel kontroller er tilkoblet, leverer { -app-name } data for fingerleddene som spores. Uten kontroller brukes en virtuell hånd i stedet.
settings-routing-hands-question = Vil du sende data for denne hånden til SteamVR?
settings-routing-hands-warning-cancel = Avslutt
settings-routing-hands-warning-done = Rute hender
settings-routing-skeletal_hands = Send hånddata til SteamVR for å spore fingrene. Kompatible kontrollere beholder funksjonene sine og leverer data for ledd som ikke spores.
settings-routing-legs-foot_merge_note = For utdata med virtuelle trackere slås ankel- (legg-) og fottrackere sammen til én fottracker per bein, så færre virtuelle trackere kan sendes enn du har på deg. VMC sender fortsatt legg- og fotknokler separat.
settings-routing-virtual_hand_suppressed-note = Fingersporing fortsetter under reservesporing av kontrolleren. Uten kontroller trenger en virtuell hånd en IMU på håndleddet og en fingersensor på samme hånd.

## SteamVR / Monado output settings

settings-driver = SteamVR- / Monado-driver
settings-driver-description = Innstillinger for SlimeVR-driveren, som brukes av både SteamVR og Monado.
settings-driver-output_group = Utgang
settings-driver-data_group = Sendte data
settings-driver-enable = Aktiver
settings-driver-enable-description = Send trackerne dine til og motta trackere fra SteamVR eller Monado gjennom SlimeVR-driveren. Hvis dette er av, vil de ikke kunne koble til { -app-name } i det hele tatt.
settings-driver-status-title = Status
settings-driver-status-connection = Drivertilkobling
settings-driver-status-badge-connected = Tilkoblet
settings-driver-status-badge-waiting = Venter
settings-driver-status-badge-disabled = Av
settings-driver-status-badge-unavailable = Utilgjengelig
settings-driver-status-badge-not_sending = Sender ikke
settings-driver-status-connection-connected = En driver er tilkoblet og mottar trackerne dine.
settings-driver-status-connection-input_only = Utdata for virtuelle trackere er slått av; inndata fra hodesett og kontrollere forblir aktive.
settings-driver-status-connection-no_trackers = En driver er tilkoblet, men ingen virtuelle trackere blir sendt.
settings-driver-status-connection-waiting = Venter på at SteamVR eller Monado skal koble til gjennom SlimeVR-driveren.
settings-driver-status-connection-disabled = Slått av, så ingenting kan koble til.
settings-driver-status-connection-unavailable = Denne utgangen finnes ikke på denne plattformen.
settings-driver-status-trackers = Virtuelle trackere
settings-driver-status-trackers-count =
    { $count ->
    [one] 1 virtuell tracker
    *[other] { $count } virtuelle trackere
    }
settings-driver-status-trackers-off = Tracker-utdata til SteamVR er slått av. Inndata fra hodesett og kontrollere forblir aktive.
settings-driver-status-trackers-empty-auto = Ingen virtuelle trackere er tilgjengelige for automatisk sending nå. Sjekk trackertildelinger og «Knokkelruting».
settings-driver-status-trackers-empty-manual = Ingen virtuelle trackere blir sendt nå. Sjekk valgte knokler i «Knokkelruting» og innstillinger for håndsporing.
settings-driver-foot_merge_note = Ankel- (legg-) og fottrackere slås sammen til én fottracker per bein, så SteamVR / Monado kan vise færre trackere enn du har på deg.
settings-driver-bones = Sendte knokler
settings-driver-bones-description = Hvilke knokler denne utgangen sender konfigureres i Knokkelruting.
settings-driver-bones-link = Åpne Knokkelruting
settings-driver-velocity = Send hastighet
settings-driver-velocity-description = Send data for lineær hastighet og vinkelhastighet til driveren. Muliggjør posisjonsforutsigelse for SteamVR/Monado-trackere og kompatibilitet med programmer som forventer slike data.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Reservesporing for kontrollere
settings-driver-controller_fallback-description = Styr SteamVR-kontrollere fra kalibrerte arm- og hånd-IMU-sporere når optisk kontrollersporing faller ut eller avviker. Krever den medfølgende { -app-name } OpenVR-driveren.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Aktiver reservesporing for kontrollere
settings-driver-controller_fallback-enable-description = Krever kalibrerte IMU-sporere for overarm, underarm og hånd på hver støttet hånd samt et 6DoF-hodesett. Kjør en full tilbakestilling mens du holder de sporede kontrollerne for å pare den faste forskyvningen.
settings-driver-controller_fallback-deadzone = Dødsone for posisjon
settings-driver-controller_fallback-deadzone-description = Avstandsterskel mellom IMU- og kontrollerposisjon før reservesporing tar over.
settings-driver-controller_fallback-interpolation = Jevn overlevering
settings-driver-controller_fallback-interpolation-description = Blander kontrollerens posisjon og rotasjon jevnt når reservesporing aktiveres og avsluttes innenfor interpoleringsområdet.
settings-driver-controller_fallback-interpolation_range = Interpoleringsområde
settings-driver-controller_fallback-interpolation_range-description = Maksimal avstand der jevn overleveringsblanding brukes. Hopp større enn dette byttes umiddelbart.
steamvr-fingers-reconnect-left = Slå venstre kontroller av og på igjen for å aktivere fingersporing.
steamvr-fingers-reconnect-right = Slå høyre kontroller av og på igjen for å aktivere fingersporing.
steamvr-fingers-reconnect-both = Slå begge kontrollerne av og på igjen for å aktivere fingersporing.
settings-driver-controller_fallback-left_hand = Venstre kontroller
settings-driver-controller_fallback-right_hand = Høyre kontroller
settings-driver-controller_fallback-virtual_hand_suppressed = Den virtuelle håndleddssporeren er satt på pause for å unngå doble posisjoner. Fingersporing er fortsatt tilgjengelig.
settings-driver-controller_fallback-hook-peer_unsupported = Den tilkoblede driveren støtter ikke utvidelser for reservesporing av kontrollere. Bytt til den medfølgende { -app-name } OpenVR-driveren.
settings-driver-controller_fallback-hook-runtime_unsupported = Avskjæring av kontrollerposisjon støttes ikke på denne plattformarkitekturen.
settings-driver-controller_fallback-hook-install_failed = Kunne ikke installere SteamVR-kroken for kontrollerposisjon i denne økten.
settings-driver-controller_fallback-state-unavailable = Utilgjengelig
settings-driver-controller_fallback-state-checking = Kontrollerer
settings-driver-controller_fallback-state-needs_full_reset = Trenger full tilbakestilling
settings-driver-controller_fallback-state-pairing = Parer
settings-driver-controller_fallback-state-armed = Klar
settings-driver-controller_fallback-state-overriding = Reserve aktiv
settings-driver-controller_fallback-state-recovering = Gir tilbake
settings-driver-controller_fallback-state-suspended = Satt på pause
settings-driver-controller_fallback-state_desc-unavailable = Reservesporing er ikke aktiv for denne hånden.
settings-driver-controller_fallback-state_desc-checking = Verifiserer kontrollerens koordinatsystem mot SteamVR før aktivering.
settings-driver-controller_fallback-state_desc-needs_full_reset = Kjør en full tilbakestilling mens du holder den sporede kontrolleren for å pare forskyvningen.
settings-driver-controller_fallback-state_desc-pairing = Hold i ro et kort øyeblikk for å låse forskyvningen mellom kontroller og hånd.
settings-driver-controller_fallback-state_desc-armed = Overvåker optisk kontrollersporing; klar til å ta over ved bortfall.
settings-driver-controller_fallback-state_desc-overriding = Styrer kontrollerens posisjon og rotasjon fra arm- og hånd-IMU-sporerne dine.
settings-driver-controller_fallback-state_desc-recovering = Blander jevnt tilbake til innebygd kontrollersporing.
settings-driver-controller_fallback-state_desc-suspended = Midlertidig satt på pause mens sporing er pauset eller IMU-data er utdaterte.
settings-driver-controller_fallback-availability-missing_hand_imu = Tilordne en fysisk IMU-sporer til denne hånden.
settings-driver-controller_fallback-availability-missing_arm_imu = Tilordne fysiske IMU-sporere for overarm og underarm på denne siden.
settings-driver-controller_fallback-availability-needs_imu_calibration = Fullfør en full tilbakestilling for å kalibrere arm- og hånd-IMU-ene først.
settings-driver-controller_fallback-availability-source_unavailable = Én eller flere arm-/hånd-IMU-sporere er frakoblet eller utilgjengelige.
settings-driver-controller_fallback-availability-no_positional_head = Venter på en aktiv 6DoF-hodesettposisjon.
settings-driver-controller_fallback-availability-depends_on_controller = Armkjeden avhenger av en SteamVR-kontroller; tilordne fysiske IMU-er for å unngå en tilbakekoblingssløyfe.
settings-driver-controller_fallback-availability-paused = Sporing er for øyeblikket satt på pause.
settings-driver-controller_fallback-availability-reset_in_progress = Tilbakestilling pågår.
settings-driver-controller_fallback-reason-tracking_lost = Innebygd kontrollersporing tapt; styrer fra IMU-er.
settings-driver-controller_fallback-reason-stalled = Posisjonsstrømmen fra innebygd kontroller stoppet opp; styrer fra IMU-er.
settings-driver-controller_fallback-reason-diverged = Kontrollerposisjonen avvek utenfor dødsonen; styrer fra IMU-er.
settings-driver-controller_fallback-reason-awaiting_native_motion = Beveg kontrolleren lett i synsfeltet for å bekrefte at optisk sporing er gjenopprettet.
settings-driver-controller_fallback-reason-native_model_disagreement = Innebygd kontroller beveger seg jevnt, men stemmer ikke overens med IMU-posisjonen; kalibrer på nytt med en full tilbakestilling.
settings-driver-controller_fallback-reason-transform_mismatch = Selvkontrollen av kontrollerens koordinatsystem samsvarte ikke med råposisjoner i SteamVR; overstyring deaktivert av sikkerhetshensyn.
settings-driver-controller_fallback-reason-no_controller = Ingen tilkoblet SteamVR-kontroller funnet for denne hånden.
settings-driver-controller_fallback-reason-space_unknown = Venter på SteamVR-transformasjon for stående spillområde.
settings-driver-controller_fallback-reason-source_stale = Posisjonsstrømmen fra arm-/hånd-IMU ble utdatert; overlot styringen tilbake til innebygd sporing.
settings-driver-controller_fallback-reason-budget_exhausted = Tidsgrensen for kortvarig tildekking er nådd. Venter på at kontrolleren spores igjen.
settings-driver-controller_fallback-mode-two_imu_armed = IMU-ene på overarmen og underarmen er klare til å ta over ved kortvarig tildekking.
settings-driver-controller_fallback-mode-two_imu_overriding = IMU-ene på overarmen og underarmen står for sporingen under kortvarig tildekking.

## Tracker mechanics
settings-general-mounting_method = Metode for monteringskalibrering
settings-general-mounting_method-pose_only = Brukes kun ved positurbasert monteringskalibrering.
settings-general-mounting_method-description = Hvilken metode for monteringskalibrering som skal brukes til å kalibrere trackernes monteringsretning.
settings-general-tracker_mechanics-filtering = Filtrering
settings-general-tracker_mechanics-filtering-smoothing-strength = Utjevningsstyrke
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Jevner ut bevegelser. Sett til 0 for å deaktivere.
settings-general-tracker_mechanics-filtering-prediction-strength = Forutsigelsesstyrke
settings-general-tracker_mechanics-filtering-prediction-strength-description = Kompenserer for forsinkelse. Sett til 0 for å deaktivere.
settings-general-fk_settings-reset_behaviour_group = Nullstillingsoppførsel
settings-general-tracker_mechanics-yaw-reset-smooth-time = Utjevningstid ved yaw-nullstilling
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Jevner ut trackernes rotasjon når du utfører en yaw-nullstilling. 0s deaktiverer utjevning.
settings-general-tracker_mechanics-save_mounting_reset = Lagre automatisk monteringskalibrering
settings-general-tracker_mechanics-save_mounting_reset-description = Lagrer den automatiske monteringskalibreringen for trackerne mellom omstarter. Nyttig
    når du bruker en drakt der trackerne ikke flytter seg mellom økter. <b>Ikke anbefalt for vanlige brukere!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Automatisk liggende yaw-tilbakestilling
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Justerer automatisk horisontal yaw ved hjelp av hodets og knoklenes lengdeakser når du ligger på ryggen eller på siden.
    Hold bena strake og haken nøytral når du tilbakestiller på siden.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = På en iPad med en brikke i M-serien slår du på SlimeNRF under Innstillinger → Generelt → Drivere.
hid-forward-title = Eksterne mottakere
hid-forward-description = Motta eller videresend SlimeNRF USB-mottakere over nettverket.
hid-forward-host = Motta
hid-forward-relay = Videresend
hid-forward-host-help = Bruk mottakere som er koblet til en annen enhet. Start lytting og koble sammen enhetene.
hid-forward-relay-help = Videresend USB-mottakerne dine til en vert du stoler på. Verten kan styre dem og oppdatere fastvaren.
hid-forward-name = Enhetsnavn
hid-forward-port = UDP-port
hid-forward-port-error = Skriv inn en port fra 1 til 65535.
hid-forward-target = Vertsadresse eller sammenkoblingslenke
hid-forward-search = Finn verter
hid-forward-searching = Ser etter verter på nettverket…
hid-forward-verify = Sammenlign kodene på begge enhetene. Koble dem bare sammen hvis kodene er like.
hid-forward-match = Kodene er like
hid-forward-reject = Avvis
hid-forward-wait = Venter på den andre enheten…
hid-forward-link-help = Bruk adressen for manuell sammenkobling, eller send en engangslenke privat. En ny lenke gjør den forrige ugyldig.
hid-forward-copy = Kopier sammenkoblingslenke
hid-forward-cancel-link = Opphev lenke
hid-forward-trusted = Klarerte enheter
hid-forward-forget = Glem «{ $name }»?
hid-forward-remote = Ekstern
hid-forward-network = Nettverkstap { $loss }
hid-forward-radio = Radiotap { $loss }
hid-forward-jitter = Jitter { $time }
hid-forward-redundancy = Redundans { $mode }
hid-forward-permission = Tilgang til lokalnettverket
hid-forward-permission-help = Tillat tilgang for å finne enheter og koble til en vert på nettverket.
hid-forward-allow = Tillat tilgang
hid-forward-awake = Hold skjermen på under videresending
hid-forward-awake-help = Wi-Fi med lav forsinkelse virker bare når appen er i forgrunnen og skjermen er på.
hid-forward-active = Aktive sporingsenheter og videresendte mottakere · { $count }
hid-forward-invalid-target = Skriv inn en gyldig vertsadresse og port eller en paringslenke.
hid-forward-denied = Paringen ble avvist eller utløp. Start på nytt på begge enhetene.
hid-forward-pin-changed = Vertens identitet er endret. Kontroller enheten før du sletter den lagrede identiteten.
hid-forward-interfaces = Tilgjengelige grensesnitt
hid-forward-redundancy-mode = Bevegelsesredundans
hid-forward-redundancy-mode-help = Automatisk aktiverer bare pakkekopier når nettverkstap oppdages. Tving et fast nivå for forstyrret Wi-Fi eller testing.
hid-forward-redundancy-auto = Automatisk
hid-forward-redundancy-off = Av
hid-forward-redundancy-copy1 = Tving Copy-1
hid-forward-redundancy-copy2 = Tving Copy-2
hid-forward-battery = Batteribruk i bakgrunnen
hid-forward-battery-restricted = Optimalisert
hid-forward-battery-unrestricted = Ubegrenset
hid-forward-battery-restricted-help = Batterioptimalisering kan sette videresending på pause eller koble fra når skjermen slås av. Tillat ubegrenset bakgrunnsbruk for stabil videresending med avslått skjerm.
hid-forward-battery-unrestricted-help = Ubegrenset bakgrunnsbruk er aktivert. Enkelte enheter kan likevel begrense Wi-Fi-forsinkelse eller USB-strøm mens skjermen er av.
hid-forward-battery-allow = Tillat ubegrenset
hid-forward-service-inactive = Androids forgrunnstjeneste for sporing kjører ikke. Åpne appen på nytt, eller tillat varsler og bakgrunnsaktivitet i systeminnstillingene.
settings-general-tracker_mechanics-magnetometer_group = Magnetometer · Wi-Fi-sporere
settings-general-tracker_mechanics-connection_group = Tilkobling
settings-general-tracker_mechanics-use_mag_on_all_trackers = Bruk magnetometer på alle IMU-trackere som støtter det
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Bruker magnetometeret på alle trackere som har kompatibel fastvare for det, noe som reduserer drift i stabile magnetiske miljøer.
    Kan deaktiveres per tracker i trackerens innstillinger. <b>Vennligst ikke slå av noen av trackerne mens du endrer dette!</b>
settings-general-tracker_mechanics-trackers_over_usb = Trackere over USB
settings-general-tracker_mechanics-trackers_over_usb-description = Aktiverer mottak av HID-trackerdata over USB. Sørg for at tilkoblede trackere har <b>tilkobling over HID</b> aktivert!
settings-general-tracker_mechanics-timeout_delay = Tidsavbrudd
settings-general-tracker_mechanics-timeout_delay-description = Hvor lenge det tar før en tracker merkes som "{ tracker-status-disconnected }" når tilkoblingen mistes.
settings-continuous_calibration-description = Hver 6-akset tracker korrigerer sin egen yaw-drift i ro. Under bevegelse bruker kalibreringen leddbevegelser og forflytning av overkroppen. Raske vendinger og støt setter beinkorrigeringene på pause. Trackere med magnetometer eller optisk referanse beholder sin egen retning.
settings-continuous_calibration-enabled-label = Aktiver kontinuerlig kalibrering
settings-continuous_calibration-enabled-label-description = Slå automatisk yaw-driftkorrigering av eller på for alle 6-aksede IMU-trackere uten retningsreferanse. Når du slår funksjonen av, slettes innlærte retningskorrigeringer.
settings-continuous_calibration-status_group = Status
settings-continuous_calibration-status-correction = Korrigering
settings-continuous_calibration-status-position = Nåværende oppdaget stilling
settings-continuous_calibration-position-unknown = Ikke gjenkjent
settings-continuous_calibration-position-standing = Stående
settings-continuous_calibration-position-sitting = Sittende
settings-continuous_calibration-position-flat = På gulvet
settings-continuous_calibration-position-kneeling = Knelende
settings-continuous_calibration-trackers-missing = Ingen tracker for: { $parts }.
settings-continuous_calibration-status-badge-disabled = Av
settings-continuous_calibration-status-badge-correcting = Aktiv
settings-continuous_calibration-status-badge-not_correcting = Korrigerer ikke
settings-continuous_calibration-status-text-disabled = Aktiver kontinuerlig kalibrering for automatisk å stabilisere yaw-drift i 6-aksede IMU-er.
settings-continuous_calibration-status-text-correcting = Kalibreringen beholder den siste korrigeringen når bevegelse gjør det vanskelig å måle drift.
settings-continuous_calibration-trackers_group = Aktive trackere
settings-continuous_calibration-tracker-tracking = Sporer
settings-continuous_calibration-tracker-bypass-mag = Magnetometer
settings-continuous_calibration-tracker-bypass-ref = Optisk referanse
settings-continuous_calibration-tracker-none = Ingen tilordnede trackere er koblet til ennå.
settings-continuous_calibration-tracker-sigma = Usikkerhet ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Montering ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Trackere i bevegelse korrigeres ikke i denne posituren.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Klar
settings-continuous_calibration-status-badge-pose-not_recorded = Ikke tatt opp
settings-continuous_calibration-status-badge-pose-disabled = Slått av
settings-continuous_calibration-status-badge-pose-unknown = Ikke gjenkjent
settings-continuous_calibration-status-pose-ready = Trackere i bevegelse kan korrigeres med denne posituren.
settings-continuous_calibration-status-pose-not_recorded = Ta opp denne posituren slik at trackere i bevegelse kan korrigeres i den.
settings-continuous_calibration-status-pose-disabled = Denne posituren er slått av, så trackere i bevegelse korrigeres ikke i den.
settings-continuous_calibration-status-pose-unknown = Stillingen din samsvarer ikke med noen positur, så trackere i bevegelse korrigeres ikke.
settings-continuous_calibration-status-largest_correction = Største korrigering
settings-continuous_calibration-status-largest_correction-part = { $part }, siden din siste nullstilling.
settings-continuous_calibration-status-largest_correction-none = Ingen tracker ble korrigert siden din siste nullstilling.
settings-continuous_calibration-status-largest_correction-off = Ingenting korrigeres mens kontinuerlig kalibrering er av.
settings-continuous_calibration-poses_group = Avslappede positurer
settings-continuous_calibration-poses_group-description = Kontinuerlig justering må vite hvordan bena dine hviler i hver positur du spiller i. Ta opp de du bruker. Bare bena og overkroppen brukes; armer og hender kan være hvor som helst.
settings-continuous_calibration-pose-standing = Stående
settings-continuous_calibration-pose-standing-description = Stå avslappet med bena i sin naturlige stilling.
settings-continuous_calibration-pose-sitting = Sittende i en stol
settings-continuous_calibration-pose-sitting-description = Sitt avslappet i en stol med føttene i gulvet.
settings-continuous_calibration-pose-flat = Sittende på gulvet eller liggende på ryggen
settings-continuous_calibration-pose-flat-description = Sitt avslappet på gulvet med bena foran deg.
settings-continuous_calibration-badge-recorded = Registrert
settings-continuous_calibration-badge-not_recorded = Ikke registrert
settings-continuous_calibration-badge-default = Standard
settings-continuous_calibration-record = Registrer
settings-continuous_calibration-record_again = Registrer på nytt
settings-continuous_calibration-toggle-record_first = Registrer denne posituren først
settings-continuous_calibration-debug-label = Feilsøking
settings-continuous_calibration-debug-description = Legg ved innstillingene dine når du rapporterer problemer med kontinuerlig kalibrering.
settings-continuous_calibration-debug-copy-label = Kopier innstillinger til utklippstavlen
settings-continuous_calibration-debug-copy-short = Kopier

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Avbryt
settings-continuous_calibration-recorder-step-trackers = Sporere
settings-continuous_calibration-recorder-step-full_reset = Full tilbakestilling
settings-continuous_calibration-recorder-step-mounting = Monteringskalibrering
settings-continuous_calibration-recorder-step-feet_mounting = Fotkalibrering
settings-continuous_calibration-recorder-step-record = Registrer positur
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned trenger en bryst-, midje- eller hoftesporer i tillegg til sporer på begge lår og begge ankler.
settings-continuous_calibration-recorder-trackers-assign = Tilordne sporere
settings-continuous_calibration-recorder-full_reset-intro = Positurer måles fra kalibrerte sporere, så sporerne dine må gjennom en full tilbakestilling først.
settings-continuous_calibration-recorder-mounting-intro = Retningen på bena måles ut fra hvordan sporerne er montert, så de må kalibreres først.
settings-continuous_calibration-recorder-feet_mounting-intro = Fotvinklene måles ut fra hvordan fotsporerne er montert, og føttene har sin egen kalibrering.
settings-continuous_calibration-recorder-arms = Armer og hender kan være hvor som helst.
settings-continuous_calibration-recorder-record-step-0 = 1. Trykk på «Start», og innta deretter posituren.
settings-continuous_calibration-recorder-record-step-1 = 2. Hold deg i ro. Posituren lagres så snart alle sporerne dine er i ro.
settings-continuous_calibration-recorder-start = Start
settings-continuous_calibration-recorder-start_over = Start på nytt
settings-continuous_calibration-recorder-try_again = Prøv igjen
settings-continuous_calibration-recorder-redo_preparation = Gjør forberedelsene på nytt
settings-continuous_calibration-recorder-live-hold = Hold posituren og hold sporerne i ro.
settings-continuous_calibration-recorder-live-wrong_pose = Feil positur.
settings-continuous_calibration-recorder-live-detected = Oppdaget: { $position }.
settings-continuous_calibration-recorder-live-not_still = Noen sporere holdt seg ikke i ro.
settings-continuous_calibration-recorder-live-missing = Noen sporere mangler.
settings-continuous_calibration-recorder-live-not_calibrated = Sporerne dine må tilbakestilles først.
settings-continuous_calibration-recorder-part-upper_body = Overkropp
settings-continuous_calibration-recorder-state-still = I ro
settings-continuous_calibration-recorder-state-moving = I bevegelse

## Keybinds Page
settings-keybinds-description = Endre hurtigtaster for ulike snarveier
keybind_config-keybind_name = Hurtigtast
keybind_config-keybind_value = Kombinasjon
keybind_config-keybind_delay = Forsinkelse (sekunder)
settings-keybinds_full-reset = Full tilbakestilling
settings-keybinds_yaw-reset = Yaw-tilbakestilling
settings-keybinds_mounting-reset = Tilbakestilling av montering
settings-keybinds_feet-mounting-reset = Tilbakestilling av fotmontering
settings-keybinds_pause-tracking = Sett sporing på pause
settings-keybinds_reset-all-button = Tilbakestill alle
settings-keybinds-system-managed-description = Skrivebordsmiljøet ditt håndterer globale hurtigtaster selv, så de må endres i systeminnstillingene.
settings-keybinds-open-system-settings-button = Åpne systeminnstillinger
settings-keybinds-system-managed-hint = Angis i systeminnstillingene
settings-keybinds-unsupported-description = Globale hurtigtaster støttes ikke på denne plattformen.
settings-sidebar-keybinds = Hurtigtaster
settings-keybinds-recorder-modal-title = Tilordne hurtigtast for
settings-keybinds-recorder-modal-unbind-button = Fjern binding
settings-keybinds-recorder-modal-done-button = Ferdig
settings-keybinds-recorder-modal-cancel-button = Avslutt
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Allerede i bruk av { $name }
settings-keybinds-click-to-record = Klikk for å registrere hurtigtast
settings-keybinds-change-shortcut = Klikk for å endre hurtigtast
settings-keybinds-reset-single = Tilbakestill hurtigtast til standard
settings-reset-single = Tilbakestill denne innstillingen til standard
settings-keybinds-recorder-hint-recording = Hold inne tastene du ønsker, og slipp dem deretter
settings-keybinds-error-unsupported-key = Den tasten kan ikke brukes i en hurtigtast
settings-keybinds-error-add-modifier = Hold inne Ctrl, Alt eller Super sammen med den tasten

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Gulv-clip

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Skating korreksjon
settings-general-fk_settings-leg_tweak-toe_snap = Tåjustering
settings-general-fk_settings-leg_tweak-foot_plant = Fotfeste
settings-general-fk_settings-leg_tweak-skating_correction-amount = Skating-korreksjon styrke
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = En høyere verdi gir kraftigere korrigering på bekostning av nøyaktighet under visse bevegelser.
settings-general-fk_settings-leg_tweak-skating_correction-description = Korrigerer for at føttene sklir, men kan redusere nøyaktigheten under visse bevegelser.
settings-general-fk_settings-leg_tweak-floor_clip-description = Forhindrer at føttene går gjennom gulvet ved å flytte dem opp når det skjer.
settings-general-fk_settings-leg_tweak-toe_snap-description = Når du ikke bruker fotsporere, gjetter den rotasjonen på føttene dine når du går opp på tærne.
settings-general-fk_settings-leg_tweak-foot_plant-description = Når du ikke bruker fotsporere, holder den føttene parallelle med gulvet når de berører det.
settings-general-fk_settings-leg_fk = Bensporing
settings-general-fk_settings-knee_separation = Spredevinkel for knærne
settings-general-fk_settings-knee_separation-description = Positive verdier øker avstanden mellom knærne, negative reduserer den. Vinkelen gjelder for hvert lår.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Tving kalibrering av fotmontering
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Tving kalibrering av fotmontering under kalibrering av kroppsmontering.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Føtters utovervinkel ved posikalibrering
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Antatt utovervinkel på føttene under monteringskalibrering i posering. Standard er 0 grader.
settings-general-fk_settings-constraints_group = Begrensninger
settings-general-fk_settings-enforce_joint_constraints = Skjelettbegrensninger
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Forhindrer at ledd roterer forbi grensen sin
settings-general-fk_settings-position_group = Posisjonssporing
settings-general-fk_settings-ik = Posisjonsdata
settings-general-fk_settings-ik-use_position-description = Bruker posisjonsdata fra sporere som støtter det til IK. Når du aktiverer dette, må du huske å utføre en full tilbakestilling og kalibrere på nytt i spillet.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Tilbakestill HMD-orientering
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Tilbakestill vertikal rotasjon på et VR-hodesett når du utfører en full tilbakestilling. Nyttig når du har det i pannen til VTubing eller mocap. Ikke aktiver for vanlig VR.
settings-general-fk_settings-arms_mounting_reset_mode = Modus for tilbakestilling av armmontering
settings-general-fk_settings-arms_mounting_reset_mode-description = Endre hvilken armpositur som forventes ved tilbakestilling av montering.
settings-general-fk_settings-arms_mounting_reset_mode-back = Bakover
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Forventer at overarmene peker bakover og underarmene peker fremover. Anbefalt for VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T-positur
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Forventer at armene holdes rett ut til sidene.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Fremover
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Forventer at armene holdes rett fremover. Anbefalt for VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Skjelettforhold
settings-general-fk_settings-skeleton_settings-ratios-description = Juster hvordan skjelettet oppfører seg. Du må kanskje justere proporsjonene dine etter å ha endret disse.
settings-general-fk_settings-skeleton_settings-spine_curvature = Ryggradskrumning
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Hvor mye ryggraden krummer seg når du bøyer deg i stedet for å forbli rett. Bruk en lavere verdi for stivere bevegelser eller en høyere verdi for mer fleksible bevegelser.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Estimer manglende ryggradssporere fra øvre til nedre
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = For manglende ryggradssporere: hvor mye systemet skal stole på de nedre sporerne i stedet for de øvre. Bruk en lavere verdi for mer hofteisolasjon, eller en høyere verdi for økt stabilitet når du ligger nede.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Interpoler vridningen av lårene med leggene
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Hvor mye vridningen i lårene dine følger leggene. Bruk en lavere verdi for motion capture eller en høyere verdi for VR.
settings-general-fk_settings-knee_alignment = Kompensasjon for leggjustering
settings-general-fk_settings-knee_alignment-description = Kompenserer kalvbenthet (valgus) eller hjulbenthet (varus) helling i leggen separat for stående og 90° bøyde knær. Positive verdier vipper anklene utover; negative innover.
settings-general-fk_settings-knee_alignment-standing_left = Venstre legg (stående)
settings-general-fk_settings-knee_alignment-standing_left-description = Utover- (+) eller innover- (-) hellingsforskyvning for venstre leggben når du står rett.
settings-general-fk_settings-knee_alignment-standing_right = Høyre legg (stående)
settings-general-fk_settings-knee_alignment-standing_right-description = Utover- (+) eller innover- (-) hellingsforskyvning for høyre leggben når du står rett.
settings-general-fk_settings-knee_alignment-bent_left = Venstre legg (90° bøyd)
settings-general-fk_settings-knee_alignment-bent_left-description = Utover- (+) eller innover- (-) helling for venstre leggben når kneet er bøyd 90° (for eksempel sittende).
settings-general-fk_settings-knee_alignment-bent_right = Høyre legg (90° bøyd)
settings-general-fk_settings-knee_alignment-bent_right-description = Utover- (+) eller innover- (-) helling for høyre leggben når kneet er bøyd 90° (for eksempel sittende).
settings-general-fk_settings-self_localization-title = Mocap-modus
settings-general-fk_settings-self_localization-description = Anslår kroppens forflytning når hodets posisjon er ukjent. Målt hodeposisjon har forrang. Modusen er valgfri for både BVH og VMC.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Sporerhandlinger
settings-general-gesture_control-description = Tillat at nullstillinger aktiveres ved å trykke på en sporer. Den høyeste sporeren på overkroppen blir da brukt til Rask Nullstilling, den høyeste sporeren på det venstre beinet blir brukt til Nullstilling og den høyeste sporeren på det høyre beinet blir brukt til Monterings Nullstilling. Vær obs på at trykking bør skje to ganger innen 0.6 sekunder for å bli registrert.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] 1 trykk
    *[other] { $amount } trykk
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 sporer
    *[other] { $amount } sporere
    }
settings-general-gesture_control-BUTTON = Knapp
settings-general-gesture_control-TAP = Bank
settings-general-gesture_control-BOTH = Begge
settings-general-gesture_control-column-action = Handling
settings-general-gesture_control-column-tracker = Sporer
settings-general-gesture_control-column-method = Metode
settings-general-gesture_control-column-taps = Bank
settings-general-gesture_control-column-delay = Forsinkelse
settings-general-gesture_control-yawReset-name = Yaw-tilbakestilling
settings-general-gesture_control-fullReset-name = Full tilbakestilling
settings-general-gesture_control-mountingReset-name = Monteringskalibrering

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Sporere over banketerskel
settings-general-gesture_control-numberTrackersOverThreshold-description = Øk denne verdien hvis bankedeteksjon ikke fungerer. Ikke øk den mer enn nødvendig for å få den til å fungere, slik at du unngår falske utslag.

## Appearance settings
settings-interface-appearance = Utseende
settings-interface-appearance-text_group = Tekst
settings-interface-appearance-language_group = Språk
settings-utils-advanced-developer_group = Utvikler
settings-general-interface-dev_mode = Utviklermodus
settings-general-interface-dev_mode-description = Denne modusen kan være hjelpsom dersom du trenger data som gir mer innsyn eller for å samhandle med tilkoblede sporere på et mer avansert nivå.
settings-general-interface-theme = Fargetema
settings-general-interface-theme-description = Fargene som brukes i hele grensesnittet.
settings-general-interface-lang = Velg språk
settings-general-interface-lang-description = Endre hovedspråket du vil bruke.
settings-general-interface-lang-placeholder = Velg språket du vil bruke

# Keep the font name untranslated
settings-interface-appearance-font = Skrifttype for grensesnitt
settings-interface-appearance-font-description = Dette endrer skrifttypen som brukes av grensesnittet.
settings-interface-appearance-font-placeholder = Standardskrift
settings-interface-appearance-font-os_font = OS-skrift
settings-interface-appearance-font-dangofbt_font = Standardskrift
settings-interface-appearance-font_size = Grunnskalering for skrift
settings-interface-appearance-font_size-description = Dette påvirker skriftstørrelsen i hele grensesnittet unntatt dette innstillingspanelet.

## Notification settings
settings-general-interface-feedback_sound = Tilbakemeldingslyd
settings-general-interface-feedback_sound-description = Dette alternativet spiller av en lyd når en tilbakestilling utløses.
settings-general-interface-feedback_sound-volume = Volum for tilbakemeldingslyd
settings-general-interface-feedback_sound-volume-description = Hvor høy tilbakestillingslyden er.
settings-general-interface-connected_trackers_warning = Advarsel om tilkoblede sporere
settings-general-interface-connected_trackers_warning-description = Dette alternativet viser et sprettoppvindu hver gang du prøver å avslutte { -app-name } mens én eller flere sporere er tilkoblet. Det minner deg på å slå av sporerne når du er ferdig for å spare batteri.

## Behavior settings
settings-interface-behavior = Oppførsel
settings-interface-notifications = Varsler
settings-interface-behavior-desktop_group = Skrivebord
settings-interface-behavior-input_group = Inndata
settings-interface-behavior-privacy_group = Personvern
settings-general-interface-use_tray = Minimer til systemstatusfeltet
settings-general-interface-use_tray-description = Lar deg lukke vinduet uten å avslutte { -app-name }-serveren, slik at du kan fortsette å bruke den uten at grensesnittet er i veien.
settings-general-interface-discord_presence = Del aktivitet på Discord
settings-general-interface-discord_presence-description = Informerer Discord-klienten din om at du bruker { -app-name }, sammen med antallet IMU-sporere du bruker.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Bruker { -app-name }
    [one] Bruker 1 sporer
    *[other] Bruker { $amount } sporere
    }
settings-interface-behavior-error_tracking = Feilinnsamling via Sentry.io
settings-interface-behavior-error_tracking-label = Send feilmeldinger til utviklere
settings-interface-behavior-error_tracking-summary = Del feilrapporter og diagnostikkdata slik at feil kan finnes og rettes.
settings-interface-behavior-error_tracking-unconfigured = Det er ikke konfigurert noe endepunkt for feilrapportering. Feilrapporter sendes ikke til SlimeVR eller noen ekstern server.
settings-interface-behavior-error_tracking-no_personal_data = <b>Vi samler ikke inn personopplysninger</b> som IP-adressen din eller trådløs påloggingsinformasjon. { -app-name } verdsetter personvernet ditt!
settings-interface-behavior-error_tracking-collects = For å gi best mulig brukeropplevelse samler vi inn:
settings-interface-behavior-error_tracking-collects-errors = Feilrapporter og ytelsesmålinger
settings-interface-behavior-error_tracking-collects-system = Informasjon om operativsystem og sporermaskinvare
settings-interface-behavior-error_tracking-collects-recordings = Opptak av { -app-name }-grensesnittet (tekstfelt er skjult)
settings-interface-behavior-error_tracking-collects-usage = Hvilke funksjoner du bruker
settings-interface-behavior-error_tracking-collects-proportions = Kroppsproporsjonene dine, for å hjelpe oss med å forbedre automatiske proporsjoner
settings-interface-behavior-error_tracking-footer = Disse dataene er knyttet til en tilfeldig ID, ikke til identiteten din, og hjelper oss med å oppdage feil og problemer med { -app-name }. De samles inn via Sentry.io.
settings-interface-behavior-error_tracking-details = Hva vi samler inn
settings-interface-behavior-bvh_directory = Mappe for lagring av BVH-opptak
settings-interface-behavior-bvh_directory-description = La feltet stå tomt for å velge en fil hver gang. Endringer gjelder fra neste opptak.
settings-interface-behavior-bvh_directory-label = Mappe for BVH-opptak
settings-interface-behavior-bvh_directory-browse = Velg mappe…
settings-interface-behavior-bvh_directory-clear = Tøm
settings-interface-behavior-bvh_directory-placeholder = Spør hvor det skal lagres hver gang
settings-interface-behavior-skeleton_mesh = Stil for skjelettforhåndsvisning
settings-interface-behavior-skeleton_mesh-description = Tegn kroppsforhåndsvisningen med solide 3D-former i stedet for enkle linjer. Slå av dette på svakere maskiner.
settings-interface-behavior-skeleton_mesh-label = Bruk 3D-former
settings-interface-behavior-skeleton_mesh-lines = Linjer
settings-interface-behavior-skeleton_mesh-mesh = 3D-former
settings-interface-behavior-controller_nav = Navigering med spillkontroller
settings-interface-behavior-controller_nav-description = Flytt fokus rundt i grensesnittet med en spillkontroller: styrekorset eller venstre spak flytter mellom kontroller, A aktiverer og B går tilbake, kun mens en kontroller er tilkoblet. Å holde Ctrl eller Alt sammen med piltastene flytter alltid fokus på samme måte.

## Serial settings
settings-serial = Seriell konsoll

# This cares about multilines
settings-serial-description = Dette er en live informasjons-feed for seriell kommunikasjon.
    Kan være hjelpsomt hvis du lurer på om det er problemer med fastvaren.
settings-serial-connection_lost = Seriell tilkobling mistet. Kobler til på nytt...
settings-serial-busy = Porten brukes av en fastvareoppdatering, konsollen fortsetter etterpå
settings-serial-opening = Åpner den serielle porten...
settings-serial-open_failed = Kunne ikke åpne den serielle porten. Kontroller at ingen andre programmer bruker den, og at du har tillatelse til å få tilgang til den.
settings-serial-no_port = Ingen seriell enhet valgt
settings-serial-reboot = Omstart
settings-serial-factory_reset = Fabrikktilbakestilling

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Advarsel:</b> Dette nullstiller trackeren tilbake til fabrikkinnstillinger.
    Det betyr at Wi-Fi- og kalibreringsinnstillingene <b>vil gå tapt!</b>
settings-serial-factory_reset-warning-ok = Jeg vet hva jeg driver med
settings-serial-factory_reset-warning-cancel = Avslutt
settings-serial-serial_select = Velg en serieport
settings-serial-get_wifi_scan = Skann etter Wi-Fi
settings-serial-enter_pairing = Start paring
settings-serial-exit_pairing = Avslutt paring
settings-serial-calibrate = Kalibrer
settings-serial-six_side_calibrate = 6-sidig kalibrering
settings-serial-dfu = Gå inn i DFU
settings-serial-meow = Mjau!
settings-serial-save_logs = Lagre til fil
settings-serial-send_command = Send
settings-serial-send_command-placeholder = Kommando...
settings-serial-history = Command history
settings-serial-disconnect = Koble fra
settings-serial-connect = Koble til
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Advarsel:</b> Kjøring av seriekommandoer kan føre til datatap eller gjøre trackerne ubrukelige.
settings-serial-send_command-warning-ok = Jeg vet hva jeg driver med
settings-serial-send_command-warning-cancel = Avslutt
settings-serial-search = Søk i utdata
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
settings-logs = Logger
settings-logs-description = Følg loggene i sanntid. Når du ber om hjelp, eksporter dem og legg ved .zip-filen i meldingen din.
settings-logs-tab-live = Sanntid
settings-logs-tab-files = Filer ({ $count })
settings-logs-copy = Kopier viste linjer
settings-logs-export_all = Eksporter alle logger (.zip)
settings-logs-export-title = Eksporter logger
settings-logs-export-all = Alle loggfiler (.zip)
settings-logs-export-all-description = Alle loggfiler, for feilrapporter
settings-logs-export-source = Kun { $source }-filer (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Eksporter 1 valgt fil (.zip)
    *[other] Eksporter { $count } valgte filer (.zip)
    }
settings-logs-sources = Kilder
settings-logs-module = Modul
settings-logs-module-all = Alle moduler
settings-logs-source-all = Alle
settings-logs-source-dangofbt_server = Server
settings-logs-source-gui = GUI
settings-logs-source-openvr_driver = OpenVR-driver
settings-logs-source-bindings_provider = SteamVR-snarveier
settings-logs-level = Nivå
settings-logs-level-debug = Feilsøking
settings-logs-level-info = Info
settings-logs-level-warn = Advarsel
settings-logs-level-error = Feil
settings-logs-logger = Loggfører
settings-logs-logger-all = Alle
settings-logs-search = Søk i meldinger
settings-logs-filters = Filtre
settings-logs-details-show = Vis detaljer
settings-logs-details-hide = Skjul detaljer
settings-logs-new_lines =
    { $count ->
    [one] 1 ny linje
    *[other] { $count } nye linjer
    }
settings-logs-status-live = Sanntid
settings-logs-status-paused = Pauset
settings-logs-status-file = Fil
settings-logs-lines =
    { $total ->
    [one] 1 linje
    *[other] { $total } linjer
    }
settings-logs-lines-filtered = { $shown } av { $total } linjer
settings-logs-pause = Pause
settings-logs-resume = Fortsett
settings-logs-clear = Tøm visning
settings-logs-open_folder = Åpne loggmappe
settings-logs-back = Tilbake til filer
settings-logs-viewing = Viser { $name }
settings-logs-files-empty = Ingen loggfiler ennå.
settings-logs-files-current = gjeldende
settings-logs-files-part = Del { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 fil
    *[other] { $count } filer
    }
settings-logs-files-view = Vis
settings-logs-files-save = Lagre
settings-logs-order-oldest_first = Eldste først
settings-logs-order-newest_first = Nyeste først
settings-logs-jump_latest = Hopp til nyeste

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = Slå på OSC > Enabled i handlingsmenyen i VRChat. Du kan motta informasjon om avataren selv når SteamVR håndterer sporingen.
settings-osc-vrchat-output_group = Utdata
settings-osc-vrchat-network_group = Nettverk
settings-osc-vrchat-enable = OSC-sporere
settings-osc-vrchat-enable-description = Send sporernes posisjon og orientering til VRChat via OSC. Bruk dette når du kjører VRChat direkte på VR-brillene.
settings-osc-vrchat-avatar = Motta informasjon om avataren
settings-osc-vrchat-avatar-description = Høyden på VR-brillene og avstanden mellom håndleddene hentes fra sporingsdata, ikke fra avatarens skjelett.
settings-osc-vrchat-avatar-id = Avatar-ID
settings-osc-vrchat-eye-height = Avatarens øyehøyde (etter skalering)
settings-osc-vrchat-headset-height = Høyde på VR-brillene (i sporingsrommet)
settings-osc-vrchat-wrist-distance = Avstand mellom håndleddene
settings-osc-vrchat-wrist-hint = Tillat deling av sporingsdata for hodet og håndleddene via OSC under Tracking & IK i VRChat.
settings-osc-vrchat-waiting = Ikke mottatt ennå
settings-driver-tracker-output = Send data fra sporere til SteamVR
settings-driver-tracker-output-description = Du mottar fortsatt data fra VR-brillene og kontrollerne når du slår av dette.
settings-routing-dual-title = To utganger for sporingsdata
settings-routing-dual-auto = Automatisk ruting prioriterer SteamVR. Hvis du sender data for samme kroppsdel via begge tilkoblingene i manuell modus, kan VRChat vise samme sporer to ganger.
settings-routing-dual-overlap = Begge utgangene er satt til å sende data for de samme kroppsdelene. VRChat kan vise to sett med sporere.
settings-routing-only-driver = Bruk bare SteamVR
settings-routing-only-osc = Bruk bare OSC
settings-routing-keep-both = Behold begge utgangene
settings-osc-vrchat-network = Nettverks-porter
settings-osc-vrchat-network-port_in =
    .label = Port Inn
    .placeholder = Port inn (normalverdi: 9001)
settings-osc-vrchat-network-port_out =
    .label = Port Ut
    .placeholder = Port ut (standardisering: 9000)
settings-osc-vrchat-network-address = Nettverksadresse
settings-osc-vrchat-network-address-description-v1 = Velg hvilken adresse data skal sendes til. Kan stå uendret for VRChat.
settings-osc-vrchat-network-address-placeholder = VRChat IP-adresse

## VRChat OSC status
settings-osc-vrchat-status-title = Status
settings-osc-vrchat-status-input = Inndata
settings-osc-vrchat-status-tracking = Rotasjon
settings-osc-vrchat-status-output = Utdata
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Lytter ikke
settings-osc-vrchat-status-input-listening = Lytter på port { $port }
settings-osc-vrchat-status-input-last-data = Siste data fra VRChat: { $elapsed }.
settings-osc-vrchat-status-input-no-data = Ingen data mottatt fra VRChat ennå.
settings-osc-vrchat-status-tracking-received = Siste positur mottatt: { $elapsed }.
settings-osc-vrchat-status-tracking-disabled = VRChat er tilkoblet, men sender ikke sporingsdata for hode/håndledd. Slå på bryteren for OSC-sporingsdata i VRChats innstillinger. <OscTrackingLink>Se hvordan du aktiverer det.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Venter på at VRChat skal koble til.
settings-osc-vrchat-status-output-idle = Intet mål
settings-osc-vrchat-status-output-waiting = Mål { $address }:{ $port } ({ $source })
settings-osc-vrchat-status-output-sending = Sender til { $address }:{ $port } ({ $source })
settings-osc-vrchat-status-output-target = Mål { $address }:{ $port } ({ $source })
settings-osc-vrchat-status-output-last-frame = Siste frame sendt: { $elapsed }
settings-osc-vrchat-status-output-no-frame = Ingen frame sendt ennå.
settings-osc-vrchat-status-source-manual = manuell
settings-osc-vrchat-status-source-auto = automatisk oppdaget
settings-osc-vrchat-status-oscquery-disabled = OSCQuery av
settings-osc-vrchat-status-oscquery-advertising = Annonserer på port { $port }
settings-osc-vrchat-status-oscquery-searching = Ingen VRChat-klienter funnet ennå.
settings-osc-vrchat-status-oscquery-manual = De manuelle nettverksinnstillingene er i bruk.
settings-osc-vrchat-status-oscquery-discovered-title = Oppdagede VRChat-klienter:
settings-osc-vrchat-status-oscquery-switch = Bytt
settings-osc-vrchat-status-oscquery-active = Aktiv
settings-osc-vrchat-status-network-mode = Nettverksmodus
settings-osc-vrchat-status-network-mode-auto = Automatisk
settings-osc-vrchat-status-network-mode-manual = Manuell
settings-osc-vrchat-status-network-mode-manual_only = Brukes bare når nettverksmodusen er manuell.
settings-osc-vrchat-status-network-mode-description = Automatisk modus oppdager VRChat via OSCQuery. Manuell modus bruker den angitte adressen og portene.
settings-osc-vrchat-status-network-manual-description = Konfigurer den lokale inngangsporten og VRChat OSC-målet manuelt.
settings-osc-vrchat-status-badge-idle = Inaktiv
settings-osc-vrchat-status-badge-listening = Lytter
settings-osc-vrchat-status-badge-ready = Klar
settings-osc-vrchat-status-badge-found = Funnet
settings-osc-vrchat-status-badge-searching = Søker
settings-osc-vrchat-status-badge-disabled = Deaktivert
settings-osc-vrchat-status-badge-error = Feilmelding
settings-osc-vrchat-status-badge-received = Mottatt
settings-osc-vrchat-status-badge-not-sent = Ikke sendt
settings-osc-vrchat-status-badge-unknown = Ukjent

## VMC OSC settings
settings-osc-vmc = Virtuell bevegelsesfangst (VMC)
settings-osc-vmc-description = Endre innstillinger spesifikke for VMC-protokollen (Virtual Motion Capture) for å sende skjelettdata fra { -app-name } og motta skjelettdata fra andre apper.
settings-mocap-position_group = Posisjon i mocap
settings-mocap-bvh_group = BVH-opptak
settings-osc-vmc-output_group = VMC-strømming
settings-osc-vmc-network_group = Nettverk
settings-osc-vmc-enable = Aktiver VMC
settings-osc-vmc-enable-description = Skru av/på utsending og mottakelse av data.
settings-osc-vmc-network = Nettverks-porter
settings-osc-vmc-network-description = Angi portene for å lytte til og sende data via VMC.
settings-osc-vmc-network-port_in =
    .label = Port Inn
    .placeholder = Innport (standard: 39540)
settings-osc-vmc-network-port_out =
    .label = Port Ut
    .placeholder = Utport (standard: 39539)
settings-osc-vmc-network-address = Nettverksadresse
settings-osc-vmc-network-address-description = Velg hvilken adresse data skal sendes til via VMC.
settings-osc-vmc-network-address-placeholder = IPv4-adresse
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = VRM-modell
settings-osc-vmc-vrm-description = Last inn en VRM- eller GLB-modell for å bruke skjelettproporsjonene til modellen i VMC.
settings-osc-vmc-vrm-untitled_model = Modell uten navn
settings-osc-vmc-vrm-file_select = Dra og slipp en modell du vil bruke, eller <u>bla gjennom</u>
settings-osc-vmc-anchor_hip = Forankre ved hoftene
settings-osc-vmc-anchor_hip-description = Holder hoftene på plass når du strømmer mens du sitter. Slå av dette for å la hoftene følge bevegelsene dine.
settings-osc-vmc-mirror_tracking = Speil sporing
settings-osc-vmc-mirror_tracking-description = Speil sporingen horisontalt.
settings-osc-vmc-status-input = Inndata
settings-osc-vmc-status-output = Utdata
settings-osc-vmc-status-vrm = VRM-modell
settings-osc-vmc-status-input-idle = Lytter ikke
settings-osc-vmc-status-input-listening = Lytter på port { $port }
settings-osc-vmc-status-input-last-data = Siste data mottatt: { $elapsed }.
settings-osc-vmc-status-input-no-data = Ingen data mottatt ennå.
settings-osc-vmc-status-output-idle = Intet mål
settings-osc-vmc-status-output-waiting = Mål { $address }:{ $port }, ingen frame sendt ennå
settings-osc-vmc-status-output-sending = Sender til { $address }:{ $port }
settings-osc-vmc-status-output-target = Mål { $address }:{ $port }
settings-osc-vmc-status-output-last-frame = Siste frame sendt: { $elapsed }.
settings-osc-vmc-status-output-no-frame = Ingen frame sendt ennå.
settings-osc-vmc-status-vrm-none = Ingen modell lastet inn, bruker estimerte skjelettforskyvninger.
settings-osc-vmc-status-vrm-loaded = Modell lastet inn, bruker modellens skjelettforskyvninger.
settings-osc-vmc-status-title = Status
settings-osc-vmc-status-badge-idle = Inaktiv
settings-osc-vmc-status-badge-listening = Lytter
settings-osc-vmc-status-badge-ready = Klar
settings-osc-vmc-status-badge-disabled = Deaktivert
settings-osc-vmc-status-badge-error = Feilmelding

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Inn- og utportene kan ikke være like!
settings-osc-common-network-port_banned_error = Porten { $port } kan ikke brukes!

## Advanced settings
settings-utils-advanced = Avansert
settings-utils-advanced-danger_zone = Faresone
settings-utils-advanced-danger_zone-description = Disse handlingene sletter innstillingene dine og kan ikke angres.
settings-utils-advanced-reset-gui = Tilbakestill GUI-innstillinger
settings-utils-advanced-reset-gui-description = Gjenopprett standardinnstillingene for grensesnittet.
settings-utils-advanced-reset-gui-label = Tilbakestill GUI
settings-utils-advanced-reset-server = Tilbakestill sporingsinnstillinger
settings-utils-advanced-reset-server-description = Bytt tilbake til standardprofilene og gjenopprett standard sporingsinnstillinger.
settings-utils-advanced-reset-server-label = Tilbakestill sporing
settings-utils-advanced-reset-all = Tilbakestill alle innstillinger
settings-utils-advanced-reset-all-description = Gjenopprett standardinnstillingene for grensesnittet, og bytt tilbake til standardprofilene med deres standard sporingsinnstillinger.
settings-utils-advanced-reset-all-label = Tilbakestill alt
settings-utils-advanced-reset_warning = <b>Advarsel:</b> Dette vil tilbakestille { $type ->
    [gui] GUI-innstillingene dine
    [server] sporingsinnstillingene dine
    *[all] alle innstillingene dine
    } til standardverdiene.{ $type ->
    [gui] {""}
    *[other] {" "}Du vil bli byttet tilbake til standardinnstillingene og brukerprofilene.
    }
    Er du sikker på at du vil gjøre dette?
settings-utils-advanced-reset_warning-reset = Tilbakestill innstillinger
settings-utils-advanced-reset_warning-cancel = Avslutt
settings-utils-advanced-folders_group = Mapper
settings-utils-advanced-open_data-v1 = Konfigurasjonsmappe
settings-utils-advanced-open_data-description-v1 = Åpne konfigurasjonsmappen til { -app-name } i filutforskeren, som inneholder konfigurasjonen
settings-utils-advanced-open_data-label = Åpne mappe
settings-utils-advanced-open_logs = Loggmappe
settings-utils-advanced-open_logs-description = Åpne loggmappen til { -app-name } i filutforskeren, som inneholder appens logger
settings-utils-advanced-open_logs-label = Åpne mappe

## Home Screen
settings-home-list-layout = Oppsett for trackerliste
settings-home-list-layout-desc = Velg et av de mulige oppsettene for startskjermen
settings-home-list-layout-grid = Rutenett
settings-home-list-layout-table = Tabell
settings-home-table_columns = Tabellkolonner
settings-home-table_columns-desc = Velg hvilke kolonner som vises i trackertabellen
settings-home-table_columns-move_up = Flytt { $column } til venstre
settings-home-table_columns-move_down = Flytt { $column } til høyre
settings-home-display_group = Visning
settings-home-tracker_display = Trackerinfo
settings-home-tracker_display-desc = Velg hvilke ekstra detaljer som vises på trackere
settings-home-tracker_display-battery_runtime_estimate = Estimert batteritid
settings-home-tracker_display-battery_voltage = Batterispenning
settings-home-tracker_display-numeric_signal = Numerisk signalstyrke
settings-home-tracker_display-status_details = Detaljer om trackerens status
settings-home-sidebar = Vis høyre panel
settings-home-sidebar-desc = Vis panelet med sjekkliste for sporing og 3D-skjelettforhåndsvisning på hjemskjermen på skrivebordet.
settings-home-sidebar_layout = Oppsett for høyre panel
settings-home-sidebar_layout-desc = Velg om sjekklisten og 3D-forhåndsvisningen deler panelet likt eller fyller hele panelet én om gangen.
settings-home-sidebar_layout-split = Delt (50/50)
settings-home-sidebar_layout-full = Fullt panel (utvid aktiv)
settings-home-preview_height = Vis høyde i 3D-forhåndsvisning
settings-home-preview_height-desc = Viser merket for anslått eller stående høyde øverst til venstre i 3D-skjelettvisningen.

## Tracking Checklist
settings-tracking_checklist-active_steps = Aktive steg
settings-tracking_checklist-active_steps-desc = Velg hvilke steg som vises i sporingssjekklisten. Å slå av et steg skjuler det til du slår det på igjen, i motsetning til «Ignorer», som bare gjelder for gjeldende økt.

## Setup/onboarding menu
onboarding-skip = Hopp over oppsett
onboarding-continue = Fortsett
onboarding-previous_step = Forrige steg
onboarding-setup_warning = <b>Advarsel:</b> Førstegangsoppsettet kreves for god sporing,
    det er nødvendig hvis dette er første gang du bruker { -app-name }.
onboarding-setup_warning-skip = Hopp over oppsett
onboarding-setup_warning-cancel = Fortsett oppsettet

## Quiz
onboarding-quiz_continue = Fortsett
onboarding-quiz_back = Bak
onboarding-quiz-slimeset-title = Hvilken type trackere kobler du til?
onboarding-quiz-slimeset-official-sets = SlimeVR-trackere
onboarding-quiz-slimeset-thirdparty-sets = Tredjeparts- eller DIY-trackere
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 og V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi-basert tracker
onboarding-quiz-slimeset-answer-dongle = Dongle-basert tracker
onboarding-quiz-usage-title = Hva bruker du trackerne dine til?
onboarding-quiz-usage-description = Hvis du planlegger å bruke { -app-name } til flere formål, kan du endre de aktuelle innstillingene senere.
onboarding-quiz-usage-answer-VRC = VR-spilling (f.eks. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Mocap og VTubing
onboarding-quiz-runtime-title = Kjører du spill via SteamVR, eller direkte på selve hodesettet (frittstående)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Frittstående
onboarding-quiz-mocap_preferences-title = Mocap-innstillinger
onboarding-quiz-mocap_preferences-desc = Angi hvordan du planlegger å bruke { -app-name } til mocap eller VTubing
onboarding-quiz-mocap_preferences-playspace-title = Hva er spilleområdet ditt?
onboarding-quiz-mocap_preferences-playspace-desc = Hvis du står, vil { -app-name } prøve å spore gåbevegelser i stedet for å forankre deg på ett sted.
onboarding-quiz-mocap_preferences-playspace-sitting = Sittende
onboarding-quiz-mocap_preferences-playspace-standing = Stående
onboarding-quiz-mocap_preferences-vrm_model-title = Har du en VRM-modell? (Valgfritt)
onboarding-quiz-mocap_preferences-vrm_model-desc = Å laste inn en VRM-modell vil forbedre sporingskvaliteten og kompatibiliteten med programmer som bruker VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Har du en tracker eller et VR-hodesett på hodet?
onboarding-quiz-mocap_preferences-head_tracker-yes = Ja
onboarding-quiz-mocap_preferences-head_tracker-no = Nei
onboarding-quiz-mocap_preferences-head_tracker_location-title = Hvor er hodetrackeren din plassert?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Panne
onboarding-quiz-mocap_preferences-head_tracker_location-face = Ansikt

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Gå tilbake
onboarding-wifi_creds-v2 = Trackere via Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = De fleste trackere (som de SlimeVR 1.0-, 1.1- og 1.2-trackerne) bruker Wi-Fi for å koble til serveren.
    Bruk påloggingsinformasjonen for Wi-Fi-nettverket enheten din er koblet til nå.
onboarding-wifi_creds-continue = Fortsett med Wi-Fi
onboarding-wifi_creds-submit = Send inn!
onboarding-wifi_creds-retry = Prøv på nytt
onboarding-wifi_creds-ssid-label = Wi-Fi navn
onboarding-wifi_creds-ssid =
    .placeholder = Tast inn navnet på ditt Wi-Fi nettverk
onboarding-wifi_creds-ssid-required = Wi-Fi-navn er påkrevd
onboarding-wifi_creds-ssid-scan =
    .placeholder = Velg Wi-Fi-nettverk
onboarding-wifi_creds-network_band_tip = Trackere kan bare bruke 2,4 GHz Wi-Fi-nettverk. Hvis nettverket ditt ikke vises i listen, må du kontrollere at 2,4 GHz-båndet er aktivert på ruteren.
onboarding-wifi_creds-scan_idle = Koble til en tracker via USB for å søke etter Wi-Fi-nettverk i nærheten.
onboarding-wifi_creds-scanning = Søker etter Wi-Fi-nettverk...
onboarding-wifi_creds-scan_unsupported = Wi-Fi-søk støttes ikke på denne trackerens fastvare ennå. Skriv inn nettverksnavnet manuelt.
onboarding-wifi_creds-scan_failed = Wi-Fi-søk mislyktes på trackeren.
onboarding-wifi_creds-scan_error_no_device = Fant ingen tracker via USB til å søke etter Wi-Fi-nettverk.
onboarding-wifi_creds-scan_error_no_logs = Kunne ikke lese serielle logger fra trackeren under Wi-Fi-søket.
onboarding-wifi_creds-rescan = Søk på nytt
onboarding-wifi_creds-enter_manually = Ser du ikke nettverket ditt? Skriv det inn manuelt
onboarding-wifi_creds-use_scanned = Velg fra skannede nettverk i stedet
onboarding-wifi_creds-password =
    .label = Passord
    .placeholder = Skriv inn Wi-Fi-passordet ditt
onboarding-wifi_creds-dongle-title = Trackere med dongle
onboarding-wifi_creds-dongle-description = Hvis trackerne dine kom med en dongle, kobler du den til enheten din, så er du klar til å begynne!
onboarding-wifi_creds-dongle-wip = Denne delen er under arbeid. En egen side for å administrere trackere som kobles til via dongle kommer snart.
onboarding-wifi_creds-dongle-continue = Fortsett med dongle
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Fant ikke udev-tilgangsregler for maskinvare
install-info_udev-rules_warning = Tilgangsregler via udev kreves for tilgang til seriell konsoll og dongle-tilkobling. Lim inn følgende kommando i terminalen for å legge til udev-reglene.
install-info_udev-rules_modal_button = Lukk
install-info_udev-rules_modal-dont-show-again_checkbox = Ikke vis igjen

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
onboarding-home-start = La oss sette i gang!

## Tracker connection setup
onboarding-connect_tracker-title = Koble til trackere
onboarding-connect_tracker-description = Skriv inn Wi-Fi-nettverket ditt nedenfor og send inn én gang. Hver tracker du kobler til via USB, nå eller senere, vil automatisk bruke denne påloggingsinformasjonen.
onboarding-connect_tracker-learn_more = Les mer
onboarding-connect_tracker-issue-serial = Jeg sliter med å koble til!
onboarding-connect_tracker-usb = USB-tracker
onboarding-connect_tracker-tracker_mac_name = Wi-Fi-tracker ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB-tracker ({ $port })
onboarding-connect_tracker-network_profile-ignore = Jeg har konfigurert brannmuren min og vet hva jeg gjør
onboarding-connect_tracker-waiting_first_title = Venter på din første tracker
onboarding-connect_tracker-waiting_first_desc = Koble til en via USB for å komme i gang.
onboarding-connect_tracker-scan_results_title = Velg nettverk og skriv inn passord
onboarding-connect_tracker-scan_results_desc = Skriv inn Wi-Fi-påloggingsinformasjonen din til venstre for å koble til trackerne.
onboarding-connect_tracker-all_caught_up = Alt er klart. Koble til flere når som helst
onboarding-connect_tracker-shake_tip = Usikker på hvilken tracker som er hvilken? Rist en tracker for å se den lyse opp i listen.
onboarding-connect_tracker-close = Lukk
onboarding-connect_tracker-connection_status-serial_init = Kobler til seriell enhet
onboarding-connect_tracker-connection_status-obtaining_mac_address = Henter trackerens MAC-adresse
onboarding-connect_tracker-connection_status-provisioning = Sender Wi-Fi-påloggingsinformasjon
onboarding-connect_tracker-connection_status-connecting = Sender Wi-Fi legitimasjon
onboarding-connect_tracker-connection_status-looking_for_server = Ser etter server
onboarding-connect_tracker-connection_status-connection_error = Kunne ikke koble til Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Fant ikke serveren
onboarding-connect_tracker-connection_status-done = Koblet til serveren
onboarding-connect_tracker-connection_status-no_serial_log = Kunne ikke hente logger fra trackeren
onboarding-connect_tracker-connection_status-no_serial_device_found = Fant ingen tracker via USB
onboarding-connect_tracker-connection_error-desc = Kontroller at Wi-Fi-navnet (SSID) og passordet er skrevet inn riktig, og at 2,4 GHz-nettverket ditt er aktivt.
onboarding-connect_tracker-could_not_find_server-desc = Trackeren koblet til Wi-Fi, men fant ikke { -app-name }-serveren på det lokale nettverket ditt. Sjekk brannmurinnstillingene dine.
onboarding-connect_serial-error-modal-no_serial_log = Er trackeren slått på?
onboarding-connect_serial-error-modal-no_serial_log-desc = Kontroller at trackeren er slått på og koblet til datamaskinen.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Ingen trackere tilkoblet
    [one] 1 tracker tilkoblet
    *[other] { $amount } trackere tilkoblet
    }
onboarding-connect_tracker-setting_up = Setter opp ({ $amount })
onboarding-connect_tracker-next = Jeg har tilkoblet alle mine trackere

## Tracker assignment setup
onboarding-assign_trackers-title = Tildel trackerne
onboarding-assign_trackers-description = La oss velge hvilken tracker som skal hvor. Klikk på et sted der du vil plassere en tracker.
onboarding-assign_trackers-drag_description = Klikk på en kroppsdel for å tilordne en tracker. Dra den til en ledig plass for å flytte den eller over på en annen tracker for å bytte plass.
onboarding-assign_trackers-reset_assignments = Nullstill alle tildelinger

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } av 1 tracker tildelt
    *[other] { $assigned } av { $trackers } trackere tildelt
    }
onboarding-assign_trackers-all_assigned-title = Alle trackere er tildelt!
onboarding-assign_trackers-all_assigned-description = Du er klar til å gå videre til neste steg
onboarding-assign_trackers-no_trackers-title = Ingen trackere tilkoblet
onboarding-assign_trackers-no_trackers-description = Koble til en tracker for å begynne å tildele den til en kroppsdel
onboarding-assign_trackers-no_trackers-connect = Koble til trackere
onboarding-assign_trackers-show_all = Vis alle kroppsdeler
onboarding-assign_trackers-show_all-short = Vis alle deler
onboarding-assign_trackers-tap_modal-title = Trykk for å tildele
onboarding-assign_trackers-tap_modal-description = Trykk to ganger på trackeren du vil tildele, eller trykk på knappen én gang. Du kan også dra en tracker fra listen i stedet.
onboarding-assign_trackers-tap_modal-cancel = Avslutt
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] 1 tracker gjenstår å tildele
    *[other] { $remaining } trackere gjenstår å tildele
    }
onboarding-assign_trackers-mobile-idle_hint = Trykk på et sted på kroppen, eller åpne listen nedenfor
onboarding-assign_trackers-mobile-idle_hint-open = Velg en tracker, og trykk deretter på plassen dens på kroppen
onboarding-assign_trackers-mobile-choose_tracker = Velg en tracker for { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Eller dobbelttrykk på den på kroppen din
onboarding-assign_trackers-mobile-choose_tracker-current = Nåværende: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Velg en plassering for { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Trykk på et sted på kroppen ovenfor
onboarding-assign_trackers-mobile-unassign = Fjern tildeling for { $part }
onboarding-assign_trackers-role-controller = Kontroller
onboarding-assign_trackers-role-fallback = Reserve
onboarding-assign_trackers-tab-body = Kropp
onboarding-assign_trackers-tab-fingers = Fingre
onboarding-assign_trackers-tab-toes = Tær
onboarding-assign_trackers-side-right = Høyre
onboarding-assign_trackers-side-left = Venstre

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Kroppsside

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Speilvendt visning
onboarding-assign_trackers-finger-thumb = Tommel
onboarding-assign_trackers-finger-index = Pekefinger
onboarding-assign_trackers-finger-middle = Langfinger
onboarding-assign_trackers-finger-ring = Ringfinger
onboarding-assign_trackers-finger-little = Lillefinger
onboarding-assign_trackers-toes-middle = Midtre tær
onboarding-assign_trackers-toe-big = Stortå
onboarding-assign_trackers-toe-index = Andre tå
onboarding-assign_trackers-toe-middle = Midtre tå
onboarding-assign_trackers-toe-ring = Ringtå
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
onboarding-assign_trackers-warning = { $part } er tildelt, men du må også tildele { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } trenger fortsatt en tracker
    *[other] { $parts } trenger fortsatt trackere
    }

## Tracker mounting method choose
onboarding-choose_mounting = Hvilken metode vil du bruke til monteringskalibrering?

# Multiline text
onboarding-choose_mounting-description = Monteringsretningen korrigerer for hvordan trackerne er plassert på kroppen din.

## Mounting method
mounting_method_modal-title = Hvordan vil du kalibrere trackerne dine?
mounting_method_modal-description = Monteringsretningen korrigerer for hvordan trackerne er plassert på kroppen din. Du kan endre dette senere i innstillingene.

# Italicized text
mounting_method-preparation = Stå oppreist og utfør en full tilbakestilling før kalibrering med skritt eller positur.
mounting_method-recommended = Anbefalt
mounting_method-select = Velg
mounting_method-step = Skrittmontering
mounting_method-step-description = Start med et skritt fremover. Ved veiledet kalibrering kan du bli bedt om å gjøre flere bevegelser.
mounting_method-step-needs_positional_head = Krever et hodesett eller en tracker med posisjonssporing.
mounting_method-pose = Poseringsmontering
mounting_method-pose-description = Hold en skiposisjon for å kalibrere trackerne dine.
mounting_method-manual = Manuell montering
mounting_method-manual-description = Velg monteringsretningen manuelt for hver tracker.

## Tracker step mounting setup
onboarding-step_mounting-title = Skrittbasert monteringskalibrering
onboarding-step_mounting-description = For at trackerne skal fungere, må vi tildele dem en monteringsretning slik at den samsvarer med hvordan de er fysisk festet på kroppen.
onboarding-step_mounting-step-title = Skrittbasert monteringskalibrering
onboarding-step_mounting-step-0 = 1. Trykk på knappen «Monteringskalibrering».
onboarding-step_mounting-step-1 = 2. Ta et skritt rett frem med venstre fot, og før høyre fot opp på linje med den venstre. Stå stille med rett rygg, føttene i hoftebredde og armene ned langs siden.

## Step mounting calibration
step_mounting-title = Skrittbasert monteringskalibrering

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Ta et skritt rett frem med venstre fot, og før høyre fot opp på linje med den venstre. Stå stille med rett rygg, føttene i hoftebredde og armene ned langs siden.
step_mounting-instructions-RECORDING = Stå stille når du har stoppet, vi spiller fortsatt inn.
step_mounting-instructions-NEED_MORE_MOVEMENT = Følg den neste bevegelsen som vises. Rett deg opp igjen med armene ned langs siden og stå stille.
step_mounting-instructions-PROCESSING = Vent litt, beregner monteringsforskyvningen din...
step_mounting-status-WAITING_FOR_MOVEMENT = Venter på bevegelse...
step_mounting-status-RECORDING = Registrerer skrittet ditt...
step_mounting-status-NEED_MORE_MOVEMENT = Ta et nytt skritt eller gå tilbake...
step_mounting-status-PROCESSING = Behandler...
step_mounting-status-DONE = Ferdig!
step_mounting-status-ERROR_NO_DATA = Kunne ikke oppdage noen bevegelse. Prøv igjen.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Bevegelsene ga ulike retninger. Følg bevegelsen som vises uten å snu deg, rett deg opp og prøv igjen.
step_mounting-status-ERROR_TIMEOUT = Tidsavbrudd under venting på bevegelse. Prøv igjen.
step_mounting-cancel = Avbryt
step_mounting-close = Lukk
step_mounting-recording = De siste 8 sensoropptakene lagres på denne enheten. Se etter step-*.tsv i loggmappen.
step_mounting-open-error = Kunne ikke åpne loggmappen.
step_mounting-next = Neste steg
step_mounting-retry = Prøv igjen
step_mounting-intro = Kalibrer retningen på trackerne med ett skritt frem. Hvis det trengs flere målinger, får du se én ekstra bevegelse om gangen.
step_mounting-quick-intro = Se rett frem og stå stille til startsignalet (en tone hvis lyden er på). Ta et skritt rett frem med venstre fot, og før høyre fot opp på linje med den venstre. Stå stille med rett rygg, føttene i hoftebredde og armene ned langs siden. Ingen flere bevegelser er nødvendig.
step_mounting-quick-partial = Bare trackere uten brukbare data beholdt den forrige innstillingen. Prøv «Veiledet» i innstillingene.
step_mounting-space = Rydd plass til å ta et behagelig skritt og løfte armene. Hold deg innenfor sporingsområdet til hodesettet.
step_mounting-stance = Stå oppreist med føttene parallelt i hoftebredde og armene avslappet ned langs siden. Se rett frem og stå stille til du får beskjed om å bevege deg.
step_mounting-ready = Klar til å starte. Bli stående i denne stillingen når du trykker på Start.
step_mounting-checking = Sjekker om trackerne og hodesettet er klare…
step_mounting-keep-facing = Fortsett å se i samme retning. Ikke vri på hodet for å se på skjermen mens du beveger deg.
step_mounting-prepare-next = Neste bevegelse
step_mounting-prepare-repeat = Den siste bevegelsen var utydelig. Gjør deg klar til å gjenta den.
step_mounting-countdown = Stå stille. Starter om { $seconds } s
step_mounting-start-now = Start nå
step_mounting-repeat-now = Gjenta bevegelsen nå
step_mounting-motion-Stand-title = Stå stille med rett rygg
step_mounting-motion-Stand-description = Hold begge føttene flatt på gulvet og parallelt i hoftebredde. La armene henge ned langs siden og se rett frem. Vent på neste beskjed før du beveger deg.
step_mounting-motion-Step-title = Ta ett behagelig skritt
step_mounting-motion-Step-description = Ta et skritt rett frem med venstre fot, og før høyre fot opp på linje med den venstre. Stå stille med rett rygg, føttene i hoftebredde og armene ned langs siden.
step_mounting-side-warning = Høyre side beveget seg først. Hvis du gikk med venstre fot først, sjekk disse tilordningene.
step_mounting-side-arm = Bytt side hvis det skjer igjen ved neste skritt
step_mounting-side-disarm = Avbryt automatisk bytte
step_mounting-side-swapped = Venstre og høyre er byttet om. Utfør en full tilbakestilling og kalibrer på nytt.
step_mounting-side-undo = Angre bytte
step_mounting-motion-Step-again = Skrittet var for kort til å måles. Ta et nytt, behagelig skritt frem eller tilbake uten å snu deg hvis det er trygt. Still føttene på linje og stå stille.
step_mounting-motion-Bend-title = Bøy knærne litt
step_mounting-motion-Bend-description = Stå stille med armene ned langs siden. Bøy knærne litt slik at kneskålene kommer frem over tærne. Hold hælene i gulvet. Rett deg opp igjen og stå stille et øyeblikk.
step_mounting-shin-weak = Uklart hvilken vei leggen peker
step_mounting-shin-next-run = Se rett frem neste gang du kalibrerer. Stå stille med rett rygg før og etter knebøyen. Før knærne frem over tærne med hælene i gulvet.
step_mounting-motion-Heels-title = Løft og senk hælene
step_mounting-motion-Heels-description = Hold tærne i gulvet. Løft begge hælene sakte én gang, ta en kort pause og senk dem samtidig. Stå stille i ett sekund og vent på neste beskjed.
step_mounting-motion-Arms-title = Løft begge armene strake rett frem
step_mounting-arm-stance = Hold armene ned langs siden og håndleddene rette under tilbakestillingen og når du tar skrittet. Unngå å svinge med armene.
step_mounting-motion-Arms-description = Hold håndleddene rette. Løft begge armene strake rett frem til skulderhøyde, ikke ut til siden. Senk armene ned langs siden og stå stille.
step_mounting-motion-Lean-title = Len overkroppen fremover
step_mounting-motion-Lean-description = Hold føttene flatt på gulvet. Bøy deg fremover i hoftene uten å vri overkroppen. Rett deg helt opp igjen med armene ned langs siden og stå stille.
step_mounting-replay = Vis bevegelsen på nytt
step_mounting-body-progress = Kroppsdeler klare: { $ready } av { $total }
step_mounting-body-results = Resultater per kroppsdel
step_mounting-issue-Pending = Venter på bevegelsen som vises
step_mounting-issue-Missing = Ingen nye målinger. Koble til denne trackeren på nytt
step_mounting-issue-Gap = For få målinger på rad
step_mounting-issue-Moving = Rett deg opp igjen og stå stille
step_mounting-issue-Weak = Uklar retning
step_mounting-issue-Inconsistent = Målingene viser ulike retninger
step_mounting-issue-Ready = Klar. Lagret for denne kalibreringen
step_mounting-issue-Applied = Brukt
step_mounting-issue-AppliedEstimate = Brukt (anslag)
step_mounting-issue-Unavailable = Ikke brukt. Trackeren eller tilordningen er endret
step_mounting-unapplied-Pending = Uendret. Bevegelsen ble ikke fullført
step_mounting-unapplied-Missing = Uendret. Ingen nye målinger fra trackeren
step_mounting-unapplied-Gap = Uendret. For få sammenhengende målinger
step_mounting-unapplied-Moving = Uendret. Du sto ikke stille og oppreist til slutt
step_mounting-unapplied-Weak = Uendret. Retningen var uklar
step_mounting-unapplied-Inconsistent = Uendret. Målingene viste ulike retninger
step_mounting-unapplied-Ready = Anslaget er klart, men ikke brukt
step_mounting-unapplied-Unavailable = Uendret. Trackeren eller tilordningen er endret
step_mounting-result-applied = Monteringskalibreringen ble brukt på { $applied } av { $total } kroppsdeler.
step_mounting-result-partial = Monteringskalibreringen ble brukt på { $applied } av { $total } kroppsdeler. Resten er uendret.
step_mounting-result-none = Ingen monteringsinnstillinger ble endret. Sjekk de berørte kroppsdelene og start på nytt.
step_mounting-verify-title = Sjekk resultatet
step_mounting-verify-description = Løft først venstre kne og deretter høyre. Sjekk at begge knærne peker fremover. Løft tærne på én fot om gangen. Hvis motsatt side av modellen beveger seg, må du sjekke tilordningene før du kalibrerer på nytt.
step_mounting-verify-arms = Løft først venstre arm og deretter høyre. Sjekk at samme arm og hånd beveger seg på modellen. Hvis den andre siden beveger seg, må du sjekke tilordningene for armer og hender.
step_mounting-start-new = Start ny kalibrering
step_mounting-error-start = Kunne ikke starte monteringskalibreringen.
step_mounting-error-cancel = Kunne ikke avbryte monteringskalibreringen.
step_mounting-error-reset = Kunne ikke utføre en full tilbakestilling.
step_mounting-error-directions = Bevegelsene ga ulike retninger. Følg bevegelsen som vises uten å snu deg, rett deg opp og prøv igjen.
step_mounting-status-ERROR_HEAD_TRACKING = Sporingen av hodesettet endret seg eller stoppet. Hold deg innenfor sporingsområdet, vent til sporingen er stabil og start på nytt. Ingen monteringsinnstillinger ble endret.
overlay-repeat-motion = Gjenta bevegelsen
overlay-retry-unapplied = Mål det som mangler på nytt
overlay-details = Detaljer
overlay-next = Neste
overlay-previous = Forrige
overlay-saving = Lagrer kalibreringen…
overlay-save-failed = Kunne ikke lagre kalibreringen.
overlay-input-unavailable = Kontrollerne er utilgjengelige. Bruk skrivebordet.
overlay-display = Visning
overlay-low-battery = Lavt batterinivå
overlay-pin = Fest i rommet
overlay-unpin = Følg hodet
overlay-drag = Pek på tittelen på det flytende panelet og hold avtrekkeren inne for å flytte det.
overlay-distance = Avstand
overlay-height = Høyde
overlay-size = Størrelse
overlay-opacity = Opasitet
overlay-defaults = Standardverdier
overlay-display-error = Kunne ikke lagre visningsinnstillingene.
overlay-action-error = Handlingen er utilgjengelig. Sjekk enhetene dine.
overlay-swap-armed = Gjenta skrittet for å bekrefte at venstre og høyre skal bytte plass.
overlay-back = Tilbake
overlay-paused = Måling satt på pause
overlay-pause = Sett måling på pause
overlay-resume = Gjenoppta måling
overlay-retry-save = Prøv å lagre igjen
overlay-height-calibration = Mål høyde
settings-general-step_mounting_algorithm = Algoritme for skrittmontering
settings-general-step_mounting_algorithm-description = Velg hvordan skrittmontering beregner trackerens retning ut fra skrittet ditt.
settings-general-step_mounting_algorithm-enhanced = Veiledet
settings-general-step_mounting_algorithm-enhanced-description = Bruker både forflytningen i skrittet og rotasjonen til trackerne. Ber bare om ekstra bevegelser hvis retningen er uklar.
settings-general-step_mounting_algorithm-quick = Raskt skritt
settings-general-step_mounting_algorithm-quick-description = Ett skritt er nok. Den beregnede retningen for hver tracker brukes selv når anslaget er usikkert.
settings-general-step_mounting_algorithm-quick-warning = Raskt skritt kan gi mindre presise resultater.
settings-general-step_mounting_algorithm-classic = Klassisk
settings-general-step_mounting_algorithm-classic-description = Samsvarer med oppstrøms SlimeVR: dobbeltintegrerer akselerasjon over et tidsvindu på minst 3 s og sammenligner forflytningen mellom start- og sluttpunkt.
settings-general-fk_settings-constraint_mode = Profil for leddbegrensninger
settings-general-fk_settings-constraint_mode-description = Velg mellom frakoblede anatomiske grenser og begrensningskjegler fra oppstrøms SlimeVR for A/B-sammenligning.
settings-general-fk_settings-constraint_mode-anatomical = Forbedret (anatomisk)
settings-general-fk_settings-constraint_mode-anatomical-description = Skiller ankelrotasjon sideveis fra inversjon/eversjon, kobler knevridning til knebøy, skiller sideveis albuebøy fra underarmsrotasjon, og begrenser føttene på nytt etter IK.
settings-general-fk_settings-constraint_mode-classic = Klassisk
settings-general-fk_settings-constraint_mode-classic-description = Samsvarer med oppstrøms SlimeVR-begrensningskjegler (55° ankelkjegle, 65° knekjegle, ingen ny ankelbegrensning etter IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Manuell montering
onboarding-manual_mounting-description = Trykk på en hver tracker og velg hvilken vei de er montert
onboarding-manual_mounting-next = Neste steg
onboarding-manual_mounting-automatic-title = Automatisk montert
onboarding-manual_mounting-automatic-description = Disse ble stilt inn av en monteringskalibrering. Velg én for å angi retningen manuelt.
onboarding-manual_mounting-assign_link-title = Mangler det en tracker?
onboarding-manual_mounting-assign_link-description = Bare trackere som er tilordnet en kroppsdel, vises her

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Monterings Kalibrering
onboarding-automatic_mounting-description = For at trackerne dine skal fungere, må vi tildele en monteringsretning til trackerne dine slik at de samsvarer med den fysiske monteringen av dem.
onboarding-automatic_mounting-manual_mounting = Sett opp montering manuelt
onboarding-automatic_mounting-next = Neste steg
onboarding-automatic_mounting-prev_step = Forrige steg
onboarding-automatic_mounting-done-title = Monterings-rotasjoner kalibrert.
onboarding-automatic_mounting-done-description = Din monterings-kalibrasjon er fullført!
onboarding-automatic_mounting-done-restart = Tilbake til start
onboarding-automatic_mounting-mounting_reset-title = Monterings nullstilling
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Gå ned i en «skiposisjon» med bøyde knær og overkroppen lent forover{ $feet ->
    [tiptoe] , mens du står på tærne
    *[flat] { "" }
    }. { $arms ->
    [forward] Strekk armene rett frem foran deg.
    [tpose_up] Strekk armene rett ut til sidene i 90 grader.
    [tpose_down] La armene henge rett ned langs sidene.
    *[back] Hold armene bøyd.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Trykk på "Nullstill montering" knappen og vent 3 sekunder før trackernes monterings-rotasjon nullstilles.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Stå på tærne med begge føttene pekende rett frem. Alternativt kan du gjøre dette mens du sitter på en stol.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Trykk på knappen «Fotkalibrering» og vent i 3 sekunder før monteringsretningen til trackerne tilbakestilles.
onboarding-automatic_mounting-preparation-title = Forberedning
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Trykk på knappen «Full tilbakestilling».
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Stå oppreist med armene langs sidene. Sørg for å se rett frem.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Hold stillingen til nedtellingen på 3 sekunder er ferdig.
onboarding-automatic_mounting-preparation-v2-done = Det ser ut til at du allerede har utført en full tilbakestilling nylig!
onboarding-automatic_mounting-preparation-example-front = Stå oppreist med beina parallelt, armene langs sidene, og se rett frem.
onboarding-automatic_mounting-preparation-example-side = Sett fra siden skal du stå rett og ikke lene deg.
onboarding-automatic_mounting-preparation-example-wrong = Ikke sprik med bein eller armer.
onboarding-automatic_mounting-return-home = Ferdig

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Tilbake til skalerte proporsjoner
onboarding-manual_proportions-fine_tuning_button = Finjuster proporsjoner automatisk
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Koble til et VR-headset for å bruke automatisk finjustering
onboarding-manual_proportions-arms_from_controllers = Sett armlengde fra kontrollere
onboarding-manual_proportions-arms_from_controllers-tip = Strekk armene rett ut mens du holder kontrollerne før nedtellingen er ferdig for å sette over- og underarmslengde.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Koble til et VR-headset og minst én sporet kontroller for å måle armlengde.
onboarding-manual_proportions-export = Eksporter proporsjoner
onboarding-manual_proportions-import = Importer proporsjoner
onboarding-manual_proportions-normal_increment = Normalt trinn
onboarding-manual_proportions-precise_increment = Presist trinn
onboarding-manual_proportions-grouped_proportions = Grupperte proporsjoner
onboarding-manual_proportions-all_proportions = Alle proporsjoner
onboarding-manual_proportions-estimated_height = Estimert brukerhøyde

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Gå tilbake til Nullstillings opplæring
onboarding-automatic_proportions-title = Mål opp kroppen din
onboarding-automatic_proportions-description = For at trackerne dine skal fungere, må vi vite lengden på knoklene dine. Denne korte kalibreringen måler det for deg.
onboarding-automatic_proportions-prev_step = Forrige steg
onboarding-automatic_proportions-put_trackers_on-title = Ta på deg alle dine trackere
onboarding-automatic_proportions-put_trackers_on-description = For å kalibrere dine proporsjoner, bruker vi trackerne du akkurat har tildelt. Ta på deg alle dine trackere, du kan se hvem som går hvor i figuren til høyre.
onboarding-automatic_proportions-put_trackers_on-next = Jeg har alle mine trackere på
onboarding-automatic_proportions-requirements-title = Krav

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Du har minst nok trackere til å spore føttene dine (vanligvis 5 trackere).
    Du har slått på og tatt på deg trackerne og headsettet.
    Trackerne og headsettet er koblet til { -app-name }-serveren og fungerer som de skal (f.eks. ingen hakking, frakobling osv.).
    Headsettet sender posisjonsdata til { -app-name }-serveren (dette betyr vanligvis at SteamVR kjører og er koblet til { -app-name } via SlimeVRs SteamVR-driver).
    Sporingen fungerer og gjengir bevegelsene dine nøyaktig (f.eks. har du utført en full tilbakestilling, og de beveger seg i riktig retning når du sparker, bøyer deg fremover, sitter osv.).
onboarding-automatic_proportions-requirements-next = Jeg har lest kravene
onboarding-automatic_proportions-start_recording-title = Gjør deg klar til å bevege deg
onboarding-automatic_proportions-start_recording-description = Vi kommer nå til å spille inn noen spesifikke poseringer og bevegelser. Disse vil bli vist i den neste skjermen. Gjør deg klar til å starte når du trykker på knappen!
onboarding-automatic_proportions-start_recording-next = Start Innspilling
onboarding-automatic_proportions-recording-title = OPPTAK
onboarding-automatic_proportions-recording-description-p0 = Innspilling pågår...
onboarding-automatic_proportions-recording-description-p1 = Utfør bevegelsene vist nedenfor:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Stå rett opp og ned og rull hodet i en sirkel.
    Bøy ryggen fremover og sett deg på huk. Mens du sitter på huk, se til venstre, og deretter til høyre.
    Vri overkroppen mot venstre (mot klokken), og strekk deg ned mot gulvet.
    Vri overkroppen mot høyre (med klokken), og strekk deg ned mot gulvet.
    Beveg hoftene i en sirkel som om du bruker en rockering.
    Hvis det er tid igjen på opptaket, kan du gjenta disse trinnene til det er ferdig.
onboarding-automatic_proportions-recording-processing = Jobber med resultatet

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] 1 sekund igjen
    *[other] { $time } sekunder igjen
    }
onboarding-automatic_proportions-verify_results-title = Bekreft resultatene
onboarding-automatic_proportions-verify_results-description = Sjekk resultatene under, ser de riktige ut?
onboarding-automatic_proportions-verify_results-results = Spiller inn resultater
onboarding-automatic_proportions-verify_results-processing = Jobber med resultatet
onboarding-automatic_proportions-verify_results-redo = Gjør om innspillingen
onboarding-automatic_proportions-verify_results-confirm = De er riktige
onboarding-automatic_proportions-done-title = Kropp målt og lagret.
onboarding-automatic_proportions-done-description = Din kropps-proposisjons kalibrering er fullført!
onboarding-automatic_proportions-error_modal-v2 = <b>Advarsel:</b> Det oppsto en feil under estimering av proporsjoner!
    Dette skyldes sannsynligvis et problem med monteringskalibreringen. Sørg for at sporingen fungerer som den skal før du prøver på nytt.
    Vennligst <docs>sjekk dokumentasjonen</docs> eller bli med på vår <discord>Discord</discord> for hjelp ^_^
onboarding-automatic_proportions-error_modal-confirm = Forstått!
onboarding-automatic_proportions-smol_warning = Den konfigurerte høyden din på { $height } er lavere enn minste godtatte høyde på { $minHeight }.
    <b>Vennligst gjør målingene på nytt og sørg for at de er riktige.</b>
onboarding-automatic_proportions-smol_warning-cancel = Gå tilbake

## User height calibration
onboarding-user_height-title = Hvor høy er du?
onboarding-user_height-need_head_tracker = Et headset og kontrollere med posisjonssporing kreves for å utføre kalibreringen.
onboarding-user_height-calculate = Beregn høyden min automatisk
onboarding-user_height-error_bounds = Verdien er for høy eller for lav
onboarding-user_height-error_format = Feil format
onboarding-user_height-next_step = Fortsett og lagre
onboarding-user_height-manual-proportions = Manuelle proporsjoner
onboarding-user_height-calibration-title = Kalibreringsfremdrift
onboarding-user_height-calibration-RECORDING_FLOOR = La én kontroller hvile på gulvet i et halvt sekund. Vent på signalet om å reise deg.
onboarding-user_height-calibration-WAITING_FOR_RISE = Reis deg sakte og se deretter rett frem.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Reis deg opp igjen og se rett frem
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Sørg for at hodet er rett
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Ikke se ned i gulvet
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Ikke se for høyt opp
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Kontrolleren peker oppover. Legg den flatt på gulvet eller la spissen hvile mot gulvet.
onboarding-user_height-calibration-RECORDING_HEIGHT = Stå stille med rett rygg i ett sekund.
onboarding-user_height-calibration-DONE = Vellykket!
onboarding-user_height-calibration-ERROR_TIMEOUT = Tiden for målingen gikk ut. Sjekk gulvnivået i VR og sporingen av hodesettet og kontrolleren, og prøv igjen.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Den registrerte brukerhøyden er for høy, prøv på nytt.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Den registrerte brukerhøyden er for lav. Sørg for å stå rett og se rett frem på slutten av kalibreringen.
onboarding-user_height-calibration-error = Kalibrering mislyktes
onboarding-user_height-manual-tip = Mens du justerer høyden din, kan du prøve ulike stillinger og se hvordan skjelettet samsvarer med kroppen din.
onboarding-user_height-reset-warning = <b>Advarsel:</b> Dette vil tilbakestille proporsjonene dine slik at de baseres på høyden din.
    Er du sikker på at du vil gjøre dette?

## Home
home-settings = Innstillinger for startsiden
home-settings-close = Lukk
home-connection_group-wifi = Wi-Fi-trackere
home-connection_group-driver = VR-enheter
home-connection_group-vmc = VMC-trackere
home-connection_group-vrc = VRChat OSC-trackere
home-new_trackers-count =
    { $count ->
    [one] { $count } ny tracker
    *[other] { $count } nye trackere
    }
home-new_trackers-pill = { $count } nye
home-new_trackers-add = Legg til
home-new_trackers-add_all = Legg til alle
home-new_trackers-adding = Kobler til…
home-new_trackers-ignore = Ignorer til { -app-name } startes på nytt
home-new_trackers-official_board = SlimeVR-tracker
home-no_trackers-title = Ingen trackere tilkoblet
home-no_trackers-description = Koble til en tracker eller slå på dine eksisterende trackere for å komme i gang
home-no_trackers-connect = Koble til trackere
home-no_trackers-guide = Vis oppsettveiledning

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Sanntidstelemetri
tracker-connection-dongle_settings = Dongle-innstillinger
tracker-connection-collapse = Skjul gruppe
tracker-connection-expand = Utvid gruppe

## Trackers Still On notification
trackers_still_on-modal-title = Trackere er fortsatt på
trackers_still_on-modal-description = Én eller flere trackere er fortsatt på.
    Vil du likevel avslutte { -app-name }?
trackers_still_on-modal-confirm = Avslutt { -app-name }
trackers_still_on-modal-cancel = Vent litt...

## Firmware tool globals
firmware_tool-next_step = Neste trinn
firmware_tool-previous_step = Forrige trinn
firmware_tool-ok = Ser bra ut
firmware_tool-retry = Prøv på nytt
firmware_tool-select_all = Velg alle trackere
firmware_tool-loading = Laster...

## Firmware tool Steps
firmware_tool = DIY-fastvareverktøy
firmware_tool-description = Lar deg konfigurere og flashe dine DIY-trackere
firmware_tool-not_available = Ops, fastvareverktøyet er ikke tilgjengelig for øyeblikket. Kom tilbake senere!
firmware_tool-not_compatible = Fastvareverktøyet er ikke kompatibelt med denne versjonen av serveren. Vennligst oppdater serveren din!
firmware_tool-select_source = Velg fastvaren du vil flashe
firmware_tool-select_source-description = Velg fastvaren du vil flashe på kortet ditt
firmware_tool-select_source-error = Kunne ikke laste kilder
firmware_tool-select_source-board_type = Korttype
firmware_tool-select_source-firmware = Fastvarekilde
firmware_tool-select_source-version = Fastvareversjon
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Utvikling
firmware_tool-select_source-latest = Siste
firmware_tool-select_source-prerelease = Forhåndsutgivelse
firmware_tool-select_source-not_selected = Ingen kilde valgt
firmware_tool-select_source-no_boards = Ingen tilgjengelige kort for denne kilden
firmware_tool-select_source-no_versions = Ingen tilgjengelige versjoner for denne kilden
firmware_tool-board_defaults = Konfigurer kortet ditt
firmware_tool-board_defaults-description = Angi pinner eller innstillinger som samsvarer med maskinvaren din
firmware_tool-board_defaults-add = Legg til

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Fjern
firmware_tool-board_defaults-reset = Tilbakestill til standard
firmware_tool-board_defaults-error-required = Påkrevd felt
firmware_tool-board_defaults-error-format = Ugyldig format
firmware_tool-board_defaults-error-format-number = Ikke et tall
firmware_tool-flash_method_step = Flashemetode
firmware_tool-flash_method_step-description = Velg flashemetoden du vil bruke
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Bruk trådløs metode (OTA). Trackeren din bruker Wi-Fi til å oppdatere fastvaren. Fungerer bare på trackere som allerede er konfigurert.
firmware_tool-flash_method_step-ota-info = Vi bruker Wi-Fi-påloggingsopplysningene dine til å flashe trackeren og bekrefte at alt fungerte som det skulle.
    <b>Vi lagrer ikke Wi-Fi-påloggingsopplysningene dine!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Bruk en USB-kabel til å oppdatere trackeren din.
firmware_tool-flashbtn_step = Trykk på oppstartsknappen
firmware_tool-flashbtn_step-description = Før du går videre til neste trinn, er det noen ting du må gjøre
firmware_tool-flashbtn_step-board_SLIMEVR = Slå av trackeren, ta av dekselet (hvis det finnes), koble USB-kabelen til datamaskinen, og følg deretter trinnene for din SlimeVR-kortrevisjon:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Slå på trackeren mens du kortslutter den andre rektangulære FLASH-kontaktflaten fra kanten på oversiden av kortet mot metallskjoldet på mikrokontrolleren. LED-lampen på trackeren skal blinke kort.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Slå på trackeren mens du kortslutter den runde FLASH-kontaktflaten på oversiden av kortet mot metallskjoldet på mikrokontrolleren. LED-lampen på trackeren skal blinke kort.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Slå på trackeren mens du holder inne FLASH-knappen på oversiden av kortet. LED-lampen på trackeren skal blinke kort.
firmware_tool-flashbtn_step-board_OTHER = Før flashing må du sannsynligvis sette trackeren i oppstartslastermodus (bootloader).
    Som regel betyr dette å trykke på oppstartsknappen på kortet før flasheprosessen starter.
    Hvis flasheprosessen får tidsavbrudd i starten, betyr det sannsynligvis at trackeren ikke var i oppstartslastermodus.
    Se flasheveiledningen for kortet ditt for å finne ut hvordan du går inn i oppstartslastermodus.
firmware_tool-flash_method_ota-title = Flashing via Wi-Fi
firmware_tool-flash_method_ota-devices = Oppdagede OTA-enheter:
firmware_tool-flash_method_ota-no_devices = Det finnes ingen kort som kan oppdateres med OTA. Sørg for at du har valgt riktig korttype
firmware_tool-flash_method_serial-title = Flashing via USB
firmware_tool-flash_method_serial-wifi = Wi-Fi-påloggingsopplysninger:
firmware_tool-flash_method_serial-devices-label = Oppdagede serieportenheter:
firmware_tool-flash_method_serial-devices-placeholder = Velg en serieportenhet
firmware_tool-flash_method_serial-unknown_device = { $name } (ukjent)
firmware_tool-flash_method_serial-no_devices = Ingen kompatible serieportenheter ble oppdaget, sørg for at trackeren er koblet til
firmware_tool-build_step = Bygger
firmware_tool-build_step-description = Fastvaren bygges, vennligst vent
firmware_tool-flashing_step = Flasher
firmware_tool-flashing_step-description = Trackerne dine flashes, følg instruksjonene på skjermen
firmware_tool-flashing_step-warning-v2 = Ikke koble fra eller slå av trackeren under opplastingen med mindre du får beskjed om det, da det kan gjøre kortet ubrukelig
firmware_tool-flashing_step-flash_more = Flash flere trackere
firmware_tool-flashing_step-exit = Avslutt

## firmware tool build status
firmware_tool-build-QUEUED = Venter på bygging...
firmware_tool-build-CREATING_BUILD_FOLDER = Oppretter byggemappe
firmware_tool-build-DOWNLOADING_SOURCE = Laster ned kildekoden
firmware_tool-build-EXTRACTING_SOURCE = Pakker ut kildekoden
firmware_tool-build-BUILDING = Bygger fastvaren
firmware_tool-build-SAVING = Lagrer bygget
firmware_tool-build-DONE = Bygging fullført
firmware_tool-build-ERROR = Kunne ikke bygge fastvaren

## Firmware update status
firmware_update-status-DOWNLOADING = Laster ned fastvaren
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Slå trackeren av og på igjen
firmware_update-status-AUTHENTICATING = Autentiserer med MCU-en
firmware_update-status-UPLOADING = Laster opp fastvaren
firmware_update-status-SYNCING_WITH_MCU = Synkroniserer med MCU-en
firmware_update-status-REBOOTING = Installerer oppdateringen
firmware_update-status-PROVISIONING = Angir Wi-Fi-påloggingsopplysninger
firmware_update-status-DONE = Oppdatering fullført!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Fant ikke enheten
firmware_update-status-ERROR_TIMEOUT = Oppdateringsprosessen fikk tidsavbrudd
firmware_update-status-ERROR_DOWNLOAD_FAILED = Kunne ikke laste ned fastvaren
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Kunne ikke autentisere med MCU-en
firmware_update-status-ERROR_UPLOAD_FAILED = Kunne ikke laste opp fastvaren
firmware_update-status-ERROR_PROVISIONING_FAILED = Kunne ikke angi Wi-Fi-påloggingsopplysninger
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Oppdateringsmetoden støttes ikke
firmware_update-status-ERROR_UNKNOWN = Ukjent feil

## Dedicated Firmware Update Page
firmware_update-title = Fastvareoppdatering
firmware_update-devices = Tilgjengelige enheter
firmware_update-devices-description = Velg trackerne du vil oppdatere til den nyeste versjonen av SlimeVR-fastvaren.
firmware_update-no_devices = Sørg for at trackerne du vil oppdatere er PÅ og koblet til Wi-Fi!
firmware_update-changelog-title = Oppdaterer til {$version}
firmware_update-looking_for_devices = Ser etter enheter å oppdatere...
firmware_update-retry = Prøv på nytt
firmware_update-update = Oppdater valgte trackere
firmware_update-exit = Avslutt

## Tray Menu
tray_menu-show = Vis
tray_menu-hide = Skjul
tray_menu-quit = Avslutt

## First exit modal
tray_or_exit_modal-title = Hva skal lukkeknappen gjøre?

# Multiline text
tray_or_exit_modal-description = Velg om du vil avslutte serveren eller minimere den til systemstatusfeltet når du klikker på lukkeknappen.

    Du kan endre dette senere i innstillingene for grensesnittet!
tray_or_exit_modal-radio-exit = Avslutt ved lukking
tray_or_exit_modal-radio-tray = Minimer til systemstatusfeltet
tray_or_exit_modal-submit = Lagre
tray_or_exit_modal-cancel = Avbryt

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Advarsler for VRChat-konfigurasjon
vrc_config-page-desc = Denne siden viser statusen for VRChat-innstillingene dine og hvilke innstillinger som ikke er kompatible med { -app-name }. Det anbefales på det sterkeste at du retter eventuelle advarsler som vises her, for å få den beste brukeropplevelsen med { -app-name }.
vrc_config-page-help = Finner du ikke innstillingene?
vrc_config-page-help-desc = Ta en titt på <a>dokumentasjonen vår om dette emnet!</a>
vrc_config-page-big_menu = Sporing og IK (stor meny)
vrc_config-page-big_menu-desc = Innstillinger knyttet til IK i den store innstillingsmenyen
vrc_config-page-wrist_menu = Sporing og IK (håndleddsmeny)
vrc_config-page-wrist_menu-desc = Innstillinger knyttet til IK i den lille innstillingsmenyen (håndleddsmenyen)
vrc_config-on = På
vrc_config-off = Av
vrc_config-setting_name = Navn på VRChat-innstilling
vrc_config-recommended_value = Anbefalt verdi
vrc_config-current_value = Gjeldende verdi
vrc_config-mute = Demp advarsel
vrc_config-mute-btn = Demp
vrc_config-unmute-btn = Opphev demping
vrc_config-legacy_mode = Bruk eldre IK-løser
vrc_config-disable_shoulder_tracking = Deaktiver skuldersporing
vrc_config-tracker_model = FBT-sporermodell
vrc_config-avatar_measurement_type = Avatarmåling
vrc_config-calibration_visuals = Vis kalibreringsgrafikk
vrc_config-user_height = Brukerens virkelige høyde
vrc_config-spine_mode = FBT-ryggsøylemodus
vrc_config-spine_mode-UNKNOWN = Ukjent
vrc_config-spine_mode-LOCK_HIP = Lås hoften
vrc_config-spine_mode-LOCK_HEAD = Lås hodet
vrc_config-spine_mode-LOCK_BOTH = Lås begge
vrc_config-tracker_model-UNKNOWN = Ukjent
vrc_config-tracker_model-AXIS = Akse
vrc_config-tracker_model-BOX = Boks
vrc_config-tracker_model-SPHERE = Kule
vrc_config-tracker_model-SYSTEM = System
vrc_config-avatar_measurement_type-UNKNOWN = Ukjent
vrc_config-avatar_measurement_type-HEIGHT = Høyde
vrc_config-avatar_measurement_type-ARM_SPAN = Armspenn

## Error collection consent modal
error_collection_modal-title = Kan vi samle inn feilrapporter?
error_collection_modal-subtitle = Å dele feilrapporter hjelper oss med å finne og rette feil raskere.
error_collection_modal-change_later = Du kan endre denne innstillingen senere i Atferd-delen på innstillingssiden.
error_collection_modal-confirm = Jeg godtar
error_collection_modal-cancel = Jeg vil ikke

## Crash screen
crash_screen-title = Noe gikk galt
crash_screen-description = Grensesnittet krasjet. Å laste inn på nytt løser det vanligvis. Hvis du rapporterer dette problemet, bør du legge ved feil-ID-en nedenfor.
crash_screen-event_id = Feil-ID: { $id }
crash_screen-copy = Kopier feil-ID
crash_screen-reload = Last inn på nytt

## Tracking checklist section
tracking_checklist = Sjekkliste for sporing
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Innstillinger for sjekkliste for sporing
tracking_checklist-settings-close = Lukk

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Slå sammen sjekkliste
tracking_checklist-expand = Utvid sjekkliste
tracking_checklist-status-incomplete = Ikke klar ennå
tracking_checklist-status-partial =
    { $count ->
    [one] Du har 1 advarsel!
    *[other] Du har { $count } advarsler!
    }
tracking_checklist-status-complete = Du er klar til å bruke { -app-name }!
tracking_checklist-MOUNTING_METHOD = Velg en metode for monteringskalibrering
tracking_checklist-MOUNTING_METHOD-desc = Velg hvordan sporerne skal kalibreres etter hvordan de er montert på kroppen din.
tracking_checklist-MOUNTING_METHOD-settings_desc = Vises når du ikke har valgt en metode for monteringskalibrering.
tracking_checklist-MOUNTING_CALIBRATION = Utfør en monteringskalibrering
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Vises når sporerne dine trenger en monteringskalibrering.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Utfør en monteringskalibrering for føtter
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Vises når fotsporerne dine trenger en monteringskalibrering.
tracking_checklist-FULL_RESET = Utfør en full tilbakestilling
tracking_checklist-FULL_RESET-desc = Noen sporere må tilbakestilles.
tracking_checklist-FULL_RESET-settings_desc = Vises når noen av sporerne dine trenger en full tilbakestilling.
tracking_checklist-STEAMVR_DISCONNECTED = Koble til SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR kjører ikke, eller du har ikke koblet hodesettet ditt til SteamVR ennå.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Vises når SteamVR ikke kjører eller SlimeVR-driveren ikke lastes inn.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Driveren har blitt blokkert av SteamVR på grunn av en tidligere SteamVR-krasj.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Driveren er deaktivert i SteamVR-innstillingene.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Driveren er ikke installert.
tracking_checklist-STEAMVR_DISCONNECTED-open = Start SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Aktiver driver
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Driveren er aktivert. Start SteamVR manuelt, eller start det på nytt hvis det allerede kjører.
tracking_checklist-STEAMVR_HANDS_ENABLED = Håndsporere er slått på
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Du har aktivert de virtuelle håndsporerne i SteamVR. Dette vil føre til at knappetrykk ikke fungerer i SteamVR og i spill.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Vises når hendene dine rutes til SteamVR/Monado på en måte som erstatter inndataene fra de fysiske kontrollerne dine.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Deaktiver dem
tracking_checklist-STEAMVR_OSC_TRACKERS = Sjekk utdata via SteamVR og OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = SteamVR-driveren er tilkoblet. Hvis du bare bruker SteamVR-sporere, slår du av OSC-sporere slik at sporere ikke vises to ganger i VRChat.
tracking_checklist-STANDABLE_INSTALLED = Standable er installert
tracking_checklist-STANDABLE_INSTALLED-desc = Standable forårsaker ofte sporingsproblemer når det brukes sammen med { -app-name }. Standable bør avinstalleres fullstendig i Steam for å unngå problemer.
    Du må lukke SteamVR før du avinstallerer Standable i Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Vises når Standable er installert, fordi det ofte forårsaker sporingsproblemer med { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Kalibrer sporerne dine
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Du har ikke utført sporerkalibrering. La sporerne (markert i gult) ligge i ro på en stabil overflate i noen sekunder.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Vises når sporerne dine fortsatt må ligge i ro på en stabil overflate for å kalibreres.
tracking_checklist-TRACKER_ERROR = Sporere med feil
tracking_checklist-TRACKER_ERROR-desc = Noen av sporerne dine har en feil. Start sporerne som er markert i gult på nytt.
tracking_checklist-TRACKER_ERROR-settings_desc = Vises når en sporer rapporterer en feil og må startes på nytt.
tracking_checklist-VRCHAT_SETTINGS = Konfigurer VRChat-innstillinger
tracking_checklist-VRCHAT_SETTINGS-desc = Du har feilkonfigurerte VRChat-innstillinger! Dette kan påvirke sporingen din negativt.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Vises når VRChat-innstillingene dine kan svekke sporingen.
tracking_checklist-VRCHAT_SETTINGS-open = Gå til VRChat-advarsler
tracking_checklist-UNASSIGNED_HMD = VR-hodesettet er ikke tilordnet hode
tracking_checklist-UNASSIGNED_HMD-desc = VR-hodesettet bør være tilordnet som hodesporer.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Vises når VR-hodesettet ikke er tilordnet hodet.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Endre nettverksprofilen din
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Nettverksprofilen din er for øyeblikket satt til Offentlig ({ $adapters }).
    Dette anbefales ikke for at { -app-name } skal fungere som det skal.
    <PublicFixLink>Se hvordan du fikser det her.</PublicFixLink>
    *[other] Noen av nettverkskortene dine er satt til offentlig:
    { $adapters }
    Dette anbefales ikke for at { -app-name } skal fungere som det skal.
    <PublicFixLink>Se hvordan du fikser det her.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Åpne Kontrollpanel
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Vises når et nettverkskort er satt til Offentlig, noe som kan hindre sporerne i å koble til.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Konfigurer kontinuerlig kalibrering
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Aktiver kontinuerlig kalibrering for å redusere yaw-drift i 6-aksede IMU-er
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Vises når kontinuerlig kalibrering ikke er aktivert.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Åpne innstillinger for kontinuerlig kalibrering
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Aktiver OSC-sporingsdata i VRChat
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat er tilkoblet, men sender ikke tilbake sporingsdata for hode og hender. Slå på bryteren for OSC-sporingsdata i VRChats innstillinger. <OscTrackingLink>Se hvordan du aktiverer det.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Vises når VRChat er tilkoblet, men ikke sender tilbake sporingsdata for hode og hender.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Gå til VRChat OSC-innstillinger
tracking_checklist-ignore = Ignorer
preview-recenter_mocap = Sentrer mocap-modus på nytt
preview-disable_render = Deaktiver gjengivelse
preview-disabled_render = Gjengivelse deaktivert
preview-render_mode = Endre gjengivelsesmodus
preview-reset_camera = Tilbakestill kamera
preview-tracking = Forhåndsvisning av sporing i 3D
preview-camera_controls = Roter visningen med piltastene, og flytt den med Shift og piltastene. Zoom med pluss og minus. Trykk på Home for å tilbakestille kameraet.
toolbar-mounting_calibration = Monterings nullstilling
toolbar-mounting_calibration-pick_method = Velg monteringsmetode
toolbar-mounting_calibration-default = Kropp
toolbar-mounting_calibration-feet = Føtter
toolbar-mounting_calibration-toes = Tær
toolbar-mounting_calibration-fingers = Fingre
toolbar-drift_reset = Avdriftstilbakestilling
toolbar-assigned_trackers =
    { $count ->
    [one] { $count } sporer tilordnet
    *[other] { $count } sporere tilordnet
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] { $count } sporer ikke tilordnet
    *[other] { $count } sporere ikke tilordnet
    }

## Native app
titlebar-restore = Gjenopprett vindu
navbar-checklist = Sjekkliste
navbar-more = Mer
navbar-vr_mode = VR-modus
sidebar-skeleton = 3D-skjelett
sidebar-skeleton-unavailable = Skjelettforhåndsvisning utilgjengelig
sidebar-resize = Endre størrelse på høyre panel
settings-sidebar-resize = Endre størrelse på innstillingsmenyen
proportions-preview-resize = Endre størrelse på 3D-forhåndsvisningen
sidebar-hide = Skjul høyre panel
sidebar-show = Vis høyre panel
bvh-save_path = BVH-filbane
home-connection_group-hid = HID-sporere
home-connection_group-dongle = Dongle #{ $id }
home-no_assigned_trackers-title = Ingen tilordnede sporere
home-no_assigned_trackers-description = Tilordne sporerne dine for å vise dem i denne listen.
tracker-table-column-signal = Ping / signalstyrke
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Ingen nylig radiotelemetri
tracker-continuous_calibration-locked = Kontinuerlig kalibrering låst
tracking_checklist-FIRMWARE_UPDATE = Oppdater sporerfastvare

## Native settings
settings-section-select = Innstillingsseksjon
settings-host-feature_unavailable = { $feature } er utilgjengelig på denne verten.
settings-host-service_unavailable = Denne verten tilbyr ikke en innstillingstjeneste.
settings-profiles-active_badge = Aktiv
settings-profiles-no_active = Ingen aktiv profil
settings-interface-behavior-start_on_boot = Start når jeg logger inn
settings-interface-behavior-performance = Ytelse
settings-interface-behavior-fast_mode = Hurtigmodus
settings-interface-behavior-fast_mode-description = Oppdater sanntidsgrensesnittet oftere.
settings-home-trackers = Vis sporere
settings-home-trackers-assigned = Tilordnede sporere
settings-home-trackers-all = Alle sporere
settings-keybinds-delay_ms = Forsinkelse (millisekunder)
settings-keybinds-edit = Rediger
settings-keybinds-empty = Ingen snarveishandlinger er registrert.
settings-keybinds-record = Registrer snarvei
settings-keybinds-unbound = Ikke bundet
settings-tracking-filtering-description = Balanser redusert skjelving mot sporingsforsinkelse.
settings-tracking-position_constraints = Posisjon og begrensninger
settings-trackers-calibration_group = Magnetometer og kalibrering
settings-trackers-calibration_mode = Kalibreringsmodus
settings-trackers-drift_compensation = Avdriftskompensasjon
settings-value-seconds = { $label } (sekunder)
settings-resets-delays = Forsinkelser for tilbakestilling
settings-resets-delays-description = Tid til å komme i posisjon før hver tilbakestilling.
settings-resets-tap = Trykk for å tilbakestille
settings-resets-tap-description = Aktiver tilbakestillingsbevegelser på støttede sporere.
settings-routing-cell-fixed = Fast
settings-routing-cell-na = I/T
settings-routing-output-driver_short = Driver
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Send hode
settings-osc-vrchat-send_toes = Send tær
settings-osc-vrchat-use_oscquery = Oppdag med OSCQuery
settings-osc-vmc-avatar-pick = Velg avatar (.vrm eller .glb)…
settings-osc-vmc-avatar-clear = Fjern avatar
settings-osc-vmc-avatar-none = Ingen VRM-avatar lastet inn
vrc_config-badge-matches = Samsvarer
vrc_config-badge-muted = Dempet
vrc_config-badge-review = Gjennomgå
vrc_config-empty = Ingen innstillinger å kontrollere.
settings-serial-auto = Auto
settings-serial-baud = { $baud } baud
settings-serial-connect_tracker = Koble til en sporer via USB og velg serieporten dens.
settings-serial-connection_failed = Seriell tilkobling mislyktes
settings-serial-device_disconnected = Den valgte sporeren ble koblet fra.
settings-serial-device_info = Enhetsinfo
settings-serial-factory_reset-confirm = Tilbakestille { $tracker } til fabrikkinnstillinger?
settings-serial-factory_reset-loss = Sporerens Wi-Fi-påloggingsinformasjon og kalibrering blir slettet.
settings-serial-unavailable = Denne verten tilbyr ikke en seriell konsoll.
settings-serial-waiting_output = Venter på seriell utdata.
settings-logs-level-all = Alle nivåer
settings-logs-level-trace = Sporing
settings-logs-matches_empty = Ingen loggoppføringer samsvarer med det valgte nivået.
settings-logs-unavailable = Loggstrømming er ikke tilgjengelig på denne verten.
settings-config-title = Konfigurasjon
settings-config-description = Vis gjeldende konfigurasjon, eller åpne mappen som inneholder filene.
settings-config-inspect = Vis rå JSON
settings-config-refresh = Oppdater rå JSON
settings-config-hide = Skjul JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Vis { -app-name }
tray-quit = Avslutt { -app-name }
tray-tooltip = { -app-name }-server
exit_warning-title = Sporere er fortsatt tilkoblet
exit_warning-description =
    { $count ->
    [one] 1 sporer er fortsatt tilkoblet. Hvis du lukker { -app-name }, stopper sporingen.
    *[other] { $count } sporere er fortsatt tilkoblet. Hvis du lukker { -app-name }, stopper sporingen.
    }
exit_warning-confirm = Avslutt likevel
exit_warning-minimize = Minimer til systemstatusfeltet
exit_warning-cancel = Avbryt
exit_warning-disable = Ikke advar meg igjen når sporere er tilkoblet
settings-continuous_calibration-unavailable = Ikke tilgjengelig
settings-continuous_calibration-use_pose = Bruk stilling
settings-continuous_calibration-reset_pose = Tilbakestill stilling
settings-continuous_calibration-hide_poses = Skjul alternativer for hvilestilling
settings-continuous_calibration-loading = Laster inn innstillinger for kontinuerlig kalibrering…
settings-continuous_calibration-settings_unavailable = Innstillinger for kontinuerlig kalibrering er ikke tilgjengelige.
settings-continuous_calibration-save_error = Kunne ikke lagre innstillingene for kontinuerlig kalibrering.
settings-continuous_calibration-debug-report = Diagnoserapport
settings-continuous_calibration-debug-copied = Kopiert
settings-continuous_calibration-debug-copy_requested = Kopiering forespurt
settings-continuous_calibration-debug-copy_failed = Kunne ikke kopiere. Merk rapporten for å kopiere den manuelt.
settings-continuous_calibration-debug-no_corrections = Ingen sporerkorreksjoner rapportert.
settings-continuous_calibration-recorder-get_into_position = Innta posisjonen
settings-continuous_calibration-recorder-cancelled = Registrering av stilling ble avbrutt.
settings-continuous_calibration-recorder-unavailable = Registrering av stilling er ikke tilgjengelig.
settings-continuous_calibration-recorder-already_running = En registrering av stilling pågår allerede.
settings-continuous_calibration-recorder-start_error = Kunne ikke starte registrering av stilling.
settings-continuous_calibration-recorder-cancel_error = Kunne ikke avbryte registrering av stilling.
tracking_checklist-checking = Kontrollerer sporingsoppsettet…
tracking_checklist-status-checking = Kontrollerer
tracking_checklist-status-clear = Ingen handling nødvendig
tracking_checklist-status-required = Påkrevd
tracking_checklist-status-blocked = Blokkert av et tidligere trinn
tracking_checklist-status-warning = Anbefalt
tracking_checklist-muted_session = Dempet for denne økten
tracking_checklist-muted_permanent = Dempet permanent
tracking_checklist-mute_session = Demp for denne økten
tracking_checklist-mute_permanent = Demp permanent
tracking_checklist-muted_steps = Dempede trinn ({ $count })
tracking_checklist-muted_empty = Ingen dempede trinn.
tracking_checklist-permanent_unavailable = Permanent demping er ikke tilgjengelig. Øktdemping varer til økten avsluttes.
tracking_checklist-error-open_network = Kunne ikke åpne nettverksinnstillingene.
tracking_checklist-error-run_action = Kunne ikke utføre denne handlingen.
tracking_checklist-error-save_mute = Kunne ikke lagre dempingen for sjekklisten.
vr_mode-unavailable_count = Ikke tilgjengelig: { $count }
vr_mode-status_summary = Statussammendrag for sporere
onboarding-assign_trackers-update_error = Kunne ikke oppdatere sporertilordningene.
onboarding-assign_trackers-stale = Sporeren eller den aktive profilen ble endret. Velg sporeren på nytt.
onboarding-assign_trackers-replace_title = Erstatte sporeren som er tilordnet { $part }?
onboarding-assign_trackers-replace_desc = { $tracker } vil ikke lenger være tilordnet.
onboarding-assign_trackers-replace_confirm = Erstatt sporer
onboarding-assign_trackers-changed = Den tilordnede sporeren ble endret. Velg kroppsdelen på nytt.
onboarding-assign_trackers-reset_desc = Tilordningen for alle tilordnede sporere blir fjernet.
onboarding-save_error = Kunne ikke lagre oppsettet. Prøv igjen.
onboarding-confirm_error = Kunne ikke åpne bekreftelsen for oppsettet.
onboarding-wifi-unavailable = Wi-Fi-konfigurasjon via USB er ikke tilgjengelig i denne økten.
onboarding-wifi-generic_error = Kunne ikke konfigurere sporeren via USB.
onboarding-wifi-password_min = Skriv inn minst 8 byte, eller la passordet stå tomt for et åpent nettverk.
calibration-unit-metric = Metrisk (cm)
calibration-unit-imperial = Imperisk (ft, in)
calibration-height-measure_vr = Mål i VR
calibration-height-measured = Høyden er målt og tatt i bruk.
calibration-height-no_progress = Høydekalibrering ble forespurt. Ingen sanntidsfremdrift er rapportert.
calibration-height-manual = Skriv inn høyde manuelt
calibration-height-feet = Fot
calibration-height-inches = Tommer
calibration-height-cm = Centimeter
calibration-height-apply = Bruk høyde
calibration-height-unavailable = Bruk av manuelt angitt høyde er ikke tilgjengelig i denne økten.
calibration-height-devices_required = For å måle høyden din i VR må du koble til et hodesett og minst én kontroller med posisjonssporing.
calibration-height-replace_title = Erstatte egendefinerte kroppsproporsjoner?
calibration-height-replace_desc = Skalering etter høyde erstatter dine egendefinerte beinlengder med høydebaserte proporsjoner.
calibration-height-replace_confirm = Erstatt proporsjoner
calibration-height-apply_error = Kunne ikke bruke høyden din.
calibration-height-start_error = Kunne ikke starte høydekalibrering.
calibration-height-cancel_error = Kunne ikke avbryte høydekalibrering.
calibration-height-standing = Kroppshøyde i stående stilling
calibration-height-eye = Øyehøyde i stående stilling
calibration-height-estimated = Anslått
calibration-height-manual_source = Angitt manuelt
calibration-height-measured_source = Målt i VR
calibration-height-unknown = Ukjent kilde
calibration-height-from_skeleton = Fra skjelett
calibration-height-tip = Justeringer lagres automatisk. Beinlengdene endres først når du skalerer på nytt.
calibration-height-clear = Fjern stående kroppshøyde
calibration-height-save = Lagre vist verdi
calibration-height-scale_standing = Skaler etter stående kroppshøyde
calibration-height-scale_eye = Skaler etter øyehøyde
calibration-height-scale_warning = Beinlengdene tilbakestilles ut fra kroppshøyden din i stående stilling. Målte og manuelt angitte øyehøyder endres ikke.
calibration-height-reset_title = Tilbakestille beinlengdene?
calibration-height-eye_saved = Øyehøyden er målt. Beinlengdene er uendret.
calibration-height-skeleton = Skjelettets høyde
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
calibration-height-adopt_skeleton_eye = Bruk skjelettets øyehøyde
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
calibration-autobone-keep_skeleton = Behold skjelettets høyde
calibration-autobone-keep_desc = Slå av dette for å anslå øyehøyden ut fra bevegelsene dine. Kroppshøyden din i stående stilling endres ikke.
calibration-autobone-eye_updated = Når du velger «Bruk proporsjoner», lagres en anslått øyehøyde på { $heightCm } cm.
calibration-autobone-eye_fallback = Det var for lite bevegelse til å anslå øyehøyden, så den er uendret.
calibration-proportions-grouped = Gruppert / forholdstall
calibration-proportions-precise = Nøyaktige lengder
calibration-proportions-adjust_ratios = Juster forholdstall: { $group }
calibration-proportions-ratios_desc = Endring av et forholdstall omfordeler de andre lengdene i denne gruppen uten å endre den totale lengden.
calibration-proportions-reset_title = Tilbakestille kroppsproporsjoner?
calibration-proportions-reset_desc = Dine egendefinerte beinlengder blir erstattet av standardverdiene for den angitte høyden din.
calibration-proportions-reset_button = Tilbakestill til standard…
calibration-proportions-import = Importer JSON…
calibration-proportions-export = Eksporter JSON…
calibration-proportions-empty = Ingen kroppsmål er rapportert for den aktive profilen.
calibration-proportions-grouped_hint = Juster den totale lengden på en gruppe eller hvordan de enkelte delene er fordelt.
calibration-proportions-precise_hint = Skriv inn individuelle mål i centimeter.
calibration-proportions-editing_unavailable = Redigering av mål er ikke tilgjengelig i denne økten.
calibration-proportions-save_error = Kunne ikke lagre dette målet.
calibration-proportions-reset_error = Kunne ikke tilbakestille kroppsproporsjonene.
calibration-proportions-import_error = Kunne ikke importere body-proportions.json.
calibration-proportions-export_error = Kunne ikke eksportere body-proportions.json.
calibration-proportions-export_title = Eksporter kroppsproporsjoner
calibration-proportions-export_format = Eksportformat
calibration-proportions-export_format_current = Nåværende skjelett
calibration-proportions-export_format_v21 = v21 (eldre)
calibration-proportions-export_saved = Lagret i { $path }.
calibration-proportions-import_applied = Kroppsproporsjoner brukt.
calibration-proportions-import_converted = Kroppsproporsjonene er konvertert og brukt. Eldre forskyvninger for hode, kontrollere og trackere har ingen tilsvarende verdier; geometrien til det nåværende skjelettet brukes i stedet.
calibration-proportions-export_v21_note = v21 slår sammen midjesegmenter og ankelhøyde til de eldre lengdene. Separate midjeforhold og anklenes dreiepunkter bevares ikke.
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
calibration-autobone-unavailable_desc = Kompatibilitetslaget for fase 1 av serveromskrivingen kan rapportere om AutoBone er tilgjengelig, men det kjører ikke AutoBone. Stillingsopptak og full optimalisering over flere epoker er planlagt for fase 2.
calibration-autobone-alternative = Skaler skjelettet ved hjelp av høyden din, eller juster individuelle mål manuelt.
calibration-autobone-scaled = Skalerte proporsjoner
calibration-autobone-readiness-title = Klarstatus for sporere
calibration-autobone-intro = Hvis knærne peker feil vei, kalibrer monteringen først. Feil høyde kan påvirke anslagene.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Alle nødvendige sporere sender data og er klare for opptak.
calibration-autobone-readiness-not_ready = AutoBone krever et aktivt VR-hodesett eller en hodesporer (Driver / OSC), en overkroppssporer og sporere for både lår og legger. VMC-skjeletter er utelatt.
calibration-autobone-readiness-head_pos = Hodeposisjon
calibration-autobone-readiness-head_rot = Hoderotasjon
calibration-autobone-readiness-torso = Overkroppssporer
calibration-autobone-readiness-legs = Lår og legger
calibration-autobone-readiness-paused = Gjenoppta sporingen før du starter AutoBone.
calibration-autobone-readiness-busy = Vent til høyde- eller monteringskalibreringen er ferdig først.
calibration-autobone-preserve_height-label = Behold nåværende stående høyde
calibration-autobone-preserve_height-desc = Holder den angitte høyden din fast som standard. Slå av for å la AutoBone også estimere høyden når den registrerte bevegelsen gir tilstrekkelig sterke begrensninger.
calibration-autobone-guide-title = Opptakstrinn (40 sekunder)
calibration-autobone-guide-step_1 = 1. Stå oppreist og se rett frem i 4 sekunder.
calibration-autobone-guide-step_2 = 2. Hold begge føttene flatt på gulvet. Ta en lett knebøy, strekk hånden mot ett kne om gangen og ta en ny knebøy.
calibration-autobone-guide-step_3 = 3. Gå tilbake til utgangsstillingen og stå stille til tiden er ute.
calibration-autobone-start = Start opptak
calibration-autobone-recording-title = Tar opp bevegelse
calibration-autobone-cue-timer = { $seconds } s igjen
calibration-autobone-recording-knees = Ta to knebøy så dypt som det føles behagelig. Reis deg opp etter hver.
calibration-autobone-recording-left = Vri deg litt mot venstre og strekk hånden mot venstre kne. Rett deg opp igjen.
calibration-autobone-recording-right = Vri deg litt mot høyre og strekk hånden mot høyre kne. Rett deg opp igjen.
calibration-autobone-recording-lower = Senk hoftene litt mer hvis det er behagelig, og rett deg opp.
calibration-autobone-recording-repeat = Ta to lette knebøy til. Hold hælene i gulvet.
calibration-autobone-recording-return = Gå tilbake til utgangsstillingen nå. Stå stille selv om du avslutter tidlig.
calibration-autobone-recording-phase-startNeutral = Stå oppreist og se rett frem.
calibration-autobone-recording-phase-endNeutral = Gå tilbake til nøytral stilling og hold deg i ro…
calibration-autobone-recording-timer = { $elapsed } / { $total } s
calibration-autobone-recording-frames = { $frames } synkroniserte bilderammer
calibration-autobone-recording-coverage = Hode ΔY { $hmdCm } cm · Knebøy { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Avslutt tidlig
calibration-autobone-processing-title = Optimaliserer kroppsproporsjoner
calibration-autobone-processing-step = Iterasjon { $step } / { $total } · Ankel-RMS { $rmsCm } cm
calibration-autobone-review-title = Se gjennom AutoBone-estimater
calibration-autobone-review-weak = Noen lengder bygger på vanlige proporsjoner eller har nådd en grense. Ser de feil ut, sjekk høyde og montering og ta opp på nytt.
calibration-autobone-review-subtitle = Mindre glidning tyder på bedre tilpasning til dette opptaket. Sjekk lengdene før du tar dem i bruk. Profilen er uendret.
calibration-autobone-review-contact = De beregnede ankelposisjonene varierte. Hvis føttene sto på samme sted, kan du sjekke de nye lengdene og ta dem i bruk. Hvis du tok et skritt, ta opp på nytt.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Ren FK-fotglidning (dette opptaket)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Estimert ankelforskyvning (modell med fast ankelhøyde)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Opptaksdekning
calibration-autobone-metric-samples-value = { $usable } / { $total } bilderammer · { $bands } ryggradssegmenter
calibration-autobone-height-updated = Estimert stående høyde: { $heightCm } cm (lagres når du velger Bruk).
calibration-autobone-height-fallback = Stående høyde ble holdt uendret fordi dette opptaket ikke ga sterke nok begrensninger for øyehøyde.
calibration-autobone-support-dataDriven = Datadrevet
calibration-autobone-support-bandCoupled = Segmentkoblet
calibration-autobone-support-priorGuided = Prior-veiledet
calibration-autobone-support-clamped = Begrenset
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Bruk proporsjoner
calibration-autobone-redo = Ta opp på nytt
calibration-autobone-discard = Forkast
calibration-autobone-applied = AutoBone-proporsjoner ble brukt på profilen din.
calibration-autobone-retry = Prøv på nytt
calibration-autobone-dismiss = Avvis
calibration-autobone-action_error = Kunne ikke fullføre AutoBone-handlingen.
calibration-autobone-failure-title = AutoBone kunne ikke fullføres
calibration-autobone-failure-WorkerUnavailable = AutoBone-bakgrunnsprosessen er utilgjengelig.
calibration-autobone-failure-MissingTrackers = Nødvendige hode-, overkropps- eller beinsporere sluttet å sende data under opptaket.
calibration-autobone-failure-InterruptedByReset = Opptaket ble avbrutt av en skjelett-tilbakestilling.
calibration-autobone-failure-InterruptedByPause = Opptaket ble avbrutt fordi sporingen ble satt på pause.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone ble avbrutt fordi profilinnstillinger eller tilordninger ble endret.
calibration-autobone-failure-SourceChanged = Én eller flere sporerkilder ble endret eller koblet til på nytt under opptaket.
calibration-autobone-failure-HmdTrackingUnstable = Sporingen av hodesettet hoppet uventet; kontroller sporingsstabiliteten og prøv på nytt.
calibration-autobone-failure-InsufficientData = Det ble ikke samlet inn nok synkroniserte bilderammer.
calibration-autobone-failure-InsufficientMovement = Det ble ikke registrert nok knebøy, bøyning i knærne eller bevegelse i overkroppen.
calibration-autobone-failure-HighResidual = De nye lengdene ga ikke god nok forbedring i tilpasningen til opptaket. Sjekk høyden du har oppgitt, og se om stroppene sitter riktig.
calibration-autobone-failure-FkRegression = Ifølge beregningene ville føttene gli mer med de nye lengdene. Sjekk høyden du har oppgitt, og se om stroppene sitter riktig.
calibration-autobone-failure-InfeasibleBounds = Den registrerte geometrien var i konflikt med fysiske knokkelgrenser.
calibration-autobone-failure-NumericalFailure = Optimaliseringen støtte på ustabile numeriske verdier.
calibration-autobone-failure-Cancelled = AutoBone-kalibreringen ble avbrutt.
calibration-autobone-failure-WorkerFailed = AutoBone-bakgrunnsprosessen feilet uventet.
calibration-mounting-blocker-full_reset = Stå oppreist, se rett frem og kjør en full tilbakestilling før du starter monteringskalibrering.
calibration-mounting-blocker-no_trackers = Koble til og tilordne minst én aktiv sporer før du kalibrerer montering.
calibration-mounting-blocker-positional_head = Skrittmontering krever et hodesett eller en hodesporer med posisjonssporing.
calibration-mounting-auto_hint = Start nedtellingen og hold stillingen til den er ferdig.
calibration-mounting-fingers = Hold håndleddene rette og strekk ut fingrene i forlengelsen av underarmene.
calibration-mounting-toes = Hold tærne flatt mot gulvet uten å krumme dem.
glove_calibration-title = Hanskekalibrering
glove_calibration-prepare = Utfør først en full tilbakestilling og kalibrer monteringen av fingersporerne. Begge trinnene nedenfor gjelder alle hender som spores.
glove_calibration-trackers = Koble til en håndleddssporer og minst én fingersporer på samme hånd. Sjekk tilordningene og sporingsstatusen for sporerne.
glove_calibration-open-hint = 1 av 2. Åpne hendene og strekk ut fingrene. Hold hendene i ro til nedtellingen er ferdig.
glove_calibration-open = Registrer åpne hender
glove_calibration-fist-hint = 2 av 2. Knytt hendene og hold dem knyttet til nedtellingen er ferdig. Da lagres kalibreringen.
glove_calibration-fist = Registrer knyttede hender og lagre
glove_calibration-clear-hint = Vil du slette den lagrede hanskekalibreringen for begge hender i denne profilen? Du må registrere begge stillingene på nytt.
glove_calibration-clear = Slett kalibrering
glove_calibration-cleared = Hanskekalibreringen er slettet.
glove_calibration-saved = Hanskekalibreringen er tatt i bruk. Midlertidige sporere beholder den bare i denne økten.
glove_calibration-recapture = Registrer de åpne hendene på nytt. Bruk de samme sporerne i begge stillingene.
glove_calibration-bend = Du bøyde ikke fingrene nok. Knytt hendene hardere og prøv igjen.
calibration-mounting-front = Forfra
calibration-mounting-side = Fra siden
calibration-mounting-feet_detail = Føtter på nært hold
calibration-mounting-alignment = Se rett frem. Hold hoftebreddes avstand mellom føttene og samme avstand mellom knærne. La knærne peke i samme retning som tærne.
calibration-mounting-live = Din stilling
calibration-mounting-step_hint = Stå i ro og se rett frem før du starter. Ta ett skritt rett frem, stopp og hold deg i ro mens sporerretningene beregnes.
calibration-mounting-step_start = Start skrittmontering
calibration-mounting-step_canceled = Skrittmontering ble avbrutt.
calibration-mounting-step_no_progress = Skrittmontering ble forespurt. Ingen sanntidsfremdrift er rapportert.
calibration-mounting-manual-no_orientation = Ingen retning rapportert
calibration-mounting-manual-hint = Bruk piltastene når en retning er i fokus, eller skriv inn en egendefinert vinkel.
calibration-mounting-manual-gamepad_hint = Bruk piltastene eller styrekorset for å velge en retning. Bekreft for å bruke.
calibration-mounting-manual-custom_yaw = Egendefinert yaw (grader)
calibration-mounting-manual-apply = Bruk retning
calibration-mounting-manual-keep = Behold denne retningen ved kalibrering med positur eller skritt
calibration-mounting-manual-fixed = Fast retning
calibration-mounting-manual-unfixed = Ikke låst
calibration-mounting-manual-fixed_hint = Positur- og skrittkalibrering hopper over denne trackeren.
calibration-mounting-manual-unfixed_hint = Positur- eller skrittkalibrering kan oppdatere denne retningen.
calibration-mounting-manual-assign_first = Tilordne denne trackeren til en kroppsdel for å redigere monteringen.
calibration-mounting-manual-lock_current = Lås gjeldende retning
calibration-mounting-manual-unlock = Frigi låst retning
calibration-mounting-manual-unavailable = Endringer i monteringsretning er ikke tilgjengelige i denne økten.
calibration-mounting-manual-save_error = Kunne ikke lagre monteringsretningen.
calibration-mounting-select_error = Kunne ikke velge monteringsmetode.
tracker-detail-unavailable = Sporeren er ikke lenger tilgjengelig
tracker-detail-hardware_radio = Maskinvare og radio
tracker-detail-voltage = Batterispenning
tracker-detail-charging = Lader
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Aktiver bruk av magnetometer i sporerinnstillingene først.
tracker-detail-save_offset = Lagre forskyvning
tracker-detail-forget_unavailable = Å glemme Wi-Fi-enheter er ikke tilgjengelig.
tracker-detail-extra_unavailable = Flere sporerkontroller er ikke tilgjengelige.
tracker-detail-info_error = Kunne ikke laste inn sporerinformasjon.
tracker-detail-telemetry_error = Kunne ikke laste inn sporertelemetri.
dongle-detail-unavailable = Dongelen er ikke lenger tilgjengelig
dongle-detail-save_name = Lagre navn
dongle-detail-rename_unavailable = Endring av navn på denne dongelen er ikke tilgjengelig.
dongle-detail-info_error = Kunne ikke laste inn dongelinformasjon.
dongle-detail-paired_unavailable = Detaljer om sammenkoblede sporere er ikke tilgjengelige.
dongle-detail-telemetry_error = Kunne ikke laste inn mottakertelemetri.
dongle-detail-tracker_details = Sporerdetaljer
firmware-update-title = Fastvareoppdatering
firmware-update-description = Oppdater kompatible sporere via Wi-Fi eller USB. Hold dem slått på og tilkoblet til oppdateringen er fullført.
firmware-update-unavailable = Fastvareoppdateringer er ikke tilgjengelige på denne verten.
firmware-update-available = Tilgjengelige oppdateringer
firmware-update-checking = Ser etter kompatible utgivelser for tilkoblede sporere…
firmware-update-none = Ingen kompatible oppdateringer er tilgjengelige for tilkoblede sporere.
firmware-update-local_file = Velg lokal fastvare (.bin)…
firmware-update-local_selected = Valgt bildefil: { $name }
firmware-update-unknown_version = Ukjent versjon
firmware-update-version_change = { $current } til { $available }
firmware-update-queue_selected = Legg valgte oppdateringer i kø
firmware-update-queue_title = Oppdateringskø
firmware-update-retry = Prøv på nytt
firmware-transport-ota = ESP OTA (TCP-port { $port })
firmware-transport-serial = Seriell ({ $port })
firmware-stage-queued = I kø
firmware-stage-downloading = Laster ned fastvare
firmware-stage-connecting = Kobler til
firmware-stage-authenticating = Autentiserer
firmware-stage-waiting-for-bootloader = Venter på oppstartslaster
firmware-stage-uploading = Laster opp
firmware-stage-verifying = Verifiserer fastvare
firmware-stage-rebooting = Starter sporeren på nytt
firmware-stage-provisioning = Konfigurerer Wi-Fi
firmware-stage-complete = Fullført
firmware-stage-failed = Mislyktes
firmware-tool-intro = Bygg eller velg fastvare for sporerens kort og IMU, og flash den via en støttet tilkobling.
firmware-tool-unavailable = Bygging og flashing av fastvare er ikke tilgjengelig på denne verten.
firmware-tool-step-configure = Konfigurer
firmware-tool-step-build = Bygg
firmware-tool-step-target = Velg enhet
firmware-tool-step-flash = Flash
firmware-tool-current = (gjeldende)
firmware-tool-board_imu = Kort og IMU
firmware-tool-loading_sources = Laster inn fastvarekilder…
firmware-tool-reload_sources = Last inn fastvarekilder på nytt
firmware-tool-no_sources = Ingen fastvarekilder er tilgjengelige.
firmware-tool-choose_source = Velg en fastvarekilde
firmware-tool-choose_board = Velg kort
firmware-tool-choose_imu = Velg en IMU
firmware-tool-build_button = Bygg fastvare
firmware-tool-select_local_bin = Velg lokalt .bin-bilde…
firmware-tool-back_configure = Tilbake til konfigurasjon
firmware-tool-retry_build = Prøv å bygge på nytt
firmware-tool-choose_device = Velg en enhet
firmware-tool-built_image = Bygget bilde: { $label }
firmware-tool-no_targets = Fant ingen kompatible mål. Koble til kortet via USB eller slå på en OTA-kompatibel sporer.
firmware-tool-boot_button_hint = Sett kortet i bootloader-modus ved hjelp av boot-knappen før flashing.
firmware-tool-unknown_board_hint = Kan ikke gjenkjenne korttypen over denne porten. Kontroller at det tilkoblede kortet samsvarer med bildet.
firmware-tool-wifi_after_flash = Konfigurer Wi-Fi etter flashing
firmware-tool-wifi_usb_hint = Påloggingsinformasjonen sendes til sporeren via USB, ikke til byggetjenesten.
firmware-tool-keep_powered = Hold enheten slått på og tilkoblet under flashing.
firmware-tool-change_config = Endre konfigurasjon
firmware-tool-flash_wifi = Flash via Wi-Fi
firmware-tool-flash_usb = Flash via USB
firmware-tool-retry_flash = Prøv flashing på nytt
firmware-tool-build_another = Bygg et annet bilde

# Diagnostic charts

charts-history_window = Historikkvindu
charts-now = Nå
charts-no_samples = Ingen målinger i dette vinduet
charts-latest_samples = Siste målinger
charts-seconds_ago = { $seconds } s siden
charts-telemetry_unavailable = Sanntidstelemetri er utilgjengelig
charts-telemetry_waiting = Venter på telemetri fra sporer
charts-receiver_unavailable = Mottakertelemetri er utilgjengelig
charts-receiver_waiting = Venter på telemetri fra mottaker
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Gyroskop / magnetometer
charts-radio_rssi_loss = Radio-RSSI / pakketap
charts-min_max = Min/Maks
charts-series_loss = Pakketap
charts-column_gap = Opphold
charts-packet_gaps = Pakkeopphold og -tap
charts-no_receiver_history = Ingen mottakerhistorikk
charts-no_gaps = Ingen observerte opphold i dette vinduet
charts-gaps_summary =
    { $count ->
    [one] 1 opphold i dette vinduet · Korte stolper: forsinket · Høye stolper: tapt
    *[other] { $count } opphold i dette vinduet · Korte stolper: forsinket · Høye stolper: tapt
    }
charts-packets_dropped = { $count } tapt
charts-no_confirmed_loss = intet bekreftet pakketap
charts-gap_timeline_label = Tidslinje for pakkeopphold. Bruk piltastene for å inspisere hendelser.
charts-observed_outage = observert brudd
tracker-detail-assign_error = Kunne ikke endre tilordningen av sporeren.
tracker-detail-mag_error = Kunne ikke endre bruk av magnetometer.
tracker-detail-offset_error = Kunne ikke lagre beinforskyvningen.
tracker-detail-forget_error = Kunne ikke glemme Wi-Fi-sporeren.
tracker-detail-mag_unsupported = Denne sporeren har ikke magnetometer.
dongle-detail-rename_error = Kunne ikke gi dongelen nytt navn.
calibration-mounting-calibrate_error = Kunne ikke kalibrere montering.
calibration-mounting-full_reset_error = Kunne ikke kjøre full tilbakestilling.
calibration-mounting-countdown = Nedtelling for montering
calibration-mounting-stand_upright_hint = Stå oppreist og se rett frem før du trykker.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Tilbakestill til standard
preview-enable_render = Aktiver gjengivelse
preview-hidden_click_to_enable = Klikk for å aktivere 3D-forhåndsvisning på nytt
tracker-rotation-raw = Rå rotasjon
tracker-rotation-output = Utgående rotasjon
tracker-settings-model_preview-hide = Skjul
tracker-settings-model_preview-show = Vis 3D-forhåndsvisning
widget-skeleton_visualizer-pause = Pause
widget-skeleton_visualizer-resume = Fortsett
onboarding-assign_trackers-undo = Angre
onboarding-assign_trackers-reset_confirm_count = Tilordningen for alle { $count } sporere blir fjernet. Du kan angre dette rett etterpå.
onboarding-assign_trackers-reset_undone = Tidligere tilordninger gjenopprettet.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Importer fra SlimeVR
official-import-description = Importer kroppsproporsjoner, sporertilordninger, monteringsretninger, innstillingen for kontinuerlig kalibrering og OSC/VMC-utganger. Velg vrconfig.yml for SlimeVR v21 (frittstående eller Steam) eller innstillingsmappen med global.json for frittstående v22.
official-import-rescan = Skann på nytt
official-import-choose_file = Velg fil…
official-import-file_too_large = Den valgte konfigurasjonsfilen er for stor til å leses.…
official-import-mode-new_profile = Importer til en ny profil
official-import-mode-new_profile_desc = Opprett og bytt til en egen importert profil i stedet for å overskrive den aktive profilen din.
official-import-profile_name = Navn på ny profil
official-import-profile_name_placeholder = importert
official-import-detected_heading = Oppdagede SlimeVR-installasjoner
official-import-detected_scanning = Skanner standard SlimeVR-konfigurasjonsmapper…
official-import-detected_empty = Fant ingen SlimeVR-konfigurasjonsmapper på standardplasseringene. Velg en vrconfig.yml- eller v22 JSON-fil, eller skriv inn en mappesti nedenfor.
official-import-badge-classic = vrconfig.yml (format { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Importer
official-import-path_placeholder = Sti til vrconfig.yml eller SlimeVR v22-konfigurasjonsmappe…
official-import-import_path = Importer sti
official-import-summary-height = Høyde { $heightCm } cm ({ $bones } tilpassede bein)
official-import-summary-bones_only = { $bones } tilpassede bein
official-import-summary-trackers = { $assigned }/{ $total } sporere tilordnet
official-import-result-title = Importert til innstillinger «{ $settingsProfile }» og bruker «{ $userProfile }»
official-import-serial-autoscroll = Autorulling
official-import-serial-copy = Kopier
official-import-serial-copied = Kopiert
official-import-serial-set_wifi = Angi Wi-Fi…
official-import-serial-wifi_title = Konfigurer Wi-Fi på sporer
official-import-serial-wifi_desc = Send Wi-Fi-påloggingsinformasjon over USB-serieport til den tilkoblede ESP-sporeren.
official-import-serial-wifi_ssid = Nettverks-SSID
official-import-serial-wifi_password = Passord

# First-close tray choice & desktop preferences
tray_first_close-title = Lukke { -app-name }?
tray_first_close-description = Velg hva som skjer når du lukker { -app-name }-vinduet. Du kan endre dette senere under Innstillinger → Oppførsel → Lukkeatferd.
tray_first_close-minimize = Minimer til systemstatusfeltet
tray_first_close-quit = Avslutt { -app-name }
tray_first_close-remember = Husk valget mitt
settings-interface-behavior-close_behavior = Lukkeatferd
settings-interface-behavior-close_behavior-description = Velg hva som skal skje når du klikker på lukkeknappen i hovedvinduet.
settings-interface-behavior-close_behavior-ask = Spør hver gang
settings-interface-behavior-close_behavior-minimize = Minimer til systemstatusfeltet
settings-interface-behavior-close_behavior-quit = Avslutt direkte
settings-sidebar-about = Om
settings-sidebar-about_updates = Om og oppdateringer
settings-about-description = Prosjektdetaljer, appoppdateringer, byggmetadata, ansvarsfraskrivelse og lisenser.
settings-about-project = Prosjekt
settings-about-source = Kildekode for { -app-name }
settings-about-releases = Apputgivelser
settings-about-firmware = SlimeNRF-fastvare
settings-about-tracker_source = Kildekode for sporeren
settings-about-receiver_source = Kildekode for mottakeren
settings-about-firmware_releases = Fastvareutgivelser
settings-about-link_failed = Kan ikke åpne lenken. Kopier adressen i stedet.
settings-about-build_time = Byggetidspunkt
settings-about-git_sha = Bygg-commit (SHA)
settings-about-disclaimer-title = Ansvarsfraskrivelse
settings-about-disclaimer-body = { -app-name } er en tredjepartsversjon av SlimeVR Server som er omskrevet, endret og utgitt under et annet navn. Denne versjonen er ikke tilknyttet SlimeVR og er verken godkjent eller støttet av SlimeVR. SlimeVR er ikke ansvarlig for problemer med denne versjonen. Meld dem til dette prosjektet. Alle navn og varemerker tilhører sine respektive eiere.
settings-interface-behavior-gamepad_navigation = Spillkontrollernavigasjon
settings-interface-behavior-gamepad_navigation-description = Tillat at tilkoblede spillkontrollere brukes til å navigere i { -app-name }-grensesnittet.
settings-sidebar-maintenance = Vedlikehold av tillegg
settings-maintenance-description = Administrer SteamVR-drivere, snarveier på kontrollere og vedlikeholdsverktøy.
settings-maintenance-driver-title = SteamVR OpenVR-driver
settings-maintenance-driver-update_failed_title = Registrering av SteamVR OpenVR-driver mislyktes
settings-maintenance-driver-update_running = Lukk SteamVR og velg «{ firmware_tool-retry }» for å installere riktig versjon av { -app-name }-driveren.
settings-maintenance-driver-update_missing = Fant ikke SteamVR-konfigurasjonen. Start SteamVR én gang, lukk det igjen og velg «{ firmware_tool-retry }» slik at { -app-name } kan registrere driveren.
settings-maintenance-driver-update_failed = { -app-name } kunne ikke oppdatere SteamVR-driveren.
settings-maintenance-driver-update_ignore = Ignorer
settings-maintenance-driver-update_ignore_hint = Hvis du ikke trenger SteamVR akkurat nå (for eksempel ved bruk av OSC med et frittstående hodesett), velg «{ settings-maintenance-driver-update_ignore }» for å hoppe over driverregistreringen. Du kan registrere manuelt senere under { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Administrer den inkluderte { -bundled-driver-name }-driveren og bytt mellom { -bundled-driver-name } og SlimeVR-driveren uten administratorrettigheter.
settings-maintenance-steamvr-runtime = SteamVR-kjøretid
settings-maintenance-driver-rust = Inkludert driver ({ -bundled-driver-name })
settings-maintenance-driver-official = SlimeVR-driver
settings-maintenance-driver-conflict = Både { -bundled-driver-name } og SlimeVR-driveren er aktivert. Bytt til én av dem for å unngå dupliserte virtuelle sporere.
settings-maintenance-driver-actions = Driverhandlinger
settings-maintenance-driver-actions-description = Endringer trer i kraft etter at SteamVR er startet på nytt hvis det kjører nå.
settings-maintenance-driver-register = Registrer og aktiver
settings-maintenance-driver-unregister = Avregistrer
settings-maintenance-driver-registered = Registrert
settings-maintenance-driver-version_bundled = Inkludert v{ $version }
settings-maintenance-driver-version_mismatch = Registrert v{ $registered } · Inkludert v{ $bundled }
settings-maintenance-driver-register_only = Registrer
settings-maintenance-driver-flatpak = Driveren registreres ved oppstart for både Steam installert direkte og Steam via Flatpak. Avregistrer for å stoppe automatisk registrering. Registrer på nytt for å slå den på igjen.
settings-maintenance-driver-possible_conflict = Både { -bundled-driver-name } og SlimeVR-driveren er registrert. Aktiver bare én av dem i SteamVR for å unngå dupliserte sporere.
settings-maintenance-driver-switch_rust = Bruk { -bundled-driver-name }
settings-maintenance-driver-switch_official = Bytt til SlimeVR
settings-maintenance-state-running = Kjører
settings-maintenance-state-not_running = Kjører ikke
settings-maintenance-state-enabled = Aktivert
settings-maintenance-state-disabled = Deaktivert
settings-maintenance-state-blocked = Blokkert
settings-maintenance-state-not_installed = Ikke installert
settings-maintenance-bindings-title = Snarveier på SteamVR-kontrollere
settings-maintenance-bindings-status = Snarveitjeneste
settings-maintenance-bindings-autostart = Aktiver automatisk når SteamVR starter
settings-maintenance-bindings-autostart-description = Velg { -app-name } under kontrollerbindinger i SteamVR for å tilordne knapper til nullstilling, monteringskalibrering og midlertidig stans av sporing.
settings-maintenance-bindings-actions = Avansert diagnostikk
settings-maintenance-bindings-start = Start
settings-maintenance-bindings-stop = Stopp
settings-maintenance-bindings-restart = Start på nytt
settings-maintenance-bindings-disable = Deaktiver
settings-maintenance-bindings-state-running = Kjører
settings-maintenance-bindings-state-waiting_for_steamvr = Venter på SteamVR
settings-maintenance-bindings-state-stopped = Stoppet
settings-maintenance-bindings-state-disabled = Deaktivert
settings-maintenance-bindings-state-failed = Mislyktes
settings-maintenance-bindings-retry-paused = De automatiske forsøkene har stoppet. Start snarveitjenesten eller SteamVR på nytt for å prøve igjen.
settings-maintenance-bindings-unresponsive = OpenVR svarer ikke. Hvis problemet vedvarer, starter du { -app-name } på nytt.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR kjører ikke. Snarveiene aktiveres automatisk når SteamVR starter.
settings-maintenance-bindings-feedback-steamvr_required = Start SteamVR først for å aktivere snarveiene manuelt.
settings-maintenance-tools-title = Verktøy for systemvedlikehold
settings-maintenance-tools-description = Unntak i Windows-brannmuren og ESP USB-til-serieport-drivere krever administratorrettigheter og kjøres i et eget synlig konsollvindu for å unngå stille rettighetsheving og falske positiver fra antivirus.
settings-maintenance-tools-external = Eksterne verktøy
settings-maintenance-tools-external-description = Start den inkluderte interaktive verktøykonsollen eller åpne programmappen.
settings-maintenance-tools-open_script = Åpne verktøykonsoll
settings-maintenance-tools-open_app_dir = Åpne programmappe
settings-maintenance-backup-title = Sikkerhetskopiering og gjenoppretting
settings-maintenance-backup-mobile_title = Sikkerhetskopi av konfigurasjon
settings-maintenance-backup-description = Eksporter profiler, sporer-tilordninger og appinnstillinger til et flyttbart .zip-arkiv, eller gjenopprett en tidligere sikkerhetskopi.
settings-maintenance-backup-mobile_description = Gjenopprett profiler, sporer-tilordninger og appinnstillinger fra en flyttbar .zip-sikkerhetskopi opprettet på datamaskinen.
settings-maintenance-backup-include_media = Inkluder VRM-modeller og egendefinerte lyder
settings-maintenance-backup-include_media-description = Legg til lagrede VRM-avatarer og egendefinerte lydfiler i sikkerhetskopiarkivet (øker filstørrelsen).
settings-maintenance-backup-actions = Konfigurasjonsarkiv
settings-maintenance-backup-actions-description = Ved gjenoppretting av en sikkerhetskopi lagres det først automatisk en sikkerhetskopi av gjeldende innstillinger.
settings-maintenance-backup-export = Eksporter sikkerhetskopi (.zip)
settings-maintenance-backup-import = Importer sikkerhetskopi (.zip)
settings-maintenance-backup-save_title = Eksporter konfigurasjonssikkerhetskopi
settings-maintenance-backup-open_title = Importer konfigurasjonssikkerhetskopi
settings-maintenance-backup-filter = Konfigurasjonssikkerhetskopi (.zip)
settings-maintenance-backup-too_large = Valgt sikkerhetskopi overskrider grensen på { $maxMb } MB.
settings-maintenance-backup-exported = Eksporterte { $files } fil(er) til { $path }.
settings-maintenance-backup-exported_count = Eksporterte konfigurasjonssikkerhetskopi ({ $files } fil(er)).
settings-maintenance-backup-import-confirm_title = Gjenopprette konfigurasjonssikkerhetskopi?
settings-maintenance-backup-import-confirm_body = Denne sikkerhetskopien ble opprettet { $date } ({ -app-name } { $version }) og inneholder { $files } fil(er) ({ $media } mediefil(er)). Gjeldende innstillinger sikkerhetskopieres automatisk før gjenoppretting.
settings-maintenance-backup-import-confirm_action = Gjenopprett sikkerhetskopi
settings-maintenance-backup-import-cancel = Avbryt
settings-maintenance-backup-imported = Gjenopprettet { $files } fil(er) fra sikkerhetskopien. En sikkerhetskopi av dine tidligere innstillinger ble lagret automatisk.
settings-maintenance-backup-imported_partial = Gjenopprettet { $files } fil(er) fra sikkerhetskopien, men enkelte lokale applagringsoppføringer kunne ikke gjenopprettes: { $error }. En sikkerhetskopi av dine tidligere innstillinger ble lagret automatisk.
settings-maintenance-unregister_all-title = Avregistrer alle systemintegrasjoner
settings-maintenance-unregister_all-description = Forbered denne installasjonen på fjerning ved å avregistrere SteamVR-driveren, deaktivere automatisk start med SteamVR, slå av Start ved innlogging og rydde opp Flatpak-vertsbrofiler når det er trygt. Kalibreringen, profilene og brukerdataene dine slettes aldri.
settings-maintenance-unregister_all-description_login_only = Forbered denne installasjonen på fjerning ved å slå av Start ved innlogging. Kalibreringen, profilene og brukerdataene dine slettes aldri.
settings-maintenance-unregister_all-field = Opprydding før avinstallering
settings-maintenance-unregister_all-field-description = Fjerner OS- og SteamVR-registreringer mens alle personlige data og profiler forblir intakte.
settings-maintenance-unregister_all-action = Avregistrer alle integrasjoner
settings-maintenance-unregister_all-confirm_title = Avregistrere alle systemintegrasjoner?
settings-maintenance-unregister_all-confirm_body = Dette vil avregistrere SteamVR OpenVR-driveren, deaktivere Start med SteamVR, slå av Start ved innlogging og fjerne Flatpak-vertsbromapper når SteamVR er lukket. Brukerprofilene, kalibreringen og personopplysningene dine forblir urørt.
settings-maintenance-unregister_all-confirm_body_login_only = Dette vil slå av Start ved innlogging. Brukerprofilene, kalibreringen og personopplysningene dine forblir urørt.
settings-maintenance-unregister_all-confirm_action = Avregistrer alle
settings-maintenance-unregister_all-success = Alle systemintegrasjoner er avregistrert. Profilene, kalibreringen og personopplysningene dine ble ikke endret.
settings-maintenance-unregister_all-partial = Noen systemintegrasjoner kunne ikke avregistreres: { $details }. De øvrige trinnene ble fullført, og personopplysningene dine ble ikke endret.
settings-maintenance-unregister_all-failed = Kunne ikke avregistrere systemintegrasjoner: { $details }. Profilene, kalibreringen og personopplysningene dine ble ikke endret.
settings-maintenance-unregister_all-step-driver = SteamVR-driver
settings-maintenance-unregister_all-step-steamvr_autolaunch = Start med SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Start når jeg logger inn
settings-shortcuts-registration_failed = Én eller flere globale hurtigtaster kunne ikke registreres av systemet.
settings-interface-behavior-start_with_steamvr = Start med SteamVR
settings-interface-behavior-start_with_steamvr-description = Registrer { -app-name } som en oppstartsoverlegg-app i SteamVR slik at den starter automatisk når SteamVR starter.
settings-interface-behavior-close_with_steamvr = Lukk med SteamVR
settings-interface-behavior-close_with_steamvr-description = Avslutt { -app-name } automatisk etter at SteamVR lukkes i løpet av en økt.
settings-interface-behavior-steamvr_overlay = SteamVR-overleggsapp
settings-interface-behavior-steamvr_overlay-description = SteamVR-dashbordet viser { -app-name }-vinduet fra skrivebordet.
settings-interface-behavior-steamvr_tracker_alerts = Varsler om frakoblede trackere
settings-interface-behavior-steamvr_tracker_alerts-description = Vis et varsel i VR når en tracker mister forbindelsen eller kobles til igjen.
settings-interface-behavior-steamvr_hid_tracker_alerts = Ta med HID-trackere
settings-interface-behavior-steamvr_low_battery_alerts = Varsler om lavt batterinivå på trackere
settings-interface-behavior-steamvr_calibration_guide = Kalibreringsveiledning i VR
settings-interface-behavior-steamvr_calibration_guide-description = Vis kalibreringstrinnene i hodesettet. Du kan starte kalibreringen fra skrivebordet selv når overleggsappen er slått av.

## Windows installer
installer-group-steamvr = SteamVR-integrasjon:
installer-group-system = Systemvalg (brannmur og ESP krever administratorrettigheter):
installer-task-steamvr_keep = Behold eksisterende SteamVR-driver uendret (trygt mens VR kjører)
installer-task-steamvr_install = Installer / oppdater og aktiver { -bundled-driver-name }-driver (deaktiverer SlimeVR-driveren hvis den finnes)
installer-task-firewall = Legg til / oppdater unntak i Windows-brannmuren
installer-task-esp = Installer USB-drivere for ESP (kun for Wi-Fi-trackere, trengs ikke med mottaker)
installer-uninstall-title = Avinstaller { -app-name }
installer-uninstall-desc = Velg eventuelle ekstra elementer som skal fjernes ved avinstallering av { -app-name }. Innstillingene og kalibreringsdataene dine beholdes som standard.
installer-uninstall-purge-label = Slett alle personlige innstillinger og appdata
installer-uninstall-purge-hint = Fjerner kalibreringsprofiler, kroppsproporsjoner, VRM-modeller, installerte utvidelser og lokale data i:
installer-uninstall-firewall-label = Fjern Windows-brannmurregler for { -app-name }
installer-uninstall-firewall-hint = Krever administratorbekreftelse. Å avslå forespørselen avbryter ikke avinstalleringen.
installer-uninstall-continue = Avinstaller
installer-uninstall-purge-confirm = Er du sikker på at du vil slette alle innstillinger, kalibreringsprofiler, kroppsproporsjoner, VRM-modeller og utvidelser for { -app-name } permanent? Dette kan ikke angres.

## Upstream parity & quality additions
settings-serial-clear_pairing = Tøm paring
settings-serial-clear_pairing-confirm = Tømme paring på { $tracker }?
settings-serial-clear_pairing-loss = Parede tracker-bindinger lagret på denne enheten blir slettet.
home-sort-label = Sorter trackere
home-sort-default = Standard (etter enhet)
home-sort-body_part = Kroppsdel
home-sort-asc = Stigende
home-sort-desc = Synkende
tracker-warmup-label = Termisk beredskap
tracker-warmup-startup_hold-short = Hold stille ({ $secs }s)
tracker-warmup-startup_hold-detail = Hold trackeren stille i { $secs } sekunder til slik at gyroskopets bias kan stabilisere seg etter oppstart.
tracker-warmup-cold_start-short = Kaldstart
tracker-warmup-cold_start-detail = Kaldstart oppdaget. Slå av trackeren, la den varme seg opp til romtemperatur, og slå den på igjen.
tracker-warmup-warming_up-short = Varmer opp ({ $mins }m)
tracker-warmup-warming_up-detail = Temperaturstabilitet er ennå ikke bekreftet (kjørt i { $mins } min). Kun til informasjon; kalibrering venter ikke på dette.
tracker-warmup-stable-short = Temperatur stabil
tracker-warmup-stable-detail = IMU-temperaturen har stabilisert seg (endring < 0,5 °C). Kun til informasjon.
settings-osc-vmc-avatar-add = Legg til VRM
settings-osc-vmc-avatar-remove = Fjern { $name }
settings-interface-appearance-date_format = Datoformat
settings-interface-appearance-date_format-description = Styrer hvordan datoer vises i logger, Om-info og fastvarens byggedatoer.
settings-interface-appearance-date_format-auto = Automatisk ({ $sample })
settings-interface-sounds-custom_title = Egendefinerte tilbakemeldingslyder
settings-interface-sounds-custom_description = Velg egendefinerte lydfiler (WAV, OGG, FLAC eller MP3) for enkelte lydsignaler.
settings-interface-sounds-default = Innebygd standard
settings-interface-sounds-choose = Velg
settings-interface-sounds-preview = Forhåndsvis lyd
settings-interface-sounds-reset = Tilbakestill
settings-interface-sounds-slot-full_reset = Full tilbakestilling
settings-interface-sounds-slot-yaw_reset = Yaw-tilbakestilling
settings-interface-sounds-slot-mounting_reset = Nullstill montering
settings-interface-sounds-slot-countdown = Nedtellingstone
settings-interface-sounds-slot-tracking_pause = Sett sporing på pause
settings-interface-sounds-slot-tracking_play = Gjenoppta sporing
settings-interface-sounds-slot-mew = Tilbakestillingslyd
tracker-status-fallback = Reserve
tracker-detail-drift_rate = Yaw-driftrate
tracker-detail-mounting_axis_offset = Monteringsakseavvik
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Behold overkropps- og benruter ved frakobling
settings-routing-fallback-description = Holder SteamVR- og VRChat OSC-utganger aktive for overkropps- og benkjeder så lenge det finnes aktive søskentrackere, og deaktiverer automatisk på armer/albuer slik at spillets IK tar over.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Hastighetstilpasset utjevning
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Reduserer utjevningsforsinkelse ved raske bevegelser samtidig som jevn filtrering beholdes ved sakte bevegelse eller stillstand.
settings-continuous_calibration-pause_not_upright-label = Sett sentrering på pause utenfor stående/sittende
settings-continuous_calibration-pause_not_upright-description = Holder hvilelåsen aktiv, men pauser dynamisk yaw-sentrering når du kneler eller ligger nede.
settings-sidebar-diagnostics = Tilkoblingsdiagnostikk
settings-diagnostics-description = Sanntids tilkoblingshelse, telemetrirater, pakketap, yaw-drift og frakoblings- eller frys-hendelser for denne økten.
settings-diagnostics-summary-title = Øktoversikt
settings-diagnostics-uptime = Øktens oppetid
settings-diagnostics-active = Aktive trackere
settings-diagnostics-fallback = Reserve aktiv
settings-diagnostics-drops = Brudd og avvik
settings-diagnostics-trackers-title = Tilkoblingsstatus for trackere
settings-diagnostics-trackers-empty = Ingen trackere oppdaget i denne økten ennå.
settings-diagnostics-unavailable = Tilkoblingsdiagnostikk er ikke tilgjengelig fra gjeldende vert.
settings-diagnostics-frozen = Frosset
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Tap { $value }
settings-diagnostics-tracker-drops = { $count } brudd
settings-diagnostics-events-title = Tilkoblingshendelser i økten
settings-diagnostics-events-count = Viser { $count } nyeste hendelser
settings-diagnostics-events-empty = Ingen frakoblinger, tidsavbrudd eller frys-hendelser registrert i denne økten.
settings-diagnostics-clear_events = Tøm hendelser
settings-diagnostics-reason-disconnected = Frakoblet
settings-diagnostics-reason-timed_out = Tidsavbrudd
settings-diagnostics-reason-error = Feil
settings-diagnostics-reason-occluded = Skjult
settings-diagnostics-reason-frozen = Rotasjon frosset
settings-diagnostics-reason-reconnected = Tilkoblet på nytt
settings-about-licenses-title = Åpen kildekode-lisenser
settings-about-licenses-description = Vis lisensvilkår for dette prosjektet, merknader fra SlimeVR-Server, inkluderte skrifttyper og OpenVR SDK.
settings-about-licenses-show = Vis lisenser
settings-about-licenses-group-project = Dette prosjektet
settings-about-licenses-group-upstream = Oppstrøms og tredjeparter
settings-about-licenses-copy = Kopier
settings-about-licenses-copied = Kopiert
settings-about-licenses-close = Lukk
settings-interface-appearance-fallback_font = Egendefinerte reserveskrifttyper
settings-interface-appearance-fallback_font-description = Kommadelte skrifttyper som legges til etter hovedskriften for manglende tegn. La stå tomt for standard.
settings-interface-appearance-fallback_font-placeholder = f.eks. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Linux USB / HID udev-regler ikke funnet
linux_udev-banner-description = SlimeNRF-mottakere og USB-trackere kan feile ved åpning uten udev-tillatelser i /etc/udev/rules.d.
linux_udev-banner-show_steps = Installeringskommando
linux_udev-banner-hide_steps = Skjul kommando
linux_udev-banner-dismiss = Avvis
settings-section-prev = Forrige innstillingsseksjon
settings-section-next = Neste innstillingsseksjon
settings-pull_next-hint = Dra opp for å bytte til { $section }
settings-pull_next-release = Slipp for å bytte til { $section }
settings-pull_prev-hint = Dra ned for å bytte til { $section }
settings-scroll_prev-hint = Fortsett å rulle opp for å bytte til { $section }
settings-scroll_next-hint = Fortsett å rulle ned for å bytte til { $section }
android-notification-connected = { $count } trackere tilkoblet
android-notification-idle = Ingen trackere tilkoblet · kjører i bakgrunnen
android-notification-exit = Avslutt
android-notification-permission-title = Tillatelse for bakgrunnsvarsler
android-notification-permission-desc = Tillat varsler slik at Android viser antall tilkoblede trackere og en Avslutt-knapp mens { -app-name } kjører i bakgrunnen.
android-notification-permission-status-granted = Tillatt
android-notification-permission-status-default = Ikke tillatt
android-notification-permission-status-denied = Blokkert
android-notification-permission-request = Tillat varsler
android-notification-permission-open_settings = Åpne appinnstillinger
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
settings-continuous_calibration-bypass-label = Sett korrigeringer på pause
settings-continuous_calibration-bypass-description = Setter bruken av innlærte korrigeringer på pause uten å slette eller endre lagrede kalibreringsverdier, slik at du kan sammenligne med den ukorrigerte posituren.
settings-continuous_calibration-status-badge-bypassed = Satt på pause
settings-continuous_calibration-status-text-bypassed = Korrigeringene er midlertidig satt på pause. Lagrede kalibreringsverdier forblir uendret.
settings-continuous_calibration-tracker-bypassed = Satt på pause
tracker-continuous_calibration-bypassed = Kontinuerlig kalibrering satt på pause
home-continuous_calibration_bypassed_banner = Kontinuerlig kalibrering er satt på pause. Klikk for å administrere
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Forskyvninger for spill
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
game-offsets-description = Når dette er slått på, vises endringene straks i spillet. Avbryt eller forlat siden for å gjenopprette lagrede verdier.
game-offsets-enabled = Bruk forskyvninger i spillet
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Rediger forskyvninger for spill
game-offsets-hip = Hofte
game-offsets-chest = Bryst
game-offsets-knee = Knær
game-offsets-elbow = Albuer
game-offsets-foot = Føtter
game-offsets-link = Koble sammen begge sider
game-offsets-up = Opp / ned
game-offsets-forward = Frem / tilbake
game-offsets-knee-hint = En positiv høydeverdi flytter punktet mot hoften. Begge aksene dreier med låret.
game-offsets-elbow-hint = En positiv høydeverdi flytter punktet mot skulderen. Begge aksene dreier med overarmen.
game-offsets-foot-hint = Start ved enden av fotsegmentet. Positive verdier flytter punktet oppover eller mot tærne.
game-offsets-torso-hint = Positive verdier flytter punktet oppover eller fremover i forhold til overkroppen.
game-offsets-reset = Tilbakestill dette punktet
game-offsets-reset-pair = Tilbakestill begge sider
game-offsets-apply = Lagre forskyvninger
game-offsets-original = Opprinnelig
game-offsets-draft = Forhåndsvisning
game-offsets-live = Sanntid
game-offsets-front = Forfra
game-offsets-side = Fra siden
game-offsets-lift = Løftet kne
game-offsets-example = Eksempel på positur
game-offsets-detail = Nærbilde
game-offsets-unrouted = Punktet sendes ikke til noe spill
game-offsets-invalid = Angi en verdi mellom −{ $cm } og +{ $cm } cm.
game-offsets-failed = Kunne ikke bruke forskyvningene. Prøv igjen.
game-offsets-unavailable = Koble til sporingsserveren for å redigere forskyvninger.
game-offsets-saved = Forskyvningene er lagret. Slå dem på for å bruke dem i spillet.
game-offsets-recalibrate = Posisjonen er endret. Kalibrer helkroppssporingen på nytt i spillet.
game-offsets-dirty = Ulagrede endringer
game-offsets-pick = Velg et punkt på skjelettet eller bruk knappene ovenfor.
game-offsets-proportions-enabled = Kroppsproporsjoner i spillet
game-offsets-points-enabled = Forskyvning av festepunkter
game-offsets-chain = Skjelett i spillet
game-offsets-arm = Armens proporsjoner
game-offsets-arm-length = Total armlengde
game-offsets-elbow-shift = Albuens posisjon
game-offsets-arm-hint = For Height-modus i VRChat. Positive verdier gjør overarmen kortere og underarmen tilsvarende lengre. Håndleddet blir på samme sted.
game-offsets-arm-saved = Lagret: { $percent } %
game-offsets-arm-reset = Tilbakestill armens proporsjoner
game-offsets-leg = Beinets proporsjoner
game-offsets-knee-shift = Knehøyde
game-offsets-hip-anchor = Referansepunkt for hoften
game-offsets-hip-anchor-desc = 0 % Midt mellom hofteleddene, 50 % Bekken, 100 % Korsrygg. Over 50 % følger sporeren delvis rotasjonen i korsryggen.
game-offsets-hip-anchor-legs = Midt mellom hofteleddene
game-offsets-hip-anchor-pelvis = Bekken
game-offsets-hip-anchor-waist = Korsrygg
game-offsets-hip-anchor-custom = Egendefinert
game-offsets-hip-position = Hoftens referanseposisjon
game-offsets-chest-anchor = Referansepunkt for brystet
game-offsets-chest-anchor-desc = Velg brystsporerens posisjon. Deretter kan du justere rotasjonen separat.
game-offsets-chest-anchor-upper = Øvre del
game-offsets-chest-anchor-center = Midt på brystet
game-offsets-chest-anchor-lower = Nedre del
game-offsets-chest-rotation = Vekting av rotasjon i nedre bryst
game-offsets-chest-rotation-desc = Ved 0 % følger sporeren rotasjonen i øvre del av brystet, ved 100 % i nedre del.
game-offsets-ankle-mode = Ankelforskyvning
game-offsets-ankle-mode-desc = Forskyvningen følger som standard leggen. Flytter du bare fotsporeren, følger forskyvningen foten uten å endre kneets posisjon eller beinlengden.
game-offsets-ankle-mode-skeleton = Juster skjelettet i spillet
game-offsets-ankle-mode-tracker = Flytt bare fotsporeren
game-offsets-ankle-height = Ankelhøyde
game-offsets-ankle-shift = Ankel frem / tilbake
game-offsets-leg-length = Total beinlengde
game-offsets-leg-hint = Overkroppen kompenserer for beinlengden slik at øyehøyden i stående stilling forblir uendret. Lavere knehøyde (−) passer avatarer med lengre lår og kortere legger (høyere + motsatt), og flytter kneet når foten står på gulvet samt både kne og fri fot når beinet bøyes eller løftes. Positive verdier flytter ankelen opp eller frem.
game-offsets-torso = Overkroppens proporsjoner
game-offsets-torso-length = Overkroppslengde
game-offsets-chest-shift = Brystkassens lengde
game-offsets-shoulder-width = Skulderbredde
game-offsets-hip-width = Hoftebredde
game-offsets-chest-shift-hint = Overkroppslengde skalerer overkroppen uavhengig av beinlengden og flytter hofte, knær og ankler samlet uten å tvinge knærne til å bøyes. Positive verdier for brystkasselengde gjør brystkassen lengre og midjen tilsvarende kortere.
game-offsets-torso-reset = Tilbakestill overkroppens proporsjoner
game-offsets-general = Generelle proporsjoner
game-offsets-avatar = Denne avatarens proporsjoner
game-offsets-avatar-save = Lagre for denne avataren
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Ingen avatar gjenkjent. Generelle proporsjoner brukes.
game-offsets-clear-avatar = Tilbakestill avatargjenkjenning
game-offsets-clear-hint = Du beholder de lagrede profilene, og { -app-name } registrerer fortsatt når du bytter avatar.
game-offsets-discarded = Avataren eller profilen er endret. Ulagrede endringer ble forkastet.
game-offsets-edit-general = Rediger generelle proporsjoner
game-offsets-override-kept = Denne avataren bruker fortsatt sine egne proporsjoner etter at du har lagret endringene.
game-offsets-profiles = Lagrede avatarprofiler
game-offsets-empty-profiles = Ingen lagrede avatarprofiler.
game-offsets-copy = Kopier proporsjoner til utkastet
game-offsets-save-all = Lagre endringer for avataren og felles endringer
game-offsets-shared-dirty = Ulagrede endringer for alle avatarer
game-offsets-modes = Sist lagret i VRChat
game-offsets-reread = Les inn på nytt
game-offsets-modes-hint = Height skalerer avataren etter kroppshøyden din. Bare Lock Both bruker både posisjonen og rotasjonen til brystkassen.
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
game-offsets-shared = Alle avatarer deler lagbryterne og fotsporernes posisjon. Som standard deler de også forskyvningene av festepunktene.
game-offsets-avatar-points = Egne festepunkter for denne avataren
game-offsets-avatar-points-desc = Lagre forskyvninger bare for denne avataren. Slå av for å bruke de felles forskyvningene igjen.
game-offsets-leg-reset = Tilbakestill beinets proporsjoner
game-offsets-leg-adjusted = { $side }: Kneet er justert
game-offsets-leg-fallback = { $side }: Kan ikke plassere kneet. Kneets opprinnelige posisjon brukes.
game-offsets-bend = Bøyde armer
game-offsets-reach = Utstrakte armer
game-offsets-arm-missing = { $side }: Håndleddet spores ikke. Albuens opprinnelige posisjon brukes.
game-offsets-arm-ambiguous = { $side }: Albuens retning er uklar. Albuens opprinnelige posisjon brukes.
game-offsets-arm-gap = { $side }: Håndleddet er { $cm } cm utenfor armens rekkevidde i spillet. Albuen er justert til ytterstillingen.
game-offsets-arm-adjusted = { $side }: Albuen er justert
body-check-title = Sjekk skjelettet i VR
body-check-stop = Stopp VR-sjekken
body-check-joint = Leddmålinger
body-check-mount = Trackerens posisjon
body-check-controller = Kontroller for måling
body-check-knee = { $side } kne
body-check-ankle = { $side } ankel
body-check-elbow = { $side } albue
body-check-wrist = { $side } håndledd
body-check-hip = { $side } hofte
body-check-tip = Kontaktpunkt (cm)
body-check-axes = Fra kontrollerens nullpunkt: +X mot høyre, +Y opp, +Z bakover. Plasser den hvite prikken på kontaktpunktet.
body-check-how = Lukk kontrollpanelet. Plasser den hvite prikken på leddet eller trackeren og trykk inn avtrekkeren på den samme kontrolleren. Åpne kontrollpanelet igjen for å se målingen.
body-check-colors = Turkise linjer viser skjelettet. Ravfargede prikker viser beregnede trackerposisjoner, og grønne prikker viser målte posisjoner.
body-check-live = Sanntid
body-check-mark = Siste måling
body-check-values = Målepunkt { $probe } cm · Mål { $target } cm · Avvik { $delta } cm
body-check-save = Lagre trackerens posisjon
body-check-clear = Bruk beregnet posisjon
body-check-saved = Målt posisjon er i bruk
body-check-unavailable = Bruk pakken for Windows eller Linux med SteamVR-driveren aktivert.
body-check-waiting = Venter på SteamVR-overlegget. Start SteamVR og koble til driveren.
body-check-head = Venter på at hodesettet skal spores. Gjenoppta sporingen og sjekk SteamVR-driveren.
body-check-hand = Flytt den valgte kontrolleren inn i synsfeltet.
body-check-tracker = Koble til en tracker, tilordne den til denne kroppsdelen og fullfør tilbakestillingen.
body-check-busy = Fullfør kalibreringen for å fortsette VR-sjekken.
body-check-error = Målingen mislyktes. Sjekk den valgte trackeren og prøv igjen.
body-check-physical = Fysisk skjelett (cyan)
body-check-game = Skjelett i spillet (rosa stiplede linjer)
body-check-bindings = Festepunkter (gule kvadrater)
body-check-length-help = Bruk samme kontroller og kontaktpunkt. Marker begge ender av låret, leggen, overarmen eller underarmen på samme side av kroppen. Mål bredden ved å markere begge skuldrene eller begge hofteleddene. Mål lengden på overkroppen ved å markere toppen av øvre bryst og bunnen av bekkenet (Hofte).
body-check-repeat-help = Mål hvert punkt minst 3 ganger for å se om målingene stemmer overens. De siste 5 målingene for hvert punkt brukes. Målingene tar alltid utgangspunkt i det fysiske skjelettet.
body-check-single = Én måling
body-check-repeat = Gjentatt
body-check-stable = Stabil
body-check-unstable = Ujevn
body-check-stats = Færrest målinger per punkt: { $count } · Størst variasjonsbredde: { $spread }
body-check-difference = Forskjell mellom sidene: { $delta }
body-check-preview = Forhåndsvis proporsjoner i VR
body-check-preview-help = Det foreslåtte skjelettet vises i rosa oppå det nåværende skjelettet i cyan. Slå av forhåndsvisningen for å gjenopprette skjelettet i spillet og innstillingene for festepunktene.
body-check-marked = Markert: { $joints }
body-check-remeasure = Sjekk markeringene ved begge leddene og mål på nytt.
body-check-reset = Fjern markeringer
body-check-confirm = Bruk de foreslåtte endringene. Arm- og beinlengdene gjelder for begge sider.
body-check-apply = Bruk proporsjonene
body-check-applied = Kroppsproporsjonene er oppdatert.
body-check-active = VR-sjekk aktiv
body-check-panel-tab = VR-sjekk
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
settings-about-build_number = Bygg
settings-about-updates-title = Appoppdateringer
settings-about-updates-description = Se etter nye { -app-name }-utgivelser uten å avbryte sporing.
settings-about-updates-running = Du kjører { $version }
settings-about-updates-channel = Kanalen du abonnerer på
settings-about-updates-channel-stable = Stabil
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Bytt til { $version }
settings-about-updates-keep = Behold gjeldende versjon
settings-about-updates-switch_install = Bytt og start på nytt
settings-about-updates-switch_hint = Du beholder abonnementet på { $channel } uansett hva du velger.
settings-about-updates-switch_backup = Eldre versjoner kan ha problemer med å lese innstillingene. Før byttet sikkerhetskopierer { -app-name } innstillinger og profiler til channel-backups/.
settings-about-updates-channel-deferred = Kanalbytte trer i kraft når den pågående oppdateringen er ferdig.
settings-about-updates-auto_check = Se etter oppdateringer ved oppstart
settings-about-updates-auto_check-description = Se etter oppdateringer ved oppstart og varsle når en ny versjon er klar.
settings-about-updates-distribution = Installasjonstype
settings-about-updates-distribution-windows_installed = Windows-installasjonsprogram
settings-about-updates-distribution-standalone = Portabelt arkiv
settings-about-updates-distribution-standalone_mixed = Portabel mappe med brukerfiler
settings-about-updates-distribution-standalone_readonly = Ikke-skrivbar portabel plassering
settings-about-updates-distribution-managed = Pakkebehandler ({ $format })
settings-about-updates-managed-system = System
settings-about-updates-distribution-mobile = Mobilapppakke
settings-about-updates-distribution-development = Utviklingsbygg
settings-about-updates-distribution-unknown = Manuell installasjon
settings-about-updates-check = Se etter oppdateringer
settings-about-updates-checking = Ser etter oppdateringer…
settings-about-updates-status-unavailable = Automatiske oppdateringssjekker er ikke aktivert i dette bygget.
settings-about-updates-status-up_to_date = Du kjører nyeste versjon på kanalen { $channel }.
settings-about-updates-status-no_platform = Versjon { $version } er tilgjengelig på { $channel }, men har ingen pakke for denne plattformen ennå.
settings-about-updates-status-unpublished = Du abonnerer på { $channel }. Det finnes ingen utgivelser på kanalen ennå.
settings-about-updates-status-older = Du kjører { $current }. Kanalen { $channel } tilbyr { $version }. Ta en sikkerhetskopi av innstillingene først. Eldre versjoner kan ha problemer med å lese dem.
settings-about-updates-status-available = Versjon { $version } er tilgjengelig på kanalen { $channel }.
settings-about-updates-status-downloading = Laster ned { $version }…
settings-about-updates-status-ready = Versjon { $version } er verifisert og klar til installasjon.
settings-about-updates-status-installing = Klargjør installasjon av { $version } og omstart…
settings-about-updates-status-failed = Oppdateringen mislyktes: { $reason }
settings-about-updates-notes_title = Utgivelsesnotater
settings-about-updates-notes_empty = Ingen utgivelsesnotater fulgte med denne utgivelsen.
settings-about-updates-download = Last ned oppdatering
settings-about-updates-cancel = Avbryt nedlasting
settings-about-updates-retry = Prøv på nytt
settings-about-updates-install_restart = Oppdater og start på nytt
settings-about-updates-open_download = Åpne utgivelsessiden
settings-about-updates-wait = Vent på neste oppdatering
settings-about-updates-switch_download = Last ned for å bytte
settings-about-updates-android_older = Android kan blokkere installasjonen. Behold appen og vent på en kompatibel versjon.
settings-about-updates-portable_older = Pakk ut arkivet i en ny mappe.
settings-about-updates-manual_mixed = Denne mappen inneholder ekstra filer ({ $files }) utenfor det pakkede arkivet. Last ned og pakk ut { $version } i en ny mappe slik at filene dine ikke overskrives.
settings-about-updates-manual_readonly = Appen kan ikke oppdatere på denne plasseringen. Last ned og pakk ut { $version } til en skrivbar plassering, eller oppdater med administratorrettigheter.
settings-about-updates-manual_managed = Oppdater via { $format }.
settings-about-updates-manual_unknown = Automatisk utskifting er deaktivert for ukjente mappestrukturer. Last ned { $version } og pakk den ut i en egen mappe.
settings-about-updates-blocked = Fullfør pågående oppgaver før omstart for å oppdatere: { $reason }
settings-about-updates-blocker-bvh = BVH-innspilling pågår
settings-about-updates-blocker-motion = Bevegelsesopptak pågår
settings-about-updates-blocker-calibration = Kalibrering pågår
settings-about-updates-blocker-firmware = Fastvareoppdatering pågår
settings-about-updates-blocker-steamvr = Aktiv SteamVR-økt
settings-about-updates-confirm_trackers-title = Start på nytt for å installere { $version }?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] 1 tracker er tilkoblet nå. Oppdatering setter sporing på pause og starter { -app-name } på nytt.
    *[other] { $count } trackere er tilkoblet nå. Oppdatering setter sporing på pause og starter { -app-name } på nytt.
    }
settings-about-updates-confirm_trackers-confirm = Oppdater og start på nytt
settings-about-updates-confirm_trackers-cancel = Fortsett sporing
settings-about-updates-previous_error-title = Forrige oppdatering ble ikke fullført
settings-about-updates-previous_error-dismiss = Avvis
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = { $received } lastet ned
settings-about-updates-package_status = Skall { $shellVersion } (bygg { $shellBuild }) · Pakke { $packageVersion } (bygg { $packageBuild })
settings-about-updates-fast_ota_badge = Hurtigoppdatering
settings-about-updates-fast_ota_notice = Lett pakkeoppdatering. Tas i bruk ved en rask omstart uten installasjonsprogram.
settings-about-updates-package_next_launch = Klar — tas i bruk ved neste oppstart.
settings-about-updates-package_ready_notice = Denne oppdateringen er lastet ned og tas automatisk i bruk ved neste oppstart.
settings-about-updates-staged_package_notice = Pakken { $version } fra { $channel } er allerede lastet ned og aktiveres ved neste oppstart.
settings-about-updates-extensions_staged =
    { $count ->
    [one] 1 utvidelsesoppdatering er klargjort og tas i bruk ved neste oppstart.
    *[other] { $count } utvidelsesoppdateringer er klargjort og tas i bruk ved neste oppstart.
    }
app_update-title = Programvareoppdatering
app_update-ready-title = Oppdatering klar
app_update-target_version = Målversjon { $version }
app_update-download_size = Nedlastingsstørrelse { $size }
app_update-later = Senere
app_update-downloading-heading = Laster ned oppdatering…
app_update-downloading-continue_running = { -app-name } fortsetter å kjøre under nedlasting og verifisering.
app_update-download_background = Last ned i bakgrunnen
app_update-ready-question = Starte på nytt nå for å installere den nye versjonen?
app_update-ready-later_hint = Hvis du venter, forblir den nedlastede oppdateringen klar til installasjon når som helst.
app_update-ready-not_now = Ikke nå
app_update-restart_later = Start på nytt senere
app_update-ready-restart_now = Start på nytt og installer
app_update-steamvr_deferred_notice = SteamVR kjører. { -app-name } oppdateres og starter på nytt nå; hvis OpenVR-driveren er endret, fullføres oppdateringen når SteamVR lukkes.
topbar-update-available = Oppdater { $version }
topbar-announcements = Kunngjøringer
topbar-announcements-unread = Kunngjøringer ({ $count } uleste)
announcements-title = Kunngjøringer
announcements-unread_badge = { $count } uleste
announcements-mark_all_read = Merk alle som lest
announcements-refresh = Oppdater
announcements-close = Lukk
announcements-unread_section = Uleste ({ $count })
announcements-read_section = Leste ({ $count })
announcements-collapse = Skjul
announcements-expand = Vis
announcements-mark_read = Merk som lest
announcements-read_badge = Lest
announcements-new_badge = Ny
announcements-back = Tilbake
announcements-empty = Ingen kunngjøringer ennå.
announcements-loading = Laster kunngjøringer…
announcements-error = Kunne ikke oppdatere kunngjøringer: { $error }
announcements-retry = Prøv igjen
announcements-category-event = Hendelse
announcements-category-notice = Melding
announcements-category-update = Oppdatering
announcements-category-maintenance = Vedlikehold
announcements-action_error = Kunne ikke lagre lesestatus: { $error }
settings-sidebar-plugins = Programtillegg
settings-plugins-panels_description = Innstillingspaneler levert av aktive programtillegg.
settings-plugins-panel_error = Kunne ikke vise programtilleggspanelet: { $error }
settings-plugins-panel_retry = Prøv igjen
settings-plugins-page_unavailable = Denne programtilleggssiden er ikke tilgjengelig.
settings-plugins-page_back = Tilbake til Hjem
settings-plugins-enabled = Aktivert
settings-plugins-runtime-title = Lastede NSH-utvidelser
settings-plugins-runtime-empty = Ingen NSH-utvidelser er lastet inn i denne økten.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Oppdater
settings-plugins-state-running = Kjører
settings-plugins-state-trial = Prøve
settings-plugins-state-incompatible = Inkompatibel
settings-plugins-state-failed = Mislykkedes
settings-plugins-state-unknown = Ukjent
settings-plugins-state-disabled = Deaktivert
settings-plugins-state-paused = Pauset
settings-plugins-requires-extension = Pauset — krever at { $id } er aktivert.
settings-plugins-state-pending = Aktiveres ved neste oppstart
settings-plugins-runtime-restart_hint = Installering, oppdatering, aktivering, deaktivering eller avinstallering av en utvidelse trer i kraft etter at { -app-name } starter på nytt.
settings-plugins-runtime-restart = Start på nytt nå
settings-plugins-uninstall = Avinstaller
settings-plugins-uninstall-cancel = Avbryt
settings-plugins-uninstall-confirm = Avinstaller { $id }? Filene fjernes fra denne enheten.
settings-plugins-install-title = Installer utvidelse
settings-plugins-install-description = Slipp en signert utvidelsespakke her, eller velg en fil. En utvidelse kan gjøre alt det { -app-name } kan, så installer bare pakker som er signert av noen du stoler på. Den aktiveres umiddelbart etter bekreftelse.
settings-plugins-install-drop_hint = Slipp en utvidelsespakke (.nshpkg) her
settings-plugins-install-choose = Velg pakke…
settings-plugins-install-filter = NSH-utvidelsespakke (.nshpkg)
settings-plugins-install-confirm = Installer { $name }?
settings-plugins-install-confirm_detail = { $id }, versjon { $version } (bygg { $build }). Signert under { $signer }. Aktiveres umiddelbart etter bekreftelse.
settings-plugins-install = Installer
settings-plugins-runtime-dev_restart_hint = Start { -app-name } på nytt manuelt for å ta i bruk utvidelsesendringer.
settings-plugins-restart-blocked_update = Vent til appoppdateringen er ferdig før du starter på nytt.
settings-plugins-state-uninstalling = Fjernes ved omstart
settings-plugins-state-disabling = Deaktiveres ved omstart
settings-plugins-state-updating = Oppdateres ved omstart
settings-plugins-install-too_large = Den valgte filen overskrider pakkestørrelsesgrensen på { $maxMb } MiB.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Enhetsadministrasjon er for øyeblikket i beta mens mottakerkontroll, sensorkalibrering og fastvareoppdateringer fortsatt finpusses. Sjekk enhetsstatus før flashing, tilbakestilling eller fjerning av paring.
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
devices-tracker-write-only-settings = Avanserte trackerkommandoer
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
devices-cal-accel-guide = Hold sporeren i ro i 18 ulike stillinger i valgfri rekkefølge. Bruk for eksempel de 6 flatene og 12 kantene. Vent til hver stilling er registrert før du bytter.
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
devices-fw-reconcile-offline = Mottakeren starter fortsatt på nytt eller er frakoblet. Vent et øyeblikk og sjekk igjen.
devices-fw-reconcile-same-build = Mottakeren er tilkoblet med { $version }, som samsvarer med forrige bygg. Hvis du installerte samme fastvare på nytt, er oppdateringen allerede fullført.
devices-fw-reconcile-same-build-generic = Mottakeren er tilkoblet med samme fastvarebygg som før. Hvis du installerte samme fastvare på nytt, er oppdateringen allerede fullført.
devices-fw-reconcile-unconfirmed = Aktiveringen kunne fortsatt ikke bekreftes. Sjekk mottakerens fastvareversjon nedenfor eller prøv igjen.
devices-fw-reconcile-dismiss = Merk som kontrollert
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
devices-fw-usb-guide = Koble til enheten via USB. For UF2 må du aktivere modusen for fastvareoppdatering (DFU) og vente til stasjonen vises.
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
devices-fw-usb-opendfu = For OpenDFU må du sette mottakeren i DFU-modus. Velg riktig .hex-fil for kortet og USB-porten.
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
devices-cal-3d-mag-legend = Grønn: dekket · Cyan: gjeldende retning og spor · Grå: gjenstår
devices-cal-3d-gyro-legend = X: rød · Y: grønn · Z: blå. Når du begynner å dreie sporeren, retter 3D-aksen seg etter dreieretningen.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = { $online } tilkoblet · { $selected } valgt
devices-fw-select-all = Velg alle tilkoblede
devices-fw-clear-selection = Fjern markering
devices-fw-reading = Leser fastvareinformasjon…
devices-fw-unavailable = Fastvareinformasjon er ikke tilgjengelig
devices-fw-offline = I dvale / frakoblet
devices-fw-matched-label = Treff
devices-fw-sleeping =
    { $count ->
    [one] Én tracker er i dvale. Vekk den slik at den oppdages automatisk for trådløs oppdatering.
    *[other] { $count } trackere er i dvale. Vekk dem slik at de oppdages automatisk for trådløs oppdatering.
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
devices-fw-usb-empty = Koble til en USB-enhet i UF2- eller OpenDFU-modus.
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
devices-dismiss = Lukk
devices-row-more = Flere handlinger for { $name }
devices-pair-slots = Brukte paringsplasser: { $used } / { $max }
devices-channel-invalid-range = Skriv inn et heltall fra { $min } til { $max }.
devices-channel-invalid-excluded = Mottakeren har utelukket kanal { $channel }.
devices-channel-filled = Kanal { $channel } er fylt inn. Bruk kanalvalget for å bytte kanal.
devices-channel-clear-warning = Dette fjerner det faste kanalvalget. Mottakeren velger igjen kanal automatisk eller bruker standardkanalen. Sporerne kan miste forbindelsen et øyeblikk og koble seg til igjen.
devices-fw-select-first = Velg minst én enhet til venstre for å laste ned fastvare og finne versjonen som passer til hver enhet.
devices-fw-clear-finished = Fjern fullførte oppdateringer
devices-fw-active-title = Pågående fastvareoppdateringer
devices-fw-group-trackers =
    { $count ->
    [one] { $count } sporer
    *[other] { $count } sporere
    }
devices-cal-batch-select-all = Velg alle
devices-cal-batch-clear = Fjern alle valg
devices-cal-batch-progress = Enhet { $current } av { $total }
devices-cal-manual-section = Manuell justering av følsomhetsforskyvninger
devices-cal-mag-disabled-hint = Magnetometeret er slått av. Slå det på før du kalibrerer.
devices-cal-3d-idle = Ikke startet · Start kalibreringen for å registrere fremdriften
devices-cal-3d-recording = Registrerer fremdriften
devices-cal-3d-done = Målet for dekning er nådd
devices-cal-phase-identify = Identifiserer sporeren…
devices-cal-phase-wait-still = Hold sporeren i ro…
devices-cal-phase-retrim = Finjusterer sensoren på nytt…
devices-cal-phase-collect = Samler inn målinger til kalibrering…
devices-cal-phase-wait-pose = Plasser sporeren i stilling { $pose } av 18 og hold den i ro
devices-cal-phase-capture-pose = Registrerer stilling { $pose } av 18…
devices-cal-phase-pose-done = Har registrert { $count } av 18 stillinger
devices-cal-phase-retry = Prøver kalibreringstrinnet på nytt…
devices-cal-phase-wait-rotation = Begynn å dreie sporeren rundt den valgte aksen
devices-cal-phase-record-rotation = Registrerer rotasjonen…
devices-cal-phase-fit = Beregner kalibreringsverdier…
devices-cal-phase-freeze = Låser kalibreringsmodellen…
devices-cal-phase-validate = Kontrollerer kalibreringen…
devices-cal-phase-probation = Sjekker stabiliteten…
devices-cal-phase-apply-pending = Tar i bruk kalibreringen…
devices-cal-phase-confirm = Bekrefter kalibreringen…
devices-cal-phase-storage = Lagrer kalibreringen i flashminnet…
devices-cal-phase-coverage = Måler dekningen av magnetfeltet…
devices-dev-hid-paused = Satt på pause
devices-dev-hid-clear = Tøm listen
devices-dev-hid-reset-filters = Tilbakestill filtre
devices-dev-hid-cat-pose = Stilling
devices-dev-hid-cat-info = Info
devices-dev-hid-cat-status = Status
devices-dev-hid-cat-registration = Registrering
devices-dev-hid-cat-command = Kommando
devices-dev-hid-cat-commandAck = Kommandobekreftelse (ACK)
devices-dev-hid-cat-trackerEvent = Sporerhendelse
devices-dev-hid-cat-firmwareInfo = Fastvareinformasjon
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Konsoll
devices-dev-hid-cat-other = Annet
devices-dev-raw-recording = Samler inn data
devices-dev-raw-copy-path = Kopier filbane
devices-dev-raw-slot-paired = Plass nr. { $slot } · { $name }
devices-dev-vqf-unsaved = Endringene er ikke tatt i bruk
devices-dev-vqf-discard = Forkast endringer
devices-dev-vqf-yaml-dirty-hint = Ta i bruk eller forkast endringene før du importerer eller eksporterer YAML.
devices-dev-vqf-legend-lines = Linjer:
devices-dev-vqf-legend-bands = Områder:
devices-pair-full = Alle { $max } plassene er i bruk. Fjern paringen til en sporer for å frigjøre en plass.
devices-pair-identify-hint = Stopp paring for å identifisere de nye sporerne.
devices-channel-use-current = Vis rapportert kanal
devices-cal-retry = Prøv igjen
devices-cal-mag-unconfirmed = Sporeren bekreftet ikke endringen i magnetometeret. Sjekk bryteren og prøv igjen.
devices-fw-receiver-selected = Mottaker valgt
devices-dev-raw-slot-offline = Plass #{ $slot } · { $name } (frakoblet)
devices-dev-raw-disconnected = { $serial } frakoblet
devices-dev-raw-manual-slot = Manuell plass
devices-dev-vqf-replace = Innlasting av et annet opptak forkaster ubrukte VQF-innstillinger.
devices-dev-vqf-discard-load = Forkast og last inn
devices-fw-cancel-batch = Avbryt gruppe
devices-pair-target-reached = Målet er nådd. Velg «Stopp paring» for å fullføre.
devices-wifi-forget-warning = Hvis du glemmer denne Wi-Fi-enheten, fjernes alle sensorene på den, og lagrede kroppstilordninger, monteringsretninger og navn slettes.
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

settings-plugins-device_action-unknown_actor = En utvidelse
settings-plugins-device_action-confirm_title = Tillat "{ $action }"?
settings-plugins-device_action-confirm_description = { $actor } vil utføre "{ $action }" på { $target }.
settings-plugins-device_action-confirm_allow = Tillat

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
