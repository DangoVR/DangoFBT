# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Connessione al server in corso
websocket-connection_lost = Connessione con il server persa. Tentativo di riconnessione in corso...
websocket-connection_lost-desc = Sembra che il server { -app-name } si sia crashato. Controlla i log e riavvia il programma
startup-port-in-use = Porta dei tracker in uso
startup-port-busy = Chiudi l’app che usa questa porta e riprova.
startup-slimevr-running = SlimeVR Server sta usando questa porta. Se lo chiudi, il tracciamento in SlimeVR si interromperà.
startup-close-slimevr = Chiudi SlimeVR Server e riprova
startup-closing-slimevr = Chiusura di SlimeVR Server…
startup-close-slimevr-failed = Impossibile chiudere SlimeVR Server. Chiudilo manualmente e riprova.
websocket-timedout = Impossibile connettersi al server
websocket-timedout-desc = Sembra che il server { -app-name } si sia crashato o bloccato. Controlla i log e riavvia il programma
websocket-report-question = Aiutaci a risolvere il problema inviando una segnalazione di errore.
websocket-report-send = Invia segnalazione
websocket-report-sent = Segnalazione inviata. Grazie!
websocket-error-close = Chiudi { -app-name }
websocket-error-logs = Apri la cartella dei log

## Update notification
version_update-title = Nuova versione disponibile: { $version }
version_update-description = Cliccando su "{ version_update-update }" si scaricherà il programma di installazione di { -app-name }.
version_update-update = Aggiorna
version_update-close = Chiudi

## Tips
tips-find_tracker = Non sei sicurə quale tracker è quale? Agitalo e l'oggetto corrispondente sarà evidenziato.
tips-do_not_move_heels = Assicurati di non muovere i tuoi talloni durante la registrazione!
tips-file_select = Trascina qui i file da usare, o <u>sfoglia</u>.
tips-failed_webgl = Inizializzazione WebGL fallita.

## Units
unit-meter = Metro
unit-foot = Piede
unit-inch = Pollice
unit-cm = cm

## Dropdown
dropdown_select-all = Seleziona tutto
dropdown_unselect-all = Deseleziona tutto

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Mostra password
input-password-hide = Nascondi password

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Rimuovi file
file_input-clear_folder = Rimuovi cartella

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Apri documentazione
titlebar-search = Cerca
titlebar-settings = Apri impostazioni
titlebar-update = Scarica aggiornamento
titlebar-minimize = Riduci a icona
titlebar-maximize = Ingrandisci
titlebar-close = Chiudi
titlebar-profiles = Profili
titlebar-profiles-tooltip = Cambia profilo delle impostazioni e profilo utente
titlebar-profiles-settings = Impostazioni
titlebar-profiles-user = Utente
titlebar-profiles-manage = Gestisci profili

## Body parts
body_part-NONE = Non assegnato
body_part-HEAD = Testa
body_part-NECK = Collo
body_part-RIGHT_SHOULDER = Spalla destra
body_part-RIGHT_UPPER_ARM = Parte superiore del braccio destro
body_part-RIGHT_LOWER_ARM = Avambraccio destro
body_part-RIGHT_HAND = Mano destra
body_part-RIGHT_UPPER_LEG = Coscia destra
body_part-RIGHT_LOWER_LEG = Caviglia destra
body_part-RIGHT_FOOT = Piede destro
body_part-UPPER_CHEST = Parte superiore del petto
body_part-LOWER_CHEST = Torace inferiore
body_part-UPPER_WAIST = Vita superiore
body_part-LOWER_WAIST = Vita inferiore
body_part-HIP = Bacino
body_part-LEFT_SHOULDER = Spalla sinistra
body_part-LEFT_UPPER_ARM = Parte superiore del braccio sinistro
body_part-LEFT_LOWER_ARM = Avambraccio sinistro
body_part-LEFT_HAND = Mano sinistra
body_part-LEFT_UPPER_LEG = Coscia sinistra
body_part-LEFT_LOWER_LEG = Caviglia sinistra
body_part-LEFT_FOOT = Piede sinistro
body_part-LEFT_THUMB_METACARPAL = Metacarpo del pollice sinistro
body_part-LEFT_THUMB_PROXIMAL = Falange prossimale del pollice sinistro
body_part-LEFT_THUMB_DISTAL = Falange distale del pollice sinistro
body_part-LEFT_INDEX_PROXIMAL = Falange prossimale dell'indice sinistro
body_part-LEFT_INDEX_INTERMEDIATE = Falange intermedia dell'indice sinistro
body_part-LEFT_INDEX_DISTAL = Falange distale dell'indice sinistro
body_part-LEFT_MIDDLE_PROXIMAL = Falange prossimale del medio sinistro
body_part-LEFT_MIDDLE_INTERMEDIATE = Falange intermedia del medio sinistro
body_part-LEFT_MIDDLE_DISTAL = Falange distale del medio sinistro
body_part-LEFT_RING_PROXIMAL = Falange prossimale dell'anulare sinistro
body_part-LEFT_RING_INTERMEDIATE = Falange intermedia dell'anulare sinistro
body_part-LEFT_RING_DISTAL = Falange distale dell'anulare sinistro
body_part-LEFT_LITTLE_PROXIMAL = Falange prossimale del mignolo sinistro
body_part-LEFT_LITTLE_INTERMEDIATE = Falange intermedia del mignolo sinistro
body_part-LEFT_LITTLE_DISTAL = Falange distale del mignolo sinistro
body_part-RIGHT_THUMB_METACARPAL = Metacarpo del pollice destro
body_part-RIGHT_THUMB_PROXIMAL = Falange prossimale del pollice destro
body_part-RIGHT_THUMB_DISTAL = Falange distale del pollice destro
body_part-RIGHT_INDEX_PROXIMAL = Falange prossimale dell'indice destro
body_part-RIGHT_INDEX_INTERMEDIATE = Falange intermedia dell'indice destro
body_part-RIGHT_INDEX_DISTAL = Falange distale dell'indice destro
body_part-RIGHT_MIDDLE_PROXIMAL = Falange prossimale del medio destro
body_part-RIGHT_MIDDLE_INTERMEDIATE = Falange intermedia del medio destro
body_part-RIGHT_MIDDLE_DISTAL = Falange distale del medio destro
body_part-RIGHT_RING_PROXIMAL = Falange prossimale dell'anulare destro
body_part-RIGHT_RING_INTERMEDIATE = Falange intermedia dell'anulare destro
body_part-RIGHT_RING_DISTAL = Falange distale dell'anulare destro
body_part-RIGHT_LITTLE_PROXIMAL = Falange prossimale del mignolo destro
body_part-RIGHT_LITTLE_INTERMEDIATE = Falange intermedia del mignolo destro
body_part-RIGHT_LITTLE_DISTAL = Falange distale del mignolo destro
body_part-LEFT_BIG_TOE = Alluce sinistro
body_part-LEFT_INDEX_TOE = Secondo dito del piede sinistro
body_part-LEFT_MIDDLE_TOE = Terzo dito del piede sinistro
body_part-LEFT_RING_TOE = Quarto dito del piede sinistro
body_part-LEFT_LITTLE_TOE = Mignolo del piede sinistro
body_part-RIGHT_TOES = Dita del piede destro
body_part-RIGHT_BIG_TOE = Alluce destro
body_part-RIGHT_INDEX_TOE = Secondo dito del piede destro
body_part-RIGHT_MIDDLE_TOE = Terzo dito del piede destro
body_part-RIGHT_RING_TOE = Quarto dito del piede destro
body_part-RIGHT_LITTLE_TOE = Mignolo del piede destro

## Proportions
skeleton_bone-NONE = Nessuna selezione
skeleton_bone-NECK = Lunghezza del collo
skeleton_bone-NECK-desc = La distanza tra il centro della testa e la base del collo.
    Muovere la testa verso l'alto e verso il basso come se si stesse annuendo o inclinare la testa a sinistra e a destra, modificala fino a quando il movimento degli altri tracker è trascurabile.
skeleton_bone-torso_group = Lunghezza del torso
skeleton_bone-torso_group-desc = La distanza dalla base del collo ai fianchi.
    Modificala stando in piedi finché i fianchi virtuali non si allineano a quelli reali.
skeleton_bone-UPPER_CHEST = Lunghezza della parte superiore del petto
skeleton_bone-UPPER_CHEST-desc = Questa è la distanza dalla base del collo al centro del torace.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-torso_group }", poi modificala in varie posizioni
    (da seduto, piegato in avanti, sdraiato, ecc.) finché la colonna vertebrale virtuale non coincide con la tua.
skeleton_bone-LOWER_CHEST = Lunghezza torace inferiore
skeleton_bone-LOWER_CHEST-desc = Questa è la distanza dal centro del torace al centro della colonna vertebrale.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-torso_group }", poi modificala in varie posizioni
    (da seduto, piegato in avanti, sdraiato, ecc.) finché la colonna vertebrale virtuale non coincide con la tua.
skeleton_bone-UPPER_WAIST = Lunghezza vita superiore
skeleton_bone-UPPER_WAIST-desc = Questa è la distanza dal centro della colonna vertebrale fino a poco sopra l'ombelico.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-torso_group }", poi modificala in varie posizioni
    (da seduto, piegato in avanti, sdraiato, ecc.) finché la colonna vertebrale virtuale non coincide con la tua.
skeleton_bone-LOWER_WAIST = Lunghezza vita inferiore
skeleton_bone-LOWER_WAIST-desc = Questa è la distanza da poco sopra l'ombelico fino a poco sotto.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-torso_group }", poi modificala in varie posizioni
    (da seduto, piegato in avanti, sdraiato, ecc.) finché la colonna vertebrale virtuale non coincide con la tua.
skeleton_bone-HIP = Lunghezza del bacino
skeleton_bone-HIP-desc = Questa è la distanza da poco sotto l'ombelico fino ai fianchi.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-torso_group }", poi modificala in varie posizioni
    (da seduto, piegato in avanti, sdraiato, ecc.) finché la colonna vertebrale virtuale non coincide con la tua.
skeleton_bone-HIPS_WIDTH = Larghezza del bacino
skeleton_bone-HIPS_WIDTH-desc = La distanza tra l'inizio delle gambe.
    Esegui un reset completo con le gambe dritte e modificala finché
    le gambe virtuali non coincidono con quelle reali in orizzontale.
skeleton_bone-leg_group = Lunghezza delle gambe
skeleton_bone-leg_group-desc = Questa è la distanza dai fianchi ai piedi.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-torso_group }", poi modificala
    finché i piedi virtuali non si trovano allo stesso livello di quelli reali.
skeleton_bone-UPPER_LEG = Lunghezza della parte superiore della gamba
skeleton_bone-UPPER_LEG-desc = Questa è la distanza dai fianchi alle ginocchia.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-leg_group }", poi modificala
    finché le ginocchia virtuali non si trovano allo stesso livello di quelle reali.
skeleton_bone-LOWER_LEG = Lunghezza della parte inferiore della gamba
skeleton_bone-LOWER_LEG-desc = Questa è la distanza dalle ginocchia alle caviglie.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-leg_group }", poi modificala
    finché le ginocchia virtuali non si trovano allo stesso livello di quelle reali.
skeleton_bone-FOOT_DISTANCE = Altezza caviglia
skeleton_bone-FOOT_DISTANCE-desc = Distanza verticale dal perno della caviglia al pavimento.
skeleton_bone-FOOT_LENGTH = Lunghezza dei piedi
skeleton_bone-FOOT_LENGTH-desc = La distanza tra le caviglie e le dita dei piedi.
    Cammina in punta di piedi e modificala finché i piedi virtuali non rimangono in posizione.
skeleton_bone-FOOT_SHIFT = Correzione per i piedi
skeleton_bone-FOOT_SHIFT-desc = Questo valore rappresenta la distanza orizzontale dal ginocchio alla caviglia.
    Sposta il punto di ancoraggio dei piedi per adattarsi a diverse armature.
    Per regolarlo, inclina un piede verso il basso dopo aver calibrato nel gioco. Se la gamba scende quando lo fai,
    aumenta il valore; se la gamba sale, diminuiscilo. Assicurati di ricalibrare dopo averlo modificato.
skeleton_bone-SHOULDERS_DISTANCE = Distanza delle spalle
skeleton_bone-SHOULDERS_DISTANCE-desc = Questa è la distanza verticale dalla base del collo alle spalle.
    Per regolarla, imposta "{ skeleton_bone-UPPER_ARM }" su 0 e modificala finché i tracker virtuali dei gomiti
    non si allineano verticalmente con le tue spalle reali.
skeleton_bone-SHOULDERS_WIDTH = Larghezza delle spalle
skeleton_bone-SHOULDERS_WIDTH-desc = Questa è la distanza orizzontale tra le spalle.
    Per regolarla, imposta "{ skeleton_bone-UPPER_ARM }" su 0 e modificala finché i tracker virtuali dei gomiti
    non si allineano orizzontalmente con le tue spalle reali.
skeleton_bone-arm_group = Lunghezza delle braccia
skeleton_bone-arm_group-desc = Questa è la distanza dalle spalle ai polsi.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-SHOULDERS_DISTANCE }", imposta "{ skeleton_bone-HAND }"
    su 0 e poi modificala finché i tracker delle mani non si allineano con i tuoi polsi.
skeleton_bone-UPPER_ARM = Lunghezza braccio superiore
skeleton_bone-UPPER_ARM-desc = Questa è la distanza dalle spalle ai gomiti.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-arm_group }", poi modificala finché
    i tracker dei gomiti non si allineano con i tuoi gomiti reali.
skeleton_bone-LOWER_ARM = Lunghezza degli avambracci
skeleton_bone-LOWER_ARM-desc = Questa è la distanza dai gomiti ai polsi.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-arm_group }", poi modificala finché
    i tracker dei gomiti non si allineano con i tuoi gomiti reali.
skeleton_bone-HAND = Lunghezza delle mani
skeleton_bone-HAND-desc = Questa è la distanza dai polsi alle nocche.
    Per regolarla, imposta prima correttamente "{ skeleton_bone-arm_group }", poi modificala finché
    i tracker delle mani non si allineano verticalmente con le tue nocche.

## Tracker reset buttons
reset-reset_all = Ripristina tutte le proporzioni
reset-reset_all_warning-reset = Ripristino delle proporzioni
reset-reset_all_warning-cancel = Annulla
reset-full = Ripristino completo
reset-mounting = Ripristino del posizionamento
reset-mounting-feet = Calibrazione piedi
reset-mounting-toes = Calibrazione dita dei piedi
reset-mounting-fingers = Calibrazione dita delle mani
reset-yaw = Ripristino dell'orientamento
reset-error-mounting-need_full_reset = È necessario un reset completo prima del montaggio
reset-error-yaw-need_full_reset = È necessario un reset completo prima del reset dell'imbardata
reset-error-need_positional_head = Il montaggio a passo richiede un visore VR o un tracker posizionale
reset-error-no_trackers = Nessun tracker disponibile
reset-error-no_feet_tracker = Nessun tracker per i piedi assegnato / disponibile

## Navigation bar
navbar-home = Home
navbar-devices = Devices
navbar-body_proportions = Proporzioni del corpo
navbar-trackers_assign = Assegnazione dei tracker
navbar-mounting = Calibrazione del posizionamento
navbar-onboarding = Installazione guidata
navbar-recordings = Registrazioni
navbar-settings = Impostazioni
navbar-connect_trackers = Connetti tracker

## Biovision hierarchy recording
bvh-start_recording = Registra BVH
bvh-stop_recording = Salva registrazione BVH
bvh-recording = Registrazione in corso...
bvh-open_error = Impossibile aprire il file BVH. Controlla il percorso e i permessi di scrittura.
bvh-save_title = Salva registrazione BVH

## Motion recording and playback
motion-title = Registrazioni dei movimenti
motion-record = Avvia registrazione
motion-open = Apri registrazione
motion-recent = Registrazioni recenti
motion-forget = Rimuovi { $name } dalle registrazioni recenti
motion-open-folder = Apri la cartella che contiene la registrazione
motion-folder-error = Impossibile aprire la cartella.
motion-open-error = Impossibile aprire { $name }.
motion-record-description = Registra i dati dei tracker, le modifiche alle impostazioni e le calibrazioni.
motion-open-description = Riproduci un file .dangofbt_rec ed esamina ogni azione.
motion-starting = Avvio della registrazione…
motion-recording = Registrazione in corso · { $time }
motion-saving = Salvataggio della registrazione…
motion-saved = Registrazione salvata · { $time }
motion-error = Registrazione non riuscita · { $time }
motion-background = La registrazione continua anche nelle altre pagine. Usa la barra in alto per interromperla e salvarla.
motion-stop = Interrompi e salva
motion-hide = Torna al tracciamento
motion-review = Rivedi registrazione
motion-info = Tracker: { $count } · { $build } · { $platform }
motion-back = Chiudi registrazione
motion-incomplete = La registrazione si è interrotta. È disponibile solo la parte recuperata.
motion-offline = Riproduzione offline
motion-comparison = La registrazione è stata effettuata con un’altra versione o su un’altra piattaforma. Puoi confrontare i movimenti, ma potresti notare piccole differenze.
motion-timeline = Posizione di riproduzione
motion-prev = Fotogramma precedente
motion-next = Fotogramma successivo
motion-play = Riproduci
motion-pause = Pausa
motion-rewind = Indietro di { $seconds } s
motion-forward = Avanti di { $seconds } s
motion-speed = Velocità
motion-events = Eventi
motion-inspect = Ispeziona
motion-excerpt = Estratto
motion-no-events = Nessun evento in questa registrazione.
motion-in = Imposta inizio
motion-out = Imposta fine
motion-export = Salva estratto con nome…
motion-exported = Estratto salvato.

## Tracking pause
tracking-unpaused = Pausa il Tracciamento
tracking-paused = Riprendi il tracciamento

## Widget: Developer settings
widget-developer_mode = Modalità sviluppatore
widget-developer_mode-high_contrast = Contrasto alto
widget-developer_mode-precise_rotation = Rotazione precisa
widget-developer_mode-fast_data_feed = Trasmissione veloce dei dati
widget-developer_mode-raw_slime_rotation = Rotazione non processata

## Widget: IMU Visualizer
widget-imu_visualizer = Dati di tracciamento
widget-imu_visualizer-preview = Anteprima
widget-imu_visualizer-hide = Nascondi
widget-imu_visualizer-rotation_raw = Non processato
widget-imu_visualizer-rotation_preview = Anteprima
widget-imu_visualizer-acceleration = Accelerazione
widget-imu_visualizer-position = Posizione
widget-imu_visualizer-continuous_calibration = Calibrazione continua

## Tracker status
tracker-status-none = Nessuno stato
tracker-status-busy = Occupato
tracker-status-error = Errore
tracker-status-disconnected = Disconnesso
tracker-status-occluded = Ostruito
tracker-status-ok = OK
tracker-status-timed_out = Tempo scaduto
tracker-status-sleeping = In sospensione

## Tracker status columns
tracker-table-column-name = Nome
tracker-table-column-type = Tipologia
tracker-table-column-battery = Batteria
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Temperatura °C
tracker-table-column-linear-acceleration = Accellerazione X/Y/Z
tracker-table-column-rotation = Rotazione X/Y/Z
tracker-table-column-position = Rotazione X/Y/Z
tracker-table-column-continuous_calibration = Calibrazione continua
tracker-table-column-url = URL
tracker-table-column-pairing_id = ID abbinamento

## Tracker rotation
tracker-rotation-front = Davanti
tracker-rotation-front_left = Anteriore sinistra
tracker-rotation-front_right = Anteriore destra
tracker-rotation-left = Sinistra
tracker-rotation-right = Destra
tracker-rotation-back = Dietro
tracker-rotation-back_left = Posteriore sinistra
tracker-rotation-back_right = Posteriore destra
tracker-rotation-custom = Personalizzata
tracker-rotation-mounting_reset = (usando l'orientamento del reset di montaggio)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Produttore
tracker-infos-display_name = Nome da visualizzare
tracker-infos-custom_name = Nome personalizzato
tracker-infos-url = URL del tracker
tracker-infos-hardware_identifier = ID hardware
tracker-infos-mac_address = Indirizzo MAC
tracker-infos-imu = Sensore IMU
tracker-infos-board_type = Scheda principale
tracker-infos-network_version = Versione del protocollo
tracker-infos-pairing_id = ID abbinamento
tracker-infos-magnetometer = Magnetometro
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] Disattivato
    [ENABLED] Attivato
    *[NOT_SUPPORTED] Non supportato
    }
tracker-infos-packet_loss = Perdita pacchetti
tracker-infos-packets_lost = Pacchetti persi
tracker-infos-packets_received = Pacchetti ricevuti

## Tracker settings
tracker-settings-back = Torna alla lista dei tracker
tracker-settings-title = Impostazioni del tracker
tracker-settings-assignment_section = Assegnazione
tracker-settings-assignment_section-description = Definisce a che parte del corpo è assegnato il tracker.
tracker-settings-mounting_section = Orientamento del posizionamento
tracker-settings-mounting_section-description = Dove è posizionato il tracker?
tracker-settings-mounting_section-edit = Modifica posizionamento
tracker-settings-use_mag = Consenti il magnetometro su questo tracker

# Multiline!
tracker-settings-use_mag-description = Questo tracker deve usare il proprio magnetometro per ridurre la deriva quando l'uso del magnetometro è consentito? <b>Non spegnere il tracker mentre cambi questa impostazione!</b>

    Devi prima consentire l'uso del magnetometro, <magSetting>clicca qui per andare all'impostazione</magSetting>.
tracker-settings-use_mag-label = Consenti magnetometro

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Offset osso
tracker-settings-bone_offset_section-description = Offset dell'osso rispetto a questo tracker, in metri.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Nome del tracker
tracker-settings-name_section-description = Scegli un soprannome carino :)
tracker-settings-name_section-placeholder = Gamba destra di NightyQueer
tracker-settings-name_section-label = Nome del tracker
tracker-settings-name_section-save_error = Impossibile salvare il nome del tracker.
tracker-settings-forget = Dimentica il tracker
tracker-settings-forget-description = Disconnette il tracker e lo rimuove da { -app-name }, insieme alle sue impostazioni salvate (parte del corpo, montaggio, nome). Se è ancora acceso, comparirà tra i nuovi tracker nella pagina iniziale così potrai aggiungerlo di nuovo.
tracker-settings-forget-label = Dimentica il tracker
tracker-settings-forget-modal-title = Dimenticare questo tracker?
tracker-settings-forget-modal-cancel = Annulla
tracker-settings-forget-modal-confirm = Dimentica tracker
tracker-settings-imu_graphs-title = Dati tracker in tempo reale
tracker-settings-imu_graphs-raw_accel = Accelerazione grezza
tracker-settings-imu_graphs-linear_accel = Accelerazione lineare
tracker-settings-imu_graphs-raw_rotation = Rotazione grezza
tracker-settings-imu_graphs-rotation = Rotazione
tracker-settings-imu_graphs-live-pause = Metti in pausa flusso in tempo reale
tracker-settings-imu_graphs-live-resume = Riprendi flusso in tempo reale
tracker-settings-update-unavailable-v2 = Nessuna versione trovata
tracker-settings-update-incompatible = Impossibile aggiornare. Scheda o versione del firmware incompatibile
tracker-settings-update-low-battery = Non è possibile aggiornare. Batteria inferiore al 50%
tracker-settings-update-up_to_date = Aggiornata
tracker-settings-update-blocked = Aggiornamento non disponibile; nessuna altra versione disponibile.
tracker-settings-update = Aggiorna
tracker-settings-update-title = Versione firmware
tracker-settings-current-version = Attuale
tracker-settings-latest-version = Più recente
tracker-settings-build-date = Data di compilazione
tracker-settings-bootloader = Bootloader
device-firmware-target = Scheda di destinazione
device-firmware-size = Dimensione firmware
device-firmware-ota = Protocollo OTA
device-firmware-flash-base = Indirizzo base della flash
device-firmware-refresh = Aggiorna informazioni sul firmware
device-firmware-pending = Aggiornamento…
device-firmware-success = Informazioni aggiornate
device-firmware-failed = Impossibile aggiornare le informazioni

## Dongle settings
dongle-infos-model = Modello
dongle-infos-hardware_revision = Versione hardware
dongle-status-connected = Connesso
dongle-status-disconnected = Disconnesso
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Torna alla lista dei tracker
dongle-settings-title = Impostazioni dongle
dongle-settings-name_section = Nome del dongle
dongle-settings-name_section-description = Dagli un soprannome carino :3
dongle-settings-name_section-placeholder = Cosino USB di Futura
dongle-settings-update = Aggiorna
dongle-settings-update-title = Versione firmware
dongle-settings-paired_trackers = Tracker associati
dongle-settings-paired_trackers-empty = Nessun tracker ancora associato a questo dongle.
dongle-settings-pair = Associa tracker
dongle-settings-forget_tracker = Dimentica
dongle-settings-forget_tracker_aria = Dimentica { $name }
dongle-settings-telemetry-title = Telemetria in tempo reale
dongle-settings-telemetry-select_trackers = Seleziona tracker
dongle-settings-telemetry-select_trackers-summary = { $count } di { $total } tracker
dongle-settings-telemetry-show_min_max = Min/Max
dongle-settings-telemetry-chart_rssi = Intensità segnale (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Perdita pacchetti · %
dongle-settings-telemetry-chart_gaps = Eventi di interruzione pacchetti · Intervalli relativi ai TPS
dongle-settings-telemetry-footnote = Gli eventi di interruzione indicano le aree in cui gli aggiornamenti dei pacchetti hanno subito ritardi rispetto alla frequenza TPS del tracker. Indicatori più scuri e larghi segnalano interruzioni più lunghe.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Metti in pausa flusso in tempo reale
dongle-settings-telemetry-live-resume = Riprendi flusso in tempo reale

## Tracker part card info
tracker-part_card-unassigned = Non assegnato

## Body assignment menu
body_assignment_menu = Dove vuoi posizionare il tracker?
body_assignment_menu-description = Scegli una parte del corpo a cui assegnare questo tracker. Alternativamente puoi scegliere di gestire tutti i tracker in una schermata unica invece che singolarmente.
body_assignment_menu-manage_trackers = Gestisci tutti i tracker

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Attenzione:</b> Un tracker per il collo può essere mortale se indossato troppo stretto,
    Il cinturino potrebbe bloccare la circolazione alla tua testa!
tracker_selection_menu-neck_warning-done = Comprendo i rischi
tracker_selection_menu-neck_warning-cancel = Annulla

## Mounting menu
mounting_selection_menu = Dove vuoi che sia posizionato questo tracker?
mounting_selection_menu-close = Chiudi

## Sidebar settings
settings-advanced_section = Impostazioni avanzate
settings-sidebar-profiles = Profili
settings-profiles-settings = Profili delle impostazioni
settings-profiles-settings-description = La tua configurazione: tracker, uscite, reset, scorciatoie da tastiera e ogni altra impostazione. Cambiare profilo la applica subito.
settings-profiles-user = Profili utente
settings-profiles-user-description = La persona che indossa i tracker: altezza e proporzioni corporee.
settings-profiles-new_settings = Nuovo profilo
settings-profiles-new_user = Nuovo profilo
settings-profiles-default_name = Profilo { $n }
settings-profiles-start_from = Inizia da
settings-profiles-start_from-defaults = Predefiniti
settings-profiles-start_from-copy = Copia di { $name }
settings-profiles-name = Nome del profilo
settings-profiles-create = Crea
settings-profiles-save = Salva
settings-profiles-cancel = Annulla
settings-profiles-rename = Rinomina
settings-profiles-duplicate = Duplica
settings-profiles-delete = Elimina
settings-profiles-delete-active = Seleziona un altro profilo per eliminare questo
settings-profiles-delete_action = Elimina
settings-profiles-delete_confirm = Eliminare "{ $name }"? L'operazione non può essere annullata.
settings-profiles-copy_name = { $name } copia
settings-profiles-error-invalid_kind = Manca il tipo di profilo.
settings-profiles-error-invalid_name = I nomi possono contenere solo lettere, numeri, spazi, - e _, fino a 64 caratteri.
settings-profiles-error-already_exists = Esiste già un profilo con questo nome.
settings-profiles-error-not_found = Questo profilo non esiste più.
settings-profiles-error-is_active = Il profilo selezionato non può essere eliminato. Selezionane prima un altro.
settings-sidebar-search = Cerca impostazioni e pagine
settings-sidebar-search-empty = Nessun risultato corrispondente alla ricerca
settings-sidebar-search-hint = Digita per cercare tra tutte le impostazioni e le pagine
settings-sidebar-search-navigate = Naviga
settings-sidebar-search-open = Apri
settings-sidebar-search-close = Chiudi
settings-search-section-page = Pagina
settings-search-manual_proportions = Proporzioni manuali
settings-sidebar-general = Generali
settings-sidebar-outputs = Uscite
settings-sidebar-routing = Instradamento ossa
settings-sidebar-driver = Driver SteamVR / Monado
settings-sidebar-resets = Reset
settings-sidebar-continuous_calibration = Calibrazione continua
settings-sidebar-tracking = Tracciamento
settings-sidebar-trackers = Tracker
settings-sidebar-interface = Interfaccia
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap e VMC
settings-sidebar-utils = Strumenti
settings-sidebar-serial = Console seriale
settings-sidebar-logs = Log
settings-sidebar-appearance = Aspetto
settings-sidebar-home = Schermata iniziale
settings-sidebar-checklist = Lista di controllo tracciamento
settings-sidebar-behavior = Comportamento
settings-sidebar-firmware-tool = Strumento firmware fai-da-te
settings-sidebar-vrc_warnings = Avvertimenti per le impostazioni di VRChat
settings-sidebar-advanced = Avanzate

## Bone routing settings
settings-routing = Instradamento ossa
settings-routing-description = Scegli cosa invia ciascuna uscita.
    SteamVR/Monado, VRChat OSC e VMC possono ricevere ciascuno un insieme diverso di parti del corpo.
settings-routing-mode = Modalità di instradamento
settings-routing-automatic-label = Instradamento automatico
settings-routing-automatic-description = Invia ogni osso all'uscita migliore in modo che nulla venga inviato due volte. Disattiva l'opzione per scegliere manualmente le uscite per ciascun osso.
settings-routing-bone = Osso
settings-routing-cell-required = Obbligatorio per questa uscita
settings-routing-cell-unavailable = Uscita non disponibile su questa piattaforma
settings-routing-cell-duplicate = L'osso è instradato su più uscite; ciò potrebbe mostrare tracker duplicati nelle applicazioni
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] è instradato
    *[other] sono instradati
    } su più uscite ({ $outputs }); ciò potrebbe mostrare tracker duplicati nelle applicazioni.
settings-routing-outputs = Uscite
settings-routing-bones = Ossa
settings-routing-bones-description = Disattiva Automatico per scegliere manualmente le ossa per ciascuna uscita.
settings-routing-legend-sent = Inviato
settings-routing-legend-not_sent = Supportato, non inviato
settings-routing-legend-unsupported = Non supportato
settings-routing-legend-editable = Attivabile/disattivabile
settings-routing-output-driver = Driver SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $routed } di { $accepts } ossa instradate
settings-routing-output-badge-sending = Invio in corso
settings-routing-output-sending-description = Connesso e in ricezione delle ossa.
settings-routing-output-badge-stopped = Non in esecuzione
settings-routing-output-stopped-description = Driver SteamVR o Monado non connesso.
settings-routing-output-badge-idle = Inattivo
settings-routing-output-idle-description = Abilitato, ma non è stato trovato alcun endpoint remoto.
settings-routing-output-badge-off = Spento
settings-routing-output-off-description = Disabilitato nelle relative impostazioni.
settings-routing-output-badge-empty = Nessun osso instradato
settings-routing-output-empty-description = Abilitato, ma nessun osso è stato instradato verso questa uscita.
settings-routing-output-badge-unavailable = Non disponibile
settings-routing-output-unavailable-description = L'uscita non è disponibile su questa piattaforma.
settings-routing-group-spine = Colonna vertebrale e busto
settings-routing-group-legs = Gambe
settings-routing-group-arms = Braccia
settings-routing-group-fingers = Dita
settings-routing-row-left_fingers = Dita mano sinistra
settings-routing-row-right_fingers = Dita mano destra
settings-routing-group-toes = Dita dei piedi
settings-routing-row-left_toes = Dita piede sinistro
settings-routing-row-right_toes = Dita piede destro
settings-routing-hands-warning = Se è collegato un controller compatibile, { -app-name } fornisce i dati delle articolazioni delle dita tracciate. Se non c'è un controller, una mano virtuale ne prende il posto.
settings-routing-hands-question = Inviare i dati di questa mano a SteamVR?
settings-routing-hands-warning-cancel = Annulla
settings-routing-hands-warning-done = Instrada mani
settings-routing-skeletal_hands = Per tracciare le dita, invia i dati della mano a SteamVR. I controller compatibili mantengono i propri comandi e forniscono i dati delle articolazioni non tracciate.
settings-routing-legs-foot_merge_note = Per le uscite con tracker virtuali, i tracker di caviglia (polpaccio) e piede vengono combinati in un unico tracker del piede per gamba, quindi potrebbero essere inviati meno tracker virtuali di quelli indossati. VMC continua a inviare queste ossa separatamente.
settings-routing-virtual_hand_suppressed-note = Il tracciamento delle dita continua durante il tracciamento di riserva del controller. Senza controller, la mano virtuale richiede una IMU sul polso e un sensore su un dito della stessa mano.

## SteamVR / Monado output settings

settings-driver = Driver SteamVR / Monado
settings-driver-description = Impostazioni per il driver SlimeVR, utilizzato sia da SteamVR che da Monado.
settings-driver-output_group = Uscita
settings-driver-data_group = Dati inviati
settings-driver-enable = Attiva
settings-driver-enable-description = Invia i tuoi tracker a SteamVR o Monado e ricevili tramite il driver SlimeVR. Se questa opzione è disattivata, non potranno connettersi affatto a { -app-name }.
settings-driver-status-title = Stato
settings-driver-status-connection = Connessione driver
settings-driver-status-badge-connected = Connesso
settings-driver-status-badge-waiting = In attesa
settings-driver-status-badge-disabled = Spento
settings-driver-status-badge-unavailable = Non disponibile
settings-driver-status-badge-not_sending = Non in invio
settings-driver-status-connection-connected = Un driver è connesso e sta ricevendo i tuoi tracker.
settings-driver-status-connection-input_only = L'uscita dei tracker virtuali è disattivata; l'input del visore e dei controller rimane attivo.
settings-driver-status-connection-no_trackers = Un driver è connesso, ma non viene inviato alcun tracker virtuale.
settings-driver-status-connection-waiting = In attesa che SteamVR o Monado si connettano tramite il driver SlimeVR.
settings-driver-status-connection-disabled = Disattivato, quindi non è possibile alcuna connessione.
settings-driver-status-connection-unavailable = Questa uscita non esiste su questa piattaforma.
settings-driver-status-trackers = Tracker virtuali
settings-driver-status-trackers-count =
    { $count ->
    [one] 1 tracker virtuale
    *[other] { $count } tracker virtuali
    }
settings-driver-status-trackers-off = L'invio dei tracker a SteamVR è disattivato. L'input del visore e dei controller rimane attivo.
settings-driver-status-trackers-empty-auto = Nessun tracker virtuale è attualmente disponibile per l'invio automatico. Controlla le assegnazioni dei tracker e «Instradamento ossa».
settings-driver-status-trackers-empty-manual = Nessun tracker virtuale viene inviato al momento. Controlla le ossa selezionate in «Instradamento ossa» e le impostazioni di tracciamento delle mani.
settings-driver-foot_merge_note = I tracker di caviglia (polpaccio) e piede vengono combinati in un unico tracker del piede per gamba, quindi SteamVR / Monado può mostrare meno tracker di quelli indossati.
settings-driver-bones = Ossa inviate
settings-driver-bones-description = Le ossa inviate da questa uscita vengono configurate in Instradamento ossa.
settings-driver-bones-link = Apri Instradamento ossa
settings-driver-velocity = Invia velocità
settings-driver-velocity-description = Invia i dati di velocità lineare e angolare al driver. Consente la predizione della posa dei tracker in SteamVR/Monado e la compatibilità con le applicazioni che richiedono questi dati.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Fallback del tracciamento dei controller
settings-driver-controller_fallback-description = Guida i controller SteamVR tramite tracker IMU calibrati di braccio e mano quando il tracciamento ottico del controller viene perso o diverge. Richiede il driver OpenVR { -app-name } integrato.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Abilita fallback del tracciamento dei controller
settings-driver-controller_fallback-enable-description = Richiede tracker IMU calibrati per braccio superiore, avambraccio e mano su ciascuna mano supportata più un visore 6DoF. Esegui un ripristino completo tenendo in mano i controller tracciati per associare l'offset rigido.
settings-driver-controller_fallback-deadzone = Zona morta della posa
settings-driver-controller_fallback-deadzone-description = Soglia di distanza tra la posizione IMU e quella del controller prima che subentri il fallback.
settings-driver-controller_fallback-interpolation = Passaggio fluido
settings-driver-controller_fallback-interpolation-description = Fonde gradualmente posizione e rotazione del controller all'ingresso e all'uscita dal fallback entro l'intervallo di interpolazione.
settings-driver-controller_fallback-interpolation_range = Intervallo di interpolazione
settings-driver-controller_fallback-interpolation_range-description = Distanza massima entro cui viene applicata la transizione graduale. Salti superiori passano immediatamente.
steamvr-fingers-reconnect-left = Per attivare il tracciamento delle dita, spegni e riaccendi il controller sinistro.
steamvr-fingers-reconnect-right = Per attivare il tracciamento delle dita, spegni e riaccendi il controller destro.
steamvr-fingers-reconnect-both = Per attivare il tracciamento delle dita, spegni e riaccendi entrambi i controller.
settings-driver-controller_fallback-left_hand = Controller sinistro
settings-driver-controller_fallback-right_hand = Controller destro
settings-driver-controller_fallback-virtual_hand_suppressed = Il tracker virtuale del polso è in pausa per evitare pose duplicate. Il tracciamento delle dita resta disponibile.
settings-driver-controller_fallback-hook-peer_unsupported = Il driver connesso non supporta le estensioni di fallback del tracciamento dei controller. Passa al driver OpenVR { -app-name } integrato.
settings-driver-controller_fallback-hook-runtime_unsupported = L'intercettazione della posa del controller non è supportata su questa architettura di piattaforma.
settings-driver-controller_fallback-hook-install_failed = Impossibile installare l'hook della posa del controller SteamVR in questa sessione.
settings-driver-controller_fallback-state-unavailable = Non disponibile
settings-driver-controller_fallback-state-checking = Verifica in corso
settings-driver-controller_fallback-state-needs_full_reset = Ripristino completo richiesto
settings-driver-controller_fallback-state-pairing = Associazione in corso
settings-driver-controller_fallback-state-armed = Pronto
settings-driver-controller_fallback-state-overriding = Fallback attivo
settings-driver-controller_fallback-state-recovering = Ritorno al nativo
settings-driver-controller_fallback-state-suspended = Sospeso
settings-driver-controller_fallback-state_desc-unavailable = Il fallback non è attivo per questa mano.
settings-driver-controller_fallback-state_desc-checking = Verifica del sistema di coordinate del controller rispetto a SteamVR prima dell'attivazione.
settings-driver-controller_fallback-state_desc-needs_full_reset = Esegui un ripristino completo mentre tieni il controller tracciato per associare l'offset.
settings-driver-controller_fallback-state_desc-pairing = Rimani fermo brevemente per bloccare l'offset tra controller e mano.
settings-driver-controller_fallback-state_desc-armed = Monitoraggio del tracciamento ottico del controller in corso; pronto a subentrare in caso di perdita.
settings-driver-controller_fallback-state_desc-overriding = Guida della posa del controller dai tracker IMU di braccio e mano.
settings-driver-controller_fallback-state_desc-recovering = Transizione fluida di ritorno al tracciamento nativo del controller.
settings-driver-controller_fallback-state_desc-suspended = Temporaneamente in pausa mentre il tracciamento è in pausa o i dati IMU sono obsoleti.
settings-driver-controller_fallback-availability-missing_hand_imu = Assegna un tracker IMU fisico a questa mano.
settings-driver-controller_fallback-availability-missing_arm_imu = Assegna tracker IMU fisici per braccio superiore e avambraccio su questo lato.
settings-driver-controller_fallback-availability-needs_imu_calibration = Completa prima un ripristino completo per calibrare gli IMU di braccio e mano.
settings-driver-controller_fallback-availability-source_unavailable = Uno o più tracker IMU di braccio/mano sono offline o non disponibili.
settings-driver-controller_fallback-availability-no_positional_head = In attesa di una posizione attiva da un visore 6DoF.
settings-driver-controller_fallback-availability-depends_on_controller = La catena del braccio dipende da un controller SteamVR; assegna IMU fisici per evitare un ciclo di retroazione.
settings-driver-controller_fallback-availability-paused = Il tracciamento è attualmente in pausa.
settings-driver-controller_fallback-availability-reset_in_progress = Ripristino in corso.
settings-driver-controller_fallback-reason-tracking_lost = Tracciamento nativo del controller perso; guida tramite IMU.
settings-driver-controller_fallback-reason-stalled = Flusso della posa nativo del controller bloccato; guida tramite IMU.
settings-driver-controller_fallback-reason-diverged = La posa del controller ha superato la zona morta; guida tramite IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = Muovi leggermente il controller nel campo visivo per confermare il ripristino del tracciamento ottico.
settings-driver-controller_fallback-reason-native_model_disagreement = Il controller nativo si muove in modo fluido ma discorda dalla posa IMU; ricalibra con un ripristino completo.
settings-driver-controller_fallback-reason-transform_mismatch = L'autoverifica del sistema di riferimento del controller non corrisponde alle pose grezze di SteamVR; sostituzione disattivata per sicurezza.
settings-driver-controller_fallback-reason-no_controller = Nessun controller SteamVR connesso rilevato per questa mano.
settings-driver-controller_fallback-reason-space_unknown = In attesa della trasformazione dello spazio di gioco in piedi di SteamVR.
settings-driver-controller_fallback-reason-source_stale = Il flusso della posa IMU di braccio/mano è diventato obsoleto; restituito al tracciamento nativo.
settings-driver-controller_fallback-reason-budget_exhausted = Limite di tempo per l’occlusione breve raggiunto. In attesa che riprenda il tracciamento del controller.
settings-driver-controller_fallback-mode-two_imu_armed = Le IMU del braccio e dell’avambraccio sono pronte a subentrare in caso di breve occlusione.
settings-driver-controller_fallback-mode-two_imu_overriding = Le IMU del braccio e dell’avambraccio gestiscono il tracciamento durante la breve occlusione.

## Tracker mechanics
settings-general-mounting_method = Metodo di calibrazione del montaggio
settings-general-mounting_method-pose_only = Utilizzato solo dalla calibrazione del montaggio tramite posa.
settings-general-mounting_method-description = Metodo di calibrazione del montaggio da usare per calibrare l'orientamento di montaggio dei tracker.
settings-general-tracker_mechanics-filtering = Filtro movimenti
settings-general-tracker_mechanics-filtering-smoothing-strength = Intensità smussamento
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Smussa i movimenti. Imposta su 0 per disabilitare.
settings-general-tracker_mechanics-filtering-prediction-strength = Intensità predizione
settings-general-tracker_mechanics-filtering-prediction-strength-description = Compensa la latenza. Imposta su 0 per disabilitare.
settings-general-fk_settings-reset_behaviour_group = Comportamento di reset
settings-general-tracker_mechanics-yaw-reset-smooth-time = Tempo di attenuazione del ripristino dell'orientamento (0 secondi disabilita l'attenuazione)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Smussa le rotazioni dei tracker quando si esegue un reset dell'imbardata. 0s disabilita lo smussamento.
settings-general-tracker_mechanics-save_mounting_reset = Salva automaticamente la calibrazione del ripristino del posizionamento
settings-general-tracker_mechanics-save_mounting_reset-description = Salva in automatico la calibrazione del ripristino del posizionamento per i tracker tra un riavvio e l'altro. Utile
    quando si indossa una tuta in cui la posizione e orientamento dei tracker non cambia tra una sessione e l'altra. <b>Non consigliato per gli utenti normali!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Ripristino yaw automatico da sdraiato
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Allinea automaticamente l'imbardata orizzontale usando gli assi longitudinali della testa e delle ossa quando sei supino o su un fianco.
    Tieni le gambe distese e il mento neutro quando ripristini su un fianco.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = Su un iPad con chip della serie M, attiva SlimeNRF in Impostazioni → Generali → Driver.
hid-forward-title = Ricevitori remoti
hid-forward-description = Ricevi o inoltra ricevitori USB SlimeNRF tramite la rete.
hid-forward-host = Ricevi
hid-forward-relay = Inoltra
hid-forward-host-help = Usa i ricevitori collegati a un altro dispositivo. Avvia l’ascolto e associa i due dispositivi.
hid-forward-relay-help = Inoltra i ricevitori USB a un host attendibile. Potrà controllarli e aggiornarne il firmware.
hid-forward-name = Nome dispositivo
hid-forward-port = Porta UDP
hid-forward-port-error = Inserisci una porta tra 1 e 65535.
hid-forward-target = Indirizzo host o link di associazione
hid-forward-search = Cerca host
hid-forward-searching = Ricerca degli host in rete…
hid-forward-verify = Confronta i codici sui due dispositivi. Associali solo se i codici coincidono.
hid-forward-match = I codici coincidono
hid-forward-reject = Rifiuta
hid-forward-wait = In attesa dell’altro dispositivo…
hid-forward-link-help = Usa questo indirizzo per l’associazione manuale o invia un link monouso in privato. Ogni nuovo link annulla il precedente.
hid-forward-copy = Copia link di associazione
hid-forward-cancel-link = Annulla link
hid-forward-trusted = Dispositivi attendibili
hid-forward-forget = Dimenticare “{ $name }”?
hid-forward-remote = Remoto
hid-forward-network = Perdita di rete { $loss }
hid-forward-radio = Perdita radio { $loss }
hid-forward-jitter = Jitter { $time }
hid-forward-redundancy = Ridondanza { $mode }
hid-forward-permission = Accesso alla rete locale
hid-forward-permission-help = Consenti l’accesso per rilevare dispositivi e connetterti a un host della tua rete.
hid-forward-allow = Consenti accesso
hid-forward-awake = Mantieni lo schermo acceso durante l’inoltro
hid-forward-awake-help = Il Wi-Fi a bassa latenza funziona solo con l’app in primo piano e lo schermo acceso.
hid-forward-active = Tracker attivi e ricevitori inoltrati · { $count }
hid-forward-invalid-target = Inserisci indirizzo e porta validi dell’host o un link di associazione.
hid-forward-denied = L’associazione è stata rifiutata o è scaduta. Ricomincia su entrambi i dispositivi.
hid-forward-pin-changed = L’identità dell’host è cambiata. Verifica il dispositivo prima di rimuovere l’identità salvata.
hid-forward-interfaces = Interfacce disponibili
hid-forward-redundancy-mode = Ridondanza del movimento
hid-forward-redundancy-mode-help = Automatico attiva le copie dei pacchetti solo quando viene rilevata perdita di rete. Forza un livello fisso per Wi-Fi disturbato o test.
hid-forward-redundancy-auto = Automatico
hid-forward-redundancy-off = Disattivato
hid-forward-redundancy-copy1 = Forza Copy-1
hid-forward-redundancy-copy2 = Forza Copy-2
hid-forward-battery = Utilizzo batteria in background
hid-forward-battery-restricted = Ottimizzato
hid-forward-battery-unrestricted = Senza restrizioni
hid-forward-battery-restricted-help = L’ottimizzazione della batteria può sospendere o disconnettere l’inoltro a schermo spento. Consenti l’uso in background senza restrizioni per un inoltro affidabile a schermo spento.
hid-forward-battery-unrestricted-help = L’uso in background senza restrizioni è attivo. Alcuni dispositivi possono comunque limitare la latenza Wi-Fi o l’alimentazione USB a schermo spento.
hid-forward-battery-allow = Consenti senza restrizioni
hid-forward-service-inactive = Il servizio di tracciamento in primo piano di Android non è in esecuzione. Riapri l’app o consenti notifiche e attività in background nelle impostazioni di sistema.
settings-general-tracker_mechanics-magnetometer_group = Magnetometro · Tracker Wi-Fi
settings-general-tracker_mechanics-connection_group = Connessione
settings-general-tracker_mechanics-use_mag_on_all_trackers = Utilizza il magnetometro su tutti i tracker IMU che lo supportano
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Utilizza il magnetometro su tutti i tracker dotati di un firmware compatibile, riducendo la deriva in ambienti magneticamente stabili.
    Può essere disabilitato per singolo tracker nelle relative impostazioni. <b>Non spegnere alcun tracker mentre attivi o disattivi questa opzione!</b>
settings-general-tracker_mechanics-trackers_over_usb = Tracker via USB
settings-general-tracker_mechanics-trackers_over_usb-description = Abilita la ricezione dei dati dei tracker HID via USB. Assicurati che i tracker collegati abbiano la <b>connessione tramite HID</b> abilitata!
settings-general-tracker_mechanics-timeout_delay = Ritardo di timeout
settings-general-tracker_mechanics-timeout_delay-description = Quanto tempo attendere prima che un tracker venga contrassegnato come "{ tracker-status-disconnected }" quando la connessione viene persa.
settings-continuous_calibration-description = Ogni tracker a 6 assi corregge la propria deriva di imbardata quando è fermo. Durante il movimento, la calibrazione usa il movimento delle articolazioni e lo spostamento del busto. Le rotazioni rapide e gli urti sospendono le correzioni delle gambe. I tracker che usano un magnetometro o un riferimento ottico mantengono il proprio orientamento.
settings-continuous_calibration-enabled-label = Abilita calibrazione continua
settings-continuous_calibration-enabled-label-description = Attiva o disattiva la stabilizzazione automatica della deriva di imbardata per tutti i tracker IMU a 6 assi. Disattivandola, le correzioni di orientamento apprese vengono cancellate.
settings-continuous_calibration-status_group = Stato
settings-continuous_calibration-status-correction = Correzione
settings-continuous_calibration-status-position = Posizione attuale rilevata
settings-continuous_calibration-position-unknown = Non riconosciuta
settings-continuous_calibration-position-standing = In piedi
settings-continuous_calibration-position-sitting = Seduto
settings-continuous_calibration-position-flat = A terra
settings-continuous_calibration-position-kneeling = In ginocchio
settings-continuous_calibration-trackers-missing = Nessun tracker per: { $parts }.
settings-continuous_calibration-status-badge-disabled = Disattivato
settings-continuous_calibration-status-badge-correcting = Attiva
settings-continuous_calibration-status-badge-not_correcting = Nessuna correzione
settings-continuous_calibration-status-text-disabled = Abilita la calibrazione continua per stabilizzare automaticamente la deriva di imbardata delle IMU a 6 assi.
settings-continuous_calibration-status-text-correcting = La calibrazione mantiene l'ultima correzione quando il movimento rende difficile misurare la deriva.
settings-continuous_calibration-trackers_group = Tracker attivi
settings-continuous_calibration-tracker-tracking = Tracciamento
settings-continuous_calibration-tracker-bypass-mag = Magnetometro
settings-continuous_calibration-tracker-bypass-ref = Riferimento ottico
settings-continuous_calibration-tracker-none = Nessun tracker assegnato ancora connesso.
settings-continuous_calibration-tracker-sigma = Incertezza ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Montaggio ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = I tracker in movimento non vengono corretti in questa posa.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Pronta
settings-continuous_calibration-status-badge-pose-not_recorded = Non registrata
settings-continuous_calibration-status-badge-pose-disabled = Disattivata
settings-continuous_calibration-status-badge-pose-unknown = Non riconosciuta
settings-continuous_calibration-status-pose-ready = I tracker in movimento possono essere corretti con questa posa.
settings-continuous_calibration-status-pose-not_recorded = Registra questa posa affinché i tracker in movimento possano essere corretti mentre la assumi.
settings-continuous_calibration-status-pose-disabled = Questa posa è disattivata, quindi i tracker in movimento non vengono corretti mentre la assumi.
settings-continuous_calibration-status-pose-unknown = La tua posizione non corrisponde ad alcuna posa, quindi i tracker in movimento non vengono corretti.
settings-continuous_calibration-status-largest_correction = Correzione maggiore
settings-continuous_calibration-status-largest_correction-part = { $part }, dall'ultimo reset.
settings-continuous_calibration-status-largest_correction-none = Nessun tracker è stato corretto dall'ultimo reset.
settings-continuous_calibration-status-largest_correction-off = Nessuna correzione viene applicata quando la calibrazione continua è disattivata.
settings-continuous_calibration-poses_group = Pose rilassate
settings-continuous_calibration-poses_group-description = Stay Aligned deve sapere come riposano le tue gambe in ogni posa in cui giochi. Registra quelle che usi. Vengono usati solo le gambe e il busto; braccia e mani possono stare ovunque.
settings-continuous_calibration-pose-standing = In piedi
settings-continuous_calibration-pose-standing-description = Stai in piedi rilassato con le gambe nella tua postura naturale.
settings-continuous_calibration-pose-sitting = Seduto su una sedia
settings-continuous_calibration-pose-sitting-description = Siediti rilassato su una sedia, con i piedi che toccano il pavimento.
settings-continuous_calibration-pose-flat = Seduto a terra o sdraiato sulla schiena
settings-continuous_calibration-pose-flat-description = Siediti rilassato a terra con le gambe davanti a te.
settings-continuous_calibration-badge-recorded = Registrata
settings-continuous_calibration-badge-not_recorded = Non registrata
settings-continuous_calibration-badge-default = Predefinita
settings-continuous_calibration-record = Registra
settings-continuous_calibration-record_again = Registra di nuovo
settings-continuous_calibration-toggle-record_first = Registra prima questa posa
settings-continuous_calibration-debug-label = Debug
settings-continuous_calibration-debug-description = Includi le tue impostazioni quando segnali problemi con la calibrazione continua.
settings-continuous_calibration-debug-copy-label = Copia le impostazioni negli appunti
settings-continuous_calibration-debug-copy-short = Copia

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Annulla
settings-continuous_calibration-recorder-step-trackers = Tracker
settings-continuous_calibration-recorder-step-full_reset = Reset completo
settings-continuous_calibration-recorder-step-mounting = Calibrazione montaggio
settings-continuous_calibration-recorder-step-feet_mounting = Calibrazione piedi
settings-continuous_calibration-recorder-step-record = Registra posa
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned richiede un tracker su petto, vita o fianchi, oltre a entrambe le cosce ed entrambe le caviglie.
settings-continuous_calibration-recorder-trackers-assign = Assegna tracker
settings-continuous_calibration-recorder-full_reset-intro = Le pose vengono misurate a partire da tracker calibrati, quindi i tuoi tracker richiedono prima un reset completo.
settings-continuous_calibration-recorder-mounting-intro = Le direzioni delle gambe vengono misurate in base a come sono montati i tracker, quindi devono essere calibrati prima.
settings-continuous_calibration-recorder-feet_mounting-intro = Gli angoli dei piedi vengono misurati in base a come sono montati i tracker dei piedi e i piedi hanno una calibrazione dedicata.
settings-continuous_calibration-recorder-arms = Braccia e mani possono stare ovunque.
settings-continuous_calibration-recorder-record-step-0 = 1. Premi "Avvia", quindi assumi la posa.
settings-continuous_calibration-recorder-record-step-1 = 2. Resta fermo. La posa viene salvata non appena tutti i tracker sono immobili.
settings-continuous_calibration-recorder-start = Avvia
settings-continuous_calibration-recorder-start_over = Ricomincia
settings-continuous_calibration-recorder-try_again = Riprova
settings-continuous_calibration-recorder-redo_preparation = Ripeti preparazione
settings-continuous_calibration-recorder-live-hold = Mantieni la posa e tieni fermi i tracker.
settings-continuous_calibration-recorder-live-wrong_pose = Posa errata.
settings-continuous_calibration-recorder-live-detected = Rilevata: { $position }.
settings-continuous_calibration-recorder-live-not_still = Alcuni tracker non sono rimasti fermi.
settings-continuous_calibration-recorder-live-missing = Mancano alcuni tracker.
settings-continuous_calibration-recorder-live-not_calibrated = I tuoi tracker richiedono prima un reset.
settings-continuous_calibration-recorder-part-upper_body = Parte superiore del corpo
settings-continuous_calibration-recorder-state-still = Fermo
settings-continuous_calibration-recorder-state-moving = In movimento

## Keybinds Page
settings-keybinds-description = Modifica i tasti rapidi per le varie scorciatoie
keybind_config-keybind_name = Tasto rapido
keybind_config-keybind_value = Combinazione
keybind_config-keybind_delay = Ritardo (secondi)
settings-keybinds_full-reset = Reset completo
settings-keybinds_yaw-reset = Reset imbardata
settings-keybinds_mounting-reset = Reset montaggio
settings-keybinds_feet-mounting-reset = Reset montaggio piedi
settings-keybinds_pause-tracking = Pausa tracciamento
settings-keybinds_reset-all-button = Ripristina tutto
settings-keybinds-system-managed-description = Il tuo ambiente desktop gestisce autonomamente le scorciatoie globali, quindi devono essere modificate dalle impostazioni di sistema.
settings-keybinds-open-system-settings-button = Apri impostazioni di sistema
settings-keybinds-system-managed-hint = Imposta nelle impostazioni di sistema
settings-keybinds-unsupported-description = I tasti rapidi globali non sono supportati su questa piattaforma.
settings-sidebar-keybinds = Tasti rapidi
settings-keybinds-recorder-modal-title = Assegna tasto rapido per
settings-keybinds-recorder-modal-unbind-button = Dissocia
settings-keybinds-recorder-modal-done-button = Fatto
settings-keybinds-recorder-modal-cancel-button = Annulla
settings-keybinds-recorder-modal-key-enter = Invio
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Già in uso per { $name }
settings-keybinds-click-to-record = Fai clic per registrare la scorciatoia
settings-keybinds-change-shortcut = Fai clic per cambiare scorciatoia
settings-keybinds-reset-single = Ripristina tasto rapido predefinito
settings-reset-single = Ripristina questa impostazione al valore predefinito
settings-keybinds-recorder-hint-recording = Tieni premuti i tasti desiderati, poi rilasciali
settings-keybinds-error-unsupported-key = Questo tasto non può essere usato in una scorciatoia
settings-keybinds-error-add-modifier = Tieni premuto Ctrl, Alt o Super insieme a quel tasto

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Compenetrazione pavimento

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Correzione slittamento
settings-general-fk_settings-leg_tweak-toe_snap = Dita dei piedi piantate
settings-general-fk_settings-leg_tweak-foot_plant = Piedi piantati
settings-general-fk_settings-leg_tweak-skating_correction-amount = Forza fattore di correzione slittamento
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Un valore più alto produrrà una correzione più aggressiva a scapito della precisione durante determinati movimenti.
settings-general-fk_settings-leg_tweak-skating_correction-description = Corregge lo scivolamento dei piedi, ma può ridurre la precisione durante determinati movimenti.
settings-general-fk_settings-leg_tweak-floor_clip-description = Impedisce ai piedi di attraversare il pavimento sollevandoli quando accade.
settings-general-fk_settings-leg_tweak-toe_snap-description = Quando non usi i tracker per i piedi, stima la rotazione dei piedi quando ti alzi sulle punte.
settings-general-fk_settings-leg_tweak-foot_plant-description = Quando non usi i tracker per i piedi, mantiene i piedi paralleli al terreno quando lo toccano.
settings-general-fk_settings-leg_fk = Tracciamento delle gambe
settings-general-fk_settings-knee_separation = Angolo di apertura delle ginocchia
settings-general-fk_settings-knee_separation-description = I valori positivi allontanano le ginocchia, quelli negativi le avvicinano. L’angolo si applica a ciascuna coscia.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Forza calibrazione montaggio piedi
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Forza la calibrazione del posizionamento dei piedi durante la calibrazione del posizionamento del corpo.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Angolo di apertura dei piedi nella calibrazione in posa
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Angolo di rotazione esterna dei piedi presunto durante la calibrazione di posizionamento in posa. Il valore predefinito è 0 gradi.
settings-general-fk_settings-constraints_group = Vincoli
settings-general-fk_settings-enforce_joint_constraints = Limiti scheletrici
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Impedisci ai legamenti di ruotare oltre il loro limite
settings-general-fk_settings-position_group = Tracciamento della posizione
settings-general-fk_settings-ik = Dati di posizione
settings-general-fk_settings-ik-use_position-description = Utilizza i dati di posizione dei tracker che li forniscono per l'IK. Quando attivi questa opzione, assicurati di eseguire un ripristino completo e di ricalibrare nel gioco.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Ripristina assetto HMD
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Ripristina la rotazione verticale del visore VR quando esegui un ripristino completo. Utile quando lo indossi sulla fronte per VTubing o mocap. Non attivare per la VR.
settings-general-fk_settings-arms_mounting_reset_mode = Modalità di ripristino posizionamento braccia
settings-general-fk_settings-arms_mounting_reset_mode-description = Cambia la posa delle braccia prevista per il ripristino del posizionamento.
settings-general-fk_settings-arms_mounting_reset_mode-back = All'indietro
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Prevede che le braccia superiori siano rivolte all'indietro e gli avambracci in avanti. Consigliato per la VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = Posa a T
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Prevede che le braccia siano sollevate lateralmente.
settings-general-fk_settings-arms_mounting_reset_mode-forward = In avanti
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Prevede che le braccia siano sollevate in avanti. Consigliato per il VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Proporzioni dello scheletro
settings-general-fk_settings-skeleton_settings-ratios-description = Regola il comportamento dello scheletro. Dopo aver modificato questi valori potrebbe essere necessario riadattare le tue proporzioni.
settings-general-fk_settings-skeleton_settings-spine_curvature = Curvatura della colonna vertebrale
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Quanto si curva la colonna vertebrale quando ti pieghi invece di rimanere dritta. Usa un valore più basso per movimenti più rigidi o uno più alto per movimenti più flessibili.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Stima i tracker della colonna mancanti dall'alto verso il basso
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Per i tracker della colonna mancanti, quanto fare affidamento sui tracker inferiori invece che su quelli superiori. Usa un valore più basso per un maggiore isolamento dei fianchi o uno più alto per aumentare la stabilità da sdraiati.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Interpola la torsione delle cosce con quella della parte inferiore delle gambe
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Quanto la torsione delle cosce segue quella della parte inferiore delle gambe. Usa un valore più basso per il motion capture o uno più alto per la VR.
settings-general-fk_settings-knee_alignment = Compensazione allineamento gamba inferiore
settings-general-fk_settings-knee_alignment-description = Compensa l'inclinazione della tibia in valgismo o varismo separatamente da in piedi e con ginocchia piegate a 90°. Valori positivi inclinano le caviglie verso l'esterno; negativi verso l'interno.
settings-general-fk_settings-knee_alignment-standing_left = Gamba inferiore sinistra (in piedi)
settings-general-fk_settings-knee_alignment-standing_left-description = Scostamento di rollio della tibia sinistra verso l'esterno (+) o verso l'interno (-) stando in piedi diritti.
settings-general-fk_settings-knee_alignment-standing_right = Gamba inferiore destra (in piedi)
settings-general-fk_settings-knee_alignment-standing_right-description = Scostamento di rollio della tibia destra verso l'esterno (+) o verso l'interno (-) stando in piedi diritti.
settings-general-fk_settings-knee_alignment-bent_left = Gamba inferiore sinistra (piegata a 90°)
settings-general-fk_settings-knee_alignment-bent_left-description = Inclinazione della tibia sinistra verso l'esterno (+) o verso l'interno (-) con il ginocchio piegato a 90° (ad es. da seduti).
settings-general-fk_settings-knee_alignment-bent_right = Gamba inferiore destra (piegata a 90°)
settings-general-fk_settings-knee_alignment-bent_right-description = Inclinazione della tibia destra verso l'esterno (+) o verso l'interno (-) con il ginocchio piegato a 90° (ad es. da seduti).
settings-general-fk_settings-self_localization-title = Modalità Mocap
settings-general-fk_settings-self_localization-description = Stima lo spostamento del corpo quando la posizione della testa non è disponibile. La posizione misurata della testa ha la precedenza. Questa modalità è facoltativa sia per BVH che per VMC.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Azioni dei tracker
settings-general-gesture_control-description = Abilita o disabilita il ripristino toccando un tracker. Il tracker più in alto sul torso viene utilizzato per il ripristino dell'orientamento, il tracker più in alto sulla gamba sinistra viene utilizzato per il ripristino completo e il tracker più in alto sulla gamba destra viene utilizzato per il ripristino del posizionamento. Si deve tener presente che i tocchi devono avvenire entro 0,6 secondi per essere registrati.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] 1 tocco
    *[other] { $amount } tocchi
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 tracker
    [many] { $amount } tracker
    *[other] { $amount } tracker
    }
settings-general-gesture_control-BUTTON = Pulsante
settings-general-gesture_control-TAP = Tocco
settings-general-gesture_control-BOTH = Entrambi
settings-general-gesture_control-column-action = Azione
settings-general-gesture_control-column-tracker = Tracker
settings-general-gesture_control-column-method = Metodo
settings-general-gesture_control-column-taps = Tocchi
settings-general-gesture_control-column-delay = Ritardo
settings-general-gesture_control-yawReset-name = Ripristino imbardata
settings-general-gesture_control-fullReset-name = Ripristino completo
settings-general-gesture_control-mountingReset-name = Calibrazione del posizionamento

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Tracker oltre la soglia di tocco
settings-general-gesture_control-numberTrackersOverThreshold-description = Aumenta questo valore se il rilevamento dei tocchi non funziona. Non aumentarlo oltre il necessario per evitare falsi positivi.

## Appearance settings
settings-interface-appearance = Aspetto
settings-interface-appearance-text_group = Testo
settings-interface-appearance-language_group = Lingua
settings-utils-advanced-developer_group = Sviluppatore
settings-general-interface-dev_mode = Modalità sviluppatore
settings-general-interface-dev_mode-description = Questa modalità è utile se hai bisogno di dati approfonditi o devi interagire in maniera più avanzata con i tracker connessi.
settings-general-interface-theme = Colore di tema
settings-general-interface-theme-description = I colori utilizzati in tutta l'interfaccia.
settings-general-interface-lang = Seleziona la lingua
settings-general-interface-lang-description = Seleziona la lingua che vuoi utilizzare
settings-general-interface-lang-placeholder = Seleziona la lingua da utilizzare

# Keep the font name untranslated
settings-interface-appearance-font = Font della GUI
settings-interface-appearance-font-description = Questo cambia il font utilizzato dall'interfaccia.
settings-interface-appearance-font-placeholder = Font predefinito
settings-interface-appearance-font-os_font = Font di sistema
settings-interface-appearance-font-dangofbt_font = Font predefinito
settings-interface-appearance-font_size = Ridimensionamento del font di base
settings-interface-appearance-font_size-description = Questo influisce sulla dimensione del font dell'intera interfaccia ad eccezione di questo pannello delle impostazioni.

## Notification settings
settings-general-interface-feedback_sound = Suono di feedback
settings-general-interface-feedback_sound-description = Questa opzione riprodurrà un suono quando viene effettuato un ripristino
settings-general-interface-feedback_sound-volume = Volume del suono di feedback
settings-general-interface-feedback_sound-volume-description = Il volume del suono di ripristino.
settings-general-interface-connected_trackers_warning = Avviso di tracker connessi
settings-general-interface-connected_trackers_warning-description = Questa opzione mostrerà un pop-up ogni volta che proverai a uscire da { -app-name } mentre uno o più tracker sono connessi. Ciò ti ricorderà di spegnere i tuoi tracker quando hai finito per preservarne la durata della batteria.

## Behavior settings
settings-interface-behavior = Comportamento
settings-interface-notifications = Notifiche
settings-interface-behavior-desktop_group = Desktop
settings-interface-behavior-input_group = Input
settings-interface-behavior-privacy_group = Privacy
settings-general-interface-use_tray = Riduci a icona nella barra delle applicazioni
settings-general-interface-use_tray-description = Ti consente di chiudere la finestra senza chiudere il server { -app-name } in modo da poter continuare a usarlo senza che la GUI ti infastidisca.
settings-general-interface-discord_presence = Condividi attività su Discord
settings-general-interface-discord_presence-description = Dice al tuo client di Discord che stai utilizzando { -app-name } insieme al numero di tracker IMU che stai utilizzando.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Sta usando { -app-name }
    [one] Sta usando 1 tracker
    *[other] Sta usando { $amount } tracker
    }
settings-interface-behavior-error_tracking = Raccolta degli errori tramite Sentry.io
settings-interface-behavior-error_tracking-label = Invia errori agli sviluppatori
settings-interface-behavior-error_tracking-summary = Condividi segnalazioni di errore e dati diagnostici per individuare e risolvere i bug.
settings-interface-behavior-error_tracking-unconfigured = Non è configurato alcun endpoint per la segnalazione degli errori. Le segnalazioni non vengono inviate al server di SlimeVR né ad alcun server esterno.
settings-interface-behavior-error_tracking-no_personal_data = <b>Non raccogliamo informazioni personali</b> come il tuo indirizzo IP o le credenziali della rete wireless. { -app-name } tiene alla tua privacy!
settings-interface-behavior-error_tracking-collects = Per offrire la migliore esperienza utente, raccogliamo:
settings-interface-behavior-error_tracking-collects-errors = Segnalazioni di errore e metriche sulle prestazioni
settings-interface-behavior-error_tracking-collects-system = Informazioni sul sistema operativo e sull'hardware dei tracker
settings-interface-behavior-error_tracking-collects-recordings = Registrazioni dell'interfaccia di { -app-name } (i campi di testo sono nascosti)
settings-interface-behavior-error_tracking-collects-usage = Quali funzionalità utilizzi
settings-interface-behavior-error_tracking-collects-proportions = Le tue proporzioni corporee, per aiutarci a migliorare le proporzioni automatiche
settings-interface-behavior-error_tracking-footer = Questi dati sono associati a un ID casuale, non alla tua identità, e ci aiutano a individuare bug e problemi con { -app-name }. Vengono raccolti tramite Sentry.io.
settings-interface-behavior-error_tracking-details = Cosa raccogliamo
settings-interface-behavior-bvh_directory = Cartella in cui salvare le registrazioni BVH
settings-interface-behavior-bvh_directory-description = Lascia il campo vuoto per scegliere un file ogni volta. Le modifiche si applicano dalla prossima registrazione.
settings-interface-behavior-bvh_directory-label = Cartella per le registrazioni BVH
settings-interface-behavior-bvh_directory-browse = Scegli cartella…
settings-interface-behavior-bvh_directory-clear = Cancella
settings-interface-behavior-bvh_directory-placeholder = Chiedi ogni volta dove salvare
settings-interface-behavior-skeleton_mesh = Stile anteprima scheletro
settings-interface-behavior-skeleton_mesh-description = Disegna l'anteprima del corpo con forme 3D solide invece di semplici linee. Disattiva questa opzione sui dispositivi meno potenti.
settings-interface-behavior-skeleton_mesh-label = Usa forme 3D
settings-interface-behavior-skeleton_mesh-lines = Linee
settings-interface-behavior-skeleton_mesh-mesh = Forme 3D
settings-interface-behavior-controller_nav = Navigazione con controller di gioco
settings-interface-behavior-controller_nav-description = Sposta il focus nell'interfaccia con un controller di gioco: il D-pad o la levetta sinistra spostano la selezione tra i controlli, A attiva, B torna indietro, solo mentre è collegato un controller. Tenendo premuto Ctrl o Alt con i tasti freccia il focus si sposta sempre allo stesso modo.

## Serial settings
settings-serial = Console Seriale

# This cares about multilines
settings-serial-description = Questo è un feed di informazioni in tempo reale per la comunicazione seriale.
    Può essere utile se ti serve capire se il firmware sta avendo problemi.
settings-serial-connection_lost = Connessione seriale persa. Riconnessione in corso...
settings-serial-busy = La porta è in uso per un aggiornamento firmware; la console riprenderà al termine
settings-serial-opening = Apertura della porta seriale...
settings-serial-open_failed = Impossibile aprire la porta seriale. Verifica che nessun altro programma la stia utilizzando e di disporre delle autorizzazioni di accesso.
settings-serial-no_port = Nessun dispositivo seriale selezionato
settings-serial-reboot = Riavvia
settings-serial-factory_reset = Ripristino delle impostazioni di fabbrica

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Attenzione:</b> Questa azione ripristinerà il tracker alle impostazioni di fabbrica.
    Ciò significa che le impostazioni Wi-Fi e di calibrazione <b>andranno tutte perse!</b>
settings-serial-factory_reset-warning-ok = Capisco cosa sto facendo
settings-serial-factory_reset-warning-cancel = Annulla
settings-serial-serial_select = Seleziona una porta seriale
settings-serial-get_wifi_scan = Elenca WiFi Network
settings-serial-enter_pairing = Avvia abbinamento
settings-serial-exit_pairing = Esci dall'abbinamento
settings-serial-calibrate = Calibra
settings-serial-six_side_calibrate = Calibrazione a 6 lati
settings-serial-dfu = Entra in DFU
settings-serial-meow = Miao!
settings-serial-save_logs = Salva su file
settings-serial-send_command = Invia
settings-serial-send_command-placeholder = Comando...
settings-serial-history = Command history
settings-serial-disconnect = Disconnetti
settings-serial-connect = Connetti
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Attenzione:</b> l'esecuzione di comandi seriali può causare perdita di dati o rendere inutilizzabili i tracker.
settings-serial-send_command-warning-ok = Capisco cosa sto facendo
settings-serial-send_command-warning-cancel = Annulla
settings-serial-search = Cerca nell'output
settings-serial-commands = Comandi
settings-serial-module = Modulo
settings-serial-module-all = Tutti i moduli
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
settings-logs = Log
settings-logs-description = Segui i log in tempo reale. Quando chiedi supporto, esportali e allega il file .zip al tuo messaggio.
settings-logs-tab-live = In tempo reale
settings-logs-tab-files = File ({ $count })
settings-logs-copy = Copia righe visualizzate
settings-logs-export_all = Esporta tutti i log (.zip)
settings-logs-export-title = Esporta log
settings-logs-export-all = Tutti i file di log (.zip)
settings-logs-export-all-description = Tutti i file di log, per le segnalazioni di bug
settings-logs-export-source = Solo file di { $source } (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Esporta 1 file selezionato (.zip)
    *[other] Esporta { $count } file selezionati (.zip)
    }
settings-logs-sources = Sorgenti
settings-logs-module = Modulo
settings-logs-module-all = Tutti i moduli
settings-logs-source-all = Tutte
settings-logs-source-dangofbt_server = Server
settings-logs-source-gui = GUI
settings-logs-source-openvr_driver = Driver OpenVR
settings-logs-source-bindings_provider = Scorciatoie SteamVR
settings-logs-level = Livello
settings-logs-level-debug = Debug
settings-logs-level-info = Info
settings-logs-level-warn = Avviso
settings-logs-level-error = Errore
settings-logs-logger = Logger
settings-logs-logger-all = Tutti
settings-logs-search = Cerca nei messaggi
settings-logs-filters = Filtri
settings-logs-details-show = Mostra dettagli
settings-logs-details-hide = Nascondi dettagli
settings-logs-new_lines =
    { $count ->
    [one] 1 nuova riga
    *[other] { $count } nuove righe
    }
settings-logs-status-live = In tempo reale
settings-logs-status-paused = In pausa
settings-logs-status-file = File
settings-logs-lines =
    { $total ->
    [one] 1 riga
    *[other] { $total } righe
    }
settings-logs-lines-filtered = { $shown } di { $total } righe
settings-logs-pause = Pausa
settings-logs-resume = Riprendi
settings-logs-clear = Pulisci vista
settings-logs-open_folder = Apri cartella dei log
settings-logs-back = Torna ai file
settings-logs-viewing = Visualizzazione di { $name }
settings-logs-files-empty = Nessun file di log disponibile.
settings-logs-files-current = attuale
settings-logs-files-part = Parte { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 file
    *[other] { $count } file
    }
settings-logs-files-view = Visualizza
settings-logs-files-save = Salva
settings-logs-order-oldest_first = Meno recenti prima
settings-logs-order-newest_first = Più recenti prima
settings-logs-jump_latest = Vai ai più recenti

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = Nel menu Azione di VRChat, attiva OSC > Abilitato. Puoi ricevere le informazioni sull'avatar anche quando SteamVR gestisce il tracciamento.
settings-osc-vrchat-output_group = Output
settings-osc-vrchat-network_group = Rete
settings-osc-vrchat-enable = Tracker OSC
settings-osc-vrchat-enable-description = Invia la posizione e l'orientamento dei tracker a VRChat tramite OSC. Attiva questa opzione se usi VRChat in modalità autonoma.
settings-osc-vrchat-avatar = Ricevi informazioni sull'avatar
settings-osc-vrchat-avatar-description = L'altezza del visore e la distanza tra i polsi si ricavano dai dati di tracciamento, non dallo scheletro dell'avatar.
settings-osc-vrchat-avatar-id = ID dell'avatar
settings-osc-vrchat-eye-height = Altezza degli occhi dell'avatar (in scala)
settings-osc-vrchat-headset-height = Altezza del visore (spazio di tracciamento)
settings-osc-vrchat-wrist-distance = Distanza tra i polsi
settings-osc-vrchat-wrist-hint = Nella sezione Tracciamento e IK delle impostazioni di VRChat, consenti la condivisione tramite OSC dei dati di tracciamento della testa e dei polsi.
settings-osc-vrchat-waiting = Nessun dato ancora ricevuto
settings-driver-tracker-output = Invia i dati dei tracker a SteamVR
settings-driver-tracker-output-description = Se disattivi questa opzione, continuerai a ricevere i dati del visore e dei controller.
settings-routing-dual-title = Due uscite per i tracker
settings-routing-dual-auto = L'instradamento automatico dà la priorità a SteamVR. In modalità manuale, se invii i dati della stessa parte del corpo tramite entrambe le connessioni, in VRChat potrebbero comparire tracker duplicati.
settings-routing-dual-overlap = Entrambe le uscite sono configurate per inviare i dati delle stesse parti del corpo. VRChat potrebbe mostrare due gruppi di tracker.
settings-routing-only-driver = Usa solo SteamVR
settings-routing-only-osc = Usa solo OSC
settings-routing-keep-both = Mantieni entrambe le uscite
settings-osc-vrchat-network = Porte di rete
settings-osc-vrchat-network-port_in =
    .label = Porta in ingresso
    .placeholder = Porta in ingresso (predefinito: 9002)
settings-osc-vrchat-network-port_out =
    .label = Porta in uscita
    .placeholder = Porta in uscita (predefinito: 9000)
settings-osc-vrchat-network-address = Indirizzo di rete
settings-osc-vrchat-network-address-description-v1 = Scegli a quale indirizzo inviare i dati. Può essere lasciato come predefinito per utilizzo con VRChat.
settings-osc-vrchat-network-address-placeholder = Indirizzo IP VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = Stato
settings-osc-vrchat-status-input = Input
settings-osc-vrchat-status-tracking = Dati di tracciamento
settings-osc-vrchat-status-output = Output
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Non in ascolto
settings-osc-vrchat-status-input-listening = In ascolto sulla porta {$port}
settings-osc-vrchat-status-input-last-data = Ultimi dati da VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = Nessun dato ancora ricevuto da VRChat.
settings-osc-vrchat-status-tracking-received = Ultima posa ricevuta: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat è connesso, ma non sta inviando i dati di tracciamento di testa e polsi. Attiva l'opzione dei dati di tracciamento OSC nelle impostazioni di VRChat. <OscTrackingLink>Scopri come attivarla.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = In attesa che VRChat si connetta.
settings-osc-vrchat-status-output-idle = Nessuna destinazione
settings-osc-vrchat-status-output-waiting = Destinazione {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Invio a {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Destinazione {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Ultimo frame inviato: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Nessun frame ancora inviato.
settings-osc-vrchat-status-source-manual = manuale
settings-osc-vrchat-status-source-auto = rilevamento automatico
settings-osc-vrchat-status-oscquery-disabled = OSCQuery disattivato
settings-osc-vrchat-status-oscquery-advertising = In annuncio sulla porta {$port}
settings-osc-vrchat-status-oscquery-searching = Nessun client VRChat trovato finora.
settings-osc-vrchat-status-oscquery-manual = Sono in uso le impostazioni di rete manuali.
settings-osc-vrchat-status-oscquery-discovered-title = Client VRChat rilevati:
settings-osc-vrchat-status-oscquery-switch = Cambia
settings-osc-vrchat-status-oscquery-active = Attivo
settings-osc-vrchat-status-network-mode = Modalità di rete
settings-osc-vrchat-status-network-mode-auto = Automatica
settings-osc-vrchat-status-network-mode-manual = Manuale
settings-osc-vrchat-status-network-mode-manual_only = Utilizzato solo quando la modalità di rete è manuale.
settings-osc-vrchat-status-network-mode-description = La modalità automatica rileva VRChat tramite OSCQuery. La modalità manuale utilizza l'indirizzo e le porte configurate.
settings-osc-vrchat-status-network-manual-description = Configura manualmente la porta di input locale e la destinazione OSC di VRChat.
settings-osc-vrchat-status-badge-idle = Inattivo
settings-osc-vrchat-status-badge-listening = In ascolto
settings-osc-vrchat-status-badge-ready = Pronto
settings-osc-vrchat-status-badge-found = Trovato
settings-osc-vrchat-status-badge-searching = Ricerca in corso
settings-osc-vrchat-status-badge-disabled = Disabilitato
settings-osc-vrchat-status-badge-error = Errore
settings-osc-vrchat-status-badge-received = Ricevuto
settings-osc-vrchat-status-badge-not-sent = Non inviato
settings-osc-vrchat-status-badge-unknown = Sconosciuto

## VMC OSC settings
settings-osc-vmc = Cattura movimento virtuale (VMC)
settings-osc-vmc-description = Cambia impostazioni legate al protocollo VMC (Virtual Motion Capture) per inviare dati dello scheletro di { -app-name } e ricevere dati dello scheletro da altre applicazioni.
settings-mocap-position_group = Posizione nel mocap
settings-mocap-bvh_group = Registrazione BVH
settings-osc-vmc-output_group = Streaming VMC
settings-osc-vmc-network_group = Rete
settings-osc-vmc-enable = Attiva VMC
settings-osc-vmc-enable-description = Attiva o disattiva l'invio e la ricezione dei dati
settings-osc-vmc-network = Porte di rete
settings-osc-vmc-network-description = Impostare le porte di rete per ascoltare e inviare dati a VMC
settings-osc-vmc-network-port_in =
    .label = Porta in ingresso
    .placeholder = Porta in ingresso (predefinita: 39540)
settings-osc-vmc-network-port_out =
    .label = Porta in uscita
    .placeholder = Porta in uscita (predefinita: 39539)
settings-osc-vmc-network-address = Indirizzo di rete
settings-osc-vmc-network-address-description = Scegli l'indirizzo di rete a cui inviare i dati
settings-osc-vmc-network-address-placeholder = Indirizzo IPv4
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = Modello VRM
settings-osc-vmc-vrm-description = Carica un modello VRM o GLB per usare le proporzioni del suo scheletro in VMC.
settings-osc-vmc-vrm-untitled_model = Modello senza titolo
settings-osc-vmc-vrm-file_select = Trascina qui un modello da usare, o <u>sfoglia</u>
settings-osc-vmc-anchor_hip = Ancoraggio sul bacino
settings-osc-vmc-anchor_hip-description = Mantiene fermo il bacino durante le dirette da seduti. Disattiva questa opzione per far seguire al bacino i tuoi movimenti.
settings-osc-vmc-mirror_tracking = Tracciamento speculare
settings-osc-vmc-mirror_tracking-description = Specchia il tracciamento orizzontalmente.
settings-osc-vmc-status-input = Ingresso
settings-osc-vmc-status-output = Uscita
settings-osc-vmc-status-vrm = Modello VRM
settings-osc-vmc-status-input-idle = Non in ascolto
settings-osc-vmc-status-input-listening = In ascolto sulla porta {$port}
settings-osc-vmc-status-input-last-data = Ultimi dati ricevuti: {$elapsed}.
settings-osc-vmc-status-input-no-data = Nessun dato ancora ricevuto.
settings-osc-vmc-status-output-idle = Nessuna destinazione
settings-osc-vmc-status-output-waiting = Destinazione {$address}:{$port}, nessun frame ancora inviato
settings-osc-vmc-status-output-sending = Invio a {$address}:{$port}
settings-osc-vmc-status-output-target = Destinazione {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Ultimo frame inviato: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Nessun frame ancora inviato.
settings-osc-vmc-status-vrm-none = Nessun modello caricato, vengono usati gli offset delle ossa stimati.
settings-osc-vmc-status-vrm-loaded = Modello caricato, vengono usati gli offset delle sue ossa.
settings-osc-vmc-status-title = Stato
settings-osc-vmc-status-badge-idle = Inattivo
settings-osc-vmc-status-badge-listening = In ascolto
settings-osc-vmc-status-badge-ready = Pronto
settings-osc-vmc-status-badge-disabled = Disabilitato
settings-osc-vmc-status-badge-error = Errore

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Le porte di ingresso e uscita non possono essere uguali!
settings-osc-common-network-port_banned_error = La porta { $port } non può essere utilizzata!

## Advanced settings
settings-utils-advanced = Avanzato
settings-utils-advanced-danger_zone = Zona pericolosa
settings-utils-advanced-danger_zone-description = Queste azioni eliminano le tue impostazioni e non possono essere annullate.
settings-utils-advanced-reset-gui = Ripristina impostazioni della GUI
settings-utils-advanced-reset-gui-description = Ripristina le impostazioni predefinite per l'interfaccia.
settings-utils-advanced-reset-gui-label = Ripristina GUI
settings-utils-advanced-reset-server = Reimpostare le impostazioni di tracciamento
settings-utils-advanced-reset-server-description = Torna ai profili predefiniti e ripristina le relative impostazioni di tracciamento predefinite.
settings-utils-advanced-reset-server-label = Ripristina il tracciamento
settings-utils-advanced-reset-all = Ripristina tutte le impostazioni
settings-utils-advanced-reset-all-description = Ripristina le impostazioni predefinite dell'interfaccia e torna ai profili predefiniti con le relative impostazioni di tracciamento predefinite.
settings-utils-advanced-reset-all-label = Ripristina tutto
settings-utils-advanced-reset_warning = <b>Attenzione:</b> Questa operazione ripristinerà { $type ->
    [gui] le impostazioni dell'interfaccia
    [server] le impostazioni di tracciamento
    *[all] tutte le tue impostazioni
    } ai valori predefiniti.{ $type ->
    [gui] {""}
    *[other] {" "}Verrai riportato alle impostazioni e ai profili utente predefiniti.
    }
    Sei sicuro di voler procedere?
settings-utils-advanced-reset_warning-reset = Ripristina impostazioni
settings-utils-advanced-reset_warning-cancel = Annulla
settings-utils-advanced-folders_group = Cartelle
settings-utils-advanced-open_data-v1 = Cartella di configurazione
settings-utils-advanced-open_data-description-v1 = Apri la cartella di configurazione di { -app-name } in Esplora Risorse, contenente la configurazione
settings-utils-advanced-open_data-label = Apri cartella
settings-utils-advanced-open_logs = Cartella dei Log
settings-utils-advanced-open_logs-description = Apri la cartella dei log di { -app-name } in Esplora Risorse, contenente i log dell'app
settings-utils-advanced-open_logs-label = Apri cartella

## Home Screen
settings-home-list-layout = Layout elenco tracker
settings-home-list-layout-desc = Seleziona uno dei layout disponibili per la schermata principale
settings-home-list-layout-grid = Griglia
settings-home-list-layout-table = Tabella
settings-home-table_columns = Colonne della tabella
settings-home-table_columns-desc = Scegli quali colonne mostrare nella tabella dei tracker
settings-home-table_columns-move_up = Sposta { $column } a sinistra
settings-home-table_columns-move_down = Sposta { $column } a destra
settings-home-display_group = Visualizzazione
settings-home-tracker_display = Informazioni tracker
settings-home-tracker_display-desc = Scegli quali dettagli aggiuntivi mostrare sui tracker
settings-home-tracker_display-battery_runtime_estimate = Autonomia stimata della batteria
settings-home-tracker_display-battery_voltage = Tensione della batteria
settings-home-tracker_display-numeric_signal = Intensità del segnale numerica
settings-home-tracker_display-status_details = Dettagli sullo stato del tracker
settings-home-sidebar = Mostra pannello destro
settings-home-sidebar-desc = Mostra il pannello della lista di controllo tracciamento e dell’anteprima dello scheletro 3D nella schermata iniziale desktop.
settings-home-sidebar_layout = Layout del pannello destro
settings-home-sidebar_layout-desc = Scegli se la checklist e l'anteprima 3D dividono il pannello a metà o lo riempiono una alla volta.
settings-home-sidebar_layout-split = Diviso (50/50)
settings-home-sidebar_layout-full = Pannello intero (espandi attivo)
settings-home-preview_height = Mostra altezza nell'anteprima 3D
settings-home-preview_height-desc = Mostra il badge dell'altezza stimata o misurata in alto a sinistra nell'anteprima dello scheletro 3D.

## Tracking Checklist
settings-tracking_checklist-active_steps = Passaggi attivi
settings-tracking_checklist-active_steps-desc = Scegli quali passaggi appaiono nella checklist di tracciamento. Disattivare un passaggio lo nasconde finché non lo riattivi, a differenza di Ignora, che vale solo per la sessione corrente.

## Setup/onboarding menu
onboarding-skip = Salta la configurazione
onboarding-continue = Continua
onboarding-previous_step = Passaggio precedente
onboarding-setup_warning = <b>Attenzione:</b> La configurazione è necessaria per un buon tracciamento,
    è richiesta se è la prima volta che usi { -app-name }.
onboarding-setup_warning-skip = Salta la configurazione
onboarding-setup_warning-cancel = Continua la configurazione

## Quiz
onboarding-quiz_continue = Continua
onboarding-quiz_back = Indietro
onboarding-quiz-slimeset-title = Che tipo di tracker stai collegando?
onboarding-quiz-slimeset-official-sets = Tracker SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = Tracker di terze parti o fai-da-te
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 e V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Tracker basato su Wi-Fi
onboarding-quiz-slimeset-answer-dongle = Tracker basato su dongle
onboarding-quiz-usage-title = Per cosa usi i tuoi tracker?
onboarding-quiz-usage-description = Se prevedi di usare { -app-name } per più scopi, potrai modificare le relative impostazioni in seguito.
onboarding-quiz-usage-answer-VRC = Gaming VR (es. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Mocap e VTubing
onboarding-quiz-runtime-title = Esegui i giochi tramite SteamVR o direttamente sul visore (standalone)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Standalone
onboarding-quiz-mocap_preferences-title = Preferenze Mocap
onboarding-quiz-mocap_preferences-desc = Specifica come intendi usare { -app-name } per mocap o VTubing
onboarding-quiz-mocap_preferences-playspace-title = Qual è il tuo spazio di gioco?
onboarding-quiz-mocap_preferences-playspace-desc = Se sei in piedi, { -app-name } proverà a tracciare la camminata invece di ancorarti in un punto.
onboarding-quiz-mocap_preferences-playspace-sitting = Seduto
onboarding-quiz-mocap_preferences-playspace-standing = In piedi
onboarding-quiz-mocap_preferences-vrm_model-title = Hai un modello VRM? (Opzionale)
onboarding-quiz-mocap_preferences-vrm_model-desc = Caricare un modello VRM migliorerà la qualità del tracciamento e la compatibilità con le applicazioni che usano VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Indossi un tracker o un visore VR sulla testa?
onboarding-quiz-mocap_preferences-head_tracker-yes = Sì
onboarding-quiz-mocap_preferences-head_tracker-no = No
onboarding-quiz-mocap_preferences-head_tracker_location-title = Dove si trova il tracker sulla testa?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Fronte
onboarding-quiz-mocap_preferences-head_tracker_location-face = Viso

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Indietro
onboarding-wifi_creds-v2 = Tracker tramite Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = La maggior parte dei tracker (come i modelli SlimeVR 1.0, 1.1 e 1.2) usa il Wi-Fi per connettersi al server.
    Usa le credenziali della rete Wi-Fi a cui è attualmente connesso il tuo dispositivo.
onboarding-wifi_creds-continue = Continua con il Wi-Fi
onboarding-wifi_creds-submit = Conferma!
onboarding-wifi_creds-retry = Riprova
onboarding-wifi_creds-ssid-label = SSID
onboarding-wifi_creds-ssid =
    .placeholder = Enter SSID
onboarding-wifi_creds-ssid-required = È richiesto il nome Wi-Fi
onboarding-wifi_creds-ssid-scan =
    .placeholder = Seleziona rete Wi-Fi
onboarding-wifi_creds-network_band_tip = I tracker possono usare solo reti Wi-Fi a 2,4 GHz. Se la tua rete non compare nell'elenco, assicurati che la banda a 2,4 GHz sia attiva sul router.
onboarding-wifi_creds-scan_idle = Collega un tracker via USB per cercare le reti Wi-Fi nelle vicinanze.
onboarding-wifi_creds-scanning = Ricerca delle reti Wi-Fi in corso...
onboarding-wifi_creds-scan_unsupported = La scansione Wi-Fi non è ancora supportata dal firmware di questo tracker. Inserisci manualmente il nome della rete.
onboarding-wifi_creds-scan_failed = Scansione Wi-Fi non riuscita sul tracker.
onboarding-wifi_creds-scan_error_no_device = Impossibile trovare un tracker via USB per cercare le reti Wi-Fi.
onboarding-wifi_creds-scan_error_no_logs = Impossibile leggere i log seriali dal tracker durante la scansione Wi-Fi.
onboarding-wifi_creds-rescan = Ripeti scansione
onboarding-wifi_creds-enter_manually = Non vedi la tua rete? Inseriscila manualmente
onboarding-wifi_creds-use_scanned = Scegli invece tra le reti rilevate
onboarding-wifi_creds-password =
    .label = Password
    .placeholder = Inserisci la password del Wi-Fi
onboarding-wifi_creds-dongle-title = Tracker tramite dongle
onboarding-wifi_creds-dongle-description = Se i tuoi tracker includono un dongle, collegalo al dispositivo e sei pronto a partire!
onboarding-wifi_creds-dongle-wip = Questa sezione è in fase di sviluppo. Presto sarà disponibile una pagina dedicata per gestire i tracker che si collegano tramite dongle.
onboarding-wifi_creds-dongle-continue = Continua con un dongle
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Regole di accesso hardware udev non trovate
install-info_udev-rules_warning = Le regole di accesso tramite udev sono necessarie per accedere alla console seriale e per la connessione tramite dongle. Incolla il seguente comando nel terminale per aggiungere le regole udev.
install-info_udev-rules_modal_button = Chiudi
install-info_udev-rules_modal-dont-show-again_checkbox = Non mostrare più

## Setup start
onboarding-home = Benvenuti a { -app-name }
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
onboarding-home-start = Prepariamoci!

## Tracker connection setup
onboarding-connect_tracker-title = Connetti i tracker
onboarding-connect_tracker-description = Inserisci qui sotto la tua rete Wi-Fi e invia una sola volta. Ogni tracker che collegherai via USB, ora o in seguito, userà automaticamente queste credenziali.
onboarding-connect_tracker-learn_more = Scopri di più
onboarding-connect_tracker-issue-serial = Sto avendo problemi nel connettermi!
onboarding-connect_tracker-usb = Tracker USB
onboarding-connect_tracker-tracker_mac_name = Tracker Wi-Fi ({ $suffix })
onboarding-connect_tracker-tracker_port_name = Tracker USB ({ $port })
onboarding-connect_tracker-network_profile-ignore = Ho configurato il firewall e so cosa sto facendo
onboarding-connect_tracker-waiting_first_title = In attesa del primo tracker
onboarding-connect_tracker-waiting_first_desc = Collegane uno via USB per iniziare.
onboarding-connect_tracker-scan_results_title = Seleziona rete e inserisci password
onboarding-connect_tracker-scan_results_desc = Inserisci le tue credenziali Wi-Fi a sinistra per collegare i tracker.
onboarding-connect_tracker-all_caught_up = Tutto pronto. Puoi collegarne altri in qualsiasi momento
onboarding-connect_tracker-shake_tip = Non sai quale tracker è quale? Scuoti un tracker per vederlo illuminarsi nell'elenco.
onboarding-connect_tracker-close = Chiudi
onboarding-connect_tracker-connection_status-serial_init = Connessione al dispositivo seriale in corso
onboarding-connect_tracker-connection_status-obtaining_mac_address = Acquisizione dell'indirizzo MAC del tracker
onboarding-connect_tracker-connection_status-provisioning = Invio credenziali Wi-Fi in corso
onboarding-connect_tracker-connection_status-connecting = Tentativo di connessione al Wi-Fi in corso
onboarding-connect_tracker-connection_status-looking_for_server = Ricerca del server in corso
onboarding-connect_tracker-connection_status-connection_error = Impossibile connettersi al Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Impossibile trovare il server
onboarding-connect_tracker-connection_status-done = Connesso al server
onboarding-connect_tracker-connection_status-no_serial_log = Impossibile ottenere log dal tracker
onboarding-connect_tracker-connection_status-no_serial_device_found = Impossibile trovare un tracker tramite USB
onboarding-connect_tracker-connection_error-desc = Assicurati che il nome SSID e la password del Wi-Fi siano inseriti correttamente e che la rete a 2,4 GHz sia attiva.
onboarding-connect_tracker-could_not_find_server-desc = Il tracker si è connesso al Wi-Fi, ma non è riuscito a trovare il server { -app-name } sulla rete locale. Controlla le impostazioni del firewall.
onboarding-connect_serial-error-modal-no_serial_log = Il tracker è acceso?
onboarding-connect_serial-error-modal-no_serial_log-desc = Assicurati che il tracker sia acceso e connesso al computer

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Nessun Tracker connesso
    [one] 1 tracker connesso
    *[other] { $amount } tracker connessi
    }
onboarding-connect_tracker-setting_up = Configurazione ({ $amount })
onboarding-connect_tracker-next = Ho collegato tutti i miei tracker

## Tracker assignment setup
onboarding-assign_trackers-title = Assegna i tracker
onboarding-assign_trackers-description = Scegliamo quale tracker va dove. Clicca su una posizione in cui desideri posizionare un tracker.
onboarding-assign_trackers-drag_description = Clicca su una parte del corpo per assegnarle un tracker. Trascinalo in uno spazio libero per spostarlo o su un altro tracker per scambiarli.
onboarding-assign_trackers-reset_assignments = Ripristina tutte le assegnazioni

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } di 1 tracker assegnato
    *[other] { $assigned } di { $trackers } tracker assegnati
    }
onboarding-assign_trackers-all_assigned-title = Tutti i tracker assegnati!
onboarding-assign_trackers-all_assigned-description = Sei pronto per passare al passaggio successivo
onboarding-assign_trackers-no_trackers-title = Nessun tracker connesso
onboarding-assign_trackers-no_trackers-description = Collega un tracker per iniziare ad assegnarlo a una parte del corpo
onboarding-assign_trackers-no_trackers-connect = Collega tracker
onboarding-assign_trackers-show_all = Mostra tutte le parti del corpo
onboarding-assign_trackers-show_all-short = Mostra tutte le parti
onboarding-assign_trackers-tap_modal-title = Tocca per assegnare
onboarding-assign_trackers-tap_modal-description = Tocca due volte il tracker che vuoi assegnare oppure premi una volta il suo pulsante. In alternativa, puoi trascinare un tracker dall'elenco.
onboarding-assign_trackers-tap_modal-cancel = Annulla
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] 1 tracker rimasto da assegnare
    *[other] { $remaining } tracker rimasti da assegnare
    }
onboarding-assign_trackers-mobile-idle_hint = Tocca un punto sul corpo oppure apri l'elenco qui sotto
onboarding-assign_trackers-mobile-idle_hint-open = Scegli un tracker, poi tocca il punto corrispondente sul corpo
onboarding-assign_trackers-mobile-choose_tracker = Scegli un tracker per { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Oppure toccalo due volte sul tuo corpo
onboarding-assign_trackers-mobile-choose_tracker-current = Attualmente { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Scegli una posizione per { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Tocca un punto sul corpo qui sopra
onboarding-assign_trackers-mobile-unassign = Rimuovi assegnazione { $part }
onboarding-assign_trackers-role-controller = Controller
onboarding-assign_trackers-role-fallback = Ripiego
onboarding-assign_trackers-tab-body = Corpo
onboarding-assign_trackers-tab-fingers = Dita
onboarding-assign_trackers-tab-toes = Dita dei piedi
onboarding-assign_trackers-side-right = Destra
onboarding-assign_trackers-side-left = Sinistra

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Lato del corpo

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Inverti interfaccia
onboarding-assign_trackers-finger-thumb = Pollice
onboarding-assign_trackers-finger-index = Indice
onboarding-assign_trackers-finger-middle = Medio
onboarding-assign_trackers-finger-ring = Anulare
onboarding-assign_trackers-finger-little = Mignolo
onboarding-assign_trackers-toes-middle = Dita centrali del piede
onboarding-assign_trackers-toe-big = Alluce
onboarding-assign_trackers-toe-index = Secondo dito del piede
onboarding-assign_trackers-toe-middle = Terzo dito del piede
onboarding-assign_trackers-toe-ring = Quarto dito del piede
onboarding-assign_trackers-toe-little = Mignolo del piede
onboarding-assign_trackers-joint-distal = Distale
onboarding-assign_trackers-joint-intermediate = Mediale
onboarding-assign_trackers-joint-proximal = Prossimale
onboarding-assign_trackers-joint-metacarpal = Metacarpale

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part } è assegnato, ma è necessario assegnare anche { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } richiede ancora un tracker
    *[other] { $parts } richiedono ancora dei tracker
    }

## Tracker mounting method choose
onboarding-choose_mounting = Quale metodo di calibrazione del posizionamento vuoi usare?

# Multiline text
onboarding-choose_mounting-description = L'orientamento di posizionamento corregge la posizione dei tracker sul corpo.

## Mounting method
mounting_method_modal-title = Come vuoi calibrare i tuoi tracker?
mounting_method_modal-description = L'orientamento di montaggio corregge il posizionamento dei tracker sul corpo. Puoi modificarlo in seguito nelle impostazioni.

# Italicized text
mounting_method-preparation = Prima della calibrazione con passo o posa, mettiti in piedi con la schiena dritta ed esegui un ripristino completo.
mounting_method-recommended = Consigliato
mounting_method-select = Seleziona
mounting_method-step = Montaggio con passo
mounting_method-step-description = Inizia con un passo avanti. La modalità guidata può chiederti di eseguire altri movimenti.
mounting_method-step-needs_positional_head = Richiede un visore o un tracker con tracciamento posizionale.
mounting_method-pose = Montaggio con posa
mounting_method-pose-description = Mantieni una posa da sci per calibrare i tuoi tracker.
mounting_method-manual = Montaggio manuale
mounting_method-manual-description = Scegli manualmente l'orientamento di montaggio per ciascun tracker.

## Tracker step mounting setup
onboarding-step_mounting-title = Calibrazione montaggio con passo
onboarding-step_mounting-description = Affinché i tracker funzionino, dobbiamo assegnare loro un orientamento di montaggio per allinearli al montaggio fisico.
onboarding-step_mounting-step-title = Calibrazione montaggio con passo
onboarding-step_mounting-step-0 = 1. Premi il pulsante "Calibrazione montaggio".
onboarding-step_mounting-step-1 = 2. Fai un passo dritto in avanti con il piede sinistro, poi porta il destro alla stessa altezza. Resta in posizione eretta, con i piedi alla larghezza dei fianchi e le braccia lungo i fianchi. Non muoverti.

## Step mounting calibration
step_mounting-title = Calibrazione montaggio con passo

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Fai un passo dritto in avanti con il piede sinistro, poi porta il destro alla stessa altezza. Resta in posizione eretta, con i piedi alla larghezza dei fianchi e le braccia lungo i fianchi. Non muoverti.
step_mounting-instructions-RECORDING = Resta immobile dopo esserti fermato, stiamo ancora registrando.
step_mounting-instructions-NEED_MORE_MOVEMENT = Segui il prossimo movimento mostrato, poi torna in posizione eretta con le braccia lungo i fianchi e resta immobile.
step_mounting-instructions-PROCESSING = Attendi, calcolo dell'offset di montaggio in corso...
step_mounting-status-WAITING_FOR_MOVEMENT = In attesa di movimento...
step_mounting-status-RECORDING = Registrazione del passo in corso...
step_mounting-status-NEED_MORE_MOVEMENT = Fai un altro passo o torna indietro...
step_mounting-status-PROCESSING = Elaborazione in corso...
step_mounting-status-DONE = Fatto!
step_mounting-status-ERROR_NO_DATA = Impossibile rilevare alcun movimento. Riprova.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = I movimenti hanno dato indicazioni discordanti sulla direzione. Esegui il movimento mostrato senza girarti, torna in posizione eretta e riprova.
step_mounting-status-ERROR_TIMEOUT = Tempo scaduto in attesa di movimento. Riprova.
step_mounting-cancel = Annulla
step_mounting-close = Chiudi
step_mounting-recording = Le ultime 8 registrazioni dei sensori restano su questo dispositivo. Cerca i file step-*.tsv nella cartella dei log.
step_mounting-open-error = Impossibile aprire la cartella dei log.
step_mounting-next = Passaggio successivo
step_mounting-retry = Riprova
step_mounting-intro = Calibra l’orientamento dei tracker con un passo in avanti. Se servono altri dati, esegui i movimenti indicati uno alla volta.
step_mounting-quick-intro = Guarda dritto davanti a te e resta immobile fino al segnale di avvio (acustico se l’audio è attivo). Fai un passo dritto in avanti con il piede sinistro, poi porta il destro alla stessa altezza. Resta in posizione eretta, con i piedi alla larghezza dei fianchi e le braccia lungo i fianchi. Non muoverti. Non servono altri movimenti.
step_mounting-quick-partial = Solo i tracker senza dati utilizzabili hanno mantenuto l’impostazione precedente. Prova «Guidato» nelle impostazioni.
step_mounting-space = Lascia spazio per fare un passo comodo e alzare le braccia. Resta nell’area di tracciamento del visore.
step_mounting-stance = Mettiti in posizione eretta, con i piedi paralleli alla larghezza dei fianchi e le braccia rilassate lungo i fianchi. Guarda dritto davanti a te e resta immobile fino al segnale.
step_mounting-ready = È tutto pronto. Mantieni la posizione eretta quando premi Avvia.
step_mounting-checking = Verifica dei tracker e del visore in corso…
step_mounting-keep-facing = Resta rivolto nella stessa direzione. Durante il movimento non girare la testa per guardare lo schermo.
step_mounting-prepare-next = Prossimo movimento
step_mounting-prepare-repeat = L’ultimo movimento non era chiaro. Preparati a ripeterlo.
step_mounting-countdown = Non muoverti. Inizio tra { $seconds } s
step_mounting-start-now = Inizia ora
step_mounting-repeat-now = Ripeti ora questo movimento
step_mounting-motion-Stand-title = Resta immobile in posizione eretta
step_mounting-motion-Stand-description = Tieni i piedi paralleli e ben appoggiati a terra alla larghezza dei fianchi, con le braccia lungo i fianchi. Guarda dritto davanti a te. Aspetta la prossima istruzione prima di muoverti.
step_mounting-motion-Step-title = Fai un passo comodo
step_mounting-motion-Step-description = Fai un passo dritto in avanti con il piede sinistro, poi porta il destro alla stessa altezza. Resta in posizione eretta, con i piedi alla larghezza dei fianchi e le braccia lungo i fianchi. Non muoverti.
step_mounting-side-warning = Il lato destro si è mosso per primo. Se hai iniziato con il piede sinistro, controlla queste assegnazioni.
step_mounting-side-arm = Scambia i lati se si ripete al prossimo passo
step_mounting-side-disarm = Annulla lo scambio automatico
step_mounting-side-swapped = Il lato destro e il sinistro sono stati scambiati. Esegui un reset completo e ripeti la calibrazione.
step_mounting-side-undo = Annulla lo scambio
step_mounting-motion-Step-again = Il passo era troppo corto per misurarlo. Se puoi farlo in sicurezza, fai un altro passo comodo in avanti o indietro senza girarti. Allinea i piedi e resta immobile.
step_mounting-motion-Bend-title = Piega leggermente le ginocchia
step_mounting-motion-Bend-description = Resta immobile con le braccia lungo i fianchi. Piega leggermente le ginocchia portandole in avanti sopra le punte dei piedi. Tieni i talloni a terra. Torna in posizione eretta e fermati di nuovo.
step_mounting-shin-weak = Orientamento delle tibie poco chiaro
step_mounting-shin-next-run = Alla prossima calibrazione, guarda dritto davanti a te e resta immobile in posizione eretta prima e dopo il piegamento. Porta le ginocchia in avanti sopra le punte dei piedi senza sollevare i talloni.
step_mounting-motion-Heels-title = Solleva e abbassa i talloni
step_mounting-motion-Heels-description = Tieni le punte dei piedi a terra. Solleva lentamente entrambi i talloni una volta, fai una pausa e riabbassali insieme. Resta immobile per un secondo e aspetta la prossima istruzione.
step_mounting-motion-Arms-title = Alza entrambe le braccia tese davanti a te
step_mounting-arm-stance = Durante il ripristino e il passo, tieni le braccia lungo i fianchi e i polsi dritti. Non far oscillare le braccia.
step_mounting-motion-Arms-description = Tieni i polsi dritti e alza entrambe le braccia tese davanti a te fino all’altezza delle spalle, senza aprirle di lato. Riportale lungo i fianchi e resta immobile.
step_mounting-motion-Lean-title = Inclina il busto in avanti
step_mounting-motion-Lean-description = Tieni i piedi ben appoggiati a terra e piegati in avanti all’altezza delle anche, senza ruotare il busto. Torna in posizione completamente eretta con le braccia lungo i fianchi e resta immobile.
step_mounting-replay = Rivedi il movimento
step_mounting-body-progress = Parti del corpo pronte: { $ready } su { $total }
step_mounting-body-results = Risultati per parte del corpo
step_mounting-issue-Pending = In attesa del movimento mostrato
step_mounting-issue-Missing = Nessun dato recente. Ricollega questo tracker
step_mounting-issue-Gap = Troppo pochi campioni consecutivi
step_mounting-issue-Moving = Torna in posizione eretta e resta immobile
step_mounting-issue-Weak = Direzione poco chiara
step_mounting-issue-Inconsistent = Direzioni discordanti
step_mounting-issue-Ready = Pronto, salvato per questa calibrazione
step_mounting-issue-Applied = Applicato
step_mounting-issue-AppliedEstimate = Applicato (stima)
step_mounting-issue-Unavailable = Non applicato: tracker o assegnazione cambiati
step_mounting-unapplied-Pending = Nessuna modifica: movimento incompleto
step_mounting-unapplied-Missing = Nessuna modifica: nessun dato recente dal tracker
step_mounting-unapplied-Gap = Nessuna modifica: dati continui insufficienti
step_mounting-unapplied-Moving = Nessuna modifica: posizione eretta instabile a fine movimento
step_mounting-unapplied-Weak = Nessuna modifica: direzione poco chiara
step_mounting-unapplied-Inconsistent = Nessuna modifica: direzioni rilevate discordanti
step_mounting-unapplied-Ready = Stima pronta ma non applicata
step_mounting-unapplied-Unavailable = Nessuna modifica: tracker o assegnazione cambiati
step_mounting-result-applied = Calibrazione del montaggio applicata a { $applied } parti del corpo su { $total }.
step_mounting-result-partial = Calibrazione del montaggio applicata a { $applied } parti del corpo su { $total }. Le altre sono rimaste invariate.
step_mounting-result-none = Nessuna modifica al montaggio. Controlla le parti del corpo interessate e ricomincia.
step_mounting-verify-title = Verifica il risultato
step_mounting-verify-description = Solleva prima il ginocchio sinistro, poi il destro. Controlla che entrambi puntino in avanti. Alza le punte dei piedi, una alla volta. Se sul modello si muove il lato opposto, controlla le assegnazioni prima di ripetere la calibrazione.
step_mounting-verify-arms = Alza prima il braccio sinistro, poi il destro. Controlla che sul modello si muovano il braccio e la mano dello stesso lato. Se si muove il lato opposto, controlla le assegnazioni di braccia e mani.
step_mounting-start-new = Riavvia calibrazione
step_mounting-error-start = Impossibile avviare la calibrazione del montaggio.
step_mounting-error-cancel = Impossibile annullare la calibrazione del montaggio.
step_mounting-error-reset = Impossibile eseguire il ripristino completo.
step_mounting-error-directions = I movimenti hanno dato indicazioni discordanti sulla direzione. Esegui il movimento mostrato senza girarti, torna in posizione eretta e riprova.
step_mounting-status-ERROR_HEAD_TRACKING = Il tracciamento del visore è cambiato o si è interrotto. Resta nell’area di tracciamento, aspetta che il tracciamento si stabilizzi e ricomincia. Nessuna modifica al montaggio.
overlay-repeat-motion = Ripeti il movimento
overlay-retry-unapplied = Riprendi le misure mancanti
overlay-details = Dettagli
overlay-next = Avanti
overlay-previous = Precedente
overlay-saving = Salvataggio della calibrazione…
overlay-save-failed = Impossibile salvare la calibrazione.
overlay-input-unavailable = Controller non disponibili. Usa il desktop.
overlay-display = Visualizzazione
overlay-low-battery = Batteria scarica
overlay-pin = Fissa nella stanza
overlay-unpin = Segui la testa
overlay-drag = Punta al titolo del pannello mobile e tieni premuto il grilletto per spostarlo.
overlay-distance = Distanza
overlay-height = Altezza
overlay-size = Dimensioni
overlay-opacity = Opacità
overlay-defaults = Valori predefiniti
overlay-display-error = Impossibile salvare le impostazioni di visualizzazione.
overlay-action-error = Azione non disponibile. Controlla i dispositivi.
overlay-swap-armed = Ripeti il passo per confermare lo scambio dei lati.
overlay-back = Indietro
overlay-paused = Misurazione in pausa
overlay-pause = Sospendi misurazione
overlay-resume = Riprendi misurazione
overlay-retry-save = Riprova a salvare
overlay-height-calibration = Misura altezza
settings-general-step_mounting_algorithm = Algoritmo di calibrazione con passo
settings-general-step_mounting_algorithm-description = Scegli come la calibrazione con passo stima l'orientamento dei tracker dal tuo passo.
settings-general-step_mounting_algorithm-enhanced = Guidato
settings-general-step_mounting_algorithm-enhanced-description = Combina lo spostamento del passo e la rotazione dei tracker. Richiede altri movimenti solo se l’orientamento rimane incerto.
settings-general-step_mounting_algorithm-quick = Passo rapido
settings-general-step_mounting_algorithm-quick-description = Basta un passo. L’orientamento stimato di ogni tracker viene applicato anche quando la stima è incerta.
settings-general-step_mounting_algorithm-quick-warning = Il passo rapido può essere meno preciso.
settings-general-step_mounting_algorithm-classic = Classico
settings-general-step_mounting_algorithm-classic-description = Corrisponde a SlimeVR originale: integra due volte l'accelerazione su una finestra minima di 3 s e confronta lo spostamento tra i punti finali.
settings-general-fk_settings-constraint_mode = Profilo dei vincoli articolari
settings-general-fk_settings-constraint_mode-description = Scegli tra limiti anatomici disaccoppiati e coni di vincolo di SlimeVR originale per il confronto A/B.
settings-general-fk_settings-constraint_mode-anatomical = Migliorato (Anatomico)
settings-general-fk_settings-constraint_mode-anatomical-description = Disaccoppia l'imbardata della caviglia da inversione/eversione, accoppia la torsione del ginocchio alla flessione, separa la flessione laterale del gomito dalla rotazione dell'avambraccio e riapplica i vincoli ai piedi dopo l'IK.
settings-general-fk_settings-constraint_mode-classic = Classico
settings-general-fk_settings-constraint_mode-classic-description = Corrisponde ai coni di vincolo di SlimeVR originale (cono della caviglia di 55°, cono del ginocchio di 65°, nessun ri-vincolo della caviglia dopo l'IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Posizionamento manuale
onboarding-manual_mounting-description = Fare clic su ogni tracker e selezionare in che direzione sono montati
onboarding-manual_mounting-next = Passaggio successivo
onboarding-manual_mounting-automatic-title = Montati automaticamente
onboarding-manual_mounting-automatic-description = Questi sono stati impostati da una calibrazione del montaggio. Selezionane uno per impostarne manualmente la direzione.
onboarding-manual_mounting-assign_link-title = Tracker mancante?
onboarding-manual_mounting-assign_link-description = Qui vengono mostrati solo i tracker assegnati a una parte del corpo

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Calibrazione posizionamento
onboarding-automatic_mounting-description = Affinché i tuoi tracker funzionino, dobbiamo assegnare loro un orientamento di montaggio per allinearli con il montaggio fisico dei tracker.
onboarding-automatic_mounting-manual_mounting = Posizionamento manuale
onboarding-automatic_mounting-next = Passaggio successivo
onboarding-automatic_mounting-prev_step = Passaggio precedente
onboarding-automatic_mounting-done-title = Rotazione delle posizioni di montaggio calibrate.
onboarding-automatic_mounting-done-description = La calibrazione della posizione é completa!
onboarding-automatic_mounting-done-restart = Torna all'inizio
onboarding-automatic_mounting-mounting_reset-title = Ripristino del posizionamento
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Accovacciati in una posizione da "sci" con le gambe piegate e il busto inclinato in avanti{ $feet ->
    [tiptoe] , rimanendo sulle punte dei piedi
    *[flat] { "" }
    }. { $arms ->
    [forward] Tendi le braccia dritte davanti a te.
    [tpose_up] Apri le braccia lateralmente a 90 gradi.
    [tpose_down] Lascia le braccia lungo i fianchi.
    *[back] Tieni le braccia piegate.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Premere il pulsante "Ripristino del posizionamento" e attendere 3 secondi prima che le rotazioni delle posizioni di montaggio dei tracker vengano ripristinate.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Alzati sulle punte con entrambi i piedi rivolti in avanti. In alternativa, puoi farlo seduto su una sedia.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Premi il pulsante "Calibrazione piedi" e attendi 3 secondi prima che l'orientamento di montaggio dei tracker venga reimpostato.
onboarding-automatic_mounting-preparation-title = Preparazione
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Premi il pulsante "Ripristino completo".
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Stai in piedi con le braccia lungo i fianchi. Assicurati di guardare in avanti.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Mantieni la posizione fino allo scadere dei 3 secondi.
onboarding-automatic_mounting-preparation-v2-done = Sembra che tu abbia già eseguito un ripristino completo di recente!
onboarding-automatic_mounting-preparation-example-front = Stai in piedi dritto, gambe parallele, braccia lungo i fianchi, guardando avanti.
onboarding-automatic_mounting-preparation-example-side = Di profilo, resta dritto e non inclinarti.
onboarding-automatic_mounting-preparation-example-wrong = Non allargare le gambe o le braccia.
onboarding-automatic_mounting-return-home = Fatto

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Torna alle proporzioni scalate
onboarding-manual_proportions-fine_tuning_button = Regola automaticamente le proporzioni
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Per piacer collega un visore VR per utilizzare la regolazione automatica
onboarding-manual_proportions-arms_from_controllers = Imposta braccia dai controller
onboarding-manual_proportions-arms_from_controllers-tip = Stendi le braccia dritte impugnando i controller prima della fine del conto alla rovescia per impostare braccio e avambraccio.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Collega un visore VR e almeno un controller tracciato per misurare la lunghezza delle braccia.
onboarding-manual_proportions-export = Esporta le proporzioni del corpo
onboarding-manual_proportions-import = Importa le proporzioni del corpo
onboarding-manual_proportions-normal_increment = Incremento normale
onboarding-manual_proportions-precise_increment = Incremento preciso
onboarding-manual_proportions-grouped_proportions = Proporzioni raggruppate
onboarding-manual_proportions-all_proportions = Tutte le proporzioni
onboarding-manual_proportions-estimated_height = Altezza utente stimata

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Torna al tutorial di ripristino
onboarding-automatic_proportions-title = Misura il tuo corpo
onboarding-automatic_proportions-description = Affinché i tuoi tracker funzionino, dobbiamo conoscere la lunghezza delle tue ossa. Questa breve calibrazione la misurerà per te.
onboarding-automatic_proportions-prev_step = Passaggio precedente
onboarding-automatic_proportions-put_trackers_on-title = Indossa i tuoi tracker
onboarding-automatic_proportions-put_trackers_on-description = Per calibrare le tue proporzioni useremo i tracker che hai appena assegnato. Indossa tutti i tuoi tracker, puoi vedere quali sono quali nella figura a destra.
onboarding-automatic_proportions-put_trackers_on-next = Sto indossando tutti i miei tracker
onboarding-automatic_proportions-requirements-title = Requisiti

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Hai almeno abbastanza tracker per tracciare i piedi (generalmente 5 tracker).
    Hai acceso i tracker e il visore e li stai indossando.
    I tuoi tracker e il visore sono connessi al server di { -app-name } e funzionano correttamente (es. nessun blocco, disconnessione, ecc.).
    Il tuo visore invia i dati di posizione al server di { -app-name } (ciò significa generalmente avere SteamVR in esecuzione e connesso a { -app-name } tramite il driver SteamVR di SlimeVR).
    Il tracciamento funziona e rappresenta accuratamente i tuoi movimenti (es. hai eseguito un ripristino completo e si muovono nella direzione giusta quando calci, ti pieghi, ti siedi, ecc.).
onboarding-automatic_proportions-requirements-next = Ho letto i requisiti.
onboarding-automatic_proportions-start_recording-title = Preparati a muoverti
onboarding-automatic_proportions-start_recording-description = Ora registreremo alcune pose e movimenti specifici. Questi verranno descritte nelle schermate successive. Preparati a iniziare quando premi il pulsante!
onboarding-automatic_proportions-start_recording-next = Inizia registrazione
onboarding-automatic_proportions-recording-title = REC
onboarding-automatic_proportions-recording-description-p0 = Registrazione in corso...
onboarding-automatic_proportions-recording-description-p1 = Fai i movimenti mostrati di seguito:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Stando dritti, ruota la testa con un movimento circolare.
    Piega la schiena in avanti e accovacciati. Mentre sei accovacciatə, guarda a sinistra e poi a destra.
    Ruota la parte superiore del tuo corpo verso sinistra (in senso antiorario), poi raggiungi il suolo con la mano.
    Rupta la parte superiore del tuo corpo verso destra (in senso orario), poi raggiungi il suolo con la mano.
    Ruota i tuoi fianchi in un movimento circolare come se stessi usando un hula hoop.
    Se c'è tempo rimasto nella registrazione, puoi ripetere questi passaggi fino alla fine.
onboarding-automatic_proportions-recording-processing = Elaborazione del risultato

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] 1 secondo rimasto
    *[other] { $time } secondi rimasti
    }
onboarding-automatic_proportions-verify_results-title = Verifica i risultati
onboarding-automatic_proportions-verify_results-description = Controlla i risultati qui sotto, sembrano corretti?
onboarding-automatic_proportions-verify_results-results = Salvataggio dei risultati
onboarding-automatic_proportions-verify_results-processing = Elaborazione del risultato
onboarding-automatic_proportions-verify_results-redo = Rifai registrazione
onboarding-automatic_proportions-verify_results-confirm = Sono corretti
onboarding-automatic_proportions-done-title = Corpo misurato e salvato.
onboarding-automatic_proportions-done-description = La calibrazione delle proporzioni del tuo corpo è completa!
onboarding-automatic_proportions-error_modal-v2 = <b>Attenzione:</b> C'è stato un errore durante la stima delle proporzioni!
    Si tratta probabilmente di un problema di calibrazione del montaggio. Assicurati che il tracciamento funzioni correttamente prima di riprovare.
    Controlla <docs>i documenti</docs> o entra nel nostro server <discord>Discord</discord> per assistenza ^_^
onboarding-automatic_proportions-error_modal-confirm = Ho capito!
onboarding-automatic_proportions-smol_warning = L'altezza configurata di { $height } è inferiore all'altezza minima accettata di { $minHeight }.
    <b>Si prega di ripetere le misurazioni e assicurarsi che siano corrette.</b>
onboarding-automatic_proportions-smol_warning-cancel = Indietro

## User height calibration
onboarding-user_height-title = Qual è la tua altezza?
onboarding-user_height-need_head_tracker = Per eseguire la calibrazione sono necessari un visore e dei controller con tracciamento posizionale.
onboarding-user_height-calculate = Calcola automaticamente la mia altezza
onboarding-user_height-error_bounds = Valore troppo alto o troppo basso
onboarding-user_height-error_format = Formato di inserimento non valido
onboarding-user_height-next_step = Continua e salva
onboarding-user_height-manual-proportions = Proporzioni manuali
onboarding-user_height-calibration-title = Avanzamento calibrazione
onboarding-user_height-calibration-RECORDING_FLOOR = Appoggia un controller a terra per mezzo secondo. Aspetta il segnale prima di rialzarti.
onboarding-user_height-calibration-WAITING_FOR_RISE = Rialzati lentamente, poi guarda dritto davanti a te.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Rialzati in piedi e guarda avanti
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Assicurati che la testa sia dritta
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Non guardare il pavimento
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Non guardare troppo in alto
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Il controller punta verso l’alto. Appoggialo a terra in orizzontale o con la punta a contatto con il pavimento.
onboarding-user_height-calibration-RECORDING_HEIGHT = Resta immobile in posizione eretta per un secondo.
onboarding-user_height-calibration-DONE = Completato!
onboarding-user_height-calibration-ERROR_TIMEOUT = Tempo scaduto per la misurazione. Controlla il livello del pavimento in VR e il tracciamento del visore e del controller, poi riprova.
onboarding-user_height-calibration-ERROR_TOO_HIGH = L'altezza rilevata è troppo elevata, riprova.
onboarding-user_height-calibration-ERROR_TOO_SMALL = L'altezza rilevata è troppo bassa. Assicurati di stare dritto e guardare avanti alla fine della calibrazione.
onboarding-user_height-calibration-error = Calibrazione non riuscita
onboarding-user_height-manual-tip = Mentre regoli la tua altezza, prova diverse posizioni e verifica come lo scheletro corrisponde al tuo corpo.
onboarding-user_height-reset-warning = <b>Attenzione:</b> Questo reimposterà le tue proporzioni in base alla tua altezza.
    Sei sicuro di voler procedere?

## Home
home-settings = Impostazioni pagina iniziale
home-settings-close = Chiudi
home-connection_group-wifi = Tracker Wi-Fi
home-connection_group-driver = Dispositivi VR
home-connection_group-vmc = Tracker VMC
home-connection_group-vrc = Tracker OSC VRChat
home-new_trackers-count =
    { $count ->
    [one] { $count } nuovo tracker
    *[other] { $count } nuovi tracker
    }
home-new_trackers-pill = { $count } nuovi
home-new_trackers-add = Aggiungi
home-new_trackers-add_all = Aggiungi tutti
home-new_trackers-adding = Connessione…
home-new_trackers-ignore = Ignora fino al riavvio di { -app-name }
home-new_trackers-official_board = Tracker SlimeVR
home-no_trackers-title = Nessun tracker connesso
home-no_trackers-description = Connetti un tracker o accendi i tuoi tracker esistenti per iniziare
home-no_trackers-connect = Connetti i tracker
home-no_trackers-guide = Visualizza la guida alla configurazione

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Telemetria in tempo reale
tracker-connection-dongle_settings = Impostazioni dongle
tracker-connection-collapse = Comprimi gruppo
tracker-connection-expand = Espandi gruppo

## Trackers Still On notification
trackers_still_on-modal-title = I tracker sono ancora accesi
trackers_still_on-modal-description = Uno o più tracker sono ancora accesi.
    Vuoi uscire comunque da { -app-name }?
trackers_still_on-modal-confirm = Chiudi { -app-name }
trackers_still_on-modal-cancel = Attendi un momento...

## Firmware tool globals
firmware_tool-next_step = Passaggio successivo
firmware_tool-previous_step = Passaggio precedente
firmware_tool-ok = Tutto apposto
firmware_tool-retry = Riprova
firmware_tool-select_all = Seleziona tutti i tracker
firmware_tool-loading = Caricamento...

## Firmware tool Steps
firmware_tool = Strumento firmware fai-da-te
firmware_tool-description = Ti consente di configurare e flashare i tuoi tracker fai-da-te
firmware_tool-not_available = Oops, lo strumento firmware non è disponibile al momento. Torna più tardi!
firmware_tool-not_compatible = Lo strumento firmware non è compatibile con questa versione del server. Aggiorna il tuo server!
firmware_tool-select_source = Seleziona il firmware da flashare
firmware_tool-select_source-description = Seleziona il firmware che vuoi flashare sulla tua scheda
firmware_tool-select_source-error = Impossibile caricare le sorgenti
firmware_tool-select_source-board_type = Tipo di scheda
firmware_tool-select_source-firmware = Sorgente firmware
firmware_tool-select_source-version = Versione firmware
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Sviluppo
firmware_tool-select_source-latest = Più recente
firmware_tool-select_source-prerelease = Pre-release
firmware_tool-select_source-not_selected = Nessuna sorgente selezionata
firmware_tool-select_source-no_boards = Nessuna scheda disponibile per questa sorgente
firmware_tool-select_source-no_versions = Nessuna versione disponibile per questa sorgente
firmware_tool-board_defaults = Configura la tua scheda
firmware_tool-board_defaults-description = Imposta i pin o le impostazioni relativi al tuo hardware
firmware_tool-board_defaults-add = Aggiungi

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Rimuovi
firmware_tool-board_defaults-reset = Ripristina predefiniti
firmware_tool-board_defaults-error-required = Campo obbligatorio
firmware_tool-board_defaults-error-format = Formato non valido
firmware_tool-board_defaults-error-format-number = Non è un numero
firmware_tool-flash_method_step = Metodo di flashing
firmware_tool-flash_method_step-description = Seleziona il metodo di flashing che desideri utilizzare
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Usa il metodo over-the-air. Il tuo tracker userà il Wi-Fi per aggiornare il firmware. Funziona solo sui tracker già configurati.
firmware_tool-flash_method_step-ota-info = Usiamo le tue credenziali Wi-Fi per flashare il tracker e verificare che tutto abbia funzionato correttamente.
    <b>Non memorizziamo le tue credenziali Wi-Fi!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Usa un cavo USB per aggiornare il tuo tracker.
firmware_tool-flashbtn_step = Premi il pulsante di avvio
firmware_tool-flashbtn_step-description = Prima di passare al passaggio successivo, ci sono alcune cose che devi fare
firmware_tool-flashbtn_step-board_SLIMEVR = Spegni il tracker, rimuovi la custodia (se presente), collega un cavo USB a questo computer, quindi esegui uno dei seguenti passaggi in base alla revisione della tua scheda SlimeVR:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Accendi il tracker mentre cortocircuiti il secondo pad rettangolare FLASH dal bordo sul lato superiore della scheda con la schermatura metallica del microcontrollore. Il LED del tracker dovrebbe fare un breve lampeggio.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Accendi il tracker mentre cortocircuiti il pad circolare FLASH sul lato superiore della scheda con la schermatura metallica del microcontrollore. Il LED del tracker dovrebbe fare un breve lampeggio.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Accendi il tracker mentre tieni premuto il pulsante FLASH sul lato superiore della scheda. Il LED del tracker dovrebbe fare un breve lampeggio.
firmware_tool-flashbtn_step-board_OTHER = Prima di eseguire il flashing, sarà probabilmente necessario mettere il tracker in modalità bootloader.
    La maggior parte delle volte significa premere il pulsante di avvio sulla scheda prima che inizi il processo di flashing.
    Se il processo di flashing fa timeout all'inizio del flashing, probabilmente significa che il tracker non era in modalità bootloader
    Si prega di fare riferimento alle istruzioni di flashing della scheda per sapere come attivare la modalità boatloader
firmware_tool-flash_method_ota-title = Flash tramite Wi-Fi
firmware_tool-flash_method_ota-devices = Dispositivi OTA rilevati:
firmware_tool-flash_method_ota-no_devices = Non ci sono schede che possono essere aggiornate utilizzando OTA, assicurati di aver selezionato il tipo di scheda corretto
firmware_tool-flash_method_serial-title = Flash tramite USB
firmware_tool-flash_method_serial-wifi = Credenziali Wi-Fi:
firmware_tool-flash_method_serial-devices-label = Dispositivi seriali rilevati:
firmware_tool-flash_method_serial-devices-placeholder = Seleziona un dispositivo seriale
firmware_tool-flash_method_serial-unknown_device = { $name } (non riconosciuto)
firmware_tool-flash_method_serial-no_devices = Non sono stati rilevati dispositivi seriali compatibili, assicurarsi che il tracker sia collegato
firmware_tool-build_step = Compilazione
firmware_tool-build_step-description = Il firmware è in fase di compilazione, attendere
firmware_tool-flashing_step = Flash in corso
firmware_tool-flashing_step-description = Stiamo flashando I tuoi tracker, per piacere segui le istruzioni sullo schermo
firmware_tool-flashing_step-warning-v2 = Non scollegare o spegnere il tracker durante il processo di caricamento a meno che non venga richiesto, potrebbe rendere la scheda inutilizzabile
firmware_tool-flashing_step-flash_more = Esegui il flashing di altri tracker
firmware_tool-flashing_step-exit = Esci

## firmware tool build status
firmware_tool-build-QUEUED = In attesa di compilazione...
firmware_tool-build-CREATING_BUILD_FOLDER = Creazione della cartella di compilazione
firmware_tool-build-DOWNLOADING_SOURCE = Download del codice sorgente in corso
firmware_tool-build-EXTRACTING_SOURCE = Estrazione del codice sorgente in corso
firmware_tool-build-BUILDING = Compilazione del firmware
firmware_tool-build-SAVING = Salvataggio del codice compilato
firmware_tool-build-DONE = Compilazione completata
firmware_tool-build-ERROR = Impossibile compilare il firmware

## Firmware update status
firmware_update-status-DOWNLOADING = Scaricamento del firmware
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Spegnere e riaccendere il tracker
firmware_update-status-AUTHENTICATING = Autenticazione con l'MCU in corso
firmware_update-status-UPLOADING = Caricamento del firmware
firmware_update-status-SYNCING_WITH_MCU = Sincronizzazione con l'MCU in corso
firmware_update-status-REBOOTING = Riavvio del tracker
firmware_update-status-PROVISIONING = Impostazione delle credenziali Wi-Fi
firmware_update-status-DONE = Aggiornamento completato!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Impossibile trovare il dispositivo
firmware_update-status-ERROR_TIMEOUT = Timeout del processo di aggiornamento
firmware_update-status-ERROR_DOWNLOAD_FAILED = Impossibile scaricare il firmware
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Impossibile autenticarsi con l'MCU
firmware_update-status-ERROR_UPLOAD_FAILED = Impossibile caricare il firmware
firmware_update-status-ERROR_PROVISIONING_FAILED = Impossibile impostare le credenziali Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Il metodo di aggiornamento non è supportato
firmware_update-status-ERROR_UNKNOWN = Errore sconosciuto

## Dedicated Firmware Update Page
firmware_update-title = Aggiornamento del firmware
firmware_update-devices = Dispositivi disponibili
firmware_update-devices-description = Seleziona i tracker che desideri aggiornare all'ultima versione del firmware di SlimeVR
firmware_update-no_devices = Assicurati che i tracker che desideri aggiornare siano accesi e connessi al Wi-Fi!
firmware_update-changelog-title = Aggiornamento a { $version }
firmware_update-looking_for_devices = Ricerca in corso di dispositivi da aggiornare...
firmware_update-retry = Riprova
firmware_update-update = Aggiorna i tracker selezionati
firmware_update-exit = Esci

## Tray Menu
tray_menu-show = Mostra
tray_menu-hide = Nascondi
tray_menu-quit = Esci

## First exit modal
tray_or_exit_modal-title = Cosa dovrebbe fare il pulsante di chiusura?

# Multiline text
tray_or_exit_modal-description = Questa opzione ti permette di scegliere se si desidera uscire dal server o ridurlo a icona nella barra delle applicationi quando si preme il pulsante di chiusura.

    Puoi cambiare la tua scelta in seguito nelle impostazioni dell'interfaccia!
tray_or_exit_modal-radio-exit = Termina alla chiusura
tray_or_exit_modal-radio-tray = Riduci a icona nella barra delle applicazioni
tray_or_exit_modal-submit = Salva
tray_or_exit_modal-cancel = Annulla

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Avvertimenti per le impostazioni di VRChat
vrc_config-page-desc = Questa pagina mostra lo stato delle impostazioni di VRChat e quali impostazioni sono incompatibili con { -app-name }. Si consiglia vivamente di correggere eventuali avvisi visualizzati qui per una migliore esperienza utente con { -app-name }.
vrc_config-page-help = Non riesci a trovare le impostazioni?
vrc_config-page-help-desc = Dai un'occhiata alla nostra <a>documentazione su questo argomento!</a>
vrc_config-page-big_menu = Tracking e IK (Menu Grande)
vrc_config-page-big_menu-desc = Impostazioni relative a IK nel menu delle impostazioni grande
vrc_config-page-wrist_menu = Tracking & IK (Menu al polso)
vrc_config-page-wrist_menu-desc = Impostazioni relative a IK nel menu delle impostazioni piccolo (menu al polso)
vrc_config-on = Acceso
vrc_config-off = Spento
vrc_config-setting_name = Nome dell'impostazione in VRChat
vrc_config-recommended_value = Valore consigliato
vrc_config-current_value = Valore corrente
vrc_config-mute = Avviso: microfono disattivato
vrc_config-mute-btn = Muto
vrc_config-unmute-btn = Riattiva il microfono
vrc_config-legacy_mode = Usa la risoluzione IK versione precedente
vrc_config-disable_shoulder_tracking = Disabilita il tracciamento della spalla
vrc_config-tracker_model = Modello Tracker FBT
vrc_config-avatar_measurement_type = Misurazione dell'avatar
vrc_config-calibration_visuals = Mostra Aiuto Visivo Calibrazione
vrc_config-user_height = Altezza reale dell'utente
vrc_config-spine_mode = Modalità colonna vertebrale FBT
vrc_config-spine_mode-UNKNOWN = Sconosciuta
vrc_config-spine_mode-LOCK_HIP = Blocca il bacino
vrc_config-spine_mode-LOCK_HEAD = Blocca la testa
vrc_config-spine_mode-LOCK_BOTH = Blocca entrambi
vrc_config-tracker_model-UNKNOWN = Sconosciuto
vrc_config-tracker_model-AXIS = Assi
vrc_config-tracker_model-BOX = Cubo
vrc_config-tracker_model-SPHERE = Sfera
vrc_config-tracker_model-SYSTEM = Sistema
vrc_config-avatar_measurement_type-UNKNOWN = Sconosciuto
vrc_config-avatar_measurement_type-HEIGHT = Altezza
vrc_config-avatar_measurement_type-ARM_SPAN = Apertura del braccio

## Error collection consent modal
error_collection_modal-title = Possiamo raccogliere gli errori?
error_collection_modal-subtitle = Condividere gli errori ci aiuta a trovare e correggere i bug più velocemente.
error_collection_modal-change_later = Puoi modificare questa impostazione in seguito nella sezione Comportamento della pagina delle impostazioni.
error_collection_modal-confirm = Acconsento
error_collection_modal-cancel = Non acconsento

## Crash screen
crash_screen-title = Qualcosa è andato storto
crash_screen-description = L'interfaccia si è bloccata in modo anomalo. Ricaricare di solito risolve il problema. Se segnali questo problema, includi l'ID errore qui sotto.
crash_screen-event_id = ID errore: { $id }
crash_screen-copy = Copia ID errore
crash_screen-reload = Ricarica

## Tracking checklist section
tracking_checklist = Checklist di tracciamento
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Impostazioni checklist di tracciamento
tracking_checklist-settings-close = Chiudi

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Comprimi checklist
tracking_checklist-expand = Espandi checklist
tracking_checklist-status-incomplete = Preparazione incompleta
tracking_checklist-status-partial =
    { $count ->
    [one] Hai 1 avviso!
    *[other] Hai { $count } avvisi!
    }
tracking_checklist-status-complete = Sei pronto per usare { -app-name }!
tracking_checklist-MOUNTING_METHOD = Scegli un metodo di calibrazione del montaggio
tracking_checklist-MOUNTING_METHOD-desc = Scegli come vengono calibrati i tuoi tracker in base al modo in cui sono montati sul tuo corpo.
tracking_checklist-MOUNTING_METHOD-settings_desc = Mostrato quando non hai ancora scelto un metodo di calibrazione del montaggio.
tracking_checklist-MOUNTING_CALIBRATION = Esegui una calibrazione del montaggio
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Mostrato quando i tuoi tracker richiedono una calibrazione del montaggio.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Esegui una calibrazione del montaggio dei piedi
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Mostrato quando i tracker dei piedi richiedono una calibrazione del montaggio.
tracking_checklist-FULL_RESET = Esegui un ripristino completo
tracking_checklist-FULL_RESET-desc = Alcuni tracker richiedono l'esecuzione di un ripristino.
tracking_checklist-FULL_RESET-settings_desc = Mostrato quando alcuni dei tuoi tracker richiedono un ripristino completo.
tracking_checklist-STEAMVR_DISCONNECTED = Connetti a SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR non è in esecuzione oppure non hai ancora connesso il tuo visore a SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Mostrato quando SteamVR non è in esecuzione o il driver SlimeVR non viene caricato.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Il driver è stato bloccato da SteamVR a causa di un precedente arresto anomalo di SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Il driver è disabilitato nelle impostazioni di SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Il driver non è installato.
tracking_checklist-STEAMVR_DISCONNECTED-open = Avvia SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Abilita driver
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Driver abilitato. Avvia SteamVR manualmente o riavvialo se è già in esecuzione.
tracking_checklist-STEAMVR_HANDS_ENABLED = Tracker delle mani attivati
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Hai abilitato i tracker virtuali delle mani di SteamVR. Ciò impedirà il funzionamento dei pulsanti in SteamVR e nei giochi.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Mostrato quando le tue mani vengono instradate verso SteamVR/Monado in modo da sostituire l'input dei controller reali.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Disabilitali
tracking_checklist-STEAMVR_OSC_TRACKERS = Controlla le uscite SteamVR e OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = Il driver di SteamVR è connesso. Se usi solo i tracker di SteamVR, disattiva i tracker OSC per evitare duplicati in VRChat.
tracking_checklist-STANDABLE_INSTALLED = Standable è installato
tracking_checklist-STANDABLE_INSTALLED-desc = Standable causa frequentemente problemi di tracciamento quando viene usato insieme a { -app-name }. Standable dovrebbe essere completamente disinstallato da Steam per evitare problemi.
    Devi chiudere SteamVR prima di disinstallare Standable in Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Mostrato quando Standable è installato, poiché causa spesso problemi di tracciamento con { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Calibra i tuoi tracker
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Non hai eseguito la calibrazione dei tracker. Appoggia i tuoi tracker (evidenziati in giallo) su una superficie stabile per alcuni secondi.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Mostrato quando i tuoi tracker devono ancora restare fermi su una superficie stabile per calibrarsi.
tracking_checklist-TRACKER_ERROR = Tracker con errori
tracking_checklist-TRACKER_ERROR-desc = Alcuni dei tuoi tracker presentano un errore. Riavvia i tracker evidenziati in giallo.
tracking_checklist-TRACKER_ERROR-settings_desc = Mostrato quando un tracker segnala un errore e deve essere riavviato.
tracking_checklist-VRCHAT_SETTINGS = Configura le impostazioni di VRChat
tracking_checklist-VRCHAT_SETTINGS-desc = Hai delle impostazioni di VRChat configurate in modo errato! Ciò può influire negativamente sul tracciamento.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Mostrato quando le tue impostazioni di VRChat potrebbero compromettere il tracciamento.
tracking_checklist-VRCHAT_SETTINGS-open = Vai agli avvisi di VRChat
tracking_checklist-UNASSIGNED_HMD = Visore VR non assegnato alla testa
tracking_checklist-UNASSIGNED_HMD-desc = Il visore VR dovrebbe essere assegnato come tracker della testa.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Mostrato quando il visore VR non è assegnato alla testa.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Cambia il profilo di rete
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    {$count ->
    [one] Il tuo profilo di rete è attualmente impostato su Pubblico ({$adapters}).
    Questa impostazione è sconsigliata per il corretto funzionamento di { -app-name }.
    <PublicFixLink>Scopri qui come risolvere.</PublicFixLink>
    *[other] Alcune delle tue schede di rete sono impostate su pubblico:
    {$adapters}
    Questa impostazione è sconsigliata per il corretto funzionamento di { -app-name }.
    <PublicFixLink>Scopri qui come risolvere.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Apri Pannello di controllo
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Mostrato quando una scheda di rete è impostata su Pubblico, il che può impedire la connessione dei tracker.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Configura calibrazione continua
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Abilita la calibrazione continua per ridurre la deriva di imbardata delle IMU a 6 assi
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Mostrato quando la calibrazione continua non è abilitata.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Apri impostazioni della calibrazione continua
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Abilita i dati di tracciamento OSC di VRChat
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat è connesso, ma non sta inviando i dati di tracciamento di testa e mani. Attiva l'opzione per i dati di tracciamento OSC nelle impostazioni di VRChat. <OscTrackingLink>Scopri come attivarla.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Mostrato quando VRChat è connesso ma non invia i dati di tracciamento di testa e mani.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Vai alle impostazioni OSC di VRChat
tracking_checklist-ignore = Ignora
preview-recenter_mocap = Ricentra modalità Mocap
preview-disable_render = Disabilita rendering
preview-disabled_render = Rendering disabilitato
preview-render_mode = Cambia modalità di rendering
preview-reset_camera = Reimposta visuale
preview-tracking = Anteprima del tracciamento 3D
preview-camera_controls = Usa le frecce per ruotare la visuale e Maiusc con le frecce per spostarla. Regola lo zoom con i tasti più e meno. Premi Home per reimpostare la visuale.
toolbar-mounting_calibration = Controlla il posizionamento dei tuoi tracker
toolbar-mounting_calibration-pick_method = Scegli metodo di montaggio
toolbar-mounting_calibration-default = Corpo
toolbar-mounting_calibration-feet = Piedi
toolbar-mounting_calibration-toes = Dita dei piedi
toolbar-mounting_calibration-fingers = Dita delle mani
toolbar-drift_reset = Ripristino deriva
toolbar-assigned_trackers =
    { $count ->
    [one] { $count } tracker assegnato
    *[other] { $count } tracker assegnati
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] { $count } tracker non assegnato
    *[other] { $count } tracker non assegnati
    }

## Native app
titlebar-restore = Ripristina finestra
navbar-checklist = Checklist
navbar-more = Altro
navbar-vr_mode = Modalità VR
sidebar-skeleton = Scheletro 3D
sidebar-skeleton-unavailable = Anteprima scheletro non disponibile
sidebar-resize = Ridimensiona pannello destro
settings-sidebar-resize = Ridimensiona menu impostazioni
proportions-preview-resize = Ridimensiona anteprima 3D
sidebar-hide = Nascondi pannello destro
sidebar-show = Mostra pannello destro
bvh-save_path = Percorso file BVH
home-connection_group-hid = Tracker HID
home-connection_group-dongle = Dongle #{ $id }
home-no_assigned_trackers-title = Nessun tracker assegnato
home-no_assigned_trackers-description = Assegna i tuoi tracker per visualizzarli in questo elenco.
tracker-table-column-signal = Ping / Segnale
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Nessuna telemetria radio recente
tracker-continuous_calibration-locked = Calibrazione continua bloccata
tracking_checklist-FIRMWARE_UPDATE = Aggiorna il firmware dei tracker

## Native settings
settings-section-select = Sezione impostazioni
settings-host-feature_unavailable = { $feature } non è disponibile su questo host.
settings-host-service_unavailable = Questo host non fornisce un servizio di impostazioni.
settings-profiles-active_badge = Attivo
settings-profiles-no_active = Nessun profilo attivo
settings-interface-behavior-start_on_boot = Avvia all'accesso
settings-interface-behavior-performance = Prestazioni
settings-interface-behavior-fast_mode = Modalità veloce
settings-interface-behavior-fast_mode-description = Aggiorna più frequentemente l'interfaccia in tempo reale.
settings-home-trackers = Mostra tracker
settings-home-trackers-assigned = Tracker assegnati
settings-home-trackers-all = Tutti i tracker
settings-keybinds-delay_ms = Ritardo (millisecondi)
settings-keybinds-edit = Modifica
settings-keybinds-empty = Nessuna azione di scorciatoia registrata.
settings-keybinds-record = Registra scorciatoia
settings-keybinds-unbound = Non assegnata
settings-tracking-filtering-description = Bilancia la riduzione delle vibrazioni con il ritardo di tracciamento.
settings-tracking-position_constraints = Posizione e vincoli
settings-trackers-calibration_group = Magnetometro e calibrazione
settings-trackers-calibration_mode = Modalità di calibrazione
settings-trackers-drift_compensation = Compensazione della deriva
settings-value-seconds = { $label } (secondi)
settings-resets-delays = Ritardi di ripristino
settings-resets-delays-description = Tempo per mettersi in posizione prima di ogni ripristino.
settings-resets-tap = Tocca per ripristinare
settings-resets-tap-description = Abilita i gesti di ripristino sui tracker supportati.
settings-routing-cell-fixed = Fisso
settings-routing-cell-na = N/D
settings-routing-output-driver_short = Driver
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Invia testa
settings-osc-vrchat-send_toes = Invia dita dei piedi
settings-osc-vrchat-use_oscquery = Rileva con OSCQuery
settings-osc-vmc-avatar-pick = Scegli avatar (.vrm o .glb)…
settings-osc-vmc-avatar-clear = Rimuovi avatar
settings-osc-vmc-avatar-none = Nessun avatar VRM caricato
vrc_config-badge-matches = Conforme
vrc_config-badge-muted = Silenziato
vrc_config-badge-review = Da verificare
vrc_config-empty = Nessuna impostazione da controllare.
settings-serial-auto = Auto
settings-serial-baud = { $baud } baud
settings-serial-connect_tracker = Collega un tracker tramite USB e seleziona la sua porta seriale.
settings-serial-connection_failed = Connessione seriale non riuscita
settings-serial-device_disconnected = Il tracker selezionato si è disconnesso.
settings-serial-device_info = Info dispositivo
settings-serial-factory_reset-confirm = Ripristinare { $tracker } alle impostazioni di fabbrica?
settings-serial-factory_reset-loss = Le credenziali Wi-Fi e la calibrazione del tracker verranno eliminate.
settings-serial-unavailable = Questo host non fornisce una console seriale.
settings-serial-waiting_output = In attesa dell'output seriale.
settings-logs-level-all = Tutti i livelli
settings-logs-level-trace = Trace
settings-logs-matches_empty = Nessuna voce di log corrisponde al livello selezionato.
settings-logs-unavailable = Lo streaming dei log non è disponibile su questo host.
settings-config-title = Configurazione
settings-config-description = Visualizza la configurazione attuale o apri la cartella contenente i relativi file.
settings-config-inspect = Visualizza JSON grezzo
settings-config-refresh = Aggiorna JSON grezzo
settings-config-hide = Nascondi JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Mostra { -app-name }
tray-quit = Esci da { -app-name }
tray-tooltip = Server { -app-name }
exit_warning-title = Ci sono ancora tracker connessi
exit_warning-description =
    { $count ->
    [one] 1 tracker è attualmente connesso. Chiudendo { -app-name } il tracciamento verrà interrotto.
    *[other] { $count } tracker sono attualmente connessi. Chiudendo { -app-name } il tracciamento verrà interrotto.
    }
exit_warning-confirm = Esci comunque
exit_warning-minimize = Riduci nell'area di notifica
exit_warning-cancel = Annulla
exit_warning-disable = Non avvisarmi più quando ci sono tracker connessi
settings-continuous_calibration-unavailable = Non disponibile
settings-continuous_calibration-use_pose = Usa posa
settings-continuous_calibration-reset_pose = Reimposta posa
settings-continuous_calibration-hide_poses = Nascondi opzioni posa a riposo
settings-continuous_calibration-loading = Caricamento impostazioni della calibrazione continua…
settings-continuous_calibration-settings_unavailable = Le impostazioni della calibrazione continua non sono disponibili.
settings-continuous_calibration-save_error = Impossibile salvare le impostazioni della calibrazione continua.
settings-continuous_calibration-debug-report = Report diagnostico
settings-continuous_calibration-debug-copied = Copiato
settings-continuous_calibration-debug-copy_requested = Copia richiesta
settings-continuous_calibration-debug-copy_failed = Impossibile copiare. Seleziona il report per copiarlo manualmente.
settings-continuous_calibration-debug-no_corrections = Nessuna correzione dei tracker segnalata.
settings-continuous_calibration-recorder-get_into_position = Mettiti in posizione
settings-continuous_calibration-recorder-cancelled = La registrazione della posa è stata annullata.
settings-continuous_calibration-recorder-unavailable = La registrazione della posa non è disponibile.
settings-continuous_calibration-recorder-already_running = Una registrazione della posa è già in corso.
settings-continuous_calibration-recorder-start_error = Impossibile avviare la registrazione della posa.
settings-continuous_calibration-recorder-cancel_error = Impossibile annullare la registrazione della posa.
tracking_checklist-checking = Verifica della configurazione di tracciamento…
tracking_checklist-status-checking = Verifica in corso
tracking_checklist-status-clear = Nessuna azione necessaria
tracking_checklist-status-required = Obbligatorio
tracking_checklist-status-blocked = Bloccato da un passaggio precedente
tracking_checklist-status-warning = Consigliato
tracking_checklist-muted_session = Silenziato per questa sessione
tracking_checklist-muted_permanent = Silenziato definitivamente
tracking_checklist-mute_session = Silenzia per questa sessione
tracking_checklist-mute_permanent = Silenzia definitivamente
tracking_checklist-muted_steps = Passaggi silenziati ({ $count })
tracking_checklist-muted_empty = Nessun passaggio silenziato.
tracking_checklist-permanent_unavailable = Il silenziamento definitivo non è disponibile. I silenziamenti della sessione durano fino al termine della sessione.
tracking_checklist-error-open_network = Impossibile aprire le impostazioni di rete.
tracking_checklist-error-run_action = Impossibile eseguire questa azione.
tracking_checklist-error-save_mute = Impossibile salvare questo silenziamento della checklist.
vr_mode-unavailable_count = Non disponibili: { $count }
vr_mode-status_summary = Riepilogo stato dei tracker
onboarding-assign_trackers-update_error = Impossibile aggiornare le assegnazioni dei tracker.
onboarding-assign_trackers-stale = Il tracker o il profilo attivo è cambiato. Seleziona nuovamente il tracker.
onboarding-assign_trackers-replace_title = Sostituire il tracker assegnato a { $part }?
onboarding-assign_trackers-replace_desc = { $tracker } non sarà più assegnato.
onboarding-assign_trackers-replace_confirm = Sostituisci tracker
onboarding-assign_trackers-changed = Il tracker assegnato è cambiato. Seleziona nuovamente la parte del corpo.
onboarding-assign_trackers-reset_desc = Tutti i tracker assegnati non saranno più assegnati.
onboarding-save_error = Impossibile salvare la configurazione. Riprova.
onboarding-confirm_error = Impossibile aprire la conferma della configurazione.
onboarding-wifi-unavailable = La configurazione Wi-Fi tramite USB non è disponibile in questa sessione.
onboarding-wifi-generic_error = Impossibile configurare il tracker tramite USB.
onboarding-wifi-password_min = Inserisci almeno 8 byte oppure lascia la password vuota per una rete aperta.
calibration-unit-metric = Metrico (cm)
calibration-unit-imperial = Imperiale (ft, in)
calibration-height-measure_vr = Misura in VR
calibration-height-measured = Altezza misurata e applicata.
calibration-height-no_progress = La calibrazione dell'altezza è stata richiesta. Nessun avanzamento in tempo reale segnalato.
calibration-height-manual = Inserisci altezza manualmente
calibration-height-feet = Piedi
calibration-height-inches = Pollici
calibration-height-cm = Centimetri
calibration-height-apply = Applica altezza
calibration-height-unavailable = L'applicazione di un'altezza inserita non è disponibile in questa sessione.
calibration-height-devices_required = Per misurare l’altezza in VR, collega un visore e almeno un controller con tracciamento della posizione.
calibration-height-replace_title = Sostituire le proporzioni corporee personalizzate?
calibration-height-replace_desc = La regolazione in base all'altezza sostituisce le lunghezze personalizzate delle ossa con proporzioni basate sull'altezza.
calibration-height-replace_confirm = Sostituisci proporzioni
calibration-height-apply_error = Impossibile applicare la tua altezza.
calibration-height-start_error = Impossibile avviare la calibrazione dell'altezza.
calibration-height-cancel_error = Impossibile annullare la calibrazione dell'altezza.
calibration-height-standing = Altezza in piedi
calibration-height-eye = Altezza degli occhi in piedi
calibration-height-estimated = Stimata
calibration-height-manual_source = Inserita manualmente
calibration-height-measured_source = Misurata in VR
calibration-height-unknown = Origine sconosciuta
calibration-height-from_skeleton = Dallo scheletro
calibration-height-tip = Le modifiche si salvano automaticamente. Le lunghezze delle ossa restano invariate finché non ridimensioni lo scheletro.
calibration-height-clear = Cancella l’altezza in piedi
calibration-height-save = Salva il valore visualizzato
calibration-height-scale_standing = Ridimensiona in base all’altezza in piedi
calibration-height-scale_eye = Ridimensiona in base all’altezza degli occhi
calibration-height-scale_warning = Le lunghezze delle ossa verranno ricalcolate in base alla tua altezza in piedi. L’altezza degli occhi misurata o inserita manualmente resterà invariata.
calibration-height-reset_title = Reimpostare le lunghezze delle ossa?
calibration-height-eye_saved = Altezza degli occhi misurata. Le lunghezze delle ossa non sono cambiate.
calibration-height-skeleton = Altezza dello scheletro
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
calibration-height-adopt_skeleton_eye = Usa altezza occhi dello scheletro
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
calibration-autobone-keep_skeleton = Mantieni l’altezza dello scheletro
calibration-autobone-keep_desc = Disattiva questa opzione per stimare l’altezza degli occhi dai tuoi movimenti. La tua altezza in piedi non cambia.
calibration-autobone-eye_updated = Selezionando «Applica» salverai un’altezza degli occhi stimata di { $heightCm } cm.
calibration-autobone-eye_fallback = I movimenti non sono bastati per stimare l’altezza degli occhi, che è rimasta invariata.
calibration-proportions-grouped = Raggruppate / rapporti
calibration-proportions-precise = Lunghezze precise
calibration-proportions-adjust_ratios = Regola rapporti: { $group }
calibration-proportions-ratios_desc = Modificare un rapporto ridistribuisce le altre lunghezze di questo gruppo senza alterarne la lunghezza totale.
calibration-proportions-reset_title = Ripristinare le proporzioni corporee?
calibration-proportions-reset_desc = Le lunghezze personalizzate delle ossa verranno sostituite dai valori predefiniti per l'altezza configurata.
calibration-proportions-reset_button = Ripristina predefiniti…
calibration-proportions-import = Importa JSON…
calibration-proportions-export = Esporta JSON…
calibration-proportions-empty = Nessuna misura corporea è stata segnalata per il profilo attivo.
calibration-proportions-grouped_hint = Regola la lunghezza complessiva di un gruppo o il modo in cui sono suddivise le sue singole parti.
calibration-proportions-precise_hint = Inserisci le singole misure in centimetri.
calibration-proportions-editing_unavailable = La modifica delle misure non è disponibile in questa sessione.
calibration-proportions-save_error = Impossibile salvare questa misura.
calibration-proportions-reset_error = Impossibile ripristinare le proporzioni corporee.
calibration-proportions-import_error = Impossibile importare body-proportions.json.
calibration-proportions-export_error = Impossibile esportare body-proportions.json.
calibration-proportions-export_title = Esporta le proporzioni corporee
calibration-proportions-export_format = Formato di esportazione
calibration-proportions-export_format_current = Scheletro attuale
calibration-proportions-export_format_v21 = v21 (precedente)
calibration-proportions-export_saved = Salvato in { $path }.
calibration-proportions-import_applied = Proporzioni corporee applicate.
calibration-proportions-import_converted = Le proporzioni corporee sono state convertite e applicate. I vecchi offset di testa, controller e tracker non hanno equivalenti; al loro posto viene usata la geometria dello scheletro attuale.
calibration-proportions-export_v21_note = v21 unisce i segmenti della vita e l'altezza della caviglia nelle vecchie lunghezze. I rapporti separati della vita e i perni delle caviglie non vengono conservati.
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
calibration-autobone-unavailable_desc = Il livello di compatibilità della riscrittura del server della Fase 1 può segnalare la disponibilità di AutoBone, ma non lo esegue. La registrazione delle pose e l'ottimizzazione multi-epoca completa sono previste per la Fase 2.
calibration-autobone-alternative = Scala lo scheletro in base alla tua altezza oppure regola manualmente le singole misure.
calibration-autobone-scaled = Proporzioni scalate
calibration-autobone-readiness-title = Stato dei tracker
calibration-autobone-intro = Se le ginocchia puntano nella direzione sbagliata, calibra prima il montaggio. Una statura errata altera le stime.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Tutti i tracker necessari stanno trasmettendo e sono pronti per la registrazione.
calibration-autobone-readiness-not_ready = AutoBone richiede un visore VR o un tracker per la testa attivo (Driver / OSC), un tracker per il torso e i tracker per la parte superiore e inferiore di entrambe le gambe. Gli scheletri VMC sono esclusi.
calibration-autobone-readiness-head_pos = Posizione testa
calibration-autobone-readiness-head_rot = Rotazione testa
calibration-autobone-readiness-torso = Tracker torso
calibration-autobone-readiness-legs = Parte superiore e inferiore delle gambe
calibration-autobone-readiness-paused = Riprendi il tracciamento prima di avviare AutoBone.
calibration-autobone-readiness-busy = Attendi prima il completamento della calibrazione dell'altezza o del montaggio.
calibration-autobone-preserve_height-label = Mantieni l'altezza attuale in piedi
calibration-autobone-preserve_height-desc = Mantiene fissa per impostazione predefinita l'altezza configurata. Disattiva questa opzione per consentire ad AutoBone di stimare anche l'altezza quando il movimento registrato la vincola in modo significativo.
calibration-autobone-guide-title = Passaggi per la registrazione (40 secondi)
calibration-autobone-guide-step_1 = 1. Stai dritto e guarda avanti per 4 secondi.
calibration-autobone-guide-step_2 = 2. Tieni i piedi ben appoggiati a terra. Fai uno squat leggero, allunga la mano verso un ginocchio e poi verso l’altro, quindi fai un altro squat.
calibration-autobone-guide-step_3 = 3. Riprendi la posizione iniziale e resta fermo fino alla fine del conto alla rovescia.
calibration-autobone-start = Avvia registrazione
calibration-autobone-recording-title = Registrazione del movimento
calibration-autobone-cue-timer = Tempo rimasto: { $seconds } s
calibration-autobone-recording-knees = Fai due squat senza sforzarti. Rialzati dopo ciascuno.
calibration-autobone-recording-left = Ruota leggermente a sinistra e allunga la mano verso il ginocchio sinistro. Rialzati.
calibration-autobone-recording-right = Ruota leggermente a destra e allunga la mano verso il ginocchio destro. Rialzati.
calibration-autobone-recording-lower = Se ti è comodo, abbassa ancora un po’ il bacino e poi raddrizzati.
calibration-autobone-recording-repeat = Fai altri due squat leggeri. Tieni i talloni a terra.
calibration-autobone-recording-return = Riprendi ora la posizione iniziale. Resta fermo anche se termini in anticipo.
calibration-autobone-recording-phase-startNeutral = Stai dritto e guarda avanti.
calibration-autobone-recording-phase-endNeutral = Torna alla posizione neutra e rimani fermo…
calibration-autobone-recording-timer = { $elapsed } / { $total } s
calibration-autobone-recording-frames = { $frames } fotogrammi sincronizzati
calibration-autobone-recording-coverage = ΔY testa { $hmdCm } cm · Piegamento ginocchia { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Termina in anticipo
calibration-autobone-processing-title = Ottimizzazione delle proporzioni corporee
calibration-autobone-processing-step = Iterazione { $step } / { $total } · RMS caviglia { $rmsCm } cm
calibration-autobone-review-title = Verifica stime di AutoBone
calibration-autobone-review-weak = Alcune lunghezze si basano su proporzioni tipiche o hanno raggiunto un limite. Se non corrispondono, verifica statura e montaggio e registra di nuovo.
calibration-autobone-review-subtitle = Se i piedi scivolano meno, le proporzioni si adattano meglio a questa registrazione. Controlla le lunghezze prima di applicarle. Il profilo è invariato.
calibration-autobone-review-contact = Le posizioni stimate delle caviglie sono variate. Se hai tenuto i piedi fermi, controlla le nuove lunghezze e applicale. Se hai fatto un passo, registra di nuovo.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Scivolamento del piede solo FK (questa registrazione)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Spostamento stimato della caviglia (modello ad altezza caviglia fissa)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Copertura della registrazione
calibration-autobone-metric-samples-value = { $usable } / { $total } fotogrammi · { $bands } fasce spinali
calibration-autobone-height-updated = Altezza in piedi stimata: { $heightCm } cm (verrà salvata al momento dell'applicazione).
calibration-autobone-height-fallback = L'altezza in piedi è stata mantenuta invariata perché questa registrazione non ha vincolato a sufficienza l'altezza degli occhi.
calibration-autobone-support-dataDriven = Basato sui dati
calibration-autobone-support-bandCoupled = Accoppiato per fascia
calibration-autobone-support-priorGuided = Guidato da valori a priori
calibration-autobone-support-clamped = Limitato
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Applica proporzioni
calibration-autobone-redo = Registra di nuovo
calibration-autobone-discard = Scarta
calibration-autobone-applied = Proporzioni AutoBone applicate al tuo profilo.
calibration-autobone-retry = Riprova
calibration-autobone-dismiss = Chiudi
calibration-autobone-action_error = Impossibile completare questa azione di AutoBone.
calibration-autobone-failure-title = Impossibile completare AutoBone
calibration-autobone-failure-WorkerUnavailable = Il processo in background di AutoBone non è disponibile.
calibration-autobone-failure-MissingTrackers = I tracker richiesti per testa, torso o gambe hanno interrotto la trasmissione durante la registrazione.
calibration-autobone-failure-InterruptedByReset = La registrazione è stata interrotta da un ripristino dello scheletro.
calibration-autobone-failure-InterruptedByPause = La registrazione è stata interrotta perché il tracciamento è stato messo in pausa.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone è stato interrotto perché le impostazioni del profilo o le assegnazioni sono cambiate.
calibration-autobone-failure-SourceChanged = Una o più sorgenti dei tracker sono cambiate o si sono riconnesse durante la registrazione.
calibration-autobone-failure-HmdTrackingUnstable = Il tracciamento del visore ha subito uno scatto imprevisto; verifica la stabilità del tracciamento e riprova.
calibration-autobone-failure-InsufficientData = Non sono stati acquisiti abbastanza fotogrammi sincronizzati.
calibration-autobone-failure-InsufficientMovement = Non è stato rilevato un movimento sufficiente di squat, piegamento delle ginocchia o del torso.
calibration-autobone-failure-HighResidual = Le nuove lunghezze non hanno ridotto abbastanza lo scarto tra il modello e la registrazione. Controlla la statura inserita e il fissaggio delle cinghie.
calibration-autobone-failure-FkRegression = Secondo i calcoli, con le nuove lunghezze i piedi scivolerebbero di più. Controlla la statura inserita e il fissaggio delle cinghie.
calibration-autobone-failure-InfeasibleBounds = La geometria registrata è in conflitto con i limiti fisici delle ossa.
calibration-autobone-failure-NumericalFailure = L'ottimizzazione ha riscontrato valori numerici instabili.
calibration-autobone-failure-Cancelled = La calibrazione AutoBone è stata annullata.
calibration-autobone-failure-WorkerFailed = Il processo in background di AutoBone si è interrotto in modo imprevisto.
calibration-mounting-blocker-full_reset = Stai in piedi dritto, guarda dritto davanti a te ed esegui un reset completo prima di avviare la calibrazione del montaggio.
calibration-mounting-blocker-no_trackers = Collega e assegna almeno un tracker attivo prima di calibrare il montaggio.
calibration-mounting-blocker-positional_head = Il montaggio con passo richiede un visore o un tracker per la testa con tracciamento posizionale.
calibration-mounting-auto_hint = Avvia il conto alla rovescia e mantieni la posa fino al termine.
calibration-mounting-fingers = Tieni i polsi dritti e distendi le dita in linea con gli avambracci.
calibration-mounting-toes = Tieni le dita dei piedi distese e appoggiate a terra. Non piegarle.
glove_calibration-title = Calibrazione dei guanti
glove_calibration-prepare = Prima esegui un ripristino completo e calibra il montaggio dei tracker delle dita. Entrambi i passaggi includono tutte le mani tracciate.
glove_calibration-trackers = Collega un tracker da polso e almeno un tracker da dito sulla stessa mano. Verifica le assegnazioni e lo stato del tracciamento.
glove_calibration-open-hint = 1 di 2. Apri le mani e distendi le dita. Non muoverti fino alla fine del conto alla rovescia.
glove_calibration-open = Acquisisci le mani aperte
glove_calibration-fist-hint = 2 di 2. Stringi i pugni fino alla fine del conto alla rovescia. La calibrazione verrà salvata.
glove_calibration-fist = Acquisisci i pugni e salva
glove_calibration-clear-hint = Eliminare la calibrazione dei guanti salvata in questo profilo per entrambe le mani? Dovrai acquisire di nuovo entrambe le pose.
glove_calibration-clear = Elimina calibrazione
glove_calibration-cleared = Calibrazione dei guanti eliminata.
glove_calibration-saved = Calibrazione dei guanti applicata. I tracker temporanei la conservano solo per questa sessione.
glove_calibration-recapture = Acquisisci di nuovo le mani aperte. Usa gli stessi tracker per entrambe le pose.
glove_calibration-bend = Non hai piegato abbastanza le dita. Stringi di più i pugni e riprova.
calibration-mounting-front = Di fronte
calibration-mounting-side = Di lato
calibration-mounting-feet_detail = Dettaglio dei piedi
calibration-mounting-alignment = Guarda dritto davanti a te. Tieni i piedi alla larghezza dei fianchi e le ginocchia alla stessa distanza tra loro, rivolte nella direzione delle punte dei piedi.
calibration-mounting-live = La tua posa
calibration-mounting-step_hint = Resta fermo e guarda dritto davanti a te prima di iniziare. Fai un passo dritto in avanti, fermati e resta immobile mentre vengono calcolati gli orientamenti dei tracker.
calibration-mounting-step_start = Avvia montaggio con passo
calibration-mounting-step_canceled = Montaggio con passo annullato.
calibration-mounting-step_no_progress = Il montaggio con passo è stato richiesto. Non è stato ancora segnalato alcun avanzamento in tempo reale.
calibration-mounting-manual-no_orientation = Nessun orientamento segnalato
calibration-mounting-manual-hint = Usa i tasti freccia quando una direzione è selezionata oppure inserisci un angolo personalizzato.
calibration-mounting-manual-gamepad_hint = Usa i tasti freccia o il D-pad per scegliere una direzione. Conferma per applicare.
calibration-mounting-manual-custom_yaw = Yaw personalizzato (gradi)
calibration-mounting-manual-apply = Applica orientamento
calibration-mounting-manual-keep = Mantieni questo orientamento durante la calibrazione con posa o passo
calibration-mounting-manual-fixed = Orientamento fisso
calibration-mounting-manual-unfixed = Non fisso
calibration-mounting-manual-fixed_hint = La calibrazione con posa e passo salta questo tracker.
calibration-mounting-manual-unfixed_hint = La calibrazione con posa o passo può aggiornare questo orientamento.
calibration-mounting-manual-assign_first = Assegna questo tracker a una parte del corpo per modificarne il montaggio.
calibration-mounting-manual-lock_current = Fissa orientamento attuale
calibration-mounting-manual-unlock = Rimuovi orientamento fisso
calibration-mounting-manual-unavailable = Le modifiche all'orientamento di montaggio non sono disponibili in questa sessione.
calibration-mounting-manual-save_error = Impossibile salvare l'orientamento di montaggio.
calibration-mounting-select_error = Impossibile selezionare il metodo di montaggio.
tracker-detail-unavailable = Il tracker non è più disponibile
tracker-detail-hardware_radio = Hardware e radio
tracker-detail-voltage = Tensione batteria
tracker-detail-charging = In carica
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Abilita prima l'uso del magnetometro nelle impostazioni del tracker.
tracker-detail-save_offset = Salva offset
tracker-detail-forget_unavailable = La rimozione dei dispositivi Wi-Fi non è disponibile.
tracker-detail-extra_unavailable = I controlli aggiuntivi del tracker non sono disponibili.
tracker-detail-info_error = Impossibile caricare le informazioni del tracker.
tracker-detail-telemetry_error = Impossibile caricare la telemetria del tracker.
dongle-detail-unavailable = Il dongle non è più disponibile
dongle-detail-save_name = Salva nome
dongle-detail-rename_unavailable = La ridenominazione di questo dongle non è disponibile.
dongle-detail-info_error = Impossibile caricare le informazioni del dongle.
dongle-detail-paired_unavailable = I dettagli dei tracker associati non sono disponibili.
dongle-detail-telemetry_error = Impossibile caricare la telemetria del ricevitore.
dongle-detail-tracker_details = Dettagli del tracker
firmware-update-title = Aggiornamento firmware
firmware-update-description = Aggiorna i tracker compatibili tramite Wi-Fi o USB. Mantienili alimentati e connessi fino al completamento dell'aggiornamento.
firmware-update-unavailable = Gli aggiornamenti firmware non sono disponibili su questo host.
firmware-update-available = Aggiornamenti disponibili
firmware-update-checking = Ricerca di versioni compatibili per i tracker connessi…
firmware-update-none = Nessun aggiornamento compatibile disponibile per i tracker connessi.
firmware-update-local_file = Scegli firmware locale (.bin)…
firmware-update-local_selected = Immagine selezionata: { $name }
firmware-update-unknown_version = Versione sconosciuta
firmware-update-version_change = { $current } a { $available }
firmware-update-queue_selected = Metti in coda gli aggiornamenti selezionati
firmware-update-queue_title = Coda aggiornamenti
firmware-update-retry = Riprova
firmware-transport-ota = ESP OTA (porta TCP { $port })
firmware-transport-serial = Seriale ({ $port })
firmware-stage-queued = In coda
firmware-stage-downloading = Download del firmware
firmware-stage-connecting = Connessione
firmware-stage-authenticating = Autenticazione
firmware-stage-waiting-for-bootloader = In attesa del bootloader
firmware-stage-uploading = Caricamento
firmware-stage-verifying = Verifica del firmware
firmware-stage-rebooting = Riavvio del tracker
firmware-stage-provisioning = Configurazione Wi-Fi
firmware-stage-complete = Completato
firmware-stage-failed = Non riuscito
firmware-tool-intro = Compila o seleziona un firmware per la scheda e l'IMU del tuo tracker, quindi eseguine il flash tramite una connessione supportata.
firmware-tool-unavailable = La compilazione e il flash del firmware non sono disponibili su questo host.
firmware-tool-step-configure = Configura
firmware-tool-step-build = Compila
firmware-tool-step-target = Scegli dispositivo
firmware-tool-step-flash = Flash
firmware-tool-current = (attuale)
firmware-tool-board_imu = Scheda e IMU
firmware-tool-loading_sources = Caricamento delle sorgenti firmware…
firmware-tool-reload_sources = Ricarica sorgenti firmware
firmware-tool-no_sources = Nessuna sorgente firmware disponibile.
firmware-tool-choose_source = Scegli una sorgente firmware
firmware-tool-choose_board = Scegli la tua scheda
firmware-tool-choose_imu = Scegli l'IMU
firmware-tool-build_button = Compila firmware
firmware-tool-select_local_bin = Seleziona immagine .bin locale…
firmware-tool-back_configure = Torna alla configurazione
firmware-tool-retry_build = Riprova compilazione
firmware-tool-choose_device = Scegli un dispositivo
firmware-tool-built_image = Immagine compilata: { $label }
firmware-tool-no_targets = Nessun dispositivo compatibile trovato. Collega la scheda tramite USB o accendi un tracker compatibile con OTA.
firmware-tool-boot_button_hint = Metti la scheda in modalità bootloader usando il pulsante di boot prima del flash.
firmware-tool-unknown_board_hint = Impossibile rilevare il tipo di scheda tramite questa porta. Verifica che la scheda collegata corrisponda all'immagine.
firmware-tool-wifi_after_flash = Configura Wi-Fi dopo il flash
firmware-tool-wifi_usb_hint = Le credenziali vengono inviate al tracker tramite USB, non al servizio di compilazione.
firmware-tool-keep_powered = Mantieni il dispositivo alimentato e connesso durante il flash.
firmware-tool-change_config = Modifica configurazione
firmware-tool-flash_wifi = Esegui flash tramite Wi-Fi
firmware-tool-flash_usb = Esegui flash tramite USB
firmware-tool-retry_flash = Riprova flash
firmware-tool-build_another = Compila un'altra immagine

# Diagnostic charts

charts-history_window = Finestra cronologia
charts-now = Ora
charts-no_samples = Nessun campione in questa finestra
charts-latest_samples = Ultimi campioni
charts-seconds_ago = { $seconds } s fa
charts-telemetry_unavailable = La telemetria in tempo reale non è disponibile
charts-telemetry_waiting = In attesa della telemetria del tracker
charts-receiver_unavailable = La telemetria del ricevitore non è disponibile
charts-receiver_waiting = In attesa della telemetria del ricevitore
charts-rotation_euler = { $label } (Eulero)
charts-gyro_mag = Giroscopio / magnetometro
charts-radio_rssi_loss = RSSI radio / perdita pacchetti
charts-min_max = Min/Max
charts-series_loss = Perdita
charts-column_gap = Gap
charts-packet_gaps = Gap e perdite di pacchetti
charts-no_receiver_history = Nessuna cronologia del ricevitore
charts-no_gaps = Nessun gap rilevato in questa finestra
charts-gaps_summary =
    { $count ->
    [one] 1 gap in questa finestra · Barre basse: in ritardo · Barre alte: persi
    *[other] { $count } gap in questa finestra · Barre basse: in ritardo · Barre alte: persi
    }
charts-packets_dropped = { $count } persi
charts-no_confirmed_loss = nessuna perdita di pacchetti confermata
charts-gap_timeline_label = Cronologia dei gap di pacchetti. Usa i tasti freccia per esaminare gli eventi.
charts-observed_outage = interruzione rilevata
tracker-detail-assign_error = Impossibile modificare l'assegnazione del tracker.
tracker-detail-mag_error = Impossibile modificare l'uso del magnetometro.
tracker-detail-offset_error = Impossibile salvare l'offset dell'osso.
tracker-detail-forget_error = Impossibile rimuovere il tracker Wi-Fi.
tracker-detail-mag_unsupported = Questo tracker non dispone di un magnetometro.
dongle-detail-rename_error = Impossibile rinominare il dongle.
calibration-mounting-calibrate_error = Impossibile calibrare il montaggio.
calibration-mounting-full_reset_error = Impossibile eseguire il reset completo.
calibration-mounting-countdown = Conto alla rovescia montaggio
calibration-mounting-stand_upright_hint = Stai in piedi dritto e guarda dritto davanti a te prima di premere.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Ripristina predefiniti
preview-enable_render = Abilita rendering
preview-hidden_click_to_enable = Fai clic per riattivare l'anteprima 3D
tracker-rotation-raw = Rotazione grezza
tracker-rotation-output = Rotazione in uscita
tracker-settings-model_preview-hide = Nascondi
tracker-settings-model_preview-show = Mostra anteprima 3D
widget-skeleton_visualizer-pause = Pausa
widget-skeleton_visualizer-resume = Riprendi
onboarding-assign_trackers-undo = Annulla
onboarding-assign_trackers-reset_confirm_count = Tutti i { $count } tracker assegnati verranno rimossi dall'assegnazione. Puoi annullare questa operazione subito dopo.
onboarding-assign_trackers-reset_undone = Assegnazioni precedenti ripristinate.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Importa da SlimeVR
official-import-description = Importa proporzioni corporee, assegnazioni e orientamento dei tracker, impostazione della calibrazione continua e uscite OSC/VMC. Per SlimeVR v21 (autonomo o Steam) scegli vrconfig.yml. Per la versione autonoma v22 usa la cartella di configurazione contenente global.json.
official-import-rescan = Ripeti scansione
official-import-choose_file = Scegli file…
official-import-file_too_large = Il file di configurazione selezionato è troppo grande per essere letto.…
official-import-mode-new_profile = Importa in un nuovo profilo
official-import-mode-new_profile_desc = Crea e passa a un profilo importato separato invece di sovrascrivere il profilo attivo.
official-import-profile_name = Nome del nuovo profilo
official-import-profile_name_placeholder = importato
official-import-detected_heading = Installazioni di SlimeVR rilevate
official-import-detected_scanning = Scansione delle cartelle di configurazione standard di SlimeVR…
official-import-detected_empty = Nessuna cartella di configurazione di SlimeVR è stata rilevata nei percorsi standard. Scegli un file vrconfig.yml o JSON v22, oppure inserisci un percorso di cartella qui sotto.
official-import-badge-classic = vrconfig.yml (formato { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Importa
official-import-path_placeholder = Percorso di vrconfig.yml o della cartella di configurazione di SlimeVR v22…
official-import-import_path = Percorso di importazione
official-import-summary-height = Altezza { $heightCm } cm ({ $bones } ossa personalizzate)
official-import-summary-bones_only = { $bones } ossa personalizzate
official-import-summary-trackers = { $assigned }/{ $total } tracker assegnati
official-import-result-title = Importato nelle impostazioni "{ $settingsProfile }" e nell'utente "{ $userProfile }"
official-import-serial-autoscroll = Scorrimento automatico
official-import-serial-copy = Copia
official-import-serial-copied = Copiato
official-import-serial-set_wifi = Configura Wi-Fi…
official-import-serial-wifi_title = Configura Wi-Fi del tracker
official-import-serial-wifi_desc = Invia le credenziali della rete Wi-Fi tramite seriale USB al tracker ESP collegato.
official-import-serial-wifi_ssid = SSID della rete
official-import-serial-wifi_password = Password

# First-close tray choice & desktop preferences
tray_first_close-title = Chiudere { -app-name }?
tray_first_close-description = Scegli cosa succede quando chiudi la finestra di { -app-name }. Puoi modificare questa opzione in qualsiasi momento in Impostazioni → Comportamento → Comportamento alla chiusura.
tray_first_close-minimize = Riduci nell'area di notifica
tray_first_close-quit = Esci da { -app-name }
tray_first_close-remember = Ricorda la mia scelta
settings-interface-behavior-close_behavior = Comportamento alla chiusura
settings-interface-behavior-close_behavior-description = Scegli cosa succede quando fai clic sul pulsante di chiusura della finestra principale.
settings-interface-behavior-close_behavior-ask = Chiedi ogni volta
settings-interface-behavior-close_behavior-minimize = Riduci nell'area di notifica
settings-interface-behavior-close_behavior-quit = Esci direttamente
settings-sidebar-about = Informazioni
settings-sidebar-about_updates = Informazioni e aggiornamenti
settings-about-description = Dettagli del progetto, aggiornamenti dell’app, metadati di compilazione, esclusione di responsabilità e licenze.
settings-about-project = Progetto
settings-about-source = Codice sorgente di { -app-name }
settings-about-releases = Versioni dell’app
settings-about-firmware = Firmware SlimeNRF
settings-about-tracker_source = Codice sorgente del tracker
settings-about-receiver_source = Codice sorgente del ricevitore
settings-about-firmware_releases = Versioni del firmware
settings-about-link_failed = Impossibile aprire il link. Copia l’indirizzo.
settings-about-build_time = Data e ora di compilazione
settings-about-git_sha = Commit di compilazione (SHA)
settings-about-disclaimer-title = Esclusione di responsabilità
settings-about-disclaimer-body = { -app-name } è una versione di terze parti di SlimeVR Server, riscritta, modificata e distribuita con un nome diverso. Questa versione non è affiliata a SlimeVR, che non la approva né la supporta. SlimeVR non è responsabile dei problemi di questa versione. Segnalali a questo progetto. Tutti i nomi e i marchi appartengono ai rispettivi proprietari.
settings-interface-behavior-gamepad_navigation = Navigazione con gamepad
settings-interface-behavior-gamepad_navigation-description = Consenti ai gamepad collegati di navigare nell'interfaccia di { -app-name }.
settings-sidebar-maintenance = Manutenzione componenti aggiuntivi
settings-maintenance-description = Gestisci i driver di SteamVR, le scorciatoie dei controller e gli strumenti di manutenzione.
settings-maintenance-driver-title = Driver OpenVR di SteamVR
settings-maintenance-driver-update_failed_title = Registrazione del driver OpenVR di SteamVR non riuscita
settings-maintenance-driver-update_running = Chiudi SteamVR e seleziona «{ firmware_tool-retry }» per installare la versione corretta del driver di { -app-name }.
settings-maintenance-driver-update_missing = Configurazione di SteamVR non trovata. Avvia SteamVR una volta, poi chiudilo e seleziona «{ firmware_tool-retry }» affinché { -app-name } possa registrare il driver.
settings-maintenance-driver-update_failed = { -app-name } non è riuscito ad aggiornare il driver di SteamVR.
settings-maintenance-driver-update_ignore = Ignora
settings-maintenance-driver-update_ignore_hint = Se al momento non hai bisogno di SteamVR (ad esempio se usi OSC con un visore standalone), seleziona «{ settings-maintenance-driver-update_ignore }» per saltare la registrazione del driver. Potrai registrarlo manualmente più tardi in { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Gestisci il driver { -bundled-driver-name } incluso e passa tra { -bundled-driver-name } e il driver SlimeVR senza privilegi di amministratore.
settings-maintenance-steamvr-runtime = Runtime di SteamVR
settings-maintenance-driver-rust = Driver incluso ({ -bundled-driver-name })
settings-maintenance-driver-official = Driver SlimeVR
settings-maintenance-driver-conflict = Sia il driver { -bundled-driver-name } che il driver SlimeVR sono abilitati. Passa a uno solo dei due per evitare tracker virtuali duplicati.
settings-maintenance-driver-actions = Azioni del driver
settings-maintenance-driver-actions-description = Le modifiche avranno effetto dopo il riavvio di SteamVR, se è attualmente in esecuzione.
settings-maintenance-driver-register = Registra e abilita
settings-maintenance-driver-unregister = Rimuovi registrazione
settings-maintenance-driver-registered = Registrato
settings-maintenance-driver-version_bundled = Incluso v{ $version }
settings-maintenance-driver-version_mismatch = Registrato v{ $registered } · Incluso v{ $bundled }
settings-maintenance-driver-register_only = Registra
settings-maintenance-driver-flatpak = Il driver viene registrato all'avvio sia per Steam nativo sia per Steam tramite Flatpak. Rimuovi la registrazione per interrompere la registrazione automatica. Registra di nuovo il driver per riattivarla.
settings-maintenance-driver-possible_conflict = Sia il driver { -bundled-driver-name } sia il driver SlimeVR sono registrati. Abilitane solo uno in SteamVR per evitare tracker duplicati.
settings-maintenance-driver-switch_rust = Usa { -bundled-driver-name }
settings-maintenance-driver-switch_official = Passa a SlimeVR
settings-maintenance-state-running = In esecuzione
settings-maintenance-state-not_running = Non in esecuzione
settings-maintenance-state-enabled = Abilitato
settings-maintenance-state-disabled = Disabilitato
settings-maintenance-state-blocked = Bloccato
settings-maintenance-state-not_installed = Non installato
settings-maintenance-bindings-title = Scorciatoie dei controller SteamVR
settings-maintenance-bindings-status = Servizio scorciatoie
settings-maintenance-bindings-autostart = Attiva automaticamente all’avvio di SteamVR
settings-maintenance-bindings-autostart-description = Nelle associazioni dei controller di SteamVR, seleziona { -app-name } per assegnare i pulsanti al ripristino, alla calibrazione del posizionamento e alla pausa del tracciamento.
settings-maintenance-bindings-actions = Diagnostica avanzata
settings-maintenance-bindings-start = Avvia
settings-maintenance-bindings-stop = Arresta
settings-maintenance-bindings-restart = Riavvia
settings-maintenance-bindings-disable = Disabilita
settings-maintenance-bindings-state-running = In esecuzione
settings-maintenance-bindings-state-waiting_for_steamvr = In attesa di SteamVR
settings-maintenance-bindings-state-stopped = Arrestato
settings-maintenance-bindings-state-disabled = Disabilitato
settings-maintenance-bindings-state-failed = Non riuscito
settings-maintenance-bindings-retry-paused = I tentativi automatici sono terminati. Riavvia il servizio scorciatoie o SteamVR per riprovare.
settings-maintenance-bindings-unresponsive = OpenVR non risponde. Se il problema persiste, riavvia { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR non è in esecuzione. Le scorciatoie si attiveranno automaticamente all’avvio di SteamVR.
settings-maintenance-bindings-feedback-steamvr_required = Per attivare manualmente le scorciatoie, avvia prima SteamVR.
settings-maintenance-tools-title = Strumenti di manutenzione del sistema
settings-maintenance-tools-description = Le eccezioni di Windows Firewall e i driver ESP USB-seriale richiedono i privilegi di amministratore e vengono eseguiti in una finestra di console separata e visibile per evitare l'elevazione silenziosa e falsi positivi dell'antivirus.
settings-maintenance-tools-external = Strumenti esterni
settings-maintenance-tools-external-description = Avvia la console interattiva degli strumenti inclusa o apri la cartella dell'applicazione.
settings-maintenance-tools-open_script = Apri console strumenti
settings-maintenance-tools-open_app_dir = Apri cartella app
settings-maintenance-backup-title = Backup e ripristino
settings-maintenance-backup-mobile_title = Backup della configurazione
settings-maintenance-backup-description = Esporta profili, assegnazioni dei tracker e impostazioni dell’app in un archivio .zip portatile o ripristina un backup precedente.
settings-maintenance-backup-mobile_description = Ripristina profili, assegnazioni dei tracker e impostazioni dell’app da un backup .zip portatile creato su desktop.
settings-maintenance-backup-include_media = Includi modelli VRM e suoni personalizzati
settings-maintenance-backup-include_media-description = Aggiunge gli avatar VRM salvati e i file audio personalizzati all’archivio di backup (aumenta la dimensione del file).
settings-maintenance-backup-actions = Archivio di configurazione
settings-maintenance-backup-actions-description = Il ripristino di un backup salva prima automaticamente una copia di sicurezza delle impostazioni attuali.
settings-maintenance-backup-export = Esporta backup (.zip)
settings-maintenance-backup-import = Importa backup (.zip)
settings-maintenance-backup-save_title = Esporta backup configurazione
settings-maintenance-backup-open_title = Importa backup configurazione
settings-maintenance-backup-filter = Backup configurazione (.zip)
settings-maintenance-backup-too_large = Il backup selezionato supera il limite di { $maxMb } MB.
settings-maintenance-backup-exported = Esportati { $files } file in { $path }.
settings-maintenance-backup-exported_count = Backup configurazione esportato ({ $files } file).
settings-maintenance-backup-import-confirm_title = Ripristinare il backup della configurazione?
settings-maintenance-backup-import-confirm_body = Questo backup è stato creato il { $date } ({ -app-name } { $version }) e contiene { $files } file ({ $media } file multimediali). Le impostazioni attuali verranno salvate automaticamente prima del ripristino.
settings-maintenance-backup-import-confirm_action = Ripristina backup
settings-maintenance-backup-import-cancel = Annulla
settings-maintenance-backup-imported = Ripristinati { $files } file dal backup. Una copia di sicurezza delle impostazioni precedenti è stata salvata automaticamente.
settings-maintenance-backup-imported_partial = Ripristinati { $files } file dal backup, ma alcune voci dell’archiviazione locale dell’app non sono state ripristinate: { $error }. Una copia di sicurezza delle impostazioni precedenti è stata salvata automaticamente.
settings-maintenance-unregister_all-title = Rimuovi tutte le integrazioni di sistema
settings-maintenance-unregister_all-description = Prepara questa installazione alla rimozione annullando la registrazione del driver SteamVR, disattivando l’avvio automatico con SteamVR, disattivando l’avvio all’accesso e pulendo i file bridge Flatpak quando sicuro. Calibrazione, profili e dati utente non vengono mai eliminati.
settings-maintenance-unregister_all-description_login_only = Prepara questa installazione alla rimozione disattivando l’avvio all’accesso. Calibrazione, profili e dati utente non vengono mai eliminati.
settings-maintenance-unregister_all-field = Pulizia pre-disinstallazione
settings-maintenance-unregister_all-field-description = Rimuove le registrazioni del sistema operativo e di SteamVR mantenendo intatti tutti i dati personali e i profili.
settings-maintenance-unregister_all-action = Rimuovi tutte le integrazioni
settings-maintenance-unregister_all-confirm_title = Rimuovere tutte le integrazioni di sistema?
settings-maintenance-unregister_all-confirm_body = Annullerà la registrazione del driver OpenVR SteamVR, disattiverà Avvia con SteamVR e Avvia all’accesso e rimuoverà le cartelle bridge Flatpak quando SteamVR è chiuso. I tuoi profili utente, la calibrazione e i dati personali restano invariati.
settings-maintenance-unregister_all-confirm_body_login_only = Disattiverà Avvia all’accesso. I tuoi profili utente, la calibrazione e i dati personali restano invariati.
settings-maintenance-unregister_all-confirm_action = Rimuovi tutto
settings-maintenance-unregister_all-success = Tutte le integrazioni di sistema sono state rimosse. Profili, calibrazione e dati personali non sono stati modificati.
settings-maintenance-unregister_all-partial = Alcune integrazioni di sistema non sono state rimosse: { $details }. Gli altri passaggi sono riusciti e i tuoi dati personali non sono stati modificati.
settings-maintenance-unregister_all-failed = Impossibile rimuovere le integrazioni di sistema: { $details }. Profili, calibrazione e dati personali non sono stati modificati.
settings-maintenance-unregister_all-step-driver = Driver SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = Avvia con SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Avvia all’accesso
settings-shortcuts-registration_failed = Impossibile registrare una o più scorciatoie globali nel sistema.
settings-interface-behavior-start_with_steamvr = Avvia con SteamVR
settings-interface-behavior-start_with_steamvr-description = Registra { -app-name } come app overlay di avvio di SteamVR in modo che si avvii automaticamente all'avvio di SteamVR.
settings-interface-behavior-close_with_steamvr = Chiudi con SteamVR
settings-interface-behavior-close_with_steamvr-description = Chiudi automaticamente { -app-name } dopo la chiusura di SteamVR durante una sessione.
settings-interface-behavior-steamvr_overlay = App in sovrimpressione di SteamVR
settings-interface-behavior-steamvr_overlay-description = La dashboard di SteamVR mostra la finestra di { -app-name } sul desktop.
settings-interface-behavior-steamvr_tracker_alerts = Avvisi di disconnessione dei tracker
settings-interface-behavior-steamvr_tracker_alerts-description = Mostra un avviso in VR quando un tracker si disconnette o si riconnette.
settings-interface-behavior-steamvr_hid_tracker_alerts = Includi i tracker HID
settings-interface-behavior-steamvr_low_battery_alerts = Avvisi di batteria scarica dei tracker
settings-interface-behavior-steamvr_calibration_guide = Guida alla calibrazione in VR
settings-interface-behavior-steamvr_calibration_guide-description = Mostra le istruzioni di calibrazione nel visore. Puoi avviare la calibrazione dal desktop anche se l’app in sovrimpressione è disattivata.

## Windows installer
installer-group-steamvr = Integrazione SteamVR:
installer-group-system = Opzioni di sistema (firewall ed ESP richiedono privilegi di amministratore):
installer-task-steamvr_keep = Mantieni invariato il driver SteamVR esistente (sicuro mentre la VR è in esecuzione)
installer-task-steamvr_install = Installa / aggiorna e abilita il driver { -bundled-driver-name } (disabilita il driver SlimeVR se presente)
installer-task-firewall = Aggiungi / aggiorna le eccezioni di Windows Firewall
installer-task-esp = Installa i driver USB per ESP (solo per tracker Wi-Fi, non servono con un ricevitore)
installer-uninstall-title = Disinstalla { -app-name }
installer-uninstall-desc = Scegli gli elementi aggiuntivi da rimuovere durante la disinstallazione di { -app-name }. Le impostazioni e i dati di calibrazione vengono mantenuti per impostazione predefinita.
installer-uninstall-purge-label = Elimina tutte le impostazioni personali e i dati dell'app
installer-uninstall-purge-hint = Rimuove profili di calibrazione, proporzioni corporee, modelli VRM, plugin installati e dati locali in:
installer-uninstall-firewall-label = Rimuovi le regole di Windows Firewall di { -app-name }
installer-uninstall-firewall-hint = Richiede la conferma dell'amministratore. Rifiutare la richiesta non annullerà la disinstallazione.
installer-uninstall-continue = Disinstalla
installer-uninstall-purge-confirm = Sei sicuro di voler eliminare definitivamente tutte le impostazioni, i profili di calibrazione, le proporzioni corporee, i modelli VRM e i plugin di { -app-name }? Questa operazione non può essere annullata.

## Upstream parity & quality additions
settings-serial-clear_pairing = Cancella abbinamento
settings-serial-clear_pairing-confirm = Cancellare l'abbinamento su { $tracker }?
settings-serial-clear_pairing-loss = I collegamenti ai tracker abbinati salvati su questo dispositivo verranno eliminati.
home-sort-label = Ordina tracker
home-sort-default = Predefinito (per dispositivo)
home-sort-body_part = Parte del corpo
home-sort-asc = Crescente
home-sort-desc = Decrescente
tracker-warmup-label = Stabilità termica
tracker-warmup-startup_hold-short = Rimani fermo ({ $secs }s)
tracker-warmup-startup_hold-detail = Mantieni fermo il tracker per altri { $secs } secondi affinché il bias del giroscopio si stabilizzi dopo l'avvio.
tracker-warmup-cold_start-short = Avvio a freddo
tracker-warmup-cold_start-detail = Avvio a freddo rilevato. Spegni il tracker, lascialo scaldare a temperatura ambiente e riaccendilo.
tracker-warmup-warming_up-short = Riscaldamento ({ $mins }m)
tracker-warmup-warming_up-detail = Stabilità della temperatura non ancora confermata (attivo da { $mins } min). Solo informativo; la calibrazione non attende questo.
tracker-warmup-stable-short = Temperatura stabile
tracker-warmup-stable-detail = La temperatura dell'IMU si è stabilizzata (variazione < 0,5 °C). Solo informativo.
settings-osc-vmc-avatar-add = Aggiungi VRM
settings-osc-vmc-avatar-remove = Rimuovi { $name }
settings-interface-appearance-date_format = Formato data
settings-interface-appearance-date_format-description = Controlla come vengono visualizzate le date nei log, nelle info e nelle date di compilazione del firmware.
settings-interface-appearance-date_format-auto = Automatico ({ $sample })
settings-interface-sounds-custom_title = Suoni di feedback personalizzati
settings-interface-sounds-custom_description = Scegli file audio personalizzati (WAV, OGG, FLAC o MP3) per i singoli segnali acustici.
settings-interface-sounds-default = Predefinito integrato
settings-interface-sounds-choose = Scegli
settings-interface-sounds-preview = Anteprima suono
settings-interface-sounds-reset = Ripristina
settings-interface-sounds-slot-full_reset = Ripristino completo
settings-interface-sounds-slot-yaw_reset = Ripristino orientamento
settings-interface-sounds-slot-mounting_reset = Ripristino posizionamento
settings-interface-sounds-slot-countdown = Segnale conto alla rovescia
settings-interface-sounds-slot-tracking_pause = Metti in pausa tracciamento
settings-interface-sounds-slot-tracking_play = Riprendi tracciamento
settings-interface-sounds-slot-mew = Suono di ripristino
tracker-status-fallback = Ripiego
tracker-detail-drift_rate = Tasso di deriva imbardata
tracker-detail-mounting_axis_offset = Scostamento asse di montaggio
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Mantieni percorsi di torso e gambe alla disconnessione
settings-routing-fallback-description = Mantiene attive le uscite SteamVR e VRChat OSC per le catene di torso e gambe finché restano tracker fratelli attivi; disabilitato automaticamente su braccia e gomiti per lasciare gestire l'IK al gioco.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Livellamento adattivo alla velocità
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Riduce il ritardo del livellamento durante i movimenti rapidi mantenendo un filtraggio fluido da fermi o lenti.
settings-continuous_calibration-pause_not_upright-label = Sospendi centratura fuori da in piedi/seduto
settings-continuous_calibration-pause_not_upright-description = Mantiene attivo il blocco a riposo, ma sospende la centratura dinamica dell'imbardata in ginocchio o da sdraiati.
settings-sidebar-diagnostics = Diagnostica connessione
settings-diagnostics-description = Stato della connessione in tempo reale, frequenze telemetria, perdita pacchetti, deriva imbardata ed eventi di disconnessione o blocco della sessione corrente.
settings-diagnostics-summary-title = Riepilogo sessione
settings-diagnostics-uptime = Durata sessione
settings-diagnostics-active = Tracker attivi
settings-diagnostics-fallback = Ripiego attivo
settings-diagnostics-drops = Cadute e anomalie
settings-diagnostics-trackers-title = Stato connessione tracker
settings-diagnostics-trackers-empty = Nessun tracker rilevato in questa sessione.
settings-diagnostics-unavailable = Diagnostica di connessione non disponibile dall'host corrente.
settings-diagnostics-frozen = Bloccato
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Perdita { $value }
settings-diagnostics-tracker-drops = { $count } cadute
settings-diagnostics-events-title = Eventi di connessione della sessione
settings-diagnostics-events-count = Visualizzazione ultimi { $count } eventi
settings-diagnostics-events-empty = Nessuna disconnessione, timeout o blocco registrato in questa sessione.
settings-diagnostics-clear_events = Cancella eventi
settings-diagnostics-reason-disconnected = Disconnesso
settings-diagnostics-reason-timed_out = Timeout
settings-diagnostics-reason-error = Errore
settings-diagnostics-reason-occluded = Occluso
settings-diagnostics-reason-frozen = Rotazione bloccata
settings-diagnostics-reason-reconnected = Riconnesso
settings-about-licenses-title = Licenze open source
settings-about-licenses-description = Visualizza le licenze di questo progetto, le note di SlimeVR-Server originale, i font inclusi e OpenVR SDK.
settings-about-licenses-show = Visualizza licenze
settings-about-licenses-group-project = Questo progetto
settings-about-licenses-group-upstream = Upstream e terze parti
settings-about-licenses-copy = Copia
settings-about-licenses-copied = Copiato
settings-about-licenses-close = Chiudi
settings-interface-appearance-fallback_font = Font di riserva personalizzati
settings-interface-appearance-fallback_font-description = Famiglie di font separate da virgole aggiunte dopo il font principale per i glifi mancanti. Lascia vuoto per i valori predefiniti.
settings-interface-appearance-fallback_font-placeholder = es. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Regole udev USB / HID Linux non rilevate
linux_udev-banner-description = I ricevitori SlimeNRF e i tracker USB potrebbero non aprirsi senza i permessi udev in /etc/udev/rules.d.
linux_udev-banner-show_steps = Comando di installazione
linux_udev-banner-hide_steps = Nascondi comando
linux_udev-banner-dismiss = Ignora
settings-section-prev = Sezione impostazioni precedente
settings-section-next = Sezione impostazioni successiva
settings-pull_next-hint = Trascina verso l'alto per passare a { $section }
settings-pull_next-release = Rilascia per passare a { $section }
settings-pull_prev-hint = Trascina verso il basso per passare a { $section }
settings-scroll_prev-hint = Continua a scorrere verso l'alto per passare a { $section }
settings-scroll_next-hint = Continua a scorrere verso il basso per passare a { $section }
android-notification-connected = Tracker connessi: { $count }
android-notification-idle = Nessun tracker connesso · in esecuzione in background
android-notification-exit = Esci
android-notification-permission-title = Autorizzazione notifiche in background
android-notification-permission-desc = Consenti le notifiche affinché Android mostri il numero di tracker connessi e il pulsante Esci mentre { -app-name } è attivo in background.
android-notification-permission-status-granted = Consentito
android-notification-permission-status-default = Non consentito
android-notification-permission-status-denied = Bloccato
android-notification-permission-request = Consenti notifiche
android-notification-permission-open_settings = Apri impostazioni app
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
settings-continuous_calibration-bypass-label = Sospendi le correzioni
settings-continuous_calibration-bypass-description = Sospendi le correzioni per confrontare le pose con e senza correzioni. Le correzioni salvate restano invariate.
settings-continuous_calibration-status-badge-bypassed = Sospesa
settings-continuous_calibration-status-text-bypassed = Stai vedendo la posa senza correzioni. Le correzioni salvate restano invariate.
settings-continuous_calibration-tracker-bypassed = Sospesa
tracker-continuous_calibration-bypassed = Calibrazione continua sospesa
home-continuous_calibration_bypassed_banner = La calibrazione continua è sospesa. Apri le impostazioni.
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Offset di gioco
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
game-offsets-description = Se attivo, le modifiche si vedono subito nel gioco. Annulla o esci dalla pagina per ripristinare i valori salvati.
game-offsets-enabled = Usa gli offset nel gioco
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Modifica gli offset di gioco
game-offsets-hip = Bacino
game-offsets-chest = Petto
game-offsets-knee = Ginocchia
game-offsets-elbow = Gomiti
game-offsets-foot = Piedi
game-offsets-link = Collega i due lati
game-offsets-up = Su / giù
game-offsets-forward = Avanti / indietro
game-offsets-knee-hint = Un valore verticale positivo avvicina il punto al bacino. Entrambi gli assi ruotano con la coscia.
game-offsets-elbow-hint = Un valore verticale positivo avvicina il punto alla spalla. Entrambi gli assi ruotano con il braccio.
game-offsets-foot-hint = Parti dall’estremità del segmento del piede. I valori positivi spostano il punto verso l’alto o verso le dita.
game-offsets-torso-hint = I valori positivi spostano il punto verso l’alto o in avanti rispetto al busto.
game-offsets-reset = Reimposta questo punto
game-offsets-reset-pair = Reimposta entrambi i lati
game-offsets-apply = Salva gli offset
game-offsets-original = Originale
game-offsets-draft = Anteprima
game-offsets-live = In tempo reale
game-offsets-front = Di fronte
game-offsets-side = Di lato
game-offsets-lift = Ginocchio alzato
game-offsets-example = Posa di esempio
game-offsets-detail = Primo piano
game-offsets-unrouted = Nessuna uscita di gioco per questo punto
game-offsets-invalid = Inserisci un valore tra −{ $cm } e +{ $cm } cm.
game-offsets-failed = Impossibile applicare gli offset. Riprova.
game-offsets-unavailable = Connettiti al server di tracciamento per modificare gli offset.
game-offsets-saved = Offset salvati. Attivali per usarli in gioco.
game-offsets-recalibrate = Posizione modificata. Ricalibra il tracciamento di tutto il corpo nel gioco.
game-offsets-dirty = Modifiche non salvate
game-offsets-pick = Seleziona un punto sullo scheletro o usa i pulsanti qui sopra.
game-offsets-proportions-enabled = Proporzioni in gioco
game-offsets-points-enabled = Offset dei punti di ancoraggio
game-offsets-chain = Scheletro in gioco
game-offsets-arm = Proporzioni delle braccia
game-offsets-arm-length = Lunghezza totale del braccio
game-offsets-elbow-shift = Posizione del gomito
game-offsets-arm-hint = Per la modalità Height di VRChat. I valori positivi accorciano il tratto tra spalla e gomito e allungano l’avambraccio della stessa misura. Il polso resta fermo.
game-offsets-arm-saved = Valore salvato: { $percent }%
game-offsets-arm-reset = Ripristina le proporzioni delle braccia
game-offsets-leg = Proporzioni delle gambe
game-offsets-knee-shift = Altezza del ginocchio
game-offsets-hip-anchor = Punto di riferimento del bacino
game-offsets-hip-anchor-desc = 0% Punto medio tra le anche, 50% Bacino, 100% Zona lombare. Oltre il 50% il tracker segue in parte la rotazione della zona lombare.
game-offsets-hip-anchor-legs = Punto medio tra le anche
game-offsets-hip-anchor-pelvis = Bacino
game-offsets-hip-anchor-waist = Zona lombare
game-offsets-hip-anchor-custom = Personalizzata
game-offsets-hip-position = Posizione di riferimento del bacino
game-offsets-chest-anchor = Punto di riferimento del petto
game-offsets-chest-anchor-desc = Scegli la posizione del tracker del petto, poi regola la rotazione separatamente.
game-offsets-chest-anchor-upper = Parte superiore
game-offsets-chest-anchor-center = Centro del petto
game-offsets-chest-anchor-lower = Parte inferiore
game-offsets-chest-rotation = Peso della rotazione della parte inferiore
game-offsets-chest-rotation-desc = Allo 0% il tracker segue la rotazione della parte superiore del petto, al 100% quella della parte inferiore.
game-offsets-ankle-mode = Modalità di spostamento della caviglia
game-offsets-ankle-mode-desc = Di norma lo spostamento segue la tibia. Se sposti solo il tracker, segue il piede senza cambiare la posizione del ginocchio né la lunghezza della gamba.
game-offsets-ankle-mode-skeleton = Regola lo scheletro in gioco
game-offsets-ankle-mode-tracker = Sposta solo il tracker del piede
game-offsets-ankle-height = Altezza della caviglia
game-offsets-ankle-shift = Caviglia avanti / indietro
game-offsets-leg-length = Lunghezza totale della gamba
game-offsets-leg-hint = Il busto compensa la lunghezza delle gambe per mantenere invariata l’altezza degli occhi in piedi. Abbassare l’altezza del ginocchio (−) si adatta agli avatar con cosce più lunghe e tibie più corte (alzarla + fa l’opposto), spostando il ginocchio con il piede appoggiato e sia il ginocchio sia il piede libero quando la gamba è piegata o sollevata. I valori positivi spostano la caviglia in alto o in avanti.
game-offsets-torso = Proporzioni del busto
game-offsets-torso-length = Lunghezza del busto
game-offsets-chest-shift = Lunghezza del torace
game-offsets-shoulder-width = Larghezza delle spalle
game-offsets-hip-width = Larghezza dei fianchi
game-offsets-chest-shift-hint = La lunghezza del busto ridimensiona la parte superiore del corpo indipendentemente dalla lunghezza delle gambe, spostando insieme bacino, ginocchia e caviglie senza forzare la piegatura delle ginocchia. I valori positivi di lunghezza del torace allungano il torace e accorciano il tratto della vita della stessa misura.
game-offsets-torso-reset = Ripristina le proporzioni del busto
game-offsets-general = Proporzioni generali
game-offsets-avatar = Proporzioni di questo avatar
game-offsets-avatar-save = Salva per questo avatar
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Nessun avatar riconosciuto. Si usano le proporzioni generali.
game-offsets-clear-avatar = Azzera il riconoscimento
game-offsets-clear-hint = I profili salvati restano disponibili e l’app continua a rilevare i cambi di avatar.
game-offsets-discarded = L’avatar o il profilo è cambiato. Le modifiche non salvate sono state scartate.
game-offsets-edit-general = Modifica le proporzioni generali
game-offsets-override-kept = Dopo il salvataggio, questo avatar continuerà a usare le proprie proporzioni.
game-offsets-profiles = Profili avatar salvati
game-offsets-empty-profiles = Nessun profilo avatar salvato.
game-offsets-copy = Copia le proporzioni nella bozza
game-offsets-save-all = Salva le modifiche dell’avatar e quelle condivise
game-offsets-shared-dirty = Modifiche non salvate per tutti gli avatar
game-offsets-modes = Ultime impostazioni salvate in VRChat
game-offsets-reread = Rileggi
game-offsets-modes-hint = La modalità Height ridimensiona l’avatar in base alla tua statura. Solo Lock Both usa la posizione del torace oltre alla rotazione.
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
game-offsets-shared = Tutti gli avatar condividono gli interruttori dei livelli e la posizione dei tracker dei piedi. Per impostazione predefinita condividono anche gli offset dei punti di ancoraggio.
game-offsets-avatar-points = Punti di ancoraggio per questo avatar
game-offsets-avatar-points-desc = Salva gli offset solo per questo avatar. Disattiva per ripristinare gli offset condivisi.
game-offsets-leg-reset = Ripristina le proporzioni delle gambe
game-offsets-leg-adjusted = { $side }: Ginocchio regolato
game-offsets-leg-fallback = { $side }: Impossibile posizionare il ginocchio. Si usa la posizione originale.
game-offsets-bend = Braccia piegate
game-offsets-reach = Braccia tese
game-offsets-arm-missing = { $side }: Polso non tracciato. Si usa la posizione originale del gomito.
game-offsets-arm-ambiguous = { $side }: Direzione del gomito incerta. Si usa la posizione originale del gomito.
game-offsets-arm-gap = { $side }: Il polso è fuori dalla portata del braccio nel gioco di { $cm } cm. Il gomito è stato regolato fino al limite.
game-offsets-arm-adjusted = { $side }: Gomito regolato
body-check-title = Verifica lo scheletro in VR
body-check-stop = Interrompi la verifica in VR
body-check-joint = Misure delle articolazioni
body-check-mount = Posizione del tracker
body-check-controller = Controller di misurazione
body-check-knee = Ginocchio · { $side }
body-check-ankle = Caviglia · { $side }
body-check-elbow = Gomito · { $side }
body-check-wrist = Polso · { $side }
body-check-hip = Anca · { $side }
body-check-tip = Punto di contatto (cm)
body-check-axes = Rispetto all’origine del controller, +X punta a destra, +Y verso l’alto e +Z all’indietro. Allinea il punto bianco al punto di contatto.
body-check-how = Chiudi la dashboard. Posiziona il punto bianco sull’articolazione o sul tracker e premi il grilletto di quel controller. Riapri la dashboard per vedere la misura.
body-check-colors = Le linee ciano mostrano il tuo scheletro. I punti color ambra indicano le posizioni stimate dei tracker e quelli verdi le posizioni misurate.
body-check-live = In tempo reale
body-check-mark = Ultima misura
body-check-values = Sonda { $probe } cm · Obiettivo { $target } cm · Differenza { $delta } cm
body-check-save = Salva la posizione del tracker
body-check-clear = Usa la posizione stimata
body-check-saved = Posizione misurata in uso
body-check-unavailable = Usa il pacchetto per Windows o Linux con il driver di SteamVR attivo.
body-check-waiting = In attesa dell’overlay di SteamVR. Avvia SteamVR e connetti il driver.
body-check-head = In attesa del tracciamento del visore. Riprendi il tracciamento e controlla il driver di SteamVR.
body-check-hand = Sposta il controller selezionato nel campo visivo.
body-check-tracker = Collega un tracker, assegnalo a questo segmento e completa il ripristino.
body-check-busy = Completa la calibrazione per riprendere la verifica in VR.
body-check-error = Misurazione non riuscita. Controlla il tracker selezionato e riprova.
body-check-physical = Scheletro fisico (ciano)
body-check-game = Scheletro in gioco (linee rosa tratteggiate)
body-check-bindings = Punti di ancoraggio (quadrati gialli)
body-check-length-help = Usa lo stesso controller e lo stesso punto di contatto. Segna le due estremità di un tratto di braccio o gamba sullo stesso lato del corpo. Per la larghezza, segna entrambe le spalle o entrambe le articolazioni dell’anca. Per la lunghezza del torso, segna il punto più alto della parte superiore del petto e quello più basso del bacino.
body-check-repeat-help = Misura ogni punto almeno 3 volte per verificare la coerenza delle misure. Per ogni punto si usano le ultime 5 misure. Le misure si basano sempre sullo scheletro fisico.
body-check-single = Misura singola
body-check-repeat = Misura ripetuta
body-check-stable = Stabile
body-check-unstable = Incoerente
body-check-stats = Minimo di misure per punto: { $count } · Intervallo più ampio: { $spread }
body-check-difference = Differenza tra i due lati: { $delta }
body-check-preview = Anteprima delle proporzioni in VR
body-check-preview-help = Lo scheletro proposto in rosa si sovrappone al tuo scheletro attuale in ciano. Disattiva l’anteprima per ripristinare le impostazioni dello scheletro in gioco e dei punti di ancoraggio.
body-check-marked = Articolazioni segnate: { $joints }
body-check-remeasure = Controlla i punti segnati su entrambe le articolazioni e ripeti la misurazione.
body-check-reset = Cancella i segni
body-check-confirm = Applica le modifiche proposte. Le lunghezze degli arti si applicano a entrambi i lati.
body-check-apply = Applica le proporzioni
body-check-applied = Proporzioni corporee aggiornate.
body-check-active = Verifica VR attiva
body-check-panel-tab = Verifica VR
body-check-preview-tab = Anteprima 3D
body-check-open-panel = Mostra pannello
body-check-hide-panel = Nascondi pannello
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
settings-about-updates-title = Aggiornamenti dell’app
settings-about-updates-description = Controlla la disponibilità di nuove versioni di { -app-name } senza interrompere il tracciamento.
settings-about-updates-running = Versione in uso: { $version }
settings-about-updates-channel = Canale a cui sei iscritto
settings-about-updates-channel-stable = Stabile
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Passa a { $version }
settings-about-updates-keep = Mantieni la versione attuale
settings-about-updates-switch_install = Cambia e riavvia
settings-about-updates-switch_hint = L’iscrizione al canale { $channel } resta attiva in entrambi i casi.
settings-about-updates-switch_backup = Le versioni precedenti potrebbero non leggere le impostazioni. Prima del passaggio, { -app-name } salva una copia delle impostazioni e dei profili in channel-backups/.
settings-about-updates-channel-deferred = Il cambio di canale verrà applicato al termine dell’aggiornamento corrente.
settings-about-updates-auto_check = Cerca aggiornamenti all’avvio
settings-about-updates-auto_check-description = Controlla gli aggiornamenti all'avvio e avvisa quando è disponibile una nuova versione.
settings-about-updates-distribution = Tipo di installazione
settings-about-updates-distribution-windows_installed = Programma di installazione Windows
settings-about-updates-distribution-standalone = Archivio portatile
settings-about-updates-distribution-standalone_mixed = Cartella portatile con file utente
settings-about-updates-distribution-standalone_readonly = Percorso portatile non scrivibile
settings-about-updates-distribution-managed = Gestore pacchetti ({ $format })
settings-about-updates-managed-system = Sistema
settings-about-updates-distribution-mobile = Pacchetto app mobile
settings-about-updates-distribution-development = Build di sviluppo
settings-about-updates-distribution-unknown = Installazione manuale
settings-about-updates-check = Controlla aggiornamenti
settings-about-updates-checking = Controllo aggiornamenti…
settings-about-updates-status-unavailable = Il controllo automatico degli aggiornamenti non è abilitato in questa build.
settings-about-updates-status-up_to_date = Stai utilizzando la versione più recente del canale { $channel }.
settings-about-updates-status-no_platform = La versione { $version } è disponibile su { $channel }, ma non esiste ancora un pacchetto per questa piattaforma.
settings-about-updates-status-unpublished = L’iscrizione al canale { $channel } è attiva. Non ci sono ancora versioni su questo canale.
settings-about-updates-status-older = Stai usando la versione { $current }. Il canale { $channel } offre la versione { $version }. Prima fai un backup delle impostazioni. Le versioni precedenti potrebbero non riuscire a leggerle.
settings-about-updates-status-available = La versione { $version } è disponibile sul canale { $channel }.
settings-about-updates-status-downloading = Download di { $version }…
settings-about-updates-status-ready = La versione { $version } è stata verificata ed è pronta per l’installazione.
settings-about-updates-status-installing = Preparazione all’installazione di { $version } e al riavvio…
settings-about-updates-status-failed = Aggiornamento non riuscito: { $reason }
settings-about-updates-notes_title = Note di rilascio
settings-about-updates-notes_empty = Nessuna nota di rilascio inclusa per questa versione.
settings-about-updates-download = Scarica aggiornamento
settings-about-updates-cancel = Annulla download
settings-about-updates-retry = Riprova
settings-about-updates-install_restart = Aggiorna e riavvia
settings-about-updates-open_download = Apri la pagina della versione
settings-about-updates-wait = Attendi il prossimo aggiornamento
settings-about-updates-switch_download = Scarica per cambiare versione
settings-about-updates-android_older = Android potrebbe bloccare l’installazione. Non disinstallare l’app. Attendi una versione compatibile.
settings-about-updates-portable_older = Estrai l’archivio in una nuova cartella.
settings-about-updates-manual_mixed = Questa cartella contiene file aggiuntivi ({ $files }) esterni all’archivio originale. Scarica ed estrai { $version } in una nuova cartella per evitare di sovrascrivere i tuoi file.
settings-about-updates-manual_readonly = L’app non può aggiornarsi in questa posizione. Scarica ed estrai { $version } in una posizione scrivibile oppure aggiorna con privilegi di amministratore.
settings-about-updates-manual_managed = Aggiorna tramite { $format }.
settings-about-updates-manual_unknown = La sostituzione automatica è disabilitata per strutture non riconosciute. Scarica { $version } ed estrailo in una cartella separata.
settings-about-updates-blocked = Completa le attività in corso prima di riavviare per l’aggiornamento: { $reason }
settings-about-updates-blocker-bvh = Registrazione BVH in corso
settings-about-updates-blocker-motion = Registrazione del movimento in corso
settings-about-updates-blocker-calibration = Calibrazione in corso
settings-about-updates-blocker-firmware = Aggiornamento firmware in corso
settings-about-updates-blocker-steamvr = Sessione SteamVR attiva
settings-about-updates-confirm_trackers-title = Riavviare per installare { $version }?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] È attualmente connesso 1 tracker. L’aggiornamento metterà in pausa il tracciamento e riavvierà { -app-name }.
    *[other] Sono attualmente connessi { $count } tracker. L’aggiornamento metterà in pausa il tracciamento e riavvierà { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = Aggiorna e riavvia
settings-about-updates-confirm_trackers-cancel = Continua tracciamento
settings-about-updates-previous_error-title = L’aggiornamento precedente non è stato completato
settings-about-updates-previous_error-dismiss = Ignora
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = { $received } scaricati
settings-about-updates-package_status = Shell { $shellVersion } (build { $shellBuild }) · Pacchetto { $packageVersion } (build { $packageBuild })
settings-about-updates-fast_ota_badge = Aggiornamento rapido
settings-about-updates-fast_ota_notice = Aggiornamento leggero del pacchetto. Si applica con un riavvio rapido senza programma di installazione.
settings-about-updates-package_next_launch = Pronto — si applicherà al prossimo avvio.
settings-about-updates-package_ready_notice = Questo aggiornamento è stato scaricato e si applicherà automaticamente al prossimo avvio.
settings-about-updates-staged_package_notice = Il pacchetto { $version } dal canale { $channel } è già stato scaricato e si attiverà al prossimo avvio.
settings-about-updates-extensions_staged =
    { $count ->
    [one] 1 aggiornamento di estensione è pronto e si applicherà al prossimo avvio.
    *[other] { $count } aggiornamenti di estensioni sono pronti e si applicheranno al prossimo avvio.
    }
app_update-title = Aggiornamento software
app_update-ready-title = Aggiornamento pronto
app_update-target_version = Versione di destinazione { $version }
app_update-download_size = Dimensione download { $size }
app_update-later = Più tardi
app_update-downloading-heading = Download dell'aggiornamento…
app_update-downloading-continue_running = { -app-name } continua a funzionare durante il download e la verifica.
app_update-download_background = Scarica in background
app_update-ready-question = Riavviare ora per installare la nuova versione?
app_update-ready-later_hint = Se aspetti, l'aggiornamento scaricato resterà pronto per essere installato in qualsiasi momento.
app_update-ready-not_now = Non ora
app_update-restart_later = Riavvia più tardi
app_update-ready-restart_now = Riavvia e installa
app_update-steamvr_deferred_notice = SteamVR è in esecuzione. { -app-name } si aggiornerà e riavvierà ora; se il driver OpenVR è cambiato, l'aggiornamento verrà completato alla chiusura di SteamVR.
topbar-update-available = Aggiorna { $version }
topbar-announcements = Annunci
topbar-announcements-unread = Annunci ({ $count } non letti)
announcements-title = Annunci
announcements-unread_badge = { $count } non letti
announcements-mark_all_read = Segna tutti come letti
announcements-refresh = Aggiorna
announcements-close = Chiudi
announcements-unread_section = Non letti ({ $count })
announcements-read_section = Letti ({ $count })
announcements-collapse = Comprimi
announcements-expand = Espandi
announcements-mark_read = Segna come letto
announcements-read_badge = Letto
announcements-new_badge = Nuovo
announcements-back = Indietro
announcements-empty = Nessun annuncio al momento.
announcements-loading = Caricamento annunci…
announcements-error = Impossibile aggiornare gli annunci: { $error }
announcements-retry = Riprova
announcements-category-event = Evento
announcements-category-notice = Avviso
announcements-category-update = Aggiornamento
announcements-category-maintenance = Manutenzione
announcements-action_error = Impossibile salvare lo stato di lettura: { $error }
settings-sidebar-plugins = Plugin
settings-plugins-panels_description = Pannelli di impostazioni forniti dai plugin attivi.
settings-plugins-panel_error = Impossibile visualizzare il pannello del plugin: { $error }
settings-plugins-panel_retry = Riprova
settings-plugins-page_unavailable = Questa pagina del plugin non è disponibile.
settings-plugins-page_back = Torna alla Home
settings-plugins-enabled = Abilitato
settings-plugins-runtime-title = Estensioni NSH caricate
settings-plugins-runtime-empty = In questa sessione non ci sono estensioni NSH caricate.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Aggiorna
settings-plugins-state-running = In esecuzione
settings-plugins-state-trial = Di prova
settings-plugins-state-incompatible = Incompatibile
settings-plugins-state-failed = Non riuscito
settings-plugins-state-unknown = Sconosciuto
settings-plugins-state-disabled = Disattivato
settings-plugins-state-paused = In pausa
settings-plugins-requires-extension = In pausa — richiede che { $id } sia abilitato.
settings-plugins-state-pending = Si attiva al prossimo avvio
settings-plugins-runtime-restart_hint = L’installazione, l’aggiornamento, l’abilitazione, la disabilitazione o la disinstallazione di un’estensione ha effetto dopo il riavvio di { -app-name }.
settings-plugins-runtime-restart = Riavvia ora
settings-plugins-uninstall = Disinstalla
settings-plugins-uninstall-cancel = Annulla
settings-plugins-uninstall-confirm = Disinstallare { $id }? I suoi file verranno rimossi da questo dispositivo.
settings-plugins-install-title = Installa estensione
settings-plugins-install-description = Trascina qui un pacchetto di estensione firmato oppure scegli un file. Un'estensione può fare tutto ciò che può fare { -app-name }: installa solo pacchetti firmati da un firmatario di cui ti fidi. Si attiva subito dopo la conferma.
settings-plugins-install-drop_hint = Trascina qui un pacchetto di estensione (.nshpkg)
settings-plugins-install-choose = Scegli pacchetto…
settings-plugins-install-filter = Pacchetto di estensione NSH (.nshpkg)
settings-plugins-install-confirm = Installare { $name }?
settings-plugins-install-confirm_detail = { $id }, versione { $version } (build { $build }). Firmato sotto { $signer }. Si attiva subito dopo la conferma.
settings-plugins-install = Installa
settings-plugins-runtime-dev_restart_hint = Riavvia manualmente { -app-name } per applicare le modifiche alle estensioni.
settings-plugins-restart-blocked_update = Attendi il completamento dell’aggiornamento dell’app prima di riavviare.
settings-plugins-state-uninstalling = Rimozione al riavvio
settings-plugins-state-disabling = Disabilitazione al riavvio
settings-plugins-state-updating = Aggiornamento al riavvio
settings-plugins-install-too_large = Il file selezionato supera il limite di dimensione pacchetto di { $maxMb } MiB.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = La gestione dei dispositivi è attualmente in beta mentre il controllo del ricevitore, la calibrazione dei sensori e gli aggiornamenti del firmware vengono ancora perfezionati. Controlla lo stato del dispositivo prima di eseguire flash, ripristini o dissociazioni.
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
devices-tracker-write-only-settings = Comandi avanzati del tracker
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
devices-cal-accel-guide = Tieni fermo il tracker in 18 orientamenti diversi, in qualsiasi ordine. Puoi usare, ad esempio, le 6 facce e i 12 spigoli. Aspetta che ogni posizione venga registrata prima di cambiarla.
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
devices-fw-reconcile-offline = Il ricevitore si sta ancora riavviando o è disconnesso. Attendi un momento e riprova.
devices-fw-reconcile-same-build = Il ricevitore è online con { $version }, uguale alla build precedente. Se hai reinstallato lo stesso firmware, l'aggiornamento è già completato.
devices-fw-reconcile-same-build-generic = Il ricevitore è online con la stessa build firmware di prima. Se hai reinstallato lo stesso firmware, l'aggiornamento è già completato.
devices-fw-reconcile-unconfirmed = Non è ancora stato possibile confermare l'attivazione. Controlla la versione del firmware del ricevitore qui sotto o riprova.
devices-fw-reconcile-dismiss = Segna come verificato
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
devices-fw-usb-guide = Collega il dispositivo tramite USB. Per UF2, attiva la modalità di aggiornamento del firmware (DFU) e attendi che compaia l’unità.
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
devices-fw-usb-opendfu = Per OpenDFU, metti il ricevitore in modalità DFU. Scegli il file .hex adatto alla scheda e alla porta USB.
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
devices-cal-3d-mag-legend = Verde: area coperta · Ciano: direzione attuale e scia · Grigio: area rimanente
devices-cal-3d-gyro-legend = X: rosso · Y: verde · Z: blu. Quando inizi a ruotare il tracker, l’asse 3D si allinea alla direzione di rotazione.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = Online: { $online } · Selezionati: { $selected }
devices-fw-select-all = Seleziona tutti quelli online
devices-fw-clear-selection = Deseleziona tutto
devices-fw-reading = Lettura delle informazioni sul firmware…
devices-fw-unavailable = Informazioni sul firmware non disponibili
devices-fw-offline = In sospensione / offline
devices-fw-matched-label = Corrispondenze
devices-fw-sleeping =
    { $count ->
    [one] Un tracker è in sospensione. Riattivalo per consentire il rilevamento automatico e l’aggiornamento wireless.
    *[other] { $count } tracker sono in sospensione. Riattivali per consentire il rilevamento automatico e l’aggiornamento wireless.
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
devices-fw-usb-empty = Collega un dispositivo USB in modalità UF2 o OpenDFU.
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
devices-tab-active = { $label } · In corso
devices-dismiss = Chiudi
devices-row-more = Altre azioni per { $name }
devices-pair-slots = Slot occupati: { $used } / { $max }
devices-channel-invalid-range = Inserisci un numero intero compreso tra { $min } e { $max }.
devices-channel-invalid-excluded = Il ricevitore esclude il canale { $channel }.
devices-channel-filled = Canale { $channel } inserito. Applica la modifica per passare a questo canale.
devices-channel-clear-warning = Il ricevitore non userà più un canale fisso e tornerà alla selezione automatica o al canale predefinito. I tracker potrebbero disconnettersi per un attimo e poi riconnettersi.
devices-fw-select-first = Seleziona almeno un dispositivo a sinistra per scaricare il firmware e abbinarlo ai dispositivi compatibili.
devices-fw-clear-finished = Rimuovi aggiornamenti completati
devices-fw-active-title = Aggiornamenti del firmware in corso
devices-fw-group-trackers =
    { $count ->
    [one] { $count } tracker
    *[other] { $count } tracker
    }
devices-cal-batch-select-all = Seleziona tutto
devices-cal-batch-clear = Deseleziona tutto
devices-cal-batch-progress = Dispositivo { $current } di { $total }
devices-cal-manual-section = Regolazione manuale degli offset di sensibilità
devices-cal-mag-disabled-hint = Il magnetometro è disattivato. Attivalo prima di avviare la calibrazione.
devices-cal-3d-idle = Calibrazione non avviata · Avviala per registrare i progressi
devices-cal-3d-recording = Registrazione dei progressi in corso
devices-cal-3d-done = Obiettivo di copertura raggiunto
devices-cal-phase-identify = Identificazione del tracker…
devices-cal-phase-wait-still = Tieni fermo il tracker…
devices-cal-phase-retrim = Nuova regolazione fine del sensore…
devices-cal-phase-collect = Raccolta dei campioni per la calibrazione…
devices-cal-phase-wait-pose = Metti il tracker nella posizione { $pose } di 18 e tienilo fermo
devices-cal-phase-capture-pose = Registrazione della posizione { $pose } di 18…
devices-cal-phase-pose-done = Posizioni registrate: { $count } su 18
devices-cal-phase-retry = Nuovo tentativo per questa fase della calibrazione…
devices-cal-phase-wait-rotation = Inizia a ruotare il tracker attorno all’asse selezionato
devices-cal-phase-record-rotation = Registrazione della rotazione…
devices-cal-phase-fit = Calcolo dei parametri di calibrazione…
devices-cal-phase-freeze = Blocco del modello di calibrazione…
devices-cal-phase-validate = Convalida della calibrazione…
devices-cal-phase-probation = Verifica della stabilità…
devices-cal-phase-apply-pending = Applicazione della calibrazione…
devices-cal-phase-confirm = Conferma della calibrazione…
devices-cal-phase-storage = Salvataggio della calibrazione nella memoria flash…
devices-cal-phase-coverage = Misurazione della copertura del campo magnetico…
devices-dev-hid-paused = In pausa
devices-dev-hid-clear = Svuota elenco
devices-dev-hid-reset-filters = Reimposta filtri
devices-dev-hid-cat-pose = Posa
devices-dev-hid-cat-info = Informazioni
devices-dev-hid-cat-status = Stato
devices-dev-hid-cat-registration = Registrazione
devices-dev-hid-cat-command = Comando
devices-dev-hid-cat-commandAck = Conferma ricezione comando (ACK)
devices-dev-hid-cat-trackerEvent = Evento del tracker
devices-dev-hid-cat-firmwareInfo = Informazioni sul firmware
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Console
devices-dev-hid-cat-other = Altro
devices-dev-raw-recording = Acquisizione in corso
devices-dev-raw-copy-path = Copia percorso
devices-dev-raw-slot-paired = Slot n. { $slot } · { $name }
devices-dev-vqf-unsaved = Modifiche non applicate
devices-dev-vqf-discard = Scarta modifiche
devices-dev-vqf-yaml-dirty-hint = Applica o scarta le modifiche in sospeso prima di importare o esportare un file YAML.
devices-dev-vqf-legend-lines = Linee:
devices-dev-vqf-legend-bands = Aree ombreggiate:
devices-pair-full = Tutti i { $max } slot sono in uso. Dissocia un tracker per liberare uno slot.
devices-pair-identify-hint = Interrompi l’abbinamento per identificare i nuovi tracker.
devices-channel-use-current = Mostra canale segnalato
devices-cal-retry = Riprova
devices-cal-mag-unconfirmed = Il tracker non ha confermato la modifica del magnetometro. Controlla l’interruttore e riprova.
devices-fw-receiver-selected = Ricevitore selezionato
devices-dev-raw-slot-offline = Slot #{ $slot } · { $name } (offline)
devices-dev-raw-disconnected = { $serial } disconnesso
devices-dev-raw-manual-slot = Slot manuale
devices-dev-vqf-replace = Il caricamento di un’altra registrazione annullerà le impostazioni VQF non applicate.
devices-dev-vqf-discard-load = Scarta e carica
devices-fw-cancel-batch = Annulla gruppo
devices-pair-target-reached = Obiettivo raggiunto. Seleziona «Interrompi abbinamento» per terminare.
devices-wifi-forget-warning = Dimenticare questo dispositivo Wi-Fi rimuove tutti i suoi sensori ed elimina le assegnazioni corporee, gli orientamenti di montaggio e i nomi salvati.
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

settings-plugins-device_action-unknown_actor = Un'estensione
settings-plugins-device_action-confirm_title = Consentire "{ $action }"?
settings-plugins-device_action-confirm_description = { $actor } desidera eseguire "{ $action }" su { $target }.
settings-plugins-device_action-confirm_allow = Consenti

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
