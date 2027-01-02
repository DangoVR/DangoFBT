# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Łączenie z serwerem
websocket-connection_lost = Połączenie z serwerem zostało utracone. Próba ponownego połączenia...
websocket-connection_lost-desc = Wygląda na to, że serwer { -app-name } przestał działać. Sprawdź dzienniki i uruchom ponownie program
startup-port-in-use = Port trackerów jest zajęty
startup-port-busy = Zamknij aplikację korzystającą z tego portu i spróbuj ponownie.
startup-slimevr-running = SlimeVR Server korzysta z tego portu. Zamknięcie programu przerwie śledzenie w SlimeVR.
startup-close-slimevr = Zamknij SlimeVR Server i spróbuj ponownie
startup-closing-slimevr = Zamykanie programu SlimeVR Server…
startup-close-slimevr-failed = Nie udało się zamknąć programu SlimeVR Server. Zamknij go ręcznie i spróbuj ponownie.
websocket-timedout = Nie można połączyć się z serwerem
websocket-timedout-desc = Wygląda na to, że serwer { -app-name } uległ awarii lub upłynął limit czasu. Sprawdź dzienniki i uruchom ponownie program
websocket-report-question = Pomóż nam rozwiązać ten problem, wysyłając raport o błędzie.
websocket-report-send = Wyślij raport
websocket-report-sent = Raport wysłany. Dziękujemy!
websocket-error-close = Wyjdź ze { -app-name }
websocket-error-logs = Otwórz folder z logami

## Update notification
version_update-title = Dostępna jest nowa wersja: { $version }
version_update-description = Kliknięcie "{ version_update-update }" spowoduje pobranie instalatora { -app-name }.
version_update-update = Aktualizacja
version_update-close = Zamknij

## Tips
tips-find_tracker = Nie jesteś pewien, który tracker jest który? Potrząśnij trackerem, a podświetli on odpowiedni element.
tips-do_not_move_heels = Upewnij się, aby pięty nie ruszały się podczas nagrywania.
tips-file_select = Przeciągnij i upuść pliki, których chcesz użyć, lub <u>przeglądaj</u>.
tips-failed_webgl = Nie udało się zainicjalizować WebGL.

## Units
unit-meter = Metr
unit-foot = Stopa
unit-inch = Cal
unit-cm = cm

## Dropdown
dropdown_select-all = Zaznacz wszystko
dropdown_unselect-all = Odznacz wszystko

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Pokaż hasło
input-password-hide = Ukryj hasło

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Wyczyść plik
file_input-clear_folder = Wyczyść folder

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Otwórz dokumentację
titlebar-search = Szukaj
titlebar-settings = Otwórz ustawienia
titlebar-update = Pobierz aktualizację
titlebar-minimize = Minimalizuj
titlebar-maximize = Maksymalizuj
titlebar-close = Zamknij
titlebar-profiles = Profile
titlebar-profiles-tooltip = Przełącz profile ustawień i użytkownika
titlebar-profiles-settings = Ustawienia
titlebar-profiles-user = Użytkownik
titlebar-profiles-manage = Zarządzaj profilami

## Body parts
body_part-NONE = Nieprzypisany
body_part-HEAD = Głowa
body_part-NECK = Szyja
body_part-RIGHT_SHOULDER = Prawe ramię
body_part-RIGHT_UPPER_ARM = Prawy biceps
body_part-RIGHT_LOWER_ARM = Prawe przedramię
body_part-RIGHT_HAND = Prawa dłoń
body_part-RIGHT_UPPER_LEG = Prawe udo
body_part-RIGHT_LOWER_LEG = Prawa kostka
body_part-RIGHT_FOOT = Prawa stopa
body_part-UPPER_CHEST = Górna część klatki piersiowej
body_part-LOWER_CHEST = Dolna część klatki piersiowej
body_part-UPPER_WAIST = Górna część talii
body_part-LOWER_WAIST = Dolna część talii
body_part-HIP = Biodra
body_part-LEFT_SHOULDER = Lewe ramię
body_part-LEFT_UPPER_ARM = Lewy biceps
body_part-LEFT_LOWER_ARM = Lewe przedramię
body_part-LEFT_HAND = Lewa dłoń
body_part-LEFT_UPPER_LEG = Lewe udo
body_part-LEFT_LOWER_LEG = Lewe podudzie
body_part-LEFT_FOOT = Lewa stopa
body_part-LEFT_THUMB_METACARPAL = Śródręcze lewego kciuka
body_part-LEFT_THUMB_PROXIMAL = Lewy kciuk proksymalnie
body_part-LEFT_THUMB_DISTAL = Lewy kciuk dystalnie
body_part-LEFT_INDEX_PROXIMAL = Lewy wskazujący proksymalny
body_part-LEFT_INDEX_INTERMEDIATE = Lewy wsakzujący pośredni
body_part-LEFT_INDEX_DISTAL = Lewy wsakzujący dystalnie
body_part-LEFT_MIDDLE_PROXIMAL = Lewy środkowy proksymalny
body_part-LEFT_MIDDLE_INTERMEDIATE = Lewy środkowy pośredni
body_part-LEFT_MIDDLE_DISTAL = Lewy środkowy dystalny
body_part-LEFT_RING_PROXIMAL = Lewy pierścień proksymalnie
body_part-LEFT_RING_INTERMEDIATE = Lewy pierścień pośredni
body_part-LEFT_RING_DISTAL = Lewy pierścień dystalnie
body_part-LEFT_LITTLE_PROXIMAL = Lewy mały proksymalnie
body_part-LEFT_LITTLE_INTERMEDIATE = Lewy mały pośredni
body_part-LEFT_LITTLE_DISTAL = Lewy mały dystalnie
body_part-RIGHT_THUMB_METACARPAL = Prawy kciuk śródręcza
body_part-RIGHT_THUMB_PROXIMAL = Prawy kciuk proksymalny
body_part-RIGHT_THUMB_DISTAL = Prawy kciuk dystalny
body_part-RIGHT_INDEX_PROXIMAL = Prawy indeks proksymalny
body_part-RIGHT_INDEX_INTERMEDIATE = Prawy indeks pośredni
body_part-RIGHT_INDEX_DISTAL = Prawy dystalny wskaźnik
body_part-RIGHT_MIDDLE_PROXIMAL = Prawy środkowy proksymalny
body_part-RIGHT_MIDDLE_INTERMEDIATE = Prawy środkowy pośredni
body_part-RIGHT_MIDDLE_DISTAL = Prawy środkowy dystalny
body_part-RIGHT_RING_PROXIMAL = Prawy pierścień proksymalny
body_part-RIGHT_RING_INTERMEDIATE = Prawy pierścień pośredni
body_part-RIGHT_RING_DISTAL = Prawy pierścień dystalny
body_part-RIGHT_LITTLE_PROXIMAL = Prawy mały proksymalny
body_part-RIGHT_LITTLE_INTERMEDIATE = Prawy mały pośredni
body_part-RIGHT_LITTLE_DISTAL = Prawy mały dystalny
body_part-LEFT_BIG_TOE = Lewy duży palec stopy
body_part-LEFT_INDEX_TOE = Lewy drugi palec stopy
body_part-LEFT_MIDDLE_TOE = Lewy środkowy palec stopy
body_part-LEFT_RING_TOE = Lewy czwarty palec stopy
body_part-LEFT_LITTLE_TOE = Lewy mały palec stopy
body_part-RIGHT_TOES = Prawe palce stóp
body_part-RIGHT_BIG_TOE = Prawy duży palec stopy
body_part-RIGHT_INDEX_TOE = Prawy drugi palec stopy
body_part-RIGHT_MIDDLE_TOE = Prawy środkowy palec stopy
body_part-RIGHT_RING_TOE = Prawy czwarty palec stopy
body_part-RIGHT_LITTLE_TOE = Prawy mały palec stopy

## Proportions
skeleton_bone-NONE = Brak
skeleton_bone-NECK = Długość szyi
skeleton_bone-NECK-desc = To jest odległość od środka głowy do podstawy szyi.
    Aby go dostosować, przesuń głowę w górę i w dół, jakbyś kiwnął głową lub przechylić głowę
    po lewej i prawej stronie i zmodyfikuj go, aż jakikolwiek ruch w innych śledzących nie będzie znikomy.
skeleton_bone-torso_group = Długość tułowia
skeleton_bone-torso_group-desc = To jest odległość od podstawy szyi do bioder.
    Aby go dostosować, zmodyfikuj go w stojąco prosto, aż do wirtualnej linii bioder
    Zwykle z twoimi prawdziwymi.
skeleton_bone-UPPER_CHEST = Długość górnej części klatki piersiowej
skeleton_bone-UPPER_CHEST-desc = Jest to odległość od podstawy szyi do środka klatki piersiowej.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-torso_group }”, a następnie zmieniaj wartość w różnych pozycjach
    (siedząc, pochylając się, leżąc itp.), aż wirtualny kręgosłup dopasuje się do rzeczywistego.
skeleton_bone-LOWER_CHEST = Długość dolnej części klatki piersiowej
skeleton_bone-LOWER_CHEST-desc = Jest to odległość od środka klatki piersiowej do środka kręgosłupa.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-torso_group }”, a następnie zmieniaj wartość w różnych pozycjach
    (siedząc, pochylając się, leżąc itp.), aż wirtualny kręgosłup dopasuje się do rzeczywistego.
skeleton_bone-UPPER_WAIST = Długość górnej części talii
skeleton_bone-UPPER_WAIST-desc = Jest to odległość od środka kręgosłupa do punktu nieco powyżej pępka.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-torso_group }”, a następnie zmieniaj wartość w różnych pozycjach
    (siedząc, pochylając się, leżąc itp.), aż wirtualny kręgosłup dopasuje się do rzeczywistego.
skeleton_bone-LOWER_WAIST = Długość dolnej części talii
skeleton_bone-LOWER_WAIST-desc = Jest to odległość od punktu nieco powyżej pępka do punktu nieco poniżej niego.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-torso_group }”, a następnie zmieniaj wartość w różnych pozycjach
    (siedząc, pochylając się, leżąc itp.), aż wirtualny kręgosłup dopasuje się do rzeczywistego.
skeleton_bone-HIP = Długość bioder
skeleton_bone-HIP-desc = Jest to odległość od punktu nieco poniżej pępka do bioder.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-torso_group }”, a następnie zmieniaj wartość w różnych pozycjach
    (siedząc, pochylając się, leżąc itp.), aż wirtualny kręgosłup dopasuje się do rzeczywistego.
skeleton_bone-HIPS_WIDTH = Szerokość bioder
skeleton_bone-HIPS_WIDTH-desc = To jest odległość między początkiem nóg.
    Aby go dostosować, wykonaj pełny reset z nogami prosto i zmodyfikuj go aż do POW
    Twoje wirtualne nogi pasują do twoich prawdziwych w poziomie.
skeleton_bone-leg_group = Długość nóg
skeleton_bone-leg_group-desc = Jest to odległość od bioder do stóp.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-torso_group }”, a następnie zmieniaj wartość,
    aż wirtualne stopy znajdą się na tym samym poziomie co rzeczywiste.
skeleton_bone-UPPER_LEG = Długość górnej części nogi
skeleton_bone-UPPER_LEG-desc = Jest to odległość od bioder do kolan.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-leg_group }”, a następnie zmieniaj wartość,
    aż wirtualne kolana znajdą się na tym samym poziomie co rzeczywiste.
skeleton_bone-LOWER_LEG = Długość dolnej części nogi
skeleton_bone-LOWER_LEG-desc = Jest to odległość od kolan do kostek.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-leg_group }”, a następnie zmieniaj wartość,
    aż wirtualne kolana znajdą się na tym samym poziomie co rzeczywiste.
skeleton_bone-FOOT_DISTANCE = Wysokość kostki
skeleton_bone-FOOT_DISTANCE-desc = Pionowa odległość od osi obrotu kostki do podłogi.
skeleton_bone-FOOT_LENGTH = Długość stopy
skeleton_bone-FOOT_LENGTH-desc = To jest odległość od twoich kostek do twoich palców.
    Aby go dostosować, na palcach i zmodyfikuj, aż twoje wirtualne stopy pozostaną na miejscu.
skeleton_bone-FOOT_SHIFT = Przesunięcie stopy
skeleton_bone-FOOT_SHIFT-desc = Ta wartość to pozioma odległość od kolana do kostki.
    Przesuwa punkt zakotwiczenia stóp, aby dopasować je do różnych szkieletów awatarów.
    Aby ją dopasować, po kalibracji w grze przechyl stopę w dół. Jeśli noga opada,
    zwiększ tę wartość; jeśli unosi się do góry, zmniejsz ją. Po zmianie wykonaj ponowną kalibrację.
skeleton_bone-SHOULDERS_DISTANCE = Odległość ramion
skeleton_bone-SHOULDERS_DISTANCE-desc = Jest to pionowa odległość od podstawy szyi do barków.
    Aby ją dopasować, ustaw „{ skeleton_bone-UPPER_ARM }” na 0 i zmieniaj wartość, aż wirtualne trackery łokci
    wyrównają się w pionie z Twoimi rzeczywistymi barkami.
skeleton_bone-SHOULDERS_WIDTH = Szerokość ramion
skeleton_bone-SHOULDERS_WIDTH-desc = Jest to pozioma odległość między barkami.
    Aby ją dopasować, ustaw „{ skeleton_bone-UPPER_ARM }” na 0 i zmieniaj wartość, aż wirtualne trackery łokci
    wyrównają się w poziomie z Twoimi rzeczywistymi barkami.
skeleton_bone-arm_group = Długość ramion
skeleton_bone-arm_group-desc = Jest to odległość od barków do nadgarstków.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-SHOULDERS_DISTANCE }”, ustaw „{ skeleton_bone-HAND }”
    na 0, a następnie zmieniaj wartość, aż trackery dłoni wyrównają się z Twoimi nadgarstkami.
skeleton_bone-UPPER_ARM = Długość bicepsa
skeleton_bone-UPPER_ARM-desc = Jest to odległość od barków do łokci.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-arm_group }”, a następnie zmieniaj wartość, aż
    trackery łokci wyrównają się z Twoimi rzeczywistymi łokciami.
skeleton_bone-LOWER_ARM = Długość przedramienia
skeleton_bone-LOWER_ARM-desc = Jest to odległość od łokci do nadgarstków.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-arm_group }”, a następnie zmieniaj wartość, aż
    trackery łokci wyrównają się z Twoimi rzeczywistymi łokciami.
skeleton_bone-HAND = Długość dłoni
skeleton_bone-HAND-desc = Jest to odległość od nadgarstków do kostek dłoni.
    Aby ją dopasować, najpierw odpowiednio ustaw „{ skeleton_bone-arm_group }”, a następnie zmieniaj wartość, aż
    trackery dłoni wyrównają się w pionie z kostkami Twoich dłoni.

## Tracker reset buttons
reset-reset_all = Zresetuj wszystkie wymiary
reset-reset_all_warning-reset = Zresetuj proporcje
reset-reset_all_warning-cancel = Anuluj
reset-full = Pełny Reset
reset-mounting = Zresetuj położenie
reset-mounting-feet = Zresetuj mocowanie stóp
reset-mounting-toes = Kalibracja palców stóp
reset-mounting-fingers = Zresetuj mocowanie palców
reset-yaw = Reset odchylenia
reset-error-mounting-need_full_reset = Potrzebny jest pełny reset przed montażem
reset-error-yaw-need_full_reset = Potrzebny jest pełny reset przed resetem obrotu
reset-error-need_positional_head = Kalibracja krokiem wymaga gogli VR lub trackera pozycyjnego
reset-error-no_trackers = Brak dostępnych trackerów
reset-error-no_feet_tracker = Brak przypisanych lub dostępnych trackerów stóp

## Navigation bar
navbar-home = Strona Główna
navbar-devices = Devices
navbar-body_proportions = Proporcje Ciała
navbar-trackers_assign = Przydzielenie Trackerów
navbar-mounting = Kalibracja Pozycji
navbar-onboarding = Wstępna konfiguracja
navbar-recordings = Nagrania
navbar-settings = Ustawienia
navbar-connect_trackers = Połącz Urządzenia

## Biovision hierarchy recording
bvh-start_recording = Nagraj BVH
bvh-stop_recording = Zapisz nagranie BVH
bvh-recording = Nagrywanie...
bvh-open_error = Nie można otworzyć pliku BVH. Sprawdź ścieżkę i uprawnienia do zapisu.
bvh-save_title = Zapisz nagranie BVH

## Motion recording and playback
motion-title = Nagrania ruchu
motion-record = Rozpocznij nagrywanie
motion-open = Otwórz nagranie
motion-recent = Ostatnie nagrania
motion-forget = Usuń { $name } z listy ostatnich nagrań
motion-open-folder = Otwórz folder z nagraniem
motion-folder-error = Nie udało się otworzyć folderu.
motion-open-error = Nie udało się otworzyć pliku { $name }.
motion-record-description = Zapisz dane z trackerów, zmiany ustawień i kalibracje.
motion-open-description = Odtwórz plik .dangofbt_rec i przejrzyj poszczególne czynności.
motion-starting = Rozpoczynanie nagrywania…
motion-recording = Nagrywanie · { $time }
motion-saving = Zapisywanie nagrania…
motion-saved = Zapisano nagranie · { $time }
motion-error = Nagrywanie nie powiodło się · { $time }
motion-background = Nagrywanie trwa również na innych stronach. Na górnym pasku możesz je zatrzymać i zapisać nagranie.
motion-stop = Zatrzymaj i zapisz
motion-hide = Wróć do śledzenia
motion-review = Przejrzyj nagranie
motion-info = Liczba trackerów: { $count } · { $build } · { $platform }
motion-back = Zamknij nagranie
motion-incomplete = Nagrywanie zostało przerwane. Dostępna jest tylko odzyskana część nagrania.
motion-offline = Odtwarzanie offline
motion-comparison = Nagranie powstało w innej kompilacji aplikacji lub na innej platformie. Przy porównywaniu ruchów mogą wystąpić niewielkie różnice.
motion-timeline = Pozycja odtwarzania
motion-prev = Poprzednia klatka
motion-next = Następna klatka
motion-play = Odtwórz
motion-pause = Wstrzymaj
motion-rewind = { $seconds } s wstecz
motion-forward = { $seconds } s do przodu
motion-speed = Prędkość
motion-events = Zdarzenia
motion-inspect = Szczegóły
motion-excerpt = Fragment
motion-no-events = W tym nagraniu nie ma zdarzeń.
motion-in = Ustaw początek
motion-out = Ustaw koniec
motion-export = Zapisz fragment jako…
motion-exported = Zapisano fragment.

## Tracking pause
tracking-unpaused = Wstrzymaj śledzenie
tracking-paused = Wznów śledzenie

## Widget: Developer settings
widget-developer_mode = Tryb deweloperski
widget-developer_mode-high_contrast = Wysoki kontrast
widget-developer_mode-precise_rotation = Wyświetlanie dokładniejszej rotacji
widget-developer_mode-fast_data_feed = Szybkie przesyłanie danych
widget-developer_mode-raw_slime_rotation = Surowa rotacja

## Widget: IMU Visualizer
widget-imu_visualizer = Rotacja
widget-imu_visualizer-preview = Podgląd
widget-imu_visualizer-hide = Ukryj
widget-imu_visualizer-rotation_raw = Raw
widget-imu_visualizer-rotation_preview = Podgląd
widget-imu_visualizer-acceleration = Akceleracja
widget-imu_visualizer-position = Pozycja
widget-imu_visualizer-continuous_calibration = Ciągła kalibracja

## Tracker status
tracker-status-none = Brak Statusu
tracker-status-busy = Zajęty
tracker-status-error = Błąd
tracker-status-disconnected = Rozłączono
tracker-status-occluded = Zasłonięty
tracker-status-ok = OK
tracker-status-timed_out = Wygasły
tracker-status-sleeping = Uśpiony

## Tracker status columns
tracker-table-column-name = Nazwa
tracker-table-column-type = Typ
tracker-table-column-battery = Bateria
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Temp. °C
tracker-table-column-linear-acceleration = Akceleracja X/Y/Z
tracker-table-column-rotation = Rotacja X/Y/Z
tracker-table-column-position = Pozycja X/Y/Z
tracker-table-column-continuous_calibration = Ciągła kalibracja
tracker-table-column-url = URL
tracker-table-column-pairing_id = ID parowania

## Tracker rotation
tracker-rotation-front = Przód
tracker-rotation-front_left = Przedni lewy
tracker-rotation-front_right = Przedni prawy
tracker-rotation-left = Lewy
tracker-rotation-right = Prawy
tracker-rotation-back = Tył
tracker-rotation-back_left = Lewy tył
tracker-rotation-back_right = Prawy tył
tracker-rotation-custom = Własne
tracker-rotation-mounting_reset = (używa orientacji resetu montażu)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Producent
tracker-infos-display_name = Wyświetlana Nazwa
tracker-infos-custom_name = Niestandardowa Nazwa
tracker-infos-url = Adres URL trackera
tracker-infos-hardware_identifier = Identyfikator sprzętu
tracker-infos-mac_address = Adres MAC
tracker-infos-imu = Czujnik IMU
tracker-infos-board_type = Płyta główna
tracker-infos-network_version = Wersja protokołu
tracker-infos-pairing_id = ID parowania
tracker-infos-magnetometer = Magnetometr
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] Wyłączony
    [ENABLED] Włączony
    *[NOT_SUPPORTED] Nieobsługiwane
    }
tracker-infos-packet_loss = Utrata pakietów
tracker-infos-packets_lost = Utracone pakiety
tracker-infos-packets_received = Odebrane pakiety

## Tracker settings
tracker-settings-back = Wróć do listy trackerów
tracker-settings-title = Ustawienia Trackerów
tracker-settings-assignment_section = Przydzielanie
tracker-settings-assignment_section-description = Do jakiej części ciała przydzielony jest tracker.
tracker-settings-mounting_section = Położenie Trackera
tracker-settings-mounting_section-description = Gdzie zamontowany jest tracker?
tracker-settings-mounting_section-edit = Edytuj
tracker-settings-use_mag = Zezwól na magnetometr na tym trackerze

# Multiline!
tracker-settings-use_mag-description = Czy ten tracker ma używać swojego magnetometru do ograniczania dryfu, gdy korzystanie z magnetometru jest dozwolone? <b>Nie wyłączaj trackera podczas przełączania tej opcji!</b>

    Najpierw musisz zezwolić na używanie magnetometru, <magSetting>kliknij tutaj, aby przejść do ustawienia</magSetting>.
tracker-settings-use_mag-label = Pozwól na magnetometr

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Przesunięcie kości
tracker-settings-bone_offset_section-description = Przesunięcie kości względem tego trackera w metrach.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Nazwa Trackera
tracker-settings-name_section-description = Daj mu słodką nazwę :)
tracker-settings-name_section-placeholder = Lewa noga Yexo
tracker-settings-name_section-label = Nazwa Urządzenia
tracker-settings-name_section-save_error = Nie udało się zapisać nazwy trackera.
tracker-settings-forget = Zapomnij o trackerze
tracker-settings-forget-description = Odłącza tracker i usuwa go z aplikacji { -app-name } wraz z zapisanymi ustawieniami (częścią ciała, montażem, nazwą). Jeśli jest nadal włączony, pojawi się wśród nowych trackerów na stronie głównej, dzięki czemu będzie można dodać go ponownie.
tracker-settings-forget-label = Zapomnij o trackerze
tracker-settings-forget-modal-title = Zapomnieć ten tracker?
tracker-settings-forget-modal-cancel = Anuluj
tracker-settings-forget-modal-confirm = Zapomnij tracker
tracker-settings-imu_graphs-title = Dane trackera na żywo
tracker-settings-imu_graphs-raw_accel = Surowe przyspieszenie
tracker-settings-imu_graphs-linear_accel = Przyspieszenie liniowe
tracker-settings-imu_graphs-raw_rotation = Surowa rotacja
tracker-settings-imu_graphs-rotation = Rotacja
tracker-settings-imu_graphs-live-pause = Wstrzymaj podgląd na żywo
tracker-settings-imu_graphs-live-resume = Wznów podgląd na żywo
tracker-settings-update-unavailable-v2 = Nie znaleziono aktualizacji
tracker-settings-update-incompatible = Nie można zaktualizować. Niekompatybilne urządzenie lub wersja oprogramowania.
tracker-settings-update-low-battery = Nie można zaktualizować. Bateria poniżej 50%
tracker-settings-update-up_to_date = Aktualny
tracker-settings-update-blocked = Aktualizacja niedostępna; brak innych dostępnych wydań.
tracker-settings-update = Zaktualizuj teraz
tracker-settings-update-title = Wersja oprogramowania
tracker-settings-current-version = Aktualny
tracker-settings-latest-version = Najnowszy
tracker-settings-build-date = Data kompilacji
tracker-settings-bootloader = Bootloader
device-firmware-target = Płytka docelowa
device-firmware-size = Rozmiar firmware
device-firmware-ota = Protokół OTA
device-firmware-flash-base = Adres bazowy pamięci flash
device-firmware-refresh = Odśwież informacje o firmware
device-firmware-pending = Odświeżanie…
device-firmware-success = Odświeżono informacje
device-firmware-failed = Nie udało się odświeżyć informacji

## Dongle settings
dongle-infos-model = Model
dongle-infos-hardware_revision = Rewizja sprzętu
dongle-status-connected = Połączono
dongle-status-disconnected = Rozłączono
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Wróć do listy trackerów
dongle-settings-title = Ustawienia odbiornika
dongle-settings-name_section = Nazwa odbiornika
dongle-settings-name_section-description = Nadaj mu uroczą nazwę :3
dongle-settings-name_section-placeholder = Cosik USB Futury
dongle-settings-update = Zaktualizuj teraz
dongle-settings-update-title = Wersja oprogramowania
dongle-settings-paired_trackers = Sparowane trackery
dongle-settings-paired_trackers-empty = Brak trackerów sparowanych z tym odbiornikiem.
dongle-settings-pair = Sparuj tracker
dongle-settings-forget_tracker = Zapomnij
dongle-settings-forget_tracker_aria = Zapomnij { $name }
dongle-settings-telemetry-title = Telemetria na żywo
dongle-settings-telemetry-select_trackers = Wybierz trackery
dongle-settings-telemetry-select_trackers-summary = { $count } z { $total } trackerów
dongle-settings-telemetry-show_min_max = Min/Maks
dongle-settings-telemetry-chart_rssi = Siła sygnału (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Utrata pakietów · %
dongle-settings-telemetry-chart_gaps = Zdarzenia przerw w pakietach · luki pakietowe względem TPS
dongle-settings-telemetry-footnote = Zdarzenia przerw w pakietach oznaczają obszary, w których aktualizacje pakietów były opóźnione względem częstotliwości TPS trackera. Ciemniejsze i szersze znaczniki wskazują na dłuższy czas trwania przerw.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Wstrzymaj podgląd na żywo
dongle-settings-telemetry-live-resume = Wznów podgląd na żywo

## Tracker part card info
tracker-part_card-unassigned = Nieprzydzielony

## Body assignment menu
body_assignment_menu = Gdzie chcesz przypisać ten tracker?
body_assignment_menu-description = Wybierz miejsce gdzie tracker będzie przydzielony. Alternatywnie możesz ustawić wszystkie na raz.
body_assignment_menu-manage_trackers = Zarządzaj wszystkimi trackerami

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Ostrzeżenie:</b> Opaska na szyję może być śmiertelna, jeśli zostanie dopasowana zbyt ciasno,
    pasek może odciąć krążenie do głowy!
tracker_selection_menu-neck_warning-done = Rozumiem ryzyko
tracker_selection_menu-neck_warning-cancel = Anuluj

## Mounting menu
mounting_selection_menu = Gdzie chciałbyś ten tracker?
mounting_selection_menu-close = Zamknij

## Sidebar settings
settings-advanced_section = Ustawienia zaawansowane
settings-sidebar-profiles = Profile
settings-profiles-settings = Profile ustawień
settings-profiles-settings-description = Twoja konfiguracja: trackery, wyjścia, resety, skróty klawiszowe i wszystkie inne ustawienia. Przełączenie zastosuje je od razu.
settings-profiles-user = Profile użytkownika
settings-profiles-user-description = Osoba nosząca trackery: wzrost i proporcje ciała.
settings-profiles-new_settings = Nowy profil
settings-profiles-new_user = Nowy profil
settings-profiles-default_name = Profil { $n }
settings-profiles-start_from = Utwórz na podstawie
settings-profiles-start_from-defaults = Ustawienia domyślne
settings-profiles-start_from-copy = Kopia: { $name }
settings-profiles-name = Nazwa profilu
settings-profiles-create = Utwórz
settings-profiles-save = Zapisz
settings-profiles-cancel = Anuluj
settings-profiles-rename = Zmień nazwę
settings-profiles-duplicate = Duplikuj
settings-profiles-delete = Usuń
settings-profiles-delete-active = Wybierz inny profil, aby usunąć ten
settings-profiles-delete_action = Usuń
settings-profiles-delete_confirm = Usunąć „{ $name }”? Tej operacji nie można cofnąć.
settings-profiles-copy_name = { $name } kopia
settings-profiles-error-invalid_kind = Brakuje typu profilu.
settings-profiles-error-invalid_name = Nazwy mogą zawierać tylko litery, cyfry, spacje oraz znaki - i _, maksymalnie do 64 znaków.
settings-profiles-error-already_exists = Profil o tej nazwie już istnieje.
settings-profiles-error-not_found = Ten profil już nie istnieje.
settings-profiles-error-is_active = Nie można usunąć wybranego profilu. Najpierw wybierz inny.
settings-sidebar-search = Szukaj ustawień i stron
settings-sidebar-search-empty = Brak pasujących wyników
settings-sidebar-search-hint = Wpisz, aby przeszukać wszystkie ustawienia i strony
settings-sidebar-search-navigate = Nawiguj
settings-sidebar-search-open = Otwórz
settings-sidebar-search-close = Zamknij
settings-search-section-page = Strona
settings-search-manual_proportions = Ręczne proporcje
settings-sidebar-general = Ogólne
settings-sidebar-outputs = Wyjścia
settings-sidebar-routing = Routing kości
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Resety
settings-sidebar-continuous_calibration = Ciągła kalibracja
settings-sidebar-tracking = Śledzenie
settings-sidebar-trackers = Trackery
settings-sidebar-interface = Interfejs
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap i VMC
settings-sidebar-utils = Narzędzia
settings-sidebar-serial = Konsola szeregowa
settings-sidebar-logs = Logi
settings-sidebar-appearance = Wygląd
settings-sidebar-home = Strona Główna
settings-sidebar-checklist = Lista kontrolna
settings-sidebar-behavior = Zachowanie
settings-sidebar-firmware-tool = Narzędzie do oprogramowania sprzętowego DIY
settings-sidebar-vrc_warnings = Ostrzeżenia dotyczące konfiguracji VRChat
settings-sidebar-advanced = Zaawansowany

## Bone routing settings
settings-routing = Routing kości
settings-routing-description = Wybierz, co wysyła każde wyjście.
    SteamVR / Monado, VRChat OSC i VMC mogą otrzymywać różne zestawy części ciała.
settings-routing-mode = Tryb routingu
settings-routing-automatic-label = Automatyczny routing
settings-routing-automatic-description = Wysyła każdą kość do najlepszego wyjścia, aby nic nie było wysyłane dwukrotnie. Wyłącz tę opcję, aby samodzielnie wybrać wyjścia dla każdej kości.
settings-routing-bone = Kość
settings-routing-cell-required = Wymagana dla tego wyjścia
settings-routing-cell-unavailable = Wyjście jest niedostępne na tej platformie
settings-routing-cell-duplicate = Kość jest kierowana do wielu wyjść, co może powodować wyświetlanie zduplikowanych trackerów w aplikacjach
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] trafia
    [few] trafiają
    [many] trafiają
    *[other] trafiają
    } do wielu wyjść ({ $outputs }), co może powodować wyświetlanie zduplikowanych trackerów w aplikacjach.
settings-routing-outputs = Wyjścia
settings-routing-bones = Kości
settings-routing-bones-description = Wyłącz tryb automatyczny, aby samodzielnie wybrać kości dla każdego wyjścia.
settings-routing-legend-sent = Wysyłana
settings-routing-legend-not_sent = Obsługiwana, niewysyłana
settings-routing-legend-unsupported = Nieobsługiwana
settings-routing-legend-editable = Można przełączać
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = Przekierowano { $routed } z { $accepts } kości
settings-routing-output-badge-sending = Wysyłanie
settings-routing-output-sending-description = Połączono i odbiera dane kości.
settings-routing-output-badge-stopped = Nie działa
settings-routing-output-stopped-description = Sterownik SteamVR lub Monado nie jest połączony.
settings-routing-output-badge-idle = Bezczynne
settings-routing-output-idle-description = Włączone, ale nie znaleziono zdalnego punktu końcowego.
settings-routing-output-badge-off = Od
settings-routing-output-off-description = Wyłączone w ustawieniach tego wyjścia.
settings-routing-output-badge-empty = Brak przekierowań
settings-routing-output-empty-description = Włączone, ale nie przekierowano do niego żadnych kości.
settings-routing-output-badge-unavailable = Niedostępne
settings-routing-output-unavailable-description = To wyjście jest niedostępne na tej platformie.
settings-routing-group-spine = Kręgosłup i tułów
settings-routing-group-legs = Nogi
settings-routing-group-arms = Ramiona
settings-routing-group-fingers = Palce
settings-routing-row-left_fingers = Palce lewej dłoni
settings-routing-row-right_fingers = Palce prawej dłoni
settings-routing-group-toes = Palce stóp
settings-routing-row-left_toes = Palce lewej stopy
settings-routing-row-right_toes = Palce prawej stopy
settings-routing-hands-warning = Gdy podłączony jest zgodny kontroler, { -app-name } dostarcza dane o śledzonych stawach palców. Jeśli nie ma kontrolera, jego miejsce zajmuje wirtualna dłoń.
settings-routing-hands-question = Przesyłać dane tej dłoni do SteamVR?
settings-routing-hands-warning-cancel = Anuluj
settings-routing-hands-warning-done = Przekieruj dłonie
settings-routing-skeletal_hands = Aby śledzić palce, prześlij dane dłoni do SteamVR. Zgodne kontrolery zachowują swoje funkcje i dostarczają dane o stawach, które nie są śledzone.
settings-routing-legs-foot_merge_note = Dla wyjść wirtualnych trackerów trackery podudzia i stopy są łączone w jeden tracker stopy na każdą nogę, dlatego liczba wysyłanych trackerów może być mniejsza niż liczba noszonych. VMC nadal wysyła te kości osobno.
settings-routing-virtual_hand_suppressed-note = Śledzenie palców działa również podczas zastępczego śledzenia kontrolera. Bez kontrolera wirtualna dłoń wymaga IMU na nadgarstku i czujnika na palcu tej samej ręki.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Ustawienia sterownika SlimeVR używanego zarówno przez SteamVR, jak i Monado.
settings-driver-output_group = Wyjście
settings-driver-data_group = Wysyłane dane
settings-driver-enable = Umożliwiać
settings-driver-enable-description = Wysyłaj trackery do SteamVR lub Monado i odbieraj je przez sterownik SlimeVR. Gdy ta opcja jest wyłączona, nie będą one mogły połączyć się z { -app-name }.
settings-driver-status-title = Status
settings-driver-status-connection = Połączenie ze sterownikiem
settings-driver-status-badge-connected = Połączono
settings-driver-status-badge-waiting = Oczekiwanie
settings-driver-status-badge-disabled = Od
settings-driver-status-badge-unavailable = Niedostępne
settings-driver-status-badge-not_sending = Brak wysyłania
settings-driver-status-connection-connected = Sterownik jest połączony i odbiera Twoje trackery.
settings-driver-status-connection-input_only = Wysyłanie wirtualnych trackerów jest wyłączone; odbiór danych gogli i kontrolerów pozostaje aktywny.
settings-driver-status-connection-no_trackers = Sterownik jest połączony, ale żadne wirtualne trackery nie są wysyłane.
settings-driver-status-connection-waiting = Oczekiwanie na połączenie SteamVR lub Monado przez sterownik SlimeVR.
settings-driver-status-connection-disabled = Wyłączone, więc nic nie może się połączyć.
settings-driver-status-connection-unavailable = To wyjście nie jest obsługiwane na tej platformie.
settings-driver-status-trackers = Wirtualne trackery
settings-driver-status-trackers-count =
    { $count ->
    [one] 1 wirtualny tracker
    [few] { $count } wirtualne trackery
    *[other] { $count } wirtualnych trackerów
    }
settings-driver-status-trackers-off = Wysyłanie trackerów do SteamVR jest wyłączone. Dane gogli i kontrolerów nadal są odbierane.
settings-driver-status-trackers-empty-auto = Obecnie brak wirtualnych trackerów do automatycznego wysłania. Sprawdź przypisanie trackerów oraz «Routing kości».
settings-driver-status-trackers-empty-manual = Obecnie żadne wirtualne trackery nie są wysyłane. Sprawdź wybrane kości w «Routing kości» oraz ustawienia śledzenia dłoni.
settings-driver-foot_merge_note = Trackery podudzia i stopy są łączone w jeden tracker stopy na każdą nogę, dlatego SteamVR / Monado może pokazywać mniej trackerów niż nosisz.
settings-driver-bones = Wysyłane kości
settings-driver-bones-description = Lista kości wysyłanych przez to wyjście jest konfigurowana w Przekierowaniu kości.
settings-driver-bones-link = Otwórz Przekierowanie kości
settings-driver-velocity = Wysyłaj prędkość
settings-driver-velocity-description = Wysyłaj do sterownika dane prędkości liniowej i kątowej. Umożliwia to predykcję pozycji trackerów w SteamVR/Monado oraz zapewnia zgodność z aplikacjami wymagającymi tych danych.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Zastępcze śledzenie kontrolerów
settings-driver-controller_fallback-description = Steruj kontrolerami SteamVR za pomocą skalibrowanych trackerów IMU ramienia i dłoni, gdy optyczne śledzenie kontrolera zaniknie lub się rozjedzie. Wymaga wbudowanego sterownika OpenVR { -app-name }.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Włącz zastępcze śledzenie kontrolerów
settings-driver-controller_fallback-enable-description = Wymaga skalibrowanych trackerów IMU ramienia, przedramienia i dłoni dla każdej obsługiwanej ręki oraz gogli 6DoF. Wykonaj pełny reset, trzymając śledzone kontrolery, aby sparować sztywne przesunięcie.
settings-driver-controller_fallback-deadzone = Martwa strefa pozy
settings-driver-controller_fallback-deadzone-description = Próg odległości między pozycją z IMU a pozycją kontrolera, po którego przekroczeniu przejmowane jest śledzenie zastępcze.
settings-driver-controller_fallback-interpolation = Płynne przełączenie
settings-driver-controller_fallback-interpolation-description = Płynnie miesza pozycję i rotację kontrolera podczas wchodzenia w tryb zastępczy i wychodzenia z niego w zakresie interpolacji.
settings-driver-controller_fallback-interpolation_range = Zakres interpolacji
settings-driver-controller_fallback-interpolation_range-description = Maksymalna odległość, w obrębie której stosowane jest płynne mieszanie przy przełączeniu. Większe skoki są stosowane natychmiast.
steamvr-fingers-reconnect-left = Aby włączyć śledzenie palców, wyłącz i ponownie włącz lewy kontroler.
steamvr-fingers-reconnect-right = Aby włączyć śledzenie palców, wyłącz i ponownie włącz prawy kontroler.
steamvr-fingers-reconnect-both = Aby włączyć śledzenie palców, wyłącz i ponownie włącz oba kontrolery.
settings-driver-controller_fallback-left_hand = Lewy kontroler
settings-driver-controller_fallback-right_hand = Prawy kontroler
settings-driver-controller_fallback-virtual_hand_suppressed = Wirtualny tracker nadgarstka jest wstrzymany, aby uniknąć podwójnych póz. Śledzenie palców jest nadal dostępne.
settings-driver-controller_fallback-hook-peer_unsupported = Podłączony sterownik nie obsługuje rozszerzeń zastępczego śledzenia kontrolerów. Przełącz się na wbudowany sterownik OpenVR { -app-name }.
settings-driver-controller_fallback-hook-runtime_unsupported = Przechwytywanie pozy kontrolera nie jest obsługiwane na architekturze tej platformy.
settings-driver-controller_fallback-hook-install_failed = Nie udało się zainstalować haka pozy kontrolera SteamVR w tej sesji.
settings-driver-controller_fallback-state-unavailable = Niedostępne
settings-driver-controller_fallback-state-checking = Sprawdzanie
settings-driver-controller_fallback-state-needs_full_reset = Wymaga pełnego resetu
settings-driver-controller_fallback-state-pairing = Parowanie
settings-driver-controller_fallback-state-armed = W gotowości
settings-driver-controller_fallback-state-overriding = Tryb zastępczy aktywny
settings-driver-controller_fallback-state-recovering = Przekazywanie z powrotem
settings-driver-controller_fallback-state-suspended = Wstrzymane
settings-driver-controller_fallback-state_desc-unavailable = Śledzenie zastępcze nie jest aktywne dla tej ręki.
settings-driver-controller_fallback-state_desc-checking = Weryfikacja układu współrzędnych kontrolera względem SteamVR przed uzbrojeniem.
settings-driver-controller_fallback-state_desc-needs_full_reset = Wykonaj pełny reset, trzymając śledzony kontroler, aby sparować przesunięcie.
settings-driver-controller_fallback-state_desc-pairing = Przytrzymaj rękę nieruchomo przez chwilę, aby zablokować przesunięcie kontrolera względem dłoni.
settings-driver-controller_fallback-state_desc-armed = Monitorowanie optycznego śledzenia kontrolera; gotowość do przejęcia w razie utraty sygnału.
settings-driver-controller_fallback-state_desc-overriding = Sterowanie pozą kontrolera za pomocą trackerów IMU ramienia i dłoni.
settings-driver-controller_fallback-state_desc-recovering = Płynny powrót do natywnego śledzenia kontrolera.
settings-driver-controller_fallback-state_desc-suspended = Tymczasowo wstrzymane, gdy śledzenie jest zatrzymane lub dane IMU są nieaktualne.
settings-driver-controller_fallback-availability-missing_hand_imu = Przypisz fizyczny tracker IMU do tej dłoni.
settings-driver-controller_fallback-availability-missing_arm_imu = Przypisz fizyczne trackery IMU ramienia i przedramienia po tej stronie.
settings-driver-controller_fallback-availability-needs_imu_calibration = Najpierw wykonaj pełny reset, aby skalibrować IMU ramienia i dłoni.
settings-driver-controller_fallback-availability-source_unavailable = Co najmniej jeden tracker IMU ramienia lub dłoni jest offline albo niedostępny.
settings-driver-controller_fallback-availability-no_positional_head = Oczekiwanie na bieżącą pozycję gogli 6DoF.
settings-driver-controller_fallback-availability-depends_on_controller = Łańcuch ramienia zależy od kontrolera SteamVR; przypisz fizyczne IMU, aby uniknąć pętli sprzężenia zwrotnego.
settings-driver-controller_fallback-availability-paused = Śledzenie jest obecnie wstrzymane.
settings-driver-controller_fallback-availability-reset_in_progress = Trwa resetowanie.
settings-driver-controller_fallback-reason-tracking_lost = Utracono natywne śledzenie kontrolera; sterowanie z IMU.
settings-driver-controller_fallback-reason-stalled = Strumień póz natywnego kontrolera zatrzymał się; sterowanie z IMU.
settings-driver-controller_fallback-reason-diverged = Poza kontrolera odchyliła się poza martwą strefę; sterowanie z IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = Poruszaj lekko kontrolerem w polu widzenia, aby potwierdzić przywrócenie śledzenia optycznego.
settings-driver-controller_fallback-reason-native_model_disagreement = Natywny kontroler porusza się płynnie, ale nie zgadza się z pozą IMU; skalibruj ponownie, wykonując pełny reset.
settings-driver-controller_fallback-reason-transform_mismatch = Autotest układu współrzędnych kontrolera nie zgadzał się z surowymi pozami SteamVR; przejęcie wyłączono dla bezpieczeństwa.
settings-driver-controller_fallback-reason-no_controller = Nie wykryto podłączonego kontrolera SteamVR dla tej ręki.
settings-driver-controller_fallback-reason-space_unknown = Oczekiwanie na transformację przestrzeni gry na stojąco w SteamVR.
settings-driver-controller_fallback-reason-source_stale = Strumień póz IMU ramienia/dłoni stał się nieaktualny; oddano sterowanie natywnemu śledzeniu.
settings-driver-controller_fallback-reason-budget_exhausted = Upłynął limit czasu krótkiego zasłonięcia. Oczekiwanie na wznowienie śledzenia kontrolera.
settings-driver-controller_fallback-mode-two_imu_armed = Czujniki IMU na ramieniu i przedramieniu są gotowe przejąć śledzenie w razie krótkiego zasłonięcia.
settings-driver-controller_fallback-mode-two_imu_overriding = Podczas krótkiego zasłonięcia śledzenie prowadzą czujniki IMU na ramieniu i przedramieniu.

## Tracker mechanics
settings-general-mounting_method = Metoda kalibracji mocowania
settings-general-mounting_method-pose_only = Używane wyłącznie przy kalibracji mocowania za pomocą pozy.
settings-general-mounting_method-description = Wybierz metodę kalibracji mocowania do określenia orientacji założenia trackerów.
settings-general-tracker_mechanics-filtering = Filtrowanie
settings-general-tracker_mechanics-filtering-smoothing-strength = Siła wygładzania
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Wygładza ruch. Ustaw 0, aby wyłączyć.
settings-general-tracker_mechanics-filtering-prediction-strength = Siła predykcji
settings-general-tracker_mechanics-filtering-prediction-strength-description = Kompensuje opóźnienie. Ustaw 0, aby wyłączyć.
settings-general-fk_settings-reset_behaviour_group = Zachowanie resetu
settings-general-tracker_mechanics-yaw-reset-smooth-time = Czas wygładzania resetu odchylenia (0s wyłącza wygładzanie)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Wygładza obrót trackerów podczas wykonywania resetu osi Yaw. Wartość 0 s wyłącza wygładzanie.
settings-general-tracker_mechanics-save_mounting_reset = Zapisz pozycję trackerów na ciele
settings-general-tracker_mechanics-save_mounting_reset-description = Zapisuje kalibrację pozycji trackerów na ciele pomiędzy ponownymi uruchomieniami. Użyteczne¶
    podczas noszenia stroju, w którym trackery przymocowane sa na stałe. <b>Niezalecane dla zwykłych użytkowników z odpinanymi trackerami!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Automatyczny reset odchylenia na leżąco
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Automatycznie wyrównuje odchylenie poziome za pomocą osi podłużnych głowy i kości podczas leżenia na plecach lub na boku.
    Podczas resetu na boku trzymaj nogi wyprostowane, a podbródek neutralnie.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = Na iPadzie z czipem z serii M włącz SlimeNRF w Ustawienia → Ogólne → Sterowniki.
hid-forward-title = Zdalne odbiorniki
hid-forward-description = Odbieraj lub przekazuj odbiorniki USB SlimeNRF przez sieć.
hid-forward-host = Odbieraj
hid-forward-relay = Przekazuj
hid-forward-host-help = Używaj odbiorników podłączonych do innego urządzenia. Rozpocznij nasłuchiwanie i sparuj oba urządzenia.
hid-forward-relay-help = Przekaż odbiorniki USB do zaufanego hosta. Może nimi sterować i aktualizować ich oprogramowanie układowe.
hid-forward-name = Nazwa urządzenia
hid-forward-port = Port UDP
hid-forward-port-error = Wpisz numer portu od 1 do 65535.
hid-forward-target = Adres hosta lub link do parowania
hid-forward-search = Znajdź hosty
hid-forward-searching = Wyszukiwanie hostów w sieci…
hid-forward-verify = Porównaj kody na obu urządzeniach. Sparuj je tylko wtedy, gdy kody są identyczne.
hid-forward-match = Kody są zgodne
hid-forward-reject = Odrzuć
hid-forward-wait = Oczekiwanie na drugie urządzenie…
hid-forward-link-help = Użyj tego adresu do ręcznego parowania lub wyślij prywatnie jednorazowy link. Nowy link unieważnia poprzedni.
hid-forward-copy = Kopiuj link do parowania
hid-forward-cancel-link = Unieważnij link
hid-forward-trusted = Zaufane urządzenia
hid-forward-forget = Zapomnieć „{ $name }”?
hid-forward-remote = Zdalny
hid-forward-network = Straty w sieci { $loss }
hid-forward-radio = Straty radiowe { $loss }
hid-forward-jitter = Zmienność opóźnienia { $time }
hid-forward-redundancy = Redundancja { $mode }
hid-forward-permission = Dostęp do sieci lokalnej
hid-forward-permission-help = Zezwól na dostęp, aby wykrywać urządzenia i łączyć się z hostem w sieci.
hid-forward-allow = Zezwól na dostęp
hid-forward-awake = Nie wyłączaj ekranu podczas przekazywania
hid-forward-awake-help = Wi-Fi o niskim opóźnieniu działa tylko przy włączonym ekranie i aplikacji na pierwszym planie.
hid-forward-active = Aktywne trackery i przekazywane odbiorniki · { $count }
hid-forward-invalid-target = Podaj prawidłowy adres i port hosta lub link do parowania.
hid-forward-denied = Parowanie odrzucono lub upłynął jego czas. Zacznij od nowa na obu urządzeniach.
hid-forward-pin-changed = Tożsamość hosta uległa zmianie. Sprawdź urządzenie przed usunięciem zapisanej tożsamości.
hid-forward-interfaces = Dostępne interfejsy
hid-forward-redundancy-mode = Redundancja ruchu
hid-forward-redundancy-mode-help = Tryb automatyczny włącza kopie pakietów tylko po wykryciu utraty w sieci. Wymuś stały poziom przy zakłóconym Wi-Fi lub do testów.
hid-forward-redundancy-auto = Automatyczny
hid-forward-redundancy-off = Wyłączona
hid-forward-redundancy-copy1 = Wymuś Copy-1
hid-forward-redundancy-copy2 = Wymuś Copy-2
hid-forward-battery = Zużycie baterii w tle
hid-forward-battery-restricted = Zoptymalizowane
hid-forward-battery-unrestricted = Bez ograniczeń
hid-forward-battery-restricted-help = Optymalizacja baterii może wstrzymać lub rozłączyć przekazywanie po wygaszeniu ekranu. Zezwól na działanie w tle bez ograniczeń, aby utrzymać stabilne połączenie przy wyłączonym ekranie.
hid-forward-battery-unrestricted-help = Działanie w tle bez ograniczeń jest włączone. Niektóre urządzenia mogą nadal ograniczać opóźnienia Wi-Fi lub zasilanie USB przy wyłączonym ekranie.
hid-forward-battery-allow = Zezwól bez ograniczeń
hid-forward-service-inactive = Usługa śledzenia Androida na pierwszym planie nie działa. Otwórz aplikację ponownie lub zezwól na powiadomienia i działanie w tle w ustawieniach systemu.
settings-general-tracker_mechanics-magnetometer_group = Magnetometr · Trackery Wi-Fi
settings-general-tracker_mechanics-connection_group = Połączenie
settings-general-tracker_mechanics-use_mag_on_all_trackers = Użyj magnetometru na wszystkich trackerach IMU, które go obsługują
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Używa magnetometru we wszystkich trackerach z kompatybilnym oprogramowaniem, co zmniejsza dryf w stabilnym środowisku magnetycznym.
    Można wyłączyć osobno w ustawieniach każdego trackera. <b>Nie wyłączaj żadnego trackera podczas przełączania tej opcji!</b>
settings-general-tracker_mechanics-trackers_over_usb = Trackery przez USB
settings-general-tracker_mechanics-trackers_over_usb-description = Włącza odbieranie danych HID z trackerów przez USB. Upewnij się, że podłączone trackery mają włączone <b>połączenie przez HID</b>!
settings-general-tracker_mechanics-timeout_delay = Limit czasu rozłączenia
settings-general-tracker_mechanics-timeout_delay-description = Czas po utracie połączenia, po którym tracker zostanie oznaczony jako „{ tracker-status-disconnected }”.
settings-continuous_calibration-description = Każdy 6-osiowy tracker sam koryguje dryf kierunku (yaw) w bezruchu. Podczas ruchu kalibracja wykorzystuje ruch stawów i przesunięcie tułowia. Szybkie obroty i uderzenia wstrzymują korekcję nóg. Trackery z magnetometrem lub odniesieniem optycznym zachowują własny kierunek.
settings-continuous_calibration-enabled-label = Włącz ciągłą kalibrację
settings-continuous_calibration-enabled-label-description = Włącza lub wyłącza automatyczną stabilizację dryfu kierunku we wszystkich 6-osiowych trackerach IMU bez kierunku odniesienia. Wyłączenie usuwa wyuczone korekcje kierunku.
settings-continuous_calibration-status_group = Status
settings-continuous_calibration-status-correction = Korekcja
settings-continuous_calibration-status-position = Aktualnie wykryta pozycja
settings-continuous_calibration-position-unknown = Nierozpoznana
settings-continuous_calibration-position-standing = Stojąca
settings-continuous_calibration-position-sitting = Siedząca
settings-continuous_calibration-position-flat = Na podłodze
settings-continuous_calibration-position-kneeling = Klęcząca
settings-continuous_calibration-trackers-missing = Brak trackera dla: { $parts }.
settings-continuous_calibration-status-badge-disabled = Wyłączone
settings-continuous_calibration-status-badge-correcting = Aktywna
settings-continuous_calibration-status-badge-not_correcting = Brak korekcji
settings-continuous_calibration-status-text-disabled = Włącz ciągłą kalibrację, aby automatycznie stabilizować dryf kierunku 6-osiowych trackerów IMU.
settings-continuous_calibration-status-text-correcting = Kalibracja zachowuje ostatnią korekcję, gdy ruch utrudnia pomiar dryfu.
settings-continuous_calibration-trackers_group = Aktywne trackery
settings-continuous_calibration-tracker-tracking = Śledzenie
settings-continuous_calibration-tracker-bypass-mag = Magnetometr
settings-continuous_calibration-tracker-bypass-ref = Odniesienie optyczne
settings-continuous_calibration-tracker-none = Nie podłączono jeszcze żadnych przypisanych trackerów.
settings-continuous_calibration-tracker-sigma = Niepewność ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Mocowanie ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Poruszające się trackery nie są korygowane w tej pozie.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Gotowa
settings-continuous_calibration-status-badge-pose-not_recorded = Nienagrana
settings-continuous_calibration-status-badge-pose-disabled = Wyłączona
settings-continuous_calibration-status-badge-pose-unknown = Nierozpoznana
settings-continuous_calibration-status-pose-ready = Poruszające się trackery mogą być korygowane za pomocą tej pozy.
settings-continuous_calibration-status-pose-not_recorded = Nagraj tę pozę, aby poruszające się trackery mogły być w niej korygowane.
settings-continuous_calibration-status-pose-disabled = Ta poza jest wyłączona, więc poruszające się trackery nie są w niej korygowane.
settings-continuous_calibration-status-pose-unknown = Twoja pozycja nie pasuje do żadnej pozy, więc poruszające się trackery nie są korygowane.
settings-continuous_calibration-status-largest_correction = Największa korekcja
settings-continuous_calibration-status-largest_correction-part = { $part }, od ostatniego resetu.
settings-continuous_calibration-status-largest_correction-none = Od ostatniego resetu żaden tracker nie był korygowany.
settings-continuous_calibration-status-largest_correction-off = Gdy ciągła kalibracja jest wyłączona, korekcja nie działa.
settings-continuous_calibration-poses_group = Swobodne pozy
settings-continuous_calibration-poses_group-description = Stay Aligned musi wiedzieć, jak układają się Twoje nogi w każdej pozie, w której grasz. Nagraj te, których używasz. Używane są tylko nogi i tułów; ramiona i dłonie mogą znajdować się w dowolnym miejscu.
settings-continuous_calibration-pose-standing = Na stojąco
settings-continuous_calibration-pose-standing-description = Stań swobodnie z nogami w naturalnym rozstawie.
settings-continuous_calibration-pose-sitting = Siedząc na krześle
settings-continuous_calibration-pose-sitting-description = Usiądź swobodnie na krześle ze stopami opartymi na podłodze.
settings-continuous_calibration-pose-flat = Siedząc na podłodze lub leżąc na plecach
settings-continuous_calibration-pose-flat-description = Usiądź swobodnie na podłodze z nogami wyciągniętymi przed siebie.
settings-continuous_calibration-badge-recorded = Nagrana
settings-continuous_calibration-badge-not_recorded = Nienagrana
settings-continuous_calibration-badge-default = Domyślna
settings-continuous_calibration-record = Nagraj
settings-continuous_calibration-record_again = Nagraj ponownie
settings-continuous_calibration-toggle-record_first = Najpierw nagraj tę pozę
settings-continuous_calibration-debug-label = Debugowanie
settings-continuous_calibration-debug-description = Dołącz ustawienia przy zgłaszaniu problemów z ciągłą kalibracją.
settings-continuous_calibration-debug-copy-label = Skopiuj ustawienia do schowka
settings-continuous_calibration-debug-copy-short = Kopiuj

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Anuluj
settings-continuous_calibration-recorder-step-trackers = Trackery
settings-continuous_calibration-recorder-step-full_reset = Pełny reset
settings-continuous_calibration-recorder-step-mounting = Kalibracja mocowania
settings-continuous_calibration-recorder-step-feet_mounting = Kalibracja stóp
settings-continuous_calibration-recorder-step-record = Nagraj pozę
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned wymaga trackera na klatce piersiowej, talii lub biodrach oraz trackerów na obu udach i obu kostkach.
settings-continuous_calibration-recorder-trackers-assign = Przypisz trackery
settings-continuous_calibration-recorder-full_reset-intro = Pozy są mierzone na podstawie skalibrowanych trackerów, więc najpierw wymagany jest pełny reset.
settings-continuous_calibration-recorder-mounting-intro = Kierunek nóg jest mierzony na podstawie sposobu zamocowania trackerów, więc najpierw trzeba je skalibrować.
settings-continuous_calibration-recorder-feet_mounting-intro = Kąty stóp są mierzone na podstawie sposobu zamocowania trackerów na stopach, a stopy mają własną kalibrację.
settings-continuous_calibration-recorder-arms = Ramiona i dłonie mogą być w dowolnym miejscu.
settings-continuous_calibration-recorder-record-step-0 = 1. Naciśnij „Start”, a następnie przyjmij pozę.
settings-continuous_calibration-recorder-record-step-1 = 2. Nie ruszaj się. Poza zostanie zapisana, gdy wszystkie trackery będą w bezruchu.
settings-continuous_calibration-recorder-start = Start
settings-continuous_calibration-recorder-start_over = Zacznij od nowa
settings-continuous_calibration-recorder-try_again = Spróbuj ponownie
settings-continuous_calibration-recorder-redo_preparation = Powtórz przygotowanie
settings-continuous_calibration-recorder-live-hold = Utrzymuj pozę i nie poruszaj trackerami.
settings-continuous_calibration-recorder-live-wrong_pose = Nieprawidłowa poza.
settings-continuous_calibration-recorder-live-detected = Wykryto: { $position }.
settings-continuous_calibration-recorder-live-not_still = Niektóre trackery nie pozostały w bezruchu.
settings-continuous_calibration-recorder-live-missing = Brakuje niektórych trackerów.
settings-continuous_calibration-recorder-live-not_calibrated = Najpierw musisz zresetować swoje trackery.
settings-continuous_calibration-recorder-part-upper_body = Górna część ciała
settings-continuous_calibration-recorder-state-still = W bezruchu
settings-continuous_calibration-recorder-state-moving = W ruchu

## Keybinds Page
settings-keybinds-description = Zmień przypisania skrótów klawiszowych
keybind_config-keybind_name = Skrót
keybind_config-keybind_value = Kombinacja
keybind_config-keybind_delay = Opóźnienie (sekundy)
settings-keybinds_full-reset = Pełny reset
settings-keybinds_yaw-reset = Reset osi Yaw
settings-keybinds_mounting-reset = Reset mocowania
settings-keybinds_feet-mounting-reset = Reset mocowania stóp
settings-keybinds_pause-tracking = Wstrzymaj śledzenie
settings-keybinds_reset-all-button = Zresetuj wszystko
settings-keybinds-system-managed-description = Twoje środowisko graficzne samo zarządza skrótami globalnymi, więc musisz je zmienić w ustawieniach systemowych.
settings-keybinds-open-system-settings-button = Otwórz ustawienia systemowe
settings-keybinds-system-managed-hint = Ustaw w ustawieniach systemowych
settings-keybinds-unsupported-description = Globalne skróty klawiszowe nie są obsługiwane na tej platformie.
settings-sidebar-keybinds = Skróty klawiszowe
settings-keybinds-recorder-modal-title = Przypisz skrót dla
settings-keybinds-recorder-modal-unbind-button = Usuń przypisanie
settings-keybinds-recorder-modal-done-button = Gotowy
settings-keybinds-recorder-modal-cancel-button = Anuluj
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Już używane przez: { $name }
settings-keybinds-click-to-record = Kliknij, aby nagrać skrót
settings-keybinds-change-shortcut = Kliknij, aby zmienić skrót
settings-keybinds-reset-single = Przywróć domyślny skrót
settings-reset-single = Przywróć domyślną wartość tego ustawienia
settings-keybinds-recorder-hint-recording = Przytrzymaj wybrane klawisze, a następnie je puść
settings-keybinds-error-unsupported-key = Tego klawisza nie można użyć w skrócie
settings-keybinds-error-add-modifier = Przytrzymaj Ctrl, Alt lub Super razem z tym klawiszem

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Klip podłogowy

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Korekta jazdy na łyżwach
settings-general-fk_settings-leg_tweak-toe_snap = Pstryknięcie palcem
settings-general-fk_settings-leg_tweak-foot_plant = Korekta stopy
settings-general-fk_settings-leg_tweak-skating_correction-amount = Siła korekcji efektu jazdy na łyżwach
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Wyższa wartość zapewnia silniejszą korekcję kosztem dokładności przy niektórych ruchach.
settings-general-fk_settings-leg_tweak-skating_correction-description = Koryguje ślizganie się stóp, ale może zmniejszyć dokładność przy niektórych ruchach.
settings-general-fk_settings-leg_tweak-floor_clip-description = Zapobiega przenikaniu stóp przez podłogę, unosząc je w górę, gdy do tego dochodzi.
settings-general-fk_settings-leg_tweak-toe_snap-description = Gdy nie używasz trackerów stóp, szacuje obrót stóp podczas stawania na palcach.
settings-general-fk_settings-leg_tweak-foot_plant-description = Gdy nie używasz trackerów stóp, utrzymuje stopy równolegle do podłoża podczas kontaktu z nim.
settings-general-fk_settings-leg_fk = Śledzenie nóg
settings-general-fk_settings-knee_separation = Kąt rozstawu kolan
settings-general-fk_settings-knee_separation-description = Wartości dodatnie rozsuwają kolana, a ujemne je zbliżają. Kąt dotyczy każdego uda z osobna.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Wymuś kalibracje mocowania stóp
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Wymuś kalibracje montażu stóp podczas kalibracji pozycji.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Kąt odchylenia stóp na zewnątrz przy kalibracji pozą
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Zakładany kąt wykręcenia stóp na zewnątrz podczas kalibracji położenia pozą. Domyślnie 0 stopni.
settings-general-fk_settings-constraints_group = Ograniczenia
settings-general-fk_settings-enforce_joint_constraints = Limity szkieletowe
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Zapobiega obracaniu się stawów poza ich limit
settings-general-fk_settings-position_group = Śledzenie pozycji
settings-general-fk_settings-ik = Dane pozycji
settings-general-fk_settings-ik-use_position-description = Używa w IK danych o pozycji z trackerów, które je dostarczają. Po włączeniu tej opcji wykonaj pełny reset i ponownie skalibruj śledzenie w grze.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Resetuj orientację HMD
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Resetuje pionowy obrót gogli VR podczas pełnego resetu. Przydatne przy noszeniu gogli na czole do VTubingu lub mocapu. Nie włączaj do zwykłej gry w VR.
settings-general-fk_settings-arms_mounting_reset_mode = Tryb resetu mocowania ramion
settings-general-fk_settings-arms_mounting_reset_mode-description = Zmień oczekiwaną pozę ramion podczas resetu mocowania.
settings-general-fk_settings-arms_mounting_reset_mode-back = Do tyłu
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Wymaga skierowania ramion do tyłu, a przedramion do przodu. Zalecane do VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = Poza T
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Wymaga uniesienia ramion na boki.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Do przodu
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Wymaga uniesienia ramion do przodu. Zalecane do VTubingu.
settings-general-fk_settings-skeleton_settings-ratios = Proporcje szkieletu
settings-general-fk_settings-skeleton_settings-ratios-description = Dostosuj zachowanie szkieletu. Po zmianie tych ustawień konieczne może być ponowne dopasowanie proporcji.
settings-general-fk_settings-skeleton_settings-spine_curvature = Krzywizna kręgosłupa
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Stopień wyginania się kręgosłupa przy pochylaniu zamiast pozostawania prostym. Użyj niższej wartości dla sztywniejszych ruchów lub wyższej dla bardziej elastycznych.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Szacuj brakujące trackery kręgosłupa od góry do dołu
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Dla brakujących trackerów kręgosłupa: jak bardzo polegać na dolnych trackerach zamiast górnych. Użyj niższej wartości dla lepszej izolacji bioder lub wyższej, aby zwiększyć stabilność w pozycji leżącej.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Interpoluj skręt ud na podstawie skrętu łydek
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Jak bardzo skręt ud podąża za skrętem łydek. Użyj niższej wartości do motion capture lub wyższej do VR.
settings-general-fk_settings-knee_alignment = Kompensacja ustawienia podudzia
settings-general-fk_settings-knee_alignment-description = Kompensuje koślawość lub szpotawość nachylenia podudzia osobno w pozycji stojącej i przy zgięciu kolan o 90°. Wartości dodatnie odchylają kostki na zewnątrz, a ujemne do wewnątrz.
settings-general-fk_settings-knee_alignment-standing_left = Lewe podudzie (stojąc)
settings-general-fk_settings-knee_alignment-standing_left-description = Przesunięcie przechyłu lewej goleni na zewnątrz (+) lub do wewnątrz (-) podczas stania prosto.
settings-general-fk_settings-knee_alignment-standing_right = Prawe podudzie (stojąc)
settings-general-fk_settings-knee_alignment-standing_right-description = Przesunięcie przechyłu prawej goleni na zewnątrz (+) lub do wewnątrz (-) podczas stania prosto.
settings-general-fk_settings-knee_alignment-bent_left = Lewe podudzie (zgięcie 90°)
settings-general-fk_settings-knee_alignment-bent_left-description = Przechył lewej goleni na zewnątrz (+) lub do wewnątrz (-) przy kolanie zgiętym o 90° (np. siedząc).
settings-general-fk_settings-knee_alignment-bent_right = Prawe podudzie (zgięcie 90°)
settings-general-fk_settings-knee_alignment-bent_right-description = Przechył prawej goleni na zewnątrz (+) lub do wewnątrz (-) przy kolanie zgiętym o 90° (np. siedząc).
settings-general-fk_settings-self_localization-title = Tryb Mocap
settings-general-fk_settings-self_localization-description = Szacuje przemieszczenie ciała, gdy pozycja głowy jest nieznana. Zmierzona pozycja głowy ma pierwszeństwo. Ten tryb jest opcjonalny zarówno dla BVH, jak i VMC.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Akcje trackerów
settings-general-gesture_control-description = Umożliwia wyzwalanie resetów przez stuknięcie modułu śledzącego. Układ śledzący znajdujący się najwyżej na tułowiu służy do resetowania odchylenia, układ śledzący znajdujący się najwyżej na lewej nodze służy do pełnego resetu, a układ śledzący znajdujący się najwyżej na prawej nodze służy do resetowania montażu. Należy wspomnieć, że stuknięcia muszą nastąpić w ciągu 0,6 sekundy, aby zostały zarejestrowane.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] 1 stuknięcie
    [few] { $amount } stuknięcia
    [many] { $amount } stuknięć
    *[other] { $amount } stuknięć
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 tracker
    [few] 2 trackery
    [many] { $amount } trackery
    *[other] { $amount } trackery
    }
settings-general-gesture_control-BUTTON = Przycisk
settings-general-gesture_control-TAP = Stuknięcie
settings-general-gesture_control-BOTH = Oba
settings-general-gesture_control-column-action = Akcja
settings-general-gesture_control-column-tracker = Tracker
settings-general-gesture_control-column-method = Metoda
settings-general-gesture_control-column-taps = Stuknięcia
settings-general-gesture_control-column-delay = Opóźnienie
settings-general-gesture_control-yawReset-name = Reset odchylenia (Yaw)
settings-general-gesture_control-fullReset-name = Pełny reset
settings-general-gesture_control-mountingReset-name = Kalibracja mocowania

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Liczba trackerów powyżej progu stuknięć
settings-general-gesture_control-numberTrackersOverThreshold-description = Zwiększ tę wartość, jeśli wykrywanie stuknięć nie działa. Nie ustawiaj jej wyżej, niż to konieczne, aby uniknąć fałszywych wyzwoleń.

## Appearance settings
settings-interface-appearance = Wygląd
settings-interface-appearance-text_group = Tekst
settings-interface-appearance-language_group = Język
settings-utils-advanced-developer_group = Deweloperskie
settings-general-interface-dev_mode = Tryb deweloperski
settings-general-interface-dev_mode-description = Ten tryb przydaje się do sprawdzania większej ilości danych.
settings-general-interface-theme = Motyw kolorystyczny
settings-general-interface-theme-description = Kolory używane w całym interfejsie.
settings-general-interface-lang = Wybierz Język
settings-general-interface-lang-description = Zmień podstawowy język jaki chcesz używać
settings-general-interface-lang-placeholder = Wybierz język, który będziesz używać

# Keep the font name untranslated
settings-interface-appearance-font = Czcionka interfejsu użytkownika
settings-interface-appearance-font-description = Spowoduje to zmianę czcionki używanej przez interfejs
settings-interface-appearance-font-placeholder = Domyślna czcionka
settings-interface-appearance-font-os_font = Czcionka systemu operacyjnego
settings-interface-appearance-font-dangofbt_font = Domyślna czcionka
settings-interface-appearance-font_size = Skalowanie czcionki
settings-interface-appearance-font_size-description = Wpływa to na rozmiar czcionki całego interfejsu z wyjątkiem tego panelu ustawień

## Notification settings
settings-general-interface-feedback_sound = Dźwięk zwrotny
settings-general-interface-feedback_sound-description = Ta opcja odtworzy dźwięk, gdy reset zostanie uruchomiony
settings-general-interface-feedback_sound-volume = Poziom głośności dzwięku zwrotnego
settings-general-interface-feedback_sound-volume-description = Głośność dźwięku resetu.
settings-general-interface-connected_trackers_warning = Ostrzeżenie o podłączonych trackerach
settings-general-interface-connected_trackers_warning-description = Ta opcja wyświetli wyskakujące okienko za każdym razem, gdy spróbujesz wyjść ze { -app-name }, mając jeden lub więcej podłączonych trackerów. Przypomina o wyłączeniu trackerów, gdy skończysz, aby wydłużyć żywotność baterii.

## Behavior settings
settings-interface-behavior = Zachowanie
settings-interface-notifications = Powiadomienia
settings-interface-behavior-desktop_group = Pulpit
settings-interface-behavior-input_group = Wejście
settings-interface-behavior-privacy_group = Prywatność
settings-general-interface-use_tray = Minimalizuj do zasobnika systemowego
settings-general-interface-use_tray-description = Pozwala zamknąć okno bez wyłączania serwera { -app-name }, aby używać trackerów bez interfejsu graficznego.
settings-general-interface-discord_presence = Udostępniaj aktywność na Discordzie
settings-general-interface-discord_presence-description = Informuje Twojego klienta Discord o korzystaniu ze { -app-name } oraz o liczbie używanych trackerów IMU.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Używanie { -app-name }
    [one] Używanie 1 trackera
    [few] Używanie { $amount } trackerów
    [many] Używanie { $amount } trackerów
    *[other] Używanie { $amount } trackerów
    }
settings-interface-behavior-error_tracking = Zbieranie błędów za pomocą Sentry.io
settings-interface-behavior-error_tracking-label = Wysyłanie błędów do deweloperów
settings-interface-behavior-error_tracking-summary = Udostępniaj raporty o błędach i dane diagnostyczne, aby pomóc w wykrywaniu i naprawianiu błędów.
settings-interface-behavior-error_tracking-unconfigured = Nie skonfigurowano adresu do zgłaszania błędów. Raporty o błędach nie są wysyłane do SlimeVR ani na żaden zewnętrzny serwer.
settings-interface-behavior-error_tracking-no_personal_data = <b>Nie zbieramy danych osobowych</b>, takich jak Twój adres IP czy dane logowania do sieci bezprzewodowej. { -app-name } szanuje Twoją prywatność!
settings-interface-behavior-error_tracking-collects = Aby zapewnić jak najlepsze wrażenia z korzystania, zbieramy:
settings-interface-behavior-error_tracking-collects-errors = Raporty o błędach i metryki wydajności
settings-interface-behavior-error_tracking-collects-system = Informacje o systemie operacyjnym i sprzęcie trackerów
settings-interface-behavior-error_tracking-collects-recordings = Nagrania interfejsu { -app-name } (pola tekstowe są ukryte)
settings-interface-behavior-error_tracking-collects-usage = Informacje o używanych funkcjach
settings-interface-behavior-error_tracking-collects-proportions = Twoje proporcje ciała, aby pomóc nam ulepszać automatyczne proporcje
settings-interface-behavior-error_tracking-footer = Dane te są powiązane z losowym identyfikatorem, a nie z Twoją tożsamością, i pomagają nam wykrywać błędy oraz problemy w { -app-name }. Są one zbierane za pośrednictwem Sentry.io.
settings-interface-behavior-error_tracking-details = Co zbieramy
settings-interface-behavior-bvh_directory = Ścieżka do zapisywania nagrań BVH
settings-interface-behavior-bvh_directory-description = Pozostaw to pole puste, aby za każdym razem wybierać plik. Zmiany będą obowiązywać od następnego nagrania.
settings-interface-behavior-bvh_directory-label = Ścieżka do nagrań BVH
settings-interface-behavior-bvh_directory-browse = Wybierz folder…
settings-interface-behavior-bvh_directory-clear = Wyczyść
settings-interface-behavior-bvh_directory-placeholder = Pytaj za każdym razem, gdzie zapisać
settings-interface-behavior-skeleton_mesh = Styl podglądu szkieletu
settings-interface-behavior-skeleton_mesh-description = Rysuj podgląd ciała za pomocą brył 3D zamiast prostych linii. Wyłącz tę opcję na słabszych komputerach.
settings-interface-behavior-skeleton_mesh-label = Użyj brył 3D
settings-interface-behavior-skeleton_mesh-lines = Linie
settings-interface-behavior-skeleton_mesh-mesh = Bryły 3D
settings-interface-behavior-controller_nav = Nawigacja kontrolerem
settings-interface-behavior-controller_nav-description = Poruszaj się po interfejsie za pomocą kontrolera do gier: krzyżak lub lewy drążek przełączają elementy, A aktywuje, B cofa (działa tylko po podłączeniu kontrolera). Przytrzymanie Ctrl lub Alt ze strzałkami zawsze przenosi fokus w ten sam sposób.

## Serial settings
settings-serial = Serial Console

# This cares about multilines
settings-serial-description = To jest źródło informacji na żywo dla komunikacji szeregowej.
    Może być przydatny, jeśli chcesz wiedzieć, czy oprogramowanie układowe działa.
settings-serial-connection_lost = Utracono połączenie z portem szeregowym. Ponowne łączenie...
settings-serial-busy = Port jest zajęty przez aktualizację oprogramowania, konsola wznowi działanie po jej zakończeniu
settings-serial-opening = Otwieranie portu szeregowego...
settings-serial-open_failed = Nie udało się otworzyć portu szeregowego. Sprawdź, czy nie używa go inny program i czy masz uprawnienia dostępu.
settings-serial-no_port = Nie wybrano urządzenia szeregowego
settings-serial-reboot = Ponowne uruchomienie
settings-serial-factory_reset = Przywrócenie ustawień fabrycznych

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Ostrzeżenie:</b> Spowoduje to zresetowanie trackera do ustawień fabrycznych.
    Co oznacza, że ustawienia Wi-Fi i kalibracji <b>zostaną utracone!</b>
settings-serial-factory_reset-warning-ok = Wiem co robię
settings-serial-factory_reset-warning-cancel = Anuluj
settings-serial-serial_select = Wybierz port szeregowy
settings-serial-get_wifi_scan = Skanuj sieci WiFi
settings-serial-enter_pairing = Rozpocznij parowanie
settings-serial-exit_pairing = Zakończ parowanie
settings-serial-calibrate = Kalibruj
settings-serial-six_side_calibrate = Kalibracja 6-stronna
settings-serial-dfu = Wejdź w DFU
settings-serial-meow = Miau!
settings-serial-save_logs = Zapisz do pliku
settings-serial-send_command = Wyślij
settings-serial-send_command-placeholder = Polecenie...
settings-serial-history = Command history
settings-serial-disconnect = Rozłącz
settings-serial-connect = Połącz
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Ostrzeżenie:</b> Wysyłanie poleceń szeregowych może prowadzić do utraty danych lub zablokowania urządzenia.
settings-serial-send_command-warning-ok = Wiem co robię
settings-serial-send_command-warning-cancel = Anuluj
settings-serial-search = Przeszukaj wyjście
settings-serial-commands = Polecenia
settings-serial-module = Moduł
settings-serial-module-all = Wszystkie moduły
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
settings-logs = Logi
settings-logs-description = Śledź logi na żywo. Gdy prosisz o pomoc, wyeksportuj je i dołącz plik .zip do swojej wiadomości.
settings-logs-tab-live = Na żywo
settings-logs-tab-files = Pliki ({ $count })
settings-logs-copy = Kopiuj widoczne wiersze
settings-logs-export_all = Eksportuj wszystkie logi (.zip)
settings-logs-export-title = Eksportuj logi
settings-logs-export-all = Wszystkie pliki logów (.zip)
settings-logs-export-all-description = Wszystkie pliki logów, do zgłoszeń błędów
settings-logs-export-source = Tylko pliki z: { $source } (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Eksportuj 1 wybrany plik (.zip)
    [few] Eksportuj { $count } wybrane pliki (.zip)
    [many] Eksportuj { $count } wybranych plików (.zip)
    *[other] Eksportuj { $count } wybranych plików (.zip)
    }
settings-logs-sources = Źródła
settings-logs-module = Moduł
settings-logs-module-all = Wszystkie moduły
settings-logs-source-all = Wszystkie
settings-logs-source-dangofbt_server = Serwer
settings-logs-source-gui = GUI
settings-logs-source-openvr_driver = Sterownik OpenVR
settings-logs-source-bindings_provider = Skróty SteamVR
settings-logs-level = Poziom
settings-logs-level-debug = Debugowanie
settings-logs-level-info = Informacje
settings-logs-level-warn = Ostrzeżenie
settings-logs-level-error = Błąd
settings-logs-logger = Rejestrator
settings-logs-logger-all = Wszystkie
settings-logs-search = Szukaj w komunikatach
settings-logs-filters = Filtry
settings-logs-details-show = Pokaż szczegóły
settings-logs-details-hide = Ukryj szczegóły
settings-logs-new_lines =
    { $count ->
    [one] 1 nowy wiersz
    [few] { $count } nowe wiersze
    [many] { $count } nowych wierszy
    *[other] { $count } nowych wierszy
    }
settings-logs-status-live = Na żywo
settings-logs-status-paused = Wstrzymano
settings-logs-status-file = Plik
settings-logs-lines =
    { $total ->
    [one] 1 wiersz
    [few] { $total } wiersze
    [many] { $total } wierszy
    *[other] { $total } wierszy
    }
settings-logs-lines-filtered = { $shown } z { $total } wierszy
settings-logs-pause = Wstrzymaj
settings-logs-resume = Wznów
settings-logs-clear = Wyczyść widok
settings-logs-open_folder = Otwórz folder z logami
settings-logs-back = Powrót do plików
settings-logs-viewing = Podgląd: { $name }
settings-logs-files-empty = Brak plików logów.
settings-logs-files-current = bieżący
settings-logs-files-part = Część { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 plik
    [few] { $count } pliki
    [many] { $count } plików
    *[other] { $count } plików
    }
settings-logs-files-view = Podgląd
settings-logs-files-save = Zapisz
settings-logs-order-oldest_first = Od najstarszych
settings-logs-order-newest_first = Od najnowszych
settings-logs-jump_latest = Przejdź do najnowszych

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = W menu akcji VRChat wybierz OSC > Włączone. Możesz odbierać informacje o awatarze, nawet gdy za śledzenie odpowiada SteamVR.
settings-osc-vrchat-output_group = Wyjście
settings-osc-vrchat-network_group = Sieć
settings-osc-vrchat-enable = Trackery OSC
settings-osc-vrchat-enable-description = Wysyła położenie i orientację trackerów do VRChat przez OSC. Włącz tę opcję, jeśli korzystasz z VRChat bez komputera.
settings-osc-vrchat-avatar = Odbieraj informacje o awatarze
settings-osc-vrchat-avatar-description = Wysokość gogli i odległość między nadgarstkami wynikają z danych śledzenia, a nie ze szkieletu awatara.
settings-osc-vrchat-avatar-id = Identyfikator awatara
settings-osc-vrchat-eye-height = Wysokość oczu awatara (po przeskalowaniu)
settings-osc-vrchat-headset-height = Wysokość gogli (w przestrzeni śledzenia)
settings-osc-vrchat-wrist-distance = Odległość między nadgarstkami
settings-osc-vrchat-wrist-hint = W ustawieniach VRChat w sekcji „Śledzenie i IK” zezwól na udostępnianie danych śledzenia głowy i nadgarstków przez OSC.
settings-osc-vrchat-waiting = Jeszcze nie odebrano danych
settings-driver-tracker-output = Wysyłaj dane trackerów do SteamVR
settings-driver-tracker-output-description = Po wyłączeniu tej opcji nadal będziesz odbierać dane z gogli i kontrolerów.
settings-routing-dual-title = Dwa wyjścia danych trackerów
settings-routing-dual-auto = W trybie automatycznym pierwszeństwo ma SteamVR. Jeśli w trybie ręcznym wysyłasz dane tej samej części ciała przez oba połączenia, trackery mogą pojawić się w VRChat podwójnie.
settings-routing-dual-overlap = Oba wyjścia skonfigurowano do wysyłania danych tych samych części ciała. VRChat może wyświetlić dwa zestawy trackerów.
settings-routing-only-driver = Używaj tylko SteamVR
settings-routing-only-osc = Używaj tylko OSC
settings-routing-keep-both = Zachowaj oba wyjścia
settings-osc-vrchat-network = Porty sieciowe
settings-osc-vrchat-network-port_in =
    .label = Port Wejścia
    .placeholder = Port wejściowy (domyślnie: 9001)
settings-osc-vrchat-network-port_out =
    .label = Port Wyjścia
    .placeholder = Port wyjściowy (domyślnie: 9000)
settings-osc-vrchat-network-address = Adres sieciowy
settings-osc-vrchat-network-address-description-v1 = Wybierz adres, na który mają być wysyłane dane. Można pozostawić domyślnie dla VRChata.
settings-osc-vrchat-network-address-placeholder = Adres IP VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = Status
settings-osc-vrchat-status-input = Wejście
settings-osc-vrchat-status-tracking = Rotacja
settings-osc-vrchat-status-output = Wyjście
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Nie nasłuchuje
settings-osc-vrchat-status-input-listening = Nasłuchuje na porcie {$port}
settings-osc-vrchat-status-input-last-data = Ostatnie dane z VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = Nie otrzymano jeszcze danych z VRChat.
settings-osc-vrchat-status-tracking-received = Ostatnia odebrana poza: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat jest połączony, ale nie wysyła danych śledzenia głowy/nadgarstków. Włącz przełącznik danych śledzenia OSC w ustawieniach VRChat. <OscTrackingLink>Zobacz, jak to włączyć.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Oczekiwanie na połączenie z VRChat.
settings-osc-vrchat-status-output-idle = Brak celu
settings-osc-vrchat-status-output-waiting = Cel: {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Wysyłanie do {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Cel: {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Ostatnia wysłana klatka: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Nie wysłano jeszcze żadnej klatki.
settings-osc-vrchat-status-source-manual = ręcznie
settings-osc-vrchat-status-source-auto = wykryto automatycznie
settings-osc-vrchat-status-oscquery-disabled = OSCQuery wyłączone
settings-osc-vrchat-status-oscquery-advertising = Rozgłaszanie na porcie {$port}
settings-osc-vrchat-status-oscquery-searching = Nie znaleziono jeszcze klientów VRChat.
settings-osc-vrchat-status-oscquery-manual = Używane są ręczne ustawienia sieciowe.
settings-osc-vrchat-status-oscquery-discovered-title = Wykryci klienci VRChat:
settings-osc-vrchat-status-oscquery-switch = Przełącz
settings-osc-vrchat-status-oscquery-active = Aktywny
settings-osc-vrchat-status-network-mode = Tryb sieciowy
settings-osc-vrchat-status-network-mode-auto = Automatyczny
settings-osc-vrchat-status-network-mode-manual = Ręczny
settings-osc-vrchat-status-network-mode-manual_only = Używane tylko wtedy, gdy tryb sieciowy jest ustawiony na ręczny.
settings-osc-vrchat-status-network-mode-description = Tryb automatyczny wykrywa VRChat przez OSCQuery. Tryb ręczny korzysta ze skonfigurowanego adresu i portów.
settings-osc-vrchat-status-network-manual-description = Skonfiguruj ręcznie lokalny port wejściowy oraz cel VRChat OSC.
settings-osc-vrchat-status-badge-idle = Bezczynny
settings-osc-vrchat-status-badge-listening = Nasłuchuje
settings-osc-vrchat-status-badge-ready = Gotowy
settings-osc-vrchat-status-badge-found = Znaleziono
settings-osc-vrchat-status-badge-searching = Wyszukiwanie
settings-osc-vrchat-status-badge-disabled = Wyłączono
settings-osc-vrchat-status-badge-error = Błąd
settings-osc-vrchat-status-badge-received = Odebrano
settings-osc-vrchat-status-badge-not-sent = Nie wysłano
settings-osc-vrchat-status-badge-unknown = Nieznany

## VMC OSC settings
settings-osc-vmc = Wirtualne przechwytywanie ruchu (VMC)
settings-osc-vmc-description = Zmień ustawienia specyficzne dla protokołu VMC (Virtual Motion Capture). aby wysyłać dane z kości { -app-name } i odbierać dane kości z innych aplikacji.
settings-mocap-position_group = Pozycja w trybie mocap
settings-mocap-bvh_group = Nagrywanie BVH
settings-osc-vmc-output_group = Transmisja VMC
settings-osc-vmc-network_group = Sieć
settings-osc-vmc-enable = Włącz VMC
settings-osc-vmc-enable-description = Przełącz wysyłanie i odbieranie danych.
settings-osc-vmc-network = Porty sieciowe
settings-osc-vmc-network-description = Ustaw porty do odbierania i wysyłania danych przez VMC
settings-osc-vmc-network-port_in =
    .label = Port Wejścia
    .placeholder = Port Wejścia (domyślnie: 39540)
settings-osc-vmc-network-port_out =
    .label = Port Wyjścia
    .placeholder = Port Wyjścia (domyślnie: 39539)
settings-osc-vmc-network-address = Adres sieciowy
settings-osc-vmc-network-address-description = Wybierz adres, na który chcesz wysłać dane przez WRR
settings-osc-vmc-network-address-placeholder = Adres IPv4
settings-osc-vmc-avatar_group = Awatar
settings-osc-vmc-vrm = Model VRM
settings-osc-vmc-vrm-description = Wczytaj model VRM lub GLB, aby użyć proporcji jego szkieletu w VMC.
settings-osc-vmc-vrm-untitled_model = Model bez nazwy
settings-osc-vmc-vrm-file_select = Przeciągnij i upuść model, którego chcesz użyć, lub <u>przeglądaj</u>
settings-osc-vmc-anchor_hip = Blokada na biodrach
settings-osc-vmc-anchor_hip-description = Utrzymuje biodra w miejscu podczas transmisji na siedząco. Wyłącz tę opcję, aby biodra podążały za Twoimi ruchami.
settings-osc-vmc-mirror_tracking = Odbicie lustrzane śledzenia
settings-osc-vmc-mirror_tracking-description = Odbij śledzenie w poziomie.
settings-osc-vmc-status-input = Wejście
settings-osc-vmc-status-output = Wyjście
settings-osc-vmc-status-vrm = Model VRM
settings-osc-vmc-status-input-idle = Nie nasłuchuje
settings-osc-vmc-status-input-listening = Nasłuchuje na porcie {$port}
settings-osc-vmc-status-input-last-data = Ostatnie odebrane dane: {$elapsed}.
settings-osc-vmc-status-input-no-data = Nie odebrano jeszcze żadnych danych.
settings-osc-vmc-status-output-idle = Brak celu
settings-osc-vmc-status-output-waiting = Cel: {$address}:{$port}, nie wysłano jeszcze żadnej klatki
settings-osc-vmc-status-output-sending = Wysyłanie do {$address}:{$port}
settings-osc-vmc-status-output-target = Cel: {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Ostatnia wysłana klatka: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Nie wysłano jeszcze żadnej klatki.
settings-osc-vmc-status-vrm-none = Nie wczytano modelu, używane są szacowane przesunięcia kości.
settings-osc-vmc-status-vrm-loaded = Wczytano model, używane są jego przesunięcia kości.
settings-osc-vmc-status-title = Status
settings-osc-vmc-status-badge-idle = Bezczynny
settings-osc-vmc-status-badge-listening = Nasłuchiwanie
settings-osc-vmc-status-badge-ready = Gotowy
settings-osc-vmc-status-badge-disabled = Wyłączony
settings-osc-vmc-status-badge-error = Błąd

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Porty wejściowy i wyjściowy nie mogą być takie same!
settings-osc-common-network-port_banned_error = Port { $port } nie może zostać użyty!

## Advanced settings
settings-utils-advanced = Zaawansowany
settings-utils-advanced-danger_zone = Strefa zagrożenia
settings-utils-advanced-danger_zone-description = Te działania usuwają Twoje ustawienia i nie można ich cofnąć.
settings-utils-advanced-reset-gui = Zresetuj ustawienia GUI
settings-utils-advanced-reset-gui-description = Przywróć domyślne ustawienia interfejsu.
settings-utils-advanced-reset-gui-label = Zresetuj GUI
settings-utils-advanced-reset-server = Zresetuj ustawienia śledzenia
settings-utils-advanced-reset-server-description = Przełącz z powrotem na domyślne profile i przywróć ich domyślne ustawienia śledzenia.
settings-utils-advanced-reset-server-label = Zresetuj śledzenie
settings-utils-advanced-reset-all = Zresetuj wszystkie ustawienia
settings-utils-advanced-reset-all-description = Przywróć domyślne ustawienia interfejsu oraz przełącz z powrotem na domyślne profile z ich domyślnymi ustawieniami śledzenia.
settings-utils-advanced-reset-all-label = Zresetuj wszystko
settings-utils-advanced-reset_warning = <b>Ostrzeżenie:</b> Spowoduje to zresetowanie { $type ->
    [gui] ustawień interfejsu
    [server] ustawień śledzenia
    *[all] wszystkich ustawień
    } do wartości domyślnych.{ $type ->
    [gui] {""}
    *[other] {" "}Nastąpi przełączenie z powrotem na domyślne ustawienia i profile użytkownika.
    }
    Czy na pewno chcesz to zrobić?
settings-utils-advanced-reset_warning-reset = Zresetuj ustawienia
settings-utils-advanced-reset_warning-cancel = Anuluj
settings-utils-advanced-folders_group = Foldery
settings-utils-advanced-open_data-v1 = Folder konfiguracyjny
settings-utils-advanced-open_data-description-v1 = Otwórz folder konfiguracyjny { -app-name } w eksploratorze plików, zawierający konfigurację
settings-utils-advanced-open_data-label = Otwórz folder
settings-utils-advanced-open_logs = Folder dzienników
settings-utils-advanced-open_logs-description = Otwórz folder dzienników { -app-name } w eksploratorze plików, zawierający dzienniki aplikacji
settings-utils-advanced-open_logs-label = Otwórz folder

## Home Screen
settings-home-list-layout = Układ listy urządzeń
settings-home-list-layout-desc = Wybierz jeden z możliwych układów ekranu głównego
settings-home-list-layout-grid = Siatka
settings-home-list-layout-table = Tabela
settings-home-table_columns = Kolumny tabeli
settings-home-table_columns-desc = Wybierz, które kolumny mają być wyświetlane w tabeli trackerów
settings-home-table_columns-move_up = Przesuń { $column } w lewo
settings-home-table_columns-move_down = Przesuń { $column } w prawo
settings-home-display_group = Wyświetlanie
settings-home-tracker_display = Informacje o trackerze
settings-home-tracker_display-desc = Wybierz, które dodatkowe szczegóły mają być wyświetlane przy trackerach
settings-home-tracker_display-battery_runtime_estimate = Szacowany czas pracy na baterii
settings-home-tracker_display-battery_voltage = Napięcie baterii
settings-home-tracker_display-numeric_signal = Liczbowa siła sygnału
settings-home-tracker_display-status_details = Szczegóły stanu trackera
settings-home-sidebar = Pokaż prawy panel
settings-home-sidebar-desc = Pokaż panel listy kontrolnej i podglądu szkieletu 3D na komputerowym ekranie głównym.
settings-home-sidebar_layout = Układ prawego panelu
settings-home-sidebar_layout-desc = Wybierz, czy lista kontrolna i podgląd 3D dzielą panel po równo, czy na zmianę wypełniają cały obszar.
settings-home-sidebar_layout-split = Podzielony (50/50)
settings-home-sidebar_layout-full = Pełny panel (rozwijaj aktywny)
settings-home-preview_height = Pokaż wzrost w podglądzie 3D
settings-home-preview_height-desc = Wyświetla etykietę szacowanego lub zmierzonego wzrostu w lewym górnym rogu podglądu szkieletu 3D.

## Tracking Checklist
settings-tracking_checklist-active_steps = Aktywne kroki
settings-tracking_checklist-active_steps-desc = Wybierz kroki wyświetlane na liście kontrolnej śledzenia. Wyłączenie kroku ukrywa go do czasu ponownego włączenia, w przeciwieństwie do opcji Ignoruj, która działa tylko w bieżącej sesji.

## Setup/onboarding menu
onboarding-skip = Pomiń wstępną konfiguracje
onboarding-continue = Kontynuuj
onboarding-previous_step = Poprzedni krok
onboarding-setup_warning = <b>Ostrzeżenie:</b> konfiguracja jest konieczna do dobrego śledzenia,
    i jest to wymagane, jeśli używasz { -app-name } po raz pierwszy.
onboarding-setup_warning-skip = Pomiń konfigurację
onboarding-setup_warning-cancel = Kontynuuj konfigurację

## Quiz
onboarding-quiz_continue = Kontynuuj
onboarding-quiz_back = Wstecz
onboarding-quiz-slimeset-title = Jakiego rodzaju trackery podłączasz?
onboarding-quiz-slimeset-official-sets = Trackery SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = Trackery firm trzecich lub DIY
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 i V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Tracker Wi-Fi
onboarding-quiz-slimeset-answer-dongle = Tracker z odbiornikiem USB
onboarding-quiz-usage-title = Do czego używasz swoich trackerów?
onboarding-quiz-usage-description = Jeśli planujesz używać aplikacji { -app-name } do różnych celów, odpowiednie ustawienia możesz zmienić później.
onboarding-quiz-usage-answer-VRC = Gry VR (np. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Mocap i VTubing
onboarding-quiz-runtime-title = Czy uruchamiasz gry przez SteamVR, czy bezpośrednio na samych goglach (standalone)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Tryb samodzielny (Standalone)
onboarding-quiz-mocap_preferences-title = Preferencje mocap
onboarding-quiz-mocap_preferences-desc = Określ, jak zamierzasz używać aplikacji { -app-name } do mocapu lub VTubingu
onboarding-quiz-mocap_preferences-playspace-title = Jaka jest Twoja przestrzeń gry?
onboarding-quiz-mocap_preferences-playspace-desc = W trybie stojącym { -app-name } będzie próbować śledzić chodzenie zamiast kotwiczyć Cię w jednym miejscu.
onboarding-quiz-mocap_preferences-playspace-sitting = Na siedząco
onboarding-quiz-mocap_preferences-playspace-standing = Na stojąco
onboarding-quiz-mocap_preferences-vrm_model-title = Czy masz model VRM? (Opcjonalne)
onboarding-quiz-mocap_preferences-vrm_model-desc = Wczytanie modelu VRM poprawi jakość śledzenia i zgodność z aplikacjami korzystającymi z VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Czy masz na głowie tracker lub gogle VR?
onboarding-quiz-mocap_preferences-head_tracker-yes = Tak
onboarding-quiz-mocap_preferences-head_tracker-no = Nie
onboarding-quiz-mocap_preferences-head_tracker_location-title = Gdzie znajduje się Twój tracker głowy?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Czoło
onboarding-quiz-mocap_preferences-head_tracker_location-face = Twarz

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Przejdź wstecz
onboarding-wifi_creds-v2 = Trackery korzystające z Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = Większość trackerów (takich jak trackery SlimeVR 1.0, 1.1 i 1.2) łączy się z serwerem przez Wi-Fi.
    Użyj danych logowania sieci Wi-Fi, z którą Twoje urządzenie jest obecnie połączone.
onboarding-wifi_creds-continue = Kontynuuj z Wi-Fi
onboarding-wifi_creds-submit = Potwierdź!
onboarding-wifi_creds-retry = Spróbować ponownie
onboarding-wifi_creds-ssid-label = SSID
onboarding-wifi_creds-ssid =
    .placeholder = Enter SSID
onboarding-wifi_creds-ssid-required = Nazwa Wi-Fi jest wymagana
onboarding-wifi_creds-ssid-scan =
    .placeholder = Wybierz sieć Wi-Fi
onboarding-wifi_creds-network_band_tip = Trackery mogą korzystać wyłącznie z sieci Wi-Fi 2,4 GHz. Jeśli Twoja sieć nie pojawia się na liście, upewnij się, że na routerze włączono pasmo 2,4 GHz.
onboarding-wifi_creds-scan_idle = Podłącz tracker przez USB, aby wyszukać pobliskie sieci Wi-Fi.
onboarding-wifi_creds-scanning = Skanowanie sieci Wi-Fi...
onboarding-wifi_creds-scan_unsupported = Oprogramowanie układowe tego trackera nie obsługuje jeszcze skanowania Wi-Fi. Wpisz nazwę sieci ręcznie.
onboarding-wifi_creds-scan_failed = Skanowanie Wi-Fi na trackerze nie powiodło się.
onboarding-wifi_creds-scan_error_no_device = Nie znaleziono trackera podłączonego przez USB do przeskanowania sieci Wi-Fi.
onboarding-wifi_creds-scan_error_no_logs = Nie udało się odczytać dzienników szeregowych z trackera podczas skanowania Wi-Fi.
onboarding-wifi_creds-rescan = Skanuj ponownie
onboarding-wifi_creds-enter_manually = Nie widzisz swojej sieci? Wpisz ją ręcznie
onboarding-wifi_creds-use_scanned = Wybierz zamiast tego z wykrytych sieci
onboarding-wifi_creds-password =
    .label = Hasło
    .placeholder = Wpisz hasło do Wi-Fi
onboarding-wifi_creds-dongle-title = Trackery z odbiornikiem USB
onboarding-wifi_creds-dongle-description = Jeśli do trackerów dołączono odbiornik USB, podłącz go do swojego urządzenia i wszystko powinno być gotowe!
onboarding-wifi_creds-dongle-wip = Ta sekcja jest w trakcie tworzenia. Wkrótce powstanie dedykowana strona do zarządzania trackerami łączącymi się przez odbiornik USB.
onboarding-wifi_creds-dongle-continue = Kontynuuj z odbiornikiem USB
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Nie znaleziono reguł dostępu sprzętowego udev
install-info_udev-rules_warning = Reguły dostępu udev są wymagane do obsługi konsoli szeregowej i połączenia z odbiornikiem USB. Wklej poniższe polecenie w terminalu, aby dodać reguły udev.
install-info_udev-rules_modal_button = Zamknij
install-info_udev-rules_modal-dont-show-again_checkbox = Nie pokazuj ponownie

## Setup start
onboarding-home = Witamy w { -app-name }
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
onboarding-home-start = Zaczynajmy!

## Tracker connection setup
onboarding-connect_tracker-title = Połącz trackery
onboarding-connect_tracker-description = Wpisz poniżej dane swojej sieci Wi-Fi i zatwierdź raz. Każdy tracker podłączony przez USB, teraz lub później, automatycznie użyje tych danych.
onboarding-connect_tracker-learn_more = Dowiedz się więcej
onboarding-connect_tracker-issue-serial = Mam problemy z połączeniem!
onboarding-connect_tracker-usb = Tracker USB
onboarding-connect_tracker-tracker_mac_name = Tracker Wi-Fi ({ $suffix })
onboarding-connect_tracker-tracker_port_name = Tracker USB ({ $port })
onboarding-connect_tracker-network_profile-ignore = Zapora sieciowa została przeze mnie skonfigurowana i wiem, co robię
onboarding-connect_tracker-waiting_first_title = Oczekiwanie na pierwszy tracker
onboarding-connect_tracker-waiting_first_desc = Podłącz jeden przez USB, aby rozpocząć.
onboarding-connect_tracker-scan_results_title = Wybierz sieć i wpisz hasło
onboarding-connect_tracker-scan_results_desc = Wpisz dane sieci Wi-Fi po lewej stronie, aby podłączyć swoje trackery.
onboarding-connect_tracker-all_caught_up = Wszystko gotowe. Możesz w każdej chwili podłączyć kolejne
onboarding-connect_tracker-shake_tip = Nie masz pewności, który tracker jest który? Potrząśnij trackerem, aby podświetlił się na liście.
onboarding-connect_tracker-close = Zamknij
onboarding-connect_tracker-connection_status-serial_init = Łączenie z urządzeniem szeregowym
onboarding-connect_tracker-connection_status-obtaining_mac_address = Pobieranie adresu MAC trackera
onboarding-connect_tracker-connection_status-provisioning = Wysyłanie danych Wi-Fi
onboarding-connect_tracker-connection_status-connecting = Wysyłanie danych Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = Szukanie serwera
onboarding-connect_tracker-connection_status-connection_error = Nie można połączyć się z Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Nie można znaleźć serwera
onboarding-connect_tracker-connection_status-done = Połączono z serwerem
onboarding-connect_tracker-connection_status-no_serial_log = Nie można pobrać dzienników z modułu śledzącego
onboarding-connect_tracker-connection_status-no_serial_device_found = Nie można znaleźć lokalizatora z USB
onboarding-connect_tracker-connection_error-desc = Upewnij się, że nazwa sieci Wi-Fi (SSID) i hasło są wpisane poprawnie oraz że sieć 2,4 GHz jest aktywna.
onboarding-connect_tracker-could_not_find_server-desc = Tracker połączył się z Wi-Fi, ale nie mógł znaleźć serwera { -app-name } w sieci lokalnej. Sprawdź ustawienia zapory sieciowej.
onboarding-connect_serial-error-modal-no_serial_log = Czy tracker jest włączony?
onboarding-connect_serial-error-modal-no_serial_log-desc = Upewnij się, że tracker jest włączony i podłączony do komputera

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Brak podłączonych trackerów
    [one] 1 podłączony tracker
    [few] { $amount } podłączone trackery
    [many] { $amount } połączonych trackerów
    *[other] { $amount } połączonych trackerów
    }
onboarding-connect_tracker-setting_up = Konfigurowanie ({ $amount })
onboarding-connect_tracker-next = Połączyłem już wszystkie trackery

## Tracker assignment setup
onboarding-assign_trackers-title = Przydziel Trackery
onboarding-assign_trackers-description = Wybierz, który tracker gdzie się znajduje. Kliknij miejsce na ciele, w którym chcesz umieścić tracker.
onboarding-assign_trackers-drag_description = Kliknij część ciała, aby przypisać tracker. Przeciągnij go na wolne miejsce, aby go przenieść, lub na inny tracker, aby zamienić je miejscami.
onboarding-assign_trackers-reset_assignments = Zresetuj wszystkie przypisania

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } z 1 przypisanego trackera
    [few] { $assigned } z { $trackers } przypisanych trackerów
    [many] Przypisano { $assigned } z { $trackers } trackerów
    *[other] Przypisano { $assigned } z { $trackers } trackerów
    }
onboarding-assign_trackers-all_assigned-title = Wszystkie trackery przypisane!
onboarding-assign_trackers-all_assigned-description = Wszystko gotowe do przejścia do kolejnego kroku
onboarding-assign_trackers-no_trackers-title = Brak podłączonych trackerów
onboarding-assign_trackers-no_trackers-description = Podłącz tracker, aby przypisać go do części ciała
onboarding-assign_trackers-no_trackers-connect = Podłącz trackery
onboarding-assign_trackers-show_all = Pokaż wszystkie części ciała
onboarding-assign_trackers-show_all-short = Pokaż wszystkie części
onboarding-assign_trackers-tap_modal-title = Stuknij, aby przypisać
onboarding-assign_trackers-tap_modal-description = Stuknij dwukrotnie tracker, który chcesz przypisać, lub naciśnij raz jego przycisk. Możesz też przeciągnąć tracker z listy.
onboarding-assign_trackers-tap_modal-cancel = Anuluj
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] Pozostał 1 tracker do przypisania
    [few] Pozostały { $remaining } trackery do przypisania
    [many] Pozostało { $remaining } trackerów do przypisania
    *[other] Pozostało { $remaining } trackerów do przypisania
    }
onboarding-assign_trackers-mobile-idle_hint = Naciśnij miejsce na ciele lub otwórz listę poniżej
onboarding-assign_trackers-mobile-idle_hint-open = Wybierz tracker, a następnie naciśnij odpowiadające mu miejsce na ciele
onboarding-assign_trackers-mobile-choose_tracker = Wybierz tracker dla: { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Lub stuknij go dwukrotnie na ciele
onboarding-assign_trackers-mobile-choose_tracker-current = Obecnie: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Wybierz miejsce dla: { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Naciśnij miejsce na ciele powyżej
onboarding-assign_trackers-mobile-unassign = Usuń przypisanie: { $part }
onboarding-assign_trackers-role-controller = Kontroler
onboarding-assign_trackers-role-fallback = Podtrzymanie
onboarding-assign_trackers-tab-body = Ciało
onboarding-assign_trackers-tab-fingers = Palce
onboarding-assign_trackers-tab-toes = Palce stóp
onboarding-assign_trackers-side-right = Prawy
onboarding-assign_trackers-side-left = Lewy

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Strona ciała

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Widok lustrzany
onboarding-assign_trackers-finger-thumb = Kciuk
onboarding-assign_trackers-finger-index = Palec wskazujący
onboarding-assign_trackers-finger-middle = Palec środkowy
onboarding-assign_trackers-finger-ring = Palec serdeczny
onboarding-assign_trackers-finger-little = Mały palec
onboarding-assign_trackers-toes-middle = Środkowe palce stopy
onboarding-assign_trackers-toe-big = Paluch
onboarding-assign_trackers-toe-index = Drugi palec stopy
onboarding-assign_trackers-toe-middle = Środkowy palec stopy
onboarding-assign_trackers-toe-ring = Czwarty palec stopy
onboarding-assign_trackers-toe-little = Mały palec stopy
onboarding-assign_trackers-joint-distal = Dystalny
onboarding-assign_trackers-joint-intermediate = Środkowy
onboarding-assign_trackers-joint-proximal = Proksymalny
onboarding-assign_trackers-joint-metacarpal = Śródręcze

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = Przypisano: { $part }, ale musisz również przypisać: { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } nadal wymaga trackera
    [few] { $parts } nadal wymagają trackerów
    [many] { $parts } nadal wymagają trackerów
    *[other] { $parts } nadal wymagają trackerów
    }

## Tracker mounting method choose
onboarding-choose_mounting = Jakiej metody kalibracji montażu użyć?

# Multiline text
onboarding-choose_mounting-description = Orientacja montażu koryguje umieszczenie trackerów na ciele.

## Mounting method
mounting_method_modal-title = Jak chcesz skalibrować swoje trackery?
mounting_method_modal-description = Orientacja mocowania koryguje ułożenie trackerów na Twoim ciele. Możesz to później zmienić w ustawieniach.

# Italicized text
mounting_method-preparation = Przed kalibracją krokiem lub pozą stań prosto i wykonaj pełny reset.
mounting_method-recommended = Zalecane
mounting_method-select = Wybierz
mounting_method-step = Kalibracja krokiem
mounting_method-step-description = Zacznij od kroku do przodu. W trybie ze wskazówkami może pojawić się prośba o dodatkowe ruchy.
mounting_method-step-needs_positional_head = Wymaga gogli VR lub trackera ze śledzeniem pozycji.
mounting_method-pose = Kalibracja pozą
mounting_method-pose-description = Przyjmij pozycję narciarza, aby skalibrować swoje trackery.
mounting_method-manual = Mocowanie ręczne
mounting_method-manual-description = Wybierz ręcznie orientację mocowania dla każdego trackera.

## Tracker step mounting setup
onboarding-step_mounting-title = Kalibracja mocowania krokiem
onboarding-step_mounting-description = Aby trackery działały prawidłowo, musimy przypisać im orientację mocowania i dopasować ją do ich fizycznego ułożenia na ciele.
onboarding-step_mounting-step-title = Kalibracja mocowania krokiem
onboarding-step_mounting-step-0 = 1. Naciśnij przycisk "Kalibracja mocowania".
onboarding-step_mounting-step-1 = 2. Zrób krok lewą nogą prosto do przodu, a prawą stopę ustaw obok lewej. Stań prosto ze stopami na szerokość bioder i rękami wzdłuż ciała. Nie ruszaj się.

## Step mounting calibration
step_mounting-title = Kalibracja mocowania krokiem

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Zrób krok lewą nogą prosto do przodu, a prawą stopę ustaw obok lewej. Stań prosto ze stopami na szerokość bioder i rękami wzdłuż ciała. Nie ruszaj się.
step_mounting-instructions-RECORDING = Po zatrzymaniu stój nieruchomo, nadal nagrywamy.
step_mounting-instructions-NEED_MORE_MOVEMENT = Wykonaj kolejny ruch zgodnie z pokazem. Wyprostuj się, opuść ręce wzdłuż ciała i stój nieruchomo.
step_mounting-instructions-PROCESSING = Chwileczkę, obliczanie przesunięcia mocowania...
step_mounting-status-WAITING_FOR_MOVEMENT = Oczekiwanie na ruch...
step_mounting-status-RECORDING = Rejestrowanie kroku...
step_mounting-status-NEED_MORE_MOVEMENT = Zrób kolejny krok lub cofnij się...
step_mounting-status-PROCESSING = Przetwarzanie...
step_mounting-status-DONE = Gotowe!
step_mounting-status-ERROR_NO_DATA = Nie wykryto żadnego ruchu. Spróbuj ponownie.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Zmierzone kierunki się różnią. Wykonaj pokazany ruch bez obracania się, wyprostuj się i spróbuj ponownie.
step_mounting-status-ERROR_TIMEOUT = Przekroczono czas oczekiwania na ruch. Spróbuj ponownie.
step_mounting-cancel = Anuluj
step_mounting-close = Zamknij
step_mounting-recording = Ostatnich 8 nagrań z czujników pozostaje na tym urządzeniu. Pliki step-*.tsv znajdziesz w folderze z logami.
step_mounting-open-error = Nie udało się otworzyć folderu z logami.
step_mounting-next = Następny krok
step_mounting-retry = Spróbuj ponownie
step_mounting-intro = Aby skalibrować kierunki trackerów, zrób jeden krok do przodu. Jeśli potrzeba więcej danych, wykonuj po jednym dodatkowym ruchu zgodnie ze wskazówkami.
step_mounting-quick-intro = Patrz prosto przed siebie i stój nieruchomo do sygnału startu (jeśli dźwięk jest włączony, usłyszysz sygnał). Zrób krok lewą nogą prosto do przodu, a prawą stopę ustaw obok lewej. Stań prosto ze stopami na szerokość bioder i rękami wzdłuż ciała. Nie ruszaj się. Nie trzeba wykonywać kolejnych ruchów.
step_mounting-quick-partial = Tylko trackery bez użytecznych danych zachowały poprzednie ustawienia. Wypróbuj w ustawieniach opcję „Ze wskazówkami”.
step_mounting-space = Zrób sobie dość miejsca, by swobodnie wykonać krok i unieść ręce. Pozostań w obszarze śledzenia gogli.
step_mounting-stance = Stań prosto, ustaw stopy równolegle na szerokość bioder i swobodnie opuść ręce wzdłuż ciała. Patrz prosto przed siebie. Nie ruszaj się do sygnału.
step_mounting-ready = Wszystko gotowe. Zachowaj tę wyprostowaną postawę przy uruchamianiu kalibracji.
step_mounting-checking = Sprawdzanie gotowości trackerów i gogli…
step_mounting-keep-facing = Cały czas patrz w tym samym kierunku. Podczas ruchu nie odwracaj głowy w stronę ekranu.
step_mounting-prepare-next = Następny ruch
step_mounting-prepare-repeat = Ostatni ruch był niewyraźny. Przygotuj się do powtórzenia go.
step_mounting-countdown = Nie ruszaj się. Start za { $seconds } s
step_mounting-start-now = Zacznij teraz
step_mounting-repeat-now = Teraz powtórz ten ruch
step_mounting-motion-Stand-title = Stań prosto i nie ruszaj się
step_mounting-motion-Stand-description = Oprzyj całe stopy na podłodze, równolegle na szerokość bioder. Opuść ręce wzdłuż ciała i patrz prosto przed siebie. Nie ruszaj się do następnej wskazówki.
step_mounting-motion-Step-title = Zrób jeden swobodny krok
step_mounting-motion-Step-description = Zrób krok lewą nogą prosto do przodu, a prawą stopę ustaw obok lewej. Stań prosto ze stopami na szerokość bioder i rękami wzdłuż ciała. Nie ruszaj się.
step_mounting-side-warning = Najpierw poruszyła się prawa strona. Jeśli pierwsza była lewa noga, sprawdź te przypisania.
step_mounting-side-arm = Zamień strony, jeśli sytuacja powtórzy się przy następnym kroku
step_mounting-side-disarm = Anuluj automatyczną zamianę
step_mounting-side-swapped = Zamieniono lewą i prawą stronę. Wykonaj pełny reset i powtórz kalibrację.
step_mounting-side-undo = Cofnij zamianę
step_mounting-motion-Step-again = Krok był za krótki, by go zmierzyć. Jeśli to bezpieczne, zrób kolejny swobodny krok w przód lub w tył bez obracania się. Ustaw stopy w jednej linii i stój nieruchomo.
step_mounting-motion-Bend-title = Lekko ugnij kolana
step_mounting-motion-Bend-description = Stań nieruchomo z rękami wzdłuż ciała. Lekko ugnij kolana, przesuwając je do przodu nad palce stóp. Nie odrywaj pięt od podłogi. Wyprostuj się i znów stań na chwilę nieruchomo.
step_mounting-shin-weak = Niejasny kierunek podudzi
step_mounting-shin-next-run = Przy kolejnej kalibracji patrz prosto przed siebie. Przed ugięciem kolan i po nim stój przez chwilę prosto i nieruchomo. Przesuń kolana do przodu nad palce stóp, nie odrywając pięt od podłogi.
step_mounting-motion-Heels-title = Unieś i opuść pięty
step_mounting-motion-Heels-description = Nie odrywaj palców stóp od podłogi. Powoli unieś obie pięty jeden raz, zatrzymaj się na chwilę, a potem opuść je razem. Stój nieruchomo przez sekundę i poczekaj na następną wskazówkę.
step_mounting-motion-Arms-title = Unieś obie wyprostowane ręce przed siebie
step_mounting-arm-stance = Podczas resetu i kroku trzymaj ręce wzdłuż ciała i nie zginaj nadgarstków. Nie wymachuj rękami.
step_mounting-motion-Arms-description = Nie zginaj nadgarstków. Unieś obie wyprostowane ręce przed siebie na wysokość barków, nie na boki. Opuść ręce wzdłuż ciała i stój nieruchomo.
step_mounting-motion-Lean-title = Pochyl tułów do przodu
step_mounting-motion-Lean-description = Trzymaj całe stopy na podłodze. Zegnij się w biodrach i pochyl tułów do przodu bez skręcania. Wyprostuj się całkowicie, opuść ręce wzdłuż ciała i stój nieruchomo.
step_mounting-replay = Odtwórz ruch ponownie
step_mounting-body-progress = Gotowe części ciała: { $ready } z { $total }
step_mounting-body-results = Wyniki dla poszczególnych części ciała
step_mounting-issue-Pending = Oczekiwanie na pokazany ruch
step_mounting-issue-Missing = Brak aktualnych próbek. Podłącz ten tracker ponownie.
step_mounting-issue-Gap = Za mało próbek bez przerw
step_mounting-issue-Moving = Wyprostuj się i stój nieruchomo
step_mounting-issue-Weak = Niejasny kierunek
step_mounting-issue-Inconsistent = Zmierzone kierunki się różnią
step_mounting-issue-Ready = Gotowe. Wynik zachowano na czas tej kalibracji.
step_mounting-issue-Applied = Zastosowano
step_mounting-issue-AppliedEstimate = Zastosowano (szacunek)
step_mounting-issue-Unavailable = Nie zastosowano. Zmienił się tracker lub jego przypisanie.
step_mounting-unapplied-Pending = Bez zmian. Ruch nie został ukończony.
step_mounting-unapplied-Missing = Bez zmian. Brak aktualnych próbek z trackera.
step_mounting-unapplied-Gap = Bez zmian. Ciągły zapis był za krótki.
step_mounting-unapplied-Moving = Bez zmian. Na koniec zabrakło stabilnej, wyprostowanej postawy.
step_mounting-unapplied-Weak = Bez zmian. Kierunek był niejasny.
step_mounting-unapplied-Inconsistent = Bez zmian. Zmierzone kierunki się różniły.
step_mounting-unapplied-Ready = Oszacowano kierunek, ale go nie zastosowano.
step_mounting-unapplied-Unavailable = Bez zmian. Zmienił się tracker lub jego przypisanie.
step_mounting-result-applied = Liczba części ciała, dla których zastosowano ustawienia mocowania: { $applied } z { $total }.
step_mounting-result-partial = Liczba części ciała, dla których zastosowano ustawienia mocowania: { $applied } z { $total }. Pozostałe bez zmian.
step_mounting-result-none = Nie zastosowano zmian w ustawieniach mocowania. Sprawdź wskazane części ciała i zacznij od nowa.
step_mounting-verify-title = Sprawdź wynik
step_mounting-verify-description = Unieś lewe kolano, a potem prawe. Sprawdź, czy oba kolana są skierowane do przodu. Unieś palce jednej stopy, a potem drugiej. Jeśli na modelu porusza się przeciwna strona, sprawdź przypisania przed ponowną kalibracją.
step_mounting-verify-arms = Unieś lewą rękę, a potem prawą. Sprawdź, czy na modelu poruszają się ramię i dłoń po tej samej stronie. Jeśli porusza się przeciwna strona, sprawdź przypisania ramion i dłoni.
step_mounting-start-new = Kalibruj od nowa
step_mounting-error-start = Nie udało się rozpocząć kalibracji mocowania.
step_mounting-error-cancel = Nie udało się anulować kalibracji mocowania.
step_mounting-error-reset = Nie udało się wykonać pełnego resetu.
step_mounting-error-directions = Zmierzone kierunki się różnią. Wykonaj pokazany ruch bez obracania się, wyprostuj się i spróbuj ponownie.
step_mounting-status-ERROR_HEAD_TRACKING = Śledzenie gogli zmieniło się lub zostało przerwane. Pozostań w obszarze śledzenia, poczekaj, aż śledzenie się ustabilizuje, i zacznij od nowa. Nie zastosowano zmian w ustawieniach mocowania.
overlay-repeat-motion = Powtórz ruch
overlay-retry-unapplied = Zmierz ponownie brakujące części
overlay-details = Szczegóły
overlay-next = Następne
overlay-previous = Poprzednie
overlay-saving = Zapisywanie kalibracji…
overlay-save-failed = Nie udało się zapisać kalibracji.
overlay-input-unavailable = Kontrolery są niedostępne. Kontynuuj na komputerze.
overlay-display = Widok
overlay-low-battery = Niski poziom baterii
overlay-pin = Przypnij w pokoju
overlay-unpin = Podążaj za głową
overlay-drag = Wskaż tytuł pływającego panelu i przytrzymaj spust, aby go przesunąć.
overlay-distance = Odległość
overlay-height = Wysokość
overlay-size = Rozmiar
overlay-opacity = Krycie
overlay-defaults = Domyślne
overlay-display-error = Nie udało się zapisać ustawień widoku.
overlay-action-error = Akcja niedostępna. Sprawdź urządzenia.
overlay-swap-armed = Powtórz krok, aby potwierdzić zamianę.
overlay-back = Wstecz
overlay-paused = Pomiar wstrzymany
overlay-pause = Wstrzymaj pomiar
overlay-resume = Wznów pomiar
overlay-retry-save = Ponów zapis
overlay-height-calibration = Zmierz wzrost
settings-general-step_mounting_algorithm = Algorytm kalibracji krokiem
settings-general-step_mounting_algorithm-description = Wybierz sposób, w jaki kalibracja krokiem szacuje kierunek trackera na podstawie Twojego kroku.
settings-general-step_mounting_algorithm-enhanced = Ze wskazówkami
settings-general-step_mounting_algorithm-enhanced-description = Uwzględnia przesunięcie podczas kroku i obrót trackerów. Prosi o dodatkowe ruchy tylko wtedy, gdy kierunek jest niejasny.
settings-general-step_mounting_algorithm-quick = Szybki krok
settings-general-step_mounting_algorithm-quick-description = Wystarczy jeden krok. Każdy tracker otrzymuje oszacowany kierunek, nawet gdy oszacowanie jest niepewne.
settings-general-step_mounting_algorithm-quick-warning = Szybki krok może dać mniej dokładne wyniki.
settings-general-step_mounting_algorithm-classic = Klasyczny
settings-general-step_mounting_algorithm-classic-description = Zgodny ze SlimeVR: podwójnie całkuje przyspieszenie w oknie co najmniej 3 s i porównuje przemieszczenie końcowe.
settings-general-fk_settings-constraint_mode = Profil ograniczeń stawów
settings-general-fk_settings-constraint_mode-description = Wybierz między rozdzielonymi limitami anatomicznymi a stożkami ograniczeń ze SlimeVR do porównania A/B.
settings-general-fk_settings-constraint_mode-anatomical = Ulepszony (Anatomiczny)
settings-general-fk_settings-constraint_mode-anatomical-description = Rozdziela odchylenie kostki od inwersji/ewersji, wiąże skręt kolana ze zgięciem, oddziela boczne zgięcie łokcia od rotacji przedramienia oraz ponownie ogranicza stopy po IK.
settings-general-fk_settings-constraint_mode-classic = Klasyczny
settings-general-fk_settings-constraint_mode-classic-description = Odpowiada stożkom ograniczeń z oryginalnego SlimeVR (stożek kostki 55°, stożek kolana 65°, bez ponownego ograniczania kostki po IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Pozycjonowanie Manualne
onboarding-manual_mounting-description = Kliknij na każdy tracker i wybierz w jaki sposób są zamontowane
onboarding-manual_mounting-next = Następny krok
onboarding-manual_mounting-automatic-title = Skalibrowane automatycznie
onboarding-manual_mounting-automatic-description = Kierunek tych trackerów został ustawiony przez kalibrację montażu. Wybierz jeden z nich, aby ustawić go ręcznie.
onboarding-manual_mounting-assign_link-title = Brakuje trackera?
onboarding-manual_mounting-assign_link-description = Wyświetlane są tu tylko trackery przypisane do części ciała

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Kalibracja Pozycji
onboarding-automatic_mounting-description = Aby trackery działały prawidłowo, musimy przypisać im orientację montażu odpowiadającą temu, jak są fizycznie założone na ciele.
onboarding-automatic_mounting-manual_mounting = Pozycjonowanie Manualne
onboarding-automatic_mounting-next = Następny krok
onboarding-automatic_mounting-prev_step = Poprzedni krok
onboarding-automatic_mounting-done-title = Rotacja trackerów została skalibrowana.
onboarding-automatic_mounting-done-description = Kalibracja skończona!
onboarding-automatic_mounting-done-restart = Cofnij się na początek
onboarding-automatic_mounting-mounting_reset-title = Kalibracja Pozycji
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Zrób przysiad w pozycji „narciarskiej” ze zgiętymi nogami i tułowiem pochylonym do przodu{ $feet ->
    [tiptoe] , stojąc na palcach
    *[flat] { "" }
    }. { $arms ->
    [forward] Wyciągnij ręce prosto przed siebie.
    [tpose_up] Rozłóż ręce na boki pod kątem 90 stopni.
    [tpose_down] Opuść ręce swobodnie wzdłuż boków ciała.
    *[back] Trzymaj ręce zgięte.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Naciśnij "Zresetuj Położenie" i poczekaj 3 sekundy zanim trackery się zresetują.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Stań na palcach z obiema stopami skierowanymi do przodu. Alternatywnie możesz to zrobić siedząc na krześle.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Naciśnij "Kalibracja Stóp" i poczekaj 3 sekundy zanim zresetuje pozycje.
onboarding-automatic_mounting-preparation-title = Przygotowania
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Naciśnij przycisk "Pełny reset".
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Stań prosto z rękami po bokach. Upewnij się, że patrzysz przed siebie.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Utrzymaj pozycję, aż skończy się 3-sekundowy timer.
onboarding-automatic_mounting-preparation-v2-done = Wygląda na to, że pełny reset został już niedawno wykonany!
onboarding-automatic_mounting-preparation-example-front = Stań prosto z równoległymi nogami, rękami wzdłuż ciała i patrz przed siebie.
onboarding-automatic_mounting-preparation-example-side = Z boku stój prosto i nie pochylaj się.
onboarding-automatic_mounting-preparation-example-wrong = Nie rozstawiaj nóg ani rąk.
onboarding-automatic_mounting-return-home = Gotowe

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Wróć do skalowania proporcji
onboarding-manual_proportions-fine_tuning_button = Automatyczne dostrajanie proporcji
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Podłącz gogle VR, aby korzystać z automatycznego dostrajania
onboarding-manual_proportions-arms_from_controllers = Ustaw ramiona z kontrolerów
onboarding-manual_proportions-arms_from_controllers-tip = Wyprostuj ręce na boki trzymając kontrolery przed końcem odliczania, aby ustawić długość ramienia i przedramienia.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Podłącz gogle VR i co najmniej jeden śledzony kontroler, aby zmierzyć długość ramion.
onboarding-manual_proportions-export = Eksportuj proporcje
onboarding-manual_proportions-import = Importuj proporcje
onboarding-manual_proportions-normal_increment = Normalny przyrost
onboarding-manual_proportions-precise_increment = Precyzyjny przyrost
onboarding-manual_proportions-grouped_proportions = Zgrupowane proporcje
onboarding-manual_proportions-all_proportions = Wszystkie proporcje
onboarding-manual_proportions-estimated_height = Szacowany wzrost użytkownika

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Wróć do samouczka resetowania
onboarding-automatic_proportions-title = Zmierz swoje ciało
onboarding-automatic_proportions-description = Aby trackery działały poprawnie, musimy znać długość Twoich kości. Ta krótka kalibracja zmierzy je za Ciebie.
onboarding-automatic_proportions-prev_step = Poprzedni krok
onboarding-automatic_proportions-put_trackers_on-title = Załóż trackery
onboarding-automatic_proportions-put_trackers_on-description = Aby skalibrować proporcje, użyjemy trackerów które przed chwilą przypisałeś. Załóż wszystkie trackery, będziesz widział który to który na postaci po prawej.
onboarding-automatic_proportions-put_trackers_on-next = Mam wszystkie trackery założone
onboarding-automatic_proportions-requirements-title = Wymagania

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Masz co najmniej wystarczającą liczbę trackerów do śledzenia stóp (zwykle 5 trackerów).
    Masz włączone i założone trackery oraz gogle VR.
    Twoje trackery i gogle są połączone z serwerem { -app-name } i działają poprawnie (np. bez zacięć, rozłączeń itp.).
    Twoje gogle przesyłają dane o pozycji do serwera { -app-name } (zazwyczaj oznacza to uruchomiony SteamVR połączony z { -app-name } za pomocą sterownika SteamVR od SlimeVR).
    Śledzenie działa poprawnie i dokładnie odwzorowuje Twoje ruchy (np. po wykonaniu pełnego resetu trackery poruszają się we właściwym kierunku podczas kopania, pochylania się, siadania itp.).
onboarding-automatic_proportions-requirements-next = Zapoznałem się z wymaganiami
onboarding-automatic_proportions-start_recording-title = Bądź gotowy żeby się ruszać
onboarding-automatic_proportions-start_recording-description = Będziemy teraz nagrywać specyficzne pozycje i ruchy. Będą one pokazane w następnym okienku. Bądź gotowy po naciśnięciu przycisku!
onboarding-automatic_proportions-start_recording-next = Uruchom nagrywanie
onboarding-automatic_proportions-recording-title = REC
onboarding-automatic_proportions-recording-description-p0 = Nagrywanie w toku...
onboarding-automatic_proportions-recording-description-p1 = Wykonuj ruchy pokazane niżej:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Stojąc prosto, obracaj głowę w kółko.
    Pochyl plecy do przodu i zrób przysiad. Podczas kucania spójrz w lewo, a następnie w prawo.
    Obróć górną część ciała w lewo (przeciwnie do ruchu wskazówek zegara), a następnie sięgnij w dół w kierunku ziemi.
    Obróć górną część ciała w prawo (zgodnie z ruchem wskazówek zegara), a następnie sięgnij w dół w kierunku podłoża.
    Obracaj biodrami okrężnymi ruchami, jakbyś używał hula-hoop.
    Jeśli na nagraniu pozostało trochę czasu, możesz powtarzać te czynności, aż do zakończenia.
onboarding-automatic_proportions-recording-processing = Przetwarzanie wyników

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] Pozostała 1 sekunda
    [few] Pozostały { $time } sekundy
    [many] Pozostało { $time } sekund
    *[other] Pozostało { $time } sekund
    }
onboarding-automatic_proportions-verify_results-title = Zweryfikuj wyniki
onboarding-automatic_proportions-verify_results-description = Sprawdź wyniki poniżej, czy są prawidłowe?
onboarding-automatic_proportions-verify_results-results = Wyniki nagrywania
onboarding-automatic_proportions-verify_results-processing = Przetwarzanie wyniku
onboarding-automatic_proportions-verify_results-redo = Powtórz nagranie
onboarding-automatic_proportions-verify_results-confirm = Wyniki prawidłowe
onboarding-automatic_proportions-done-title = Zmierzono oraz zapisano.
onboarding-automatic_proportions-done-description = Twoja kalibracja ciała została zakończona!
onboarding-automatic_proportions-error_modal-v2 = <b>Uwaga:</b> Wystąpił błąd podczas szacowania proporcji!
    Prawdopodobnie jest to problem z kalibracją montażu. Przed ponowną próbą upewnij się, że śledzenie działa prawidłowo.
    <docs>Sprawdź dokumentację</docs> lub dołącz do naszego <discord>Discorda</discord>, aby uzyskać pomoc ^_^
onboarding-automatic_proportions-error_modal-confirm = Zrozumiano!
onboarding-automatic_proportions-smol_warning = Skonfigurowana wysokość { $height } jest mniejsza niż minimalna akceptowana wysokość { $minHeight }.
    <b>Powtórz pomiary i upewnij się, że są prawidłowe.</b>
onboarding-automatic_proportions-smol_warning-cancel = Przejdź wstecz

## User height calibration
onboarding-user_height-title = Jaki masz wzrost?
onboarding-user_height-need_head_tracker = Do kalibracji wymaganę są gogle vr z kontrolerami.
onboarding-user_height-calculate = Automatycznie oblicz mój wzrost
onboarding-user_height-error_bounds = Wartość jest za wysoka lub za niska
onboarding-user_height-error_format = Nieprawidłowy format danych
onboarding-user_height-next_step = Kontynuuj i zapisz
onboarding-user_height-manual-proportions = Manualne Proporcje Ciała
onboarding-user_height-calibration-title = Postęp kalibracji
onboarding-user_height-calibration-RECORDING_FLOOR = Połóż jeden kontroler na podłodze na pół sekundy. Poczekaj na sygnał, żeby wstać.
onboarding-user_height-calibration-WAITING_FOR_RISE = Powoli wstań, a następnie spójrz prosto przed siebie.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Wstań i spójrz przed siebie
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Upewnij się, że masz głowę poziomo
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Nie patrz w podłogę
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Nie patrz za wysoko
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Kontroler jest skierowany w górę. Połóż go płasko na podłodze lub oprzyj o nią jego końcówkę.
onboarding-user_height-calibration-RECORDING_HEIGHT = Stań prosto i nie ruszaj się przez jedną sekundę.
onboarding-user_height-calibration-DONE = Sukces!
onboarding-user_height-calibration-ERROR_TIMEOUT = Upłynął czas pomiaru. Sprawdź poziom podłogi w VR oraz śledzenie gogli i kontrolera, a następnie spróbuj ponownie.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Wykryty wzrost użytkownika jest zbyt wysoki, spróbuj ponownie.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Wykryty wzrost użytkownika jest zbyt mały. Upewnij się, że stoisz prosto i patrzysz przed siebie pod koniec kalibracji.
onboarding-user_height-calibration-error = Kalibracja nieudana
onboarding-user_height-manual-tip = Podczas regulacji wzrostu wypróbuj różne pozy i zobacz, czy szkielet odzwierciedla twoje ruchy.
onboarding-user_height-reset-warning = <b>Ostrzeżenie:</b> Spowoduje to zresetowanie wszystkich ustawień proporcji do wartości domyślnych.
    Czy na pewno chcesz to zrobić?

## Home
home-settings = Ustawienia strony głównej
home-settings-close = Zamknij
home-connection_group-wifi = Trackery Wi-Fi
home-connection_group-driver = Urządzenia VR
home-connection_group-vmc = Trackery VMC
home-connection_group-vrc = Trackery VRChat OSC
home-new_trackers-count =
    { $count ->
    [one] { $count } nowy tracker
    [few] { $count } nowe trackery
    [many] { $count } nowych trackerów
    *[other] { $count } nowych trackerów
    }
home-new_trackers-pill = Nowe: { $count }
home-new_trackers-add = Dodaj
home-new_trackers-add_all = Dodaj wszystkie
home-new_trackers-adding = Łączenie…
home-new_trackers-ignore = Ignoruj do ponownego uruchomienia { -app-name }
home-new_trackers-official_board = Tracker SlimeVR
home-no_trackers-title = Brak połączonych trackerów
home-no_trackers-description = Aby rozpocząć, podłącz tracker lub włącz istniejące trackery
home-no_trackers-connect = Połącz trackery
home-no_trackers-guide = Zobacz poradnik konfiguracji

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Telemetria na żywo
tracker-connection-dongle_settings = Ustawienia odbiornika
tracker-connection-collapse = Zwiń grupę
tracker-connection-expand = Rozwiń grupę

## Trackers Still On notification
trackers_still_on-modal-title = Trackery nadal włączone
trackers_still_on-modal-description = Jeden lub więcej modułów śledzących jest nadal włączonych.
    Czy nadal chcesz wyjść ze { -app-name }?
trackers_still_on-modal-confirm = Wyjdź ze { -app-name }
trackers_still_on-modal-cancel = Poczekaj...

## Firmware tool globals
firmware_tool-next_step = Następny krok
firmware_tool-previous_step = Poprzedni krok
firmware_tool-ok = Wygląda dobrze
firmware_tool-retry = Powtórz
firmware_tool-select_all = Zaznacz wszystkie trackery
firmware_tool-loading = Ładowanie...

## Firmware tool Steps
firmware_tool = Narzędzie do oprogramowania sprzętowego DIY
firmware_tool-description = Umożliwia konfigurowanie i flashowanie trackerów DIY
firmware_tool-not_available = Ups, narzędzie do oprogramowania sprzętowego nie jest obecnie dostępne. Wróć później!
firmware_tool-not_compatible = Narzędzie oprogramowania układowego nie jest kompatybilne z tą wersją serwera. Proszę zaktualizować swój serwer!
firmware_tool-select_source = Wybierz oprogramowanie do wgrania
firmware_tool-select_source-description = Wybierz oprogramowanie, które chcesz wgrać na urządzenie
firmware_tool-select_source-error = Nie można załadować oprogramowania
firmware_tool-select_source-board_type = Typ urządzenia
firmware_tool-select_source-firmware = Źródło oprogramowania
firmware_tool-select_source-version = Wersja oprogramowania
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Deweloperski
firmware_tool-select_source-latest = Najnowszy
firmware_tool-select_source-prerelease = Wersja przedpremierowa
firmware_tool-select_source-not_selected = Nie wybrano źródła
firmware_tool-select_source-no_boards = Brak dostępnych płytek dla tego źródła
firmware_tool-select_source-no_versions = Brak dostępnych wersji dla tego źródła
firmware_tool-board_defaults = Skonfiguruj swoje urządzenie
firmware_tool-board_defaults-description = Ustaw piny lub ustawienia do twojego urządzenia
firmware_tool-board_defaults-add = Dodaj

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Usuń
firmware_tool-board_defaults-reset = Zresetuj do domyślnych ustawień
firmware_tool-board_defaults-error-required = Wymagane pole
firmware_tool-board_defaults-error-format = Nieprawidłowy format
firmware_tool-board_defaults-error-format-number = To nie liczba
firmware_tool-flash_method_step = Metoda flashowania
firmware_tool-flash_method_step-description = Wybierz metodę flashowania, której chcesz użyć
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Użyj metody bezprzewodowej. Twoje urządzenie będzie aktualizować się przez Wi-Fi. Działa tylko z skonfigurowanymi urządzeniami.
firmware_tool-flash_method_step-ota-info = Używamy Twoich danych wi-fi, aby wgrać tracker i potwierdzić, że wszystko działa poprawnie.
    <b>Nie przechowujemy Twoich danych wifi!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Użyj kabla usb, aby aktualizować urządzenie.
firmware_tool-flashbtn_step = Naciśnij przycisk zasilania
firmware_tool-flashbtn_step-description = Zanim przejdziesz do następnego kroku, musisz zrobić kilka rzeczy
firmware_tool-flashbtn_step-board_SLIMEVR = Naciśnij przycisk flash na płytce drukowanej przed włożeniem, aby włączyć tracker.¶
    Jeśli tracker był już włączony, po prostu go wyłącz i włącz ponownie, naciskając przycisk lub zwierając podkładki flash.¶
    Oto kilka zdjęć, jak to zrobić, zgodnie z różnymi wersjami trackera SlimeVR
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Włącz tracker zwierając drugi prostokątny pad FLASH od krawędzi na górnej stronie płytki, a metalową osłonę mikrokontrolera
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Włącz tracker zwierając drugi prostokątny pad FLASH od krawędzi na górnej stronie płytki, a metalową osłonę mikrokontrolera
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Włącz tracker, naciskając przycisk FLASH na górnej stronie płytki. Dioda LED powinna krótko mrógnąć.
firmware_tool-flashbtn_step-board_OTHER = Przed flashowaniem prawdopodobnie będziesz musiał przełączyć moduł śledzący w tryb bootloadera.¶
    W większości przypadków oznacza to naciśnięcie przycisku rozruchu na płycie przed rozpoczęciem procesu flashowania.¶
    Jeśli na początku flashowania upłynie limit czasu procesu flashowania, prawdopodobnie oznacza to, że moduł śledzący nie był w trybie bootloadera¶
    Aby dowiedzieć się, jak włączyć tryb ładowarki łodzi, zapoznaj się z instrukcjami flashowania swojej tablicy
firmware_tool-flash_method_ota-title = Wgrywanie przez Wi-Fi
firmware_tool-flash_method_ota-devices = Wykryte urządzenia OTA:
firmware_tool-flash_method_ota-no_devices = Nie ma tablic, które można zaktualizować za pomocą OTA, upewnij się, że wybrałeś właściwy typ płyty
firmware_tool-flash_method_serial-title = Wgrywanie przez USB
firmware_tool-flash_method_serial-wifi = Dane uwierzytelniające Wi-Fi:
firmware_tool-flash_method_serial-devices-label = Wykryte urządzenia szeregowe:
firmware_tool-flash_method_serial-devices-placeholder = Wybierz urządzenie szeregowe
firmware_tool-flash_method_serial-unknown_device = { $name } (nierozpoznane)
firmware_tool-flash_method_serial-no_devices = Nie wykryto kompatybilnych urządzeń szeregowych. Upewnij się, że tracker jest podłączony
firmware_tool-build_step = Budowanie
firmware_tool-build_step-description = Trwa tworzenie oprogramowania sprzętowego. Proszę czekać
firmware_tool-flashing_step = Wgrywanie
firmware_tool-flashing_step-description = Twoje trackery migają. Postępuj zgodnie z instrukcjami wyświetlanymi na ekranie
firmware_tool-flashing_step-warning-v2 = Nie odłączaj ani nie wyłączaj trackera podczas procesu przesyłania, chyba że zostaniesz o to poproszony, może to spowodować, że twoje urządzenie stanie się bezużyteczne.
firmware_tool-flashing_step-flash_more = Flashuj więcej trackerów
firmware_tool-flashing_step-exit = Wyjście

## firmware tool build status
firmware_tool-build-QUEUED = Oczekiwanie na zbudowanie...
firmware_tool-build-CREATING_BUILD_FOLDER = Tworzenie folderu kompilacji
firmware_tool-build-DOWNLOADING_SOURCE = Pobieranie kodu źródłowego
firmware_tool-build-EXTRACTING_SOURCE = Ekstrakcja kodu źródłowego
firmware_tool-build-BUILDING = Budowa oprogramowania sprzętowego
firmware_tool-build-SAVING = Zapisywanie kompilacji
firmware_tool-build-DONE = Budowa ukończona
firmware_tool-build-ERROR = Nie można zbudować oprogramowania sprzętowego

## Firmware update status
firmware_update-status-DOWNLOADING = Pobieranie oprogramowania sprzętowego
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Wyłącz i ponownie włącz swój tracker
firmware_update-status-AUTHENTICATING = Uwierzytelnianie z MCU
firmware_update-status-UPLOADING = Przesyłanie oprogramowania sprzętowego
firmware_update-status-SYNCING_WITH_MCU = Synchronizacja z MCU
firmware_update-status-REBOOTING = Ponowne uruchomienie trackera
firmware_update-status-PROVISIONING = Ustawianie danych uwierzytelniających Wi-Fi
firmware_update-status-DONE = Aktualizacja zakończona!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Nie udało się znaleźć urządzenia
firmware_update-status-ERROR_TIMEOUT = Upłynął limit czasu procesu aktualizacji
firmware_update-status-ERROR_DOWNLOAD_FAILED = Nie można pobrać oprogramowania sprzętowego
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Nie udało się uwierzytelnić z MCU
firmware_update-status-ERROR_UPLOAD_FAILED = Nie można załadować oprogramowania sprzętowego
firmware_update-status-ERROR_PROVISIONING_FAILED = Nie można ustawić danych uwierzytelniających Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Metoda aktualizacji nie jest obsługiwana
firmware_update-status-ERROR_UNKNOWN = Nieznany błąd

## Dedicated Firmware Update Page
firmware_update-title = Aktualizacja oprogramowania
firmware_update-devices = Dostępne urządzenia
firmware_update-devices-description = Wybierz trackery, które chcesz zaktualizować do najnowszej wersji oprogramowania SlimeVR
firmware_update-no_devices = Upewnij się, że trackery, które chcesz zaktualizować, są włączone i połączone z Wi-Fi!
firmware_update-changelog-title = Aktualizuję do wersji { $version }
firmware_update-looking_for_devices = Szukasz urządzeń do aktualizacji...
firmware_update-retry = Spróbować ponownie
firmware_update-update = Zaktualizuj wybrane moduły śledzące
firmware_update-exit = Wyjście

## Tray Menu
tray_menu-show = Pokaż
tray_menu-hide = Ukryj
tray_menu-quit = Zakończ

## First exit modal
tray_or_exit_modal-title = Co powinien robić przycisk zamykania?

# Multiline text
tray_or_exit_modal-description = Dzięki temu możesz wybrać, czy chcesz opuścić serwer, czy zminimalizować go do zasobnika po naciśnięciu przycisku zamykania.¶
    ¶
    Możesz to później zmienić w ustawieniach interfejsu!
tray_or_exit_modal-radio-exit = Wyjdź po zamknięciu
tray_or_exit_modal-radio-tray = Minimalizuj do zasobnika systemowego
tray_or_exit_modal-submit = Zachowaj
tray_or_exit_modal-cancel = Anuluj

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Ostrzeżenia dotyczące konfiguracji VRChat
vrc_config-page-desc = Ta strona pokazuje stan ustawień VRChat i pokazuje, jakie ustawienia są niekompatybilne ze { -app-name }. Zdecydowanie zaleca się naprawienie wszelkich pojawiających się tutaj ostrzeżeń, aby zapewnić najlepsze wrażenia użytkownika z { -app-name }.
vrc_config-page-help = Nie możesz znaleźć ustawień?
vrc_config-page-help-desc = Zapoznaj się <a>z naszą dokumentacją na ten temat!</a>
vrc_config-page-big_menu = Śledzenie i IK (duże menu)
vrc_config-page-big_menu-desc = Ustawienia związane z kinematyką odwrotną w dużym menu ustawień
vrc_config-page-wrist_menu = Śledzenie i IK (menu na nadgarstku)
vrc_config-page-wrist_menu-desc = Ustawienia związane z kinematyką odwrotną w małym menu ustawień (menu na nadgarstku)
vrc_config-on = Na
vrc_config-off = Od
vrc_config-setting_name = Nazwa ustawienia VRChat
vrc_config-recommended_value = Zalecana wartość
vrc_config-current_value = Bieżąca wartość
vrc_config-mute = Wycisz Ostrzeżenie
vrc_config-mute-btn = Wycisz
vrc_config-unmute-btn = Odcisz
vrc_config-legacy_mode = Korzystanie ze starszego rozwiązywania kinematyki odwrotnej
vrc_config-disable_shoulder_tracking = Wyłącz śledzenie ramienia
vrc_config-tracker_model = Model śledzenia FBT
vrc_config-avatar_measurement_type = Pomiar awatara
vrc_config-calibration_visuals = Wyświetlanie wizualizacji kalibracji
vrc_config-user_height = Rzeczywista wysokość użytkownika
vrc_config-spine_mode = Tryb kręgosłupa FBT
vrc_config-spine_mode-UNKNOWN = Nieznany
vrc_config-spine_mode-LOCK_HIP = Zablokuj biodra
vrc_config-spine_mode-LOCK_HEAD = Zablokuj głowę
vrc_config-spine_mode-LOCK_BOTH = Zablokuj oba
vrc_config-tracker_model-UNKNOWN = Nieznany
vrc_config-tracker_model-AXIS = Oś
vrc_config-tracker_model-BOX = Pudełko
vrc_config-tracker_model-SPHERE = Sfera
vrc_config-tracker_model-SYSTEM = Systemowy
vrc_config-avatar_measurement_type-UNKNOWN = Nieznany
vrc_config-avatar_measurement_type-HEIGHT = Wysokość
vrc_config-avatar_measurement_type-ARM_SPAN = Rozpiętość ramion

## Error collection consent modal
error_collection_modal-title = Czy możemy zbierać błędy?
error_collection_modal-subtitle = Udostępnianie raportów o błędach pomaga nam szybciej znajdować i naprawiać usterki.
error_collection_modal-change_later = Możesz zmienić to ustawienie później w sekcji Zachowanie na stronie ustawień.
error_collection_modal-confirm = Zgadzam się
error_collection_modal-cancel = Nie chcę

## Crash screen
crash_screen-title = Coś poszło nie tak
crash_screen-description = Interfejs uległ awarii. Ponowne załadowanie zwykle rozwiązuje problem. Jeśli zgłaszasz ten błąd, podaj poniższy identyfikator błędu.
crash_screen-event_id = ID błędu: { $id }
crash_screen-copy = Kopiuj ID błędu
crash_screen-reload = Załaduj ponownie

## Tracking checklist section
tracking_checklist = Lista Kontrolna
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Ustawienia Listy Kontrolnej
tracking_checklist-settings-close = Zamknij

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Zwiń listę kontrolną
tracking_checklist-expand = Rozwiń listę kontrolną
tracking_checklist-status-incomplete = Przygotowania niezakończone
tracking_checklist-status-partial =
    { $count ->
    [one] Masz { $count } ostrzeżenie!
    [few] Masz { $count } ostrzeżeń!
    *[many] Masz { $count } ostrzeżeń!
    }
tracking_checklist-status-complete = Jesteś gotowy korzystać ze { -app-name }!
tracking_checklist-MOUNTING_METHOD = Wybierz metodę kalibracji montażu
tracking_checklist-MOUNTING_METHOD-desc = Wybierz sposób kalibracji trackerów pod kątem ich ułożenia na ciele.
tracking_checklist-MOUNTING_METHOD-settings_desc = Wyświetlane, gdy nie wybrano jeszcze metody kalibracji montażu.
tracking_checklist-MOUNTING_CALIBRATION = Wykonaj kalibrację montażu
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Wyświetlane, gdy trackery wymagają kalibracji montażu.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Wykonaj kalibrację montażu stóp
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Wyświetlane, gdy trackery stóp wymagają kalibracji montażu.
tracking_checklist-FULL_RESET = Wykonaj pełny reset
tracking_checklist-FULL_RESET-desc = Niektóre urządzenia wymagają resetu.
tracking_checklist-FULL_RESET-settings_desc = Wyświetlane, gdy niektóre trackery wymagają pełnego resetu.
tracking_checklist-STEAMVR_DISCONNECTED = Połącz ze SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR nie jest uruchomiony lub nie połączono jeszcze gogli VR ze SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Wyświetlane, gdy SteamVR nie działa lub sterownik SlimeVR nie jest załadowany.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Sterownik został zablokowany przez SteamVR z powodu poprzedniej awarii SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Sterownik jest wyłączony w ustawieniach SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Sterownik nie jest zainstalowany.
tracking_checklist-STEAMVR_DISCONNECTED-open = Uruchom SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Włącz sterownik
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Sterownik jest włączony. Uruchom SteamVR ręcznie. Jeśli już działa, uruchom go ponownie.
tracking_checklist-STEAMVR_HANDS_ENABLED = Trackery dłoni są włączone
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Włączono wirtualne trackery dłoni SteamVR. Spowoduje to brak działania przycisków w SteamVR oraz w grach.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Wyświetlane, gdy śledzenie dłoni jest kierowane do SteamVR/Monado w sposób zastępujący sygnał z prawdziwych kontrolerów.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Wyłącz je
tracking_checklist-STEAMVR_OSC_TRACKERS = Sprawdź wyjścia SteamVR i OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = Sterownik SteamVR jest podłączony. Jeśli używasz tylko trackerów SteamVR, wyłącz trackery OSC, aby w VRChat nie pojawiały się duplikaty.
tracking_checklist-STANDABLE_INSTALLED = Zainstalowano Standable
tracking_checklist-STANDABLE_INSTALLED-desc = Standable często powoduje problemy ze śledzeniem przy jednoczesnym używaniu z { -app-name }. Aby uniknąć problemów, należy całkowicie odinstalować Standable na Steamie.
    Przed odinstalowaniem Standable na Steamie musisz zamknąć SteamVR.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Wyświetlane, gdy wykryto zainstalowane Standable, ponieważ często powoduje ono problemy ze śledzeniem w { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Skalibruj swoje urządzenia
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Nie wykonałeś kalibracji urządzenia. Proszę, pozwól swoim urządzeniom (podświetlonym na żółto) odpocząć na stabilnej powierzchni przez kilka sekund.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Wyświetlane, gdy trackery muszą jeszcze spoczywać na stabilnej powierzchni w celu kalibracji.
tracking_checklist-TRACKER_ERROR = Urządzenia z błędami
tracking_checklist-TRACKER_ERROR-desc = Niektóre z Twoich urządzeń mają błędy. Proszę ponownie uruchomić urządzenia podświetlone na żółto.
tracking_checklist-TRACKER_ERROR-settings_desc = Wyświetlane, gdy tracker zgłasza błąd i wymaga ponownego uruchomienia.
tracking_checklist-VRCHAT_SETTINGS = Konfiguruj ustawienia do VRChat'a
tracking_checklist-VRCHAT_SETTINGS-desc = Źle ustawiłeś ustawienia VRChat'a! Może to negatywnie wpłynąć na twoje śledzenie.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Wyświetlane, gdy ustawienia VRChat mogą pogarszać jakość śledzenia.
tracking_checklist-VRCHAT_SETTINGS-open = Przejdź do ostrzeżeń VRChat
tracking_checklist-UNASSIGNED_HMD = Gogle VR nie są przypisane do głowy
tracking_checklist-UNASSIGNED_HMD-desc = Gogle VR powinny być przypisane jako tracker głowy.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Wyświetlane, gdy gogle VR nie są przypisane do głowy.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Zmień profil sieciowy
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Twój profil sieciowy jest obecnie ustawiony jako Publiczny ({ $adapters }).
    Nie jest to zalecane do prawidłowego działania { -app-name }.
    <PublicFixLink>Zobacz tutaj, jak to naprawić.</PublicFixLink>
    *[other] Niektóre z Twoich kart sieciowych są ustawione jako publiczne:
    { $adapters }
    Nie jest to zalecane do prawidłowego działania { -app-name }.
    <PublicFixLink>Zobacz tutaj, jak to naprawić.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Otwórz panel sterowania
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Wyświetlane, gdy karta sieciowa jest ustawiona jako publiczna, co może uniemożliwić połączenie trackerów.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Skonfiguruj ciągłą kalibrację
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Włącz ciągłą kalibrację, aby zmniejszyć dryf kierunku 6-osiowych trackerów IMU
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Wyświetlane, gdy ciągła kalibracja nie jest włączona.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Otwórz ustawienia ciągłej kalibracji
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Włącz dane śledzenia OSC w VRChat
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat jest połączony, ale nie odsyła danych śledzenia głowy i dłoni. Włącz przełącznik danych śledzenia OSC w ustawieniach VRChat. <OscTrackingLink>Zobacz, jak to włączyć.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Wyświetlane, gdy VRChat jest połączony, ale nie odsyła danych śledzenia głowy i dłoni.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Przejdź do ustawień OSC VRChat
tracking_checklist-ignore = Ignoruj
preview-recenter_mocap = Wyśrodkuj tryb Mocap
preview-disable_render = Wyłącz renderowanie
preview-disabled_render = Renderowanie wyłączone
preview-render_mode = Zmień tryb renderowania
preview-reset_camera = Resetuj kamerę
preview-tracking = Podgląd śledzenia 3D
preview-camera_controls = Obracaj widok strzałkami, a przesuwaj go strzałkami z wciśniętym klawiszem Shift. Zmieniaj powiększenie klawiszami plus i minus. Naciśnij Home, aby zresetować kamerę.
toolbar-mounting_calibration = Kalibracja Pozycji
toolbar-mounting_calibration-pick_method = Wybierz metodę montażu
toolbar-mounting_calibration-default = Ciało
toolbar-mounting_calibration-feet = Stopy
toolbar-mounting_calibration-toes = Palce stóp
toolbar-mounting_calibration-fingers = Palce
toolbar-drift_reset = Reset Poślizgu
toolbar-assigned_trackers = { $count } Przydzielonych urządzeń
toolbar-unassigned_trackers = { $count } Nieprzydzielonych urządzeń

## Native app
titlebar-restore = Przywróć okno
navbar-checklist = Lista kontrolna
navbar-more = Więcej
navbar-vr_mode = Tryb VR
sidebar-skeleton = Szkielet 3D
sidebar-skeleton-unavailable = Podgląd szkieletu niedostępny
sidebar-resize = Zmień rozmiar prawego panelu
settings-sidebar-resize = Zmień rozmiar menu ustawień
proportions-preview-resize = Zmień rozmiar podglądu 3D
sidebar-hide = Ukryj prawy panel
sidebar-show = Pokaż prawy panel
bvh-save_path = Ścieżka pliku BVH
home-connection_group-hid = Trackery HID
home-connection_group-dongle = Odbiornik #{ $id }
home-no_assigned_trackers-title = Brak przypisanych trackerów
home-no_assigned_trackers-description = Przypisz swoje trackery, aby wyświetlić je na tej liście.
tracker-table-column-signal = Ping / Siła sygnału
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Brak bieżącej telemetrii radiowej
tracker-continuous_calibration-locked = Ciągła kalibracja: kierunek zablokowany
tracking_checklist-FIRMWARE_UPDATE = Zaktualizuj oprogramowanie trackerów

## Native settings
settings-section-select = Sekcja ustawień
settings-host-feature_unavailable = Funkcja { $feature } jest niedostępna na tym urządzeniu.
settings-host-service_unavailable = To urządzenie nie udostępnia usługi ustawień.
settings-profiles-active_badge = Aktywny
settings-profiles-no_active = Brak aktywnego profilu
settings-interface-behavior-start_on_boot = Uruchamiaj przy logowaniu
settings-interface-behavior-performance = Wydajność
settings-interface-behavior-fast_mode = Tryb szybki
settings-interface-behavior-fast_mode-description = Odświeżaj podgląd interfejsu częściej.
settings-home-trackers = Pokaż trackery
settings-home-trackers-assigned = Przypisane trackery
settings-home-trackers-all = Wszystkie trackery
settings-keybinds-delay_ms = Opóźnienie (milisekundy)
settings-keybinds-edit = Edytuj
settings-keybinds-empty = Brak zarejestrowanych akcji skrótów.
settings-keybinds-record = Nagraj skrót
settings-keybinds-unbound = Nieprzypisany
settings-tracking-filtering-description = Zrównoważ redukcję drgań względem opóźnienia śledzenia.
settings-tracking-position_constraints = Pozycja i ograniczenia
settings-trackers-calibration_group = Magnetometr i kalibracja
settings-trackers-calibration_mode = Tryb kalibracji
settings-trackers-drift_compensation = Kompensacja dryfu
settings-value-seconds = { $label } (sekundy)
settings-resets-delays = Opóźnienia resetu
settings-resets-delays-description = Czas na przyjęcie pozycji przed każdym resetem.
settings-resets-tap = Reset stuknięciem
settings-resets-tap-description = Włącz gesty resetu na obsługiwanych trackerach.
settings-routing-cell-fixed = Stały
settings-routing-cell-na = Nd.
settings-routing-output-driver_short = Sterownik
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Wysyłaj głowę
settings-osc-vrchat-send_toes = Wysyłaj palce stóp
settings-osc-vrchat-use_oscquery = Wykrywaj przez OSCQuery
settings-osc-vmc-avatar-pick = Wybierz awatara (.vrm lub .glb)…
settings-osc-vmc-avatar-clear = Wyczyść awatara
settings-osc-vmc-avatar-none = Nie wczytano awatara VRM
vrc_config-badge-matches = Zgodne
vrc_config-badge-muted = Wyciszone
vrc_config-badge-review = Do sprawdzenia
vrc_config-empty = Brak ustawień do sprawdzenia.
settings-serial-auto = Auto
settings-serial-baud = { $baud } bodów
settings-serial-connect_tracker = Podłącz tracker przez USB i wybierz jego port szeregowy.
settings-serial-connection_failed = Połączenie szeregowe nie powiodło się
settings-serial-device_disconnected = Wybrany tracker został rozłączony.
settings-serial-device_info = Informacje o urządzeniu
settings-serial-factory_reset-confirm = Przywrócić ustawienia fabryczne trackera { $tracker }?
settings-serial-factory_reset-loss = Dane logowania Wi-Fi i kalibracja trackera zostaną usunięte.
settings-serial-unavailable = To urządzenie nie udostępnia konsoli szeregowej.
settings-serial-waiting_output = Oczekiwanie na dane z portu szeregowego.
settings-logs-level-all = Wszystkie poziomy
settings-logs-level-trace = Trace
settings-logs-matches_empty = Brak wpisów dziennika pasujących do wybranego poziomu.
settings-logs-unavailable = Strumieniowanie logów jest niedostępne na tym urządzeniu.
settings-config-title = Konfiguracja
settings-config-description = Wyświetl bieżącą konfigurację lub otwórz folder z jej plikami.
settings-config-inspect = Pokaż surowy JSON
settings-config-refresh = Odśwież surowy JSON
settings-config-hide = Ukryj JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Pokaż { -app-name }
tray-quit = Zamknij { -app-name }
tray-tooltip = Serwer { -app-name }
exit_warning-title = Trackery są nadal połączone
exit_warning-description =
    { $count ->
    [one] 1 tracker jest obecnie połączony. Zamknięcie { -app-name } zatrzyma śledzenie.
    [few] { $count } trackery są obecnie połączone. Zamknięcie { -app-name } zatrzyma śledzenie.
    [many] { $count } trackerów jest obecnie połączonych. Zamknięcie { -app-name } zatrzyma śledzenie.
    *[other] { $count } trackerów jest obecnie połączonych. Zamknięcie { -app-name } zatrzyma śledzenie.
    }
exit_warning-confirm = Zakończ mimo to
exit_warning-minimize = Minimalizuj do zasobnika
exit_warning-cancel = Anuluj
exit_warning-disable = Nie ostrzegaj ponownie, gdy trackery są połączone
settings-continuous_calibration-unavailable = Niedostępne
settings-continuous_calibration-use_pose = Użyj pozy
settings-continuous_calibration-reset_pose = Resetuj pozę
settings-continuous_calibration-hide_poses = Ukryj opcje póz spoczynkowych
settings-continuous_calibration-loading = Ładowanie ustawień ciągłej kalibracji…
settings-continuous_calibration-settings_unavailable = Ustawienia ciągłej kalibracji są niedostępne.
settings-continuous_calibration-save_error = Nie udało się zapisać ustawień ciągłej kalibracji.
settings-continuous_calibration-debug-report = Raport diagnostyczny
settings-continuous_calibration-debug-copied = Skopiowano
settings-continuous_calibration-debug-copy_requested = Zlecono kopiowanie
settings-continuous_calibration-debug-copy_failed = Nie udało się skopiować. Zaznacz raport, aby skopiować go ręcznie.
settings-continuous_calibration-debug-no_corrections = Nie zgłoszono żadnych korekt trackerów.
settings-continuous_calibration-recorder-get_into_position = Przyjmij pozycję
settings-continuous_calibration-recorder-cancelled = Nagrywanie pozy zostało anulowane.
settings-continuous_calibration-recorder-unavailable = Nagrywanie pozy jest niedostępne.
settings-continuous_calibration-recorder-already_running = Nagrywanie pozy jest już w toku.
settings-continuous_calibration-recorder-start_error = Nie udało się rozpocząć nagrywania pozy.
settings-continuous_calibration-recorder-cancel_error = Nie udało się anulować nagrywania pozy.
tracking_checklist-checking = Sprawdzanie konfiguracji śledzenia…
tracking_checklist-status-checking = Sprawdzanie
tracking_checklist-status-clear = Nie wymaga działania
tracking_checklist-status-required = Wymagane
tracking_checklist-status-blocked = Zablokowane przez wcześniejszy krok
tracking_checklist-status-warning = Zalecane
tracking_checklist-muted_session = Wyciszone na tę sesję
tracking_checklist-muted_permanent = Wyciszone na stałe
tracking_checklist-mute_session = Wycisz na tę sesję
tracking_checklist-mute_permanent = Wycisz na stałe
tracking_checklist-muted_steps = Wyciszone kroki ({ $count })
tracking_checklist-muted_empty = Brak wyciszonych kroków.
tracking_checklist-permanent_unavailable = Stałe wyciszenia są niedostępne. Wyciszenia sesyjne obowiązują do zakończenia sesji.
tracking_checklist-error-open_network = Nie udało się otworzyć ustawień sieci.
tracking_checklist-error-run_action = Nie udało się uruchomić tej akcji.
tracking_checklist-error-save_mute = Nie udało się zapisać tego wyciszenia listy kontrolnej.
vr_mode-unavailable_count = Niedostępne: { $count }
vr_mode-status_summary = Podsumowanie stanu trackerów
onboarding-assign_trackers-update_error = Nie można zaktualizować przypisań trackerów.
onboarding-assign_trackers-stale = Tracker lub aktywny profil uległ zmianie. Wybierz tracker ponownie.
onboarding-assign_trackers-replace_title = Zastąpić tracker przypisany do: { $part }?
onboarding-assign_trackers-replace_desc = Przypisanie trackera { $tracker } zostanie usunięte.
onboarding-assign_trackers-replace_confirm = Zastąp tracker
onboarding-assign_trackers-changed = Przypisany tracker uległ zmianie. Wybierz część ciała ponownie.
onboarding-assign_trackers-reset_desc = Wszystkie przypisane trackery przestaną być przypisane.
onboarding-save_error = Nie można zapisać konfiguracji. Spróbuj ponownie.
onboarding-confirm_error = Nie można otworzyć potwierdzenia konfiguracji.
onboarding-wifi-unavailable = Konfiguracja Wi-Fi przez USB jest niedostępna w tej sesji.
onboarding-wifi-generic_error = Nie można skonfigurować trackera przez USB.
onboarding-wifi-password_min = Wpisz co najmniej 8 bajtów lub pozostaw hasło puste dla sieci otwartej.
calibration-unit-metric = Metryczny (cm)
calibration-unit-imperial = Imperialny (ft, in)
calibration-height-measure_vr = Zmierz w VR
calibration-height-measured = Wzrost zmierzony i zastosowany.
calibration-height-no_progress = Zażądano kalibracji wzrostu. Nie zgłoszono jeszcze bieżącego postępu.
calibration-height-manual = Wprowadź wzrost ręcznie
calibration-height-feet = Stopy
calibration-height-inches = Cale
calibration-height-cm = Centymetry
calibration-height-apply = Zastosuj wzrost
calibration-height-unavailable = Zastosowanie wprowadzonego wzrostu jest niedostępne w tej sesji.
calibration-height-devices_required = Aby zmierzyć wzrost w VR, podłącz gogle i co najmniej jeden kontroler ze śledzeniem pozycji.
calibration-height-replace_title = Zastąpić niestandardowe proporcje ciała?
calibration-height-replace_desc = Skalowanie według wzrostu zastąpi niestandardowe długości kości proporcjami opartymi na wzroście.
calibration-height-replace_confirm = Zastąp proporcje
calibration-height-apply_error = Nie udało się zastosować Twojego wzrostu.
calibration-height-start_error = Nie udało się rozpocząć kalibracji wzrostu.
calibration-height-cancel_error = Nie udało się anulować kalibracji wzrostu.
calibration-height-standing = Wzrost w pozycji stojącej
calibration-height-eye = Wysokość oczu w pozycji stojącej
calibration-height-estimated = Oszacowano
calibration-height-manual_source = Wprowadzono ręcznie
calibration-height-measured_source = Zmierzono w VR
calibration-height-unknown = Nieznane źródło
calibration-height-from_skeleton = Ze szkieletu
calibration-height-tip = Zmiany zapisują się automatycznie. Długości kości zmienią się dopiero po ponownym skalowaniu.
calibration-height-clear = Wyczyść wzrost w pozycji stojącej
calibration-height-save = Zapisz wyświetlaną wartość
calibration-height-scale_standing = Skaluj według wzrostu w pozycji stojącej
calibration-height-scale_eye = Skaluj według wysokości oczu
calibration-height-scale_warning = Długości kości zostaną ustawione od nowa na podstawie Twojego wzrostu w pozycji stojącej. Zmierzona lub wpisana ręcznie wysokość oczu się nie zmieni.
calibration-height-reset_title = Zresetować długości kości?
calibration-height-eye_saved = Zmierzono wysokość oczu. Długości kości pozostały bez zmian.
calibration-height-skeleton = Wysokość szkieletu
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
calibration-height-adopt_skeleton_eye = Użyj wysokości oczu szkieletu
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
calibration-autobone-keep_skeleton = Zachowaj wysokość szkieletu
calibration-autobone-keep_desc = Wyłącz tę opcję, aby oszacować wysokość oczu na podstawie ruchu. Twój wzrost w pozycji stojącej się nie zmieni.
calibration-autobone-eye_updated = Po wybraniu opcji „Zastosuj” zostanie zapisana szacowana wysokość oczu: { $heightCm } cm.
calibration-autobone-eye_fallback = Za mało ruchu, by oszacować wysokość oczu. Zachowano dotychczasową wartość.
calibration-proportions-grouped = Grupowe / proporcje
calibration-proportions-precise = Dokładne długości
calibration-proportions-adjust_ratios = Dostosuj proporcje: { $group }
calibration-proportions-ratios_desc = Zmiana proporcji rozkłada pozostałe długości w tej grupie bez zmiany jej łącznej długości.
calibration-proportions-reset_title = Zresetować proporcje ciała?
calibration-proportions-reset_desc = Twoje niestandardowe długości kości zostaną zastąpione wartościami domyślnymi dla skonfigurowanego wzrostu.
calibration-proportions-reset_button = Przywróć domyślne…
calibration-proportions-import = Importuj JSON…
calibration-proportions-export = Eksportuj JSON…
calibration-proportions-empty = Nie zgłoszono żadnych wymiarów ciała dla aktywnego profilu.
calibration-proportions-grouped_hint = Dostosuj całkowitą długość grupy lub sposób podziału jej poszczególnych części.
calibration-proportions-precise_hint = Wprowadź poszczególne wymiary w centymetrach.
calibration-proportions-editing_unavailable = Edycja wymiarów jest niedostępna w tej sesji.
calibration-proportions-save_error = Nie udało się zapisać tego wymiaru.
calibration-proportions-reset_error = Nie udało się zresetować proporcji ciała.
calibration-proportions-import_error = Nie udało się zaimportować pliku body-proportions.json.
calibration-proportions-export_error = Nie udało się wyeksportować pliku body-proportions.json.
calibration-proportions-export_title = Eksportuj proporcje ciała
calibration-proportions-export_format = Format eksportu
calibration-proportions-export_format_current = Bieżący szkielet
calibration-proportions-export_format_v21 = v21 (starszy)
calibration-proportions-export_saved = Zapisano w { $path }.
calibration-proportions-import_applied = Zastosowano proporcje ciała.
calibration-proportions-import_converted = Proporcje ciała zostały przekonwertowane i zastosowane. Starsze przesunięcia głowy, kontrolerów i trackerów nie mają odpowiedników; zamiast nich używana jest geometria bieżącego szkieletu.
calibration-proportions-export_v21_note = v21 łączy segmenty talii i wysokość kostki w starsze długości. Oddzielne proporcje talii i punkty obrotu kostek nie są zachowywane.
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
calibration-autobone-unavailable_desc = Warstwa zgodności przepisania serwera z Fazy 1 może zgłaszać dostępność AutoBone, ale nie uruchamia AutoBone. Nagrywanie póz i pełna wieloepokowa optymalizacja są planowane na Fazę 2.
calibration-autobone-alternative = Przeskaluj szkielet za pomocą wzrostu lub dostosuj poszczególne wymiary ręcznie.
calibration-autobone-scaled = Przeskalowane proporcje
calibration-autobone-readiness-title = Gotowość trackerów
calibration-autobone-intro = Jeśli kolana są skierowane w złą stronę, najpierw skalibruj mocowanie. Błędny wzrost zniekształca wyniki.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Wszystkie wymagane trackery przesyłają dane i są gotowe do nagrania.
calibration-autobone-readiness-not_ready = AutoBone wymaga aktywnych gogli VR lub trackera głowy (Driver / OSC), trackera tułowia oraz trackerów obu ud i podudzi. Szkielety VMC nie są obsługiwane.
calibration-autobone-readiness-head_pos = Pozycja głowy
calibration-autobone-readiness-head_rot = Obrót głowy
calibration-autobone-readiness-torso = Tracker tułowia
calibration-autobone-readiness-legs = Uda i podudzia
calibration-autobone-readiness-paused = Wznów śledzenie przed uruchomieniem AutoBone.
calibration-autobone-readiness-busy = Poczekaj najpierw na zakończenie kalibracji wzrostu lub mocowania.
calibration-autobone-preserve_height-label = Zachowaj obecny wzrost
calibration-autobone-preserve_height-desc = Domyślnie zachowuje skonfigurowany wzrost bez zmian. Wyłącz, aby pozwolić AutoBone oszacować również wzrost, jeśli nagrany ruch dostatecznie go wyznacza.
calibration-autobone-guide-title = Etapy nagrywania (40 sekund)
calibration-autobone-guide-step_1 = 1. Przez 4 sekundy stój prosto i patrz przed siebie.
calibration-autobone-guide-step_2 = 2. Trzymaj obie stopy płasko na podłodze. Zrób lekki przysiad, sięgnij kolejno do obu kolan i znów zrób przysiad.
calibration-autobone-guide-step_3 = 3. Wróć do pozycji wyjściowej i stój nieruchomo do końca odliczania.
calibration-autobone-start = Rozpocznij nagrywanie
calibration-autobone-recording-title = Nagrywanie ruchu
calibration-autobone-cue-timer = Pozostało: { $seconds } s
calibration-autobone-recording-knees = Zrób dwa przysiady na wygodną głębokość. Po każdym wstań.
calibration-autobone-recording-left = Obróć się lekko w lewo i sięgnij w stronę lewego kolana. Wyprostuj się.
calibration-autobone-recording-right = Obróć się lekko w prawo i sięgnij w stronę prawego kolana. Wyprostuj się.
calibration-autobone-recording-lower = Jeśli możesz, opuść biodra nieco niżej i wyprostuj się.
calibration-autobone-recording-repeat = Zrób jeszcze dwa lekkie przysiady. Nie odrywaj pięt od podłogi.
calibration-autobone-recording-return = Wróć teraz do pozycji wyjściowej. Nie ruszaj się nawet przy wcześniejszym zakończeniu.
calibration-autobone-recording-phase-startNeutral = Stań prosto i patrz przed siebie.
calibration-autobone-recording-phase-endNeutral = Wróć do pozycji neutralnej i stój nieruchomo…
calibration-autobone-recording-timer = { $elapsed } / { $total } s
calibration-autobone-recording-frames = Zsynchronizowane klatki: { $frames }
calibration-autobone-recording-coverage = Głowa ΔY { $hmdCm } cm · Zgięcie kolan { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Zakończ wcześniej
calibration-autobone-processing-title = Optymalizacja proporcji ciała
calibration-autobone-processing-step = Iteracja { $step } / { $total } · RMS kostki { $rmsCm } cm
calibration-autobone-review-title = Sprawdź oszacowania AutoBone
calibration-autobone-review-weak = Niektóre długości wynikają z typowych proporcji lub osiągnęły limit. Jeśli są błędne, sprawdź wzrost i mocowanie, a następnie nagraj ponownie.
calibration-autobone-review-subtitle = Mniejszy poślizg stóp oznacza lepsze dopasowanie do tego nagrania. Sprawdź długości przed zastosowaniem. Profil jeszcze się nie zmienił.
calibration-autobone-review-contact = Szacowane położenie kostek zmieniało się podczas nagrania. Jeśli stopy pozostały na miejscu, sprawdź i zastosuj nowe długości. Jeśli zdarzyło Ci się zrobić krok, nagraj ponownie.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Poślizg stóp w czystym FK (to nagranie)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Szacowane przesunięcie kostki (model stałej wysokości kostki)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Pokrycie nagrania
calibration-autobone-metric-samples-value = Klatki: { $usable } / { $total } · Segmenty kręgosłupa: { $bands }
calibration-autobone-height-updated = Szacowany wzrost: { $heightCm } cm (zostanie zapisany po zastosowaniu).
calibration-autobone-height-fallback = Wzrost pozostał bez zmian, ponieważ to nagranie nie wyznaczyło dostatecznie wysokości oczu.
calibration-autobone-support-dataDriven = Oparte na danych
calibration-autobone-support-bandCoupled = Sprzężone w segmencie
calibration-autobone-support-priorGuided = Oparte na modelu wstępnym
calibration-autobone-support-clamped = Ograniczone zakresem
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Zastosuj proporcje
calibration-autobone-redo = Nagraj ponownie
calibration-autobone-discard = Odrzuć
calibration-autobone-applied = Zastosowano proporcje AutoBone w Twoim profilu.
calibration-autobone-retry = Spróbuj ponownie
calibration-autobone-dismiss = Zamknij
calibration-autobone-action_error = Nie udało się wykonać tej operacji AutoBone.
calibration-autobone-failure-title = Nie udało się ukończyć AutoBone
calibration-autobone-failure-WorkerUnavailable = Proces AutoBone w tle jest niedostępny.
calibration-autobone-failure-MissingTrackers = Wymagane trackery głowy, tułowia lub nóg przestały przesyłać dane podczas nagrywania.
calibration-autobone-failure-InterruptedByReset = Nagrywanie zostało przerwane przez reset szkieletu.
calibration-autobone-failure-InterruptedByPause = Nagrywanie zostało przerwane z powodu wstrzymania śledzenia.
calibration-autobone-failure-InterruptedByConfigChange = Działanie AutoBone zostało przerwane z powodu zmiany ustawień profilu lub przypisań trackerów.
calibration-autobone-failure-SourceChanged = Co najmniej jedno źródło trackerów zmieniło się lub połączyło ponownie podczas nagrywania.
calibration-autobone-failure-HmdTrackingUnstable = Śledzenie gogli gwałtownie przeskoczyło; sprawdź stabilność śledzenia i spróbuj ponownie.
calibration-autobone-failure-InsufficientData = Zarejestrowano za mało zsynchronizowanych klatek.
calibration-autobone-failure-InsufficientMovement = Wykryto zbyt mały zakres przysiadów, zgięcia kolan lub ruchu tułowia.
calibration-autobone-failure-HighResidual = Dopasowanie szacowanych proporcji do nagranego ruchu nie poprawiło się wystarczająco. Sprawdź podany wzrost i mocowanie pasków.
calibration-autobone-failure-FkRegression = Przy nowych długościach przewidywany poślizg stóp wzrósł. Sprawdź podany wzrost i mocowanie pasków.
calibration-autobone-failure-InfeasibleBounds = Nagrana geometria była sprzeczna z fizycznymi ograniczeniami długości kości.
calibration-autobone-failure-NumericalFailure = Podczas optymalizacji wystąpiły niestabilne wartości numeryczne.
calibration-autobone-failure-Cancelled = Kalibracja AutoBone została anulowana.
calibration-autobone-failure-WorkerFailed = Proces AutoBone w tle zakończył się nieoczekiwanym błędem.
calibration-mounting-blocker-full_reset = Stań prosto, patrz przed siebie i wykonaj pełny reset przed rozpoczęciem kalibracji mocowania.
calibration-mounting-blocker-no_trackers = Podłącz i przypisz co najmniej jeden aktywny tracker przed kalibracją mocowania.
calibration-mounting-blocker-positional_head = Kalibracja krokiem wymaga gogli lub trackera głowy ze śledzeniem pozycji.
calibration-mounting-auto_hint = Uruchom odliczanie i utrzymuj pozę do jego zakończenia.
calibration-mounting-fingers = Trzymaj nadgarstki prosto i wyciągnij palce w jednej linii z przedramionami.
calibration-mounting-toes = Trzymaj palce stóp płasko na podłodze. Nie podkurczaj ich.
glove_calibration-title = Kalibracja rękawic
glove_calibration-prepare = Najpierw wykonaj pełny reset i skalibruj mocowanie trackerów na palcach. Oba poniższe kroki obejmują wszystkie śledzone dłonie.
glove_calibration-trackers = Podłącz tracker nadgarstka i co najmniej jeden tracker palca tej samej dłoni. Sprawdź ich przypisanie i stan śledzenia.
glove_calibration-open-hint = 1 z 2. Otwórz dłonie i wyprostuj palce. Nie ruszaj się do końca odliczania.
glove_calibration-open = Zarejestruj otwarte dłonie
glove_calibration-fist-hint = 2 z 2. Zaciśnij pięści i trzymaj je tak do końca odliczania. Kalibracja zostanie wtedy zapisana.
glove_calibration-fist = Zarejestruj pięści i zapisz
glove_calibration-clear-hint = Usunąć z tego profilu zapisaną kalibrację rękawic dla obu dłoni? Obie pozy trzeba będzie zarejestrować ponownie.
glove_calibration-clear = Usuń kalibrację
glove_calibration-cleared = Usunięto kalibrację rękawic.
glove_calibration-saved = Zastosowano kalibrację rękawic. W przypadku tymczasowych trackerów zachowa się ona tylko do końca tej sesji.
glove_calibration-recapture = Ponownie zarejestruj otwarte dłonie. Użyj tych samych trackerów do obu póz.
glove_calibration-bend = Palce były za słabo zgięte. Zaciśnij pięści mocniej i spróbuj ponownie.
calibration-mounting-front = Z przodu
calibration-mounting-side = Z boku
calibration-mounting-feet_detail = Zbliżenie na stopy
calibration-mounting-alignment = Patrz prosto przed siebie. Rozstaw stopy na szerokość bioder. Utrzymaj taki sam odstęp między kolanami i skieruj je w tę samą stronę co palce stóp.
calibration-mounting-live = Twoja poza
calibration-mounting-step_hint = Stań nieruchomo twarzą do przodu przed rozpoczęciem. Zrób jeden krok prosto przed siebie, zatrzymaj się i stój nieruchomo, gdy obliczane są orientacje trackerów.
calibration-mounting-step_start = Rozpocznij kalibrację krokiem
calibration-mounting-step_canceled = Kalibracja krokiem anulowana.
calibration-mounting-step_no_progress = Zażądano kalibracji krokiem. Nie zgłoszono jeszcze bieżącego postępu.
calibration-mounting-manual-no_orientation = Nie zgłoszono orientacji
calibration-mounting-manual-hint = Użyj klawiszy strzałek, gdy kierunek jest zaznaczony, lub wprowadź własny kąt.
calibration-mounting-manual-gamepad_hint = Użyj klawiszy strzałek lub krzyżaka, aby wybrać kierunek. Zatwierdź, aby zastosować.
calibration-mounting-manual-custom_yaw = Własny kąt yaw (stopnie)
calibration-mounting-manual-apply = Zastosuj orientację
calibration-mounting-manual-keep = Zachowaj tę orientację podczas kalibracji pozą lub krokiem
calibration-mounting-manual-fixed = Stała orientacja
calibration-mounting-manual-unfixed = Nieutrwalona
calibration-mounting-manual-fixed_hint = Kalibracja pozą i krokiem pomija ten tracker.
calibration-mounting-manual-unfixed_hint = Kalibracja pozą lub krokiem może zaktualizować tę orientację.
calibration-mounting-manual-assign_first = Przypisz ten tracker do części ciała, aby edytować mocowanie.
calibration-mounting-manual-lock_current = Utrwal bieżącą orientację
calibration-mounting-manual-unlock = Odblokuj orientację
calibration-mounting-manual-unavailable = Zmiany orientacji mocowania są niedostępne w tej sesji.
calibration-mounting-manual-save_error = Nie udało się zapisać orientacji mocowania.
calibration-mounting-select_error = Nie udało się wybrać metody kalibracji mocowania.
tracker-detail-unavailable = Tracker nie jest już dostępny
tracker-detail-hardware_radio = Sprzęt i łączność radiowa
tracker-detail-voltage = Napięcie baterii
tracker-detail-charging = Ładowanie
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Najpierw włącz używanie magnetometru w ustawieniach trackera.
tracker-detail-save_offset = Zapisz przesunięcie
tracker-detail-forget_unavailable = Zapominanie urządzeń Wi-Fi jest niedostępne.
tracker-detail-extra_unavailable = Dodatkowe opcje sterowania trackerem są niedostępne.
tracker-detail-info_error = Nie można wczytać informacji o trackerze.
tracker-detail-telemetry_error = Nie można wczytać telemetrii trackera.
dongle-detail-unavailable = Odbiornik nie jest już dostępny
dongle-detail-save_name = Zapisz nazwę
dongle-detail-rename_unavailable = Zmiana nazwy tego odbiornika jest niedostępna.
dongle-detail-info_error = Nie można wczytać informacji o odbiorniku.
dongle-detail-paired_unavailable = Szczegóły sparowanych trackerów są niedostępne.
dongle-detail-telemetry_error = Nie można wczytać telemetrii odbiornika.
dongle-detail-tracker_details = Szczegóły trackera
firmware-update-title = Aktualizacja oprogramowania
firmware-update-description = Aktualizuj zgodne trackery przez Wi-Fi lub USB. Pozostaw je włączone i podłączone do zakończenia aktualizacji.
firmware-update-unavailable = Aktualizacje firmware są niedostępne na tym hoście.
firmware-update-available = Dostępne aktualizacje
firmware-update-checking = Sprawdzanie podłączonych trackerów pod kątem zgodnych wydań…
firmware-update-none = Brak dostępnych zgodnych aktualizacji dla podłączonych trackerów.
firmware-update-local_file = Wybierz lokalny plik firmware (.bin)…
firmware-update-local_selected = Wybrany obraz: { $name }
firmware-update-unknown_version = Nieznana wersja
firmware-update-version_change = { $current } → { $available }
firmware-update-queue_selected = Dodaj wybrane aktualizacje do kolejki
firmware-update-queue_title = Kolejka aktualizacji
firmware-update-retry = Ponów
firmware-transport-ota = ESP OTA (port TCP { $port })
firmware-transport-serial = Port szeregowy ({ $port })
firmware-stage-queued = W kolejce
firmware-stage-downloading = Pobieranie firmware
firmware-stage-connecting = Łączenie
firmware-stage-authenticating = Uwierzytelnianie
firmware-stage-waiting-for-bootloader = Oczekiwanie na bootloader
firmware-stage-uploading = Przesyłanie
firmware-stage-verifying = Weryfikacja firmware
firmware-stage-rebooting = Ponowne uruchamianie trackera
firmware-stage-provisioning = Konfigurowanie Wi-Fi
firmware-stage-complete = Ukończono
firmware-stage-failed = Niepowodzenie
firmware-tool-intro = Zbuduj lub wybierz firmware dla płytki i IMU swojego trackera, a następnie wgraj je przez obsługiwane połączenie.
firmware-tool-unavailable = Budowanie i wgrywanie firmware jest niedostępne na tym hoście.
firmware-tool-step-configure = Konfiguracja
firmware-tool-step-build = Budowanie
firmware-tool-step-target = Wybierz urządzenie
firmware-tool-step-flash = Wgrywanie
firmware-tool-current = (aktualne)
firmware-tool-board_imu = Płytka i IMU
firmware-tool-loading_sources = Ładowanie źródeł firmware…
firmware-tool-reload_sources = Przeładuj źródła firmware
firmware-tool-no_sources = Brak dostępnych źródeł firmware.
firmware-tool-choose_source = Wybierz źródło firmware
firmware-tool-choose_board = Wybierz płytkę
firmware-tool-choose_imu = Wybierz IMU
firmware-tool-build_button = Zbuduj firmware
firmware-tool-select_local_bin = Wybierz lokalny obraz .bin…
firmware-tool-back_configure = Powrót do konfiguracji
firmware-tool-retry_build = Ponów budowanie
firmware-tool-choose_device = Wybierz urządzenie
firmware-tool-built_image = Zbudowany obraz: { $label }
firmware-tool-no_targets = Nie znaleziono zgodnego urządzenia docelowego. Podłącz płytkę przez USB lub włącz tracker obsługujący OTA.
firmware-tool-boot_button_hint = Przed wgraniem przełącz płytkę w tryb bootloadera za pomocą przycisku boot.
firmware-tool-unknown_board_hint = Nie można wykryć typu płytki przez ten port. Sprawdź, czy podłączona płytka odpowiada wybranemu obrazowi.
firmware-tool-wifi_after_flash = Skonfiguruj Wi-Fi po wgraniu
firmware-tool-wifi_usb_hint = Dane uwierzytelniające są przesyłane do trackera przez USB, a nie do usługi budowania.
firmware-tool-keep_powered = Podczas wgrywania pozostaw urządzenie włączone i podłączone.
firmware-tool-change_config = Zmień konfigurację
firmware-tool-flash_wifi = Wgraj przez Wi-Fi
firmware-tool-flash_usb = Wgraj przez USB
firmware-tool-retry_flash = Ponów flashowanie
firmware-tool-build_another = Zbuduj kolejny obraz

# Diagnostic charts

charts-history_window = Okno historii
charts-now = Teraz
charts-no_samples = Brak próbek w tym oknie
charts-latest_samples = Najnowsze próbki
charts-seconds_ago = { $seconds } s temu
charts-telemetry_unavailable = Telemetria na żywo jest niedostępna
charts-telemetry_waiting = Oczekiwanie na telemetrię trackera
charts-receiver_unavailable = Telemetria odbiornika jest niedostępna
charts-receiver_waiting = Oczekiwanie na telemetrię odbiornika
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Żyroskop / magnetometr
charts-radio_rssi_loss = RSSI radia / utrata
charts-min_max = Min/Maks
charts-series_loss = Utrata
charts-column_gap = Luka
charts-packet_gaps = Luki i utrata pakietów
charts-no_receiver_history = Brak historii odbiornika
charts-no_gaps = Brak zaobserwowanych luk w tym oknie
charts-gaps_summary =
    { $count ->
    [one] 1 luka w tym oknie · Krótkie słupki: opóźnione · Wysokie słupki: utracone
    [few] { $count } luki w tym oknie · Krótkie słupki: opóźnione · Wysokie słupki: utracone
    [many] { $count } luk w tym oknie · Krótkie słupki: opóźnione · Wysokie słupki: utracone
    *[other] { $count } luki w tym oknie · Krótkie słupki: opóźnione · Wysokie słupki: utracone
    }
charts-packets_dropped = { $count } utracono
charts-no_confirmed_loss = brak potwierdzonej utraty pakietów
charts-gap_timeline_label = Oś czasu luk pakietów. Użyj klawiszy strzałek, aby sprawdzić zdarzenia.
charts-observed_outage = zaobserwowana przerwa
tracker-detail-assign_error = Nie udało się zmienić przypisania trackera.
tracker-detail-mag_error = Nie udało się zmienić ustawienia użycia magnetometru.
tracker-detail-offset_error = Nie udało się zapisać przesunięcia kości.
tracker-detail-forget_error = Nie udało się zapomnieć trackera Wi-Fi.
tracker-detail-mag_unsupported = Ten tracker nie ma magnetometru.
dongle-detail-rename_error = Nie udało się zmienić nazwy odbiornika.
calibration-mounting-calibrate_error = Nie udało się skalibrować mocowania.
calibration-mounting-full_reset_error = Nie udało się wykonać pełnego resetu.
calibration-mounting-countdown = Odliczanie kalibracji mocowania
calibration-mounting-stand_upright_hint = Stań prosto i patrz przed siebie przed naciśnięciem.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Przywróć domyślne
preview-enable_render = Włącz renderowanie
preview-hidden_click_to_enable = Kliknij, aby ponownie włączyć podgląd 3D
tracker-rotation-raw = Surowa rotacja
tracker-rotation-output = Rotacja wyjściowa
tracker-settings-model_preview-hide = Ukryj
tracker-settings-model_preview-show = Pokaż podgląd 3D
widget-skeleton_visualizer-pause = Wstrzymaj
widget-skeleton_visualizer-resume = Wznów
onboarding-assign_trackers-undo = Cofnij
onboarding-assign_trackers-reset_confirm_count = Wszystkie przypisane trackery ({ $count }) utracą przypisanie. Możesz to od razu cofnąć.
onboarding-assign_trackers-reset_undone = Przywrócono poprzednie przypisania.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Importuj ze SlimeVR
official-import-description = Zaimportuj proporcje ciała, przypisania i orientację trackerów, ustawienie ciągłej kalibracji i wyjścia OSC/VMC. Dla SlimeVR v21 (wersja samodzielna lub Steam) wybierz vrconfig.yml, a dla samodzielnej wersji v22 folder konfiguracji z plikiem global.json.
official-import-rescan = Skanuj ponownie
official-import-choose_file = Wybierz plik…
official-import-file_too_large = Wybrany plik konfiguracji jest zbyt duży, aby go odczytać.…
official-import-mode-new_profile = Importuj do nowego profilu
official-import-mode-new_profile_desc = Utwórz osobny zaimportowany profil i przełącz się na niego zamiast nadpisywać aktywny profil.
official-import-profile_name = Nazwa nowego profilu
official-import-profile_name_placeholder = zaimportowany
official-import-detected_heading = Wykryte instalacje SlimeVR
official-import-detected_scanning = Skanowanie standardowych folderów konfiguracji SlimeVR…
official-import-detected_empty = Nie wykryto folderów konfiguracji SlimeVR w standardowych lokalizacjach. Wybierz plik vrconfig.yml lub plik JSON z wersji v22 albo wpisz ścieżkę folderu poniżej.
official-import-badge-classic = vrconfig.yml (format { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Importuj
official-import-path_placeholder = Ścieżka do pliku vrconfig.yml lub folderu konfiguracji SlimeVR v22…
official-import-import_path = Ścieżka importu
official-import-summary-height = Wzrost { $heightCm } cm (niestandardowe kości: { $bones })
official-import-summary-bones_only = Niestandardowe kości: { $bones }
official-import-summary-trackers = Przypisane trackery: { $assigned }/{ $total }
official-import-result-title = Zaimportowano do ustawień „{ $settingsProfile }” oraz profilu użytkownika „{ $userProfile }”
official-import-serial-autoscroll = Automatyczne przewijanie
official-import-serial-copy = Kopiuj
official-import-serial-copied = Skopiowano
official-import-serial-set_wifi = Ustaw Wi-Fi…
official-import-serial-wifi_title = Skonfiguruj Wi-Fi trackera
official-import-serial-wifi_desc = Wyślij dane sieci Wi-Fi przez port szeregowy USB do podłączonego trackera ESP.
official-import-serial-wifi_ssid = Nazwa sieci (SSID)
official-import-serial-wifi_password = Hasło

# First-close tray choice & desktop preferences
tray_first_close-title = Zamknąć { -app-name }?
tray_first_close-description = Wybierz, co ma się stać po zamknięciu okna { -app-name }. Możesz to zmienić później w Ustawienia → Zachowanie → Zachowanie przy zamykaniu.
tray_first_close-minimize = Minimalizuj do zasobnika
tray_first_close-quit = Zakończ { -app-name }
tray_first_close-remember = Zapamiętaj mój wybór
settings-interface-behavior-close_behavior = Zachowanie przy zamykaniu
settings-interface-behavior-close_behavior-description = Wybierz, co ma się stać po kliknięciu przycisku zamknięcia głównego okna.
settings-interface-behavior-close_behavior-ask = Pytaj za każdym razem
settings-interface-behavior-close_behavior-minimize = Minimalizuj do zasobnika
settings-interface-behavior-close_behavior-quit = Zakończ od razu
settings-sidebar-about = O programie
settings-sidebar-about_updates = O programie i aktualizacje
settings-about-description = Informacje o projekcie, aktualizacje aplikacji, dane kompilacji, wyłączenie odpowiedzialności i licencje.
settings-about-project = Projekt
settings-about-build_time = Czas kompilacji
settings-about-git_sha = Commit kompilacji (SHA)
settings-about-disclaimer-title = Wyłączenie odpowiedzialności
settings-about-disclaimer-body = { -app-name } to zmodyfikowana wersja SlimeVR Server, napisana od nowa i wydana pod inną nazwą. Jest to wersja opracowana przez osoby trzecie, nie jest powiązana ze SlimeVR i nie ma jego wsparcia ani aprobaty. SlimeVR nie odpowiada za problemy z tą wersją; zgłaszaj je twórcom tego projektu. Wszystkie powiązane nazwy i znaki towarowe należą do ich właścicieli.
settings-interface-behavior-gamepad_navigation = Nawigacja kontrolerem
settings-interface-behavior-gamepad_navigation-description = Zezwalaj podłączonym kontrolerom na nawigację po interfejsie { -app-name }.
settings-sidebar-maintenance = Konserwacja dodatków
settings-maintenance-description = Zarządzaj sterownikami SteamVR, skrótami na kontrolerach i narzędziami konserwacji.
settings-maintenance-driver-title = Sterownik SteamVR OpenVR
settings-maintenance-driver-update_failed_title = Nie udało się zarejestrować sterownika SteamVR OpenVR
settings-maintenance-driver-update_running = Zamknij SteamVR i wybierz „{ firmware_tool-retry }”, aby zainstalować odpowiednią wersję sterownika { -app-name }.
settings-maintenance-driver-update_missing = Nie znaleziono konfiguracji SteamVR. Uruchom SteamVR raz, a następnie zamknij go i wybierz „{ firmware_tool-retry }”, aby aplikacja { -app-name } mogła zarejestrować sterownik.
settings-maintenance-driver-update_failed = Aplikacji { -app-name } nie udało się zaktualizować sterownika SteamVR.
settings-maintenance-driver-update_ignore = Ignoruj
settings-maintenance-driver-update_ignore_hint = Jeśli nie potrzebujesz teraz SteamVR (na przykład korzystasz z OSC na samodzielnych goglach), wybierz „{ settings-maintenance-driver-update_ignore }”, aby pominąć rejestrację sterownika. Możesz go później zarejestrować ręcznie w { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Zarządzaj dołączonym sterownikiem { -bundled-driver-name } i przełączaj się między { -bundled-driver-name } a sterownikiem SlimeVR bez uprawnień administratora.
settings-maintenance-steamvr-runtime = Środowisko uruchomieniowe SteamVR
settings-maintenance-driver-rust = Dołączony sterownik ({ -bundled-driver-name })
settings-maintenance-driver-official = Sterownik SlimeVR
settings-maintenance-driver-conflict = Zarówno sterownik { -bundled-driver-name }, jak i sterownik SlimeVR są włączone. Przełącz na jeden z nich, aby uniknąć zduplikowanych wirtualnych trackerów.
settings-maintenance-driver-actions = Akcje sterownika
settings-maintenance-driver-actions-description = Zmiany zaczną obowiązywać po ponownym uruchomieniu SteamVR, jeśli jest obecnie uruchomiony.
settings-maintenance-driver-register = Zarejestruj i włącz
settings-maintenance-driver-unregister = Wyrejestruj
settings-maintenance-driver-registered = Zarejestrowany
settings-maintenance-driver-version_bundled = Dołączony v{ $version }
settings-maintenance-driver-version_mismatch = Zarejestrowany v{ $registered } · Dołączony v{ $bundled }
settings-maintenance-driver-register_only = Zarejestruj
settings-maintenance-driver-flatpak = Sterownik jest rejestrowany przy uruchomieniu zarówno dla natywnej instalacji Steam, jak i Steam zainstalowanego przez Flatpak. Wyrejestruj sterownik, aby zatrzymać automatyczną rejestrację. Zarejestruj go ponownie, aby ją znów włączyć.
settings-maintenance-driver-possible_conflict = Zarówno sterownik { -bundled-driver-name }, jak i sterownik SlimeVR są zarejestrowane. Włącz tylko jeden z nich w SteamVR, aby uniknąć zduplikowanych trackerów.
settings-maintenance-driver-switch_rust = Użyj { -bundled-driver-name }
settings-maintenance-driver-switch_official = Przełącz na sterownik SlimeVR
settings-maintenance-state-running = Działa
settings-maintenance-state-not_running = Nie działa
settings-maintenance-state-enabled = Włączony
settings-maintenance-state-disabled = Wyłączony
settings-maintenance-state-blocked = Zablokowany
settings-maintenance-state-not_installed = Niezainstalowany
settings-maintenance-bindings-title = Skróty na kontrolerach SteamVR
settings-maintenance-bindings-status = Usługa skrótów
settings-maintenance-bindings-autostart = Włącz automatycznie przy uruchamianiu SteamVR
settings-maintenance-bindings-autostart-description = W ustawieniach powiązań kontrolerów SteamVR wybierz { -app-name }, aby przypisać przyciski do resetowania, kalibracji mocowania i wstrzymywania śledzenia.
settings-maintenance-bindings-actions = Zaawansowana diagnostyka
settings-maintenance-bindings-start = Uruchom
settings-maintenance-bindings-stop = Zatrzymaj
settings-maintenance-bindings-restart = Uruchom ponownie
settings-maintenance-bindings-disable = Wyłącz
settings-maintenance-bindings-state-running = Działa
settings-maintenance-bindings-state-waiting_for_steamvr = Oczekiwanie na SteamVR
settings-maintenance-bindings-state-stopped = Zatrzymany
settings-maintenance-bindings-state-disabled = Wyłączony
settings-maintenance-bindings-state-failed = Błąd
settings-maintenance-bindings-retry-paused = Wstrzymano automatyczne próby. Aby spróbować ponownie, uruchom jeszcze raz usługę skrótów lub SteamVR.
settings-maintenance-bindings-unresponsive = OpenVR nie odpowiada. Jeśli problem nie ustąpi, uruchom ponownie { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR nie działa. Skróty włączą się automatycznie po uruchomieniu SteamVR.
settings-maintenance-bindings-feedback-steamvr_required = Aby ręcznie włączyć skróty, najpierw uruchom SteamVR.
settings-maintenance-tools-title = Narzędzia konserwacji systemu
settings-maintenance-tools-description = Wyjątki Zapory systemu Windows oraz sterowniki ESP USB-to-Serial wymagają uprawnień administratora i uruchamiają się w osobnym, widocznym oknie konsoli, aby uniknąć cichego podnoszenia uprawnień oraz fałszywych alarmów programów antywirusowych.
settings-maintenance-tools-external = Narzędzia zewnętrzne
settings-maintenance-tools-external-description = Uruchom dołączoną interaktywną konsolę narzędziową lub otwórz folder aplikacji.
settings-maintenance-tools-open_script = Otwórz konsolę narzędzi
settings-maintenance-tools-open_app_dir = Otwórz folder aplikacji
settings-maintenance-backup-title = Kopia zapasowa i przywracanie
settings-maintenance-backup-mobile_title = Kopia zapasowa konfiguracji
settings-maintenance-backup-description = Wyeksportuj profile, przypisania trackerów i ustawienia aplikacji do przenośnego archiwum .zip lub przywróć wcześniejszą kopię.
settings-maintenance-backup-mobile_description = Przywróć profile, przypisania trackerów i ustawienia aplikacji z przenośnej kopii .zip utworzonej na komputerze.
settings-maintenance-backup-include_media = Dołącz modele VRM i własne dźwięki
settings-maintenance-backup-include_media-description = Dodaje zapisane awatary VRM i własne pliki dźwiękowe do archiwum kopii zapasowej (zwiększa rozmiar pliku).
settings-maintenance-backup-actions = Archiwum konfiguracji
settings-maintenance-backup-actions-description = Przywrócenie kopii najpierw automatycznie zapisuje kopię bezpieczeństwa bieżących ustawień.
settings-maintenance-backup-export = Eksportuj kopię (.zip)
settings-maintenance-backup-import = Importuj kopię (.zip)
settings-maintenance-backup-save_title = Eksportuj kopię konfiguracji
settings-maintenance-backup-open_title = Importuj kopię konfiguracji
settings-maintenance-backup-filter = Kopia konfiguracji (.zip)
settings-maintenance-backup-too_large = Wybrana kopia zapasowa przekracza limit { $maxMb } MB.
settings-maintenance-backup-exported = Wyeksportowano { $files } plik(ów) do { $path }.
settings-maintenance-backup-exported_count = Wyeksportowano kopię konfiguracji ({ $files } plik(ów)).
settings-maintenance-backup-import-confirm_title = Przywrócić kopię konfiguracji?
settings-maintenance-backup-import-confirm_body = Ta kopia została utworzona { $date } ({ -app-name } { $version }) i zawiera { $files } plik(ów) ({ $media } plik(ów) multimedialnych). Bieżące ustawienia zostaną automatycznie zarchiwizowane przed przywróceniem.
settings-maintenance-backup-import-confirm_action = Przywróć kopię
settings-maintenance-backup-import-cancel = Anuluj
settings-maintenance-backup-imported = Przywrócono { $files } plik(ów) z kopii zapasowej. Automatycznie zapisano kopię bezpieczeństwa poprzednich ustawień.
settings-maintenance-backup-imported_partial = Przywrócono { $files } plik(ów) z kopii zapasowej, ale nie udało się przywrócić części wpisów lokalnej pamięci aplikacji: { $error }. Automatycznie zapisano kopię bezpieczeństwa poprzednich ustawień.
settings-maintenance-unregister_all-title = Wyrejestruj wszystkie integracje systemowe
settings-maintenance-unregister_all-description = Przygotowuje instalację do usunięcia przez wyrejestrowanie sterownika SteamVR, wyłączenie autostartu ze SteamVR, wyłączenie uruchamiania przy logowaniu i bezpieczne usunięcie plików mostka Flatpak. Kalibracja, profile i dane użytkownika nigdy nie są usuwane.
settings-maintenance-unregister_all-description_login_only = Przygotowuje instalację do usunięcia przez wyłączenie uruchamiania przy logowaniu. Kalibracja, profile i dane użytkownika nigdy nie są usuwane.
settings-maintenance-unregister_all-field = Czyszczenie przed odinstalowaniem
settings-maintenance-unregister_all-field-description = Usuwa wpisy systemowe i SteamVR, zachowując wszystkie dane osobiste i profile w stanie nienaruszonym.
settings-maintenance-unregister_all-action = Wyrejestruj wszystkie integracje
settings-maintenance-unregister_all-confirm_title = Wyrejestrować wszystkie integracje systemowe?
settings-maintenance-unregister_all-confirm_body = Spowoduje to wyrejestrowanie sterownika OpenVR SteamVR, wyłączenie opcji Uruchamiaj ze SteamVR oraz Uruchamiaj przy logowaniu, a także usunięcie katalogów mostka Flatpak, gdy SteamVR jest zamknięty. Twoje profile użytkownika, kalibracja i dane osobiste pozostaną nietknięte.
settings-maintenance-unregister_all-confirm_body_login_only = Spowoduje to wyłączenie opcji Uruchamiaj przy logowaniu. Twoje profile użytkownika, kalibracja i dane osobiste pozostaną nietknięte.
settings-maintenance-unregister_all-confirm_action = Wyrejestruj wszystko
settings-maintenance-unregister_all-success = Wyrejestrowano wszystkie integracje systemowe. Twoje profile, kalibracja i dane osobiste nie zostały zmienione.
settings-maintenance-unregister_all-partial = Niektórych integracji systemowych nie udało się wyrejestrować: { $details }. Pozostałe kroki zakończyły się powodzeniem, a Twoje dane osobiste nie zostały zmienione.
settings-maintenance-unregister_all-failed = Nie udało się wyrejestrować integracji systemowych: { $details }. Twoje profile, kalibracja i dane osobiste nie zostały zmienione.
settings-maintenance-unregister_all-step-driver = Sterownik SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = Uruchamiaj ze SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Uruchamiaj przy logowaniu
settings-shortcuts-registration_failed = System nie mógł zarejestrować co najmniej jednego globalnego skrótu.
settings-interface-behavior-start_with_steamvr = Uruchamiaj ze SteamVR
settings-interface-behavior-start_with_steamvr-description = Zarejestruj { -app-name } jako aplikację nakładki startowej SteamVR, aby uruchamiała się automatycznie przy starcie SteamVR.
settings-interface-behavior-close_with_steamvr = Zamykaj ze SteamVR
settings-interface-behavior-close_with_steamvr-description = Automatycznie zamykaj { -app-name } po zamknięciu SteamVR w trakcie sesji.
settings-interface-behavior-steamvr_overlay = Aplikacja nakładki SteamVR
settings-interface-behavior-steamvr_overlay-description = Panel SteamVR pokazuje okno aplikacji { -app-name } z pulpitu.
settings-interface-behavior-steamvr_tracker_alerts = Powiadomienia o rozłączeniu trackera
settings-interface-behavior-steamvr_tracker_alerts-description = Pokaż powiadomienie w VR, gdy tracker straci połączenie lub połączy się ponownie.
settings-interface-behavior-steamvr_hid_tracker_alerts = Uwzględnij trackery HID
settings-interface-behavior-steamvr_low_battery_alerts = Powiadomienia o niskim poziomie baterii trackerów
settings-interface-behavior-steamvr_calibration_guide = Przewodnik kalibracji w VR
settings-interface-behavior-steamvr_calibration_guide-description = Wyświetlaj instrukcje kalibracji w goglach. Kalibrację można rozpocząć z pulpitu także po wyłączeniu aplikacji nakładki.

## Windows installer
installer-group-steamvr = Integracja ze SteamVR:
installer-group-system = Opcje systemowe (zapora i ESP wymagają uprawnień administratora):
installer-task-steamvr_keep = Zachowaj istniejący sterownik SteamVR bez zmian (bezpieczne podczas działania VR)
installer-task-steamvr_install = Zainstaluj / zaktualizuj i włącz sterownik { -bundled-driver-name } (wyłącza sterownik SlimeVR, jeśli jest obecny)
installer-task-firewall = Dodaj / zaktualizuj wyjątki Zapory systemu Windows
installer-task-esp = Zainstaluj sterowniki USB dla ESP (tylko do trackerów Wi-Fi, zbędne przy korzystaniu z odbiornika)
installer-uninstall-title = Odinstaluj { -app-name }
installer-uninstall-desc = Wybierz dodatkowe elementy do usunięcia podczas odinstalowywania { -app-name }. Ustawienia i dane kalibracji są domyślnie zachowywane.
installer-uninstall-purge-label = Usuń wszystkie osobiste ustawienia i dane aplikacji
installer-uninstall-purge-hint = Usuwa profile kalibracji, proporcje ciała, modele VRM, zainstalowane wtyczki oraz dane lokalne w:
installer-uninstall-firewall-label = Usuń reguły Zapory systemu Windows dla { -app-name }
installer-uninstall-firewall-hint = Wymaga potwierdzenia administratora. Odrzucenie monitu nie przerwie odinstalowywania.
installer-uninstall-continue = Odinstaluj
installer-uninstall-purge-confirm = Czy na pewno chcesz trwale usunąć wszystkie ustawienia, profile kalibracji, proporcje ciała, modele VRM i wtyczki aplikacji { -app-name }? Tej operacji nie można cofnąć.

## Upstream parity & quality additions
settings-serial-clear_pairing = Wyczyść parowanie
settings-serial-clear_pairing-confirm = Wyczyścić parowanie na { $tracker }?
settings-serial-clear_pairing-loss = Zapisane na tym urządzeniu powiązania sparowanych trackerów zostaną usunięte.
home-sort-label = Sortuj trackery
home-sort-default = Domyślnie (według urządzenia)
home-sort-body_part = Część ciała
home-sort-asc = Rosnąco
home-sort-desc = Malejąco
tracker-warmup-label = Gotowość termiczna
tracker-warmup-startup_hold-short = Nie ruszaj ({ $secs }s)
tracker-warmup-startup_hold-detail = Utrzymaj tracker w bezruchu przez jeszcze { $secs } s, aby dryft żyroskopu ustabilizował się po uruchomieniu.
tracker-warmup-cold_start-short = Zimny start
tracker-warmup-cold_start-detail = Wykryto zimny start. Wyłącz tracker, pozwól mu nagrzać się do temperatury pokojowej i włącz ponownie.
tracker-warmup-warming_up-short = Nagrzewanie ({ $mins }m)
tracker-warmup-warming_up-detail = Stabilność temperatury nie została jeszcze potwierdzona (czas pracy: { $mins } min). Tylko informacyjnie; kalibracja nie czeka na to.
tracker-warmup-stable-short = Temperatura stabilna
tracker-warmup-stable-detail = Temperatura IMU ustabilizowała się (zmiana < 0,5 °C). Tylko informacyjnie.
settings-osc-vmc-avatar-add = Dodaj VRM
settings-osc-vmc-avatar-remove = Usuń { $name }
settings-interface-appearance-date_format = Format daty
settings-interface-appearance-date_format-description = Określa sposób wyświetlania dat w dziennikach, informacjach O programie i datach kompilacji firmware.
settings-interface-appearance-date_format-auto = Automatyczny ({ $sample })
settings-interface-sounds-custom_title = Własne dźwięki powiadomień
settings-interface-sounds-custom_description = Wybierz własne pliki audio (WAV, OGG, FLAC lub MP3) dla poszczególnych sygnałów dźwiękowych.
settings-interface-sounds-default = Wbudowany domyślny
settings-interface-sounds-choose = Wybierz
settings-interface-sounds-preview = Odsłuchaj dźwięk
settings-interface-sounds-reset = Resetuj
settings-interface-sounds-slot-full_reset = Pełny reset
settings-interface-sounds-slot-yaw_reset = Reset odchylenia
settings-interface-sounds-slot-mounting_reset = Reset położenia
settings-interface-sounds-slot-countdown = Dźwięk odliczania
settings-interface-sounds-slot-tracking_pause = Wstrzymaj śledzenie
settings-interface-sounds-slot-tracking_play = Wznów śledzenie
settings-interface-sounds-slot-mew = Dźwięk resetu
tracker-status-fallback = Podtrzymanie
tracker-detail-drift_rate = Szybkość dryftu odchylenia (Yaw)
tracker-detail-mounting_axis_offset = Odchylenie osi mocowania
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Utrzymuj trasy tułowia i nóg po rozłączeniu
settings-routing-fallback-description = Podtrzymuje wyjścia SteamVR i VRChat OSC dla łańcuchów tułowia i nóg, dopóki działają sąsiednie trackery; wyłącza automatycznie dla rąk i łokci, by przejęło je IK gry.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Wygładzanie adaptacyjne do prędkości
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Zmniejsza opóźnienie wygładzania przy szybkim ruchu, zachowując płynne filtrowanie przy powolnym ruchu lub bezruchu.
settings-continuous_calibration-pause_not_upright-label = Wstrzymaj centrowanie poza staniem i siedzeniem
settings-continuous_calibration-pause_not_upright-description = Zachowuje blokadę spoczynkową, ale wstrzymuje dynamiczne centrowanie odchylenia w pozycji klęczącej lub leżącej.
settings-sidebar-diagnostics = Diagnostyka połączenia
settings-diagnostics-description = Stan połączenia na żywo, częstotliwość telemetrii, utrata pakietów, dryft odchylenia oraz zdarzenia rozłączeń i zacięć w bieżącej sesji.
settings-diagnostics-summary-title = Podsumowanie sesji
settings-diagnostics-uptime = Czas działania sesji
settings-diagnostics-active = Aktywne trackery
settings-diagnostics-fallback = Aktywne podtrzymanie
settings-diagnostics-drops = Rozłączenia i problemy
settings-diagnostics-trackers-title = Stan połączenia trackerów
settings-diagnostics-trackers-empty = Nie wykryto jeszcze żadnych trackerów w tej sesji.
settings-diagnostics-unavailable = Diagnostyka połączenia nie jest dostępna z bieżącego hosta.
settings-diagnostics-frozen = Zacięty
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Utrata { $value }
settings-diagnostics-tracker-drops = { $count } rozłączeń
settings-diagnostics-events-title = Zdarzenia połączenia w sesji
settings-diagnostics-events-count = Wyświetlanie { $count } ostatnich zdarzeń
settings-diagnostics-events-empty = W tej sesji nie zarejestrowano rozłączeń, przekroczeń czasu ani zacięć.
settings-diagnostics-clear_events = Wyczyść zdarzenia
settings-diagnostics-reason-disconnected = Rozłączono
settings-diagnostics-reason-timed_out = Przekroczono czas
settings-diagnostics-reason-error = Błąd
settings-diagnostics-reason-occluded = Zasłonięty
settings-diagnostics-reason-frozen = Obrót zacięty
settings-diagnostics-reason-reconnected = Połączono ponownie
settings-about-licenses-title = Licencje open source
settings-about-licenses-description = Zobacz warunki licencji tego projektu, informacje o nadrzędnym SlimeVR-Server, dołączonych czcionkach i OpenVR SDK.
settings-about-licenses-show = Pokaż licencje
settings-about-licenses-group-project = Ten projekt
settings-about-licenses-group-upstream = Projekt źródłowy i podmioty trzecie
settings-about-licenses-copy = Kopiuj
settings-about-licenses-copied = Skopiowano
settings-about-licenses-close = Zamknij
settings-interface-appearance-fallback_font = Własne czcionki zapasowe
settings-interface-appearance-fallback_font-description = Oddzielone przecinkami nazwy czcionek używane dla brakujących znaków po głównej czcionce interfejsu. Pozostaw puste dla ustawień domyślnych.
settings-interface-appearance-fallback_font-placeholder = np. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Nie wykryto reguł udev USB / HID dla Linuxa
linux_udev-banner-description = Odbiorniki SlimeNRF i trackery USB mogą nie działać bez uprawnień udev w /etc/udev/rules.d.
linux_udev-banner-show_steps = Polecenie instalacji
linux_udev-banner-hide_steps = Ukryj polecenie
linux_udev-banner-dismiss = Odrzuć
settings-section-prev = Poprzednia sekcja ustawień
settings-section-next = Następna sekcja ustawień
settings-pull_next-hint = Pociągnij w górę, aby przejść do: { $section }
settings-pull_next-release = Puść, aby przejść do: { $section }
settings-pull_prev-hint = Pociągnij w dół, aby przełączyć na { $section }
settings-scroll_prev-hint = Przewijaj dalej w górę, aby przełączyć na { $section }
settings-scroll_next-hint = Przewijaj dalej w dół, aby przełączyć na { $section }
android-notification-connected = Połączone trackery: { $count }
android-notification-idle = Brak połączonych trackerów · działa w tle
android-notification-exit = Zakończ
android-notification-permission-title = Uprawnienie do powiadomień w tle
android-notification-permission-desc = Zezwól na powiadomienia, aby Android wyświetlał liczbę połączonych trackerów i przycisk Zakończ podczas działania { -app-name } w tle.
android-notification-permission-status-granted = Zezwolono
android-notification-permission-status-default = Brak zgody
android-notification-permission-status-denied = Zablokowano
android-notification-permission-request = Zezwól na powiadomienia
android-notification-permission-open_settings = Otwórz ustawienia aplikacji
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
settings-continuous_calibration-bypass-label = Pomiń korekcje
settings-continuous_calibration-bypass-description = Tymczasowo pomija wyuczone korekcje bez usuwania ani zmieniania zapisanych wartości kalibracji, aby można było porównać nieskorygowaną pozę.
settings-continuous_calibration-status-badge-bypassed = Pomijane
settings-continuous_calibration-status-text-bypassed = Korekcje są tymczasowo pomijane; zapisane wartości kalibracji pozostają bez zmian.
settings-continuous_calibration-tracker-bypassed = Pomijane
tracker-continuous_calibration-bypassed = Ciągła kalibracja: korekcje pomijane
home-continuous_calibration_bypassed_banner = Korekcje ciągłej kalibracji są pomijane. Kliknij, aby otworzyć ustawienia.
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Przesunięcia w grach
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
game-offsets-description = Po włączeniu zmiany są od razu widoczne w grze. Anuluj lub opuść tę stronę, aby przywrócić zapisane wartości.
game-offsets-enabled = Używaj przesunięć w grze
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Edytuj przesunięcia w grach
game-offsets-hip = Biodra
game-offsets-chest = Klatka piersiowa
game-offsets-knee = Kolana
game-offsets-elbow = Łokcie
game-offsets-foot = Stopy
game-offsets-link = Połącz obie strony
game-offsets-up = Góra / dół
game-offsets-forward = Przód / tył
game-offsets-knee-hint = Dodatnia wartość na osi góra / dół przesuwa punkt w stronę biodra. Obie osie obracają się wraz z udem.
game-offsets-elbow-hint = Dodatnia wartość na osi góra / dół przesuwa punkt w stronę barku. Obie osie obracają się wraz z ramieniem.
game-offsets-foot-hint = Początkiem jest koniec segmentu stopy. Dodatnie wartości przesuwają punkt w górę lub w stronę palców.
game-offsets-torso-hint = Dodatnie wartości przesuwają punkt w górę lub do przodu względem tułowia.
game-offsets-reset = Zresetuj ten punkt
game-offsets-reset-pair = Zresetuj obie strony
game-offsets-apply = Zapisz przesunięcia
game-offsets-original = Pozycja wyjściowa
game-offsets-draft = Podgląd
game-offsets-live = Na żywo
game-offsets-front = Z przodu
game-offsets-side = Z boku
game-offsets-lift = Uniesione kolano
game-offsets-example = Przykładowa poza
game-offsets-detail = Zbliżenie
game-offsets-unrouted = Ten punkt nie ma wyjścia do gry
game-offsets-invalid = Wpisz wartość od −{ $cm } do +{ $cm } cm.
game-offsets-failed = Nie udało się zastosować przesunięć. Spróbuj ponownie.
game-offsets-unavailable = Połącz się z serwerem śledzenia, aby edytować przesunięcia.
game-offsets-saved = Zapisano przesunięcia. Włącz je, aby używać ich w grze.
game-offsets-recalibrate = Pozycja się zmieniła. Ponownie skalibruj śledzenie całego ciała w grze.
game-offsets-dirty = Niezapisane zmiany
game-offsets-pick = Wybierz punkt na szkielecie lub użyj przycisków powyżej.
game-offsets-proportions-enabled = Proporcje w grze
game-offsets-points-enabled = Przesunięcia punktów mocowania
game-offsets-chain = Szkielet w grze
game-offsets-arm = Proporcje rąk
game-offsets-arm-length = Całkowita długość ręki
game-offsets-elbow-shift = Położenie łokcia
game-offsets-arm-hint = Do trybu Height w VRChat. Dodatnie wartości skracają ramię i o tyle samo wydłużają przedramię. Nadgarstek pozostaje na miejscu.
game-offsets-arm-saved = Zapisano: { $percent }%
game-offsets-arm-reset = Przywróć proporcje rąk
game-offsets-leg = Proporcje nóg
game-offsets-knee-shift = Wysokość kolana
game-offsets-hip-anchor = Punkt odniesienia bioder
game-offsets-hip-anchor-desc = 0% Środek między stawami biodrowymi, 50% Miednica, 100% Lędźwie. Powyżej 50% tracker częściowo odwzorowuje obrót lędźwi.
game-offsets-hip-anchor-legs = Środek między stawami biodrowymi
game-offsets-hip-anchor-pelvis = Miednica
game-offsets-hip-anchor-waist = Lędźwie
game-offsets-hip-anchor-custom = Własny
game-offsets-hip-position = Pozycja odniesienia bioder
game-offsets-chest-anchor = Punkt odniesienia klatki piersiowej
game-offsets-chest-anchor-desc = Wybierz położenie trackera klatki piersiowej. Potem możesz osobno dostosować obrót.
game-offsets-chest-anchor-upper = Górna część
game-offsets-chest-anchor-center = Środek klatki
game-offsets-chest-anchor-lower = Dolna część
game-offsets-chest-rotation = Udział obrotu dolnej części klatki
game-offsets-chest-rotation-desc = Przy 0% tracker odwzorowuje obrót górnej części klatki piersiowej, a przy 100% dolnej.
game-offsets-ankle-mode = Tryb przesunięcia kostki
game-offsets-ankle-mode-desc = Domyślnie kierunek przesunięcia zależy od ustawienia podudzia. Przy przesuwaniu samego trackera zależy od ustawienia stopy. Pozycja kolana i długość nogi się nie zmieniają.
game-offsets-ankle-mode-skeleton = Dostosuj szkielet w grze
game-offsets-ankle-mode-tracker = Przesuń tylko tracker stopy
game-offsets-ankle-height = Wysokość kostki
game-offsets-ankle-shift = Kostka przód / tył
game-offsets-leg-length = Całkowita długość nogi
game-offsets-leg-hint = Tułów kompensuje długość nóg, dzięki czemu wysokość oczu w pozycji stojącej pozostaje bez zmian. Obniżenie wysokości kolana (−) pasuje do awatarów z dłuższymi udami i krótszymi podudziami (podniesienie + odwrotnie): przy opartej stopie przesuwa kolano, a przy zgięciu lub uniesieniu nogi przesuwa kolano oraz wolną stopę. Wartości dodatnie przesuwają kostkę w górę lub do przodu.
game-offsets-torso = Proporcje tułowia
game-offsets-torso-length = Długość tułowia
game-offsets-chest-shift = Długość klatki piersiowej
game-offsets-shoulder-width = Szerokość ramion
game-offsets-hip-width = Szerokość bioder
game-offsets-chest-shift-hint = Długość tułowia skaluje górną część ciała niezależnie od długości nóg, przesuwając razem biodro, kolana i kostki bez wymuszania ugięcia kolan. Dodatnie wartości długości klatki piersiowej wydłużają klatkę piersiową i o tyle samo skracają talię.
game-offsets-torso-reset = Przywróć proporcje tułowia
game-offsets-general = Proporcje ogólne
game-offsets-avatar = Proporcje tego awatara
game-offsets-avatar-save = Zapisz dla tego awatara
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Nie rozpoznano awatara. Obowiązują proporcje ogólne.
game-offsets-clear-avatar = Wyczyść wynik rozpoznawania
game-offsets-clear-hint = Zapisane profile pozostaną dostępne, a aplikacja nadal będzie wykrywać zmiany awatara.
game-offsets-discarded = Zmieniono awatara lub profil. Niezapisane zmiany zostały odrzucone.
game-offsets-edit-general = Edytuj proporcje ogólne
game-offsets-override-kept = Po zapisaniu zmian ten awatar nadal będzie korzystać z własnych proporcji.
game-offsets-profiles = Zapisane profile awatarów
game-offsets-empty-profiles = Brak zapisanych profili awatarów.
game-offsets-copy = Skopiuj proporcje do wersji roboczej
game-offsets-save-all = Zapisz zmiany dla tego awatara i zmiany wspólne
game-offsets-shared-dirty = Niezapisane zmiany dla wszystkich awatarów
game-offsets-modes = Ostatnio zapisane w VRChat
game-offsets-reread = Odczytaj ponownie
game-offsets-modes-hint = Tryb Height skaluje awatara na podstawie Twojego wzrostu. Tylko tryb Lock Both uwzględnia zarówno obrót, jak i położenie klatki piersiowej.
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
game-offsets-shared = Przełączniki warstw i położenie trackerów stóp są wspólne dla wszystkich awatarów. Domyślnie dotyczy to też przesunięć punktów mocowania.
game-offsets-avatar-points = Osobne punkty mocowania dla tego awatara
game-offsets-avatar-points-desc = Zapisz przesunięcia tylko dla tego awatara. Wyłącz tę opcję, aby przywrócić wspólne przesunięcia.
game-offsets-leg-reset = Przywróć proporcje nóg
game-offsets-leg-adjusted = { $side } staw kolanowy został skorygowany
game-offsets-leg-fallback = { $side } staw kolanowy: nie można ustalić położenia kolana. Zachowano pierwotne położenie stawu.
game-offsets-bend = Zgięte ręce
game-offsets-reach = Wyciągnięte ręce
game-offsets-arm-missing = { $side } nadgarstek nie jest śledzony. Zachowano pierwotne położenie łokcia.
game-offsets-arm-ambiguous = { $side } łokieć ma niejednoznaczny kierunek zgięcia. Zachowano pierwotne położenie łokcia.
game-offsets-arm-gap = { $side } nadgarstek jest o { $cm } cm poza zasięgiem ręki w grze. Ustawiono łokieć w skrajnym położeniu.
game-offsets-arm-adjusted = { $side } łokieć został skorygowany
body-check-title = Sprawdź szkielet w VR
body-check-stop = Zakończ sprawdzanie w VR
body-check-joint = Pomiary stawów
body-check-mount = Położenie trackera
body-check-controller = Kontroler do pomiaru
body-check-knee = { $side } staw kolanowy
body-check-ankle = { $side } staw skokowy
body-check-elbow = { $side } łokieć
body-check-wrist = { $side } nadgarstek
body-check-hip = { $side } staw biodrowy
body-check-tip = Punkt styku (cm)
body-check-axes = Od początku układu współrzędnych kontrolera: +X w prawo, +Y w górę, +Z do tyłu. Ustaw białą kropkę w punkcie styku.
body-check-how = Zamknij panel. Umieść białą kropkę na stawie lub trackerze i naciśnij spust tego kontrolera. Otwórz panel ponownie, aby zobaczyć wynik pomiaru.
body-check-colors = Turkusowe linie pokazują szkielet. Bursztynowe kropki wskazują szacowane położenia trackerów, a zielone pokazują zmierzone położenia.
body-check-live = Na żywo
body-check-mark = Ostatni pomiar
body-check-values = Sonda { $probe } cm · Cel { $target } cm · Różnica { $delta } cm
body-check-save = Zapisz położenie trackera
body-check-clear = Użyj szacowanego położenia
body-check-saved = W użyciu jest zmierzone położenie
body-check-unavailable = Użyj pakietu dla systemu Windows lub Linux z włączonym sterownikiem SteamVR.
body-check-waiting = Oczekiwanie na nakładkę SteamVR. Uruchom SteamVR i połącz się ze sterownikiem.
body-check-head = Oczekiwanie na śledzenie gogli. Wznów śledzenie i sprawdź sterownik SteamVR.
body-check-hand = Przesuń wybrany kontroler w pole widzenia.
body-check-tracker = Podłącz tracker, przypisz go do tej części ciała i dokończ reset.
body-check-busy = Dokończ kalibrację, aby wznowić sprawdzanie w VR.
body-check-error = Pomiar się nie powiódł. Sprawdź wybrany tracker i spróbuj ponownie.
body-check-physical = Szkielet fizyczny (turkusowy)
body-check-game = Szkielet w grze (różowe linie przerywane)
body-check-bindings = Punkty mocowania (żółte kwadraty)
body-check-length-help = Użyj tego samego kontrolera i punktu styku. Zaznacz oba końce mierzonego odcinka kończyny po tej samej stronie ciała. Aby zmierzyć szerokość, zaznacz oba barki lub oba stawy biodrowe. Aby zmierzyć długość tułowia, zaznacz szczyt górnej części klatki piersiowej i dolną krawędź miednicy (Biodra).
body-check-repeat-help = Zmierz każdy punkt co najmniej 3 razy, aby sprawdzić zgodność wyników. Dla każdego punktu liczy się 5 ostatnich pomiarów. Pomiary zawsze opierają się na szkielecie fizycznym.
body-check-single = Pojedynczy pomiar
body-check-repeat = Powtórzone
body-check-stable = Stabilne
body-check-unstable = Niespójne
body-check-stats = Najmniej pomiarów na punkt: { $count } · Największy rozstęp: { $spread }
body-check-difference = Różnica między stronami: { $delta }
body-check-preview = Podgląd proporcji w VR
body-check-preview-help = Proponowany szkielet w kolorze różowym nakłada się na obecny turkusowy szkielet. Wyłącz podgląd, aby przywrócić ustawienia szkieletu w grze i punktów mocowania.
body-check-marked = Zaznaczono: { $joints }
body-check-remeasure = Sprawdź oznaczenia obu stawów i powtórz pomiar.
body-check-reset = Usuń oznaczenia
body-check-confirm = Zastosuj proponowane zmiany. Długości kończyn dotyczą obu stron ciała.
body-check-apply = Zastosuj proporcje
body-check-applied = Zaktualizowano proporcje ciała.
body-check-active = Sprawdzanie w VR aktywne
body-check-panel-tab = Sprawdzanie VR
body-check-preview-tab = Podgląd 3D
body-check-open-panel = Pokaż panel
body-check-hide-panel = Ukryj panel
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
settings-about-build_number = Kompilacja
settings-about-updates-title = Aktualizacje aplikacji
settings-about-updates-description = Sprawdzaj dostępność nowych wydań { -app-name } bez przerywania śledzenia.
settings-about-source = Kod źródłowy { -app-name }
settings-about-releases = Wydania aplikacji
settings-about-firmware = Firmware SlimeNRF
settings-about-tracker_source = Kod źródłowy trackera
settings-about-receiver_source = Kod źródłowy odbiornika
settings-about-firmware_releases = Wydania firmware’u
settings-about-link_failed = Nie można otworzyć linku. Skopiuj adres.
settings-about-updates-running = Uruchomiona wersja: { $version }
settings-about-updates-channel = Subskrybowany kanał
settings-about-updates-channel-stable = Stabilny
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Przejdź na { $version }
settings-about-updates-keep = Zachowaj obecną wersję
settings-about-updates-switch_install = Zmień i uruchom ponownie
settings-about-updates-switch_hint = W obu przypadkach subskrypcja kanału { $channel } pozostanie aktywna.
settings-about-updates-switch_backup = Starsze wersje mogą nie odczytać ustawień. Przed zmianą { -app-name } zapisze kopię ustawień i profili w folderze channel-backups/.
settings-about-updates-channel-deferred = Zmiana kanału zostanie zastosowana po zakończeniu bieżącej aktualizacji.
settings-about-updates-auto_check = Sprawdzaj aktualizacje przy uruchamianiu
settings-about-updates-auto_check-description = Sprawdzaj aktualizacje przy uruchomieniu i powiadamiaj o nowej wersji.
settings-about-updates-distribution = Typ instalacji
settings-about-updates-distribution-windows_installed = Instalator Windows
settings-about-updates-distribution-standalone = Archiwum przenośne
settings-about-updates-distribution-standalone_mixed = Folder przenośny z plikami użytkownika
settings-about-updates-distribution-standalone_readonly = Lokalizacja przenośna bez prawa zapisu
settings-about-updates-distribution-managed = Menedżer pakietów ({ $format })
settings-about-updates-managed-system = System
settings-about-updates-distribution-mobile = Pakiet aplikacji mobilnej
settings-about-updates-distribution-development = Kompilacja deweloperska
settings-about-updates-distribution-unknown = Instalacja ręczna
settings-about-updates-check = Sprawdź aktualizacje
settings-about-updates-checking = Sprawdzanie aktualizacji…
settings-about-updates-status-unavailable = Automatyczne sprawdzanie aktualizacji nie jest włączone w tej kompilacji.
settings-about-updates-status-up_to_date = Korzystasz z najnowszej wersji w kanale { $channel }.
settings-about-updates-status-no_platform = Wersja { $version } jest dostępna w kanale { $channel }, ale nie ma jeszcze pakietu dla tej platformy.
settings-about-updates-status-available = Wersja { $version } jest dostępna w kanale { $channel }.
settings-about-updates-status-downloading = Pobieranie { $version }…
settings-about-updates-status-ready = Wersja { $version } została zweryfikowana i jest gotowa do instalacji.
settings-about-updates-status-installing = Przygotowywanie instalacji { $version } i ponownego uruchomienia…
settings-about-updates-status-failed = Aktualizacja nie powiodła się: { $reason }
settings-about-updates-notes_title = Informacje o wydaniu
settings-about-updates-notes_empty = To wydanie nie zawiera informacji o zmianach.
settings-about-updates-download = Pobierz aktualizację
settings-about-updates-cancel = Anuluj pobieranie
settings-about-updates-retry = Powtórz
settings-about-updates-install_restart = Zaktualizuj i uruchom ponownie
settings-about-updates-status-unpublished = Subskrybujesz kanał { $channel }. Nie ma na nim jeszcze żadnych wydań.
settings-about-updates-status-older = Używasz wersji { $current }. Na kanale { $channel } dostępna jest wersja { $version }. Najpierw zrób kopię zapasową ustawień. Starsze wersje mogą ich nie odczytać.
settings-about-updates-open_download = Otwórz stronę wydania
settings-about-updates-wait = Poczekaj na następną aktualizację
settings-about-updates-switch_download = Pobierz, aby zmienić wersję
settings-about-updates-android_older = Android może zablokować instalację. Nie odinstalowuj aplikacji. Poczekaj na zgodną wersję.
settings-about-updates-portable_older = Rozpakuj archiwum do nowego folderu.
settings-about-updates-manual_mixed = Ten folder zawiera dodatkowe pliki ({ $files }) spoza oryginalnego archiwum. Pobierz i rozpakuj { $version } do nowego folderu, aby nie nadpisać swoich plików.
settings-about-updates-manual_readonly = Aplikacja nie może się zaktualizować w tej lokalizacji. Pobierz i rozpakuj { $version } do lokalizacji z prawem zapisu lub zaktualizuj z uprawnieniami administratora.
settings-about-updates-manual_managed = Zaktualizuj przez { $format }.
settings-about-updates-manual_unknown = Automatyczne zastępowanie jest wyłączone dla nierozpoznanej struktury folderu. Pobierz { $version } i rozpakuj do osobnego folderu.
settings-about-updates-blocked = Zakończ trwające zadania przed ponownym uruchomieniem w celu aktualizacji: { $reason }
settings-about-updates-blocker-bvh = Trwa nagrywanie BVH
settings-about-updates-blocker-motion = Trwa nagrywanie ruchu
settings-about-updates-blocker-calibration = Trwa kalibracja
settings-about-updates-blocker-firmware = Trwa aktualizacja oprogramowania
settings-about-updates-blocker-steamvr = Aktywna sesja SteamVR
settings-about-updates-confirm_trackers-title = Uruchomić ponownie, aby zainstalować { $version }?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] Obecnie połączony jest 1 tracker. Aktualizacja wstrzyma śledzenie i ponownie uruchomi { -app-name }.
    [few] Obecnie połączone są { $count } trackery. Aktualizacja wstrzyma śledzenie i ponownie uruchomi { -app-name }.
    [many] Obecnie połączonych jest { $count } trackerów. Aktualizacja wstrzyma śledzenie i ponownie uruchomi { -app-name }.
    *[other] Obecnie połączonych jest { $count } trackerów. Aktualizacja wstrzyma śledzenie i ponownie uruchomi { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = Zaktualizuj i uruchom ponownie
settings-about-updates-confirm_trackers-cancel = Kontynuuj śledzenie
settings-about-updates-previous_error-title = Poprzednia aktualizacja nie została ukończona
settings-about-updates-previous_error-dismiss = Odrzuć
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = Pobrano { $received }
settings-about-updates-package_status = Powłoka { $shellVersion } (kompilacja { $shellBuild }) · Pakiet { $packageVersion } (kompilacja { $packageBuild })
settings-about-updates-fast_ota_badge = Szybka aktualizacja
settings-about-updates-fast_ota_notice = Lekka aktualizacja pakietu. Zostanie zastosowana po szybkim ponownym uruchomieniu bez uruchamiania instalatora.
settings-about-updates-package_next_launch = Gotowe — zostanie zastosowane przy następnym uruchomieniu.
settings-about-updates-package_ready_notice = Ta aktualizacja została pobrana i zostanie automatycznie zastosowana przy następnym uruchomieniu.
settings-about-updates-staged_package_notice = Pakiet { $version } z kanału { $channel } został już pobrany i aktywuje się przy następnym uruchomieniu.
settings-about-updates-extensions_staged =
    { $count ->
    [one] 1 aktualizacja rozszerzenia jest przygotowana i zostanie zastosowana przy następnym uruchomieniu.
    [few] { $count } aktualizacje rozszerzeń są przygotowane i zostaną zastosowane przy następnym uruchomieniu.
    [many] { $count } aktualizacji rozszerzeń jest przygotowanych i zostanie zastosowanych przy następnym uruchomieniu.
    *[other] { $count } aktualizacji rozszerzeń jest przygotowanych i zostanie zastosowanych przy następnym uruchomieniu.
    }
app_update-title = Aktualizacja oprogramowania
app_update-ready-title = Aktualizacja gotowa
app_update-target_version = Wersja docelowa { $version }
app_update-download_size = Rozmiar pobierania { $size }
app_update-later = Później
app_update-downloading-heading = Pobieranie aktualizacji…
app_update-downloading-continue_running = { -app-name } działa dalej podczas pobierania i weryfikacji.
app_update-download_background = Pobieraj w tle
app_update-ready-question = Uruchomić ponownie teraz, aby zainstalować nową wersję?
app_update-ready-later_hint = Pobrana aktualizacja zostanie zachowana i będzie gotowa do instalacji w każdej chwili.
app_update-ready-not_now = Nie teraz
app_update-restart_later = Uruchom ponownie później
app_update-ready-restart_now = Uruchom ponownie i zainstaluj
app_update-steamvr_deferred_notice = SteamVR jest uruchomiony. { -app-name } zaktualizuje się i uruchomi ponownie teraz; jeśli sterownik OpenVR uległ zmianie, jego aktualizacja dokończy się po zamknięciu SteamVR.
topbar-update-available = Aktualizuj { $version }
topbar-announcements = Ogłoszenia
topbar-announcements-unread = Ogłoszenia ({ $count } nieprzeczytane)
announcements-title = Ogłoszenia
announcements-unread_badge = { $count } nieprzeczytane
announcements-mark_all_read = Oznacz wszystko jako przeczytane
announcements-refresh = Odśwież
announcements-close = Zamknij
announcements-unread_section = Nieprzeczytane ({ $count })
announcements-read_section = Przeczytane ({ $count })
announcements-collapse = Zwiń
announcements-expand = Rozwiń
announcements-mark_read = Oznacz jako przeczytane
announcements-read_badge = Przeczytano
announcements-new_badge = Nowe
announcements-back = Wstecz
announcements-empty = Brak ogłoszeń.
announcements-loading = Wczytywanie ogłoszeń…
announcements-error = Nie udało się odświeżyć ogłoszeń: { $error }
announcements-retry = Ponów
announcements-category-event = Wydarzenie
announcements-category-notice = Komunikat
announcements-category-update = Aktualizacja
announcements-category-maintenance = Konserwacja
announcements-action_error = Nie udało się zapisać stanu przeczytania: { $error }
settings-sidebar-plugins = Wtyczki
settings-plugins-panels_description = Panele ustawień udostępniane przez aktywne wtyczki.
settings-plugins-panel_error = Nie udało się wyświetlić panelu wtyczki: { $error }
settings-plugins-panel_retry = Ponów
settings-plugins-page_unavailable = Ta strona wtyczki jest niedostępna.
settings-plugins-page_back = Wróć na stronę główną
settings-plugins-enabled = Włączona
settings-plugins-runtime-title = Załadowane rozszerzenia NSH
settings-plugins-runtime-empty = W tej sesji nie załadowano żadnych rozszerzeń NSH.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Odśwież
settings-plugins-state-running = Działa
settings-plugins-state-trial = Próbna
settings-plugins-state-incompatible = Niekompatybilna
settings-plugins-state-failed = Niepowodzenie
settings-plugins-state-unknown = Nieznana
settings-plugins-state-disabled = Wyłączone
settings-plugins-state-paused = Wstrzymano
settings-plugins-requires-extension = Wstrzymano — wymaga włączenia { $id }.
settings-plugins-state-pending = Włączy się przy następnym uruchomieniu
settings-plugins-runtime-restart_hint = Instalacja, aktualizacja, włączenie, wyłączenie lub odinstalowanie rozszerzenia zacznie działać po ponownym uruchomieniu { -app-name }.
settings-plugins-runtime-restart = Uruchom ponownie
settings-plugins-uninstall = Odinstaluj
settings-plugins-uninstall-cancel = Anuluj
settings-plugins-uninstall-confirm = Odinstalować { $id }? Jego pliki zostaną usunięte z tego urządzenia.
settings-plugins-install-title = Zainstaluj rozszerzenie
settings-plugins-install-description = Upuść tutaj podpisany pakiet rozszerzenia lub wybierz plik. Rozszerzenie może wszystko, co może { -app-name }, więc instaluj tylko pakiety podpisane przez kogoś, komu ufasz. Aktywuje się natychmiast po potwierdzeniu.
settings-plugins-install-drop_hint = Upuść tutaj pakiet rozszerzenia (.nshpkg)
settings-plugins-install-choose = Wybierz pakiet…
settings-plugins-install-filter = Pakiet rozszerzenia NSH (.nshpkg)
settings-plugins-install-confirm = Zainstalować { $name }?
settings-plugins-install-confirm_detail = { $id }, wersja { $version } (kompilacja { $build }). Podpisany pod rootem { $signer }. Aktywuje się natychmiast po potwierdzeniu.
settings-plugins-install = Zainstaluj
settings-plugins-runtime-dev_restart_hint = Uruchom ponownie { -app-name } ręcznie, aby zastosować zmiany rozszerzeń.
settings-plugins-restart-blocked_update = Zaczekaj na zakończenie aktualizacji aplikacji przed ponownym uruchomieniem.
settings-plugins-state-uninstalling = Usunięcie po restarcie
settings-plugins-state-disabling = Wyłączenie po restarcie
settings-plugins-state-updating = Aktualizacja po restarcie
settings-plugins-install-too_large = Wybrany plik przekracza limit rozmiaru pakietu ({ $maxMb } MiB).

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Zarządzanie urządzeniami jest obecnie w fazie beta, a sterowanie odbiornikiem, kalibracja czujników i aktualizacje oprogramowania są wciąż dopracowywane. Sprawdź stan urządzenia przed wgrywaniem, resetowaniem lub rozparowaniem.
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
devices-tracker-write-only-settings = Zaawansowane polecenia trackera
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
devices-cal-accel-guide = Przytrzymaj tracker nieruchomo w 18 różnych położeniach w dowolnej kolejności. Użyj na przykład 6 ścian i 12 krawędzi. Przed zmianą położenia poczekaj na jego zapisanie.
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
devices-fw-reconcile-offline = Odbiornik nadal się restartuje lub jest odłączony. Poczekaj chwilę i sprawdź ponownie.
devices-fw-reconcile-same-build = Odbiornik jest online z wersją { $version }, zgodną z poprzednią kompilacją. Jeśli zainstalowano ponownie to samo oprogramowanie, aktualizacja jest już zakończona.
devices-fw-reconcile-same-build-generic = Odbiornik jest online z tą samą kompilacją oprogramowania co wcześniej. Jeśli zainstalowano ponownie to samo oprogramowanie, aktualizacja jest już zakończona.
devices-fw-reconcile-unconfirmed = Nadal nie udało się potwierdzić aktywacji. Sprawdź poniżej wersję oprogramowania odbiornika lub spróbuj ponownie.
devices-fw-reconcile-dismiss = Oznacz jako sprawdzone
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
devices-fw-usb-guide = Podłącz urządzenie przez USB. W przypadku UF2 włącz tryb aktualizacji oprogramowania układowego (DFU) i poczekaj, aż pojawi się dysk.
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
devices-fw-usb-opendfu = W przypadku OpenDFU przełącz odbiornik w tryb DFU. Wybierz plik .hex odpowiedni dla płytki oraz właściwy port USB.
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
devices-cal-3d-mag-legend = Zielony: zebrano · Cyjan: bieżący kierunek i ślad · Szary: pozostało
devices-cal-3d-gyro-legend = X: czerwony · Y: zielony · Z: niebieski. Gdy zaczniesz obracać tracker, oś 3D ustawi się zgodnie z kierunkiem obrotu.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = Online: { $online } · Wybrano: { $selected }
devices-fw-select-all = Wybierz wszystkie trackery online
devices-fw-clear-selection = Wyczyść zaznaczenie
devices-fw-reading = Odczytywanie informacji o oprogramowaniu układowym…
devices-fw-unavailable = Informacje o oprogramowaniu układowym są niedostępne
devices-fw-offline = Uśpiony / offline
devices-fw-matched-label = Dopasowano
devices-fw-sleeping =
    { $count ->
    [one] Jeden tracker jest uśpiony. Wybudź go, aby aplikacja automatycznie wykryła go do aktualizacji bezprzewodowej.
    *[other] Liczba uśpionych trackerów: { $count }. Wybudź je, aby aplikacja automatycznie wykryła je do aktualizacji bezprzewodowej.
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
devices-fw-usb-empty = Podłącz urządzenie USB w trybie UF2 lub OpenDFU.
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
devices-tab-active = { $label } · W toku
devices-dismiss = Zamknij
devices-row-more = Więcej działań dla urządzenia { $name }
devices-pair-slots = Zajęte miejsca na sparowane urządzenia: { $used } / { $max }
devices-channel-invalid-range = Wpisz liczbę całkowitą od { $min } do { $max }.
devices-channel-invalid-excluded = Odbiornik wykluczył kanał { $channel }.
devices-channel-filled = Wpisano numer kanału { $channel }. Aby się na niego przełączyć, zatwierdź zmianę kanału.
devices-channel-clear-warning = Usuniesz ustawienie stałego kanału i przywrócisz automatyczny lub domyślny wybór kanału. Trackery mogą na chwilę stracić połączenie i połączyć się ponownie.
devices-fw-select-first = Aby pobrać i dopasować oprogramowanie układowe, wybierz co najmniej jedno urządzenie z listy po lewej stronie.
devices-fw-clear-finished = Usuń zakończone
devices-fw-active-title = Trwające aktualizacje oprogramowania układowego
devices-fw-group-trackers =
    { $count ->
    [one] { $count } tracker
    [few] { $count } trackery
    [many] { $count } trackerów
    *[other] { $count } trackera
    }
devices-cal-batch-select-all = Zaznacz wszystko
devices-cal-batch-clear = Odznacz wszystko
devices-cal-batch-progress = Urządzenie { $current } z { $total }
devices-cal-manual-section = Ręczne korekty czułości
devices-cal-mag-disabled-hint = Magnetometr jest wyłączony. Włącz go przed kalibracją.
devices-cal-3d-idle = Nie rozpoczęto · Uruchom kalibrację, aby rejestrować postęp
devices-cal-3d-recording = Rejestrowanie postępu
devices-cal-3d-done = Osiągnięto wymagane pokrycie
devices-cal-phase-identify = Identyfikowanie trackera…
devices-cal-phase-wait-still = Trzymaj tracker nieruchomo…
devices-cal-phase-retrim = Ponowne dostrajanie czujnika…
devices-cal-phase-collect = Zbieranie próbek do kalibracji…
devices-cal-phase-wait-pose = Ustaw tracker w pozycji { $pose } z 18 i trzymaj go nieruchomo
devices-cal-phase-capture-pose = Rejestrowanie pozycji { $pose } z 18…
devices-cal-phase-pose-done = Zarejestrowane pozycje: { $count } z 18
devices-cal-phase-retry = Ponawianie kroku kalibracji…
devices-cal-phase-wait-rotation = Zacznij obracać tracker wokół wybranej osi
devices-cal-phase-record-rotation = Rejestrowanie obrotu…
devices-cal-phase-fit = Obliczanie parametrów kalibracji…
devices-cal-phase-freeze = Blokowanie modelu kalibracji…
devices-cal-phase-validate = Weryfikowanie wyników kalibracji…
devices-cal-phase-probation = Sprawdzanie stabilności…
devices-cal-phase-apply-pending = Stosowanie parametrów kalibracji…
devices-cal-phase-confirm = Potwierdzanie kalibracji…
devices-cal-phase-storage = Zapisywanie kalibracji w pamięci flash…
devices-cal-phase-coverage = Pomiar pokrycia pola magnetycznego…
devices-dev-hid-paused = Wstrzymano
devices-dev-hid-clear = Wyczyść listę
devices-dev-hid-reset-filters = Zresetuj filtry
devices-dev-hid-cat-pose = Pozycja
devices-dev-hid-cat-info = Informacje
devices-dev-hid-cat-status = Stan
devices-dev-hid-cat-registration = Rejestracja
devices-dev-hid-cat-command = Polecenie
devices-dev-hid-cat-commandAck = Potwierdzenie polecenia (ACK)
devices-dev-hid-cat-trackerEvent = Zdarzenie trackera
devices-dev-hid-cat-firmwareInfo = Informacje o oprogramowaniu układowym
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Konsola
devices-dev-hid-cat-other = Inne
devices-dev-raw-recording = Przechwytywanie danych
devices-dev-raw-copy-path = Kopiuj ścieżkę
devices-dev-raw-slot-paired = Miejsce nr { $slot } · { $name }
devices-dev-vqf-unsaved = Niezastosowane zmiany
devices-dev-vqf-discard = Odrzuć zmiany
devices-dev-vqf-yaml-dirty-hint = Przed importem lub eksportem pliku YAML zastosuj lub odrzuć oczekujące zmiany.
devices-dev-vqf-legend-lines = Linie:
devices-dev-vqf-legend-bands = Zacieniowane obszary:
devices-pair-full = Wszystkie { $max } gniazda są zajęte. Rozparuj tracker, aby zwolnić gniazdo.
devices-pair-identify-hint = Zatrzymaj parowanie, aby zidentyfikować nowe trackery.
devices-channel-use-current = Pokaż zgłoszony kanał
devices-cal-retry = Ponów
devices-cal-mag-unconfirmed = Tracker nie potwierdził zmiany magnetometru. Sprawdź przełącznik i spróbuj ponownie.
devices-fw-receiver-selected = Wybrano odbiornik
devices-dev-raw-slot-offline = Gniazdo #{ $slot } · { $name } (offline)
devices-dev-raw-disconnected = { $serial } rozłączony
devices-dev-raw-manual-slot = Ręczne gniazdo
devices-dev-vqf-replace = Wczytanie innego nagrania odrzuci niezastosowane ustawienia VQF.
devices-dev-vqf-discard-load = Odrzuć i wczytaj
devices-fw-cancel-batch = Anuluj partię
devices-pair-target-reached = Osiągnięto cel. Wybierz „Zatrzymaj parowanie”, aby zakończyć.
devices-wifi-forget-warning = Zapomnienie tego urządzenia Wi-Fi usuwa wszystkie jego czujniki oraz zapisane przypisania do ciała, orientacje mocowania i nazwy.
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

settings-plugins-device_action-unknown_actor = Rozszerzenie
settings-plugins-device_action-confirm_title = Zezwolić na „{ $action }”?
settings-plugins-device_action-confirm_description = { $actor } chce wykonać „{ $action }” na { $target }.
settings-plugins-device_action-confirm_allow = Zezwól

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
