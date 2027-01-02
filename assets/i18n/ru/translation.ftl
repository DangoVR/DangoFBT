# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Загрузка...
websocket-connection_lost = Произошел сбой сервера!
websocket-connection_lost-desc = Похоже, что произошел сбой сервера { -app-name }. Проверьте логи и перезапустите программу
startup-port-in-use = Порт трекеров занят
startup-port-busy = Закройте приложение, которое использует этот порт, и повторите попытку.
startup-slimevr-running = Этот порт использует SlimeVR Server. Если закрыть его, отслеживание в SlimeVR прервётся.
startup-close-slimevr = Закрыть SlimeVR Server и повторить попытку
startup-closing-slimevr = Завершение работы SlimeVR Server…
startup-close-slimevr-failed = Не удалось закрыть SlimeVR Server. Закройте его вручную и повторите попытку.
websocket-timedout = Не удалось подключиться к серверу
websocket-timedout-desc = Похоже, что произошел сбой сервера { -app-name } или превышено время ожидания. Проверьте логи и перезапустите программу
websocket-report-question = Помогите нам исправить это, отправив отчёт об ошибке.
websocket-report-send = Отправить отчёт
websocket-report-sent = Отчёт отправлен. Спасибо!
websocket-error-close = Выйти из { -app-name }
websocket-error-logs = Открыть папку с логами

## Update notification
version_update-title = Доступна новая версия: { $version }
version_update-description = Нажав «{ version_update-update }», вы загрузите установщик { -app-name }.
version_update-update = Обновить
version_update-close = Закрыть

## Tips
tips-find_tracker = Не уверены, какой трекер какой? Встряхните его, и трекер выделится в списке.
tips-do_not_move_heels = Убедитесь, что ваши пятки не двигаются во время записи!
tips-file_select = Выберите и перетащите файлы, чтобы использовать, или нажмите <u>выбрать</u>.
tips-failed_webgl = Не удалось инициализировать WebGL.

## Units
unit-meter = Метр
unit-foot = Фут
unit-inch = Дюйм
unit-cm = см

## Dropdown
dropdown_select-all = Выбрать все
dropdown_unselect-all = Снять выбор

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Показать пароль
input-password-hide = Скрыть пароль

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Очистить файл
file_input-clear_folder = Очистить папку

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Открыть документацию
titlebar-search = Поиск
titlebar-settings = Открыть настройки
titlebar-update = Скачать обновление
titlebar-minimize = Свернуть
titlebar-maximize = Развернуть
titlebar-close = Закрыть
titlebar-profiles = Профили
titlebar-profiles-tooltip = Переключение профилей настроек и пользователя
titlebar-profiles-settings = Настройки
titlebar-profiles-user = Пользователь
titlebar-profiles-manage = Управление профилями

## Body parts
body_part-NONE = Не привязано
body_part-HEAD = Голова
body_part-NECK = Шея
body_part-RIGHT_SHOULDER = Правое плечо
body_part-RIGHT_UPPER_ARM = Правое предплечье
body_part-RIGHT_LOWER_ARM = Правое нижнее предплечье
body_part-RIGHT_HAND = Правая рука
body_part-RIGHT_UPPER_LEG = Правое бедро
body_part-RIGHT_LOWER_LEG = Правая голень
body_part-RIGHT_FOOT = Правая ступня
body_part-UPPER_CHEST = Верхняя часть груди
body_part-LOWER_CHEST = Нижняя часть груди
body_part-UPPER_WAIST = Верхняя часть талии
body_part-LOWER_WAIST = Нижняя часть талии
body_part-HIP = Таз
body_part-LEFT_SHOULDER = Левое плечо
body_part-LEFT_UPPER_ARM = Левое предплечье
body_part-LEFT_LOWER_ARM = Левое нижнее предплечье
body_part-LEFT_HAND = Левая рука
body_part-LEFT_UPPER_LEG = Левое бедро
body_part-LEFT_LOWER_LEG = Левая голень
body_part-LEFT_FOOT = Левая ступня
body_part-LEFT_THUMB_METACARPAL = Левый большой палец (пястная кость)
body_part-LEFT_THUMB_PROXIMAL = Левый большой палец (проксимальная фаланга)
body_part-LEFT_THUMB_DISTAL = Левый большой палец (дистальная фаланга)
body_part-LEFT_INDEX_PROXIMAL = Левый указательный палец (проксимальная фаланга)
body_part-LEFT_INDEX_INTERMEDIATE = Левый указательный палец (промежуточная фаланга)
body_part-LEFT_INDEX_DISTAL = Левый указательный палец (дистальная фаланга)
body_part-LEFT_MIDDLE_PROXIMAL = Левый средний палец (проксимальная фаланга)
body_part-LEFT_MIDDLE_INTERMEDIATE = Левый средний палец (промежуточная фаланга)
body_part-LEFT_MIDDLE_DISTAL = Левый средний палец (дистальная фаланга)
body_part-LEFT_RING_PROXIMAL = Левый безымянный палец (проксимальная фаланга)
body_part-LEFT_RING_INTERMEDIATE = Левый безымянный палец (промежуточная фаланга)
body_part-LEFT_RING_DISTAL = Левый безымянный палец (дистальная фаланга)
body_part-LEFT_LITTLE_PROXIMAL = Левый мизинец (проксимальная фаланга)
body_part-LEFT_LITTLE_INTERMEDIATE = Левый мизинец (промежуточная фаланга)
body_part-LEFT_LITTLE_DISTAL = Левый мизинец (дистальная фаланга)
body_part-RIGHT_THUMB_METACARPAL = Правый большой палец (пястная кость)
body_part-RIGHT_THUMB_PROXIMAL = Правый большой палец (проксимальная фаланга)
body_part-RIGHT_THUMB_DISTAL = Правый большой палец (дистальная фаланга)
body_part-RIGHT_INDEX_PROXIMAL = Правый указательный палец (проксимальная фаланга)
body_part-RIGHT_INDEX_INTERMEDIATE = Правый указательный палец (промежуточная фаланга)
body_part-RIGHT_INDEX_DISTAL = Правый указательный палец (дистальная фаланга)
body_part-RIGHT_MIDDLE_PROXIMAL = Правый средний палец (проксимальная фаланга)
body_part-RIGHT_MIDDLE_INTERMEDIATE = Правый средний палец (промежуточная фаланга)
body_part-RIGHT_MIDDLE_DISTAL = Правый средний палец (дистальная фаланга)
body_part-RIGHT_RING_PROXIMAL = Правый безымянный палец (проксимальная фаланга)
body_part-RIGHT_RING_INTERMEDIATE = Правый безымянный палец (промежуточная фаланга)
body_part-RIGHT_RING_DISTAL = Правый безымянный палец (дистальная фаланга)
body_part-RIGHT_LITTLE_PROXIMAL = Правый мизинец (проксимальная фаланга)
body_part-RIGHT_LITTLE_INTERMEDIATE = Правый мизинец (промежуточная фаланга)
body_part-RIGHT_LITTLE_DISTAL = Правый мизинец (дистальная фаланга)
body_part-LEFT_BIG_TOE = Большой палец левой ноги
body_part-LEFT_INDEX_TOE = Второй палец левой ноги
body_part-LEFT_MIDDLE_TOE = Средний палец левой ноги
body_part-LEFT_RING_TOE = Четвёртый палец левой ноги
body_part-LEFT_LITTLE_TOE = Мизинец левой ноги
body_part-RIGHT_TOES = Пальцы правой ноги
body_part-RIGHT_BIG_TOE = Большой палец правой ноги
body_part-RIGHT_INDEX_TOE = Второй палец правой ноги
body_part-RIGHT_MIDDLE_TOE = Средний палец правой ноги
body_part-RIGHT_RING_TOE = Четвёртый палец правой ноги
body_part-RIGHT_LITTLE_TOE = Мизинец правой ноги

## Proportions
skeleton_bone-NONE = Пусто
skeleton_bone-NECK = Длина Шеи
skeleton_bone-NECK-desc = Это расстояние от центра вашей головы до основания вашей шеи.
    Чтобы откалибровать его, двигайте головой вверх-вниз, будто вы киваете, или отклоняйте голову
    влево-вправо и изменяйте значение, пока движение других трекеров не станет незначительным.
skeleton_bone-torso_group = Длина торса
skeleton_bone-torso_group-desc = Это расстояние от основания вашей шеи до ваших бёдер.
    Чтобы откалибровать его, встаньте прямо и изменяйте значение, пока виртуальная линия бёдер
    не совпадёт с реальной.
skeleton_bone-UPPER_CHEST = Длина верхней части груди
skeleton_bone-UPPER_CHEST-desc = Это расстояние от основания шеи до середины груди.
    Для настройки сначала правильно задайте параметр «{ skeleton_bone-torso_group }», затем изменяйте это значение в разных позах
    (сидя, в наклоне, лёжа и т. д.), пока виртуальный позвоночник не совпадёт с реальным.
skeleton_bone-LOWER_CHEST = Длина нижней части груди
skeleton_bone-LOWER_CHEST-desc = Это расстояние от середины груди до середины позвоночника.
    Для настройки сначала правильно задайте параметр «{ skeleton_bone-torso_group }», затем изменяйте это значение в разных позах
    (сидя, в наклоне, лёжа и т. д.), пока виртуальный позвоночник не совпадёт с реальным.
skeleton_bone-UPPER_WAIST = Длина верхней части талии
skeleton_bone-UPPER_WAIST-desc = Это расстояние от середины позвоночника до точки чуть выше пупка.
    Для настройки сначала правильно задайте параметр «{ skeleton_bone-torso_group }», затем изменяйте это значение в разных позах
    (сидя, в наклоне, лёжа и т. д.), пока виртуальный позвоночник не совпадёт с реальным.
skeleton_bone-LOWER_WAIST = Длина нижней части талии
skeleton_bone-LOWER_WAIST-desc = Это расстояние от точки чуть выше пупка до точки чуть ниже него.
    Для настройки сначала правильно задайте параметр «{ skeleton_bone-torso_group }», затем изменяйте это значение в разных позах
    (сидя, в наклоне, лёжа и т. д.), пока виртуальный позвоночник не совпадёт с реальным.
skeleton_bone-HIP = Длина таза
skeleton_bone-HIP-desc = Это расстояние от точки чуть ниже пупка до бёдер.
    Для настройки сначала правильно задайте параметр «{ skeleton_bone-torso_group }», затем изменяйте это значение в разных позах
    (сидя, в наклоне, лёжа и т. д.), пока виртуальный позвоночник не совпадёт с реальным.
skeleton_bone-HIPS_WIDTH = Ширина бедер
skeleton_bone-HIPS_WIDTH-desc = Это расстояние между начала ваших ног.
    Чтобы откалибровать его, выполните полный сброс, поставив ноги прямо, и изменяйте значение,
    пока ваши виртуальные ноги не совпадут с реальными.
skeleton_bone-leg_group = Длина ног
skeleton_bone-leg_group-desc = Это расстояние от бёдер до стоп.
    Для настройки сначала правильно задайте параметр «{ skeleton_bone-torso_group }», затем изменяйте это значение,
    пока виртуальные стопы не окажутся на одном уровне с реальными.
skeleton_bone-UPPER_LEG = Длина бедра
skeleton_bone-UPPER_LEG-desc = Это расстояние от бёдер до колен.
    Для настройки сначала правильно задайте параметр «{ skeleton_bone-leg_group }», затем изменяйте это значение,
    пока виртуальные колени не окажутся на одном уровне с реальными.
skeleton_bone-LOWER_LEG = Длина голени
skeleton_bone-LOWER_LEG-desc = Это расстояние от колен до лодыжек.
    Для настройки сначала правильно задайте параметр «{ skeleton_bone-leg_group }», затем изменяйте это значение,
    пока виртуальные колени не окажутся на одном уровне с реальными.
skeleton_bone-FOOT_DISTANCE = Высота лодыжки
skeleton_bone-FOOT_DISTANCE-desc = Вертикальное расстояние от оси голеностопного сустава до пола.
skeleton_bone-FOOT_LENGTH = Длинна стопы
skeleton_bone-FOOT_LENGTH-desc = Это расстояние от ваших лодыжек до пальцев ног.
    Чтобы откалибровать его, поднимитесь на цыпочки и изменяйте
    значение, пока ваши виртуальные стопы не встанут на место.
skeleton_bone-FOOT_SHIFT = Смещение стопы
skeleton_bone-FOOT_SHIFT-desc = Это горизонтальное расстояние от колена до лодыжки.
    Оно смещает точку привязки стоп для совместимости с разными скелетами аватаров.
    Для настройки наклоните стопу вниз после калибровки в игре. Если при этом нога опускается,
    увеличьте значение; если поднимается — уменьшите. После изменения обязательно выполните повторную калибровку.
skeleton_bone-SHOULDERS_DISTANCE = Расстояние до Плеч
skeleton_bone-SHOULDERS_DISTANCE-desc = Это вертикальное расстояние от основания шеи до плеч.
    Для настройки установите «{ skeleton_bone-UPPER_ARM }» в 0 и изменяйте это значение, пока виртуальные трекеры локтей
    не выровняются по вертикали с вашими реальными плечами.
skeleton_bone-SHOULDERS_WIDTH = Ширина плеч
skeleton_bone-SHOULDERS_WIDTH-desc = Это горизонтальное расстояние между плечами.
    Для настройки установите «{ skeleton_bone-UPPER_ARM }» в 0 и изменяйте это значение, пока виртуальные трекеры локтей
    не выровняются по горизонтали с вашими реальными плечами.
skeleton_bone-arm_group = Длина рук
skeleton_bone-arm_group-desc = Это расстояние от плеч до запястий.
    Для настройки сначала правильно задайте «{ skeleton_bone-SHOULDERS_DISTANCE }», установите «{ skeleton_bone-HAND }»
    в 0 и изменяйте это значение, пока трекеры кистей не совпадут с вашими запястьями.
skeleton_bone-UPPER_ARM = Длинна предплечья
skeleton_bone-UPPER_ARM-desc = Это расстояние от плеч до локтей.
    Для настройки сначала правильно задайте «{ skeleton_bone-arm_group }», затем изменяйте это значение, пока
    трекеры локтей не совпадут с вашими реальными локтями.
skeleton_bone-LOWER_ARM = Длинна нижнего предплечья
skeleton_bone-LOWER_ARM-desc = Это расстояние от локтей до запястий.
    Для настройки сначала правильно задайте «{ skeleton_bone-arm_group }», затем изменяйте это значение, пока
    трекеры локтей не совпадут с вашими реальными локтями.
skeleton_bone-HAND = Длина кисти
skeleton_bone-HAND-desc = Это расстояние от запястий до костяшек.
    Для настройки сначала правильно задайте «{ skeleton_bone-arm_group }», затем изменяйте это значение, пока
    трекеры кистей не выровняются по вертикали с вашими костяшками.

## Tracker reset buttons
reset-reset_all = Сбросить все пропорции
reset-reset_all_warning-reset = Сброс пропорций
reset-reset_all_warning-cancel = Отмена
reset-full = Полный сброс
reset-mounting = Сбросить крепление
reset-mounting-feet = Калибровка стоп
reset-mounting-toes = Калибровка пальцев ног
reset-mounting-fingers = Калибровка пальцев рук
reset-yaw = Горизонтальный сброс
reset-error-mounting-need_full_reset = Перед калибровкой крепления требуется полный сброс
reset-error-yaw-need_full_reset = Перед сбросом рыскания требуется полный сброс
reset-error-need_positional_head = Для калибровки крепления шагом требуется VR-гарнитура или позиционный трекер
reset-error-no_trackers = Нет доступных трекеров
reset-error-no_feet_tracker = Трекер стоп не назначен или недоступен

## Navigation bar
navbar-home = Дом
navbar-devices = Devices
navbar-body_proportions = Пропорции тела
navbar-trackers_assign = Назначение трекера
navbar-mounting = Калибровка крепления
navbar-onboarding = Установщик
navbar-recordings = Записи
navbar-settings = Настройки
navbar-connect_trackers = Подключить трекеры

## Biovision hierarchy recording
bvh-start_recording = Запись BVH
bvh-stop_recording = Сохранить запись BVH
bvh-recording = Запись...
bvh-open_error = Не удалось открыть файл BVH. Проверьте путь к файлу и права на запись.
bvh-save_title = Сохранить запись BVH

## Motion recording and playback
motion-title = Записи движений
motion-record = Начать запись
motion-open = Открыть запись
motion-recent = Недавние записи
motion-forget = Убрать { $name } из списка недавних записей
motion-open-folder = Открыть папку с записью
motion-folder-error = Не удалось открыть папку.
motion-open-error = Не удалось открыть { $name }.
motion-record-description = Запишите данные трекеров, изменения настроек и калибровки.
motion-open-description = Воспроизведите файл .dangofbt_rec и просмотрите каждое действие.
motion-starting = Запуск записи…
motion-recording = Идёт запись · { $time }
motion-saving = Сохранение записи…
motion-saved = Запись сохранена · { $time }
motion-error = Ошибка записи · { $time }
motion-background = Запись продолжается и на других страницах. Остановить и сохранить её можно на верхней панели.
motion-stop = Остановить и сохранить
motion-hide = Вернуться к отслеживанию
motion-review = Просмотреть запись
motion-info = Трекеров: { $count } · { $build } · { $platform }
motion-back = Закрыть запись
motion-incomplete = Запись прервалась. Доступна только та часть, которую удалось восстановить.
motion-offline = Автономное воспроизведение
motion-comparison = Запись сделана в другой сборке приложения или на другой платформе. При сравнении движений возможны небольшие расхождения.
motion-timeline = Позиция воспроизведения
motion-prev = Предыдущий кадр
motion-next = Следующий кадр
motion-play = Воспроизвести
motion-pause = Пауза
motion-rewind = На { $seconds } с назад
motion-forward = На { $seconds } с вперёд
motion-speed = Скорость
motion-events = События
motion-inspect = Подробности
motion-excerpt = Фрагмент
motion-no-events = В этой записи нет событий.
motion-in = Задать начало
motion-out = Задать конец
motion-export = Сохранить фрагмент как…
motion-exported = Фрагмент сохранён.

## Tracking pause
tracking-unpaused = Приостановить отслеживание
tracking-paused = Возобновить отслеживание

## Widget: Developer settings
widget-developer_mode = Режим разработчика
widget-developer_mode-high_contrast = Высокая контрастность
widget-developer_mode-precise_rotation = Точное вращение
widget-developer_mode-fast_data_feed = Быстрый поток данных
widget-developer_mode-raw_slime_rotation = Вращение без обработки

## Widget: IMU Visualizer
widget-imu_visualizer = Вращение
widget-imu_visualizer-preview = Предпросмотр
widget-imu_visualizer-hide = Скрыть
widget-imu_visualizer-rotation_raw = RAW
widget-imu_visualizer-rotation_preview = Предпросмотр
widget-imu_visualizer-acceleration = Ускорение
widget-imu_visualizer-position = Позиция
widget-imu_visualizer-continuous_calibration = Непрерывная калибровка

## Tracker status
tracker-status-none = Без Статуса
tracker-status-busy = Занят
tracker-status-error = Ошибка
tracker-status-disconnected = Отключен
tracker-status-occluded = Перекрыт
tracker-status-ok = ОК
tracker-status-timed_out = Истекло время ожидания
tracker-status-sleeping = Спит

## Tracker status columns
tracker-table-column-name = Имя
tracker-table-column-type = Тип
tracker-table-column-battery = Батарея
tracker-table-column-ping = Пинг
tracker-table-column-tps = TPS
tracker-table-column-temperature = Темп. °C
tracker-table-column-linear-acceleration = Ускорение X/Y/Z
tracker-table-column-rotation = Поворот X/Y/Z
tracker-table-column-position = Положение X/Y/Z
tracker-table-column-continuous_calibration = Непрерывная калибровка
tracker-table-column-url = URL
tracker-table-column-pairing_id = ID сопряжения

## Tracker rotation
tracker-rotation-front = Спереди
tracker-rotation-front_left = Левая сторона передней части
tracker-rotation-front_right = Правая сторона передней части
tracker-rotation-left = Слева
tracker-rotation-right = Справа
tracker-rotation-back = Сзади
tracker-rotation-back_left = Левая сторона задней части
tracker-rotation-back_right = Правая сторона задней части
tracker-rotation-custom = Пользовательское
tracker-rotation-mounting_reset = (используется ориентация калибровки крепления)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Производитель
tracker-infos-display_name = Отображаемое имя
tracker-infos-custom_name = Свое имя
tracker-infos-url = URL трекера
tracker-infos-hardware_identifier = ID оборудования
tracker-infos-mac_address = MAC-адрес
tracker-infos-imu = Датчик IMU
tracker-infos-board_type = Основная плата
tracker-infos-network_version = Версия протокола
tracker-infos-pairing_id = ID сопряжения
tracker-infos-magnetometer = Магнитометр
tracker-infos-magnetometer-status-v1 =
    { $status ->
    [DISABLED] Выключено
    [ENABLED] Включено
    *[NOT_SUPPORTED] Не Поддерживается
    }
tracker-infos-packet_loss = Потеря пакетов
tracker-infos-packets_lost = Потеряно пакетов
tracker-infos-packets_received = Получено пакетов

## Tracker settings
tracker-settings-back = Вернуться к списку трекеров
tracker-settings-title = Настройки трекера
tracker-settings-assignment_section = Привязка
tracker-settings-assignment_section-description = К какой части тела привязан трекер.
tracker-settings-mounting_section = Положение крепления
tracker-settings-mounting_section-description = Где прикреплен трекер?
tracker-settings-mounting_section-edit = Изменить прикрепление
tracker-settings-use_mag = Разрешить использование магнитометра для этого трекера

# Multiline!
tracker-settings-use_mag-description = Должен ли этот трекер использовать магнитометр для уменьшения дрейфа, когда использование магнитометра разрешено? <b>Не выключайте трекер при переключении этого параметра!</b>

    Сначала необходимо разрешить использование магнитометра — <magSetting>нажмите здесь, чтобы перейти к настройке</magSetting>.
tracker-settings-use_mag-label = Разрешить магнитометр

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Смещение кости
tracker-settings-bone_offset_section-description = Смещение кости относительно этого трекера в метрах.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Имя трекера
tracker-settings-name_section-description = Дайте ему милое имя :)
tracker-settings-name_section-placeholder = Левая нога NightyBeast'а
tracker-settings-name_section-label = Имя трекера
tracker-settings-name_section-save_error = Не удалось сохранить имя трекера.
tracker-settings-forget = Забыть трекер
tracker-settings-forget-description = Отключает трекер и удаляет его из { -app-name } вместе с сохранёнными настройками (часть тела, крепление, имя). Если трекер всё ещё включён, он появится среди новых трекеров на главной странице, чтобы вы могли добавить его снова.
tracker-settings-forget-label = Забыть трекер
tracker-settings-forget-modal-title = Забыть этот трекер?
tracker-settings-forget-modal-cancel = Отмена
tracker-settings-forget-modal-confirm = Забыть трекер
tracker-settings-imu_graphs-title = Данные трекера в реальном времени
tracker-settings-imu_graphs-raw_accel = Сырое ускорение
tracker-settings-imu_graphs-linear_accel = Линейное ускорение
tracker-settings-imu_graphs-raw_rotation = Сырое вращение
tracker-settings-imu_graphs-rotation = Вращение
tracker-settings-imu_graphs-live-pause = Приостановить обновление
tracker-settings-imu_graphs-live-resume = Возобновить обновление
tracker-settings-update-unavailable-v2 = Релизы не найдены
tracker-settings-update-incompatible = Невозможно обновить. Несовместимая плата или версия прошивки
tracker-settings-update-low-battery = Невозможно обновить. Заряд батареи менее 50%
tracker-settings-update-up_to_date = Обновлено
tracker-settings-update-blocked = Обновление недоступно; других версий нет.
tracker-settings-update = Обновить сейчас
tracker-settings-update-title = Версия прошивки
tracker-settings-current-version = Текущая
tracker-settings-latest-version = Последняя
tracker-settings-build-date = Дата сборки
tracker-settings-bootloader = Загрузчик
device-firmware-target = Целевая плата
device-firmware-size = Размер прошивки
device-firmware-ota = Протокол OTA
device-firmware-flash-base = Базовый адрес флеш-памяти
device-firmware-refresh = Обновить сведения о прошивке
device-firmware-pending = Обновление данных…
device-firmware-success = Данные обновлены
device-firmware-failed = Не удалось обновить данные

## Dongle settings
dongle-infos-model = Модель
dongle-infos-hardware_revision = Ревизия устройства
dongle-status-connected = Подключён
dongle-status-disconnected = Отключен
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Вернуться к списку трекеров
dongle-settings-title = Настройки приёмника
dongle-settings-name_section = Имя приёмника
dongle-settings-name_section-description = Придумайте ему милое прозвище :3
dongle-settings-name_section-placeholder = USB-штучка Футуры
dongle-settings-update = Обновить сейчас
dongle-settings-update-title = Версия прошивки
dongle-settings-paired_trackers = Сопряжённые трекеры
dongle-settings-paired_trackers-empty = С этим приёмником ещё не сопряжено ни одного трекера.
dongle-settings-pair = Сопрячь трекер
dongle-settings-forget_tracker = Забыть
dongle-settings-forget_tracker_aria = Забыть { $name }
dongle-settings-telemetry-title = Телеметрия в реальном времени
dongle-settings-telemetry-select_trackers = Выбрать трекеры
dongle-settings-telemetry-select_trackers-summary =
    { $total ->
    [one] { $count } из { $total } трекера
    [few] { $count } из { $total } трекеров
    [many] { $count } из { $total } трекеров
    *[other] { $count } из { $total } трекеров
    }
dongle-settings-telemetry-show_min_max = Мин/Макс
dongle-settings-telemetry-chart_rssi = RSSI · дБм
dongle-settings-telemetry-chart_loss = Потеря пакетов · %
dongle-settings-telemetry-chart_gaps = Пропуски пакетов · интервалы относительно TPS
dongle-settings-telemetry-footnote = События пропусков отмечают участки, где обновления пакетов задерживались относительно частоты TPS трекера. Более тёмные и широкие отметки указывают на большую длительность потерь.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Приостановить обновление
dongle-settings-telemetry-live-resume = Возобновить обновление

## Tracker part card info
tracker-part_card-unassigned = Не привязан

## Body assignment menu
body_assignment_menu = Где вы хотите расположить этот трекер?
body_assignment_menu-description = Выберите местоположение, куда вы хотите назначить этот трекер. В качестве альтернативы вы можете выбрать управление всеми трекерами сразу, а не по одному.
body_assignment_menu-manage_trackers = Настроить все трекеры

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Внимание:</b> Трекер шеи может быть смертельно опасен, если его затянуть слишком туго,
    ремешок трекера может нарушить кровообращение к вашей голове!
tracker_selection_menu-neck_warning-done = Я понимаю риски
tracker_selection_menu-neck_warning-cancel = Отмена

## Mounting menu
mounting_selection_menu = Где вы хотите расположить этот трекер?
mounting_selection_menu-close = Закрыть

## Sidebar settings
settings-advanced_section = Дополнительные настройки
settings-sidebar-profiles = Профили
settings-profiles-settings = Профили настроек
settings-profiles-settings-description = Ваша конфигурация: трекеры, выводы, сбросы, привязки клавиш и все прочие настройки. При переключении применяется сразу.
settings-profiles-user = Профили пользователя
settings-profiles-user-description = Человек, носящий трекеры: рост и пропорции тела.
settings-profiles-new_settings = Новый профиль
settings-profiles-new_user = Новый профиль
settings-profiles-default_name = Профиль { $n }
settings-profiles-start_from = Создать на основе
settings-profiles-start_from-defaults = По умолчанию
settings-profiles-start_from-copy = Копия { $name }
settings-profiles-name = Имя профиля
settings-profiles-create = Создать
settings-profiles-save = Сохранить
settings-profiles-cancel = Отмена
settings-profiles-rename = Переименовать
settings-profiles-duplicate = Дублировать
settings-profiles-delete = Удалить
settings-profiles-delete-active = Выберите другой профиль, чтобы удалить этот
settings-profiles-delete_action = Удалить
settings-profiles-delete_confirm = Удалить «{ $name }»? Это действие нельзя отменить.
settings-profiles-copy_name = { $name } копия
settings-profiles-error-invalid_kind = Не указан тип профиля.
settings-profiles-error-invalid_name = Имя может содержать только буквы, цифры, пробелы, - и _, длиной не более 64 символов.
settings-profiles-error-already_exists = Профиль с таким именем уже существует.
settings-profiles-error-not_found = Этот профиль больше не существует.
settings-profiles-error-is_active = Нельзя удалить выбранный профиль. Сначала выберите другой.
settings-sidebar-search = Поиск настроек и страниц
settings-sidebar-search-empty = Ничего не найдено
settings-sidebar-search-hint = Введите запрос для поиска по всем настройкам и страницам
settings-sidebar-search-navigate = Переход
settings-sidebar-search-open = Открыть
settings-sidebar-search-close = Закрыть
settings-search-section-page = Страница
settings-search-manual_proportions = Пропорции вручную
settings-sidebar-general = Общие
settings-sidebar-outputs = Выходы
settings-sidebar-routing = Маршрутизация костей
settings-sidebar-driver = SteamVR / Monado
settings-sidebar-resets = Сбросы
settings-sidebar-continuous_calibration = Непрерывная калибровка
settings-sidebar-tracking = Отслеживание
settings-sidebar-trackers = Трекеры
settings-sidebar-interface = Интерфейс
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap и VMC
settings-sidebar-utils = Утилиты
settings-sidebar-serial = Консоль
settings-sidebar-logs = Логи
settings-sidebar-appearance = Внешний вид
settings-sidebar-home = Главный экран
settings-sidebar-checklist = Чек-лист отслеживания
settings-sidebar-behavior = Поведение
settings-sidebar-firmware-tool = Инструмент Прошивки DIY
settings-sidebar-vrc_warnings = Предупреждения конфигурации VRChat
settings-sidebar-advanced = Продвинутые

## Bone routing settings
settings-routing = Маршрутизация костей
settings-routing-description = Выберите, что отправляет каждый выход.
    SteamVR/Monado, VRChat OSC и VMC могут получать разные наборы частей тела.
settings-routing-mode = Режим маршрутизации
settings-routing-automatic-label = Автоматическая маршрутизация
settings-routing-automatic-description = Отправляет каждую кость в оптимальный выход, чтобы ничего не дублировалось. Отключите, чтобы выбирать выходы для каждой кости вручную.
settings-routing-bone = Кость
settings-routing-cell-required = Обязательно для этого выхода
settings-routing-cell-unavailable = Выход недоступен на этой платформе
settings-routing-cell-duplicate = Кость маршрутизируется на несколько выходов, из-за чего в приложениях могут появляться дублирующиеся трекеры
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] маршрутизируется
    [few] маршрутизируются
    [many] маршрутизируются
    *[other] маршрутизируются
    } на несколько выходов ({ $outputs }), из-за чего в приложениях могут появляться дублирующиеся трекеры.
settings-routing-outputs = Выходы
settings-routing-bones = Кости
settings-routing-bones-description = Отключите автоматический режим, чтобы вручную выбрать кости для каждого выхода.
settings-routing-legend-sent = Отправляется
settings-routing-legend-not_sent = Поддерживается, не отправляется
settings-routing-legend-unsupported = Не поддерживается
settings-routing-legend-editable = Можно переключать
settings-routing-output-driver = SteamVR / Monado
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = Маршрутизировано { $routed } из { $accepts } костей
settings-routing-output-badge-sending = Отправка
settings-routing-output-sending-description = Подключён и получает данные костей.
settings-routing-output-badge-stopped = Не запущен
settings-routing-output-stopped-description = Драйвер SteamVR или Monado не подключён.
settings-routing-output-badge-idle = Ожидание
settings-routing-output-idle-description = Включён, но удалённая конечная точка не найдена.
settings-routing-output-badge-off = Отключено
settings-routing-output-off-description = Отключён в настройках.
settings-routing-output-badge-empty = Ничего не маршрутизировано
settings-routing-output-empty-description = Включён, но к нему не маршрутизирована ни одна кость.
settings-routing-output-badge-unavailable = Недоступно
settings-routing-output-unavailable-description = Этот выход недоступен на данной платформе.
settings-routing-group-spine = Позвоночник и торс
settings-routing-group-legs = Ноги
settings-routing-group-arms = Руки
settings-routing-group-fingers = Пальцы рук
settings-routing-row-left_fingers = Пальцы левой руки
settings-routing-row-right_fingers = Пальцы правой руки
settings-routing-group-toes = Пальцы ног
settings-routing-row-left_toes = Пальцы левой ноги
settings-routing-row-right_toes = Пальцы правой ноги
settings-routing-hands-warning = Если подключён совместимый контроллер, { -app-name } передаёт данные об отслеживаемых суставах пальцев. Если контроллера нет, его место занимает виртуальная кисть.
settings-routing-hands-question = Передавать данные этой кисти в SteamVR?
settings-routing-hands-warning-cancel = Отмена
settings-routing-hands-warning-done = Маршрутизировать руки
settings-routing-skeletal_hands = Чтобы отслеживать пальцы, включите передачу данных кисти в SteamVR. Совместимые контроллеры сохраняют функции управления и передают данные о суставах, которые не отслеживаются.
settings-routing-legs-foot_merge_note = Для выводов виртуальных трекеров трекеры голени и ступни объединяются в один трекер ступни на каждую ногу, поэтому виртуальных трекеров может выводиться меньше, чем надето на вас. VMC по-прежнему отправляет кости голени и ступни раздельно.
settings-routing-virtual_hand_suppressed-note = При резервном отслеживании контроллера пальцы по-прежнему отслеживаются. Без контроллера для виртуальной кисти нужны IMU на запястье и датчик на пальце той же руки.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado
settings-driver-description = Настройки драйвера SlimeVR, используемого как в SteamVR, так и в Monado.
settings-driver-output_group = Выход
settings-driver-data_group = Отправляемые данные
settings-driver-enable = Включить
settings-driver-enable-description = Отправлять трекеры в SteamVR или Monado и получать трекеры от них через драйвер SlimeVR. Если отключено, они вообще не смогут подключиться к { -app-name }.
settings-driver-status-title = Статус
settings-driver-status-connection = Подключение драйвера
settings-driver-status-badge-connected = Подключено
settings-driver-status-badge-waiting = Ожидание
settings-driver-status-badge-disabled = Отключено
settings-driver-status-badge-unavailable = Недоступно
settings-driver-status-badge-not_sending = Не отправляется
settings-driver-status-connection-connected = Драйвер подключён и получает данные ваших трекеров.
settings-driver-status-connection-input_only = Вывод виртуальных трекеров отключён; приём данных шлема и контроллеров остаётся активным.
settings-driver-status-connection-no_trackers = Драйвер подключён, но виртуальные трекеры не отправляются.
settings-driver-status-connection-waiting = Ожидание подключения SteamVR или Monado через драйвер SlimeVR.
settings-driver-status-connection-disabled = Отключено, поэтому ничего не может подключиться.
settings-driver-status-connection-unavailable = На данной платформе этот выход отсутствует.
settings-driver-status-trackers = Виртуальные трекеры
settings-driver-status-trackers-count =
    { $count ->
    [one] { $count } виртуальный трекер
    [few] { $count } виртуальных трекера
    *[other] { $count } виртуальных трекеров
    }
settings-driver-status-trackers-off = Отправка трекеров в SteamVR отключена. Приём данных шлема и контроллеров остаётся активным.
settings-driver-status-trackers-empty-auto = Сейчас нет виртуальных трекеров для автоматической отправки. Проверьте назначение трекеров и раздел «Маршрутизация костей».
settings-driver-status-trackers-empty-manual = Сейчас виртуальные трекеры не отправляются. Проверьте выбранные кости в разделе «Маршрутизация костей» и настройки отслеживания рук.
settings-driver-foot_merge_note = Трекеры голени и ступни объединяются в один трекер ступни на каждую ногу, поэтому в SteamVR / Monado может отображаться меньше трекеров, чем надето на вас.
settings-driver-bones = Отправляемые кости
settings-driver-bones-description = Какие кости отправляет этот выход, настраивается в разделе «Маршрутизация костей».
settings-driver-bones-link = Открыть маршрутизацию костей
settings-driver-velocity = Отправлять скорость
settings-driver-velocity-description = Отправлять в драйвер данные линейной и угловой скорости. Позволяет SteamVR/Monado прогнозировать позы трекеров и обеспечивает совместимость с приложениями, которым нужны эти данные.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Резервное отслеживание контроллеров
settings-driver-controller_fallback-description = Управляет контроллерами SteamVR с помощью откалиброванных IMU-трекеров руки и кисти при потере или расхождении оптического отслеживания контроллера. Требуется встроенный драйвер OpenVR { -app-name }.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Включить резервное отслеживание контроллеров
settings-driver-controller_fallback-enable-description = Требуются откалиброванные IMU-трекеры плеча, предплечья и кисти на каждой поддерживаемой руке, а также 6DoF-шлем. Выполните полный сброс, удерживая отслеживаемые контроллеры, чтобы привязать жёсткое смещение.
settings-driver-controller_fallback-deadzone = Мёртвая зона позы
settings-driver-controller_fallback-deadzone-description = Порог расстояния между позицией по IMU и позицией контроллера, после превышения которого активируется резервное управление.
settings-driver-controller_fallback-interpolation = Плавная передача управления
settings-driver-controller_fallback-interpolation-description = Плавно смешивает позицию и вращение контроллера при входе в резервный режим и выходе из него в пределах диапазона интерполяции.
settings-driver-controller_fallback-interpolation_range = Диапазон интерполяции
settings-driver-controller_fallback-interpolation_range-description = Максимальное расстояние, на котором применяется плавное смешивание при передаче. Скачки больше этого значения переключаются мгновенно.
steamvr-fingers-reconnect-left = Чтобы включить отслеживание пальцев, выключите и снова включите левый контроллер.
steamvr-fingers-reconnect-right = Чтобы включить отслеживание пальцев, выключите и снова включите правый контроллер.
steamvr-fingers-reconnect-both = Чтобы включить отслеживание пальцев, выключите и снова включите оба контроллера.
settings-driver-controller_fallback-left_hand = Левый контроллер
settings-driver-controller_fallback-right_hand = Правый контроллер
settings-driver-controller_fallback-virtual_hand_suppressed = Виртуальный трекер запястья приостановлен, чтобы не дублировать позы. Отслеживание пальцев доступно.
settings-driver-controller_fallback-hook-peer_unsupported = Подключённый драйвер не поддерживает расширения резервного отслеживания контроллеров. Переключитесь на встроенный драйвер OpenVR { -app-name }.
settings-driver-controller_fallback-hook-runtime_unsupported = Перехват позы контроллера не поддерживается на архитектуре этой платформы.
settings-driver-controller_fallback-hook-install_failed = Не удалось установить перехватчик позы контроллера SteamVR в текущем сеансе.
settings-driver-controller_fallback-state-unavailable = Недоступно
settings-driver-controller_fallback-state-checking = Проверка
settings-driver-controller_fallback-state-needs_full_reset = Требуется полный сброс
settings-driver-controller_fallback-state-pairing = Сопряжение
settings-driver-controller_fallback-state-armed = Наготове
settings-driver-controller_fallback-state-overriding = Резерв активен
settings-driver-controller_fallback-state-recovering = Возврат управления
settings-driver-controller_fallback-state-suspended = Приостановлено
settings-driver-controller_fallback-state_desc-unavailable = Резервное отслеживание для этой руки неактивно.
settings-driver-controller_fallback-state_desc-checking = Проверка соответствия системы координат контроллера данным SteamVR перед постановкой в ожидание.
settings-driver-controller_fallback-state_desc-needs_full_reset = Выполните полный сброс, удерживая отслеживаемый контроллер, чтобы привязать смещение.
settings-driver-controller_fallback-state_desc-pairing = Удерживайте руку неподвижно в течение короткого времени, чтобы зафиксировать смещение контроллера относительно кисти.
settings-driver-controller_fallback-state_desc-armed = Отслеживание оптического трекинга контроллера; готов к перехвату при потере сигнала.
settings-driver-controller_fallback-state_desc-overriding = Поза контроллера задаётся с помощью IMU-трекеров руки и кисти.
settings-driver-controller_fallback-state_desc-recovering = Плавный возврат к нативному отслеживанию контроллера.
settings-driver-controller_fallback-state_desc-suspended = Временно приостановлено, пока отслеживание на паузе или данные IMU устарели.
settings-driver-controller_fallback-availability-missing_hand_imu = Назначьте физический IMU-трекер на эту кисть.
settings-driver-controller_fallback-availability-missing_arm_imu = Назначьте физические IMU-трекеры плеча и предплечья с этой стороны.
settings-driver-controller_fallback-availability-needs_imu_calibration = Сначала выполните полный сброс для калибровки IMU руки и кисти.
settings-driver-controller_fallback-availability-source_unavailable = Один или несколько IMU-трекеров руки или кисти не в сети или недоступны.
settings-driver-controller_fallback-availability-no_positional_head = Ожидание актуальных данных о положении 6DoF-шлема.
settings-driver-controller_fallback-availability-depends_on_controller = Цепочка руки зависит от контроллера SteamVR; назначьте физические IMU, чтобы избежать петли обратной связи.
settings-driver-controller_fallback-availability-paused = Отслеживание сейчас приостановлено.
settings-driver-controller_fallback-availability-reset_in_progress = Выполняется сброс.
settings-driver-controller_fallback-reason-tracking_lost = Нативное отслеживание контроллера потеряно; управление переключено на IMU.
settings-driver-controller_fallback-reason-stalled = Поток поз нативного контроллера завис; управление переключено на IMU.
settings-driver-controller_fallback-reason-diverged = Поза контроллера отклонилась за пределы мёртвой зоны; управление переключено на IMU.
settings-driver-controller_fallback-reason-awaiting_native_motion = Слегка подвигайте контроллером в зоне видимости, чтобы подтвердить восстановление оптического отслеживания.
settings-driver-controller_fallback-reason-native_model_disagreement = Нативный контроллер движется плавно, но его поза расходится с данными IMU; выполните полный сброс для перекалибровки.
settings-driver-controller_fallback-reason-transform_mismatch = Самопроверка координат контроллера не совпала с исходными позами SteamVR; перехват отключён в целях безопасности.
settings-driver-controller_fallback-reason-no_controller = Для этой руки не обнаружен подключённый контроллер SteamVR.
settings-driver-controller_fallback-reason-space_unknown = Ожидание преобразования координат игрового пространства стоя в SteamVR.
settings-driver-controller_fallback-reason-source_stale = Поток поз IMU руки/кисти устарел; управление возвращено нативному отслеживанию.
settings-driver-controller_fallback-reason-budget_exhausted = Время компенсации краткого перекрытия истекло. Ожидание восстановления отслеживания контроллера.
settings-driver-controller_fallback-mode-two_imu_armed = Датчики IMU на плече и предплечье готовы взять на себя отслеживание при кратком перекрытии.
settings-driver-controller_fallback-mode-two_imu_overriding = Пока контроллер скрыт, отслеживание временно ведут датчики IMU на плече и предплечье.

## Tracker mechanics
settings-general-mounting_method = Способ калибровки крепления
settings-general-mounting_method-pose_only = Используется только при калибровке крепления по позе.
settings-general-mounting_method-description = Какой способ калибровки крепления использовать для калибровки ориентации крепления ваших трекеров.
settings-general-tracker_mechanics-filtering = Фильтрация
settings-general-tracker_mechanics-filtering-smoothing-strength = Сила сглаживания
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Сглаживает движения. Установите 0, чтобы отключить.
settings-general-tracker_mechanics-filtering-prediction-strength = Сила прогнозирования
settings-general-tracker_mechanics-filtering-prediction-strength-description = Компенсирует задержку. Установите 0, чтобы отключить.
settings-general-fk_settings-reset_behaviour_group = Поведение при сбросе
settings-general-tracker_mechanics-yaw-reset-smooth-time = Время сглаживания сброса отклонения (0 сек. отключает сглаживание)
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Сглаживает поворот трекеров при сбросе рыскания (yaw). 0 с отключает сглаживание.
settings-general-tracker_mechanics-save_mounting_reset = Сохранить калибровку автоматического сброса крепления
settings-general-tracker_mechanics-save_mounting_reset-description = Сохраняет автоматические калибровки сброса крепления для трекеров между перезапусками. Полезно
    при ношении костюма, в котором трекеры не перемещаются между сессиями. <b>Не рекомендуется для обычных пользователей!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Автосброс курса лёжа
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Автоматически выравнивает горизонтальный курс по продольным осям головы и костей, когда вы лежите на спине или на боку.
    При сбросе на боку держите ноги прямыми, а подбородок — в нейтральном положении.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = На iPad с чипом серии M включите SlimeNRF в разделе «Настройки» → «Основные» → «Драйверы».
hid-forward-title = Удалённые приёмники
hid-forward-description = Принимайте или передавайте USB-приёмники SlimeNRF по сети.
hid-forward-host = Приём
hid-forward-relay = Передача
hid-forward-host-help = Используйте приёмники, подключённые к другому устройству. Запустите приём и свяжите устройства.
hid-forward-relay-help = Передавайте данные USB-приёмников на доверенный хост. Он сможет управлять ими и обновлять их прошивку.
hid-forward-name = Имя устройства
hid-forward-port = Порт UDP
hid-forward-port-error = Укажите порт от 1 до 65535.
hid-forward-target = Адрес хоста или ссылка для сопряжения
hid-forward-search = Найти хосты
hid-forward-searching = Поиск хостов в сети…
hid-forward-verify = Сравните коды на обоих устройствах. Подтвердите сопряжение, только если коды совпадают.
hid-forward-match = Коды совпадают
hid-forward-reject = Отклонить
hid-forward-wait = Ожидание второго устройства…
hid-forward-link-help = Введите этот адрес вручную или отправьте одноразовую ссылку в личном сообщении. Новая ссылка отменяет предыдущую.
hid-forward-copy = Скопировать ссылку для сопряжения
hid-forward-cancel-link = Отозвать ссылку
hid-forward-trusted = Доверенные устройства
hid-forward-forget = Забыть «{ $name }»?
hid-forward-remote = Удалённый
hid-forward-network = Потери в сети { $loss }
hid-forward-radio = Потери по радио { $loss }
hid-forward-jitter = Джиттер { $time }
hid-forward-redundancy = Избыточность { $mode }
hid-forward-permission = Доступ к локальной сети
hid-forward-permission-help = Разрешите доступ, чтобы находить устройства и подключаться к хосту в вашей сети.
hid-forward-allow = Разрешить доступ
hid-forward-awake = Не выключать экран при передаче
hid-forward-awake-help = Wi-Fi с низкой задержкой работает только при включённом экране и открытом на переднем плане приложении.
hid-forward-active = Активные трекеры и передаваемые приёмники · { $count }
hid-forward-invalid-target = Введите верные адрес и порт хоста или ссылку для сопряжения.
hid-forward-denied = Запрос на сопряжение отклонён или истёк. Начните заново на обоих устройствах.
hid-forward-pin-changed = Идентификатор хоста изменился. Проверьте устройство, прежде чем удалять сохранённый идентификатор.
hid-forward-interfaces = Доступные интерфейсы
hid-forward-redundancy-mode = Избыточность данных движения
hid-forward-redundancy-mode-help = В автоматическом режиме копии пакетов включаются только при обнаружении потерь в сети. Задайте фиксированный уровень для нестабильного Wi-Fi или тестирования.
hid-forward-redundancy-auto = Авто
hid-forward-redundancy-off = Выкл.
hid-forward-redundancy-copy1 = Принудительно Copy-1
hid-forward-redundancy-copy2 = Принудительно Copy-2
hid-forward-battery = Работа от батареи в фоне
hid-forward-battery-restricted = Оптимизировано
hid-forward-battery-unrestricted = Без ограничений
hid-forward-battery-restricted-help = Оптимизация батареи может приостанавливать или разрывать пересылку при выключении экрана. Разрешите фоновую работу без ограничений для стабильной работы с выключенным экраном.
hid-forward-battery-unrestricted-help = Фоновая работа без ограничений включена. Некоторые устройства всё равно могут ограничивать задержку Wi-Fi или питание USB при выключенном экране.
hid-forward-battery-allow = Разрешить без ограничений
hid-forward-service-inactive = Служба отслеживания Android на переднем плане не запущена. Откройте приложение заново или разрешите уведомления и работу в фоне в настройках системы.
settings-general-tracker_mechanics-magnetometer_group = Магнитометр · Wi-Fi-трекеры
settings-general-tracker_mechanics-connection_group = Подключение
settings-general-tracker_mechanics-use_mag_on_all_trackers = Использовать магнитометр на всех IMU трекерах, которые его поддерживают
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Использует магнитометр на всех трекерах с совместимой прошивкой, уменьшая дрейф в стабильной магнитной среде.
    Можно отключить для отдельного трекера в его настройках. <b>Пожалуйста, не выключайте трекеры во время переключения этого параметра!</b>
settings-general-tracker_mechanics-trackers_over_usb = Трекеры по USB
settings-general-tracker_mechanics-trackers_over_usb-description = Включает получение данных HID-трекеров по USB. Убедитесь, что на подключённых трекерах включено <b>подключение по HID</b>!
settings-general-tracker_mechanics-timeout_delay = Задержка тайм-аута
settings-general-tracker_mechanics-timeout_delay-description = Через какое время трекер будет помечен как «{ tracker-status-disconnected }» при потере соединения.
settings-continuous_calibration-description = Каждый 6-осевой трекер сам корректирует дрейф курса (yaw) в покое. Во время движения калибровка использует движения суставов и перемещение торса. При быстрых поворотах и ударах коррекция ног приостанавливается. Трекеры с магнитометром или оптическим ориентиром сохраняют собственный курс.
settings-continuous_calibration-enabled-label = Включить непрерывную калибровку
settings-continuous_calibration-enabled-label-description = Включает или отключает автоматическую стабилизацию дрейфа курса у всех 6-осевых IMU-трекеров без опорного направления. При отключении накопленные поправки курса удаляются.
settings-continuous_calibration-status_group = Статус
settings-continuous_calibration-status-correction = Коррекция
settings-continuous_calibration-status-position = Текущее распознанное положение
settings-continuous_calibration-position-unknown = Не распознано
settings-continuous_calibration-position-standing = Стоя
settings-continuous_calibration-position-sitting = Сидя
settings-continuous_calibration-position-flat = На полу
settings-continuous_calibration-position-kneeling = На коленях
settings-continuous_calibration-trackers-missing = Нет трекера для: { $parts }.
settings-continuous_calibration-status-badge-disabled = Отключено
settings-continuous_calibration-status-badge-correcting = Активна
settings-continuous_calibration-status-badge-not_correcting = Не корректируется
settings-continuous_calibration-status-text-disabled = Включите непрерывную калибровку для автоматической стабилизации дрейфа курса 6-осевых IMU-трекеров.
settings-continuous_calibration-status-text-correcting = Если движение затрудняет измерение дрейфа, калибровка сохраняет последнюю поправку.
settings-continuous_calibration-trackers_group = Активные трекеры
settings-continuous_calibration-tracker-tracking = Отслеживание
settings-continuous_calibration-tracker-bypass-mag = Магнитометр
settings-continuous_calibration-tracker-bypass-ref = Оптический ориентир
settings-continuous_calibration-tracker-none = Назначенные трекеры пока не подключены.
settings-continuous_calibration-tracker-sigma = Неопределённость ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Крепление ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = В этой позе движущиеся трекеры не корректируются.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Готово
settings-continuous_calibration-status-badge-pose-not_recorded = Не записано
settings-continuous_calibration-status-badge-pose-disabled = Отключено
settings-continuous_calibration-status-badge-pose-unknown = Не распознано
settings-continuous_calibration-status-pose-ready = Движущиеся трекеры можно корректировать с помощью этой позы.
settings-continuous_calibration-status-pose-not_recorded = Запишите эту позу, чтобы движущиеся трекеры могли корректироваться в ней.
settings-continuous_calibration-status-pose-disabled = Эта поза отключена, поэтому движущиеся трекеры в ней не корректируются.
settings-continuous_calibration-status-pose-unknown = Ваше положение не соответствует ни одной позе, поэтому движущиеся трекеры не корректируются.
settings-continuous_calibration-status-largest_correction = Наибольшая коррекция
settings-continuous_calibration-status-largest_correction-part = { $part }, с момента последнего сброса.
settings-continuous_calibration-status-largest_correction-none = С момента последнего сброса ни один трекер не корректировался.
settings-continuous_calibration-status-largest_correction-off = При выключенной непрерывной калибровке коррекция не выполняется.
settings-continuous_calibration-poses_group = Расслабленные позы
settings-continuous_calibration-poses_group-description = Для сохранения выравнивания нужно знать, как располагаются ваши ноги в каждой позе, в которой вы играете. Запишите те, которыми пользуетесь. Используются только ноги и торс; руки и кисти могут находиться где угодно.
settings-continuous_calibration-pose-standing = Стоя
settings-continuous_calibration-pose-standing-description = Встаньте свободно, поставив ноги в естественное положение.
settings-continuous_calibration-pose-sitting = Сидя на стуле
settings-continuous_calibration-pose-sitting-description = Сядьте свободно на стул так, чтобы стопы касались пола.
settings-continuous_calibration-pose-flat = Сидя на полу или лёжа на спине
settings-continuous_calibration-pose-flat-description = Сядьте свободно на пол, вытянув ноги перед собой.
settings-continuous_calibration-badge-recorded = Записано
settings-continuous_calibration-badge-not_recorded = Не записано
settings-continuous_calibration-badge-default = По умолчанию
settings-continuous_calibration-record = Записать
settings-continuous_calibration-record_again = Записать снова
settings-continuous_calibration-toggle-record_first = Сначала запишите эту позу
settings-continuous_calibration-debug-label = Отладка
settings-continuous_calibration-debug-description = При сообщении о проблемах с непрерывной калибровкой приложите настройки.
settings-continuous_calibration-debug-copy-label = Копирование настроек в буфер обмена
settings-continuous_calibration-debug-copy-short = Копировать

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = Отмена
settings-continuous_calibration-recorder-step-trackers = Трекеры
settings-continuous_calibration-recorder-step-full_reset = Полный сброс
settings-continuous_calibration-recorder-step-mounting = Калибровка крепления
settings-continuous_calibration-recorder-step-feet_mounting = Калибровка стоп
settings-continuous_calibration-recorder-step-record = Запись позы
settings-continuous_calibration-recorder-trackers-intro = Для сохранения выравнивания нужен трекер на груди, поясе или тазе, а также на обоих бёдрах и обеих лодыжках.
settings-continuous_calibration-recorder-trackers-assign = Назначить трекеры
settings-continuous_calibration-recorder-full_reset-intro = Позы измеряются по откалиброванным трекерам, поэтому сначала нужно выполнить полный сброс.
settings-continuous_calibration-recorder-mounting-intro = Направление ног определяется по креплению трекеров, поэтому сначала их нужно откалибровать.
settings-continuous_calibration-recorder-feet_mounting-intro = Углы стоп определяются по креплению трекеров стоп, и для стоп нужна отдельная калибровка.
settings-continuous_calibration-recorder-arms = Руки и кисти могут находиться где угодно.
settings-continuous_calibration-recorder-record-step-0 = 1. Нажмите «Начать», затем примите нужную позу.
settings-continuous_calibration-recorder-record-step-1 = 2. Не двигайтесь. Поза сохранится, как только все трекеры перестанут двигаться.
settings-continuous_calibration-recorder-start = Начать
settings-continuous_calibration-recorder-start_over = Начать заново
settings-continuous_calibration-recorder-try_again = Попробовать снова
settings-continuous_calibration-recorder-redo_preparation = Повторить подготовку
settings-continuous_calibration-recorder-live-hold = Удерживайте позу и не двигайте трекерами.
settings-continuous_calibration-recorder-live-wrong_pose = Неправильная поза.
settings-continuous_calibration-recorder-live-detected = Обнаружено: { $position }.
settings-continuous_calibration-recorder-live-not_still = Некоторые трекеры не оставались неподвижными.
settings-continuous_calibration-recorder-live-missing = Некоторые трекеры отсутствуют.
settings-continuous_calibration-recorder-live-not_calibrated = Сначала необходимо выполнить сброс трекеров.
settings-continuous_calibration-recorder-part-upper_body = Верхняя часть тела
settings-continuous_calibration-recorder-state-still = Неподвижен
settings-continuous_calibration-recorder-state-moving = Движется

## Keybinds Page
settings-keybinds-description = Настройка горячих клавиш для различных действий
keybind_config-keybind_name = Горячая клавиша
keybind_config-keybind_value = Комбинация
keybind_config-keybind_delay = Задержка (секунды)
settings-keybinds_full-reset = Полный сброс
settings-keybinds_yaw-reset = Сброс рыскания
settings-keybinds_mounting-reset = Сброс крепления
settings-keybinds_feet-mounting-reset = Сброс крепления стоп
settings-keybinds_pause-tracking = Приостановить отслеживание
settings-keybinds_reset-all-button = Сбросить всё
settings-keybinds-system-managed-description = Ваша среда рабочего стола самостоятельно управляет глобальными горячими клавишами, поэтому их нужно изменять в настройках системы.
settings-keybinds-open-system-settings-button = Открыть настройки системы
settings-keybinds-system-managed-hint = Задаётся в настройках системы
settings-keybinds-unsupported-description = Глобальные горячие клавиши не поддерживаются на этой платформе.
settings-sidebar-keybinds = Горячие клавиши
settings-keybinds-recorder-modal-title = Назначить горячую клавишу для
settings-keybinds-recorder-modal-unbind-button = Отвязать
settings-keybinds-recorder-modal-done-button = Выполнено
settings-keybinds-recorder-modal-cancel-button = Отмена
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = Уже используется для «{ $name }»
settings-keybinds-click-to-record = Нажмите, чтобы записать горячую клавишу
settings-keybinds-change-shortcut = Нажмите, чтобы изменить горячую клавишу
settings-keybinds-reset-single = Сбросить горячую клавишу по умолчанию
settings-reset-single = Сбросить этот параметр по умолчанию
settings-keybinds-recorder-hint-recording = Зажмите нужные клавиши, затем отпустите их
settings-keybinds-error-unsupported-key = Эту клавишу нельзя использовать в комбинации
settings-keybinds-error-add-modifier = Удерживайте Ctrl, Alt или Super вместе с этой клавишей

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Привязка к полу

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Коррекция скольжения
settings-general-fk_settings-leg_tweak-toe_snap = Коррекция пальцев ног
settings-general-fk_settings-leg_tweak-foot_plant = Коррекция стоп
settings-general-fk_settings-leg_tweak-skating_correction-amount = Сила коррекции скольжения
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Более высокое значение усиливает коррекцию, но может снизить точность при некоторых движениях.
settings-general-fk_settings-leg_tweak-skating_correction-description = Корректирует скольжение стоп, но может снижать точность при некоторых движениях.
settings-general-fk_settings-leg_tweak-floor_clip-description = Предотвращает проваливание стоп сквозь пол, приподнимая их, когда это происходит.
settings-general-fk_settings-leg_tweak-toe_snap-description = Если трекеры стоп не используются, угадывает поворот стоп при подъёме на носки.
settings-general-fk_settings-leg_tweak-foot_plant-description = Если трекеры стоп не используются, удерживает стопы параллельно полу, когда они его касаются.
settings-general-fk_settings-leg_fk = Отслеживание ног
settings-general-fk_settings-knee_separation = Угол разведения коленей
settings-general-fk_settings-knee_separation-description = Положительные значения разводят колени, отрицательные сводят их. Угол задаётся для каждого бедра.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Принудительная калибровка крепления стоп
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Принудительно выполнять калибровку крепления стоп во время калибровки крепления тела.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Угол разворота стоп при калибровке по позе
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Предполагаемый угол разворота стоп наружу во время калибровки ориентации крепления по позе. По умолчанию 0 градусов.
settings-general-fk_settings-constraints_group = Ограничения
settings-general-fk_settings-enforce_joint_constraints = Ограничения скелета
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Предотвращает вращение суставов за пределы их возможностей
settings-general-fk_settings-position_group = Отслеживание позиции
settings-general-fk_settings-ik = Данные о позиции
settings-general-fk_settings-ik-use_position-description = Использовать данные о позиции от трекеров, которые их передают, для расчёта IK. После включения обязательно выполните полный сброс и повторно откалибруйтесь в игре.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = Сброс ориентации HMD
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Сбрасывать вертикальный поворот VR-шлема при выполнении полного сброса. Полезно, если шлем надет на лоб для VTubing или захвата движений (mocap). Не включайте для обычной игры в VR.
settings-general-fk_settings-arms_mounting_reset_mode = Режим сброса крепления рук
settings-general-fk_settings-arms_mounting_reset_mode-description = Выберите позу рук, ожидаемую при сбросе крепления.
settings-general-fk_settings-arms_mounting_reset_mode-back = Назад
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Плечи отведены назад, предплечья направлены вперёд. Рекомендуется для VR.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T-поза
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Руки подняты в стороны.
settings-general-fk_settings-arms_mounting_reset_mode-forward = Вперёд
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Руки вытянуты вперёд. Рекомендуется для VTubing.
settings-general-fk_settings-skeleton_settings-ratios = Соотношения скелета
settings-general-fk_settings-skeleton_settings-ratios-description = Настройка поведения скелета. После изменения этих параметров может потребоваться заново настроить пропорции.
settings-general-fk_settings-skeleton_settings-spine_curvature = Изгиб позвоночника
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Насколько сильно изгибается позвоночник при наклоне вместо того, чтобы оставаться прямым. Меньшее значение даёт более жёсткие движения, большее — более гибкие.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Оценка недостающих трекеров позвоночника сверху вниз
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = При отсутствии трекеров позвоночника определяет, насколько сильно опираться на нижние трекеры вместо верхних. Меньшее значение улучшает изоляцию бёдер, большее — повышает стабильность в положении лёжа.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Интерполяция скручивания бёдер по голеням
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Насколько сильно поворот бёдер следует за голенями. Используйте меньшее значение для захвата движений и большее — для VR.
settings-general-fk_settings-knee_alignment = Компенсация наклона голени
settings-general-fk_settings-knee_alignment-description = Компенсирует вальгусное или варусное отклонение голени отдельно для положения стоя и сгиба коленей на 90°. Положительные значения отклоняют лодыжки наружу, отрицательные — внутрь.
settings-general-fk_settings-knee_alignment-standing_left = Левая голень (стоя)
settings-general-fk_settings-knee_alignment-standing_left-description = Смещение наклона левой голени наружу (+) или внутрь (-) в положении стоя прямо.
settings-general-fk_settings-knee_alignment-standing_right = Правая голень (стоя)
settings-general-fk_settings-knee_alignment-standing_right-description = Смещение наклона правой голени наружу (+) или внутрь (-) в положении стоя прямо.
settings-general-fk_settings-knee_alignment-bent_left = Левая голень (сгиб 90°)
settings-general-fk_settings-knee_alignment-bent_left-description = Наклон левой голени наружу (+) или внутрь (-) при сгибе колена на 90° (например, сидя).
settings-general-fk_settings-knee_alignment-bent_right = Правая голень (сгиб 90°)
settings-general-fk_settings-knee_alignment-bent_right-description = Наклон правой голени наружу (+) или внутрь (-) при сгибе колена на 90° (например, сидя).
settings-general-fk_settings-self_localization-title = Режим Mocap
settings-general-fk_settings-self_localization-description = Оценивает перемещение тела, когда положение головы неизвестно. Измеренное положение головы имеет приоритет. Для BVH и VMC этот режим необязателен.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Действия трекеров
settings-general-gesture_control-description = Позволяет запускать сброс настроек нажатием на трекер. Трекер, расположенный выше всего на вашем торсе, используется для быстрого сброса, трекер, расположенный выше всего на вашей левой ноге, используется для сброса, а трекер, расположенный выше всего на вашей правой ноге, используется для сброса установок. Нажатия должны происходить в течение 0.3 секунд, умноженное на количество нажатий для регистрации нажатия.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] { $amount } нажатие
    [few] { $amount } нажатия
    [many] { $amount } нажатий
    *[other] { $amount } нажатий
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 трекер
    [few] { $amount } трекера
    [many] { $amount } трекеров
    *[other] { $amount } трекеров
    }
settings-general-gesture_control-BUTTON = Кнопка
settings-general-gesture_control-TAP = Постукивание
settings-general-gesture_control-BOTH = Оба
settings-general-gesture_control-column-action = Действие
settings-general-gesture_control-column-tracker = Трекер
settings-general-gesture_control-column-method = Способ
settings-general-gesture_control-column-taps = Постукивания
settings-general-gesture_control-column-delay = Задержка
settings-general-gesture_control-yawReset-name = Сброс рыскания
settings-general-gesture_control-fullReset-name = Полный сброс
settings-general-gesture_control-mountingReset-name = Калибровка крепления

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Трекеры выше порога постукиваний
settings-general-gesture_control-numberTrackersOverThreshold-description = Увеличьте это значение, если распознавание постукиваний не срабатывает. Не ставьте больше необходимого, чтобы избежать ложных срабатываний.

## Appearance settings
settings-interface-appearance = Внешний вид
settings-interface-appearance-text_group = Текст
settings-interface-appearance-language_group = Язык
settings-utils-advanced-developer_group = Разработчик
settings-general-interface-dev_mode = Режим разработчика
settings-general-interface-dev_mode-description = Этот режим может быть полезен, если вам нужны подробные данные или для взаимодействия с подключенными трекерами на более продвинутом уровне.
settings-general-interface-theme = Варианты оформления
settings-general-interface-theme-description = Цвета, используемые во всём интерфейсе.
settings-general-interface-lang = Выбрать язык
settings-general-interface-lang-description = Измените язык по умолчанию, который вы хотите использовать.
settings-general-interface-lang-placeholder = Выберите язык для использования

# Keep the font name untranslated
settings-interface-appearance-font = Шрифт GUI
settings-interface-appearance-font-description = Это изменяет шрифт, используемый интерфейсом.
settings-interface-appearance-font-placeholder = Шрифт по умолчанию
settings-interface-appearance-font-os_font = Шрифт ОС
settings-interface-appearance-font-dangofbt_font = Шрифт по умолчанию
settings-interface-appearance-font_size = Масштабирование шрифта
settings-interface-appearance-font_size-description = Это влияет на размер шрифта всего интерфейса, за исключением этой панели настроек.

## Notification settings
settings-general-interface-feedback_sound = Звук уведомления
settings-general-interface-feedback_sound-description = Эта опция будет воспроизводить звук при срабатывании сброса.
settings-general-interface-feedback_sound-volume = Громкость звука уведомления
settings-general-interface-feedback_sound-volume-description = Громкость звука сброса.
settings-general-interface-connected_trackers_warning = Предупреждение о подключенных трекерах
settings-general-interface-connected_trackers_warning-description = Эта опция будет показывать предупреждение каждый раз, когда вы пытаетесь выйти из { -app-name } с одним или несколькими подключенными трекерами. Он напомнит вам о необходимости выключить трекеры, когда вы закончите, чтобы продлить срок службы батареи.

## Behavior settings
settings-interface-behavior = Поведение
settings-interface-notifications = Уведомления
settings-interface-behavior-desktop_group = Рабочий стол
settings-interface-behavior-input_group = Ввод
settings-interface-behavior-privacy_group = Конфиденциальность
settings-general-interface-use_tray = Свернуть в системный трей
settings-general-interface-use_tray-description = Позволяет закрыть окно, не закрывая сервер { -app-name }, так что вы можете продолжать использовать его, не беспокоясь о графическом интерфейсе.
settings-general-interface-discord_presence = Поделиться активностью в Discord
settings-general-interface-discord_presence-description = Сообщает вашему приложению Discord, что вы используете { -app-name }, вместе с количеством IMU трекеров, которые вы используете.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] Использует { -app-name }
    [one] Использует { $amount } трекер
    [few] Использует { $amount } трекера
    [many] Использует { $amount } трекеров
    *[other] Использует { $amount } трекеров
    }
settings-interface-behavior-error_tracking = Сбор ошибок через Sentry.io
settings-interface-behavior-error_tracking-label = Отправлять ошибки разработчикам
settings-interface-behavior-error_tracking-summary = Отправляйте отчёты об ошибках и диагностические данные, чтобы можно было находить и исправлять неполадки.
settings-interface-behavior-error_tracking-unconfigured = Сервер для приёма отчётов об ошибках не настроен. Отчёты не отправляются ни в SlimeVR, ни на внешние серверы.
settings-interface-behavior-error_tracking-no_personal_data = <b>Мы не собираем личную информацию</b>, такую как ваш IP-адрес или учётные данные беспроводной сети. { -app-name } ценит вашу конфиденциальность!
settings-interface-behavior-error_tracking-collects = Чтобы обеспечить наилучший опыт использования, мы собираем:
settings-interface-behavior-error_tracking-collects-errors = Отчёты об ошибках и показатели производительности
settings-interface-behavior-error_tracking-collects-system = Сведения об операционной системе и оборудовании трекеров
settings-interface-behavior-error_tracking-collects-recordings = Записи интерфейса { -app-name } (текстовые поля скрыты)
settings-interface-behavior-error_tracking-collects-usage = Какие функции вы используете
settings-interface-behavior-error_tracking-collects-proportions = Ваши пропорции тела, чтобы помочь нам улучшить автоматический подбор пропорций
settings-interface-behavior-error_tracking-footer = Эти данные привязаны к случайному идентификатору, а не к вашей личности, и помогают нам выявлять ошибки и проблемы в { -app-name }. Сбор осуществляется через Sentry.io.
settings-interface-behavior-error_tracking-details = Что мы собираем
settings-interface-behavior-bvh_directory = Папка для сохранения записей BVH
settings-interface-behavior-bvh_directory-description = Оставьте поле пустым, чтобы каждый раз выбирать файл. Изменения вступят в силу со следующей записи.
settings-interface-behavior-bvh_directory-label = Папка для записей BVH
settings-interface-behavior-bvh_directory-browse = Выбрать папку…
settings-interface-behavior-bvh_directory-clear = Очистить
settings-interface-behavior-bvh_directory-placeholder = Спрашивать место сохранения каждый раз
settings-interface-behavior-skeleton_mesh = Стиль предпросмотра скелета
settings-interface-behavior-skeleton_mesh-description = Отрисовывать предпросмотр тела объёмными 3D-фигурами вместо простых линий. Отключите на слабых устройствах.
settings-interface-behavior-skeleton_mesh-label = Использовать 3D-фигуры
settings-interface-behavior-skeleton_mesh-lines = Линии
settings-interface-behavior-skeleton_mesh-mesh = 3D-фигуры
settings-interface-behavior-controller_nav = Навигация с геймпада
settings-interface-behavior-controller_nav-description = Перемещайте фокус по интерфейсу с помощью геймпада (только пока он подключён): крестовина или левый стик переключают элементы, A подтверждает, B возвращает назад. Удерживание Ctrl или Alt со стрелками всегда перемещает фокус таким же образом.

## Serial settings
settings-serial = Консоль

# This cares about multilines
settings-serial-description = Это информационный канал для серийной связи.
    Может быть полезным для отладки прошивки или оборудования.
settings-serial-connection_lost = Соединение с последовательным портом потеряно. Повторное подключение...
settings-serial-busy = Порт занят обновлением прошивки, консоль возобновит работу после завершения
settings-serial-opening = Открытие последовательного порта...
settings-serial-open_failed = Не удалось открыть последовательный порт. Убедитесь, что он не занят другой программой и у вас есть права доступа к нему.
settings-serial-no_port = Последовательное устройство не выбрано
settings-serial-reboot = Перезагрузить
settings-serial-factory_reset = Полный сброс

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Предупреждение:</b> Это сбросит трекер к заводским настройкам.
    Это означает, что настройки Wi-Fi и калибровки <b>будут полностью утеряны!</b>
settings-serial-factory_reset-warning-ok = Я знаю, что я делаю
settings-serial-factory_reset-warning-cancel = Отмена
settings-serial-serial_select = Выбрать серийный порт
settings-serial-get_wifi_scan = Получить сканирование Wi-Fi
settings-serial-enter_pairing = Войти в режим сопряжения
settings-serial-exit_pairing = Выйти из режима сопряжения
settings-serial-calibrate = Калибровать
settings-serial-six_side_calibrate = 6-сторонняя калибровка
settings-serial-dfu = Войти в DFU
settings-serial-meow = Мяу!
settings-serial-save_logs = Сохранить в файл
settings-serial-send_command = Отправить
settings-serial-send_command-placeholder = Команда...
settings-serial-history = Command history
settings-serial-disconnect = Отключиться
settings-serial-connect = Подключиться
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Предупреждение:</b> Выполнение команд через последовательный порт может привести к потере данных или выходу трекеров из строя.
settings-serial-send_command-warning-ok = Я знаю, что я делаю
settings-serial-send_command-warning-cancel = Отмена
settings-serial-search = Поиск по выводу
settings-serial-commands = Команды
settings-serial-module = Модуль
settings-serial-module-all = Все модули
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
settings-logs = Логи
settings-logs-description = Следите за логами в реальном времени. Обращаясь за помощью, экспортируйте их и прикрепите файл .zip к сообщению.
settings-logs-tab-live = В реальном времени
settings-logs-tab-files = Файлы ({ $count })
settings-logs-copy = Копировать показанные строки
settings-logs-export_all = Экспортировать все логи (.zip)
settings-logs-export-title = Экспорт логов
settings-logs-export-all = Все файлы логов (.zip)
settings-logs-export-all-description = Все файлы логов для отчётов об ошибках
settings-logs-export-source = Только файлы { $source } (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Экспортировать { $count } выбранный файл (.zip)
    [few] Экспортировать { $count } выбранных файла (.zip)
    [many] Экспортировать { $count } выбранных файлов (.zip)
    *[other] Экспортировать { $count } выбранных файлов (.zip)
    }
settings-logs-sources = Источники
settings-logs-module = Модуль
settings-logs-module-all = Все модули
settings-logs-source-all = Все
settings-logs-source-dangofbt_server = Сервер
settings-logs-source-gui = Интерфейс
settings-logs-source-openvr_driver = Драйвер OpenVR
settings-logs-source-bindings_provider = Быстрые команды SteamVR
settings-logs-level = Уровень
settings-logs-level-debug = Отладка
settings-logs-level-info = Инфо
settings-logs-level-warn = Предупреждение
settings-logs-level-error = Ошибка
settings-logs-logger = Логгер
settings-logs-logger-all = Все
settings-logs-search = Поиск сообщений
settings-logs-filters = Фильтры
settings-logs-details-show = Показать подробности
settings-logs-details-hide = Скрыть подробности
settings-logs-new_lines =
    { $count ->
    [one] { $count } новая строка
    [few] { $count } новые строки
    [many] { $count } новых строк
    *[other] { $count } новых строк
    }
settings-logs-status-live = В реальном времени
settings-logs-status-paused = На паузе
settings-logs-status-file = Файл
settings-logs-lines =
    { $total ->
    [one] { $total } строка
    [few] { $total } строки
    [many] { $total } строк
    *[other] { $total } строк
    }
settings-logs-lines-filtered = { $shown } из { $total } строк
settings-logs-pause = Пауза
settings-logs-resume = Продолжить
settings-logs-clear = Очистить окно
settings-logs-open_folder = Открыть папку с логами
settings-logs-back = Назад к файлам
settings-logs-viewing = Просмотр { $name }
settings-logs-files-empty = Файлов логов пока нет.
settings-logs-files-current = текущий
settings-logs-files-part = Часть { $part }
settings-logs-files-count =
    { $count ->
    [one] { $count } файл
    [few] { $count } файла
    [many] { $count } файлов
    *[other] { $count } файлов
    }
settings-logs-files-view = Просмотр
settings-logs-files-save = Сохранить
settings-logs-order-oldest_first = Сначала старые
settings-logs-order-newest_first = Сначала новые
settings-logs-jump_latest = Перейти к последним

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = В меню действий VRChat выберите «OSC > Включено». Информацию об аватаре можно получать, даже если за отслеживание отвечает SteamVR.
settings-osc-vrchat-output_group = Выход
settings-osc-vrchat-network_group = Сеть
settings-osc-vrchat-enable = Трекеры OSC
settings-osc-vrchat-enable-description = Передаёт положение и ориентацию трекеров в VRChat по OSC. Включите эту опцию для автономной версии VRChat.
settings-osc-vrchat-avatar = Получать информацию об аватаре
settings-osc-vrchat-avatar-description = Высота шлема и расстояние между запястьями определяются по данным отслеживания, а не по скелету аватара.
settings-osc-vrchat-avatar-id = Идентификатор аватара
settings-osc-vrchat-eye-height = Высота глаз аватара (с учётом масштаба)
settings-osc-vrchat-headset-height = Высота шлема (в пространстве отслеживания)
settings-osc-vrchat-wrist-distance = Расстояние между запястьями
settings-osc-vrchat-wrist-hint = В настройках VRChat откройте раздел Tracking & IK и разрешите передачу данных отслеживания головы и запястий по OSC.
settings-osc-vrchat-waiting = Данные ещё не получены
settings-driver-tracker-output = Отправлять данные трекеров в SteamVR
settings-driver-tracker-output-description = Если отключить эту опцию, данные со шлема и контроллеров продолжат поступать.
settings-routing-dual-title = Два канала передачи данных трекеров
settings-routing-dual-auto = В автоматическом режиме приоритет у SteamVR. Если в ручном режиме отправлять данные об одной и той же части тела по обоим каналам, в VRChat могут появиться дубликаты трекеров.
settings-routing-dual-overlap = Оба канала настроены на передачу данных об одних и тех же частях тела. В VRChat могут появиться два набора трекеров.
settings-routing-only-driver = Использовать только SteamVR
settings-routing-only-osc = Использовать только OSC
settings-routing-keep-both = Оставить оба канала
settings-osc-vrchat-network = Порты сети
settings-osc-vrchat-network-port_in =
    .label = Порт Входа
    .placeholder = Порт Входа (по умолчанию: 9001)
settings-osc-vrchat-network-port_out =
    .label = Порт Выхода
    .placeholder = Порт Выхода (по умолчанию: 9000)
settings-osc-vrchat-network-address = Адрес сети
settings-osc-vrchat-network-address-description-v1 = Выберите, на какой адрес отправлять данные. Можно оставить нетронутым для VRChat.
settings-osc-vrchat-network-address-placeholder = IP-адрес VRChat

## VRChat OSC status
settings-osc-vrchat-status-title = Статус
settings-osc-vrchat-status-input = Вход
settings-osc-vrchat-status-tracking = Вращение
settings-osc-vrchat-status-output = Выход
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Не прослушивается
settings-osc-vrchat-status-input-listening = Прослушивание порта {$port}
settings-osc-vrchat-status-input-last-data = Последние данные от VRChat: {$elapsed}.
settings-osc-vrchat-status-input-no-data = Данные от VRChat ещё не получены.
settings-osc-vrchat-status-tracking-received = Последняя поза получена: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat подключён, но не отправляет данные отслеживания головы и запястий. Включите передачу данных отслеживания по OSC в настройках VRChat. <OscTrackingLink>Узнать, как включить.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = Ожидание подключения VRChat.
settings-osc-vrchat-status-output-idle = Нет цели
settings-osc-vrchat-status-output-waiting = Цель: {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = Отправка на {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-target = Цель: {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Последний отправленный кадр: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Кадры ещё не отправлялись.
settings-osc-vrchat-status-source-manual = вручную
settings-osc-vrchat-status-source-auto = автоопределение
settings-osc-vrchat-status-oscquery-disabled = OSCQuery отключён
settings-osc-vrchat-status-oscquery-advertising = Объявление на порту {$port}
settings-osc-vrchat-status-oscquery-searching = Клиенты VRChat пока не найдены.
settings-osc-vrchat-status-oscquery-manual = Используются заданные вручную настройки сети.
settings-osc-vrchat-status-oscquery-discovered-title = Найденные клиенты VRChat:
settings-osc-vrchat-status-oscquery-switch = Переключить
settings-osc-vrchat-status-oscquery-active = Активен
settings-osc-vrchat-status-network-mode = Режим сети
settings-osc-vrchat-status-network-mode-auto = Автоматический
settings-osc-vrchat-status-network-mode-manual = Ручной
settings-osc-vrchat-status-network-mode-manual_only = Используется только при ручном режиме сети.
settings-osc-vrchat-status-network-mode-description = Автоматический режим находит VRChat через OSCQuery. Ручной режим использует указанные адрес и порты.
settings-osc-vrchat-status-network-manual-description = Настройте локальный входной порт и целевой адрес VRChat OSC вручную.
settings-osc-vrchat-status-badge-idle = Ожидание
settings-osc-vrchat-status-badge-listening = Прослушивание
settings-osc-vrchat-status-badge-ready = Готово
settings-osc-vrchat-status-badge-found = Найден
settings-osc-vrchat-status-badge-searching = Поиск
settings-osc-vrchat-status-badge-disabled = Отключено
settings-osc-vrchat-status-badge-error = Ошибка
settings-osc-vrchat-status-badge-received = Получено
settings-osc-vrchat-status-badge-not-sent = Не отправлено
settings-osc-vrchat-status-badge-unknown = Неизвестно

## VMC OSC settings
settings-osc-vmc = Виртуальный захват движения (VMC)
settings-osc-vmc-description = Измените настройки, специфичные для протокола VMC (Virtual Motion Capture), чтобы отправлять данные о костях { -app-name } и получать данные о костях из других приложений.
settings-mocap-position_group = Положение тела в Mocap
settings-mocap-bvh_group = Запись BVH
settings-osc-vmc-output_group = Трансляция VMC
settings-osc-vmc-network_group = Сеть
settings-osc-vmc-enable = Включить VMC
settings-osc-vmc-enable-description = Переключить отправку и получение данных.
settings-osc-vmc-network = Сетевые порты
settings-osc-vmc-network-description = Установите порты для прослушивания и отправки данных через VMC
settings-osc-vmc-network-port_in =
    .label = Порт Вход
    .placeholder = Порт Вход (по умолчанию: 39540)
settings-osc-vmc-network-port_out =
    .label = Порт Выход
    .placeholder = Порт Выход (по умолчанию 39539)
settings-osc-vmc-network-address = Адрес сети
settings-osc-vmc-network-address-description = Выберите, на какой адрес отправлять данные через VMC
settings-osc-vmc-network-address-placeholder = IPv4-адрес
settings-osc-vmc-avatar_group = Аватар
settings-osc-vmc-vrm = VRM Модель
settings-osc-vmc-vrm-description = Загрузите модель VRM или GLB, чтобы использовать пропорции её скелета в VMC.
settings-osc-vmc-vrm-untitled_model = Модель без названия
settings-osc-vmc-vrm-file_select = Перетащите модель для использования, или <u>выбрать</u>
settings-osc-vmc-anchor_hip = Привязка к бедрам
settings-osc-vmc-anchor_hip-description = Фиксирует таз при трансляции сидя. Отключите эту настройку, чтобы таз двигался вместе с вами.
settings-osc-vmc-mirror_tracking = Отзеркалить отслеживание
settings-osc-vmc-mirror_tracking-description = Отзеркалить отслеживание горизонтально.
settings-osc-vmc-status-input = Вход
settings-osc-vmc-status-output = Выход
settings-osc-vmc-status-vrm = VRM-модель
settings-osc-vmc-status-input-idle = Не прослушивается
settings-osc-vmc-status-input-listening = Прослушивание порта {$port}
settings-osc-vmc-status-input-last-data = Последнее получение данных: {$elapsed}.
settings-osc-vmc-status-input-no-data = Данные ещё не получены.
settings-osc-vmc-status-output-idle = Нет получателя
settings-osc-vmc-status-output-waiting = Получатель {$address}:{$port}, кадры ещё не отправлялись
settings-osc-vmc-status-output-sending = Отправка на {$address}:{$port}
settings-osc-vmc-status-output-target = Получатель {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Последний отправленный кадр: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Кадры ещё не отправлялись.
settings-osc-vmc-status-vrm-none = Модель не загружена, используются расчётные смещения костей.
settings-osc-vmc-status-vrm-loaded = Модель загружена, используются её смещения костей.
settings-osc-vmc-status-title = Статус
settings-osc-vmc-status-badge-idle = Ожидание
settings-osc-vmc-status-badge-listening = Прослушивание
settings-osc-vmc-status-badge-ready = Готово
settings-osc-vmc-status-badge-disabled = Отключено
settings-osc-vmc-status-badge-error = Ошибка

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Входной и выходной порты не могут совпадать!
settings-osc-common-network-port_banned_error = Порт { $port } нельзя использовать!

## Advanced settings
settings-utils-advanced = Продвинутые
settings-utils-advanced-danger_zone = Опасная зона
settings-utils-advanced-danger_zone-description = Эти действия удалят ваши настройки и не могут быть отменены.
settings-utils-advanced-reset-gui = Сброс настроек графического интерфейса
settings-utils-advanced-reset-gui-description = Восстановить стандартные настройки интерфейса.
settings-utils-advanced-reset-gui-label = Сбросить графический интерфейс
settings-utils-advanced-reset-server = Сброс настроек отслеживания
settings-utils-advanced-reset-server-description = Переключиться на профили по умолчанию и восстановить стандартные настройки отслеживания.
settings-utils-advanced-reset-server-label = Сбросить отслеживание
settings-utils-advanced-reset-all = Сбросить все настройки
settings-utils-advanced-reset-all-description = Восстановить настройки интерфейса по умолчанию и переключиться на стандартные профили со стандартными настройками отслеживания.
settings-utils-advanced-reset-all-label = Сбросить всё
settings-utils-advanced-reset_warning = <b>Внимание:</b> Это сбросит { $type ->
    [gui] настройки интерфейса
    [server] настройки отслеживания
    *[all] все настройки
    } к значениям по умолчанию.{ $type ->
    [gui] {""}
    *[other] {" "}Вы будете переключены обратно на стандартные настройки и профили пользователя.
    }
    Вы уверены, что хотите это сделать?
settings-utils-advanced-reset_warning-reset = Сброс настроек
settings-utils-advanced-reset_warning-cancel = Отмена
settings-utils-advanced-folders_group = Папки
settings-utils-advanced-open_data-v1 = Папка конфигурации
settings-utils-advanced-open_data-description-v1 = Открыть в проводнике папку конфигурации { -app-name }, содержащую файлы конфигурации
settings-utils-advanced-open_data-label = Открыть папку
settings-utils-advanced-open_logs = Папка логов
settings-utils-advanced-open_logs-description = Открыть в проводнике папку логов { -app-name }, содержащую логи приложения
settings-utils-advanced-open_logs-label = Открыть папку

## Home Screen
settings-home-list-layout = Макет списка трекеров
settings-home-list-layout-desc = Выберите один из доступных макетов главного экрана
settings-home-list-layout-grid = Сетка
settings-home-list-layout-table = Таблица
settings-home-table_columns = Столбцы таблицы
settings-home-table_columns-desc = Выберите столбцы, отображаемые в таблице трекеров
settings-home-table_columns-move_up = Переместить «{ $column }» влево
settings-home-table_columns-move_down = Переместить «{ $column }» вправо
settings-home-display_group = Отображение
settings-home-tracker_display = Информация о трекере
settings-home-tracker_display-desc = Выберите дополнительные сведения, отображаемые на трекерах
settings-home-tracker_display-battery_runtime_estimate = Расчётное время работы от батареи
settings-home-tracker_display-battery_voltage = Напряжение батареи
settings-home-tracker_display-numeric_signal = Числовой уровень сигнала
settings-home-tracker_display-status_details = Подробности о состоянии трекера
settings-home-sidebar = Показать правую панель
settings-home-sidebar-desc = Показывать панель с чек-листом отслеживания и 3D-предпросмотром скелета на главном экране ПК.
settings-home-sidebar_layout = Макет правой панели
settings-home-sidebar_layout-desc = Выберите, делят ли чек-лист и 3D-предпросмотр панель пополам или поочерёдно занимают всю область.
settings-home-sidebar_layout-split = Пополам (50/50)
settings-home-sidebar_layout-full = Во всю панель (поочерёдно)
settings-home-preview_height = Показывать рост в 3D-предпросмотре
settings-home-preview_height-desc = Показывать значок расчётного или измеренного роста в левом верхнем углу 3D-предпросмотра скелета.

## Tracking Checklist
settings-tracking_checklist-active_steps = Активные шаги
settings-tracking_checklist-active_steps-desc = Выберите шаги, отображаемые в списке проверки отслеживания. Отключённый шаг остаётся скрытым до повторного включения, в отличие от «Игнорировать», которое действует только в текущем сеансе.

## Setup/onboarding menu
onboarding-skip = Пропустить установку
onboarding-continue = Продолжить
onboarding-previous_step = Предыдущий шаг
onboarding-setup_warning = <b>Предупреждение.</b> Для правильного отслеживания требуется первоначальная настройка,
    она необходима, если вы впервые используете { -app-name }.
onboarding-setup_warning-skip = Пропустить настройку
onboarding-setup_warning-cancel = Продолжить настройку

## Quiz
onboarding-quiz_continue = Продолжить
onboarding-quiz_back = Назад
onboarding-quiz-slimeset-title = Какие трекеры вы подключаете?
onboarding-quiz-slimeset-official-sets = Трекеры SlimeVR
onboarding-quiz-slimeset-thirdparty-sets = Сторонние или самодельные трекеры
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 и V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi-трекер
onboarding-quiz-slimeset-answer-dongle = Трекер с донглом
onboarding-quiz-usage-title = Для чего вы используете трекеры?
onboarding-quiz-usage-description = Если вы планируете использовать { -app-name } для нескольких задач, эти настройки можно будет изменить позже.
onboarding-quiz-usage-answer-VRC = VR-игры (например, VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Захват движений и VTubing
onboarding-quiz-runtime-title = Вы запускаете игры через SteamVR или прямо на самом шлеме (автономно)?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Автономный режим
onboarding-quiz-mocap_preferences-title = Настройки захвата движений
onboarding-quiz-mocap_preferences-desc = Укажите, как вы планируете использовать { -app-name } для захвата движений или VTubing
onboarding-quiz-mocap_preferences-playspace-title = Какое у вас игровое пространство?
onboarding-quiz-mocap_preferences-playspace-desc = В положении стоя { -app-name } будет отслеживать ходьбу вместо привязки вас к одному месту.
onboarding-quiz-mocap_preferences-playspace-sitting = Сидя
onboarding-quiz-mocap_preferences-playspace-standing = Стоя
onboarding-quiz-mocap_preferences-vrm_model-title = У вас есть VRM-модель? (Необязательно)
onboarding-quiz-mocap_preferences-vrm_model-desc = Загрузка VRM-модели улучшит качество отслеживания и совместимость с приложениями, использующими VMC.
onboarding-quiz-mocap_preferences-head_tracker-title = На вашей голове надет трекер или VR-шлем?
onboarding-quiz-mocap_preferences-head_tracker-yes = Да
onboarding-quiz-mocap_preferences-head_tracker-no = Нет
onboarding-quiz-mocap_preferences-head_tracker_location-title = Где расположен ваш головной трекер?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Лоб
onboarding-quiz-mocap_preferences-head_tracker_location-face = Лицо

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Вернуться
onboarding-wifi_creds-v2 = Трекеры с подключением по Wi-Fi

# This cares about multilines
onboarding-wifi_creds-description-v2 = Большинство трекеров (например, трекеры SlimeVR 1.0, 1.1 и 1.2) используют Wi-Fi для подключения к серверу.
    Укажите данные сети Wi-Fi, к которой сейчас подключено ваше устройство.
onboarding-wifi_creds-continue = Продолжить с Wi-Fi
onboarding-wifi_creds-submit = Отправить!
onboarding-wifi_creds-retry = Повторить
onboarding-wifi_creds-ssid-label = Имя Wi-Fi
onboarding-wifi_creds-ssid =
    .placeholder = Введите имя Wi-Fi
onboarding-wifi_creds-ssid-required = Необходимо указать имя сети Wi-Fi
onboarding-wifi_creds-ssid-scan =
    .placeholder = Выберите сеть Wi-Fi
onboarding-wifi_creds-network_band_tip = Трекеры поддерживают только сети Wi-Fi 2,4 ГГц. Если вашей сети нет в списке, убедитесь, что на роутере включён диапазон 2,4 ГГц.
onboarding-wifi_creds-scan_idle = Подключите трекер по USB для поиска ближайших сетей Wi-Fi.
onboarding-wifi_creds-scanning = Поиск сетей Wi-Fi...
onboarding-wifi_creds-scan_unsupported = Прошивка этого трекера пока не поддерживает сканирование Wi-Fi. Введите имя сети вручную.
onboarding-wifi_creds-scan_failed = Не удалось выполнить сканирование Wi-Fi на трекере.
onboarding-wifi_creds-scan_error_no_device = Не удалось найти подключённый по USB трекер для сканирования сетей Wi-Fi.
onboarding-wifi_creds-scan_error_no_logs = Не удалось прочитать журнал последовательного порта трекера во время сканирования Wi-Fi.
onboarding-wifi_creds-rescan = Повторить поиск
onboarding-wifi_creds-enter_manually = Не видите свою сеть? Введите её вручную
onboarding-wifi_creds-use_scanned = Выбрать из найденных сетей
onboarding-wifi_creds-password =
    .label = Пароль
    .placeholder = Введите пароль от Wi-Fi
onboarding-wifi_creds-dongle-title = Трекеры с донглом
onboarding-wifi_creds-dongle-description = Если в комплекте с трекерами шёл донгл, просто подключите его к устройству — всё готово к работе!
onboarding-wifi_creds-dongle-wip = Этот раздел ещё в разработке. Скоро здесь появится отдельная страница для управления трекерами, подключаемыми через донгл.
onboarding-wifi_creds-dongle-continue = Продолжить с донглом
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Не найдены правила доступа udev для оборудования
install-info_udev-rules_warning = Правила доступа udev необходимы для доступа к последовательной консоли и подключения донгла. Вставьте следующую команду в терминал, чтобы добавить правила udev.
install-info_udev-rules_modal_button = Закрыть
install-info_udev-rules_modal-dont-show-again_checkbox = Больше не показывать

## Setup start
onboarding-home = Добро пожаловать в { -app-name }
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
onboarding-home-start = Давайте все настроим!

## Tracker connection setup
onboarding-connect_tracker-title = Подключите трекеры
onboarding-connect_tracker-description = Укажите данные вашей сети Wi-Fi ниже и отправьте один раз. Каждый трекер, подключённый по USB сейчас или позже, автоматически получит эти данные.
onboarding-connect_tracker-learn_more = Подробнее
onboarding-connect_tracker-issue-serial = У меня проблемы с подключением!
onboarding-connect_tracker-usb = USB трекер
onboarding-connect_tracker-tracker_mac_name = Wi-Fi-трекер ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB-трекер ({ $port })
onboarding-connect_tracker-network_profile-ignore = Брандмауэр настроен, я знаю, что делаю
onboarding-connect_tracker-waiting_first_title = Ожидание первого трекера
onboarding-connect_tracker-waiting_first_desc = Подключите один трекер по USB, чтобы начать.
onboarding-connect_tracker-scan_results_title = Выберите сеть и введите пароль
onboarding-connect_tracker-scan_results_desc = Введите данные Wi-Fi слева, чтобы подключить трекеры.
onboarding-connect_tracker-all_caught_up = Всё готово. Вы можете подключить ещё трекеры в любое время
onboarding-connect_tracker-shake_tip = Не уверены, какой трекер где? Потрясите трекер, и он подсветится в списке.
onboarding-connect_tracker-close = Закрыть
onboarding-connect_tracker-connection_status-serial_init = Подключение к устройству
onboarding-connect_tracker-connection_status-obtaining_mac_address = Получение MAC-адреса трекера
onboarding-connect_tracker-connection_status-provisioning = Отправка данных Wi-Fi
onboarding-connect_tracker-connection_status-connecting = Попытка подключения к Wi-Fi
onboarding-connect_tracker-connection_status-looking_for_server = Поиск сервера
onboarding-connect_tracker-connection_status-connection_error = Не удается подключиться к Wi-Fi
onboarding-connect_tracker-connection_status-could_not_find_server = Не удалось найти сервер
onboarding-connect_tracker-connection_status-done = Подключен к серверу
onboarding-connect_tracker-connection_status-no_serial_log = Не удалось получить логи от трекера
onboarding-connect_tracker-connection_status-no_serial_device_found = Не удалось найти трекер через USB
onboarding-connect_tracker-connection_error-desc = Убедитесь, что имя сети (SSID) и пароль Wi-Fi введены верно, а сеть 2,4 ГГц включена.
onboarding-connect_tracker-could_not_find_server-desc = Трекер подключился к Wi-Fi, но не смог найти сервер { -app-name } в локальной сети. Проверьте настройки брандмауэра.
onboarding-connect_serial-error-modal-no_serial_log = Включен ли трекер?
onboarding-connect_serial-error-modal-no_serial_log-desc = Убедитесь, что трекер включен и подключен к компьютеру

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Нет подключенных трекеров
    [one] { $amount } подключенный трекер
    [many] { $amount } подключённых трекеров
    [few] { $amount } подключённых трекеров
    *[other] { $amount } подключённых трекеров
    }
onboarding-connect_tracker-setting_up = Настройка ({ $amount })
onboarding-connect_tracker-next = Я подключил все трекеры

## Tracker assignment setup
onboarding-assign_trackers-title = Привязать трекеры
onboarding-assign_trackers-description = Выберите, какой трекер куда надеть. Нажмите на место на теле, куда хотите назначить трекер.
onboarding-assign_trackers-drag_description = Нажмите на часть тела, чтобы назначить трекер. Перетащите его на свободное место для перемещения или на другой трекер, чтобы поменять их местами.
onboarding-assign_trackers-reset_assignments = Сбросить все назначения

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } из 1 трекер привязано
    [few] { $assigned } из { $trackers } трекера привязано
    [many] { $assigned } из { $trackers } трекеров привязано
    *[other] { $assigned } из { $trackers } трекеров привязано
    }
onboarding-assign_trackers-all_assigned-title = Все трекеры назначены!
onboarding-assign_trackers-all_assigned-description = Можно переходить к следующему шагу
onboarding-assign_trackers-no_trackers-title = Нет подключённых трекеров
onboarding-assign_trackers-no_trackers-description = Подключите трекер, чтобы начать назначать его на часть тела
onboarding-assign_trackers-no_trackers-connect = Подключить трекеры
onboarding-assign_trackers-show_all = Показать все части тела
onboarding-assign_trackers-show_all-short = Показать все части
onboarding-assign_trackers-tap_modal-title = Постучите для назначения
onboarding-assign_trackers-tap_modal-description = Дважды постучите по нужному трекеру или один раз нажмите его кнопку. Вы также можете просто перетащить трекер из списка.
onboarding-assign_trackers-tap_modal-cancel = Отмена
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] Осталось назначить { $remaining } трекер
    [few] Осталось назначить { $remaining } трекера
    [many] Осталось назначить { $remaining } трекеров
    *[other] Осталось назначить { $remaining } трекеров
    }
onboarding-assign_trackers-mobile-idle_hint = Нажмите на точку на теле или откройте список ниже
onboarding-assign_trackers-mobile-idle_hint-open = Выберите трекер, затем нажмите на соответствующую точку на теле
onboarding-assign_trackers-mobile-choose_tracker = Выберите трекер для «{ $part }»
onboarding-assign_trackers-mobile-choose_tracker-hint = Или дважды постучите по нему на теле
onboarding-assign_trackers-mobile-choose_tracker-current = Сейчас: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = Выберите место для «{ $tracker }»
onboarding-assign_trackers-mobile-choose_spot-hint = Нажмите на точку на теле выше
onboarding-assign_trackers-mobile-unassign = Отменить назначение для «{ $part }»
onboarding-assign_trackers-role-controller = Контроллер
onboarding-assign_trackers-role-fallback = Резерв
onboarding-assign_trackers-tab-body = Тело
onboarding-assign_trackers-tab-fingers = Пальцы рук
onboarding-assign_trackers-tab-toes = Пальцы ног
onboarding-assign_trackers-side-right = Справа
onboarding-assign_trackers-side-left = Слева

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Сторона тела

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Зеркальный вид
onboarding-assign_trackers-finger-thumb = Большой палец
onboarding-assign_trackers-finger-index = Указательный палец
onboarding-assign_trackers-finger-middle = Средний палец
onboarding-assign_trackers-finger-ring = Безымянный палец
onboarding-assign_trackers-finger-little = Мизинец
onboarding-assign_trackers-toes-middle = Средние пальцы ног
onboarding-assign_trackers-toe-big = Большой палец ноги
onboarding-assign_trackers-toe-index = Второй палец ноги
onboarding-assign_trackers-toe-middle = Средний палец ноги
onboarding-assign_trackers-toe-ring = Четвёртый палец ноги
onboarding-assign_trackers-toe-little = Мизинец ноги
onboarding-assign_trackers-joint-distal = Дистальная
onboarding-assign_trackers-joint-intermediate = Средняя
onboarding-assign_trackers-joint-proximal = Проксимальная
onboarding-assign_trackers-joint-metacarpal = Пястная

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = Трекер для «{ $part }» назначен, но также необходимо назначить «{ $missing }»!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts }: всё ещё нужен трекер
    [few] { $parts }: всё ещё нужны трекеры
    [many] { $parts }: всё ещё нужны трекеры
    *[other] { $parts }: всё ещё нужны трекеры
    }

## Tracker mounting method choose
onboarding-choose_mounting = Какой метод калибровки крепления использовать?

# Multiline text
onboarding-choose_mounting-description = Ориентация крепления корректирует размещение трекеров на вашем теле.

## Mounting method
mounting_method_modal-title = Как вы хотите откалибровать трекеры?
mounting_method_modal-description = Калибровка ориентации крепления учитывает то, как трекеры расположены на вашем теле. Вы сможете изменить это позже в настройках.

# Italicized text
mounting_method-preparation = Перед калибровкой шагом или позой встаньте прямо и выполните полный сброс.
mounting_method-recommended = Рекомендуется
mounting_method-select = Выбрать
mounting_method-step = Калибровка шагом
mounting_method-step-description = Начните с шага вперёд. В режиме с подсказками вас могут попросить выполнить дополнительные движения.
mounting_method-step-needs_positional_head = Требуется VR-шлем или трекер с позиционным отслеживанием.
mounting_method-pose = Калибровка позой
mounting_method-pose-description = Примите позу лыжника, чтобы откалибровать трекеры.
mounting_method-manual = Ручная настройка
mounting_method-manual-description = Выберите ориентацию крепления вручную для каждого трекера.

## Tracker step mounting setup
onboarding-step_mounting-title = Калибровка крепления шагом
onboarding-step_mounting-description = Для правильной работы трекеров необходимо задать их ориентацию крепления, чтобы она совпадала с физическим расположением на теле.
onboarding-step_mounting-step-title = Калибровка крепления шагом
onboarding-step_mounting-step-0 = 1. Нажмите кнопку «Калибровка крепления».
onboarding-step_mounting-step-1 = 2. Шагните левой ногой прямо вперёд и поставьте правую ногу рядом с левой. Встаньте прямо, поставив стопы на ширине бёдер и опустив руки. Замрите.

## Step mounting calibration
step_mounting-title = Калибровка крепления шагом

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Шагните левой ногой прямо вперёд и поставьте правую ногу рядом с левой. Встаньте прямо, поставив стопы на ширине бёдер и опустив руки. Замрите.
step_mounting-instructions-RECORDING = После остановки не двигайтесь — запись ещё продолжается.
step_mounting-instructions-NEED_MORE_MOVEMENT = Выполните следующее движение, как показано. Выпрямитесь, опустите руки и замрите.
step_mounting-instructions-PROCESSING = Подождите, вычисляем смещение крепления...
step_mounting-status-WAITING_FOR_MOVEMENT = Ожидание движения...
step_mounting-status-RECORDING = Запись шага...
step_mounting-status-NEED_MORE_MOVEMENT = Сделайте ещё шаг или отступите назад...
step_mounting-status-PROCESSING = Обработка...
step_mounting-status-DONE = Готово!
step_mounting-status-ERROR_NO_DATA = Не удалось обнаружить движение. Попробуйте ещё раз.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = По движениям не удалось определить единое направление. Выполните показанное движение, не поворачиваясь, выпрямитесь и попробуйте снова.
step_mounting-status-ERROR_TIMEOUT = Время ожидания движения истекло. Попробуйте ещё раз.
step_mounting-cancel = Отмена
step_mounting-close = Закрыть
step_mounting-recording = Последние 8 записей данных датчиков хранятся на этом устройстве. Ищите файлы step-*.tsv в папке журналов.
step_mounting-open-error = Не удалось открыть папку журналов.
step_mounting-next = Следующий шаг
step_mounting-retry = Попробовать снова
step_mounting-intro = Чтобы откалибровать направление трекеров, сделайте один шаг вперёд. Если данных не хватит, выполняйте дополнительные движения по одному, следуя подсказкам.
step_mounting-quick-intro = Смотрите прямо перед собой и стойте неподвижно до сигнала к началу шага. Если звук включён, вы услышите сигнал. Шагните левой ногой прямо вперёд и поставьте правую ногу рядом с левой. Встаньте прямо, поставив стопы на ширине бёдер и опустив руки. Замрите. Других движений не требуется.
step_mounting-quick-partial = Прежние настройки сохранились только у трекеров без пригодных данных. Попробуйте вариант «С подсказками» в настройках.
step_mounting-space = Освободите достаточно места, чтобы можно было свободно шагнуть и поднять руки. Не выходите из зоны отслеживания гарнитуры.
step_mounting-stance = Встаньте прямо, поставьте стопы параллельно на ширине бёдер. Расслабьте руки и опустите их вдоль тела. Смотрите прямо перед собой и не двигайтесь до сигнала.
step_mounting-ready = Всё готово. Нажимая «Начать», сохраняйте эту позу.
step_mounting-checking = Проверяем готовность трекеров и гарнитуры…
step_mounting-keep-facing = Смотрите всё время в одном направлении. Во время движения не поворачивайте голову, чтобы посмотреть на экран.
step_mounting-prepare-next = Следующее движение
step_mounting-prepare-repeat = Не удалось распознать последнее движение. Приготовьтесь его повторить.
step_mounting-countdown = Замрите. Начало через { $seconds } с
step_mounting-start-now = Начинайте
step_mounting-repeat-now = Повторите движение сейчас
step_mounting-motion-Stand-title = Встаньте прямо и замрите
step_mounting-motion-Stand-description = Поставьте стопы параллельно на ширине бёдер и полностью прижмите их к полу. Опустите руки и смотрите прямо перед собой. Не двигайтесь до следующей подсказки.
step_mounting-motion-Step-title = Сделайте один шаг удобной длины
step_mounting-motion-Step-description = Шагните левой ногой прямо вперёд и поставьте правую ногу рядом с левой. Встаньте прямо, поставив стопы на ширине бёдер и опустив руки. Замрите.
step_mounting-side-warning = Первой двигалась правая сторона. Если вы шагнули с левой ноги, проверьте эти назначения.
step_mounting-side-arm = Поменять стороны, если это повторится на следующем шаге
step_mounting-side-disarm = Отменить автоматическую замену
step_mounting-side-swapped = Левая и правая стороны поменялись местами. Выполните полный сброс и повторите калибровку.
step_mounting-side-undo = Отменить замену
step_mounting-motion-Step-again = Шаг был слишком коротким для измерения. Если это безопасно, сделайте ещё один удобный шаг вперёд или назад, не разворачиваясь. Выровняйте стопы и замрите.
step_mounting-motion-Bend-title = Слегка согните колени
step_mounting-motion-Bend-description = Встаньте неподвижно, опустив руки. Слегка присядьте, направляя колени вперёд над носками. Не отрывайте пятки от пола. Выпрямитесь и снова замрите.
step_mounting-shin-weak = Направление голени неясно
step_mounting-shin-next-run = При следующей калибровке смотрите прямо перед собой. До и после приседания стойте прямо и неподвижно. Направляйте колени вперёд над носками, не отрывая пятки от пола.
step_mounting-motion-Heels-title = Поднимите и опустите пятки
step_mounting-motion-Heels-description = Не отрывайте носки от пола. Медленно поднимите обе пятки один раз, задержитесь и опустите их одновременно. Постойте неподвижно секунду и дождитесь следующей подсказки.
step_mounting-motion-Arms-title = Поднимите обе прямые руки перед собой
step_mounting-arm-stance = Во время сброса и шага держите руки вдоль тела, не сгибая запястий. Не размахивайте руками.
step_mounting-motion-Arms-description = Не сгибая запястий, поднимите обе прямые руки перед собой до уровня плеч. Не разводите их в стороны. Опустите руки вдоль тела и замрите.
step_mounting-motion-Lean-title = Наклоните корпус вперёд
step_mounting-motion-Lean-description = Не отрывая стоп от пола, наклонитесь вперёд, сгибаясь в тазобедренных суставах. Не поворачивайтесь. Полностью выпрямитесь, опустите руки и замрите.
step_mounting-replay = Показать движение ещё раз
step_mounting-body-progress = Готово частей тела: { $ready } из { $total }
step_mounting-body-results = Результаты по частям тела
step_mounting-issue-Pending = Выполните показанное движение
step_mounting-issue-Missing = Нет свежих данных. Подключите трекер заново
step_mounting-issue-Gap = Слишком мало данных без пропусков
step_mounting-issue-Moving = Выпрямитесь и замрите
step_mounting-issue-Weak = Направление неясно
step_mounting-issue-Inconsistent = Направления не совпадают
step_mounting-issue-Ready = Готово. Результат сохранён для этой калибровки
step_mounting-issue-Applied = Применено
step_mounting-issue-AppliedEstimate = Применено (оценка)
step_mounting-issue-Unavailable = Не применено. Изменился трекер или его назначение
step_mounting-unapplied-Pending = Без изменений. Движение не завершено
step_mounting-unapplied-Missing = Без изменений. Нет свежих данных трекера
step_mounting-unapplied-Gap = Без изменений. Недостаточно данных без пропусков
step_mounting-unapplied-Moving = Без изменений. В конце не удалось зафиксировать неподвижную прямую позу
step_mounting-unapplied-Weak = Без изменений. Не удалось определить направление
step_mounting-unapplied-Inconsistent = Без изменений. Измеренные направления не совпали
step_mounting-unapplied-Ready = Оценка готова, но не применена
step_mounting-unapplied-Unavailable = Без изменений. Изменился трекер или его назначение
step_mounting-result-applied = Настройки крепления применены для { $applied } из { $total } частей тела.
step_mounting-result-partial = Настройки крепления применены для { $applied } из { $total } частей тела. Остальные настройки не изменились.
step_mounting-result-none = Настройки крепления не изменились. Проверьте указанные части тела и начните заново.
step_mounting-verify-title = Проверьте результат
step_mounting-verify-description = Поднимите левое колено, затем правое. Убедитесь, что оба колена направлены вперёд. Поочерёдно поднимите носок каждой ноги. Если на модели двигается противоположная нога, проверьте назначения трекеров перед повторной калибровкой.
step_mounting-verify-arms = Поднимите левую руку, затем правую. Проверьте, что на модели двигаются рука и кисть с той же стороны. Если двигается другая сторона, проверьте назначения трекеров рук и кистей.
step_mounting-start-new = Начать калибровку заново
step_mounting-error-start = Не удалось начать калибровку крепления.
step_mounting-error-cancel = Не удалось отменить калибровку крепления.
step_mounting-error-reset = Не удалось выполнить полный сброс.
step_mounting-error-directions = По движениям не удалось определить единое направление. Выполните показанное движение, не поворачиваясь, выпрямитесь и попробуйте снова.
step_mounting-status-ERROR_HEAD_TRACKING = Отслеживание гарнитуры изменилось или прервалось. Оставайтесь в зоне отслеживания. Когда отслеживание стабилизируется, начните заново. Настройки крепления не изменились.
overlay-repeat-motion = Повторить движение
overlay-retry-unapplied = Заново измерить пропущенные части
overlay-details = Подробности
overlay-next = Следующее
overlay-previous = Предыдущее
overlay-saving = Сохранение калибровки…
overlay-save-failed = Не удалось сохранить калибровку.
overlay-input-unavailable = Контроллеры недоступны. Продолжите на компьютере.
overlay-display = Отображение
overlay-low-battery = Низкий заряд
overlay-pin = Закрепить в комнате
overlay-unpin = Следовать за головой
overlay-drag = Наведите луч на заголовок плавающей панели и перемещайте её, удерживая курок.
overlay-distance = Расстояние
overlay-height = Высота
overlay-size = Размер
overlay-opacity = Непрозрачность
overlay-defaults = По умолчанию
overlay-display-error = Не удалось сохранить настройки отображения.
overlay-action-error = Действие недоступно. Проверьте устройства.
overlay-swap-armed = Повторите шаг, чтобы подтвердить перестановку.
overlay-back = Назад
overlay-paused = Измерение приостановлено
overlay-pause = Приостановить измерение
overlay-resume = Продолжить измерение
overlay-retry-save = Повторить сохранение
overlay-height-calibration = Измерить рост
settings-general-step_mounting_algorithm = Алгоритм калибровки крепления шагом
settings-general-step_mounting_algorithm-description = Выберите способ оценки ориентации трекера по вашему шагу при калибровке крепления.
settings-general-step_mounting_algorithm-enhanced = С подсказками
settings-general-step_mounting_algorithm-enhanced-description = Учитывает смещение при шаге и вращение трекеров. Предлагает дополнительные движения, только если направление неясно.
settings-general-step_mounting_algorithm-quick = Быстрый шаг
settings-general-step_mounting_algorithm-quick-description = Достаточно одного шага. Для каждого трекера применяется расчётное направление, даже если уверенность в нём низкая.
settings-general-step_mounting_algorithm-quick-warning = «Быстрый шаг» может дать менее точный результат.
settings-general-step_mounting_algorithm-classic = Классический
settings-general-step_mounting_algorithm-classic-description = Соответствует оригинальному SlimeVR: выполняет двойное интегрирование ускорения на окне не менее 3 с и сравнивает смещение конечных точек.
settings-general-fk_settings-constraint_mode = Профиль ограничений суставов
settings-general-fk_settings-constraint_mode-description = Выберите между раздельными анатомическими ограничениями и конусами ограничений оригинального SlimeVR для A/B-сравнения.
settings-general-fk_settings-constraint_mode-anatomical = Улучшенный (анатомический)
settings-general-fk_settings-constraint_mode-anatomical-description = Разделяет поворот стопы по рысканию и инверсию/эверсию, связывает скручивание колена со сгибанием, отделяет боковой сгиб локтя от вращения предплечья и повторно применяет ограничения стоп после IK.
settings-general-fk_settings-constraint_mode-classic = Классический
settings-general-fk_settings-constraint_mode-classic-description = Соответствует конусам ограничений оригинального SlimeVR (конус лодыжки 55°, конус колена 65°, без повторного ограничения лодыжки после IK).

## Tracker manual mounting setup
onboarding-manual_mounting = Ручная привязка
onboarding-manual_mounting-description = Нажмите на каждый трекер и выберите, каким способом они будут привязаны
onboarding-manual_mounting-next = Следующий шаг
onboarding-manual_mounting-automatic-title = Откалиброваны автоматически
onboarding-manual_mounting-automatic-description = Направление этих трекеров задано калибровкой крепления. Выберите трекер, чтобы задать его направление вручную.
onboarding-manual_mounting-assign_link-title = Не видите трекер?
onboarding-manual_mounting-assign_link-description = Здесь отображаются только трекеры, назначенные на часть тела

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Калибровка привязки
onboarding-automatic_mounting-description = Чтобы трекеры работали, необходимо задать их ориентацию крепления в соответствии с физическим расположением трекеров на теле.
onboarding-automatic_mounting-manual_mounting = Установка вручную
onboarding-automatic_mounting-next = Следующий шаг
onboarding-automatic_mounting-prev_step = Предыдущий щаг
onboarding-automatic_mounting-done-title = Привязка поворотов калибрована.
onboarding-automatic_mounting-done-description = Калибровка вашей привязки завершена!
onboarding-automatic_mounting-done-restart = Вернуться к началу
onboarding-automatic_mounting-mounting_reset-title = Сброс крепления
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Присядьте в позу «лыжника», согнув ноги и наклонив корпус вперёд{ $feet ->
    [tiptoe] , приподнявшись на носках
    *[flat] { "" }
    }. { $arms ->
    [forward] Вытяните руки прямо перед собой.
    [tpose_up] Разведите руки в стороны под углом 90 градусов.
    [tpose_down] Опустите руки вдоль тела.
    *[back] Держите руки согнутыми.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. Нажмите кнопку "Сброс крепления" и подождите 3 секунды, прежде чем установочные повороты трекеров будут сброшены.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Встаньте на носки, направив обе стопы вперёд. Вы также можете сделать это сидя на стуле.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. Нажмите кнопку «Калибровка стоп» и подождите 3 секунды, пока ориентация крепления трекеров не сбросится.
onboarding-automatic_mounting-preparation-title = Подготовка
onboarding-automatic_mounting-preparation-v2-step-0 = 1. Нажмите кнопку "Полный сброс"
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Встаньте прямо, вытянув руки по бокам. Убедитесь, что смотрите прямо перед собой.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. Удерживайте положение в течение 3 секунд, пока не истечет таймер.
onboarding-automatic_mounting-preparation-v2-done = Похоже, вы уже недавно выполняли полный сброс!
onboarding-automatic_mounting-preparation-example-front = Встаньте прямо, ноги параллельно друг другу, руки вдоль тела, смотрите вперёд.
onboarding-automatic_mounting-preparation-example-side = Сбоку: держите спину ровно и не наклоняйтесь.
onboarding-automatic_mounting-preparation-example-wrong = Не расставляйте ноги и не разводите руки.
onboarding-automatic_mounting-return-home = Выполнено

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Вернуться к масштабированным пропорциям
onboarding-manual_proportions-fine_tuning_button = Автоматически точно настроить пропорции
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Пожалуйста, подключите VR-гарнитуру для использования автоматической тонкой настройки
onboarding-manual_proportions-arms_from_controllers = Длина рук по контроллерам
onboarding-manual_proportions-arms_from_controllers-tip = Вытяните руки прямо с контроллерами до окончания отсчёта, чтобы задать длину плеча и предплечья.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Подключите VR-шлем и хотя бы один отслеживаемый контроллер для измерения длины рук.
onboarding-manual_proportions-export = Экспорт пропорций
onboarding-manual_proportions-import = Импорт пропорций
onboarding-manual_proportions-normal_increment = Нормальный шаг
onboarding-manual_proportions-precise_increment = Точный шаг
onboarding-manual_proportions-grouped_proportions = Сгруппированные пропорции
onboarding-manual_proportions-all_proportions = Все пропорции
onboarding-manual_proportions-estimated_height = Расчётный рост пользователя

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Вернутся к началу обучения
onboarding-automatic_proportions-title = Измерьте свое тело
onboarding-automatic_proportions-description = Чтобы трекеры работали, нам нужно знать длину ваших костей. Эта короткая калибровка измерит её за вас.
onboarding-automatic_proportions-prev_step = Предыдущий шаг
onboarding-automatic_proportions-put_trackers_on-title = Наденьте ваши трекеры
onboarding-automatic_proportions-put_trackers_on-description = Чтобы откалибровать ваши пропорции, мы собираемся использовать трекеры, которые вы только что назначили. Включите все свои трекеры, вы можете увидеть, какие из них какие на рисунке справа.
onboarding-automatic_proportions-put_trackers_on-next = Я надел все свои трекеры
onboarding-automatic_proportions-requirements-title = Требования

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = У вас достаточно трекеров, чтобы отслеживать как минимум ноги (обычно 5 трекеров).
    Трекеры и шлем надеты на вас и включены.
    Ваши трекеры и шлем подключены к серверу { -app-name } и работают без сбоев (без зависаний, отключений и т. п.).
    Ваш шлем передаёт данные о положении на сервер { -app-name } (обычно это означает, что SteamVR запущен и подключён к { -app-name } с помощью драйвера SlimeVR для SteamVR).
    Отслеживание работает и точно повторяет ваши движения (например, вы выполнили полный сброс, и при взмахах ногами, наклонах, приседании и т. д. всё двигается в правильном направлении).
onboarding-automatic_proportions-requirements-next = Я прочитал требования
onboarding-automatic_proportions-start_recording-title = Будьте готовы к движению
onboarding-automatic_proportions-start_recording-description = Теперь мы собираемся записать некоторые конкретные позы и движения. Они будут запрошены на следующем экране. Будьте готовы начать, когда кнопка будет нажата!
onboarding-automatic_proportions-start_recording-next = Начать запись
onboarding-automatic_proportions-recording-title = Запись
onboarding-automatic_proportions-recording-description-p0 = Запись в процессе...
onboarding-automatic_proportions-recording-description-p1 = Сделайте эти движения:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Стоя прямо, покрутите головой по кругу.
    Наклоните спину вперед и присядьте на корточки. Сидя на корточках, посмотрите налево, затем направо.
    Поверните верхнюю часть туловища влево (против часовой стрелки), затем наклонитесь к земле.
    Поверните верхнюю часть туловища вправо (по часовой стрелке), затем наклонитесь к земле.
    Вращайте бедрами круговыми движениями, как будто вы используете хула-хуп.
    Если на запись осталось время, вы можете повторять эти действия до тех пор, пока она не будет завершена.
onboarding-automatic_proportions-recording-processing = Обработка результата...

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] { $time } секунда
    [few] { $time } секунды
    [many] { $time } секунд
    *[other] { $time } секунд
    }
onboarding-automatic_proportions-verify_results-title = Подтвердить результаты
onboarding-automatic_proportions-verify_results-description = Проверьте результаты ниже, правильно ли они выглядят?
onboarding-automatic_proportions-verify_results-results = Запись результатов
onboarding-automatic_proportions-verify_results-processing = Обработка результатов
onboarding-automatic_proportions-verify_results-redo = Перезаписать
onboarding-automatic_proportions-verify_results-confirm = Они правильные
onboarding-automatic_proportions-done-title = Тело измерено и сохранено.
onboarding-automatic_proportions-done-description = Калибровка пропорций вашего тела завершена!
onboarding-automatic_proportions-error_modal-v2 = <b>Внимание:</b> Произошла ошибка при оценке пропорций!
    Скорее всего, это проблема с калибровкой крепления. Прежде чем повторить попытку, убедитесь, что отслеживание работает правильно.
    Пожалуйста, <docs>проверьте документацию</docs> или присоединитесь к нашему <discord>Discord</discord> для получения помощи ^_^
onboarding-automatic_proportions-error_modal-confirm = Принято!
onboarding-automatic_proportions-smol_warning = Указанная высота { $height } меньше минимально допустимой высоты { $minHeight }.
    <b>Пожалуйста, повторите измерения и убедитесь, что они верны.</b>
onboarding-automatic_proportions-smol_warning-cancel = Вернуться

## User height calibration
onboarding-user_height-title = Какой у вас рост?
onboarding-user_height-need_head_tracker = Для выполнения калибровки требуются шлем и контроллеры с отслеживанием позиции.
onboarding-user_height-calculate = Рассчитать мой рост автоматически
onboarding-user_height-error_bounds = Значение слишком велико или слишком мало
onboarding-user_height-error_format = Неверный формат ввода
onboarding-user_height-next_step = Продолжить и сохранить
onboarding-user_height-manual-proportions = Ручная настройка пропорций
onboarding-user_height-calibration-title = Ход калибровки
onboarding-user_height-calibration-RECORDING_FLOOR = Положите один контроллер на пол на полсекунды. Дождитесь сигнала, прежде чем встать.
onboarding-user_height-calibration-WAITING_FOR_RISE = Медленно встаньте, затем посмотрите прямо перед собой.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Встаньте обратно и смотрите вперёд
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Держите голову ровно
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Не смотрите в пол
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Не смотрите слишком высоко
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Контроллер направлен вверх. Положите его плашмя на пол или уприте кончиком в пол.
onboarding-user_height-calibration-RECORDING_HEIGHT = Встаньте прямо и не двигайтесь одну секунду.
onboarding-user_height-calibration-DONE = Успешно!
onboarding-user_height-calibration-ERROR_TIMEOUT = Время измерения истекло. Проверьте уровень пола в VR и отслеживание гарнитуры и контроллера, затем попробуйте снова.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Определённый рост слишком велик, попробуйте ещё раз.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Определённый рост слишком мал. Убедитесь, что в конце калибровки вы стоите прямо и смотрите вперёд.
onboarding-user_height-calibration-error = Ошибка калибровки
onboarding-user_height-manual-tip = При настройке роста попробуйте разные позы и посмотрите, насколько скелет соответствует вашему телу.
onboarding-user_height-reset-warning = <b>Внимание:</b> это сбросит ваши пропорции и рассчитает их заново на основе роста.
    Вы уверены, что хотите это сделать?

## Home
home-settings = Настройки главной страницы
home-settings-close = Закрыть
home-connection_group-wifi = Wi-Fi трекеры
home-connection_group-driver = VR-устройства
home-connection_group-vmc = VMC-трекеры
home-connection_group-vrc = Трекеры VRChat OSC
home-new_trackers-count =
    { $count ->
    [one] { $count } новый трекер
    [few] { $count } новых трекера
    [many] { $count } новых трекеров
    *[other] { $count } новых трекеров
    }
home-new_trackers-pill = Новых: { $count }
home-new_trackers-add = Добавить
home-new_trackers-add_all = Добавить все
home-new_trackers-adding = Подключение…
home-new_trackers-ignore = Игнорировать до перезапуска { -app-name }
home-new_trackers-official_board = Трекер SlimeVR
home-no_trackers-title = Нет подключённых трекеров
home-no_trackers-description = Подключите трекер или включите уже настроенные трекеры, чтобы начать
home-no_trackers-connect = Подключите трекеры
home-no_trackers-guide = Открыть руководство по настройке

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Телеметрия в реальном времени
tracker-connection-dongle_settings = Настройки приёмника
tracker-connection-collapse = Свернуть группу
tracker-connection-expand = Развернуть группу

## Trackers Still On notification
trackers_still_on-modal-title = Трекеры все еще включены
trackers_still_on-modal-description = Один или несколько трекеров все еще включены.
    Вы точно хотите выйти из { -app-name }?
trackers_still_on-modal-confirm = Выйти из { -app-name }
trackers_still_on-modal-cancel = Погоди...

## Firmware tool globals
firmware_tool-next_step = Следующий Шаг
firmware_tool-previous_step = Предыдущий Шаг
firmware_tool-ok = Похоже на правду
firmware_tool-retry = Повторить
firmware_tool-select_all = Выбрать все трекеры
firmware_tool-loading = Загрузка...

## Firmware tool Steps
firmware_tool = Инструмент Прошивки DIY
firmware_tool-description = Позволяет вам настроить и прошить ваши DIY трекеры
firmware_tool-not_available = Упс! В данный момент инструмент прошивки недоступен. Возвращайтесь позже!
firmware_tool-not_compatible = Средство прошивки несовместимо с этой версией сервера. Пожалуйста, обновите свой сервер!
firmware_tool-select_source = Выберите прошивку
firmware_tool-select_source-description = Выберите прошивку, которую хотите установить на плату
firmware_tool-select_source-error = Не удалось загрузить источники
firmware_tool-select_source-board_type = Тип платы
firmware_tool-select_source-firmware = Источник прошивки
firmware_tool-select_source-version = Версия прошивки
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = В разработке
firmware_tool-select_source-latest = Последняя
firmware_tool-select_source-prerelease = Предрелизная
firmware_tool-select_source-not_selected = Источник не выбран
firmware_tool-select_source-no_boards = Для этого источника нет доступных плат
firmware_tool-select_source-no_versions = Для этого источника нет доступных версий
firmware_tool-board_defaults = Настройте вашу плату
firmware_tool-board_defaults-description = Задайте контакты (пины) и параметры для вашего оборудования
firmware_tool-board_defaults-add = Добавить

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Удалить
firmware_tool-board_defaults-reset = Сбросить по умолчанию
firmware_tool-board_defaults-error-required = Обязательное поле
firmware_tool-board_defaults-error-format = Неверный формат
firmware_tool-board_defaults-error-format-number = Не является числом
firmware_tool-flash_method_step = Способ прошивки
firmware_tool-flash_method_step-description = Пожалуйста, выберите способ прошивки, который вы хотите использовать
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Использовать беспроводной метод (OTA). Трекер обновит прошивку через Wi-Fi. Работает только с уже настроенными трекерами.
firmware_tool-flash_method_step-ota-info = Мы используем ваши данные Wi-Fi для прошивки трекера и проверки успешности обновления.
    <b>Мы не сохраняем ваши данные Wi-Fi!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Используйте USB-кабель для обновления трекера.
firmware_tool-flashbtn_step = Нажмите кнопку загрузки
firmware_tool-flashbtn_step-description = Прежде чем перейти к следующему шагу, вам нужно сделать ещё несколько действий
firmware_tool-flashbtn_step-board_SLIMEVR = Отключите трекер, извлеките его из корпуса (если он есть), подключите USB кабель к компьютеру, затем выполните одно из следующих действий в соответствии с ревизией вашей платы от SlimeVR:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Включите трекер, замкнув вторую от края прямоугольную контактную площадку FLASH на верхней стороне платы на металлический экран микроконтроллера. Светодиод трекера должен коротко мигнуть.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Включите трекер, замкнув круглую контактную площадку FLASH на верхней стороне платы на металлический экран микроконтроллера. Светодиод трекера должен коротко мигнуть.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Включите трекер, удерживая кнопку FLASH на верхней стороне платы. Светодиод трекера должен коротко мигнуть.
firmware_tool-flashbtn_step-board_OTHER = Перед перепрошивкой вам, возможно, потребуется перевести трекер в режим загрузчика.
    В большинстве случаев для этого необходимо нажатие кнопки загрузки на плате перед началом процесса прошивки.
    Если в начале процесса прошивки истекло время ожидания, это, вероятно, означает, что трекер не находился в режиме загрузчика
    Пожалуйста, обратитесь к инструкции по прошивке для вашей платы, чтобы узнать, как перевести трекер в режим загрузчика
firmware_tool-flash_method_ota-title = Прошивка по Wi-Fi
firmware_tool-flash_method_ota-devices = Обнаруженные устройства OTA:
firmware_tool-flash_method_ota-no_devices = Нет плат, которые можно обновить с помощью OTA, убедитесь, что вы выбрали верный тип платы
firmware_tool-flash_method_serial-title = Прошивка по USB
firmware_tool-flash_method_serial-wifi = Учетные данные Wi-Fi:
firmware_tool-flash_method_serial-devices-label = Обнаруженные последовательные устройства:
firmware_tool-flash_method_serial-devices-placeholder = Выберите последовательное устройство
firmware_tool-flash_method_serial-unknown_device = { $name } (не распознано)
firmware_tool-flash_method_serial-no_devices = Не обнаружено совместимых последовательных устройств, убедитесь, что трекер подключен
firmware_tool-build_step = Сборка
firmware_tool-build_step-description = Прошивка собирается, пожалуйста, подождите
firmware_tool-flashing_step = Прошивка
firmware_tool-flashing_step-description = Ваши трекеры прошиваются, пожалуйста, следуйте инструкциям на экране
firmware_tool-flashing_step-warning-v2 = Не отключайте и не выключайте трекер во время процесса загрузки, если этого не требует инструкция, иначе это может сделать вашу плату непригодной к использованию
firmware_tool-flashing_step-flash_more = Прошить больше трекеров
firmware_tool-flashing_step-exit = Выйти

## firmware tool build status
firmware_tool-build-QUEUED = Ожидание сборки...
firmware_tool-build-CREATING_BUILD_FOLDER = Создание папки сборки
firmware_tool-build-DOWNLOADING_SOURCE = Загрузка исходного кода
firmware_tool-build-EXTRACTING_SOURCE = Распаковка исходного кода
firmware_tool-build-BUILDING = Сборка прошивки
firmware_tool-build-SAVING = Сохранение сборки
firmware_tool-build-DONE = Сборка завершена
firmware_tool-build-ERROR = Не удается собрать прошивку

## Firmware update status
firmware_update-status-DOWNLOADING = Скачивание прошивки
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Пожалуйста, выключите и снова включите ваш трекер
firmware_update-status-AUTHENTICATING = Аутентификация в MCU
firmware_update-status-UPLOADING = Выгрузка прошивки
firmware_update-status-SYNCING_WITH_MCU = Синхронизация с MCU
firmware_update-status-REBOOTING = Применение обновления
firmware_update-status-PROVISIONING = Настройка учетных данных Wi-Fi
firmware_update-status-DONE = Обновление завершено!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Не удалось найти устройство
firmware_update-status-ERROR_TIMEOUT = Время ожидания процесса обновления истекло
firmware_update-status-ERROR_DOWNLOAD_FAILED = Не удалось загрузить прошивку
firmware_update-status-ERROR_AUTHENTICATION_FAILED = Не удалось выполнить аутентификацию в MCU
firmware_update-status-ERROR_UPLOAD_FAILED = Не удалось выгрузить прошивку
firmware_update-status-ERROR_PROVISIONING_FAILED = Не удалось установить учетные данные Wi-Fi
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Метод обновления не поддерживается
firmware_update-status-ERROR_UNKNOWN = Неизвестная ошибка

## Dedicated Firmware Update Page
firmware_update-title = Обновление прошивки
firmware_update-devices = Доступные устройства
firmware_update-devices-description = Пожалуйста, выберите трекеры, которые вы хотите обновить до последней версии прошивки SlimeVR
firmware_update-no_devices = Пожалуйста, убедитесь, что трекеры, которые вы хотите обновить, ВКЛЮЧЕНЫ и подключены к Wi-Fi!
firmware_update-changelog-title = Обновить до { $version }
firmware_update-looking_for_devices = Поиск устройств для обновления...
firmware_update-retry = Повторить
firmware_update-update = Обновить выбранные трекеры
firmware_update-exit = Выйти

## Tray Menu
tray_menu-show = Показать
tray_menu-hide = Скрыть
tray_menu-quit = Выйти

## First exit modal
tray_or_exit_modal-title = Что должна делать кнопка закрытия?

# Multiline text
tray_or_exit_modal-description = Это позволяет вам выбрать, хотите ли вы выйти из сервера или свернуть его в трей при нажатии кнопки закрытия.

    Вы можете изменить это позже в настройках интерфейса!
tray_or_exit_modal-radio-exit = Выход при закрытии
tray_or_exit_modal-radio-tray = Свернуть в системный трей
tray_or_exit_modal-submit = Сохранить
tray_or_exit_modal-cancel = Отмена

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = Предупреждение о настройках VRChat
vrc_config-page-desc = На этой странице показаны выбранные настройки VRChat и указано, какие настройки несовместимы со { -app-name }. Настоятельно рекомендуется исправить все предупреждения, отображаемые здесь, для получения наилучшего опыта с использованием { -app-name }.
vrc_config-page-help = Не можете найти настройки?
vrc_config-page-help-desc = Ознакомьтесь с нашей <a>документацией по этой теме!</a>
vrc_config-page-big_menu = Отслеживание и IK (Развёрнутое меню)
vrc_config-page-big_menu-desc = Настройки, относящиеся к IK в развёрнутом меню настроек
vrc_config-page-wrist_menu = Отслеживание и IK (Меню на Запястье)
vrc_config-page-wrist_menu-desc = Настройки, относящиеся к IK в маленьком меню настроек (Меню на Запястье)
vrc_config-on = Включено
vrc_config-off = Отключено
vrc_config-setting_name = Название настройки VRChat
vrc_config-recommended_value = Рекомендуемое значение
vrc_config-current_value = Текущее значение
vrc_config-mute = Предупреждение об отключении звука
vrc_config-mute-btn = Отключить звук
vrc_config-unmute-btn = Подключить звук
vrc_config-legacy_mode = Использовать старую версию IK
vrc_config-disable_shoulder_tracking = Выключить отслеживание плеч
vrc_config-tracker_model = Модель трекеров FBT
vrc_config-avatar_measurement_type = Измерение аватара
vrc_config-calibration_visuals = Подробные визуальные подсказки при калибровке
vrc_config-user_height = Реальный рост пользователя
vrc_config-spine_mode = Режим позвоночника FBT
vrc_config-spine_mode-UNKNOWN = Неизвестен
vrc_config-spine_mode-LOCK_HIP = Фиксация таза
vrc_config-spine_mode-LOCK_HEAD = Фиксация головы
vrc_config-spine_mode-LOCK_BOTH = Фиксация обоих
vrc_config-tracker_model-UNKNOWN = Неизвестно
vrc_config-tracker_model-AXIS = Оси
vrc_config-tracker_model-BOX = Кубики
vrc_config-tracker_model-SPHERE = Сферы
vrc_config-tracker_model-SYSTEM = Системные
vrc_config-avatar_measurement_type-UNKNOWN = Неизвестно
vrc_config-avatar_measurement_type-HEIGHT = Высота
vrc_config-avatar_measurement_type-ARM_SPAN = Размах Рук

## Error collection consent modal
error_collection_modal-title = Можем ли мы собирать данные об ошибках?
error_collection_modal-subtitle = Отправка отчётов об ошибках помогает нам быстрее находить и исправлять сбои.
error_collection_modal-change_later = Вы можете изменить этот параметр позже в разделе «Поведение» на странице настроек.
error_collection_modal-confirm = Я согласен
error_collection_modal-cancel = Я не согласен

## Crash screen
crash_screen-title = Что-то пошло не так
crash_screen-description = В интерфейсе произошёл сбой. Перезагрузка обычно решает проблему. Если вы сообщаете об этой ошибке, укажите её идентификатор ниже.
crash_screen-event_id = ID ошибки: { $id }
crash_screen-copy = Скопировать ID ошибки
crash_screen-reload = Перезагрузить

## Tracking checklist section
tracking_checklist = Чек-лист отслеживания
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Настройки чек-листа отслеживания
tracking_checklist-settings-close = Закрыть

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Свернуть чек-лист
tracking_checklist-expand = Развернуть чек-лист
tracking_checklist-status-incomplete = Подготовка не завершена
tracking_checklist-status-partial =
    { $count ->
    [one] У вас { $count } предупреждение!
    [few] У вас { $count } предупреждения!
    [many] У вас { $count } предупреждений!
    *[other] У вас { $count } предупреждений!
    }
tracking_checklist-status-complete = Вы готовы к использованию { -app-name }!
tracking_checklist-MOUNTING_METHOD = Выберите способ калибровки крепления
tracking_checklist-MOUNTING_METHOD-desc = Выберите способ калибровки ориентации трекеров в соответствии с тем, как они закреплены на теле.
tracking_checklist-MOUNTING_METHOD-settings_desc = Показывается, если вы ещё не выбрали способ калибровки крепления.
tracking_checklist-MOUNTING_CALIBRATION = Выполните калибровку крепления
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Показывается, когда вашим трекерам требуется калибровка крепления.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Выполните калибровку крепления стоп
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Показывается, когда трекерам стоп требуется калибровка крепления.
tracking_checklist-FULL_RESET = Выполните полный сброс
tracking_checklist-FULL_RESET-desc = Некоторым трекерам требуется выполнить сброс.
tracking_checklist-FULL_RESET-settings_desc = Показывается, когда некоторым из ваших трекеров требуется полный сброс.
tracking_checklist-STEAMVR_DISCONNECTED = Подключитесь к SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR не запущен, либо вы ещё не подключили шлем к SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = Показывается, когда SteamVR не запущен или драйвер SlimeVR не загружен.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Драйвер был заблокирован SteamVR из-за предыдущего сбоя SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Драйвер отключён в настройках SteamVR.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Драйвер не установлен.
tracking_checklist-STEAMVR_DISCONNECTED-open = Запустить SteamVR
tracking_checklist-STEAMVR_DISCONNECTED-enable = Включить драйвер
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Драйвер включён. Запустите SteamVR вручную. Если он уже работает, перезапустите его.
tracking_checklist-STEAMVR_HANDS_ENABLED = Трекеры рук включены
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = Вы включили виртуальные трекеры рук SteamVR. Из-за этого нажатия кнопок не будут работать в SteamVR и играх.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Показывается, когда трекинг рук передаётся в SteamVR/Monado таким образом, что заменяет ввод с ваших реальных контроллеров.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Отключить их
tracking_checklist-STEAMVR_OSC_TRACKERS = Проверьте вывод в SteamVR и по OSC
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = Драйвер SteamVR подключён. Если вы используете только трекеры SteamVR, отключите трекеры OSC, чтобы в VRChat не появлялись дубликаты.
tracking_checklist-STANDABLE_INSTALLED = Установлен Standable
tracking_checklist-STANDABLE_INSTALLED-desc = Standable часто вызывает проблемы с отслеживанием при совместном использовании с { -app-name }. Чтобы избежать сбоев, полностью удалите Standable в Steam.
    Перед удалением Standable в Steam необходимо закрыть SteamVR.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Показывается, когда установлен Standable, так как он часто вызывает проблемы с отслеживанием в { -app-name }.
tracking_checklist-TRACKERS_REST_CALIBRATION = Откалибруйте трекеры
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Вы не выполнили калибровку трекеров. Пожалуйста, оставьте трекеры (выделенные жёлтым) лежать неподвижно на ровной поверхности на несколько секунд.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Показывается, когда вашим трекерам всё ещё нужно полежать неподвижно на ровной поверхности для калибровки.
tracking_checklist-TRACKER_ERROR = Трекеры с ошибками
tracking_checklist-TRACKER_ERROR-desc = На некоторых трекерах возникла ошибка. Перезагрузите трекеры, выделенные жёлтым.
tracking_checklist-TRACKER_ERROR-settings_desc = Показывается, когда трекер сообщает об ошибке и требует перезагрузки.
tracking_checklist-VRCHAT_SETTINGS = Настройте параметры VRChat
tracking_checklist-VRCHAT_SETTINGS-desc = У вас неправильно настроены параметры VRChat! Это может негативно повлиять на отслеживание.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = Показывается, когда ваши настройки VRChat могут ухудшить качество отслеживания.
tracking_checklist-VRCHAT_SETTINGS-open = Перейти к предупреждениям VRChat
tracking_checklist-UNASSIGNED_HMD = VR-шлем не назначен на голову
tracking_checklist-UNASSIGNED_HMD-desc = VR-шлем должен быть назначен в качестве трекера головы.
tracking_checklist-UNASSIGNED_HMD-settings_desc = Показывается, когда ваш VR-шлем не назначен на голову.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Измените профиль сети
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Ваш сетевой профиль сейчас настроен как общедоступный ({ $adapters }).
    Это не рекомендуется для корректной работы { -app-name }.
    <PublicFixLink>Узнать, как это исправить.</PublicFixLink>
    *[other] Для некоторых ваших сетевых адаптеров задан общедоступный профиль:
    { $adapters }
    Это не рекомендуется для корректной работы { -app-name }.
    <PublicFixLink>Узнать, как это исправить.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Открыть Панель управления
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Показывается, когда для сетевого адаптера задан профиль «Общедоступная», что может мешать подключению трекеров.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Настройте непрерывную калибровку
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = Включите непрерывную калибровку, чтобы уменьшить дрейф курса 6-осевых IMU-трекеров
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Показывается, когда непрерывная калибровка не включена.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Открыть настройки непрерывной калибровки
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = Включить данные отслеживания VRChat OSC
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat подключён, но не отправляет обратно данные отслеживания головы и рук. Включите параметр данных отслеживания OSC в настройках VRChat. <OscTrackingLink>Узнайте, как это включить.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = Отображается, когда VRChat подключён, но не отправляет обратно данные отслеживания головы и рук.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = Перейти к настройкам VRChat OSC
tracking_checklist-ignore = Игнорировать
preview-recenter_mocap = Перецентрировать режим Mocap
preview-disable_render = Отключить рендеринг
preview-disabled_render = Рендеринг отключён
preview-render_mode = Сменить режим рендеринга
preview-reset_camera = Сбросить камеру
preview-tracking = Предпросмотр отслеживания в 3D
preview-camera_controls = Стрелки поворачивают вид, а Shift со стрелками перемещает его. Клавиши плюс и минус меняют масштаб. Нажмите Home, чтобы сбросить камеру.
toolbar-mounting_calibration = Проверьте ваше крепление
toolbar-mounting_calibration-pick_method = Выбрать способ крепления
toolbar-mounting_calibration-default = Тело
toolbar-mounting_calibration-feet = Ступни
toolbar-mounting_calibration-toes = Пальцы ног
toolbar-mounting_calibration-fingers = Пальцы рук
toolbar-drift_reset = Сброс дрейфа
toolbar-assigned_trackers =
    { $count ->
    [one] { $count } трекер назначен
    [few] { $count } трекера назначено
    [many] { $count } трекеров назначено
    *[other] { $count } трекеров назначено
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] { $count } трекер не назначен
    [few] { $count } трекера не назначено
    [many] { $count } трекеров не назначено
    *[other] { $count } трекеров не назначено
    }

## Native app
titlebar-restore = Восстановить окно
navbar-checklist = Чек-лист
navbar-more = Ещё
navbar-vr_mode = Режим VR
sidebar-skeleton = 3D-скелет
sidebar-skeleton-unavailable = Предпросмотр скелета недоступен
sidebar-resize = Изменить ширину правой панели
settings-sidebar-resize = Изменить ширину меню настроек
proportions-preview-resize = Изменить ширину 3D-просмотра
sidebar-hide = Скрыть правую панель
sidebar-show = Показать правую панель
bvh-save_path = Путь к файлу BVH
home-connection_group-hid = HID-трекеры
home-connection_group-dongle = Донгл #{ $id }
home-no_assigned_trackers-title = Нет назначенных трекеров
home-no_assigned_trackers-description = Назначьте трекеры, чтобы они отображались в этом списке.
tracker-table-column-signal = Пинг / RSSI
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Нет недавней радиотелеметрии
tracker-continuous_calibration-locked = Непрерывная калибровка: курс зафиксирован
tracking_checklist-FIRMWARE_UPDATE = Обновить прошивку трекеров

## Native settings
settings-section-select = Раздел настроек
settings-host-feature_unavailable = Функция «{ $feature }» недоступна на этом хосте.
settings-host-service_unavailable = Этот хост не предоставляет службу настроек.
settings-profiles-active_badge = Активен
settings-profiles-no_active = Нет активного профиля
settings-interface-behavior-start_on_boot = Запускать при входе в систему
settings-interface-behavior-performance = Производительность
settings-interface-behavior-fast_mode = Быстрый режим
settings-interface-behavior-fast_mode-description = Чаще обновлять интерфейс в реальном времени.
settings-home-trackers = Показывать трекеры
settings-home-trackers-assigned = Назначенные трекеры
settings-home-trackers-all = Все трекеры
settings-keybinds-delay_ms = Задержка (миллисекунды)
settings-keybinds-edit = Изменить
settings-keybinds-empty = Нет зарегистрированных действий для горячих клавиш.
settings-keybinds-record = Записать сочетание клавиш
settings-keybinds-unbound = Не назначено
settings-tracking-filtering-description = Баланс между снижением дрожания и задержкой отслеживания.
settings-tracking-position_constraints = Положение и ограничения
settings-trackers-calibration_group = Магнитометр и калибровка
settings-trackers-calibration_mode = Режим калибровки
settings-trackers-drift_compensation = Компенсация дрейфа
settings-value-seconds = { $label } (секунды)
settings-resets-delays = Задержки перед сбросом
settings-resets-delays-description = Время, чтобы принять нужную позу перед каждым сбросом.
settings-resets-tap = Сброс постукиванием
settings-resets-tap-description = Включить жесты сброса на поддерживаемых трекерах.
settings-routing-cell-fixed = Фиксировано
settings-routing-cell-na = Н/Д
settings-routing-output-driver_short = Драйвер
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Отправлять голову
settings-osc-vrchat-send_toes = Отправлять пальцы ног
settings-osc-vrchat-use_oscquery = Обнаруживать через OSCQuery
settings-osc-vmc-avatar-pick = Выбрать аватар (.vrm или .glb)…
settings-osc-vmc-avatar-clear = Убрать аватар
settings-osc-vmc-avatar-none = VRM-аватар не загружен
vrc_config-badge-matches = Совпадает
vrc_config-badge-muted = Скрыто
vrc_config-badge-review = Проверить
vrc_config-empty = Нет настроек для проверки.
settings-serial-auto = Авто
settings-serial-baud = { $baud } бод
settings-serial-connect_tracker = Подключите трекер по USB и выберите его последовательный порт.
settings-serial-connection_failed = Ошибка подключения по последовательному порту
settings-serial-device_disconnected = Выбранный трекер отключился.
settings-serial-device_info = Сведения об устройстве
settings-serial-factory_reset-confirm = Сбросить «{ $tracker }» до заводских настроек?
settings-serial-factory_reset-loss = Данные Wi-Fi и калибровка трекера будут удалены.
settings-serial-unavailable = Этот хост не предоставляет последовательную консоль.
settings-serial-waiting_output = Ожидание вывода последовательного порта.
settings-logs-level-all = Все уровни
settings-logs-level-trace = Трассировка
settings-logs-matches_empty = Нет записей журнала для выбранного уровня.
settings-logs-unavailable = Потоковая передача журнала недоступна на этом хосте.
settings-config-title = Конфигурация
settings-config-description = Просмотрите текущую конфигурацию или откройте папку с её файлами.
settings-config-inspect = Показать JSON
settings-config-refresh = Обновить JSON
settings-config-hide = Скрыть JSON

## Desktop tray, close guard, and Wave 8 UI
tray-show = Показать { -app-name }
tray-quit = Выйти из { -app-name }
tray-tooltip = Сервер { -app-name }
exit_warning-title = Трекеры всё ещё подключены
exit_warning-description =
    { $count ->
    [one] Сейчас подключён { $count } трекер. Закрытие { -app-name } остановит отслеживание.
    [few] Сейчас подключены { $count } трекера. Закрытие { -app-name } остановит отслеживание.
    [many] Сейчас подключено { $count } трекеров. Закрытие { -app-name } остановит отслеживание.
    *[other] Сейчас подключено { $count } трекеров. Закрытие { -app-name } остановит отслеживание.
    }
exit_warning-confirm = Всё равно выйти
exit_warning-minimize = Свернуть в трей
exit_warning-cancel = Отмена
exit_warning-disable = Больше не предупреждать при подключённых трекерах
settings-continuous_calibration-unavailable = Недоступно
settings-continuous_calibration-use_pose = Использовать позу
settings-continuous_calibration-reset_pose = Сбросить позу
settings-continuous_calibration-hide_poses = Скрыть параметры поз покоя
settings-continuous_calibration-loading = Загрузка настроек непрерывной калибровки…
settings-continuous_calibration-settings_unavailable = Настройки непрерывной калибровки недоступны.
settings-continuous_calibration-save_error = Не удалось сохранить настройки непрерывной калибровки.
settings-continuous_calibration-debug-report = Диагностический отчёт
settings-continuous_calibration-debug-copied = Скопировано
settings-continuous_calibration-debug-copy_requested = Копирование запрошено
settings-continuous_calibration-debug-copy_failed = Не удалось скопировать. Выделите отчёт, чтобы скопировать его вручную.
settings-continuous_calibration-debug-no_corrections = Коррекции трекеров ещё не зафиксированы.
settings-continuous_calibration-recorder-get_into_position = Примите позу
settings-continuous_calibration-recorder-cancelled = Запись позы отменена.
settings-continuous_calibration-recorder-unavailable = Запись позы недоступна.
settings-continuous_calibration-recorder-already_running = Запись позы уже выполняется.
settings-continuous_calibration-recorder-start_error = Не удалось начать запись позы.
settings-continuous_calibration-recorder-cancel_error = Не удалось отменить запись позы.
tracking_checklist-checking = Проверка настройки отслеживания…
tracking_checklist-status-checking = Проверка
tracking_checklist-status-clear = Действий не требуется
tracking_checklist-status-required = Обязательно
tracking_checklist-status-blocked = Заблокировано предыдущим шагом
tracking_checklist-status-warning = Рекомендуется
tracking_checklist-muted_session = Скрыто на этот сеанс
tracking_checklist-muted_permanent = Скрыто навсегда
tracking_checklist-mute_session = Скрыть на этот сеанс
tracking_checklist-mute_permanent = Скрыть навсегда
tracking_checklist-muted_steps = Скрытые шаги ({ $count })
tracking_checklist-muted_empty = Нет скрытых шагов.
tracking_checklist-permanent_unavailable = Постоянное скрытие недоступно. Скрытие на сеанс действует до его завершения.
tracking_checklist-error-open_network = Не удалось открыть сетевые настройки.
tracking_checklist-error-run_action = Не удалось выполнить это действие.
tracking_checklist-error-save_mute = Не удалось сохранить скрытие этого пункта.
vr_mode-unavailable_count = Недоступно: { $count }
vr_mode-status_summary = Сводка состояния трекеров
onboarding-assign_trackers-update_error = Не удалось обновить назначения трекеров.
onboarding-assign_trackers-stale = Трекер или активный профиль изменился. Выберите трекер заново.
onboarding-assign_trackers-replace_title = Заменить трекер, назначенный на «{ $part }»?
onboarding-assign_trackers-replace_desc = Назначение с { $tracker } будет снято.
onboarding-assign_trackers-replace_confirm = Заменить трекер
onboarding-assign_trackers-changed = Назначенный трекер изменился. Выберите часть тела заново.
onboarding-assign_trackers-reset_desc = Назначение со всех трекеров будет снято.
onboarding-save_error = Не удалось сохранить настройку. Попробуйте ещё раз.
onboarding-confirm_error = Не удалось открыть подтверждение настройки.
onboarding-wifi-unavailable = Настройка Wi-Fi по USB недоступна в этом сеансе.
onboarding-wifi-generic_error = Не удалось настроить трекер по USB.
onboarding-wifi-password_min = Введите не менее 8 байт или оставьте пароль пустым для открытой сети.
calibration-unit-metric = Метрические (см)
calibration-unit-imperial = Имперские (футы, дюймы)
calibration-height-measure_vr = Измерить в VR
calibration-height-measured = Рост измерен и применён.
calibration-height-no_progress = Запрошена калибровка роста. Текущий прогресс пока не поступает.
calibration-height-manual = Ввести рост вручную
calibration-height-feet = Футы
calibration-height-inches = Дюймы
calibration-height-cm = Сантиметры
calibration-height-apply = Применить рост
calibration-height-unavailable = Применение введённого роста недоступно в этом сеансе.
calibration-height-devices_required = Чтобы измерить рост в VR, подключите шлем и хотя бы один контроллер с отслеживанием положения.
calibration-height-replace_title = Заменить пользовательские пропорции тела?
calibration-height-replace_desc = Масштабирование по росту заменит ваши пользовательские длины костей пропорциями, рассчитанными по росту.
calibration-height-replace_confirm = Заменить пропорции
calibration-height-apply_error = Не удалось применить ваш рост.
calibration-height-start_error = Не удалось начать калибровку роста.
calibration-height-cancel_error = Не удалось отменить калибровку роста.
calibration-height-standing = Рост в положении стоя
calibration-height-eye = Высота глаз в положении стоя
calibration-height-estimated = Расчётное значение
calibration-height-manual_source = Введено вручную
calibration-height-measured_source = Измерено в VR
calibration-height-unknown = Источник неизвестен
calibration-height-from_skeleton = По скелету
calibration-height-tip = Изменения сохраняются автоматически. Длины костей не изменятся, пока вы не пересчитаете масштаб.
calibration-height-clear = Очистить значение роста стоя
calibration-height-save = Сохранить показанное значение
calibration-height-scale_standing = Масштабировать по росту стоя
calibration-height-scale_eye = Масштабировать по высоте глаз
calibration-height-scale_warning = Длины костей будут заново рассчитаны по вашему росту в положении стоя. Измеренные и введённые вручную значения высоты глаз не изменятся.
calibration-height-reset_title = Сбросить длины костей?
calibration-height-eye_saved = Высота глаз измерена. Длины костей не изменились.
calibration-height-skeleton = Высота скелета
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
calibration-height-adopt_skeleton_eye = Использовать высоту глаз скелета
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
calibration-autobone-keep_skeleton = Сохранить высоту скелета
calibration-autobone-keep_desc = Отключите эту настройку, чтобы оценить высоту глаз по движениям. Ваш рост в положении стоя не изменится.
calibration-autobone-eye_updated = Нажмите «Применить», чтобы сохранить расчётную высоту глаз: { $heightCm } см.
calibration-autobone-eye_fallback = Движений было недостаточно для оценки высоты глаз. Значение не изменилось.
calibration-proportions-grouped = Группы / соотношения
calibration-proportions-precise = Точные длины
calibration-proportions-adjust_ratios = Настроить соотношения: { $group }
calibration-proportions-ratios_desc = Изменение соотношения перераспределяет остальные длины в этой группе, не меняя её общую длину.
calibration-proportions-reset_title = Сбросить пропорции тела?
calibration-proportions-reset_desc = Ваши пользовательские длины костей будут заменены значениями по умолчанию для указанного роста.
calibration-proportions-reset_button = Сбросить по умолчанию…
calibration-proportions-import = Импортировать JSON…
calibration-proportions-export = Экспортировать JSON…
calibration-proportions-empty = Для активного профиля не переданы замеры тела.
calibration-proportions-grouped_hint = Настройте общую длину группы или соотношение её отдельных частей.
calibration-proportions-precise_hint = Введите отдельные замеры в сантиметрах.
calibration-proportions-editing_unavailable = Редактирование замеров недоступно в этом сеансе.
calibration-proportions-save_error = Не удалось сохранить этот замер.
calibration-proportions-reset_error = Не удалось сбросить пропорции тела.
calibration-proportions-import_error = Не удалось импортировать body-proportions.json.
calibration-proportions-export_error = Не удалось экспортировать body-proportions.json.
calibration-proportions-export_title = Экспорт пропорций тела
calibration-proportions-export_format = Формат экспорта
calibration-proportions-export_format_current = Текущий скелет
calibration-proportions-export_format_v21 = v21 (старый)
calibration-proportions-export_saved = Сохранено в { $path }.
calibration-proportions-import_applied = Пропорции тела применены.
calibration-proportions-import_converted = Пропорции тела преобразованы и применены. Старые смещения головы, контроллеров и трекеров не имеют аналогов; вместо них используется геометрия текущего скелета.
calibration-proportions-export_v21_note = v21 объединяет сегменты талии и высоту лодыжки в старые длины. Отдельные пропорции талии и точки вращения лодыжек не сохраняются.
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
calibration-autobone-unavailable_desc = Слой совместимости переписанного сервера (этап 1) сообщает о доступности AutoBone, но не запускает его. Запись поз и полная оптимизация в несколько эпох запланированы на этап 2.
calibration-autobone-alternative = Масштабируйте скелет по росту или настройте отдельные замеры вручную.
calibration-autobone-scaled = Масштабированные пропорции
calibration-autobone-readiness-title = Готовность трекеров
calibration-autobone-intro = Если колени направлены не туда, сначала откалибруйте крепление. Неверно указанный рост искажает оценки.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Все необходимые трекеры передают данные и готовы к записи.
calibration-autobone-readiness-not_ready = Для AutoBone требуются активный VR-шлем или трекер головы (Driver / OSC), трекер туловища, а также трекеры бёдер и голеней обеих ног. Скелеты VMC не поддерживаются.
calibration-autobone-readiness-head_pos = Позиция головы
calibration-autobone-readiness-head_rot = Поворот головы
calibration-autobone-readiness-torso = Трекер туловища
calibration-autobone-readiness-legs = Бёдра и голени
calibration-autobone-readiness-paused = Возобновите отслеживание перед запуском AutoBone.
calibration-autobone-readiness-busy = Сначала дождитесь завершения калибровки роста или крепления трекеров.
calibration-autobone-preserve_height-label = Сохранять текущий рост стоя
calibration-autobone-preserve_height-desc = По умолчанию заданный рост остаётся фиксированным. Отключите этот параметр, чтобы AutoBone также оценивал рост, если записанные движения дают для этого достаточно данных.
calibration-autobone-guide-title = Порядок записи (40 секунд)
calibration-autobone-guide-step_1 = 1. Стойте прямо и смотрите перед собой 4 секунды.
calibration-autobone-guide-step_2 = 2. Не отрывайте стопы от пола. Слегка присядьте, потянитесь по очереди к каждому колену и снова присядьте.
calibration-autobone-guide-step_3 = 3. Вернитесь в исходную позу и не двигайтесь до конца отсчёта.
calibration-autobone-start = Начать запись
calibration-autobone-recording-title = Запись движений
calibration-autobone-cue-timer = Осталось { $seconds } с
calibration-autobone-recording-knees = Дважды присядьте на удобную глубину. Каждый раз полностью выпрямляйтесь.
calibration-autobone-recording-left = Слегка повернитесь влево и потянитесь к левому колену. Выпрямитесь.
calibration-autobone-recording-right = Слегка повернитесь вправо и потянитесь к правому колену. Выпрямитесь.
calibration-autobone-recording-lower = Если вам удобно, опустите таз чуть ниже и выпрямитесь.
calibration-autobone-recording-repeat = Ещё два раза слегка присядьте. Не отрывайте пятки от пола.
calibration-autobone-recording-return = Вернитесь в исходную позу. Не двигайтесь, даже если завершаете запись досрочно.
calibration-autobone-recording-phase-startNeutral = Встаньте прямо и смотрите перед собой.
calibration-autobone-recording-phase-endNeutral = Вернитесь в нейтральную стойку и не двигайтесь…
calibration-autobone-recording-timer = { $elapsed } / { $total } с
calibration-autobone-recording-frames =
    { $frames ->
    [one] { $frames } синхронизированный кадр
    [few] { $frames } синхронизированных кадра
    [many] { $frames } синхронизированных кадров
    *[other] { $frames } синхронизированных кадров
    }
calibration-autobone-recording-coverage = ΔY головы { $hmdCm } см · Сгиб коленей { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Завершить досрочно
calibration-autobone-processing-title = Оптимизация пропорций тела
calibration-autobone-processing-step = Итерация { $step } / { $total } · RMS лодыжек { $rmsCm } см
calibration-autobone-review-title = Проверка расчётов AutoBone
calibration-autobone-review-weak = Некоторые длины рассчитаны по типичным пропорциям или достигли предельных значений. Если они неверны, проверьте рост и крепления и повторите запись.
calibration-autobone-review-subtitle = Чем меньше скользят стопы, тем лучше пропорции подходят для этой записи. Проверьте длины перед применением. Профиль пока не изменён.
calibration-autobone-review-contact = Расчётное положение лодыжек менялось. Если стопы оставались на месте, проверьте и примените новые длины. Если вы сделали шаг, повторите запись.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Скольжение стоп в чистой FK (эта запись)
calibration-autobone-metric-fk_slide-value = { $beforeCm } см → { $afterCm } см
calibration-autobone-metric-ankle_shift-label = Оценка смещения лодыжек (модель с фиксированной высотой лодыжки)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } см → { $afterCm } см (p90 { $p90Cm } см)
calibration-autobone-metric-samples-label = Охват записи
calibration-autobone-metric-samples-value =
    { $total ->
    [one] { $usable } / { $total } кадр
    [few] { $usable } / { $total } кадра
    [many] { $usable } / { $total } кадров
    *[other] { $usable } / { $total } кадров
    } · { $bands ->
    [one] { $bands } сегмент позвоночника
    [few] { $bands } сегмента позвоночника
    [many] { $bands } сегментов позвоночника
    *[other] { $bands } сегментов позвоночника
    }
calibration-autobone-height-updated = Расчётный рост стоя: { $heightCm } см (будет сохранён при применении).
calibration-autobone-height-fallback = Рост стоя остался без изменений, так как в этой записи высота глаз ограничена недостаточно точно.
calibration-autobone-support-dataDriven = По данным
calibration-autobone-support-bandCoupled = Связано в сегменте
calibration-autobone-support-priorGuided = По априорной модели
calibration-autobone-support-clamped = Ограничено пределом
calibration-autobone-estimate-delta = { $prevCm } см → { $nextCm } см ({ $deltaCm } см)
calibration-autobone-apply = Применить пропорции
calibration-autobone-redo = Записать снова
calibration-autobone-discard = Отклонить
calibration-autobone-applied = Пропорции AutoBone применены к вашему профилю.
calibration-autobone-retry = Повторить
calibration-autobone-dismiss = Закрыть
calibration-autobone-action_error = Не удалось выполнить это действие AutoBone.
calibration-autobone-failure-title = Не удалось завершить AutoBone
calibration-autobone-failure-WorkerUnavailable = Фоновый обработчик AutoBone недоступен.
calibration-autobone-failure-MissingTrackers = Во время записи обязательные трекеры головы, туловища или ног перестали передавать данные.
calibration-autobone-failure-InterruptedByReset = Запись была прервана сбросом скелета.
calibration-autobone-failure-InterruptedByPause = Запись была прервана из-за паузы отслеживания.
calibration-autobone-failure-InterruptedByConfigChange = Работа AutoBone прервана из-за изменения настроек профиля или назначений трекеров.
calibration-autobone-failure-SourceChanged = Один или несколько источников трекеров изменились или переподключились во время записи.
calibration-autobone-failure-HmdTrackingUnstable = Отслеживание шлема резко сместилось; проверьте стабильность отслеживания и повторите попытку.
calibration-autobone-failure-InsufficientData = Захвачено недостаточно синхронизированных кадров.
calibration-autobone-failure-InsufficientMovement = Обнаружено недостаточно движений приседания, сгибания коленей или наклонов туловища.
calibration-autobone-failure-HighResidual = Не удалось достаточно точно подобрать пропорции для записанных движений. Проверьте указанный рост и крепление ремешков.
calibration-autobone-failure-FkRegression = По расчётам, с новыми длинами стопы будут скользить сильнее. Проверьте указанный рост и крепление ремешков.
calibration-autobone-failure-InfeasibleBounds = Записанная геометрия противоречит физическим пределам длины костей.
calibration-autobone-failure-NumericalFailure = При оптимизации возникли численно неустойчивые значения.
calibration-autobone-failure-Cancelled = Калибровка AutoBone отменена.
calibration-autobone-failure-WorkerFailed = Произошёл непредвиденный сбой фонового обработчика AutoBone.
calibration-mounting-blocker-full_reset = Встаньте прямо, смотрите вперёд и выполните полный сброс перед началом калибровки крепления.
calibration-mounting-blocker-no_trackers = Подключите и назначьте хотя бы один активный трекер перед калибровкой крепления.
calibration-mounting-blocker-positional_head = Для калибровки шагом требуется шлем или головной трекер с позиционным отслеживанием.
calibration-mounting-auto_hint = Запустите обратный отсчёт и удерживайте позу до его завершения.
calibration-mounting-fingers = Держите запястья прямо и вытяните пальцы в одну линию с предплечьями.
calibration-mounting-toes = Выпрямите пальцы ног и прижмите их к полу. Не подгибайте их.
glove_calibration-title = Калибровка перчаток
glove_calibration-prepare = Сначала выполните полный сброс и откалибруйте крепление трекеров на пальцах. В обоих следующих шагах участвуют все отслеживаемые кисти.
glove_calibration-trackers = Подключите трекер запястья и хотя бы один трекер пальца на той же руке. Проверьте их назначение и состояние отслеживания.
glove_calibration-open-hint = 1 из 2. Раскройте ладони и выпрямите пальцы. Не двигайтесь до конца обратного отсчёта.
glove_calibration-open = Записать раскрытые ладони
glove_calibration-fist-hint = 2 из 2. Сожмите кулаки и не разжимайте их до конца обратного отсчёта. После этого калибровка сохранится.
glove_calibration-fist = Записать сжатые кулаки и сохранить
glove_calibration-clear-hint = Удалить из этого профиля сохранённую калибровку перчаток для обеих рук? Обе позы придётся записать заново.
glove_calibration-clear = Удалить калибровку
glove_calibration-cleared = Калибровка перчаток удалена.
glove_calibration-saved = Калибровка перчаток применена. Для временных трекеров она действует только до конца текущего сеанса.
glove_calibration-recapture = Заново запишите раскрытые ладони. Для обеих поз используйте одни и те же трекеры.
glove_calibration-bend = Пальцы согнуты недостаточно. Сожмите кулаки крепче и попробуйте ещё раз.
calibration-mounting-front = Спереди
calibration-mounting-side = Сбоку
calibration-mounting-feet_detail = Стопы крупным планом
calibration-mounting-alignment = Смотрите прямо перед собой. Поставьте стопы на ширине бёдер. Держите колени на таком же расстоянии друг от друга и направьте их в ту же сторону, что и носки.
calibration-mounting-live = Ваша поза
calibration-mounting-step_hint = Перед началом стойте неподвижно лицом вперёд. Затем сделайте один шаг прямо вперёд, остановитесь и не двигайтесь, пока вычисляется ориентация трекеров.
calibration-mounting-step_start = Начать калибровку шагом
calibration-mounting-step_canceled = Калибровка шагом отменена.
calibration-mounting-step_no_progress = Запрошена калибровка шагом. Текущий прогресс пока не поступил.
calibration-mounting-manual-no_orientation = Ориентация не передана
calibration-mounting-manual-hint = Используйте клавиши со стрелками при фокусе на направлении или введите свой угол.
calibration-mounting-manual-gamepad_hint = Используйте клавиши со стрелками или крестовину геймпада для выбора направления. Подтвердите для применения.
calibration-mounting-manual-custom_yaw = Свой угол рыскания (градусы)
calibration-mounting-manual-apply = Применить ориентацию
calibration-mounting-manual-keep = Сохранять эту ориентацию при калибровке позой или шагом
calibration-mounting-manual-fixed = Ориентация закреплена
calibration-mounting-manual-unfixed = Не зафиксировано
calibration-mounting-manual-fixed_hint = Калибровка позой и шагом пропустит этот трекер.
calibration-mounting-manual-unfixed_hint = Калибровка позой или шагом может обновить эту ориентацию.
calibration-mounting-manual-assign_first = Назначьте трекер на часть тела, чтобы изменить его крепление.
calibration-mounting-manual-lock_current = Зафиксировать текущую ориентацию
calibration-mounting-manual-unlock = Снять фиксацию
calibration-mounting-manual-unavailable = Изменение ориентации крепления недоступно в этом сеансе.
calibration-mounting-manual-save_error = Не удалось сохранить ориентацию крепления.
calibration-mounting-select_error = Не удалось выбрать способ калибровки крепления.
tracker-detail-unavailable = Трекер больше недоступен
tracker-detail-hardware_radio = Аппаратная часть и радиосвязь
tracker-detail-voltage = Напряжение батареи
tracker-detail-charging = Заряжается
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Сначала включите использование магнитометра в настройках трекера.
tracker-detail-save_offset = Сохранить смещение
tracker-detail-forget_unavailable = Удаление Wi-Fi-устройств недоступно.
tracker-detail-extra_unavailable = Дополнительные элементы управления трекером недоступны.
tracker-detail-info_error = Не удалось загрузить информацию о трекере.
tracker-detail-telemetry_error = Не удалось загрузить телеметрию трекера.
dongle-detail-unavailable = Донгл больше недоступен
dongle-detail-save_name = Сохранить название
dongle-detail-rename_unavailable = Переименование этого донгла недоступно.
dongle-detail-info_error = Не удалось загрузить информацию о донгле.
dongle-detail-paired_unavailable = Сведения о сопряжённых трекерах недоступны.
dongle-detail-telemetry_error = Не удалось загрузить телеметрию приёмника.
dongle-detail-tracker_details = Сведения о трекере
firmware-update-title = Обновление прошивки
firmware-update-description = Обновляйте совместимые трекеры по Wi-Fi или USB. Не отключайте питание и соединение до завершения обновления.
firmware-update-unavailable = Обновление прошивки недоступно на этом хосте.
firmware-update-available = Доступные обновления
firmware-update-checking = Проверка совместимых версий для подключённых трекеров…
firmware-update-none = Для подключённых трекеров нет совместимых обновлений.
firmware-update-local_file = Выбрать локальную прошивку (.bin)…
firmware-update-local_selected = Выбранный образ: { $name }
firmware-update-unknown_version = Неизвестная версия
firmware-update-version_change = { $current } → { $available }
firmware-update-queue_selected = Добавить выбранные в очередь
firmware-update-queue_title = Очередь обновлений
firmware-update-retry = Повторить
firmware-transport-ota = ESP OTA (TCP-порт { $port })
firmware-transport-serial = Последовательный порт ({ $port })
firmware-stage-queued = В очереди
firmware-stage-downloading = Загрузка прошивки
firmware-stage-connecting = Подключение
firmware-stage-authenticating = Аутентификация
firmware-stage-waiting-for-bootloader = Ожидание загрузчика
firmware-stage-uploading = Отправка
firmware-stage-verifying = Проверка прошивки
firmware-stage-rebooting = Перезагрузка трекера
firmware-stage-provisioning = Настройка Wi-Fi
firmware-stage-complete = Завершено
firmware-stage-failed = Ошибка
firmware-tool-intro = Соберите или выберите прошивку для платы и IMU вашего трекера, затем прошейте её через поддерживаемое подключение.
firmware-tool-unavailable = Сборка и прошивка недоступны на этом хосте.
firmware-tool-step-configure = Настройка
firmware-tool-step-build = Сборка
firmware-tool-step-target = Выбор устройства
firmware-tool-step-flash = Прошивка
firmware-tool-current = (текущий)
firmware-tool-board_imu = Плата и IMU
firmware-tool-loading_sources = Загрузка источников прошивок…
firmware-tool-reload_sources = Перезагрузить источники прошивок
firmware-tool-no_sources = Нет доступных источников прошивок.
firmware-tool-choose_source = Выберите источник прошивки
firmware-tool-choose_board = Выберите плату
firmware-tool-choose_imu = Выберите IMU
firmware-tool-build_button = Собрать прошивку
firmware-tool-select_local_bin = Выбрать локальный образ .bin…
firmware-tool-back_configure = Назад к настройке
firmware-tool-retry_build = Повторить сборку
firmware-tool-choose_device = Выберите устройство
firmware-tool-built_image = Собранный образ: { $label }
firmware-tool-no_targets = Совместимые устройства не найдены. Подключите плату по USB или включите трекер с поддержкой OTA.
firmware-tool-boot_button_hint = Перед прошивкой переведите плату в режим загрузчика с помощью кнопки Boot.
firmware-tool-unknown_board_hint = Невозможно определить тип платы через этот порт. Убедитесь, что подключённая плата соответствует выбранному образу.
firmware-tool-wifi_after_flash = Настроить Wi-Fi после прошивки
firmware-tool-wifi_usb_hint = Учётные данные отправляются на трекер по USB, а не в службу сборки.
firmware-tool-keep_powered = Не отключайте питание и не отсоединяйте устройство во время прошивки.
firmware-tool-change_config = Изменить конфигурацию
firmware-tool-flash_wifi = Прошить по Wi-Fi
firmware-tool-flash_usb = Прошить по USB
firmware-tool-retry_flash = Повторить прошивку
firmware-tool-build_another = Собрать другой образ

# Diagnostic charts

charts-history_window = Окно истории
charts-now = Сейчас
charts-no_samples = В этом окне нет отсчётов
charts-latest_samples = Последние отсчёты
charts-seconds_ago = { $seconds } с назад
charts-telemetry_unavailable = Телеметрия в реальном времени недоступна
charts-telemetry_waiting = Ожидание телеметрии трекера
charts-receiver_unavailable = Телеметрия приёмника недоступна
charts-receiver_waiting = Ожидание телеметрии приёмника
charts-rotation_euler = { $label } (углы Эйлера)
charts-gyro_mag = Гироскоп / магнитометр
charts-radio_rssi_loss = RSSI радиосигнала / потери
charts-min_max = Мин/Макс
charts-series_loss = Потери
charts-column_gap = Разрыв
charts-packet_gaps = Разрывы и потери пакетов
charts-no_receiver_history = Нет истории приёмника
charts-no_gaps = В этом окне разрывы не зафиксированы
charts-gaps_summary =
    { $count ->
    [one] { $count } разрыв в этом окне · Короткие столбцы: задержка · Высокие столбцы: потеря
    [few] { $count } разрыва в этом окне · Короткие столбцы: задержка · Высокие столбцы: потеря
    [many] { $count } разрывов в этом окне · Короткие столбцы: задержка · Высокие столбцы: потеря
    *[other] { $count } разрывов в этом окне · Короткие столбцы: задержка · Высокие столбцы: потеря
    }
charts-packets_dropped = потеряно: { $count }
charts-no_confirmed_loss = подтверждённой потери пакетов нет
charts-gap_timeline_label = Шкала разрывов пакетов. Используйте клавиши со стрелками для просмотра событий.
charts-observed_outage = зафиксированный обрыв
tracker-detail-assign_error = Не удалось изменить назначение трекера.
tracker-detail-mag_error = Не удалось изменить использование магнитометра.
tracker-detail-offset_error = Не удалось сохранить смещение кости.
tracker-detail-forget_error = Не удалось забыть Wi-Fi-трекер.
tracker-detail-mag_unsupported = У этого трекера нет магнитометра.
dongle-detail-rename_error = Не удалось переименовать донгл.
calibration-mounting-calibrate_error = Не удалось откалибровать крепление.
calibration-mounting-full_reset_error = Не удалось выполнить полный сброс.
calibration-mounting-countdown = Обратный отсчёт калибровки крепления
calibration-mounting-stand_upright_hint = Перед нажатием встаньте прямо и смотрите вперёд.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Сбросить по умолчанию
preview-enable_render = Включить рендеринг
preview-hidden_click_to_enable = Нажмите, чтобы снова включить 3D-предпросмотр
tracker-rotation-raw = Исходное вращение
tracker-rotation-output = Выходное вращение
tracker-settings-model_preview-hide = Скрыть
tracker-settings-model_preview-show = Показать 3D-предпросмотр
widget-skeleton_visualizer-pause = Пауза
widget-skeleton_visualizer-resume = Продолжить
onboarding-assign_trackers-undo = Отменить
onboarding-assign_trackers-reset_confirm_count = Назначение будет снято со всех трекеров ({ $count }). Вы сможете сразу отменить это действие.
onboarding-assign_trackers-reset_undone = Предыдущие назначения восстановлены.

# SlimeVR Config Import & Serial Console Controls
official-import-title = Импорт из SlimeVR
official-import-description = Импорт пропорций тела, назначения и ориентации трекеров, настройки непрерывной калибровки и выходов OSC/VMC. Для SlimeVR v21 (отдельная версия или Steam) выберите vrconfig.yml, для отдельной версии v22 — папку настроек с файлом global.json.
official-import-rescan = Повторить сканирование
official-import-choose_file = Выбрать файл…
official-import-file_too_large = Выбранный файл настроек слишком велик для чтения.…
official-import-mode-new_profile = Импортировать в новый профиль
official-import-mode-new_profile_desc = Создать отдельный импортированный профиль и переключиться на него, не перезаписывая активный профиль.
official-import-profile_name = Имя нового профиля
official-import-profile_name_placeholder = импортированный
official-import-detected_heading = Обнаруженные установки SlimeVR
official-import-detected_scanning = Сканирование стандартных папок конфигурации SlimeVR…
official-import-detected_empty = В стандартных расположениях не обнаружены папки конфигурации SlimeVR. Выберите файл vrconfig.yml или JSON-файл v22, либо введите путь к папке ниже.
official-import-badge-classic = vrconfig.yml (формат { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = Импортировать
official-import-path_placeholder = Путь к vrconfig.yml или папке конфигурации SlimeVR v22…
official-import-import_path = Путь импорта
official-import-summary-height = Рост { $heightCm } см (пользовательских костей: { $bones })
official-import-summary-bones_only = пользовательских костей: { $bones }
official-import-summary-trackers = назначено трекеров: { $assigned }/{ $total }
official-import-result-title = Импортировано в профиль настроек «{ $settingsProfile }» и профиль пользователя «{ $userProfile }»
official-import-serial-autoscroll = Автопрокрутка
official-import-serial-copy = Копировать
official-import-serial-copied = Скопировано
official-import-serial-set_wifi = Настроить Wi-Fi…
official-import-serial-wifi_title = Настройка Wi-Fi трекера
official-import-serial-wifi_desc = Отправить учётные данные сети Wi-Fi по USB (Serial) на подключённый ESP-трекер.
official-import-serial-wifi_ssid = Имя сети (SSID)
official-import-serial-wifi_password = Пароль

# First-close tray choice & desktop preferences
tray_first_close-title = Закрыть { -app-name }?
tray_first_close-description = Выберите действие при закрытии окна { -app-name }. Вы сможете изменить это позже в разделе «Настройки → Поведение → Поведение при закрытии».
tray_first_close-minimize = Свернуть в трей
tray_first_close-quit = Выйти из { -app-name }
tray_first_close-remember = Запомнить мой выбор
settings-interface-behavior-close_behavior = Действие при закрытии
settings-interface-behavior-close_behavior-description = Выберите действие при нажатии кнопки закрытия главного окна.
settings-interface-behavior-close_behavior-ask = Спрашивать каждый раз
settings-interface-behavior-close_behavior-minimize = Сворачивать в трей
settings-interface-behavior-close_behavior-quit = Закрывать сразу
settings-sidebar-about = О программе
settings-sidebar-about_updates = О программе и обновления
settings-about-description = Сведения о проекте, обновления приложения, данные о сборке, отказ от ответственности и лицензии.
settings-about-project = Проект
settings-about-build_time = Время сборки
settings-about-git_sha = Коммит сборки (SHA)
settings-about-disclaimer-title = Отказ от ответственности
settings-about-disclaimer-body = { -app-name } является изменённой версией SlimeVR Server, написанной заново и выпущенной под другим названием. Это сторонняя версия, которая не связана со SlimeVR, не одобрена и не поддерживается им. SlimeVR не несёт ответственности за проблемы с этой версией; сообщайте о них разработчикам этого проекта. Все соответствующие названия и товарные знаки принадлежат их владельцам.
settings-interface-behavior-gamepad_navigation = Навигация с геймпада
settings-interface-behavior-gamepad_navigation-description = Разрешить управление интерфейсом { -app-name } с помощью подключённых геймпадов.
settings-sidebar-maintenance = Обслуживание дополнений
settings-maintenance-description = Управляйте драйверами SteamVR, быстрыми командами контроллеров и инструментами обслуживания.
settings-maintenance-driver-title = Драйвер SteamVR OpenVR
settings-maintenance-driver-update_failed_title = Не удалось зарегистрировать драйвер SteamVR OpenVR
settings-maintenance-driver-update_running = Закройте SteamVR и выберите «{ firmware_tool-retry }», чтобы установить подходящую версию драйвера { -app-name }.
settings-maintenance-driver-update_missing = Конфигурация SteamVR не найдена. Запустите SteamVR один раз, затем закройте его и выберите «{ firmware_tool-retry }», чтобы приложение { -app-name } могло зарегистрировать драйвер.
settings-maintenance-driver-update_failed = Приложению { -app-name } не удалось обновить драйвер SteamVR.
settings-maintenance-driver-update_ignore = Игнорировать
settings-maintenance-driver-update_ignore_hint = Если SteamVR сейчас не нужен (например, при использовании OSC с автономным шлемом), выберите «{ settings-maintenance-driver-update_ignore }», чтобы пропустить регистрацию драйвера. Позже его можно зарегистрировать вручную в разделе { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register }.
settings-maintenance-driver-description = Управляйте встроенным драйвером { -bundled-driver-name } и переключайтесь между { -bundled-driver-name } и драйвером SlimeVR без прав администратора.
settings-maintenance-steamvr-runtime = Рантайм SteamVR
settings-maintenance-driver-rust = Встроенный драйвер ({ -bundled-driver-name })
settings-maintenance-driver-official = Драйвер SlimeVR
settings-maintenance-driver-conflict = Включены оба драйвера: { -bundled-driver-name } и драйвер SlimeVR. Переключитесь на один из них, чтобы избежать дублирования виртуальных трекеров.
settings-maintenance-driver-actions = Действия с драйвером
settings-maintenance-driver-actions-description = Если SteamVR сейчас запущен, изменения вступят в силу после его перезапуска.
settings-maintenance-driver-register = Зарегистрировать и включить
settings-maintenance-driver-unregister = Отменить регистрацию
settings-maintenance-driver-registered = Зарегистрирован
settings-maintenance-driver-version_bundled = Встроенный v{ $version }
settings-maintenance-driver-version_mismatch = Зарегистрирован v{ $registered } · Встроенный v{ $bundled }
settings-maintenance-driver-register_only = Зарегистрировать
settings-maintenance-driver-flatpak = Драйвер регистрируется при запуске как для обычной установки Steam, так и для Steam через Flatpak. Отмените регистрацию, чтобы отключить автоматическую регистрацию. Зарегистрируйте драйвер снова, чтобы включить её.
settings-maintenance-driver-possible_conflict = Зарегистрированы оба драйвера: { -bundled-driver-name } и драйвер SlimeVR. Включите только один из них в SteamVR, чтобы избежать дублирования трекеров.
settings-maintenance-driver-switch_rust = Использовать { -bundled-driver-name }
settings-maintenance-driver-switch_official = Переключиться на драйвер SlimeVR
settings-maintenance-state-running = Запущен
settings-maintenance-state-not_running = Не запущен
settings-maintenance-state-enabled = Включён
settings-maintenance-state-disabled = Отключён
settings-maintenance-state-blocked = Заблокирован
settings-maintenance-state-not_installed = Не установлен
settings-maintenance-bindings-title = Быстрые команды контроллеров SteamVR
settings-maintenance-bindings-status = Служба быстрых команд
settings-maintenance-bindings-autostart = Включать автоматически при запуске SteamVR
settings-maintenance-bindings-autostart-description = В настройках привязок контроллеров SteamVR выберите { -app-name }, чтобы назначить кнопки для сброса, калибровки крепления и приостановки отслеживания.
settings-maintenance-bindings-actions = Расширенная диагностика
settings-maintenance-bindings-start = Запустить
settings-maintenance-bindings-stop = Остановить
settings-maintenance-bindings-restart = Перезапустить
settings-maintenance-bindings-disable = Отключить
settings-maintenance-bindings-state-running = Запущен
settings-maintenance-bindings-state-waiting_for_steamvr = Ожидание SteamVR
settings-maintenance-bindings-state-stopped = Остановлен
settings-maintenance-bindings-state-disabled = Отключён
settings-maintenance-bindings-state-failed = Сбой
settings-maintenance-bindings-retry-paused = Автоматические попытки прекращены. Чтобы попробовать снова, перезапустите службу быстрых команд или SteamVR.
settings-maintenance-bindings-unresponsive = OpenVR не отвечает. Если проблема не исчезнет, перезапустите { -app-name }.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR не запущен. Быстрые команды включатся автоматически при запуске SteamVR.
settings-maintenance-bindings-feedback-steamvr_required = Чтобы включить быстрые команды вручную, сначала запустите SteamVR.
settings-maintenance-tools-title = Инструменты обслуживания системы
settings-maintenance-tools-description = Исключения брандмауэра Windows и драйверы ESP USB-to-Serial требуют прав администратора и запускаются в отдельном видимом окне консоли, чтобы избежать скрытого повышения прав и ложных срабатываний антивируса.
settings-maintenance-tools-external = Внешние инструменты
settings-maintenance-tools-external-description = Запустите встроенную интерактивную консоль инструментов или откройте папку приложения.
settings-maintenance-tools-open_script = Открыть консоль инструментов
settings-maintenance-tools-open_app_dir = Открыть папку приложения
settings-maintenance-backup-title = Резервное копирование и восстановление
settings-maintenance-backup-mobile_title = Резервная копия конфигурации
settings-maintenance-backup-description = Экспортируйте профили, назначения трекеров и настройки приложения в переносной .zip-архив или восстановите предыдущую копию.
settings-maintenance-backup-mobile_description = Восстановите профили, назначения трекеров и настройки приложения из переносной резервной копии .zip, созданной на компьютере.
settings-maintenance-backup-include_media = Включать модели VRM и пользовательские звуки
settings-maintenance-backup-include_media-description = Добавляет сохранённые аватары VRM и пользовательские звуковые файлы в архив (увеличивает размер файла).
settings-maintenance-backup-actions = Архив конфигурации
settings-maintenance-backup-actions-description = Перед восстановлением автоматически сохраняется резервная копия текущих настроек.
settings-maintenance-backup-export = Экспортировать копию (.zip)
settings-maintenance-backup-import = Импортировать копию (.zip)
settings-maintenance-backup-save_title = Экспорт резервной копии настроек
settings-maintenance-backup-open_title = Импорт резервной копии настроек
settings-maintenance-backup-filter = Резервная копия настроек (.zip)
settings-maintenance-backup-too_large = Выбранная копия превышает лимит { $maxMb } МБ.
settings-maintenance-backup-exported = Экспортировано файлов: { $files } в { $path }.
settings-maintenance-backup-exported_count = Резервная копия настроек экспортирована (файлов: { $files }).
settings-maintenance-backup-import-confirm_title = Восстановить резервную копию настроек?
settings-maintenance-backup-import-confirm_body = Эта копия создана { $date } ({ -app-name } { $version }) и содержит файлов: { $files } (медиафайлов: { $media }). Текущие настройки будут автоматически сохранены перед восстановлением.
settings-maintenance-backup-import-confirm_action = Восстановить
settings-maintenance-backup-import-cancel = Отмена
settings-maintenance-backup-imported = Восстановлено файлов из резервной копии: { $files }. Резервная копия прежних настроек сохранена автоматически.
settings-maintenance-backup-imported_partial = Восстановлено файлов из резервной копии: { $files }, но часть записей локального хранилища приложения не удалось восстановить: { $error }. Резервная копия прежних настроек сохранена автоматически.
settings-maintenance-unregister_all-title = Отменить регистрацию всех системных интеграций
settings-maintenance-unregister_all-description = Подготавливает установку к удалению: отменяет регистрацию драйвера SteamVR, отключает автозапуск со SteamVR, отключает запуск при входе в систему и безопасно удаляет файлы моста Flatpak. Калибровка, профили и пользовательские данные не удаляются.
settings-maintenance-unregister_all-description_login_only = Подготавливает установку к удалению: отключает запуск при входе в систему. Калибровка, профили и пользовательские данные не удаляются.
settings-maintenance-unregister_all-field = Очистка перед удалением
settings-maintenance-unregister_all-field-description = Удаляет регистрации в ОС и SteamVR, полностью сохраняя все личные данные и профили.
settings-maintenance-unregister_all-action = Удалить все интеграции
settings-maintenance-unregister_all-confirm_title = Отменить все системные интеграции?
settings-maintenance-unregister_all-confirm_body = Будет отменена регистрация драйвера OpenVR SteamVR, отключён запуск со SteamVR и при входе в систему, а каталоги моста Flatpak будут удалены при закрытом SteamVR. Ваши профили пользователя, калибровка и личные данные останутся нетронутыми.
settings-maintenance-unregister_all-confirm_body_login_only = Будет отключён запуск при входе в систему. Ваши профили пользователя, калибровка и личные данные останутся нетронутыми.
settings-maintenance-unregister_all-confirm_action = Отменить всё
settings-maintenance-unregister_all-success = Все системные интеграции отменены. Ваши профили, калибровка и личные данные не изменены.
settings-maintenance-unregister_all-partial = Некоторые системные интеграции не удалось отменить: { $details }. Остальные шаги выполнены, ваши личные данные не изменены.
settings-maintenance-unregister_all-failed = Не удалось отменить системные интеграции: { $details }. Ваши профили, калибровка и личные данные не изменены.
settings-maintenance-unregister_all-step-driver = Драйвер SteamVR
settings-maintenance-unregister_all-step-steamvr_autolaunch = Запуск со SteamVR
settings-maintenance-unregister_all-step-launch_at_login = Запуск при входе
settings-shortcuts-registration_failed = Не удалось зарегистрировать в системе одну или несколько глобальных горячих клавиш.
settings-interface-behavior-start_with_steamvr = Запускать со SteamVR
settings-interface-behavior-start_with_steamvr-description = Зарегистрировать { -app-name } как автозагружаемое оверлей-приложение SteamVR для автоматического запуска при старте SteamVR.
settings-interface-behavior-close_with_steamvr = Закрывать со SteamVR
settings-interface-behavior-close_with_steamvr-description = Автоматически закрывать { -app-name } после завершения работы SteamVR в ходе сеанса.
settings-interface-behavior-steamvr_overlay = Приложение оверлея SteamVR
settings-interface-behavior-steamvr_overlay-description = Панель SteamVR показывает окно { -app-name } с рабочего стола.
settings-interface-behavior-steamvr_tracker_alerts = Уведомления об отключении трекеров
settings-interface-behavior-steamvr_tracker_alerts-description = Показывать уведомление в VR, когда трекер отключается или снова подключается.
settings-interface-behavior-steamvr_hid_tracker_alerts = Включить трекеры HID
settings-interface-behavior-steamvr_low_battery_alerts = Уведомления о низком заряде трекеров
settings-interface-behavior-steamvr_calibration_guide = Руководство по калибровке в VR
settings-interface-behavior-steamvr_calibration_guide-description = Показывать инструкции по калибровке в шлеме. Калибровку можно запустить с рабочего стола даже при отключённом оверлее.

## Windows installer
installer-group-steamvr = Интеграция со SteamVR:
installer-group-system = Системные параметры (для брандмауэра и ESP нужны права администратора):
installer-task-steamvr_keep = Оставить текущий драйвер SteamVR без изменений (безопасно при запущенном VR)
installer-task-steamvr_install = Установить / обновить и включить драйвер { -bundled-driver-name } (отключает драйвер SlimeVR при наличии)
installer-task-firewall = Добавить / обновить исключения брандмауэра Windows
installer-task-esp = Установить USB-драйверы ESP (только для Wi-Fi-трекеров, с приёмником не нужны)
installer-uninstall-title = Удаление { -app-name }
installer-uninstall-desc = Выберите дополнительные элементы для удаления вместе с { -app-name }. По умолчанию ваши настройки и данные калибровки сохраняются.
installer-uninstall-purge-label = Удалить все личные настройки и данные приложения
installer-uninstall-purge-hint = Удаляет профили калибровки, пропорции тела, модели VRM, установленные плагины и локальные данные в:
installer-uninstall-firewall-label = Удалить правила Брандмауэра Windows для { -app-name }
installer-uninstall-firewall-hint = Требуется подтверждение администратора. Отказ от запроса не отменит удаление.
installer-uninstall-continue = Удалить
installer-uninstall-purge-confirm = Вы уверены, что хотите безвозвратно удалить все настройки, профили калибровки, пропорции тела, модели VRM и плагины { -app-name }? Это действие нельзя отменить.

## Upstream parity & quality additions
settings-serial-clear_pairing = Сбросить сопряжение
settings-serial-clear_pairing-confirm = Сбросить сопряжение на { $tracker }?
settings-serial-clear_pairing-loss = Связи сопряжённых трекеров, сохранённые на этом устройстве, будут удалены.
home-sort-label = Сортировка трекеров
home-sort-default = По умолчанию (по устройству)
home-sort-body_part = Часть тела
home-sort-asc = По возрастанию
home-sort-desc = По убыванию
tracker-warmup-label = Термостабильность
tracker-warmup-startup_hold-short = Не двигайтесь ({ $secs } с)
tracker-warmup-startup_hold-detail = Удерживайте трекер неподвижно ещё { $secs } с для стабилизации смещения гироскопа после запуска.
tracker-warmup-cold_start-short = Холодный старт
tracker-warmup-cold_start-detail = Обнаружен холодный старт. Выключите трекер, дайте ему согреться до комнатной температуры и включите снова.
tracker-warmup-warming_up-short = Прогрев ({ $mins } м)
tracker-warmup-warming_up-detail = Стабильность температуры ещё не подтверждена (работает { $mins } мин). Только для справки; калибровка этого не ждёт.
tracker-warmup-stable-short = Температура стабильна
tracker-warmup-stable-detail = Температура IMU стабилизировалась (изменение < 0,5 °C). Только для справки.
settings-osc-vmc-avatar-add = Добавить VRM
settings-osc-vmc-avatar-remove = Удалить { $name }
settings-interface-appearance-date_format = Формат даты
settings-interface-appearance-date_format-description = Определяет отображение дат в журналах, разделе «О программе» и датах сборки прошивки.
settings-interface-appearance-date_format-auto = Автоматически ({ $sample })
settings-interface-sounds-custom_title = Пользовательские звуки
settings-interface-sounds-custom_description = Выберите собственные аудиофайлы (WAV, OGG, FLAC или MP3) для отдельных звуковых сигналов.
settings-interface-sounds-default = Встроенный по умолчанию
settings-interface-sounds-choose = Выбрать
settings-interface-sounds-preview = Прослушать звук
settings-interface-sounds-reset = Сбросить
settings-interface-sounds-slot-full_reset = Полный сброс
settings-interface-sounds-slot-yaw_reset = Горизонтальный сброс
settings-interface-sounds-slot-mounting_reset = Сброс крепления
settings-interface-sounds-slot-countdown = Тик обратного отсчёта
settings-interface-sounds-slot-tracking_pause = Приостановить трекинг
settings-interface-sounds-slot-tracking_play = Возобновить трекинг
settings-interface-sounds-slot-mew = Сигнал сброса
tracker-status-fallback = Резерв
tracker-detail-drift_rate = Скорость дрейфа рысканья
tracker-detail-mounting_axis_offset = Отклонение оси крепления
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Сохранять маршруты торса и ног при отключении
settings-routing-fallback-description = Сохраняет активными выходы SteamVR и VRChat OSC для цепочек торса и ног, пока в цепочке остаются активные соседние трекеры; для рук и локтей отключается автоматически в пользу IK игры.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Адаптивное сглаживание по скорости
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Уменьшает задержку сглаживания при быстрых движениях, сохраняя плавную фильтрацию в покое и при медленном движении.
settings-continuous_calibration-pause_not_upright-label = Приостанавливать центровку вне стояния и сидения
settings-continuous_calibration-pause_not_upright-description = Сохраняет блокировку в покое, но приостанавливает динамическую центровку рысканья при стоянии на коленях или лёжа.
settings-sidebar-diagnostics = Диагностика соединения
settings-diagnostics-description = Состояние соединения в реальном времени, частота телеметрии, потери пакетов, дрейф рысканья и журнал отключений или зависаний текущей сессии.
settings-diagnostics-summary-title = Сводка сессии
settings-diagnostics-uptime = Длительность сессии
settings-diagnostics-active = Активные трекеры
settings-diagnostics-fallback = Резервный режим
settings-diagnostics-drops = Обрывы и сбои
settings-diagnostics-trackers-title = Состояние соединения трекеров
settings-diagnostics-trackers-empty = В этой сессии трекеры ещё не обнаружены.
settings-diagnostics-unavailable = Диагностика соединения недоступна для текущего хоста.
settings-diagnostics-frozen = Завис
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Пинг { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Потери { $value }
settings-diagnostics-tracker-drops = { $count } обрывов
settings-diagnostics-events-title = События соединения в сессии
settings-diagnostics-events-count = Показаны последние { $count } событий
settings-diagnostics-events-empty = В этой сессии не зафиксировано отключений, таймаутов или зависаний.
settings-diagnostics-clear_events = Очистить события
settings-diagnostics-reason-disconnected = Отключён
settings-diagnostics-reason-timed_out = Таймаут
settings-diagnostics-reason-error = Ошибка
settings-diagnostics-reason-occluded = Перекрыт
settings-diagnostics-reason-frozen = Вращение зависло
settings-diagnostics-reason-reconnected = Переподключён
settings-about-licenses-title = Лицензии открытого ПО
settings-about-licenses-description = Просмотр лицензий этого проекта, уведомлений SlimeVR-Server, встроенных шрифтов и OpenVR SDK.
settings-about-licenses-show = Показать лицензии
settings-about-licenses-group-project = Этот проект
settings-about-licenses-group-upstream = Исходный проект и сторонние компоненты
settings-about-licenses-copy = Копировать
settings-about-licenses-copied = Скопировано
settings-about-licenses-close = Закрыть
settings-interface-appearance-fallback_font = Пользовательские резервные шрифты
settings-interface-appearance-fallback_font-description = Семейства шрифтов через запятую для отсутствующих символов после основного шрифта интерфейса. Оставьте пустым для значений по умолчанию.
settings-interface-appearance-fallback_font-placeholder = напр. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Правила udev USB / HID для Linux не найдены
linux_udev-banner-description = Приёмники SlimeNRF и USB-трекеры могут не открываться без правил udev в /etc/udev/rules.d.
linux_udev-banner-show_steps = Команда установки
linux_udev-banner-hide_steps = Скрыть команду
linux_udev-banner-dismiss = Скрыть
settings-section-prev = Предыдущий раздел настроек
settings-section-next = Следующий раздел настроек
settings-pull_next-hint = Потяните вверх, чтобы перейти к «{ $section }»
settings-pull_next-release = Отпустите, чтобы перейти к «{ $section }»
settings-pull_prev-hint = Потяните вниз, чтобы перейти к разделу «{ $section }»
settings-scroll_prev-hint = Продолжайте прокручивать вверх, чтобы перейти к разделу «{ $section }»
settings-scroll_next-hint = Продолжайте прокручивать вниз, чтобы перейти к разделу «{ $section }»
android-notification-connected = Подключено трекеров: { $count }
android-notification-idle = Трекеры не подключены · работает в фоне
android-notification-exit = Выход
android-notification-permission-title = Разрешение на фоновые уведомления
android-notification-permission-desc = Разрешите уведомления, чтобы Android показывал число подключённых трекеров и кнопку «Выход» во время работы { -app-name } в фоне.
android-notification-permission-status-granted = Разрешено
android-notification-permission-status-default = Не разрешено
android-notification-permission-status-denied = Заблокировано
android-notification-permission-request = Разрешить уведомления
android-notification-permission-open_settings = Открыть настройки приложения
tracker-status-ok-resting = OK (Покой)
tracker-status-ok-entering_sleep = OK (Переход в сон)
tracker-status-ok-calibrating = OK (Калибровка)
tracker-firmware-section-title = Состояние прошивки
tracker-firmware-tracker_rest = Покой трекера
tracker-firmware-fusion_rest = Покой фьюжна
tracker-firmware-power = Питание
tracker-firmware-calibration = Калибровка
tracker-firmware-rest-rest = Покой
tracker-firmware-rest-not_rest = Движение
tracker-firmware-rest-unknown = Неизвестно
tracker-firmware-fusion_rest-rest_detected = Покой
tracker-firmware-fusion_rest-not_rest_detected = Активен
tracker-firmware-fusion_rest-unknown = Неизвестно
tracker-firmware-fusion_rest-unavailable = Недоступно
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
tracker-firmware-cal-outcome-success = Успешно
tracker-firmware-cal-outcome-failed = Ошибка
tracker-firmware-cal-outcome-cancelled = Отменено
tracker-firmware-cal-outcome-skipped = Пропущено
tracker-firmware-cal-outcome-unknown = Неизвестно
charts-avg = Avg
charts-radio_window = Radio history window
common-unavailable = Unavailable
settings-continuous_calibration-bypass-label = Временно не применять поправки
settings-continuous_calibration-bypass-description = Временно приостанавливает применение накопленных поправок, не удаляя и не изменяя сохранённые значения калибровки, чтобы можно было сравнить позу без коррекции.
settings-continuous_calibration-status-badge-bypassed = Без поправок
settings-continuous_calibration-status-text-bypassed = Поправки временно не применяются; сохранённые значения калибровки остаются без изменений.
settings-continuous_calibration-tracker-bypassed = Без поправок
tracker-continuous_calibration-bypassed = Непрерывная калибровка: поправки не применяются
home-continuous_calibration_bypassed_banner = Поправки непрерывной калибровки временно не применяются. Нажмите, чтобы открыть настройки.
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Смещения для игр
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
game-offsets-description = Когда эта настройка включена, изменения сразу видны в игре. При отмене или выходе со страницы восстановятся сохранённые значения.
game-offsets-enabled = Использовать смещения в игре
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Настроить смещения для игр
game-offsets-hip = Таз
game-offsets-chest = Грудь
game-offsets-knee = Колени
game-offsets-elbow = Локти
game-offsets-foot = Ступни
game-offsets-link = Связать обе стороны
game-offsets-up = Вверх / вниз
game-offsets-forward = Вперёд / назад
game-offsets-knee-hint = Положительное смещение вверх приближает точку к тазу. Обе оси вращаются вместе с бедром.
game-offsets-elbow-hint = Положительное смещение вверх приближает точку к плечевому суставу. Обе оси вращаются вместе с плечом.
game-offsets-foot-hint = Отсчёт от конца сегмента стопы. Положительные значения сдвигают точку вверх или к пальцам ног.
game-offsets-torso-hint = Положительные значения сдвигают точку вверх или вперёд относительно торса.
game-offsets-reset = Сбросить эту точку
game-offsets-reset-pair = Сбросить обе стороны
game-offsets-apply = Сохранить смещения
game-offsets-original = Исходная точка
game-offsets-draft = Предпросмотр
game-offsets-live = В реальном времени
game-offsets-front = Спереди
game-offsets-side = Сбоку
game-offsets-lift = Колено поднято
game-offsets-example = Пример позы
game-offsets-detail = Крупный план
game-offsets-unrouted = Для этой точки не задан вывод в игру
game-offsets-invalid = Введите значение от −{ $cm } до +{ $cm } см.
game-offsets-failed = Не удалось применить смещения. Повторите попытку.
game-offsets-unavailable = Чтобы настроить смещения, подключитесь к серверу отслеживания.
game-offsets-saved = Смещения сохранены. Включите их для использования в игре.
game-offsets-recalibrate = Положение изменилось. Заново откалибруйте отслеживание всего тела в игре.
game-offsets-dirty = Несохранённые изменения
game-offsets-pick = Выберите точку на скелете или используйте кнопки выше.
game-offsets-proportions-enabled = Пропорции в игре
game-offsets-points-enabled = Смещения точек привязки
game-offsets-chain = Скелет в игре
game-offsets-arm = Пропорции рук
game-offsets-arm-length = Общая длина руки
game-offsets-elbow-shift = Положение локтя
game-offsets-arm-hint = Для режима Height в VRChat. Положительные значения укорачивают плечо и на столько же удлиняют предплечье. Запястье остаётся на месте.
game-offsets-arm-saved = Сохранено: { $percent } %
game-offsets-arm-reset = Сбросить пропорции рук
game-offsets-leg = Пропорции ног
game-offsets-knee-shift = Высота колена
game-offsets-hip-anchor = Опорная точка таза
game-offsets-hip-anchor-desc = 0 % Середина между суставами бёдер, 50 % Таз, 100 % Поясница. Выше 50 % трекер частично повторяет поворот поясницы.
game-offsets-hip-anchor-legs = Середина между суставами бёдер
game-offsets-hip-anchor-pelvis = Таз
game-offsets-hip-anchor-waist = Поясница
game-offsets-hip-anchor-custom = Свой вариант
game-offsets-hip-position = Положение опорной точки таза
game-offsets-chest-anchor = Опорная точка груди
game-offsets-chest-anchor-desc = Выберите положение трекера груди. Затем можно отдельно настроить поворот.
game-offsets-chest-anchor-upper = Верх груди
game-offsets-chest-anchor-center = Центр груди
game-offsets-chest-anchor-lower = Низ груди
game-offsets-chest-rotation = Вес поворота нижней части груди
game-offsets-chest-rotation-desc = При 0 % трекер повторяет поворот верхней части груди, при 100 % поворот нижней.
game-offsets-ankle-mode = Режим смещения щиколотки
game-offsets-ankle-mode-desc = По умолчанию направление смещения задаёт голень. Если сдвигать только трекер, направление задаёт стопа. Положение колена и длина ноги не меняются.
game-offsets-ankle-mode-skeleton = Изменить скелет в игре
game-offsets-ankle-mode-tracker = Сдвинуть только трекер стопы
game-offsets-ankle-height = Высота щиколотки
game-offsets-ankle-shift = Щиколотка вперёд / назад
game-offsets-leg-length = Общая длина ноги
game-offsets-leg-hint = Торс компенсирует изменение длины ног, сохраняя высоту глаз в положении стоя. Уменьшение высоты колена (−) подходит для аватаров с более длинными бёдрами и короткими голенями (увеличение + — наоборот): при опоре на стопу смещается колено, а при сгибании или подъёме ноги — колено вместе со свободной стопой. Положительные значения смещают щиколотку вверх или вперёд.
game-offsets-torso = Пропорции торса
game-offsets-torso-length = Длина торса
game-offsets-chest-shift = Длина грудной клетки
game-offsets-shoulder-width = Ширина плеч
game-offsets-hip-width = Ширина таза
game-offsets-chest-shift-hint = Длина торса масштабирует верхнюю часть тела независимо от длины ног, смещая таз, колени и щиколотки вместе без вынужденного сгибания коленей. Положительные значения длины грудной клетки удлиняют грудную клетку и на столько же укорачивают область талии.
game-offsets-torso-reset = Сбросить пропорции торса
game-offsets-general = Общие пропорции
game-offsets-avatar = Пропорции этого аватара
game-offsets-avatar-save = Сохранить для этого аватара
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Аватар не распознан. Используются общие пропорции.
game-offsets-clear-avatar = Сбросить результат распознавания
game-offsets-clear-hint = Сохранённые профили останутся на месте. Приложение продолжит отслеживать смену аватара.
game-offsets-discarded = Аватар или профиль изменился. Несохранённые изменения отменены.
game-offsets-edit-general = Изменить общие пропорции
game-offsets-override-kept = После сохранения у этого аватара останутся собственные пропорции.
game-offsets-profiles = Сохранённые профили аватаров
game-offsets-empty-profiles = Нет сохранённых профилей аватаров.
game-offsets-copy = Скопировать пропорции в черновик
game-offsets-save-all = Сохранить изменения для этого аватара и общие настройки
game-offsets-shared-dirty = Несохранённые изменения для всех аватаров
game-offsets-modes = Последние сохранённые настройки VRChat
game-offsets-reread = Считать заново
game-offsets-modes-hint = В режиме Height размер аватара зависит от вашего роста. Только режим Lock Both учитывает и поворот, и положение грудной клетки.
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
game-offsets-shared = Переключатели слоёв и положение трекеров стоп общие для всех аватаров. По умолчанию смещения точек привязки тоже общие.
game-offsets-avatar-points = Свои точки привязки для этого аватара
game-offsets-avatar-points-desc = Сохранить смещения только для этого аватара. Отключите, чтобы вернуться к общим смещениям.
game-offsets-leg-reset = Сбросить пропорции ног
game-offsets-leg-adjusted = { $side }: положение колена скорректировано
game-offsets-leg-fallback = { $side }: не удалось определить положение колена. Используется исходное положение сустава.
game-offsets-bend = Руки согнуты
game-offsets-reach = Руки вытянуты
game-offsets-arm-missing = { $side }: запястье не отслеживается. Используется исходное положение локтя.
game-offsets-arm-ambiguous = { $side }: неясно, куда направлен локоть. Используется исходное положение локтя.
game-offsets-arm-gap = { $side }: запястье на { $cm } см за пределами досягаемости руки в игре. Локоть перемещён в крайнее положение.
game-offsets-arm-adjusted = { $side }: положение локтя скорректировано
body-check-title = Проверить скелет в VR
body-check-stop = Остановить проверку в VR
body-check-joint = Измерения суставов
body-check-mount = Положение трекера
body-check-controller = Контроллер для измерения
body-check-knee = { $side }: колено
body-check-ankle = { $side }: голеностоп
body-check-elbow = { $side }: локоть
body-check-wrist = { $side }: запястье
body-check-hip = { $side }: тазобедренный сустав
body-check-tip = Точка контакта (см)
body-check-axes = От начала координат контроллера: +X вправо, +Y вверх, +Z назад. Совместите белую точку с точкой контакта.
body-check-how = Закройте панель управления. Поместите белую точку на сустав или трекер и нажмите курок этого контроллера. Снова откройте панель, чтобы увидеть результат измерения.
body-check-colors = Бирюзовые линии показывают скелет. Янтарные точки обозначают расчётные положения трекеров, а зелёные показывают измеренные положения.
body-check-live = В реальном времени
body-check-mark = Последнее измерение
body-check-values = Щуп { $probe } см · Цель { $target } см · Разница { $delta } см
body-check-save = Сохранить положение трекера
body-check-clear = Использовать расчётное положение
body-check-saved = Используется измеренное положение
body-check-unavailable = Используйте сборку для Windows или Linux с включённым драйвером SteamVR.
body-check-waiting = Ожидание оверлея SteamVR. Запустите SteamVR и подключите драйвер.
body-check-head = Ожидание отслеживания шлема. Возобновите отслеживание и проверьте драйвер SteamVR.
body-check-hand = Переместите выбранный контроллер в поле зрения.
body-check-tracker = Подключите трекер, назначьте его этой части тела и завершите сброс.
body-check-busy = Завершите калибровку, чтобы продолжить проверку в VR.
body-check-error = Не удалось выполнить измерение. Проверьте выбранный трекер и повторите попытку.
body-check-physical = Физический скелет (бирюзовые линии)
body-check-game = Скелет в игре (розовый пунктир)
body-check-bindings = Точки привязки (жёлтые квадраты)
body-check-length-help = Используйте один и тот же контроллер и одну и ту же точку контакта. Отметьте оба конца измеряемого участка руки или ноги с одной стороны тела. Для измерения ширины отметьте оба плеча или оба тазобедренных сустава. Для измерения длины торса отметьте верхний край верхней части груди и нижний край таза (Таз).
body-check-repeat-help = Измерьте каждую точку не менее 3 раз, чтобы проверить, насколько близки результаты. Для каждой точки учитываются последние 5 измерений. Все измерения выполняются по физическому скелету.
body-check-single = Одно измерение
body-check-repeat = Повторные измерения
body-check-stable = Стабильные
body-check-unstable = Несогласованные
body-check-stats = Меньше всего измерений на точку: { $count } · Наибольший разброс: { $spread }
body-check-difference = Разница между сторонами: { $delta }
body-check-preview = Предпросмотр пропорций в VR
body-check-preview-help = Предложенный скелет показан розовым поверх текущего бирюзового скелета. Отключите предпросмотр, чтобы восстановить настройки скелета в игре и точек привязки.
body-check-marked = Отмечено: { $joints }
body-check-remeasure = Проверьте отметки обоих суставов и повторите измерение.
body-check-reset = Снять отметки
body-check-confirm = Применить предложенные изменения. Длины конечностей применяются к обеим сторонам тела.
body-check-apply = Применить пропорции
body-check-applied = Пропорции тела обновлены.
body-check-active = Проверка в VR активна
body-check-panel-tab = Проверка VR
body-check-preview-tab = 3D-предпросмотр
body-check-open-panel = Показать панель
body-check-hide-panel = Скрыть панель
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
settings-about-build_number = Сборка
settings-about-updates-title = Обновления приложения
settings-about-updates-description = Проверяйте наличие новых версий { -app-name } без прерывания трекинга.
settings-about-source = Исходный код { -app-name }
settings-about-releases = Версии приложения
settings-about-firmware = Прошивка SlimeNRF
settings-about-tracker_source = Исходный код трекера
settings-about-receiver_source = Исходный код приёмника
settings-about-firmware_releases = Версии прошивки
settings-about-link_failed = Не удалось открыть ссылку. Скопируйте адрес.
settings-about-updates-running = Запущена версия { $version }
settings-about-updates-channel = Канал подписки
settings-about-updates-channel-stable = Стабильный
settings-about-updates-channel-beta = Бета
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = Перейти на { $version }
settings-about-updates-keep = Оставить текущую версию
settings-about-updates-switch_install = Сменить версию и перезапустить
settings-about-updates-switch_hint = В обоих случаях подписка на канал { $channel } сохранится.
settings-about-updates-switch_backup = Старые версии могут не прочитать настройки. Перед переходом { -app-name } сохранит копию настроек и профилей в папке channel-backups/.
settings-about-updates-channel-deferred = Переключение канала применится после завершения текущего обновления.
settings-about-updates-auto_check = Проверять обновления при запуске
settings-about-updates-auto_check-description = Проверять обновления при запуске и уведомлять при выходе новой версии.
settings-about-updates-distribution = Тип установки
settings-about-updates-distribution-windows_installed = Установщик Windows
settings-about-updates-distribution-standalone = Портативный архив
settings-about-updates-distribution-standalone_mixed = Портативная папка с пользовательскими файлами
settings-about-updates-distribution-standalone_readonly = Портативное расположение без прав записи
settings-about-updates-distribution-managed = Пакетный менеджер ({ $format })
settings-about-updates-managed-system = Система
settings-about-updates-distribution-mobile = Пакет мобильного приложения
settings-about-updates-distribution-development = Сборка для разработки
settings-about-updates-distribution-unknown = Ручная установка
settings-about-updates-check = Проверить обновления
settings-about-updates-checking = Проверка обновлений…
settings-about-updates-status-unavailable = Автоматическая проверка обновлений не включена в этой сборке.
settings-about-updates-status-up_to_date = Установлена последняя версия в канале { $channel }.
settings-about-updates-status-no_platform = Версия { $version } доступна в канале { $channel }, но пакета для этой платформы пока нет.
settings-about-updates-status-available = Доступна версия { $version } в канале { $channel }.
settings-about-updates-status-downloading = Загрузка { $version }…
settings-about-updates-status-ready = Версия { $version } проверена и готова к установке.
settings-about-updates-status-installing = Подготовка к установке { $version } и перезапуску…
settings-about-updates-status-failed = Ошибка обновления: { $reason }
settings-about-updates-notes_title = Список изменений
settings-about-updates-notes_empty = Для этой версии список изменений не указан.
settings-about-updates-download = Скачать обновление
settings-about-updates-cancel = Отменить загрузку
settings-about-updates-retry = Повторить
settings-about-updates-install_restart = Обновить и перезапустить
settings-about-updates-status-unpublished = Вы подписаны на канал { $channel }. В нём пока нет выпусков.
settings-about-updates-status-older = Запущена версия { $current }. В канале { $channel } доступна версия { $version }. Сначала сохраните резервную копию настроек. Старые версии могут их не прочитать.
settings-about-updates-open_download = Открыть страницу выпуска
settings-about-updates-wait = Дождаться следующего обновления
settings-about-updates-switch_download = Скачать для перехода
settings-about-updates-android_older = Android может заблокировать установку. Не удаляйте приложение и дождитесь совместимой версии.
settings-about-updates-portable_older = Распакуйте архив в новую папку.
settings-about-updates-manual_mixed = Эта папка содержит дополнительные файлы ({ $files }) вне исходного архива. Скачайте и распакуйте { $version } в новую папку, чтобы не перезаписать ваши файлы.
settings-about-updates-manual_readonly = Приложение не может обновиться в этом расположении. Скачайте и распакуйте { $version } в папку с правами записи или обновите от имени администратора.
settings-about-updates-manual_managed = Обновите через { $format }.
settings-about-updates-manual_unknown = Автоматическая замена отключена для нераспознанной структуры файлов. Скачайте { $version } и распакуйте в отдельную папку.
settings-about-updates-blocked = Завершите активные задачи перед перезапуском для обновления: { $reason }
settings-about-updates-blocker-bvh = Идёт запись BVH
settings-about-updates-blocker-motion = Идёт запись движений
settings-about-updates-blocker-calibration = Идёт калибровка
settings-about-updates-blocker-firmware = Идёт обновление прошивки
settings-about-updates-blocker-steamvr = Активная сессия SteamVR
settings-about-updates-confirm_trackers-title = Перезапустить для установки { $version }?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] Сейчас подключён { $count } трекер. Обновление приостановит трекинг и перезапустит { -app-name }.
    [few] Сейчас подключены { $count } трекера. Обновление приостановит трекинг и перезапустит { -app-name }.
    [many] Сейчас подключено { $count } трекеров. Обновление приостановит трекинг и перезапустит { -app-name }.
    *[other] Сейчас подключено { $count } трекеров. Обновление приостановит трекинг и перезапустит { -app-name }.
    }
settings-about-updates-confirm_trackers-confirm = Обновить и перезапустить
settings-about-updates-confirm_trackers-cancel = Продолжить трекинг
settings-about-updates-previous_error-title = Предыдущее обновление не завершилось
settings-about-updates-previous_error-dismiss = Скрыть
settings-about-updates-progress_known = { $received } / { $total } ({ $percent }%)
settings-about-updates-progress_unknown = Загружено { $received }
settings-about-updates-package_status = Оболочка { $shellVersion } (сборка { $shellBuild }) · Пакет { $packageVersion } (сборка { $packageBuild })
settings-about-updates-fast_ota_badge = Быстрое обновление
settings-about-updates-fast_ota_notice = Лёгкое обновление пакета. Применяется после быстрого перезапуска без запуска установщика.
settings-about-updates-package_next_launch = Готово — применится при следующем запуске.
settings-about-updates-package_ready_notice = Это обновление уже загружено и применится автоматически при следующем запуске.
settings-about-updates-staged_package_notice = Пакет { $version } из канала { $channel } уже загружен и активируется при следующем запуске.
settings-about-updates-extensions_staged =
    { $count ->
    [one] Подготовлено { $count } обновление расширения — оно применится при следующем запуске.
    [few] Подготовлено { $count } обновления расширений — они применятся при следующем запуске.
    [many] Подготовлено { $count } обновлений расширений — они применятся при следующем запуске.
    *[other] Подготовлено { $count } обновлений расширений — они применятся при следующем запуске.
    }
app_update-title = Обновление программы
app_update-ready-title = Обновление готово
app_update-target_version = Целевая версия { $version }
app_update-download_size = Размер загрузки { $size }
app_update-later = Позже
app_update-downloading-heading = Загрузка обновления…
app_update-downloading-continue_running = { -app-name } продолжит работу во время загрузки и проверки.
app_update-download_background = Загрузить в фоне
app_update-ready-question = Перезапустить сейчас для установки новой версии?
app_update-ready-later_hint = Загруженное обновление сохранится и его можно будет установить позже в любой момент.
app_update-ready-not_now = Не сейчас
app_update-restart_later = Перезапустить позже
app_update-ready-restart_now = Перезапустить и установить
app_update-steamvr_deferred_notice = SteamVR запущен. { -app-name } обновится и перезапустится сейчас; если драйвер OpenVR изменился, его обновление завершится автоматически после закрытия SteamVR.
topbar-update-available = Обновить { $version }
topbar-announcements = Объявления
topbar-announcements-unread = Объявления ({ $count } непрочитано)
announcements-title = Объявления
announcements-unread_badge = { $count } непрочитано
announcements-mark_all_read = Отметить все как прочитанные
announcements-refresh = Обновить
announcements-close = Закрыть
announcements-unread_section = Непрочитанные ({ $count })
announcements-read_section = Прочитанные ({ $count })
announcements-collapse = Свернуть
announcements-expand = Развернуть
announcements-mark_read = Отметить прочитанным
announcements-read_badge = Прочитано
announcements-new_badge = Новое
announcements-back = Назад
announcements-empty = Объявлений пока нет.
announcements-loading = Загрузка объявлений…
announcements-error = Не удалось обновить объявления: { $error }
announcements-retry = Повторить
announcements-category-event = Событие
announcements-category-notice = Уведомление
announcements-category-update = Обновление
announcements-category-maintenance = Обслуживание
announcements-action_error = Не удалось сохранить статус прочтения: { $error }
settings-sidebar-plugins = Плагины
settings-plugins-panels_description = Панели настроек, добавленные активными плагинами.
settings-plugins-panel_error = Не удалось отобразить панель плагина: { $error }
settings-plugins-panel_retry = Повторить
settings-plugins-page_unavailable = Эта страница плагина недоступна.
settings-plugins-page_back = Вернуться на главную
settings-plugins-enabled = Включён
settings-plugins-runtime-title = Загруженные расширения NSH
settings-plugins-runtime-empty = В этом сеансе нет загруженных расширений NSH.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Обновить
settings-plugins-state-running = Работает
settings-plugins-state-trial = Пробный режим
settings-plugins-state-incompatible = Несовместим
settings-plugins-state-failed = Сбой
settings-plugins-state-unknown = Неизвестно
settings-plugins-state-disabled = Отключено
settings-plugins-state-paused = Приостановлено
settings-plugins-requires-extension = Приостановлено — требуется включить { $id }.
settings-plugins-state-pending = Включится при следующем запуске
settings-plugins-runtime-restart_hint = Установка, обновление, включение, отключение или удаление расширения вступят в силу после перезапуска { -app-name }.
settings-plugins-runtime-restart = Перезапустить сейчас
settings-plugins-uninstall = Удалить
settings-plugins-uninstall-cancel = Отмена
settings-plugins-uninstall-confirm = Удалить { $id }? Его файлы будут удалены с этого устройства.
settings-plugins-install-title = Установить расширение
settings-plugins-install-description = Перетащите сюда подписанный пакет расширения или выберите файл. Расширение может всё, что может { -app-name }, поэтому устанавливайте только пакеты, подписанные тем, кому доверяете. Оно активируется сразу после подтверждения.
settings-plugins-install-drop_hint = Перетащите сюда пакет расширения (.nshpkg)
settings-plugins-install-choose = Выбрать пакет…
settings-plugins-install-filter = Пакет расширения NSH (.nshpkg)
settings-plugins-install-confirm = Установить { $name }?
settings-plugins-install-confirm_detail = { $id }, версия { $version } (сборка { $build }). Подписан корнем { $signer }. Активируется сразу после подтверждения.
settings-plugins-install = Установить
settings-plugins-runtime-dev_restart_hint = Перезапустите { -app-name } вручную, чтобы применить изменения расширений.
settings-plugins-restart-blocked_update = Дождитесь завершения обновления приложения перед перезапуском.
settings-plugins-state-uninstalling = Удаление после перезапуска
settings-plugins-state-disabling = Отключение после перезапуска
settings-plugins-state-updating = Обновление после перезапуска
settings-plugins-install-too_large = Выбранный файл превышает лимит размера пакета { $maxMb } МиБ.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Управление устройствами сейчас находится в бета-версии: управление приёмником, калибровка датчиков и обновления прошивки ещё дорабатываются. Проверяйте состояние устройства перед прошивкой, сбросом или отвязкой.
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
devices-tracker-write-only-settings = Расширенные команды трекера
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
devices-cal-accel-guide = Удерживайте трекер неподвижно в 18 разных положениях в любом порядке. Например, используйте 6 граней и 12 рёбер. Перед сменой положения дождитесь, пока оно запишется.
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
devices-fw-reconcile-offline = Приёмник всё ещё перезагружается или отключён. Подождите немного и проверьте снова.
devices-fw-reconcile-same-build = Приёмник в сети с версией { $version }, совпадающей с предыдущей сборкой. Если вы переустановили ту же прошивку, обновление уже завершено.
devices-fw-reconcile-same-build-generic = Приёмник в сети с той же сборкой прошивки, что и ранее. Если вы переустановили ту же прошивку, обновление уже завершено.
devices-fw-reconcile-unconfirmed = По-прежнему не удалось подтвердить активацию. Проверьте версию прошивки приёмника ниже или попробуйте снова.
devices-fw-reconcile-dismiss = Отметить проверенным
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
devices-fw-usb-guide = Подключите устройство по USB. Для UF2 включите режим обновления прошивки (DFU) и дождитесь появления диска.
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
devices-fw-usb-opendfu = Для OpenDFU переведите приёмник в режим DFU. Выберите файл .hex для вашей платы и нужный USB-порт.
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
devices-cal-3d-mag-legend = Зелёный: пройдено · Голубой: текущее направление и след · Серый: осталось
devices-cal-3d-gyro-legend = X: красный · Y: зелёный · Z: синий. Когда вы начнёте поворачивать трекер, ось в 3D-модели выровняется по направлению вращения.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = В сети: { $online } · Выбрано: { $selected }
devices-fw-select-all = Выбрать все трекеры в сети
devices-fw-clear-selection = Снять выделение
devices-fw-reading = Чтение данных о прошивке…
devices-fw-unavailable = Данные о прошивке недоступны
devices-fw-offline = В спящем режиме / не в сети
devices-fw-matched-label = Совпадения
devices-fw-sleeping =
    { $count ->
    [one] В спящем режиме { $count } трекер. Разбудите его, чтобы приложение автоматически обнаружило его для беспроводного обновления.
    *[other] Трекеров в спящем режиме: { $count }. Разбудите их, чтобы приложение автоматически обнаружило их для беспроводного обновления.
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
devices-fw-usb-empty = Подключите USB-устройство в режиме UF2 или OpenDFU.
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
devices-tab-active = { $label } · Выполняется
devices-dismiss = Закрыть
devices-row-more = Другие действия для { $name }
devices-pair-slots = Занято слотов: { $used } из { $max }
devices-channel-invalid-range = Введите целое число от { $min } до { $max }.
devices-channel-invalid-excluded = Приёмник исключил канал { $channel } из списка доступных.
devices-channel-filled = Введён номер канала { $channel }. Чтобы переключиться на него, примените настройку.
devices-channel-clear-warning = Канал больше не будет закреплён. Приёмник снова будет выбирать канал автоматически или использовать канал по умолчанию. Во время переподключения трекеров связь может ненадолго прерваться.
devices-fw-select-first = Чтобы скачать и подобрать прошивку, выберите хотя бы одно устройство слева.
devices-fw-clear-finished = Убрать завершённые
devices-fw-active-title = Текущие обновления прошивки
devices-fw-group-trackers =
    { $count ->
    [one] { $count } трекер
    [few] { $count } трекера
    [many] { $count } трекеров
    *[other] { $count } трекера
    }
devices-cal-batch-select-all = Выбрать все
devices-cal-batch-clear = Снять выделение
devices-cal-batch-progress = Устройство { $current } из { $total }
devices-cal-manual-section = Ручная настройка поправок чувствительности
devices-cal-mag-disabled-hint = Магнитометр выключен. Включите его перед калибровкой.
devices-cal-3d-idle = Калибровка не начата · Запустите калибровку, чтобы записывать её ход
devices-cal-3d-recording = Идёт запись хода калибровки
devices-cal-3d-done = Достигнут нужный охват
devices-cal-phase-identify = Определение трекера…
devices-cal-phase-wait-still = Держите трекер неподвижно…
devices-cal-phase-retrim = Повторная подстройка датчика…
devices-cal-phase-collect = Сбор данных для калибровки…
devices-cal-phase-wait-pose = Установите трекер в положение { $pose } из 18 и держите его неподвижно
devices-cal-phase-capture-pose = Запись положения { $pose } из 18…
devices-cal-phase-pose-done = Записано положений: { $count } из 18
devices-cal-phase-retry = Повтор текущего шага калибровки…
devices-cal-phase-wait-rotation = Начните вращать трекер вокруг выбранной оси
devices-cal-phase-record-rotation = Запись вращения…
devices-cal-phase-fit = Расчёт параметров калибровки…
devices-cal-phase-freeze = Фиксация модели калибровки…
devices-cal-phase-validate = Проверка результатов калибровки…
devices-cal-phase-probation = Проверка стабильности…
devices-cal-phase-apply-pending = Применение параметров калибровки…
devices-cal-phase-confirm = Подтверждение результатов калибровки…
devices-cal-phase-storage = Сохранение калибровки во флеш-память…
devices-cal-phase-coverage = Оценка охвата измерений магнитного поля…
devices-dev-hid-paused = Приостановлено
devices-dev-hid-clear = Очистить список
devices-dev-hid-reset-filters = Сбросить фильтры
devices-dev-hid-cat-pose = Положение
devices-dev-hid-cat-info = Сведения
devices-dev-hid-cat-status = Состояние
devices-dev-hid-cat-registration = Регистрация
devices-dev-hid-cat-command = Команда
devices-dev-hid-cat-commandAck = Подтверждение команды (ACK)
devices-dev-hid-cat-trackerEvent = Событие трекера
devices-dev-hid-cat-firmwareInfo = Сведения о прошивке
devices-dev-hid-cat-ota = Беспроводное обновление (OTA)
devices-dev-hid-cat-console = Консоль
devices-dev-hid-cat-other = Другое
devices-dev-raw-recording = Идёт сбор данных
devices-dev-raw-copy-path = Копировать путь
devices-dev-raw-slot-paired = Слот № { $slot } · { $name }
devices-dev-vqf-unsaved = Есть неприменённые изменения
devices-dev-vqf-discard = Отменить изменения
devices-dev-vqf-yaml-dirty-hint = Перед импортом или экспортом YAML примените или отмените изменения.
devices-dev-vqf-legend-lines = Линии:
devices-dev-vqf-legend-bands = Области:
devices-pair-full = Все { $max } слотов заняты. Отвяжите трекер, чтобы освободить слот.
devices-pair-identify-hint = Остановите сопряжение, чтобы идентифицировать новые трекеры.
devices-channel-use-current = Показать сообщённый канал
devices-cal-retry = Повторить
devices-cal-mag-unconfirmed = Трекер не подтвердил изменение магнитометра. Проверьте переключатель и попробуйте снова.
devices-fw-receiver-selected = Приёмник выбран
devices-dev-raw-slot-offline = Слот #{ $slot } · { $name } (не в сети)
devices-dev-raw-disconnected = { $serial } отключён
devices-dev-raw-manual-slot = Ручной слот
devices-dev-vqf-replace = Загрузка другой записи отменит неприменённые параметры VQF.
devices-dev-vqf-discard-load = Сбросить и загрузить
devices-fw-cancel-batch = Отменить пакет
devices-pair-target-reached = Цель достигнута. Выберите «Остановить сопряжение» для завершения.
devices-wifi-forget-warning = Удаление этого Wi-Fi устройства удалит все его датчики, а также их сохранённые назначения на тело, ориентации крепления и названия.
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

settings-plugins-device_action-unknown_actor = Расширение
settings-plugins-device_action-confirm_title = Разрешить «{ $action }»?
settings-plugins-device_action-confirm_description = { $actor } запрашивает выполнение «{ $action }» на { $target }.
settings-plugins-device_action-confirm_allow = Разрешить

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
