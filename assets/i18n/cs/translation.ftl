# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Připojování k serveru
websocket-connection_lost = Ztraceno spojení se serverem. Pokouším se znovu připojit...
websocket-connection_lost-desc = Vypadá to že { -app-name } server spadl. Zkontrolujte záznamy protokolů a restartuje aplikaci
startup-port-in-use = Port pro trackery je obsazený
startup-port-busy = Ukončete aplikaci, která tento port používá, a zkuste to znovu.
startup-slimevr-running = Tento port používá SlimeVR Server. Jeho ukončením se přeruší sledování ve SlimeVR.
startup-close-slimevr = Ukončit SlimeVR Server a zkusit znovu
startup-closing-slimevr = Ukončuje se SlimeVR Server…
startup-close-slimevr-failed = SlimeVR Server se nepodařilo ukončit. Ukončete ho ručně a zkuste to znovu.
websocket-timedout = Nepodařilo se připojit k serveru
websocket-timedout-desc = Vypadá to že buď vypršel časový limit { -app-name } serveru, a nebo došlo k zhroucení. Zkontrolujte záznamy protokolů a restartuje aplikaci
websocket-report-question = Pomozte nám tento problém opravit odesláním hlášení o chybě.
websocket-report-send = Odeslat hlášení
websocket-report-sent = Hlášení odesláno. Děkujeme!
websocket-error-close = Ukončit { -app-name }
websocket-error-logs = Otevřít složku s logy

## Update notification
version_update-title = K dispozici je nová verze: { $version }
version_update-description = Kliknutím na "{ version_update-update }", stáhnete instalační program { -app-name }.
version_update-update = Aktualizace
version_update-close = Zavřít

## Tips
tips-find_tracker = Nejste si jisti, který tracker je který? Zatřeste tracker a zvýrazní se odpovídající položka.
tips-do_not_move_heels = Během nahrávání se ujistěte, že se vaše paty nepohybují!
tips-file_select = Nahrajte soubory přetažením zde, nebo tlačítkem <u>procházet</u>
tips-failed_webgl = Načtení WebGL selhalo.

## Units
unit-meter = Metr
unit-foot = Stopa
unit-inch = Palec
unit-cm = cm

## Dropdown
dropdown_select-all = Vybrat vše
dropdown_unselect-all = Zrušit výběr

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Zobrazit heslo
input-password-hide = Skrýt heslo

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Odebrat soubor
file_input-clear_folder = Odebrat složku

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Otevřít dokumentaci
titlebar-search = Hledat
titlebar-settings = Otevřít nastavení
titlebar-update = Stáhnout aktualizaci
titlebar-minimize = Minimalizovat
titlebar-maximize = Maximalizovat
titlebar-close = Zavřít
titlebar-profiles = Profily
titlebar-profiles-tooltip = Přepnout profily nastavení a uživatele
titlebar-profiles-settings = Nastavení
titlebar-profiles-user = Uživatel
titlebar-profiles-manage = Spravovat profily

## Body parts
body_part-NONE = Nepřiřazeno
body_part-HEAD = Hlava
body_part-NECK = Krk
body_part-RIGHT_SHOULDER = Pravé rameno
body_part-RIGHT_UPPER_ARM = Pravé nadloktí
body_part-RIGHT_LOWER_ARM = Pravé podloktí
body_part-RIGHT_HAND = Pravá ruka
body_part-RIGHT_UPPER_LEG = Pravé stehno
body_part-RIGHT_LOWER_LEG = Pravý kotník
body_part-RIGHT_FOOT = Pravá noha
body_part-UPPER_CHEST = Horní část hrudníku
body_part-LOWER_CHEST = Dolní hrudník
body_part-UPPER_WAIST = Horní pas
body_part-LOWER_WAIST = Dolní pas
body_part-HIP = Kyčel
body_part-LEFT_SHOULDER = Levé rameno
body_part-LEFT_UPPER_ARM = Levé nadloktí
body_part-LEFT_LOWER_ARM = Levé podloktí
body_part-LEFT_HAND = Levá ruka
body_part-LEFT_UPPER_LEG = Levé stehno
body_part-LEFT_LOWER_LEG = Levý kotník
body_part-LEFT_FOOT = Levá noha
body_part-LEFT_THUMB_METACARPAL = Levý palec – záprstní kost
body_part-LEFT_THUMB_PROXIMAL = Levý palec – proximální článek
body_part-LEFT_THUMB_DISTAL = Vzdálená falanga levého palce
body_part-LEFT_INDEX_PROXIMAL = Levý ukazováček – proximální článek
body_part-LEFT_INDEX_INTERMEDIATE = Levý ukazováček – střední článek
body_part-LEFT_INDEX_DISTAL = Vzálená kůstka levého ukazováku
body_part-LEFT_MIDDLE_PROXIMAL = Levý prostředníček – proximální článek
body_part-LEFT_MIDDLE_INTERMEDIATE = Levý prostředníček – střední článek
body_part-LEFT_MIDDLE_DISTAL = Vzálená kůstka levého prostředníku
body_part-LEFT_RING_PROXIMAL = Levý prsteníček – proximální článek
body_part-LEFT_RING_INTERMEDIATE = Levý prsteníček – střední článek
body_part-LEFT_RING_DISTAL = Vzálená kůstka levého prsteníku
body_part-LEFT_LITTLE_PROXIMAL = Levý malíček – proximální článek
body_part-LEFT_LITTLE_INTERMEDIATE = Levý malíček – střední článek
body_part-LEFT_LITTLE_DISTAL = Levý malíček – distální článek
body_part-RIGHT_THUMB_METACARPAL = Pravý palec – záprstní kost
body_part-RIGHT_THUMB_PROXIMAL = Pravý palec – proximální článek
body_part-RIGHT_THUMB_DISTAL = Vzálená falanga pravého pacle
body_part-RIGHT_INDEX_PROXIMAL = Pravý ukazováček – proximální článek
body_part-RIGHT_INDEX_INTERMEDIATE = Pravý ukazováček – střední článek
body_part-RIGHT_INDEX_DISTAL = Pravý ukazováček – distální článek
body_part-RIGHT_MIDDLE_PROXIMAL = Pravý prostředníček – proximální článek
body_part-RIGHT_MIDDLE_INTERMEDIATE = Pravý prostředníček – střední článek
body_part-RIGHT_MIDDLE_DISTAL = Pravý prostředníček – distální článek
body_part-RIGHT_RING_PROXIMAL = Pravý prsteníček – proximální článek
body_part-RIGHT_RING_INTERMEDIATE = Pravý prsteníček – střední článek
body_part-RIGHT_RING_DISTAL = Pravý prsteníček – distální článek
body_part-RIGHT_LITTLE_PROXIMAL = Pravý malíček – proximální článek
body_part-RIGHT_LITTLE_INTERMEDIATE = Pravý malíček – střední článek
body_part-RIGHT_LITTLE_DISTAL = Pravý malíček – distální článek
body_part-LEFT_BIG_TOE = Levý palec u nohy
body_part-LEFT_INDEX_TOE = Levý druhý prst u nohy
body_part-LEFT_MIDDLE_TOE = Levý prostřední prst u nohy
body_part-LEFT_RING_TOE = Levý čtvrtý prst u nohy
body_part-LEFT_LITTLE_TOE = Levý malíček u nohy
body_part-RIGHT_TOES = Pravé prsty u nohy
body_part-RIGHT_BIG_TOE = Pravý palec u nohy
body_part-RIGHT_INDEX_TOE = Pravý druhý prst u nohy
body_part-RIGHT_MIDDLE_TOE = Pravý prostřední prst u nohy
body_part-RIGHT_RING_TOE = Pravý čtvrtý prst u nohy
body_part-RIGHT_LITTLE_TOE = Pravý malíček u nohy

## Proportions
skeleton_bone-NONE = Žádný
skeleton_bone-NECK = Délka krku
skeleton_bone-NECK-desc = Jedná se o vzdálenost od středu hlavy ke kořeni krku.
    Pro nastavení kývejte hlavou nahoru a dolů nebo ji naklánějte doleva a doprava
    a hodnotu upravujte, dokud nebude pohyb ostatních trackerů zanedbatelný.
skeleton_bone-torso_group = Délka trupu
skeleton_bone-torso_group-desc = Jedná se o vzdálenost od kořene krku k bokům.
    Pro nastavení hodnotu upravujte ve vzpřímeném stoji, dokud se vaše virtuální boky
    nesrovnají s těmi skutečnými.
skeleton_bone-UPPER_CHEST = Horní délka hrudníku
skeleton_bone-UPPER_CHEST-desc = Jedná se o vzdálenost od kořene krku ke středu hrudníku.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-torso_group }“ a poté hodnotu upravujte v různých polohách
    (vsedě, v předklonu, vleže apod.), dokud se virtuální páteř neshoduje s vaší skutečnou.
skeleton_bone-LOWER_CHEST = Délka dolního hrudníku
skeleton_bone-LOWER_CHEST-desc = Jedná se o vzdálenost od středu hrudníku ke středu páteře.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-torso_group }“ a poté hodnotu upravujte v různých polohách
    (vsedě, v předklonu, vleže apod.), dokud se virtuální páteř neshoduje s vaší skutečnou.
skeleton_bone-UPPER_WAIST = Délka horního pasu
skeleton_bone-UPPER_WAIST-desc = Jedná se o vzdálenost od středu páteře k místu kousek nad pupkem.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-torso_group }“ a poté hodnotu upravujte v různých polohách
    (vsedě, v předklonu, vleže apod.), dokud se virtuální páteř neshoduje s vaší skutečnou.
skeleton_bone-LOWER_WAIST = Délka dolního pasu
skeleton_bone-LOWER_WAIST-desc = Jedná se o vzdálenost od místa kousek nad pupkem po místo kousek pod ním.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-torso_group }“ a poté hodnotu upravujte v různých polohách
    (vsedě, v předklonu, vleže apod.), dokud se virtuální páteř neshoduje s vaší skutečnou.
skeleton_bone-HIP = Délka kyčlí
skeleton_bone-HIP-desc = Jedná se o vzdálenost od místa kousek pod pupkem k bokům.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-torso_group }“ a poté hodnotu upravujte v různých polohách
    (vsedě, v předklonu, vleže apod.), dokud se virtuální páteř neshoduje s vaší skutečnou.
skeleton_bone-HIPS_WIDTH = Šířka kyčlí
skeleton_bone-HIPS_WIDTH-desc = Jedná se o vzdálenost mezi začátky vašich nohou.
    Pro nastavení proveďte úplný reset s narovnanýma nohama a hodnotu upravujte,
    dokud se virtuální nohy vodorovně nesrovnají s vašimi skutečnými.
skeleton_bone-leg_group = Délka nohy
skeleton_bone-leg_group-desc = Jedná se o vzdálenost od boků k chodidlům.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-torso_group }“ a poté hodnotu upravujte,
    dokud nebudou virtuální chodidla ve stejné úrovni jako vaše skutečná.
skeleton_bone-UPPER_LEG = Délka horní části nohy
skeleton_bone-UPPER_LEG-desc = Jedná se o vzdálenost od boků ke kolenům.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-leg_group }“ a poté hodnotu upravujte,
    dokud nebudou virtuální kolena ve stejné úrovni jako vaše skutečná.
skeleton_bone-LOWER_LEG = Délka dolní části nohy
skeleton_bone-LOWER_LEG-desc = Jedná se o vzdálenost od kolen ke kotníkům.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-leg_group }“ a poté hodnotu upravujte,
    dokud nebudou virtuální kolena ve stejné úrovni jako vaše skutečná.
skeleton_bone-FOOT_DISTANCE = Výška kotníku
skeleton_bone-FOOT_DISTANCE-desc = Svislá vzdálenost od osy kotníku k podlaze.
skeleton_bone-FOOT_LENGTH = Délka chodidla
skeleton_bone-FOOT_LENGTH-desc = Toto je vzdálenost mezi vaši kotníky a prsty na nohou.
    Pro upravení, Choďte po špičkách dokud vaše virtuální nohy nezůstanou na místě.
skeleton_bone-FOOT_SHIFT = Odsazení chodidla
skeleton_bone-FOOT_SHIFT-desc = Tato hodnota představuje vodorovnou vzdálenost od kolene ke kotníku.
    Posouvá kotevní bod chodidel pro přizpůsobení různým kostrám avatarů.
    Pro nastavení po kalibraci ve hře sklopte špičku chodidla dolů. Pokud při tom noha klesne,
    hodnotu zvyšte; pokud se zvedne, hodnotu snižte. Po změně proveďte kalibraci znovu.
skeleton_bone-SHOULDERS_DISTANCE = Vzdálenost ramen
skeleton_bone-SHOULDERS_DISTANCE-desc = Jedná se o svislou vzdálenost od kořene krku k ramenům.
    Pro nastavení nastavte parametr „{ skeleton_bone-UPPER_ARM }“ na 0 a hodnotu upravujte, dokud se virtuální loketní trackery
    svisle nesrovnají s vašimi skutečnými rameny.
skeleton_bone-SHOULDERS_WIDTH = Šířka ramen
skeleton_bone-SHOULDERS_WIDTH-desc = Jedná se o vodorovnou vzdálenost mezi vašimi rameny.
    Pro nastavení nastavte parametr „{ skeleton_bone-UPPER_ARM }“ na 0 a hodnotu upravujte, dokud se virtuální loketní trackery
    vodorovně nesrovnají s vašimi skutečnými rameny.
skeleton_bone-arm_group = Délka paže
skeleton_bone-arm_group-desc = Jedná se o vzdálenost od ramen k zápěstím.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-SHOULDERS_DISTANCE }“, nastavte „{ skeleton_bone-HAND }“
    na 0 a poté hodnotu upravujte, dokud se trackery rukou nesrovnají s vašimi zápěstími.
skeleton_bone-UPPER_ARM = Délka nadloktí
skeleton_bone-UPPER_ARM-desc = Jedná se o vzdálenost od ramen k loktům.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-arm_group }“ a poté hodnotu upravujte,
    dokud se loketní trackery nesrovnají s vašimi skutečnými lokty.
skeleton_bone-LOWER_ARM = Délka podloktí
skeleton_bone-LOWER_ARM-desc = Jedná se o vzdálenost od loktů k zápěstím.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-arm_group }“ a poté hodnotu upravujte,
    dokud se loketní trackery nesrovnají s vašimi skutečnými lokty.
skeleton_bone-HAND = Délka ruky
skeleton_bone-HAND-desc = Jedná se o vzdálenost od zápěstí ke kloubům prstů.
    Pro nastavení nejprve správně nastavte parametr „{ skeleton_bone-arm_group }“ a poté hodnotu upravujte,
    dokud se trackery rukou svisle nesrovnají s vašimi klouby prstů.

## Tracker reset buttons
reset-reset_all = Obnovit nastavení proporcí
reset-reset_all_warning-reset = Obnovit proporce
reset-reset_all_warning-cancel = Zrušit
reset-full = Plný Reset
reset-mounting = Znovu nastavit nasazení
reset-mounting-feet = Obnovit pozice nasazení nohou
reset-mounting-toes = Kalibrace prstů u nohou
reset-mounting-fingers = Obnovit pozice nasazení prstů
reset-yaw = Rychlý reset
reset-error-mounting-need_full_reset = Před kalibrací nasazení je nutný úplný reset
reset-error-yaw-need_full_reset = Před resetem směru (yaw) je nutný úplný reset
reset-error-need_positional_head = Kalibrace krokem vyžaduje VR headset nebo poziční tracker
reset-error-no_trackers = Není k dispozici žádný tracker
reset-error-no_feet_tracker = Není přiřazen ani dostupný žádný tracker chodidel

## Navigation bar
navbar-home = Domů
navbar-devices = Devices
navbar-body_proportions = Tělesné proporce
navbar-trackers_assign = Přiřazení trackerů
navbar-mounting = Kalibrace nasazení
navbar-onboarding = Průvodce nastavením
navbar-recordings = Záznamy
navbar-settings = Nastavení
navbar-connect_trackers = Připojte Trackery

## Biovision hierarchy recording
bvh-start_recording = Nahrát BVH
bvh-stop_recording = Uložit BVH záznam
bvh-recording = Nahrávání...
bvh-open_error = Soubor BVH nelze otevřít. Zkontrolujte cestu a oprávnění k zápisu.
bvh-save_title = Uložit BVH záznam

## Motion recording and playback
motion-title = Záznamy pohybu
motion-record = Spustit nahrávání
motion-open = Otevřít záznam
motion-recent = Nedávné záznamy
motion-forget = Odebrat { $name } ze seznamu nedávných záznamů
motion-open-folder = Otevřít složku se záznamem
motion-folder-error = Složku se nepodařilo otevřít.
motion-open-error = Soubor { $name } se nepodařilo otevřít.
motion-record-description = Zaznamenejte data z trackerů, změny nastavení a kalibrace.
motion-open-description = Přehrajte soubor .dangofbt_rec a prohlédněte si jednotlivé akce.
motion-starting = Spouští se nahrávání…
motion-recording = Nahrávání · { $time }
motion-saving = Ukládá se záznam…
motion-saved = Záznam uložen · { $time }
motion-error = Nahrávání selhalo · { $time }
motion-background = Nahrávání pokračuje i na jiných stránkách. Na horní liště ho můžete zastavit a záznam uložit.
motion-stop = Zastavit a uložit
motion-hide = Zpět ke sledování
motion-review = Prohlédnout záznam
motion-info = Počet trackerů: { $count } · { $build } · { $platform }
motion-back = Zavřít záznam
motion-incomplete = Nahrávání se přerušilo. K dispozici je jen část záznamu, kterou se podařilo obnovit.
motion-offline = Přehrávání offline
motion-comparison = Záznam vznikl v jiném sestavení aplikace nebo na jiné platformě. Při porovnávání pohybů počítejte s drobnými rozdíly.
motion-timeline = Pozice přehrávání
motion-prev = Předchozí snímek
motion-next = Další snímek
motion-play = Přehrát
motion-pause = Pozastavit
motion-rewind = O { $seconds } s zpět
motion-forward = O { $seconds } s vpřed
motion-speed = Rychlost
motion-events = Události
motion-inspect = Podrobnosti
motion-excerpt = Úsek
motion-no-events = V tomto záznamu nejsou žádné události.
motion-in = Nastavit začátek
motion-out = Nastavit konec
motion-export = Uložit úsek jako…
motion-exported = Úsek uložen.

## Tracking pause
tracking-unpaused = Pozastavit sledování
tracking-paused = Pokračovat v sledování

## Widget: Developer settings
widget-developer_mode = Vývojářský režim
widget-developer_mode-high_contrast = Vysoký kontrast
widget-developer_mode-precise_rotation = Přesná rotace
widget-developer_mode-fast_data_feed = Rychlý přenos dat
widget-developer_mode-raw_slime_rotation = Nezpracovaná rotace

## Widget: IMU Visualizer
widget-imu_visualizer = Rotace
widget-imu_visualizer-preview = Náhled
widget-imu_visualizer-hide = Skrýt
widget-imu_visualizer-rotation_raw = Nezpracované
widget-imu_visualizer-rotation_preview = Náhled
widget-imu_visualizer-acceleration = Akcelerace
widget-imu_visualizer-position = Pozice
widget-imu_visualizer-continuous_calibration = Průběžná kalibrace

## Tracker status
tracker-status-none = Žádný stav
tracker-status-busy = Zaneprázdněný
tracker-status-error = Chyba
tracker-status-disconnected = Odpojeno
tracker-status-occluded = Zakrytý
tracker-status-ok = OK
tracker-status-timed_out = Spojení přerušeno
tracker-status-sleeping = V režimu spánku

## Tracker status columns
tracker-table-column-name = Název
tracker-table-column-type = Typ
tracker-table-column-battery = Baterie
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Teplota °C
tracker-table-column-linear-acceleration = Akcel. X/Y/Z
tracker-table-column-rotation = Rotace X/Y/Z
tracker-table-column-position = Pozice X/Y/Z
tracker-table-column-continuous_calibration = Průběžná kalibrace
tracker-table-column-url = URL
tracker-table-column-pairing_id = ID párování

## Tracker rotation
tracker-rotation-front = Přední
tracker-rotation-front_left = Vpředu vlevo
tracker-rotation-front_right = Vpředu vpravo
tracker-rotation-left = Levá
tracker-rotation-right = Pravá
tracker-rotation-back = Zadní
tracker-rotation-back_left = Vzadu vlevo
tracker-rotation-back_right = Vzadu vpravo
tracker-rotation-custom = Vlastní nastavení
tracker-rotation-mounting_reset = (používá se orientace z kalibrace nasazení)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Výrobce
tracker-infos-display_name = Zobrazený název
tracker-infos-custom_name = Vlastní název
tracker-infos-url = URL Trackeru
tracker-infos-hardware_identifier = ID hardwaru
tracker-infos-mac_address = MAC adresa
tracker-infos-imu = Senzor IMU
tracker-infos-board_type = Základní deska
tracker-infos-network_version = Verze protokolu
tracker-infos-pairing_id = ID párování
tracker-infos-magnetometer = Magnetometr
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] Zakázáno
    [ENABLED] Povoleno
    *[NOT_SUPPORTED] Není podporováno
    }
tracker-infos-packet_loss = Ztráta Paketů
tracker-infos-packets_lost = Pakety Ztraceny
tracker-infos-packets_received = Pakety Přijaty

## Tracker settings
tracker-settings-back = Zpět na seznam trackerů
tracker-settings-title = Nastavení trackeru
tracker-settings-assignment_section = Přiřazení
tracker-settings-assignment_section-description = Na kterou část těla je tracker přiřazen?
tracker-settings-mounting_section = Poloha nasazení
tracker-settings-mounting_section-description = Na jakou stranu je tracker nasazený?
tracker-settings-mounting_section-edit = Upravit nasazení
tracker-settings-use_mag = Povolit magnetometr na tomto trackeru

# Multiline!
tracker-settings-use_mag-description = Má tento tracker používat svůj magnetometr ke snížení driftu, pokud je používání magnetometru povoleno? <b>Při přepínání této možnosti tracker nevypínejte!</b>

    Nejprve musíte povolit používání magnetometru, <magSetting>kliknutím sem přejdete do nastavení</magSetting>.
tracker-settings-use_mag-label = Povolit magnetometr

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Posun kosti
tracker-settings-bone_offset_section-description = Posun kosti od tohoto trackeru v metrech.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Název trackeru
tracker-settings-name_section-description = Třeba nějakou roztomilou přezdívku :)
tracker-settings-name_section-placeholder = Erimelova levá tlapka
tracker-settings-name_section-label = Název trackeru
tracker-settings-name_section-save_error = Název trackeru se nepodařilo uložit.
tracker-settings-forget = Zapomenout tracker
tracker-settings-forget-description = Odpojí tracker a odebere ho z aplikace { -app-name } včetně uložených nastavení (část těla, nasazení, název). Pokud je stále zapnutý, zobrazí se na domovské stránce mezi novými trackery, takže ho můžete znovu přidat.
tracker-settings-forget-label = Zapomenout tracker
tracker-settings-forget-modal-title = Zapomenout tento tracker?
tracker-settings-forget-modal-cancel = Zrušit
tracker-settings-forget-modal-confirm = Zapomenout tracker
tracker-settings-imu_graphs-title = Živá data trackeru
tracker-settings-imu_graphs-raw_accel = Nezpracované zrychlení
tracker-settings-imu_graphs-linear_accel = Lineární zrychlení
tracker-settings-imu_graphs-raw_rotation = Nezpracovaná rotace
tracker-settings-imu_graphs-rotation = Rotace
tracker-settings-imu_graphs-live-pause = Pozastavit živý přenos
tracker-settings-imu_graphs-live-resume = Obnovit živý přenos
tracker-settings-update-unavailable-v2 = Žádné vydání nebyla nalezena
tracker-settings-update-incompatible = Nelze aktualizovat. Nekompatibilní deska nebo verze firmwaru
tracker-settings-update-low-battery = Nelze provést aktualizaci. Baterie má méně než 50%
tracker-settings-update-up_to_date = Aktuální
tracker-settings-update-blocked = Aktualizace není k dispozici; není dostupná žádná jiná verze.
tracker-settings-update = Aktualizovat nyní
tracker-settings-update-title = Verze Firmwareu
tracker-settings-current-version = Současný
tracker-settings-latest-version = Nejnovější
tracker-settings-build-date = Datum sestavení
tracker-settings-bootloader = Bootloader
device-firmware-target = Cílová deska
device-firmware-size = Velikost firmwaru
device-firmware-ota = Protokol OTA
device-firmware-flash-base = Základní adresa flash
device-firmware-refresh = Obnovit informace o firmwaru
device-firmware-pending = Načítání…
device-firmware-success = Informace obnoveny
device-firmware-failed = Informace se nepodařilo obnovit

## Dongle settings
dongle-infos-model = Model
dongle-infos-hardware_revision = Revize hardwaru
dongle-status-connected = Připojeno
dongle-status-disconnected = Odpojeno
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Zpět na seznam trackerů
dongle-settings-title = Nastavení přijímače
dongle-settings-name_section = Název přijímače
dongle-settings-name_section-description = Třeba nějakou roztomilou přezdívku :)
dongle-settings-name_section-placeholder = Futurův USB bazmek
dongle-settings-update = Aktualizovat nyní
dongle-settings-update-title = Verze Firmwareu
dongle-settings-paired_trackers = Spárované trackery
dongle-settings-paired_trackers-empty = K tomuto přijímači zatím nejsou spárovány žádné trackery.
dongle-settings-pair = Spárovat tracker
dongle-settings-forget_tracker = Zapomenout
dongle-settings-forget_tracker_aria = Zapomenout { $name }
dongle-settings-telemetry-title = Živá telemetrie
dongle-settings-telemetry-select_trackers = Vybrat trackery
dongle-settings-telemetry-select_trackers-summary =
    { $total ->
    [one] { $count } z { $total } trackeru
    [few] { $count } z { $total } trackerů
    [many] { $count } z { $total } trackerů
    *[other] { $count } z { $total } trackerů
    }
dongle-settings-telemetry-show_min_max = Min/Max
dongle-settings-telemetry-chart_rssi = Síla signálu (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Ztráta paketů · %
dongle-settings-telemetry-chart_gaps = Výpadky paketů · prodlevy paketů vzhledem k TPS
dongle-settings-telemetry-footnote = Výpadky paketů označují úseky, kde byly aktualizace paketů zpožděny vzhledem ke frekvenci TPS trackeru. Tmavší a širší značky značí delší trvání výpadku.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Pozastavit živý přenos
dongle-settings-telemetry-live-resume = Obnovit živý přenos

## Tracker part card info
tracker-part_card-unassigned = Nepřiřazeno

## Body assignment menu
body_assignment_menu = Kde chcete, aby tento tracker byl?
body_assignment_menu-description = Vyberte, kam chcete tento tracker umístit. Nebo můžete spravovat všechny trackery najednou, místo jednoho po druhém.
body_assignment_menu-manage_trackers = Spravovat všechny trackery

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Varování:</b> Krční tracker může být smrtelný, pokud je popruh
    utažen příliš těsně. Popruh by mohl přerušit krevní oběh do hlavy!
tracker_selection_menu-neck_warning-done = Chápu riziko
tracker_selection_menu-neck_warning-cancel = Zrušit

## Mounting menu
mounting_selection_menu = Kde chcete, aby byl tento tracker umístěn?
mounting_selection_menu-close = Zavřít

## Sidebar settings
settings-advanced_section = Pokročilá nastavení
settings-sidebar-profiles = Profily
settings-profiles-settings = Profily nastavení
settings-profiles-settings-description = Vaše konfigurace: trackery, výstupy, resety, klávesové zkratky a všechna ostatní nastavení. Přepnutí se projeví okamžitě.
settings-profiles-user = Uživatelské profily
settings-profiles-user-description = Osoba nosící trackery: výška a tělesné proporce.
settings-profiles-new_settings = Nový profil
settings-profiles-new_user = Nový profil
settings-profiles-default_name = Profil { $n }
settings-profiles-start_from = Vycházet z
settings-profiles-start_from-defaults = Výchozí hodnoty
settings-profiles-start_from-copy = Kopie profilu { $name }
settings-profiles-name = Název profilu
settings-profiles-create = Vytvořit
settings-profiles-save = Uložit
settings-profiles-cancel = Zrušit
settings-profiles-rename = Přejmenovat
settings-profiles-duplicate = Duplikovat
settings-profiles-delete = Smazat
settings-profiles-delete-active = Chcete-li tento profil smazat, vyberte nejprve jiný
settings-profiles-delete_action = Smazat
settings-profiles-delete_confirm = Smazat profil „{ $name }“? Tuto akci nelze vrátit zpět.
settings-profiles-copy_name = { $name } kopie
settings-profiles-error-invalid_kind = Chybí typ profilu.
settings-profiles-error-invalid_name = Název může obsahovat pouze písmena, číslice, mezery, - a _, maximálně 64 znaků.
settings-profiles-error-already_exists = Profil s tímto názvem již existuje.
settings-profiles-error-not_found = Tento profil již neexistuje.
settings-profiles-error-is_active = Vybraný profil nelze smazat. Nejprve vyberte jiný.
settings-sidebar-search = Hledat v nastaveních a stránkách
settings-sidebar-search-empty = Hledání neodpovídají žádné výsledky
settings-sidebar-search-hint = Začněte psát pro vyhledávání ve všech nastaveních a stránkách
settings-sidebar-search-navigate = Navigovat
settings-sidebar-search-open = Otevřít
settings-sidebar-search-close = Zavřít
settings-search-section-page = Stránka
settings-search-manual_proportions = Ruční proporce
settings-sidebar-general = Obecné
settings-sidebar-outputs = Výstupy
settings-sidebar-routing = Směrování kostí
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Resety
settings-sidebar-continuous_calibration = Průběžná kalibrace
settings-sidebar-tracking = Sledování
settings-sidebar-trackers = Trackery
settings-sidebar-interface = Rozhraní
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap a VMC
settings-sidebar-utils = Nástroje
settings-sidebar-serial = Sériová konzole
settings-sidebar-logs = Protokoly
settings-sidebar-appearance = Vzhled
settings-sidebar-home = Domovská obrazovka
settings-sidebar-checklist = Přehled trackování
settings-sidebar-behavior = Chování
settings-sidebar-firmware-tool = Nástroj pro DIY firmware
settings-sidebar-vrc_warnings = Varovaní VRChat konfigurace
settings-sidebar-advanced = Pokročilé

## Bone routing settings
settings-routing = Směrování kostí
settings-routing-description = Vyberte, co jednotlivé výstupy odesílají.
    SteamVR/Monado, VRChat OSC a VMC mohou dostávat různou sadu částí těla.
settings-routing-mode = Režim směrování
settings-routing-automatic-label = Automatické směrování
settings-routing-automatic-description = Odešle každou kost do nejvhodnějšího výstupu, aby se nic neposílalo dvakrát. Vypnutím si výstupy pro každou kost vyberete sami.
settings-routing-bone = Kost
settings-routing-cell-required = Povinné pro tento výstup
settings-routing-cell-unavailable = Výstup není na této platformě dostupný
settings-routing-cell-duplicate = Kost je směrována na více výstupů, což může v aplikacích zobrazovat duplicitní trackery
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] se směruje
    [few] se směrují
    [many] se směruje
    *[other] se směrují
    } na více výstupů ({ $outputs }), což může v aplikacích zobrazovat duplicitní trackery.
settings-routing-outputs = Výstupy
settings-routing-bones = Kosti
settings-routing-bones-description = Vypněte automatické směrování, abyste si mohli vybrat kosti pro každý výstup sami.
settings-routing-legend-sent = Odesílá se
settings-routing-legend-not_sent = Podporováno, neodesílá se
settings-routing-legend-unsupported = Nepodporováno
settings-routing-legend-editable = Lze přepnout
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = Směrováno { $routed } z { $accepts } kostí
settings-routing-output-badge-sending = Odesílá
settings-routing-output-sending-description = Připojeno a přijímá kosti.
settings-routing-output-badge-stopped = Neběží
settings-routing-output-stopped-description = Ovladač SteamVR nebo Monado není připojen.
settings-routing-output-badge-idle = Nečinný
settings-routing-output-idle-description = Povoleno, ale vzdálený koncový bod nebyl nalezen.
settings-routing-output-badge-off = Vypnuto
settings-routing-output-off-description = Zakázáno v příslušném nastavení.
settings-routing-output-badge-empty = Nic nesměrováno
settings-routing-output-empty-description = Povoleno, ale nejsou sem směrovány žádné kosti.
settings-routing-output-badge-unavailable = Nedostupné
settings-routing-output-unavailable-description = Výstup není na této platformě dostupný.
settings-routing-group-spine = Páteř a trup
settings-routing-group-legs = Nohy
settings-routing-group-arms = Paže
settings-routing-group-fingers = Prsty
settings-routing-row-left_fingers = Prsty levé ruky
settings-routing-row-right_fingers = Prsty pravé ruky
settings-routing-group-toes = Prsty u nohou
settings-routing-row-left_toes = Prsty levé nohy
settings-routing-row-right_toes = Prsty pravé nohy
settings-routing-hands-warning = Když je připojen kompatibilní ovladač, { -app-name } dodává data o sledovaných kloubech prstů. Bez ovladače se místo něj použije virtuální ruka.
settings-routing-hands-question = Směrovat data této ruky do SteamVR?
settings-routing-hands-warning-cancel = Zrušit
settings-routing-hands-warning-done = Směrovat ruce
settings-routing-skeletal_hands = Pro sledování prstů směrujte data ruky do SteamVR. Ovládací prvky kompatibilního ovladače zůstanou funkční a ovladač dodá data o nesledovaných kloubech.
settings-routing-legs-foot_merge_note = U výstupů virtuálních trackerů se trackery kotníku (lýtka) a nohy pro každou nohu sloučí do jednoho trackeru nohy, takže se může odesílat méně trackerů, než nosíte. VMC stále posílá kosti lýtka a nohy odděleně.
settings-routing-virtual_hand_suppressed-note = Při záložním sledování ovladače dál funguje sledování prstů. Bez ovladače potřebuje virtuální ruka IMU na zápěstí a snímač na prstu téže ruky.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Nastavení ovladače SlimeVR, který používají SteamVR i Monado.
settings-driver-output_group = Výstup
settings-driver-data_group = Odesílaná data
settings-driver-enable = Zapnout
settings-driver-enable-description = Odesílá vaše trackery do SteamVR nebo Monado a přijímá trackery z nich prostřednictvím ovladače SlimeVR. Pokud je tato volba vypnutá, nebudou se moci k { -app-name } vůbec připojit.
settings-driver-status-title = Stav
settings-driver-status-connection = Připojení ovladače
settings-driver-status-badge-connected = Připojeno
settings-driver-status-badge-waiting = Čekání
settings-driver-status-badge-disabled = Vypnuto
settings-driver-status-badge-unavailable = Nedostupné
settings-driver-status-badge-not_sending = Neodesílá se
settings-driver-status-connection-connected = Ovladač je připojen a přijímá vaše trackery.
settings-driver-status-connection-input_only = Výstup virtuálních trackerů je vypnutý; vstup headsetu a ovladačů zůstává aktivní.
settings-driver-status-connection-no_trackers = Ovladač je připojen, ale neodesílají se žádné virtuální trackery.
settings-driver-status-connection-waiting = Čeká se na připojení SteamVR nebo Monado přes ovladač SlimeVR.
settings-driver-status-connection-disabled = Vypnuto, takže se nic nemůže připojit.
settings-driver-status-connection-unavailable = Tento výstup na této platformě neexistuje.
settings-driver-status-trackers = Virtuální trackery
settings-driver-status-trackers-count =
    { $count ->
    [one] 1 virtuální tracker
    [few] { $count } virtuální trackery
    *[other] { $count } virtuálních trackerů
    }
settings-driver-status-trackers-off = Odesílání trackerů do SteamVR je vypnuté. Vstup headsetu a ovladačů zůstává aktivní.
settings-driver-status-trackers-empty-auto = Momentálně nejsou k dispozici žádné virtuální trackery pro automatické odesílání. Zkontrolujte přiřazení trackerů a «Směrování kostí».
settings-driver-status-trackers-empty-manual = Momentálně se neodesílají žádné virtuální trackery. Zkontrolujte vybrané kosti ve «Směrování kostí» a nastavení sledování rukou.
settings-driver-foot_merge_note = Trackery kotníku (lýtka) a nohy se pro každou nohu sloučí do jednoho trackeru nohy, takže SteamVR / Monado může zobrazovat méně trackerů, než nosíte.
settings-driver-bones = Odesílané kosti
settings-driver-bones-description = Které kosti tento výstup odesílá, se nastavuje v sekci Směrování kostí.
settings-driver-bones-link = Otevřít Směrování kostí
settings-driver-velocity = Odesílat rychlost
settings-driver-velocity-description = Odesílá ovladači údaje o lineární a úhlové rychlosti. Umožňuje predikci polohy trackerů ve SteamVR/Monado a kompatibilitu s aplikacemi, které tato data očekávají.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Záložní sledování ovladačů
settings-driver-controller_fallback-description = Řídí ovladače SteamVR pomocí kalibrovaných IMU trackerů paže a ruky, když dojde ke ztrátě nebo odchýlení optického sledování ovladače. Vyžaduje integrovaný ovladač OpenVR { -app-name }.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Povolit záložní sledování ovladačů
settings-driver-controller_fallback-enable-description = Vyžaduje kalibrované IMU trackery nadloktí, předloktí a ruky na každé podporované ruce a 6DoF headset. Pro spárování pevného posunu proveďte Úplný reset s držením sledovaných ovladačů.
settings-driver-controller_fallback-deadzone = Mrtvá zóna pózy
settings-driver-controller_fallback-deadzone-description = Prahová vzdálenost mezi pozicí z IMU a pozicí ovladače, po jejímž překročení převezme řízení záloha.
settings-driver-controller_fallback-interpolation = Plynulé předání
settings-driver-controller_fallback-interpolation-description = Plynule prolíná pozici a rotaci ovladače při vstupu do záložního režimu a jeho opuštění v rozsahu interpolace.
settings-driver-controller_fallback-interpolation_range = Rozsah interpolace
settings-driver-controller_fallback-interpolation_range-description = Maximální vzdálenost, v níž se uplatňuje plynulé prolínání při předání. Větší skoky se přepnou okamžitě.
steamvr-fingers-reconnect-left = Chcete-li zapnout sledování prstů, vypněte a znovu zapněte levý ovladač.
steamvr-fingers-reconnect-right = Chcete-li zapnout sledování prstů, vypněte a znovu zapněte pravý ovladač.
steamvr-fingers-reconnect-both = Chcete-li zapnout sledování prstů, vypněte a znovu zapněte oba ovladače.
settings-driver-controller_fallback-left_hand = Levý ovladač
settings-driver-controller_fallback-right_hand = Pravý ovladač
settings-driver-controller_fallback-virtual_hand_suppressed = Virtuální tracker zápěstí je pozastaven, aby se poloha nehlásila dvakrát. Sledování prstů je k dispozici.
settings-driver-controller_fallback-hook-peer_unsupported = Připojený ovladač nepodporuje rozšíření záložního sledování ovladačů. Přepněte na integrovaný ovladač OpenVR { -app-name }.
settings-driver-controller_fallback-hook-runtime_unsupported = Zachytávání pózy ovladače není na architektuře této platformy podporováno.
settings-driver-controller_fallback-hook-install_failed = V této relaci se nepodařilo nainstalovat zachytávač pózy ovladače SteamVR.
settings-driver-controller_fallback-state-unavailable = Nedostupné
settings-driver-controller_fallback-state-checking = Kontrola
settings-driver-controller_fallback-state-needs_full_reset = Vyžaduje úplný reset
settings-driver-controller_fallback-state-pairing = Párování
settings-driver-controller_fallback-state-armed = Připraveno
settings-driver-controller_fallback-state-overriding = Záloha aktivní
settings-driver-controller_fallback-state-recovering = Předávání zpět
settings-driver-controller_fallback-state-suspended = Pozastaveno
settings-driver-controller_fallback-state_desc-unavailable = Záložní sledování není pro tuto ruku aktivní.
settings-driver-controller_fallback-state_desc-checking = Ověřování souřadnicového rámce ovladače vůči SteamVR před aktivací pohotovosti.
settings-driver-controller_fallback-state_desc-needs_full_reset = Proveďte Úplný reset s držením sledovaného ovladače pro spárování posunu.
settings-driver-controller_fallback-state_desc-pairing = Držte ruku krátce v klidu pro uzamčení posunu mezi ovladačem a rukou.
settings-driver-controller_fallback-state_desc-armed = Monitoruje optické sledování ovladače; připraveno převzít řízení při ztrátě signálu.
settings-driver-controller_fallback-state_desc-overriding = Póza ovladače je řízena pomocí IMU trackerů paže a ruky.
settings-driver-controller_fallback-state_desc-recovering = Plynulý návrat k nativnímu sledování ovladače.
settings-driver-controller_fallback-state_desc-suspended = Dočasně pozastaveno, dokud je sledování pozastaveno nebo jsou data IMU zastaralá.
settings-driver-controller_fallback-availability-missing_hand_imu = Přiřaďte k této ruce fyzický IMU tracker.
settings-driver-controller_fallback-availability-missing_arm_imu = Přiřaďte na této straně fyzické IMU trackery nadloktí a předloktí.
settings-driver-controller_fallback-availability-needs_imu_calibration = Nejprve proveďte Úplný reset pro kalibraci IMU paže a ruky.
settings-driver-controller_fallback-availability-source_unavailable = Jeden nebo více IMU trackerů paže či ruky je offline nebo nedostupných.
settings-driver-controller_fallback-availability-no_positional_head = Čekání na aktuální polohu 6DoF headsetu.
settings-driver-controller_fallback-availability-depends_on_controller = Řetězec paže závisí na ovladači SteamVR; přiřaďte fyzické IMU, abyste předešli zpětnovazební smyčce.
settings-driver-controller_fallback-availability-paused = Sledování je momentálně pozastaveno.
settings-driver-controller_fallback-availability-reset_in_progress = Probíhá resetování.
settings-driver-controller_fallback-reason-tracking_lost = Nativní sledování ovladače bylo ztraceno; řízeno z IMU.
settings-driver-controller_fallback-reason-stalled = Datový tok pózy nativního ovladače se zastavil; řízeno z IMU.
settings-driver-controller_fallback-reason-diverged = Póza ovladače se odchýlila za mrtvou zónu; řízeno z IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = Pohybujte ovladačem mírně v zorném poli, abyste potvrdili obnovení optického sledování.
settings-driver-controller_fallback-reason-native_model_disagreement = Nativní ovladač se pohybuje plynule, ale nesouhlasí s pózou z IMU; proveďte Úplný reset pro novou kalibraci.
settings-driver-controller_fallback-reason-transform_mismatch = Autotest souřadnicového rámce ovladače neodpovídal hrubým pózám SteamVR; přepsání bylo z bezpečnostních důvodů zakázáno.
settings-driver-controller_fallback-reason-no_controller = Pro tuto ruku nebyl zjištěn žádný připojený ovladač SteamVR.
settings-driver-controller_fallback-reason-space_unknown = Čekání na transformaci herního prostoru pro stání ve SteamVR.
settings-driver-controller_fallback-reason-source_stale = Datový tok pózy IMU paže/ruky zastaral; řízení bylo vráceno nativnímu sledování.
settings-driver-controller_fallback-reason-budget_exhausted = Časový limit krátkého zakrytí vypršel. Čeká se na obnovení sledování ovladače.
settings-driver-controller_fallback-mode-two_imu_armed = IMU na paži a předloktí jsou připraveny převzít sledování při krátkém zakrytí.
settings-driver-controller_fallback-mode-two_imu_overriding = Při krátkém zakrytí zajišťují sledování IMU na paži a předloktí.

## Tracker mechanics
settings-general-mounting_method = Metoda kalibrace upevnění
settings-general-mounting_method-pose_only = Používá se pouze při kalibraci upevnění pomocí pózy.
settings-general-mounting_method-description = Která metoda kalibrace upevnění se použije ke kalibraci orientace upevnění trackerů.
settings-general-tracker_mechanics-filtering = Filtrování
settings-general-tracker_mechanics-filtering-smoothing-strength = Síla vyhlazování
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Vyhlazuje pohyb. Nastavte na 0 pro vypnutí.
settings-general-tracker_mechanics-filtering-prediction-strength = Síla predikce
settings-general-tracker_mechanics-filtering-prediction-strength-description = Kompenzuje latenci. Nastavte na 0 pro vypnutí.
settings-general-fk_settings-reset_behaviour_group = Chování při resetu
settings-general-tracker_mechanics-yaw-reset-smooth-time = Čas vyhlazení resetu svislé osy (0s pro vypnutí vyhlazení)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Vyhladí rotaci trackerů při resetu osy yaw. Hodnota 0 s vyhlazování vypne.
settings-general-tracker_mechanics-save_mounting_reset = Uložit automatickou kalibraci obnovení připevnění
settings-general-tracker_mechanics-save_mounting_reset-description = Uloží automatické kalibrování resetování umístění pro trackery mezi restarty. Užitečné
    pokud máte oblek, na kterém se umístění trackeru nemění mezi relacemi. <b>Nedoporučováno pro uživatele s běžnou sestavou</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Automatický horizontální reset vleže
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Automaticky zarovná horizontální vybočení podle podélných os hlavy a kostí, když ležíte na zádech nebo na boku.
    Při resetu na boku mějte nohy natažené a bradu v neutrální poloze.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = Na iPadu s čipem řady M zapněte SlimeNRF v Nastavení → Obecné → Ovladače.
hid-forward-title = Vzdálené přijímače
hid-forward-description = Přijímejte nebo přeposílejte USB přijímače SlimeNRF po síti.
hid-forward-host = Přijímat
hid-forward-relay = Přeposílat
hid-forward-host-help = Používejte přijímače připojené k jinému zařízení. Spusťte naslouchání a spárujte obě zařízení.
hid-forward-relay-help = Přeposílejte USB přijímače důvěryhodnému hostiteli. Může je ovládat a aktualizovat jejich firmware.
hid-forward-name = Název zařízení
hid-forward-port = Port UDP
hid-forward-port-error = Zadejte port od 1 do 65535.
hid-forward-target = Adresa hostitele nebo odkaz pro párování
hid-forward-search = Najít hostitele
hid-forward-searching = Hledají se hostitelé v této síti…
hid-forward-verify = Porovnejte kódy na obou zařízeních. Párování potvrďte pouze při shodě.
hid-forward-match = Kódy se shodují
hid-forward-reject = Odmítnout
hid-forward-wait = Čeká se na druhé zařízení…
hid-forward-link-help = Pro ruční párování použijte tuto adresu nebo soukromě pošlete jednorázový odkaz. Nový odkaz zruší předchozí.
hid-forward-copy = Kopírovat odkaz pro párování
hid-forward-cancel-link = Zrušit odkaz
hid-forward-trusted = Důvěryhodná zařízení
hid-forward-forget = Zapomenout „{ $name }“?
hid-forward-remote = Vzdálený
hid-forward-network = Ztráty v síti { $loss }
hid-forward-radio = Rádiové ztráty { $loss }
hid-forward-jitter = Kolísání { $time }
hid-forward-redundancy = Redundance { $mode }
hid-forward-permission = Přístup k místní síti
hid-forward-permission-help = Povolte přístup k vyhledání zařízení a připojení k hostiteli ve vaší síti.
hid-forward-allow = Povolit přístup
hid-forward-awake = Při přeposílání ponechat displej zapnutý
hid-forward-awake-help = Wi-Fi s nízkou latencí funguje pouze se zapnutým displejem a aplikací v popředí.
hid-forward-active = Aktivní trackery a přeposílané přijímače · { $count }
hid-forward-invalid-target = Zadejte platnou adresu hostitele a port nebo odkaz pro párování.
hid-forward-denied = Párování bylo odmítnuto nebo vypršelo. Začněte znovu na obou zařízeních.
hid-forward-pin-changed = Identita hostitele se změnila. Před odstraněním uložené identity zařízení ověřte.
hid-forward-interfaces = Dostupná rozhraní
hid-forward-redundancy-mode = Redundance pohybu
hid-forward-redundancy-mode-help = Automatický režim zapíná kopie paketů jen při zjištění ztráty v síti. Pro rušenou Wi-Fi nebo testování můžete vynutit pevnou úroveň.
hid-forward-redundancy-auto = Automaticky
hid-forward-redundancy-off = Vypnuto
hid-forward-redundancy-copy1 = Vynutit Copy-1
hid-forward-redundancy-copy2 = Vynutit Copy-2
hid-forward-battery = Využití baterie na pozadí
hid-forward-battery-restricted = Optimalizováno
hid-forward-battery-unrestricted = Bez omezení
hid-forward-battery-restricted-help = Optimalizace baterie může po zhasnutí obrazovky přenos pozastavit nebo odpojit. Pro spolehlivé předávání při vypnuté obrazovce povolte neomezený běh na pozadí.
hid-forward-battery-unrestricted-help = Neomezený běh na pozadí je povolen. Některá zařízení mohou při zhasnuté obrazovce nadále omezovat latenci Wi-Fi nebo napájení USB.
hid-forward-battery-allow = Povolit bez omezení
hid-forward-service-inactive = Služba sledování Androidu v popředí neběží. Otevřete aplikaci znovu nebo v nastavení systému povolte oznámení a běh na pozadí.
settings-general-tracker_mechanics-magnetometer_group = Magnetometr · Wi-Fi trackery
settings-general-tracker_mechanics-connection_group = Připojení
settings-general-tracker_mechanics-use_mag_on_all_trackers = Použít magnetometr na všech IMU trackerech, které jej podporují
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Použije magnetometr u všech trackerů s kompatibilním firmwarem, což snižuje drift ve stabilním magnetickém prostředí.
    Lze zakázat jednotlivě v nastavení trackeru. <b>Během přepínání tohoto nastavení žádný tracker nevypínejte!</b>
settings-general-tracker_mechanics-trackers_over_usb = Trackery přes USB
settings-general-tracker_mechanics-trackers_over_usb-description = Povolí příjem dat HID trackerů přes USB. Ujistěte se, že připojené trackery mají povolené <b>připojení přes HID</b>!
settings-general-tracker_mechanics-timeout_delay = Časový limit odpojení
settings-general-tracker_mechanics-timeout_delay-description = Jak dlouho trvá, než je tracker při ztrátě spojení označen jako „{ tracker-status-disconnected }“.
settings-continuous_calibration-description = Každý 6osý tracker v klidu sám koriguje drift směru (yaw). Při pohybu kalibrace využívá pohyb kloubů a posun trupu. Při rychlých otočkách a nárazech se korekce nohou pozastaví. Trackery s magnetometrem nebo optickou referencí si zachovávají vlastní směr.
settings-continuous_calibration-enabled-label = Povolit průběžnou kalibraci
settings-continuous_calibration-enabled-label-description = Zapne nebo vypne automatickou stabilizaci driftu směru u všech 6osých IMU trackerů bez směrové reference. Vypnutí vymaže naučené korekce směru.
settings-continuous_calibration-status_group = Stav
settings-continuous_calibration-status-correction = Korekce
settings-continuous_calibration-status-position = Aktuálně rozpoznaná poloha
settings-continuous_calibration-position-unknown = Nerozpoznáno
settings-continuous_calibration-position-standing = Vstoje
settings-continuous_calibration-position-sitting = Vsedě
settings-continuous_calibration-position-flat = Na podlaze
settings-continuous_calibration-position-kneeling = Vkleče
settings-continuous_calibration-trackers-missing = Chybí tracker pro: { $parts }.
settings-continuous_calibration-status-badge-disabled = Vypnuto
settings-continuous_calibration-status-badge-correcting = Aktivní
settings-continuous_calibration-status-badge-not_correcting = Nekoriguje
settings-continuous_calibration-status-text-disabled = Povolte průběžnou kalibraci pro automatickou stabilizaci driftu směru 6osých IMU trackerů.
settings-continuous_calibration-status-text-correcting = Když pohyb ztěžuje měření driftu, kalibrace zachová poslední korekci.
settings-continuous_calibration-trackers_group = Aktivní trackery
settings-continuous_calibration-tracker-tracking = Sledování
settings-continuous_calibration-tracker-bypass-mag = Magnetometr
settings-continuous_calibration-tracker-bypass-ref = Optická reference
settings-continuous_calibration-tracker-none = Zatím nejsou připojeny žádné přiřazené trackery.
settings-continuous_calibration-tracker-sigma = Nejistota ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Uchycení ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Pohybující se trackery se v této póze nekorigují.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Připraveno
settings-continuous_calibration-status-badge-pose-not_recorded = Nenahráno
settings-continuous_calibration-status-badge-pose-disabled = Vypnuto
settings-continuous_calibration-status-badge-pose-unknown = Nerozpoznáno
settings-continuous_calibration-status-pose-ready = Pomocí této pózy lze korigovat pohybující se trackery.
settings-continuous_calibration-status-pose-not_recorded = Nahrajte tuto pózu, aby bylo možné v ní korigovat pohybující se trackery.
settings-continuous_calibration-status-pose-disabled = Tato póza je vypnutá, takže se v ní pohybující se trackery nekorigují.
settings-continuous_calibration-status-pose-unknown = Vaše poloha neodpovídá žádné póze, takže se pohybující se trackery nekorigují.
settings-continuous_calibration-status-largest_correction = Největší korekce
settings-continuous_calibration-status-largest_correction-part = { $part }, od posledního resetu.
settings-continuous_calibration-status-largest_correction-none = Od posledního resetu nebyl korigován žádný tracker.
settings-continuous_calibration-status-largest_correction-off = Když je průběžná kalibrace vypnutá, nic se nekoriguje.
settings-continuous_calibration-poses_group = Uvolněné pózy
settings-continuous_calibration-poses_group-description = Stay Aligned potřebuje vědět, jak máte uvolněné nohy v každé póze, ve které hrajete. Nahrajte ty, které používáte. Používají se jen nohy a trup; paže a ruce mohou být kdekoli.
settings-continuous_calibration-pose-standing = Stání
settings-continuous_calibration-pose-standing-description = Stůjte uvolněně s nohama v přirozeném postoji.
settings-continuous_calibration-pose-sitting = Sezení na židli
settings-continuous_calibration-pose-sitting-description = Seďte uvolněně na židli s chodidly na podlaze.
settings-continuous_calibration-pose-flat = Sezení na podlaze nebo ležení na zádech
settings-continuous_calibration-pose-flat-description = Seďte uvolněně na podlaze s nohama nataženýma před sebou.
settings-continuous_calibration-badge-recorded = Nahráno
settings-continuous_calibration-badge-not_recorded = Nenahráno
settings-continuous_calibration-badge-default = Výchozí
settings-continuous_calibration-record = Nahrát
settings-continuous_calibration-record_again = Nahrát znovu
settings-continuous_calibration-toggle-record_first = Nejprve tuto pózu nahrajte
settings-continuous_calibration-debug-label = Ladění
settings-continuous_calibration-debug-description = Při hlášení problémů s průběžnou kalibrací přiložte své nastavení.
settings-continuous_calibration-debug-copy-label = Zkopírovat nastavení do schránky
settings-continuous_calibration-debug-copy-short = Kopírovat

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Zrušit
settings-continuous_calibration-recorder-step-trackers = Trackery
settings-continuous_calibration-recorder-step-full_reset = Úplný reset
settings-continuous_calibration-recorder-step-mounting = Kalibrace upevnění
settings-continuous_calibration-recorder-step-feet_mounting = Kalibrace chodidel
settings-continuous_calibration-recorder-step-record = Nahrát pózu
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned vyžaduje tracker na hrudi, v pase nebo na bocích a navíc oba stehenní a oba kotníkové trackery.
settings-continuous_calibration-recorder-trackers-assign = Přiřadit trackery
settings-continuous_calibration-recorder-full_reset-intro = Pózy se měří ze zkalibrovaných trackerů, takže vaše trackery nejprve potřebují úplný reset.
settings-continuous_calibration-recorder-mounting-intro = Směr nohou se měří podle toho, jak jsou trackery upevněny, takže je potřeba je nejprve zkalibrovat.
settings-continuous_calibration-recorder-feet_mounting-intro = Úhly chodidel se měří podle toho, jak jsou upevněny trackery na chodidlech, a chodidla mají vlastní kalibraci.
settings-continuous_calibration-recorder-arms = Paže a ruce mohou být kdekoli.
settings-continuous_calibration-recorder-record-step-0 = 1. Stiskněte „Spustit“ a zaujměte pózu.
settings-continuous_calibration-recorder-record-step-1 = 2. Zůstaňte v klidu. Póza se uloží, jakmile budou všechny trackery v klidu.
settings-continuous_calibration-recorder-start = Spustit
settings-continuous_calibration-recorder-start_over = Začít znovu
settings-continuous_calibration-recorder-try_again = Zkusit znovu
settings-continuous_calibration-recorder-redo_preparation = Zopakovat přípravu
settings-continuous_calibration-recorder-live-hold = Držte pózu a udržujte trackery v klidu.
settings-continuous_calibration-recorder-live-wrong_pose = Nesprávná póza.
settings-continuous_calibration-recorder-live-detected = Rozpoznáno: { $position }.
settings-continuous_calibration-recorder-live-not_still = Některé trackery nezůstaly v klidu.
settings-continuous_calibration-recorder-live-missing = Některé trackery chybí.
settings-continuous_calibration-recorder-live-not_calibrated = Vaše trackery nejprve potřebují reset.
settings-continuous_calibration-recorder-part-upper_body = Horní část těla
settings-continuous_calibration-recorder-state-still = V klidu
settings-continuous_calibration-recorder-state-moving = V pohybu

## Keybinds Page
settings-keybinds-description = Změňte klávesové zkratky pro různé akce
keybind_config-keybind_name = Klávesová zkratka
keybind_config-keybind_value = Kombinace
keybind_config-keybind_delay = Prodleva (sekundy)
settings-keybinds_full-reset = Úplný reset
settings-keybinds_yaw-reset = Reset osy yaw
settings-keybinds_mounting-reset = Reset upevnění
settings-keybinds_feet-mounting-reset = Reset upevnění chodidel
settings-keybinds_pause-tracking = Pozastavit sledování
settings-keybinds_reset-all-button = Obnovit vše
settings-keybinds-system-managed-description = Vaše desktopové prostředí spravuje globální zkratky samo, proto je nutné je změnit v nastavení systému.
settings-keybinds-open-system-settings-button = Otevřít nastavení systému
settings-keybinds-system-managed-hint = Nastavit v nastavení systému
settings-keybinds-unsupported-description = Globální klávesové zkratky nejsou na této platformě podporovány.
settings-sidebar-keybinds = Klávesové zkratky
settings-keybinds-recorder-modal-title = Přiřadit klávesovou zkratku pro
settings-keybinds-recorder-modal-unbind-button = Zrušit přiřazení
settings-keybinds-recorder-modal-done-button = Hotovo
settings-keybinds-recorder-modal-cancel-button = Zrušit
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Již použito pro { $name }
settings-keybinds-click-to-record = Kliknutím nahrajete zkratku
settings-keybinds-change-shortcut = Kliknutím změníte zkratku
settings-keybinds-reset-single = Obnovit výchozí zkratku
settings-reset-single = Obnovit výchozí hodnotu tohoto nastavení
settings-keybinds-recorder-hint-recording = Podržte požadované klávesy a poté je uvolněte
settings-keybinds-error-unsupported-key = Tuto klávesu nelze ve zkratce použít
settings-keybinds-error-add-modifier = Podržte s touto klávesou Ctrl, Alt nebo Super

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Clip podlahy

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Korekce bruslení
settings-general-fk_settings-leg_tweak-toe_snap = Přichycení špiček
settings-general-fk_settings-leg_tweak-foot_plant = Narovnání chodidla
settings-general-fk_settings-leg_tweak-skating_correction-amount = Síla korekce "bruslení"
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Vyšší hodnota povede k agresivnější korekci na úkor přesnosti při některých pohybech.
settings-general-fk_settings-leg_tweak-skating_correction-description = Koriguje klouzání nohou, ale může snížit přesnost při některých pohybech.
settings-general-fk_settings-leg_tweak-floor_clip-description = Zabraňuje propadání chodidel podlahou tím, že je v takovém případě posune nahoru.
settings-general-fk_settings-leg_tweak-toe_snap-description = Pokud nepoužíváte trackery na nohy, odhaduje natočení chodidel při stoupnutí na špičky.
settings-general-fk_settings-leg_tweak-foot_plant-description = Pokud nepoužíváte trackery na nohy, udržuje chodidla rovnoběžně se zemí, když se jí dotknou.
settings-general-fk_settings-leg_fk = Sledování nohou
settings-general-fk_settings-knee_separation = Úhel rozestupu kolen
settings-general-fk_settings-knee_separation-description = Kladné hodnoty oddálí kolena, záporné je přiblíží. Úhel platí pro každé stehno.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Vynutit kalibraci nasazení pro trackery nohou
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Vynutit kalibraci nasazení na nohy během kalibrace nasazení na tělo.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Úhel vytočení chodidel při kalibraci pózou
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Předpokládaný úhel vytočení špiček ven během kalibrace nasazení pózou. Výchozí hodnota je 0 stupňů.
settings-general-fk_settings-constraints_group = Omezení
settings-general-fk_settings-enforce_joint_constraints = Limity kostry
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Zabránit rotaci kloubům za jejich limit
settings-general-fk_settings-position_group = Sledování polohy
settings-general-fk_settings-ik = Data pozice
settings-general-fk_settings-ik-use_position-description = Používá údaje o poloze z trackerů, které je poskytují, pro inverzní kinematiku (IK). Po zapnutí nezapomeňte provést úplný reset a znovu provést kalibraci ve hře.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Resetovat orientaci HMD
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Resetuje vertikální rotaci VR headsetu při úplném resetu. Užitečné při nošení na čele pro VTubing nebo snímání pohybu (mocap). Pro běžné VR nezapínejte.
settings-general-fk_settings-arms_mounting_reset_mode = Režim resetu nasazení paží
settings-general-fk_settings-arms_mounting_reset_mode-description = Změňte, jaká poloha paží se očekává při resetu nasazení.
settings-general-fk_settings-arms_mounting_reset_mode-back = Dozadu
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Očekává nadloktí směřující dozadu a předloktí dopředu. Doporučeno pro VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T-póza
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Očekává paže upažené do stran.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Dopředu
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Očekává paže předpažené dopředu. Doporučeno pro VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Poměry kostry
settings-general-fk_settings-skeleton_settings-ratios-description = Upravte chování kostry. Po změně těchto hodnot může být nutné upravit vaše tělesné proporce.
settings-general-fk_settings-skeleton_settings-spine_curvature = Zakřivení páteře
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Jak moc se páteř při ohýbání prohýbá místo toho, aby zůstala rovná. Nižší hodnota zajistí tužší pohyby, vyšší hodnota pružnější pohyby.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Odhadovat chybějící trackery páteře shora dolů
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Určuje, jak moc se při chybějících trackerech páteře spoléhat na spodní trackery místo horních. Nižší hodnota lépe izoluje pohyb boků, vyšší zvyšuje stabilitu vleže.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Interpolovat otočení stehen podle lýtek
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Jak moc otočení stehen sleduje pohyby lýtek. Použijte nižší hodnotu pro snímání pohybu nebo vyšší pro VR.
settings-general-fk_settings-knee_alignment = Kompenzace zarovnání bérce
settings-general-fk_settings-knee_alignment-description = Kompenzuje vybočení (valgus) nebo vbočení (varus) bérce zvlášť ve stoji a při pokrčení kolen o 90°. Kladné hodnoty vyklánějí kotníky ven, záporné dovnitř.
settings-general-fk_settings-knee_alignment-standing_left = Levý bérec (ve stoji)
settings-general-fk_settings-knee_alignment-standing_left-description = Odchylka náklonu levé holeně ven (+) nebo dovnitř (-) při rovném stoji.
settings-general-fk_settings-knee_alignment-standing_right = Pravý bérec (ve stoji)
settings-general-fk_settings-knee_alignment-standing_right-description = Odchylka náklonu pravé holeně ven (+) nebo dovnitř (-) při rovném stoji.
settings-general-fk_settings-knee_alignment-bent_left = Levý bérec (pokrčení 90°)
settings-general-fk_settings-knee_alignment-bent_left-description = Náklon levé holeně ven (+) nebo dovnitř (-) při koleni pokrčeném v úhlu 90° (např. vsedě).
settings-general-fk_settings-knee_alignment-bent_right = Pravý bérec (pokrčení 90°)
settings-general-fk_settings-knee_alignment-bent_right-description = Náklon pravé holeně ven (+) nebo dovnitř (-) při koleni pokrčeném v úhlu 90° (např. vsedě).
settings-general-fk_settings-self_localization-title = Režim Mocap
settings-general-fk_settings-self_localization-description = Pokud není k dispozici poloha hlavy, odhaduje posun těla. Naměřená poloha hlavy má přednost. Pro BVH ani VMC není tento režim nutný.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Akce trackerů
settings-general-gesture_control-description = Umožňuje spouštět resetování klepnutím na tracker. Sledovací zařízení umístěné nejvýše na vašem hrudníku slouží k Rychlému-Resetování, tracker umístěný nejvýše na levé noze se používá pro Resetování, a tracker umístěný nejvýše na pravé noze se používá pro Resetování Montáže. Je třeba zmínit, že aby bylo klepnutí zaregistrováno, klepnutí musí být provedena do 0.6 vteřin.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] { $amount } klepnutí
    [few] { $amount } klepnutí
    *[other] { $amount } klepnutí
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 tracker
    [few] { $amount } trackerů
    [many] { $amount } trackerů
    *[other] { $amount } trackerů
    }
settings-general-gesture_control-BUTTON = Tlačítko
settings-general-gesture_control-TAP = Klepnutí
settings-general-gesture_control-BOTH = Obojí
settings-general-gesture_control-column-action = Akce
settings-general-gesture_control-column-tracker = Tracker
settings-general-gesture_control-column-method = Způsob
settings-general-gesture_control-column-taps = Klepnutí
settings-general-gesture_control-column-delay = Prodleva
settings-general-gesture_control-yawReset-name = Reset natočení (Yaw)
settings-general-gesture_control-fullReset-name = Úplný reset
settings-general-gesture_control-mountingReset-name = Kalibrace nasazení

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Počet trackerů nad prahem klepnutí
settings-general-gesture_control-numberTrackersOverThreshold-description = Zvyšte tuto hodnotu, pokud detekce klepnutí nefunguje. Nezvyšujte ji více, než je nutné, abyste předešli falešným spuštěním.

## Appearance settings
settings-interface-appearance = Vzhled
settings-interface-appearance-text_group = Text
settings-interface-appearance-language_group = Jazyk
settings-utils-advanced-developer_group = Vývojář
settings-general-interface-dev_mode = Vývojářský režim
settings-general-interface-dev_mode-description = Tento režim může být užitečný, pokud potřebujete podrobné údaje nebo omunikovat s trackerama na pokročilejší úrovni.
settings-general-interface-theme = Barva tématu
settings-general-interface-theme-description = Barvy použité v celém rozhraní.
settings-general-interface-lang = Zvolte jazyk
settings-general-interface-lang-description = Změňte výchozí jazyk, který chcete používat.
settings-general-interface-lang-placeholder = Zvolte jazyk, který chcete používat.

# Keep the font name untranslated
settings-interface-appearance-font = Font rozhraní
settings-interface-appearance-font-description = Tohle mění font který používá rozhraní
settings-interface-appearance-font-placeholder = Toto změní písmo používané v rozhraní.
settings-interface-appearance-font-os_font = Systémový font
settings-interface-appearance-font-dangofbt_font = Výchozí font
settings-interface-appearance-font_size = Výchozí velikost písma
settings-interface-appearance-font_size-description = Toto ovlivňuje velikost písma celého rozhraní, s výjimkou panelu nastavení.

## Notification settings
settings-general-interface-feedback_sound = Zvuk zpětné vazby
settings-general-interface-feedback_sound-description = Tato možnost spustí zvuk, když je aktivován reset.
settings-general-interface-feedback_sound-volume = Hlasitost zvuku zpětné vazby
settings-general-interface-feedback_sound-volume-description = Hlasitost zvuku při resetu.
settings-general-interface-connected_trackers_warning = Upozornění o připojených trackerů
settings-general-interface-connected_trackers_warning-description = Tato možnost zobrazí vyskakovací okno pokaždé, když se pokusíte opustit { -app-name }, když máte připojen jeden nebo více trackerů. Připomene vám, abyste vypnuli své trackery, až budete hotovi, abyste prodloužili životnost baterie.

## Behavior settings
settings-interface-behavior = Chování
settings-interface-notifications = Oznámení
settings-interface-behavior-desktop_group = Plocha
settings-interface-behavior-input_group = Vstup
settings-interface-behavior-privacy_group = Soukromí
settings-general-interface-use_tray = Minimalizovat do oznamovací oblasti
settings-general-interface-use_tray-description = Umožňuje vám zavřít okno, aniž byste zavřeli { -app-name } Server, takže ho můžete nadále používat bez rozhraní.
settings-general-interface-discord_presence = Sdílet aktivitu na Discordu
settings-general-interface-discord_presence-description = Sdělí Discord klientu, že používáte { -app-name } společně s počtem trackerů IMU, které používáte.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Používá { -app-name }
    [one] Používá 1 tracker
    [few] Používá { $amount } trackery
    [many] Používá { $amount } trackeru
    *[other] Používá { $amount } trackerů
    }
settings-interface-behavior-error_tracking = Sběr chyb prostřednictvím Sentry.io
settings-interface-behavior-error_tracking-label = Odeslat chyby vývojářům
settings-interface-behavior-error_tracking-summary = Sdílejte hlášení o chybách a diagnostická data, aby bylo možné najít a opravit chyby.
settings-interface-behavior-error_tracking-unconfigured = Není nastaven cíl pro hlášení chyb. Hlášení se neodesílají na server SlimeVR ani na žádný externí server.
settings-interface-behavior-error_tracking-no_personal_data = <b>Neshromažďujeme osobní údaje</b>, jako je vaše IP adresa nebo přihlašovací údaje k bezdrátové síti. { -app-name } si váží vašeho soukromí!
settings-interface-behavior-error_tracking-collects = Abychom vám mohli poskytnout co nejlepší uživatelský zážitek, shromažďujeme:
settings-interface-behavior-error_tracking-collects-errors = Hlášení o chybách a metriky výkonu
settings-interface-behavior-error_tracking-collects-system = Informace o operačním systému a hardwaru trackerů
settings-interface-behavior-error_tracking-collects-recordings = Záznamy rozhraní { -app-name } (textová pole jsou skryta)
settings-interface-behavior-error_tracking-collects-usage = Které funkce používáte
settings-interface-behavior-error_tracking-collects-proportions = Vaše tělesné proporce, které nám pomáhají vylepšovat automatické proporce
settings-interface-behavior-error_tracking-footer = Tato data jsou propojena s náhodným ID, nikoli s vaší identitou, a pomáhají nám odhalovat chyby a problémy v { -app-name }. Shromažďují se prostřednictvím služby Sentry.io.
settings-interface-behavior-error_tracking-details = Co shromažďujeme
settings-interface-behavior-bvh_directory = Cesta pro uložení BVH záznamů
settings-interface-behavior-bvh_directory-description = Pokud chcete soubor vybírat pokaždé, nechte pole prázdné. Změny se projeví od příštího záznamu.
settings-interface-behavior-bvh_directory-label = Lokace pro BVH nahrávky
settings-interface-behavior-bvh_directory-browse = Vybrat složku…
settings-interface-behavior-bvh_directory-clear = Vymazat
settings-interface-behavior-bvh_directory-placeholder = Pokaždé se zeptat, kam uložit
settings-interface-behavior-skeleton_mesh = Styl náhledu kostry
settings-interface-behavior-skeleton_mesh-description = Vykreslí náhled těla pomocí plných 3D tvarů namísto jednoduchých čar. Na slabších počítačích tuto možnost vypněte.
settings-interface-behavior-skeleton_mesh-label = Použít 3D tvary
settings-interface-behavior-skeleton_mesh-lines = Čáry
settings-interface-behavior-skeleton_mesh-mesh = 3D tvary
settings-interface-behavior-controller_nav = Navigace herním ovladačem
settings-interface-behavior-controller_nav-description = Pohybujte se v rozhraní pomocí herního ovladače: směrový kříž (D-pad) nebo levá páčka přepínají mezi ovládacími prvky, tlačítko A potvrzuje, B vrací zpět (pouze když je ovladač připojen). Podržením Ctrl nebo Alt se šipkami posouváte výběr stejným způsobem kdykoli.

## Serial settings
settings-serial = Sériová Konzole

# This cares about multilines
settings-serial-description = Jedná se o přímý informační kanál pro sériovou komunikaci.
    Může být užitečné, pokud potřebujete zjistit, zda se firmware chová špatně.
settings-serial-connection_lost = Sériové připojení bylo ztraceno. Opětovné připojování...
settings-serial-busy = Port je používán aktualizací firmwaru, konzole bude poté obnovena
settings-serial-opening = Otevírání sériového portu...
settings-serial-open_failed = Nepodařilo se otevřít sériový port. Zkontrolujte, zda jej nepoužívá jiný program a zda k němu máte oprávnění.
settings-serial-no_port = Není vybráno žádné sériové zařízení
settings-serial-reboot = Restartovat
settings-serial-factory_reset = Obnovení do továrního nastavení

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Varování</b> Toto obnoví tovární nastavení trackeru.
    To znamená, že nastavení Wi-Fi a kalibrace <b>budou ztracena!</b>
settings-serial-factory_reset-warning-ok = Vím, co dělám
settings-serial-factory_reset-warning-cancel = Zrušit
settings-serial-serial_select = Vyberte sériový port
settings-serial-get_wifi_scan = Skenovat WiFi
settings-serial-enter_pairing = Spustit párování
settings-serial-exit_pairing = Ukončit párování
settings-serial-calibrate = Kalibrovat
settings-serial-six_side_calibrate = Kalibrace ze 6 stran
settings-serial-dfu = Přejít do DFU
settings-serial-meow = Mňau!
settings-serial-save_logs = Uložit jako soubor
settings-serial-send_command = Odeslat
settings-serial-send_command-placeholder = Příkaz...
settings-serial-history = Command history
settings-serial-disconnect = Odpojit
settings-serial-connect = Připojit
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Varování:</b> Spouštění sériových příkazů může vést ke ztrátě dat nebo znefunkčnění trackerů.
settings-serial-send_command-warning-ok = Vím, co dělám!
settings-serial-send_command-warning-cancel = Zrušit
settings-serial-search = Prohledat výstup
settings-serial-commands = Příkazy
settings-serial-module = Modul
settings-serial-module-all = Všechny moduly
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
settings-logs = Logy
settings-logs-description = Sledujte logy v reálném čase. Když žádáte o pomoc, exportujte je a přiložte soubor .zip ke své zprávě.
settings-logs-tab-live = Živě
settings-logs-tab-files = Soubory ({ $count })
settings-logs-copy = Kopírovat zobrazené řádky
settings-logs-export_all = Exportovat všechny logy (.zip)
settings-logs-export-title = Exportovat logy
settings-logs-export-all = Všechny soubory logů (.zip)
settings-logs-export-all-description = Všechny soubory logů pro hlášení chyb
settings-logs-export-source = Pouze soubory { $source } (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Exportovat 1 vybraný soubor (.zip)
    [few] Exportovat { $count } vybrané soubory (.zip)
    [many] Exportovat { $count } vybraného souboru (.zip)
    *[other] Exportovat { $count } vybraných souborů (.zip)
    }
settings-logs-sources = Zdroje
settings-logs-module = Modul
settings-logs-module-all = Všechny moduly
settings-logs-source-all = Vše
settings-logs-source-dangofbt_server = Server
settings-logs-source-gui = GUI
settings-logs-source-openvr_driver = Ovladač OpenVR
settings-logs-source-bindings_provider = Zkratky SteamVR
settings-logs-level = Úroveň
settings-logs-level-debug = Ladění
settings-logs-level-info = Info
settings-logs-level-warn = Varování
settings-logs-level-error = Chyba
settings-logs-logger = Logger
settings-logs-logger-all = Vše
settings-logs-search = Hledat ve zprávách
settings-logs-filters = Filtry
settings-logs-details-show = Zobrazit podrobnosti
settings-logs-details-hide = Skrýt podrobnosti
settings-logs-new_lines =
    { $count ->
    [one] 1 nový řádek
    [few] { $count } nové řádky
    [many] { $count } nového řádku
    *[other] { $count } nových řádků
    }
settings-logs-status-live = Živě
settings-logs-status-paused = Pozastaveno
settings-logs-status-file = Soubor
settings-logs-lines =
    { $total ->
    [one] 1 řádek
    [few] { $total } řádky
    [many] { $total } řádku
    *[other] { $total } řádků
    }
settings-logs-lines-filtered = { $shown } z { $total } řádků
settings-logs-pause = Pozastavit
settings-logs-resume = Pokračovat
settings-logs-clear = Vymazat zobrazení
settings-logs-open_folder = Otevřít složku logů
settings-logs-back = Zpět na soubory
settings-logs-viewing = Zobrazení { $name }
settings-logs-files-empty = Zatím žádné soubory logů.
settings-logs-files-current = aktuální
settings-logs-files-part = Část { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 soubor
    [few] { $count } soubory
    [many] { $count } souboru
    *[other] { $count } souborů
    }
settings-logs-files-view = Zobrazit
settings-logs-files-save = Uložit
settings-logs-order-oldest_first = Od nejstarších
settings-logs-order-newest_first = Od nejnovějších
settings-logs-jump_latest = Přejít na nejnovější

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = V nabídce akcí ve VRChatu zapněte OSC > Povoleno. Informace o avatarovi můžete přijímat, i když sledování zajišťuje SteamVR.
settings-osc-vrchat-output_group = Výstup
settings-osc-vrchat-network_group = Síť
settings-osc-vrchat-enable = Trackery OSC
settings-osc-vrchat-enable-description = Odesílá polohu a natočení trackerů do VRChatu přes OSC. Zapněte pro samostatnou verzi VRChatu.
settings-osc-vrchat-avatar = Přijímat informace o avatarovi
settings-osc-vrchat-avatar-description = Výška headsetu a vzdálenost mezi zápěstími vycházejí z údajů o sledování, nikoli z kostry avatara.
settings-osc-vrchat-avatar-id = ID avatara
settings-osc-vrchat-eye-height = Výška očí avatara (po změně měřítka)
settings-osc-vrchat-headset-height = Výška headsetu (v prostoru sledování)
settings-osc-vrchat-wrist-distance = Vzdálenost mezi zápěstími
settings-osc-vrchat-wrist-hint = V nastavení VRChatu v části Tracking & IK povolte sdílení dat o sledování hlavy a zápěstí přes OSC.
settings-osc-vrchat-waiting = Zatím nepřijato
settings-driver-tracker-output = Odesílat data z trackerů do SteamVR
settings-driver-tracker-output-description = I po vypnutí této možnosti budete dál přijímat data z headsetu a ovladačů.
settings-routing-dual-title = Dva výstupy pro data z trackerů
settings-routing-dual-auto = Automatické směrování upřednostňuje SteamVR. Pokud v ručním režimu odešlete data pro stejnou část těla přes obě připojení, mohou se ve VRChatu zobrazit duplicitní trackery.
settings-routing-dual-overlap = Oba výstupy jsou nastavené na odesílání dat pro stejné části těla. Ve VRChatu se mohou zobrazit dvě sady trackerů.
settings-routing-only-driver = Použít jen SteamVR
settings-routing-only-osc = Použít jen OSC
settings-routing-keep-both = Ponechat oba výstupy
settings-osc-vrchat-network = Síťové porty
settings-osc-vrchat-network-port_in =
    .label = Vstup portu
    .placeholder = Vstup portu (výchozí: 9001)
settings-osc-vrchat-network-port_out =
    .label = Výstup portu
    .placeholder = Výstup portu (výchozí: 9000)
settings-osc-vrchat-network-address = Síťová adresa
settings-osc-vrchat-network-address-description-v1 = Zvolte na jakou adresu zasílat data, Může zůstat nezměneno pro Vrchat.
settings-osc-vrchat-network-address-placeholder = IP adresa VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = Stav
settings-osc-vrchat-status-input = Vstup
settings-osc-vrchat-status-tracking = Rotace
settings-osc-vrchat-status-output = Výstup
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Nenaslouchá
settings-osc-vrchat-status-input-listening = Naslouchá na portu {$port}
settings-osc-vrchat-status-input-last-data = Poslední data z VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = Zatím nebyla přijata žádná data z VRChat.
settings-osc-vrchat-status-tracking-received = Poslední přijatá póza: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat je připojen, ale neodesílá data sledování hlavy/zápěstí. Zapněte přepínač dat sledování OSC v nastavení VRChat. <OscTrackingLink>Podívejte se, jak to zapnout.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Čekání na připojení k VRChat.
settings-osc-vrchat-status-output-idle = Žádný cíl
settings-osc-vrchat-status-output-waiting = Cíl {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Odesílání na {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Cíl {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Poslední odeslaný snímek: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Zatím nebyl odeslán žádný snímek.
settings-osc-vrchat-status-source-manual = ruční
settings-osc-vrchat-status-source-auto = automaticky zjištěno
settings-osc-vrchat-status-oscquery-disabled = OSCQuery vypnuto
settings-osc-vrchat-status-oscquery-advertising = Oznamování na portu {$port}
settings-osc-vrchat-status-oscquery-searching = Zatím nebyli nalezeni žádní klienti VRChat.
settings-osc-vrchat-status-oscquery-manual = Používá se ruční nastavení sítě.
settings-osc-vrchat-status-oscquery-discovered-title = Nalezení klienti VRChat:
settings-osc-vrchat-status-oscquery-switch = Přepnout
settings-osc-vrchat-status-oscquery-active = Aktivní
settings-osc-vrchat-status-network-mode = Síťový režim
settings-osc-vrchat-status-network-mode-auto = Automatický
settings-osc-vrchat-status-network-mode-manual = Ruční
settings-osc-vrchat-status-network-mode-manual_only = Použije se pouze tehdy, když je síťový režim nastaven na ruční.
settings-osc-vrchat-status-network-mode-description = Automatický režim vyhledá VRChat prostřednictvím OSCQuery. Ruční režim používá nastavenou adresu a porty.
settings-osc-vrchat-status-network-manual-description = Nastavte místní vstupní port a cíl VRChat OSC ručně.
settings-osc-vrchat-status-badge-idle = Nečinný
settings-osc-vrchat-status-badge-listening = Naslouchá
settings-osc-vrchat-status-badge-ready = Připraveno
settings-osc-vrchat-status-badge-found = Nalezeno
settings-osc-vrchat-status-badge-searching = Vyhledávání
settings-osc-vrchat-status-badge-disabled = Zakázáno
settings-osc-vrchat-status-badge-error = Chyba
settings-osc-vrchat-status-badge-received = Přijato
settings-osc-vrchat-status-badge-not-sent = Neodesláno
settings-osc-vrchat-status-badge-unknown = Neznýmý

## VMC OSC settings
settings-osc-vmc = Virtuální snímání pohybu (VMC)
settings-osc-vmc-description = Změna nastavení specificky pro VCM (Virtual Motion Capture) protokol odesílat data o kostech { -app-name } a přijímat data o kostech z jiných aplikací.
settings-mocap-position_group = Poloha při snímání
settings-mocap-bvh_group = Záznam BVH
settings-osc-vmc-output_group = Přenos VMC
settings-osc-vmc-network_group = Síť
settings-osc-vmc-enable = Zapnout VMC
settings-osc-vmc-enable-description = Vypnutí a zapnutí odesílání a přijímání dat.
settings-osc-vmc-network = Síťové porty
settings-osc-vmc-network-description = Nastavte porty pro poslech a odesílání dat pomocí VMC.
settings-osc-vmc-network-port_in =
    .label = Port pro příjem
    .placeholder = Port pro příjem (výchozí: 39540)
settings-osc-vmc-network-port_out =
    .label = Port pro odesílání
    .placeholder = Port pro odesílání (výchozí: 39539)
settings-osc-vmc-network-address = Síťová adresa
settings-osc-vmc-network-address-description = Vyberte, na kterou adresu odesílat data pomocí VMC.
settings-osc-vmc-network-address-placeholder = IPv4 adresa
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = Model VRM
settings-osc-vmc-vrm-description = Načtěte model VRM nebo GLB, aby VMC používalo proporce jeho kostry.
settings-osc-vmc-vrm-untitled_model = Nepojmenovaný model
settings-osc-vmc-vrm-file_select = Přetáhněte zde model, který chcete použít, nebo <u>procházejte</u>
settings-osc-vmc-anchor_hip = Zakotvit v bocích
settings-osc-vmc-anchor_hip-description = Při vysílání vsedě drží boky na místě. Po vypnutí se boky pohybují s vámi.
settings-osc-vmc-mirror_tracking = Zrcadlení sledování
settings-osc-vmc-mirror_tracking-description = Zrcadlit trakování horizontálně.
settings-osc-vmc-status-input = Vstup
settings-osc-vmc-status-output = Výstup
settings-osc-vmc-status-vrm = Model VRM
settings-osc-vmc-status-input-idle = Nenaslouchá
settings-osc-vmc-status-input-listening = Naslouchá na portu {$port}
settings-osc-vmc-status-input-last-data = Poslední přijatá data: {$elapsed}.
settings-osc-vmc-status-input-no-data = Zatím nebyla přijata žádná data.
settings-osc-vmc-status-output-idle = Žádný cíl
settings-osc-vmc-status-output-waiting = Cíl {$address}:{$port}, zatím nebyl odeslán žádný snímek
settings-osc-vmc-status-output-sending = Odesílání na {$address}:{$port}
settings-osc-vmc-status-output-target = Cíl {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Poslední odeslaný snímek: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Zatím nebyl odeslán žádný snímek.
settings-osc-vmc-status-vrm-none = Není načten žádný model, používají se odhadnuté posuny kostí.
settings-osc-vmc-status-vrm-loaded = Model načten, používají se jeho posuny kostí.
settings-osc-vmc-status-title = Stav
settings-osc-vmc-status-badge-idle = Nečinný
settings-osc-vmc-status-badge-listening = Naslouchá
settings-osc-vmc-status-badge-ready = Připraveno
settings-osc-vmc-status-badge-disabled = Zakázáno
settings-osc-vmc-status-badge-error = Chyba

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Vstupní a výstupní port nemohou být stejné!
settings-osc-common-network-port_banned_error = Port { $port } nelze použít!

## Advanced settings
settings-utils-advanced = Pokročilé
settings-utils-advanced-danger_zone = Nebezpečná zóna
settings-utils-advanced-danger_zone-description = Tyto akce smažou vaše nastavení a nelze je vrátit zpět.
settings-utils-advanced-reset-gui = Obnovení GUI nastavení
settings-utils-advanced-reset-gui-description = Obnovení výchozího nastavení pro rozhraní.
settings-utils-advanced-reset-gui-label = Obnovit GUI
settings-utils-advanced-reset-server = Obnovení nastavení sledování
settings-utils-advanced-reset-server-description = Přepnout zpět na výchozí profily a obnovit jejich výchozí nastavení sledování.
settings-utils-advanced-reset-server-label = Obnovení sledování
settings-utils-advanced-reset-all = Obnovit všechna nastavení
settings-utils-advanced-reset-all-description = Obnovit výchozí nastavení rozhraní a přepnout zpět na výchozí profily s jejich výchozím nastavením sledování.
settings-utils-advanced-reset-all-label = Obnovit vše
settings-utils-advanced-reset_warning = <b>Upozornění:</b> Tímto obnovíte { $type ->
    [gui] nastavení rozhraní
    [server] nastavení sledování
    *[all] všechna vaše nastavení
    } na výchozí hodnoty.{ $type ->
    [gui] {""}
    *[other] {" "}Budete přepnuti zpět na výchozí nastavení a uživatelské profily.
    }
    Opravdu to chcete udělat?
settings-utils-advanced-reset_warning-reset = Obnovit nastavení
settings-utils-advanced-reset_warning-cancel = Zrušit
settings-utils-advanced-folders_group = Složky
settings-utils-advanced-open_data-v1 = Složka s konfigurací
settings-utils-advanced-open_data-description-v1 = Otevřít složku s konfiguračními soubory pro { -app-name } v průzkumníku souborů?
settings-utils-advanced-open_data-label = Otevřít složku
settings-utils-advanced-open_logs = Složka s záznamy protokolů
settings-utils-advanced-open_logs-description = Otevřít složku s konfiguračními soubory pro { -app-name } v průzkumníku souborů?
settings-utils-advanced-open_logs-label = Otevřít složku

## Home Screen
settings-home-list-layout = Uspořádání seznamu trackerů
settings-home-list-layout-desc = Vyberte jedno z možných uspořádání domovské obrazovky.
settings-home-list-layout-grid = Mřížka
settings-home-list-layout-table = Tabulka
settings-home-table_columns = Sloupce tabulky
settings-home-table_columns-desc = Vyberte, které sloupce se mají zobrazit v tabulce trackerů
settings-home-table_columns-move_up = Posunout { $column } doleva
settings-home-table_columns-move_down = Posunout { $column } doprava
settings-home-display_group = Zobrazení
settings-home-tracker_display = Informace o trackeru
settings-home-tracker_display-desc = Vyberte, které další podrobnosti se mají u trackerů zobrazovat
settings-home-tracker_display-battery_runtime_estimate = Odhadovaná výdrž baterie
settings-home-tracker_display-battery_voltage = Napětí baterie
settings-home-tracker_display-numeric_signal = Číselná síla signálu
settings-home-tracker_display-status_details = Podrobnosti o stavu trackeru
settings-home-sidebar = Zobrazit pravý panel
settings-home-sidebar-desc = Zobrazit panel s přehledem trackování a 3D náhledem kostry na domovské obrazovce pro počítač.
settings-home-sidebar_layout = Rozložení pravého panelu
settings-home-sidebar_layout-desc = Zvolte, zda kontrolní seznam a 3D náhled rozdělí panel napůl, nebo jej po jednom zcela vyplní.
settings-home-sidebar_layout-split = Rozděleno (50/50)
settings-home-sidebar_layout-full = Celý panel (rozbalit aktivní)
settings-home-preview_height = Zobrazit výšku ve 3D náhledu
settings-home-preview_height-desc = Zobrazí štítek s odhadovanou nebo změřenou výškou v levém horním rohu 3D náhledu kostry.

## Tracking Checklist
settings-tracking_checklist-active_steps = Aktivní kroky
settings-tracking_checklist-active_steps-desc = Vyberte, které kroky se zobrazují v kontrolním seznamu sledování. Vypnutím krok skryjete, dokud jej znovu nezapnete – na rozdíl od možnosti Ignorovat, která platí jen pro aktuální relaci.

## Setup/onboarding menu
onboarding-skip = Přeskočit nastavení
onboarding-continue = Pokračovat
onboarding-previous_step = Předchozí krok
onboarding-setup_warning = <b>Varování:</b> Pro dobré trackování je vyžadována počáteční kalibrace a nastavení,
    Je nutné, pokud používáte { -app-name } poprvé.
onboarding-setup_warning-skip = Přeskočit nastavení
onboarding-setup_warning-cancel = Pokračovat v nastavení

## Quiz
onboarding-quiz_continue = Pokračovat
onboarding-quiz_back = Paže dozadu
onboarding-quiz-slimeset-title = Jaký typ trackerů připojujete?
onboarding-quiz-slimeset-official-sets = Trackery SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = Trackery třetích stran nebo DIY
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 a V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi tracker
onboarding-quiz-slimeset-answer-dongle = Tracker s přijímačem
onboarding-quiz-usage-title = K čemu budete své trackery používat?
onboarding-quiz-usage-description = Pokud plánujete { -app-name } používat k více účelům, můžete příslušná nastavení později změnit.
onboarding-quiz-usage-answer-VRC = Hraní ve VR (např. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Mocap a VTubing
onboarding-quiz-runtime-title = Spouštíte hry přes SteamVR, nebo přímo v samotném headsetu (samostatně)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Samostatně
onboarding-quiz-mocap_preferences-title = Předvolby mocapu
onboarding-quiz-mocap_preferences-desc = Určete, jak plánujete { -app-name } používat pro mocap nebo VTubing
onboarding-quiz-mocap_preferences-playspace-title = Jaký je váš herní prostor?
onboarding-quiz-mocap_preferences-playspace-desc = Pokud stojíte, { -app-name } se pokusí sledovat chůzi namísto ukotvení na jednom místě.
onboarding-quiz-mocap_preferences-playspace-sitting = Vsedě
onboarding-quiz-mocap_preferences-playspace-standing = Vstoje
onboarding-quiz-mocap_preferences-vrm_model-title = Máte VRM model? (Volitelné)
onboarding-quiz-mocap_preferences-vrm_model-desc = Načtení VRM modelu zlepší kvalitu sledování a kompatibilitu s aplikacemi využívajícími VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Máte na hlavě tracker nebo VR headset?
onboarding-quiz-mocap_preferences-head_tracker-yes = Ano
onboarding-quiz-mocap_preferences-head_tracker-no = Ne
onboarding-quiz-mocap_preferences-head_tracker_location-title = Kde je umístěn váš hlavový tracker?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Čelo
onboarding-quiz-mocap_preferences-head_tracker_location-face = Obličej

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Jít zpět
onboarding-wifi_creds-v2 = Trackey používající Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = Většina trackerů (například trackery SlimeVR 1.0, 1.1 a 1.2) se k serveru připojuje přes Wi-Fi.
    Použijte přihlašovací údaje Wi-Fi sítě, ke které je vaše zařízení aktuálně připojeno.
onboarding-wifi_creds-continue = Pokračovat s Wi-Fi
onboarding-wifi_creds-submit = Odeslat!
onboarding-wifi_creds-retry = Opakovat
onboarding-wifi_creds-ssid-label = Název Wi-Fi
onboarding-wifi_creds-ssid =
    .placeholder = Zadejte název Wi-Fi
onboarding-wifi_creds-ssid-required = Je vyžadován název sítě Wi-Fi
onboarding-wifi_creds-ssid-scan =
    .placeholder = Vyberte Wi-Fi síť
onboarding-wifi_creds-network_band_tip = Trackery mohou používat pouze 2,4GHz Wi-Fi sítě. Pokud se vaše síť v seznamu nezobrazuje, zkontrolujte, zda máte na routeru zapnuté pásmo 2,4 GHz.
onboarding-wifi_creds-scan_idle = Připojte tracker přes USB pro vyhledání okolních Wi-Fi sítí.
onboarding-wifi_creds-scanning = Vyhledávání Wi-Fi sítí...
onboarding-wifi_creds-scan_unsupported = Vyhledávání Wi-Fi sítí zatím firmware tohoto trackeru nepodporuje. Zadejte název sítě ručně.
onboarding-wifi_creds-scan_failed = Vyhledávání Wi-Fi v trackeru selhalo.
onboarding-wifi_creds-scan_error_no_device = Nepodařilo se najít žádný tracker připojený přes USB pro vyhledání Wi-Fi sítí.
onboarding-wifi_creds-scan_error_no_logs = Během vyhledávání Wi-Fi se nepodařilo načíst sériové protokoly z trackeru.
onboarding-wifi_creds-rescan = Znovu vyhledat
onboarding-wifi_creds-enter_manually = Nevidíte svou síť? Zadejte ji ručně
onboarding-wifi_creds-use_scanned = Raději vybrat z nalezených sítí
onboarding-wifi_creds-password =
    .label = Heslo
    .placeholder = Zadejte heslo k Wi-Fi
onboarding-wifi_creds-dongle-title = Trackery používající dongle
onboarding-wifi_creds-dongle-description = Pokud jste k trackerům dostali přijímač (dongle), zapojte jej do zařízení a můžete rovnou začít!
onboarding-wifi_creds-dongle-wip = Na této sekci se stále pracuje. Brzy přibude samostatná stránka pro správu trackerů připojovaných přes přijímač.
onboarding-wifi_creds-dongle-continue = Pokračovat s donglem
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Přístupová pravidla udev pro hardware nebyla nalezena
install-info_udev-rules_warning = Pro přístup k sériové konzoli a připojení přijímače jsou vyžadována přístupová pravidla udev. Pravidla udev přidáte vložením následujícího příkazu do terminálu.
install-info_udev-rules_modal_button = Zavřít
install-info_udev-rules_modal-dont-show-again_checkbox = Příště nezobrazovat

## Setup start
onboarding-home = Vítejte ve { -app-name }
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
onboarding-home-start = Pusťme se do toho!

## Tracker connection setup
onboarding-connect_tracker-title = Připojení trackerů
onboarding-connect_tracker-description = Zadejte níže svou Wi-Fi síť a jednou ji odešlete. Každý tracker, který nyní nebo později připojíte přes USB, tyto přihlašovací údaje automaticky použije.
onboarding-connect_tracker-learn_more = Zjistit více
onboarding-connect_tracker-issue-serial = Mám potíže s připojením!
onboarding-connect_tracker-usb = USB tracker
onboarding-connect_tracker-tracker_mac_name = Wi-Fi tracker ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB tracker ({ $port })
onboarding-connect_tracker-network_profile-ignore = Firewall mám nastavený a vím, co dělám
onboarding-connect_tracker-waiting_first_title = Čekání na první tracker
onboarding-connect_tracker-waiting_first_desc = Začněte připojením jednoho trackeru přes USB.
onboarding-connect_tracker-scan_results_title = Vyberte síť a zadejte heslo
onboarding-connect_tracker-scan_results_desc = Pro připojení trackerů zadejte vlevo přihlašovací údaje k Wi-Fi.
onboarding-connect_tracker-all_caught_up = Vše je připraveno. Další můžete kdykoli připojit
onboarding-connect_tracker-shake_tip = Nejste si jisti, který tracker je který? Zatřeste s ním a v seznamu se rozsvítí.
onboarding-connect_tracker-close = Zavřít
onboarding-connect_tracker-connection_status-serial_init = Připojuji se k sériovému zařízení
onboarding-connect_tracker-connection_status-obtaining_mac_address = Získávání MAC adresy trackeru
onboarding-connect_tracker-connection_status-provisioning = Odesílám přihlašovací údaje WiFi
onboarding-connect_tracker-connection_status-connecting = Pokouším se připojit k WiFi
onboarding-connect_tracker-connection_status-looking_for_server = Hledám server
onboarding-connect_tracker-connection_status-connection_error = Nelze se připojit k síti Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Nelze najít server
onboarding-connect_tracker-connection_status-done = Připojeno k serveru
onboarding-connect_tracker-connection_status-no_serial_log = Nepodařilo se získat protokoly z trackeru
onboarding-connect_tracker-connection_status-no_serial_device_found = Nepodařilo se nalézt tracker přes USB
onboarding-connect_tracker-connection_error-desc = Ujistěte se, že jste správně zadali název sítě (SSID) a heslo k Wi-Fi a že je vaše 2,4GHz síť aktivní.
onboarding-connect_tracker-could_not_find_server-desc = Tracker se připojil k Wi-Fi, ale v místní síti se mu nepodařilo najít server { -app-name }. Zkontrolujte nastavení firewallu.
onboarding-connect_serial-error-modal-no_serial_log = Je tracker zapnutý?
onboarding-connect_serial-error-modal-no_serial_log-desc = Ujistěte se, že je tracker zapnutý a připojený k vašemu počátači

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Žádné připojené trackery
    [one] 1 připojený tracker
    [few] { $amount } připojené trackery
    *[other] { $amount } připojených trackerů
    }
onboarding-connect_tracker-setting_up = Nastavování ({ $amount })
onboarding-connect_tracker-next = Připojil jsem všechny své trackery

## Tracker assignment setup
onboarding-assign_trackers-title = Přiřazení trackerů
onboarding-assign_trackers-description = Vyberte, který tracker patří na které místo. Klikněte na část těla, kam chcete tracker umístit.
onboarding-assign_trackers-drag_description = Kliknutím na část těla přiřadíte tracker. Přetažením na volné místo ho přesunete, na jiný tracker je prohodíte.
onboarding-assign_trackers-reset_assignments = Resetovat všechna přiřazení

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } z { $trackers } trackerů bylo přiřazeno
    [few] { $assigned } z { $trackers } trackerů bylo přiřazeno
    *[other] { $assigned } z { $trackers } trackerů bylo přiřazeno
    }
onboarding-assign_trackers-all_assigned-title = Všechny trackery jsou přiřazeny!
onboarding-assign_trackers-all_assigned-description = Jste připraveni přejít k dalšímu kroku
onboarding-assign_trackers-no_trackers-title = Nejsou připojeny žádné trackery
onboarding-assign_trackers-no_trackers-description = Připojte tracker, abyste jej mohli přiřadit k části těla
onboarding-assign_trackers-no_trackers-connect = Připojit trackery
onboarding-assign_trackers-show_all = Zobrazit všechny části těla
onboarding-assign_trackers-show_all-short = Zobrazit všechny části
onboarding-assign_trackers-tap_modal-title = Přiřadit poklepáním
onboarding-assign_trackers-tap_modal-description = Dvakrát poklepejte na tracker, který chcete přiřadit, nebo jednou stiskněte jeho tlačítko. Tracker také můžete přetáhnout ze seznamu.
onboarding-assign_trackers-tap_modal-cancel = Zrušit
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] Zbývá přiřadit 1 tracker
    [few] Zbývají přiřadit { $remaining } trackery
    [many] Zbývá přiřadit { $remaining } trackeru
    *[other] Zbývá přiřadit { $remaining } trackerů
    }
onboarding-assign_trackers-mobile-idle_hint = Klepněte na místo na těle, nebo otevřete seznam níže
onboarding-assign_trackers-mobile-idle_hint-open = Vyberte tracker a pak klepněte na příslušné místo na těle
onboarding-assign_trackers-mobile-choose_tracker = Vyberte tracker pro { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Nebo na něj dvakrát poklepejte na těle
onboarding-assign_trackers-mobile-choose_tracker-current = Aktuálně { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Vyberte místo pro { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Klepněte na místo na těle výše
onboarding-assign_trackers-mobile-unassign = Zrušit přiřazení: { $part }
onboarding-assign_trackers-role-controller = Ovladač
onboarding-assign_trackers-role-fallback = Záložní
onboarding-assign_trackers-tab-body = Tělo
onboarding-assign_trackers-tab-fingers = Prsty
onboarding-assign_trackers-tab-toes = Prsty u nohou
onboarding-assign_trackers-side-right = Pravá
onboarding-assign_trackers-side-left = Levá

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Strana těla

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Zrcadlit náhled
onboarding-assign_trackers-finger-thumb = Palec
onboarding-assign_trackers-finger-index = Ukazováček
onboarding-assign_trackers-finger-middle = Prostředníček
onboarding-assign_trackers-finger-ring = Prsteníček
onboarding-assign_trackers-finger-little = Malíček
onboarding-assign_trackers-toes-middle = Prostřední prsty u nohou
onboarding-assign_trackers-toe-big = Palec u nohy
onboarding-assign_trackers-toe-index = Druhý prst u nohy
onboarding-assign_trackers-toe-middle = Prostřední prst u nohy
onboarding-assign_trackers-toe-ring = Čtvrtý prst u nohy
onboarding-assign_trackers-toe-little = Malíček u nohy
onboarding-assign_trackers-joint-distal = Distální
onboarding-assign_trackers-joint-intermediate = Střední
onboarding-assign_trackers-joint-proximal = Proximální
onboarding-assign_trackers-joint-metacarpal = Záprstní

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = Část { $part } je přiřazena, ale je potřeba přiřadit také { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } stále potřebuje tracker
    [few] { $parts } stále potřebují trackery
    [many] { $parts } stále potřebují trackery
    *[other] { $parts } stále potřebují trackery
    }

## Tracker mounting method choose
onboarding-choose_mounting = Jakou metodu nasazení trackerů chcete použít?

# Multiline text
onboarding-choose_mounting-description = Správná orientace nasazení zajistí přesné sledování trackerů na těle.

## Mounting method
mounting_method_modal-title = Jak chcete nakalibrovat své trackery?
mounting_method_modal-description = Orientace nasazení koriguje způsob umístění trackerů na vašem těle. Toto nastavení můžete později změnit.

# Italicized text
mounting_method-preparation = Před kalibrací krokem nebo postojem se postavte rovně a proveďte úplný reset.
mounting_method-recommended = Doporučeno
mounting_method-select = Vybrat
mounting_method-step = Kalibrace krokem
mounting_method-step-description = Začněte krokem vpřed. V režimu s pokyny můžete dostat výzvu k dalším pohybům.
mounting_method-step-needs_positional_head = Vyžaduje headset nebo tracker se sledováním polohy.
mounting_method-pose = Kalibrace pózou
mounting_method-pose-description = Zaujměte lyžařský postoj a nakalibrujte své trackery.
mounting_method-manual = Ruční nastavení nasazení
mounting_method-manual-description = Vyberte orientaci nasazení pro každý tracker ručně.

## Tracker step mounting setup
onboarding-step_mounting-title = Kalibrace nasazení krokem
onboarding-step_mounting-description = Aby vaše trackery fungovaly správně, musíme jim přiřadit orientaci nasazení, která odpovídá jejich skutečnému umístění na těle.
onboarding-step_mounting-step-title = Kalibrace nasazení krokem
onboarding-step_mounting-step-0 = 1. Stiskněte tlačítko „Kalibrace nasazení“.
onboarding-step_mounting-step-1 = 2. Vykročte levou nohou přímo vpřed a pravou přisuňte vedle ní. Stůjte rovně s chodidly na šířku boků a pažemi podél těla. Nehýbejte se.

## Step mounting calibration
step_mounting-title = Kalibrace nasazení krokem

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Vykročte levou nohou přímo vpřed a pravou přisuňte vedle ní. Stůjte rovně s chodidly na šířku boků a pažemi podél těla. Nehýbejte se.
step_mounting-instructions-RECORDING = Jakmile se zastavíte, nehýbejte se – stále nahráváme.
step_mounting-instructions-NEED_MORE_MOVEMENT = Proveďte další pohyb podle ukázky. Znovu se narovnejte, spusťte paže podél těla a nehýbejte se.
step_mounting-instructions-PROCESSING = Chvilku počkejte, vypočítává se posun nasazení...
step_mounting-status-WAITING_FOR_MOVEMENT = Čekání na pohyb...
step_mounting-status-RECORDING = Zaznamenávání kroku...
step_mounting-status-NEED_MORE_MOVEMENT = Udělejte další krok nebo ustupte zpět...
step_mounting-status-PROCESSING = Zpracování...
step_mounting-status-DONE = Hotovo!
step_mounting-status-ERROR_NO_DATA = Nepodařilo se zachytit žádný pohyb. Zkuste to znovu.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Naměřené směry se neshodují. Proveďte pohyb podle ukázky bez otáčení, narovnejte se a zkuste to znovu.
step_mounting-status-ERROR_TIMEOUT = Vypršel časový limit při čekání na pohyb. Zkuste to znovu.
step_mounting-cancel = Zrušit
step_mounting-close = Zavřít
step_mounting-recording = Posledních 8 záznamů ze senzorů zůstává na tomto zařízení. Soubory step-*.tsv najdete ve složce s logy.
step_mounting-open-error = Složku s logy se nepodařilo otevřít.
step_mounting-next = Další krok
step_mounting-retry = Zkusit znovu
step_mounting-intro = Směr trackerů zkalibrujete jedním krokem vpřed. Pokud bude potřeba více údajů, provádějte další pohyby jeden po druhém podle pokynů.
step_mounting-quick-intro = Dívejte se přímo před sebe a stůjte v klidu až do signálu ke startu (při zapnutém zvuku uslyšíte tón). Vykročte levou nohou přímo vpřed a pravou přisuňte vedle ní. Stůjte rovně s chodidly na šířku boků a pažemi podél těla. Nehýbejte se. Další pohyby nejsou potřeba.
step_mounting-quick-partial = Původní nastavení zůstalo jen u trackerů bez použitelných dat. V nastavení zkuste „S pokyny“.
step_mounting-space = Udělejte si dost místa na pohodlný krok i zvednutí paží. Zůstaňte v oblasti sledování headsetu.
step_mounting-stance = Postavte se rovně, chodidla rovnoběžně na šířku boků. Paže nechte volně podél těla a dívejte se přímo před sebe. Nehýbejte se až do výzvy k pohybu.
step_mounting-ready = Vše je připraveno. Při spuštění kalibrace zůstaňte v tomto vzpřímeném postoji.
step_mounting-checking = Kontrola připravenosti trackerů a headsetu…
step_mounting-keep-facing = Zůstaňte otočení stejným směrem. Při pohybu neotáčejte hlavu k obrazovce.
step_mounting-prepare-next = Další pohyb
step_mounting-prepare-repeat = Poslední pohyb nebyl zřetelný. Připravte se ho zopakovat.
step_mounting-countdown = Nehýbejte se. Začátek za { $seconds } s
step_mounting-start-now = Teď začněte
step_mounting-repeat-now = Teď pohyb zopakujte
step_mounting-motion-Stand-title = Stůjte rovně a nehýbejte se
step_mounting-motion-Stand-description = Stůjte na celých chodidlech rovnoběžně na šířku boků. Paže nechte podél těla a dívejte se přímo před sebe. S pohybem počkejte na další pokyn.
step_mounting-motion-Step-title = Udělejte jeden pohodlný krok
step_mounting-motion-Step-description = Vykročte levou nohou přímo vpřed a pravou přisuňte vedle ní. Stůjte rovně s chodidly na šířku boků a pažemi podél těla. Nehýbejte se.
step_mounting-side-warning = Jako první se pohnula pravá strana. Pokud jste vykročili levou nohou, zkontrolujte tato přiřazení.
step_mounting-side-arm = Prohodit strany, pokud se to při dalším kroku zopakuje
step_mounting-side-disarm = Zrušit automatickou výměnu
step_mounting-side-swapped = Levá a pravá strana jsou prohozené. Proveďte úplný reset a zopakujte kalibraci.
step_mounting-side-undo = Vrátit výměnu zpět
step_mounting-motion-Step-again = Krok byl příliš krátký na změření. Pokud je to bezpečné, udělejte bez otáčení další pohodlný krok vpřed nebo vzad. Srovnejte chodidla vedle sebe a zůstaňte v klidu.
step_mounting-motion-Bend-title = Mírně pokrčte kolena
step_mounting-motion-Bend-description = Stůjte v klidu s pažemi podél těla. Mírně pokrčte kolena tak, aby se posunula dopředu nad špičky. Paty nechte na podlaze. Narovnejte se a opět chvíli stůjte v klidu.
step_mounting-shin-weak = Nejasný směr holení
step_mounting-shin-next-run = Při příští kalibraci se dívejte před sebe. Před pokrčením kolen i po něm chvíli stůjte rovně a v klidu. Kolena posuňte dopředu nad špičky a paty nechte na podlaze.
step_mounting-motion-Heels-title = Zvedněte a spusťte paty
step_mounting-motion-Heels-description = Špičky nechte na podlaze. Jednou pomalu zvedněte obě paty, chvíli vydržte a pak je současně spusťte. Sekundu se nehýbejte a počkejte na další pokyn.
step_mounting-motion-Arms-title = Předpažte obě natažené paže
step_mounting-arm-stance = Při resetu i během kroku držte paže podél těla a zápěstí rovně. Nemávejte pažemi.
step_mounting-motion-Arms-description = Držte zápěstí rovně a zvedněte obě natažené paže přímo před sebe do výšky ramen, ne do stran. Spusťte je podél těla a nehýbejte se.
step_mounting-motion-Lean-title = Předkloňte trup
step_mounting-motion-Lean-description = Stůjte na celých chodidlech a předkloňte se v kyčlích bez otáčení trupu. Zcela se narovnejte, spusťte paže podél těla a nehýbejte se.
step_mounting-replay = Přehrát pohyb znovu
step_mounting-body-progress = Připravené části těla: { $ready } z { $total }
step_mounting-body-results = Výsledky podle částí těla
step_mounting-issue-Pending = Čeká se na pohyb podle ukázky
step_mounting-issue-Missing = Chybí aktuální data. Znovu připojte tento tracker.
step_mounting-issue-Gap = Příliš málo vzorků bez přerušení
step_mounting-issue-Moving = Narovnejte se a nehýbejte se
step_mounting-issue-Weak = Nejasný směr
step_mounting-issue-Inconsistent = Naměřené směry se neshodují
step_mounting-issue-Ready = Připraveno a uloženo pro tuto kalibraci
step_mounting-issue-Applied = Použito
step_mounting-issue-AppliedEstimate = Použito (odhad)
step_mounting-issue-Unavailable = Nepoužito. Změnil se tracker nebo jeho přiřazení.
step_mounting-unapplied-Pending = Beze změny. Pohyb nebyl dokončen.
step_mounting-unapplied-Missing = Beze změny. Chybí aktuální data z trackeru.
step_mounting-unapplied-Gap = Beze změny. Souvislý záznam byl příliš krátký.
step_mounting-unapplied-Moving = Beze změny. Na konci chyběl klidný vzpřímený postoj.
step_mounting-unapplied-Weak = Beze změny. Směr nebyl jasný.
step_mounting-unapplied-Inconsistent = Beze změny. Naměřené směry se neshodovaly.
step_mounting-unapplied-Ready = Odhad je připravený, ale nebyl použit.
step_mounting-unapplied-Unavailable = Beze změny. Změnil se tracker nebo jeho přiřazení.
step_mounting-result-applied = Počet částí těla s novým nastavením nasazení: { $applied } z { $total }.
step_mounting-result-partial = Počet částí těla s novým nastavením nasazení: { $applied } z { $total }. Ostatní zůstaly beze změny.
step_mounting-result-none = Nastavení nasazení se nezměnilo. Zkontrolujte dotčené části těla a začněte znovu.
step_mounting-verify-title = Zkontrolujte výsledek
step_mounting-verify-description = Zvedněte levé koleno a pak pravé. Zkontrolujte, že obě kolena směřují dopředu. Zvedněte špičku jedné nohy a pak druhé. Pokud se na modelu hýbe opačná strana, před další kalibrací zkontrolujte přiřazení trackerů.
step_mounting-verify-arms = Zvedněte levou paži a pak pravou. Zkontrolujte, že se na modelu hýbe stejná paže i ruka. Pokud se hýbe opačná strana, zkontrolujte přiřazení trackerů k pažím a rukám.
step_mounting-start-new = Zahájit novou kalibraci
step_mounting-error-start = Kalibraci nasazení se nepodařilo spustit.
step_mounting-error-cancel = Kalibraci nasazení se nepodařilo zrušit.
step_mounting-error-reset = Úplný reset se nepodařilo provést.
step_mounting-error-directions = Naměřené směry se neshodují. Proveďte pohyb podle ukázky bez otáčení, narovnejte se a zkuste to znovu.
step_mounting-status-ERROR_HEAD_TRACKING = Sledování headsetu se změnilo nebo přerušilo. Zůstaňte v oblasti sledování, počkejte, až se sledování ustálí, a začněte znovu. Nastavení nasazení se nezměnilo.
overlay-repeat-motion = Zopakovat pohyb
overlay-retry-unapplied = Přeměřit chybějící části
overlay-details = Podrobnosti
overlay-next = Další
overlay-previous = Předchozí
overlay-saving = Ukládání kalibrace…
overlay-save-failed = Kalibraci se nepodařilo uložit.
overlay-input-unavailable = Ovladače nejsou dostupné. Pokračujte na počítači.
overlay-display = Zobrazení
overlay-low-battery = Slabá baterie
overlay-pin = Připnout v prostoru
overlay-unpin = Sledovat hlavu
overlay-drag = Namiřte na nadpis plovoucího panelu a podržte spoušť při přesouvání.
overlay-distance = Vzdálenost
overlay-height = Výška
overlay-size = Velikost
overlay-opacity = Neprůhlednost
overlay-defaults = Výchozí nastavení
overlay-display-error = Nastavení zobrazení se nepodařilo uložit.
overlay-action-error = Akce není dostupná. Zkontrolujte zařízení.
overlay-swap-armed = Výměnu potvrďte zopakováním kroku.
overlay-back = Zpět
overlay-paused = Měření pozastaveno
overlay-pause = Pozastavit měření
overlay-resume = Pokračovat v měření
overlay-retry-save = Zkusit uložit znovu
overlay-height-calibration = Změřit výšku
settings-general-step_mounting_algorithm = Algoritmus kalibrace nasazení krokem
settings-general-step_mounting_algorithm-description = Vyberte, jak má kalibrace krokem odhadovat směr trackeru z vašeho kroku.
settings-general-step_mounting_algorithm-enhanced = S pokyny
settings-general-step_mounting_algorithm-enhanced-description = Zohledňuje posun při kroku i otáčení trackerů. Další pohyby vyžaduje jen v případě, že směr není jasný.
settings-general-step_mounting_algorithm-quick = Rychlý krok
settings-general-step_mounting_algorithm-quick-description = Stačí jeden krok. Odhad směru každého trackeru se použije, i když je nejistý.
settings-general-step_mounting_algorithm-quick-warning = Rychlý krok může být méně přesný.
settings-general-step_mounting_algorithm-classic = Klasický
settings-general-step_mounting_algorithm-classic-description = Odpovídá původnímu SlimeVR: dvakrát integruje zrychlení v minimálním 3s okně a porovnává koncové posunutí.
settings-general-fk_settings-constraint_mode = Profil omezení kloubů
settings-general-fk_settings-constraint_mode-description = Vyberte mezi oddělenými anatomickými limity a kužely omezení z původního SlimeVR pro A/B srovnání.
settings-general-fk_settings-constraint_mode-anatomical = Vylepšený (anatomický)
settings-general-fk_settings-constraint_mode-anatomical-description = Odděluje vybočení kotníku od inverze/everze, váže rotaci kolene na ohnutí, odděluje boční ohnutí lokte od rotace předloktí a po IK znovu omezuje chodidla.
settings-general-fk_settings-constraint_mode-classic = Klasický
settings-general-fk_settings-constraint_mode-classic-description = Odpovídá kuželům omezení z původního SlimeVR (55° kužel kotníku, 65° kužel kolene, bez opětovného omezení kotníku po IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Manuální nasazení trackerů
onboarding-manual_mounting-description = Klikněte na každý tracker a vyberte, jakým směrem jsou nasazeny
onboarding-manual_mounting-next = Další krok
onboarding-manual_mounting-automatic-title = Automaticky nastaveno
onboarding-manual_mounting-automatic-description = Těmto trackerům určila směr kalibrace nasazení. Vyberte jeden a nastavte jeho směr ručně.
onboarding-manual_mounting-assign_link-title = Chybí vám tracker?
onboarding-manual_mounting-assign_link-description = Zobrazují se zde pouze trackery přiřazené k části těla

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Kalibrace nasazení
onboarding-automatic_mounting-description = Pro správnou funkci trackerů jim musíme přiřadit orientaci nasazení, aby odpovídala jejich fyzickému umístění na vašem těle.
onboarding-automatic_mounting-manual_mounting = Manuální nasazení
onboarding-automatic_mounting-next = Další krok
onboarding-automatic_mounting-prev_step = Předchozí krok
onboarding-automatic_mounting-done-title = Směr nasazení trackerů zkalibrován.
onboarding-automatic_mounting-done-description = Kalibrace nasazení trackerů je dokončena!
onboarding-automatic_mounting-done-restart = Začít znovu
onboarding-automatic_mounting-mounting_reset-title = Reset nasazení trackerů
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Podřepněte si do „lyžařského“ postoje s pokrčenýma nohama a horní částí těla nakloněnou dopředu{ $feet ->
    [tiptoe] , přičemž zůstaňte na špičkách
    *[flat] { "" }
    }. { $arms ->
    [forward] Natáhněte ruce rovně před sebe.
    [tpose_up] Rozpažte ruce do stran v úhlu 90 stupňů.
    [tpose_down] Nechte ruce volně podél těla.
    *[back] Mějte ruce pokrčené.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Stiskněte tlačítko "Resetovat nasazení trackerů" a  vyčkejte 3 sekundy. Orientace nasazení trackerů se nastaví na základní hodnoty.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Stoupněte si na špičky s oběma chodidly směřujícími dopředu. Případně to můžete provést vsedě na židli.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Stiskněte tlačítko „Kalibrace chodidel“ a počkejte 3 sekundy, než se orientace nasazení trackerů resetuje.
onboarding-automatic_mounting-preparation-title = Příprava
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Stiskněte tlačítko pro "Plný Reset"
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Stůjte rovně s rukama podél těla a dívejte se dopředu.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Zůstaňte v pozici, dokud 3s časovač neskončí.
onboarding-automatic_mounting-preparation-v2-done = Vypadá to, že jste nedávno už provedli kompletní reset!
onboarding-automatic_mounting-preparation-example-front = Stůjte rovně, nohy rovnoběžně, ruce podél těla a dívejte se dopředu.
onboarding-automatic_mounting-preparation-example-side = Z boku stůjte rovně a nenaklánějte se.
onboarding-automatic_mounting-preparation-example-wrong = Neroztahujte nohy ani ruce.
onboarding-automatic_mounting-return-home = Hotovo

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Jít zpět na Škálování Proporcí
onboarding-manual_proportions-fine_tuning_button = Automatické jemné doladění proporcí
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Pro použití automatického jemného lazení, prosím připojte VR headset
onboarding-manual_proportions-arms_from_controllers = Nastavit paže podle ovladačů
onboarding-manual_proportions-arms_from_controllers-tip = Před koncem odpočtu natáhněte paže rovně do stran s ovladači v rukou pro nastavení délky nadloktí a předloktí.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Pro změření délky paží připojte VR headset a alespoň jeden sledovaný ovladač.
onboarding-manual_proportions-export = Exportovat proporce
onboarding-manual_proportions-import = Importovat proporce
onboarding-manual_proportions-normal_increment = Normální škála
onboarding-manual_proportions-precise_increment = Přesná škála
onboarding-manual_proportions-grouped_proportions = Skupinové proporce
onboarding-manual_proportions-all_proportions = Všechny proporce
onboarding-manual_proportions-estimated_height = Odhadovaná výška uživatele

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Zpět na tutoriál
onboarding-automatic_proportions-title = Změřte své tělo
onboarding-automatic_proportions-description = Aby vaše trackery fungovaly, potřebujeme znát délku vašich kostí. Tato krátká kalibrace je za vás změří.
onboarding-automatic_proportions-prev_step = Předchozí krok
onboarding-automatic_proportions-put_trackers_on-title = Nasaďte si trackery
onboarding-automatic_proportions-put_trackers_on-description = Pro kalibraci proporcí použijeme trackery, které jste právě přiřadili. Nasaďte si všechny trackery a na obrázku vpravo zkontrolujte, jak je máte nasazené.
onboarding-automatic_proportions-put_trackers_on-next = Mám nasazené všechny trackery
onboarding-automatic_proportions-requirements-title = Požadavky

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Máte alespoň tolik trackerů, abyste mohli sledovat chodidla (obvykle 5 trackerů).
    Máte na sobě nasazené trackery a headset.
    Vaše trackery a headset jsou připojeny k serveru { -app-name } a fungují správně (např. bez záseků, odpojování apod.).
    Váš headset odesílá údaje o poloze na server { -app-name } (to obvykle znamená mít spuštěný SteamVR připojený k { -app-name } pomocí ovladače SlimeVR pro SteamVR).
    Vaše sledování funguje a přesně odráží vaše pohyby (např. jste provedli kompletní reset a trackery se pohybují správným směrem při kopání, předklonu, sezení apod.).
onboarding-automatic_proportions-requirements-next = Přečetl jsem si požadavky
onboarding-automatic_proportions-start_recording-title = Připravte se hýbat
onboarding-automatic_proportions-start_recording-description = Připravte se na nahrání několika póz a pohybů. Dostanete přesné instrukce na další obrazovce. Až budete připraveni, stiskněte tlačítko a začněte!
onboarding-automatic_proportions-start_recording-next = Spustit nahrávání
onboarding-automatic_proportions-recording-title = Nahrát
onboarding-automatic_proportions-recording-description-p0 = Probíhá nahrávání...
onboarding-automatic_proportions-recording-description-p1 = Proveďte níže uvedené pohyby:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Stůj rovně: Postavte se rovně a vzpřímeně.
    Kroužení hlavou: Udělejte hlavou kruh, jednou kolem dokola.
    Dřep s pohledem do stran: Předkloňte se a dřepněte. V dřepu se otočte pohled doleva a doprava.
    Otáčení horní části těla: S rovnými zády se otočte horní částí těla doleva (proti směru hodinových ručiček), jako byste chtěli rukou sáhnout k zemi. Pak se otočte doprava (po směru hodinových ručiček).
    Kroužení boky: Krouživým pohybem otáčejte boky, jako byste točili hula hoop kruhem.
    Pokud zbývá čas, můžete tyto pohyby opakovat až do konce nahrávání.
onboarding-automatic_proportions-recording-processing = Zpracovávám výsledek

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] Zbývá 1 sekunda
    [few] Zbývají { $time } sekundy
    *[other] Zbývá { $time } sekund
    }
onboarding-automatic_proportions-verify_results-title = Ověření výsledků
onboarding-automatic_proportions-verify_results-description = Zkontrolujte výsledky níže, vypadají správně?
onboarding-automatic_proportions-verify_results-results = Zaznamenávání výsledky
onboarding-automatic_proportions-verify_results-processing = Zpracovávám výsledek
onboarding-automatic_proportions-verify_results-redo = Znovu provést záznam
onboarding-automatic_proportions-verify_results-confirm = Jsou správné
onboarding-automatic_proportions-done-title = Tělo změřeno a uloženo.
onboarding-automatic_proportions-done-description = Kalibrace proporcí vašeho těla je dokončena!
onboarding-automatic_proportions-error_modal-v2 = <b>Varování:</b> Nastala chyba při odhadu proporcí!
    Pravděpodobně jde o nesprávnou kalibraci umístění trackerů. Ujistěte se že vaše sledování funguje správě než to zkusíte znovu.
    Prosím <docs>Zkontrolujte dokumentaci</docs> nebo se připojte na náš <discord>Discord server</discord> a požádejte o pomoc ^_^
onboarding-automatic_proportions-error_modal-confirm = Rozumím!
onboarding-automatic_proportions-smol_warning = Vaše nakonfigurovaná výška { $height } je menší než minimální přijatelná výška { $minHeight }.
    <b>Proveďte prosím přeměření a ujistěte se, že jsou hodnoty správné.</b>
onboarding-automatic_proportions-smol_warning-cancel = Jít zpět

## User height calibration
onboarding-user_height-title = Jaká je vaše výška?
onboarding-user_height-need_head_tracker = K provedení kalibrace je vyžadován headset a ovladače s prostorovým sledováním.
onboarding-user_height-calculate = Vypočítejte mou výšku automaticky
onboarding-user_height-error_bounds = Zadaná hodnota je příliš vysoká nebo příliš nízká
onboarding-user_height-error_format = Chybný formát zadání
onboarding-user_height-next_step = Uložit a pokračovat
onboarding-user_height-manual-proportions = Manuální Proporce
onboarding-user_height-calibration-title = Průběh kalibrace
onboarding-user_height-calibration-RECORDING_FLOOR = Položte jeden ovladač na půl sekundy na podlahu. Se vstáváním počkejte na signál.
onboarding-user_height-calibration-WAITING_FOR_RISE = Pomalu vstaňte a pak se podívejte přímo před sebe.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Postavte se zpět a dívejte se dopředu
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Ujistěte se, že je vaše hlava ve vodorovné pozici
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Nedívejte se na podlahu
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Nedívej se příliš vysoko
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Ovladač míří nahoru. Položte ho naplocho na podlahu nebo o ni opřete jeho špičku.
onboarding-user_height-calibration-RECORDING_HEIGHT = Stůjte rovně a jednu sekundu se nehýbejte.
onboarding-user_height-calibration-DONE = Úspěch!
onboarding-user_height-calibration-ERROR_TIMEOUT = Čas na měření vypršel. Zkontrolujte úroveň podlahy ve VR a sledování headsetu i ovladače. Pak to zkuste znovu.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Zjištěná výška uživatele je příliš vysoká, zkuste to znovu.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Zjištěná výška uživatele je příliš malá. Na konci kalibrace stůjte rovně a dívejte se dopředu.
onboarding-user_height-calibration-error = Kalibrace selhala
onboarding-user_height-manual-tip = Při úpravě výšky vyzkoušejte různé pózy a sledujte, jak kostra odpovídá vašemu tělu.
onboarding-user_height-reset-warning = <b>Upozornění:</b> Tímto se vaše proporce resetují tak, aby vycházely z vaší výšky.
    Opravdu to chcete udělat?

## Home
home-settings = Nastavení domovské stránky
home-settings-close = Zavřít
home-connection_group-wifi = Wi-Fi trackery
home-connection_group-driver = VR zařízení
home-connection_group-vmc = VMC trackery
home-connection_group-vrc = VRChat OSC trackery
home-new_trackers-count =
    { $count ->
    [one] { $count } nový tracker
    [few] { $count } nové trackery
    [many] { $count } nového trackeru
    *[other] { $count } nových trackerů
    }
home-new_trackers-pill =
    { $count ->
    [one] { $count } nový
    [few] { $count } nové
    [many] { $count } nového
    *[other] { $count } nových
    }
home-new_trackers-add = Přidat
home-new_trackers-add_all = Přidat vše
home-new_trackers-adding = Připojování…
home-new_trackers-ignore = Ignorovat do restartu { -app-name }
home-new_trackers-official_board = SlimeVR Tracker
home-no_trackers-title = Nejsou připojeny žádné trackery
home-no_trackers-description = Začněte připojením trackeru nebo zapnutím svých stávajících trackerů
home-no_trackers-connect = Připojení trackerů
home-no_trackers-guide = Zobrazit průvodce nastavením

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Živá telemetrie
tracker-connection-dongle_settings = Nastavení přijímače
tracker-connection-collapse = Sbalit skupinu
tracker-connection-expand = Rozbalit skupinu

## Trackers Still On notification
trackers_still_on-modal-title = Máte trackery stále zapnuté
trackers_still_on-modal-description = Jeden nebo více trackerů jsou stále zapnuty.
    Opravdu chcete ukončit { -app-name }?
trackers_still_on-modal-confirm = Zavřít { -app-name }
trackers_still_on-modal-cancel = Dejte my chvilku!

## Firmware tool globals
firmware_tool-next_step = Další krok
firmware_tool-previous_step = Předchozí krok
firmware_tool-ok = Vypadá to dobře
firmware_tool-retry = Zkusit znovu
firmware_tool-select_all = Vybrat všechny trackery
firmware_tool-loading = Načítání...

## Firmware tool Steps
firmware_tool = Nástroj pro DIY firmwere
firmware_tool-description = Umožní vám konfigurovat a flashovat vaše DIY trackery
firmware_tool-not_available = Jejda, nástroj pro firmware není v momentální chvíli k dispozici, Vraťte se později!
firmware_tool-not_compatible = Nástroj pro firmware není kompatibilní s touhle verzí serveru. Aktualizujte prosím svůj server.
firmware_tool-select_source = Vyberte firmware k flashování
firmware_tool-select_source-description = Vyberte firmware, který chcete nahrát na desku
firmware_tool-select_source-error = Nelze načíst Zdroje
firmware_tool-select_source-board_type = Typ desky
firmware_tool-select_source-firmware = Zdrojový kód firmwaru
firmware_tool-select_source-version = Verze firmwaru
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Vývojářské
firmware_tool-select_source-latest = Nejnovější
firmware_tool-select_source-prerelease = Předběžné vydání
firmware_tool-select_source-not_selected = Nebyl vybrán žádný zdroj
firmware_tool-select_source-no_boards = Pro tento zdroj nejsou dostupné žádné desky
firmware_tool-select_source-no_versions = Pro tento zdroj nejsou dostupné žádné verze
firmware_tool-board_defaults = Nekonfigurujte vaší desku
firmware_tool-board_defaults-description = Nastavte piny nebo volby odpovídající vašemu hardwaru
firmware_tool-board_defaults-add = Přidat

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Odebrat
firmware_tool-board_defaults-reset = Restartovat do výchozího nastavení
firmware_tool-board_defaults-error-required = Povinné pole
firmware_tool-board_defaults-error-format = Neplatný formát
firmware_tool-board_defaults-error-format-number = Není číslo
firmware_tool-flash_method_step = Metoda flashování
firmware_tool-flash_method_step-description = Prosím zvolte metodu flashování, kterou chcete použít
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Použijte "wireless" metodu. Vaše trackery budou používát Wi-Fi pro aktualizování jejich firmweru. Funguje pouze u trackerů, které již byly nastaveny.
firmware_tool-flash_method_step-ota-info = Vaše přihlašovací údaje k Wi-Fi použijeme k nahrání firmwaru do trackeru a ověření, že vše proběhlo v pořádku.
    <b>Vaše přihlašovací údaje k Wi-Fi neukládáme!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Použíjte USB kabel k aktualizování vaších trackerů
firmware_tool-flashbtn_step = Stiskněte tlačítko bootu btn
firmware_tool-flashbtn_step-description = Než přejdeme na další krok, je tady pár věcí které musíte udělat
firmware_tool-flashbtn_step-board_SLIMEVR = Vypněte tracker, vyndejte z obalu (jestli v nějakém je), Připojte USB kabel k tomuto počítači a poté následujte jeden z kroků revize odpovídající k vaší verzi desky trackeru SlimeVR:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Zapněte tracker a zároveň zkratujte druhou obdélníkovou plošku FLASH od okraje na horní straně desky s kovovým stíněním mikrokontroléru. LED na trackeru by měla krátce bliknout.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Zapněte tracker a zároveň zkratujte kulatou plošku FLASH na horní straně desky s kovovým stíněním mikrokontroléru. LED na trackeru by měla krátce bliknout.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Zapněte tracker a zároveň držte stisknuté tlačítko FLASH na horní straně desky. LED na trackeru by měla krátce bliknout.
firmware_tool-flashbtn_step-board_OTHER = Před flashováním, pravděpodobně budete muset přepnout tracker do bootloader režimu.
    Ve většině případů to znamená stisknutí boot tlačítka na desce trakeru před tím než začne proces flashování.
    Pokud procesu flashování vyprší čas hned na začátku flashování, to nejspíš znamená že tracker nebyl v řežimu bootloaderu
    Podívejte se prosím na instrukce procesu flashování pro desku vašeho zařízení, aby jste zjistili jak se dostat do režimu bootloaderu
firmware_tool-flash_method_ota-title = Flashování přes Wi-Fi
firmware_tool-flash_method_ota-devices = Byla detekována zařízení s OTA:
firmware_tool-flash_method_ota-no_devices = Nebyly nalezeny žádné zákadní desky které by mohly být aktualizované pomocí OTA, prosím ujistěte se že jste zvolily správný typ základní desky
firmware_tool-flash_method_serial-title = Flashování přes USB
firmware_tool-flash_method_serial-wifi = Přihlašovací údaje Wi-Fi:
firmware_tool-flash_method_serial-devices-label = Detekována Sériová Zařízení:
firmware_tool-flash_method_serial-devices-placeholder = Vyberte sériové zařízení
firmware_tool-flash_method_serial-unknown_device = { $name } (nerozpoznáno)
firmware_tool-flash_method_serial-no_devices = Nebyla nalezena žádná kompatibilní seriová zařízení, prosím ujistěte se že trackery jsou připojeny
firmware_tool-build_step = Sestavování
firmware_tool-build_step-description = Firmwere se sestavuje, čekejte prosím
firmware_tool-flashing_step = Flashování
firmware_tool-flashing_step-description = Probíhá flashování vašich trackerů, prosím postupujte dle instrukcí na obrazovce
firmware_tool-flashing_step-warning-v2 = Během procesu nahrávání prosíme NEVYPÍNEJTE ani NEODPOJUJTE vaše trackery pokud k tomu nejste vyzváni, učiněním můžete způsobit že deska trackeru se stane nefunkční.
firmware_tool-flashing_step-flash_more = Flashnout více trackerů
firmware_tool-flashing_step-exit = Odejít

## firmware tool build status
firmware_tool-build-QUEUED = Čeká na sestavení…
firmware_tool-build-CREATING_BUILD_FOLDER = Vytváření složky pro sestavení
firmware_tool-build-DOWNLOADING_SOURCE = Stahování zdrojového kódu
firmware_tool-build-EXTRACTING_SOURCE = Extrahování zdrojového kódu
firmware_tool-build-BUILDING = Sestavování firmweru
firmware_tool-build-SAVING = Ukládání sestavení
firmware_tool-build-DONE = Sestavení dokončeno
firmware_tool-build-ERROR = Nepodařilo se sestavit firmwere

## Firmware update status
firmware_update-status-DOWNLOADING = Stahování firmwaru
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Vypněte a znovu zapněte tracker prosím
firmware_update-status-AUTHENTICATING = Ověřování u MCU
firmware_update-status-UPLOADING = Nahrávání firmwaru
firmware_update-status-SYNCING_WITH_MCU = Synchronizace s MCU
firmware_update-status-REBOOTING = Restartování trackeru
firmware_update-status-PROVISIONING = Nastavování přihlašovacích údajů pro síť Wi-Fi
firmware_update-status-DONE = Aktualizace byla dokončena!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Zařízení se nepodařilo nalézt
firmware_update-status-ERROR_TIMEOUT = Vypršel časový limit pro proces aktualizace
firmware_update-status-ERROR_DOWNLOAD_FAILED = Nepodařilo se stáhnout firmware
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Nepodařilo se ověřit u MCU
firmware_update-status-ERROR_UPLOAD_FAILED = Nepodařilo se nahrát firmware
firmware_update-status-ERROR_PROVISIONING_FAILED = Nepodařilo se nastavit přihlašovací údaje pro Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Metoda aktualizace není podporována
firmware_update-status-ERROR_UNKNOWN = Neznámá chyba

## Dedicated Firmware Update Page
firmware_update-title = Aktualizace firmwaru
firmware_update-devices = Dostupná zařízení
firmware_update-devices-description = Prosím zvolte tracker, který chcete aktualizovat na nejnovější verzi SlimeVR firmwaru
firmware_update-no_devices = Prosím ujistěte se, že tracker který chcete aktualizovat je ZAPNUTO a připojeno k Wi-Fi!
firmware_update-changelog-title = Aktualizování na { $version }
firmware_update-looking_for_devices = Hledání zařízení pro aktualizaci
firmware_update-retry = Opakovat
firmware_update-update = Aktualizovat Zvolené Trackery
firmware_update-exit = Odejít

## Tray Menu
tray_menu-show = Zobrazit
tray_menu-hide = Skrýt
tray_menu-quit = Ukončit

## First exit modal
tray_or_exit_modal-title = Co chcete aby "křížek" udělal?

# Multiline text
tray_or_exit_modal-description = Tímto si zvolíte, zda chcete při stisknutí tlačítka pro zavření ukončit server, nebo jej pouze minimalizovat do systémové lišty.

    Toto nastavení můžete později změnit v nastavení aplikace.
tray_or_exit_modal-radio-exit = Ukončit při zavření
tray_or_exit_modal-radio-tray = Minimalizovat
tray_or_exit_modal-submit = Uložit
tray_or_exit_modal-cancel = Zrušit

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Varování VRChat konfigurace
vrc_config-page-desc = Tato stránka slouží k zobrazení vašeho aktuálního stavu nastavení ve VRChat. přesněji, nástavní které jsou nekompatibilní s { -app-name }. Je silně doporučeno poupravit všechny chybné nastavení které jsou zde zobrazeny pro nejlepší zážitek s { -app-name }.
vrc_config-page-help = Nemůžete najít specifické nastavení?
vrc_config-page-help-desc = Podívejte se na naší <a>dokumentaci k tomuto tématu!</a>
vrc_config-page-big_menu = Sledování & IK (Velké Menu)
vrc_config-page-big_menu-desc = Nastavení souvicející s IK ve velké nabídce nastavení
vrc_config-page-wrist_menu = Sledování & IK (Zápěstní menu)
vrc_config-page-wrist_menu-desc = Nastavení související s IK najdete v malém (zápěstním) menu
vrc_config-on = Zapnuto
vrc_config-off = Vypnuto
vrc_config-setting_name = Jméno nastavení v VRChat
vrc_config-recommended_value = Doporučená hodnota
vrc_config-current_value = Aktuální hodnota
vrc_config-mute = Upozornění na ztlumení
vrc_config-mute-btn = Ztlumení
vrc_config-unmute-btn = Zrušit ztlumení
vrc_config-legacy_mode = Použít starší řešení IK
vrc_config-disable_shoulder_tracking = Vypnout sledování ramen
vrc_config-tracker_model = Model FBT trackeru
vrc_config-avatar_measurement_type = Meření avataru
vrc_config-calibration_visuals = Zobrazit vizualizaci kalibrace
vrc_config-user_height = Reálná výška uživatele
vrc_config-spine_mode = Režim páteře FBT
vrc_config-spine_mode-UNKNOWN = Neznámý
vrc_config-spine_mode-LOCK_HIP = Uzamknout boky
vrc_config-spine_mode-LOCK_HEAD = Uzamknout hlavu
vrc_config-spine_mode-LOCK_BOTH = Uzamknout obojí
vrc_config-tracker_model-UNKNOWN = Neznýmý
vrc_config-tracker_model-AXIS = Osy
vrc_config-tracker_model-BOX = Krabice
vrc_config-tracker_model-SPHERE = Sféra
vrc_config-tracker_model-SYSTEM = Systém
vrc_config-avatar_measurement_type-UNKNOWN = Neznámý
vrc_config-avatar_measurement_type-HEIGHT = Výška
vrc_config-avatar_measurement_type-ARM_SPAN = Rozpětí paží

## Error collection consent modal
error_collection_modal-title = Můžeme sbírat chyby?
error_collection_modal-subtitle = Sdílení chyb nám pomáhá rychleji nacházet a opravovat problémy.
error_collection_modal-change_later = Toto nastavení můžete kdykoli později změnit v sekci Chování na stránce nastavení.
error_collection_modal-confirm = Souhlasím
error_collection_modal-cancel = Nesouhlasím

## Crash screen
crash_screen-title = Něco se pokazilo
crash_screen-description = Rozhraní spadlo. Znovunačtení to obvykle vyřeší. Pokud tento problém nahlásíte, přiložte níže uvedené ID chyby.
crash_screen-event_id = ID chyby: { $id }
crash_screen-copy = Zkopírovat ID chyby
crash_screen-reload = Znovu načíst

## Tracking checklist section
tracking_checklist = Kontrolní seznam sledování
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Nastavení kontrolního seznamu sledování
tracking_checklist-settings-close = Zavřít

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Sbalit kontrolní seznam
tracking_checklist-expand = Rozbalit kontrolní seznam
tracking_checklist-status-incomplete = Příprava nedokončena
tracking_checklist-status-partial =
    { $count ->
    [one] Máte 1 varování!
    [few] Máte { $count } varování!
    [many] Máte { $count } varování!
    *[other] Máte { $count } varování!
    }
tracking_checklist-status-complete = Jste připravení k použití { -app-name }
tracking_checklist-MOUNTING_METHOD = Vyberte metodu kalibrace nasazení
tracking_checklist-MOUNTING_METHOD-desc = Vyberte způsob kalibrace orientace trackerů podle toho, jak jsou nasazeny na vašem těle.
tracking_checklist-MOUNTING_METHOD-settings_desc = Zobrazí se, když jste ještě nevybrali metodu kalibrace nasazení.
tracking_checklist-MOUNTING_CALIBRATION = Proveďte kalibraci nasazení
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Zobrazí se, když vaše trackery potřebují kalibraci nasazení.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Proveďte kalibraci nasazení chodidel
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Zobrazí se, když trackery na chodidlech potřebují kalibraci nasazení.
tracking_checklist-FULL_RESET = Proveďte plné obnovení
tracking_checklist-FULL_RESET-desc = Některé trackery vyžadují provedení resetu.
tracking_checklist-FULL_RESET-settings_desc = Zobrazí se, když některé z vašich trackerů vyžadují kompletní reset.
tracking_checklist-STEAMVR_DISCONNECTED = Připojit ke SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR neběží, nebo jste ke SteamVR ještě nepřipojili svůj headset.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Zobrazí se, když SteamVR neběží nebo není načten ovladač SlimeVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Ovladač byl službou SteamVR zablokován kvůli předchozímu pádu SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Ovladač je v nastavení SteamVR zakázán.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Ovladač není nainstalován.
tracking_checklist-STEAMVR_DISCONNECTED-open = Spusťte SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Povolit ovladač
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Ovladač je povolený. Spusťte SteamVR ručně. Pokud už běží, restartujte ho.
tracking_checklist-STEAMVR_HANDS_ENABLED = Trackery rukou zapnuty
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Zapnuli jste virtuální trackery rukou ve SteamVR. To způsobí, že vstupy tlačítek nebudou ve SteamVR ani ve hrách fungovat.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Zobrazí se, když jsou vaše ruce směrovány do SteamVR/Monado způsobem, který nahrazuje vstupy ze skutečných ovladačů.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Zakázat je
tracking_checklist-STEAMVR_OSC_TRACKERS = Zkontrolujte výstupy SteamVR a OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = Ovladač SteamVR je připojen. Pokud používáte jen trackery SteamVR, vypněte trackery OSC, aby se ve VRChatu nezobrazovaly dvakrát.
tracking_checklist-STANDABLE_INSTALLED = Standable je nainstalován
tracking_checklist-STANDABLE_INSTALLED-desc = Standable při souběžném používání s { -app-name } často způsobuje problémy se sledováním. Aby k žádným problémům nedocházelo, měl by být Standable ve Steamu úplně odinstalován.
    Před odinstalací Standable ve Steamu musíte SteamVR zavřít.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Zobrazí se, když je nainstalován Standable, protože při používání s { -app-name } často způsobuje problémy se sledováním.
tracking_checklist-TRACKERS_REST_CALIBRATION = Kalibrujte vaše trackery
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Neprovedli jste kalibraci trackerů. Položte své trackery (zvýrazněné žlutě) na několik sekund na stabilní povrch.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Zobrazí se, když vaše trackery ještě potřebují ležet v klidu na stabilním povrchu kvůli kalibraci.
tracking_checklist-TRACKER_ERROR = Trackery s chybami
tracking_checklist-TRACKER_ERROR-desc = Některé z vašich trackerů hlásí chybu. Restartujte prosím trackery zvýrazněné žlutě.
tracking_checklist-TRACKER_ERROR-settings_desc = Zobrazí se, když tracker nahlásí chybu a je potřeba ho restartovat.
tracking_checklist-VRCHAT_SETTINGS = Nakonfigurujte nastavení VRChat
tracking_checklist-VRCHAT_SETTINGS-desc = Máte nesprávně nakonfigurované nastavení VRChatu! To může negativně ovlivnit vaše sledování.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Zobrazí se, když by vaše nastavení VRChatu mohlo zhoršit sledování.
tracking_checklist-VRCHAT_SETTINGS-open = Přejít k varování ve VRChat
tracking_checklist-UNASSIGNED_HMD = VR headset není přiřazen k hlavě
tracking_checklist-UNASSIGNED_HMD-desc = VR headset by měl být přiřazen jako tracker hlavy.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Zobrazí se, když váš VR headset není přiřazen k hlavě.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Změňte profil sítě
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    {$count ->
    [one] Váš síťový profil je aktuálně nastaven jako Veřejný ({$adapters}).
    Toto nastavení se pro správné fungování aplikace { -app-name } nedoporučuje.
    <PublicFixLink>Zde se dozvíte, jak to opravit.</PublicFixLink>
    *[other] Některé vaše síťové adaptéry jsou nastaveny jako veřejné:
    {$adapters}
    Toto nastavení se pro správné fungování aplikace { -app-name } nedoporučuje.
    <PublicFixLink>Zde se dozvíte, jak to opravit.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Otevřete Ovládací Panel
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Zobrazí se, když je síťový adaptér nastaven jako Veřejný, což může bránit připojení trackerů.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Nastavte průběžnou kalibraci
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Povolte průběžnou kalibraci pro snížení driftu směru 6osých IMU trackerů
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Zobrazí se, když průběžná kalibrace není povolená.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Otevřít nastavení průběžné kalibrace
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Povolit data sledování VRChat OSC
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat je připojen, ale neposílá zpět data o sledování hlavy a rukou. Zapněte přepínač OSC tracking data v nastavení VRChatu. <OscTrackingLink>Zobrazit návod k zapnutí.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Zobrazí se, když je VRChat připojen, ale neposílá zpět data o sledování vaší hlavy a rukou.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Přejít do nastavení VRChat OSC
tracking_checklist-ignore = Ignorovat
preview-recenter_mocap = Vycentrovat mocap režim
preview-disable_render = Vypnout vykreslování
preview-disabled_render = Vykreslování vypnuto
preview-render_mode = Změnit režim vykreslování
preview-reset_camera = Obnovit kameru
preview-tracking = 3D náhled sledování
preview-camera_controls = Šipkami otáčejte pohledem, se stisknutou klávesou Shift ho posouvejte. Klávesami plus a minus měňte přiblížení. Klávesou Home obnovíte kameru.
toolbar-mounting_calibration = Kalibrace nasazení
toolbar-mounting_calibration-pick_method = Vybrat metodu nasazení
toolbar-mounting_calibration-default = Tělo
toolbar-mounting_calibration-feet = Chodidla
toolbar-mounting_calibration-toes = Prsty u nohou
toolbar-mounting_calibration-fingers = Prsty
toolbar-drift_reset = Restartování driftu
toolbar-assigned_trackers = { $count } trackery/ů přiřazeno
toolbar-unassigned_trackers = { $count } trackey/ů nepřiřazeno

## Native app
titlebar-restore = Obnovit okno
navbar-checklist = Kontrolní seznam
navbar-more = Více
navbar-vr_mode = VR režim
sidebar-skeleton = 3D kostra
sidebar-skeleton-unavailable = Náhled kostry není k dispozici
sidebar-resize = Změnit šířku pravého panelu
settings-sidebar-resize = Změnit šířku nabídky nastavení
proportions-preview-resize = Změnit šířku 3D náhledu
sidebar-hide = Skrýt pravý panel
sidebar-show = Zobrazit pravý panel
bvh-save_path = Cesta k souboru BVH
home-connection_group-hid = HID trackery
home-connection_group-dongle = Přijímač #{ $id }
home-no_assigned_trackers-title = Žádné přiřazené trackery
home-no_assigned_trackers-description = Přiřaďte své trackery, aby se zobrazily v tomto seznamu.
tracker-table-column-signal = Odezva / síla signálu
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Žádná nedávná rádiová telemetrie
tracker-continuous_calibration-locked = Průběžná kalibrace: směr uzamčen
tracking_checklist-FIRMWARE_UPDATE = Aktualizovat firmware trackerů

## Native settings
settings-section-select = Sekce nastavení
settings-host-feature_unavailable = { $feature } není na tomto hostiteli k dispozici.
settings-host-service_unavailable = Tento hostitel neposkytuje službu nastavení.
settings-profiles-active_badge = Aktivní
settings-profiles-no_active = Žádný aktivní profil
settings-interface-behavior-start_on_boot = Spustit při přihlášení
settings-interface-behavior-performance = Výkon
settings-interface-behavior-fast_mode = Rychlý režim
settings-interface-behavior-fast_mode-description = Častěji obnovovat živé rozhraní.
settings-home-trackers = Zobrazit trackery
settings-home-trackers-assigned = Přiřazené trackery
settings-home-trackers-all = Všechny trackery
settings-keybinds-delay_ms = Prodleva (milisekundy)
settings-keybinds-edit = Upravit
settings-keybinds-empty = Nejsou registrovány žádné akce zkratek.
settings-keybinds-record = Zaznamenat zkratku
settings-keybinds-unbound = Nepřiřazeno
settings-tracking-filtering-description = Vyvažte snížení chvění oproti zpoždění sledování.
settings-tracking-position_constraints = Pozice a omezení
settings-trackers-calibration_group = Magnetometr a kalibrace
settings-trackers-calibration_mode = Režim kalibrace
settings-trackers-drift_compensation = Kompenzace driftu
settings-value-seconds = { $label } (sekundy)
settings-resets-delays = Prodlevy resetu
settings-resets-delays-description = Čas na zaujetí pozice před každým resetem.
settings-resets-tap = Reset poklepáním
settings-resets-tap-description = Povolit gesta resetu na podporovaných trackerech.
settings-routing-cell-fixed = Pevné
settings-routing-cell-na = N/A
settings-routing-output-driver_short = Ovladač
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Odesílat hlavu
settings-osc-vrchat-send_toes = Odesílat prsty u nohou
settings-osc-vrchat-use_oscquery = Vyhledat pomocí OSCQuery
settings-osc-vmc-avatar-pick = Vybrat avatara (.vrm nebo .glb)…
settings-osc-vmc-avatar-clear = Odebrat avatara
settings-osc-vmc-avatar-none = Není načten žádný VRM avatar
vrc_config-badge-matches = Odpovídá
vrc_config-badge-muted = Ignorováno
vrc_config-badge-review = Ke kontrole
vrc_config-empty = Žádná nastavení ke kontrole.
settings-serial-auto = Automaticky
settings-serial-baud = { $baud } baud
settings-serial-connect_tracker = Připojte tracker přes USB a vyberte jeho sériový port.
settings-serial-connection_failed = Sériové připojení selhalo
settings-serial-device_disconnected = Vybraný tracker se odpojil.
settings-serial-device_info = Informace o zařízení
settings-serial-factory_reset-confirm = Obnovit tovární nastavení pro { $tracker }?
settings-serial-factory_reset-loss = Přihlašovací údaje k Wi-Fi a kalibrace trackeru budou vymazány.
settings-serial-unavailable = Tento hostitel neposkytuje sériovou konzoli.
settings-serial-waiting_output = Čekání na sériový výstup.
settings-logs-level-all = Všechny úrovně
settings-logs-level-trace = Trasování
settings-logs-matches_empty = Vybrané úrovni neodpovídají žádné záznamy protokolu.
settings-logs-unavailable = Streamování protokolů není na tomto hostiteli dostupné.
settings-config-title = Konfigurace
settings-config-description = Zobrazte aktuální konfiguraci nebo otevřete složku s jejími soubory.
settings-config-inspect = Zobrazit surový JSON
settings-config-refresh = Obnovit surový JSON
settings-config-hide = Skrýt JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Zobrazit { -app-name }
tray-quit = Ukončit { -app-name }
tray-tooltip = Server { -app-name }
exit_warning-title = Trackery jsou stále připojeny
exit_warning-description =
    { $count ->
    [one] Momentálně je připojen 1 tracker. Zavřením { -app-name } se sledování zastaví.
    [few] Momentálně jsou připojeny { $count } trackery. Zavřením { -app-name } se sledování zastaví.
    [many] Momentálně je připojeno { $count } trackeru. Zavřením { -app-name } se sledování zastaví.
    *[other] Momentálně je připojeno { $count } trackerů. Zavřením { -app-name } se sledování zastaví.
    }
exit_warning-confirm = Přesto ukončit
exit_warning-minimize = Minimalizovat do oznamovací oblasti
exit_warning-cancel = Zrušit
exit_warning-disable = Příště mě při připojených trackerech nevarovat
settings-continuous_calibration-unavailable = Nedostupné
settings-continuous_calibration-use_pose = Použít pózu
settings-continuous_calibration-reset_pose = Resetovat pózu
settings-continuous_calibration-hide_poses = Skrýt možnosti klidových póz
settings-continuous_calibration-loading = Načítání nastavení průběžné kalibrace…
settings-continuous_calibration-settings_unavailable = Nastavení průběžné kalibrace nejsou dostupná.
settings-continuous_calibration-save_error = Nepodařilo se uložit nastavení průběžné kalibrace.
settings-continuous_calibration-debug-report = Diagnostická zpráva
settings-continuous_calibration-debug-copied = Zkopírováno
settings-continuous_calibration-debug-copy_requested = Kopírování vyžádáno
settings-continuous_calibration-debug-copy_failed = Nepodařilo se zkopírovat. Vyberte zprávu a zkopírujte ji ručně.
settings-continuous_calibration-debug-no_corrections = Nebyly hlášeny žádné korekce trackerů.
settings-continuous_calibration-recorder-get_into_position = Zaujměte pozici
settings-continuous_calibration-recorder-cancelled = Záznam pózy byl zrušen.
settings-continuous_calibration-recorder-unavailable = Záznam pózy není dostupný.
settings-continuous_calibration-recorder-already_running = Záznam pózy již probíhá.
settings-continuous_calibration-recorder-start_error = Nepodařilo se spustit záznam pózy.
settings-continuous_calibration-recorder-cancel_error = Nepodařilo se zrušit záznam pózy.
tracking_checklist-checking = Kontrola nastavení sledování…
tracking_checklist-status-checking = Kontroluje se
tracking_checklist-status-clear = Není nutná žádná akce
tracking_checklist-status-required = Vyžadováno
tracking_checklist-status-blocked = Blokováno předchozím krokem
tracking_checklist-status-warning = Doporučeno
tracking_checklist-muted_session = Ignorováno pro tuto relaci
tracking_checklist-muted_permanent = Trvale ignorováno
tracking_checklist-mute_session = Ignorovat v této relaci
tracking_checklist-mute_permanent = Ignorovat trvale
tracking_checklist-muted_steps = Ignorované kroky ({ $count })
tracking_checklist-muted_empty = Žádné ignorované kroky.
tracking_checklist-permanent_unavailable = Trvalé ignorování není dostupné. Ignorování pro relaci platí do konce relace.
tracking_checklist-error-open_network = Nepodařilo se otevřít nastavení sítě.
tracking_checklist-error-run_action = Nepodařilo se provést tuto akci.
tracking_checklist-error-save_mute = Nepodařilo se uložit ignorování tohoto kroku.
vr_mode-unavailable_count = Nedostupné: { $count }
vr_mode-status_summary = Přehled stavu trackerů
onboarding-assign_trackers-update_error = Nepodařilo se aktualizovat přiřazení trackerů.
onboarding-assign_trackers-stale = Tracker nebo aktivní profil se změnil. Vyberte tracker znovu.
onboarding-assign_trackers-replace_title = Nahradit tracker přiřazený k části { $part }?
onboarding-assign_trackers-replace_desc = Přiřazení trackeru { $tracker } bude zrušeno.
onboarding-assign_trackers-replace_confirm = Nahradit tracker
onboarding-assign_trackers-changed = Přiřazený tracker se změnil. Vyberte část těla znovu.
onboarding-assign_trackers-reset_desc = U všech přiřazených trackerů bude zrušeno přiřazení.
onboarding-save_error = Nepodařilo se uložit nastavení. Zkuste to znovu.
onboarding-confirm_error = Nepodařilo se otevřít potvrzení nastavení.
onboarding-wifi-unavailable = Nastavení Wi-Fi přes USB není v této relaci dostupné.
onboarding-wifi-generic_error = Nepodařilo se nakonfigurovat tracker přes USB.
onboarding-wifi-password_min = Zadejte alespoň 8 bajtů, nebo ponechte heslo prázdné pro otevřenou síť.
calibration-unit-metric = Metrické (cm)
calibration-unit-imperial = Imperiální (ft, in)
calibration-height-measure_vr = Změřit ve VR
calibration-height-measured = Výška byla změřena a použita.
calibration-height-no_progress = Kalibrace výšky byla vyžádána. Nebyl hlášen žádný průběžný stav.
calibration-height-manual = Zadat výšku ručně
calibration-height-feet = Stopy
calibration-height-inches = Palce
calibration-height-cm = Centimetry
calibration-height-apply = Použít výšku
calibration-height-unavailable = Použití zadané výšky není v této relaci dostupné.
calibration-height-devices_required = Pro měření výšky ve VR připojte headset a alespoň jeden ovladač se sledováním polohy.
calibration-height-replace_title = Nahradit vlastní tělesné proporce?
calibration-height-replace_desc = Změna měřítka podle výšky nahradí vaše vlastní délky kostí proporcemi odvozenými z výšky.
calibration-height-replace_confirm = Nahradit proporce
calibration-height-apply_error = Nepodařilo se použít vaši výšku.
calibration-height-start_error = Nepodařilo se spustit kalibraci výšky.
calibration-height-cancel_error = Nepodařilo se zrušit kalibraci výšky.
calibration-height-standing = Výška těla ve stoje
calibration-height-eye = Výška očí ve stoje
calibration-height-estimated = Odhadnuto
calibration-height-manual_source = Zadáno ručně
calibration-height-measured_source = Změřeno ve VR
calibration-height-unknown = Neznámý zdroj
calibration-height-from_skeleton = Ze skeletu
calibration-height-tip = Změny se ukládají automaticky. Délky kostí se změní až po přepočtu.
calibration-height-clear = Vymazat výšku těla ve stoje
calibration-height-save = Uložit zobrazenou hodnotu
calibration-height-scale_standing = Přepočítat podle výšky těla ve stoje
calibration-height-scale_eye = Přepočítat podle výšky očí
calibration-height-scale_warning = Délky kostí se nastaví znovu podle vaší výšky ve stoje. Naměřená ani ručně zadaná výška očí se nezmění.
calibration-height-reset_title = Nastavit délky kostí znovu?
calibration-height-eye_saved = Výška očí byla změřena. Délky kostí se nezměnily.
calibration-height-skeleton = Výška kostry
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
calibration-height-adopt_skeleton_eye = Použít výšku očí skeletu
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
calibration-autobone-keep_skeleton = Zachovat výšku kostry
calibration-autobone-keep_desc = Pokud chcete výšku očí odhadnout podle pohybu, tuto možnost vypněte. Vaše výška ve stoje se nezmění.
calibration-autobone-eye_updated = Kliknutím na „Použít“ uložíte odhadovanou výšku očí { $heightCm } cm.
calibration-autobone-eye_fallback = K odhadu výšky očí nebylo dost pohybu. Výška očí zůstala stejná.
calibration-proportions-grouped = Skupiny / poměry
calibration-proportions-precise = Přesné délky
calibration-proportions-adjust_ratios = Upravit poměry: { $group }
calibration-proportions-ratios_desc = Změna poměru přerozdělí ostatní délky v této skupině bez změny její celkové délky.
calibration-proportions-reset_title = Resetovat tělesné proporce?
calibration-proportions-reset_desc = Vaše vlastní délky kostí budou nahrazeny výchozími hodnotami pro nastavenou výšku.
calibration-proportions-reset_button = Obnovit výchozí…
calibration-proportions-import = Importovat JSON…
calibration-proportions-export = Exportovat JSON…
calibration-proportions-empty = Pro aktivní profil nebyly hlášeny žádné tělesné míry.
calibration-proportions-grouped_hint = Upravte celkovou délku skupiny nebo rozdělení jejích jednotlivých částí.
calibration-proportions-precise_hint = Zadejte jednotlivé míry v centimetrech.
calibration-proportions-editing_unavailable = Úprava měr není v této relaci dostupná.
calibration-proportions-save_error = Nepodařilo se uložit tuto míru.
calibration-proportions-reset_error = Nepodařilo se resetovat tělesné proporce.
calibration-proportions-import_error = Nepodařilo se importovat body-proportions.json.
calibration-proportions-export_error = Nepodařilo se exportovat body-proportions.json.
calibration-proportions-export_title = Exportovat tělesné proporce
calibration-proportions-export_format = Formát exportu
calibration-proportions-export_format_current = Aktuální kostra
calibration-proportions-export_format_v21 = v21 (starší)
calibration-proportions-export_saved = Uloženo do { $path }.
calibration-proportions-import_applied = Tělesné proporce byly použity.
calibration-proportions-import_converted = Tělesné proporce byly převedeny a použity. Starší posuny hlavy, ovladačů a trackerů nemají ekvivalent; místo nich se používá geometrie aktuální kostry.
calibration-proportions-export_v21_note = v21 slučuje části pasu a výšku kotníku do starších délek. Samostatné poměry pasu a body otáčení kotníků se nezachovají.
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
calibration-autobone-unavailable_desc = Vrstva kompatibility přepisu serveru ve fázi 1 dokáže hlásit dostupnost AutoBone, ale AutoBone nespouští. Záznam póz a plná víceepochová optimalizace jsou plánovány pro fázi 2.
calibration-autobone-alternative = Upravte měřítko kostry pomocí své výšky, nebo ručně upravte jednotlivé míry.
calibration-autobone-scaled = Škálované proporce
calibration-autobone-readiness-title = Připravenost trackerů
calibration-autobone-intro = Pokud kolena míří špatným směrem, nejprve zkalibrujte upevnění. Nesprávná výška zkreslí odhady.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Všechny požadované trackery odesílají data a jsou připraveny k nahrávání.
calibration-autobone-readiness-not_ready = AutoBone vyžaduje aktivní VR headset nebo tracker hlavy (ovladač / OSC), tracker trupu a trackery obou stehen i lýtek. Kostry VMC jsou vyloučeny.
calibration-autobone-readiness-head_pos = Poloha hlavy
calibration-autobone-readiness-head_rot = Rotace hlavy
calibration-autobone-readiness-torso = Tracker trupu
calibration-autobone-readiness-legs = Stehna a lýtka
calibration-autobone-readiness-paused = Před spuštěním AutoBone nejprve obnovte sledování.
calibration-autobone-readiness-busy = Nejprve vyčkejte na dokončení měření výšky nebo kalibrace upevnění.
calibration-autobone-preserve_height-label = Zachovat aktuální výšku postavy
calibration-autobone-preserve_height-desc = Ve výchozím nastavení ponechá nastavenou výšku beze změny. Vypnutím umožníte funkci AutoBone odhadnout i výšku postavy, pokud ji nahraný pohyb dostatečně jednoznačně určí.
calibration-autobone-guide-title = Postup nahrávání (40 sekund)
calibration-autobone-guide-step_1 = 1. Stůjte rovně a dívejte se 4 sekundy přímo před sebe.
calibration-autobone-guide-step_2 = 2. Nechte obě chodidla celou plochou na zemi. Mírně podřepněte, sáhněte postupně ke každému kolenu a znovu podřepněte.
calibration-autobone-guide-step_3 = 3. Vraťte se do výchozího postoje a nehýbejte se do konce odpočtu.
calibration-autobone-start = Spustit nahrávání
calibration-autobone-recording-title = Nahrávání pohybu
calibration-autobone-cue-timer = Zbývá { $seconds } s
calibration-autobone-recording-knees = Udělejte dva dřepy jen tak hluboko, jak je vám příjemné. Po každém se postavte.
calibration-autobone-recording-left = Otočte se mírně doleva a sáhněte k levému kolenu. Narovnejte se.
calibration-autobone-recording-right = Otočte se mírně doprava a sáhněte k pravému kolenu. Narovnejte se.
calibration-autobone-recording-lower = Pokud je to pohodlné, spusťte pánev o něco níže a narovnejte se.
calibration-autobone-recording-repeat = Ještě dvakrát mírně podřepněte. Nezvedejte paty ze země.
calibration-autobone-recording-return = Teď se vraťte do výchozího postoje. Nehýbejte se ani při předčasném ukončení.
calibration-autobone-recording-phase-startNeutral = Postavte se rovně a dívejte se přímo před sebe.
calibration-autobone-recording-phase-endNeutral = Vraťte se do neutrálního postoje a zůstaňte v klidu…
calibration-autobone-recording-timer = { $elapsed } / { $total } s
calibration-autobone-recording-frames = { $frames -> [one] { $frames } synchronizovaný snímek [few] { $frames } synchronizované snímky [many] { $frames } synchronizovaného snímku *[other] { $frames } synchronizovaných snímků }
calibration-autobone-recording-coverage = Hlava ΔY { $hmdCm } cm · Pokrčení kolen { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Ukončit dříve
calibration-autobone-processing-title = Optimalizace tělesných proporcí
calibration-autobone-processing-step = Iterace { $step } / { $total } · RMS kotníků { $rmsCm } cm
calibration-autobone-review-title = Kontrola odhadů AutoBone
calibration-autobone-review-weak = Některé délky vycházejí z obvyklých proporcí nebo dosáhly limitu. Pokud nesedí, zkontrolujte výšku a upevnění a opakujte záznam.
calibration-autobone-review-subtitle = Menší klouzání chodidel znamená lepší shodu s tímto záznamem. Před použitím zkontrolujte délky. Profil se zatím nezměnil.
calibration-autobone-review-contact = Odhadovaná poloha kotníků se během záznamu měnila. Pokud chodidla zůstala na místě, zkontrolujte a použijte nové délky. Pokud jste udělali krok, zopakujte záznam.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Čistý FK skluz chodidel (tento záznam)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Odhadovaný posun kotníků (model s pevnou výškou kotníků)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Pokrytí záznamu
calibration-autobone-metric-samples-value = { $total -> [one] { $usable } / { $total } snímek [few] { $usable } / { $total } snímky [many] { $usable } / { $total } snímku *[other] { $usable } / { $total } snímků } · { $bands -> [one] { $bands } úsek páteře [few] { $bands } úseky páteře [many] { $bands } úseku páteře *[other] { $bands } úseků páteře }
calibration-autobone-height-updated = Odhadovaná výška postavy: { $heightCm } cm (uloží se po kliknutí na Použít proporce).
calibration-autobone-height-fallback = Výška postavy zůstala beze změny, protože tento záznam dostatečně neurčil výšku očí.
calibration-autobone-support-dataDriven = Řízeno daty
calibration-autobone-support-bandCoupled = Vázáno v úseku
calibration-autobone-support-priorGuided = Řízeno výchozím odhadem
calibration-autobone-support-clamped = Omezeno limitem
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Použít proporce
calibration-autobone-redo = Nahrát znovu
calibration-autobone-discard = Zahodit
calibration-autobone-applied = Proporce z AutoBone byly použity ve vašem profilu.
calibration-autobone-retry = Zkusit znovu
calibration-autobone-dismiss = Zavřít
calibration-autobone-action_error = Tuto akci AutoBone se nepodařilo dokončit.
calibration-autobone-failure-title = AutoBone se nepodařilo dokončit
calibration-autobone-failure-WorkerUnavailable = Proces AutoBone na pozadí není dostupný.
calibration-autobone-failure-MissingTrackers = Požadované trackery hlavy, trupu nebo nohou přestaly během nahrávání odesílat data.
calibration-autobone-failure-InterruptedByReset = Nahrávání bylo přerušeno resetem kostry.
calibration-autobone-failure-InterruptedByPause = Nahrávání bylo přerušeno, protože bylo pozastaveno sledování.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone byl přerušen, protože se změnilo nastavení profilu nebo přiřazení trackerů.
calibration-autobone-failure-SourceChanged = Jeden nebo více zdrojů trackerů se během nahrávání změnilo nebo znovu připojilo.
calibration-autobone-failure-HmdTrackingUnstable = Sledování headsetu nečekaně poskočilo; zkontrolujte stabilitu sledování a zkuste to znovu.
calibration-autobone-failure-InsufficientData = Nebylo zachyceno dostatečné množství synchronizovaných snímků.
calibration-autobone-failure-InsufficientMovement = Nebylo zaznamenáno dostatečné množství dřepů, pokrčení kolen ani pohybu trupu.
calibration-autobone-failure-HighResidual = Shoda odhadovaných proporcí se zaznamenaným pohybem se dostatečně nezlepšila. Zkontrolujte zadanou výšku a upevnění řemínků.
calibration-autobone-failure-FkRegression = S novými délkami se podle výpočtu zvýšilo klouzání chodidel. Zkontrolujte zadanou výšku a upevnění řemínků.
calibration-autobone-failure-InfeasibleBounds = Nahraná geometrie byla v rozporu s fyzickými limity kostí.
calibration-autobone-failure-NumericalFailure = Optimalizace narazila na nestabilní numerické hodnoty.
calibration-autobone-failure-Cancelled = Kalibrace AutoBone byla zrušena.
calibration-autobone-failure-WorkerFailed = Proces AutoBone na pozadí neočekávaně selhal.
calibration-mounting-blocker-full_reset = Před zahájením kalibrace uchycení se postavte rovně, dívejte se přímo před sebe a spusťte úplný reset.
calibration-mounting-blocker-no_trackers = Před kalibrací uchycení připojte a přiřaďte alespoň jeden aktivní tracker.
calibration-mounting-blocker-positional_head = Kalibrace uchycení krokem vyžaduje headset nebo hlavový tracker se sledováním polohy.
calibration-mounting-auto_hint = Spusťte odpočet a udržte pózu až do jeho konce.
calibration-mounting-fingers = Držte zápěstí rovně a natáhněte prsty v jedné linii s předloktím.
calibration-mounting-toes = Položte prsty nohou rovně na podlahu. Nekrčte je.
glove_calibration-title = Kalibrace rukavic
glove_calibration-prepare = Nejprve proveďte úplný reset a zkalibrujte uchycení trackerů na prstech. Oba následující kroky se týkají všech sledovaných rukou.
glove_calibration-trackers = Připojte tracker na zápěstí a alespoň jeden tracker na prstu téže ruky. Zkontrolujte jejich přiřazení a stav sledování.
glove_calibration-open-hint = 1 ze 2. Rozevřete ruce a narovnejte prsty. Zůstaňte bez pohybu až do konce odpočtu.
glove_calibration-open = Zaznamenat rozevřené ruce
glove_calibration-fist-hint = 2 ze 2. Sevřete ruce v pěst a vydržte do konce odpočtu. Tím se kalibrace uloží.
glove_calibration-fist = Zaznamenat pěsti a uložit
glove_calibration-clear-hint = Odstranit z tohoto profilu uloženou kalibraci rukavic pro obě ruce? Obě pózy bude nutné zaznamenat znovu.
glove_calibration-clear = Vymazat kalibraci
glove_calibration-cleared = Kalibrace rukavic byla vymazána.
glove_calibration-saved = Kalibrace rukavic byla použita. U dočasných trackerů platí jen do konce této relace.
glove_calibration-recapture = Znovu zaznamenejte rozevřené ruce. Pro obě pózy použijte stejné trackery.
glove_calibration-bend = Prsty nebyly dostatečně ohnuté. Sevřete pěsti pevněji a zkuste to znovu.
calibration-mounting-front = Zepředu
calibration-mounting-side = Z boku
calibration-mounting-feet_detail = Detail chodidel
calibration-mounting-alignment = Dívejte se přímo před sebe. Chodidla rozkročte na šířku boků. Kolena držte stejně daleko od sebe a směřujte je ve směru špiček.
calibration-mounting-live = Vaše póza
calibration-mounting-step_hint = Před spuštěním stůjte v klidu a dívejte se vpřed. Udělejte jeden krok přímo vpřed, zastavte se a zůstaňte v klidu, dokud se nevypočítá orientace trackerů.
calibration-mounting-step_start = Spustit kalibraci krokem
calibration-mounting-step_canceled = Kalibrace krokem zrušena.
calibration-mounting-step_no_progress = Kalibrace krokem byla vyžádána. Nebyl hlášen žádný průběžný stav.
calibration-mounting-manual-no_orientation = Orientace není hlášena
calibration-mounting-manual-hint = Při zaměření směru použijte klávesy se šipkami, nebo zadejte vlastní úhel.
calibration-mounting-manual-gamepad_hint = Pomocí šipek nebo směrového kříže (D-padu) vyberte směr. Potvrďte pro použití.
calibration-mounting-manual-custom_yaw = Vlastní yaw (stupně)
calibration-mounting-manual-apply = Použít orientaci
calibration-mounting-manual-keep = Zachovat tento směr při kalibraci postojem nebo krokem
calibration-mounting-manual-fixed = Pevný směr
calibration-mounting-manual-unfixed = Nepevný
calibration-mounting-manual-fixed_hint = Kalibrace postojem a krokem tento tracker přeskočí.
calibration-mounting-manual-unfixed_hint = Kalibrace postojem nebo krokem může tento směr aktualizovat.
calibration-mounting-manual-assign_first = Nejprve přiřaďte tento tracker k části těla, abyste mohli upravit jeho nasazení.
calibration-mounting-manual-lock_current = Zafixovat aktuální směr
calibration-mounting-manual-unlock = Uvolnit pevný směr
calibration-mounting-manual-unavailable = Změny orientace uchycení nejsou v této relaci dostupné.
calibration-mounting-manual-save_error = Nepodařilo se uložit orientaci uchycení.
calibration-mounting-select_error = Nepodařilo se vybrat metodu kalibrace uchycení.
tracker-detail-unavailable = Tracker již není dostupný
tracker-detail-hardware_radio = Hardware a rádio
tracker-detail-voltage = Napětí baterie
tracker-detail-charging = Nabíjení
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Nejprve povolte používání magnetometru v nastavení trackerů.
tracker-detail-save_offset = Uložit offset
tracker-detail-forget_unavailable = Zapomenutí Wi-Fi zařízení není dostupné.
tracker-detail-extra_unavailable = Další ovládací prvky trackeru nejsou dostupné.
tracker-detail-info_error = Nepodařilo se načíst informace o trackeru.
tracker-detail-telemetry_error = Nepodařilo se načíst telemetrii trackeru.
dongle-detail-unavailable = Dongle již není dostupný
dongle-detail-save_name = Uložit název
dongle-detail-rename_unavailable = Přejmenování tohoto donglu není dostupné.
dongle-detail-info_error = Nepodařilo se načíst informace o donglu.
dongle-detail-paired_unavailable = Podrobnosti o spárovaných trackerech nejsou dostupné.
dongle-detail-telemetry_error = Nepodařilo se načíst telemetrii přijímače.
dongle-detail-tracker_details = Podrobnosti o trackeru
firmware-update-title = Aktualizace firmwaru
firmware-update-description = Aktualizujte kompatibilní trackery přes Wi-Fi nebo USB. Nechte je zapnuté a připojené, dokud aktualizace neskončí.
firmware-update-unavailable = Aktualizace firmwaru nejsou na tomto hostiteli dostupné.
firmware-update-available = Dostupné aktualizace
firmware-update-checking = Kontrola kompatibilních vydání pro připojené trackery…
firmware-update-none = Pro připojené trackery nejsou dostupné žádné kompatibilní aktualizace.
firmware-update-local_file = Vybrat místní firmware (.bin)…
firmware-update-local_selected = Vybraný obraz: { $name }
firmware-update-unknown_version = Neznámá verze
firmware-update-version_change = { $current } na { $available }
firmware-update-queue_selected = Zařadit vybrané aktualizace do fronty
firmware-update-queue_title = Fronta aktualizací
firmware-update-retry = Zkusit znovu
firmware-transport-ota = ESP OTA (TCP port { $port })
firmware-transport-serial = Sériový port ({ $port })
firmware-stage-queued = Ve frontě
firmware-stage-downloading = Stahování firmwaru
firmware-stage-connecting = Připojování
firmware-stage-authenticating = Ověřování
firmware-stage-waiting-for-bootloader = Čekání na bootloader
firmware-stage-uploading = Nahrávání
firmware-stage-verifying = Ověřování firmwaru
firmware-stage-rebooting = Restartování trackeru
firmware-stage-provisioning = Nastavování Wi-Fi
firmware-stage-complete = Dokončeno
firmware-stage-failed = Selhalo
firmware-tool-intro = Sestavte nebo vyberte firmware pro desku a IMU vašeho trackeru a poté jej nahrajte přes podporované připojení.
firmware-tool-unavailable = Sestavování a nahrávání firmwaru není na tomto hostiteli dostupné.
firmware-tool-step-configure = Konfigurace
firmware-tool-step-build = Sestavení
firmware-tool-step-target = Výběr zařízení
firmware-tool-step-flash = Nahrání
firmware-tool-current = (aktuální)
firmware-tool-board_imu = Deska a IMU
firmware-tool-loading_sources = Načítání zdrojů firmwaru…
firmware-tool-reload_sources = Znovu načíst zdroje firmwaru
firmware-tool-no_sources = Nejsou dostupné žádné zdroje firmwaru.
firmware-tool-choose_source = Vyberte zdroj firmwaru
firmware-tool-choose_board = Vyberte desku
firmware-tool-choose_imu = Vyberte IMU
firmware-tool-build_button = Sestavit firmware
firmware-tool-select_local_bin = Vybrat lokální obraz .bin…
firmware-tool-back_configure = Zpět ke konfiguraci
firmware-tool-retry_build = Opakovat sestavení
firmware-tool-choose_device = Vyberte zařízení
firmware-tool-built_image = Sestavený obraz: { $label }
firmware-tool-no_targets = Nebyl nalezen žádný kompatibilní cíl. Připojte desku přes USB nebo zapněte tracker podporující OTA.
firmware-tool-boot_button_hint = Před nahráváním uveďte desku do režimu bootloaderu pomocí tlačítka boot.
firmware-tool-unknown_board_hint = Přes tento port nelze rozpoznat typ desky. Zkontrolujte, zda připojená deska odpovídá obrazu firmwaru.
firmware-tool-wifi_after_flash = Nastavit Wi-Fi po nahrání
firmware-tool-wifi_usb_hint = Přihlašovací údaje jsou odeslány do trackeru přes USB, nikoli do sestavovací služby.
firmware-tool-keep_powered = Během nahrávání ponechte zařízení napájené a připojené.
firmware-tool-change_config = Změnit konfiguraci
firmware-tool-flash_wifi = Nahrát přes Wi-Fi
firmware-tool-flash_usb = Nahrát přes USB
firmware-tool-retry_flash = Zkusit nahrát znovu
firmware-tool-build_another = Sestavit další obraz

# Diagnostic charts

charts-history_window = Časové okno historie
charts-now = Nyní
charts-no_samples = V tomto okně nejsou žádné vzorky
charts-latest_samples = Nejnovější vzorky
charts-seconds_ago = Před { $seconds } s
charts-telemetry_unavailable = Živá telemetrie není k dispozici
charts-telemetry_waiting = Čekání na telemetrii trackeru
charts-receiver_unavailable = Telemetrie přijímače není k dispozici
charts-receiver_waiting = Čekání na telemetrii přijímače
charts-rotation_euler = { $label } (Eulerovy úhly)
charts-gyro_mag = Gyroskop / magnetometr
charts-radio_rssi_loss = Rádiový signál RSSI / ztráta paketů
charts-min_max = Min/Max
charts-series_loss = Ztráta
charts-column_gap = Mezera
charts-packet_gaps = Mezery a ztráty paketů
charts-no_receiver_history = Žádná historie přijímače
charts-no_gaps = V tomto okně nebyly zjištěny žádné mezery
charts-gaps_summary =
    { $count ->
    [one] 1 mezera v tomto okně · Krátké sloupce: zpožděné · Vysoké sloupce: zahozené
    [few] { $count } mezery v tomto okně · Krátké sloupce: zpožděné · Vysoké sloupce: zahozené
    [many] { $count } mezery v tomto okně · Krátké sloupce: zpožděné · Vysoké sloupce: zahozené
    *[other] { $count } mezer v tomto okně · Krátké sloupce: zpožděné · Vysoké sloupce: zahozené
    }
charts-packets_dropped =
    { $count ->
    [one] { $count } zahozený
    [few] { $count } zahozené
    [many] { $count } zahozeného
    *[other] { $count } zahozených
    }
charts-no_confirmed_loss = bez potvrzené ztráty paketů
charts-gap_timeline_label = Časová osa mezer mezi pakety. K prohlížení událostí použijte šipky.
charts-observed_outage = zjištěný výpadek
tracker-detail-assign_error = Nepodařilo se změnit přiřazení trackeru.
tracker-detail-mag_error = Nepodařilo se změnit používání magnetometru.
tracker-detail-offset_error = Nepodařilo se uložit posun kosti.
tracker-detail-forget_error = Nepodařilo se zapomenout Wi-Fi tracker.
tracker-detail-mag_unsupported = Tento tracker nemá magnetometr.
dongle-detail-rename_error = Nepodařilo se přejmenovat dongle.
calibration-mounting-calibrate_error = Nepodařilo se zkalibrovat upevnění.
calibration-mounting-full_reset_error = Nepodařilo se provést úplný reset.
calibration-mounting-countdown = Odpočet kalibrace upevnění
calibration-mounting-stand_upright_hint = Před stisknutím se postavte rovně a dívejte se dopředu.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Obnovit výchozí
preview-enable_render = Zapnout vykreslování
preview-hidden_click_to_enable = Kliknutím znovu zapnete 3D náhled
tracker-rotation-raw = Nezpracovaná rotace
tracker-rotation-output = Výstupní rotace
tracker-settings-model_preview-hide = Skrýt
tracker-settings-model_preview-show = Zobrazit 3D náhled
widget-skeleton_visualizer-pause = Pozastavit
widget-skeleton_visualizer-resume = Pokračovat
onboarding-assign_trackers-undo = Zpět
onboarding-assign_trackers-reset_confirm_count =
    { $count ->
    [one] U { $count } přiřazeného trackeru bude zrušeno přiřazení. Tuto akci můžete ihned vrátit zpět.
    [few] U všech { $count } přiřazených trackerů bude zrušeno přiřazení. Tuto akci můžete ihned vrátit zpět.
    [many] U { $count } přiřazeného trackeru bude zrušeno přiřazení. Tuto akci můžete ihned vrátit zpět.
    *[other] U všech { $count } přiřazených trackerů bude zrušeno přiřazení. Tuto akci můžete ihned vrátit zpět.
    }
onboarding-assign_trackers-reset_undone = Předchozí přiřazení byla obnovena.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Importovat ze SlimeVR
official-import-description = Importujte tělesné proporce, přiřazení a orientaci trackerů, nastavení průběžné kalibrace a výstupy OSC/VMC. Pro SlimeVR v21 (samostatně nebo na Steamu) vyberte vrconfig.yml, pro samostatnou v22 složku nastavení obsahující global.json.
official-import-rescan = Znovu prohledat
official-import-choose_file = Vybrat soubor…
official-import-file_too_large = Vybraný konfigurační soubor je příliš velký pro načtení.…
official-import-mode-new_profile = Importovat do nového profilu
official-import-mode-new_profile_desc = Vytvoří samostatný importovaný profil a přepne na něj, místo aby přepsal váš aktivní profil.
official-import-profile_name = Název nového profilu
official-import-profile_name_placeholder = importovaný
official-import-detected_heading = Zjištěné instalace SlimeVR
official-import-detected_scanning = Prohledávání standardních konfiguračních složek SlimeVR…
official-import-detected_empty = Ve standardních umístěních nebyly nalezeny žádné konfigurační složky SlimeVR. Vyberte soubor vrconfig.yml nebo v22 JSON, případně zadejte cestu ke složce níže.
official-import-badge-classic = vrconfig.yml (formát { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Importovat
official-import-path_placeholder = Cesta k vrconfig.yml nebo konfigurační složce SlimeVR v22…
official-import-import_path = Importovat cestu
official-import-summary-height =
    { $bones ->
    [one] Výška { $heightCm } cm ({ $bones } vlastní kost)
    [few] Výška { $heightCm } cm ({ $bones } vlastní kosti)
    [many] Výška { $heightCm } cm ({ $bones } vlastní kosti)
    *[other] Výška { $heightCm } cm ({ $bones } vlastních kostí)
    }
official-import-summary-bones_only =
    { $bones ->
    [one] { $bones } vlastní kost
    [few] { $bones } vlastní kosti
    [many] { $bones } vlastní kosti
    *[other] { $bones } vlastních kostí
    }
official-import-summary-trackers = Přiřazeno trackerů: { $assigned }/{ $total }
official-import-result-title = Importováno do profilu nastavení „{ $settingsProfile }“ a uživatelského profilu „{ $userProfile }“
official-import-serial-autoscroll = Automatické posouvání
official-import-serial-copy = Kopírovat
official-import-serial-copied = Zkopírováno
official-import-serial-set_wifi = Nastavit Wi-Fi…
official-import-serial-wifi_title = Nastavení Wi-Fi trackeru
official-import-serial-wifi_desc = Odešle přihlašovací údaje k síti Wi-Fi přes sériové rozhraní USB do připojeného ESP trackeru.
official-import-serial-wifi_ssid = Název sítě (SSID)
official-import-serial-wifi_password = Heslo

# First-close tray choice & desktop preferences
tray_first_close-title = Zavřít { -app-name }?
tray_first_close-description = Vyberte, co se má stát při zavření okna { -app-name }. Toto nastavení můžete kdykoli změnit v nabídce Nastavení → Chování → Chování při zavření.
tray_first_close-minimize = Minimalizovat do systémové lišty
tray_first_close-quit = Ukončit { -app-name }
tray_first_close-remember = Zapamatovat si mou volbu
settings-interface-behavior-close_behavior = Chování při zavření
settings-interface-behavior-close_behavior-description = Vyberte, co se má stát po kliknutí na tlačítko zavření hlavního okna.
settings-interface-behavior-close_behavior-ask = Vždy se zeptat
settings-interface-behavior-close_behavior-minimize = Minimalizovat do systémové lišty
settings-interface-behavior-close_behavior-quit = Přímo ukončit
settings-sidebar-about = O aplikaci
settings-sidebar-about_updates = O aplikaci a aktualizace
settings-about-description = Informace o projektu, aktualizace aplikace, údaje o sestavení, vyloučení odpovědnosti a licence.
settings-about-project = Projekt
settings-about-source = Zdrojový kód { -app-name }
settings-about-releases = Vydání aplikace
settings-about-firmware = Firmware SlimeNRF
settings-about-tracker_source = Zdrojový kód trackeru
settings-about-receiver_source = Zdrojový kód přijímače
settings-about-firmware_releases = Vydání firmwaru
settings-about-link_failed = Odkaz nelze otevřít. Zkopírujte si adresu.
settings-about-build_time = Čas sestavení
settings-about-git_sha = Commit sestavení (SHA)
settings-about-disclaimer-title = Vyloučení odpovědnosti
settings-about-disclaimer-body = Aplikace { -app-name } je upravený přepis programu SlimeVR Server vydaný pod jiným názvem. Jde o verzi třetí strany, která není spojena se SlimeVR a nemá její podporu ani schválení. SlimeVR neodpovídá za problémy s touto verzí; hlaste je tomuto projektu. Všechny související názvy a ochranné známky patří příslušným vlastníkům.
settings-interface-behavior-gamepad_navigation = Navigace gamepadem
settings-interface-behavior-gamepad_navigation-description = Umožní připojeným gamepadům ovládat rozhraní aplikace { -app-name }.
settings-sidebar-maintenance = Údržba doplňků
settings-maintenance-description = Spravujte ovladače SteamVR, zkratky na ovladačích a nástroje údržby.
settings-maintenance-driver-title = Ovladač SteamVR OpenVR
settings-maintenance-driver-update_failed_title = Registrace ovladače SteamVR OpenVR se nezdařila
settings-maintenance-driver-update_running = Ukončete SteamVR a vyberte „{ firmware_tool-retry }“, aby se nainstalovala odpovídající verze ovladače { -app-name }.
settings-maintenance-driver-update_missing = Konfigurace SteamVR nebyla nalezena. Jednou spusťte SteamVR, pak ho ukončete a vyberte „{ firmware_tool-retry }“, aby mohla aplikace { -app-name } zaregistrovat ovladač.
settings-maintenance-driver-update_failed = Aplikaci { -app-name } se nepodařilo aktualizovat ovladač SteamVR.
settings-maintenance-driver-update_ignore = Ignorovat
settings-maintenance-driver-update_ignore_hint = Pokud SteamVR teď nepotřebujete (například při používání OSC se samostatným headsetem), vyberte „{ settings-maintenance-driver-update_ignore }“ a registraci ovladače přeskočte. Později ji můžete provést ručně v { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Spravujte přibalený ovladač { -bundled-driver-name } a přepínejte mezi ovladačem { -bundled-driver-name } a ovladačem SlimeVR bez oprávnění správce.
settings-maintenance-steamvr-runtime = Běhové prostředí SteamVR
settings-maintenance-driver-rust = Přibalený ovladač ({ -bundled-driver-name })
settings-maintenance-driver-official = Ovladač SlimeVR
settings-maintenance-driver-conflict = Jsou povoleny oba ovladače – { -bundled-driver-name } i ovladač SlimeVR. Přepněte na jeden z nich, abyste předešli duplicitním virtuálním trackerům.
settings-maintenance-driver-actions = Akce ovladače
settings-maintenance-driver-actions-description = Pokud SteamVR právě běží, změny se projeví po jeho restartování.
settings-maintenance-driver-register = Registrovat a povolit
settings-maintenance-driver-unregister = Zrušit registraci
settings-maintenance-driver-registered = Zaregistrován
settings-maintenance-driver-version_bundled = Přibalený v{ $version }
settings-maintenance-driver-version_mismatch = Zaregistrovaný v{ $registered } · Přibalený v{ $bundled }
settings-maintenance-driver-register_only = Registrovat
settings-maintenance-driver-flatpak = Ovladač se při spuštění registruje pro nativní Steam i Steam ve Flatpaku. Zrušením registrace vypnete automatickou registraci. Opětovnou registrací ji znovu zapnete.
settings-maintenance-driver-possible_conflict = Je zaregistrován ovladač { -bundled-driver-name } i ovladač SlimeVR. Ve SteamVR povolte pouze jeden z nich, abyste předešli duplicitním trackerům.
settings-maintenance-driver-switch_rust = Použít { -bundled-driver-name }
settings-maintenance-driver-switch_official = Přepnout na ovladač SlimeVR
settings-maintenance-state-running = Běží
settings-maintenance-state-not_running = Neběží
settings-maintenance-state-enabled = Povoleno
settings-maintenance-state-disabled = Zakázáno
settings-maintenance-state-blocked = Blokováno
settings-maintenance-state-not_installed = Nenainstalováno
settings-maintenance-bindings-title = Zkratky na ovladačích SteamVR
settings-maintenance-bindings-status = Služba zkratek
settings-maintenance-bindings-autostart = Automaticky povolit při spuštění SteamVR
settings-maintenance-bindings-autostart-description = V nastavení vazeb ovladačů ve SteamVR vyberte { -app-name } a přiřaďte tlačítka pro resetování, kalibraci nasazení a pozastavení sledování.
settings-maintenance-bindings-actions = Pokročilá diagnostika
settings-maintenance-bindings-start = Spustit
settings-maintenance-bindings-stop = Zastavit
settings-maintenance-bindings-restart = Restartovat
settings-maintenance-bindings-disable = Zakázat
settings-maintenance-bindings-state-running = Běží
settings-maintenance-bindings-state-waiting_for_steamvr = Čekání na SteamVR
settings-maintenance-bindings-state-stopped = Zastaveno
settings-maintenance-bindings-state-disabled = Zakázáno
settings-maintenance-bindings-state-failed = Selhalo
settings-maintenance-bindings-retry-paused = Automatické pokusy skončily. Pro další pokus restartujte službu zkratek nebo SteamVR.
settings-maintenance-bindings-unresponsive = OpenVR neodpovídá. Pokud problém přetrvává, restartujte aplikaci { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR neběží. Zkratky se automaticky aktivují při spuštění SteamVR.
settings-maintenance-bindings-feedback-steamvr_required = Chcete-li zkratky aktivovat ručně, nejprve spusťte SteamVR.
settings-maintenance-tools-title = Nástroje pro údržbu systému
settings-maintenance-tools-description = Výjimky brány Windows Firewall a ovladače USB-na-sériový port pro ESP vyžadují oprávnění správce a spouštějí se v samostatném viditelném okně konzole, aby nedocházelo k tichému zvyšování oprávnění a falešným poplachům antivirů.
settings-maintenance-tools-external = Externí nástroje
settings-maintenance-tools-external-description = Spusťte přibalenou interaktivní konzoli nástrojů nebo otevřete složku aplikace.
settings-maintenance-tools-open_script = Otevřít konzoli nástrojů
settings-maintenance-tools-open_app_dir = Otevřít složku aplikace
settings-maintenance-backup-title = Záloha a obnovení
settings-maintenance-backup-mobile_title = Záloha konfigurace
settings-maintenance-backup-description = Exportujte své profily, přiřazení trackerů a nastavení aplikace do přenosného archivu .zip nebo obnovte dřívější zálohu.
settings-maintenance-backup-mobile_description = Obnovte své profily, přiřazení trackerů a nastavení aplikace z přenosné zálohy .zip vytvořené na počítači.
settings-maintenance-backup-include_media = Zahrnout modely VRM a vlastní zvuky
settings-maintenance-backup-include_media-description = Přidá uložené avatary VRM a vlastní soubory zvukové odezvy do archivu zálohy (zvětší velikost souboru).
settings-maintenance-backup-actions = Archiv konfigurace
settings-maintenance-backup-actions-description = Před obnovením zálohy se automaticky uloží bezpečnostní kopie vašeho aktuálního nastavení.
settings-maintenance-backup-export = Exportovat zálohu (.zip)
settings-maintenance-backup-import = Importovat zálohu (.zip)
settings-maintenance-backup-save_title = Exportovat zálohu konfigurace
settings-maintenance-backup-open_title = Importovat zálohu konfigurace
settings-maintenance-backup-filter = Záloha konfigurace (.zip)
settings-maintenance-backup-too_large = Vybraná záloha překračuje limit { $maxMb } MB.
settings-maintenance-backup-exported = Exportováno { $files } souborů do { $path }.
settings-maintenance-backup-exported_count = Záloha konfigurace byla exportována ({ $files } souborů).
settings-maintenance-backup-import-confirm_title = Obnovit zálohu konfigurace?
settings-maintenance-backup-import-confirm_body = Tato záloha byla vytvořena { $date } ({ -app-name } { $version }) a obsahuje { $files } souborů ({ $media } mediálních souborů). Aktuální nastavení bude před obnovením automaticky zálohováno.
settings-maintenance-backup-import-confirm_action = Obnovit zálohu
settings-maintenance-backup-import-cancel = Zrušit
settings-maintenance-backup-imported = Obnoveno { $files } souborů ze zálohy. Bezpečnostní kopie předchozího nastavení byla uložena automaticky.
settings-maintenance-backup-imported_partial = Obnoveno { $files } souborů ze zálohy, ale některé položky místního úložiště aplikace se nepodařilo obnovit: { $error }. Bezpečnostní kopie předchozího nastavení byla uložena automaticky.
settings-maintenance-unregister_all-title = Zrušit registraci všech systémových integrací
settings-maintenance-unregister_all-description = Připravte tuto instalaci na odebrání zrušením registrace ovladače SteamVR, vypnutím automatického spuštění se SteamVR, vypnutím spuštění při přihlášení a bezpečným vyčištěním souborů hostitelského mostu Flatpak. Vaše kalibrace, profily ani uživatelská data se nikdy nesmažou.
settings-maintenance-unregister_all-description_login_only = Připravte tuto instalaci na odebrání vypnutím spuštění při přihlášení. Vaše kalibrace, profily ani uživatelská data se nikdy nesmažou.
settings-maintenance-unregister_all-field = Vyčištění před odinstalací
settings-maintenance-unregister_all-field-description = Odebere registrace v operačním systému a SteamVR, zatímco všechna osobní data a profily zůstanou nedotčeny.
settings-maintenance-unregister_all-action = Zrušit registraci všech integrací
settings-maintenance-unregister_all-confirm_title = Zrušit registraci všech systémových integrací?
settings-maintenance-unregister_all-confirm_body = Tím zrušíte registraci ovladače SteamVR OpenVR, vypnete Spustit se SteamVR, vypnete Spustit při přihlášení a po ukončení SteamVR odeberete adresáře hostitelského mostu Flatpak. Vaše uživatelské profily, kalibrace a osobní data zůstanou nedotčeny.
settings-maintenance-unregister_all-confirm_body_login_only = Tím vypnete Spustit při přihlášení. Vaše uživatelské profily, kalibrace a osobní data zůstanou nedotčeny.
settings-maintenance-unregister_all-confirm_action = Zrušit vše
settings-maintenance-unregister_all-success = Registrace všech systémových integrací byla zrušena. Vaše profily, kalibrace a osobní data nebyly upraveny.
settings-maintenance-unregister_all-partial = U některých systémových integrací se nepodařilo zrušit registraci: { $details }. Ostatní kroky byly dokončeny a vaše osobní data nebyla upravena.
settings-maintenance-unregister_all-failed = Nepodařilo se zrušit registraci systémových integrací: { $details }. Vaše profily, kalibrace a osobní data nebyly upraveny.
settings-maintenance-unregister_all-step-driver = Ovladač SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = Spustit se SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Spustit při přihlášení
settings-shortcuts-registration_failed = Jednu nebo více globálních klávesových zkratek se systému nepodařilo zaregistrovat.
settings-interface-behavior-start_with_steamvr = Spustit se SteamVR
settings-interface-behavior-start_with_steamvr-description = Zaregistruje { -app-name } jako překryvnou aplikaci při spuštění SteamVR, takže se spustí automaticky při startu SteamVR.
settings-interface-behavior-close_with_steamvr = Zavřít se SteamVR
settings-interface-behavior-close_with_steamvr-description = Automaticky ukončit aplikaci { -app-name } poté, co se během relace zavře SteamVR.
settings-interface-behavior-steamvr_overlay = Překryvná aplikace SteamVR
settings-interface-behavior-steamvr_overlay-description = Panel SteamVR zobrazuje okno aplikace { -app-name } z plochy.
settings-interface-behavior-steamvr_tracker_alerts = Upozornění na odpojení trackeru
settings-interface-behavior-steamvr_tracker_alerts-description = Zobrazit upozornění ve VR, když se tracker odpojí nebo znovu připojí.
settings-interface-behavior-steamvr_hid_tracker_alerts = Zahrnout i HID trackery
settings-interface-behavior-steamvr_low_battery_alerts = Upozornění na slabou baterii trackerů
settings-interface-behavior-steamvr_calibration_guide = Průvodce kalibrací ve VR
settings-interface-behavior-steamvr_calibration_guide-description = Zobrazí pokyny ke kalibraci v headsetu. Kalibraci můžete spustit z počítače i při vypnuté překryvné aplikaci.

## Windows installer
installer-group-steamvr = Integrace SteamVR:
installer-group-system = Možnosti systému (firewall a ESP vyžadují práva správce):
installer-task-steamvr_keep = Ponechat stávající ovladač SteamVR beze změny (bezpečné při spuštěném VR)
installer-task-steamvr_install = Nainstalovat / aktualizovat a povolit ovladač { -bundled-driver-name } (zakáže ovladač SlimeVR, pokud je přítomen)
installer-task-firewall = Přidat / aktualizovat výjimky brány Windows Firewall
installer-task-esp = Nainstalovat USB ovladače ESP (jen pro Wi-Fi trackery, s přijímačem nejsou potřeba)
installer-uninstall-title = Odinstalovat { -app-name }
installer-uninstall-desc = Vyberte další položky, které chcete při odinstalaci { -app-name } odstranit. Nastavení a kalibrační data jsou ve výchozím nastavení zachována.
installer-uninstall-purge-label = Smazat všechna osobní nastavení a data aplikace
installer-uninstall-purge-hint = Odstraní kalibrační profily, tělesné proporce, modely VRM, nainstalované pluginy a místní data v:
installer-uninstall-firewall-label = Odstranit pravidla brány Windows Firewall pro { -app-name }
installer-uninstall-firewall-hint = Vyžaduje potvrzení správce. Odmítnutí výzvy odinstalaci nezruší.
installer-uninstall-continue = Odinstalovat
installer-uninstall-purge-confirm = Opravdu chcete trvale smazat všechna nastavení { -app-name }, kalibrační profily, tělesné proporce, modely VRM a pluginy? Tuto akci nelze vrátit zpět.

## Upstream parity & quality additions
settings-serial-clear_pairing = Vymazat párování
settings-serial-clear_pairing-confirm = Vymazat párování na { $tracker }?
settings-serial-clear_pairing-loss = Spárované vazby trackerů uložené v tomto zařízení budou vymazány.
home-sort-label = Seřadit trackery
home-sort-default = Výchozí (podle zařízení)
home-sort-body_part = Část těla
home-sort-asc = Vzestupně
home-sort-desc = Sestupně
tracker-warmup-label = Tepelná připravenost
tracker-warmup-startup_hold-short = Nehýbejte se ({ $secs }s)
tracker-warmup-startup_hold-detail = Ponechte tracker v klidu ještě { $secs } s, aby se po spuštění ustálil posun gyroskopu.
tracker-warmup-cold_start-short = Studený start
tracker-warmup-cold_start-detail = Detekován studený start. Vypněte tracker, nechte jej ohřát na pokojovou teplotu a poté jej znovu zapněte.
tracker-warmup-warming_up-short = Zahřívání ({ $mins }m)
tracker-warmup-warming_up-detail = Tepelná stabilita zatím nepotvrzena (běží { $mins } min). Pouze informační; kalibrace na to nečeká.
tracker-warmup-stable-short = Teplota stabilní
tracker-warmup-stable-detail = Teplota IMU se ustálila (změna < 0,5 °C). Pouze informační.
settings-osc-vmc-avatar-add = Přidat VRM
settings-osc-vmc-avatar-remove = Odebrat { $name }
settings-interface-appearance-date_format = Formát data
settings-interface-appearance-date_format-description = Určuje formát zobrazování dat v záznamech, v sekci O aplikaci a u dat sestavení firmwaru.
settings-interface-appearance-date_format-auto = Automaticky ({ $sample })
settings-interface-sounds-custom_title = Vlastní zvuky zpětné vazby
settings-interface-sounds-custom_description = Vyberte vlastní zvukové soubory (WAV, OGG, FLAC nebo MP3) pro jednotlivé zvukové signály.
settings-interface-sounds-default = Vestavěný výchozí
settings-interface-sounds-choose = Vybrat
settings-interface-sounds-preview = Přehrát zvuk
settings-interface-sounds-reset = Obnovit
settings-interface-sounds-slot-full_reset = Plný reset
settings-interface-sounds-slot-yaw_reset = Rychlý reset
settings-interface-sounds-slot-mounting_reset = Reset nasazení
settings-interface-sounds-slot-countdown = Odpočet
settings-interface-sounds-slot-tracking_pause = Pozastavit sledování
settings-interface-sounds-slot-tracking_play = Obnovit sledování
settings-interface-sounds-slot-mew = Signál resetu
tracker-status-fallback = Záložní režim
tracker-detail-drift_rate = Rychlost driftu vybočení (Yaw)
tracker-detail-mounting_axis_offset = Odchylka osy uchycení
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Zachovat trasy trupu a nohou při odpojení
settings-routing-fallback-description = Udržuje výstupy SteamVR a VRChat OSC aktivní pro řetězce trupu a nohou, dokud zůstávají živé sousední trackery; u paží a loktů se automaticky vypíná ve prospěch IK hry.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Rychlostně adaptivní vyhlazování
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Snižuje zpoždění vyhlazování při rychlém pohybu a zachovává plynulou filtraci při pomalém pohybu nebo v klidu.
settings-continuous_calibration-pause_not_upright-label = Pozastavit centrování mimo stoj a sed
settings-continuous_calibration-pause_not_upright-description = Zachovává klidové uzamčení vybočení, ale pozastaví pohyblivé centrování při klečení nebo ležení.
settings-sidebar-diagnostics = Diagnostika připojení
settings-diagnostics-description = Aktuální stav připojení, frekvence telemetrie, ztráta paketů, drift vybočení a události odpojení či zamrznutí v této relaci.
settings-diagnostics-summary-title = Souhrn relace
settings-diagnostics-uptime = Doba běhu relace
settings-diagnostics-active = Aktivní trackery
settings-diagnostics-fallback = Aktivní záloha
settings-diagnostics-drops = Výpadky a potíže
settings-diagnostics-trackers-title = Stav připojení trackerů
settings-diagnostics-trackers-empty = V této relaci zatím nebyly zjištěny žádné trackery.
settings-diagnostics-unavailable = Diagnostika připojení není z aktuálního hostitele dostupná.
settings-diagnostics-frozen = Zamrzlý
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Ztráta { $value }
settings-diagnostics-tracker-drops = { $count } výpadků
settings-diagnostics-events-title = Události připojení relace
settings-diagnostics-events-count = Zobrazeno posledních { $count } událostí
settings-diagnostics-events-empty = V této relaci nebyly zaznamenány žádné výpadky, vypršení času ani zamrznutí.
settings-diagnostics-clear_events = Vymazat události
settings-diagnostics-reason-disconnected = Odpojeno
settings-diagnostics-reason-timed_out = Vypršel čas
settings-diagnostics-reason-error = Chyba
settings-diagnostics-reason-occluded = Zakryto
settings-diagnostics-reason-frozen = Rotace zamrzla
settings-diagnostics-reason-reconnected = Znovu připojeno
settings-about-licenses-title = Open-source licence
settings-about-licenses-description = Zobrazte licenční podmínky tohoto projektu, upozornění původního SlimeVR-Serveru, přibalených písem a OpenVR SDK.
settings-about-licenses-show = Zobrazit licence
settings-about-licenses-group-project = Tento projekt
settings-about-licenses-group-upstream = Původní projekt a třetí strany
settings-about-licenses-copy = Kopírovat
settings-about-licenses-copied = Zkopírováno
settings-about-licenses-close = Zavřít
settings-interface-appearance-fallback_font = Vlastní záložní písma
settings-interface-appearance-fallback_font-description = Rodiny písem oddělené čárkami přidané za hlavní písmo rozhraní pro chybějící znaky. Pro výchozí ponechte prázdné.
settings-interface-appearance-fallback_font-placeholder = např. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Nebyla nalezena pravidla Linux USB / HID udev
linux_udev-banner-description = Přijímače SlimeNRF a USB trackery se nemusí otevřít bez oprávnění udev v /etc/udev/rules.d.
linux_udev-banner-show_steps = Příkaz pro instalaci
linux_udev-banner-hide_steps = Skrýt příkaz
linux_udev-banner-dismiss = Zavřít
settings-section-prev = Předchozí sekce nastavení
settings-section-next = Další sekce nastavení
settings-pull_next-hint = Tažením nahoru přejdete na { $section }
settings-pull_next-release = Uvolněním přejdete na { $section }
settings-pull_prev-hint = Potáhnutím dolů přejdete na { $section }
settings-scroll_prev-hint = Pokračujte v posouvání nahoru pro přechod na { $section }
settings-scroll_next-hint = Pokračujte v posouvání dolů pro přechod na { $section }
android-notification-connected = Připojeno trackerů: { $count }
android-notification-idle = Žádné připojené trackery · běží na pozadí
android-notification-exit = Ukončit
android-notification-permission-title = Oprávnění k oznámením na pozadí
android-notification-permission-desc = Povolte oznámení, aby Android při běhu { -app-name } na pozadí zobrazoval počet připojených trackerů a tlačítko Ukončit.
android-notification-permission-status-granted = Povoleno
android-notification-permission-status-default = Nepovoleno
android-notification-permission-status-denied = Zablokováno
android-notification-permission-request = Povolit oznámení
android-notification-permission-open_settings = Otevřít nastavení aplikace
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
settings-continuous_calibration-bypass-label = Dočasně vynechat korekce
settings-continuous_calibration-bypass-description = Dočasně pozastaví používání naučených korekcí, aniž by vymazala nebo změnila uložené hodnoty kalibrace. Můžete tak porovnat neupravenou pózu.
settings-continuous_calibration-status-badge-bypassed = Korekce vynechány
settings-continuous_calibration-status-text-bypassed = Korekce se dočasně nepoužívají; uložené hodnoty kalibrace zůstávají beze změny.
settings-continuous_calibration-tracker-bypassed = Korekce vynechány
tracker-continuous_calibration-bypassed = Průběžná kalibrace: korekce vynechány
home-continuous_calibration_bypassed_banner = Korekce průběžné kalibrace jsou dočasně vynechány. Kliknutím otevřete nastavení.
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Offsety pro hry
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
game-offsets-description = Po zapnutí se změny ihned projeví ve hře. Zrušením nebo opuštěním stránky obnovíte uložené hodnoty.
game-offsets-enabled = Používat offsety ve hře
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Upravit offsety pro hry
game-offsets-hip = Kyčel
game-offsets-chest = Hrudník
game-offsets-knee = Kolena
game-offsets-elbow = Lokty
game-offsets-foot = Chodidla
game-offsets-link = Propojit obě strany
game-offsets-up = Nahoru / dolů
game-offsets-forward = Dopředu / dozadu
game-offsets-knee-hint = Kladný posun nahoru přiblíží bod ke kyčli. Obě osy se otáčejí se stehnem.
game-offsets-elbow-hint = Kladný posun nahoru přiblíží bod k rameni. Obě osy se otáčejí s nadloktím.
game-offsets-foot-hint = Výchozí bod je na konci segmentu chodidla. Kladné hodnoty ho posunou nahoru nebo ke špičce.
game-offsets-torso-hint = Kladné hodnoty posunou bod nahoru nebo dopředu vzhledem k trupu.
game-offsets-reset = Resetovat tento bod
game-offsets-reset-pair = Resetovat obě strany
game-offsets-apply = Uložit offsety
game-offsets-original = Původní bod
game-offsets-draft = Náhled
game-offsets-live = Živě
game-offsets-front = Zepředu
game-offsets-side = Z boku
game-offsets-lift = Zvednuté koleno
game-offsets-example = Ukázková póza
game-offsets-detail = Detail
game-offsets-unrouted = Tento bod nemá přiřazený výstup do hry
game-offsets-invalid = Zadejte hodnotu od −{ $cm } do +{ $cm } cm.
game-offsets-failed = Offsety se nepodařilo použít. Zkuste to znovu.
game-offsets-unavailable = Chcete-li upravit offsety, připojte se k serveru pro sledování pohybu.
game-offsets-saved = Offsety jsou uložené. Chcete-li je použít ve hře, zapněte je.
game-offsets-recalibrate = Poloha se změnila. Ve hře znovu zkalibrujte sledování celého těla.
game-offsets-dirty = Neuložené změny
game-offsets-pick = Vyberte bod na kostře nebo použijte tlačítka výše.
game-offsets-proportions-enabled = Proporce ve hře
game-offsets-points-enabled = Offsety bodů uchycení
game-offsets-chain = Kostra ve hře
game-offsets-arm = Proporce paží
game-offsets-arm-length = Celková délka paže
game-offsets-elbow-shift = Poloha lokte
game-offsets-arm-hint = Pro režim Height ve VRChatu. Kladné hodnoty zkrátí nadloktí a o stejnou délku prodlouží předloktí. Zápěstí zůstane na místě.
game-offsets-arm-saved = Uloženo: { $percent } %
game-offsets-arm-reset = Obnovit proporce paží
game-offsets-leg = Proporce nohou
game-offsets-knee-shift = Výška kolena
game-offsets-hip-anchor = Referenční bod kyčlí
game-offsets-hip-anchor-desc = 0 % Střed mezi kyčlemi, 50 % Pánev, 100 % Bedra. Nad 50 % tracker částečně přebírá rotaci beder.
game-offsets-hip-anchor-legs = Střed mezi kyčlemi
game-offsets-hip-anchor-pelvis = Pánev
game-offsets-hip-anchor-waist = Bedra
game-offsets-hip-anchor-custom = Vlastní
game-offsets-hip-position = Referenční poloha kyčlí
game-offsets-chest-anchor = Referenční bod hrudníku
game-offsets-chest-anchor-desc = Vyberte polohu trackeru hrudníku. Rotaci pak můžete upravit zvlášť.
game-offsets-chest-anchor-upper = Horní část
game-offsets-chest-anchor-center = Střed hrudníku
game-offsets-chest-anchor-lower = Dolní část
game-offsets-chest-rotation = Váha rotace dolní části hrudníku
game-offsets-chest-rotation-desc = Při 0 % tracker kopíruje rotaci horní části hrudníku, při 100 % rotaci dolní části.
game-offsets-ankle-mode = Způsob posunu kotníku
game-offsets-ankle-mode-desc = Posun se standardně řídí natočením bérce. Při posunu samotného trackeru se řídí chodidlem. Poloha kolene ani délka nohy se nemění.
game-offsets-ankle-mode-skeleton = Upravit kostru ve hře
game-offsets-ankle-mode-tracker = Posunout jen tracker chodidla
game-offsets-ankle-height = Výška kotníku
game-offsets-ankle-shift = Kotník dopředu / dozadu
game-offsets-leg-length = Celková délka nohy
game-offsets-leg-hint = Trup vyrovnává změnu délky nohou, aby výška očí ve stoje zůstala stejná. Snížení výšky kolene (−) odpovídá avatarům s delšími stehny a kratšími bérci (zvýšení + naopak); při stoji posouvá koleno a při ohnutí nebo zvednutí nohy posouvá koleno i volné chodidlo. Kladné hodnoty posouvají kotník nahoru nebo dopředu.
game-offsets-torso = Proporce trupu
game-offsets-torso-length = Délka trupu
game-offsets-chest-shift = Délka hrudníku
game-offsets-shoulder-width = Šířka ramen
game-offsets-hip-width = Šířka boků
game-offsets-chest-shift-hint = Délka trupu mění měřítko horní části těla nezávisle na délce nohou a posouvá kyčle, kolena i kotníky společně bez vynuceného pokrčení kolen. Kladné hodnoty délky hrudníku prodlouží hrudník a o stejnou délku zkrátí pas.
game-offsets-torso-reset = Obnovit proporce trupu
game-offsets-general = Obecné proporce
game-offsets-avatar = Proporce tohoto avatara
game-offsets-avatar-save = Uložit pro tohoto avatara
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Avatar nebyl rozpoznán. Používají se obecné proporce.
game-offsets-clear-avatar = Zrušit rozpoznání avatara
game-offsets-clear-hint = Uložené profily zůstanou zachovány a aplikace bude dál sledovat změny avatara.
game-offsets-discarded = Avatar nebo profil se změnil. Neuložené změny byly zahozeny.
game-offsets-edit-general = Upravit obecné proporce
game-offsets-override-kept = I po uložení bude tento avatar používat vlastní proporce.
game-offsets-profiles = Uložené profily avatarů
game-offsets-empty-profiles = Nejsou uloženy žádné profily avatarů.
game-offsets-copy = Zkopírovat proporce do návrhu
game-offsets-save-all = Uložit změny pro tohoto avatara i společné změny
game-offsets-shared-dirty = Neuložené změny pro všechny avatary
game-offsets-modes = Naposledy uloženo ve VRChatu
game-offsets-reread = Načíst znovu
game-offsets-modes-hint = Režim Height upravuje velikost avatara podle vaší tělesné výšky. Pouze režim Lock Both zohledňuje kromě natočení hrudníku i jeho polohu.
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
game-offsets-shared = Přepínače vrstev a poloha trackerů chodidel platí pro všechny avatary. Ve výchozím nastavení sdílejí i offsety bodů uchycení.
game-offsets-avatar-points = Vlastní body uchycení pro tohoto avatara
game-offsets-avatar-points-desc = Uložit offsety jen pro tohoto avatara. Vypnutím obnovíte sdílené offsety.
game-offsets-leg-reset = Obnovit proporce nohou
game-offsets-leg-adjusted = { $side }: Poloha kolena upravena
game-offsets-leg-fallback = { $side }: Polohu kolena nelze určit. Použije se původní poloha kloubu.
game-offsets-bend = Pokrčené paže
game-offsets-reach = Natažené paže
game-offsets-arm-missing = { $side }: Zápěstí není sledováno. Použije se původní poloha lokte.
game-offsets-arm-ambiguous = { $side }: Směr lokte není jednoznačný. Použije se původní poloha lokte.
game-offsets-arm-gap = { $side }: Zápěstí je { $cm } cm mimo dosah paže ve hře. Loket je nastaven do krajní polohy.
game-offsets-arm-adjusted = { $side }: Poloha lokte upravena
body-check-title = Zkontrolovat kostru ve VR
body-check-stop = Ukončit kontrolu ve VR
body-check-joint = Měření kloubů
body-check-mount = Poloha trackeru
body-check-controller = Ovladač pro měření
body-check-knee = { $side } · Koleno
body-check-ankle = { $side } · Kotník
body-check-elbow = { $side } · Loket
body-check-wrist = { $side } · Zápěstí
body-check-hip = { $side } · Kyčel
body-check-tip = Bod dotyku (cm)
body-check-axes = Od počátku souřadnic ovladače směřuje +X doprava, +Y nahoru a +Z dozadu. Zarovnejte bílou tečku s bodem dotyku.
body-check-how = Zavřete ovládací panel. Přiložte bílou tečku ke kloubu nebo trackeru a stiskněte spoušť tohoto ovladače. Výsledek uvidíte po opětovném otevření panelu.
body-check-colors = Azurové čáry znázorňují kostru. Jantarové tečky označují odhadované polohy trackerů, zelené naměřené polohy.
body-check-live = Živě
body-check-mark = Poslední měření
body-check-values = Sonda { $probe } cm · Cíl { $target } cm · Rozdíl { $delta } cm
body-check-save = Uložit polohu trackeru
body-check-clear = Použít odhadovanou polohu
body-check-saved = Používá se naměřená poloha
body-check-unavailable = Použijte balíček pro Windows nebo Linux se zapnutým ovladačem SteamVR.
body-check-waiting = Čeká se na překryvnou vrstvu SteamVR. Spusťte SteamVR a připojte ovladač SteamVR.
body-check-head = Čeká se na sledování headsetu. Obnovte sledování a zkontrolujte ovladač SteamVR.
body-check-hand = Přesuňte vybraný ovladač do zorného pole.
body-check-tracker = Připojte tracker, přiřaďte ho k této části těla a dokončete reset.
body-check-busy = Dokončete kalibraci a pokračujte v kontrole ve VR.
body-check-error = Měření se nezdařilo. Zkontrolujte vybraný tracker a zkuste to znovu.
body-check-physical = Fyzická kostra (azurově)
body-check-game = Kostra ve hře (růžové přerušované čáry)
body-check-bindings = Body uchycení (žluté čtverečky)
body-check-length-help = Použijte stejný ovladač a stejný bod dotyku. Na jedné straně těla označte oba konce měřené části končetiny. Pro měření šířky označte obě ramena nebo oba kyčelní klouby. Pro délku trupu označte horní okraj horní části hrudníku a dolní okraj pánve (Kyčel).
body-check-repeat-help = Pro kontrolu shody výsledků změřte každý bod alespoň 3krát. Pro každý bod se používá posledních 5 měření. Měření vždy vychází z fyzické kostry.
body-check-single = Jedno měření
body-check-repeat = Opakované měření
body-check-stable = Stabilní
body-check-unstable = Neshodné
body-check-stats = Nejméně měření na bod: { $count } · Největší rozpětí: { $spread }
body-check-difference = Rozdíl mezi stranami: { $delta }
body-check-preview = Zobrazit náhled proporcí ve VR
body-check-preview-help = Přes současnou azurovou kostru se růžově zobrazuje navržená kostra. Vypnutím náhledu obnovíte nastavení kostry ve hře a bodů uchycení.
body-check-marked = Označeno: { $joints }
body-check-remeasure = Zkontrolujte označení obou kloubů a měření zopakujte.
body-check-reset = Vymazat značky
body-check-confirm = Použít navržené změny. Délky končetin platí pro obě strany těla.
body-check-apply = Použít proporce
body-check-applied = Tělesné proporce byly aktualizovány.
body-check-active = Kontrola ve VR běží
body-check-panel-tab = Kontrola VR
body-check-preview-tab = 3D náhled
body-check-open-panel = Zobrazit panel
body-check-hide-panel = Skrýt panel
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
settings-about-build_number = Sestavení
settings-about-updates-title = Aktualizace aplikace
settings-about-updates-description = Kontrolujte nová vydání { -app-name } bez přerušení sledování.
settings-about-updates-running = Spuštěná verze: { $version }
settings-about-updates-channel = Odebíraný kanál
settings-about-updates-channel-stable = Stabilní
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Přejít na { $version }
settings-about-updates-keep = Ponechat aktuální verzi
settings-about-updates-switch_install = Přejít a restartovat
settings-about-updates-switch_hint = V obou případech zůstane odběr kanálu { $channel } aktivní.
settings-about-updates-switch_backup = Starší verze nemusí umět přečíst nastavení. Před přechodem { -app-name } zálohuje nastavení a profily do složky channel-backups/.
settings-about-updates-channel-deferred = Přepnutí kanálu se použije po dokončení aktuální aktualizace.
settings-about-updates-auto_check = Kontrolovat aktualizace při spuštění
settings-about-updates-auto_check-description = Kontrolovat aktualizace při spuštění a upozornit na novou verzi.
settings-about-updates-distribution = Typ instalace
settings-about-updates-distribution-windows_installed = Instalační program Windows
settings-about-updates-distribution-standalone = Přenosný archiv
settings-about-updates-distribution-standalone_mixed = Přenosná složka s uživatelskými soubory
settings-about-updates-distribution-standalone_readonly = Přenosné umístění bez práva zápisu
settings-about-updates-distribution-managed = Správce balíčků ({ $format })
settings-about-updates-managed-system = Systém
settings-about-updates-distribution-mobile = Mobilní balíček aplikace
settings-about-updates-distribution-development = Vývojové sestavení
settings-about-updates-distribution-unknown = Ruční instalace
settings-about-updates-check = Zkontrolovat aktualizace
settings-about-updates-checking = Kontroluji aktualizace…
settings-about-updates-status-unavailable = Automatická kontrola aktualizací není v tomto sestavení povolena.
settings-about-updates-status-up_to_date = Používáte nejnovější verzi v kanálu { $channel }.
settings-about-updates-status-no_platform = Verze { $version } je k dispozici v kanálu { $channel }, ale pro tuto platformu zatím není balíček.
settings-about-updates-status-unpublished = Odebíráte kanál { $channel }. Zatím v něm nevyšla žádná verze.
settings-about-updates-status-older = Používáte verzi { $current }. Kanál { $channel } nabízí verzi { $version }. Nejprve si zálohujte nastavení. Starší verze ho nemusí umět načíst.
settings-about-updates-status-available = Verze { $version } je k dispozici v kanálu { $channel }.
settings-about-updates-status-downloading = Stahování { $version }…
settings-about-updates-status-ready = Verze { $version } je ověřena a připravena k instalaci.
settings-about-updates-status-installing = Příprava instalace { $version } a restartu…
settings-about-updates-status-failed = Aktualizace se nezdařila: { $reason }
settings-about-updates-notes_title = Poznámky k vydání
settings-about-updates-notes_empty = Toto vydání neobsahuje žádné poznámky k vydání.
settings-about-updates-download = Stáhnout aktualizaci
settings-about-updates-cancel = Zrušit stahování
settings-about-updates-retry = Zkusit znovu
settings-about-updates-install_restart = Aktualizovat a restartovat
settings-about-updates-open_download = Otevřít stránku vydání
settings-about-updates-wait = Počkat na další aktualizaci
settings-about-updates-switch_download = Stáhnout pro přechod
settings-about-updates-android_older = Android může instalaci zablokovat. Aplikaci neodinstalovávejte a počkejte na kompatibilní verzi.
settings-about-updates-portable_older = Rozbalte archiv do nové složky.
settings-about-updates-manual_mixed = Tato složka obsahuje další soubory ({ $files }) mimo zabalený archiv. Stáhněte a rozbalte { $version } do nové složky, aby nedošlo k přepsání vašich souborů.
settings-about-updates-manual_readonly = Aplikaci nelze v tomto umístění aktualizovat. Stáhněte a rozbalte { $version } do zapisovatelného umístění nebo aktualizujte s právy správce.
settings-about-updates-manual_managed = Aktualizujte přes { $format }.
settings-about-updates-manual_unknown = Automatické nahrazení je pro nerozpoznanou strukturu zakázáno. Stáhněte { $version } a rozbalte ji do samostatné složky.
settings-about-updates-blocked = Před restartováním kvůli aktualizaci dokončete probíhající práci: { $reason }
settings-about-updates-blocker-bvh = Probíhá nahrávání BVH
settings-about-updates-blocker-motion = Probíhá záznam pohybu
settings-about-updates-blocker-calibration = Probíhá kalibrace
settings-about-updates-blocker-firmware = Probíhá aktualizace firmwaru
settings-about-updates-blocker-steamvr = Aktivní relace SteamVR
settings-about-updates-confirm_trackers-title = Restartovat a nainstalovat { $version }?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] Aktuálně je připojen 1 tracker. Aktualizace pozastaví sledování a restartuje { -app-name }.
    [few] Aktuálně jsou připojeny { $count } trackery. Aktualizace pozastaví sledování a restartuje { -app-name }.
    *[other] Aktuálně je připojeno { $count } trackerů. Aktualizace pozastaví sledování a restartuje { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = Aktualizovat a restartovat
settings-about-updates-confirm_trackers-cancel = Pokračovat ve sledování
settings-about-updates-previous_error-title = Předchozí aktualizace nebyla dokončena
settings-about-updates-previous_error-dismiss = Zavřít
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = Staženo { $received }
settings-about-updates-package_status = Jádro { $shellVersion } (sestavení { $shellBuild }) · Balíček { $packageVersion } (sestavení { $packageBuild })
settings-about-updates-fast_ota_badge = Rychlá aktualizace
settings-about-updates-fast_ota_notice = Lehký aktualizační balíček. Použije se po rychlém restartu bez spouštění instalátoru.
settings-about-updates-package_next_launch = Připraveno — použije se při příštím spuštění.
settings-about-updates-package_ready_notice = Tato aktualizace je stažena a použije se automaticky při příštím spuštění.
settings-about-updates-staged_package_notice = Balíček { $version } z kanálu { $channel } je již stažen a aktivuje se při příštím spuštění.
settings-about-updates-extensions_staged =
    { $count ->
    [one] 1 aktualizace rozšíření je připravena a použije se při příštím spuštění.
    [few] { $count } aktualizace rozšíření jsou připraveny a použijí se při příštím spuštění.
    *[other] { $count } aktualizací rozšíření je připraveno a použijí se při příštím spuštění.
    }
app_update-title = Aktualizace softwaru
app_update-ready-title = Aktualizace připravena
app_update-target_version = Cílová verze { $version }
app_update-download_size = Velikost stažení { $size }
app_update-later = Později
app_update-downloading-heading = Stahování aktualizace…
app_update-downloading-continue_running = { -app-name } běží dál během stahování a ověřování.
app_update-download_background = Stahovat na pozadí
app_update-ready-question = Restartovat nyní a nainstalovat novou verzi?
app_update-ready-later_hint = Stažená aktualizace zůstane připravena k instalaci kdykoli později.
app_update-ready-not_now = Teď ne
app_update-restart_later = Restartovat později
app_update-ready-restart_now = Restartovat a nainstalovat
app_update-steamvr_deferred_notice = SteamVR běží. { -app-name } se nyní aktualizuje a restartuje; pokud se změnil ovladač OpenVR, aktualizace se dokončí po ukončení SteamVR.
topbar-update-available = Aktualizovat { $version }
topbar-announcements = Oznámení
topbar-announcements-unread = Oznámení ({ $count } nepřečtených)
announcements-title = Oznámení
announcements-unread_badge = { $count } nepřečtených
announcements-mark_all_read = Označit vše jako přečtené
announcements-refresh = Obnovit
announcements-close = Zavřít
announcements-unread_section = Nepřečtené ({ $count })
announcements-read_section = Přečtené ({ $count })
announcements-collapse = Sbalit
announcements-expand = Rozbalit
announcements-mark_read = Označit jako přečtené
announcements-read_badge = Přečteno
announcements-new_badge = Nové
announcements-back = Zpět
announcements-empty = Zatím žádná oznámení.
announcements-loading = Načítání oznámení…
announcements-error = Nepodařilo se obnovit oznámení: { $error }
announcements-retry = Zkusit znovu
announcements-category-event = Událost
announcements-category-notice = Oznámení
announcements-category-update = Aktualizace
announcements-category-maintenance = Údržba
announcements-action_error = Nepodařilo se uložit stav přečtení: { $error }
settings-sidebar-plugins = Pluginy
settings-plugins-panels_description = Panely nastavení poskytované aktivními pluginy.
settings-plugins-panel_error = Panel pluginu se nepodařilo vykreslit: { $error }
settings-plugins-panel_retry = Zkusit znovu
settings-plugins-page_unavailable = Tato stránka pluginu není dostupná.
settings-plugins-page_back = Zpět domů
settings-plugins-enabled = Povoleno
settings-plugins-runtime-title = Načtená rozšíření NSH
settings-plugins-runtime-empty = V této relaci nejsou načtena žádná rozšíření NSH.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Obnovit
settings-plugins-state-running = Běží
settings-plugins-state-trial = Zkušební
settings-plugins-state-incompatible = Nekompatibilní
settings-plugins-state-failed = Selhalo
settings-plugins-state-unknown = Neznámý
settings-plugins-state-disabled = Zakázáno
settings-plugins-state-paused = Pozastaveno
settings-plugins-requires-extension = Pozastaveno — vyžaduje povolené rozšíření { $id }.
settings-plugins-state-pending = Spustí se při příštím spuštění
settings-plugins-runtime-restart_hint = Instalace, aktualizace, povolení, zakázání nebo odinstalace rozšíření se projeví po restartu { -app-name }.
settings-plugins-runtime-restart = Restartovat nyní
settings-plugins-uninstall = Odinstalovat
settings-plugins-uninstall-cancel = Zrušit
settings-plugins-uninstall-confirm = Odinstalovat { $id }? Jeho soubory budou z tohoto zařízení odstraněny.
settings-plugins-install-title = Nainstalovat rozšíření
settings-plugins-install-description = Sem přetáhněte podepsaný balíček rozšíření, nebo vyberte soubor. Rozšíření může vše, co může { -app-name }, proto instalujte jen balíčky podepsané někým, komu důvěřujete. Aktivuje se okamžitě po potvrzení.
settings-plugins-install-drop_hint = Sem přetáhněte balíček rozšíření (.nshpkg)
settings-plugins-install-choose = Vybrat balíček…
settings-plugins-install-filter = Balíček rozšíření NSH (.nshpkg)
settings-plugins-install-confirm = Nainstalovat { $name }?
settings-plugins-install-confirm_detail = { $id }, verze { $version } (sestavení { $build }). Podepsáno pod kořenem { $signer }. Aktivuje se okamžitě po potvrzení.
settings-plugins-install = Nainstalovat
settings-plugins-runtime-dev_restart_hint = Pro použití změn rozšíření restartujte { -app-name } ručně.
settings-plugins-restart-blocked_update = Před restartem počkejte na dokončení aktualizace aplikace.
settings-plugins-state-uninstalling = Odstraní se po restartu
settings-plugins-state-disabling = Zakáže se po restartu
settings-plugins-state-updating = Aktualizuje se po restartu
settings-plugins-install-too_large = Vybraný soubor překračuje limit velikosti balíčku { $maxMb } MiB.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Správa zařízení je momentálně v beta verzi a ovládání přijímače, kalibrace senzorů a aktualizace firmwaru se stále dolaďují. Před flashováním, resetem nebo zrušením párování zkontrolujte stav zařízení.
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
devices-tracker-write-only-settings = Pokročilé příkazy pro tracker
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
devices-cal-accel-guide = Držte tracker nehybně v 18 různých polohách v libovolném pořadí, například na 6 stěnách a 12 hranách. Před změnou polohy počkejte na její zaznamenání.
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
devices-fw-reconcile-offline = Přijímač se stále restartuje nebo je odpojen. Chvíli počkejte a zkuste to znovu.
devices-fw-reconcile-same-build = Přijímač je online s verzí { $version }, která odpovídá předchozímu sestavení. Pokud jste přeinstalovali stejný firmware, aktualizace je již dokončena.
devices-fw-reconcile-same-build-generic = Přijímač je online se stejným sestavením firmwaru jako dříve. Pokud jste přeinstalovali stejný firmware, aktualizace je již dokončena.
devices-fw-reconcile-unconfirmed = Aktivaci se stále nepodařilo potvrdit. Zkontrolujte níže verzi firmwaru přijímače nebo to zkuste znovu.
devices-fw-reconcile-dismiss = Označit jako zkontrolované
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
devices-fw-usb-guide = Připojte zařízení přes USB. Pro UF2 zapněte režim aktualizace firmwaru (DFU) a počkejte, až se zobrazí jednotka.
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
devices-fw-usb-opendfu = Pro OpenDFU přepněte přijímač do režimu DFU. Vyberte soubor .hex pro správnou desku a odpovídající port USB.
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
devices-cal-3d-mag-legend = Zelená: pokryto · Azurová: aktuální směr a stopa · Šedá: zbývá
devices-cal-3d-gyro-legend = X: červená · Y: zelená · Z: modrá. Jakmile začnete trackerem otáčet, osa ve 3D se zarovná se směrem otáčení.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = Online: { $online } · Vybráno: { $selected }
devices-fw-select-all = Vybrat všechny online trackery
devices-fw-clear-selection = Zrušit výběr
devices-fw-reading = Načítání informací o firmwaru…
devices-fw-unavailable = Informace o firmwaru nejsou k dispozici
devices-fw-offline = Spánek / offline
devices-fw-matched-label = Nalezené shody
devices-fw-sleeping =
    { $count ->
    [one] Jeden tracker je v režimu spánku. Probuďte ho, aby ho aplikace automaticky rozpoznala pro bezdrátovou aktualizaci.
    *[other] Počet trackerů v režimu spánku: { $count }. Probuďte je, aby je aplikace automaticky rozpoznala pro bezdrátovou aktualizaci.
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
devices-fw-usb-empty = Připojte zařízení USB v režimu UF2 nebo OpenDFU.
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
devices-tab-active = { $label } · Probíhá
devices-dismiss = Zavřít
devices-row-more = Další akce pro zařízení { $name }
devices-pair-slots = Obsazené sloty pro párování: { $used } / { $max }
devices-channel-invalid-range = Zadejte celé číslo od { $min } do { $max }.
devices-channel-invalid-excluded = Přijímač vyloučil kanál { $channel }.
devices-channel-filled = Číslo kanálu { $channel } je vyplněné. Pro přepnutí potvrďte změnu kanálu.
devices-channel-clear-warning = Zrušíte pevné nastavení kanálu a obnovíte automatickou nebo výchozí volbu kanálu. Trackery se mohou na chvíli odpojit a znovu připojit.
devices-fw-select-first = Pro stažení a přiřazení firmwaru vyberte vlevo alespoň jedno zařízení.
devices-fw-clear-finished = Odebrat dokončené
devices-fw-active-title = Probíhající aktualizace firmwaru
devices-fw-group-trackers =
    { $count ->
    [one] { $count } tracker
    [few] { $count } trackery
    [many] { $count } trackeru
    *[other] { $count } trackerů
    }
devices-cal-batch-select-all = Vybrat vše
devices-cal-batch-clear = Zrušit výběr
devices-cal-batch-progress = Zařízení { $current } z { $total }
devices-cal-manual-section = Ruční korekce citlivosti
devices-cal-mag-disabled-hint = Magnetometr je vypnutý. Před kalibrací ho zapněte.
devices-cal-3d-idle = Nezahájeno · Spuštěním kalibrace začnete zaznamenávat její průběh
devices-cal-3d-recording = Zaznamenává se průběh kalibrace
devices-cal-3d-done = Dosaženo požadovaného pokrytí
devices-cal-phase-identify = Identifikace trackeru…
devices-cal-phase-wait-still = Nehýbejte trackerem…
devices-cal-phase-retrim = Opětovné doladění senzoru…
devices-cal-phase-collect = Sběr kalibračních vzorků…
devices-cal-phase-wait-pose = Umístěte tracker do polohy { $pose } z 18 a nehýbejte s ním
devices-cal-phase-capture-pose = Zaznamenává se poloha { $pose } z 18…
devices-cal-phase-pose-done = Zaznamenané polohy: { $count } z 18
devices-cal-phase-retry = Opakování kroku kalibrace…
devices-cal-phase-wait-rotation = Začněte trackerem otáčet kolem vybrané osy
devices-cal-phase-record-rotation = Záznam otáčení…
devices-cal-phase-fit = Výpočet kalibračních parametrů…
devices-cal-phase-freeze = Uzamykání kalibračního modelu…
devices-cal-phase-validate = Ověřování kalibrace…
devices-cal-phase-probation = Kontrola stability…
devices-cal-phase-apply-pending = Používají se kalibrační hodnoty…
devices-cal-phase-confirm = Potvrzování kalibrace…
devices-cal-phase-storage = Ukládání kalibrace do paměti flash…
devices-cal-phase-coverage = Měření pokrytí magnetického pole…
devices-dev-hid-paused = Pozastaveno
devices-dev-hid-clear = Vymazat seznam
devices-dev-hid-reset-filters = Obnovit výchozí filtry
devices-dev-hid-cat-pose = Poloha
devices-dev-hid-cat-info = Informace
devices-dev-hid-cat-status = Stav
devices-dev-hid-cat-registration = Registrace
devices-dev-hid-cat-command = Příkaz
devices-dev-hid-cat-commandAck = Potvrzení příkazu (ACK)
devices-dev-hid-cat-trackerEvent = Událost trackeru
devices-dev-hid-cat-firmwareInfo = Informace o firmwaru
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Konzole
devices-dev-hid-cat-other = Ostatní
devices-dev-raw-recording = Probíhá záznam dat
devices-dev-raw-copy-path = Kopírovat cestu
devices-dev-raw-slot-paired = Slot č. { $slot } · { $name }
devices-dev-vqf-unsaved = Nepoužité změny
devices-dev-vqf-discard = Zahodit změny
devices-dev-vqf-yaml-dirty-hint = Před importem nebo exportem souboru YAML použijte nebo zahoďte čekající změny.
devices-dev-vqf-legend-lines = Křivky:
devices-dev-vqf-legend-bands = Stínované oblasti:
devices-pair-full = Všech { $max } slotů je obsazeno. Zrušte párování trackeru pro uvolnění slotu.
devices-pair-identify-hint = Pro identifikaci nových trackerů zastavte párování.
devices-channel-use-current = Zobrazit hlášený kanál
devices-cal-retry = Zkusit znovu
devices-cal-mag-unconfirmed = Tracker nepotvrdil změnu magnetometru. Zkontrolujte přepínač a zkuste to znovu.
devices-fw-receiver-selected = Přijímač vybrán
devices-dev-raw-slot-offline = Slot #{ $slot } · { $name } (offline)
devices-dev-raw-disconnected = { $serial } odpojen
devices-dev-raw-manual-slot = Ruční slot
devices-dev-vqf-replace = Načtení jiného záznamu zahodí nepoužité nastavení VQF.
devices-dev-vqf-discard-load = Zahodit a načíst
devices-fw-cancel-batch = Zrušit dávku
devices-pair-target-reached = Cílový počet byl dosažen. Dokončete kliknutím na „Zastavit párování“.
devices-wifi-forget-warning = Zapomenutí tohoto Wi-Fi zařízení odebere všechny jeho senzory a smaže jejich uložená přiřazení k částem těla, orientace upevnění i názvy.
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

settings-plugins-device_action-unknown_actor = Rozšíření
settings-plugins-device_action-confirm_title = Povolit „{ $action }“?
settings-plugins-device_action-confirm_description = { $actor } chce spustit „{ $action }“ na zařízení { $target }.
settings-plugins-device_action-confirm_allow = Povolit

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
