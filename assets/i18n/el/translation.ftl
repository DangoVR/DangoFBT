# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Σύνδεση με τον διακομιστή
websocket-connection_lost = Η σύνδεση μεταξύ του διακομιστή χάθηκε. Προσπαθώντας να επανασυνδεθεί...
websocket-connection_lost-desc = Φαίνεται ότι ο διακομιστής του { -app-name } κατέρρευσε. Ελέγξτε τα αρχεία καταγραφής και επανεκκινήστε το πρόγραμμα.
startup-port-in-use = Η θύρα των ανιχνευτών χρησιμοποιείται ήδη
startup-port-busy = Κλείστε την εφαρμογή που χρησιμοποιεί αυτή τη θύρα και δοκιμάστε ξανά.
startup-slimevr-running = Το SlimeVR Server χρησιμοποιεί αυτή τη θύρα. Αν το κλείσετε, θα διακοπεί η παρακολούθηση κίνησης στο SlimeVR.
startup-close-slimevr = Κλείσιμο του SlimeVR Server και νέα προσπάθεια
startup-closing-slimevr = Κλείσιμο του SlimeVR Server…
startup-close-slimevr-failed = Δεν ήταν δυνατό το κλείσιμο του SlimeVR Server. Κλείστε το χειροκίνητα και δοκιμάστε ξανά.
websocket-timedout = Αδυναμία σύνδεσης με τον διακομιστή
websocket-timedout-desc = Φαίνεται ότι ο διακομιστής του { -app-name } κατέρρευσε ή έληξε το χρονικό όριο σύνδεσης. Ελέγξτε τα αρχεία καταγραφής και επανεκκινήστε το πρόγραμμα.
websocket-report-question = Βοηθήστε μας να διορθώσουμε αυτό το πρόβλημα στέλνοντας μια αναφορά σφάλματος.
websocket-report-send = Αποστολή αναφοράς
websocket-report-sent = Η αναφορά στάλθηκε. Ευχαριστούμε!
websocket-error-close = Έξοδος από το { -app-name }
websocket-error-logs = Άνοιγμα φακέλου αρχείων καταγραφής

## Update notification
version_update-title = Διαθέσιμη νέα έκδοση: { $version }
version_update-description = Κάνοντας κλικ στο "{ version_update-update }" θα γίνει λήψη του προγράμματος εγκατάστασης του { -app-name }.
version_update-update = Ενημέρωση
version_update-close = Κλείσιμο

## Tips
tips-find_tracker = Δεν είστε σίγουροι ποιος ανιχνευτής είναι ποιος; Κουνήστε έναν ανιχνευτή και θα επισημάνει το αντίστοιχο στοιχείο.
tips-do_not_move_heels = Βεβαιωθείτε ότι οι φτέρνες σας δεν κινούνται κατά την εγγραφή!
tips-file_select = Σύρετε και αποθέστε αρχεία για χρήση ή κάντε <u>αναζήτηση</u>.
tips-failed_webgl = Αποτυχία αρχικοποίησης του WebGL.

## Units
unit-meter = Μέτρο
unit-foot = Πόδι
unit-inch = Ίντσα
unit-cm = εκ.

## Dropdown
dropdown_select-all = Επιλογή όλων
dropdown_unselect-all = Αποεπιλογή όλων

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Εμφάνιση κωδικού πρόσβασης
input-password-hide = Απόκρυψη κωδικού πρόσβασης

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Εκκαθάριση αρχείου
file_input-clear_folder = Εκκαθάριση φακέλου

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Άνοιγμα τεκμηρίωσης
titlebar-search = Αναζήτηση
titlebar-settings = Άνοιγμα ρυθμίσεων
titlebar-update = Λήψη ενημέρωσης
titlebar-minimize = Ελαχιστοποίηση
titlebar-maximize = Μεγιστοποίηση
titlebar-close = Κλείσιμο
titlebar-profiles = Προφίλ
titlebar-profiles-tooltip = Εναλλαγή προφίλ ρυθμίσεων και χρήστη
titlebar-profiles-settings = Ρυθμίσεις
titlebar-profiles-user = Χρήστης
titlebar-profiles-manage = Διαχείριση προφίλ

## Body parts
body_part-NONE = Μη εκχωρημένο
body_part-HEAD = Κεφάλι
body_part-NECK = Λαιμός
body_part-RIGHT_SHOULDER = Δεξιός ώμος
body_part-RIGHT_UPPER_ARM = Δεξιό μπράτσο
body_part-RIGHT_LOWER_ARM = Δεξί αγγόνας
body_part-RIGHT_HAND = Δεξί χέρι
body_part-RIGHT_UPPER_LEG = Δεξιός μηρός
body_part-RIGHT_LOWER_LEG = Δεξιός αστράγαλος
body_part-RIGHT_FOOT = Δεξί πόδι
body_part-UPPER_CHEST = Άνω θώρακας
body_part-LOWER_CHEST = Κάτω θώρακας
body_part-UPPER_WAIST = Άνω μέση
body_part-LOWER_WAIST = Κάτω μέση
body_part-HIP = Γοφοί
body_part-LEFT_SHOULDER = Αριστερός ώμος
body_part-LEFT_UPPER_ARM = Αριστερό μπράτσο
body_part-LEFT_LOWER_ARM = Αριστερό αγγόνας
body_part-LEFT_HAND = Αριστερό χέρι
body_part-LEFT_UPPER_LEG = Αριστερός μηρός
body_part-LEFT_LOWER_LEG = Αριστερός αστράγαλος
body_part-LEFT_FOOT = Αριστερό πόδι
body_part-LEFT_THUMB_METACARPAL = Μετακάρπιο αριστερού αντίχειρα
body_part-LEFT_THUMB_PROXIMAL = Εγγύς φάλαγγα αριστερού αντίχειρα
body_part-LEFT_THUMB_DISTAL = Άπω φάλαγγα αριστερού αντίχειρα
body_part-LEFT_INDEX_PROXIMAL = Εγγύς φάλαγγα αριστερού δείκτη
body_part-LEFT_INDEX_INTERMEDIATE = Μέση φάλαγγα αριστερού δείκτη
body_part-LEFT_INDEX_DISTAL = Άπω φάλαγγα αριστερού δείκτη
body_part-LEFT_MIDDLE_PROXIMAL = Εγγύς φάλαγγα αριστερού μέσου
body_part-LEFT_MIDDLE_INTERMEDIATE = Μέση φάλαγγα αριστερού μέσου
body_part-LEFT_MIDDLE_DISTAL = Άπω φάλαγγα αριστερού μέσου
body_part-LEFT_RING_PROXIMAL = Εγγύς φάλαγγα αριστερού παράμεσου
body_part-LEFT_RING_INTERMEDIATE = Μέση φάλαγγα αριστερού παράμεσου
body_part-LEFT_RING_DISTAL = Άπω φάλαγγα αριστερού παράμεσου
body_part-LEFT_LITTLE_PROXIMAL = Εγγύς φάλαγγα αριστερού μικρού δακτύλου
body_part-LEFT_LITTLE_INTERMEDIATE = Μέση φάλαγγα αριστερού μικρού δακτύλου
body_part-LEFT_LITTLE_DISTAL = Άπω φάλαγγα αριστερού μικρού δακτύλου
body_part-RIGHT_THUMB_METACARPAL = Μετακάρπιο δεξιού αντίχειρα
body_part-RIGHT_THUMB_PROXIMAL = Εγγύς φάλαγγα δεξιού αντίχειρα
body_part-RIGHT_THUMB_DISTAL = Άπω φάλαγγα δεξιού αντίχειρα
body_part-RIGHT_INDEX_PROXIMAL = Εγγύς φάλαγγα δεξιού δείκτη
body_part-RIGHT_INDEX_INTERMEDIATE = Μέση φάλαγγα δεξιού δείκτη
body_part-RIGHT_INDEX_DISTAL = Άπω φάλαγγα δεξιού δείκτη
body_part-RIGHT_MIDDLE_PROXIMAL = Εγγύς φάλαγγα δεξιού μέσου
body_part-RIGHT_MIDDLE_INTERMEDIATE = Μέση φάλαγγα δεξιού μέσου
body_part-RIGHT_MIDDLE_DISTAL = Άπω φάλαγγα δεξιού μέσου
body_part-RIGHT_RING_PROXIMAL = Εγγύς φάλαγγα δεξιού παράμεσου
body_part-RIGHT_RING_INTERMEDIATE = Μέση φάλαγγα δεξιού παράμεσου
body_part-RIGHT_RING_DISTAL = Άπω φάλαγγα δεξιού παράμεσου
body_part-RIGHT_LITTLE_PROXIMAL = Εγγύς φάλαγγα δεξιού μικρού δακτύλου
body_part-RIGHT_LITTLE_INTERMEDIATE = Μέση φάλαγγα δεξιού μικρού δακτύλου
body_part-RIGHT_LITTLE_DISTAL = Άπω φάλαγγα δεξιού μικρού δακτύλου
body_part-LEFT_BIG_TOE = Αριστερό μεγάλο δάκτυλο ποδιού
body_part-LEFT_INDEX_TOE = Αριστερό δεύτερο δάκτυλο ποδιού
body_part-LEFT_MIDDLE_TOE = Αριστερό μεσαίο δάκτυλο ποδιού
body_part-LEFT_RING_TOE = Αριστερό τέταρτο δάκτυλο ποδιού
body_part-LEFT_LITTLE_TOE = Αριστερό μικρό δάκτυλο ποδιού
body_part-RIGHT_TOES = Δεξιά δάκτυλα ποδιού
body_part-RIGHT_BIG_TOE = Δεξί μεγάλο δάκτυλο ποδιού
body_part-RIGHT_INDEX_TOE = Δεξί δεύτερο δάκτυλο ποδιού
body_part-RIGHT_MIDDLE_TOE = Δεξί μεσαίο δάκτυλο ποδιού
body_part-RIGHT_RING_TOE = Δεξί τέταρτο δάκτυλο ποδιού
body_part-RIGHT_LITTLE_TOE = Δεξί μικρό δάκτυλο ποδιού

## Proportions
skeleton_bone-NONE = Τίποτα
skeleton_bone-NECK = Μήκος λαιμού
skeleton_bone-NECK-desc = Αυτή είναι η απόσταση από το κέντρο του κεφαλιού σας έως τη βάση του λαιμού σας.
    Για να την προσαρμόσετε, κουνήστε το κεφάλι σας πάνω-κάτω σαν να γνέφετε ή γείρετε το κεφάλι σας
    αριστερά και δεξιά και τροποποιήστε την έως ότου οποιαδήποτε κίνηση σε άλλους ανιχνευτές είναι αμελητέα.
skeleton_bone-torso_group = Μήκος κορμού
skeleton_bone-torso_group-desc = Αυτή είναι η απόσταση από τη βάση του λαιμού σας έως τους γοφούς σας.
    Για να την προσαρμόσετε, τροποποιήστε την όρθιοι έως ότου οι εικονικοί γοφοί σας ευθυγραμμιστούν
    με τους πραγματικούς σας.
skeleton_bone-UPPER_CHEST = Μήκος άνω θώρακα
skeleton_bone-UPPER_CHEST-desc = Αυτή είναι η απόσταση από τη βάση του λαιμού σας έως το μέσο του στήθους σας.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-torso_group }" και, στη συνέχεια, τροποποιήστε την σε διάφορες στάσεις
    (καθιστοί, σκυμμένοι, ξαπλωμένοι κ.λπ.) έως ότου η εικονική σπονδυλική σας στήλη ταιριάζει με την πραγματική σας.
skeleton_bone-LOWER_CHEST = Μήκος κάτω θώρακα
skeleton_bone-LOWER_CHEST-desc = Αυτή είναι η απόσταση από το μέσο του στήθους σας έως το μέσο της σπονδυλικής σας στήλης.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-torso_group }" και, στη συνέχεια, τροποποιήστε την σε διάφορες στάσεις
    (καθιστοί, σκυμμένοι, ξαπλωμένοι κ.λπ.) έως ότου η εικονική σπονδυλική σας στήλη ταιριάζει με την πραγματική σας.
skeleton_bone-UPPER_WAIST = Μήκος άνω μέσης
skeleton_bone-UPPER_WAIST-desc = Αυτή είναι η απόσταση από το μέσο της σπονδυλικής σας στήλης έως λίγο πάνω από τον αφαλό σας.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-torso_group }" και, στη συνέχεια, τροποποιήστε την σε διάφορες στάσεις
    (καθιστοί, σκυμμένοι, ξαπλωμένοι κ.λπ.) έως ότου η εικονική σπονδυλική σας στήλη ταιριάζει με την πραγματική σας.
skeleton_bone-LOWER_WAIST = Μήκος κάτω μέσης
skeleton_bone-LOWER_WAIST-desc = Αυτή είναι η απόσταση από λίγο πάνω από τον αφαλό σας έως λίγο κάτω από αυτόν.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-torso_group }" και, στη συνέχεια, τροποποιήστε την σε διάφορες στάσεις
    (καθιστοί, σκυμμένοι, ξαπλωμένοι κ.λπ.) έως ότου η εικονική σπονδυλική σας στήλη ταιριάζει με την πραγματική σας.
skeleton_bone-HIP = Μήκος γοφών
skeleton_bone-HIP-desc = Αυτή είναι η απόσταση από λίγο κάτω από τον αφαλό σας έως τους γοφούς σας.
    Για να την προσαρμόσετε, ορίστε πρώτα σωστά το "{ skeleton_bone-torso_group }" και, στη συνέχεια, τροποποιήστε την σε διάφορες στάσεις
    (καθιστοί, σκυμμένοι, ξαπλωμένοι κ.λπ.) έως ότου η εικονική σπονδυλική σας στήλη ταιριάζει με την πραγματική σας.
skeleton_bone-HIPS_WIDTH = Πλάτος γοφών
skeleton_bone-HIPS_WIDTH-desc = Αυτή είναι η απόσταση μεταξύ της αρχής των ποδιών σας.
    Για να την προσαρμόσετε, εκτελέστε μια πλήρη επαναφορά με τα πόδια σας ίσια και τροποποιήστε την έως ότου
    τα εικονικά σας πόδια ευθυγραμμιστούν οριζόντια με τα πραγματικά σας.
skeleton_bone-leg_group = Μήκος ποδιών
skeleton_bone-leg_group-desc = Αυτή είναι η απόσταση από τους γοφούς σας έως τα πέλματά σας.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-torso_group }" και, στη συνέχεια, τροποποιήστε την
    έως ότου τα εικονικά σας πέλματα βρίσκονται στο ίδιο επίπεδο με τα πραγματικά σας.
skeleton_bone-UPPER_LEG = Μήκος άνω ποδιού
skeleton_bone-UPPER_LEG-desc = Αυτή είναι η απόσταση από τους γοφούς σας έως τα γόνατά σας.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-leg_group }" και, στη συνέχεια, τροποποιήστε την
    έως ότου τα εικονικά σας γόνατα βρίσκονται στο ίδιο επίπεδο με τα πραγματικά σας.
skeleton_bone-LOWER_LEG = Μήκος κάτω ποδιού
skeleton_bone-LOWER_LEG-desc = Αυτή είναι η απόσταση από τα γόνατά σας έως τους αστραγάλους σας.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-leg_group }" και, στη συνέχεια, τροποποιήστε την
    έως ότου τα εικονικά σας γόνατα βρίσκονται στο ίδιο επίπεδο με τα πραγματικά σας.
skeleton_bone-FOOT_DISTANCE = Ύψος αστραγάλου
skeleton_bone-FOOT_DISTANCE-desc = Η κατακόρυφη απόσταση από τον άξονα περιστροφής του αστραγάλου έως το δάπεδο.
skeleton_bone-FOOT_LENGTH = Μήκος ποδιού
skeleton_bone-FOOT_LENGTH-desc = Αυτή είναι η απόσταση από τους αστραγάλους σας έως τα δάκτυλα των ποδιών σας.
    Για να την προσαρμόσετε, σταθείτε στις μύτες των ποδιών και τροποποιήστε την έως ότου τα εικονικά σας πέλματα μένουν σταθερά στη θέση τους.
skeleton_bone-FOOT_SHIFT = Μετατόπιση ποδιών
skeleton_bone-FOOT_SHIFT-desc = Αυτή η τιμή είναι η οριζόντια απόσταση από το γόνατό σας έως τον αστράγαλό σας.
    Μετακινεί το σημείο αγκύρωσης των ποδιών σας για να προσαρμόζεται σε διαφορετικούς σκελετούς.
    Για να την προσαρμόσετε, γείρετε ένα πέλμα προς τα κάτω μετά τη βαθμονόμηση εντός παιχνιδιού. Εάν το πόδι σας κατεβαίνει όταν το κάνετε,
    αυξήστε την· εάν το πόδι σας ανεβαίνει, μειώστε την. Φροντίστε να επαναβαθμονομήσετε μετά την αλλαγή της.
skeleton_bone-SHOULDERS_DISTANCE = Απόσταση ώμων
skeleton_bone-SHOULDERS_DISTANCE-desc = Αυτή είναι η κατακόρυφη απόσταση από τη βάση του λαιμού σας έως τους ώμους σας.
    Για να την προσαρμόσετε, ορίστε το "{ skeleton_bone-UPPER_ARM }" στο 0 και τροποποιήστε την έως ότου οι εικονικοί ανιχνευτές αγκώνων σας
    ευθυγραμμιστούν κατακόρυφα με τους πραγματικούς σας ώμους.
skeleton_bone-SHOULDERS_WIDTH = Πλάτος ώμων
skeleton_bone-SHOULDERS_WIDTH-desc = Αυτή είναι η οριζόντια απόσταση μεταξύ των ώμων σας.
    Για να την προσαρμόσετε, ορίστε το "{ skeleton_bone-UPPER_ARM }" στο 0 και τροποποιήστε την έως ότου οι εικονικοί ανιχνευτές αγκώνων σας
    ευθυγραμμιστούν οριζόντια με τους πραγματικούς σας ώμους.
skeleton_bone-arm_group = Μήκος βραχίονα
skeleton_bone-arm_group-desc = Αυτή είναι η απόσταση από τους ώμους σας έως τους καρπούς σας.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-SHOULDERS_DISTANCE }", ορίστε το "{ skeleton_bone-HAND }"
    στο 0 και, στη συνέχεια, τροποποιήστε την έως ότου οι ανιχνευτές χεριών σας ευθυγραμμιστούν με τους καρπούς σας.
skeleton_bone-UPPER_ARM = Μήκος μπράτσου
skeleton_bone-UPPER_ARM-desc = Αυτή είναι η απόσταση από τους ώμους σας έως τους αγκώνες σας.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-arm_group }" και, στη συνέχεια, τροποποιήστε την έως ότου
    οι ανιχνευτές αγκώνων σας ευθυγραμμιστούν με τους πραγματικούς σας αγκώνες.
skeleton_bone-LOWER_ARM = Μήκος αγγόνα
skeleton_bone-LOWER_ARM-desc = Αυτή είναι η απόσταση από τους αγκώνες σας έως τους καρπούς σας.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-arm_group }" και, στη συνέχεια, τροποποιήστε την έως ότου
    οι ανιχνευτές αγκώνων σας ευθυγραμμιστούν με τους πραγματικούς σας αγκώνες.
skeleton_bone-HAND = Μήκος χεριού
skeleton_bone-HAND-desc = Αυτή είναι η απόσταση από τους καρπούς σας έως τις αρθρώσεις των δακτύλων σας.
    Για να την προσαρμόσετε, ρυθμίστε πρώτα σωστά το "{ skeleton_bone-arm_group }" και, στη συνέχεια, τροποποιήστε την έως ότου
    οι ανιχνευτές χεριών σας ευθυγραμμιστούν κατακόρυφα με τις αρθρώσεις των δακτύλων σας.

## Tracker reset buttons
reset-reset_all = Επαναφορά όλων των αναλογιών
reset-reset_all_warning-reset = Επαναφορά αναλογιών
reset-reset_all_warning-cancel = Ακύρωση
reset-full = Επαναφορά
reset-mounting = Επαναφορά τοποθέτησης
reset-mounting-feet = Βαθμονόμηση ποδιών
reset-mounting-toes = Βαθμονόμηση δακτύλων ποδιών
reset-mounting-fingers = Βαθμονόμηση δακτύλων
reset-yaw = Επαναφορά εκτροπής (Yaw)
reset-error-mounting-need_full_reset = Απαιτείται πλήρης επαναφορά πριν από τη βαθμονόμηση τοποθέτησης
reset-error-yaw-need_full_reset = Απαιτείται πλήρης επαναφορά πριν από την επαναφορά εκτροπής (Yaw)
reset-error-need_positional_head = Η βαθμονόμηση τοποθέτησης με βήμα απαιτεί κάσκα VR ή ανιχνευτή θέσης
reset-error-no_trackers = Δεν υπάρχει διαθέσιμος ανιχνευτής
reset-error-no_feet_tracker = Δεν έχει αντιστοιχιστεί / δεν υπάρχει διαθέσιμος ανιχνευτής ποδιών

## Navigation bar
navbar-home = Αρχική σελίδα
navbar-devices = Devices
navbar-body_proportions = Αναλογίες Σώματος
navbar-trackers_assign = Ανάθεση ανιχνευτή
navbar-mounting = Βαθμονόμηση τοποθέτησης
navbar-onboarding = Οδηγός εγκατάστασης
navbar-recordings = Εγγραφές
navbar-settings = Ρυθμίσεις
navbar-connect_trackers = Σύνδεση ανιχνευτών

## Biovision hierarchy recording
bvh-start_recording = Εγγραφή BVH
bvh-stop_recording = Αποθήκευση εγγραφής BVH
bvh-recording = Γίνεται εγγραφή...
bvh-open_error = Δεν είναι δυνατό το άνοιγμα του αρχείου BVH. Ελέγξτε τη διαδρομή και τα δικαιώματα εγγραφής.
bvh-save_title = Αποθήκευση εγγραφής BVH

## Motion recording and playback
motion-title = Εγγραφές κίνησης
motion-record = Έναρξη εγγραφής
motion-open = Άνοιγμα εγγραφής
motion-recent = Πρόσφατες εγγραφές
motion-forget = Αφαίρεση του αρχείου { $name } από τις πρόσφατες εγγραφές
motion-open-folder = Άνοιγμα του φακέλου της εγγραφής
motion-folder-error = Δεν ήταν δυνατό το άνοιγμα του φακέλου.
motion-open-error = Δεν ήταν δυνατό το άνοιγμα του αρχείου { $name }.
motion-record-description = Καταγράψτε δεδομένα ανιχνευτών, αλλαγές ρυθμίσεων και βαθμονομήσεις.
motion-open-description = Αναπαραγάγετε ένα αρχείο .dangofbt_rec και ελέγξτε κάθε ενέργεια.
motion-starting = Η εγγραφή ξεκινά…
motion-recording = Εγγραφή σε εξέλιξη · { $time }
motion-saving = Αποθήκευση εγγραφής…
motion-saved = Η εγγραφή αποθηκεύτηκε · { $time }
motion-error = Η εγγραφή απέτυχε · { $time }
motion-background = Η εγγραφή συνεχίζεται και σε άλλες σελίδες. Από την επάνω γραμμή μπορείτε να τη σταματήσετε και να την αποθηκεύσετε.
motion-stop = Διακοπή και αποθήκευση
motion-hide = Επιστροφή στην παρακολούθηση
motion-review = Προβολή εγγραφής
motion-info = Ανιχνευτές: { $count } · { $build } · { $platform }
motion-back = Κλείσιμο εγγραφής
motion-incomplete = Η εγγραφή διακόπηκε. Είναι διαθέσιμο μόνο το τμήμα που ανακτήθηκε.
motion-offline = Αναπαραγωγή εκτός σύνδεσης
motion-comparison = Η εγγραφή έγινε με άλλη έκδοση ή σε άλλη πλατφόρμα. Κατά τη σύγκριση των κινήσεων ενδέχεται να παρατηρήσετε μικρές διαφορές.
motion-timeline = Θέση αναπαραγωγής
motion-prev = Προηγούμενο καρέ
motion-next = Επόμενο καρέ
motion-play = Αναπαραγωγή
motion-pause = Παύση
motion-rewind = { $seconds } δευτ. πίσω
motion-forward = { $seconds } δευτ. μπροστά
motion-speed = Ταχύτητα
motion-events = Συμβάντα
motion-inspect = Επιθεώρηση
motion-excerpt = Απόσπασμα
motion-no-events = Δεν υπάρχουν συμβάντα σε αυτή την εγγραφή.
motion-in = Ορισμός αρχής
motion-out = Ορισμός τέλους
motion-export = Αποθήκευση αποσπάσματος ως…
motion-exported = Το απόσπασμα αποθηκεύτηκε.

## Tracking pause
tracking-unpaused = Παύση παρακολούθησης
tracking-paused = Συνέχιση παρακολούθησης

## Widget: Developer settings
widget-developer_mode = Λειτουργία προγραμματιστή
widget-developer_mode-high_contrast = Υψηλή αντίθεση
widget-developer_mode-precise_rotation = Ακριβής περιστροφή
widget-developer_mode-fast_data_feed = Γρήγορη ροή δεδομένων
widget-developer_mode-raw_slime_rotation = Ακατέργαστη περιστροφή

## Widget: IMU Visualizer
widget-imu_visualizer = Περιστροφή
widget-imu_visualizer-preview = Προεπισκόπηση
widget-imu_visualizer-hide = Απόκρυψη
widget-imu_visualizer-rotation_raw = Ακατέργαστο
widget-imu_visualizer-rotation_preview = Προεπισκόπηση
widget-imu_visualizer-acceleration = Επιτάχυνση
widget-imu_visualizer-position = Θέση
widget-imu_visualizer-continuous_calibration = Συνεχής βαθμονόμηση

## Tracker status
tracker-status-none = Χωρίς κατάσταση
tracker-status-busy = Απασχολημένο
tracker-status-error = σφάλμα
tracker-status-disconnected = αποσυνδεδεμένο
tracker-status-occluded = Αποφραγμένo
tracker-status-ok = Εντάξει
tracker-status-timed_out = Έληξε το χρονικό όριο
tracker-status-sleeping = Σε αναστολή

## Tracker status columns
tracker-table-column-name = Όνομα
tracker-table-column-type = τύπος
tracker-table-column-battery = Μπαταρία
tracker-table-column-ping = ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Θερμοκρασία °C
tracker-table-column-linear-acceleration = Eπιταχυνσιόμετρο X/Y/Z
tracker-table-column-rotation = Περιστροφή Χ/Υ/Ζ
tracker-table-column-position = Θέση Χ/Υ/Ζ
tracker-table-column-continuous_calibration = Συνεχής βαθμονόμηση
tracker-table-column-url = διεύθυνση URL
tracker-table-column-pairing_id = Αναγνωριστικό σύζευξης

## Tracker rotation
tracker-rotation-front = Μπροστά
tracker-rotation-front_left = Μπροστά-Αριστερά
tracker-rotation-front_right = Μπροστά-Δεξιά
tracker-rotation-left = Αριστερά
tracker-rotation-right = Δεξιά
tracker-rotation-back = Πίσω
tracker-rotation-back_left = Πίσω-Αριστερά
tracker-rotation-back_right = Πίσω-Δεξιά
tracker-rotation-custom = Προσαρμοσμένος
tracker-rotation-mounting_reset = (με χρήση προσανατολισμού επαναφοράς τοποθέτησης)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Παραγωγός
tracker-infos-display_name = Εμφανιζόμενο όνομα
tracker-infos-custom_name = Προσαρμοσμένο όνομα
tracker-infos-url = Διεύθυνση URL ανιχνευτή
tracker-infos-hardware_identifier = Αναγνωριστικό υλικού
tracker-infos-mac_address = Διεύθυνση MAC
tracker-infos-imu = Αισθητήρας IMU
tracker-infos-board_type = Κύρια πλακέτα
tracker-infos-network_version = Έκδοση πρωτοκόλλου
tracker-infos-pairing_id = Αναγνωριστικό σύζευξης
tracker-infos-magnetometer = Μαγνητόμετρο
tracker-infos-magnetometer-status-v1 =
    { $status ->
    *[NOT_SUPPORTED] Δεν υποστηρίζεται
    [DISABLED] Απενεργοποιημένο
    [ENABLED] Ενεργοποιημένο
    }
tracker-infos-packet_loss = Απώλεια πακέτων
tracker-infos-packets_lost = Χαμένα πακέτα
tracker-infos-packets_received = Ληφθέντα πακέτα

## Tracker settings
tracker-settings-back = Επιστροφή στη λίστα ανιχνευτών
tracker-settings-title = Ρυθμίσεις ανιχνευτή
tracker-settings-assignment_section = Εκχώρηση
tracker-settings-assignment_section-description = Σε ποιο μέρος του σώματος έχει ανατεθεί ο ανιχνευτής.
tracker-settings-mounting_section = Θέση τοποθέτησης
tracker-settings-mounting_section-description = Πού είναι τοποθετημένος ο ανιχνευτής;
tracker-settings-mounting_section-edit = Επεξεργασία τοποθέτησης
tracker-settings-use_mag = Να επιτρέπεται το μαγνητόμετρο σε αυτόν τον ανιχνευτή

# Multiline!
tracker-settings-use_mag-description = Θα πρέπει αυτός ο ανιχνευτής να χρησιμοποιεί το μαγνητόμετρό του για τη μείωση της απόκλισης όταν επιτρέπεται η χρήση μαγνητομέτρου; <b>Μην απενεργοποιείτε τον ανιχνευτή σας κατά την εναλλαγή αυτής της ρύθμισης!</b>

    Πρέπει πρώτα να επιτρέψετε τη χρήση μαγνητομέτρου, <magSetting>κάντε κλικ εδώ για να μεταβείτε στη ρύθμιση</magSetting>.
tracker-settings-use_mag-label = Να επιτρέπεται το μαγνητόμετρο

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Μετατόπιση οστού
tracker-settings-bone_offset_section-description = Μετατόπιση του οστού από αυτόν τον ανιχνευτή, σε μέτρα.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Όνομα ανιχνευτή
tracker-settings-name_section-description = Δώστε του ένα χαριτωμένο ψευδώνυμο :)
tracker-settings-name_section-placeholder = Το αριστερό πόδι του NightyBeast
tracker-settings-name_section-label = Όνομα ανιχνευτή
tracker-settings-name_section-save_error = Αδυναμία αποθήκευσης του ονόματος του ανιχνευτή.
tracker-settings-forget = Λήθη ανιχνευτή
tracker-settings-forget-description = Αποσυνδέει τον ανιχνευτή και τον αφαιρεί από το { -app-name }, μαζί με τις αποθηκευμένες ρυθμίσεις του (μέρος σώματος, τοποθέτηση, όνομα). Εάν παραμένει ενεργοποιημένος, εμφανίζεται στην ενότητα νέων ανιχνευτών στην αρχική σελίδα ώστε να μπορείτε να τον προσθέσετε ξανά.
tracker-settings-forget-label = Λήθη ανιχνευτή
tracker-settings-forget-modal-title = Λήθη αυτού του ανιχνευτή;
tracker-settings-forget-modal-cancel = Ακύρωση
tracker-settings-forget-modal-confirm = Λήθη ανιχνευτή
tracker-settings-imu_graphs-title = Ζωντανά δεδομένα ανιχνευτή
tracker-settings-imu_graphs-raw_accel = Ακατέργαστη επιτάχυνση
tracker-settings-imu_graphs-linear_accel = Γραμμική επιτάχυνση
tracker-settings-imu_graphs-raw_rotation = Ακατέργαστη περιστροφή
tracker-settings-imu_graphs-rotation = Περιστροφή
tracker-settings-imu_graphs-live-pause = Παύση ζωντανής ροής
tracker-settings-imu_graphs-live-resume = Συνέχιση ζωντανής ροής
tracker-settings-update-unavailable-v2 = Δεν βρέθηκαν εκδόσεις
tracker-settings-update-incompatible = Αδυναμία ενημέρωσης. Μη συμβατή πλακέτα ή έκδοση υλικολογισμικού
tracker-settings-update-low-battery = Αδυναμία ενημέρωσης. Μπαταρία κάτω από 50%
tracker-settings-update-up_to_date = Ενημερωμένο
tracker-settings-update-blocked = Δεν υπάρχει διαθέσιμη ενημέρωση· δεν υπάρχει άλλη διαθέσιμη έκδοση.
tracker-settings-update = Ενημέρωση τώρα
tracker-settings-update-title = Έκδοση υλικολογισμικού
tracker-settings-current-version = Τρέχουσα
tracker-settings-latest-version = Τελευταία
tracker-settings-build-date = Ημερομηνία δόμησης
tracker-settings-bootloader = Bootloader
device-firmware-target = Πλακέτα προορισμού
device-firmware-size = Μέγεθος υλικολογισμικού
device-firmware-ota = Πρωτόκολλο OTA
device-firmware-flash-base = Διεύθυνση βάσης flash
device-firmware-refresh = Ανανέωση πληροφοριών υλικολογισμικού
device-firmware-pending = Ανανέωση…
device-firmware-success = Οι πληροφορίες ανανεώθηκαν
device-firmware-failed = Αποτυχία ανανέωσης

## Dongle settings
dongle-infos-model = Μοντέλο
dongle-infos-hardware_revision = Αναθεώρηση υλικού
dongle-status-connected = Συνδεδεμένο
dongle-status-disconnected = αποσυνδεδεμένο
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Επιστροφή στη λίστα ανιχνευτών
dongle-settings-title = Ρυθμίσεις dongle
dongle-settings-name_section = Όνομα dongle
dongle-settings-name_section-description = Δώστε του ένα χαριτωμένο παρατσούκλι :3
dongle-settings-name_section-placeholder = Το USB μαραφέτι της Futura
dongle-settings-update = Ενημέρωση τώρα
dongle-settings-update-title = Έκδοση υλικολογισμικού
dongle-settings-paired_trackers = Συζευγμένοι ανιχνευτές
dongle-settings-paired_trackers-empty = Δεν έχουν συζευχθεί ακόμη ανιχνευτές με αυτό το dongle.
dongle-settings-pair = Σύζευξη ανιχνευτή
dongle-settings-forget_tracker = Παράβλεψη
dongle-settings-forget_tracker_aria = Παράβλεψη { $name }
dongle-settings-telemetry-title = Ζωντανή τηλεμετρία
dongle-settings-telemetry-select_trackers = Επιλογή ανιχνευτών
dongle-settings-telemetry-select_trackers-summary = { $count } από { $total } ανιχνευτές
dongle-settings-telemetry-show_min_max = Ελάχ./Μέγ.
dongle-settings-telemetry-chart_rssi = Ισχύς σήματος (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Απώλεια πακέτων · %
dongle-settings-telemetry-chart_gaps = Συμβάντα κενών απώλειας · Κενά πακέτων σχετικά με το TPS
dongle-settings-telemetry-footnote = Τα συμβάντα κενών απώλειας επισημαίνουν περιοχές όπου οι ενημερώσεις πακέτων καθυστέρησαν σε σχέση με τον ρυθμό TPS του ανιχνευτή. Πιο σκούρα και φαρδιά σημάδια υποδεικνύουν μεγαλύτερη διάρκεια διακοπής.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Παύση ζωντανής ροής
dongle-settings-telemetry-live-resume = Συνέχιση ζωντανής ροής

## Tracker part card info
tracker-part_card-unassigned = Μη εκχωρημένο

## Body assignment menu
body_assignment_menu = Πού θέλετε να είναι αυτός ο ανιχνευτής;
body_assignment_menu-description = Επιλέξτε μια θέση στην οποία θέλετε να εκχωρηθεί ο ανιχνευτής. Εναλλακτικά, μπορείτε να επιλέξετε να διαχειριστείτε όλους τους ανιχνευτές ταυτόχρονα αντί για έναν προς έναν.
body_assignment_menu-manage_trackers = Διαχείριση όλων των ανιχνευτών

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Προειδοποίηση:</b> Ένας ανιχνευτής λαιμού μπορεί να αποβεί θανατηφόρος αν σφιχτεί υπερβολικά·
    ο ιμάντας μπορεί να διακόψει την κυκλοφορία του αίματος προς το κεφάλι σας!
tracker_selection_menu-neck_warning-done = Κατανοώ τους κινδύνους
tracker_selection_menu-neck_warning-cancel = Ακύρωση

## Mounting menu
mounting_selection_menu = Προς τα πού είναι στραμμένος αυτός ο ανιχνευτής;
mounting_selection_menu-close = Κλείσιμο

## Sidebar settings
settings-advanced_section = Ρυθμίσεις για προχωρημένους
settings-sidebar-profiles = Προφίλ
settings-profiles-settings = Προφίλ ρυθμίσεων
settings-profiles-settings-description = Η διαμόρφωσή σας: ανιχνευτές, έξοδοι, επαναφορές, συντομεύσεις πλήκτρων και κάθε άλλη ρύθμιση. Η εναλλαγή εφαρμόζεται αμέσως.
settings-profiles-user = Προφίλ χρηστών
settings-profiles-user-description = Το άτομο που φοράει τους ανιχνευτές: ύψος και αναλογίες σώματος.
settings-profiles-new_settings = Νέο προφίλ
settings-profiles-new_user = Νέο προφίλ
settings-profiles-default_name = Προφίλ { $n }
settings-profiles-start_from = Έναρξη από
settings-profiles-start_from-defaults = Προεπιλογές
settings-profiles-start_from-copy = Αντίγραφο του { $name }
settings-profiles-name = Όνομα προφίλ
settings-profiles-create = Δημιουργία
settings-profiles-save = Αποθήκευση
settings-profiles-cancel = Ακύρωση
settings-profiles-rename = Μετονομασία
settings-profiles-duplicate = Δημιουργία αντιγράφου
settings-profiles-delete = Διαγραφή
settings-profiles-delete-active = Επιλέξτε ένα άλλο προφίλ για να διαγράψετε αυτό
settings-profiles-delete_action = Διαγραφή
settings-profiles-delete_confirm = Διαγραφή του «{ $name }»; Αυτή η ενέργεια δεν μπορεί να αναιρεθεί.
settings-profiles-copy_name = { $name } αντίγραφο
settings-profiles-error-invalid_kind = Λείπει ο τύπος προφίλ.
settings-profiles-error-invalid_name = Τα ονόματα μπορούν να περιέχουν μόνο γράμματα, αριθμούς, κενά, - και _, έως 64 χαρακτήρες.
settings-profiles-error-already_exists = Υπάρχει ήδη ένα προφίλ με αυτό το όνομα.
settings-profiles-error-not_found = Αυτό το προφίλ δεν υπάρχει πλέον.
settings-profiles-error-is_active = Το επιλεγμένο προφίλ δεν μπορεί να διαγραφεί. Επιλέξτε πρώτα ένα άλλο.
settings-sidebar-search = Αναζήτηση ρυθμίσεων και σελίδων
settings-sidebar-search-empty = Δεν βρέθηκε τίποτα που να ταιριάζει με την αναζήτησή σας
settings-sidebar-search-hint = Πληκτρολογήστε για αναζήτηση σε όλες τις ρυθμίσεις και σελίδες
settings-sidebar-search-navigate = Πλοήγηση
settings-sidebar-search-open = Άνοιγμα
settings-sidebar-search-close = Κλείσιμο
settings-search-section-page = Σελίδα
settings-search-manual_proportions = Χειροκίνητες αναλογίες
settings-sidebar-general = Γενικά
settings-sidebar-outputs = Έξοδοι
settings-sidebar-routing = Δρομολόγηση οστών
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Επαναφορές
settings-sidebar-continuous_calibration = Συνεχής βαθμονόμηση
settings-sidebar-tracking = Παρακολούθηση
settings-sidebar-trackers = Ανιχνευτές
settings-sidebar-interface = Διεπαφή
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap και VMC
settings-sidebar-utils = Εργαλεία
settings-sidebar-serial = Σειριακή κονσόλα USB
settings-sidebar-logs = Αρχεία καταγραφής
settings-sidebar-appearance = Εμφάνιση
settings-sidebar-home = Αρχική οθόνη
settings-sidebar-checklist = Λίστα ελέγχου παρακολούθησης
settings-sidebar-behavior = Συμπεριφορά
settings-sidebar-firmware-tool = Εργαλείο υλικολογισμικού DIY
settings-sidebar-vrc_warnings = Προειδοποιήσεις ρυθμίσεων VRChat
settings-sidebar-advanced = Για προχωρημένους

## Bone routing settings
settings-routing = Δρομολόγηση οστών
settings-routing-description = Επιλέξτε τι στέλνει κάθε έξοδος.
    Τα SteamVR/Monado, VRChat OSC και VMC μπορούν να λαμβάνουν διαφορετικό σύνολο μερών του σώματος το καθένα.
settings-routing-mode = Λειτουργία δρομολόγησης
settings-routing-automatic-label = Αυτόματη δρομολόγηση
settings-routing-automatic-description = Στέλνει κάθε οστό στην καλύτερη έξοδο ώστε να μη στέλνεται τίποτα διπλά. Απενεργοποιήστε το για να επιλέξετε μόνοι σας τις εξόδους για κάθε οστό.
settings-routing-bone = Οστό
settings-routing-cell-required = Υποχρεωτικό για αυτή την έξοδο
settings-routing-cell-unavailable = Η έξοδος δεν είναι διαθέσιμη σε αυτή την πλατφόρμα
settings-routing-cell-duplicate = Το οστό δρομολογείται σε πολλαπλές εξόδους, κάτι που μπορεί να εμφανίσει διπλούς ανιχνευτές στις εφαρμογές
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] δρομολογείται
    *[other] δρομολογούνται
    } σε πολλαπλές εξόδους ({ $outputs }), κάτι που μπορεί να εμφανίσει διπλούς ανιχνευτές στις εφαρμογές.
settings-routing-outputs = Έξοδοι
settings-routing-bones = Οστά
settings-routing-bones-description = Απενεργοποιήστε την αυτόματη δρομολόγηση για να επιλέξετε μόνοι σας τα οστά για κάθε έξοδο.
settings-routing-legend-sent = Στέλνεται
settings-routing-legend-not_sent = Υποστηρίζεται, δεν στέλνεται
settings-routing-legend-unsupported = Δεν υποστηρίζεται
settings-routing-legend-editable = Δυνατότητα εναλλαγής
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = Δρομολογήθηκαν { $routed } από { $accepts } οστά
settings-routing-output-badge-sending = Αποστολή
settings-routing-output-sending-description = Συνδεδεμένο και λαμβάνει οστά.
settings-routing-output-badge-stopped = Δεν εκτελείται
settings-routing-output-stopped-description = Το πρόγραμμα οδήγησης SteamVR ή Monado δεν είναι συνδεδεμένο.
settings-routing-output-badge-idle = Αδρανές
settings-routing-output-idle-description = Ενεργοποιημένο, αλλά δεν έχει βρεθεί απομακρυσμένο τελικό σημείο.
settings-routing-output-badge-off = Ανενεργό
settings-routing-output-off-description = Απενεργοποιημένο στις ρυθμίσεις του.
settings-routing-output-badge-empty = Καμία δρομολόγηση
settings-routing-output-empty-description = Ενεργοποιημένο, αλλά δεν έχουν δρομολογηθεί οστά σε αυτό.
settings-routing-output-badge-unavailable = Μη διαθέσιμο
settings-routing-output-unavailable-description = Η έξοδος δεν είναι διαθέσιμη σε αυτή την πλατφόρμα.
settings-routing-group-spine = Σπονδυλική στήλη & κορμός
settings-routing-group-legs = Πόδια
settings-routing-group-arms = Χέρια
settings-routing-group-fingers = Δάχτυλα
settings-routing-row-left_fingers = Αριστερά δάχτυλα
settings-routing-row-right_fingers = Δεξιά δάχτυλα
settings-routing-group-toes = Δάχτυλα ποδιών
settings-routing-row-left_toes = Αριστερά δάχτυλα ποδιών
settings-routing-row-right_toes = Δεξιά δάχτυλα ποδιών
settings-routing-hands-warning = Όταν είναι συνδεδεμένο ένα συμβατό χειριστήριο, το { -app-name } παρέχει δεδομένα για τις αρθρώσεις των δαχτύλων που παρακολουθούνται. Αν δεν υπάρχει χειριστήριο, τη θέση του παίρνει ένα εικονικό χέρι.
settings-routing-hands-question = Να σταλούν τα δεδομένα αυτού του χεριού στο SteamVR;
settings-routing-hands-warning-cancel = Ακύρωση
settings-routing-hands-warning-done = Δρομολόγηση χεριών
settings-routing-skeletal_hands = Για παρακολούθηση των δαχτύλων, στείλτε τα δεδομένα του χεριού στο SteamVR. Τα συμβατά χειριστήρια διατηρούν τις λειτουργίες τους και παρέχουν δεδομένα για τις αρθρώσεις που δεν παρακολουθούνται.
settings-routing-legs-foot_merge_note = Για εξόδους εικονικών ανιχνευτών, οι ανιχνευτές αστραγάλου (κνήμης) και ποδιού συνδυάζονται σε έναν ανιχνευτή ποδιού ανά πόδι, οπότε ενδέχεται να στέλνονται λιγότεροι από όσους φοράτε. Το VMC εξακολουθεί να στέλνει κνήμη και πόδι ξεχωριστά.
settings-routing-virtual_hand_suppressed-note = Η παρακολούθηση δακτύλων συνεχίζεται κατά την εφεδρική παρακολούθηση χειριστηρίου. Χωρίς χειριστήριο, το εικονικό χέρι χρειάζεται IMU στον καρπό και αισθητήρα σε δάκτυλο του ίδιου χεριού.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Ρυθμίσεις για το πρόγραμμα οδήγησης SlimeVR, που χρησιμοποιείται τόσο από το SteamVR όσο και από το Monado.
settings-driver-output_group = Έξοδος
settings-driver-data_group = Απεσταλμένα δεδομένα
settings-driver-enable = Ενεργοποίηση
settings-driver-enable-description = Αποστολή και λήψη των ανιχνευτών σας από το SteamVR ή το Monado μέσω του προγράμματος οδήγησης SlimeVR. Αν είναι απενεργοποιημένο, δεν θα μπορούν να συνδεθούν καθόλου με το { -app-name }.
settings-driver-status-title = Κατάσταση
settings-driver-status-connection = Σύνδεση προγράμματος οδήγησης
settings-driver-status-badge-connected = Συνδεδεμένο
settings-driver-status-badge-waiting = Αναμονή
settings-driver-status-badge-disabled = Ανενεργό
settings-driver-status-badge-unavailable = Μη διαθέσιμο
settings-driver-status-badge-not_sending = Δεν στέλνει
settings-driver-status-connection-connected = Ένα πρόγραμμα οδήγησης είναι συνδεδεμένο και λαμβάνει τους ανιχνευτές σας.
settings-driver-status-connection-input_only = Η έξοδος εικονικών ανιχνευτών είναι απενεργοποιημένη· η είσοδος headset και χειριστηρίων παραμένει ενεργή.
settings-driver-status-connection-no_trackers = Ένα πρόγραμμα οδήγησης είναι συνδεδεμένο, αλλά δεν αποστέλλονται εικονικοί ανιχνευτές.
settings-driver-status-connection-waiting = Αναμονή για σύνδεση του SteamVR ή του Monado μέσω του προγράμματος οδήγησης SlimeVR.
settings-driver-status-connection-disabled = Είναι απενεργοποιημένο, οπότε τίποτα δεν μπορεί να συνδεθεί.
settings-driver-status-connection-unavailable = Αυτή η έξοδος δεν υπάρχει σε αυτή την πλατφόρμα.
settings-driver-status-trackers = Εικονικοί ανιχνευτές
settings-driver-status-trackers-count =
    { $count ->
    [one] 1 εικονικός ανιχνευτής
    *[other] { $count } εικονικοί ανιχνευτές
    }
settings-driver-status-trackers-off = Η έξοδος ανιχνευτών προς το SteamVR είναι απενεργοποιημένη. Η είσοδος headset και χειριστηρίων παραμένει ενεργή.
settings-driver-status-trackers-empty-auto = Δεν υπάρχουν διαθέσιμοι εικονικοί ανιχνευτές για αυτόματη αποστολή. Ελέγξτε τις αντιστοιχίσεις ανιχνευτών και τη «Δρομολόγηση οστών».
settings-driver-status-trackers-empty-manual = Δεν αποστέλλονται εικονικοί ανιχνευτές αυτή τη στιγμή. Ελέγξτε τα επιλεγμένα οστά στη «Δρομολόγηση οστών» και τις ρυθμίσεις παρακολούθησης χεριών.
settings-driver-foot_merge_note = Οι ανιχνευτές αστραγάλου (κνήμης) και ποδιού συνδυάζονται σε έναν ανιχνευτή ποδιού ανά πόδι, οπότε το SteamVR / Monado μπορεί να εμφανίζει λιγότερους ανιχνευτές από όσους φοράτε.
settings-driver-bones = Απεσταλμένα οστά
settings-driver-bones-description = Τα οστά που στέλνει αυτή η έξοδος ρυθμίζονται στη Δρομολόγηση οστών.
settings-driver-bones-link = Άνοιγμα Δρομολόγησης οστών
settings-driver-velocity = Αποστολή ταχύτητας
settings-driver-velocity-description = Αποστολή δεδομένων γραμμικής και γωνιακής ταχύτητας στο πρόγραμμα οδήγησης. Επιτρέπει την πρόβλεψη στάσης ανιχνευτή στο SteamVR/Monado και συμβατότητα με εφαρμογές που αναμένουν αυτά τα δεδομένα.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Εφεδρική παρακολούθηση χειριστηρίων
settings-driver-controller_fallback-description = Οδηγήστε τα χειριστήρια SteamVR από βαθμονομημένους ανιχνευτές IMU βραχίονα και χεριού όταν χαθεί ή αποκλίνει η οπτική παρακολούθηση. Απαιτεί το ενσωματωμένο πρόγραμμα οδήγησης OpenVR του { -app-name }.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Ενεργοποίηση εφεδρικής παρακολούθησης χειριστηρίων
settings-driver-controller_fallback-enable-description = Απαιτεί βαθμονομημένους ανιχνευτές IMU άνω βραχίονα, πήχη και χεριού σε κάθε υποστηριζόμενο χέρι καθώς και ένα headset 6DoF. Εκτελέστε μια Πλήρη επαναφορά κρατώντας τα παρακολουθούμενα χειριστήριά σας για να αντιστοιχίσετε τη σταθερή μετατόπιση.
settings-driver-controller_fallback-deadzone = Νεκρή ζώνη στάσης
settings-driver-controller_fallback-deadzone-description = Όριο απόστασης μεταξύ θέσης IMU και θέσης χειριστηρίου πριν αναλάβει η εφεδρεία.
settings-driver-controller_fallback-interpolation = Ομαλή μεταβίβαση
settings-driver-controller_fallback-interpolation-description = Ομαλή ανάμειξη θέσης και περιστροφής του χειριστηρίου κατά την είσοδο και έξοδο από την εφεδρεία εντός του εύρους παρεμβολής.
settings-driver-controller_fallback-interpolation_range = Εύρος παρεμβολής
settings-driver-controller_fallback-interpolation_range-description = Μέγιστη απόσταση στην οποία εφαρμόζεται η ανάμειξη μεταβίβασης. Μεγαλύτερα άλματα μεταβαίνουν ακαριαία.
steamvr-fingers-reconnect-left = Για να ενεργοποιήσετε την παρακολούθηση των δαχτύλων, απενεργοποιήστε και ενεργοποιήστε ξανά το αριστερό χειριστήριο.
steamvr-fingers-reconnect-right = Για να ενεργοποιήσετε την παρακολούθηση των δαχτύλων, απενεργοποιήστε και ενεργοποιήστε ξανά το δεξί χειριστήριο.
steamvr-fingers-reconnect-both = Για να ενεργοποιήσετε την παρακολούθηση των δαχτύλων, απενεργοποιήστε και ενεργοποιήστε ξανά και τα δύο χειριστήρια.
settings-driver-controller_fallback-left_hand = Αριστερό χειριστήριο
settings-driver-controller_fallback-right_hand = Δεξί χειριστήριο
settings-driver-controller_fallback-virtual_hand_suppressed = Ο εικονικός ανιχνευτής καρπού είναι σε παύση για να μη στέλνει διπλές στάσεις. Η παρακολούθηση δακτύλων παραμένει διαθέσιμη.
settings-driver-controller_fallback-hook-peer_unsupported = Το συνδεδεμένο πρόγραμμα οδήγησης δεν υποστηρίζει επεκτάσεις Εφεδρικής παρακολούθησης χειριστηρίων. Μεταβείτε στο ενσωματωμένο πρόγραμμα οδήγησης OpenVR του { -app-name }.
settings-driver-controller_fallback-hook-runtime_unsupported = Η υποκλοπή στάσης χειριστηρίου δεν υποστηρίζεται σε αυτήν την αρχιτεκτονική πλατφόρμας.
settings-driver-controller_fallback-hook-install_failed = Δεν ήταν δυνατή η εγκατάσταση του hook στάσης χειριστηρίου SteamVR σε αυτή τη συνεδρία.
settings-driver-controller_fallback-state-unavailable = Μη διαθέσιμο
settings-driver-controller_fallback-state-checking = Έλεγχος
settings-driver-controller_fallback-state-needs_full_reset = Απαιτείται πλήρης επαναφορά
settings-driver-controller_fallback-state-pairing = Σύζευξη
settings-driver-controller_fallback-state-armed = Σε ετοιμότητα
settings-driver-controller_fallback-state-overriding = Εφεδρεία ενεργή
settings-driver-controller_fallback-state-recovering = Επιστροφή ελέγχου
settings-driver-controller_fallback-state-suspended = Σε αναστολή
settings-driver-controller_fallback-state_desc-unavailable = Η εφεδρεία δεν είναι ενεργή για αυτό το χέρι.
settings-driver-controller_fallback-state_desc-checking = Επαλήθευση του συστήματος συντεταγμένων του χειριστηρίου έναντι του SteamVR πριν από την ετοιμότητα.
settings-driver-controller_fallback-state_desc-needs_full_reset = Εκτελέστε μια Πλήρη επαναφορά κρατώντας το παρακολουθούμενο χειριστήριο για να αντιστοιχίσετε τη μετατόπιση.
settings-driver-controller_fallback-state_desc-pairing = Κρατήστε το σταθερό για λίγο ώστε να κλειδώσει η μετατόπιση μεταξύ χειριστηρίου και χεριού.
settings-driver-controller_fallback-state_desc-armed = Παρακολούθηση της οπτικής ανίχνευσης χειριστηρίου· έτοιμο να αναλάβει σε περίπτωση απώλειας.
settings-driver-controller_fallback-state_desc-overriding = Οδήγηση της στάσης του χειριστηρίου από τους ανιχνευτές IMU βραχίονα και χεριού σας.
settings-driver-controller_fallback-state_desc-recovering = Ομαλή επαναφορά στην εγγενή παρακολούθηση χειριστηρίου.
settings-driver-controller_fallback-state_desc-suspended = Προσωρινά σε παύση ενώ η παρακολούθηση είναι σε παύση ή τα δεδομένα IMU είναι παρωχημένα.
settings-driver-controller_fallback-availability-missing_hand_imu = Αντιστοιχίστε έναν φυσικό ανιχνευτή IMU σε αυτό το χέρι.
settings-driver-controller_fallback-availability-missing_arm_imu = Αντιστοιχίστε φυσικούς ανιχνευτές IMU άνω βραχίονα και πήχη σε αυτή την πλευρά.
settings-driver-controller_fallback-availability-needs_imu_calibration = Ολοκληρώστε πρώτα μια Πλήρη επαναφορά για να βαθμονομήσετε τα IMU βραχίονα και χεριού.
settings-driver-controller_fallback-availability-source_unavailable = Ένας ή περισσότεροι ανιχνευτές IMU βραχίονα/χεριού είναι εκτός σύνδεσης ή μη διαθέσιμοι.
settings-driver-controller_fallback-availability-no_positional_head = Αναμονή για ζωντανή θέση headset 6DoF.
settings-driver-controller_fallback-availability-depends_on_controller = Η αλυσίδα βραχίονα εξαρτάται από χειριστήριο SteamVR· αντιστοιχίστε φυσικά IMU για να αποφύγετε βρόχο ανάδρασης.
settings-driver-controller_fallback-availability-paused = Η παρακολούθηση είναι προσωρινά σε παύση.
settings-driver-controller_fallback-availability-reset_in_progress = Επαναφορά σε εξέλιξη.
settings-driver-controller_fallback-reason-tracking_lost = Χάθηκε η εγγενής παρακολούθηση χειριστηρίου· οδήγηση από IMU.
settings-driver-controller_fallback-reason-stalled = Η εγγενής ροή στάσης χειριστηρίου σταμάτησε· οδήγηση από IMU.
settings-driver-controller_fallback-reason-diverged = Η στάση του χειριστηρίου απέκλινε πέρα από τη νεκρή ζώνη· οδήγηση από IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = Κινήστε ελαφρά το χειριστήριο εντός πεδίου όρασης για να επιβεβαιώσετε την επαναφορά της οπτικής παρακολούθησης.
settings-driver-controller_fallback-reason-native_model_disagreement = Το εγγενές χειριστήριο κινείται ομαλά αλλά διαφωνεί με τη στάση IMU· επαναβαθμονομήστε με Πλήρη επαναφορά.
settings-driver-controller_fallback-reason-transform_mismatch = Ο αυτοέλεγχος πλαισίου χειριστηρίου δεν ταίριαξε με τις ακατέργαστες στάσεις του SteamVR· η παράκαμψη απενεργοποιήθηκε για ασφάλεια.
settings-driver-controller_fallback-reason-no_controller = Δεν εντοπίστηκε συνδεδεμένο χειριστήριο SteamVR για αυτό το χέρι.
settings-driver-controller_fallback-reason-space_unknown = Αναμονή για τον μετασχηματισμό όρθιου χώρου παιχνιδιού του SteamVR.
settings-driver-controller_fallback-reason-source_stale = Η ροή στάσης IMU βραχίονα/χεριού έληξε· ο έλεγχος επιστράφηκε στην εγγενή παρακολούθηση.
settings-driver-controller_fallback-reason-budget_exhausted = Έληξε το χρονικό όριο σύντομης απόκρυψης. Αναμονή για επαναφορά της ζωντανής παρακολούθησης του χειριστηρίου.
settings-driver-controller_fallback-mode-two_imu_armed = Οι IMU στον βραχίονα και το αντιβράχιο είναι έτοιμες να αναλάβουν σε σύντομη απόκρυψη.
settings-driver-controller_fallback-mode-two_imu_overriding = Οι IMU στον βραχίονα και το αντιβράχιο αναλαμβάνουν την παρακολούθηση κατά τη σύντομη απόκρυψη.

## Tracker mechanics
settings-general-mounting_method = Μέθοδος βαθμονόμησης τοποθέτησης
settings-general-mounting_method-pose_only = Χρησιμοποιείται μόνο από τη βαθμονόμηση τοποθέτησης με στάση.
settings-general-mounting_method-description = Ποια μέθοδο βαθμονόμησης τοποθέτησης θα χρησιμοποιηθεί για τη βαθμονόμηση του προσανατολισμού τοποθέτησης των ανιχνευτών σας.
settings-general-tracker_mechanics-filtering = Φιλτράρισμα
settings-general-tracker_mechanics-filtering-smoothing-strength = Ένταση εξομάλυνσης
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Εξομαλύνει την κίνηση. Ορίστε σε 0 για απενεργοποίηση.
settings-general-tracker_mechanics-filtering-prediction-strength = Ένταση πρόβλεψης
settings-general-tracker_mechanics-filtering-prediction-strength-description = Αντισταθμίζει την καθυστέρηση. Ορίστε σε 0 για απενεργοποίηση.
settings-general-fk_settings-reset_behaviour_group = Συμπεριφορά επαναφοράς
settings-general-tracker_mechanics-yaw-reset-smooth-time = Χρόνος εξομάλυνσης επαναφοράς εκτροπής (yaw)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Εξομαλύνει τις περιστροφές των ανιχνευτών κατά την επαναφορά εκτροπής (yaw). 0s απενεργοποιεί την εξομάλυνση.
settings-general-tracker_mechanics-save_mounting_reset = Αποθήκευση αυτόματης βαθμονόμησης τοποθέτησης
settings-general-tracker_mechanics-save_mounting_reset-description = Αποθηκεύει την αυτόματη βαθμονόμηση τοποθέτησης για τους ανιχνευτές μεταξύ επανεκκινήσεων. Χρήσιμο
    όταν φοράτε στολή όπου οι ανιχνευτές δεν μετακινούνται μεταξύ συνεδριών. <b>Δεν συνιστάται για απλούς χρήστες!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Αυτόματη επαναφορά εκτροπής σε κατάκλιση
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Ευθυγραμμίζει αυτόματα την οριζόντια εκτροπή χρησιμοποιώντας τους διαμήκεις άξονες του κεφαλιού και των οστών όταν είστε ξαπλωμένοι ανάσκελα ή στο πλάι.
    Κρατήστε τα πόδια ίσια και το πηγούνι ουδέτερο κατά την επαναφορά στο πλάι.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = Σε iPad με chip σειράς M, ενεργοποιήστε το SlimeNRF στις Ρυθμίσεις → Γενικά → Προγράμματα οδήγησης.
hid-forward-title = Απομακρυσμένοι δέκτες
hid-forward-description = Λήψη ή προώθηση δεκτών USB SlimeNRF μέσω του δικτύου.
hid-forward-host = Λήψη
hid-forward-relay = Προώθηση
hid-forward-host-help = Χρησιμοποιήστε δέκτες συνδεδεμένους σε άλλη συσκευή. Ξεκινήστε την ακρόαση και συζεύξτε τις συσκευές.
hid-forward-relay-help = Προωθήστε τους δέκτες USB σε αξιόπιστο υπολογιστή. Μπορεί να τους ελέγχει και να ενημερώνει το υλικολογισμικό τους.
hid-forward-name = Όνομα συσκευής
hid-forward-port = Θύρα UDP
hid-forward-port-error = Εισαγάγετε θύρα από 1 έως 65535.
hid-forward-target = Διεύθυνση υπολογιστή ή σύνδεσμος σύζευξης
hid-forward-search = Εύρεση υπολογιστών
hid-forward-searching = Αναζήτηση υπολογιστών στο δίκτυο…
hid-forward-verify = Συγκρίνετε τους κωδικούς στις δύο συσκευές. Κάντε σύζευξη μόνο αν ταιριάζουν.
hid-forward-match = Οι κωδικοί ταιριάζουν
hid-forward-reject = Απόρριψη
hid-forward-wait = Αναμονή για την άλλη συσκευή…
hid-forward-link-help = Χρησιμοποιήστε τη διεύθυνση για μη αυτόματη σύζευξη ή στείλτε ιδιωτικά σύνδεσμο μίας χρήσης. Ο νέος σύνδεσμος ακυρώνει τον προηγούμενο.
hid-forward-copy = Αντιγραφή συνδέσμου σύζευξης
hid-forward-cancel-link = Ακύρωση συνδέσμου
hid-forward-trusted = Αξιόπιστες συσκευές
hid-forward-forget = Να ξεχαστεί η συσκευή «{ $name }»;
hid-forward-remote = Απομακρυσμένος
hid-forward-network = Απώλειες δικτύου { $loss }
hid-forward-radio = Ασύρματες απώλειες { $loss }
hid-forward-jitter = Διακύμανση { $time }
hid-forward-redundancy = Πλεονασμός { $mode }
hid-forward-permission = Πρόσβαση στο τοπικό δίκτυο
hid-forward-permission-help = Επιτρέψτε την πρόσβαση για εύρεση συσκευών και σύνδεση σε υπολογιστή του δικτύου.
hid-forward-allow = Να επιτρέπεται
hid-forward-awake = Διατήρηση ενεργής οθόνης κατά την προώθηση
hid-forward-awake-help = Το Wi-Fi χαμηλής καθυστέρησης λειτουργεί μόνο με την εφαρμογή στο προσκήνιο και την οθόνη αναμμένη.
hid-forward-active = Ενεργοί ιχνηλάτες και προωθούμενοι δέκτες · { $count }
hid-forward-invalid-target = Εισαγάγετε έγκυρη διεύθυνση και θύρα υπολογιστή ή σύνδεσμο σύζευξης.
hid-forward-denied = Η σύζευξη απορρίφθηκε ή έληξε. Ξεκινήστε ξανά και στις δύο συσκευές.
hid-forward-pin-changed = Η ταυτότητα του κεντρικού υπολογιστή άλλαξε. Ελέγξτε τη συσκευή πριν διαγράψετε την αποθηκευμένη ταυτότητα.
hid-forward-interfaces = Διαθέσιμες διεπαφές
hid-forward-redundancy-mode = Πλεονασμός κίνησης
hid-forward-redundancy-mode-help = Η αυτόματη λειτουργία ενεργοποιεί αντίγραφα πακέτων μόνο όταν εντοπίζεται απώλεια δικτύου. Επιβάλετε σταθερό επίπεδο για θορυβώδες Wi-Fi ή δοκιμές.
hid-forward-redundancy-auto = Αυτόματο
hid-forward-redundancy-off = Ανενεργό
hid-forward-redundancy-copy1 = Επιβολή Copy-1
hid-forward-redundancy-copy2 = Επιβολή Copy-2
hid-forward-battery = Χρήση μπαταρίας στο παρασκήνιο
hid-forward-battery-restricted = Βελτιστοποιημένη
hid-forward-battery-unrestricted = Χωρίς περιορισμούς
hid-forward-battery-restricted-help = Η βελτιστοποίηση μπαταρίας μπορεί να διακόψει ή να αποσυνδέσει την προώθηση όταν σβήσει η οθόνη. Επιτρέψτε απεριόριστη λειτουργία στο παρασκήνιο για αξιόπιστη προώθηση με σβηστή οθόνη.
hid-forward-battery-unrestricted-help = Η απεριόριστη λειτουργία στο παρασκήνιο είναι ενεργή. Ορισμένες συσκευές ενδέχεται να περιορίζουν ακόμα την καθυστέρηση Wi-Fi ή την τροφοδοσία USB με σβηστή οθόνη.
hid-forward-battery-allow = Να επιτρέπεται χωρίς περιορισμούς
hid-forward-service-inactive = Η υπηρεσία παρακολούθησης προσκηνίου του Android δεν εκτελείται. Ανοίξτε ξανά την εφαρμογή ή επιτρέψτε ειδοποιήσεις και δραστηριότητα παρασκηνίου στις ρυθμίσεις συστήματος.
settings-general-tracker_mechanics-magnetometer_group = Μαγνητόμετρο · Ανιχνευτές Wi-Fi
settings-general-tracker_mechanics-connection_group = Σύνδεση
settings-general-tracker_mechanics-use_mag_on_all_trackers = Χρήση μαγνητομέτρου σε όλους τους ανιχνευτές IMU που το υποστηρίζουν
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Χρησιμοποιεί το μαγνητόμετρο σε όλους τους ανιχνευτές που διαθέτουν συμβατό υλικολογισμικό, μειώνοντας την απόκλιση σε σταθερά μαγνητικά περιβάλλοντα.
    Μπορεί να απενεργοποιηθεί ανά ανιχνευτή στις ρυθμίσεις του. <b>Παρακαλούμε μην απενεργοποιείτε κανέναν ανιχνευτή κατά την εναλλαγή αυτής της ρύθμισης!</b>
settings-general-tracker_mechanics-trackers_over_usb = Ανιχνευτές μέσω USB
settings-general-tracker_mechanics-trackers_over_usb-description = Ενεργοποιεί τη λήψη δεδομένων ανιχνευτών HID μέσω USB. Βεβαιωθείτε ότι οι συνδεδεμένοι ανιχνευτές έχουν ενεργοποιημένη τη <b>σύνδεση μέσω HID</b>!
settings-general-tracker_mechanics-timeout_delay = Καθυστέρηση λήξης χρονικού ορίου
settings-general-tracker_mechanics-timeout_delay-description = Πόσος χρόνος θα περάσει μέχρι ένας ανιχνευτής να επισημανθεί ως «{ tracker-status-disconnected }» όταν χαθεί η σύνδεση.
settings-continuous_calibration-description = Κάθε ανιχνευτής 6 αξόνων διορθώνει τη δική του απόκλιση κατεύθυνσης (yaw) όταν είναι ακίνητος. Κατά την κίνηση, η βαθμονόμηση χρησιμοποιεί την κίνηση των αρθρώσεων και τη μετατόπιση του κορμού. Οι γρήγορες στροφές και οι κρούσεις διακόπτουν προσωρινά τις διορθώσεις των ποδιών. Οι ανιχνευτές με μαγνητόμετρο ή οπτική αναφορά διατηρούν τη δική τους κατεύθυνση.
settings-continuous_calibration-enabled-label = Ενεργοποίηση συνεχούς βαθμονόμησης
settings-continuous_calibration-enabled-label-description = Ενεργοποιήστε ή απενεργοποιήστε την αυτόματη σταθεροποίηση της απόκλισης yaw για όλους τους ανιχνευτές IMU 6 αξόνων. Η απενεργοποίηση διαγράφει τις διορθώσεις κατεύθυνσης που έχει μάθει η βαθμονόμηση.
settings-continuous_calibration-status_group = Κατάσταση
settings-continuous_calibration-status-correction = Διόρθωση
settings-continuous_calibration-status-position = Τρέχουσα ανιχνευμένη θέση
settings-continuous_calibration-position-unknown = Δεν αναγνωρίζεται
settings-continuous_calibration-position-standing = Όρθια στάση
settings-continuous_calibration-position-sitting = Καθιστή στάση
settings-continuous_calibration-position-flat = Στο πάτωμα
settings-continuous_calibration-position-kneeling = Γονατιστή στάση
settings-continuous_calibration-trackers-missing = Δεν υπάρχει ιχνηλάτης για: { $parts }.
settings-continuous_calibration-status-badge-disabled = Ανενεργό
settings-continuous_calibration-status-badge-correcting = Ενεργή
settings-continuous_calibration-status-badge-not_correcting = Χωρίς διόρθωση
settings-continuous_calibration-status-text-disabled = Ενεργοποιήστε τη συνεχή βαθμονόμηση για αυτόματη σταθεροποίηση της απόκλισης yaw των IMU 6 αξόνων.
settings-continuous_calibration-status-text-correcting = Η βαθμονόμηση διατηρεί την τελευταία διόρθωση όταν η κίνηση δυσκολεύει τη μέτρηση της απόκλισης.
settings-continuous_calibration-trackers_group = Ενεργοί ιχνηλάτες
settings-continuous_calibration-tracker-tracking = Παρακολούθηση
settings-continuous_calibration-tracker-bypass-mag = Μαγνητόμετρο
settings-continuous_calibration-tracker-bypass-ref = Οπτική αναφορά
settings-continuous_calibration-tracker-none = Δεν έχουν συνδεθεί ακόμη εκχωρημένοι ιχνηλάτες.
settings-continuous_calibration-tracker-sigma = Αβεβαιότητα ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Τοποθέτηση ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Οι ιχνηλάτες που κινούνται δεν διορθώνονται σε αυτή τη στάση.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Έτοιμη
settings-continuous_calibration-status-badge-pose-not_recorded = Μη καταγεγραμμένη
settings-continuous_calibration-status-badge-pose-disabled = Απενεργοποιημένη
settings-continuous_calibration-status-badge-pose-unknown = Μη αναγνωρισμένη
settings-continuous_calibration-status-pose-ready = Οι ιχνηλάτες που κινούνται μπορούν να διορθωθούν με αυτή τη στάση.
settings-continuous_calibration-status-pose-not_recorded = Καταγράψτε αυτή τη στάση ώστε οι ιχνηλάτες που κινούνται να μπορούν να διορθώνονται σε αυτήν.
settings-continuous_calibration-status-pose-disabled = Αυτή η στάση είναι απενεργοποιημένη, οπότε οι ιχνηλάτες που κινούνται δεν διορθώνονται σε αυτήν.
settings-continuous_calibration-status-pose-unknown = Η θέση σας δεν ταιριάζει με καμία στάση, οπότε οι ιχνηλάτες που κινούνται δεν διορθώνονται.
settings-continuous_calibration-status-largest_correction = Μεγαλύτερη διόρθωση
settings-continuous_calibration-status-largest_correction-part = { $part }, από την τελευταία σας επαναφορά.
settings-continuous_calibration-status-largest_correction-none = Δεν διορθώθηκε κανένας ιχνηλάτης από την τελευταία σας επαναφορά.
settings-continuous_calibration-status-largest_correction-off = Δεν εφαρμόζεται καμία διόρθωση όταν η συνεχής βαθμονόμηση είναι ανενεργή.
settings-continuous_calibration-poses_group = Χαλαρές στάσεις
settings-continuous_calibration-poses_group-description = Η Διατήρηση ευθυγράμμισης πρέπει να γνωρίζει πώς αναπαύονται τα πόδια σας σε κάθε στάση στην οποία παίζετε. Καταγράψτε αυτές που χρησιμοποιείτε. Χρησιμοποιούνται μόνο τα πόδια και ο κορμός σας· τα χέρια σας μπορούν να βρίσκονται οπουδήποτε.
settings-continuous_calibration-pose-standing = Όρθια στάση
settings-continuous_calibration-pose-standing-description = Σταθείτε χαλαρά με τα πόδια σας στη φυσική τους στάση.
settings-continuous_calibration-pose-sitting = Καθιστή στάση σε καρέκλα
settings-continuous_calibration-pose-sitting-description = Καθίστε χαλαρά σε μια καρέκλα, με τα πέλματα να ακουμπούν στο πάτωμα.
settings-continuous_calibration-pose-flat = Καθιστή στο πάτωμα ή ξαπλωτή ανάσκελα
settings-continuous_calibration-pose-flat-description = Καθίστε χαλαρά στο πάτωμα με τα πόδια σας τεντωμένα μπροστά σας.
settings-continuous_calibration-badge-recorded = Καταγεγραμμένη
settings-continuous_calibration-badge-not_recorded = Μη καταγεγραμμένη
settings-continuous_calibration-badge-default = Προεπιλογή
settings-continuous_calibration-record = Καταγραφή
settings-continuous_calibration-record_again = Εκ νέου καταγραφή
settings-continuous_calibration-toggle-record_first = Καταγράψτε πρώτα αυτή τη στάση
settings-continuous_calibration-debug-label = Αποσφαλμάτωση
settings-continuous_calibration-debug-description = Συμπεριλάβετε τις ρυθμίσεις σας όταν αναφέρετε προβλήματα με τη συνεχή βαθμονόμηση.
settings-continuous_calibration-debug-copy-label = Αντιγραφή ρυθμίσεων στο πρόχειρο
settings-continuous_calibration-debug-copy-short = Αντιγραφή

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Ακύρωση
settings-continuous_calibration-recorder-step-trackers = Ιχνηλάτες
settings-continuous_calibration-recorder-step-full_reset = Πλήρης επαναφορά
settings-continuous_calibration-recorder-step-mounting = Βαθμονόμηση τοποθέτησης
settings-continuous_calibration-recorder-step-feet_mounting = Βαθμονόμηση ποδιών
settings-continuous_calibration-recorder-step-record = Καταγραφή στάσης
settings-continuous_calibration-recorder-trackers-intro = Η Διατήρηση ευθυγράμμισης χρειάζεται έναν ιχνηλάτη στήθους, μέσης ή γοφών, καθώς και ιχνηλάτες και στους δύο μηρούς και τους δύο αστραγάλους.
settings-continuous_calibration-recorder-trackers-assign = Αντιστοίχιση ιχνηλατών
settings-continuous_calibration-recorder-full_reset-intro = Οι στάσεις μετρώνται από βαθμονομημένους ιχνηλάτες, επομένως οι ιχνηλάτες σας χρειάζονται πρώτα μια πλήρη επαναφορά.
settings-continuous_calibration-recorder-mounting-intro = Η κατεύθυνση των ποδιών σας μετράται από τον τρόπο τοποθέτησης των ιχνηλατών, επομένως χρειάζονται πρώτα βαθμονόμηση.
settings-continuous_calibration-recorder-feet_mounting-intro = Οι γωνίες των πελμάτων σας μετρώνται από τον τρόπο τοποθέτησης των ιχνηλατών ποδιών, και τα πόδια σας διαθέτουν ξεχωριστή βαθμονόμηση.
settings-continuous_calibration-recorder-arms = Τα χέρια μπορούν να βρίσκονται οπουδήποτε.
settings-continuous_calibration-recorder-record-step-0 = 1. Πατήστε «Έναρξη» και, στη συνέχεια, πάρτε τη στάση.
settings-continuous_calibration-recorder-record-step-1 = 2. Μείνετε ακίνητοι. Η στάση αποθηκεύεται μόλις όλοι οι ιχνηλάτες σας παραμείνουν ακίνητοι.
settings-continuous_calibration-recorder-start = Έναρξη
settings-continuous_calibration-recorder-start_over = Εκκίνηση από την αρχή
settings-continuous_calibration-recorder-try_again = Δοκιμάστε ξανά
settings-continuous_calibration-recorder-redo_preparation = Επανάληψη προετοιμασίας
settings-continuous_calibration-recorder-live-hold = Κρατήστε τη στάση και διατηρήστε τους ιχνηλάτες σας ακίνητους.
settings-continuous_calibration-recorder-live-wrong_pose = Λάθος στάση.
settings-continuous_calibration-recorder-live-detected = Εντοπίστηκε: { $position }.
settings-continuous_calibration-recorder-live-not_still = Ορισμένοι ιχνηλάτες δεν παρέμειναν ακίνητοι.
settings-continuous_calibration-recorder-live-missing = Λείπουν ορισμένοι ιχνηλάτες.
settings-continuous_calibration-recorder-live-not_calibrated = Οι ιχνηλάτες σας χρειάζονται πρώτα επαναφορά.
settings-continuous_calibration-recorder-part-upper_body = Άνω σώμα
settings-continuous_calibration-recorder-state-still = Σε ακινησία
settings-continuous_calibration-recorder-state-moving = Σε κίνηση

## Keybinds Page
settings-keybinds-description = Αλλάξτε τους συνδυασμούς πλήκτρων για διάφορες συντομεύσεις
keybind_config-keybind_name = Συντόμευση
keybind_config-keybind_value = Συνδυασμός
keybind_config-keybind_delay = Καθυστέρηση (δευτερόλεπτα)
settings-keybinds_full-reset = Πλήρης επαναφορά
settings-keybinds_yaw-reset = Επαναφορά εκτροπής (yaw)
settings-keybinds_mounting-reset = Επαναφορά τοποθέτησης
settings-keybinds_feet-mounting-reset = Επαναφορά τοποθέτησης ποδιών
settings-keybinds_pause-tracking = Παύση παρακολούθησης
settings-keybinds_reset-all-button = Επαναφορά όλων
settings-keybinds-system-managed-description = Το περιβάλλον εργασίας σας διαχειρίζεται το ίδιο τις καθολικές συντομεύσεις, επομένως πρέπει να τις αλλάξετε από τις ρυθμίσεις του συστήματός σας.
settings-keybinds-open-system-settings-button = Άνοιγμα ρυθμίσεων συστήματος
settings-keybinds-system-managed-hint = Ρύθμιση στις ρυθμίσεις συστήματος
settings-keybinds-unsupported-description = Οι καθολικές συντομεύσεις πλήκτρων δεν υποστηρίζονται σε αυτή την πλατφόρμα.
settings-sidebar-keybinds = Συντομεύσεις πλήκτρων
settings-keybinds-recorder-modal-title = Αντιστοίχιση συντόμευσης για
settings-keybinds-recorder-modal-unbind-button = Αποδέσμευση
settings-keybinds-recorder-modal-done-button = Τέλος
settings-keybinds-recorder-modal-cancel-button = Ακύρωση
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Χρησιμοποιείται ήδη από: { $name }
settings-keybinds-click-to-record = Κάντε κλικ για καταγραφή συντόμευσης
settings-keybinds-change-shortcut = Κάντε κλικ για αλλαγή συντόμευσης
settings-keybinds-reset-single = Επαναφορά συντόμευσης στην προεπιλογή
settings-reset-single = Επαναφορά αυτής της ρύθμισης στην προεπιλογή
settings-keybinds-recorder-hint-recording = Κρατήστε πατημένα τα πλήκτρα που θέλετε και, στη συνέχεια, αφήστε τα
settings-keybinds-error-unsupported-key = Αυτό το πλήκτρο δεν μπορεί να χρησιμοποιηθεί σε συντόμευση
settings-keybinds-error-add-modifier = Κρατήστε πατημένο το Ctrl, Alt ή Super μαζί με αυτό το πλήκτρο

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Περιορισμός δαπέδου

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Διόρθωση ολίσθησης
settings-general-fk_settings-leg_tweak-toe_snap = Προσκόλληση δακτύλων
settings-general-fk_settings-leg_tweak-foot_plant = Σταθεροποίηση πέλματος
settings-general-fk_settings-leg_tweak-skating_correction-amount = Ένταση διόρθωσης ολίσθησης
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Μια υψηλότερη τιμή θα επιφέρει πιο έντονη διόρθωση εις βάρος της ακρίβειας κατά τη διάρκεια ορισμένων κινήσεων.
settings-general-fk_settings-leg_tweak-skating_correction-description = Διορθώνει την ολίσθηση των ποδιών, αλλά μπορεί να μειώσει την ακρίβεια κατά τη διάρκεια ορισμένων κινήσεων.
settings-general-fk_settings-leg_tweak-floor_clip-description = Αποτρέπει τη διείσδυση των ποδιών μέσα από το δάπεδο, μετακινώντας τα προς τα πάνω όταν συμβαίνει.
settings-general-fk_settings-leg_tweak-toe_snap-description = Όταν δεν χρησιμοποιείτε ιχνηλάτες ποδιών, εκτιμά την περιστροφή των πελμάτων σας όταν στέκεστε στις μύτες των ποδιών.
settings-general-fk_settings-leg_tweak-foot_plant-description = Όταν δεν χρησιμοποιείτε ιχνηλάτες ποδιών, διατηρεί τα πέλματά σας παράλληλα με το έδαφος όταν το ακουμπούν.
settings-general-fk_settings-leg_fk = Παρακολούθηση ποδιών
settings-general-fk_settings-knee_separation = Γωνία απόκλισης γονάτων
settings-general-fk_settings-knee_separation-description = Οι θετικές τιμές απομακρύνουν τα γόνατα, οι αρνητικές τα φέρνουν πιο κοντά. Η γωνία ισχύει για κάθε μηρό.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Επιβολή βαθμονόμησης τοποθέτησης ποδιών
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Επιβολή βαθμονόμησης τοποθέτησης ποδιών κατά τη βαθμονόμηση τοποθέτησης σώματος.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Γωνία ανοίγματος ποδιών κατά τη βαθμονόμηση στάσης
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Υποτιθέμενη γωνία εξωτερικής στροφής των ποδιών κατά τη βαθμονόμηση τοποθέτησης με στάση. Η προεπιλογή είναι 0 μοίρες.
settings-general-fk_settings-constraints_group = Περιορισμοί
settings-general-fk_settings-enforce_joint_constraints = Όρια σκελετού
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Αποτρέπει την περιστροφή των αρθρώσεων πέρα από το όριό τους
settings-general-fk_settings-position_group = Παρακολούθηση θέσης
settings-general-fk_settings-ik = Δεδομένα θέσης
settings-general-fk_settings-ik-use_position-description = Χρησιμοποιεί δεδομένα θέσης για IK από ιχνηλάτες που τα παρέχουν. Όταν το ενεργοποιείτε, βεβαιωθείτε ότι έχετε κάνει πλήρη επαναφορά και εκ νέου βαθμονόμηση εντός του παιχνιδιού.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Επαναφορά προσανατολισμού HMD
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Επαναφορά της κατακόρυφης περιστροφής ενός VR headset κατά την εκτέλεση πλήρους επαναφοράς. Χρήσιμο όταν το φοράτε στο μέτωπο για VTubing ή καταγραφή κίνησης (mocap). Μην το ενεργοποιείτε για VR.
settings-general-fk_settings-arms_mounting_reset_mode = Λειτουργία επαναφοράς τοποθέτησης βραχιόνων
settings-general-fk_settings-arms_mounting_reset_mode-description = Αλλάξτε ποια στάση βραχιόνων αναμένεται για την επαναφορά τοποθέτησης.
settings-general-fk_settings-arms_mounting_reset_mode-back = Πίσω
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Αναμένει τους βραχίονες να πηγαίνουν προς τα πίσω και τους πήχεις προς τα εμπρός. Συνιστάται για VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = Στάση T (T-pose)
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Αναμένει τα χέρια σας να είναι σηκωμένα στα πλάγια.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Μπροστά
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Αναμένει τα χέρια σας να είναι σηκωμένα προς τα εμπρός. Συνιστάται για VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Αναλογίες σκελετού
settings-general-fk_settings-skeleton_settings-ratios-description = Προσαρμόστε τη συμπεριφορά του σκελετού. Ίσως χρειαστεί να ρυθμίσετε ξανά τις αναλογίες σας μετά την αλλαγή αυτών.
settings-general-fk_settings-skeleton_settings-spine_curvature = Καμπυλότητα σπονδυλικής στήλης
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Πόσο καμπυλώνει η σπονδυλική στήλη κατά το σκύψιμο αντί να παραμένει ίσια. Χρησιμοποιήστε χαμηλότερη τιμή για πιο άκαμπτες κινήσεις ή υψηλότερη για πιο ευέλικτες κινήσεις.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Εκτίμηση ελλιπών ιχνηλατών σπονδυλικής στήλης από άνω προς κάτω
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Για ιχνηλάτες σπονδυλικής στήλης που λείπουν, σε ποιο βαθμό να βασίζεται στους κάτω ιχνηλάτες αντί για τους άνω. Χρησιμοποιήστε χαμηλότερη τιμή για μεγαλύτερη απομόνωση των γοφών ή υψηλότερη για αυξημένη σταθερότητα σε ξαπλωτή στάση.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Παρεμβολή στρέψης των μηρών με τις κνήμες
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Πόσο ακολουθεί η στρέψη των μηρών σας αυτή των κνημών σας. Χρησιμοποιήστε χαμηλότερη τιμή για καταγραφή κίνησης (mocap) ή υψηλότερη για VR.
settings-general-fk_settings-knee_alignment = Αντιστάθμιση ευθυγράμμισης κνήμης
settings-general-fk_settings-knee_alignment-description = Αντισταθμίζει την κλίση της κνήμης (βλαισογονία ή ραιβογονία) ξεχωριστά για όρθια στάση και γόνατα λυγισμένα κατά 90°. Οι θετικές τιμές κλίνουν τους αστραγάλους προς τα έξω, οι αρνητικές προς τα μέσα.
settings-general-fk_settings-knee_alignment-standing_left = Αριστερή κνήμη (όρθια)
settings-general-fk_settings-knee_alignment-standing_left-description = Μετατόπιση κλίσης αριστερής κνήμης προς τα έξω (+) ή προς τα μέσα (-) σε όρθια στάση.
settings-general-fk_settings-knee_alignment-standing_right = Δεξιά κνήμη (όρθια)
settings-general-fk_settings-knee_alignment-standing_right-description = Μετατόπιση κλίσης δεξιάς κνήμης προς τα έξω (+) ή προς τα μέσα (-) σε όρθια στάση.
settings-general-fk_settings-knee_alignment-bent_left = Αριστερή κνήμη (λυγισμένη 90°)
settings-general-fk_settings-knee_alignment-bent_left-description = Κλίση αριστερής κνήμης προς τα έξω (+) ή προς τα μέσα (-) με το γόνατο λυγισμένο κατά 90° (όπως σε καθιστή στάση).
settings-general-fk_settings-knee_alignment-bent_right = Δεξιά κνήμη (λυγισμένη 90°)
settings-general-fk_settings-knee_alignment-bent_right-description = Κλίση δεξιάς κνήμης προς τα έξω (+) ή προς τα μέσα (-) με το γόνατο λυγισμένο κατά 90° (όπως σε καθιστή στάση).
settings-general-fk_settings-self_localization-title = Λειτουργία καταγραφής κίνησης
settings-general-fk_settings-self_localization-description = Εκτιμά τη μετατόπιση του σώματος όταν δεν είναι διαθέσιμη η θέση του κεφαλιού. Η μετρημένη θέση του κεφαλιού έχει προτεραιότητα. Η λειτουργία είναι προαιρετική για BVH και VMC.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Ενέργειες ιχνηλατών
settings-general-gesture_control-description = Επιτρέπει την ενεργοποίηση επαναφορών με επαναλαμβανόμενο ελαφρύ χτύπημα ενός ιχνηλάτη ή πατώντας το κουμπί του.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] 1 χτύπημα
    *[other] { $amount } χτυπήματα
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 ιχνηλάτης
    *[other] { $amount } ιχνηλάτες
    }
settings-general-gesture_control-BUTTON = Κουμπί
settings-general-gesture_control-TAP = Χτύπημα
settings-general-gesture_control-BOTH = Και τα δύο
settings-general-gesture_control-column-action = Ενέργεια
settings-general-gesture_control-column-tracker = Ιχνηλάτης
settings-general-gesture_control-column-method = Μέθοδος
settings-general-gesture_control-column-taps = Χτυπήματα
settings-general-gesture_control-column-delay = Καθυστέρηση
settings-general-gesture_control-yawReset-name = Επαναφορά εκτροπής (yaw)
settings-general-gesture_control-fullReset-name = Πλήρης επαναφορά
settings-general-gesture_control-mountingReset-name = Βαθμονόμηση τοποθέτησης

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Ιχνηλάτες χτυπημάτων πάνω από το όριο
settings-general-gesture_control-numberTrackersOverThreshold-description = Αυξήστε αυτή την τιμή αν δεν λειτουργεί ο εντοπισμός χτυπημάτων. Μην την αυξάνετε περισσότερο από όσο χρειάζεται για να λειτουργήσει, ώστε να αποφύγετε ψευδείς ενεργοποιήσεις.

## Appearance settings
settings-interface-appearance = Εμφάνιση
settings-interface-appearance-text_group = Κείμενο
settings-interface-appearance-language_group = Γλώσσα
settings-utils-advanced-developer_group = Προγραμματιστής
settings-general-interface-dev_mode = Λειτουργία προγραμματιστή
settings-general-interface-dev_mode-description = This mode can be useful if you need in-depth data or need to interact with connected trackers on a more advanced level.
settings-general-interface-theme = Θέμα χρωμάτων
settings-general-interface-theme-description = Τα χρώματα που χρησιμοποιούνται σε όλη τη διεπαφή.
settings-general-interface-lang = Επιλογή γλώσσας
settings-general-interface-lang-description = Αλλάξτε την προεπιλεγμένη γλώσσα.
settings-general-interface-lang-placeholder = Επιλέξτε τη γλώσσα που θέλετε να χρησιμοποιήσετε

# Keep the font name untranslated
settings-interface-appearance-font = Γραμματοσειρά διεπαφής
settings-interface-appearance-font-description = Αυτό αλλάζει τη γραμματοσειρά που χρησιμοποιεί η διεπαφή.
settings-interface-appearance-font-placeholder = Προεπιλεγμένη γραμματοσειρά
settings-interface-appearance-font-os_font = Γραμματοσειρά συστήματος
settings-interface-appearance-font-dangofbt_font = Προεπιλεγμένη γραμματοσειρά
settings-interface-appearance-font_size = Βασική κλίμακα γραμματοσειράς
settings-interface-appearance-font_size-description = Αυτό επηρεάζει το μέγεθος γραμματοσειράς ολόκληρης της διεπαφής, εκτός από αυτό το πλαίσιο ρυθμίσεων.

## Notification settings
settings-general-interface-feedback_sound = Ήχος ανάδρασης
settings-general-interface-feedback_sound-description = Αυτή η επιλογή αναπαράγει έναν ήχο όταν ενεργοποιείται μια επαναφορά.
settings-general-interface-feedback_sound-volume = Ένταση ήχου ανάδρασης
settings-general-interface-feedback_sound-volume-description = Πόσο δυνατός είναι ο ήχος επαναφοράς.
settings-general-interface-connected_trackers_warning = Προειδοποίηση συνδεδεμένων ιχνηλατών
settings-general-interface-connected_trackers_warning-description = Αυτή η επιλογή εμφανίζει ένα αναδυόμενο παράθυρο κάθε φορά που προσπαθείτε να κλείσετε το { -app-name } ενώ έχετε έναν ή περισσότερους συνδεδεμένους ιχνηλάτες. Σας υπενθυμίζει να απενεργοποιείτε τους ιχνηλάτες σας όταν τελειώσετε για εξοικονόμηση μπαταρίας.

## Behavior settings
settings-interface-behavior = Συμπεριφορά
settings-interface-notifications = Ειδοποιήσεις
settings-interface-behavior-desktop_group = Επιφάνεια εργασίας
settings-interface-behavior-input_group = Είσοδος
settings-interface-behavior-privacy_group = Απόρρητο
settings-general-interface-use_tray = Ελαχιστοποίηση στην περιοχή ειδοποιήσεων
settings-general-interface-use_tray-description = Σας επιτρέπει να κλείσετε το παράθυρο χωρίς να κλείσει ο διακομιστής { -app-name }, ώστε να συνεχίσετε να τον χρησιμοποιείτε χωρίς να σας ενοχλεί το GUI.
settings-general-interface-discord_presence = Κοινοποίηση δραστηριότητας στο Discord
settings-general-interface-discord_presence-description = Ενημερώνει την εφαρμογή Discord ότι χρησιμοποιείτε το { -app-name } μαζί με τον αριθμό των ανιχνευτών IMU που χρησιμοποιείτε.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Χρήση του { -app-name }
    [one] Χρήση 1 ανιχνευτή
    *[other] Χρήση { $amount } ανιχνευτών
    }
settings-interface-behavior-error_tracking = Συλλογή σφαλμάτων μέσω Sentry.io
settings-interface-behavior-error_tracking-label = Αποστολή σφαλμάτων στους προγραμματιστές
settings-interface-behavior-error_tracking-summary = Κοινοποιήστε αναφορές σφαλμάτων και διαγνωστικά δεδομένα για τον εντοπισμό και τη διόρθωση προβλημάτων.
settings-interface-behavior-error_tracking-unconfigured = Δεν έχει οριστεί προορισμός για τις αναφορές σφαλμάτων. Οι αναφορές δεν αποστέλλονται στο SlimeVR ή σε εξωτερικούς διακομιστές.
settings-interface-behavior-error_tracking-no_personal_data = <b>Δεν συλλέγουμε προσωπικές πληροφορίες</b>, όπως τη διεύθυνση IP ή τα διαπιστευτήρια ασύρματου δικτύου σας. Το { -app-name } σέβεται το απόρρητό σας!
settings-interface-behavior-error_tracking-collects = Για να παρέχουμε την καλύτερη εμπειρία χρήσης, συλλέγουμε:
settings-interface-behavior-error_tracking-collects-errors = Αναφορές σφαλμάτων και μετρήσεις απόδοσης
settings-interface-behavior-error_tracking-collects-system = Πληροφορίες λειτουργικού συστήματος και υλικού ανιχνευτών
settings-interface-behavior-error_tracking-collects-recordings = Καταγραφές της διεπαφής του { -app-name } (τα πεδία κειμένου αποκρύπτονται)
settings-interface-behavior-error_tracking-collects-usage = Ποιες λειτουργίες χρησιμοποιείτε
settings-interface-behavior-error_tracking-collects-proportions = Τις αναλογίες του σώματός σας, για να βελτιώσουμε τις αυτόματες αναλογίες
settings-interface-behavior-error_tracking-footer = Αυτά τα δεδομένα συνδέονται με ένα τυχαίο αναγνωριστικό και όχι με την ταυτότητά σας, και μας βοηθούν να εντοπίζουμε σφάλματα και προβλήματα στο { -app-name }. Συλλέγονται μέσω του Sentry.io.
settings-interface-behavior-error_tracking-details = Τι συλλέγουμε
settings-interface-behavior-bvh_directory = Φάκελος αποθήκευσης εγγραφών BVH
settings-interface-behavior-bvh_directory-description = Αφήστε το πεδίο κενό για να επιλέγετε αρχείο κάθε φορά. Οι αλλαγές ισχύουν από την επόμενη εγγραφή.
settings-interface-behavior-bvh_directory-label = Φάκελος για εγγραφές BVH
settings-interface-behavior-bvh_directory-browse = Επιλογή φακέλου…
settings-interface-behavior-bvh_directory-clear = Εκκαθάριση
settings-interface-behavior-bvh_directory-placeholder = Ερώτηση για τοποθεσία κάθε φορά
settings-interface-behavior-skeleton_mesh = Στυλ προεπισκόπησης σκελετού
settings-interface-behavior-skeleton_mesh-description = Σχεδίαση της προεπισκόπησης σώματος με συμπαγή τρισδιάστατα σχήματα αντί για απλές γραμμές. Απενεργοποιήστε το σε συσκευές χαμηλής ισχύος.
settings-interface-behavior-skeleton_mesh-label = Χρήση 3D σχημάτων
settings-interface-behavior-skeleton_mesh-lines = Γραμμές
settings-interface-behavior-skeleton_mesh-mesh = 3D σχήματα
settings-interface-behavior-controller_nav = Πλοήγηση με χειριστήριο παιχνιδιών
settings-interface-behavior-controller_nav-description = Μετακινήστε την εστίαση στη διεπαφή με ένα χειριστήριο παιχνιδιών: το D-pad ή ο αριστερός μοχλός μετακινούνται μεταξύ στοιχείων ελέγχου, το A ενεργοποιεί, το B επιστρέφει, μόνο όταν είναι συνδεδεμένο χειριστήριο. Κρατώντας πατημένο το Ctrl ή το Alt με τα βελάκια μετακινείται πάντα την εστίαση με τον ίδιο τρόπο.

## Serial settings
settings-serial = Σειριακή κονσόλα USB

# This cares about multilines
settings-serial-description = Αυτή είναι μια ζωντανή ροή πληροφοριών για τη σειριακή επικοινωνία μέσω USB.
    Μπορεί να φανεί χρήσιμη για τον εντοπισμό προβλημάτων υλικολογισμικού ή υλικού.
settings-serial-connection_lost = Η σειριακή σύνδεση χάθηκε. Επανασύνδεση...
settings-serial-busy = Η θύρα χρησιμοποιείται από μια ενημέρωση υλικολογισμικού, η κονσόλα θα συνεχίσει μετά
settings-serial-opening = Άνοιγμα της σειριακής θύρας...
settings-serial-open_failed = Δεν ήταν δυνατό το άνοιγμα της σειριακής θύρας. Βεβαιωθείτε ότι δεν τη χρησιμοποιεί κάποιο άλλο πρόγραμμα και ότι έχετε δικαίωμα πρόσβασης σε αυτή.
settings-serial-no_port = Δεν έχει επιλεγεί σειριακή συσκευή
settings-serial-reboot = Επανεκκίνηση
settings-serial-factory_reset = Επαναφορά εργοστασιακών ρυθμίσεων

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Προειδοποίηση:</b> Αυτό θα επαναφέρει τον ανιχνευτή στις εργοστασιακές ρυθμίσεις.
    Αυτό σημαίνει ότι οι ρυθμίσεις Wi-Fi και βαθμονόμησης <b>θα χαθούν όλες!</b>
settings-serial-factory_reset-warning-ok = Γνωρίζω τι κάνω
settings-serial-factory_reset-warning-cancel = Ακύρωση
settings-serial-serial_select = Επιλέξτε σειριακή θύρα
settings-serial-get_wifi_scan = Σάρωση Wi-Fi
settings-serial-enter_pairing = Είσοδος σε σύζευξη
settings-serial-exit_pairing = Έξοδος από σύζευξη
settings-serial-calibrate = Βαθμονόμηση
settings-serial-six_side_calibrate = Βαθμονόμηση 6 πλευρών
settings-serial-dfu = Είσοδος σε DFU
settings-serial-meow = Νιάου!
settings-serial-save_logs = Αποθήκευση σε αρχείο
settings-serial-send_command = Αποστολή
settings-serial-send_command-placeholder = Εντολή...
settings-serial-history = Command history
settings-serial-disconnect = Αποσύνδεση
settings-serial-connect = Σύνδεση
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Προειδοποίηση:</b> Η εκτέλεση σειριακών εντολών μπορεί να οδηγήσει σε απώλεια δεδομένων ή να αχρηστεύσει τους ανιχνευτές.
settings-serial-send_command-warning-ok = Γνωρίζω τι κάνω
settings-serial-send_command-warning-cancel = Ακύρωση
settings-serial-search = Αναζήτηση στην έξοδο
settings-serial-commands = Εντολές
settings-serial-module = Μονάδα
settings-serial-module-all = Όλες οι μονάδες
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
settings-logs = Αρχεία καταγραφής
settings-logs-description = Παρακολουθήστε τις καταγραφές σε πραγματικό χρόνο. Όταν ζητάτε βοήθεια, εξαγάγετέ τες και επισυνάψτε το αρχείο .zip στο μήνυμά σας.
settings-logs-tab-live = Ζωντανά
settings-logs-tab-files = Αρχεία ({ $count })
settings-logs-copy = Αντιγραφή εμφανιζόμενων γραμμών
settings-logs-export_all = Εξαγωγή όλων των καταγραφών (.zip)
settings-logs-export-title = Εξαγωγή καταγραφών
settings-logs-export-all = Όλα τα αρχεία καταγραφής (.zip)
settings-logs-export-all-description = Κάθε αρχείο καταγραφής, για αναφορές σφαλμάτων
settings-logs-export-source = Μόνο αρχεία { $source } (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Εξαγωγή 1 επιλεγμένου αρχείου (.zip)
    *[other] Εξαγωγή { $count } επιλεγμένων αρχείων (.zip)
    }
settings-logs-sources = Πηγές
settings-logs-module = Μονάδα
settings-logs-module-all = Όλες οι μονάδες
settings-logs-source-all = Όλες
settings-logs-source-dangofbt_server = Διακομιστής
settings-logs-source-gui = GUI
settings-logs-source-openvr_driver = Πρόγραμμα οδήγησης OpenVR
settings-logs-source-bindings_provider = Συντομεύσεις SteamVR
settings-logs-level = Επίπεδο
settings-logs-level-debug = Αποσφαλμάτωση
settings-logs-level-info = Πληροφορίες
settings-logs-level-warn = Προειδοποίηση
settings-logs-level-error = Σφάλμα
settings-logs-logger = Καταγραφέας
settings-logs-logger-all = Όλα
settings-logs-search = Αναζήτηση μηνυμάτων
settings-logs-filters = Φίλτρα
settings-logs-details-show = Εμφάνιση λεπτομερειών
settings-logs-details-hide = Απόκρυψη λεπτομερειών
settings-logs-new_lines =
    { $count ->
    [one] 1 νέα γραμμή
    *[other] { $count } νέες γραμμές
    }
settings-logs-status-live = Ζωντανά
settings-logs-status-paused = Σε παύση
settings-logs-status-file = Αρχείο
settings-logs-lines =
    { $total ->
    [one] 1 γραμμή
    *[other] { $total } γραμμές
    }
settings-logs-lines-filtered = { $shown } από { $total } γραμμές
settings-logs-pause = Παύση
settings-logs-resume = Συνέχιση
settings-logs-clear = Εκκαθάριση προβολής
settings-logs-open_folder = Άνοιγμα φακέλου καταγραφών
settings-logs-back = Επιστροφή στα αρχεία
settings-logs-viewing = Προβολή του { $name }
settings-logs-files-empty = Δεν υπάρχουν ακόμη αρχεία καταγραφής.
settings-logs-files-current = τρέχον
settings-logs-files-part = Μέρος { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 αρχείο
    *[other] { $count } αρχεία
    }
settings-logs-files-view = Προβολή
settings-logs-files-save = Αποθήκευση
settings-logs-order-oldest_first = Παλαιότερα πρώτα
settings-logs-order-newest_first = Νεότερα πρώτα
settings-logs-jump_latest = Μετάβαση στα νεότερα

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = Στο μενού ενεργειών του VRChat, ενεργοποιήστε την επιλογή OSC > Enabled. Μπορείτε να λαμβάνετε πληροφορίες για το avatar ακόμη κι όταν το SteamVR αναλαμβάνει την παρακολούθηση.
settings-osc-vrchat-output_group = Έξοδος
settings-osc-vrchat-network_group = Δίκτυο
settings-osc-vrchat-enable = Ιχνηλάτες OSC
settings-osc-vrchat-enable-description = Στέλνει τη θέση και τον προσανατολισμό των ιχνηλατών στο VRChat μέσω OSC. Ενεργοποιήστε την επιλογή για την αυτόνομη έκδοση του VRChat.
settings-osc-vrchat-avatar = Λήψη πληροφοριών για το avatar
settings-osc-vrchat-avatar-description = Το ύψος της κάσκας VR και η απόσταση μεταξύ των καρπών προκύπτουν από τα δεδομένα παρακολούθησης και όχι από τον σκελετό του avatar.
settings-osc-vrchat-avatar-id = Αναγνωριστικό avatar
settings-osc-vrchat-eye-height = Ύψος ματιών του avatar (μετά την κλιμάκωση)
settings-osc-vrchat-headset-height = Ύψος κάσκας VR (στον χώρο παρακολούθησης)
settings-osc-vrchat-wrist-distance = Απόσταση μεταξύ των καρπών
settings-osc-vrchat-wrist-hint = Στις ρυθμίσεις του VRChat, στην ενότητα Tracking & IK, επιτρέψτε την κοινή χρήση δεδομένων παρακολούθησης του κεφαλιού και των καρπών μέσω OSC.
settings-osc-vrchat-waiting = Δεν έχουν ληφθεί ακόμη δεδομένα
settings-driver-tracker-output = Αποστολή δεδομένων ανιχνευτών στο SteamVR
settings-driver-tracker-output-description = Αν απενεργοποιήσετε αυτή την επιλογή, θα συνεχίσετε να λαμβάνετε δεδομένα από το headset και τα χειριστήρια.
settings-routing-dual-title = Δύο έξοδοι δεδομένων ανιχνευτών
settings-routing-dual-auto = Η αυτόματη δρομολόγηση δίνει προτεραιότητα στο SteamVR. Στη χειροκίνητη λειτουργία, αν στέλνετε δεδομένα για το ίδιο μέρος του σώματος και από τις δύο συνδέσεις, οι ανιχνευτές ενδέχεται να εμφανίζονται δύο φορές στο VRChat.
settings-routing-dual-overlap = Και οι δύο έξοδοι έχουν ρυθμιστεί να στέλνουν δεδομένα για τα ίδια μέρη του σώματος. Το VRChat ενδέχεται να εμφανίσει δύο ομάδες ανιχνευτών.
settings-routing-only-driver = Χρήση μόνο του SteamVR
settings-routing-only-osc = Χρήση μόνο του OSC
settings-routing-keep-both = Διατήρηση και των δύο εξόδων
settings-osc-vrchat-network = Θύρες δικτύου
settings-osc-vrchat-network-port_in =
    .label = Θύρα εισόδου
    .placeholder = Θύρα εισόδου (προεπιλογή: 9001)
settings-osc-vrchat-network-port_out =
    .label = Θύρα εξόδου
    .placeholder = Θύρα εξόδου (προεπιλογή: 9000)
settings-osc-vrchat-network-address = Διεύθυνση δικτύου
settings-osc-vrchat-network-address-description-v1 = Επιλέξτε τη διεύθυνση στην οποία θα αποστέλλονται τα δεδομένα. Μπορεί να παραμείνει ως έχει για το VRChat.
settings-osc-vrchat-network-address-placeholder = Διεύθυνση IP του VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = Κατάσταση
settings-osc-vrchat-status-input = Είσοδος
settings-osc-vrchat-status-tracking = Περιστροφή
settings-osc-vrchat-status-output = Έξοδος
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Χωρίς ακρόαση
settings-osc-vrchat-status-input-listening = Ακρόαση στη θύρα {$port}
settings-osc-vrchat-status-input-last-data = Τελευταία δεδομένα από το VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = Δεν έχουν ληφθεί ακόμη δεδομένα από το VRChat.
settings-osc-vrchat-status-tracking-received = Τελευταία στάση που ελήφθη: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = Το VRChat είναι συνδεδεμένο, αλλά δεν στέλνει δεδομένα ανίχνευσης κεφαλιού/καρπού. Ενεργοποιήστε τον διακόπτη δεδομένων ανίχνευσης OSC στις ρυθμίσεις του VRChat. <OscTrackingLink>Δείτε πώς να το ενεργοποιήσετε.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Αναμονή για σύνδεση του VRChat.
settings-osc-vrchat-status-output-idle = Χωρίς προορισμό
settings-osc-vrchat-status-output-waiting = Προορισμός {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Αποστολή σε {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Προορισμός {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Τελευταίο καρέ που εστάλη: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Δεν έχει σταλεί κανένα καρέ ακόμη.
settings-osc-vrchat-status-source-manual = χειροκίνητο
settings-osc-vrchat-status-source-auto = αυτόματος εντοπισμός
settings-osc-vrchat-status-oscquery-disabled = OSCQuery ανενεργό
settings-osc-vrchat-status-oscquery-advertising = Γνωστοποίηση στη θύρα {$port}
settings-osc-vrchat-status-oscquery-searching = Δεν βρέθηκαν ακόμη πελάτες VRChat.
settings-osc-vrchat-status-oscquery-manual = Χρησιμοποιούνται οι χειροκίνητες ρυθμίσεις δικτύου.
settings-osc-vrchat-status-oscquery-discovered-title = Πελάτες VRChat που εντοπίστηκαν:
settings-osc-vrchat-status-oscquery-switch = Εναλλαγή
settings-osc-vrchat-status-oscquery-active = Ενεργό
settings-osc-vrchat-status-network-mode = Λειτουργία δικτύου
settings-osc-vrchat-status-network-mode-auto = Αυτόματη
settings-osc-vrchat-status-network-mode-manual = Χειροκίνητη
settings-osc-vrchat-status-network-mode-manual_only = Χρησιμοποιείται μόνο όταν η λειτουργία δικτύου είναι χειροκίνητη.
settings-osc-vrchat-status-network-mode-description = Η αυτόματη λειτουργία εντοπίζει το VRChat μέσω OSCQuery. Η χειροκίνητη λειτουργία χρησιμοποιεί την καθορισμένη διεύθυνση και τις θύρες.
settings-osc-vrchat-status-network-manual-description = Ρυθμίστε χειροκίνητα την τοπική θύρα εισόδου και τον προορισμό VRChat OSC.
settings-osc-vrchat-status-badge-idle = Αδρανές
settings-osc-vrchat-status-badge-listening = Ακρόαση
settings-osc-vrchat-status-badge-ready = Έτοιμο
settings-osc-vrchat-status-badge-found = Βρέθηκε
settings-osc-vrchat-status-badge-searching = Αναζήτηση
settings-osc-vrchat-status-badge-disabled = Απενεργοποιημένο
settings-osc-vrchat-status-badge-error = σφάλμα
settings-osc-vrchat-status-badge-received = Ελήφθη
settings-osc-vrchat-status-badge-not-sent = Δεν εστάλη
settings-osc-vrchat-status-badge-unknown = Άγνωστο

## VMC OSC settings
settings-osc-vmc = Εικονική καταγραφή κίνησης (VMC)
settings-osc-vmc-description = Αλλάξτε τις ρυθμίσεις για το πρωτόκολλο VMC (Virtual Motion Capture) ώστε να στέλνετε δεδομένα οστών του { -app-name } και να λαμβάνετε δεδομένα οστών από άλλες εφαρμογές.
settings-mocap-position_group = Θέση στο Mocap
settings-mocap-bvh_group = Εγγραφή BVH
settings-osc-vmc-output_group = Ροή VMC
settings-osc-vmc-network_group = Δίκτυο
settings-osc-vmc-enable = Ενεργοποίηση VMC
settings-osc-vmc-enable-description = Ενεργοποίηση ή απενεργοποίηση της αποστολής και λήψης δεδομένων.
settings-osc-vmc-network = Θύρες δικτύου
settings-osc-vmc-network-description = Ορίστε τις θύρες για ακρόαση και αποστολή δεδομένων μέσω VMC.
settings-osc-vmc-network-port_in =
    .label = Θύρα εισόδου
    .placeholder = Θύρα εισόδου (προεπιλογή: 39540)
settings-osc-vmc-network-port_out =
    .label = Θύρα εξόδου
    .placeholder = Θύρα εξόδου (προεπιλογή: 39539)
settings-osc-vmc-network-address = Διεύθυνση δικτύου
settings-osc-vmc-network-address-description = Επιλέξτε σε ποια διεύθυνση θα αποστέλλονται τα δεδομένα μέσω VMC.
settings-osc-vmc-network-address-placeholder = Διεύθυνση IPv4
settings-osc-vmc-avatar_group = Άβαταρ
settings-osc-vmc-vrm = Μοντέλο VRM
settings-osc-vmc-vrm-description = Φορτώστε ένα μοντέλο VRM ή GLB για να χρησιμοποιήσετε τις αναλογίες του σκελετού του στο VMC.
settings-osc-vmc-vrm-untitled_model = Μοντέλο χωρίς τίτλο
settings-osc-vmc-vrm-file_select = Σύρετε και αποθέστε ένα μοντέλο για χρήση ή <u>αναζητήστε</u>
settings-osc-vmc-anchor_hip = Αγκύρωση στους γοφούς
settings-osc-vmc-anchor_hip-description = Κρατά τη λεκάνη σταθερή σε καθιστή θέση κατά τη μετάδοση. Απενεργοποιήστε την επιλογή για να ακολουθεί η λεκάνη τις κινήσεις σας.
settings-osc-vmc-mirror_tracking = Κατοπτρισμός παρακολούθησης
settings-osc-vmc-mirror_tracking-description = Οριζόντιος κατοπτρισμός της παρακολούθησης.
settings-osc-vmc-status-input = Είσοδος
settings-osc-vmc-status-output = Έξοδος
settings-osc-vmc-status-vrm = Μοντέλο VRM
settings-osc-vmc-status-input-idle = Δεν γίνεται ακρόαση
settings-osc-vmc-status-input-listening = Ακρόαση στη θύρα {$port}
settings-osc-vmc-status-input-last-data = Τελευταία λήψη δεδομένων: {$elapsed}.
settings-osc-vmc-status-input-no-data = Δεν έχουν ληφθεί δεδομένα ακόμα.
settings-osc-vmc-status-output-idle = Χωρίς προορισμό
settings-osc-vmc-status-output-waiting = Προορισμός {$address}:{$port}, δεν έχει σταλεί καρέ ακόμα
settings-osc-vmc-status-output-sending = Αποστολή προς {$address}:{$port}
settings-osc-vmc-status-output-target = Προορισμός {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Τελευταία αποστολή καρέ: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Δεν έχει σταλεί καρέ ακόμα.
settings-osc-vmc-status-vrm-none = Δεν έχει φορτωθεί μοντέλο, χρήση εκτιμώμενων μετατοπίσεων οστών.
settings-osc-vmc-status-vrm-loaded = Το μοντέλο φορτώθηκε, χρήση των μετατοπίσεων οστών του.
settings-osc-vmc-status-title = Κατάσταση
settings-osc-vmc-status-badge-idle = Αδρανές
settings-osc-vmc-status-badge-listening = Σε ακρόαση
settings-osc-vmc-status-badge-ready = Έτοιμο
settings-osc-vmc-status-badge-disabled = Απενεργοποιημένο
settings-osc-vmc-status-badge-error = σφάλμα

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Οι θύρες εισόδου και εξόδου δεν μπορούν να είναι ίδιες!
settings-osc-common-network-port_banned_error = Η θύρα { $port } δεν μπορεί να χρησιμοποιηθεί!

## Advanced settings
settings-utils-advanced = Για προχωρημένους
settings-utils-advanced-danger_zone = Ζώνη κινδύνου
settings-utils-advanced-danger_zone-description = Αυτές οι ενέργειες διαγράφουν τις ρυθμίσεις σας και δεν μπορούν να αναιρεθούν.
settings-utils-advanced-reset-gui = Επαναφορά ρυθμίσεων GUI
settings-utils-advanced-reset-gui-description = Επαναφορά των προεπιλεγμένων ρυθμίσεων για τη διεπαφή.
settings-utils-advanced-reset-gui-label = Επαναφορά GUI
settings-utils-advanced-reset-server = Επαναφορά ρυθμίσεων παρακολούθησης
settings-utils-advanced-reset-server-description = Επιστροφή στα προεπιλεγμένα προφίλ και επαναφορά των προεπιλεγμένων ρυθμίσεων παρακολούθησης.
settings-utils-advanced-reset-server-label = Επαναφορά παρακολούθησης
settings-utils-advanced-reset-all = Επαναφορά όλων των ρυθμίσεων
settings-utils-advanced-reset-all-description = Επαναφορά των προεπιλεγμένων ρυθμίσεων για τη διεπαφή και επιστροφή στα προεπιλεγμένα προφίλ με τις προεπιλεγμένες ρυθμίσεις παρακολούθησης.
settings-utils-advanced-reset-all-label = Επαναφορά όλων
settings-utils-advanced-reset_warning = <b>Προειδοποίηση:</b> Αυτό θα επαναφέρει { $type ->
    [gui] τις ρυθμίσεις του GUI σας
    [server] τις ρυθμίσεις παρακολούθησής σας
    *[all] όλες τις ρυθμίσεις σας
    } στις προεπιλογές.{ $type ->
    [gui] {""}
    *[other] {" "}Θα επιστρέψετε στις προεπιλεγμένες ρυθμίσεις και προφίλ χρήστη.
    }
    Είστε σίγουροι ότι θέλετε να το κάνετε αυτό;
settings-utils-advanced-reset_warning-reset = Επαναφορά ρυθμίσεων
settings-utils-advanced-reset_warning-cancel = Ακύρωση
settings-utils-advanced-folders_group = Φάκελοι
settings-utils-advanced-open_data-v1 = Φάκελος ρυθμίσεων
settings-utils-advanced-open_data-description-v1 = Άνοιγμα του φακέλου ρυθμίσεων του { -app-name } στην Εξερεύνηση αρχείων, ο οποίος περιέχει τη διαμόρφωση
settings-utils-advanced-open_data-label = Άνοιγμα φακέλου
settings-utils-advanced-open_logs = Φάκελος αρχείων καταγραφής
settings-utils-advanced-open_logs-description = Άνοιγμα του φακέλου καταγραφής του { -app-name } στην Εξερεύνηση αρχείων, ο οποίος περιέχει τα αρχεία καταγραφής της εφαρμογής
settings-utils-advanced-open_logs-label = Άνοιγμα φακέλου

## Home Screen
settings-home-list-layout = Διάταξη λίστας ιχνηλατών
settings-home-list-layout-desc = Επιλέξτε μία από τις διαθέσιμες διατάξεις της αρχικής οθόνης
settings-home-list-layout-grid = Πλέγμα
settings-home-list-layout-table = Πίνακας
settings-home-table_columns = Στήλες πίνακα
settings-home-table_columns-desc = Επιλέξτε ποιες στήλες θα εμφανίζονται στον πίνακα ιχνηλατών
settings-home-table_columns-move_up = Μετακίνηση της στήλης { $column } αριστερά
settings-home-table_columns-move_down = Μετακίνηση της στήλης { $column } δεξιά
settings-home-display_group = Εμφάνιση
settings-home-tracker_display = Πληροφορίες ιχνηλάτη
settings-home-tracker_display-desc = Επιλέξτε ποιες επιπλέον λεπτομέρειες εμφανίζονται στους ιχνηλάτες
settings-home-tracker_display-battery_runtime_estimate = Εκτιμώμενη διάρκεια μπαταρίας
settings-home-tracker_display-battery_voltage = Τάση μπαταρίας
settings-home-tracker_display-numeric_signal = Αριθμητική ισχύς σήματος
settings-home-tracker_display-status_details = Λεπτομέρειες κατάστασης ανιχνευτή
settings-home-sidebar = Εμφάνιση δεξιού πλαισίου
settings-home-sidebar-desc = Εμφάνιση του πλαισίου με τη λίστα ελέγχου παρακολούθησης και την προεπισκόπηση 3D σκελετού στην αρχική οθόνη υπολογιστή.
settings-home-sidebar_layout = Διάταξη δεξιού πίνακα
settings-home-sidebar_layout-desc = Επιλέξτε αν η λίστα ελέγχου και η προεπισκόπηση 3D μοιράζονται εξίσου τον πίνακα ή τον γεμίζουν μία κάθε φορά.
settings-home-sidebar_layout-split = Διαχωρισμός (50/50)
settings-home-sidebar_layout-full = Πλήρης πίνακας (ανάπτυξη ενεργού)
settings-home-preview_height = Εμφάνιση ύψους στην προεπισκόπηση 3D
settings-home-preview_height-desc = Εμφανίζει την ένδειξη εκτιμώμενου ή μετρημένου ύψους επάνω αριστερά στην προεπισκόπηση 3D σκελετού.

## Tracking Checklist
settings-tracking_checklist-active_steps = Ενεργά βήματα
settings-tracking_checklist-active_steps-desc = Επιλέξτε ποια βήματα εμφανίζονται στη λίστα ελέγχου παρακολούθησης. Η απενεργοποίηση ενός βήματος το αποκρύπτει μέχρι να το ενεργοποιήσετε ξανά, σε αντίθεση με την επιλογή Αγνόηση, η οποία διαρκεί μόνο για την τρέχουσα συνεδρία.

## Setup/onboarding menu
onboarding-skip = Παράλειψη ρύθμισης
onboarding-continue = Συνέχεια
onboarding-previous_step = Προηγούμενο βήμα
onboarding-setup_warning = <b>Προειδοποίηση:</b> Η αρχική ρύθμιση είναι απαραίτητη για καλή παρακολούθηση,
    και χρειάζεται αν χρησιμοποιείτε το { -app-name } για πρώτη φορά.
onboarding-setup_warning-skip = Παράλειψη ρύθμισης
onboarding-setup_warning-cancel = Συνέχιση ρύθμισης

## Quiz
onboarding-quiz_continue = Συνέχεια
onboarding-quiz_back = Πίσω
onboarding-quiz-slimeset-title = Τι τύπο ιχνηλατών συνδέετε;
onboarding-quiz-slimeset-official-sets = Ιχνηλάτες SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = Ιχνηλάτες τρίτων ή DIY
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 και V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Ιχνηλάτης μέσω Wi-Fi
onboarding-quiz-slimeset-answer-dongle = Ιχνηλάτης μέσω dongle
onboarding-quiz-usage-title = Για ποιον σκοπό χρησιμοποιείτε τους ιχνηλάτες σας;
onboarding-quiz-usage-description = Αν σκοπεύετε να χρησιμοποιήσετε το { -app-name } για πολλαπλούς σκοπούς, μπορείτε να αλλάξετε τις σχετικές ρυθμίσεις αργότερα.
onboarding-quiz-usage-answer-VRC = Παιχνίδια VR (π.χ. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Καταγραφή κίνησης (Mocap) και VTubing
onboarding-quiz-runtime-title = Εκτελείτε τα παιχνίδια μέσω SteamVR ή απευθείας στο ίδιο το headset (αυτόνομα);
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Αυτόνομα (Standalone)
onboarding-quiz-mocap_preferences-title = Προτιμήσεις καταγραφής κίνησης (Mocap)
onboarding-quiz-mocap_preferences-desc = Καθορίστε πώς σκοπεύετε να χρησιμοποιήσετε το { -app-name } για καταγραφή κίνησης (mocap) ή VTubing
onboarding-quiz-mocap_preferences-playspace-title = Ποια είναι η στάση χρήσης σας;
onboarding-quiz-mocap_preferences-playspace-desc = Σε όρθια θέση, το { -app-name } θα προσπαθήσει να παρακολουθεί την κίνηση βαδίσματος αντί να σας αγκυρώνει σε ένα σημείο.
onboarding-quiz-mocap_preferences-playspace-sitting = Καθιστή θέση
onboarding-quiz-mocap_preferences-playspace-standing = Όρθια θέση
onboarding-quiz-mocap_preferences-vrm_model-title = Έχετε μοντέλο VRM; (Προαιρετικό)
onboarding-quiz-mocap_preferences-vrm_model-desc = Η φόρτωση ενός μοντέλου VRM βελτιώνει την ποιότητα παρακολούθησης και τη συμβατότητα με εφαρμογές που χρησιμοποιούν VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Φοράτε ιχνηλάτη ή VR headset στο κεφάλι σας;
onboarding-quiz-mocap_preferences-head_tracker-yes = Ναι
onboarding-quiz-mocap_preferences-head_tracker-no = Όχι
onboarding-quiz-mocap_preferences-head_tracker_location-title = Πού βρίσκεται τοποθετημένος ο ιχνηλάτης κεφαλιού σας;
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Μέτωπο
onboarding-quiz-mocap_preferences-head_tracker_location-face = Πρόσωπο

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Επιστροφή
onboarding-wifi_creds-v2 = Ιχνηλάτες μέσω Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = Οι περισσότεροι ιχνηλάτες (όπως οι ιχνηλάτες SlimeVR 1.0, 1.1 και 1.2) χρησιμοποιούν Wi-Fi για να συνδεθούν στον διακομιστή.
    Χρησιμοποιήστε τα στοιχεία σύνδεσης του δικτύου Wi-Fi στο οποίο είναι συνδεδεμένη αυτή τη στιγμή η συσκευή σας.
onboarding-wifi_creds-continue = Συνέχεια με Wi-Fi
onboarding-wifi_creds-submit = Υπόβαλλε!
onboarding-wifi_creds-retry = Επανάληψη
onboarding-wifi_creds-ssid-label = Όνομα Wi-Fi
onboarding-wifi_creds-ssid =
    .placeholder = Εισαγάγετε το όνομα του Wi-Fi
onboarding-wifi_creds-ssid-required = Το όνομα Wi-Fi είναι υποχρεωτικό
onboarding-wifi_creds-ssid-scan =
    .placeholder = Επιλέξτε δίκτυο Wi-Fi
onboarding-wifi_creds-network_band_tip = Οι ιχνηλάτες μπορούν να χρησιμοποιήσουν μόνο δίκτυα Wi-Fi 2.4GHz. Αν το δίκτυό σας δεν εμφανίζεται στη λίστα, βεβαιωθείτε ότι η ζώνη 2.4GHz είναι ενεργοποιημένη στον δρομολογητή (router) σας.
onboarding-wifi_creds-scan_idle = Συνδέστε έναν ιχνηλάτη μέσω USB για σάρωση κοντινών δικτύων Wi-Fi.
onboarding-wifi_creds-scanning = Σάρωση για δίκτυα Wi-Fi...
onboarding-wifi_creds-scan_unsupported = Η σάρωση Wi-Fi δεν υποστηρίζεται ακόμα στο υλικολογισμικό (firmware) αυτού του ιχνηλάτη. Εισαγάγετε το όνομα του δικτύου σας χειροκίνητα.
onboarding-wifi_creds-scan_failed = Η σάρωση Wi-Fi απέτυχε στον ιχνηλάτη.
onboarding-wifi_creds-scan_error_no_device = Δεν βρέθηκε ιχνηλάτης μέσω USB για σάρωση δικτύων Wi-Fi.
onboarding-wifi_creds-scan_error_no_logs = Δεν ήταν δυνατή η ανάγνωση των σειριακών αρχείων καταγραφής από τον ιχνηλάτη κατά τη σάρωση Wi-Fi.
onboarding-wifi_creds-rescan = Επανάληψη σάρωσης
onboarding-wifi_creds-enter_manually = Δεν βλέπετε το δίκτυό σας; Εισαγάγετέ το χειροκίνητα
onboarding-wifi_creds-use_scanned = Επιλογή από τα δίκτυα που σαρώθηκαν
onboarding-wifi_creds-password =
    .label = Κωδικός πρόσβασης
    .placeholder = Εισαγάγετε τον κωδικό πρόσβασης Wi-Fi
onboarding-wifi_creds-dongle-title = Ιχνηλάτες μέσω dongle
onboarding-wifi_creds-dongle-description = Αν οι ιχνηλάτες σας συνοδεύονται από dongle, συνδέστε το στη συσκευή σας και είστε έτοιμοι!
onboarding-wifi_creds-dongle-wip = Αυτή η ενότητα βρίσκεται υπό κατασκευή. Σύντομα θα δημιουργηθεί μια ειδική σελίδα για τη διαχείριση ιχνηλατών που συνδέονται μέσω dongle.
onboarding-wifi_creds-dongle-continue = Συνέχεια με dongle
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Δεν βρέθηκαν κανόνες πρόσβασης udev υλικού
install-info_udev-rules_warning = Απαιτούνται κανόνες πρόσβασης μέσω udev για την πρόσβαση στη σειριακή κονσόλα και τη σύνδεση dongle. Επικολλήστε την παρακάτω εντολή στο τερματικό σας για να προσθέσετε τους κανόνες udev.
install-info_udev-rules_modal_button = Κλείσιμο
install-info_udev-rules_modal-dont-show-again_checkbox = Να μην εμφανιστεί ξανά

## Setup start
onboarding-home = Καλώς ήρθατε στο { -app-name }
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
onboarding-home-start = Ας ξεκινήσουμε τη ρύθμιση!

## Tracker connection setup
onboarding-connect_tracker-title = Ας συνδέσουμε τους ιχνηλάτες σας
onboarding-connect_tracker-description = Εισαγάγετε το δίκτυο Wi-Fi σας παρακάτω και υποβάλετε μία φορά. Κάθε ιχνηλάτης που συνδέετε μέσω USB, τώρα ή αργότερα, θα χρησιμοποιεί αυτόματα αυτά τα στοιχεία σύνδεσης.
onboarding-connect_tracker-learn_more = Μάθετε περισσότερα
onboarding-connect_tracker-issue-serial = Αντιμετωπίζω πρόβλημα σύνδεσης!
onboarding-connect_tracker-usb = Ιχνηλάτης USB
onboarding-connect_tracker-tracker_mac_name = Ιχνηλάτης Wi-Fi ({ $suffix })
onboarding-connect_tracker-tracker_port_name = Ιχνηλάτης USB ({ $port })
onboarding-connect_tracker-network_profile-ignore = Έχω ρυθμίσει το τείχος προστασίας μου και ξέρω τι κάνω
onboarding-connect_tracker-waiting_first_title = Αναμονή για τον πρώτο σας ιχνηλάτη
onboarding-connect_tracker-waiting_first_desc = Συνδέστε έναν μέσω USB για να ξεκινήσετε.
onboarding-connect_tracker-scan_results_title = Επιλέξτε δίκτυο και εισαγάγετε κωδικό
onboarding-connect_tracker-scan_results_desc = Εισαγάγετε τα στοιχεία του Wi-Fi σας στα αριστερά για να συνδέσετε τους ιχνηλάτες σας.
onboarding-connect_tracker-all_caught_up = Όλα είναι έτοιμα. Συνδέστε κι άλλους ανά πάσα στιγμή
onboarding-connect_tracker-shake_tip = Δεν είστε σίγουροι ποιος ιχνηλάτης είναι ποιος; Κουνήστε έναν ιχνηλάτη για να τον δείτε να φωτίζεται στη λίστα.
onboarding-connect_tracker-close = Κλείσιμο
onboarding-connect_tracker-connection_status-serial_init = Σύνδεση με σειριακή συσκευή
onboarding-connect_tracker-connection_status-obtaining_mac_address = Λήψη της διεύθυνσης MAC του ιχνηλάτη
onboarding-connect_tracker-connection_status-provisioning = Αποστολή στοιχείων Wi-Fi
onboarding-connect_tracker-connection_status-connecting = Προσπάθεια σύνδεσης στο Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = Αναζήτηση διακομιστή
onboarding-connect_tracker-connection_status-connection_error = Αδυναμία σύνδεσης στο Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Δεν ήταν δυνατή η εύρεση του διακομιστή
onboarding-connect_tracker-connection_status-done = Συνδέθηκε στον διακομιστή
onboarding-connect_tracker-connection_status-no_serial_log = Δεν ήταν δυνατή η λήψη αρχείων καταγραφής από τον ιχνηλάτη
onboarding-connect_tracker-connection_status-no_serial_device_found = Δεν βρέθηκε ιχνηλάτης μέσω USB
onboarding-connect_tracker-connection_error-desc = Βεβαιωθείτε ότι το SSID και ο κωδικός πρόσβασης του Wi-Fi έχουν εισαχθεί σωστά και ότι το δίκτυό σας 2.4GHz είναι ενεργό.
onboarding-connect_tracker-could_not_find_server-desc = Ο ιχνηλάτης συνδέθηκε στο Wi-Fi, αλλά δεν μπόρεσε να βρει τον διακομιστή του { -app-name } στο τοπικό σας δίκτυο. Ελέγξτε τις ρυθμίσεις του τείχους προστασίας σας.
onboarding-connect_serial-error-modal-no_serial_log = Είναι ενεργοποιημένος ο ιχνηλάτης;
onboarding-connect_serial-error-modal-no_serial_log-desc = Βεβαιωθείτε ότι ο ιχνηλάτης είναι ενεργοποιημένος και συνδεδεμένος στον υπολογιστή σας.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Κανένας συνδεδεμένος ιχνηλάτης
    [one] 1 συνδεδεμένος ιχνηλάτης
    *[other] { $amount } συνδεδεμένοι ιχνηλάτες
    }
onboarding-connect_tracker-setting_up = Ρύθμιση ({ $amount })
onboarding-connect_tracker-next = Σύνδεσα όλους τους ιχνηλάτες μου

## Tracker assignment setup
onboarding-assign_trackers-title = Αντιστοίχιση ιχνηλατών
onboarding-assign_trackers-description = Ας επιλέξουμε ποιος ιχνηλάτης πηγαίνει πού. Κάντε κλικ στο σημείο όπου θέλετε να τοποθετήσετε έναν ιχνηλάτη.
onboarding-assign_trackers-drag_description = Κάντε κλικ σε μέρος του σώματος για να ορίσετε ιχνηλάτη. Σύρετέ τον σε κενή θέση για να τον μετακινήσετε ή πάνω σε άλλον ιχνηλάτη για να αλλάξουν θέσεις.
onboarding-assign_trackers-reset_assignments = Επαναφορά όλων των αντιστοιχίσεων

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned = Αντιστοιχισμένοι: { $assigned } από { $trackers ->
    [one] 1 ιχνηλάτη
    *[other] { $trackers } ιχνηλάτες
    }
onboarding-assign_trackers-all_assigned-title = Όλοι οι ιχνηλάτες αντιστοιχίστηκαν!
onboarding-assign_trackers-all_assigned-description = Είστε έτοιμοι να προχωρήσετε στο επόμενο βήμα
onboarding-assign_trackers-no_trackers-title = Δεν υπάρχουν συνδεδεμένοι ανιχνευτές
onboarding-assign_trackers-no_trackers-description = Συνδέστε έναν ανιχνευτή για να ξεκινήσετε την ανάθεσή του σε ένα μέρος του σώματος
onboarding-assign_trackers-no_trackers-connect = Σύνδεση ανιχνευτών
onboarding-assign_trackers-show_all = Εμφάνιση όλων των μερών του σώματος
onboarding-assign_trackers-show_all-short = Εμφάνιση όλων
onboarding-assign_trackers-tap_modal-title = Χτύπημα για ανάθεση
onboarding-assign_trackers-tap_modal-description = Χτυπήστε απαλά δύο φορές τον ανιχνευτή που θέλετε να αναθέσετε ή πατήστε το κουμπί του μία φορά. Εναλλακτικά, μπορείτε να σύρετε έναν ανιχνευτή από τη λίστα.
onboarding-assign_trackers-tap_modal-cancel = Ακύρωση
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] Απομένει 1 ανιχνευτής για ανάθεση
    *[other] Απομένουν { $remaining } ανιχνευτές για ανάθεση
    }
onboarding-assign_trackers-mobile-idle_hint = Πατήστε ένα σημείο στο σώμα ή ανοίξτε την παρακάτω λίστα
onboarding-assign_trackers-mobile-idle_hint-open = Επιλέξτε έναν ανιχνευτή και έπειτα πατήστε το αντίστοιχο σημείο στο σώμα
onboarding-assign_trackers-mobile-choose_tracker = Επιλέξτε ανιχνευτή για { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Ή χτυπήστε τον απαλά δύο φορές πάνω στο σώμα σας
onboarding-assign_trackers-mobile-choose_tracker-current = Τρέχων: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Επιλέξτε σημείο για { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Πατήστε ένα σημείο στο σώμα παραπάνω
onboarding-assign_trackers-mobile-unassign = Κατάργηση ανάθεσης για { $part }
onboarding-assign_trackers-role-controller = Χειριστήριο
onboarding-assign_trackers-role-fallback = Εφεδρεία
onboarding-assign_trackers-tab-body = Σώμα
onboarding-assign_trackers-tab-fingers = Δάχτυλα
onboarding-assign_trackers-tab-toes = Δάχτυλα ποδιών
onboarding-assign_trackers-side-right = Δεξιά
onboarding-assign_trackers-side-left = Αριστερά

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Πλευρά σώματος

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Κατοπτρική προβολή
onboarding-assign_trackers-finger-thumb = Αντίχειρας
onboarding-assign_trackers-finger-index = Δείκτης
onboarding-assign_trackers-finger-middle = Μέσος
onboarding-assign_trackers-finger-ring = Παράμεσος
onboarding-assign_trackers-finger-little = Μικρό δάχτυλο
onboarding-assign_trackers-toes-middle = Μεσαία δάχτυλα ποδιών
onboarding-assign_trackers-toe-big = Μεγάλο δάχτυλο
onboarding-assign_trackers-toe-index = Δεύτερο δάχτυλο
onboarding-assign_trackers-toe-middle = Μεσαίο δάχτυλο
onboarding-assign_trackers-toe-ring = Τέταρτο δάχτυλο
onboarding-assign_trackers-toe-little = Μικρό δάχτυλο
onboarding-assign_trackers-joint-distal = Άπω
onboarding-assign_trackers-joint-intermediate = Μέση
onboarding-assign_trackers-joint-proximal = Εγγύς
onboarding-assign_trackers-joint-metacarpal = Μετακάρπιο

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = Ανατέθηκε { $part }, αλλά πρέπει να ανατεθεί και { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } χρειάζεται ακόμη ανιχνευτή
    *[other] { $parts } χρειάζονται ακόμη ανιχνευτές
    }

## Tracker mounting method choose
onboarding-choose_mounting = Ποια μέθοδο βαθμονόμησης τοποθέτησης θέλετε να χρησιμοποιήσετε;

# Multiline text
onboarding-choose_mounting-description = Ο προσανατολισμός τοποθέτησης διορθώνει τη θέση των ανιχνευτών πάνω στο σώμα σας.

## Mounting method
mounting_method_modal-title = Πώς θέλετε να βαθμονομήσετε τους ανιχνευτές σας;
mounting_method_modal-description = Ο προσανατολισμός τοποθέτησης διορθώνει τη θέση των ανιχνευτών πάνω στο σώμα σας. Μπορείτε να το αλλάξετε αργότερα στις ρυθμίσεις.

# Italicized text
mounting_method-preparation = Σταθείτε όρθιοι και κάντε πλήρη επαναφορά πριν από τη βαθμονόμηση με βήμα ή στάση.
mounting_method-recommended = Προτεινόμενη
mounting_method-select = Επιλογή
mounting_method-step = Τοποθέτηση με βήμα
mounting_method-step-description = Ξεκινήστε με ένα βήμα μπροστά. Στη βαθμονόμηση με καθοδήγηση μπορεί να σας ζητηθούν επιπλέον κινήσεις.
mounting_method-step-needs_positional_head = Απαιτεί κράνος VR ή ανιχνευτή με παρακολούθηση θέσης.
mounting_method-pose = Τοποθέτηση με στάση
mounting_method-pose-description = Κρατήστε στάση σκι για να βαθμονομήσετε τους ανιχνευτές σας.
mounting_method-manual = Χειροκίνητη τοποθέτηση
mounting_method-manual-description = Επιλέξτε χειροκίνητα τον προσανατολισμό τοποθέτησης για κάθε ανιχνευτή.

## Tracker step mounting setup
onboarding-step_mounting-title = Βαθμονόμηση τοποθέτησης με βήμα
onboarding-step_mounting-description = Για να λειτουργούν σωστά οι ανιχνευτές σας, πρέπει να τους ορίσουμε έναν προσανατολισμό τοποθέτησης ώστε να ευθυγραμμίζονται με τη φυσική τους θέση πάνω σας.
onboarding-step_mounting-step-title = Βαθμονόμηση τοποθέτησης με βήμα
onboarding-step_mounting-step-0 = 1. Πατήστε το κουμπί «Βαθμονόμηση τοποθέτησης».
onboarding-step_mounting-step-1 = 2. Κάντε ένα βήμα ευθεία μπροστά με το αριστερό πόδι και φέρτε το δεξί δίπλα του. Σταθείτε ακίνητοι με τον κορμό όρθιο, τα πόδια στο άνοιγμα των γοφών και τα χέρια κάτω.

## Step mounting calibration
step_mounting-title = Βαθμονόμηση τοποθέτησης με βήμα

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Κάντε ένα βήμα ευθεία μπροστά με το αριστερό πόδι και φέρτε το δεξί δίπλα του. Σταθείτε ακίνητοι με τον κορμό όρθιο, τα πόδια στο άνοιγμα των γοφών και τα χέρια κάτω.
step_mounting-instructions-RECORDING = Μείνετε ακίνητοι μόλις σταματήσετε, η καταγραφή συνεχίζεται.
step_mounting-instructions-NEED_MORE_MOVEMENT = Κάντε την επόμενη κίνηση όπως φαίνεται. Ισιώστε τον κορμό, κατεβάστε τα χέρια και μείνετε ακίνητοι.
step_mounting-instructions-PROCESSING = Περιμένετε, υπολογίζεται η μετατόπιση τοποθέτησης...
step_mounting-status-WAITING_FOR_MOVEMENT = Αναμονή για κίνηση...
step_mounting-status-RECORDING = Καταγραφή του βήματός σας...
step_mounting-status-NEED_MORE_MOVEMENT = Κάντε ένα ακόμη βήμα ή κάντε ένα βήμα πίσω...
step_mounting-status-PROCESSING = Επεξεργασία...
step_mounting-status-DONE = Ολοκληρώθηκε!
step_mounting-status-ERROR_NO_DATA = Δεν εντοπίστηκε καμία κίνηση. Δοκιμάστε ξανά.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Οι κινήσεις έδειξαν διαφορετικές κατευθύνσεις. Κάντε την κίνηση που βλέπετε χωρίς να στρίψετε, ισιώστε τον κορμό και δοκιμάστε ξανά.
step_mounting-status-ERROR_TIMEOUT = Έληξε το χρονικό όριο αναμονής για κίνηση. Δοκιμάστε ξανά.
step_mounting-cancel = Ακύρωση
step_mounting-close = Κλείσιμο
step_mounting-recording = Οι τελευταίες 8 καταγραφές των αισθητήρων παραμένουν σε αυτή τη συσκευή. Αναζητήστε τα αρχεία step-*.tsv στον φάκελο καταγραφών.
step_mounting-open-error = Δεν ήταν δυνατό το άνοιγμα του φακέλου καταγραφών.
step_mounting-next = Επόμενο βήμα
step_mounting-retry = Δοκιμάστε ξανά
step_mounting-intro = Κάντε ένα βήμα μπροστά για να βαθμονομήσετε την κατεύθυνση των ανιχνευτών. Αν χρειαστούν περισσότερα δεδομένα, ακολουθήστε τις οδηγίες για μία επιπλέον κίνηση κάθε φορά.
step_mounting-quick-intro = Κοιτάξτε ευθεία και μείνετε ακίνητοι μέχρι το σήμα εκκίνησης (θα ακούσετε έναν τόνο αν ο ήχος είναι ενεργός). Κάντε ένα βήμα ευθεία μπροστά με το αριστερό πόδι και φέρτε το δεξί δίπλα του. Σταθείτε ακίνητοι με τον κορμό όρθιο, τα πόδια στο άνοιγμα των γοφών και τα χέρια κάτω. Δεν χρειάζονται άλλες κινήσεις.
step_mounting-quick-partial = Μόνο οι ανιχνευτές χωρίς αξιοποιήσιμα δεδομένα διατήρησαν τη ρύθμισή τους. Δοκιμάστε «Με καθοδήγηση» στις ρυθμίσεις.
step_mounting-space = Αφήστε αρκετό χώρο για να κάνετε ένα άνετο βήμα και να σηκώσετε τα χέρια σας. Μείνετε στην περιοχή παρακολούθησης της κάσκας.
step_mounting-stance = Σταθείτε όρθιοι με τα πέλματα παράλληλα στο άνοιγμα των γοφών και τα χέρια χαλαρά στο πλάι. Κοιτάξτε ευθεία μπροστά και μείνετε ακίνητοι μέχρι το σήμα.
step_mounting-ready = Όλα έτοιμα. Κρατήστε αυτή τη στάση όταν πατήσετε «Έναρξη».
step_mounting-checking = Έλεγχος ετοιμότητας των ανιχνευτών και της κάσκας…
step_mounting-keep-facing = Μείνετε στραμμένοι προς την ίδια κατεύθυνση. Μη γυρίσετε το κεφάλι για να δείτε την οθόνη όσο κινείστε.
step_mounting-prepare-next = Επόμενη κίνηση
step_mounting-prepare-repeat = Η τελευταία κίνηση δεν ήταν σαφής. Ετοιμαστείτε να την επαναλάβετε.
step_mounting-countdown = Μείνετε ακίνητοι. Έναρξη σε { $seconds } δευτ.
step_mounting-start-now = Ξεκινήστε τώρα
step_mounting-repeat-now = Επαναλάβετε τώρα την κίνηση
step_mounting-motion-Stand-title = Σταθείτε όρθιοι και μείνετε ακίνητοι
step_mounting-motion-Stand-description = Πατήστε με ολόκληρα τα πέλματα στο πάτωμα, παράλληλα στο άνοιγμα των γοφών. Κατεβάστε τα χέρια και κοιτάξτε ευθεία μπροστά. Περιμένετε την επόμενη οδηγία πριν κινηθείτε.
step_mounting-motion-Step-title = Κάντε ένα άνετο βήμα
step_mounting-motion-Step-description = Κάντε ένα βήμα ευθεία μπροστά με το αριστερό πόδι και φέρτε το δεξί δίπλα του. Σταθείτε ακίνητοι με τον κορμό όρθιο, τα πόδια στο άνοιγμα των γοφών και τα χέρια κάτω.
step_mounting-side-warning = Η δεξιά πλευρά κινήθηκε πρώτη. Αν ξεκινήσατε με το αριστερό πόδι, ελέγξτε αυτές τις αντιστοιχίσεις.
step_mounting-side-arm = Αντιμετάθεση αν επαναληφθεί στο επόμενο βήμα
step_mounting-side-disarm = Ακύρωση αυτόματης αντιμετάθεσης
step_mounting-side-swapped = Η αριστερή και η δεξιά πλευρά άλλαξαν θέση. Κάντε πλήρη επαναφορά και επαναλάβετε τη βαθμονόμηση.
step_mounting-side-undo = Αναίρεση αντιμετάθεσης
step_mounting-motion-Step-again = Το βήμα ήταν πολύ μικρό για να μετρηθεί. Αν είναι ασφαλές, κάντε άλλο ένα άνετο βήμα μπροστά ή πίσω χωρίς να γυρίσετε. Φέρτε τα πόδια στην ίδια ευθεία και μείνετε ακίνητοι.
step_mounting-motion-Bend-title = Λυγίστε ελαφρά τα γόνατα
step_mounting-motion-Bend-description = Σταθείτε ακίνητοι με τα χέρια κάτω. Λυγίστε λίγο τα γόνατα, φέρνοντάς τα μπροστά πάνω από τα δάχτυλα των ποδιών. Κρατήστε τις φτέρνες στο πάτωμα. Ισιώστε το σώμα και μείνετε πάλι ακίνητοι.
step_mounting-shin-weak = Ασαφής κατεύθυνση της κνήμης
step_mounting-shin-next-run = Στην επόμενη βαθμονόμηση κοιτάξτε ευθεία μπροστά. Σταθείτε όρθιοι και ακίνητοι πριν και μετά το λύγισμα. Φέρτε τα γόνατα μπροστά πάνω από τα δάχτυλα των ποδιών, με τις φτέρνες στο πάτωμα.
step_mounting-motion-Heels-title = Σηκώστε και κατεβάστε τις φτέρνες
step_mounting-motion-Heels-description = Κρατήστε τα δάχτυλα των ποδιών στο πάτωμα. Σηκώστε αργά και τις δύο φτέρνες μία φορά, κάντε μια παύση και κατεβάστε τις μαζί. Μείνετε ακίνητοι για ένα δευτερόλεπτο και περιμένετε την επόμενη οδηγία.
step_mounting-motion-Arms-title = Σηκώστε και τα δύο χέρια τεντωμένα μπροστά
step_mounting-arm-stance = Κατά την επαναφορά και το βήμα, κρατήστε τα χέρια στο πλάι και τους καρπούς ίσιους. Μην κουνάτε τα χέρια μπρος πίσω.
step_mounting-motion-Arms-description = Κρατήστε τους καρπούς ίσιους. Σηκώστε και τα δύο χέρια τεντωμένα μπροστά μέχρι το ύψος των ώμων, όχι προς τα πλάγια. Κατεβάστε τα στο πλάι και μείνετε ακίνητοι.
step_mounting-motion-Lean-title = Γείρετε τον κορμό μπροστά
step_mounting-motion-Lean-description = Με τα πέλματα στο πάτωμα, γείρετε τον κορμό μπροστά από τους γοφούς χωρίς να στρίψετε. Ισιώστε εντελώς τον κορμό, κατεβάστε τα χέρια και μείνετε ακίνητοι.
step_mounting-replay = Επανάληψη προβολής της κίνησης
step_mounting-body-progress = Έτοιμα μέρη του σώματος: { $ready } από { $total }
step_mounting-body-results = Αποτελέσματα ανά μέρος του σώματος
step_mounting-issue-Pending = Αναμονή για την κίνηση που βλέπετε
step_mounting-issue-Missing = Δεν υπάρχουν πρόσφατα δεδομένα. Συνδέστε ξανά τον ανιχνευτή
step_mounting-issue-Gap = Πολύ λίγα διαδοχικά δείγματα
step_mounting-issue-Moving = Ισιώστε τον κορμό και μείνετε ακίνητοι
step_mounting-issue-Weak = Ασαφής κατεύθυνση
step_mounting-issue-Inconsistent = Οι κατευθύνσεις δεν συμφωνούν
step_mounting-issue-Ready = Έτοιμο. Το αποτέλεσμα διατηρείται για αυτή τη βαθμονόμηση
step_mounting-issue-Applied = Εφαρμόστηκε
step_mounting-issue-AppliedEstimate = Εφαρμόστηκε (εκτίμηση)
step_mounting-issue-Unavailable = Δεν εφαρμόστηκε. Άλλαξε ο ανιχνευτής ή η αντιστοίχισή του
step_mounting-unapplied-Pending = Χωρίς αλλαγή. Η κίνηση δεν ολοκληρώθηκε
step_mounting-unapplied-Missing = Χωρίς αλλαγή. Δεν υπάρχουν πρόσφατα δεδομένα από τον ανιχνευτή
step_mounting-unapplied-Gap = Χωρίς αλλαγή. Δεν υπάρχουν αρκετά δεδομένα χωρίς διακοπές
step_mounting-unapplied-Moving = Χωρίς αλλαγή. Δεν καταγράφηκε σταθερή όρθια στάση στο τέλος
step_mounting-unapplied-Weak = Χωρίς αλλαγή. Η κατεύθυνση δεν ήταν σαφής
step_mounting-unapplied-Inconsistent = Χωρίς αλλαγή. Οι μετρήσεις έδειξαν διαφορετικές κατευθύνσεις
step_mounting-unapplied-Ready = Η εκτίμηση είναι έτοιμη, αλλά δεν εφαρμόστηκε
step_mounting-unapplied-Unavailable = Χωρίς αλλαγή. Άλλαξε ο ανιχνευτής ή η αντιστοίχισή του
step_mounting-result-applied = Η ρύθμιση τοποθέτησης εφαρμόστηκε σε { $applied } από { $total } μέρη του σώματος.
step_mounting-result-partial = Η ρύθμιση τοποθέτησης εφαρμόστηκε σε { $applied } από { $total } μέρη του σώματος. Τα υπόλοιπα έμειναν αμετάβλητα.
step_mounting-result-none = Δεν εφαρμόστηκε καμία αλλαγή στην τοποθέτηση. Ελέγξτε τα μέρη του σώματος που επισημαίνονται και ξεκινήστε ξανά.
step_mounting-verify-title = Ελέγξτε το αποτέλεσμα
step_mounting-verify-description = Σηκώστε το αριστερό γόνατο και μετά το δεξί. Βεβαιωθείτε ότι και τα δύο γόνατα δείχνουν μπροστά. Σηκώστε τα δάχτυλα του ενός ποδιού και μετά του άλλου. Αν στο μοντέλο κινείται το αντίθετο πόδι, ελέγξτε τις αντιστοιχίσεις πριν επαναλάβετε τη βαθμονόμηση.
step_mounting-verify-arms = Σηκώστε το αριστερό χέρι και μετά το δεξί. Βεβαιωθείτε ότι στο μοντέλο κινούνται ο βραχίονας και το χέρι της ίδιας πλευράς. Αν κινείται η άλλη πλευρά, ελέγξτε τις αντιστοιχίσεις των βραχιόνων και των χεριών.
step_mounting-start-new = Νέα βαθμονόμηση
step_mounting-error-start = Δεν ήταν δυνατή η έναρξη της βαθμονόμησης τοποθέτησης.
step_mounting-error-cancel = Δεν ήταν δυνατή η ακύρωση της βαθμονόμησης τοποθέτησης.
step_mounting-error-reset = Δεν ήταν δυνατή η πλήρης επαναφορά.
step_mounting-error-directions = Οι κινήσεις έδειξαν διαφορετικές κατευθύνσεις. Κάντε την κίνηση που βλέπετε χωρίς να στρίψετε, ισιώστε τον κορμό και δοκιμάστε ξανά.
step_mounting-status-ERROR_HEAD_TRACKING = Η παρακολούθηση της κάσκας άλλαξε ή διακόπηκε. Μείνετε στην περιοχή παρακολούθησης, περιμένετε να σταθεροποιηθεί η παρακολούθηση και ξεκινήστε ξανά. Δεν εφαρμόστηκε καμία αλλαγή στην τοποθέτηση.
overlay-repeat-motion = Επανάληψη κίνησης
overlay-retry-unapplied = Νέα μέτρηση για όσα λείπουν
overlay-details = Λεπτομέρειες
overlay-next = Επόμενο
overlay-previous = Προηγούμενο
overlay-saving = Αποθήκευση βαθμονόμησης…
overlay-save-failed = Δεν ήταν δυνατή η αποθήκευση της βαθμονόμησης.
overlay-input-unavailable = Τα χειριστήρια δεν είναι διαθέσιμα. Συνεχίστε στον υπολογιστή.
overlay-display = Προβολή
overlay-low-battery = Χαμηλή μπαταρία
overlay-pin = Στερέωση στον χώρο
overlay-unpin = Ακολουθεί το κεφάλι
overlay-drag = Στόχευσε τον τίτλο του αιωρούμενου πίνακα και κράτησε τη σκανδάλη για να τον μετακινήσεις.
overlay-distance = Απόσταση
overlay-height = Ύψος
overlay-size = Μέγεθος
overlay-opacity = Αδιαφάνεια
overlay-defaults = Προεπιλογές
overlay-display-error = Δεν ήταν δυνατή η αποθήκευση των ρυθμίσεων προβολής.
overlay-action-error = Η ενέργεια δεν είναι διαθέσιμη. Ελέγξτε τις συσκευές σας.
overlay-swap-armed = Επαναλάβετε το βήμα για να επιβεβαιώσετε την αντιμετάθεση.
overlay-back = Πίσω
overlay-paused = Η μέτρηση έχει διακοπεί προσωρινά
overlay-pause = Παύση μέτρησης
overlay-resume = Συνέχιση μέτρησης
overlay-retry-save = Νέα προσπάθεια αποθήκευσης
overlay-height-calibration = Μέτρηση ύψους
settings-general-step_mounting_algorithm = Αλγόριθμος τοποθέτησης με βήμα
settings-general-step_mounting_algorithm-description = Επιλέξτε πώς η τοποθέτηση με βήμα εκτιμά την κατεύθυνση του ανιχνευτή από το βήμα σας.
settings-general-step_mounting_algorithm-enhanced = Με καθοδήγηση
settings-general-step_mounting_algorithm-enhanced-description = Συνδυάζει τη μετατόπιση του βήματος και την περιστροφή των ανιχνευτών. Ζητά πρόσθετες κινήσεις μόνο αν η κατεύθυνση παραμένει ασαφής.
settings-general-step_mounting_algorithm-quick = Γρήγορο βήμα
settings-general-step_mounting_algorithm-quick-description = Αρκεί ένα βήμα. Η εκτιμώμενη κατεύθυνση κάθε ανιχνευτή εφαρμόζεται ακόμη και όταν η εκτίμηση είναι αβέβαιη.
settings-general-step_mounting_algorithm-quick-warning = Το γρήγορο βήμα μπορεί να δώσει λιγότερο ακριβή αποτελέσματα.
settings-general-step_mounting_algorithm-classic = Κλασικός
settings-general-step_mounting_algorithm-classic-description = Αντιστοιχεί στον αλγόριθμο του SlimeVR: εκτελεί διπλή ολοκλήρωση της επιτάχυνσης σε ελάχιστο παράθυρο 3 s και συγκρίνει τη μετατόπιση των άκρων.
settings-general-fk_settings-constraint_mode = Προφίλ περιορισμών αρθρώσεων
settings-general-fk_settings-constraint_mode-description = Επιλέξτε ανάμεσα σε αποζευγμένα ανατομικά όρια και τους κώνους περιορισμού του SlimeVR για σύγκριση A/B.
settings-general-fk_settings-constraint_mode-anatomical = Βελτιωμένο (Ανατομικό)
settings-general-fk_settings-constraint_mode-anatomical-description = Αποζευγνύει την εκτροπή (yaw) του αστραγάλου από την ανάσπαση/πρηνισμό, συνδέει τη στροφή του γόνατος με την κάμψη, διαχωρίζει την πλάγια κάμψη του αγκώνα από την περιστροφή του αντιβραχίου και εφαρμόζει ξανά περιορισμούς στα πέλματα μετά το IK.
settings-general-fk_settings-constraint_mode-classic = Κλασικό
settings-general-fk_settings-constraint_mode-classic-description = Αντιστοιχεί στους κώνους περιορισμού του SlimeVR (κώνος αστραγάλου 55°, κώνος γόνατος 65°, χωρίς εκ νέου περιορισμό αστραγάλου μετά το IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Χειροκίνητη τοποθέτηση
onboarding-manual_mounting-description = Κάντε κλικ σε κάθε ανιχνευτή και επιλέξτε με ποιον τρόπο είναι τοποθετημένος
onboarding-manual_mounting-next = Επόμενο βήμα
onboarding-manual_mounting-automatic-title = Αυτόματα τοποθετημένοι
onboarding-manual_mounting-automatic-description = Αυτοί ορίστηκαν μέσω βαθμονόμησης τοποθέτησης. Επιλέξτε έναν για να ορίσετε χειροκίνητα την κατεύθυνσή του.
onboarding-manual_mounting-assign_link-title = Λείπει κάποιος ανιχνευτής;
onboarding-manual_mounting-assign_link-description = Εδώ εμφανίζονται μόνο οι ανιχνευτές που έχουν ανατεθεί σε κάποιο μέρος του σώματος

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Βαθμονόμηση τοποθέτησης
onboarding-automatic_mounting-description = Για να λειτουργούν σωστά οι ανιχνευτές σας, πρέπει να τους ορίσουμε έναν προσανατολισμό τοποθέτησης ώστε να ευθυγραμμίζονται με τη φυσική τους θέση πάνω σας.
onboarding-automatic_mounting-manual_mounting = Χειροκίνητη τοποθέτηση
onboarding-automatic_mounting-next = Επόμενο βήμα
onboarding-automatic_mounting-prev_step = Προηγούμενο βήμα
onboarding-automatic_mounting-done-title = Οι προσανατολισμοί τοποθέτησης βαθμονομήθηκαν.
onboarding-automatic_mounting-done-description = Η βαθμονόμηση τοποθέτησης ολοκληρώθηκε!
onboarding-automatic_mounting-done-restart = Δοκιμάστε ξανά
onboarding-automatic_mounting-mounting_reset-title = Βαθμονόμηση τοποθέτησης
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Λυγίστε τα γόνατα σε στάση «σκι» με τον κορμό σας γερμένο μπροστά{ $feet ->
    [tiptoe] , στηριζόμενοι στις μύτες των ποδιών σας
    *[flat] { "" }
    }. { $arms ->
    [forward] Τεντώστε τα χέρια σας ευθεία μπροστά σας.
    [tpose_up] Ανοίξτε τα χέρια σας τεντωμένα στο πλάι στις 90 μοίρες.
    [tpose_down] Αφήστε τα χέρια σας χαλαρά στα πλάγια.
    *[back] Κρατήστε τα χέρια σας λυγισμένα.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Πατήστε το κουμπί «Βαθμονόμηση τοποθέτησης» και περιμένετε 3 δευτερόλεπτα μέχρι να επαναφερθούν οι προσανατολισμοί τοποθέτησης των ανιχνευτών.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Σταθείτε στις μύτες των ποδιών σας με τα δύο πέλματα να κοιτούν μπροστά. Εναλλακτικά, μπορείτε να το κάνετε καθιστοί σε μια καρέκλα.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Πατήστε το κουμπί «Βαθμονόμηση πελμάτων» και περιμένετε 3 δευτερόλεπτα μέχρι να επαναφερθούν οι προσανατολισμοί τοποθέτησης των ανιχνευτών.
onboarding-automatic_mounting-preparation-title = Προετοιμασία
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Πατήστε το κουμπί «Πλήρης επαναφορά».
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Σταθείτε όρθιοι με τα χέρια σας στα πλάγια. Βεβαιωθείτε ότι κοιτάζετε μπροστά.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Κρατήστε τη στάση μέχρι να λήξει το χρονόμετρο των 3 δευτερολέπτων.
onboarding-automatic_mounting-preparation-v2-done = Φαίνεται ότι έχετε ήδη εκτελέσει πλήρη επαναφορά πρόσφατα!
onboarding-automatic_mounting-preparation-example-front = Σταθείτε όρθιοι, με τα πόδια παράλληλα, τα χέρια στα πλάγια και το βλέμμα μπροστά.
onboarding-automatic_mounting-preparation-example-side = Από το πλάι, μείνετε ίσιοι και μη γέρνετε.
onboarding-automatic_mounting-preparation-example-wrong = Μην ανοίγετε τα πόδια ή τα χέρια σας.
onboarding-automatic_mounting-return-home = Έτοιμο

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Επιστροφή στις κλιμακωτές αναλογίες
onboarding-manual_proportions-fine_tuning_button = Αυτόματη μικρορύθμιση αναλογιών
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Συνδέστε ένα κράνος VR για να χρησιμοποιήσετε την αυτόματη μικρορύθμιση
onboarding-manual_proportions-arms_from_controllers = Ορισμός χεριών από χειριστήρια
onboarding-manual_proportions-arms_from_controllers-tip = Τεντώστε τα χέρια σας ίσια κρατώντας τα χειριστήρια πριν τελειώσει η αντίστροφη μέτρηση για ορισμό μήκους βραχίονα και πήχη.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Συνδέστε ένα σετ VR και τουλάχιστον ένα ανιχνευόμενο χειριστήριο για μέτρηση μήκους χεριών.
onboarding-manual_proportions-export = Εξαγωγή αναλογιών
onboarding-manual_proportions-import = Εισαγωγή αναλογιών
onboarding-manual_proportions-normal_increment = Κανονικό βήμα
onboarding-manual_proportions-precise_increment = Βήμα ακριβείας
onboarding-manual_proportions-grouped_proportions = Ομαδοποιημένες αναλογίες
onboarding-manual_proportions-all_proportions = Όλες οι αναλογίες
onboarding-manual_proportions-estimated_height = Εκτιμώμενο ύψος χρήστη

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Επιστροφή στις χειροκίνητες αναλογίες
onboarding-automatic_proportions-title = Μέτρηση του σώματός σας
onboarding-automatic_proportions-description = Για να λειτουργούν σωστά οι ανιχνευτές σας, πρέπει να γνωρίζουμε το μήκος των οστών σας. Αυτή η σύντομη βαθμονόμηση θα το μετρήσει για εσάς.
onboarding-automatic_proportions-prev_step = Προηγούμενο βήμα
onboarding-automatic_proportions-put_trackers_on-title = Φορέστε τους ανιχνευτές σας
onboarding-automatic_proportions-put_trackers_on-description = Για να βαθμονομήσουμε τις αναλογίες σας, θα χρησιμοποιήσουμε τους ανιχνευτές που μόλις αναθέσατε. Φορέστε όλους τους ανιχνευτές σας· μπορείτε να δείτε ποιος είναι ποιος στο σχήμα στα δεξιά.
onboarding-automatic_proportions-put_trackers_on-next = Φοράω όλους τους ανιχνευτές μου
onboarding-automatic_proportions-requirements-title = Απαιτήσεις

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = Διαθέτετε τουλάχιστον αρκετούς ανιχνευτές για την παρακολούθηση των ποδιών σας (συνήθως 5 ανιχνευτές).
    Έχετε ενεργοποιήσει και φοράτε τους ανιχνευτές και το κράνος VR σας.
    Οι ανιχνευτές και το κράνος VR σας είναι συνδεδεμένα στον διακομιστή του { -app-name } και λειτουργούν σωστά (π.χ. χωρίς κολλήματα, αποσυνδέσεις κ.λπ.).
    Το κράνος VR σας αναφέρει δεδομένα θέσης στον διακομιστή του { -app-name } (αυτό συνήθως σημαίνει ότι το SteamVR εκτελείται και είναι συνδεδεμένο με το { -app-name } μέσω του προγράμματος οδήγησης SteamVR του SlimeVR).
    Η παρακολούθησή σας λειτουργεί και αποδίδει με ακρίβεια τις κινήσεις σας (π.χ. έχετε κάνει πλήρη επαναφορά και οι ανιχνευτές κινούνται προς τη σωστή κατεύθυνση όταν κλωτσάτε, σκύβετε, κάθεστε κ.λπ.).
onboarding-automatic_proportions-requirements-next = Διάβασα τις απαιτήσεις
onboarding-automatic_proportions-start_recording-title = Ετοιμαστείτε να κινηθείτε
onboarding-automatic_proportions-start_recording-description = Τώρα θα καταγράψουμε μερικές συγκεκριμένες στάσεις και κινήσεις. Θα εμφανιστούν στην επόμενη οθόνη. Να είστε έτοιμοι να ξεκινήσετε μόλις πατηθεί το κουμπί!
onboarding-automatic_proportions-start_recording-next = Έναρξη καταγραφής
onboarding-automatic_proportions-recording-title = REC
onboarding-automatic_proportions-recording-description-p0 = Καταγραφή σε εξέλιξη...
onboarding-automatic_proportions-recording-description-p1 = Κάντε τις κινήσεις που φαίνονται παρακάτω:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Σταθείτε όρθιοι και περιστρέψτε το κεφάλι σας κυκλικά.
    Σκύψτε μπροστά και κάντε βαθύ κάθισμα. Ενώ βρίσκεστε στο κάθισμα, κοιτάξτε αριστερά και έπειτα δεξιά.
    Στρέψτε τον κορμό σας προς τα αριστερά (αριστερόστροφα) και έπειτα σκύψτε προς το έδαφος.
    Στρέψτε τον κορμό σας προς τα δεξιά (δεξιόστροφα) και έπειτα σκύψτε προς το έδαφος.
    Περιστρέψτε τους γοφούς σας κυκλικά σαν να κάνετε χούλα χουπ.
    Αν απομένει χρόνος στην καταγραφή, μπορείτε να επαναλάβετε αυτά τα βήματα μέχρι να ολοκληρωθεί.
onboarding-automatic_proportions-recording-processing = Επεξεργασία αποτελέσματος

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] Απομένει 1 δευτερόλεπτο
    *[other] Απομένουν { $time } δευτερόλεπτα
    }
onboarding-automatic_proportions-verify_results-title = Επαλήθευση αποτελεσμάτων
onboarding-automatic_proportions-verify_results-description = Ελέγξτε τα παρακάτω αποτελέσματα· φαίνονται σωστά;
onboarding-automatic_proportions-verify_results-results = Αποτελέσματα καταγραφής
onboarding-automatic_proportions-verify_results-processing = Επεξεργασία αποτελέσματος
onboarding-automatic_proportions-verify_results-redo = Επανάληψη καταγραφής
onboarding-automatic_proportions-verify_results-confirm = Είναι σωστά
onboarding-automatic_proportions-done-title = Οι μετρήσεις του σώματος αποθηκεύτηκαν.
onboarding-automatic_proportions-done-description = Η βαθμονόμηση των αναλογιών του σώματός σας ολοκληρώθηκε!
onboarding-automatic_proportions-error_modal-v2 = <b>Προειδοποίηση:</b> Παρουσιάστηκε σφάλμα κατά την εκτίμηση των αναλογιών!
    Πιθανότατα πρόκειται για πρόβλημα στη βαθμονόμηση τοποθέτησης. Βεβαιωθείτε ότι η παρακολούθηση λειτουργεί σωστά πριν δοκιμάσετε ξανά.
    <docs>Δείτε την τεκμηρίωση</docs> ή μπείτε στον διακομιστή μας στο <discord>Discord</discord> για βοήθεια ^_^
onboarding-automatic_proportions-error_modal-confirm = Κατανοητό!
onboarding-automatic_proportions-smol_warning = Το ρυθμισμένο ύψος σας ({ $height }) είναι μικρότερο από το ελάχιστο αποδεκτό ύψος ({ $minHeight }).
    <b>Παρακαλούμε επαναλάβετε τις μετρήσεις και βεβαιωθείτε ότι είναι σωστές.</b>
onboarding-automatic_proportions-smol_warning-cancel = Πίσω

## User height calibration
onboarding-user_height-title = Ποιο είναι το ύψος σας;
onboarding-user_height-need_head_tracker = Για τη βαθμονόμηση απαιτούνται κράνος VR και χειριστήρια με παρακολούθηση θέσης.
onboarding-user_height-calculate = Αυτόματος υπολογισμός του ύψους μου
onboarding-user_height-error_bounds = Η τιμή είναι υπερβολικά υψηλή ή χαμηλή
onboarding-user_height-error_format = Λανθασμένη μορφή καταχώρισης
onboarding-user_height-next_step = Συνέχεια και αποθήκευση
onboarding-user_height-manual-proportions = Χειροκίνητες αναλογίες
onboarding-user_height-calibration-title = Πρόοδος βαθμονόμησης
onboarding-user_height-calibration-RECORDING_FLOOR = Ακουμπήστε ένα χειριστήριο στο πάτωμα για μισό δευτερόλεπτο. Περιμένετε το σήμα για να σηκωθείτε.
onboarding-user_height-calibration-WAITING_FOR_RISE = Σηκωθείτε αργά και μετά κοιτάξτε ευθεία μπροστά.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Σηκωθείτε ξανά όρθιοι και κοιτάξτε μπροστά
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Βεβαιωθείτε ότι το κεφάλι σας είναι ευθυγραμμισμένο οριζόντια
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Μην κοιτάζετε το πάτωμα
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Μην κοιτάζετε πολύ ψηλά
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Το χειριστήριο δείχνει προς τα πάνω. Ακουμπήστε το οριζόντια στο πάτωμα ή στηρίξτε την άκρη του στο πάτωμα.
onboarding-user_height-calibration-RECORDING_HEIGHT = Σταθείτε όρθιοι με ίσια πλάτη και μείνετε ακίνητοι για ένα δευτερόλεπτο.
onboarding-user_height-calibration-DONE = Επιτυχία!
onboarding-user_height-calibration-ERROR_TIMEOUT = Έληξε το χρονικό όριο μέτρησης. Ελέγξτε το ύψος του δαπέδου στο VR και την παρακολούθηση της κάσκας και του χειριστηρίου. Μετά δοκιμάστε ξανά.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Το ανιχνευμένο ύψος χρήστη είναι υπερβολικά μεγάλο, δοκιμάστε ξανά.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Το ανιχνευμένο ύψος χρήστη είναι υπερβολικά μικρό. Βεβαιωθείτε ότι στέκεστε ίσια και κοιτάζετε μπροστά στο τέλος της βαθμονόμησης.
onboarding-user_height-calibration-error = Η βαθμονόμηση απέτυχε
onboarding-user_height-manual-tip = Καθώς ρυθμίζετε το ύψος σας, δοκιμάστε διάφορες στάσεις και δείτε πώς ταιριάζει ο σκελετός με το σώμα σας.
onboarding-user_height-reset-warning = <b>Προειδοποίηση:</b> Αυτό θα επαναφέρει τις αναλογίες σας με βάση το ύψος σας.
    Είστε βέβαιοι ότι θέλετε να συνεχίσετε;

## Home
home-settings = Ρυθμίσεις αρχικής σελίδας
home-settings-close = Κλείσιμο
home-connection_group-wifi = Ανιχνευτές Wi-Fi
home-connection_group-driver = Συσκευές VR
home-connection_group-vmc = Ιχνηλάτες VMC
home-connection_group-vrc = Ιχνηλάτες VRChat OSC
home-new_trackers-count =
    { $count ->
    [one] { $count } νέος ιχνηλάτης
    *[other] { $count } νέοι ιχνηλάτες
    }
home-new_trackers-pill =
    { $count ->
    [one] { $count } νέος
    *[other] { $count } νέοι
    }
home-new_trackers-add = Προσθήκη
home-new_trackers-add_all = Προσθήκη όλων
home-new_trackers-adding = Σύνδεση…
home-new_trackers-ignore = Παράβλεψη μέχρι την επανεκκίνηση του { -app-name }
home-new_trackers-official_board = Ιχνηλάτης SlimeVR
home-no_trackers-title = Δεν υπάρχουν συνδεδεμένοι ιχνηλάτες
home-no_trackers-description = Συνδέστε έναν ιχνηλάτη ή ενεργοποιήστε τους υπάρχοντες ιχνηλάτες σας για να ξεκινήσετε
home-no_trackers-connect = Σύνδεση ιχνηλατών
home-no_trackers-guide = Προβολή οδηγού ρύθμισης

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Ζωντανή τηλεμετρία
tracker-connection-dongle_settings = Ρυθμίσεις δέκτη
tracker-connection-collapse = Σύμπτυξη ομάδας
tracker-connection-expand = Ανάπτυξη ομάδας

## Trackers Still On notification
trackers_still_on-modal-title = Ιχνηλάτες ακόμα ενεργοί
trackers_still_on-modal-description = Ένας ή περισσότεροι ιχνηλάτες είναι ακόμα ενεργοί.
    Θέλετε σίγουρα να εξέλθετε από το { -app-name };
trackers_still_on-modal-confirm = Έξοδος από το { -app-name }
trackers_still_on-modal-cancel = Μισό λεπτό...

## Firmware tool globals
firmware_tool-next_step = Επόμενο βήμα
firmware_tool-previous_step = Προηγούμενο βήμα
firmware_tool-ok = Φαίνεται εντάξει
firmware_tool-retry = Δοκιμή ξανά
firmware_tool-select_all = Επιλογή όλων των ιχνηλατών
firmware_tool-loading = Σύνδεση με τον διακομιστή

## Firmware tool Steps
firmware_tool = Εργαλείο υλικολογισμικού DIY
firmware_tool-description = Σας επιτρέπει να διαμορφώσετε και να εγγράψετε το υλικολογισμικό των DIY ιχνηλατών σας
firmware_tool-not_available = Ωχ, το εργαλείο υλικολογισμικού δεν είναι διαθέσιμο αυτή τη στιγμή. Επιστρέψτε αργότερα!
firmware_tool-not_compatible = Το εργαλείο υλικολογισμικού δεν είναι συμβατό με αυτήν την έκδοση του διακομιστή. Παρακαλούμε ενημερώστε τον διακομιστή σας!
firmware_tool-select_source = Επιλέξτε το υλικολογισμικό για εγγραφή
firmware_tool-select_source-description = Επιλέξτε το υλικολογισμικό που θέλετε να εγγράψετε στην πλακέτα σας
firmware_tool-select_source-error = Αδυναμία φόρτωσης πηγών
firmware_tool-select_source-board_type = Τύπος πλακέτας
firmware_tool-select_source-firmware = Πηγή υλικολογισμικού
firmware_tool-select_source-version = Έκδοση υλικολογισμικού
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Ανάπτυξης
firmware_tool-select_source-latest = Τελευταία
firmware_tool-select_source-prerelease = Προέκδοση
firmware_tool-select_source-not_selected = Δεν επιλέχθηκε πηγή
firmware_tool-select_source-no_boards = Δεν υπάρχουν διαθέσιμες πλακέτες για αυτήν την πηγή
firmware_tool-select_source-no_versions = Δεν υπάρχουν διαθέσιμες εκδόσεις για αυτήν την πηγή
firmware_tool-board_defaults = Διαμόρφωση της πλακέτας σας
firmware_tool-board_defaults-description = Ορίστε τις ακίδες (pins) ή τις ρυθμίσεις που αντιστοιχούν στο υλικό σας
firmware_tool-board_defaults-add = Προσθήκη

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Αφαίρεση
firmware_tool-board_defaults-reset = Επαναφορά προεπιλογών
firmware_tool-board_defaults-error-required = Απαιτούμενο πεδίο
firmware_tool-board_defaults-error-format = Μη έγκυρη μορφή
firmware_tool-board_defaults-error-format-number = Δεν είναι αριθμός
firmware_tool-flash_method_step = Μέθοδος εγγραφής
firmware_tool-flash_method_step-description = Παρακαλούμε επιλέξτε τη μέθοδο εγγραφής που θέλετε να χρησιμοποιήσετε
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Χρησιμοποιήστε την ασύρματη μέθοδο (OTA). Ο ιχνηλάτης σας θα χρησιμοποιήσει το Wi-Fi για να ενημερώσει το υλικολογισμικό του. Λειτουργεί μόνο σε ιχνηλάτες που έχουν ήδη ρυθμιστεί.
firmware_tool-flash_method_step-ota-info = Χρησιμοποιούμε τα διαπιστευτήρια του Wi-Fi σας για να εγγράψουμε τον ιχνηλάτη και να επιβεβαιώσουμε ότι όλα λειτούργησαν σωστά.
    <b>Δεν αποθηκεύουμε τα διαπιστευτήρια του Wi-Fi σας!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Χρησιμοποιήστε ένα καλώδιο USB για να ενημερώσετε τον ιχνηλάτη σας.
firmware_tool-flashbtn_step = Πατήστε το κουμπί εκκίνησης (boot)
firmware_tool-flashbtn_step-description = Πριν προχωρήσετε στο επόμενο βήμα, υπάρχουν μερικά πράγματα που πρέπει να κάνετε
firmware_tool-flashbtn_step-board_SLIMEVR = Απενεργοποιήστε τον ιχνηλάτη, αφαιρέστε το περίβλημα (αν υπάρχει), συνδέστε το καλώδιο USB στον υπολογιστή σας και, στη συνέχεια, ακολουθήστε τα κατάλληλα βήματα για την έκδοση της πλακέτας SlimeVR σας:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Ενεργοποιήστε τον ιχνηλάτη ενώ βραχυκυκλώνετε τη δεύτερη ορθογώνια επαφή FLASH από την άκρη στην επάνω πλευρά της πλακέτας με τη μεταλλική θωράκιση του μικροελεγκτή. Η λυχνία LED του ιχνηλάτη θα πρέπει να αναβοσβήσει σύντομα.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Ενεργοποιήστε τον ιχνηλάτη ενώ βραχυκυκλώνετε την κυκλική επαφή FLASH στην επάνω πλευρά της πλακέτας με τη μεταλλική θωράκιση του μικροελεγκτή. Η λυχνία LED του ιχνηλάτη θα πρέπει να αναβοσβήσει σύντομα.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Ενεργοποιήστε τον ιχνηλάτη ενώ κρατάτε πατημένο το κουμπί FLASH στην επάνω πλευρά της πλακέτας. Η λυχνία LED του ιχνηλάτη θα πρέπει να αναβοσβήσει σύντομα.
firmware_tool-flashbtn_step-board_OTHER = Πριν από την εγγραφή, πιθανότατα θα χρειαστεί να θέσετε τον ιχνηλάτη σε λειτουργία bootloader.
    Τις περισσότερες φορές, αυτό σημαίνει να πατήσετε το κουμπί εκκίνησης (boot) στην πλακέτα πριν ξεκινήσει η διαδικασία εγγραφής.
    Εάν η διαδικασία εγγραφής λήξει χρονικά στην αρχή, πιθανότατα σημαίνει ότι ο ιχνηλάτης δεν βρισκόταν σε λειτουργία bootloader.
    Ανατρέξτε στις οδηγίες εγγραφής της πλακέτας σας για να μάθετε πώς να εισέλθετε σε λειτουργία bootloader.
firmware_tool-flash_method_ota-title = Εγγραφή μέσω Wi-Fi
firmware_tool-flash_method_ota-devices = Εντοπισμένες συσκευές OTA:
firmware_tool-flash_method_ota-no_devices = Δεν υπάρχουν πλακέτες που να μπορούν να ενημερωθούν μέσω OTA, βεβαιωθείτε ότι έχετε επιλέξει τον σωστό τύπο πλακέτας
firmware_tool-flash_method_serial-title = Εγγραφή μέσω USB
firmware_tool-flash_method_serial-wifi = Διαπιστευτήρια Wi-Fi:
firmware_tool-flash_method_serial-devices-label = Εντοπισμένες σειριακές συσκευές:
firmware_tool-flash_method_serial-devices-placeholder = Επιλέξτε μια σειριακή συσκευή
firmware_tool-flash_method_serial-unknown_device = { $name } (μη αναγνωρισμένη)
firmware_tool-flash_method_serial-no_devices = Δεν εντοπίστηκαν συμβατές σειριακές συσκευές, βεβαιωθείτε ότι ο ιχνηλάτης είναι συνδεδεμένος
firmware_tool-build_step = Μεταγλώττιση
firmware_tool-build_step-description = Το υλικολογισμικό μεταγλωττίζεται, παρακαλούμε περιμένετε
firmware_tool-flashing_step = Εγγραφή
firmware_tool-flashing_step-description = Γίνεται εγγραφή στους ιχνηλάτες σας, παρακαλούμε ακολουθήστε τις οδηγίες στην οθόνη
firmware_tool-flashing_step-warning-v2 = Μην αποσυνδέσετε ή απενεργοποιήσετε τον ιχνηλάτη κατά τη διάρκεια της μεταφόρτωσης εκτός εάν σας ζητηθεί, καθώς μπορεί να καταστήσει την πλακέτα σας μη λειτουργική
firmware_tool-flashing_step-flash_more = Εγγραφή περισσότερων ιχνηλατών
firmware_tool-flashing_step-exit = Έξοδος

## firmware tool build status
firmware_tool-build-QUEUED = Αναμονή για μεταγλώττιση...
firmware_tool-build-CREATING_BUILD_FOLDER = Δημιουργία φακέλου μεταγλώττισης
firmware_tool-build-DOWNLOADING_SOURCE = Λήψη του πηγαίου κώδικα
firmware_tool-build-EXTRACTING_SOURCE = Αποσυμπίεση του πηγαίου κώδικα
firmware_tool-build-BUILDING = Μεταγλώττιση του υλικολογισμικού
firmware_tool-build-SAVING = Αποθήκευση της μεταγλώττισης
firmware_tool-build-DONE = Η μεταγλώττιση ολοκληρώθηκε
firmware_tool-build-ERROR = Αδυναμία μεταγλώττισης του υλικολογισμικού

## Firmware update status
firmware_update-status-DOWNLOADING = Λήψη του υλικολογισμικού
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Παρακαλούμε απενεργοποιήστε και ενεργοποιήστε ξανά τον ιχνηλάτη σας
firmware_update-status-AUTHENTICATING = Έλεγχος ταυτότητας με το MCU
firmware_update-status-UPLOADING = Μεταφόρτωση του υλικολογισμικού
firmware_update-status-SYNCING_WITH_MCU = Συγχρονισμός με το MCU
firmware_update-status-REBOOTING = Εφαρμογή της ενημέρωσης
firmware_update-status-PROVISIONING = Ορισμός διαπιστευτηρίων Wi-Fi
firmware_update-status-DONE = Η ενημέρωση ολοκληρώθηκε!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Δεν ήταν δυνατή η εύρεση της συσκευής
firmware_update-status-ERROR_TIMEOUT = Η διαδικασία ενημέρωσης έληξε χρονικά
firmware_update-status-ERROR_DOWNLOAD_FAILED = Δεν ήταν δυνατή η λήψη του υλικολογισμικού
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Αποτυχία ελέγχου ταυτότητας με το MCU
firmware_update-status-ERROR_UPLOAD_FAILED = Δεν ήταν δυνατή η μεταφόρτωση του υλικολογισμικού
firmware_update-status-ERROR_PROVISIONING_FAILED = Δεν ήταν δυνατός ο ορισμός των διαπιστευτηρίων Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Η μέθοδος ενημέρωσης δεν υποστηρίζεται
firmware_update-status-ERROR_UNKNOWN = Άγνωστο σφάλμα

## Dedicated Firmware Update Page
firmware_update-title = Ενημέρωση υλικολογισμικού
firmware_update-devices = Διαθέσιμες συσκευές
firmware_update-devices-description = Παρακαλούμε επιλέξτε τους ιχνηλάτες που θέλετε να ενημερώσετε στην τελευταία έκδοση του υλικολογισμικού SlimeVR.
firmware_update-no_devices = Παρακαλούμε βεβαιωθείτε ότι οι ιχνηλάτες που θέλετε να ενημερώσετε είναι ΕΝΕΡΓΟΠΟΙΗΜΕΝΟΙ και συνδεδεμένοι στο Wi-Fi!
firmware_update-changelog-title = Ενημέρωση στην έκδοση {$version}
firmware_update-looking_for_devices = Αναζήτηση συσκευών για ενημέρωση...
firmware_update-retry = Δοκιμή ξανά
firmware_update-update = Ενημέρωση επιλεγμένων ιχνηλατών
firmware_update-exit = Έξοδος

## Tray Menu
tray_menu-show = Εμφάνιση
tray_menu-hide = Απόκρυψη
tray_menu-quit = Τερματισμός

## First exit modal
tray_or_exit_modal-title = Τι να κάνει το κουμπί κλεισίματος;

# Multiline text
tray_or_exit_modal-description = Επιλέξτε εάν θέλετε να γίνεται έξοδος από τον διακομιστή ή ελαχιστοποίηση στην περιοχή ειδοποιήσεων (tray) όταν πατάτε το κουμπί κλεισίματος.

    Μπορείτε να το αλλάξετε αργότερα στις ρυθμίσεις διεπαφής!
tray_or_exit_modal-radio-exit = Έξοδος κατά το κλείσιμο
tray_or_exit_modal-radio-tray = Ελαχιστοποίηση στην περιοχή ειδοποιήσεων
tray_or_exit_modal-submit = Αποθήκευση
tray_or_exit_modal-cancel = Ακύρωση

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Προειδοποιήσεις ρυθμίσεων VRChat
vrc_config-page-desc = Αυτή η σελίδα εμφανίζει την κατάσταση των ρυθμίσεών σας στο VRChat και ποιες ρυθμίσεις δεν είναι συμβατές με το { -app-name }. Συνιστάται ιδιαίτερα να επιδιορθώσετε τυχόν προειδοποιήσεις που εμφανίζονται εδώ για την καλύτερη εμπειρία χρήσης με το { -app-name }.
vrc_config-page-help = Δεν μπορείτε να βρείτε τις ρυθμίσεις;
vrc_config-page-help-desc = Δείτε την <a>τεκμηρίωσή μας σχετικά με αυτό το θέμα!</a>
vrc_config-page-big_menu = Παρακολούθηση & IK (Μεγάλο μενού)
vrc_config-page-big_menu-desc = Ρυθμίσεις σχετικές με το IK στο μεγάλο μενού ρυθμίσεων
vrc_config-page-wrist_menu = Παρακολούθηση & IK (Μενού καρπού)
vrc_config-page-wrist_menu-desc = Ρυθμίσεις σχετικές με το IK στο μικρό μενού ρυθμίσεων (μενού καρπού)
vrc_config-on = Ενεργό
vrc_config-off = Ανενεργό
vrc_config-setting_name = Όνομα ρύθμισης VRChat
vrc_config-recommended_value = Προτεινόμενη τιμή
vrc_config-current_value = Τρέχουσα τιμή
vrc_config-mute = Σίγαση προειδοποίησης
vrc_config-mute-btn = Σίγαση
vrc_config-unmute-btn = Άρση σίγασης
vrc_config-legacy_mode = Χρήση παλαιάς επίλυσης IK
vrc_config-disable_shoulder_tracking = Απενεργοποίηση παρακολούθησης ώμων
vrc_config-tracker_model = Μοντέλο ιχνηλάτη FBT
vrc_config-avatar_measurement_type = Μέτρηση avatar
vrc_config-calibration_visuals = Εμφάνιση οπτικών στοιχείων βαθμονόμησης
vrc_config-user_height = Πραγματικό ύψος χρήστη
vrc_config-spine_mode = Λειτουργία σπονδυλικής στήλης FBT
vrc_config-spine_mode-UNKNOWN = Άγνωστη
vrc_config-spine_mode-LOCK_HIP = Κλείδωμα λεκάνης
vrc_config-spine_mode-LOCK_HEAD = Κλείδωμα κεφαλιού
vrc_config-spine_mode-LOCK_BOTH = Κλείδωμα και των δύο
vrc_config-tracker_model-UNKNOWN = Άγνωστο
vrc_config-tracker_model-AXIS = Άξονας
vrc_config-tracker_model-BOX = Κουτί
vrc_config-tracker_model-SPHERE = Σφαίρα
vrc_config-tracker_model-SYSTEM = Σύστημα
vrc_config-avatar_measurement_type-UNKNOWN = Άγνωστο
vrc_config-avatar_measurement_type-HEIGHT = Ύψος
vrc_config-avatar_measurement_type-ARM_SPAN = Άνοιγμα χεριών

## Error collection consent modal
error_collection_modal-title = Μπορούμε να συλλέγουμε σφάλματα;
error_collection_modal-subtitle = Η κοινοποίηση σφαλμάτων μάς βοηθά να εντοπίζουμε και να διορθώνουμε προβλήματα πιο γρήγορα.
error_collection_modal-change_later = Μπορείτε να αλλάξετε αυτήν τη ρύθμιση αργότερα στην ενότητα «Συμπεριφορά» της σελίδας ρυθμίσεων.
error_collection_modal-confirm = Συμφωνώ
error_collection_modal-cancel = Δεν θέλω

## Crash screen
crash_screen-title = Κάτι πήγε στραβά
crash_screen-description = Η διεπαφή κατέρρευσε. Η επαναφόρτωση συνήθως το διορθώνει. Εάν αναφέρετε αυτό το πρόβλημα, συμπεριλάβετε το παρακάτω αναγνωριστικό σφάλματος.
crash_screen-event_id = Αναγνωριστικό σφάλματος: { $id }
crash_screen-copy = Αντιγραφή αναγνωριστικού σφάλματος
crash_screen-reload = Επαναφόρτωση

## Tracking checklist section
tracking_checklist = Λίστα ελέγχου παρακολούθησης
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Ρυθμίσεις λίστας ελέγχου παρακολούθησης
tracking_checklist-settings-close = Κλείσιμο

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Σύμπτυξη λίστας ελέγχου
tracking_checklist-expand = Ανάπτυξη λίστας ελέγχου
tracking_checklist-status-incomplete = Ημιτελής προετοιμασία
tracking_checklist-status-partial =
    { $count ->
    [one] Έχετε 1 προειδοποίηση!
    *[other] Έχετε { $count } προειδοποιήσεις!
    }
tracking_checklist-status-complete = Είστε έτοιμοι να χρησιμοποιήσετε το { -app-name }!
tracking_checklist-MOUNTING_METHOD = Επιλέξτε μια μέθοδο βαθμονόμησης τοποθέτησης
tracking_checklist-MOUNTING_METHOD-desc = Επιλέξτε πώς βαθμονομούνται οι ιχνηλάτες σας ανάλογα με τον τρόπο που είναι τοποθετημένοι στο σώμα σας.
tracking_checklist-MOUNTING_METHOD-settings_desc = Εμφανίζεται όταν δεν έχετε επιλέξει μέθοδο βαθμονόμησης τοποθέτησης.
tracking_checklist-MOUNTING_CALIBRATION = Εκτελέστε βαθμονόμηση τοποθέτησης
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Εμφανίζεται όταν οι ιχνηλάτες σας χρειάζονται βαθμονόμηση τοποθέτησης.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Εκτελέστε βαθμονόμηση τοποθέτησης ποδιών
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Εμφανίζεται όταν οι ιχνηλάτες των ποδιών σας χρειάζονται βαθμονόμηση τοποθέτησης.
tracking_checklist-FULL_RESET = Εκτελέστε πλήρη επαναφορά
tracking_checklist-FULL_RESET-desc = Ορισμένοι ιχνηλάτες χρειάζονται επαναφορά.
tracking_checklist-FULL_RESET-settings_desc = Εμφανίζεται όταν ορισμένοι από τους ιχνηλάτες σας χρειάζονται πλήρη επαναφορά.
tracking_checklist-STEAMVR_DISCONNECTED = Σύνδεση στο SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = Το SteamVR δεν εκτελείται ή δεν έχετε συνδέσει ακόμα την κάσκα VR στο SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Εμφανίζεται όταν το SteamVR δεν εκτελείται ή δεν φορτώνεται το πρόγραμμα οδήγησης του SlimeVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Το πρόγραμμα οδήγησης έχει αποκλειστεί από το SteamVR λόγω προηγούμενης κατάρρευσης του SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Το πρόγραμμα οδήγησης είναι απενεργοποιημένο στις ρυθμίσεις του SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Το πρόγραμμα οδήγησης δεν είναι εγκατεστημένο.
tracking_checklist-STEAMVR_DISCONNECTED-open = Εκκίνηση SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Ενεργοποίηση προγράμματος οδήγησης
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Το πρόγραμμα οδήγησης ενεργοποιήθηκε. Ξεκινήστε το SteamVR χειροκίνητα ή επανεκκινήστε το αν εκτελείται ήδη.
tracking_checklist-STEAMVR_HANDS_ENABLED = Οι ιχνηλάτες χεριών είναι ενεργοποιημένοι
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Έχετε ενεργοποιήσει τους εικονικούς ιχνηλάτες χεριών του SteamVR. Αυτό θα κάνει τα κουμπιά να μη λειτουργούν στο SteamVR και στα παιχνίδια.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Εμφανίζεται όταν τα χέρια σας δρομολογούνται στο SteamVR/Monado με τρόπο που αντικαθιστά την είσοδο από τα πραγματικά χειριστήριά σας.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Απενεργοποίηση
tracking_checklist-STEAMVR_OSC_TRACKERS = Ελέγξτε τις εξόδους SteamVR και OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = Το πρόγραμμα οδήγησης του SteamVR είναι συνδεδεμένο. Αν χρησιμοποιείτε μόνο ιχνηλάτες SteamVR, απενεργοποιήστε τους ιχνηλάτες OSC για να μην εμφανίζονται διπλοί στο VRChat.
tracking_checklist-STANDABLE_INSTALLED = Το Standable είναι εγκατεστημένο
tracking_checklist-STANDABLE_INSTALLED-desc = Το Standable προκαλεί συχνά προβλήματα ιχνηλάτησης όταν χρησιμοποιείται παράλληλα με το { -app-name }. Θα πρέπει να απεγκαταστήσετε πλήρως το Standable από το Steam για να αποφύγετε προβλήματα.
    Πρέπει να κλείσετε το SteamVR πριν απεγκαταστήσετε το Standable στο Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Εμφανίζεται όταν είναι εγκατεστημένο το Standable, επειδή συχνά προκαλεί προβλήματα ιχνηλάτησης με το { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Βαθμονομήστε τους ιχνηλάτες σας
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Δεν εκτελέσατε βαθμονόμηση ιχνηλατών. Αφήστε τους ιχνηλάτες σας (επισημασμένους με κίτρινο χρώμα) ακίνητους σε μια σταθερή επιφάνεια για λίγα δευτερόλεπτα.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Εμφανίζεται όταν οι ιχνηλάτες σας πρέπει ακόμα να παραμείνουν ακίνητοι σε σταθερή επιφάνεια για βαθμονόμηση.
tracking_checklist-TRACKER_ERROR = Ιχνηλάτες με σφάλματα
tracking_checklist-TRACKER_ERROR-desc = Ορισμένοι από τους ιχνηλάτες σας παρουσιάζουν σφάλμα. Επανεκκινήστε τους ιχνηλάτες που επισημαίνονται με κίτρινο χρώμα.
tracking_checklist-TRACKER_ERROR-settings_desc = Εμφανίζεται όταν ένας ιχνηλάτης αναφέρει σφάλμα και χρειάζεται επανεκκίνηση.
tracking_checklist-VRCHAT_SETTINGS = Διαμόρφωση ρυθμίσεων VRChat
tracking_checklist-VRCHAT_SETTINGS-desc = Έχετε εσφαλμένες ρυθμίσεις στο VRChat! Αυτό μπορεί να επηρεάσει αρνητικά την ιχνηλάτησή σας.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Εμφανίζεται όταν οι ρυθμίσεις σας στο VRChat ενδέχεται να επηρεάσουν αρνητικά την ιχνηλάτηση.
tracking_checklist-VRCHAT_SETTINGS-open = Μετάβαση στις προειδοποιήσεις VRChat
tracking_checklist-UNASSIGNED_HMD = Η κάσκα VR δεν έχει ανατεθεί στο Κεφάλι
tracking_checklist-UNASSIGNED_HMD-desc = Η κάσκα VR θα πρέπει να ανατεθεί ως ιχνηλάτης κεφαλιού.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Εμφανίζεται όταν η κάσκα VR δεν έχει ανατεθεί στο κεφάλι.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Αλλαγή προφίλ δικτύου
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Το προφίλ δικτύου σας είναι ορισμένο ως «Δημόσιο» ({ $adapters }).
    Αυτό δεν συνιστάται για τη σωστή λειτουργία του { -app-name }.
    <PublicFixLink>Δείτε πώς να το διορθώσετε εδώ.</PublicFixLink>
    *[other] Ορισμένοι προσαρμογείς δικτύου σας είναι ορισμένοι ως «Δημόσιοι»:
    { $adapters }
    Αυτό δεν συνιστάται για τη σωστή λειτουργία του { -app-name }.
    <PublicFixLink>Δείτε πώς να το διορθώσετε εδώ.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Άνοιγμα Πίνακα Ελέγχου
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Εμφανίζεται όταν ένας προσαρμογέας δικτύου είναι ορισμένος ως «Δημόσιος», κάτι που μπορεί να εμποδίσει τη σύνδεση των ιχνηλατών.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Ρύθμιση συνεχούς βαθμονόμησης
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Ενεργοποιήστε τη συνεχή βαθμονόμηση για να μειώσετε την απόκλιση yaw των IMU 6 αξόνων
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Εμφανίζεται όταν η συνεχής βαθμονόμηση δεν είναι ενεργοποιημένη.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Άνοιγμα ρυθμίσεων συνεχούς βαθμονόμησης
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Ενεργοποίηση δεδομένων ιχνηλάτησης VRChat OSC
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = Το VRChat είναι συνδεδεμένο, αλλά δεν στέλνει πίσω τα δεδομένα ιχνηλάτησης κεφαλιού και χεριών. Ενεργοποιήστε τον διακόπτη δεδομένων ιχνηλάτησης OSC στις ρυθμίσεις του VRChat. <OscTrackingLink>Δείτε πώς να το ενεργοποιήσετε.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Εμφανίζεται όταν το VRChat είναι συνδεδεμένο, αλλά δεν επιστρέφει τα δεδομένα ιχνηλάτησης κεφαλιού και χεριών.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Μετάβαση στις ρυθμίσεις VRChat OSC
tracking_checklist-ignore = Αγνόηση
preview-recenter_mocap = Επανακεντράρισμα λειτουργίας Mocap
preview-disable_render = Απενεργοποίηση απόδοσης
preview-disabled_render = Απενεργοποιημένη απόδοση
preview-render_mode = Αλλαγή λειτουργίας απόδοσης
preview-reset_camera = Επαναφορά κάμερας
preview-tracking = Προεπισκόπηση τρισδιάστατης παρακολούθησης
preview-camera_controls = Χρησιμοποιήστε τα βέλη για περιστροφή της προβολής και το Shift με τα βέλη για μετακίνηση. Αλλάξτε την κλίμακα με τα πλήκτρα συν και πλην. Πατήστε Home για επαναφορά της κάμερας.
toolbar-mounting_calibration = Βαθμονόμηση τοποθέτησης
toolbar-mounting_calibration-pick_method = Επιλογή μεθόδου τοποθέτησης
toolbar-mounting_calibration-default = Σώμα
toolbar-mounting_calibration-feet = Πόδια
toolbar-mounting_calibration-toes = Δάχτυλα ποδιών
toolbar-mounting_calibration-fingers = Δάχτυλα χεριών
toolbar-drift_reset = Επαναφορά ολίσθησης
toolbar-assigned_trackers =
    { $count ->
    [one] { $count } ανατεθειμένος ιχνηλάτης
    *[other] { $count } ανατεθειμένοι ιχνηλάτες
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] { $count } μη ανατεθειμένος ιχνηλάτης
    *[other] { $count } μη ανατεθειμένοι ιχνηλάτες
    }

## Native app
titlebar-restore = Επαναφορά παραθύρου
navbar-checklist = Λίστα ελέγχου
navbar-more = Περισσότερα
navbar-vr_mode = Λειτουργία VR
sidebar-skeleton = 3D σκελετός
sidebar-skeleton-unavailable = Η προεπισκόπηση σκελετού δεν είναι διαθέσιμη
sidebar-resize = Αλλαγή μεγέθους δεξιού πλαισίου
settings-sidebar-resize = Αλλαγή μεγέθους μενού ρυθμίσεων
proportions-preview-resize = Αλλαγή μεγέθους προεπισκόπησης 3D
sidebar-hide = Απόκρυψη δεξιού πλαισίου
sidebar-show = Εμφάνιση δεξιού πλαισίου
bvh-save_path = Διαδρομή αρχείου BVH
home-connection_group-hid = Ιχνηλάτες HID
home-connection_group-dongle = Dongle #{ $id }
home-no_assigned_trackers-title = Δεν υπάρχουν ανατεθειμένοι ιχνηλάτες
home-no_assigned_trackers-description = Αναθέστε τους ιχνηλάτες σας για να εμφανιστούν σε αυτήν τη λίστα.
tracker-table-column-signal = Ping / Ισχύς σήματος
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Δεν υπάρχουν πρόσφατα δεδομένα ασύρματης τηλεμετρίας
tracker-continuous_calibration-locked = Συνεχής βαθμονόμηση κλειδωμένη
tracking_checklist-FIRMWARE_UPDATE = Ενημέρωση υλικολογισμικού ιχνηλατών

## Native settings
settings-section-select = Ενότητα ρυθμίσεων
settings-host-feature_unavailable = Το { $feature } δεν είναι διαθέσιμο σε αυτόν τον κεντρικό υπολογιστή.
settings-host-service_unavailable = Αυτός ο κεντρικός υπολογιστής δεν παρέχει υπηρεσία ρυθμίσεων.
settings-profiles-active_badge = Ενεργό
settings-profiles-no_active = Κανένα ενεργό προφίλ
settings-interface-behavior-start_on_boot = Εκκίνηση κατά τη σύνδεση
settings-interface-behavior-performance = Επιδόσεις
settings-interface-behavior-fast_mode = Γρήγορη λειτουργία
settings-interface-behavior-fast_mode-description = Πιο συχνή ανανέωση της ζωντανής διεπαφής.
settings-home-trackers = Εμφάνιση ιχνηλατών
settings-home-trackers-assigned = Ανατεθειμένοι ιχνηλάτες
settings-home-trackers-all = Όλοι οι ιχνηλάτες
settings-keybinds-delay_ms = Καθυστέρηση (χιλιοστά του δευτερολέπτου)
settings-keybinds-edit = Επεξεργασία
settings-keybinds-empty = Δεν έχουν καταχωριστεί ενέργειες συντομεύσεων.
settings-keybinds-record = Καταγραφή συντόμευσης
settings-keybinds-unbound = Χωρίς αντιστοίχιση
settings-tracking-filtering-description = Ισορροπία μεταξύ μειωμένου τρεμοπαίγματος και καθυστέρησης ιχνηλάτησης.
settings-tracking-position_constraints = Θέση και περιορισμοί
settings-trackers-calibration_group = Μαγνητόμετρο και βαθμονόμηση
settings-trackers-calibration_mode = Λειτουργία βαθμονόμησης
settings-trackers-drift_compensation = Αντιστάθμιση ολίσθησης
settings-value-seconds = { $label } (δευτερόλεπτα)
settings-resets-delays = Καθυστερήσεις επαναφοράς
settings-resets-delays-description = Χρόνος για να πάρετε θέση πριν από κάθε επαναφορά.
settings-resets-tap = Χτύπημα για επαναφορά
settings-resets-tap-description = Ενεργοποίηση χειρονομιών επαναφοράς σε υποστηριζόμενους ιχνηλάτες.
settings-routing-cell-fixed = Σταθερό
settings-routing-cell-na = Μ/Δ
settings-routing-output-driver_short = Οδηγός
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Αποστολή κεφαλιού
settings-osc-vrchat-send_toes = Αποστολή δακτύλων ποδιών
settings-osc-vrchat-use_oscquery = Εντοπισμός μέσω OSCQuery
settings-osc-vmc-avatar-pick = Επιλογή άβαταρ (.vrm ή .glb)…
settings-osc-vmc-avatar-clear = Εκκαθάριση άβαταρ
settings-osc-vmc-avatar-none = Δεν έχει φορτωθεί άβαταρ VRM
vrc_config-badge-matches = Συμφωνεί
vrc_config-badge-muted = Σε σίγαση
vrc_config-badge-review = Έλεγχος
vrc_config-empty = Δεν υπάρχουν ρυθμίσεις για έλεγχο.
settings-serial-auto = Αυτόματο
settings-serial-baud = { $baud } baud
settings-serial-connect_tracker = Συνδέστε έναν ιχνηλάτη μέσω USB και επιλέξτε τη σειριακή θύρα του.
settings-serial-connection_failed = Η σειριακή σύνδεση απέτυχε
settings-serial-device_disconnected = Ο επιλεγμένος ιχνηλάτης αποσυνδέθηκε.
settings-serial-device_info = Πληροφορίες συσκευής
settings-serial-factory_reset-confirm = Επαναφορά εργοστασιακών ρυθμίσεων για το { $tracker };
settings-serial-factory_reset-loss = Τα διαπιστευτήρια Wi-Fi και τα δεδομένα βαθμονόμησης του ιχνηλάτη θα διαγραφούν.
settings-serial-unavailable = Αυτός ο κεντρικός υπολογιστής δεν παρέχει σειριακή κονσόλα.
settings-serial-waiting_output = Αναμονή για σειριακή έξοδο.
settings-logs-level-all = Όλα τα επίπεδα
settings-logs-level-trace = Ίχνος
settings-logs-matches_empty = Καμία καταχώριση αρχείου καταγραφής δεν αντιστοιχεί στο επιλεγμένο επίπεδο.
settings-logs-unavailable = Η ροή αρχείων καταγραφής δεν είναι διαθέσιμη σε αυτόν τον κεντρικό υπολογιστή.
settings-config-title = Διαμόρφωση
settings-config-description = Δείτε την τρέχουσα διαμόρφωση ή ανοίξτε τον φάκελο που περιέχει τα αρχεία της.
settings-config-inspect = Προβολή ακατέργαστου JSON
settings-config-refresh = Ανανέωση ακατέργαστου JSON
settings-config-hide = Απόκρυψη JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Εμφάνιση { -app-name }
tray-quit = Έξοδος από { -app-name }
tray-tooltip = Διακομιστής { -app-name }
exit_warning-title = Υπάρχουν ακόμη συνδεδεμένοι ιχνηλάτες
exit_warning-description =
    { $count ->
    [one] 1 ιχνηλάτης είναι συνδεδεμένος αυτή τη στιγμή. Το κλείσιμο του { -app-name } θα διακόψει την ιχνηλάτηση.
    *[other] { $count } ιχνηλάτες είναι συνδεδεμένοι αυτή τη στιγμή. Το κλείσιμο του { -app-name } θα διακόψει την ιχνηλάτηση.
    }
exit_warning-confirm = Έξοδος ούτως ή άλλως
exit_warning-minimize = Ελαχιστοποίηση στην περιοχή ειδοποιήσεων
exit_warning-cancel = Ακύρωση
exit_warning-disable = Να μην εμφανίζεται ξανά προειδοποίηση όταν υπάρχουν συνδεδεμένοι ιχνηλάτες
settings-continuous_calibration-unavailable = Μη διαθέσιμο
settings-continuous_calibration-use_pose = Χρήση στάσης
settings-continuous_calibration-reset_pose = Επαναφορά στάσης
settings-continuous_calibration-hide_poses = Απόκρυψη επιλογών στάσης ανάπαυσης
settings-continuous_calibration-loading = Φόρτωση ρυθμίσεων συνεχούς βαθμονόμησης…
settings-continuous_calibration-settings_unavailable = Οι ρυθμίσεις συνεχούς βαθμονόμησης δεν είναι διαθέσιμες.
settings-continuous_calibration-save_error = Δεν ήταν δυνατή η αποθήκευση των ρυθμίσεων συνεχούς βαθμονόμησης.
settings-continuous_calibration-debug-report = Διαγνωστική αναφορά
settings-continuous_calibration-debug-copied = Αντιγράφηκε
settings-continuous_calibration-debug-copy_requested = Ζητήθηκε αντιγραφή
settings-continuous_calibration-debug-copy_failed = Δεν ήταν δυνατή η αντιγραφή. Επιλέξτε την αναφορά για να την αντιγράψετε χειροκίνητα.
settings-continuous_calibration-debug-no_corrections = Δεν έχουν αναφερθεί διορθώσεις ιχνηλατών.
settings-continuous_calibration-recorder-get_into_position = Πάρτε θέση
settings-continuous_calibration-recorder-cancelled = Η καταγραφή στάσης ακυρώθηκε.
settings-continuous_calibration-recorder-unavailable = Η καταγραφή στάσης δεν είναι διαθέσιμη.
settings-continuous_calibration-recorder-already_running = Βρίσκεται ήδη σε εξέλιξη μια καταγραφή στάσης.
settings-continuous_calibration-recorder-start_error = Δεν ήταν δυνατή η έναρξη της καταγραφής στάσης.
settings-continuous_calibration-recorder-cancel_error = Δεν ήταν δυνατή η ακύρωση της καταγραφής στάσης.
tracking_checklist-checking = Έλεγχος ρύθμισης ιχνηλάτησης…
tracking_checklist-status-checking = Έλεγχος
tracking_checklist-status-clear = Δεν απαιτείται ενέργεια
tracking_checklist-status-required = Απαιτείται
tracking_checklist-status-blocked = Αποκλείστηκε από προηγούμενο βήμα
tracking_checklist-status-warning = Προτείνεται
tracking_checklist-muted_session = Σε σίγαση για αυτήν τη συνεδρία
tracking_checklist-muted_permanent = Σε μόνιμη σίγαση
tracking_checklist-mute_session = Σίγαση για αυτήν τη συνεδρία
tracking_checklist-mute_permanent = Μόνιμη σίγαση
tracking_checklist-muted_steps = Βήματα σε σίγαση ({ $count })
tracking_checklist-muted_empty = Δεν υπάρχουν βήματα σε σίγαση.
tracking_checklist-permanent_unavailable = Οι μόνιμες σιγάσεις δεν είναι διαθέσιμες. Οι σιγάσεις συνεδρίας διαρκούν μέχρι το τέλος της συνεδρίας.
tracking_checklist-error-open_network = Δεν ήταν δυνατό το άνοιγμα των ρυθμίσεων δικτύου.
tracking_checklist-error-run_action = Δεν ήταν δυνατή η εκτέλεση αυτής της ενέργειας.
tracking_checklist-error-save_mute = Δεν ήταν δυνατή η αποθήκευση αυτής της σίγασης στη λίστα ελέγχου.
vr_mode-unavailable_count = Μη διαθέσιμα: { $count }
vr_mode-status_summary = Σύνοψη κατάστασης ιχνηλατών
onboarding-assign_trackers-update_error = Δεν ήταν δυνατή η ενημέρωση των αναθέσεων ιχνηλατών.
onboarding-assign_trackers-stale = Ο ιχνηλάτης ή το ενεργό προφίλ άλλαξε. Επιλέξτε ξανά τον ιχνηλάτη.
onboarding-assign_trackers-replace_title = Αντικατάσταση του ιχνηλάτη που έχει ανατεθεί στη θέση «{ $part }»;
onboarding-assign_trackers-replace_desc = Θα καταργηθεί η ανάθεση του { $tracker }.
onboarding-assign_trackers-replace_confirm = Αντικατάσταση ιχνηλάτη
onboarding-assign_trackers-changed = Ο εκχωρημένος ανιχνευτής άλλαξε. Επιλέξτε ξανά το μέρος του σώματος.
onboarding-assign_trackers-reset_desc = Όλοι οι εκχωρημένοι ανιχνευτές θα γίνουν μη εκχωρημένοι.
onboarding-save_error = Δεν ήταν δυνατή η αποθήκευση της ρύθμισης. Προσπαθήστε ξανά.
onboarding-confirm_error = Δεν ήταν δυνατό το άνοιγμα της επιβεβαίωσης ρύθμισης.
onboarding-wifi-unavailable = Η ρύθμιση Wi-Fi μέσω USB δεν είναι διαθέσιμη σε αυτήν τη συνεδρία.
onboarding-wifi-generic_error = Δεν ήταν δυνατή η ρύθμιση του ανιχνευτή μέσω USB.
onboarding-wifi-password_min = Εισαγάγετε τουλάχιστον 8 bytes ή αφήστε τον κωδικό πρόσβασης κενό για ανοιχτό δίκτυο.
calibration-unit-metric = Μετρικό (cm)
calibration-unit-imperial = Αγγλοσαξονικό (ft, in)
calibration-height-measure_vr = Μέτρηση σε VR
calibration-height-measured = Το ύψος μετρήθηκε και εφαρμόστηκε.
calibration-height-no_progress = Ζητήθηκε βαθμονόμηση ύψους. Δεν έχει αναφερθεί ζωντανή πρόοδος.
calibration-height-manual = Μη αυτόματη εισαγωγή ύψους
calibration-height-feet = Πόδια
calibration-height-inches = Ίντσες
calibration-height-cm = Εκατοστά
calibration-height-apply = Εφαρμογή ύψους
calibration-height-unavailable = Η εφαρμογή εισαγόμενου ύψους δεν είναι διαθέσιμη σε αυτήν τη συνεδρία.
calibration-height-devices_required = Για να μετρήσετε το ύψος σας σε VR, συνδέστε ένα σετ κεφαλής VR και τουλάχιστον ένα χειριστήριο με παρακολούθηση θέσης.
calibration-height-replace_title = Αντικατάσταση προσαρμοσμένων αναλογιών σώματος;
calibration-height-replace_desc = Η κλιμάκωση βάσει ύψους αντικαθιστά τα προσαρμοσμένα μήκη οστών με αναλογίες βάσει ύψους.
calibration-height-replace_confirm = Αντικατάσταση αναλογιών
calibration-height-apply_error = Δεν ήταν δυνατή η εφαρμογή του ύψους σας.
calibration-height-start_error = Δεν ήταν δυνατή η έναρξη της βαθμονόμησης ύψους.
calibration-height-cancel_error = Δεν ήταν δυνατή η ακύρωση της βαθμονόμησης ύψους.
calibration-height-standing = Ύψος σε όρθια στάση
calibration-height-eye = Ύψος ματιών σε όρθια στάση
calibration-height-estimated = Εκτίμηση
calibration-height-manual_source = Χειροκίνητη εισαγωγή
calibration-height-measured_source = Μέτρηση σε VR
calibration-height-unknown = Άγνωστη προέλευση
calibration-height-from_skeleton = Από τον σκελετό
calibration-height-tip = Οι αλλαγές αποθηκεύονται αυτόματα. Τα μήκη των οστών παραμένουν ίδια μέχρι να αλλάξετε ξανά την κλίμακα.
calibration-height-clear = Διαγραφή ύψους σε όρθια στάση
calibration-height-save = Αποθήκευση της τιμής που εμφανίζεται
calibration-height-scale_standing = Κλιμάκωση βάσει ύψους σε όρθια στάση
calibration-height-scale_eye = Κλιμάκωση βάσει ύψους ματιών
calibration-height-scale_warning = Τα μήκη των οστών θα υπολογιστούν από την αρχή με βάση το ύψος σας σε όρθια στάση. Αν μετρήσατε το ύψος των ματιών ή το εισαγάγατε χειροκίνητα, η τιμή του δεν θα αλλάξει.
calibration-height-reset_title = Επαναφορά των μηκών των οστών;
calibration-height-eye_saved = Το ύψος των ματιών μετρήθηκε. Τα μήκη των οστών δεν άλλαξαν.
calibration-height-skeleton = Ύψος σκελετού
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
calibration-height-adopt_skeleton_eye = Χρήση ύψους ματιών σκελετού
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
calibration-autobone-keep_skeleton = Διατήρηση ύψους σκελετού
calibration-autobone-keep_desc = Απενεργοποιήστε αυτή την επιλογή για να εκτιμηθεί το ύψος των ματιών από τις κινήσεις σας. Το ύψος σας σε όρθια στάση δεν αλλάζει.
calibration-autobone-eye_updated = Με την επιλογή «Εφαρμογή» θα αποθηκευτεί το εκτιμώμενο ύψος ματιών: { $heightCm } cm.
calibration-autobone-eye_fallback = Η κίνηση δεν ήταν αρκετή για να εκτιμηθεί το ύψος των ματιών, οπότε η τιμή του δεν άλλαξε.
calibration-proportions-grouped = Ομαδοποιημένα / αναλογίες
calibration-proportions-precise = Ακριβή μήκη
calibration-proportions-adjust_ratios = Προσαρμογή αναλογιών: { $group }
calibration-proportions-ratios_desc = Η αλλαγή μιας αναλογίας ανακατανέμει τα υπόλοιπα μήκη σε αυτήν την ομάδα χωρίς να αλλάζει το συνολικό της μήκος.
calibration-proportions-reset_title = Επαναφορά αναλογιών σώματος;
calibration-proportions-reset_desc = Τα προσαρμοσμένα μήκη οστών σας θα αντικατασταθούν από τις προεπιλογές για το ρυθμισμένο ύψος σας.
calibration-proportions-reset_button = Επαναφορά προεπιλογών…
calibration-proportions-import = Εισαγωγή JSON…
calibration-proportions-export = Εξαγωγή JSON…
calibration-proportions-empty = Δεν έχουν αναφερθεί μετρήσεις σώματος για το ενεργό προφίλ.
calibration-proportions-grouped_hint = Προσαρμόστε το συνολικό μήκος μιας ομάδας ή τον τρόπο κατανομής των επιμέρους τμημάτων της.
calibration-proportions-precise_hint = Εισαγάγετε μεμονωμένες μετρήσεις σε εκατοστά.
calibration-proportions-editing_unavailable = Η επεξεργασία μετρήσεων δεν είναι διαθέσιμη σε αυτήν τη συνεδρία.
calibration-proportions-save_error = Δεν ήταν δυνατή η αποθήκευση αυτής της μέτρησης.
calibration-proportions-reset_error = Δεν ήταν δυνατή η επαναφορά των αναλογιών σώματος.
calibration-proportions-import_error = Δεν ήταν δυνατή η εισαγωγή του body-proportions.json.
calibration-proportions-export_error = Δεν ήταν δυνατή η εξαγωγή του body-proportions.json.
calibration-proportions-export_title = Εξαγωγή αναλογιών σώματος
calibration-proportions-export_format = Μορφή εξαγωγής
calibration-proportions-export_format_current = Τρέχων σκελετός
calibration-proportions-export_format_v21 = v21 (παλαιό)
calibration-proportions-export_saved = Αποθηκεύτηκε στο { $path }.
calibration-proportions-import_applied = Οι αναλογίες σώματος εφαρμόστηκαν.
calibration-proportions-import_converted = Οι αναλογίες σώματος μετατράπηκαν και εφαρμόστηκαν. Οι παλαιές μετατοπίσεις κεφαλής, χειριστηρίων και tracker δεν έχουν αντίστοιχα πεδία· χρησιμοποιείται η γεωμετρία του τρέχοντος σκελετού.
calibration-proportions-export_v21_note = Το v21 ενσωματώνει τα τμήματα μέσης και το ύψος αστραγάλου στα παλαιά μήκη. Δεν διατηρούνται οι ξεχωριστές αναλογίες μέσης και τα σημεία περιστροφής των αστραγάλων.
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
calibration-autobone-unavailable_desc = Το επίπεδο συμβατότητας της Φάσης 1 μπορεί να αναφέρει τη διαθεσιμότητα του AutoBone, αλλά δεν εκτελεί το AutoBone. Η καταγραφή στάσεων και η πλήρης βελτιστοποίηση πολλαπλών εποχών προγραμματίζονται για τη Φάση 2.
calibration-autobone-alternative = Κλιμακώστε τον σκελετό χρησιμοποιώντας το ύψος σας ή προσαρμόστε μεμονωμένες μετρήσεις χειροκίνητα.
calibration-autobone-scaled = Κλιμακωμένες αναλογίες
calibration-autobone-readiness-title = Ετοιμότητα ιχνηλατών
calibration-autobone-intro = Αν τα γόνατα δείχνουν προς λάθος κατεύθυνση, βαθμονομήστε πρώτα τη στερέωση. Το λανθασμένο ύψος επηρεάζει τις εκτιμήσεις.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Όλοι οι απαιτούμενοι ιχνηλάτες μεταδίδουν δεδομένα και είναι έτοιμοι για εγγραφή.
calibration-autobone-readiness-not_ready = Το AutoBone απαιτεί ένα ενεργό σετ κεφαλής VR ή ιχνηλάτη κεφαλής (Πρόγραμμα οδήγησης / OSC), έναν ιχνηλάτη κορμού και ιχνηλάτες για τους μηρούς και τις κνήμες. Οι σκελετοί VMC εξαιρούνται.
calibration-autobone-readiness-head_pos = Θέση κεφαλής
calibration-autobone-readiness-head_rot = Περιστροφή κεφαλής
calibration-autobone-readiness-torso = Ιχνηλάτης κορμού
calibration-autobone-readiness-legs = Μηροί και κνήμες
calibration-autobone-readiness-paused = Συνεχίστε την παρακολούθηση πριν ξεκινήσετε το AutoBone.
calibration-autobone-readiness-busy = Περιμένετε πρώτα να ολοκληρωθεί η βαθμονόμηση ύψους ή τοποθέτησης.
calibration-autobone-preserve_height-label = Διατήρηση τρέχοντος ύψους όρθιας στάσης
calibration-autobone-preserve_height-desc = Διατηρεί το καθορισμένο ύψος σας σταθερό από προεπιλογή. Απενεργοποιήστε το για να επιτρέψετε στο AutoBone να εκτιμήσει και το ύψος όταν η καταγεγραμμένη κίνηση το περιορίζει επαρκώς.
calibration-autobone-guide-title = Βήματα εγγραφής (40 δευτερόλεπτα)
calibration-autobone-guide-step_1 = 1. Σταθείτε όρθιοι και κοιτάξτε ευθεία μπροστά για 4 δευτερόλεπτα.
calibration-autobone-guide-step_2 = 2. Κρατήστε και τα δύο πέλματα σε πλήρη επαφή με το δάπεδο. Κάντε ένα ρηχό κάθισμα, απλώστε το χέρι προς κάθε γόνατο με τη σειρά και κάντε άλλο ένα κάθισμα.
calibration-autobone-guide-step_3 = 3. Επιστρέψτε στην αρχική στάση και μείνετε ακίνητοι μέχρι να τελειώσει η αντίστροφη μέτρηση.
calibration-autobone-start = Έναρξη εγγραφής
calibration-autobone-recording-title = Εγγραφή κίνησης
calibration-autobone-cue-timer = Απομένουν { $seconds } δευτ.
calibration-autobone-recording-knees = Κάντε δύο καθίσματα μέχρι εκεί που νιώθετε άνετα. Ισιώστε το σώμα σας μετά από κάθε κάθισμα.
calibration-autobone-recording-left = Στρίψτε λίγο αριστερά και απλώστε το χέρι προς το αριστερό γόνατο. Σταθείτε ξανά όρθιοι.
calibration-autobone-recording-right = Στρίψτε λίγο δεξιά και απλώστε το χέρι προς το δεξί γόνατο. Σταθείτε ξανά όρθιοι.
calibration-autobone-recording-lower = Αν νιώθετε άνετα, χαμηλώστε τη λεκάνη λίγο ακόμη και ισιώστε.
calibration-autobone-recording-repeat = Κάντε άλλα δύο ρηχά καθίσματα. Κρατήστε τις φτέρνες στο δάπεδο.
calibration-autobone-recording-return = Επιστρέψτε τώρα στην αρχική στάση. Μείνετε ακίνητοι ακόμη κι αν τελειώσετε νωρίτερα.
calibration-autobone-recording-phase-startNeutral = Σταθείτε όρθιοι και κοιτάξτε ευθεία μπροστά.
calibration-autobone-recording-phase-endNeutral = Επιστρέψτε στην ουδέτερη στάση και μείνετε ακίνητοι…
calibration-autobone-recording-timer = { $elapsed } / { $total } δευτ.
calibration-autobone-recording-frames = { $frames } συγχρονισμένα καρέ
calibration-autobone-recording-coverage = ΔY κεφαλής { $hmdCm } cm · Κάμψη γονάτων { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Πρόωρη ολοκλήρωση
calibration-autobone-processing-title = Βελτιστοποίηση αναλογιών σώματος
calibration-autobone-processing-step = Επανάληψη { $step } / { $total } · RMS αστραγάλου { $rmsCm } cm
calibration-autobone-review-title = Έλεγχος εκτιμήσεων AutoBone
calibration-autobone-review-weak = Ορισμένα μήκη βασίζονται σε τυπικές αναλογίες ή έφτασαν σε όριο. Αν φαίνονται λάθος, ελέγξτε το ύψος και τη στερέωση και επαναλάβετε την καταγραφή.
calibration-autobone-review-subtitle = Η μικρότερη ολίσθηση των ποδιών δείχνει καλύτερη προσαρμογή σε αυτή την καταγραφή. Ελέγξτε τα μήκη πριν την εφαρμογή. Το προφίλ δεν έχει αλλάξει.
calibration-autobone-review-contact = Οι εκτιμώμενες θέσεις των αστραγάλων άλλαξαν κατά την καταγραφή. Αν τα πέλματά σας έμειναν στη θέση τους, ελέγξτε και εφαρμόστε τα νέα μήκη. Αν κάνατε βήμα, επαναλάβετε την καταγραφή.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Ολίσθηση ποδιού καθαρού FK (αυτή η εγγραφή)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Εκτιμώμενη μετατόπιση αστραγάλου (μοντέλο σταθερού ύψους αστραγάλου)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Κάλυψη εγγραφής
calibration-autobone-metric-samples-value = { $usable } / { $total } καρέ · { $bands } ζώνες σπονδυλικής στήλης
calibration-autobone-height-updated = Εκτιμώμενο ύψος όρθιας στάσης: { $heightCm } cm (θα αποθηκευτεί με την Εφαρμογή).
calibration-autobone-height-fallback = Το ύψος όρθιας στάσης διατηρήθηκε αμετάβλητο, επειδή αυτή η εγγραφή δεν περιόρισε επαρκώς το ύψος των ματιών.
calibration-autobone-support-dataDriven = Βάσει δεδομένων
calibration-autobone-support-bandCoupled = Συζευγμένο ανά ζώνη
calibration-autobone-support-priorGuided = Με εκ των προτέρων καθοδήγηση
calibration-autobone-support-clamped = Περιορισμένο στα όρια
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Εφαρμογή αναλογιών
calibration-autobone-redo = Επανάληψη εγγραφής
calibration-autobone-discard = Απόρριψη
calibration-autobone-applied = Οι αναλογίες AutoBone εφαρμόστηκαν στο προφίλ σας.
calibration-autobone-retry = Δοκιμάστε ξανά
calibration-autobone-dismiss = Κλείσιμο
calibration-autobone-action_error = Δεν ήταν δυνατή η ολοκλήρωση αυτής της ενέργειας του AutoBone.
calibration-autobone-failure-title = Το AutoBone δεν μπόρεσε να ολοκληρωθεί
calibration-autobone-failure-WorkerUnavailable = Η διεργασία παρασκηνίου του AutoBone δεν είναι διαθέσιμη.
calibration-autobone-failure-MissingTrackers = Απαιτούμενοι ιχνηλάτες κεφαλής, κορμού ή ποδιών σταμάτησαν να μεταδίδουν δεδομένα κατά την εγγραφή.
calibration-autobone-failure-InterruptedByReset = Η εγγραφή διακόπηκε λόγω επαναφοράς σκελετού.
calibration-autobone-failure-InterruptedByPause = Η εγγραφή διακόπηκε επειδή η παρακολούθηση τέθηκε σε παύση.
calibration-autobone-failure-InterruptedByConfigChange = Το AutoBone διακόπηκε επειδή άλλαξαν οι ρυθμίσεις προφίλ ή οι αντιστοιχίσεις ιχνηλατών.
calibration-autobone-failure-SourceChanged = Μία ή περισσότερες πηγές ιχνηλατών άλλαξαν ή επανασυνδέθηκαν κατά την εγγραφή.
calibration-autobone-failure-HmdTrackingUnstable = Η παρακολούθηση του σετ κεφαλής παρουσίασε απότομο άλμα· ελέγξτε τη σταθερότητα της παρακολούθησης και δοκιμάστε ξανά.
calibration-autobone-failure-InsufficientData = Δεν καταγράφηκαν αρκετά συγχρονισμένα καρέ.
calibration-autobone-failure-InsufficientMovement = Δεν ανιχνεύθηκε επαρκές βάθος καθίσματος, κάμψη γονάτων ή κίνηση κορμού.
calibration-autobone-failure-HighResidual = Η προσαρμογή των εκτιμώμενων αναλογιών στην καταγεγραμμένη κίνηση δεν βελτιώθηκε αρκετά. Ελέγξτε το ύψος που δηλώσατε και τη στερέωση των ιμάντων.
calibration-autobone-failure-FkRegression = Με τα νέα μήκη αυξήθηκε η προβλεπόμενη ολίσθηση των πελμάτων. Ελέγξτε το ύψος που δηλώσατε και τη στερέωση των ιμάντων.
calibration-autobone-failure-InfeasibleBounds = Η καταγεγραμμένη γεωμετρία ήρθε σε σύγκρουση με τα φυσικά όρια των οστών.
calibration-autobone-failure-NumericalFailure = Η βελτιστοποίηση συνάντησε ασταθείς αριθμητικές τιμές.
calibration-autobone-failure-Cancelled = Η βαθμονόμηση AutoBone ακυρώθηκε.
calibration-autobone-failure-WorkerFailed = Η διεργασία παρασκηνίου του AutoBone απέτυχε απροσδόκητα.
calibration-mounting-blocker-full_reset = Σταθείτε όρθιοι, κοιτάξτε ευθεία μπροστά και εκτελέστε πλήρη επαναφορά πριν ξεκινήσετε τη βαθμονόμηση τοποθέτησης.
calibration-mounting-blocker-no_trackers = Συνδέστε και εκχωρήστε τουλάχιστον έναν ενεργό ανιχνευτή πριν από τη βαθμονόμηση τοποθέτησης.
calibration-mounting-blocker-positional_head = Η βαθμονόμηση τοποθέτησης με βήμα απαιτεί κάσκα VR ή ανιχνευτή κεφαλής με παρακολούθηση θέσης.
calibration-mounting-auto_hint = Ξεκινήστε την αντίστροφη μέτρηση και διατηρήστε τη στάση μέχρι να ολοκληρωθεί.
calibration-mounting-fingers = Κρατήστε τους καρπούς ίσιους και τεντώστε τα δάχτυλα στην ίδια ευθεία με τους πήχεις.
calibration-mounting-toes = Κρατήστε τα δάχτυλα των ποδιών τεντωμένα στο πάτωμα. Μην τα λυγίζετε.
glove_calibration-title = Βαθμονόμηση γαντιών
glove_calibration-prepare = Κάντε πρώτα πλήρη επαναφορά και βαθμονομήστε την τοποθέτηση των ανιχνευτών των δαχτύλων. Και τα δύο βήματα αφορούν όλα τα χέρια που παρακολουθούνται.
glove_calibration-trackers = Συνδέστε έναν ανιχνευτή καρπού και τουλάχιστον έναν ανιχνευτή δαχτύλου στο ίδιο χέρι. Ελέγξτε τις εκχωρήσεις τους και την κατάσταση παρακολούθησης.
glove_calibration-open-hint = 1 από 2. Ανοίξτε τα χέρια και τεντώστε τα δάχτυλα. Μείνετε ακίνητοι μέχρι να τελειώσει η αντίστροφη μέτρηση.
glove_calibration-open = Καταγραφή ανοιχτών χεριών
glove_calibration-fist-hint = 2 από 2. Σφίξτε τις γροθιές σας μέχρι να τελειώσει η αντίστροφη μέτρηση. Τότε θα αποθηκευτεί η βαθμονόμηση.
glove_calibration-fist = Καταγραφή γροθιών και αποθήκευση
glove_calibration-clear-hint = Να διαγραφεί η βαθμονόμηση γαντιών που αποθηκεύτηκε σε αυτό το προφίλ και για τα δύο χέρια; Θα χρειαστεί να καταγράψετε ξανά και τις δύο στάσεις.
glove_calibration-clear = Διαγραφή βαθμονόμησης
glove_calibration-cleared = Η βαθμονόμηση γαντιών διαγράφηκε.
glove_calibration-saved = Η βαθμονόμηση γαντιών εφαρμόστηκε. Οι προσωρινοί ανιχνευτές τη διατηρούν μόνο για αυτή τη συνεδρία.
glove_calibration-recapture = Καταγράψτε ξανά τα ανοιχτά χέρια σας. Χρησιμοποιήστε τους ίδιους ανιχνευτές και για τις δύο στάσεις.
glove_calibration-bend = Δεν λυγίσατε αρκετά τα δάχτυλα. Σφίξτε περισσότερο τις γροθιές σας και δοκιμάστε ξανά.
calibration-mounting-front = Από μπροστά
calibration-mounting-side = Από το πλάι
calibration-mounting-feet_detail = Κοντινό στα πέλματα
calibration-mounting-alignment = Κοιτάξτε ευθεία μπροστά. Ανοίξτε τα πέλματα στο πλάτος των γοφών. Κρατήστε τα γόνατα στην ίδια απόσταση μεταξύ τους, στραμμένα προς την κατεύθυνση των δαχτύλων των ποδιών.
calibration-mounting-live = Η στάση σας
calibration-mounting-step_hint = Σταθείτε ακίνητοι κοιτάζοντας μπροστά πριν ξεκινήσετε. Κάντε ένα βήμα ευθεία μπροστά, σταματήστε και μείνετε ακίνητοι όσο υπολογίζονται οι προσανατολισμοί των ανιχνευτών σας.
calibration-mounting-step_start = Έναρξη τοποθέτησης με βήμα
calibration-mounting-step_canceled = Η τοποθέτηση με βήμα ακυρώθηκε.
calibration-mounting-step_no_progress = Ζητήθηκε τοποθέτηση με βήμα. Δεν έχει αναφερθεί ζωντανή πρόοδος.
calibration-mounting-manual-no_orientation = Δεν αναφέρθηκε προσανατολισμός
calibration-mounting-manual-hint = Χρησιμοποιήστε τα πλήκτρα βελών όταν μια κατεύθυνση είναι εστιασμένη ή εισαγάγετε προσαρμοσμένη γωνία.
calibration-mounting-manual-gamepad_hint = Χρησιμοποιήστε τα πλήκτρα βελών ή το D-pad για να επιλέξετε κατεύθυνση. Επιβεβαιώστε για εφαρμογή.
calibration-mounting-manual-custom_yaw = Προσαρμοσμένη εκτροπή (μοίρες)
calibration-mounting-manual-apply = Εφαρμογή προσανατολισμού
calibration-mounting-manual-keep = Διατήρηση προσανατολισμού στη βαθμονόμηση με στάση ή βήμα
calibration-mounting-manual-fixed = Σταθερός προσανατολισμός
calibration-mounting-manual-unfixed = Μη σταθερός
calibration-mounting-manual-fixed_hint = Η βαθμονόμηση με στάση και βήμα παραλείπει αυτόν τον ιχνηλάτη.
calibration-mounting-manual-unfixed_hint = Η βαθμονόμηση με στάση ή βήμα μπορεί να ενημερώσει αυτόν τον προσανατολισμό.
calibration-mounting-manual-assign_first = Αντιστοιχίστε πρώτα τον ιχνηλάτη σε μέρος του σώματος για να επεξεργαστείτε την τοποθέτηση.
calibration-mounting-manual-lock_current = Σταθεροποίηση τρέχοντος προσανατολισμού
calibration-mounting-manual-unlock = Αποδέσμευση σταθερού προσανατολισμού
calibration-mounting-manual-unavailable = Οι αλλαγές προσανατολισμού τοποθέτησης δεν είναι διαθέσιμες σε αυτήν τη συνεδρία.
calibration-mounting-manual-save_error = Δεν ήταν δυνατή η αποθήκευση του προσανατολισμού τοποθέτησης.
calibration-mounting-select_error = Δεν ήταν δυνατή η επιλογή της μεθόδου τοποθέτησης.
tracker-detail-unavailable = Ο ανιχνευτής δεν είναι πλέον διαθέσιμος
tracker-detail-hardware_radio = Υλικό και ασύρματη σύνδεση
tracker-detail-voltage = Τάση μπαταρίας
tracker-detail-charging = Φόρτιση
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Ενεργοποιήστε πρώτα τη χρήση μαγνητομέτρου στις ρυθμίσεις ανιχνευτή.
tracker-detail-save_offset = Αποθήκευση μετατόπισης
tracker-detail-forget_unavailable = Η κατάργηση αποθήκευσης συσκευών Wi-Fi δεν είναι διαθέσιμη.
tracker-detail-extra_unavailable = Τα πρόσθετα στοιχεία ελέγχου του ανιχνευτή δεν είναι διαθέσιμα.
tracker-detail-info_error = Δεν ήταν δυνατή η φόρτωση των πληροφοριών του ανιχνευτή.
tracker-detail-telemetry_error = Δεν ήταν δυνατή η φόρτωση της τηλεμετρίας του ανιχνευτή.
dongle-detail-unavailable = Το dongle δεν είναι πλέον διαθέσιμο
dongle-detail-save_name = Αποθήκευση ονόματος
dongle-detail-rename_unavailable = Η μετονομασία αυτού του dongle δεν είναι διαθέσιμη.
dongle-detail-info_error = Δεν ήταν δυνατή η φόρτωση των πληροφοριών του dongle.
dongle-detail-paired_unavailable = Οι λεπτομέρειες των συζευγμένων ανιχνευτών δεν είναι διαθέσιμες.
dongle-detail-telemetry_error = Δεν ήταν δυνατή η φόρτωση της τηλεμετρίας του δέκτη.
dongle-detail-tracker_details = Λεπτομέρειες ανιχνευτή
firmware-update-title = Ενημέρωση υλικολογισμικού
firmware-update-description = Ενημερώστε συμβατούς ανιχνευτές μέσω Wi-Fi ή USB. Διατηρήστε τους ενεργοποιημένους και συνδεδεμένους μέχρι να ολοκληρωθεί η ενημέρωση.
firmware-update-unavailable = Οι ενημερώσεις υλικολογισμικού δεν είναι διαθέσιμες σε αυτόν τον κεντρικό υπολογιστή.
firmware-update-available = Διαθέσιμες ενημερώσεις
firmware-update-checking = Έλεγχος συνδεδεμένων ανιχνευτών για συμβατές εκδόσεις…
firmware-update-none = Δεν υπάρχουν διαθέσιμες συμβατές ενημερώσεις για τους συνδεδεμένους ανιχνευτές.
firmware-update-local_file = Επιλογή τοπικού υλικολογισμικού (.bin)…
firmware-update-local_selected = Επιλεγμένο αρχείο εικόνας: { $name }
firmware-update-unknown_version = Άγνωστη έκδοση
firmware-update-version_change = { $current } σε { $available }
firmware-update-queue_selected = Προσθήκη επιλεγμένων ενημερώσεων στην ουρά
firmware-update-queue_title = Ουρά ενημερώσεων
firmware-update-retry = Επανάληψη
firmware-transport-ota = ESP OTA (θύρα TCP { $port })
firmware-transport-serial = Σειριακή ({ $port })
firmware-stage-queued = Στην ουρά
firmware-stage-downloading = Λήψη υλικολογισμικού
firmware-stage-connecting = Σύνδεση
firmware-stage-authenticating = Έλεγχος ταυτότητας
firmware-stage-waiting-for-bootloader = Αναμονή για bootloader
firmware-stage-uploading = Μεταφόρτωση
firmware-stage-verifying = Επαλήθευση υλικολογισμικού
firmware-stage-rebooting = Επανεκκίνηση ανιχνευτή
firmware-stage-provisioning = Ρύθμιση Wi-Fi
firmware-stage-complete = Ολοκληρώθηκε
firmware-stage-failed = Απέτυχε
firmware-tool-intro = Δημιουργήστε ή επιλέξτε υλικολογισμικό για την πλακέτα και το IMU του ανιχνευτή σας και έπειτα εγγράψτε το μέσω υποστηριζόμενης σύνδεσης.
firmware-tool-unavailable = Η δημιουργία και η εγγραφή υλικολογισμικού δεν είναι διαθέσιμες σε αυτόν τον κεντρικό υπολογιστή.
firmware-tool-step-configure = Διαμόρφωση
firmware-tool-step-build = Δημιουργία
firmware-tool-step-target = Επιλογή συσκευής
firmware-tool-step-flash = Εγγραφή
firmware-tool-current = (τρέχον)
firmware-tool-board_imu = Πλακέτα και IMU
firmware-tool-loading_sources = Φόρτωση πηγών υλικολογισμικού…
firmware-tool-reload_sources = Επαναφόρτωση πηγών υλικολογισμικού
firmware-tool-no_sources = Δεν υπάρχουν διαθέσιμες πηγές υλικολογισμικού.
firmware-tool-choose_source = Επιλέξτε πηγή υλικολογισμικού
firmware-tool-choose_board = Επιλέξτε την πλακέτα σας
firmware-tool-choose_imu = Επιλέξτε IMU
firmware-tool-build_button = Δημιουργία υλικολογισμικού
firmware-tool-select_local_bin = Επιλογή τοπικού αρχείου .bin…
firmware-tool-back_configure = Επιστροφή στη διαμόρφωση
firmware-tool-retry_build = Επανάληψη δημιουργίας
firmware-tool-choose_device = Επιλογή συσκευής
firmware-tool-built_image = Εικόνα που δημιουργήθηκε: { $label }
firmware-tool-no_targets = Δεν βρέθηκε συμβατός προορισμός. Συνδέστε την πλακέτα σας μέσω USB ή ενεργοποιήστε έναν κατάλληλο ανιχνευτή OTA.
firmware-tool-boot_button_hint = Θέστε την πλακέτα σε λειτουργία bootloader χρησιμοποιώντας το κουμπί boot πριν από την εγγραφή.
firmware-tool-unknown_board_hint = Ο τύπος πλακέτας δεν μπορεί να ανιχνευτεί μέσω αυτής της θύρας. Βεβαιωθείτε ότι η συνδεδεμένη πλακέτα ταιριάζει με την εικόνα.
firmware-tool-wifi_after_flash = Ρύθμιση Wi-Fi μετά την εγγραφή
firmware-tool-wifi_usb_hint = Τα διαπιστευτήρια αποστέλλονται στον ανιχνευτή μέσω USB και όχι στην υπηρεσία δημιουργίας.
firmware-tool-keep_powered = Διατηρήστε τη συσκευή ενεργοποιημένη και συνδεδεμένη κατά τη διάρκεια της εγγραφής.
firmware-tool-change_config = Αλλαγή διαμόρφωσης
firmware-tool-flash_wifi = Εγγραφή μέσω Wi-Fi
firmware-tool-flash_usb = Εγγραφή μέσω USB
firmware-tool-retry_flash = Επανάληψη εγγραφής
firmware-tool-build_another = Δημιουργία άλλης εικόνας

# Diagnostic charts

charts-history_window = Παράθυρο ιστορικού
charts-now = Τώρα
charts-no_samples = Κανένα δείγμα σε αυτό το παράθυρο
charts-latest_samples = Τελευταία δείγματα
charts-seconds_ago = Πριν από { $seconds } δευτ.
charts-telemetry_unavailable = Η ζωντανή τηλεμετρία δεν είναι διαθέσιμη
charts-telemetry_waiting = Αναμονή για τηλεμετρία ανιχνευτή
charts-receiver_unavailable = Η τηλεμετρία δέκτη δεν είναι διαθέσιμη
charts-receiver_waiting = Αναμονή για τηλεμετρία δέκτη
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Γυροσκόπιο / μαγνητόμετρο
charts-radio_rssi_loss = RSSI ασύρματου / απώλεια
charts-min_max = Ελάχ./Μέγ.
charts-series_loss = Απώλεια
charts-column_gap = Κενό
charts-packet_gaps = Κενά και απώλειες πακέτων
charts-no_receiver_history = Κανένα ιστορικό δέκτη
charts-no_gaps = Δεν παρατηρήθηκαν κενά σε αυτό το παράθυρο
charts-gaps_summary =
    { $count ->
    [one] 1 κενό σε αυτό το παράθυρο · Μικρές μπάρες: καθυστέρηση · Μεγάλες μπάρες: απώλεια
    *[other] { $count } κενά σε αυτό το παράθυρο · Μικρές μπάρες: καθυστέρηση · Μεγάλες μπάρες: απώλεια
    }
charts-packets_dropped = Απώλεια { $count }
charts-no_confirmed_loss = καμία επιβεβαιωμένη απώλεια πακέτων
charts-gap_timeline_label = Χρονολόγιο κενών πακέτων. Χρησιμοποιήστε τα πλήκτρα βελών για να επιθεωρήσετε τα συμβάντα.
charts-observed_outage = παρατηρημένη διακοπή
tracker-detail-assign_error = Δεν ήταν δυνατή η αλλαγή της ανάθεσης του ανιχνευτή.
tracker-detail-mag_error = Δεν ήταν δυνατή η αλλαγή χρήσης του μαγνητομέτρου.
tracker-detail-offset_error = Δεν ήταν δυνατή η αποθήκευση της μετατόπισης οστού.
tracker-detail-forget_error = Δεν ήταν δυνατή η κατάργηση αποθήκευσης του ανιχνευτή Wi-Fi.
tracker-detail-mag_unsupported = Αυτός ο ανιχνευτής δεν διαθέτει μαγνητόμετρο.
dongle-detail-rename_error = Δεν ήταν δυνατή η μετονομασία του dongle.
calibration-mounting-calibrate_error = Δεν ήταν δυνατή η βαθμονόμηση τοποθέτησης.
calibration-mounting-full_reset_error = Δεν ήταν δυνατή η εκτέλεση πλήρους επαναφοράς.
calibration-mounting-countdown = Αντίστροφη μέτρηση τοποθέτησης
calibration-mounting-stand_upright_hint = Σταθείτε όρθιοι και κοιτάξτε ευθεία μπροστά πριν πατήσετε.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Επαναφορά προεπιλογής
preview-enable_render = Ενεργοποίηση απόδοσης
preview-hidden_click_to_enable = Κάντε κλικ για εκ νέου ενεργοποίηση της τρισδιάστατης προεπισκόπησης
tracker-rotation-raw = Ακατέργαστη περιστροφή
tracker-rotation-output = Περιστροφή εξόδου
tracker-settings-model_preview-hide = Απόκρυψη
tracker-settings-model_preview-show = Εμφάνιση τρισδιάστατης προεπισκόπησης
widget-skeleton_visualizer-pause = Παύση
widget-skeleton_visualizer-resume = Συνέχιση
onboarding-assign_trackers-undo = Αναίρεση
onboarding-assign_trackers-reset_confirm_count =
    { $count ->
    [one] Ο { $count } αντιστοιχισμένος ιχνηλάτης θα αποδεσμευτεί. Μπορείτε να το αναιρέσετε αμέσως μετά.
    *[other] Όλοι οι { $count } αντιστοιχισμένοι ιχνηλάτες θα αποδεσμευτούν. Μπορείτε να το αναιρέσετε αμέσως μετά.
    }
onboarding-assign_trackers-reset_undone = Επαναφέρθηκαν οι προηγούμενες αντιστοιχίσεις.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Εισαγωγή από το SlimeVR
official-import-description = Εισαγωγή αναλογιών σώματος, αντιστοιχίσεων και προσανατολισμών ανιχνευτών, ρύθμισης συνεχούς βαθμονόμησης και εξόδων OSC/VMC. Για το SlimeVR v21 (αυτόνομο ή Steam) επιλέξτε το vrconfig.yml. Για την αυτόνομη έκδοση v22 χρησιμοποιήστε τον φάκελο ρυθμίσεων που περιέχει το global.json.
official-import-rescan = Επανάληψη σάρωσης
official-import-choose_file = Επιλογή αρχείου…
official-import-file_too_large = Το επιλεγμένο αρχείο ρυθμίσεων είναι πολύ μεγάλο για ανάγνωση.…
official-import-mode-new_profile = Εισαγωγή σε νέο προφίλ
official-import-mode-new_profile_desc = Δημιουργία και εναλλαγή σε ξεχωριστό εισαγόμενο προφίλ αντί να αντικατασταθεί το ενεργό σας προφίλ.
official-import-profile_name = Όνομα νέου προφίλ
official-import-profile_name_placeholder = εισαγόμενο
official-import-detected_heading = Εγκαταστάσεις SlimeVR που εντοπίστηκαν
official-import-detected_scanning = Σάρωση τυπικών φακέλων ρυθμίσεων του SlimeVR…
official-import-detected_empty = Δεν εντοπίστηκαν φάκελοι ρυθμίσεων του SlimeVR στις τυπικές τοποθεσίες. Επιλέξτε ένα αρχείο vrconfig.yml ή JSON του v22, ή εισαγάγετε μια διαδρομή φακέλου παρακάτω.
official-import-badge-classic = vrconfig.yml (μορφή { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Εισαγωγή
official-import-path_placeholder = Διαδρομή προς το vrconfig.yml ή τον φάκελο ρυθμίσεων του SlimeVR v22…
official-import-import_path = Διαδρομή εισαγωγής
official-import-summary-height =
    { $bones ->
    [one] Ύψος { $heightCm } cm ({ $bones } προσαρμοσμένο οστό)
    *[other] Ύψος { $heightCm } cm ({ $bones } προσαρμοσμένα οστά)
    }
official-import-summary-bones_only =
    { $bones ->
    [one] { $bones } προσαρμοσμένο οστό
    *[other] { $bones } προσαρμοσμένα οστά
    }
official-import-summary-trackers = { $assigned }/{ $total } αντιστοιχισμένοι ιχνηλάτες
official-import-result-title = Έγινε εισαγωγή στις ρυθμίσεις «{ $settingsProfile }» και στον χρήστη «{ $userProfile }»
official-import-serial-autoscroll = Αυτόματη κύλιση
official-import-serial-copy = Αντιγραφή
official-import-serial-copied = Αντιγράφηκε
official-import-serial-set_wifi = Ρύθμιση Wi-Fi…
official-import-serial-wifi_title = Ρύθμιση Wi-Fi ιχνηλάτη
official-import-serial-wifi_desc = Αποστολή διαπιστευτηρίων δικτύου Wi-Fi μέσω σειριακής θύρας USB στον συνδεδεμένο ιχνηλάτη ESP.
official-import-serial-wifi_ssid = SSID δικτύου
official-import-serial-wifi_password = Κωδικός πρόσβασης

# First-close tray choice & desktop preferences
tray_first_close-title = Κλείσιμο του { -app-name };
tray_first_close-description = Επιλέξτε τι θα συμβαίνει όταν κλείνετε το παράθυρο του { -app-name }. Μπορείτε να το αλλάξετε αργότερα από Ρυθμίσεις → Συμπεριφορά → Συμπεριφορά κλεισίματος.
tray_first_close-minimize = Ελαχιστοποίηση στην περιοχή ειδοποιήσεων
tray_first_close-quit = Έξοδος από το { -app-name }
tray_first_close-remember = Απομνημόνευση της επιλογής μου
settings-interface-behavior-close_behavior = Συμπεριφορά κλεισίματος
settings-interface-behavior-close_behavior-description = Επιλέξτε τι θα συμβαίνει όταν κάνετε κλικ στο κουμπί κλεισίματος του κύριου παραθύρου.
settings-interface-behavior-close_behavior-ask = Ερώτηση κάθε φορά
settings-interface-behavior-close_behavior-minimize = Ελαχιστοποίηση στην περιοχή ειδοποιήσεων
settings-interface-behavior-close_behavior-quit = Άμεση έξοδος
settings-sidebar-about = Σχετικά
settings-sidebar-about_updates = Σχετικά και ενημερώσεις
settings-about-description = Λεπτομέρειες έργου, ενημερώσεις εφαρμογής, στοιχεία έκδοσης, αποποίηση ευθύνης και άδειες χρήσης.
settings-about-project = Έργο
settings-about-source = Πηγαίος κώδικας του { -app-name }
settings-about-releases = Εκδόσεις εφαρμογής
settings-about-firmware = Υλικολογισμικό SlimeNRF
settings-about-tracker_source = Πηγαίος κώδικας ιχνηλάτη
settings-about-receiver_source = Πηγαίος κώδικας δέκτη
settings-about-firmware_releases = Εκδόσεις υλικολογισμικού
settings-about-link_failed = Δεν είναι δυνατό το άνοιγμα του συνδέσμου. Αντιγράψτε τη διεύθυνση.
settings-about-build_time = Χρόνος δημιουργίας
settings-about-git_sha = Commit έκδοσης (SHA)
settings-about-disclaimer-title = Αποποίηση ευθύνης
settings-about-disclaimer-body = Το { -app-name } είναι μια τροποποιημένη επανεγγραφή του SlimeVR Server, που κυκλοφορεί με διαφορετικό όνομα. Πρόκειται για έκδοση τρίτου μέρους που δεν συνδέεται με το SlimeVR, ούτε εγκρίνεται ή υποστηρίζεται από αυτό. Το SlimeVR δεν ευθύνεται για προβλήματα αυτής της έκδοσης· αναφέρετέ τα σε αυτό το έργο. Όλες οι σχετικές ονομασίες και τα εμπορικά σήματα ανήκουν στους αντίστοιχους κατόχους τους.
settings-interface-behavior-gamepad_navigation = Πλοήγηση με χειριστήριο
settings-interface-behavior-gamepad_navigation-description = Να επιτρέπεται στα συνδεδεμένα χειριστήρια η πλοήγηση στη διεπαφή του { -app-name }.
settings-sidebar-maintenance = Συντήρηση πρόσθετων
settings-maintenance-description = Διαχειριστείτε τα προγράμματα οδήγησης του SteamVR, τις συντομεύσεις των χειριστηρίων και τα εργαλεία συντήρησης.
settings-maintenance-driver-title = Πρόγραμμα οδήγησης SteamVR OpenVR
settings-maintenance-driver-update_failed_title = Απέτυχε η καταχώριση του προγράμματος οδήγησης SteamVR OpenVR
settings-maintenance-driver-update_running = Κλείστε το SteamVR και επιλέξτε «{ firmware_tool-retry }» για να εγκαταστήσετε την κατάλληλη έκδοση του προγράμματος οδήγησης του { -app-name }.
settings-maintenance-driver-update_missing = Δεν βρέθηκε η διαμόρφωση του SteamVR. Εκκινήστε το SteamVR μία φορά, κλείστε το και επιλέξτε «{ firmware_tool-retry }» ώστε το { -app-name } να καταχωρίσει το πρόγραμμα οδήγησης.
settings-maintenance-driver-update_failed = Το { -app-name } δεν μπόρεσε να ενημερώσει το πρόγραμμα οδήγησης του SteamVR.
settings-maintenance-driver-update_ignore = Αγνόηση
settings-maintenance-driver-update_ignore_hint = Αν δεν χρειάζεστε το SteamVR αυτήν τη στιγμή (για παράδειγμα, αν χρησιμοποιείτε OSC με αυτόνομο headset), επιλέξτε «{ settings-maintenance-driver-update_ignore }» για να παραλείψετε την καταχώριση του προγράμματος οδήγησης. Μπορείτε να το καταχωρίσετε χειροκίνητα αργότερα από { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Διαχειριστείτε το ενσωματωμένο πρόγραμμα οδήγησης { -bundled-driver-name } και εναλλάξτε μεταξύ του { -bundled-driver-name } και του προγράμματος οδήγησης SlimeVR χωρίς δικαιώματα διαχειριστή.
settings-maintenance-steamvr-runtime = Περιβάλλον εκτέλεσης SteamVR
settings-maintenance-driver-rust = Ενσωματωμένο πρόγραμμα οδήγησης ({ -bundled-driver-name })
settings-maintenance-driver-official = Πρόγραμμα οδήγησης SlimeVR
settings-maintenance-driver-conflict = Τόσο το πρόγραμμα οδήγησης { -bundled-driver-name } όσο και το πρόγραμμα οδήγησης SlimeVR είναι ενεργοποιημένα. Επιλέξτε μόνο ένα για να αποφύγετε διπλούς εικονικούς ιχνηλάτες.
settings-maintenance-driver-actions = Ενέργειες προγράμματος οδήγησης
settings-maintenance-driver-actions-description = Οι αλλαγές τίθενται σε ισχύ μετά την επανεκκίνηση του SteamVR εάν εκτελείται αυτήν τη στιγμή.
settings-maintenance-driver-register = Καταχώριση & Ενεργοποίηση
settings-maintenance-driver-unregister = Κατάργηση καταχώρισης
settings-maintenance-driver-registered = Καταχωρισμένο
settings-maintenance-driver-version_bundled = Ενσωματωμένο v{ $version }
settings-maintenance-driver-version_mismatch = Καταχωρισμένο v{ $registered } · Ενσωματωμένο v{ $bundled }
settings-maintenance-driver-register_only = Καταχώριση
settings-maintenance-driver-flatpak = Το πρόγραμμα οδήγησης καταχωρίζεται κατά την εκκίνηση τόσο για την εγγενή εγκατάσταση του Steam όσο και για το Steam μέσω Flatpak. Καταργήστε την καταχώριση για να διακόψετε την αυτόματη καταχώριση. Καταχωρίστε το ξανά για να την ενεργοποιήσετε πάλι.
settings-maintenance-driver-possible_conflict = Τόσο το πρόγραμμα οδήγησης { -bundled-driver-name } όσο και το πρόγραμμα οδήγησης SlimeVR είναι καταχωρισμένα. Ενεργοποιήστε μόνο ένα από τα δύο στο SteamVR για να αποφύγετε διπλούς ιχνηλάτες.
settings-maintenance-driver-switch_rust = Χρήση του { -bundled-driver-name }
settings-maintenance-driver-switch_official = Εναλλαγή στο πρόγραμμα οδήγησης SlimeVR
settings-maintenance-state-running = Εκτελείται
settings-maintenance-state-not_running = Δεν εκτελείται
settings-maintenance-state-enabled = Ενεργοποιημένο
settings-maintenance-state-disabled = Απενεργοποιημένο
settings-maintenance-state-blocked = Αποκλεισμένο
settings-maintenance-state-not_installed = Δεν έχει εγκατασταθεί
settings-maintenance-bindings-title = Συντομεύσεις χειριστηρίων SteamVR
settings-maintenance-bindings-status = Υπηρεσία συντομεύσεων
settings-maintenance-bindings-autostart = Αυτόματη ενεργοποίηση κατά την εκκίνηση του SteamVR
settings-maintenance-bindings-autostart-description = Στις αντιστοιχίσεις χειριστηρίων του SteamVR, επιλέξτε { -app-name } για να ορίσετε κουμπιά για επαναφορά, βαθμονόμηση τοποθέτησης και παύση παρακολούθησης.
settings-maintenance-bindings-actions = Διαγνωστικά για προχωρημένους
settings-maintenance-bindings-start = Εκκίνηση
settings-maintenance-bindings-stop = Διακοπή
settings-maintenance-bindings-restart = Επανεκκίνηση
settings-maintenance-bindings-disable = Απενεργοποίηση
settings-maintenance-bindings-state-running = Εκτελείται
settings-maintenance-bindings-state-waiting_for_steamvr = Αναμονή για SteamVR
settings-maintenance-bindings-state-stopped = Σταματημένο
settings-maintenance-bindings-state-disabled = Απενεργοποιημένο
settings-maintenance-bindings-state-failed = Απέτυχε
settings-maintenance-bindings-retry-paused = Οι αυτόματες προσπάθειες σταμάτησαν. Επανεκκινήστε την υπηρεσία συντομεύσεων ή το SteamVR για να δοκιμάσετε ξανά.
settings-maintenance-bindings-unresponsive = Το OpenVR δεν αποκρίνεται. Αν το πρόβλημα επιμένει, επανεκκινήστε το { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = Το SteamVR δεν εκτελείται. Οι συντομεύσεις θα ενεργοποιηθούν αυτόματα κατά την εκκίνηση του SteamVR.
settings-maintenance-bindings-feedback-steamvr_required = Για να ενεργοποιήσετε τις συντομεύσεις χειροκίνητα, εκκινήστε πρώτα το SteamVR.
settings-maintenance-tools-title = Εργαλεία συντήρησης συστήματος
settings-maintenance-tools-description = Οι εξαιρέσεις του Τείχους προστασίας των Windows και τα προγράμματα οδήγησης ESP USB-σε-σειριακή απαιτούν δικαιώματα διαχειριστή και εκτελούνται σε ξεχωριστό ορατό παράθυρο κονσόλας, ώστε να αποφεύγεται η αθόρυβη αναβάθμιση δικαιωμάτων και τα ψευδώς θετικά από προγράμματα προστασίας από ιούς.
settings-maintenance-tools-external = Εξωτερικά εργαλεία
settings-maintenance-tools-external-description = Εκκινήστε την ενσωματωμένη διαδραστική κονσόλα εργαλείων ή ανοίξτε τον φάκελο της εφαρμογής.
settings-maintenance-tools-open_script = Άνοιγμα κονσόλας εργαλείων
settings-maintenance-tools-open_app_dir = Άνοιγμα φακέλου εφαρμογής
settings-maintenance-backup-title = Αντίγραφα ασφαλείας & επαναφορά
settings-maintenance-backup-mobile_title = Αντίγραφο ασφαλείας ρυθμίσεων
settings-maintenance-backup-description = Εξαγάγετε τα προφίλ, τις αναθέσεις ιχνηλατών και τις ρυθμίσεις της εφαρμογής σε ένα φορητό αρχείο .zip ή επαναφέρετε ένα προηγούμενο αντίγραφο ασφαλείας.
settings-maintenance-backup-mobile_description = Επαναφέρετε τα προφίλ, τις αναθέσεις ιχνηλατών και τις ρυθμίσεις της εφαρμογής από ένα φορητό αντίγραφο ασφαλείας .zip που δημιουργήθηκε σε υπολογιστή.
settings-maintenance-backup-include_media = Συμπερίληψη μοντέλων VRM και προσαρμοσμένων ήχων
settings-maintenance-backup-include_media-description = Προσθήκη αποθηκευμένων avatar VRM και προσαρμοσμένων αρχείων ήχου στο αρχείο αντιγράφου ασφαλείας (αυξάνει το μέγεθος του αρχείου).
settings-maintenance-backup-actions = Αρχείο ρυθμίσεων
settings-maintenance-backup-actions-description = Η επαναφορά ενός αντιγράφου ασφαλείας αποθηκεύει πρώτα αυτόματα ένα αντίγραφο ασφαλείας των τρεχουσών ρυθμίσεων.
settings-maintenance-backup-export = Εξαγωγή αντιγράφου (.zip)
settings-maintenance-backup-import = Εισαγωγή αντιγράφου (.zip)
settings-maintenance-backup-save_title = Εξαγωγή αντιγράφου ασφαλείας ρυθμίσεων
settings-maintenance-backup-open_title = Εισαγωγή αντιγράφου ασφαλείας ρυθμίσεων
settings-maintenance-backup-filter = Αντίγραφο ασφαλείας ρυθμίσεων (.zip)
settings-maintenance-backup-too_large = Το επιλεγμένο αντίγραφο ασφαλείας υπερβαίνει το όριο των { $maxMb } MB.
settings-maintenance-backup-exported = Εξήχθησαν { $files } αρχεία στο { $path }.
settings-maintenance-backup-exported_count = Εξήχθη αντίγραφο ασφαλείας ρυθμίσεων ({ $files } αρχεία).
settings-maintenance-backup-import-confirm_title = Επαναφορά αντιγράφου ασφαλείας ρυθμίσεων;
settings-maintenance-backup-import-confirm_body = Αυτό το αντίγραφο ασφαλείας δημιουργήθηκε στις { $date } ({ -app-name } { $version }) και περιέχει { $files } αρχεία ({ $media } αρχεία πολυμέσων). Οι τρέχουσες ρυθμίσεις θα αποθηκευτούν αυτόματα πριν από την επαναφορά.
settings-maintenance-backup-import-confirm_action = Επαναφορά αντιγράφου
settings-maintenance-backup-import-cancel = Ακύρωση
settings-maintenance-backup-imported = Επαναφέρθηκαν { $files } αρχεία από το αντίγραφο ασφαλείας. Αποθηκεύτηκε αυτόματα αντίγραφο ασφαλείας των προηγούμενων ρυθμίσεων.
settings-maintenance-backup-imported_partial = Επαναφέρθηκαν { $files } αρχεία από το αντίγραφο ασφαλείας, αλλά δεν ήταν δυνατή η επαναφορά ορισμένων τοπικών δεδομένων αποθήκευσης της εφαρμογής: { $error }. Αποθηκεύτηκε αυτόματα αντίγραφο ασφαλείας των προηγούμενων ρυθμίσεων.
settings-maintenance-unregister_all-title = Κατάργηση όλων των ενσωματώσεων συστήματος
settings-maintenance-unregister_all-description = Προετοιμάστε αυτήν την εγκατάσταση για αφαίρεση καταργώντας την καταχώριση του προγράμματος οδήγησης SteamVR, απενεργοποιώντας την αυτόματη εκκίνηση με το SteamVR, απενεργοποιώντας την εκκίνηση κατά τη σύνδεση και καθαρίζοντας τα αρχεία γέφυρας Flatpak όταν είναι ασφαλές. Η βαθμονόμηση, τα προφίλ και τα δεδομένα χρήστη δεν διαγράφονται ποτέ.
settings-maintenance-unregister_all-description_login_only = Προετοιμάστε αυτήν την εγκατάσταση για αφαίρεση απενεργοποιώντας την εκκίνηση κατά τη σύνδεση. Η βαθμονόμηση, τα προφίλ και τα δεδομένα χρήστη δεν διαγράφονται ποτέ.
settings-maintenance-unregister_all-field = Καθαρισμός πριν την απεγκατάσταση
settings-maintenance-unregister_all-field-description = Αφαιρεί τις καταχωρίσεις του λειτουργικού συστήματος και του SteamVR διατηρώντας ανέπαφα όλα τα προσωπικά δεδομένα και προφίλ.
settings-maintenance-unregister_all-action = Κατάργηση όλων των ενσωματώσεων
settings-maintenance-unregister_all-confirm_title = Κατάργηση όλων των ενσωματώσεων συστήματος;
settings-maintenance-unregister_all-confirm_body = Θα καταργηθεί η καταχώριση του προγράμματος οδήγησης SteamVR OpenVR, θα απενεργοποιηθεί η Εκκίνηση με το SteamVR, θα απενεργοποιηθεί η Εκκίνηση κατά τη σύνδεση και θα αφαιρεθούν οι φάκελοι γέφυρας Flatpak όταν το SteamVR είναι κλειστό. Τα προφίλ χρήστη, η βαθμονόμηση και τα προσωπικά σας δεδομένα παραμένουν ανέπαφα.
settings-maintenance-unregister_all-confirm_body_login_only = Θα απενεργοποιηθεί η Εκκίνηση κατά τη σύνδεση. Τα προφίλ χρήστη, η βαθμονόμηση και τα προσωπικά σας δεδομένα παραμένουν ανέπαφα.
settings-maintenance-unregister_all-confirm_action = Κατάργηση όλων
settings-maintenance-unregister_all-success = Καταργήθηκαν όλες οι ενσωματώσεις συστήματος. Τα προφίλ, η βαθμονόμηση και τα προσωπικά σας δεδομένα δεν τροποποιήθηκαν.
settings-maintenance-unregister_all-partial = Δεν ήταν δυνατή η κατάργηση ορισμένων ενσωματώσεων συστήματος: { $details }. Τα υπόλοιπα βήματα ολοκληρώθηκαν και τα προσωπικά σας δεδομένα δεν τροποποιήθηκαν.
settings-maintenance-unregister_all-failed = Δεν ήταν δυνατή η κατάργηση των ενσωματώσεων συστήματος: { $details }. Τα προφίλ, η βαθμονόμηση και τα προσωπικά σας δεδομένα δεν τροποποιήθηκαν.
settings-maintenance-unregister_all-step-driver = Πρόγραμμα οδήγησης SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = Εκκίνηση με το SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Εκκίνηση κατά τη σύνδεση
settings-shortcuts-registration_failed = Δεν ήταν δυνατή η καταχώριση μίας ή περισσότερων καθολικών συντομεύσεων από το σύστημα.
settings-interface-behavior-start_with_steamvr = Εκκίνηση με το SteamVR
settings-interface-behavior-start_with_steamvr-description = Καταχωρίστε το { -app-name } ως εφαρμογή επικάλυψης εκκίνησης του SteamVR ώστε να εκκινείται αυτόματα κατά την έναρξη του SteamVR.
settings-interface-behavior-close_with_steamvr = Κλείσιμο με το SteamVR
settings-interface-behavior-close_with_steamvr-description = Αυτόματη έξοδος από το { -app-name } μετά το κλείσιμο του SteamVR κατά τη διάρκεια μιας συνεδρίας.
settings-interface-behavior-steamvr_overlay = Εφαρμογή επικάλυψης SteamVR
settings-interface-behavior-steamvr_overlay-description = Ο πίνακας ελέγχου του SteamVR δείχνει το παράθυρο του { -app-name } από την επιφάνεια εργασίας.
settings-interface-behavior-steamvr_tracker_alerts = Ειδοποιήσεις αποσύνδεσης ανιχνευτών
settings-interface-behavior-steamvr_tracker_alerts-description = Εμφάνιση ειδοποίησης σε VR όταν ένας ανιχνευτής αποσυνδέεται ή επανασυνδέεται.
settings-interface-behavior-steamvr_hid_tracker_alerts = Συμπερίληψη ανιχνευτών HID
settings-interface-behavior-steamvr_low_battery_alerts = Ειδοποιήσεις χαμηλής μπαταρίας ανιχνευτών
settings-interface-behavior-steamvr_calibration_guide = Οδηγός βαθμονόμησης σε VR
settings-interface-behavior-steamvr_calibration_guide-description = Εμφανίζει οδηγίες βαθμονόμησης στο σετ VR. Μπορείτε να ξεκινήσετε τη βαθμονόμηση από την επιφάνεια εργασίας ακόμη και με την εφαρμογή επικάλυψης απενεργοποιημένη.

## Windows installer
installer-group-steamvr = Ενσωμάτωση SteamVR:
installer-group-system = Επιλογές συστήματος (απαιτούνται δικαιώματα διαχειριστή για τείχος προστασίας και ESP):
installer-task-steamvr_keep = Διατήρηση του υπάρχοντος προγράμματος οδήγησης SteamVR αμετάβλητου (ασφαλές κατά τη λειτουργία του VR)
installer-task-steamvr_install = Εγκατάσταση / ενημέρωση και ενεργοποίηση του προγράμματος οδήγησης { -bundled-driver-name } (απενεργοποιεί το πρόγραμμα οδήγησης SlimeVR εάν υπάρχει)
installer-task-firewall = Προσθήκη / ενημέρωση εξαιρέσεων του Τείχους προστασίας των Windows
installer-task-esp = Εγκατάσταση οδηγών USB για ESP (μόνο για ανιχνευτές Wi-Fi, δεν χρειάζονται με δέκτη)
installer-uninstall-title = Απεγκατάσταση του { -app-name }
installer-uninstall-desc = Επιλέξτε τυχόν επιπλέον στοιχεία που θέλετε να αφαιρεθούν κατά την απεγκατάσταση του { -app-name }. Οι ρυθμίσεις και τα δεδομένα βαθμονόμησης διατηρούνται από προεπιλογή.
installer-uninstall-purge-label = Διαγραφή όλων των προσωπικών ρυθμίσεων και δεδομένων εφαρμογής
installer-uninstall-purge-hint = Αφαιρεί προφίλ βαθμονόμησης, αναλογίες σώματος, μοντέλα VRM, εγκατεστημένα πρόσθετα και τοπικά δεδομένα σε:
installer-uninstall-firewall-label = Αφαίρεση κανόνων Τείχους προστασίας των Windows του { -app-name }
installer-uninstall-firewall-hint = Απαιτεί επιβεβαίωση διαχειριστή. Η απόρριψη του αιτήματος δεν ακυρώνει την απεγκατάσταση.
installer-uninstall-continue = Απεγκατάσταση
installer-uninstall-purge-confirm = Είστε βέβαιοι ότι θέλετε να διαγράψετε οριστικά όλες τις ρυθμίσεις, τα προφίλ βαθμονόμησης, τις αναλογίες σώματος, τα μοντέλα VRM και τα πρόσθετα του { -app-name }; Αυτή η ενέργεια δεν μπορεί να αναιρεθεί.

## Upstream parity & quality additions
settings-serial-clear_pairing = Εκκαθάριση σύζευξης
settings-serial-clear_pairing-confirm = Εκκαθάριση σύζευξης στο { $tracker };
settings-serial-clear_pairing-loss = Οι αποθηκευμένες συζεύξεις ιχνηλατών σε αυτή τη συσκευή θα διαγραφούν.
home-sort-label = Ταξινόμηση ιχνηλατών
home-sort-default = Προεπιλογή (ανά συσκευή)
home-sort-body_part = Μέρος σώματος
home-sort-asc = Αύξουσα
home-sort-desc = Φθίνουσα
tracker-warmup-label = Θερμική ετοιμότητα
tracker-warmup-startup_hold-short = Μείνετε ακίνητοι ({ $secs }δ)
tracker-warmup-startup_hold-detail = Κρατήστε τον ιχνηλάτη ακίνητο για { $secs } ακόμα δευτερόλεπτα ώστε να σταθεροποιηθεί η απόκλιση του γυροσκοπίου μετά την εκκίνηση.
tracker-warmup-cold_start-short = Ψυχρή εκκίνηση
tracker-warmup-cold_start-detail = Ανιχνεύθηκε ψυχρή εκκίνηση. Απενεργοποιήστε τον ιχνηλάτη, αφήστε τον να ζεσταθεί σε θερμοκρασία δωματίου και ενεργοποιήστε τον ξανά.
tracker-warmup-warming_up-short = Προθέρμανση ({ $mins }λ)
tracker-warmup-warming_up-detail = Η σταθερότητα θερμοκρασίας δεν έχει επιβεβαιωθεί ακόμη (λειτουργεί για { $mins } λεπτά). Μόνο ενημερωτικό· η βαθμονόμηση δεν περιμένει αυτό.
tracker-warmup-stable-short = Θερμοκρασία σταθερή
tracker-warmup-stable-detail = Η θερμοκρασία IMU έχει σταθεροποιηθεί (μεταβολή < 0,5 °C). Μόνο ενημερωτικό.
settings-osc-vmc-avatar-add = Προσθήκη VRM
settings-osc-vmc-avatar-remove = Αφαίρεση { $name }
settings-interface-appearance-date_format = Μορφή ημερομηνίας
settings-interface-appearance-date_format-description = Ελέγχει τον τρόπο εμφάνισης ημερομηνιών στα αρχεία καταγραφής, στις πληροφορίες «Σχετικά» και στις ημερομηνίες έκδοσης υλικολογισμικού.
settings-interface-appearance-date_format-auto = Αυτόματα ({ $sample })
settings-interface-sounds-custom_title = Προσαρμοσμένοι ήχοι ειδοποίησης
settings-interface-sounds-custom_description = Επιλέξτε προσαρμοσμένα αρχεία ήχου (WAV, OGG, FLAC ή MP3) για μεμονωμένες ηχητικές ενδείξεις.
settings-interface-sounds-default = Ενσωματωμένη προεπιλογή
settings-interface-sounds-choose = Επιλογή
settings-interface-sounds-preview = Προεπισκόπηση ήχου
settings-interface-sounds-reset = Επαναφορά
settings-interface-sounds-slot-full_reset = Πλήρης επαναφορά
settings-interface-sounds-slot-yaw_reset = Επαναφορά εκτροπής
settings-interface-sounds-slot-mounting_reset = Επαναφορά τοποθέτησης
settings-interface-sounds-slot-countdown = Ήχος αντίστροφης μέτρησης
settings-interface-sounds-slot-tracking_pause = Παύση παρακολούθησης
settings-interface-sounds-slot-tracking_play = Συνέχιση παρακολούθησης
settings-interface-sounds-slot-mew = Ήχος επαναφοράς
tracker-status-fallback = Εφεδρεία
tracker-detail-drift_rate = Ρυθμός ολίσθησης Yaw
tracker-detail-mounting_axis_offset = Απόκλιση άξονα τοποθέτησης
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Διατήρηση διαδρομών κορμού και ποδιών σε αποσύνδεση
settings-routing-fallback-description = Διατηρεί ενεργές τις εξόδους SteamVR και VRChat OSC για αλυσίδες κορμού και ποδιών όσο υπάρχουν ενεργοί συγγενείς ανιχνευτές· απενεργοποιείται αυτόματα σε χέρια/αγκώνες για να αναλάβει το IK του παιχνιδιού.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Προσαρμοστική εξομάλυνση ταχύτητας
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Μειώνει την καθυστέρηση εξομάλυνσης στις γρήγορες κινήσεις διατηρώντας ομαλό φιλτράρισμα σε αργή κίνηση ή ακινησία.
settings-continuous_calibration-pause_not_upright-label = Παύση κεντραρίσματος εκτός όρθιας/καθιστής στάσης
settings-continuous_calibration-pause_not_upright-description = Διατηρεί ενεργό το κλείδωμα ακινησίας, αλλά παύει το δυναμικό κεντράρισμα Yaw όταν γονατίζετε ή ξαπλώνετε.
settings-sidebar-diagnostics = Διαγνωστικά σύνδεσης
settings-diagnostics-description = Ζωντανή υγεία σύνδεσης, ρυθμοί τηλεμετρίας, απώλεια πακέτων, ολίσθηση Yaw και συμβάντα αποσύνδεσης ή παγώματος για την τρέχουσα συνεδρία.
settings-diagnostics-summary-title = Σύνοψη συνεδρίας
settings-diagnostics-uptime = Διάρκεια συνεδρίας
settings-diagnostics-active = Ενεργοί ανιχνευτές
settings-diagnostics-fallback = Ενεργή εφεδρεία
settings-diagnostics-drops = Πτώσεις & προβλήματα
settings-diagnostics-trackers-title = Κατάσταση σύνδεσης ανιχνευτών
settings-diagnostics-trackers-empty = Δεν εντοπίστηκαν ακόμα ανιχνευτές σε αυτή τη συνεδρία.
settings-diagnostics-unavailable = Τα διαγνωστικά σύνδεσης δεν είναι διαθέσιμα από τον τρέχοντα κεντρικό υπολογιστή.
settings-diagnostics-frozen = Παγωμένο
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Απώλεια { $value }
settings-diagnostics-tracker-drops = { $count } πτώσεις
settings-diagnostics-events-title = Συμβάντα σύνδεσης συνεδρίας
settings-diagnostics-events-count = Εμφάνιση { $count } πρόσφατων συμβάντων
settings-diagnostics-events-empty = Δεν καταγράφηκαν αποσυνδέσεις, λήξεις χρόνου ή παγώματα σε αυτή τη συνεδρία.
settings-diagnostics-clear_events = Εκκαθάριση συμβάντων
settings-diagnostics-reason-disconnected = Αποσυνδέθηκε
settings-diagnostics-reason-timed_out = Έληξε ο χρόνος
settings-diagnostics-reason-error = Σφάλμα
settings-diagnostics-reason-occluded = Καλυμμένο
settings-diagnostics-reason-frozen = Πάγωμα περιστροφής
settings-diagnostics-reason-reconnected = Επανασυνδέθηκε
settings-about-licenses-title = Άδειες ανοιχτού κώδικα
settings-about-licenses-description = Δείτε τους όρους άδειας αυτού του έργου, τις σημειώσεις του αρχικού SlimeVR-Server, των ενσωματωμένων γραμματοσειρών και του OpenVR SDK.
settings-about-licenses-show = Προβολή αδειών
settings-about-licenses-group-project = Αυτό το έργο
settings-about-licenses-group-upstream = Αρχικό έργο & Τρίτοι
settings-about-licenses-copy = Αντιγραφή
settings-about-licenses-copied = Αντιγράφηκε
settings-about-licenses-close = Κλείσιμο
settings-interface-appearance-fallback_font = Προσαρμοσμένες εφεδρικές γραμματοσειρές
settings-interface-appearance-fallback_font-description = Οικογένειες γραμματοσειρών χωρισμένες με κόμμα που προστίθενται μετά την κύρια γραμματοσειρά για ελλείποντες χαρακτήρες. Αφήστε κενό για προεπιλογή.
settings-interface-appearance-fallback_font-placeholder = π.χ. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Δεν εντοπίστηκαν κανόνες Linux USB / HID udev
linux_udev-banner-description = Οι δέκτες SlimeNRF και οι ανιχνευτές USB ενδέχεται να μην ανοίγουν χωρίς δικαιώματα udev στο /etc/udev/rules.d.
linux_udev-banner-show_steps = Εντολή εγκατάστασης
linux_udev-banner-hide_steps = Απόκρυψη εντολής
linux_udev-banner-dismiss = Παράβλεψη
settings-section-prev = Προηγούμενη ενότητα ρυθμίσεων
settings-section-next = Επόμενη ενότητα ρυθμίσεων
settings-pull_next-hint = Σύρετε προς τα πάνω για μετάβαση σε { $section }
settings-pull_next-release = Αφήστε για μετάβαση σε { $section }
settings-pull_prev-hint = Σύρετε προς τα κάτω για μετάβαση σε { $section }
settings-scroll_prev-hint = Συνεχίστε την κύλιση προς τα πάνω για μετάβαση σε { $section }
settings-scroll_next-hint = Συνεχίστε την κύλιση προς τα κάτω για μετάβαση σε { $section }
android-notification-connected = Συνδεδεμένοι ανιχνευτές: { $count }
android-notification-idle = Κανένας συνδεδεμένος ανιχνευτής · εκτελείται στο παρασκήνιο
android-notification-exit = Έξοδος
android-notification-permission-title = Άδεια ειδοποιήσεων παρασκηνίου
android-notification-permission-desc = Επιτρέψτε τις ειδοποιήσεις ώστε το Android να εμφανίζει τον αριθμό των συνδεδεμένων ανιχνευτών και το κουμπί Έξοδος όσο το { -app-name } εκτελείται στο παρασκήνιο.
android-notification-permission-status-granted = Επιτρέπεται
android-notification-permission-status-default = Δεν έχει δοθεί
android-notification-permission-status-denied = Αποκλείστηκε
android-notification-permission-request = Να επιτρέπονται οι ειδοποιήσεις
android-notification-permission-open_settings = Άνοιγμα ρυθμίσεων εφαρμογής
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
settings-continuous_calibration-bypass-label = Παύση διορθώσεων
settings-continuous_calibration-bypass-description = Διακόψτε προσωρινά τις διορθώσεις για να συγκρίνετε τις στάσεις με και χωρίς διορθώσεις. Οι αποθηκευμένες διορθώσεις παραμένουν αμετάβλητες.
settings-continuous_calibration-status-badge-bypassed = Σε παύση
settings-continuous_calibration-status-text-bypassed = Βλέπετε τη στάση χωρίς διορθώσεις. Οι αποθηκευμένες διορθώσεις παραμένουν αμετάβλητες.
settings-continuous_calibration-tracker-bypassed = Σε παύση
tracker-continuous_calibration-bypassed = Συνεχής βαθμονόμηση σε παύση
home-continuous_calibration_bypassed_banner = Η συνεχής βαθμονόμηση είναι σε παύση. Ανοίξτε τις ρυθμίσεις της.
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Μετατοπίσεις για παιχνίδια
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
game-offsets-description = Όταν η επιλογή είναι ενεργή, οι αλλαγές φαίνονται αμέσως στο παιχνίδι. Η ακύρωση ή η έξοδος από τη σελίδα επαναφέρει τις αποθηκευμένες τιμές.
game-offsets-enabled = Χρήση μετατοπίσεων στο παιχνίδι
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Ρύθμιση μετατοπίσεων για παιχνίδια
game-offsets-hip = Γοφοί
game-offsets-chest = Στήθος
game-offsets-knee = Γόνατα
game-offsets-elbow = Αγκώνες
game-offsets-foot = Πέλματα
game-offsets-link = Σύνδεση των δύο πλευρών
game-offsets-up = Πάνω / κάτω
game-offsets-forward = Μπροστά / πίσω
game-offsets-knee-hint = Θετικές τιμές στον άξονα πάνω / κάτω φέρνουν το σημείο πιο κοντά στον γοφό. Και οι δύο άξονες περιστρέφονται μαζί με τον μηρό.
game-offsets-elbow-hint = Θετικές τιμές στον άξονα πάνω / κάτω φέρνουν το σημείο πιο κοντά στον ώμο. Και οι δύο άξονες περιστρέφονται μαζί με το μπράτσο.
game-offsets-foot-hint = Η μέτρηση ξεκινά στο άκρο του τμήματος του πέλματος. Θετικές τιμές μετακινούν το σημείο προς τα πάνω ή προς τα δάχτυλα.
game-offsets-torso-hint = Θετικές τιμές μετακινούν το σημείο προς τα πάνω ή μπροστά σε σχέση με τον κορμό.
game-offsets-reset = Επαναφορά σημείου
game-offsets-reset-pair = Επαναφορά και των δύο πλευρών
game-offsets-apply = Αποθήκευση μετατοπίσεων
game-offsets-original = Αρχική θέση
game-offsets-draft = Προεπισκόπηση
game-offsets-live = Ζωντανά
game-offsets-front = Μπροστά
game-offsets-side = Πλάι
game-offsets-lift = Γόνατο ψηλά
game-offsets-example = Παράδειγμα στάσης
game-offsets-detail = Μεγέθυνση
game-offsets-unrouted = Δεν έχει οριστεί έξοδος παιχνιδιού για αυτό το σημείο
game-offsets-invalid = Εισαγάγετε τιμή από −{ $cm } έως +{ $cm } cm.
game-offsets-failed = Η εφαρμογή των μετατοπίσεων απέτυχε. Δοκιμάστε ξανά.
game-offsets-unavailable = Συνδεθείτε στον διακομιστή παρακολούθησης για να ρυθμίσετε τις μετατοπίσεις.
game-offsets-saved = Οι μετατοπίσεις αποθηκεύτηκαν. Ενεργοποιήστε τις για να τις χρησιμοποιήσετε στο παιχνίδι.
game-offsets-recalibrate = Η θέση άλλαξε. Βαθμονομήστε ξανά την παρακολούθηση ολόκληρου του σώματος στο παιχνίδι.
game-offsets-dirty = Μη αποθηκευμένες αλλαγές
game-offsets-pick = Επιλέξτε ένα σημείο στον σκελετό ή χρησιμοποιήστε τα παραπάνω κουμπιά.
game-offsets-proportions-enabled = Αναλογίες στο παιχνίδι
game-offsets-points-enabled = Μετατοπίσεις σημείων σύνδεσης
game-offsets-chain = Σκελετός στο παιχνίδι
game-offsets-arm = Αναλογίες χεριών
game-offsets-arm-length = Συνολικό μήκος χεριού
game-offsets-elbow-shift = Θέση αγκώνα
game-offsets-arm-hint = Για τη λειτουργία Height στο VRChat. Οι θετικές τιμές μικραίνουν το μπράτσο και επιμηκύνουν τον πήχη κατά το ίδιο μήκος. Ο καρπός μένει στη θέση του.
game-offsets-arm-saved = Αποθηκευμένη τιμή: { $percent }%
game-offsets-arm-reset = Επαναφορά αναλογιών χεριών
game-offsets-leg = Αναλογίες ποδιών
game-offsets-knee-shift = Ύψος γονάτου
game-offsets-hip-anchor = Σημείο αναφοράς γοφών
game-offsets-hip-anchor-desc = 0% Μέσο μεταξύ των ισχίων, 50% Λεκάνη, 100% Μέση. Πάνω από 50% ο ιχνηλάτης ακολουθεί εν μέρει την περιστροφή της μέσης.
game-offsets-hip-anchor-legs = Μέσο μεταξύ των ισχίων
game-offsets-hip-anchor-pelvis = Λεκάνη
game-offsets-hip-anchor-waist = Μέση
game-offsets-hip-anchor-custom = Προσαρμοσμένο
game-offsets-hip-position = Θέση αναφοράς γοφών
game-offsets-chest-anchor = Σημείο αναφοράς στήθους
game-offsets-chest-anchor-desc = Επιλέξτε τη θέση του ιχνηλάτη στήθους. Έπειτα μπορείτε να ρυθμίσετε την περιστροφή χωριστά.
game-offsets-chest-anchor-upper = Πάνω μέρος
game-offsets-chest-anchor-center = Κέντρο στήθους
game-offsets-chest-anchor-lower = Κάτω μέρος
game-offsets-chest-rotation = Βαρύτητα περιστροφής κάτω μέρους
game-offsets-chest-rotation-desc = Στο 0% ο ιχνηλάτης ακολουθεί την περιστροφή του πάνω μέρους του στήθους και στο 100% του κάτω μέρους.
game-offsets-ankle-mode = Μετατόπιση αστραγάλου
game-offsets-ankle-mode-desc = Η μετατόπιση ακολουθεί από προεπιλογή την κνήμη. Αν μετακινείται μόνο ο ιχνηλάτης, ακολουθεί το πέλμα χωρίς να αλλάζει η θέση του γονάτου ή το μήκος του ποδιού.
game-offsets-ankle-mode-skeleton = Προσαρμογή σκελετού στο παιχνίδι
game-offsets-ankle-mode-tracker = Μόνο ο ιχνηλάτης πέλματος
game-offsets-ankle-height = Ύψος αστραγάλου
game-offsets-ankle-shift = Αστράγαλος εμπρός / πίσω
game-offsets-leg-length = Συνολικό μήκος ποδιού
game-offsets-leg-hint = Ο κορμός αντισταθμίζει το μήκος των ποδιών ώστε το ύψος των ματιών σε όρθια στάση να παραμένει αμετάβλητο. Χαμηλότερο ύψος γονάτου (−) ταιριάζει σε άβαταρ με μακρύτερους μηρούς και κοντύτερες κνήμες (υψηλότερο + το αντίθετο), μετακινώντας το γόνατο όταν το πόδι πατάει και τόσο το γόνατο όσο και το ελεύθερο πέλμα όταν λυγίζει ή σηκώνεται. Οι θετικές τιμές μετατοπίζουν τον αστράγαλο προς τα πάνω ή εμπρός.
game-offsets-torso = Αναλογίες κορμού
game-offsets-torso-length = Μήκος κορμού
game-offsets-chest-shift = Μήκος θώρακα
game-offsets-shoulder-width = Πλάτος ώμων
game-offsets-hip-width = Πλάτος γοφών
game-offsets-chest-shift-hint = Το μήκος κορμού κλιμακώνει το άνω μέρος του σώματος ανεξάρτητα από το μήκος των ποδιών, μετακινώντας μαζί το ισχίο, τα γόνατα και τους αστραγάλους χωρίς να επιβάλλει λύγισμα στα γόνατα. Οι θετικές τιμές μήκους θώρακα επιμηκύνουν τον θώρακα και μικραίνουν τη μέση κατά το ίδιο μήκος.
game-offsets-torso-reset = Επαναφορά αναλογιών κορμού
game-offsets-general = Γενικές αναλογίες
game-offsets-avatar = Αναλογίες αυτού του avatar
game-offsets-avatar-save = Αποθήκευση για αυτό το avatar
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Δεν αναγνωρίστηκε κανένα avatar. Χρησιμοποιούνται οι γενικές αναλογίες.
game-offsets-clear-avatar = Εκκαθάριση αναγνώρισης
game-offsets-clear-hint = Μετά την εκκαθάριση, τα αποθηκευμένα προφίλ διατηρούνται και η εφαρμογή συνεχίζει να ανιχνεύει αλλαγές avatar.
game-offsets-discarded = Το avatar ή το προφίλ άλλαξε. Οι μη αποθηκευμένες αλλαγές χάθηκαν.
game-offsets-edit-general = Επεξεργασία γενικών αναλογιών
game-offsets-override-kept = Μετά την αποθήκευση, αυτό το avatar θα συνεχίσει να χρησιμοποιεί τις δικές του αναλογίες.
game-offsets-profiles = Αποθηκευμένα προφίλ avatar
game-offsets-empty-profiles = Δεν υπάρχουν αποθηκευμένα προφίλ avatar.
game-offsets-copy = Αντιγραφή αναλογιών στο προσχέδιο
game-offsets-save-all = Αποθήκευση αλλαγών για το avatar και κοινών αλλαγών
game-offsets-shared-dirty = Μη αποθηκευμένες αλλαγές για όλα τα avatar
game-offsets-modes = Τελευταίες αποθηκευμένες ρυθμίσεις στο VRChat
game-offsets-reread = Νέα ανάγνωση
game-offsets-modes-hint = Η λειτουργία Height προσαρμόζει το μέγεθος του avatar στο ύψος σας. Μόνο η λειτουργία Lock Both χρησιμοποιεί και τη θέση του θώρακα εκτός από την περιστροφή του.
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
game-offsets-shared = Όλα τα avatar μοιράζονται τους διακόπτες επιπέδων και τη θέση των ιχνηλατών πελμάτων. Από προεπιλογή μοιράζονται και τις μετατοπίσεις των σημείων σύνδεσης.
game-offsets-avatar-points = Ξεχωριστά σημεία σύνδεσης για αυτό το avatar
game-offsets-avatar-points-desc = Αποθηκεύστε τις μετατοπίσεις μόνο για αυτό το avatar. Απενεργοποιήστε την επιλογή για επαναφορά των κοινών μετατοπίσεων.
game-offsets-leg-reset = Επαναφορά αναλογιών ποδιών
game-offsets-leg-adjusted = { $side }: Το γόνατο προσαρμόστηκε
game-offsets-leg-fallback = { $side }: Δεν μπορεί να προσδιοριστεί η θέση του γονάτου. Χρησιμοποιείται η αρχική θέση της άρθρωσης.
game-offsets-bend = Λυγισμένα χέρια
game-offsets-reach = Τεντωμένα χέρια
game-offsets-arm-missing = { $side }: Δεν παρακολουθείται ο καρπός. Χρησιμοποιείται η αρχική θέση του αγκώνα.
game-offsets-arm-ambiguous = { $side }: Η κατεύθυνση του αγκώνα είναι ασαφής. Χρησιμοποιείται η αρχική θέση του αγκώνα.
game-offsets-arm-gap = { $side }: Ο καρπός είναι { $cm } εκ. εκτός εμβέλειας του χεριού στο παιχνίδι. Ο αγκώνας μετακινήθηκε στο όριο της κίνησής του.
game-offsets-arm-adjusted = { $side }: Ο αγκώνας προσαρμόστηκε
body-check-title = Έλεγχος σκελετού σε VR
body-check-stop = Διακοπή ελέγχου σε VR
body-check-joint = Μετρήσεις αρθρώσεων
body-check-mount = Θέση ιχνηλάτη
body-check-controller = Χειριστήριο μέτρησης
body-check-knee = Γόνατο · { $side }
body-check-ankle = Αστράγαλος · { $side }
body-check-elbow = Αγκώνας · { $side }
body-check-wrist = Καρπός · { $side }
body-check-hip = Ισχίο · { $side }
body-check-tip = Σημείο επαφής (εκ.)
body-check-axes = Με αφετηρία την αρχή των αξόνων του χειριστηρίου, ο +X δείχνει δεξιά, ο +Y πάνω και ο +Z πίσω. Ευθυγραμμίστε τη λευκή κουκκίδα με το σημείο επαφής.
body-check-how = Κλείστε τον πίνακα ελέγχου. Τοποθετήστε τη λευκή κουκκίδα στην άρθρωση ή στον ιχνηλάτη και πιέστε τη σκανδάλη του ίδιου χειριστηρίου. Ανοίξτε ξανά τον πίνακα για να δείτε τη μέτρηση.
body-check-colors = Οι κυανές γραμμές δείχνουν τον σκελετό σας. Οι κεχριμπαρένιες κουκκίδες δείχνουν τις εκτιμώμενες θέσεις των ιχνηλατών και οι πράσινες τις μετρημένες.
body-check-live = Ζωντανά
body-check-mark = Τελευταία μέτρηση
body-check-values = Αισθητήρας { $probe } εκ. · Στόχος { $target } εκ. · Διαφορά { $delta } εκ.
body-check-save = Αποθήκευση θέσης ιχνηλάτη
body-check-clear = Χρήση εκτιμώμενης θέσης
body-check-saved = Χρησιμοποιείται η μετρημένη θέση
body-check-unavailable = Χρησιμοποιήστε το πακέτο για Windows ή Linux με ενεργοποιημένο το πρόγραμμα οδήγησης SteamVR.
body-check-waiting = Αναμονή για την επικάλυψη SteamVR. Εκκινήστε το SteamVR και συνδεθείτε με το πρόγραμμα οδήγησης.
body-check-head = Αναμονή για τον εντοπισμό του σετ VR. Συνεχίστε την παρακολούθηση και ελέγξτε το πρόγραμμα οδήγησης SteamVR.
body-check-hand = Μετακινήστε το επιλεγμένο χειριστήριο στο οπτικό πεδίο.
body-check-tracker = Συνδέστε έναν ιχνηλάτη, αντιστοιχίστε τον σε αυτό το τμήμα του σώματος και ολοκληρώστε την επαναφορά.
body-check-busy = Ολοκληρώστε τη βαθμονόμηση για να συνεχίσετε τον έλεγχο σε VR.
body-check-error = Η μέτρηση απέτυχε. Ελέγξτε τον επιλεγμένο ιχνηλάτη και δοκιμάστε ξανά.
body-check-physical = Φυσικός σκελετός (κυανό)
body-check-game = Σκελετός στο παιχνίδι (ροζ διακεκομμένες γραμμές)
body-check-bindings = Σημεία σύνδεσης (κίτρινα τετράγωνα)
body-check-length-help = Χρησιμοποιήστε το ίδιο χειριστήριο και το ίδιο σημείο επαφής. Σημειώστε και τα δύο άκρα του τμήματος του χεριού ή του ποδιού που μετράτε στην ίδια πλευρά του σώματος. Για το πλάτος, σημειώστε τους δύο ώμους ή τις δύο αρθρώσεις των ισχίων. Για το μήκος του κορμού, σημειώστε το πάνω άκρο του άνω θώρακα και το κάτω άκρο της λεκάνης (Γοφοί).
body-check-repeat-help = Μετρήστε κάθε σημείο τουλάχιστον 3 φορές για να ελέγξετε τη συνέπεια των μετρήσεων. Για κάθε σημείο χρησιμοποιούνται οι τελευταίες 5 μετρήσεις. Οι μετρήσεις βασίζονται πάντα στον φυσικό σκελετό.
body-check-single = Μία μέτρηση
body-check-repeat = Επαναλαμβανόμενες μετρήσεις
body-check-stable = Σταθερές
body-check-unstable = Ασυνεπείς
body-check-stats = Λιγότερες μετρήσεις ανά σημείο: { $count } · Μεγαλύτερο εύρος: { $spread }
body-check-difference = Διαφορά μεταξύ πλευρών: { $delta }
body-check-preview = Προεπισκόπηση αναλογιών σε VR
body-check-preview-help = Ο προτεινόμενος σκελετός εμφανίζεται με ροζ χρώμα πάνω από τον τρέχοντα σκελετό σας που εμφανίζεται με κυανό. Απενεργοποιήστε την προεπισκόπηση για να επαναφέρετε τις ρυθμίσεις του σκελετού στο παιχνίδι και των σημείων σύνδεσης.
body-check-marked = Σημειωμένες αρθρώσεις: { $joints }
body-check-remeasure = Ελέγξτε τα σημάδια και στις δύο αρθρώσεις και μετρήστε ξανά.
body-check-reset = Διαγραφή σημαδιών
body-check-confirm = Εφαρμόστε τις προτεινόμενες αλλαγές. Τα μήκη των άκρων ισχύουν και για τις δύο πλευρές.
body-check-apply = Εφαρμογή αναλογιών
body-check-applied = Οι αναλογίες του σώματος ενημερώθηκαν.
body-check-active = Έλεγχος VR σε εξέλιξη
body-check-panel-tab = Έλεγχος VR
body-check-preview-tab = Προεπισκόπηση 3D
body-check-open-panel = Εμφάνιση πλαισίου
body-check-hide-panel = Απόκρυψη πλαισίου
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
settings-about-build_number = Αριθμός δημιουργίας
settings-about-updates-title = Ενημερώσεις εφαρμογής
settings-about-updates-description = Ελέγξτε για νέες εκδόσεις του { -app-name } χωρίς διακοπή της παρακολούθησης.
settings-about-updates-running = Εκτελείται η έκδοση { $version }
settings-about-updates-channel = Κανάλι συνδρομής
settings-about-updates-channel-stable = Σταθερό
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Μετάβαση σε { $version }
settings-about-updates-keep = Διατήρηση τρέχουσας έκδοσης
settings-about-updates-switch_install = Αλλαγή και επανεκκίνηση
settings-about-updates-switch_hint = Η συνδρομή σας στο κανάλι { $channel } παραμένει ενεργή και στις δύο περιπτώσεις.
settings-about-updates-switch_backup = Οι παλαιότερες εκδόσεις ίσως να μην μπορούν να διαβάσουν τις ρυθμίσεις. Πριν από την αλλαγή, το { -app-name } αποθηκεύει αντίγραφο των ρυθμίσεων και των προφίλ στον φάκελο channel-backups/.
settings-about-updates-channel-deferred = Η αλλαγή καναλιού θα εφαρμοστεί μόλις ολοκληρωθεί η τρέχουσα ενημέρωση.
settings-about-updates-auto_check = Έλεγχος για ενημερώσεις κατά την εκκίνηση
settings-about-updates-auto_check-description = Έλεγχος για ενημερώσεις κατά την εκκίνηση και ειδοποίηση όταν υπάρχει νέα έκδοση.
settings-about-updates-distribution = Τύπος εγκατάστασης
settings-about-updates-distribution-windows_installed = Πρόγραμμα εγκατάστασης Windows
settings-about-updates-distribution-standalone = Φορητό αρχείο
settings-about-updates-distribution-standalone_mixed = Φορητός φάκελος με αρχεία χρήστη
settings-about-updates-distribution-standalone_readonly = Μη εγγράψιμη φορητή τοποθεσία
settings-about-updates-distribution-managed = Διαχειριστής πακέτων ({ $format })
settings-about-updates-managed-system = Σύστημα
settings-about-updates-distribution-mobile = Πακέτο εφαρμογής κινητού
settings-about-updates-distribution-development = Έκδοση ανάπτυξης
settings-about-updates-distribution-unknown = Χειροκίνητη εγκατάσταση
settings-about-updates-check = Έλεγχος για ενημερώσεις
settings-about-updates-checking = Έλεγχος για ενημερώσεις…
settings-about-updates-status-unavailable = Οι αυτόματοι έλεγχοι ενημερώσεων δεν είναι ενεργοποιημένοι σε αυτή την έκδοση.
settings-about-updates-status-up_to_date = Χρησιμοποιείτε την πιο πρόσφατη έκδοση στο κανάλι { $channel }.
settings-about-updates-status-no_platform = Η έκδοση { $version } είναι διαθέσιμη στο κανάλι { $channel }, αλλά δεν υπάρχει ακόμη πακέτο για αυτή την πλατφόρμα.
settings-about-updates-status-unpublished = Έχετε εγγραφεί στο κανάλι { $channel }. Δεν υπάρχουν ακόμη εκδόσεις σε αυτό το κανάλι.
settings-about-updates-status-older = Χρησιμοποιείτε την έκδοση { $current }. Στο κανάλι { $channel } διατίθεται η έκδοση { $version }. Δημιουργήστε πρώτα αντίγραφο ασφαλείας των ρυθμίσεων. Οι παλαιότερες εκδόσεις ενδέχεται να μην μπορούν να τις διαβάσουν.
settings-about-updates-status-available = Η έκδοση { $version } είναι διαθέσιμη στο κανάλι { $channel }.
settings-about-updates-status-downloading = Λήψη έκδοσης { $version }…
settings-about-updates-status-ready = Η έκδοση { $version } επαληθεύτηκε και είναι έτοιμη για εγκατάσταση.
settings-about-updates-status-installing = Προετοιμασία εγκατάστασης της έκδοσης { $version } και επανεκκίνησης…
settings-about-updates-status-failed = Η ενημέρωση απέτυχε: { $reason }
settings-about-updates-notes_title = Σημειώσεις έκδοσης
settings-about-updates-notes_empty = Δεν συμπεριλήφθηκαν σημειώσεις έκδοσης για αυτή την κυκλοφορία.
settings-about-updates-download = Λήψη ενημέρωσης
settings-about-updates-cancel = Ακύρωση λήψης
settings-about-updates-retry = Δοκιμή ξανά
settings-about-updates-install_restart = Ενημέρωση και επανεκκίνηση
settings-about-updates-open_download = Άνοιγμα σελίδας έκδοσης
settings-about-updates-wait = Αναμονή για την επόμενη ενημέρωση
settings-about-updates-switch_download = Λήψη για αλλαγή έκδοσης
settings-about-updates-android_older = Το Android ενδέχεται να εμποδίσει την εγκατάσταση. Μην απεγκαταστήσετε την εφαρμογή. Περιμένετε να κυκλοφορήσει συμβατή έκδοση.
settings-about-updates-portable_older = Αποσυμπιέστε το αρχείο σε νέο φάκελο.
settings-about-updates-manual_mixed = Αυτός ο φάκελος περιέχει επιπλέον αρχεία ({ $files }) εκτός του πακέτου. Κατεβάστε και αποσυμπιέστε την έκδοση { $version } σε νέο φάκελο ώστε να μην αντικατασταθούν τα αρχεία σας.
settings-about-updates-manual_readonly = Η εφαρμογή δεν μπορεί να ενημερωθεί σε αυτή την τοποθεσία. Κατεβάστε και αποσυμπιέστε την έκδοση { $version } σε εγγράψιμη τοποθεσία ή ενημερώστε με δικαιώματα διαχειριστή.
settings-about-updates-manual_managed = Κάντε ενημέρωση μέσω { $format }.
settings-about-updates-manual_unknown = Η αυτόματη αντικατάσταση είναι απενεργοποιημένη για μη αναγνωρισμένες δομές φακέλων. Κατεβάστε την έκδοση { $version } και αποσυμπιέστε την σε ξεχωριστό φάκελο.
settings-about-updates-blocked = Ολοκληρώστε τις ενεργές εργασίες πριν την επανεκκίνηση για ενημέρωση: { $reason }
settings-about-updates-blocker-bvh = Εγγραφή BVH σε εξέλιξη
settings-about-updates-blocker-motion = Εγγραφή κίνησης σε εξέλιξη
settings-about-updates-blocker-calibration = Βαθμονόμηση σε εξέλιξη
settings-about-updates-blocker-firmware = Ενημέρωση υλικολογισμικού σε εξέλιξη
settings-about-updates-blocker-steamvr = Ενεργή συνεδρία SteamVR
settings-about-updates-confirm_trackers-title = Επανεκκίνηση για εγκατάσταση της έκδοσης { $version };
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] Αυτή τη στιγμή είναι συνδεδεμένος 1 ανιχνευτής. Η ενημέρωση θα θέσει σε παύση την παρακολούθηση και θα επανεκκινήσει το { -app-name }.
    *[other] Αυτή τη στιγμή είναι συνδεδεμένοι { $count } ανιχνευτές. Η ενημέρωση θα θέσει σε παύση την παρακολούθηση και θα επανεκκινήσει το { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = Ενημέρωση και επανεκκίνηση
settings-about-updates-confirm_trackers-cancel = Συνέχιση παρακολούθησης
settings-about-updates-previous_error-title = Η προηγούμενη ενημέρωση δεν ολοκληρώθηκε
settings-about-updates-previous_error-dismiss = Παράβλεψη
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = Λήφθηκαν { $received }
settings-about-updates-package_status = Κέλυφος { $shellVersion } (έκδοση { $shellBuild }) · Πακέτο { $packageVersion } (έκδοση { $packageBuild })
settings-about-updates-fast_ota_badge = Γρήγορη ενημέρωση
settings-about-updates-fast_ota_notice = Ελαφριά ενημέρωση πακέτου. Εφαρμόζεται με γρήγορη επανεκκίνηση χωρίς πρόγραμμα εγκατάστασης.
settings-about-updates-package_next_launch = Έτοιμο — θα εφαρμοστεί στην επόμενη εκκίνηση.
settings-about-updates-package_ready_notice = Αυτή η ενημέρωση έχει ληφθεί και θα εφαρμοστεί αυτόματα στην επόμενη εκκίνηση.
settings-about-updates-staged_package_notice = Το πακέτο { $version } από το κανάλι { $channel } έχει ήδη ληφθεί και θα ενεργοποιηθεί στην επόμενη εκκίνηση.
settings-about-updates-extensions_staged =
    { $count ->
    [one] 1 ενημέρωση επέκτασης είναι έτοιμη και θα εφαρμοστεί στην επόμενη εκκίνηση.
    *[other] { $count } ενημερώσεις επεκτάσεων είναι έτοιμες και θα εφαρμοστούν στην επόμενη εκκίνηση.
    }
app_update-title = Ενημέρωση λογισμικού
app_update-ready-title = Η ενημέρωση είναι έτοιμη
app_update-target_version = Έκδοση προορισμού { $version }
app_update-download_size = Μέγεθος λήψης { $size }
app_update-later = Αργότερα
app_update-downloading-heading = Λήψη ενημέρωσης…
app_update-downloading-continue_running = Το { -app-name } συνεχίζει να εκτελείται κατά τη λήψη και την επαλήθευση.
app_update-download_background = Λήψη στο παρασκήνιο
app_update-ready-question = Επανεκκίνηση τώρα για εγκατάσταση της νέας έκδοσης;
app_update-ready-later_hint = Αν περιμένετε, η ληφθείσα ενημέρωση παραμένει έτοιμη για εγκατάσταση ανά πάσα στιγμή.
app_update-ready-not_now = Όχι τώρα
app_update-restart_later = Επανεκκίνηση αργότερα
app_update-ready-restart_now = Επανεκκίνηση και εγκατάσταση
app_update-steamvr_deferred_notice = Το SteamVR εκτελείται. Το { -app-name } θα ενημερωθεί και θα επανεκκινηθεί τώρα· αν άλλαξε το πρόγραμμα οδήγησης OpenVR, η ενημέρωσή του θα ολοκληρωθεί μόλις κλείσει το SteamVR.
topbar-update-available = Ενημέρωση { $version }
topbar-announcements = Ανακοινώσεις
topbar-announcements-unread = Ανακοινώσεις ({ $count } μη αναγνωσμένες)
announcements-title = Ανακοινώσεις
announcements-unread_badge = { $count } μη αναγνωσμένες
announcements-mark_all_read = Σήμανση όλων ως αναγνωσμένων
announcements-refresh = Ανανέωση
announcements-close = Κλείσιμο
announcements-unread_section = Μη αναγνωσμένες ({ $count })
announcements-read_section = Αναγνωσμένες ({ $count })
announcements-collapse = Σύμπτυξη
announcements-expand = Ανάπτυξη
announcements-mark_read = Σήμανση ως αναγνωσμένης
announcements-read_badge = Αναγνωσμένη
announcements-new_badge = Νέο
announcements-back = Πίσω
announcements-empty = Δεν υπάρχουν ανακοινώσεις ακόμη.
announcements-loading = Φόρτωση ανακοινώσεων…
announcements-error = Δεν ήταν δυνατή η ανανέωση των ανακοινώσεων: { $error }
announcements-retry = Επανάληψη
announcements-category-event = Εκδήλωση
announcements-category-notice = Ειδοποίηση
announcements-category-update = Ενημέρωση
announcements-category-maintenance = Συντήρηση
announcements-action_error = Δεν ήταν δυνατή η αποθήκευση της κατάστασης ανάγνωσης: { $error }
settings-sidebar-plugins = Πρόσθετα
settings-plugins-panels_description = Πίνακες ρυθμίσεων από ενεργά πρόσθετα.
settings-plugins-panel_error = Το πάνελ πρόσθετου απέτυχε να εμφανιστεί: { $error }
settings-plugins-panel_retry = Επανάληψη
settings-plugins-page_unavailable = Αυτή η σελίδα προσθέτου δεν είναι διαθέσιμη.
settings-plugins-page_back = Επιστροφή στην αρχική σελίδα
settings-plugins-enabled = Ενεργοποιημένο
settings-plugins-runtime-title = Φορτωμένες επεκτάσεις NSH
settings-plugins-runtime-empty = Δεν έχουν φορτωθεί επεκτάσεις NSH σε αυτή τη συνεδρία.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Ανανέωση
settings-plugins-state-running = Εκτελείται
settings-plugins-state-trial = Δοκιμή
settings-plugins-state-incompatible = Ασύμβατο
settings-plugins-state-failed = Απέτυχε
settings-plugins-state-unknown = Άγνωστο
settings-plugins-state-disabled = Ανενεργό
settings-plugins-state-paused = Σε παύση
settings-plugins-requires-extension = Σε παύση — απαιτεί να είναι ενεργοποιημένο το { $id }.
settings-plugins-state-pending = Ενεργοποιείται στην επόμενη εκκίνηση
settings-plugins-runtime-restart_hint = Η εγκατάσταση, ενημέρωση, ενεργοποίηση, απενεργοποίηση ή απεγκατάσταση μιας επέκτασης τίθεται σε ισχύ μετά την επανεκκίνηση του { -app-name }.
settings-plugins-runtime-restart = Επανεκκίνηση τώρα
settings-plugins-uninstall = Απεγκατάσταση
settings-plugins-uninstall-cancel = Ακύρωση
settings-plugins-uninstall-confirm = Απεγκατάσταση του { $id }; Τα αρχεία του θα αφαιρεθούν από αυτή τη συσκευή.
settings-plugins-install-title = Εγκατάσταση επέκτασης
settings-plugins-install-description = Αφήστε εδώ ένα υπογεγραμμένο πακέτο επέκτασης ή επιλέξτε ένα αρχείο. Μια επέκταση μπορεί ό,τι μπορεί η { -app-name }, οπότε εγκαταστήστε μόνο πακέτα υπογεγραμμένα από υπογράφοντα που εμπιστεύεστε. Ενεργοποιείται αμέσως μετά την επιβεβαίωση.
settings-plugins-install-drop_hint = Αφήστε εδώ ένα πακέτο επέκτασης (.nshpkg)
settings-plugins-install-choose = Επιλογή πακέτου…
settings-plugins-install-filter = Πακέτο επέκτασης NSH (.nshpkg)
settings-plugins-install-confirm = Εγκατάσταση του { $name };
settings-plugins-install-confirm_detail = { $id }, έκδοση { $version } (έκδοση { $build }). Υπογεγραμμένο υπό την ρίζα { $signer }. Ενεργοποιείται αμέσως μετά την επιβεβαίωση.
settings-plugins-install = Εγκατάσταση
settings-plugins-runtime-dev_restart_hint = Επανεκκινήστε το { -app-name } χειροκίνητα για να εφαρμοστούν οι αλλαγές επεκτάσεων.
settings-plugins-restart-blocked_update = Περιμένετε να ολοκληρωθεί η ενημέρωση της εφαρμογής πριν από την επανεκκίνηση.
settings-plugins-state-uninstalling = Αφαίρεση κατά την επανεκκίνηση
settings-plugins-state-disabling = Απενεργοποίηση κατά την επανεκκίνηση
settings-plugins-state-updating = Ενημέρωση κατά την επανεκκίνηση
settings-plugins-install-too_large = Το επιλεγμένο αρχείο υπερβαίνει το όριο μεγέθους πακέτου των { $maxMb } MiB.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Η διαχείριση συσκευών βρίσκεται σε έκδοση beta και ο έλεγχος δέκτη, η βαθμονόμηση αισθητήρων και οι ενημερώσεις υλικολογισμικού βελτιώνονται ακόμη. Ελέγξτε την κατάσταση της συσκευής πριν από αναβάθμιση, επαναφορά ή κατάργηση σύζευξης.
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
devices-tracker-write-only-settings = Σύνθετες εντολές ανιχνευτή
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
devices-cal-accel-guide = Κράτησε τον ανιχνευτή ακίνητο σε 18 διαφορετικούς προσανατολισμούς με όποια σειρά θέλεις. Χρησιμοποίησε π.χ. τις 6 έδρες και τις 12 ακμές. Περίμενε να καταγραφεί κάθε θέση πριν την αλλάξεις.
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
devices-fw-reconcile-offline = Ο δέκτης εξακολουθεί να επανεκκινείται ή είναι αποσυνδεδεμένος. Περιμένετε λίγο και δοκιμάστε ξανά.
devices-fw-reconcile-same-build = Ο δέκτης είναι συνδεδεμένος με { $version }, που αντιστοιχεί στην προηγούμενη έκδοση. Αν εγκαταστήσατε ξανά το ίδιο υλικολογισμικό, η ενημέρωση έχει ήδη ολοκληρωθεί.
devices-fw-reconcile-same-build-generic = Ο δέκτης είναι συνδεδεμένος με την ίδια έκδοση υλικολογισμικού όπως πριν. Αν εγκαταστήσατε ξανά το ίδιο υλικολογισμικό, η ενημέρωση έχει ήδη ολοκληρωθεί.
devices-fw-reconcile-unconfirmed = Δεν ήταν ακόμη δυνατή η επιβεβαίωση της ενεργοποίησης. Ελέγξτε την έκδοση υλικολογισμικού του δέκτη παρακάτω ή δοκιμάστε ξανά.
devices-fw-reconcile-dismiss = Σήμανση ως ελεγμένο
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
devices-fw-usb-guide = Συνδέστε τη συσκευή μέσω USB. Για το UF2, ενεργοποιήστε τη λειτουργία ενημέρωσης υλικολογισμικού (DFU) και περιμένετε να εμφανιστεί η μονάδα δίσκου.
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
devices-fw-usb-opendfu = Για το OpenDFU, θέστε τον δέκτη σε λειτουργία DFU. Επιλέξτε το αρχείο .hex για τη σωστή πλακέτα και την αντίστοιχη θύρα USB.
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
devices-cal-3d-mag-legend = Πράσινο: καλύφθηκε · Κυανό: τρέχουσα κατεύθυνση και ίχνος · Γκρι: απομένει
devices-cal-3d-gyro-legend = X: κόκκινο · Y: πράσινο · Z: μπλε. Μόλις αρχίσεις να περιστρέφεις τον ανιχνευτή, ο τρισδιάστατος άξονας ευθυγραμμίζεται με τη φορά περιστροφής.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = Σε σύνδεση: { $online } · Επιλεγμένοι: { $selected }
devices-fw-select-all = Επιλογή όλων των συνδεδεμένων
devices-fw-clear-selection = Εκκαθάριση επιλογής
devices-fw-reading = Ανάγνωση πληροφοριών υλικολογισμικού…
devices-fw-unavailable = Δεν υπάρχουν διαθέσιμες πληροφορίες υλικολογισμικού
devices-fw-offline = Σε αναστολή / εκτός σύνδεσης
devices-fw-matched-label = Αντιστοιχίσεις
devices-fw-sleeping =
    { $count ->
    [one] Ένας ανιχνευτής βρίσκεται σε αναστολή. Αφυπνίστε τον για να εντοπιστεί αυτόματα για ασύρματη ενημέρωση.
    *[other] Ανιχνευτές σε αναστολή: { $count }. Αφυπνίστε τους για να εντοπιστούν αυτόματα για ασύρματη ενημέρωση.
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
devices-fw-usb-empty = Συνδέστε μια συσκευή USB σε λειτουργία UF2 ή OpenDFU.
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
devices-tab-active = { $label } · Σε εξέλιξη
devices-dismiss = Κλείσιμο
devices-row-more = Περισσότερες ενέργειες για { $name }
devices-pair-slots = Θέσεις σε χρήση: { $used } / { $max }
devices-channel-invalid-range = Εισαγάγετε έναν ακέραιο αριθμό από { $min } έως { $max }.
devices-channel-invalid-excluded = Ο δέκτης έχει αποκλείσει το κανάλι { $channel }.
devices-channel-filled = Το κανάλι { $channel } συμπληρώθηκε στο πεδίο. Εφαρμόστε την αλλαγή για να μεταβείτε σε αυτό το κανάλι.
devices-channel-clear-warning = Η ρύθμιση σταθερού καναλιού θα διαγραφεί και ο δέκτης θα επιστρέψει στην αυτόματη επιλογή ή στο προεπιλεγμένο κανάλι. Οι ανιχνευτές ενδέχεται να αποσυνδεθούν για λίγο και να συνδεθούν ξανά.
devices-fw-select-first = Επιλέξτε τουλάχιστον μία συσκευή στα αριστερά για να κατεβάσετε το υλικολογισμικό και να το αντιστοιχίσετε στις συμβατές συσκευές.
devices-fw-clear-finished = Αφαίρεση ολοκληρωμένων ενημερώσεων
devices-fw-active-title = Ενημερώσεις υλικολογισμικού σε εξέλιξη
devices-fw-group-trackers =
    { $count ->
    [one] { $count } ανιχνευτής
    *[other] { $count } ανιχνευτές
    }
devices-cal-batch-select-all = Επιλογή όλων
devices-cal-batch-clear = Αποεπιλογή όλων
devices-cal-batch-progress = Συσκευή { $current } από { $total }
devices-cal-manual-section = Χειροκίνητη ρύθμιση αποκλίσεων ευαισθησίας
devices-cal-mag-disabled-hint = Το μαγνητόμετρο είναι απενεργοποιημένο. Ενεργοποιήστε το πριν ξεκινήσετε τη βαθμονόμηση.
devices-cal-3d-idle = Δεν έχει ξεκινήσει · Ξεκινήστε τη βαθμονόμηση για να καταγραφεί η πρόοδος
devices-cal-3d-recording = Καταγραφή προόδου σε εξέλιξη
devices-cal-3d-done = Επιτεύχθηκε ο στόχος κάλυψης
devices-cal-phase-identify = Αναγνώριση ανιχνευτή…
devices-cal-phase-wait-still = Κρατήστε τον ανιχνευτή ακίνητο…
devices-cal-phase-retrim = Επανάληψη της λεπτής ρύθμισης του αισθητήρα…
devices-cal-phase-collect = Συλλογή δειγμάτων για τη βαθμονόμηση…
devices-cal-phase-wait-pose = Τοποθετήστε τον ανιχνευτή στη θέση { $pose } από τις 18 και κρατήστε τον ακίνητο
devices-cal-phase-capture-pose = Καταγραφή θέσης { $pose } από τις 18…
devices-cal-phase-pose-done = Καταγεγραμμένες θέσεις: { $count } από 18
devices-cal-phase-retry = Νέα προσπάθεια στο τρέχον βήμα βαθμονόμησης…
devices-cal-phase-wait-rotation = Αρχίστε να περιστρέφετε τον ανιχνευτή γύρω από τον επιλεγμένο άξονα
devices-cal-phase-record-rotation = Καταγραφή περιστροφής…
devices-cal-phase-fit = Υπολογισμός παραμέτρων βαθμονόμησης…
devices-cal-phase-freeze = Κλείδωμα μοντέλου βαθμονόμησης…
devices-cal-phase-validate = Επικύρωση βαθμονόμησης…
devices-cal-phase-probation = Έλεγχος σταθερότητας…
devices-cal-phase-apply-pending = Εφαρμογή βαθμονόμησης…
devices-cal-phase-confirm = Επιβεβαίωση βαθμονόμησης…
devices-cal-phase-storage = Αποθήκευση της βαθμονόμησης στη μνήμη flash…
devices-cal-phase-coverage = Μέτρηση κάλυψης μαγνητικού πεδίου…
devices-dev-hid-paused = Σε παύση
devices-dev-hid-clear = Εκκαθάριση λίστας
devices-dev-hid-reset-filters = Επαναφορά φίλτρων
devices-dev-hid-cat-pose = Στάση
devices-dev-hid-cat-info = Πληροφορίες
devices-dev-hid-cat-status = Κατάσταση
devices-dev-hid-cat-registration = Εγγραφή
devices-dev-hid-cat-command = Εντολή
devices-dev-hid-cat-commandAck = Επιβεβαίωση λήψης εντολής (ACK)
devices-dev-hid-cat-trackerEvent = Συμβάν ανιχνευτή
devices-dev-hid-cat-firmwareInfo = Πληροφορίες υλικολογισμικού
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Κονσόλα
devices-dev-hid-cat-other = Άλλο
devices-dev-raw-recording = Καταγραφή σε εξέλιξη
devices-dev-raw-copy-path = Αντιγραφή διαδρομής
devices-dev-raw-slot-paired = Θέση αρ. { $slot } · { $name }
devices-dev-vqf-unsaved = Αλλαγές που δεν έχουν εφαρμοστεί
devices-dev-vqf-discard = Απόρριψη αλλαγών
devices-dev-vqf-yaml-dirty-hint = Εφαρμόστε ή απορρίψτε τις εκκρεμείς αλλαγές πριν από την εισαγωγή ή εξαγωγή αρχείου YAML.
devices-dev-vqf-legend-lines = Γραμμές:
devices-dev-vqf-legend-bands = Σκιασμένες περιοχές:
devices-pair-full = Και οι { $max } θέσεις χρησιμοποιούνται. Καταργήστε τη σύζευξη ενός tracker για να ελευθερώσετε θέση.
devices-pair-identify-hint = Διακόψτε τη σύζευξη για να αναγνωρίσετε τους νέους trackers.
devices-channel-use-current = Εμφάνιση αναφερόμενου καναλιού
devices-cal-retry = Δοκιμή ξανά
devices-cal-mag-unconfirmed = Ο tracker δεν επιβεβαίωσε την αλλαγή του μαγνητόμετρου. Ελέγξτε τον διακόπτη και δοκιμάστε ξανά.
devices-fw-receiver-selected = Επιλέχθηκε δέκτης
devices-dev-raw-slot-offline = Θέση #{ $slot } · { $name } (εκτός σύνδεσης)
devices-dev-raw-disconnected = { $serial } αποσυνδέθηκε
devices-dev-raw-manual-slot = Χειροκίνητη θέση
devices-dev-vqf-replace = Η φόρτωση άλλης εγγραφής θα απορρίψει τις μη εφαρμοσμένες ρυθμίσεις VQF.
devices-dev-vqf-discard-load = Απόρριψη & φόρτωση
devices-fw-cancel-batch = Ακύρωση δέσμης
devices-pair-target-reached = Ο στόχος επιτεύχθηκε. Επιλέξτε «Διακοπή σύζευξης» για ολοκλήρωση.
devices-wifi-forget-warning = Η κατάργηση αυτής της συσκευής Wi-Fi αφαιρεί όλους τους αισθητήρες της και διαγράφει τις αποθηκευμένες αντιστοιχίσεις σώματος, τους προσανατολισμούς στερέωσης και τα ονόματά τους.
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

settings-plugins-device_action-unknown_actor = Μια επέκταση
settings-plugins-device_action-confirm_title = Να επιτραπεί η ενέργεια «{ $action }»;
settings-plugins-device_action-confirm_description = Το { $actor } θέλει να εκτελέσει «{ $action }» στο { $target }.
settings-plugins-device_action-confirm_allow = Αποδοχή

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
