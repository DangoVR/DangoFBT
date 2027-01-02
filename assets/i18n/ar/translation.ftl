# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = جاري التحميل...
websocket-connection_lost = تعطل الخادم!
websocket-connection_lost-desc = يبدو أن خادم { -app-name } تعطل. تحقق من السجلات وأعد تشغيل البرنامج
startup-port-in-use = منفذ المتتبّعات قيد الاستخدام
startup-port-busy = أغلق التطبيق الذي يستخدم هذا المنفذ، ثم حاول مجددًا.
startup-slimevr-running = يستخدم SlimeVR Server هذا المنفذ. سيؤدي إغلاقه إلى توقف التتبّع في SlimeVR.
startup-close-slimevr = إغلاق SlimeVR Server وإعادة المحاولة
startup-closing-slimevr = جارٍ إغلاق SlimeVR Server…
startup-close-slimevr-failed = تعذّر إغلاق SlimeVR Server. أغلقه يدويًا، ثم حاول مجددًا.
websocket-timedout = تعذر الاتصال بالخادم
websocket-timedout-desc = يبدو أن خادم { -app-name } قد تعطل أو انتهت مهلته. تحقق من السجلات وأعد تشغيل البرنامج
websocket-report-question = ساعدنا في إصلاح هذه المشكلة بإرسال تقرير خطأ.
websocket-report-send = إرسال التقرير
websocket-report-sent = تم إرسال التقرير. شكرًا لك!
websocket-error-close = الخروج من { -app-name }
websocket-error-logs = فتح مجلد السجلات

## Update notification
version_update-title = نسخة جديدة متوفرة: { $version }
version_update-description = سيؤدي النقر على "{ version_update-update }" إلى تنزيل مثبت { -app-name } نيابة عنك.
version_update-update = تحديث
version_update-close = أغلق

## Tips
tips-find_tracker = لست متأكد من أجهزة التعقب؟ قم بتحريك الجهاز لتحديد العنصر المناسب.
tips-do_not_move_heels = يرجى عدم تحريك كاحليك أثناء التسجيل!
tips-file_select = اسحب الملفات وأفلتها لاستخدامها، أو <u>تصفح</u>.
tips-failed_webgl = فشل تهيئة WebGL.

## Units
unit-meter = متر
unit-foot = قدم
unit-inch = بوصة
unit-cm = سم

## Dropdown
dropdown_select-all = تحديد الكل
dropdown_unselect-all = إلغاء تحديد الكل

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = إظهار كلمة المرور
input-password-hide = إخفاء كلمة المرور

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = مسح الملف
file_input-clear_folder = مسح المجلد

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = فتح التوثيق
titlebar-search = بحث
titlebar-settings = فتح الإعدادات
titlebar-update = تنزيل التحديث
titlebar-minimize = تصغير
titlebar-maximize = تكبير
titlebar-close = أغلق
titlebar-profiles = الملفات الشخصية
titlebar-profiles-tooltip = التبديل بين ملفات الإعدادات وملفات المستخدمين
titlebar-profiles-settings = الإعدادات
titlebar-profiles-user = المستخدم
titlebar-profiles-manage = إدارة الملفات الشخصية

## Body parts
body_part-NONE = غير محدد
body_part-HEAD = الرأس
body_part-NECK = العنق
body_part-RIGHT_SHOULDER = الكتف الأيمن
body_part-RIGHT_UPPER_ARM = العضد الأيمن
body_part-RIGHT_LOWER_ARM = الساعد الأيمن
body_part-RIGHT_HAND = اليد اليمنى
body_part-RIGHT_UPPER_LEG = الفخذ الأيمن
body_part-RIGHT_LOWER_LEG = الكاحل الأيمن
body_part-RIGHT_FOOT = القدم اليمنى
body_part-UPPER_CHEST = أعلى الصدر
body_part-LOWER_CHEST = أسفل الصدر
body_part-UPPER_WAIST = أعلى الخصر
body_part-LOWER_WAIST = أسفل الخصر
body_part-HIP = الورك
body_part-LEFT_SHOULDER = الكتف الأيسر
body_part-LEFT_UPPER_ARM = العضد الأيسر
body_part-LEFT_LOWER_ARM = الساعد الأيسر
body_part-LEFT_HAND = اليد اليسرى
body_part-LEFT_UPPER_LEG = الفخذ الأيسر
body_part-LEFT_LOWER_LEG = الكاحل الأيسر
body_part-LEFT_FOOT = القدم اليسرى
body_part-LEFT_THUMB_METACARPAL = عظم مشط الإبهام الأيسر
body_part-LEFT_THUMB_PROXIMAL = الإبهام الأيسر القريب
body_part-LEFT_THUMB_DISTAL = الإبهام الأيسر البعيد
body_part-LEFT_INDEX_PROXIMAL = السبابة اليسرى القريبة
body_part-LEFT_INDEX_INTERMEDIATE = السبابة اليسرى المتوسطة
body_part-LEFT_INDEX_DISTAL = السبابة اليسرى البعيدة
body_part-LEFT_MIDDLE_PROXIMAL = الجزء الأوسط الأيسر القريب
body_part-LEFT_MIDDLE_INTERMEDIATE = الوسط الأيسر المتوسط
body_part-LEFT_MIDDLE_DISTAL = الجزء الأوسط الأيسر البعيد
body_part-LEFT_RING_PROXIMAL = الحلقة اليسرى القريبة
body_part-LEFT_RING_INTERMEDIATE = الحلقة اليسرى المتوسطة
body_part-LEFT_RING_DISTAL = الحلقة اليسرى البعيدة
body_part-LEFT_LITTLE_PROXIMAL = الجزء الأيسر الصغير القريب
body_part-LEFT_LITTLE_INTERMEDIATE = اليسار الصغير المتوسط
body_part-LEFT_LITTLE_DISTAL = الجزء البعيد الأيسر الصغير
body_part-RIGHT_THUMB_METACARPAL = مشط الإبهام الأيمن
body_part-RIGHT_THUMB_PROXIMAL = الإبهام الأيمن القريب
body_part-RIGHT_THUMB_DISTAL = الإبهام الأيمن البعيد
body_part-RIGHT_INDEX_PROXIMAL = السبابة اليمنى القريبة
body_part-RIGHT_INDEX_INTERMEDIATE = السبابة اليمنى المتوسطة
body_part-RIGHT_INDEX_DISTAL = السبابة اليمنى البعيدة
body_part-RIGHT_MIDDLE_PROXIMAL = منتصف اليمين القريب
body_part-RIGHT_MIDDLE_INTERMEDIATE = الوسط الأيمن المتوسط
body_part-RIGHT_MIDDLE_DISTAL = منتصف اليمين البعيد
body_part-RIGHT_RING_PROXIMAL = الحلقة اليمنى القريبة
body_part-RIGHT_RING_INTERMEDIATE = الحلقة اليمنى المتوسطة
body_part-RIGHT_RING_DISTAL = الحلقة اليمنى البعيدة
body_part-RIGHT_LITTLE_PROXIMAL = الجزء القريب الأيمن الصغير
body_part-RIGHT_LITTLE_INTERMEDIATE = المتوسط ​​الصغير الأيمن
body_part-RIGHT_LITTLE_DISTAL = الجزء البعيد الصغير الأيمن
body_part-LEFT_BIG_TOE = إصبع القدم الكبير الأيسر
body_part-LEFT_INDEX_TOE = إصبع القدم الثاني الأيسر
body_part-LEFT_MIDDLE_TOE = إصبع القدم الأوسط الأيسر
body_part-LEFT_RING_TOE = إصبع القدم الرابع الأيسر
body_part-LEFT_LITTLE_TOE = إصبع القدم الصغير الأيسر
body_part-RIGHT_TOES = أصابع القدم اليمنى
body_part-RIGHT_BIG_TOE = إصبع القدم الكبير الأيمن
body_part-RIGHT_INDEX_TOE = إصبع القدم الثاني الأيمن
body_part-RIGHT_MIDDLE_TOE = إصبع القدم الأوسط الأيمن
body_part-RIGHT_RING_TOE = إصبع القدم الرابع الأيمن
body_part-RIGHT_LITTLE_TOE = إصبع القدم الصغير الأيمن

## Proportions
skeleton_bone-NONE = غير محدد
skeleton_bone-NECK = طول العنق
skeleton_bone-NECK-desc = هذه هي المسافة من منتصف رأسك إلى قاعدة رقبتك.
    لضبطها ، حرك رأسك لأعلى ولأسفل كما لو كنت تومئ رأسك أو تميل رأسك
    إلى اليسار واليمين وقم بتعديله حتى تصبح أي حركة في أجهزة التتبع الأخرى ضئيلة.
skeleton_bone-torso_group = طول الجذع
skeleton_bone-torso_group-desc = هذه هي المسافة من قاعدة رقبتك إلى وركيك.
    لتعديلها، غيّر القيمة أثناء الوقوف بشكل مستقيم حتى يتحاذى وركاك الافتراضيان مع وركيك الحقيقيين.
skeleton_bone-UPPER_CHEST = طول أعلى الصدر
skeleton_bone-UPPER_CHEST-desc = هذه هي المسافة من قاعدة رقبتك إلى منتصف صدرك.
    لتعديلها، اضبط «{ skeleton_bone-torso_group }» بشكل صحيح أولًا، ثم غيّر القيمة في وضعيات مختلفة
    (الجلوس، الانحناء، الاستلقاء، إلخ) حتى يتطابق عمودك الفقري الافتراضي مع عمودك الفقري الحقيقي.
skeleton_bone-LOWER_CHEST = طول أسفل الصدر
skeleton_bone-LOWER_CHEST-desc = هذه هي المسافة من منتصف صدرك إلى منتصف عمودك الفقري.
    لتعديلها، اضبط «{ skeleton_bone-torso_group }» بشكل صحيح أولًا، ثم غيّر القيمة في وضعيات مختلفة
    (الجلوس، الانحناء، الاستلقاء، إلخ) حتى يتطابق عمودك الفقري الافتراضي مع عمودك الفقري الحقيقي.
skeleton_bone-UPPER_WAIST = طول أعلى الخصر
skeleton_bone-UPPER_WAIST-desc = هذه هي المسافة من منتصف عمودك الفقري إلى ما فوق سُرّتك بقليل.
    لتعديلها، اضبط «{ skeleton_bone-torso_group }» بشكل صحيح أولًا، ثم غيّر القيمة في وضعيات مختلفة
    (الجلوس، الانحناء، الاستلقاء، إلخ) حتى يتطابق عمودك الفقري الافتراضي مع عمودك الفقري الحقيقي.
skeleton_bone-LOWER_WAIST = طول أسفل الخصر
skeleton_bone-LOWER_WAIST-desc = هذه هي المسافة من فوق سُرّتك بقليل إلى ما تحتها بقليل.
    لتعديلها، اضبط «{ skeleton_bone-torso_group }» بشكل صحيح أولًا، ثم غيّر القيمة في وضعيات مختلفة
    (الجلوس، الانحناء، الاستلقاء، إلخ) حتى يتطابق عمودك الفقري الافتراضي مع عمودك الفقري الحقيقي.
skeleton_bone-HIP = طول الورك
skeleton_bone-HIP-desc = هذه هي المسافة من تحت سُرّتك بقليل إلى وركيك.
    لتعديلها، اضبط «{ skeleton_bone-torso_group }» بشكل صحيح أولًا، ثم غيّر القيمة في وضعيات مختلفة
    (الجلوس، الانحناء، الاستلقاء، إلخ) حتى يتطابق عمودك الفقري الافتراضي مع عمودك الفقري الحقيقي.
skeleton_bone-HIPS_WIDTH = عرض الورك
skeleton_bone-HIPS_WIDTH-desc = هذه هي المسافة بين بداية ساقيك.
    لتعديلها، نفّذ إعادة ضبط كاملة مع إبقاء ساقيك مستقيمتين ثم غيّر القيمة حتى
    تتطابق ساقاك الافتراضيتان مع ساقيك الحقيقيتين أفقيًا.
skeleton_bone-leg_group = طول الساق
skeleton_bone-leg_group-desc = هذه هي المسافة من وركيك إلى قدميك.
    لتعديلها، اضبط «{ skeleton_bone-torso_group }» بشكل صحيح أولًا، ثم غيّر القيمة
    حتى تصبح قدماك الافتراضيتان على نفس مستوى قدميك الحقيقيتين.
skeleton_bone-UPPER_LEG = طول الفخذ
skeleton_bone-UPPER_LEG-desc = هذه هي المسافة من وركيك إلى ركبتيك.
    لتعديلها، اضبط «{ skeleton_bone-leg_group }» بشكل صحيح أولًا، ثم غيّر القيمة
    حتى تصبح ركبتاك الافتراضيتان على نفس مستوى ركبتيك الحقيقيتين.
skeleton_bone-LOWER_LEG = طول الساق السفلي
skeleton_bone-LOWER_LEG-desc = هذه هي المسافة من ركبتيك إلى كاحليك.
    لتعديلها، اضبط «{ skeleton_bone-leg_group }» بشكل صحيح أولًا، ثم غيّر القيمة
    حتى تصبح ركبتاك الافتراضيتان على نفس مستوى ركبتيك الحقيقيتين.
skeleton_bone-FOOT_DISTANCE = ارتفاع الكاحل
skeleton_bone-FOOT_DISTANCE-desc = المسافة العمودية من محور الكاحل إلى الأرض.
skeleton_bone-FOOT_LENGTH = طول القدم
skeleton_bone-FOOT_LENGTH-desc = هذه هي المسافة من كاحليك إلى أصابع قدميك.
    لتعديلها، قف على أطراف أصابعك وغيّر القيمة حتى تبقى قدماك الافتراضيتان ثابتتين في مكانهما.
skeleton_bone-FOOT_SHIFT = إمالة القدم
skeleton_bone-FOOT_SHIFT-desc = تمثل هذه القيمة المسافة الأفقية من ركبتك إلى كاحلك.
    تُحرّك نقطة ارتكاز قدميك لتلائم هياكل الشخصيات المختلفة.
    لتعديلها، أمِل إحدى قدميك للأسفل بعد المعايرة داخل اللعبة. إذا تحركت ساقك للأسفل عند فعل ذلك،
    فزِد القيمة؛ وإذا تحركت للأعلى، فأنقصها. تأكد من إعادة المعايرة بعد تغييرها.
skeleton_bone-SHOULDERS_DISTANCE = مسافة الكتفين
skeleton_bone-SHOULDERS_DISTANCE-desc = هذه هي المسافة العمودية من قاعدة رقبتك إلى كتفيك.
    لتعديلها، اضبط «{ skeleton_bone-UPPER_ARM }» على 0 وغيّر القيمة حتى يتحاذى متتبّعا المرفق الافتراضيان
    عموديًا مع كتفيك الحقيقيين.
skeleton_bone-SHOULDERS_WIDTH = عرض الكتفين
skeleton_bone-SHOULDERS_WIDTH-desc = هذه هي المسافة الأفقية بين كتفيك.
    لتعديلها، اضبط «{ skeleton_bone-UPPER_ARM }» على 0 وغيّر القيمة حتى يتحاذى متتبّعا المرفق الافتراضيان
    أفقيًا مع كتفيك الحقيقيين.
skeleton_bone-arm_group = طول الذراع
skeleton_bone-arm_group-desc = هذه هي المسافة من كتفيك إلى معصميك.
    لتعديلها، اضبط «{ skeleton_bone-SHOULDERS_DISTANCE }» بشكل صحيح أولًا، واضبط «{ skeleton_bone-HAND }»
    على 0 ثم غيّر القيمة حتى يتحاذى متتبّعا اليد مع معصميك.
skeleton_bone-UPPER_ARM = طول العضد
skeleton_bone-UPPER_ARM-desc = هذه هي المسافة من كتفيك إلى مرفقيك.
    لتعديلها، اضبط «{ skeleton_bone-arm_group }» بشكل صحيح أولًا، ثم غيّر القيمة حتى
    يتحاذى متتبّعا المرفق مع مرفقيك الحقيقيين.
skeleton_bone-LOWER_ARM = طول الساعد
skeleton_bone-LOWER_ARM-desc = هذه هي المسافة من مرفقيك إلى معصميك.
    لتعديلها، اضبط «{ skeleton_bone-arm_group }» بشكل صحيح أولًا، ثم غيّر القيمة حتى
    يتحاذى متتبّعا المرفق مع مرفقيك الحقيقيين.
skeleton_bone-HAND = طول اليد
skeleton_bone-HAND-desc = هذه هي المسافة من معصميك إلى مفاصل أصابعك.
    لتعديلها، اضبط «{ skeleton_bone-arm_group }» بشكل صحيح أولًا، ثم غيّر القيمة حتى يتحاذى
    متتبّعا اليد عموديًا مع مفاصل أصابعك.

## Tracker reset buttons
reset-reset_all = إعادة تعيين جميع النسب
reset-reset_all_warning-reset = إعادة تعيين النسب
reset-reset_all_warning-cancel = إلغاء
reset-full = اعاده تعيين
reset-mounting = إعادة تعيين التركيب
reset-mounting-feet = معايرة القدمين
reset-mounting-toes = معايرة أصابع القدمين
reset-mounting-fingers = معايرة الأصابع
reset-yaw = إعادة تعيين الانعراج
reset-error-mounting-need_full_reset = يلزم إجراء إعادة ضبط كاملة قبل معايرة التثبيت
reset-error-yaw-need_full_reset = يلزم إجراء إعادة ضبط كاملة قبل إعادة ضبط الانعراج
reset-error-need_positional_head = تتطلب المعايرة بالخطوة نظارة واقع افتراضي أو متتبّعًا يدعم التموضع المكاني
reset-error-no_trackers = لا يتوفر أي متتبّع
reset-error-no_feet_tracker = لم يتم تعيين متتبّع للقدمين أو لا يتوفر واحد

## Navigation bar
navbar-home = الصفحة الرئيسية
navbar-devices = Devices
navbar-body_proportions = نسب الجسم
navbar-trackers_assign = تعيين جهاز التعقب
navbar-mounting = معايرة التركيب
navbar-onboarding = معالج الإعداد
navbar-recordings = التسجيلات
navbar-settings = الإعدادات
navbar-connect_trackers = توصيل المتتبّعات

## Biovision hierarchy recording
bvh-start_recording = تسجيل BVH
bvh-stop_recording = حفظ تسجيل BVH
bvh-recording = تسجيل...
bvh-open_error = تعذّر فتح ملف BVH. تحقّق من مسار الحفظ وأذونات الكتابة.
bvh-save_title = حفظ تسجيل BVH

## Motion recording and playback
motion-title = تسجيلات الحركة
motion-record = بدء التسجيل
motion-open = فتح تسجيل
motion-recent = التسجيلات الأخيرة
motion-forget = إزالة { $name } من قائمة التسجيلات الأخيرة
motion-open-folder = فتح المجلد الذي يحتوي على التسجيل
motion-folder-error = تعذّر فتح المجلد.
motion-open-error = تعذّر فتح { $name }.
motion-record-description = سجّل بيانات التتبع وتغييرات الإعدادات وعمليات المعايرة.
motion-open-description = شغّل ملف ‎.dangofbt_rec وراجع كل إجراء.
motion-starting = جارٍ بدء التسجيل…
motion-recording = جارٍ التسجيل · { $time }
motion-saving = جارٍ حفظ التسجيل…
motion-saved = حُفظ التسجيل · { $time }
motion-error = فشل التسجيل · { $time }
motion-background = يستمر التسجيل عند الانتقال إلى صفحات أخرى. استخدم الشريط العلوي لإيقافه وحفظه.
motion-stop = إيقاف وحفظ
motion-hide = العودة إلى التتبع
motion-review = مراجعة التسجيل
motion-info = أجهزة التتبع: { $count } · { $build } · { $platform }
motion-back = إغلاق التسجيل
motion-incomplete = انقطع التسجيل. لا يتوفر سوى الجزء المستعاد.
motion-offline = تشغيل محلي
motion-comparison = أُجري التسجيل بإصدار مختلف أو على منصة أخرى. قد تختلف الحركة قليلًا عند إعادة حسابها.
motion-timeline = موضع التشغيل
motion-prev = الإطار السابق
motion-next = الإطار التالي
motion-play = تشغيل
motion-pause = إيقاف مؤقت
motion-rewind = رجوع { $seconds } ثوانٍ
motion-forward = تقدّم { $seconds } ثوانٍ
motion-speed = السرعة
motion-events = الأحداث
motion-inspect = فحص
motion-excerpt = مقطع
motion-no-events = لا توجد أحداث في هذا التسجيل.
motion-in = تحديد البداية
motion-out = تحديد النهاية
motion-export = حفظ المقطع باسم…
motion-exported = حُفظ المقطع.

## Tracking pause
tracking-unpaused = إيقاف التعقب مؤقتا
tracking-paused = إلغاء الإيقاف التعقب

## Widget: Developer settings
widget-developer_mode = وضع المطوّر
widget-developer_mode-high_contrast = تباين عالي
widget-developer_mode-precise_rotation = دوران دقيق
widget-developer_mode-fast_data_feed = تغذية البيانات السريعة
widget-developer_mode-raw_slime_rotation = الدوران الصافي

## Widget: IMU Visualizer
widget-imu_visualizer = دوران
widget-imu_visualizer-preview = عرض
widget-imu_visualizer-hide = إخفاء
widget-imu_visualizer-rotation_raw = صافي
widget-imu_visualizer-rotation_preview = عرض مسبق
widget-imu_visualizer-acceleration = التسارع
widget-imu_visualizer-position = الموضع
widget-imu_visualizer-continuous_calibration = المعايرة المستمرة

## Tracker status
tracker-status-none = لا توجد حالة
tracker-status-busy = مشغول
tracker-status-error = خطأ
tracker-status-disconnected = فقد الاتصال
tracker-status-occluded = محجوب
tracker-status-ok = حسنًا
tracker-status-timed_out = انتهت المهله
tracker-status-sleeping = في وضع السكون

## Tracker status columns
tracker-table-column-name = الاسم
tracker-table-column-type = النوع
tracker-table-column-battery = البطارية
tracker-table-column-ping = بينج
tracker-table-column-tps = تي بي أس
tracker-table-column-temperature = درجة الحرارة درجة مئوية
tracker-table-column-linear-acceleration = تسارع X/Y/Z
tracker-table-column-rotation = دوران X / Y / Z
tracker-table-column-position = موضع X/Y/Z
tracker-table-column-continuous_calibration = المعايرة المستمرة
tracker-table-column-url = عنوان URL
tracker-table-column-pairing_id = معرّف الاقتران

## Tracker rotation
tracker-rotation-front = المقدمة
tracker-rotation-front_left = أمامي-يسار
tracker-rotation-front_right = أمامي -يمين
tracker-rotation-left = اليسار
tracker-rotation-right = اليمين
tracker-rotation-back = الخلف
tracker-rotation-back_left = الخلف اليسار
tracker-rotation-back_right = الخلف الأيمن
tracker-rotation-custom = مخصص
tracker-rotation-mounting_reset = (باستخدام اتجاه إعادة ضبط التثبيت)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = المصنّع
tracker-infos-display_name = اسم العرض
tracker-infos-custom_name = اسم مخصص
tracker-infos-url = عنوان URL لجهاز التعقب
tracker-infos-hardware_identifier = معرف الجهاز
tracker-infos-mac_address = عنوان MAC
tracker-infos-imu = مستشعر IMU
tracker-infos-board_type = اللوحة الرئيسية
tracker-infos-network_version = نسخة البروتوكول
tracker-infos-pairing_id = معرّف الاقتران
tracker-infos-magnetometer = المقياس المغناطيسي
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] ملغي
    [ENABLED] فعال
    *[NOT_SUPPORTED] غير مدعوم
    }
tracker-infos-packet_loss = فقدان الحزم
tracker-infos-packets_lost = الحزم المفقودة
tracker-infos-packets_received = الحزم المستلمة

## Tracker settings
tracker-settings-back = ارجع إلى قائمة أجهزة التعقب
tracker-settings-title = إعدادات جهاز التعقب
tracker-settings-assignment_section = التكليف
tracker-settings-assignment_section-description = أي جزء من الجسم تم تعيين جهاز التعقب له.
tracker-settings-mounting_section = مكان التركيب
tracker-settings-mounting_section-description = أين تم تركيب جهاز التعقب؟
tracker-settings-mounting_section-edit = تعديل التركيب
tracker-settings-use_mag = اسمح بالمقياس المغناطيسي على هذا المتتبع

# Multiline!
tracker-settings-use_mag-description = هل يجب أن يستخدم هذا المتتبّع مقياس المغناطيسية لتقليل الانجراف عند السماح باستخدامه؟ <b>لا تُطفئ المتتبّع أثناء تبديل هذا الخيار!</b>

    يجب السماح باستخدام مقياس المغناطيسية أولًا، <magSetting>انقر هنا للانتقال إلى الإعداد</magSetting>.
tracker-settings-use_mag-label = السماح بالمقياس المغناطيسي

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = إزاحة العظم
tracker-settings-bone_offset_section-description = إزاحة العظم عن هذا المتتبّع بالأمتار.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = اسم جهاز التعقب
tracker-settings-name_section-description = أعطها لقب لطيف :)
tracker-settings-name_section-placeholder = ساق نايتي بيست اليسرى
tracker-settings-name_section-label = اسم جهاز التعقب
tracker-settings-name_section-save_error = تعذّر حفظ اسم المتتبّع.
tracker-settings-forget = انسي جهاز التعقب
tracker-settings-forget-description = يفصل هذا الخيار المتتبّع ويزيله من { -app-name } مع إعداداته المحفوظة (جزء الجسم، التثبيت، الاسم). إذا كان لا يزال قيد التشغيل، فسيظهر ضمن المتتبّعات الجديدة في الصفحة الرئيسية لتتمكن من إضافته مجددًا.
tracker-settings-forget-label = ننسى جهاز التعقب
tracker-settings-forget-modal-title = نسيان هذا المتتبّع؟
tracker-settings-forget-modal-cancel = إلغاء
tracker-settings-forget-modal-confirm = نسيان المتتبّع
tracker-settings-imu_graphs-title = بيانات المتتبّع المباشرة
tracker-settings-imu_graphs-raw_accel = التسارع الخام
tracker-settings-imu_graphs-linear_accel = التسارع الخطي
tracker-settings-imu_graphs-raw_rotation = الدوران الخام
tracker-settings-imu_graphs-rotation = الدوران
tracker-settings-imu_graphs-live-pause = إيقاف البث المباشر مؤقتًا
tracker-settings-imu_graphs-live-resume = استئناف البث المباشر
tracker-settings-update-unavailable-v2 = لم يتم العثور على إصدارات
tracker-settings-update-incompatible = تعذّر التحديث. اللوحة أو إصدار البرنامج الثابت غير متوافق
tracker-settings-update-low-battery = تعذّر التحديث. مستوى البطارية أقل من 50%
tracker-settings-update-up_to_date = حديث
tracker-settings-update-blocked = التحديث غير متاح؛ لا يوجد إصدار آخر متاح.
tracker-settings-update = التحديث الآن
tracker-settings-update-title = إصدار البرنامج الثابت
tracker-settings-current-version = الحالي
tracker-settings-latest-version = الأحدث
tracker-settings-build-date = تاريخ البناء
tracker-settings-bootloader = محمّل الإقلاع
device-firmware-target = اللوحة المستهدفة
device-firmware-size = حجم البرنامج الثابت
device-firmware-ota = بروتوكول OTA
device-firmware-flash-base = عنوان أساس ذاكرة الفلاش
device-firmware-refresh = تحديث معلومات البرنامج الثابت
device-firmware-pending = جارٍ التحديث…
device-firmware-success = تم تحديث المعلومات
device-firmware-failed = تعذّر تحديث المعلومات

## Dongle settings
dongle-infos-model = الطراز
dongle-infos-hardware_revision = مراجعة الأجهزة
dongle-status-connected = متصل
dongle-status-disconnected = فقد الاتصال
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = ارجع إلى قائمة أجهزة التعقب
dongle-settings-title = إعدادات المستقبل
dongle-settings-name_section = اسم المستقبل
dongle-settings-name_section-description = أعطها لقب لطيف :)
dongle-settings-name_section-placeholder = مستقبل USB الخاص بفوتورا
dongle-settings-update = التحديث الآن
dongle-settings-update-title = إصدار البرنامج الثابت
dongle-settings-paired_trackers = المتتبّعات المقترنة
dongle-settings-paired_trackers-empty = لا توجد متتبّعات مقترنة بهذا المستقبل بعد.
dongle-settings-pair = إقران متتبّع
dongle-settings-forget_tracker = نسيان
dongle-settings-forget_tracker_aria = نسيان { $name }
dongle-settings-telemetry-title = القياس عن بُعد المباشر
dongle-settings-telemetry-select_trackers = تحديد المتتبّعات
dongle-settings-telemetry-select_trackers-summary = { $count } من { $total } متتبّعات
dongle-settings-telemetry-show_min_max = الأدنى/الأقصى
dongle-settings-telemetry-chart_rssi = قوة الإشارة (RSSI) · dBm
dongle-settings-telemetry-chart_loss = فقدان الحزم · %
dongle-settings-telemetry-chart_gaps = أحداث فجوات الفقدان · فجوات الحزم نسبةً إلى TPS
dongle-settings-telemetry-footnote = تشير أحداث فجوات الفقدان إلى الفترات التي تأخرت فيها تحديثات الحزم نسبةً إلى معدل TPS للمتتبّع. وتدل العلامات الأغمق والأعرض على مدد انقطاع أطول.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = إيقاف البث المباشر مؤقتًا
dongle-settings-telemetry-live-resume = استئناف البث المباشر

## Tracker part card info
tracker-part_card-unassigned = غير محدد

## Body assignment menu
body_assignment_menu = أين تريد أن يكون هذا الجهاز التعقب؟
body_assignment_menu-description = اختر الموقع الذي تريد تعيين هذا جهاز التعقب. بدلاً من ذلك، يمكنك اختيار إدارة جميع أجهزة التعقب مرة واحدة بدلاً من إدارة كل جهاز تلو الآخر.
body_assignment_menu-manage_trackers = إدارة جميع أجهزة التعقب

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>تحذير:</b> يمكن أن يكون جهاز تعقب الرقبة مميتا إذا تم شدها كثيراً،
    يمكن للحزام أن يقطع الدورة الدموية إلى رأسك!
tracker_selection_menu-neck_warning-done = أفهم المخاطر
tracker_selection_menu-neck_warning-cancel = إلغاء

## Mounting menu
mounting_selection_menu = أين تريد أن يكون جهاز التعقب؟
mounting_selection_menu-close = أغلق

## Sidebar settings
settings-advanced_section = الإعدادات المتقدمة
settings-sidebar-profiles = الملفات الشخصية
settings-profiles-settings = ملفات الإعدادات
settings-profiles-settings-description = إعدادك الكامل: المتتبّعات والمخرجات وإعادات الضبط واختصارات المفاتيح وكل الإعدادات الأخرى. يؤدي التبديل إلى تطبيقه فورًا.
settings-profiles-user = ملفات المستخدمين
settings-profiles-user-description = الشخص الذي يرتدي المتتبّعات: الطول ونِسب الجسم.
settings-profiles-new_settings = ملف شخصي جديد
settings-profiles-new_user = ملف شخصي جديد
settings-profiles-default_name = الملف الشخصي { $n }
settings-profiles-start_from = البدء من
settings-profiles-start_from-defaults = الإعدادات الافتراضية
settings-profiles-start_from-copy = نسخة من { $name }
settings-profiles-name = اسم الملف الشخصي
settings-profiles-create = إنشاء
settings-profiles-save = حفظ
settings-profiles-cancel = إلغاء
settings-profiles-rename = إعادة تسمية
settings-profiles-duplicate = تكرار
settings-profiles-delete = حذف
settings-profiles-delete-active = حدد ملفًا شخصيًا آخر لحذف هذا الملف
settings-profiles-delete_action = حذف
settings-profiles-delete_confirm = هل تريد حذف «{ $name }»؟ لا يمكن التراجع عن هذا الإجراء.
settings-profiles-copy_name = نسخة { $name }
settings-profiles-error-invalid_kind = نوع الملف الشخصي مفقود.
settings-profiles-error-invalid_name = يمكن أن تحتوي الأسماء على أحرف وأرقام ومسافات و - و _ فقط، بحد أقصى 64 حرفًا.
settings-profiles-error-already_exists = يوجد ملف شخصي بهذا الاسم بالفعل.
settings-profiles-error-not_found = لم يعد هذا الملف الشخصي موجودًا.
settings-profiles-error-is_active = لا يمكن حذف الملف الشخصي المحدد. حدد ملفًا آخر أولًا.
settings-sidebar-search = البحث في الإعدادات والصفحات
settings-sidebar-search-empty = لا توجد نتائج تطابق بحثك
settings-sidebar-search-hint = اكتب للبحث في جميع الإعدادات والصفحات
settings-sidebar-search-navigate = تنقّل
settings-sidebar-search-open = فتح
settings-sidebar-search-close = إغلاق
settings-search-section-page = صفحة
settings-search-manual_proportions = النسب اليدوية
settings-sidebar-general = الاعدادات العامة
settings-sidebar-outputs = المخرجات
settings-sidebar-routing = توجيه العظام
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = إعادات الضبط
settings-sidebar-continuous_calibration = المعايرة المستمرة
settings-sidebar-tracking = التتبع
settings-sidebar-trackers = أجهزة التعقب
settings-sidebar-interface = واجهة المستخدم
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = التقاط الحركة وVMC
settings-sidebar-utils = الأدوات المساعدة
settings-sidebar-serial = وحدة التحكم التسلسلية
settings-sidebar-logs = السجلات
settings-sidebar-appearance = مظهر
settings-sidebar-home = الشاشة الرئيسية
settings-sidebar-checklist = قائمة التحقق من التتبع
settings-sidebar-behavior = سلوك
settings-sidebar-firmware-tool = أداة برامج الجهاز المصنوع بنفسك
settings-sidebar-vrc_warnings = تحذيرات إعدادات VRChat
settings-sidebar-advanced = متقدم

## Bone routing settings
settings-routing = توجيه العظام
settings-routing-description = اختر ما يرسله كل مخرج.
    يمكن لكل من SteamVR/Monado وVRChat OSC وVMC استقبال مجموعة مختلفة من أجزاء الجسم.
settings-routing-mode = وضع التوجيه
settings-routing-automatic-label = التوجيه التلقائي
settings-routing-automatic-description = يرسل كل عظم إلى أفضل مخرج حتى لا يُرسل أي شيء مرتين. أوقِفه لاختيار المخرجات لكل عظم بنفسك.
settings-routing-bone = العظم
settings-routing-cell-required = إلزامي لهذا المخرج
settings-routing-cell-unavailable = المخرج غير متوفر على هذه المنصة
settings-routing-cell-duplicate = العظم موجَّه إلى عدة مخرجات، مما قد يُظهر أجهزة تتبع مكررة في التطبيقات
settings-routing-duplicate-warning =
    { $boneCount ->
    [zero] العظام { $bones } موجَّهة
    [one] العظم { $bones } موجَّه
    [two] العظمان { $bones } موجَّهان
    [few] العظام { $bones } موجَّهة
    [many] العظام { $bones } موجَّهة
    *[other] العظام { $bones } موجَّهة
    } إلى مخرجات متعددة ({ $outputs })، مما قد يُظهر أجهزة تتبع مكررة في التطبيقات.
settings-routing-outputs = المخرجات
settings-routing-bones = العظام
settings-routing-bones-description = أوقِف التوجيه التلقائي لاختيار العظام لكل مخرج بنفسك.
settings-routing-legend-sent = مُرسَل
settings-routing-legend-not_sent = مدعوم، غير مُرسَل
settings-routing-legend-unsupported = غير مدعوم
settings-routing-legend-editable = قابل للتبديل
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = تم توجيه { $routed } من أصل { $accepts } من العظام
settings-routing-output-badge-sending = جارٍ الإرسال
settings-routing-output-sending-description = متصل ويستقبل بيانات العظام.
settings-routing-output-badge-stopped = غير قيد التشغيل
settings-routing-output-stopped-description = برنامج تشغيل SteamVR أو Monado غير متصل.
settings-routing-output-badge-idle = خامل
settings-routing-output-idle-description = مُفعَّل، ولكن لم يتم العثور على نقطة نهاية بعيدة.
settings-routing-output-badge-off = متوقف
settings-routing-output-off-description = معطَّل في إعداداته.
settings-routing-output-badge-empty = لا يوجد توجيه
settings-routing-output-empty-description = مُفعَّل، ولكن لم يتم توجيه أي عظام إليه.
settings-routing-output-badge-unavailable = غير متوفر
settings-routing-output-unavailable-description = المخرج غير متوفر على هذه المنصة.
settings-routing-group-spine = العمود الفقري والجذع
settings-routing-group-legs = الساقان
settings-routing-group-arms = الذراعان
settings-routing-group-fingers = الأصابع
settings-routing-row-left_fingers = أصابع اليد اليسرى
settings-routing-row-right_fingers = أصابع اليد اليمنى
settings-routing-group-toes = أصابع القدم
settings-routing-row-left_toes = أصابع القدم اليسرى
settings-routing-row-right_toes = أصابع القدم اليمنى
settings-routing-hands-warning = عند توصيل وحدة تحكم متوافقة، يوفّر { -app-name } بيانات مفاصل الأصابع المتتبّعة. إذا لم تكن هناك وحدة تحكم متصلة، تحلّ يد افتراضية محلّها.
settings-routing-hands-question = هل تريد توجيه بيانات هذه اليد إلى SteamVR؟
settings-routing-hands-warning-cancel = إلغاء
settings-routing-hands-warning-done = توجيه اليدين
settings-routing-skeletal_hands = لتتبّع الأصابع، وجّه بيانات اليد إلى SteamVR. تظل عناصر التحكم في وحدة التحكم المتوافقة فعّالة، وتوفّر الوحدة بيانات المفاصل غير المتتبّعة.
settings-routing-legs-foot_merge_note = لمخرجات المتتبعات الافتراضية، يُدمج متتبعا الكاحل (أسفل الساق) والقدم في متتبع قدم واحد لكل ساق، لذا قد يكون عدد المتتبعات المرسلة أقل مما ترتديه. يستمر VMC في إرسال عظام أسفل الساق والقدم بشكل منفصل.
settings-routing-virtual_hand_suppressed-note = يستمر تتبّع الأصابع أثناء التتبّع الاحتياطي لوحدة التحكم. عند فصلها، تحتاج اليد الافتراضية إلى وحدة IMU على المعصم ومستشعر إصبع في اليد نفسها.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = إعدادات برنامج تشغيل SlimeVR، المستخدم في كلٍّ من SteamVR وMonado.
settings-driver-output_group = المخرج
settings-driver-data_group = البيانات المُرسَلة
settings-driver-enable = تمكين
settings-driver-enable-description = أرسِل أجهزة التتبع واستقبلها من SteamVR أو Monado عبر برنامج تشغيل SlimeVR. إذا كان هذا الخيار متوقفًا، فلن يتمكنا من الاتصال بـ { -app-name } إطلاقًا.
settings-driver-status-title = الحالة
settings-driver-status-connection = اتصال برنامج التشغيل
settings-driver-status-badge-connected = متصل
settings-driver-status-badge-waiting = في الانتظار
settings-driver-status-badge-disabled = متوقف
settings-driver-status-badge-unavailable = غير متوفر
settings-driver-status-badge-not_sending = لا يتم الإرسال
settings-driver-status-connection-connected = برنامج التشغيل متصل ويستقبل أجهزة التتبع الخاصة بك.
settings-driver-status-connection-input_only = إخراج المتتبعات الافتراضية متوقف؛ يظل إدخال النظارة ووحدات التحكم نشطاً.
settings-driver-status-connection-no_trackers = برنامج التشغيل متصل، لكن لا يتم إرسال أي متتبعات افتراضية.
settings-driver-status-connection-waiting = في انتظار اتصال SteamVR أو Monado عبر برنامج تشغيل SlimeVR.
settings-driver-status-connection-disabled = متوقف عن التشغيل، لذا لا يمكن لأي شيء الاتصال.
settings-driver-status-connection-unavailable = هذا المخرج غير موجود على هذه المنصة.
settings-driver-status-trackers = المتتبعات الافتراضية
settings-driver-status-trackers-count =
    { $count ->
    [zero] { $count } متتبع افتراضي
    [one] متتبع افتراضي واحد
    [two] متتبعان افتراضيان
    [few] { $count } متتبعات افتراضية
    [many] { $count } متتبعاً افتراضياً
    *[other] { $count } متتبع افتراضي
    }
settings-driver-status-trackers-off = تم إيقاف إرسال المتتبعات إلى SteamVR. يظل إدخال النظارة ووحدات التحكم نشطاً.
settings-driver-status-trackers-empty-auto = لا تتوفر متتبعات افتراضية للإرسال التلقائي حالياً. تحقق من تعيين المتتبعات ومن «توجيه العظام».
settings-driver-status-trackers-empty-manual = لا يتم إرسال أي متتبعات افتراضية حالياً. تحقق من العظام المحددة في «توجيه العظام» ومن إعدادات تتبع اليدين.
settings-driver-foot_merge_note = يُدمج متتبعا الكاحل (أسفل الساق) والقدم في متتبع قدم واحد لكل ساق، لذا قد يعرض SteamVR / Monado عدداً أقل من المتتبعات مما ترتديه.
settings-driver-bones = العظام المُرسَلة
settings-driver-bones-description = يتم ضبط العظام التي يرسلها هذا المخرج من قسم توجيه العظام.
settings-driver-bones-link = فتح توجيه العظام
settings-driver-velocity = إرسال بيانات السرعة
settings-driver-velocity-description = إرسال بيانات السرعة الخطية والزاوية إلى برنامج التشغيل. يتيح ذلك لـ SteamVR/Monado التنبؤ بوضعية أجهزة التتبع والتوافق مع التطبيقات التي تتطلب هذه البيانات.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = التتبع الاحتياطي لوحدة التحكم
settings-driver-controller_fallback-description = توجيه وحدات تحكم SteamVR باستخدام متتبعات IMU المعايرة للذراع واليد عند فقدان التتبع البصري لوحدة التحكم أو انحرافه. يتطلب برنامج تشغيل OpenVR المدمج من { -app-name }.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = تفعيل التتبع الاحتياطي لوحدة التحكم
settings-driver-controller_fallback-enable-description = يتطلب متتبعات IMU معايرة للعضد والساعد واليد في كل يد مدعومة بالإضافة إلى نظارة 6DoF. نفّذ إعادة تعيين كاملة أثناء حمل وحدات التحكم المتتبعة لإقران الإزاحة الثابتة.
settings-driver-controller_fallback-deadzone = المنطقة الميتة للوضعية
settings-driver-controller_fallback-deadzone-description = حد المسافة بين موضع IMU وموضع وحدة التحكم قبل أن يتولى التتبع الاحتياطي التحكم.
settings-driver-controller_fallback-interpolation = تسليم سلس
settings-driver-controller_fallback-interpolation-description = دمج موضع وحدة التحكم ودورانها بسلاسة عند الدخول إلى التتبع الاحتياطي والخروج منه ضمن نطاق الاستيفاء.
settings-driver-controller_fallback-interpolation_range = نطاق الاستيفاء
settings-driver-controller_fallback-interpolation_range-description = أقصى مسافة يُطبق عبرها الدمج السلس للتسليم. القفزات الأكبر من هذا الحد تنتقل فوراً.
steamvr-fingers-reconnect-left = لتفعيل تتبّع الأصابع، أوقف تشغيل وحدة التحكم اليسرى ثم شغّلها مجددًا.
steamvr-fingers-reconnect-right = لتفعيل تتبّع الأصابع، أوقف تشغيل وحدة التحكم اليمنى ثم شغّلها مجددًا.
steamvr-fingers-reconnect-both = لتفعيل تتبّع الأصابع، أوقف تشغيل وحدتي التحكم ثم شغّلهما مجددًا.
settings-driver-controller_fallback-left_hand = وحدة التحكم اليسرى
settings-driver-controller_fallback-right_hand = وحدة التحكم اليمنى
settings-driver-controller_fallback-virtual_hand_suppressed = تم إيقاف متتبّع المعصم الافتراضي لتجنّب التكرار. يظل تتبّع الأصابع متاحًا.
settings-driver-controller_fallback-hook-peer_unsupported = برنامج التشغيل المتصل لا يدعم إضافات التتبع الاحتياطي لوحدة التحكم. بدّل إلى برنامج تشغيل OpenVR المدمج من { -app-name }.
settings-driver-controller_fallback-hook-runtime_unsupported = اعتراض وضعية وحدة التحكم غير مدعوم على معمارية هذه المنصة.
settings-driver-controller_fallback-hook-install_failed = تعذر تثبيت خطاف وضعية وحدة تحكم SteamVR في هذه الجلسة.
settings-driver-controller_fallback-state-unavailable = غير متاح
settings-driver-controller_fallback-state-checking = قيد التحقق
settings-driver-controller_fallback-state-needs_full_reset = يتطلب إعادة تعيين كاملة
settings-driver-controller_fallback-state-pairing = قيد الاقتران
settings-driver-controller_fallback-state-armed = مستعد
settings-driver-controller_fallback-state-overriding = الاحتياطي نشط
settings-driver-controller_fallback-state-recovering = قيد إعادة التسليم
settings-driver-controller_fallback-state-suspended = معلّق
settings-driver-controller_fallback-state_desc-unavailable = التتبع الاحتياطي غير نشط لهذه اليد.
settings-driver-controller_fallback-state_desc-checking = جارٍ التحقق من تطابق الإطار الإحداثي لوحدة التحكم مع SteamVR قبل الاستعداد.
settings-driver-controller_fallback-state_desc-needs_full_reset = نفّذ إعادة تعيين كاملة أثناء حمل وحدة التحكم المتتبعة لإقران الإزاحة.
settings-driver-controller_fallback-state_desc-pairing = ثبّت يدك لبرهة لقفل الإزاحة بين وحدة التحكم واليد.
settings-driver-controller_fallback-state_desc-armed = جارٍ مراقبة التتبع البصري لوحدة التحكم؛ مستعد لتولي التحكم عند الفقدان.
settings-driver-controller_fallback-state_desc-overriding = جارٍ توجيه وضعية وحدة التحكم من متتبعات IMU للذراع واليد.
settings-driver-controller_fallback-state_desc-recovering = جارٍ الدمج السلس للعودة إلى التتبع الأصلي لوحدة التحكم.
settings-driver-controller_fallback-state_desc-suspended = متوقف مؤقتاً بسبب إيقاف التتبع مؤقتاً أو تقادم بيانات IMU.
settings-driver-controller_fallback-availability-missing_hand_imu = عيّن متتبع IMU فعلياً لهذه اليد.
settings-driver-controller_fallback-availability-missing_arm_imu = عيّن متتبعات IMU فعلية للعضد والساعد في هذا الجانب.
settings-driver-controller_fallback-availability-needs_imu_calibration = أكمل إعادة تعيين كاملة لمعايرة وحدات IMU للذراع واليد أولاً.
settings-driver-controller_fallback-availability-source_unavailable = متتبع IMU واحد أو أكثر للذراع أو اليد غير متصل أو غير متاح.
settings-driver-controller_fallback-availability-no_positional_head = بانتظار موضع مباشر من نظارة 6DoF.
settings-driver-controller_fallback-availability-depends_on_controller = تعتمد سلسلة الذراع على وحدة تحكم SteamVR؛ عيّن متتبعات IMU فعلية لتجنب حلقة تغذية راجعة.
settings-driver-controller_fallback-availability-paused = التتبع متوقف مؤقتاً حالياً.
settings-driver-controller_fallback-availability-reset_in_progress = إعادة التعيين قيد التنفيذ.
settings-driver-controller_fallback-reason-tracking_lost = فُقد التتبع الأصلي لوحدة التحكم؛ جارٍ التوجيه عبر IMU.
settings-driver-controller_fallback-reason-stalled = توقف بث وضعية وحدة التحكم الأصلي؛ جارٍ التوجيه عبر IMU.
settings-driver-controller_fallback-reason-diverged = انحرفت وضعية وحدة التحكم إلى خارج المنطقة الميتة؛ جارٍ التوجيه عبر IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = حرّك وحدة التحكم قليلاً ضمن مجال الرؤية لتأكيد استعادة التتبع البصري.
settings-driver-controller_fallback-reason-native_model_disagreement = تتحرك وحدة التحكم الأصلية بسلاسة لكنها لا تتوافق مع وضعية IMU؛ أعد المعايرة عبر إعادة تعيين كاملة.
settings-driver-controller_fallback-reason-transform_mismatch = لم يتطابق الفحص الذاتي لإطار وحدة التحكم مع وضعيات SteamVR الخام؛ تم تعطيل التجاوز حفاظاً على السلامة.
settings-driver-controller_fallback-reason-no_controller = لم يتم اكتشاف وحدة تحكم SteamVR متصلة لهذه اليد.
settings-driver-controller_fallback-reason-space_unknown = بانتظار تحويل مساحة اللعب الوقوفية من SteamVR.
settings-driver-controller_fallback-reason-source_stale = أصبح بث وضعية IMU للذراع/اليد قديماً؛ أُعيد التحكم إلى التتبع الأصلي.
settings-driver-controller_fallback-reason-budget_exhausted = انتهت مهلة الحجب المؤقت. بانتظار عودة التتبع المباشر لوحدة التحكم.
settings-driver-controller_fallback-mode-two_imu_armed = تتم مراقبة الحجب المؤقت باستخدام وحدتَي IMU على العضد والساعد.
settings-driver-controller_fallback-mode-two_imu_overriding = تتولى وحدتا IMU على العضد والساعد التتبع أثناء الحجب المؤقت.

## Tracker mechanics
settings-general-mounting_method = طريقة معايرة التثبيت
settings-general-mounting_method-pose_only = تُستخدم فقط في معايرة التثبيت بالوضعية.
settings-general-mounting_method-description = طريقة معايرة التثبيت المستخدمة لمعايرة اتجاهات تثبيت أجهزة التتبع لديك.
settings-general-tracker_mechanics-filtering = تصفية
settings-general-tracker_mechanics-filtering-smoothing-strength = شدة التنعيم
settings-general-tracker_mechanics-filtering-smoothing-strength-description = ينعّم الحركة. اضبطه على 0 للتعطيل.
settings-general-tracker_mechanics-filtering-prediction-strength = شدة التنبؤ
settings-general-tracker_mechanics-filtering-prediction-strength-description = يعوّض زمن الاستجابة. اضبطه على 0 للتعطيل.
settings-general-fk_settings-reset_behaviour_group = سلوك إعادة التعيين
settings-general-tracker_mechanics-yaw-reset-smooth-time = إعادة ضبط الانعراج على نحو سلس (يتعطل التنعيم 0 ثوان)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = ينعّم دوران أجهزة التتبع عند إجراء إعادة تعيين الانعراج. القيمة 0 ثانية تعطل التنعيم.
settings-general-tracker_mechanics-save_mounting_reset = حفظ معايرة إعادة ضبط التركيب التلقائي
settings-general-tracker_mechanics-save_mounting_reset-description = يحفظ معايرة إعادة تعيين التثبيت التلقائي لأجهزة التتبع بين عمليات إعادة التشغيل. مفيد
    عند ارتداء بدلة حيث لا تتحرك المتتبعات بين الجلسات. <b>لا ينصح به للمستخدمين العاديين!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = إعادة تعيين الانعراج التلقائية أثناء الاستلقاء
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = محاذاة الانعراج الأفقي تلقائيًا باستخدام المحاور الطولية للرأس والعظام عند الاستلقاء على الظهر أو الجنب.
    أبقِ ساقيك مستقيمتين وذقنك محايدًا عند إعادة التعيين على الجنب.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = على iPad بشريحة من سلسلة M، فعّل SlimeNRF في الإعدادات ← عام ← برامج التشغيل.
hid-forward-title = المستقبلات البعيدة
hid-forward-description = استقبال أو تمرير مستقبلات SlimeNRF USB عبر الشبكة.
hid-forward-host = استقبال
hid-forward-relay = تمرير
hid-forward-host-help = استخدم مستقبلات متصلة بجهاز آخر. ابدأ الاستماع ثم أقرن الجهازين.
hid-forward-relay-help = مرّر مستقبلات USB إلى مضيف موثوق. يمكنه التحكم بها وتحديث برامجها الثابتة.
hid-forward-name = اسم الجهاز
hid-forward-port = منفذ UDP
hid-forward-port-error = أدخل منفذًا بين 1 و65535.
hid-forward-target = عنوان المضيف أو رابط الإقران
hid-forward-search = البحث عن مضيفين
hid-forward-searching = جارٍ البحث عن مضيفين على الشبكة…
hid-forward-verify = قارن الرمزين على الجهازين. لا تقرنهما إلا إذا تطابق الرمزان.
hid-forward-match = الرمزان متطابقان
hid-forward-reject = رفض
hid-forward-wait = بانتظار الجهاز الآخر…
hid-forward-link-help = استخدم هذا العنوان للإقران اليدوي أو أرسل رابطًا لمرة واحدة بشكل خاص. يلغي الرابط الجديد الرابط السابق.
hid-forward-copy = نسخ رابط الإقران
hid-forward-cancel-link = إلغاء الرابط
hid-forward-trusted = الأجهزة الموثوقة
hid-forward-forget = هل تريد نسيان «{ $name }»؟
hid-forward-remote = بعيد
hid-forward-network = فقدان الشبكة { $loss }
hid-forward-radio = فقدان الاتصال اللاسلكي { $loss }
hid-forward-jitter = تفاوت التأخير { $time }
hid-forward-redundancy = التكرار { $mode }
hid-forward-permission = الوصول إلى الشبكة المحلية
hid-forward-permission-help = اسمح بالوصول للعثور على الأجهزة والاتصال بمضيف على شبكتك.
hid-forward-allow = السماح بالوصول
hid-forward-awake = إبقاء الشاشة مضاءة أثناء التمرير
hid-forward-awake-help = يعمل وضع Wi-Fi منخفض التأخير فقط عندما يكون التطبيق في المقدمة والشاشة مضاءة.
hid-forward-active = أجهزة التتبع النشطة والمستقبلات المُمرَّرة · { $count }
hid-forward-invalid-target = أدخل عنوان مضيف ومنفذًا صالحين أو رابط إقران.
hid-forward-denied = رُفض الإقران أو انتهت مهلته. ابدأ من جديد على كلا الجهازين.
hid-forward-pin-changed = تغيّرت هوية المضيف. تحقّق من الجهاز قبل حذف الهوية المحفوظة.
hid-forward-interfaces = الواجهات المتاحة
hid-forward-redundancy-mode = تكرار بيانات الحركة
hid-forward-redundancy-mode-help = يُفعّل الوضع التلقائي نسخ الحزم فقط عند اكتشاف فقدان في الشبكة. افرض مستوى ثابتاً لشبكات Wi-Fi المزدحمة أو للاختبار.
hid-forward-redundancy-auto = تلقائي
hid-forward-redundancy-off = إيقاف
hid-forward-redundancy-copy1 = فرض Copy-1
hid-forward-redundancy-copy2 = فرض Copy-2
hid-forward-battery = استخدام البطارية في الخلفية
hid-forward-battery-restricted = محسّن
hid-forward-battery-unrestricted = غير مقيّد
hid-forward-battery-restricted-help = قد يؤدي تحسين البطارية إلى إيقاف التمرير مؤقتاً أو قطعه عند إطفاء الشاشة. اسمح بالتشغيل في الخلفية بلا قيود لاستمرار التمرير أثناء إطفاء الشاشة.
hid-forward-battery-unrestricted-help = التشغيل في الخلفية بلا قيود مفعّل. قد تستمر بعض الأجهزة في تقييد زمن استجابة Wi-Fi أو طاقة USB أثناء إطفاء الشاشة.
hid-forward-battery-allow = السماح بلا قيود
hid-forward-service-inactive = خدمة التتبع الأمامية في Android لا تعمل. أعد فتح التطبيق أو اسمح بالإشعارات والتشغيل في الخلفية من إعدادات النظام.
settings-general-tracker_mechanics-magnetometer_group = مقياس المغناطيسية · أجهزة تتبع Wi-Fi
settings-general-tracker_mechanics-connection_group = الاتصال
settings-general-tracker_mechanics-use_mag_on_all_trackers = استخدم المقياس المغناطيسي على جميع أجهزة تتبع IMU التي تدعمه
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = يستخدم مقياس المغناطيسية على جميع أجهزة التتبع التي تحتوي على برنامج ثابت متوافق معه، مما يقلل الانجراف في البيئات المغناطيسية المستقرة.
    يمكن تعطيله لكل جهاز تتبع من إعداداته. <b>يرجى عدم إيقاف تشغيل أي جهاز تتبع أثناء تبديل هذا الخيار!</b>
settings-general-tracker_mechanics-trackers_over_usb = أجهزة التتبع عبر USB
settings-general-tracker_mechanics-trackers_over_usb-description = يمكّن استقبال بيانات أجهزة تتبع HID عبر USB. تأكد من تفعيل <b>الاتصال عبر HID</b> في أجهزة التتبع المتصلة!
settings-general-tracker_mechanics-timeout_delay = مهلة انقطاع الاتصال
settings-general-tracker_mechanics-timeout_delay-description = المدة اللازمة قبل وسم جهاز التتبع بحالة «{ tracker-status-disconnected }» عند فقدان الاتصال.
settings-continuous_calibration-description = يصحح كل جهاز تتبع سداسي المحاور انجراف زاوية الانعراج الخاص به أثناء السكون. أثناء الحركة، تعتمد المعايرة على حركة المفاصل والحركة الانتقالية للجذع. يتوقف تصحيح الساقين مؤقتًا عند الانعطاف السريع أو الصدمات. تحتفظ أجهزة التتبع التي تستخدم مقياس المغناطيسية أو مرجعًا بصريًا باتجاهها الخاص.
settings-continuous_calibration-enabled-label = تفعيل المعايرة المستمرة
settings-continuous_calibration-enabled-label-description = تشغيل التصحيح التلقائي لانجراف الانعراج أو إيقافه لجميع أجهزة تتبع IMU المستقلة سداسية المحاور. يؤدي إيقافه إلى مسح تصحيحات الاتجاه المتعلَّمة.
settings-continuous_calibration-status_group = الحالة
settings-continuous_calibration-status-correction = التصحيح
settings-continuous_calibration-status-position = الوضعية المكتشفة حاليًا
settings-continuous_calibration-position-unknown = غير معروفة
settings-continuous_calibration-position-standing = الوقوف
settings-continuous_calibration-position-sitting = الجلوس
settings-continuous_calibration-position-flat = على الأرض
settings-continuous_calibration-position-kneeling = الركوع
settings-continuous_calibration-trackers-missing = لا يوجد جهاز تتبع لـ: { $parts }.
settings-continuous_calibration-status-badge-disabled = متوقف
settings-continuous_calibration-status-badge-correcting = نشطة
settings-continuous_calibration-status-badge-not_correcting = لا يتم التصحيح
settings-continuous_calibration-status-text-disabled = فعّل المعايرة المستمرة لتصحيح انجراف الانعراج تلقائيًا في وحدات IMU سداسية المحاور.
settings-continuous_calibration-status-text-correcting = تحتفظ المعايرة بآخر تصحيح عندما تجعل الحركة قياس الانجراف صعبًا.
settings-continuous_calibration-trackers_group = أجهزة التتبع النشطة
settings-continuous_calibration-tracker-tracking = جارٍ التتبع
settings-continuous_calibration-tracker-bypass-mag = مقياس المغناطيسية
settings-continuous_calibration-tracker-bypass-ref = مرجع بصري
settings-continuous_calibration-tracker-none = لا توجد أجهزة تتبع معيّنة متصلة بعد.
settings-continuous_calibration-tracker-sigma = عدم اليقين ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = انحراف التثبيت ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = لا يتم تصحيح أجهزة التتبع المتحركة في هذه الوضعية.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = جاهز
settings-continuous_calibration-status-badge-pose-not_recorded = غير مسجَّلة
settings-continuous_calibration-status-badge-pose-disabled = معطَّلة
settings-continuous_calibration-status-badge-pose-unknown = غير معروفة
settings-continuous_calibration-status-pose-ready = يمكن تصحيح أجهزة التتبع المتحركة باستخدام هذه الوضعية.
settings-continuous_calibration-status-pose-not_recorded = سجّل هذه الوضعية ليتم تصحيح أجهزة التتبع المتحركة فيها.
settings-continuous_calibration-status-pose-disabled = هذه الوضعية متوقفة، لذا لا يتم تصحيح أجهزة التتبع المتحركة فيها.
settings-continuous_calibration-status-pose-unknown = لا تطابق وضعيتك الحالية أي وضعية مسجَّلة، لذا لا يتم تصحيح أجهزة التتبع المتحركة.
settings-continuous_calibration-status-largest_correction = أكبر تصحيح
settings-continuous_calibration-status-largest_correction-part = { $part }، منذ آخر إعادة تعيين.
settings-continuous_calibration-status-largest_correction-none = لم يتم تصحيح أي جهاز تتبع منذ آخر إعادة تعيين.
settings-continuous_calibration-status-largest_correction-off = لا يتم تصحيح أي شيء أثناء إيقاف المعايرة المستمرة.
settings-continuous_calibration-poses_group = وضعيات الاسترخاء
settings-continuous_calibration-poses_group-description = تحتاج المحاذاة المستمرة إلى معرفة كيف تستقر ساقاك في كل وضعية تلعب بها. سجّل الوضعيات التي تستخدمها. يُستخدم الجذع والساقان فقط؛ ويمكن أن تكون ذراعاك ويداك في أي موضع.
settings-continuous_calibration-pose-standing = الوقوف
settings-continuous_calibration-pose-standing-description = قف باسترخاء مع بقاء ساقيك في وقفتهما الطبيعية.
settings-continuous_calibration-pose-sitting = الجلوس على كرسي
settings-continuous_calibration-pose-sitting-description = اجلس باسترخاء على كرسي مع ملامسة قدميك للأرض.
settings-continuous_calibration-pose-flat = الجلوس على الأرض أو الاستلقاء على الظهر
settings-continuous_calibration-pose-flat-description = اجلس باسترخاء على الأرض مع مدّ ساقيك أمامك.
settings-continuous_calibration-badge-recorded = مسجَّلة
settings-continuous_calibration-badge-not_recorded = غير مسجَّلة
settings-continuous_calibration-badge-default = افتراضية
settings-continuous_calibration-record = تسجيل
settings-continuous_calibration-record_again = إعادة التسجيل
settings-continuous_calibration-toggle-record_first = سجّل هذه الوضعية أولًا
settings-continuous_calibration-debug-label = تصحيح الأخطاء
settings-continuous_calibration-debug-description = يرجى إرفاق إعداداتك عند الإبلاغ عن مشكلات متعلقة بالمعايرة المستمرة.
settings-continuous_calibration-debug-copy-label = نسخ الإعدادات إلى الحافظة
settings-continuous_calibration-debug-copy-short = نسخ

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = إلغاء
settings-continuous_calibration-recorder-step-trackers = أجهزة التتبع
settings-continuous_calibration-recorder-step-full_reset = إعادة تعيين كاملة
settings-continuous_calibration-recorder-step-mounting = معايرة التثبيت
settings-continuous_calibration-recorder-step-feet_mounting = معايرة القدمين
settings-continuous_calibration-recorder-step-record = تسجيل الوضعية
settings-continuous_calibration-recorder-trackers-intro = تحتاج المحاذاة المستمرة إلى جهاز تتبع للصدر أو الخصر أو الورك، بالإضافة إلى جهازي الفخذين وجهازي الكاحلين.
settings-continuous_calibration-recorder-trackers-assign = تعيين أجهزة التتبع
settings-continuous_calibration-recorder-full_reset-intro = تُقاس الوضعيات انطلاقًا من أجهزة تتبع معايرة، لذا تحتاج أجهزة التتبع لديك إلى إعادة تعيين كاملة أولًا.
settings-continuous_calibration-recorder-mounting-intro = تُقاس اتجاهات ساقيك انطلاقًا من كيفية تثبيت أجهزة التتبع، لذا يجب معايرتها أولًا.
settings-continuous_calibration-recorder-feet_mounting-intro = تُقاس زوايا قدميك انطلاقًا من كيفية تثبيت أجهزة تتبع القدمين، ولكلتا القدمين معايرة خاصة بهما.
settings-continuous_calibration-recorder-arms = يمكن أن تكون الذراعان واليدان في أي موضع.
settings-continuous_calibration-recorder-record-step-0 = 1. اضغط على «بدء»، ثم اتخذ الوضعية.
settings-continuous_calibration-recorder-record-step-1 = 2. ابقَ ثابتًا. سيتم حفظ الوضعية بمجرد ثبات جميع أجهزة التتبع.
settings-continuous_calibration-recorder-start = بدء
settings-continuous_calibration-recorder-start_over = البدء من جديد
settings-continuous_calibration-recorder-try_again = المحاولة مجددًا
settings-continuous_calibration-recorder-redo_preparation = إعادة التحضير
settings-continuous_calibration-recorder-live-hold = حافظ على الوضعية وأبقِ أجهزة التتبع ثابتة.
settings-continuous_calibration-recorder-live-wrong_pose = وضعية خاطئة.
settings-continuous_calibration-recorder-live-detected = المكتشفة: { $position }.
settings-continuous_calibration-recorder-live-not_still = لم تبقَ بعض أجهزة التتبع ثابتة.
settings-continuous_calibration-recorder-live-missing = بعض أجهزة التتبع مفقودة.
settings-continuous_calibration-recorder-live-not_calibrated = تحتاج أجهزة التتبع لديك إلى إعادة تعيين أولًا.
settings-continuous_calibration-recorder-part-upper_body = الجزء العلوي من الجسم
settings-continuous_calibration-recorder-state-still = ثابت
settings-continuous_calibration-recorder-state-moving = متحرك

## Keybinds Page
settings-keybinds-description = تغيير تعيينات المفاتيح لمختلف الاختصارات
keybind_config-keybind_name = اختصار المفتاح
keybind_config-keybind_value = تركيبة المفاتيح
keybind_config-keybind_delay = التأخير (بالثواني)
settings-keybinds_full-reset = إعادة تعيين كاملة
settings-keybinds_yaw-reset = إعادة تعيين الانعراج
settings-keybinds_mounting-reset = إعادة تعيين التثبيت
settings-keybinds_feet-mounting-reset = إعادة تعيين تثبيت القدمين
settings-keybinds_pause-tracking = إيقاف التتبع مؤقتًا
settings-keybinds_reset-all-button = إعادة تعيين الكل
settings-keybinds-system-managed-description = يدير سطح المكتب لديك الاختصارات العامة بنفسه، لذا يجب تغييرها من إعدادات النظام.
settings-keybinds-open-system-settings-button = فتح إعدادات النظام
settings-keybinds-system-managed-hint = يُضبط في إعدادات النظام
settings-keybinds-unsupported-description = اختصارات المفاتيح العامة غير مدعومة على هذه المنصة.
settings-sidebar-keybinds = اختصارات المفاتيح
settings-keybinds-recorder-modal-title = تعيين اختصار مفتاح لـ
settings-keybinds-recorder-modal-unbind-button = إلغاء التعيين
settings-keybinds-recorder-modal-done-button = تم
settings-keybinds-recorder-modal-cancel-button = إلغاء
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = مستخدم بالفعل من قِبل { $name }
settings-keybinds-click-to-record = انقر لتسجيل الاختصار
settings-keybinds-change-shortcut = انقر لتغيير الاختصار
settings-keybinds-reset-single = إعادة تعيين الاختصار إلى الافتراضي
settings-reset-single = إعادة تعيين هذا الإعداد إلى قيمته الافتراضية
settings-keybinds-recorder-hint-recording = اضغط باستمرار على المفاتيح التي تريدها، ثم حررها
settings-keybinds-error-unsupported-key = لا يمكن استخدام هذا المفتاح في اختصار
settings-keybinds-error-add-modifier = اضغط باستمرار على Ctrl أو Alt أو Super مع هذا المفتاح

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = فلور كليب

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = تصحيح التزحلق
settings-general-fk_settings-leg_tweak-toe_snap = انجذاب إلى أصابع القدم
settings-general-fk_settings-leg_tweak-foot_plant = تثبيت اصبع القدم
settings-general-fk_settings-leg_tweak-skating_correction-amount = قوة تصحيح التزحلق
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = تؤدي القيمة الأعلى إلى تصحيح أقوى على حساب الدقة أثناء بعض الحركات.
settings-general-fk_settings-leg_tweak-skating_correction-description = يصحح انزلاق القدمين، لكنه قد يقلل الدقة أثناء بعض الحركات.
settings-general-fk_settings-leg_tweak-floor_clip-description = يمنع اختراق القدمين للأرضية برفعهما للأعلى عند حدوث ذلك.
settings-general-fk_settings-leg_tweak-toe_snap-description = عند عدم استخدام متتبعات القدمين، يخمّن دوران قدميك عند الوقوف على أطراف أصابعك.
settings-general-fk_settings-leg_tweak-foot_plant-description = عند عدم استخدام متتبعات القدمين، يبقي قدميك موازيتين للأرض عند ملامستها.
settings-general-fk_settings-leg_fk = تعقب الساق
settings-general-fk_settings-knee_separation = زاوية تباعد الركبتين
settings-general-fk_settings-knee_separation-description = تُباعد القيم الموجبة بين الركبتين وتُقرّبهما القيم السالبة. تُطبّق الزاوية على كل فخذ.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = فرض معايرة تثبيت القدمين
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = فرض معايرة تثبيت القدمين أثناء معايرة تثبيت الجسم.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = زاوية دوران القدم للخارج في معايرة الوضعية
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = زاوية دوران القدمين للخارج المفترضة أثناء معايرة التركيب بالوضعية. القيمة الافتراضية 0 درجة.
settings-general-fk_settings-constraints_group = القيود
settings-general-fk_settings-enforce_joint_constraints = حدود الهيكل العظمي
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = منع المفاصل من الدوران إلى ما بعد الحد الأقصى
settings-general-fk_settings-position_group = تتبع الموضع
settings-general-fk_settings-ik = بيانات الموضع
settings-general-fk_settings-ik-use_position-description = يستخدم بيانات الموضع من المتتبعات التي توفرها لحساب الحركة العكسية (IK). عند تفعيل هذا الخيار، تأكد من إجراء إعادة ضبط كاملة وإعادة المعايرة داخل اللعبة.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = إعادة ضبط وضعية نظارة الواقع الافتراضي
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = إعادة ضبط الدوران الرأسي لنظارة الواقع الافتراضي عند إجراء إعادة ضبط كاملة. مفيد عند ارتدائها على الجبهة للبث الافتراضي (VTubing) أو التقاط الحركة. لا تفعّل هذا الخيار للعب بالواقع الافتراضي.
settings-general-fk_settings-arms_mounting_reset_mode = وضع إعادة ضبط تثبيت الذراعين
settings-general-fk_settings-arms_mounting_reset_mode-description = تغيير وضعية الذراعين المتوقعة عند إعادة ضبط التثبيت.
settings-general-fk_settings-arms_mounting_reset_mode-back = للخلف
settings-general-fk_settings-arms_mounting_reset_mode-back-description = يتوقع اتجاه العضدين للخلف والساعدين للأمام. موصى به للواقع الافتراضي.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = وضعية T
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = يتوقع رفع ذراعيك إلى الجانبين.
settings-general-fk_settings-arms_mounting_reset_mode-forward = للأمام
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = يتوقع رفع ذراعيك للأمام. موصى به للبث الافتراضي (VTubing).
settings-general-fk_settings-skeleton_settings-ratios = نسب الهيكل العظمي
settings-general-fk_settings-skeleton_settings-ratios-description = اضبط سلوك الهيكل العظمي. قد تحتاج إلى تعديل نسب جسمك بعد تغيير هذه الإعدادات.
settings-general-fk_settings-skeleton_settings-spine_curvature = انحناء العمود الفقري
settings-general-fk_settings-skeleton_settings-spine_curvature-description = مقدار انحناء العمود الفقري عند الانحناء بدلًا من بقائه مستقيمًا. استخدم قيمة أقل لحركات أكثر تصلبًا، أو قيمة أعلى لحركات أكثر مرونة.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = تقدير متتبعات العمود الفقري المفقودة من الأعلى إلى الأسفل
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = بالنسبة لمتتبعات العمود الفقري المفقودة، مدى الاعتماد على المتتبعات السفلية بدلًا من العلوية. استخدم قيمة أقل لعزل أفضل للورك، أو قيمة أعلى لزيادة الثبات أثناء الاستلقاء.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = استيفاء التفاف الفخذين من الساقين
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = مقدار تبعية التفاف الفخذين لالتفاف الساقين. استخدم قيمة أقل لالتقاط الحركة، أو قيمة أعلى للواقع الافتراضي.
settings-general-fk_settings-knee_alignment = تعويض محاذاة أسفل الساق
settings-general-fk_settings-knee_alignment-description = يعوّض ميلان الساق للداخل أو للخارج بشكل مستقل عند الوقوف وعند ثني الركبتين بزاوية 90°. القيم الموجبة تميل الكاحلين للخارج والسالبة للداخل.
settings-general-fk_settings-knee_alignment-standing_left = أسفل الساق اليسرى (وقوف)
settings-general-fk_settings-knee_alignment-standing_left-description = إزاحة ميلان قصبة الساق اليسرى للخارج (+) أو للداخل (-) عند الوقوف مستقيمًا.
settings-general-fk_settings-knee_alignment-standing_right = أسفل الساق اليمنى (وقوف)
settings-general-fk_settings-knee_alignment-standing_right-description = إزاحة ميلان قصبة الساق اليمنى للخارج (+) أو للداخل (-) عند الوقوف مستقيمًا.
settings-general-fk_settings-knee_alignment-bent_left = أسفل الساق اليسرى (ثني 90°)
settings-general-fk_settings-knee_alignment-bent_left-description = ميلان قصبة الساق اليسرى للخارج (+) أو للداخل (-) عند ثني الركبة 90° (كما في الجلوس).
settings-general-fk_settings-knee_alignment-bent_right = أسفل الساق اليمنى (ثني 90°)
settings-general-fk_settings-knee_alignment-bent_right-description = ميلان قصبة الساق اليمنى للخارج (+) أو للداخل (-) عند ثني الركبة 90° (كما في الجلوس).
settings-general-fk_settings-self_localization-title = وضع Mocap
settings-general-fk_settings-self_localization-description = يُقدّر إزاحة الجسم عند غياب بيانات موضع الرأس. الأولوية لموضع الرأس المقاس. هذا الخيار غير مطلوب لتسجيل BVH أو بث VMC.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = إجراءات المتتبع
settings-general-gesture_control-description = يسمح بتشغيل عملية إعادة التعيين من خلال النقر على جهاز التعقب. يتم استخدام جهاز التعقب الأعلى على جذعك لإعادة ضبط سريع ، ويتم استخدام جهاز التعقب الأعلى على ساقك اليسرى لإعادة ضبط ، ويتم استخدام جهاز التعقب الأعلى على ساقك اليمنى إعادة ضبط التركيب . تجدر الإشارة إلى أن النقرات يجب أن تتم خلال 0.6 ثانية لكي يتم تسجيلها.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [zero] { $amount } نقرات
    [one] نقرة واحدة
    [two] نقرتان
    [few] { $amount } نقرات
    [many] { $amount } نقرات
    *[other] { $amount } نقرات
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [zero] لا أجهزة تعقب
    [one] جهاز تعقب واحد
    [two] جهازي تعقب
    [few] { "" }
    [many] { "" }
    *[other] { $amount } أجهزة تعقب
    }
settings-general-gesture_control-BUTTON = زر
settings-general-gesture_control-TAP = نقر
settings-general-gesture_control-BOTH = كلاهما
settings-general-gesture_control-column-action = الإجراء
settings-general-gesture_control-column-tracker = المتتبع
settings-general-gesture_control-column-method = الطريقة
settings-general-gesture_control-column-taps = النقرات
settings-general-gesture_control-column-delay = التأخير
settings-general-gesture_control-yawReset-name = إعادة ضبط الانعراج
settings-general-gesture_control-fullReset-name = إعادة ضبط كاملة
settings-general-gesture_control-mountingReset-name = معايرة التثبيت

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = عدد المتتبعات التي تتجاوز حد النقر
settings-general-gesture_control-numberTrackersOverThreshold-description = زد هذه القيمة إذا لم يعمل اكتشاف النقر. لا ترفعها أكثر مما يلزم لتشغيله لتجنب الاستجابات الخاطئة.

## Appearance settings
settings-interface-appearance = مظهر
settings-interface-appearance-text_group = النص
settings-interface-appearance-language_group = اللغة
settings-utils-advanced-developer_group = المطوّر
settings-general-interface-dev_mode = وضع المطوّر
settings-general-interface-dev_mode-description = يمكن أن يكون هذا الوضع مفيدًا إذا كنت بحاجة إلى بيانات متعمقة أو للتفاعل مع أجهزة التعقب المتصلة على مستوى أكثر تقدمًا.
settings-general-interface-theme = موضوع اللون
settings-general-interface-theme-description = الألوان المستخدمة في الواجهة بأكملها.
settings-general-interface-lang = اختر اللغة
settings-general-interface-lang-description = قم بتغيير اللغة الافتراضية التي تريد استخدامها.
settings-general-interface-lang-placeholder = اختر اللغة التي تريد استخدامها

# Keep the font name untranslated
settings-interface-appearance-font = خط واجهة المستخدم الرسومية
settings-interface-appearance-font-description = هذا يغير الخط المستخدم من قبل الواجهة.
settings-interface-appearance-font-placeholder = الخط الافتراضي
settings-interface-appearance-font-os_font = خط نظام التشغيل
settings-interface-appearance-font-dangofbt_font = الخط الافتراضي
settings-interface-appearance-font_size = قياس الخط الأساسي
settings-interface-appearance-font_size-description = يؤثر هذا على حجم خط الواجهة بأكملها باستثناء لوحة الإعدادات هذه.

## Notification settings
settings-general-interface-feedback_sound = صوت ردود الفعل
settings-general-interface-feedback_sound-description = سيصدر هذا الخيار صوتًا عند تشغيل إعادة الضبط
settings-general-interface-feedback_sound-volume = حجم صوت ردود الفعل
settings-general-interface-feedback_sound-volume-description = مستوى صوت تنبيه إعادة الضبط.
settings-general-interface-connected_trackers_warning = تحذير عن أجهزة التعقب المتصلة
settings-general-interface-connected_trackers_warning-description = سيعرض هذا الخيار نافذة كل مرة تحاول فيها الخروج من { -app-name } أثناء وجود جهاز أو أكثر من أجهزة التعقب المتصلة. سيذكرك بإيقاف تشغيل أجهزة التعقب عند الانتهاء للحفاظ على عمر البطارية.

## Behavior settings
settings-interface-behavior = السلوك
settings-interface-notifications = الإشعارات
settings-interface-behavior-desktop_group = سطح المكتب
settings-interface-behavior-input_group = الإدخال
settings-interface-behavior-privacy_group = الخصوصية
settings-general-interface-use_tray = تصغير إلى علبة النظام
settings-general-interface-use_tray-description = يتيح لك إغلاق النافذة دون إغلاق خادم { -app-name } حتى تتمكن من الاستمرار في استخدامه دون إزعاجك من واجهة المستخدم الرسومية.
settings-general-interface-discord_presence = مشاركة النشاط على Discord
settings-general-interface-discord_presence-description = يخبر عميل Discord الخاص بك أنك تستخدم { -app-name } جنبا إلى جنب مع عدد أجهزة تعقب IMU التي تستخدمها.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] استخدام { -app-name }
    [zero] استخدام { -app-name }
    [one] استخدام متتبع واحد
    [two] استخدام متتبعين
    [few] استخدام { $amount } متتبعات
    [many] استخدام { $amount } متتبعًا
    *[other] استخدام { $amount } متتبع
    }
settings-interface-behavior-error_tracking = جمع الأخطاء عبر Sentry.io
settings-interface-behavior-error_tracking-label = إرسال الأخطاء إلى المطورين
settings-interface-behavior-error_tracking-summary = مشاركة تقارير الأخطاء وبيانات التشخيص للمساعدة في اكتشاف المشكلات وإصلاحها.
settings-interface-behavior-error_tracking-unconfigured = لم تُضبط وجهة لتقارير الأخطاء. لا تُرسل التقارير إلى خوادم SlimeVR أو أي خادم خارجي.
settings-interface-behavior-error_tracking-no_personal_data = <b>نحن لا نجمع المعلومات الشخصية</b> مثل عنوان IP الخاص بك أو بيانات اعتماد الشبكة اللاسلكية. يحترم { -app-name } خصوصيتك!
settings-interface-behavior-error_tracking-collects = لتقديم أفضل تجربة استخدام، نجمع ما يلي:
settings-interface-behavior-error_tracking-collects-errors = تقارير الأخطاء ومؤشرات الأداء
settings-interface-behavior-error_tracking-collects-system = معلومات نظام التشغيل وعتاد المتتبعات
settings-interface-behavior-error_tracking-collects-recordings = تسجيلات لواجهة { -app-name } (يتم إخفاء حقول النصوص)
settings-interface-behavior-error_tracking-collects-usage = الميزات التي تستخدمها
settings-interface-behavior-error_tracking-collects-proportions = نسب جسمك، لمساعدتنا في تحسين ميزة النسب التلقائية
settings-interface-behavior-error_tracking-footer = ترتبط هذه البيانات بمعرّف عشوائي وليس بهويتك الشخصية، وتساعدنا في اكتشاف الأخطاء والمشكلات في { -app-name }. يتم جمعها عبر Sentry.io.
settings-interface-behavior-error_tracking-details = البيانات التي نجمعها
settings-interface-behavior-bvh_directory = مجلد حفظ تسجيلات BVH
settings-interface-behavior-bvh_directory-description = اترك الحقل فارغًا لاختيار ملف في كل مرة. تسري التغييرات بدءًا من التسجيل التالي.
settings-interface-behavior-bvh_directory-label = مجلد تسجيلات BVH
settings-interface-behavior-bvh_directory-browse = اختيار مجلد…
settings-interface-behavior-bvh_directory-clear = مسح
settings-interface-behavior-bvh_directory-placeholder = السؤال عن مكان الحفظ في كل مرة
settings-interface-behavior-skeleton_mesh = نمط معاينة الهيكل العظمي
settings-interface-behavior-skeleton_mesh-description = رسم معاينة الجسم بأشكال ثلاثية الأبعاد مصمتة بدلًا من الخطوط البسيطة. أوقف تشغيل هذا الخيار على الأجهزة الضعيفة.
settings-interface-behavior-skeleton_mesh-label = استخدام أشكال ثلاثية الأبعاد
settings-interface-behavior-skeleton_mesh-lines = خطوط
settings-interface-behavior-skeleton_mesh-mesh = أشكال ثلاثية الأبعاد
settings-interface-behavior-controller_nav = التنقل عبر وحدة التحكم بالألعاب
settings-interface-behavior-controller_nav-description = حرّك التركيز عبر الواجهة باستخدام وحدة تحكم بالألعاب: تنقّل لوحة الاتجاهات أو عصا التحكم اليسرى بين العناصر، ويفعّل الزر A، ويعود الزر B للخلف وذلك أثناء اتصال وحدة التحكم فقط. كما يحرّك الضغط على Ctrl أو Alt مع مفاتيح الأسهم التركيز بالطريقة نفسها دائمًا.

## Serial settings
settings-serial = وحدة التحكم التسلسلية

# This cares about multilines
settings-serial-description = هذا هو موجز معلومات مباشر للاتصال التسلسلي.
    قد يكون مفيدًا إذا كنت بحاجة إلى معرفة إن كان البرنامج الثابت به خلل.
settings-serial-connection_lost = فُقد الاتصال بالمنفذ التسلسلي. جارٍ إعادة الاتصال...
settings-serial-busy = المنفذ قيد الاستخدام حاليًا لتحديث البرنامج الثابت، وستستأنف وحدة التحكم عملها بعد الانتهاء
settings-serial-opening = جارٍ فتح المنفذ التسلسلي...
settings-serial-open_failed = تعذر فتح المنفذ التسلسلي. تحقق من عدم استخدامه من قِبل برنامج آخر ومن امتلاكك إذن الوصول إليه.
settings-serial-no_port = لم يتم تحديد جهاز تسلسلي
settings-serial-reboot = إعادة التشغيل
settings-serial-factory_reset = إعادة التعيين إلى إعدادات المصنع

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>تحذير:</b> سيؤدي هذا إلى إعادة تعيين المتعقب إلى إعدادات المصنع.
    مما يعني أن إعدادات واي فاي والمعايرة <b>ستفقد جميعا!</b>
settings-serial-factory_reset-warning-ok = أنا أعرف ماذا أفعل
settings-serial-factory_reset-warning-cancel = إلغاء
settings-serial-serial_select = اختر منفذ تسلسلي
settings-serial-get_wifi_scan = احصل على فحص WiFi
settings-serial-enter_pairing = بدء الإقران
settings-serial-exit_pairing = إنهاء الإقران
settings-serial-calibrate = معايرة
settings-serial-six_side_calibrate = معايرة سداسية الأوجه
settings-serial-dfu = الدخول إلى وضع DFU
settings-serial-meow = مياو!
settings-serial-save_logs = حفظ في ملف
settings-serial-send_command = إرسال
settings-serial-send_command-placeholder = أمر...
settings-serial-history = Command history
settings-serial-disconnect = قطع الاتصال
settings-serial-connect = اتصال
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>تحذير:</b> قد يؤدي تشغيل الأوامر التسلسلية إلى فقدان البيانات أو تعطيل المتتبعات بشكل دائم.
settings-serial-send_command-warning-ok = أنا أعرف ماذا أفعل
settings-serial-send_command-warning-cancel = إلغاء
settings-serial-search = البحث في المخرجات
settings-serial-commands = الأوامر
settings-serial-module = الوحدة
settings-serial-module-all = جميع الوحدات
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
settings-logs = السجلات
settings-logs-description = تابع السجلات مباشرة. عند طلب المساعدة، قم بتصديرها وأرفق ملف .zip برسالتك.
settings-logs-tab-live = مباشر
settings-logs-tab-files = الملفات ({ $count })
settings-logs-copy = نسخ الأسطر المعروضة
settings-logs-export_all = تصدير جميع السجلات (.zip)
settings-logs-export-title = تصدير السجلات
settings-logs-export-all = جميع ملفات السجلات (.zip)
settings-logs-export-all-description = كل ملفات السجلات، لتقارير الأخطاء
settings-logs-export-source = ملفات { $source } فقط (.zip)
settings-logs-export-selected =
    { $count ->
    [zero] تصدير 0 ملف محدد (.zip)
    [one] تصدير ملف واحد محدد (.zip)
    [two] تصدير ملفين محددين (.zip)
    [few] تصدير { $count } ملفات محددة (.zip)
    [many] تصدير { $count } ملفًا محددًا (.zip)
    *[other] تصدير { $count } ملف محدد (.zip)
    }
settings-logs-sources = المصادر
settings-logs-module = الوحدة
settings-logs-module-all = جميع الوحدات
settings-logs-source-all = الكل
settings-logs-source-dangofbt_server = الخادم
settings-logs-source-gui = الواجهة
settings-logs-source-openvr_driver = برنامج تشغيل OpenVR
settings-logs-source-bindings_provider = اختصارات SteamVR
settings-logs-level = المستوى
settings-logs-level-debug = تصحيح
settings-logs-level-info = معلومات
settings-logs-level-warn = تحذير
settings-logs-level-error = خطأ
settings-logs-logger = المسجّل
settings-logs-logger-all = الكل
settings-logs-search = البحث في الرسائل
settings-logs-filters = عوامل التصفية
settings-logs-details-show = إظهار التفاصيل
settings-logs-details-hide = إخفاء التفاصيل
settings-logs-new_lines =
    { $count ->
    [zero] 0 أسطر جديدة
    [one] سطر واحد جديد
    [two] سطران جديدان
    [few] { $count } أسطر جديدة
    [many] { $count } سطرًا جديدًا
    *[other] { $count } سطر جديد
    }
settings-logs-status-live = مباشر
settings-logs-status-paused = متوقف مؤقتًا
settings-logs-status-file = ملف
settings-logs-lines =
    { $total ->
    [zero] 0 سطر
    [one] سطر واحد
    [two] سطران
    [few] { $total } أسطر
    [many] { $total } سطرًا
    *[other] { $total } سطر
    }
settings-logs-lines-filtered = { $shown } من أصل { $total } سطر
settings-logs-pause = إيقاف مؤقت
settings-logs-resume = استئناف
settings-logs-clear = مسح العرض
settings-logs-open_folder = فتح مجلد السجلات
settings-logs-back = العودة إلى الملفات
settings-logs-viewing = عرض { $name }
settings-logs-files-empty = لا توجد ملفات سجلات بعد.
settings-logs-files-current = حالي
settings-logs-files-part = الجزء { $part }
settings-logs-files-count =
    { $count ->
    [zero] 0 ملف
    [one] ملف واحد
    [two] ملفان
    [few] { $count } ملفات
    [many] { $count } ملفًا
    *[other] { $count } ملف
    }
settings-logs-files-view = عرض
settings-logs-files-save = حفظ
settings-logs-order-oldest_first = الأقدم أولًا
settings-logs-order-newest_first = الأحدث أولًا
settings-logs-jump_latest = الانتقال إلى الأحدث

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = في قائمة الإجراءات في VRChat، افتح OSC وشغّل خيار «مفعّل». يمكنك استقبال معلومات الشخصية الافتراضية حتى عند استخدام SteamVR للتتبع.
settings-osc-vrchat-output_group = الإخراج
settings-osc-vrchat-network_group = الشبكة
settings-osc-vrchat-enable = أجهزة تتبّع OSC
settings-osc-vrchat-enable-description = يرسل موضع كل جهاز تتبّع واتجاهه إلى VRChat عبر OSC. استخدم هذا الخيار عند تشغيل VRChat على النظارة دون حاسوب.
settings-osc-vrchat-avatar = استقبال معلومات الشخصية الافتراضية
settings-osc-vrchat-avatar-description = يُحدَّد ارتفاع نظارة الواقع الافتراضي والمسافة بين المعصمين من بيانات التتبّع، لا من الهيكل العظمي للشخصية الافتراضية.
settings-osc-vrchat-avatar-id = معرّف الشخصية الافتراضية
settings-osc-vrchat-eye-height = ارتفاع عيني الشخصية الافتراضية (بعد تغيير المقياس)
settings-osc-vrchat-headset-height = ارتفاع نظارة الواقع الافتراضي (في مساحة التتبّع)
settings-osc-vrchat-wrist-distance = المسافة بين المعصمين
settings-osc-vrchat-wrist-hint = في إعدادات VRChat، افتح «Tracking & IK» واسمح بمشاركة بيانات تتبّع الرأس والمعصمين عبر OSC.
settings-osc-vrchat-waiting = لم تصل البيانات بعد
settings-driver-tracker-output = إرسال بيانات أجهزة التتبع إلى SteamVR
settings-driver-tracker-output-description = عند إيقاف هذا الخيار، يستمر استقبال البيانات من النظارة ووحدات التحكم.
settings-routing-dual-title = مخرجان لبيانات أجهزة التتبع
settings-routing-dual-auto = يعطي التوجيه التلقائي الأولوية لـ SteamVR. في الوضع اليدوي، قد تظهر أجهزة تتبع مكررة في VRChat إذا أرسلت بيانات الجزء نفسه من الجسم عبر كلا الاتصالين.
settings-routing-dual-overlap = كلا المخرجين مضبوط على إرسال بيانات الأجزاء نفسها من الجسم. قد يعرض VRChat مجموعتين من أجهزة التتبع.
settings-routing-only-driver = استخدام SteamVR فقط
settings-routing-only-osc = استخدام OSC فقط
settings-routing-keep-both = الإبقاء على كلا المخرجين
settings-osc-vrchat-network = منافذ الشبكة
settings-osc-vrchat-network-port_in =
    .label = منفذ الدخول
    .placeholder = منفذ الدخول (الإفتراضي: 9001)
settings-osc-vrchat-network-port_out =
    .label = منفذ الخروج
    .placeholder = منفذ الخروج (الإفتراضي: 9000)
settings-osc-vrchat-network-address = عنوان الشبكة
settings-osc-vrchat-network-address-description-v1 = اختر العنوان الذي تريد إرسال البيانات إليه. يمكن تركها دون أن تمس ل VRChat.
settings-osc-vrchat-network-address-placeholder = عنوان IP الخاص بـ VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = الحالة
settings-osc-vrchat-status-input = الإدخال
settings-osc-vrchat-status-tracking = دوران
settings-osc-vrchat-status-output = الإخراج
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = لا يستمع
settings-osc-vrchat-status-input-listening = يستمع على المنفذ {$port}
settings-osc-vrchat-status-input-last-data = آخر بيانات من VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = لم يتم استلام أي بيانات من VRChat بعد.
settings-osc-vrchat-status-tracking-received = آخر وضعية مستلمة: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = تطبيق VRChat متصل، لكنه لا يرسل بيانات تتبع الرأس أو المعصم. فعّل خيار بيانات تتبع OSC في إعدادات VRChat. <OscTrackingLink>تعرّف على طريقة تفعيله.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = في انتظار اتصال VRChat.
settings-osc-vrchat-status-output-idle = لا يوجد هدف
settings-osc-vrchat-status-output-waiting = الهدف {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = جارٍ الإرسال إلى {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = الهدف {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = آخر إطار مرسل: {$elapsed}
settings-osc-vrchat-status-output-no-frame = لم يتم إرسال أي إطار بعد.
settings-osc-vrchat-status-source-manual = يدوي
settings-osc-vrchat-status-source-auto = مكتشف تلقائيًا
settings-osc-vrchat-status-oscquery-disabled = OSCQuery متوقف
settings-osc-vrchat-status-oscquery-advertising = يبث الإعلان على المنفذ {$port}
settings-osc-vrchat-status-oscquery-searching = لم يتم العثور على أي عملاء VRChat بعد.
settings-osc-vrchat-status-oscquery-manual = إعدادات الشبكة اليدوية قيد الاستخدام.
settings-osc-vrchat-status-oscquery-discovered-title = عملاء VRChat المكتشفون:
settings-osc-vrchat-status-oscquery-switch = تبديل
settings-osc-vrchat-status-oscquery-active = نشط
settings-osc-vrchat-status-network-mode = وضع الشبكة
settings-osc-vrchat-status-network-mode-auto = تلقائي
settings-osc-vrchat-status-network-mode-manual = يدوي
settings-osc-vrchat-status-network-mode-manual_only = يُستخدم فقط عندما يكون وضع الشبكة يدويًا.
settings-osc-vrchat-status-network-mode-description = يكتشف الوضع التلقائي VRChat عبر OSCQuery. ويستخدم الوضع اليدوي العنوان والمنافذ المُعدّة.
settings-osc-vrchat-status-network-manual-description = اضبط منفذ الإدخال المحلي وهدف VRChat OSC يدويًا.
settings-osc-vrchat-status-badge-idle = خامل
settings-osc-vrchat-status-badge-listening = قيد الاستماع
settings-osc-vrchat-status-badge-ready = جاهز
settings-osc-vrchat-status-badge-found = تم العثور عليه
settings-osc-vrchat-status-badge-searching = جارٍ البحث
settings-osc-vrchat-status-badge-disabled = معطّل
settings-osc-vrchat-status-badge-error = خطأ
settings-osc-vrchat-status-badge-received = تم الاستلام
settings-osc-vrchat-status-badge-not-sent = لم يُرسَل
settings-osc-vrchat-status-badge-unknown = مجهول

## VMC OSC settings
settings-osc-vmc = التقاط الحركة الافتراضي
settings-osc-vmc-description = قم بتغيير الإعدادات الخاصة ببروتوكول VMC (التقاط الحركة الافتراضي) لإرسال بيانات عظام { -app-name } وتلقي بيانات العظام من تطبيقات أخرى.
settings-mocap-position_group = تحديد موضع الجسم
settings-mocap-bvh_group = تسجيل BVH
settings-osc-vmc-output_group = بث VMC
settings-osc-vmc-network_group = الشبكة
settings-osc-vmc-enable = تفعيل VMC
settings-osc-vmc-enable-description = تبديل إرسال واستقبال البيانات.
settings-osc-vmc-network = منافذ الشبكة
settings-osc-vmc-network-description = قم بتعيين المنافذ للاستماع وإرسال البيانات إلى التقاط الحركة الافتراضية
settings-osc-vmc-network-port_in =
    .label = منفذ الدخول
    .placeholder = منفذ الدخول (الافتراضي: 39540)
settings-osc-vmc-network-port_out =
    .label = منفذ الخروج
    .placeholder = منفذ الخروج (الافتراضي: 39539)
settings-osc-vmc-network-address = عنوان الشبكة
settings-osc-vmc-network-address-description = قم بتعيين العنوان لإرسال البيانات إلى التقاط الحركة الافتراضية.
settings-osc-vmc-network-address-placeholder = عنوان IPv4
settings-osc-vmc-avatar_group = الشخصية الافتراضية
settings-osc-vmc-vrm = نموذج في ار إم
settings-osc-vmc-vrm-description = حمّل نموذج VRM أو GLB لاستخدام نسب عظامه في VMC.
settings-osc-vmc-vrm-untitled_model = نموذج بدون عنوان
settings-osc-vmc-vrm-file_select = اسحب نموذجًا وأفلته لاستخدامه، أو <u>تصفّح</u>
settings-osc-vmc-anchor_hip = ثبت في الوركين
settings-osc-vmc-anchor_hip-description = يثبّت موضع الوركين عند البث جالسًا. أوقف هذا الخيار ليتحرك الوركان معك.
settings-osc-vmc-mirror_tracking = اعكس التعقب
settings-osc-vmc-mirror_tracking-description = اعكس التعقب أفقيا.
settings-osc-vmc-status-input = الإدخال
settings-osc-vmc-status-output = الإخراج
settings-osc-vmc-status-vrm = نموذج VRM
settings-osc-vmc-status-input-idle = لا يستمع
settings-osc-vmc-status-input-listening = يستمع على المنفذ { $port }
settings-osc-vmc-status-input-last-data = آخر بيانات تم استلامها: { $elapsed }.
settings-osc-vmc-status-input-no-data = لم يتم استلام أي بيانات بعد.
settings-osc-vmc-status-output-idle = لا يوجد هدف
settings-osc-vmc-status-output-waiting = الهدف { $address }:{ $port }، لم يُرسَل أي إطار بعد
settings-osc-vmc-status-output-sending = جارٍ الإرسال إلى { $address }:{ $port }
settings-osc-vmc-status-output-target = الهدف { $address }:{ $port }
settings-osc-vmc-status-output-last-frame = آخر إطار تم إرساله: { $elapsed }.
settings-osc-vmc-status-output-no-frame = لم يُرسَل أي إطار بعد.
settings-osc-vmc-status-vrm-none = لم يتم تحميل أي نموذج، يتم استخدام إزاحات العظام المقدّرة.
settings-osc-vmc-status-vrm-loaded = تم تحميل النموذج، ويتم استخدام إزاحات عظامه.
settings-osc-vmc-status-title = الحالة
settings-osc-vmc-status-badge-idle = خامل
settings-osc-vmc-status-badge-listening = قيد الاستماع
settings-osc-vmc-status-badge-ready = جاهز
settings-osc-vmc-status-badge-disabled = معطّل
settings-osc-vmc-status-badge-error = خطأ

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = لا يمكن أن يكون منفذا الإدخال والإخراج متطابقَين!
settings-osc-common-network-port_banned_error = لا يمكن استخدام المنفذ { $port }!

## Advanced settings
settings-utils-advanced = متقدم
settings-utils-advanced-danger_zone = منطقة الخطر
settings-utils-advanced-danger_zone-description = تحذف هذه الإجراءات إعداداتك ولا يمكن التراجع عنها.
settings-utils-advanced-reset-gui = إعادة تعيين إعدادات واجهة المستخدم الرسومية (GUI)
settings-utils-advanced-reset-gui-description = قم باستعادة الإعدادات الافتراضية للواجهة.
settings-utils-advanced-reset-gui-label = إعادة تعيين واجهة المستخدم الرسومية
settings-utils-advanced-reset-server = إعادة تعيين إعدادات التعقب
settings-utils-advanced-reset-server-description = العودة إلى الملفات الشخصية الافتراضية واستعادة إعدادات التتبع الافتراضية الخاصة بها.
settings-utils-advanced-reset-server-label = إعادة تعيين التعقب
settings-utils-advanced-reset-all = إعادة تعيين جميع الإعدادات
settings-utils-advanced-reset-all-description = استعادة الإعدادات الافتراضية للواجهة، والعودة إلى الملفات الشخصية الافتراضية مع إعدادات التتبع الافتراضية الخاصة بها.
settings-utils-advanced-reset-all-label = إعادة تعيين الكل
settings-utils-advanced-reset_warning = <b>تحذير:</b> سيؤدي هذا إلى إعادة ضبط { $type ->
    [gui] إعدادات الواجهة الرسومية
    [server] إعدادات التتبع
    *[all] جميع إعداداتك
    } إلى القيم الافتراضية.{ $type ->
    [gui] {""}
    *[other] {" "}ستتم إعادتك إلى الإعدادات وملفات المستخدم الافتراضية.
    }
    هل أنت متأكد من رغبتك في فعل ذلك؟
settings-utils-advanced-reset_warning-reset = إعادة تعيين الإعدادات
settings-utils-advanced-reset_warning-cancel = إلغاء
settings-utils-advanced-folders_group = المجلدات
settings-utils-advanced-open_data-v1 = مجلد التكوين
settings-utils-advanced-open_data-description-v1 = فتح مجلد إعدادات { -app-name } في مستكشف الملفات ، والذي يحتوي على الإعدادات
settings-utils-advanced-open_data-label = فتح المجلد
settings-utils-advanced-open_logs = مجلد السجلات
settings-utils-advanced-open_logs-description = افتح مجلد سجلات { -app-name } في مستكشف الملفات ، والذي يحتوي على سجلات التطبيق
settings-utils-advanced-open_logs-label = فتح المجلد

## Home Screen
settings-home-list-layout = تخطيط قائمة المتعقبات
settings-home-list-layout-desc = اختر أحد التخطيطات المتاحة للشاشة الرئيسية
settings-home-list-layout-grid = شبكة
settings-home-list-layout-table = جدول
settings-home-table_columns = أعمدة الجدول
settings-home-table_columns-desc = اختر الأعمدة التي تظهر في جدول المتعقبات
settings-home-table_columns-move_up = نقل { $column } إلى اليسار
settings-home-table_columns-move_down = نقل { $column } إلى اليمين
settings-home-display_group = العرض
settings-home-tracker_display = معلومات المتعقب
settings-home-tracker_display-desc = اختر التفاصيل الإضافية التي تظهر على المتعقبات
settings-home-tracker_display-battery_runtime_estimate = تقدير مدة تشغيل البطارية
settings-home-tracker_display-battery_voltage = جهد البطارية
settings-home-tracker_display-numeric_signal = قوة الإشارة الرقمية
settings-home-tracker_display-status_details = تفاصيل حالة جهاز التعقب
settings-home-sidebar = إظهار اللوحة اليمنى
settings-home-sidebar-desc = إظهار لوحة قائمة التحقق من التتبع ومعاينة الهيكل العظمي ثلاثي الأبعاد على الشاشة الرئيسية لسطح المكتب.
settings-home-sidebar_layout = تخطيط اللوحة اليمنى
settings-home-sidebar_layout-desc = اختر ما إذا كانت قائمة التحقق والمعاينة ثلاثية الأبعاد تقسمان اللوحة بالتساوي أم تملأ كل منهما اللوحة على حدة.
settings-home-sidebar_layout-split = مقسم (50/50)
settings-home-sidebar_layout-full = لوحة كاملة (توسيع النشط)
settings-home-preview_height = إظهار الطول في المعاينة ثلاثية الأبعاد
settings-home-preview_height-desc = يعرض شارة الطول المقدر أو المقاس في الزاوية العلوية اليسرى من معاينة الهيكل ثلاثي الأبعاد.

## Tracking Checklist
settings-tracking_checklist-active_steps = الخطوات النشطة
settings-tracking_checklist-active_steps-desc = اختر الخطوات التي تظهر في قائمة التحقق من التتبع. يؤدي إيقاف تشغيل خطوة إلى إخفائها حتى تعيد تشغيلها، بخلاف «تجاهل» الذي يستمر للجلسة الحالية فقط.

## Setup/onboarding menu
onboarding-skip = تخطى الإعداد
onboarding-continue = ‏‏متابعة
onboarding-previous_step = الخطوة السابقة
onboarding-setup_warning = <b>تحذير:</b> الإعداد الأولي ضروري للحصول على تتبع جيد،
    وهو مطلوب إذا كانت هذه هي المرة الأولى التي تستخدم فيها { -app-name }.
onboarding-setup_warning-skip = تخطى الإعداد
onboarding-setup_warning-cancel = متابعة الإعداد

## Quiz
onboarding-quiz_continue = ‏‏متابعة
onboarding-quiz_back = العودة
onboarding-quiz-slimeset-title = ما نوع المتعقبات التي تقوم بتوصيلها؟
onboarding-quiz-slimeset-official-sets = متعقبات SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = متعقبات طرف ثالث أو مصممة يدويًا (DIY)
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 و V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = متعقب يعتمد على Wi-Fi
onboarding-quiz-slimeset-answer-dongle = متعقب يعتمد على دونغل
onboarding-quiz-usage-title = ما الغرض من استخدام متعقباتك؟
onboarding-quiz-usage-description = إذا كنت تخطط لاستخدام { -app-name } لأغراض متعددة، يمكنك تغيير الإعدادات المتأثرة لاحقًا.
onboarding-quiz-usage-answer-VRC = ألعاب الواقع الافتراضي (مثل VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = التقاط الحركة والبث الافتراضي (VTubing)
onboarding-quiz-runtime-title = هل تشغّل الألعاب عبر SteamVR أم على النظارة نفسها (بشكل مستقل)؟
onboarding-quiz-runtime-answer-steamvr = ستيم في ار
onboarding-quiz-runtime-answer-standalone = مستقل
onboarding-quiz-mocap_preferences-title = تفضيلات التقاط الحركة
onboarding-quiz-mocap_preferences-desc = حدّد كيف تخطط لاستخدام { -app-name } لالتقاط الحركة أو البث الافتراضي (VTubing)
onboarding-quiz-mocap_preferences-playspace-title = ما هي مساحة اللعب الخاصة بك؟
onboarding-quiz-mocap_preferences-playspace-desc = في حالة الوقوف، سيحاول { -app-name } تتبع حركة المشي بدلًا من تثبيتك في مكان واحد.
onboarding-quiz-mocap_preferences-playspace-sitting = الجلوس
onboarding-quiz-mocap_preferences-playspace-standing = الوقوف
onboarding-quiz-mocap_preferences-vrm_model-title = هل لديك نموذج VRM؟ (اختياري)
onboarding-quiz-mocap_preferences-vrm_model-desc = سيؤدي تحميل نموذج VRM إلى تحسين جودة التتبع والتوافق مع التطبيقات التي تستخدم VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = هل ترتدي متعقبًا أو نظارة واقع افتراضي على رأسك؟
onboarding-quiz-mocap_preferences-head_tracker-yes = نعم
onboarding-quiz-mocap_preferences-head_tracker-no = لا
onboarding-quiz-mocap_preferences-head_tracker_location-title = أين يقع متعقب الرأس الخاص بك؟
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = الجبهة
onboarding-quiz-mocap_preferences-head_tracker_location-face = الوجه

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = الرجوع
onboarding-wifi_creds-v2 = متعقبات تستخدم Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = تستخدم معظم المتعقبات (مثل متعقبات SlimeVR 1.0 و 1.1 و 1.2) شبكة Wi-Fi للاتصال بالخادم.
    استخدم بيانات اعتماد شبكة Wi-Fi التي يتصل بها جهازك حاليًا.
onboarding-wifi_creds-continue = المتابعة باستخدام Wi-Fi
onboarding-wifi_creds-submit = إرسال!
onboarding-wifi_creds-retry = اعادة المحاولة
onboarding-wifi_creds-ssid-label = اسم الواي فاي
onboarding-wifi_creds-ssid =
    .placeholder = أدخل اسم الواي فاي
onboarding-wifi_creds-ssid-required = مطلوب اسم Wi-Fi
onboarding-wifi_creds-ssid-scan =
    .placeholder = اختر شبكة Wi-Fi
onboarding-wifi_creds-network_band_tip = لا يمكن للمتعقبات استخدام سوى شبكات Wi-Fi بتردد 2.4GHz. إذا لم تظهر شبكتك في القائمة، فتأكد من تفعيل نطاق 2.4GHz على جهاز التوجيه (الراوتر).
onboarding-wifi_creds-scan_idle = قم بتوصيل متعقب عبر USB للبحث عن شبكات Wi-Fi القريبة.
onboarding-wifi_creds-scanning = جارٍ البحث عن شبكات Wi-Fi...
onboarding-wifi_creds-scan_unsupported = البحث عن شبكات Wi-Fi غير مدعوم في البرنامج الثابت لهذا المتعقب بعد. أدخل اسم شبكتك يدويًا.
onboarding-wifi_creds-scan_failed = فشل البحث عن شبكات Wi-Fi على المتعقب.
onboarding-wifi_creds-scan_error_no_device = تعذّر العثور على متعقب عبر USB للبحث عن شبكات Wi-Fi.
onboarding-wifi_creds-scan_error_no_logs = تعذّرت قراءة السجلات التسلسلية من المتعقب أثناء البحث عن شبكات Wi-Fi.
onboarding-wifi_creds-rescan = إعادة البحث
onboarding-wifi_creds-enter_manually = ألا ترى شبكتك؟ أدخلها يدويًا
onboarding-wifi_creds-use_scanned = الاختيار من الشبكات المكتشفة بدلًا من ذلك
onboarding-wifi_creds-password =
    .label = كلمة السر
    .placeholder = أدخل كلمة مرور Wi-Fi
onboarding-wifi_creds-dongle-title = متعقبات تستخدم دونغل
onboarding-wifi_creds-dongle-description = إذا جاءت متعقباتك مع دونغل، فقم بتوصيله بجهازك وستكون جاهزًا للبدء!
onboarding-wifi_creds-dongle-wip = هذا القسم قيد التطوير حاليًا. سيتم إنشاء صفحة مخصصة لإدارة المتعقبات التي تتصل عبر دونغل قريبًا.
onboarding-wifi_creds-dongle-continue = المتابعة باستخدام دونغل
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = لم يتم العثور على قواعد الوصول للأجهزة (udev)
install-info_udev-rules_warning = قواعد الوصول عبر udev مطلوبة للوصول إلى وحدة التحكم التسلسلية واتصال الدونغل. الصق الأمر التالي في الطرفية لإضافة قواعد udev.
install-info_udev-rules_modal_button = أغلق
install-info_udev-rules_modal-dont-show-again_checkbox = عدم الإظهار مرة أخرى

## Setup start
onboarding-home = مرحبًا بك في { -app-name }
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
onboarding-home-start = هيا نتجهز!

## Tracker connection setup
onboarding-connect_tracker-title = ربط أجهزة التعقب
onboarding-connect_tracker-description = أدخل شبكة Wi-Fi أدناه وأرسلها مرة واحدة. سيستخدم كل متعقب توصله عبر USB، الآن أو لاحقًا، بيانات الاعتماد هذه تلقائيًا.
onboarding-connect_tracker-learn_more = معرفة المزيد
onboarding-connect_tracker-issue-serial = أواجه مشكلة في الاتصال!
onboarding-connect_tracker-usb = جهاز تعقب يو أس بي
onboarding-connect_tracker-tracker_mac_name = متعقب Wi-Fi ({ $suffix })
onboarding-connect_tracker-tracker_port_name = متعقب USB ({ $port })
onboarding-connect_tracker-network_profile-ignore = لقد قمت بتهيئة جدار الحماية وأعلم ما أفعله
onboarding-connect_tracker-waiting_first_title = في انتظار المتعقب الأول
onboarding-connect_tracker-waiting_first_desc = قم بتوصيل أحدها عبر USB للبدء.
onboarding-connect_tracker-scan_results_title = اختر الشبكة وأدخل كلمة المرور
onboarding-connect_tracker-scan_results_desc = أدخل بيانات اعتماد Wi-Fi على اليسار لتوصيل متعقباتك.
onboarding-connect_tracker-all_caught_up = تم إنجاز كل شيء. يمكنك توصيل المزيد في أي وقت
onboarding-connect_tracker-shake_tip = لست متأكدًا أي متعقب هو المقصود؟ هزّ المتعقب لترى إضاءته في القائمة.
onboarding-connect_tracker-close = أغلق
onboarding-connect_tracker-connection_status-serial_init = نتواصل بجهاز التسلسلي
onboarding-connect_tracker-connection_status-obtaining_mac_address = جارٍ الحصول على عنوان MAC الخاص بالمتعقب
onboarding-connect_tracker-connection_status-provisioning = نرسل بيانات اعتماد واي فاي
onboarding-connect_tracker-connection_status-connecting = جارٍ إرسال بيانات اعتماد الواي فاي
onboarding-connect_tracker-connection_status-looking_for_server = نبحث عن السرفر
onboarding-connect_tracker-connection_status-connection_error = غير قادر على الاتصال بشبكة الواي فاي
onboarding-connect_tracker-connection_status-could_not_find_server = تعذر العثور على السرفر
onboarding-connect_tracker-connection_status-done = متصل بالسيرفر
onboarding-connect_tracker-connection_status-no_serial_log = تعذّر الحصول على السجلات من المتعقب
onboarding-connect_tracker-connection_status-no_serial_device_found = تعذّر العثور على متعقب عبر USB
onboarding-connect_tracker-connection_error-desc = تأكد من إدخال اسم شبكة Wi-Fi (SSID) وكلمة المرور بشكل صحيح، ومن أن شبكة 2.4GHz نشطة.
onboarding-connect_tracker-could_not_find_server-desc = اتصل المتعقب بشبكة Wi-Fi، لكنه لم يتمكن من العثور على خادم { -app-name } على شبكتك المحلية. تحقق من إعدادات جدار الحماية.
onboarding-connect_serial-error-modal-no_serial_log = هل المتعقب قيد التشغيل؟
onboarding-connect_serial-error-modal-no_serial_log-desc = تأكد من تشغيل المتعقب وتوصيله بجهاز الكمبيوتر.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] لا يوجد جهاز تعقب متصل
    [zero] لا يوجد جهاز تعقب متصل
    [one] جهاز تعقب واحد متصل
    [two] جهازا تعقب متصلان
    [few] { $amount } أجهزة تعقب متصلة
    [many] { $amount } أجهزة تعقب متصلة
    *[other] { $amount } أجهزة تعقب متصلة
    }
onboarding-connect_tracker-setting_up = جارٍ الإعداد ({ $amount })
onboarding-connect_tracker-next = لقد قمت بتوصيل جميع أجهزة التعقب

## Tracker assignment setup
onboarding-assign_trackers-title = تعيين أجهزة التعقب
onboarding-assign_trackers-description = لنختر موضع كل متعقب. انقر على الموضع الذي تريد وضع متعقب فيه.
onboarding-assign_trackers-drag_description = انقر على جزء من الجسم لتعيين متعقب. اسحبه إلى موضع فارغ لنقله، أو إلى متعقب آخر لتبديل موضعيهما.
onboarding-assign_trackers-reset_assignments = إعادة تعيين جميع التعيينات

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [zero] { $assigned } من { $trackers } أجهزة تعقب عينت
    [one] جهاز واحد من { $trackers } أجهزة تعقب عينت
    [two] جهازان من { $trackers } أجهزة تعقب عينت
    [few] { $assigned } من { $trackers } أجهزة تعقب عينت
    [many] { $assigned } من { $trackers } أجهزة تعقب عينت
    *[other] { $assigned } من { $trackers } أجهزة تعقب عينت
    }
onboarding-assign_trackers-all_assigned-title = تم تعيين جميع المتعقبات!
onboarding-assign_trackers-all_assigned-description = أنت جاهز للانتقال إلى الخطوة التالية
onboarding-assign_trackers-no_trackers-title = لا توجد متعقبات متصلة
onboarding-assign_trackers-no_trackers-description = قم بتوصيل متعقب لبدء تعيينه لجزء من الجسم
onboarding-assign_trackers-no_trackers-connect = توصيل المتعقبات
onboarding-assign_trackers-show_all = إظهار جميع أجزاء الجسم
onboarding-assign_trackers-show_all-short = إظهار جميع الأجزاء
onboarding-assign_trackers-tap_modal-title = انقر للتعيين
onboarding-assign_trackers-tap_modal-description = انقر على المتعقب الذي تريد تعيينه مرتين، أو اضغط على زره مرة واحدة. يمكنك أيضًا سحب متعقب من القائمة بدلًا من ذلك.
onboarding-assign_trackers-tap_modal-cancel = إلغاء
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [zero] لم يتبقَّ أي متعقب للتعيين
    [one] تبقّى متعقب واحد للتعيين
    [two] تبقّى متعقبان للتعيين
    [few] تبقّت { $remaining } متعقبات للتعيين
    [many] تبقّى { $remaining } متعقبًا للتعيين
    *[other] تبقّى { $remaining } متعقب للتعيين
    }
onboarding-assign_trackers-mobile-idle_hint = اضغط على موضع في الجسم، أو افتح القائمة أدناه
onboarding-assign_trackers-mobile-idle_hint-open = اختر متعقبًا، ثم اضغط على موضعه في الجسم
onboarding-assign_trackers-mobile-choose_tracker = اختر متعقبًا لـ { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = أو انقر عليه مرتين على جسمك
onboarding-assign_trackers-mobile-choose_tracker-current = حاليًا: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = اختر موضعًا لـ { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = اضغط على موضع في الجسم أعلاه
onboarding-assign_trackers-mobile-unassign = إلغاء تعيين { $part }
onboarding-assign_trackers-role-controller = وحدة التحكم
onboarding-assign_trackers-role-fallback = احتياطي
onboarding-assign_trackers-tab-body = الجسم
onboarding-assign_trackers-tab-fingers = الأصابع
onboarding-assign_trackers-tab-toes = أصابع القدم
onboarding-assign_trackers-side-right = اليمين
onboarding-assign_trackers-side-left = اليسار

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = جانب الجسم

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = عرض المرآة
onboarding-assign_trackers-finger-thumb = الإبهام
onboarding-assign_trackers-finger-index = السبابة
onboarding-assign_trackers-finger-middle = الوسطى
onboarding-assign_trackers-finger-ring = البنصر
onboarding-assign_trackers-finger-little = الخنصر
onboarding-assign_trackers-toes-middle = أصابع القدم الوسطى
onboarding-assign_trackers-toe-big = إبهام القدم
onboarding-assign_trackers-toe-index = إصبع القدم الثاني
onboarding-assign_trackers-toe-middle = إصبع القدم الأوسط
onboarding-assign_trackers-toe-ring = إصبع القدم الرابع
onboarding-assign_trackers-toe-little = إصبع القدم الصغير
onboarding-assign_trackers-joint-distal = القاصي
onboarding-assign_trackers-joint-intermediate = الأوسط
onboarding-assign_trackers-joint-proximal = الداني
onboarding-assign_trackers-joint-metacarpal = المشطي

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = تم تعيين { $part }، لكنك تحتاج أيضًا إلى تعيين { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [zero] لا تزال { $parts } بحاجة إلى متعقب
    [one] لا يزال { $parts } بحاجة إلى متعقب
    [two] لا يزال { $parts } بحاجة إلى متعقبَين
    [few] لا تزال { $parts } بحاجة إلى متعقبات
    [many] لا تزال { $parts } بحاجة إلى متعقبات
    *[other] لا تزال { $parts } بحاجة إلى متعقبات
    }

## Tracker mounting method choose
onboarding-choose_mounting = ما طريقة معايرة التركيب المستخدمة؟

# Multiline text
onboarding-choose_mounting-description = اتجاه التركيب يصحح وضع أجهزة التعقب على جسمك.

## Mounting method
mounting_method_modal-title = كيف تريد معايرة متعقباتك؟
mounting_method_modal-description = يُصحح اتجاه التركيب وضعية أجهزة التعقب على جسمك. يمكنك تغيير ذلك لاحقًا في الإعدادات.

# Italicized text
mounting_method-preparation = قف باستقامة ونفّذ إعادة ضبط كاملة قبل المعايرة بالخطوة أو بالوضعية.
mounting_method-recommended = موصى به
mounting_method-select = اختيار
mounting_method-step = التركيب بالخطوة
mounting_method-step-description = ابدأ بخطوة للأمام. قد يطلب منك الوضع الموجّه حركات إضافية.
mounting_method-step-needs_positional_head = يتطلب نظارة واقع افتراضي أو جهاز تعقب يدعم التتبع الموضعي.
mounting_method-pose = التركيب بالوضعية
mounting_method-pose-description = اثبت في وضعية التزلج لمعايرة أجهزة التعقب الخاصة بك.
mounting_method-manual = التركيب اليدوي
mounting_method-manual-description = اختر اتجاه التركيب يدويًا لكل جهاز تعقب.

## Tracker step mounting setup
onboarding-step_mounting-title = معايرة التركيب بالخطوة
onboarding-step_mounting-description = لكي تعمل أجهزة التعقب الخاصة بك، نحتاج إلى تعيين اتجاه تركيب لها لمواءمتها مع التركيب الفعلي لأجهزة التعقب على جسمك.
onboarding-step_mounting-step-title = معايرة التركيب بالخطوة
onboarding-step_mounting-step-0 = 1. اضغط على زر "معايرة التركيب".
onboarding-step_mounting-step-1 = 2. اخطُ بقدمك اليسرى إلى الأمام مباشرةً، ثم ضع قدمك اليمنى بمحاذاتها. قف منتصبًا والقدمان بعرض الوركين والذراعان إلى جانبيك، ثم اثبت.

## Step mounting calibration
step_mounting-title = معايرة التركيب بالخطوة

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = اخطُ بقدمك اليسرى إلى الأمام مباشرةً، ثم ضع قدمك اليمنى بمحاذاتها. قف منتصبًا والقدمان بعرض الوركين والذراعان إلى جانبيك، ثم اثبت.
step_mounting-instructions-RECORDING = ابقَ ساكنًا بعد التوقف، ما زلنا نسجل البيانات.
step_mounting-instructions-NEED_MORE_MOVEMENT = نفّذ الحركة التالية كما تظهر، ثم قف منتصبًا وذراعاك إلى جانبيك واثبت.
step_mounting-instructions-PROCESSING = انتظر قليلًا، جارٍ حساب إزاحة التركيب...
step_mounting-status-WAITING_FOR_MOVEMENT = في انتظار الحركة...
step_mounting-status-RECORDING = جارٍ تسجيل خطوتك...
step_mounting-status-NEED_MORE_MOVEMENT = اخطُ خطوة أخرى أو تراجع للخلف...
step_mounting-status-PROCESSING = جارٍ المعالجة...
step_mounting-status-DONE = تم!
step_mounting-status-ERROR_NO_DATA = تعذر رصد أي حركة. حاول مرة أخرى.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = لم تُظهر الحركات اتجاهًا ثابتًا. نفّذ الحركة كما تظهر دون أن تستدير، ثم قف منتصبًا وحاول مرة أخرى.
step_mounting-status-ERROR_TIMEOUT = انتهت مهلة انتظار الحركة. حاول مرة أخرى.
step_mounting-cancel = إلغاء
step_mounting-close = إغلاق
step_mounting-recording = يحتفظ هذا الجهاز بآخر 8 تسجيلات للمستشعرات. ابحث عن ملفات step-*.tsv في مجلد السجلات.
step_mounting-open-error = تعذّر فتح مجلد السجلات.
step_mounting-next = الخطوة التالية
step_mounting-retry = حاول مرة أخرى
step_mounting-intro = عاير اتجاهات المتتبّعات بخطوة واحدة إلى الأمام. إذا لزم المزيد من البيانات، نفّذ كل حركة إضافية عند ظهورها.
step_mounting-quick-intro = انظر إلى الأمام واثبت حتى إشارة البدء. ستسمع نغمة إذا كان الصوت مفعّلًا. اخطُ بقدمك اليسرى إلى الأمام مباشرةً، ثم ضع قدمك اليمنى بمحاذاتها. قف منتصبًا والقدمان بعرض الوركين والذراعان إلى جانبيك، ثم اثبت. لا حاجة إلى أي حركة أخرى.
step_mounting-quick-partial = احتفظت أجهزة التعقب التي لا تتوفر لها بيانات صالحة وحدها بإعداداتها السابقة. جرّب «موجّه» في الإعدادات.
step_mounting-space = أخلِ مساحة تكفي لتخطو براحة وترفع ذراعيك. ابقَ ضمن نطاق تتبّع النظارة.
step_mounting-stance = قف منتصبًا وقدماك متوازيتان تحت وركيك وذراعاك مسترخيتان إلى جانبيك. انظر أمامك مباشرةً واثبت حتى يُطلب منك التحرك.
step_mounting-ready = كل شيء جاهز. حافظ على وقفتك المنتصبة عند الضغط على «بدء».
step_mounting-checking = جارٍ التحقق من جاهزية المتتبّعات والنظارة…
step_mounting-keep-facing = ابقَ مواجهًا للاتجاه نفسه. لا تدر رأسك لتنظر إلى الشاشة أثناء الحركة.
step_mounting-prepare-next = الحركة التالية
step_mounting-prepare-repeat = لم تكن الحركة الأخيرة واضحة. استعد لتكرارها.
step_mounting-countdown = ابقَ ساكنًا. نبدأ بعد { $seconds } ث
step_mounting-start-now = ابدأ الآن
step_mounting-repeat-now = كرّر هذه الحركة الآن
step_mounting-motion-Stand-title = قف منتصبًا واثبت
step_mounting-motion-Stand-description = أبقِ قدميك متوازيتين تحت وركيك وباطن كلتيهما على الأرض، وذراعيك إلى جانبيك. انظر أمامك مباشرةً وانتظر التعليمات التالية قبل أن تتحرك.
step_mounting-motion-Step-title = اخطُ خطوة واحدة مريحة
step_mounting-motion-Step-description = اخطُ بقدمك اليسرى إلى الأمام مباشرةً، ثم ضع قدمك اليمنى بمحاذاتها. قف منتصبًا والقدمان بعرض الوركين والذراعان إلى جانبيك، ثم اثبت.
step_mounting-side-warning = تحرك الجانب الأيمن أولًا. إذا بدأت بقدمك اليسرى، فتحقق من هذه التعيينات.
step_mounting-side-arm = بدّل الجانبين إذا تكرر الأمر في الخطوة التالية
step_mounting-side-disarm = إلغاء التبديل التلقائي
step_mounting-side-swapped = تم تبديل اليمين واليسار. أجرِ إعادة تعيين كاملة ثم أعد المعايرة.
step_mounting-side-undo = التراجع عن التبديل
step_mounting-motion-Step-again = كانت الخطوة أقصر من أن تُقاس. إذا كان ذلك آمنًا، اخطُ خطوة أخرى مريحة إلى الأمام أو الخلف دون أن تستدير. حاذِ قدميك واثبت.
step_mounting-motion-Bend-title = اثنِ ركبتيك قليلًا
step_mounting-motion-Bend-description = قف ساكنًا وذراعاك إلى جانبيك. اثنِ ركبتيك قليلًا نحو الأمام حتى تصبحا فوق أصابع قدميك. أبقِ كعبيك على الأرض، ثم قف منتصبًا واثبت مجددًا.
step_mounting-shin-weak = اتجاه قصبة الساق غير واضح
step_mounting-shin-next-run = في المعايرة المقبلة، واجه الأمام واثبت منتصبًا قبل ثني ركبتيك وبعده. حرّك ركبتيك إلى الأمام فوق أصابع قدميك وأبقِ كعبيك على الأرض.
step_mounting-motion-Heels-title = ارفع كعبيك ثم اخفضهما
step_mounting-motion-Heels-description = أبقِ أصابع قدميك على الأرض. ارفع كعبيك ببطء مرة واحدة، وتوقف لحظة ثم اخفضهما معًا. اثبت لثانية وانتظر التعليمات التالية.
step_mounting-motion-Arms-title = ارفع ذراعيك ممدودتين إلى الأمام
step_mounting-arm-stance = أبقِ ذراعيك إلى جانبيك ومعصميك مستقيمين أثناء إعادة الضبط وأخذ الخطوة. لا تؤرجح ذراعيك.
step_mounting-motion-Arms-description = أبقِ معصميك مستقيمين وارفع ذراعيك ممدودتين إلى الأمام حتى مستوى الكتفين، لا إلى الجانبين. أنزلهما إلى جانبيك واثبت.
step_mounting-motion-Lean-title = أمِل جذعك إلى الأمام
step_mounting-motion-Lean-description = أبقِ باطن قدميك على الأرض وانحنِ بجذعك إلى الأمام من الوركين دون أن تستدير. عُد إلى الوقوف منتصبًا تمامًا وذراعاك إلى جانبيك واثبت.
step_mounting-replay = إعادة عرض الحركة
step_mounting-body-progress = أجزاء الجسم الجاهزة: { $ready } من أصل { $total }
step_mounting-body-results = النتائج حسب جزء الجسم
step_mounting-issue-Pending = في انتظار تنفيذ الحركة المعروضة
step_mounting-issue-Missing = لا توجد عينات حديثة. أعد توصيل هذا المتتبّع
step_mounting-issue-Gap = العينات المتتالية غير كافية
step_mounting-issue-Moving = عُد إلى الوقوف منتصبًا واثبت
step_mounting-issue-Weak = الاتجاه غير واضح
step_mounting-issue-Inconsistent = الاتجاه غير ثابت
step_mounting-issue-Ready = النتيجة جاهزة ومحفوظة لهذه المحاولة
step_mounting-issue-Applied = تم التطبيق
step_mounting-issue-AppliedEstimate = طُبّق (تقديري)
step_mounting-issue-Unavailable = لم تُطبّق النتيجة لتغيّر المتتبّع أو تعيينه
step_mounting-unapplied-Pending = بلا تغيير. لم تكتمل الحركة
step_mounting-unapplied-Missing = بلا تغيير. لا توجد عينات حديثة من المتتبّع
step_mounting-unapplied-Gap = بلا تغيير. البيانات المتواصلة غير كافية
step_mounting-unapplied-Moving = بلا تغيير. لم تنتهِ الحركة بوقفة منتصبة وثابتة
step_mounting-unapplied-Weak = بلا تغيير. لم يكن الاتجاه واضحًا
step_mounting-unapplied-Inconsistent = بلا تغيير. اختلفت الاتجاهات المقاسة
step_mounting-unapplied-Ready = التقدير جاهز لكنه لم يُطبّق
step_mounting-unapplied-Unavailable = بلا تغيير. تغيّر المتتبّع أو تعيينه
step_mounting-result-applied = طُبّقت معايرة التركيب على { $applied } من أصل { $total } من أجزاء الجسم.
step_mounting-result-partial = طُبّقت معايرة التركيب على { $applied } من أصل { $total } من أجزاء الجسم. بقيت الأجزاء الأخرى بلا تغيير.
step_mounting-result-none = لم تُطبّق أي تغييرات على إعدادات التركيب. تحقّق من أجزاء الجسم المعنية وابدأ من جديد.
step_mounting-verify-title = تحقّق من النتيجة
step_mounting-verify-description = ارفع ركبتك اليسرى ثم اليمنى. تأكد من أن كلتيهما تتجهان إلى الأمام. ارفع أصابع كل قدم على حدة. إذا تحرّك الجانب المقابل في النموذج، فتحقّق من تعيينات المتتبّعات قبل إعادة المعايرة.
step_mounting-verify-arms = ارفع ذراعك اليسرى ثم اليمنى. تأكد من تحرّك الذراع واليد على الجانب نفسه في النموذج. إذا تحرّك الجانب الآخر، فتحقّق من تعيينات الذراعين واليدين.
step_mounting-start-new = بدء معايرة جديدة
step_mounting-error-start = تعذّر بدء معايرة التركيب.
step_mounting-error-cancel = تعذّر إلغاء معايرة التركيب.
step_mounting-error-reset = تعذّر إجراء إعادة ضبط كاملة.
step_mounting-error-directions = لم تُظهر الحركات اتجاهًا ثابتًا. نفّذ الحركة كما تظهر دون أن تستدير، ثم قف منتصبًا وحاول مرة أخرى.
step_mounting-status-ERROR_HEAD_TRACKING = تغيّر تتبّع النظارة أو توقف. ابقَ ضمن نطاق التتبّع وانتظر حتى يستقر، ثم ابدأ من جديد. لم تُطبّق أي تغييرات على إعدادات التركيب.
overlay-repeat-motion = أعد هذه الحركة
overlay-retry-unapplied = أعد قياس الأجزاء الناقصة
overlay-details = التفاصيل
overlay-next = التالي
overlay-previous = السابق
overlay-saving = جارٍ حفظ المعايرة…
overlay-save-failed = تعذّر حفظ المعايرة.
overlay-input-unavailable = وحدات التحكم غير متاحة. استخدم سطح المكتب.
overlay-display = العرض
overlay-low-battery = البطارية منخفضة
overlay-pin = تثبيت في الغرفة
overlay-unpin = تتبّع الرأس
overlay-drag = وجّه المؤشر إلى عنوان اللوحة العائمة واضغط مطولًا على الزناد لتحريكها.
overlay-distance = المسافة
overlay-height = الارتفاع
overlay-size = الحجم
overlay-opacity = العتامة
overlay-defaults = استعادة الإعدادات الافتراضية
overlay-display-error = تعذّر حفظ إعدادات العرض.
overlay-action-error = الإجراء غير متاح. تحقّق من أجهزتك.
overlay-swap-armed = كرّر هذه الخطوة لتأكيد التبديل.
overlay-back = رجوع
overlay-paused = القياس متوقف مؤقتًا
overlay-pause = إيقاف القياس مؤقتًا
overlay-resume = استئناف القياس
overlay-retry-save = إعادة محاولة الحفظ
overlay-height-calibration = قياس الطول
settings-general-step_mounting_algorithm = خوارزمية التركيب بالخطوة
settings-general-step_mounting_algorithm-description = اختر كيفية تقدير التركيب بالخطوة لاتجاه جهاز التعقب من خطوتك.
settings-general-step_mounting_algorithm-enhanced = موجّه
settings-general-step_mounting_algorithm-enhanced-description = يجمع بين الإزاحة أثناء الخطوة ودوران أجهزة التعقب. يطلب حركات إضافية فقط إذا ظل الاتجاه غير واضح.
settings-general-step_mounting_algorithm-quick = خطوة سريعة
settings-general-step_mounting_algorithm-quick-description = تكفي خطوة واحدة. يُطبّق الاتجاه المقدّر لكل جهاز تعقب حتى لو كان التقدير غير مؤكد.
settings-general-step_mounting_algorithm-quick-warning = قد تكون نتائج الخطوة السريعة أقل دقة.
settings-general-step_mounting_algorithm-classic = كلاسيكية
settings-general-step_mounting_algorithm-classic-description = تطابق إصدار SlimeVR: تُجري تكاملًا مزدوجًا للتسارع خلال نافذة زمنية لا تقل عن 3 ثوانٍ وتقارن إزاحة نقطتي البداية والنهاية.
settings-general-fk_settings-constraint_mode = ملف قيود المفاصل
settings-general-fk_settings-constraint_mode-description = اختر بين الحدود التشريحية المفصولة ومخاريط القيود الخاصة بـ SlimeVR للمقارنة بين الخيارين.
settings-general-fk_settings-constraint_mode-anatomical = محسّن (تشريحي)
settings-general-fk_settings-constraint_mode-anatomical-description = يفصل دوران الكاحل الأفقي عن الانقلاب الداخلي والخارجي، ويربط التواء الركبة بالانثناء، ويفصل انحناء المرفق الجانبي عن دوران الساعد، ويعيد تقييد القدمين بعد الحركيات العكسية (IK).
settings-general-fk_settings-constraint_mode-classic = كلاسيكي
settings-general-fk_settings-constraint_mode-classic-description = يطابق مخاريط القيود في SlimeVR (مخروط الكاحل 55°، مخروط الركبة 65°، دون إعادة تقييد الكاحل بعد الحركيات العكسية).

## Tracker manual mounting setup
onboarding-manual_mounting = التركيب اليدوي
onboarding-manual_mounting-description = انقر فوق كل جهاز تعقب وحدد طريقة تركيبها
onboarding-manual_mounting-next = الخطوة التالية
onboarding-manual_mounting-automatic-title = مركّبة تلقائيًا
onboarding-manual_mounting-automatic-description = تم ضبط هذه الأجهزة عبر معايرة التركيب. اختر أحدها لضبط اتجاهه يدويًا.
onboarding-manual_mounting-assign_link-title = جهاز تعقب مفقود؟
onboarding-manual_mounting-assign_link-description = تظهر هنا أجهزة التعقب المعيّنة لجزء من الجسم فقط

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = معايرة التركيب
onboarding-automatic_mounting-description = لكي تعمل أجهزة التعقب الخاصة بك، نحتاج إلى تعيين اتجاه تركيب لها لمواءمتها مع تركيب جهاز التعقب الفعلي.
onboarding-automatic_mounting-manual_mounting = ضبط التركيب يدويًا
onboarding-automatic_mounting-next = الخطوة التالية
onboarding-automatic_mounting-prev_step = الخطوة السابقة
onboarding-automatic_mounting-done-title = تم معايرة دوران التركيب
onboarding-automatic_mounting-done-description = اكتملت معايرة التركيب!
onboarding-automatic_mounting-done-restart = العودة إلى البداية
onboarding-automatic_mounting-mounting_reset-title = إعادة تعيين التركيب
onboarding-automatic_mounting-mounting_reset-step-0 = 1. اتخذ وضعية القرفصاء مثل "التزلج" مع ثني ساقيك وإمالة الجزء العلوي من جسمك للأمام{ $feet ->
    [tiptoe] ، مع الوقوف على أطراف أصابع قدميك
    *[flat] { "" }
    }. { $arms ->
    [forward] مدّ ذراعيك بشكل مستقيم أمامك.
    [tpose_up] مدّ ذراعيك إلى الجانبين بزاوية 90 درجة.
    [tpose_down] اترك ذراعيك تتدليان إلى جانبيك.
    *[back] أبقِ ذراعيك مثنيتين.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. اضغط على زر "إعادة تعيين التركيب" وانتظر لمدة 3 ثوان قبل إعادة تعيين دوران تركيب أجهزة التعقب.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. قف على أطراف أصابع قدميك مع توجيه كلتا القدمين للأمام. أو يمكنك القيام بذلك أثناء الجلوس على كرسي.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. اضغط على زر "معايرة القدمين" وانتظر 3 ثوانٍ قبل إعادة تعيين اتجاهات تركيب أجهزة التعقب.
onboarding-automatic_mounting-preparation-title = التحضير
onboarding-automatic_mounting-preparation-v2-step-0 = 1. اضغط على زر "إعادة تعيين كاملة".
onboarding-automatic_mounting-preparation-v2-step-1 = 2. قف منتصبًا مع وضع ذراعيك إلى جانبيك. تأكد من النظر إلى الأمام.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. حافظ على هذه الوضعية حتى ينتهي مؤقت الـ 3 ثوانٍ.
onboarding-automatic_mounting-preparation-v2-done = يبدو أنك أجريت إعادة تعيين كاملة بالفعل مؤخرًا!
onboarding-automatic_mounting-preparation-example-front = قف منتصبًا، مع إبقاء الساقين متوازيتين والذراعين إلى جانبيك، وانظر للأمام.
onboarding-automatic_mounting-preparation-example-side = من الجانب، حافظ على استقامة جسمك ولا تمِل.
onboarding-automatic_mounting-preparation-example-wrong = لا تباعد بين ساقيك أو ذراعيك.
onboarding-automatic_mounting-return-home = تم

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = العودة إلى النسب المتدرجة
onboarding-manual_proportions-fine_tuning_button = ضبط النسب تلقائيا
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = يرجى توصيل سماعة رأس VR لاستخدام الضبط الدقيق التلقائي
onboarding-manual_proportions-arms_from_controllers = ضبط طول الذراع من وحدات التحكم
onboarding-manual_proportions-arms_from_controllers-tip = مد ذراعيك بشكل مستقيم أثناء إمساك وحدات التحكم قبل انتهاء العد التنازلي لضبط طول العضد والساعد.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = وصّل نظارة الواقع الافتراضي ووحدة تحكم متتبعة واحدة على الأقل لقياس طول الذراع.
onboarding-manual_proportions-export = تصدير النسب
onboarding-manual_proportions-import = استيراد النسب
onboarding-manual_proportions-normal_increment = تعديل عادي
onboarding-manual_proportions-precise_increment = تعديل دقيق
onboarding-manual_proportions-grouped_proportions = النسب المجمّعة
onboarding-manual_proportions-all_proportions = جميع النسب
onboarding-manual_proportions-estimated_height = طول المستخدم المقدّر

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = العودة إلى برنامج تعليم إعادة التعيين
onboarding-automatic_proportions-title = قياس جسمك
onboarding-automatic_proportions-description = لكي تعمل أجهزة التعقب الخاصة بك، نحتاج إلى معرفة أطوال عظامك. ستقيس هذه المعايرة القصيرة ذلك نيابةً عنك.
onboarding-automatic_proportions-prev_step = الخطوة السابقة
onboarding-automatic_proportions-put_trackers_on-title = ارتدي أجهزة التعقب
onboarding-automatic_proportions-put_trackers_on-description = لمعايرة نسب جسمك ، سنستخدم أجهزة التعقب التي قمت بتعيينها. ضع جميع أجهزة التعقب، يمكنك معرفة أين تم تعيينه في المستند على اليمين.
onboarding-automatic_proportions-put_trackers_on-next = ارتديت جميع أجهزة التعقب.
onboarding-automatic_proportions-requirements-title = المتطلبات

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = لديك على الأقل ما يكفي من أجهزة التعقب لتتبع قدميك (5 أجهزة تعقب عمومًا).
    ترتدي أجهزة التعقب ونظارة الواقع الافتراضي وهما قيد التشغيل.
    أجهزة التعقب ونظارة الواقع الافتراضي متصلة بخادم { -app-name } وتعمل بشكل صحيح (مثلًا: دون تقطّع أو انقطاع في الاتصال، إلخ).
    ترسل نظارة الواقع الافتراضي بيانات الموضع إلى خادم { -app-name } (وهذا يعني عمومًا تشغيل SteamVR وتوصيله بـ { -app-name } باستخدام تعريف SteamVR الخاص بـ SlimeVR).
    يعمل التتبع لديك ويمثل حركاتك بدقة (مثلًا: أجريت إعادة تعيين كاملة وتتحرك الأجهزة في الاتجاه الصحيح عند الركل أو الانحناء أو الجلوس، إلخ).
onboarding-automatic_proportions-requirements-next = لقد قرأت المتطلبات
onboarding-automatic_proportions-start_recording-title = استعد للتحرك
onboarding-automatic_proportions-start_recording-description = سنقوم الآن بتسجيل بعض الوضعيات والحركات المحددة. ستتم مطالبتك بذلك في الشاشة التالية. كن مستعدا للبدء عند الضغط على الزر!
onboarding-automatic_proportions-start_recording-next = بدء التسجيل
onboarding-automatic_proportions-recording-title = تسجيل
onboarding-automatic_proportions-recording-description-p0 = جاري التسجيل...
onboarding-automatic_proportions-recording-description-p1 = قم بالحركات الموضحة أدناه:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = قف بشكل مستقيم، لف رأسك بشكل دائري.
    اثنِ ظهرك للأمام و قرفص. أثناء الجلوس ، انظر إلى يسارك ، ثم إلى يمينك.
    قم بتدوير الجزء العلوي من جسمك إلى اليسار (عكس اتجاه عقارب الساعة) ، ثم انزل نحو الأرض.
    قم بتدوير الجزء العلوي من جسمك إلى اليمين (في اتجاه عقارب الساعة) ، ثم انزل نحو الأرض.
    قم بتدوير وركيك في حركة دائرية كما لو كنت تستخدم طوق هولا هوب.
    إذا كان هناك وقت متبقي على التسجيل ، فيمكنك تكرار هذه الخطوات حتى تنتهي.
onboarding-automatic_proportions-recording-processing = معالجة النتيجة

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [zero] { $time } ثانية متبقية
    [one] { $time } ثانية متبقية
    [two] ثانيتين متبقية
    [few] { $time } ثوان متبقية
    [many] { $time } ثوان متبقية
    *[other] { $time } ثوان متبقية
    }
onboarding-automatic_proportions-verify_results-title = تحقق من النتائج
onboarding-automatic_proportions-verify_results-description = تحقق من النتائج أدناه ، هل تبدو صحيحة؟
onboarding-automatic_proportions-verify_results-results = تسجيل النتائج
onboarding-automatic_proportions-verify_results-processing = معالجة النتيجة
onboarding-automatic_proportions-verify_results-redo = إعادة التسجيل
onboarding-automatic_proportions-verify_results-confirm = تبدو صحيحة
onboarding-automatic_proportions-done-title = تم قياس الجسم و حفظه.
onboarding-automatic_proportions-done-description = اكتملت معايرة نسب جسمك!
onboarding-automatic_proportions-error_modal-v2 = <b>تحذير:</b> حدث خطأ أثناء تقدير النسب!
    من المحتمل أن تكون هذه مشكلة معايرة التركيب. تأكد من أن التعقب يعمل بشكل صحيح قبل المحاولة مرة أخرى.
    يرجى <docs>التحقق من التعليمات</docs> أو الانضمام إلى <discord>Discord</discord> للحصول على المساعدة ^_^
onboarding-automatic_proportions-error_modal-confirm = مفهوم!
onboarding-automatic_proportions-smol_warning = الارتفاع الذي تم تكوينه هو { $height } و هو أصغر من الحد الأدنى للارتفاع المقبول البالغ { $minHeight }.
    <b>يرجى إعادة القياسات والتأكد من صحتها.</b>
onboarding-automatic_proportions-smol_warning-cancel = الرجوع

## User height calibration
onboarding-user_height-title = ما هو طولك؟
onboarding-user_height-need_head_tracker = تتطلب المعايرة نظارة واقع افتراضي ووحدات تحكم تدعم التتبع الموضعي.
onboarding-user_height-calculate = احسب طولي تلقائيًا
onboarding-user_height-error_bounds = القيمة المدخلة مرتفعة جدًا أو منخفضة جدًا
onboarding-user_height-error_format = تنسيق الإدخال غير صحيح
onboarding-user_height-next_step = حفظ ومتابعة
onboarding-user_height-manual-proportions = النسب اليدوية
onboarding-user_height-calibration-title = تقدم المعايرة
onboarding-user_height-calibration-RECORDING_FLOOR = ضع وحدة تحكم واحدة على الأرض لنصف ثانية. انتظر إشارة الوقوف.
onboarding-user_height-calibration-WAITING_FOR_RISE = انهض ببطء ثم انظر أمامك مباشرةً.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = عد إلى الوقوف وانظر للأمام
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = تأكد من استواء رأسك
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = لا تنظر إلى الأرض
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = لا تنظر للأعلى كثيرًا
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = وحدة التحكم موجّهة إلى الأعلى. ضعها بشكل مسطّح على الأرض أو أسند طرفها إلى الأرض.
onboarding-user_height-calibration-RECORDING_HEIGHT = قف منتصبًا واثبت لثانية واحدة.
onboarding-user_height-calibration-DONE = تم بنجاح!
onboarding-user_height-calibration-ERROR_TIMEOUT = انتهت مهلة القياس. تحقّق من مستوى الأرضية في الواقع الافتراضي ومن تتبّع النظارة ووحدة التحكم، ثم حاول مرة أخرى.
onboarding-user_height-calibration-ERROR_TOO_HIGH = طول المستخدم المكتشف مرتفع جدًا، حاول مرة أخرى.
onboarding-user_height-calibration-ERROR_TOO_SMALL = طول المستخدم المكتشف منخفض جدًا. تأكد من الوقوف باستقامة والنظر للأمام في نهاية المعايرة.
onboarding-user_height-calibration-error = فشلت المعايرة
onboarding-user_height-manual-tip = أثناء تعديل طولك، جرّب وضعيات مختلفة وتحقق من مدى تطابق الهيكل العظمي مع جسمك.
onboarding-user_height-reset-warning = <b>تحذير:</b> سيؤدي هذا إلى إعادة تعيين نسب جسمك لتستند إلى طولك.
    هل أنت متأكد من رغبتك في فعل ذلك؟

## Home
home-settings = إعدادات الصفحة الرئيسية
home-settings-close = أغلق
home-connection_group-wifi = أجهزة تعقب Wi-Fi
home-connection_group-driver = أجهزة الواقع الافتراضي
home-connection_group-vmc = أجهزة تعقب VMC
home-connection_group-vrc = أجهزة تعقب VRChat OSC
home-new_trackers-count =
    { $count ->
    [zero] { $count } أجهزة تعقب جديدة
    [one] { $count } جهاز تعقب جديد
    [two] جهازا تعقب جديدان ({ $count })
    [few] { $count } أجهزة تعقب جديدة
    [many] { $count } جهاز تعقب جديد
    *[other] { $count } جهاز تعقب جديد
    }
home-new_trackers-pill = { $count } جديد
home-new_trackers-add = إضافة
home-new_trackers-add_all = إضافة الكل
home-new_trackers-adding = جارٍ الاتصال…
home-new_trackers-ignore = تجاهل حتى إعادة تشغيل { -app-name }
home-new_trackers-official_board = جهاز تعقب SlimeVR
home-no_trackers-title = لا توجد أجهزة تعقب متصلة
home-no_trackers-description = وصّل جهاز تعقب أو شغّل أجهزتك الحالية للبدء
home-no_trackers-connect = ربط أجهزة التعقب
home-no_trackers-guide = عرض دليل الإعداد

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = بيانات القياس المباشرة
tracker-connection-dongle_settings = إعدادات المستقبل
tracker-connection-collapse = طي المجموعة
tracker-connection-expand = توسيع المجموعة

## Trackers Still On notification
trackers_still_on-modal-title = أجهزة التعقب لا تزال قيد التشغيل
trackers_still_on-modal-description = لا يزال واحد أو أكثر من أجهزة التعقب قيد التشغيل.
    هل مازلت تريد الخروج من { -app-name }؟
trackers_still_on-modal-confirm = الخروج من { -app-name }
trackers_still_on-modal-cancel = انتظر...

## Firmware tool globals
firmware_tool-next_step = الخطوة التالية
firmware_tool-previous_step = الخطوة السابقة
firmware_tool-ok = تبدو جيدة
firmware_tool-retry = اعادة المحاولة
firmware_tool-select_all = تحديد جميع أجهزة التعقب
firmware_tool-loading = تحميل...

## Firmware tool Steps
firmware_tool = أداة البرامج الثابتة DIY
firmware_tool-description = يسمح لك بتكوين و لتحديث أجهزة التعقب DIY الخاصة بك
firmware_tool-not_available = عفوا ، أداة البرامج الثابتة غير متوفرة في الوقت الحالي. عد لاحقا!
firmware_tool-not_compatible = أداة البرنامج الثابت غير متوافقة مع هذا الإصدار من الخادم. يرجى تحديث الخادم الخاص بك!
firmware_tool-select_source = اختر البرنامج الثابت للتفليش
firmware_tool-select_source-description = اختر البرنامج الثابت الذي تريد تفليشه على لوحتك
firmware_tool-select_source-error = تعذر تحميل المصادر
firmware_tool-select_source-board_type = نوع اللوحة
firmware_tool-select_source-firmware = مصدر البرنامج الثابت
firmware_tool-select_source-version = إصدار البرنامج الثابت
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = تطويري
firmware_tool-select_source-latest = الأحدث
firmware_tool-select_source-prerelease = ما قبل الإصدار
firmware_tool-select_source-not_selected = لم يتم تحديد مصدر
firmware_tool-select_source-no_boards = لا توجد لوحات متاحة لهذا المصدر
firmware_tool-select_source-no_versions = لا توجد إصدارات متاحة لهذا المصدر
firmware_tool-board_defaults = تهيئة لوحتك
firmware_tool-board_defaults-description = اضبط المنافذ (pins) أو الإعدادات المتعلقة بعتادك
firmware_tool-board_defaults-add = إضافة

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = إزالة
firmware_tool-board_defaults-reset = إعادة التعيين إلى الافتراضي
firmware_tool-board_defaults-error-required = حقل مطلوب
firmware_tool-board_defaults-error-format = تنسيق غير صالح
firmware_tool-board_defaults-error-format-number = ليس رقمًا
firmware_tool-flash_method_step = طريقة التثبيت
firmware_tool-flash_method_step-description = الرجاء حدد طريقة التثبيت التي تريد استخدامها
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = استخدم التحديث اللاسلكي (OTA). سيستخدم جهاز التعقب شبكة Wi-Fi لتحديث برنامجه الثابت. يعمل فقط مع أجهزة التعقب التي تم إعدادها مسبقًا.
firmware_tool-flash_method_step-ota-info = نستخدم بيانات اعتماد Wi-Fi الخاصة بك لتفليش جهاز التعقب والتأكد من أن كل شيء يعمل بشكل صحيح.
    <b>نحن لا نحفظ بيانات اعتماد Wi-Fi الخاصة بك!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = استخدم كابل USB لتحديث جهاز التعقب الخاص بك.
firmware_tool-flashbtn_step = اضغط على زر التمهيد
firmware_tool-flashbtn_step-description = قبل الانتقال إل الخطوة التالية، هناك بعض الأشياء التي عليك القيام بها
firmware_tool-flashbtn_step-board_SLIMEVR = أوقف تشغيل جهاز التعقب، قم بإزالة العلبة (إن وجدت)، وقم بتوصيل كابل USB بهذا الكمبيوتر ، ثم قم بإحدى الخطوات التالية وفقا لمراجعة لوحة SlimeVR:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = شغّل جهاز التعقب أثناء توصيل نقطة التلامس المستطيلة الثانية المسماة FLASH من الحافة في الجانب العلوي للوحة بالغطاء المعدني للمتحكم الدقيق. يجب أن يومض مصباح LED الخاص بجهاز التعقب ومضة قصيرة.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = شغّل جهاز التعقب أثناء توصيل نقطة التلامس الدائرية المسماة FLASH في الجانب العلوي للوحة بالغطاء المعدني للمتحكم الدقيق. يجب أن يومض مصباح LED الخاص بجهاز التعقب ومضة قصيرة.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = شغّل جهاز التعقب أثناء الضغط على زر FLASH في الجانب العلوي للوحة. يجب أن يومض مصباح LED الخاص بجهاز التعقب ومضة قصيرة.
firmware_tool-flashbtn_step-board_OTHER = قبل التفليش، ستحتاج على الأرجح إلى وضع جهاز التعقب في وضع محمّل الإقلاع (bootloader).
    في معظم الأحيان، يعني هذا الضغط على زر الإقلاع (boot) على اللوحة قبل بدء عملية التفليش.
    إذا انتهت مهلة عملية التفليش في البداية، فهذا يعني غالبًا أن جهاز التعقب لم يكن في وضع محمّل الإقلاع.
    راجع تعليمات التفليش الخاصة بلوحتك لمعرفة كيفية الدخول إلى وضع محمّل الإقلاع.
firmware_tool-flash_method_ota-title = التفليش عبر Wi-Fi
firmware_tool-flash_method_ota-devices = أجهزة OTA المكتشفة:
firmware_tool-flash_method_ota-no_devices = لا توجد لوحات يمكن تحديثها عبر OTA، تأكد من اختيار نوع اللوحة الصحيح
firmware_tool-flash_method_serial-title = التفليش عبر USB
firmware_tool-flash_method_serial-wifi = بيانات اعتماد Wi-Fi:
firmware_tool-flash_method_serial-devices-label = الأجهزة التسلسلية المكتشفة:
firmware_tool-flash_method_serial-devices-placeholder = اختر جهازًا تسلسليًا
firmware_tool-flash_method_serial-unknown_device = { $name } (غير معروف)
firmware_tool-flash_method_serial-no_devices = لم يتم اكتشاف أي أجهزة تسلسلية متوافقة، تأكد من توصيل جهاز التعقب
firmware_tool-build_step = جارٍ البناء
firmware_tool-build_step-description = جارٍ بناء البرنامج الثابت، يرجى الانتظار
firmware_tool-flashing_step = جارٍ التفليش
firmware_tool-flashing_step-description = يجري تفليش أجهزة التعقب الخاصة بك، يرجى اتباع التعليمات على الشاشة
firmware_tool-flashing_step-warning-v2 = لا تفصل جهاز التعقب أو تغلقه أثناء عملية الرفع ما لم يُطلب منك ذلك، فقد يؤدي ذلك إلى تعطل لوحتك عن العمل
firmware_tool-flashing_step-flash_more = تفليش المزيد من أجهزة التعقب
firmware_tool-flashing_step-exit = خروج

## firmware tool build status
firmware_tool-build-QUEUED = في انتظار البناء...
firmware_tool-build-CREATING_BUILD_FOLDER = جارٍ إنشاء مجلد البناء
firmware_tool-build-DOWNLOADING_SOURCE = جارٍ تنزيل الشيفرة المصدرية
firmware_tool-build-EXTRACTING_SOURCE = جارٍ استخراج الشيفرة المصدرية
firmware_tool-build-BUILDING = جارٍ بناء البرنامج الثابت
firmware_tool-build-SAVING = جارٍ حفظ البناء
firmware_tool-build-DONE = اكتمل البناء
firmware_tool-build-ERROR = تعذر بناء البرنامج الثابت

## Firmware update status
firmware_update-status-DOWNLOADING = جارٍ تنزيل البرنامج الثابت
firmware_update-status-NEED_MANUAL_REBOOT-v2 = يرجى إيقاف تشغيل جهاز التعقب ثم إعادة تشغيله
firmware_update-status-AUTHENTICATING = جارٍ المصادقة مع المتحكم الدقيق (MCU)
firmware_update-status-UPLOADING = جارٍ رفع البرنامج الثابت
firmware_update-status-SYNCING_WITH_MCU = جارٍ المزامنة مع المتحكم الدقيق (MCU)
firmware_update-status-REBOOTING = جارٍ تطبيق التحديث
firmware_update-status-PROVISIONING = جارٍ ضبط بيانات اعتماد Wi-Fi
firmware_update-status-DONE = اكتمل التحديث!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = تعذر العثور على الجهاز
firmware_update-status-ERROR_TIMEOUT = انتهت مهلة عملية التحديث
firmware_update-status-ERROR_DOWNLOAD_FAILED = تعذر تنزيل البرنامج الثابت
firmware_update-status-ERROR_AUTHENTICATION_FAILED = تعذرت المصادقة مع المتحكم الدقيق (MCU)
firmware_update-status-ERROR_UPLOAD_FAILED = تعذر رفع البرنامج الثابت
firmware_update-status-ERROR_PROVISIONING_FAILED = تعذر ضبط بيانات اعتماد Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = طريقة التحديث غير مدعومة
firmware_update-status-ERROR_UNKNOWN = خطأ غير معروف

## Dedicated Firmware Update Page
firmware_update-title = تحديث البرنامج الثابت
firmware_update-devices = الأجهزة المتاحة
firmware_update-devices-description = يُرجى تحديد المتتبّعات التي تريد تحديثها إلى أحدث إصدار من البرنامج الثابت لـ SlimeVR.
firmware_update-no_devices = يُرجى التأكد من أن المتتبّعات التي تريد تحديثها قيد التشغيل ومتصلة بشبكة Wi-Fi!
firmware_update-changelog-title = التحديث إلى {$version}
firmware_update-looking_for_devices = جارٍ البحث عن أجهزة لتحديثها...
firmware_update-retry = اعادة المحاولة
firmware_update-update = تحديث المتتبّعات المحددة
firmware_update-exit = خروج

## Tray Menu
tray_menu-show = عرض
tray_menu-hide = إخفاء
tray_menu-quit = انهاء

## First exit modal
tray_or_exit_modal-title = ماذا يجب أن يفعل زر الإغلاق؟

# Multiline text
tray_or_exit_modal-description = يتيح لك ذلك اختيار ما إذا كنت تريد الخروج من الخادم أو تصغيره إلى علبة النظام عند الضغط على زر الإغلاق.

    يمكنك تغيير هذا لاحقا في إعدادات الواجهة!
tray_or_exit_modal-radio-exit = الخروج عند الإغلاق
tray_or_exit_modal-radio-tray = تصغير إلى علبة النظام
tray_or_exit_modal-submit = احفظ
tray_or_exit_modal-cancel = إلغاء

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = تحذيرات إعدادات VRChat
vrc_config-page-desc = تعرض هذه الصفحة حالة إعدادات VRChat لديك وتوضّح الإعدادات غير المتوافقة مع { -app-name }. يُوصى بشدة بمعالجة أي تحذيرات تظهر هنا للحصول على أفضل تجربة استخدام مع { -app-name }.
vrc_config-page-help = ألا يمكنك العثور على الإعدادات؟
vrc_config-page-help-desc = اطّلع على <a>الوثائق الخاصة بهذا الموضوع!</a>
vrc_config-page-big_menu = التتبّع وIK (القائمة الكبيرة)
vrc_config-page-big_menu-desc = الإعدادات المتعلقة بـ IK في قائمة الإعدادات الكبيرة
vrc_config-page-wrist_menu = التتبّع وIK (قائمة المعصم)
vrc_config-page-wrist_menu-desc = الإعدادات المتعلقة بـ IK في قائمة الإعدادات الصغيرة (قائمة المعصم)
vrc_config-on = تشغيل
vrc_config-off = إيقاف
vrc_config-setting_name = اسم إعداد VRChat
vrc_config-recommended_value = القيمة الموصى بها
vrc_config-current_value = القيمة الحالية
vrc_config-mute = كتم التحذير
vrc_config-mute-btn = كتم
vrc_config-unmute-btn = إلغاء الكتم
vrc_config-legacy_mode = استخدام حلّ IK القديم
vrc_config-disable_shoulder_tracking = تعطيل تتبّع الكتفين
vrc_config-tracker_model = نموذج متتبّع FBT
vrc_config-avatar_measurement_type = قياس الشخصية الافتراضية
vrc_config-calibration_visuals = عرض مرئيات المعايرة
vrc_config-user_height = الطول الحقيقي للمستخدم
vrc_config-spine_mode = وضع العمود الفقري في FBT
vrc_config-spine_mode-UNKNOWN = مجهول
vrc_config-spine_mode-LOCK_HIP = تثبيت الورك
vrc_config-spine_mode-LOCK_HEAD = تثبيت الرأس
vrc_config-spine_mode-LOCK_BOTH = تثبيت كليهما
vrc_config-tracker_model-UNKNOWN = مجهول
vrc_config-tracker_model-AXIS = محاور
vrc_config-tracker_model-BOX = مكعّب
vrc_config-tracker_model-SPHERE = كرة
vrc_config-tracker_model-SYSTEM = النظام
vrc_config-avatar_measurement_type-UNKNOWN = مجهول
vrc_config-avatar_measurement_type-HEIGHT = الطول
vrc_config-avatar_measurement_type-ARM_SPAN = امتداد الذراعين

## Error collection consent modal
error_collection_modal-title = هل يمكننا جمع تقارير الأخطاء؟
error_collection_modal-subtitle = تساعدنا مشاركة الأخطاء في اكتشاف المشكلات وإصلاحها بشكل أسرع.
error_collection_modal-change_later = يمكنك تغيير هذا الإعداد لاحقًا في قسم السلوك بصفحة الإعدادات.
error_collection_modal-confirm = أوافق
error_collection_modal-cancel = لا أريد ذلك

## Crash screen
crash_screen-title = حدث خطأ ما
crash_screen-description = تعطّلت الواجهة. عادةً ما يُصلح إعادة التحميل المشكلة. إذا أبلغت عن هذه المشكلة، فأرفق معرّف الخطأ أدناه.
crash_screen-event_id = معرّف الخطأ: { $id }
crash_screen-copy = نسخ معرّف الخطأ
crash_screen-reload = إعادة التحميل

## Tracking checklist section
tracking_checklist = قائمة تحقّق التتبّع
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = إعدادات قائمة تحقّق التتبّع
tracking_checklist-settings-close = أغلق

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = طيّ قائمة التحقّق
tracking_checklist-expand = توسيع قائمة التحقّق
tracking_checklist-status-incomplete = التحضير غير مكتمل
tracking_checklist-status-partial =
    { $count ->
    [zero] ليس لديك أي تحذيرات!
    [one] لديك تحذير واحد!
    [two] لديك تحذيران!
    [few] لديك { $count } تحذيرات!
    [many] لديك { $count } تحذيرًا!
    *[other] لديك { $count } تحذير!
    }
tracking_checklist-status-complete = أنت مستعد لاستخدام { -app-name }!
tracking_checklist-MOUNTING_METHOD = اختر طريقة معايرة التثبيت
tracking_checklist-MOUNTING_METHOD-desc = اختر كيفية معايرة متتبّعاتك وفق طريقة تثبيتها على جسمك.
tracking_checklist-MOUNTING_METHOD-settings_desc = يظهر عندما لم تختر طريقة لمعايرة التثبيت بعد.
tracking_checklist-MOUNTING_CALIBRATION = إجراء معايرة التثبيت
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = يظهر عندما تحتاج متتبّعاتك إلى معايرة التثبيت.
tracking_checklist-FEET_MOUNTING_CALIBRATION = إجراء معايرة تثبيت القدمين
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = يظهر عندما تحتاج متتبّعات القدمين إلى معايرة التثبيت.
tracking_checklist-FULL_RESET = إجراء إعادة ضبط كاملة
tracking_checklist-FULL_RESET-desc = تحتاج بعض المتتبّعات إلى إعادة ضبط.
tracking_checklist-FULL_RESET-settings_desc = يظهر عندما تحتاج بعض متتبّعاتك إلى إعادة ضبط كاملة.
tracking_checklist-STEAMVR_DISCONNECTED = الاتصال بـ SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = إن SteamVR لا يعمل، أو أنك لم تصل نظارة الواقع الافتراضي بـ SteamVR بعد.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = يظهر عندما لا يكون SteamVR قيد التشغيل أو عندما لا يتم تحميل برنامج تشغيل SlimeVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = تم حظر برنامج التشغيل بواسطة SteamVR بسبب تعطّل سابق في SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = برنامج التشغيل معطّل في إعدادات SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = برنامج التشغيل غير مثبّت.
tracking_checklist-STEAMVR_DISCONNECTED-open = تشغيل SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = تمكين برنامج التشغيل
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = تم تفعيل برنامج التشغيل. شغّل SteamVR يدويًا أو أعد تشغيله إذا كان قيد التشغيل.
tracking_checklist-STEAMVR_HANDS_ENABLED = متتبّعات اليدين مفعّلة
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = لقد فعّلت متتبّعات اليدين الافتراضية في SteamVR. سيؤدي ذلك إلى تعطّل إدخالات الأزرار في SteamVR وفي الألعاب.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = يظهر عندما يتم توجيه يديك إلى SteamVR/Monado بطريقة تحل محل إدخال وحدات التحكّم الحقيقية.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = تعطيلها
tracking_checklist-STEAMVR_OSC_TRACKERS = تحقّق من مخرجات SteamVR وOSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = برنامج تشغيل SteamVR متصل. إذا كنت تستخدم أجهزة تتبّع SteamVR فقط، فعطّل أجهزة تتبّع OSC لتجنّب ظهور كل جهاز مرتين في VRChat.
tracking_checklist-STANDABLE_INSTALLED = Standable مثبّت
tracking_checklist-STANDABLE_INSTALLED-desc = كثيرًا ما يتسبب Standable في مشكلات بالتتبّع عند استخدامه مع { -app-name }. ينبغي إلغاء تثبيت Standable بالكامل في Steam لضمان عدم حدوث أي مشكلات.
    يجب إغلاق SteamVR قبل إلغاء تثبيت Standable في Steam.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = يظهر عندما يكون Standable مثبّتًا، لأنه غالبًا ما يتسبب في مشكلات تتبّع مع { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = عاير متتبّعاتك
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = لم تقم بمعايرة المتتبّعات. يُرجى ترك متتبّعاتك (المميّزة باللون الأصفر) ساكنةً على سطح مستقر لبضع ثوانٍ.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = يظهر عندما لا تزال متتبّعاتك بحاجة إلى الثبات على سطح مستقر لإجراء المعايرة.
tracking_checklist-TRACKER_ERROR = متتبّعات بها أخطاء
tracking_checklist-TRACKER_ERROR-desc = تواجه بعض متتبّعاتك خطأً. يُرجى إعادة تشغيل المتتبّعات المميّزة باللون الأصفر.
tracking_checklist-TRACKER_ERROR-settings_desc = يظهر عندما يبلّغ أحد المتتبّعات عن خطأ ويحتاج إلى إعادة تشغيل.
tracking_checklist-VRCHAT_SETTINGS = ضبط إعدادات VRChat
tracking_checklist-VRCHAT_SETTINGS-desc = لديك إعدادات VRChat مضبوطة بشكل غير صحيح! قد يؤثر ذلك سلبًا على جودة التتبّع.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = يظهر عندما قد تضرّ إعدادات VRChat بجودة التتبّع لديك.
tracking_checklist-VRCHAT_SETTINGS-open = الانتقال إلى تحذيرات VRChat
tracking_checklist-UNASSIGNED_HMD = نظارة الواقع الافتراضي غير مُعيَّنة للرأس
tracking_checklist-UNASSIGNED_HMD-desc = ينبغي تعيين نظارة الواقع الافتراضي كمتتبّع للرأس.
tracking_checklist-UNASSIGNED_HMD-settings_desc = يظهر عندما لا تكون نظارة الواقع الافتراضي مُعيَّنة للرأس.
tracking_checklist-NETWORK_PROFILE_PUBLIC = تغيير ملف تعريف الشبكة
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] ملف تعريف الشبكة لديك مضبوط حاليًا على «عام» ({ $adapters }).
    لا يُنصح بذلك لكي يعمل { -app-name } بشكل صحيح.
    <PublicFixLink>اطّلع على كيفية إصلاح ذلك هنا.</PublicFixLink>
    *[other] بعض محولات الشبكة لديك مضبوطة على «عام»:
    { $adapters }
    لا يُنصح بذلك لكي يعمل { -app-name } بشكل صحيح.
    <PublicFixLink>اطّلع على كيفية إصلاح ذلك هنا.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = فتح لوحة التحكّم
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = يظهر عندما يكون أحد محوّلات الشبكة مضبوطًا على عام، مما قد يمنع المتتبّعات من الاتصال.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = إعداد المعايرة المستمرة
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = فعّل المعايرة المستمرة لتقليل انجراف الانعراج في وحدات IMU سداسية المحاور
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = يظهر عندما لا تكون المعايرة المستمرة مفعّلة.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = فتح إعدادات المعايرة المستمرة
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = تفعيل بيانات تتبّع OSC في VRChat
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = تطبيق VRChat متصل، لكنه لا يُرسل بيانات تتبّع الرأس واليدين. شغّل خيار بيانات تتبّع OSC في إعدادات VRChat. <OscTrackingLink>اطّلع على كيفية تفعيله.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = يظهر عندما يكون VRChat متصلًا ولكنه لا يُرسل بيانات تتبّع الرأس واليدين.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = الانتقال إلى إعدادات OSC في VRChat
tracking_checklist-ignore = تجاهل
preview-recenter_mocap = إعادة توسيط وضع التقاط الحركة
preview-disable_render = تعطيل التصيير
preview-disabled_render = التصيير معطّل
preview-render_mode = تغيير وضع التصيير
preview-reset_camera = إعادة ضبط الكاميرا
preview-tracking = معاينة التتبّع ثلاثي الأبعاد
preview-camera_controls = استخدم الأسهم لتدوير العرض، واضغط على Shift مع الأسهم لتحريكه. استخدم مفتاحي الجمع والطرح للتكبير والتصغير. اضغط على Home لإعادة ضبط الكاميرا.
toolbar-mounting_calibration = معايرة التركيب
toolbar-mounting_calibration-pick_method = اختر طريقة التثبيت
toolbar-mounting_calibration-default = الجسم
toolbar-mounting_calibration-feet = القدمين
toolbar-mounting_calibration-toes = أصابع القدم
toolbar-mounting_calibration-fingers = الأصابع
toolbar-drift_reset = إعادة ضبط الانحراف
toolbar-assigned_trackers =
    { $count ->
    [zero] لا توجد متتبّعات مُعيَّنة
    [one] متتبّع واحد مُعيَّن
    [two] متتبّعان مُعيَّنان
    [few] { $count } متتبّعات مُعيَّنة
    [many] { $count } متتبّعًا مُعيَّنًا
    *[other] { $count } متتبّع مُعيَّن
    }
toolbar-unassigned_trackers =
    { $count ->
    [zero] لا توجد متتبّعات غير مُعيَّنة
    [one] متتبّع واحد غير مُعيَّن
    [two] متتبّعان غير مُعيَّنَين
    [few] { $count } متتبّعات غير مُعيَّنة
    [many] { $count } متتبّعًا غير مُعيَّن
    *[other] { $count } متتبّع غير مُعيَّن
    }

## Native app
titlebar-restore = استعادة النافذة
navbar-checklist = قائمة التحقّق
navbar-more = المزيد
navbar-vr_mode = وضع الواقع الافتراضي
sidebar-skeleton = هيكل عظمي ثلاثي الأبعاد
sidebar-skeleton-unavailable = معاينة الهيكل العظمي غير متاحة
sidebar-resize = تغيير حجم اللوحة اليمنى
settings-sidebar-resize = تغيير حجم قائمة الإعدادات
proportions-preview-resize = تغيير حجم المعاينة ثلاثية الأبعاد
sidebar-hide = إخفاء اللوحة اليمنى
sidebar-show = إظهار اللوحة اليمنى
bvh-save_path = مسار ملف BVH
home-connection_group-hid = متتبّعات HID
home-connection_group-dongle = وحدة الاستقبال #{ $id }
home-no_assigned_trackers-title = لا توجد متتبّعات مُعيَّنة
home-no_assigned_trackers-description = عيّن متتبّعاتك لعرضها في هذه القائمة.
tracker-table-column-signal = زمن الاستجابة / RSSI
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = لا توجد قياسات لاسلكية حديثة
tracker-continuous_calibration-locked = المعايرة المستمرة مقفلة
tracking_checklist-FIRMWARE_UPDATE = تحديث البرنامج الثابت للمتتبّع

## Native settings
settings-section-select = قسم الإعدادات
settings-host-feature_unavailable = { $feature } غير متاح على هذا المضيف.
settings-host-service_unavailable = لا يوفّر هذا المضيف خدمة إعدادات.
settings-profiles-active_badge = نشط
settings-profiles-no_active = لا يوجد ملف شخصي نشط
settings-interface-behavior-start_on_boot = التشغيل عند تسجيل الدخول
settings-interface-behavior-performance = الأداء
settings-interface-behavior-fast_mode = الوضع السريع
settings-interface-behavior-fast_mode-description = تحديث الواجهة المباشرة بوتيرة أعلى.
settings-home-trackers = عرض المتتبّعات
settings-home-trackers-assigned = المتتبّعات المُعيَّنة
settings-home-trackers-all = جميع المتتبّعات
settings-keybinds-delay_ms = التأخير (بالملي ثانية)
settings-keybinds-edit = تعديل
settings-keybinds-empty = لا توجد إجراءات اختصار مسجّلة.
settings-keybinds-record = تسجيل اختصار
settings-keybinds-unbound = غير مرتبط
settings-tracking-filtering-description = الموازنة بين تقليل الاهتزاز وتأخير التتبّع.
settings-tracking-position_constraints = الموضع والقيود
settings-trackers-calibration_group = مقياس المغناطيسية والمعايرة
settings-trackers-calibration_mode = وضع المعايرة
settings-trackers-drift_compensation = تعويض الانحراف
settings-value-seconds = { $label } (بالثواني)
settings-resets-delays = مُهل إعادة الضبط
settings-resets-delays-description = الوقت المتاح لاتخاذ الوضعية قبل كل إعادة ضبط.
settings-resets-tap = النقر لإعادة الضبط
settings-resets-tap-description = تفعيل إيماءات إعادة الضبط على المتتبّعات المدعومة.
settings-routing-cell-fixed = ثابت
settings-routing-cell-na = غير متاح
settings-routing-output-driver_short = المشغّل
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = إرسال الرأس
settings-osc-vrchat-send_toes = إرسال أصابع القدم
settings-osc-vrchat-use_oscquery = الاكتشاف عبر OSCQuery
settings-osc-vmc-avatar-pick = اختر شخصية افتراضية (.vrm أو .glb)…
settings-osc-vmc-avatar-clear = مسح الشخصية الافتراضية
settings-osc-vmc-avatar-none = لم يتم تحميل أي شخصية VRM افتراضية
vrc_config-badge-matches = مطابق
vrc_config-badge-muted = مكتوم
vrc_config-badge-review = مراجعة
vrc_config-empty = لا توجد إعدادات لفحصها.
settings-serial-auto = تلقائي
settings-serial-baud = { $baud } بود
settings-serial-connect_tracker = صِل متتبّعًا عبر USB واختر منفذه التسلسلي.
settings-serial-connection_failed = فشل الاتصال التسلسلي
settings-serial-device_disconnected = تم فصل المتتبّع المحدد.
settings-serial-device_info = معلومات الجهاز
settings-serial-factory_reset-confirm = هل تريد إعادة تعيين { $tracker } إلى إعدادات المصنع؟
settings-serial-factory_reset-loss = سيتم مسح بيانات اعتماد Wi-Fi ومعايرة المتتبع.
settings-serial-unavailable = لا يوفر هذا المضيف وحدة تحكم تسلسلية.
settings-serial-waiting_output = بانتظار المخرجات التسلسلية.
settings-logs-level-all = جميع المستويات
settings-logs-level-trace = تتبع
settings-logs-matches_empty = لا توجد إدخالات سجل تطابق المستوى المحدد.
settings-logs-unavailable = بث السجلات غير متاح على هذا المضيف.
settings-config-title = التكوين
settings-config-description = اعرض التكوين الحالي أو افتح المجلد الذي يحتوي على ملفاته.
settings-config-inspect = عرض JSON الخام
settings-config-refresh = تحديث JSON الخام
settings-config-hide = إخفاء JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = إظهار { -app-name }
tray-quit = إنهاء { -app-name }
tray-tooltip = خادم { -app-name }
exit_warning-title = لا تزال المتتبعات متصلة
exit_warning-description =
    { $count ->
    [zero] لا توجد متتبعات متصلة حاليًا. سيؤدي إغلاق { -app-name } إلى إيقاف التتبع.
    [one] متتبع واحد متصل حاليًا. سيؤدي إغلاق { -app-name } إلى إيقاف التتبع.
    [two] متتبعان متصلان حاليًا. سيؤدي إغلاق { -app-name } إلى إيقاف التتبع.
    [few] هناك { $count } متتبعات متصلة حاليًا. سيؤدي إغلاق { -app-name } إلى إيقاف التتبع.
    [many] هناك { $count } متتبعًا متصلًا حاليًا. سيؤدي إغلاق { -app-name } إلى إيقاف التتبع.
    *[other] هناك { $count } متتبع متصل حاليًا. سيؤدي إغلاق { -app-name } إلى إيقاف التتبع.
    }
exit_warning-confirm = الإنهاء على أي حال
exit_warning-minimize = تصغير إلى شريط النظام
exit_warning-cancel = إلغاء
exit_warning-disable = عدم التحذير مرة أخرى عند اتصال المتتبعات
settings-continuous_calibration-unavailable = غير متاح
settings-continuous_calibration-use_pose = استخدام الوضعية
settings-continuous_calibration-reset_pose = إعادة تعيين الوضعية
settings-continuous_calibration-hide_poses = إخفاء خيارات وضعية الراحة
settings-continuous_calibration-loading = جارٍ تحميل إعدادات المعايرة المستمرة…
settings-continuous_calibration-settings_unavailable = إعدادات المعايرة المستمرة غير متاحة.
settings-continuous_calibration-save_error = تعذّر حفظ إعدادات المعايرة المستمرة.
settings-continuous_calibration-debug-report = تقرير تشخيصي
settings-continuous_calibration-debug-copied = تم النسخ
settings-continuous_calibration-debug-copy_requested = تم طلب النسخ
settings-continuous_calibration-debug-copy_failed = تعذّر النسخ. حدد التقرير لنسخه يدويًا.
settings-continuous_calibration-debug-no_corrections = لم يتم الإبلاغ عن أي تصحيحات للمتتبع.
settings-continuous_calibration-recorder-get_into_position = اتخذ الوضعية
settings-continuous_calibration-recorder-cancelled = تم إلغاء تسجيل الوضعية.
settings-continuous_calibration-recorder-unavailable = تسجيل الوضعية غير متاح.
settings-continuous_calibration-recorder-already_running = تسجيل الوضعية قيد التنفيذ بالفعل.
settings-continuous_calibration-recorder-start_error = تعذّر بدء تسجيل الوضعية.
settings-continuous_calibration-recorder-cancel_error = تعذّر إلغاء تسجيل الوضعية.
tracking_checklist-checking = جارٍ فحص إعداد التتبع…
tracking_checklist-status-checking = جارٍ الفحص
tracking_checklist-status-clear = لا يلزم أي إجراء
tracking_checklist-status-required = مطلوب
tracking_checklist-status-blocked = محجوب بسبب خطوة سابقة
tracking_checklist-status-warning = موصى به
tracking_checklist-muted_session = مكتوم لهذه الجلسة
tracking_checklist-muted_permanent = مكتوم دائمًا
tracking_checklist-mute_session = كتم لهذه الجلسة
tracking_checklist-mute_permanent = كتم دائمًا
tracking_checklist-muted_steps = الخطوات المكتومة ({ $count })
tracking_checklist-muted_empty = لا توجد خطوات مكتومة.
tracking_checklist-permanent_unavailable = الكتم الدائم غير متاح. يستمر كتم الجلسة حتى انتهائها.
tracking_checklist-error-open_network = تعذّر فتح إعدادات الشبكة.
tracking_checklist-error-run_action = تعذّر تنفيذ هذا الإجراء.
tracking_checklist-error-save_mute = تعذّر حفظ كتم عنصر قائمة التحقق هذا.
vr_mode-unavailable_count = غير متاح: { $count }
vr_mode-status_summary = ملخص حالة المتتبعات
onboarding-assign_trackers-update_error = تعذّر تحديث تعيينات المتتبعات.
onboarding-assign_trackers-stale = تغيّر المتتبع أو الملف الشخصي النشط. حدد المتتبع مرة أخرى.
onboarding-assign_trackers-replace_title = هل تريد استبدال المتتبع المعيّن لـ { $part }؟
onboarding-assign_trackers-replace_desc = سيتم إلغاء تعيين { $tracker }.
onboarding-assign_trackers-replace_confirm = استبدال المتتبع
onboarding-assign_trackers-changed = تغيّر المتتبع المعيّن. حدد جزء الجسم مرة أخرى.
onboarding-assign_trackers-reset_desc = سيتم إلغاء تعيين جميع المتتبعات المعيّنة.
onboarding-save_error = تعذّر حفظ الإعداد. حاول مرة أخرى.
onboarding-confirm_error = تعذّر فتح تأكيد الإعداد.
onboarding-wifi-unavailable = تهيئة Wi-Fi عبر USB غير متاحة في هذه الجلسة.
onboarding-wifi-generic_error = تعذّر تكوين المتتبع عبر USB.
onboarding-wifi-password_min = أدخل 8 بايت على الأقل، أو اترك كلمة المرور فارغة لشبكة مفتوحة.
calibration-unit-metric = متري (سم)
calibration-unit-imperial = إمبراطوري (قدم، بوصة)
calibration-height-measure_vr = القياس في VR
calibration-height-measured = تم قياس الطول وتطبيقه.
calibration-height-no_progress = تم طلب معايرة الطول. لم يُبلَّغ عن أي تقدم مباشر بعد.
calibration-height-manual = إدخال الطول يدويًا
calibration-height-feet = قدم
calibration-height-inches = بوصة
calibration-height-cm = سنتيمتر
calibration-height-apply = تطبيق الطول
calibration-height-unavailable = تطبيق الطول المُدخل غير متاح في هذه الجلسة.
calibration-height-devices_required = لقياس طولك في الواقع الافتراضي، وصّل نظارة الواقع الافتراضي ووحدة تحكم واحدة على الأقل تدعم تتبّع الموضع.
calibration-height-replace_title = هل تريد استبدال نسب الجسم المخصصة؟
calibration-height-replace_desc = يستبدل التحجيم حسب الطول أطوال العظام المخصصة لديك بنسب تعتمد على الطول.
calibration-height-replace_confirm = استبدال النسب
calibration-height-apply_error = تعذّر تطبيق طولك.
calibration-height-start_error = تعذّر بدء معايرة الطول.
calibration-height-cancel_error = تعذّر إلغاء معايرة الطول.
calibration-height-standing = الطول عند الوقوف
calibration-height-eye = ارتفاع العينين عند الوقوف
calibration-height-estimated = تقديري
calibration-height-manual_source = أُدخل يدويًا
calibration-height-measured_source = قيس في الواقع الافتراضي
calibration-height-unknown = المصدر غير معروف
calibration-height-from_skeleton = من الهيكل
calibration-height-tip = تُحفظ التعديلات تلقائيًا. لا تتغيّر أطوال العظام حتى تعيد ضبط المقياس.
calibration-height-clear = مسح الطول عند الوقوف
calibration-height-save = حفظ القيمة المعروضة
calibration-height-scale_standing = ضبط المقياس حسب الطول عند الوقوف
calibration-height-scale_eye = ضبط المقياس حسب ارتفاع العينين
calibration-height-scale_warning = سيُعاد ضبط أطوال العظام حسب طولك عند الوقوف. لن تتغيّر قيم ارتفاع العينين المقاسة أو المُدخلة يدويًا.
calibration-height-reset_title = هل تريد إعادة ضبط أطوال العظام؟
calibration-height-eye_saved = تم قياس ارتفاع العينين. لم تتغيّر أطوال العظام.
calibration-height-skeleton = طول الهيكل العظمي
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
calibration-height-adopt_skeleton_eye = استخدام ارتفاع عينَي الهيكل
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
calibration-autobone-keep_skeleton = الحفاظ على طول الهيكل العظمي
calibration-autobone-keep_desc = أوقف هذا الخيار لتقدير ارتفاع العينين من حركتك. لن يتغيّر طولك عند الوقوف.
calibration-autobone-eye_updated = عند التطبيق، سيُحفظ ارتفاع العينين المقدّر بـ { $heightCm } سم.
calibration-autobone-eye_fallback = لم تكن الحركة كافية لتقدير ارتفاع العينين، فبقي كما هو.
calibration-proportions-grouped = مجمّعة / نسب
calibration-proportions-precise = أطوال دقيقة
calibration-proportions-adjust_ratios = ضبط النسب: { $group }
calibration-proportions-ratios_desc = يؤدي تغيير أي نسبة إلى إعادة توزيع الأطوال الأخرى في هذه المجموعة دون تغيير طولها الإجمالي.
calibration-proportions-reset_title = هل تريد إعادة تعيين نسب الجسم؟
calibration-proportions-reset_desc = سيتم استبدال أطوال العظام المخصصة لديك بالقيم الافتراضية المناسبة للطول المُكوَّن.
calibration-proportions-reset_button = إعادة التعيين إلى الافتراضيات…
calibration-proportions-import = استيراد JSON…
calibration-proportions-export = تصدير JSON…
calibration-proportions-empty = لم يتم الإبلاغ عن أي قياسات للجسم للملف الشخصي النشط.
calibration-proportions-grouped_hint = اضبط الطول الإجمالي للمجموعة أو كيفية تقسيم أجزائها الفردية.
calibration-proportions-precise_hint = أدخل القياسات الفردية بالسنتيمتر.
calibration-proportions-editing_unavailable = تعديل القياسات غير متاح في هذه الجلسة.
calibration-proportions-save_error = تعذّر حفظ هذا القياس.
calibration-proportions-reset_error = تعذّر إعادة تعيين نسب الجسم.
calibration-proportions-import_error = تعذّر استيراد body-proportions.json.
calibration-proportions-export_error = تعذّر تصدير body-proportions.json.
calibration-proportions-export_title = تصدير نسب الجسم
calibration-proportions-export_format = تنسيق التصدير
calibration-proportions-export_format_current = الهيكل الحالي
calibration-proportions-export_format_v21 = v21 (قديم)
calibration-proportions-export_saved = تم الحفظ في { $path }.
calibration-proportions-import_applied = تم تطبيق نسب الجسم.
calibration-proportions-import_converted = تم تحويل نسب الجسم وتطبيقها. لا توجد مكافئات لإزاحات الرأس ووحدات التحكم وأجهزة التتبع القديمة؛ تُستخدم هندسة الهيكل الحالي بدلًا منها.
calibration-proportions-export_v21_note = يدمج v21 أجزاء الخصر وارتفاع الكاحل ضمن الأطوال القديمة. لا تُحفظ نسب الخصر المنفصلة ولا نقاط ارتكاز الكاحل.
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
calibration-autobone-unavailable_desc = يمكن لطبقة التوافق لإعادة كتابة الخادم في المرحلة 1 الإبلاغ عن توفر AutoBone، لكنها لا تشغّل AutoBone. تم التخطيط لتسجيل الوضعيات والتحسين الكامل متعدد الحِقب للمرحلة 2.
calibration-autobone-alternative = قم بتحجيم الهيكل العظمي باستخدام طولك، أو اضبط القياسات الفردية يدويًا.
calibration-autobone-scaled = نسب مُحجّمة
calibration-autobone-readiness-title = جاهزية المتتبّعات
calibration-autobone-intro = إذا اتجهت الركبتان في الاتجاه الخطأ، فعاير التثبيت أولًا. ضبط الطول بشكل خاطئ يؤثر في التقديرات.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = جميع المتتبّعات المطلوبة تبث البيانات وجاهزة للتسجيل.
calibration-autobone-readiness-not_ready = يتطلب AutoBone نظارة واقع افتراضي نشطة أو متتبّع رأس (عبر برنامج التشغيل / OSC)، ومتتبّع جذع، ومتتبّعات للفخذين والساقين في كلا الجانبين. تُستثنى هياكل VMC.
calibration-autobone-readiness-head_pos = موضع الرأس
calibration-autobone-readiness-head_rot = دوران الرأس
calibration-autobone-readiness-torso = متتبّع الجذع
calibration-autobone-readiness-legs = الفخذان والساقان
calibration-autobone-readiness-paused = استأنف التتبّع قبل بدء AutoBone.
calibration-autobone-readiness-busy = انتظر انتهاء معايرة الطول أو التثبيت أولًا.
calibration-autobone-preserve_height-label = الحفاظ على طول الوقوف الحالي
calibration-autobone-preserve_height-desc = إبقاء طولك المُعدّ ثابتًا افتراضيًا. أوقف تفعيل هذا الخيار للسماح لـ AutoBone بتقدير الطول أيضًا عندما توفّر الحركة المسجّلة قيودًا كافية لذلك.
calibration-autobone-guide-title = خطوات التسجيل (40 ثانية)
calibration-autobone-guide-step_1 = 1. قف منتصبًا وانظر إلى الأمام لمدة 4 ثوانٍ.
calibration-autobone-guide-step_2 = 2. أبقِ باطن القدمين على الأرض بالكامل. انزل قليلًا في وضع القرفصاء، ومدّ يدك نحو كل ركبة بالتناوب، ثم كرّر القرفصاء.
calibration-autobone-guide-step_3 = 3. عد إلى وضع البداية واثبت حتى ينتهي العد التنازلي.
calibration-autobone-start = بدء التسجيل
calibration-autobone-recording-title = جارٍ تسجيل الحركة
calibration-autobone-cue-timer = الوقت المتبقي: { $seconds } ث
calibration-autobone-recording-knees = كرّر القرفصاء مرتين بقدر ما يريحك. قف منتصبًا بعد كل مرة.
calibration-autobone-recording-left = استدر قليلًا إلى اليسار ومدّ يدك نحو ركبتك اليسرى. ثم قف منتصبًا من جديد.
calibration-autobone-recording-right = استدر قليلًا إلى اليمين ومدّ يدك نحو ركبتك اليمنى. ثم قف منتصبًا من جديد.
calibration-autobone-recording-lower = اخفض الوركين قليلًا إن كان ذلك مريحًا ثم قف منتصبًا.
calibration-autobone-recording-repeat = كرّر القرفصاء مرتين أخريين برفق. أبقِ كعبيك على الأرض.
calibration-autobone-recording-return = عد الآن إلى وضع البداية. ابقَ ثابتًا حتى لو أنهيت التسجيل مبكرًا.
calibration-autobone-recording-phase-startNeutral = قف منتصبًا وانظر إلى الأمام.
calibration-autobone-recording-phase-endNeutral = عُد إلى الوقفة المحايدة واثبت ساكنًا…
calibration-autobone-recording-timer = { $elapsed } / { $total } ث
calibration-autobone-recording-frames =
    { $frames ->
    [zero] { $frames } إطار متزامن
    [one] إطار متزامن واحد ({ $frames })
    [two] إطاران متزامنان ({ $frames })
    [few] { $frames } إطارات متزامنة
    [many] { $frames } إطارًا متزامنًا
    *[other] { $frames } إطار متزامن
    }
calibration-autobone-recording-coverage = تغيّر ارتفاع الرأس { $hmdCm } سم · انثناء الركبة { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = إنهاء مبكرًا
calibration-autobone-processing-title = جارٍ تحسين نسب الجسم
calibration-autobone-processing-step = التكرار { $step } / { $total } · RMS الكاحل { $rmsCm } سم
calibration-autobone-review-title = مراجعة تقديرات AutoBone
calibration-autobone-review-weak = بعض الأطوال مبنية على نسب شائعة أو بلغت حدًا مسموحًا. إذا بدت غير صحيحة، فتحقق من الطول والتثبيت ثم أعد التسجيل.
calibration-autobone-review-subtitle = كلما قلّ انزلاق القدمين زادت ملاءمة النسب لهذا التسجيل. راجع الأطوال قبل تطبيقها. لم يتغير ملفك بعد.
calibration-autobone-review-contact = تغيّرت المواضع المقدّرة للكاحلين. إذا بقيت قدماك في مكانهما، فراجع الأطوال الجديدة وطبّقها. إذا خطوت أثناء التسجيل، فأعد التسجيل.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = انزلاق القدم في FK البحت (هذا التسجيل)
calibration-autobone-metric-fk_slide-value = { $beforeCm } سم ← { $afterCm } سم
calibration-autobone-metric-ankle_shift-label = انزياح الكاحل المقدّر (نموذج ارتفاع الكاحل الثابت)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } سم ← { $afterCm } سم (p90 { $p90Cm } سم)
calibration-autobone-metric-samples-label = تغطية التسجيل
calibration-autobone-metric-samples-value =
    { $usable } / { $total } إطار · { $bands ->
    [zero] { $bands } نطاق للعمود الفقري
    [one] نطاق عمود فقري واحد ({ $bands })
    [two] نطاقان للعمود الفقري ({ $bands })
    [few] { $bands } نطاقات للعمود الفقري
    [many] { $bands } نطاقًا للعمود الفقري
    *[other] { $bands } نطاق للعمود الفقري
    }
calibration-autobone-height-updated = طول الوقوف المقدّر: { $heightCm } سم (سيُحفظ عند التطبيق).
calibration-autobone-height-fallback = أُبقي طول الوقوف دون تغيير لأن هذا التسجيل لم يوفّر قيودًا كافية لتحديد ارتفاع العين.
calibration-autobone-support-dataDriven = مبني على البيانات
calibration-autobone-support-bandCoupled = مرتبط ضمن النطاق
calibration-autobone-support-priorGuided = موجّه بالتقدير المسبق
calibration-autobone-support-clamped = مقيّد بالحدود
calibration-autobone-estimate-delta = { $prevCm } سم ← { $nextCm } سم ({ $deltaCm } سم)
calibration-autobone-apply = تطبيق النسب
calibration-autobone-redo = إعادة التسجيل
calibration-autobone-discard = تجاهل
calibration-autobone-applied = تم تطبيق نسب AutoBone على ملفك الشخصي.
calibration-autobone-retry = إعادة المحاولة
calibration-autobone-dismiss = إغلاق
calibration-autobone-action_error = تعذّر إكمال إجراء AutoBone هذا.
calibration-autobone-failure-title = تعذّر إكمال AutoBone
calibration-autobone-failure-WorkerUnavailable = عامل الخلفية الخاص بـ AutoBone غير متاح.
calibration-autobone-failure-MissingTrackers = توقّفت متتبّعات الرأس أو الجذع أو الساقين المطلوبة عن البث أثناء التسجيل.
calibration-autobone-failure-InterruptedByReset = توقّف التسجيل بسبب إعادة تعيين الهيكل العظمي.
calibration-autobone-failure-InterruptedByPause = توقّف التسجيل لأن التتبّع أُوقف مؤقتًا.
calibration-autobone-failure-InterruptedByConfigChange = توقّف AutoBone بسبب تغيير إعدادات الملف الشخصي أو تعيينات المتتبّعات.
calibration-autobone-failure-SourceChanged = تغيّر مصدر متتبّع واحد أو أكثر أو أعيد اتصاله أثناء التسجيل.
calibration-autobone-failure-HmdTrackingUnstable = قفز تتبّع نظارة الواقع الافتراضي بشكل غير متوقع؛ تحقّق من استقرار التتبّع وحاول مجددًا.
calibration-autobone-failure-InsufficientData = لم يُلتقط عدد كافٍ من الإطارات المتزامنة.
calibration-autobone-failure-InsufficientMovement = لم تُرصد حركة كافية من القرفصاء أو ثني الركبتين أو الجذع.
calibration-autobone-failure-HighResidual = لم تتحسّن مطابقة النسب المقدّرة للحركة المسجّلة بما يكفي. تحقّق من الطول الذي أدخلته وطريقة تثبيت الأحزمة.
calibration-autobone-failure-FkRegression = زاد الانزلاق المتوقّع للقدمين عند استخدام الأطوال الجديدة. تحقّق من الطول الذي أدخلته وطريقة تثبيت الأحزمة.
calibration-autobone-failure-InfeasibleBounds = تعارضت الهندسة المسجّلة مع الحدود الفيزيائية للعظام.
calibration-autobone-failure-NumericalFailure = واجه التحسين قيمًا عددية غير مستقرة.
calibration-autobone-failure-Cancelled = تم إلغاء معايرة AutoBone.
calibration-autobone-failure-WorkerFailed = فشل عامل الخلفية الخاص بـ AutoBone بشكل غير متوقع.
calibration-mounting-blocker-full_reset = قف منتصبًا، وانظر مباشرة إلى الأمام، ونفّذ إعادة تعيين كاملة قبل بدء معايرة التثبيت.
calibration-mounting-blocker-no_trackers = قم بتوصيل وتعيين متتبع نشط واحد على الأقل قبل معايرة التثبيت.
calibration-mounting-blocker-positional_head = تتطلب معايرة التثبيت بالخطوة نظارة رأس أو متتبع رأس يدعم تتبع الموضع.
calibration-mounting-auto_hint = ابدأ العد التنازلي وحافظ على الوضعية حتى ينتهي.
calibration-mounting-fingers = أبقِ معصميك مستقيمين ومدّ أصابعك على استقامة واحدة مع ساعديك.
calibration-mounting-toes = أبقِ أصابع قدميك ممدودة وملامسة للأرض دون ثنيها.
glove_calibration-title = معايرة القفازات
glove_calibration-prepare = نفّذ إعادة تعيين كاملة أولًا ثم عاير اتجاه تثبيت متتبعات الأصابع. تشمل كلتا الخطوتين التاليتين جميع الأيدي التي يجري تتبّعها.
glove_calibration-trackers = وصّل متتبعًا للمعصم ومتتبعًا واحدًا على الأقل للأصابع في اليد نفسها. تحقّق من الموضع المعيّن لكل متتبع ومن حالة التتبّع.
glove_calibration-open-hint = الخطوة 1 من 2. افتح يديك ومدّ أصابعك. ابقَ ثابتًا حتى ينتهي العد التنازلي.
glove_calibration-open = تسجيل وضعية اليدين المفتوحتين
glove_calibration-fist-hint = الخطوة 2 من 2. اقبض يديك وأبقهما مغلقتين حتى ينتهي العد التنازلي. تُحفظ المعايرة في هذه الخطوة.
glove_calibration-fist = تسجيل وضعية القبضتين وحفظ المعايرة
glove_calibration-clear-hint = هل تريد مسح معايرة القفازات المحفوظة لكلتا اليدين في هذا الملف الشخصي؟ ستحتاج إلى تسجيل الوضعيتين من جديد.
glove_calibration-clear = مسح المعايرة
glove_calibration-cleared = مُسحت معايرة القفازات.
glove_calibration-saved = طُبّقت معايرة القفازات. تحتفظ المتتبعات المؤقتة بها لهذه الجلسة فقط.
glove_calibration-recapture = سجّل وضعية اليدين المفتوحتين من جديد. استخدم المتتبعات نفسها لكلتا الوضعيتين.
glove_calibration-bend = لم تثنِ أصابعك بما يكفي. أحكم قبضتيك وحاول مرة أخرى.
calibration-mounting-front = من الأمام
calibration-mounting-side = من الجانب
calibration-mounting-feet_detail = لقطة مقرّبة للقدمين
calibration-mounting-alignment = انظر إلى الأمام مباشرة. باعد بين قدميك بعرض الوركين، وأبقِ ركبتيك على المسافة نفسها وفي اتجاه أصابع قدميك.
calibration-mounting-live = وضعيتك
calibration-mounting-step_hint = قف ثابتًا واتجه للأمام قبل البدء. اخطُ خطوة واحدة للأمام مباشرة، ثم توقف واثبت دون حركة أثناء حساب اتجاهات المتتبعات.
calibration-mounting-step_start = بدء التثبيت بالخطوة
calibration-mounting-step_canceled = تم إلغاء التثبيت بالخطوة.
calibration-mounting-step_no_progress = تم طلب التثبيت بالخطوة. لم يُبلَّغ عن أي تقدم مباشر بعد.
calibration-mounting-manual-no_orientation = لم يتم الإبلاغ عن أي اتجاه
calibration-mounting-manual-hint = استخدم مفاتيح الأسهم عند التركيز على اتجاه، أو أدخل زاوية مخصصة.
calibration-mounting-manual-gamepad_hint = استخدم مفاتيح الأسهم أو لوحة الاتجاهات لاختيار اتجاه. أكّد للتطبيق.
calibration-mounting-manual-custom_yaw = انحراف مخصص (بالدرجات)
calibration-mounting-manual-apply = تطبيق الاتجاه
calibration-mounting-manual-keep = الاحتفاظ بهذا الاتجاه عند معايرة الوضعية أو الخطوة
calibration-mounting-manual-fixed = الاتجاه مثبّت
calibration-mounting-manual-unfixed = غير مثبّت
calibration-mounting-manual-fixed_hint = تتخطى معايرة الوضعية والخطوة جهاز التتبع هذا.
calibration-mounting-manual-unfixed_hint = قد تُحدّث معايرة الوضعية أو الخطوة هذا الاتجاه.
calibration-mounting-manual-assign_first = عيّن جهاز التتبع هذا لجزء من الجسم لتعديل اتجاه تركيبه.
calibration-mounting-manual-lock_current = تثبيت الاتجاه الحالي
calibration-mounting-manual-unlock = إلغاء تثبيت الاتجاه
calibration-mounting-manual-unavailable = تغييرات اتجاه التثبيت غير متاحة في هذه الجلسة.
calibration-mounting-manual-save_error = تعذّر حفظ اتجاه التثبيت.
calibration-mounting-select_error = تعذّر اختيار طريقة التثبيت.
tracker-detail-unavailable = لم يعد المتتبع متاحًا
tracker-detail-hardware_radio = العتاد والاتصال اللاسلكي
tracker-detail-voltage = جهد البطارية
tracker-detail-charging = قيد الشحن
tracker-detail-rssi = قوة الإشارة (RSSI)
tracker-detail-mcu = المتحكم الدقيق (MCU)
tracker-detail-enable_mag_first = مكّن استخدام مقياس المغناطيسية في إعدادات المتتبع أولًا.
tracker-detail-save_offset = حفظ الإزاحة
tracker-detail-forget_unavailable = نسيان أجهزة Wi-Fi غير متاح.
tracker-detail-extra_unavailable = عناصر التحكم الإضافية للمتتبع غير متاحة.
tracker-detail-info_error = تعذّر تحميل معلومات المتتبع.
tracker-detail-telemetry_error = تعذّر تحميل بيانات قياس المتتبع عن بُعد.
dongle-detail-unavailable = لم يعد الدونجل متاحًا
dongle-detail-save_name = حفظ الاسم
dongle-detail-rename_unavailable = إعادة تسمية هذا الدونجل غير متاحة.
dongle-detail-info_error = تعذّر تحميل معلومات الدونجل.
dongle-detail-paired_unavailable = تفاصيل المتتبع المقترن غير متاحة.
dongle-detail-telemetry_error = تعذّر تحميل بيانات قياس جهاز الاستقبال عن بُعد.
dongle-detail-tracker_details = تفاصيل المتتبع
firmware-update-title = تحديث البرنامج الثابت
firmware-update-description = حدّث المتتبعات المتوافقة عبر Wi-Fi أو USB. أبقِها قيد التشغيل ومتصلة حتى يكتمل التحديث.
firmware-update-unavailable = تحديثات البرنامج الثابت غير متاحة على هذا المضيف.
firmware-update-available = التحديثات المتاحة
firmware-update-checking = جارٍ فحص المتتبعات المتصلة بحثًا عن إصدارات متوافقة…
firmware-update-none = لا تتوفر تحديثات متوافقة للمتتبعات المتصلة.
firmware-update-local_file = اختيار برنامج ثابت محلي (.bin)…
firmware-update-local_selected = الصورة المحددة: { $name }
firmware-update-unknown_version = إصدار غير معروف
firmware-update-version_change = { $current } إلى { $available }
firmware-update-queue_selected = إضافة التحديثات المحددة إلى قائمة الانتظار
firmware-update-queue_title = قائمة انتظار التحديثات
firmware-update-retry = إعادة المحاولة
firmware-transport-ota = ESP OTA (منفذ TCP { $port })
firmware-transport-serial = تسلسلي ({ $port })
firmware-stage-queued = في قائمة الانتظار
firmware-stage-downloading = جارٍ تنزيل البرنامج الثابت
firmware-stage-connecting = جارٍ الاتصال
firmware-stage-authenticating = جارٍ المصادقة
firmware-stage-waiting-for-bootloader = بانتظار محمّل الإقلاع
firmware-stage-uploading = جارٍ الرفع
firmware-stage-verifying = جارٍ التحقق من البرنامج الثابت
firmware-stage-rebooting = جارٍ إعادة تشغيل المتتبع
firmware-stage-provisioning = جارٍ إعداد Wi-Fi
firmware-stage-complete = مكتمل
firmware-stage-failed = فشل
firmware-tool-intro = أنشئ أو اختر برنامجًا ثابتًا للوحة المتتبع ووحدة القياس بالقصور الذاتي (IMU)، ثم قم بتفليشه عبر اتصال مدعوم.
firmware-tool-unavailable = بناء البرنامج الثابت وتفليشه غير متاحين على هذا المضيف.
firmware-tool-step-configure = التكوين
firmware-tool-step-build = البناء
firmware-tool-step-target = اختيار الجهاز
firmware-tool-step-flash = التفليش
firmware-tool-current = (الحالي)
firmware-tool-board_imu = اللوحة و IMU
firmware-tool-loading_sources = جارٍ تحميل مصادر البرنامج الثابت…
firmware-tool-reload_sources = إعادة تحميل مصادر البرنامج الثابت
firmware-tool-no_sources = لا تتوفر مصادر للبرنامج الثابت.
firmware-tool-choose_source = اختر مصدر البرنامج الثابت
firmware-tool-choose_board = اختر اللوحة
firmware-tool-choose_imu = اختر وحدة IMU
firmware-tool-build_button = بناء البرنامج الثابت
firmware-tool-select_local_bin = اختر صورة .bin محلية…
firmware-tool-back_configure = العودة إلى التكوين
firmware-tool-retry_build = إعادة محاولة البناء
firmware-tool-choose_device = اختر جهازًا
firmware-tool-built_image = الصورة المبنية: { $label }
firmware-tool-no_targets = لم يُعثر على هدف متوافق. وصّل اللوحة عبر USB أو شغّل جهاز تتبّع يدعم التحديث الهوائي (OTA).
firmware-tool-boot_button_hint = أدخل اللوحة في وضع محمّل الإقلاع (Bootloader) باستخدام زر الإقلاع قبل التثبيت.
firmware-tool-unknown_board_hint = لا يمكن اكتشاف نوع اللوحة عبر هذا المنفذ. تحقّق من تطابق اللوحة المتصلة مع الصورة.
firmware-tool-wifi_after_flash = إعداد Wi-Fi بعد التثبيت
firmware-tool-wifi_usb_hint = تُرسل بيانات الاعتماد إلى جهاز التتبّع عبر USB، وليس إلى خدمة البناء.
firmware-tool-keep_powered = أبقِ الجهاز مشغّلًا ومتصلًا أثناء التثبيت.
firmware-tool-change_config = تغيير التكوين
firmware-tool-flash_wifi = التثبيت عبر Wi-Fi
firmware-tool-flash_usb = التثبيت عبر USB
firmware-tool-retry_flash = إعادة محاولة التثبيت
firmware-tool-build_another = بناء صورة أخرى

# Diagnostic charts

charts-history_window = نافذة السجل
charts-now = الآن
charts-no_samples = لا توجد عيّنات في هذا النطاق
charts-latest_samples = أحدث العيّنات
charts-seconds_ago = منذ { $seconds } ث
charts-telemetry_unavailable = القياس عن بُعد المباشر غير متاح
charts-telemetry_waiting = بانتظار بيانات القياس من جهاز التتبّع
charts-receiver_unavailable = بيانات قياس جهاز الاستقبال غير متاحة
charts-receiver_waiting = بانتظار بيانات القياس من جهاز الاستقبال
charts-rotation_euler = { $label } (أويلر)
charts-gyro_mag = الجيروسكوب / مقياس المغناطيسية
charts-radio_rssi_loss = قوة إشارة الراديو (RSSI) / الفقد
charts-min_max = الأدنى/الأقصى
charts-series_loss = الفقد
charts-column_gap = فجوة
charts-packet_gaps = فجوات الحزم وفقدانها
charts-no_receiver_history = لا يوجد سجل لجهاز الاستقبال
charts-no_gaps = لم تُرصَد فجوات في هذا النطاق
charts-gaps_summary =
    { $count ->
    [zero] لا توجد فجوات في هذا النطاق · الأشرطة القصيرة: متأخرة · الأشرطة الطويلة: مفقودة
    [one] فجوة واحدة في هذا النطاق · الأشرطة القصيرة: متأخرة · الأشرطة الطويلة: مفقودة
    [two] فجوتان في هذا النطاق · الأشرطة القصيرة: متأخرة · الأشرطة الطويلة: مفقودة
    [few] { $count } فجوات في هذا النطاق · الأشرطة القصيرة: متأخرة · الأشرطة الطويلة: مفقودة
    [many] { $count } فجوة في هذا النطاق · الأشرطة القصيرة: متأخرة · الأشرطة الطويلة: مفقودة
    *[other] { $count } فجوة في هذا النطاق · الأشرطة القصيرة: متأخرة · الأشرطة الطويلة: مفقودة
    }
charts-packets_dropped = { $count } مفقودة
charts-no_confirmed_loss = لا يوجد فقد مؤكد للحزم
charts-gap_timeline_label = المخطط الزمني لفجوات الحزم. استخدم مفاتيح الأسهم لفحص الأحداث.
charts-observed_outage = انقطاع مرصود
tracker-detail-assign_error = تعذّر تغيير تعيين جهاز التتبّع.
tracker-detail-mag_error = تعذّر تغيير استخدام مقياس المغناطيسية.
tracker-detail-offset_error = تعذّر حفظ إزاحة العظم.
tracker-detail-forget_error = تعذّر نسيان جهاز تتبّع Wi-Fi.
tracker-detail-mag_unsupported = لا يحتوي جهاز التتبّع هذا على مقياس مغناطيسية.
dongle-detail-rename_error = تعذّر إعادة تسمية الدونغل.
calibration-mounting-calibrate_error = تعذّرت معايرة وضعية التثبيت.
calibration-mounting-full_reset_error = تعذّر إجراء إعادة التعيين الكاملة.
calibration-mounting-countdown = العدّ التنازلي لمعايرة التثبيت
calibration-mounting-stand_upright_hint = قف باستقامة واتجه للأمام قبل الضغط.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = إعادة التعيين إلى الافتراضي
preview-enable_render = تفعيل العرض
preview-hidden_click_to_enable = انقر لإعادة تفعيل المعاينة ثلاثية الأبعاد
tracker-rotation-raw = الدوران الخام
tracker-rotation-output = دوران الخرج
tracker-settings-model_preview-hide = إخفاء
tracker-settings-model_preview-show = إظهار المعاينة ثلاثية الأبعاد
widget-skeleton_visualizer-pause = إيقاف مؤقت
widget-skeleton_visualizer-resume = استئناف
onboarding-assign_trackers-undo = تراجع
onboarding-assign_trackers-reset_confirm_count = سيتم إلغاء تعيين جميع أجهزة التتبّع المعيّنة ({ $count }). يمكنك التراجع عن هذا الإجراء فورًا بعد ذلك.
onboarding-assign_trackers-reset_undone = تمت استعادة التعيينات السابقة.

# SlimeVR Config Import & Serial Console Controls
official-import-title = الاستيراد من SlimeVR
official-import-description = استورد نسب الجسم وتعيينات أجهزة التتبع واتجاهات تثبيتها وإعداد المعايرة المستمرة ومخرجات OSC/VMC. اختر vrconfig.yml لإصدار SlimeVR v21 المستقل أو إصدار Steam، ومجلد الإعدادات الذي يحتوي على global.json لإصدار v22 المستقل.
official-import-rescan = إعادة الفحص
official-import-choose_file = اختر ملفًا…
official-import-file_too_large = ملف الإعدادات المحدد كبير جدًا ولا يمكن قراءته.…
official-import-mode-new_profile = الاستيراد إلى ملف تعريف جديد
official-import-mode-new_profile_desc = أنشئ ملف تعريف مستوردًا منفصلًا وانتقل إليه بدلًا من استبدال ملف التعريف النشط.
official-import-profile_name = اسم ملف التعريف الجديد
official-import-profile_name_placeholder = مستورد
official-import-detected_heading = تثبيتات SlimeVR المكتشفة
official-import-detected_scanning = جارٍ فحص مجلدات تكوين SlimeVR القياسية…
official-import-detected_empty = لم يُعثر على مجلدات تكوين SlimeVR في المواقع القياسية. اختر ملف vrconfig.yml أو ملف JSON للإصدار v22، أو أدخل مسار المجلد أدناه.
official-import-badge-classic = vrconfig.yml (تنسيق { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = استيراد
official-import-path_placeholder = مسار ملف vrconfig.yml أو مجلد تكوين SlimeVR v22…
official-import-import_path = مسار الاستيراد
official-import-summary-height = الطول { $heightCm } سم (العظام المخصّصة: { $bones })
official-import-summary-bones_only = العظام المخصّصة: { $bones }
official-import-summary-trackers = تم تعيين { $assigned }/{ $total } من أجهزة التتبّع
official-import-result-title = تم الاستيراد إلى ملف الإعدادات «{ $settingsProfile }» وملف المستخدم «{ $userProfile }»
official-import-serial-autoscroll = تمرير تلقائي
official-import-serial-copy = نسخ
official-import-serial-copied = تم النسخ
official-import-serial-set_wifi = إعداد Wi-Fi…
official-import-serial-wifi_title = تهيئة Wi-Fi لجهاز التتبّع
official-import-serial-wifi_desc = أرسل بيانات اعتماد شبكة Wi-Fi عبر المنفذ التسلسلي USB إلى جهاز تتبّع ESP المتصل.
official-import-serial-wifi_ssid = اسم الشبكة (SSID)
official-import-serial-wifi_password = كلمة المرور

# First-close tray choice & desktop preferences
tray_first_close-title = هل تريد إغلاق { -app-name }؟
tray_first_close-description = اختر ما يحدث عند إغلاق نافذة { -app-name }. يمكنك تغيير هذا لاحقًا من الإعدادات ← السلوك ← سلوك الإغلاق.
tray_first_close-minimize = تصغير إلى شريط النظام
tray_first_close-quit = إنهاء { -app-name }
tray_first_close-remember = تذكّر اختياري
settings-interface-behavior-close_behavior = سلوك الإغلاق
settings-interface-behavior-close_behavior-description = اختر ما يحدث عند النقر على زر إغلاق النافذة الرئيسية.
settings-interface-behavior-close_behavior-ask = السؤال في كل مرة
settings-interface-behavior-close_behavior-minimize = تصغير إلى شريط النظام
settings-interface-behavior-close_behavior-quit = الإنهاء مباشرة
settings-sidebar-about = حول
settings-sidebar-about_updates = حول والتحديثات
settings-about-description = تفاصيل المشروع وتحديثات التطبيق ومعلومات البناء وإخلاء المسؤولية والتراخيص.
settings-about-project = المشروع
settings-about-build_time = وقت البناء
settings-about-git_sha = إيداع البناء (SHA)
settings-about-disclaimer-title = إخلاء المسؤولية
settings-about-disclaimer-body = { -app-name } إعادة كتابة معدّلة لبرنامج SlimeVR Server، نُشرت باسم مختلف. هذه نسخة طوّرها طرف ثالث ولا تتبع SlimeVR ولا تحظى بدعمها أو اعتمادها. SlimeVR غير مسؤولة عن مشكلات هذه النسخة؛ أبلغوا هذا المشروع عنها. جميع الأسماء والعلامات التجارية ذات الصلة مملوكة لأصحابها.
settings-interface-behavior-gamepad_navigation = التنقل عبر ذراع التحكم
settings-interface-behavior-gamepad_navigation-description = السماح لأذرع التحكم المتصلة بالتنقل داخل واجهة { -app-name }.
settings-sidebar-maintenance = صيانة المكوّنات الإضافية
settings-maintenance-description = إدارة برامج تشغيل SteamVR واختصارات وحدات التحكم وأدوات الصيانة.
settings-maintenance-driver-title = برنامج تشغيل SteamVR OpenVR
settings-maintenance-driver-update_failed_title = فشل تسجيل برنامج تشغيل SteamVR OpenVR
settings-maintenance-driver-update_running = أغلق SteamVR ثم اختر «{ firmware_tool-retry }» لتثبيت الإصدار المناسب من برنامج تشغيل { -app-name }.
settings-maintenance-driver-update_missing = لم يتم العثور على إعدادات SteamVR. شغّل SteamVR مرة واحدة، ثم أغلقه واختر «{ firmware_tool-retry }» حتى يتمكّن { -app-name } من تسجيل برنامج التشغيل.
settings-maintenance-driver-update_failed = تعذّر على { -app-name } تحديث برنامج تشغيل SteamVR.
settings-maintenance-driver-update_ignore = تجاهل
settings-maintenance-driver-update_ignore_hint = إذا لم تكن بحاجة إلى SteamVR حاليًا (على سبيل المثال عند استخدام OSC مع نظارة مستقلة)، فاختر «{ settings-maintenance-driver-update_ignore }» لتخطي تسجيل برنامج التشغيل. يمكنك التسجيل يدويًا لاحقًا من { navbar-settings } ← { settings-sidebar-maintenance } ← { settings-maintenance-driver-register }.
settings-maintenance-driver-description = إدارة برنامج التشغيل المضمّن { -bundled-driver-name } والتبديل بين { -bundled-driver-name } وبرنامج تشغيل SlimeVR دون صلاحيات المسؤول.
settings-maintenance-steamvr-runtime = بيئة تشغيل SteamVR
settings-maintenance-driver-rust = برنامج التشغيل المضمّن ({ -bundled-driver-name })
settings-maintenance-driver-official = برنامج تشغيل SlimeVR
settings-maintenance-driver-conflict = تم تفعيل كلٍّ من برنامج التشغيل { -bundled-driver-name } وبرنامج تشغيل SlimeVR. بدّل إلى أحدهما لتجنّب تكرار أجهزة التتبّع الافتراضية.
settings-maintenance-driver-actions = إجراءات برنامج التشغيل
settings-maintenance-driver-actions-description = تسري التغييرات بعد إعادة تشغيل SteamVR إذا كان قيد التشغيل حاليًا.
settings-maintenance-driver-register = تسجيل وتفعيل
settings-maintenance-driver-unregister = إلغاء التسجيل
settings-maintenance-driver-registered = مسجّل
settings-maintenance-driver-version_bundled = المضمّن v{ $version }
settings-maintenance-driver-version_mismatch = المسجّل v{ $registered } · المضمّن v{ $bundled }
settings-maintenance-driver-register_only = تسجيل
settings-maintenance-driver-flatpak = يتم تسجيل برنامج التشغيل عند بدء التشغيل لكلٍّ من Steam المثبّت مباشرةً وSteam عبر Flatpak. ألغِ التسجيل لإيقاف التسجيل التلقائي. سجّل مجددًا لإعادة تفعيله.
settings-maintenance-driver-possible_conflict = تم تسجيل كلٍّ من برنامج التشغيل { -bundled-driver-name } وبرنامج تشغيل SlimeVR. فعّل واحدًا فقط في SteamVR لتجنّب تكرار أجهزة التتبّع.
settings-maintenance-driver-switch_rust = استخدام { -bundled-driver-name }
settings-maintenance-driver-switch_official = التبديل إلى برنامج تشغيل SlimeVR
settings-maintenance-state-running = قيد التشغيل
settings-maintenance-state-not_running = لا يعمل
settings-maintenance-state-enabled = مفعّل
settings-maintenance-state-disabled = معطّل
settings-maintenance-state-blocked = محظور
settings-maintenance-state-not_installed = غير مثبّت
settings-maintenance-bindings-title = اختصارات وحدات تحكم SteamVR
settings-maintenance-bindings-status = خدمة الاختصارات
settings-maintenance-bindings-autostart = التفعيل تلقائيًا عند بدء SteamVR
settings-maintenance-bindings-autostart-description = اختر { -app-name } في إعدادات تعيين أزرار وحدات التحكم في SteamVR لتخصيص أزرار لإعادة التعيين ومعايرة التثبيت وإيقاف التعقب مؤقتًا.
settings-maintenance-bindings-actions = التشخيصات المتقدمة
settings-maintenance-bindings-start = بدء
settings-maintenance-bindings-stop = إيقاف
settings-maintenance-bindings-restart = إعادة تشغيل
settings-maintenance-bindings-disable = تعطيل
settings-maintenance-bindings-state-running = قيد التشغيل
settings-maintenance-bindings-state-waiting_for_steamvr = بانتظار SteamVR
settings-maintenance-bindings-state-stopped = متوقف
settings-maintenance-bindings-state-disabled = معطّل
settings-maintenance-bindings-state-failed = فشل
settings-maintenance-bindings-retry-paused = توقفت المحاولات التلقائية. أعد تشغيل خدمة الاختصارات أو SteamVR للمحاولة مجددًا.
settings-maintenance-bindings-unresponsive = لا يستجيب OpenVR. إذا استمرت المشكلة، فأعد تشغيل { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR غير قيد التشغيل. ستُفعّل الاختصارات تلقائيًا عند بدء SteamVR.
settings-maintenance-bindings-feedback-steamvr_required = لتفعيل الاختصارات يدويًا، شغّل SteamVR أولًا.
settings-maintenance-tools-title = أدوات صيانة النظام
settings-maintenance-tools-description = تتطلّب استثناءات جدار حماية Windows وبرامج تشغيل محوّل ESP USB إلى منفذ تسلسلي صلاحيات المسؤول، وتُشغَّل في نافذة طرفية منفصلة ومرئية لتجنّب رفع الصلاحيات الصامت والإنذارات الخاطئة من برامج مكافحة الفيروسات.
settings-maintenance-tools-external = أدوات خارجية
settings-maintenance-tools-external-description = افتح وحدة تحكم الأدوات التفاعلية المضمّنة أو افتح مجلد التطبيق.
settings-maintenance-tools-open_script = فتح وحدة تحكم الأدوات
settings-maintenance-tools-open_app_dir = فتح مجلد التطبيق
settings-maintenance-backup-title = النسخ الاحتياطي والاستعادة
settings-maintenance-backup-mobile_title = النسخ الاحتياطي للإعدادات
settings-maintenance-backup-description = صدّر ملفات التعريف وتعيينات المتتبعات وإعدادات التطبيق إلى أرشيف .zip محمول، أو استعد نسخة احتياطية سابقة.
settings-maintenance-backup-mobile_description = استعد ملفات التعريف وتعيينات المتتبعات وإعدادات التطبيق من نسخة احتياطية محمولة بصيغة .zip تم إنشاؤها على سطح المكتب.
settings-maintenance-backup-include_media = تضمين نماذج VRM والأصوات المخصصة
settings-maintenance-backup-include_media-description = إضافة شخصيات VRM المحفوظة وملفات صوت التنبيهات المخصصة إلى أرشيف النسخة الاحتياطية (يزيد حجم الملف).
settings-maintenance-backup-actions = أرشيف الإعدادات
settings-maintenance-backup-actions-description = عند استعادة نسخة احتياطية يتم حفظ نسخة أمان من إعداداتك الحالية تلقائيًا أولًا.
settings-maintenance-backup-export = تصدير نسخة احتياطية (.zip)
settings-maintenance-backup-import = استيراد نسخة احتياطية (.zip)
settings-maintenance-backup-save_title = تصدير نسخة احتياطية للإعدادات
settings-maintenance-backup-open_title = استيراد نسخة احتياطية للإعدادات
settings-maintenance-backup-filter = نسخة احتياطية للإعدادات (.zip)
settings-maintenance-backup-too_large = تتجاوز النسخة الاحتياطية المحددة الحد الأقصى البالغ { $maxMb } ميغابايت.
settings-maintenance-backup-exported = تم تصدير { $files } ملف إلى { $path }.
settings-maintenance-backup-exported_count = تم تصدير النسخة الاحتياطية للإعدادات ({ $files } ملف).
settings-maintenance-backup-import-confirm_title = استعادة النسخة الاحتياطية للإعدادات؟
settings-maintenance-backup-import-confirm_body = تم إنشاء هذه النسخة الاحتياطية في { $date } ({ -app-name } { $version }) وتحتوي على { $files } ملف ({ $media } ملف وسائط). سيتم نسخ إعداداتك الحالية احتياطيًا تلقائيًا قبل الاستعادة.
settings-maintenance-backup-import-confirm_action = استعادة النسخة الاحتياطية
settings-maintenance-backup-import-cancel = إلغاء
settings-maintenance-backup-imported = تمت استعادة { $files } ملف من النسخة الاحتياطية. تم حفظ نسخة أمان من إعداداتك السابقة تلقائيًا.
settings-maintenance-backup-imported_partial = تمت استعادة { $files } ملف من النسخة الاحتياطية، لكن تعذرت استعادة بعض بيانات تخزين التطبيق المحلية: { $error }. تم حفظ نسخة أمان من إعداداتك السابقة تلقائيًا.
settings-maintenance-unregister_all-title = إلغاء تسجيل جميع تكاملات النظام
settings-maintenance-unregister_all-description = جهّز هذا التثبيت للإزالة عبر إلغاء تسجيل برنامج تشغيل SteamVR، وتعطيل التشغيل التلقائي مع SteamVR، وإيقاف التشغيل عند تسجيل الدخول، وتنظيف ملفات جسر مضيف Flatpak عندما يكون ذلك آمنًا. لن يتم حذف المعايرة أو ملفات التعريف أو بياناتك أبدًا.
settings-maintenance-unregister_all-description_login_only = جهّز هذا التثبيت للإزالة عبر إيقاف التشغيل عند تسجيل الدخول. لن يتم حذف المعايرة أو ملفات التعريف أو بياناتك أبدًا.
settings-maintenance-unregister_all-field = تنظيف ما قبل إلغاء التثبيت
settings-maintenance-unregister_all-field-description = يزيل تسجيلات نظام التشغيل وSteamVR مع الحفاظ على جميع البيانات الشخصية وملفات التعريف كما هي.
settings-maintenance-unregister_all-action = إلغاء تسجيل جميع التكاملات
settings-maintenance-unregister_all-confirm_title = إلغاء تسجيل جميع تكاملات النظام؟
settings-maintenance-unregister_all-confirm_body = سيؤدي هذا إلى إلغاء تسجيل برنامج تشغيل SteamVR OpenVR، وتعطيل التشغيل مع SteamVR، وإيقاف التشغيل عند تسجيل الدخول، وإزالة مجلدات جسر مضيف Flatpak عند إغلاق SteamVR. ستبقى ملفات التعريف والمعايرة وبياناتك الشخصية دون تغيير.
settings-maintenance-unregister_all-confirm_body_login_only = سيؤدي هذا إلى إيقاف التشغيل عند تسجيل الدخول. ستبقى ملفات التعريف والمعايرة وبياناتك الشخصية دون تغيير.
settings-maintenance-unregister_all-confirm_action = إلغاء تسجيل الكل
settings-maintenance-unregister_all-success = تم إلغاء تسجيل جميع تكاملات النظام. لم يتم تعديل ملفات التعريف أو المعايرة أو بياناتك الشخصية.
settings-maintenance-unregister_all-partial = تعذر إلغاء تسجيل بعض تكاملات النظام: { $details }. اكتملت الخطوات الأخرى، ولم يتم تعديل بياناتك الشخصية.
settings-maintenance-unregister_all-failed = تعذر إلغاء تسجيل تكاملات النظام: { $details }. لم يتم تعديل ملفات التعريف أو المعايرة أو بياناتك الشخصية.
settings-maintenance-unregister_all-step-driver = برنامج تشغيل SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = التشغيل مع SteamVR
settings-maintenance-unregister_all-step-launch_at_login = التشغيل عند تسجيل الدخول
settings-shortcuts-registration_failed = تعذّر على النظام تسجيل واحد أو أكثر من الاختصارات العامة.
settings-interface-behavior-start_with_steamvr = التشغيل مع SteamVR
settings-interface-behavior-start_with_steamvr-description = تسجيل { -app-name } كتطبيق طبقة بدء تشغيل في SteamVR ليعمل تلقائيًا عند بدء تشغيل SteamVR.
settings-interface-behavior-close_with_steamvr = الإغلاق مع SteamVR
settings-interface-behavior-close_with_steamvr-description = إنهاء { -app-name } تلقائيًا بعد إغلاق SteamVR أثناء الجلسة.
settings-interface-behavior-steamvr_overlay = تطبيق تراكب SteamVR
settings-interface-behavior-steamvr_overlay-description = تعرض لوحة تحكم SteamVR نافذة { -app-name } على سطح المكتب.
settings-interface-behavior-steamvr_tracker_alerts = تنبيهات انقطاع اتصال أجهزة التعقب
settings-interface-behavior-steamvr_tracker_alerts-description = عرض تنبيه في الواقع الافتراضي عند انقطاع اتصال جهاز تعقب أو إعادة اتصاله.
settings-interface-behavior-steamvr_hid_tracker_alerts = تضمين أجهزة التعقب من نوع HID
settings-interface-behavior-steamvr_low_battery_alerts = تنبيهات انخفاض شحن بطاريات أجهزة التعقب
settings-interface-behavior-steamvr_calibration_guide = دليل المعايرة في الواقع الافتراضي
settings-interface-behavior-steamvr_calibration_guide-description = اعرض إرشادات المعايرة في النظارة. يمكنك بدء المعايرة من سطح المكتب حتى عند تعطيل تطبيق التراكب.

## Windows installer
installer-group-steamvr = تكامل SteamVR:
installer-group-system = خيارات النظام (يتطلب جدار الحماية وESP صلاحيات المسؤول):
installer-task-steamvr_keep = الإبقاء على برنامج تشغيل SteamVR الحالي دون تغيير (آمن أثناء تشغيل VR)
installer-task-steamvr_install = تثبيت / تحديث وتمكين برنامج تشغيل { -bundled-driver-name } (يعطّل برنامج تشغيل SlimeVR إن وُجد)
installer-task-firewall = إضافة / تحديث استثناءات جدار حماية Windows
installer-task-esp = تثبيت برامج تشغيل USB لأجهزة ESP (لأجهزة تعقب Wi-Fi فقط، ولا تلزم عند استخدام مستقبل)
installer-uninstall-title = إزالة تثبيت { -app-name }
installer-uninstall-desc = اختر أي عناصر إضافية تريد إزالتها عند إلغاء تثبيت { -app-name }. يتم الاحتفاظ بإعداداتك وبيانات المعايرة افتراضياً.
installer-uninstall-purge-label = حذف جميع الإعدادات الشخصية وبيانات التطبيق
installer-uninstall-purge-hint = يزيل ملفات المعايرة، نسب الجسم، نماذج VRM، الإضافات المثبتة، والبيانات المحلية في:
installer-uninstall-firewall-label = إزالة قواعد جدار حماية Windows الخاصة بـ { -app-name }
installer-uninstall-firewall-hint = يتطلب تأكيد صلاحيات المسؤول. لن يؤدي رفض الطلب إلى إلغاء عملية الإزالة.
installer-uninstall-continue = إزالة التثبيت
installer-uninstall-purge-confirm = هل أنت متأكد من أنك تريد حذف جميع إعدادات { -app-name } وملفات المعايرة ونسب الجسم ونماذج VRM والإضافات نهائياً؟ لا يمكن التراجع عن هذا الإجراء.

## Upstream parity & quality additions
settings-serial-clear_pairing = مسح الاقتران
settings-serial-clear_pairing-confirm = هل تريد مسح الاقتران على { $tracker }؟
settings-serial-clear_pairing-loss = سيتم مسح ارتباطات المتتبعات المقترنة المخزنة على هذا الجهاز.
home-sort-label = فرز المتتبعات
home-sort-default = الافتراضي (حسب الجهاز)
home-sort-body_part = جزء الجسم
home-sort-asc = تصاعدي
home-sort-desc = تنازلي
tracker-warmup-label = الاستقرار الحراري
tracker-warmup-startup_hold-short = ابقَ ثابتًا ({ $secs } ث)
tracker-warmup-startup_hold-detail = أبقِ المتتبع ثابتًا لمدة { $secs } ثانية إضافية حتى يستقر انحياز الجيروسكوب بعد التشغيل.
tracker-warmup-cold_start-short = بدء بارد
tracker-warmup-cold_start-detail = تم اكتشاف بدء بارد. أوقف تشغيل المتتبع، دعه يدفأ إلى درجة حرارة الغرفة ثم شغّله مجددًا.
tracker-warmup-warming_up-short = قيد الإحماء ({ $mins } د)
tracker-warmup-warming_up-detail = لم يتأكد استقرار الحرارة بعد (يعمل منذ { $mins } دقيقة). معلوماتي فقط؛ لا تنتظر المعايرة ذلك.
tracker-warmup-stable-short = الحرارة مستقرة
tracker-warmup-stable-detail = استقرت حرارة IMU (التغير < 0.5 °C). معلوماتي فقط.
settings-osc-vmc-avatar-add = إضافة VRM
settings-osc-vmc-avatar-remove = إزالة { $name }
settings-interface-appearance-date_format = تنسيق التاريخ
settings-interface-appearance-date_format-description = يتحكم في كيفية عرض التواريخ في السجلات ومعلومات «حول» وتواريخ بناء البرامج الثابتة.
settings-interface-appearance-date_format-auto = تلقائي ({ $sample })
settings-interface-sounds-custom_title = أصوات تنبيه مخصصة
settings-interface-sounds-custom_description = اختر ملفات صوتية مخصصة (WAV أو OGG أو FLAC أو MP3) لكل إشارة تنبيه.
settings-interface-sounds-default = الافتراضي المدمج
settings-interface-sounds-choose = اختيار
settings-interface-sounds-preview = معاينة الصوت
settings-interface-sounds-reset = إعادة تعيين
settings-interface-sounds-slot-full_reset = إعادة تعيين كاملة
settings-interface-sounds-slot-yaw_reset = إعادة تعيين الانعراج
settings-interface-sounds-slot-mounting_reset = إعادة تعيين التركيب
settings-interface-sounds-slot-countdown = صوت العد التنازلي
settings-interface-sounds-slot-tracking_pause = إيقاف التتبع مؤقتًا
settings-interface-sounds-slot-tracking_play = استئناف التتبع
settings-interface-sounds-slot-mew = نغمة إعادة التعيين
tracker-status-fallback = احتياطي
tracker-detail-drift_rate = معدل انجراف الانعراج
tracker-detail-mounting_axis_offset = انحراف محور التثبيت
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = الإبقاء على مسارات الجذع والساقين عند الانقطاع
settings-routing-fallback-description = يُبقي مخرجات SteamVR وVRChat OSC نشطة لسلاسل الجذع والساقين طالما بقيت أجهزة تتبع متصلة في السلسلة، ويُعطّلها تلقائيًا للذراعين والمرفقين لتتولى اللعبة الحساب.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = تنعيم تكيّفي مع السرعة
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = يقلل تأخر التنعيم أثناء الحركة السريعة مع الحفاظ على التصفية السلسة عند التباطؤ أو السكون.
settings-continuous_calibration-pause_not_upright-label = إيقاف التوسيط مؤقتًا خارج وضع الوقوف/الجلوس
settings-continuous_calibration-pause_not_upright-description = يحافظ على قفل السكون نشطًا، لكنه يوقف توسيط الانعراج أثناء الحركة عند الركوع أو الاستلقاء.
settings-sidebar-diagnostics = تشخيص الاتصال
settings-diagnostics-description = حالة الاتصال المباشرة ومعدلات البيانات وفقدان الحزم وانجراف الانعراج وسجل الانقطاع والتجمد للجلسة الحالية.
settings-diagnostics-summary-title = ملخص الجلسة
settings-diagnostics-uptime = مدة تشغيل الجلسة
settings-diagnostics-active = المتتبعات النشطة
settings-diagnostics-fallback = وضع الاحتياط نشط
settings-diagnostics-drops = الانقطاعات والمشكلات
settings-diagnostics-trackers-title = صحة اتصال المتتبعات
settings-diagnostics-trackers-empty = لم يتم اكتشاف أي متتبعات في هذه الجلسة بعد.
settings-diagnostics-unavailable = تشخيص الاتصال غير متاح من المضيف الحالي.
settings-diagnostics-frozen = متجمد
settings-diagnostics-metric-rssi = الإشارة { $value }
settings-diagnostics-metric-ping = الكمون { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = الفقدان { $value }
settings-diagnostics-tracker-drops = { $count } انقطاعات
settings-diagnostics-events-title = أحداث اتصال الجلسة
settings-diagnostics-events-count = عرض آخر { $count } أحداث
settings-diagnostics-events-empty = لم تُسجل أحداث انقطاع أو مهلة أو تجمد في هذه الجلسة.
settings-diagnostics-clear_events = مسح الأحداث
settings-diagnostics-reason-disconnected = تم قطع الاتصال
settings-diagnostics-reason-timed_out = انتهت المهلة
settings-diagnostics-reason-error = خطأ
settings-diagnostics-reason-occluded = محجوب
settings-diagnostics-reason-frozen = تجمّد الدوران
settings-diagnostics-reason-reconnected = أعيد الاتصال
settings-about-licenses-title = تراخيص المصادر المفتوحة
settings-about-licenses-description = اعرض شروط ترخيص هذا المشروع، وإشعارات SlimeVR-Server الأصلي، والخطوط المضمّنة، وOpenVR SDK.
settings-about-licenses-show = عرض التراخيص
settings-about-licenses-group-project = هذا المشروع
settings-about-licenses-group-upstream = المشروع الأصلي والجهات الخارجية
settings-about-licenses-copy = نسخ
settings-about-licenses-copied = تم النسخ
settings-about-licenses-close = إغلاق
settings-interface-appearance-fallback_font = خطوط احتياطية مخصصة
settings-interface-appearance-fallback_font-description = أسماء خطوط مفصولة بفواصل تُستخدم بعد الخط الرئيسي للرموز غير المتوفرة. اتركه فارغاً لاستخدام الافتراضي.
settings-interface-appearance-fallback_font-placeholder = مثال: Noto Sans Arabic, Segoe UI Emoji
linux_udev-banner-title = لم يتم العثور على قواعد udev لـ USB / HID على Linux
linux_udev-banner-description = قد يفشل فتح مستقبلات SlimeNRF وأجهزة التتبع عبر USB بدون أذونات udev في /etc/udev/rules.d.
linux_udev-banner-show_steps = أمر التثبيت
linux_udev-banner-hide_steps = إخفاء الأمر
linux_udev-banner-dismiss = تجاهل
settings-section-prev = قسم الإعدادات السابق
settings-section-next = قسم الإعدادات التالي
settings-pull_next-hint = اسحب لأعلى للانتقال إلى { $section }
settings-pull_next-release = أفلت للانتقال إلى { $section }
settings-pull_prev-hint = اسحب لأسفل للانتقال إلى { $section }
settings-scroll_prev-hint = واصل التمرير لأعلى للانتقال إلى { $section }
settings-scroll_next-hint = واصل التمرير لأسفل للانتقال إلى { $section }
android-notification-connected = متصل { $count } من المتعقبات
android-notification-idle = لا توجد متعقبات متصلة · يعمل في الخلفية
android-notification-exit = خروج
android-notification-permission-title = إذن إشعارات الخلفية
android-notification-permission-desc = اسمح بالإشعارات ليعرض Android عدد المتعقبات المتصلة وزر «خروج» أثناء تشغيل { -app-name } في الخلفية.
android-notification-permission-status-granted = مسموح
android-notification-permission-status-default = غير ممنوح
android-notification-permission-status-denied = مرفوض
android-notification-permission-request = السماح بالإشعارات
android-notification-permission-open_settings = فتح إعدادات التطبيق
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
settings-continuous_calibration-bypass-label = تعليق تطبيق التصحيحات
settings-continuous_calibration-bypass-description = يوقف تطبيق التصحيحات المتعلَّمة مؤقتًا دون مسح قيم المعايرة المحفوظة أو تعديلها، لتتمكن من المقارنة مع الوضعية غير المصححة.
settings-continuous_calibration-status-badge-bypassed = التصحيحات معلّقة
settings-continuous_calibration-status-text-bypassed = تطبيق التصحيحات معلّق مؤقتًا، مع الاحتفاظ بقيم المعايرة المحفوظة دون تغيير.
settings-continuous_calibration-tracker-bypassed = التصحيحات معلّقة
tracker-continuous_calibration-bypassed = تصحيحات المعايرة المستمرة معلّقة
home-continuous_calibration_bypassed_banner = تصحيحات المعايرة المستمرة معلّقة. انقر لإدارتها
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = إزاحات الألعاب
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
game-offsets-description = عند التفعيل تظهر التعديلات في اللعبة فورًا. يؤدي الإلغاء أو مغادرة الصفحة إلى استعادة القيم المحفوظة.
game-offsets-enabled = استخدام إزاحات اللعبة
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = تعديل إزاحات الألعاب
game-offsets-hip = الورك
game-offsets-chest = الصدر
game-offsets-knee = الركبتان
game-offsets-elbow = المرفقان
game-offsets-foot = القدمان
game-offsets-link = ربط الجانبين
game-offsets-up = أعلى / أسفل
game-offsets-forward = أمام / خلف
game-offsets-knee-hint = تقرّب القيمة الموجبة على محور الأعلى والأسفل النقطة من الورك. يدور المحوران مع الفخذ.
game-offsets-elbow-hint = تقرّب القيمة الموجبة على محور الأعلى والأسفل النقطة من الكتف. يدور المحوران مع العضد.
game-offsets-foot-hint = يبدأ القياس من نهاية مقطع القدم. تحرّك القيم الموجبة النقطة إلى أعلى أو باتجاه أصابع القدم.
game-offsets-torso-hint = تحرّك القيم الموجبة النقطة إلى أعلى أو إلى الأمام بالنسبة إلى الجذع.
game-offsets-reset = إعادة ضبط هذه النقطة
game-offsets-reset-pair = إعادة ضبط الجانبين
game-offsets-apply = حفظ الإزاحات
game-offsets-original = الموضع الأصلي
game-offsets-draft = معاينة
game-offsets-live = مباشر
game-offsets-front = من الأمام
game-offsets-side = من الجانب
game-offsets-lift = ركبة مرفوعة
game-offsets-example = وضعية توضيحية
game-offsets-detail = تكبير
game-offsets-unrouted = لم يُحدّد مخرج للعبة لهذه النقطة
game-offsets-invalid = أدخل قيمة بين ‎−{ $cm } و‎+{ $cm } سم.
game-offsets-failed = تعذّر تطبيق الإزاحات. حاول مرة أخرى.
game-offsets-unavailable = اتصل بخادم التتبع لتعديل الإزاحات.
game-offsets-saved = حُفظت الإزاحات. فعّلها لاستخدامها في اللعبة.
game-offsets-recalibrate = تغيّر الموضع. أعد معايرة تتبع الجسم بالكامل داخل اللعبة.
game-offsets-dirty = تغييرات غير محفوظة
game-offsets-pick = اختر نقطة على الهيكل العظمي أو استخدم الأزرار أعلاه.
game-offsets-proportions-enabled = نسب الجسم في اللعبة
game-offsets-points-enabled = إزاحات نقاط الربط
game-offsets-chain = الهيكل العظمي في اللعبة
game-offsets-arm = نسب الذراع
game-offsets-arm-length = الطول الكلي للذراع
game-offsets-elbow-shift = موضع المرفق
game-offsets-arm-hint = لوضع Height في VRChat. تُقصّر القيم الموجبة العضد وتُطيل الساعد بالمقدار نفسه. يبقى الرسغ في مكانه.
game-offsets-arm-saved = القيمة المحفوظة: { $percent }%
game-offsets-arm-reset = إعادة ضبط نسب الذراع
game-offsets-leg = نسب الساق
game-offsets-knee-shift = ارتفاع الركبة
game-offsets-hip-anchor = مرجع موضع الورك
game-offsets-hip-anchor-desc = 0% منتصف المسافة بين مفصلي الورك، 50% الحوض، 100% أسفل الظهر. فوق 50% يتبع المتتبع جزءًا من دوران أسفل الظهر.
game-offsets-hip-anchor-legs = منتصف المسافة بين مفصلي الورك
game-offsets-hip-anchor-pelvis = الحوض
game-offsets-hip-anchor-waist = أسفل الظهر
game-offsets-hip-anchor-custom = مخصص
game-offsets-hip-position = موضع مرجع الورك
game-offsets-chest-anchor = مرجع موضع الصدر
game-offsets-chest-anchor-desc = اختر موضع متتبع الصدر، ثم اضبط الدوران بشكل مستقل.
game-offsets-chest-anchor-upper = أعلى الصدر
game-offsets-chest-anchor-center = منتصف الصدر
game-offsets-chest-anchor-lower = أسفل الصدر
game-offsets-chest-rotation = وزن دوران أسفل الصدر
game-offsets-chest-rotation-desc = عند 0% يتبع المتتبع دوران أعلى الصدر، وعند 100% يتبع دوران أسفل الصدر.
game-offsets-ankle-mode = طريقة إزاحة الكاحل
game-offsets-ankle-mode-desc = تتبع الإزاحة اتجاه الساق أسفل الركبة افتراضيًا. عند تحريك متتبع القدم وحده، تتبع اتجاه القدم دون تغيير موضع الركبة أو طول الساق.
game-offsets-ankle-mode-skeleton = تعديل الهيكل العظمي في اللعبة
game-offsets-ankle-mode-tracker = تحريك متتبع القدم فقط
game-offsets-ankle-height = ارتفاع الكاحل
game-offsets-ankle-shift = الكاحل للأمام / للخلف
game-offsets-leg-length = الطول الكلي للساق
game-offsets-leg-hint = يعوّض الجذع تغيير طول الساق ليبقى ارتفاع العينين عند الوقوف ثابتًا. خفض ارتفاع الركبة (−) يلائم الأفاتارات ذات الفخذ الأطول والساق السفلية الأقصر (والرفع + بالعكس)، فيُحرّك الركبة عند الثبات على الأرض وكلًّا من الركبة والقدم الحرة عند الثني أو الرفع. تزيح القيم الموجبة موضع الكاحل لأعلى أو للأمام.
game-offsets-torso = نسب الجذع
game-offsets-torso-length = طول الجذع
game-offsets-chest-shift = طول الصدر
game-offsets-shoulder-width = عرض الكتفين
game-offsets-hip-width = عرض الحوض
game-offsets-chest-shift-hint = يُغيّر طول الجذع مقياس الجزء العلوي من الجسم بشكل مستقل عن طول الساق، فيُحرّك الورك والركبتين والكاحلين معًا دون إجبار الركبتين على الانثناء. القيم الموجبة لطول الصدر تُطيل الصدر وتُقصّر الخصر بالمقدار نفسه.
game-offsets-torso-reset = إعادة ضبط نسب الجذع
game-offsets-general = النسب العامة
game-offsets-avatar = نسب هذه الشخصية الافتراضية
game-offsets-avatar-save = حفظ لهذه الشخصية الافتراضية
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = لم يتم التعرّف على أي شخصية افتراضية. تُستخدم النسب العامة.
game-offsets-clear-avatar = مسح نتيجة التعرّف
game-offsets-clear-hint = بعد المسح، تبقى ملفات التعريف المحفوظة ويستمر رصد تغييرات الشخصية الافتراضية.
game-offsets-discarded = تغيّرت الشخصية الافتراضية أو ملف التعريف. أُلغيت التعديلات غير المحفوظة.
game-offsets-edit-general = تعديل النسب العامة
game-offsets-override-kept = بعد الحفظ، ستظل هذه الشخصية الافتراضية تستخدم نسبها الخاصة.
game-offsets-profiles = ملفات تعريف الشخصيات الافتراضية المحفوظة
game-offsets-empty-profiles = لا توجد ملفات تعريف محفوظة للشخصيات الافتراضية.
game-offsets-copy = نسخ النسب إلى المسودة
game-offsets-save-all = حفظ تعديلات الشخصية الافتراضية والتعديلات المشتركة
game-offsets-shared-dirty = تغييرات غير محفوظة تسري على جميع الشخصيات الافتراضية
game-offsets-modes = آخر إعدادات حُفظت في VRChat
game-offsets-reread = إعادة القراءة
game-offsets-modes-hint = يضبط وضع Height حجم الشخصية الافتراضية حسب طولك. وحده وضع Lock Both يستخدم موضع الصدر إلى جانب دورانه.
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
game-offsets-shared = تشترك جميع الشخصيات في مفاتيح الطبقات وموضع متتبعات القدمين. وإزاحات نقاط الربط مشتركة أيضًا بشكل افتراضي.
game-offsets-avatar-points = نقاط ربط خاصة بهذه الشخصية
game-offsets-avatar-points-desc = احفظ الإزاحات لهذه الشخصية فقط. أوقف هذا الخيار لاستعادة الإزاحات المشتركة.
game-offsets-leg-reset = إعادة ضبط نسب الساق
game-offsets-leg-adjusted = { $side }: ضُبط موضع الركبة
game-offsets-leg-fallback = { $side }: تعذّر تحديد موضع الركبة. يُستخدم موضعها الأصلي.
game-offsets-bend = ثني الذراعين
game-offsets-reach = مدّ الذراعين
game-offsets-arm-missing = { $side }: لا يوجد تتبّع للرسغ. يُستخدم موضع المرفق الأصلي.
game-offsets-arm-ambiguous = { $side }: اتجاه المرفق غير واضح. يُستخدم موضع المرفق الأصلي.
game-offsets-arm-gap = { $side }: الرسغ خارج نطاق حركة الذراع في اللعبة بمقدار { $cm } سم. ضُبط المرفق عند أقرب حدّ للحركة.
game-offsets-arm-adjusted = { $side }: ضُبط موضع المرفق
body-check-title = فحص الهيكل العظمي في الواقع الافتراضي
body-check-stop = إيقاف الفحص في الواقع الافتراضي
body-check-joint = قياسات المفاصل
body-check-mount = موضع جهاز التتبع
body-check-controller = وحدة التحكم للقياس
body-check-knee = الركبة · { $side }
body-check-ankle = الكاحل · { $side }
body-check-elbow = المرفق · { $side }
body-check-wrist = الرسغ · { $side }
body-check-hip = الورك · { $side }
body-check-tip = نقطة التلامس (سم)
body-check-axes = انطلاقًا من نقطة أصل وحدة التحكم: ‎+X إلى اليمين، و‎+Y إلى الأعلى، و‎+Z إلى الخلف. طابق النقطة البيضاء مع نقطة التلامس.
body-check-how = أغلق لوحة التحكم. ضع النقطة البيضاء على المفصل أو جهاز التتبع، ثم اضغط على زناد وحدة التحكم نفسها. افتح اللوحة مجددًا لرؤية القياس.
body-check-colors = تُظهر الخطوط السماوية هيكلك العظمي. تشير النقاط الكهرمانية إلى المواضع المقدّرة لأجهزة التتبع والخضراء إلى المواضع المقاسة.
body-check-live = مباشر
body-check-mark = آخر قياس
body-check-values = المسبار { $probe } سم · الهدف { $target } سم · الفرق { $delta } سم
body-check-save = حفظ موضع جهاز التتبع
body-check-clear = استخدام الموضع المقدّر
body-check-saved = الموضع المقاس قيد الاستخدام
body-check-unavailable = استخدم حزمة Windows أو Linux مع تفعيل برنامج تشغيل SteamVR.
body-check-waiting = بانتظار ظهور طبقة SteamVR. شغّل SteamVR واتصل ببرنامج التشغيل.
body-check-head = بانتظار تتبّع نظارة الواقع الافتراضي. استأنف التتبّع وتحقّق من برنامج تشغيل SteamVR.
body-check-hand = حرّك وحدة التحكم المحددة إلى مجال الرؤية.
body-check-tracker = وصّل جهاز تتبّع وعيّنه لهذا الجزء من الجسم ثم أكمل إعادة الضبط.
body-check-busy = أكمل المعايرة لاستئناف الفحص في الواقع الافتراضي.
body-check-error = تعذّر القياس. تحقّق من جهاز التتبّع المحدّد وحاول مجددًا.
body-check-physical = الهيكل العظمي الفعلي (سماوي)
body-check-game = الهيكل العظمي في اللعبة (خطوط وردية متقطعة)
body-check-bindings = نقاط الربط (مربعات صفراء)
body-check-length-help = استخدم وحدة التحكم نفسها ونقطة التلامس نفسها. حدّد طرفي الجزء المراد قياسه من الذراع أو الساق على الجانب نفسه. لقياس العرض، حدّد الكتفين أو مفصلَي الورك. لقياس طول الجذع، حدّد الحافة العلوية لأعلى الصدر والحافة السفلية للحوض (الورك).
body-check-repeat-help = قِس كل نقطة 3 مرات على الأقل للتحقق من اتساق القياسات. تُستخدم آخر 5 قراءات لكل نقطة. تعتمد القياسات دائمًا على الهيكل العظمي الفعلي.
body-check-single = قراءة واحدة
body-check-repeat = قراءات متكررة
body-check-stable = مستقرة
body-check-unstable = غير متسقة
body-check-stats = أقل عدد قراءات لنقطة واحدة: { $count } · أوسع مدى للقراءات: { $spread }
body-check-difference = الفرق بين الجانبين: { $delta }
body-check-preview = معاينة النسب في الواقع الافتراضي
body-check-preview-help = يظهر الهيكل العظمي المقترح باللون الوردي فوق هيكلك الحالي باللون السماوي. أوقف المعاينة لاستعادة إعدادات الهيكل العظمي في اللعبة ونقاط الربط.
body-check-marked = المفاصل المحدّدة: { $joints }
body-check-remeasure = تحقّق من علامتَي المفصلين وأعد القياس.
body-check-reset = مسح العلامات
body-check-confirm = طبّق التغييرات المقترحة. تنطبق أطوال الأطراف على الجانبين.
body-check-apply = تطبيق النسب
body-check-applied = تم تحديث نسب الجسم.
body-check-active = فحص VR قيد التشغيل
body-check-panel-tab = فحص VR
body-check-preview-tab = معاينة ثلاثية الأبعاد
body-check-open-panel = إظهار اللوحة
body-check-hide-panel = إخفاء اللوحة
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
settings-about-build_number = رقم البناء
settings-about-updates-title = تحديثات التطبيق
settings-about-updates-description = تحقق من إصدارات { -app-name } الجديدة دون مقاطعة التتبع.
settings-about-source = الشفرة المصدرية لتطبيق { -app-name }
settings-about-releases = إصدارات التطبيق
settings-about-firmware = برنامج SlimeNRF الثابت
settings-about-tracker_source = شفرة المتتبّع المصدرية
settings-about-receiver_source = شفرة المستقبِل المصدرية
settings-about-firmware_releases = إصدارات البرنامج الثابت
settings-about-link_failed = تعذّر فتح الرابط. انسخ العنوان بدلًا من ذلك.
settings-about-updates-running = الإصدار الحالي: { $version }
settings-about-updates-channel = القناة المشترك بها
settings-about-updates-channel-stable = مستقر
settings-about-updates-channel-beta = تجريبي
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = التبديل إلى { $version }
settings-about-updates-keep = الاحتفاظ بالإصدار الحالي
settings-about-updates-switch_install = التبديل وإعادة التشغيل
settings-about-updates-switch_hint = سيبقى اشتراكك في قناة { $channel } نشطًا في الحالتين.
settings-about-updates-switch_backup = قد لا تتمكن الإصدارات القديمة من قراءة إعداداتك. قبل التبديل، يحفظ { -app-name } نسخة احتياطية من الإعدادات والملفات الشخصية في المجلد channel-backups/.
settings-about-updates-channel-deferred = سيُطبّق تبديل القناة بعد انتهاء التحديث الحالي.
settings-about-updates-auto_check = التحقق من وجود تحديثات عند بدء التشغيل
settings-about-updates-auto_check-description = التحقق من التحديثات عند بدء التشغيل والتنبيه عند توفر إصدار جديد.
settings-about-updates-distribution = نوع التثبيت
settings-about-updates-distribution-windows_installed = مثبّت Windows
settings-about-updates-distribution-standalone = أرشيف محمول
settings-about-updates-distribution-standalone_mixed = مجلد محمول يحتوي على ملفات مستخدم
settings-about-updates-distribution-standalone_readonly = موقع محمول غير قابل للكتابة
settings-about-updates-distribution-managed = مدير الحزم ({ $format })
settings-about-updates-managed-system = النظام
settings-about-updates-distribution-mobile = حزمة تطبيق الجوال
settings-about-updates-distribution-development = بناء تطويري
settings-about-updates-distribution-unknown = تثبيت يدوي
settings-about-updates-check = التحقق من التحديثات
settings-about-updates-checking = جارٍ التحقق من التحديثات…
settings-about-updates-status-unavailable = التحقق التلقائي من التحديثات غير مفعّل في هذا البناء.
settings-about-updates-status-up_to_date = أنت تستخدم أحدث إصدار على قناة { $channel }.
settings-about-updates-status-no_platform = الإصدار { $version } متوفر على قناة { $channel }، ولكن لا توجد حزمة لهذه المنصة بعد.
settings-about-updates-status-available = الإصدار { $version } متوفر على قناة { $channel }.
settings-about-updates-status-downloading = جارٍ تنزيل { $version }…
settings-about-updates-status-ready = تم التحقق من الإصدار { $version } وهو جاهز للتثبيت.
settings-about-updates-status-installing = جارٍ التحضير لتثبيت { $version } وإعادة التشغيل…
settings-about-updates-status-failed = فشل التحديث: { $reason }
settings-about-updates-notes_title = ملاحظات الإصدار
settings-about-updates-notes_empty = لم تُضمَّن ملاحظات إصدار لهذا الإصدار.
settings-about-updates-download = تنزيل التحديث
settings-about-updates-cancel = إلغاء التنزيل
settings-about-updates-retry = إعادة المحاولة
settings-about-updates-install_restart = التحديث وإعادة التشغيل
settings-about-updates-status-unpublished = أنت مشترك في قناة { $channel }. لم يُنشر فيها أي إصدار بعد.
settings-about-updates-status-older = تستخدم الإصدار { $current }، والمتوفر في قناة { $channel } هو { $version }. احفظ نسخة احتياطية من الإعدادات أولًا، فقد يتعذّر على الإصدارات الأقدم قراءتها.
settings-about-updates-open_download = فتح صفحة الإصدار
settings-about-updates-wait = انتظار التحديث التالي
settings-about-updates-switch_download = تنزيل للتبديل
settings-about-updates-android_older = قد يمنع Android هذا التثبيت. أبقِ التطبيق على جهازك وانتظر إصدارًا متوافقًا.
settings-about-updates-portable_older = فكّ ضغط الأرشيف في مجلد جديد.
settings-about-updates-manual_mixed = يحتوي هذا المجلد على ملفات إضافية ({ $files }) خارج الأرشيف الموزّع. نزّل الإصدار { $version } واستخرجه في مجلد جديد حتى لا تُستبدل ملفاتك.
settings-about-updates-manual_readonly = لا يمكن للتطبيق التحديث في هذا الموقع. نزّل الإصدار { $version } واستخرجه في موقع قابل للكتابة أو حدّث بصلاحيات المسؤول.
settings-about-updates-manual_managed = حدّث عبر { $format }.
settings-about-updates-manual_unknown = الاستبدال التلقائي معطّل لهياكل المجلدات غير المعروفة. نزّل الإصدار { $version } واستخرجه في مجلد منفصل.
settings-about-updates-blocked = أنهِ المهام النشطة قبل إعادة التشغيل للتحديث: { $reason }
settings-about-updates-blocker-bvh = تسجيل BVH قيد التقدم
settings-about-updates-blocker-motion = تسجيل الحركة قيد التقدم
settings-about-updates-blocker-calibration = المعايرة قيد التقدم
settings-about-updates-blocker-firmware = تحديث البرنامج الثابت قيد التقدم
settings-about-updates-blocker-steamvr = جلسة SteamVR نشطة
settings-about-updates-confirm_trackers-title = إعادة التشغيل لتثبيت { $version }؟
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] يوجد متعقب واحد متصل حاليًا. سيؤدي التحديث إلى إيقاف التتبع مؤقتًا وإعادة تشغيل { -app-name }.
    [two] يوجد متعقبان متصلان حاليًا. سيؤدي التحديث إلى إيقاف التتبع مؤقتًا وإعادة تشغيل { -app-name }.
    [few] يوجد { $count } متعقبات متصلة حاليًا. سيؤدي التحديث إلى إيقاف التتبع مؤقتًا وإعادة تشغيل { -app-name }.
    [many] يوجد { $count } متعقبًا متصلًا حاليًا. سيؤدي التحديث إلى إيقاف التتبع مؤقتًا وإعادة تشغيل { -app-name }.
    *[other] يوجد { $count } متعقب متصل حاليًا. سيؤدي التحديث إلى إيقاف التتبع مؤقتًا وإعادة تشغيل { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = التحديث وإعادة التشغيل
settings-about-updates-confirm_trackers-cancel = متابعة التتبع
settings-about-updates-previous_error-title = لم يكتمل التحديث السابق
settings-about-updates-previous_error-dismiss = تجاهل
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = تم تنزيل { $received }
settings-about-updates-package_status = الغلاف { $shellVersion } (البناء { $shellBuild }) · الحزمة { $packageVersion } (البناء { $packageBuild })
settings-about-updates-fast_ota_badge = تحديث سريع
settings-about-updates-fast_ota_notice = تحديث حزمة خفيف يُطبَّق بعد إعادة تشغيل سريعة دون تشغيل برنامج التثبيت.
settings-about-updates-package_next_launch = جاهز — سيُطبَّق عند التشغيل التالي.
settings-about-updates-package_ready_notice = تم تنزيل هذا التحديث وسيُطبَّق تلقائيًا عند التشغيل التالي.
settings-about-updates-staged_package_notice = تم تنزيل الحزمة { $version } من قناة { $channel } بالفعل وستُفعَّل عند التشغيل التالي.
settings-about-updates-extensions_staged =
    { $count ->
    [one] تم تجهيز تحديث واحد لملحق وسيُطبَّق عند التشغيل التالي.
    [two] تم تجهيز تحديثين للملحقات وسيُطبَّقان عند التشغيل التالي.
    [few] تم تجهيز { $count } تحديثات للملحقات وستُطبَّق عند التشغيل التالي.
    *[other] تم تجهيز { $count } تحديثًا للملحقات وستُطبَّق عند التشغيل التالي.
    }
app_update-title = تحديث البرنامج
app_update-ready-title = التحديث جاهز
app_update-target_version = الإصدار المستهدف { $version }
app_update-download_size = حجم التنزيل { $size }
app_update-later = لاحقًا
app_update-downloading-heading = جارٍ تنزيل التحديث…
app_update-downloading-continue_running = يستمر { -app-name } في العمل أثناء التنزيل والتحقق.
app_update-download_background = التنزيل في الخلفية
app_update-ready-question = هل تريد إعادة التشغيل الآن لتثبيت الإصدار الجديد؟
app_update-ready-later_hint = إذا انتظرت، فسيبقى التحديث الذي تم تنزيله جاهزًا للتثبيت في أي وقت.
app_update-ready-not_now = ليس الآن
app_update-restart_later = إعادة التشغيل لاحقًا
app_update-ready-restart_now = إعادة التشغيل والتثبيت
app_update-steamvr_deferred_notice = SteamVR قيد التشغيل. سيتم تحديث { -app-name } وإعادة تشغيله الآن؛ وإذا تغير برنامج تشغيل OpenVR فسيكتمل تحديثه تلقائيًا بعد إغلاق SteamVR.
topbar-update-available = تحديث { $version }
topbar-announcements = الإعلانات
topbar-announcements-unread = الإعلانات ({ $count } غير مقروء)
announcements-title = الإعلانات
announcements-unread_badge = { $count } غير مقروء
announcements-mark_all_read = تحديد الكل كمقروء
announcements-refresh = تحديث
announcements-close = إغلاق
announcements-unread_section = غير مقروء ({ $count })
announcements-read_section = المقروءة ({ $count })
announcements-collapse = طي
announcements-expand = توسيع
announcements-mark_read = تحديد كمقروء
announcements-read_badge = مقروء
announcements-new_badge = جديد
announcements-back = رجوع
announcements-empty = لا توجد إعلانات بعد.
announcements-loading = جارٍ تحميل الإعلانات…
announcements-error = تعذر تحديث الإعلانات: { $error }
announcements-retry = إعادة المحاولة
announcements-category-event = فعالية
announcements-category-notice = إشعار
announcements-category-update = تحديث
announcements-category-maintenance = صيانة
announcements-action_error = تعذر حفظ حالة القراءة: { $error }
settings-sidebar-plugins = الإضافات
settings-plugins-panels_description = لوحات الإعدادات المقدمة من الإضافات النشطة.
settings-plugins-panel_error = تعذّر عرض لوحة الإضافة: { $error }
settings-plugins-panel_retry = إعادة المحاولة
settings-plugins-page_unavailable = صفحة الإضافة هذه غير متاحة.
settings-plugins-page_back = العودة إلى الصفحة الرئيسية
settings-plugins-enabled = مفعّلة
settings-plugins-runtime-title = امتدادات NSH المحمّلة
settings-plugins-runtime-empty = لا توجد امتدادات NSH محمّلة في هذه الجلسة.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = تحديث
settings-plugins-state-running = قيد التشغيل
settings-plugins-state-trial = تجريبي
settings-plugins-state-incompatible = غير متوافقة
settings-plugins-state-failed = فشل
settings-plugins-state-unknown = مجهول
settings-plugins-state-disabled = معطّل
settings-plugins-state-paused = متوقف مؤقتًا
settings-plugins-requires-extension = متوقف مؤقتًا — يتطلب تفعيل { $id }.
settings-plugins-state-pending = يبدأ العمل عند التشغيل التالي
settings-plugins-runtime-restart_hint = يسري مفعول تثبيت الإضافة أو تحديثها أو تمكينها أو تعطيلها أو إزالتها بعد إعادة تشغيل { -app-name }.
settings-plugins-runtime-restart = إعادة التشغيل الآن
settings-plugins-uninstall = إلغاء التثبيت
settings-plugins-uninstall-cancel = إلغاء
settings-plugins-uninstall-confirm = هل تريد إلغاء تثبيت { $id }؟ ستُحذف ملفاته من هذا الجهاز.
settings-plugins-install-title = تثبيت إضافة
settings-plugins-install-description = أفلت حزمة إضافة موقّعة هنا، أو اختر ملفًا. يمكن للإضافة فعل كل ما تستطيع { -app-name } فعله، لذا ثبّت فقط الحزم الموقّعة من جهة تثق بها. تتفعّل فورًا بعد التأكيد.
settings-plugins-install-drop_hint = أفلت حزمة إضافة (.nshpkg) هنا
settings-plugins-install-choose = اختيار حزمة…
settings-plugins-install-filter = حزمة إضافة NSH ‏(.nshpkg)
settings-plugins-install-confirm = هل تريد تثبيت { $name }؟
settings-plugins-install-confirm_detail = { $id }، الإصدار { $version } (البناء { $build }). موقّعة بموجب الجذر { $signer }. تتفعّل فورًا بعد التأكيد.
settings-plugins-install = تثبيت
settings-plugins-runtime-dev_restart_hint = أعد تشغيل { -app-name } يدويًا لتطبيق تغييرات الإضافات.
settings-plugins-restart-blocked_update = انتظر اكتمال تحديث التطبيق قبل إعادة التشغيل.
settings-plugins-state-uninstalling = ستتم الإزالة عند إعادة التشغيل
settings-plugins-state-disabling = سيتم التعطيل عند إعادة التشغيل
settings-plugins-state-updating = سيتم التحديث عند إعادة التشغيل
settings-plugins-install-too_large = يتجاوز الملف المحدد حد حجم الحزمة البالغ { $maxMb } ميجابايت.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = إدارة الأجهزة حاليًا في المرحلة التجريبية، ولا تزال ميزات التحكم في المستقبل ومعايرة المستشعرات وتحديثات البرامج الثابتة قيد التحسين. يرجى التحقق من حالة الجهاز قبل التحديث أو إعادة الضبط أو إلغاء الاقتران.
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
devices-tracker-write-only-settings = أوامر متقدمة للمتتبّع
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
devices-cal-accel-guide = ثبّت المتتبّع في 18 وضعية مختلفة بأي ترتيب، مثلًا على أوجهه الـ6 وحوافه الـ12. انتظر تسجيل كل وضعية قبل الانتقال إلى التالية.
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
devices-fw-reconcile-offline = لا يزال جهاز الاستقبال يعيد التشغيل أو غير متصل. انتظر لحظة وتحقق مرة أخرى.
devices-fw-reconcile-same-build = جهاز الاستقبال متصل ويعمل بالإصدار { $version } المطابق للإصدار السابق. إذا أعدت تثبيت نفس البرنامج الثابت، فقد اكتمل التحديث بالفعل.
devices-fw-reconcile-same-build-generic = جهاز الاستقبال متصل ويعمل بنفس إصدار البرنامج الثابت السابق. إذا أعدت تثبيت نفس البرنامج الثابت، فقد اكتمل التحديث بالفعل.
devices-fw-reconcile-unconfirmed = تعذر تأكيد التفعيل بعد. تحقق من إصدار البرنامج الثابت لجهاز الاستقبال أدناه أو حاول مرة أخرى.
devices-fw-reconcile-dismiss = تعيين كمتحقق منه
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
devices-fw-usb-guide = وصّل الجهاز عبر USB. لاستخدام UF2، فعّل وضع تحديث البرنامج الثابت (DFU) وانتظر ظهور محرك الأقراص.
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
devices-fw-usb-opendfu = لاستخدام OpenDFU، ضع جهاز الاستقبال في وضع DFU. اختر ملف ‎.hex المناسب للوحة وتأكد من اختيار منفذ USB الصحيح.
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
devices-cal-3d-mag-legend = الأخضر: مكتمل · السماوي: الاتجاه الحالي ومساره · الرمادي: متبقٍّ
devices-cal-3d-gyro-legend = X: أحمر · Y: أخضر · Z: أزرق. عند بدء التدوير، يتوافق المحور ثلاثي الأبعاد مع اتجاه الدوران.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = المتصل: { $online } · المحدد: { $selected }
devices-fw-select-all = تحديد كل المتتبّعات المتصلة
devices-fw-clear-selection = إلغاء التحديد
devices-fw-reading = جارٍ قراءة معلومات البرنامج الثابت…
devices-fw-unavailable = معلومات البرنامج الثابت غير متاحة
devices-fw-offline = في وضع السكون / غير متصل
devices-fw-matched-label = تمت المطابقة
devices-fw-sleeping =
    { $count ->
    [one] هناك متتبّع واحد في وضع السكون. أيقظه ليُكتشف تلقائيًا للتحديث اللاسلكي.
    *[other] عدد المتتبّعات في وضع السكون: { $count }. أيقظها لتُكتشف تلقائيًا للتحديث اللاسلكي.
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
devices-fw-usb-empty = وصّل جهاز USB في وضع UF2 أو OpenDFU.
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
devices-tab-active = { $label } · قيد التنفيذ
devices-dismiss = إغلاق
devices-row-more = إجراءات إضافية للجهاز { $name }
devices-pair-slots = خانات الاقتران المستخدمة: { $used } من { $max }
devices-channel-invalid-range = أدخل عددًا صحيحًا من { $min } إلى { $max }.
devices-channel-invalid-excluded = يستبعد جهاز الاستقبال القناة { $channel }.
devices-channel-filled = تم إدخال رقم القناة { $channel }. طبّق الإعداد للانتقال إليها.
devices-channel-clear-warning = سيُلغى تثبيت القناة ويعود جهاز الاستقبال إلى اختيار القناة تلقائيًا أو استخدام القناة الافتراضية. قد ينقطع اتصال أجهزة التعقب للحظات ثم يعود.
devices-fw-select-first = حدّد جهازًا واحدًا على الأقل من القائمة على اليسار لتنزيل البرنامج الثابت ومطابقته مع الأجهزة المحددة.
devices-fw-clear-finished = مسح التحديثات المكتملة
devices-fw-active-title = تحديثات البرنامج الثابت الجارية
devices-fw-group-trackers =
    { $count ->
    [zero] لا توجد أجهزة تعقب
    [one] جهاز تعقب واحد
    [two] جهازا تعقب
    [few] { $count } أجهزة تعقب
    [many] { $count } جهاز تعقب
    *[other] { $count } جهاز تعقب
    }
devices-cal-batch-select-all = تحديد الكل
devices-cal-batch-clear = إلغاء التحديد
devices-cal-batch-progress = الجهاز { $current } من { $total }
devices-cal-manual-section = ضبط إزاحات الحساسية يدويًا
devices-cal-mag-disabled-hint = المقياس المغناطيسي متوقف حاليًا. شغّله قبل المعايرة.
devices-cal-3d-idle = لم تبدأ المعايرة بعد · ابدأ المعايرة لتسجيل التقدم
devices-cal-3d-recording = جارٍ تسجيل التقدم
devices-cal-3d-done = تم بلوغ مستوى التغطية المطلوب
devices-cal-phase-identify = جارٍ التعرّف على جهاز التعقب…
devices-cal-phase-wait-still = أبقِ جهاز التعقب ثابتًا…
devices-cal-phase-retrim = جارٍ تكرار الضبط الدقيق للمستشعر…
devices-cal-phase-collect = جارٍ جمع عينات المعايرة…
devices-cal-phase-wait-pose = ضع جهاز التعقب في الوضعية { $pose } من أصل 18 وأبقِه ثابتًا
devices-cal-phase-capture-pose = جارٍ تسجيل الوضعية { $pose } من أصل 18…
devices-cal-phase-pose-done = عدد الوضعيات المسجّلة: { $count } من أصل 18
devices-cal-phase-retry = جارٍ إعادة محاولة تنفيذ خطوة المعايرة…
devices-cal-phase-wait-rotation = ابدأ بتدوير جهاز التعقب حول المحور المحدد
devices-cal-phase-record-rotation = جارٍ تسجيل الدوران…
devices-cal-phase-fit = جارٍ حساب معاملات المعايرة…
devices-cal-phase-freeze = جارٍ تثبيت نموذج المعايرة…
devices-cal-phase-validate = جارٍ التحقق من صحة المعايرة…
devices-cal-phase-probation = جارٍ التحقق من الاستقرار…
devices-cal-phase-apply-pending = جارٍ تطبيق المعايرة…
devices-cal-phase-confirm = جارٍ تأكيد المعايرة…
devices-cal-phase-storage = جارٍ حفظ المعايرة في ذاكرة الفلاش…
devices-cal-phase-coverage = جارٍ قياس تغطية المجال المغناطيسي…
devices-dev-hid-paused = متوقف مؤقتًا
devices-dev-hid-clear = مسح القائمة
devices-dev-hid-reset-filters = إعادة ضبط عوامل التصفية
devices-dev-hid-cat-pose = الوضعية
devices-dev-hid-cat-info = المعلومات
devices-dev-hid-cat-status = الحالة
devices-dev-hid-cat-registration = التسجيل
devices-dev-hid-cat-command = الأمر
devices-dev-hid-cat-commandAck = تأكيد استلام الأمر (ACK)
devices-dev-hid-cat-trackerEvent = حدث جهاز التعقب
devices-dev-hid-cat-firmwareInfo = معلومات البرنامج الثابت
devices-dev-hid-cat-ota = التحديث اللاسلكي (OTA)
devices-dev-hid-cat-console = وحدة التحكم
devices-dev-hid-cat-other = أخرى
devices-dev-raw-recording = جارٍ التقاط البيانات
devices-dev-raw-copy-path = نسخ المسار
devices-dev-raw-slot-paired = الخانة رقم { $slot } · { $name }
devices-dev-vqf-unsaved = تغييرات لم تُطبّق بعد
devices-dev-vqf-discard = تجاهل التغييرات
devices-dev-vqf-yaml-dirty-hint = طبّق التغييرات المعلّقة أو تجاهلها قبل استيراد ملفات YAML أو تصديرها.
devices-dev-vqf-legend-lines = الخطوط:
devices-dev-vqf-legend-bands = المناطق المظللة:
devices-pair-full = جميع الفتحات ({ $max }) مستخدمة. قم بإلغاء اقتران متتبع لإتاحة فتحة.
devices-pair-identify-hint = أوقف الاقتران لتحديد المتتبعات الجديدة.
devices-channel-use-current = إظهار القناة المُبلَّغ عنها
devices-cal-retry = إعادة المحاولة
devices-cal-mag-unconfirmed = لم يؤكد المتتبع تغيير مقياس المغناطيسية. تحقق من المفتاح ثم أعد المحاولة.
devices-fw-receiver-selected = تم تحديد المستقبل
devices-dev-raw-slot-offline = الفتحة #{ $slot } · { $name } (غير متصل)
devices-dev-raw-disconnected = تم فصل { $serial }
devices-dev-raw-manual-slot = فتحة يدوية
devices-dev-vqf-replace = سيؤدي تحميل تسجيل آخر إلى تجاهل إعدادات VQF غير المطبَّقة.
devices-dev-vqf-discard-load = تجاهل وتحميل
devices-fw-cancel-batch = إلغاء الدفعة
devices-pair-target-reached = تم بلوغ العدد المستهدف. اختر «إيقاف الاقتران» للإنهاء.
devices-wifi-forget-warning = سيؤدي نسيان جهاز Wi-Fi هذا إلى إزالة جميع مستشعراته وحذف تعيينات الجسم واتجاهات التثبيت والأسماء المحفوظة لها.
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

settings-plugins-device_action-unknown_actor = إضافة
settings-plugins-device_action-confirm_title = هل تريد السماح بـ "{ $action }"؟
settings-plugins-device_action-confirm_description = تريد { $actor } تنفيذ "{ $action }" على { $target }.
settings-plugins-device_action-confirm_allow = سماح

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
