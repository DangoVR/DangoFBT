# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Chargement...
websocket-connection_lost = Connexion avec le serveur perdue. Reconnexion...
websocket-connection_lost-desc = Il semble que le serveur { -app-name } ait planté. Vérifiez les logs et redémarrez le programme.
startup-port-in-use = Port des trackers occupé
startup-port-busy = Quittez l’application qui utilise ce port, puis réessayez.
startup-slimevr-running = SlimeVR Server utilise ce port. Si vous le fermez, le suivi dans SlimeVR sera interrompu.
startup-close-slimevr = Fermer SlimeVR Server et réessayer
startup-closing-slimevr = Fermeture de SlimeVR Server…
startup-close-slimevr-failed = Impossible de fermer SlimeVR Server. Fermez-le manuellement, puis réessayez.
websocket-timedout = Impossible de se connecter au serveur
websocket-timedout-desc = Il semble que le serveur { -app-name } ait planté ou que le délai d'attente ait expiré. Vérifiez les logs et redémarrez le programme.
websocket-report-question = Aidez-nous à corriger ce problème en envoyant un rapport d'erreur.
websocket-report-send = Envoyer le rapport
websocket-report-sent = Rapport envoyé. Merci !
websocket-error-close = Quitter { -app-name }
websocket-error-logs = Ouvrir le dossier des journaux

## Update notification
version_update-title = Nouvelle version disponible: { $version }
version_update-description = Cliquer sur « { version_update-update } » téléchargera l'installateur { -app-name } pour vous.
version_update-update = Mettre à jour
version_update-close = Fermer

## Tips
tips-find_tracker = Impossible de différencier vos capteurs ? Secouez-en un pour qu'il soit mis en évidence.
tips-do_not_move_heels = Assurez-vous de ne pas bouger vos pieds pendant l'enregistrement !
tips-file_select = Glissez et déposez des fichiers à utiliser, ou <u>parcourir</u>.
tips-failed_webgl = Échec de l'initialisation de WebGL.

## Units
unit-meter = Mètre
unit-foot = Pied
unit-inch = Pouce
unit-cm = cm

## Dropdown
dropdown_select-all = Tout sélectionner
dropdown_unselect-all = Tout désélectionner

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Afficher le mot de passe
input-password-hide = Masquer le mot de passe

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Effacer le fichier
file_input-clear_folder = Effacer le dossier

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Ouvrir la documentation
titlebar-search = Rechercher
titlebar-settings = Ouvrir les paramètres
titlebar-update = Télécharger la mise à jour
titlebar-minimize = Réduire
titlebar-maximize = Agrandir
titlebar-close = Fermer
titlebar-profiles = Profils
titlebar-profiles-tooltip = Changer de profil de paramètres ou d'utilisateur
titlebar-profiles-settings = Paramètres
titlebar-profiles-user = Utilisateur
titlebar-profiles-manage = Gérer les profils

## Body parts
body_part-NONE = Non-attribué
body_part-HEAD = Tête
body_part-NECK = Cou
body_part-RIGHT_SHOULDER = Épaule droite
body_part-RIGHT_UPPER_ARM = Bras droit
body_part-RIGHT_LOWER_ARM = Avant-bras droit
body_part-RIGHT_HAND = Main droite
body_part-RIGHT_UPPER_LEG = Cuisse droite
body_part-RIGHT_LOWER_LEG = Cheville droite
body_part-RIGHT_FOOT = Pied droit
body_part-UPPER_CHEST = Poitrine supérieure
body_part-LOWER_CHEST = Bas de la poitrine
body_part-UPPER_WAIST = Haut de la taille
body_part-LOWER_WAIST = Bas de la taille
body_part-HIP = Hanche
body_part-LEFT_SHOULDER = Épaule gauche
body_part-LEFT_UPPER_ARM = Bras gauche
body_part-LEFT_LOWER_ARM = Avant-bras gauche
body_part-LEFT_HAND = Main gauche
body_part-LEFT_UPPER_LEG = Cuisse gauche
body_part-LEFT_LOWER_LEG = Cheville gauche
body_part-LEFT_FOOT = Pied gauche
body_part-LEFT_THUMB_METACARPAL = Métacarpien du pouce gauche
body_part-LEFT_THUMB_PROXIMAL = Pouce gauche proximal
body_part-LEFT_THUMB_DISTAL = Pouce gauche distal
body_part-LEFT_INDEX_PROXIMAL = Index gauche proximal
body_part-LEFT_INDEX_INTERMEDIATE = Index gauche intermédiaire
body_part-LEFT_INDEX_DISTAL = Index gauche distal
body_part-LEFT_MIDDLE_PROXIMAL = Majeur gauche proximal
body_part-LEFT_MIDDLE_INTERMEDIATE = Majeur gauche intermédiaire
body_part-LEFT_MIDDLE_DISTAL = Majeur gauche distal
body_part-LEFT_RING_PROXIMAL = Annulaire gauche proximal
body_part-LEFT_RING_INTERMEDIATE = Annulaire gauche intermédiaire
body_part-LEFT_RING_DISTAL = Annulaire gauche distal
body_part-LEFT_LITTLE_PROXIMAL = Auriculaire gauche proximal
body_part-LEFT_LITTLE_INTERMEDIATE = Auriculaire gauche intermédiaire
body_part-LEFT_LITTLE_DISTAL = Auriculaire gauche distal
body_part-RIGHT_THUMB_METACARPAL = Métacarpien du pouce droit
body_part-RIGHT_THUMB_PROXIMAL = Pouce droit proximal
body_part-RIGHT_THUMB_DISTAL = Pouce droit distal
body_part-RIGHT_INDEX_PROXIMAL = Index droit proximal
body_part-RIGHT_INDEX_INTERMEDIATE = Index droit intermédiaire
body_part-RIGHT_INDEX_DISTAL = Index droit distal
body_part-RIGHT_MIDDLE_PROXIMAL = Majeur droit proximal
body_part-RIGHT_MIDDLE_INTERMEDIATE = Majeur droit intermédiaire
body_part-RIGHT_MIDDLE_DISTAL = Majeur droit distal
body_part-RIGHT_RING_PROXIMAL = Annulaire droit proximal
body_part-RIGHT_RING_INTERMEDIATE = Annulaire droit intermédiaire
body_part-RIGHT_RING_DISTAL = Annulaire droit distal
body_part-RIGHT_LITTLE_PROXIMAL = Auriculaire droit proximal
body_part-RIGHT_LITTLE_INTERMEDIATE = Auriculaire droit intermédiaire
body_part-RIGHT_LITTLE_DISTAL = Auriculaire droit distal
body_part-LEFT_BIG_TOE = Gros orteil gauche
body_part-LEFT_INDEX_TOE = Deuxième orteil gauche
body_part-LEFT_MIDDLE_TOE = Troisième orteil gauche
body_part-LEFT_RING_TOE = Quatrième orteil gauche
body_part-LEFT_LITTLE_TOE = Petit orteil gauche
body_part-RIGHT_TOES = Orteils droit
body_part-RIGHT_BIG_TOE = Gros orteil droit
body_part-RIGHT_INDEX_TOE = Deuxième orteil droit
body_part-RIGHT_MIDDLE_TOE = Troisième orteil droit
body_part-RIGHT_RING_TOE = Quatrième orteil droit
body_part-RIGHT_LITTLE_TOE = Petit orteil droit

## Proportions
skeleton_bone-NONE = Aucun
skeleton_bone-NECK = Longueur du cou
skeleton_bone-NECK-desc = Ceci est la distance entre le milieu de votre tête et la base de votre cou.
    Pour l’ajuster, hochez votre tête de haut en bas ou inclinez votre tête de gauche à droite et modifiez-la
    jusqu’à ce que vos capteurs bougent le moins possible.
skeleton_bone-torso_group = Longueur du torse
skeleton_bone-torso_group-desc = Ceci est la distance entre la base de votre cou et vos hanches.
    Pour l’ajuster, tenez-vous debout et modifiez-la jusqu’à ce que
    vos hanches virtuelles soient alignées avec vos vraies hanches.
skeleton_bone-UPPER_CHEST = Longueur de la poitrine supérieure
skeleton_bone-UPPER_CHEST-desc = Il s'agit de la distance entre la base de votre cou et le milieu de votre poitrine.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-torso_group } », puis modifiez-la dans différentes positions
    (assis, penché en avant, allongé, etc.) jusqu'à ce que votre colonne vertébrale virtuelle corresponde à la vôtre.
skeleton_bone-LOWER_CHEST = Longueur du bas de la poitrine
skeleton_bone-LOWER_CHEST-desc = Il s'agit de la distance entre le milieu de votre poitrine et le milieu de votre colonne vertébrale.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-torso_group } », puis modifiez-la dans différentes positions
    (assis, penché en avant, allongé, etc.) jusqu'à ce que votre colonne vertébrale virtuelle corresponde à la vôtre.
skeleton_bone-UPPER_WAIST = Longueur de la taille supérieure
skeleton_bone-UPPER_WAIST-desc = Il s'agit de la distance entre le milieu de votre colonne vertébrale et juste au-dessus de votre nombril.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-torso_group } », puis modifiez-la dans différentes positions
    (assis, penché en avant, allongé, etc.) jusqu'à ce que votre colonne vertébrale virtuelle corresponde à la vôtre.
skeleton_bone-LOWER_WAIST = Longueur de la taille inférieure
skeleton_bone-LOWER_WAIST-desc = Il s'agit de la distance entre juste au-dessus et juste en dessous de votre nombril.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-torso_group } », puis modifiez-la dans différentes positions
    (assis, penché en avant, allongé, etc.) jusqu'à ce que votre colonne vertébrale virtuelle corresponde à la vôtre.
skeleton_bone-HIP = Longueur des hanches
skeleton_bone-HIP-desc = Il s'agit de la distance entre juste en dessous de votre nombril et vos hanches.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-torso_group } », puis modifiez-la dans différentes positions
    (assis, penché en avant, allongé, etc.) jusqu'à ce que votre colonne vertébrale virtuelle corresponde à la vôtre.
skeleton_bone-HIPS_WIDTH = Largeur des hanches
skeleton_bone-HIPS_WIDTH-desc = Ceci est la distance entre vos deux jambes.
    Pour l’ajuster, effectuez une réinitialisation complète avec vos jambes droites et modifiez-la jusqu’à ce que
    Vos jambes virtuelles soient au même niveau horizontalement que vos vraies jambes.
skeleton_bone-leg_group = Longueur des jambes
skeleton_bone-leg_group-desc = Il s'agit de la distance entre vos hanches et vos pieds.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-torso_group } », puis modifiez-la
    jusqu'à ce que vos pieds virtuels soient au même niveau que les vôtres.
skeleton_bone-UPPER_LEG = Longueur des jambes supérieures
skeleton_bone-UPPER_LEG-desc = Il s'agit de la distance entre vos hanches et vos genoux.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-leg_group } », puis modifiez-la
    jusqu'à ce que vos genoux virtuels soient au même niveau que les vôtres.
skeleton_bone-LOWER_LEG = Longueur des jambes inférieures
skeleton_bone-LOWER_LEG-desc = Il s'agit de la distance entre vos genoux et vos chevilles.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-leg_group } », puis modifiez-la
    jusqu'à ce que vos genoux virtuels soient au même niveau que les vôtres.
skeleton_bone-FOOT_DISTANCE = Hauteur de la cheville
skeleton_bone-FOOT_DISTANCE-desc = Distance verticale entre le pivot de la cheville et le sol.
skeleton_bone-FOOT_LENGTH = Longueur des pieds
skeleton_bone-FOOT_LENGTH-desc = Ceci est la distance entre vos chevilles et vos orteils.
    Pour l’ajuster, allez sur la pointe des pieds et modifiez-la jusqu’à ce que vos pieds virtuels restent en place.
skeleton_bone-FOOT_SHIFT = Décalage des pieds
skeleton_bone-FOOT_SHIFT-desc = Cette valeur correspond à la distance horizontale entre votre genou et votre cheville.
    Elle déplace le point d'ancrage de vos pieds pour s'adapter aux différentes armatures.
    Pour l'ajuster, inclinez un pied vers le bas après l'étalonnage en jeu. Si votre jambe descend,
    augmentez la valeur ; si elle monte, diminuez-la. Pensez à refaire un étalonnage après toute modification.
skeleton_bone-SHOULDERS_DISTANCE = Distance des épaules
skeleton_bone-SHOULDERS_DISTANCE-desc = Il s'agit de la distance verticale entre la base de votre cou et vos épaules.
    Pour l'ajuster, réglez « { skeleton_bone-UPPER_ARM } » sur 0, puis modifiez-la jusqu'à ce que vos trackers de coudes virtuels
    soient alignés verticalement avec vos vraies épaules.
skeleton_bone-SHOULDERS_WIDTH = Largeur des épaules
skeleton_bone-SHOULDERS_WIDTH-desc = Il s'agit de la distance horizontale entre vos épaules.
    Pour l'ajuster, réglez « { skeleton_bone-UPPER_ARM } » sur 0, puis modifiez-la jusqu'à ce que vos trackers de coudes virtuels
    soient alignés horizontalement avec vos vraies épaules.
skeleton_bone-arm_group = Longueur des bras
skeleton_bone-arm_group-desc = Il s'agit de la distance entre vos épaules et vos poignets.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-SHOULDERS_DISTANCE } », mettez « { skeleton_bone-HAND } »
    sur 0, puis modifiez-la jusqu'à ce que vos trackers de mains soient alignés avec vos poignets.
skeleton_bone-UPPER_ARM = Longueur des bras supérieurs
skeleton_bone-UPPER_ARM-desc = Il s'agit de la distance entre vos épaules et vos coudes.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-arm_group } », puis modifiez-la jusqu'à ce que
    vos trackers de coudes soient alignés avec vos vrais coudes.
skeleton_bone-LOWER_ARM = Longueur des avant-bras
skeleton_bone-LOWER_ARM-desc = Il s'agit de la distance entre vos coudes et vos poignets.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-arm_group } », puis modifiez-la jusqu'à ce que
    vos trackers de coudes soient alignés avec vos vrais coudes.
skeleton_bone-HAND = Longueur des mains
skeleton_bone-HAND-desc = Il s'agit de la distance entre vos poignets et vos phalanges.
    Pour l'ajuster, réglez d'abord correctement « { skeleton_bone-arm_group } », puis modifiez-la jusqu'à ce que
    vos trackers de mains soient alignés verticalement avec les jointures de vos doigts.

## Tracker reset buttons
reset-reset_all = Réinitialiser toutes les proportions
reset-reset_all_warning-reset = Réinitialiser les proportions
reset-reset_all_warning-cancel = Annuler
reset-full = Réinitialisation complète
reset-mounting = Réinitialiser l'alignement
reset-mounting-feet = Réinitialiser l'alignement des pieds
reset-mounting-toes = Étalonnage des orteils
reset-mounting-fingers = Réinitialiser l'alignement des doigts
reset-yaw = Réinitialisation horizontale
reset-error-mounting-need_full_reset = Nécessite une réinitialisation complète avant de le monter
reset-error-yaw-need_full_reset = Nécessite une réinitialisation complète avant une réinitialisation horizontale
reset-error-need_positional_head = L'étalonnage par pas nécessite un casque VR ou un tracker positionnel
reset-error-no_trackers = Aucun tracker disponible
reset-error-no_feet_tracker = Aucun tracker de pied assigné ou disponible

## Navigation bar
navbar-home = Accueil
navbar-devices = Devices
navbar-body_proportions = Proportions du corps
navbar-trackers_assign = Attribution des capteurs
navbar-mounting = Alignement des capteurs
navbar-onboarding = Assistant de configuration
navbar-recordings = Enregistrements
navbar-settings = Réglages
navbar-connect_trackers = Connecter les capteurs

## Biovision hierarchy recording
bvh-start_recording = Enregistrer BVH
bvh-stop_recording = Sauvegarder l’enregistrement BVH
bvh-recording = Enregistrement...
bvh-open_error = Impossible d’ouvrir le fichier BVH. Vérifiez le chemin d’accès et les droits d’écriture.
bvh-save_title = Sauvegarder l’enregistrement BVH

## Motion recording and playback
motion-title = Enregistrements de mouvements
motion-record = Démarrer l’enregistrement
motion-open = Ouvrir un enregistrement
motion-recent = Enregistrements récents
motion-forget = Retirer { $name } des enregistrements récents
motion-open-folder = Ouvrir le dossier contenant l’enregistrement
motion-folder-error = Impossible d’ouvrir le dossier.
motion-open-error = Impossible d’ouvrir { $name }.
motion-record-description = Enregistrez les données des trackers, les modifications des paramètres et les calibrages.
motion-open-description = Lisez un fichier .dangofbt_rec et examinez chaque action.
motion-starting = Démarrage de l’enregistrement…
motion-recording = Enregistrement en cours · { $time }
motion-saving = Sauvegarde de l’enregistrement…
motion-saved = Enregistrement sauvegardé · { $time }
motion-error = Échec de l’enregistrement · { $time }
motion-background = L’enregistrement continue sur les autres pages. Utilisez la barre du haut pour l’arrêter et le sauvegarder.
motion-stop = Arrêter et sauvegarder
motion-hide = Revenir à la capture
motion-review = Revoir l’enregistrement
motion-info = Trackers : { $count } · { $build } · { $platform }
motion-back = Fermer l’enregistrement
motion-incomplete = L’enregistrement a été interrompu. Seule la partie récupérée est disponible.
motion-offline = Lecture hors ligne
motion-comparison = Cet enregistrement provient d’une autre version ou plateforme. Vous pouvez comparer les mouvements, mais de légères différences sont possibles.
motion-timeline = Position de lecture
motion-prev = Image précédente
motion-next = Image suivante
motion-play = Lire
motion-pause = Pause
motion-rewind = Reculer de { $seconds } s
motion-forward = Avancer de { $seconds } s
motion-speed = Vitesse
motion-events = Événements
motion-inspect = Inspecter
motion-excerpt = Extrait
motion-no-events = Cet enregistrement ne contient aucun événement.
motion-in = Marquer le début
motion-out = Marquer la fin
motion-export = Enregistrer l’extrait sous…
motion-exported = Extrait enregistré.

## Tracking pause
tracking-unpaused = Pause de la capture
tracking-paused = Arrêter la pause de la capture

## Widget: Developer settings
widget-developer_mode = Mode développeur
widget-developer_mode-high_contrast = Contraste élevé
widget-developer_mode-precise_rotation = Rotation précise
widget-developer_mode-fast_data_feed = Flux de données rapide
widget-developer_mode-raw_slime_rotation = Rotation brute

## Widget: IMU Visualizer
widget-imu_visualizer = Rotation
widget-imu_visualizer-preview = Aperçu
widget-imu_visualizer-hide = Masquer
widget-imu_visualizer-rotation_raw = Brute
widget-imu_visualizer-rotation_preview = Aperçu
widget-imu_visualizer-acceleration = Accélération
widget-imu_visualizer-position = Position
widget-imu_visualizer-continuous_calibration = Calibration continue

## Tracker status
tracker-status-none = Pas de statut
tracker-status-busy = Occupé
tracker-status-error = Erreur
tracker-status-disconnected = Déconnecté
tracker-status-occluded = Obstrué
tracker-status-ok = OK
tracker-status-timed_out = Délai expiré
tracker-status-sleeping = En veille

## Tracker status columns
tracker-table-column-name = Nom
tracker-table-column-type = Type
tracker-table-column-battery = Batterie
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Temp. °C
tracker-table-column-linear-acceleration = Accél. X/Y/Z
tracker-table-column-rotation = Rotation X/Y/Z
tracker-table-column-position = Position X/Y/Z
tracker-table-column-continuous_calibration = Calibration continue
tracker-table-column-url = URL
tracker-table-column-pairing_id = ID d'appairage

## Tracker rotation
tracker-rotation-front = Avant
tracker-rotation-front_left = Avant-Gauche
tracker-rotation-front_right = Avant-Droite
tracker-rotation-left = Gauche
tracker-rotation-right = Droite
tracker-rotation-back = Arrière
tracker-rotation-back_left = Arrière-Gauche
tracker-rotation-back_right = Arrière-Droite
tracker-rotation-custom = Personnalisé
tracker-rotation-mounting_reset = (utilise l'orientation de réinitialisation du montage)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Fabricant
tracker-infos-display_name = Nom
tracker-infos-custom_name = Nom personnalisé
tracker-infos-url = URL du capteur
tracker-infos-hardware_identifier = ID Matériel
tracker-infos-mac_address = Adresse MAC
tracker-infos-imu = Capteur IMU
tracker-infos-board_type = Carte principale
tracker-infos-network_version = Version du protocole
tracker-infos-pairing_id = ID d'appairage
tracker-infos-magnetometer = Magnétomètre
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] Désctivé
    [ENABLED] Activé
    *[NOT_SUPPORTED] Non pris en charge
    }
tracker-infos-packet_loss = Pertes de paquets
tracker-infos-packets_lost = Paquets perdus
tracker-infos-packets_received = Paquets reçus

## Tracker settings
tracker-settings-back = Retour à la liste des capteurs
tracker-settings-title = Paramètres du capteur
tracker-settings-assignment_section = Attribution du capteur
tracker-settings-assignment_section-description = Partie du corps à laquelle le capteur est attribué.
tracker-settings-mounting_section = Orientation du capteur
tracker-settings-mounting_section-description = Dans quelle direction pointe le capteur ?
tracker-settings-mounting_section-edit = Changer l'orientation
tracker-settings-use_mag = Autoriser l'utilisation du magnétomètre sur ce capteur

# Multiline!
tracker-settings-use_mag-description = Ce tracker doit-il utiliser son magnétomètre pour réduire la dérive lorsque son utilisation est autorisée ? <b>N'éteignez pas votre tracker pendant que vous modifiez ce paramètre !</b>

    Vous devez d'abord autoriser l'utilisation du magnétomètre, <magSetting>cliquez ici pour accéder au paramètre</magSetting>.
tracker-settings-use_mag-label = Autoriser le magnétomètre

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Décalage de l'os
tracker-settings-bone_offset_section-description = Décalage de l'os par rapport à ce tracker, en mètres.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Nom personalisé
tracker-settings-name_section-description = Donnez-lui un joli surnom :3
tracker-settings-name_section-placeholder = Patte gauche d'Erimel
tracker-settings-name_section-label = Nom personalisé
tracker-settings-name_section-save_error = Impossible d'enregistrer le nom du tracker.
tracker-settings-forget = Oublier capteur
tracker-settings-forget-description = Déconnecte le tracker et le supprime de { -app-name }, ainsi que ses paramètres enregistrés (partie du corps, orientation de montage, nom). S'il est toujours allumé, il apparaîtra dans les nouveaux trackers sur la page d'accueil afin que vous puissiez l'ajouter de nouveau.
tracker-settings-forget-label = Oublier capteur
tracker-settings-forget-modal-title = Oublier ce tracker ?
tracker-settings-forget-modal-cancel = Annuler
tracker-settings-forget-modal-confirm = Oublier le tracker
tracker-settings-imu_graphs-title = Données du tracker en direct
tracker-settings-imu_graphs-raw_accel = Accélération brute
tracker-settings-imu_graphs-linear_accel = Accélération linéaire
tracker-settings-imu_graphs-raw_rotation = Rotation brute
tracker-settings-imu_graphs-rotation = Rotation
tracker-settings-imu_graphs-live-pause = Mettre en pause le flux en direct
tracker-settings-imu_graphs-live-resume = Reprendre le flux en direct
tracker-settings-update-unavailable-v2 = Aucune publication trouvée
tracker-settings-update-incompatible = Mise à jour impossible. Carte incompatible
tracker-settings-update-low-battery = Mise à jour impossible. Batterie inférieure à 50 %
tracker-settings-update-up_to_date = À jour
tracker-settings-update-blocked = Mise à jour indisponible ; aucune autre version n'est disponible.
tracker-settings-update = Mettre à jour maintenant
tracker-settings-update-title = Version du micrologiciel
tracker-settings-current-version = Actuel
tracker-settings-latest-version = Dernière version
tracker-settings-build-date = Date de build
tracker-settings-bootloader = Bootloader
device-firmware-target = Carte cible
device-firmware-size = Taille du firmware
device-firmware-ota = Protocole OTA
device-firmware-flash-base = Adresse de base de la flash
device-firmware-refresh = Actualiser les infos du firmware
device-firmware-pending = Actualisation…
device-firmware-success = Infos actualisées
device-firmware-failed = Échec de l’actualisation

## Dongle settings
dongle-infos-model = Modèle
dongle-infos-hardware_revision = Révision du hardware
dongle-status-connected = Connecté
dongle-status-disconnected = Déconnecté
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Retour à la liste des capteurs
dongle-settings-title = Paramètres du dongle
dongle-settings-name_section = Nom du dongle
dongle-settings-name_section-description = Donnez-lui un joli surnom :3
dongle-settings-name_section-placeholder = Le truc USB de Futura
dongle-settings-update = Mettre à jour maintenant
dongle-settings-update-title = Version du micrologiciel
dongle-settings-paired_trackers = Trackers appairés
dongle-settings-paired_trackers-empty = Aucun tracker n'est encore appairé à ce dongle.
dongle-settings-pair = Appairer un tracker
dongle-settings-forget_tracker = Oublier
dongle-settings-forget_tracker_aria = Oublier { $name }
dongle-settings-telemetry-title = Télémétrie en direct
dongle-settings-telemetry-select_trackers = Sélectionner des trackers
dongle-settings-telemetry-select_trackers-summary = { $count } sur { $total } trackers
dongle-settings-telemetry-show_min_max = Min/Max
dongle-settings-telemetry-chart_rssi = Intensité du signal (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Perte de paquets · %
dongle-settings-telemetry-chart_gaps = Écarts de perte · Interruptions de paquets relatives au TPS
dongle-settings-telemetry-footnote = Les écarts de perte indiquent les plages où les mises à jour de paquets ont été retardées par rapport au taux TPS du tracker. Des marques plus foncées et plus larges indiquent des interruptions plus longues.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Mettre en pause le flux en direct
dongle-settings-telemetry-live-resume = Reprendre le flux en direct

## Tracker part card info
tracker-part_card-unassigned = Non-attribué

## Body assignment menu
body_assignment_menu = Où attribuer ce capteur ?
body_assignment_menu-description = Choisissez où attribuer ce capteur. Vous pouvez également gérer tous les capteurs à la fois au lieu d'un à la fois.
body_assignment_menu-manage_trackers = Gérer tous les capteurs

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Attention:</b> Un capteur au cou peut être mortel s'il est trop serré,
    la sangle pourrait couper la circulation à la tête !
tracker_selection_menu-neck_warning-done = Je suis conscient des risques
tracker_selection_menu-neck_warning-cancel = Annuler

## Mounting menu
mounting_selection_menu = Dans quelle direction pointe ce capteur ?
mounting_selection_menu-close = Fermer

## Sidebar settings
settings-advanced_section = Paramètres avancés
settings-sidebar-profiles = Profils
settings-profiles-settings = Profils de paramètres
settings-profiles-settings-description = Votre configuration : trackers, sorties, réinitialisations, raccourcis et tous les autres paramètres. Le changement s'applique immédiatement.
settings-profiles-user = Profils utilisateur
settings-profiles-user-description = La personne portant les trackers : taille et proportions corporelles.
settings-profiles-new_settings = Nouveau profil
settings-profiles-new_user = Nouveau profil
settings-profiles-default_name = Profil { $n }
settings-profiles-start_from = Créer à partir de
settings-profiles-start_from-defaults = Paramètres par défaut
settings-profiles-start_from-copy = Copie de { $name }
settings-profiles-name = Nom du profil
settings-profiles-create = Créer
settings-profiles-save = Enregistrer
settings-profiles-cancel = Annuler
settings-profiles-rename = Renommer
settings-profiles-duplicate = Dupliquer
settings-profiles-delete = Supprimer
settings-profiles-delete-active = Sélectionnez un autre profil pour supprimer celui-ci
settings-profiles-delete_action = Supprimer
settings-profiles-delete_confirm = Supprimer « { $name } » ? Cette action est irréversible.
settings-profiles-copy_name = { $name } (copie)
settings-profiles-error-invalid_kind = Le type de profil est manquant.
settings-profiles-error-invalid_name = Les noms ne peuvent contenir que des lettres, chiffres, espaces, - et _, jusqu'à 64 caractères.
settings-profiles-error-already_exists = Un profil portant ce nom existe déjà.
settings-profiles-error-not_found = Ce profil n'existe plus.
settings-profiles-error-is_active = Le profil sélectionné ne peut pas être supprimé. Sélectionnez-en d'abord un autre.
settings-sidebar-search = Rechercher des paramètres et des pages
settings-sidebar-search-empty = Aucun résultat ne correspond à votre recherche
settings-sidebar-search-hint = Saisissez du texte pour rechercher tous les paramètres et pages
settings-sidebar-search-navigate = Naviguer
settings-sidebar-search-open = Ouvrir
settings-sidebar-search-close = Fermer
settings-search-section-page = Page
settings-search-manual_proportions = Proportions manuelles
settings-sidebar-general = Général
settings-sidebar-outputs = Sorties
settings-sidebar-routing = Routage des os
settings-sidebar-driver = Pilote SteamVR / Monado
settings-sidebar-resets = Réinitialisations
settings-sidebar-continuous_calibration = Calibration continue
settings-sidebar-tracking = Suivi
settings-sidebar-trackers = Capteurs
settings-sidebar-interface = Interface
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap et VMC
settings-sidebar-utils = Utilitaires
settings-sidebar-serial = Console série
settings-sidebar-logs = Journaux
settings-sidebar-appearance = Apparence
settings-sidebar-home = Ecran d'accueil
settings-sidebar-checklist = Checklist de suivi
settings-sidebar-behavior = Comportement
settings-sidebar-firmware-tool = Outil de micrologiciel DIY
settings-sidebar-vrc_warnings = Avertissements de configuration VRChat
settings-sidebar-advanced = Avancé

## Bone routing settings
settings-routing = Routage des os
settings-routing-description = Choisissez ce que chaque sortie envoie.
    SteamVR/Monado, VRChat OSC et VMC peuvent chacun recevoir un ensemble différent de parties du corps.
settings-routing-mode = Mode de routage
settings-routing-automatic-label = Routage automatique
settings-routing-automatic-description = Envoie chaque os vers la meilleure sortie afin que rien ne soit envoyé en double. Désactivez cette option pour choisir vous-même les sorties pour chaque os.
settings-routing-bone = Os
settings-routing-cell-required = Obligatoire pour cette sortie
settings-routing-cell-unavailable = Cette sortie n'est pas disponible sur cette plateforme
settings-routing-cell-duplicate = Cet os est routé vers plusieurs sorties, ce qui peut afficher des trackers en double dans les applications
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] est routé
    *[other] sont routés
    } vers plusieurs sorties ({ $outputs }), ce qui peut afficher des trackers en double dans les applications.
settings-routing-outputs = Sorties
settings-routing-bones = Os
settings-routing-bones-description = Désactivez le mode automatique pour choisir vous-même les os pour chaque sortie.
settings-routing-legend-sent = Envoyé
settings-routing-legend-not_sent = Pris en charge, non envoyé
settings-routing-legend-unsupported = Non pris en charge
settings-routing-legend-editable = Modifiable
settings-routing-output-driver = Pilote SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $routed } sur { $accepts } os routés
settings-routing-output-badge-sending = Envoi en cours
settings-routing-output-sending-description = Connecté et reçoit les os.
settings-routing-output-badge-stopped = À l'arrêt
settings-routing-output-stopped-description = Le pilote SteamVR ou Monado n'est pas connecté.
settings-routing-output-badge-idle = Inactif
settings-routing-output-idle-description = Activé, mais aucun point de terminaison distant n'a été trouvé.
settings-routing-output-badge-off = Désactivé
settings-routing-output-off-description = Désactivé dans ses paramètres.
settings-routing-output-badge-empty = Rien de routé
settings-routing-output-empty-description = Activé, mais aucun os n'y a été routé.
settings-routing-output-badge-unavailable = Indisponible
settings-routing-output-unavailable-description = Cette sortie n'est pas disponible sur cette plateforme.
settings-routing-group-spine = Colonne vertébrale et torse
settings-routing-group-legs = Jambes
settings-routing-group-arms = Bras
settings-routing-group-fingers = Doigts
settings-routing-row-left_fingers = Doigts gauches
settings-routing-row-right_fingers = Doigts droits
settings-routing-group-toes = Orteils
settings-routing-row-left_toes = Orteils gauches
settings-routing-row-right_toes = Orteils droits
settings-routing-hands-warning = Si une manette compatible est connectée, { -app-name } fournit les données des articulations des doigts suivies. Sans manette, une main virtuelle prend sa place.
settings-routing-hands-question = Envoyer les données de cette main à SteamVR ?
settings-routing-hands-warning-cancel = Annuler
settings-routing-hands-warning-done = Router les mains
settings-routing-skeletal_hands = Pour suivre les doigts, envoyez les données de la main à SteamVR. Les manettes compatibles conservent leurs commandes et fournissent les données des articulations non suivies.
settings-routing-legs-foot_merge_note = Pour les sorties de trackers virtuels, les trackers de cheville (jambe inférieure) et de pied sont combinés en un seul tracker de pied par jambe ; moins de trackers virtuels peuvent donc être envoyés que ceux que vous portez. VMC continue d'envoyer ces os séparément.
settings-routing-virtual_hand_suppressed-note = Le suivi des doigts continue pendant le suivi de secours de la manette. Sans manette, la main virtuelle nécessite une IMU au poignet et un capteur sur un doigt de la même main.

## SteamVR / Monado output settings

settings-driver = Pilote SteamVR / Monado
settings-driver-description = Paramètres du pilote SlimeVR, utilisé aussi bien par SteamVR que par Monado.
settings-driver-output_group = Sortie
settings-driver-data_group = Données envoyées
settings-driver-enable = Activer
settings-driver-enable-description = Envoyez vos trackers vers SteamVR ou Monado et recevez-en via le pilote SlimeVR. Si cette option est désactivée, ils ne pourront pas du tout se connecter à { -app-name }.
settings-driver-status-title = État
settings-driver-status-connection = Connexion du pilote
settings-driver-status-badge-connected = Connecté
settings-driver-status-badge-waiting = En attente
settings-driver-status-badge-disabled = Désactivé
settings-driver-status-badge-unavailable = Indisponible
settings-driver-status-badge-not_sending = Aucun envoi
settings-driver-status-connection-connected = Un pilote est connecté et reçoit vos trackers.
settings-driver-status-connection-input_only = La sortie de trackers virtuels est désactivée ; les entrées du casque et des contrôleurs restent actives.
settings-driver-status-connection-no_trackers = Un pilote est connecté, mais aucun tracker virtuel n'est envoyé.
settings-driver-status-connection-waiting = En attente de la connexion de SteamVR ou Monado via le pilote SlimeVR.
settings-driver-status-connection-disabled = Désactivé, aucune connexion ne peut donc être établie.
settings-driver-status-connection-unavailable = Cette sortie n'existe pas sur cette plateforme.
settings-driver-status-trackers = Trackers virtuels
settings-driver-status-trackers-count =
    { $count ->
    [one] { $count } tracker virtuel
    *[other] { $count } trackers virtuels
    }
settings-driver-status-trackers-off = L'envoi de trackers vers SteamVR est désactivé. Les données du casque et des contrôleurs restent actives.
settings-driver-status-trackers-empty-auto = Aucun tracker virtuel ne peut être envoyé automatiquement pour le moment. Vérifiez l'attribution des trackers et le Routage des os.
settings-driver-status-trackers-empty-manual = Aucun tracker virtuel n'est envoyé pour le moment. Vérifiez les os sélectionnés dans le Routage des os ainsi que les réglages de suivi des mains.
settings-driver-foot_merge_note = Les trackers de cheville (jambe inférieure) et de pied sont combinés en un seul tracker de pied par jambe ; SteamVR / Monado peut donc afficher moins de trackers que vous n'en portez.
settings-driver-bones = Os envoyés
settings-driver-bones-description = Les os envoyés par cette sortie sont configurés dans le routage des os.
settings-driver-bones-link = Ouvrir le routage des os
settings-driver-velocity = Envoyer la vélocité
settings-driver-velocity-description = Envoie les données de vélocité linéaire et angulaire au pilote. Permet la prédiction de pose des trackers dans SteamVR/Monado et la compatibilité avec les applications qui attendent ces données.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Secours de suivi des contrôleurs
settings-driver-controller_fallback-description = Pilotez les contrôleurs SteamVR à partir de trackers IMU de bras et de main calibrés lorsque le suivi optique des contrôleurs est perdu ou diverge. Nécessite le pilote OpenVR { -app-name } intégré.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Activer le secours de suivi des contrôleurs
settings-driver-controller_fallback-enable-description = Nécessite des trackers IMU de haut du bras, d'avant-bras et de main calibrés sur chaque main prise en charge ainsi qu'un casque 6DoF. Effectuez une réinitialisation complète en tenant vos contrôleurs suivis pour associer le décalage rigide.
settings-driver-controller_fallback-deadzone = Zone morte de pose
settings-driver-controller_fallback-deadzone-description = Seuil de distance entre la position de l'IMU et celle du contrôleur avant que le secours prenne le relais.
settings-driver-controller_fallback-interpolation = Transition fluide
settings-driver-controller_fallback-interpolation-description = Lisse la position et la rotation du contrôleur lors de l'activation et de la sortie du secours dans la plage d'interpolation.
settings-driver-controller_fallback-interpolation_range = Plage d'interpolation
settings-driver-controller_fallback-interpolation_range-description = Distance maximale sur laquelle le lissage de transition est appliqué. Les écarts plus grands basculent instantanément.
steamvr-fingers-reconnect-left = Pour activer le suivi des doigts, éteignez puis rallumez le contrôleur gauche.
steamvr-fingers-reconnect-right = Pour activer le suivi des doigts, éteignez puis rallumez le contrôleur droit.
steamvr-fingers-reconnect-both = Pour activer le suivi des doigts, éteignez puis rallumez les deux contrôleurs.
settings-driver-controller_fallback-left_hand = Contrôleur gauche
settings-driver-controller_fallback-right_hand = Contrôleur droit
settings-driver-controller_fallback-virtual_hand_suppressed = Le tracker virtuel du poignet est en pause pour éviter les poses en double. Le suivi des doigts reste disponible.
settings-driver-controller_fallback-hook-peer_unsupported = Le pilote connecté ne prend pas en charge les extensions de secours de suivi des contrôleurs. Passez au pilote OpenVR { -app-name } intégré.
settings-driver-controller_fallback-hook-runtime_unsupported = L'interception de pose des contrôleurs n'est pas prise en charge sur cette architecture matérielle.
settings-driver-controller_fallback-hook-install_failed = Impossible d'installer le crochet de pose des contrôleurs SteamVR dans cette session.
settings-driver-controller_fallback-state-unavailable = Indisponible
settings-driver-controller_fallback-state-checking = Vérification
settings-driver-controller_fallback-state-needs_full_reset = Réinitialisation complète requise
settings-driver-controller_fallback-state-pairing = Appairage
settings-driver-controller_fallback-state-armed = Armé
settings-driver-controller_fallback-state-overriding = Secours actif
settings-driver-controller_fallback-state-recovering = Retour au suivi natif
settings-driver-controller_fallback-state-suspended = Suspendu
settings-driver-controller_fallback-state_desc-unavailable = Le secours n'est pas actif pour cette main.
settings-driver-controller_fallback-state_desc-checking = Vérification de la cohérence du repère du contrôleur avec SteamVR avant l'armement.
settings-driver-controller_fallback-state_desc-needs_full_reset = Effectuez une réinitialisation complète tout en tenant le contrôleur suivi pour associer le décalage.
settings-driver-controller_fallback-state_desc-pairing = Restez immobile un bref instant pour verrouiller le décalage entre le contrôleur et la main.
settings-driver-controller_fallback-state_desc-armed = Surveillance du suivi optique du contrôleur ; prêt à prendre le relais en cas de perte.
settings-driver-controller_fallback-state_desc-overriding = Pilotage de la pose du contrôleur depuis vos trackers IMU de bras et de main.
settings-driver-controller_fallback-state_desc-recovering = Transition fluide vers le retour au suivi natif du contrôleur.
settings-driver-controller_fallback-state_desc-suspended = Mis en pause temporairement pendant que le suivi est en pause ou que les données IMU sont obsolètes.
settings-driver-controller_fallback-availability-missing_hand_imu = Assignez un tracker IMU physique à cette main.
settings-driver-controller_fallback-availability-missing_arm_imu = Assignez des trackers IMU physiques de haut du bras et d'avant-bras de ce côté.
settings-driver-controller_fallback-availability-needs_imu_calibration = Effectuez d'abord une réinitialisation complète pour calibrer les IMU du bras et de la main.
settings-driver-controller_fallback-availability-source_unavailable = Un ou plusieurs trackers IMU de bras/main sont hors ligne ou indisponibles.
settings-driver-controller_fallback-availability-no_positional_head = En attente d'une position active d'un casque 6DoF.
settings-driver-controller_fallback-availability-depends_on_controller = La chaîne du bras dépend d'un contrôleur SteamVR ; assignez des IMU physiques pour éviter une boucle de rétroaction.
settings-driver-controller_fallback-availability-paused = Le suivi est actuellement en pause.
settings-driver-controller_fallback-availability-reset_in_progress = Réinitialisation en cours.
settings-driver-controller_fallback-reason-tracking_lost = Suivi natif du contrôleur perdu ; pilotage via les IMU.
settings-driver-controller_fallback-reason-stalled = Flux de pose natif du contrôleur figé ; pilotage via les IMU.
settings-driver-controller_fallback-reason-diverged = La pose du contrôleur a divergé au-delà de la zone morte ; pilotage via les IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = Déplacez légèrement le contrôleur dans le champ de vision pour confirmer le retour du suivi optique.
settings-driver-controller_fallback-reason-native_model_disagreement = Le contrôleur natif bouge de façon fluide mais diverge de la pose IMU ; recalibrez avec une réinitialisation complète.
settings-driver-controller_fallback-reason-transform_mismatch = L'autovérification du repère du contrôleur ne correspondait pas aux poses brutes de SteamVR ; remplacement désactivé par sécurité.
settings-driver-controller_fallback-reason-no_controller = Aucun contrôleur SteamVR connecté détecté pour cette main.
settings-driver-controller_fallback-reason-space_unknown = En attente de la transformation de l'espace de jeu debout SteamVR.
settings-driver-controller_fallback-reason-source_stale = Le flux de pose IMU du bras/de la main est devenu obsolète ; retour au suivi natif.
settings-driver-controller_fallback-reason-budget_exhausted = Durée maximale de masquage bref atteinte. En attente de la reprise du suivi de la manette.
settings-driver-controller_fallback-mode-two_imu_armed = Les IMU du bras et de l’avant-bras sont prêtes à prendre le relais en cas de masquage bref.
settings-driver-controller_fallback-mode-two_imu_overriding = Les IMU du bras et de l’avant-bras assurent le suivi pendant le bref masquage.

## Tracker mechanics
settings-general-mounting_method = Méthode d'étalonnage du montage
settings-general-mounting_method-pose_only = Utilisé uniquement lors de l'étalonnage du montage par posture.
settings-general-mounting_method-description = Méthode d'étalonnage du montage à utiliser pour étalonner l'orientation de montage de vos trackers.
settings-general-tracker_mechanics-filtering = Filtrage
settings-general-tracker_mechanics-filtering-smoothing-strength = Intensité du lissage
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Lisse les mouvements. Définissez sur 0 pour désactiver.
settings-general-tracker_mechanics-filtering-prediction-strength = Intensité de la prédiction
settings-general-tracker_mechanics-filtering-prediction-strength-description = Compense la latence. Définissez sur 0 pour désactiver.
settings-general-fk_settings-reset_behaviour_group = Comportement de réinitialisation
settings-general-tracker_mechanics-yaw-reset-smooth-time = Temps de fluidification de la réinitialisation horizontale (0s désactive la fluidification)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Lisse les rotations des trackers lors d'une réinitialisation du lacet. 0 s désactive le lissage.
settings-general-tracker_mechanics-save_mounting_reset = Enregistrer la calibration de la réinitialisation automatique de l'alignement
settings-general-tracker_mechanics-save_mounting_reset-description = Enregistre les calibrations des réinitialisation automatiques d'alignement pour les capteurs entre les redémarrages.
    Utile lorsque vous portez une combinaison où les capteurs ne bougent pas entre les sessions. <b>Non recommandé pour les utilisateurs normaux !</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Réinitialisation horizontale automatique allongé
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Aligne automatiquement le lacet horizontal à l'aide des axes longitudinaux de la tête et des os lorsque vous êtes allongé sur le dos ou sur le côté.
    Gardez les jambes tendues et le menton neutre lors d'une réinitialisation sur le côté.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = Sur un iPad avec une puce de série M, activez SlimeNRF dans Réglages → Général → Pilotes.
hid-forward-title = Récepteurs distants
hid-forward-description = Recevez ou transférez des récepteurs USB SlimeNRF sur le réseau.
hid-forward-host = Recevoir
hid-forward-relay = Transférer
hid-forward-host-help = Utilisez les récepteurs branchés sur un autre appareil. Lancez l’écoute, puis associez les deux appareils.
hid-forward-relay-help = Transférez vos récepteurs USB à un hôte de confiance. Il pourra les contrôler et mettre à jour leur micrologiciel.
hid-forward-name = Nom de l’appareil
hid-forward-port = Port UDP
hid-forward-port-error = Saisissez un port entre 1 et 65535.
hid-forward-target = Adresse de l’hôte ou lien d’association
hid-forward-search = Rechercher des hôtes
hid-forward-searching = Recherche d’hôtes sur le réseau…
hid-forward-verify = Comparez les codes sur les deux appareils. Associez-les uniquement si les codes sont identiques.
hid-forward-match = Les codes correspondent
hid-forward-reject = Refuser
hid-forward-wait = En attente de l’autre appareil…
hid-forward-link-help = Utilisez cette adresse pour l’association manuelle ou envoyez un lien à usage unique en privé. Tout nouveau lien annule le précédent.
hid-forward-copy = Copier le lien d’association
hid-forward-cancel-link = Annuler le lien
hid-forward-trusted = Appareils de confiance
hid-forward-forget = Oublier « { $name } » ?
hid-forward-remote = Distant
hid-forward-network = Pertes réseau { $loss }
hid-forward-radio = Pertes radio { $loss }
hid-forward-jitter = Gigue { $time }
hid-forward-redundancy = Redondance { $mode }
hid-forward-permission = Accès au réseau local
hid-forward-permission-help = Autorisez l’accès pour détecter les appareils et vous connecter à un hôte de votre réseau.
hid-forward-allow = Autoriser l’accès
hid-forward-awake = Garder l’écran allumé pendant le transfert
hid-forward-awake-help = Le Wi-Fi à faible latence nécessite que l’écran soit allumé et l’application au premier plan.
hid-forward-active = Traqueurs actifs et récepteurs transférés · { $count }
hid-forward-invalid-target = Saisissez une adresse d’hôte et un port valides ou un lien d’appairage.
hid-forward-denied = L’appairage a été refusé ou a expiré. Recommencez sur les deux appareils.
hid-forward-pin-changed = L’identité de l’hôte a changé. Vérifiez l’appareil avant de supprimer l’identité enregistrée.
hid-forward-interfaces = Interfaces disponibles
hid-forward-redundancy-mode = Redondance des mouvements
hid-forward-redundancy-mode-help = Le mode automatique n’active les copies de paquets qu’en cas de perte réseau détectée. Forcez un niveau fixe sur un Wi-Fi perturbé ou pour les tests.
hid-forward-redundancy-auto = Automatique
hid-forward-redundancy-off = Désactivé
hid-forward-redundancy-copy1 = Forcer Copy-1
hid-forward-redundancy-copy2 = Forcer Copy-2
hid-forward-battery = Utilisation de la batterie en arrière-plan
hid-forward-battery-restricted = Optimisée
hid-forward-battery-unrestricted = Non restreinte
hid-forward-battery-restricted-help = L’optimisation de la batterie peut suspendre ou déconnecter le relais lorsque l’écran s’éteint. Autorisez l’utilisation non restreinte en arrière-plan pour un relais fiable écran éteint.
hid-forward-battery-unrestricted-help = L’utilisation non restreinte en arrière-plan est activée. Certains appareils peuvent tout de même limiter la latence Wi-Fi ou l’alimentation USB écran éteint.
hid-forward-battery-allow = Autoriser sans restriction
hid-forward-service-inactive = Le service de suivi au premier plan d’Android n’est pas actif. Rouvrez l’application ou autorisez les notifications et l’activité en arrière-plan dans les paramètres système.
settings-general-tracker_mechanics-magnetometer_group = Magnétomètre · Trackers Wi-Fi
settings-general-tracker_mechanics-connection_group = Connexion
settings-general-tracker_mechanics-use_mag_on_all_trackers = Utiliser le magnétomètre sur tous les capteurs IMU qui le prennent en charge
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Utilise le magnétomètre sur tous les trackers dotés d'un micrologiciel compatible, réduisant ainsi la dérive dans les environnements magnétiques stables.
    Peut être désactivé individuellement dans les paramètres de chaque tracker. <b>Veuillez n'éteindre aucun tracker pendant que vous modifiez cette option !</b>
settings-general-tracker_mechanics-trackers_over_usb = Capteurs via USB
settings-general-tracker_mechanics-trackers_over_usb-description = Permet de recevoir des données de suivi HID via USB. Assurez-vous que les capteurs connectés ont <b>la connexion via HID</b> activée !
settings-general-tracker_mechanics-timeout_delay = Délai d'expiration
settings-general-tracker_mechanics-timeout_delay-description = Durée avant qu'un tracker soit marqué comme « { tracker-status-disconnected } » lorsque la connexion est perdue.
settings-continuous_calibration-description = Chaque tracker à 6 axes corrige sa propre dérive en lacet lorsqu'il est immobile. En mouvement, la calibration utilise le mouvement des articulations et le déplacement du torse. Les rotations rapides et les chocs suspendent les corrections des jambes. Les trackers utilisant un magnétomètre ou une référence optique conservent leur propre cap.
settings-continuous_calibration-enabled-label = Activer la calibration continue
settings-continuous_calibration-enabled-label-description = Activez ou désactivez la stabilisation automatique de la dérive en lacet pour tous les trackers IMU à 6 axes. La désactivation efface les corrections de cap apprises.
settings-continuous_calibration-status_group = État
settings-continuous_calibration-status-correction = Correction
settings-continuous_calibration-status-position = Position actuelle détectée
settings-continuous_calibration-position-unknown = Non reconnue
settings-continuous_calibration-position-standing = Debout
settings-continuous_calibration-position-sitting = Assis
settings-continuous_calibration-position-flat = Au sol
settings-continuous_calibration-position-kneeling = À genoux
settings-continuous_calibration-trackers-missing = Aucun tracker pour : { $parts }.
settings-continuous_calibration-status-badge-disabled = Désactivé
settings-continuous_calibration-status-badge-correcting = Active
settings-continuous_calibration-status-badge-not_correcting = Aucune correction
settings-continuous_calibration-status-text-disabled = Activez la calibration continue pour stabiliser automatiquement la dérive en lacet des IMU à 6 axes.
settings-continuous_calibration-status-text-correcting = La calibration conserve la dernière correction lorsque le mouvement rend la dérive difficile à mesurer.
settings-continuous_calibration-trackers_group = Trackers actifs
settings-continuous_calibration-tracker-tracking = Suivi actif
settings-continuous_calibration-tracker-bypass-mag = Magnétomètre
settings-continuous_calibration-tracker-bypass-ref = Référence optique
settings-continuous_calibration-tracker-none = Aucun tracker assigné n'est encore connecté.
settings-continuous_calibration-tracker-sigma = Incertitude ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Fixation ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Les trackers en mouvement ne sont pas corrigés dans cette posture.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Prête
settings-continuous_calibration-status-badge-pose-not_recorded = Non enregistrée
settings-continuous_calibration-status-badge-pose-disabled = Désactivée
settings-continuous_calibration-status-badge-pose-unknown = Non reconnue
settings-continuous_calibration-status-pose-ready = Les trackers en mouvement peuvent être corrigés grâce à cette posture.
settings-continuous_calibration-status-pose-not_recorded = Enregistrez cette posture pour que les trackers en mouvement puissent être corrigés lorsque vous l'adoptez.
settings-continuous_calibration-status-pose-disabled = Cette posture est désactivée ; les trackers en mouvement ne sont donc pas corrigés dans cette posture.
settings-continuous_calibration-status-pose-unknown = Votre position ne correspond à aucune posture enregistrée ; les trackers en mouvement ne sont donc pas corrigés.
settings-continuous_calibration-status-largest_correction = Plus grande correction
settings-continuous_calibration-status-largest_correction-part = { $part }, depuis votre dernière réinitialisation.
settings-continuous_calibration-status-largest_correction-none = Aucun tracker n'a été corrigé depuis votre dernière réinitialisation.
settings-continuous_calibration-status-largest_correction-off = Aucune correction n'est appliquée lorsque la calibration continue est désactivée.
settings-continuous_calibration-poses_group = Postures détendues
settings-continuous_calibration-poses_group-description = Stay Aligned doit savoir comment reposent vos jambes dans chacune des postures dans lesquelles vous jouez. Enregistrez celles que vous utilisez. Seuls vos jambes et votre torse sont pris en compte ; vos bras et vos mains peuvent être placés n'importe où.
settings-continuous_calibration-pose-standing = Debout
settings-continuous_calibration-pose-standing-description = Tenez-vous debout de façon détendue, les jambes dans leur posture naturelle.
settings-continuous_calibration-pose-sitting = Assis sur une chaise
settings-continuous_calibration-pose-sitting-description = Asseyez-vous de façon détendue sur une chaise, les pieds posés au sol.
settings-continuous_calibration-pose-flat = Assis au sol ou allongé sur le dos
settings-continuous_calibration-pose-flat-description = Asseyez-vous de façon détendue au sol, les jambes étendues devant vous.
settings-continuous_calibration-badge-recorded = Enregistrée
settings-continuous_calibration-badge-not_recorded = Non enregistrée
settings-continuous_calibration-badge-default = Par défaut
settings-continuous_calibration-record = Enregistrer
settings-continuous_calibration-record_again = Enregistrer à nouveau
settings-continuous_calibration-toggle-record_first = Enregistrez d'abord cette posture
settings-continuous_calibration-debug-label = Débogage
settings-continuous_calibration-debug-description = Joignez vos paramètres lorsque vous signalez des problèmes de calibration continue.
settings-continuous_calibration-debug-copy-label = Copier les paramètres dans le presse-papiers
settings-continuous_calibration-debug-copy-short = Copier

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Annuler
settings-continuous_calibration-recorder-step-trackers = Trackers
settings-continuous_calibration-recorder-step-full_reset = Réinitialisation complète
settings-continuous_calibration-recorder-step-mounting = Étalonnage du montage
settings-continuous_calibration-recorder-step-feet_mounting = Étalonnage des pieds
settings-continuous_calibration-recorder-step-record = Enregistrer la posture
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned nécessite un tracker sur le torse, la taille ou les hanches, ainsi que sur les deux cuisses et les deux chevilles.
settings-continuous_calibration-recorder-trackers-assign = Assigner les trackers
settings-continuous_calibration-recorder-full_reset-intro = Les postures sont mesurées à partir de trackers étalonnés ; vous devez donc d'abord effectuer une réinitialisation complète de vos trackers.
settings-continuous_calibration-recorder-mounting-intro = L'orientation de vos jambes est mesurée selon la façon dont les trackers sont montés ; ils doivent donc d'abord être étalonnés.
settings-continuous_calibration-recorder-feet_mounting-intro = L'angle de vos pieds est mesuré selon la façon dont les trackers de pieds sont montés, et vos pieds disposent de leur propre étalonnage.
settings-continuous_calibration-recorder-arms = Les bras et les mains peuvent être placés n'importe où.
settings-continuous_calibration-recorder-record-step-0 = 1. Appuyez sur « Démarrer », puis adoptez la posture.
settings-continuous_calibration-recorder-record-step-1 = 2. Restez immobile. La posture est enregistrée dès que tous vos trackers sont immobiles.
settings-continuous_calibration-recorder-start = Démarrer
settings-continuous_calibration-recorder-start_over = Recommencer
settings-continuous_calibration-recorder-try_again = Réessayer
settings-continuous_calibration-recorder-redo_preparation = Refaire la préparation
settings-continuous_calibration-recorder-live-hold = Maintenez la posture et gardez vos trackers immobiles.
settings-continuous_calibration-recorder-live-wrong_pose = Mauvaise posture.
settings-continuous_calibration-recorder-live-detected = Détecté : { $position }.
settings-continuous_calibration-recorder-live-not_still = Certains trackers ne sont pas restés immobiles.
settings-continuous_calibration-recorder-live-missing = Certains trackers sont manquants.
settings-continuous_calibration-recorder-live-not_calibrated = Vos trackers doivent d'abord être réinitialisés.
settings-continuous_calibration-recorder-part-upper_body = Haut du corps
settings-continuous_calibration-recorder-state-still = Immobile
settings-continuous_calibration-recorder-state-moving = En mouvement

## Keybinds Page
settings-keybinds-description = Modifier les raccourcis clavier de différentes actions
keybind_config-keybind_name = Raccourci
keybind_config-keybind_value = Combinaison
keybind_config-keybind_delay = Délai (secondes)
settings-keybinds_full-reset = Réinitialisation complète
settings-keybinds_yaw-reset = Réinitialisation du lacet
settings-keybinds_mounting-reset = Réinitialisation du montage
settings-keybinds_feet-mounting-reset = Réinitialisation du montage des pieds
settings-keybinds_pause-tracking = Mettre le suivi en pause
settings-keybinds_reset-all-button = Tout réinitialiser
settings-keybinds-system-managed-description = Votre environnement de bureau gère lui-même les raccourcis globaux ; ils doivent donc être modifiés dans les paramètres système.
settings-keybinds-open-system-settings-button = Ouvrir les paramètres système
settings-keybinds-system-managed-hint = Défini dans les paramètres système
settings-keybinds-unsupported-description = Les raccourcis globaux ne sont pas pris en charge sur cette plateforme.
settings-sidebar-keybinds = Raccourcis clavier
settings-keybinds-recorder-modal-title = Attribuer un raccourci pour
settings-keybinds-recorder-modal-unbind-button = Dissocier
settings-keybinds-recorder-modal-done-button = Fait
settings-keybinds-recorder-modal-cancel-button = Annuler
settings-keybinds-recorder-modal-key-enter = Entrée
settings-keybinds-recorder-modal-key-backspace = Retour arrière
settings-keybinds-recorder-modal-key-escape = Échap
settings-keybinds-already-assigned = Déjà utilisé par { $name }
settings-keybinds-click-to-record = Cliquez pour enregistrer le raccourci
settings-keybinds-change-shortcut = Cliquez pour modifier le raccourci
settings-keybinds-reset-single = Rétablir le raccourci par défaut
settings-reset-single = Rétablir ce paramètre par défaut
settings-keybinds-recorder-hint-recording = Maintenez les touches souhaitées, puis relâchez-les
settings-keybinds-error-unsupported-key = Cette touche ne peut pas être utilisée dans un raccourci
settings-keybinds-error-add-modifier = Maintenez Ctrl, Alt ou Super avec cette touche

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Limitage au sol

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Correction du glissement
settings-general-fk_settings-leg_tweak-toe_snap = Correction des orteils
settings-general-fk_settings-leg_tweak-foot_plant = Correction des pieds
settings-general-fk_settings-leg_tweak-skating_correction-amount = Force de la correction du glissement
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Une valeur plus élevée entraîne une correction plus agressive au détriment de la précision lors de certains mouvements.
settings-general-fk_settings-leg_tweak-skating_correction-description = Corrige le glissement des pieds, mais peut réduire la précision lors de certains mouvements.
settings-general-fk_settings-leg_tweak-floor_clip-description = Empêche les pieds de traverser le sol en les rehaussant lorsque cela se produit.
settings-general-fk_settings-leg_tweak-toe_snap-description = Lorsque vous n'utilisez pas de trackers de pieds, estime la rotation de vos pieds lorsque vous vous mettez sur la pointe des pieds.
settings-general-fk_settings-leg_tweak-foot_plant-description = Lorsque vous n'utilisez pas de trackers de pieds, maintient vos pieds parallèles au sol lorsqu'ils le touchent.
settings-general-fk_settings-leg_fk = Capture des jambes
settings-general-fk_settings-knee_separation = Angle d’écartement des genoux
settings-general-fk_settings-knee_separation-description = Les valeurs positives écartent les genoux, les valeurs négatives les rapprochent. L’angle s’applique à chaque cuisse.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Forcer la réinitialisation de l'alignement des pieds
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Forcer la réinitialisation de l'alignement des pieds pendant la réinitialisation d'alignement générale.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Angle d'ouverture des pieds lors du calibrage par pose
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Angle de rotation externe des pieds supposé pendant le calibrage d'alignement par pose. La valeur par défaut est de 0 degré.
settings-general-fk_settings-constraints_group = Contraintes
settings-general-fk_settings-enforce_joint_constraints = Limites articulaires
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Empêche les articulations de tourner au-delà de leur limite
settings-general-fk_settings-position_group = Suivi de position
settings-general-fk_settings-ik = Données de position
settings-general-fk_settings-ik-use_position-description = Utilise les données de position des trackers qui en fournissent pour la cinématique inverse (IK). Lorsque vous activez cette option, veillez à effectuer une réinitialisation complète et à réétalonner en jeu.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Réinitialiser l'attitude du casque VR
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Réinitialise la rotation verticale d'un casque VR lors d'une réinitialisation complète. Utile lorsque vous le portez sur le front pour le VTubing ou la capture de mouvement. Ne pas activer pour la VR.
settings-general-fk_settings-arms_mounting_reset_mode = Mode de réinitialisation du montage des bras
settings-general-fk_settings-arms_mounting_reset_mode-description = Modifie la posture des bras attendue pour la réinitialisation du montage.
settings-general-fk_settings-arms_mounting_reset_mode-back = En arrière
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Attend le haut des bras vers l'arrière et les avant-bras vers l'avant. Recommandé pour la VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = Pose en T
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Attend les bras levés sur les côtés.
settings-general-fk_settings-arms_mounting_reset_mode-forward = En avant
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Attend les bras levés vers l'avant. Recommandé pour le VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Ratios du squelette
settings-general-fk_settings-skeleton_settings-ratios-description = Ajustez le comportement du squelette. Vous devrez peut-être modifier vos proportions après avoir changé ces paramètres.
settings-general-fk_settings-skeleton_settings-spine_curvature = Courbure de la colonne vertébrale
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Degré de courbure de la colonne vertébrale lorsque vous vous penchez plutôt que de rester droit. Utilisez une valeur plus faible pour des mouvements plus rigides ou plus élevée pour des mouvements plus souples.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Estimer les trackers manquants de la colonne de haut en bas
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Pour les trackers manquants de la colonne vertébrale, mesure dans laquelle s'appuyer sur les trackers inférieurs plutôt que sur les trackers supérieurs. Utilisez une valeur plus faible pour mieux isoler les hanches ou plus élevée pour gagner en stabilité en position allongée.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Interpoler la torsion du haut des jambes avec celle du bas des jambes
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Mesure dans laquelle la torsion du haut de vos jambes suit celle du bas de vos jambes. Utilisez une valeur plus faible pour la capture de mouvement ou plus élevée pour la VR.
settings-general-fk_settings-knee_alignment = Compensation d'alignement du bas de jambe
settings-general-fk_settings-knee_alignment-description = Compense l'inclinaison du tibia en valgus (genoux en X) ou varus (jambes arquées) séparément debout et genoux fléchis à 90°. Une valeur positive incline les chevilles vers l'extérieur ; négative vers l'intérieur.
settings-general-fk_settings-knee_alignment-standing_left = Bas de jambe gauche (debout)
settings-general-fk_settings-knee_alignment-standing_left-description = Décalage d'inclinaison latérale du tibia gauche vers l'extérieur (+) ou l'intérieur (-) en position debout.
settings-general-fk_settings-knee_alignment-standing_right = Bas de jambe droit (debout)
settings-general-fk_settings-knee_alignment-standing_right-description = Décalage d'inclinaison latérale du tibia droit vers l'extérieur (+) ou l'intérieur (-) en position debout.
settings-general-fk_settings-knee_alignment-bent_left = Bas de jambe gauche (fléchi à 90°)
settings-general-fk_settings-knee_alignment-bent_left-description = Inclinaison du tibia gauche vers l'extérieur (+) ou l'intérieur (-) lorsque le genou est fléchi à 90° (par ex. assis).
settings-general-fk_settings-knee_alignment-bent_right = Bas de jambe droit (fléchi à 90°)
settings-general-fk_settings-knee_alignment-bent_right-description = Inclinaison du tibia droit vers l'extérieur (+) ou l'intérieur (-) lorsque le genou est fléchi à 90° (par ex. assis).
settings-general-fk_settings-self_localization-title = Mode Mocap
settings-general-fk_settings-self_localization-description = Estime le déplacement du corps quand la position de la tête est inconnue. La position mesurée de la tête est prioritaire. Ce mode est facultatif pour BVH et VMC.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Actions des trackers
settings-general-gesture_control-description = Permet de déclencher des réinitialisations en tapant un capteur. Le capteur le plus haut sur votre torse est utilisé pour la réinitialisation horizontale, le capteur le plus haut sur votre jambe gauche est utilisé pour la réinitialisation complète, et le capteur le plus haut sur votre jambe droite est utilisé pour la réinitialisation de l'alignement. Les tapes doivent être enchainées en moins de 0,6 seconde pour être pris en compte.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] { $amount } tapotement
    *[other] { $amount } tapotements
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 capteur
    *[other] { $amount } capteurs
    }
settings-general-gesture_control-BUTTON = Bouton
settings-general-gesture_control-TAP = Tapotement
settings-general-gesture_control-BOTH = Les deux
settings-general-gesture_control-column-action = Action
settings-general-gesture_control-column-tracker = Capteur
settings-general-gesture_control-column-method = Méthode
settings-general-gesture_control-column-taps = Tapotements
settings-general-gesture_control-column-delay = Délai
settings-general-gesture_control-yawReset-name = Réinitialisation du lacet
settings-general-gesture_control-fullReset-name = Réinitialisation complète
settings-general-gesture_control-mountingReset-name = Étalonnage de l'orientation

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Capteurs au-dessus du seuil de tapotement
settings-general-gesture_control-numberTrackersOverThreshold-description = Augmentez cette valeur si la détection de tapotement ne fonctionne pas. Ne l'augmentez pas plus que nécessaire afin d'éviter les faux positifs.

## Appearance settings
settings-interface-appearance = Apparence
settings-interface-appearance-text_group = Texte
settings-interface-appearance-language_group = Langue
settings-utils-advanced-developer_group = Développeur
settings-general-interface-dev_mode = Mode développeur
settings-general-interface-dev_mode-description = Ce mode peut être utile pour avoir des données approfondies ou pour interagir avec des capteurs connectés à un niveau plus avancé.
settings-general-interface-theme = Thème
settings-general-interface-theme-description = Les couleurs utilisées dans l'ensemble de l'interface.
settings-general-interface-lang = Langue
settings-general-interface-lang-description = Choisir la langue par défaut.
settings-general-interface-lang-placeholder = Langue

# Keep the font name untranslated
settings-interface-appearance-font = Police de l'interface
settings-interface-appearance-font-description = Cela change la police d'écriture utilisée par l'interface.
settings-interface-appearance-font-placeholder = Police par défaut
settings-interface-appearance-font-os_font = Police du système d'exploitation
settings-interface-appearance-font-dangofbt_font = Police par défaut
settings-interface-appearance-font_size = Agrandissement du texte
settings-interface-appearance-font_size-description = Cela affecte la taille du texte de toute l'interface, sauf de ce menu.

## Notification settings
settings-general-interface-feedback_sound = Son de retour
settings-general-interface-feedback_sound-description = Cette option va jouer un son lorsqu'une réanitilisation est enclenchée.
settings-general-interface-feedback_sound-volume = Volume du son de retour
settings-general-interface-feedback_sound-volume-description = Volume du son de réinitialisation.
settings-general-interface-connected_trackers_warning = Avertissement de capteurs connectés
settings-general-interface-connected_trackers_warning-description = Cette option affichera une fenêtre contextuelle à chaque fois que vous essaierez de quitter { -app-name } en ayant un ou plusieurs capteurs connectés. Il vous rappelle d'éteindre vos capteurs lorsque vous avez terminé pour préserver la durée de vie de la batterie.

## Behavior settings
settings-interface-behavior = Comportement
settings-interface-notifications = Notifications
settings-interface-behavior-desktop_group = Bureau
settings-interface-behavior-input_group = Entrée
settings-interface-behavior-privacy_group = Confidentialité
settings-general-interface-use_tray = Minimiser dans la zone de notifications
settings-general-interface-use_tray-description = Vous permet de fermer la fenêtre sans fermer le serveur { -app-name } afin que vous puissiez continuer à l'utiliser sans l'interface graphique.
settings-general-interface-discord_presence = Partager l'activité sur Discord
settings-general-interface-discord_presence-description = Indique à votre client Discord que vous utilisez { -app-name } avec le nombre de capteurs IMU que vous utilisez.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Utilise { -app-name }
    [one] Utilise 1 capteur
    *[other] Utilise { $amount } capteurs
    }
settings-interface-behavior-error_tracking = Collecte des erreurs via Sentry.io
settings-interface-behavior-error_tracking-label = Envoyer les erreurs aux développeurs
settings-interface-behavior-error_tracking-summary = Partager les rapports d'erreur et les données de diagnostic afin de détecter et corriger les bugs.
settings-interface-behavior-error_tracking-unconfigured = Aucun point de terminaison de signalement d'erreurs n'est configuré. Les rapports d'erreur ne sont envoyés ni à SlimeVR ni à aucun serveur externe.
settings-interface-behavior-error_tracking-no_personal_data = <b>Nous ne collectons aucune donnée personnelle</b> telle que votre adresse IP ou vos identifiants de réseau sans fil. { -app-name } respecte votre vie privée !
settings-interface-behavior-error_tracking-collects = Pour vous offrir la meilleure expérience utilisateur, nous collectons :
settings-interface-behavior-error_tracking-collects-errors = Les rapports d'erreur et les mesures de performance
settings-interface-behavior-error_tracking-collects-system = Les informations sur le système d'exploitation et le matériel des capteurs
settings-interface-behavior-error_tracking-collects-recordings = Des enregistrements de l'interface de { -app-name } (les champs de texte sont masqués)
settings-interface-behavior-error_tracking-collects-usage = Les fonctionnalités que vous utilisez
settings-interface-behavior-error_tracking-collects-proportions = Vos proportions corporelles, pour nous aider à améliorer les proportions automatiques
settings-interface-behavior-error_tracking-footer = Ces données sont associées à un identifiant aléatoire, et non à votre identité, et nous aident à détecter les bugs et problèmes liés à { -app-name }. Elles sont collectées via Sentry.io.
settings-interface-behavior-error_tracking-details = Ce que nous collectons
settings-interface-behavior-bvh_directory = Répertoire pour sauvegarder les enregistrements BVH
settings-interface-behavior-bvh_directory-description = Laissez ce champ vide pour choisir un fichier à chaque fois. Les modifications s’appliqueront dès le prochain enregistrement.
settings-interface-behavior-bvh_directory-label = Répertoire où sauvegarder les enregistrements BVH
settings-interface-behavior-bvh_directory-browse = Choisir un dossier…
settings-interface-behavior-bvh_directory-clear = Effacer
settings-interface-behavior-bvh_directory-placeholder = Demander à chaque fois où enregistrer
settings-interface-behavior-skeleton_mesh = Style d'aperçu du squelette
settings-interface-behavior-skeleton_mesh-description = Afficher l'aperçu du corps avec des formes 3D pleines plutôt qu'avec de simples lignes. Désactivez cette option sur les machines peu puissantes.
settings-interface-behavior-skeleton_mesh-label = Utiliser des formes 3D
settings-interface-behavior-skeleton_mesh-lines = Lignes
settings-interface-behavior-skeleton_mesh-mesh = Formes 3D
settings-interface-behavior-controller_nav = Navigation à la manette
settings-interface-behavior-controller_nav-description = Déplacez le focus dans l'interface à l'aide d'une manette : la croix directionnelle ou le stick gauche naviguent entre les commandes, A active, B revient en arrière, uniquement lorsqu'une manette est connectée. Maintenir Ctrl ou Alt avec les touches fléchées déplace toujours le focus de la même manière.

## Serial settings
settings-serial = Console série

# This cares about multilines
settings-serial-description = Il s'agit d'un flux d'informations en direct pour la communication en série.
    Peut être utile pour savoir si un capteur fonctionne correctement.
settings-serial-connection_lost = Connexion série perdue. Reconnexion...
settings-serial-busy = Le port est utilisé par une mise à jour du firmware, la console reprendra ensuite
settings-serial-opening = Ouverture du port série...
settings-serial-open_failed = Impossible d'ouvrir le port série. Vérifiez qu'aucun autre programme ne l'utilise et que vous avez l'autorisation d'y accéder.
settings-serial-no_port = Aucun périphérique série sélectionné
settings-serial-reboot = Redémarrer
settings-serial-factory_reset = Remise à zéro

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Attention:</b> Cela réinitialisera les paramètres du capteur à zéro.
    Ce qui signifie que les paramètres de Wi-Fi et de calibration <b>seront tous perdus !</b>
settings-serial-factory_reset-warning-ok = Je sais ce que je fais
settings-serial-factory_reset-warning-cancel = Annuler
settings-serial-serial_select = Sélectionnez un port série
settings-serial-get_wifi_scan = Obtenir scan WiFi
settings-serial-enter_pairing = Activer l'appairage
settings-serial-exit_pairing = Quitter l'appairage
settings-serial-calibrate = Étalonner
settings-serial-six_side_calibrate = Étalonnage 6 faces
settings-serial-dfu = Passer en DFU
settings-serial-meow = Miaou !
settings-serial-save_logs = Enregistrer dans un fichier
settings-serial-send_command = Envoyer
settings-serial-send_command-placeholder = Commande...
settings-serial-history = Command history
settings-serial-disconnect = Déconnecter
settings-serial-connect = Connecter
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Avertissement:</b> Exécuter des commandes en série peut entraîner une perte de données ou rendre les capteurs inutilisables.
settings-serial-send_command-warning-ok = Je sais ce que je fais
settings-serial-send_command-warning-cancel = Annuler
settings-serial-search = Rechercher dans la sortie
settings-serial-commands = Commandes
settings-serial-module = Module
settings-serial-module-all = Tous les modules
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
settings-logs = Journaux
settings-logs-description = Suivez les journaux en direct. Lorsque vous demandez de l'aide, exportez-les et joignez le fichier .zip à votre message.
settings-logs-tab-live = En direct
settings-logs-tab-files = Fichiers ({ $count })
settings-logs-copy = Copier les lignes affichées
settings-logs-export_all = Exporter tous les journaux (.zip)
settings-logs-export-title = Exporter les journaux
settings-logs-export-all = Tous les fichiers journaux (.zip)
settings-logs-export-all-description = Tous les fichiers journaux, pour les signalements de bugs
settings-logs-export-source = Fichiers { $source } uniquement (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Exporter 1 fichier sélectionné (.zip)
    *[other] Exporter { $count } fichiers sélectionnés (.zip)
    }
settings-logs-sources = Sources
settings-logs-module = Module
settings-logs-module-all = Tous les modules
settings-logs-source-all = Tout
settings-logs-source-dangofbt_server = Serveur
settings-logs-source-gui = Interface
settings-logs-source-openvr_driver = Pilote OpenVR
settings-logs-source-bindings_provider = Raccourcis SteamVR
settings-logs-level = Niveau
settings-logs-level-debug = Débogage
settings-logs-level-info = Info
settings-logs-level-warn = Avertissement
settings-logs-level-error = Erreur
settings-logs-logger = Journaliseur
settings-logs-logger-all = Tout
settings-logs-search = Rechercher des messages
settings-logs-filters = Filtres
settings-logs-details-show = Afficher les détails
settings-logs-details-hide = Masquer les détails
settings-logs-new_lines =
    { $count ->
    [one] 1 nouvelle ligne
    *[other] { $count } nouvelles lignes
    }
settings-logs-status-live = En direct
settings-logs-status-paused = En pause
settings-logs-status-file = Fichier
settings-logs-lines =
    { $total ->
    [one] 1 ligne
    *[other] { $total } lignes
    }
settings-logs-lines-filtered = { $shown } sur { $total } lignes
settings-logs-pause = Pause
settings-logs-resume = Reprendre
settings-logs-clear = Effacer la vue
settings-logs-open_folder = Ouvrir le dossier des journaux
settings-logs-back = Retour aux fichiers
settings-logs-viewing = Affichage de { $name }
settings-logs-files-empty = Aucun fichier journal pour le moment.
settings-logs-files-current = actuel
settings-logs-files-part = Partie { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 fichier
    *[other] { $count } fichiers
    }
settings-logs-files-view = Afficher
settings-logs-files-save = Enregistrer
settings-logs-order-oldest_first = Plus anciens d'abord
settings-logs-order-newest_first = Plus récents d'abord
settings-logs-jump_latest = Aller aux plus récents

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = Dans le menu d'action de VRChat, activez OSC > Enabled. Vous pouvez recevoir les informations de l'avatar même si SteamVR assure le suivi.
settings-osc-vrchat-output_group = Sortie
settings-osc-vrchat-network_group = Réseau
settings-osc-vrchat-enable = Trackers OSC
settings-osc-vrchat-enable-description = Envoie la position et l'orientation des trackers à VRChat via OSC. Activez cette option si vous utilisez VRChat en mode autonome.
settings-osc-vrchat-avatar = Recevoir les informations de l'avatar
settings-osc-vrchat-avatar-description = La hauteur du casque et la distance entre les poignets proviennent des données de suivi, pas du squelette de l'avatar.
settings-osc-vrchat-avatar-id = Identifiant de l'avatar
settings-osc-vrchat-eye-height = Hauteur des yeux de l'avatar (après mise à l'échelle)
settings-osc-vrchat-headset-height = Hauteur du casque (espace de suivi)
settings-osc-vrchat-wrist-distance = Distance entre les poignets
settings-osc-vrchat-wrist-hint = Dans la rubrique Tracking & IK des paramètres de VRChat, autorisez le partage des données de suivi de la tête et des poignets via OSC.
settings-osc-vrchat-waiting = En attente de données
settings-driver-tracker-output = Envoyer les données des trackers à SteamVR
settings-driver-tracker-output-description = Si vous désactivez cette option, vous continuerez à recevoir les données du casque et des contrôleurs.
settings-routing-dual-title = Deux sorties pour les trackers
settings-routing-dual-auto = Le routage automatique donne la priorité à SteamVR. En mode manuel, si vous envoyez les données d'une même partie du corps via les deux connexions, certains trackers risquent d'apparaître en double dans VRChat.
settings-routing-dual-overlap = Les deux sorties sont configurées pour envoyer les données des mêmes parties du corps. VRChat risque d'afficher deux jeux de trackers.
settings-routing-only-driver = Utiliser uniquement SteamVR
settings-routing-only-osc = Utiliser uniquement OSC
settings-routing-keep-both = Conserver les deux sorties
settings-osc-vrchat-network = Ports réseau
settings-osc-vrchat-network-port_in =
    .label = Port d'entrée
    .placeholder = Port d'entrée (par défaut : 9001)
settings-osc-vrchat-network-port_out =
    .label = Port de sortie
    .placeholder = Port de sortie (par défaut : 9000)
settings-osc-vrchat-network-address = Adresse réseau
settings-osc-vrchat-network-address-description-v1 = Choisissez l'adresse à laquelle envoyer des données. Peut être laissé intact pour VRChat.
settings-osc-vrchat-network-address-placeholder = Adresse IP VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = État
settings-osc-vrchat-status-input = Entrée
settings-osc-vrchat-status-tracking = Rotation
settings-osc-vrchat-status-output = Sortie
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = N'écoute pas
settings-osc-vrchat-status-input-listening = À l'écoute sur le port {$port}
settings-osc-vrchat-status-input-last-data = Dernières données de VRChat : {$elapsed}.
settings-osc-vrchat-status-input-no-data = Aucune donnée reçue de VRChat pour le moment.
settings-osc-vrchat-status-tracking-received = Dernière posture reçue : {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat est connecté, mais n'envoie pas les données de suivi de la tête et des poignets. Activez l'option de données de suivi OSC dans les paramètres de VRChat. <OscTrackingLink>Voir comment l'activer.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = En attente de la connexion de VRChat.
settings-osc-vrchat-status-output-idle = Aucune cible
settings-osc-vrchat-status-output-waiting = Cible {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Envoi vers {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Cible {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Dernière trame envoyée : {$elapsed}
settings-osc-vrchat-status-output-no-frame = Aucune trame envoyée pour le moment.
settings-osc-vrchat-status-source-manual = manuel
settings-osc-vrchat-status-source-auto = détecté automatiquement
settings-osc-vrchat-status-oscquery-disabled = OSCQuery désactivé
settings-osc-vrchat-status-oscquery-advertising = Annonce sur le port {$port}
settings-osc-vrchat-status-oscquery-searching = Aucun client VRChat trouvé pour le moment.
settings-osc-vrchat-status-oscquery-manual = Les paramètres réseau manuels sont utilisés.
settings-osc-vrchat-status-oscquery-discovered-title = Clients VRChat découverts :
settings-osc-vrchat-status-oscquery-switch = Basculer
settings-osc-vrchat-status-oscquery-active = Actif
settings-osc-vrchat-status-network-mode = Mode réseau
settings-osc-vrchat-status-network-mode-auto = Automatique
settings-osc-vrchat-status-network-mode-manual = Manuel
settings-osc-vrchat-status-network-mode-manual_only = Utilisé uniquement lorsque le mode réseau est manuel.
settings-osc-vrchat-status-network-mode-description = Le mode automatique détecte VRChat via OSCQuery. Le mode manuel utilise l'adresse et les ports configurés.
settings-osc-vrchat-status-network-manual-description = Configurez manuellement le port d'entrée local et la cible OSC VRChat.
settings-osc-vrchat-status-badge-idle = Inactif
settings-osc-vrchat-status-badge-listening = À l'écoute
settings-osc-vrchat-status-badge-ready = Prêt
settings-osc-vrchat-status-badge-found = Trouvé
settings-osc-vrchat-status-badge-searching = Recherche
settings-osc-vrchat-status-badge-disabled = Désactivé
settings-osc-vrchat-status-badge-error = Erreur
settings-osc-vrchat-status-badge-received = Reçu
settings-osc-vrchat-status-badge-not-sent = Non envoyé
settings-osc-vrchat-status-badge-unknown = Inconnu

## VMC OSC settings
settings-osc-vmc = Capture de mouvement virtuelle (VMC)
settings-osc-vmc-description = Modifier les paramètres spécifique au protocole VMC (Virtual Motion Capture) pour envoyer les données de capture de { -app-name } et recevoir les données de capture d'autres applications.
settings-mocap-position_group = Position en mocap
settings-mocap-bvh_group = Enregistrement BVH
settings-osc-vmc-output_group = Diffusion VMC
settings-osc-vmc-network_group = Réseau
settings-osc-vmc-enable = Activer VMC
settings-osc-vmc-enable-description = Activer/désactiver l'envoi et la réception de données.
settings-osc-vmc-network = Ports réseau
settings-osc-vmc-network-description = Définissez les ports pour écouter et envoyer des données par VMC.
settings-osc-vmc-network-port_in =
    .label = Port d'entrée
    .placeholder = Port d'entrée (par défaut : 39540)
settings-osc-vmc-network-port_out =
    .label = Port de sortie
    .placeholder = Port de sortie (par défaut : 39539)
settings-osc-vmc-network-address = Adresse réseau
settings-osc-vmc-network-address-description = Choisissez l'adresse vers laquelle envoyer des données VMC.
settings-osc-vmc-network-address-placeholder = Adresse IPv4
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = Modèle VRM
settings-osc-vmc-vrm-description = Chargez un modèle VRM ou GLB pour utiliser les proportions de son squelette avec VMC.
settings-osc-vmc-vrm-untitled_model = Modèle sans nom
settings-osc-vmc-vrm-file_select = Glissez et déposez un modèle à utiliser, ou <u>parcourir</u>.
settings-osc-vmc-anchor_hip = Ancrage aux hanches
settings-osc-vmc-anchor_hip-description = Fixe le bassin pour les diffusions en position assise. Désactivez cette option pour que le bassin suive vos mouvements.
settings-osc-vmc-mirror_tracking = Inverser les mouvements
settings-osc-vmc-mirror_tracking-description = Inverse les mouvements horizontalement
settings-osc-vmc-status-input = Entrée
settings-osc-vmc-status-output = Sortie
settings-osc-vmc-status-vrm = Modèle VRM
settings-osc-vmc-status-input-idle = N'écoute pas
settings-osc-vmc-status-input-listening = À l'écoute sur le port {$port}
settings-osc-vmc-status-input-last-data = Dernières données reçues : {$elapsed}.
settings-osc-vmc-status-input-no-data = Aucune donnée reçue pour le moment.
settings-osc-vmc-status-output-idle = Aucune cible
settings-osc-vmc-status-output-waiting = Cible {$address}:{$port}, aucune trame envoyée pour le moment
settings-osc-vmc-status-output-sending = Envoi vers {$address}:{$port}
settings-osc-vmc-status-output-target = Cible {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Dernière trame envoyée : {$elapsed}.
settings-osc-vmc-status-output-no-frame = Aucune trame envoyée pour le moment.
settings-osc-vmc-status-vrm-none = Aucun modèle chargé, utilisation des décalages d'os estimés.
settings-osc-vmc-status-vrm-loaded = Modèle chargé, utilisation de ses décalages d'os.
settings-osc-vmc-status-title = État
settings-osc-vmc-status-badge-idle = Inactif
settings-osc-vmc-status-badge-listening = À l'écoute
settings-osc-vmc-status-badge-ready = Prêt
settings-osc-vmc-status-badge-disabled = Désactivé
settings-osc-vmc-status-badge-error = Erreur

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Les ports d'entrée et de sortie ne peuvent pas être identiques !
settings-osc-common-network-port_banned_error = Le port { $port } ne peut pas être utilisé !

## Advanced settings
settings-utils-advanced = Avancé
settings-utils-advanced-danger_zone = Zone de danger
settings-utils-advanced-danger_zone-description = Ces actions suppriment vos paramètres et sont irréversibles.
settings-utils-advanced-reset-gui = Réinitialiser les paramètres de l'interface graphique
settings-utils-advanced-reset-gui-description = Restaurez les paramètres par défaut de l'interface.
settings-utils-advanced-reset-gui-label = Réinitialiser l'interface graphique
settings-utils-advanced-reset-server = Réinitialiser les paramètres de la capture
settings-utils-advanced-reset-server-description = Revenir aux profils par défaut et restaurer leurs paramètres de suivi par défaut.
settings-utils-advanced-reset-server-label = Réinitialiser la capture
settings-utils-advanced-reset-all = Réinitialiser tous les paramètres
settings-utils-advanced-reset-all-description = Restaurer les paramètres par défaut de l'interface et revenir aux profils par défaut avec leurs paramètres de suivi par défaut.
settings-utils-advanced-reset-all-label = Tout réinitialiser
settings-utils-advanced-reset_warning = <b>Attention :</b> Cela réinitialisera { $type ->
    [gui] vos paramètres d'interface
    [server] vos paramètres de suivi
    *[all] tous vos paramètres
    } aux valeurs par défaut.{ $type ->
    [gui] { "" }
    *[other] { " " }Vous reviendrez aux paramètres et profils utilisateur par défaut.
    }
    Voulez-vous vraiment continuer ?
settings-utils-advanced-reset_warning-reset = Réinitialiser les paramètres
settings-utils-advanced-reset_warning-cancel = Annuler
settings-utils-advanced-folders_group = Dossiers
settings-utils-advanced-open_data-v1 = Dossier de configuration
settings-utils-advanced-open_data-description-v1 = Ouvre le dossier de configuration de { -app-name }, contenant les fichiers de configuration, dans l'explorateur de fichier
settings-utils-advanced-open_data-label = Ouvrir le dossier
settings-utils-advanced-open_logs = Dossier des logs
settings-utils-advanced-open_logs-description = Ouvre le dossier des logs de { -app-name }, contenant ses logs, dans l'explorateur de fichier
settings-utils-advanced-open_logs-label = Ouvrir le dossier

## Home Screen
settings-home-list-layout = Disposition de la liste des capteurs
settings-home-list-layout-desc = Sélectionnez l'une des dispositions possibles de l'écran d'accueil
settings-home-list-layout-grid = Grille
settings-home-list-layout-table = Tableau
settings-home-table_columns = Colonnes du tableau
settings-home-table_columns-desc = Choisissez les colonnes affichées dans le tableau des capteurs
settings-home-table_columns-move_up = Déplacer { $column } vers la gauche
settings-home-table_columns-move_down = Déplacer { $column } vers la droite
settings-home-display_group = Affichage
settings-home-tracker_display = Informations des capteurs
settings-home-tracker_display-desc = Choisissez les détails supplémentaires affichés sur les capteurs
settings-home-tracker_display-battery_runtime_estimate = Autonomie estimée de la batterie
settings-home-tracker_display-battery_voltage = Tension de la batterie
settings-home-tracker_display-numeric_signal = Intensité numérique du signal
settings-home-tracker_display-status_details = Détails de l’état du capteur
settings-home-sidebar = Afficher le panneau droit
settings-home-sidebar-desc = Afficher le panneau de la checklist de suivi et de l’aperçu du squelette 3D sur l’écran d’accueil de bureau.
settings-home-sidebar_layout = Disposition du panneau droit
settings-home-sidebar_layout-desc = Choisissez si la liste de vérification et l'aperçu 3D partagent le panneau à parts égales ou occupent chacun tout l'espace tour à tour.
settings-home-sidebar_layout-split = Partagé (50/50)
settings-home-sidebar_layout-full = Panneau complet (élément actif)
settings-home-preview_height = Afficher la taille dans l'aperçu 3D
settings-home-preview_height-desc = Affiche le badge de taille estimée ou mesurée en haut à gauche de l'aperçu du squelette 3D.

## Tracking Checklist
settings-tracking_checklist-active_steps = Étapes actives
settings-tracking_checklist-active_steps-desc = Choisissez les étapes affichées dans la liste de vérification du suivi. Désactiver une étape la masque jusqu'à ce que vous la réactiviez, contrairement à Ignorer qui ne s'applique qu'à la session en cours.

## Setup/onboarding menu
onboarding-skip = Passer
onboarding-continue = Continuer
onboarding-previous_step = Étape précédente
onboarding-setup_warning = <b>Avertissement:</b> La configuration est requise pour assurer une bonne capture des mouvements,
    elle est nécessaire si vous utilisez { -app-name } pour la première fois.
onboarding-setup_warning-skip = Passer la configuration
onboarding-setup_warning-cancel = Continuer la configuration

## Quiz
onboarding-quiz_continue = Continuer
onboarding-quiz_back = En arrière
onboarding-quiz-slimeset-title = Quel type de capteurs connectez-vous ?
onboarding-quiz-slimeset-official-sets = Capteurs SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = Capteurs tiers ou DIY
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 et V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Capteur Wi-Fi
onboarding-quiz-slimeset-answer-dongle = Capteur avec dongle
onboarding-quiz-usage-title = Pour quel usage utilisez-vous vos capteurs ?
onboarding-quiz-usage-description = Si vous prévoyez d'utiliser { -app-name } pour plusieurs usages, vous pourrez modifier les paramètres concernés plus tard.
onboarding-quiz-usage-answer-VRC = Jeux VR (ex. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Capture de mouvement et VTubing
onboarding-quiz-runtime-title = Lancez-vous vos jeux via SteamVR ou directement sur le casque (autonome) ?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Autonome
onboarding-quiz-mocap_preferences-title = Préférences de capture de mouvement
onboarding-quiz-mocap_preferences-desc = Précisez comment vous prévoyez d'utiliser { -app-name } pour la capture de mouvement ou le VTubing
onboarding-quiz-mocap_preferences-playspace-title = Quel est votre espace de jeu ?
onboarding-quiz-mocap_preferences-playspace-desc = En position debout, { -app-name } tentera de suivre vos déplacements à pied au lieu de vous ancrer à un endroit fixe.
onboarding-quiz-mocap_preferences-playspace-sitting = Assis
onboarding-quiz-mocap_preferences-playspace-standing = Debout
onboarding-quiz-mocap_preferences-vrm_model-title = Avez-vous un modèle VRM ? (Facultatif)
onboarding-quiz-mocap_preferences-vrm_model-desc = Charger un modèle VRM améliorera la qualité du suivi et la compatibilité avec les applications utilisant VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Portez-vous un capteur ou un casque VR sur la tête ?
onboarding-quiz-mocap_preferences-head_tracker-yes = Oui
onboarding-quiz-mocap_preferences-head_tracker-no = Non
onboarding-quiz-mocap_preferences-head_tracker_location-title = Où est placé votre capteur de tête ?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Front
onboarding-quiz-mocap_preferences-head_tracker_location-face = Visage

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Retour
onboarding-wifi_creds-v2 = Capteurs utilisant le Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = La plupart des capteurs (tels que les capteurs SlimeVR 1.0, 1.1 et 1.2) utilisent le Wi-Fi pour se connecter au serveur.
    Utilisez les identifiants du réseau Wi-Fi auquel votre appareil est actuellement connecté.
onboarding-wifi_creds-continue = Continuer avec le Wi-Fi
onboarding-wifi_creds-submit = Valider
onboarding-wifi_creds-retry = Réessayer
onboarding-wifi_creds-ssid-label = Nom du Wi-Fi
onboarding-wifi_creds-ssid =
    .placeholder = Nom
onboarding-wifi_creds-ssid-required = Le nom du Wi-Fi est requis
onboarding-wifi_creds-ssid-scan =
    .placeholder = Sélectionner un réseau Wi-Fi
onboarding-wifi_creds-network_band_tip = Les capteurs ne peuvent utiliser que les réseaux Wi-Fi 2,4 GHz. Si votre réseau n'apparaît pas dans la liste, assurez-vous que la bande 2,4 GHz est activée sur votre routeur.
onboarding-wifi_creds-scan_idle = Branchez un capteur en USB pour rechercher les réseaux Wi-Fi à proximité.
onboarding-wifi_creds-scanning = Recherche de réseaux Wi-Fi...
onboarding-wifi_creds-scan_unsupported = La recherche Wi-Fi n'est pas encore prise en charge par le firmware de ce capteur. Saisissez le nom de votre réseau manuellement.
onboarding-wifi_creds-scan_failed = Échec de la recherche Wi-Fi sur le capteur.
onboarding-wifi_creds-scan_error_no_device = Impossible de trouver un capteur connecté en USB pour rechercher les réseaux Wi-Fi.
onboarding-wifi_creds-scan_error_no_logs = Impossible de lire les journaux série du capteur pendant la recherche Wi-Fi.
onboarding-wifi_creds-rescan = Rechercher à nouveau
onboarding-wifi_creds-enter_manually = Vous ne voyez pas votre réseau ? Saisissez-le manuellement
onboarding-wifi_creds-use_scanned = Choisir plutôt parmi les réseaux détectés
onboarding-wifi_creds-password =
    .label = Mot de passe du Wi-Fi
    .placeholder = Saisissez votre mot de passe Wi-Fi
onboarding-wifi_creds-dongle-title = Capteurs utilisant un dongle
onboarding-wifi_creds-dongle-description = Si vos capteurs ont été livrés avec un dongle, branchez-le à votre appareil et vous devriez être prêt !
onboarding-wifi_creds-dongle-wip = Cette section est en cours de développement. Une page dédiée à la gestion des capteurs connectés via un dongle sera bientôt créée.
onboarding-wifi_creds-dongle-continue = Continuer avec un dongle
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Règles d'accès matériel udev introuvables
install-info_udev-rules_warning = Les règles d'accès via udev sont requises pour l'accès à la console série et la connexion du dongle. Collez la commande suivante dans votre terminal pour ajouter les règles udev.
install-info_udev-rules_modal_button = Fermer
install-info_udev-rules_modal-dont-show-again_checkbox = Ne plus afficher

## Setup start
onboarding-home = Bienvenue sur { -app-name }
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
onboarding-home-start = Commencer

## Tracker connection setup
onboarding-connect_tracker-title = Connecter les capteurs
onboarding-connect_tracker-description = Saisissez votre réseau Wi-Fi ci-dessous et validez une fois. Chaque capteur que vous connecterez en USB, maintenant ou plus tard, utilisera automatiquement ces identifiants.
onboarding-connect_tracker-learn_more = En savoir plus
onboarding-connect_tracker-issue-serial = J'ai des problèmes de connexion !
onboarding-connect_tracker-usb = Capteur USB
onboarding-connect_tracker-tracker_mac_name = Capteur Wi-Fi ({ $suffix })
onboarding-connect_tracker-tracker_port_name = Capteur USB ({ $port })
onboarding-connect_tracker-network_profile-ignore = J'ai configuré mon pare-feu et je sais ce que je fais
onboarding-connect_tracker-waiting_first_title = En attente de votre premier capteur
onboarding-connect_tracker-waiting_first_desc = Branchez-en un en USB pour commencer.
onboarding-connect_tracker-scan_results_title = Sélectionnez un réseau et saisissez le mot de passe
onboarding-connect_tracker-scan_results_desc = Saisissez vos identifiants Wi-Fi à gauche pour connecter vos capteurs.
onboarding-connect_tracker-all_caught_up = Tout est configuré. Branchez-en d'autres à tout moment
onboarding-connect_tracker-shake_tip = Vous ne savez pas quel capteur est lequel ? Secouez un capteur pour le voir s'illuminer dans la liste.
onboarding-connect_tracker-close = Fermer
onboarding-connect_tracker-connection_status-serial_init = Connexion au périphérique en série
onboarding-connect_tracker-connection_status-obtaining_mac_address = Obtention de l'adresse MAC du capteur
onboarding-connect_tracker-connection_status-provisioning = Envoi des identifiants Wi-Fi
onboarding-connect_tracker-connection_status-connecting = Envoi d'identifiants Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = Recherche du serveur
onboarding-connect_tracker-connection_status-connection_error = Impossible de se connecter au réseau
onboarding-connect_tracker-connection_status-could_not_find_server = Impossible de trouver le serveur
onboarding-connect_tracker-connection_status-done = Connecté au serveur
onboarding-connect_tracker-connection_status-no_serial_log = Erreur lors de l'obtention des journaux du capteur
onboarding-connect_tracker-connection_status-no_serial_device_found = Aucun capteur trouvé par USB
onboarding-connect_tracker-connection_error-desc = Assurez-vous que le SSID et le mot de passe Wi-Fi sont saisis correctement et que votre réseau 2,4 GHz est actif.
onboarding-connect_tracker-could_not_find_server-desc = Le capteur s'est connecté au Wi-Fi, mais n'a pas pu trouver le serveur { -app-name } sur votre réseau local. Vérifiez les paramètres de votre pare-feu.
onboarding-connect_serial-error-modal-no_serial_log = Le capteur est-il allumé ?
onboarding-connect_serial-error-modal-no_serial_log-desc = Assurez-vous que le capteur est allumé et connecté à votre ordinateur

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] No trackers connected
    [one] 1 tracker connected
    *[other] { $amount } trackers connected
    }
onboarding-connect_tracker-setting_up = Configuration ({ $amount })
onboarding-connect_tracker-next = J'ai connecté tous mes capteurs

## Tracker assignment setup
onboarding-assign_trackers-title = Attribuer des capteurs
onboarding-assign_trackers-description = Choisissons quel capteur va à quel endroit. Cliquez sur un emplacement où vous souhaitez placer un capteur.
onboarding-assign_trackers-drag_description = Cliquez sur une partie du corps pour y affecter un capteur. Faites-le glisser sur une place libre pour le déplacer ou sur un autre capteur pour les permuter.
onboarding-assign_trackers-reset_assignments = Réinitialiser toutes les attributions

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } sur 1 capteur attribué
    *[other] { $assigned } sur { $trackers } capteurs attribués
    }
onboarding-assign_trackers-all_assigned-title = Tous les capteurs sont attribués !
onboarding-assign_trackers-all_assigned-description = Vous êtes prêt à passer à l'étape suivante
onboarding-assign_trackers-no_trackers-title = Aucun capteur connecté
onboarding-assign_trackers-no_trackers-description = Connectez un capteur pour commencer à l'attribuer à une partie du corps
onboarding-assign_trackers-no_trackers-connect = Connecter des capteurs
onboarding-assign_trackers-show_all = Afficher toutes les parties du corps
onboarding-assign_trackers-show_all-short = Tout afficher
onboarding-assign_trackers-tap_modal-title = Tapoter pour attribuer
onboarding-assign_trackers-tap_modal-description = Tapotez deux fois le capteur que vous souhaitez attribuer, ou appuyez une fois sur son bouton. Vous pouvez aussi faire glisser un capteur depuis la liste.
onboarding-assign_trackers-tap_modal-cancel = Annuler
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] 1 capteur restant à attribuer
    *[other] { $remaining } capteurs restants à attribuer
    }
onboarding-assign_trackers-mobile-idle_hint = Appuyez sur une zone du corps, ou ouvrez la liste ci-dessous
onboarding-assign_trackers-mobile-idle_hint-open = Choisissez un capteur, puis appuyez sur son emplacement sur le corps
onboarding-assign_trackers-mobile-choose_tracker = Choisir un capteur pour { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Ou tapotez-le deux fois sur votre corps
onboarding-assign_trackers-mobile-choose_tracker-current = Actuellement { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Choisir un emplacement pour { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Appuyez sur un emplacement sur le corps ci-dessus
onboarding-assign_trackers-mobile-unassign = Désattribuer { $part }
onboarding-assign_trackers-role-controller = Manette
onboarding-assign_trackers-role-fallback = Repli
onboarding-assign_trackers-tab-body = Corps
onboarding-assign_trackers-tab-fingers = Doigts
onboarding-assign_trackers-tab-toes = Orteils
onboarding-assign_trackers-side-right = Droite
onboarding-assign_trackers-side-left = Gauche

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Côté du corps

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Vue miroir
onboarding-assign_trackers-finger-thumb = Pouce
onboarding-assign_trackers-finger-index = Index
onboarding-assign_trackers-finger-middle = Majeur
onboarding-assign_trackers-finger-ring = Annulaire
onboarding-assign_trackers-finger-little = Auriculaire
onboarding-assign_trackers-toes-middle = Orteils du milieu
onboarding-assign_trackers-toe-big = Gros orteil
onboarding-assign_trackers-toe-index = Deuxième orteil
onboarding-assign_trackers-toe-middle = Orteil du milieu
onboarding-assign_trackers-toe-ring = Quatrième orteil
onboarding-assign_trackers-toe-little = Petit orteil
onboarding-assign_trackers-joint-distal = Distal
onboarding-assign_trackers-joint-intermediate = Médial
onboarding-assign_trackers-joint-proximal = Proximal
onboarding-assign_trackers-joint-metacarpal = Métacarpien

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part } est attribué, mais vous devez également attribuer { $missing } !

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } nécessite encore un capteur
    *[other] { $parts } nécessitent encore des capteurs
    }

## Tracker mounting method choose
onboarding-choose_mounting = Quelle méthode de calibration de l'alignement utiliser ?

# Multiline text
onboarding-choose_mounting-description = La calibration de l'alignement ajuste pour l'orientation des capteurs sur votre corps.

## Mounting method
mounting_method_modal-title = Comment souhaitez-vous étalonner vos capteurs ?
mounting_method_modal-description = L'orientation de montage corrige le positionnement des capteurs sur votre corps. Vous pourrez modifier cela plus tard dans les paramètres.

# Italicized text
mounting_method-preparation = Avant de calibrer par un pas ou une pose, tenez-vous debout, le dos droit, et effectuez une réinitialisation complète.
mounting_method-recommended = Recommandé
mounting_method-select = Sélectionner
mounting_method-step = Montage par pas
mounting_method-step-description = Commencez par un pas en avant. Le mode guidé peut vous demander d’autres mouvements.
mounting_method-step-needs_positional_head = Nécessite un casque ou un capteur avec suivi positionnel.
mounting_method-pose = Montage par posture
mounting_method-pose-description = Maintenez une posture de ski pour étalonner vos capteurs.
mounting_method-manual = Montage manuel
mounting_method-manual-description = Choisissez manuellement l'orientation de montage pour chaque capteur.

## Tracker step mounting setup
onboarding-step_mounting-title = Étalonnage du montage par pas
onboarding-step_mounting-description = Pour que vos capteurs fonctionnent, nous devons leur attribuer une orientation de montage afin de les aligner avec leur position physique sur vous.
onboarding-step_mounting-step-title = Étalonnage du montage par pas
onboarding-step_mounting-step-0 = 1. Appuyez sur le bouton « Étalonnage du montage ».
onboarding-step_mounting-step-1 = 2. Faites un pas droit devant vous du pied gauche, puis ramenez le pied droit à la même hauteur. Tenez-vous droit, les pieds écartés de la largeur du bassin et les bras le long du corps. Restez immobile.

## Step mounting calibration
step_mounting-title = Étalonnage du montage par pas

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Faites un pas droit devant vous du pied gauche, puis ramenez le pied droit à la même hauteur. Tenez-vous droit, les pieds écartés de la largeur du bassin et les bras le long du corps. Restez immobile.
step_mounting-instructions-RECORDING = Restez immobile une fois arrêté, l'enregistrement est toujours en cours.
step_mounting-instructions-NEED_MORE_MOVEMENT = Reproduisez le mouvement suivant, puis redressez-vous, les bras le long du corps. Restez immobile.
step_mounting-instructions-PROCESSING = Patientez, calcul de votre décalage de montage...
step_mounting-status-WAITING_FOR_MOVEMENT = En attente de mouvement...
step_mounting-status-RECORDING = Enregistrement de votre pas...
step_mounting-status-NEED_MORE_MOVEMENT = Faites un autre pas ou reculez...
step_mounting-status-PROCESSING = Traitement en cours...
step_mounting-status-DONE = Terminé !
step_mounting-status-ERROR_NO_DATA = Aucun mouvement détecté. Réessayez.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Les mouvements n’ont pas donné de direction cohérente. Reproduisez le mouvement indiqué sans pivoter, redressez-vous et réessayez.
step_mounting-status-ERROR_TIMEOUT = Délai d'attente de mouvement dépassé. Réessayez.
step_mounting-cancel = Annuler
step_mounting-close = Fermer
step_mounting-recording = Les 8 derniers enregistrements des capteurs restent sur cet appareil. Cherchez les fichiers step-*.tsv dans le dossier des journaux.
step_mounting-open-error = Impossible d’ouvrir le dossier des journaux.
step_mounting-next = Étape suivante
step_mounting-retry = Réessayer
step_mounting-intro = Faites un pas en avant pour étalonner l’orientation des capteurs. Si d’autres mesures sont nécessaires, reproduisez les mouvements indiqués un par un.
step_mounting-quick-intro = Regardez droit devant vous et restez immobile jusqu’au signal de départ (sonore si le son est activé). Faites un pas droit devant vous du pied gauche, puis ramenez le pied droit à la même hauteur. Tenez-vous droit, les pieds écartés de la largeur du bassin et les bras le long du corps. Restez immobile. Aucun autre mouvement n’est nécessaire.
step_mounting-quick-partial = Seuls les capteurs sans données exploitables ont gardé leur réglage. Essayez « Guidé » dans les paramètres.
step_mounting-space = Dégagez assez d’espace pour faire un pas à votre aise et lever les bras. Restez dans la zone de suivi du casque.
step_mounting-stance = Tenez-vous droit, les pieds parallèles et écartés de la largeur du bassin. Laissez les bras détendus le long du corps et regardez droit devant vous. Restez immobile jusqu’au signal.
step_mounting-ready = Tout est prêt. Gardez cette posture en appuyant sur « Démarrer ».
step_mounting-checking = Vérification des capteurs et du casque en cours…
step_mounting-keep-facing = Gardez la même orientation. Ne tournez pas la tête pour regarder l’écran pendant le mouvement.
step_mounting-prepare-next = Mouvement suivant
step_mounting-prepare-repeat = Le dernier mouvement n’était pas assez net. Préparez-vous à le répéter.
step_mounting-countdown = Restez immobile. Début dans { $seconds } s
step_mounting-start-now = Commencez maintenant
step_mounting-repeat-now = Répétez ce mouvement maintenant
step_mounting-motion-Stand-title = Tenez-vous droit et restez immobile
step_mounting-motion-Stand-description = Gardez les pieds à plat, parallèles et écartés de la largeur du bassin. Gardez les bras le long du corps et regardez droit devant vous. Attendez la prochaine consigne avant de bouger.
step_mounting-motion-Step-title = Faites un pas à votre aise
step_mounting-motion-Step-description = Faites un pas droit devant vous du pied gauche, puis ramenez le pied droit à la même hauteur. Tenez-vous droit, les pieds écartés de la largeur du bassin et les bras le long du corps. Restez immobile.
step_mounting-side-warning = Le côté droit a bougé en premier. Si vous avez avancé le pied gauche en premier, vérifiez ces affectations.
step_mounting-side-arm = Inverser les côtés si cela se reproduit au prochain pas
step_mounting-side-disarm = Annuler l’inversion automatique
step_mounting-side-swapped = La gauche et la droite ont été inversées. Effectuez une réinitialisation complète, puis relancez l’étalonnage.
step_mounting-side-undo = Annuler l’inversion
step_mounting-motion-Step-again = Le pas était trop court pour être mesuré. Si vous pouvez le faire sans risque, faites un autre pas à votre aise, en avant ou en arrière, sans vous retourner. Alignez les pieds et restez immobile.
step_mounting-motion-Bend-title = Fléchissez légèrement les genoux
step_mounting-motion-Bend-description = Restez immobile, les bras le long du corps. Fléchissez légèrement les genoux en les avançant au-dessus des orteils, sans décoller les talons. Redressez-vous et marquez une nouvelle pause.
step_mounting-shin-weak = Orientation des tibias incertaine
step_mounting-shin-next-run = Au prochain étalonnage, regardez droit devant vous. Marquez une pause en position droite avant et après la flexion. Avancez les genoux au-dessus des orteils sans décoller les talons.
step_mounting-motion-Heels-title = Levez puis reposez les talons
step_mounting-motion-Heels-description = Gardez les orteils au sol. Levez lentement les deux talons une seule fois, marquez une pause, puis reposez-les ensemble. Restez immobile une seconde et attendez la prochaine consigne.
step_mounting-motion-Arms-title = Levez les deux bras tendus devant vous
step_mounting-arm-stance = Pendant la réinitialisation et le pas, gardez les bras le long du corps et les poignets droits. Ne balancez pas les bras.
step_mounting-motion-Arms-description = Gardez les poignets droits. Levez les deux bras tendus devant vous jusqu’à hauteur des épaules, sans les écarter sur les côtés. Ramenez les bras le long du corps et restez immobile.
step_mounting-motion-Lean-title = Penchez le buste en avant
step_mounting-motion-Lean-description = Gardez les pieds à plat et penchez le buste en avant à partir des hanches, sans pivoter. Redressez-vous complètement, les bras le long du corps, et restez immobile.
step_mounting-replay = Revoir le mouvement
step_mounting-body-progress = Parties du corps prêtes : { $ready } sur { $total }
step_mounting-body-results = Résultats par partie du corps
step_mounting-issue-Pending = En attente du mouvement indiqué
step_mounting-issue-Missing = Aucune mesure récente. Reconnectez ce capteur.
step_mounting-issue-Gap = Trop peu de mesures consécutives
step_mounting-issue-Moving = Redressez-vous et restez immobile
step_mounting-issue-Weak = Direction incertaine
step_mounting-issue-Inconsistent = Directions incohérentes
step_mounting-issue-Ready = Prêt, conservé pour cet étalonnage
step_mounting-issue-Applied = Appliqué
step_mounting-issue-AppliedEstimate = Appliqué (estimation)
step_mounting-issue-Unavailable = Non appliqué. Le capteur ou son affectation a changé.
step_mounting-unapplied-Pending = Inchangé. Mouvement non terminé.
step_mounting-unapplied-Missing = Inchangé. Aucune mesure récente du capteur.
step_mounting-unapplied-Gap = Inchangé. Trop peu de mesures consécutives.
step_mounting-unapplied-Moving = Inchangé. La posture finale n’était pas droite et stable.
step_mounting-unapplied-Weak = Inchangé. La direction était incertaine.
step_mounting-unapplied-Inconsistent = Inchangé. Les directions mesurées ne concordaient pas.
step_mounting-unapplied-Ready = Estimation prête, mais non appliquée.
step_mounting-unapplied-Unavailable = Inchangé. Le capteur ou son affectation a changé.
step_mounting-result-applied = Parties du corps avec le nouvel alignement : { $applied } sur { $total }.
step_mounting-result-partial = Parties du corps avec le nouvel alignement : { $applied } sur { $total }. Les autres gardent leur réglage.
step_mounting-result-none = Aucun changement d’alignement appliqué. Vérifiez les parties du corps concernées et recommencez.
step_mounting-verify-title = Vérifiez le résultat
step_mounting-verify-description = Levez le genou gauche, puis le droit. Vérifiez que les deux genoux pointent vers l’avant. Soulevez les orteils d’un pied, puis de l’autre. Si le côté opposé bouge sur le modèle, vérifiez les affectations avant de relancer l’étalonnage.
step_mounting-verify-arms = Levez le bras gauche, puis le droit. Vérifiez que le bras et la main du même côté bougent sur le modèle. Si le côté opposé bouge, vérifiez les affectations des bras et des mains.
step_mounting-start-new = Relancer l’étalonnage
step_mounting-error-start = Impossible de lancer l’étalonnage du montage.
step_mounting-error-cancel = Impossible d’annuler l’étalonnage du montage.
step_mounting-error-reset = Impossible d’effectuer une réinitialisation complète.
step_mounting-error-directions = Les mouvements n’ont pas donné de direction cohérente. Reproduisez le mouvement indiqué sans pivoter, redressez-vous et réessayez.
step_mounting-status-ERROR_HEAD_TRACKING = Le suivi du casque a changé ou s’est interrompu. Restez dans la zone de suivi et attendez que le suivi se stabilise avant de recommencer. L’alignement n’a pas changé.
overlay-repeat-motion = Refaire le mouvement
overlay-retry-unapplied = Reprendre les mesures manquantes
overlay-details = Détails
overlay-next = Suivant
overlay-previous = Précédent
overlay-saving = Enregistrement de l’étalonnage…
overlay-save-failed = Impossible d’enregistrer l’étalonnage.
overlay-input-unavailable = Manettes indisponibles. Utilisez le bureau.
overlay-display = Affichage
overlay-low-battery = Batterie faible
overlay-pin = Fixer dans la pièce
overlay-unpin = Suivre la tête
overlay-drag = Visez le titre du panneau flottant et maintenez la gâchette pour le déplacer.
overlay-distance = Distance
overlay-height = Hauteur
overlay-size = Taille
overlay-opacity = Opacité
overlay-defaults = Par défaut
overlay-display-error = Impossible d’enregistrer les paramètres d’affichage.
overlay-action-error = Action indisponible. Vérifiez vos appareils.
overlay-swap-armed = Refaites le pas pour confirmer l’inversion des côtés.
overlay-back = Retour
overlay-paused = Mesure en pause
overlay-pause = Suspendre la mesure
overlay-resume = Reprendre la mesure
overlay-retry-save = Réessayer d’enregistrer
overlay-height-calibration = Mesurer la taille
settings-general-step_mounting_algorithm = Algorithme de montage par pas
settings-general-step_mounting_algorithm-description = Choisissez comment le montage par pas estime l'orientation des capteurs à partir de votre pas.
settings-general-step_mounting_algorithm-enhanced = Guidé
settings-general-step_mounting_algorithm-enhanced-description = Combine le déplacement et la rotation des capteurs. Des mouvements supplémentaires sont demandés uniquement si l’orientation reste incertaine.
settings-general-step_mounting_algorithm-quick = Pas rapide
settings-general-step_mounting_algorithm-quick-description = Un seul pas suffit. L’orientation estimée de chaque capteur est appliquée, même si elle est incertaine.
settings-general-step_mounting_algorithm-quick-warning = Le pas rapide peut être moins précis.
settings-general-step_mounting_algorithm-classic = Classique
settings-general-step_mounting_algorithm-classic-description = Correspond à SlimeVR : effectue une double intégration de l'accélération sur une fenêtre minimale de 3 s et compare le déplacement entre les extrémités.
settings-general-fk_settings-constraint_mode = Profil de contraintes articulaires
settings-general-fk_settings-constraint_mode-description = Choisissez entre les limites anatomiques découplées et les cônes de contrainte de SlimeVR pour une comparaison A/B.
settings-general-fk_settings-constraint_mode-anatomical = Amélioré (Anatomique)
settings-general-fk_settings-constraint_mode-anatomical-description = Découple le lacet de la cheville de l'inversion/éversion, couple la torsion du genou à la flexion, sépare l'inclinaison latérale du coude de la rotation de l'avant-bras, et réapplique les contraintes aux pieds après la cinématique inverse (IK).
settings-general-fk_settings-constraint_mode-classic = Classique
settings-general-fk_settings-constraint_mode-classic-description = Correspond aux cônes de contrainte de SlimeVR (cône de cheville de 55°, cône de genou de 65°, aucune re-contrainte de cheville après IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Alignement manuel
onboarding-manual_mounting-description = Cliquez sur chaque capteur et sélectionnez la manière dont ils sont orientés
onboarding-manual_mounting-next = Prochaine étape
onboarding-manual_mounting-automatic-title = Montage automatique
onboarding-manual_mounting-automatic-description = Ces valeurs ont été définies par un étalonnage du montage. Sélectionnez un capteur pour régler son orientation manuellement.
onboarding-manual_mounting-assign_link-title = Capteur manquant ?
onboarding-manual_mounting-assign_link-description = Seuls les capteurs attribués à une partie du corps apparaissent ici

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Calibration de l'alignement des capteurs
onboarding-automatic_mounting-description = Pour que vos capteurs fonctionnent, nous devons attribuer une orientation de montage à vos capteurs afin de les aligner avec leur montage physique.
onboarding-automatic_mounting-manual_mounting = Alignement manuel
onboarding-automatic_mounting-next = Prochaine étape
onboarding-automatic_mounting-prev_step = Étape précédente
onboarding-automatic_mounting-done-title = Alignements calibrés.
onboarding-automatic_mounting-done-description = La calibration de l'alignement de vos capteurs est terminée !
onboarding-automatic_mounting-done-restart = Retourner au début
onboarding-automatic_mounting-mounting_reset-title = Réinitialisation de l'alignement
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Accroupissez-vous en position de « ski », les jambes fléchies et le haut du corps penché vers l'avant{ $feet ->
    [tiptoe] , en restant sur la pointe des pieds
    *[flat] { "" }
    }. { $arms ->
    [forward] Tendez les bras droit devant vous.
    [tpose_up] Tendez les bras sur les côtés à 90 degrés.
    [tpose_down] Laissez vos bras pendre le long du corps.
    *[back] Gardez les bras pliés.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Appuyez sur le bouton "Réinitialiser l'alignement" et attendez 3 secondes avant que l'alignement des capteurs se calibre.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Mettez-vous sur la pointe des pieds, les deux pieds pointés vers l’avant. Vous pouvez aussi le faire assis sur une chaise.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Appuyez sur le bouton « Calibration des pieds » et attendez 3 secondes avant que l’orientation de l'alignement des capteurs ne se réinitialise.
onboarding-automatic_mounting-preparation-title = Préparation
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Appuyez sur le bouton « Réinitialisation complète ».
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Tenez-vous droit debout, les bras le long du corps. Assurez-vous de regarder vers l’avant.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Maintenez la position jusqu'à la fin du chronomètre de 3 secondes.
onboarding-automatic_mounting-preparation-v2-done = Il semble que vous ayez déjà effectué une réinitialisation complète récemment !
onboarding-automatic_mounting-preparation-example-front = Tenez-vous droit, les jambes parallèles, les bras le long du corps, en regardant devant vous.
onboarding-automatic_mounting-preparation-example-side = De profil, restez droit et ne vous penchez pas.
onboarding-automatic_mounting-preparation-example-wrong = N'écartez pas les jambes ni les bras.
onboarding-automatic_mounting-return-home = Terminé

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Retour aux proportions mises à l'échelle
onboarding-manual_proportions-fine_tuning_button = Automatiquement ajuster les proportions
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Veuillez connecter un casque VR pour utiliser l'ajustement automatique
onboarding-manual_proportions-arms_from_controllers = Régler les bras via les manettes
onboarding-manual_proportions-arms_from_controllers-tip = Tendez les bras bien droits en tenant vos manettes avant la fin du décompte pour définir la longueur du bras et de l’avant-bras.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Connectez un casque VR et au moins une manette suivie pour mesurer la longueur des bras.
onboarding-manual_proportions-export = Exporter les proportions
onboarding-manual_proportions-import = Importer les proportions
onboarding-manual_proportions-normal_increment = Incrément normal
onboarding-manual_proportions-precise_increment = Incrément précis
onboarding-manual_proportions-grouped_proportions = Proportions groupées
onboarding-manual_proportions-all_proportions = Toutes les proportions
onboarding-manual_proportions-estimated_height = Taille estimée de l'utilisateur

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Revenir au didacticiel de réinitialisation
onboarding-automatic_proportions-title = Calibration des proportions du corps
onboarding-automatic_proportions-description = Pour que vos capteurs fonctionnent, nous devons connaître la longueur de vos os. Ce court étalonnage la mesurera pour vous.
onboarding-automatic_proportions-prev_step = Étape précédente
onboarding-automatic_proportions-put_trackers_on-title = Enfilez vos capteurs
onboarding-automatic_proportions-put_trackers_on-description = Pour calibrer vos proportions, nous allons utiliser les capteurs que vous venez d'attribuer.
onboarding-automatic_proportions-put_trackers_on-next = J'ai tous mes capteurs
onboarding-automatic_proportions-requirements-title = Exigences

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Vous avez au moins assez de capteurs pour suivre vos pieds (généralement 5 capteurs).
    Vos capteurs et votre casque VR sont allumés et sur vous.
    Vos capteurs et votre casque VR sont connectés au serveur { -app-name } et fonctionnent correctement (ex. pas de saccades, déconnexions, etc.).
    Votre casque envoie sa position au serveur { -app-name } (cela signifie généralement que SteamVR est ouvert et connecté à { -app-name } en utilisant le pilote SteamVR de SlimeVR).
    Votre suivi fonctionne et représente fidèlement vos mouvements (ex. vous avez effectué une réinitialisation complète et ils bougent dans le bon sens lorsque vous donnez des coups de pied, vous penchez, vous asseyez, etc.).
onboarding-automatic_proportions-requirements-next = J'ai lu les exigences
onboarding-automatic_proportions-start_recording-title = Préparez-vous à bouger
onboarding-automatic_proportions-start_recording-description = Nous allons maintenant enregistrer quelques positions et mouvements spécifiques. Ceux-ci seront inscris sur l'écran suivant. Soyez prêt à commencer dès que vous appuyez sur le bouton !
onboarding-automatic_proportions-start_recording-next = Commencer l'enregistrement
onboarding-automatic_proportions-recording-title = Enregistrement
onboarding-automatic_proportions-recording-description-p0 = Enregistrement en cours...
onboarding-automatic_proportions-recording-description-p1 = Effectuez les mouvements indiqués ci-dessous:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Debout, bien droit, faites tourner votre tête en cercle.
    Inclinez le dos vers l'avant et accroupissez-vous. Accroupi, regardez vers la gauche, puis vers la droite.
    Tournez le haut de votre corps vers la gauche (dans le sens inverse des aiguilles d'une montre), puis penchez-vous vers le sol.
    Tournez le haut de votre corps vers la droite (dans le sens des aiguilles d'une montre), puis penchez-vous vers le sol.
    Faites rouler vos hanches dans un mouvement circulaire comme si vous utilisiez un cerceau.
    S'il reste du temps à l'enregistrement, répétez les étapes jusqu'à la fin de ce dernier.
onboarding-automatic_proportions-recording-processing = Traitement du résultat

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] 1 secondes restantes
    *[other] { $time } secondes restantes
    }
onboarding-automatic_proportions-verify_results-title = Vérifier les résultats
onboarding-automatic_proportions-verify_results-description = Les résultats ci-dessous vous semblent-ils corrects ?
onboarding-automatic_proportions-verify_results-results = Enregistrement des résultats
onboarding-automatic_proportions-verify_results-processing = Traitement du résultat
onboarding-automatic_proportions-verify_results-redo = Refaire l'enregistrement
onboarding-automatic_proportions-verify_results-confirm = Les résultats sont corrects
onboarding-automatic_proportions-done-title = Calibration terminée
onboarding-automatic_proportions-done-description = La calibration de vos proportions est terminée !
onboarding-automatic_proportions-error_modal-v2 = <b>Avertissement:</b> Il y a eu une erreur lors de l'estimation des proportions !
    Il s'agit probablement d'un problème avec la calibration de l'alignement. Assurez-vous que votre capture des mouvements fonctionne correctement avant de réessayer.
    Veuillez <docs>consulter la documentation</docs> ou rejoindre notre <discord>Discord</discord> pour obtenir de l'aide ^_^
onboarding-automatic_proportions-error_modal-confirm = Compris !
onboarding-automatic_proportions-smol_warning = Votre hauteur configurée de { $height } est inférieure à la hauteur minimale acceptée de { $minHeight }.
    <b>Veuillez refaire les mesures et vous assurer qu'elles sont correctes.</b>
onboarding-automatic_proportions-smol_warning-cancel = Retour

## User height calibration
onboarding-user_height-title = Quelle est votre taille ?
onboarding-user_height-need_head_tracker = Un casque VR (ou capteur de tête) et des manettes à position absolue sont nécessaires pour calculer votre taille.
onboarding-user_height-calculate = Calculer ma taille automatiquement
onboarding-user_height-error_bounds = Valeur saisie trop élevée ou trop basse
onboarding-user_height-error_format = Format de saisie incorrect
onboarding-user_height-next_step = Continuer et enregistrer
onboarding-user_height-manual-proportions = Proportions manuelles
onboarding-user_height-calibration-title = Progression de la calibration
onboarding-user_height-calibration-RECORDING_FLOOR = Posez une manette au sol pendant une demi-seconde. Attendez le signal pour vous relever.
onboarding-user_height-calibration-WAITING_FOR_RISE = Relevez-vous lentement, puis regardez droit devant vous.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Relevez-vous et regardez droit devant vous
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Assurez-vous que votre tête est bien droite
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Ne regardez pas vers le sol
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Ne regardez pas trop haut
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = La manette pointe vers le haut. Posez-la à plat ou faites reposer son extrémité sur le sol.
onboarding-user_height-calibration-RECORDING_HEIGHT = Tenez-vous droit et restez immobile pendant une seconde.
onboarding-user_height-calibration-DONE = Succès !
onboarding-user_height-calibration-ERROR_TIMEOUT = Le délai de mesure est dépassé. Vérifiez le niveau du sol en VR et le suivi du casque et de la manette, puis réessayez.
onboarding-user_height-calibration-ERROR_TOO_HIGH = La taille détectée est trop grande, veuillez réessayez.
onboarding-user_height-calibration-ERROR_TOO_SMALL = La taille détectée est trop petite. Veuillez rester droit et regardez devant vous à la fin de la calibration.
onboarding-user_height-calibration-error = Calibration échouée
onboarding-user_height-manual-tip = En ajustant votre taille, essayez différentes poses et regardez comment le squelette suit vos mouvements.
onboarding-user_height-reset-warning = <b>Attention :</b> Cette action réinitialisera vos proportions pour être basées sur votre taille.
    Êtes-vous sûr de vouloir continuer ?

## Home
home-settings = Paramètres de la page d'accueil
home-settings-close = Fermer
home-connection_group-wifi = Capteurs Wi-Fi
home-connection_group-driver = Périphériques VR
home-connection_group-vmc = Trackers VMC
home-connection_group-vrc = Trackers OSC VRChat
home-new_trackers-count =
    { $count ->
    [one] { $count } nouveau tracker
    *[other] { $count } nouveaux trackers
    }
home-new_trackers-pill =
    { $count ->
    [one] { $count } nouveau
    *[other] { $count } nouveaux
    }
home-new_trackers-add = Ajouter
home-new_trackers-add_all = Tout ajouter
home-new_trackers-adding = Connexion…
home-new_trackers-ignore = Ignorer jusqu'au redémarrage de { -app-name }
home-new_trackers-official_board = Tracker SlimeVR
home-no_trackers-title = Aucun tracker connecté
home-no_trackers-description = Connectez un tracker ou allumez vos trackers existants pour commencer
home-no_trackers-connect = Connecter les capteurs
home-no_trackers-guide = Voir le guide de configuration

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Télémétrie en direct
tracker-connection-dongle_settings = Paramètres du dongle
tracker-connection-collapse = Réduire le groupe
tracker-connection-expand = Développer le groupe

## Trackers Still On notification
trackers_still_on-modal-title = Capteurs encore allumés
trackers_still_on-modal-description = Un ou plusieurs capteurs sont encore allumés.
    Voulez-vous quand même quitter { -app-name } ?
trackers_still_on-modal-confirm = Quitter { -app-name }
trackers_still_on-modal-cancel = Annuler...

## Firmware tool globals
firmware_tool-next_step = Prochaine étape
firmware_tool-previous_step = Étape précédente
firmware_tool-ok = Parfait
firmware_tool-retry = Réessayer
firmware_tool-select_all = Sélectionner tous les trackers
firmware_tool-loading = Chargement...

## Firmware tool Steps
firmware_tool = Outil de micrologiciel DIY
firmware_tool-description = Vous permet de configurer et de flash vos capteurs DIY
firmware_tool-not_available = Oups, l'outil de micrologiciel n'est pas disponible en ce moment. Revenez plus tard !
firmware_tool-not_compatible = L'outil de micrologiciel n'est pas compatible avec cette version de serveur. Veuillez mettre à jour votre serveur !
firmware_tool-select_source = Sélectionnez le micrologiciel à flasher
firmware_tool-select_source-description = Sélectionnez le micrologiciel que vous souhaitez flasher sur votre carte
firmware_tool-select_source-error = Impossible de charger les sources
firmware_tool-select_source-board_type = Type de carte
firmware_tool-select_source-firmware = Source du micrologiciel
firmware_tool-select_source-version = Version du micrologiciel
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Dev
firmware_tool-select_source-latest = Dernière version
firmware_tool-select_source-prerelease = Préversion
firmware_tool-select_source-not_selected = Aucune source sélectionnée
firmware_tool-select_source-no_boards = Aucune carte disponible pour cette source
firmware_tool-select_source-no_versions = Aucune version disponible pour cette source
firmware_tool-board_defaults = Configurez votre carte
firmware_tool-board_defaults-description = Réglez les broches ou réglages pour votre matériel
firmware_tool-board_defaults-add = Ajouter

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Supprimer
firmware_tool-board_defaults-reset = Réinitialisation à la valeur par défaut
firmware_tool-board_defaults-error-required = Champ requis
firmware_tool-board_defaults-error-format = Format invalide
firmware_tool-board_defaults-error-format-number = Pas un nombre
firmware_tool-flash_method_step = Méthode de flash
firmware_tool-flash_method_step-description = Veuillez sélectionner la méthode de flash que vous souhaitez utiliser
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Utilisez la méthode « over-the-air ». Votre capteur utilisera le Wi-Fi pour mettre à jour son microgiciel. Cette méthode ne fonctionne que pour les capteurs déjà configurés.
firmware_tool-flash_method_step-ota-info = Nous utilisons vos identifiants wifi pour flasher le capteur et confirmer que tout s'est déroulé correctement.
    <b>Nous ne stockons pas vos identifiants wifi !</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Utiliser un cable USB pour mettre à jour votre capteur.
firmware_tool-flashbtn_step = Appuyez sur le bouton boot
firmware_tool-flashbtn_step-description = Avant de passer à l'étape suivante, il y a quelques choses que vous devez faire
firmware_tool-flashbtn_step-board_SLIMEVR = Éteignez le capteur, retirez le boîtier (s'il y en a un), connectez un câble USB à votre ordinateur, puis effectuez l'une des étapes suivantes en fonction de la révision de votre carte SlimeVR :
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Allumez le capteur tout en court-circuitant le second pad FLASH rectangulaire à partir du bord en haut de la carte jusqu’à la protection métallique du microcontrôleur. La LED du capteur devrait faire un clignotement rapide.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Allumez le capteur tout en court-circuitant le pad FLASH circulaire sur le dessus de la carte à la protection métallique du microcontrôleur. La LED du capteur devrait faire un clignotement rapide.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Allumez le capteur tout en appuyant sur le bouton FLASH sur le dessus de la carte. La LED du capteur devrait faire un clignotement brièvement.
firmware_tool-flashbtn_step-board_OTHER = Avant de flash le capteur, vous devrez probablement le mettre en mode bootloader.
    La plupart du temps, il s'agit d'appuyer sur le bouton boot de la carte avant que le processus de flash ne commence.
    Si le processus de flash expire au début du flash, cela signifie probablement que le capteur n'était pas en mode bootloader
    Veuillez vous référer aux instructions de flash de votre carte pour savoir comment activer le mode boatloader
firmware_tool-flash_method_ota-title = Flasher via Wi-Fi
firmware_tool-flash_method_ota-devices = Appareils OTA détectés :
firmware_tool-flash_method_ota-no_devices = Il n'y a aucune carte pouvant être mise à jour à l'aide d'OTA, assurez-vous d'avoir sélectionné le bon type de carte
firmware_tool-flash_method_serial-title = Flasher via USB
firmware_tool-flash_method_serial-wifi = Identifiants Wi-Fi :
firmware_tool-flash_method_serial-devices-label = Appareils en série détectés :
firmware_tool-flash_method_serial-devices-placeholder = Sélectionnez un appareil en série
firmware_tool-flash_method_serial-unknown_device = { $name } (non reconnu)
firmware_tool-flash_method_serial-no_devices = Aucun appareil en série compatible n'est détecté, assurez-vous que le capteur est branché
firmware_tool-build_step = Création
firmware_tool-build_step-description = Le micrologiciel se fait créer, veuillez patienter
firmware_tool-flashing_step = En train de flash
firmware_tool-flashing_step-description = Vos traceurs se font flash, veuillez suivre les instructions à l'écran
firmware_tool-flashing_step-warning-v2 = Ne débranchez pas ou n'éteignez pas le capteur pendant le processus d'envoi à moins qu'on ne vous le dise, cela pourrait rendre votre carte inutilisable
firmware_tool-flashing_step-flash_more = Flash plus de capteurs
firmware_tool-flashing_step-exit = Quitter

## firmware tool build status
firmware_tool-build-QUEUED = En attente de compilation...
firmware_tool-build-CREATING_BUILD_FOLDER = Création du dossier de création
firmware_tool-build-DOWNLOADING_SOURCE = Téléchargement du code source
firmware_tool-build-EXTRACTING_SOURCE = Extraction du code source
firmware_tool-build-BUILDING = Création du micrologiciel
firmware_tool-build-SAVING = Enregistrement du micrologiciel
firmware_tool-build-DONE = Création terminée
firmware_tool-build-ERROR = Impossible de créer le micrologiciel

## Firmware update status
firmware_update-status-DOWNLOADING = Téléchargement du micrologiciel
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Veuillez éteindre et rallumer votre capteur
firmware_update-status-AUTHENTICATING = Authentification auprès du MCU
firmware_update-status-UPLOADING = Envoi du micrologiciel
firmware_update-status-SYNCING_WITH_MCU = Synchronisation avec le MCU
firmware_update-status-REBOOTING = Application de la mise à jour
firmware_update-status-PROVISIONING = Envoi des identifiants Wi-Fi
firmware_update-status-DONE = Mise à jour terminée !
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Impossible de trouver l'appareil
firmware_update-status-ERROR_TIMEOUT = Le processus de mise à jour a dépassé le délai alloué
firmware_update-status-ERROR_DOWNLOAD_FAILED = Échec du téléchargement du micrologiciel
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Impossible de s'authentifier auprès du MCU
firmware_update-status-ERROR_UPLOAD_FAILED = Échec de l'envoi du micrologiciel
firmware_update-status-ERROR_PROVISIONING_FAILED = Impossible de définir les informations d'identification Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = La méthode de mise à jour n'est pas prise en charge
firmware_update-status-ERROR_UNKNOWN = Erreur inconnue

## Dedicated Firmware Update Page
firmware_update-title = Mise à jour du micrologiciel
firmware_update-devices = Appareils disponibles
firmware_update-devices-description = Veuillez sélectionner les capteurs que vous souhaitez mettre à jour à la dernière version du micrologiciel SlimeVR
firmware_update-no_devices = Assurez-vous que les capteurs que vous souhaitez mettre à jour sont allumés et connectés au Wi-Fi !
firmware_update-changelog-title = Mise à jour vers { $version }
firmware_update-looking_for_devices = Recherche d'appareils à mettre à jour...
firmware_update-retry = Réessayer
firmware_update-update = Mettre à jour les capteurs sélectionnés
firmware_update-exit = Quitter

## Tray Menu
tray_menu-show = Afficher
tray_menu-hide = Masquer
tray_menu-quit = Quitter

## First exit modal
tray_or_exit_modal-title = Que devrait faire le bouton de fermeture ?

# Multiline text
tray_or_exit_modal-description = Cela permet de choisir entre quitter le serveur ou le réduire à la barre de notifications lorsque le bouton de fermeture est enfoncé.
    Vous pouvez modifier cela plus tard dans les paramètres d'interface !
tray_or_exit_modal-radio-exit = Quitter à la fermeture
tray_or_exit_modal-radio-tray = Minimiser dans la zone de notifications
tray_or_exit_modal-submit = Sauvegarder
tray_or_exit_modal-cancel = Annuler

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Avertissements de configuration VRChat
vrc_config-page-desc = Cette page montre l’état de vos paramètres VRChat et montre quels paramètres sont incompatibles avec { -app-name }. Il est fortement recommandé de corriger tous les avertissements qui s’affichent ici pour la meilleure expérience utilisateur avec { -app-name }.
vrc_config-page-help = Vous ne trouvez pas les paramètres ?
vrc_config-page-help-desc = Consultez notre <a>documentation à ce sujet !</a>
vrc_config-page-big_menu = Suivi et CI (menu principal)
vrc_config-page-big_menu-desc = Paramètres liés au suivi dans le menu principal
vrc_config-page-wrist_menu = Suivi et CI (menu rapide)
vrc_config-page-wrist_menu-desc = Paramètres liés au suivi dans le petit menu des paramètres (menu rapide)
vrc_config-on = Activé
vrc_config-off = Désactivé
vrc_config-setting_name = Nom du paramètre VRChat
vrc_config-recommended_value = Valeur recommandée
vrc_config-current_value = Valeur actuelle
vrc_config-mute = Ignorer l'avertissement
vrc_config-mute-btn = Ignorer
vrc_config-unmute-btn = Ne plus ignorer
vrc_config-legacy_mode = Utiliser l'ancienne méthode de résolution de la CI
vrc_config-disable_shoulder_tracking = Désactiver le suivi des épaules
vrc_config-tracker_model = Apparence des traqueurs du suivi du corps
vrc_config-avatar_measurement_type = Mesure de l'avatar
vrc_config-calibration_visuals = Afficher les visuels de calibration
vrc_config-user_height = Taille réelle de l'utilisateur
vrc_config-spine_mode = Mode de la colonne vertébrale (FBT)
vrc_config-spine_mode-UNKNOWN = Inconnu
vrc_config-spine_mode-LOCK_HIP = Fixer le bassin
vrc_config-spine_mode-LOCK_HEAD = Fixer la tête
vrc_config-spine_mode-LOCK_BOTH = Fixer les deux
vrc_config-tracker_model-UNKNOWN = Inconnu
vrc_config-tracker_model-AXIS = Axe
vrc_config-tracker_model-BOX = Cube
vrc_config-tracker_model-SPHERE = Sphère
vrc_config-tracker_model-SYSTEM = Système
vrc_config-avatar_measurement_type-UNKNOWN = Inconnu
vrc_config-avatar_measurement_type-HEIGHT = Taille
vrc_config-avatar_measurement_type-ARM_SPAN = Envergure des bras

## Error collection consent modal
error_collection_modal-title = Avons nous l'autorisation de collecter les erreurs ?
error_collection_modal-subtitle = Partager les erreurs nous aide à détecter et corriger les bugs plus rapidement.
error_collection_modal-change_later = Vous pourrez modifier ce paramètre plus tard dans la section Comportement de la page des paramètres.
error_collection_modal-confirm = Je suis d'accord
error_collection_modal-cancel = Je ne veux pas

## Crash screen
crash_screen-title = Une erreur est survenue
crash_screen-description = L'interface a planté. Recharger résout généralement le problème. Si vous signalez cette erreur, incluez l'identifiant ci-dessous.
crash_screen-event_id = Identifiant d'erreur : { $id }
crash_screen-copy = Copier l'identifiant d'erreur
crash_screen-reload = Recharger

## Tracking checklist section
tracking_checklist = Checklist de suivi
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Paramètres de lachecklist de suivi
tracking_checklist-settings-close = Fermer

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Réduire la liste de vérification
tracking_checklist-expand = Développer la liste de vérification
tracking_checklist-status-incomplete = Préparation incomplète
tracking_checklist-status-partial =
    { $count ->
    [one] Vous avez 1 avertissement !
    *[other] Vous avez { $count } avertissements !
    }
tracking_checklist-status-complete = Vous êtes prêt à utiliser { -app-name } !
tracking_checklist-MOUNTING_METHOD = Choisir une méthode d'étalonnage du montage
tracking_checklist-MOUNTING_METHOD-desc = Choisissez comment étalonner vos trackers selon leur orientation sur votre corps.
tracking_checklist-MOUNTING_METHOD-settings_desc = Affiché lorsque vous n'avez pas encore choisi de méthode d'étalonnage du montage.
tracking_checklist-MOUNTING_CALIBRATION = Effectuer une calibration de l'alignement
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Affiché lorsque vos trackers nécessitent un étalonnage du montage.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Effectuer une calibration de l'alignement des pieds
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Affiché lorsque vos trackers de pieds nécessitent un étalonnage du montage.
tracking_checklist-FULL_RESET = Faire une réinitialisation complète
tracking_checklist-FULL_RESET-desc = Certains capteurs nécessitent une réinitialisation.
tracking_checklist-FULL_RESET-settings_desc = Affiché lorsque certains de vos trackers nécessitent une réinitialisation complète.
tracking_checklist-STEAMVR_DISCONNECTED = Se connecter à SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR n'est pas en cours d'exécution, ou vous n'avez pas encore connecté votre casque à SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Affiché lorsque SteamVR n'est pas en cours d'exécution ou que le pilote SlimeVR n'est pas chargé.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Le pilote a été bloqué par SteamVR suite à un plantage précédent de SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Le pilote est désactivé dans les paramètres de SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Le pilote n'est pas installé.
tracking_checklist-STEAMVR_DISCONNECTED-open = Lancer SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Activer le pilote
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Le pilote est activé. Lancez SteamVR manuellement ou redémarrez-le s’il est déjà ouvert.
tracking_checklist-STEAMVR_HANDS_ENABLED = Trackers de mains activés
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Vous avez activé les trackers virtuels de mains SteamVR. Cela empêchera les boutons de fonctionner dans SteamVR et dans les jeux.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Affiché lorsque vos mains sont redirigées vers SteamVR/Monado d'une manière qui remplace les entrées de vos vrais contrôleurs.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Les désactiver
tracking_checklist-STEAMVR_OSC_TRACKERS = Vérifier les sorties SteamVR et OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = Le pilote SteamVR est connecté. Si vous utilisez uniquement les trackers SteamVR, désactivez les trackers OSC pour éviter les doublons dans VRChat.
tracking_checklist-STANDABLE_INSTALLED = Standable est installé
tracking_checklist-STANDABLE_INSTALLED-desc = Standable provoque fréquemment des problèmes de suivi lorsqu'il est utilisé avec { -app-name }. Standable doit être entièrement désinstallé dans Steam pour éviter tout problème.
    Vous devez fermer SteamVR avant de désinstaller Standable dans Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Affiché lorsque Standable est installé, car il provoque souvent des problèmes de suivi avec { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Calibrer vos capteurs
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Vous n’avez pas fait de calibration de capteur. Veuillez laisser vos capteurs (surlignés en jaune) reposer sur une surface stable pendant quelques seconds.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Affiché lorsque vos trackers doivent encore reposer sur une surface stable pour s'étalonner.
tracking_checklist-TRACKER_ERROR = Capteurs avec erreur
tracking_checklist-TRACKER_ERROR-desc = Certains de vos capteurs ont une erreur. Veuillez redémarrer les capteurs surlignés en jaune.
tracking_checklist-TRACKER_ERROR-settings_desc = Affiché lorsqu'un tracker signale une erreur et doit être redémarré.
tracking_checklist-VRCHAT_SETTINGS = Configurez les paramètres de VRChat
tracking_checklist-VRCHAT_SETTINGS-desc = Vous avez mal configuré les paramètres de VRChat ! Cela peut dégrader votre suivi.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Affiché lorsque vos paramètres VRChat risquent de dégrader votre suivi.
tracking_checklist-VRCHAT_SETTINGS-open = Aller sur les avertissements de VRChat
tracking_checklist-UNASSIGNED_HMD = Casque VR non assigné à la tête
tracking_checklist-UNASSIGNED_HMD-desc = Le casque VR doit être assigné en tant que tracker de tête.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Affiché lorsque votre casque VR n'est pas assigné à la tête.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Modifier votre profil de réseau
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Votre profil de réseau est actuellement défini comme étant public. Ce n’est pas recommandé pour le fonctionnement correct de { -app-name }. <PublicFixLink>Voyez comment y remédier ici.</PublicFixLink>
    *[other]
    Certains de vos adaptateurs réseau sont réglés sur public :
    { $adapters }
    Ce n’est pas recommandé pour que { -app-name } fonctionne correctement.
    <PublicFixLink>Voyez comment y remédier ici.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Ouvrir le panneau de configuration
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Affiché lorsqu'une carte réseau est définie sur Public, ce qui peut empêcher les trackers de se connecter.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Configurer la calibration continue
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Activez la calibration continue pour réduire la dérive en lacet des IMU à 6 axes
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Affiché lorsque la calibration continue n'est pas activée.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Ouvrir les paramètres de calibration continue
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Activer les données de suivi OSC VRChat
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat est connecté, mais ne renvoie pas les données de suivi de votre tête et de vos mains. Activez l'option de données de suivi OSC dans les paramètres de VRChat. <OscTrackingLink>Voir comment l'activer.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Affiché lorsque VRChat est connecté mais ne renvoie pas les données de suivi de votre tête et de vos mains.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Aller aux paramètres OSC de VRChat
tracking_checklist-ignore = Ignorer
preview-recenter_mocap = Recentrer le mode Mocap
preview-disable_render = Désactiver le rendu
preview-disabled_render = Rendu désactivé
preview-render_mode = Changer le mode de rendu
preview-reset_camera = Réinitialiser la caméra
preview-tracking = Aperçu du suivi en 3D
preview-camera_controls = Utilisez les flèches pour faire pivoter la vue et Maj avec les flèches pour la déplacer. Zoomez avec les touches plus et moins. Appuyez sur Début pour réinitialiser la caméra.
toolbar-mounting_calibration = Calibration de l'alignement
toolbar-mounting_calibration-pick_method = Choisir la méthode de montage
toolbar-mounting_calibration-default = Corps
toolbar-mounting_calibration-feet = Pieds
toolbar-mounting_calibration-toes = Orteils
toolbar-mounting_calibration-fingers = Doigts
toolbar-drift_reset = Réinitialisation de la dérive
toolbar-assigned_trackers = { $count } capteurs assignés
toolbar-unassigned_trackers = { $count } capteurs non assignés

## Native app
titlebar-restore = Restaurer la fenêtre
navbar-checklist = Liste de vérification
navbar-more = Plus
navbar-vr_mode = Mode VR
sidebar-skeleton = Squelette 3D
sidebar-skeleton-unavailable = Aperçu du squelette indisponible
sidebar-resize = Redimensionner le panneau droit
settings-sidebar-resize = Redimensionner le menu des paramètres
proportions-preview-resize = Redimensionner l’aperçu 3D
sidebar-hide = Masquer le panneau droit
sidebar-show = Afficher le panneau droit
bvh-save_path = Chemin du fichier BVH
home-connection_group-hid = Trackers HID
home-connection_group-dongle = Dongle #{ $id }
home-no_assigned_trackers-title = Aucun tracker assigné
home-no_assigned_trackers-description = Assignez vos trackers pour les afficher dans cette liste.
tracker-table-column-signal = Latence / Signal
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Aucune télémétrie radio récente
tracker-continuous_calibration-locked = Calibration continue verrouillée
tracking_checklist-FIRMWARE_UPDATE = Mettre à jour le firmware des trackers

## Native settings
settings-section-select = Section des paramètres
settings-host-feature_unavailable = { $feature } n'est pas disponible sur cet hôte.
settings-host-service_unavailable = Cet hôte ne fournit pas de service de paramètres.
settings-profiles-active_badge = Actif
settings-profiles-no_active = Aucun profil actif
settings-interface-behavior-start_on_boot = Démarrer à l'ouverture de session
settings-interface-behavior-performance = Performances
settings-interface-behavior-fast_mode = Mode rapide
settings-interface-behavior-fast_mode-description = Actualiser l'interface en direct plus fréquemment.
settings-home-trackers = Afficher les trackers
settings-home-trackers-assigned = Trackers assignés
settings-home-trackers-all = Tous les trackers
settings-keybinds-delay_ms = Délai (millisecondes)
settings-keybinds-edit = Modifier
settings-keybinds-empty = Aucune action de raccourci n'est enregistrée.
settings-keybinds-record = Enregistrer un raccourci
settings-keybinds-unbound = Non assigné
settings-tracking-filtering-description = Équilibrer la réduction des tremblements et la latence de suivi.
settings-tracking-position_constraints = Position et contraintes
settings-trackers-calibration_group = Magnétomètre et étalonnage
settings-trackers-calibration_mode = Mode d'étalonnage
settings-trackers-drift_compensation = Compensation de dérive
settings-value-seconds = { $label } (secondes)
settings-resets-delays = Délais de réinitialisation
settings-resets-delays-description = Temps pour se mettre en position avant chaque réinitialisation.
settings-resets-tap = Tapoter pour réinitialiser
settings-resets-tap-description = Activer les gestes de réinitialisation sur les trackers compatibles.
settings-routing-cell-fixed = Fixe
settings-routing-cell-na = N/A
settings-routing-output-driver_short = Pilote
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Envoyer la tête
settings-osc-vrchat-send_toes = Envoyer les orteils
settings-osc-vrchat-use_oscquery = Découvrir via OSCQuery
settings-osc-vmc-avatar-pick = Choisir un avatar (.vrm ou .glb)…
settings-osc-vmc-avatar-clear = Effacer l'avatar
settings-osc-vmc-avatar-none = Aucun avatar VRM chargé
vrc_config-badge-matches = Conforme
vrc_config-badge-muted = Ignoré
vrc_config-badge-review = À vérifier
vrc_config-empty = Aucun paramètre à vérifier.
settings-serial-auto = Auto
settings-serial-baud = { $baud } bauds
settings-serial-connect_tracker = Connectez un tracker par USB et sélectionnez son port série.
settings-serial-connection_failed = Échec de la connexion série
settings-serial-device_disconnected = Le tracker sélectionné s'est déconnecté.
settings-serial-device_info = Informations sur l'appareil
settings-serial-factory_reset-confirm = Réinitialiser { $tracker } aux paramètres d'usine ?
settings-serial-factory_reset-loss = Les identifiants Wi-Fi et l'étalonnage du tracker seront effacés.
settings-serial-unavailable = Cet hôte ne fournit pas de console série.
settings-serial-waiting_output = En attente de la sortie série.
settings-logs-level-all = Tous les niveaux
settings-logs-level-trace = Trace
settings-logs-matches_empty = Aucune entrée de journal ne correspond au niveau sélectionné.
settings-logs-unavailable = La diffusion des journaux n'est pas disponible sur cet hôte.
settings-config-title = Configuration
settings-config-description = Consultez la configuration actuelle ou ouvrez le dossier contenant ses fichiers.
settings-config-inspect = Voir le JSON brut
settings-config-refresh = Actualiser le JSON brut
settings-config-hide = Masquer le JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Afficher { -app-name }
tray-quit = Quitter { -app-name }
tray-tooltip = Serveur { -app-name }
exit_warning-title = Des trackers sont encore connectés
exit_warning-description =
    { $count ->
    [one] 1 tracker est actuellement connecté. Fermer { -app-name } arrêtera le suivi.
    *[other] { $count } trackers sont actuellement connectés. Fermer { -app-name } arrêtera le suivi.
    }
exit_warning-confirm = Quitter quand même
exit_warning-minimize = Réduire dans la zone de notification
exit_warning-cancel = Annuler
exit_warning-disable = Ne plus m'avertir lorsque des trackers sont connectés
settings-continuous_calibration-unavailable = Indisponible
settings-continuous_calibration-use_pose = Utiliser cette pose
settings-continuous_calibration-reset_pose = Réinitialiser la pose
settings-continuous_calibration-hide_poses = Masquer les options de pose au repos
settings-continuous_calibration-loading = Chargement des paramètres de calibration continue…
settings-continuous_calibration-settings_unavailable = Les paramètres de calibration continue sont indisponibles.
settings-continuous_calibration-save_error = Impossible d'enregistrer les paramètres de calibration continue.
settings-continuous_calibration-debug-report = Rapport de diagnostic
settings-continuous_calibration-debug-copied = Copié
settings-continuous_calibration-debug-copy_requested = Copie demandée
settings-continuous_calibration-debug-copy_failed = Impossible de copier. Sélectionnez le rapport pour le copier manuellement.
settings-continuous_calibration-debug-no_corrections = Aucune correction de tracker signalée.
settings-continuous_calibration-recorder-get_into_position = Mettez-vous en position
settings-continuous_calibration-recorder-cancelled = L'enregistrement de pose a été annulé.
settings-continuous_calibration-recorder-unavailable = L'enregistrement de pose est indisponible.
settings-continuous_calibration-recorder-already_running = Un enregistrement de pose est déjà en cours.
settings-continuous_calibration-recorder-start_error = Impossible de démarrer l'enregistrement de pose.
settings-continuous_calibration-recorder-cancel_error = Impossible d'annuler l'enregistrement de pose.
tracking_checklist-checking = Vérification de la configuration de suivi…
tracking_checklist-status-checking = Vérification
tracking_checklist-status-clear = Aucune action requise
tracking_checklist-status-required = Requis
tracking_checklist-status-blocked = Bloqué par une étape précédente
tracking_checklist-status-warning = Recommandé
tracking_checklist-muted_session = Ignoré pour cette session
tracking_checklist-muted_permanent = Ignoré définitivement
tracking_checklist-mute_session = Ignorer pour cette session
tracking_checklist-mute_permanent = Ignorer définitivement
tracking_checklist-muted_steps = Étapes ignorées ({ $count })
tracking_checklist-muted_empty = Aucune étape ignorée.
tracking_checklist-permanent_unavailable = Les exclusions permanentes sont indisponibles. Les exclusions de session restent actives jusqu'à la fin de la session.
tracking_checklist-error-open_network = Impossible d'ouvrir les paramètres réseau.
tracking_checklist-error-run_action = Impossible d'exécuter cette action.
tracking_checklist-error-save_mute = Impossible d'enregistrer cet élément ignoré de la liste de vérification.
vr_mode-unavailable_count = Indisponible : { $count }
vr_mode-status_summary = Résumé de l'état des trackers
onboarding-assign_trackers-update_error = Impossible de mettre à jour les attributions des trackers.
onboarding-assign_trackers-stale = Le tracker ou le profil actif a changé. Sélectionnez à nouveau le tracker.
onboarding-assign_trackers-replace_title = Remplacer le tracker attribué à { $part } ?
onboarding-assign_trackers-replace_desc = { $tracker } ne sera plus attribué.
onboarding-assign_trackers-replace_confirm = Remplacer le tracker
onboarding-assign_trackers-changed = Le tracker attribué a changé. Sélectionnez à nouveau la partie du corps.
onboarding-assign_trackers-reset_desc = Tous les trackers attribués perdront leur attribution.
onboarding-save_error = Impossible d'enregistrer la configuration. Veuillez réessayer.
onboarding-confirm_error = Impossible d'ouvrir la confirmation de configuration.
onboarding-wifi-unavailable = La configuration Wi-Fi par USB est indisponible dans cette session.
onboarding-wifi-generic_error = Impossible de configurer le tracker par USB.
onboarding-wifi-password_min = Saisissez au moins 8 octets, ou laissez le mot de passe vide pour un réseau ouvert.
calibration-unit-metric = Métrique (cm)
calibration-unit-imperial = Impérial (pi, po)
calibration-height-measure_vr = Mesurer en VR
calibration-height-measured = Taille mesurée et appliquée.
calibration-height-no_progress = L'étalonnage de la taille a été demandé. Aucune progression en direct n'a été signalée.
calibration-height-manual = Saisir la taille manuellement
calibration-height-feet = Pieds
calibration-height-inches = Pouces
calibration-height-cm = Centimètres
calibration-height-apply = Appliquer la taille
calibration-height-unavailable = L'application d'une taille saisie manuellement est indisponible dans cette session.
calibration-height-devices_required = Pour mesurer votre taille en VR, connectez un casque et au moins une manette avec suivi de position.
calibration-height-replace_title = Remplacer les proportions corporelles personnalisées ?
calibration-height-replace_desc = La mise à l'échelle selon la taille remplace vos longueurs d'os personnalisées par des proportions basées sur votre taille.
calibration-height-replace_confirm = Remplacer les proportions
calibration-height-apply_error = Impossible d'appliquer votre taille.
calibration-height-start_error = Impossible de démarrer l'étalonnage de la taille.
calibration-height-cancel_error = Impossible d'annuler l'étalonnage de la taille.
calibration-height-standing = Taille en position debout
calibration-height-eye = Hauteur des yeux en position debout
calibration-height-estimated = Estimée
calibration-height-manual_source = Saisie manuellement
calibration-height-measured_source = Mesurée en VR
calibration-height-unknown = Source inconnue
calibration-height-from_skeleton = Depuis le squelette
calibration-height-tip = Les ajustements sont enregistrés automatiquement. La longueur des os ne change que lorsque vous redimensionnez le squelette.
calibration-height-clear = Effacer la taille en position debout
calibration-height-save = Enregistrer la valeur affichée
calibration-height-scale_standing = Redimensionner selon la taille en position debout
calibration-height-scale_eye = Redimensionner selon la hauteur des yeux
calibration-height-scale_warning = La longueur des os sera réinitialisée en fonction de votre taille en position debout. La hauteur des yeux mesurée ou saisie manuellement restera inchangée.
calibration-height-reset_title = Réinitialiser la longueur des os ?
calibration-height-eye_saved = Hauteur des yeux mesurée. La longueur des os reste inchangée.
calibration-height-skeleton = Hauteur du squelette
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
calibration-height-adopt_skeleton_eye = Utiliser la hauteur des yeux du squelette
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
calibration-autobone-keep_skeleton = Conserver la hauteur du squelette
calibration-autobone-keep_desc = Désactivez cette option pour estimer la hauteur de vos yeux à partir de vos mouvements. Votre taille en position debout reste inchangée.
calibration-autobone-eye_updated = En appliquant les proportions, vous enregistrerez une hauteur des yeux estimée à { $heightCm } cm.
calibration-autobone-eye_fallback = Vos mouvements n’ont pas suffi pour estimer la hauteur de vos yeux. Elle reste donc inchangée.
calibration-proportions-grouped = Groupé / proportions
calibration-proportions-precise = Longueurs précises
calibration-proportions-adjust_ratios = Ajuster les proportions : { $group }
calibration-proportions-ratios_desc = Modifier un ratio redistribue les autres longueurs de ce groupe sans modifier sa longueur totale.
calibration-proportions-reset_title = Réinitialiser les proportions corporelles ?
calibration-proportions-reset_desc = Vos longueurs d'os personnalisées seront remplacées par les valeurs par défaut correspondant à votre taille configurée.
calibration-proportions-reset_button = Rétablir les valeurs par défaut…
calibration-proportions-import = Importer un JSON…
calibration-proportions-export = Exporter en JSON…
calibration-proportions-empty = Aucune mesure corporelle n'a été signalée pour le profil actif.
calibration-proportions-grouped_hint = Ajustez la longueur totale d'un groupe ou la répartition entre ses différentes parties.
calibration-proportions-precise_hint = Saisissez les mesures individuelles en centimètres.
calibration-proportions-editing_unavailable = La modification des mesures est indisponible dans cette session.
calibration-proportions-save_error = Impossible d'enregistrer cette mesure.
calibration-proportions-reset_error = Impossible de réinitialiser les proportions corporelles.
calibration-proportions-import_error = Impossible d'importer body-proportions.json.
calibration-proportions-export_error = Impossible d'exporter body-proportions.json.
calibration-proportions-export_title = Exporter les proportions corporelles
calibration-proportions-export_format = Format d'exportation
calibration-proportions-export_format_current = Squelette actuel
calibration-proportions-export_format_v21 = v21 (ancien)
calibration-proportions-export_saved = Enregistré dans { $path }.
calibration-proportions-import_applied = Proportions corporelles appliquées.
calibration-proportions-import_converted = Les proportions corporelles ont été converties et appliquées. Les anciens décalages de tête, de manettes et de trackers n'ont pas d'équivalent ; la géométrie du squelette actuel est utilisée à la place.
calibration-proportions-export_v21_note = v21 fusionne les segments de taille et la hauteur des chevilles dans les anciennes longueurs. Les proportions distinctes de la taille et les pivots des chevilles ne sont pas conservés.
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
calibration-autobone-unavailable_desc = La couche de compatibilité de la réécriture serveur (phase 1) peut signaler la disponibilité d'AutoBone, mais elle ne l'exécute pas. L'enregistrement de poses et l'optimisation complète multi-époques sont prévus pour la phase 2.
calibration-autobone-alternative = Mettez le squelette à l'échelle à partir de votre taille ou ajustez les mesures individuelles manuellement.
calibration-autobone-scaled = Proportions mises à l'échelle
calibration-autobone-readiness-title = État des trackers
calibration-autobone-intro = Si les genoux sont mal orientés, calibrez d’abord les fixations. Une taille incorrecte fausse les estimations.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Tous les trackers requis transmettent leurs données et sont prêts pour l'enregistrement.
calibration-autobone-readiness-not_ready = AutoBone nécessite un casque VR actif ou un tracker de tête (Pilote / OSC), un tracker de torse ainsi que des trackers pour les deux cuisses et les deux tibias. Les squelettes VMC sont exclus.
calibration-autobone-readiness-head_pos = Position de la tête
calibration-autobone-readiness-head_rot = Rotation de la tête
calibration-autobone-readiness-torso = Tracker de torse
calibration-autobone-readiness-legs = Cuisses et tibias
calibration-autobone-readiness-paused = Reprenez le suivi avant de démarrer AutoBone.
calibration-autobone-readiness-busy = Veuillez d'abord attendre la fin de la mesure de taille ou de l'étalonnage de montage.
calibration-autobone-preserve_height-label = Conserver la taille debout actuelle
calibration-autobone-preserve_height-desc = Maintient votre taille configurée fixe par défaut. Désactivez cette option pour laisser AutoBone estimer également votre taille lorsque les mouvements enregistrés la contraignent suffisamment.
calibration-autobone-guide-title = Étapes d'enregistrement (40 secondes)
calibration-autobone-guide-step_1 = 1. Tenez-vous droit et regardez devant vous pendant 4 secondes.
calibration-autobone-guide-step_2 = 2. Gardez les pieds à plat. Fléchissez doucement les genoux, tendez la main vers chaque genou à tour de rôle, puis refaites une flexion.
calibration-autobone-guide-step_3 = 3. Reprenez la position initiale et restez immobile jusqu’à la fin du décompte.
calibration-autobone-start = Démarrer l'enregistrement
calibration-autobone-recording-title = Enregistrement des mouvements
calibration-autobone-cue-timer = Encore { $seconds } s
calibration-autobone-recording-knees = Faites deux flexions sans forcer. Redressez-vous après chacune.
calibration-autobone-recording-left = Tournez-vous légèrement à gauche et tendez la main vers le genou gauche. Redressez-vous.
calibration-autobone-recording-right = Tournez-vous légèrement à droite et tendez la main vers le genou droit. Redressez-vous.
calibration-autobone-recording-lower = Si vous êtes à l’aise, descendez un peu plus les hanches, puis redressez-vous.
calibration-autobone-recording-repeat = Faites encore deux flexions douces. Gardez les talons au sol.
calibration-autobone-recording-return = Reprenez votre position initiale. Restez immobile même si vous terminez plus tôt.
calibration-autobone-recording-phase-startNeutral = Tenez-vous droit et regardez devant vous.
calibration-autobone-recording-phase-endNeutral = Revenez en posture neutre et restez immobile…
calibration-autobone-recording-timer = { $elapsed } / { $total } s
calibration-autobone-recording-frames = { $frames } trames synchronisées
calibration-autobone-recording-coverage = ΔY tête { $hmdCm } cm · Flexion du genou { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Terminer plus tôt
calibration-autobone-processing-title = Optimisation des proportions corporelles
calibration-autobone-processing-step = Itération { $step } / { $total } · RMS cheville { $rmsCm } cm
calibration-autobone-review-title = Vérifier les estimations AutoBone
calibration-autobone-review-weak = Certaines longueurs reposent sur des proportions types ou atteignent une limite. En cas d’écart, vérifiez la taille et les fixations, puis refaites l’enregistrement.
calibration-autobone-review-subtitle = Des pieds qui glissent moins indiquent un meilleur ajustement pour cet enregistrement. Vérifiez les longueurs avant de les appliquer. Votre profil reste inchangé.
calibration-autobone-review-contact = Les positions estimées des chevilles ont varié. Si vos pieds sont restés en place, vérifiez les nouvelles longueurs et appliquez-les. Si vous avez fait un pas, refaites l’enregistrement.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Glissement du pied en FK pure (cet enregistrement)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Décalage estimé de la cheville (modèle à hauteur de cheville fixe)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Couverture de l'enregistrement
calibration-autobone-metric-samples-value = { $usable } / { $total } trames · { $bands } segments de colonne
calibration-autobone-height-updated = Taille debout estimée : { $heightCm } cm (sera enregistrée lors de l'application).
calibration-autobone-height-fallback = La taille debout a été conservée telle quelle, car cet enregistrement ne contraignait pas suffisamment la hauteur des yeux.
calibration-autobone-support-dataDriven = Basé sur les données
calibration-autobone-support-bandCoupled = Couplé par segment
calibration-autobone-support-priorGuided = Guidé par a priori
calibration-autobone-support-clamped = Borné
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Appliquer les proportions
calibration-autobone-redo = Enregistrer à nouveau
calibration-autobone-discard = Ignorer
calibration-autobone-applied = Les proportions AutoBone ont été appliquées à votre profil.
calibration-autobone-retry = Réessayer
calibration-autobone-dismiss = Fermer
calibration-autobone-action_error = Impossible d'exécuter cette action AutoBone.
calibration-autobone-failure-title = AutoBone n'a pas pu terminer
calibration-autobone-failure-WorkerUnavailable = Le processus d'arrière-plan AutoBone est indisponible.
calibration-autobone-failure-MissingTrackers = Les trackers requis pour la tête, le torse ou les jambes ont cessé de transmettre pendant l'enregistrement.
calibration-autobone-failure-InterruptedByReset = L'enregistrement a été interrompu par une réinitialisation du squelette.
calibration-autobone-failure-InterruptedByPause = L'enregistrement a été interrompu car le suivi a été mis en pause.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone a été interrompu car les paramètres du profil ou les attributions ont changé.
calibration-autobone-failure-SourceChanged = Une ou plusieurs sources de trackers ont changé ou se sont reconnectées pendant l'enregistrement.
calibration-autobone-failure-HmdTrackingUnstable = Le suivi du casque a subi un saut inattendu ; vérifiez la stabilité du suivi et réessayez.
calibration-autobone-failure-InsufficientData = Nombre insuffisant de trames synchronisées capturées.
calibration-autobone-failure-InsufficientMovement = Mouvements d'accroupissement, de flexion des genoux ou du torse insuffisants.
calibration-autobone-failure-HighResidual = Les nouvelles longueurs n’ont pas assez amélioré l’ajustement du modèle à l’enregistrement. Vérifiez la taille indiquée et la fixation des sangles.
calibration-autobone-failure-FkRegression = D’après les calculs, les pieds glisseraient davantage avec les nouvelles longueurs. Vérifiez la taille indiquée et la fixation des sangles.
calibration-autobone-failure-InfeasibleBounds = La géométrie enregistrée est en conflit avec les limites physiques des os.
calibration-autobone-failure-NumericalFailure = L'optimisation a rencontré des valeurs numériques instables.
calibration-autobone-failure-Cancelled = L'étalonnage AutoBone a été annulé.
calibration-autobone-failure-WorkerFailed = Le processus d'arrière-plan AutoBone a échoué de manière inattendue.
calibration-mounting-blocker-full_reset = Tenez-vous droit, regardez droit devant vous et effectuez une réinitialisation complète avant de démarrer l'étalonnage du montage.
calibration-mounting-blocker-no_trackers = Connectez et attribuez au moins un tracker actif avant d'étalonner le montage.
calibration-mounting-blocker-positional_head = Le montage par pas nécessite un casque ou un tracker de tête avec suivi de position.
calibration-mounting-auto_hint = Démarrez le compte à rebours et maintenez la posture jusqu'à la fin.
calibration-mounting-fingers = Gardez les poignets droits et tendez les doigts dans le prolongement des avant-bras.
calibration-mounting-toes = Gardez les orteils à plat sur le sol, sans les recroqueviller.
glove_calibration-title = Étalonnage des gants
glove_calibration-prepare = Effectuez d’abord une réinitialisation complète, puis étalonnez le montage des trackers de doigts. Les deux étapes prennent en compte toutes les mains suivies.
glove_calibration-trackers = Connectez un tracker de poignet et au moins un tracker de doigt sur la même main. Vérifiez leur attribution et l’état du suivi.
glove_calibration-open-hint = 1 sur 2. Ouvrez les mains et tendez les doigts. Ne bougez plus jusqu’à la fin du compte à rebours.
glove_calibration-open = Capturer les mains ouvertes
glove_calibration-fist-hint = 2 sur 2. Serrez les poings jusqu’à la fin du compte à rebours. L’étalonnage sera alors enregistré.
glove_calibration-fist = Capturer les poings et enregistrer
glove_calibration-clear-hint = Effacer l’étalonnage des gants enregistré dans ce profil pour les deux mains ? Vous devrez capturer à nouveau les deux poses.
glove_calibration-clear = Effacer l’étalonnage
glove_calibration-cleared = Étalonnage des gants effacé.
glove_calibration-saved = Étalonnage des gants appliqué. Les trackers temporaires ne le conservent que pour cette session.
glove_calibration-recapture = Capturez à nouveau vos mains ouvertes. Utilisez les mêmes trackers pour les deux poses.
glove_calibration-bend = Vous n’avez pas assez plié les doigts. Serrez davantage les poings et réessayez.
calibration-mounting-front = De face
calibration-mounting-side = De profil
calibration-mounting-feet_detail = Gros plan sur les pieds
calibration-mounting-alignment = Regardez droit devant vous. Écartez les pieds de la largeur des hanches. Gardez le même écart entre les genoux et orientez-les dans le sens des orteils.
calibration-mounting-live = Votre posture
calibration-mounting-step_hint = Restez immobile face vers l'avant avant de commencer. Faites un pas droit devant, arrêtez-vous et ne bougez plus pendant le calcul de l'orientation de vos trackers.
calibration-mounting-step_start = Démarrer le montage par pas
calibration-mounting-step_canceled = Montage par pas annulé.
calibration-mounting-step_no_progress = Le montage par pas a été demandé. Aucune progression en direct n'a été signalée.
calibration-mounting-manual-no_orientation = Aucune orientation signalée
calibration-mounting-manual-hint = Utilisez les touches fléchées lorsqu'une direction est sélectionnée, ou saisissez un angle personnalisé.
calibration-mounting-manual-gamepad_hint = Utilisez les touches fléchées ou la croix directionnelle pour choisir une direction. Confirmez pour appliquer.
calibration-mounting-manual-custom_yaw = Lacet personnalisé (degrés)
calibration-mounting-manual-apply = Appliquer l'orientation
calibration-mounting-manual-keep = Garder cette orientation lors du calibrage par posture ou par pas
calibration-mounting-manual-fixed = Orientation fixe
calibration-mounting-manual-unfixed = Non fixe
calibration-mounting-manual-fixed_hint = Le calibrage par posture et par pas ignore ce capteur.
calibration-mounting-manual-unfixed_hint = Le calibrage par posture ou par pas peut mettre à jour cette orientation.
calibration-mounting-manual-assign_first = Assignez ce capteur à une partie du corps pour modifier son orientation.
calibration-mounting-manual-lock_current = Fixer l'orientation actuelle
calibration-mounting-manual-unlock = Libérer l'orientation fixe
calibration-mounting-manual-unavailable = Les modifications de l'orientation de montage sont indisponibles dans cette session.
calibration-mounting-manual-save_error = Impossible d'enregistrer l'orientation de montage.
calibration-mounting-select_error = Impossible de sélectionner la méthode de montage.
tracker-detail-unavailable = Le tracker n'est plus disponible
tracker-detail-hardware_radio = Matériel et radio
tracker-detail-voltage = Tension de la batterie
tracker-detail-charging = En charge
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Activez d'abord l'utilisation du magnétomètre dans les paramètres du tracker.
tracker-detail-save_offset = Enregistrer le décalage
tracker-detail-forget_unavailable = L'oubli des appareils Wi-Fi est indisponible.
tracker-detail-extra_unavailable = Les commandes supplémentaires du tracker sont indisponibles.
tracker-detail-info_error = Impossible de charger les informations du tracker.
tracker-detail-telemetry_error = Impossible de charger la télémétrie du tracker.
dongle-detail-unavailable = Le dongle n'est plus disponible
dongle-detail-save_name = Enregistrer le nom
dongle-detail-rename_unavailable = Le renommage de ce dongle est indisponible.
dongle-detail-info_error = Impossible de charger les informations du dongle.
dongle-detail-paired_unavailable = Les détails des trackers appairés sont indisponibles.
dongle-detail-telemetry_error = Impossible de charger la télémétrie du récepteur.
dongle-detail-tracker_details = Détails du tracker
firmware-update-title = Mise à jour du firmware
firmware-update-description = Mettez à jour les trackers compatibles par Wi-Fi ou USB. Gardez-les alimentés et connectés jusqu'à la fin de la mise à jour.
firmware-update-unavailable = Les mises à jour du firmware sont indisponibles sur cet hôte.
firmware-update-available = Mises à jour disponibles
firmware-update-checking = Recherche de versions compatibles pour les trackers connectés…
firmware-update-none = Aucune mise à jour compatible n'est disponible pour les trackers connectés.
firmware-update-local_file = Choisir un firmware local (.bin)…
firmware-update-local_selected = Image sélectionnée : { $name }
firmware-update-unknown_version = Version inconnue
firmware-update-version_change = { $current } vers { $available }
firmware-update-queue_selected = Mettre en file les mises à jour sélectionnées
firmware-update-queue_title = File de mise à jour
firmware-update-retry = Réessayer
firmware-transport-ota = ESP OTA (port TCP { $port })
firmware-transport-serial = Série ({ $port })
firmware-stage-queued = En file d'attente
firmware-stage-downloading = Téléchargement du firmware
firmware-stage-connecting = Connexion en cours
firmware-stage-authenticating = Authentification
firmware-stage-waiting-for-bootloader = En attente du bootloader
firmware-stage-uploading = Téléversement
firmware-stage-verifying = Vérification du firmware
firmware-stage-rebooting = Redémarrage du tracker
firmware-stage-provisioning = Configuration du Wi-Fi
firmware-stage-complete = Terminé
firmware-stage-failed = Échec
firmware-tool-intro = Compilez ou sélectionnez un firmware pour la carte et l'IMU de votre tracker, puis flashez-le via une connexion prise en charge.
firmware-tool-unavailable = La compilation et le flashage du firmware sont indisponibles sur cet hôte.
firmware-tool-step-configure = Configurer
firmware-tool-step-build = Compiler
firmware-tool-step-target = Choisir l'appareil
firmware-tool-step-flash = Flasher
firmware-tool-current = (actuel)
firmware-tool-board_imu = Carte et IMU
firmware-tool-loading_sources = Chargement des sources de firmware…
firmware-tool-reload_sources = Recharger les sources de firmware
firmware-tool-no_sources = Aucune source de firmware n'est disponible.
firmware-tool-choose_source = Choisir une source de firmware
firmware-tool-choose_board = Choisir votre carte
firmware-tool-choose_imu = Choisir un IMU
firmware-tool-build_button = Compiler le firmware
firmware-tool-select_local_bin = Sélectionner une image .bin locale…
firmware-tool-back_configure = Retour à la configuration
firmware-tool-retry_build = Réessayer la compilation
firmware-tool-choose_device = Choisir un appareil
firmware-tool-built_image = Image compilée : { $label }
firmware-tool-no_targets = Aucune cible compatible trouvée. Connectez votre carte par USB ou allumez un tracker compatible OTA.
firmware-tool-boot_button_hint = Passez la carte en mode bootloader à l'aide de son bouton Boot avant de flasher.
firmware-tool-unknown_board_hint = Le type de carte ne peut pas être détecté sur ce port. Vérifiez que la carte connectée correspond à l'image.
firmware-tool-wifi_after_flash = Configurer le Wi-Fi après le flashage
firmware-tool-wifi_usb_hint = Les identifiants sont envoyés au tracker par USB, et non au service de compilation.
firmware-tool-keep_powered = Maintenez l'appareil alimenté et connecté pendant le flashage.
firmware-tool-change_config = Modifier la configuration
firmware-tool-flash_wifi = Flasher par Wi-Fi
firmware-tool-flash_usb = Flasher par USB
firmware-tool-retry_flash = Réessayer le flashage
firmware-tool-build_another = Compiler une autre image

# Diagnostic charts

charts-history_window = Fenêtre d'historique
charts-now = Maintenant
charts-no_samples = Aucun échantillon dans cette fenêtre
charts-latest_samples = Derniers échantillons
charts-seconds_ago = il y a { $seconds } s
charts-telemetry_unavailable = La télémétrie en direct est indisponible
charts-telemetry_waiting = En attente de la télémétrie du tracker
charts-receiver_unavailable = La télémétrie du récepteur est indisponible
charts-receiver_waiting = En attente de la télémétrie du récepteur
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Gyroscope / magnétomètre
charts-radio_rssi_loss = RSSI radio / pertes
charts-min_max = Min/Max
charts-series_loss = Pertes
charts-column_gap = Écart
charts-packet_gaps = Écarts et pertes de paquets
charts-no_receiver_history = Aucun historique du récepteur
charts-no_gaps = Aucun écart observé dans cette fenêtre
charts-gaps_summary =
    { $count ->
    [one] { $count } écart dans cette fenêtre · Barres courtes : retardés · Barres hautes : perdus
    *[other] { $count } écarts dans cette fenêtre · Barres courtes : retardés · Barres hautes : perdus
    }
charts-packets_dropped =
    { $count ->
    [one] { $count } perdu
    *[other] { $count } perdus
    }
charts-no_confirmed_loss = aucune perte de paquets confirmée
charts-gap_timeline_label = Chronologie des écarts de paquets. Utilisez les touches fléchées pour inspecter les événements.
charts-observed_outage = interruption observée
tracker-detail-assign_error = Impossible de modifier l'assignation du tracker.
tracker-detail-mag_error = Impossible de modifier l'utilisation du magnétomètre.
tracker-detail-offset_error = Impossible d'enregistrer le décalage de l'os.
tracker-detail-forget_error = Impossible d'oublier le tracker Wi-Fi.
tracker-detail-mag_unsupported = Ce tracker ne dispose pas de magnétomètre.
dongle-detail-rename_error = Impossible de renommer le dongle.
calibration-mounting-calibrate_error = Impossible d'étalonner le montage.
calibration-mounting-full_reset_error = Impossible d'effectuer une réinitialisation complète.
calibration-mounting-countdown = Compte à rebours du montage
calibration-mounting-stand_upright_hint = Tenez-vous droit face à l'avant avant d'appuyer.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Rétablir par défaut
preview-enable_render = Activer le rendu
preview-hidden_click_to_enable = Cliquez pour réactiver l'aperçu 3D
tracker-rotation-raw = Rotation brute
tracker-rotation-output = Rotation de sortie
tracker-settings-model_preview-hide = Masquer
tracker-settings-model_preview-show = Afficher l'aperçu 3D
widget-skeleton_visualizer-pause = Pause
widget-skeleton_visualizer-resume = Reprendre
onboarding-assign_trackers-undo = Annuler
onboarding-assign_trackers-reset_confirm_count = Tous les trackers assignés ({ $count }) seront désassignés. Vous pourrez annuler cette action juste après.
onboarding-assign_trackers-reset_undone = Assignations précédentes restaurées.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Importer depuis SlimeVR
official-import-description = Importez les proportions du corps, les affectations et orientations des trackers, le réglage de la calibration continue et les sorties OSC/VMC. Pour SlimeVR v21 (autonome ou Steam), choisissez vrconfig.yml. Pour la v22 autonome, utilisez le dossier de configuration contenant global.json.
official-import-rescan = Réanalyser
official-import-choose_file = Choisir un fichier…
official-import-file_too_large = Le fichier de configuration sélectionné est trop volumineux pour être lu.…
official-import-mode-new_profile = Importer dans un nouveau profil
official-import-mode-new_profile_desc = Créer un profil importé distinct et basculer dessus au lieu d'écraser votre profil actif.
official-import-profile_name = Nom du nouveau profil
official-import-profile_name_placeholder = importé
official-import-detected_heading = Installations SlimeVR détectées
official-import-detected_scanning = Analyse des dossiers de configuration SlimeVR standard…
official-import-detected_empty = Aucun dossier de configuration SlimeVR n'a été détecté aux emplacements standard. Choisissez un fichier vrconfig.yml ou JSON v22, ou saisissez un chemin de dossier ci-dessous.
official-import-badge-classic = vrconfig.yml (format { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Importer
official-import-path_placeholder = Chemin vers vrconfig.yml ou le dossier de configuration SlimeVR v22…
official-import-import_path = Chemin d'importation
official-import-summary-height = Taille { $heightCm } cm ({ $bones ->
    [one] { $bones } os personnalisé
    *[other] { $bones } os personnalisés
    })
official-import-summary-bones_only =
    { $bones ->
    [one] { $bones } os personnalisé
    *[other] { $bones } os personnalisés
    }
official-import-summary-trackers = { $assigned }/{ $total } trackers assignés
official-import-result-title = Importé dans les paramètres « { $settingsProfile } » et le profil utilisateur « { $userProfile } »
official-import-serial-autoscroll = Défilement automatique
official-import-serial-copy = Copier
official-import-serial-copied = Copié
official-import-serial-set_wifi = Configurer le Wi-Fi…
official-import-serial-wifi_title = Configurer le Wi-Fi du tracker
official-import-serial-wifi_desc = Envoyez les identifiants du réseau Wi-Fi par port série USB au tracker ESP connecté.
official-import-serial-wifi_ssid = SSID du réseau
official-import-serial-wifi_password = Mot de passe

# First-close tray choice & desktop preferences
tray_first_close-title = Fermer { -app-name } ?
tray_first_close-description = Choisissez ce qui se passe lorsque vous fermez la fenêtre de { -app-name }. Vous pourrez modifier ce choix plus tard dans Paramètres → Comportement → Comportement à la fermeture.
tray_first_close-minimize = Réduire dans la zone de notification
tray_first_close-quit = Quitter { -app-name }
tray_first_close-remember = Mémoriser mon choix
settings-interface-behavior-close_behavior = Comportement à la fermeture
settings-interface-behavior-close_behavior-description = Choisissez ce qui se passe lorsque vous cliquez sur le bouton de fermeture de la fenêtre principale.
settings-interface-behavior-close_behavior-ask = Demander à chaque fois
settings-interface-behavior-close_behavior-minimize = Réduire dans la zone de notification
settings-interface-behavior-close_behavior-quit = Quitter directement
settings-sidebar-about = À propos
settings-sidebar-about_updates = À propos et mises à jour
settings-about-description = Détails du projet, mises à jour de l’application, métadonnées de compilation, clause de non-responsabilité et licences.
settings-about-project = Projet
settings-about-source = Code source de { -app-name }
settings-about-releases = Versions de l’application
settings-about-firmware = Micrologiciel SlimeNRF
settings-about-tracker_source = Code source du capteur
settings-about-receiver_source = Code source du récepteur
settings-about-firmware_releases = Versions du micrologiciel
settings-about-link_failed = Impossible d’ouvrir le lien. Copiez plutôt l’adresse.
settings-about-build_time = Date de compilation
settings-about-git_sha = Commit de compilation (SHA)
settings-about-disclaimer-title = Clause de non-responsabilité
settings-about-disclaimer-body = { -app-name } est une version tierce de SlimeVR Server, réécrite, modifiée et publiée sous un autre nom. Cette version n’est pas affiliée à SlimeVR, qui ne l’approuve pas et ne la prend pas en charge. SlimeVR n’est pas responsable des problèmes liés à cette version. Veuillez les signaler à ce projet. Tous les noms et marques appartiennent à leurs propriétaires respectifs.
settings-interface-behavior-gamepad_navigation = Navigation à la manette
settings-interface-behavior-gamepad_navigation-description = Autoriser les manettes connectées à naviguer dans l'interface de { -app-name }.
settings-sidebar-maintenance = Maintenance des modules
settings-maintenance-description = Gérez les pilotes SteamVR, les raccourcis des manettes et les outils de maintenance.
settings-maintenance-driver-title = Pilote SteamVR OpenVR
settings-maintenance-driver-update_failed_title = Échec de l’enregistrement du pilote SteamVR OpenVR
settings-maintenance-driver-update_running = Fermez SteamVR et sélectionnez « { firmware_tool-retry } » pour installer la version appropriée du pilote { -app-name }.
settings-maintenance-driver-update_missing = La configuration de SteamVR est introuvable. Lancez SteamVR une fois, puis fermez-le et sélectionnez « { firmware_tool-retry } » pour que { -app-name } puisse enregistrer le pilote.
settings-maintenance-driver-update_failed = { -app-name } n’a pas pu mettre à jour le pilote SteamVR.
settings-maintenance-driver-update_ignore = Ignorer
settings-maintenance-driver-update_ignore_hint = Si vous n’avez pas besoin de SteamVR pour le moment (par exemple avec un casque autonome via OSC), sélectionnez « { settings-maintenance-driver-update_ignore } » pour ignorer l’enregistrement du pilote. Vous pourrez l’enregistrer manuellement plus tard dans { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Gérez le pilote intégré { -bundled-driver-name } et basculez entre { -bundled-driver-name } et le pilote SlimeVR sans privilèges d'administrateur.
settings-maintenance-steamvr-runtime = Runtime SteamVR
settings-maintenance-driver-rust = Pilote intégré ({ -bundled-driver-name })
settings-maintenance-driver-official = Pilote SlimeVR
settings-maintenance-driver-conflict = Le pilote { -bundled-driver-name } et le pilote SlimeVR sont tous deux activés. Basculez vers un seul d'entre eux pour éviter les trackers virtuels en double.
settings-maintenance-driver-actions = Actions du pilote
settings-maintenance-driver-actions-description = Les modifications prennent effet après le redémarrage de SteamVR s'il est en cours d'exécution.
settings-maintenance-driver-register = Enregistrer et activer
settings-maintenance-driver-unregister = Désenregistrer
settings-maintenance-driver-registered = Enregistré
settings-maintenance-driver-version_bundled = Intégré v{ $version }
settings-maintenance-driver-version_mismatch = Enregistré v{ $registered } · Intégré v{ $bundled }
settings-maintenance-driver-register_only = Enregistrer
settings-maintenance-driver-flatpak = Le pilote est enregistré au démarrage pour Steam en installation native et pour Steam via Flatpak. Désenregistrez-le pour arrêter l'enregistrement automatique. Enregistrez-le à nouveau pour réactiver l'enregistrement automatique.
settings-maintenance-driver-possible_conflict = Le pilote { -bundled-driver-name } et le pilote SlimeVR sont tous deux enregistrés. N'en activez qu'un seul dans SteamVR pour éviter les trackers en double.
settings-maintenance-driver-switch_rust = Utiliser { -bundled-driver-name }
settings-maintenance-driver-switch_official = Passer à SlimeVR
settings-maintenance-state-running = En cours d'exécution
settings-maintenance-state-not_running = Non démarré
settings-maintenance-state-enabled = Activé
settings-maintenance-state-disabled = Désactivé
settings-maintenance-state-blocked = Bloqué
settings-maintenance-state-not_installed = Non installé
settings-maintenance-bindings-title = Raccourcis des manettes SteamVR
settings-maintenance-bindings-status = Service de raccourcis
settings-maintenance-bindings-autostart = Activer automatiquement au démarrage de SteamVR
settings-maintenance-bindings-autostart-description = Dans les liaisons des manettes de SteamVR, sélectionnez { -app-name } pour attribuer des boutons aux réinitialisations, à l’étalonnage de l’orientation et à la mise en pause de la capture.
settings-maintenance-bindings-actions = Diagnostic avancé
settings-maintenance-bindings-start = Démarrer
settings-maintenance-bindings-stop = Arrêter
settings-maintenance-bindings-restart = Redémarrer
settings-maintenance-bindings-disable = Désactiver
settings-maintenance-bindings-state-running = En cours d'exécution
settings-maintenance-bindings-state-waiting_for_steamvr = En attente de SteamVR
settings-maintenance-bindings-state-stopped = Arrêté
settings-maintenance-bindings-state-disabled = Désactivé
settings-maintenance-bindings-state-failed = Échec
settings-maintenance-bindings-retry-paused = Les tentatives automatiques ont cessé. Redémarrez le service de raccourcis ou SteamVR pour réessayer.
settings-maintenance-bindings-unresponsive = OpenVR ne répond pas. Si le problème persiste, redémarrez { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR n’est pas en cours d’exécution. Les raccourcis s’activeront automatiquement au démarrage de SteamVR.
settings-maintenance-bindings-feedback-steamvr_required = Pour activer les raccourcis manuellement, lancez d’abord SteamVR.
settings-maintenance-tools-title = Outils de maintenance système
settings-maintenance-tools-description = Les exceptions du pare-feu Windows et les pilotes USB-série ESP nécessitent des privilèges d'administrateur et s'exécutent dans une fenêtre de console visible distincte afin d'éviter une élévation silencieuse et les faux positifs d'antivirus.
settings-maintenance-tools-external = Outils externes
settings-maintenance-tools-external-description = Ouvrez la console d'outils interactive intégrée ou le dossier de l'application.
settings-maintenance-tools-open_script = Ouvrir la console d'outils
settings-maintenance-tools-open_app_dir = Ouvrir le dossier de l'application
settings-maintenance-backup-title = Sauvegarde et restauration
settings-maintenance-backup-mobile_title = Sauvegarde de configuration
settings-maintenance-backup-description = Exportez vos profils, affectations de trackers et paramètres dans une archive .zip portable, ou restaurez une sauvegarde précédente.
settings-maintenance-backup-mobile_description = Restaurez vos profils, affectations de trackers et paramètres depuis une sauvegarde .zip portable créée sur ordinateur.
settings-maintenance-backup-include_media = Inclure les modèles VRM et sons personnalisés
settings-maintenance-backup-include_media-description = Ajoute les avatars VRM enregistrés et les fichiers audio personnalisés à l’archive de sauvegarde (augmente la taille du fichier).
settings-maintenance-backup-actions = Archive de configuration
settings-maintenance-backup-actions-description = La restauration d’une sauvegarde enregistre d’abord automatiquement une copie de sécurité de vos paramètres actuels.
settings-maintenance-backup-export = Exporter la sauvegarde (.zip)
settings-maintenance-backup-import = Importer une sauvegarde (.zip)
settings-maintenance-backup-save_title = Exporter la sauvegarde de configuration
settings-maintenance-backup-open_title = Importer une sauvegarde de configuration
settings-maintenance-backup-filter = Sauvegarde de configuration (.zip)
settings-maintenance-backup-too_large = La sauvegarde sélectionnée dépasse la limite de { $maxMb } Mo.
settings-maintenance-backup-exported = { $files } fichier(s) exporté(s) vers { $path }.
settings-maintenance-backup-exported_count = Sauvegarde de configuration exportée ({ $files } fichier(s)).
settings-maintenance-backup-import-confirm_title = Restaurer la sauvegarde de configuration ?
settings-maintenance-backup-import-confirm_body = Cette sauvegarde a été créée le { $date } ({ -app-name } { $version }) et contient { $files } fichier(s) ({ $media } fichier(s) multimédia). Les paramètres actuels seront automatiquement sauvegardés avant la restauration.
settings-maintenance-backup-import-confirm_action = Restaurer la sauvegarde
settings-maintenance-backup-import-cancel = Annuler
settings-maintenance-backup-imported = { $files } fichier(s) restauré(s) depuis la sauvegarde. Une copie de sécurité de vos anciens paramètres a été enregistrée automatiquement.
settings-maintenance-backup-imported_partial = { $files } fichier(s) restauré(s) depuis la sauvegarde, mais certaines entrées du stockage local de l’application n’ont pas pu être restaurées : { $error }. Une copie de sécurité de vos anciens paramètres a été enregistrée automatiquement.
settings-maintenance-unregister_all-title = Désinscrire toutes les intégrations système
settings-maintenance-unregister_all-description = Prépare cette installation à la suppression en désinscrivant le pilote SteamVR, en désactivant le lancement automatique avec SteamVR, en désactivant le lancement à la connexion et en nettoyant les fichiers pont Flatpak lorsque c’est sûr. Vos calibrations, profils et données utilisateur ne sont jamais supprimés.
settings-maintenance-unregister_all-description_login_only = Prépare cette installation à la suppression en désactivant le lancement à la connexion. Vos calibrations, profils et données utilisateur ne sont jamais supprimés.
settings-maintenance-unregister_all-field = Nettoyage avant désinstallation
settings-maintenance-unregister_all-field-description = Supprime les inscriptions système et SteamVR tout en conservant intactes toutes vos données personnelles et profils.
settings-maintenance-unregister_all-action = Désinscrire toutes les intégrations
settings-maintenance-unregister_all-confirm_title = Désinscrire toutes les intégrations système ?
settings-maintenance-unregister_all-confirm_body = Ceci désinscrira le pilote OpenVR SteamVR, désactivera Démarrer avec SteamVR et Lancer à la connexion, et supprimera les dossiers pont Flatpak lorsque SteamVR est fermé. Vos profils utilisateur, calibrations et données personnelles restent intacts.
settings-maintenance-unregister_all-confirm_body_login_only = Ceci désactivera Lancer à la connexion. Vos profils utilisateur, calibrations et données personnelles restent intacts.
settings-maintenance-unregister_all-confirm_action = Tout désinscrire
settings-maintenance-unregister_all-success = Toutes les intégrations système ont été désinscrites. Vos profils, calibrations et données personnelles n’ont pas été modifiés.
settings-maintenance-unregister_all-partial = Certaines intégrations système n’ont pas pu être désinscrites : { $details }. Les autres étapes ont réussi et vos données personnelles n’ont pas été modifiées.
settings-maintenance-unregister_all-failed = Impossible de désinscrire les intégrations système : { $details }. Vos profils, calibrations et données personnelles n’ont pas été modifiés.
settings-maintenance-unregister_all-step-driver = Pilote SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = Démarrer avec SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Lancer à la connexion
settings-shortcuts-registration_failed = Un ou plusieurs raccourcis globaux n'ont pas pu être enregistrés par le système.
settings-interface-behavior-start_with_steamvr = Démarrer avec SteamVR
settings-interface-behavior-start_with_steamvr-description = Enregistrer { -app-name } en tant qu'application de superposition au démarrage de SteamVR afin qu'elle se lance automatiquement avec SteamVR.
settings-interface-behavior-close_with_steamvr = Fermer avec SteamVR
settings-interface-behavior-close_with_steamvr-description = Quitter automatiquement { -app-name } après la fermeture de SteamVR au cours d'une session.
settings-interface-behavior-steamvr_overlay = Application de superposition SteamVR
settings-interface-behavior-steamvr_overlay-description = Le tableau de bord SteamVR affiche la fenêtre de { -app-name } telle qu’elle apparaît sur le bureau.
settings-interface-behavior-steamvr_tracker_alerts = Alertes de déconnexion des capteurs
settings-interface-behavior-steamvr_tracker_alerts-description = Afficher une alerte en VR lorsqu’un capteur se déconnecte ou se reconnecte.
settings-interface-behavior-steamvr_hid_tracker_alerts = Inclure les capteurs HID
settings-interface-behavior-steamvr_low_battery_alerts = Alertes de batterie faible des capteurs
settings-interface-behavior-steamvr_calibration_guide = Guide de calibration en VR
settings-interface-behavior-steamvr_calibration_guide-description = Affiche les instructions de calibration dans le casque. Vous pouvez lancer la calibration depuis le bureau même si la superposition est désactivée.

## Windows installer
installer-group-steamvr = Intégration SteamVR :
installer-group-system = Options système (droits administrateur requis pour le pare-feu et l’ESP) :
installer-task-steamvr_keep = Conserver le pilote SteamVR existant inchangé (sans risque pendant l'exécution de la VR)
installer-task-steamvr_install = Installer / mettre à jour et activer le pilote { -bundled-driver-name } (désactive le pilote SlimeVR s'il est présent)
installer-task-firewall = Ajouter / mettre à jour les exceptions du Pare-feu Windows
installer-task-esp = Installer les pilotes USB pour ESP (capteurs Wi-Fi uniquement, inutiles avec un récepteur)
installer-uninstall-title = Désinstaller { -app-name }
installer-uninstall-desc = Choisissez les éléments supplémentaires à supprimer lors de la désinstallation de { -app-name }. Vos paramètres et données de calibration sont conservés par défaut.
installer-uninstall-purge-label = Supprimer tous les paramètres personnels et les données de l'application
installer-uninstall-purge-hint = Supprime les profils de calibration, les proportions corporelles, les modèles VRM, les extensions installées et les données locales dans :
installer-uninstall-firewall-label = Supprimer les règles du pare-feu Windows de { -app-name }
installer-uninstall-firewall-hint = Nécessite une confirmation administrateur. Refuser l'invite n'annulera pas la désinstallation.
installer-uninstall-continue = Désinstaller
installer-uninstall-purge-confirm = Voulez-vous vraiment supprimer définitivement tous les paramètres, profils de calibration, proportions corporelles, modèles VRM et extensions de { -app-name } ? Cette action est irréversible.

## Upstream parity & quality additions
settings-serial-clear_pairing = Effacer l'appairage
settings-serial-clear_pairing-confirm = Effacer l'appairage sur { $tracker } ?
settings-serial-clear_pairing-loss = Les liaisons des capteurs appairés enregistrées sur cet appareil seront effacées.
home-sort-label = Trier les capteurs
home-sort-default = Par défaut (par appareil)
home-sort-body_part = Partie du corps
home-sort-asc = Croissant
home-sort-desc = Décroissant
tracker-warmup-label = Stabilité thermique
tracker-warmup-startup_hold-short = Restez immobile ({ $secs }s)
tracker-warmup-startup_hold-detail = Gardez le capteur immobile encore { $secs } secondes pour laisser le biais du gyroscope se stabiliser au démarrage.
tracker-warmup-cold_start-short = Démarrage à froid
tracker-warmup-cold_start-detail = Démarrage à froid détecté. Éteignez le capteur, laissez-le revenir à température ambiante puis rallumez-le.
tracker-warmup-warming_up-short = Préchauffage ({ $mins }m)
tracker-warmup-warming_up-detail = Stabilité thermique non encore confirmée (en marche depuis { $mins } min). Informatif uniquement ; le calibrage n'attend pas cela.
tracker-warmup-stable-short = Température stable
tracker-warmup-stable-detail = La température de l'IMU s'est stabilisée (variation < 0,5 °C). Informatif uniquement.
settings-osc-vmc-avatar-add = Ajouter un VRM
settings-osc-vmc-avatar-remove = Supprimer { $name }
settings-interface-appearance-date_format = Format de date
settings-interface-appearance-date_format-description = Contrôle l'affichage des dates dans les journaux, les infos À propos et les dates de compilation du micrologiciel.
settings-interface-appearance-date_format-auto = Automatique ({ $sample })
settings-interface-sounds-custom_title = Sons de retour personnalisés
settings-interface-sounds-custom_description = Choisissez des fichiers audio personnalisés (WAV, OGG, FLAC ou MP3) pour chaque signal sonore.
settings-interface-sounds-default = Son par défaut intégré
settings-interface-sounds-choose = Choisir
settings-interface-sounds-preview = Aperçu sonore
settings-interface-sounds-reset = Réinitialiser
settings-interface-sounds-slot-full_reset = Réinitialisation complète
settings-interface-sounds-slot-yaw_reset = Réinitialisation horizontale
settings-interface-sounds-slot-mounting_reset = Réinitialisation de l'alignement
settings-interface-sounds-slot-countdown = Tic de compte à rebours
settings-interface-sounds-slot-tracking_pause = Mettre le suivi en pause
settings-interface-sounds-slot-tracking_play = Reprendre le suivi
settings-interface-sounds-slot-mew = Carillon de réinitialisation
tracker-status-fallback = Repli
tracker-detail-drift_rate = Taux de dérive de lacet
tracker-detail-mounting_axis_offset = Décalage d'axe de fixation
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Conserver le routage du torse et des jambes après déconnexion
settings-routing-fallback-description = Maintient les sorties SteamVR et VRChat OSC actives pour les chaînes du torse et des jambes tant que des capteurs frères restent actifs ; désactivé pour les bras/coudes afin de laisser l'IK du jeu gérer.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Lissage adaptatif à la vitesse
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Réduit le retard de lissage lors des mouvements rapides tout en conservant un filtrage fluide à faible vitesse ou à l'arrêt.
settings-continuous_calibration-pause_not_upright-label = Mettre en pause le centrage hors position debout/assise
settings-continuous_calibration-pause_not_upright-description = Garde le verrouillage au repos actif, mais met en pause le centrage dynamique du lacet à genoux ou allongé.
settings-sidebar-diagnostics = Diagnostic de connexion
settings-diagnostics-description = État de connexion en direct, débits de télémétrie, perte de paquets, dérive de lacet et événements de déconnexion ou de blocage pour la session en cours.
settings-diagnostics-summary-title = Résumé de la session
settings-diagnostics-uptime = Durée de la session
settings-diagnostics-active = Trackers actifs
settings-diagnostics-fallback = Repli actif
settings-diagnostics-drops = Coupures & anomalies
settings-diagnostics-trackers-title = État de connexion des trackers
settings-diagnostics-trackers-empty = Aucun tracker détecté dans cette session pour le moment.
settings-diagnostics-unavailable = Le diagnostic de connexion n'est pas disponible depuis l'hôte actuel.
settings-diagnostics-frozen = Figé
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Perte { $value }
settings-diagnostics-tracker-drops = { $count } coupures
settings-diagnostics-events-title = Événements de connexion de la session
settings-diagnostics-events-count = Affichage des { $count } derniers événements
settings-diagnostics-events-empty = Aucune déconnexion, expiration ni rotation figée enregistrée dans cette session.
settings-diagnostics-clear_events = Effacer les événements
settings-diagnostics-reason-disconnected = Déconnecté
settings-diagnostics-reason-timed_out = Délai dépassé
settings-diagnostics-reason-error = Erreur
settings-diagnostics-reason-occluded = Occulté
settings-diagnostics-reason-frozen = Rotation figée
settings-diagnostics-reason-reconnected = Reconnecté
settings-about-licenses-title = Licences open source
settings-about-licenses-description = Consultez les licences de ce projet, les mentions de SlimeVR-Server en amont, les polices intégrées et le SDK OpenVR.
settings-about-licenses-show = Afficher les licences
settings-about-licenses-group-project = Ce projet
settings-about-licenses-group-upstream = Amont et tiers
settings-about-licenses-copy = Copier
settings-about-licenses-copied = Copié
settings-about-licenses-close = Fermer
settings-interface-appearance-fallback_font = Polices de secours personnalisées
settings-interface-appearance-fallback_font-description = Familles de polices séparées par des virgules ajoutées après la police principale pour les glyphes manquants. Laissez vide par défaut.
settings-interface-appearance-fallback_font-placeholder = ex. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Règles udev USB / HID Linux non détectées
linux_udev-banner-description = Les récepteurs SlimeNRF et les trackers USB peuvent ne pas s’ouvrir sans règles udev dans /etc/udev/rules.d.
linux_udev-banner-show_steps = Commande d’installation
linux_udev-banner-hide_steps = Masquer la commande
linux_udev-banner-dismiss = Ignorer
settings-section-prev = Section de paramètres précédente
settings-section-next = Section de paramètres suivante
settings-pull_next-hint = Tirez vers le haut pour passer à { $section }
settings-pull_next-release = Relâchez pour passer à { $section }
settings-pull_prev-hint = Tirez vers le bas pour passer à { $section }
settings-scroll_prev-hint = Continuez de défiler vers le haut pour passer à { $section }
settings-scroll_next-hint = Continuez de défiler vers le bas pour passer à { $section }
android-notification-connected = Traqueurs connectés : { $count }
android-notification-idle = Aucun traqueur connecté · actif en arrière-plan
android-notification-exit = Quitter
android-notification-permission-title = Autorisation de notification en arrière-plan
android-notification-permission-desc = Autorisez les notifications afin qu'Android affiche le nombre de traqueurs connectés et un bouton Quitter lorsque { -app-name } tourne en arrière-plan.
android-notification-permission-status-granted = Autorisé
android-notification-permission-status-default = Non autorisé
android-notification-permission-status-denied = Bloqué
android-notification-permission-request = Autoriser les notifications
android-notification-permission-open_settings = Ouvrir les paramètres de l'application
tracker-status-ok-resting = OK (Au repos)
tracker-status-ok-entering_sleep = OK (Mise en veille)
tracker-status-ok-calibrating = OK (Calibration)
tracker-firmware-section-title = État du firmware
tracker-firmware-tracker_rest = Repos du tracker
tracker-firmware-fusion_rest = Repos fusion
tracker-firmware-power = Alimentation
tracker-firmware-calibration = Calibration
tracker-firmware-rest-rest = Au repos
tracker-firmware-rest-not_rest = En mouvement
tracker-firmware-rest-unknown = Inconnu
tracker-firmware-fusion_rest-rest_detected = Repos
tracker-firmware-fusion_rest-not_rest_detected = Actif
tracker-firmware-fusion_rest-unknown = Inconnu
tracker-firmware-fusion_rest-unavailable = Indisponible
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
tracker-firmware-cal-outcome-success = Réussi
tracker-firmware-cal-outcome-failed = Échec
tracker-firmware-cal-outcome-cancelled = Annulé
tracker-firmware-cal-outcome-skipped = Ignoré
tracker-firmware-cal-outcome-unknown = Inconnu
charts-avg = Avg
charts-radio_window = Radio history window
common-unavailable = Unavailable
settings-continuous_calibration-bypass-label = Suspendre les corrections
settings-continuous_calibration-bypass-description = Suspendez les corrections pour comparer les postures avec et sans correction. Les corrections enregistrées restent inchangées.
settings-continuous_calibration-status-badge-bypassed = Suspendue
settings-continuous_calibration-status-text-bypassed = Vous voyez la posture sans correction. Les corrections enregistrées restent inchangées.
settings-continuous_calibration-tracker-bypassed = Suspendue
tracker-continuous_calibration-bypassed = Calibration continue suspendue
home-continuous_calibration_bypassed_banner = La calibration continue est suspendue. Ouvrez ses paramètres.
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Décalages en jeu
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
game-offsets-description = Si cette option est activée, les réglages prennent effet immédiatement dans le jeu. Annulez ou quittez la page pour rétablir les valeurs enregistrées.
game-offsets-enabled = Utiliser les décalages en jeu
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Modifier les décalages en jeu
game-offsets-hip = Hanche
game-offsets-chest = Torse
game-offsets-knee = Genoux
game-offsets-elbow = Coudes
game-offsets-foot = Pieds
game-offsets-link = Lier les deux côtés
game-offsets-up = Haut / bas
game-offsets-forward = Avant / arrière
game-offsets-knee-hint = Une valeur verticale positive rapproche le point de la hanche. Les deux axes tournent avec la cuisse.
game-offsets-elbow-hint = Une valeur verticale positive rapproche le point de l’épaule. Les deux axes tournent avec le bras.
game-offsets-foot-hint = Partez de l’extrémité du segment du pied. Les valeurs positives déplacent le point vers le haut ou vers les orteils.
game-offsets-torso-hint = Les valeurs positives déplacent le point vers le haut ou l’avant du torse.
game-offsets-reset = Réinitialiser ce point
game-offsets-reset-pair = Réinitialiser les deux côtés
game-offsets-apply = Enregistrer les décalages
game-offsets-original = Origine
game-offsets-draft = Aperçu
game-offsets-live = En direct
game-offsets-front = De face
game-offsets-side = De profil
game-offsets-lift = Genou levé
game-offsets-example = Exemple de pose
game-offsets-detail = Gros plan
game-offsets-unrouted = Aucune sortie de jeu pour ce point
game-offsets-invalid = Saisissez une valeur entre −{ $cm } et +{ $cm } cm.
game-offsets-failed = Impossible d’appliquer les décalages. Réessayez.
game-offsets-unavailable = Connectez-vous au serveur de suivi pour modifier les décalages.
game-offsets-saved = Décalages enregistrés. Activez-les pour les utiliser en jeu.
game-offsets-recalibrate = Position modifiée. Recalibrez le suivi du corps entier dans votre jeu.
game-offsets-dirty = Modifications non enregistrées
game-offsets-pick = Sélectionnez un point du squelette ou utilisez les boutons ci-dessus.
game-offsets-proportions-enabled = Proportions en jeu
game-offsets-points-enabled = Décalages des points d’ancrage
game-offsets-chain = Squelette en jeu
game-offsets-arm = Proportions des bras
game-offsets-arm-length = Longueur totale du bras
game-offsets-elbow-shift = Position du coude
game-offsets-arm-hint = Pour le mode Height de VRChat. Une valeur positive raccourcit le bras entre l’épaule et le coude et allonge d’autant l’avant-bras. Le poignet reste en place.
game-offsets-arm-saved = Valeur enregistrée : { $percent } %
game-offsets-arm-reset = Réinitialiser les proportions des bras
game-offsets-leg = Proportions des jambes
game-offsets-knee-shift = Hauteur du genou
game-offsets-hip-anchor = Repère des hanches
game-offsets-hip-anchor-desc = 0 % Milieu entre les hanches, 50 % Bassin, 100 % Bas du dos. Au-delà de 50 %, le tracker suit en partie la rotation du bas du dos.
game-offsets-hip-anchor-legs = Milieu entre les hanches
game-offsets-hip-anchor-pelvis = Bassin
game-offsets-hip-anchor-waist = Bas du dos
game-offsets-hip-anchor-custom = Personnalisé
game-offsets-hip-position = Position du repère des hanches
game-offsets-chest-anchor = Repère du torse
game-offsets-chest-anchor-desc = Choisissez la position du tracker du torse, puis ajustez sa rotation séparément.
game-offsets-chest-anchor-upper = Haut du torse
game-offsets-chest-anchor-center = Centre du torse
game-offsets-chest-anchor-lower = Bas du torse
game-offsets-chest-rotation = Poids de la rotation du bas du torse
game-offsets-chest-rotation-desc = À 0 %, le tracker suit la rotation du haut du torse. À 100 %, il suit celle du bas.
game-offsets-ankle-mode = Mode de décalage de la cheville
game-offsets-ankle-mode-desc = Par défaut, le décalage suit le tibia. Si vous déplacez uniquement le tracker, le décalage suit le pied sans changer la position du genou ni la longueur de la jambe.
game-offsets-ankle-mode-skeleton = Ajuster le squelette en jeu
game-offsets-ankle-mode-tracker = Déplacer seulement le tracker du pied
game-offsets-ankle-height = Hauteur de la cheville
game-offsets-ankle-shift = Cheville avant / arrière
game-offsets-leg-length = Longueur totale de la jambe
game-offsets-leg-hint = Le torse compense la longueur des jambes pour garder la hauteur des yeux inchangée en position debout. Abaisser la hauteur du genou (−) correspond aux avatars aux cuisses plus longues et tibias plus courts (relever + fait l’inverse) : le genou se déplace pied posé, et le genou comme le pied libre se déplacent jambe pliée ou levée. Les valeurs positives décalent la cheville vers le haut ou vers l’avant.
game-offsets-torso = Proportions du tronc
game-offsets-torso-length = Longueur du torse
game-offsets-chest-shift = Longueur du thorax
game-offsets-shoulder-width = Largeur des épaules
game-offsets-hip-width = Largeur des hanches
game-offsets-chest-shift-hint = La longueur du torse met à l’échelle le haut du corps indépendamment de la longueur des jambes, en déplaçant ensemble la hanche, les genoux et les chevilles sans forcer la flexion des genoux. Une valeur positive de longueur du thorax allonge le thorax et raccourcit d’autant la zone de la taille.
game-offsets-torso-reset = Réinitialiser les proportions du tronc
game-offsets-general = Proportions générales
game-offsets-avatar = Proportions de cet avatar
game-offsets-avatar-save = Enregistrer pour cet avatar
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Aucun avatar reconnu. Les proportions générales s’appliquent.
game-offsets-clear-avatar = Réinitialiser la reconnaissance
game-offsets-clear-hint = Les profils enregistrés sont conservés. { -app-name } continue de détecter les changements d’avatar.
game-offsets-discarded = L’avatar ou le profil a changé. Les modifications non enregistrées ont été annulées.
game-offsets-edit-general = Modifier les proportions générales
game-offsets-override-kept = Après l’enregistrement, cet avatar conservera ses propres proportions.
game-offsets-profiles = Profils d’avatar enregistrés
game-offsets-empty-profiles = Aucun profil d’avatar enregistré.
game-offsets-copy = Copier les proportions dans le brouillon
game-offsets-save-all = Enregistrer le profil d’avatar et les modifications communes
game-offsets-shared-dirty = Modifications non enregistrées pour tous les avatars
game-offsets-modes = Derniers réglages enregistrés dans VRChat
game-offsets-reread = Relire les réglages
game-offsets-modes-hint = Le mode Height ajuste la taille de l’avatar à la vôtre. Seul le mode Lock Both tient compte de la position du thorax en plus de sa rotation.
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
game-offsets-shared = Les interrupteurs des calques et la position des trackers des pieds sont communs à tous les avatars. Par défaut, les décalages des points d’ancrage le sont aussi.
game-offsets-avatar-points = Points d’ancrage propres à cet avatar
game-offsets-avatar-points-desc = Enregistrez les décalages pour cet avatar uniquement. Désactivez cette option pour rétablir les décalages communs.
game-offsets-leg-reset = Réinitialiser les proportions des jambes
game-offsets-leg-adjusted = { $side } : Genou ajusté
game-offsets-leg-fallback = { $side } : Impossible de placer le genou. Sa position d’origine est conservée.
game-offsets-bend = Bras pliés
game-offsets-reach = Bras tendus
game-offsets-arm-missing = { $side } : Le poignet n’est pas suivi. Le coude garde sa position d’origine.
game-offsets-arm-ambiguous = { $side } : La direction du coude est incertaine. Le coude garde sa position d’origine.
game-offsets-arm-gap = { $side } : Le poignet est à { $cm } cm hors de portée du bras dans le jeu. Le coude a été ajusté jusqu’à sa limite.
game-offsets-arm-adjusted = { $side } : Coude ajusté
body-check-title = Vérifier le squelette en VR
body-check-stop = Arrêter la vérification en VR
body-check-joint = Mesures des articulations
body-check-mount = Position du capteur
body-check-controller = Manette de mesure
body-check-knee = Genou · { $side }
body-check-ankle = Cheville · { $side }
body-check-elbow = Coude · { $side }
body-check-wrist = Poignet · { $side }
body-check-hip = Hanche · { $side }
body-check-tip = Point de contact (cm)
body-check-axes = Depuis l’origine de la manette, +X pointe vers la droite, +Y vers le haut et +Z vers l’arrière. Alignez le point blanc sur le point de contact.
body-check-how = Fermez le tableau de bord. Placez le point blanc sur l’articulation ou le capteur, puis appuyez sur la gâchette de cette manette. Rouvrez le tableau de bord pour voir la mesure.
body-check-colors = Les lignes cyan représentent votre squelette. Les points ambrés indiquent les positions estimées des capteurs et les points verts, les positions mesurées.
body-check-live = En direct
body-check-mark = Dernière mesure
body-check-values = Sonde { $probe } cm · Cible { $target } cm · Écart { $delta } cm
body-check-save = Enregistrer la position du capteur
body-check-clear = Utiliser la position estimée
body-check-saved = Position mesurée en cours d’utilisation
body-check-unavailable = Utilisez le paquet pour Windows ou Linux avec le pilote SteamVR activé.
body-check-waiting = En attente de la superposition SteamVR. Lancez SteamVR et connectez le pilote.
body-check-head = En attente du suivi du casque. Reprenez le suivi et vérifiez le pilote SteamVR.
body-check-hand = Placez la manette sélectionnée dans le champ de vision.
body-check-tracker = Connectez un capteur, attribuez-le à ce segment et terminez la réinitialisation.
body-check-busy = Terminez le calibrage pour reprendre la vérification en VR.
body-check-error = Échec de la mesure. Vérifiez le capteur sélectionné et réessayez.
body-check-physical = Squelette physique (cyan)
body-check-game = Squelette en jeu (tirets roses)
body-check-bindings = Points d’ancrage (carrés jaunes)
body-check-length-help = Utilisez la même manette et le même point de contact. Marquez les deux extrémités d’un segment de membre du même côté du corps. Pour la largeur, marquez les deux épaules ou les deux articulations de la hanche. Pour la longueur du torse, marquez le haut de la poitrine supérieure et le bas du bassin (Hanche).
body-check-repeat-help = Mesurez chaque point au moins 3 fois pour vérifier la cohérence des mesures. Seules les 5 dernières mesures de chaque point sont prises en compte. Les mesures se font toujours sur le squelette physique.
body-check-single = Mesure unique
body-check-repeat = Mesure répétée
body-check-stable = Stable
body-check-unstable = Incohérent
body-check-stats = Minimum de mesures par point : { $count } · Étendue maximale : { $spread }
body-check-difference = Écart entre les deux côtés : { $delta }
body-check-preview = Aperçu des proportions en VR
body-check-preview-help = Le squelette proposé en rose se superpose à votre squelette actuel en cyan. Désactivez l’aperçu pour rétablir les réglages du squelette en jeu et des points d’ancrage.
body-check-marked = Articulations marquées : { $joints }
body-check-remeasure = Vérifiez les repères des deux articulations et reprenez la mesure.
body-check-reset = Effacer les repères
body-check-confirm = Appliquer les modifications proposées. Les longueurs des membres s’appliquent aux deux côtés.
body-check-apply = Appliquer les proportions
body-check-applied = Proportions du corps mises à jour.
body-check-active = Vérification VR active
body-check-panel-tab = Vérification VR
body-check-preview-tab = Aperçu 3D
body-check-open-panel = Afficher le panneau
body-check-hide-panel = Masquer le panneau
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
settings-about-updates-title = Mises à jour de l’application
settings-about-updates-description = Rechercher de nouvelles versions de { -app-name } sans interrompre le suivi.
settings-about-updates-running = Version en cours d’utilisation : { $version }
settings-about-updates-channel = Canal d’abonnement
settings-about-updates-channel-stable = Stable
settings-about-updates-channel-beta = Bêta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Passer à { $version }
settings-about-updates-keep = Garder la version actuelle
settings-about-updates-switch_install = Changer et redémarrer
settings-about-updates-switch_hint = Votre abonnement au canal { $channel } reste actif dans les deux cas.
settings-about-updates-switch_backup = Les anciennes versions risquent de ne pas lire vos paramètres. Avant le changement, { -app-name } sauvegarde les paramètres et les profils dans channel-backups/.
settings-about-updates-channel-deferred = Le changement de canal s’appliquera après la fin de la mise à jour en cours.
settings-about-updates-auto_check = Rechercher les mises à jour au démarrage
settings-about-updates-auto_check-description = Rechercher les mises à jour au démarrage et afficher une alerte lorsqu'une nouvelle version est disponible.
settings-about-updates-distribution = Type d’installation
settings-about-updates-distribution-windows_installed = Installateur Windows
settings-about-updates-distribution-standalone = Archive portable
settings-about-updates-distribution-standalone_mixed = Dossier portable avec fichiers utilisateur
settings-about-updates-distribution-standalone_readonly = Emplacement portable non accessible en écriture
settings-about-updates-distribution-managed = Gestionnaire de paquets ({ $format })
settings-about-updates-managed-system = Système
settings-about-updates-distribution-mobile = Paquet d’application mobile
settings-about-updates-distribution-development = Version de développement
settings-about-updates-distribution-unknown = Installation manuelle
settings-about-updates-check = Vérifier les mises à jour
settings-about-updates-checking = Recherche de mises à jour…
settings-about-updates-status-unavailable = La vérification automatique des mises à jour n’est pas activée dans cette version.
settings-about-updates-status-up_to_date = Vous utilisez la dernière version sur le canal { $channel }.
settings-about-updates-status-no_platform = La version { $version } est disponible sur { $channel }, mais aucun paquet n’est encore proposé pour cette plateforme.
settings-about-updates-status-unpublished = Votre abonnement au canal { $channel } est actif. Aucune version n’y a encore été publiée.
settings-about-updates-status-older = Vous utilisez la version { $current }. Le canal { $channel } propose la version { $version }. Sauvegardez d’abord vos paramètres. Les versions antérieures risquent de ne pas pouvoir les lire.
settings-about-updates-status-available = La version { $version } est disponible sur le canal { $channel }.
settings-about-updates-status-downloading = Téléchargement de { $version }…
settings-about-updates-status-ready = La version { $version } est vérifiée et prête à être installée.
settings-about-updates-status-installing = Préparation de l’installation de { $version } et du redémarrage…
settings-about-updates-status-failed = Échec de la mise à jour : { $reason }
settings-about-updates-notes_title = Notes de version
settings-about-updates-notes_empty = Aucune note de version n’a été incluse pour cette publication.
settings-about-updates-download = Télécharger la mise à jour
settings-about-updates-cancel = Annuler le téléchargement
settings-about-updates-retry = Réessayer
settings-about-updates-install_restart = Mettre à jour et redémarrer
settings-about-updates-open_download = Ouvrir la page de la version
settings-about-updates-wait = Attendre la prochaine mise à jour
settings-about-updates-switch_download = Télécharger pour changer de version
settings-about-updates-android_older = Android peut bloquer cette installation. Gardez l’application installée et attendez une version compatible.
settings-about-updates-portable_older = Décompressez l’archive dans un nouveau dossier.
settings-about-updates-manual_mixed = Ce dossier contient des fichiers supplémentaires ({ $files }) en dehors de l’archive. Téléchargez et extrayez { $version } dans un nouveau dossier afin de ne pas écraser vos fichiers.
settings-about-updates-manual_readonly = L’application ne peut pas se mettre à jour à cet emplacement. Téléchargez et extrayez { $version } dans un emplacement accessible en écriture ou mettez à jour avec des droits d’administrateur.
settings-about-updates-manual_managed = Effectuez la mise à jour via { $format }.
settings-about-updates-manual_unknown = Le remplacement automatique est désactivé pour les structures non reconnues. Téléchargez { $version } et extrayez-la dans un dossier distinct.
settings-about-updates-blocked = Terminez les tâches en cours avant de redémarrer pour mettre à jour : { $reason }
settings-about-updates-blocker-bvh = Enregistrement BVH en cours
settings-about-updates-blocker-motion = Enregistrement de mouvement en cours
settings-about-updates-blocker-calibration = Calibration en cours
settings-about-updates-blocker-firmware = Mise à jour du micrologiciel en cours
settings-about-updates-blocker-steamvr = Session SteamVR active
settings-about-updates-confirm_trackers-title = Redémarrer pour installer { $version } ?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] { $count } traqueur est actuellement connecté. La mise à jour mettra le suivi en pause et redémarrera { -app-name }.
    *[other] { $count } traqueurs sont actuellement connectés. La mise à jour mettra le suivi en pause et redémarrera { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = Mettre à jour et redémarrer
settings-about-updates-confirm_trackers-cancel = Continuer le suivi
settings-about-updates-previous_error-title = La mise à jour précédente ne s’est pas terminée
settings-about-updates-previous_error-dismiss = Ignorer
settings-about-updates-progress_known = { $received } / { $total } ({ $percent } %)
settings-about-updates-progress_unknown = { $received } téléchargés
settings-about-updates-package_status = Base { $shellVersion } (build { $shellBuild }) · Paquet { $packageVersion } (build { $packageBuild })
settings-about-updates-fast_ota_badge = Mise à jour rapide
settings-about-updates-fast_ota_notice = Mise à jour légère par paquet. S’applique après un redémarrage rapide sans lancer d’installateur.
settings-about-updates-package_next_launch = Prête — s’appliquera au prochain lancement.
settings-about-updates-package_ready_notice = Cette mise à jour est téléchargée et s’appliquera automatiquement au prochain lancement.
settings-about-updates-staged_package_notice = Le paquet { $version } du canal { $channel } est déjà téléchargé et s’activera au prochain lancement.
settings-about-updates-extensions_staged =
    { $count ->
    [one] { $count } mise à jour d’extension est prête et s’appliquera au prochain lancement.
    *[other] { $count } mises à jour d’extensions sont prêtes et s’appliqueront au prochain lancement.
    }
app_update-title = Mise à jour logicielle
app_update-ready-title = Mise à jour prête
app_update-target_version = Version cible { $version }
app_update-download_size = Taille du téléchargement { $size }
app_update-later = Plus tard
app_update-downloading-heading = Téléchargement de la mise à jour…
app_update-downloading-continue_running = { -app-name } continue de fonctionner pendant le téléchargement et la vérification.
app_update-download_background = Télécharger en arrière-plan
app_update-ready-question = Redémarrer maintenant pour installer la nouvelle version ?
app_update-ready-later_hint = La mise à jour téléchargée reste prête à être installée à tout moment.
app_update-ready-not_now = Pas maintenant
app_update-restart_later = Redémarrer plus tard
app_update-ready-restart_now = Redémarrer et installer
app_update-steamvr_deferred_notice = SteamVR est en cours d'exécution. { -app-name } va se mettre à jour et redémarrer maintenant ; si le pilote OpenVR a changé, sa mise à jour se terminera après la fermeture de SteamVR.
topbar-update-available = Mise à jour { $version }
topbar-announcements = Annonces
topbar-announcements-unread = Annonces ({ $count } non lues)
announcements-title = Annonces
announcements-unread_badge = { $count } non lues
announcements-mark_all_read = Tout marquer comme lu
announcements-refresh = Actualiser
announcements-close = Fermer
announcements-unread_section = Non lues ({ $count })
announcements-read_section = Lues ({ $count })
announcements-collapse = Réduire
announcements-expand = Développer
announcements-mark_read = Marquer comme lu
announcements-read_badge = Lu
announcements-new_badge = Nouveau
announcements-back = Retour
announcements-empty = Aucune annonce pour le moment.
announcements-loading = Chargement des annonces…
announcements-error = Impossible d'actualiser les annonces : { $error }
announcements-retry = Réessayer
announcements-category-event = Événement
announcements-category-notice = Avis
announcements-category-update = Mise à jour
announcements-category-maintenance = Maintenance
announcements-action_error = Impossible d'enregistrer l'état de lecture : { $error }
settings-sidebar-plugins = Plugins
settings-plugins-panels_description = Panneaux de paramètres fournis par les plugins actifs.
settings-plugins-panel_error = Impossible d'afficher le panneau du plugin : { $error }
settings-plugins-panel_retry = Réessayer
settings-plugins-page_unavailable = Cette page de plugin est indisponible.
settings-plugins-page_back = Retour à l’accueil
settings-plugins-enabled = Activé
settings-plugins-runtime-title = Extensions NSH chargées
settings-plugins-runtime-empty = Aucune extension NSH n'est chargée dans cette session.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Actualiser
settings-plugins-state-running = En cours d'exécution
settings-plugins-state-trial = Essai
settings-plugins-state-incompatible = Incompatible
settings-plugins-state-failed = Échec
settings-plugins-state-unknown = Inconnu
settings-plugins-state-disabled = Désactivé
settings-plugins-state-paused = En pause
settings-plugins-requires-extension = En pause — nécessite que { $id } soit activé.
settings-plugins-state-pending = Actif au prochain démarrage
settings-plugins-runtime-restart_hint = L’installation, la mise à jour, l’activation, la désactivation ou la désinstallation d’une extension prend effet après le redémarrage de { -app-name }.
settings-plugins-runtime-restart = Redémarrer maintenant
settings-plugins-uninstall = Désinstaller
settings-plugins-uninstall-cancel = Annuler
settings-plugins-uninstall-confirm = Désinstaller { $id } ? Ses fichiers seront supprimés de cet appareil.
settings-plugins-install-title = Installer une extension
settings-plugins-install-description = Déposez ici un paquet d'extension signé, ou choisissez un fichier. Une extension peut faire tout ce que { -app-name } peut faire : n'installez que des paquets signés par un signataire de confiance. Elle s'active immédiatement après confirmation.
settings-plugins-install-drop_hint = Déposez ici un paquet d'extension (.nshpkg)
settings-plugins-install-choose = Choisir un paquet…
settings-plugins-install-filter = Paquet d'extension NSH (.nshpkg)
settings-plugins-install-confirm = Installer { $name } ?
settings-plugins-install-confirm_detail = { $id }, version { $version } (build { $build }). Signé sous { $signer }. S'active immédiatement après confirmation.
settings-plugins-install = Installer
settings-plugins-runtime-dev_restart_hint = Redémarrez { -app-name } manuellement pour appliquer les modifications d’extensions.
settings-plugins-restart-blocked_update = Attendez la fin de la mise à jour de l’application avant de redémarrer.
settings-plugins-state-uninstalling = Suppression au redémarrage
settings-plugins-state-disabling = Désactivation au redémarrage
settings-plugins-state-updating = Mise à jour au redémarrage
settings-plugins-install-too_large = Le fichier sélectionné dépasse la limite de taille de paquet de { $maxMb } Mio.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = La gestion des appareils est actuellement en bêta ; le contrôle du récepteur, la calibration des capteurs et les mises à jour du firmware sont encore en cours de finition. Vérifiez l’état de l’appareil avant de flasher, réinitialiser ou dissocier.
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
devices-tracker-write-only-settings = Commandes avancées du capteur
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
devices-cal-accel-guide = Maintenez le tracker immobile dans 18 orientations différentes, dans l’ordre de votre choix. Utilisez par exemple les 6 faces et les 12 arêtes. Attendez que chaque position soit enregistrée avant d’en changer.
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
devices-fw-reconcile-offline = Le récepteur redémarre encore ou est déconnecté. Patientez un instant et réessayez.
devices-fw-reconcile-same-build = Le récepteur est en ligne avec { $version }, ce qui correspond à la build précédente. Si vous avez réinstallé le même firmware, la mise à jour est déjà terminée.
devices-fw-reconcile-same-build-generic = Le récepteur est en ligne avec la même build de firmware qu'auparavant. Si vous avez réinstallé le même firmware, la mise à jour est déjà terminée.
devices-fw-reconcile-unconfirmed = L'activation n'a toujours pas pu être confirmée. Vérifiez la version du firmware du récepteur ci-dessous ou réessayez.
devices-fw-reconcile-dismiss = Marquer comme vérifié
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
devices-fw-usb-guide = Branchez l’appareil en USB. Pour UF2, activez le mode de mise à jour du firmware (DFU) et attendez que le lecteur apparaisse.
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
devices-fw-usb-opendfu = Pour OpenDFU, mettez le récepteur en mode DFU. Choisissez le fichier .hex correspondant à la carte et au port USB.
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
devices-cal-3d-mag-legend = Vert : zone couverte · Cyan : direction actuelle et tracé · Gris : zone restante
devices-cal-3d-gyro-legend = X : rouge · Y : vert · Z : bleu. Dès que vous tournez le tracker, l’axe 3D s’aligne sur le sens de rotation.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = En ligne : { $online } · Sélectionnés : { $selected }
devices-fw-select-all = Sélectionner tous les appareils en ligne
devices-fw-clear-selection = Effacer la sélection
devices-fw-reading = Lecture des informations du firmware…
devices-fw-unavailable = Informations du firmware indisponibles
devices-fw-offline = En veille / hors ligne
devices-fw-matched-label = Correspondances
devices-fw-sleeping =
    { $count ->
    [one] Un capteur est en veille. Réveillez-le pour qu’il soit détecté automatiquement pour la mise à jour sans fil.
    *[other] { $count } capteurs sont en veille. Réveillez-les pour qu’ils soient détectés automatiquement pour la mise à jour sans fil.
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
devices-fw-usb-empty = Branchez un appareil USB en mode UF2 ou OpenDFU.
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
devices-tab-active = { $label } · En cours
devices-dismiss = Fermer
devices-row-more = Autres actions pour { $name }
devices-pair-slots = Emplacements utilisés : { $used } / { $max }
devices-channel-invalid-range = Saisissez un nombre entier compris entre { $min } et { $max }.
devices-channel-invalid-excluded = Le récepteur exclut le canal { $channel }.
devices-channel-filled = Canal { $channel } renseigné. Appliquez la modification pour passer à ce canal.
devices-channel-clear-warning = Le canal ne sera plus fixe. Le récepteur reviendra à la sélection automatique ou au canal par défaut. Les trackers risquent de se déconnecter brièvement avant de se reconnecter.
devices-fw-select-first = Sélectionnez au moins un appareil à gauche pour télécharger le firmware et l’associer aux appareils compatibles.
devices-fw-clear-finished = Retirer les mises à jour terminées
devices-fw-active-title = Mises à jour du firmware en cours
devices-fw-group-trackers =
    { $count ->
    [one] { $count } tracker
    *[other] { $count } trackers
    }
devices-cal-batch-select-all = Tout sélectionner
devices-cal-batch-clear = Tout désélectionner
devices-cal-batch-progress = Appareil { $current } sur { $total }
devices-cal-manual-section = Réglage manuel des décalages de sensibilité
devices-cal-mag-disabled-hint = Le magnétomètre est désactivé. Activez-le avant de lancer la calibration.
devices-cal-3d-idle = En attente · Lancez la calibration pour enregistrer la progression
devices-cal-3d-recording = Enregistrement de la progression
devices-cal-3d-done = Objectif de couverture atteint
devices-cal-phase-identify = Identification du tracker…
devices-cal-phase-wait-still = Gardez le tracker immobile…
devices-cal-phase-retrim = Réajustement fin du capteur…
devices-cal-phase-collect = Collecte des échantillons de calibration…
devices-cal-phase-wait-pose = Placez le tracker en position { $pose } sur 18 et gardez-le immobile
devices-cal-phase-capture-pose = Enregistrement de la position { $pose } sur 18…
devices-cal-phase-pose-done = Positions enregistrées : { $count } sur 18
devices-cal-phase-retry = Nouvelle tentative pour cette étape de calibration…
devices-cal-phase-wait-rotation = Commencez à faire tourner le tracker autour de l’axe sélectionné
devices-cal-phase-record-rotation = Enregistrement de la rotation…
devices-cal-phase-fit = Calcul des paramètres de calibration…
devices-cal-phase-freeze = Verrouillage du modèle de calibration…
devices-cal-phase-validate = Validation de la calibration…
devices-cal-phase-probation = Vérification de la stabilité…
devices-cal-phase-apply-pending = Application de la calibration…
devices-cal-phase-confirm = Confirmation de la calibration…
devices-cal-phase-storage = Enregistrement de la calibration dans la mémoire flash…
devices-cal-phase-coverage = Mesure de la couverture du champ magnétique…
devices-dev-hid-paused = En pause
devices-dev-hid-clear = Vider la liste
devices-dev-hid-reset-filters = Réinitialiser les filtres
devices-dev-hid-cat-pose = Pose
devices-dev-hid-cat-info = Infos
devices-dev-hid-cat-status = État
devices-dev-hid-cat-registration = Enregistrement
devices-dev-hid-cat-command = Commande
devices-dev-hid-cat-commandAck = Accusé de réception de commande (ACK)
devices-dev-hid-cat-trackerEvent = Événement du tracker
devices-dev-hid-cat-firmwareInfo = Infos du firmware
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Console
devices-dev-hid-cat-other = Autre
devices-dev-raw-recording = Capture en cours
devices-dev-raw-copy-path = Copier le chemin
devices-dev-raw-slot-paired = Emplacement n° { $slot } · { $name }
devices-dev-vqf-unsaved = Modifications non appliquées
devices-dev-vqf-discard = Annuler les modifications
devices-dev-vqf-yaml-dirty-hint = Appliquez ou annulez les modifications en attente avant d’importer ou d’exporter un fichier YAML.
devices-dev-vqf-legend-lines = Courbes :
devices-dev-vqf-legend-bands = Zones ombrées :
devices-pair-full = Les { $max } emplacements sont utilisés. Dissociez un tracker pour libérer un emplacement.
devices-pair-identify-hint = Arrêtez l’appairage pour identifier les nouveaux trackers.
devices-channel-use-current = Afficher le canal signalé
devices-cal-retry = Réessayer
devices-cal-mag-unconfirmed = Le tracker n’a pas confirmé la modification du magnétomètre. Vérifiez le commutateur et réessayez.
devices-fw-receiver-selected = Récepteur sélectionné
devices-dev-raw-slot-offline = Emplacement #{ $slot } · { $name } (hors ligne)
devices-dev-raw-disconnected = { $serial } déconnecté
devices-dev-raw-manual-slot = Emplacement manuel
devices-dev-vqf-replace = Le chargement d’un autre enregistrement annulera vos réglages VQF non appliqués.
devices-dev-vqf-discard-load = Ignorer et charger
devices-fw-cancel-batch = Annuler le lot
devices-pair-target-reached = Objectif atteint. Sélectionnez « Arrêter l’appairage » pour terminer.
devices-wifi-forget-warning = L’oubli de cet appareil Wi-Fi supprime tous ses capteurs ainsi que leurs attributions corporelles, orientations de fixation et noms enregistrés.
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

settings-plugins-device_action-unknown_actor = Une extension
settings-plugins-device_action-confirm_title = Autoriser « { $action } » ?
settings-plugins-device_action-confirm_description = { $actor } souhaite exécuter « { $action } » sur { $target }.
settings-plugins-device_action-confirm_allow = Autoriser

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
