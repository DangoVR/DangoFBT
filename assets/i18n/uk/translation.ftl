# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Підключення до сервера
websocket-connection_lost = З'єднання з сервером втрачено. Повторне підключення...
websocket-connection_lost-desc = Схоже, сервер { -app-name } аварійно завершив роботу. Перевірте журнали та перезапустіть програму.
startup-port-in-use = Порт трекерів зайнятий
startup-port-busy = Закрийте застосунок, який використовує цей порт, і спробуйте ще раз.
startup-slimevr-running = Цей порт використовує SlimeVR Server. Якщо закрити програму, відстеження в SlimeVR перерветься.
startup-close-slimevr = Закрити SlimeVR Server і спробувати ще раз
startup-closing-slimevr = Завершення роботи SlimeVR Server…
startup-close-slimevr-failed = Не вдалося закрити SlimeVR Server. Закрийте його вручну й спробуйте ще раз.
websocket-timedout = Не вдалося підключитися до сервера
websocket-timedout-desc = Схоже, сервер { -app-name } аварійно завершив роботу або вичерпав час очікування. Перевірте журнали та перезапустіть програму.
websocket-report-question = Допоможіть нам виправити це, надіславши звіт про помилку.
websocket-report-send = Надіслати звіт
websocket-report-sent = Звіт надіслано. Дякуємо!
websocket-error-close = Вийти з { -app-name }
websocket-error-logs = Відкрити теку журналів

## Update notification
version_update-title = Доступна нова версія: { $version }
version_update-description = Натискання "{ version_update-update }" почнеться завантаження { -app-name } installer.
version_update-update = Оновлення
version_update-close = Закрити

## Tips
tips-find_tracker = Не знаєте який трекер вибирати? Потрясіть трекер і він підсвітить відповідний пункт.
tips-do_not_move_heels = Переконайтеся, що не рухаєте п'ятами під час запису!
tips-file_select = Перетягніть файли для використання або <u>знайдіть</u>.
tips-failed_webgl = Не вдалося ініціалізувати WebGL.

## Units
unit-meter = Метр
unit-foot = Фут
unit-inch = Дюйм
unit-cm = см

## Dropdown
dropdown_select-all = Вибрати все
dropdown_unselect-all = Зняти вибір

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Показати пароль
input-password-hide = Приховати пароль

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Очистити файл
file_input-clear_folder = Очистити теку

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Відкрити документацію
titlebar-search = Пошук
titlebar-settings = Відкрити налаштування
titlebar-update = Завантажити оновлення
titlebar-minimize = Згорнути
titlebar-maximize = Розгорнути
titlebar-close = Закрити
titlebar-profiles = Профілі
titlebar-profiles-tooltip = Перемикання профілів налаштувань і користувача
titlebar-profiles-settings = Налаштування
titlebar-profiles-user = Користувач
titlebar-profiles-manage = Керування профілями

## Body parts
body_part-NONE = Не призначено
body_part-HEAD = Голова
body_part-NECK = Шия
body_part-RIGHT_SHOULDER = Праве плече
body_part-RIGHT_UPPER_ARM = Права верхня частина руки
body_part-RIGHT_LOWER_ARM = Права нижня частина руки
body_part-RIGHT_HAND = Права рука
body_part-RIGHT_UPPER_LEG = Праве стегно
body_part-RIGHT_LOWER_LEG = Права щиколотка
body_part-RIGHT_FOOT = Права нога
body_part-UPPER_CHEST = Верхня частина грудей
body_part-LOWER_CHEST = Нижня частина грудей
body_part-UPPER_WAIST = Верхня частина талії
body_part-LOWER_WAIST = Нижня частина талії
body_part-HIP = Стегно
body_part-LEFT_SHOULDER = Ліве плече
body_part-LEFT_UPPER_ARM = Ліва верхня частина руки
body_part-LEFT_LOWER_ARM = Ліва нижня частина руки
body_part-LEFT_HAND = Ліва рука
body_part-LEFT_UPPER_LEG = Ліве стегно
body_part-LEFT_LOWER_LEG = Ліва щиколотка
body_part-LEFT_FOOT = Ліва нога
body_part-LEFT_THUMB_METACARPAL = Лівий великий палець (п'ясток)
body_part-LEFT_THUMB_PROXIMAL = Лівий великий палець (проксимальна фаланга)
body_part-LEFT_THUMB_DISTAL = Лівий великий палець (дистальна фаланга)
body_part-LEFT_INDEX_PROXIMAL = Лівий вказівний палець (проксимальна фаланга)
body_part-LEFT_INDEX_INTERMEDIATE = Лівий вказівний палець (середня фаланга)
body_part-LEFT_INDEX_DISTAL = Лівий вказівний палець (дистальна фаланга)
body_part-LEFT_MIDDLE_PROXIMAL = Лівий середній палець (проксимальна фаланга)
body_part-LEFT_MIDDLE_INTERMEDIATE = Лівий середній палець (середня фаланга)
body_part-LEFT_MIDDLE_DISTAL = Лівий середній палець (дистальна фаланга)
body_part-LEFT_RING_PROXIMAL = Лівий безіменний палець (проксимальна фаланга)
body_part-LEFT_RING_INTERMEDIATE = Лівий безіменний палець (середня фаланга)
body_part-LEFT_RING_DISTAL = Лівий безіменний палець (дистальна фаланга)
body_part-LEFT_LITTLE_PROXIMAL = Лівий мізинець (проксимальна фаланга)
body_part-LEFT_LITTLE_INTERMEDIATE = Лівий мізинець (середня фаланга)
body_part-LEFT_LITTLE_DISTAL = Лівий мізинець (дистальна фаланга)
body_part-RIGHT_THUMB_METACARPAL = Правий великий палець (п'ясток)
body_part-RIGHT_THUMB_PROXIMAL = Правий великий палець (проксимальна фаланга)
body_part-RIGHT_THUMB_DISTAL = Правий великий палець (дистальна фаланга)
body_part-RIGHT_INDEX_PROXIMAL = Правий вказівний палець (проксимальна фаланга)
body_part-RIGHT_INDEX_INTERMEDIATE = Правий вказівний палець (середня фаланга)
body_part-RIGHT_INDEX_DISTAL = Правий вказівний палець (дистальна фаланга)
body_part-RIGHT_MIDDLE_PROXIMAL = Правий середній палець (проксимальна фаланга)
body_part-RIGHT_MIDDLE_INTERMEDIATE = Правий середній палець (середня фаланга)
body_part-RIGHT_MIDDLE_DISTAL = Правий середній палець (дистальна фаланга)
body_part-RIGHT_RING_PROXIMAL = Правий безіменний палець (проксимальна фаланга)
body_part-RIGHT_RING_INTERMEDIATE = Правий безіменний палець (середня фаланга)
body_part-RIGHT_RING_DISTAL = Правий безіменний палець (дистальна фаланга)
body_part-RIGHT_LITTLE_PROXIMAL = Правий мізинець (проксимальна фаланга)
body_part-RIGHT_LITTLE_INTERMEDIATE = Правий мізинець (середня фаланга)
body_part-RIGHT_LITTLE_DISTAL = Правий мізинець (дистальна фаланга)
body_part-LEFT_BIG_TOE = Лівий великий палець ноги
body_part-LEFT_INDEX_TOE = Лівий другий палець ноги
body_part-LEFT_MIDDLE_TOE = Лівий середній палець ноги
body_part-LEFT_RING_TOE = Лівий четвертий палець ноги
body_part-LEFT_LITTLE_TOE = Лівий мізинець ноги
body_part-RIGHT_TOES = Пальці правої ноги
body_part-RIGHT_BIG_TOE = Правий великий палець ноги
body_part-RIGHT_INDEX_TOE = Правий другий палець ноги
body_part-RIGHT_MIDDLE_TOE = Правий середній палець ноги
body_part-RIGHT_RING_TOE = Правий четвертий палець ноги
body_part-RIGHT_LITTLE_TOE = Правий мізинець ноги

## Proportions
skeleton_bone-NONE = Нічого
skeleton_bone-NECK = Довжина шиї
skeleton_bone-NECK-desc = Це відстань від середини голови до основи шиї.
    Щоб налаштувати її, кивайте головою вгору-вниз або нахиляйте її вліво-вправо
    та змінюйте значення, доки рух інших трекерів не стане непомітним.
skeleton_bone-torso_group = Довжина тулуба
skeleton_bone-torso_group-desc = Це відстань від основи шиї до стегон.
    Щоб налаштувати її, станьте рівно й змінюйте значення, доки ваші віртуальні стегна не вирівняються з реальними.
skeleton_bone-UPPER_CHEST = Довжина верхньої частини грудей
skeleton_bone-UPPER_CHEST-desc = Це відстань від основи шиї до середини грудей.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-torso_group }», а потім змінюйте значення в різних позах
    (сидячи, нахилившись, лежачи тощо), доки віртуальний хребет не збігатиметься з вашим реальним.
skeleton_bone-LOWER_CHEST = Довжина нижньої частини грудей
skeleton_bone-LOWER_CHEST-desc = Це відстань від середини грудей до середини хребта.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-torso_group }», а потім змінюйте значення в різних позах
    (сидячи, нахилившись, лежачи тощо), доки віртуальний хребет не збігатиметься з вашим реальним.
skeleton_bone-UPPER_WAIST = Довжина верхньої частини талії
skeleton_bone-UPPER_WAIST-desc = Це відстань від середини хребта до точки трохи вище пупка.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-torso_group }», а потім змінюйте значення в різних позах
    (сидячи, нахилившись, лежачи тощо), доки віртуальний хребет не збігатиметься з вашим реальним.
skeleton_bone-LOWER_WAIST = Довжина нижньої частини талії
skeleton_bone-LOWER_WAIST-desc = Це відстань від точки трохи вище пупка до точки трохи нижче нього.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-torso_group }», а потім змінюйте значення в різних позах
    (сидячи, нахилившись, лежачи тощо), доки віртуальний хребет не збігатиметься з вашим реальним.
skeleton_bone-HIP = Довжина стегна
skeleton_bone-HIP-desc = Це відстань від точки трохи нижче пупка до стегон.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-torso_group }», а потім змінюйте значення в різних позах
    (сидячи, нахилившись, лежачи тощо), доки віртуальний хребет не збігатиметься з вашим реальним.
skeleton_bone-HIPS_WIDTH = Ширина стегон
skeleton_bone-HIPS_WIDTH-desc = Це відстань між основами ваших ніг.
    Щоб налаштувати її, виконайте повне скидання, стоячи з прямими ногами, і змінюйте значення,
    доки віртуальні ноги не вирівняються з реальними по горизонталі.
skeleton_bone-leg_group = Довжина ніг
skeleton_bone-leg_group-desc = Це відстань від стегон до стоп.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-torso_group }», а потім змінюйте значення,
    доки віртуальні стопи не будуть на одному рівні з реальними.
skeleton_bone-UPPER_LEG = Довжина верхньої частини ноги
skeleton_bone-UPPER_LEG-desc = Це відстань від стегон до колін.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-leg_group }», а потім змінюйте значення,
    доки віртуальні коліна не будуть на одному рівні з реальними.
skeleton_bone-LOWER_LEG = Довжина гомілки
skeleton_bone-LOWER_LEG-desc = Це відстань від колін до щиколоток.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-leg_group }», а потім змінюйте значення,
    доки віртуальні коліна не будуть на одному рівні з реальними.
skeleton_bone-FOOT_DISTANCE = Висота щиколотки
skeleton_bone-FOOT_DISTANCE-desc = Вертикальна відстань від осі щиколотки до підлоги.
skeleton_bone-FOOT_LENGTH = Довжина стопи
skeleton_bone-FOOT_LENGTH-desc = Це відстань від щиколоток до пальців ніг.
    Щоб налаштувати її, станьте навшпиньки та змінюйте значення, доки віртуальні стопи не залишатимуться на місці.
skeleton_bone-FOOT_SHIFT = Зміщення стопи
skeleton_bone-FOOT_SHIFT-desc = Це горизонтальна відстань від коліна до щиколотки.
    Вона зміщує точку прив'язки стоп для сумісності з різними скелетами аватарів.
    Щоб налаштувати її, після калібрування в грі нахиліть стопу вниз. Якщо нога при цьому опускається —
    збільште значення; якщо піднімається — зменште. Не забудьте повторно відкалібруватися після зміни.
skeleton_bone-SHOULDERS_DISTANCE = Відстань між плечима
skeleton_bone-SHOULDERS_DISTANCE-desc = Це вертикальна відстань від основи шиї до плечей.
    Щоб налаштувати її, задайте для «{ skeleton_bone-UPPER_ARM }» значення 0 і змінюйте цей параметр,
    доки віртуальні ліктьові трекери не вирівняються по вертикалі з вашими реальними плечима.
skeleton_bone-SHOULDERS_WIDTH = Ширина плечей
skeleton_bone-SHOULDERS_WIDTH-desc = Це горизонтальна відстань між плечима.
    Щоб налаштувати її, задайте для «{ skeleton_bone-UPPER_ARM }» значення 0 і змінюйте цей параметр,
    доки віртуальні ліктьові трекери не вирівняються по горизонталі з вашими реальними плечима.
skeleton_bone-arm_group = Довжина рук
skeleton_bone-arm_group-desc = Це відстань від плечей до зап'ясть.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-SHOULDERS_DISTANCE }», задайте для «{ skeleton_bone-HAND }» значення 0,
    а потім змінюйте цей параметр, доки трекери кистей не вирівняються з вашими зап'ястями.
skeleton_bone-UPPER_ARM = Довжина верхньої частини руки
skeleton_bone-UPPER_ARM-desc = Це відстань від плечей до ліктів.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-arm_group }», а потім змінюйте значення,
    доки ліктьові трекери не вирівняються з вашими реальними ліктями.
skeleton_bone-LOWER_ARM = Довжина нижньої частини руки
skeleton_bone-LOWER_ARM-desc = Це відстань від ліктів до зап'ясть.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-arm_group }», а потім змінюйте значення,
    доки ліктьові трекери не вирівняються з вашими реальними ліктями.
skeleton_bone-HAND = Довжина кисті
skeleton_bone-HAND-desc = Це відстань від зап'ясть до кісточок пальців.
    Щоб налаштувати її, спочатку правильно виставте «{ skeleton_bone-arm_group }», а потім змінюйте значення,
    доки трекери кистей не вирівняються по вертикалі з кісточками пальців.

## Tracker reset buttons
reset-reset_all = Скинути всі пропорції
reset-reset_all_warning-reset = Скинути пропорції
reset-reset_all_warning-cancel = Скасувати
reset-full = Повне скидання
reset-mounting = Скинути положення
reset-mounting-feet = Калібрування стоп
reset-mounting-toes = Калібрування пальців ніг
reset-mounting-fingers = Калібрування пальців рук
reset-yaw = Скинути нахил
reset-error-mounting-need_full_reset = Перед калібруванням кріплення потрібне повне скидання
reset-error-yaw-need_full_reset = Перед скиданням рискання потрібне повне скидання
reset-error-need_positional_head = Крокове калібрування потребує VR-шолома або трекера з позиційним відстеженням
reset-error-no_trackers = Немає доступних трекерів
reset-error-no_feet_tracker = Немає призначених або доступних трекерів стоп

## Navigation bar
navbar-home = Домашня сторінка
navbar-devices = Devices
navbar-body_proportions = Пропорції тіла
navbar-trackers_assign = Призначення трекера
navbar-mounting = Калібрування положення
navbar-onboarding = Майстер налаштування
navbar-recordings = Записи
navbar-settings = Параметри
navbar-connect_trackers = Підключити трекери

## Biovision hierarchy recording
bvh-start_recording = Запис BVH
bvh-stop_recording = Зберегти запис BVH
bvh-recording = Запис...
bvh-open_error = Не вдалося відкрити файл BVH. Перевірте шлях до файлу та права на запис.
bvh-save_title = Зберегти запис BVH

## Motion recording and playback
motion-title = Записи рухів
motion-record = Почати запис
motion-open = Відкрити запис
motion-recent = Нещодавні записи
motion-forget = Прибрати { $name } зі списку нещодавніх записів
motion-open-folder = Відкрити папку із записом
motion-folder-error = Не вдалося відкрити папку.
motion-open-error = Не вдалося відкрити { $name }.
motion-record-description = Запишіть дані трекерів, зміни налаштувань і калібрування.
motion-open-description = Відтворіть файл .dangofbt_rec та перегляньте кожну дію.
motion-starting = Початок запису…
motion-recording = Триває запис · { $time }
motion-saving = Збереження запису…
motion-saved = Запис збережено · { $time }
motion-error = Помилка запису · { $time }
motion-background = Запис триває й на інших сторінках. Зупинити й зберегти його можна на верхній панелі.
motion-stop = Зупинити й зберегти
motion-hide = Повернутися до трекінгу
motion-review = Переглянути запис
motion-info = Трекерів: { $count } · { $build } · { $platform }
motion-back = Закрити запис
motion-incomplete = Запис перервався. Доступна лише та частина, яку вдалося відновити.
motion-offline = Автономне відтворення
motion-comparison = Запис зроблено в іншій збірці застосунку або на іншій платформі. Під час порівняння рухів можливі незначні розбіжності.
motion-timeline = Позиція відтворення
motion-prev = Попередній кадр
motion-next = Наступний кадр
motion-play = Відтворити
motion-pause = Пауза
motion-rewind = На { $seconds } с назад
motion-forward = На { $seconds } с уперед
motion-speed = Швидкість
motion-events = Події
motion-inspect = Подробиці
motion-excerpt = Фрагмент
motion-no-events = У цьому записі немає подій.
motion-in = Задати початок
motion-out = Задати кінець
motion-export = Зберегти фрагмент як…
motion-exported = Фрагмент збережено.

## Tracking pause
tracking-unpaused = Призупинити трекінг
tracking-paused = Продовжити трекінг

## Widget: Developer settings
widget-developer_mode = Режим розробника
widget-developer_mode-high_contrast = Висока контрастність
widget-developer_mode-precise_rotation = Точне обертання
widget-developer_mode-fast_data_feed = Швидка подача даних
widget-developer_mode-raw_slime_rotation = Необроблене обертання

## Widget: IMU Visualizer
widget-imu_visualizer = Обертання
widget-imu_visualizer-preview = Попередній перегляд
widget-imu_visualizer-hide = Сховати
widget-imu_visualizer-rotation_raw = Необроблене
widget-imu_visualizer-rotation_preview = Попередній перегляд
widget-imu_visualizer-acceleration = Прискорення
widget-imu_visualizer-position = Положення
widget-imu_visualizer-continuous_calibration = Безперервне калібрування

## Tracker status
tracker-status-none = Немає статусу
tracker-status-busy = Зайнятий
tracker-status-error = Помилка
tracker-status-disconnected = Відключено
tracker-status-occluded = Закрито
tracker-status-ok = ОК
tracker-status-timed_out = Минув час очікування
tracker-status-sleeping = Режим сну

## Tracker status columns
tracker-table-column-name = Ім'я
tracker-table-column-type = Тип
tracker-table-column-battery = Батарея
tracker-table-column-ping = Пінг
tracker-table-column-tps = TPS
tracker-table-column-temperature = Темп. °C
tracker-table-column-linear-acceleration = Прискорення X/Y/Z
tracker-table-column-rotation = Обертання X/Y/Z
tracker-table-column-position = Позиція X/Y/Z
tracker-table-column-continuous_calibration = Безперервне калібрування
tracker-table-column-url = URL
tracker-table-column-pairing_id = ID сполучення

## Tracker rotation
tracker-rotation-front = Спереду
tracker-rotation-front_left = Ліва сторона передньої частини
tracker-rotation-front_right = Права сторона передньої частини
tracker-rotation-left = Зліва
tracker-rotation-right = Справа
tracker-rotation-back = Ззаду
tracker-rotation-back_left = Ліва сторона задньої частини
tracker-rotation-back_right = Права сторона задньої частини
tracker-rotation-custom = Персональне
tracker-rotation-mounting_reset = (використовується орієнтація скидання кріплення)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Виробник
tracker-infos-display_name = Відображуване ім'я
tracker-infos-custom_name = Персональне ім'я
tracker-infos-url = URL трекера
tracker-infos-hardware_identifier = Ідентифікатор обладнання
tracker-infos-mac_address = MAC-адреса
tracker-infos-imu = IMU Сенсор
tracker-infos-board_type = Основна плата
tracker-infos-network_version = Версія протоколу
tracker-infos-pairing_id = ID сполучення
tracker-infos-magnetometer = Магнітометр
tracker-infos-magnetometer-status-v1 =
    { $status ->
    *[NOT_SUPPORTED] Не підтримується
    [DISABLED] Вимкнено
    [ENABLED] Увімкнено
    }
tracker-infos-packet_loss = Втрата пакетів
tracker-infos-packets_lost = Втрачено пакетів
tracker-infos-packets_received = Отримано пакетів

## Tracker settings
tracker-settings-back = Повернутися до списку трекерів
tracker-settings-title = Налаштування трекеру
tracker-settings-assignment_section = Призначення
tracker-settings-assignment_section-description = До якої частини тіла призначенний трекер.
tracker-settings-mounting_section = Позиція трекера
tracker-settings-mounting_section-description = Де закріплено трекер?
tracker-settings-mounting_section-edit = Змінити місце розташування
tracker-settings-use_mag = Дозволити магнітометр на цьому трекері

# Multiline!
tracker-settings-use_mag-description = Чи має цей трекер використовувати свій магнітометр для зменшення дрейфу, коли використання магнітометра дозволено? <b>Не вимикайте трекер під час перемикання цього параметра!</b>

    Спочатку потрібно дозволити використання магнітометра, <magSetting>натисніть тут, щоб перейти до налаштування</magSetting>.
tracker-settings-use_mag-label = Дозволити магнітометр

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Зміщення кістки
tracker-settings-bone_offset_section-description = Зміщення кістки відносно цього трекера, у метрах.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Ім'я трекера
tracker-settings-name_section-description = Дайте йому миле прізвисько °^°
tracker-settings-name_section-placeholder = Ліва нога NightyBeast
tracker-settings-name_section-label = Ім'я трекера
tracker-settings-name_section-save_error = Не вдалося зберегти назву трекера.
tracker-settings-forget = Забути трекери
tracker-settings-forget-description = Відключає трекер і видаляє його з { -app-name } разом зі збереженими налаштуваннями (частина тіла, кріплення, назва). Якщо він досі увімкнений, він з'явиться серед нових трекерів на головній сторінці, щоб ви могли додати його знову.
tracker-settings-forget-label = Забути трекери
tracker-settings-forget-modal-title = Забути цей трекер?
tracker-settings-forget-modal-cancel = Скасувати
tracker-settings-forget-modal-confirm = Забути трекер
tracker-settings-imu_graphs-title = Дані трекера в реальному часі
tracker-settings-imu_graphs-raw_accel = Сире прискорення
tracker-settings-imu_graphs-linear_accel = Лінійне прискорення
tracker-settings-imu_graphs-raw_rotation = Сире обертання
tracker-settings-imu_graphs-rotation = Обертання
tracker-settings-imu_graphs-live-pause = Призупинити потік
tracker-settings-imu_graphs-live-resume = Відновити потік
tracker-settings-update-unavailable-v2 = Випусків не знайдено
tracker-settings-update-incompatible = Неможливо оновити. Несумісна плата або версія прошивки
tracker-settings-update-low-battery = Неможливо оновити. Заряд батареї менше 50%
tracker-settings-update-up_to_date = Актуальна версія
tracker-settings-update-blocked = Оновлення недоступне; інших випусків немає.
tracker-settings-update = Оновити зараз
tracker-settings-update-title = Версія прошивки
tracker-settings-current-version = Поточна
tracker-settings-latest-version = Остання
tracker-settings-build-date = Дата збірки
tracker-settings-bootloader = Завантажувач
device-firmware-target = Цільова плата
device-firmware-size = Розмір прошивки
device-firmware-ota = Протокол OTA
device-firmware-flash-base = Базова адреса флешпам’яті
device-firmware-refresh = Оновити відомості про прошивку
device-firmware-pending = Оновлення даних…
device-firmware-success = Дані оновлено
device-firmware-failed = Не вдалося оновити дані

## Dongle settings
dongle-infos-model = Модель
dongle-infos-hardware_revision = Ревізія обладнання
dongle-status-connected = Підключено
dongle-status-disconnected = Відключено
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Повернутися до списку трекерів
dongle-settings-title = Налаштування донгла
dongle-settings-name_section = Назва донгла
dongle-settings-name_section-description = Дайте йому миле прізвисько :3
dongle-settings-name_section-placeholder = USB-штучка Футури
dongle-settings-update = Оновити зараз
dongle-settings-update-title = Версія прошивки
dongle-settings-paired_trackers = Сполучені трекери
dongle-settings-paired_trackers-empty = Із цим донглом ще не сполучено жодного трекера.
dongle-settings-pair = Сполучити трекер
dongle-settings-forget_tracker = Забути
dongle-settings-forget_tracker_aria = Забути { $name }
dongle-settings-telemetry-title = Телеметрія в реальному часі
dongle-settings-telemetry-select_trackers = Вибрати трекери
dongle-settings-telemetry-select_trackers-summary =
    { $total ->
    [one] { $count } з { $total } трекера
    [few] { $count } з { $total } трекерів
    [many] { $count } з { $total } трекерів
    *[other] { $count } з { $total } трекерів
    }
dongle-settings-telemetry-show_min_max = Мін/Макс
dongle-settings-telemetry-chart_rssi = RSSI · дБм
dongle-settings-telemetry-chart_loss = Втрата пакетів · %
dongle-settings-telemetry-chart_gaps = Події пропусків · Розриви пакетів відносно TPS
dongle-settings-telemetry-footnote = Події пропусків позначають ділянки, де оновлення пакетів затримувалися відносно частоти TPS трекера. Темніші та ширші мітки вказують на триваліші перебої.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Призупинити потік
dongle-settings-telemetry-live-resume = Відновити потік

## Tracker part card info
tracker-part_card-unassigned = Непризначений

## Body assignment menu
body_assignment_menu = Де ви хочете, щоб був цей трекер?
body_assignment_menu-description = Виберіть місце, куди потрібно призначити цей трекер. Крім того, ви можете керувати всіма трекерами одночасно, а не по одному.
body_assignment_menu-manage_trackers = Керування всіма трекерами

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Попередження:</b> Трекер шиї може бути смертельно небезпечним, якщо його регулювати занадто щільно,
    Ремінь може скоротити кровообіг до вашої голови!
tracker_selection_menu-neck_warning-done = Я розумію ризики
tracker_selection_menu-neck_warning-cancel = Скасувати

## Mounting menu
mounting_selection_menu = Де ви хочете розташувати цей трекер?
mounting_selection_menu-close = Закрити

## Sidebar settings
settings-advanced_section = Додаткові налаштування
settings-sidebar-profiles = Профілі
settings-profiles-settings = Профілі налаштувань
settings-profiles-settings-description = Ваша конфігурація: трекери, виводи, скидання, гарячі клавіші та всі інші налаштування. Перемикання застосовує профіль одразу.
settings-profiles-user = Профілі користувачів
settings-profiles-user-description = Людина, яка носить трекери: зріст і пропорції тіла.
settings-profiles-new_settings = Новий профіль
settings-profiles-new_user = Новий профіль
settings-profiles-default_name = Профіль { $n }
settings-profiles-start_from = Створити на основі
settings-profiles-start_from-defaults = Стандартні налаштування
settings-profiles-start_from-copy = Копія { $name }
settings-profiles-name = Назва профілю
settings-profiles-create = Створити
settings-profiles-save = Зберегти
settings-profiles-cancel = Скасувати
settings-profiles-rename = Перейменувати
settings-profiles-duplicate = Дублювати
settings-profiles-delete = Видалити
settings-profiles-delete-active = Виберіть інший профіль, щоб видалити цей
settings-profiles-delete_action = Видалити
settings-profiles-delete_confirm = Видалити «{ $name }»? Цю дію неможливо скасувати.
settings-profiles-copy_name = { $name } копія
settings-profiles-error-invalid_kind = Не вказано тип профілю.
settings-profiles-error-invalid_name = Назва може містити лише літери, цифри, пробіли, символи - та _, не більше 64 символів.
settings-profiles-error-already_exists = Профіль із такою назвою вже існує.
settings-profiles-error-not_found = Цього профілю більше не існує.
settings-profiles-error-is_active = Вибраний профіль не можна видалити. Спочатку виберіть інший.
settings-sidebar-search = Пошук налаштувань і сторінок
settings-sidebar-search-empty = За вашим запитом нічого не знайдено
settings-sidebar-search-hint = Введіть текст для пошуку серед усіх налаштувань і сторінок
settings-sidebar-search-navigate = Навігація
settings-sidebar-search-open = Відкрити
settings-sidebar-search-close = Закрити
settings-search-section-page = Сторінка
settings-search-manual_proportions = Ручне налаштування пропорцій
settings-sidebar-general = Загальні
settings-sidebar-outputs = Виводи
settings-sidebar-routing = Маршрутизація кісток
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Скидання
settings-sidebar-continuous_calibration = Безперервне калібрування
settings-sidebar-tracking = Відстеження
settings-sidebar-trackers = Трекери
settings-sidebar-interface = Інтерфейс
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Мокап і VMC
settings-sidebar-utils = Утиліти
settings-sidebar-serial = Послідовна консоль
settings-sidebar-logs = Журнал
settings-sidebar-appearance = Зовнішність
settings-sidebar-home = Головний екран
settings-sidebar-checklist = Контрольний список відстеження
settings-sidebar-behavior = Поведінка
settings-sidebar-firmware-tool = Інструмент прошивки DIY
settings-sidebar-vrc_warnings = Попередження конфігурації VRChat
settings-sidebar-advanced = Додаткові

## Bone routing settings
settings-routing = Маршрутизація кісток
settings-routing-description = Виберіть, що надсилає кожен вивід.
    SteamVR/Monado, VRChat OSC і VMC можуть отримувати різні набори частин тіла.
settings-routing-mode = Режим маршрутизації
settings-routing-automatic-label = Автоматична маршрутизація
settings-routing-automatic-description = Надсилає кожну кістку на найкращий вивід, щоб нічого не дублювалося. Вимкніть, щоб вибрати виводи для кожної кістки вручну.
settings-routing-bone = Кістка
settings-routing-cell-required = Обов'язково для цього виводу
settings-routing-cell-unavailable = Вивід недоступний на цій платформі
settings-routing-cell-duplicate = Кістка маршрутизується на кілька виводів, через що в застосунках можуть з'являтися дублікати трекерів
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] маршрутизується
    [few] маршрутизуються
    [many] маршрутизуються
    *[other] маршрутизуються
    } на кілька виводів ({ $outputs }), через що в застосунках можуть з'являтися дублікати трекерів.
settings-routing-outputs = Виводи
settings-routing-bones = Кістки
settings-routing-bones-description = Вимкніть автоматичну маршрутизацію, щоб вибрати кістки для кожного виводу вручну.
settings-routing-legend-sent = Надсилається
settings-routing-legend-not_sent = Підтримується, не надсилається
settings-routing-legend-unsupported = Не підтримується
settings-routing-legend-editable = Можна перемикати
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = Маршрутизовано кісток: { $routed } з { $accepts }
settings-routing-output-badge-sending = Надсилання
settings-routing-output-sending-description = Підключено й отримує дані кісток.
settings-routing-output-badge-stopped = Не запущено
settings-routing-output-stopped-description = Драйвер SteamVR або Monado не підключено.
settings-routing-output-badge-idle = Очікування
settings-routing-output-idle-description = Увімкнено, але віддалену точку призначення не знайдено.
settings-routing-output-badge-off = Вимк.
settings-routing-output-off-description = Вимкнено в налаштуваннях цього виводу.
settings-routing-output-badge-empty = Нічого не маршрутизовано
settings-routing-output-empty-description = Увімкнено, але жодної кістки туди не маршрутизовано.
settings-routing-output-badge-unavailable = Недоступно
settings-routing-output-unavailable-description = Вивід недоступний на цій платформі.
settings-routing-group-spine = Хребет і тулуб
settings-routing-group-legs = Ноги
settings-routing-group-arms = Руки
settings-routing-group-fingers = Пальці рук
settings-routing-row-left_fingers = Пальці лівої руки
settings-routing-row-right_fingers = Пальці правої руки
settings-routing-group-toes = Пальці ніг
settings-routing-row-left_toes = Пальці лівої ноги
settings-routing-row-right_toes = Пальці правої ноги
settings-routing-hands-warning = Якщо підключено сумісний контролер, { -app-name } передає дані про відстежувані суглоби пальців. Якщо контролера немає, його місце займає віртуальна кисть.
settings-routing-hands-question = Передавати дані цієї кисті до SteamVR?
settings-routing-hands-warning-cancel = Скасувати
settings-routing-hands-warning-done = Маршрутизувати руки
settings-routing-skeletal_hands = Щоб відстежувати пальці, увімкніть передавання даних кисті до SteamVR. Сумісні контролери зберігають функції керування й передають дані про суглоби, які не відстежуються.
settings-routing-legs-foot_merge_note = Для виходів віртуальних трекерів трекери гомілки (щиколотки) та стопи об'єднуються в один трекер ноги на кожну ногу, тому віртуальних трекерів може передаватися менше, ніж ви носите. VMC і надалі надсилає кістки гомілки та стопи окремо.
settings-routing-virtual_hand_suppressed-note = Під час резервного відстеження контролера пальці й далі відстежуються. Без контролера віртуальній кисті потрібні IMU на зап’ясті й датчик на пальці тієї самої руки.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Налаштування драйвера SlimeVR, який використовують SteamVR і Monado.
settings-driver-output_group = Вивід
settings-driver-data_group = Дані, що надсилаються
settings-driver-enable = Увімкнути
settings-driver-enable-description = Надсилати ваші трекери до SteamVR або Monado та отримувати трекери з них через драйвер SlimeVR. Якщо вимкнути цей параметр, вони взагалі не зможуть підключитися до { -app-name }.
settings-driver-status-title = Стан
settings-driver-status-connection = Підключення драйвера
settings-driver-status-badge-connected = Підключено
settings-driver-status-badge-waiting = Очікування
settings-driver-status-badge-disabled = Вимк.
settings-driver-status-badge-unavailable = Недоступно
settings-driver-status-badge-not_sending = Не надсилається
settings-driver-status-connection-connected = Драйвер підключено, і він отримує дані ваших трекерів.
settings-driver-status-connection-input_only = Виведення віртуальних трекерів вимкнено; отримання даних шолома та контролерів залишається активним.
settings-driver-status-connection-no_trackers = Драйвер підключено, але віртуальні трекери не надсилаються.
settings-driver-status-connection-waiting = Очікування підключення SteamVR або Monado через драйвер SlimeVR.
settings-driver-status-connection-disabled = Вимкнено, тому підключення неможливе.
settings-driver-status-connection-unavailable = Цей вивід недоступний на цій платформі.
settings-driver-status-trackers = Віртуальні трекери
settings-driver-status-trackers-count =
    { $count ->
    [one] { $count } віртуальний трекер
    [few] { $count } віртуальні трекери
    *[other] { $count } віртуальних трекерів
    }
settings-driver-status-trackers-off = Надсилання трекерів у SteamVR вимкнено. Отримання даних шолома та контролерів залишається активним.
settings-driver-status-trackers-empty-auto = Наразі немає віртуальних трекерів для автоматичного надсилання. Перевірте призначення трекерів і розділ «Маршрутизація кісток».
settings-driver-status-trackers-empty-manual = Наразі віртуальні трекери не надсилаються. Перевірте вибрані кістки в розділі «Маршрутизація кісток» і налаштування відстеження рук.
settings-driver-foot_merge_note = Трекери гомілки (щиколотки) та стопи об'єднуються в один трекер ноги на кожну ногу, тому в SteamVR / Monado може відображатися менше трекерів, ніж ви носите.
settings-driver-bones = Кістки, що надсилаються
settings-driver-bones-description = Які кістки надсилає цей вивід, налаштовується в розділі «Маршрутизація кісток».
settings-driver-bones-link = Відкрити маршрутизацію кісток
settings-driver-velocity = Надсилати швидкість
settings-driver-velocity-description = Надсилати драйверу дані лінійної та кутової швидкості. Це дає змогу SteamVR/Monado прогнозувати положення трекерів і забезпечує сумісність із застосунками, які очікують ці дані.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Резервне відстеження контролерів
settings-driver-controller_fallback-description = Керує контролерами SteamVR за допомогою відкаліброваних IMU-трекерів руки та кисті у разі втрати або розбіжності оптичного відстеження контролера. Потребує вбудованого драйвера OpenVR { -app-name }.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Увімкнути резервне відстеження контролерів
settings-driver-controller_fallback-enable-description = Потрібні відкалібровані IMU-трекери плеча, передпліччя та кисті на кожній підтримуваній руці, а також 6DoF-шолом. Виконайте повне скидання, тримаючи відстежувані контролери, щоб прив’язати жорстке зміщення.
settings-driver-controller_fallback-deadzone = Мертва зона пози
settings-driver-controller_fallback-deadzone-description = Поріг відстані між позицією за IMU та позицією контролера, після перевищення якого вмикається резервне керування.
settings-driver-controller_fallback-interpolation = Плавна передача керування
settings-driver-controller_fallback-interpolation-description = Плавно змішує позицію та обертання контролера під час входу в резервний режим і виходу з нього в межах діапазону інтерполяції.
settings-driver-controller_fallback-interpolation_range = Діапазон інтерполяції
settings-driver-controller_fallback-interpolation_range-description = Максимальна відстань, на якій застосовується плавне змішування під час передачі. Стрибки, більші за це значення, перемикаються миттєво.
steamvr-fingers-reconnect-left = Щоб увімкнути відстеження пальців, вимкніть і знову ввімкніть лівий контролер.
steamvr-fingers-reconnect-right = Щоб увімкнути відстеження пальців, вимкніть і знову ввімкніть правий контролер.
steamvr-fingers-reconnect-both = Щоб увімкнути відстеження пальців, вимкніть і знову ввімкніть обидва контролери.
settings-driver-controller_fallback-left_hand = Лівий контролер
settings-driver-controller_fallback-right_hand = Правий контролер
settings-driver-controller_fallback-virtual_hand_suppressed = Віртуальний трекер зап’ястя призупинено, щоб уникнути дублювання поз. Відстеження пальців доступне.
settings-driver-controller_fallback-hook-peer_unsupported = Підключений драйвер не підтримує розширення резервного відстеження контролерів. Перемкніться на вбудований драйвер OpenVR { -app-name }.
settings-driver-controller_fallback-hook-runtime_unsupported = Перехоплення пози контролера не підтримується на архітектурі цієї платформи.
settings-driver-controller_fallback-hook-install_failed = Не вдалося встановити перехоплювач пози контролера SteamVR у цьому сеансі.
settings-driver-controller_fallback-state-unavailable = Недоступно
settings-driver-controller_fallback-state-checking = Перевірка
settings-driver-controller_fallback-state-needs_full_reset = Потрібне повне скидання
settings-driver-controller_fallback-state-pairing = Сполучення
settings-driver-controller_fallback-state-armed = Напоготові
settings-driver-controller_fallback-state-overriding = Резерв активний
settings-driver-controller_fallback-state-recovering = Повернення керування
settings-driver-controller_fallback-state-suspended = Призупинено
settings-driver-controller_fallback-state_desc-unavailable = Резервне відстеження для цієї руки неактивне.
settings-driver-controller_fallback-state_desc-checking = Перевірка узгодженості системи координат контролера зі SteamVR перед активацією режиму очікування.
settings-driver-controller_fallback-state_desc-needs_full_reset = Виконайте повне скидання, тримаючи відстежуваний контролер, щоб прив’язати зміщення.
settings-driver-controller_fallback-state_desc-pairing = Утримуйте руку нерухомо короткий час, щоб зафіксувати зміщення контролера відносно кисті.
settings-driver-controller_fallback-state_desc-armed = Моніторинг оптичного відстеження контролера; готовий перехопити керування в разі втрати сигналу.
settings-driver-controller_fallback-state_desc-overriding = Поза контролера задається за допомогою IMU-трекерів руки та кисті.
settings-driver-controller_fallback-state_desc-recovering = Плавне повернення до нативного відстеження контролера.
settings-driver-controller_fallback-state_desc-suspended = Тимчасово призупинено, поки відстеження на паузі або дані IMU застарілі.
settings-driver-controller_fallback-availability-missing_hand_imu = Призначте фізичний IMU-трекер для цієї кисті.
settings-driver-controller_fallback-availability-missing_arm_imu = Призначте фізичні IMU-трекери плеча та передпліччя з цього боку.
settings-driver-controller_fallback-availability-needs_imu_calibration = Спочатку виконайте повне скидання для калібрування IMU руки та кисті.
settings-driver-controller_fallback-availability-source_unavailable = Один або кілька IMU-трекерів руки чи кисті не в мережі або недоступні.
settings-driver-controller_fallback-availability-no_positional_head = Очікування актуальних даних позиції 6DoF-шолома.
settings-driver-controller_fallback-availability-depends_on_controller = Ланцюг руки залежить від контролера SteamVR; призначте фізичні IMU, щоб уникнути петлі зворотного зв’язку.
settings-driver-controller_fallback-availability-paused = Відстеження зараз призупинено.
settings-driver-controller_fallback-availability-reset_in_progress = Виконується скидання.
settings-driver-controller_fallback-reason-tracking_lost = Нативне відстеження контролера втрачено; керування передано IMU.
settings-driver-controller_fallback-reason-stalled = Потік поз нативного контролера зупинився; керування передано IMU.
settings-driver-controller_fallback-reason-diverged = Поза контролера відхилилася за межі мертвої зони; керування передано IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = Злегка порухайте контролером у полі зору, щоб підтвердити відновлення оптичного відстеження.
settings-driver-controller_fallback-reason-native_model_disagreement = Нативний контролер рухається плавно, але його поза розходиться з даними IMU; виконайте повне скидання для перекалібрування.
settings-driver-controller_fallback-reason-transform_mismatch = Самоперевірка системи координат контролера не збіглася з вихідними позами SteamVR; перехоплення вимкнено з міркувань безпеки.
settings-driver-controller_fallback-reason-no_controller = Для цієї руки не виявлено підключеного контролера SteamVR.
settings-driver-controller_fallback-reason-space_unknown = Очікування перетворення координат ігрового простору стоячи у SteamVR.
settings-driver-controller_fallback-reason-source_stale = Потік поз IMU руки/кисті застарів; керування повернуто нативному відстеженню.
settings-driver-controller_fallback-reason-budget_exhausted = Час компенсації короткого перекриття вичерпано. Очікуємо на відновлення відстеження контролера.
settings-driver-controller_fallback-mode-two_imu_armed = Датчики IMU на плечі та передпліччі готові перебрати відстеження в разі короткого перекриття.
settings-driver-controller_fallback-mode-two_imu_overriding = Поки контролер приховано, відстеження тимчасово здійснюють датчики IMU на плечі та передпліччі.

## Tracker mechanics
settings-general-mounting_method = Метод калібрування кріплення
settings-general-mounting_method-pose_only = Використовується лише під час калібрування кріплення за позою.
settings-general-mounting_method-description = Який метод калібрування кріплення використовувати для визначення орієнтації встановлення ваших трекерів.
settings-general-tracker_mechanics-filtering = Фільтрація
settings-general-tracker_mechanics-filtering-smoothing-strength = Сила згладжування
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Згладжує рухи. Установіть 0, щоб вимкнути.
settings-general-tracker_mechanics-filtering-prediction-strength = Сила прогнозування
settings-general-tracker_mechanics-filtering-prediction-strength-description = Компенсує затримку. Установіть 0, щоб вимкнути.
settings-general-fk_settings-reset_behaviour_group = Поведінка скидання
settings-general-tracker_mechanics-yaw-reset-smooth-time = Час згладжування скидання рискання (0 сек. відключає згладжування)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Згладжує обертання трекерів під час скидання курсу (yaw). Значення 0 с вимикає згладжування.
settings-general-tracker_mechanics-save_mounting_reset = Зберегти автоматичне калібрування положення трекерів
settings-general-tracker_mechanics-save_mounting_reset-description = Зберігає калібрування положення трекерів на тілі між перезавантаженнями. Корисний
    при носінні костюма, в якому трекери не переміщаються між сесіями. <b>Не рекомендується для звичайних користувачів!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Автоскидання курсу лежачи
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Автоматично вирівнює горизонтальний курс за поздовжніми осями голови й кісток, коли ви лежите на спині або на боці.
    Під час скидання на боці тримайте ноги рівними, а підборіддя — у нейтральному положенні.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = На iPad із чипом серії M увімкніть SlimeNRF у розділі «Параметри» → «Загальні» → «Драйвери».
hid-forward-title = Віддалені приймачі
hid-forward-description = Приймайте або передавайте USB-приймачі SlimeNRF через мережу.
hid-forward-host = Приймання
hid-forward-relay = Передавання
hid-forward-host-help = Використовуйте приймачі, під’єднані до іншого пристрою. Почніть приймання та сполучіть обидва пристрої.
hid-forward-relay-help = Передавайте дані USB-приймачів довіреному хосту. Він зможе керувати ними й оновлювати їхню прошивку.
hid-forward-name = Назва пристрою
hid-forward-port = Порт UDP
hid-forward-port-error = Введіть порт від 1 до 65535.
hid-forward-target = Адреса хоста або посилання для сполучення
hid-forward-search = Знайти хости
hid-forward-searching = Пошук хостів у мережі…
hid-forward-verify = Порівняйте коди на обох пристроях. Підтвердьте сполучення, лише якщо коди збігаються.
hid-forward-match = Коди збігаються
hid-forward-reject = Відхилити
hid-forward-wait = Очікування на інший пристрій…
hid-forward-link-help = Введіть цю адресу вручну або надішліть одноразове посилання приватно. Нове посилання скасовує попереднє.
hid-forward-copy = Копіювати посилання для сполучення
hid-forward-cancel-link = Скасувати посилання
hid-forward-trusted = Довірені пристрої
hid-forward-forget = Забути «{ $name }»?
hid-forward-remote = Віддалений
hid-forward-network = Втрати в мережі { $loss }
hid-forward-radio = Втрати радіозв’язку { $loss }
hid-forward-jitter = Джитер { $time }
hid-forward-redundancy = Надлишковість { $mode }
hid-forward-permission = Доступ до локальної мережі
hid-forward-permission-help = Дозвольте доступ, щоб знаходити пристрої та підключатися до хоста у вашій мережі.
hid-forward-allow = Дозволити доступ
hid-forward-awake = Не вимикати екран під час передавання
hid-forward-awake-help = Wi-Fi з низькою затримкою працює, лише коли екран увімкнено й застосунок на передньому плані.
hid-forward-active = Активні трекери й передавані приймачі · { $count }
hid-forward-invalid-target = Введіть дійсні адресу й порт хоста або посилання для сполучення.
hid-forward-denied = Запит на сполучення відхилено або термін його дії минув. Почніть знову на обох пристроях.
hid-forward-pin-changed = Ідентифікатор хоста змінився. Перевірте пристрій, перш ніж видаляти збережений ідентифікатор.
hid-forward-interfaces = Доступні інтерфейси
hid-forward-redundancy-mode = Надлишковість даних руху
hid-forward-redundancy-mode-help = Автоматичний режим вмикає копії пакетів лише за виявлення втрат у мережі. Примусово задайте фіксований рівень для нестабільного Wi-Fi або тестування.
hid-forward-redundancy-auto = Авто
hid-forward-redundancy-off = Вимк.
hid-forward-redundancy-copy1 = Примусово Copy-1
hid-forward-redundancy-copy2 = Примусово Copy-2
hid-forward-battery = Робота батареї у фоні
hid-forward-battery-restricted = Оптимізовано
hid-forward-battery-unrestricted = Без обмежень
hid-forward-battery-restricted-help = Оптимізація батареї може призупиняти або розривати пересилання після вимкнення екрана. Дозвольте фонову роботу без обмежень для стабільного пересилання з вимкненим екраном.
hid-forward-battery-unrestricted-help = Фонову роботу без обмежень увімкнено. Деякі пристрої все одно можуть обмежувати затримку Wi-Fi або живлення USB із вимкненим екраном.
hid-forward-battery-allow = Дозволити без обмежень
hid-forward-service-inactive = Служба відстеження Android на передньому плані не працює. Відкрийте застосунок знову або дозвольте сповіщення та фонову активність у налаштуваннях системи.
settings-general-tracker_mechanics-magnetometer_group = Магнітометр · Wi-Fi-трекери
settings-general-tracker_mechanics-connection_group = Підключення
settings-general-tracker_mechanics-use_mag_on_all_trackers = Використовувати магнітометр на всіх IMU-трекерах, що його підтримують
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Використовує магнітометр на всіх трекерах із сумісною прошивкою, що зменшує дрейф у стабільному магнітному середовищі.
    Можна вимкнути окремо в налаштуваннях кожного трекера. <b>Будь ласка, не вимикайте жоден трекер під час перемикання цього параметра!</b>
settings-general-tracker_mechanics-trackers_over_usb = Трекери через USB
settings-general-tracker_mechanics-trackers_over_usb-description = Вмикає отримання даних HID-трекерів через USB. Переконайтеся, що на підключених трекерах увімкнено <b>підключення через HID</b>!
settings-general-tracker_mechanics-timeout_delay = Затримка очікування
settings-general-tracker_mechanics-timeout_delay-description = Через який час трекер буде позначено як «{ tracker-status-disconnected }» після втрати з'єднання.
settings-continuous_calibration-description = Кожен 6-осьовий трекер сам коригує дрейф курсу (yaw) у спокої. Під час руху калібрування використовує рухи суглобів і переміщення тулуба. За швидких поворотів і ударів корекція ніг призупиняється. Трекери з магнітометром або оптичним орієнтиром зберігають власний курс.
settings-continuous_calibration-enabled-label = Увімкнути безперервне калібрування
settings-continuous_calibration-enabled-label-description = Вмикає або вимикає автоматичну стабілізацію дрейфу курсу для всіх 6-осьових IMU-трекерів без опорного напрямку. Вимкнення видаляє накопичені поправки курсу.
settings-continuous_calibration-status_group = Стан
settings-continuous_calibration-status-correction = Корекція
settings-continuous_calibration-status-position = Поточне виявлене положення
settings-continuous_calibration-position-unknown = Не розпізнано
settings-continuous_calibration-position-standing = Стоячи
settings-continuous_calibration-position-sitting = Сидячи
settings-continuous_calibration-position-flat = На підлозі
settings-continuous_calibration-position-kneeling = На колінах
settings-continuous_calibration-trackers-missing = Немає трекера для: { $parts }.
settings-continuous_calibration-status-badge-disabled = Вимк.
settings-continuous_calibration-status-badge-correcting = Активне
settings-continuous_calibration-status-badge-not_correcting = Не коригується
settings-continuous_calibration-status-text-disabled = Увімкніть безперервне калібрування для автоматичної стабілізації дрейфу курсу 6-осьових IMU-трекерів.
settings-continuous_calibration-status-text-correcting = Якщо рух ускладнює вимірювання дрейфу, калібрування зберігає останню поправку.
settings-continuous_calibration-trackers_group = Активні трекери
settings-continuous_calibration-tracker-tracking = Відстеження
settings-continuous_calibration-tracker-bypass-mag = Магнітометр
settings-continuous_calibration-tracker-bypass-ref = Оптичний орієнтир
settings-continuous_calibration-tracker-none = Призначені трекери ще не підключено.
settings-continuous_calibration-tracker-sigma = Невизначеність ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Кріплення ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = У цій позі рухомі трекери не коригуються.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Готово
settings-continuous_calibration-status-badge-pose-not_recorded = Не записано
settings-continuous_calibration-status-badge-pose-disabled = Вимкнено
settings-continuous_calibration-status-badge-pose-unknown = Не розпізнано
settings-continuous_calibration-status-pose-ready = За допомогою цієї пози можна коригувати рухомі трекери.
settings-continuous_calibration-status-pose-not_recorded = Запишіть цю позу, щоб у ній можна було коригувати рухомі трекери.
settings-continuous_calibration-status-pose-disabled = Цю позу вимкнено, тому рухомі трекери в ній не коригуються.
settings-continuous_calibration-status-pose-unknown = Ваше положення не відповідає жодній позі, тому рухомі трекери не коригуються.
settings-continuous_calibration-status-largest_correction = Найбільша корекція
settings-continuous_calibration-status-largest_correction-part = { $part }, після останнього скидання.
settings-continuous_calibration-status-largest_correction-none = Після останнього скидання жоден трекер не коригувався.
settings-continuous_calibration-status-largest_correction-off = Поки безперервне калібрування вимкнено, корекція не виконується.
settings-continuous_calibration-poses_group = Розслаблені пози
settings-continuous_calibration-poses_group-description = Для постійного вирівнювання потрібно знати положення ваших ніг у кожній позі, в якій ви граєте. Запишіть ті, якими користуєтеся. Використовуються лише ноги й тулуб; руки та кисті можуть бути в будь-якому положенні.
settings-continuous_calibration-pose-standing = Стоячи
settings-continuous_calibration-pose-standing-description = Станьте розслаблено, розташувавши ноги в природній стійці.
settings-continuous_calibration-pose-sitting = Сидячи на стільці
settings-continuous_calibration-pose-sitting-description = Сядьте розслаблено на стілець так, щоб стопи торкалися підлоги.
settings-continuous_calibration-pose-flat = Сидячи на підлозі або лежачи на спині
settings-continuous_calibration-pose-flat-description = Сядьте розслаблено на підлогу, витягнувши ноги перед собою.
settings-continuous_calibration-badge-recorded = Записано
settings-continuous_calibration-badge-not_recorded = Не записано
settings-continuous_calibration-badge-default = За замовчуванням
settings-continuous_calibration-record = Записати
settings-continuous_calibration-record_again = Записати знову
settings-continuous_calibration-toggle-record_first = Спочатку запишіть цю позу
settings-continuous_calibration-debug-label = Налагодження
settings-continuous_calibration-debug-description = Повідомляючи про проблеми з безперервним калібруванням, додавайте налаштування.
settings-continuous_calibration-debug-copy-label = Скопіювати налаштування в буфер обміну
settings-continuous_calibration-debug-copy-short = Копіювати

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Скасувати
settings-continuous_calibration-recorder-step-trackers = Трекери
settings-continuous_calibration-recorder-step-full_reset = Повне скидання
settings-continuous_calibration-recorder-step-mounting = Калібрування кріплення
settings-continuous_calibration-recorder-step-feet_mounting = Калібрування стоп
settings-continuous_calibration-recorder-step-record = Запис пози
settings-continuous_calibration-recorder-trackers-intro = Для «Stay Aligned» потрібен трекер на грудях, талії або тазу, а також трекери на обох стегнах і обох щиколотках.
settings-continuous_calibration-recorder-trackers-assign = Призначити трекери
settings-continuous_calibration-recorder-full_reset-intro = Пози вимірюються за відкаліброваними трекерами, тому спочатку потрібно виконати повне скидання трекерів.
settings-continuous_calibration-recorder-mounting-intro = Напрямок ваших ніг визначається за тим, як закріплені трекери, тому спочатку потрібно відкалібрувати кріплення.
settings-continuous_calibration-recorder-feet_mounting-intro = Кути нахилу стоп визначаються за тим, як закріплені трекери стоп, і для стоп потрібне окреме калібрування.
settings-continuous_calibration-recorder-arms = Руки та кисті можуть бути в будь-якому положенні.
settings-continuous_calibration-recorder-record-step-0 = 1. Натисніть «Почати», а потім прийміть позу.
settings-continuous_calibration-recorder-record-step-1 = 2. Не рухайтеся. Поза збережеться, щойно всі трекери стануть нерухомими.
settings-continuous_calibration-recorder-start = Почати
settings-continuous_calibration-recorder-start_over = Почати спочатку
settings-continuous_calibration-recorder-try_again = Спробувати знову
settings-continuous_calibration-recorder-redo_preparation = Повторити підготовку
settings-continuous_calibration-recorder-live-hold = Утримуйте позу й не рухайте трекерами.
settings-continuous_calibration-recorder-live-wrong_pose = Неправильна поза.
settings-continuous_calibration-recorder-live-detected = Виявлено: { $position }.
settings-continuous_calibration-recorder-live-not_still = Деякі трекери рухалися.
settings-continuous_calibration-recorder-live-missing = Бракує деяких трекерів.
settings-continuous_calibration-recorder-live-not_calibrated = Спочатку потрібно скинути трекери.
settings-continuous_calibration-recorder-part-upper_body = Верхня частина тіла
settings-continuous_calibration-recorder-state-still = Нерухомо
settings-continuous_calibration-recorder-state-moving = Рухається

## Keybinds Page
settings-keybinds-description = Змініть комбінації клавіш для різних швидких дій
keybind_config-keybind_name = Гаряча клавіша
keybind_config-keybind_value = Комбінація
keybind_config-keybind_delay = Затримка (секунди)
settings-keybinds_full-reset = Повне скидання
settings-keybinds_yaw-reset = Скидання повороту (Yaw)
settings-keybinds_mounting-reset = Скидання кріплення
settings-keybinds_feet-mounting-reset = Скидання кріплення стоп
settings-keybinds_pause-tracking = Призупинити відстеження
settings-keybinds_reset-all-button = Скинути все
settings-keybinds-system-managed-description = Ваше стільничне середовище самостійно керує глобальними комбінаціями клавіш, тому їх потрібно змінювати в системних налаштуваннях.
settings-keybinds-open-system-settings-button = Відкрити системні налаштування
settings-keybinds-system-managed-hint = Налаштовується в системі
settings-keybinds-unsupported-description = Глобальні гарячі клавіші не підтримуються на цій платформі.
settings-sidebar-keybinds = Гарячі клавіші
settings-keybinds-recorder-modal-title = Призначити гарячу клавішу для
settings-keybinds-recorder-modal-unbind-button = Відв’язати
settings-keybinds-recorder-modal-done-button = Готово
settings-keybinds-recorder-modal-cancel-button = Скасувати
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Уже використовується для «{ $name }»
settings-keybinds-click-to-record = Натисніть, щоб записати комбінацію
settings-keybinds-change-shortcut = Натисніть, щоб змінити комбінацію
settings-keybinds-reset-single = Скинути гарячу клавішу до типової
settings-reset-single = Скинути це налаштування до типового
settings-keybinds-recorder-hint-recording = Затисніть потрібні клавіші, а потім відпустіть їх
settings-keybinds-error-unsupported-key = Цю клавішу не можна використовувати в комбінації
settings-keybinds-error-add-modifier = Затисніть Ctrl, Alt або Super разом із цією клавішею

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Прив'язка до підлоги

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = корекція ковзання
settings-general-fk_settings-leg_tweak-toe_snap = корекція пальців ноги
settings-general-fk_settings-leg_tweak-foot_plant = корекція ступні
settings-general-fk_settings-leg_tweak-skating_correction-amount = Сила корекції ковзання
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Вище значення забезпечує агресивніше виправлення ковзання, але може знизити точність під час певних рухів.
settings-general-fk_settings-leg_tweak-skating_correction-description = Виправляє ковзання ніг, але може знизити точність під час певних рухів.
settings-general-fk_settings-leg_tweak-floor_clip-description = Запобігає провалюванню стоп крізь підлогу, піднімаючи їх угору, коли це стається.
settings-general-fk_settings-leg_tweak-toe_snap-description = Якщо трекери стоп не використовуються, оцінює нахил стоп під час підйому на носочки.
settings-general-fk_settings-leg_tweak-foot_plant-description = Якщо трекери стоп не використовуються, утримує стопи паралельно підлозі під час торкання.
settings-general-fk_settings-leg_fk = Трекінг ноги
settings-general-fk_settings-knee_separation = Кут розведення колін
settings-general-fk_settings-knee_separation-description = Додатні значення розводять коліна, від’ємні зближують їх. Кут застосовується до кожного стегна.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Примусове калібрування кріплення стоп
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Примусово виконувати калібрування кріплення стоп під час калібрування кріплення тіла.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Кут розвороту стоп під час калібрування позою
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Передбачуваний кут розвороту стоп назовні під час калібрування положення позою. Типово 0 градусів.
settings-general-fk_settings-constraints_group = Обмеження
settings-general-fk_settings-enforce_joint_constraints = Обмеження суглобів скелета
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Запобігає вигинанню суглобів за межі допустимого діапазону
settings-general-fk_settings-position_group = Позиційне відстеження
settings-general-fk_settings-ik = Дані позиції
settings-general-fk_settings-ik-use_position-description = Використовує для інверсної кінематики (IK) дані позиції з трекерів, які їх надають. Після ввімкнення обов’язково виконайте повне скидання та повторне калібрування у грі.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Скидати орієнтацію шолома (HMD)
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Скидає вертикальний кут нахилу VR-шолома під час повного скидання. Корисно, якщо ви носите його на лобі для VTubing або захоплення руху. Не вмикайте для звичайного VR.
settings-general-fk_settings-arms_mounting_reset_mode = Режим скидання кріплення рук
settings-general-fk_settings-arms_mounting_reset_mode-description = Змінює позу рук, яка очікується під час скидання кріплення.
settings-general-fk_settings-arms_mounting_reset_mode-back = Назад
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Плечі відведені назад, а передпліччя витягнуті вперед. Рекомендовано для VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T-поза
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Руки підняті в боки.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Уперед
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Руки витягнуті вперед. Рекомендовано для VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Співвідношення скелета
settings-general-fk_settings-skeleton_settings-ratios-description = Налаштуйте поведінку скелета. Після зміни цих параметрів може знадобитися скоригувати пропорції тіла.
settings-general-fk_settings-skeleton_settings-spine_curvature = Вигин хребта
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Наскільки сильно згинається хребет під час нахилу замість того, щоб залишатися прямим. Менше значення робить рухи жорсткішими, а більше — гнучкішими.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Оцінювати відсутні трекери хребта зверху вниз
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Для відсутніх трекерів хребта визначає, наскільки більше покладатися на нижні трекери замість верхніх. Менше значення забезпечує кращу ізоляцію стегон, а більше — підвищує стабільність у положенні лежачи.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Інтерполювати скручування стегон за гомілками
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Наскільки скручування стегон повторює рух гомілок. Менше значення підходить для захоплення руху, а більше — для VR.
settings-general-fk_settings-knee_alignment = Компенсація нахилу гомілки
settings-general-fk_settings-knee_alignment-description = Компенсує вальгусний або варусний нахил гомілки окремо для положення стоячи та при згинанні колін на 90°. Додатні значення відхиляють щиколотки назовні, від'ємні — всередину.
settings-general-fk_settings-knee_alignment-standing_left = Ліва гомілка (стоячи)
settings-general-fk_settings-knee_alignment-standing_left-description = Зміщення нахилу лівої гомілки назовні (+) або всередину (-) у прямому стоянні.
settings-general-fk_settings-knee_alignment-standing_right = Права гомілка (стоячи)
settings-general-fk_settings-knee_alignment-standing_right-description = Зміщення нахилу правої гомілки назовні (+) або всередину (-) у прямому стоянні.
settings-general-fk_settings-knee_alignment-bent_left = Ліва гомілка (згин 90°)
settings-general-fk_settings-knee_alignment-bent_left-description = Нахил лівої гомілки назовні (+) або всередину (-), коли коліно зігнуте на 90° (наприклад, сидячи).
settings-general-fk_settings-knee_alignment-bent_right = Права гомілка (згин 90°)
settings-general-fk_settings-knee_alignment-bent_right-description = Нахил правої гомілки назовні (+) або всередину (-), коли коліно зігнуте на 90° (наприклад, сидячи).
settings-general-fk_settings-self_localization-title = Режим Мокап
settings-general-fk_settings-self_localization-description = Оцінює переміщення тіла, коли положення голови невідоме. Виміряне положення голови має пріоритет. Для BVH і VMC цей режим необов’язковий.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Дії трекерів
settings-general-gesture_control-description = Дозволяє запускати скидання, торкнувшись трекера. Трекер найвищий на вашому тулубі використовується для скидання рискання, трекер найвищий на лівій нозі використовується для повного скидання, а трекер найвищий на правій нозі використовується для скидання положення. Слід зазначити, що для реєстрації дотики мають тривати протягом 0,3 секунди.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] 1 дотик
    [few] 2 дотика
    [many] { $amount } дотиків
    *[other] { $amount } дотиків
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 трекер
    [few] { $amount } трекери
    [many] { $amount } трекерів
    *[other] { $amount } трекерів
    }
settings-general-gesture_control-BUTTON = Кнопка
settings-general-gesture_control-TAP = Постукування
settings-general-gesture_control-BOTH = Обидва
settings-general-gesture_control-column-action = Дія
settings-general-gesture_control-column-tracker = Трекер
settings-general-gesture_control-column-method = Спосіб
settings-general-gesture_control-column-taps = Постукування
settings-general-gesture_control-column-delay = Затримка
settings-general-gesture_control-yawReset-name = Скидання повороту (Yaw)
settings-general-gesture_control-fullReset-name = Повне скидання
settings-general-gesture_control-mountingReset-name = Калібрування кріплення

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Кількість трекерів понад поріг постукування
settings-general-gesture_control-numberTrackersOverThreshold-description = Збільште це значення, якщо розпізнавання постукувань не спрацьовує. Не збільшуйте його більше, ніж потрібно для коректної роботи, щоб уникнути хибних спрацьовувань.

## Appearance settings
settings-interface-appearance = Зовнішність
settings-interface-appearance-text_group = Текст
settings-interface-appearance-language_group = Мова
settings-utils-advanced-developer_group = Для розробника
settings-general-interface-dev_mode = Режим розробника
settings-general-interface-dev_mode-description = Цей режим може бути корисним, якщо вам потрібні поглиблені дані або для взаємодії з підключеними трекерами на більш просунутому рівні.
settings-general-interface-theme = Варіація оформлення
settings-general-interface-theme-description = Кольори, що використовуються для всього інтерфейсу.
settings-general-interface-lang = Виберіть мову
settings-general-interface-lang-description = Змініть мову за замовчуванням, яку ви хочете використовувати.
settings-general-interface-lang-placeholder = Виберіть мову для використання

# Keep the font name untranslated
settings-interface-appearance-font = Шрифт GUI
settings-interface-appearance-font-description = Це змінює шрифт, який використовується інтерфейсом.
settings-interface-appearance-font-placeholder = Шрифт за замовчуванням
settings-interface-appearance-font-os_font = Шрифт операційної системи
settings-interface-appearance-font-dangofbt_font = Шрифт за замовчуванням
settings-interface-appearance-font_size = Базове масштабування шрифту
settings-interface-appearance-font_size-description = Це впливає на розмір шрифту всього інтерфейсу, крім цієї панелі налаштувань.

## Notification settings
settings-general-interface-feedback_sound = Звук зворотного зв'язку
settings-general-interface-feedback_sound-description = Ця опція відтворюватиме звуковий сигнал при спрацьовуванні скидання
settings-general-interface-feedback_sound-volume = Гучність звуку зворотного зв'язку
settings-general-interface-feedback_sound-volume-description = Гучність звуку під час скидання.
settings-general-interface-connected_trackers_warning = Попередження про підключені трекери
settings-general-interface-connected_trackers_warning-description = Ця опція відображатиме спливаюче вікно кожного разу, коли ви намагатиметеся вийти зі { -app-name }, якщо підключено один або декілька трекерів. Він нагадує вам вимкнути ваші трекери, коли ви закінчите, щоб зберегти заряд батареї.

## Behavior settings
settings-interface-behavior = Поведінка
settings-interface-notifications = Сповіщення
settings-interface-behavior-desktop_group = Стільниця
settings-interface-behavior-input_group = Введення
settings-interface-behavior-privacy_group = Приватність
settings-general-interface-use_tray = Згорнути в системний трей
settings-general-interface-use_tray-description = Дозволяє закрити вікно, не закриваючи сервер { -app-name }, так що ви можете продовжувати використати його, не турбуючись про інтерфейс.
settings-general-interface-discord_presence = Ділитися активністю в Discord
settings-general-interface-discord_presence-description = Повідомляє вашому клієнту Discord, що ви використовуєте { -app-name }, а також передає кількість трекерів IMU, які ви використовуєте.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Використовує { -app-name }
    [one] Використовує 1 трекер
    [few] Використовує { $amount } трекери
    [many] Використовує { $amount } трекерів
    *[other] Використовує { $amount } трекерів
    }
settings-interface-behavior-error_tracking = Збір звітів про помилки через Sentry.io
settings-interface-behavior-error_tracking-label = Надсилати звіти про помилки розробникам
settings-interface-behavior-error_tracking-summary = Діліться звітами про помилки та діагностичними даними, щоб допомагати знаходити й виправляти несправності.
settings-interface-behavior-error_tracking-unconfigured = Сервер для отримання звітів про помилки не налаштовано. Звіти не надсилаються ні на сервери SlimeVR, ні на інші зовнішні сервери.
settings-interface-behavior-error_tracking-no_personal_data = <b>Ми не збираємо особисту інформацію</b>, як-от вашу IP-адресу чи облікові дані бездротової мережі. { -app-name } цінує вашу приватність!
settings-interface-behavior-error_tracking-collects = Щоб забезпечити найкращий досвід користування, ми збираємо:
settings-interface-behavior-error_tracking-collects-errors = Звіти про помилки та показники продуктивності
settings-interface-behavior-error_tracking-collects-system = Інформацію про операційну систему та апаратне забезпечення трекерів
settings-interface-behavior-error_tracking-collects-recordings = Записи взаємодії з інтерфейсом { -app-name } (текстові поля приховуються)
settings-interface-behavior-error_tracking-collects-usage = Дані про те, якими функціями ви користуєтеся
settings-interface-behavior-error_tracking-collects-proportions = Ваші пропорції тіла, щоб допомогти вдосконалити автоматичне визначення пропорцій
settings-interface-behavior-error_tracking-footer = Ці дані прив’язуються до випадкового ідентифікатора, а не до вашої особи, і допомагають виявляти помилки та проблеми в { -app-name }. Збір здійснюється через Sentry.io.
settings-interface-behavior-error_tracking-details = Що ми збираємо
settings-interface-behavior-bvh_directory = Тека для збереження BVH-записів
settings-interface-behavior-bvh_directory-description = Залиште поле порожнім, щоб щоразу вибирати файл. Зміни набудуть чинності з наступного запису.
settings-interface-behavior-bvh_directory-label = Тека для BVH-записів
settings-interface-behavior-bvh_directory-browse = Вибрати теку…
settings-interface-behavior-bvh_directory-clear = Очистити
settings-interface-behavior-bvh_directory-placeholder = Щоразу запитувати, куди зберігати
settings-interface-behavior-skeleton_mesh = Стиль попереднього перегляду скелета
settings-interface-behavior-skeleton_mesh-description = Відображати модель тіла суцільними 3D-фігурами замість простих ліній. Вимкніть на слабких пристроях.
settings-interface-behavior-skeleton_mesh-label = Використовувати 3D-фігури
settings-interface-behavior-skeleton_mesh-lines = Лінії
settings-interface-behavior-skeleton_mesh-mesh = 3D-фігури
settings-interface-behavior-controller_nav = Навігація геймпадом
settings-interface-behavior-controller_nav-description = Переміщуйте фокус по інтерфейсу за допомогою геймпада (лише коли він підключений): хрестовина або лівий стік перемикають елементи керування, A активує, B повертає назад. Утримання Ctrl або Alt зі стрілками на клавіатурі завжди працює так само.

## Serial settings
settings-serial = Послідовна консоль

# This cares about multilines
settings-serial-description = Це інформаційна стрічка для послідовного зв'язку.
    Може бути корисним, якщо вам потрібно знати, що прошивка не працює.
settings-serial-connection_lost = З’єднання через послідовний порт втрачено. Повторне підключення…
settings-serial-busy = Порт використовується для оновлення прошивки; після завершення робота консолі відновиться
settings-serial-opening = Відкриття послідовного порту…
settings-serial-open_failed = Не вдалося відкрити послідовний порт. Переконайтеся, що його не використовує інша програма і що ви маєте права доступу.
settings-serial-no_port = Не вибрано жодного послідовного пристрою
settings-serial-reboot = Перезавантажити
settings-serial-factory_reset = Скидання до заводських налаштувань

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Попередження:</b> Це скине трекер до заводських налаштувань.
    Це означає, що Wi-Fi та налаштування калібрування <b>будуть втрачені!</b>
settings-serial-factory_reset-warning-ok = Я знаю, що роблю
settings-serial-factory_reset-warning-cancel = Скасувати
settings-serial-serial_select = Вибір послідовного порту
settings-serial-get_wifi_scan = Сканувати мережу Wi-Fi
settings-serial-enter_pairing = Режим сполучення
settings-serial-exit_pairing = Вийти зі сполучення
settings-serial-calibrate = Відкалібрувати
settings-serial-six_side_calibrate = 6-стороннє калібрування
settings-serial-dfu = Перейти в DFU
settings-serial-meow = Няв!
settings-serial-save_logs = Зберегти у файл
settings-serial-send_command = Надіслати
settings-serial-send_command-placeholder = Команда…
settings-serial-history = Command history
settings-serial-disconnect = Від’єднатися
settings-serial-connect = Під’єднатися
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Попередження:</b> виконання команд послідовного порту може призвести до втрати даних або виходу трекерів із ладу.
settings-serial-send_command-warning-ok = Я знаю, що роблю
settings-serial-send_command-warning-cancel = Скасувати
settings-serial-search = Пошук у виводі
settings-serial-commands = Команди
settings-serial-module = Модуль
settings-serial-module-all = Усі модулі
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
settings-logs = Журнали
settings-logs-description = Переглядайте журнали в реальному часі. Звертаючись по допомогу, експортуйте їх і прикріпіть файл .zip до свого повідомлення.
settings-logs-tab-live = Наживо
settings-logs-tab-files = Файли ({ $count })
settings-logs-copy = Копіювати показані рядки
settings-logs-export_all = Експортувати всі журнали (.zip)
settings-logs-export-title = Експорт журналів
settings-logs-export-all = Усі файли журналів (.zip)
settings-logs-export-all-description = Усі файли журналів для звітів про помилки
settings-logs-export-source = Лише файли { $source } (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Експортувати 1 вибраний файл (.zip)
    [few] Експортувати { $count } вибрані файли (.zip)
    [many] Експортувати { $count } вибраних файлів (.zip)
    *[other] Експортувати { $count } вибраних файлів (.zip)
    }
settings-logs-sources = Джерела
settings-logs-module = Модуль
settings-logs-module-all = Усі модулі
settings-logs-source-all = Усі
settings-logs-source-dangofbt_server = Сервер
settings-logs-source-gui = Інтерфейс
settings-logs-source-openvr_driver = Драйвер OpenVR
settings-logs-source-bindings_provider = Швидкі команди SteamVR
settings-logs-level = Рівень
settings-logs-level-debug = Налагодження
settings-logs-level-info = Інформація
settings-logs-level-warn = Попередження
settings-logs-level-error = Помилка
settings-logs-logger = Логер
settings-logs-logger-all = Усі
settings-logs-search = Пошук повідомлень
settings-logs-filters = Фільтри
settings-logs-details-show = Показати деталі
settings-logs-details-hide = Приховати деталі
settings-logs-new_lines =
    { $count ->
    [one] { $count } новий рядок
    [few] { $count } нові рядки
    [many] { $count } нових рядків
    *[other] { $count } нових рядків
    }
settings-logs-status-live = Наживо
settings-logs-status-paused = Призупинено
settings-logs-status-file = Файл
settings-logs-lines =
    { $total ->
    [one] { $total } рядок
    [few] { $total } рядки
    [many] { $total } рядків
    *[other] { $total } рядків
    }
settings-logs-lines-filtered = { $shown } з { $total } рядків
settings-logs-pause = Призупинити
settings-logs-resume = Продовжити
settings-logs-clear = Очистити перегляд
settings-logs-open_folder = Відкрити папку журналів
settings-logs-back = Назад до файлів
settings-logs-viewing = Перегляд { $name }
settings-logs-files-empty = Файлів журналів ще немає.
settings-logs-files-current = поточний
settings-logs-files-part = Частина { $part }
settings-logs-files-count =
    { $count ->
    [one] { $count } файл
    [few] { $count } файли
    [many] { $count } файлів
    *[other] { $count } файлів
    }
settings-logs-files-view = Переглянути
settings-logs-files-save = Зберегти
settings-logs-order-oldest_first = Спочатку старіші
settings-logs-order-newest_first = Спочатку новіші
settings-logs-jump_latest = Перейти до останніх

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = У меню дій VRChat увімкніть «OSC > Enabled». Інформацію про аватар можна отримувати, навіть якщо за відстеження відповідає SteamVR.
settings-osc-vrchat-output_group = Вихід
settings-osc-vrchat-network_group = Мережа
settings-osc-vrchat-enable = Трекери OSC
settings-osc-vrchat-enable-description = Передає положення й орієнтацію трекерів у VRChat через OSC. Увімкніть цю опцію для автономної версії VRChat.
settings-osc-vrchat-avatar = Отримувати інформацію про аватар
settings-osc-vrchat-avatar-description = Висоту шолома й відстань між зап’ястями визначено за даними відстеження, а не за скелетом аватара.
settings-osc-vrchat-avatar-id = Ідентифікатор аватара
settings-osc-vrchat-eye-height = Висота очей аватара (з урахуванням масштабу)
settings-osc-vrchat-headset-height = Висота шолома (у просторі відстеження)
settings-osc-vrchat-wrist-distance = Відстань між зап’ястями
settings-osc-vrchat-wrist-hint = У налаштуваннях VRChat відкрийте розділ Tracking & IK і дозвольте передавання даних відстеження голови та зап’ясть через OSC.
settings-osc-vrchat-waiting = Дані ще не отримано
settings-driver-tracker-output = Надсилати дані трекерів у SteamVR
settings-driver-tracker-output-description = Якщо вимкнути цю опцію, дані зі шолома й контролерів і далі надходитимуть.
settings-routing-dual-title = Два канали передавання даних трекерів
settings-routing-dual-auto = В автоматичному режимі пріоритет має SteamVR. Якщо в ручному режимі надсилати дані про ту саму частину тіла обома каналами, у VRChat можуть з’явитися дублікати трекерів.
settings-routing-dual-overlap = Обидва канали налаштовано на передавання даних про ті самі частини тіла. У VRChat можуть з’явитися два набори трекерів.
settings-routing-only-driver = Використовувати лише SteamVR
settings-routing-only-osc = Використовувати лише OSC
settings-routing-keep-both = Залишити обидва канали
settings-osc-vrchat-network = Мережеві порти
settings-osc-vrchat-network-port_in =
    .label = Вхідний Порт
    .placeholder = Вхідний Порт (зазвичай: 9001)
settings-osc-vrchat-network-port_out =
    .label = Вихідний Порт
    .placeholder = Вихідний Порт (зазвичай: 9000)
settings-osc-vrchat-network-address = Мережева адреса
settings-osc-vrchat-network-address-description-v1 = Виберіть, за якою адресою надсилати дані. Можна залишити без змін для VRChat.
settings-osc-vrchat-network-address-placeholder = IP-адреса VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = Стан
settings-osc-vrchat-status-input = Вхід
settings-osc-vrchat-status-tracking = Обертання
settings-osc-vrchat-status-output = Вихід
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Не прослуховується
settings-osc-vrchat-status-input-listening = Прослуховування порту {$port}
settings-osc-vrchat-status-input-last-data = Останні дані від VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = Дані від VRChat ще не надходили.
settings-osc-vrchat-status-tracking-received = Остання отримана поза: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat підключено, але він не надсилає дані відстеження голови/зап'ясть. Увімкніть передачу даних відстеження OSC у налаштуваннях VRChat. <OscTrackingLink>Дізнайтеся, як це увімкнути.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Очікування підключення VRChat.
settings-osc-vrchat-status-output-idle = Немає цілі
settings-osc-vrchat-status-output-waiting = Ціль {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Надсилання на {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Ціль {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Останній надісланий кадр: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Жодного кадру ще не надіслано.
settings-osc-vrchat-status-source-manual = вручну
settings-osc-vrchat-status-source-auto = виявлено автоматично
settings-osc-vrchat-status-oscquery-disabled = OSCQuery вимкнено
settings-osc-vrchat-status-oscquery-advertising = Анонсування на порту {$port}
settings-osc-vrchat-status-oscquery-searching = Клієнтів VRChat ще не знайдено.
settings-osc-vrchat-status-oscquery-manual = Використовуються налаштування мережі, задані вручну.
settings-osc-vrchat-status-oscquery-discovered-title = Виявлені клієнти VRChat:
settings-osc-vrchat-status-oscquery-switch = Перемкнути
settings-osc-vrchat-status-oscquery-active = Активний
settings-osc-vrchat-status-network-mode = Режим мережі
settings-osc-vrchat-status-network-mode-auto = Автоматичний
settings-osc-vrchat-status-network-mode-manual = Ручний
settings-osc-vrchat-status-network-mode-manual_only = Використовується лише в ручному режимі мережі.
settings-osc-vrchat-status-network-mode-description = Автоматичний режим виявляє VRChat через OSCQuery. Ручний режим використовує вказані адресу та порти.
settings-osc-vrchat-status-network-manual-description = Налаштуйте локальний вхідний порт і ціль VRChat OSC вручну.
settings-osc-vrchat-status-badge-idle = Очікування
settings-osc-vrchat-status-badge-listening = Прослуховування
settings-osc-vrchat-status-badge-ready = Готово
settings-osc-vrchat-status-badge-found = Знайдено
settings-osc-vrchat-status-badge-searching = Пошук
settings-osc-vrchat-status-badge-disabled = Вимкнено
settings-osc-vrchat-status-badge-error = Помилка
settings-osc-vrchat-status-badge-received = Отримано
settings-osc-vrchat-status-badge-not-sent = Не надіслано
settings-osc-vrchat-status-badge-unknown = Невідомо

## VMC OSC settings
settings-osc-vmc = Віртуальне захоплення руху (VMC)
settings-osc-vmc-description = Змінення настройок протоколу VMC (Virtual Motion Capture) щоб надсилати дані про кістки { -app-name } та отримувати дані про кістки з інших програм.
settings-mocap-position_group = Положення тіла в мокапі
settings-mocap-bvh_group = Запис BVH
settings-osc-vmc-output_group = Трансляція VMC
settings-osc-vmc-network_group = Мережа
settings-osc-vmc-enable = Увімкнути VMC
settings-osc-vmc-enable-description = Перемикайте відправку та отримання даних.
settings-osc-vmc-network = Мережеві порти
settings-osc-vmc-network-description = Встановіть порти для прослуховування і відправки даних по VMC
settings-osc-vmc-network-port_in =
    .label = Вхідний Порт
    .placeholder = Вхідний Порт (зазвичай: 39540)
settings-osc-vmc-network-port_out =
    .label = Вихідний Порт
    .placeholder = Вихідний Порт (зазвичай: 39539)
settings-osc-vmc-network-address = Мережева адреса
settings-osc-vmc-network-address-description = Виберіть, за якою адресою надсилати дані через VMC
settings-osc-vmc-network-address-placeholder = IPv4-адреса
settings-osc-vmc-avatar_group = Аватар
settings-osc-vmc-vrm = Модель VRM
settings-osc-vmc-vrm-description = Завантажте модель VRM або GLB, щоб використовувати пропорції її скелета у VMC.
settings-osc-vmc-vrm-untitled_model = Модель без назви
settings-osc-vmc-vrm-file_select = Перетягніть модель для використання або <u>знайдіть</u>
settings-osc-vmc-anchor_hip = Якір у стегон
settings-osc-vmc-anchor_hip-description = Фіксує таз під час трансляції сидячи. Вимкніть цю опцію, щоб таз рухався разом із вами.
settings-osc-vmc-mirror_tracking = Дзеркальний трекінг
settings-osc-vmc-mirror_tracking-description = Віддзеркалити трекери горизонтально.
settings-osc-vmc-status-input = Вхід
settings-osc-vmc-status-output = Вихід
settings-osc-vmc-status-vrm = Модель VRM
settings-osc-vmc-status-input-idle = Не прослуховується
settings-osc-vmc-status-input-listening = Прослуховування порту {$port}
settings-osc-vmc-status-input-last-data = Останні отримані дані: {$elapsed}.
settings-osc-vmc-status-input-no-data = Дані ще не надходили.
settings-osc-vmc-status-output-idle = Немає цілі
settings-osc-vmc-status-output-waiting = Ціль {$address}:{$port}, кадрів ще не надіслано
settings-osc-vmc-status-output-sending = Надсилання на {$address}:{$port}
settings-osc-vmc-status-output-target = Ціль {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Останній надісланий кадр: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Жодного кадру ще не надіслано.
settings-osc-vmc-status-vrm-none = Модель не завантажено, використовуються оцінені зміщення кісток.
settings-osc-vmc-status-vrm-loaded = Модель завантажено, використовуються її зміщення кісток.
settings-osc-vmc-status-title = Стан
settings-osc-vmc-status-badge-idle = Очікування
settings-osc-vmc-status-badge-listening = Прослуховування
settings-osc-vmc-status-badge-ready = Готово
settings-osc-vmc-status-badge-disabled = Вимкнено
settings-osc-vmc-status-badge-error = Помилка

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Вхідний і вихідний порти не можуть збігатися!
settings-osc-common-network-port_banned_error = Порт { $port } не можна використовувати!

## Advanced settings
settings-utils-advanced = Додатково
settings-utils-advanced-danger_zone = Небезпечна зона
settings-utils-advanced-danger_zone-description = Ці дії видаляють ваші налаштування і не можуть бути скасовані.
settings-utils-advanced-reset-gui = Скинути налаштування інтерфейсу
settings-utils-advanced-reset-gui-description = Відновити стандартні налаштування інтерфейсу.
settings-utils-advanced-reset-gui-label = Скинути інтерфейс
settings-utils-advanced-reset-server = Скинути налаштування відстеження
settings-utils-advanced-reset-server-description = Повернутися до стандартних профілів і відновити їхні стандартні налаштування відстеження.
settings-utils-advanced-reset-server-label = Скинути відстеження
settings-utils-advanced-reset-all = Скинути всі налаштування
settings-utils-advanced-reset-all-description = Відновити стандартні налаштування інтерфейсу та повернутися до стандартних профілів із їхніми стандартними налаштуваннями відстеження.
settings-utils-advanced-reset-all-label = Скинути все
settings-utils-advanced-reset_warning = <b>Увага:</b> Це скине { $type ->
    [gui] ваші налаштування інтерфейсу
    [server] ваші налаштування відстеження
    *[all] всі ваші налаштування
    } до значень за замовчуванням.{ $type ->
    [gui] {""}
    *[other] {" "}Ви повернетеся до стандартних налаштувань і профілів користувачів.
    }
    Ви впевнені, що хочете це зробити?
settings-utils-advanced-reset_warning-reset = Скинути налаштування
settings-utils-advanced-reset_warning-cancel = Скасувати
settings-utils-advanced-folders_group = Папки
settings-utils-advanced-open_data-v1 = Папка конфігурації
settings-utils-advanced-open_data-description-v1 = Відкрити папку конфігурації { -app-name } із файлами налаштувань у провіднику
settings-utils-advanced-open_data-label = Відкрити папку
settings-utils-advanced-open_logs = Папка журналів
settings-utils-advanced-open_logs-description = Відкрити папку журналів { -app-name } у провіднику, де зберігаються логи застосунку
settings-utils-advanced-open_logs-label = Відкрити папку

## Home Screen
settings-home-list-layout = Макет списку трекерів
settings-home-list-layout-desc = Оберіть один із доступних макетів головного екрана
settings-home-list-layout-grid = Сітка
settings-home-list-layout-table = Таблиця
settings-home-table_columns = Стовпці таблиці
settings-home-table_columns-desc = Оберіть, які стовпці відображатимуться в таблиці трекерів
settings-home-table_columns-move_up = Перемістити { $column } ліворуч
settings-home-table_columns-move_down = Перемістити { $column } праворуч
settings-home-display_group = Відображення
settings-home-tracker_display = Інформація про трекер
settings-home-tracker_display-desc = Оберіть, які додаткові відомості показувати на трекерах
settings-home-tracker_display-battery_runtime_estimate = Оцінка часу роботи від батареї
settings-home-tracker_display-battery_voltage = Напруга батареї
settings-home-tracker_display-numeric_signal = Числове значення рівня сигналу
settings-home-tracker_display-status_details = Відомості про стан трекера
settings-home-sidebar = Показати праву панель
settings-home-sidebar-desc = Показувати панель контрольного списку відстеження та 3D-попереднього перегляду скелета на головному екрані ПК.
settings-home-sidebar_layout = Макет правої панелі
settings-home-sidebar_layout-desc = Виберіть, чи чек-ліст і 3D-попередній перегляд ділять панель навпіл, чи по черзі займають усю область.
settings-home-sidebar_layout-split = Навпіл (50/50)
settings-home-sidebar_layout-full = На всю панель (по черзі)
settings-home-preview_height = Показувати зріст у 3D-перегляді
settings-home-preview_height-desc = Показувати позначку оціненого або виміряного зросту у верхньому лівому куті 3D-попереднього перегляду скелета.

## Tracking Checklist
settings-tracking_checklist-active_steps = Активні кроки
settings-tracking_checklist-active_steps-desc = Оберіть, які кроки відображаються в контрольному списку відстеження. Вимкнення кроку приховує його, доки ви знову не ввімкнете його — на відміну від «Ігнорувати», яке діє лише протягом поточного сеансу.

## Setup/onboarding menu
onboarding-skip = Пропустити налаштування
onboarding-continue = Продовжити
onboarding-previous_step = Попередній крок
onboarding-setup_warning = <b>Попередження:</b> Початкова настройка потрібна для хорошого відстеження,
    це потрібно, якщо ви вперше використовуєте { -app-name }.
onboarding-setup_warning-skip = Пропустити налаштування
onboarding-setup_warning-cancel = Продовжити налаштування

## Quiz
onboarding-quiz_continue = Продовжити
onboarding-quiz_back = Назад
onboarding-quiz-slimeset-title = Який тип трекерів ви підключаєте?
onboarding-quiz-slimeset-official-sets = Трекери SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = Сторонні або DIY-трекери
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 і V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi трекер
onboarding-quiz-slimeset-answer-dongle = Трекер із приймачем
onboarding-quiz-usage-title = Для чого ви використовуватимете трекери?
onboarding-quiz-usage-description = Якщо ви плануєте використовувати { -app-name } для кількох цілей, відповідні налаштування можна змінити пізніше.
onboarding-quiz-usage-answer-VRC = VR-ігри (напр., VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Захоплення руху та VTubing
onboarding-quiz-runtime-title = Ви запускаєте ігри через SteamVR чи безпосередньо на шоломі (автономно)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Автономно
onboarding-quiz-mocap_preferences-title = Параметри захоплення руху
onboarding-quiz-mocap_preferences-desc = Укажіть, як ви плануєте використовувати { -app-name } для захоплення руху або VTubing
onboarding-quiz-mocap_preferences-playspace-title = Який ваш ігровий простір?
onboarding-quiz-mocap_preferences-playspace-desc = Якщо ви стоїте, { -app-name } намагатиметься відстежувати ходьбу замість того, щоб фіксувати вас на одному місці.
onboarding-quiz-mocap_preferences-playspace-sitting = Сидячи
onboarding-quiz-mocap_preferences-playspace-standing = Стоячи
onboarding-quiz-mocap_preferences-vrm_model-title = Чи маєте ви VRM-модель? (Необов'язково)
onboarding-quiz-mocap_preferences-vrm_model-desc = Завантаження VRM-моделі покращить якість відстеження та сумісність із застосунками, що використовують VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = Ви носите трекер або VR-шолом на голові?
onboarding-quiz-mocap_preferences-head_tracker-yes = Так
onboarding-quiz-mocap_preferences-head_tracker-no = Ні
onboarding-quiz-mocap_preferences-head_tracker_location-title = Де розташований ваш головний трекер?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Лоб
onboarding-quiz-mocap_preferences-head_tracker_location-face = Обличчя

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Назад
onboarding-wifi_creds-v2 = Трекери через Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = Більшість трекерів (наприклад, трекери SlimeVR 1.0, 1.1 та 1.2) використовують Wi-Fi для підключення до сервера.
    Укажіть облікові дані мережі Wi-Fi, до якої зараз підключено ваш пристрій.
onboarding-wifi_creds-continue = Продовжити з Wi-Fi
onboarding-wifi_creds-submit = Підтвердити!
onboarding-wifi_creds-retry = Повторити
onboarding-wifi_creds-ssid-label = Назва Wi-Fi
onboarding-wifi_creds-ssid =
    .placeholder = Введіть назву Wi-Fi
onboarding-wifi_creds-ssid-required = Назва Wi-Fi обов'язкова
onboarding-wifi_creds-ssid-scan =
    .placeholder = Виберіть мережу Wi-Fi
onboarding-wifi_creds-network_band_tip = Трекери підтримують лише мережі Wi-Fi 2,4 ГГц. Якщо вашої мережі немає у списку, переконайтеся, що на маршрутизаторі ввімкнено діапазон 2,4 ГГц.
onboarding-wifi_creds-scan_idle = Підключіть трекер через USB, щоб знайти мережі Wi-Fi поблизу.
onboarding-wifi_creds-scanning = Сканування мереж Wi-Fi...
onboarding-wifi_creds-scan_unsupported = Прошивка цього трекера ще не підтримує сканування Wi-Fi. Введіть назву мережі вручну.
onboarding-wifi_creds-scan_failed = Не вдалося виконати сканування Wi-Fi на трекері.
onboarding-wifi_creds-scan_error_no_device = Не вдалося знайти трекер через USB для сканування мереж Wi-Fi.
onboarding-wifi_creds-scan_error_no_logs = Не вдалося прочитати журнали послідовного порту з трекера під час сканування Wi-Fi.
onboarding-wifi_creds-rescan = Сканувати знову
onboarding-wifi_creds-enter_manually = Не бачите своєї мережі? Введіть її вручну
onboarding-wifi_creds-use_scanned = Вибрати зі знайдених мереж
onboarding-wifi_creds-password =
    .label = Пароль
    .placeholder = Введіть пароль Wi-Fi
onboarding-wifi_creds-dongle-title = Трекери з донглом
onboarding-wifi_creds-dongle-description = Якщо ваші трекери постачалися з донглом, підключіть його до свого пристрою — і все готово до роботи!
onboarding-wifi_creds-dongle-wip = Цей розділ ще в розробці. Незабаром з'явиться окрема сторінка для керування трекерами, що підключаються через донгл.
onboarding-wifi_creds-dongle-continue = Продовжити з донглом
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Правила доступу udev до обладнання не знайдено
install-info_udev-rules_warning = Правила доступу через udev необхідні для доступу до послідовної консолі та підключення донгла. Вставте наведену нижче команду в термінал, щоб додати правила udev.
install-info_udev-rules_modal_button = Закрити
install-info_udev-rules_modal-dont-show-again_checkbox = Більше не показувати

## Setup start
onboarding-home = Ласкаво просимо до { -app-name }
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
onboarding-home-start = Давайте налаштуємося!

## Tracker connection setup
onboarding-connect_tracker-title = Підключіть трекери
onboarding-connect_tracker-description = Введіть дані вашої мережі Wi-Fi нижче й надішліть один раз. Кожен трекер, який ви підключите через USB зараз або пізніше, автоматично використовуватиме ці облікові дані.
onboarding-connect_tracker-learn_more = Докладніше
onboarding-connect_tracker-issue-serial = У мене виникли проблеми з підключенням!
onboarding-connect_tracker-usb = USB-трекер
onboarding-connect_tracker-tracker_mac_name = Wi-Fi трекер ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB трекер ({ $port })
onboarding-connect_tracker-network_profile-ignore = Я налаштував брандмауер і знаю, що роблю
onboarding-connect_tracker-waiting_first_title = Очікування першого трекера
onboarding-connect_tracker-waiting_first_desc = Підключіть трекер через USB, щоб почати.
onboarding-connect_tracker-scan_results_title = Виберіть мережу та введіть пароль
onboarding-connect_tracker-scan_results_desc = Введіть дані Wi-Fi ліворуч, щоб підключити трекери.
onboarding-connect_tracker-all_caught_up = Усе готово. Можете підключати інші трекери будь-коли
onboarding-connect_tracker-shake_tip = Не знаєте, який трекер де? Потрусіть трекер, щоб він підсвітився у списку.
onboarding-connect_tracker-close = Закрити
onboarding-connect_tracker-connection_status-serial_init = Підключення до послідовного пристрою
onboarding-connect_tracker-connection_status-obtaining_mac_address = Отримання MAC-адреси трекера
onboarding-connect_tracker-connection_status-provisioning = Надсилання даних Wi-Fi
onboarding-connect_tracker-connection_status-connecting = Спроба підключення до Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = Шукаю сервер
onboarding-connect_tracker-connection_status-connection_error = Не вдається підключитися до мережі Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Не вдалося знайти сервер
onboarding-connect_tracker-connection_status-done = Підключено до сервера
onboarding-connect_tracker-connection_status-no_serial_log = Не вдалося отримати журнали з трекера
onboarding-connect_tracker-connection_status-no_serial_device_found = Не вдалося знайти трекер через USB
onboarding-connect_tracker-connection_error-desc = Переконайтеся, що назву (SSID) і пароль Wi-Fi введено правильно, а мережа 2.4 ГГц активна.
onboarding-connect_tracker-could_not_find_server-desc = Трекер підключився до Wi-Fi, але не зміг знайти сервер { -app-name } у вашій локальній мережі. Перевірте налаштування брандмауера.
onboarding-connect_serial-error-modal-no_serial_log = Трекер увімкнено?
onboarding-connect_serial-error-modal-no_serial_log-desc = Переконайтеся, що трекер увімкнений і підключений до комп'ютера.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Трекери не підключенно
    [one] 1 трекер підключенний
    [few] { $amount } трекерів підключенно
    [many] { $amount } трекерів підключенно
    *[other] { $amount } трекерів підключенно
    }
onboarding-connect_tracker-setting_up = Налаштування ({ $amount })
onboarding-connect_tracker-next = Я підключив усі свої трекери

## Tracker assignment setup
onboarding-assign_trackers-title = Призначити трекери
onboarding-assign_trackers-description = Виберімо, який трекер куди кріпиться. Натисніть на місце, де хочете розмістити трекер.
onboarding-assign_trackers-drag_description = Натисніть на частину тіла, щоб призначити трекер. Для переміщення перетягніть його на вільне місце, а для обміну місцями — на інший трекер.
onboarding-assign_trackers-reset_assignments = Скинути всі призначення

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } з 1 трекеру призначенно
    [few] { $assigned } з { $trackers } трекерів призначенно
    [many] { $assigned } з { $trackers } трекерів призначенно
    *[other] { $assigned } з { $trackers } трекерів призначенно
    }
onboarding-assign_trackers-all_assigned-title = Усі трекери призначено!
onboarding-assign_trackers-all_assigned-description = Ви готові перейти до наступного кроку
onboarding-assign_trackers-no_trackers-title = Немає підключених трекерів
onboarding-assign_trackers-no_trackers-description = Підключіть трекер, щоб почати призначати його на частину тіла
onboarding-assign_trackers-no_trackers-connect = Підключити трекери
onboarding-assign_trackers-show_all = Показати всі частини тіла
onboarding-assign_trackers-show_all-short = Показати всі частини
onboarding-assign_trackers-tap_modal-title = Торкніться для призначення
onboarding-assign_trackers-tap_modal-description = Двічі постукайте по трекеру, який хочете призначити, або натисніть його кнопку один раз. Також можна перетягнути трекер зі списку.
onboarding-assign_trackers-tap_modal-cancel = Скасувати
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] Залишилося призначити { $remaining } трекер
    [few] Залишилося призначити { $remaining } трекери
    [many] Залишилося призначити { $remaining } трекерів
    *[other] Залишилося призначити { $remaining } трекера
    }
onboarding-assign_trackers-mobile-idle_hint = Натисніть на точку на тілі або відкрийте список нижче
onboarding-assign_trackers-mobile-idle_hint-open = Виберіть трекер, а потім натисніть відповідну точку на тілі
onboarding-assign_trackers-mobile-choose_tracker = Виберіть трекер для: { $part }
onboarding-assign_trackers-mobile-choose_tracker-hint = Або двічі постукайте по ньому на тілі
onboarding-assign_trackers-mobile-choose_tracker-current = Зараз: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Виберіть місце для { $tracker }
onboarding-assign_trackers-mobile-choose_spot-hint = Натисніть на точку на тілі вище
onboarding-assign_trackers-mobile-unassign = Скасувати призначення: { $part }
onboarding-assign_trackers-role-controller = Контролер
onboarding-assign_trackers-role-fallback = Резерв
onboarding-assign_trackers-tab-body = Тіло
onboarding-assign_trackers-tab-fingers = Пальці
onboarding-assign_trackers-tab-toes = Пальці ніг
onboarding-assign_trackers-side-right = Справа
onboarding-assign_trackers-side-left = Зліва

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Сторона тіла

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Дзеркальний вигляд
onboarding-assign_trackers-finger-thumb = Великий палець
onboarding-assign_trackers-finger-index = Вказівний палець
onboarding-assign_trackers-finger-middle = Середній палець
onboarding-assign_trackers-finger-ring = Безіменний палець
onboarding-assign_trackers-finger-little = Мізинець
onboarding-assign_trackers-toes-middle = Середні пальці ніг
onboarding-assign_trackers-toe-big = Великий палець ноги
onboarding-assign_trackers-toe-index = Другий палець ноги
onboarding-assign_trackers-toe-middle = Середній палець ноги
onboarding-assign_trackers-toe-ring = Безіменний палець ноги
onboarding-assign_trackers-toe-little = Мізинець ноги
onboarding-assign_trackers-joint-distal = Дистальна
onboarding-assign_trackers-joint-intermediate = Середня
onboarding-assign_trackers-joint-proximal = Проксимальна
onboarding-assign_trackers-joint-metacarpal = П'ясткова

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part } призначено, але також потрібно призначити: { $missing }!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } усе ще потребує трекера
    [few] { $parts } усе ще потребують трекерів
    [many] { $parts } усе ще потребують трекерів
    *[other] { $parts } усе ще потребують трекерів
    }

## Tracker mounting method choose
onboarding-choose_mounting = Який спосіб калібрування положення використовувати?

# Multiline text
onboarding-choose_mounting-description = Орієнтація кріплення коригується для розміщення трекерів на вашому тілі.

## Mounting method
mounting_method_modal-title = Як ви хочете відкалібрувати трекери?
mounting_method_modal-description = Орієнтація кріплення коригує положення трекерів на вашому тілі. Ви зможете змінити це пізніше в налаштуваннях.

# Italicized text
mounting_method-preparation = Перед калібруванням кроком або позою станьте прямо та виконайте повне скидання.
mounting_method-recommended = Рекомендовано
mounting_method-select = Вибрати
mounting_method-step = Калібрування кроком
mounting_method-step-description = Почніть із кроку вперед. У режимі з підказками вас можуть попросити виконати додаткові рухи.
mounting_method-step-needs_positional_head = Потрібен шолом або трекер із відстеженням позиції.
mounting_method-pose = Калібрування позою
mounting_method-pose-description = Прийміть позу лижника, щоб відкалібрувати трекери.
mounting_method-manual = Ручне налаштування кріплення
mounting_method-manual-description = Виберіть орієнтацію кріплення вручну для кожного трекера.

## Tracker step mounting setup
onboarding-step_mounting-title = Калібрування кріплення кроком
onboarding-step_mounting-description = Щоб трекери працювали правильно, нам потрібно задати для них орієнтацію кріплення відповідно до того, як вони фізично закріплені на тілі.
onboarding-step_mounting-step-title = Калібрування кріплення кроком
onboarding-step_mounting-step-0 = 1. Натисніть кнопку «Калібрування кріплення».
onboarding-step_mounting-step-1 = 2. Ступіть лівою ногою прямо вперед і поставте праву ногу поруч із лівою. Станьте прямо, поставте стопи на ширині стегон, опустіть руки й завмріть.

## Step mounting calibration
step_mounting-title = Калібрування кріплення кроком

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Ступіть лівою ногою прямо вперед і поставте праву ногу поруч із лівою. Станьте прямо, поставте стопи на ширині стегон, опустіть руки й завмріть.
step_mounting-instructions-RECORDING = Після зупинки не рухайтеся — запис ще триває.
step_mounting-instructions-NEED_MORE_MOVEMENT = Виконайте наступний рух, як показано. Випростайтеся, опустіть руки й завмріть.
step_mounting-instructions-PROCESSING = Зачекайте, обчислюємо зміщення кріплення...
step_mounting-status-WAITING_FOR_MOVEMENT = Очікування руху...
step_mounting-status-RECORDING = Запис вашого кроку...
step_mounting-status-NEED_MORE_MOVEMENT = Зробіть ще один крок або крок назад...
step_mounting-status-PROCESSING = Обробка...
step_mounting-status-DONE = Готово!
step_mounting-status-ERROR_NO_DATA = Не вдалося виявити рух. Спробуйте ще раз.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = За рухами не вдалося визначити єдиний напрямок. Виконайте показаний рух, не повертаючись, випростайтеся й спробуйте ще раз.
step_mounting-status-ERROR_TIMEOUT = Вичерпано час очікування руху. Спробуйте ще раз.
step_mounting-cancel = Скасувати
step_mounting-close = Закрити
step_mounting-recording = Останні 8 записів даних датчиків зберігаються на цьому пристрої. Шукайте файли step-*.tsv у папці журналів.
step_mounting-open-error = Не вдалося відкрити папку журналів.
step_mounting-next = Наступний крок
step_mounting-retry = Спробувати ще раз
step_mounting-intro = Щоб відкалібрувати напрямок трекерів, зробіть один крок уперед. Якщо даних забракне, виконуйте додаткові рухи по одному за підказками.
step_mounting-quick-intro = Дивіться прямо перед собою й не рухайтеся до сигналу для кроку. Якщо звук увімкнено, ви почуєте сигнал. Ступіть лівою ногою прямо вперед і поставте праву ногу поруч із лівою. Станьте прямо, поставте стопи на ширині стегон, опустіть руки й завмріть. Інших рухів не потрібно.
step_mounting-quick-partial = Попередні налаштування збереглися лише в трекерів без придатних даних. Спробуйте варіант «З підказками» в налаштуваннях.
step_mounting-space = Звільніть достатньо місця, щоб вільно ступити вперед і підняти руки. Залишайтеся в зоні відстеження шолома.
step_mounting-stance = Станьте прямо, поставте стопи паралельно на ширині стегон. Розслабте руки й опустіть їх уздовж тіла. Дивіться прямо перед собою й не рухайтеся до сигналу.
step_mounting-ready = Усе готово. Зберігайте цю позу, коли натискатимете «Почати».
step_mounting-checking = Перевіряємо готовність трекерів і шолома…
step_mounting-keep-facing = Увесь час дивіться в одному напрямку. Під час руху не повертайте голову, щоб подивитися на екран.
step_mounting-prepare-next = Наступний рух
step_mounting-prepare-repeat = Не вдалося розпізнати останній рух. Приготуйтеся повторити його.
step_mounting-countdown = Завмріть. Початок через { $seconds } с
step_mounting-start-now = Починайте
step_mounting-repeat-now = Повторіть рух зараз
step_mounting-motion-Stand-title = Станьте прямо й завмріть
step_mounting-motion-Stand-description = Поставте стопи паралельно на ширині стегон, спираючись на всю стопу. Опустіть руки й дивіться прямо перед собою. Не рухайтеся до наступної підказки.
step_mounting-motion-Step-title = Зробіть один крок зручної довжини
step_mounting-motion-Step-description = Ступіть лівою ногою прямо вперед і поставте праву ногу поруч із лівою. Станьте прямо, поставте стопи на ширині стегон, опустіть руки й завмріть.
step_mounting-side-warning = Першою рухалася права сторона. Якщо ви ступили з лівої ноги, перевірте ці призначення.
step_mounting-side-arm = Поміняти сторони, якщо це повториться на наступному кроці
step_mounting-side-disarm = Скасувати автоматичну заміну
step_mounting-side-swapped = Ліву й праву сторони поміняно місцями. Виконайте повне скидання й повторіть калібрування.
step_mounting-side-undo = Скасувати заміну
step_mounting-motion-Step-again = Крок був закороткий для вимірювання. Якщо це безпечно, зробіть ще один зручний крок уперед або назад, не розвертаючись. Вирівняйте стопи й завмріть.
step_mounting-motion-Bend-title = Трохи зігніть коліна
step_mounting-motion-Bend-description = Станьте нерухомо, опустивши руки. Трохи присядьте, спрямовуючи коліна вперед над носками. Не відривайте п’ят від підлоги. Випростайтеся й знову завмріть.
step_mounting-shin-weak = Неясний напрямок гомілки
step_mounting-shin-next-run = Під час наступного калібрування дивіться прямо перед собою. До й після присідання стійте прямо й нерухомо. Спрямовуйте коліна вперед над носками, не відриваючи п’ят від підлоги.
step_mounting-motion-Heels-title = Підніміть і опустіть п’яти
step_mounting-motion-Heels-description = Не відривайте носків від підлоги. Повільно підніміть обидві п’яти один раз, затримайтеся й опустіть їх одночасно. Завмріть на секунду й дочекайтеся наступної підказки.
step_mounting-motion-Arms-title = Підніміть обидві прямі руки перед собою
step_mounting-arm-stance = Під час скидання й кроку тримайте руки вздовж тіла, не згинаючи зап’ясть. Не розмахуйте руками.
step_mounting-motion-Arms-description = Не згинаючи зап’ясть, підніміть обидві прямі руки перед собою до рівня плечей. Не розводьте їх у боки. Опустіть руки вздовж тіла й завмріть.
step_mounting-motion-Lean-title = Нахиліть тулуб уперед
step_mounting-motion-Lean-description = Не відриваючи стоп від підлоги, нахиліться вперед, згинаючись у кульшових суглобах. Не повертайтеся. Повністю випростайтеся, опустіть руки й завмріть.
step_mounting-replay = Показати рух ще раз
step_mounting-body-progress = Готово частин тіла: { $ready } із { $total }
step_mounting-body-results = Результати за частинами тіла
step_mounting-issue-Pending = Виконайте показаний рух
step_mounting-issue-Missing = Немає свіжих даних. Під’єднайте трекер знову
step_mounting-issue-Gap = Замало даних без пропусків
step_mounting-issue-Moving = Випростайтеся й завмріть
step_mounting-issue-Weak = Напрямок неясний
step_mounting-issue-Inconsistent = Напрямки не збігаються
step_mounting-issue-Ready = Готово. Результат збережено для цього калібрування
step_mounting-issue-Applied = Застосовано
step_mounting-issue-AppliedEstimate = Застосовано (оцінка)
step_mounting-issue-Unavailable = Не застосовано. Змінився трекер або його призначення
step_mounting-unapplied-Pending = Без змін. Рух не завершено
step_mounting-unapplied-Missing = Без змін. Немає свіжих даних трекера
step_mounting-unapplied-Gap = Без змін. Замало даних без пропусків
step_mounting-unapplied-Moving = Без змін. Наприкінці не вдалося зафіксувати нерухому пряму позу
step_mounting-unapplied-Weak = Без змін. Не вдалося визначити напрямок
step_mounting-unapplied-Inconsistent = Без змін. Виміряні напрямки не збіглися
step_mounting-unapplied-Ready = Оцінка готова, але її не застосовано
step_mounting-unapplied-Unavailable = Без змін. Змінився трекер або його призначення
step_mounting-result-applied = Налаштування кріплення застосовано для { $applied } із { $total } частин тіла.
step_mounting-result-partial = Налаштування кріплення застосовано для { $applied } із { $total } частин тіла. Решта налаштувань не змінилася.
step_mounting-result-none = Налаштування кріплення не змінилися. Перевірте вказані частини тіла й почніть заново.
step_mounting-verify-title = Перевірте результат
step_mounting-verify-description = Підніміть ліве коліно, потім праве. Переконайтеся, що обидва коліна спрямовані вперед. По черзі підніміть носок кожної ноги. Якщо на моделі рухається протилежна нога, перевірте призначення трекерів перед повторним калібруванням.
step_mounting-verify-arms = Підніміть ліву руку, потім праву. Переконайтеся, що на моделі рухаються рука й кисть з того самого боку. Якщо рухається протилежний бік, перевірте призначення трекерів рук і кистей.
step_mounting-start-new = Нове калібрування
step_mounting-error-start = Не вдалося почати калібрування кріплення.
step_mounting-error-cancel = Не вдалося скасувати калібрування кріплення.
step_mounting-error-reset = Не вдалося виконати повне скидання.
step_mounting-error-directions = За рухами не вдалося визначити єдиний напрямок. Виконайте показаний рух, не повертаючись, випростайтеся й спробуйте ще раз.
step_mounting-status-ERROR_HEAD_TRACKING = Відстеження шолома змінилося або перервалося. Залишайтеся в зоні відстеження. Коли відстеження стабілізується, почніть заново. Налаштування кріплення не змінилися.
overlay-repeat-motion = Повторити рух
overlay-retry-unapplied = Повторно виміряти пропущені частини
overlay-details = Докладніше
overlay-next = Наступне
overlay-previous = Попереднє
overlay-saving = Збереження калібрування…
overlay-save-failed = Не вдалося зберегти калібрування.
overlay-input-unavailable = Контролери недоступні. Продовжте на комп’ютері.
overlay-display = Вигляд
overlay-low-battery = Низький заряд
overlay-pin = Закріпити в кімнаті
overlay-unpin = Слідувати за головою
overlay-drag = Наведіть промінь на заголовок рухомої панелі й переміщуйте її, утримуючи курок.
overlay-distance = Відстань
overlay-height = Висота
overlay-size = Розмір
overlay-opacity = Непрозорість
overlay-defaults = Типові значення
overlay-display-error = Не вдалося зберегти налаштування вигляду.
overlay-action-error = Дія недоступна. Перевірте пристрої.
overlay-swap-armed = Повторіть крок, щоб підтвердити перестановку.
overlay-back = Назад
overlay-paused = Вимірювання призупинено
overlay-pause = Призупинити вимірювання
overlay-resume = Продовжити вимірювання
overlay-retry-save = Повторити збереження
overlay-height-calibration = Виміряти зріст
settings-general-step_mounting_algorithm = Алгоритм калібрування кроком
settings-general-step_mounting_algorithm-description = Виберіть, як калібрування кроком визначає напрямок трекера за вашим кроком.
settings-general-step_mounting_algorithm-enhanced = З підказками
settings-general-step_mounting_algorithm-enhanced-description = Враховує зміщення під час кроку й обертання трекерів. Пропонує додаткові рухи, лише якщо напрямок неясний.
settings-general-step_mounting_algorithm-quick = Швидкий крок
settings-general-step_mounting_algorithm-quick-description = Достатньо одного кроку. Для кожного трекера застосовується розрахований напрямок, навіть якщо оцінка непевна.
settings-general-step_mounting_algorithm-quick-warning = «Швидкий крок» може дати менш точний результат.
settings-general-step_mounting_algorithm-classic = Класичний
settings-general-step_mounting_algorithm-classic-description = Відповідає оригінальному SlimeVR: подвійно інтегрує прискорення в межах мінімум 3-секундного вікна й порівнює зміщення між початком і кінцем.
settings-general-fk_settings-constraint_mode = Профіль обмежень суглобів
settings-general-fk_settings-constraint_mode-description = Виберіть між розділеними анатомічними обмеженнями та конусами обмежень оригінального SlimeVR для A/B-порівняння.
settings-general-fk_settings-constraint_mode-anatomical = Покращений (анатомічний)
settings-general-fk_settings-constraint_mode-anatomical-description = Розділяє поворот щиколотки вбік та інверсію/еверсію, пов'язує скручування коліна зі згинанням, відокремлює бічний згин ліктя від обертання передпліччя й повторно застосовує обмеження до стоп після IK.
settings-general-fk_settings-constraint_mode-classic = Класичний
settings-general-fk_settings-constraint_mode-classic-description = Відповідає конусам обмежень оригінального SlimeVR (конус 55° для щиколотки, 65° для коліна, без повторного обмеження щиколотки після IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Самостійна прив'язка
onboarding-manual_mounting-description = Натисніть на кожен трекер і виберіть, як вони розташовані
onboarding-manual_mounting-next = Наступний крок
onboarding-manual_mounting-automatic-title = Відкалібровано автоматично
onboarding-manual_mounting-automatic-description = Їх налаштувало калібрування кріплення. Виберіть трекер, щоб задати його напрямок вручну.
onboarding-manual_mounting-assign_link-title = Не вистачає трекера?
onboarding-manual_mounting-assign_link-description = Тут відображаються лише трекери, призначені на частину тіла

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Калібрування положення
onboarding-automatic_mounting-description = Щоб трекери працювали правильно, нам потрібно задати для них орієнтацію кріплення відповідно до того, як вони фізично закріплені на тілі.
onboarding-automatic_mounting-manual_mounting = Самостійна прив'язка
onboarding-automatic_mounting-next = Наступний крок
onboarding-automatic_mounting-prev_step = Попередній крок
onboarding-automatic_mounting-done-title = Орієнтацію кріплення відкалібровано.
onboarding-automatic_mounting-done-description = Калібрування кріплення завершено!
onboarding-automatic_mounting-done-restart = Спробуйте знову
onboarding-automatic_mounting-mounting_reset-title = Калібрування положення
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Присядьте в позу «лижника», зігнувши ноги та нахиливши верхню частину тіла вперед{ $feet ->
    [tiptoe] , піднявшись на носки
    *[flat] { "" }
    }. { $arms ->
    [forward] Витягніть руки прямо перед собою.
    [tpose_up] Розведіть руки в сторони під кутом 90 градусів.
    [tpose_down] Опустіть руки вздовж тіла.
    *[back] Тримайте руки зігнутими.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Натисніть кнопку «Калібрування кріплення» й зачекайте 3 секунди, доки орієнтація кріплення трекерів скинеться.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Встаньте на носки, спрямувавши обидві стопи вперед. Або ж можете виконати це сидячи на стільці.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Натисніть кнопку «Калібрування стоп» й зачекайте 3 секунди, доки орієнтація кріплення трекерів скинеться.
onboarding-automatic_mounting-preparation-title = Підготовка
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Натисніть кнопку «Повне скидання».
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Встаньте прямо, опустивши руки вздовж тіла. Обов'язково дивіться вперед.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Утримуйте позу, доки не завершиться 3-секундний таймер.
onboarding-automatic_mounting-preparation-v2-done = Схоже, ви вже нещодавно виконували повне скидання!
onboarding-automatic_mounting-preparation-example-front = Стійте прямо, ноги паралельно, руки вздовж тіла, погляд спрямований уперед.
onboarding-automatic_mounting-preparation-example-side = Збоку спина має бути рівною — не нахиляйтеся.
onboarding-automatic_mounting-preparation-example-wrong = Не розставляйте ноги та не розводьте руки.
onboarding-automatic_mounting-return-home = Готово

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Повернутися до масштабованих пропорцій
onboarding-manual_proportions-fine_tuning_button = Автоматично точно налаштувати пропорції
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Підключіть VR-шолом, щоб використовувати автоматичне точне налаштування
onboarding-manual_proportions-arms_from_controllers = Довжина рук за контролерами
onboarding-manual_proportions-arms_from_controllers-tip = Витягніть руки прямо з контролерами до завершення відліку, щоб задати довжину плеча та передпліччя.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Підключіть VR-шолом і щонайменше один відстежуваний контролер для вимірювання довжини рук.
onboarding-manual_proportions-export = Експортувати пропорції
onboarding-manual_proportions-import = Імпортувати пропорції
onboarding-manual_proportions-normal_increment = Звичайний крок
onboarding-manual_proportions-precise_increment = Точний крок
onboarding-manual_proportions-grouped_proportions = Згруповані пропорції
onboarding-manual_proportions-all_proportions = Усі пропорції
onboarding-manual_proportions-estimated_height = Оцінений зріст користувача

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Повернутися до ручних пропорцій
onboarding-automatic_proportions-title = Виміряйте своє тіло
onboarding-automatic_proportions-description = Щоб трекери працювали правильно, нам потрібно знати довжину ваших кісток. Це коротке калібрування виміряє їх за вас.
onboarding-automatic_proportions-prev_step = Попередній крок
onboarding-automatic_proportions-put_trackers_on-title = Одягніть трекери
onboarding-automatic_proportions-put_trackers_on-description = Для калібрування пропорцій ми використаємо трекери, які ви щойно призначили. Одягніть усі трекери — їхнє розташування показано на схемі праворуч.
onboarding-automatic_proportions-put_trackers_on-next = Усі трекери одягнуто
onboarding-automatic_proportions-requirements-title = Вимоги

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = У вас достатньо трекерів принаймні для відстеження стоп (зазвичай 5 трекерів).
    Трекери та шолом увімкнені й одягнуті на вас.
    Трекери та шолом підключені до сервера { -app-name } і працюють справно (без ривків, роз'єднань тощо).
    Ваш шолом передає дані про позицію на сервер { -app-name } (зазвичай це означає, що SteamVR запущено й підключено до { -app-name } через драйвер SlimeVR для SteamVR).
    Відстеження працює і точно передає ваші рухи (ви виконали повне скидання, і трекери рухаються в правильному напрямку під час ударів ногами, нахилів, сидіння тощо).
onboarding-automatic_proportions-requirements-next = Я ознайомився з вимогами
onboarding-automatic_proportions-start_recording-title = Приготуйтеся рухатися
onboarding-automatic_proportions-start_recording-description = Зараз ми запишемо кілька спеціальних поз і рухів. Підказки з'являться на наступному екрані. Будьте готові почати одразу після натискання кнопки!
onboarding-automatic_proportions-start_recording-next = Почати запис
onboarding-automatic_proportions-recording-title = ЗАПИС
onboarding-automatic_proportions-recording-description-p0 = Триває запис...
onboarding-automatic_proportions-recording-description-p1 = Повторюйте рухи, показані нижче:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Стоячи прямо, зробіть коловий рух головою.
    Нахиліться вперед і присядьте. У присяді подивіться ліворуч, а потім праворуч.
    Поверніть верхню частину тіла ліворуч (проти годинникової стрілки), а потім потягніться вниз до підлоги.
    Поверніть верхню частину тіла праворуч (за годинниковою стрілкою), а потім потягніться вниз до підлоги.
    Обертайте стегнами по колу, ніби крутите обруч.
    Якщо до кінця запису ще залишився час, повторюйте ці рухи до завершення.
onboarding-automatic_proportions-recording-processing = Обробка результату

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] залишилась { $time }  секунда
    [few] залишилось { $time } секунди
    [many] залишилось { $time } секунд
    *[other] залишилось { $time } секунд
    }
onboarding-automatic_proportions-verify_results-title = Перевірити результати
onboarding-automatic_proportions-verify_results-description = Перевірте результати нижче — чи виглядають вони правильно?
onboarding-automatic_proportions-verify_results-results = Результати запису
onboarding-automatic_proportions-verify_results-processing = Обробка результату
onboarding-automatic_proportions-verify_results-redo = Перезаписати
onboarding-automatic_proportions-verify_results-confirm = Вони правильні
onboarding-automatic_proportions-done-title = Параметри тіла виміряно та збережено.
onboarding-automatic_proportions-done-description = Калібрування пропорцій вашого тіла завершено!
onboarding-automatic_proportions-error_modal-v2 = <b>Увага:</b> Під час оцінювання пропорцій сталася помилка!
    Найімовірніше, проблема в калібруванні кріплення. Переконайтеся, що відстеження працює належним чином, перш ніж спробувати ще раз.
    Будь ласка, <docs>перегляньте документацію</docs> або приєднуйтеся до нашого <discord>Discord</discord> по допомогу ^_^
onboarding-automatic_proportions-error_modal-confirm = Зрозуміло!
onboarding-automatic_proportions-smol_warning = Указаний вами зріст { $height } менший за мінімально допустимий зріст { $minHeight }.
    <b>Будь ласка, повторіть вимірювання та переконайтеся, що вони точні.</b>
onboarding-automatic_proportions-smol_warning-cancel = Назад

## User height calibration
onboarding-user_height-title = Який у вас зріст?
onboarding-user_height-need_head_tracker = Для виконання калібрування потрібні шолом і контролери з відстеженням позиції.
onboarding-user_height-calculate = Автоматично обчислити мій зріст
onboarding-user_height-error_bounds = Уведене значення занадто велике або занадто мале
onboarding-user_height-error_format = Неправильний формат введення
onboarding-user_height-next_step = Зберегти та продовжити
onboarding-user_height-manual-proportions = Ручні пропорції
onboarding-user_height-calibration-title = Прогрес калібрування
onboarding-user_height-calibration-RECORDING_FLOOR = Покладіть один контролер на підлогу на пів секунди. Дочекайтеся сигналу, перш ніж встати.
onboarding-user_height-calibration-WAITING_FOR_RISE = Повільно встаньте, а потім подивіться прямо перед собою.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Знову встаньте прямо і дивіться вперед
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Переконайтеся, що ви тримаєте голову рівно
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Не дивіться на підлогу
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Не дивіться занадто високо
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Контролер спрямовано вгору. Покладіть його плазом на підлогу або зіпріть кінчиком об підлогу.
onboarding-user_height-calibration-RECORDING_HEIGHT = Станьте прямо й не рухайтеся одну секунду.
onboarding-user_height-calibration-DONE = Успішно!
onboarding-user_height-calibration-ERROR_TIMEOUT = Час вимірювання вичерпано. Перевірте рівень підлоги у VR і відстеження шолома та контролера, а потім спробуйте ще раз.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Визначений зріст завеликий, спробуйте ще раз.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Визначений зріст замалий. Наприкінці калібрування обов'язково стійте прямо і дивіться вперед.
onboarding-user_height-calibration-error = Помилка калібрування
onboarding-user_height-manual-tip = Під час налаштування зросту спробуйте різні пози та перевірте, як скелет відповідає вашому тілу.
onboarding-user_height-reset-warning = <b>Попередження:</b> Це скине ваші пропорції так, щоб вони розраховувалися на основі вашого зросту.
    Ви впевнені, що хочете це зробити?

## Home
home-settings = Налаштування головної сторінки
home-settings-close = Закрити
home-connection_group-wifi = Wi-Fi трекери
home-connection_group-driver = VR-пристрої
home-connection_group-vmc = VMC-трекери
home-connection_group-vrc = Трекери VRChat OSC
home-new_trackers-count =
    { $count ->
    [one] { $count } новий трекер
    [few] { $count } нові трекери
    [many] { $count } нових трекерів
    *[other] { $count } нових трекерів
    }
home-new_trackers-pill = Нових: { $count }
home-new_trackers-add = Додати
home-new_trackers-add_all = Додати всі
home-new_trackers-adding = Підключення…
home-new_trackers-ignore = Ігнорувати до перезапуску { -app-name }
home-new_trackers-official_board = Трекер SlimeVR
home-no_trackers-title = Немає підключених трекерів
home-no_trackers-description = Підключіть трекер або увімкніть наявні трекери, щоб почати
home-no_trackers-connect = Підключіть трекери
home-no_trackers-guide = Переглянути посібник із налаштування

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Телеметрія в реальному часі
tracker-connection-dongle_settings = Налаштування донгла
tracker-connection-collapse = Згорнути групу
tracker-connection-expand = Розгорнути групу

## Trackers Still On notification
trackers_still_on-modal-title = Трекери все ще увімкнені
trackers_still_on-modal-description = Один або кілька трекерів досі увімкнені.
    Ви все одно хочете вийти з { -app-name }?
trackers_still_on-modal-confirm = Вийти з { -app-name }
trackers_still_on-modal-cancel = Зачекайте...

## Firmware tool globals
firmware_tool-next_step = Наступний крок
firmware_tool-previous_step = Попередній крок
firmware_tool-ok = Усе гаразд
firmware_tool-retry = Повторити
firmware_tool-select_all = Вибрати всі трекери
firmware_tool-loading = Підключення до сервера

## Firmware tool Steps
firmware_tool = Інструмент прошивки DIY
firmware_tool-description = Дозволяє налаштувати та прошити ваші саморобні (DIY) трекери
firmware_tool-not_available = Ой, інструмент прошивки зараз недоступний. Спробуйте пізніше!
firmware_tool-not_compatible = Інструмент прошивки несумісний із цією версією сервера. Будь ласка, оновіть сервер!
firmware_tool-select_source = Виберіть прошивку для запису
firmware_tool-select_source-description = Виберіть прошивку, яку ви хочете встановити на вашу плату
firmware_tool-select_source-error = Не вдалося завантажити джерела
firmware_tool-select_source-board_type = Тип плати
firmware_tool-select_source-firmware = Джерело прошивки
firmware_tool-select_source-version = Версія прошивки
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Розробницька (Dev)
firmware_tool-select_source-latest = Остання
firmware_tool-select_source-prerelease = Попередній випуск
firmware_tool-select_source-not_selected = Джерело не вибрано
firmware_tool-select_source-no_boards = Немає доступних плат для цього джерела
firmware_tool-select_source-no_versions = Немає доступних версій для цього джерела
firmware_tool-board_defaults = Налаштуйте вашу плату
firmware_tool-board_defaults-description = Вкажіть піни або параметри відповідно до вашого обладнання
firmware_tool-board_defaults-add = Додати

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Видалити
firmware_tool-board_defaults-reset = Скинути за замовчуванням
firmware_tool-board_defaults-error-required = Обов'язкове поле
firmware_tool-board_defaults-error-format = Неправильний формат
firmware_tool-board_defaults-error-format-number = Не є числом
firmware_tool-flash_method_step = Спосіб прошивання
firmware_tool-flash_method_step-description = Виберіть спосіб прошивання, який ви хочете використати
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Використовуйте бездротове оновлення (OTA). Трекер оновить прошивку через Wi-Fi. Працює лише на вже налаштованих трекерах.
firmware_tool-flash_method_step-ota-info = Ми використовуємо ваші облікові дані Wi-Fi для прошивання трекера та перевірки, що все пройшло успішно.
    <b>Ми не зберігаємо ваші дані Wi-Fi!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Використовуйте USB-кабель для оновлення трекера.
firmware_tool-flashbtn_step = Натисніть кнопку завантаження (BOOT)
firmware_tool-flashbtn_step-description = Перш ніж перейти до наступного кроку, потрібно виконати кілька дій
firmware_tool-flashbtn_step-board_SLIMEVR = Вимкніть трекер, зніміть корпус (якщо є), підключіть USB-кабель до комп'ютера та виконайте кроки для вашої ревізії плати SlimeVR:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Увімкніть трекер, замикаючи другий від краю прямокутний контакт FLASH на верхній стороні плати з металевим екраном мікроконтролера. Світлодіод трекера має коротко блимнути.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Увімкніть трекер, замикаючи круглий контакт FLASH на верхній стороні плати з металевим екраном мікроконтролера. Світлодіод трекера має коротко блимнути.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Увімкніть трекер, утримуючи кнопку FLASH на верхній стороні плати. Світлодіод трекера має коротко блимнути.
firmware_tool-flashbtn_step-board_OTHER = Перед прошиванням, імовірно, знадобиться перевести трекер у режим завантажувача (bootloader).
    Зазвичай для цього потрібно натиснути кнопку boot на платі перед початком прошивання.
    Якщо на початку процесу виникне тайм-аут, імовірно, трекер не перебував у режимі завантажувача.
    Зверніться до інструкції з прошивання вашої плати, щоб дізнатися, як увійти в режим завантажувача.
firmware_tool-flash_method_ota-title = Прошивання через Wi-Fi
firmware_tool-flash_method_ota-devices = Виявлені OTA-пристрої:
firmware_tool-flash_method_ota-no_devices = Немає плат, які можна оновити через OTA. Переконайтеся, що ви вибрали правильний тип плати
firmware_tool-flash_method_serial-title = Прошивання через USB
firmware_tool-flash_method_serial-wifi = Облікові дані Wi-Fi:
firmware_tool-flash_method_serial-devices-label = Виявлені послідовні (Serial) пристрої:
firmware_tool-flash_method_serial-devices-placeholder = Виберіть послідовний пристрій
firmware_tool-flash_method_serial-unknown_device = { $name } (нерозпізнаний)
firmware_tool-flash_method_serial-no_devices = Не виявлено сумісних послідовних пристроїв. Переконайтеся, що трекер підключено
firmware_tool-build_step = Збирання
firmware_tool-build_step-description = Прошивка збирається, будь ласка, зачекайте
firmware_tool-flashing_step = Прошивання
firmware_tool-flashing_step-description = Ваші трекери прошиваються, дотримуйтеся інструкцій на екрані
firmware_tool-flashing_step-warning-v2 = Не відключайте і не вимикайте трекер під час завантаження, якщо цього не вимагає інструкція — це може вивести плату з ладу
firmware_tool-flashing_step-flash_more = Прошити ще трекери
firmware_tool-flashing_step-exit = Вийти

## firmware tool build status
firmware_tool-build-QUEUED = Очікування на збирання...
firmware_tool-build-CREATING_BUILD_FOLDER = Створення папки збірки
firmware_tool-build-DOWNLOADING_SOURCE = Завантаження вихідного коду
firmware_tool-build-EXTRACTING_SOURCE = Розпакування вихідного коду
firmware_tool-build-BUILDING = Збирання прошивки
firmware_tool-build-SAVING = Збереження збірки
firmware_tool-build-DONE = Збирання завершено
firmware_tool-build-ERROR = Не вдалося зібрати прошивку

## Firmware update status
firmware_update-status-DOWNLOADING = Завантаження прошивки
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Вимкніть і знову увімкніть трекер
firmware_update-status-AUTHENTICATING = Автентифікація з мікроконтролером (MCU)
firmware_update-status-UPLOADING = Завантаження прошивки на пристрій
firmware_update-status-SYNCING_WITH_MCU = Синхронізація з мікроконтролером (MCU)
firmware_update-status-REBOOTING = Застосування оновлення
firmware_update-status-PROVISIONING = Налаштування даних Wi-Fi
firmware_update-status-DONE = Оновлення завершено!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Не вдалося знайти пристрій
firmware_update-status-ERROR_TIMEOUT = Час очікування оновлення вичерпано
firmware_update-status-ERROR_DOWNLOAD_FAILED = Не вдалося завантажити прошивку
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Не вдалося пройти автентифікацію з MCU
firmware_update-status-ERROR_UPLOAD_FAILED = Не вдалося передати прошивку на пристрій
firmware_update-status-ERROR_PROVISIONING_FAILED = Не вдалося налаштувати дані Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Цей спосіб оновлення не підтримується
firmware_update-status-ERROR_UNKNOWN = Невідома помилка

## Dedicated Firmware Update Page
firmware_update-title = Оновлення прошивки
firmware_update-devices = Доступні пристрої
firmware_update-devices-description = Виберіть трекери, які ви хочете оновити до останньої версії прошивки SlimeVR.
firmware_update-no_devices = Переконайтеся, що трекери, які ви хочете оновити, УВІМКНЕНІ та підключені до Wi-Fi!
firmware_update-changelog-title = Оновлення до {$version}
firmware_update-looking_for_devices = Пошук пристроїв для оновлення...
firmware_update-retry = Повторити
firmware_update-update = Оновити вибрані трекери
firmware_update-exit = Вийти

## Tray Menu
tray_menu-show = Показати
tray_menu-hide = Сховати
tray_menu-quit = Вийти

## First exit modal
tray_or_exit_modal-title = Що має робити кнопка закриття?

# Multiline text
tray_or_exit_modal-description = Виберіть, чи потрібно завершувати роботу сервера або згортати його в системний трей при натисканні кнопки закриття.

    Ви зможете змінити це пізніше в налаштуваннях інтерфейсу!
tray_or_exit_modal-radio-exit = Вийти після закриття
tray_or_exit_modal-radio-tray = Згорнути в системний трей
tray_or_exit_modal-submit = Зберегти
tray_or_exit_modal-cancel = Скасувати

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Попередження конфігурації VRChat
vrc_config-page-desc = На цій сторінці відображається стан ваших налаштувань VRChat і параметри, несумісні з { -app-name }. Настійно рекомендуємо виправити всі зазначені тут попередження для найкращої роботи з { -app-name }.
vrc_config-page-help = Не можете знайти налаштування?
vrc_config-page-help-desc = Перегляньте нашу <a>документацію з цієї теми!</a>
vrc_config-page-big_menu = Відстеження та IK (велике меню)
vrc_config-page-big_menu-desc = Налаштування, пов'язані з IK, у великому меню налаштувань
vrc_config-page-wrist_menu = Відстеження та IK (меню на зап'ясті)
vrc_config-page-wrist_menu-desc = Налаштування, пов'язані з IK, у малому меню налаштувань (меню на зап'ясті)
vrc_config-on = Увімк.
vrc_config-off = Вимк.
vrc_config-setting_name = Назва налаштування VRChat
vrc_config-recommended_value = Рекомендоване значення
vrc_config-current_value = Поточне значення
vrc_config-mute = Приховати попередження
vrc_config-mute-btn = Приховати
vrc_config-unmute-btn = Відновити
vrc_config-legacy_mode = Використовувати застаріле розв'язання IK
vrc_config-disable_shoulder_tracking = Вимкнути відстеження плечей
vrc_config-tracker_model = Модель трекера FBT
vrc_config-avatar_measurement_type = Вимірювання аватара
vrc_config-calibration_visuals = Показувати візуалізацію калібрування
vrc_config-user_height = Реальний зріст користувача
vrc_config-spine_mode = Режим хребта FBT
vrc_config-spine_mode-UNKNOWN = Невідомий
vrc_config-spine_mode-LOCK_HIP = Фіксація таза
vrc_config-spine_mode-LOCK_HEAD = Фіксація голови
vrc_config-spine_mode-LOCK_BOTH = Фіксація обох
vrc_config-tracker_model-UNKNOWN = Невідомо
vrc_config-tracker_model-AXIS = Осі
vrc_config-tracker_model-BOX = Куб
vrc_config-tracker_model-SPHERE = Сфера
vrc_config-tracker_model-SYSTEM = Системна
vrc_config-avatar_measurement_type-UNKNOWN = Невідомо
vrc_config-avatar_measurement_type-HEIGHT = Зріст
vrc_config-avatar_measurement_type-ARM_SPAN = Розмах рук

## Error collection consent modal
error_collection_modal-title = Чи можемо ми збирати звіти про помилки?
error_collection_modal-subtitle = Надсилання звітів про помилки допомагає нам швидше знаходити та виправляти несправності.
error_collection_modal-change_later = Ви можете змінити цей параметр пізніше в розділі «Поведінка» на сторінці налаштувань.
error_collection_modal-confirm = Погоджуюся
error_collection_modal-cancel = Не хочу

## Crash screen
crash_screen-title = Щось пішло не так
crash_screen-description = Роботу інтерфейсу аварійно завершено. Перезавантаження зазвичай вирішує цю проблему. Якщо ви повідомляєте про цю помилку, вкажіть ідентифікатор помилки нижче.
crash_screen-event_id = Ідентифікатор помилки: { $id }
crash_screen-copy = Копіювати ID помилки
crash_screen-reload = Перезавантажити

## Tracking checklist section
tracking_checklist = Контрольний список відстеження
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Налаштування контрольного списку відстеження
tracking_checklist-settings-close = Закрити

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Згорнути список
tracking_checklist-expand = Розгорнути список
tracking_checklist-status-incomplete = Підготовку не завершено
tracking_checklist-status-partial =
    { $count ->
    [one] У вас { $count } попередження!
    [few] У вас { $count } попередження!
    [many] У вас { $count } попереджень!
    *[other] У вас { $count } попередження!
    }
tracking_checklist-status-complete = Ви готові до використання { -app-name }!
tracking_checklist-MOUNTING_METHOD = Виберіть спосіб калібрування кріплення
tracking_checklist-MOUNTING_METHOD-desc = Виберіть спосіб калібрування трекерів відповідно до того, як вони закріплені на вашому тілі.
tracking_checklist-MOUNTING_METHOD-settings_desc = Показується, коли ви ще не вибрали спосіб калібрування кріплення.
tracking_checklist-MOUNTING_CALIBRATION = Виконайте калібрування кріплення
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Показується, коли трекерам потрібне калібрування кріплення.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Виконайте калібрування кріплення стоп
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Показується, коли трекерам стоп потрібне калібрування кріплення.
tracking_checklist-FULL_RESET = Виконайте повне скидання
tracking_checklist-FULL_RESET-desc = Деяким трекерам потрібно виконати скидання.
tracking_checklist-FULL_RESET-settings_desc = Показується, коли деяким вашим трекерам потрібне повне скидання.
tracking_checklist-STEAMVR_DISCONNECTED = Підключіться до SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR не запущено або ви ще не підключили шолом до SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Показується, коли SteamVR не запущено або драйвер SlimeVR не завантажено.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Драйвер заблоковано SteamVR через попередній збій SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Драйвер вимкнено в налаштуваннях SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Драйвер не встановлено.
tracking_checklist-STEAMVR_DISCONNECTED-open = Запустити SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Увімкнути драйвер
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Драйвер увімкнено. Запустіть SteamVR вручну. Якщо він уже працює, перезапустіть його.
tracking_checklist-STEAMVR_HANDS_ENABLED = Трекери рук увімкнено
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Ви ввімкнули віртуальні трекери рук SteamVR. Через це натискання кнопок не працюватимуть у SteamVR та іграх.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Показується, коли дані рук передаються до SteamVR/Monado так, що замінюють введення з реальних контролерів.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Вимкнути їх
tracking_checklist-STEAMVR_OSC_TRACKERS = Перевірте виведення в SteamVR і через OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = Драйвер SteamVR підключено. Якщо ви використовуєте лише трекери SteamVR, вимкніть трекери OSC, щоб у VRChat не з’являлися дублікати.
tracking_checklist-STANDABLE_INSTALLED = Встановлено Standable
tracking_checklist-STANDABLE_INSTALLED-desc = Standable часто спричиняє проблеми з трекінгом під час використання разом із { -app-name }. Щоб уникнути збоїв, Standable слід повністю видалити в Steam.
    Перед видаленням Standable у Steam необхідно закрити SteamVR.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Показується, коли встановлено Standable, оскільки він часто спричиняє проблеми з трекінгом у { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Відкалібруйте трекери
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Ви не виконали калібрування трекерів. Покладіть трекери (підсвічені жовтим) на нерухому рівну поверхню на кілька секунд.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Показується, коли трекерам усе ще потрібно полежати на нерухомій поверхні для калібрування.
tracking_checklist-TRACKER_ERROR = Трекери з помилками
tracking_checklist-TRACKER_ERROR-desc = У деяких трекерів виникла помилка. Перезапустіть трекери, підсвічені жовтим.
tracking_checklist-TRACKER_ERROR-settings_desc = Показується, коли трекер повідомляє про помилку та потребує перезапуску.
tracking_checklist-VRCHAT_SETTINGS = Налаштуйте параметри VRChat
tracking_checklist-VRCHAT_SETTINGS-desc = У вас неправильно налаштовані параметри VRChat! Це може негативно вплинути на якість трекінгу.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Показується, коли налаштування VRChat можуть погіршити трекінг.
tracking_checklist-VRCHAT_SETTINGS-open = Перейти до попереджень VRChat
tracking_checklist-UNASSIGNED_HMD = VR-шолом не призначено для голови
tracking_checklist-UNASSIGNED_HMD-desc = VR-шолом має бути призначений як трекер голови.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Показується, коли VR-шолом не призначено на голову.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Змініть профіль мережі
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Ваш мережевий профіль наразі налаштовано як публічний ({ $adapters }).
    Це не рекомендовано для належної роботи { -app-name }.
    <PublicFixLink>Дізнайтеся, як це виправити.</PublicFixLink>
    *[other] Деякі з ваших мережевих адаптерів налаштовано як публічні:
    { $adapters }
    Це не рекомендовано для належної роботи { -app-name }.
    <PublicFixLink>Дізнайтеся, як це виправити.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Відкрити Панель керування
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Показується, коли для мережевого адаптера встановлено загальнодоступний профіль, що може перешкоджати підключенню трекерів.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Налаштуйте безперервне калібрування
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Увімкніть безперервне калібрування, щоб зменшити дрейф курсу 6-осьових IMU-трекерів
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Показується, коли безперервне калібрування не ввімкнено.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Відкрити налаштування безперервного калібрування
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Увімкніть дані трекінгу OSC у VRChat
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat підключено, але він не передає назад дані трекінгу голови та рук. Увімкніть перемикач даних трекінгу OSC у налаштуваннях VRChat. <OscTrackingLink>Дізнайтеся, як це ввімкнути.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Показується, коли VRChat підключено, але він не передає назад дані трекінгу голови та рук.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Перейти до налаштувань OSC у VRChat
tracking_checklist-ignore = Ігнорувати
preview-recenter_mocap = Відцентрувати режим захоплення руху
preview-disable_render = Вимкнути рендеринг
preview-disabled_render = Рендеринг вимкнено
preview-render_mode = Змінити режим рендерингу
preview-reset_camera = Скинути камеру
preview-tracking = Попередній перегляд відстеження у 3D
preview-camera_controls = Стрілками обертайте вигляд, а утримуючи Shift, переміщуйте його стрілками. Клавіші плюс і мінус змінюють масштаб. Натисніть Home, щоб скинути камеру.
toolbar-mounting_calibration = Калібрування положення
toolbar-mounting_calibration-pick_method = Вибрати спосіб кріплення
toolbar-mounting_calibration-default = Тіло
toolbar-mounting_calibration-feet = Ступні
toolbar-mounting_calibration-toes = Пальці ніг
toolbar-mounting_calibration-fingers = Пальці рук
toolbar-drift_reset = Скидання дрейфу
toolbar-assigned_trackers =
    { $count ->
    [one] { $count } трекер призначено
    [few] { $count } трекери призначено
    [many] { $count } трекерів призначено
    *[other] { $count } трекера призначено
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] { $count } трекер не призначено
    [few] { $count } трекери не призначено
    [many] { $count } трекерів не призначено
    *[other] { $count } трекера не призначено
    }

## Native app
titlebar-restore = Відновити вікно
navbar-checklist = Контрольний список
navbar-more = Ще
navbar-vr_mode = Режим VR
sidebar-skeleton = 3D-скелет
sidebar-skeleton-unavailable = Попередній перегляд скелета недоступний
sidebar-resize = Змінити ширину правої панелі
settings-sidebar-resize = Змінити ширину меню налаштувань
proportions-preview-resize = Змінити ширину 3D-перегляду
sidebar-hide = Сховати праву панель
sidebar-show = Показати праву панель
bvh-save_path = Шлях до файлу BVH
home-connection_group-hid = HID-трекери
home-connection_group-dongle = Донгл №{ $id }
home-no_assigned_trackers-title = Немає призначених трекерів
home-no_assigned_trackers-description = Призначте трекери, щоб вони відображалися в цьому списку.
tracker-table-column-signal = Пінг / RSSI
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Немає недавньої радіотелеметрії
tracker-continuous_calibration-locked = Безперервне калібрування: курс зафіксовано
tracking_checklist-FIRMWARE_UPDATE = Оновіть прошивку трекера

## Native settings
settings-section-select = Розділ налаштувань
settings-host-feature_unavailable = «{ $feature }» недоступно на цьому хості.
settings-host-service_unavailable = Цей хост не надає службу налаштувань.
settings-profiles-active_badge = Активний
settings-profiles-no_active = Немає активного профілю
settings-interface-behavior-start_on_boot = Запускати під час входу в систему
settings-interface-behavior-performance = Продуктивність
settings-interface-behavior-fast_mode = Швидкий режим
settings-interface-behavior-fast_mode-description = Частіше оновлювати інтерфейс у реальному часі.
settings-home-trackers = Показувати трекери
settings-home-trackers-assigned = Призначені трекери
settings-home-trackers-all = Усі трекери
settings-keybinds-delay_ms = Затримка (мілісекунди)
settings-keybinds-edit = Змінити
settings-keybinds-empty = Немає зареєстрованих дій для гарячих клавіш.
settings-keybinds-record = Записати комбінацію клавіш
settings-keybinds-unbound = Не призначено
settings-tracking-filtering-description = Баланс між зменшенням тремтіння та затримкою трекінгу.
settings-tracking-position_constraints = Положення та обмеження
settings-trackers-calibration_group = Магнітометр і калібрування
settings-trackers-calibration_mode = Режим калібрування
settings-trackers-drift_compensation = Компенсація дрейфу
settings-value-seconds = { $label } (секунди)
settings-resets-delays = Затримки скидання
settings-resets-delays-description = Час на підготовку пози перед кожним скиданням.
settings-resets-tap = Скидання постукуванням
settings-resets-tap-description = Увімкнути жести скидання на підтримуваних трекерах.
settings-routing-cell-fixed = Фіксовано
settings-routing-cell-na = Н/Д
settings-routing-output-driver_short = Драйвер
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Надсилати голову
settings-osc-vrchat-send_toes = Надсилати пальці ніг
settings-osc-vrchat-use_oscquery = Виявляти через OSCQuery
settings-osc-vmc-avatar-pick = Вибрати аватар (.vrm або .glb)…
settings-osc-vmc-avatar-clear = Очистити аватар
settings-osc-vmc-avatar-none = VRM-аватар не завантажено
vrc_config-badge-matches = Відповідає
vrc_config-badge-muted = Ігнорується
vrc_config-badge-review = Перевірити
vrc_config-empty = Немає налаштувань для перевірки.
settings-serial-auto = Авто
settings-serial-baud = { $baud } бод
settings-serial-connect_tracker = Підключіть трекер через USB та виберіть його послідовний порт.
settings-serial-connection_failed = Помилка послідовного підключення
settings-serial-device_disconnected = Вибраний трекер відключився.
settings-serial-device_info = Інформація про пристрій
settings-serial-factory_reset-confirm = Скинути «{ $tracker }» до заводських налаштувань?
settings-serial-factory_reset-loss = Облікові дані Wi-Fi та калібрування трекера буде стерто.
settings-serial-unavailable = Цей хост не надає послідовну консоль.
settings-serial-waiting_output = Очікування виводу послідовного порту.
settings-logs-level-all = Усі рівні
settings-logs-level-trace = Трасування
settings-logs-matches_empty = Немає записів журналу, що відповідають вибраному рівню.
settings-logs-unavailable = Потокова передача журналу недоступна на цьому хості.
settings-config-title = Конфігурація
settings-config-description = Перегляньте поточну конфігурацію або відкрийте папку з її файлами.
settings-config-inspect = Переглянути JSON
settings-config-refresh = Оновити JSON
settings-config-hide = Сховати JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Показати { -app-name }
tray-quit = Вийти з { -app-name }
tray-tooltip = Сервер { -app-name }
exit_warning-title = Трекери все ще підключені
exit_warning-description =
    { $count ->
    [one] Зараз підключено { $count } трекер. Закриття { -app-name } зупинить трекінг.
    [few] Зараз підключено { $count } трекери. Закриття { -app-name } зупинить трекінг.
    [many] Зараз підключено { $count } трекерів. Закриття { -app-name } зупинить трекінг.
    *[other] Зараз підключено { $count } трекера. Закриття { -app-name } зупинить трекінг.
    }
exit_warning-confirm = Усе одно вийти
exit_warning-minimize = Згорнути в трей
exit_warning-cancel = Скасувати
exit_warning-disable = Більше не попереджати, коли підключені трекери
settings-continuous_calibration-unavailable = Недоступно
settings-continuous_calibration-use_pose = Використовувати позу
settings-continuous_calibration-reset_pose = Скинути позу
settings-continuous_calibration-hide_poses = Сховати параметри поз спокою
settings-continuous_calibration-loading = Завантаження налаштувань безперервного калібрування…
settings-continuous_calibration-settings_unavailable = Налаштування безперервного калібрування недоступні.
settings-continuous_calibration-save_error = Не вдалося зберегти налаштування безперервного калібрування.
settings-continuous_calibration-debug-report = Діагностичний звіт
settings-continuous_calibration-debug-copied = Скопійовано
settings-continuous_calibration-debug-copy_requested = Запитано копіювання
settings-continuous_calibration-debug-copy_failed = Не вдалося скопіювати. Виділіть звіт, щоб скопіювати його вручну.
settings-continuous_calibration-debug-no_corrections = Корекції трекерів не зафіксовані.
settings-continuous_calibration-recorder-get_into_position = Займіть позу
settings-continuous_calibration-recorder-cancelled = Запис пози скасовано.
settings-continuous_calibration-recorder-unavailable = Запис пози недоступний.
settings-continuous_calibration-recorder-already_running = Запис пози вже триває.
settings-continuous_calibration-recorder-start_error = Не вдалося розпочати запис пози.
settings-continuous_calibration-recorder-cancel_error = Не вдалося скасувати запис пози.
tracking_checklist-checking = Перевірка налаштувань трекінгу…
tracking_checklist-status-checking = Перевірка
tracking_checklist-status-clear = Дії не потрібні
tracking_checklist-status-required = Обов'язково
tracking_checklist-status-blocked = Заблоковано попереднім кроком
tracking_checklist-status-warning = Рекомендовано
tracking_checklist-muted_session = Ігнорується в цій сесії
tracking_checklist-muted_permanent = Ігнорується постійно
tracking_checklist-mute_session = Ігнорувати в цій сесії
tracking_checklist-mute_permanent = Ігнорувати постійно
tracking_checklist-muted_steps = Проігноровані кроки ({ $count })
tracking_checklist-muted_empty = Немає ігнорованих кроків.
tracking_checklist-permanent_unavailable = Постійне ігнорування недоступне. Ігнорування на сеанс діє до його завершення.
tracking_checklist-error-open_network = Не вдалося відкрити налаштування мережі.
tracking_checklist-error-run_action = Не вдалося виконати цю дію.
tracking_checklist-error-save_mute = Не вдалося зберегти ігнорування для цього пункту списку.
vr_mode-unavailable_count = Недоступно: { $count }
vr_mode-status_summary = Зведення стану трекерів
onboarding-assign_trackers-update_error = Не вдалося оновити призначення трекерів.
onboarding-assign_trackers-stale = Трекер або активний профіль змінився. Виберіть трекер ще раз.
onboarding-assign_trackers-replace_title = Замінити трекер, призначений для «{ $part }»?
onboarding-assign_trackers-replace_desc = Призначення { $tracker } буде скасовано.
onboarding-assign_trackers-replace_confirm = Замінити трекер
onboarding-assign_trackers-changed = Призначений трекер змінився. Виберіть частину тіла ще раз.
onboarding-assign_trackers-reset_desc = Призначення всіх трекерів буде скасовано.
onboarding-save_error = Не вдалося зберегти налаштування. Спробуйте ще раз.
onboarding-confirm_error = Не вдалося відкрити підтвердження налаштувань.
onboarding-wifi-unavailable = Налаштування Wi-Fi через USB недоступне в цьому сеансі.
onboarding-wifi-generic_error = Не вдалося налаштувати трекер через USB.
onboarding-wifi-password_min = Введіть щонайменше 8 байтів або залиште пароль порожнім для відкритої мережі.
calibration-unit-metric = Метрична (см)
calibration-unit-imperial = Імперська (фути, дюйми)
calibration-height-measure_vr = Виміряти у VR
calibration-height-measured = Зріст виміряно та застосовано.
calibration-height-no_progress = Запитано калібрування зросту. Дані про поточний прогрес ще не надійшли.
calibration-height-manual = Ввести зріст вручну
calibration-height-feet = Фути
calibration-height-inches = Дюйми
calibration-height-cm = Сантиметри
calibration-height-apply = Застосувати зріст
calibration-height-unavailable = Застосування введеного зросту недоступне в цьому сеансі.
calibration-height-devices_required = Щоб виміряти зріст у VR, під’єднайте гарнітуру й хоча б один контролер із відстеженням положення.
calibration-height-replace_title = Замінити власні пропорції тіла?
calibration-height-replace_desc = Масштабування за зростом замінить ваші власні довжини кісток пропорціями на основі зросту.
calibration-height-replace_confirm = Замінити пропорції
calibration-height-apply_error = Не вдалося застосувати ваш зріст.
calibration-height-start_error = Не вдалося розпочати калібрування зросту.
calibration-height-cancel_error = Не вдалося скасувати калібрування зросту.
calibration-height-standing = Зріст у положенні стоячи
calibration-height-eye = Висота очей у положенні стоячи
calibration-height-estimated = Розрахункове значення
calibration-height-manual_source = Введено вручну
calibration-height-measured_source = Виміряно у VR
calibration-height-unknown = Джерело невідоме
calibration-height-from_skeleton = За скелетом
calibration-height-tip = Зміни зберігаються автоматично. Довжини кісток не зміняться, доки ви не перерахуєте масштаб.
calibration-height-clear = Очистити значення зросту стоячи
calibration-height-save = Зберегти показане значення
calibration-height-scale_standing = Масштабувати за зростом стоячи
calibration-height-scale_eye = Масштабувати за висотою очей
calibration-height-scale_warning = Довжини кісток буде заново розраховано за вашим зростом у положенні стоячи. Виміряні та введені вручну значення висоти очей не зміняться.
calibration-height-reset_title = Скинути довжини кісток?
calibration-height-eye_saved = Висоту очей виміряно. Довжини кісток не змінилися.
calibration-height-skeleton = Висота скелета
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
calibration-height-adopt_skeleton_eye = Використати висоту очей скелета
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
calibration-autobone-keep_skeleton = Зберегти висоту скелета
calibration-autobone-keep_desc = Вимкніть цей параметр, щоб оцінити висоту очей за рухами. Ваш зріст у положенні стоячи не зміниться.
calibration-autobone-eye_updated = Натисніть «Застосувати», щоб зберегти розрахункову висоту очей: { $heightCm } см.
calibration-autobone-eye_fallback = Рухів було недостатньо для оцінки висоти очей. Значення не змінилося.
calibration-proportions-grouped = Групи / співвідношення
calibration-proportions-precise = Точні довжини
calibration-proportions-adjust_ratios = Налаштувати співвідношення: { $group }
calibration-proportions-ratios_desc = Зміна співвідношення перерозподіляє інші довжини в цій групі без зміни її загальної довжини.
calibration-proportions-reset_title = Скинути пропорції тіла?
calibration-proportions-reset_desc = Ваші власні довжини кісток будуть замінені типовими значеннями для заданого зросту.
calibration-proportions-reset_button = Скинути до типових…
calibration-proportions-import = Імпортувати JSON…
calibration-proportions-export = Експортувати JSON…
calibration-proportions-empty = Для активного профілю не передано жодних вимірів тіла.
calibration-proportions-grouped_hint = Налаштуйте загальну довжину групи або пропорції розподілу її окремих частин.
calibration-proportions-precise_hint = Введіть окремі виміри в сантиметрах.
calibration-proportions-editing_unavailable = Редагування вимірів недоступне в цьому сеансі.
calibration-proportions-save_error = Не вдалося зберегти цей вимір.
calibration-proportions-reset_error = Не вдалося скинути пропорції тіла.
calibration-proportions-import_error = Не вдалося імпортувати body-proportions.json.
calibration-proportions-export_error = Не вдалося експортувати body-proportions.json.
calibration-proportions-export_title = Експорт пропорцій тіла
calibration-proportions-export_format = Формат експорту
calibration-proportions-export_format_current = Поточний скелет
calibration-proportions-export_format_v21 = v21 (старий)
calibration-proportions-export_saved = Збережено в { $path }.
calibration-proportions-import_applied = Пропорції тіла застосовано.
calibration-proportions-import_converted = Пропорції тіла перетворено та застосовано. Старі зміщення голови, контролерів і трекерів не мають відповідників; замість них використовується геометрія поточного скелета.
calibration-proportions-export_v21_note = v21 об'єднує сегменти талії та висоту щиколотки у старі довжини. Окремі пропорції талії й точки обертання щиколоток не зберігаються.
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
calibration-autobone-unavailable_desc = Шар сумісності першої фази переписування сервера може повідомляти про доступність AutoBone, але не запускає AutoBone. Запис поз і повну багатоепохову оптимізацію заплановано на другу фазу.
calibration-autobone-alternative = Масштабуйте скелет за зростом або налаштуйте окремі виміри вручну.
calibration-autobone-scaled = Масштабовані пропорції
calibration-autobone-readiness-title = Готовність трекерів
calibration-autobone-intro = Якщо коліна спрямовані не туди, спершу відкалібруйте кріплення. Неправильно вказаний зріст спотворює оцінки.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Усі необхідні трекери передають дані та готові до запису.
calibration-autobone-readiness-not_ready = Для AutoBone потрібна активна VR-гарнітура або трекер голови (Драйвер / OSC), трекер тулуба, а також трекери обох стегон і гомілок. Скелети VMC не підтримуються.
calibration-autobone-readiness-head_pos = Позиція голови
calibration-autobone-readiness-head_rot = Обертання голови
calibration-autobone-readiness-torso = Трекер тулуба
calibration-autobone-readiness-legs = Стегна та гомілки
calibration-autobone-readiness-paused = Відновіть відстеження перед запуском AutoBone.
calibration-autobone-readiness-busy = Спочатку дочекайтеся завершення калібрування зросту або кріплення.
calibration-autobone-preserve_height-label = Зберігати поточний зріст стоячи
calibration-autobone-preserve_height-desc = Типово фіксує вказаний вами зріст. Вимкніть, щоб AutoBone також оцінював зріст, якщо записаний рух достатньо точно його обмежує.
calibration-autobone-guide-title = Етапи запису (40 секунд)
calibration-autobone-guide-step_1 = 1. Стійте рівно й дивіться прямо перед собою 4 секунди.
calibration-autobone-guide-step_2 = 2. Не відривайте стоп від підлоги. Злегка присядьте, потягніться по черзі до кожного коліна й знову присядьте.
calibration-autobone-guide-step_3 = 3. Поверніться у вихідну позу й не рухайтеся до кінця відліку.
calibration-autobone-start = Почати запис
calibration-autobone-recording-title = Запис руху
calibration-autobone-cue-timer = Залишилося { $seconds } с
calibration-autobone-recording-knees = Двічі присядьте на зручну глибину. Щоразу випростуйтеся.
calibration-autobone-recording-left = Трохи поверніться ліворуч і потягніться до лівого коліна. Випростайтеся.
calibration-autobone-recording-right = Трохи поверніться праворуч і потягніться до правого коліна. Випростайтеся.
calibration-autobone-recording-lower = Якщо вам зручно, опустіть таз трохи нижче й випростайтеся.
calibration-autobone-recording-repeat = Ще двічі злегка присядьте. Не відривайте п’ят від підлоги.
calibration-autobone-recording-return = Зараз поверніться у вихідну позу. Не рухайтеся, навіть якщо завершуєте запис раніше.
calibration-autobone-recording-phase-startNeutral = Станьте рівно й дивіться прямо перед собою.
calibration-autobone-recording-phase-endNeutral = Поверніться у нейтральну стійку та не рухайтесь…
calibration-autobone-recording-timer = { $elapsed } / { $total } с
calibration-autobone-recording-frames = { $frames -> [one] { $frames } синхронізований кадр [few] { $frames } синхронізовані кадри [many] { $frames } синхронізованих кадрів *[other] { $frames } синхронізованих кадрів }
calibration-autobone-recording-coverage = Голова ΔY { $hmdCm } см · Згин колін { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Завершити достроково
calibration-autobone-processing-title = Оптимізація пропорцій тіла
calibration-autobone-processing-step = Ітерація { $step } / { $total } · RMS щиколотки { $rmsCm } см
calibration-autobone-review-title = Перегляд результатів AutoBone
calibration-autobone-review-weak = Деякі довжини обчислено за типовими пропорціями або вони досягли межі. Якщо вони неправильні, перевірте зріст і кріплення та повторіть запис.
calibration-autobone-review-subtitle = Що менше ковзають стопи, то краще пропорції підходять для цього запису. Перевірте довжини перед застосуванням. Профіль ще не змінено.
calibration-autobone-review-contact = Розраховане положення щиколоток змінювалося. Якщо стопи залишалися на місці, перевірте й застосуйте нові довжини. Якщо ви зробили крок, повторіть запис.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Ковзання стоп за чистим FK (цей запис)
calibration-autobone-metric-fk_slide-value = { $beforeCm } см → { $afterCm } см
calibration-autobone-metric-ankle_shift-label = Оцінений зсув щиколотки (модель із фіксованою висотою щиколотки)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } см → { $afterCm } см (p90 { $p90Cm } см)
calibration-autobone-metric-samples-label = Охоплення запису
calibration-autobone-metric-samples-value = { $usable } / { $total } кадрів · { $bands -> [one] { $bands } сегмент хребта [few] { $bands } сегменти хребта [many] { $bands } сегментів хребта *[other] { $bands } сегментів хребта }
calibration-autobone-height-updated = Оцінений зріст стоячи: { $heightCm } см (буде збережено після натискання «Застосувати пропорції»).
calibration-autobone-height-fallback = Зріст стоячи залишено без змін, оскільки цей запис недостатньо точно обмежує висоту очей.
calibration-autobone-support-dataDriven = На основі даних
calibration-autobone-support-bandCoupled = Зв’язано в сегменті
calibration-autobone-support-priorGuided = За апріорними даними
calibration-autobone-support-clamped = Обмежено межами
calibration-autobone-estimate-delta = { $prevCm } см → { $nextCm } см ({ $deltaCm } см)
calibration-autobone-apply = Застосувати пропорції
calibration-autobone-redo = Записати знову
calibration-autobone-discard = Відхилити
calibration-autobone-applied = Пропорції AutoBone застосовано до вашого профілю.
calibration-autobone-retry = Спробувати знову
calibration-autobone-dismiss = Закрити
calibration-autobone-action_error = Не вдалося виконати цю дію AutoBone.
calibration-autobone-failure-title = Не вдалося завершити AutoBone
calibration-autobone-failure-WorkerUnavailable = Фоновий обробник AutoBone недоступний.
calibration-autobone-failure-MissingTrackers = Під час запису необхідні трекери голови, тулуба або ніг припинили передачу даних.
calibration-autobone-failure-InterruptedByReset = Запис було перервано скиданням скелета.
calibration-autobone-failure-InterruptedByPause = Запис було перервано, оскільки відстеження призупинено.
calibration-autobone-failure-InterruptedByConfigChange = Роботу AutoBone перервано через зміну параметрів профілю або призначень трекерів.
calibration-autobone-failure-SourceChanged = Під час запису одне або кілька джерел трекерів змінилися чи перепідключилися.
calibration-autobone-failure-HmdTrackingUnstable = Виявлено різкий стрибок відстеження гарнітури; перевірте стабільність відстеження та спробуйте ще раз.
calibration-autobone-failure-InsufficientData = Зібрано недостатньо синхронізованих кадрів.
calibration-autobone-failure-InsufficientMovement = Виявлено недостатньо присідань, згинань колін або рухів тулуба.
calibration-autobone-failure-HighResidual = Не вдалося достатньо точно підібрати пропорції для записаних рухів. Перевірте вказаний зріст і кріплення ремінців.
calibration-autobone-failure-FkRegression = За розрахунками, з новими довжинами стопи ковзатимуть більше. Перевірте вказаний зріст і кріплення ремінців.
calibration-autobone-failure-InfeasibleBounds = Записана геометрія суперечить фізичним обмеженням довжини кісток.
calibration-autobone-failure-NumericalFailure = Під час оптимізації виникли нестабільні числові значення.
calibration-autobone-failure-Cancelled = Калібрування AutoBone скасовано.
calibration-autobone-failure-WorkerFailed = У фоновому обробнику AutoBone сталася неочікувана помилка.
calibration-mounting-blocker-full_reset = Станьте рівно, дивіться прямо перед собою та виконайте повне скидання перед початком калібрування кріплення.
calibration-mounting-blocker-no_trackers = Підключіть і призначте принаймні один активний трекер перед калібруванням кріплення.
calibration-mounting-blocker-positional_head = Калібрування кріплення кроком потребує шолома або трекера голови з відстеженням позиції.
calibration-mounting-auto_hint = Запустіть зворотний відлік і утримуйте позу до його завершення.
calibration-mounting-fingers = Тримайте зап’ястки прямо й витягніть пальці в одну лінію з передпліччями.
calibration-mounting-toes = Випряміть пальці ніг і притисніть їх до підлоги. Не підгинайте їх.
glove_calibration-title = Калібрування рукавичок
glove_calibration-prepare = Спочатку виконайте повне скидання й відкалібруйте кріплення трекерів на пальцях. Обидва наступні кроки охоплюють усі кисті, що відстежуються.
glove_calibration-trackers = Підключіть трекер зап’ястка й принаймні один трекер пальця на тій самій руці. Перевірте їхнє призначення та стан відстеження.
glove_calibration-open-hint = 1 із 2. Розкрийте долоні й випряміть пальці. Не рухайтеся до кінця зворотного відліку.
glove_calibration-open = Записати розкриті долоні
glove_calibration-fist-hint = 2 із 2. Стисніть кулаки й не розтискайте їх до кінця зворотного відліку. Після цього калібрування збережеться.
glove_calibration-fist = Записати стиснуті кулаки й зберегти
glove_calibration-clear-hint = Видалити з цього профілю збережене калібрування рукавичок для обох рук? Обидві пози доведеться записати заново.
glove_calibration-clear = Видалити калібрування
glove_calibration-cleared = Калібрування рукавичок видалено.
glove_calibration-saved = Калібрування рукавичок застосовано. Для тимчасових трекерів воно діє лише до кінця поточного сеансу.
glove_calibration-recapture = Знову запишіть розкриті долоні. Для обох поз використовуйте ті самі трекери.
glove_calibration-bend = Пальці зігнуті недостатньо. Стисніть кулаки міцніше й спробуйте ще раз.
calibration-mounting-front = Спереду
calibration-mounting-side = Збоку
calibration-mounting-feet_detail = Стопи зблизька
calibration-mounting-alignment = Дивіться прямо перед собою. Поставте стопи на ширині стегон. Тримайте коліна на такій самій відстані одне від одного й спрямуйте їх у той самий бік, що й носки.
calibration-mounting-live = Ваша поза
calibration-mounting-step_hint = Перед початком стійте нерухомо та дивіться вперед. Зробіть один крок прямо вперед, зупиніться й не рухайтеся, доки обчислюється орієнтація ваших трекерів.
calibration-mounting-step_start = Почати калібрування кроком
calibration-mounting-step_canceled = Калібрування кроком скасовано.
calibration-mounting-step_no_progress = Запитано калібрування кроком. Дані про поточний прогрес ще не надійшли.
calibration-mounting-manual-no_orientation = Орієнтацію не передано
calibration-mounting-manual-hint = Використовуйте клавіші зі стрілками, коли фокус на напрямку, або введіть власний кут.
calibration-mounting-manual-gamepad_hint = Використовуйте клавіші зі стрілками або хрестовину (D-pad), щоб вибрати напрямок. Підтвердьте для застосування.
calibration-mounting-manual-custom_yaw = Власний кут yaw (градуси)
calibration-mounting-manual-apply = Застосувати орієнтацію
calibration-mounting-manual-keep = Зберігати цю орієнтацію під час калібрування позою або кроком
calibration-mounting-manual-fixed = Орієнтацію зафіксовано
calibration-mounting-manual-unfixed = Не зафіксовано
calibration-mounting-manual-fixed_hint = Калібрування позою та кроком пропустить цей трекер.
calibration-mounting-manual-unfixed_hint = Калібрування позою або кроком може оновити цю орієнтацію.
calibration-mounting-manual-assign_first = Призначте трекер на частину тіла, щоб змінити його кріплення.
calibration-mounting-manual-lock_current = Зафіксувати поточну орієнтацію
calibration-mounting-manual-unlock = Зняти фіксацію
calibration-mounting-manual-unavailable = Зміна орієнтації кріплення недоступна в цьому сеансі.
calibration-mounting-manual-save_error = Не вдалося зберегти орієнтацію кріплення.
calibration-mounting-select_error = Не вдалося вибрати спосіб калібрування кріплення.
tracker-detail-unavailable = Трекер більше недоступний
tracker-detail-hardware_radio = Апаратне забезпечення та радіо
tracker-detail-voltage = Напруга батареї
tracker-detail-charging = Заряджається
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Спочатку ввімкніть використання магнітометра в налаштуваннях трекера.
tracker-detail-save_offset = Зберегти зсув
tracker-detail-forget_unavailable = Забування Wi-Fi-пристроїв недоступне.
tracker-detail-extra_unavailable = Додаткові елементи керування трекером недоступні.
tracker-detail-info_error = Не вдалося завантажити інформацію про трекер.
tracker-detail-telemetry_error = Не вдалося завантажити телеметрію трекера.
dongle-detail-unavailable = Донгл більше недоступний
dongle-detail-save_name = Зберегти назву
dongle-detail-rename_unavailable = Перейменування цього донгла недоступне.
dongle-detail-info_error = Не вдалося завантажити інформацію про донгл.
dongle-detail-paired_unavailable = Деталі сполучених трекерів недоступні.
dongle-detail-telemetry_error = Не вдалося завантажити телеметрію приймача.
dongle-detail-tracker_details = Деталі трекера
firmware-update-title = Оновлення прошивки
firmware-update-description = Оновлюйте сумісні трекери через Wi-Fi або USB. Тримайте їх увімкненими та підключеними до завершення оновлення.
firmware-update-unavailable = Оновлення прошивки недоступне на цьому хості.
firmware-update-available = Доступні оновлення
firmware-update-checking = Перевірка підключених трекерів на наявність сумісних випусків…
firmware-update-none = Немає сумісних оновлень для підключених трекерів.
firmware-update-local_file = Вибрати локальну прошивку (.bin)…
firmware-update-local_selected = Вибраний образ: { $name }
firmware-update-unknown_version = Невідома версія
firmware-update-version_change = { $current } → { $available }
firmware-update-queue_selected = Додати вибрані в чергу
firmware-update-queue_title = Черга оновлень
firmware-update-retry = Повторити
firmware-transport-ota = ESP OTA (TCP-порт { $port })
firmware-transport-serial = Послідовний порт ({ $port })
firmware-stage-queued = У черзі
firmware-stage-downloading = Завантаження прошивки
firmware-stage-connecting = Підключення
firmware-stage-authenticating = Автентифікація
firmware-stage-waiting-for-bootloader = Очікування завантажувача
firmware-stage-uploading = Передавання
firmware-stage-verifying = Перевірка прошивки
firmware-stage-rebooting = Перезавантаження трекера
firmware-stage-provisioning = Налаштування Wi-Fi
firmware-stage-complete = Завершено
firmware-stage-failed = Помилка
firmware-tool-intro = Зберіть або виберіть прошивку для плати та IMU вашого трекера, а потім прошийте її через підтримуване з’єднання.
firmware-tool-unavailable = Збирання та прошивання недоступні на цьому хості.
firmware-tool-step-configure = Налаштування
firmware-tool-step-build = Збирання
firmware-tool-step-target = Вибір пристрою
firmware-tool-step-flash = Прошивання
firmware-tool-current = (поточний)
firmware-tool-board_imu = Плата та IMU
firmware-tool-loading_sources = Завантаження джерел прошивки…
firmware-tool-reload_sources = Перезавантажити джерела прошивки
firmware-tool-no_sources = Немає доступних джерел прошивки.
firmware-tool-choose_source = Виберіть джерело прошивки
firmware-tool-choose_board = Виберіть плату
firmware-tool-choose_imu = Виберіть IMU
firmware-tool-build_button = Зібрати прошивку
firmware-tool-select_local_bin = Вибрати локальний .bin-образ…
firmware-tool-back_configure = Назад до налаштувань
firmware-tool-retry_build = Повторити збирання
firmware-tool-choose_device = Виберіть пристрій
firmware-tool-built_image = Зібраний образ: { $label }
firmware-tool-no_targets = Сумісну ціль не знайдено. Підключіть плату через USB або ввімкніть сумісний трекер з підтримкою OTA.
firmware-tool-boot_button_hint = Перед прошиванням переведіть плату в режим завантажувача за допомогою кнопки Boot.
firmware-tool-unknown_board_hint = Неможливо визначити тип плати через цей порт. Переконайтеся, що підключена плата відповідає вибраному образу.
firmware-tool-wifi_after_flash = Налаштувати Wi-Fi після прошивання
firmware-tool-wifi_usb_hint = Облікові дані надсилаються до трекера через USB, а не до сервісу збирання.
firmware-tool-keep_powered = Тримайте пристрій увімкненим і підключеним під час прошивання.
firmware-tool-change_config = Змінити налаштування
firmware-tool-flash_wifi = Прошити через Wi-Fi
firmware-tool-flash_usb = Прошити через USB
firmware-tool-retry_flash = Повторити прошивання
firmware-tool-build_another = Зібрати інший образ

# Diagnostic charts

charts-history_window = Вікно історії
charts-now = Зараз
charts-no_samples = У цьому вікні немає вибірок
charts-latest_samples = Останні вибірки
charts-seconds_ago = { $seconds } с тому
charts-telemetry_unavailable = Телеметрія в реальному часі недоступна
charts-telemetry_waiting = Очікування телеметрії трекера
charts-receiver_unavailable = Телеметрія приймача недоступна
charts-receiver_waiting = Очікування телеметрії приймача
charts-rotation_euler = { $label } (кути Ейлера)
charts-gyro_mag = Гіроскоп / магнітометр
charts-radio_rssi_loss = Радіо RSSI / втрати
charts-min_max = Мін/Макс
charts-series_loss = Втрати
charts-column_gap = Розрив
charts-packet_gaps = Розриви та втрати пакетів
charts-no_receiver_history = Немає історії приймача
charts-no_gaps = У цьому вікні не виявлено розривів
charts-gaps_summary =
    { $count ->
    [one] { $count } розрив у цьому вікні · Короткі стовпчики: затримка · Високі стовпчики: втрата
    [few] { $count } розриви у цьому вікні · Короткі стовпчики: затримка · Високі стовпчики: втрата
    [many] { $count } розривів у цьому вікні · Короткі стовпчики: затримка · Високі стовпчики: втрата
    *[other] { $count } розриву у цьому вікні · Короткі стовпчики: затримка · Високі стовпчики: втрата
    }
charts-packets_dropped = { $count } втрачено
charts-no_confirmed_loss = без підтверджених втрат пакетів
charts-gap_timeline_label = Шкала розривів пакетів. Використовуйте клавіші зі стрілками для перегляду подій.
charts-observed_outage = зафіксоване переривання
tracker-detail-assign_error = Не вдалося змінити призначення трекера.
tracker-detail-mag_error = Не вдалося змінити використання магнітометра.
tracker-detail-offset_error = Не вдалося зберегти зсув кістки.
tracker-detail-forget_error = Не вдалося забути Wi-Fi-трекер.
tracker-detail-mag_unsupported = Цей трекер не має магнітометра.
dongle-detail-rename_error = Не вдалося перейменувати донгл.
calibration-mounting-calibrate_error = Не вдалося відкалібрувати кріплення.
calibration-mounting-full_reset_error = Не вдалося виконати повне скидання.
calibration-mounting-countdown = Зворотний відлік кріплення
calibration-mounting-stand_upright_hint = Станьте рівно та дивіться прямо вперед перед натисканням.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Скинути до стандартних
preview-enable_render = Увімкнути рендеринг
preview-hidden_click_to_enable = Натисніть, щоб знову ввімкнути 3D-перегляд
tracker-rotation-raw = Необроблене обертання
tracker-rotation-output = Вихідне обертання
tracker-settings-model_preview-hide = Приховати
tracker-settings-model_preview-show = Показати 3D-перегляд
widget-skeleton_visualizer-pause = Пауза
widget-skeleton_visualizer-resume = Продовжити
onboarding-assign_trackers-undo = Скасувати
onboarding-assign_trackers-reset_confirm_count =
    { $count ->
    [one] Призначення { $count } трекера буде знято.
    [few] Призначення всіх { $count } трекерів буде знято.
    [many] Призначення всіх { $count } трекерів буде знято.
    *[other] Призначення всіх { $count } трекерів буде знято.
    } Ви зможете одразу скасувати цю дію.
onboarding-assign_trackers-reset_undone = Попередні призначення відновлено.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Імпорт зі SlimeVR
official-import-description = Імпортуйте пропорції тіла, призначення й орієнтацію трекерів, налаштування безперервного калібрування та виходи OSC/VMC. Для SlimeVR v21 (окрема версія або Steam) виберіть vrconfig.yml, а для окремої версії v22 — папку налаштувань із файлом global.json.
official-import-rescan = Пересканувати
official-import-choose_file = Вибрати файл…
official-import-file_too_large = Вибраний файл налаштувань завеликий для читання.…
official-import-mode-new_profile = Імпортувати в новий профіль
official-import-mode-new_profile_desc = Створити окремий імпортований профіль і переключитися на нього, не перезаписуючи активний профіль.
official-import-profile_name = Назва нового профілю
official-import-profile_name_placeholder = імпортований
official-import-detected_heading = Виявлені інсталяції SlimeVR
official-import-detected_scanning = Сканування стандартних тек конфігурації SlimeVR…
official-import-detected_empty = У стандартних розташуваннях не виявлено тек конфігурації SlimeVR. Виберіть файл vrconfig.yml або JSON від v22 чи введіть шлях до теки нижче.
official-import-badge-classic = vrconfig.yml (формат { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Імпортувати
official-import-path_placeholder = Шлях до vrconfig.yml або теки конфігурації SlimeVR v22…
official-import-import_path = Шлях імпорту
official-import-summary-height = Зріст { $heightCm } см ({ $bones ->
    [one] { $bones } налаштована кістка
    [few] { $bones } налаштовані кістки
    [many] { $bones } налаштованих кісток
    *[other] { $bones } налаштованих кісток
    })
official-import-summary-bones_only =
    { $bones ->
    [one] { $bones } налаштована кістка
    [few] { $bones } налаштовані кістки
    [many] { $bones } налаштованих кісток
    *[other] { $bones } налаштованих кісток
    }
official-import-summary-trackers = Призначено трекерів: { $assigned }/{ $total }
official-import-result-title = Імпортовано до профілю налаштувань «{ $settingsProfile }» і профілю користувача «{ $userProfile }»
official-import-serial-autoscroll = Автопрокрутка
official-import-serial-copy = Копіювати
official-import-serial-copied = Скопійовано
official-import-serial-set_wifi = Налаштувати Wi-Fi…
official-import-serial-wifi_title = Налаштування Wi-Fi трекера
official-import-serial-wifi_desc = Надіслати облікові дані мережі Wi-Fi через послідовний порт USB на під’єднаний трекер ESP.
official-import-serial-wifi_ssid = Назва мережі (SSID)
official-import-serial-wifi_password = Пароль

# First-close tray choice & desktop preferences
tray_first_close-title = Закрити { -app-name }?
tray_first_close-description = Виберіть, що має відбуватися при закритті вікна { -app-name }. Пізніше це можна змінити в розділі Налаштування → Поведінка → Поведінка при закритті.
tray_first_close-minimize = Згорнути в трей
tray_first_close-quit = Вийти з { -app-name }
tray_first_close-remember = Запам'ятати мій вибір
settings-interface-behavior-close_behavior = Поведінка при закритті
settings-interface-behavior-close_behavior-description = Виберіть дію при натисканні кнопки закриття головного вікна.
settings-interface-behavior-close_behavior-ask = Питати щоразу
settings-interface-behavior-close_behavior-minimize = Згорнути в трей
settings-interface-behavior-close_behavior-quit = Вийти одразу
settings-sidebar-about = Про програму
settings-sidebar-about_updates = Про програму та оновлення
settings-about-description = Відомості про проєкт, оновлення програми, дані про збірку, відмова від відповідальності та ліцензії.
settings-about-project = Проєкт
settings-about-build_time = Час збірки
settings-about-git_sha = Коміт збірки (SHA)
settings-about-disclaimer-title = Відмова від відповідальності
settings-about-disclaimer-body = { -app-name } є зміненою версією SlimeVR Server, переписаною заново та випущеною під іншою назвою. Це стороння версія, яка не пов’язана зі SlimeVR, не схвалена й не підтримується ним. SlimeVR не несе відповідальності за проблеми з цією версією; повідомляйте про них розробникам цього проєкту. Усі пов’язані назви та торговельні марки належать їхнім власникам.
settings-interface-behavior-gamepad_navigation = Навігація геймпадом
settings-interface-behavior-gamepad_navigation-description = Дозволити під’єднаним геймпадам керувати навігацією в інтерфейсі { -app-name }.
settings-sidebar-maintenance = Обслуговування доповнень
settings-maintenance-description = Керуйте драйверами SteamVR, швидкими командами контролерів та інструментами обслуговування.
settings-maintenance-driver-title = Драйвер SteamVR OpenVR
settings-maintenance-driver-update_failed_title = Не вдалося зареєструвати драйвер SteamVR OpenVR
settings-maintenance-driver-update_running = Закрийте SteamVR і виберіть «{ firmware_tool-retry }», щоб установити відповідну версію драйвера { -app-name }.
settings-maintenance-driver-update_missing = Конфігурацію SteamVR не знайдено. Запустіть SteamVR один раз, потім закрийте його й виберіть «{ firmware_tool-retry }», щоб застосунок { -app-name } міг зареєструвати драйвер.
settings-maintenance-driver-update_failed = Застосунку { -app-name } не вдалося оновити драйвер SteamVR.
settings-maintenance-driver-update_ignore = Ігнорувати
settings-maintenance-driver-update_ignore_hint = Якщо SteamVR зараз не потрібен (наприклад, під час використання OSC з автономною гарнітурою), виберіть «{ settings-maintenance-driver-update_ignore }», щоб пропустити реєстрацію драйвера. Пізніше його можна зареєструвати вручну в розділі { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Керуйте вбудованим драйвером { -bundled-driver-name } і перемикайтеся між { -bundled-driver-name } та драйвером SlimeVR без прав адміністратора.
settings-maintenance-steamvr-runtime = Середовище SteamVR
settings-maintenance-driver-rust = Вбудований драйвер ({ -bundled-driver-name })
settings-maintenance-driver-official = Драйвер SlimeVR
settings-maintenance-driver-conflict = Увімкнено одночасно { -bundled-driver-name } та драйвер SlimeVR. Перемкніться на один із них, щоб уникнути дублювання віртуальних трекерів.
settings-maintenance-driver-actions = Дії з драйвером
settings-maintenance-driver-actions-description = Зміни набудуть чинності після перезапуску SteamVR, якщо він зараз працює.
settings-maintenance-driver-register = Зареєструвати та ввімкнути
settings-maintenance-driver-unregister = Скасувати реєстрацію
settings-maintenance-driver-registered = Зареєстровано
settings-maintenance-driver-version_bundled = Вбудований v{ $version }
settings-maintenance-driver-version_mismatch = Зареєстровано v{ $registered } · Вбудований v{ $bundled }
settings-maintenance-driver-register_only = Зареєструвати
settings-maintenance-driver-flatpak = Під час запуску драйвер реєструється як для звичайної інсталяції Steam, так і для Steam через Flatpak. Скасуйте реєстрацію, щоб вимкнути автоматичну реєстрацію. Зареєструйте драйвер знову, щоб увімкнути її.
settings-maintenance-driver-possible_conflict = Зареєстровано обидва драйвери: { -bundled-driver-name } та драйвер SlimeVR. Увімкніть лише один із них у SteamVR, щоб уникнути дублювання трекерів.
settings-maintenance-driver-switch_rust = Використовувати { -bundled-driver-name }
settings-maintenance-driver-switch_official = Перемкнутися на драйвер SlimeVR
settings-maintenance-state-running = Працює
settings-maintenance-state-not_running = Не працює
settings-maintenance-state-enabled = Увімкнено
settings-maintenance-state-disabled = Вимкнено
settings-maintenance-state-blocked = Заблоковано
settings-maintenance-state-not_installed = Не встановлено
settings-maintenance-bindings-title = Швидкі команди контролерів SteamVR
settings-maintenance-bindings-status = Служба швидких команд
settings-maintenance-bindings-autostart = Вмикати автоматично під час запуску SteamVR
settings-maintenance-bindings-autostart-description = У налаштуваннях прив’язок контролерів SteamVR виберіть { -app-name }, щоб призначити кнопки для скидання, калібрування кріплення та призупинення трекінгу.
settings-maintenance-bindings-actions = Розширена діагностика
settings-maintenance-bindings-start = Запустити
settings-maintenance-bindings-stop = Зупинити
settings-maintenance-bindings-restart = Перезапустити
settings-maintenance-bindings-disable = Вимкнути
settings-maintenance-bindings-state-running = Працює
settings-maintenance-bindings-state-waiting_for_steamvr = Очікування SteamVR
settings-maintenance-bindings-state-stopped = Зупинено
settings-maintenance-bindings-state-disabled = Вимкнено
settings-maintenance-bindings-state-failed = Збій
settings-maintenance-bindings-retry-paused = Автоматичні спроби припинено. Щоб спробувати ще раз, перезапустіть службу швидких команд або SteamVR.
settings-maintenance-bindings-unresponsive = OpenVR не відповідає. Якщо проблема не зникне, перезапустіть { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR не запущено. Швидкі команди ввімкнуться автоматично під час запуску SteamVR.
settings-maintenance-bindings-feedback-steamvr_required = Щоб увімкнути швидкі команди вручну, спочатку запустіть SteamVR.
settings-maintenance-tools-title = Інструменти обслуговування системи
settings-maintenance-tools-description = Винятки брандмауера Windows та драйвери ESP USB-to-Serial потребують прав адміністратора і запускаються в окремому видимому вікні консолі, щоб уникнути прихованого підвищення прав і хибних спрацьовувань антивірусів.
settings-maintenance-tools-external = Зовнішні інструменти
settings-maintenance-tools-external-description = Запустіть вбудовану інтерактивну консоль інструментів або відкрийте теку програми.
settings-maintenance-tools-open_script = Відкрити консоль інструментів
settings-maintenance-tools-open_app_dir = Відкрити теку програми
settings-maintenance-backup-title = Резервне копіювання та відновлення
settings-maintenance-backup-mobile_title = Резервна копія конфігурації
settings-maintenance-backup-description = Експортуйте профілі, призначення трекерів і налаштування застосунку в портативний .zip-архів або відновіть попередню копію.
settings-maintenance-backup-mobile_description = Відновіть профілі, призначення трекерів і налаштування застосунку з портативної резервної копії .zip, створеної на комп’ютері.
settings-maintenance-backup-include_media = Включати моделі VRM і власні звуки
settings-maintenance-backup-include_media-description = Додає збережені аватари VRM і власні аудіофайли до архіву резервної копії (збільшує розмір файлу).
settings-maintenance-backup-actions = Архів конфігурації
settings-maintenance-backup-actions-description = Перед відновленням автоматично зберігається резервна копія поточних налаштувань.
settings-maintenance-backup-export = Експортувати копію (.zip)
settings-maintenance-backup-import = Імпортувати копію (.zip)
settings-maintenance-backup-save_title = Експорт резервної копії конфігурації
settings-maintenance-backup-open_title = Імпорт резервної копії конфігурації
settings-maintenance-backup-filter = Резервна копія конфігурації (.zip)
settings-maintenance-backup-too_large = Вибрана резервна копія перевищує ліміт { $maxMb } МБ.
settings-maintenance-backup-exported = Експортовано { $files } файл(ів) до { $path }.
settings-maintenance-backup-exported_count = Резервну копію конфігурації експортовано ({ $files } файл(ів)).
settings-maintenance-backup-import-confirm_title = Відновити резервну копію конфігурації?
settings-maintenance-backup-import-confirm_body = Цю резервну копію створено { $date } ({ -app-name } { $version }), вона містить { $files } файл(ів) ({ $media } медіафайл(ів)). Поточні налаштування буде автоматично збережено перед відновленням.
settings-maintenance-backup-import-confirm_action = Відновити копію
settings-maintenance-backup-import-cancel = Скасувати
settings-maintenance-backup-imported = Відновлено { $files } файл(ів) із резервної копії. Резервну копію попередніх налаштувань збережено автоматично.
settings-maintenance-backup-imported_partial = Відновлено { $files } файл(ів) із резервної копії, але деякі записи локального сховища застосунку не вдалося відновити: { $error }. Резервну копію попередніх налаштувань збережено автоматично.
settings-maintenance-unregister_all-title = Скасувати всі системні інтеграції
settings-maintenance-unregister_all-description = Готує встановлення до видалення: скасовує реєстрацію драйвера SteamVR, вимикає автозапуск зі SteamVR, вимикає запуск під час входу та безпечно очищає файли мосту Flatpak. Ваші калібрування, профілі та дані не видаляються.
settings-maintenance-unregister_all-description_login_only = Готує встановлення до видалення: вимикає запуск під час входу. Ваші калібрування, профілі та дані не видаляються.
settings-maintenance-unregister_all-field = Очищення перед видаленням
settings-maintenance-unregister_all-field-description = Видаляє реєстрації в ОС та SteamVR, зберігаючи всі особисті дані та профілі недоторканими.
settings-maintenance-unregister_all-action = Скасувати всі інтеграції
settings-maintenance-unregister_all-confirm_title = Скасувати всі системні інтеграції?
settings-maintenance-unregister_all-confirm_body = Буде скасовано реєстрацію драйвера OpenVR SteamVR, вимкнено запуск зі SteamVR і під час входу, а каталоги мосту Flatpak буде видалено, коли SteamVR закрито. Ваші профілі користувача, калібрування та особисті дані залишаться без змін.
settings-maintenance-unregister_all-confirm_body_login_only = Буде вимкнено запуск під час входу. Ваші профілі користувача, калібрування та особисті дані залишаться без змін.
settings-maintenance-unregister_all-confirm_action = Скасувати все
settings-maintenance-unregister_all-success = Усі системні інтеграції скасовано. Ваші профілі, калібрування та особисті дані не змінено.
settings-maintenance-unregister_all-partial = Деякі системні інтеграції не вдалося скасувати: { $details }. Інші кроки виконано, а ваші особисті дані не змінено.
settings-maintenance-unregister_all-failed = Не вдалося скасувати системні інтеграції: { $details }. Ваші профілі, калібрування та особисті дані не змінено.
settings-maintenance-unregister_all-step-driver = Драйвер SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = Запуск зі SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Запуск під час входу
settings-shortcuts-registration_failed = Системі не вдалося зареєструвати одну або кілька глобальних комбінацій клавіш.
settings-interface-behavior-start_with_steamvr = Запускати зі SteamVR
settings-interface-behavior-start_with_steamvr-description = Зареєструвати { -app-name } як оверлей автозапуску SteamVR, щоб він запускався автоматично разом зі SteamVR.
settings-interface-behavior-close_with_steamvr = Закривати зі SteamVR
settings-interface-behavior-close_with_steamvr-description = Автоматично завершувати роботу { -app-name } після закриття SteamVR протягом сеансу.
settings-interface-behavior-steamvr_overlay = Застосунок оверлею SteamVR
settings-interface-behavior-steamvr_overlay-description = Панель SteamVR показує вікно { -app-name } з робочого столу.
settings-interface-behavior-steamvr_tracker_alerts = Сповіщення про від’єднання трекерів
settings-interface-behavior-steamvr_tracker_alerts-description = Показувати сповіщення у VR, коли трекер від’єднується або знову під’єднується.
settings-interface-behavior-steamvr_hid_tracker_alerts = Включити HID-трекери
settings-interface-behavior-steamvr_low_battery_alerts = Сповіщення про низький заряд трекерів
settings-interface-behavior-steamvr_calibration_guide = Посібник із калібрування у VR
settings-interface-behavior-steamvr_calibration_guide-description = Показувати вказівки з калібрування в гарнітурі. Калібрування можна почати з робочого столу, навіть коли оверлей вимкнено.

## Windows installer
installer-group-steamvr = Інтеграція зі SteamVR:
installer-group-system = Системні параметри (для брандмауера й ESP потрібні права адміністратора):
installer-task-steamvr_keep = Залишити наявний драйвер SteamVR без змін (безпечно під час роботи VR)
installer-task-steamvr_install = Встановити / оновити та ввімкнути драйвер { -bundled-driver-name } (вимикає драйвер SlimeVR, якщо він є)
installer-task-firewall = Додати / оновити винятки брандмауера Windows
installer-task-esp = Встановити USB-драйвери ESP (лише для Wi-Fi-трекерів, з приймачем не потрібні)
installer-uninstall-title = Видалення { -app-name }
installer-uninstall-desc = Оберіть додаткові елементи для видалення разом із { -app-name }. Типово ваші налаштування та дані калібрування зберігаються.
installer-uninstall-purge-label = Видалити всі особисті налаштування та дані застосунку
installer-uninstall-purge-hint = Видаляє профілі калібрування, пропорції тіла, моделі VRM, встановлені плагіни та локальні дані в:
installer-uninstall-firewall-label = Видалити правила брандмауера Windows для { -app-name }
installer-uninstall-firewall-hint = Потрібне підтвердження адміністратора. Відмова від запиту не скасує видалення.
installer-uninstall-continue = Видалити
installer-uninstall-purge-confirm = Ви впевнені, що хочете назавжди видалити всі налаштування, профілі калібрування, пропорції тіла, моделі VRM та плагіни { -app-name }? Цю дію неможливо скасувати.

## Upstream parity & quality additions
settings-serial-clear_pairing = Очистити сполучення
settings-serial-clear_pairing-confirm = Очистити сполучення на { $tracker }?
settings-serial-clear_pairing-loss = Збережені на цьому пристрої зв'язки сполучених трекерів буде видалено.
home-sort-label = Сортувати трекери
home-sort-default = Типово (за пристроєм)
home-sort-body_part = Частина тіла
home-sort-asc = За зростанням
home-sort-desc = За спаданням
tracker-warmup-label = Термостабільність
tracker-warmup-startup_hold-short = Не рухайтесь ({ $secs }с)
tracker-warmup-startup_hold-detail = Тримайте трекер нерухомо ще { $secs } с, щоб зміщення гіроскопа стабілізувалося після запуску.
tracker-warmup-cold_start-short = Холодний старт
tracker-warmup-cold_start-detail = Виявлено холодний старт. Вимкніть трекер, дайте йому нагрітися до кімнатної температури та увімкніть знову.
tracker-warmup-warming_up-short = Прогрів ({ $mins }хв)
tracker-warmup-warming_up-detail = Стабільність температури ще не підтверджено (працює { $mins } хв). Лише для інформації; калібрування не чекає на це.
tracker-warmup-stable-short = Температура стабільна
tracker-warmup-stable-detail = Температура IMU стабілізувалася (зміна < 0,5 °C). Лише для інформації.
settings-osc-vmc-avatar-add = Додати VRM
settings-osc-vmc-avatar-remove = Видалити { $name }
settings-interface-appearance-date_format = Формат дати
settings-interface-appearance-date_format-description = Керує відображенням дат у журналах, розділі «Про програму» та датах збирання прошивки.
settings-interface-appearance-date_format-auto = Автоматично ({ $sample })
settings-interface-sounds-custom_title = Власні звуки сповіщень
settings-interface-sounds-custom_description = Оберіть власні аудіофайли (WAV, OGG, FLAC або MP3) для окремих звукових сигналів.
settings-interface-sounds-default = Вбудований типовий
settings-interface-sounds-choose = Обрати
settings-interface-sounds-preview = Прослухати звук
settings-interface-sounds-reset = Скинути
settings-interface-sounds-slot-full_reset = Повне скидання
settings-interface-sounds-slot-yaw_reset = Горизонтальне скидання
settings-interface-sounds-slot-mounting_reset = Скидання положення
settings-interface-sounds-slot-countdown = Звук зворотного відліку
settings-interface-sounds-slot-tracking_pause = Призупинити трекінг
settings-interface-sounds-slot-tracking_play = Відновити трекінг
settings-interface-sounds-slot-mew = Звук скидання
tracker-status-fallback = Резерв
tracker-detail-drift_rate = Швидкість дрейфу рискання
tracker-detail-mounting_axis_offset = Відхилення осі кріплення
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Зберігати маршрути торса та ніг при відключенні
settings-routing-fallback-description = Підтримує виходи SteamVR та VRChat OSC для ланцюгів торса й ніг, доки залишаються активні сусідні трекери; автоматично вимикається для рук і ліктів, щоб працювала IK гри.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Адаптивне згладжування за швидкістю
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Зменшує затримку згладжування під час швидкого руху, зберігаючи плавну фільтрацію в спокої або під час повільного руху.
settings-continuous_calibration-pause_not_upright-label = Призупиняти центрування поза стоянням/сидінням
settings-continuous_calibration-pause_not_upright-description = Зберігає блокування у стані спокою, але призупиняє динамічне центрування рискання на колінах або лежачи.
settings-sidebar-diagnostics = Діагностика з'єднання
settings-diagnostics-description = Стан з'єднання наживо, частота телеметрії, втрата пакетів, дрейф рискання та події відключення або зависання для поточної сесії.
settings-diagnostics-summary-title = Підсумок сесії
settings-diagnostics-uptime = Тривалість сесії
settings-diagnostics-active = Активні трекери
settings-diagnostics-fallback = Резерв активний
settings-diagnostics-drops = Обриви та збої
settings-diagnostics-trackers-title = Стан з'єднання трекерів
settings-diagnostics-trackers-empty = У цій сесії трекерів ще не виявлено.
settings-diagnostics-unavailable = Діагностика з'єднання недоступна з поточного вузла.
settings-diagnostics-frozen = Завис
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Пінг { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Втрата { $value }
settings-diagnostics-tracker-drops = { $count } обривів
settings-diagnostics-events-title = Події з'єднання сесії
settings-diagnostics-events-count = Показано останніх { $count } подій
settings-diagnostics-events-empty = У цій сесії не зафіксовано відключень, перевищень часу очікування чи зависань.
settings-diagnostics-clear_events = Очистити події
settings-diagnostics-reason-disconnected = Відключено
settings-diagnostics-reason-timed_out = Вичерпано час
settings-diagnostics-reason-error = Помилка
settings-diagnostics-reason-occluded = Перекрито
settings-diagnostics-reason-frozen = Обертання зависло
settings-diagnostics-reason-reconnected = Повторно підключено
settings-about-licenses-title = Ліцензії відкритого ПЗ
settings-about-licenses-description = Переглядайте ліцензії цього проєкту, повідомлення SlimeVR-Server, вбудованих шрифтів та OpenVR SDK.
settings-about-licenses-show = Переглянути ліцензії
settings-about-licenses-group-project = Цей проєкт
settings-about-licenses-group-upstream = Базовий проєкт і сторонні компоненти
settings-about-licenses-copy = Копіювати
settings-about-licenses-copied = Скопійовано
settings-about-licenses-close = Закрити
settings-interface-appearance-fallback_font = Власні резервні шрифти
settings-interface-appearance-fallback_font-description = Сімейства шрифтів через кому, які використовуються після основного шрифту для відсутніх символів. Залиште порожнім для стандартних.
settings-interface-appearance-fallback_font-placeholder = напр. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Правила udev USB / HID для Linux не виявлено
linux_udev-banner-description = Приймачі SlimeNRF і USB-трекери можуть не відкриватися без дозволів udev у /etc/udev/rules.d.
linux_udev-banner-show_steps = Команда встановлення
linux_udev-banner-hide_steps = Сховати команду
linux_udev-banner-dismiss = Закрити
settings-section-prev = Попередній розділ налаштувань
settings-section-next = Наступний розділ налаштувань
settings-pull_next-hint = Потягніть угору, щоб перейти до «{ $section }»
settings-pull_next-release = Відпустіть, щоб перейти до «{ $section }»
settings-pull_prev-hint = Потягніть униз, щоб перейти до «{ $section }»
settings-scroll_prev-hint = Продовжуйте прокручувати вгору, щоб перейти до «{ $section }»
settings-scroll_next-hint = Продовжуйте прокручувати вниз, щоб перейти до «{ $section }»
android-notification-connected = Підключено трекерів: { $count }
android-notification-idle = Немає підключених трекерів · працює у фоні
android-notification-exit = Вихід
android-notification-permission-title = Дозвіл на фонові сповіщення
android-notification-permission-desc = Дозвольте сповіщення, щоб Android показував кількість підключених трекерів і кнопку «Вихід», поки { -app-name } працює у фоні.
android-notification-permission-status-granted = Дозволено
android-notification-permission-status-default = Не дозволено
android-notification-permission-status-denied = Заблоковано
android-notification-permission-request = Дозволити сповіщення
android-notification-permission-open_settings = Відкрити налаштування додатка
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
settings-continuous_calibration-bypass-label = Тимчасово не застосовувати поправки
settings-continuous_calibration-bypass-description = Тимчасово призупиняє застосування накопичених поправок, не видаляючи й не змінюючи збережені значення калібрування, щоб можна було порівняти позу без корекції.
settings-continuous_calibration-status-badge-bypassed = Без поправок
settings-continuous_calibration-status-text-bypassed = Поправки тимчасово не застосовуються; збережені значення калібрування залишаються без змін.
settings-continuous_calibration-tracker-bypassed = Без поправок
tracker-continuous_calibration-bypassed = Безперервне калібрування: поправки не застосовуються
home-continuous_calibration_bypassed_banner = Поправки безперервного калібрування тимчасово не застосовуються. Натисніть, щоб відкрити налаштування.
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Зсуви для ігор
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
game-offsets-description = Коли цю опцію ввімкнено, зміни відразу видно в грі. Скасування або вихід зі сторінки відновить збережені значення.
game-offsets-enabled = Використовувати зсуви в грі
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Налаштувати зсуви для ігор
game-offsets-hip = Таз
game-offsets-chest = Груди
game-offsets-knee = Коліна
game-offsets-elbow = Лікті
game-offsets-foot = Стопи
game-offsets-link = Зв’язати обидві сторони
game-offsets-up = Вгору / вниз
game-offsets-forward = Вперед / назад
game-offsets-knee-hint = Додатний зсув угору наближає точку до таза. Обидві осі обертаються разом зі стегном.
game-offsets-elbow-hint = Додатний зсув угору наближає точку до плечового суглоба. Обидві осі обертаються разом із плечем.
game-offsets-foot-hint = Відлік від кінця сегмента стопи. Додатні значення зміщують точку вгору або до пальців ніг.
game-offsets-torso-hint = Додатні значення зміщують точку вгору або вперед відносно тулуба.
game-offsets-reset = Скинути цю точку
game-offsets-reset-pair = Скинути обидві сторони
game-offsets-apply = Зберегти зсуви
game-offsets-original = Початкова точка
game-offsets-draft = Перегляд
game-offsets-live = Наживо
game-offsets-front = Спереду
game-offsets-side = Збоку
game-offsets-lift = Підняте коліно
game-offsets-example = Приклад пози
game-offsets-detail = Крупний план
game-offsets-unrouted = Для цієї точки не задано вихід у гру
game-offsets-invalid = Введіть значення від −{ $cm } до +{ $cm } см.
game-offsets-failed = Не вдалося застосувати зсуви. Спробуйте ще раз.
game-offsets-unavailable = Щоб налаштувати зсуви, під’єднайтеся до сервера відстеження.
game-offsets-saved = Зсуви збережено. Увімкніть їх, щоб використовувати в грі.
game-offsets-recalibrate = Положення змінилося. Повторно відкалібруйте відстеження всього тіла в грі.
game-offsets-dirty = Незбережені зміни
game-offsets-pick = Виберіть точку на скелеті або скористайтеся кнопками вище.
game-offsets-proportions-enabled = Пропорції в грі
game-offsets-points-enabled = Зсуви точок прив’язки
game-offsets-chain = Скелет у грі
game-offsets-arm = Пропорції рук
game-offsets-arm-length = Загальна довжина руки
game-offsets-elbow-shift = Положення ліктя
game-offsets-arm-hint = Для режиму Height у VRChat. Додатні значення вкорочують плече й на стільки ж подовжують передпліччя. Зап’ясток залишається на місці.
game-offsets-arm-saved = Збережено: { $percent } %
game-offsets-arm-reset = Скинути пропорції рук
game-offsets-leg = Пропорції ніг
game-offsets-knee-shift = Висота коліна
game-offsets-hip-anchor = Опорна точка таза
game-offsets-hip-anchor-desc = 0 % Середина між кульшовими суглобами, 50 % Таз, 100 % Поперек. Понад 50 % трекер частково повторює поворот попереку.
game-offsets-hip-anchor-legs = Середина між кульшовими суглобами
game-offsets-hip-anchor-pelvis = Таз
game-offsets-hip-anchor-waist = Поперек
game-offsets-hip-anchor-custom = Власний варіант
game-offsets-hip-position = Положення опорної точки таза
game-offsets-chest-anchor = Опорна точка грудей
game-offsets-chest-anchor-desc = Виберіть положення трекера грудей. Потім можна окремо налаштувати поворот.
game-offsets-chest-anchor-upper = Верх грудей
game-offsets-chest-anchor-center = Центр грудей
game-offsets-chest-anchor-lower = Низ грудей
game-offsets-chest-rotation = Вага повороту нижньої частини грудей
game-offsets-chest-rotation-desc = За 0 % трекер повторює поворот верхньої частини грудей, за 100 % поворот нижньої.
game-offsets-ankle-mode = Режим зміщення щиколотки
game-offsets-ankle-mode-desc = За замовчуванням напрямок зміщення визначає гомілка. Якщо зміщувати лише трекер, напрямок визначає стопа. Положення коліна й довжина ноги не змінюються.
game-offsets-ankle-mode-skeleton = Змінити скелет у грі
game-offsets-ankle-mode-tracker = Змістити лише трекер стопи
game-offsets-ankle-height = Висота щиколотки
game-offsets-ankle-shift = Щиколотка вперед / назад
game-offsets-leg-length = Загальна довжина ноги
game-offsets-leg-hint = Тулуб компенсує зміну довжини ніг, щоб висота очей у положенні стоячи залишалася незмінною. Зменшення висоти коліна (−) підходить для аватарів із довшими стегнами й коротшими гомілками (збільшення + — навпаки): за опори на стопу зміщується коліно, а під час згинання чи підняття ноги — коліно разом із вільною стопою. Додатні значення зміщують щиколотку вгору або вперед.
game-offsets-torso = Пропорції тулуба
game-offsets-torso-length = Довжина тулуба
game-offsets-chest-shift = Довжина грудної клітки
game-offsets-shoulder-width = Ширина плечей
game-offsets-hip-width = Ширина таза
game-offsets-chest-shift-hint = Довжина тулуба масштабує верхню частину тіла незалежно від довжини ніг, зміщуючи стегна, коліна й щиколотки разом без вимушеного згинання колін. Додатні значення довжини грудної клітки подовжують грудну клітку й на стільки ж укорочують ділянку талії.
game-offsets-torso-reset = Скинути пропорції тулуба
game-offsets-general = Загальні пропорції
game-offsets-avatar = Пропорції цього аватара
game-offsets-avatar-save = Зберегти для цього аватара
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Аватар не розпізнано. Використовуються загальні пропорції.
game-offsets-clear-avatar = Скинути результат розпізнавання
game-offsets-clear-hint = Збережені профілі залишаться на місці. Застосунок і далі відстежуватиме зміну аватара.
game-offsets-discarded = Аватар або профіль змінився. Незбережені зміни скасовано.
game-offsets-edit-general = Змінити загальні пропорції
game-offsets-override-kept = Після збереження цей аватар і далі матиме власні пропорції.
game-offsets-profiles = Збережені профілі аватарів
game-offsets-empty-profiles = Немає збережених профілів аватарів.
game-offsets-copy = Скопіювати пропорції до чернетки
game-offsets-save-all = Зберегти зміни для цього аватара й загальні налаштування
game-offsets-shared-dirty = Незбережені зміни для всіх аватарів
game-offsets-modes = Останні збережені налаштування VRChat
game-offsets-reread = Зчитати ще раз
game-offsets-modes-hint = У режимі Height розмір аватара залежить від вашого зросту. Лише режим Lock Both враховує і поворот, і положення грудної клітки.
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
game-offsets-shared = Перемикачі шарів і положення трекерів стоп спільні для всіх аватарів. За замовчуванням зсуви точок прив’язки теж спільні.
game-offsets-avatar-points = Власні точки прив’язки для цього аватара
game-offsets-avatar-points-desc = Зберегти зсуви лише для цього аватара. Вимкніть, щоб відновити спільні зсуви.
game-offsets-leg-reset = Скинути пропорції ніг
game-offsets-leg-adjusted = { $side }: положення коліна скориговано
game-offsets-leg-fallback = { $side }: не вдалося визначити положення коліна. Використовується початкове положення суглоба.
game-offsets-bend = Руки зігнуті
game-offsets-reach = Руки витягнуті
game-offsets-arm-missing = { $side }: зап’ясток не відстежується. Використовується початкове положення ліктя.
game-offsets-arm-ambiguous = { $side }: незрозуміло, куди спрямований лікоть. Використовується початкове положення ліктя.
game-offsets-arm-gap = { $side }: зап’ясток на { $cm } см поза межами досяжності руки в грі. Лікоть переміщено в крайнє положення.
game-offsets-arm-adjusted = { $side }: положення ліктя скориговано
body-check-title = Перевірити скелет у VR
body-check-stop = Зупинити перевірку у VR
body-check-joint = Вимірювання суглобів
body-check-mount = Положення трекера
body-check-controller = Контролер для вимірювання
body-check-knee = { $side }: коліно
body-check-ankle = { $side }: гомілковостопний суглоб
body-check-elbow = { $side }: лікоть
body-check-wrist = { $side }: зап’ясток
body-check-hip = { $side }: кульшовий суглоб
body-check-tip = Точка контакту (см)
body-check-axes = Від початку координат контролера: +X праворуч, +Y угору, +Z назад. Сумістіть білу точку з точкою контакту.
body-check-how = Закрийте панель керування. Наведіть білу точку на суглоб або трекер і натисніть курок цього контролера. Знову відкрийте панель, щоб побачити результат вимірювання.
body-check-colors = Бірюзові лінії показують скелет. Бурштинові точки позначають розрахункові положення трекерів, а зелені показують виміряні положення.
body-check-live = У реальному часі
body-check-mark = Останнє вимірювання
body-check-values = Щуп { $probe } см · Ціль { $target } см · Різниця { $delta } см
body-check-save = Зберегти положення трекера
body-check-clear = Використовувати розрахункове положення
body-check-saved = Використовується виміряне положення
body-check-unavailable = Використовуйте пакет для Windows або Linux з увімкненим драйвером SteamVR.
body-check-waiting = Очікування накладки SteamVR. Запустіть SteamVR і під’єднайте драйвер.
body-check-head = Очікування відстеження шолома. Відновіть відстеження та перевірте драйвер SteamVR.
body-check-hand = Перемістіть вибраний контролер у поле зору.
body-check-tracker = Під’єднайте трекер, призначте його цій частині тіла й завершіть скидання.
body-check-busy = Завершіть калібрування, щоб продовжити перевірку у VR.
body-check-error = Не вдалося виконати вимірювання. Перевірте вибраний трекер і спробуйте ще раз.
body-check-physical = Фізичний скелет (бірюзові лінії)
body-check-game = Скелет у грі (рожевий пунктир)
body-check-bindings = Точки прив’язки (жовті квадрати)
body-check-length-help = Використовуйте той самий контролер і ту саму точку контакту. Позначте обидва кінці сегмента кінцівки з одного боку тіла. Для вимірювання ширини позначте обидва плечі або обидва кульшові суглоби. Для вимірювання довжини тулуба позначте верхній край верхньої частини грудей і нижній край таза (Таз).
body-check-repeat-help = Виміряйте кожну точку щонайменше 3 рази, щоб перевірити узгодженість результатів. Для кожної точки враховуються останні 5 вимірювань. Усі вимірювання виконуються за фізичним скелетом.
body-check-single = Одне вимірювання
body-check-repeat = Повторні вимірювання
body-check-stable = Стабільні
body-check-unstable = Неузгоджені
body-check-stats = Найменше вимірювань на точку: { $count } · Найбільший розмах: { $spread }
body-check-difference = Різниця між сторонами: { $delta }
body-check-preview = Переглянути пропорції у VR
body-check-preview-help = Запропонований скелет показано рожевим поверх поточного бірюзового скелета. Вимкніть попередній перегляд, щоб відновити налаштування скелета в грі й точок прив’язки.
body-check-marked = Позначено: { $joints }
body-check-remeasure = Перевірте позначки обох суглобів і повторіть вимірювання.
body-check-reset = Очистити позначки
body-check-confirm = Застосувати запропоновані зміни. Довжини кінцівок застосовуються до обох боків тіла.
body-check-apply = Застосувати пропорції
body-check-applied = Пропорції тіла оновлено.
body-check-active = Перевірка у VR активна
body-check-panel-tab = Перевірка VR
body-check-preview-tab = 3D-попередній перегляд
body-check-open-panel = Показати панель
body-check-hide-panel = Сховати панель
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
settings-about-build_number = Збірка
settings-about-updates-title = Оновлення програми
settings-about-updates-description = Перевіряйте наявність нових версій { -app-name } без переривання трекінгу.
settings-about-source = Вихідний код { -app-name }
settings-about-releases = Випуски застосунку
settings-about-firmware = Прошивка SlimeNRF
settings-about-tracker_source = Вихідний код трекера
settings-about-receiver_source = Вихідний код приймача
settings-about-firmware_releases = Випуски прошивки
settings-about-link_failed = Не вдалося відкрити посилання. Скопіюйте адресу.
settings-about-updates-running = Запущено версію { $version }
settings-about-updates-channel = Канал підписки
settings-about-updates-channel-stable = Стабільний
settings-about-updates-channel-beta = Бета
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Перейти на { $version }
settings-about-updates-keep = Залишити поточну версію
settings-about-updates-switch_install = Змінити версію й перезапустити
settings-about-updates-switch_hint = В обох випадках підписка на канал { $channel } збережеться.
settings-about-updates-switch_backup = Старі версії можуть не прочитати налаштування. Перед переходом { -app-name } збереже копію налаштувань і профілів у папці channel-backups/.
settings-about-updates-channel-deferred = Перемикання каналу застосується після завершення поточного оновлення.
settings-about-updates-auto_check = Перевіряти наявність оновлень під час запуску
settings-about-updates-auto_check-description = Перевіряти оновлення під час запуску та повідомляти про нову версію.
settings-about-updates-distribution = Тип встановлення
settings-about-updates-distribution-windows_installed = Інсталятор Windows
settings-about-updates-distribution-standalone = Портативний архів
settings-about-updates-distribution-standalone_mixed = Портативна тека з файлами користувача
settings-about-updates-distribution-standalone_readonly = Портативне розташування без прав запису
settings-about-updates-distribution-managed = Менеджер пакетів ({ $format })
settings-about-updates-managed-system = Система
settings-about-updates-distribution-mobile = Пакет мобільного застосунку
settings-about-updates-distribution-development = Збірка для розробки
settings-about-updates-distribution-unknown = Ручне встановлення
settings-about-updates-check = Перевірити оновлення
settings-about-updates-checking = Перевірка оновлень…
settings-about-updates-status-unavailable = Автоматичну перевірку оновлень не ввімкнено в цій збірці.
settings-about-updates-status-up_to_date = У вас встановлено найновішу версію в каналі { $channel }.
settings-about-updates-status-no_platform = Версія { $version } доступна в каналі { $channel }, але пакета для цієї платформи ще немає.
settings-about-updates-status-available = Версія { $version } доступна в каналі { $channel }.
settings-about-updates-status-downloading = Завантаження { $version }…
settings-about-updates-status-ready = Версію { $version } перевірено, вона готова до встановлення.
settings-about-updates-status-installing = Підготовка до встановлення { $version } та перезапуску…
settings-about-updates-status-failed = Помилка оновлення: { $reason }
settings-about-updates-notes_title = Примітки до випуску
settings-about-updates-notes_empty = Для цього випуску примітки відсутні.
settings-about-updates-download = Завантажити оновлення
settings-about-updates-cancel = Скасувати завантаження
settings-about-updates-retry = Повторити
settings-about-updates-install_restart = Оновити й перезапустити
settings-about-updates-status-unpublished = Ви підписані на канал { $channel }. У ньому ще немає випусків.
settings-about-updates-status-older = Запущено версію { $current }. У каналі { $channel } доступна версія { $version }. Спочатку створіть резервну копію налаштувань. Старіші версії можуть їх не прочитати.
settings-about-updates-open_download = Відкрити сторінку випуску
settings-about-updates-wait = Дочекатися наступного оновлення
settings-about-updates-switch_download = Завантажити для переходу
settings-about-updates-android_older = Android може заблокувати встановлення. Не видаляйте застосунок і дочекайтеся сумісної версії.
settings-about-updates-portable_older = Розпакуйте архів у нову папку.
settings-about-updates-manual_mixed = Ця тека містить сторонні файли ({ $files }) поза межами архіву. Завантажте та розпакуйте { $version } у нову теку, щоб не перезаписати ваші файли.
settings-about-updates-manual_readonly = Програма не може оновитися в цьому розташуванні. Завантажте та розпакуйте { $version } у теку з правом запису або оновіть із правами адміністратора.
settings-about-updates-manual_managed = Оновіть через { $format }.
settings-about-updates-manual_unknown = Автоматичну заміну вимкнено для нерозпізнаної структури теки. Завантажте { $version } і розпакуйте в окрему теку.
settings-about-updates-blocked = Завершіть активні процеси перед перезапуском для оновлення: { $reason }
settings-about-updates-blocker-bvh = Триває запис BVH
settings-about-updates-blocker-motion = Триває запис рухів
settings-about-updates-blocker-calibration = Триває калібрування
settings-about-updates-blocker-firmware = Триває оновлення прошивки
settings-about-updates-blocker-steamvr = Активна сесія SteamVR
settings-about-updates-confirm_trackers-title = Перезапустити для встановлення { $version }?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] Зараз підключено { $count } трекер. Оновлення призупинить трекінг і перезапустить { -app-name }.
    [few] Зараз підключено { $count } трекери. Оновлення призупинить трекінг і перезапустить { -app-name }.
    [many] Зараз підключено { $count } трекерів. Оновлення призупинить трекінг і перезапустить { -app-name }.
    *[other] Зараз підключено { $count } трекерів. Оновлення призупинить трекінг і перезапустить { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = Оновити й перезапустити
settings-about-updates-confirm_trackers-cancel = Продовжити трекінг
settings-about-updates-previous_error-title = Попереднє оновлення не завершилося
settings-about-updates-previous_error-dismiss = Закрити
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = Завантажено { $received }
settings-about-updates-package_status = Оболонка { $shellVersion } (збірка { $shellBuild }) · Пакет { $packageVersion } (збірка { $packageBuild })
settings-about-updates-fast_ota_badge = Швидке оновлення
settings-about-updates-fast_ota_notice = Легке оновлення пакета. Застосовується після швидкого перезапуску без інсталятора.
settings-about-updates-package_next_launch = Готово — буде застосовано під час наступного запуску.
settings-about-updates-package_ready_notice = Це оновлення вже завантажено, воно автоматично застосується під час наступного запуску.
settings-about-updates-staged_package_notice = Пакет { $version } із каналу { $channel } уже завантажено, він активується під час наступного запуску.
settings-about-updates-extensions_staged =
    { $count ->
    [one] Підготовлено { $count } оновлення розширення — воно застосується під час наступного запуску.
    [few] Підготовлено { $count } оновлення розширень — вони застосуються під час наступного запуску.
    [many] Підготовлено { $count } оновлень розширень — вони застосуються під час наступного запуску.
    *[other] Підготовлено { $count } оновлень розширень — вони застосуються під час наступного запуску.
    }
app_update-title = Оновлення програми
app_update-ready-title = Оновлення готове
app_update-target_version = Цільова версія { $version }
app_update-download_size = Розмір завантаження { $size }
app_update-later = Пізніше
app_update-downloading-heading = Завантаження оновлення…
app_update-downloading-continue_running = { -app-name } продовжує працювати під час завантаження та перевірки.
app_update-download_background = Завантажити у фоні
app_update-ready-question = Перезапустити зараз, щоб встановити нову версію?
app_update-ready-later_hint = Завантажене оновлення збережеться та буде готове до встановлення в будь-який час.
app_update-ready-not_now = Не зараз
app_update-restart_later = Перезапустити пізніше
app_update-ready-restart_now = Перезапустити та встановити
app_update-steamvr_deferred_notice = SteamVR запущено. { -app-name } оновиться й перезапуститься зараз; якщо драйвер OpenVR змінився, оновлення завершиться автоматично після закриття SteamVR.
topbar-update-available = Оновити { $version }
topbar-announcements = Оголошення
topbar-announcements-unread = Оголошення ({ $count } непрочитаних)
announcements-title = Оголошення
announcements-unread_badge = { $count } непрочитаних
announcements-mark_all_read = Позначити всі як прочитані
announcements-refresh = Оновити
announcements-close = Закрити
announcements-unread_section = Непрочитані ({ $count })
announcements-read_section = Прочитані ({ $count })
announcements-collapse = Згорнути
announcements-expand = Розгорнути
announcements-mark_read = Позначити прочитаним
announcements-read_badge = Прочитано
announcements-new_badge = Нове
announcements-back = Назад
announcements-empty = Оголошень поки немає.
announcements-loading = Завантаження оголошень…
announcements-error = Не вдалося оновити оголошення: { $error }
announcements-retry = Повторити
announcements-category-event = Подія
announcements-category-notice = Повідомлення
announcements-category-update = Оновлення
announcements-category-maintenance = Обслуговування
announcements-action_error = Не вдалося зберегти стан прочитання: { $error }
settings-sidebar-plugins = Плагіни
settings-plugins-panels_description = Панелі налаштувань, додані активними плагінами.
settings-plugins-panel_error = Не вдалося відобразити панель плагіна: { $error }
settings-plugins-panel_retry = Повторити
settings-plugins-page_unavailable = Ця сторінка плагіна недоступна.
settings-plugins-page_back = На домашню сторінку
settings-plugins-enabled = Увімкнено
settings-plugins-runtime-title = Завантажені розширення NSH
settings-plugins-runtime-empty = У цьому сеансі немає завантажених розширень NSH.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Оновити
settings-plugins-state-running = Працює
settings-plugins-state-trial = Пробний
settings-plugins-state-incompatible = Несумісний
settings-plugins-state-failed = Збій
settings-plugins-state-unknown = Невідомо
settings-plugins-state-disabled = Вимкнено
settings-plugins-state-paused = Призупинено
settings-plugins-requires-extension = Призупинено — потрібно увімкнути { $id }.
settings-plugins-state-pending = Увімкнеться під час наступного запуску
settings-plugins-runtime-restart_hint = Встановлення, оновлення, увімкнення, вимкнення або видалення розширення набуде чинності після перезапуску { -app-name }.
settings-plugins-runtime-restart = Перезапустити зараз
settings-plugins-uninstall = Видалити
settings-plugins-uninstall-cancel = Скасувати
settings-plugins-uninstall-confirm = Видалити { $id }? Його файли буде видалено з цього пристрою.
settings-plugins-install-title = Установити розширення
settings-plugins-install-description = Перетягніть сюди підписаний пакет розширення або виберіть файл. Розширення може все, що може { -app-name }, тому встановлюйте лише пакети, підписані тим, кому довіряєте. Воно активується одразу після підтвердження.
settings-plugins-install-drop_hint = Перетягніть сюди пакет розширення (.nshpkg)
settings-plugins-install-choose = Вибрати пакет…
settings-plugins-install-filter = Пакет розширення NSH (.nshpkg)
settings-plugins-install-confirm = Установити { $name }?
settings-plugins-install-confirm_detail = { $id }, версія { $version } (збірка { $build }). Підписано коренем { $signer }. Активується одразу після підтвердження.
settings-plugins-install = Установити
settings-plugins-runtime-dev_restart_hint = Перезапустіть { -app-name } вручну, щоб застосувати зміни розширень.
settings-plugins-restart-blocked_update = Дочекайтеся завершення оновлення застосунку перед перезапуском.
settings-plugins-state-uninstalling = Видалення після перезапуску
settings-plugins-state-disabling = Вимкнення після перезапуску
settings-plugins-state-updating = Оновлення після перезапуску
settings-plugins-install-too_large = Вибраний файл перевищує ліміт розміру пакета { $maxMb } МіБ.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Керування пристроями наразі перебуває на етапі бета-тестування, а керування приймачем, калібрування датчиків і оновлення прошивки ще доопрацьовуються. Перевіряйте стан пристрою перед прошивкою, скиданням або відв’язуванням.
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
devices-tracker-write-only-settings = Розширені команди трекера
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
devices-cal-accel-guide = Тримайте трекер нерухомо у 18 різних положеннях у довільному порядку. Наприклад, використайте 6 граней і 12 ребер. Перш ніж змінити положення, дочекайтеся його запису.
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
devices-fw-reconcile-offline = Приймач досі перезавантажується або відключений. Зачекайте трохи й перевірте знову.
devices-fw-reconcile-same-build = Приймач у мережі з версією { $version }, що збігається з попередньою збіркою. Якщо ви перевстановили ту саму прошивку, оновлення вже завершено.
devices-fw-reconcile-same-build-generic = Приймач у мережі з тією самою збіркою прошивки, що й раніше. Якщо ви перевстановили ту саму прошивку, оновлення вже завершено.
devices-fw-reconcile-unconfirmed = Досі не вдалося підтвердити активацію. Перевірте версію прошивки приймача нижче або спробуйте ще раз.
devices-fw-reconcile-dismiss = Позначити перевіреним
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
devices-fw-usb-guide = Під’єднайте пристрій через USB. Для UF2 увімкніть режим оновлення прошивки (DFU) і дочекайтеся появи диска.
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
devices-fw-usb-opendfu = Для OpenDFU переведіть приймач у режим DFU. Виберіть файл .hex для вашої плати й потрібний USB-порт.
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
devices-cal-3d-mag-legend = Зелений: охоплено · Блакитний: поточний напрямок і слід · Сірий: залишилося
devices-cal-3d-gyro-legend = X: червоний · Y: зелений · Z: синій. Коли ви почнете обертати трекер, вісь у 3D-моделі вирівняється за напрямком обертання.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = У мережі: { $online } · Вибрано: { $selected }
devices-fw-select-all = Вибрати всі трекери в мережі
devices-fw-clear-selection = Зняти виділення
devices-fw-reading = Зчитування даних про прошивку…
devices-fw-unavailable = Дані про прошивку недоступні
devices-fw-offline = У режимі сну / поза мережею
devices-fw-matched-label = Збіги
devices-fw-sleeping =
    { $count ->
    [one] У режимі сну { $count } трекер. Розбудіть його, щоб застосунок автоматично виявив його для бездротового оновлення.
    *[other] Трекерів у режимі сну: { $count }. Розбудіть їх, щоб застосунок автоматично виявив їх для бездротового оновлення.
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
devices-fw-usb-empty = Під’єднайте USB-пристрій у режимі UF2 або OpenDFU.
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
devices-tab-active = { $label } · Триває
devices-dismiss = Закрити
devices-row-more = Інші дії для { $name }
devices-pair-slots = Зайнято слотів: { $used } з { $max }
devices-channel-invalid-range = Введіть ціле число від { $min } до { $max }.
devices-channel-invalid-excluded = Приймач виключив канал { $channel } зі списку доступних.
devices-channel-filled = Введено номер каналу { $channel }. Щоб перейти на нього, застосуйте налаштування.
devices-channel-clear-warning = Канал більше не буде закріплено. Приймач знову вибиратиме канал автоматично або використовуватиме типовий канал. Під час повторного підключення трекерів зв’язок може ненадовго перерватися.
devices-fw-select-first = Щоб завантажити й підібрати прошивку, виберіть хоча б один пристрій ліворуч.
devices-fw-clear-finished = Прибрати завершені
devices-fw-active-title = Поточні оновлення прошивки
devices-fw-group-trackers =
    { $count ->
    [one] { $count } трекер
    [few] { $count } трекери
    [many] { $count } трекерів
    *[other] { $count } трекера
    }
devices-cal-batch-select-all = Вибрати всі
devices-cal-batch-clear = Зняти виділення
devices-cal-batch-progress = Пристрій { $current } з { $total }
devices-cal-manual-section = Ручне налаштування поправок чутливості
devices-cal-mag-disabled-hint = Магнітометр вимкнено. Увімкніть його перед калібруванням.
devices-cal-3d-idle = Калібрування не розпочато · Запустіть калібрування, щоб записувати його перебіг
devices-cal-3d-recording = Триває запис перебігу калібрування
devices-cal-3d-done = Досягнуто потрібного охоплення
devices-cal-phase-identify = Визначення трекера…
devices-cal-phase-wait-still = Тримайте трекер нерухомо…
devices-cal-phase-retrim = Повторне підлаштування датчика…
devices-cal-phase-collect = Збір даних для калібрування…
devices-cal-phase-wait-pose = Установіть трекер у положення { $pose } з 18 і тримайте його нерухомо
devices-cal-phase-capture-pose = Запис положення { $pose } з 18…
devices-cal-phase-pose-done = Записано положень: { $count } з 18
devices-cal-phase-retry = Повторення поточного кроку калібрування…
devices-cal-phase-wait-rotation = Почніть обертати трекер навколо вибраної осі
devices-cal-phase-record-rotation = Запис обертання…
devices-cal-phase-fit = Обчислення параметрів калібрування…
devices-cal-phase-freeze = Фіксація моделі калібрування…
devices-cal-phase-validate = Перевірка результатів калібрування…
devices-cal-phase-probation = Перевірка стабільності…
devices-cal-phase-apply-pending = Застосування параметрів калібрування…
devices-cal-phase-confirm = Підтвердження результатів калібрування…
devices-cal-phase-storage = Збереження калібрування у флешпам’яті…
devices-cal-phase-coverage = Оцінка охоплення вимірювань магнітного поля…
devices-dev-hid-paused = Призупинено
devices-dev-hid-clear = Очистити список
devices-dev-hid-reset-filters = Скинути фільтри
devices-dev-hid-cat-pose = Положення
devices-dev-hid-cat-info = Відомості
devices-dev-hid-cat-status = Стан
devices-dev-hid-cat-registration = Реєстрація
devices-dev-hid-cat-command = Команда
devices-dev-hid-cat-commandAck = Підтвердження команди (ACK)
devices-dev-hid-cat-trackerEvent = Подія трекера
devices-dev-hid-cat-firmwareInfo = Відомості про прошивку
devices-dev-hid-cat-ota = Бездротове оновлення (OTA)
devices-dev-hid-cat-console = Консоль
devices-dev-hid-cat-other = Інше
devices-dev-raw-recording = Триває збір даних
devices-dev-raw-copy-path = Копіювати шлях
devices-dev-raw-slot-paired = Слот № { $slot } · { $name }
devices-dev-vqf-unsaved = Є незастосовані зміни
devices-dev-vqf-discard = Відхилити зміни
devices-dev-vqf-yaml-dirty-hint = Перед імпортом або експортом YAML застосуйте або відхиліть зміни.
devices-dev-vqf-legend-lines = Лінії:
devices-dev-vqf-legend-bands = Області:
devices-pair-full = Усі { $max } слотів зайнято. Відв’яжіть трекер, щоб звільнити слот.
devices-pair-identify-hint = Зупиніть сполучення, щоб ідентифікувати нові трекери.
devices-channel-use-current = Показати повідомлений канал
devices-cal-retry = Повторити
devices-cal-mag-unconfirmed = Трекер не підтвердив зміну магнітометра. Перевірте перемикач і спробуйте ще раз.
devices-fw-receiver-selected = Приймач вибрано
devices-dev-raw-slot-offline = Слот #{ $slot } · { $name } (не в мережі)
devices-dev-raw-disconnected = { $serial } від’єднано
devices-dev-raw-manual-slot = Ручний слот
devices-dev-vqf-replace = Завантаження іншого запису скасує незастосовані налаштування VQF.
devices-dev-vqf-discard-load = Скасувати й завантажити
devices-fw-cancel-batch = Скасувати пакет
devices-pair-target-reached = Мети досягнуто. Виберіть «Зупинити сполучення», щоб завершити.
devices-wifi-forget-warning = Забуття цього пристрою Wi-Fi видаляє всі його датчики разом із їхніми збереженими призначеннями на тіло, орієнтаціями кріплення та назвами.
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

settings-plugins-device_action-unknown_actor = Розширення
settings-plugins-device_action-confirm_title = Дозволити «{ $action }»?
settings-plugins-device_action-confirm_description = { $actor } хоче виконати «{ $action }» на { $target }.
settings-plugins-device_action-confirm_allow = Дозволити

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
