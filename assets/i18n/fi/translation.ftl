# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Yhdistetään palvelimeen
websocket-connection_lost = Yhteys epäonnistui. Yritetään uudelleen...
websocket-connection_lost-desc = Näyttää siltä, että { -app-name }-palvelin kaatui. Tarkista lokit ja käynnistä ohjelma uudelleen.
startup-port-in-use = Jäljittimien portti on käytössä
startup-port-busy = Sulje tätä porttia käyttävä sovellus ja yritä uudelleen.
startup-slimevr-running = SlimeVR Server käyttää tätä porttia. Sen sulkeminen keskeyttää seurannan SlimeVR:ssä.
startup-close-slimevr = Sulje SlimeVR Server ja yritä uudelleen
startup-closing-slimevr = Suljetaan SlimeVR Server…
startup-close-slimevr-failed = SlimeVR Serverin sulkeminen epäonnistui. Sulje ohjelma itse ja yritä uudelleen.
websocket-timedout = Palvelimeen ei voitu yhdistää
websocket-timedout-desc = Näyttää siltä, että { -app-name }-palvelin kaatui tai aikakatkaistiin. Tarkista lokit ja käynnistä ohjelma uudelleen.
websocket-report-question = Auta meitä korjaamaan tämä lähettämällä virheraportti.
websocket-report-send = Lähetä raportti
websocket-report-sent = Raportti lähetetty. Kiitos!
websocket-error-close = Poistu { -app-name }:stä
websocket-error-logs = Avaa lokikansio

## Update notification
version_update-title = Uusi versio saatavilla: { $version }
version_update-description = Valitsemalla "{ version_update-update }" lataa { -app-name }-asennusohjelman.
version_update-update = Päivitys
version_update-close = Sulje

## Tips
tips-find_tracker = Epävarma, mikä jäljitin on mikä? Ravista jäljitintä ja se korostaa vastaavan kohdan.
tips-do_not_move_heels = Varmista, että kantapääsi ei liiku tallennuksen aikana!
tips-file_select = Vedä ja pudota käytettäviä tiedostoja tai <u>selaa</u>.
tips-failed_webgl = WebGL:n alustaminen epäonnistui.

## Units
unit-meter = Metri
unit-foot = Jalka
unit-inch = Tuuma
unit-cm = cm

## Dropdown
dropdown_select-all = Valitse kaikki
dropdown_unselect-all = Poista kaikki valinnat

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Näytä salasana
input-password-hide = Piilota salasana

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Tyhjennä tiedosto
file_input-clear_folder = Tyhjennä kansio

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Avaa dokumentaatio
titlebar-search = Hae
titlebar-settings = Avaa asetukset
titlebar-update = Lataa päivitys
titlebar-minimize = Pienennä
titlebar-maximize = Suurenna
titlebar-close = Sulje
titlebar-profiles = Profiilit
titlebar-profiles-tooltip = Vaihda asetus- ja käyttäjäprofiileja
titlebar-profiles-settings = Asetukset
titlebar-profiles-user = Käyttäjä
titlebar-profiles-manage = Hallitse profiileja

## Body parts
body_part-NONE = Ei määritetty
body_part-HEAD = Pää
body_part-NECK = Kaula
body_part-RIGHT_SHOULDER = Oikea olkapää
body_part-RIGHT_UPPER_ARM = Oikea olkavarsi
body_part-RIGHT_LOWER_ARM = Oikea kyynärvarsi
body_part-RIGHT_HAND = Oikea käsi
body_part-RIGHT_UPPER_LEG = Oikea reisi
body_part-RIGHT_LOWER_LEG = Oikea nilkka
body_part-RIGHT_FOOT = Oikea jalkaterä
body_part-UPPER_CHEST = Ylärinta
body_part-LOWER_CHEST = Alarinta
body_part-UPPER_WAIST = Ylävyötärö
body_part-LOWER_WAIST = Alavyötärö
body_part-HIP = Lonkka
body_part-LEFT_SHOULDER = Vasen olkapää
body_part-LEFT_UPPER_ARM = Vasen olkavarsi
body_part-LEFT_LOWER_ARM = Vasen kyynärvarsi
body_part-LEFT_HAND = Vasen käsi
body_part-LEFT_UPPER_LEG = Vasen reisi
body_part-LEFT_LOWER_LEG = Vasen nilkka
body_part-LEFT_FOOT = Vasen jalkaterä
body_part-LEFT_THUMB_METACARPAL = Vasemman peukalon kämmenluu
body_part-LEFT_THUMB_PROXIMAL = Vasemman peukalon tyvijäsen
body_part-LEFT_THUMB_DISTAL = Vasemman peukalon kärkijäsen
body_part-LEFT_INDEX_PROXIMAL = Vasemman etusormen tyvijäsen
body_part-LEFT_INDEX_INTERMEDIATE = Vasemman etusormen keskijäsen
body_part-LEFT_INDEX_DISTAL = Vasemman etusormen kärkijäsen
body_part-LEFT_MIDDLE_PROXIMAL = Vasemman keskisormen tyvijäsen
body_part-LEFT_MIDDLE_INTERMEDIATE = Vasemman keskisormen keskijäsen
body_part-LEFT_MIDDLE_DISTAL = Vasemman keskisormen kärkijäsen
body_part-LEFT_RING_PROXIMAL = Vasemman nimettömän tyvijäsen
body_part-LEFT_RING_INTERMEDIATE = Vasemman nimettömän keskijäsen
body_part-LEFT_RING_DISTAL = Vasemman nimettömän kärkijäsen
body_part-LEFT_LITTLE_PROXIMAL = Vasemman pikkurillin tyvijäsen
body_part-LEFT_LITTLE_INTERMEDIATE = Vasemman pikkurillin keskijäsen
body_part-LEFT_LITTLE_DISTAL = Vasemman pikkurillin kärkijäsen
body_part-RIGHT_THUMB_METACARPAL = Oikean peukalon kämmenluu
body_part-RIGHT_THUMB_PROXIMAL = Oikean peukalon tyvijäsen
body_part-RIGHT_THUMB_DISTAL = Oikean peukalon kärkijäsen
body_part-RIGHT_INDEX_PROXIMAL = Oikean etusormen tyvijäsen
body_part-RIGHT_INDEX_INTERMEDIATE = Oikean etusormen keskijäsen
body_part-RIGHT_INDEX_DISTAL = Oikean etusormen kärkijäsen
body_part-RIGHT_MIDDLE_PROXIMAL = Oikean keskisormen tyvijäsen
body_part-RIGHT_MIDDLE_INTERMEDIATE = Oikean keskisormen keskijäsen
body_part-RIGHT_MIDDLE_DISTAL = Oikean keskisormen kärkijäsen
body_part-RIGHT_RING_PROXIMAL = Oikean nimettömän tyvijäsen
body_part-RIGHT_RING_INTERMEDIATE = Oikean nimettömän keskijäsen
body_part-RIGHT_RING_DISTAL = Oikean nimettömän kärkijäsen
body_part-RIGHT_LITTLE_PROXIMAL = Oikean pikkurillin tyvijäsen
body_part-RIGHT_LITTLE_INTERMEDIATE = Oikean pikkurillin keskijäsen
body_part-RIGHT_LITTLE_DISTAL = Oikean pikkurillin kärkijäsen
body_part-LEFT_BIG_TOE = Vasen isovarvas
body_part-LEFT_INDEX_TOE = Vasen etuvarvas
body_part-LEFT_MIDDLE_TOE = Vasen keskivarvas
body_part-LEFT_RING_TOE = Vasen nimetön varvas
body_part-LEFT_LITTLE_TOE = Vasen pikkuvarvas
body_part-RIGHT_TOES = Oikeat varpaat
body_part-RIGHT_BIG_TOE = Oikea isovarvas
body_part-RIGHT_INDEX_TOE = Oikea etuvarvas
body_part-RIGHT_MIDDLE_TOE = Oikea keskivarvas
body_part-RIGHT_RING_TOE = Oikea nimetön varvas
body_part-RIGHT_LITTLE_TOE = Oikea pikkuvarvas

## Proportions
skeleton_bone-NONE = Ei mikään
skeleton_bone-NECK = Kaulan pituus
skeleton_bone-NECK-desc = Tämä on etäisyys pääsi keskiosasta kaulasi tyveen.
    Säätääksesi sitä liikuta päätäsi ylös ja alas ikään kuin nyökkäisit tai kallista päätäsi
    vasemmalle ja oikealle ja muuta arvoa, kunnes muiden jäljittimien liike on olematonta.
skeleton_bone-torso_group = Ylävartalon pituus
skeleton_bone-torso_group-desc = Tämä on etäisyys kaulasi tyvestä lonkkaasi.
    Säätääksesi sitä muuta arvoa seisoessasi suorassa, kunnes virtuaalinen lonkkasi on
    samassa linjassa oikean lonkkasi kanssa.
skeleton_bone-UPPER_CHEST = Ylärinnan pituus
skeleton_bone-UPPER_CHEST-desc = Tämä on etäisyys kaulasi tyvestä rintasi keskiosaan.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-torso_group }" oikein ja muuta sitten arvoa eri asennoissa
    (istuen, kumartuen, maaten jne.), kunnes virtuaalinen selkärankasi vastaa oikeaa selkärankaasi.
skeleton_bone-LOWER_CHEST = Alarinnan pituus
skeleton_bone-LOWER_CHEST-desc = Tämä on etäisyys rintasi keskiosasta selkärankasi keskiosaan.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-torso_group }" oikein ja muuta sitten arvoa eri asennoissa
    (istuen, kumartuen, maaten jne.), kunnes virtuaalinen selkärankasi vastaa oikeaa selkärankaasi.
skeleton_bone-UPPER_WAIST = Ylävyötärön pituus
skeleton_bone-UPPER_WAIST-desc = Tämä on etäisyys selkärankasi keskiosasta hieman napasi yläpuolelle.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-torso_group }" oikein ja muuta sitten arvoa eri asennoissa
    (istuen, kumartuen, maaten jne.), kunnes virtuaalinen selkärankasi vastaa oikeaa selkärankaasi.
skeleton_bone-LOWER_WAIST = Alavyötärön pituus
skeleton_bone-LOWER_WAIST-desc = Tämä on etäisyys hieman napasi yläpuolelta hieman sen alapuolelle.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-torso_group }" oikein ja muuta sitten arvoa eri asennoissa
    (istuen, kumartuen, maaten jne.), kunnes virtuaalinen selkärankasi vastaa oikeaa selkärankaasi.
skeleton_bone-HIP = Lonkan pituus
skeleton_bone-HIP-desc = Tämä on etäisyys hieman napasi alapuolelta lonkkaasi.
    Säätääksesi sitä aseta ensin "{ skeleton_bone-torso_group }" oikein ja muuta sitten arvoa eri asennoissa
    (istuen, kumartuen, maaten jne.), kunnes virtuaalinen selkärankasi vastaa oikeaa selkärankaasi.
skeleton_bone-HIPS_WIDTH = Lonkan leveys
skeleton_bone-HIPS_WIDTH-desc = Tämä on jalkojesi yläpäiden välinen etäisyys.
    Säätääksesi sitä suorita täysinollaus jalat suorina ja muuta arvoa, kunnes
    virtuaaliset jalkasi ovat vaakasuunnassa samassa linjassa oikeiden jalkojesi kanssa.
skeleton_bone-leg_group = Jalan pituus
skeleton_bone-leg_group-desc = Tämä on etäisyys lonkastasi jalkateriisi.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-torso_group }" oikein ja muuta sitten arvoa,
    kunnes virtuaaliset jalkateräsi ovat samalla tasolla oikeiden jalkateriesi kanssa.
skeleton_bone-UPPER_LEG = Yläjalan pituus
skeleton_bone-UPPER_LEG-desc = Tämä on etäisyys lonkastasi polviisi.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-leg_group }" oikein ja muuta sitten arvoa,
    kunnes virtuaaliset polvesi ovat samalla tasolla oikeiden polviesi kanssa.
skeleton_bone-LOWER_LEG = Säären pituus
skeleton_bone-LOWER_LEG-desc = Tämä on etäisyys polvistasi nilkkoihisi.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-leg_group }" oikein ja muuta sitten arvoa,
    kunnes virtuaaliset polvesi ovat samalla tasolla oikeiden polviesi kanssa.
skeleton_bone-FOOT_DISTANCE = Nilkan korkeus
skeleton_bone-FOOT_DISTANCE-desc = Pystysuuntainen etäisyys nilkan nivelpisteestä lattiaan.
skeleton_bone-FOOT_LENGTH = Jalkaterän pituus
skeleton_bone-FOOT_LENGTH-desc = Tämä on etäisyys nilkoistasi varpaisiisi.
    Säätääksesi sitä nouse varpaillesi ja muuta arvoa, kunnes virtuaaliset jalkateräsi pysyvät paikoillaan.
skeleton_bone-FOOT_SHIFT = Jalkaterän säätö
skeleton_bone-FOOT_SHIFT-desc = Tämä arvo on vaakasuora etäisyys polvestasi nilkkaasi.
    Se siirtää jalkateriesi ankkuripistettä eri luurankomallien huomioimiseksi.
    Säätääksesi sitä kallista jalkaterää alaspäin pelinsisäisen kalibroinnin jälkeen. Jos jalkasi laskeutuu alaspäin,
    suurenna arvoa; jos jalkasi nousee ylöspäin, pienennä arvoa. Muista kalibroida uudelleen muuttamisen jälkeen.
skeleton_bone-SHOULDERS_DISTANCE = Olkapäiden etäisyys
skeleton_bone-SHOULDERS_DISTANCE-desc = Tämä on pystysuora etäisyys kaulasi tyvestä olkapäihisi.
    Säätääksesi sitä aseta "{ skeleton_bone-UPPER_ARM }" arvoon 0 ja muuta arvoa, kunnes virtuaaliset kyynärpääjäljittimesi
    ovat pystysuunnassa samassa linjassa oikeiden olkapäidesi kanssa.
skeleton_bone-SHOULDERS_WIDTH = Olkapäiden leveys
skeleton_bone-SHOULDERS_WIDTH-desc = Tämä on vaakasuora etäisyys olkapäidesi välillä.
    Säätääksesi sitä aseta "{ skeleton_bone-UPPER_ARM }" arvoon 0 ja muuta arvoa, kunnes virtuaaliset kyynärpääjäljittimesi
    ovat vaakasuunnassa samassa linjassa oikeiden olkapäidesi kanssa.
skeleton_bone-arm_group = Käsivarren pituus
skeleton_bone-arm_group-desc = Tämä on etäisyys olkapäistäsi ranteisiisi.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-SHOULDERS_DISTANCE }" oikein, aseta "{ skeleton_bone-HAND }"
    arvoon 0 ja muuta sitten arvoa, kunnes käsijäljittimesi ovat samassa linjassa ranteidesi kanssa.
skeleton_bone-UPPER_ARM = Olkavarren pituus
skeleton_bone-UPPER_ARM-desc = Tämä on etäisyys olkapäistäsi kyynärpäihisi.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-arm_group }" oikein ja muuta sitten arvoa, kunnes
    kyynärpääjäljittimesi ovat samassa linjassa oikeiden kyynärpäidesi kanssa.
skeleton_bone-LOWER_ARM = Kyynärvarren pituus
skeleton_bone-LOWER_ARM-desc = Tämä on etäisyys kyynärpäistäsi ranteisiisi.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-arm_group }" oikein ja muuta sitten arvoa, kunnes
    kyynärpääjäljittimesi ovat samassa linjassa oikeiden kyynärpäidesi kanssa.
skeleton_bone-HAND = Käden pituus
skeleton_bone-HAND-desc = Tämä on etäisyys ranteistasi rystysiisi.
    Säätääksesi sitä säädä ensin "{ skeleton_bone-arm_group }" oikein ja muuta sitten arvoa, kunnes
    käsijäljittimesi ovat pystysuunnassa samassa linjassa rystystesi kanssa.

## Tracker reset buttons
reset-reset_all = Nollaa kaikki mittasuhteet
reset-reset_all_warning-reset = Nollaa mittasuhteet
reset-reset_all_warning-cancel = Peruuta
reset-full = Täysinollaus
reset-mounting = Nollaa Asennus
reset-mounting-feet = Jalkojen kalibrointi
reset-mounting-toes = Varpaiden kalibrointi
reset-mounting-fingers = Sormien kalibrointi
reset-yaw = Nollaa Kallistuma
reset-error-mounting-need_full_reset = Täysinollaus tarvitaan ennen asennuskalibrointia
reset-error-yaw-need_full_reset = Täysinollaus tarvitaan ennen kallistumanollausta
reset-error-need_positional_head = Askeltava kalibrointi vaatii VR-lasit tai paikkatietoa tukevan jäljittimen
reset-error-no_trackers = Ei jäljittimiä saatavilla
reset-error-no_feet_tracker = Jalkajäljitintä ei ole määritetty tai saatavilla

## Navigation bar
navbar-home = Aloitus
navbar-devices = Devices
navbar-body_proportions = Kehon Mittasuhteet
navbar-trackers_assign = Jäljittimien Määritys
navbar-mounting = Asennuksen Kalibrointi
navbar-onboarding = Asennustoiminto
navbar-recordings = Tallenteet
navbar-settings = Asetukset
navbar-connect_trackers = Yhdistä jäljittimet

## Biovision hierarchy recording
bvh-start_recording = Tallenna BVH
bvh-stop_recording = Tallenna BVH-nauhoite
bvh-recording = Tallennetaan...
bvh-open_error = BVH-tiedostoa ei voi avata. Tarkista tiedostopolku ja kirjoitusoikeudet.
bvh-save_title = Tallenna BVH-nauhoite

## Motion recording and playback
motion-title = Liiketallenteet
motion-record = Aloita tallennus
motion-open = Avaa tallenne
motion-recent = Viimeisimmät tallenteet
motion-forget = Poista { $name } viimeisimpien tallenteiden luettelosta
motion-open-folder = Avaa tallenteen sisältävä kansio
motion-folder-error = Kansiota ei voitu avata.
motion-open-error = Tiedostoa { $name } ei voitu avata.
motion-record-description = Tallenna jäljittimien tiedot, asetusmuutokset ja kalibroinnit.
motion-open-description = Toista .dangofbt_rec-tiedosto ja tarkastele yksittäisiä toimintoja.
motion-starting = Käynnistetään tallennusta…
motion-recording = Tallennetaan · { $time }
motion-saving = Tallennetaan tiedostoa…
motion-saved = Tallenne tallennettu · { $time }
motion-error = Tallennus epäonnistui · { $time }
motion-background = Tallennus jatkuu muillakin sivuilla. Voit lopettaa tallennuksen ja tallentaa tiedoston yläpalkista.
motion-stop = Lopeta ja tallenna
motion-hide = Palaa jäljitykseen
motion-review = Katso tallenne
motion-info = Jäljittimiä: { $count } · { $build } · { $platform }
motion-back = Sulje tallenne
motion-incomplete = Tallennus keskeytyi. Vain palautettu osa on käytettävissä.
motion-offline = Toisto ilman verkkoyhteyttä
motion-comparison = Tallenne on tehty toisella versiolla tai alustalla. Liikkeitä vertaillessa saatat huomata pieniä eroja.
motion-timeline = Toistokohta
motion-prev = Edellinen kuva
motion-next = Seuraava kuva
motion-play = Toista
motion-pause = Keskeytä
motion-rewind = { $seconds } s taaksepäin
motion-forward = { $seconds } s eteenpäin
motion-speed = Nopeus
motion-events = Tapahtumat
motion-inspect = Tarkastele
motion-excerpt = Leike
motion-no-events = Tässä tallenteessa ei ole tapahtumia.
motion-in = Merkitse alku
motion-out = Merkitse loppu
motion-export = Tallenna leike nimellä…
motion-exported = Leike tallennettu.

## Tracking pause
tracking-unpaused = Keskeytä jäljitys
tracking-paused = Jatka jäljitystä

## Widget: Developer settings
widget-developer_mode = Kehittäjätila
widget-developer_mode-high_contrast = Suuri kontrasti
widget-developer_mode-precise_rotation = Tarkka kierto
widget-developer_mode-fast_data_feed = Nopea tietosyöte
widget-developer_mode-raw_slime_rotation = Käsittelemätön kierto

## Widget: IMU Visualizer
widget-imu_visualizer = Kierto
widget-imu_visualizer-preview = Esikatselu
widget-imu_visualizer-hide = Piilota
widget-imu_visualizer-rotation_raw = Käsittelemätön
widget-imu_visualizer-rotation_preview = Esikatselu
widget-imu_visualizer-acceleration = Kiihtyvyys
widget-imu_visualizer-position = Sijainti
widget-imu_visualizer-continuous_calibration = Jatkuva kalibrointi

## Tracker status
tracker-status-none = Ei tilaa
tracker-status-busy = Varattu
tracker-status-error = Virhe
tracker-status-disconnected = Katkaistu
tracker-status-occluded = Peittynyt
tracker-status-ok = OK
tracker-status-timed_out = Aikakatkaistiin
tracker-status-sleeping = Lepotilassa

## Tracker status columns
tracker-table-column-name = Nimi
tracker-table-column-type = Tyyppi
tracker-table-column-battery = Akkuvirta
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Lämpötila °C
tracker-table-column-linear-acceleration = Kiihtyvyys X/Y/Z
tracker-table-column-rotation = Kierto X/Y/Z
tracker-table-column-position = Sijainti X/Y/Z
tracker-table-column-continuous_calibration = Jatkuva kalibrointi
tracker-table-column-url = URL
tracker-table-column-pairing_id = Pariliitoksen tunnus

## Tracker rotation
tracker-rotation-front = Etu
tracker-rotation-front_left = Etu-vasen
tracker-rotation-front_right = Etu-oikea
tracker-rotation-left = Vasen
tracker-rotation-right = Oikea
tracker-rotation-back = Taka
tracker-rotation-back_left = Taka-vasen
tracker-rotation-back_right = Taka-oikea
tracker-rotation-custom = Mukautettu
tracker-rotation-mounting_reset = (käyttäen asennusnollauksen suuntaa)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Valmistaja
tracker-infos-display_name = Näyttönimi
tracker-infos-custom_name = Mukautettu Nimi
tracker-infos-url = Jäljittimen URL
tracker-infos-hardware_identifier = Laitteiston ID
tracker-infos-mac_address = MAC-osoite
tracker-infos-imu = IMU-Sensor
tracker-infos-board_type = Päälevy
tracker-infos-network_version = Protokollan versio
tracker-infos-pairing_id = Pariliitoksen tunnus
tracker-infos-magnetometer = Magnetometri
tracker-infos-magnetometer-status-v1 =
    { $status ->
    *[NOT_SUPPORTED] Ei tuettu
    [DISABLED] Pois käytöstä
    [ENABLED] Käytössä
    }
tracker-infos-packet_loss = Pakettihäviö
tracker-infos-packets_lost = Kadonneet paketit
tracker-infos-packets_received = Vastaanotetut paketit

## Tracker settings
tracker-settings-back = Palaa jäljittimien luetteloon
tracker-settings-title = Jäljittimien asetukset
tracker-settings-assignment_section = Määritys
tracker-settings-assignment_section-description = Mihin kehon osaan jäljitin on määritetty.
tracker-settings-mounting_section = Asennusasento
tracker-settings-mounting_section-description = Mihin jäljitin on asennettu?
tracker-settings-mounting_section-edit = Muokkaa asennusta
tracker-settings-use_mag = Salli magnetometri tässä jäljittimessä

# Multiline!
tracker-settings-use_mag-description = Tulisiko tämän jäljittimen käyttää magnetometriään ajautumisen vähentämiseen, kun magnetometrin käyttö on sallittu? <b>Älä sammuta jäljitintä tätä vaihtaessasi!</b>

    Sinun on ensin sallittava magnetometrin käyttö, <magSetting>napsauta tästä siirtyäksesi asetukseen</magSetting>.
tracker-settings-use_mag-label = Salli magnetometri

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Luun siirtymä
tracker-settings-bone_offset_section-description = Luun siirtymä tästä jäljittimestä metreinä.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Jäljittimen nimi
tracker-settings-name_section-description = Anna sille söpö lempinimi :)
tracker-settings-name_section-placeholder = NightyBeast vasen jalka
tracker-settings-name_section-label = Jäljittimen nimi
tracker-settings-name_section-save_error = Jäljittimen nimeä ei voitu tallentaa.
tracker-settings-forget = Unohda jäljitin
tracker-settings-forget-description = Katkaisee jäljittimen yhteyden ja poistaa sen { -app-name }:stä sekä sen tallennetut asetukset (kehon osa, asennus, nimi). Jos jäljitin on edelleen päällä, se näkyy etusivulla uusien jäljittimien alla, jotta voit lisätä sen takaisin.
tracker-settings-forget-label = Unohda jäljitin
tracker-settings-forget-modal-title = Unohdetaanko tämä jäljitin?
tracker-settings-forget-modal-cancel = Peruuta
tracker-settings-forget-modal-confirm = Unohda jäljitin
tracker-settings-imu_graphs-title = Reaaliaikaiset jäljittimen tiedot
tracker-settings-imu_graphs-raw_accel = Raaka kiihtyvyys
tracker-settings-imu_graphs-linear_accel = Lineaarinen kiihtyvyys
tracker-settings-imu_graphs-raw_rotation = Raaka kierto
tracker-settings-imu_graphs-rotation = Kierto
tracker-settings-imu_graphs-live-pause = Keskeytä reaaliaikainen syöte
tracker-settings-imu_graphs-live-resume = Jatka reaaliaikaista syötettä
tracker-settings-update-unavailable-v2 = Julkaisuja ei löytynyt
tracker-settings-update-incompatible = Ei voida päivittää. Yhteensopimaton piirilevy tai laiteohjelmistoversio
tracker-settings-update-low-battery = Ei voida päivittää. Akun varaus alle 50 %
tracker-settings-update-up_to_date = Ajan tasalla
tracker-settings-update-blocked = Päivitys ei ole saatavilla; muita julkaisuja ei ole saatavilla.
tracker-settings-update = Päivitä nyt
tracker-settings-update-title = Laiteohjelmistoversio
tracker-settings-current-version = Nykyinen
tracker-settings-latest-version = Uusin
tracker-settings-build-date = Koontipäivä
tracker-settings-bootloader = Käynnistyslatain
device-firmware-target = Kohdelevy
device-firmware-size = Laiteohjelmiston koko
device-firmware-ota = OTA-protokolla
device-firmware-flash-base = Flash-muistin perusosoite
device-firmware-refresh = Päivitä laiteohjelmiston tiedot
device-firmware-pending = Päivitetään…
device-firmware-success = Tiedot päivitetty
device-firmware-failed = Tietojen päivitys epäonnistui

## Dongle settings
dongle-infos-model = Malli
dongle-infos-hardware_revision = Laitteston Tarkistus
dongle-status-connected = Yhdistetty
dongle-status-disconnected = Katkaistu
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Palaa jäljittimien luetteloon
dongle-settings-title = Vastaanottimen asetukset
dongle-settings-name_section = Vastaanottimen nimi
dongle-settings-name_section-description = Anna sille söpö lempinimi :3
dongle-settings-name_section-placeholder = Futuran USB-härpäke
dongle-settings-update = Päivitä nyt
dongle-settings-update-title = Laiteohjelmistoversio
dongle-settings-paired_trackers = Paritetut jäljittimet
dongle-settings-paired_trackers-empty = Tähän vastaanottimeen ei ole vielä paritettu jäljittimiä.
dongle-settings-pair = Parita jäljitin
dongle-settings-forget_tracker = Unohda
dongle-settings-forget_tracker_aria = Unohda { $name }
dongle-settings-telemetry-title = Reaaliaikainen telemetria
dongle-settings-telemetry-select_trackers = Valitse jäljittimet
dongle-settings-telemetry-select_trackers-summary = { $count } / { $total } jäljitintä
dongle-settings-telemetry-show_min_max = Min/Max
dongle-settings-telemetry-chart_rssi = Signaalin voimakkuus (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Pakettihäviö · %
dongle-settings-telemetry-chart_gaps = Häviökatkotapahtumat · TPS-suhteelliset pakettikatkot
dongle-settings-telemetry-footnote = Pakettihävikkijaksot merkitsevät kohdat, joissa pakettipäivitykset viivästyivät suhteessa jäljittimen TPS-nopeuteen. Tummemmat ja leveämmät merkinnät osoittavat pidempiä katkoksia.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Keskeytä reaaliaikainen syöte
dongle-settings-telemetry-live-resume = Jatka reaaliaikaista syötettä

## Tracker part card info
tracker-part_card-unassigned = Ei määritetty

## Body assignment menu
body_assignment_menu = Missä haluat tämän jäljittimen olevan?
body_assignment_menu-description = Valitse sijainti, johon haluat määrittää tämän jäljittimen. Vaihtoehtoisesti voit valita, haluatko hallita kaikkia jäljittimiä kerralla yhden sijaan.
body_assignment_menu-manage_trackers = Hallitse kaikkia jäljittimiä

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Varoitus:</b> Kaulan jäljitin voi olla tappava jos säädetty liian tiukasti,
    hihna voi katkaista verenkierron päähän!
tracker_selection_menu-neck_warning-done = Ymmärrän riskit
tracker_selection_menu-neck_warning-cancel = Peruuta

## Mounting menu
mounting_selection_menu = Missä haluat tämän jäljittimen olevan?
mounting_selection_menu-close = Sulje

## Sidebar settings
settings-advanced_section = Lisäasetukset
settings-sidebar-profiles = Profiilit
settings-profiles-settings = Asetusprofiilit
settings-profiles-settings-description = Kokoonpanosi: jäljittimet, ulostulot, nollaukset, pikanäppäimet ja kaikki muut asetukset. Vaihtaminen ottaa ne käyttöön heti.
settings-profiles-user = Käyttäjäprofiilit
settings-profiles-user-description = Jäljittimiä käyttävä henkilö: pituus ja kehon mittasuhteet.
settings-profiles-new_settings = Uusi profiili
settings-profiles-new_user = Uusi profiili
settings-profiles-default_name = Profiili { $n }
settings-profiles-start_from = Aloita pohjalta
settings-profiles-start_from-defaults = Oletusasetukset
settings-profiles-start_from-copy = Kopio profiilista { $name }
settings-profiles-name = Profiilin nimi
settings-profiles-create = Luo
settings-profiles-save = Tallenna
settings-profiles-cancel = Peruuta
settings-profiles-rename = Nimeä uudelleen
settings-profiles-duplicate = Monista
settings-profiles-delete = Poista
settings-profiles-delete-active = Valitse toinen profiili poistaaksesi tämän
settings-profiles-delete_action = Poista
settings-profiles-delete_confirm = Poistetaanko "{ $name }"? Tätä toimintoa ei voi perua.
settings-profiles-copy_name = { $name } kopio
settings-profiles-error-invalid_kind = Profiilin tyyppi puuttuu.
settings-profiles-error-invalid_name = Nimi saa sisältää vain kirjaimia, numeroita, välilyöntejä sekä merkkejä - ja _, enintään 64 merkkiä.
settings-profiles-error-already_exists = Tämänniminen profiili on jo olemassa.
settings-profiles-error-not_found = Tätä profiilia ei ole enää olemassa.
settings-profiles-error-is_active = Valittua profiilia ei voi poistaa. Valitse ensin toinen profiili.
settings-sidebar-search = Hae asetuksia ja sivuja
settings-sidebar-search-empty = Haku ei tuottanut tuloksia
settings-sidebar-search-hint = Kirjoita hakeaksesi kaikista asetuksista ja sivuista
settings-sidebar-search-navigate = Siirry
settings-sidebar-search-open = Avaa
settings-sidebar-search-close = Sulje
settings-search-section-page = Sivu
settings-search-manual_proportions = Manuaaliset mittasuhteet
settings-sidebar-general = Yleistä
settings-sidebar-outputs = Ulostulot
settings-sidebar-routing = Luiden reititys
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Nollaukset
settings-sidebar-continuous_calibration = Jatkuva kalibrointi
settings-sidebar-tracking = Jäljitys
settings-sidebar-trackers = Jäljittimet
settings-sidebar-interface = Käyttöliittymä
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap ja VMC
settings-sidebar-utils = Lisäohjelmat
settings-sidebar-serial = Sarjakonsoli
settings-sidebar-logs = Lokit
settings-sidebar-appearance = Ulkonäkö
settings-sidebar-home = Aloitusnäyttö
settings-sidebar-checklist = Jäljityksen tarkistuslista
settings-sidebar-behavior = Toiminta
settings-sidebar-firmware-tool = DIY-laiteohjelmistotyökalu
settings-sidebar-vrc_warnings = VRChat-asetusvaroitukset
settings-sidebar-advanced = Lisäasetukset

## Bone routing settings
settings-routing = Luiden reititys
settings-routing-description = Valitse, mitä kukin ulostulo lähettää.
    SteamVR/Monado, VRChat OSC ja VMC voivat kukin saada eri valikoiman kehon osia.
settings-routing-mode = Reititystila
settings-routing-automatic-label = Automaattinen reititys
settings-routing-automatic-description = Lähettää kunkin luun parhaaseen ulostuloon, jotta mitään ei lähetetä kahteen kertaan. Poista käytöstä valitaksesi kunkin luun ulostulot itse.
settings-routing-bone = Luu
settings-routing-cell-required = Pakollinen tälle ulostulolle
settings-routing-cell-unavailable = Ulostulo ei ole käytettävissä tällä alustalla
settings-routing-cell-duplicate = Luu on reititetty useaan ulostuloon, mikä voi aiheuttaa päällekkäisiä jäljittimiä sovelluksissa
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] on
    *[other] ovat
    } reititetty useaan ulostuloon ({ $outputs }), mikä voi aiheuttaa päällekkäisiä jäljittimiä sovelluksissa.
settings-routing-outputs = Ulostulot
settings-routing-bones = Luut
settings-routing-bones-description = Poista automaattinen reititys käytöstä valitaksesi kullekin ulostulolle lähetettävät luut itse.
settings-routing-legend-sent = Lähetetään
settings-routing-legend-not_sent = Tuettu, ei lähetetä
settings-routing-legend-unsupported = Ei tuettu
settings-routing-legend-editable = Vaihdettavissa
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $routed } / { $accepts } luuta reititetty
settings-routing-output-badge-sending = Lähettää
settings-routing-output-sending-description = Yhdistetty ja vastaanottaa luutietoja.
settings-routing-output-badge-stopped = Ei käynnissä
settings-routing-output-stopped-description = SteamVR- tai Monado-ajuri ei ole yhdistetty.
settings-routing-output-badge-idle = Toimeton
settings-routing-output-idle-description = Käytössä, mutta etäkohdetta ei ole löytynyt.
settings-routing-output-badge-off = Pois
settings-routing-output-off-description = Poistettu käytöstä omissa asetuksissaan.
settings-routing-output-badge-empty = Ei reititettyjä luita
settings-routing-output-empty-description = Käytössä, mutta yhtään luuta ei ole reititetty siihen.
settings-routing-output-badge-unavailable = Ei saatavilla
settings-routing-output-unavailable-description = Ulostulo ei ole käytettävissä tällä alustalla.
settings-routing-group-spine = Selkäranka ja keskivartalo
settings-routing-group-legs = Jalat
settings-routing-group-arms = Käsivarret
settings-routing-group-fingers = Sormet
settings-routing-row-left_fingers = Vasemman käden sormet
settings-routing-row-right_fingers = Oikean käden sormet
settings-routing-group-toes = Varpaat
settings-routing-row-left_toes = Vasemman jalan varpaat
settings-routing-row-right_toes = Oikean jalan varpaat
settings-routing-hands-warning = Kun yhteensopiva ohjain on yhdistetty, { -app-name } välittää seurattavien sorminivelten tiedot. Jos ohjainta ei ole, sen tilalla käytetään virtuaalista kättä.
settings-routing-hands-question = Reititetäänkö tämä käsi SteamVR:ään?
settings-routing-hands-warning-cancel = Peruuta
settings-routing-hands-warning-done = Reititä kädet
settings-routing-skeletal_hands = Reititä käsi SteamVR:ään sormien seurantaa varten. Yhteensopivan ohjaimen toiminnot säilyvät, ja ohjain välittää tiedot nivelistä, joita ei seurata.
settings-routing-legs-foot_merge_note = Virtuaalisissa seurainlähdöissä nilkka- (sääri-) ja jalkateräseuraimet yhdistetään yhdeksi jalkaseuraimeksi jalkaa kohden, joten virtuaalisia seuraimia voi lähteä vähemmän kuin sinulla on puettuna. VMC lähettää säären ja jalkaterän luut edelleen erikseen.
settings-routing-virtual_hand_suppressed-note = Sormien seuranta jatkuu ohjainseurannan varatilassa. Ilman ohjainta virtuaalikäsi tarvitsee IMU-anturin ranteeseen ja sormianturin samaan käteen.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Sekä SteamVR:n että Monadon käyttämän SlimeVR-ajurin asetukset.
settings-driver-output_group = Ulostulo
settings-driver-data_group = Lähetettävät tiedot
settings-driver-enable = Käytä
settings-driver-enable-description = Lähetä jäljittimiä SteamVR:ään tai Monadoon ja vastaanota niitä sieltä SlimeVR-ajurin kautta. Jos tämä on pois päältä, ne eivät voi yhdistää { -app-name }-sovellukseen lainkaan.
settings-driver-status-title = Tila
settings-driver-status-connection = Ajuriyhteys
settings-driver-status-badge-connected = Yhdistetty
settings-driver-status-badge-waiting = Odottaa
settings-driver-status-badge-disabled = Pois
settings-driver-status-badge-unavailable = Ei saatavilla
settings-driver-status-badge-not_sending = Ei lähetä
settings-driver-status-connection-connected = Ajuri on yhdistetty ja vastaanottaa jäljittimiäsi.
settings-driver-status-connection-input_only = Virtuaalisten seurainten lähtö on pois päältä; lasien ja ohjainten syöte pysyy aktiivisena.
settings-driver-status-connection-no_trackers = Ajuri on yhdistetty, mutta virtuaalisia seuraimia ei lähetetä.
settings-driver-status-connection-waiting = Odotetaan SteamVR:n tai Monadon yhdistävän SlimeVR-ajurin kautta.
settings-driver-status-connection-disabled = Pois päältä, joten mikään ei voi yhdistää.
settings-driver-status-connection-unavailable = Tätä ulostuloa ei ole tällä alustalla.
settings-driver-status-trackers = Virtuaaliset seuraimet
settings-driver-status-trackers-count =
    { $count ->
    [one] 1 virtuaalinen seurain
    *[other] { $count } virtuaalista seurainta
    }
settings-driver-status-trackers-off = Seurainten lähetys SteamVR:ään on pois päältä. Lasien ja ohjainten syöte pysyy aktiivisena.
settings-driver-status-trackers-empty-auto = Automaattisesti lähetettäviä virtuaalisia seuraimia ei ole juuri nyt. Tarkista seurainten määritykset ja «Luiden reititys».
settings-driver-status-trackers-empty-manual = Virtuaalisia seuraimia ei lähetetä juuri nyt. Tarkista «Luiden reititys» -näkymän valitut luut ja kädenseuranta-asetukset.
settings-driver-foot_merge_note = Nilkka- (sääri-) ja jalkateräseuraimet yhdistetään yhdeksi jalkaseuraimeksi jalkaa kohden, joten SteamVR / Monado voi näyttää vähemmän seuraimia kuin sinulla on puettuna.
settings-driver-bones = Lähetettävät luut
settings-driver-bones-description = Tämän ulostulon lähettämät luut määritetään Luiden reititys -sivulla.
settings-driver-bones-link = Avaa Luiden reititys
settings-driver-velocity = Lähetä nopeustiedot
settings-driver-velocity-description = Lähetä lineaarinen ja kulmanopeustieto ajurille. Mahdollistaa SteamVR/Monado-jäljittimien asennon ennustuksen ja yhteensopivuuden näitä tietoja vaativien sovellusten kanssa.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Ohjainseurannan varatila
settings-driver-controller_fallback-description = Ohjaa SteamVR-ohjaimia kalibroiduilla käsivarren ja käden IMU-seurantalaitteilla, kun optinen ohjainseuranta katoaa tai poikkeaa. Vaatii mukana tulevan { -app-name } OpenVR -ajurin.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Ota ohjainseurannan varatila käyttöön
settings-driver-controller_fallback-enable-description = Vaatii kalibroidut olkavarren, kyynärvarren ja käden IMU-seurantalaitteet jokaisessa tuetussa kädessä sekä 6DoF-lasit. Tee täysi nollaus pitäen seurattuja ohjaimia kädessä kiinteän poikkeaman parittamiseksi.
settings-driver-controller_fallback-deadzone = Asennon kuollut alue
settings-driver-controller_fallback-deadzone-description = Etäisyyskynnys IMU:n ja ohjaimen sijainnin välillä ennen kuin varatila ottaa hallinnan.
settings-driver-controller_fallback-interpolation = Sulava vaihto
settings-driver-controller_fallback-interpolation-description = Sekoittaa ohjaimen sijainnin ja kierron sulavasti varatilaan siirryttäessä ja siitä poistuttaessa interpolaatioalueen sisällä.
settings-driver-controller_fallback-interpolation_range = Interpolaatioalue
settings-driver-controller_fallback-interpolation_range-description = Suurin etäisyys, jolla sulavaa siirtymäsekoitusta käytetään. Tätä suuremmat hypyt vaihtuvat välittömästi.
steamvr-fingers-reconnect-left = Ota sormien seuranta käyttöön sammuttamalla vasen ohjain ja käynnistämällä se uudelleen.
steamvr-fingers-reconnect-right = Ota sormien seuranta käyttöön sammuttamalla oikea ohjain ja käynnistämällä se uudelleen.
steamvr-fingers-reconnect-both = Ota sormien seuranta käyttöön sammuttamalla molemmat ohjaimet ja käynnistämällä ne uudelleen.
settings-driver-controller_fallback-left_hand = Vasen ohjain
settings-driver-controller_fallback-right_hand = Oikea ohjain
settings-driver-controller_fallback-virtual_hand_suppressed = Virtuaalinen ranneseuranta on keskeytetty päällekkäisten asentojen välttämiseksi. Sormien seuranta on yhä käytettävissä.
settings-driver-controller_fallback-hook-peer_unsupported = Yhdistetty ajuri ei tue ohjainseurannan varatilan laajennuksia. Vaihda mukana tulevaan { -app-name } OpenVR -ajuriin.
settings-driver-controller_fallback-hook-runtime_unsupported = Ohjaimen asennon kaappausta ei tueta tämän alustan arkkitehtuurilla.
settings-driver-controller_fallback-hook-install_failed = SteamVR-ohjaimen asennon kaappauskoukkua ei voitu asentaa tässä istunnossa.
settings-driver-controller_fallback-state-unavailable = Ei käytettävissä
settings-driver-controller_fallback-state-checking = Tarkistetaan
settings-driver-controller_fallback-state-needs_full_reset = Vaatii täyden nollauksen
settings-driver-controller_fallback-state-pairing = Paritetaan
settings-driver-controller_fallback-state-armed = Valmiudessa
settings-driver-controller_fallback-state-overriding = Varatila aktiivinen
settings-driver-controller_fallback-state-recovering = Palautetaan hallintaa
settings-driver-controller_fallback-state-suspended = Keskeytetty
settings-driver-controller_fallback-state_desc-unavailable = Varatila ei ole aktiivinen tälle kädelle.
settings-driver-controller_fallback-state_desc-checking = Varmistetaan ohjaimen koordinaatiston vastaavuus SteamVR:n kanssa ennen valmiustilaan asettamista.
settings-driver-controller_fallback-state_desc-needs_full_reset = Tee täysi nollaus pitäen seurattua ohjainta kädessä poikkeaman parittamiseksi.
settings-driver-controller_fallback-state_desc-pairing = Pidä kättä hetki paikallaan ohjaimen ja käden välisen poikkeaman lukitsemiseksi.
settings-driver-controller_fallback-state_desc-armed = Valvoo optista ohjainseurantaa; valmis ottamaan hallinnan signaalin kadotessa.
settings-driver-controller_fallback-state_desc-overriding = Ohjaa ohjaimen asentoa käsivarren ja käden IMU-seurantalaitteista.
settings-driver-controller_fallback-state_desc-recovering = Vaihtaa sulavasti takaisin natiiviin ohjainseurantaan.
settings-driver-controller_fallback-state_desc-suspended = Tilapäisesti keskeytetty seurannan ollessa tauolla tai IMU-tietojen ollessa vanhentuneita.
settings-driver-controller_fallback-availability-missing_hand_imu = Määritä tälle kädelle fyysinen IMU-seurantalaite.
settings-driver-controller_fallback-availability-missing_arm_imu = Määritä tälle puolelle fyysiset olkavarren ja kyynärvarren IMU-seurantalaitteet.
settings-driver-controller_fallback-availability-needs_imu_calibration = Tee ensin täysi nollaus käsivarren ja käden IMU-antureiden kalibroimiseksi.
settings-driver-controller_fallback-availability-source_unavailable = Yksi tai useampi käsivarren/käden IMU-seurantalaitteista on offline-tilassa tai ei käytettävissä.
settings-driver-controller_fallback-availability-no_positional_head = Odotetaan aktiivista 6DoF-lasien sijaintitietoa.
settings-driver-controller_fallback-availability-depends_on_controller = Käsivarren ketju riippuu SteamVR-ohjaimesta; määritä fyysiset IMU-anturit takaisinkytkentäsilmukan välttämiseksi.
settings-driver-controller_fallback-availability-paused = Seuranta on tällä hetkellä keskeytetty.
settings-driver-controller_fallback-availability-reset_in_progress = Nollaus on käynnissä.
settings-driver-controller_fallback-reason-tracking_lost = Natiivi ohjainseuranta katkesi; ohjataan IMU-antureilla.
settings-driver-controller_fallback-reason-stalled = Natiivin ohjaimen asentovirta pysähtyi; ohjataan IMU-antureilla.
settings-driver-controller_fallback-reason-diverged = Ohjaimen asento poikkesi kuolleen alueen ulkopuolelle; ohjataan IMU-antureilla.
settings-driver-controller_fallback-reason-awaiting_native_motion = Liikuta ohjainta hieman näkökentässä varmistaaksesi, että optinen seuranta on palautunut.
settings-driver-controller_fallback-reason-native_model_disagreement = Natiivi ohjain liikkuu tasaisesti, mutta ei täsmää IMU-asennon kanssa; kalibroi uudelleen täydellä nollauksella.
settings-driver-controller_fallback-reason-transform_mismatch = Ohjaimen koordinaatiston itsetarkistus ei vastannut SteamVR:n raaka-asentoja; ohitus poistettu käytöstä turvallisuussyistä.
settings-driver-controller_fallback-reason-no_controller = Tälle kädelle ei löytynyt yhdistettyä SteamVR-ohjainta.
settings-driver-controller_fallback-reason-space_unknown = Odotetaan SteamVR:n seisovan pelialueen koordinaattimuunnosta.
settings-driver-controller_fallback-reason-source_stale = Käsivarren/käden IMU-asentovirta vanhentui; hallinta palautettu natiiviseurannalle.
settings-driver-controller_fallback-reason-budget_exhausted = Lyhyen peittymisen aikaraja saavutettu. Odotetaan ohjaimen seurannan palautumista.
settings-driver-controller_fallback-mode-two_imu_armed = Olkavarren ja kyynärvarren IMU-anturit ovat valmiina jatkamaan seurantaa lyhyen peittymisen aikana.
settings-driver-controller_fallback-mode-two_imu_overriding = Olkavarren ja kyynärvarren IMU-anturit hoitavat seurannan lyhyen peittymisen aikana.

## Tracker mechanics
settings-general-mounting_method = Asennuskalibrointimenetelmä
settings-general-mounting_method-pose_only = Käytetään vain asennon avulla tehtävässä asennuskalibroinnissa.
settings-general-mounting_method-description = Mitä asennuskalibrointimenetelmää käytetään jäljittimien asennussuuntien kalibrointiin.
settings-general-tracker_mechanics-filtering = Suodatus
settings-general-tracker_mechanics-filtering-smoothing-strength = Tasoituksen voimakkuus
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Tasoittaa liikettä. Aseta arvoon 0 poistaaksesi käytöstä.
settings-general-tracker_mechanics-filtering-prediction-strength = Ennustuksen voimakkuus
settings-general-tracker_mechanics-filtering-prediction-strength-description = Kompensoi viivettä. Aseta arvoon 0 poistaaksesi käytöstä.
settings-general-fk_settings-reset_behaviour_group = Nollauksen toiminta
settings-general-tracker_mechanics-yaw-reset-smooth-time = Kallistumanollauksen tasoitusaika
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Tasoittaa jäljittimien kierrot kallistumanollauksen yhteydessä. Arvo 0 s poistaa tasoituksen käytöstä.
settings-general-tracker_mechanics-save_mounting_reset = Tallenna automaattinen asennuskalibrointi
settings-general-tracker_mechanics-save_mounting_reset-description = Tallentaa jäljittimien automaattisen asennuskalibroinnin käynnistysten välillä. Hyödyllinen
    käytettäessä pukua, jossa jäljittimet eivät liiku käyttökertojen välillä. <b>Ei suositella tavallisille käyttäjille!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Automaattinen vaakasuunnan nollaus makuulla
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Kohdistaa vaakasuunnan kierron automaattisesti pään ja luiden pituusakseleiden avulla maatessasi selälläsi tai kyljelläsi.
    Pidä jalat suorina ja leuka neutraalina kyljellä nollattaessa.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = Jos iPadissa on M-sarjan siru, ota SlimeNRF käyttöön kohdassa Asetukset → Yleiset → Ajurit.
hid-forward-title = Etävastaanottimet
hid-forward-description = Vastaanota tai välitä SlimeNRF USB-vastaanottimia verkon kautta.
hid-forward-host = Vastaanota
hid-forward-relay = Välitä
hid-forward-host-help = Käytä toiseen laitteeseen liitettyjä vastaanottimia. Aloita kuuntelu ja muodosta laitepari.
hid-forward-relay-help = Välitä USB-vastaanottimet luotetulle isännälle. Isäntä voi ohjata niitä ja päivittää niiden laiteohjelmiston.
hid-forward-name = Laitteen nimi
hid-forward-port = UDP-portti
hid-forward-port-error = Anna portti väliltä 1–65535.
hid-forward-target = Isännän osoite tai pariliitoslinkki
hid-forward-search = Etsi isäntiä
hid-forward-searching = Etsitään isäntiä tästä verkosta…
hid-forward-verify = Vertaa laitteiden koodeja. Muodosta pari vain, jos koodit täsmäävät.
hid-forward-match = Koodit täsmäävät
hid-forward-reject = Hylkää
hid-forward-wait = Odotetaan toista laitetta…
hid-forward-link-help = Käytä tätä osoitetta pariliitokseen tai lähetä kertakäyttöinen linkki yksityisesti. Uusi linkki mitätöi edellisen.
hid-forward-copy = Kopioi pariliitoslinkki
hid-forward-cancel-link = Peru linkki
hid-forward-trusted = Luotetut laitteet
hid-forward-forget = Unohdetaanko ”{ $name }”?
hid-forward-remote = Etäyhteys
hid-forward-network = Verkkohävikki { $loss }
hid-forward-radio = Radiohävikki { $loss }
hid-forward-jitter = Viivevaihtelu { $time }
hid-forward-redundancy = Toisteisuus { $mode }
hid-forward-permission = Lähiverkon käyttö
hid-forward-permission-help = Salli lähiverkon käyttö laitteiden löytämistä ja isäntään yhdistämistä varten.
hid-forward-allow = Salli käyttö
hid-forward-awake = Pidä näyttö päällä välityksen aikana
hid-forward-awake-help = Pienen viiveen Wi-Fi toimii vain, kun sovellus on etualalla ja näyttö on päällä.
hid-forward-active = Aktiiviset seurantalaitteet ja välitetyt vastaanottimet · { $count }
hid-forward-invalid-target = Anna kelvollinen isännän osoite ja portti tai pariliitoslinkki.
hid-forward-denied = Pariliitos hylättiin tai vanheni. Aloita uudelleen molemmilla laitteilla.
hid-forward-pin-changed = Isännän tunniste on muuttunut. Tarkista laite ennen tallennetun tunnisteen poistamista.
hid-forward-interfaces = Käytettävissä olevat liitännät
hid-forward-redundancy-mode = Liikkeen toisteisuus
hid-forward-redundancy-mode-help = Automaattinen ottaa pakettikopiot käyttöön vain verkkohäviötä havaittaessa. Pakota kiinteä taso häiriöiselle Wi-Fi-verkolle tai testausta varten.
hid-forward-redundancy-auto = Automaattinen
hid-forward-redundancy-off = Pois
hid-forward-redundancy-copy1 = Pakota Copy-1
hid-forward-redundancy-copy2 = Pakota Copy-2
hid-forward-battery = Taustan akun käyttö
hid-forward-battery-restricted = Optimoitu
hid-forward-battery-unrestricted = Rajoittamaton
hid-forward-battery-restricted-help = Akun optimointi voi keskeyttää tai katkaista edelleenlähetyksen näytön sammuessa. Salli rajoittamaton taustakäyttö luotettavaa toimintaa varten näytön ollessa pois päältä.
hid-forward-battery-unrestricted-help = Rajoittamaton taustakäyttö on käytössä. Jotkin laitteet voivat silti rajoittaa Wi-Fi-viivettä tai USB-virransyöttöä näytön ollessa sammutettuna.
hid-forward-battery-allow = Salli rajoittamaton
hid-forward-service-inactive = Androidin etualan seurantapalvelu ei ole käynnissä. Avaa sovellus uudelleen tai salli ilmoitukset ja taustatoiminta järjestelmäasetuksista.
settings-general-tracker_mechanics-magnetometer_group = Magnetometri · Wi-Fi-jäljittimet
settings-general-tracker_mechanics-connection_group = Yhteys
settings-general-tracker_mechanics-use_mag_on_all_trackers = Käytä magnetometria kaikissa sitä tukevissa IMU-jäljittimissä
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Käyttää magnetometria kaikissa jäljittimissä, joiden laiteohjelmisto tukee sitä, mikä vähentää ajautumista vakaassa magneettikentässä.
    Voidaan poistaa käytöstä jäljitinkohtaisesti jäljittimen asetuksista. <b>Älä sammuta jäljittimiä vaihtaessasi tätä asetusta!</b>
settings-general-tracker_mechanics-trackers_over_usb = Jäljittimet USB:n kautta
settings-general-tracker_mechanics-trackers_over_usb-description = Ottaa käyttöön HID-jäljittimien tietojen vastaanoton USB:n kautta. Varmista, että yhdistetyissä jäljittimissä on <b>yhteys HID:n kautta</b> käytössä!
settings-general-tracker_mechanics-timeout_delay = Aikakatkaisuviive
settings-general-tracker_mechanics-timeout_delay-description = Kuinka kauan kestää, ennen kuin jäljitin merkitään tilaan '{ tracker-status-disconnected }', kun yhteys katkeaa.
settings-continuous_calibration-description = Jokainen 6-akselinen jäljitin korjaa levossa oman vaakasuuntansa ajautumista. Liikkeessä kalibrointi käyttää nivelten liikettä ja vartalon siirtymää. Nopeat käännökset ja iskut keskeyttävät jalkojen korjaukset. Magnetometria tai optista viitettä käyttävät jäljittimet säilyttävät oman suuntansa.
settings-continuous_calibration-enabled-label = Ota jatkuva kalibrointi käyttöön
settings-continuous_calibration-enabled-label-description = Ota automaattinen vaakasuunnan ajautumisen korjaus käyttöön tai poista se käytöstä kaikilta ilman suuntaviitettä toimivilta 6-akselisilta IMU-jäljittimiltä. Käytöstä poistaminen tyhjentää opitut suuntakorjaukset.
settings-continuous_calibration-status_group = Tila
settings-continuous_calibration-status-correction = Korjaus
settings-continuous_calibration-status-position = Tällä hetkellä tunnistettu asento
settings-continuous_calibration-position-unknown = Ei tunnistettu
settings-continuous_calibration-position-standing = Seisominen
settings-continuous_calibration-position-sitting = Istuminen
settings-continuous_calibration-position-flat = Lattialla
settings-continuous_calibration-position-kneeling = Polvistuminen
settings-continuous_calibration-trackers-missing = Ei jäljitintä osille: { $parts }.
settings-continuous_calibration-status-badge-disabled = Pois
settings-continuous_calibration-status-badge-correcting = Aktiivinen
settings-continuous_calibration-status-badge-not_correcting = Ei korjaa
settings-continuous_calibration-status-text-disabled = Ota jatkuva kalibrointi käyttöön vakauttaaksesi 6-akselisten IMU-jäljittimien vaakasuunnan ajautumisen automaattisesti.
settings-continuous_calibration-status-text-correcting = Kalibrointi säilyttää viimeisimmän korjauksen, kun liike vaikeuttaa ajautumisen mittaamista.
settings-continuous_calibration-trackers_group = Aktiiviset seurantalaitteet
settings-continuous_calibration-tracker-tracking = Seuranta
settings-continuous_calibration-tracker-bypass-mag = Magnetometri
settings-continuous_calibration-tracker-bypass-ref = Optinen viite
settings-continuous_calibration-tracker-none = Määritettyjä seurantalaitteita ei ole vielä yhdistetty.
settings-continuous_calibration-tracker-sigma = Epävarmuus ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Kiinnitys ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Liikkuvia jäljittimiä ei korjata tässä asennossa.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Valmis
settings-continuous_calibration-status-badge-pose-not_recorded = Ei tallennettu
settings-continuous_calibration-status-badge-pose-disabled = Pois päältä
settings-continuous_calibration-status-badge-pose-unknown = Tunnistamaton
settings-continuous_calibration-status-pose-ready = Liikkuvia jäljittimiä voidaan korjata tällä asennolla.
settings-continuous_calibration-status-pose-not_recorded = Tallenna tämä asento, jotta liikkuvia jäljittimiä voidaan korjata siinä.
settings-continuous_calibration-status-pose-disabled = Tämä asento on pois päältä, joten liikkuvia jäljittimiä ei korjata siinä.
settings-continuous_calibration-status-pose-unknown = Asentosi ei vastaa yhtäkään tallennettua asentoa, joten liikkuvia jäljittimiä ei korjata.
settings-continuous_calibration-status-largest_correction = Suurin korjaus
settings-continuous_calibration-status-largest_correction-part = { $part }, viimeisimmän nollauksen jälkeen.
settings-continuous_calibration-status-largest_correction-none = Yhtään jäljitintä ei ole korjattu viimeisimmän nollauksen jälkeen.
settings-continuous_calibration-status-largest_correction-off = Mitään ei korjata, kun jatkuva kalibrointi on pois päältä.
settings-continuous_calibration-poses_group = Rennot asennot
settings-continuous_calibration-poses_group-description = Stay Aligned tarvitsee tiedon siitä, miten jalkasi lepäävät kussakin peliasennossasi. Tallenna käyttämäsi asennot. Vain jalkoja ja keskivartaloa käytetään; käsivartesi ja kätesi voivat olla missä tahansa.
settings-continuous_calibration-pose-standing = Seisominen
settings-continuous_calibration-pose-standing-description = Seiso rennosti jalat luonnollisessa asennossa.
settings-continuous_calibration-pose-sitting = Tuolissa istuminen
settings-continuous_calibration-pose-sitting-description = Istu rennosti tuolissa jalat lattialla.
settings-continuous_calibration-pose-flat = Lattialla istuminen tai selällään makaaminen
settings-continuous_calibration-pose-flat-description = Istu rennosti lattialla jalat edessäsi.
settings-continuous_calibration-badge-recorded = Tallennettu
settings-continuous_calibration-badge-not_recorded = Ei tallennettu
settings-continuous_calibration-badge-default = Oletus
settings-continuous_calibration-record = Tallenna
settings-continuous_calibration-record_again = Tallenna uudelleen
settings-continuous_calibration-toggle-record_first = Tallenna tämä asento ensin
settings-continuous_calibration-debug-label = Vianmääritys
settings-continuous_calibration-debug-description = Liitä asetuksesi mukaan, kun ilmoitat jatkuvan kalibroinnin ongelmista.
settings-continuous_calibration-debug-copy-label = Kopioi asetukset leikepöydälle
settings-continuous_calibration-debug-copy-short = Kopioi

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Peruuta
settings-continuous_calibration-recorder-step-trackers = Seuraimet
settings-continuous_calibration-recorder-step-full_reset = Täysi nollaus
settings-continuous_calibration-recorder-step-mounting = Kiinnityskalibrointi
settings-continuous_calibration-recorder-step-feet_mounting = Jalkojen kalibrointi
settings-continuous_calibration-recorder-step-record = Tallenna asento
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned tarvitsee rinta-, vyötärö- tai lanneseuraimen sekä molemmat reisi- ja nilkkaseuraimet.
settings-continuous_calibration-recorder-trackers-assign = Määritä seuraimet
settings-continuous_calibration-recorder-full_reset-intro = Asennot mitataan kalibroiduista seuraimista, joten seuraimille on tehtävä täysi nollaus ensin.
settings-continuous_calibration-recorder-mounting-intro = Jalkojen suunnat mitataan seurainten kiinnitystavan perusteella, joten ne on kalibroitava ensin.
settings-continuous_calibration-recorder-feet_mounting-intro = Jalkaterien kulmat mitataan jalkaseurainten kiinnitystavan perusteella, ja jaloilla on oma kalibrointinsa.
settings-continuous_calibration-recorder-arms = Käsivarret ja kädet voivat olla missä tahansa asennossa.
settings-continuous_calibration-recorder-record-step-0 = 1. Paina "Aloita" ja asetu asentoon.
settings-continuous_calibration-recorder-record-step-1 = 2. Pysy paikallasi. Asento tallennetaan heti, kun kaikki seuraimet ovat liikkumatta.
settings-continuous_calibration-recorder-start = Aloita
settings-continuous_calibration-recorder-start_over = Aloita alusta
settings-continuous_calibration-recorder-try_again = Yritä uudelleen
settings-continuous_calibration-recorder-redo_preparation = Tee valmistelu uudelleen
settings-continuous_calibration-recorder-live-hold = Pidä asento ja pidä seuraimet liikkumatta.
settings-continuous_calibration-recorder-live-wrong_pose = Väärä asento.
settings-continuous_calibration-recorder-live-detected = Havaittu: { $position }.
settings-continuous_calibration-recorder-live-not_still = Kaikki seuraimet eivät pysyneet liikkumatta.
settings-continuous_calibration-recorder-live-missing = Osa seuraimista puuttuu.
settings-continuous_calibration-recorder-live-not_calibrated = Seuraimet täytyy nollata ensin.
settings-continuous_calibration-recorder-part-upper_body = Ylävartalo
settings-continuous_calibration-recorder-state-still = Liikkumatta
settings-continuous_calibration-recorder-state-moving = Liikkuu

## Keybinds Page
settings-keybinds-description = Muuta eri toimintojen pikanäppäimiä
keybind_config-keybind_name = Pikanäppäin
keybind_config-keybind_value = Näppäinyhdistelmä
keybind_config-keybind_delay = Viive (sekuntia)
settings-keybinds_full-reset = Täysi nollaus
settings-keybinds_yaw-reset = Suuntanollaus
settings-keybinds_mounting-reset = Kiinnitysnollaus
settings-keybinds_feet-mounting-reset = Jalkojen kiinnitysnollaus
settings-keybinds_pause-tracking = Keskeytä seuranta
settings-keybinds_reset-all-button = Nollaa kaikki
settings-keybinds-system-managed-description = Työpöytäympäristösi hallitsee järjestelmänlaajuisia pikanäppäimiä itse, joten niitä täytyy muuttaa järjestelmäasetuksista.
settings-keybinds-open-system-settings-button = Avaa järjestelmäasetukset
settings-keybinds-system-managed-hint = Määritetään järjestelmäasetuksissa
settings-keybinds-unsupported-description = Järjestelmänlaajuiset pikanäppäimet eivät ole tuettuja tällä alustalla.
settings-sidebar-keybinds = Pikanäppäimet
settings-keybinds-recorder-modal-title = Määritä pikanäppäin toiminnolle
settings-keybinds-recorder-modal-unbind-button = Poista sidonta
settings-keybinds-recorder-modal-done-button = Valmis
settings-keybinds-recorder-modal-cancel-button = Peruuta
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Jo käytössä toiminnolle { $name }
settings-keybinds-click-to-record = Napsauta tallentaaksesi pikanäppäimen
settings-keybinds-change-shortcut = Napsauta vaihtaaksesi pikanäppäimen
settings-keybinds-reset-single = Palauta pikanäppäimen oletus
settings-reset-single = Palauta tämä asetus oletusarvoonsa
settings-keybinds-recorder-hint-recording = Pidä haluamasi näppäimet painettuina ja vapauta ne sitten
settings-keybinds-error-unsupported-key = Tätä näppäintä ei voi käyttää pikanäppäimessä
settings-keybinds-error-add-modifier = Paina tämän näppäimen kanssa Ctrl-, Alt- tai Super-näppäintä

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Lattiarajaus

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Luistelun korjaus
settings-general-fk_settings-leg_tweak-toe_snap = Varpaiden kohdistus
settings-general-fk_settings-leg_tweak-foot_plant = Jalkaterän maadoitus
settings-general-fk_settings-leg_tweak-skating_correction-amount = Skating correction vahvuus
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Suurempi arvo korjaa luistelua voimakkaammin, mutta voi heikentää tarkkuutta tietyissä liikkeissä.
settings-general-fk_settings-leg_tweak-skating_correction-description = Korjaa jalkojen liukumista, mutta voi heikentää tarkkuutta tietyissä liikkeissä.
settings-general-fk_settings-leg_tweak-floor_clip-description = Estää jalkojen uppoamisen lattian läpi nostamalla niitä ylöspäin.
settings-general-fk_settings-leg_tweak-toe_snap-description = Arvioi jalkaterien kierron varpailleen noustessa, kun jalkaseuraimia ei käytetä.
settings-general-fk_settings-leg_tweak-foot_plant-description = Pitää jalkaterät maanpinnan suuntaisina niiden koskettaessa maata, kun jalkaseuraimia ei käytetä.
settings-general-fk_settings-leg_fk = Jalkojen jäljitys
settings-general-fk_settings-knee_separation = Polvien loitonnuskulma
settings-general-fk_settings-knee_separation-description = Positiiviset arvot vievät polvia erilleen, negatiiviset lähemmäs toisiaan. Kulma koskee kumpaakin reittä.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Pakota jalkojen kiinnityskalibrointi
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Pakota jalkojen kiinnityskalibrointi kehon kiinnityskalibroinnin aikana.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Jalkaterien ulospäin kääntökulma asennuskalibroinnissa
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Oletettu jalkaterien uloskääntökulma asennon kiinnityskalibroinnin aikana. Oletus on 0 astetta.
settings-general-fk_settings-constraints_group = Rajoitteet
settings-general-fk_settings-enforce_joint_constraints = Luuston rajoitukset
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Estää niveliä kiertymästä luonnollisten rajojensa yli
settings-general-fk_settings-position_group = Sijainnin seuranta
settings-general-fk_settings-ik = Sijaintitiedot
settings-general-fk_settings-ik-use_position-description = Käyttää sijaintitietoja tarjoavien seurainten tietoja IK-laskentaan. Kun otat tämän käyttöön, tee täysi nollaus ja kalibroi uudelleen pelissä.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Nollaa VR-lasien asento
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Nollaa VR-lasien pystysuuntainen kierto täyden nollauksen yhteydessä. Hyödyllinen käytettäessä laseja otsalla VTubingissa tai liikekaappauksessa. Älä ota käyttöön tavallisessa VR-käytössä.
settings-general-fk_settings-arms_mounting_reset_mode = Käsivarsien kiinnitysnollauksen asento
settings-general-fk_settings-arms_mounting_reset_mode-description = Valitse käsivarsien odotettu asento kiinnitysnollausta varten.
settings-general-fk_settings-arms_mounting_reset_mode-back = Taakse
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Olkavarret osoittavat taaksepäin ja kyynärvarret eteenpäin. Suositellaan VR-käyttöön.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T-asento
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Käsivarret on nostettu suorina sivuille.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Eteen
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Käsivarret on nostettu suorina eteenpäin. Suositellaan VTubing-käyttöön.
settings-general-fk_settings-skeleton_settings-ratios = Luurankosuhteet
settings-general-fk_settings-skeleton_settings-ratios-description = Hienosäädä luurangon käyttäytymistä. Saatat joutua säätämään mittasuhteitasi näiden muuttamisen jälkeen.
settings-general-fk_settings-skeleton_settings-spine_curvature = Selkärangan kaarevuus
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Kuinka paljon selkäranka taipuu kumarruttaessa suoran pysymisen sijaan. Käytä pienempää arvoa jäykempään ja suurempaa arvoa joustavampaan liikkeeseen.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Arvioi puuttuvat selkärankaseuraimet ylhäältä alas
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Määrittelee puuttuvien selkärankaseurainten kohdalla, kuinka paljon luotetaan alempiin seuraimiin ylempien sijaan. Pienempi arvo eristää lantiota paremmin ja suurempi arvo parantaa vakautta makuuasennossa.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Interpoloi reisien kierto säärien kierrosta
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Kuinka paljon reisien kierto seuraa säärien kiertoa. Käytä pienempää arvoa liikekaappaukseen tai suurempaa VR-käyttöön.
settings-general-fk_settings-knee_alignment = Säären linjauskompensointi
settings-general-fk_settings-knee_alignment-description = Kompensoi pihtipolven (valgus) tai länkisäären (varus) säären kallistusta erikseen seisten ja polvet 90° koukussa. Positiiviset arvot kallistavat nilkkoja ulospäin, negatiiviset sisäänpäin.
settings-general-fk_settings-knee_alignment-standing_left = Vasen sääri (seisten)
settings-general-fk_settings-knee_alignment-standing_left-description = Vasemman sääriluun kallistussiirtymä ulospäin (+) tai sisäänpäin (-) suorana seisten.
settings-general-fk_settings-knee_alignment-standing_right = Oikea sääri (seisten)
settings-general-fk_settings-knee_alignment-standing_right-description = Oikean sääriluun kallistussiirtymä ulospäin (+) tai sisäänpäin (-) suorana seisten.
settings-general-fk_settings-knee_alignment-bent_left = Vasen sääri (90° koukussa)
settings-general-fk_settings-knee_alignment-bent_left-description = Vasemman sääriluun kallistus ulospäin (+) tai sisäänpäin (-), kun polvi on 90° koukussa (esim. istuessa).
settings-general-fk_settings-knee_alignment-bent_right = Oikea sääri (90° koukussa)
settings-general-fk_settings-knee_alignment-bent_right-description = Oikean sääriluun kallistus ulospäin (+) tai sisäänpäin (-), kun polvi on 90° koukussa (esim. istuessa).
settings-general-fk_settings-self_localization-title = Mocap-tila
settings-general-fk_settings-self_localization-description = Arvioi kehon siirtymän, kun pään sijaintia ei ole saatavilla. Mitattu pään sijainti on ensisijainen. BVH ja VMC toimivat myös ilman tätä tilaa.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Seurainten toiminnot
settings-general-gesture_control-description = Mahdollistaa nollauksen napauttamalla jäljitintä. Ylävartalon korkeinta jäljitintä käytetään Pikanollaukseen. Vasemman jalan korkeinta jäljitintä käytetään Nollaukseen, vastaavaisesti oikean jalan korkeinta jäljitintä käytetään Asennusnollaukseen. On syytä mainita, että napautusten on tapahduttava 0.6 sekunnin sisällä, jotta ne rekisteröityvät.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] 1 napautus
    *[other] { $amount } napautusta
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 jäljitin
    *[other] { $amount } jäljitintä
    }
settings-general-gesture_control-BUTTON = Painike
settings-general-gesture_control-TAP = Napautus
settings-general-gesture_control-BOTH = Molemmat
settings-general-gesture_control-column-action = Toiminto
settings-general-gesture_control-column-tracker = Seurain
settings-general-gesture_control-column-method = Tapa
settings-general-gesture_control-column-taps = Napautukset
settings-general-gesture_control-column-delay = Viive
settings-general-gesture_control-yawReset-name = Suuntanollaus
settings-general-gesture_control-fullReset-name = Täysi nollaus
settings-general-gesture_control-mountingReset-name = Kiinnityskalibrointi

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Kynnysarvon ylittävien napautusseurainten määrä
settings-general-gesture_control-numberTrackersOverThreshold-description = Nosta tätä arvoa, jos napautusten tunnistus ei toimi. Älä nosta arvoa enempää kuin on tarpeen toimivuuden takaamiseksi, jotta vältät virheelliset tunnistukset.

## Appearance settings
settings-interface-appearance = Ulkonäkö
settings-interface-appearance-text_group = Teksti
settings-interface-appearance-language_group = Kieli
settings-utils-advanced-developer_group = Kehittäjä
settings-general-interface-dev_mode = Kehittäjätila
settings-general-interface-dev_mode-description = Tämä tila voi olla hyödyllinen, jos tarvitset perusteellisia tietoja tai haluat olla tekemisissä yhdistettyjen jäljittimien kanssa edistyneemmällä tasolla.
settings-general-interface-theme = Väri teema
settings-general-interface-theme-description = Koko käyttöliittymässä käytettävä väriteema.
settings-general-interface-lang = Valitse kieli
settings-general-interface-lang-description = Vaihda oletuskieli, jota haluat käyttää.
settings-general-interface-lang-placeholder = Valitse käytettävä kieli

# Keep the font name untranslated
settings-interface-appearance-font = GUI-fontti
settings-interface-appearance-font-description = Tämä muuttaa käyttöliittymän käyttämää fonttia.
settings-interface-appearance-font-placeholder = Oletusfontti
settings-interface-appearance-font-os_font = OS-fontti
settings-interface-appearance-font-dangofbt_font = Oletusfontti
settings-interface-appearance-font_size = Perusfontin skaalaus
settings-interface-appearance-font_size-description = Tämä vaikuttaa koko käyttöliittymän fonttikokoon tätä asetuspaneelia lukuun ottamatta.

## Notification settings
settings-general-interface-feedback_sound = Palaute ääni
settings-general-interface-feedback_sound-description = Tämä asetus toistaa äänen nollauksen tapahtuessa.
settings-general-interface-feedback_sound-volume = Palaute äänen voimakkuus
settings-general-interface-feedback_sound-volume-description = Nollausäänen voimakkuus.
settings-general-interface-connected_trackers_warning = Yhdistettyjen jäljittimien varoitus
settings-general-interface-connected_trackers_warning-description = Tämä vaihtoehto näyttää ponnahdusikkunan aina, kun yrität poistua { -app-name }:stä, kun sinulla on yksi tai useampi yhdistetty jäljitin. Se muistuttaa sinua sammuttamaan jäljittimet, kun olet valmis, akun käyttöiän säästämiseksi.

## Behavior settings
settings-interface-behavior = Toiminta
settings-interface-notifications = Ilmoitukset
settings-interface-behavior-desktop_group = Työpöytä
settings-interface-behavior-input_group = Syöte
settings-interface-behavior-privacy_group = Tietosuoja
settings-general-interface-use_tray = Pienennä ilmaisinalueelle
settings-general-interface-use_tray-description = Voit sulkea ikkunan sulkematta { -app-name }-palvelinta, jotta voit jatkaa sen käyttöä ilman, että graafinen käyttöliittymä häiritsee sinua.
settings-general-interface-discord_presence = Jaa toiminta Discordissa
settings-general-interface-discord_presence-description = Kertoo Discordille, että käytät { -app-name }:ää, sekä käyttämiesi IMU-seurantalaitteiden määrän.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Käyttää sovellusta { -app-name }
    [one] Käyttää 1 seurainta
    *[other] Käyttää { $amount } seurainta
    }
settings-interface-behavior-error_tracking = Virheiden keräys Sentry.io-palvelun kautta
settings-interface-behavior-error_tracking-label = Lähetä virheet kehittäjille
settings-interface-behavior-error_tracking-summary = Jaa virheraportit ja diagnostiikkatiedot, jotta virheet voidaan löytää ja korjata.
settings-interface-behavior-error_tracking-unconfigured = Virheraportoinnin päätepistettä ei ole määritetty. Virheraportteja ei lähetetä SlimeVR-palvelimelle eikä millekään ulkoiselle palvelimelle.
settings-interface-behavior-error_tracking-no_personal_data = <b>Emme kerää henkilötietoja</b>, kuten IP-osoitettasi tai langattoman verkon tunnuksia. { -app-name } arvostaa yksityisyyttäsi!
settings-interface-behavior-error_tracking-collects = Parhaan käyttökokemuksen takaamiseksi keräämme:
settings-interface-behavior-error_tracking-collects-errors = Virheraportit ja suorituskykytiedot
settings-interface-behavior-error_tracking-collects-system = Käyttöjärjestelmän ja seurantalaiteiston tiedot
settings-interface-behavior-error_tracking-collects-recordings = Tallenteita sovelluksen { -app-name } käyttöliittymästä (tekstikentät piilotetaan)
settings-interface-behavior-error_tracking-collects-usage = Mitä ominaisuuksia käytät
settings-interface-behavior-error_tracking-collects-proportions = Kehosi mittasuhteet automaattisen mittasuhteiden määrityksen parantamiseksi
settings-interface-behavior-error_tracking-footer = Nämä tiedot yhdistetään satunnaiseen tunnisteeseen, ei henkilöllisyyteesi, ja ne auttavat meitä havaitsemaan { -app-name }-sovelluksen vikoja ja ongelmia. Tiedot kerätään Sentry.io-palvelun kautta.
settings-interface-behavior-error_tracking-details = Mitä keräämme
settings-interface-behavior-bvh_directory = Kansio BVH-tallenteiden tallentamiseen
settings-interface-behavior-bvh_directory-description = Jätä kenttä tyhjäksi, jos haluat valita tiedoston joka kerta. Muutokset tulevat voimaan seuraavasta tallennuksesta alkaen.
settings-interface-behavior-bvh_directory-label = BVH-tallenteiden kansio
settings-interface-behavior-bvh_directory-browse = Valitse kansio…
settings-interface-behavior-bvh_directory-clear = Tyhjennä
settings-interface-behavior-bvh_directory-placeholder = Kysy tallennuspaikka joka kerta
settings-interface-behavior-skeleton_mesh = Luurangon esikatselutyyli
settings-interface-behavior-skeleton_mesh-description = Piirrä kehon esikatselu kiinteillä 3D-muodoilla yksinkertaisten viivojen sijaan. Poista tämä käytöstä tehottomilla laitteilla.
settings-interface-behavior-skeleton_mesh-label = Käytä 3D-muotoja
settings-interface-behavior-skeleton_mesh-lines = Viivat
settings-interface-behavior-skeleton_mesh-mesh = 3D-muodot
settings-interface-behavior-controller_nav = Peliohjainnavigointi
settings-interface-behavior-controller_nav-description = Siirrä kohdistusta käyttöliittymässä peliohjaimella: ristiohjain tai vasen sauva siirtyy säätimien välillä, A aktivoi ja B palaa takaisin, vain kun ohjain on yhdistettynä. Ctrl- tai Alt-näppäimen pitäminen pohjassa nuolinäppäinten kanssa siirtää kohdistusta aina samalla tavalla.

## Serial settings
settings-serial = Sarjakonsoli

# This cares about multilines
settings-serial-description = Tämä on reaaliaikainen tietosyöte sarjaviestintää varten.
    Voi olla hyödyllistä, jos sinun on tiedettävä, että laiteohjelmisto toimii.
settings-serial-connection_lost = Sarjayhteys katkesi. Yhdistetään uudelleen...
settings-serial-busy = Laiteohjelmistopäivitys käyttää porttia; konsoli jatkaa toimintaansa päivityksen jälkeen
settings-serial-opening = Avataan sarjaporttia...
settings-serial-open_failed = Sarjaportin avaaminen epäonnistui. Varmista, ettei mikään muu ohjelma käytä sitä ja että sinulla on siihen käyttöoikeus.
settings-serial-no_port = Sarjalaitetta ei ole valittu
settings-serial-reboot = Käynnistä uudelleen
settings-serial-factory_reset = Tehdasasetusten palautus

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Varoitus:</b> Tämä palauttaa jäljittimen tehdasasetuksille.
    Tämä tarkoittaa, että Wi-Fi- ja kalibrointiasetukset <b>menetetään kokonaan!</b>
settings-serial-factory_reset-warning-ok = Tiedän mitä teen
settings-serial-factory_reset-warning-cancel = Peruuta
settings-serial-serial_select = Valitse sarjaportti
settings-serial-get_wifi_scan = Hae Wi-Fi-verkot
settings-serial-enter_pairing = Siirry paritustilaan
settings-serial-exit_pairing = Poistu paritustilasta
settings-serial-calibrate = Kalibroi
settings-serial-six_side_calibrate = 6-sivukalibrointi
settings-serial-dfu = Siirry DFU-tilaan
settings-serial-meow = Miau!
settings-serial-save_logs = Tallenna tiedostoon
settings-serial-send_command = Lähetä
settings-serial-send_command-placeholder = Komento...
settings-serial-history = Command history
settings-serial-disconnect = Katkaise yhteys
settings-serial-connect = Yhdistä
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Varoitus:</b> Sarjakomentojen suorittaminen voi johtaa tietojen menetykseen tai tehdä seuraimista käyttökelvottomia.
settings-serial-send_command-warning-ok = Tiedän mitä teen
settings-serial-send_command-warning-cancel = Peruuta
settings-serial-search = Hae tulosteesta
settings-serial-commands = Komennot
settings-serial-module = Moduuli
settings-serial-module-all = Kaikki moduulit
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
settings-logs = Lokit
settings-logs-description = Seuraa lokeja reaaliaikaisesti. Kun pyydät apua, vie lokit ja liitä .zip-tiedosto viestiisi.
settings-logs-tab-live = Reaaliaikainen
settings-logs-tab-files = Tiedostot ({ $count })
settings-logs-copy = Kopioi näytetyt rivit
settings-logs-export_all = Vie kaikki lokit (.zip)
settings-logs-export-title = Vie lokit
settings-logs-export-all = Kaikki lokitiedostot (.zip)
settings-logs-export-all-description = Kaikki lokitiedostot virheraportteja varten
settings-logs-export-source = Vain lähteen { $source } tiedostot (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Vie 1 valittu tiedosto (.zip)
    *[other] Vie { $count } valittua tiedostoa (.zip)
    }
settings-logs-sources = Lähteet
settings-logs-module = Moduuli
settings-logs-module-all = Kaikki moduulit
settings-logs-source-all = Kaikki
settings-logs-source-dangofbt_server = Palvelin
settings-logs-source-gui = Käyttöliittymä
settings-logs-source-openvr_driver = OpenVR-ajuri
settings-logs-source-bindings_provider = SteamVR-pikakomennot
settings-logs-level = Taso
settings-logs-level-debug = Vianmääritys
settings-logs-level-info = Tiedot
settings-logs-level-warn = Varoitus
settings-logs-level-error = Virhe
settings-logs-logger = Lokittaja
settings-logs-logger-all = Kaikki
settings-logs-search = Hae viesteistä
settings-logs-filters = Suodattimet
settings-logs-details-show = Näytä tiedot
settings-logs-details-hide = Piilota tiedot
settings-logs-new_lines =
    { $count ->
    [one] 1 uusi rivi
    *[other] { $count } uutta riviä
    }
settings-logs-status-live = Reaaliaikainen
settings-logs-status-paused = Keskeytetty
settings-logs-status-file = Tiedosto
settings-logs-lines =
    { $total ->
    [one] 1 rivi
    *[other] { $total } riviä
    }
settings-logs-lines-filtered = { $shown } / { $total } riviä
settings-logs-pause = Keskeytä
settings-logs-resume = Jatka
settings-logs-clear = Tyhjennä näkymä
settings-logs-open_folder = Avaa lokikansio
settings-logs-back = Takaisin tiedostoihin
settings-logs-viewing = Näytetään { $name }
settings-logs-files-empty = Ei lokitiedostoja vielä.
settings-logs-files-current = nykyinen
settings-logs-files-part = Osa { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 tiedosto
    *[other] { $count } tiedostoa
    }
settings-logs-files-view = Näytä
settings-logs-files-save = Tallenna
settings-logs-order-oldest_first = Vanhimmat ensin
settings-logs-order-newest_first = Uusimmat ensin
settings-logs-jump_latest = Siirry uusimpiin

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = Valitse VRChatin toimintovalikosta OSC > Enabled. Voit vastaanottaa avatarin tietoja myös silloin, kun SteamVR hoitaa seurannan.
settings-osc-vrchat-output_group = Lähtö
settings-osc-vrchat-network_group = Verkko
settings-osc-vrchat-enable = OSC-jäljittimet
settings-osc-vrchat-enable-description = Lähetä jäljittimien sijainti- ja asentotiedot VRChatiin OSC:n kautta. Käytä tätä asetusta, kun käytät VRChatia VR-laseilla ilman tietokonetta.
settings-osc-vrchat-avatar = Vastaanota avatarin tiedot
settings-osc-vrchat-avatar-description = VR-lasien korkeus ja ranteiden välinen etäisyys perustuvat seurantatietoihin, eivät avatarin luustoon.
settings-osc-vrchat-avatar-id = Avatarin tunnus
settings-osc-vrchat-eye-height = Avatarin silmien korkeus (skaalattuna)
settings-osc-vrchat-headset-height = VR-lasien korkeus (seurantatilassa)
settings-osc-vrchat-wrist-distance = Ranteiden välinen etäisyys
settings-osc-vrchat-wrist-hint = Salli pään ja ranteiden seurantatietojen jakaminen OSC:n kautta VRChatin asetusten kohdassa Tracking & IK.
settings-osc-vrchat-waiting = Ei vielä vastaanotettu
settings-driver-tracker-output = Lähetä jäljittimien tiedot SteamVR:ään
settings-driver-tracker-output-description = Vaikka poistat tämän asetuksen käytöstä, VR-lasien ja ohjainten tietojen vastaanotto jatkuu.
settings-routing-dual-title = Kaksi lähtöä jäljittimien tiedoille
settings-routing-dual-auto = Automaattinen reititys suosii SteamVR:ää. Jos lähetät manuaalitilassa saman kehonosan tiedot molempien yhteyksien kautta, sama jäljitin voi näkyä VRChatissa kahdesti.
settings-routing-dual-overlap = Molemmat lähdöt on asetettu lähettämään samojen kehonosien tiedot. VRChatissa voi näkyä kaksi sarjaa jäljittimiä.
settings-routing-only-driver = Käytä vain SteamVR:ää
settings-routing-only-osc = Käytä vain OSC:tä
settings-routing-keep-both = Pidä molemmat lähdöt käytössä
settings-osc-vrchat-network = Verkkoportit
settings-osc-vrchat-network-port_in =
    .label = Portti sisään
    .placeholder = Portti sisään (oletus: 9001)
settings-osc-vrchat-network-port_out =
    .label = Portti ulos
    .placeholder = Portti ulos (oletus: 9000)
settings-osc-vrchat-network-address = Verkon osoite
settings-osc-vrchat-network-address-description-v1 = Valitse, mihin osoitteeseen tiedot lähetetään. Voidaan jättää koskematta VRChatille.
settings-osc-vrchat-network-address-placeholder = VRChatin IP-osoite

## VRChat OSC status
settings-osc-vrchat-status-title = Tila
settings-osc-vrchat-status-input = Tulo
settings-osc-vrchat-status-tracking = Kierto
settings-osc-vrchat-status-output = Lähtö
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Ei kuuntele
settings-osc-vrchat-status-input-listening = Kuunnellaan porttia {$port}
settings-osc-vrchat-status-input-last-data = Viimeisimmät tiedot VRChatista: {$elapsed}.
settings-osc-vrchat-status-input-no-data = VRChatista ei ole vielä vastaanotettu tietoja.
settings-osc-vrchat-status-tracking-received = Viimeisin asento vastaanotettu: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat on yhdistetty, mutta se ei lähetä pään/ranteiden seurantatietoja. Ota OSC-seurantatietojen valinta käyttöön VRChatin asetuksista. <OscTrackingLink>Katso, miten se otetaan käyttöön.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Odotetaan VRChatin yhteyttä.
settings-osc-vrchat-status-output-idle = Ei kohdetta
settings-osc-vrchat-status-output-waiting = Kohde {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Lähetetään kohteeseen {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Kohde {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Viimeisin kehys lähetetty: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Kehyksiä ei ole vielä lähetetty.
settings-osc-vrchat-status-source-manual = manuaalinen
settings-osc-vrchat-status-source-auto = automaattisesti tunnistettu
settings-osc-vrchat-status-oscquery-disabled = OSCQuery pois käytöstä
settings-osc-vrchat-status-oscquery-advertising = Ilmoitetaan portissa {$port}
settings-osc-vrchat-status-oscquery-searching = VRChat-asiakkaita ei ole vielä löytynyt.
settings-osc-vrchat-status-oscquery-manual = Käytössä ovat manuaaliset verkkoasetukset.
settings-osc-vrchat-status-oscquery-discovered-title = Löydetyt VRChat-asiakkaat:
settings-osc-vrchat-status-oscquery-switch = Vaihda
settings-osc-vrchat-status-oscquery-active = Aktiivinen
settings-osc-vrchat-status-network-mode = Verkkotila
settings-osc-vrchat-status-network-mode-auto = Automaattinen
settings-osc-vrchat-status-network-mode-manual = Manuaalinen
settings-osc-vrchat-status-network-mode-manual_only = Käytetään vain, kun verkkotila on manuaalinen.
settings-osc-vrchat-status-network-mode-description = Automaattinen tila etsii VRChatin OSCQueryn avulla. Manuaalinen tila käyttää määritettyä osoitetta ja portteja.
settings-osc-vrchat-status-network-manual-description = Määritä paikallinen tuloportti ja VRChat OSC -kohde manuaalisesti.
settings-osc-vrchat-status-badge-idle = Toimeton
settings-osc-vrchat-status-badge-listening = Kuuntelee
settings-osc-vrchat-status-badge-ready = Valmis
settings-osc-vrchat-status-badge-found = Löydetty
settings-osc-vrchat-status-badge-searching = Etsitään
settings-osc-vrchat-status-badge-disabled = Pois käytöstä
settings-osc-vrchat-status-badge-error = Virhe
settings-osc-vrchat-status-badge-received = Vastaanotettu
settings-osc-vrchat-status-badge-not-sent = Ei lähetetty
settings-osc-vrchat-status-badge-unknown = Tuntematon

## VMC OSC settings
settings-osc-vmc = Virtuaalinen liikkeenkaappaus (VMC)
settings-osc-vmc-description = Muuta VMC (Virtual Motion Capture) -protokollan asetuksia lähettääksesi ja vastaanottaaksesi { -app-name }:n luutietoja muihin sovelluksiin.
settings-mocap-position_group = Mocap-paikannus
settings-mocap-bvh_group = BVH-tallennus
settings-osc-vmc-output_group = VMC-suoratoisto
settings-osc-vmc-network_group = Verkko
settings-osc-vmc-enable = Ota VMC käyttöön
settings-osc-vmc-enable-description = Vaihda tietojen lähettäminen ja vastaanottaminen.
settings-osc-vmc-network = Verkkoportit
settings-osc-vmc-network-description = Aseta portit tietojen kuunteluun ja lähettämiseen VMC:n kautta
settings-osc-vmc-network-port_in =
    .label = Portti sisään
    .placeholder = Portti sisään (oletus: 39540)
settings-osc-vmc-network-port_out =
    .label = Portti ulos
    .placeholder = Portti ulos (oletus: 39539)
settings-osc-vmc-network-address = Verkon osoite
settings-osc-vmc-network-address-description = Määritä osoite, johon tietoja lähetetään VMC:n kautta
settings-osc-vmc-network-address-placeholder = IPv4-osoite
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = VRM-malli
settings-osc-vmc-vrm-description = Lataa VRM- tai GLB-malli, jos haluat käyttää sen luuston mittasuhteita VMC:ssä.
settings-osc-vmc-vrm-untitled_model = Nimetön malli
settings-osc-vmc-vrm-file_select = Vedä ja pudota mallia käytettäväksi tai <u>selaa</u>
settings-osc-vmc-anchor_hip = Ankkuri lantiolla
settings-osc-vmc-anchor_hip-description = Pitää lantion paikallaan, kun striimaat istuen. Poista asetus käytöstä, jos haluat lantion seuraavan liikkeitäsi.
settings-osc-vmc-mirror_tracking = Peilaa seuranta
settings-osc-vmc-mirror_tracking-description = Peilaa seuranta vaakasuunnassa.
settings-osc-vmc-status-input = Tulo
settings-osc-vmc-status-output = Lähtö
settings-osc-vmc-status-vrm = VRM-malli
settings-osc-vmc-status-input-idle = Ei kuuntele
settings-osc-vmc-status-input-listening = Kuunnellaan porttia {$port}
settings-osc-vmc-status-input-last-data = Viimeisimmät tiedot vastaanotettu: {$elapsed}.
settings-osc-vmc-status-input-no-data = Tietoja ei ole vielä vastaanotettu.
settings-osc-vmc-status-output-idle = Ei kohdetta
settings-osc-vmc-status-output-waiting = Kohde {$address}:{$port}, kehyksiä ei ole vielä lähetetty
settings-osc-vmc-status-output-sending = Lähetetään kohteeseen {$address}:{$port}
settings-osc-vmc-status-output-target = Kohde {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Viimeisin kehys lähetetty: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Kehyksiä ei ole vielä lähetetty.
settings-osc-vmc-status-vrm-none = Mallia ei ole ladattu, käytetään arvioituja luiden siirtymiä.
settings-osc-vmc-status-vrm-loaded = Malli ladattu, käytetään sen luiden siirtymiä.
settings-osc-vmc-status-title = Tila
settings-osc-vmc-status-badge-idle = Toimeton
settings-osc-vmc-status-badge-listening = Kuuntelee
settings-osc-vmc-status-badge-ready = Valmis
settings-osc-vmc-status-badge-disabled = Pois käytöstä
settings-osc-vmc-status-badge-error = Virhe

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Tulo- ja lähtöportti eivät voi olla samat!
settings-osc-common-network-port_banned_error = Porttia { $port } ei voi käyttää!

## Advanced settings
settings-utils-advanced = Lisäasetukset
settings-utils-advanced-danger_zone = Vaaravyöhyke
settings-utils-advanced-danger_zone-description = Nämä toiminnot poistavat asetuksesi, eikä niitä voi kumota.
settings-utils-advanced-reset-gui = Nollaa käyttöliittymäasetukset
settings-utils-advanced-reset-gui-description = Palauta käyttöliittymän oletusasetukset.
settings-utils-advanced-reset-gui-label = Nollaa käyttöliittymä
settings-utils-advanced-reset-server = Nollaa seuranta-asetukset
settings-utils-advanced-reset-server-description = Vaihda takaisin oletusprofiileihin ja palauta niiden seurannan oletusasetukset.
settings-utils-advanced-reset-server-label = Nollaa seuranta
settings-utils-advanced-reset-all = Nollaa kaikki asetukset
settings-utils-advanced-reset-all-description = Palauta käyttöliittymän oletusasetukset ja vaihda takaisin oletusprofiileihin sekä niiden seurannan oletusasetuksiin.
settings-utils-advanced-reset-all-label = Nollaa kaikki
settings-utils-advanced-reset_warning = <b>Varoitus:</b> Tämä palauttaa { $type ->
    [gui] käyttöliittymäasetuksesi
    [server] seuranta-asetuksesi
    *[all] kaikki asetuksesi
    } oletusarvoihin.{ $type ->
    [gui] {""}
    *[other] {" "}Sinut vaihdetaan takaisin oletusasetuksiin ja oletuskäyttäjäprofiileihin.
    }
    Haluatko varmasti tehdä tämän?
settings-utils-advanced-reset_warning-reset = Palauta asetukset
settings-utils-advanced-reset_warning-cancel = Peruuta
settings-utils-advanced-folders_group = Kansiot
settings-utils-advanced-open_data-v1 = Asetuskansio
settings-utils-advanced-open_data-description-v1 = Avaa tiedostonhallinnassa sovelluksen { -app-name } asetuskansio, joka sisältää määritykset
settings-utils-advanced-open_data-label = Avaa kansio
settings-utils-advanced-open_logs = Lokikansio
settings-utils-advanced-open_logs-description = Avaa tiedostonhallinnassa sovelluksen { -app-name } lokikansio, joka sisältää sovelluksen lokit
settings-utils-advanced-open_logs-label = Avaa kansio

## Home Screen
settings-home-list-layout = Seurantalaiteluettelon asettelu
settings-home-list-layout-desc = Valitse yksi aloitusnäkymän asetteluista
settings-home-list-layout-grid = Ruudukko
settings-home-list-layout-table = Taulukko
settings-home-table_columns = Taulukon sarakkeet
settings-home-table_columns-desc = Valitse, mitkä sarakkeet näytetään seurantalaitteiden taulukossa
settings-home-table_columns-move_up = Siirrä saraketta { $column } vasemmalle
settings-home-table_columns-move_down = Siirrä saraketta { $column } oikealle
settings-home-display_group = Näkymä
settings-home-tracker_display = Seurantalaitteen tiedot
settings-home-tracker_display-desc = Valitse, mitkä lisätiedot näytetään seurantalaitteissa
settings-home-tracker_display-battery_runtime_estimate = Arvioitu akunkesto
settings-home-tracker_display-battery_voltage = Akun jännite
settings-home-tracker_display-numeric_signal = Numeerinen signaalinvoimakkuus
settings-home-tracker_display-status_details = Seurantalaitteen tilatiedot
settings-home-sidebar = Näytä oikea paneeli
settings-home-sidebar-desc = Näytä jäljityksen tarkistuslistan ja 3D-luurangon esikatselun paneeli työpöydän aloitusnäytössä.
settings-home-sidebar_layout = Oikean paneelin asettelu
settings-home-sidebar_layout-desc = Valitse, jakavatko tarkistuslista ja 3D-esikatselu paneelin puoliksi vai täyttävätkö ne paneelin yksi kerrallaan.
settings-home-sidebar_layout-split = Jaettu (50/50)
settings-home-sidebar_layout-full = Koko paneeli (laajenna aktiivinen)
settings-home-preview_height = Näytä pituus 3D-esikatselussa
settings-home-preview_height-desc = Näyttää arvioidun tai mitatun pituuden tunnisteen 3D-luurankoesikatselun vasemmassa yläkulmassa.

## Tracking Checklist
settings-tracking_checklist-active_steps = Käytössä olevat vaiheet
settings-tracking_checklist-active_steps-desc = Valitse, mitkä vaiheet näkyvät seurannan tarkistuslistassa. Vaiheen poistaminen käytöstä piilottaa sen, kunnes otat sen uudelleen käyttöön, toisin kuin Ohita-valinta, joka koskee vain nykyistä istuntoa.

## Setup/onboarding menu
onboarding-skip = Ohita asennus
onboarding-continue = Jatka
onboarding-previous_step = Edellinen vaihe
onboarding-setup_warning = <b>Varoitus:</b> Alkuasennus vaaditaan hyvään jäljitykseen,
    sitä tarvitaan, jos käytät { -app-name }:ää ensimmäistä kertaa.
onboarding-setup_warning-skip = Ohita asennus
onboarding-setup_warning-cancel = Jatka asennusta

## Quiz
onboarding-quiz_continue = Jatka
onboarding-quiz_back = Takaisin
onboarding-quiz-slimeset-title = Minkä tyyppisiä seurantalaitteita yhdistät?
onboarding-quiz-slimeset-official-sets = SlimeVR-seurantalaitteet
onboarding-quiz-slimeset-thirdparty-sets = Kolmannen osapuolen tai itse tehdyt seurantalaitteet
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 ja V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi-pohjainen seurantalaite
onboarding-quiz-slimeset-answer-dongle = Vastaanotinpohjainen seurantalaite
onboarding-quiz-usage-title = Mihin käytät seurantalaitteitasi?
onboarding-quiz-usage-description = Jos aiot käyttää sovellusta { -app-name } useisiin tarkoituksiin, voit muuttaa kyseisiä asetuksia myöhemmin.
onboarding-quiz-usage-answer-VRC = VR-pelaaminen (esim. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Liikkeentallennus ja VTubing
onboarding-quiz-runtime-title = Käytätkö pelejä SteamVR:n kautta vai suoraan VR-laseilla (itsenäinen tila)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Itsenäinen
onboarding-quiz-mocap_preferences-title = Liikkeentallennuksen asetukset
onboarding-quiz-mocap_preferences-desc = Määritä, miten aiot käyttää sovellusta { -app-name } liikkeentallennukseen tai VTubingiin
onboarding-quiz-mocap_preferences-playspace-title = Mikä on pelitilasi?
onboarding-quiz-mocap_preferences-playspace-desc = Jos seisot, { -app-name } yrittää seurata kävelyliikettä sen sijaan, että sinut lukittaisiin yhteen paikkaan.
onboarding-quiz-mocap_preferences-playspace-sitting = Istuen
onboarding-quiz-mocap_preferences-playspace-standing = Seisten
onboarding-quiz-mocap_preferences-vrm_model-title = Onko sinulla VRM-mallia? (Valinnainen)
onboarding-quiz-mocap_preferences-vrm_model-desc = VRM-mallin lataaminen parantaa seurannan laatua ja yhteensopivuutta VMC:tä käyttävien sovellusten kanssa.
onboarding-quiz-mocap_preferences-head_tracker-title = Käytätkö päässäsi seurantalaitetta tai VR-laseja?
onboarding-quiz-mocap_preferences-head_tracker-yes = Kyllä
onboarding-quiz-mocap_preferences-head_tracker-no = Ei
onboarding-quiz-mocap_preferences-head_tracker_location-title = Missä pään jäljitin sijaitsee?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Otsa
onboarding-quiz-mocap_preferences-head_tracker_location-face = Kasvot

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Takaisin
onboarding-wifi_creds-v2 = Wi-Fi-yhteyttä käyttävät jäljittimet

# This cares about multilines
onboarding-wifi_creds-description-v2 = Useimmat jäljittimet (kuten SlimeVR 1.0-, 1.1- ja 1.2-jäljittimet) yhdistävät palvelimeen Wi-Fin kautta.
    Käytä sen Wi-Fi-verkon tunnistetietoja, johon laitteesi on tällä hetkellä yhdistetty.
onboarding-wifi_creds-continue = Jatka Wi-Fi-yhteydellä
onboarding-wifi_creds-submit = Lähetä!
onboarding-wifi_creds-retry = Yritä uudelleen
onboarding-wifi_creds-ssid-label = Wi-Fi nimi
onboarding-wifi_creds-ssid =
    .placeholder = Syötä Wi-Fi nimi
onboarding-wifi_creds-ssid-required = Wi-Fi-nimi on pakollinen
onboarding-wifi_creds-ssid-scan =
    .placeholder = Valitse Wi-Fi-verkko
onboarding-wifi_creds-network_band_tip = Jäljittimet voivat käyttää vain 2,4 GHz:n Wi-Fi-verkkoja. Jos verkkosi ei näy luettelossa, varmista, että reitittimessäsi on käytössä 2,4 GHz:n taajuusalue.
onboarding-wifi_creds-scan_idle = Kytke jäljitin USB:n kautta etsiäksesi lähellä olevia Wi-Fi-verkkoja.
onboarding-wifi_creds-scanning = Etsitään Wi-Fi-verkkoja...
onboarding-wifi_creds-scan_unsupported = Tämän jäljittimen laiteohjelmisto ei vielä tue Wi-Fi-verkkojen hakua. Syötä verkon nimi manuaalisesti.
onboarding-wifi_creds-scan_failed = Wi-Fi-verkkojen haku jäljittimellä epäonnistui.
onboarding-wifi_creds-scan_error_no_device = USB:n kautta yhdistettyä jäljitintä ei löytynyt Wi-Fi-verkkojen hakua varten.
onboarding-wifi_creds-scan_error_no_logs = Jäljittimen sarjalokeja ei voitu lukea Wi-Fi-haun aikana.
onboarding-wifi_creds-rescan = Hae uudelleen
onboarding-wifi_creds-enter_manually = Etkö näe verkkoasi? Syötä se manuaalisesti
onboarding-wifi_creds-use_scanned = Valitse sen sijaan löydetyistä verkoista
onboarding-wifi_creds-password =
    .label = Salasana
    .placeholder = Syötä Wi-Fi-salasana
onboarding-wifi_creds-dongle-title = Vastaanotinta käyttävät jäljittimet
onboarding-wifi_creds-dongle-description = Jos jäljittimiesi mukana tuli vastaanotin, kytke se laitteeseesi ja olet valmis aloittamaan!
onboarding-wifi_creds-dongle-wip = Tämä osio on vielä kesken. Vastaanottimen kautta yhdistävien jäljittimien hallintaan tulee pian oma sivu.
onboarding-wifi_creds-dongle-continue = Jatka vastaanottimella
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Laitteiston udev-käyttöoikeussääntöjä ei löytynyt
install-info_udev-rules_warning = Sarjakonsolin käyttö ja vastaanottimen yhteys edellyttävät udev-käyttöoikeussääntöjä. Lisää udev-säännöt liittämällä seuraava komento päätteeseesi.
install-info_udev-rules_modal_button = Sulje
install-info_udev-rules_modal-dont-show-again_checkbox = Älä näytä uudelleen

## Setup start
onboarding-home = Tervetuloa { -app-name }:ään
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
onboarding-home-start = Mennään asentamaan!

## Tracker connection setup
onboarding-connect_tracker-title = Yhdistä jäljittimet
onboarding-connect_tracker-description = Syötä Wi-Fi-verkkosi tiedot alle ja lähetä kerran. Jokainen nyt tai myöhemmin USB:n kautta yhdistämäsi jäljitin käyttää näitä tunnistetietoja automaattisesti.
onboarding-connect_tracker-learn_more = Lue lisää
onboarding-connect_tracker-issue-serial = Minulla on ongelmia yhteyden muodostamisessa!
onboarding-connect_tracker-usb = USB-jäljitin
onboarding-connect_tracker-tracker_mac_name = Wi-Fi-jäljitin ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB-jäljitin ({ $port })
onboarding-connect_tracker-network_profile-ignore = Olen määrittänyt palomuurini ja tiedän mitä teen
onboarding-connect_tracker-waiting_first_title = Odotetaan ensimmäistä jäljitintä
onboarding-connect_tracker-waiting_first_desc = Aloita kytkemällä yksi jäljitin USB:n kautta.
onboarding-connect_tracker-scan_results_title = Valitse verkko ja syötä salasana
onboarding-connect_tracker-scan_results_desc = Syötä Wi-Fi-tunnistetietosi vasemmalla yhdistääksesi jäljittimet.
onboarding-connect_tracker-all_caught_up = Kaikki valmista. Voit kytkeä lisää jäljittimiä milloin tahansa
onboarding-connect_tracker-shake_tip = Etkö ole varma, mikä jäljitin on mikä? Ravista jäljitintä nähdäksesi sen korostuvan luettelossa.
onboarding-connect_tracker-close = Sulje
onboarding-connect_tracker-connection_status-serial_init = Yhdistetään sarjalaitteeseen
onboarding-connect_tracker-connection_status-obtaining_mac_address = Haetaan jäljittimen MAC-osoitetta
onboarding-connect_tracker-connection_status-provisioning = Lähetetään Wi-Fi-tunnistetietoja
onboarding-connect_tracker-connection_status-connecting = Yritetään muodostaa yhteys Wi-Fi-verkkoon
onboarding-connect_tracker-connection_status-looking_for_server = Etsitään palvelinta
onboarding-connect_tracker-connection_status-connection_error = Wi-Fi-yhteyden muodostaminen epäonnistui
onboarding-connect_tracker-connection_status-could_not_find_server = Palvelinta ei löytynyt
onboarding-connect_tracker-connection_status-done = Yhdistetty palvelimeen
onboarding-connect_tracker-connection_status-no_serial_log = Jäljittimeltä ei saatu lokeja
onboarding-connect_tracker-connection_status-no_serial_device_found = Jäljitintä ei löytynyt USB:n kautta
onboarding-connect_tracker-connection_error-desc = Varmista, että Wi-Fi-verkon nimi (SSID) ja salasana on syötetty oikein ja että 2,4 GHz:n verkko on käytössä.
onboarding-connect_tracker-could_not_find_server-desc = Jäljitin yhdisti Wi-Fi-verkkoon, mutta ei löytänyt { -app-name }-palvelinta lähiverkostasi. Tarkista palomuuriasetuksesi.
onboarding-connect_serial-error-modal-no_serial_log = Onko jäljitin päällä?
onboarding-connect_serial-error-modal-no_serial_log-desc = Varmista, että jäljitin on päällä ja yhdistetty tietokoneeseesi.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Jäljittimiä ei ole yhdistetty
    [one] 1 jäljitin yhdistetty
    *[other] { $amount } jäljitintä yhdistetty
    }
onboarding-connect_tracker-setting_up = Määritetään ({ $amount })
onboarding-connect_tracker-next = Yhdistin kaikki jäljittimeni

## Tracker assignment setup
onboarding-assign_trackers-title = Määritä jäljittimet
onboarding-assign_trackers-description = Valitaan, mikä jäljitin kuuluu mihinkin. Napsauta kohtaa, johon haluat sijoittaa jäljittimen.
onboarding-assign_trackers-drag_description = Valitse jäljitin napsauttamalla kehonosaa. Siirrä jäljitin vetämällä se vapaaseen paikkaan tai vaihda paikkoja vetämällä se toisen jäljittimen päälle.
onboarding-assign_trackers-reset_assignments = Nollaa kaikki määritykset

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } / 1 jäljitintä määritetty
    *[other] { $assigned } / { $trackers } jäljittimiä määritetty
    }
onboarding-assign_trackers-all_assigned-title = Kaikki jäljittimet määritetty!
onboarding-assign_trackers-all_assigned-description = Olet valmis siirtymään seuraavaan vaiheeseen
onboarding-assign_trackers-no_trackers-title = Jäljittimiä ei ole yhdistetty
onboarding-assign_trackers-no_trackers-description = Yhdistä jäljitin aloittaaksesi sen määrittämisen kehon osaan
onboarding-assign_trackers-no_trackers-connect = Yhdistä jäljittimet
onboarding-assign_trackers-show_all = Näytä kaikki kehon osat
onboarding-assign_trackers-show_all-short = Näytä kaikki osat
onboarding-assign_trackers-tap_modal-title = Määritä napauttamalla
onboarding-assign_trackers-tap_modal-description = Napauta määritettävää jäljitintä kahdesti tai paina sen painiketta kerran. Voit myös vetää jäljittimen luettelosta.
onboarding-assign_trackers-tap_modal-cancel = Peruuta
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] 1 jäljitin määrittämättä
    *[other] { $remaining } jäljitintä määrittämättä
    }
onboarding-assign_trackers-mobile-idle_hint = Paina kohtaa kehossa tai avaa alla oleva luettelo
onboarding-assign_trackers-mobile-idle_hint-open = Valitse jäljitin ja paina sitten sen kohtaa kehossa
onboarding-assign_trackers-mobile-choose_tracker = Valitse jäljitin kohteelle { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Tai kaksoisnapauta sitä kehossasi
onboarding-assign_trackers-mobile-choose_tracker-current = Nykyinen: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Valitse paikka jäljittimelle { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Paina kohtaa yllä olevassa kehossa
onboarding-assign_trackers-mobile-unassign = Poista kohteen { $part } määritys
onboarding-assign_trackers-role-controller = Ohjain
onboarding-assign_trackers-role-fallback = Varaohjaus
onboarding-assign_trackers-tab-body = Keho
onboarding-assign_trackers-tab-fingers = Sormet
onboarding-assign_trackers-tab-toes = Varpaat
onboarding-assign_trackers-side-right = Oikea
onboarding-assign_trackers-side-left = Vasen

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Kehon puoli

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Peilikuva
onboarding-assign_trackers-finger-thumb = Peukalo
onboarding-assign_trackers-finger-index = Etusormi
onboarding-assign_trackers-finger-middle = Keskisormi
onboarding-assign_trackers-finger-ring = Nimetön
onboarding-assign_trackers-finger-little = Pikkurilli
onboarding-assign_trackers-toes-middle = Keskivarpaat
onboarding-assign_trackers-toe-big = Isovarvas
onboarding-assign_trackers-toe-index = Toinen varvas
onboarding-assign_trackers-toe-middle = Keskivarvas
onboarding-assign_trackers-toe-ring = Neljäs varvas
onboarding-assign_trackers-toe-little = Pikkuvarvas
onboarding-assign_trackers-joint-distal = Kärkijäsen
onboarding-assign_trackers-joint-intermediate = Keskijäsen
onboarding-assign_trackers-joint-proximal = Tyvijäsen
onboarding-assign_trackers-joint-metacarpal = Kämmenluu

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part } on määritetty, mutta myös { $missing } täytyy määrittää!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } tarvitsee vielä jäljittimen
    *[other] { $parts } tarvitsevat vielä jäljittimet
    }

## Tracker mounting method choose
onboarding-choose_mounting = Mitä asennuskalibrointimenetelmää käytetään?

# Multiline text
onboarding-choose_mounting-description = Asennussuuntaus korjaa jäljittimien sijoittelun kehossasi.

## Mounting method
mounting_method_modal-title = Miten haluat kalibroida jäljittimesi?
mounting_method_modal-description = Asennussuunta korjaa jäljittimien sijoittelun kehossasi. Voit muuttaa tätä myöhemmin asetuksista.

# Italicized text
mounting_method-preparation = Seiso suorassa ja tee täysi nollaus ennen askel- tai asentokalibrointia.
mounting_method-recommended = Suositeltu
mounting_method-select = Valitse
mounting_method-step = Askelkalibrointi
mounting_method-step-description = Ota ensin askel eteenpäin. Ohjattu kalibrointi voi pyytää sinua tekemään lisäliikkeitä.
mounting_method-step-needs_positional_head = Vaatii VR-lasit tai jäljittimen, jossa on sijainninseuranta.
mounting_method-pose = Asentokalibrointi
mounting_method-pose-description = Pidä lasketteluasento kalibroidaksesi jäljittimesi.
mounting_method-manual = Manuaalinen asennus
mounting_method-manual-description = Valitse asennussuunta manuaalisesti kullekin jäljittimelle.

## Tracker step mounting setup
onboarding-step_mounting-title = Asennuksen askelkalibrointi
onboarding-step_mounting-description = Jotta jäljittimesi toimisivat, niille täytyy määrittää asennussuunta fyysisen kiinnityksen kohdistamiseksi.
onboarding-step_mounting-step-title = Asennuksen askelkalibrointi
onboarding-step_mounting-step-0 = 1. Paina "Asennuskalibrointi" -painiketta.
onboarding-step_mounting-step-1 = 2. Astu vasemmalla jalalla suoraan eteenpäin ja tuo oikea jalka sen rinnalle. Seiso suorassa ja paikallasi, jalat lantion leveydellä ja kädet sivuilla.

## Step mounting calibration
step_mounting-title = Asennuksen askelkalibrointi

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Astu vasemmalla jalalla suoraan eteenpäin ja tuo oikea jalka sen rinnalle. Seiso suorassa ja paikallasi, jalat lantion leveydellä ja kädet sivuilla.
step_mounting-instructions-RECORDING = Pysy paikoillasi pysähdyttyäsi, tallennus on vielä käynnissä.
step_mounting-instructions-NEED_MORE_MOVEMENT = Tee seuraava näytetty liike. Palaa pystyasentoon, laske kädet sivuille ja pysy paikallasi.
step_mounting-instructions-PROCESSING = Odota hetki, lasketaan asennuspoikkeamaa...
step_mounting-status-WAITING_FOR_MOVEMENT = Odotetaan liikettä...
step_mounting-status-RECORDING = Tallennetaan askeltasi...
step_mounting-status-NEED_MORE_MOVEMENT = Ota vielä yksi askel tai astu taaksepäin...
step_mounting-status-PROCESSING = Käsitellään...
step_mounting-status-DONE = Valmis!
step_mounting-status-ERROR_NO_DATA = Liikettä ei havaittu. Yritä uudelleen.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Liikkeistä ei saatu yhtenäistä suuntaa. Tee näytetty liike kääntymättä, palaa pystyasentoon ja yritä uudelleen.
step_mounting-status-ERROR_TIMEOUT = Liikkeen odottaminen aikakatkaistiin. Yritä uudelleen.
step_mounting-cancel = Peruuta
step_mounting-close = Sulje
step_mounting-recording = Viimeiset 8 anturitallennetta säilyvät tällä laitteella. Löydät ne lokikansiosta nimellä step-*.tsv.
step_mounting-open-error = Lokikansiota ei voitu avata.
step_mounting-next = Seuraava vaihe
step_mounting-retry = Yritä uudelleen
step_mounting-intro = Kalibroi jäljittimien suunnat ottamalla yksi askel eteenpäin. Jos lisätietoja tarvitaan, tee näytetyt liikkeet yksi kerrallaan.
step_mounting-quick-intro = Katso suoraan eteenpäin ja seiso paikallasi aloitusmerkkiin asti. Jos äänet ovat käytössä, kuulet merkkiäänen. Astu vasemmalla jalalla suoraan eteenpäin ja tuo oikea jalka sen rinnalle. Seiso suorassa ja paikallasi, jalat lantion leveydellä ja kädet sivuilla. Muita liikkeitä ei tarvita.
step_mounting-quick-partial = Aiempi asetus säilyi vain jäljittimillä, joista ei saatu käyttökelpoista tietoa. Kokeile asetuksissa vaihtoehtoa Ohjattu.
step_mounting-space = Varaa riittävästi tilaa, jotta voit ottaa luontevan askeleen ja nostaa kädet. Pysy VR-lasien seuranta-alueella.
step_mounting-stance = Seiso suorassa, jalkaterät yhdensuuntaisina lantion leveydellä ja kädet rentoina sivuilla. Katso suoraan eteenpäin. Pysy paikallasi, kunnes saat luvan liikkua.
step_mounting-ready = Voit aloittaa. Pysy tässä asennossa, kun painat Aloita-painiketta.
step_mounting-checking = Tarkistetaan, ovatko jäljittimet ja VR-lasit valmiina…
step_mounting-keep-facing = Pidä kasvot samaan suuntaan. Älä käännä päätäsi katsoaksesi näyttöä liikkeen aikana.
step_mounting-prepare-next = Seuraava liike
step_mounting-prepare-repeat = Edellinen liike jäi epäselväksi. Valmistaudu toistamaan se.
step_mounting-countdown = Pysy paikoillasi. Alkaa { $seconds } s kuluttua
step_mounting-start-now = Aloita nyt
step_mounting-repeat-now = Toista liike nyt
step_mounting-motion-Stand-title = Seiso suorassa ja paikallasi
step_mounting-motion-Stand-description = Pidä molemmat jalkapohjat lattiassa, jalkaterät yhdensuuntaisina lantion leveydellä ja kädet sivuilla. Katso suoraan eteenpäin. Odota seuraavaa ohjetta ennen kuin liikut.
step_mounting-motion-Step-title = Ota yksi luonteva askel
step_mounting-motion-Step-description = Astu vasemmalla jalalla suoraan eteenpäin ja tuo oikea jalka sen rinnalle. Seiso suorassa ja paikallasi, jalat lantion leveydellä ja kädet sivuilla.
step_mounting-side-warning = Oikea puoli liikkui ensin. Jos aloitit vasemmalla jalalla, tarkista nämä määritykset.
step_mounting-side-arm = Vaihda puolet, jos sama toistuu seuraavalla askeleella
step_mounting-side-disarm = Peru automaattinen vaihto
step_mounting-side-swapped = Vasen ja oikea puoli vaihdettiin keskenään. Tee täysi nollaus ja kalibroi uudelleen.
step_mounting-side-undo = Kumoa vaihto
step_mounting-motion-Step-again = Askel oli liian lyhyt mitattavaksi. Jos se on turvallista, ota kääntymättä toinen luonteva askel eteen tai taakse. Tuo jalat rinnakkain ja pysy paikallasi.
step_mounting-motion-Bend-title = Koukista polvia hieman
step_mounting-motion-Bend-description = Seiso paikallasi kädet sivuilla. Koukista polvia hieman niin, että polvilumpiot siirtyvät eteenpäin varpaiden kohdalle. Pidä kantapäät lattiassa. Suoristaudu ja pysähdy taas hetkeksi.
step_mounting-shin-weak = Säärien suunta jäi epäselväksi
step_mounting-shin-next-run = Katso seuraavalla kalibrointikerralla eteenpäin ja seiso hetki suorassa ennen polvien koukistusta ja sen jälkeen. Vie polvet eteen varpaiden kohdalle ja pidä kantapäät lattiassa.
step_mounting-motion-Heels-title = Nosta ja laske kantapäät
step_mounting-motion-Heels-description = Pidä varpaat lattiassa. Nosta molemmat kantapäät hitaasti kerran, pidä hetki ylhäällä ja laske ne yhtä aikaa. Seiso sekunti paikallasi ja odota seuraavaa ohjetta.
step_mounting-motion-Arms-title = Nosta molemmat kädet suorina eteen
step_mounting-arm-stance = Pidä kädet sivuilla ja ranteet suorina nollauksen ja askeleen aikana. Älä heiluta käsiä.
step_mounting-motion-Arms-description = Pidä ranteet suorina. Nosta molemmat kädet suorina eteen hartioiden korkeudelle, älä sivuille. Laske kädet sivuille ja pysy paikallasi.
step_mounting-motion-Lean-title = Kallista ylävartaloa eteenpäin
step_mounting-motion-Lean-description = Pidä jalkapohjat lattiassa ja kallista ylävartaloa lantiosta eteenpäin kääntymättä. Suoristaudu kokonaan, laske kädet sivuille ja pysy paikallasi.
step_mounting-replay = Näytä liike uudelleen
step_mounting-body-progress = Kehonosia valmiina: { $ready } / { $total }
step_mounting-body-results = Tulokset kehonosittain
step_mounting-issue-Pending = Odotetaan näytettyä liikettä
step_mounting-issue-Missing = Ei tuoreita mittauksia. Yhdistä jäljitin uudelleen.
step_mounting-issue-Gap = Liian vähän peräkkäisiä mittauksia
step_mounting-issue-Moving = Suoristaudu ja pysy paikallasi
step_mounting-issue-Weak = Suunta epäselvä
step_mounting-issue-Inconsistent = Mitatut suunnat poikkeavat toisistaan
step_mounting-issue-Ready = Valmis. Tulos säilyy tämän kalibroinnin ajan.
step_mounting-issue-Applied = Käytössä
step_mounting-issue-AppliedEstimate = Käytössä (arvio)
step_mounting-issue-Unavailable = Ei otettu käyttöön. Jäljitin tai sen määritys muuttui.
step_mounting-unapplied-Pending = Ennallaan. Liike jäi kesken.
step_mounting-unapplied-Missing = Ennallaan. Jäljittimeltä ei saatu tuoreita mittauksia.
step_mounting-unapplied-Gap = Ennallaan. Yhtäjaksoista mittaustietoa oli liian vähän.
step_mounting-unapplied-Moving = Ennallaan. Liike ei päättynyt vakaaseen pystyasentoon.
step_mounting-unapplied-Weak = Ennallaan. Suunta jäi epäselväksi.
step_mounting-unapplied-Inconsistent = Ennallaan. Mitatut suunnat poikkesivat toisistaan.
step_mounting-unapplied-Ready = Arvio on valmis, mutta sitä ei otettu käyttöön.
step_mounting-unapplied-Unavailable = Ennallaan. Jäljitin tai sen määritys muuttui.
step_mounting-result-applied = Kehonosat, joiden asennussuunta päivitettiin: { $applied } / { $total }.
step_mounting-result-partial = Kehonosat, joiden asennussuunta päivitettiin: { $applied } / { $total }. Muut säilyivät ennallaan.
step_mounting-result-none = Asennussuuntia ei muutettu. Tarkista kyseiset kehonosat ja aloita alusta.
step_mounting-verify-title = Tarkista tulos
step_mounting-verify-description = Nosta ensin vasenta polvea ja sitten oikeaa. Tarkista, että molemmat polvet osoittavat eteenpäin. Nosta varpaita yksi jalka kerrallaan. Jos mallin vastakkainen puoli liikkuu, tarkista määritykset ennen uutta kalibrointia.
step_mounting-verify-arms = Nosta ensin vasen ja sitten oikea käsivarsi. Tarkista, että mallissa liikkuvat saman puolen käsivarsi ja käsi. Jos toinen puoli liikkuu, tarkista käsivarsien ja käsien määritykset.
step_mounting-start-new = Aloita uusi kalibrointi
step_mounting-error-start = Asennuksen kalibrointia ei voitu aloittaa.
step_mounting-error-cancel = Asennuksen kalibrointia ei voitu peruuttaa.
step_mounting-error-reset = Täysinollaus epäonnistui.
step_mounting-error-directions = Liikkeistä ei saatu yhtenäistä suuntaa. Tee näytetty liike kääntymättä, palaa pystyasentoon ja yritä uudelleen.
step_mounting-status-ERROR_HEAD_TRACKING = VR-lasien seuranta muuttui tai keskeytyi. Pysy seuranta-alueella ja odota, että seuranta vakautuu. Aloita sitten alusta. Asennussuuntia ei muutettu.
overlay-repeat-motion = Toista liike
overlay-retry-unapplied = Mittaa puuttuvat osat uudelleen
overlay-details = Tiedot
overlay-next = Seuraava
overlay-previous = Edellinen
overlay-saving = Tallennetaan kalibrointia…
overlay-save-failed = Kalibroinnin tallennus epäonnistui.
overlay-input-unavailable = Ohjaimet eivät ole käytettävissä. Jatka tietokoneella.
overlay-display = Näyttö
overlay-low-battery = Akku vähissä
overlay-pin = Kiinnitä tilaan
overlay-unpin = Seuraa päätä
overlay-drag = Siirrä kelluvaa paneelia osoittamalla sen otsikkoa ja pitämällä liipaisinta pohjassa.
overlay-distance = Etäisyys
overlay-height = Korkeus
overlay-size = Koko
overlay-opacity = Peittävyys
overlay-defaults = Oletukset
overlay-display-error = Näyttöasetusten tallennus epäonnistui.
overlay-action-error = Toiminto ei ole käytettävissä. Tarkista laitteesi.
overlay-swap-armed = Vahvista vaihto toistamalla vaihe.
overlay-back = Takaisin
overlay-paused = Mittaus tauolla
overlay-pause = Keskeytä mittaus
overlay-resume = Jatka mittausta
overlay-retry-save = Yritä tallentaa uudelleen
overlay-height-calibration = Mittaa pituus
settings-general-step_mounting_algorithm = Askelkalibroinnin algoritmi
settings-general-step_mounting_algorithm-description = Valitse, miten askelkalibrointi arvioi jäljittimen suunnan askeleestasi.
settings-general-step_mounting_algorithm-enhanced = Ohjattu
settings-general-step_mounting_algorithm-enhanced-description = Käyttää sekä askeleen siirtymää että jäljittimien kiertoa. Pyytää lisäliikkeitä vain, jos suunta jää epäselväksi.
settings-general-step_mounting_algorithm-quick = Nopea askel
settings-general-step_mounting_algorithm-quick-description = Yksi askel riittää. Kunkin jäljittimen arvioitu suunta otetaan käyttöön, vaikka arvio olisi epävarma.
settings-general-step_mounting_algorithm-quick-warning = Nopea askel voi antaa epätarkemman tuloksen.
settings-general-step_mounting_algorithm-classic = Klassinen
settings-general-step_mounting_algorithm-classic-description = Vastaa alkuperäistä SlimeVR:ää: integroi kiihtyvyyden kahdesti vähintään 3 s:n aikaikkunassa ja vertaa päätepisteiden siirtymää.
settings-general-fk_settings-constraint_mode = Nivelrajoitusten profiili
settings-general-fk_settings-constraint_mode-description = Valitse eriytettyjen anatomisten rajoitusten ja alkuperäisen SlimeVR:n rajoituskartioiden välillä A/B-vertailua varten.
settings-general-fk_settings-constraint_mode-anatomical = Parannettu (anatominen)
settings-general-fk_settings-constraint_mode-anatomical-description = Erottaa nilkan sivukierron inversiosta/eversiosta, kytkee polven kierron koukistukseen, erottaa kyynärpään sivutaivutuksen kyynärvarren kierrosta ja rajoittaa jalkaterät uudelleen IK:n jälkeen.
settings-general-fk_settings-constraint_mode-classic = Klassinen
settings-general-fk_settings-constraint_mode-classic-description = Vastaa alkuperäisen SlimeVR:n rajoituskartioita (55° nilkkakartio, 65° polvikartio, ei nilkan uudelleenrajoitusta IK:n jälkeen).

## Tracker manual mounting setup
onboarding-manual_mounting = Manuaalinen Asennus
onboarding-manual_mounting-description = Napsauta jokaista jäljitintä ja valitse, mihin suuntaan ne on asennettu
onboarding-manual_mounting-next = Seuraava vaihe
onboarding-manual_mounting-automatic-title = Automaattisesti kalibroidut
onboarding-manual_mounting-automatic-description = Asennuskalibrointi määritti nämä. Valitse yksi asettaaksesi sen suunnan käsin.
onboarding-manual_mounting-assign_link-title = Puuttuuko jäljitin?
onboarding-manual_mounting-assign_link-description = Tässä näkyvät vain kehon osaan määritetyt jäljittimet

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Asennuksen Kalibrointi
onboarding-automatic_mounting-description = Jotta jäljittimesi toimisivat, meidän on määritettävä jäljittimille asennussuunta, jotta ne voidaan kohdistaa fyysisen kiinnityksen kanssa.
onboarding-automatic_mounting-manual_mounting = Manuaalinen asennus
onboarding-automatic_mounting-next = Seuraava vaihe
onboarding-automatic_mounting-prev_step = Edellinen vaihe
onboarding-automatic_mounting-done-title = Asennuskierrokset kalibroitu.
onboarding-automatic_mounting-done-description = Asennuskalibrointi on valmis!
onboarding-automatic_mounting-done-restart = Yritä uudelleen
onboarding-automatic_mounting-mounting_reset-title = Asennuksen Nollaus
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Kyykisty "lasketteluasentoon" jalat koukussa ja ylävartalo eteenpäin kallistettuna{ $feet ->
    [tiptoe] , varpaillaan pysyen
    *[flat] { "" }
    }. { $arms ->
    [forward] Ojenna kätesi suoraan eteesi.
    [tpose_up] Ojenna kätesi sivuille 90 asteen kulmaan.
    [tpose_down] Anna käsiesi riippua sivuillasi.
    *[back] Pidä kätesi koukussa.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Paina "Nollaa Asennus" -painiketta ja odota 3 sekuntia, ennen kuin jäljittimien asennuskierrot nollautuvat.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Nouse varpaillesi molemmat jalkaterät eteenpäin osoittaen. Vaihtoehtoisesti voit tehdä tämän tuolilla istuen.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Paina "Jalkojen kalibrointi" -painiketta ja odota 3 sekuntia, ennen kuin jäljittimien asennussuunnat nollautuvat.
onboarding-automatic_mounting-preparation-title = Valmistelu
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Paina "Täysinollaus" -painiketta.
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Seiso suorana kädet sivuillasi. Muista katsoa suoraan eteenpäin.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Pidä asento, kunnes 3 s:n ajastin päättyy.
onboarding-automatic_mounting-preparation-v2-done = Näyttää siltä, että olet jo tehnyt täysinollauksen äskettäin!
onboarding-automatic_mounting-preparation-example-front = Seiso suorana jalat yhdensuuntaisina, kädet sivuillasi ja katse eteenpäin.
onboarding-automatic_mounting-preparation-example-side = Sivulta katsottuna pysy suorana äläkä nojaa.
onboarding-automatic_mounting-preparation-example-wrong = Älä levitä jalkojasi tai käsiäsi.
onboarding-automatic_mounting-return-home = Valmis

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Palaa skaalattuihin mittasuhteisiin
onboarding-manual_proportions-fine_tuning_button = Hienosäädä mittasuhteet automaattisesti
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Yhdistä VR-lasit käyttääksesi automaattista hienosäätöä
onboarding-manual_proportions-arms_from_controllers = Aseta käsivarret ohjaimista
onboarding-manual_proportions-arms_from_controllers-tip = Ojenna käsivartesi suoriksi ohjaimia pitäen ennen lähtölaskennan päättymistä olka- ja kyynärvarren pituuden asettamiseksi.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Yhdistä VR-lasit ja vähintään yksi seurattu ohjain käsivarren pituuden mittaamiseksi.
onboarding-manual_proportions-export = Vie mittasuhteet
onboarding-manual_proportions-import = Tuo mittasuhteet
onboarding-manual_proportions-normal_increment = Normaali askelväli
onboarding-manual_proportions-precise_increment = Tarkka askelväli
onboarding-manual_proportions-grouped_proportions = Ryhmitellyt mittasuhteet
onboarding-manual_proportions-all_proportions = Kaikki mittasuhteet
onboarding-manual_proportions-estimated_height = Arvioitu käyttäjän pituus

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Palaa manuaalisiin mittasuhteisiin
onboarding-automatic_proportions-title = Mittaa kehosi
onboarding-automatic_proportions-description = Jotta jäljittimesi toimisivat, meidän täytyy tietää luitesi pituus. Tämä lyhyt kalibrointi mittaa sen puolestasi.
onboarding-automatic_proportions-prev_step = Edellinen vaihe
onboarding-automatic_proportions-put_trackers_on-title = Laita jäljittimet päällesi
onboarding-automatic_proportions-put_trackers_on-description = Mittasuhteidesi kalibroimiseen käytetään juuri määrittämiäsi jäljittimiä. Pue kaikki jäljittimesi päällesi; näet oikeanpuoleisesta kuvasta, mikä on mikä.
onboarding-automatic_proportions-put_trackers_on-next = Minulla on kaikki jäljittimet päällä
onboarding-automatic_proportions-requirements-title = Vaatimukset

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Sinulla on vähintään riittävästi jäljittimiä jalkojen seurantaan (yleensä 5 jäljitintä).
    Jäljittimesi ja VR-lasisi ovat päällä ja puettuina.
    Jäljittimesi ja VR-lasisi on yhdistetty { -app-name }-palvelimeen ja toimivat kunnolla (esim. ei pätkimistä, katkeilua jne.).
    VR-lasisi lähettävät sijaintitietoja { -app-name }-palvelimelle (tämä tarkoittaa yleensä, että SteamVR on käynnissä ja yhdistetty { -app-name }-sovellukseen SlimeVR:n SteamVR-ajurilla).
    Seurantasi toimii ja vastaa liikkeitäsi tarkasti (esim. olet tehnyt täysinollauksen ja jäljittimet liikkuvat oikeaan suuntaan potkaistaessa, kumarruttaessa, istuttaessa jne.).
onboarding-automatic_proportions-requirements-next = Olen lukenut vaatimukset
onboarding-automatic_proportions-start_recording-title = Valmistaudu liikkumaan
onboarding-automatic_proportions-start_recording-description = Aiomme nyt tallentaa joitain tiettyä asentoja ja liikkeitä. Näitä kysytään seuraavassa näytössä. Ole valmis aloittamaan, kun painat nappia!
onboarding-automatic_proportions-start_recording-next = Aloita tallennus
onboarding-automatic_proportions-recording-title = REC
onboarding-automatic_proportions-recording-description-p0 = Tallennus käynnissä...
onboarding-automatic_proportions-recording-description-p1 = Tee alla esitetyt liikkeet:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Seiso suorana ja pyöritä päätäsi ympyrää.
    Taivuta selkääsi eteenpäin ja kyykisty. Kyykyssä ollessasi katso vasemmalle ja sitten oikealle.
    Kierrä ylävartaloasi vasemmalle (vastapäivään) ja kurkota sitten alaspäin kohti maata.
    Kierrä ylävartaloasi oikealle (myötäpäivään) ja kurkota sitten alaspäin kohti maata.
    Pyöritä lantiotasi ympyränmuotoisella liikkeellä ikään kuin pyörittäisit hulavannetta.
    Jos tallennusaikaa on vielä jäljellä, voit toistaa nämä vaiheet loppuun asti.
onboarding-automatic_proportions-recording-processing = Käsitellään tuloksia

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] 1 sekuntti jäljellä
    *[other] { $time } sekuntia jäljellä
    }
onboarding-automatic_proportions-verify_results-title = Vahvista tulokset
onboarding-automatic_proportions-verify_results-description = Tarkista alla olevat tulokset, näyttävätkö ne oikeilta?
onboarding-automatic_proportions-verify_results-results = Tallennuksen tulokset
onboarding-automatic_proportions-verify_results-processing = Käsitellään tuloksia
onboarding-automatic_proportions-verify_results-redo = Tee tallennus uudelleen
onboarding-automatic_proportions-verify_results-confirm = Nämä ovat oikein
onboarding-automatic_proportions-done-title = Keho mitattu ja tallennettu.
onboarding-automatic_proportions-done-description = Kehosi mittasuhteiden kalibrointi on valmis!
onboarding-automatic_proportions-error_modal-v2 = <b>Varoitus:</b> Mittasuhteiden arvioinnissa tapahtui virhe!
    Tämä johtuu todennäköisesti asennuskalibrointiongelmasta. Varmista, että seuranta toimii kunnolla ennen kuin yrität uudelleen.
    <docs>Lue dokumentaatio</docs> tai liity <discord>Discord</discord>-palvelimellemme saadaksesi apua ^_^
onboarding-automatic_proportions-error_modal-confirm = Ymmäretty!
onboarding-automatic_proportions-smol_warning = Asettamasi pituus { $height } on pienempi kuin pienin hyväksytty pituus { $minHeight }.
    <b>Tee mittaukset uudelleen ja varmista, että ne ovat oikein.</b>
onboarding-automatic_proportions-smol_warning-cancel = Takaisin

## User height calibration
onboarding-user_height-title = Mikä on pituutesi?
onboarding-user_height-need_head_tracker = Kalibrointiin tarvitaan VR-lasit ja ohjaimet, joissa on sijainninseuranta.
onboarding-user_height-calculate = Laske pituuteni automaattisesti
onboarding-user_height-error_bounds = Syötetty arvo on liian suuri tai liian pieni
onboarding-user_height-error_format = Virheellinen syöttömuoto
onboarding-user_height-next_step = Tallenna ja jatka
onboarding-user_height-manual-proportions = Manuaaliset mittasuhteet
onboarding-user_height-calibration-title = Kalibroinnin edistyminen
onboarding-user_height-calibration-RECORDING_FLOOR = Pidä yhtä ohjainta lattiaa vasten puoli sekuntia. Odota merkkiä ennen kuin nouset seisomaan.
onboarding-user_height-calibration-WAITING_FOR_RISE = Nouse hitaasti seisomaan ja katso sitten suoraan eteenpäin.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Nouse takaisin seisomaan ja katso eteenpäin
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Varmista, että pääsi on suorassa
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Älä katso lattiaan
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Älä katso liian ylös
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Ohjain osoittaa ylöspäin. Aseta se vaakatasoon lattialle tai tue sen kärki lattiaan.
onboarding-user_height-calibration-RECORDING_HEIGHT = Seiso suorassa ja paikallasi yhden sekunnin ajan.
onboarding-user_height-calibration-DONE = Onnistui!
onboarding-user_height-calibration-ERROR_TIMEOUT = Mittauksen aikaraja ylittyi. Tarkista lattian korkeus VR-tilassa sekä VR-lasien ja ohjaimen seuranta. Yritä sitten uudelleen.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Havaittu pituus on liian suuri, yritä uudelleen.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Havaittu pituus on liian pieni. Varmista, että seisot suorassa ja katsot eteenpäin kalibroinnin lopussa.
onboarding-user_height-calibration-error = Kalibrointi epäonnistui
onboarding-user_height-manual-tip = Kun säädät pituuttasi, kokeile eri asentoja ja katso, miten luuranko vastaa kehoasi.
onboarding-user_height-reset-warning = <b>Varoitus:</b> Tämä palauttaa mittasuhteesi perustumaan pituuteesi.
    Haluatko varmasti tehdä tämän?

## Home
home-settings = Etusivun asetukset
home-settings-close = Sulje
home-connection_group-wifi = Wi-Fi-paikantimet
home-connection_group-driver = VR-laitteet
home-connection_group-vmc = VMC-paikantimet
home-connection_group-vrc = VRChat OSC -paikantimet
home-new_trackers-count =
    { $count ->
    [one] { $count } uusi paikannin
    *[other] { $count } uutta paikanninta
    }
home-new_trackers-pill = Uusia: { $count }
home-new_trackers-add = Lisää
home-new_trackers-add_all = Lisää kaikki
home-new_trackers-adding = Yhdistetään…
home-new_trackers-ignore = Ohita, kunnes { -app-name } käynnistetään uudelleen
home-new_trackers-official_board = SlimeVR-paikannin
home-no_trackers-title = Ei yhdistettyjä paikantimia
home-no_trackers-description = Aloita yhdistämällä paikannin tai käynnistämällä olemassa olevat paikantimesi
home-no_trackers-connect = Yhdistä jäljittimet
home-no_trackers-guide = Näytä asennusopas

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Reaaliaikainen telemetria
tracker-connection-dongle_settings = Vastaanottimen asetukset
tracker-connection-collapse = Supista ryhmä
tracker-connection-expand = Laajenna ryhmä

## Trackers Still On notification
trackers_still_on-modal-title = Jäljittimet ovat vielä päällä
trackers_still_on-modal-description = Yksi tai useampi jäljitin on edelleen päällä.
    Haluatko silti poistua { -app-name }:stä?
trackers_still_on-modal-confirm = Poistu { -app-name }:stä
trackers_still_on-modal-cancel = Odota...

## Firmware tool globals
firmware_tool-next_step = Seuraava vaihe
firmware_tool-previous_step = Edellinen vaihe
firmware_tool-ok = Näyttää hyvältä
firmware_tool-retry = Yritä uudelleen
firmware_tool-select_all = Valitse kaikki paikantimet
firmware_tool-loading = Yhdistetään palvelimeen

## Firmware tool Steps
firmware_tool = DIY-laiteohjelmistotyökalu
firmware_tool-description = Mahdollistaa DIY-paikantimien määrittämisen ja laiteohjelmiston asentamisen
firmware_tool-not_available = Hups, laiteohjelmistotyökalu ei ole tällä hetkellä käytettävissä. Yritä myöhemmin uudelleen!
firmware_tool-not_compatible = Laiteohjelmistotyökalu ei ole yhteensopiva tämän palvelinversion kanssa. Päivitä palvelimesi!
firmware_tool-select_source = Valitse asennettava laiteohjelmisto
firmware_tool-select_source-description = Valitse piirilevyllesi asennettava laiteohjelmisto
firmware_tool-select_source-error = Lähteitä ei voitu ladata
firmware_tool-select_source-board_type = Piirilevyn tyyppi
firmware_tool-select_source-firmware = Laiteohjelmiston lähde
firmware_tool-select_source-version = Laiteohjelmiston Versio
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Kehitysversio
firmware_tool-select_source-latest = Uusin
firmware_tool-select_source-prerelease = Esijulkaisu
firmware_tool-select_source-not_selected = Lähdettä ei ole valittu
firmware_tool-select_source-no_boards = Tälle lähteelle ei ole saatavilla piirilevyjä
firmware_tool-select_source-no_versions = Tälle lähteelle ei ole saatavilla versioita
firmware_tool-board_defaults = Määritä piirilevysi
firmware_tool-board_defaults-description = Aseta laitteistosi nastat tai asetukset
firmware_tool-board_defaults-add = Lisää

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Poista
firmware_tool-board_defaults-reset = Palauta oletusasetukset
firmware_tool-board_defaults-error-required = Pakollinen kenttä
firmware_tool-board_defaults-error-format = Virheellinen muoto
firmware_tool-board_defaults-error-format-number = Ei ole numero
firmware_tool-flash_method_step = Asennustapa
firmware_tool-flash_method_step-description = Valitse haluamasi asennustapa
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Käytä langatonta (OTA) päivitystapaa. Paikantimesi päivittää laiteohjelmistonsa Wi-Fi-yhteyden kautta. Toimii vain jo käyttöönotetuissa paikantimissa.
firmware_tool-flash_method_step-ota-info = Käytämme Wi-Fi-tunnuksiasi paikantimen päivittämiseen ja varmistaaksemme, että kaikki toimi oikein.
    <b>Emme tallenna Wi-Fi-tunnuksiasi!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Päivitä paikantimesi USB-kaapelin avulla.
firmware_tool-flashbtn_step = Paina boot-painiketta
firmware_tool-flashbtn_step-description = Ennen seuraavaan vaiheeseen siirtymistä sinun on tehtävä muutama asia
firmware_tool-flashbtn_step-board_SLIMEVR = Sammuta paikannin, irrota kotelo (jos sellainen on), yhdistä USB-kaapeli tietokoneeseen ja noudata sitten SlimeVR-piirilevysi version mukaisia ohjeita:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Käynnistä paikannin samalla, kun oikosuljet piirilevyn yläpuolen reunasta lukien toisen suorakulmaisen FLASH-kosketuspinnan mikrokontrollerin metallisuojukseen. Paikantimen LED-valon pitäisi välähtää lyhyesti.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Käynnistä paikannin samalla, kun oikosuljet piirilevyn yläpuolella olevan pyöreän FLASH-kosketuspinnan mikrokontrollerin metallisuojukseen. Paikantimen LED-valon pitäisi välähtää lyhyesti.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Käynnistä paikannin samalla, kun pidät piirilevyn yläpuolella olevan FLASH-painikkeen painettuna. Paikantimen LED-valon pitäisi välähtää lyhyesti.
firmware_tool-flashbtn_step-board_OTHER = Ennen laiteohjelmiston asentamista sinun täytyy todennäköisesti asettaa paikannin bootloader-tilaan.
    Useimmiten tämä tarkoittaa piirilevyn boot-painikkeen painamista ennen asennusprosessin alkamista.
    Jos asennusprosessi aikakatkaistaan heti alussa, se tarkoittaa todennäköisesti, ettei paikannin ollut bootloader-tilassa.
    Katso piirilevysi asennusohjeista, miten se asetetaan bootloader-tilaan.
firmware_tool-flash_method_ota-title = Asennus Wi-Fi-yhteydellä
firmware_tool-flash_method_ota-devices = Havaitut OTA-laitteet:
firmware_tool-flash_method_ota-no_devices = OTA-päivitystä tukevia piirilevyjä ei löytynyt. Varmista, että valitsit oikean piirilevyn tyypin
firmware_tool-flash_method_serial-title = Asennus USB-kaapelilla
firmware_tool-flash_method_serial-wifi = Wi-Fi-tunnukset:
firmware_tool-flash_method_serial-devices-label = Havaitut sarjaporttilaitteet:
firmware_tool-flash_method_serial-devices-placeholder = Valitse sarjaporttilaite
firmware_tool-flash_method_serial-unknown_device = { $name } (tunnistamaton)
firmware_tool-flash_method_serial-no_devices = Yhteensopivia sarjaporttilaitteita ei havaittu. Varmista, että paikannin on kytkettynä
firmware_tool-build_step = Rakennetaan
firmware_tool-build_step-description = Laiteohjelmistoa rakennetaan, odota hetki
firmware_tool-flashing_step = Asennetaan
firmware_tool-flashing_step-description = Paikantimiisi asennetaan laiteohjelmistoa, noudata näytön ohjeita
firmware_tool-flashing_step-warning-v2 = Älä irrota tai sammuta paikanninta siirron aikana, ellei niin neuvota, sillä se voi tehdä piirilevystä käyttökelvottoman
firmware_tool-flashing_step-flash_more = Asenna lisää paikantimia
firmware_tool-flashing_step-exit = Poistu

## firmware tool build status
firmware_tool-build-QUEUED = Odotetaan rakentamista...
firmware_tool-build-CREATING_BUILD_FOLDER = Luodaan rakennuskansiota
firmware_tool-build-DOWNLOADING_SOURCE = Ladataan lähdekoodia
firmware_tool-build-EXTRACTING_SOURCE = Puretaan lähdekoodia
firmware_tool-build-BUILDING = Rakennetaan laiteohjelmistoa
firmware_tool-build-SAVING = Tallennetaan rakennustulosta
firmware_tool-build-DONE = Rakentaminen valmis
firmware_tool-build-ERROR = Laiteohjelmistoa ei voitu rakentaa

## Firmware update status
firmware_update-status-DOWNLOADING = Ladataan laiteohjelmistoa
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Sammuta paikantimesi ja käynnistä se uudelleen
firmware_update-status-AUTHENTICATING = Todennetaan MCU:n kanssa
firmware_update-status-UPLOADING = Lähetetään laiteohjelmistoa
firmware_update-status-SYNCING_WITH_MCU = Synkronoidaan MCU:n kanssa
firmware_update-status-REBOOTING = Otetaan päivitystä käyttöön
firmware_update-status-PROVISIONING = Asetetaan Wi-Fi-tunnuksia
firmware_update-status-DONE = Päivitys valmis!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Laitetta ei löytynyt
firmware_update-status-ERROR_TIMEOUT = Päivitysprosessi aikakatkaistiin
firmware_update-status-ERROR_DOWNLOAD_FAILED = Laiteohjelmistoa ei voitu ladata
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Todennus MCU:n kanssa epäonnistui
firmware_update-status-ERROR_UPLOAD_FAILED = Laiteohjelmiston lähetys epäonnistui
firmware_update-status-ERROR_PROVISIONING_FAILED = Wi-Fi-tunnusten asettaminen epäonnistui
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Päivitystapaa ei tueta
firmware_update-status-ERROR_UNKNOWN = Tuntematon virhe

## Dedicated Firmware Update Page
firmware_update-title = Laiteohjelmistopäivitys
firmware_update-devices = Saatavilla olevat laitteet
firmware_update-devices-description = Valitse paikantimet, jotka haluat päivittää uusimpaan SlimeVR-laiteohjelmistoon.
firmware_update-no_devices = Varmista, että päivitettävät paikantimet ovat PÄÄLLÄ ja yhdistetty Wi-Fi-verkkoon!
firmware_update-changelog-title = Päivitetään versioon {$version}
firmware_update-looking_for_devices = Etsitään päivitettäviä laitteita...
firmware_update-retry = Yritä uudelleen
firmware_update-update = Päivitä valitut paikantimet
firmware_update-exit = Poistu

## Tray Menu
tray_menu-show = Näytä
tray_menu-hide = Piilota
tray_menu-quit = Lopeta

## First exit modal
tray_or_exit_modal-title = Mitä sulkupainikkeen tulisi tehdä?

# Multiline text
tray_or_exit_modal-description = Valitse, suljetaanko palvelin vai pienennetäänkö se ilmoitusalueelle sulkupainiketta napsautettaessa.

    Voit muuttaa tätä myöhemmin käyttöliittymäasetuksista!
tray_or_exit_modal-radio-exit = Lopeta suljettaessa
tray_or_exit_modal-radio-tray = Pienennä ilmaisinalueelle
tray_or_exit_modal-submit = Tallenna
tray_or_exit_modal-cancel = Peruuta

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = VRChat-asetusvaroitukset
vrc_config-page-desc = Tämä sivu näyttää VRChat-asetustesi tilan sekä sen, mitkä asetukset ovat yhteensopimattomia sovelluksen { -app-name } kanssa. On erittäin suositeltavaa korjata kaikki täällä näkyvät varoitukset parhaan käyttökokemuksen saamiseksi sovelluksella { -app-name }.
vrc_config-page-help = Etkö löydä asetuksia?
vrc_config-page-help-desc = Tutustu aihetta käsittelevään <a>dokumentaatioomme!</a>
vrc_config-page-big_menu = Seuranta ja IK (Iso valikko)
vrc_config-page-big_menu-desc = IK:hon liittyvät asetukset isossa asetusvalikossa
vrc_config-page-wrist_menu = Seuranta ja IK (Rannevalikko)
vrc_config-page-wrist_menu-desc = IK:hon liittyvät asetukset pienessä asetusvalikossa (rannevalikko)
vrc_config-on = Päällä
vrc_config-off = Pois
vrc_config-setting_name = VRChat-asetuksen nimi
vrc_config-recommended_value = Suositeltu arvo
vrc_config-current_value = Nykyinen arvo
vrc_config-mute = Mykistä varoitus
vrc_config-mute-btn = Mykistä
vrc_config-unmute-btn = Poista mykistys
vrc_config-legacy_mode = Käytä vanhaa IK-laskentaa
vrc_config-disable_shoulder_tracking = Poista olkapääseuranta käytöstä
vrc_config-tracker_model = FBT-paikantimen malli
vrc_config-avatar_measurement_type = Avatarin mittaus
vrc_config-calibration_visuals = Näytä kalibroinnin apuviivat
vrc_config-user_height = Käyttäjän todellinen pituus
vrc_config-spine_mode = FBT-selkärankatila
vrc_config-spine_mode-UNKNOWN = Tuntematon
vrc_config-spine_mode-LOCK_HIP = Lukitse lantio
vrc_config-spine_mode-LOCK_HEAD = Lukitse pää
vrc_config-spine_mode-LOCK_BOTH = Lukitse molemmat
vrc_config-tracker_model-UNKNOWN = Tuntematon
vrc_config-tracker_model-AXIS = Akseli
vrc_config-tracker_model-BOX = Laatikko
vrc_config-tracker_model-SPHERE = Pallo
vrc_config-tracker_model-SYSTEM = Järjestelmä
vrc_config-avatar_measurement_type-UNKNOWN = Tuntematon
vrc_config-avatar_measurement_type-HEIGHT = Pituus
vrc_config-avatar_measurement_type-ARM_SPAN = Syliväli

## Error collection consent modal
error_collection_modal-title = Saammeko kerätä virhetietoja?
error_collection_modal-subtitle = Virhetietojen jakaminen auttaa meitä löytämään ja korjaamaan vikoja nopeammin.
error_collection_modal-change_later = Voit muuttaa tätä asetusta myöhemmin asetussivun Toiminta-osiossa.
error_collection_modal-confirm = Hyväksyn
error_collection_modal-cancel = En halua

## Crash screen
crash_screen-title = Jokin meni pieleen
crash_screen-description = Käyttöliittymä kaatui. Uudelleenlataus yleensä korjaa tilanteen. Jos ilmoitat tästä ongelmasta, liitä mukaan alla oleva virhetunnus.
crash_screen-event_id = Virhetunnus: { $id }
crash_screen-copy = Kopioi virhetunnus
crash_screen-reload = Lataa uudelleen

## Tracking checklist section
tracking_checklist = Seurannan tarkistuslista
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Seurannan tarkistuslistan asetukset
tracking_checklist-settings-close = Sulje

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Supista tarkistuslista
tracking_checklist-expand = Laajenna tarkistuslista
tracking_checklist-status-incomplete = Valmistelut kesken
tracking_checklist-status-partial =
    {$count ->
    [one] Sinulla on 1 varoitus!
    *[other] Sinulla on {$count} varoitusta!
    }
tracking_checklist-status-complete = Olet valmis käyttämään sovellusta { -app-name }!
tracking_checklist-MOUNTING_METHOD = Valitse kiinnityskalibrointitapa
tracking_checklist-MOUNTING_METHOD-desc = Valitse, miten paikantimesi kalibroidaan kehoosi kiinnitetyn asennon mukaan.
tracking_checklist-MOUNTING_METHOD-settings_desc = Näytetään, kun et ole vielä valinnut kiinnityskalibrointitapaa.
tracking_checklist-MOUNTING_CALIBRATION = Suorita kiinnityskalibrointi
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Näytetään, kun paikantimesi tarvitsevat kiinnityskalibroinnin.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Suorita jalkojen kiinnityskalibrointi
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Näytetään, kun jalkapaikantimesi tarvitsevat kiinnityksen kalibroinnin.
tracking_checklist-FULL_RESET = Suorita täysi nollaus
tracking_checklist-FULL_RESET-desc = Osa paikantimista täytyy nollata.
tracking_checklist-FULL_RESET-settings_desc = Näytetään, kun osa paikantimistasi tarvitsee täyden nollauksen.
tracking_checklist-STEAMVR_DISCONNECTED = Yhdistä SteamVR:ään
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR ei ole käynnissä, tai et ole vielä yhdistänyt VR-lasejasi SteamVR:ään.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Näytetään, kun SteamVR ei ole käynnissä tai SlimeVR-ajuria ei ladata.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = SteamVR on estänyt ajurin aiemman SteamVR-kaatumisen vuoksi.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Ajuri on poistettu käytöstä SteamVR:n asetuksissa.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Ajuria ei ole asennettu.
tracking_checklist-STEAMVR_DISCONNECTED-open = Käynnistä SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Ota ajuri käyttöön
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Ajuri on käytössä. Käynnistä SteamVR käsin. Jos se on jo käynnissä, käynnistä se uudelleen.
tracking_checklist-STEAMVR_HANDS_ENABLED = Käsipaikantimet käytössä
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Olet ottanut käyttöön SteamVR:n virtuaaliset käsipaikantimet. Tämä estää painikkeiden toiminnan SteamVR:ssä ja peleissä.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Näytetään, kun kätesi reititetään SteamVR:ään tai Monadoon tavalla, joka korvaa oikeiden ohjaintesi syötteet.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Poista ne käytöstä
tracking_checklist-STEAMVR_OSC_TRACKERS = Tarkista SteamVR- ja OSC-lähdöt
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = Yhteys SteamVR-ajuriin on muodostettu. Jos käytät vain SteamVR-jäljittimiä, poista OSC-jäljittimet käytöstä, jotta jäljittimet eivät näy VRChatissa kahteen kertaan.
tracking_checklist-STANDABLE_INSTALLED = Standable on asennettu
tracking_checklist-STANDABLE_INSTALLED-desc = Standable aiheuttaa usein seurantaongelmia käytettäessä yhdessä sovelluksen { -app-name } kanssa. Standable kannattaa poistaa kokonaan Steamista ongelmien välttämiseksi.
    Sinun täytyy sulkea SteamVR ennen kuin poistat Standablen asennuksen Steamissa.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Näytetään, kun Standable on asennettu, sillä se aiheuttaa usein seurantaongelmia sovelluksen { -app-name } kanssa.
tracking_checklist-TRACKERS_REST_CALIBRATION = Kalibroi paikantimesi
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Et ole suorittanut paikantimien kalibrointia. Anna paikantimiesi (korostettu keltaisella) levätä vakaalla alustalla muutaman sekunnin ajan.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Näytetään, kun paikantimiesi täytyy vielä levätä vakaalla alustalla kalibrointia varten.
tracking_checklist-TRACKER_ERROR = Virhetilassa olevat paikantimet
tracking_checklist-TRACKER_ERROR-desc = Joissakin paikantimissasi on virhe. Käynnistä keltaisella korostetut paikantimet uudelleen.
tracking_checklist-TRACKER_ERROR-settings_desc = Näytetään, kun paikannin ilmoittaa virheestä ja täytyy käynnistää uudelleen.
tracking_checklist-VRCHAT_SETTINGS = Määritä VRChat-asetukset
tracking_checklist-VRCHAT_SETTINGS-desc = VRChat-asetuksesi on määritetty väärin! Tämä voi heikentää seurantaa.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Näytetään, kun VRChat-asetuksesi voivat heikentää seurantaa.
tracking_checklist-VRCHAT_SETTINGS-open = Siirry VRChat-varoituksiin
tracking_checklist-UNASSIGNED_HMD = VR-laseja ei ole määritetty päähän
tracking_checklist-UNASSIGNED_HMD-desc = VR-lasit tulisi määrittää pään paikantimeksi.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Näytetään, kun VR-lasejasi ei ole määritetty päähän.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Vaihda verkkoprofiilia
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Verkkoprofiilisi on tällä hetkellä asetettu julkiseksi ({ $adapters }).
    Tätä ei suositella, jotta { -app-name } toimisi oikein.
    <PublicFixLink>Katso korjausohjeet täältä.</PublicFixLink>
    *[other] Osa verkkosovittimistasi on asetettu julkisiksi:
    { $adapters }
    Tätä ei suositella, jotta { -app-name } toimisi oikein.
    <PublicFixLink>Katso korjausohjeet täältä.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Avaa Ohjauspaneeli
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Näytetään, kun verkkosovitin on asetettu julkiseksi, mikä voi estää paikantimien yhdistämisen.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Määritä jatkuva kalibrointi
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Ota jatkuva kalibrointi käyttöön vähentääksesi 6-akselisten IMU-jäljittimien vaakasuunnan ajautumista
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Näytetään, kun jatkuva kalibrointi ei ole käytössä.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Avaa jatkuvan kalibroinnin asetukset
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Ota VRChat OSC -seurantadata käyttöön
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat on yhdistetty, mutta se ei lähetä takaisin pään ja käsien seurantadataa. Ota OSC-seurantadatan kytkin käyttöön VRChatin asetuksista. <OscTrackingLink>Katso käyttöönotto-ohjeet.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Näytetään, kun VRChat on yhdistetty, mutta ei lähetä takaisin pään ja käsien seurantadataa.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Siirry VRChat OSC -asetuksiin
tracking_checklist-ignore = Ohita
preview-recenter_mocap = Keskitä Mocap-tila
preview-disable_render = Poista renderöinti käytöstä
preview-disabled_render = Renderöinti poistettu käytöstä
preview-render_mode = Vaihda renderöintitilaa
preview-reset_camera = Nollaa kamera
preview-tracking = Seurannan 3D-esikatselu
preview-camera_controls = Kierrä näkymää nuolinäppäimillä ja siirrä sitä pitämällä vaihtonäppäintä painettuna samalla. Lähennä ja loitonna plus- ja miinusnäppäimillä. Palauta kamera Home-näppäimellä.
toolbar-mounting_calibration = Asennuksen Nollaus
toolbar-mounting_calibration-pick_method = Valitse kiinnitystapa
toolbar-mounting_calibration-default = Vartalo
toolbar-mounting_calibration-feet = Jalat
toolbar-mounting_calibration-toes = Varpaat
toolbar-mounting_calibration-fingers = Sormet
toolbar-drift_reset = Ryöminnän nollaus
toolbar-assigned_trackers =
    { $count ->
    [one] { $count } paikannin määritetty
    *[other] { $count } paikanninta määritetty
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] { $count } paikannin määrittämättä
    *[other] { $count } paikanninta määrittämättä
    }

## Native app
titlebar-restore = Palauta ikkuna
navbar-checklist = Tarkistuslista
navbar-more = Lisää
navbar-vr_mode = VR-tila
sidebar-skeleton = 3D-luuranko
sidebar-skeleton-unavailable = Luurangon esikatselu ei ole käytettävissä
sidebar-resize = Muuta oikean paneelin kokoa
settings-sidebar-resize = Muuta asetusvalikon kokoa
proportions-preview-resize = Muuta 3D-esikatselun kokoa
sidebar-hide = Piilota oikea paneeli
sidebar-show = Näytä oikea paneeli
bvh-save_path = BVH-tiedostopolku
home-connection_group-hid = HID-paikantimet
home-connection_group-dongle = Vastaanotin #{ $id }
home-no_assigned_trackers-title = Ei määritettyjä paikantimia
home-no_assigned_trackers-description = Määritä paikantimesi, jotta ne näkyvät tässä luettelossa.
tracker-table-column-signal = Viive / Signaali
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Ei viimeaikaista radiotelemetriaa
tracker-continuous_calibration-locked = Jatkuva kalibrointi lukittu
tracking_checklist-FIRMWARE_UPDATE = Päivitä paikantimen laiteohjelmisto

## Native settings
settings-section-select = Asetusosio
settings-host-feature_unavailable = { $feature } ei ole käytettävissä tällä laitteella.
settings-host-service_unavailable = Tämä laite ei tarjoa asetuspalvelua.
settings-profiles-active_badge = Aktiivinen
settings-profiles-no_active = Ei aktiivista profiilia
settings-interface-behavior-start_on_boot = Käynnistä kirjautuessani sisään
settings-interface-behavior-performance = Suorituskyky
settings-interface-behavior-fast_mode = Nopea tila
settings-interface-behavior-fast_mode-description = Päivitä reaaliaikainen käyttöliittymä useammin.
settings-home-trackers = Näytä paikantimet
settings-home-trackers-assigned = Määritetyt paikantimet
settings-home-trackers-all = Kaikki paikantimet
settings-keybinds-delay_ms = Viive (millisekuntia)
settings-keybinds-edit = Muokkaa
settings-keybinds-empty = Pikanäppäintoimintoja ei ole rekisteröity.
settings-keybinds-record = Nauhoita pikanäppäin
settings-keybinds-unbound = Ei määritetty
settings-tracking-filtering-description = Tasapainota värinän vähentäminen ja seurantaviive.
settings-tracking-position_constraints = Sijainti ja rajoitteet
settings-trackers-calibration_group = Magnetometri ja kalibrointi
settings-trackers-calibration_mode = Kalibrointitila
settings-trackers-drift_compensation = Ryöminnän kompensointi
settings-value-seconds = { $label } (sekuntia)
settings-resets-delays = Nollausviiveet
settings-resets-delays-description = Aika asettua asentoon ennen jokaista nollausta.
settings-resets-tap = Nollaus napauttamalla
settings-resets-tap-description = Ota nollauseleet käyttöön tuetuissa paikantimissa.
settings-routing-cell-fixed = Kiinteä
settings-routing-cell-na = Ei sov.
settings-routing-output-driver_short = Ajuri
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Lähetä pää
settings-osc-vrchat-send_toes = Lähetä varpaat
settings-osc-vrchat-use_oscquery = Etsi OSCQueryn avulla
settings-osc-vmc-avatar-pick = Valitse avatar (.vrm tai .glb)…
settings-osc-vmc-avatar-clear = Tyhjennä avatar
settings-osc-vmc-avatar-none = VRM-avataria ei ole ladattu
vrc_config-badge-matches = Täsmää
vrc_config-badge-muted = Hiljennetty
vrc_config-badge-review = Tarkista
vrc_config-empty = Ei tarkistettavia asetuksia.
settings-serial-auto = Automaattinen
settings-serial-baud = { $baud } baudia
settings-serial-connect_tracker = Yhdistä paikannin USB-kaapelilla ja valitse sen sarjaportti.
settings-serial-connection_failed = Sarjayhteys epäonnistui
settings-serial-device_disconnected = Valitun paikantimen yhteys katkesi.
settings-serial-device_info = Laitetiedot
settings-serial-factory_reset-confirm = Palautetaanko paikantimen { $tracker } tehdasasetukset?
settings-serial-factory_reset-loss = Paikantimen Wi-Fi-tunnukset ja kalibrointi poistetaan.
settings-serial-unavailable = Tämä laite ei tarjoa sarjakonsolia.
settings-serial-waiting_output = Odotetaan sarjaportin tulostetta.
settings-logs-level-all = Kaikki tasot
settings-logs-level-trace = Jäljitys
settings-logs-matches_empty = Yksikään lokimerkintä ei vastaa valittua tasoa.
settings-logs-unavailable = Lokien suoratoisto ei ole käytettävissä tällä laitteella.
settings-config-title = Määritykset
settings-config-description = Tarkastele nykyisiä määrityksiä tai avaa niiden tiedostot sisältävä kansio.
settings-config-inspect = Näytä raaka JSON
settings-config-refresh = Päivitä raaka JSON
settings-config-hide = Piilota JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Näytä { -app-name }
tray-quit = Lopeta { -app-name }
tray-tooltip = { -app-name }-palvelin
exit_warning-title = Paikantimia on vielä yhdistettynä
exit_warning-description =
    { $count ->
    [one] 1 paikannin on tällä hetkellä yhdistettynä. Sovelluksen { -app-name } sulkeminen lopettaa seurannan.
    *[other] { $count } paikanninta on tällä hetkellä yhdistettynä. Sovelluksen { -app-name } sulkeminen lopettaa seurannan.
    }
exit_warning-confirm = Lopeta silti
exit_warning-minimize = Pienennä ilmoitusalueelle
exit_warning-cancel = Peruuta
exit_warning-disable = Älä varoita uudelleen, kun paikantimia on yhdistettynä
settings-continuous_calibration-unavailable = Ei käytettävissä
settings-continuous_calibration-use_pose = Käytä asentoa
settings-continuous_calibration-reset_pose = Nollaa asento
settings-continuous_calibration-hide_poses = Piilota lepoasentovaihtoehdot
settings-continuous_calibration-loading = Ladataan jatkuvan kalibroinnin asetuksia…
settings-continuous_calibration-settings_unavailable = Jatkuvan kalibroinnin asetukset eivät ole käytettävissä.
settings-continuous_calibration-save_error = Jatkuvan kalibroinnin asetuksia ei voitu tallentaa.
settings-continuous_calibration-debug-report = Diagnostiikkaraportti
settings-continuous_calibration-debug-copied = Kopioitu
settings-continuous_calibration-debug-copy_requested = Kopiointia pyydetty
settings-continuous_calibration-debug-copy_failed = Kopiointi epäonnistui. Valitse raportti kopioidaksesi sen manuaalisesti.
settings-continuous_calibration-debug-no_corrections = Paikantimien korjauksia ei ole raportoitu.
settings-continuous_calibration-recorder-get_into_position = Asetu asentoon
settings-continuous_calibration-recorder-cancelled = Asennon tallennus peruutettiin.
settings-continuous_calibration-recorder-unavailable = Asennon tallennus ei ole käytettävissä.
settings-continuous_calibration-recorder-already_running = Asennon tallennus on jo käynnissä.
settings-continuous_calibration-recorder-start_error = Asennon tallennusta ei voitu aloittaa.
settings-continuous_calibration-recorder-cancel_error = Asennon tallennusta ei voitu peruuttaa.
tracking_checklist-checking = Tarkistetaan seuranta-asetuksia…
tracking_checklist-status-checking = Tarkistetaan
tracking_checklist-status-clear = Ei vaadi toimia
tracking_checklist-status-required = Vaadittu
tracking_checklist-status-blocked = Aiempi vaihe estää tämän
tracking_checklist-status-warning = Suositeltu
tracking_checklist-muted_session = Hiljennetty täksi istunnoksi
tracking_checklist-muted_permanent = Hiljennetty pysyvästi
tracking_checklist-mute_session = Hiljennä täksi istunnoksi
tracking_checklist-mute_permanent = Hiljennä pysyvästi
tracking_checklist-muted_steps = Hiljennetyt vaiheet ({ $count })
tracking_checklist-muted_empty = Ei hiljennettyjä vaiheita.
tracking_checklist-permanent_unavailable = Pysyvät hiljennykset eivät ole käytettävissä. Istuntokohtaiset hiljennykset ovat voimassa istunnon loppuun asti.
tracking_checklist-error-open_network = Verkkoasetuksia ei voitu avata.
tracking_checklist-error-run_action = Tätä toimintoa ei voitu suorittaa.
tracking_checklist-error-save_mute = Tämän tarkistuslistan hiljennyksen tallentaminen epäonnistui.
vr_mode-unavailable_count = Ei käytettävissä: { $count }
vr_mode-status_summary = Paikantimien tilayhteenveto
onboarding-assign_trackers-update_error = Paikantimien määrityksiä ei voitu päivittää.
onboarding-assign_trackers-stale = Seurain tai aktiivinen profiili muuttui. Valitse seurain uudelleen.
onboarding-assign_trackers-replace_title = Korvataanko kohtaan { $part } määritetty seurain?
onboarding-assign_trackers-replace_desc = Seuraimen { $tracker } määritys poistetaan.
onboarding-assign_trackers-replace_confirm = Korvaa seurain
onboarding-assign_trackers-changed = Määritetty seurain muuttui. Valitse kehonosa uudelleen.
onboarding-assign_trackers-reset_desc = Kaikkien määritettyjen seurainten määritys poistetaan.
onboarding-save_error = Asetuksia ei voitu tallentaa. Yritä uudelleen.
onboarding-confirm_error = Asetusten vahvistusta ei voitu avata.
onboarding-wifi-unavailable = Wi-Fi-määritys USB:n kautta ei ole käytettävissä tässä istunnossa.
onboarding-wifi-generic_error = Seurainta ei voitu määrittää USB:n kautta.
onboarding-wifi-password_min = Anna vähintään 8 tavua tai jätä salasana tyhjäksi avointa verkkoa varten.
calibration-unit-metric = Metrinen (cm)
calibration-unit-imperial = Brittiläinen (ft, in)
calibration-height-measure_vr = Mittaa VR:ssä
calibration-height-measured = Pituus mitattu ja otettu käyttöön.
calibration-height-no_progress = Pituuskalibrointi pyydettiin. Reaaliaikaista edistymistä ei ole ilmoitettu.
calibration-height-manual = Syötä pituus käsin
calibration-height-feet = Jalat
calibration-height-inches = Tuumat
calibration-height-cm = Senttimetrit
calibration-height-apply = Käytä pituutta
calibration-height-unavailable = Syötetyn pituuden käyttäminen ei ole käytettävissä tässä istunnossa.
calibration-height-devices_required = Jos haluat mitata pituutesi VR:ssä, yhdistä VR-lasit ja vähintään yksi sijainnin seurantaa tukeva ohjain.
calibration-height-replace_title = Korvataanko mukautetut kehon mittasuhteet?
calibration-height-replace_desc = Pituuden mukaan skaalaaminen korvaa mukautetut luupituutesi pituuteen perustuvilla mittasuhteilla.
calibration-height-replace_confirm = Korvaa mittasuhteet
calibration-height-apply_error = Pituutta ei voitu ottaa käyttöön.
calibration-height-start_error = Pituuskalibrointia ei voitu aloittaa.
calibration-height-cancel_error = Pituuskalibrointia ei voitu peruuttaa.
calibration-height-standing = Pituus seistessä
calibration-height-eye = Silmien korkeus seistessä
calibration-height-estimated = Arvioitu
calibration-height-manual_source = Syötetty käsin
calibration-height-measured_source = Mitattu VR:ssä
calibration-height-unknown = Lähde tuntematon
calibration-height-from_skeleton = Luurangosta
calibration-height-tip = Muutokset tallentuvat automaattisesti. Luiden pituudet säilyvät ennallaan, kunnes skaalaat luurangon uudelleen.
calibration-height-clear = Tyhjennä seisomapituus
calibration-height-save = Tallenna näytetty arvo
calibration-height-scale_standing = Skaalaa seisomapituuden mukaan
calibration-height-scale_eye = Skaalaa silmien korkeuden mukaan
calibration-height-scale_warning = Luiden pituudet lasketaan uudelleen seisomapituutesi perusteella. Mitatut ja käsin syötetyt silmien korkeudet säilyvät ennallaan.
calibration-height-reset_title = Palautetaanko luiden pituudet?
calibration-height-eye_saved = Silmien korkeus mitattu. Luiden pituudet säilyivät ennallaan.
calibration-height-skeleton = Luurangon korkeus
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
calibration-height-adopt_skeleton_eye = Käytä luurangon silmien korkeutta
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
calibration-autobone-keep_skeleton = Säilytä luurangon korkeus
calibration-autobone-keep_desc = Poista tämä käytöstä, jos haluat arvioida silmien korkeuden liikkeen perusteella. Seisomapituutesi ei muutu.
calibration-autobone-eye_updated = Kun otat muutokset käyttöön, silmien arvioiduksi korkeudeksi tallentuu { $heightCm } cm.
calibration-autobone-eye_fallback = Liikettä ei ollut riittävästi silmien korkeuden arviointiin, joten korkeus säilyi ennallaan.
calibration-proportions-grouped = Ryhmitelty / suhteet
calibration-proportions-precise = Tarkat pituudet
calibration-proportions-adjust_ratios = Säädä suhteita: { $group }
calibration-proportions-ratios_desc = Suhteen muuttaminen jakaa ryhmän muut pituudet uudelleen muuttamatta ryhmän kokonaispituutta.
calibration-proportions-reset_title = Nollataanko kehon mittasuhteet?
calibration-proportions-reset_desc = Mukautetut luupituutesi korvataan määritetyn pituutesi mukaisilla oletusarvoilla.
calibration-proportions-reset_button = Palauta oletusarvot…
calibration-proportions-import = Tuo JSON…
calibration-proportions-export = Vie JSON…
calibration-proportions-empty = Aktiiviselle profiilille ei ole ilmoitettu kehon mittoja.
calibration-proportions-grouped_hint = Säädä ryhmän kokonaispituutta tai sitä, miten sen yksittäiset osat jakautuvat.
calibration-proportions-precise_hint = Syötä yksittäiset mitat senttimetreinä.
calibration-proportions-editing_unavailable = Mittojen muokkaus ei ole käytettävissä tässä istunnossa.
calibration-proportions-save_error = Tätä mittaa ei voitu tallentaa.
calibration-proportions-reset_error = Kehon mittasuhteita ei voitu nollata.
calibration-proportions-import_error = Tiedostoa body-proportions.json ei voitu tuoda.
calibration-proportions-export_error = Tiedostoa body-proportions.json ei voitu viedä.
calibration-proportions-export_title = Vie kehon mittasuhteet
calibration-proportions-export_format = Vientimuoto
calibration-proportions-export_format_current = Nykyinen luuranko
calibration-proportions-export_format_v21 = v21 (vanha)
calibration-proportions-export_saved = Tallennettu kohteeseen { $path }.
calibration-proportions-import_applied = Kehon mittasuhteet otettu käyttöön.
calibration-proportions-import_converted = Kehon mittasuhteet muunnettiin ja otettiin käyttöön. Vanhoille pään, ohjainten ja seurantalaitteiden siirtymille ei ole vastineita, joten käytetään nykyisen luurangon geometriaa.
calibration-proportions-export_v21_note = v21 yhdistää vyötärön osat ja nilkan korkeuden vanhoihin pituuksiin. Erilliset vyötärön suhteet ja nilkan kiertopisteet eivät säily.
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
calibration-autobone-unavailable_desc = Vaiheen 1 palvelinuudistuksen yhteensopivuuskerros voi ilmoittaa AutoBone-ominaisuuden saatavuuden, mutta se ei suorita AutoBone-kalibrointia. Asentojen tallennus ja täysi monivaiheinen optimointi on suunniteltu vaiheeseen 2.
calibration-autobone-alternative = Skaalaa luuranko pituutesi mukaan tai säädä yksittäisiä mittoja käsin.
calibration-autobone-scaled = Skaalatut mittasuhteet
calibration-autobone-readiness-title = Paikantimien valmius
calibration-autobone-intro = Jos polvet osoittavat väärään suuntaan, kalibroi ensin kiinnitys. Väärä pituus voi vääristää arvioita.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Kaikki vaaditut paikantimet lähettävät tietoja ja ovat valmiina tallennukseen.
calibration-autobone-readiness-not_ready = AutoBone edellyttää aktiivisia VR-laseja tai pään paikanninta (Ajuri / OSC), keskivartalon paikanninta sekä molempien puolten reisi- ja sääripaikantimia. VMC-luurankoja ei tueta.
calibration-autobone-readiness-head_pos = Pään sijainti
calibration-autobone-readiness-head_rot = Pään kierto
calibration-autobone-readiness-torso = Keskivartalon paikannin
calibration-autobone-readiness-legs = Reidet ja sääret
calibration-autobone-readiness-paused = Jatka seurantaa ennen AutoBonen käynnistämistä.
calibration-autobone-readiness-busy = Odota ensin pituus- tai kiinnityskalibroinnin valmistumista.
calibration-autobone-preserve_height-label = Säilytä nykyinen seisomapituus
calibration-autobone-preserve_height-desc = Pidä määrittämäsi pituus oletusarvoisesti kiinteänä. Poista käytöstä, jotta AutoBone voi arvioida myös pituuden, kun tallennettu liike rajaa sen riittävän tarkasti.
calibration-autobone-guide-title = Tallennusvaiheet (40 sekuntia)
calibration-autobone-guide-step_1 = 1. Seiso suorassa ja katso suoraan eteenpäin 4 sekunnin ajan.
calibration-autobone-guide-step_2 = 2. Pidä molemmat jalkapohjat lattiassa. Kyykisty kevyesti, kurota vuorotellen kumpaakin polvea kohti ja kyykisty uudelleen.
calibration-autobone-guide-step_3 = 3. Palaa alkuasentoon ja pysy paikallasi, kunnes aika loppuu.
calibration-autobone-start = Aloita tallennus
calibration-autobone-recording-title = Tallennetaan liikettä
calibration-autobone-cue-timer = Jäljellä { $seconds } s
calibration-autobone-recording-knees = Kyykisty kahdesti niin alas kuin tuntuu mukavalta. Nouse kummankin kyykyn jälkeen seisomaan.
calibration-autobone-recording-left = Käänny hieman vasemmalle ja kurota vasenta polvea kohti. Nouse takaisin pystyyn.
calibration-autobone-recording-right = Käänny hieman oikealle ja kurota oikeaa polvea kohti. Nouse takaisin pystyyn.
calibration-autobone-recording-lower = Laske lantiota hieman alemmas, jos se tuntuu hyvältä, ja nouse suoraksi.
calibration-autobone-recording-repeat = Tee vielä kaksi kevyttä kyykkyä. Pidä kantapäät lattiassa.
calibration-autobone-recording-return = Palaa nyt alkuasentoon. Pysy paikallasi, vaikka lopettaisit etuajassa.
calibration-autobone-recording-phase-startNeutral = Seiso suorassa ja katso suoraan eteenpäin.
calibration-autobone-recording-phase-endNeutral = Palaa perusasentoon ja pysy paikallasi…
calibration-autobone-recording-timer = { $elapsed } / { $total } s
calibration-autobone-recording-frames = { $frames } synkronoitua kehystä
calibration-autobone-recording-coverage = Pään ΔY { $hmdCm } cm · Polven koukistus { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Lopeta ajoissa
calibration-autobone-processing-title = Optimoidaan kehon mittasuhteita
calibration-autobone-processing-step = Iteraatio { $step } / { $total } · Nilkan RMS { $rmsCm } cm
calibration-autobone-review-title = Tarkista AutoBone-arviot
calibration-autobone-review-weak = Osa pituuksista perustuu tyypillisiin mittasuhteisiin tai on raja-arvossa. Jos ne näyttävät vääriltä, tarkista pituus ja kiinnitys ja tallenna uudelleen.
calibration-autobone-review-subtitle = Vähäisempi jalkojen liukuminen tarkoittaa parempaa sopivuutta tähän tallenteeseen. Tarkista pituudet ennen käyttöä. Profiilisi ei ole muuttunut.
calibration-autobone-review-contact = Nilkkojen arvioidut sijainnit vaihtelivat. Jos jalkasi pysyivät paikoillaan, tarkista uudet pituudet ja ota ne käyttöön. Jos otit askeleen, tallenna uudelleen.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Puhtaan FK-laskennan jalan liukuma (tämä tallenne)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Arvioitu nilkan siirtymä (kiinteän nilkkakorkeuden malli)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Tallenteen kattavuus
calibration-autobone-metric-samples-value = { $usable } / { $total } kehystä · { $bands } selkärankavyöhykettä
calibration-autobone-height-updated = Arvioitu seisomapituus: { $heightCm } cm (tallennetaan käyttöön otettaessa).
calibration-autobone-height-fallback = Seisomapituus pidettiin ennallaan, koska tämä tallenne ei rajannut silmien korkeutta riittävän tarkasti.
calibration-autobone-support-dataDriven = Datapohjainen
calibration-autobone-support-bandCoupled = Vyöhykekytketty
calibration-autobone-support-priorGuided = Prioriohjattu
calibration-autobone-support-clamped = Rajattu
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Ota mittasuhteet käyttöön
calibration-autobone-redo = Tallenna uudelleen
calibration-autobone-discard = Hylkää
calibration-autobone-applied = AutoBone-mittasuhteet otettiin käyttöön profiilissasi.
calibration-autobone-retry = Yritä uudelleen
calibration-autobone-dismiss = Sulje
calibration-autobone-action_error = AutoBone-toimintoa ei voitu suorittaa loppuun.
calibration-autobone-failure-title = AutoBonea ei voitu suorittaa loppuun
calibration-autobone-failure-WorkerUnavailable = AutoBonen taustaprosessi ei ole käytettävissä.
calibration-autobone-failure-MissingTrackers = Vaaditut pään, keskivartalon tai jalkojen paikantimet lopettivat tietojen lähetyksen tallennuksen aikana.
calibration-autobone-failure-InterruptedByReset = Tallennus keskeytyi luurangon nollauksen vuoksi.
calibration-autobone-failure-InterruptedByPause = Tallennus keskeytyi, koska seuranta keskeytettiin.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone keskeytyi, koska profiilin asetukset tai paikantimien roolit muuttuivat.
calibration-autobone-failure-SourceChanged = Yhden tai useamman paikantimen lähde vaihtui tai yhdistyi uudelleen tallennuksen aikana.
calibration-autobone-failure-HmdTrackingUnstable = Lasien seuranta hyppäsi odottamattomasti; tarkista seurannan vakaus ja yritä uudelleen.
calibration-autobone-failure-InsufficientData = Synkronoituja kehyksiä ei saatu tallennettua riittävästi.
calibration-autobone-failure-InsufficientMovement = Kyykky-, polvikoukistus- tai keskivartalon liikettä ei havaittu riittävästi.
calibration-autobone-failure-HighResidual = Uudet pituudet eivät parantaneet mallin sopivuutta tallenteeseen riittävästi. Tarkista antamasi pituus ja hihnojen kiinnitys.
calibration-autobone-failure-FkRegression = Laskelmien mukaan jalat liukuisivat uusilla pituuksilla enemmän. Tarkista antamasi pituus ja hihnojen kiinnitys.
calibration-autobone-failure-InfeasibleBounds = Tallennettu geometria oli ristiriidassa luiden fyysisten rajojen kanssa.
calibration-autobone-failure-NumericalFailure = Optimoinnissa ilmeni epävakaita numeerisia arvoja.
calibration-autobone-failure-Cancelled = AutoBone-kalibrointi peruttiin.
calibration-autobone-failure-WorkerFailed = AutoBonen taustaprosessi epäonnistui odottamattomasti.
calibration-mounting-blocker-full_reset = Seiso suorassa, katso suoraan eteenpäin ja tee täysi nollaus ennen kiinnityskalibroinnin aloittamista.
calibration-mounting-blocker-no_trackers = Yhdistä ja määritä vähintään yksi aktiivinen seurain ennen kiinnityksen kalibrointia.
calibration-mounting-blocker-positional_head = Askelkiinnitys edellyttää VR-laseja tai pääseurainta, jossa on sijainninseuranta.
calibration-mounting-auto_hint = Käynnistä ajastin ja pidä asento, kunnes lähtölaskenta päättyy.
calibration-mounting-fingers = Pidä ranteet suorina ja ojenna sormet kyynärvarsien suuntaisesti.
calibration-mounting-toes = Pidä varpaat suorina lattiaa vasten. Älä kipristä niitä.
glove_calibration-title = Käsineiden kalibrointi
glove_calibration-prepare = Tee ensin täysinollaus ja kalibroi sormiseurainten kiinnitys. Molemmat vaiheet koskevat kaikkia seurattavia käsiä.
glove_calibration-trackers = Yhdistä ranneseurain ja vähintään yksi saman käden sormiseurain. Tarkista seurainten määritykset ja seurannan tila.
glove_calibration-open-hint = 1/2. Avaa kädet ja suorista sormet. Pidä kädet paikallaan, kunnes lähtölaskenta päättyy.
glove_calibration-open = Tallenna avoimien käsien asento
glove_calibration-fist-hint = 2/2. Purista kädet nyrkkiin ja pidä ne nyrkissä, kunnes lähtölaskenta päättyy. Kalibrointi tallentuu silloin.
glove_calibration-fist = Tallenna nyrkkien asento ja kalibrointi
glove_calibration-clear-hint = Poistetaanko molempien käsien tallennettu käsinekalibrointi tästä profiilista? Molemmat asennot on tallennettava uudelleen.
glove_calibration-clear = Poista kalibrointi
glove_calibration-cleared = Käsinekalibrointi poistettu.
glove_calibration-saved = Käsinekalibrointi otettu käyttöön. Tilapäiset seuraimet säilyttävät sen vain tämän istunnon ajan.
glove_calibration-recapture = Tallenna avoimien käsien asento uudelleen. Käytä samoja seuraimia kummassakin asennossa.
glove_calibration-bend = Sormet eivät taipuneet tarpeeksi. Purista kädet tiukemmin nyrkkiin ja yritä uudelleen.
calibration-mounting-front = Edestä
calibration-mounting-side = Sivulta
calibration-mounting-feet_detail = Jalkaterät läheltä
calibration-mounting-alignment = Katso suoraan eteenpäin. Pidä jalkaterät lantion leveydellä ja polvet yhtä kaukana toisistaan. Suuntaa polvet samaan suuntaan kuin varpaat.
calibration-mounting-live = Oma asento
calibration-mounting-step_hint = Seiso paikallasi ja katso eteenpäin ennen aloittamista. Ota yksi askel suoraan eteenpäin, pysähdy ja pysy paikallasi, kun seurainten suunnat lasketaan.
calibration-mounting-step_start = Aloita askelkiinnitys
calibration-mounting-step_canceled = Askelkiinnitys peruutettu.
calibration-mounting-step_no_progress = Askelkiinnitys pyydettiin. Reaaliaikaista edistymistä ei ole ilmoitettu.
calibration-mounting-manual-no_orientation = Suuntaa ei ole ilmoitettu
calibration-mounting-manual-hint = Käytä nuolinäppäimiä, kun suunta on kohdistettuna, tai syötä mukautettu kulma.
calibration-mounting-manual-gamepad_hint = Valitse suunta nuolinäppäimillä tai ristiohjaimella. Ota käyttöön vahvistamalla.
calibration-mounting-manual-custom_yaw = Mukautettu yaw-kulma (astetta)
calibration-mounting-manual-apply = Käytä suuntaa
calibration-mounting-manual-keep = Säilytä tämä suunta asento- ja askelkalibroinnissa
calibration-mounting-manual-fixed = Suunta lukittu
calibration-mounting-manual-unfixed = Ei lukittu
calibration-mounting-manual-fixed_hint = Asento- ja askelkalibrointi ohittavat tämän seuraimen.
calibration-mounting-manual-unfixed_hint = Asento- tai askelkalibrointi voi päivittää tämän suunnan.
calibration-mounting-manual-assign_first = Määritä tämä seurain ensin kehonosaan muokataksesi asennusta.
calibration-mounting-manual-lock_current = Lukitse nykyinen suunta
calibration-mounting-manual-unlock = Vapauta lukittu suunta
calibration-mounting-manual-unavailable = Kiinnityssuunnan muutokset eivät ole käytettävissä tässä istunnossa.
calibration-mounting-manual-save_error = Kiinnityssuuntaa ei voitu tallentaa.
calibration-mounting-select_error = Kiinnitystapaa ei voitu valita.
tracker-detail-unavailable = Seurain ei ole enää käytettävissä
tracker-detail-hardware_radio = Laitteisto ja radio
tracker-detail-voltage = Akun jännite
tracker-detail-charging = Latautuu
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Ota ensin magnetometri käyttöön Seurain-asetuksissa.
tracker-detail-save_offset = Tallenna siirtymä
tracker-detail-forget_unavailable = Wi-Fi-laitteiden unohtaminen ei ole käytettävissä.
tracker-detail-extra_unavailable = Seuraimen lisäsäätimet eivät ole käytettävissä.
tracker-detail-info_error = Seuraimen tietoja ei voitu ladata.
tracker-detail-telemetry_error = Seuraimen telemetriaa ei voitu ladata.
dongle-detail-unavailable = Sovitin ei ole enää käytettävissä
dongle-detail-save_name = Tallenna nimi
dongle-detail-rename_unavailable = Tämän sovittimen uudelleennimeäminen ei ole käytettävissä.
dongle-detail-info_error = Sovittimen tietoja ei voitu ladata.
dongle-detail-paired_unavailable = Paritettujen seurainten tiedot eivät ole käytettävissä.
dongle-detail-telemetry_error = Vastaanottimen telemetriaa ei voitu ladata.
dongle-detail-tracker_details = Seuraimen tiedot
firmware-update-title = Laiteohjelmistopäivitys
firmware-update-description = Päivitä yhteensopivat seuraimet Wi-Fi:n tai USB:n kautta. Pidä niissä virta päällä ja yhteys kytkettynä, kunnes päivitys on valmis.
firmware-update-unavailable = Laiteohjelmistopäivitykset eivät ole käytettävissä tällä laitteella.
firmware-update-available = Saatavilla olevat päivitykset
firmware-update-checking = Tarkistetaan yhteensopivia julkaisuja yhdistetyille seuraimille…
firmware-update-none = Yhdistetyille seuraimille ei ole saatavilla yhteensopivia päivityksiä.
firmware-update-local_file = Valitse paikallinen laiteohjelmisto (.bin)…
firmware-update-local_selected = Valittu tiedosto: { $name }
firmware-update-unknown_version = Tuntematon versio
firmware-update-version_change = { $current } → { $available }
firmware-update-queue_selected = Lisää valitut päivitykset jonoon
firmware-update-queue_title = Päivitysjono
firmware-update-retry = Yritä uudelleen
firmware-transport-ota = ESP OTA (TCP-portti { $port })
firmware-transport-serial = Sarjaportti ({ $port })
firmware-stage-queued = Jonossa
firmware-stage-downloading = Ladataan laiteohjelmistoa
firmware-stage-connecting = Yhdistetään
firmware-stage-authenticating = Todennetaan
firmware-stage-waiting-for-bootloader = Odotetaan käynnistyslatainta
firmware-stage-uploading = Lähetetään
firmware-stage-verifying = Tarkistetaan laiteohjelmistoa
firmware-stage-rebooting = Käynnistetään seurainta uudelleen
firmware-stage-provisioning = Määritetään Wi-Fi-yhteyttä
firmware-stage-complete = Valmis
firmware-stage-failed = Epäonnistui
firmware-tool-intro = Käännä tai valitse laiteohjelmisto seuraimen piirilevylle ja IMU-anturille ja asenna se tuetun yhteyden kautta.
firmware-tool-unavailable = Laiteohjelmiston kääntäminen ja asentaminen eivät ole käytettävissä tällä laitteella.
firmware-tool-step-configure = Määritä
firmware-tool-step-build = Käännä
firmware-tool-step-target = Valitse laite
firmware-tool-step-flash = Asenna
firmware-tool-current = (nykyinen)
firmware-tool-board_imu = Piirilevy ja IMU
firmware-tool-loading_sources = Ladataan laiteohjelmistolähteitä…
firmware-tool-reload_sources = Lataa laiteohjelmistolähteet uudelleen
firmware-tool-no_sources = Laiteohjelmistolähteitä ei ole saatavilla.
firmware-tool-choose_source = Valitse laiteohjelmistolähde
firmware-tool-choose_board = Valitse piirilevy
firmware-tool-choose_imu = Valitse IMU
firmware-tool-build_button = Käännä laiteohjelmisto
firmware-tool-select_local_bin = Valitse paikallinen .bin-tiedosto…
firmware-tool-back_configure = Takaisin määritykseen
firmware-tool-retry_build = Yritä kääntämistä uudelleen
firmware-tool-choose_device = Valitse laite
firmware-tool-built_image = Käännetty tiedosto: { $label }
firmware-tool-no_targets = Yhteensopivaa kohdetta ei löytynyt. Yhdistä piirilevy USB:llä tai kytke virta OTA-päivitystä tukevaan seuraimeen.
firmware-tool-boot_button_hint = Aseta piirilevy käynnistyslataintilaan sen Boot-painikkeella ennen asentamista.
firmware-tool-unknown_board_hint = Piirilevyn tyyppiä ei voida tunnistaa tämän portin kautta. Varmista, että yhdistetty piirilevy vastaa tiedostoa.
firmware-tool-wifi_after_flash = Määritä Wi-Fi asennuksen jälkeen
firmware-tool-wifi_usb_hint = Tunnukset lähetetään seuraimeen USB:n kautta, ei käännöspalveluun.
firmware-tool-keep_powered = Pidä laitteessa virta päällä ja yhteys kytkettynä asennuksen aikana.
firmware-tool-change_config = Muuta määritystä
firmware-tool-flash_wifi = Asenna Wi-Fi:n kautta
firmware-tool-flash_usb = Asenna USB:n kautta
firmware-tool-retry_flash = Yritä asennusta uudelleen
firmware-tool-build_another = Käännä toinen tiedosto

# Diagnostic charts

charts-history_window = Historiaikkuna
charts-now = Nyt
charts-no_samples = Ei näytteitä tällä aikavälillä
charts-latest_samples = Viimeisimmät näytteet
charts-seconds_ago = { $seconds } s sitten
charts-telemetry_unavailable = Reaaliaikainen telemetria ei ole käytettävissä
charts-telemetry_waiting = Odotetaan seuraimen telemetriaa
charts-receiver_unavailable = Vastaanottimen telemetria ei ole käytettävissä
charts-receiver_waiting = Odotetaan vastaanottimen telemetriaa
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Gyroskooppi / magnetometri
charts-radio_rssi_loss = Radion RSSI / häviö
charts-min_max = Min/Max
charts-series_loss = Häviö
charts-column_gap = Katkos
charts-packet_gaps = Pakettikatkokset ja -häviöt
charts-no_receiver_history = Ei vastaanottimen historiaa
charts-no_gaps = Tällä aikavälillä ei havaittu katkoksia
charts-gaps_summary =
    { $count ->
    [one] 1 katkos tässä ikkunassa · Matalat palkit: viivästyneet · Korkeat palkit: pudonneet
    *[other] { $count } katkosta tässä ikkunassa · Matalat palkit: viivästyneet · Korkeat palkit: pudonneet
    }
charts-packets_dropped = { $count } pudonnut
charts-no_confirmed_loss = ei varmistettua pakettihäviötä
charts-gap_timeline_label = Pakettikatkosten aikajana. Tutki tapahtumia nuolinäppäimillä.
charts-observed_outage = havaittu katkos
tracker-detail-assign_error = Seuraimen määritystä ei voitu muuttaa.
tracker-detail-mag_error = Magnetometrin käyttöä ei voitu muuttaa.
tracker-detail-offset_error = Luusiirtymää ei voitu tallentaa.
tracker-detail-forget_error = Wi-Fi-seurainta ei voitu unohtaa.
tracker-detail-mag_unsupported = Tässä seuraimessa ei ole magnetometriä.
dongle-detail-rename_error = Sovitinta ei voitu nimetä uudelleen.
calibration-mounting-calibrate_error = Kiinnitystä ei voitu kalibroida.
calibration-mounting-full_reset_error = Täyttä nollausta ei voitu suorittaa.
calibration-mounting-countdown = Kiinnityskalibroinnin lähtölaskenta
calibration-mounting-stand_upright_hint = Seiso suorassa ja katso suoraan eteenpäin ennen painamista.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Palauta oletus
preview-enable_render = Ota renderöinti käyttöön
preview-hidden_click_to_enable = Ota 3D-esikatselu uudelleen käyttöön napsauttamalla
tracker-rotation-raw = Raaka rotaatio
tracker-rotation-output = Lähtörotaatio
tracker-settings-model_preview-hide = Piilota
tracker-settings-model_preview-show = Näytä 3D-esikatselu
widget-skeleton_visualizer-pause = Keskeytä
widget-skeleton_visualizer-resume = Jatka
onboarding-assign_trackers-undo = Kumoa
onboarding-assign_trackers-reset_confirm_count = Kaikkien määritettyjen seurantalaitteiden ({ $count }) määritys poistetaan. Voit kumota tämän heti sen jälkeen.
onboarding-assign_trackers-reset_undone = Aiemmat määritykset palautettu.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Tuo SlimeVR:stä
official-import-description = Tuo kehon mittasuhteet, jäljittimien määritykset ja kiinnityssuunnat, jatkuvan kalibroinnin asetus ja OSC/VMC-lähdöt. Valitse SlimeVR v21:lle (erillisversio tai Steam) vrconfig.yml ja v22:n erillisversiolle asetuskansio, jossa on global.json.
official-import-rescan = Skannaa uudelleen
official-import-choose_file = Valitse tiedosto…
official-import-file_too_large = Valittu asetustiedosto on liian suuri luettavaksi.…
official-import-mode-new_profile = Tuo uuteen profiiliin
official-import-mode-new_profile_desc = Luo erillinen tuotu profiili ja ota se käyttöön nykyisen profiilin korvaamisen sijaan.
official-import-profile_name = Uuden profiilin nimi
official-import-profile_name_placeholder = tuotu
official-import-detected_heading = Havaitut SlimeVR-asennukset
official-import-detected_scanning = Skannataan SlimeVR:n asetuskansioita vakiosijainneista…
official-import-detected_empty = SlimeVR-asetuskansioita ei havaittu vakiosijainneissa. Valitse vrconfig.yml- tai v22 JSON -tiedosto tai syötä kansion polku alle.
official-import-badge-classic = vrconfig.yml (muoto { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Tuo
official-import-path_placeholder = Polku vrconfig.yml-tiedostoon tai SlimeVR v22 -asetuskansioon…
official-import-import_path = Tuontipolku
official-import-summary-height = Pituus { $heightCm } cm (mukautettuja luita: { $bones })
official-import-summary-bones_only = Mukautettuja luita: { $bones }
official-import-summary-trackers = { $assigned }/{ $total } seurantalaitetta määritetty
official-import-result-title = Tuotu asetusprofiiliin "{ $settingsProfile }" ja käyttäjäprofiiliin "{ $userProfile }"
official-import-serial-autoscroll = Automaattinen vieritys
official-import-serial-copy = Kopioi
official-import-serial-copied = Kopioitu
official-import-serial-set_wifi = Määritä Wi-Fi…
official-import-serial-wifi_title = Määritä seurantalaitteen Wi-Fi
official-import-serial-wifi_desc = Lähetä Wi-Fi-verkon kirjautumistiedot USB-sarjayhteyden kautta yhdistettyyn ESP-seurantalaitteeseen.
official-import-serial-wifi_ssid = Verkon SSID
official-import-serial-wifi_password = Salasana

# First-close tray choice & desktop preferences
tray_first_close-title = Suljetaanko { -app-name }?
tray_first_close-description = Valitse, mitä tapahtuu, kun suljet { -app-name }-ikkunan. Voit muuttaa tätä myöhemmin kohdassa Asetukset → Toiminta → Sulkemistoiminta.
tray_first_close-minimize = Pienennä ilmoitusalueelle
tray_first_close-quit = Lopeta { -app-name }
tray_first_close-remember = Muista valintani
settings-interface-behavior-close_behavior = Sulkemistoiminta
settings-interface-behavior-close_behavior-description = Valitse, mitä tapahtuu, kun napsautat pääikkunan sulkemispainiketta.
settings-interface-behavior-close_behavior-ask = Kysy joka kerta
settings-interface-behavior-close_behavior-minimize = Pienennä ilmoitusalueelle
settings-interface-behavior-close_behavior-quit = Lopeta suoraan
settings-sidebar-about = Tietoja
settings-sidebar-about_updates = Tietoja ja päivitykset
settings-about-description = Projektin tiedot, sovelluspäivitykset, koontiversion metatiedot, vastuuvapauslauseke ja lisenssit.
settings-about-project = Projekti
settings-about-source = { -app-name }-sovelluksen lähdekoodi
settings-about-releases = Sovelluksen julkaisut
settings-about-firmware = SlimeNRF-laiteohjelmisto
settings-about-tracker_source = Seuraimen lähdekoodi
settings-about-receiver_source = Vastaanottimen lähdekoodi
settings-about-firmware_releases = Laiteohjelmiston julkaisut
settings-about-link_failed = Linkkiä ei voi avata. Kopioi osoite sen sijaan.
settings-about-build_time = Koontiaika
settings-about-git_sha = Koontiversion commit (SHA)
settings-about-disclaimer-title = Vastuuvapauslauseke
settings-about-disclaimer-body = { -app-name } on kolmannen osapuolen versio SlimeVR Serveristä. Se on kirjoitettu uudelleen, muokattu ja julkaistu eri nimellä. Versiolla ei ole yhteyttä SlimeVR:ään, eikä SlimeVR ole hyväksynyt sitä tai tue sitä. SlimeVR ei vastaa tämän version ongelmista. Ilmoita niistä tälle projektille. Kaikki nimet ja tavaramerkit kuuluvat omistajilleen.
settings-interface-behavior-gamepad_navigation = Peliohjainnavigointi
settings-interface-behavior-gamepad_navigation-description = Salli yhdistettyjen peliohjaimien navigoida { -app-name }-käyttöliittymässä.
settings-sidebar-maintenance = Lisäosien ylläpito
settings-maintenance-description = Hallitse SteamVR-ajureita, ohjainten pikakomentoja ja ylläpitotyökaluja.
settings-maintenance-driver-title = SteamVR OpenVR -ajuri
settings-maintenance-driver-update_failed_title = SteamVR OpenVR -ajurin rekisteröinti epäonnistui
settings-maintenance-driver-update_running = Sulje SteamVR ja valitse ”{ firmware_tool-retry }”, niin { -app-name }-ajurin sopiva versio asennetaan.
settings-maintenance-driver-update_missing = SteamVR-asetuksia ei löytynyt. Käynnistä SteamVR kerran, sulje se ja valitse ”{ firmware_tool-retry }”, jotta { -app-name } voi rekisteröidä ajurin.
settings-maintenance-driver-update_failed = { -app-name } ei voinut päivittää SteamVR-ajuria.
settings-maintenance-driver-update_ignore = Ohita
settings-maintenance-driver-update_ignore_hint = Jos et tarvitse SteamVR:ää juuri nyt (esimerkiksi käytät OSC:tä itsenäisen VR-lasin kanssa), valitse ”{ settings-maintenance-driver-update_ignore }” ohittaaksesi ajurin rekisteröinnin. Voit rekisteröidä sen myöhemmin käsin kohdassa { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Hallitse mukana toimitettua { -bundled-driver-name }-ajuria ja vaihda { -bundled-driver-name }-ajurin ja SlimeVR-ajurin välillä ilman järjestelmänvalvojan oikeuksia.
settings-maintenance-steamvr-runtime = SteamVR-ajoympäristö
settings-maintenance-driver-rust = Mukana toimitettu ajuri ({ -bundled-driver-name })
settings-maintenance-driver-official = SlimeVR-ajuri
settings-maintenance-driver-conflict = Sekä { -bundled-driver-name }-ajuri että SlimeVR-ajuri ovat käytössä. Vaihda toiseen niistä välttääksesi päällekkäiset virtuaaliset seurantalaitteet.
settings-maintenance-driver-actions = Ajuritoiminnot
settings-maintenance-driver-actions-description = Muutokset tulevat voimaan SteamVR:n uudelleenkäynnistyksen jälkeen, jos se on parhaillaan käynnissä.
settings-maintenance-driver-register = Rekisteröi ja ota käyttöön
settings-maintenance-driver-unregister = Poista rekisteröinti
settings-maintenance-driver-registered = Rekisteröity
settings-maintenance-driver-version_bundled = Mukana v{ $version }
settings-maintenance-driver-version_mismatch = Rekisteröity v{ $registered } · Mukana v{ $bundled }
settings-maintenance-driver-register_only = Rekisteröi
settings-maintenance-driver-flatpak = Ajuri rekisteröidään käynnistyksen yhteydessä sekä natiiville Steamille että Steamin Flatpak-versiolle. Poista rekisteröinti, jos haluat lopettaa automaattisen rekisteröinnin. Rekisteröi ajuri uudelleen, jos haluat ottaa automaattisen rekisteröinnin taas käyttöön.
settings-maintenance-driver-possible_conflict = Sekä { -bundled-driver-name }-ajuri että SlimeVR-ajuri on rekisteröity. Ota SteamVR:ssä käyttöön vain toinen niistä, jotta seurantalaitteet eivät näy kahteen kertaan.
settings-maintenance-driver-switch_rust = Käytä { -bundled-driver-name }-ajuria
settings-maintenance-driver-switch_official = Vaihda SlimeVR:ään
settings-maintenance-state-running = Käynnissä
settings-maintenance-state-not_running = Ei käynnissä
settings-maintenance-state-enabled = Käytössä
settings-maintenance-state-disabled = Pois käytöstä
settings-maintenance-state-blocked = Estetty
settings-maintenance-state-not_installed = Ei asennettu
settings-maintenance-bindings-title = SteamVR-ohjainten pikakomennot
settings-maintenance-bindings-status = Pikakomentopalvelu
settings-maintenance-bindings-autostart = Ota käyttöön automaattisesti SteamVR:n käynnistyessä
settings-maintenance-bindings-autostart-description = Valitse SteamVR:n ohjainsidoksista { -app-name } ja määritä painikkeet nollauksille, kiinnityskalibroinnille ja jäljityksen keskeyttämiselle.
settings-maintenance-bindings-actions = Edistynyt diagnostiikka
settings-maintenance-bindings-start = Käynnistä
settings-maintenance-bindings-stop = Pysäytä
settings-maintenance-bindings-restart = Käynnistä uudelleen
settings-maintenance-bindings-disable = Poista käytöstä
settings-maintenance-bindings-state-running = Käynnissä
settings-maintenance-bindings-state-waiting_for_steamvr = Odotetaan SteamVR:ää
settings-maintenance-bindings-state-stopped = Pysäytetty
settings-maintenance-bindings-state-disabled = Pois käytöstä
settings-maintenance-bindings-state-failed = Epäonnistui
settings-maintenance-bindings-retry-paused = Automaattiset yritykset on lopetettu. Käynnistä pikakomentopalvelu tai SteamVR uudelleen ja yritä sitten vielä kerran.
settings-maintenance-bindings-unresponsive = OpenVR ei vastaa. Jos ongelma jatkuu, käynnistä { -app-name } uudelleen.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR ei ole käynnissä. Pikakomennot otetaan automaattisesti käyttöön SteamVR:n käynnistyessä.
settings-maintenance-bindings-feedback-steamvr_required = Jos haluat ottaa pikakomennot käyttöön käsin, käynnistä ensin SteamVR.
settings-maintenance-tools-title = Järjestelmän ylläpitotyökalut
settings-maintenance-tools-description = Windowsin palomuuripoikkeukset ja ESP USB-sarjaporttiajurit vaativat järjestelmänvalvojan oikeudet, ja ne suoritetaan erillisessä näkyvässä konsoli-ikkunassa äänettömän käyttöoikeuksien korotuksen ja virustorjunnan virheellisten hälytysten välttämiseksi.
settings-maintenance-tools-external = Ulkoiset työkalut
settings-maintenance-tools-external-description = Käynnistä mukana toimitettu interaktiivinen työkalukonsoli tai avaa sovelluskansio.
settings-maintenance-tools-open_script = Avaa työkalukonsoli
settings-maintenance-tools-open_app_dir = Avaa sovelluskansio
settings-maintenance-backup-title = Varmuuskopiointi ja palautus
settings-maintenance-backup-mobile_title = Asetusten varmuuskopio
settings-maintenance-backup-description = Vie profiilit, seurantalaitteiden määritykset ja sovelluksen asetukset siirrettävään .zip-arkistoon tai palauta aiempi varmuuskopio.
settings-maintenance-backup-mobile_description = Palauta profiilit, seurantalaitteiden määritykset ja sovelluksen asetukset tietokoneella luodusta siirrettävästä .zip-varmuuskopiosta.
settings-maintenance-backup-include_media = Sisällytä VRM-mallit ja mukautetut äänet
settings-maintenance-backup-include_media-description = Lisää tallennetut VRM-avatarit ja mukautetut palauteäänitiedostot varmuuskopioarkistoon (kasvattaa tiedostokokoa).
settings-maintenance-backup-actions = Asetusarkisto
settings-maintenance-backup-actions-description = Varmuuskopion palauttaminen tallentaa ensin automaattisesti turvakopion nykyisistä asetuksistasi.
settings-maintenance-backup-export = Vie varmuuskopio (.zip)
settings-maintenance-backup-import = Tuo varmuuskopio (.zip)
settings-maintenance-backup-save_title = Vie asetusten varmuuskopio
settings-maintenance-backup-open_title = Tuo asetusten varmuuskopio
settings-maintenance-backup-filter = Asetusten varmuuskopio (.zip)
settings-maintenance-backup-too_large = Valittu varmuuskopio ylittää { $maxMb } Mt:n rajan.
settings-maintenance-backup-exported = Viety { $files } tiedostoa kohteeseen { $path }.
settings-maintenance-backup-exported_count = Asetusten varmuuskopio viety ({ $files } tiedostoa).
settings-maintenance-backup-import-confirm_title = Palautetaanko asetusten varmuuskopio?
settings-maintenance-backup-import-confirm_body = Tämä varmuuskopio luotiin { $date } ({ -app-name } { $version }) ja se sisältää { $files } tiedostoa ({ $media } mediatiedostoa). Nykyiset asetukset varmuuskopioidaan automaattisesti ennen palauttamista.
settings-maintenance-backup-import-confirm_action = Palauta varmuuskopio
settings-maintenance-backup-import-cancel = Peruuta
settings-maintenance-backup-imported = Palautettiin { $files } tiedostoa varmuuskopiosta. Aiemmista asetuksistasi tallennettiin automaattisesti turvakopio.
settings-maintenance-backup-imported_partial = Palautettiin { $files } tiedostoa varmuuskopiosta, mutta kaikkia sovelluksen paikallisen tallennustilan tietoja ei voitu palauttaa: { $error }. Aiemmista asetuksistasi tallennettiin automaattisesti turvakopio.
settings-maintenance-unregister_all-title = Poista kaikkien järjestelmäintegraatioiden rekisteröinti
settings-maintenance-unregister_all-description = Valmistele tämä asennus poistamista varten poistamalla SteamVR-ajurin rekisteröinti, poistamalla SteamVR:n automaattinen käynnistys käytöstä, sammuttamalla käynnistys sisäänkirjautuessa ja siivoamalla Flatpak-isäntäsiltatiedostot, kun se on turvallista. Kalibrointiasi, profiilejasi ja käyttäjätietojasi ei koskaan poisteta.
settings-maintenance-unregister_all-description_login_only = Valmistele tämä asennus poistamista varten sammuttamalla käynnistys sisäänkirjautuessa. Kalibrointiasi, profiilejasi ja käyttäjätietojasi ei koskaan poisteta.
settings-maintenance-unregister_all-field = Siivous ennen asennuksen poistoa
settings-maintenance-unregister_all-field-description = Poistaa käyttöjärjestelmän ja SteamVR:n rekisteröinnit säilyttäen kaikki henkilökohtaiset tiedot ja profiilit koskemattomina.
settings-maintenance-unregister_all-action = Poista kaikkien integraatioiden rekisteröinti
settings-maintenance-unregister_all-confirm_title = Poistetaanko kaikkien järjestelmäintegraatioiden rekisteröinti?
settings-maintenance-unregister_all-confirm_body = Tämä poistaa SteamVR OpenVR -ajurin rekisteröinnin, poistaa käytöstä asetuksen Käynnistä SteamVR:n kanssa, sammuttaa sisäänkirjautumiskäynnistyksen ja poistaa Flatpak-isäntäsiltakansiot, kun SteamVR on suljettu. Käyttäjäprofiilisi, kalibrointisi ja henkilökohtaiset tietosi pysyvät koskemattomina.
settings-maintenance-unregister_all-confirm_body_login_only = Tämä sammuttaa sisäänkirjautumiskäynnistyksen. Käyttäjäprofiilisi, kalibrointisi ja henkilökohtaiset tietosi pysyvät koskemattomina.
settings-maintenance-unregister_all-confirm_action = Poista kaikkien rekisteröinti
settings-maintenance-unregister_all-success = Kaikkien järjestelmäintegraatioiden rekisteröinti poistettiin. Profiilejasi, kalibrointiasi ja henkilökohtaisia tietojasi ei muokattu.
settings-maintenance-unregister_all-partial = Joidenkin järjestelmäintegraatioiden rekisteröintiä ei voitu poistaa: { $details }. Muut vaiheet valmistuivat, eikä henkilökohtaisia tietojasi muokattu.
settings-maintenance-unregister_all-failed = Järjestelmäintegraatioiden rekisteröintiä ei voitu poistaa: { $details }. Profiilejasi, kalibrointiasi ja henkilökohtaisia tietojasi ei muokattu.
settings-maintenance-unregister_all-step-driver = SteamVR-ajuri
settings-maintenance-unregister_all-step-steamvr_autolaunch = Käynnistä SteamVR:n kanssa
settings-maintenance-unregister_all-step-launch_at_login = Käynnistä kirjautuessani sisään
settings-shortcuts-registration_failed = Järjestelmä ei voinut rekisteröidä yhtä tai useampaa yleistä pikanäppäintä.
settings-interface-behavior-start_with_steamvr = Käynnistä SteamVR:n kanssa
settings-interface-behavior-start_with_steamvr-description = Rekisteröi { -app-name } SteamVR:n käynnistyksen yhteydessä avattavaksi peittokuvasovellukseksi, jotta se käynnistyy automaattisesti SteamVR:n käynnistyessä.
settings-interface-behavior-close_with_steamvr = Sulje SteamVR:n kanssa
settings-interface-behavior-close_with_steamvr-description = Lopeta { -app-name } automaattisesti, kun SteamVR sulkeutuu istunnon aikana.
settings-interface-behavior-steamvr_overlay = SteamVR-peittokuvasovellus
settings-interface-behavior-steamvr_overlay-description = SteamVR:n hallintapaneeli näyttää { -app-name }-sovelluksen työpöytäikkunan.
settings-interface-behavior-steamvr_tracker_alerts = Ilmoitukset jäljittimien yhteyskatkoista
settings-interface-behavior-steamvr_tracker_alerts-description = Näytä ilmoitus VR:ssä, kun jäljittimen yhteys katkeaa tai palautuu.
settings-interface-behavior-steamvr_hid_tracker_alerts = Sisällytä HID-jäljittimet
settings-interface-behavior-steamvr_low_battery_alerts = Jäljittimien vähäisen akkuvirran varoitukset
settings-interface-behavior-steamvr_calibration_guide = Kalibrointiopas VR:ssä
settings-interface-behavior-steamvr_calibration_guide-description = Näytä kalibrointiohjeet VR-laseissa. Voit aloittaa kalibroinnin työpöydältä, vaikka peittokuvasovellus olisi pois käytöstä.

## Windows installer
installer-group-steamvr = SteamVR-integraatio:
installer-group-system = Järjestelmäasetukset (palomuuri ja ESP vaativat järjestelmänvalvojan oikeudet):
installer-task-steamvr_keep = Pidä nykyinen SteamVR-ajuri ennallaan (turvallista VR:n ollessa käynnissä)
installer-task-steamvr_install = Asenna / päivitä ja ota käyttöön { -bundled-driver-name }-ajuri (poistaa SlimeVR-ajurin käytöstä, jos asennettuna)
installer-task-firewall = Lisää / päivitä Windowsin palomuuripoikkeukset
installer-task-esp = Asenna ESP:n USB-ajurit (vain Wi-Fi-paikantimille, ei tarvita vastaanottimen kanssa)
installer-uninstall-title = Poista { -app-name }
installer-uninstall-desc = Valitse lisäkohteet, jotka haluat poistaa sovelluksen { -app-name } poiston yhteydessä. Asetuksesi ja kalibrointitietosi säilytetään oletuksena.
installer-uninstall-purge-label = Poista kaikki henkilökohtaiset asetukset ja sovellustiedot
installer-uninstall-purge-hint = Poistaa kalibrointiprofiilit, kehon mittasuhteet, VRM-mallit, asennetut laajennukset ja paikalliset tiedot hakemistoista:
installer-uninstall-firewall-label = Poista sovelluksen { -app-name } Windowsin palomuurisäännöt
installer-uninstall-firewall-hint = Vaatii järjestelmänvalvojan vahvistuksen. Kehotteen hylkääminen ei peruuta asennuksen poistoa.
installer-uninstall-continue = Poista asennus
installer-uninstall-purge-confirm = Haluatko varmasti poistaa pysyvästi kaikki sovelluksen { -app-name } asetukset, kalibrointiprofiilit, kehon mittasuhteet, VRM-mallit ja laajennukset? Tätä ei voi kumota.

## Upstream parity & quality additions
settings-serial-clear_pairing = Tyhjennä pariliitos
settings-serial-clear_pairing-confirm = Tyhjennetäänkö pariliitos laitteelta { $tracker }?
settings-serial-clear_pairing-loss = Tähän laitteeseen tallennetut pariliitettyjen seurantimien sidokset poistetaan.
home-sort-label = Järjestä seurantimet
home-sort-default = Oletus (laitteittain)
home-sort-body_part = Kehonosa
home-sort-asc = Nouseva
home-sort-desc = Laskeva
tracker-warmup-label = Lämpövakaus
tracker-warmup-startup_hold-short = Pysy paikallaan ({ $secs }s)
tracker-warmup-startup_hold-detail = Pidä seurannin paikallaan vielä { $secs } sekuntia, jotta gyroskoopin poikkeama tasaantuu käynnistyksen jälkeen.
tracker-warmup-cold_start-short = Kylmäkäynnistys
tracker-warmup-cold_start-detail = Kylmäkäynnistys havaittu. Sammuta seurannin, anna sen lämmetä huoneenlämpöön ja käynnistä se uudelleen.
tracker-warmup-warming_up-short = Lämmitellään ({ $mins }m)
tracker-warmup-warming_up-detail = Lämpötilan vakautta ei ole vielä vahvistettu (käynnissä { $mins } min). Vain tiedoksi; kalibrointi ei odota tätä.
tracker-warmup-stable-short = Lämpötila vakaa
tracker-warmup-stable-detail = IMU:n lämpötila on tasaantunut (muutos < 0,5 °C). Vain tiedoksi.
settings-osc-vmc-avatar-add = Lisää VRM
settings-osc-vmc-avatar-remove = Poista { $name }
settings-interface-appearance-date_format = Päiväyksen muoto
settings-interface-appearance-date_format-description = Määrittää päivämäärien esitystavan lokeissa, Tietoja-näkymässä ja laiteohjelmiston käännöspäivissä.
settings-interface-appearance-date_format-auto = Automaattinen ({ $sample })
settings-interface-sounds-custom_title = Mukautetut palauteäänet
settings-interface-sounds-custom_description = Valitse mukautetut äänitiedostot (WAV, OGG, FLAC tai MP3) yksittäisille merkkiäänille.
settings-interface-sounds-default = Sisäänrakennettu oletus
settings-interface-sounds-choose = Valitse
settings-interface-sounds-preview = Esikuuntele ääni
settings-interface-sounds-reset = Nollaa
settings-interface-sounds-slot-full_reset = Täysinollaus
settings-interface-sounds-slot-yaw_reset = Vaakasuunnan nollaus
settings-interface-sounds-slot-mounting_reset = Asennuksen nollaus
settings-interface-sounds-slot-countdown = Lähtölaskennan merkkiääni
settings-interface-sounds-slot-tracking_pause = Keskeytä seuranta
settings-interface-sounds-slot-tracking_play = Jatka seurantaa
settings-interface-sounds-slot-mew = Nollausääni
tracker-status-fallback = Varaohjaus
tracker-detail-drift_rate = Yaw-ryömintänopeus
tracker-detail-mounting_axis_offset = Kiinnitysakselin poikkeama
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Säilytä vartalon ja jalkojen reititys katketessa
settings-routing-fallback-description = Pitää SteamVR- ja VRChat OSC -ulostulot aktiivisina vartalo- ja jalkaketjuille niin kauan kuin samassa ketjussa on aktiivisia seurantayksiköitä; poistaa käytöstä käsissä ja kyynärpäissä pelin IK:ta varten.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Nopeuteen mukautuva tasoitus
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Vähentää tasoitusviivettä nopeassa liikkeessä säilyttäen tasaisen suodatuksen hitaassa liikkeessä ja levossa.
settings-continuous_calibration-pause_not_upright-label = Keskeytä keskitys seisomisen/istumisen ulkopuolella
settings-continuous_calibration-pause_not_upright-description = Pitää lepolukituksen aktiivisena, mutta keskeyttää liikkeen aikaisen Yaw-keskityksen polvillaan tai makuulla.
settings-sidebar-diagnostics = Yhteysdiagnostiikka
settings-diagnostics-description = Nykyisen istunnon reaikainen yhteyden tila, lähetysnopeudet, pakettihävikki, Yaw-ryömintä sekä katkos- ja jäätymistapahtumat.
settings-diagnostics-summary-title = Istunnon yhteenveto
settings-diagnostics-uptime = Istunnon kesto
settings-diagnostics-active = Aktiiviset trackerit
settings-diagnostics-fallback = Varaohjaus käytössä
settings-diagnostics-drops = Katkot ja ongelmat
settings-diagnostics-trackers-title = Trackereiden yhteyden tila
settings-diagnostics-trackers-empty = Tässä istunnossa ei ole vielä havaittu trackereita.
settings-diagnostics-unavailable = Yhteysdiagnostiikka ei ole käytettävissä nykyisestä palvelimesta.
settings-diagnostics-frozen = Jäätynyt
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Hävikki { $value }
settings-diagnostics-tracker-drops = { $count } katkoa
settings-diagnostics-events-title = Istunnon yhteystapahtumat
settings-diagnostics-events-count = Näytetään { $count } viimeisintä tapahtumaa
settings-diagnostics-events-empty = Tässä istunnossa ei ole tallennettu katkoja, aikakatkaisuja tai jäätymisiä.
settings-diagnostics-clear_events = Tyhjennä tapahtumat
settings-diagnostics-reason-disconnected = Katkaistu
settings-diagnostics-reason-timed_out = Aikakatkaisu
settings-diagnostics-reason-error = Virhe
settings-diagnostics-reason-occluded = Peittynyt
settings-diagnostics-reason-frozen = Kierto jäätynyt
settings-diagnostics-reason-reconnected = Yhdistetty uudelleen
settings-about-licenses-title = Avoimen lähdekoodin lisenssit
settings-about-licenses-description = Näytä tämän projektin lisenssiehdot, alkuperäisen SlimeVR-Serverin ilmoitukset, mukana tulevat fontit ja OpenVR SDK.
settings-about-licenses-show = Näytä lisenssit
settings-about-licenses-group-project = Tämä projekti
settings-about-licenses-group-upstream = Alkuperäinen ja kolmannet osapuolet
settings-about-licenses-copy = Kopioi
settings-about-licenses-copied = Kopioitu
settings-about-licenses-close = Sulje
settings-interface-appearance-fallback_font = Mukautetut varafontit
settings-interface-appearance-fallback_font-description = Pilkuilla erotetut fonttiperheet, joita käytetään puuttuville merkeille pääfontin jälkeen. Jätä tyhjäksi käyttääksesi oletusta.
settings-interface-appearance-fallback_font-placeholder = esim. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Linuxin USB / HID udev-sääntöjä ei havaittu
linux_udev-banner-description = SlimeNRF-vastaanottimet ja USB-seuraimet eivät välttämättä avaudu ilman udev-oikeuksia hakemistossa /etc/udev/rules.d.
linux_udev-banner-show_steps = Asennuskomento
linux_udev-banner-hide_steps = Piilota komento
linux_udev-banner-dismiss = Hylkää
settings-section-prev = Edellinen asetusosio
settings-section-next = Seuraava asetusosio
settings-pull_next-hint = Vedä ylös siirtyäksesi osioon { $section }
settings-pull_next-release = Vapauta siirtyäksesi osioon { $section }
settings-pull_prev-hint = Vedä alas vaihtaaksesi osioon { $section }
settings-scroll_prev-hint = Jatka vierittämistä ylös vaihtaaksesi osioon { $section }
settings-scroll_next-hint = Jatka vierittämistä alas vaihtaaksesi osioon { $section }
android-notification-connected = Yhdistettyjä seuraimia: { $count }
android-notification-idle = Ei yhdistettyjä seuraimia · käynnissä taustalla
android-notification-exit = Lopeta
android-notification-permission-title = Taustailmoitusten käyttöoikeus
android-notification-permission-desc = Salli ilmoitukset, jotta Android näyttää yhdistettyjen seurainten määrän ja Lopeta-painikkeen { -app-name } ollessa taustalla.
android-notification-permission-status-granted = Sallittu
android-notification-permission-status-default = Ei sallittu
android-notification-permission-status-denied = Estetty
android-notification-permission-request = Salli ilmoitukset
android-notification-permission-open_settings = Avaa sovelluksen asetukset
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
settings-continuous_calibration-bypass-label = Ohita korjaukset
settings-continuous_calibration-bypass-description = Keskeyttää opittujen korjausten käytön tilapäisesti poistamatta tai muuttamatta tallennettuja kalibrointiarvoja, jotta voit verrata korjaamatonta asentoa.
settings-continuous_calibration-status-badge-bypassed = Ohitettu
settings-continuous_calibration-status-text-bypassed = Korjaukset ohitetaan tilapäisesti. Tallennetut kalibrointiarvot säilyvät ennallaan.
settings-continuous_calibration-tracker-bypassed = Ohitettu
tracker-continuous_calibration-bypassed = Jatkuva kalibrointi ohitettu
home-continuous_calibration_bypassed_banner = Jatkuva kalibrointi on ohitettu. Hallitse napsauttamalla
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Pelien siirtymät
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
game-offsets-description = Kun asetus on käytössä, muutokset näkyvät pelissä heti. Peruuttaminen tai sivulta poistuminen palauttaa tallennetut arvot.
game-offsets-enabled = Käytä siirtymiä pelissä
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Muokkaa pelien siirtymiä
game-offsets-hip = Lonkka
game-offsets-chest = Rintakehä
game-offsets-knee = Polvet
game-offsets-elbow = Kyynärpäät
game-offsets-foot = Jalkaterät
game-offsets-link = Yhdistä molemmat puolet
game-offsets-up = Ylös / alas
game-offsets-forward = Eteen / taakse
game-offsets-knee-hint = Positiivinen korkeusarvo siirtää pistettä kohti lonkkaa. Molemmat akselit kiertyvät reiden mukana.
game-offsets-elbow-hint = Positiivinen korkeusarvo siirtää pistettä kohti olkapäätä. Molemmat akselit kiertyvät olkavarren mukana.
game-offsets-foot-hint = Lähtökohta on jalkaterän segmentin päässä. Positiiviset arvot siirtävät pistettä ylös tai kohti varpaita.
game-offsets-torso-hint = Positiiviset arvot siirtävät pistettä ylös tai eteenpäin suhteessa keskivartaloon.
game-offsets-reset = Nollaa tämä piste
game-offsets-reset-pair = Nollaa molemmat puolet
game-offsets-apply = Tallenna siirtymät
game-offsets-original = Alkuperäinen
game-offsets-draft = Esikatselu
game-offsets-live = Reaaliaikainen
game-offsets-front = Edestä
game-offsets-side = Sivulta
game-offsets-lift = Polvi ylhäällä
game-offsets-example = Esimerkkiasento
game-offsets-detail = Lähikuva
game-offsets-unrouted = Tätä pistettä ei lähetetä peleihin
game-offsets-invalid = Anna arvo väliltä −{ $cm } ja +{ $cm } cm.
game-offsets-failed = Siirtymien käyttäminen epäonnistui. Yritä uudelleen.
game-offsets-unavailable = Muodosta yhteys seurantapalvelimeen, jotta voit muokata siirtymiä.
game-offsets-saved = Siirtymät tallennettu. Ota ne käyttöön, jotta ne vaikuttavat pelissä.
game-offsets-recalibrate = Sijainti muuttui. Kalibroi koko kehon seuranta uudelleen pelissä.
game-offsets-dirty = Tallentamattomia muutoksia
game-offsets-pick = Valitse piste luurangosta tai käytä yllä olevia painikkeita.
game-offsets-proportions-enabled = Kehon mittasuhteet pelissä
game-offsets-points-enabled = Kiinnityspisteiden siirtymät
game-offsets-chain = Pelin luuranko
game-offsets-arm = Käsivarren mittasuhteet
game-offsets-arm-length = Käsivarren kokonaispituus
game-offsets-elbow-shift = Kyynärpään sijainti
game-offsets-arm-hint = VRChatin Height-tilaan. Positiiviset arvot lyhentävät olkavartta ja pidentävät kyynärvartta saman verran. Ranne pysyy paikallaan.
game-offsets-arm-saved = Tallennettu: { $percent } %
game-offsets-arm-reset = Palauta käsivarren mittasuhteet
game-offsets-leg = Jalan mittasuhteet
game-offsets-knee-shift = Polven korkeus
game-offsets-hip-anchor = Lonkkien viitepiste
game-offsets-hip-anchor-desc = 0 % Lonkkanivelten puoliväli, 50 % Lantio, 100 % Alaselkä. Yli 50 %:n arvoilla seurain seuraa osittain alaselän kiertoa.
game-offsets-hip-anchor-legs = Lonkkanivelten puoliväli
game-offsets-hip-anchor-pelvis = Lantio
game-offsets-hip-anchor-waist = Alaselkä
game-offsets-hip-anchor-custom = Mukautettu
game-offsets-hip-position = Lonkkien viitesijainti
game-offsets-chest-anchor = Rintakehän viitepiste
game-offsets-chest-anchor-desc = Valitse rintakehän seurainpaikka. Voit sitten säätää kiertoa erikseen.
game-offsets-chest-anchor-upper = Yläosa
game-offsets-chest-anchor-center = Keskikohta
game-offsets-chest-anchor-lower = Alaosa
game-offsets-chest-rotation = Alaosan kierron painotus
game-offsets-chest-rotation-desc = Arvolla 0 % seurain seuraa rintakehän yläosan kiertoa, arvolla 100 % alaosan kiertoa.
game-offsets-ankle-mode = Nilkan siirtotapa
game-offsets-ankle-mode-desc = Siirto seuraa oletuksena säären suuntaa. Jos siirrät vain jalkaterän seurainpistettä, siirto seuraa jalkaterän suuntaa. Polven sijainti ja jalan pituus eivät muutu.
game-offsets-ankle-mode-skeleton = Säädä pelin luurankoa
game-offsets-ankle-mode-tracker = Siirrä vain jalkaterän seurainpistettä
game-offsets-ankle-height = Nilkan korkeus
game-offsets-ankle-shift = Nilkka eteen / taakse
game-offsets-leg-length = Jalan kokonaispituus
game-offsets-leg-hint = Ylävartalo kompensoi jalan pituuden muutosta, jotta silmien korkeus seistessä pysyy samana. Polven korkeuden laskeminen (−) sopii avatareille, joilla on pidemmät reidet ja lyhyemmät sääret (nostaminen + päinvastoin); se siirtää polvea jalan ollessa maassa sekä polvea ja vapaata jalkaterää koukistaessa tai nostaessa. Positiiviset arvot siirtävät nilkkaa ylös tai eteen.
game-offsets-torso = Keskivartalon mittasuhteet
game-offsets-torso-length = Ylävartalon pituus
game-offsets-chest-shift = Rintakehän pituus
game-offsets-shoulder-width = Hartioiden leveys
game-offsets-hip-width = Lantion leveys
game-offsets-chest-shift-hint = Ylävartalon pituus skaalaa ylävartaloa jalan pituudesta riippumatta ja siirtää lantiota, polvia ja nilkkoja yhdessä taivuttamatta polvia. Positiiviset rintakehän pituusarvot pidentävät rintakehää ja lyhentävät vyötäröä saman verran.
game-offsets-torso-reset = Palauta keskivartalon mittasuhteet
game-offsets-general = Yleiset mittasuhteet
game-offsets-avatar = Tämän avatarin mittasuhteet
game-offsets-avatar-save = Tallenna tälle avatarille
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Avataria ei tunnistettu. Käytössä ovat yleiset mittasuhteet.
game-offsets-clear-avatar = Tyhjennä tunnistustulos
game-offsets-clear-hint = Tallennetut profiilit säilyvät, ja sovellus seuraa edelleen avatarin vaihtumista.
game-offsets-discarded = Avatar tai profiili vaihtui. Tallentamattomat muutokset hylättiin.
game-offsets-edit-general = Muokkaa yleisiä mittasuhteita
game-offsets-override-kept = Tämä avatar käyttää omia mittasuhteitaan myös tallennuksen jälkeen.
game-offsets-profiles = Tallennetut avatarprofiilit
game-offsets-empty-profiles = Yhtään avatarprofiilia ei ole tallennettu.
game-offsets-copy = Kopioi mittasuhteet luonnokseen
game-offsets-save-all = Tallenna avatarin muutokset ja yhteiset muutokset
game-offsets-shared-dirty = Kaikkia avatareja koskevia tallentamattomia muutoksia
game-offsets-modes = Viimeksi VRChatissa tallennetut asetukset
game-offsets-reread = Lue uudelleen
game-offsets-modes-hint = Height-tila skaalaa avatarin pituutesi mukaan. Vain Lock Both -tila huomioi rintakehän kierron lisäksi myös sen sijainnin.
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
game-offsets-shared = Tasojen kytkimet ja jalkaterien seurainpaikat ovat yhteisiä kaikille avatareille. Myös kiinnityspisteiden siirtymät ovat oletuksena yhteisiä.
game-offsets-avatar-points = Tämän avatarin omat kiinnityspisteet
game-offsets-avatar-points-desc = Tallenna siirtymät vain tälle avatarille. Poista asetus käytöstä palauttaaksesi yhteiset siirtymät.
game-offsets-leg-reset = Palauta jalan mittasuhteet
game-offsets-leg-adjusted = { $side }: Polven sijaintia säädetty
game-offsets-leg-fallback = { $side }: Polvea ei voi sijoittaa. Käytetään polven alkuperäistä sijaintia.
game-offsets-bend = Kädet koukussa
game-offsets-reach = Kädet ojennettuina
game-offsets-arm-missing = { $side }: Rannetta ei seurata. Käytetään kyynärpään alkuperäistä sijaintia.
game-offsets-arm-ambiguous = { $side }: Kyynärpään suunta on epäselvä. Käytetään kyynärpään alkuperäistä sijaintia.
game-offsets-arm-gap = { $side }: Ranne on pelissä { $cm } cm käsivarren ulottuvuusalueen ulkopuolella. Kyynärpää on säädetty ääriasentoon.
game-offsets-arm-adjusted = { $side }: Kyynärpään sijaintia säädetty
body-check-title = Tarkista luuranko VR:ssä
body-check-stop = Lopeta VR-tarkistus
body-check-joint = Nivelten mittaukset
body-check-mount = Jäljittimen sijainti
body-check-controller = Mittausohjain
body-check-knee = { $side } polvi
body-check-ankle = { $side } nilkka
body-check-elbow = { $side } kyynärpää
body-check-wrist = { $side } ranne
body-check-hip = { $side } lonkka
body-check-tip = Kosketuspiste (cm)
body-check-axes = Ohjaimen origosta katsottuna +X osoittaa oikealle, +Y ylös ja +Z taakse. Kohdista valkoinen piste kosketuspisteeseen.
body-check-how = Sulje hallintapaneeli. Aseta valkoinen piste nivelen tai jäljittimen kohdalle ja paina kyseisen ohjaimen liipaisinta. Näet mittaustuloksen avaamalla hallintapaneelin uudelleen.
body-check-colors = Turkoosit viivat näyttävät luurankosi. Oranssinkeltaiset pisteet näyttävät jäljittimien arvioidut sijainnit ja vihreät pisteet mitatut sijainnit.
body-check-live = Reaaliaikainen
body-check-mark = Viimeisin mittaus
body-check-values = Mittapää { $probe } cm · Kohde { $target } cm · Ero { $delta } cm
body-check-save = Tallenna jäljittimen sijainti
body-check-clear = Käytä arvioitua sijaintia
body-check-saved = Mitattu sijainti käytössä
body-check-unavailable = Käytä Windows- tai Linux-pakettia ja ota SteamVR-ajuri käyttöön.
body-check-waiting = Odotetaan SteamVR:n peittokuvaa. Käynnistä SteamVR ja muodosta yhteys ajuriin.
body-check-head = Odotetaan VR-lasien seurantaa. Jatka seurantaa ja tarkista SteamVR-ajuri.
body-check-hand = Siirrä valittu ohjain näkyviin.
body-check-tracker = Yhdistä jäljitin, määritä se tähän kehonosaan ja suorita nollaus loppuun.
body-check-busy = Viimeistele kalibrointi, jotta voit jatkaa VR-tarkistusta.
body-check-error = Mittaus epäonnistui. Tarkista valittu jäljitin ja yritä uudelleen.
body-check-physical = Fyysinen luuranko (turkoosi)
body-check-game = Pelin luuranko (vaaleanpunaiset katkoviivat)
body-check-bindings = Kiinnityspisteet (keltaiset neliöt)
body-check-length-help = Käytä samaa ohjainta ja kosketuspistettä. Merkitse reiden, säären, olkavarren tai kyynärvarren molemmat päät samalta puolelta kehoa. Mittaa leveys merkitsemällä molemmat olkapäät tai molemmat lonkkanivelet. Mittaa keskivartalon pituus merkitsemällä ylärinnan yläreuna ja lantion alareuna (Lonkka).
body-check-repeat-help = Mittaa jokainen piste vähintään 3 kertaa, jotta voit verrata tuloksia. Kustakin pisteestä käytetään 5 viimeisintä mittaustulosta. Mittaukset perustuvat aina fyysiseen luurankoon.
body-check-single = Yksi mittaus
body-check-repeat = Mitattu useasti
body-check-stable = Vakaa
body-check-unstable = Vaihtelee
body-check-stats = Vähiten mittauksia pistettä kohti: { $count } · Suurin vaihteluväli: { $spread }
body-check-difference = Puolten välinen ero: { $delta }
body-check-preview = Esikatsele mittasuhteita VR:ssä
body-check-preview-help = Ehdotettu luuranko näkyy vaaleanpunaisena nykyisen turkoosin luurankosi päällä. Poista esikatselu käytöstä, niin pelin luuranko ja kiinnityspisteiden asetukset palautuvat ennalleen.
body-check-marked = Merkitty: { $joints }
body-check-remeasure = Tarkista kummankin nivelen merkintä ja mittaa uudelleen.
body-check-reset = Poista merkinnät
body-check-confirm = Ota ehdotetut muutokset käyttöön. Raajojen pituudet koskevat kehon molempia puolia.
body-check-apply = Ota mittasuhteet käyttöön
body-check-applied = Kehon mittasuhteet päivitetty.
body-check-active = VR-tarkistus käynnissä
body-check-panel-tab = VR-tarkistus
body-check-preview-tab = 3D-esikatselu
body-check-open-panel = Näytä paneeli
body-check-hide-panel = Piilota paneeli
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
settings-about-build_number = Koontinumero
settings-about-updates-title = Sovelluspäivitykset
settings-about-updates-description = Tarkista uudet { -app-name }-julkaisut keskeyttämättä seurantaa.
settings-about-updates-running = Käytössä on versio { $version }
settings-about-updates-channel = Tilattu kanava
settings-about-updates-channel-stable = Vakaa
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Vaihda versioon { $version }
settings-about-updates-keep = Pidä nykyinen versio
settings-about-updates-switch_install = Vaihda ja käynnistä uudelleen
settings-about-updates-switch_hint = Kanavan { $channel } tilaus jatkuu valinnastasi riippumatta.
settings-about-updates-switch_backup = Vanhemmat versiot eivät ehkä pysty lukemaan asetuksia. Ennen vaihtoa { -app-name } varmuuskopioi asetukset ja profiilit kansioon channel-backups/.
settings-about-updates-channel-deferred = Kanavan vaihto otetaan käyttöön nykyisen päivityksen päätyttyä.
settings-about-updates-auto_check = Tarkista päivitykset käynnistettäessä
settings-about-updates-auto_check-description = Tarkista päivitykset käynnistyksen yhteydessä ja ilmoita uudesta versiosta.
settings-about-updates-distribution = Asennustyyppi
settings-about-updates-distribution-windows_installed = Windows-asennusohjelma
settings-about-updates-distribution-standalone = Kannettava paketti
settings-about-updates-distribution-standalone_mixed = Kannettava kansio käyttäjän tiedostoilla
settings-about-updates-distribution-standalone_readonly = Kannettava sijainti ilman kirjoitusoikeutta
settings-about-updates-distribution-managed = Paketinhallinta ({ $format })
settings-about-updates-managed-system = Järjestelmä
settings-about-updates-distribution-mobile = Mobiilisovelluspaketti
settings-about-updates-distribution-development = Kehitysversio
settings-about-updates-distribution-unknown = Manuaalinen asennus
settings-about-updates-check = Tarkista päivitykset
settings-about-updates-checking = Tarkistetaan päivityksiä…
settings-about-updates-status-unavailable = Automaattiset päivitystarkistukset eivät ole käytössä tässä koontiversiossa.
settings-about-updates-status-up_to_date = Käytössäsi on kanavan { $channel } uusin versio.
settings-about-updates-status-no_platform = Versio { $version } on saatavilla kanavalla { $channel }, mutta tälle alustalle ei ole vielä pakettia.
settings-about-updates-status-unpublished = Olet tilannut kanavan { $channel }. Kanavalla ei ole vielä julkaisuja.
settings-about-updates-status-older = Käytössä on versio { $current }. Kanavalla { $channel } on saatavilla versio { $version }. Varmuuskopioi ensin asetukset. Vanhemmat versiot eivät välttämättä pysty lukemaan niitä.
settings-about-updates-status-available = Versio { $version } on saatavilla kanavalla { $channel }.
settings-about-updates-status-downloading = Ladataan versiota { $version }…
settings-about-updates-status-ready = Versio { $version } on vahvistettu ja valmis asennettavaksi.
settings-about-updates-status-installing = Valmistellaan version { $version } asennusta ja uudelleenkäynnistystä…
settings-about-updates-status-failed = Päivitys epäonnistui: { $reason }
settings-about-updates-notes_title = Julkaisutiedot
settings-about-updates-notes_empty = Tähän julkaisuun ei sisälly julkaisutietoja.
settings-about-updates-download = Lataa päivitys
settings-about-updates-cancel = Peruuta lataus
settings-about-updates-retry = Yritä uudelleen
settings-about-updates-install_restart = Päivitä ja käynnistä uudelleen
settings-about-updates-open_download = Avaa julkaisusivu
settings-about-updates-wait = Odota seuraavaa päivitystä
settings-about-updates-switch_download = Lataa vaihtoa varten
settings-about-updates-android_older = Android saattaa estää asennuksen. Älä poista sovellusta. Odota yhteensopivaa versiota.
settings-about-updates-portable_older = Pura arkisto uuteen kansioon.
settings-about-updates-manual_mixed = Tässä kansiossa on pakatun arkiston ulkopuolisia tiedostoja ({ $files }). Lataa ja pura { $version } uuteen kansioon, jotta tiedostojasi ei ylikirjoiteta.
settings-about-updates-manual_readonly = Sovellus ei voi päivittyä tässä sijainnissa. Lataa ja pura { $version } kirjoitettavaan sijaintiin tai päivitä järjestelmänvalvojan oikeuksilla.
settings-about-updates-manual_managed = Päivitä sovellus paketinhallinnan kautta: { $format }.
settings-about-updates-manual_unknown = Automaattinen korvaaminen on poissa käytöstä tunnistamattomissa kansiorakenteissa. Lataa { $version } ja pura se erilliseen kansioon.
settings-about-updates-blocked = Viimeistele meneillään oleva toiminto ennen päivityksen uudelleenkäynnistystä: { $reason }
settings-about-updates-blocker-bvh = BVH-tallennus käynnissä
settings-about-updates-blocker-motion = Liiketallennus käynnissä
settings-about-updates-blocker-calibration = Kalibrointi käynnissä
settings-about-updates-blocker-firmware = Laiteohjelmiston päivitys käynnissä
settings-about-updates-blocker-steamvr = Aktiivinen SteamVR-istunto
settings-about-updates-confirm_trackers-title = Käynnistetäänkö uudelleen version { $version } asentamiseksi?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] 1 seurain on tällä hetkellä yhdistettynä. Päivitys keskeyttää seurannan ja käynnistää sovelluksen { -app-name } uudelleen.
    *[other] { $count } seurainta on tällä hetkellä yhdistettynä. Päivitys keskeyttää seurannan ja käynnistää sovelluksen { -app-name } uudelleen.
    }
settings-about-updates-confirm_trackers-confirm = Päivitä ja käynnistä uudelleen
settings-about-updates-confirm_trackers-cancel = Jatka seurantaa
settings-about-updates-previous_error-title = Edellinen päivitys ei valmistunut
settings-about-updates-previous_error-dismiss = Hylkää
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = { $received } ladattu
settings-about-updates-package_status = Kuori { $shellVersion } (koontiversio { $shellBuild }) · Paketti { $packageVersion } (koontiversio { $packageBuild })
settings-about-updates-fast_ota_badge = Pikapäivitys
settings-about-updates-fast_ota_notice = Kevyt pakettipäivitys. Otetaan käyttöön nopealla uudelleenkäynnistyksellä ilman asennusohjelmaa.
settings-about-updates-package_next_launch = Valmis — otetaan käyttöön seuraavalla käynnistyksellä.
settings-about-updates-package_ready_notice = Tämä päivitys on ladattu, ja se otetaan automaattisesti käyttöön seuraavalla käynnistyksellä.
settings-about-updates-staged_package_notice = Paketti { $version } kanavalta { $channel } on jo ladattu, ja se otetaan käyttöön seuraavalla käynnistyksellä.
settings-about-updates-extensions_staged =
    { $count ->
    [one] 1 laajennuksen päivitys on valmiina ja otetaan käyttöön seuraavalla käynnistyksellä.
    *[other] { $count } laajennuksen päivitystä on valmiina ja otetaan käyttöön seuraavalla käynnistyksellä.
    }
app_update-title = Ohjelmistopäivitys
app_update-ready-title = Päivitys valmis
app_update-target_version = Kohdeversio { $version }
app_update-download_size = Latauskoko { $size }
app_update-later = Myöhemmin
app_update-downloading-heading = Ladataan päivitystä…
app_update-downloading-continue_running = { -app-name } jatkaa toimintaansa latauksen ja varmistuksen ajan.
app_update-download_background = Lataa taustalla
app_update-ready-question = Käynnistetäänkö uudelleen nyt uuden version asentamiseksi?
app_update-ready-later_hint = Jos odotat, ladattu päivitys säilyy valmiina asennettavaksi milloin tahansa.
app_update-ready-not_now = Ei nyt
app_update-restart_later = Käynnistä uudelleen myöhemmin
app_update-ready-restart_now = Käynnistä uudelleen ja asenna
app_update-steamvr_deferred_notice = SteamVR on käynnissä. { -app-name } päivittyy ja käynnistyy uudelleen nyt; jos OpenVR-ajuri muuttui, päivitys viimeistellään SteamVR:n sulkemisen jälkeen.
topbar-update-available = Päivitä { $version }
topbar-announcements = Ilmoitukset
topbar-announcements-unread = Ilmoitukset ({ $count } lukematta)
announcements-title = Ilmoitukset
announcements-unread_badge = { $count } lukematta
announcements-mark_all_read = Merkitse kaikki luetuiksi
announcements-refresh = Päivitä
announcements-close = Sulje
announcements-unread_section = Lukemattomat ({ $count })
announcements-read_section = Luetut ({ $count })
announcements-collapse = Tiivistä
announcements-expand = Laajenna
announcements-mark_read = Merkitse luetuksi
announcements-read_badge = Luettu
announcements-new_badge = Uusi
announcements-back = Takaisin
announcements-empty = Ei ilmoituksia vielä.
announcements-loading = Ladataan ilmoituksia…
announcements-error = Ilmoituksia ei voitu päivittää: { $error }
announcements-retry = Yritä uudelleen
announcements-category-event = Tapahtuma
announcements-category-notice = Tiedote
announcements-category-update = Päivitys
announcements-category-maintenance = Huolto
announcements-action_error = Lukutilaa ei voitu tallentaa: { $error }
settings-sidebar-plugins = Lisäosat
settings-plugins-panels_description = Aktiivisten lisäosien tarjoamat asetuspaneelit.
settings-plugins-panel_error = Lisäosan paneelia ei voitu näyttää: { $error }
settings-plugins-panel_retry = Yritä uudelleen
settings-plugins-page_unavailable = Tämä lisäosasivu ei ole käytettävissä.
settings-plugins-page_back = Takaisin aloitukseen
settings-plugins-enabled = Käytössä
settings-plugins-runtime-title = Ladatut NSH-laajennukset
settings-plugins-runtime-empty = Tässä istunnossa ei ole ladattuja NSH-laajennuksia.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Päivitä
settings-plugins-state-running = Käynnissä
settings-plugins-state-trial = Kokeilu
settings-plugins-state-incompatible = Yhteensopimaton
settings-plugins-state-failed = Epäonnistui
settings-plugins-state-unknown = Tuntematon
settings-plugins-state-disabled = Pois käytöstä
settings-plugins-state-paused = Keskeytetty
settings-plugins-requires-extension = Keskeytetty — edellyttää, että { $id } on käytössä.
settings-plugins-state-pending = Otetaan käyttöön seuraavalla käynnistyksellä
settings-plugins-runtime-restart_hint = Laajennuksen asentaminen, päivittäminen, käyttöönotto, poistaminen käytöstä tai poisto tulee voimaan, kun { -app-name } käynnistetään uudelleen.
settings-plugins-runtime-restart = Käynnistä uudelleen nyt
settings-plugins-uninstall = Poista asennus
settings-plugins-uninstall-cancel = Peruuta
settings-plugins-uninstall-confirm = Poistetaanko laajennuksen { $id } asennus? Sen tiedostot poistetaan tältä laitteelta.
settings-plugins-install-title = Asenna laajennus
settings-plugins-install-description = Pudota allekirjoitettu laajennuspaketti tähän tai valitse tiedosto. Laajennus voi tehdä kaiken, mitä { -app-name } voi, joten asenna vain paketteja, jotka luottamasi allekirjoittaja on allekirjoittanut. Se aktivoituu heti vahvistuksen jälkeen.
settings-plugins-install-drop_hint = Pudota laajennuspaketti (.nshpkg) tähän
settings-plugins-install-choose = Valitse paketti…
settings-plugins-install-filter = NSH-laajennuspaketti (.nshpkg)
settings-plugins-install-confirm = Asennetaanko { $name }?
settings-plugins-install-confirm_detail = { $id }, versio { $version } (koonti { $build }). Allekirjoitettu juuren { $signer } alla. Aktivoituu heti vahvistuksen jälkeen.
settings-plugins-install = Asenna
settings-plugins-runtime-dev_restart_hint = Käynnistä { -app-name } uudelleen manuaalisesti ottaaksesi laajennusmuutokset käyttöön.
settings-plugins-restart-blocked_update = Odota sovelluspäivityksen valmistumista ennen uudelleenkäynnistystä.
settings-plugins-state-uninstalling = Poistetaan uudelleenkäynnistyksessä
settings-plugins-state-disabling = Poistetaan käytöstä uudelleenkäynnistyksessä
settings-plugins-state-updating = Päivittyy uudelleenkäynnistyksessä
settings-plugins-install-too_large = Valittu tiedosto ylittää { $maxMb } MiB:n pakettikokorajan.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Laitehallinta on tällä hetkellä betavaiheessa, ja vastaanottimen hallintaa, anturien kalibrointia sekä laiteohjelmistopäivityksiä viimeistellään vielä. Tarkista laitteen tila ennen päivitystä, nollausta tai parituksen purkamista.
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
devices-tracker-write-only-settings = Jäljittimen lisäkomennot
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
devices-cal-accel-guide = Pidä jäljitintä paikallaan 18 eri asennossa missä tahansa järjestyksessä. Käytä esimerkiksi 6 tahkoa ja 12 särmää. Odota, että kukin asento tallentuu ennen kuin vaihdat asentoa.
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
devices-fw-reconcile-offline = Vastaanotin käynnistyy yhä uudelleen tai yhteys on katkennut. Odota hetki ja tarkista uudelleen.
devices-fw-reconcile-same-build = Vastaanotin on yhteydessä versiolla { $version }, joka vastaa edellistä koontiversiota. Jos asensit saman laiteohjelmiston uudelleen, päivitys on jo valmis.
devices-fw-reconcile-same-build-generic = Vastaanotin on yhteydessä samalla laiteohjelmistoversiolla kuin aiemmin. Jos asensit saman laiteohjelmiston uudelleen, päivitys on jo valmis.
devices-fw-reconcile-unconfirmed = Aktivointia ei vieläkään voitu vahvistaa. Tarkista vastaanottimen laiteohjelmistoversio alta tai yritä uudelleen.
devices-fw-reconcile-dismiss = Merkitse tarkistetuksi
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
devices-fw-usb-guide = Liitä laite USB-kaapelilla. Jos käytät UF2-muotoa, siirrä laite laiteohjelmiston päivitystilaan (DFU) ja odota, että asema tulee näkyviin.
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
devices-fw-usb-opendfu = Jos käytät OpenDFU:ta, siirrä vastaanotin DFU-tilaan. Valitse piirilevyä ja USB-porttia vastaava .hex-tiedosto.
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
devices-cal-3d-mag-legend = Vihreä: katettu · Syaani: nykyinen suunta ja jälki · Harmaa: jäljellä
devices-cal-3d-gyro-legend = X: punainen · Y: vihreä · Z: sininen. Kun alat kiertää jäljitintä, 3D-akseli asettuu kiertosuunnan mukaisesti.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = Yhteydessä: { $online } · Valittu: { $selected }
devices-fw-select-all = Valitse kaikki yhteydessä olevat
devices-fw-clear-selection = Tyhjennä valinta
devices-fw-reading = Luetaan laiteohjelmiston tietoja…
devices-fw-unavailable = Laiteohjelmiston tietoja ei ole saatavilla
devices-fw-offline = Lepotilassa / ei yhteyttä
devices-fw-matched-label = Osumat
devices-fw-sleeping =
    { $count ->
    [one] Yksi jäljitin on lepotilassa. Herätä se, jotta se tunnistetaan automaattisesti langatonta päivitystä varten.
    *[other] { $count } jäljitintä on lepotilassa. Herätä ne, jotta ne tunnistetaan automaattisesti langatonta päivitystä varten.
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
devices-fw-usb-empty = Liitä USB-laite UF2- tai OpenDFU-tilassa.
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
devices-tab-active = { $label } · Käynnissä
devices-dismiss = Sulje
devices-row-more = Lisää toimintoja laitteelle { $name }
devices-pair-slots = Paritettuja paikkoja: { $used } / { $max }
devices-channel-invalid-range = Anna kokonaisluku väliltä { $min }–{ $max }.
devices-channel-invalid-excluded = Vastaanotin ei salli kanavan { $channel } käyttöä.
devices-channel-filled = Kenttään on syötetty kanava { $channel }. Vaihda kanavaa ottamalla valinta käyttöön.
devices-channel-clear-warning = Kiinteä kanava-asetus poistetaan ja käyttöön palautuu automaattinen kanavanvalinta tai oletuskanava. Jäljittimien yhteys voi katketa hetkeksi ja muodostua uudelleen.
devices-fw-select-first = Valitse vasemmalta vähintään yksi laite, jotta voit ladata laiteohjelmiston ja tarkistaa sen yhteensopivuuden.
devices-fw-clear-finished = Poista valmistuneet listalta
devices-fw-active-title = Käynnissä olevat laiteohjelmistopäivitykset
devices-fw-group-trackers =
    { $count ->
    [one] 1 jäljitin
    *[other] { $count } jäljitintä
    }
devices-cal-batch-select-all = Valitse kaikki
devices-cal-batch-clear = Tyhjennä valinta
devices-cal-batch-progress = Laite { $current } / { $total }
devices-cal-manual-section = Herkkyyspoikkeamien manuaalinen säätö
devices-cal-mag-disabled-hint = Magnetometri on pois päältä. Kytke se päälle ennen kalibrointia.
devices-cal-3d-idle = Ei aloitettu · Aloita kalibrointi, jotta edistyminen tallentuu
devices-cal-3d-recording = Tallennetaan edistymistä
devices-cal-3d-done = Kattavuustavoite saavutettu
devices-cal-phase-identify = Tunnistetaan jäljitintä…
devices-cal-phase-wait-still = Pidä jäljitin paikallaan…
devices-cal-phase-retrim = Hienosäädetään anturia uudelleen…
devices-cal-phase-collect = Kerätään kalibrointinäytteitä…
devices-cal-phase-wait-pose = Aseta jäljitin asentoon { $pose } / 18 ja pidä se paikallaan
devices-cal-phase-capture-pose = Tallennetaan asentoa { $pose } / 18…
devices-cal-phase-pose-done = Asentoja tallennettu: { $count } / 18
devices-cal-phase-retry = Yritetään kalibrointivaihetta uudelleen…
devices-cal-phase-wait-rotation = Ala pyörittää jäljitintä valitun akselin ympäri
devices-cal-phase-record-rotation = Tallennetaan pyörimisliikettä…
devices-cal-phase-fit = Lasketaan kalibrointiparametreja…
devices-cal-phase-freeze = Lukitaan kalibrointimallia…
devices-cal-phase-validate = Tarkistetaan kalibrointitulosta…
devices-cal-phase-probation = Tarkistetaan vakautta…
devices-cal-phase-apply-pending = Otetaan kalibrointi käyttöön…
devices-cal-phase-confirm = Vahvistetaan kalibrointia…
devices-cal-phase-storage = Tallennetaan kalibrointitietoja flash-muistiin…
devices-cal-phase-coverage = Mitataan magneettikenttämittausten kattavuutta…
devices-dev-hid-paused = Keskeytetty
devices-dev-hid-clear = Tyhjennä luettelo
devices-dev-hid-reset-filters = Nollaa suodattimet
devices-dev-hid-cat-pose = Asento
devices-dev-hid-cat-info = Tiedot
devices-dev-hid-cat-status = Tila
devices-dev-hid-cat-registration = Rekisteröinti
devices-dev-hid-cat-command = Komento
devices-dev-hid-cat-commandAck = Komennon kuittaus (ACK)
devices-dev-hid-cat-trackerEvent = Jäljittimen tapahtuma
devices-dev-hid-cat-firmwareInfo = Laiteohjelmiston tiedot
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Konsoli
devices-dev-hid-cat-other = Muu
devices-dev-raw-recording = Kerätään tietoja
devices-dev-raw-copy-path = Kopioi polku
devices-dev-raw-slot-paired = Paikka { $slot } · { $name }
devices-dev-vqf-unsaved = Käyttöön ottamattomat muutokset
devices-dev-vqf-discard = Hylkää muutokset
devices-dev-vqf-yaml-dirty-hint = Ota muutokset käyttöön tai hylkää ne ennen YAML-tiedoston tuontia tai vientiä.
devices-dev-vqf-legend-lines = Viivat:
devices-dev-vqf-legend-bands = Alueet:
devices-pair-full = Kaikki { $max } paikkaa ovat käytössä. Vapauta paikka purkamalla yhden trackerin paritus.
devices-pair-identify-hint = Lopeta paritus tunnistaaksesi uudet trackerit.
devices-channel-use-current = Näytä ilmoitettu kanava
devices-cal-retry = Yritä uudelleen
devices-cal-mag-unconfirmed = Tracker ei vahvistanut magnetometrin muutosta. Tarkista kytkin ja yritä uudelleen.
devices-fw-receiver-selected = Vastaanotin valittu
devices-dev-raw-slot-offline = Paikka #{ $slot } · { $name } (offline)
devices-dev-raw-disconnected = { $serial } irrotettu
devices-dev-raw-manual-slot = Manuaalinen paikka
devices-dev-vqf-replace = Toisen tallenteen lataaminen hylkää ottamattomat VQF-asetukset.
devices-dev-vqf-discard-load = Hylkää ja lataa
devices-fw-cancel-batch = Peruuta erä
devices-pair-target-reached = Tavoite saavutettu. Lopeta valitsemalla ”Lopeta paritus”.
devices-wifi-forget-warning = Tämän Wi-Fi-laitteen unohtaminen poistaa kaikki sen anturit ja tyhjentää niiden tallennetut kehonosa-asetukset, kiinnityssuunnat ja nimet.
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

settings-plugins-device_action-unknown_actor = Laajennus
settings-plugins-device_action-confirm_title = Sallitaanko "{ $action }"?
settings-plugins-device_action-confirm_description = { $actor } haluaa suorittaa toiminnon "{ $action }" laitteella { $target }.
settings-plugins-device_action-confirm_allow = Salli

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
