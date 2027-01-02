# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = מתחבר לשרת
websocket-connection_lost = החיבור לשרת אבד. מנסה להתחבר מחדש
websocket-connection_lost-desc = נראה ששרת { -app-name } קרס. יש לבדוק את קובצי היומן ולהפעיל את התוכנה מחדש.
startup-port-in-use = יציאת הגששים תפוסה
startup-port-busy = יש לסגור את היישום שמשתמש ביציאה זו ולנסות שוב.
startup-slimevr-running = היישום SlimeVR Server משתמש ביציאה זו. סגירתו תפסיק את המעקב ב־SlimeVR.
startup-close-slimevr = סגירת SlimeVR Server וניסיון חוזר
startup-closing-slimevr = כעת מתבצעת סגירה של SlimeVR Server…
startup-close-slimevr-failed = לא ניתן לסגור את SlimeVR Server. יש לסגור אותו ידנית ולנסות שוב.
websocket-timedout = לא ניתן להתחבר לשרת
websocket-timedout-desc = נראה ששרת { -app-name } קרס או שחרג מזמן ההמתנה. יש לבדוק את קובצי היומן ולהפעיל את התוכנה מחדש.
websocket-report-question = עזרו לנו לתקן זאת על ידי שליחת דוח שגיאות.
websocket-report-send = שליחת דוח
websocket-report-sent = הדוח נשלח. תודה!
websocket-error-close = יציאה מ-{ -app-name }
websocket-error-logs = פתיחת תיקיית היומנים

## Update notification
version_update-title = גרסה חדשה זמינה: { $version }
version_update-description = לחיצה על "{ version_update-update }" תוריד עבורך את תוכנית ההתקנה של { -app-name }.
version_update-update = עדכון
version_update-close = סגור

## Tips
tips-find_tracker = לא בטוח איזה חיישן אתה מחזיק? נער את החיישן והתוכנה תסמן לך אותו.
tips-do_not_move_heels = אנא וודא שהעקבים שלך לא זזות בזמן הקלטה
tips-file_select = גררו ושחררו קבצים לשימוש, או <u>עיון</u>.
tips-failed_webgl = אתחול WebGL נכשל.

## Units
unit-meter = מטר
unit-foot = רגל
unit-inch = אינץ'
unit-cm = ס"מ

## Dropdown
dropdown_select-all = בחירת הכול
dropdown_unselect-all = ביטול בחירת הכול

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = הצגת סיסמה
input-password-hide = הסתרת סיסמה

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = ניקוי קובץ
file_input-clear_folder = ניקוי תיקייה

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = פתיחת תיעוד
titlebar-search = חיפוש
titlebar-settings = פתיחת הגדרות
titlebar-update = הורדת עדכון
titlebar-minimize = מזעור
titlebar-maximize = הגדלה
titlebar-close = סגור
titlebar-profiles = פרופילים
titlebar-profiles-tooltip = החלפת פרופילי הגדרות ומשתמש
titlebar-profiles-settings = הגדרות
titlebar-profiles-user = משתמש
titlebar-profiles-manage = ניהול פרופילים

## Body parts
body_part-NONE = לא שויך
body_part-HEAD = ראש
body_part-NECK = צוואר
body_part-RIGHT_SHOULDER = כתף ימין
body_part-RIGHT_UPPER_ARM = זרוע עליונה ימנית
body_part-RIGHT_LOWER_ARM = זרוע תחתונה ימנית
body_part-RIGHT_HAND = יד ימין
body_part-RIGHT_UPPER_LEG = ירך ימין
body_part-RIGHT_LOWER_LEG = קרסול ימין
body_part-RIGHT_FOOT = רגל ימין
body_part-UPPER_CHEST = חזה עליון
body_part-LOWER_CHEST = חזה תחתון
body_part-UPPER_WAIST = מותן עליונה
body_part-LOWER_WAIST = מותן תחתונה
body_part-HIP = ירך
body_part-LEFT_SHOULDER = כתף שמאל
body_part-LEFT_UPPER_ARM = זרוע עליונה שמאלית
body_part-LEFT_LOWER_ARM = זרוע תחתונה שמאלית
body_part-LEFT_HAND = יד שמאל
body_part-LEFT_UPPER_LEG = ירך שמאל
body_part-LEFT_LOWER_LEG = קרסול שמאל
body_part-LEFT_FOOT = רגל שמאל
body_part-LEFT_THUMB_METACARPAL = אגודל שמאל - עצם המסרק
body_part-LEFT_THUMB_PROXIMAL = אגודל שמאל - גליל מקורב
body_part-LEFT_THUMB_DISTAL = אגודל שמאל - גליל מרוחק
body_part-LEFT_INDEX_PROXIMAL = אצבע מורה שמאל - גליל מקורב
body_part-LEFT_INDEX_INTERMEDIATE = אצבע מורה שמאל - גליל אמצעי
body_part-LEFT_INDEX_DISTAL = אצבע מורה שמאל - גליל מרוחק
body_part-LEFT_MIDDLE_PROXIMAL = אמה שמאל - גליל מקורב
body_part-LEFT_MIDDLE_INTERMEDIATE = אמה שמאל - גליל אמצעי
body_part-LEFT_MIDDLE_DISTAL = אמה שמאל - גליל מרוחק
body_part-LEFT_RING_PROXIMAL = קמיצה שמאל - גליל מקורב
body_part-LEFT_RING_INTERMEDIATE = קמיצה שמאל - גליל אמצעי
body_part-LEFT_RING_DISTAL = קמיצה שמאל - גליל מרוחק
body_part-LEFT_LITTLE_PROXIMAL = זרת שמאל - גליל מקורב
body_part-LEFT_LITTLE_INTERMEDIATE = זרת שמאל - גליל אמצעי
body_part-LEFT_LITTLE_DISTAL = זרת שמאל - גליל מרוחק
body_part-RIGHT_THUMB_METACARPAL = אגודל ימין - עצם המסרק
body_part-RIGHT_THUMB_PROXIMAL = אגודל ימין - גליל מקורב
body_part-RIGHT_THUMB_DISTAL = אגודל ימין - גליל מרוחק
body_part-RIGHT_INDEX_PROXIMAL = אצבע מורה ימין - גליל מקורב
body_part-RIGHT_INDEX_INTERMEDIATE = אצבע מורה ימין - גליל אמצעי
body_part-RIGHT_INDEX_DISTAL = אצבע מורה ימין - גליל מרוחק
body_part-RIGHT_MIDDLE_PROXIMAL = אמה ימין - גליל מקורב
body_part-RIGHT_MIDDLE_INTERMEDIATE = אמה ימין - גליל אמצעי
body_part-RIGHT_MIDDLE_DISTAL = אמה ימין - גליל מרוחק
body_part-RIGHT_RING_PROXIMAL = קמיצה ימין - גליל מקורב
body_part-RIGHT_RING_INTERMEDIATE = קמיצה ימין - גליל אמצעי
body_part-RIGHT_RING_DISTAL = קמיצה ימין - גליל מרוחק
body_part-RIGHT_LITTLE_PROXIMAL = זרת ימין - גליל מקורב
body_part-RIGHT_LITTLE_INTERMEDIATE = זרת ימין - גליל אמצעי
body_part-RIGHT_LITTLE_DISTAL = זרת ימין - גליל מרוחק
body_part-LEFT_BIG_TOE = בוהן רגל שמאל
body_part-LEFT_INDEX_TOE = אצבע שנייה ברגל שמאל
body_part-LEFT_MIDDLE_TOE = אצבע אמצעית ברגל שמאל
body_part-LEFT_RING_TOE = אצבע רביעית ברגל שמאל
body_part-LEFT_LITTLE_TOE = זרת רגל שמאל
body_part-RIGHT_TOES = אצבעות רגל ימין
body_part-RIGHT_BIG_TOE = בוהן רגל ימין
body_part-RIGHT_INDEX_TOE = אצבע שנייה ברגל ימין
body_part-RIGHT_MIDDLE_TOE = אצבע אמצעית ברגל ימין
body_part-RIGHT_RING_TOE = אצבע רביעית ברגל ימין
body_part-RIGHT_LITTLE_TOE = זרת רגל ימין

## Proportions
skeleton_bone-NONE = לא נבחר
skeleton_bone-NECK = אורך צוואר
skeleton_bone-NECK-desc = זהו המרחק ממרכז הראש עד לבסיס הצוואר.
    כדי לכוונן אותו, הניעו את הראש מעלה ומטה כמו בהנהון או הטו את הראש
    שמאלה וימינה, ושנו את הערך עד שכל תנועה בגששים האחרים תהיה זניחה.
skeleton_bone-torso_group = אורך פלג הגוף העליון
skeleton_bone-torso_group-desc = זהו המרחק מבסיס הצוואר עד לאגן.
    כדי לכוונן אותו, שנו את הערך בעמידה זקופה עד שהאגן הווירטואלי יתיישר
    עם האגן האמיתי שלכם.
skeleton_bone-UPPER_CHEST = אורך החזה העליון
skeleton_bone-UPPER_CHEST-desc = זהו המרחק מבסיס הצוואר עד למרכז החזה.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-torso_group }" כראוי, ולאחר מכן שנו את הערך בתנוחות שונות
    (ישיבה, התכופפות, שכיבה וכו') עד שעמוד השדרה הווירטואלי יתאים לעמוד השדרה האמיתי שלכם.
skeleton_bone-LOWER_CHEST = אורך החזה התחתון
skeleton_bone-LOWER_CHEST-desc = זהו המרחק ממרכז החזה עד למרכז עמוד השדרה.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-torso_group }" כראוי, ולאחר מכן שנו את הערך בתנוחות שונות
    (ישיבה, התכופפות, שכיבה וכו') עד שעמוד השדרה הווירטואלי יתאים לעמוד השדרה האמיתי שלכם.
skeleton_bone-UPPER_WAIST = אורך המותן העליונה
skeleton_bone-UPPER_WAIST-desc = זהו המרחק ממרכז עמוד השדרה עד לנקודה מעט מעל הטבור.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-torso_group }" כראוי, ולאחר מכן שנו את הערך בתנוחות שונות
    (ישיבה, התכופפות, שכיבה וכו') עד שעמוד השדרה הווירטואלי יתאים לעמוד השדרה האמיתי שלכם.
skeleton_bone-LOWER_WAIST = אורך המותן התחתונה
skeleton_bone-LOWER_WAIST-desc = זהו המרחק מנקודה מעט מעל הטבור עד לנקודה מעט מתחתיו.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-torso_group }" כראוי, ולאחר מכן שנו את הערך בתנוחות שונות
    (ישיבה, התכופפות, שכיבה וכו') עד שעמוד השדרה הווירטואלי יתאים לעמוד השדרה האמיתי שלכם.
skeleton_bone-HIP = אורך הירך
skeleton_bone-HIP-desc = זהו המרחק מנקודה מעט מתחת לטבור עד לאגן.
    כדי לכוונן אותו, הגדירו תחילה את "{ skeleton_bone-torso_group }" כראוי, ולאחר מכן שנו אותו בתנוחות שונות
    (ישיבה, התכופפות, שכיבה וכו') עד שעמוד השדרה הווירטואלי יתאים לעמוד השדרה האמיתי שלכם.
skeleton_bone-HIPS_WIDTH = רוחב הירכיים
skeleton_bone-HIPS_WIDTH-desc = זהו המרחק בין נקודות ההתחלה של הרגליים.
    כדי לכוונן אותו, בצעו איפוס מלא כשהרגליים ישרות ושנו את הערך עד
    שהרגליים הווירטואליות יתיישרו אופקית עם הרגליים האמיתיות שלכם.
skeleton_bone-leg_group = אורך הרגל
skeleton_bone-leg_group-desc = זהו המרחק מהאגן עד לכפות הרגליים.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-torso_group }" כראוי, ולאחר מכן שנו את הערך
    עד שכפות הרגליים הווירטואליות יהיו באותו גובה כמו האמיתיות שלכם.
skeleton_bone-UPPER_LEG = אורך הרגל העליונה
skeleton_bone-UPPER_LEG-desc = זהו המרחק מהאגן עד לברכיים.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-leg_group }" כראוי, ולאחר מכן שנו את הערך
    עד שהברכיים הווירטואליות יהיו באותו גובה כמו האמיתיות שלכם.
skeleton_bone-LOWER_LEG = אורך רגל תחתון
skeleton_bone-LOWER_LEG-desc = זהו המרחק מהברכיים עד לקרסוליים.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-leg_group }" כראוי, ולאחר מכן שנו את הערך
    עד שהברכיים הווירטואליות יהיו באותו גובה כמו האמיתיות שלכם.
skeleton_bone-FOOT_DISTANCE = גובה הקרסול
skeleton_bone-FOOT_DISTANCE-desc = המרחק האנכי מציר הקרסול אל הרצפה.
skeleton_bone-FOOT_LENGTH = אורך כף הרגל
skeleton_bone-FOOT_LENGTH-desc = זהו המרחק מהקרסוליים עד לאצבעות הרגליים.
    כדי לכוונן אותו, עלו על קצות האצבעות ושנו את הערך עד שכפות הרגליים הווירטואליות יישארו במקום.
skeleton_bone-FOOT_SHIFT = היסט כף הרגל
skeleton_bone-FOOT_SHIFT-desc = ערך זה הוא המרחק האופקי מהברך עד לקרסול.
    הוא מזיז את נקודת העיגון של כפות הרגליים כדי להתאים לשלדי אווטאר שונים.
    כדי לכוונן אותו, הטו כף רגל אחת כלפי מטה לאחר כיול בתוך המשחק. אם הרגל יורדת כשאתם עושים זאת,
    הגדילו את הערך; אם הרגל עולה, הקטינו אותו. הקפידו לכייל מחדש לאחר שינוי הערך.
skeleton_bone-SHOULDERS_DISTANCE = מרחק כתפיים
skeleton_bone-SHOULDERS_DISTANCE-desc = זהו המרחק האנכי מבסיס הצוואר עד לכתפיים.
    כדי לכוונן אותו, הגדירו את "{ skeleton_bone-UPPER_ARM }" ל-0 ושנו את הערך עד שגששי המרפק הווירטואליים
    יתיישרו אנכית עם הכתפיים האמיתיות שלכם.
skeleton_bone-SHOULDERS_WIDTH = רוחב כתפיים
skeleton_bone-SHOULDERS_WIDTH-desc = זהו המרחק האופקי בין הכתפיים.
    כדי לכוונן אותו, הגדירו את "{ skeleton_bone-UPPER_ARM }" ל-0 ושנו את הערך עד שגששי המרפק הווירטואליים
    יתיישרו אופקית עם הכתפיים האמיתיות שלכם.
skeleton_bone-arm_group = אורך הזרוע
skeleton_bone-arm_group-desc = זהו המרחק מהכתפיים עד לשורשי כפות הידיים.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-SHOULDERS_DISTANCE }" כראוי, הגדירו את "{ skeleton_bone-HAND }"
    ל-0 ואז שנו את הערך עד שגששי הידיים יתיישרו עם שורשי כפות הידיים שלכם.
skeleton_bone-UPPER_ARM = אורך זרוע עליונה
skeleton_bone-UPPER_ARM-desc = זהו המרחק מהכתפיים עד למרפקים.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-arm_group }" כראוי, ולאחר מכן שנו את הערך עד
    שגששי המרפק יתיישרו עם המרפקים האמיתיים שלכם.
skeleton_bone-LOWER_ARM = אורך זרוע תחתונה
skeleton_bone-LOWER_ARM-desc = זהו המרחק מהמרפקים עד לשורשי כפות הידיים.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-arm_group }" כראוי, ולאחר מכן שנו את הערך עד
    שגששי המרפק יתיישרו עם המרפקים האמיתיים שלכם.
skeleton_bone-HAND = אורך כף היד
skeleton_bone-HAND-desc = זהו המרחק משורשי כפות הידיים עד לפרקי האצבעות.
    כדי לכוונן אותו, כווננו תחילה את "{ skeleton_bone-arm_group }" כראוי, ולאחר מכן שנו את הערך עד
    שגששי הידיים יתיישרו אנכית עם פרקי האצבעות שלכם.

## Tracker reset buttons
reset-reset_all = איפוס כל הפרופורציות
reset-reset_all_warning-reset = איפוס פרופורציות
reset-reset_all_warning-cancel = ביטול
reset-full = איפוס
reset-mounting = איפוס הרכבה
reset-mounting-feet = כיול כפות רגליים
reset-mounting-toes = כיול אצבעות רגליים
reset-mounting-fingers = כיול אצבעות ידיים
reset-yaw = איפוס ציר Yaw
reset-error-mounting-need_full_reset = נדרש איפוס מלא לפני כיול ההצמדה
reset-error-yaw-need_full_reset = נדרש איפוס מלא לפני איפוס ציר ה-Yaw
reset-error-need_positional_head = כיול בצעד דורש משקפי VR או גשש עם מעקב מיקום
reset-error-no_trackers = אין גשש זמין
reset-error-no_feet_tracker = לא הוקצה או לא זמין גשש לכף רגל

## Navigation bar
navbar-home = בית
navbar-devices = Devices
navbar-body_proportions = פרופורציות גוף
navbar-trackers_assign = שיוך חיישנים
navbar-mounting = כיול ההרכבה
navbar-onboarding = אשף ההגדרה
navbar-recordings = הקלטות
navbar-settings = הגדרות
navbar-connect_trackers = חיבור גששים

## Biovision hierarchy recording
bvh-start_recording = הקלטת BVH
bvh-stop_recording = שמירת הקלטת BVH
bvh-recording = מקליט...
bvh-open_error = לא ניתן לפתוח את קובץ ה־BVH. בדקו את הנתיב ואת הרשאות הכתיבה.
bvh-save_title = שמירת הקלטת BVH

## Motion recording and playback
motion-title = הקלטות תנועה
motion-record = התחלת הקלטה
motion-open = פתיחת הקלטה
motion-recent = הקלטות אחרונות
motion-forget = הסרת { $name } מרשימת ההקלטות האחרונות
motion-open-folder = פתיחת התיקייה המכילה את ההקלטה
motion-folder-error = לא ניתן היה לפתוח את התיקייה.
motion-open-error = לא ניתן היה לפתוח את { $name }.
motion-record-description = הקליטו נתוני גששים, שינויי הגדרות וכיולים.
motion-open-description = הפעילו קובץ ‎.dangofbt_rec ובדקו כל פעולה בנפרד.
motion-starting = ההקלטה מתחילה…
motion-recording = מקליט · { $time }
motion-saving = שומר את ההקלטה…
motion-saved = ההקלטה נשמרה · { $time }
motion-error = ההקלטה נכשלה · { $time }
motion-background = ההקלטה נמשכת גם בעמודים אחרים. אפשר לעצור ולשמור אותה בסרגל העליון.
motion-stop = עצירה ושמירה
motion-hide = חזרה למעקב
motion-review = צפייה בהקלטה
motion-info = גששים: { $count } · { $build } · { $platform }
motion-back = סגירת ההקלטה
motion-incomplete = ההקלטה נקטעה. רק החלק ששוחזר זמין לצפייה.
motion-offline = ניגון לא מקוון
motion-comparison = ההקלטה נוצרה בגרסה אחרת או בפלטפורמה אחרת. אפשר להשוות את התנועה, אך ייתכנו הבדלים קטנים.
motion-timeline = מיקום בהקלטה
motion-prev = הפריים הקודם
motion-next = הפריים הבא
motion-play = ניגון
motion-pause = השהיה
motion-rewind = { $seconds } שניות אחורה
motion-forward = { $seconds } שניות קדימה
motion-speed = מהירות
motion-events = אירועים
motion-inspect = בדיקה
motion-excerpt = קטע
motion-no-events = אין אירועים בהקלטה הזו.
motion-in = קביעת נקודת התחלה
motion-out = קביעת נקודת סיום
motion-export = שמירת הקטע בשם…
motion-exported = הקטע נשמר.

## Tracking pause
tracking-unpaused = השהיית מעקב
tracking-paused = חידוש מעקב

## Widget: Developer settings
widget-developer_mode = מצב מפתח
widget-developer_mode-high_contrast = ניגודיות גבוהה
widget-developer_mode-precise_rotation = סיבוב מדויק
widget-developer_mode-fast_data_feed = פיד נתונים מהיר
widget-developer_mode-raw_slime_rotation = סיבוב גולמי

## Widget: IMU Visualizer
widget-imu_visualizer = סיבוב
widget-imu_visualizer-preview = תצוגה מקדימה
widget-imu_visualizer-hide = הסתרה
widget-imu_visualizer-rotation_raw = סיבוב גולמי
widget-imu_visualizer-rotation_preview = תצוגה מקדימה
widget-imu_visualizer-acceleration = תאוצה
widget-imu_visualizer-position = מיקום
widget-imu_visualizer-continuous_calibration = כיול רציף

## Tracker status
tracker-status-none = אין סטטוס
tracker-status-busy = עסוק
tracker-status-error = שגיאה
tracker-status-disconnected = מנותק
tracker-status-occluded = מוסתר
tracker-status-ok = אוקיי
tracker-status-timed_out = פג זמן החיבור
tracker-status-sleeping = במצב שינה

## Tracker status columns
tracker-table-column-name = שם
tracker-table-column-type = סוג
tracker-table-column-battery = סוללה
tracker-table-column-ping = פינג
tracker-table-column-tps = TPS
tracker-table-column-temperature = טמפ' °C
tracker-table-column-linear-acceleration = תאוצה X/Y/Z
tracker-table-column-rotation = סיבוב X/Y/Z
tracker-table-column-position = מיקום X/Y/Z
tracker-table-column-continuous_calibration = כיול רציף
tracker-table-column-url = כתובת URL
tracker-table-column-pairing_id = מזהה צימוד

## Tracker rotation
tracker-rotation-front = קדימה
tracker-rotation-front_left = קדמי-שמאלי
tracker-rotation-front_right = קדמי-ימני
tracker-rotation-left = שמאל
tracker-rotation-right = ימין
tracker-rotation-back = אחורה
tracker-rotation-back_left = אחורי-שמאלי
tracker-rotation-back_right = אחורי-ימני
tracker-rotation-custom = מותאם אישית
tracker-rotation-mounting_reset = (באמצעות כיוון איפוס ההצמדה)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = יצרן
tracker-infos-display_name = שם תצוגה
tracker-infos-custom_name = שם מותאם אישית
tracker-infos-url = כתובת URL של הגשש
tracker-infos-hardware_identifier = מזהה חומרה
tracker-infos-mac_address = כתובת MAC
tracker-infos-imu = חיישן IMU
tracker-infos-board_type = לוח ראשי
tracker-infos-network_version = גרסת פרוטוקול
tracker-infos-pairing_id = מזהה צימוד
tracker-infos-magnetometer = מגנטומטר
tracker-infos-magnetometer-status-v1 =
    { $status ->
    *[NOT_SUPPORTED] לא נתמך
    [DISABLED] מושבת
    [ENABLED] מופעל
    }
tracker-infos-packet_loss = אובדן מנות
tracker-infos-packets_lost = מנות שאבדו
tracker-infos-packets_received = מנות שהתקבלו

## Tracker settings
tracker-settings-back = חזרה לרשימת הגששים
tracker-settings-title = הגדרות גשש
tracker-settings-assignment_section = שיוך
tracker-settings-assignment_section-description = לאיזה חלק בגוף החיישן משויך.
tracker-settings-mounting_section = מיקום הרכבה
tracker-settings-mounting_section-description = היכן הגשש מוצמד?
tracker-settings-mounting_section-edit = עריכת הרכבה
tracker-settings-use_mag = אפשר מגנטומטר בגשש זה

# Multiline!
tracker-settings-use_mag-description = האם גשש זה צריך להשתמש במגנטומטר שלו כדי להפחית סחיפה כאשר השימוש במגנטומטר מותר? <b>אין לכבות את הגשש בזמן החלפת הגדרה זו!</b>

    יש לאפשר תחילה שימוש במגנטומטר, <magSetting>לחצו כאן כדי לעבור להגדרה</magSetting>.
tracker-settings-use_mag-label = אפשר מגנטומטר

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = היסט עצם
tracker-settings-bone_offset_section-description = היסט העצם מגשש זה, במטרים.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = שם הגשש
tracker-settings-name_section-description = תן לו כינוי חמוד :)
tracker-settings-name_section-placeholder = רגל שמאלית של NightyBeast
tracker-settings-name_section-label = שם הגשש
tracker-settings-name_section-save_error = לא ניתן לשמור את שם הגשש.
tracker-settings-forget = שכח גשש
tracker-settings-forget-description = מנתק את הגשש ומסיר אותו מ-{ -app-name }, יחד עם ההגדרות השמורות שלו (איבר גוף, הצמדה, שם). אם הוא עדיין דולק, הוא יופיע תחת גששים חדשים בדף הבית כדי שתוכלו להוסיף אותו מחדש.
tracker-settings-forget-label = שכח גשש
tracker-settings-forget-modal-title = לשכוח את הגשש הזה?
tracker-settings-forget-modal-cancel = ביטול
tracker-settings-forget-modal-confirm = שכח גשש
tracker-settings-imu_graphs-title = נתוני גשש בזמן אמת
tracker-settings-imu_graphs-raw_accel = תאוצה גולמית
tracker-settings-imu_graphs-linear_accel = תאוצה לינארית
tracker-settings-imu_graphs-raw_rotation = סיבוב גולמי
tracker-settings-imu_graphs-rotation = סיבוב
tracker-settings-imu_graphs-live-pause = השהיית שידור חי
tracker-settings-imu_graphs-live-resume = חידוש שידור חי
tracker-settings-update-unavailable-v2 = לא נמצאו גרסאות
tracker-settings-update-incompatible = לא ניתן לעדכן. לוח או גרסת קושחה לא תואמים
tracker-settings-update-low-battery = לא ניתן לעדכן. הסוללה מתחת ל-50%
tracker-settings-update-up_to_date = מעודכן
tracker-settings-update-blocked = העדכון אינו זמין; אין גרסה אחרת זמינה.
tracker-settings-update = עדכן עכשיו
tracker-settings-update-title = גרסת קושחה
tracker-settings-current-version = נוכחית
tracker-settings-latest-version = עדכנית
tracker-settings-build-date = תאריך בנייה
tracker-settings-bootloader = טוען האתחול
device-firmware-target = לוח יעד
device-firmware-size = גודל הקושחה
device-firmware-ota = פרוטוקול OTA
device-firmware-flash-base = כתובת בסיס בזיכרון הבזק
device-firmware-refresh = רענון פרטי הקושחה
device-firmware-pending = מתבצע רענון…
device-firmware-success = הפרטים רועננו
device-firmware-failed = הרענון נכשל

## Dongle settings
dongle-infos-model = דגם
dongle-infos-hardware_revision = גרסת חומרה
dongle-status-connected = מחובר
dongle-status-disconnected = מנותק
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = חזרה לרשימת הגששים
dongle-settings-title = הגדרות דונגל
dongle-settings-name_section = שם הדונגל
dongle-settings-name_section-description = תנו לו כינוי חמוד :3
dongle-settings-name_section-placeholder = גאדג'ט ה-USB של Futura
dongle-settings-update = עדכן עכשיו
dongle-settings-update-title = גרסת קושחה
dongle-settings-paired_trackers = גששים מצומדים
dongle-settings-paired_trackers-empty = עדיין לא צומדו גששים לדונגל זה.
dongle-settings-pair = צימוד גשש
dongle-settings-forget_tracker = שכח
dongle-settings-forget_tracker_aria = שכח את { $name }
dongle-settings-telemetry-title = טלמטריה בזמן אמת
dongle-settings-telemetry-select_trackers = בחירת גששים
dongle-settings-telemetry-select_trackers-summary = { $count } מתוך { $total } גששים
dongle-settings-telemetry-show_min_max = מינימום/מקסימום
dongle-settings-telemetry-chart_rssi = עוצמת אות (RSSI) · dBm
dongle-settings-telemetry-chart_loss = אובדן חבילות · %
dongle-settings-telemetry-chart_gaps = אירועי פערי אובדן · פערי חבילות ביחס ל-TPS
dongle-settings-telemetry-footnote = אירועי פערי אובדן מסמנים אזורים שבהם עדכוני חבילות התעכבו ביחס לקצב ה-TPS של הגשש. סימונים כהים ורחבים יותר מציינים משכי ניתוק ארוכים יותר.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = השהה עדכון חי
dongle-settings-telemetry-live-resume = חדש עדכון חי

## Tracker part card info
tracker-part_card-unassigned = לא הוקצה

## Body assignment menu
body_assignment_menu = היכן תרצו למקם גשש זה?
body_assignment_menu-description = בחרו את המיקום שאליו תרצו לשייך גשש זה. לחלופין, תוכלו לבחור לנהל את כל הגששים בבת אחת במקום אחד אחד.
body_assignment_menu-manage_trackers = ניהול כל הגששים

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>אזהרה:</b> גשש לצוואר עלול להיות קטלני אם מהדקים אותו חזק מדי;
    הרצועה עלולה לחסום את זרימת הדם לראש!
tracker_selection_menu-neck_warning-done = אני מבין את הסיכונים
tracker_selection_menu-neck_warning-cancel = ביטול

## Mounting menu
mounting_selection_menu = לאיזה כיוון פונה גשש זה?
mounting_selection_menu-close = סגור

## Sidebar settings
settings-advanced_section = הגדרות מתקדמות
settings-sidebar-profiles = פרופילים
settings-profiles-settings = פרופילי הגדרות
settings-profiles-settings-description = התצורה שלך: גששים, פלטים, איפוסים, קיצורי מקשים וכל הגדרה אחרת. החלפה מחילה אותם מיד.
settings-profiles-user = פרופילי משתמש
settings-profiles-user-description = האדם הלובש את הגששים: גובה ופרופורציות גוף.
settings-profiles-new_settings = פרופיל חדש
settings-profiles-new_user = פרופיל חדש
settings-profiles-default_name = פרופיל { $n }
settings-profiles-start_from = התחל מ-
settings-profiles-start_from-defaults = ברירות מחדל
settings-profiles-start_from-copy = עותק של { $name }
settings-profiles-name = שם הפרופיל
settings-profiles-create = צור
settings-profiles-save = שמור
settings-profiles-cancel = ביטול
settings-profiles-rename = שנה שם
settings-profiles-duplicate = שכפל
settings-profiles-delete = מחק
settings-profiles-delete-active = בחרו פרופיל אחר כדי למחוק פרופיל זה
settings-profiles-delete_action = מחק
settings-profiles-delete_confirm = למחוק את "{ $name }"? לא ניתן לבטל פעולה זו.
settings-profiles-copy_name = { $name } עותק
settings-profiles-error-invalid_kind = סוג הפרופיל חסר.
settings-profiles-error-invalid_name = שמות יכולים להכיל אותיות, ספרות, רווחים, - ו-_ בלבד, עד 64 תווים.
settings-profiles-error-already_exists = כבר קיים פרופיל בשם זה.
settings-profiles-error-not_found = פרופיל זה אינו קיים יותר.
settings-profiles-error-is_active = לא ניתן למחוק את הפרופיל הנבחר. יש לבחור פרופיל אחר תחילה.
settings-sidebar-search = חיפוש הגדרות ודפים
settings-sidebar-search-empty = אין תוצאות התואמות לחיפוש שלך
settings-sidebar-search-hint = הקלידו כדי לחפש בכל ההגדרות והדפים
settings-sidebar-search-navigate = ניווט
settings-sidebar-search-open = פתיחה
settings-sidebar-search-close = סגירה
settings-search-section-page = דף
settings-search-manual_proportions = פרופורציות ידניות
settings-sidebar-general = כללי
settings-sidebar-outputs = פלטים
settings-sidebar-routing = ניתוב עצמות
settings-sidebar-driver = מנהל התקן SteamVR / Monado
settings-sidebar-resets = איפוסים
settings-sidebar-continuous_calibration = כיול רציף
settings-sidebar-tracking = מעקב
settings-sidebar-trackers = גששים
settings-sidebar-interface = ממשק
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = לכידת תנועה ו־VMC
settings-sidebar-utils = כלי שירות
settings-sidebar-serial = טרמינל סידרתי
settings-sidebar-logs = יומנים
settings-sidebar-appearance = מראה
settings-sidebar-home = מסך הבית
settings-sidebar-checklist = רשימת בדיקות מעקב
settings-sidebar-behavior = התנהגות
settings-sidebar-firmware-tool = כלי קושחה לבנייה עצמית (DIY)
settings-sidebar-vrc_warnings = אזהרות הגדרות VRChat
settings-sidebar-advanced = מתקדם

## Bone routing settings
settings-routing = ניתוב עצמות
settings-routing-description = בחרו מה כל פלט שולח.
    SteamVR/Monado, VRChat OSC ו-VMC יכולים לקבל כל אחד סט שונה של חלקי גוף.
settings-routing-mode = מצב ניתוב
settings-routing-automatic-label = ניתוב אוטומטי
settings-routing-automatic-description = שולח כל עצם לפלט המתאים ביותר כך ששום דבר לא יישלח פעמיים. כבו אפשרות זו כדי לבחור את הפלטים עבור כל עצם בעצמכם.
settings-routing-bone = עצם
settings-routing-cell-required = חובה עבור פלט זה
settings-routing-cell-unavailable = הפלט אינו זמין בפלטפורמה זו
settings-routing-cell-duplicate = העצם מנותבת למספר פלטים, מה שעלול להציג גששים כפולים ביישומים
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] מנותבת
    *[other] מנותבות
    } למספר פלטים ({ $outputs }), מה שעלול להציג גששים כפולים ביישומים.
settings-routing-outputs = פלטים
settings-routing-bones = עצמות
settings-routing-bones-description = כבו את הניתוב האוטומטי כדי לבחור את העצמות עבור כל פלט בעצמכם.
settings-routing-legend-sent = נשלח
settings-routing-legend-not_sent = נתמך, לא נשלח
settings-routing-legend-unsupported = לא נתמך
settings-routing-legend-editable = ניתן להחלפה
settings-routing-output-driver = מנהל התקן SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $routed } מתוך { $accepts } עצמות מנותבות
settings-routing-output-badge-sending = שולח
settings-routing-output-sending-description = מחובר ומקבל עצמות.
settings-routing-output-badge-stopped = לא פועל
settings-routing-output-stopped-description = מנהל ההתקן של SteamVR או Monado אינו מחובר.
settings-routing-output-badge-idle = בהמתנה
settings-routing-output-idle-description = מופעל, אך לא נמצאה נקודת קצה מרוחקת.
settings-routing-output-badge-off = כבוי
settings-routing-output-off-description = מושבת בהגדרות שלו.
settings-routing-output-badge-empty = לא נותב דבר
settings-routing-output-empty-description = מופעל, אך לא נותבו אליו עצמות.
settings-routing-output-badge-unavailable = לא זמין
settings-routing-output-unavailable-description = הפלט אינו זמין בפלטפורמה זו.
settings-routing-group-spine = עמוד שדרה ופלג גוף עליון
settings-routing-group-legs = רגליים
settings-routing-group-arms = זרועות
settings-routing-group-fingers = אצבעות
settings-routing-row-left_fingers = אצבעות יד שמאל
settings-routing-row-right_fingers = אצבעות יד ימין
settings-routing-group-toes = בהונות
settings-routing-row-left_toes = בהונות רגל שמאל
settings-routing-row-right_toes = בהונות רגל ימין
settings-routing-hands-warning = כשמחובר בקר תואם, { -app-name } מספק נתונים על מפרקי האצבעות שבמעקב. אם אין בקר, יד וירטואלית תופסת את מקומו.
settings-routing-hands-question = לנתב את נתוני היד הזו ל-SteamVR?
settings-routing-hands-warning-cancel = ביטול
settings-routing-hands-warning-done = נתב ידיים
settings-routing-skeletal_hands = למעקב אחר האצבעות, נתבו את נתוני היד ל-SteamVR. אמצעי השליטה בבקר תואם ממשיכים לפעול, והבקר מספק נתונים על המפרקים שאינם במעקב.
settings-routing-legs-foot_merge_note = בפלטים של גששים וירטואליים, גששי הקרסול (שוק) וכף הרגל משולבים לגשש רגל אחד לכל רגל, כך שייתכן שיישלחו פחות גששים וירטואליים ממספר הגששים שעליך. VMC ממשיך לשלוח את עצמות השוק והרגל בנפרד.
settings-routing-virtual_hand_suppressed-note = מעקב האצבעות נמשך גם במצב גיבוי למעקב אחר הבקר. ללא בקר, יד וירטואלית דורשת IMU על פרק כף היד וחיישן על אצבע של אותה יד.

## SteamVR / Monado output settings

settings-driver = מנהל התקן SteamVR / Monado
settings-driver-description = הגדרות עבור מנהל ההתקן של SlimeVR, המשמש את SteamVR ו-Monado כאחד.
settings-driver-output_group = פלט
settings-driver-data_group = נתונים שנשלחים
settings-driver-enable = הפעל
settings-driver-enable-description = שליחה וקבלה של הגששים שלכם אל SteamVR או Monado ומהם דרך מנהל ההתקן של SlimeVR. אם אפשרות זו כבויה, הם לא יוכלו להתחבר ל-{ -app-name } כלל.
settings-driver-status-title = מצב
settings-driver-status-connection = חיבור מנהל התקן
settings-driver-status-badge-connected = מחובר
settings-driver-status-badge-waiting = ממתין
settings-driver-status-badge-disabled = כבוי
settings-driver-status-badge-unavailable = לא זמין
settings-driver-status-badge-not_sending = לא נשלח
settings-driver-status-connection-connected = מנהל התקן מחובר ומקבל את הגששים שלכם.
settings-driver-status-connection-input_only = פלט הגששים הווירטואליים כבוי; קלט המשקפת והבקרים נשאר פעיל.
settings-driver-status-connection-no_trackers = מנהל התקן מחובר, אך לא נשלחים גששים וירטואליים.
settings-driver-status-connection-waiting = ממתין לחיבור של SteamVR או Monado דרך מנהל ההתקן של SlimeVR.
settings-driver-status-connection-disabled = כבוי, ולכן דבר לא יכול להתחבר.
settings-driver-status-connection-unavailable = פלט זה אינו קיים בפלטפורמה זו.
settings-driver-status-trackers = גששים וירטואליים
settings-driver-status-trackers-count =
    { $count ->
    [one] גשש וירטואלי אחד
    [two] שני גששים וירטואליים
    *[other] { $count } גששים וירטואליים
    }
settings-driver-status-trackers-off = שליחת גששים אל SteamVR כבויה. קלט המשקפת והבקרים נשאר פעיל.
settings-driver-status-trackers-empty-auto = אין כרגע גששים וירטואליים זמינים לשליחה אוטומטית. בדוק את שיוך הגששים ואת «ניתוב עצמות».
settings-driver-status-trackers-empty-manual = לא נשלחים כרגע גששים וירטואליים. בדוק את העצמות שנבחרו ב-«ניתוב עצמות» ואת הגדרות מעקב הידיים.
settings-driver-foot_merge_note = גששי הקרסול (שוק) וכף הרגל משולבים לגשש רגל אחד לכל רגל, כך ש-SteamVR / Monado עשויים להציג פחות גששים ממה שעליך.
settings-driver-bones = עצמות שנשלחות
settings-driver-bones-description = אילו עצמות פלט זה שולח מוגדר תחת ניתוב עצמות.
settings-driver-bones-link = פתח ניתוב עצמות
settings-driver-velocity = שלח מהירות
settings-driver-velocity-description = שליחת נתוני מהירות קווית וזוויתית למנהל ההתקן. מאפשר חיזוי תנוחת גששים ב-SteamVR/Monado ותאימות עם יישומים המצפים לנתונים אלו.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = גיבוי מעקב בקרים
settings-driver-controller_fallback-description = הנעת בקרי SteamVR באמצעות חיישני IMU מכוילים של הזרוע והיד כאשר המעקב האופטי של הבקר אובד או סוטה. דורש את מנהל ההתקן המובנה של { -app-name } ל-OpenVR.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = הפעלת גיבוי מעקב בקרים
settings-driver-controller_fallback-enable-description = דורש חיישני IMU מכוילים לזרוע עליונה, זרוע תחתונה ויד בכל יד נתמכת וכן משקפי 6DoF. בצע איפוס מלא בזמן שאתה אוחז בבקרים העוקבים כדי לצמד את ההיסט הקשיח.
settings-driver-controller_fallback-deadzone = אזור מת לתנוחה
settings-driver-controller_fallback-deadzone-description = סף המרחק בין מיקום ה-IMU למיקום הבקר לפני שהגיבוי נכנס לפעולה.
settings-driver-controller_fallback-interpolation = מעבר חלק
settings-driver-controller_fallback-interpolation-description = מיזוג חלק של מיקום הבקר וסיבובו בעת הכניסה והיציאה מהגיבוי בתוך טווח האינטרפולציה.
settings-driver-controller_fallback-interpolation_range = טווח אינטרפולציה
settings-driver-controller_fallback-interpolation_range-description = המרחק המרבי שעל פניו מוחל מיזוג המעבר. קפיצות גדולות יותר מערך זה עוברות מיידית.
steamvr-fingers-reconnect-left = כדי להפעיל מעקב אחר האצבעות, יש לכבות את הבקר השמאלי ולהדליק אותו שוב.
steamvr-fingers-reconnect-right = כדי להפעיל מעקב אחר האצבעות, יש לכבות את הבקר הימני ולהדליק אותו שוב.
steamvr-fingers-reconnect-both = כדי להפעיל מעקב אחר האצבעות, יש לכבות את שני הבקרים ולהדליק אותם שוב.
settings-driver-controller_fallback-left_hand = בקר שמאלי
settings-driver-controller_fallback-right_hand = בקר ימני
settings-driver-controller_fallback-virtual_hand_suppressed = המעקב הווירטואלי אחר פרק כף היד מושהה כדי למנוע כפילות. מעקב האצבעות עדיין זמין.
settings-driver-controller_fallback-hook-peer_unsupported = מנהל ההתקן המחובר אינו תומך בהרחבות גיבוי מעקב בקרים. עבור למנהל ההתקן המובנה של { -app-name } ל-OpenVR.
settings-driver-controller_fallback-hook-runtime_unsupported = יירוט תנוחת בקר אינו נתמך בארכיטקטורת פלטפורמה זו.
settings-driver-controller_fallback-hook-install_failed = לא ניתן להתקין את וו תנוחת הבקר של SteamVR בהפעלה זו.
settings-driver-controller_fallback-state-unavailable = לא זמין
settings-driver-controller_fallback-state-checking = בבדיקה
settings-driver-controller_fallback-state-needs_full_reset = נדרש איפוס מלא
settings-driver-controller_fallback-state-pairing = מתבצע צימוד
settings-driver-controller_fallback-state-armed = דרוך
settings-driver-controller_fallback-state-overriding = גיבוי פעיל
settings-driver-controller_fallback-state-recovering = מחזיר שליטה
settings-driver-controller_fallback-state-suspended = מושהה
settings-driver-controller_fallback-state_desc-unavailable = הגיבוי אינו פעיל עבור יד זו.
settings-driver-controller_fallback-state_desc-checking = מאמת את מערכת הצירים של הבקר מול SteamVR לפני דריכה.
settings-driver-controller_fallback-state_desc-needs_full_reset = בצע איפוס מלא בזמן שאתה אוחז בבקר העוקב כדי לצמד את ההיסט.
settings-driver-controller_fallback-state_desc-pairing = החזק יציב לרגע כדי לנעול את ההיסט בין הבקר ליד.
settings-driver-controller_fallback-state_desc-armed = מנטר את המעקב האופטי של הבקר; מוכן להשתלט במקרה של אובדן אות.
settings-driver-controller_fallback-state_desc-overriding = מניע את תנוחת הבקר מחיישני ה-IMU של הזרוע והיד שלך.
settings-driver-controller_fallback-state_desc-recovering = ממזג בצורה חלקה חזרה למעקב הבקר המקורי.
settings-driver-controller_fallback-state_desc-suspended = מושהה זמנית בזמן שהמעקב מושהה או שנתוני ה-IMU אינם עדכניים.
settings-driver-controller_fallback-availability-missing_hand_imu = הקצה חיישן IMU פיזי ליד זו.
settings-driver-controller_fallback-availability-missing_arm_imu = הקצה חיישני IMU פיזיים לזרוע עליונה ולזרוע תחתונה בצד זה.
settings-driver-controller_fallback-availability-needs_imu_calibration = השלם איפוס מלא כדי לכייל תחילה את חיישני ה-IMU של הזרוע והיד.
settings-driver-controller_fallback-availability-source_unavailable = חיישן IMU אחד או יותר של הזרוע או היד מנותק או לא זמין.
settings-driver-controller_fallback-availability-no_positional_head = ממתין למיקום חי ממשקפי 6DoF.
settings-driver-controller_fallback-availability-depends_on_controller = שרשרת הזרוע תלויה בבקר SteamVR; הקצה חיישני IMU פיזיים כדי למנוע לולאת משוב.
settings-driver-controller_fallback-availability-paused = המעקב מושהה כעת.
settings-driver-controller_fallback-availability-reset_in_progress = מתבצע איפוס.
settings-driver-controller_fallback-reason-tracking_lost = המעקב המקורי של הבקר אבד; מונע באמצעות חיישני IMU.
settings-driver-controller_fallback-reason-stalled = זרם תנוחת הבקר המקורי נתקע; מונע באמצעות חיישני IMU.
settings-driver-controller_fallback-reason-diverged = תנוחת הבקר סטתה מעבר לאזור המת; מונע באמצעות חיישני IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = הזז מעט את הבקר בטווח הראייה כדי לאשר שהמעקב האופטי חזר.
settings-driver-controller_fallback-reason-native_model_disagreement = הבקר המקורי נע בצורה חלקה אך אינו תואם לתנוחת ה-IMU; כייל מחדש באמצעות איפוס מלא.
settings-driver-controller_fallback-reason-transform_mismatch = הבדיקה העצמית של מסגרת הבקר לא תאמה לתנוחות הגולמיות של SteamVR; העקיפה הושבתה לבטיחות.
settings-driver-controller_fallback-reason-no_controller = לא זוהה בקר SteamVR מחובר עבור יד זו.
settings-driver-controller_fallback-reason-space_unknown = ממתין להתמרת מרחב המשחק בעמידה של SteamVR.
settings-driver-controller_fallback-reason-source_stale = זרם תנוחת ה-IMU של הזרוע/יד התיישן; השליטה הוחזרה למעקב המקורי.
settings-driver-controller_fallback-reason-budget_exhausted = תם הזמן המוקצב להסתרה קצרה. ממתינים לחידוש המעקב החי אחר הבקר.
settings-driver-controller_fallback-mode-two_imu_armed = חיישני ה־IMU בזרוע ובאמה מוכנים להמשיך את המעקב במקרה של הסתרה קצרה.
settings-driver-controller_fallback-mode-two_imu_overriding = חיישני ה־IMU בזרוע ובאמה מבצעים את המעקב בזמן ההסתרה הקצרה.

## Tracker mechanics
settings-general-mounting_method = שיטת כיול הצמדה
settings-general-mounting_method-pose_only = בשימוש רק עבור כיול הצמדה לפי תנוחה.
settings-general-mounting_method-description = באיזו שיטת כיול הצמדה להשתמש כדי לכייל את כיווני ההצמדה של הגששים.
settings-general-tracker_mechanics-filtering = סינון
settings-general-tracker_mechanics-filtering-smoothing-strength = עוצמת החלקה
settings-general-tracker_mechanics-filtering-smoothing-strength-description = מחליק את התנועה. הגדירו ל-0 כדי להשבית.
settings-general-tracker_mechanics-filtering-prediction-strength = עוצמת חיזוי
settings-general-tracker_mechanics-filtering-prediction-strength-description = מפצה על השהיה. הגדירו ל-0 כדי להשבית.
settings-general-fk_settings-reset_behaviour_group = התנהגות איפוס
settings-general-tracker_mechanics-yaw-reset-smooth-time = זמן החלקת איפוס סבסוב (Yaw)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = מחליק את סיבובי הגששים בעת ביצוע איפוס סבסוב (Yaw). 0s משבית החלקה.
settings-general-tracker_mechanics-save_mounting_reset = שמור כיול הצמדה אוטומטי
settings-general-tracker_mechanics-save_mounting_reset-description = שומר את כיול ההצמדה האוטומטי של הגששים בין הפעלות מחדש. שימושי
    כאשר לובשים חליפה שבה הגששים אינם זזים בין הפעלות. <b>לא מומלץ למשתמשים רגילים!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = איפוס Yaw אוטומטי בשכיבה
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = מיישר אוטומטית את הסבסוב האופקי באמצעות הצירים האורכיים של הראש והעצמות בשכיבה על הגב או על הצד.
    שמור על רגליים ישרות ועל סנטר ניטרלי בעת איפוס על הצד.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = ב‑iPad עם שבב מסדרת M, יש להפעיל את SlimeNRF בהגדרות ← כללי ← מנהלי התקנים.
hid-forward-title = מקלטים מרוחקים
hid-forward-description = קבלה או העברה של מקלטי SlimeNRF USB דרך הרשת.
hid-forward-host = קבלה
hid-forward-relay = העברה
hid-forward-host-help = אפשר להשתמש במקלטים שמחוברים למכשיר אחר. יש להתחיל בהאזנה ואז להתאים בין המכשירים.
hid-forward-relay-help = העברת מקלטי ה־USB למארח מהימן. למארח תהיה אפשרות לשלוט בהם ולעדכן את הקושחה שלהם.
hid-forward-name = שם המכשיר
hid-forward-port = יציאת UDP
hid-forward-port-error = יש להזין מספר יציאה בין 1 ל־65535.
hid-forward-target = כתובת מארח או קישור להתאמה
hid-forward-search = חיפוש מארחים
hid-forward-searching = מתבצע חיפוש מארחים ברשת…
hid-forward-verify = יש להשוות את הקודים בשני המכשירים. יש לאשר את ההתאמה רק אם הקודים זהים.
hid-forward-match = הקודים זהים
hid-forward-reject = דחייה
hid-forward-wait = בהמתנה למכשיר השני…
hid-forward-link-help = להתאמה ידנית יש להשתמש בכתובת הזו או לשלוח קישור חד־פעמי באופן פרטי. קישור חדש מבטל את הקודם.
hid-forward-copy = העתקת קישור להתאמה
hid-forward-cancel-link = ביטול הקישור
hid-forward-trusted = מכשירים מהימנים
hid-forward-forget = לשכוח את ״{ $name }״?
hid-forward-remote = מרוחק
hid-forward-network = אובדן ברשת { $loss }
hid-forward-radio = אובדן ברדיו { $loss }
hid-forward-jitter = תנודת השהיה { $time }
hid-forward-redundancy = יתירות { $mode }
hid-forward-permission = גישה לרשת המקומית
hid-forward-permission-help = יש לאפשר גישה כדי למצוא מכשירים ולהתחבר למארח ברשת שלך.
hid-forward-allow = מתן גישה
hid-forward-awake = השארת המסך דולק בזמן ההעברה
hid-forward-awake-help = מצב Wi-Fi עם השהיה נמוכה פועל רק כשהיישום בחזית והמסך דולק.
hid-forward-active = התקני מעקב פעילים ומקלטים מועברים · { $count }
hid-forward-invalid-target = יש להזין כתובת מארח ויציאה תקינות או קישור לצימוד.
hid-forward-denied = הצימוד נדחה או שתוקפו פג. יש להתחיל מחדש בשני המכשירים.
hid-forward-pin-changed = זהות המארח השתנתה. יש לאמת את המכשיר לפני מחיקת הזהות השמורה.
hid-forward-interfaces = ממשקים זמינים
hid-forward-redundancy-mode = יתירות תנועה
hid-forward-redundancy-mode-help = מצב אוטומטי מפעיל העתקי מנות רק כשמתגלה אובדן ברשת. ניתן לאלץ רמה קבועה עבור Wi-Fi רועש או לבדיקות.
hid-forward-redundancy-auto = אוטומטי
hid-forward-redundancy-off = כבוי
hid-forward-redundancy-copy1 = אלץ Copy-1
hid-forward-redundancy-copy2 = אלץ Copy-2
hid-forward-battery = שימוש בסוללה ברקע
hid-forward-battery-restricted = ממוטב
hid-forward-battery-unrestricted = ללא הגבלה
hid-forward-battery-restricted-help = מיטוב סוללה עלול להשהות או לנתק את ההעברה כשהמסך נכבה. אפשרו פעילות רקע ללא הגבלה להעברה יציבה כשהמסך כבוי.
hid-forward-battery-unrestricted-help = פעילות רקע ללא הגבלה מופעלת. חלק מהמכשירים עדיין עשויים להגביל השהיית Wi-Fi או אספקת חשמל ב-USB כשהמסך כבוי.
hid-forward-battery-allow = אפשר ללא הגבלה
hid-forward-service-inactive = שירות המעקב הקדמי של Android אינו פועל. פתחו את האפליקציה מחדש או אשרו התראות ופעילות ברקע בהגדרות המערכת.
settings-general-tracker_mechanics-magnetometer_group = מגנטומטר · גששי Wi-Fi
settings-general-tracker_mechanics-connection_group = חיבור
settings-general-tracker_mechanics-use_mag_on_all_trackers = השתמש במגנטומטר בכל גששי ה-IMU התומכים בכך
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = משתמש במגנטומטר בכל הגששים שברשותם קושחה תואמת, ומפחית סחיפה בסביבות מגנטיות יציבות.
    ניתן להשבית לכל גשש בנפרד בהגדרות הגשש. <b>נא לא לכבות אף אחד מהגששים בזמן החלפת הגדרה זו!</b>
settings-general-tracker_mechanics-trackers_over_usb = גששים דרך USB
settings-general-tracker_mechanics-trackers_over_usb-description = מאפשר קבלת נתוני גשש HID דרך USB. ודאו ש<b>חיבור דרך HID</b> מופעל בגששים המחוברים!
settings-general-tracker_mechanics-timeout_delay = השהיית פסק זמן
settings-general-tracker_mechanics-timeout_delay-description = כמה זמן עד שגשש יסומן כ-'{ tracker-status-disconnected }' כאשר החיבור אובד.
settings-continuous_calibration-description = כל גשש בעל 6 צירים מתקן את סחיפת הסבסוב שלו במנוחה. בזמן תנועה, הכיול נעזר בתנועת המפרקים ובהזזת הגו. סיבובים מהירים וזעזועים משהים את תיקוני הרגליים. גששים שמשתמשים במגנטומטר או בייחוס אופטי שומרים על הכיוון שלהם.
settings-continuous_calibration-enabled-label = הפעל כיול רציף
settings-continuous_calibration-enabled-label-description = הפעל או כבה ייצוב אוטומטי של סחיפת הסבסוב בכל גששי ה-IMU העצמאיים בעלי 6 צירים. כיבוי מוחק את תיקוני הכיוון שנלמדו.
settings-continuous_calibration-status_group = מצב
settings-continuous_calibration-status-correction = תיקון
settings-continuous_calibration-status-position = מנח נוכחי שזוהה
settings-continuous_calibration-position-unknown = לא זוהה
settings-continuous_calibration-position-standing = עמידה
settings-continuous_calibration-position-sitting = ישיבה
settings-continuous_calibration-position-flat = על הרצפה
settings-continuous_calibration-position-kneeling = כריעה
settings-continuous_calibration-trackers-missing = אין גשש עבור: { $parts }.
settings-continuous_calibration-status-badge-disabled = כבוי
settings-continuous_calibration-status-badge-correcting = פעיל
settings-continuous_calibration-status-badge-not_correcting = לא מתקן
settings-continuous_calibration-status-text-disabled = הפעל כיול רציף כדי לייצב אוטומטית את סחיפת הסבסוב של גששי IMU בעלי 6 צירים.
settings-continuous_calibration-status-text-correcting = הכיול שומר על התיקון האחרון כאשר התנועה מקשה על מדידת הסחיפה.
settings-continuous_calibration-trackers_group = עוקבים פעילים
settings-continuous_calibration-tracker-tracking = במעקב
settings-continuous_calibration-tracker-bypass-mag = מגנטומטר
settings-continuous_calibration-tracker-bypass-ref = ייחוס אופטי
settings-continuous_calibration-tracker-none = עדיין לא מחוברים עוקבים משויכים.
settings-continuous_calibration-tracker-sigma = אי-ודאות ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = התקנה ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = גששים בתנועה אינם מתוקנים בתנוחה זו.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = מוכן
settings-continuous_calibration-status-badge-pose-not_recorded = לא הוקלט
settings-continuous_calibration-status-badge-pose-disabled = כבוי
settings-continuous_calibration-status-badge-pose-unknown = לא מזוהה
settings-continuous_calibration-status-pose-ready = ניתן לתקן גששים בתנועה באמצעות תנוחה זו.
settings-continuous_calibration-status-pose-not_recorded = הקלט תנוחה זו כדי שניתן יהיה לתקן בה גששים בתנועה.
settings-continuous_calibration-status-pose-disabled = תנוחה זו כבויה, לכן גששים בתנועה אינם מתוקנים בה.
settings-continuous_calibration-status-pose-unknown = המנח שלך אינו תואם לאף תנוחה, לכן גששים בתנועה אינם מתוקנים.
settings-continuous_calibration-status-largest_correction = התיקון הגדול ביותר
settings-continuous_calibration-status-largest_correction-part = { $part }, מאז האיפוס האחרון שלך.
settings-continuous_calibration-status-largest_correction-none = לא תוקן אף גשש מאז האיפוס האחרון שלך.
settings-continuous_calibration-status-largest_correction-off = לא מתבצעים תיקונים כשהכיול הרציף כבוי.
settings-continuous_calibration-poses_group = תנוחות מנוחה
settings-continuous_calibration-poses_group-description = Stay Aligned צריך לדעת כיצד הרגליים שלך מונחות בכל תנוחה שבה אתה משחק. הקלט את התנוחות שבהן אתה משתמש. נעשה שימוש ברגליים ובפלג הגוף העליון בלבד; הזרועות והידיים יכולות להיות בכל מקום.
settings-continuous_calibration-pose-standing = עמידה
settings-continuous_calibration-pose-standing-description = עמוד בנינוחות כשהרגליים בעמידה הטבעית שלהן.
settings-continuous_calibration-pose-sitting = ישיבה על כיסא
settings-continuous_calibration-pose-sitting-description = שב בנינוחות על כיסא, כשכפות הרגליים נוגעות ברצפה.
settings-continuous_calibration-pose-flat = ישיבה על הרצפה או שכיבה על הגב
settings-continuous_calibration-pose-flat-description = שב בנינוחות על הרצפה כשהרגליים פשוטות לפניך.
settings-continuous_calibration-badge-recorded = הוקלט
settings-continuous_calibration-badge-not_recorded = לא הוקלט
settings-continuous_calibration-badge-default = ברירת מחדל
settings-continuous_calibration-record = הקלט
settings-continuous_calibration-record_again = הקלט שוב
settings-continuous_calibration-toggle-record_first = הקלט תנוחה זו תחילה
settings-continuous_calibration-debug-label = ניפוי שגיאות
settings-continuous_calibration-debug-description = נא לצרף את ההגדרות שלך בעת דיווח על בעיות בכיול הרציף.
settings-continuous_calibration-debug-copy-label = העתק הגדרות ללוח
settings-continuous_calibration-debug-copy-short = העתק

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = ביטול
settings-continuous_calibration-recorder-step-trackers = גששים
settings-continuous_calibration-recorder-step-full_reset = איפוס מלא
settings-continuous_calibration-recorder-step-mounting = כיול הרכבה
settings-continuous_calibration-recorder-step-feet_mounting = כיול כפות רגליים
settings-continuous_calibration-recorder-step-record = הקלטת תנוחה
settings-continuous_calibration-recorder-trackers-intro = Stay Aligned דורש גשש חזה, מותניים או אגן, ובנוסף גששים לשתי הירכיים ולשני הקרסוליים.
settings-continuous_calibration-recorder-trackers-assign = שייך גששים
settings-continuous_calibration-recorder-full_reset-intro = תנוחות נמדדות מגששים מכוילים, לכן הגששים שלך זקוקים לאיפוס מלא תחילה.
settings-continuous_calibration-recorder-mounting-intro = כיווני הרגליים שלך נמדדים לפי אופן הרכבת הגששים, לכן יש לכייל אותם תחילה.
settings-continuous_calibration-recorder-feet_mounting-intro = זוויות כפות הרגליים שלך נמדדות לפי אופן הרכבת גששי כפות הרגליים, ולכפות הרגליים יש כיול משלהן.
settings-continuous_calibration-recorder-arms = הזרועות והידיים יכולות להיות בכל מקום.
settings-continuous_calibration-recorder-record-step-0 = 1. לחץ על "התחל", ולאחר מכן היכנס לתנוחה.
settings-continuous_calibration-recorder-record-step-1 = 2. הישאר ללא תנועה. התנוחה נשמרת ברגע שכל הגששים שלך יציבים.
settings-continuous_calibration-recorder-start = התחל
settings-continuous_calibration-recorder-start_over = התחל מחדש
settings-continuous_calibration-recorder-try_again = נסה שוב
settings-continuous_calibration-recorder-redo_preparation = בצע הכנה מחדש
settings-continuous_calibration-recorder-live-hold = החזק את התנוחה ושמור על הגששים ללא תנועה.
settings-continuous_calibration-recorder-live-wrong_pose = תנוחה שגויה.
settings-continuous_calibration-recorder-live-detected = זוהה: { $position }.
settings-continuous_calibration-recorder-live-not_still = חלק מהגששים לא נשארו ללא תנועה.
settings-continuous_calibration-recorder-live-missing = חלק מהגששים חסרים.
settings-continuous_calibration-recorder-live-not_calibrated = הגששים שלך זקוקים לאיפוס תחילה.
settings-continuous_calibration-recorder-part-upper_body = פלג גוף עליון
settings-continuous_calibration-recorder-state-still = ללא תנועה
settings-continuous_calibration-recorder-state-moving = בתנועה

## Keybinds Page
settings-keybinds-description = שנה קיצורי מקשים עבור פעולות שונות
keybind_config-keybind_name = קיצור מקשים
keybind_config-keybind_value = צירוף מקשים
keybind_config-keybind_delay = השהיה (שניות)
settings-keybinds_full-reset = איפוס מלא
settings-keybinds_yaw-reset = איפוס סבסוב
settings-keybinds_mounting-reset = איפוס הרכבה
settings-keybinds_feet-mounting-reset = איפוס הרכבת כפות רגליים
settings-keybinds_pause-tracking = השהה מעקב
settings-keybinds_reset-all-button = אפס הכול
settings-keybinds-system-managed-description = סביבת העבודה שלך מנהלת קיצורי דרך גלובליים בעצמה, ולכן יש לשנות אותם בהגדרות המערכת.
settings-keybinds-open-system-settings-button = פתח הגדרות מערכת
settings-keybinds-system-managed-hint = מוגדר בהגדרות המערכת
settings-keybinds-unsupported-description = קיצורי מקשים גלובליים אינם נתמכים בפלטפורמה זו.
settings-sidebar-keybinds = קיצורי מקשים
settings-keybinds-recorder-modal-title = הקצה קיצור מקשים עבור
settings-keybinds-recorder-modal-unbind-button = בטל שיוך
settings-keybinds-recorder-modal-done-button = סיום
settings-keybinds-recorder-modal-cancel-button = ביטול
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = כבר בשימוש על ידי { $name }
settings-keybinds-click-to-record = לחץ להקלטת קיצור
settings-keybinds-change-shortcut = לחץ לשינוי קיצור
settings-keybinds-reset-single = אפס קיצור מקשים לברירת מחדל
settings-reset-single = אפס הגדרה זו לברירת המחדל
settings-keybinds-recorder-hint-recording = החזק את המקשים הרצויים ואז שחרר אותם
settings-keybinds-error-unsupported-key = לא ניתן להשתמש במקש זה בקיצור דרך
settings-keybinds-error-add-modifier = החזק Ctrl, Alt או Super יחד עם מקש זה

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = מניעת חדירה לרצפה

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = תיקון החלקה
settings-general-fk_settings-leg_tweak-toe_snap = הצמדת בהונות
settings-general-fk_settings-leg_tweak-foot_plant = הצמדת כפות רגליים
settings-general-fk_settings-leg_tweak-skating_correction-amount = עוצמת תיקון החלקה
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = ערך גבוה יותר יגרום לתיקון אגרסיבי יותר על חשבון הדיוק במהלך תנועות מסוימות.
settings-general-fk_settings-leg_tweak-skating_correction-description = מתקן החלקה של כפות הרגליים, אך עלול להפחית את הדיוק במהלך תנועות מסוימות.
settings-general-fk_settings-leg_tweak-floor_clip-description = מונע מכפות הרגליים לחדור דרך הרצפה על ידי הזזתן כלפי מעלה כאשר הדבר קורה.
settings-general-fk_settings-leg_tweak-toe_snap-description = כאשר לא משתמשים בגששי כפות רגליים, משער את סיבוב כפות הרגליים בעת עלייה על קצות האצבעות.
settings-general-fk_settings-leg_tweak-foot_plant-description = כאשר לא משתמשים בגששי כפות רגליים, שומר על כפות הרגליים מקבילות לקרקע כשהן נוגעות בה.
settings-general-fk_settings-leg_fk = מעקב רגליים
settings-general-fk_settings-knee_separation = זווית פישוק הברכיים
settings-general-fk_settings-knee_separation-description = ערכים חיוביים מרחיקים את הברכיים זו מזו וערכים שליליים מקרבים אותן. הזווית חלה על כל ירך בנפרד.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = אלץ כיול הרכבת כפות רגליים
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = אלץ כיול הרכבת כפות רגליים במהלך כיול הרכבת הגוף.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = זווית פתיחת כפות הרגליים בכיול תנוחה
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = זווית הפניית כפות הרגליים החוצה המונחת בזמן כיול הרכבה בתנוחה. ברירת המחדל היא 0 מעלות.
settings-general-fk_settings-constraints_group = מגבלות
settings-general-fk_settings-enforce_joint_constraints = גבולות שלד
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = מונע ממפרקים להסתובב מעבר למגבלה שלהם
settings-general-fk_settings-position_group = מעקב מיקום
settings-general-fk_settings-ik = נתוני מיקום
settings-general-fk_settings-ik-use_position-description = משתמש בנתוני מיקום מגששים המספקים אותם עבור IK. בעת הפעלת אפשרות זו, הקפד לבצע איפוס מלא וכיול מחדש במשחק.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = איפוס מנח HMD
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = אפס את הסיבוב האנכי של משקפי VR בעת ביצוע איפוס מלא. שימושי בעת ענידה על המצח עבור VTubing או לכידת תנועה. אין להפעיל עבור VR.
settings-general-fk_settings-arms_mounting_reset_mode = מצב איפוס הרכבת זרועות
settings-general-fk_settings-arms_mounting_reset_mode-description = שנה את תנוחת הזרועות הצפויה בעת איפוס הרכבה.
settings-general-fk_settings-arms_mounting_reset_mode-back = אחורה
settings-general-fk_settings-arms_mounting_reset_mode-back-description = מצפה שהזרועות העליונות יהיו מופנות אחורה והאמות קדימה. מומלץ עבור VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = תנוחת T
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = מצפה שהזרועות יהיו מורמות לצדדים.
settings-general-fk_settings-arms_mounting_reset_mode-forward = קדימה
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = מצפה שהזרועות יהיו מורמות קדימה. מומלץ עבור VTubing.
settings-general-fk_settings-skeleton_settings-ratios = יחסי שלד
settings-general-fk_settings-skeleton_settings-ratios-description = התאם את התנהגות השלד. ייתכן שתצטרך לכוונן את הפרופורציות שלך לאחר שינוי הגדרות אלה.
settings-general-fk_settings-skeleton_settings-spine_curvature = עקמומיות עמוד השדרה
settings-general-fk_settings-skeleton_settings-spine_curvature-description = עד כמה עמוד השדרה מתכופף בעת התכופפות במקום להישאר ישר. השתמש בערך נמוך לתנועות קשיחות יותר או בערך גבוה לתנועות גמישות יותר.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = הערכת גששי עמוד שדרה חסרים מלמעלה למטה
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = עבור גששי עמוד שדרה חסרים, באיזו מידה להסתמך על הגששים התחתונים במקום על העליונים. השתמש בערך נמוך לבידוד אגן טוב יותר או בערך גבוה להגברת היציבות בשכיבה.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = התאמת פיתול הירכיים לפי השוקיים
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = באיזו מידה הפיתול של הירכיים עוקב אחר השוקיים. השתמש בערך נמוך עבור לכידת תנועה או בערך גבוה עבור VR.
settings-general-fk_settings-knee_alignment = פיצוי יישור שוק
settings-general-fk_settings-knee_alignment-description = מפצה על הטיית שוק בוולגוס או בוורוס בנפרד לעמידה ולברכיים כפופות ב-90°. ערכים חיוביים מטים את הקרסוליים החוצה, ושליליים פנימה.
settings-general-fk_settings-knee_alignment-standing_left = שוק שמאל (בעמידה)
settings-general-fk_settings-knee_alignment-standing_left-description = היסט גלגול החוצה (+) או פנימה (-) של השוק השמאלית בעמידה ישרה.
settings-general-fk_settings-knee_alignment-standing_right = שוק ימין (בעמידה)
settings-general-fk_settings-knee_alignment-standing_right-description = היסט גלגול החוצה (+) או פנימה (-) של השוק הימנית בעמידה ישרה.
settings-general-fk_settings-knee_alignment-bent_left = שוק שמאל (כפופה ב-90°)
settings-general-fk_settings-knee_alignment-bent_left-description = הטיית השוק השמאלית החוצה (+) או פנימה (-) כשהברך כפופה ב-90° (כגון בישיבה).
settings-general-fk_settings-knee_alignment-bent_right = שוק ימין (כפופה ב-90°)
settings-general-fk_settings-knee_alignment-bent_right-description = הטיית השוק הימנית החוצה (+) או פנימה (-) כשהברך כפופה ב-90° (כגון בישיבה).
settings-general-fk_settings-self_localization-title = מצב לכידת תנועה
settings-general-fk_settings-self_localization-description = בהיעדר נתוני מיקום הראש, המצב הזה מעריך את השינוי במיקום הגוף. למיקום הראש שנמדד יש עדיפות. אפשר להשתמש ב־BVH וב־VMC גם בלי להפעיל מצב זה.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = פעולות גשש
settings-general-gesture_control-description = מאפשר להפעיל איפוסים על ידי הקשה חוזרת על גשש או לחיצה על הכפתור שלו.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] הקשה אחת
    *[other] { $amount } הקשות
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] גשש אחד
    *[other] { $amount } גששים
    }
settings-general-gesture_control-BUTTON = כפתור
settings-general-gesture_control-TAP = הקשה
settings-general-gesture_control-BOTH = שניהם
settings-general-gesture_control-column-action = פעולה
settings-general-gesture_control-column-tracker = גשש
settings-general-gesture_control-column-method = שיטה
settings-general-gesture_control-column-taps = הקשות
settings-general-gesture_control-column-delay = השהיה
settings-general-gesture_control-yawReset-name = איפוס סבסוב
settings-general-gesture_control-fullReset-name = איפוס מלא
settings-general-gesture_control-mountingReset-name = כיול הרכבה

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = מספר גששים מעל סף ההקשה
settings-general-gesture_control-numberTrackersOverThreshold-description = הגדל ערך זה אם זיהוי ההקשה אינו פועל. אל תגדיל אותו מעבר לנדרש כדי למנוע זיהויי שווא.

## Appearance settings
settings-interface-appearance = מראה
settings-interface-appearance-text_group = טקסט
settings-interface-appearance-language_group = שפה
settings-utils-advanced-developer_group = מפתח
settings-general-interface-dev_mode = מצב מפתח
settings-general-interface-dev_mode-description = This mode can be useful if you need in-depth data or need to interact with connected trackers on a more advanced level.
settings-general-interface-theme = ערכת צבעים
settings-general-interface-theme-description = הצבעים המשמשים בכל הממשק.
settings-general-interface-lang = בחר שפה
settings-general-interface-lang-description = שנה את שפת ברירת המחדל.
settings-general-interface-lang-placeholder = בחר את השפה לשימוש

# Keep the font name untranslated
settings-interface-appearance-font = גופן ממשק
settings-interface-appearance-font-description = פעולה זו משנה את הגופן המשמש את הממשק.
settings-interface-appearance-font-placeholder = גופן ברירת מחדל
settings-interface-appearance-font-os_font = גופן מערכת ההפעלה
settings-interface-appearance-font-dangofbt_font = גופן ברירת מחדל
settings-interface-appearance-font_size = קנה מידה בסיסי של גופן
settings-interface-appearance-font_size-description = פעולה זו משפיעה על גודל הגופן של כל הממשק מלבד חלונית הגדרות זו.

## Notification settings
settings-general-interface-feedback_sound = צליל משוב
settings-general-interface-feedback_sound-description = אפשרות זו משמיעה צליל בעת הפעלת איפוס.
settings-general-interface-feedback_sound-volume = עוצמת צליל משוב
settings-general-interface-feedback_sound-volume-description = כמה חזק נשמע צליל האיפוס.
settings-general-interface-connected_trackers_warning = אזהרת גששים מחוברים
settings-general-interface-connected_trackers_warning-description = אפשרות זו תציג חלון קופץ בכל פעם שתנסו לצאת מ-{ -app-name } כשגשש אחד או יותר עדיין מחוברים. היא מזכירה לכם לכבות את הגששים בסיום השימוש כדי לחסוך בסוללה.

## Behavior settings
settings-interface-behavior = התנהגות
settings-interface-notifications = התראות
settings-interface-behavior-desktop_group = שולחן עבודה
settings-interface-behavior-input_group = קלט
settings-interface-behavior-privacy_group = פרטיות
settings-general-interface-use_tray = מזעור למגש המערכת
settings-general-interface-use_tray-description = מאפשר לסגור את החלון מבלי לסגור את שרת { -app-name }, כך שתוכלו להמשיך להשתמש בו בלי שממשק המשתמש יפריע.
settings-general-interface-discord_presence = שיתוף פעילות ב-Discord
settings-general-interface-discord_presence-description = מדווח ללקוח ה-Discord שלכם שאתם משתמשים ב-{ -app-name }, יחד עם מספר גששי ה-IMU שבשימוש.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] שימוש ב-{ -app-name }
    [one] שימוש בגשש אחד
    *[other] שימוש ב-{ $amount } גששים
    }
settings-interface-behavior-error_tracking = איסוף שגיאות באמצעות Sentry.io
settings-interface-behavior-error_tracking-label = שליחת שגיאות למפתחים
settings-interface-behavior-error_tracking-summary = שיתוף דוחות שגיאות ונתוני אבחון כדי שניתן יהיה לאתר ולתקן באגים.
settings-interface-behavior-error_tracking-unconfigured = לא הוגדרה כתובת לדיווח שגיאות. דוחות שגיאות אינם נשלחים ל-SlimeVR או לכל שרת חיצוני.
settings-interface-behavior-error_tracking-no_personal_data = <b>איננו אוספים מידע אישי</b> כגון כתובת ה-IP שלכם או פרטי ההתחברות לרשת האלחוטית. { -app-name } מכבד את הפרטיות שלכם!
settings-interface-behavior-error_tracking-collects = כדי לספק את חוויית המשתמש הטובה ביותר, אנו אוספים:
settings-interface-behavior-error_tracking-collects-errors = דוחות שגיאות ומדדי ביצועים
settings-interface-behavior-error_tracking-collects-system = מידע על מערכת ההפעלה וחומרת הגששים
settings-interface-behavior-error_tracking-collects-recordings = הקלטות של ממשק { -app-name } (שדות טקסט מוסתרים)
settings-interface-behavior-error_tracking-collects-usage = באילו תכונות אתם משתמשים
settings-interface-behavior-error_tracking-collects-proportions = את פרופורציות הגוף שלכם, כדי לעזור לנו לשפר את המדידה האוטומטית
settings-interface-behavior-error_tracking-footer = נתונים אלו מקושרים למזהה אקראי ולא לזהותכם האישית, והם עוזרים לנו לזהות באגים ותקלות ב-{ -app-name }. האיסוף מתבצע באמצעות Sentry.io.
settings-interface-behavior-error_tracking-details = מה אנו אוספים
settings-interface-behavior-bvh_directory = תיקייה לשמירת הקלטות BVH
settings-interface-behavior-bvh_directory-description = השאירו את השדה ריק כדי לבחור קובץ בכל פעם. השינויים יחולו מההקלטה הבאה.
settings-interface-behavior-bvh_directory-label = תיקייה להקלטות BVH
settings-interface-behavior-bvh_directory-browse = בחר תיקייה…
settings-interface-behavior-bvh_directory-clear = נקה
settings-interface-behavior-bvh_directory-placeholder = שאל היכן לשמור בכל פעם
settings-interface-behavior-skeleton_mesh = סגנון תצוגה מקדימה של השלד
settings-interface-behavior-skeleton_mesh-description = ציור תצוגת הגוף באמצעות צורות תלת-ממד מלאות במקום קווים פשוטים. מומלץ לכבות במחשבים חלשים.
settings-interface-behavior-skeleton_mesh-label = שימוש בצורות תלת-ממד
settings-interface-behavior-skeleton_mesh-lines = קווים
settings-interface-behavior-skeleton_mesh-mesh = צורות תלת-ממד
settings-interface-behavior-controller_nav = ניווט באמצעות בקר משחק
settings-interface-behavior-controller_nav-description = הזזת המיקוד בממשק באמצעות בקר משחק: משטח הכיוונים (D-pad) או הסטיק השמאלי מעבירים בין פקדים, A מפעיל ו-B חוזר אחורה, רק כאשר בקר מחובר. החזקת Ctrl או Alt עם מקשי החצים תמיד מעבירה את המיקוד באותו אופן.

## Serial settings
settings-serial = טרמינל סידרתי

# This cares about multilines
settings-serial-description = זהו זרם מידע חי לתקשורת טורית דרך USB.
    עשוי להיות שימושי לניפוי שגיאות קושחה או חומרה.
settings-serial-connection_lost = החיבור ליציאה הטורית אבד. מתחבר מחדש...
settings-serial-busy = היציאה נמצאת בשימוש על ידי עדכון קושחה, המסוף יתחדש לאחר מכן
settings-serial-opening = פותח את היציאה הטורית...
settings-serial-open_failed = לא ניתן לפתוח את היציאה הטורית. בדקו שאף תוכנה אחרת אינה משתמשת בה ושיש לכם הרשאת גישה אליה.
settings-serial-no_port = לא נבחר התקן טורי
settings-serial-reboot = הפעלה מחדש
settings-serial-factory_reset = איפוס להגדרות יצרן

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>אזהרה:</b> פעולה זו תאפס את הגשש להגדרות היצרן.
    משמעות הדבר היא שהגדרות ה-Wi-Fi והכיול <b>יאבדו לחלוטין!</b>
settings-serial-factory_reset-warning-ok = אני יודע מה אני עושה
settings-serial-factory_reset-warning-cancel = ביטול
settings-serial-serial_select = בחירת יציאה טורית
settings-serial-get_wifi_scan = סריקת רשתות Wi-Fi
settings-serial-enter_pairing = כניסה למצב צימוד
settings-serial-exit_pairing = יציאה ממצב צימוד
settings-serial-calibrate = כיול
settings-serial-six_side_calibrate = כיול 6 פאות
settings-serial-dfu = כניסה למצב DFU
settings-serial-meow = מיאו!
settings-serial-save_logs = שמור לקובץ
settings-serial-send_command = שלח
settings-serial-send_command-placeholder = פקודה...
settings-serial-history = Command history
settings-serial-disconnect = התנתק
settings-serial-connect = התחבר
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>אזהרה:</b> הרצת פקודות טוריות עלולה לגרום לאובדן נתונים או להשבתת הגששים.
settings-serial-send_command-warning-ok = אני יודע מה אני עושה
settings-serial-send_command-warning-cancel = ביטול
settings-serial-search = חיפוש בפלט
settings-serial-commands = פקודות
settings-serial-module = מודול
settings-serial-module-all = כל המודולים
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
settings-logs = יומנים
settings-logs-description = עקבו אחר היומנים בזמן אמת. בעת בקשת עזרה, ייצאו אותם וצרפו את קובץ ה-.zip להודעה שלכם.
settings-logs-tab-live = בזמן אמת
settings-logs-tab-files = קבצים ({ $count })
settings-logs-copy = העתק שורות מוצגות
settings-logs-export_all = ייצא את כל היומנים (.zip)
settings-logs-export-title = ייצוא יומנים
settings-logs-export-all = כל קובצי היומן (.zip)
settings-logs-export-all-description = כל קובצי היומן, לדיווח על באגים
settings-logs-export-source = קובצי { $source } בלבד (.zip)
settings-logs-export-selected =
    { $count ->
    [one] ייצוא קובץ נבחר אחד (.zip)
    *[other] ייצוא { $count } קבצים נבחרים (.zip)
    }
settings-logs-sources = מקורות
settings-logs-module = מודול
settings-logs-module-all = כל המודולים
settings-logs-source-all = הכול
settings-logs-source-dangofbt_server = שרת
settings-logs-source-gui = ממשק משתמש
settings-logs-source-openvr_driver = מנהל התקן OpenVR
settings-logs-source-bindings_provider = קיצורי דרך של SteamVR
settings-logs-level = רמה
settings-logs-level-debug = ניפוי שגיאות
settings-logs-level-info = מידע
settings-logs-level-warn = אזהרה
settings-logs-level-error = שגיאה
settings-logs-logger = רשם
settings-logs-logger-all = הכול
settings-logs-search = חיפוש הודעות
settings-logs-filters = מסננים
settings-logs-details-show = הצג פרטים
settings-logs-details-hide = הסתר פרטים
settings-logs-new_lines =
    { $count ->
    [one] שורה חדשה אחת
    *[other] { $count } שורות חדשות
    }
settings-logs-status-live = בזמן אמת
settings-logs-status-paused = מושהה
settings-logs-status-file = קובץ
settings-logs-lines =
    { $total ->
    [one] שורה אחת
    *[other] { $total } שורות
    }
settings-logs-lines-filtered = { $shown } מתוך { $total } שורות
settings-logs-pause = השהה
settings-logs-resume = המשך
settings-logs-clear = נקה תצוגה
settings-logs-open_folder = פתח תיקיית יומנים
settings-logs-back = חזרה לקבצים
settings-logs-viewing = צפייה ב-{ $name }
settings-logs-files-empty = אין קובצי יומן עדיין.
settings-logs-files-current = נוכחי
settings-logs-files-part = חלק { $part }
settings-logs-files-count =
    { $count ->
    [one] קובץ אחד
    *[other] { $count } קבצים
    }
settings-logs-files-view = הצג
settings-logs-files-save = שמור
settings-logs-order-oldest_first = הישנים ביותר תחילה
settings-logs-order-newest_first = החדשים ביותר תחילה
settings-logs-jump_latest = קפיצה לאחרונים

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = בתפריט הפעולות של VRChat, פתחו את OSC והפעילו את האפשרות ״מופעל״. אפשר לקבל מידע על האווטאר גם כשהמעקב מתבצע דרך SteamVR.
settings-osc-vrchat-output_group = פלט
settings-osc-vrchat-network_group = רשת
settings-osc-vrchat-enable = גששי OSC
settings-osc-vrchat-enable-description = שליחת המיקום והכיוון של כל גשש ל-VRChat דרך OSC. השתמשו באפשרות זו כשאתם מפעילים את VRChat במשקפיים ללא מחשב.
settings-osc-vrchat-avatar = קבלת מידע על האווטאר
settings-osc-vrchat-avatar-description = גובה קסדת ה-VR והמרחק בין פרקי כפות הידיים נקבעים לפי נתוני המעקב ולא לפי שלד האווטאר.
settings-osc-vrchat-avatar-id = מזהה האווטאר
settings-osc-vrchat-eye-height = גובה העיניים של האווטאר (לאחר שינוי קנה המידה)
settings-osc-vrchat-headset-height = גובה קסדת ה-VR (במרחב המעקב)
settings-osc-vrchat-wrist-distance = המרחק בין פרקי כפות הידיים
settings-osc-vrchat-wrist-hint = בהגדרות VRChat, פתחו את Tracking & IK ואפשרו שיתוף של נתוני המעקב אחר הראש ופרקי כפות הידיים דרך OSC.
settings-osc-vrchat-waiting = טרם התקבלו נתונים
settings-driver-tracker-output = שליחת נתוני גששים ל-SteamVR
settings-driver-tracker-output-description = גם אם תכבו אפשרות זו, המערכת תמשיך לקבל קלט מהמשקפיים ומהבקרים.
settings-routing-dual-title = שני פלטים לנתוני הגששים
settings-routing-dual-auto = ניתוב אוטומטי נותן עדיפות ל-SteamVR. במצב ידני, שליחת נתונים של אותו חלק גוף דרך שני החיבורים עלולה לגרום לגששים להופיע פעמיים ב-VRChat.
settings-routing-dual-overlap = שני הפלטים מוגדרים לשלוח נתונים של אותם חלקי גוף. ייתכן שב-VRChat יופיעו שתי קבוצות של גששים.
settings-routing-only-driver = שימוש ב-SteamVR בלבד
settings-routing-only-osc = שימוש ב-OSC בלבד
settings-routing-keep-both = השארת שני הפלטים פעילים
settings-osc-vrchat-network = פורטים ברשת
settings-osc-vrchat-network-port_in =
    .label = פורט נכנס
    .placeholder = פורט נכנס (ברירת מחדל: 9001)
settings-osc-vrchat-network-port_out =
    .label = פורט יוצא
    .placeholder = פורט יוצא (ברירת מחדל: 9000)
settings-osc-vrchat-network-address = כתובת רשת
settings-osc-vrchat-network-address-description-v1 = בחרו לאיזו כתובת לשלוח נתונים. עבור VRChat ניתן להשאיר ללא שינוי.
settings-osc-vrchat-network-address-placeholder = כתובת IP של VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = מצב
settings-osc-vrchat-status-input = קלט
settings-osc-vrchat-status-tracking = סיבוב
settings-osc-vrchat-status-output = פלט
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = לא מאזין
settings-osc-vrchat-status-input-listening = מאזין בפורט {$port}
settings-osc-vrchat-status-input-last-data = נתונים אחרונים מ-VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = טרם התקבלו נתונים מ-VRChat.
settings-osc-vrchat-status-tracking-received = תנוחה אחרונה שהתקבלה: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat מחובר, אך אינו שולח נתוני מעקב של הראש או פרקי הידיים. הפעילו את מתג נתוני המעקב של OSC בהגדרות VRChat. <OscTrackingLink>ראו כיצד להפעיל זאת.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = ממתין לחיבור של VRChat.
settings-osc-vrchat-status-output-idle = אין יעד
settings-osc-vrchat-status-output-waiting = יעד {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = שולח אל {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = יעד {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = פריים אחרון שנשלח: {$elapsed}
settings-osc-vrchat-status-output-no-frame = טרם נשלח פריים.
settings-osc-vrchat-status-source-manual = ידני
settings-osc-vrchat-status-source-auto = זוהה אוטומטית
settings-osc-vrchat-status-oscquery-disabled = OSCQuery כבוי
settings-osc-vrchat-status-oscquery-advertising = מפרסם בפורט {$port}
settings-osc-vrchat-status-oscquery-searching = טרם נמצאו לקוחות VRChat.
settings-osc-vrchat-status-oscquery-manual = הגדרות הרשת הידניות בשימוש.
settings-osc-vrchat-status-oscquery-discovered-title = לקוחות VRChat שזוהו:
settings-osc-vrchat-status-oscquery-switch = החלף
settings-osc-vrchat-status-oscquery-active = פעיל
settings-osc-vrchat-status-network-mode = מצב רשת
settings-osc-vrchat-status-network-mode-auto = אוטומטי
settings-osc-vrchat-status-network-mode-manual = ידני
settings-osc-vrchat-status-network-mode-manual_only = משמש רק כאשר מצב הרשת מוגדר לידני.
settings-osc-vrchat-status-network-mode-description = מצב אוטומטי מגלה את VRChat באמצעות OSCQuery. מצב ידני משתמש בכתובת ובפורטים שהוגדרו.
settings-osc-vrchat-status-network-manual-description = הגדרת פורט הקלט המקומי ויעד ה-VRChat OSC באופן ידני.
settings-osc-vrchat-status-badge-idle = לא פעיל
settings-osc-vrchat-status-badge-listening = מאזין
settings-osc-vrchat-status-badge-ready = מוכן
settings-osc-vrchat-status-badge-found = נמצא
settings-osc-vrchat-status-badge-searching = מחפש
settings-osc-vrchat-status-badge-disabled = מושבת
settings-osc-vrchat-status-badge-error = שגיאה
settings-osc-vrchat-status-badge-received = התקבל
settings-osc-vrchat-status-badge-not-sent = לא נשלח
settings-osc-vrchat-status-badge-unknown = לא ידוע

## VMC OSC settings
settings-osc-vmc = לכידת תנועה וירטואלית (VMC)
settings-osc-vmc-description = שנו הגדרות הייחודיות לפרוטוקול VMC (Virtual Motion Capture) כדי לשלוח נתוני עצמות מ-{ -app-name } ולקבל נתוני עצמות מיישומים אחרים.
settings-mocap-position_group = מיקום בלכידת תנועה
settings-mocap-bvh_group = הקלטת BVH
settings-osc-vmc-output_group = שידור VMC
settings-osc-vmc-network_group = רשת
settings-osc-vmc-enable = הפעלת VMC
settings-osc-vmc-enable-description = הפעלה או כיבוי של שליחת נתונים וקבלתם.
settings-osc-vmc-network = פורטים ברשת
settings-osc-vmc-network-description = הגדרת הפורטים להאזנה ולשליחת נתונים באמצעות VMC.
settings-osc-vmc-network-port_in =
    .label = פורט נכנס
    .placeholder = פורט נכנס (ברירת מחדל: 39540)
settings-osc-vmc-network-port_out =
    .label = פורט יציאה
    .placeholder = פורט יציאה (ברירת מחדל: 39539)
settings-osc-vmc-network-address = כתובת רשת
settings-osc-vmc-network-address-description = בחר לאיזו כתובת לשלוח נתונים דרך VMC.
settings-osc-vmc-network-address-placeholder = כתובת IPv4
settings-osc-vmc-avatar_group = אווטאר
settings-osc-vmc-vrm = מודל VRM
settings-osc-vmc-vrm-description = טענו מודל VRM או GLB כדי להשתמש בפרופורציות השלד שלו ב־VMC.
settings-osc-vmc-vrm-untitled_model = מודל ללא שם
settings-osc-vmc-vrm-file_select = גרור ושחרר מודל לשימוש, או <u>עיין בקבצים</u>
settings-osc-vmc-anchor_hip = עיגון בירכיים
settings-osc-vmc-anchor_hip-description = מקבע את האגן בזמן שידור בישיבה. כדי שהאגן ינוע בהתאם לתנועות הגוף, יש לכבות את האפשרות.
settings-osc-vmc-mirror_tracking = שיקוף מעקב
settings-osc-vmc-mirror_tracking-description = שקף את המעקב אופקית.
settings-osc-vmc-status-input = קלט
settings-osc-vmc-status-output = פלט
settings-osc-vmc-status-vrm = מודל VRM
settings-osc-vmc-status-input-idle = לא מאזין
settings-osc-vmc-status-input-listening = מאזין בפורט { $port }
settings-osc-vmc-status-input-last-data = נתונים אחרונים התקבלו: { $elapsed }.
settings-osc-vmc-status-input-no-data = טרם התקבלו נתונים.
settings-osc-vmc-status-output-idle = אין יעד
settings-osc-vmc-status-output-waiting = יעד { $address }:{ $port }, טרם נשלח פריים
settings-osc-vmc-status-output-sending = שולח אל { $address }:{ $port }
settings-osc-vmc-status-output-target = יעד { $address }:{ $port }
settings-osc-vmc-status-output-last-frame = פריים אחרון נשלח: { $elapsed }.
settings-osc-vmc-status-output-no-frame = טרם נשלח פריים.
settings-osc-vmc-status-vrm-none = לא נטען מודל, נעשה שימוש בהיסטי עצמות משוערים.
settings-osc-vmc-status-vrm-loaded = המודל נטען, נעשה שימוש בהיסטי העצמות שלו.
settings-osc-vmc-status-title = מצב
settings-osc-vmc-status-badge-idle = לא פעיל
settings-osc-vmc-status-badge-listening = מאזין
settings-osc-vmc-status-badge-ready = מוכן
settings-osc-vmc-status-badge-disabled = מושבת
settings-osc-vmc-status-badge-error = שגיאה

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = פורט הכניסה ופורט היציאה לא יכולים להיות זהים!
settings-osc-common-network-port_banned_error = לא ניתן להשתמש בפורט { $port }!

## Advanced settings
settings-utils-advanced = מתקדם
settings-utils-advanced-danger_zone = אזור מסוכן
settings-utils-advanced-danger_zone-description = פעולות אלו מוחקות את ההגדרות שלך ולא ניתנות לביטול.
settings-utils-advanced-reset-gui = איפוס הגדרות ממשק
settings-utils-advanced-reset-gui-description = שחזור הגדרות ברירת המחדל של הממשק.
settings-utils-advanced-reset-gui-label = אפס ממשק
settings-utils-advanced-reset-server = איפוס הגדרות מעקב
settings-utils-advanced-reset-server-description = מעבר חזרה לפרופילי ברירת המחדל ושחזור הגדרות המעקב שלהם.
settings-utils-advanced-reset-server-label = אפס מעקב
settings-utils-advanced-reset-all = איפוס כל ההגדרות
settings-utils-advanced-reset-all-description = שחזור הגדרות ברירת המחדל של הממשק, ומעבר חזרה לפרופילי ברירת המחדל עם הגדרות המעקב שלהם.
settings-utils-advanced-reset-all-label = אפס הכול
settings-utils-advanced-reset_warning = <b>אזהרה:</b> פעולה זו תאפס את { $type ->
    [gui] הגדרות הממשק
    [server] הגדרות המעקב
    *[all] כל ההגדרות
    } שלך לברירת המחדל.{ $type ->
    [gui] {""}
    *[other] {" "}המערכת תחזיר אותך להגדרות ולפרופילי המשתמש של ברירת המחדל.
    }
    האם ברצונך להמשיך?
settings-utils-advanced-reset_warning-reset = אפס הגדרות
settings-utils-advanced-reset_warning-cancel = ביטול
settings-utils-advanced-folders_group = תיקיות
settings-utils-advanced-open_data-v1 = תיקיית תצורה
settings-utils-advanced-open_data-description-v1 = פתח את תיקיית התצורה של { -app-name } בסייר הקבצים, המכילה את קובצי ההגדרות
settings-utils-advanced-open_data-label = פתח תיקייה
settings-utils-advanced-open_logs = תיקיית יומנים
settings-utils-advanced-open_logs-description = פתח את תיקיית היומנים של { -app-name } בסייר הקבצים, המכילה את קובצי היומן של היישום
settings-utils-advanced-open_logs-label = פתח תיקייה

## Home Screen
settings-home-list-layout = פריסת רשימת הגששים
settings-home-list-layout-desc = בחר אחת מהפריסות האפשריות למסך הבית
settings-home-list-layout-grid = רשת
settings-home-list-layout-table = טבלה
settings-home-table_columns = עמודות טבלה
settings-home-table_columns-desc = בחר אילו עמודות יוצגו בטבלת הגששים
settings-home-table_columns-move_up = הזז את { $column } שמאלה
settings-home-table_columns-move_down = הזז את { $column } ימינה
settings-home-display_group = תצוגה
settings-home-tracker_display = פרטי גשש
settings-home-tracker_display-desc = בחר אילו פרטים נוספים יוצגו על הגששים
settings-home-tracker_display-battery_runtime_estimate = הערכת זמן פעולת סוללה
settings-home-tracker_display-battery_voltage = מתח סוללה
settings-home-tracker_display-numeric_signal = עוצמת אות מספרית
settings-home-tracker_display-status_details = פרטי מצב הגשש
settings-home-sidebar = הצגת החלונית הימנית
settings-home-sidebar-desc = הצגת חלונית רשימת בדיקות המעקב והתצוגה המקדימה של השלד התלת-ממדי במסך הבית במחשב.
settings-home-sidebar_layout = פריסת החלונית הימנית
settings-home-sidebar_layout-desc = בחר אם רשימת הבדיקה והתצוגה התלת-ממדית יחלקו את החלונית שווה בשווה או ימלאו את כולה אחת בכל פעם.
settings-home-sidebar_layout-split = מפוצל (50/50)
settings-home-sidebar_layout-full = חלונית מלאה (הרחבת הפעיל)
settings-home-preview_height = הצג גובה בתצוגה התלת-ממדית
settings-home-preview_height-desc = מציג את תג הגובה המשוער או הנמדד בפינה השמאלית העליונה של תצוגת השלד התלת-ממדי.

## Tracking Checklist
settings-tracking_checklist-active_steps = שלבים פעילים
settings-tracking_checklist-active_steps-desc = בחר אילו שלבים יופיעו ברשימת הבדיקה למעקב. כיבוי שלב מסתיר אותו עד שתפעיל אותו מחדש, בניגוד ל'התעלם' שתקף רק להפעלה הנוכחית.

## Setup/onboarding menu
onboarding-skip = דלג על ההגדרה
onboarding-continue = המשך
onboarding-previous_step = השלב הקודם
onboarding-setup_warning = <b>אזהרה:</b> ההגדרה הראשונית נדרשת למעקב איכותי,
    היא נחוצה אם זו הפעם הראשונה שלך עם { -app-name }.
onboarding-setup_warning-skip = דלג על ההגדרה
onboarding-setup_warning-cancel = המשך בהגדרה

## Quiz
onboarding-quiz_continue = המשך
onboarding-quiz_back = אחורה
onboarding-quiz-slimeset-title = איזה סוג גששים ברצונך לחבר?
onboarding-quiz-slimeset-official-sets = גששי SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = גששים מצד שלישי או בהרכבה עצמית (DIY)
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 ו-V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = גשש מבוסס Wi-Fi
onboarding-quiz-slimeset-answer-dongle = גשש מבוסס דונגל
onboarding-quiz-usage-title = למה אתה משתמש בגששים שלך?
onboarding-quiz-usage-description = אם בכוונתך להשתמש ב-{ -app-name } למספר מטרות, תוכל לשנות את ההגדרות הרלוונטיות מאוחר יותר.
onboarding-quiz-usage-answer-VRC = משחקי VR (למשל VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = לכידת תנועה ו-VTubing
onboarding-quiz-runtime-title = האם אתה מריץ משחקים דרך SteamVR, או ישירות על משקפי ה-VR (מצב עצמאי)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = עצמאי (Standalone)
onboarding-quiz-mocap_preferences-title = העדפות לכידת תנועה
onboarding-quiz-mocap_preferences-desc = ציין כיצד בכוונתך להשתמש ב-{ -app-name } ללכידת תנועה או ל-VTubing
onboarding-quiz-mocap_preferences-playspace-title = מהו מרחב הפעילות שלך?
onboarding-quiz-mocap_preferences-playspace-desc = בעמידה, { -app-name } ינסה לעקוב אחר תנועת הליכה במקום לעגן אותך בנקודה אחת.
onboarding-quiz-mocap_preferences-playspace-sitting = ישיבה
onboarding-quiz-mocap_preferences-playspace-standing = עמידה
onboarding-quiz-mocap_preferences-vrm_model-title = האם יש לך מודל VRM? (אופציונלי)
onboarding-quiz-mocap_preferences-vrm_model-desc = טעינת מודל VRM תשפר את איכות המעקב ואת התאימות עם יישומים המשתמשים ב-VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = האם אתה חובש גשש או משקפי VR על ראשך?
onboarding-quiz-mocap_preferences-head_tracker-yes = כן
onboarding-quiz-mocap_preferences-head_tracker-no = לא
onboarding-quiz-mocap_preferences-head_tracker_location-title = היכן ממוקם גשש הראש שלך?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = מצח
onboarding-quiz-mocap_preferences-head_tracker_location-face = פנים

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = חזור
onboarding-wifi_creds-v2 = גששים המשתמשים ב-Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = רוב הגששים (כגון גששי SlimeVR 1.0, 1.1 ו-1.2) משתמשים ב-Wi-Fi כדי להתחבר לשרת.
    השתמש בפרטי ההתחברות של רשת ה-Wi-Fi שאליה המכשיר שלך מחובר כעת.
onboarding-wifi_creds-continue = המשך עם Wi-Fi
onboarding-wifi_creds-submit = שלח!
onboarding-wifi_creds-retry = נסה שוב
onboarding-wifi_creds-ssid-label = שם רשת ה-Wi-Fi
onboarding-wifi_creds-ssid =
    .placeholder = הזן את שם רשת ה-Wi-Fi
onboarding-wifi_creds-ssid-required = נדרש שם רשת Wi-Fi
onboarding-wifi_creds-ssid-scan =
    .placeholder = בחר רשת Wi-Fi
onboarding-wifi_creds-network_band_tip = גששים יכולים להשתמש ברשתות Wi-Fi בתדר 2.4GHz בלבד. אם הרשת שלך אינה מופיעה ברשימה, ודא שתדר 2.4GHz מופעל בנתב שלך.
onboarding-wifi_creds-scan_idle = חבר גשש דרך USB כדי לסרוק אחר רשתות Wi-Fi סמוכות.
onboarding-wifi_creds-scanning = סורק רשתות Wi-Fi...
onboarding-wifi_creds-scan_unsupported = סריקת Wi-Fi עדיין אינה נתמכת בקושחת גשש זה. הזן את שם הרשת שלך ידנית.
onboarding-wifi_creds-scan_failed = סריקת ה-Wi-Fi בגשש נכשלה.
onboarding-wifi_creds-scan_error_no_device = לא נמצא גשש בחיבור USB לצורך סריקת רשתות Wi-Fi.
onboarding-wifi_creds-scan_error_no_logs = לא ניתן היה לקרוא יומנים טוריים מהגשש במהלך סריקת ה-Wi-Fi.
onboarding-wifi_creds-rescan = סרוק שוב
onboarding-wifi_creds-enter_manually = לא רואה את הרשת שלך? הזן אותה ידנית
onboarding-wifi_creds-use_scanned = בחר מתוך הרשתות שנסרקו במקום זאת
onboarding-wifi_creds-password =
    .label = סיסמה
    .placeholder = הזן את סיסמת ה-Wi-Fi שלך
onboarding-wifi_creds-dongle-title = גששים המשתמשים בדונגל
onboarding-wifi_creds-dongle-description = אם הגששים שלך הגיעו עם דונגל, חבר אותו למכשיר שלך ואתה מוכן לצאת לדרך!
onboarding-wifi_creds-dongle-wip = חלק זה נמצא בפיתוח. דף ייעודי לניהול גששים המתחברים באמצעות דונגל יתווסף בקרוב.
onboarding-wifi_creds-dongle-continue = המשך עם דונגל
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = כללי הגישה לחומרה (udev) לא נמצאו
install-info_udev-rules_warning = כללי גישה דרך udev נדרשים לגישה למסוף הטורי ולחיבור דונגל. הדבק את הפקודה הבאה במסוף שלך כדי להוסיף את כללי ה-udev.
install-info_udev-rules_modal_button = סגור
install-info_udev-rules_modal-dont-show-again_checkbox = אל תציג שוב

## Setup start
onboarding-home = ברוכים הבאים אל { -app-name }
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
onboarding-home-start = בוא נתחיל בהגדרה!

## Tracker connection setup
onboarding-connect_tracker-title = בוא נחבר את הגששים שלך
onboarding-connect_tracker-description = הזן את פרטי רשת ה-Wi-Fi שלך למטה ושלח פעם אחת. כל גשש שתחבר דרך USB, עכשיו או בהמשך, ישתמש בפרטים אלה באופן אוטומטי.
onboarding-connect_tracker-learn_more = מידע נוסף
onboarding-connect_tracker-issue-serial = אני נתקל בבעיה בהתחברות!
onboarding-connect_tracker-usb = גשש USB
onboarding-connect_tracker-tracker_mac_name = גשש Wi-Fi ({ $suffix })
onboarding-connect_tracker-tracker_port_name = גשש USB ({ $port })
onboarding-connect_tracker-network_profile-ignore = הגדרתי את חומת האש שלי ואני יודע מה אני עושה
onboarding-connect_tracker-waiting_first_title = ממתין לגשש הראשון שלך
onboarding-connect_tracker-waiting_first_desc = חבר גשש דרך USB כדי להתחיל.
onboarding-connect_tracker-scan_results_title = בחר רשת והזן סיסמה
onboarding-connect_tracker-scan_results_desc = הזן את פרטי ה-Wi-Fi שלך משמאל כדי לחבר את הגששים.
onboarding-connect_tracker-all_caught_up = הכול מעודכן. ניתן לחבר גששים נוספים בכל עת
onboarding-connect_tracker-shake_tip = לא בטוח איזה גשש הוא איזה? נער גשש כדי לראות אותו נדלק ברשימה.
onboarding-connect_tracker-close = סגור
onboarding-connect_tracker-connection_status-serial_init = מתחבר להתקן טורי
onboarding-connect_tracker-connection_status-obtaining_mac_address = משיג את כתובת ה-MAC של הגשש
onboarding-connect_tracker-connection_status-provisioning = שולח פרטי Wi-Fi
onboarding-connect_tracker-connection_status-connecting = מנסה להתחבר ל-Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = מחפש שרת
onboarding-connect_tracker-connection_status-connection_error = לא ניתן להתחבר ל-Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = לא ניתן למצוא את השרת
onboarding-connect_tracker-connection_status-done = מחובר לשרת
onboarding-connect_tracker-connection_status-no_serial_log = לא ניתן לקבל יומנים מהגשש
onboarding-connect_tracker-connection_status-no_serial_device_found = לא ניתן למצוא גשש בחיבור USB
onboarding-connect_tracker-connection_error-desc = ודא ששם רשת ה-Wi-Fi (SSID) והסיסמה הוזנו כראוי ושרשת ה-2.4GHz שלך פעילה.
onboarding-connect_tracker-could_not_find_server-desc = הגשש התחבר ל-Wi-Fi, אך לא מצא את השרת של { -app-name } ברשת המקומית שלך. בדוק את הגדרות חומת האש שלך.
onboarding-connect_serial-error-modal-no_serial_log = האם הגשש דולק?
onboarding-connect_serial-error-modal-no_serial_log-desc = ודא שהגשש דולק ומחובר למחשב שלך.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] אין גששים מחוברים
    [one] גשש אחד מחובר
    *[other] { $amount } גששים מחוברים
    }
onboarding-connect_tracker-setting_up = מגדיר ({ $amount })
onboarding-connect_tracker-next = חיברתי את כל הגששים שלי

## Tracker assignment setup
onboarding-assign_trackers-title = הקצאת גששים
onboarding-assign_trackers-description = בוא נבחר איזה גשש מיועד לאיזה מיקום. לחץ על המיקום שבו ברצונך למקם גשש.
onboarding-assign_trackers-drag_description = לחץ על חלק בגוף כדי לשייך אליו גשש. גרור אותו למקום פנוי כדי להעביר אותו או אל גשש אחר כדי להחליף ביניהם.
onboarding-assign_trackers-reset_assignments = אפס את כל ההקצאות

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned = הוקצו { $assigned } מתוך { $trackers ->
    [one] גשש אחד
    *[other] { $trackers } גששים
    }
onboarding-assign_trackers-all_assigned-title = כל הגששים הוקצו!
onboarding-assign_trackers-all_assigned-description = אתה מוכן לעבור לשלב הבא
onboarding-assign_trackers-no_trackers-title = אין עוקבים מחוברים
onboarding-assign_trackers-no_trackers-description = חברו עוקב כדי להתחיל לשייך אותו לחלק בגוף
onboarding-assign_trackers-no_trackers-connect = חיבור עוקבים
onboarding-assign_trackers-show_all = הצגת כל חלקי הגוף
onboarding-assign_trackers-show_all-short = הצגת כל החלקים
onboarding-assign_trackers-tap_modal-title = הקישו לשיוך
onboarding-assign_trackers-tap_modal-description = הקישו פעמיים על העוקב שברצונכם לשייך, או לחצו פעם אחת על הכפתור שלו. אפשר גם לגרור עוקב מהרשימה.
onboarding-assign_trackers-tap_modal-cancel = ביטול
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] נותר עוקב אחד לשיוך
    *[other] נותרו { $remaining } עוקבים לשיוך
    }
onboarding-assign_trackers-mobile-idle_hint = לחצו על נקודה בגוף, או פתחו את הרשימה למטה
onboarding-assign_trackers-mobile-idle_hint-open = בחרו עוקב, ולאחר מכן לחצו על המקום שלו בגוף
onboarding-assign_trackers-mobile-choose_tracker = בחרו עוקב עבור { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = או הקישו עליו פעמיים על גופכם
onboarding-assign_trackers-mobile-choose_tracker-current = כעת: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = בחרו מיקום עבור { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = לחצו על נקודה בגוף שלמעלה
onboarding-assign_trackers-mobile-unassign = ביטול שיוך של { $part }
onboarding-assign_trackers-role-controller = בקר
onboarding-assign_trackers-role-fallback = גיבוי
onboarding-assign_trackers-tab-body = גוף
onboarding-assign_trackers-tab-fingers = אצבעות
onboarding-assign_trackers-tab-toes = בהונות
onboarding-assign_trackers-side-right = ימין
onboarding-assign_trackers-side-left = שמאל

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = צד גוף

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = תצוגת מראה
onboarding-assign_trackers-finger-thumb = אגודל
onboarding-assign_trackers-finger-index = אצבע מורה
onboarding-assign_trackers-finger-middle = אמה
onboarding-assign_trackers-finger-ring = קמיצה
onboarding-assign_trackers-finger-little = זרת
onboarding-assign_trackers-toes-middle = בהונות אמצעיות
onboarding-assign_trackers-toe-big = בוהן גדולה
onboarding-assign_trackers-toe-index = בוהן שנייה
onboarding-assign_trackers-toe-middle = בוהן אמצעית
onboarding-assign_trackers-toe-ring = בוהן רביעית
onboarding-assign_trackers-toe-little = בוהן קטנה
onboarding-assign_trackers-joint-distal = דיסטלי
onboarding-assign_trackers-joint-intermediate = אמצעי
onboarding-assign_trackers-joint-proximal = פרוקסימלי
onboarding-assign_trackers-joint-metacarpal = מטאקרפלי

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = החלק { $part } משויך, אך יש לשייך גם את { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } עדיין דורש עוקב
    *[other] { $parts } עדיין דורשים עוקבים
    }

## Tracker mounting method choose
onboarding-choose_mounting = באיזו שיטת כיול הרכבה להשתמש?

# Multiline text
onboarding-choose_mounting-description = כיוון ההרכבה מתקן את מיקום וזווית העוקבים על גופכם.

## Mounting method
mounting_method_modal-title = איך תרצו לכייל את העוקבים שלכם?
mounting_method_modal-description = כיוון ההרכבה מתקן את אופן מיקום העוקבים על גופכם. תוכלו לשנות זאת מאוחר יותר בהגדרות.

# Italicized text
mounting_method-preparation = לפני כיול בצעד או בתנוחה, יש לעמוד זקוף ולבצע איפוס מלא.
mounting_method-recommended = מומלץ
mounting_method-select = בחירה
mounting_method-step = כיול הרכבה בצעד
mounting_method-step-description = התחילו בצעד קדימה. במצב מודרך ייתכן שתתבקשו לבצע תנועות נוספות.
mounting_method-step-needs_positional_head = מצריך משקפי VR או עוקב עם מעקב מיקום.
mounting_method-pose = כיול הרכבה בתנוחה
mounting_method-pose-description = החזיקו בתנוחת סקי כדי לכייל את העוקבים.
mounting_method-manual = הרכבה ידנית
mounting_method-manual-description = בחרו ידנית את כיוון ההרכבה עבור כל עוקב.

## Tracker step mounting setup
onboarding-step_mounting-title = כיול הרכבה בצעד
onboarding-step_mounting-description = כדי שהעוקבים יפעלו כראוי, עלינו להגדיר להם כיוון הרכבה שיתאים לאופן שבו הם מורכבים פיזית על גופכם.
onboarding-step_mounting-step-title = כיול הרכבה בצעד
onboarding-step_mounting-step-0 = 1. לחצו על הכפתור "כיול הרכבה".
onboarding-step_mounting-step-1 = 2. צעדו ישר קדימה ברגל שמאל והביאו את רגל ימין לאותו קו לצדה. עמדו זקוף ללא תנועה, ברגליים ברוחב האגן ובזרועות רפויות לצדי הגוף.

## Step mounting calibration
step_mounting-title = כיול הרכבה בצעד

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = צעדו ישר קדימה ברגל שמאל והביאו את רגל ימין לאותו קו לצדה. עמדו זקוף ללא תנועה, ברגליים ברוחב האגן ובזרועות רפויות לצדי הגוף.
step_mounting-instructions-RECORDING = הישארו ללא תנועה לאחר שעצרתם, ההקלטה עדיין נמשכת.
step_mounting-instructions-NEED_MORE_MOVEMENT = בצעו את התנועה הבאה כפי שמוצג. חזרו לעמידה זקופה עם הזרועות לצדי הגוף והישארו ללא תנועה.
step_mounting-instructions-PROCESSING = רגע אחד, מחשב את היסט ההרכבה...
step_mounting-status-WAITING_FOR_MOVEMENT = ממתין לתנועה...
step_mounting-status-RECORDING = מקליט את הצעד שלכם...
step_mounting-status-NEED_MORE_MOVEMENT = קחו צעד נוסף או חזרו לאחור...
step_mounting-status-PROCESSING = מעבד...
step_mounting-status-DONE = הושלם!
step_mounting-status-ERROR_NO_DATA = לא ניתן היה לזהות תנועה. נסו שוב.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = התנועות לא הצביעו על כיוון עקבי. בצעו את התנועה המוצגת בלי להסתובב, חזרו לעמידה זקופה ונסו שוב.
step_mounting-status-ERROR_TIMEOUT = הזמן הקצוב להמתנה לתנועה פג. נסו שוב.
step_mounting-cancel = ביטול
step_mounting-close = סגירה
step_mounting-recording = 8 הקלטות החיישנים האחרונות נשמרות במכשיר הזה. חפשו את הקבצים step-*.tsv בתיקיית היומנים.
step_mounting-open-error = לא ניתן לפתוח את תיקיית היומנים.
step_mounting-next = השלב הבא
step_mounting-retry = נסו שוב
step_mounting-intro = כדי לכייל את כיווני הגששים, צעדו צעד אחד קדימה. אם יידרשו עוד נתונים, בצעו כל תנועה נוספת כשתוצג.
step_mounting-quick-intro = הביטו ישר לפנים ועמדו ללא תנועה עד לאות ההתחלה. אם הצליל מופעל, תשמעו צליל. צעדו ישר קדימה ברגל שמאל והביאו את רגל ימין לאותו קו לצדה. עמדו זקוף ללא תנועה, ברגליים ברוחב האגן ובזרועות רפויות לצדי הגוף. אין צורך בתנועות נוספות.
step_mounting-quick-partial = רק עוקבים ללא נתונים שמישים שמרו על ההגדרה הקודמת. נסו את האפשרות ״מודרך״ בהגדרות.
step_mounting-space = פנו מספיק מקום לצעד נוח ולהרמת הזרועות. הישארו בתחום המעקב של משקפי ה-VR.
step_mounting-stance = עמדו זקוף כשכפות הרגליים מקבילות ברוחב האגן והזרועות רפויות לצדי הגוף. הביטו ישר קדימה ואל תזוזו עד שתתבקשו לנוע.
step_mounting-ready = אפשר להתחיל. שמרו על עמידה זקופה כשתלחצו על ״התחלה״.
step_mounting-checking = בודק אם הגששים ומשקפי ה-VR מוכנים…
step_mounting-keep-facing = המשיכו לפנות לאותו כיוון. אל תסובבו את הראש כדי להביט במסך בזמן התנועה.
step_mounting-prepare-next = התנועה הבאה
step_mounting-prepare-repeat = התנועה האחרונה לא הייתה ברורה. התכוננו לחזור עליה.
step_mounting-countdown = הישארו ללא תנועה. מתחילים בעוד { $seconds } שנ׳
step_mounting-start-now = התחילו עכשיו
step_mounting-repeat-now = חזרו על התנועה עכשיו
step_mounting-motion-Stand-title = עמדו זקוף בלי לזוז
step_mounting-motion-Stand-description = הצמידו את שתי כפות הרגליים לרצפה במקביל זו לזו וברוחב האגן. השאירו את הזרועות לצדי הגוף והביטו ישר קדימה. חכו להנחיה הבאה לפני שתזוזו.
step_mounting-motion-Step-title = צעדו צעד אחד נוח
step_mounting-motion-Step-description = צעדו ישר קדימה ברגל שמאל והביאו את רגל ימין לאותו קו לצדה. עמדו זקוף ללא תנועה, ברגליים ברוחב האגן ובזרועות רפויות לצדי הגוף.
step_mounting-side-warning = צד ימין זז ראשון. אם התחלתם ברגל שמאל, בדקו את השיוכים האלה.
step_mounting-side-arm = החלפת הצדדים אם זה יקרה שוב בצעד הבא
step_mounting-side-disarm = ביטול ההחלפה האוטומטית
step_mounting-side-swapped = ימין ושמאל הוחלפו. בצעו איפוס מלא וכיילו מחדש.
step_mounting-side-undo = ביטול ההחלפה
step_mounting-motion-Step-again = הצעד היה קצר מכדי למדוד אותו. אם אפשר לעשות זאת בבטחה, צעדו עוד צעד נוח קדימה או אחורה בלי להסתובב. ישרו את כפות הרגליים לאותו קו ועמדו ללא תנועה.
step_mounting-motion-Bend-title = כופפו מעט את הברכיים
step_mounting-motion-Bend-description = עמדו ללא תנועה עם הזרועות לצדי הגוף. כופפו מעט את הברכיים קדימה עד שיהיו מעל אצבעות הרגליים. השאירו את העקבים על הרצפה. הזדקפו ועצרו שוב.
step_mounting-shin-weak = כיוון השוק לא ברור
step_mounting-shin-next-run = בכיול הבא, פנו קדימה ועמדו זקוף בלי לזוז לפני כיפוף הברכיים ואחריו. הניעו את הברכיים קדימה מעל אצבעות הרגליים בלי להרים את העקבים מהרצפה.
step_mounting-motion-Heels-title = הרימו והורידו את העקבים
step_mounting-motion-Heels-description = השאירו את אצבעות הרגליים על הרצפה. הרימו לאט את שני העקבים פעם אחת, עצרו לרגע והורידו אותם יחד. עמדו בלי לזוז לשנייה וחכו להנחיה הבאה.
step_mounting-motion-Arms-title = הרימו את שתי הזרועות ישר קדימה
step_mounting-arm-stance = בזמן האיפוס והצעד שמרו על הזרועות לצדי הגוף ועל פרקי ידיים ישרים. אל תניפו את הזרועות.
step_mounting-motion-Arms-description = שמרו על פרקי ידיים ישרים. הרימו את שתי הזרועות בלי לכופף אותן עד לגובה הכתפיים, ישר קדימה ולא לצדדים. הורידו אותן לצדי הגוף והישארו ללא תנועה.
step_mounting-motion-Lean-title = הטו את פלג הגוף העליון קדימה
step_mounting-motion-Lean-description = השאירו את כפות הרגליים צמודות לרצפה. התכופפו קדימה ממפרקי הירכיים בלי להסתובב. הזדקפו לגמרי, הורידו את הזרועות לצדי הגוף ועמדו בלי לזוז.
step_mounting-replay = הצגת התנועה שוב
step_mounting-body-progress = איברי גוף מוכנים: { $ready } מתוך { $total }
step_mounting-body-results = תוצאות לפי איבר גוף
step_mounting-issue-Pending = ממתין לביצוע התנועה המוצגת
step_mounting-issue-Missing = אין דגימות עדכניות. חברו מחדש את הגשש הזה
step_mounting-issue-Gap = אין מספיק דגימות רצופות
step_mounting-issue-Moving = חזרו לעמידה זקופה ואל תזוזו
step_mounting-issue-Weak = הכיוון לא ברור
step_mounting-issue-Inconsistent = הכיוון לא עקבי
step_mounting-issue-Ready = התוצאה מוכנה ונשמרה לניסיון הזה
step_mounting-issue-Applied = הכיול הוחל
step_mounting-issue-AppliedEstimate = הוחל (הערכה)
step_mounting-issue-Unavailable = הכיול לא הוחל כי הגשש או השיוך שלו השתנו
step_mounting-unapplied-Pending = ללא שינוי. התנועה לא הושלמה
step_mounting-unapplied-Missing = ללא שינוי. אין דגימות עדכניות מהגשש
step_mounting-unapplied-Gap = ללא שינוי. אין מספיק נתונים רציפים
step_mounting-unapplied-Moving = ללא שינוי. התנועה לא הסתיימה בעמידה זקופה ויציבה
step_mounting-unapplied-Weak = ללא שינוי. הכיוון לא היה ברור
step_mounting-unapplied-Inconsistent = ללא שינוי. הכיוונים שנמדדו לא תאמו זה לזה
step_mounting-unapplied-Ready = האומדן מוכן אך לא הוחל
step_mounting-unapplied-Unavailable = ללא שינוי. הגשש או השיוך שלו השתנו
step_mounting-result-applied = כיול ההרכבה הוחל על { $applied } מתוך { $total } איברי גוף.
step_mounting-result-partial = כיול ההרכבה הוחל על { $applied } מתוך { $total } איברי גוף. שאר האיברים נותרו ללא שינוי.
step_mounting-result-none = לא הוחלו שינויים בהגדרות ההרכבה. בדקו את איברי הגוף הרלוונטיים והתחילו מחדש.
step_mounting-verify-title = בדקו את התוצאה
step_mounting-verify-description = הרימו את ברך שמאל ואז את ברך ימין. ודאו ששתי הברכיים פונות קדימה. הרימו את אצבעות הרגליים, כף רגל אחת בכל פעם. אם הצד הנגדי זז בדגם, בדקו את שיוכי הגששים לפני כיול חוזר.
step_mounting-verify-arms = הרימו את זרוע שמאל ואז את זרוע ימין. ודאו שבדגם זזות הזרוע וכף היד באותו צד. אם הצד השני זז, בדקו את שיוכי הזרועות וכפות הידיים.
step_mounting-start-new = התחלת כיול חדש
step_mounting-error-start = לא ניתן להתחיל את כיול ההרכבה.
step_mounting-error-cancel = לא ניתן לבטל את כיול ההרכבה.
step_mounting-error-reset = לא ניתן לבצע איפוס מלא.
step_mounting-error-directions = התנועות לא הצביעו על כיוון עקבי. בצעו את התנועה המוצגת בלי להסתובב, חזרו לעמידה זקופה ונסו שוב.
step_mounting-status-ERROR_HEAD_TRACKING = המעקב אחר משקפי ה-VR השתנה או נפסק. הישארו בתחום המעקב, חכו שהמעקב יתייצב והתחילו מחדש. לא הוחלו שינויים בהגדרות ההרכבה.
overlay-repeat-motion = חזרו על התנועה הזו
overlay-retry-unapplied = מדדו שוב את החלקים החסרים
overlay-details = פרטים
overlay-next = הבא
overlay-previous = הקודם
overlay-saving = שומר את הכיול…
overlay-save-failed = לא ניתן לשמור את הכיול.
overlay-input-unavailable = הבקרים לא זמינים. המשיכו בשולחן העבודה.
overlay-display = תצוגה
overlay-low-battery = סוללה חלשה
overlay-pin = קיבוע בחדר
overlay-unpin = מעקב אחר הראש
overlay-drag = להזזת הלוח הצף יש לכוון לכותרת שלו ולהחזיק את ההדק לחוץ.
overlay-distance = מרחק
overlay-height = גובה
overlay-size = גודל
overlay-opacity = אטימות
overlay-defaults = שחזור ברירות המחדל
overlay-display-error = לא ניתן לשמור את הגדרות התצוגה.
overlay-action-error = הפעולה לא זמינה. בדקו את המכשירים שלכם.
overlay-swap-armed = חזרו על השלב הזה כדי לאשר את ההחלפה.
overlay-back = חזרה
overlay-paused = המדידה מושהית
overlay-pause = השהיית המדידה
overlay-resume = המשך המדידה
overlay-retry-save = ניסיון שמירה נוסף
overlay-height-calibration = מדידת גובה
settings-general-step_mounting_algorithm = אלגוריתם כיול הרכבה בצעד
settings-general-step_mounting_algorithm-description = בחרו כיצד כיול ההרכבה בצעד מעריך את כיוון העוקב מתוך הצעד שלכם.
settings-general-step_mounting_algorithm-enhanced = מודרך
settings-general-step_mounting_algorithm-enhanced-description = משלב את ההעתק בצעד עם סיבוב העוקבים. מבקש תנועות נוספות רק אם הכיוון עדיין לא ברור.
settings-general-step_mounting_algorithm-quick = צעד מהיר
settings-general-step_mounting_algorithm-quick-description = מספיק צעד אחד. הכיוון המשוער של כל עוקב יוחל גם אם ההערכה אינה ודאית.
settings-general-step_mounting_algorithm-quick-warning = כיול בצעד מהיר עלול להיות פחות מדויק.
settings-general-step_mounting_algorithm-classic = קלאסי
settings-general-step_mounting_algorithm-classic-description = תואם ל-SlimeVR המקורי: מבצע אינטגרציה כפולה של התאוצה בחלון זמן מינימלי של 3 שניות ומשווה את העתק הקצוות.
settings-general-fk_settings-constraint_mode = פרופיל מגבלות מפרקים
settings-general-fk_settings-constraint_mode-description = בחרו בין מגבלות אנטומיות מופרדות לבין קונוסי המגבלות של SlimeVR המקורי לצורך השוואת A/B.
settings-general-fk_settings-constraint_mode-anatomical = משופר (אנטומי)
settings-general-fk_settings-constraint_mode-anatomical-description = מפריד את סבסוב הקרסול מהטיה פנימה/החוצה, מקשר את פיתול הברך לכיפוף, מפריד את כיפוף המרפק הצדי מסיבוב האמה, ומגביל מחדש את כפות הרגליים לאחר IK.
settings-general-fk_settings-constraint_mode-classic = קלאסי
settings-general-fk_settings-constraint_mode-classic-description = תואם לקונוסי המגבלות של SlimeVR המקורי (קונוס קרסול 55°, קונוס ברך 65°, ללא הגבלה מחדש של הקרסול לאחר IK).

## Tracker manual mounting setup
onboarding-manual_mounting = הרכבה ידנית
onboarding-manual_mounting-description = לחצו על כל עוקב ובחרו באיזה כיוון הוא מורכב
onboarding-manual_mounting-next = השלב הבא
onboarding-manual_mounting-automatic-title = כוונו אוטומטית
onboarding-manual_mounting-automatic-description = כיול הרכבה קבע את אלה. בחרו אחד כדי להגדיר את כיוונו ידנית.
onboarding-manual_mounting-assign_link-title = חסר עוקב?
onboarding-manual_mounting-assign_link-description = רק עוקבים המשויכים לחלק גוף מופיעים כאן

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = כיול ההרכבה
onboarding-automatic_mounting-description = כדי שהעוקבים יפעלו כראוי, עלינו להגדיר להם כיוון הרכבה שיתאים לאופן שבו הם מורכבים פיזית על גופכם.
onboarding-automatic_mounting-manual_mounting = הרכבה ידנית
onboarding-automatic_mounting-next = השלב הבא
onboarding-automatic_mounting-prev_step = השלב הקודם
onboarding-automatic_mounting-done-title = כיווני ההרכבה כוילו.
onboarding-automatic_mounting-done-description = כיול ההרכבה שלכם הושלם!
onboarding-automatic_mounting-done-restart = נסו שוב
onboarding-automatic_mounting-mounting_reset-title = כיול ההרכבה
onboarding-automatic_mounting-mounting_reset-step-0 = 1. כופפו את הברכיים בתנוחת "סקי" והטו את פלג הגוף העליון קדימה{ $feet ->
    [tiptoe] , תוך עמידה על קצות האצבעות
    *[flat] { "" }
    }. { $arms ->
    [forward] מתחו את הזרועות ישר קדימה לפניכם.
    [tpose_up] פרשו את הזרועות לצדדים בזווית של 90 מעלות.
    [tpose_down] הניחו לזרועות להיתלות לצידי הגוף.
    *[back] שמרו על הזרועות כפופות.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. לחצו על הכפתור "כיול הרכבה" והמתינו 3 שניות לפני שכיווני ההרכבה של העוקבים יתאפסו.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. עמדו על קצות האצבעות כששתי כפות הרגליים מצביעות קדימה. לחלופין, תוכלו לעשות זאת בישיבה על כיסא.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. לחצו על הכפתור "כיול כפות רגליים" והמתינו 3 שניות לפני שכיווני ההרכבה של העוקבים יתאפסו.
onboarding-automatic_mounting-preparation-title = הכנה
onboarding-automatic_mounting-preparation-v2-step-0 = 1. לחצו על הכפתור "איפוס מלא".
onboarding-automatic_mounting-preparation-v2-step-1 = 2. עמדו זקוף עם הידיים לצידי הגוף. הקפידו להביט ישר קדימה.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. החזיקו בתנוחה עד שטיימר 3 השניות יסתיים.
onboarding-automatic_mounting-preparation-v2-done = נראה שכבר ביצעתם איפוס מלא לאחרונה!
onboarding-automatic_mounting-preparation-example-front = עמדו זקוף, רגליים מקבילות, ידיים לצידי הגוף, והביטו קדימה.
onboarding-automatic_mounting-preparation-example-side = מהצד, שמרו על גב ישר ואל תישענו.
onboarding-automatic_mounting-preparation-example-wrong = אל תפשקו רגליים ואל תפרשו ידיים.
onboarding-automatic_mounting-return-home = סיום

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = חזרה לפרופורציות לפי קנה מידה
onboarding-manual_proportions-fine_tuning_button = כוונון עדין אוטומטי של הפרופורציות
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = אנא חברו משקפי VR כדי להשתמש בכוונון העדין האוטומטי
onboarding-manual_proportions-arms_from_controllers = הגדר אורך זרועות מהבקרים
onboarding-manual_proportions-arms_from_controllers-tip = ישר את הזרועות הצידה תוך החזקת הבקרים לפני סיום הספירה לאחור כדי להגדיר את אורך הזרוע והאמה.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = חבר משקפי VR ולפחות בקר במעקב אחד כדי למדוד את אורך הזרועות.
onboarding-manual_proportions-export = ייצוא פרופורציות
onboarding-manual_proportions-import = ייבוא פרופורציות
onboarding-manual_proportions-normal_increment = מרווח רגיל
onboarding-manual_proportions-precise_increment = מרווח מדויק
onboarding-manual_proportions-grouped_proportions = פרופורציות מקובצות
onboarding-manual_proportions-all_proportions = כל הפרופורציות
onboarding-manual_proportions-estimated_height = גובה משתמש משוער

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = חזרה לפרופורציות ידניות
onboarding-automatic_proportions-title = מדידת הגוף שלכם
onboarding-automatic_proportions-description = כדי שהעוקבים יפעלו כראוי, עלינו לדעת את אורך העצמות שלכם. הכיול הקצר הזה ימדוד זאת עבורכם.
onboarding-automatic_proportions-prev_step = השלב הקודם
onboarding-automatic_proportions-put_trackers_on-title = ענדו את העוקבים שלכם
onboarding-automatic_proportions-put_trackers_on-description = כדי לכייל את הפרופורציות שלכם, נשתמש בעוקבים ששייכתם זה עתה. ענדו את כל העוקבים; תוכלו לראות מהו כל עוקב באיור שמימין.
onboarding-automatic_proportions-put_trackers_on-next = כל העוקבים עליי
onboarding-automatic_proportions-requirements-title = דרישות

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = יש לכם לפחות מספיק עוקבים כדי לעקוב אחר כפות הרגליים (בדרך כלל 5 עוקבים).
    העוקבים ומשקפי ה-VR דולקים ונמצאים עליכם.
    העוקבים ומשקפי ה-VR מחוברים לשרת { -app-name } ופועלים כראוי (למשל ללא קרטועים, ניתוקים וכו').
    משקפי ה-VR מדווחים נתוני מיקום לשרת { -app-name } (בדרך כלל פירושו ש-SteamVR פועל ומחובר אל { -app-name } באמצעות מנהל ההתקן של SlimeVR ל-SteamVR).
    המעקב פועל ומייצג את התנועות שלכם במדויק (למשל, ביצעתם איפוס מלא והעצמות נעות בכיוון הנכון בעת בעיטה, התכופפות, ישיבה וכו').
onboarding-automatic_proportions-requirements-next = קראתי את הדרישות
onboarding-automatic_proportions-start_recording-title = התכוננו לזוז
onboarding-automatic_proportions-start_recording-description = כעת נקליט כמה תנוחות ותנועות מסוימות. ההנחיות יופיעו במסך הבא. היו מוכנים להתחיל מיד עם הלחיצה על הכפתור!
onboarding-automatic_proportions-start_recording-next = התחלת הקלטה
onboarding-automatic_proportions-recording-title = הקלטה
onboarding-automatic_proportions-recording-description-p0 = ההקלטה מתבצעת...
onboarding-automatic_proportions-recording-description-p1 = בצעו את התנועות המופיעות למטה:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = עמדו זקוף וסובבו את הראש במעגל.
    כופפו את הגב קדימה ורדו לכריעה. בזמן הכריעה, הביטו שמאלה ולאחר מכן ימינה.
    סובבו את פלג הגוף העליון שמאלה (נגד כיוון השעון), ואז הושיטו יד מטה לכיוון הרצפה.
    סובבו את פלג הגוף העליון ימינה (בכיוון השעון), ואז הושיטו יד מטה לכיוון הרצפה.
    סובבו את האגן בתנועה מעגלית כאילו אתם מסובבים חישוק הולה הופ.
    אם נותר זמן בהקלטה, תוכלו לחזור על שלבים אלה עד לסיומה.
onboarding-automatic_proportions-recording-processing = מעבד את התוצאה

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] נותרה שנייה אחת
    *[other] נותרו { $time } שניות
    }
onboarding-automatic_proportions-verify_results-title = אמת את התוצאות
onboarding-automatic_proportions-verify_results-description = אנא בדוק את התוצאות, האם התוצאות נראות נכון?
onboarding-automatic_proportions-verify_results-results = תוצאות הקלטה
onboarding-automatic_proportions-verify_results-processing = מעבד את התוצאה
onboarding-automatic_proportions-verify_results-redo = הקלט מחדש
onboarding-automatic_proportions-verify_results-confirm = הם נכונים
onboarding-automatic_proportions-done-title = הגוף שלך נמדד ונשמר
onboarding-automatic_proportions-done-description = תהליך כיול פרופורציות הגוף שלך הושלם!
onboarding-automatic_proportions-error_modal-v2 = <b>אזהרה:</b> אירעה שגיאה בעת הערכת הפרופורציות!
    סביר להניח שמדובר בבעיית כיול הרכבה. ודאו שהמעקב פועל כראוי לפני שתנסו שוב.
    אנא <docs>עיינו בתיעוד</docs> או הצטרפו ל-<discord>Discord</discord> שלנו לקבלת עזרה ^_^
onboarding-automatic_proportions-error_modal-confirm = הבנתי!
onboarding-automatic_proportions-smol_warning = הגובה שהגדרתם ({ $height }) נמוך מהגובה המינימלי המותר ({ $minHeight }).
    <b>אנא בצעו את המדידות מחדש וודאו שהן נכונות.</b>
onboarding-automatic_proportions-smol_warning-cancel = חזרה

## User height calibration
onboarding-user_height-title = מה הגובה שלכם?
onboarding-user_height-need_head_tracker = נדרשים משקפי VR ובקרים עם מעקב מיקום כדי לבצע את הכיול.
onboarding-user_height-calculate = חשב את הגובה שלי אוטומטית
onboarding-user_height-error_bounds = הערך שהוזן גבוה או נמוך מדי
onboarding-user_height-error_format = פורמט קלט שגוי
onboarding-user_height-next_step = שמירה והמשך
onboarding-user_height-manual-proportions = פרופורציות ידניות
onboarding-user_height-calibration-title = התקדמות הכיול
onboarding-user_height-calibration-RECORDING_FLOOR = הניחו בקר אחד על הרצפה לחצי שנייה. חכו לאות לפני שתקומו.
onboarding-user_height-calibration-WAITING_FOR_RISE = קומו לאט ואז הביטו ישר קדימה.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = חזרו לעמידה והביטו קדימה
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = ודאו שהראש שלכם מאוזן
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = אל תסתכלו לרצפה
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = אל תסתכלו גבוה מדי
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = הבקר פונה כלפי מעלה. הניחו אותו במאוזן על הרצפה או השעינו את קצהו על הרצפה.
onboarding-user_height-calibration-RECORDING_HEIGHT = עמדו זקוף בלי לזוז במשך שנייה אחת.
onboarding-user_height-calibration-DONE = הצלחה!
onboarding-user_height-calibration-ERROR_TIMEOUT = הזמן שהוקצב למדידה נגמר. בדקו את גובה הרצפה במציאות המדומה ואת המעקב אחר משקפי ה-VR והבקר, ואז נסו שוב.
onboarding-user_height-calibration-ERROR_TOO_HIGH = גובה המשתמש שזוהה גבוה מדי, נסו שוב.
onboarding-user_height-calibration-ERROR_TOO_SMALL = גובה המשתמש שזוהה נמוך מדי. הקפידו לעמוד זקוף ולהביט קדימה בסיום הכיול.
onboarding-user_height-calibration-error = הכיול נכשל
onboarding-user_height-manual-tip = בזמן התאמת הגובה, נסו תנוחות שונות ובדקו כיצד השלד תואם לגוף שלכם.
onboarding-user_height-reset-warning = <b>אזהרה:</b> פעולה זו תאפס את הפרופורציות שלכם כך שיתבססו על הגובה שלכם.
    האם אתם בטוחים שברצונכם לעשות זאת?

## Home
home-settings = הגדרות דף הבית
home-settings-close = סגור
home-connection_group-wifi = עוקבי Wi-Fi
home-connection_group-driver = התקני VR
home-connection_group-vmc = עוקבי VMC
home-connection_group-vrc = עוקבי VRChat OSC
home-new_trackers-count =
    { $count ->
    [one] עוקב חדש אחד
    *[other] { $count } עוקבים חדשים
    }
home-new_trackers-pill = { $count } חדשים
home-new_trackers-add = הוספה
home-new_trackers-add_all = הוספת הכול
home-new_trackers-adding = מתחבר…
home-new_trackers-ignore = התעלמו עד להפעלה מחדש של { -app-name }
home-new_trackers-official_board = עוקב SlimeVR
home-no_trackers-title = אין עוקבים מחוברים
home-no_trackers-description = חבר גשש או הפעל את הגששים הקיימים שלך כדי להתחיל
home-no_trackers-connect = חבר גששים
home-no_trackers-guide = הצג מדריך הגדרה

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = טלמטריה חיה
tracker-connection-dongle_settings = הגדרות דונגל
tracker-connection-collapse = כווץ קבוצה
tracker-connection-expand = הרחב קבוצה

## Trackers Still On notification
trackers_still_on-modal-title = גששים עדיין פועלים
trackers_still_on-modal-description = גשש אחד או יותר עדיין פועלים.
    האם לצאת מ-{ -app-name } בכל זאת?
trackers_still_on-modal-confirm = יציאה מ-{ -app-name }
trackers_still_on-modal-cancel = רגע...

## Firmware tool globals
firmware_tool-next_step = השלב הבא
firmware_tool-previous_step = השלב הקודם
firmware_tool-ok = נראה טוב
firmware_tool-retry = נסה שוב
firmware_tool-select_all = בחר את כל הגששים
firmware_tool-loading = מתחבר לשרת

## Firmware tool Steps
firmware_tool = כלי קושחה ל-DIY
firmware_tool-description = מאפשר להגדיר ולצרוב קושחה לגששי ה-DIY שלך
firmware_tool-not_available = אופס, כלי הקושחה אינו זמין כרגע. נסה שוב מאוחר יותר!
firmware_tool-not_compatible = כלי הקושחה אינו תואם לגרסה זו של השרת. נא לעדכן את השרת!
firmware_tool-select_source = בחר את הקושחה לצריבה
firmware_tool-select_source-description = בחר את הקושחה שברצונך לצרוב על הלוח שלך
firmware_tool-select_source-error = לא ניתן לטעון מקורות
firmware_tool-select_source-board_type = סוג לוח
firmware_tool-select_source-firmware = מקור קושחה
firmware_tool-select_source-version = גרסת קושחה
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = פיתוח
firmware_tool-select_source-latest = האחרונה
firmware_tool-select_source-prerelease = קדם-הפצה
firmware_tool-select_source-not_selected = לא נבחר מקור
firmware_tool-select_source-no_boards = אין לוחות זמינים עבור מקור זה
firmware_tool-select_source-no_versions = אין גרסאות זמינות עבור מקור זה
firmware_tool-board_defaults = הגדר את הלוח שלך
firmware_tool-board_defaults-description = הגדר את הפינים או ההגדרות המתאימות לחומרה שלך
firmware_tool-board_defaults-add = הוסף

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = הסר
firmware_tool-board_defaults-reset = אפס לברירת המחדל
firmware_tool-board_defaults-error-required = שדה חובה
firmware_tool-board_defaults-error-format = פורמט לא תקין
firmware_tool-board_defaults-error-format-number = אינו מספר
firmware_tool-flash_method_step = שיטת צריבה
firmware_tool-flash_method_step-description = בחר את שיטת הצריבה שברצונך להשתמש בה
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = השתמש בשיטת עדכון אלחוטי (OTA). הגשש ישתמש ב-Wi-Fi כדי לעדכן את הקושחה שלו. פועל רק בגששים שכבר הוגדרו.
firmware_tool-flash_method_step-ota-info = אנו משתמשים בפרטי ה-Wi-Fi שלך כדי לצרוב את הגשש ולוודא שהכול עבד כשורה.
    <b>איננו שומרים את פרטי ה-Wi-Fi שלך!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = השתמש בכבל USB כדי לעדכן את הגשש שלך.
firmware_tool-flashbtn_step = לחץ על כפתור ה-Boot
firmware_tool-flashbtn_step-description = לפני המעבר לשלב הבא, יש כמה דברים שעליך לעשות
firmware_tool-flashbtn_step-board_SLIMEVR = כבה את הגשש, הסר את המארז (אם יש), חבר את כבל ה-USB למחשב שלך, ולאחר מכן בצע את השלבים המתאימים לגרסת לוח ה-SlimeVR שלך:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = הפעל את הגשש תוך כדי קיצור משטח ה-FLASH המלבני השני מהקצה בצד העליון של הלוח אל מגן המתכת של המיקרו-בקר. נורית ה-LED של הגשש אמורה להבהב הבהוב קצר.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = הפעל את הגשש תוך כדי קיצור משטח ה-FLASH העגול בצד העליון של הלוח אל מגן המתכת של המיקרו-בקר. נורית ה-LED של הגשש אמורה להבהב הבהוב קצר.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = הפעל את הגשש תוך כדי לחיצה על כפתור ה-FLASH בצד העליון של הלוח. נורית ה-LED של הגשש אמורה להבהב הבהוב קצר.
firmware_tool-flashbtn_step-board_OTHER = לפני הצריבה, ככל הנראה יהיה עליך להעביר את הגשש למצב bootloader.
    ברוב המקרים, משמעות הדבר היא לחיצה על כפתור ה-boot בלוח לפני תחילת תהליך הצריבה.
    אם תהליך הצריבה נכשל עקב פסק זמן כבר בהתחלה, כנראה שהגשש לא היה במצב bootloader.
    עיין בהוראות הצריבה של הלוח שלך כדי ללמוד כיצד להיכנס למצב bootloader.
firmware_tool-flash_method_ota-title = צריבה דרך Wi-Fi
firmware_tool-flash_method_ota-devices = התקני OTA שזוהו:
firmware_tool-flash_method_ota-no_devices = אין לוחות שניתן לעדכן באמצעות OTA, ודא שבחרת את סוג הלוח הנכון
firmware_tool-flash_method_serial-title = צריבה דרך USB
firmware_tool-flash_method_serial-wifi = פרטי Wi-Fi:
firmware_tool-flash_method_serial-devices-label = התקנים טוריים שזוהו:
firmware_tool-flash_method_serial-devices-placeholder = בחר התקן טורי
firmware_tool-flash_method_serial-unknown_device = { $name } (לא מזוהה)
firmware_tool-flash_method_serial-no_devices = לא זוהו התקנים טוריים תואמים, ודא שהגשש מחובר
firmware_tool-build_step = בנייה
firmware_tool-build_step-description = הקושחה נבנית כעת, אנא המתן
firmware_tool-flashing_step = צריבה
firmware_tool-flashing_step-description = הגששים שלך נצרבים כעת, נא לפעול לפי ההוראות על המסך
firmware_tool-flashing_step-warning-v2 = אל תנתק או תכבה את הגשש במהלך תהליך ההעלאה אלא אם נאמר לך לעשות זאת, הדבר עלול להפוך את הלוח ללא שמיש
firmware_tool-flashing_step-flash_more = צרוב גששים נוספים
firmware_tool-flashing_step-exit = יציאה

## firmware tool build status
firmware_tool-build-QUEUED = ממתין לבנייה...
firmware_tool-build-CREATING_BUILD_FOLDER = יוצר את תיקיית הבנייה
firmware_tool-build-DOWNLOADING_SOURCE = מוריד את קוד המקור
firmware_tool-build-EXTRACTING_SOURCE = מחלץ את קוד המקור
firmware_tool-build-BUILDING = בונה את הקושחה
firmware_tool-build-SAVING = שומר את הבנייה
firmware_tool-build-DONE = הבנייה הושלמה
firmware_tool-build-ERROR = לא ניתן לבנות את הקושחה

## Firmware update status
firmware_update-status-DOWNLOADING = מוריד את הקושחה
firmware_update-status-NEED_MANUAL_REBOOT-v2 = נא לכבות את הגשש ולהדליק אותו מחדש
firmware_update-status-AUTHENTICATING = מאמת מול ה-MCU
firmware_update-status-UPLOADING = מעלה את הקושחה
firmware_update-status-SYNCING_WITH_MCU = מסנכרן מול ה-MCU
firmware_update-status-REBOOTING = מחיל את העדכון
firmware_update-status-PROVISIONING = מגדיר פרטי Wi-Fi
firmware_update-status-DONE = העדכון הושלם!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = לא ניתן למצוא את ההתקן
firmware_update-status-ERROR_TIMEOUT = תם הזמן הקצוב לתהליך העדכון
firmware_update-status-ERROR_DOWNLOAD_FAILED = לא ניתן להוריד את הקושחה
firmware_update-status-ERROR_AUTHENTICATION_FAILED = לא ניתן לאמת מול ה-MCU
firmware_update-status-ERROR_UPLOAD_FAILED = לא ניתן להעלות את הקושחה
firmware_update-status-ERROR_PROVISIONING_FAILED = לא ניתן להגדיר את פרטי ה-Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = שיטת העדכון אינה נתמכת
firmware_update-status-ERROR_UNKNOWN = שגיאה לא ידועה

## Dedicated Firmware Update Page
firmware_update-title = עדכון קושחה
firmware_update-devices = התקנים זמינים
firmware_update-devices-description = בחר את הגששים שברצונך לעדכן לגרסה האחרונה של קושחת SlimeVR.
firmware_update-no_devices = ודא שהגששים שברצונך לעדכן דולקים ומחוברים ל-Wi-Fi!
firmware_update-changelog-title = מעדכן לגרסה { $version }
firmware_update-looking_for_devices = מחפש התקנים לעדכון...
firmware_update-retry = נסה שוב
firmware_update-update = עדכן גששים נבחרים
firmware_update-exit = יציאה

## Tray Menu
tray_menu-show = הצג
tray_menu-hide = הסתר
tray_menu-quit = יציאה

## First exit modal
tray_or_exit_modal-title = מה כפתור הסגירה צריך לעשות?

# Multiline text
tray_or_exit_modal-description = בחר אם לצאת מהשרת או למזער אותו למגש המערכת בעת לחיצה על כפתור הסגירה.

    תוכל לשנות זאת מאוחר יותר בהגדרות הממשק!
tray_or_exit_modal-radio-exit = צא בסגירה
tray_or_exit_modal-radio-tray = מזער למגש המערכת
tray_or_exit_modal-submit = שמור
tray_or_exit_modal-cancel = ביטול

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = אזהרות תצורה של VRChat
vrc_config-page-desc = דף זה מציג את מצב הגדרות ה-VRChat שלך ומראה אילו הגדרות אינן תואמות ל-{ -app-name }. מומלץ מאוד לתקן את כל האזהרות המופיעות כאן לחוויית המשתמש הטובה ביותר עם { -app-name }.
vrc_config-page-help = לא מוצא את ההגדרות?
vrc_config-page-help-desc = עיין <a>בתיעוד שלנו בנושא זה!</a>
vrc_config-page-big_menu = מעקב ו-IK (תפריט גדול)
vrc_config-page-big_menu-desc = הגדרות הקשורות ל-IK בתפריט ההגדרות הגדול
vrc_config-page-wrist_menu = מעקב ו-IK (תפריט פרק כף היד)
vrc_config-page-wrist_menu-desc = הגדרות הקשורות ל-IK בתפריט ההגדרות הקטן (תפריט פרק כף היד)
vrc_config-on = מופעל
vrc_config-off = כבוי
vrc_config-setting_name = שם הגדרה ב-VRChat
vrc_config-recommended_value = ערך מומלץ
vrc_config-current_value = ערך נוכחי
vrc_config-mute = השתק אזהרה
vrc_config-mute-btn = השתק
vrc_config-unmute-btn = בטל השתקה
vrc_config-legacy_mode = השתמש בפתרון IK מדור קודם
vrc_config-disable_shoulder_tracking = השבת מעקב כתפיים
vrc_config-tracker_model = מודל גשש FBT
vrc_config-avatar_measurement_type = מדידת אווטאר
vrc_config-calibration_visuals = הצג עזרים חזותיים לכיול
vrc_config-user_height = גובה אמיתי של המשתמש
vrc_config-spine_mode = מצב עמוד השדרה ב־FBT
vrc_config-spine_mode-UNKNOWN = לא ידוע
vrc_config-spine_mode-LOCK_HIP = נעילת האגן
vrc_config-spine_mode-LOCK_HEAD = נעילת הראש
vrc_config-spine_mode-LOCK_BOTH = נעילת שניהם
vrc_config-tracker_model-UNKNOWN = לא ידוע
vrc_config-tracker_model-AXIS = ציר
vrc_config-tracker_model-BOX = קופסה
vrc_config-tracker_model-SPHERE = כדור
vrc_config-tracker_model-SYSTEM = מערכת
vrc_config-avatar_measurement_type-UNKNOWN = לא ידוע
vrc_config-avatar_measurement_type-HEIGHT = גובה
vrc_config-avatar_measurement_type-ARM_SPAN = מוטת זרועות

## Error collection consent modal
error_collection_modal-title = האם נוכל לאסוף שגיאות?
error_collection_modal-subtitle = שיתוף שגיאות עוזר לנו למצוא ולתקן באגים מהר יותר.
error_collection_modal-change_later = תוכל לשנות הגדרה זו מאוחר יותר במקטע התנהגות בדף ההגדרות.
error_collection_modal-confirm = אני מסכים
error_collection_modal-cancel = איני מעוניין

## Crash screen
crash_screen-title = משהו השתבש
crash_screen-description = הממשק קרס. טעינה מחדש בדרך כלל פותרת זאת. אם תדווח על בעיה זו, כלול את מזהה השגיאה שלהלן.
crash_screen-event_id = מזהה שגיאה: { $id }
crash_screen-copy = העתק מזהה שגיאה
crash_screen-reload = טען מחדש

## Tracking checklist section
tracking_checklist = רשימת בדיקות למעקב
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = הגדרות רשימת הבדיקות למעקב
tracking_checklist-settings-close = סגור

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = כווץ רשימת בדיקות
tracking_checklist-expand = הרחב רשימת בדיקות
tracking_checklist-status-incomplete = ההכנות לא הושלמו
tracking_checklist-status-partial =
    { $count ->
    [one] יש לך אזהרה אחת!
    *[other] יש לך { $count } אזהרות!
    }
tracking_checklist-status-complete = אתה מוכן לשימוש ב-{ -app-name }!
tracking_checklist-MOUNTING_METHOD = בחר שיטת כיול הצמדה
tracking_checklist-MOUNTING_METHOD-desc = בחר כיצד הגששים שלך יכוילו בהתאם לאופן הצמדתם לגופך.
tracking_checklist-MOUNTING_METHOD-settings_desc = מוצג כאשר לא בחרת שיטת כיול הצמדה.
tracking_checklist-MOUNTING_CALIBRATION = בצע כיול הצמדה
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = מוצג כאשר הגששים שלך זקוקים לכיול הצמדה.
tracking_checklist-FEET_MOUNTING_CALIBRATION = בצע כיול הצמדת רגליים
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = מוצג כאשר גששי הרגליים שלך זקוקים לכיול הצמדה.
tracking_checklist-FULL_RESET = בצע איפוס מלא
tracking_checklist-FULL_RESET-desc = חלק מהגששים זקוקים לביצוע איפוס.
tracking_checklist-FULL_RESET-settings_desc = מוצג כאשר חלק מהגששים שלך זקוקים לאיפוס מלא.
tracking_checklist-STEAMVR_DISCONNECTED = התחבר אל SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR אינו פועל, או שטרם חיברת את הקסדה שלך אל SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = מוצג כאשר SteamVR אינו פועל או שמנהל ההתקן של SlimeVR אינו נטען.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = מנהל ההתקן נחסם על ידי SteamVR עקב קריסה קודמת של SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = מנהל ההתקן מושבת בהגדרות SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = מנהל ההתקן אינו מותקן.
tracking_checklist-STEAMVR_DISCONNECTED-open = הפעל את SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = הפעל מנהל התקן
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = מנהל ההתקן הופעל. יש להפעיל את SteamVR ידנית, או להפעיל אותו מחדש אם הוא כבר פועל.
tracking_checklist-STEAMVR_HANDS_ENABLED = גששי הידיים מופעלים
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = הפעלת את גששי הידיים הווירטואליים של SteamVR. הדבר יגרום לכך שקלט הכפתורים לא יעבוד ב-SteamVR ובמשחקים.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = מוצג כאשר הידיים שלך מנותבות אל SteamVR/Monado באופן שמחליף את הקלט מהבקרים האמיתיים שלך.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = השבת אותם
tracking_checklist-STEAMVR_OSC_TRACKERS = בדיקת הפלט של SteamVR ושל OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = מנהל ההתקן של SteamVR מחובר. אם אתם משתמשים רק בגששי SteamVR, כבו את גששי OSC כדי שהגששים לא יופיעו פעמיים ב-VRChat.
tracking_checklist-STANDABLE_INSTALLED = Standable מותקן
tracking_checklist-STANDABLE_INSTALLED-desc = Standable גורם לעיתים קרובות לבעיות מעקב בשימוש לצד { -app-name }. מומלץ להסיר את התקנת Standable לחלוטין ב-Steam כדי למנוע בעיות.
    יש לסגור את SteamVR לפני הסרת Standable ב-Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = מוצג כאשר Standable מותקן, מכיוון שהוא גורם לעיתים קרובות לבעיות מעקב עם { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = כיול הגששים
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = לא בוצע כיול לגששים. הנח את הגששים (המודגשים בצהוב) על משטח יציב למשך מספר שניות.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = מוצג כאשר הגששים עדיין צריכים לנוח על משטח יציב לצורך כיול.
tracking_checklist-TRACKER_ERROR = גששים עם שגיאות
tracking_checklist-TRACKER_ERROR-desc = בחלק מהגששים אירעה שגיאה. הפעל מחדש את הגששים המודגשים בצהוב.
tracking_checklist-TRACKER_ERROR-settings_desc = מוצג כאשר גשש מדווח על שגיאה ויש להפעיל אותו מחדש.
tracking_checklist-VRCHAT_SETTINGS = הגדרת אפשרויות VRChat
tracking_checklist-VRCHAT_SETTINGS-desc = הגדרות ה-VRChat שלך אינן תקינות! הדבר עלול לפגוע באיכות המעקב.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = מוצג כאשר הגדרות VRChat עלולות לפגוע באיכות המעקב.
tracking_checklist-VRCHAT_SETTINGS-open = עבור לאזהרות VRChat
tracking_checklist-UNASSIGNED_HMD = קסדת ה-VR לא משויכת לראש
tracking_checklist-UNASSIGNED_HMD-desc = יש לשייך את קסדת ה-VR כגשש ראש.
tracking_checklist-UNASSIGNED_HMD-settings_desc = מוצג כאשר קסדת ה-VR אינה משויכת לראש.
tracking_checklist-NETWORK_PROFILE_PUBLIC = שינוי פרופיל הרשת
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] פרופיל הרשת שלך מוגדר כעת כציבורי ({ $adapters }).
    הגדרה זו אינה מומלצת לתפקוד תקין של { -app-name }.
    <PublicFixLink>צפה כאן כיצד לתקן זאת.</PublicFixLink>
    *[other] חלק ממתאמי הרשת שלך מוגדרים כציבוריים:
    { $adapters }
    הגדרה זו אינה מומלצת לתפקוד תקין של { -app-name }.
    <PublicFixLink>צפה כאן כיצד לתקן זאת.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = פתח את לוח הבקרה
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = מוצג כאשר מתאם רשת מוגדר כציבורי, מצב שעלול למנוע מהגששים להתחבר.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = הגדרת כיול רציף
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = הפעל כיול רציף כדי להפחית סחיפת סבסוב של גששי IMU בעלי 6 צירים
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = מוצג כאשר הכיול הרציף אינו מופעל.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = פתח את הגדרות הכיול הרציף
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = הפעלת נתוני מעקב OSC של VRChat
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat מחובר, אך אינו שולח חזרה את נתוני המעקב של הראש והידיים שלך. הפעל את מתג נתוני המעקב של OSC בהגדרות VRChat. <OscTrackingLink>צפה כיצד להפעיל זאת.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = מוצג כאשר VRChat מחובר אך אינו שולח חזרה את נתוני המעקב של הראש והידיים.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = עבור להגדרות OSC של VRChat
tracking_checklist-ignore = התעלם
preview-recenter_mocap = מרכז מחדש מצב לכידת תנועה
preview-disable_render = השבת רינדור
preview-disabled_render = הרינדור מושבת
preview-render_mode = שנה מצב רינדור
preview-reset_camera = אפס מצלמה
preview-tracking = תצוגה מקדימה של מעקב בתלת־ממד
preview-camera_controls = מקשי החצים מסובבים את התצוגה, ולחיצה על Shift עם החצים מזיזה אותה. מקשי הפלוס והמינוס משנים את ההגדלה. לאיפוס המצלמה יש ללחוץ על Home.
toolbar-mounting_calibration = כיול ההרכבה
toolbar-mounting_calibration-pick_method = בחר שיטת הרכבה
toolbar-mounting_calibration-default = גוף
toolbar-mounting_calibration-feet = רגל
toolbar-mounting_calibration-toes = בהונות
toolbar-mounting_calibration-fingers = אצבעות
toolbar-drift_reset = איפוס סחיפה
toolbar-assigned_trackers =
    { $count ->
    [one] גשש { $count } משויך
    *[other] { $count } גששים משויכים
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] גשש { $count } לא משויך
    *[other] { $count } גששים לא משויכים
    }

## Native app
titlebar-restore = שחזר חלון
navbar-checklist = רשימת בדיקה
navbar-more = עוד
navbar-vr_mode = מצב VR
sidebar-skeleton = שלד תלת-ממדי
sidebar-skeleton-unavailable = תצוגה מקדימה של השלד אינה זמינה
sidebar-resize = שינוי גודל החלונית הימנית
settings-sidebar-resize = שינוי גודל תפריט ההגדרות
proportions-preview-resize = שינוי גודל התצוגה המקדימה התלת-ממדית
sidebar-hide = הסתרת החלונית הימנית
sidebar-show = הצגת החלונית הימנית
bvh-save_path = נתיב קובץ BVH
home-connection_group-hid = גששי HID
home-connection_group-dongle = דונגל #{ $id }
home-no_assigned_trackers-title = אין גששים משויכים
home-no_assigned_trackers-description = שייך את הגששים שלך כדי להציג אותם ברשימה זו.
tracker-table-column-signal = פינג / RSSI
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = אין טלמטריית רדיו עדכנית
tracker-continuous_calibration-locked = הכיול הרציף נעול
tracking_checklist-FIRMWARE_UPDATE = עדכון קושחת הגששים

## Native settings
settings-section-select = מקטע הגדרות
settings-host-feature_unavailable = { $feature } אינו זמין במארח זה.
settings-host-service_unavailable = מארח זה אינו מספק שירות הגדרות.
settings-profiles-active_badge = פעיל
settings-profiles-no_active = אין פרופיל פעיל
settings-interface-behavior-start_on_boot = הפעל בעת הכניסה למערכת
settings-interface-behavior-performance = ביצועים
settings-interface-behavior-fast_mode = מצב מהיר
settings-interface-behavior-fast_mode-description = רענן את הממשק החי בתדירות גבוהה יותר.
settings-home-trackers = הצג גששים
settings-home-trackers-assigned = גששים משויכים
settings-home-trackers-all = כל הגששים
settings-keybinds-delay_ms = השהיה (אלפיות שנייה)
settings-keybinds-edit = ערוך
settings-keybinds-empty = אין פעולות קיצור רשומות.
settings-keybinds-record = הקלט קיצור
settings-keybinds-unbound = לא מוקצה
settings-tracking-filtering-description = אזן בין הפחתת רעידות לבין השהיית מעקב.
settings-tracking-position_constraints = מיקום ואילוצים
settings-trackers-calibration_group = מגנטומטר וכיול
settings-trackers-calibration_mode = מצב כיול
settings-trackers-drift_compensation = פיצוי סחיפה
settings-value-seconds = { $label } (שניות)
settings-resets-delays = השהיות איפוס
settings-resets-delays-description = זמן להתמקמות לפני כל איפוס.
settings-resets-tap = הקשה לאיפוס
settings-resets-tap-description = הפעל מחוות איפוס בגששים נתמכים.
settings-routing-cell-fixed = קבוע
settings-routing-cell-na = לא רלוונטי
settings-routing-output-driver_short = דרייבר
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = שלח ראש
settings-osc-vrchat-send_toes = שלח בהונות
settings-osc-vrchat-use_oscquery = גילוי באמצעות OSCQuery
settings-osc-vmc-avatar-pick = בחר אווטאר (.vrm או .glb)…
settings-osc-vmc-avatar-clear = נקה אווטאר
settings-osc-vmc-avatar-none = לא נטען אווטאר VRM
vrc_config-badge-matches = תואם
vrc_config-badge-muted = מושתק
vrc_config-badge-review = לבדיקה
vrc_config-empty = אין הגדרות לבדיקה.
settings-serial-auto = אוטומטי
settings-serial-baud = { $baud } באוד
settings-serial-connect_tracker = חבר גשש באמצעות USB ובחר את היציאה הטורית שלו.
settings-serial-connection_failed = החיבור הטורי נכשל
settings-serial-device_disconnected = הגשש שנבחר התנתק.
settings-serial-device_info = פרטי מכשיר
settings-serial-factory_reset-confirm = לאפס את { $tracker } להגדרות יצרן?
settings-serial-factory_reset-loss = פרטי ה-Wi-Fi ונתוני הכיול של הגשש יימחקו.
settings-serial-unavailable = מארח זה אינו מספק מסוף טורי.
settings-serial-waiting_output = ממתין לפלט טורי.
settings-logs-level-all = כל הרמות
settings-logs-level-trace = מעקב
settings-logs-matches_empty = אין רשומות יומן התואמות לרמה שנבחרה.
settings-logs-unavailable = הזרמת יומנים אינה זמינה במארח זה.
settings-config-title = תצורה
settings-config-description = הצג את התצורה הנוכחית או פתח את התיקייה המכילה את קבציה.
settings-config-inspect = הצג JSON גולמי
settings-config-refresh = רענן JSON גולמי
settings-config-hide = הסתר JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = הצג את { -app-name }
tray-quit = צא מ-{ -app-name }
tray-tooltip = שרת { -app-name }
exit_warning-title = גששים עדיין מחוברים
exit_warning-description =
    { $count ->
    [one] גשש אחד מחובר כעת. סגירת { -app-name } תעצור את המעקב.
    *[other] { $count } גששים מחוברים כעת. סגירת { -app-name } תעצור את המעקב.
    }
exit_warning-confirm = צא בכל זאת
exit_warning-minimize = מזער למגש המערכת
exit_warning-cancel = ביטול
exit_warning-disable = אל תתריע שוב כשגששים מחוברים
settings-continuous_calibration-unavailable = לא זמין
settings-continuous_calibration-use_pose = השתמש בתנוחה
settings-continuous_calibration-reset_pose = אפס תנוחה
settings-continuous_calibration-hide_poses = הסתר אפשרויות תנוחת מנוחה
settings-continuous_calibration-loading = טוען את הגדרות הכיול הרציף…
settings-continuous_calibration-settings_unavailable = הגדרות הכיול הרציף אינן זמינות.
settings-continuous_calibration-save_error = לא ניתן לשמור את הגדרות הכיול הרציף.
settings-continuous_calibration-debug-report = דוח אבחון
settings-continuous_calibration-debug-copied = הועתק
settings-continuous_calibration-debug-copy_requested = העתקה התבקשה
settings-continuous_calibration-debug-copy_failed = לא ניתן להעתיק. סמן את הדוח כדי להעתיק אותו ידנית.
settings-continuous_calibration-debug-no_corrections = לא דווחו תיקוני גששים.
settings-continuous_calibration-recorder-get_into_position = התמקם בתנוחה
settings-continuous_calibration-recorder-cancelled = הקלטת התנוחה בוטלה.
settings-continuous_calibration-recorder-unavailable = הקלטת תנוחה אינה זמינה.
settings-continuous_calibration-recorder-already_running = הקלטת תנוחה כבר מתבצעת.
settings-continuous_calibration-recorder-start_error = לא ניתן להתחיל בהקלטת תנוחה.
settings-continuous_calibration-recorder-cancel_error = לא ניתן לבטל את הקלטת התנוחה.
tracking_checklist-checking = בודק את הגדרת המעקב…
tracking_checklist-status-checking = בודק
tracking_checklist-status-clear = אין צורך בפעולה
tracking_checklist-status-required = נדרש
tracking_checklist-status-blocked = חסום על ידי שלב קודם
tracking_checklist-status-warning = מומלץ
tracking_checklist-muted_session = מושתק להפעלה זו
tracking_checklist-muted_permanent = מושתק לצמיתות
tracking_checklist-mute_session = השתק להפעלה זו
tracking_checklist-mute_permanent = השתק לצמיתות
tracking_checklist-muted_steps = שלבים מושתקים ({ $count })
tracking_checklist-muted_empty = אין שלבים מושתקים.
tracking_checklist-permanent_unavailable = השתקות קבועות אינן זמינות. השתקות זמניות נשמרות עד לסיום ההפעלה.
tracking_checklist-error-open_network = לא ניתן לפתוח את הגדרות הרשת.
tracking_checklist-error-run_action = לא ניתן להריץ פעולה זו.
tracking_checklist-error-save_mute = לא ניתן לשמור השתקה זו ברשימת הבדיקה.
vr_mode-unavailable_count = לא זמין: { $count }
vr_mode-status_summary = סיכום מצב הגששים
onboarding-assign_trackers-update_error = לא ניתן לעדכן את שיוכי הגששים.
onboarding-assign_trackers-stale = הגשש או הפרופיל הפעיל השתנו. בחר את הגשש שוב.
onboarding-assign_trackers-replace_title = להחליף את הגשש המשויך ל-{ $part }?
onboarding-assign_trackers-replace_desc = השיוך של { $tracker } יבוטל.
onboarding-assign_trackers-replace_confirm = החלף גשש
onboarding-assign_trackers-changed = הגשש המשויך השתנה. בחר את חלק הגוף שוב.
onboarding-assign_trackers-reset_desc = השיוך של כל הגששים המשויכים יבוטל.
onboarding-save_error = לא ניתן לשמור את ההגדרה. נסה שוב.
onboarding-confirm_error = לא ניתן לפתוח את אישור ההגדרה.
onboarding-wifi-unavailable = הגדרת Wi-Fi דרך USB אינה זמינה בהפעלה זו.
onboarding-wifi-generic_error = לא ניתן להגדיר את הגשש דרך USB.
onboarding-wifi-password_min = הזן לפחות 8 בתים, או השאר את הסיסמה ריקה עבור רשת פתוחה.
calibration-unit-metric = מטרי (ס"מ)
calibration-unit-imperial = אימפריאלי (רגל, אינץ')
calibration-height-measure_vr = מדידה ב-VR
calibration-height-measured = הגובה נמדד והוחל.
calibration-height-no_progress = התבקש כיול גובה. לא דווחה התקדמות בזמן אמת.
calibration-height-manual = הזן גובה ידנית
calibration-height-feet = רגל
calibration-height-inches = אינצ'ים
calibration-height-cm = סנטימטרים
calibration-height-apply = החל גובה
calibration-height-unavailable = החלת גובה שהוזן אינה זמינה בהפעלה זו.
calibration-height-devices_required = כדי למדוד גובה ב־VR, חברו קסדת VR ולפחות בקר אחד שתומך במעקב אחר מיקום.
calibration-height-replace_title = להחליף את פרופורציות הגוף המותאמות אישית?
calibration-height-replace_desc = התאמת קנה מידה לפי גובה מחליפה את אורכי העצמות המותאמים אישית בפרופורציות המבוססות על הגובה שלך.
calibration-height-replace_confirm = החלף פרופורציות
calibration-height-apply_error = לא ניתן היה להחיל את הגובה שלך.
calibration-height-start_error = לא ניתן היה להתחיל את כיול הגובה.
calibration-height-cancel_error = לא ניתן היה לבטל את כיול הגובה.
calibration-height-standing = גובה בעמידה
calibration-height-eye = גובה העיניים בעמידה
calibration-height-estimated = משוער
calibration-height-manual_source = הוזן ידנית
calibration-height-measured_source = נמדד ב־VR
calibration-height-unknown = המקור לא ידוע
calibration-height-from_skeleton = לפי השלד
calibration-height-tip = השינויים נשמרים אוטומטית. אורכי העצמות לא ישתנו עד שתתאים מחדש את קנה המידה.
calibration-height-clear = ניקוי הגובה בעמידה
calibration-height-save = שמירת הערך המוצג
calibration-height-scale_standing = התאמת קנה המידה לפי הגובה בעמידה
calibration-height-scale_eye = התאמת קנה המידה לפי גובה העיניים
calibration-height-scale_warning = אורכי העצמות יאופסו לפי הגובה שלך בעמידה. ערכי גובה העיניים שנמדדו או הוזנו ידנית לא ישתנו.
calibration-height-reset_title = לאפס את אורכי העצמות?
calibration-height-eye_saved = גובה העיניים נמדד. אורכי העצמות לא השתנו.
calibration-height-skeleton = גובה השלד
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
calibration-height-adopt_skeleton_eye = שימוש בגובה העיניים של השלד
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
calibration-autobone-keep_skeleton = שמירה על גובה השלד
calibration-autobone-keep_desc = כבה אפשרות זו כדי להעריך את גובה העיניים לפי התנועה שלך. הגובה שלך בעמידה לא ישתנה.
calibration-autobone-eye_updated = לחיצה על ״החל״ תשמור גובה עיניים משוער של { $heightCm } ס״מ.
calibration-autobone-eye_fallback = לא הייתה מספיק תנועה כדי להעריך את גובה העיניים, ולכן הוא נשאר ללא שינוי.
calibration-proportions-grouped = מקובץ / יחסים
calibration-proportions-precise = אורכים מדויקים
calibration-proportions-adjust_ratios = התאמת יחסים: { $group }
calibration-proportions-ratios_desc = שינוי יחס מחלק מחדש את האורכים האחרים בקבוצה זו מבלי לשנות את אורכה הכולל.
calibration-proportions-reset_title = לאפס את פרופורציות הגוף?
calibration-proportions-reset_desc = אורכי העצמות המותאמים אישית שלך יוחלפו בערכי ברירת המחדל עבור הגובה שהוגדר.
calibration-proportions-reset_button = אפס לברירות מחדל…
calibration-proportions-import = ייבא JSON…
calibration-proportions-export = ייצא JSON…
calibration-proportions-empty = לא דווחו מידות גוף עבור הפרופיל הפעיל.
calibration-proportions-grouped_hint = התאם את האורך הכולל של קבוצה או את אופן החלוקה של חלקיה.
calibration-proportions-precise_hint = הזן מידות בודדות בסנטימטרים.
calibration-proportions-editing_unavailable = עריכת מידות אינה זמינה בהפעלה זו.
calibration-proportions-save_error = לא ניתן היה לשמור מידה זו.
calibration-proportions-reset_error = לא ניתן היה לאפס את פרופורציות הגוף.
calibration-proportions-import_error = לא ניתן היה לייבא את body-proportions.json.
calibration-proportions-export_error = לא ניתן היה לייצא את body-proportions.json.
calibration-proportions-export_title = ייצוא פרופורציות הגוף
calibration-proportions-export_format = פורמט ייצוא
calibration-proportions-export_format_current = השלד הנוכחי
calibration-proportions-export_format_v21 = v21 (ישן)
calibration-proportions-export_saved = נשמר ב־{ $path }.
calibration-proportions-import_applied = פרופורציות הגוף הוחלו.
calibration-proportions-import_converted = פרופורציות הגוף הומרו והוחלו. להיסטים ישנים של הראש, הבקרים והטרקרים אין ערכים מקבילים; במקומם נעשה שימוש בגאומטריה של השלד הנוכחי.
calibration-proportions-export_v21_note = v21 מאחד את מקטעי המותניים וגובה הקרסול לאורכים הישנים. יחסי המותניים הנפרדים ונקודות הציר של הקרסול לא נשמרים.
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
calibration-autobone-unavailable_desc = שכבת התאימות של שלב 1 בשכתוב השרת יכולה לדווח על זמינות AutoBone, אך אינה מריצה AutoBone. הקלטת תנוחות ואופטימיזציה מלאה מרובת מחזורים מתוכננות לשלב 2.
calibration-autobone-alternative = התאם את קנה המידה של השלד באמצעות הגובה שלך, או כוונן מידות בודדות ידנית.
calibration-autobone-scaled = פרופורציות מותאמות
calibration-autobone-readiness-title = מוכנות העוקבים
calibration-autobone-intro = אם הברכיים פונות לכיוון שגוי, יש לכייל תחילה את ההתקנה. הגדרת גובה שגויה עלולה לשבש את ההערכות.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = כל העוקבים הנדרשים משדרים נתונים ומוכנים להקלטה.
calibration-autobone-readiness-not_ready = AutoBone דורש קסדת VR פעילה או עוקב ראש (Driver / OSC), עוקב גו, ועוקבים לשתי הירכיים והשוקיים. שלדי VMC אינם נתמכים.
calibration-autobone-readiness-head_pos = מיקום ראש
calibration-autobone-readiness-head_rot = סיבוב ראש
calibration-autobone-readiness-torso = עוקב גו
calibration-autobone-readiness-legs = ירכיים ושוקיים
calibration-autobone-readiness-paused = חדשו את המעקב לפני הפעלת AutoBone.
calibration-autobone-readiness-busy = המתינו תחילה לסיום כיול הגובה או כיול ההצמדה.
calibration-autobone-preserve_height-label = שמירה על גובה העמידה הנוכחי
calibration-autobone-preserve_height-desc = שומר כברירת מחדל על הגובה שהוגדר ללא שינוי. כבו אפשרות זו כדי לתת ל-AutoBone להעריך גם את הגובה כשהתנועה המוקלטת מגבילה אותו במידה מספקת.
calibration-autobone-guide-title = שלבי ההקלטה (40 שניות)
calibration-autobone-guide-step_1 = 1. עמדו זקוף והביטו ישר קדימה במשך 4 שניות.
calibration-autobone-guide-step_2 = 2. השאירו את שתי כפות הרגליים צמודות לרצפה. כרעו קלות, הושיטו יד לעבר כל ברך בתורה ואז כרעו שוב.
calibration-autobone-guide-step_3 = 3. חזרו לעמדת המוצא ועמדו ללא תנועה עד לסיום הספירה לאחור.
calibration-autobone-start = התחלת הקלטה
calibration-autobone-recording-title = הקלטת תנועה
calibration-autobone-cue-timer = נותרו { $seconds } שנ׳
calibration-autobone-recording-knees = כרעו פעמיים לעומק שנוח לכם. הזדקפו אחרי כל כריעה.
calibration-autobone-recording-left = הסתובבו מעט שמאלה והושיטו יד לעבר ברך שמאל. הזדקפו שוב.
calibration-autobone-recording-right = הסתובבו מעט ימינה והושיטו יד לעבר ברך ימין. הזדקפו שוב.
calibration-autobone-recording-lower = אם נוח לכם, הנמיכו מעט יותר את האגן ואז הזדקפו.
calibration-autobone-recording-repeat = כרעו קלות עוד פעמיים. השאירו את העקבים על הרצפה.
calibration-autobone-recording-return = חזרו עכשיו לעמדת המוצא. הישארו ללא תנועה גם אם תסיימו מוקדם.
calibration-autobone-recording-phase-startNeutral = עמדו זקוף והביטו ישר קדימה.
calibration-autobone-recording-phase-endNeutral = חזרו לעמידה ניטרלית והישארו ללא תנועה…
calibration-autobone-recording-timer = { $elapsed } / { $total } שניות
calibration-autobone-recording-frames = { $frames } פריימים מסונכרנים
calibration-autobone-recording-coverage = שינוי גובה ראש { $hmdCm } ס״מ · כיפוף ברך { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = סיום מוקדם
calibration-autobone-processing-title = אופטימיזציה של פרופורציות הגוף
calibration-autobone-processing-step = איטרציה { $step } / { $total } · RMS קרסול { $rmsCm } ס״מ
calibration-autobone-review-title = סקירת אומדני AutoBone
calibration-autobone-review-weak = חלק מהאורכים מבוססים על פרופורציות מקובלות או הגיעו למגבלה. אם הם נראים שגויים, בדקו את הגובה וההתקנה והקליטו מחדש.
calibration-autobone-review-subtitle = פחות החלקה של הרגליים מצביעה על התאמה טובה יותר להקלטה הזו. בדקו את האורכים לפני ההחלה. הפרופיל טרם השתנה.
calibration-autobone-review-contact = המיקום המשוער של הקרסוליים השתנה במהלך ההקלטה. אם כפות הרגליים נשארו במקומן, בדקו את האורכים החדשים והחילו אותם. אם עשיתם צעד, הקליטו מחדש.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = החלקת כף רגל ב-FK טהור (הקלטה זו)
calibration-autobone-metric-fk_slide-value = מ-{ $beforeCm } ס״מ ל-{ $afterCm } ס״מ
calibration-autobone-metric-ankle_shift-label = תזוזת קרסול משוערת (מודל גובה קרסול קבוע)
calibration-autobone-metric-ankle_shift-value = מ-{ $beforeCm } ס״מ ל-{ $afterCm } ס״מ (p90 { $p90Cm } ס״מ)
calibration-autobone-metric-samples-label = כיסוי ההקלטה
calibration-autobone-metric-samples-value = { $usable } / { $total } פריימים · { $bands } מקטעי עמוד שדרה
calibration-autobone-height-updated = גובה עמידה משוער: { $heightCm } ס״מ (יישמר בעת ההחלה).
calibration-autobone-height-fallback = גובה העמידה נשמר ללא שינוי מכיוון שהקלטה זו לא הגבילה מספיק את גובה העיניים.
calibration-autobone-support-dataDriven = מבוסס נתונים
calibration-autobone-support-bandCoupled = מצומד מקטע
calibration-autobone-support-priorGuided = מונחה ידע מוקדם
calibration-autobone-support-clamped = מוגבל לטווח
calibration-autobone-estimate-delta = מ-{ $prevCm } ס״מ ל-{ $nextCm } ס״מ ({ $deltaCm } ס״מ)
calibration-autobone-apply = החלת פרופורציות
calibration-autobone-redo = הקלטה מחדש
calibration-autobone-discard = ויתור
calibration-autobone-applied = פרופורציות AutoBone הוחלו על הפרופיל שלכם.
calibration-autobone-retry = ניסיון חוזר
calibration-autobone-dismiss = סגירה
calibration-autobone-action_error = לא ניתן היה להשלים את פעולת ה-AutoBone.
calibration-autobone-failure-title = תהליך AutoBone לא הושלם
calibration-autobone-failure-WorkerUnavailable = תהליך הרקע של AutoBone אינו זמין.
calibration-autobone-failure-MissingTrackers = עוקבי ראש, גו או רגליים נדרשים הפסיקו לשדר במהלך ההקלטה.
calibration-autobone-failure-InterruptedByReset = ההקלטה הופסקה עקב איפוס שלד.
calibration-autobone-failure-InterruptedByPause = ההקלטה הופסקה מכיוון שהמעקב הושהה.
calibration-autobone-failure-InterruptedByConfigChange = AutoBone הופסק מכיוון שהגדרות הפרופיל או שיוך העוקבים השתנו.
calibration-autobone-failure-SourceChanged = מקור עוקב אחד או יותר השתנה או התחבר מחדש במהלך ההקלטה.
calibration-autobone-failure-HmdTrackingUnstable = מעקב קסדת ה-VR קפץ באופן בלתי צפוי; בדקו את יציבות המעקב ונסו שוב.
calibration-autobone-failure-InsufficientData = לא נלכדו מספיק פריימים מסונכרנים.
calibration-autobone-failure-InsufficientMovement = לא זוהתה מספיק תנועה של כריעה, כיפוף ברכיים או תזוזת גו.
calibration-autobone-failure-HighResidual = ההתאמה בין הפרופורציות המשוערות לתנועה שהוקלטה לא השתפרה מספיק. בדקו את הגובה שהזנתם ואת אופן חיבור הרצועות.
calibration-autobone-failure-FkRegression = לפי החישוב, כפות הרגליים יחליקו יותר עם האורכים החדשים. בדקו את הגובה שהזנתם ואת אופן חיבור הרצועות.
calibration-autobone-failure-InfeasibleBounds = הגאומטריה שהוקלטה התנגשה עם הגבולות הפיזיים של העצמות.
calibration-autobone-failure-NumericalFailure = האופטימיזציה נתקלה בערכים נומריים לא יציבים.
calibration-autobone-failure-Cancelled = כיול AutoBone בוטל.
calibration-autobone-failure-WorkerFailed = תהליך הרקע של AutoBone נכשל באופן בלתי צפוי.
calibration-mounting-blocker-full_reset = עמוד זקוף, הבט ישר קדימה ובצע איפוס מלא לפני תחילת כיול ההרכבה.
calibration-mounting-blocker-no_trackers = חבר והקצה לפחות גשש פעיל אחד לפני כיול ההרכבה.
calibration-mounting-blocker-positional_head = כיול הרכבה בצעד דורש משקפי VR או גשש ראש עם מעקב מיקום.
calibration-mounting-auto_hint = התחל את הספירה לאחור והחזק את התנוחה עד לסיומה.
calibration-mounting-fingers = שמור על פרקי ידיים ישרים ומתח את האצבעות בקו ישר עם האמות.
calibration-mounting-toes = השאר את אצבעות הרגליים ישרות וצמודות לרצפה. אל תכופף אותן.
glove_calibration-title = כיול כפפות
glove_calibration-prepare = תחילה בצע איפוס מלא וכייל את כיוון ההרכבה של עוקבי האצבעות. שני השלבים הבאים חלים על כל הידיים שבמעקב.
glove_calibration-trackers = חבר עוקב לפרק כף היד ולפחות עוקב אצבע אחד באותה יד. בדוק את השיוך ואת מצב המעקב של כל עוקב.
glove_calibration-open-hint = שלב 1 מתוך 2. פתח את כפות הידיים וישר את האצבעות. הישאר ללא תנועה עד לסיום הספירה לאחור.
glove_calibration-open = קליטת תנוחת כפות ידיים פתוחות
glove_calibration-fist-hint = שלב 2 מתוך 2. קמוץ את הידיים לאגרופים והחזק כך עד לסיום הספירה לאחור. הכיול יישמר בסיום השלב.
glove_calibration-fist = קליטת תנוחת אגרופים ושמירת הכיול
glove_calibration-clear-hint = למחוק את כיול הכפפות שנשמר לשתי הידיים בפרופיל הזה? יהיה עליך לבצע שוב את שתי התנוחות לצורך כיול.
glove_calibration-clear = מחיקת הכיול
glove_calibration-cleared = כיול הכפפות נמחק.
glove_calibration-saved = כיול הכפפות הוחל. עוקבים זמניים שומרים את הכיול רק למשך ההפעלה הנוכחית.
glove_calibration-recapture = בצע שוב את תנוחת כפות הידיים הפתוחות לצורך קליטה. השתמש באותם עוקבים בשתי התנוחות.
glove_calibration-bend = האצבעות לא התכופפו מספיק. קמוץ את האגרופים חזק יותר ונסה שוב.
calibration-mounting-front = מלפנים
calibration-mounting-side = מהצד
calibration-mounting-feet_detail = תקריב כפות הרגליים
calibration-mounting-alignment = הביטו ישר קדימה. פשקו את כפות הרגליים ברוחב האגן. שמרו על אותו מרווח בין הברכיים והפנו אותן לכיוון אצבעות הרגליים.
calibration-mounting-live = התנוחה שלך
calibration-mounting-step_hint = עמוד ללא תנועה עם הפנים קדימה לפני ההתחלה. צעד צעד אחד ישר קדימה, עצור והישאר ללא תנועה בזמן שכיווני הגששים שלך מחושבים.
calibration-mounting-step_start = התחל כיול הרכבה בצעד
calibration-mounting-step_canceled = כיול ההרכבה בצעד בוטל.
calibration-mounting-step_no_progress = התבקש כיול הרכבה בצעד. לא דווחה התקדמות בזמן אמת.
calibration-mounting-manual-no_orientation = לא דווח כיוון
calibration-mounting-manual-hint = השתמש במקשי החצים כאשר כיוון ממוקד, או הזן זווית מותאמת אישית.
calibration-mounting-manual-gamepad_hint = השתמש במקשי החצים או ב-D-pad כדי לבחור כיוון. אשר כדי להחיל.
calibration-mounting-manual-custom_yaw = סבסוב מותאם אישית (מעלות)
calibration-mounting-manual-apply = החל כיוון
calibration-mounting-manual-keep = שמירה על הכיוון הזה בכיול באמצעות תנוחה או צעד
calibration-mounting-manual-fixed = כיוון קבוע
calibration-mounting-manual-unfixed = לא קבוע
calibration-mounting-manual-fixed_hint = כיול תנוחה וצעד ידלג על עוקב זה.
calibration-mounting-manual-unfixed_hint = כיול תנוחה או צעד עשוי לעדכן כיוון זה.
calibration-mounting-manual-assign_first = שייך עוקב זה לאיבר בגוף כדי לערוך את כיוון ההרכבה.
calibration-mounting-manual-lock_current = קבע את הכיוון הנוכחי
calibration-mounting-manual-unlock = שחרר כיוון קבוע
calibration-mounting-manual-unavailable = שינויים בכיוון ההרכבה אינם זמינים בהפעלה זו.
calibration-mounting-manual-save_error = לא ניתן היה לשמור את כיוון ההרכבה.
calibration-mounting-select_error = לא ניתן היה לבחור את שיטת ההרכבה.
tracker-detail-unavailable = הגשש אינו זמין עוד
tracker-detail-hardware_radio = חומרה ואלחוט
tracker-detail-voltage = מתח סוללה
tracker-detail-charging = בטעינה
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = הפעל תחילה שימוש במגנטומטר בהגדרות הגשש.
tracker-detail-save_offset = שמור היסט
tracker-detail-forget_unavailable = שכחת התקני Wi-Fi אינה זמינה.
tracker-detail-extra_unavailable = בקרות גשש נוספות אינן זמינות.
tracker-detail-info_error = לא ניתן היה לטעון את פרטי הגשש.
tracker-detail-telemetry_error = לא ניתן היה לטעון את נתוני הטלמטריה של הגשש.
dongle-detail-unavailable = הדונגל אינו זמין עוד
dongle-detail-save_name = שמור שם
dongle-detail-rename_unavailable = שינוי השם של דונגל זה אינו זמין.
dongle-detail-info_error = לא ניתן היה לטעון את פרטי הדונגל.
dongle-detail-paired_unavailable = פרטי הגששים המותאמים אינם זמינים.
dongle-detail-telemetry_error = לא ניתן היה לטעון את נתוני הטלמטריה של המקלט.
dongle-detail-tracker_details = פרטי גשש
firmware-update-title = עדכון קושחה
firmware-update-description = עדכן גששים תואמים דרך Wi-Fi או USB. השאר אותם דולקים ומחוברים עד לסיום העדכון.
firmware-update-unavailable = עדכוני קושחה אינם זמינים במחשב מארח זה.
firmware-update-available = עדכונים זמינים
firmware-update-checking = בודק גרסאות תואמות עבור גששים מחוברים…
firmware-update-none = אין עדכונים תואמים זמינים עבור הגששים המחוברים.
firmware-update-local_file = בחר קושחה מקומית (.bin)…
firmware-update-local_selected = תמונת קושחה שנבחרה: { $name }
firmware-update-unknown_version = גרסה לא ידועה
firmware-update-version_change = { $current } אל { $available }
firmware-update-queue_selected = הוסף עדכונים נבחרים לתור
firmware-update-queue_title = תור עדכונים
firmware-update-retry = נסה שוב
firmware-transport-ota = ESP OTA (פורט TCP‏ { $port })
firmware-transport-serial = טורי ({ $port })
firmware-stage-queued = בתור
firmware-stage-downloading = מוריד קושחה
firmware-stage-connecting = מתחבר
firmware-stage-authenticating = מאמת
firmware-stage-waiting-for-bootloader = ממתין לטוען האתחול
firmware-stage-uploading = מעלה
firmware-stage-verifying = מאמת קושחה
firmware-stage-rebooting = מפעיל מחדש את הגשש
firmware-stage-provisioning = מגדיר Wi-Fi
firmware-stage-complete = הושלם
firmware-stage-failed = נכשל
firmware-tool-intro = בנה או בחר קושחה עבור הלוח וה-IMU של הגשש שלך, ולאחר מכן צרוב אותה דרך חיבור נתמך.
firmware-tool-unavailable = בנייה וצריבה של קושחה אינן זמינות במחשב מארח זה.
firmware-tool-step-configure = הגדרה
firmware-tool-step-build = בנייה
firmware-tool-step-target = בחירת התקן
firmware-tool-step-flash = צריבה
firmware-tool-current = (נוכחי)
firmware-tool-board_imu = לוח ו-IMU
firmware-tool-loading_sources = טוען מקורות קושחה…
firmware-tool-reload_sources = טען מחדש מקורות קושחה
firmware-tool-no_sources = אין מקורות קושחה זמינים.
firmware-tool-choose_source = בחר מקור קושחה
firmware-tool-choose_board = בחר את הלוח שלך
firmware-tool-choose_imu = בחר IMU
firmware-tool-build_button = בנה קושחה
firmware-tool-select_local_bin = בחר קובץ תמונה .bin מקומי…
firmware-tool-back_configure = חזרה להגדרה
firmware-tool-retry_build = נסה בנייה שוב
firmware-tool-choose_device = בחר התקן
firmware-tool-built_image = תמונה שנבנתה: { $label }
firmware-tool-no_targets = לא נמצא יעד תואם. חבר את הלוח באמצעות USB או הפעל גשש התומך ב-OTA.
firmware-tool-boot_button_hint = העבר את הלוח למצב טוען אתחול (bootloader) באמצעות כפתור האתחול שלו לפני הצריבה.
firmware-tool-unknown_board_hint = לא ניתן לזהות את סוג הלוח דרך פורט זה. ודא שהלוח המחובר תואם לתמונת הקושחה.
firmware-tool-wifi_after_flash = הגדר Wi-Fi לאחר הצריבה
firmware-tool-wifi_usb_hint = פרטי ההתחברות נשלחים אל הגשש דרך USB, ולא אל שירות הבנייה.
firmware-tool-keep_powered = השאר את ההתקן דולק ומחובר במהלך הצריבה.
firmware-tool-change_config = שנה הגדרה
firmware-tool-flash_wifi = צרוב דרך Wi-Fi
firmware-tool-flash_usb = צרוב דרך USB
firmware-tool-retry_flash = נסה צריבה שוב
firmware-tool-build_another = בנה תמונת קושחה נוספת

# Diagnostic charts

charts-history_window = חלון היסטוריה
charts-now = עכשיו
charts-no_samples = אין דגימות בחלון זה
charts-latest_samples = דגימות אחרונות
charts-seconds_ago = לפני { $seconds } שנ'
charts-telemetry_unavailable = טלמטריה בזמן אמת אינה זמינה
charts-telemetry_waiting = ממתין לטלמטריה מהגשש
charts-receiver_unavailable = טלמטריית המקלט אינה זמינה
charts-receiver_waiting = ממתין לטלמטריה מהמקלט
charts-rotation_euler = { $label } (אוילר)
charts-gyro_mag = גירוסקופ / מגנטומטר
charts-radio_rssi_loss = RSSI רדיו / איבוד מנות
charts-min_max = מינ'/מקס'
charts-series_loss = איבוד
charts-column_gap = מרווח
charts-packet_gaps = מרווחי מנות ואיבודים
charts-no_receiver_history = אין היסטוריית מקלט
charts-no_gaps = לא נצפו מרווחים בחלון זה
charts-gaps_summary =
    { $count ->
    [one] מרווח אחד בחלון זה · עמודות קצרות: עיכוב · עמודות גבוהות: איבוד
    *[other] { $count } מרווחים בחלון זה · עמודות קצרות: עיכוב · עמודות גבוהות: איבוד
    }
charts-packets_dropped = { $count } אבדו
charts-no_confirmed_loss = ללא איבוד מנות מאומת
charts-gap_timeline_label = ציר זמן של מרווחי מנות. השתמש במקשי החצים כדי לבחון אירועים.
charts-observed_outage = הפסקה שנצפתה
tracker-detail-assign_error = לא ניתן היה לשנות את הקצאת הגשש.
tracker-detail-mag_error = לא ניתן היה לשנות את השימוש במגנטומטר.
tracker-detail-offset_error = לא ניתן היה לשמור את היסט העצם.
tracker-detail-forget_error = לא ניתן היה לשכוח את גשש ה-Wi-Fi.
tracker-detail-mag_unsupported = לגשש זה אין מגנטומטר.
dongle-detail-rename_error = לא ניתן היה לשנות את שם הדונגל.
calibration-mounting-calibrate_error = לא ניתן היה לכייל את ההרכבה.
calibration-mounting-full_reset_error = לא ניתן היה לבצע איפוס מלא.
calibration-mounting-countdown = ספירה לאחור להרכבה
calibration-mounting-stand_upright_hint = עמוד זקוף עם הפנים קדימה לפני הלחיצה.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = אפס לברירת מחדל
preview-enable_render = הפעל רינדור
preview-hidden_click_to_enable = לחץ כדי להפעיל מחדש תצוגה מקדימה בתלת-ממד
tracker-rotation-raw = סיבוב גולמי
tracker-rotation-output = סיבוב פלט
tracker-settings-model_preview-hide = הסתר
tracker-settings-model_preview-show = הצג תצוגה מקדימה בתלת-ממד
widget-skeleton_visualizer-pause = השהה
widget-skeleton_visualizer-resume = המשך
onboarding-assign_trackers-undo = בטל
onboarding-assign_trackers-reset_confirm_count = כל { $count } הגששים שהוקצו יוסרו מהקצאתם. תוכל לבטל פעולה זו מיד לאחר מכן.
onboarding-assign_trackers-reset_undone = ההקצאות הקודמות שוחזרו.

# SlimeVR Config Import & Serial Console Controls
official-import-title = ייבוא מ-SlimeVR
official-import-description = ייבוא פרופורציות הגוף, שיוכי הגששים וכיווני ההרכבה, הגדרת הכיול הרציף ופלטי OSC/VMC. עבור SlimeVR v21 בגרסה העצמאית או ב־Steam בחרו בקובץ vrconfig.yml. עבור v22 העצמאית השתמשו בתיקיית ההגדרות שמכילה את global.json.
official-import-rescan = סרוק מחדש
official-import-choose_file = בחר קובץ…
official-import-file_too_large = קובץ ההגדרות שנבחר גדול מדי לקריאה.…
official-import-mode-new_profile = ייבא לפרופיל חדש
official-import-mode-new_profile_desc = צור פרופיל מיובא נפרד ועבור אליו במקום לדרוס את הפרופיל הפעיל שלך.
official-import-profile_name = שם הפרופיל החדש
official-import-profile_name_placeholder = מיובא
official-import-detected_heading = התקנות SlimeVR שזוהו
official-import-detected_scanning = סורק תיקיות תצורה תקניות של SlimeVR…
official-import-detected_empty = לא זוהו תיקיות תצורה של SlimeVR במיקומים התקניים. בחר קובץ vrconfig.yml או JSON של v22, או הזן נתיב תיקייה למטה.
official-import-badge-classic = vrconfig.yml (פורמט { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = ייבוא
official-import-path_placeholder = נתיב ל-vrconfig.yml או לתיקיית התצורה של SlimeVR v22…
official-import-import_path = נתיב ייבוא
official-import-summary-height = גובה { $heightCm } ס״מ ({ $bones } עצמות מותאמות אישית)
official-import-summary-bones_only = { $bones } עצמות מותאמות אישית
official-import-summary-trackers = { $assigned }/{ $total } גששים הוקצו
official-import-result-title = יובא לפרופיל ההגדרות "{ $settingsProfile }" ולפרופיל המשתמש "{ $userProfile }"
official-import-serial-autoscroll = גלילה אוטומטית
official-import-serial-copy = העתק
official-import-serial-copied = הועתק
official-import-serial-set_wifi = הגדרת Wi-Fi…
official-import-serial-wifi_title = הגדרת Wi-Fi לגשש
official-import-serial-wifi_desc = שלח פרטי התחברות לרשת Wi-Fi דרך חיבור טורי ב-USB אל גשש ה-ESP המחובר.
official-import-serial-wifi_ssid = שם רשת (SSID)
official-import-serial-wifi_password = סיסמה

# First-close tray choice & desktop preferences
tray_first_close-title = לסגור את { -app-name }?
tray_first_close-description = בחר מה יקרה בעת סגירת החלון של { -app-name }. ניתן לשנות זאת מאוחר יותר תחת הגדרות ← התנהגות ← התנהגות בסגירה.
tray_first_close-minimize = מזעור למגש המערכת
tray_first_close-quit = יציאה מ-{ -app-name }
tray_first_close-remember = זכור את הבחירה שלי
settings-interface-behavior-close_behavior = התנהגות בסגירה
settings-interface-behavior-close_behavior-description = בחר מה יקרה בעת לחיצה על כפתור הסגירה של החלון הראשי.
settings-interface-behavior-close_behavior-ask = שאל בכל פעם
settings-interface-behavior-close_behavior-minimize = מזעור למגש המערכת
settings-interface-behavior-close_behavior-quit = יציאה ישירה
settings-sidebar-about = אודות
settings-sidebar-about_updates = אודות ועדכונים
settings-about-description = פרטי הפרויקט, עדכוני היישום, פרטי הבנייה, הצהרת אי-אחריות ורישיונות.
settings-about-project = פרויקט
settings-about-build_time = זמן בנייה
settings-about-git_sha = קומיט בנייה (SHA)
settings-about-disclaimer-title = הצהרת אי-אחריות
settings-about-disclaimer-body = { -app-name } הוא שכתוב של SlimeVR Server עם שינויים, המופץ בשם אחר. זוהי גרסה של צד שלישי שאינה קשורה ל-SlimeVR, אינה נתמכת על ידו ואינה זוכה לאישורו. SlimeVR אינו אחראי לבעיות בגרסה זו; יש לדווח עליהן לפרויקט זה. כל השמות והסימנים המסחריים הקשורים שייכים לבעליהם.
settings-interface-behavior-gamepad_navigation = ניווט באמצעות בקר משחק
settings-interface-behavior-gamepad_navigation-description = אפשר לבקרי משחק מחוברים לנווט בממשק של { -app-name }.
settings-sidebar-maintenance = תחזוקת תוספים
settings-maintenance-description = נהל את מנהלי ההתקן של SteamVR, את קיצורי הדרך בבקרים ואת כלי התחזוקה.
settings-maintenance-driver-title = מנהל התקן SteamVR OpenVR
settings-maintenance-driver-update_failed_title = רישום מנהל ההתקן SteamVR OpenVR נכשל
settings-maintenance-driver-update_running = סגור את SteamVR ובחר באפשרות ״{ firmware_tool-retry }״ כדי להתקין את הגרסה המתאימה של מנהל ההתקן של { -app-name }.
settings-maintenance-driver-update_missing = לא נמצאה תצורת SteamVR. הפעל את SteamVR פעם אחת, סגור אותו ובחר באפשרות ״{ firmware_tool-retry }״ כדי ש-{ -app-name } יוכל לרשום את מנהל ההתקן.
settings-maintenance-driver-update_failed = { -app-name } לא הצליח לעדכן את מנהל ההתקן של SteamVR.
settings-maintenance-driver-update_ignore = התעלם
settings-maintenance-driver-update_ignore_hint = אם אינך צריך את SteamVR כרגע (לדוגמה, בשימוש ב-OSC עם משקפי VR עצמאיים), בחר באפשרות ״{ settings-maintenance-driver-update_ignore }״ כדי לדלג על רישום מנהל ההתקן. תוכל לרשום אותו ידנית מאוחר יותר דרך { navbar-settings } ← { settings-sidebar-maintenance } ← { settings-maintenance-driver-register }.
settings-maintenance-driver-description = נהל את מנהל ההתקן המובנה { -bundled-driver-name } ועבור בין { -bundled-driver-name } לבין מנהל ההתקן של SlimeVR ללא הרשאות מנהל מערכת.
settings-maintenance-steamvr-runtime = סביבת הריצה של SteamVR
settings-maintenance-driver-rust = מנהל התקן מובנה ({ -bundled-driver-name })
settings-maintenance-driver-official = מנהל ההתקן של SlimeVR
settings-maintenance-driver-conflict = גם מנהל ההתקן { -bundled-driver-name } וגם מנהל ההתקן של SlimeVR מופעלים. עבור לאחד מהם כדי למנוע גששים וירטואליים כפולים.
settings-maintenance-driver-actions = פעולות מנהל התקן
settings-maintenance-driver-actions-description = השינויים ייכנסו לתוקף לאחר הפעלה מחדש של SteamVR אם הוא פועל כעת.
settings-maintenance-driver-register = רישום והפעלה
settings-maintenance-driver-unregister = ביטול רישום
settings-maintenance-driver-registered = רשום
settings-maintenance-driver-version_bundled = מובנה v{ $version }
settings-maintenance-driver-version_mismatch = רשום v{ $registered } · מובנה v{ $bundled }
settings-maintenance-driver-register_only = רישום
settings-maintenance-driver-flatpak = מנהל ההתקן נרשם בעת ההפעלה הן עבור התקנת Steam רגילה והן עבור Steam דרך Flatpak. בטל את הרישום כדי להפסיק את הרישום האוטומטי. רשום אותו שוב כדי להפעיל מחדש את הרישום האוטומטי.
settings-maintenance-driver-possible_conflict = גם מנהל ההתקן { -bundled-driver-name } וגם מנהל ההתקן של SlimeVR רשומים. הפעל רק אחד מהם ב-SteamVR כדי למנוע גששים כפולים.
settings-maintenance-driver-switch_rust = שימוש ב-{ -bundled-driver-name }
settings-maintenance-driver-switch_official = מעבר למנהל ההתקן של SlimeVR
settings-maintenance-state-running = פועל
settings-maintenance-state-not_running = לא פועל
settings-maintenance-state-enabled = מופעל
settings-maintenance-state-disabled = מושבת
settings-maintenance-state-blocked = חסום
settings-maintenance-state-not_installed = לא מותקן
settings-maintenance-bindings-title = קיצורי דרך בבקרי SteamVR
settings-maintenance-bindings-status = שירות קיצורי דרך
settings-maintenance-bindings-autostart = הפעלה אוטומטית עם SteamVR
settings-maintenance-bindings-autostart-description = בחר את { -app-name } בהגדרות שיוך הלחצנים של הבקרים ב־SteamVR כדי להקצות לחצנים לאיפוס, לכיול הרכבה ולהשהיית המעקב.
settings-maintenance-bindings-actions = אבחון מתקדם
settings-maintenance-bindings-start = הפעל
settings-maintenance-bindings-stop = עצור
settings-maintenance-bindings-restart = הפעל מחדש
settings-maintenance-bindings-disable = השבת
settings-maintenance-bindings-state-running = פועל
settings-maintenance-bindings-state-waiting_for_steamvr = ממתין ל-SteamVR
settings-maintenance-bindings-state-stopped = נעצר
settings-maintenance-bindings-state-disabled = מושבת
settings-maintenance-bindings-state-failed = נכשל
settings-maintenance-bindings-retry-paused = הניסיונות האוטומטיים הופסקו. כדי לנסות שוב, הפעל מחדש את שירות קיצורי הדרך או את SteamVR.
settings-maintenance-bindings-unresponsive = OpenVR אינו מגיב. אם הבעיה נמשכת, הפעל מחדש את { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR אינו פועל. קיצורי הדרך יופעלו אוטומטית עם הפעלת SteamVR.
settings-maintenance-bindings-feedback-steamvr_required = כדי להפעיל את קיצורי הדרך ידנית, הפעל תחילה את SteamVR.
settings-maintenance-tools-title = כלי תחזוקת מערכת
settings-maintenance-tools-description = חריגי חומת האש של Windows ומנהלי ההתקן של USB-to-Serial עבור ESP דורשים הרשאות מנהל מערכת ופועלים בחלון מסוף גלוי ונפרד כדי למנוע העלאת הרשאות שקטה והתראות שווא מאנטי-וירוס.
settings-maintenance-tools-external = כלים חיצוניים
settings-maintenance-tools-external-description = פתח את מסוף הכלים האינטראקטיבי המובנה או את תיקיית היישום.
settings-maintenance-tools-open_script = פתיחת מסוף הכלים
settings-maintenance-tools-open_app_dir = פתיחת תיקיית היישום
settings-maintenance-backup-title = גיבוי ושחזור
settings-maintenance-backup-mobile_title = גיבוי תצורה
settings-maintenance-backup-description = ייצוא הפרופילים, שיוכי העוקבים והגדרות היישום לארכיון .zip נייד, או שחזור גיבוי קודם.
settings-maintenance-backup-mobile_description = שחזור הפרופילים, שיוכי העוקבים והגדרות היישום מגיבוי .zip נייד שנוצר במחשב.
settings-maintenance-backup-include_media = כלול מודלי VRM וצלילים מותאמים אישית
settings-maintenance-backup-include_media-description = הוספת דמויות VRM שמורות וקובצי שמע מותאמים אישית לארכיון הגיבוי (מגדיל את גודל הקובץ).
settings-maintenance-backup-actions = ארכיון תצורה
settings-maintenance-backup-actions-description = שחזור גיבוי שומר תחילה באופן אוטומטי עותק בטיחות של ההגדרות הנוכחיות שלך.
settings-maintenance-backup-export = ייצוא גיבוי (.zip)
settings-maintenance-backup-import = ייבוא גיבוי (.zip)
settings-maintenance-backup-save_title = ייצוא גיבוי תצורה
settings-maintenance-backup-open_title = ייבוא גיבוי תצורה
settings-maintenance-backup-filter = גיבוי תצורה (.zip)
settings-maintenance-backup-too_large = הגיבוי שנבחר חורג ממגבלת { $maxMb } MB.
settings-maintenance-backup-exported = יוצאו { $files } קבצים אל { $path }.
settings-maintenance-backup-exported_count = גיבוי התצורה יוצא ({ $files } קבצים).
settings-maintenance-backup-import-confirm_title = לשחזר את גיבוי התצורה?
settings-maintenance-backup-import-confirm_body = גיבוי זה נוצר בתאריך { $date } ({ -app-name } { $version }) ומכיל { $files } קבצים ({ $media } קובצי מדיה). ההגדרות הנוכחיות יגובו אוטומטית לפני השחזור.
settings-maintenance-backup-import-confirm_action = שחזור גיבוי
settings-maintenance-backup-import-cancel = ביטול
settings-maintenance-backup-imported = שוחזרו { $files } קבצים מהגיבוי. עותק בטיחות של ההגדרות הקודמות נשמר אוטומטית.
settings-maintenance-backup-imported_partial = שוחזרו { $files } קבצים מהגיבוי, אך לא ניתן היה לשחזר חלק מנתוני האחסון המקומי של היישום: { $error }. עותק בטיחות של ההגדרות הקודמות נשמר אוטומטית.
settings-maintenance-unregister_all-title = ביטול רישום כל שילובי המערכת
settings-maintenance-unregister_all-description = הכנת התקנה זו להסרה על ידי ביטול רישום מנהל ההתקן של SteamVR, השבתת הפעלה אוטומטית עם SteamVR, כיבוי הפעלה בכניסה למערכת וניקוי קובצי גשר המארח של Flatpak כאשר בטוח לעשות זאת. הכיול, הפרופילים ונתוני המשתמש שלך לעולם אינם נמחקים.
settings-maintenance-unregister_all-description_login_only = הכנת התקנה זו להסרה על ידי כיבוי הפעלה בכניסה למערכת. הכיול, הפרופילים ונתוני המשתמש שלך לעולם אינם נמחקים.
settings-maintenance-unregister_all-field = ניקוי לפני הסרת התקנה
settings-maintenance-unregister_all-field-description = מסיר רישומי מערכת הפעלה ו-SteamVR תוך שמירה מלאה על כל הנתונים האישיים והפרופילים.
settings-maintenance-unregister_all-action = ביטול רישום כל השילובים
settings-maintenance-unregister_all-confirm_title = לבטל את הרישום של כל שילובי המערכת?
settings-maintenance-unregister_all-confirm_body = פעולה זו תבטל את רישום מנהל ההתקן SteamVR OpenVR, תשבית את הפעלה עם SteamVR, תכבה את הפעלה בכניסה למערכת ותסיר תיקיות גשר מארח של Flatpak כאשר SteamVR סגור. פרופילי המשתמש, הכיול והנתונים האישיים שלך יישארו ללא שינוי.
settings-maintenance-unregister_all-confirm_body_login_only = פעולה זו תכבה את הפעלה בכניסה למערכת. פרופילי המשתמש, הכיול והנתונים האישיים שלך יישארו ללא שינוי.
settings-maintenance-unregister_all-confirm_action = בטל את רישום הכול
settings-maintenance-unregister_all-success = בוטל הרישום של כל שילובי המערכת. הפרופילים, הכיול והנתונים האישיים שלך לא שונו.
settings-maintenance-unregister_all-partial = לא ניתן היה לבטל את הרישום של חלק משילובי המערכת: { $details }. שאר השלבים הושלמו, והנתונים האישיים שלך לא שונו.
settings-maintenance-unregister_all-failed = לא ניתן היה לבטל את הרישום של שילובי המערכת: { $details }. הפרופילים, הכיול והנתונים האישיים שלך לא שונו.
settings-maintenance-unregister_all-step-driver = מנהל התקן SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = הפעלה עם SteamVR
settings-maintenance-unregister_all-step-launch_at_login = הפעלה בכניסה למערכת
settings-shortcuts-registration_failed = המערכת לא הצליחה לרשום קיצור דרך גלובלי אחד או יותר.
settings-interface-behavior-start_with_steamvr = הפעלה עם SteamVR
settings-interface-behavior-start_with_steamvr-description = רשום את { -app-name } כיישום שכבת-על להפעלה עם SteamVR כך שיופעל אוטומטית בעת הפעלת SteamVR.
settings-interface-behavior-close_with_steamvr = סגירה עם SteamVR
settings-interface-behavior-close_with_steamvr-description = צא אוטומטית מ-{ -app-name } לאחר ש-SteamVR נסגר במהלך הפעלה.
settings-interface-behavior-steamvr_overlay = יישום שכבת התצוגה של SteamVR
settings-interface-behavior-steamvr_overlay-description = לוח הבקרה של SteamVR מציג את חלון { -app-name } משולחן העבודה.
settings-interface-behavior-steamvr_tracker_alerts = התראות על ניתוק גששים
settings-interface-behavior-steamvr_tracker_alerts-description = הצגת התראה במציאות מדומה כשגשש מתנתק או מתחבר מחדש.
settings-interface-behavior-steamvr_hid_tracker_alerts = לכלול גם גששי HID
settings-interface-behavior-steamvr_low_battery_alerts = התראות על סוללה חלשה בגששים
settings-interface-behavior-steamvr_calibration_guide = מדריך כיול במציאות מדומה
settings-interface-behavior-steamvr_calibration_guide-description = הצגת הוראות הכיול במשקפיים. אפשר להתחיל את הכיול משולחן העבודה גם כשיישום שכבת התצוגה כבוי.

## Windows installer
installer-group-steamvr = שילוב SteamVR:
installer-group-system = אפשרויות מערכת (חומת האש ו־ESP דורשים הרשאות מנהל):
installer-task-steamvr_keep = השאר את מנהל ההתקן הקיים של SteamVR ללא שינוי (בטוח בזמן ש-VR פועל)
installer-task-steamvr_install = התקן / עדכן והפעל את מנהל ההתקן { -bundled-driver-name } (משבית את מנהל ההתקן של SlimeVR אם קיים)
installer-task-firewall = הוסף / עדכן חריגים בחומת האש של Windows
installer-task-esp = התקן מנהלי התקן USB עבור ESP (לעוקבי Wi-Fi בלבד, אין צורך בהם עם מקלט)
installer-uninstall-title = הסרת התקנה של { -app-name }
installer-uninstall-desc = בחר פריטים נוספים להסרה בעת הסרת ההתקנה של { -app-name }. ההגדרות ונתוני הכיול שלך נשמרים כברירת מחדל.
installer-uninstall-purge-label = מחק את כל ההגדרות האישיות ונתוני האפליקציה
installer-uninstall-purge-hint = מסיר פרופילי כיול, פרופורציות גוף, מודלי VRM, תוספים מותקנים ונתונים מקומיים בתיקיות:
installer-uninstall-firewall-label = הסר את כללי חומת האש של Windows עבור { -app-name }
installer-uninstall-firewall-hint = נדרש אישור מנהל מערכת. דחיית הבקשה לא תבטל את הסרת ההתקנה.
installer-uninstall-continue = הסר התקנה
installer-uninstall-purge-confirm = האם אתה בטוח שברצונך למחוק לצמיתות את כל ההגדרות, פרופילי הכיול, פרופורציות הגוף, מודלי ה-VRM והתוספים של { -app-name }? פעולה זו אינה ניתנת לביטול.

## Upstream parity & quality additions
settings-serial-clear_pairing = נקה צימוד
settings-serial-clear_pairing-confirm = לנקות את הצימוד ב-{ $tracker }?
settings-serial-clear_pairing-loss = קישורי חיישנים מצומדים השמורים במכשיר זה יימחקו.
home-sort-label = מיין חיישנים
home-sort-default = ברירת מחדל (לפי מכשיר)
home-sort-body_part = חלק גוף
home-sort-asc = עולה
home-sort-desc = יורד
tracker-warmup-label = יציבות תרמית
tracker-warmup-startup_hold-short = הישאר ללא תנועה ({ $secs } שנ׳)
tracker-warmup-startup_hold-detail = השאר את החיישן ללא תנועה עוד { $secs } שניות כדי שהיסט הג׳ירוסקופ יתייצב לאחר ההפעלה.
tracker-warmup-cold_start-short = הפעלה קרה
tracker-warmup-cold_start-detail = זוהתה הפעלה קרה. כבה את החיישן, תן לו להתחמם לטמפרטורת החדר והפעל מחדש.
tracker-warmup-warming_up-short = מתחמם ({ $mins } דק׳)
tracker-warmup-warming_up-detail = יציבות הטמפרטורה טרם אומתה (פועל { $mins } דק׳). למידע בלבד; הכיול אינו ממתין לכך.
tracker-warmup-stable-short = טמפרטורה יציבה
tracker-warmup-stable-detail = טמפרטורת ה-IMU התייצבה (שינוי < 0.5 °C). למידע בלבד.
settings-osc-vmc-avatar-add = הוסף VRM
settings-osc-vmc-avatar-remove = הסר את { $name }
settings-interface-appearance-date_format = תבנית תאריך
settings-interface-appearance-date_format-description = קובעת כיצד מוצגים תאריכים ביומנים, במסך אודות ובתאריכי בנייה של קושחה.
settings-interface-appearance-date_format-auto = אוטומטי ({ $sample })
settings-interface-sounds-custom_title = צלילי משוב מותאמים אישית
settings-interface-sounds-custom_description = בחר קובצי שמע מותאמים אישית (WAV, OGG, FLAC או MP3) עבור כל צליל חיווי.
settings-interface-sounds-default = ברירת מחדל מובנית
settings-interface-sounds-choose = בחר
settings-interface-sounds-preview = השמע תצוגה מקדימה
settings-interface-sounds-reset = איפוס
settings-interface-sounds-slot-full_reset = איפוס מלא
settings-interface-sounds-slot-yaw_reset = איפוס ציר Yaw
settings-interface-sounds-slot-mounting_reset = איפוס הרכבה
settings-interface-sounds-slot-countdown = תקתוק ספירה לאחור
settings-interface-sounds-slot-tracking_pause = השהה מעקב
settings-interface-sounds-slot-tracking_play = חדש מעקב
settings-interface-sounds-slot-mew = צליל איפוס
tracker-status-fallback = גיבוי
tracker-detail-drift_rate = קצב סחיפת סבסוב (Yaw)
tracker-detail-mounting_axis_offset = סטיית ציר ההתקנה
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = שמירת נתיבי גו ורגליים בעת ניתוק
settings-routing-fallback-description = משאיר את יציאות SteamVR ו-VRChat OSC פעילות עבור שרשראות הגו והרגליים כל עוד נותרו גששים אחים פעילים; מנוטרל אוטומטית בידיים ובמרפקים כדי שהמשחק יחשב IK.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = החלקה מותאמת מהירות
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = מפחית השהיית החלקה בתנועה מהירה תוך שמירה על סינון חלק בתנועה איטית או במנוחה.
settings-continuous_calibration-pause_not_upright-label = השהיית מרכוז מחוץ לעמידה/ישיבה
settings-continuous_calibration-pause_not_upright-description = משאיר את נעילת המנוחה פעילה, אך משהה מרכוז סבסוב בתנועה בזמן כריעה או שכיבה.
settings-sidebar-diagnostics = אבחון חיבור
settings-diagnostics-description = מצב חיבור חי, קצבי טלמטריה, אובדן מנות, סחיפת סבסוב ואירועי ניתוק או קיפאון להפעלה הנוכחית.
settings-diagnostics-summary-title = סיכום הפעלה
settings-diagnostics-uptime = זמן פעילות ההפעלה
settings-diagnostics-active = גששים פעילים
settings-diagnostics-fallback = גיבוי פעיל
settings-diagnostics-drops = נפילות ותקלות
settings-diagnostics-trackers-title = בריאות חיבור הגששים
settings-diagnostics-trackers-empty = טרם זוהו גששים בהפעלה זו.
settings-diagnostics-unavailable = אבחון החיבור אינו זמין מהמארח הנוכחי.
settings-diagnostics-frozen = קפוא
settings-diagnostics-metric-rssi = אות { $value }
settings-diagnostics-metric-ping = פינג { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = אובדן { $value }
settings-diagnostics-tracker-drops = { $count } נפילות
settings-diagnostics-events-title = אירועי חיבור בהפעלה
settings-diagnostics-events-count = מציג { $count } אירועים אחרונים
settings-diagnostics-events-empty = לא נרשמו ניתוקים, פסקי זמן או אירועי קיפאון בהפעלה זו.
settings-diagnostics-clear_events = נקה אירועים
settings-diagnostics-reason-disconnected = נותק
settings-diagnostics-reason-timed_out = פג זמן
settings-diagnostics-reason-error = שגיאה
settings-diagnostics-reason-occluded = מוסתר
settings-diagnostics-reason-frozen = סיבוב קפוא
settings-diagnostics-reason-reconnected = חובר מחדש
settings-about-licenses-title = רישיונות קוד פתוח
settings-about-licenses-description = הצגת תנאי הרישיון של פרויקט זה, הודעות SlimeVR-Server המקורי, גופנים מוטמעים ו-OpenVR SDK.
settings-about-licenses-show = הצג רישיונות
settings-about-licenses-group-project = פרויקט זה
settings-about-licenses-group-upstream = פרויקט מקור וצד שלישי
settings-about-licenses-copy = העתק
settings-about-licenses-copied = הועתק
settings-about-licenses-close = סגור
settings-interface-appearance-fallback_font = גופני גיבוי מותאמים אישית
settings-interface-appearance-fallback_font-description = שמות גופנים מופרדים בפסיקים שיופיעו לאחר הגופן הראשי לתווים חסרים. השאר ריק לברירת המחדל.
settings-interface-appearance-fallback_font-placeholder = למשל: Noto Sans Hebrew, Segoe UI Emoji
linux_udev-banner-title = לא זוהו כללי udev ל-USB / HID ב-Linux
linux_udev-banner-description = ייתכן שמקלטי SlimeNRF ומעקבי USB לא ייפתחו ללא הרשאות udev בתיקייה /etc/udev/rules.d.
linux_udev-banner-show_steps = פקודת התקנה
linux_udev-banner-hide_steps = הסתר פקודה
linux_udev-banner-dismiss = התעלם
settings-section-prev = מקטע ההגדרות הקודם
settings-section-next = מקטע ההגדרות הבא
settings-pull_next-hint = משוך למעלה כדי לעבור אל { $section }
settings-pull_next-release = שחרר כדי לעבור אל { $section }
settings-pull_prev-hint = משכו למטה כדי לעבור אל { $section }
settings-scroll_prev-hint = המשיכו לגלול למעלה כדי לעבור אל { $section }
settings-scroll_next-hint = המשיכו לגלול למטה כדי לעבור אל { $section }
android-notification-connected = מחוברים { $count } עוקבים
android-notification-idle = אין עוקבים מחוברים · פועל ברקע
android-notification-exit = יציאה
android-notification-permission-title = הרשאת התראות ברקע
android-notification-permission-desc = אפשרו התראות כדי ש-Android יציג את מספר העוקבים המחוברים וכפתור יציאה בזמן ש-{ -app-name } פועל ברקע.
android-notification-permission-status-granted = מאושר
android-notification-permission-status-default = לא מאושר
android-notification-permission-status-denied = חסום
android-notification-permission-request = אפשר התראות
android-notification-permission-open_settings = פתח הגדרות אפליקציה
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
settings-continuous_calibration-bypass-label = השהיית החלת התיקונים
settings-continuous_calibration-bypass-description = משהה זמנית את החלת התיקונים שנלמדו בלי למחוק או לשנות את ערכי הכיול השמורים, כדי להשוות לתנוחה ללא תיקון.
settings-continuous_calibration-status-badge-bypassed = התיקונים מושהים
settings-continuous_calibration-status-text-bypassed = החלת התיקונים מושהית זמנית. ערכי הכיול השמורים נשארים ללא שינוי.
settings-continuous_calibration-tracker-bypassed = התיקונים מושהים
tracker-continuous_calibration-bypassed = תיקוני הכיול הרציף מושהים
home-continuous_calibration_bypassed_banner = תיקוני הכיול הרציף מושהים. לחץ לניהול
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = היסטים למשחקים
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
game-offsets-description = כשהאפשרות פעילה, השינויים מופיעים מיד במשחק. ביטול או יציאה מהדף יחזירו את הערכים השמורים.
game-offsets-enabled = שימוש בהיסטים במשחק
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = ערוך היסטים למשחקים
game-offsets-hip = מפרק הירך
game-offsets-chest = חזה
game-offsets-knee = ברכיים
game-offsets-elbow = מרפקים
game-offsets-foot = כפות רגליים
game-offsets-link = קשר בין הצדדים
game-offsets-up = למעלה / למטה
game-offsets-forward = קדימה / אחורה
game-offsets-knee-hint = ערך חיובי בציר מעלה ומטה מקרב את הנקודה למפרק הירך. שני הצירים מסתובבים עם הירך.
game-offsets-elbow-hint = ערך חיובי בציר מעלה ומטה מקרב את הנקודה לכתף. שני הצירים מסתובבים עם הזרוע העליונה.
game-offsets-foot-hint = המדידה מתחילה בקצה מקטע כף הרגל. ערכים חיוביים מזיזים את הנקודה למעלה או לכיוון האצבעות.
game-offsets-torso-hint = ערכים חיוביים מזיזים את הנקודה למעלה או קדימה ביחס לפלג הגוף העליון.
game-offsets-reset = אפס נקודה זו
game-offsets-reset-pair = אפס את שני הצדדים
game-offsets-apply = שמירת ההיסטים
game-offsets-original = מיקום מקורי
game-offsets-draft = תצוגה מקדימה
game-offsets-live = בזמן אמת
game-offsets-front = מלפנים
game-offsets-side = מהצד
game-offsets-lift = ברך מורמת
game-offsets-example = תנוחה לדוגמה
game-offsets-detail = תקריב
game-offsets-unrouted = לא הוגדר פלט למשחק עבור נקודה זו
game-offsets-invalid = הזן ערך בין ‎−{ $cm } ל־‎+{ $cm } ס״מ.
game-offsets-failed = לא ניתן להחיל את ההיסטים. נסה שוב.
game-offsets-unavailable = התחבר לשרת המעקב כדי לערוך את ההיסטים.
game-offsets-saved = ההיסטים נשמרו. הפעל אותם כדי להשתמש בהם במשחק.
game-offsets-recalibrate = המיקום השתנה. כייל מחדש את מעקב הגוף המלא במשחק.
game-offsets-dirty = שינויים שלא נשמרו
game-offsets-pick = בחר נקודה על השלד או השתמש בכפתורים למעלה.
game-offsets-proportions-enabled = פרופורציות הגוף במשחק
game-offsets-points-enabled = היסטים של נקודות החיבור
game-offsets-chain = השלד במשחק
game-offsets-arm = פרופורציות הזרוע
game-offsets-arm-length = אורך הזרוע הכולל
game-offsets-elbow-shift = מיקום המרפק
game-offsets-arm-hint = למצב Height ב־VRChat. ערכים חיוביים מקצרים את הזרוע העליונה ומאריכים את האמה באותה מידה. פרק כף היד נשאר במקומו.
game-offsets-arm-saved = ערך שמור: { $percent }%
game-offsets-arm-reset = איפוס פרופורציות הזרוע
game-offsets-leg = פרופורציות הרגל
game-offsets-knee-shift = גובה הברך
game-offsets-hip-anchor = נקודת ייחוס לאגן
game-offsets-hip-anchor-desc = 0% אמצע המרחק בין מפרקי הירך, 50% אגן, 100% גב תחתון. מעל 50% העוקב מסתובב חלקית עם הגב התחתון.
game-offsets-hip-anchor-legs = אמצע המרחק בין מפרקי הירך
game-offsets-hip-anchor-pelvis = אגן
game-offsets-hip-anchor-waist = גב תחתון
game-offsets-hip-anchor-custom = מותאם אישית
game-offsets-hip-position = מיקום נקודת הייחוס לאגן
game-offsets-chest-anchor = נקודת ייחוס לחזה
game-offsets-chest-anchor-desc = לאחר בחירת מיקום עוקב החזה אפשר לכוון את הסיבוב בנפרד.
game-offsets-chest-anchor-upper = חזה עליון
game-offsets-chest-anchor-center = מרכז החזה
game-offsets-chest-anchor-lower = חזה תחתון
game-offsets-chest-rotation = משקל סיבוב החזה התחתון
game-offsets-chest-rotation-desc = ב־0% העוקב מסתובב עם החזה העליון וב־100% עם החזה התחתון.
game-offsets-ankle-mode = אופן הסטת הקרסול
game-offsets-ankle-mode-desc = כברירת מחדל ההסטה נקבעת לפי כיוון השוק. בהזזת העוקב בלבד ההסטה נקבעת לפי כיוון כף הרגל, בלי לשנות את מיקום הברך או את אורך הרגל.
game-offsets-ankle-mode-skeleton = התאמת השלד במשחק
game-offsets-ankle-mode-tracker = הזזת עוקב כף הרגל בלבד
game-offsets-ankle-height = גובה הקרסול
game-offsets-ankle-shift = קרסול קדימה / אחורה
game-offsets-leg-length = אורך הרגל הכולל
game-offsets-leg-hint = פלג הגוף העליון מפצה על אורך הרגליים כדי לשמור על גובה העיניים בעמידה ללא שינוי. הנמכת גובה הברך (−) מתאימה לאוואטרים עם ירכיים ארוכות יותר ושוקיים קצרות יותר (הגבהה + היא ההפך), ומזיזה את הברך כשהרגל על הקרקע ואת הברך וכף הרגל החופשית בעת כיפוף או הרמה. ערכים חיוביים מסיטים את הקרסול למעלה או קדימה.
game-offsets-torso = פרופורציות פלג הגוף העליון
game-offsets-torso-length = אורך פלג הגוף העליון
game-offsets-chest-shift = אורך בית החזה
game-offsets-shoulder-width = רוחב הכתפיים
game-offsets-hip-width = רוחב האגן
game-offsets-chest-shift-hint = אורך פלג הגוף העליון משנה את קנה המידה של פלג הגוף העליון בנפרד מאורך הרגליים, ומזיז יחד את האגן, הברכיים והקרסוליים בלי לכפות כיפוף ברכיים. ערכים חיוביים של אורך החזה מאריכים את בית החזה ומקצרים את אזור המותניים באותה מידה.
game-offsets-torso-reset = איפוס פרופורציות פלג הגוף העליון
game-offsets-general = פרופורציות כלליות
game-offsets-avatar = הפרופורציות של האווטאר הזה
game-offsets-avatar-save = שמירה עבור האווטאר הזה
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = לא זוהה אווטאר. הפרופורציות הכלליות בשימוש.
game-offsets-clear-avatar = ניקוי הזיהוי
game-offsets-clear-hint = לאחר הניקוי הפרופילים השמורים יישארו והמערכת תמשיך לזהות החלפות אווטאר.
game-offsets-discarded = האווטאר או הפרופיל התחלפו. שינויים שלא נשמרו בוטלו.
game-offsets-edit-general = עריכת הפרופורציות הכלליות
game-offsets-override-kept = גם לאחר השמירה האווטאר הזה ימשיך להשתמש בפרופורציות משלו.
game-offsets-profiles = פרופילי אווטאר שמורים
game-offsets-empty-profiles = אין פרופילי אווטאר שמורים.
game-offsets-copy = העתקת הפרופורציות לטיוטה
game-offsets-save-all = שמירת השינויים באווטאר והשינויים המשותפים
game-offsets-shared-dirty = שינויים לכל האווטארים שטרם נשמרו
game-offsets-modes = ההגדרות האחרונות שנשמרו ב־VRChat
game-offsets-reread = קריאה חוזרת
game-offsets-modes-hint = במצב Height גודל האווטאר מותאם לגובה שלך. רק מצב Lock Both מתחשב גם במיקום בית החזה וגם בסיבוב שלו.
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
game-offsets-shared = מתגי השכבות ומיקום עוקבי כפות הרגליים משותפים לכל האווטארים. כברירת מחדל גם היסטי נקודות החיבור משותפים.
game-offsets-avatar-points = נקודות חיבור נפרדות לאווטאר הזה
game-offsets-avatar-points-desc = שמירת ההיסטים לאווטאר הזה בלבד. כיבוי האפשרות מחזיר את ההיסטים המשותפים.
game-offsets-leg-reset = איפוס פרופורציות הרגל
game-offsets-leg-adjusted = { $side }: מיקום הברך הותאם
game-offsets-leg-fallback = { $side }: לא ניתן למקם את הברך. מיקום הברך המקורי נשמר.
game-offsets-bend = זרועות כפופות
game-offsets-reach = זרועות מושטות
game-offsets-arm-missing = { $side }: אין מעקב אחר פרק כף היד. מיקום המרפק המקורי נשמר.
game-offsets-arm-ambiguous = { $side }: כיוון המרפק לא ברור. מיקום המרפק המקורי נשמר.
game-offsets-arm-gap = { $side }: פרק כף היד נמצא { $cm } ס״מ מחוץ לטווח ההגעה של הזרוע במשחק. המרפק הוזז עד לקצה טווח התנועה.
game-offsets-arm-adjusted = { $side }: מיקום המרפק הותאם
body-check-title = בדיקת השלד ב־VR
body-check-stop = הפסקת הבדיקה ב־VR
body-check-joint = מדידות מפרקים
body-check-mount = מיקום הגשש
body-check-controller = בקר למדידה
body-check-knee = ברך { $side }
body-check-ankle = קרסול { $side }
body-check-elbow = מרפק { $side }
body-check-wrist = פרק כף יד { $side }
body-check-hip = מפרק ירך { $side }
body-check-tip = נקודת מגע (ס״מ)
body-check-axes = מראשית הצירים של הבקר, ‎+X פונה ימינה, ‎+Y למעלה ו־‎+Z אחורה. מקמו את הנקודה הלבנה בנקודת המגע.
body-check-how = סגרו את לוח הבקרה. הציבו את הנקודה הלבנה על המפרק או על הגשש ולחצו על ההדק של אותו בקר. פתחו שוב את לוח הבקרה כדי לראות את המדידה.
body-check-colors = הקווים בצבע טורקיז מציגים את השלד שלכם. הנקודות בצבע ענבר מציינות את המיקומים המשוערים של הגששים והנקודות הירוקות את המיקומים שנמדדו.
body-check-live = בזמן אמת
body-check-mark = מדידה אחרונה
body-check-values = נקודת מדידה { $probe } ס״מ · יעד { $target } ס״מ · הפרש { $delta } ס״מ
body-check-save = שמירת מיקום הגשש
body-check-clear = שימוש במיקום המשוער
body-check-saved = המיקום שנמדד נמצא בשימוש
body-check-unavailable = השתמשו בחבילה ל־Windows או ל־Linux והפעילו את מנהל ההתקן של SteamVR.
body-check-waiting = ממתינים לשכבת התצוגה של SteamVR. הפעילו את SteamVR והתחברו למנהל ההתקן.
body-check-head = ממתינים למעקב אחר משקפי ה־VR. חדשו את המעקב ובדקו את מנהל ההתקן של SteamVR.
body-check-hand = הזיזו את הבקר שנבחר לתוך שדה הראייה.
body-check-tracker = חברו גשש, שייכו אותו לחלק גוף זה והשלימו את האיפוס.
body-check-busy = סיימו את הכיול כדי להמשיך בבדיקה ב־VR.
body-check-error = המדידה נכשלה. בדקו את הגשש שנבחר ונסו שוב.
body-check-physical = השלד הפיזי (ציאן)
body-check-game = השלד במשחק (קווים ורודים מקווקווים)
body-check-bindings = נקודות חיבור (ריבועים צהובים)
body-check-length-help = השתמשו באותו בקר ובאותה נקודת מגע. סמנו את שני הקצוות של המקטע הנמדד ביד או ברגל באותו צד של הגוף. למדידת רוחב סמנו את שתי הכתפיים או את שני מפרקי הירך. למדידת אורך פלג הגוף העליון סמנו את הקצה העליון של החזה העליון ואת הקצה התחתון של האגן (ירך).
body-check-repeat-help = מדדו כל נקודה לפחות 3 פעמים כדי לבדוק את עקביות המדידות. לכל נקודה נלקחות בחשבון 5 המדידות האחרונות. המדידות תמיד מתבססות על השלד הפיזי.
body-check-single = מדידה אחת
body-check-repeat = מדידות חוזרות
body-check-stable = יציבות
body-check-unstable = לא עקביות
body-check-stats = מספר המדידות הנמוך ביותר לנקודה: { $count } · הטווח הרחב ביותר: { $spread }
body-check-difference = הפרש בין הצדדים: { $delta }
body-check-preview = תצוגה מקדימה של הפרופורציות ב־VR
body-check-preview-help = השלד המוצע מוצג בוורוד מעל השלד הנוכחי שלכם שמוצג בציאן. כבו את התצוגה המקדימה כדי לשחזר את הגדרות השלד במשחק ונקודות החיבור.
body-check-marked = סומנו: { $joints }
body-check-remeasure = בדוק את הסימונים של שני המפרקים ומדוד שוב.
body-check-reset = ניקוי הסימונים
body-check-confirm = החילו את השינויים המוצעים. אורכי הגפיים יחולו על שני הצדדים.
body-check-apply = החלת הפרופורציות
body-check-applied = פרופורציות הגוף עודכנו.
body-check-active = בדיקת VR פעילה
body-check-panel-tab = בדיקת VR
body-check-preview-tab = תצוגה תלת־ממדית
body-check-open-panel = הצגת החלונית
body-check-hide-panel = הסתרת החלונית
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
settings-about-build_number = בנייה
settings-about-updates-title = עדכוני יישום
settings-about-updates-description = בדיקת גרסאות חדשות של { -app-name } מבלי להפריע למעקב.
settings-about-source = קוד המקור של { -app-name }
settings-about-releases = גרסאות היישום
settings-about-firmware = קושחת SlimeNRF
settings-about-tracker_source = קוד המקור של הגשש
settings-about-receiver_source = קוד המקור של המקלט
settings-about-firmware_releases = גרסאות הקושחה
settings-about-link_failed = לא ניתן לפתוח את הקישור. אפשר להעתיק את הכתובת במקום זאת.
settings-about-updates-running = הגרסה הפועלת כעת: { $version }
settings-about-updates-channel = הערוץ שנרשמת אליו
settings-about-updates-channel-stable = יציב
settings-about-updates-channel-beta = בטא
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = מעבר אל { $version }
settings-about-updates-keep = שמירה על הגרסה הנוכחית
settings-about-updates-switch_install = מעבר והפעלה מחדש
settings-about-updates-switch_hint = המינוי לערוץ { $channel } יישאר פעיל בשני המקרים.
settings-about-updates-switch_backup = ייתכן שגרסאות ישנות לא יוכלו לקרוא את ההגדרות. לפני המעבר, { -app-name } יגבה את ההגדרות והפרופילים בתיקייה channel-backups/.
settings-about-updates-channel-deferred = החלפת הערוץ תחול לאחר סיום העדכון הנוכחי.
settings-about-updates-auto_check = בדיקת עדכונים בהפעלה
settings-about-updates-auto_check-description = בדיקת עדכונים בהפעלה והתראה כאשר גרסה חדשה זמינה.
settings-about-updates-distribution = סוג התקנה
settings-about-updates-distribution-windows_installed = מתקין Windows
settings-about-updates-distribution-standalone = ארכיון נייד
settings-about-updates-distribution-standalone_mixed = תיקייה ניידת עם קובצי משתמש
settings-about-updates-distribution-standalone_readonly = מיקום נייד שאינו ניתן לכתיבה
settings-about-updates-distribution-managed = מנהל חבילות ({ $format })
settings-about-updates-managed-system = מערכת
settings-about-updates-distribution-mobile = חבילת יישום לנייד
settings-about-updates-distribution-development = בניית פיתוח
settings-about-updates-distribution-unknown = התקנה ידנית
settings-about-updates-check = בדיקת עדכונים
settings-about-updates-checking = בודק עדכונים…
settings-about-updates-status-unavailable = בדיקת עדכונים אוטומטית אינה מופעלת בבנייה זו.
settings-about-updates-status-up_to_date = מותקנת אצלך הגרסה העדכנית ביותר בערוץ { $channel }.
settings-about-updates-status-no_platform = גרסה { $version } זמינה בערוץ { $channel }, אך עדיין אין חבילה לפלטפורמה זו.
settings-about-updates-status-available = גרסה { $version } זמינה בערוץ { $channel }.
settings-about-updates-status-downloading = מוריד את { $version }…
settings-about-updates-status-ready = גרסה { $version } אומתה ומוכנה להתקנה.
settings-about-updates-status-installing = מתכונן להתקנת { $version } ולהפעלה מחדש…
settings-about-updates-status-failed = העדכון נכשל: { $reason }
settings-about-updates-notes_title = הערות גרסה
settings-about-updates-notes_empty = לא צורפו הערות גרסה להפצה זו.
settings-about-updates-download = הורדת עדכון
settings-about-updates-cancel = ביטול הורדה
settings-about-updates-retry = נסה שוב
settings-about-updates-install_restart = עדכן והפעל מחדש
settings-about-updates-status-unpublished = נרשמת לערוץ { $channel }. עדיין לא פורסמו בו גרסאות.
settings-about-updates-status-older = הגרסה הפועלת כעת היא { $current }. בערוץ { $channel } זמינה גרסה { $version }. יש לגבות תחילה את ההגדרות. ייתכן שגרסאות ישנות יותר לא יוכלו לקרוא אותן.
settings-about-updates-open_download = פתיחת דף הגרסה
settings-about-updates-wait = המתנה לעדכון הבא
settings-about-updates-switch_download = הורדה לצורך מעבר
settings-about-updates-android_older = ייתכן שמערכת Android תחסום את ההתקנה. יש להשאיר את היישום מותקן ולהמתין לגרסה תואמת.
settings-about-updates-portable_older = יש לחלץ את תוכן הארכיון לתיקייה חדשה.
settings-about-updates-manual_mixed = תיקייה זו מכילה קבצים נוספים ({ $files }) שמחוץ לארכיון הארוז. הורד וחלץ את { $version } לתיקייה חדשה כדי שהקבצים שלך לא יידרסו.
settings-about-updates-manual_readonly = היישום אינו יכול להתעדכן במיקום זה. הורד וחלץ את { $version } למיקום שניתן לכתוב בו או עדכן עם הרשאות מנהל.
settings-about-updates-manual_managed = יש לעדכן דרך { $format }.
settings-about-updates-manual_unknown = החלפה אוטומטית מושבתת עבור מבני תיקיות לא מזוהים. הורד את { $version } וחלץ אותה לתיקייה נפרדת.
settings-about-updates-blocked = סיים פעולות פעילות לפני הפעלה מחדש לצורך עדכון: { $reason }
settings-about-updates-blocker-bvh = הקלטת BVH בעיצומה
settings-about-updates-blocker-motion = הקלטת תנועה בעיצומה
settings-about-updates-blocker-calibration = כיול בעיצומו
settings-about-updates-blocker-firmware = עדכון קושחה בעיצומו
settings-about-updates-blocker-steamvr = הפעלת SteamVR פעילה
settings-about-updates-confirm_trackers-title = להפעיל מחדש כדי להתקין את { $version }?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] עוקב אחד מחובר כעת. העדכון ישהה את המעקב ויפעיל מחדש את { -app-name }.
    [two] שני עוקבים מחוברים כעת. העדכון ישהה את המעקב ויפעיל מחדש את { -app-name }.
    *[other] { $count } עוקבים מחוברים כעת. העדכון ישהה את המעקב ויפעיל מחדש את { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = עדכן והפעל מחדש
settings-about-updates-confirm_trackers-cancel = המשך במעקב
settings-about-updates-previous_error-title = העדכון הקודם לא הסתיים
settings-about-updates-previous_error-dismiss = התעלם
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = הורדו { $received }
settings-about-updates-package_status = מעטפת { $shellVersion } (גרסת בנייה { $shellBuild }) · חבילה { $packageVersion } (גרסת בנייה { $packageBuild })
settings-about-updates-fast_ota_badge = עדכון מהיר
settings-about-updates-fast_ota_notice = עדכון חבילה קל שמוחל בהפעלה מחדש מהירה ללא תוכנית התקנה.
settings-about-updates-package_next_launch = מוכן — יוחל בהפעלה הבאה.
settings-about-updates-package_ready_notice = עדכון זה הורד ויוחל באופן אוטומטי בהפעלה הבאה.
settings-about-updates-staged_package_notice = החבילה { $version } מערוץ { $channel } כבר הורדה ותופעל בהפעלה הבאה.
settings-about-updates-extensions_staged =
    { $count ->
    [one] עדכון הרחבה אחד הוכן ויוחל בהפעלה הבאה.
    [two] שני עדכוני הרחבות הוכנו ויוחלו בהפעלה הבאה.
    *[other] { $count } עדכוני הרחבות הוכנו ויוחלו בהפעלה הבאה.
    }
app_update-title = עדכון תוכנה
app_update-ready-title = העדכון מוכן
app_update-target_version = גרסת יעד { $version }
app_update-download_size = גודל הורדה { $size }
app_update-later = מאוחר יותר
app_update-downloading-heading = מוריד עדכון…
app_update-downloading-continue_running = { -app-name } ממשיך לפעול בזמן ההורדה והאימות.
app_update-download_background = הורד ברקע
app_update-ready-question = להפעיל מחדש כעת כדי להתקין את הגרסה החדשה?
app_update-ready-later_hint = אם תמתין, העדכון שהורד יישאר מוכן להתקנה בכל עת.
app_update-ready-not_now = לא עכשיו
app_update-restart_later = הפעל מחדש מאוחר יותר
app_update-ready-restart_now = הפעל מחדש והתקן
app_update-steamvr_deferred_notice = SteamVR פועל. { -app-name } יתעדכן ויופעל מחדש כעת; אם מנהל ההתקן של OpenVR השתנה, העדכון שלו יושלם אוטומטית לאחר סגירת SteamVR.
topbar-update-available = עדכון { $version }
topbar-announcements = הודעות
topbar-announcements-unread = הודעות ({ $count } שלא נקראו)
announcements-title = הודעות
announcements-unread_badge = { $count } שלא נקראו
announcements-mark_all_read = סמן הכול כנקרא
announcements-refresh = רענן
announcements-close = סגור
announcements-unread_section = לא נקראו ({ $count })
announcements-read_section = נקראו ({ $count })
announcements-collapse = כווץ
announcements-expand = הרחב
announcements-mark_read = סמן כנקרא
announcements-read_badge = נקרא
announcements-new_badge = חדש
announcements-back = חזרה
announcements-empty = אין עדיין הודעות.
announcements-loading = טוען הודעות…
announcements-error = לא ניתן לרענן את ההודעות: { $error }
announcements-retry = נסה שוב
announcements-category-event = אירוע
announcements-category-notice = הודעה
announcements-category-update = עדכון
announcements-category-maintenance = תחזוקה
announcements-action_error = לא ניתן לשמור את מצב הקריאה: { $error }
settings-sidebar-plugins = תוספים
settings-plugins-panels_description = לוחות הגדרות המסופקים על ידי תוספים פעילים.
settings-plugins-panel_error = הצגת לוח התוסף נכשלה: { $error }
settings-plugins-panel_retry = נסה שוב
settings-plugins-page_unavailable = דף תוסף זה אינו זמין.
settings-plugins-page_back = חזרה לבית
settings-plugins-enabled = מופעל
settings-plugins-runtime-title = הרחבות NSH שנטענו
settings-plugins-runtime-empty = לא נטענו הרחבות NSH בהפעלה זו.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = רענון
settings-plugins-state-running = פועל
settings-plugins-state-trial = ניסיון
settings-plugins-state-incompatible = לא תואם
settings-plugins-state-failed = נכשל
settings-plugins-state-unknown = לא ידוע
settings-plugins-state-disabled = מושבת
settings-plugins-state-paused = מושהה
settings-plugins-requires-extension = מושהה — דורש ש-{ $id } יהיה מופעל.
settings-plugins-state-pending = יופעל בהפעלה הבאה
settings-plugins-runtime-restart_hint = התקנה, עדכון, הפעלה, השבתה או הסרה של הרחבה ייכנסו לתוקף לאחר הפעלה מחדש של { -app-name }.
settings-plugins-runtime-restart = להפעיל מחדש עכשיו
settings-plugins-uninstall = הסרה
settings-plugins-uninstall-cancel = ביטול
settings-plugins-uninstall-confirm = להסיר את { $id }? הקבצים שלה יימחקו מהמכשיר הזה.
settings-plugins-install-title = התקנת הרחבה
settings-plugins-install-description = גררו לכאן חבילת הרחבה חתומה או בחרו קובץ. הרחבה יכולה לעשות כל מה ש-{ -app-name } יכול, לכן יש להתקין רק חבילות שנחתמו על ידי חותם שאתם סומכים עליו. היא מופעלת מיד לאחר האישור.
settings-plugins-install-drop_hint = גררו לכאן חבילת הרחבה (.nshpkg)
settings-plugins-install-choose = בחירת חבילה…
settings-plugins-install-filter = חבילת הרחבה של NSH ‏(.nshpkg)
settings-plugins-install-confirm = להתקין את { $name }?
settings-plugins-install-confirm_detail = { $id }, גרסה { $version } (מהדורה { $build }). נחתמה תחת השורש { $signer }. מופעלת מיד לאחר האישור.
settings-plugins-install = התקנה
settings-plugins-runtime-dev_restart_hint = הפעל מחדש את { -app-name } ידנית כדי להחיל שינויים בהרחבות.
settings-plugins-restart-blocked_update = המתן לסיום עדכון האפליקציה לפני ההפעלה מחדש.
settings-plugins-state-uninstalling = יוסר בהפעלה מחדש
settings-plugins-state-disabling = יושבת בהפעלה מחדש
settings-plugins-state-updating = יעודכן בהפעלה מחדש
settings-plugins-install-too_large = הקובץ שנבחר חורג ממגבלת גודל החבילה של { $maxMb } MiB.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = ניהול ההתקנים נמצא כעת בגרסת בטא, ובקרת המקלט, כיול החיישנים ועדכוני הקושחה עדיין נמצאים בליטוש. בדוק את מצב ההתקן לפני צריבה, איפוס או ביטול צימוד.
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
devices-tracker-write-only-settings = פקודות מתקדמות לגשש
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
devices-cal-accel-guide = החזיקו את הגשש ללא תזוזה ב־18 תנוחות שונות בכל סדר שתרצו. אפשר להשתמש למשל ב־6 הפאות וב־12 המקצועות. המתינו לרישום כל תנוחה לפני שתעברו לבאה.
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
devices-fw-reconcile-offline = המקלט עדיין מאתחל מחדש או מנותק. המתן רגע ובדוק שוב.
devices-fw-reconcile-same-build = המקלט מחובר ופועל עם { $version }, התואם לגרסה הקודמת. אם התקנת מחדש את אותה הקושחה, העדכון כבר הושלם.
devices-fw-reconcile-same-build-generic = המקלט מחובר ופועל עם אותה גרסת קושחה כמו קודם. אם התקנת מחדש את אותה הקושחה, העדכון כבר הושלם.
devices-fw-reconcile-unconfirmed = עדיין לא ניתן לאשר את ההפעלה. בדוק את גרסת הקושחה של המקלט למטה או נסה שוב.
devices-fw-reconcile-dismiss = סמן כנבדק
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
devices-fw-usb-guide = יש לחבר את ההתקן דרך USB. עבור UF2, יש לעבור למצב עדכון קושחה (DFU) ולהמתין להופעת הכונן.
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
devices-fw-usb-opendfu = עבור OpenDFU, יש להעביר את המקלט למצב DFU. יש לבחור בקובץ ‎.hex המתאים ללוח וביציאת ה־USB הנכונה.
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
devices-cal-3d-mag-legend = ירוק: כוסה · ציאן: כיוון נוכחי ומסלול · אפור: נותר לכיסוי
devices-cal-3d-gyro-legend = X: אדום · Y: ירוק · Z: כחול. כשתתחילו לסובב את הגשש, הציר בתצוגת התלת־ממד יתיישר לפי כיוון הסיבוב.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = מחוברים: { $online } · נבחרו: { $selected }
devices-fw-select-all = בחירת כל הגששים המחוברים
devices-fw-clear-selection = ניקוי הבחירה
devices-fw-reading = קורא את פרטי הקושחה…
devices-fw-unavailable = פרטי הקושחה אינם זמינים
devices-fw-offline = במצב שינה / לא מחובר
devices-fw-matched-label = נמצאה התאמה
devices-fw-sleeping =
    { $count ->
    [one] גשש אחד במצב שינה. יש להעיר אותו כדי שהיישום יזהה אותו אוטומטית לצורך עדכון אלחוטי.
    *[other] גששים במצב שינה: { $count }. יש להעיר אותם כדי שהיישום יזהה אותם אוטומטית לצורך עדכון אלחוטי.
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
devices-fw-usb-empty = יש לחבר התקן USB במצב UF2 או OpenDFU.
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
devices-tab-active = { $label } · בתהליך
devices-dismiss = סגירה
devices-row-more = פעולות נוספות עבור { $name }
devices-pair-slots = משבצות צימוד בשימוש: { $used } מתוך { $max }
devices-channel-invalid-range = יש להזין מספר שלם בין { $min } ל־{ $max }.
devices-channel-invalid-excluded = המקלט אינו מאפשר שימוש בערוץ { $channel }.
devices-channel-filled = הוזן ערוץ { $channel }. כדי לעבור אליו, יש להחיל את הגדרת הערוץ.
devices-channel-clear-warning = הגדרת הערוץ הקבוע תימחק והמקלט יחזור לבחירה אוטומטית של ערוץ או לערוץ ברירת המחדל. הגששים עשויים להתנתק לרגע ולהתחבר מחדש.
devices-fw-select-first = כדי להוריד קושחה ולהתאים אותה למכשירים שנבחרו, יש לבחור לפחות מכשיר אחד ברשימה משמאל.
devices-fw-clear-finished = ניקוי עדכונים שהסתיימו
devices-fw-active-title = עדכוני קושחה בתהליך
devices-fw-group-trackers =
    { $count ->
    [one] גשש אחד
    [two] שני גששים
    *[other] { $count } גששים
    }
devices-cal-batch-select-all = בחירת הכול
devices-cal-batch-clear = ביטול הבחירה
devices-cal-batch-progress = מכשיר { $current } מתוך { $total }
devices-cal-manual-section = כוונון ידני של היסטי הרגישות
devices-cal-mag-disabled-hint = המגנטומטר כבוי כעת. יש להפעיל אותו לפני הכיול.
devices-cal-3d-idle = הכיול טרם התחיל · כדי לתעד את ההתקדמות, יש להתחיל בכיול
devices-cal-3d-recording = ההתקדמות מתועדת
devices-cal-3d-done = הושג יעד הכיסוי
devices-cal-phase-identify = מתבצע זיהוי של הגשש…
devices-cal-phase-wait-still = יש להשאיר את הגשש ללא תנועה…
devices-cal-phase-retrim = מתבצע כוונון עדין מחדש של החיישן…
devices-cal-phase-collect = נאספות דגימות לכיול…
devices-cal-phase-wait-pose = יש להציב את הגשש בתנוחה { $pose } מתוך 18 ולהשאיר אותו ללא תנועה
devices-cal-phase-capture-pose = מתבצעת הקלטה של תנוחה { $pose } מתוך 18…
devices-cal-phase-pose-done = מספר התנוחות שהוקלטו: { $count } מתוך 18
devices-cal-phase-retry = מתבצע ניסיון נוסף בשלב הכיול הנוכחי…
devices-cal-phase-wait-rotation = יש להתחיל לסובב את הגשש סביב הציר שנבחר
devices-cal-phase-record-rotation = הסיבוב מוקלט…
devices-cal-phase-fit = מחושבים פרמטרי הכיול…
devices-cal-phase-freeze = מודל הכיול ננעל…
devices-cal-phase-validate = תוצאות הכיול נבדקות…
devices-cal-phase-probation = היציבות נבדקת…
devices-cal-phase-apply-pending = הגדרות הכיול מוחלות…
devices-cal-phase-confirm = מתבצע אישור של הכיול…
devices-cal-phase-storage = נתוני הכיול נשמרים בזיכרון ההבזק…
devices-cal-phase-coverage = נמדד כיסוי השדה המגנטי…
devices-dev-hid-paused = מושהה
devices-dev-hid-clear = ניקוי הרשימה
devices-dev-hid-reset-filters = איפוס המסננים
devices-dev-hid-cat-pose = תנוחה
devices-dev-hid-cat-info = מידע
devices-dev-hid-cat-status = מצב
devices-dev-hid-cat-registration = רישום
devices-dev-hid-cat-command = פקודה
devices-dev-hid-cat-commandAck = אישור קבלת פקודה (ACK)
devices-dev-hid-cat-trackerEvent = אירוע גשש
devices-dev-hid-cat-firmwareInfo = פרטי הקושחה
devices-dev-hid-cat-ota = עדכון אלחוטי (OTA)
devices-dev-hid-cat-console = מסוף
devices-dev-hid-cat-other = אחר
devices-dev-raw-recording = מתבצעת לכידת נתונים
devices-dev-raw-copy-path = העתקת הנתיב
devices-dev-raw-slot-paired = משבצת מס׳ { $slot } · { $name }
devices-dev-vqf-unsaved = שינויים שטרם הוחלו
devices-dev-vqf-discard = ביטול השינויים
devices-dev-vqf-yaml-dirty-hint = לפני ייבוא או ייצוא של קובצי YAML, יש להחיל את השינויים הממתינים או לבטל אותם.
devices-dev-vqf-legend-lines = קווים:
devices-dev-vqf-legend-bands = אזורים מוצללים:
devices-pair-full = כל { $max } החריצים בשימוש. בטל צימוד של עוקב כדי לפנות חריץ.
devices-pair-identify-hint = עצור את הצימוד כדי לזהות את העוקבים החדשים.
devices-channel-use-current = הצג ערוץ מדווח
devices-cal-retry = נסה שוב
devices-cal-mag-unconfirmed = העוקב לא אישר את השינוי במגנטומטר. בדוק את המתג ונסה שוב.
devices-fw-receiver-selected = המקלט נבחר
devices-dev-raw-slot-offline = חריץ #{ $slot } · { $name } (לא מקוון)
devices-dev-raw-disconnected = { $serial } נותק
devices-dev-raw-manual-slot = חריץ ידני
devices-dev-vqf-replace = טעינת הקלטה אחרת תבטל את הגדרות ה-VQF שלא הוחלו.
devices-dev-vqf-discard-load = בטל וטען
devices-fw-cancel-batch = בטל אצווה
devices-pair-target-reached = היעד הושג. בחר «עצור צימוד» כדי לסיים.
devices-wifi-forget-warning = שכחת מכשיר Wi-Fi זה מסירה את כל החיישנים שלו ומוחקת את שיוכי הגוף, כיווני ההתקנה והשמות השמורים שלהם.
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

settings-plugins-device_action-unknown_actor = הרחבה
settings-plugins-device_action-confirm_title = לאפשר את "{ $action }"?
settings-plugins-device_action-confirm_description = { $actor } מבקשת להפעיל את "{ $action }" על { $target }.
settings-plugins-device_action-confirm_allow = אפשר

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
