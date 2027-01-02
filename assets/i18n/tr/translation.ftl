# Please developers (not translators) don't reuse a key inside another key
# or concat text with a translation string in the code, use the appropriate
# features like variables and selectors in each appropriate case!
# And also comment the string if it's something not easy to translate, so you help
# translators on what it means

## Websocket (server) status
websocket-connecting = Sunucuya bağlanılıyor...
websocket-connection_lost = Sunucuyla bağlantı kesildi. Tekrar bağlanılmaya çalışılıyor...
websocket-connection_lost-desc = { -app-name } sunucusu çöktü. Kayıtları kontrol edip programı yeniden başlat.
startup-port-in-use = Takipçi bağlantı noktası kullanımda
startup-port-busy = Bu bağlantı noktasını kullanan uygulamayı kapat ve tekrar dene.
startup-slimevr-running = SlimeVR Server bu bağlantı noktasını kullanıyor. Programı kapatırsan SlimeVR'da takip kesilir.
startup-close-slimevr = SlimeVR Server'ı kapat ve tekrar dene
startup-closing-slimevr = SlimeVR Server kapatılıyor…
startup-close-slimevr-failed = SlimeVR Server kapatılamadı. Programı elle kapat ve tekrar dene.
websocket-timedout = Sunucuya bağlanılamadı
websocket-timedout-desc = { -app-name } sunucusu çöktü veya zaman aşımına uğradı. Kayıtları kontrol et ve programı yeniden başlat.
websocket-report-question = Hata raporu göndererek bunu düzeltmemize yardımcı ol.
websocket-report-send = Rapor gönder
websocket-report-sent = Rapor gönderildi. Teşekkürler!
websocket-error-close = { -app-name }'ı kapat
websocket-error-logs = Kayıtlar klasörünü aç

## Update notification
version_update-title = Yeni sürüm mevcut: { $version }
version_update-description = "{ version_update-update }" seçeneğine tıklamak { -app-name } kurulum uygulamasını indirir.
version_update-update = Güncelle
version_update-close = Kapat

## Tips
tips-find_tracker = Hangi takipçi hangisi emin değil misin? Takipçilerden birini hareket ettirerek belirleyebilirsin.
tips-do_not_move_heels = Kayıt sırasında ayaklarının hareket etmediğinden emin ol!
tips-file_select = Dosyaları sürükleyip bırak veya dosyalarından <u>seç</u>.
tips-failed_webgl = WebGL başlatılamadı.

## Units
unit-meter = Metre
unit-foot = Ayak
unit-inch = Inç
unit-cm = cm

## Dropdown
dropdown_select-all = Tümünü Seç
dropdown_unselect-all = Tüm Seçimi Kaldır

## Text input
# Accessible name for the eye button that reveals/hides a typed password
input-password-show = Şifreyi göster
input-password-hide = Şifreyi gizle

## File input
# Accessible name and tooltip for the icon-only button that clears a picked path
file_input-clear = Dosyayı temizle
file_input-clear_folder = Klasörü temizle

## Window controls
# Accessible names for the icon-only buttons in the title bar
titlebar-docs = Belgeleri aç
titlebar-search = Ara
titlebar-settings = Ayarları aç
titlebar-update = Güncellemeyi indir
titlebar-minimize = Küçült
titlebar-maximize = Büyüt
titlebar-close = Kapat
titlebar-profiles = Profiller
titlebar-profiles-tooltip = Ayar ve kullanıcı profilleri arasında geçiş yap
titlebar-profiles-settings = Ayarlar
titlebar-profiles-user = Kullanıcı
titlebar-profiles-manage = Profilleri yönet

## Body parts
body_part-NONE = Atanmamış
body_part-HEAD = Kafa
body_part-NECK = Boyun
body_part-RIGHT_SHOULDER = Sağ Omuz
body_part-RIGHT_UPPER_ARM = Sağ Üst Kol
body_part-RIGHT_LOWER_ARM = Sağ Alt Kol
body_part-RIGHT_HAND = Sağ El
body_part-RIGHT_UPPER_LEG = Sağ Uyluk
body_part-RIGHT_LOWER_LEG = Sağ Ayak Bileği
body_part-RIGHT_FOOT = Sağ Ayak
body_part-UPPER_CHEST = Üst Göğüs
body_part-LOWER_CHEST = Alt Göğüs
body_part-UPPER_WAIST = Üst Bel
body_part-LOWER_WAIST = Alt Bel
body_part-HIP = Kalça
body_part-LEFT_SHOULDER = Sol Omuz
body_part-LEFT_UPPER_ARM = Sol Üst Kol
body_part-LEFT_LOWER_ARM = Sol Alt Kol
body_part-LEFT_HAND = Sol El
body_part-LEFT_UPPER_LEG = Sol Uyluk
body_part-LEFT_LOWER_LEG = Sol Ayak Bileği
body_part-LEFT_FOOT = Sol Ayak
body_part-LEFT_THUMB_METACARPAL = Sol başparmak metakarpal kemiği
body_part-LEFT_THUMB_PROXIMAL = Sol başparmak proksimal kemiği
body_part-LEFT_THUMB_DISTAL = Sol başparmak distal falanks kemiği
body_part-LEFT_INDEX_PROXIMAL = Sol işaret parmağının proksimal falanks kemiği
body_part-LEFT_INDEX_INTERMEDIATE = Sol işaret parmağının orta falanks kemiği
body_part-LEFT_INDEX_DISTAL = Sol işaret parmağının distal falanks kemiği
body_part-LEFT_MIDDLE_PROXIMAL = Sol orta parmağın proksimal falanks kemiği
body_part-LEFT_MIDDLE_INTERMEDIATE = Sol orta parmağın orta falanks kemiği
body_part-LEFT_MIDDLE_DISTAL = Sol orta parmağın distal falanks kemiği
body_part-LEFT_RING_PROXIMAL = Sol yüzük parmağının proksimal falanks kemiği
body_part-LEFT_RING_INTERMEDIATE = Sol yüzük parmağının orta falanks kemiği
body_part-LEFT_RING_DISTAL = Sol yüzük parmağının distal falanks kemiği
body_part-LEFT_LITTLE_PROXIMAL = Sol küçük parmağın proksimal falanks kemiği
body_part-LEFT_LITTLE_INTERMEDIATE = Sol küçük parmağın orta falanks kemiği
body_part-LEFT_LITTLE_DISTAL = Sol küçük parmağın distal falanks kemiği
body_part-RIGHT_THUMB_METACARPAL = Sağ başparmak metakarpal kemiği
body_part-RIGHT_THUMB_PROXIMAL = Sağ başparmağın proksimal falanks kemiği
body_part-RIGHT_THUMB_DISTAL = Sağ başparmağın distal falanks kemiği
body_part-RIGHT_INDEX_PROXIMAL = Sağ işaret parmağının proksimal falanks kemiği
body_part-RIGHT_INDEX_INTERMEDIATE = Sağ işaret parmağının orta falanks kemiği
body_part-RIGHT_INDEX_DISTAL = Sağ işaret parmağının distal falanks kemiği
body_part-RIGHT_MIDDLE_PROXIMAL = Sağ orta parmağın proksimal falanks kemiği
body_part-RIGHT_MIDDLE_INTERMEDIATE = Sağ orta parmağın orta falanks kemiği
body_part-RIGHT_MIDDLE_DISTAL = Sağ orta parmağın distal falanks kemiği
body_part-RIGHT_RING_PROXIMAL = Sağ yüzük parmağının proksimal falanks kemiği
body_part-RIGHT_RING_INTERMEDIATE = Sağ yüzük parmağının orta falanks kemiği
body_part-RIGHT_RING_DISTAL = Sağ yüzük parmağının distal falanks kemiği
body_part-RIGHT_LITTLE_PROXIMAL = Sağ küçük parmağın proksimal falanks kemiği
body_part-RIGHT_LITTLE_INTERMEDIATE = Sağ küçük parmağın orta falanks kemiği
body_part-RIGHT_LITTLE_DISTAL = Sağ küçük parmağın distal falanks kemiği
body_part-LEFT_BIG_TOE = Sol Ayak Başparmağı
body_part-LEFT_INDEX_TOE = Sol İkinci Ayak Parmağı
body_part-LEFT_MIDDLE_TOE = Sol Orta Ayak Parmağı
body_part-LEFT_RING_TOE = Sol Dördüncü Ayak Parmağı
body_part-LEFT_LITTLE_TOE = Sol Küçük Ayak Parmağı
body_part-RIGHT_TOES = Sağ Ayak Parmakları
body_part-RIGHT_BIG_TOE = Sağ Ayak Başparmağı
body_part-RIGHT_INDEX_TOE = Sağ İkinci Ayak Parmağı
body_part-RIGHT_MIDDLE_TOE = Sağ Orta Ayak Parmağı
body_part-RIGHT_RING_TOE = Sağ Dördüncü Ayak Parmağı
body_part-RIGHT_LITTLE_TOE = Sağ Küçük Ayak Parmağı

## Proportions
skeleton_bone-NONE = Yok
skeleton_bone-NECK = Boyun Uzunluğu
skeleton_bone-NECK-desc = Bu, başının ortasından boynunun başlangıcına kadar olan mesafedir.
    Ayarlamak için başını 'evet' der gibi yukarı-aşağı hareket ettir veya başını hafifçe öne eğip, başını sola ve sağa kaydır,
    diğer takipçiler yerinden oynamayana kadar bunu tekrarlayıp ayarla.
skeleton_bone-torso_group = Gövde Uzunluğu
skeleton_bone-torso_group-desc = Bu, boynunun başlangıcından kalçalarına kadar olan mesafedir.
    Ayarlamak için dik dur ve sanal kalçaların, gerçek kalçalarınla hizalanana kadar değeri değiştir.
skeleton_bone-UPPER_CHEST = Üst Göğüs Uzunluğu
skeleton_bone-UPPER_CHEST-desc = Bu, boynunun başlangıcından göğsünün ortasına kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-torso_group }" değerini düzgünce ayarla, ardından sanal omurgan gerçek omurganla eşleşene kadar
    farklı pozisyonlarda (oturma, eğilme, uzanma vb.) bu değeri düzenle.
skeleton_bone-LOWER_CHEST = Alt Göğüs Uzunluğu
skeleton_bone-LOWER_CHEST-desc = Bu, göğsünün ortasından omurganın ortasına kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-torso_group }" değerini düzgünce ayarla, ardından sanal omurgan gerçek omurganla eşleşene kadar
    farklı pozisyonlarda (oturma, eğilme, uzanma vb.) bu değeri düzenle.
skeleton_bone-UPPER_WAIST = Üst Bel Uzunluğu
skeleton_bone-UPPER_WAIST-desc = Bu, omurganın ortasından göbek deliğinin biraz yukarısına kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-torso_group }" değerini düzgünce ayarla, ardından sanal omurgan gerçek omurganla eşleşene kadar
    farklı pozisyonlarda (oturma, eğilme, uzanma vb.) bu değeri düzenle.
skeleton_bone-LOWER_WAIST = Alt Bel Uzunluğu
skeleton_bone-LOWER_WAIST-desc = Bu, göbek deliğinin biraz yukarısından biraz aşağısına kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-torso_group }" değerini düzgünce ayarla, ardından sanal omurgan gerçek omurganla eşleşene kadar
    farklı pozisyonlarda (oturma, eğilme, uzanma vb.) bu değeri düzenle.
skeleton_bone-HIP = Kalça Uzunluğu
skeleton_bone-HIP-desc = Bu, göbek deliğinin biraz aşağısından kalçalarına kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-torso_group }" değerini düzgünce ayarla, ardından sanal omurgan gerçek omurganla eşleşene kadar
    farklı pozisyonlarda (oturma, eğilme, uzanma vb.) bu değeri düzenle.
skeleton_bone-HIPS_WIDTH = Kalça Genişliği
skeleton_bone-HIPS_WIDTH-desc = Bu, bacaklarının başladığı noktalar arasındaki mesafedir.
    Ayarlamak için bacaklarını düz tutarak tam bir sıfırlama yap ve,
    sanal bacaklarının aralığı, gerçek bacaklarının aralığıyla hizalanana kadar bu değeri değiştir.
skeleton_bone-leg_group = Bacak Uzunluğu
skeleton_bone-leg_group-desc = Bu, kalçalarından ayaklarına kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-torso_group }" değerini düzgünce ayarla, ardından sanal ayakların
    gerçek ayaklarınla aynı seviyeye gelene kadar bu değeri değiştir.
skeleton_bone-UPPER_LEG = Üst Bacak Uzunluğu
skeleton_bone-UPPER_LEG-desc = Bu, kalçalarından dizlerine kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-leg_group }" değerini düzgünce ayarla, ardından sanal dizlerin
    gerçek dizlerinle aynı seviyeye gelene kadar bu değeri değiştir.
skeleton_bone-LOWER_LEG = Alt Bacak Uzunluğu
skeleton_bone-LOWER_LEG-desc = Bu, dizlerinden ayak bileklerine kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-leg_group }" değerini düzgünce ayarla, ardından sanal dizlerin
    gerçek dizlerinle aynı seviyeye gelene kadar bu değeri değiştir.
skeleton_bone-FOOT_DISTANCE = Ayak bileği yüksekliği
skeleton_bone-FOOT_DISTANCE-desc = Ayak bileği dönme noktasından zemine olan dikey mesafe.
skeleton_bone-FOOT_LENGTH = Ayak Uzunluğu
skeleton_bone-FOOT_LENGTH-desc = Bu, ayak bileklerinden ayak parmaklarına olan mesafedir.
    Ayarlamak için parmak uçlarına çık ve sanal ayakların sabit kalana kadar bu değeri değiştir.
skeleton_bone-FOOT_SHIFT = Ayak hizası
skeleton_bone-FOOT_SHIFT-desc = Bu değer, dizinden ayak bileğine kadar olan yatay mesafedir.
    Farklı iskelet yapılarına uyum sağlamak için ayaklarının dayanak noktasını kaydırır.
    Ayarlamak için oyun içinde kalibrasyon yaptıktan sonra ayağını aşağı doğru eğ. Bunu yaptığında bacağın aşağı iniyorsa
    değeri artır; bacağın yukarı çıkıyorsa değeri azalt. Değiştirdikten sonra mutlaka yeniden kalibre et.
skeleton_bone-SHOULDERS_DISTANCE = Omuz Mesafesi
skeleton_bone-SHOULDERS_DISTANCE-desc = Bu, boynunun başlangıcından omuzlarına kadar olan dikey mesafedir.
    Ayarlamak için "{ skeleton_bone-UPPER_ARM }" değerini 0 yap ve sanal dirsek takipçilerin
    gerçek omuzlarınla dikey olarak hizalanana kadar bu değeri değiştir.
skeleton_bone-SHOULDERS_WIDTH = Omuz Genişliği
skeleton_bone-SHOULDERS_WIDTH-desc = Bu, omuzların arasındaki yatay mesafedir.
    Ayarlamak için "{ skeleton_bone-UPPER_ARM }" değerini 0 yap ve sanal dirsek takipçilerin
    gerçek omuzlarınla yatay olarak hizalanana kadar bu değeri değiştir.
skeleton_bone-arm_group = Kol Uzunluğu
skeleton_bone-arm_group-desc = Bu, omuzlarından bileklerine kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-SHOULDERS_DISTANCE }" değerini düzgünce ayarla, "{ skeleton_bone-HAND }" değerini
    0 yap ve ardından el takipçilerin bileklerinle hizalanana kadar bu değeri değiştir.
skeleton_bone-UPPER_ARM = Üst Kol Uzunluğu
skeleton_bone-UPPER_ARM-desc = Bu, omuzlarından dirseklerine kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-arm_group }" değerini düzgünce ayarla, ardından dirsek takipçilerin
    gerçek dirseklerinle hizalanana kadar bu değeri değiştir.
skeleton_bone-LOWER_ARM = Alt Kol Uzunluğu
skeleton_bone-LOWER_ARM-desc = Bu, dirseklerinden bileklerine kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-arm_group }" değerini düzgünce ayarla, ardından dirsek takipçilerin
    gerçek dirseklerinle hizalanana kadar bu değeri değiştir.
skeleton_bone-HAND = El Uzunluğu
skeleton_bone-HAND-desc = Bu, bileklerinden parmak boğumlarına kadar olan mesafedir.
    Ayarlamak için önce "{ skeleton_bone-arm_group }" değerini düzgünce ayarla, ardından el takipçilerin
    parmak boğumlarınla dikey olarak hizalanana kadar bu değeri değiştir.

## Tracker reset buttons
reset-reset_all = Tüm oranları sıfırla
reset-reset_all_warning-reset = Oranları sıfırla
reset-reset_all_warning-cancel = İptal et
reset-full = Sıfırlama
reset-mounting = Takma Kalibrasyonu
reset-mounting-feet = Ayak Kalibrasyonu
reset-mounting-toes = Ayak Parmağı Kalibrasyonu
reset-mounting-fingers = Parmak Kalibrasyonu
reset-yaw = Yaw Sıfırlama
reset-error-mounting-need_full_reset = Takma kalibrasyonundan önce tam sıfırlama gerekli
reset-error-yaw-need_full_reset = Yaw sıfırlamasından önce tam sıfırlama gerekli
reset-error-need_positional_head = Adımlı takma kalibrasyonu için bir VR başlığı veya konumsal takipçi gerekir
reset-error-no_trackers = Kullanılabilir takipçi yok
reset-error-no_feet_tracker = Atanmış / kullanılabilir ayak takipçisi yok

## Navigation bar
navbar-home = Ana Menü
navbar-devices = Devices
navbar-body_proportions = Vücut Oranları
navbar-trackers_assign = Takipçi Atama
navbar-mounting = Takma Kalibrasyonu
navbar-onboarding = Kurulum Sihirbazı
navbar-recordings = Kayıtlar
navbar-settings = Ayarlar
navbar-connect_trackers = Takipçileri Bağla

## Biovision hierarchy recording
bvh-start_recording = BVH Kaydet
bvh-stop_recording = BVH kaydını kaydet
bvh-recording = Kaydediliyor
bvh-open_error = BVH dosyası açılamıyor. Dosya yolunu ve yazma izinlerini kontrol edin.
bvh-save_title = BVH kaydını kaydet

## Motion recording and playback
motion-title = Hareket kayıtları
motion-record = Kaydı başlat
motion-open = Kayıt aç
motion-recent = Son kayıtlar
motion-forget = { $name } dosyasını son kayıtlar listesinden kaldır
motion-open-folder = Kaydın bulunduğu klasörü aç
motion-folder-error = Klasör açılamadı.
motion-open-error = { $name } açılamadı.
motion-record-description = Takipçi verilerini, ayar değişikliklerini ve kalibrasyonları kaydet.
motion-open-description = Bir .dangofbt_rec dosyasını oynat ve her eylemi incele.
motion-starting = Kayıt başlatılıyor…
motion-recording = Kayıt sürüyor · { $time }
motion-saving = Dosyaya kaydediliyor…
motion-saved = Kayıt dosyası kaydedildi · { $time }
motion-error = Kayıt başarısız oldu · { $time }
motion-background = Kayıt diğer sayfalarda da devam eder. Kaydı durdurup kaydetmek için üst çubuğu kullan.
motion-stop = Durdur ve kaydet
motion-hide = Takibe dön
motion-review = Kaydı incele
motion-info = Takipçi sayısı: { $count } · { $build } · { $platform }
motion-back = Kaydı kapat
motion-incomplete = Kayıt yarıda kesildi. Yalnızca kurtarılan kısmı izleyebilirsin.
motion-offline = Çevrimdışı oynatma
motion-comparison = Bu kayıt farklı bir derlemede veya platformda oluşturuldu. Hareketleri karşılaştırabilirsin ancak küçük farklar görebilirsin.
motion-timeline = Oynatma konumu
motion-prev = Önceki kare
motion-next = Sonraki kare
motion-play = Oynat
motion-pause = Duraklat
motion-rewind = { $seconds } sn geri
motion-forward = { $seconds } sn ileri
motion-speed = Hız
motion-events = Olaylar
motion-inspect = İncele
motion-excerpt = Klip
motion-no-events = Bu kayıtta olay yok.
motion-in = Başlangıcı belirle
motion-out = Bitişi belirle
motion-export = Klibi farklı kaydet…
motion-exported = Klip kaydedildi.

## Tracking pause
tracking-unpaused = Takibi duraklat
tracking-paused = Takibi devam ettir

## Widget: Developer settings
widget-developer_mode = Geliştirici Modu
widget-developer_mode-high_contrast = Yüksek kontrast
widget-developer_mode-precise_rotation = Hassas dönüş
widget-developer_mode-fast_data_feed = Hızlı veri akışı
widget-developer_mode-raw_slime_rotation = Ham rotasyon

## Widget: IMU Visualizer
widget-imu_visualizer = Rotasyon
widget-imu_visualizer-preview = Önizle
widget-imu_visualizer-hide = Gizle
widget-imu_visualizer-rotation_raw = Ham rotasyon
widget-imu_visualizer-rotation_preview = Önizle
widget-imu_visualizer-acceleration = İvme
widget-imu_visualizer-position = Pozisyon
widget-imu_visualizer-continuous_calibration = Sürekli kalibrasyon

## Tracker status
tracker-status-none = Durum Yok
tracker-status-busy = Meşgul
tracker-status-error = Hata
tracker-status-disconnected = Bağlantı kesildi
tracker-status-occluded = Görüşü kapalı
tracker-status-ok = İYİ
tracker-status-timed_out = Zaman aşımı
tracker-status-sleeping = Uyku modunda

## Tracker status columns
tracker-table-column-name = İsim
tracker-table-column-type = Tür
tracker-table-column-battery = Pil
tracker-table-column-ping = Ping
tracker-table-column-tps = TPS
tracker-table-column-temperature = Sıcaklık °C
tracker-table-column-linear-acceleration = İvme X/Y/Z
tracker-table-column-rotation = Rotasyon X/Y/Z
tracker-table-column-position = Pozisyon X/Y/Z
tracker-table-column-continuous_calibration = Sürekli kalibrasyon
tracker-table-column-url = URL
tracker-table-column-pairing_id = Eşleştirme Kimliği

## Tracker rotation
tracker-rotation-front = Ön
tracker-rotation-front_left = Ön-Sol
tracker-rotation-front_right = Ön-Sağ
tracker-rotation-left = Sol
tracker-rotation-right = Sağ
tracker-rotation-back = Arka
tracker-rotation-back_left = Arka-Sol
tracker-rotation-back_right = Arka-Sağ
tracker-rotation-custom = Özel
tracker-rotation-mounting_reset = (takma kalibrasyonu yönü kullanılıyor)
tracker-mounting-angle = Mounting angle
tracker-mounting-angle-value = Mounting { $angle }
tracker-mounting-angle-reference = Back 0° · left +90° · right −90° · front ±180°
tracker-heading-correction = Heading correction
preview-tracker-mounts = Yellow: outward · Cyan: tracker top. Positions are approximate.

## Tracker information
tracker-infos-manufacturer = Üretici
tracker-infos-display_name = Görünen Ad
tracker-infos-custom_name = Özel Ad
tracker-infos-url = Takipçi URL'si
tracker-infos-hardware_identifier = Donanım Kimliği
tracker-infos-mac_address = MAC adresi
tracker-infos-imu = IMU Sensör
tracker-infos-board_type = Ana kart
tracker-infos-network_version = Protokol Sürümü
tracker-infos-pairing_id = Eşleştirme Kimliği
tracker-infos-magnetometer = Manyetometre
tracker-infos-magnetometer-status-v1 =
    { $status ->
    *[NOT_SUPPORTED] Desteklenmiyor
    [DISABLED] Devre dışı
    [ENABLED] Etkin
    }
tracker-infos-packet_loss = Paket Kaybı
tracker-infos-packets_lost = Kaybolan Paketler
tracker-infos-packets_received = Alınan Paketler

## Tracker settings
tracker-settings-back = Takipçi listesine geri dön
tracker-settings-title = Takipçi ayarları
tracker-settings-assignment_section = Atama
tracker-settings-assignment_section-description = Tracker'in vücudun hangi kısmına atandığı.
tracker-settings-mounting_section = Takma yönü
tracker-settings-mounting_section-description = Takipçi nereye takılı?
tracker-settings-mounting_section-edit = Takmayı düzenle
tracker-settings-use_mag = Bu takipçide manyetometreye izin ver

# Multiline!
tracker-settings-use_mag-description = Manyetometre kullanımına izin verildiğinde bu takipçi kaymayı azaltmak için manyetometresini kullansın mı? <b>Bu ayarı değiştirirken takipçiyi kapatmayın!</b>

    Önce manyetometre kullanımına izin vermeniz gerekir, <magSetting>ayara gitmek için buraya tıklayın</magSetting>.
tracker-settings-use_mag-label = Manyetometreye izin ver

# The .<name> means it's an attribute and it's related to the top key.
# In this case that is the settings for the assignment section.
tracker-settings-bone_offset_section = Kemik ofseti
tracker-settings-bone_offset_section-description = Kemiğin bu takipçiden metre cinsinden ofseti.
tracker-settings-bone_offset_section-x = X
tracker-settings-bone_offset_section-y = Y
tracker-settings-bone_offset_section-z = Z
tracker-settings-name_section = Takipçi adı
tracker-settings-name_section-description = Ona sevimli bir takma ad ver :3
tracker-settings-name_section-placeholder = NightyBeast'in sol bacağı
tracker-settings-name_section-label = Takipçi adı
tracker-settings-name_section-save_error = Takipçi adı kaydedilemedi.
tracker-settings-forget = Takipçiyi unut
tracker-settings-forget-description = Takipçinin bağlantısını keser ve kayıtlı ayarlarıyla (vücut bölümü, takma yönü, ad) birlikte { -app-name } uygulamasından kaldırır. Hâlâ açıksa, tekrar ekleyebilmen için ana sayfadaki yeni takipçiler altında görünür.
tracker-settings-forget-label = Takipçiyi unut
tracker-settings-forget-modal-title = Bu takipçi unutulsun mu?
tracker-settings-forget-modal-cancel = İptal
tracker-settings-forget-modal-confirm = Takipçiyi unut
tracker-settings-imu_graphs-title = Canlı takipçi verileri
tracker-settings-imu_graphs-raw_accel = Ham ivme
tracker-settings-imu_graphs-linear_accel = Doğrusal ivme
tracker-settings-imu_graphs-raw_rotation = Ham rotasyon
tracker-settings-imu_graphs-rotation = Rotasyon
tracker-settings-imu_graphs-live-pause = Canlı akışı duraklat
tracker-settings-imu_graphs-live-resume = Canlı akışı sürdür
tracker-settings-update-unavailable-v2 = Sürüm bulunamadı
tracker-settings-update-incompatible = Güncellenemiyor. Uyumsuz kart veya aygıt yazılımı sürümü
tracker-settings-update-low-battery = Güncellenemiyor. Pil %50'nin altında
tracker-settings-update-up_to_date = Güncel
tracker-settings-update-blocked = Güncelleme yok; başka bir sürüm mevcut değil.
tracker-settings-update = Şimdi güncelle
tracker-settings-update-title = Aygıt yazılımı sürümü
tracker-settings-current-version = Mevcut
tracker-settings-latest-version = En son
tracker-settings-build-date = Derleme Tarihi
tracker-settings-bootloader = Önyükleyici
device-firmware-target = Hedef kart
device-firmware-size = Ürün yazılımı boyutu
device-firmware-ota = OTA protokolü
device-firmware-flash-base = Flaş bellek taban adresi
device-firmware-refresh = Ürün yazılımı bilgilerini yenile
device-firmware-pending = Yenileniyor…
device-firmware-success = Bilgiler yenilendi
device-firmware-failed = Yenileme başarısız

## Dongle settings
dongle-infos-model = Model
dongle-infos-hardware_revision = Donanım Revizyonu
dongle-status-connected = Bağlı
dongle-status-disconnected = Bağlantı kesildi
dongle-detail-open_serial_console = Device Console ({ $port })
dongle-settings-back = Takipçi listesine geri dön
dongle-settings-title = Dongle ayarları
dongle-settings-name_section = Dongle adı
dongle-settings-name_section-description = Ona sevimli bir takma ad ver :3
dongle-settings-name_section-placeholder = Futura'nın USB zımbırtısı
dongle-settings-update = Şimdi güncelle
dongle-settings-update-title = Aygıt yazılımı sürümü
dongle-settings-paired_trackers = Eşleştirilmiş Takipçiler
dongle-settings-paired_trackers-empty = Bu dongle ile henüz eşleştirilmiş takipçi yok.
dongle-settings-pair = Takipçi Eşleştir
dongle-settings-forget_tracker = Unut
dongle-settings-forget_tracker_aria = { $name } takipçisini unut
dongle-settings-telemetry-title = Canlı telemetri
dongle-settings-telemetry-select_trackers = Takipçileri seç
dongle-settings-telemetry-select_trackers-summary = { $count } / { $total } takipçi
dongle-settings-telemetry-show_min_max = Min/Maks
dongle-settings-telemetry-chart_rssi = Sinyal gücü (RSSI) · dBm
dongle-settings-telemetry-chart_loss = Paket kaybı · %
dongle-settings-telemetry-chart_gaps = Kayıp boşluğu olayları · TPS'ye göre paket boşlukları
dongle-settings-telemetry-footnote = Kayıp boşluğu olayları, paket güncellemelerinin takipçinin TPS hızına göre geciktiği bölgeleri işaretler. Daha koyu ve geniş işaretler daha uzun kesinti sürelerini gösterir.

# Accessible name and tooltip for the icon-only button that pauses/resumes the live telemetry feed
dongle-settings-telemetry-live-pause = Canlı akışı duraklat
dongle-settings-telemetry-live-resume = Canlı akışı sürdür

## Tracker part card info
tracker-part_card-unassigned = Atanmamış

## Body assignment menu
body_assignment_menu = Bu takipçinin nerede olmasını istiyorsunuz?
body_assignment_menu-description = Bu takipçinin atanmasını istediğiniz konumu seçin. Alternatif olarak, takipçileri tek tek yerine hepsini aynı anda yönetmeyi seçebilirsiniz.
body_assignment_menu-manage_trackers = Tüm takipçileri yönet

## Tracker assignment menu
# A -translation_key (with a dash in the front) means that it's a label.
# It can only be used in the translation file, it's nice for reusing names and that kind of stuff.
#
# We are using it here because english doesn't require changing the text in each case but
# maybe your language does.
# This line cares about multilines.
# <b>text</b> means that the text should be bold.
tracker_selection_menu-neck_warning = <b>Uyarı:</b> Boyun takipçisi çok sıkı ayarlanırsa ölümcül olabilir;
    kayış başınıza giden kan dolaşımını kesebilir!
tracker_selection_menu-neck_warning-done = Riskleri anlıyorum
tracker_selection_menu-neck_warning-cancel = İptal

## Mounting menu
mounting_selection_menu = Bu takipçinin nerede olmasını istiyorsunuz?
mounting_selection_menu-close = Kapat

## Sidebar settings
settings-advanced_section = Gelişmiş ayarlar
settings-sidebar-profiles = Profiller
settings-profiles-settings = Ayar profilleri
settings-profiles-settings-description = Kurulumunuz: takipçiler, çıktılar, sıfırlamalar, tuş atamaları ve diğer tüm ayarlar. Değiştirdiğinizde hemen uygulanır.
settings-profiles-user = Kullanıcı profilleri
settings-profiles-user-description = Takipçileri takan kişi: boy ve vücut oranları.
settings-profiles-new_settings = Yeni profil
settings-profiles-new_user = Yeni profil
settings-profiles-default_name = Profil { $n }
settings-profiles-start_from = Şundan başla
settings-profiles-start_from-defaults = Varsayılanlar
settings-profiles-start_from-copy = { $name } kopyası
settings-profiles-name = Profil adı
settings-profiles-create = Oluştur
settings-profiles-save = Kaydet
settings-profiles-cancel = İptal
settings-profiles-rename = Yeniden adlandır
settings-profiles-duplicate = Çoğalt
settings-profiles-delete = Sil
settings-profiles-delete-active = Bu profili silmek için başka bir profil seçin
settings-profiles-delete_action = Sil
settings-profiles-delete_confirm = "{ $name }" silinsin mi? Bu işlem geri alınamaz.
settings-profiles-copy_name = { $name } kopyası
settings-profiles-error-invalid_kind = Profil türü eksik.
settings-profiles-error-invalid_name = Adlar en fazla 64 karakter uzunluğunda olabilir ve yalnızca harf, rakam, boşluk, - ve _ içerebilir.
settings-profiles-error-already_exists = Bu adda bir profil zaten mevcut.
settings-profiles-error-not_found = Bu profil artık mevcut değil.
settings-profiles-error-is_active = Seçili profil silinemez. Önce başka bir profil seçin.
settings-sidebar-search = Ayarları ve sayfaları ara
settings-sidebar-search-empty = Aramanızla eşleşen sonuç yok
settings-sidebar-search-hint = Tüm ayarlarda ve sayfalarda aramak için yazın
settings-sidebar-search-navigate = Gezin
settings-sidebar-search-open = Aç
settings-sidebar-search-close = Kapat
settings-search-section-page = Sayfa
settings-search-manual_proportions = Manuel Vücut Oranları
settings-sidebar-general = Genel
settings-sidebar-outputs = Çıkışlar
settings-sidebar-routing = Kemik Yönlendirme
settings-sidebar-driver = SteamVR / Monado Sürücüsü
settings-sidebar-resets = Sıfırlamalar
settings-sidebar-continuous_calibration = Sürekli kalibrasyon
settings-sidebar-tracking = Takip
settings-sidebar-trackers = Takipçiler
settings-sidebar-interface = Arayüz
settings-sidebar-vrchat_osc = VRChat OSC
settings-sidebar-osc_vmc = Mocap ve VMC
settings-sidebar-utils = Araçlar
settings-sidebar-serial = Seri konsol
settings-sidebar-logs = Kayıtlar
settings-sidebar-appearance = Görünüm
settings-sidebar-home = Ana Ekran
settings-sidebar-checklist = Takip kontrol listesi
settings-sidebar-behavior = Davranış
settings-sidebar-firmware-tool = DIY Yazılım Aracı
settings-sidebar-vrc_warnings = VRChat Yapılandırma Uyarıları
settings-sidebar-advanced = Gelişmiş

## Bone routing settings
settings-routing = Kemik Yönlendirme
settings-routing-description = Her çıkışın ne göndereceğini seçin.
    SteamVR/Monado, VRChat OSC ve VMC farklı vücut bölgeleri kümesi alabilir.
settings-routing-mode = Yönlendirme modu
settings-routing-automatic-label = Otomatik yönlendirme
settings-routing-automatic-description = Hiçbir şeyin iki kez gönderilmemesi için her kemiği en uygun çıkışa gönderir. Her kemik için çıkışları kendiniz seçmek istiyorsanız kapatın.
settings-routing-bone = Kemik
settings-routing-cell-required = Bu çıkış için zorunlu
settings-routing-cell-unavailable = Çıkış bu platformda kullanılamıyor
settings-routing-cell-duplicate = Kemik birden fazla çıkışa yönlendirilmiş; bu durum uygulamalarda yinelenen takipçilerin görünmesine yol açabilir
settings-routing-duplicate-warning =
    { $bones } { $boneCount ->
    [one] kemiği
    *[other] kemikleri
    } birden fazla çıkışa ({ $outputs }) yönlendirilmiş; bu durum uygulamalarda yinelenen takipçilerin görünmesine yol açabilir.
settings-routing-outputs = Çıkışlar
settings-routing-bones = Kemikler
settings-routing-bones-description = Her çıkış için kemikleri kendiniz seçmek üzere Otomatik yönlendirmeyi kapatın.
settings-routing-legend-sent = Gönderilen
settings-routing-legend-not_sent = Destekleniyor, gönderilmiyor
settings-routing-legend-unsupported = Desteklenmiyor
settings-routing-legend-editable = Açılıp kapatılabilir
settings-routing-output-driver = SteamVR / Monado Sürücüsü
settings-routing-output-vrc_osc = VRChat OSC
settings-routing-output-vmc = VMC
settings-routing-output-bone-count = { $accepts } kemikten { $routed } tanesi yönlendirildi
settings-routing-output-badge-sending = Gönderiliyor
settings-routing-output-sending-description = Bağlı ve kemik verilerini alıyor.
settings-routing-output-badge-stopped = Çalışmıyor
settings-routing-output-stopped-description = SteamVR veya Monado sürücüsü bağlı değil.
settings-routing-output-badge-idle = Boşta
settings-routing-output-idle-description = Etkin, ancak uzak uç nokta bulunamadı.
settings-routing-output-badge-off = Kapalı
settings-routing-output-off-description = Ayarlarından devre dışı bırakılmış.
settings-routing-output-badge-empty = Yönlendirilen yok
settings-routing-output-empty-description = Etkin, ancak buna hiçbir kemik yönlendirilmemiş.
settings-routing-output-badge-unavailable = Kullanılamıyor
settings-routing-output-unavailable-description = Çıkış bu platformda kullanılamıyor.
settings-routing-group-spine = Omurga ve gövde
settings-routing-group-legs = Bacaklar
settings-routing-group-arms = Kollar
settings-routing-group-fingers = Parmaklar
settings-routing-row-left_fingers = Sol el parmakları
settings-routing-row-right_fingers = Sağ el parmakları
settings-routing-group-toes = Ayak parmakları
settings-routing-row-left_toes = Sol ayak parmakları
settings-routing-row-right_toes = Sağ ayak parmakları
settings-routing-hands-warning = Uyumlu bir kontrolcü bağlıyken { -app-name } takip edilen parmak eklemlerinin verilerini sağlar. Kontrolcü yoksa yerine sanal bir el kullanılır.
settings-routing-hands-question = Bu el SteamVR'a yönlendirilsin mi?
settings-routing-hands-warning-cancel = İptal
settings-routing-hands-warning-done = Elleri yönlendir
settings-routing-skeletal_hands = Parmak takibi için eli SteamVR'a yönlendirin. Uyumlu kontrolcülerin işlevleri korunur ve bu kontrolcüler takip edilmeyen eklemlerin verilerini sağlar.
settings-routing-legs-foot_merge_note = Sanal takipçi çıkışlarında her bacak için ayak bileği (alt bacak) ve ayak takipçileri tek bir ayak takipçisinde birleştirilir; bu nedenle taktığınızdan daha az sanal takipçi gönderilebilir. VMC alt bacak ve ayak kemiklerini ayrı göndermeye devam eder.
settings-routing-virtual_hand_suppressed-note = Kontrolcü takip yedeği devredeyken parmak takibi devam eder. Kontrolcü yoksa sanal el için aynı elde bir bilek IMU’su ve bir parmak sensörü gerekir.

## SteamVR / Monado output settings

settings-driver = SteamVR / Monado Sürücüsü
settings-driver-description = Hem SteamVR hem de Monado tarafından kullanılan SlimeVR sürücüsü ayarları.
settings-driver-output_group = Çıkış
settings-driver-data_group = Gönderilen veriler
settings-driver-enable = Etkinleştir
settings-driver-enable-description = Takipçilerinizi SlimeVR sürücüsü aracılığıyla SteamVR veya Monado'ya gönderin ve onlardan takipçi verisi alın. Bu kapalıysa { -app-name } uygulamasına hiç bağlanamazlar.
settings-driver-status-title = Durum
settings-driver-status-connection = Sürücü bağlantısı
settings-driver-status-badge-connected = Bağlı
settings-driver-status-badge-waiting = Bekleniyor
settings-driver-status-badge-disabled = Kapalı
settings-driver-status-badge-unavailable = Kullanılamıyor
settings-driver-status-badge-not_sending = Gönderilmiyor
settings-driver-status-connection-connected = Bir sürücü bağlı ve takipçilerinizi alıyor.
settings-driver-status-connection-input_only = Sanal takipçi çıkışı kapalı; başlık ve kontrolcü girişi aktif kalır.
settings-driver-status-connection-no_trackers = Sürücü bağlı ancak sanal takipçi gönderilmiyor.
settings-driver-status-connection-waiting = SteamVR veya Monado'nun SlimeVR sürücüsü üzerinden bağlanması bekleniyor.
settings-driver-status-connection-disabled = Kapalı olduğu için hiçbir şey bağlanamıyor.
settings-driver-status-connection-unavailable = Bu çıkış bu platformda mevcut değil.
settings-driver-status-trackers = Sanal takipçiler
settings-driver-status-trackers-count = { $count } sanal takipçi
settings-driver-status-trackers-off = SteamVR'a takipçi çıkışı kapalı. Başlık ve kontrolcü girişi aktif kalır.
settings-driver-status-trackers-empty-auto = Otomatik gönderilebilecek sanal takipçi yok. Takipçi atamalarını ve «Kemik Yönlendirme» ayarlarını kontrol edin.
settings-driver-status-trackers-empty-manual = Şu anda gönderilen sanal takipçi yok. «Kemik Yönlendirme» içindeki seçili kemikleri ve el takibi ayarlarını kontrol edin.
settings-driver-foot_merge_note = Her bacak için ayak bileği (alt bacak) ve ayak takipçileri tek bir ayak takipçisinde birleştirilir; bu nedenle SteamVR / Monado taktığınızdan daha az takipçi gösterebilir.
settings-driver-bones = Gönderilen kemikler
settings-driver-bones-description = Bu çıkışın hangi kemikleri göndereceği Kemik Yönlendirme bölümünde yapılandırılır.
settings-driver-bones-link = Kemik Yönlendirme'yi Aç
settings-driver-velocity = Hız verisi gönder
settings-driver-velocity-description = Sürücüye doğrusal ve açısal hız verisi gönderin. SteamVR/Monado takipçi poz tahminine ve bu veriyi bekleyen uygulamalarla uyumluluğa olanak tanır.
settings-driver-keep_output_on_exit = Keep SteamVR tracker output on exit
settings-driver-keep_output_on_exit-description = Hold the last virtual tracker poses in SteamVR instead of disconnecting them when the app exits or restarts for an update. Applies to the bundled { -app-name } OpenVR driver.
settings-driver-controller_fallback-group = Kontrolcü takip yedeği
settings-driver-controller_fallback-description = Optik kontrolcü takibi kaybolduğunda veya saptığında SteamVR kontrolcülerini kalibre edilmiş kol ve el IMU takipçileriyle sürün. Yerleşik { -app-name } OpenVR sürücüsünü gerektirir.
settings-driver-controller_fallback-beta_badge = Beta
settings-driver-controller_fallback-beta_notice = This feature is currently in beta and its usability has not been fully verified yet. Turn it off if controller tracking behaves unexpectedly.
settings-driver-controller_fallback-enable = Kontrolcü takip yedeğini etkinleştir
settings-driver-controller_fallback-enable-description = Desteklenen her el için kalibre edilmiş Üst Kol, Alt Kol ve El IMU takipçileri ile bir 6DoF başlık gerektirir. Sabit sapmayı eşleştirmek için takip edilen kontrolcülerinizi tutarken Tam sıfırlama yapın.
settings-driver-controller_fallback-deadzone = Poz ölü bölgesi
settings-driver-controller_fallback-deadzone-description = Yedeğin devralmasından önce IMU ile kontrolcü konumu arasındaki mesafe eşiği.
settings-driver-controller_fallback-interpolation = Yumuşak devir
settings-driver-controller_fallback-interpolation-description = Ara değerleme aralığı içinde yedeğe girerken ve yedekten çıkarken kontrolcü konumunu ve dönüşünü yumuşakça harmanlayın.
settings-driver-controller_fallback-interpolation_range = Ara değerleme aralığı
settings-driver-controller_fallback-interpolation_range-description = Devir harmanlamasının uygulanacağı maksimum mesafe. Bundan büyük sıçramalar anında geçiş yapar.
steamvr-fingers-reconnect-left = Parmak takibini etkinleştirmek için sol kontrolcüyü kapatıp tekrar açın.
steamvr-fingers-reconnect-right = Parmak takibini etkinleştirmek için sağ kontrolcüyü kapatıp tekrar açın.
steamvr-fingers-reconnect-both = Parmak takibini etkinleştirmek için her iki kontrolcüyü de kapatıp tekrar açın.
settings-driver-controller_fallback-left_hand = Sol kontrolcü
settings-driver-controller_fallback-right_hand = Sağ kontrolcü
settings-driver-controller_fallback-virtual_hand_suppressed = Çift pozları önlemek için sanal bilek takipçisi duraklatıldı. Parmak takibi kullanılabilir.
settings-driver-controller_fallback-hook-peer_unsupported = Bağlı sürücü Kontrolcü Takip Yedeği uzantılarını desteklemiyor. Yerleşik { -app-name } OpenVR sürücüsüne geçin.
settings-driver-controller_fallback-hook-runtime_unsupported = Kontrolcü pozu yakalama bu platform mimarisinde desteklenmiyor.
settings-driver-controller_fallback-hook-install_failed = Bu oturumda SteamVR kontrolcü pozu kancası yüklenemedi.
settings-driver-controller_fallback-state-unavailable = Kullanılamıyor
settings-driver-controller_fallback-state-checking = Kontrol ediliyor
settings-driver-controller_fallback-state-needs_full_reset = Tam sıfırlama gerekli
settings-driver-controller_fallback-state-pairing = Eşleştiriliyor
settings-driver-controller_fallback-state-armed = Hazır
settings-driver-controller_fallback-state-overriding = Yedek etkin
settings-driver-controller_fallback-state-recovering = Geri devrediliyor
settings-driver-controller_fallback-state-suspended = Askıya alındı
settings-driver-controller_fallback-state_desc-unavailable = Bu el için yedek etkin değil.
settings-driver-controller_fallback-state_desc-checking = Hazır duruma geçmeden önce kontrolcü koordinat çerçevesi SteamVR ile doğrulanıyor.
settings-driver-controller_fallback-state_desc-needs_full_reset = Sapmayı eşleştirmek için takip edilen kontrolcüyü tutarken Tam sıfırlama yapın.
settings-driver-controller_fallback-state_desc-pairing = Kontrolcü ile el arasındaki sapmayı kilitlemek için kısa süre sabit tutun.
settings-driver-controller_fallback-state_desc-armed = Optik kontrolcü takibi izleniyor; kayıp durumunda devralmaya hazır.
settings-driver-controller_fallback-state_desc-overriding = Kontrolcü pozu kol ve el IMU takipçilerinizden sürülüyor.
settings-driver-controller_fallback-state_desc-recovering = Yerel kontrolcü takibine yumuşakça geri dönülüyor.
settings-driver-controller_fallback-state_desc-suspended = Takip duraklatıldığı veya IMU verisi eskidiği için geçici olarak duraklatıldı.
settings-driver-controller_fallback-availability-missing_hand_imu = Bu ele fiziksel bir IMU takipçisi atayın.
settings-driver-controller_fallback-availability-missing_arm_imu = Bu tarafa fiziksel Üst Kol ve Alt Kol IMU takipçileri atayın.
settings-driver-controller_fallback-availability-needs_imu_calibration = Önce kol ve el IMU'larını kalibre etmek için Tam sıfırlama tamamlayın.
settings-driver-controller_fallback-availability-source_unavailable = Bir veya daha fazla kol/el IMU takipçisi çevrimdışı veya kullanılamıyor.
settings-driver-controller_fallback-availability-no_positional_head = Canlı bir 6DoF başlık konumu bekleniyor.
settings-driver-controller_fallback-availability-depends_on_controller = Kol zinciri bir SteamVR kontrolcüsüne bağlı; geri besleme döngüsünü önlemek için fiziksel IMU'lar atayın.
settings-driver-controller_fallback-availability-paused = Takip şu anda duraklatıldı.
settings-driver-controller_fallback-availability-reset_in_progress = Sıfırlama devam ediyor.
settings-driver-controller_fallback-reason-tracking_lost = Yerel kontrolcü takibi kayboldu; IMU'larla sürülüyor.
settings-driver-controller_fallback-reason-stalled = Yerel kontrolcü poz akışı durdu; IMU'larla sürülüyor.
settings-driver-controller_fallback-reason-diverged = Kontrolcü pozu ölü bölgenin dışına saptı; IMU'larla sürülüyor.
settings-driver-controller_fallback-reason-awaiting_native_motion = Optik takibin düzeldiğini doğrulamak için kontrolcüyü görüş alanında hafifçe hareket ettirin.
settings-driver-controller_fallback-reason-native_model_disagreement = Yerel kontrolcü akıcı hareket ediyor ancak IMU pozuyla uyuşmuyor; Tam sıfırlama ile yeniden kalibre edin.
settings-driver-controller_fallback-reason-transform_mismatch = Kontrolcü çerçeve öz denetimi SteamVR ham pozlarıyla eşleşmedi; güvenlik için geçersiz kılma devre dışı bırakıldı.
settings-driver-controller_fallback-reason-no_controller = Bu el için bağlı SteamVR kontrolcüsü algılanmadı.
settings-driver-controller_fallback-reason-space_unknown = SteamVR ayakta oyun alanı dönüşümü bekleniyor.
settings-driver-controller_fallback-reason-source_stale = Kol/el IMU poz akışı güncelliğini yitirdi; yerel takibe geri devredildi.
settings-driver-controller_fallback-reason-budget_exhausted = Kısa süreli kapanma sınırına ulaşıldı. Kumandanın canlı takibinin yeniden başlaması bekleniyor.
settings-driver-controller_fallback-mode-two_imu_armed = Üst kol ve ön kol IMU’ları kısa süreli kapanmalarda takibi devralmaya hazır.
settings-driver-controller_fallback-mode-two_imu_overriding = Kısa süreli kapanma sırasında takibi üst kol ve ön kol IMU’ları yürütüyor.

## Tracker mechanics
settings-general-mounting_method = Montaj kalibrasyonu yöntemi
settings-general-mounting_method-pose_only = Yalnızca poz montaj kalibrasyonu tarafından kullanılır.
settings-general-mounting_method-description = Takipçilerinizin montaj yönelimlerini kalibre etmek için hangi montaj kalibrasyonu yönteminin kullanılacağını seçin.
settings-general-tracker_mechanics-filtering = Filtreleme
settings-general-tracker_mechanics-filtering-smoothing-strength = Yumuşatma gücü
settings-general-tracker_mechanics-filtering-smoothing-strength-description = Hareketi yumuşatır. Devre dışı bırakmak için 0 olarak ayarlayın.
settings-general-tracker_mechanics-filtering-prediction-strength = Tahmin gücü
settings-general-tracker_mechanics-filtering-prediction-strength-description = Gecikmeyi telafi eder. Devre dışı bırakmak için 0 olarak ayarlayın.
settings-general-fk_settings-reset_behaviour_group = Sıfırlama davranışı
settings-general-tracker_mechanics-yaw-reset-smooth-time = Sapma (yaw) sıfırlama yumuşatma süresi
settings-general-tracker_mechanics-yaw-reset-smooth-time-description = Sapma (yaw) sıfırlaması yapıldığında takipçilerin dönüşünü yumuşatır. 0 sn yumuşatmayı devre dışı bırakır.
settings-general-tracker_mechanics-save_mounting_reset = Otomatik montaj kalibrasyonunu kaydet
settings-general-tracker_mechanics-save_mounting_reset-description = Yeniden başlatmalar arasında takipçiler için otomatik montaj kalibrasyonunu kaydeder. Oturumlar
    arasında takipçilerin yerinden oynamadığı bir kıyafet giyildiğinde kullanışlıdır. <b>Normal kullanıcılar için önerilmez!</b>
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset = Yatarken otomatik yaw sıfırlama
settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description = Sırtüstü veya yan yatarken baş ve kemik uzunlamasına eksenlerini kullanarak yatay sapmayı otomatik hizalar.
    Yan yatarken sıfırlama yaparken bacaklarınızı düz ve çenenizi nötr tutun.
settings-ipad-hid-title = SlimeNRF USB HID
settings-ipad-hid-description = M serisi çipli iPad’de Ayarlar → Genel → Sürücüler bölümünde SlimeNRF’yi açın.
hid-forward-title = Uzak alıcılar
hid-forward-description = SlimeNRF USB alıcılarını ağ üzerinden alın veya iletin.
hid-forward-host = Al
hid-forward-relay = İlet
hid-forward-host-help = Başka bir cihaza bağlı alıcıları kullanın. Dinlemeyi başlatıp iki cihazı eşleştirin.
hid-forward-relay-help = USB alıcılarınızı güvenilir bir ana bilgisayara iletin. Ana bilgisayar alıcıları denetleyebilir ve donanım yazılımlarını güncelleyebilir.
hid-forward-name = Cihaz adı
hid-forward-port = UDP bağlantı noktası
hid-forward-port-error = 1 ile 65535 arasında bir bağlantı noktası girin.
hid-forward-target = Ana bilgisayar adresi veya eşleştirme bağlantısı
hid-forward-search = Ana bilgisayar bul
hid-forward-searching = Ağdaki ana bilgisayarlar aranıyor…
hid-forward-verify = Her iki cihazdaki kodları karşılaştırın. Yalnızca kodlar eşleşiyorsa eşleştirin.
hid-forward-match = Kodlar eşleşiyor
hid-forward-reject = Reddet
hid-forward-wait = Diğer cihaz bekleniyor…
hid-forward-link-help = Elle eşleştirmek için bu adresi kullanın veya tek kullanımlık bağlantıyı özel olarak gönderin. Yeni bağlantı öncekini iptal eder.
hid-forward-copy = Eşleştirme bağlantısını kopyala
hid-forward-cancel-link = Bağlantıyı iptal et
hid-forward-trusted = Güvenilir cihazlar
hid-forward-forget = “{ $name }” unutulsun mu?
hid-forward-remote = Uzak
hid-forward-network = Ağ kaybı { $loss }
hid-forward-radio = Radyo kaybı { $loss }
hid-forward-jitter = Gecikme değişimi { $time }
hid-forward-redundancy = Yedeklilik { $mode }
hid-forward-permission = Yerel ağ erişimi
hid-forward-permission-help = Cihazları bulmak ve ağınızdaki bir ana bilgisayara bağlanmak için erişime izin verin.
hid-forward-allow = Erişime izin ver
hid-forward-awake = İletirken ekranı açık tut
hid-forward-awake-help = Düşük gecikmeli Wi-Fi yalnızca uygulama ön plandayken ve ekran açıkken çalışır.
hid-forward-active = Etkin izleyiciler ve iletilen alıcılar · { $count }
hid-forward-invalid-target = Geçerli bir ana makine adresi ve bağlantı noktası veya eşleştirme bağlantısı girin.
hid-forward-denied = Eşleştirme reddedildi veya süresi doldu. Her iki cihazda da yeniden başlatın.
hid-forward-pin-changed = Ana makinenin kimliği değişti. Kayıtlı kimliği silmeden önce cihazı doğrulayın.
hid-forward-interfaces = Kullanılabilir arayüzler
hid-forward-redundancy-mode = Hareket yedekliliği
hid-forward-redundancy-mode-help = Otomatik mod, paket kopyalarını yalnızca ağ kaybı algılandığında etkinleştirir. Parazitli Wi-Fi veya test için sabit bir düzey zorlayın.
hid-forward-redundancy-auto = Otomatik
hid-forward-redundancy-off = Kapalı
hid-forward-redundancy-copy1 = Copy-1 zorla
hid-forward-redundancy-copy2 = Copy-2 zorla
hid-forward-battery = Arka plan pil kullanımı
hid-forward-battery-restricted = Optimize
hid-forward-battery-unrestricted = Kısıtlanmamış
hid-forward-battery-restricted-help = Pil optimizasyonu ekran kapandığında aktarmayı duraklatabilir veya bağlantıyı kesebilir. Ekran kapalıyken kararlı aktarma için kısıtlanmamış arka plan kullanımına izin verin.
hid-forward-battery-unrestricted-help = Kısıtlanmamış arka plan kullanımı etkin. Bazı cihazlar ekran kapalıyken Wi-Fi gecikmesini veya USB gücünü yine de sınırlayabilir.
hid-forward-battery-allow = Kısıtlanmamış izin ver
hid-forward-service-inactive = Android ön plan takip hizmeti çalışmıyor. Uygulamayı yeniden açın veya sistem ayarlarından bildirimlere ve arka plan etkinliğine izin verin.
settings-general-tracker_mechanics-magnetometer_group = Manyetometre · Wi-Fi takipçileri
settings-general-tracker_mechanics-connection_group = Bağlantı
settings-general-tracker_mechanics-use_mag_on_all_trackers = Destekleyen tüm IMU takipçilerinde manyetometreyi kullan
settings-general-tracker_mechanics-use_mag_on_all_trackers-description = Uyumlu yazılıma sahip tüm takipçilerde manyetometreyi kullanarak kararlı manyetik ortamlarda kaymayı azaltır.
    Takipçi ayarlarından her takipçi için ayrı ayrı devre dışı bırakılabilir. <b>Bunu açıp kapatırken lütfen hiçbir takipçiyi kapatmayın!</b>
settings-general-tracker_mechanics-trackers_over_usb = USB üzerinden takipçiler
settings-general-tracker_mechanics-trackers_over_usb-description = USB üzerinden HID takipçi verisi almayı etkinleştirir. Bağlı takipçilerde <b>HID üzerinden bağlantı</b> seçeneğinin etkin olduğundan emin olun!
settings-general-tracker_mechanics-timeout_delay = Zaman aşımı gecikmesi
settings-general-tracker_mechanics-timeout_delay-description = Bağlantı kesildiğinde bir takipçinin '{ tracker-status-disconnected }' olarak işaretlenmesine kadar geçecek süre.
settings-continuous_calibration-description = Her 6 eksenli takipçi, hareketsizken kendi yön (yaw) kaymasını düzeltir. Hareket sırasında eklem hareketleri ve gövdenin öteleme hareketi kullanılır. Hızlı dönüşler ve darbeler sırasında bacak düzeltmeleri duraklatılır. Manyetometre veya optik referans kullanan takipçiler kendi yönlerini korur.
settings-continuous_calibration-enabled-label = Sürekli kalibrasyonu etkinleştir
settings-continuous_calibration-enabled-label-description = Tüm bağımsız 6 eksenli IMU takipçileri için otomatik yaw kayması düzeltmesini açar veya kapatır. Kapatıldığında öğrenilen yön düzeltmeleri silinir.
settings-continuous_calibration-status_group = Durum
settings-continuous_calibration-status-correction = Düzeltme
settings-continuous_calibration-status-position = Şu an algılanan pozisyon
settings-continuous_calibration-position-unknown = Tanınmadı
settings-continuous_calibration-position-standing = Ayakta
settings-continuous_calibration-position-sitting = Oturuyor
settings-continuous_calibration-position-flat = Yerde
settings-continuous_calibration-position-kneeling = Diz çökmüş
settings-continuous_calibration-trackers-missing = Şunlar için takipçi yok: { $parts }.
settings-continuous_calibration-status-badge-disabled = Kapalı
settings-continuous_calibration-status-badge-correcting = Etkin
settings-continuous_calibration-status-badge-not_correcting = Düzeltilmiyor
settings-continuous_calibration-status-text-disabled = 6 eksenli IMU yaw kaymasını otomatik düzeltmek için sürekli kalibrasyonu etkinleştirin.
settings-continuous_calibration-status-text-correcting = Hareket kaymayı ölçmeyi zorlaştırdığında kalibrasyon son düzeltmeyi korur.
settings-continuous_calibration-trackers_group = Etkin takipçiler
settings-continuous_calibration-tracker-tracking = İzleniyor
settings-continuous_calibration-tracker-bypass-mag = Manyetometre
settings-continuous_calibration-tracker-bypass-ref = Optik referans
settings-continuous_calibration-tracker-none = Henüz atanmış bir takipçi bağlı değil.
settings-continuous_calibration-tracker-sigma = Belirsizlik ±{ $sigma }
settings-continuous_calibration-tracker-mount_warn = Montaj ~{ $deg }
settings-continuous_calibration-status-text-pose_unusable = Hareket eden takipçiler bu pozda düzeltilmiyor.
settings-continuous_calibration-status-pose-name = { $pose }.
settings-continuous_calibration-status-badge-pose-ready = Hazır
settings-continuous_calibration-status-badge-pose-not_recorded = Kaydedilmedi
settings-continuous_calibration-status-badge-pose-disabled = Kapalı
settings-continuous_calibration-status-badge-pose-unknown = Tanınmıyor
settings-continuous_calibration-status-pose-ready = Hareket eden takipçiler bu pozla düzeltilebilir.
settings-continuous_calibration-status-pose-not_recorded = Hareket eden takipçilerin bu pozda düzeltilebilmesi için bu pozu kaydedin.
settings-continuous_calibration-status-pose-disabled = Bu poz kapatıldığı için hareket eden takipçiler bu pozda düzeltilmiyor.
settings-continuous_calibration-status-pose-unknown = Pozisyonunuz hiçbir pozla eşleşmiyor, bu nedenle hareket eden takipçiler düzeltilmiyor.
settings-continuous_calibration-status-largest_correction = En büyük düzeltme
settings-continuous_calibration-status-largest_correction-part = Son sıfırlamanızdan bu yana { $part }.
settings-continuous_calibration-status-largest_correction-none = Son sıfırlamanızdan bu yana hiçbir takipçi düzeltilmedi.
settings-continuous_calibration-status-largest_correction-off = Sürekli kalibrasyon kapalıyken hiçbir düzeltme yapılmaz.
settings-continuous_calibration-poses_group = Rahat pozlar
settings-continuous_calibration-poses_group-description = Hizalı Kal, oynadığınız her pozda bacaklarınızın nasıl durduğunu bilmeye ihtiyaç duyar. Kullandıklarınızı kaydedin. Yalnızca bacaklarınız ve gövdeniz kullanılır; kollarınız ve elleriniz herhangi bir yerde olabilir.
settings-continuous_calibration-pose-standing = Ayakta
settings-continuous_calibration-pose-standing-description = Bacaklarınız doğal duruşundayken rahat bir şekilde ayakta durun.
settings-continuous_calibration-pose-sitting = Sandalyede oturma
settings-continuous_calibration-pose-sitting-description = Ayaklarınız yere değecek şekilde sandalyede rahatça oturun.
settings-continuous_calibration-pose-flat = Yerde oturma veya sırtüstü uzanma
settings-continuous_calibration-pose-flat-description = Bacaklarınız önünüzde olacak şekilde yerde rahatça oturun.
settings-continuous_calibration-badge-recorded = Kaydedildi
settings-continuous_calibration-badge-not_recorded = Kaydedilmedi
settings-continuous_calibration-badge-default = Varsayılan
settings-continuous_calibration-record = Kaydet
settings-continuous_calibration-record_again = Tekrar kaydet
settings-continuous_calibration-toggle-record_first = Önce bu pozu kaydedin
settings-continuous_calibration-debug-label = Hata ayıklama
settings-continuous_calibration-debug-description = Sürekli kalibrasyon ile ilgili sorunları bildirirken lütfen ayarlarınızı da ekleyin.
settings-continuous_calibration-debug-copy-label = Ayarları panoya kopyala
settings-continuous_calibration-debug-copy-short = Kopyala

## Stay Aligned pose recorder
settings-continuous_calibration-recorder-close = İptal
settings-continuous_calibration-recorder-step-trackers = Takipçiler
settings-continuous_calibration-recorder-step-full_reset = Tam sıfırlama
settings-continuous_calibration-recorder-step-mounting = Montaj kalibrasyonu
settings-continuous_calibration-recorder-step-feet_mounting = Ayak kalibrasyonu
settings-continuous_calibration-recorder-step-record = Pozu kaydet
settings-continuous_calibration-recorder-trackers-intro = Hizalı Kal için bir göğüs, bel veya kalça takipçisi ile her iki uyluk ve her iki ayak bileği takipçisi gerekir.
settings-continuous_calibration-recorder-trackers-assign = Takipçileri ata
settings-continuous_calibration-recorder-full_reset-intro = Pozlar kalibre edilmiş takipçilerden ölçülür, bu nedenle önce takipçilerinize tam sıfırlama yapmanız gerekir.
settings-continuous_calibration-recorder-mounting-intro = Bacak yönleriniz takipçilerin nasıl yerleştirildiğine göre ölçülür, bu nedenle önce kalibre edilmeleri gerekir.
settings-continuous_calibration-recorder-feet_mounting-intro = Ayak açılarınız ayak takipçilerinin nasıl yerleştirildiğine göre ölçülür ve ayaklarınızın kendine özgü bir kalibrasyonu vardır.
settings-continuous_calibration-recorder-arms = Kollar ve eller herhangi bir konumda olabilir.
settings-continuous_calibration-recorder-record-step-0 = 1. "Başlat" düğmesine basın, ardından poza geçin.
settings-continuous_calibration-recorder-record-step-1 = 2. Sabit kalın. Tüm takipçileriniz sabitlendiği anda poz kaydedilir.
settings-continuous_calibration-recorder-start = Başlat
settings-continuous_calibration-recorder-start_over = Baştan başla
settings-continuous_calibration-recorder-try_again = Tekrar dene
settings-continuous_calibration-recorder-redo_preparation = Hazırlığı tekrarla
settings-continuous_calibration-recorder-live-hold = Pozu koruyun ve takipçilerinizi sabit tutun.
settings-continuous_calibration-recorder-live-wrong_pose = Yanlış poz.
settings-continuous_calibration-recorder-live-detected = Algılanan: { $position }.
settings-continuous_calibration-recorder-live-not_still = Bazı takipçiler sabit kalmadı.
settings-continuous_calibration-recorder-live-missing = Bazı takipçiler eksik.
settings-continuous_calibration-recorder-live-not_calibrated = Takipçilerinizin önce sıfırlanması gerekiyor.
settings-continuous_calibration-recorder-part-upper_body = Üst vücut
settings-continuous_calibration-recorder-state-still = Sabit
settings-continuous_calibration-recorder-state-moving = Hareketli

## Keybinds Page
settings-keybinds-description = Çeşitli kısayollar için tuş atamalarını değiştirin
keybind_config-keybind_name = Tuş ataması
keybind_config-keybind_value = Kombinasyon
keybind_config-keybind_delay = Gecikme (saniye)
settings-keybinds_full-reset = Tam sıfırlama
settings-keybinds_yaw-reset = Yaw sıfırlama
settings-keybinds_mounting-reset = Yerleşim sıfırlama
settings-keybinds_feet-mounting-reset = Ayak yerleşimi sıfırlama
settings-keybinds_pause-tracking = Takibi duraklat
settings-keybinds_reset-all-button = Tümünü sıfırla
settings-keybinds-system-managed-description = Masaüstü ortamınız genel kısayolları kendisi yönettiğinden, bunların sistem ayarlarınızdan değiştirilmesi gerekir.
settings-keybinds-open-system-settings-button = Sistem ayarlarını aç
settings-keybinds-system-managed-hint = Sistem ayarlarından belirleyin
settings-keybinds-unsupported-description = Genel tuş atamaları bu platformda desteklenmiyor.
settings-sidebar-keybinds = Tuş atamaları
settings-keybinds-recorder-modal-title = Şunun için tuş ata:
settings-keybinds-recorder-modal-unbind-button = Atamayı kaldır
settings-keybinds-recorder-modal-done-button = Bitti
settings-keybinds-recorder-modal-cancel-button = İptal
settings-keybinds-recorder-modal-key-enter = Enter
settings-keybinds-recorder-modal-key-backspace = Backspace
settings-keybinds-recorder-modal-key-escape = Esc
settings-keybinds-already-assigned = { $name } tarafından zaten kullanılıyor
settings-keybinds-click-to-record = Kısayol kaydetmek için tıklayın
settings-keybinds-change-shortcut = Kısayolu değiştirmek için tıklayın
settings-keybinds-reset-single = Tuş atamasını varsayılana sıfırla
settings-reset-single = Bu ayarı varsayılan değerine sıfırla
settings-keybinds-recorder-hint-recording = İstediğiniz tuşları basılı tutun, ardından bırakın
settings-keybinds-error-unsupported-key = Bu tuş bir kısayolda kullanılamaz
settings-keybinds-error-add-modifier = Bu tuşla birlikte Ctrl, Alt veya Super tuşunu basılı tutun

## FK/Tracking settings

# Floor clip:
# Why the name: came from the idea of noclip in video games, but is the opposite where clipping to the floor is a desired feature
# Definition: prevents the foot trackers from going lower than they were when a reset was performed
settings-general-fk_settings-leg_tweak-floor_clip = Zemine geçmeyi önleme

# Skating correction:
# Why the name: without this enabled the feet will often slide across the ground as if you're skating across the ground.
#  Since this largely prevents this, it corrects for it hence skating correction.
# Definition: Guesses when each foot is in contact with the ground and uses that information to lock them in place.
settings-general-fk_settings-leg_tweak-skating_correction = Kayma düzeltmesi
settings-general-fk_settings-leg_tweak-toe_snap = Parmak ucu hizalama
settings-general-fk_settings-leg_tweak-foot_plant = Ayağı yere sabitleme
settings-general-fk_settings-leg_tweak-skating_correction-amount = Kayma düzeltme gücü
settings-general-fk_settings-leg_tweak-skating_correction-amount-description = Daha yüksek bir değer daha güçlü düzeltme sağlar, ancak belirli hareketlerde doğruluğu azaltabilir.
settings-general-fk_settings-leg_tweak-skating_correction-description = Ayak kaymasını düzeltir, ancak belirli hareketler sırasında doğruluğu azaltabilir.
settings-general-fk_settings-leg_tweak-floor_clip-description = Ayaklar zeminin içine geçtiğinde onları yukarı kaydırarak zeminden geçmelerini önler.
settings-general-fk_settings-leg_tweak-toe_snap-description = Ayak takipçisi kullanılmadığında, parmak ucuna kalktığınızda ayaklarınızın dönüşünü tahmin eder.
settings-general-fk_settings-leg_tweak-foot_plant-description = Ayak takipçisi kullanılmadığında, ayaklarınız yere değdiğinde onları zemine paralel tutar.
settings-general-fk_settings-leg_fk = Bacak takibi
settings-general-fk_settings-knee_separation = Diz açıklığı açısı
settings-general-fk_settings-knee_separation-description = Pozitif değerler dizleri birbirinden uzaklaştırır, negatif değerler yaklaştırır. Açı her iki uyluğa ayrı ayrı uygulanır.
settings-general-fk_settings-leg_fk-reset_mounting_feet-v1 = Ayak yerleşimi kalibrasyonunu zorla
settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1 = Vücut yerleşimi kalibrasyonu sırasında ayak yerleşimi kalibrasyonunu zorla.
settings-general-fk_settings-leg_fk-mounting_foot_yaw = Poz kalibrasyonunda ayak dışa dönüklük açısı
settings-general-fk_settings-leg_fk-mounting_foot_yaw-description = Pozla takma kalibrasyonu sırasında varsayılan dışa doğru ayak dönüş açısı. Varsayılan 0 derecedir.
settings-general-fk_settings-constraints_group = Kısıtlamalar
settings-general-fk_settings-enforce_joint_constraints = İskelet sınırları
settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description = Eklemlerin sınırlarının ötesine dönmesini önler
settings-general-fk_settings-position_group = Konum takibi
settings-general-fk_settings-ik = Konum verisi
settings-general-fk_settings-ik-use_position-description = IK için konum verisi sağlayan takipçilerin konum verilerini kullanır. Bunu etkinleştirdiğinizde tam sıfırlama yapmayı ve oyun içinde yeniden kalibre etmeyi unutmayın.
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude = HMD yönelimini sıfırla
settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description = Tam sıfırlama yapıldığında VR başlığının dikey dönüşünü sıfırlar. VTubing veya hareket yakalama için başlığı alnınızda takarken kullanışlıdır. VR kullanımı için etkinleştirmeyin.
settings-general-fk_settings-arms_mounting_reset_mode = Kol yerleşimi sıfırlama modu
settings-general-fk_settings-arms_mounting_reset_mode-description = Yerleşim sıfırlaması için beklenen kol pozunu değiştirin.
settings-general-fk_settings-arms_mounting_reset_mode-back = Geriye
settings-general-fk_settings-arms_mounting_reset_mode-back-description = Üst kollarınızın geriye, alt kollarınızın ileriye doğru olmasını bekler. VR için önerilir.
settings-general-fk_settings-arms_mounting_reset_mode-t_pose = T pozu
settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description = Kollarınızın yanlara doğru kaldırılmış olmasını bekler.
settings-general-fk_settings-arms_mounting_reset_mode-forward = İleriye
settings-general-fk_settings-arms_mounting_reset_mode-forward-description = Kollarınızın ileriye doğru kaldırılmış olmasını bekler. VTubing için önerilir.
settings-general-fk_settings-skeleton_settings-ratios = İskelet oranları
settings-general-fk_settings-skeleton_settings-ratios-description = İskeletin davranışını ince ayarlayın. Bunları değiştirdikten sonra vücut oranlarınızı yeniden ayarlamanız gerekebilir.
settings-general-fk_settings-skeleton_settings-spine_curvature = Omurga eğriliği
settings-general-fk_settings-skeleton_settings-spine_curvature-description = Eğilirken omurganın düz kalmak yerine ne kadar büküleceğini belirler. Daha sert hareketler için düşük, daha esnek hareketler için yüksek bir değer kullanın.
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower = Eksik omurga takipçilerini yukarıdan aşağıya tahmin et
settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description = Eksik omurga takipçileri için üst takipçiler yerine alt takipçilere ne kadar güvenileceğini belirler. Daha fazla kalça ayrımı için düşük, uzanırken daha fazla kararlılık için yüksek bir değer kullanın.
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs = Üst bacak dönüşünü alt bacaklarla ilişkilendir
settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description = Üst bacaklarınızın dönme hareketinin alt bacaklarınızı ne kadar takip edeceğini belirler. Hareket yakalama için düşük, VR için yüksek bir değer kullanın.
settings-general-fk_settings-knee_alignment = Alt bacak hizalama telafisi
settings-general-fk_settings-knee_alignment-description = Ayakta dururken ve dizler 90° bükülüyken X bacak (valgus) veya O bacak (varus) alt bacak eğimini ayrı ayrı telafi eder. Pozitif değerler bilekleri dışa, negatif değerler içe eğer.
settings-general-fk_settings-knee_alignment-standing_left = Sol alt bacak (ayakta)
settings-general-fk_settings-knee_alignment-standing_left-description = Dik dururken sol kaval kemiğinin dışa (+) veya içe (-) yatma sapması.
settings-general-fk_settings-knee_alignment-standing_right = Sağ alt bacak (ayakta)
settings-general-fk_settings-knee_alignment-standing_right-description = Dik dururken sağ kaval kemiğinin dışa (+) veya içe (-) yatma sapması.
settings-general-fk_settings-knee_alignment-bent_left = Sol alt bacak (90° bükülü)
settings-general-fk_settings-knee_alignment-bent_left-description = Diz 90° bükülüyken (otururken gibi) sol kaval kemiğinin dışa (+) veya içe (-) eğimi.
settings-general-fk_settings-knee_alignment-bent_right = Sağ alt bacak (90° bükülü)
settings-general-fk_settings-knee_alignment-bent_right-description = Diz 90° bükülüyken (otururken gibi) sağ kaval kemiğinin dışa (+) veya içe (-) eğimi.
settings-general-fk_settings-self_localization-title = Hareket yakalama modu
settings-general-fk_settings-self_localization-description = Baş konumu bilinmediğinde vücudun ne kadar yer değiştirdiğini tahmin eder. Ölçülen baş konumu önceliklidir. Bu mod hem BVH hem de VMC için isteğe bağlıdır.

## Gesture control settings (tracker tapping)
settings-general-gesture_control-subtitle = Takipçi eylemleri
settings-general-gesture_control-description = Bir takipçiye art arda dokunarak veya düğmesine basarak sıfırlamaların tetiklenmesine olanak tanır.

# This is a unit: 3 taps, 2 taps, 1 tap
# $amount (Number) - Amount of taps (touches to the tracker's case)
settings-general-gesture_control-taps =
    { $amount ->
    [one] 1 dokunma
    *[other] { $amount } dokunma
    }

# This is a unit: 3 trackers, 2 trackers, 1 tracker
# $amount (Number) - Amount of trackers
settings-general-gesture_control-trackers =
    { $amount ->
    [one] 1 takipçi
    *[other] { $amount } takipçi
    }
settings-general-gesture_control-BUTTON = Düğme
settings-general-gesture_control-TAP = Dokunma
settings-general-gesture_control-BOTH = Her ikisi
settings-general-gesture_control-column-action = Eylem
settings-general-gesture_control-column-tracker = Takipçi
settings-general-gesture_control-column-method = Yöntem
settings-general-gesture_control-column-taps = Dokunma sayısı
settings-general-gesture_control-column-delay = Gecikme
settings-general-gesture_control-yawReset-name = Yaw sıfırlama
settings-general-gesture_control-fullReset-name = Tam sıfırlama
settings-general-gesture_control-mountingReset-name = Yerleşim kalibrasyonu

# The number of trackers that can have higher acceleration before a tap is rejected
settings-general-gesture_control-tapsTrackersOverThreshold = Dokunma eşiğini aşan takipçi sayısı
settings-general-gesture_control-numberTrackersOverThreshold-description = Dokunma algılama çalışmıyorsa bu değeri artırın. Yanlış tetiklemeleri önlemek için gerekenden fazla yükseltmeyin.

## Appearance settings
settings-interface-appearance = Görünüm
settings-interface-appearance-text_group = Metin
settings-interface-appearance-language_group = Dil
settings-utils-advanced-developer_group = Geliştirici
settings-general-interface-dev_mode = Geliştirici modu
settings-general-interface-dev_mode-description = This mode can be useful if you need in-depth data or need to interact with connected trackers on a more advanced level.
settings-general-interface-theme = Renk teması
settings-general-interface-theme-description = Tüm arayüzde kullanılan renkler.
settings-general-interface-lang = Dil seçin
settings-general-interface-lang-description = Varsayılan dili değiştirin.
settings-general-interface-lang-placeholder = Kullanılacak dili seçin

# Keep the font name untranslated
settings-interface-appearance-font = Arayüz yazı tipi
settings-interface-appearance-font-description = Arayüz tarafından kullanılan yazı tipini değiştirir.
settings-interface-appearance-font-placeholder = Varsayılan yazı tipi
settings-interface-appearance-font-os_font = Sistem yazı tipi
settings-interface-appearance-font-dangofbt_font = Varsayılan yazı tipi
settings-interface-appearance-font_size = Temel yazı tipi ölçeği
settings-interface-appearance-font_size-description = Bu ayar paneli dışındaki tüm arayüzün yazı tipi boyutunu etkiler.

## Notification settings
settings-general-interface-feedback_sound = Geri bildirim sesi
settings-general-interface-feedback_sound-description = Bu seçenek, bir sıfırlama tetiklendiğinde ses çalar.
settings-general-interface-feedback_sound-volume = Geri bildirim sesi düzeyi
settings-general-interface-feedback_sound-volume-description = Sıfırlama sesinin ne kadar yüksek olacağı.
settings-general-interface-connected_trackers_warning = Bağlı takipçi uyarısı
settings-general-interface-connected_trackers_warning-description = Bu seçenek, bir veya daha fazla takipçi bağlıyken { -app-name } uygulamasından çıkmaya çalıştığınızda bir açılır pencere gösterir. Pil ömrünü korumak için işiniz bittiğinde takipçilerinizi kapatmanızı hatırlatır.

## Behavior settings
settings-interface-behavior = Davranış
settings-interface-notifications = Bildirimler
settings-interface-behavior-desktop_group = Masaüstü
settings-interface-behavior-input_group = Girdi
settings-interface-behavior-privacy_group = Gizlilik
settings-general-interface-use_tray = Sistem tepsisine küçült
settings-general-interface-use_tray-description = { -app-name } Sunucusunu kapatmadan pencereyi kapatmanıza olanak tanır; böylece arayüz sizi rahatsız etmeden kullanmaya devam edebilirsiniz.
settings-general-interface-discord_presence = Etkinliği Discord'da paylaş
settings-general-interface-discord_presence-description = Discord istemcinize { -app-name } kullandığınızı ve kullandığınız IMU takipçi sayısını bildirir.
settings-general-interface-discord_presence-message =
    { $amount ->
    [0] { -app-name } kullanıyor
    [one] 1 takipçi kullanıyor
    *[other] { $amount } takipçi kullanıyor
    }
settings-interface-behavior-error_tracking = Sentry.io aracılığıyla hata toplama
settings-interface-behavior-error_tracking-label = Hataları geliştiricilere gönder
settings-interface-behavior-error_tracking-summary = Hataların bulunup düzeltilebilmesi için hata raporlarını ve tanılama verilerini paylaşın.
settings-interface-behavior-error_tracking-unconfigured = Hata bildirimi için hedef adres yapılandırılmamış. Hata raporları SlimeVR'a veya herhangi bir harici sunucuya gönderilmez.
settings-interface-behavior-error_tracking-no_personal_data = IP adresiniz veya kablosuz ağ bilgileriniz gibi <b>kişisel bilgileri toplamıyoruz</b>. { -app-name } gizliliğinize değer verir!
settings-interface-behavior-error_tracking-collects = En iyi kullanıcı deneyimini sunmak için şunları topluyoruz:
settings-interface-behavior-error_tracking-collects-errors = Hata raporları ve performans ölçümleri
settings-interface-behavior-error_tracking-collects-system = İşletim sistemi ve takipçi donanım bilgileri
settings-interface-behavior-error_tracking-collects-recordings = { -app-name } arayüzünün kayıtları (metin alanları gizlenir)
settings-interface-behavior-error_tracking-collects-usage = Hangi özellikleri kullandığınız
settings-interface-behavior-error_tracking-collects-proportions = Otomatik vücut oranlarını geliştirmemize yardımcı olmak için vücut oranlarınız
settings-interface-behavior-error_tracking-footer = Bu veriler kimliğinize değil rastgele bir kimliğe bağlanır ve { -app-name } ile ilgili hataları ve sorunları tespit etmemize yardımcı olur. Veriler Sentry.io aracılığıyla toplanır.
settings-interface-behavior-error_tracking-details = Neler topluyoruz
settings-interface-behavior-bvh_directory = BVH kayıtlarının kaydedileceği dizin
settings-interface-behavior-bvh_directory-description = Her seferinde dosya seçmek için bu alanı boş bırakın. Değişiklikler bir sonraki kayıttan itibaren geçerli olur.
settings-interface-behavior-bvh_directory-label = BVH kayıtları için dizin
settings-interface-behavior-bvh_directory-browse = Klasör seç…
settings-interface-behavior-bvh_directory-clear = Temizle
settings-interface-behavior-bvh_directory-placeholder = Her seferinde nereye kaydedileceğini sor
settings-interface-behavior-skeleton_mesh = İskelet önizleme stili
settings-interface-behavior-skeleton_mesh-description = Vücut önizlemesini basit çizgiler yerine katı 3D şekillerle çizer. Düşük donanımlı bilgisayarlarda bunu kapatın.
settings-interface-behavior-skeleton_mesh-label = 3D şekiller kullan
settings-interface-behavior-skeleton_mesh-lines = Çizgiler
settings-interface-behavior-skeleton_mesh-mesh = 3D şekiller
settings-interface-behavior-controller_nav = Oyun kumandası ile gezinme
settings-interface-behavior-controller_nav-description = Bir oyun kumandası ile arayüzde odaklanmayı hareket ettirin: yalnızca bir kumanda bağlıyken yön tuşları (D-pad) veya sol çubuk kontroller arasında gezinir, A etkinleştirir, B geri gider. Ok tuşlarıyla birlikte Ctrl veya Alt tuşunu basılı tutmak da odağı her zaman aynı şekilde hareket ettirir.

## Serial settings
settings-serial = USB Seri Konsol

# This cares about multilines
settings-serial-description = Bu, USB üzerinden seri iletişim için canlı bir bilgi akışıdır.
    Yazılım (firmware) veya donanım sorunlarını gidermek için yararlı olabilir.
settings-serial-connection_lost = Seri port bağlantısı kesildi. Yeniden bağlanılıyor...
settings-serial-busy = Bağlantı noktası bir yazılım güncellemesi tarafından kullanılıyor, konsol daha sonra devam edecek
settings-serial-opening = Seri port açılıyor...
settings-serial-open_failed = Seri port açılamadı. Başka bir programın kullanmadığından ve erişim izninizin olduğundan emin olun.
settings-serial-no_port = Seri cihaz seçilmedi
settings-serial-reboot = Yeniden Başlat
settings-serial-factory_reset = Fabrika Ayarlarına Sıfırla

# This cares about multilines
# <b>text</b> means that the text should be bold
settings-serial-factory_reset-warning = <b>Uyarı:</b> Bu işlem takipçiyi fabrika ayarlarına sıfırlayacaktır.
    Bu da Wi-Fi ve kalibrasyon ayarlarının <b>tümünün kaybolacağı anlamına gelir!</b>
settings-serial-factory_reset-warning-ok = Ben ne yaptığımı biliyorum
settings-serial-factory_reset-warning-cancel = İptal et
settings-serial-serial_select = Bir seri port seçin
settings-serial-get_wifi_scan = Wi-Fi Taraması Yap
settings-serial-enter_pairing = Eşleştirmeye Gir
settings-serial-exit_pairing = Eşleştirmeden Çık
settings-serial-calibrate = Kalibre Et
settings-serial-six_side_calibrate = 6 Yönlü Kalibre Et
settings-serial-dfu = DFU Moduna Gir
settings-serial-meow = Miyav!
settings-serial-save_logs = Dosyaya Kaydet
settings-serial-send_command = Gönder
settings-serial-send_command-placeholder = Komut...
settings-serial-history = Command history
settings-serial-disconnect = Bağlantıyı kes
settings-serial-connect = Bağlan
settings-serial-transport-hid = HID console
settings-serial-transport-cdc = USB serial (CDC)
settings-serial-kind-slimenrf_receiver = SlimeNRF Receiver
settings-serial-kind-slimenrf_tracker = SlimeNRF Tracker
settings-serial-kind-native_nrf = Native nRF USB
settings-serial-kind-esp_bridge = ESP serial bridge
settings-serial-kind-other = USB Serial
settings-serial-send_command-warning = <b>Uyarı:</b> Seri komutları çalıştırmak veri kaybına veya takipçilerin kullanılamaz hale gelmesine yol açabilir.
settings-serial-send_command-warning-ok = Ben ne yaptığımı biliyorum
settings-serial-send_command-warning-cancel = İptal
settings-serial-search = Çıktıda ara
settings-serial-commands = Komutlar
settings-serial-module = Modül
settings-serial-module-all = Tüm modüller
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
settings-logs = Günlükler
settings-logs-description = Günlükleri canlı olarak takip edin. Yardım isterken günlükleri dışa aktarın ve .zip dosyasını mesajınıza ekleyin.
settings-logs-tab-live = Canlı
settings-logs-tab-files = Dosyalar ({ $count })
settings-logs-copy = Gösterilen satırları kopyala
settings-logs-export_all = Tüm günlükleri dışa aktar (.zip)
settings-logs-export-title = Günlükleri dışa aktar
settings-logs-export-all = Tüm günlük dosyaları (.zip)
settings-logs-export-all-description = Hata bildirimleri için tüm günlük dosyaları
settings-logs-export-source = Yalnızca { $source } dosyaları (.zip)
settings-logs-export-selected =
    { $count ->
    [one] Seçili 1 dosyayı dışa aktar (.zip)
    *[other] Seçili { $count } dosyayı dışa aktar (.zip)
    }
settings-logs-sources = Kaynaklar
settings-logs-module = Modül
settings-logs-module-all = Tüm modüller
settings-logs-source-all = Tümü
settings-logs-source-dangofbt_server = Sunucu
settings-logs-source-gui = Arayüz
settings-logs-source-openvr_driver = OpenVR sürücüsü
settings-logs-source-bindings_provider = SteamVR kısayolları
settings-logs-level = Seviye
settings-logs-level-debug = Hata ayıklama
settings-logs-level-info = Bilgi
settings-logs-level-warn = Uyarı
settings-logs-level-error = Hata
settings-logs-logger = Günlükleyici
settings-logs-logger-all = Tümü
settings-logs-search = Mesajlarda ara
settings-logs-filters = Filtreler
settings-logs-details-show = Ayrıntıları göster
settings-logs-details-hide = Ayrıntıları gizle
settings-logs-new_lines =
    { $count ->
    [one] 1 yeni satır
    *[other] { $count } yeni satır
    }
settings-logs-status-live = Canlı
settings-logs-status-paused = Duraklatıldı
settings-logs-status-file = Dosya
settings-logs-lines =
    { $total ->
    [one] 1 satır
    *[other] { $total } satır
    }
settings-logs-lines-filtered = { $shown } / { $total } satır
settings-logs-pause = Duraklat
settings-logs-resume = Devam et
settings-logs-clear = Görünümü temizle
settings-logs-open_folder = Günlük klasörünü aç
settings-logs-back = Dosyalara dön
settings-logs-viewing = { $name } görüntüleniyor
settings-logs-files-empty = Henüz günlük dosyası yok.
settings-logs-files-current = geçerli
settings-logs-files-part = Bölüm { $part }
settings-logs-files-count =
    { $count ->
    [one] 1 dosya
    *[other] { $count } dosya
    }
settings-logs-files-view = Görüntüle
settings-logs-files-save = Kaydet
settings-logs-order-oldest_first = Önce en eski
settings-logs-order-newest_first = Önce en yeni
settings-logs-jump_latest = En yeniye git

## OSC VRChat settings
settings-osc-vrchat = VRChat OSC
settings-osc-vrchat-description-v1 = VRChat'in Eylem Menüsünde OSC > Etkin seçeneğini açın. Takibi SteamVR yaparken de avatar bilgilerini alabilirsiniz.
settings-osc-vrchat-output_group = Çıkış
settings-osc-vrchat-network_group = Ağ
settings-osc-vrchat-enable = OSC takipçileri
settings-osc-vrchat-enable-description = Takipçilerin konum ve yönelim bilgilerini OSC üzerinden VRChat'e gönderir. VRChat'i bilgisayarsız kullanıyorsanız bu seçeneği açın.
settings-osc-vrchat-avatar = Avatar bilgilerini al
settings-osc-vrchat-avatar-description = Başlığın yüksekliği ve el bilekleri arasındaki mesafe, avatarın iskeletine göre değil, takip verilerine göre belirlenir.
settings-osc-vrchat-avatar-id = Avatar kimliği
settings-osc-vrchat-eye-height = Avatarın göz yüksekliği (ölçeklendirme sonrası)
settings-osc-vrchat-headset-height = Başlık yüksekliği (takip alanında)
settings-osc-vrchat-wrist-distance = El bilekleri arasındaki mesafe
settings-osc-vrchat-wrist-hint = VRChat ayarlarının Tracking & IK bölümünde baş ve el bileği takip verilerinin OSC üzerinden paylaşılmasına izin verin.
settings-osc-vrchat-waiting = Henüz alınmadı
settings-driver-tracker-output = Takipçi verilerini SteamVR'a gönder
settings-driver-tracker-output-description = Bu seçeneği kapatsanız da başlıktan ve kontrolcülerden veri almaya devam edersiniz.
settings-routing-dual-title = Takipçi verileri için iki çıkış
settings-routing-dual-auto = Otomatik yönlendirme SteamVR'a öncelik verir. Manuel modda aynı vücut bölümüne ait verileri her iki bağlantı üzerinden gönderirseniz VRChat'te takipçiler çift görünebilir.
settings-routing-dual-overlap = Her iki çıkış da aynı vücut bölümlerine ait verileri gönderecek şekilde ayarlanmış. VRChat iki takipçi grubu gösterebilir.
settings-routing-only-driver = Yalnızca SteamVR kullan
settings-routing-only-osc = Yalnızca OSC kullan
settings-routing-keep-both = Her iki çıkışı da açık tut
settings-osc-vrchat-network = Ağ portları
settings-osc-vrchat-network-port_in =
    .label = Giriş Portu
    .placeholder = Giriş portu (varsayılan: 9001)
settings-osc-vrchat-network-port_out =
    .label = Çıkış Portu
    .placeholder = Çıkış portu (varsayılan: 9000)
settings-osc-vrchat-network-address = Ağ adresi
settings-osc-vrchat-network-address-description-v1 = Verilerin gönderileceği adresi seçin. VRChat için olduğu gibi bırakılabilir.
settings-osc-vrchat-network-address-placeholder = VRChat IP adresi

## VRChat OSC status
settings-osc-vrchat-status-title = Durum
settings-osc-vrchat-status-input = Giriş
settings-osc-vrchat-status-tracking = Rotasyon
settings-osc-vrchat-status-output = Çıkış
settings-osc-vrchat-status-oscquery = OSCQuery
settings-osc-vrchat-status-input-idle = Dinlenmiyor
settings-osc-vrchat-status-input-listening = {$port} portunda dinleniyor
settings-osc-vrchat-status-input-last-data = VRChat'ten son veri: {$elapsed}.
settings-osc-vrchat-status-input-no-data = VRChat'ten henüz veri alınmadı.
settings-osc-vrchat-status-tracking-received = Alınan son poz: {$elapsed}.
settings-osc-vrchat-status-tracking-disabled = VRChat bağlı, ancak baş/bilek takip verisi göndermiyor. VRChat ayarlarından OSC takip verisi anahtarını açın. <OscTrackingLink>Nasıl etkinleştirileceğini görün.</OscTrackingLink>
settings-osc-vrchat-status-tracking-unknown = VRChat'in bağlanması bekleniyor.
settings-osc-vrchat-status-output-idle = Hedef yok
settings-osc-vrchat-status-output-waiting = Hedef {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-sending = {$address}:{$port} adresine gönderiliyor ({$source})
settings-osc-vrchat-status-output-target = Hedef {$address}:{$port} ({$source})
settings-osc-vrchat-status-output-last-frame = Gönderilen son kare: {$elapsed}
settings-osc-vrchat-status-output-no-frame = Henüz kare gönderilmedi.
settings-osc-vrchat-status-source-manual = manuel
settings-osc-vrchat-status-source-auto = otomatik algılandı
settings-osc-vrchat-status-oscquery-disabled = OSCQuery kapalı
settings-osc-vrchat-status-oscquery-advertising = {$port} portunda yayınlanıyor
settings-osc-vrchat-status-oscquery-searching = Henüz VRChat istemcisi bulunamadı.
settings-osc-vrchat-status-oscquery-manual = Elle yapılandırılan ağ ayarları kullanılıyor.
settings-osc-vrchat-status-oscquery-discovered-title = Bulunan VRChat istemcileri:
settings-osc-vrchat-status-oscquery-switch = Değiştir
settings-osc-vrchat-status-oscquery-active = Etkin
settings-osc-vrchat-status-network-mode = Ağ modu
settings-osc-vrchat-status-network-mode-auto = Otomatik
settings-osc-vrchat-status-network-mode-manual = Manuel
settings-osc-vrchat-status-network-mode-manual_only = Yalnızca ağ modu manuel olduğunda kullanılır.
settings-osc-vrchat-status-network-mode-description = Otomatik mod VRChat'i OSCQuery üzerinden bulur. Manuel mod ise yapılandırılan adres ve portları kullanır.
settings-osc-vrchat-status-network-manual-description = Yerel giriş portunu ve VRChat OSC hedefini manuel olarak yapılandırın.
settings-osc-vrchat-status-badge-idle = Boşta
settings-osc-vrchat-status-badge-listening = Dinlemede
settings-osc-vrchat-status-badge-ready = Hazır
settings-osc-vrchat-status-badge-found = Bulundu
settings-osc-vrchat-status-badge-searching = Aranıyor
settings-osc-vrchat-status-badge-disabled = Devre dışı
settings-osc-vrchat-status-badge-error = Hata
settings-osc-vrchat-status-badge-received = Alındı
settings-osc-vrchat-status-badge-not-sent = Gönderilmedi
settings-osc-vrchat-status-badge-unknown = Bilinmeyen

## VMC OSC settings
settings-osc-vmc = Sanal Hareket Yakalama (VMC)
settings-osc-vmc-description = { -app-name } kemik verilerini göndermek ve diğer uygulamalardan kemik verisi almak için VMC (Virtual Motion Capture) protokolüne özgü ayarları değiştirin.
settings-mocap-position_group = Mocap konumlandırması
settings-mocap-bvh_group = BVH kaydı
settings-osc-vmc-output_group = VMC yayını
settings-osc-vmc-network_group = Ağ
settings-osc-vmc-enable = VMC’yi etkinleştir
settings-osc-vmc-enable-description = Veri gönderme ve almayı açın veya kapatın.
settings-osc-vmc-network = Ağ portları
settings-osc-vmc-network-description = VMC üzerinden veri dinleme ve gönderme portlarını ayarlayın.
settings-osc-vmc-network-port_in =
    .label = Giriş Portu
    .placeholder = Giriş portu (varsayılan: 39540)
settings-osc-vmc-network-port_out =
    .label = Çıkış Portu
    .placeholder = Çıkış portu (varsayılan: 39539)
settings-osc-vmc-network-address = Ağ adresi
settings-osc-vmc-network-address-description = VMC üzerinden verilerin gönderileceği adresi seçin.
settings-osc-vmc-network-address-placeholder = IPv4 adresi
settings-osc-vmc-avatar_group = Avatar
settings-osc-vmc-vrm = VRM Modeli
settings-osc-vmc-vrm-description = Modelin kemik oranlarını VMC’de kullanmak için bir VRM veya GLB modeli yükleyin.
settings-osc-vmc-vrm-untitled_model = Adsız model
settings-osc-vmc-vrm-file_select = Kullanmak için bir modeli sürükleyip bırakın veya <u>göz atın</u>
settings-osc-vmc-anchor_hip = Kalçaya sabitle
settings-osc-vmc-anchor_hip-description = Oturarak yayın yaparken kalçayı sabit tutar. Kalçanın hareketlerinizi takip etmesi için bu seçeneği kapatın.
settings-osc-vmc-mirror_tracking = Takibi aynala
settings-osc-vmc-mirror_tracking-description = Takibi yatay olarak aynala.
settings-osc-vmc-status-input = Giriş
settings-osc-vmc-status-output = Çıkış
settings-osc-vmc-status-vrm = VRM modeli
settings-osc-vmc-status-input-idle = Dinlenmiyor
settings-osc-vmc-status-input-listening = {$port} portunda dinleniyor
settings-osc-vmc-status-input-last-data = Alınan son veri: {$elapsed}.
settings-osc-vmc-status-input-no-data = Henüz veri alınmadı.
settings-osc-vmc-status-output-idle = Hedef yok
settings-osc-vmc-status-output-waiting = Hedef {$address}:{$port}, henüz kare gönderilmedi
settings-osc-vmc-status-output-sending = {$address}:{$port} adresine gönderiliyor
settings-osc-vmc-status-output-target = Hedef {$address}:{$port}
settings-osc-vmc-status-output-last-frame = Gönderilen son kare: {$elapsed}.
settings-osc-vmc-status-output-no-frame = Henüz kare gönderilmedi.
settings-osc-vmc-status-vrm-none = Model yüklenmedi, tahmini kemik ofsetleri kullanılıyor.
settings-osc-vmc-status-vrm-loaded = Model yüklendi, modelin kemik ofsetleri kullanılıyor.
settings-osc-vmc-status-title = Durum
settings-osc-vmc-status-badge-idle = Boşta
settings-osc-vmc-status-badge-listening = Dinlemede
settings-osc-vmc-status-badge-ready = Hazır
settings-osc-vmc-status-badge-disabled = Devre dışı
settings-osc-vmc-status-badge-error = Hata

## Common OSC settings
settings-osc-common-network-ports_match_error-v2 = Giriş ve çıkış portları aynı olamaz!
settings-osc-common-network-port_banned_error = { $port } portu kullanılamaz!

## Advanced settings
settings-utils-advanced = Gelişmiş
settings-utils-advanced-danger_zone = Tehlikeli alan
settings-utils-advanced-danger_zone-description = Bu işlemler ayarlarınızı siler ve geri alınamaz.
settings-utils-advanced-reset-gui = Arayüz ayarlarını sıfırla
settings-utils-advanced-reset-gui-description = Arayüz için varsayılan ayarları geri yükleyin.
settings-utils-advanced-reset-gui-label = Arayüzü sıfırla
settings-utils-advanced-reset-server = Takip ayarlarını sıfırla
settings-utils-advanced-reset-server-description = Varsayılan profillere geri dönün ve varsayılan takip ayarlarını geri yükleyin.
settings-utils-advanced-reset-server-label = Takibi sıfırla
settings-utils-advanced-reset-all = Tüm ayarları sıfırla
settings-utils-advanced-reset-all-description = Arayüz için varsayılan ayarları geri yükleyin ve varsayılan takip ayarlarıyla birlikte varsayılan profillere geri dönün.
settings-utils-advanced-reset-all-label = Tümünü sıfırla
settings-utils-advanced-reset_warning = <b>Uyarı:</b> Bu işlem { $type ->
    [gui] arayüz
    [server] takip
    *[all] tüm
    } ayarlarınızı varsayılanlara sıfırlayacaktır.{ $type ->
    [gui] {""}
    *[other] {" "}Varsayılan ayarlara ve kullanıcı profillerine geri döndürüleceksiniz.
    }
    Bunu yapmak istediğinizden emin misiniz?
settings-utils-advanced-reset_warning-reset = Ayarları sıfırla
settings-utils-advanced-reset_warning-cancel = İptal
settings-utils-advanced-folders_group = Klasörler
settings-utils-advanced-open_data-v1 = Yapılandırma klasörü
settings-utils-advanced-open_data-description-v1 = Yapılandırmayı içeren { -app-name } yapılandırma klasörünü dosya gezgininde açın
settings-utils-advanced-open_data-label = Klasörü aç
settings-utils-advanced-open_logs = Günlükler klasörü
settings-utils-advanced-open_logs-description = Uygulamanın günlüklerini içeren { -app-name } günlükler klasörünü dosya gezgininde açın
settings-utils-advanced-open_logs-label = Klasörü aç

## Home Screen
settings-home-list-layout = Takipçi listesi düzeni
settings-home-list-layout-desc = Ana ekran için olası düzenlerden birini seçin
settings-home-list-layout-grid = Izgara
settings-home-list-layout-table = Tablo
settings-home-table_columns = Tablo sütunları
settings-home-table_columns-desc = Takipçi tablosunda hangi sütunların gösterileceğini seçin
settings-home-table_columns-move_up = { $column } sütununu sola taşı
settings-home-table_columns-move_down = { $column } sütununu sağa taşı
settings-home-display_group = Görünüm
settings-home-tracker_display = Takipçi bilgisi
settings-home-tracker_display-desc = Takipçilerde hangi ek bilgilerin gösterileceğini seçin
settings-home-tracker_display-battery_runtime_estimate = Tahmini pil süresi
settings-home-tracker_display-battery_voltage = Pil voltajı
settings-home-tracker_display-numeric_signal = Sayısal sinyal gücü
settings-home-tracker_display-status_details = Takipçi durumu ayrıntıları
settings-home-sidebar = Sağ paneli göster
settings-home-sidebar-desc = Masaüstü ana ekranında takip kontrol listesi ve 3D iskelet önizleme panelini göster.
settings-home-sidebar_layout = Sağ panel düzeni
settings-home-sidebar_layout-desc = Takip kontrol listesi ve 3B önizlemenin paneli yarı yarıya mı paylaşacağını yoksa sırayla tam alan mı kaplayacağını seçin.
settings-home-sidebar_layout-split = Bölünmüş (50/50)
settings-home-sidebar_layout-full = Tam panel (etkini genişlet)
settings-home-preview_height = 3B önizlemede boyu göster
settings-home-preview_height-desc = 3B iskelet önizlemesinin sol üst köşesinde tahmini veya ayakta boy rozetini gösterir.

## Tracking Checklist
settings-tracking_checklist-active_steps = Etkin adımlar
settings-tracking_checklist-active_steps-desc = Takip kontrol listesinde hangi adımların görüneceğini seçin. Bir adımı kapatmak, yalnızca geçerli oturum için geçerli olan Yoksay seçeneğinin aksine, siz yeniden açana kadar adımı gizler.

## Setup/onboarding menu
onboarding-skip = Kurulumu atla
onboarding-continue = Devam et
onboarding-previous_step = Önceki adım
onboarding-setup_warning = <b>Uyarı:</b> İyi bir takip performansı için ilk kurulum gereklidir,
    { -app-name } uygulamasını ilk kez kullanıyorsanız bu kurulumu yapmanız gerekir.
onboarding-setup_warning-skip = Kurulumu atla
onboarding-setup_warning-cancel = Kuruluma devam et

## Quiz
onboarding-quiz_continue = Devam et
onboarding-quiz_back = Arka
onboarding-quiz-slimeset-title = Ne tür takipçiler bağlıyorsunuz?
onboarding-quiz-slimeset-official-sets = SlimeVR Takipçileri
onboarding-quiz-slimeset-thirdparty-sets = Üçüncü Taraf veya DIY Takipçiler
onboarding-quiz-slimeset-answer-regular = SlimeVR V1.0 ve V1.2
onboarding-quiz-slimeset-answer-butterfly = Butterfly
onboarding-quiz-slimeset-answer-wifi = Wi-Fi tabanlı takipçi
onboarding-quiz-slimeset-answer-dongle = Alıcı (dongle) tabanlı takipçi
onboarding-quiz-usage-title = Takipçilerinizi ne amaçla kullanıyorsunuz?
onboarding-quiz-usage-description = { -app-name } uygulamasını birden fazla amaçla kullanmayı planlıyorsanız ilgili ayarları daha sonra değiştirebilirsiniz.
onboarding-quiz-usage-answer-VRC = VR Oyunları (ör. VRChat)
onboarding-quiz-usage-answer-mocap_vtubing = Hareket Yakalama (Mocap) ve VTubing
onboarding-quiz-runtime-title = Oyunları SteamVR üzerinden mi yoksa doğrudan başlığın kendisinde mi (bağımsız) çalıştırıyorsunuz?
onboarding-quiz-runtime-answer-steamvr = SteamVR
onboarding-quiz-runtime-answer-standalone = Bağımsız (Standalone)
onboarding-quiz-mocap_preferences-title = Hareket Yakalama (Mocap) Tercihleri
onboarding-quiz-mocap_preferences-desc = { -app-name } uygulamasını hareket yakalama veya VTubing için nasıl kullanmayı planladığınızı belirtin
onboarding-quiz-mocap_preferences-playspace-title = Oyun alanınız nasıl?
onboarding-quiz-mocap_preferences-playspace-desc = Ayakta seçilirse { -app-name }, sizi tek bir noktaya sabitlemek yerine yürüme hareketlerini de takip etmeye çalışır.
onboarding-quiz-mocap_preferences-playspace-sitting = Oturarak
onboarding-quiz-mocap_preferences-playspace-standing = Ayakta
onboarding-quiz-mocap_preferences-vrm_model-title = Bir VRM modeliniz var mı? (İsteğe bağlı)
onboarding-quiz-mocap_preferences-vrm_model-desc = Bir VRM modeli yüklemek, takip kalitesini ve VMC kullanan uygulamalarla uyumluluğu artırır.
onboarding-quiz-mocap_preferences-head_tracker-title = Başınızda bir takipçi veya VR başlığı takılı mı?
onboarding-quiz-mocap_preferences-head_tracker-yes = Evet
onboarding-quiz-mocap_preferences-head_tracker-no = Hayır
onboarding-quiz-mocap_preferences-head_tracker_location-title = Baş takipçiniz nerede konumlandırılmış?
onboarding-quiz-mocap_preferences-head_tracker_location-forehead = Alın
onboarding-quiz-mocap_preferences-head_tracker_location-face = Yüz

## Wi-Fi setup
onboarding-wifi_creds-back-v2 = Geri dön
onboarding-wifi_creds-v2 = Wi-Fi kullanan takipçiler

# This cares about multilines
onboarding-wifi_creds-description-v2 = Çoğu takipçi (SlimeVR 1.0, 1.1 ve 1.2 takipçileri gibi) sunucuya bağlanmak için Wi-Fi kullanır.
    Cihazınızın şu anda bağlı olduğu Wi-Fi ağının bilgilerini girin.
onboarding-wifi_creds-continue = Wi-Fi ile devam et
onboarding-wifi_creds-submit = Gönder!
onboarding-wifi_creds-retry = Tekrar dene
onboarding-wifi_creds-ssid-label = Wi-Fi adı
onboarding-wifi_creds-ssid =
    .placeholder = Wi-Fi adını girin
onboarding-wifi_creds-ssid-required = Wi-Fi adı gereklidir
onboarding-wifi_creds-ssid-scan =
    .placeholder = Wi-Fi ağı seçin
onboarding-wifi_creds-network_band_tip = Takipçiler yalnızca 2.4GHz Wi-Fi ağlarını kullanabilir. Ağınız listede görünmüyorsa yönlendiricinizde (router) 2.4GHz bandının etkin olduğundan emin olun.
onboarding-wifi_creds-scan_idle = Yakındaki Wi-Fi ağlarını taramak için USB üzerinden bir takipçi bağlayın.
onboarding-wifi_creds-scanning = Wi-Fi ağları taranıyor...
onboarding-wifi_creds-scan_unsupported = Wi-Fi tarama bu takipçinin donanım yazılımında henüz desteklenmiyor. Ağ adınızı manuel olarak girin.
onboarding-wifi_creds-scan_failed = Takipçide Wi-Fi taraması başarısız oldu.
onboarding-wifi_creds-scan_error_no_device = Wi-Fi ağlarını taramak için USB üzerinden bağlı bir takipçi bulunamadı.
onboarding-wifi_creds-scan_error_no_logs = Wi-Fi taraması sırasında takipçiden seri port günlükleri okunamadı.
onboarding-wifi_creds-rescan = Yeniden tara
onboarding-wifi_creds-enter_manually = Ağınızı göremiyor musunuz? Manuel olarak girin
onboarding-wifi_creds-use_scanned = Bunun yerine taranan ağlardan seçin
onboarding-wifi_creds-password =
    .label = Şifre
    .placeholder = Wi-Fi şifrenizi girin
onboarding-wifi_creds-dongle-title = Alıcı (dongle) kullanan takipçiler
onboarding-wifi_creds-dongle-description = Takipçileriniz bir alıcı (dongle) ile geldiyse bunu cihazınıza takın; kullanıma hazır olacaksınız!
onboarding-wifi_creds-dongle-wip = Bu bölüm henüz geliştirme aşamasındadır. Alıcı (dongle) üzerinden bağlanan takipçileri yönetmek için yakında özel bir sayfa eklenecektir.
onboarding-wifi_creds-dongle-continue = Alıcı (dongle) ile devam et
onboarding-dongle-plug = Plug in your USB receiver, then turn on your trackers.
onboarding-dongle-manual = Follow the pairing instructions that came with your receiver.
onboarding-dongle-ready = Paired trackers: { $count }
onboarding-dongle-skip = Skip pairing

## Install info
install-info_udev-rules_modal_title = Donanım udev erişim kuralları bulunamadı
install-info_udev-rules_warning = Seri konsol erişimi ve alıcı (dongle) bağlantısı için udev üzerinden erişim kuralları gereklidir. udev kurallarını eklemek için aşağıdaki komutu terminalinize yapıştırın.
install-info_udev-rules_modal_button = Kapat
install-info_udev-rules_modal-dont-show-again_checkbox = Bir daha gösterme

## Setup start
onboarding-home = { -app-name } uygulamasına hoş geldiniz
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
onboarding-home-start = Kuruluma başlayalım!

## Tracker connection setup
onboarding-connect_tracker-title = Takipçilerinizi bağlayalım
onboarding-connect_tracker-description = Aşağıya Wi-Fi ağ bilgilerinizi girip bir kez gönderin. Şimdi veya daha sonra USB üzerinden bağlayacağınız her takipçi bu bilgileri otomatik olarak kullanacaktır.
onboarding-connect_tracker-learn_more = Daha fazla bilgi
onboarding-connect_tracker-issue-serial = Bağlanmakta sorun yaşıyorum!
onboarding-connect_tracker-usb = USB Takipçi
onboarding-connect_tracker-tracker_mac_name = Wi-Fi Takipçi ({ $suffix })
onboarding-connect_tracker-tracker_port_name = USB Takipçi ({ $port })
onboarding-connect_tracker-network_profile-ignore = Güvenlik duvarımı yapılandırdım ve ne yaptığımı biliyorum
onboarding-connect_tracker-waiting_first_title = İlk takipçiniz bekleniyor
onboarding-connect_tracker-waiting_first_desc = Başlamak için USB üzerinden bir tane takın.
onboarding-connect_tracker-scan_results_title = Ağı seçin ve şifreyi girin
onboarding-connect_tracker-scan_results_desc = Takipçilerinizi bağlamak için sol tarafa Wi-Fi bilgilerinizi girin.
onboarding-connect_tracker-all_caught_up = Her şey tamam. İstediğiniz zaman yenilerini takabilirsiniz
onboarding-connect_tracker-shake_tip = Hangisinin hangi takipçi olduğundan emin değil misiniz? Listede yanıp söndüğünü görmek için bir takipçiyi sallayın.
onboarding-connect_tracker-close = Kapat
onboarding-connect_tracker-connection_status-serial_init = Seri cihaza bağlanılıyor
onboarding-connect_tracker-connection_status-obtaining_mac_address = Takipçinin MAC adresi alınıyor
onboarding-connect_tracker-connection_status-provisioning = Wi-Fi bilgileri gönderiliyor
onboarding-connect_tracker-connection_status-connecting = Wi-Fi ağına bağlanılmaya çalışılıyor
onboarding-connect_tracker-connection_status-looking_for_server = Sunucu aranıyor
onboarding-connect_tracker-connection_status-connection_error = Wi-Fi ağına bağlanılamıyor
onboarding-connect_tracker-connection_status-could_not_find_server = Sunucu bulunamadı
onboarding-connect_tracker-connection_status-done = Sunucuya Bağlandı
onboarding-connect_tracker-connection_status-no_serial_log = Takipçiden günlükler alınamadı
onboarding-connect_tracker-connection_status-no_serial_device_found = USB üzerinden takipçi bulunamadı
onboarding-connect_tracker-connection_error-desc = Wi-Fi adını (SSID) ve şifrenizi doğru girdiğinizden ve 2.4GHz ağınızın etkin olduğundan emin olun.
onboarding-connect_tracker-could_not_find_server-desc = Takipçi Wi-Fi ağına bağlandı ancak yerel ağınızda { -app-name } sunucusunu bulamadı. Güvenlik duvarı ayarlarınızı kontrol edin.
onboarding-connect_serial-error-modal-no_serial_log = Takipçi açık mı?
onboarding-connect_serial-error-modal-no_serial_log-desc = Takipçinin açık olduğundan ve bilgisayarınıza bağlı olduğundan emin olun.

# $amount (Number) - Amount of trackers connected (this is a number, but you can use CLDR plural rules for your language)
# More info on https://www.unicode.org/cldr/cldr-aux/charts/22/supplemental/language_plural_rules.html
# English in this case only has 2 plural rules, which are "one" and "other",
# we use 0 in an explicit way because there is no plural rule in english for 0, so we directly say
# if $amount is 0 then we say "No trackers connected"
onboarding-connect_tracker-connected_trackers =
    { $amount ->
    [0] Bağlı takipçi yok
    [one] 1 takipçi bağlandı
    *[other] { $amount } takipçi bağlandı
    }
onboarding-connect_tracker-setting_up = Kuruluyor ({ $amount })
onboarding-connect_tracker-next = Tüm takipçilerimi bağladım

## Tracker assignment setup
onboarding-assign_trackers-title = Takipçileri ata
onboarding-assign_trackers-description = Hangi takipçinin nereye takılacağını seçelim. Bir takipçi yerleştirmek istediğiniz konuma tıklayın.
onboarding-assign_trackers-drag_description = Takipçi atamak için bir vücut bölgesine tıklayın. Taşımak için boş bir yere, yer değiştirmek için başka bir takipçinin üzerine sürükleyin.
onboarding-assign_trackers-reset_assignments = Tüm atamaları sıfırla

# Look at translation of onboarding-connect_tracker-connected_trackers on how to use plurals
# $assigned (Number) - Trackers that have been assigned a body part
# $trackers (Number) - Trackers connected to the server
onboarding-assign_trackers-assigned =
    { $trackers ->
    [one] { $assigned } / 1 takipçi atandı
    *[other] { $assigned } / { $trackers } takipçi atandı
    }
onboarding-assign_trackers-all_assigned-title = Tüm takipçiler atandı!
onboarding-assign_trackers-all_assigned-description = Bir sonraki adıma geçmeye hazırsınız
onboarding-assign_trackers-no_trackers-title = Bağlı takipçi yok
onboarding-assign_trackers-no_trackers-description = Bir vücut bölgesine atamaya başlamak için bir takipçi bağlayın
onboarding-assign_trackers-no_trackers-connect = Takipçileri bağla
onboarding-assign_trackers-show_all = Tüm vücut bölgelerini göster
onboarding-assign_trackers-show_all-short = Tüm bölgeleri göster
onboarding-assign_trackers-tap_modal-title = Atamak için dokunun
onboarding-assign_trackers-tap_modal-description = Atamak istediğiniz takipçiye iki kez hafifçe vurun veya düğmesine bir kez basın. Alternatif olarak listeden bir takipçiyi sürükleyip bırakabilirsiniz.
onboarding-assign_trackers-tap_modal-cancel = İptal
onboarding-assign_trackers-mobile-idle_title =
    { $remaining ->
    [one] Atanacak 1 takipçi kaldı
    *[other] Atanacak { $remaining } takipçi kaldı
    }
onboarding-assign_trackers-mobile-idle_hint = Vücut üzerindeki bir noktaya dokunun veya aşağıdaki listeyi açın
onboarding-assign_trackers-mobile-idle_hint-open = Bir takipçi seçin, ardından vücut üzerindeki yerine dokunun
onboarding-assign_trackers-mobile-choose_tracker = { $part } için bir takipçi seçin
onboarding-assign_trackers-mobile-choose_tracker-hint = Veya vücudunuzdaki takipçiye iki kez hafifçe vurun
onboarding-assign_trackers-mobile-choose_tracker-current = Şu anda: { $tracker }
onboarding-assign_trackers-mobile-choose_spot = { $tracker } için bir yer seçin
onboarding-assign_trackers-mobile-choose_spot-hint = Yukarıdaki vücut üzerindeki bir noktaya dokunun
onboarding-assign_trackers-mobile-unassign = { $part } atamasını kaldır
onboarding-assign_trackers-role-controller = Kontrolcü
onboarding-assign_trackers-role-fallback = Yedek
onboarding-assign_trackers-tab-body = Vücut
onboarding-assign_trackers-tab-fingers = Parmaklar
onboarding-assign_trackers-tab-toes = Ayak Parmakları
onboarding-assign_trackers-side-right = Sağ
onboarding-assign_trackers-side-left = Sol

# Accessible name for the left/right pill radiogroup in the assignment panel header
onboarding-assign_trackers-side = Vücut tarafı

# Accessible name for the mirror-view pill toggle in the assignment panel header
onboarding-assign_trackers-mirror = Ayna görünümü
onboarding-assign_trackers-finger-thumb = Başparmak
onboarding-assign_trackers-finger-index = İşaret parmağı
onboarding-assign_trackers-finger-middle = Orta parmak
onboarding-assign_trackers-finger-ring = Yüzük parmağı
onboarding-assign_trackers-finger-little = Serçe parmak
onboarding-assign_trackers-toes-middle = Orta ayak parmakları
onboarding-assign_trackers-toe-big = Ayak başparmağı
onboarding-assign_trackers-toe-index = İkinci ayak parmağı
onboarding-assign_trackers-toe-middle = Orta ayak parmağı
onboarding-assign_trackers-toe-ring = Dördüncü ayak parmağı
onboarding-assign_trackers-toe-little = Küçük ayak parmağı
onboarding-assign_trackers-joint-distal = Distal
onboarding-assign_trackers-joint-intermediate = Medial
onboarding-assign_trackers-joint-proximal = Proksimal
onboarding-assign_trackers-joint-metacarpal = Metakarpal

## Tracker assignment warnings
# Note for devs, number is used for representing boolean states per bit.
# $unassigned (Number) - Bits are based on BodyAssignment.ASSIGNMENT_RULES order
# $part (String) - the body part a tracker is assigned to
# $missing (String) - the body parts it still needs, already formatted as a list
onboarding-assign_trackers-warning = { $part } atandı ancak { $missing } atamasının da yapılması gerekiyor!

# $parts (String) - the body parts still missing a tracker, formatted as a list
# $count (Number) - how many of them there are
onboarding-assign_trackers-warning-required =
    { $count ->
    [one] { $parts } için hâlâ bir takipçi gerekiyor
    *[other] { $parts } için hâlâ takipçiler gerekiyor
    }

## Tracker mounting method choose
onboarding-choose_mounting = Hangi takma yönü kalibrasyon yöntemi kullanılsın?

# Multiline text
onboarding-choose_mounting-description = Takma yönü, takipçilerin vücudunuza yerleştirilme açısını düzeltir.

## Mounting method
mounting_method_modal-title = Takipçilerinizi nasıl kalibre etmek istersiniz?
mounting_method_modal-description = Takma yönü, takipçilerin vücudunuza yerleştirilme açısını düzeltir. Bunu daha sonra ayarlardan değiştirebilirsiniz.

# Italicized text
mounting_method-preparation = Adım veya poz ile kalibrasyondan önce dik durun ve tam sıfırlama yapın.
mounting_method-recommended = Önerilen
mounting_method-select = Seç
mounting_method-step = Adım ile takma yönü
mounting_method-step-description = Önce öne doğru bir adım atın. Yönlendirmeli modda ek hareketler yapmanız istenebilir.
mounting_method-step-needs_positional_head = Konum takibi yapabilen bir başlık veya takipçi gerektirir.
mounting_method-pose = Poz ile takma yönü
mounting_method-pose-description = Takipçilerinizi kalibre etmek için kayak pozisyonunda bekleyin.
mounting_method-manual = Manuel takma yönü
mounting_method-manual-description = Her takipçi için takma yönünü manuel olarak seçin.

## Tracker step mounting setup
onboarding-step_mounting-title = Adım ile Takma Yönü Kalibrasyonu
onboarding-step_mounting-description = Takipçilerinizin düzgün çalışabilmesi için, fiziksel yerleşimleriyle hizalanacak şekilde her birine bir takma yönü atamamız gerekir.
onboarding-step_mounting-step-title = Adım ile Takma Yönü Kalibrasyonu
onboarding-step_mounting-step-0 = 1. "Takma Yönü Kalibrasyonu" düğmesine basın.
onboarding-step_mounting-step-1 = 2. Sol ayağınızla dümdüz ileri bir adım atın, sonra sağ ayağınızı sol ayağınızın yanına getirin. Ayaklarınız kalça genişliğinde açık, kollarınız yanlarda olacak şekilde dik ve hareketsiz durun.

## Step mounting calibration
step_mounting-title = Adım ile Takma Yönü Kalibrasyonu

# $status (String) - StepMountingStatus enum member name
step_mounting-instructions-WAITING_FOR_MOVEMENT = Sol ayağınızla dümdüz ileri bir adım atın, sonra sağ ayağınızı sol ayağınızın yanına getirin. Ayaklarınız kalça genişliğinde açık, kollarınız yanlarda olacak şekilde dik ve hareketsiz durun.
step_mounting-instructions-RECORDING = Durduktan sonra kıpırdamayın, kayıt devam ediyor.
step_mounting-instructions-NEED_MORE_MOVEMENT = Gösterilen sonraki hareketi yapın. Ardından kollarınız yanlarda olacak şekilde yeniden dik durun ve kıpırdamayın.
step_mounting-instructions-PROCESSING = Lütfen bekleyin, takma yönü sapması hesaplanıyor...
step_mounting-status-WAITING_FOR_MOVEMENT = Hareket bekleniyor...
step_mounting-status-RECORDING = Adımınız kaydediliyor...
step_mounting-status-NEED_MORE_MOVEMENT = Bir adım daha atın veya geri adım atın...
step_mounting-status-PROCESSING = İşleniyor...
step_mounting-status-DONE = Tamamlandı!
step_mounting-status-ERROR_NO_DATA = Herhangi bir hareket algılanamadı. Tekrar deneyin.
step_mounting-status-ERROR_THRESHOLD_EXCEEDED = Hareketlerden tutarlı bir yön belirlenemedi. Gösterilen hareketi dönmeden yapın, tekrar dik durun ve yeniden deneyin.
step_mounting-status-ERROR_TIMEOUT = Hareket beklenirken zaman aşımına uğradı. Tekrar deneyin.
step_mounting-cancel = İptal
step_mounting-close = Kapat
step_mounting-recording = Son 8 sensör kaydı bu cihazda saklanır. Günlük klasöründe step-*.tsv dosyalarını arayın.
step_mounting-open-error = Günlük klasörü açılamadı.
step_mounting-next = Sonraki adım
step_mounting-retry = Tekrar dene
step_mounting-intro = Takipçilerin yönünü ileriye doğru tek adım atarak kalibre edin. Daha fazla veri gerekirse gösterilen ek hareketleri tek tek yapın.
step_mounting-quick-intro = Karşıya bakın ve başlama işaretine kadar kıpırdamayın. Ses açıksa bir uyarı sesi duyarsınız. Sol ayağınızla dümdüz ileri bir adım atın, sonra sağ ayağınızı sol ayağınızın yanına getirin. Ayaklarınız kalça genişliğinde açık, kollarınız yanlarda olacak şekilde dik ve hareketsiz durun. Başka hareket gerekmez.
step_mounting-quick-partial = Yalnızca kullanılabilir verisi olmayan takipçilerin ayarı değişmedi. Ayarlardan “Yönlendirmeli” seçeneğini deneyin.
step_mounting-space = Rahatça adım atıp kollarınızı kaldırabileceğiniz kadar yer açın. VR başlığınızın takip alanında kalın.
step_mounting-stance = Ayaklarınız kalça genişliğinde açık ve birbirine paralel, kollarınız yanlarda serbest olacak şekilde dik durun. Tam karşıya bakın ve hareket etmeniz istenene kadar kıpırdamayın.
step_mounting-ready = Her şey hazır. Başlat'a basarken dik duruşunuzu koruyun.
step_mounting-checking = Takipçilerin ve VR başlığının hazır olup olmadığı kontrol ediliyor…
step_mounting-keep-facing = Aynı yöne bakmaya devam edin. Hareket ederken ekranı görmek için başınızı çevirmeyin.
step_mounting-prepare-next = Sıradaki hareket
step_mounting-prepare-repeat = Son hareket net algılanamadı. Tekrarlamaya hazırlanın.
step_mounting-countdown = Sabit durun. { $seconds } sn sonra başlıyor
step_mounting-start-now = Şimdi başlayın
step_mounting-repeat-now = Şimdi bu hareketi tekrarlayın
step_mounting-motion-Stand-title = Dik ve hareketsiz durun
step_mounting-motion-Stand-description = Ayaklarınız kalça genişliğinde açık, birbirine paralel ve tabanlarınız tamamen yerde olsun. Kollarınızı yanlarda tutun ve tam karşıya bakın. Hareket etmeden önce sonraki yönergeyi bekleyin.
step_mounting-motion-Step-title = Rahatça bir adım atın
step_mounting-motion-Step-description = Sol ayağınızla dümdüz ileri bir adım atın, sonra sağ ayağınızı sol ayağınızın yanına getirin. Ayaklarınız kalça genişliğinde açık, kollarınız yanlarda olacak şekilde dik ve hareketsiz durun.
step_mounting-side-warning = Önce sağ taraf hareket etti. İlk adımı sol ayağınızla attıysanız bu atamaları kontrol edin.
step_mounting-side-arm = Sonraki adımda tekrarlanırsa sağ ile solu değiştir
step_mounting-side-disarm = Otomatik değişimi iptal et
step_mounting-side-swapped = Sağ ve sol yer değiştirdi. Tam sıfırlama yapıp yeniden kalibre edin.
step_mounting-side-undo = Değişimi geri al
step_mounting-motion-Step-again = Adım ölçülemeyecek kadar kısaydı. Güvenliyse yönünüzü değiştirmeden ileri veya geri rahat bir adım daha atın. Ayaklarınızı aynı hizaya getirip hareketsiz durun.
step_mounting-motion-Bend-title = Dizlerinizi hafifçe bükün
step_mounting-motion-Bend-description = Kollarınız yanlarda, hareketsiz durun. Dizlerinizi hafifçe bükerek diz kapaklarınızı ayak parmaklarınızın üzerine doğru ilerletin. Topuklarınızı yerden kaldırmayın. Tekrar doğrulun ve bir süre kıpırdamayın.
step_mounting-shin-weak = Kaval kemiğinin yönü belirsiz
step_mounting-shin-next-run = Bir sonraki kalibrasyonda karşıya bakın. Dizlerinizi bükmeden önce ve doğrulduktan sonra bir süre dik ve hareketsiz durun. Topuklarınızı kaldırmadan dizlerinizi ayak parmaklarınızın üzerine doğru ilerletin.
step_mounting-motion-Heels-title = Topuklarınızı kaldırıp indirin
step_mounting-motion-Heels-description = Ayak parmaklarınız yerde kalsın. İki topuğunuzu bir kez yavaşça kaldırın, kısa bir süre bekleyin ve ikisini birlikte indirin. Bir saniye kıpırdamadan durun ve sonraki yönergeyi bekleyin.
step_mounting-motion-Arms-title = İki kolunuzu bükmeden öne kaldırın
step_mounting-arm-stance = Sıfırlama sırasında ve adım atarken kollarınızı yanlarda, el bileklerinizi düz tutun. Kollarınızı sallamayın.
step_mounting-motion-Arms-description = El bileklerinizi düz tutun. İki kolunuzu da bükmeden yanlara değil, doğrudan öne doğru omuz hizasına kadar kaldırın. Kollarınızı yanlara indirin ve kıpırdamayın.
step_mounting-motion-Lean-title = Gövdenizi öne eğin
step_mounting-motion-Lean-description = Ayak tabanlarınız tamamen yerdeyken dönmeden kalçanızdan öne doğru eğilin. Tamamen doğrulun, kollarınızı yanlarınıza indirin ve kıpırdamayın.
step_mounting-replay = Hareketi tekrar göster
step_mounting-body-progress = Hazır vücut bölümleri: { $ready } / { $total }
step_mounting-body-results = Vücut bölümüne göre sonuçlar
step_mounting-issue-Pending = Gösterilen hareketi yapmanız bekleniyor
step_mounting-issue-Missing = Güncel örnek yok. Bu takipçiyi yeniden bağlayın
step_mounting-issue-Gap = Yeterli sayıda kesintisiz örnek yok
step_mounting-issue-Moving = Tekrar dik durun ve kıpırdamayın
step_mounting-issue-Weak = Yön belirsiz
step_mounting-issue-Inconsistent = Yön tutarsız
step_mounting-issue-Ready = Hazır. Bu deneme için saklandı
step_mounting-issue-Applied = Uygulandı
step_mounting-issue-AppliedEstimate = Uygulandı (tahmin)
step_mounting-issue-Unavailable = Uygulanmadı. Takipçi veya ataması değişti
step_mounting-unapplied-Pending = Değişmedi. Hareket tamamlanmadı
step_mounting-unapplied-Missing = Değişmedi. Takipçiden güncel örnek alınamadı
step_mounting-unapplied-Gap = Değişmedi. Yeterli kesintisiz veri yok
step_mounting-unapplied-Moving = Değişmedi. Hareket dik ve sabit bir duruşla bitmedi
step_mounting-unapplied-Weak = Değişmedi. Yön belirsizdi
step_mounting-unapplied-Inconsistent = Değişmedi. Ölçülen yönler birbiriyle uyuşmadı
step_mounting-unapplied-Ready = Tahmin hazır ancak uygulanmadı
step_mounting-unapplied-Unavailable = Değişmedi. Takipçi veya ataması değişti
step_mounting-result-applied = Toplam { $total } vücut bölümünden { $applied } tanesine takma yönü kalibrasyonu uygulandı.
step_mounting-result-partial = Toplam { $total } vücut bölümünden { $applied } tanesine takma yönü kalibrasyonu uygulandı. Diğerleri değişmedi.
step_mounting-result-none = Takma yönlerinde değişiklik yapılmadı. İlgili vücut bölümlerini kontrol edip yeniden başlayın.
step_mounting-verify-title = Sonucu kontrol edin
step_mounting-verify-description = Önce sol, sonra sağ dizinizi kaldırın. İki dizinizin de öne baktığından emin olun. Önce bir ayağınızın, sonra diğerinin parmaklarını kaldırın. Modelde karşı taraf hareket ediyorsa yeniden kalibre etmeden önce atamaları kontrol edin.
step_mounting-verify-arms = Önce sol, sonra sağ kolunuzu kaldırın. Modelde aynı taraftaki kol ve elin hareket ettiğinden emin olun. Diğer taraf hareket ediyorsa kol ve el atamalarını kontrol edin.
step_mounting-start-new = Yeni kalibrasyon başlat
step_mounting-error-start = Takma yönü kalibrasyonu başlatılamadı.
step_mounting-error-cancel = Takma yönü kalibrasyonu iptal edilemedi.
step_mounting-error-reset = Tam sıfırlama yapılamadı.
step_mounting-error-directions = Hareketlerden tutarlı bir yön belirlenemedi. Gösterilen hareketi dönmeden yapın, tekrar dik durun ve yeniden deneyin.
step_mounting-status-ERROR_HEAD_TRACKING = VR başlığının takibi değişti veya durdu. Takip alanında kalın, takip kararlı hâle gelince yeniden başlayın. Takma yönlerinde değişiklik yapılmadı.
overlay-repeat-motion = Hareketi tekrarla
overlay-retry-unapplied = Eksik kısımları yeniden ölç
overlay-details = Ayrıntılar
overlay-next = Sonraki
overlay-previous = Önceki
overlay-saving = Kalibrasyon kaydediliyor…
overlay-save-failed = Kalibrasyon kaydedilemedi.
overlay-input-unavailable = Kontrolcüler kullanılamıyor. Bilgisayarda devam edin.
overlay-display = Görünüm
overlay-low-battery = Pil azaldı
overlay-pin = Odaya sabitle
overlay-unpin = Başı takip et
overlay-drag = Yüzen paneli taşımak için başlığa doğrultup tetiği basılı tutun.
overlay-distance = Mesafe
overlay-height = Yükseklik
overlay-size = Boyut
overlay-opacity = Opaklık
overlay-defaults = Varsayılanlar
overlay-display-error = Görünüm ayarları kaydedilemedi.
overlay-action-error = İşlem kullanılamıyor. Cihazlarınızı kontrol edin.
overlay-swap-armed = Yer değişimini onaylamak için adımı tekrarlayın.
overlay-back = Geri
overlay-paused = Ölçüm duraklatıldı
overlay-pause = Ölçümü duraklat
overlay-resume = Ölçüme devam et
overlay-retry-save = Kaydetmeyi tekrar dene
overlay-height-calibration = Boy ölç
settings-general-step_mounting_algorithm = Adım montaj algoritması
settings-general-step_mounting_algorithm-description = Adım montajının adımınızdan takipçi yönünü nasıl tahmin edeceğini seçin.
settings-general-step_mounting_algorithm-enhanced = Yönlendirmeli
settings-general-step_mounting_algorithm-enhanced-description = Adım sırasındaki yer değiştirmeyi ve takipçilerin dönüşünü dikkate alır. Yalnızca yön belirsiz kaldığında ek hareket ister.
settings-general-step_mounting_algorithm-quick = Hızlı Adım
settings-general-step_mounting_algorithm-quick-description = Tek adım yeterlidir. Her takipçi için tahmin edilen yön, güven düzeyi düşük olsa bile uygulanır.
settings-general-step_mounting_algorithm-quick-warning = Hızlı Adım daha az hassas sonuçlar verebilir.
settings-general-step_mounting_algorithm-classic = Klasik
settings-general-step_mounting_algorithm-classic-description = SlimeVR ile uyumludur: ivmeyi en az 3 saniyelik pencerede iki kez entegre eder ve uç nokta yer değiştirmesini karşılaştırır.
settings-general-fk_settings-constraint_mode = Eklem kısıtlama profili
settings-general-fk_settings-constraint_mode-description = A/B karşılaştırması için ayrıştırılmış anatomik sınırlar ile SlimeVR kısıtlama konileri arasında seçim yapın.
settings-general-fk_settings-constraint_mode-anatomical = Geliştirilmiş (Anatomik)
settings-general-fk_settings-constraint_mode-anatomical-description = Ayak bileği sapmasını inversiyon/eversiyondan ayırır, diz dönmesini bükülmeye bağlar, dirseğin yana bükülmesini ön kol dönüşünden ayırır ve IK sonrasında ayakları yeniden kısıtlar.
settings-general-fk_settings-constraint_mode-classic = Klasik
settings-general-fk_settings-constraint_mode-classic-description = SlimeVR kısıtlama konileriyle uyumludur (55° ayak bileği konisi, 65° diz konisi, IK sonrası ayak bileği yeniden kısıtlaması yok).

## Tracker manual mounting setup
onboarding-manual_mounting = Elle Montaj
onboarding-manual_mounting-description = Her takipçiye tıklayın ve hangi yönde takıldığını seçin
onboarding-manual_mounting-next = Sonraki adım
onboarding-manual_mounting-automatic-title = Otomatik montajlı
onboarding-manual_mounting-automatic-description = Bunlar bir montaj kalibrasyonu tarafından ayarlandı. Yönünü elle ayarlamak için birini seçin.
onboarding-manual_mounting-assign_link-title = Takipçi eksik mi?
onboarding-manual_mounting-assign_link-description = Burada yalnızca bir vücut bölümüne atanmış takipçiler görünür

## Tracker automatic mounting setup
onboarding-automatic_mounting-title = Montaj Kalibrasyonu
onboarding-automatic_mounting-description = Takipçilerinizin çalışması için, fiziksel takipçi yerleşiminizle hizalamak üzere takipçilerinize bir montaj yönü atamamız gerekir.
onboarding-automatic_mounting-manual_mounting = Elle montaj
onboarding-automatic_mounting-next = Sonraki adım
onboarding-automatic_mounting-prev_step = Önceki adım
onboarding-automatic_mounting-done-title = Montaj yönleri kalibre edildi.
onboarding-automatic_mounting-done-description = Montaj kalibrasyonunuz tamamlandı!
onboarding-automatic_mounting-done-restart = Tekrar dene
onboarding-automatic_mounting-mounting_reset-title = Montaj Kalibrasyonu
onboarding-automatic_mounting-mounting_reset-step-0 = 1. Bacaklarınız bükülü ve üst gövdeniz öne eğik şekilde{ $feet ->
    [tiptoe] , parmak uçlarınızda durarak
    *[flat] { "" }
    } "kayak" pozisyonunda çömelin. { $arms ->
    [forward] Kollarınızı doğrudan önünüze doğru uzatın.
    [tpose_up] Kollarınızı 90 derece açıyla yanlara doğru uzatın.
    [tpose_down] Kollarınızı yanlarınızda serbest bırakın.
    *[back] Kollarınızı bükülü tutun.
    }
onboarding-automatic_mounting-mounting_reset-step-1 = 2. "Montaj kalibrasyonu" düğmesine basın ve takipçilerin montaj yönleri sıfırlanmadan önce 3 saniye bekleyin.
onboarding-automatic_mounting-mounting_reset-feet-step-0 = 1. Her iki ayağınız da ileri bakacak şekilde parmak uçlarınızda durun. Alternatif olarak bunu bir sandalyede oturarak da yapabilirsiniz.
onboarding-automatic_mounting-mounting_reset-feet-step-1 = 2. "Ayak kalibrasyonu" düğmesine basın ve takipçilerin montaj yönleri sıfırlanmadan önce 3 saniye bekleyin.
onboarding-automatic_mounting-preparation-title = Hazırlık
onboarding-automatic_mounting-preparation-v2-step-0 = 1. "Tam Sıfırlama" düğmesine basın.
onboarding-automatic_mounting-preparation-v2-step-1 = 2. Kollarınız yanlarınızda olacak şekilde dik durun. İleri baktığınızdan emin olun.
onboarding-automatic_mounting-preparation-v2-step-2 = 3. 3 saniyelik zamanlayıcı bitene kadar bu pozisyonu koruyun.
onboarding-automatic_mounting-preparation-v2-done = Görünüşe göre yakın zamanda zaten tam sıfırlama yapmışsınız!
onboarding-automatic_mounting-preparation-example-front = Bacaklarınız paralel, kollarınız yanlarınızda olacak şekilde dik durun ve ileri bakın.
onboarding-automatic_mounting-preparation-example-side = Yandan bakıldığında dik durun ve eğilmeyin.
onboarding-automatic_mounting-preparation-example-wrong = Bacaklarınızı veya kollarınızı açmayın.
onboarding-automatic_mounting-return-home = Bitti

## Tracker manual proportions setup
onboarding-manual_proportions-back-scaled = Ölçekli Oranlara geri dön
onboarding-manual_proportions-fine_tuning_button = Oranlara otomatik ince ayar yap
onboarding-manual_proportions-fine_tuning_button-disabled-tooltip = Otomatik ince ayarı kullanmak için lütfen bir VR başlığı bağlayın
onboarding-manual_proportions-arms_from_controllers = Kolları kontrolcülerden ayarla
onboarding-manual_proportions-arms_from_controllers-tip = Üst ve ön kol uzunluğunu ayarlamak için geri sayım bitmeden kontrolcüleri tutarak kollarınızı düz uzatın.
onboarding-manual_proportions-arms_from_controllers-disabled_tip = Kol uzunluğunu ölçmek için bir VR başlığı ve en az bir izlenen kontrolcü bağlayın.
onboarding-manual_proportions-export = Oranları dışa aktar
onboarding-manual_proportions-import = Oranları içe aktar
onboarding-manual_proportions-normal_increment = Normal artış
onboarding-manual_proportions-precise_increment = Hassas artış
onboarding-manual_proportions-grouped_proportions = Gruplanmış oranlar
onboarding-manual_proportions-all_proportions = Tüm oranlar
onboarding-manual_proportions-estimated_height = Tahmini kullanıcı boyu

## Tracker automatic proportions setup
onboarding-automatic_proportions-back = Elle Oranlara geri dön
onboarding-automatic_proportions-title = Vücudunuzu ölçün
onboarding-automatic_proportions-description = Takipçilerinizin çalışması için kemiklerinizin uzunluğunu bilmemiz gerekir. Bu kısa kalibrasyon bunu sizin için ölçecektir.
onboarding-automatic_proportions-prev_step = Önceki adım
onboarding-automatic_proportions-put_trackers_on-title = Takipçilerinizi takın
onboarding-automatic_proportions-put_trackers_on-description = Oranlarınızı kalibre etmek için az önce atadığınız takipçileri kullanacağız. Tüm takipçilerinizi takın; hangisinin hangisi olduğunu sağdaki şekilde görebilirsiniz.
onboarding-automatic_proportions-put_trackers_on-next = Tüm takipçilerimi taktım
onboarding-automatic_proportions-requirements-title = Gereksinimler

# Each line of text is a different list item
onboarding-automatic_proportions-requirements-descriptionv2 = En azından ayaklarınızı takip etmeye yetecek kadar takipçiniz var (genellikle 5 takipçi).
    Takipçileriniz ve başlığınız açık ve üzerinize takılı.
    Takipçileriniz ve başlığınız { -app-name } sunucusuna bağlı ve düzgün çalışıyor (ör. takılma, bağlantı kesilmesi vb. yok).
    Başlığınız { -app-name } sunucusuna konum verisi bildiriyor (bu genellikle SteamVR'ın çalışıyor olması ve SlimeVR'ın SteamVR sürücüsü kullanılarak { -app-name } uygulamasına bağlı olması anlamına gelir).
    Takibiniz çalışıyor ve hareketlerinizi doğru şekilde yansıtıyor (ör. tam sıfırlama yaptınız ve tekme atarken, eğilirken, otururken vb. doğru yöne hareket ediyorlar).
onboarding-automatic_proportions-requirements-next = Gereksinimleri okudum
onboarding-automatic_proportions-start_recording-title = Hareket etmeye hazırlanın
onboarding-automatic_proportions-start_recording-description = Şimdi belirli pozları ve hareketleri kaydedeceğiz. Bunlar bir sonraki ekranda gösterilecek. Düğmeye basıldığında başlamaya hazır olun!
onboarding-automatic_proportions-start_recording-next = Kaydı Başlat
onboarding-automatic_proportions-recording-title = KAYIT
onboarding-automatic_proportions-recording-description-p0 = Kayıt sürüyor...
onboarding-automatic_proportions-recording-description-p1 = Aşağıda gösterilen hareketleri yapın:

# Each line of text is a different list item
onboarding-automatic_proportions-recording-steps = Dik durarak başınızı dairesel şekilde döndürün.
    Sırtınızı öne eğip çömelin. Çömelmiş haldeyken önce solunuza, ardından sağınıza bakın.
    Üst gövdenizi sola (saat yönünün tersine) çevirin, ardından yere doğru uzanın.
    Üst gövdenizi sağa (saat yönünde) çevirin, ardından yere doğru uzanın.
    Kalçanızı hulahop çeviriyormuş gibi dairesel hareketlerle döndürün.
    Kayıtta süre kaldıysa bitene kadar bu adımları tekrarlayabilirsiniz.
onboarding-automatic_proportions-recording-processing = Sonuç işleniyor

# $time (Number) - Seconds left for the automatic calibration recording to finish (max 20)
onboarding-automatic_proportions-recording-timer =
    { $time ->
    [one] 1 saniye kaldı
    *[other] { $time } saniye kaldı
    }
onboarding-automatic_proportions-verify_results-title = Sonuçları doğrula
onboarding-automatic_proportions-verify_results-description = Aşağıdaki sonuçları kontrol edin, doğru görünüyorlar mı?
onboarding-automatic_proportions-verify_results-results = Kayıt sonuçları
onboarding-automatic_proportions-verify_results-processing = Sonuç işleniyor
onboarding-automatic_proportions-verify_results-redo = Kaydı tekrarla
onboarding-automatic_proportions-verify_results-confirm = Doğrular
onboarding-automatic_proportions-done-title = Vücut ölçüldü ve kaydedildi.
onboarding-automatic_proportions-done-description = Vücut oranları kalibrasyonunuz tamamlandı!
onboarding-automatic_proportions-error_modal-v2 = <b>Uyarı:</b> Oranlar tahmin edilirken bir hata oluştu!
    Bu büyük olasılıkla bir montaj kalibrasyonu sorunudur. Tekrar denemeden önce takibinizin düzgün çalıştığından emin olun.
    Yardım için lütfen <docs>belgelere göz atın</docs> veya <discord>Discord</discord> sunucumuza katılın ^_^
onboarding-automatic_proportions-error_modal-confirm = Anlaşıldı!
onboarding-automatic_proportions-smol_warning = Ayarlanan { $height } boy değeri, kabul edilen en düşük { $minHeight } boy değerinden küçük.
    <b>Lütfen ölçümleri yeniden yapın ve doğru olduklarından emin olun.</b>
onboarding-automatic_proportions-smol_warning-cancel = Geri dön

## User height calibration
onboarding-user_height-title = Boyunuz kaç?
onboarding-user_height-need_head_tracker = Kalibrasyonu gerçekleştirmek için konum takipli bir VR başlığı ve kontrolcüler gereklidir.
onboarding-user_height-calculate = Boyumu otomatik hesapla
onboarding-user_height-error_bounds = Girilen değer çok yüksek veya çok düşük
onboarding-user_height-error_format = Hatalı giriş biçimi
onboarding-user_height-next_step = Kaydet ve devam et
onboarding-user_height-manual-proportions = Elle Oranlar
onboarding-user_height-calibration-title = Kalibrasyon İlerlemesi
onboarding-user_height-calibration-RECORDING_FLOOR = Bir kontrolcüyü yarım saniye yerde tutun. Ayağa kalkmak için işareti bekleyin.
onboarding-user_height-calibration-WAITING_FOR_RISE = Yavaşça ayağa kalkın, sonra tam karşıya bakın.
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK = Tekrar ayağa kalkın ve ileri bakın
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-ok = Başınızın düz durduğundan emin olun
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-low = Zemine bakmayın
onboarding-user_height-calibration-WAITING_FOR_FW_LOOK-high = Çok yukarı bakmayın
onboarding-user_height-calibration-WAITING_FOR_CONTROLLER_PITCH = Kontrolcü yukarıyı gösteriyor. Yere yatay olarak koyun veya ucunu yere dayayın.
onboarding-user_height-calibration-RECORDING_HEIGHT = Dik durun ve bir saniye boyunca kıpırdamayın.
onboarding-user_height-calibration-DONE = Başarılı!
onboarding-user_height-calibration-ERROR_TIMEOUT = Ölçüm zaman aşımına uğradı. VR'daki zemin seviyesini ve başlığınızla kontrolcünüzün takibini kontrol edip tekrar deneyin.
onboarding-user_height-calibration-ERROR_TOO_HIGH = Algılanan kullanıcı boyu çok yüksek, tekrar deneyin.
onboarding-user_height-calibration-ERROR_TOO_SMALL = Algılanan kullanıcı boyu çok düşük. Kalibrasyonun sonunda dik durduğunuzdan ve ileri baktığınızdan emin olun.
onboarding-user_height-calibration-error = Kalibrasyon Başarısız
onboarding-user_height-manual-tip = Boyunuzu ayarlarken farklı pozlar deneyin ve iskeletin vücudunuzla nasıl eşleştiğine bakın.
onboarding-user_height-reset-warning = <b>Uyarı:</b> Bu işlem, oranlarınızı boyunuza göre yeniden ayarlayacaktır.
    Bunu yapmak istediğinizden emin misiniz?

## Home
home-settings = Ana Sayfa Ayarları
home-settings-close = Kapat
home-connection_group-wifi = Wi-Fi Takipçileri
home-connection_group-driver = VR Cihazları
home-connection_group-vmc = VMC Takipçileri
home-connection_group-vrc = VRChat OSC Takipçileri
home-new_trackers-count =
    { $count ->
    [one] { $count } yeni takipçi
    *[other] { $count } yeni takipçi
    }
home-new_trackers-pill = { $count } yeni
home-new_trackers-add = Ekle
home-new_trackers-add_all = Tümünü ekle
home-new_trackers-adding = Bağlanıyor…
home-new_trackers-ignore = { -app-name } yeniden başlatılana kadar yoksay
home-new_trackers-official_board = SlimeVR Takipçisi
home-no_trackers-title = Bağlı takipçi yok
home-no_trackers-description = Başlamak için bir takipçi bağlayın veya mevcut takipçilerinizi açın
home-no_trackers-connect = Takipçileri bağla
home-no_trackers-guide = Kurulum kılavuzunu görüntüle

# Accessible names and tooltips for the icon-only buttons in a connection group's toolbox
tracker-connection-metrics = Canlı telemetri
tracker-connection-dongle_settings = Alıcı ayarları
tracker-connection-collapse = Grubu daralt
tracker-connection-expand = Grubu genişlet

## Trackers Still On notification
trackers_still_on-modal-title = Takipçiler hâlâ açık
trackers_still_on-modal-description = Bir veya daha fazla takipçi hâlâ açık.
    Yine de { -app-name } uygulamasından çıkmak istiyor musunuz?
trackers_still_on-modal-confirm = { -app-name }'ı kapat
trackers_still_on-modal-cancel = Bekle...

## Firmware tool globals
firmware_tool-next_step = Sonraki Adım
firmware_tool-previous_step = Önceki Adım
firmware_tool-ok = İyi görünüyor
firmware_tool-retry = Tekrar dene
firmware_tool-select_all = Tüm takipçileri seç
firmware_tool-loading = Sunucuya bağlanılıyor...

## Firmware tool Steps
firmware_tool = DIY Donanım Yazılımı Aracı
firmware_tool-description = DIY takipçilerinizi yapılandırmanıza ve donanım yazılımını yazdırmanıza olanak tanır
firmware_tool-not_available = Tüh, donanım yazılımı aracı şu anda kullanılamıyor. Daha sonra tekrar deneyin!
firmware_tool-not_compatible = Donanım yazılımı aracı bu sunucu sürümüyle uyumlu değil. Lütfen sunucunuzu güncelleyin!
firmware_tool-select_source = Yazdırılacak donanım yazılımını seçin
firmware_tool-select_source-description = Kartınıza yazdırmak istediğiniz donanım yazılımını seçin
firmware_tool-select_source-error = Kaynaklar yüklenemedi
firmware_tool-select_source-board_type = Kart Türü
firmware_tool-select_source-firmware = Donanım Yazılımı Kaynağı
firmware_tool-select_source-version = Yazılım Sürümü
firmware_tool-select_source-official = SlimeVR
firmware_tool-select_source-dev = Geliştirme
firmware_tool-select_source-latest = En güncel
firmware_tool-select_source-prerelease = Ön sürüm
firmware_tool-select_source-not_selected = Kaynak seçilmedi
firmware_tool-select_source-no_boards = Bu kaynak için kullanılabilir kart yok
firmware_tool-select_source-no_versions = Bu kaynak için kullanılabilir sürüm yok
firmware_tool-board_defaults = Kartınızı yapılandırın
firmware_tool-board_defaults-description = Donanımınıza göre pinleri veya ayarları belirleyin
firmware_tool-board_defaults-add = Ekle

# Accessible name for the trash icon that removes a component
firmware_tool-board_defaults-remove = Kaldır
firmware_tool-board_defaults-reset = Varsayılana Sıfırla
firmware_tool-board_defaults-error-required = Zorunlu alan
firmware_tool-board_defaults-error-format = Geçersiz biçim
firmware_tool-board_defaults-error-format-number = Sayı değil
firmware_tool-flash_method_step = Yazdırma Yöntemi
firmware_tool-flash_method_step-description = Lütfen kullanmak istediğiniz yazdırma yöntemini seçin
firmware_tool-flash_method_step-ota-v2 =
    .label = Wi-Fi
    .description = Kablosuz (OTA) yöntemi kullanın. Takipçiniz donanım yazılımını güncellemek için Wi-Fi kullanacaktır. Yalnızca kurulumu yapılmış takipçilerde çalışır.
firmware_tool-flash_method_step-ota-info = Takipçiye yazılım yazdırmak ve her şeyin doğru çalıştığını doğrulamak için Wi-Fi bilgilerinizi kullanıyoruz.
    <b>Wi-Fi bilgilerinizi saklamıyoruz!</b>
firmware_tool-flash_method_step-serial-v2 =
    .label = USB
    .description = Takipçinizi güncellemek için bir USB kablosu kullanın.
firmware_tool-flashbtn_step = Boot düğmesine basın
firmware_tool-flashbtn_step-description = Sonraki adıma geçmeden önce yapmanız gereken birkaç şey var
firmware_tool-flashbtn_step-board_SLIMEVR = Takipçiyi kapatın, varsa kasasını çıkarın, USB kablosunu bilgisayarınıza bağlayın ve ardından SlimeVR kart revizyonunuz için uygun adımları izleyin:
firmware_tool-flashbtn_step-board_SLIMEVR-r11-v2 = Kartın üst yüzünde kenardan ikinci dikdörtgen FLASH pedini mikrodenetleyicinin metal kalkanına kısa devre yaparken takipçiyi açın. Takipçi LED'i kısa bir kez yanıp sönmelidir.
firmware_tool-flashbtn_step-board_SLIMEVR-r12-v2 = Kartın üst yüzündeki dairesel FLASH pedini mikrodenetleyicinin metal kalkanına kısa devre yaparken takipçiyi açın. Takipçi LED'i kısa bir kez yanıp sönmelidir.
firmware_tool-flashbtn_step-board_SLIMEVR-r14-v2 = Kartın üst yüzündeki FLASH düğmesine basılı tutarken takipçiyi açın. Takipçi LED'i kısa bir kez yanıp sönmelidir.
firmware_tool-flashbtn_step-board_OTHER = Bellenimi yazmadan önce büyük olasılıkla takipçiyi önyükleyici (bootloader) moduna almanız gerekecektir.
    Bu genellikle yazma işlemi başlamadan önce kart üzerindeki boot düğmesine basmak anlamına gelir.
    Yazma işlemi başlangıçta zaman aşımına uğrarsa, bu büyük olasılıkla takipçinin önyükleyici modunda olmadığı anlamına gelir.
    Önyükleyici moduna nasıl gireceğinizi öğrenmek için kartınızın bellenim yazma talimatlarına bakın.
firmware_tool-flash_method_ota-title = Wi-Fi üzerinden yazma
firmware_tool-flash_method_ota-devices = Algılanan OTA Cihazları:
firmware_tool-flash_method_ota-no_devices = OTA ile güncellenebilecek kart bulunamadı, doğru kart türünü seçtiğinizden emin olun
firmware_tool-flash_method_serial-title = USB üzerinden yazma
firmware_tool-flash_method_serial-wifi = Wi-Fi Kimlik Bilgileri:
firmware_tool-flash_method_serial-devices-label = Algılanan Seri Cihazlar:
firmware_tool-flash_method_serial-devices-placeholder = Bir seri cihaz seçin
firmware_tool-flash_method_serial-unknown_device = { $name } (tanınmayan)
firmware_tool-flash_method_serial-no_devices = Uyumlu seri cihaz algılanmadı, takipçinin takılı olduğundan emin olun
firmware_tool-build_step = Derleniyor
firmware_tool-build_step-description = Bellenim derleniyor, lütfen bekleyin
firmware_tool-flashing_step = Yazılıyor
firmware_tool-flashing_step-description = Takipçilerinize bellenim yazılıyor, lütfen ekrandaki talimatları izleyin
firmware_tool-flashing_step-warning-v2 = Söylenmedikçe yükleme işlemi sırasında takipçiyi çıkarmayın veya kapatmayın; bu, kartınızı kullanılamaz hale getirebilir
firmware_tool-flashing_step-flash_more = Daha fazla takipçiye yaz
firmware_tool-flashing_step-exit = Çıkış

## firmware tool build status
firmware_tool-build-QUEUED = Derleme için bekleniyor...
firmware_tool-build-CREATING_BUILD_FOLDER = Derleme klasörü oluşturuluyor
firmware_tool-build-DOWNLOADING_SOURCE = Kaynak kodu indiriliyor
firmware_tool-build-EXTRACTING_SOURCE = Kaynak kodu çıkarılıyor
firmware_tool-build-BUILDING = Bellenim derleniyor
firmware_tool-build-SAVING = Derleme kaydediliyor
firmware_tool-build-DONE = Derleme Tamamlandı
firmware_tool-build-ERROR = Bellenim derlenemedi

## Firmware update status
firmware_update-status-DOWNLOADING = Bellenim indiriliyor
firmware_update-status-NEED_MANUAL_REBOOT-v2 = Lütfen takipçinizi kapatıp tekrar açın
firmware_update-status-AUTHENTICATING = MCU ile kimlik doğrulanıyor
firmware_update-status-UPLOADING = Bellenim yükleniyor
firmware_update-status-SYNCING_WITH_MCU = MCU ile senkronize ediliyor
firmware_update-status-REBOOTING = Güncelleme uygulanıyor
firmware_update-status-PROVISIONING = Wi-Fi kimlik bilgileri ayarlanıyor
firmware_update-status-DONE = Güncelleme tamamlandı!
firmware_update-status-ERROR_DEVICE_NOT_FOUND = Cihaz bulunamadı
firmware_update-status-ERROR_TIMEOUT = Güncelleme işlemi zaman aşımına uğradı
firmware_update-status-ERROR_DOWNLOAD_FAILED = Bellenim indirilemedi
firmware_update-status-ERROR_AUTHENTICATION_FAILED = MCU ile kimlik doğrulaması yapılamadı
firmware_update-status-ERROR_UPLOAD_FAILED = Bellenim yüklenemedi
firmware_update-status-ERROR_PROVISIONING_FAILED = Wi-Fi kimlik bilgileri ayarlanamadı
firmware_update-status-ERROR_UNSUPPORTED_METHOD = Güncelleme yöntemi desteklenmiyor
firmware_update-status-ERROR_UNKNOWN = Bilinmeyen hata

## Dedicated Firmware Update Page
firmware_update-title = Bellenim güncellemesi
firmware_update-devices = Kullanılabilir Cihazlar
firmware_update-devices-description = Lütfen en son SlimeVR bellenim sürümüne güncellemek istediğiniz takipçileri seçin.
firmware_update-no_devices = Lütfen güncellemek istediğiniz takipçilerin AÇIK olduğundan ve Wi-Fi'a bağlı olduğundan emin olun!
firmware_update-changelog-title = { $version } sürümüne güncelleniyor
firmware_update-looking_for_devices = Güncellenecek cihazlar aranıyor...
firmware_update-retry = Yeniden dene
firmware_update-update = Seçili Takipçileri Güncelle
firmware_update-exit = Çıkış

## Tray Menu
tray_menu-show = Göster
tray_menu-hide = Gizle
tray_menu-quit = Çık

## First exit modal
tray_or_exit_modal-title = Kapatma düğmesi ne yapmalı?

# Multiline text
tray_or_exit_modal-description = Kapatma düğmesine tıklandığında sunucudan çıkılacağını mı yoksa sistem tepsisine küçültüleceğini mi seçin.

    Bunu daha sonra arayüz ayarlarından değiştirebilirsiniz!
tray_or_exit_modal-radio-exit = Kapatınca çık
tray_or_exit_modal-radio-tray = Sistem tepsisine küçült
tray_or_exit_modal-submit = Kaydet
tray_or_exit_modal-cancel = İptal

## Unknown device modal

# VRChat config warnings
vrc_config-page-title = VRChat yapılandırma uyarıları
vrc_config-page-desc = Bu sayfa VRChat ayarlarınızın durumunu ve hangi ayarların { -app-name } ile uyumsuz olduğunu gösterir. { -app-name } ile en iyi kullanıcı deneyimini elde etmek için burada görünen tüm uyarıları düzeltmeniz önemle tavsiye edilir.
vrc_config-page-help = Ayarları bulamıyor musunuz?
vrc_config-page-help-desc = Bu konudaki <a>belgelerimize göz atın!</a>
vrc_config-page-big_menu = Takip ve IK (Büyük Menü)
vrc_config-page-big_menu-desc = Büyük ayarlar menüsündeki IK ile ilgili ayarlar
vrc_config-page-wrist_menu = Takip ve IK (Bilek Menüsü)
vrc_config-page-wrist_menu-desc = Küçük ayarlar menüsündeki (bilek menüsü) IK ile ilgili ayarlar
vrc_config-on = Açık
vrc_config-off = Kapalı
vrc_config-setting_name = VRChat Ayar adı
vrc_config-recommended_value = Önerilen Değer
vrc_config-current_value = Mevcut Değer
vrc_config-mute = Uyarıyı Sessize Al
vrc_config-mute-btn = Sessize Al
vrc_config-unmute-btn = Sessizden Çıkar
vrc_config-legacy_mode = Eski IK Çözümlemesini Kullan
vrc_config-disable_shoulder_tracking = Omuz Takibini Devre Dışı Bırak
vrc_config-tracker_model = FBT Takipçi Modeli
vrc_config-avatar_measurement_type = Avatar Ölçümü
vrc_config-calibration_visuals = Kalibrasyon Görsellerini Göster
vrc_config-user_height = Kullanıcının Gerçek Boyu
vrc_config-spine_mode = FBT omurga modu
vrc_config-spine_mode-UNKNOWN = Bilinmeyen
vrc_config-spine_mode-LOCK_HIP = Kalçayı kilitle
vrc_config-spine_mode-LOCK_HEAD = Başı kilitle
vrc_config-spine_mode-LOCK_BOTH = İkisini de kilitle
vrc_config-tracker_model-UNKNOWN = Bilinmeyen
vrc_config-tracker_model-AXIS = Eksen
vrc_config-tracker_model-BOX = Kutu
vrc_config-tracker_model-SPHERE = Küre
vrc_config-tracker_model-SYSTEM = Sistem
vrc_config-avatar_measurement_type-UNKNOWN = Bilinmeyen
vrc_config-avatar_measurement_type-HEIGHT = Boy
vrc_config-avatar_measurement_type-ARM_SPAN = Kol Açıklığı

## Error collection consent modal
error_collection_modal-title = Hata verilerini toplayabilir miyiz?
error_collection_modal-subtitle = Hataları paylaşmak, sorunları daha hızlı bulmamıza ve düzeltmemize yardımcı olur.
error_collection_modal-change_later = Bu ayarı daha sonra ayarlar sayfasındaki Davranış bölümünden değiştirebilirsiniz.
error_collection_modal-confirm = Kabul ediyorum
error_collection_modal-cancel = İstemiyorum

## Crash screen
crash_screen-title = Bir şeyler ters gitti
crash_screen-description = Arayüz çöktü. Yeniden yüklemek genellikle sorunu çözer. Bu sorunu bildirirseniz aşağıdaki hata kimliğini ekleyin.
crash_screen-event_id = Hata kimliği: { $id }
crash_screen-copy = Hata kimliğini kopyala
crash_screen-reload = Yeniden yükle

## Tracking checklist section
tracking_checklist = Takip Kontrol Listesi
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED = Check your height and proportions
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-desc = Your height is estimated at 1.65 m. Enter your actual height to help keep your feet from floating or sliding.
tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open = Set height and proportions
tracking_checklist-GAME_OFFSETS_MISCONFIGURED = Game offsets aren’t taking effect
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc = Game offsets are on, but both game proportions and binding point offsets are off.
tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open = Check game offsets
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED = Recalibrate in your game
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc = Your tracker positions changed. Run full-body calibration again in VRChat or your SteamVR game.
tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss = Got it
tracking_checklist-settings = Takip Kontrol Listesi Ayarları
tracking_checklist-settings-close = Kapat

# Accessible name and tooltip for the icon-only button that collapses/expands the checklist panel
tracking_checklist-collapse = Kontrol listesini daralt
tracking_checklist-expand = Kontrol listesini genişlet
tracking_checklist-status-incomplete = Hazırlık tamamlanmadı
tracking_checklist-status-partial =
    { $count ->
    [one] 1 uyarınız var!
    *[other] { $count } uyarınız var!
    }
tracking_checklist-status-complete = { -app-name } kullanmaya hazırsınız!
tracking_checklist-MOUNTING_METHOD = Bir takma kalibrasyonu yöntemi seçin
tracking_checklist-MOUNTING_METHOD-desc = Takipçilerinizin vücudunuza takılma şekline göre nasıl kalibre edileceğini seçin.
tracking_checklist-MOUNTING_METHOD-settings_desc = Henüz bir takma kalibrasyonu yöntemi seçmediğinizde gösterilir.
tracking_checklist-MOUNTING_CALIBRATION = Takma kalibrasyonu yapın
tracking_checklist-MOUNTING_CALIBRATION-settings_desc = Takipçileriniz için takma kalibrasyonu gerektiğinde gösterilir.
tracking_checklist-FEET_MOUNTING_CALIBRATION = Ayak takma kalibrasyonu yapın
tracking_checklist-FEET_MOUNTING_CALIBRATION-settings_desc = Ayak takipçileriniz için takma kalibrasyonu gerektiğinde gösterilir.
tracking_checklist-FULL_RESET = Tam sıfırlama yapın
tracking_checklist-FULL_RESET-desc = Bazı takipçilerin sıfırlanması gerekiyor.
tracking_checklist-FULL_RESET-settings_desc = Bazı takipçileriniz için tam sıfırlama gerektiğinde gösterilir.
tracking_checklist-STEAMVR_DISCONNECTED = SteamVR'a bağlanın
tracking_checklist-STEAMVR_DISCONNECTED-desc = SteamVR çalışmıyor veya başlığınızı henüz SteamVR'a bağlamadınız.
tracking_checklist-STEAMVR_DISCONNECTED-settings_desc = SteamVR çalışmadığında veya SlimeVR sürücüsü yüklenmediğinde gösterilir.
tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc = Sürücü, önceki bir SteamVR çökmesi nedeniyle SteamVR tarafından engellendi.
tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc = Sürücü SteamVR ayarlarında devre dışı bırakılmış.
tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc = Sürücü yüklü değil.
tracking_checklist-STEAMVR_DISCONNECTED-open = SteamVR'ı Başlat
tracking_checklist-STEAMVR_DISCONNECTED-enable = Sürücüyü etkinleştir
tracking_checklist-STEAMVR_DISCONNECTED-restart_manually = Sürücü etkinleştirildi. SteamVR’ı elle başlatın. Zaten çalışıyorsa yeniden başlatın.
tracking_checklist-STEAMVR_HANDS_ENABLED = El takipçileri açıldı
tracking_checklist-STEAMVR_HANDS_ENABLED-desc = SteamVR sanal el takipçilerini etkinleştirdiniz. Bu durum SteamVR ve oyunlarda düğme girişlerinin çalışmamasına neden olur.
tracking_checklist-STEAMVR_HANDS_ENABLED-settings_desc = Elleriniz gerçek kontrolcülerinizin girişlerinin yerini alacak şekilde SteamVR/Monado'ya yönlendirildiğinde gösterilir.
tracking_checklist-STEAMVR_HANDS_ENABLED-go = Bunları devre dışı bırak
tracking_checklist-STEAMVR_OSC_TRACKERS = SteamVR ve OSC çıkışlarını kontrol edin
tracking_checklist-STEAMVR_OSC_TRACKERS-desc = SteamVR sürücüsü bağlı. Yalnızca SteamVR takipçilerini kullanıyorsanız takipçilerin VRChat'te iki kez görünmemesi için OSC takipçilerini kapatın.
tracking_checklist-STANDABLE_INSTALLED = Standable yüklü
tracking_checklist-STANDABLE_INSTALLED-desc = Standable, { -app-name } ile birlikte kullanıldığında sık sık takip sorunlarına yol açar. Sorun yaşamamak için Standable'ı Steam'den tamamen kaldırmanız gerekir.
    Standable'ı Steam'de kaldırmadan önce SteamVR'ı kapatmalısınız.
tracking_checklist-STANDABLE_INSTALLED-settings_desc = Standable yüklü olduğunda gösterilir; çünkü { -app-name } ile sık sık takip sorunlarına neden olur.
tracking_checklist-TRACKERS_REST_CALIBRATION = Takipçilerinizi kalibre edin
tracking_checklist-TRACKERS_REST_CALIBRATION-desc = Takipçi kalibrasyonu yapmadınız. Lütfen (sarıyla vurgulanan) takipçilerinizi birkaç saniye boyunca sabit bir yüzeyde hareketsiz bırakın.
tracking_checklist-TRACKERS_REST_CALIBRATION-settings_desc = Takipçilerinizin kalibrasyon için hâlâ sabit bir yüzeyde bekletilmesi gerektiğinde gösterilir.
tracking_checklist-TRACKER_ERROR = Hatalı Takipçiler
tracking_checklist-TRACKER_ERROR-desc = Bazı takipçilerinizde hata var. Lütfen sarıyla vurgulanan takipçileri yeniden başlatın.
tracking_checklist-TRACKER_ERROR-settings_desc = Bir takipçi hata bildirdiğinde ve yeniden başlatılması gerektiğinde gösterilir.
tracking_checklist-VRCHAT_SETTINGS = VRChat ayarlarını yapılandırın
tracking_checklist-VRCHAT_SETTINGS-desc = Yanlış yapılandırılmış VRChat ayarlarınız var! Bu durum takibinizi olumsuz etkileyebilir.
tracking_checklist-VRCHAT_SETTINGS-settings_desc = VRChat ayarlarınız takibinize zarar verebileceğinde gösterilir.
tracking_checklist-VRCHAT_SETTINGS-open = VRChat Uyarılarına Git
tracking_checklist-UNASSIGNED_HMD = VR başlığı Kafa olarak atanmamış
tracking_checklist-UNASSIGNED_HMD-desc = VR başlığı kafa takipçisi olarak atanmalıdır.
tracking_checklist-UNASSIGNED_HMD-settings_desc = VR başlığınız kafaya atanmadığında gösterilir.
tracking_checklist-NETWORK_PROFILE_PUBLIC = Ağ profilinizi değiştirin
tracking_checklist-NETWORK_PROFILE_PUBLIC-desc =
    { $count ->
    [one] Ağ profiliniz şu anda Ortak olarak ayarlı ({ $adapters }).
    { -app-name } uygulamasının düzgün çalışması için bu önerilmez.
    <PublicFixLink>Nasıl düzelteceğinizi buradan görün.</PublicFixLink>
    *[other] Bazı ağ bağdaştırıcılarınız Ortak olarak ayarlı:
    { $adapters }
    { -app-name } uygulamasının düzgün çalışması için bu önerilmez.
    <PublicFixLink>Nasıl düzelteceğinizi buradan görün.</PublicFixLink>
    }
tracking_checklist-NETWORK_PROFILE_PUBLIC-open = Denetim Masasını Aç
tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc = Bir ağ bağdaştırıcısı Ortak olarak ayarlandığında (takipçilerin bağlanmasını engelleyebilir) gösterilir.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED = Sürekli kalibrasyonu yapılandır
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-desc = 6 eksenli IMU yaw kaymasını azaltmak için sürekli kalibrasyonu etkinleştirin
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-settings_desc = Sürekli kalibrasyon etkinleştirilmediğinde gösterilir.
tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED-open = Sürekli kalibrasyon ayarlarını aç
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED = VRChat OSC takip verilerini etkinleştirin
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-desc = VRChat bağlı, ancak kafa ve el takip verilerinizi geri göndermiyor. VRChat ayarlarında OSC takip verileri anahtarını açın. <OscTrackingLink>Nasıl etkinleştirileceğini görün.</OscTrackingLink>
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-settings_desc = VRChat bağlı olduğunda ancak kafa ve el takip verilerinizi geri göndermediğinde gösterilir.
tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open = VRChat OSC Ayarlarına Git
tracking_checklist-ignore = Yoksay
preview-recenter_mocap = Mocap Modunu Yeniden Ortala
preview-disable_render = Görselleştirmeyi devre dışı bırak
preview-disabled_render = Görselleştirme devre dışı
preview-render_mode = Görselleştirme modunu değiştir
preview-reset_camera = Kamerayı sıfırla
preview-tracking = 3B takip önizlemesi
preview-camera_controls = Görünümü döndürmek için yön tuşlarını, kaydırmak için Shift ile yön tuşlarını kullanın. Artı ve eksi tuşlarıyla yakınlaştırıp uzaklaştırın. Kamerayı sıfırlamak için Home tuşuna basın.
toolbar-mounting_calibration = Takma Kalibrasyonu
toolbar-mounting_calibration-pick_method = Takma yöntemini seçin
toolbar-mounting_calibration-default = Vücut
toolbar-mounting_calibration-feet = Ayaklar
toolbar-mounting_calibration-toes = Ayak Parmakları
toolbar-mounting_calibration-fingers = Parmaklar
toolbar-drift_reset = Kayma Sıfırlama
toolbar-assigned_trackers =
    { $count ->
    [one] { $count } atanmış takipçi
    *[other] { $count } atanmış takipçi
    }
toolbar-unassigned_trackers =
    { $count ->
    [one] { $count } atanmamış takipçi
    *[other] { $count } atanmamış takipçi
    }

## Native app
titlebar-restore = Pencereyi geri yükle
navbar-checklist = Kontrol Listesi
navbar-more = Daha Fazla
navbar-vr_mode = VR modu
sidebar-skeleton = 3D iskelet
sidebar-skeleton-unavailable = İskelet önizlemesi kullanılamıyor
sidebar-resize = Sağ paneli yeniden boyutlandır
settings-sidebar-resize = Ayarlar menüsünü yeniden boyutlandır
proportions-preview-resize = 3D önizlemeyi yeniden boyutlandır
sidebar-hide = Sağ paneli gizle
sidebar-show = Sağ paneli göster
bvh-save_path = BVH dosya yolu
home-connection_group-hid = HID takipçileri
home-connection_group-dongle = Dongle #{ $id }
home-no_assigned_trackers-title = Atanmış takipçi yok
home-no_assigned_trackers-description = Bu listede görünmeleri için takipçilerinizi atayın.
tracker-table-column-signal = Gecikme / Sinyal Gücü
tracker-connection-rssi_series = { $tracker } · RSSI
tracker-connection-loss_series = { $tracker } · { tracker-infos-packet_loss }
tracker-connection-metrics_empty = Yakın zamanlı radyo telemetrisi yok
tracker-continuous_calibration-locked = Sürekli kalibrasyon kilitli
tracking_checklist-FIRMWARE_UPDATE = Takipçi donanım yazılımını güncelle

## Native settings
settings-section-select = Ayarlar bölümü
settings-host-feature_unavailable = { $feature } bu cihazda kullanılamıyor.
settings-host-service_unavailable = Bu cihaz bir ayar hizmeti sağlamıyor.
settings-profiles-active_badge = Etkin
settings-profiles-no_active = Etkin profil yok
settings-interface-behavior-start_on_boot = Oturum açtığımda başlat
settings-interface-behavior-performance = Performans
settings-interface-behavior-fast_mode = Hızlı mod
settings-interface-behavior-fast_mode-description = Canlı arayüzü daha sık yenileyin.
settings-home-trackers = Takipçileri göster
settings-home-trackers-assigned = Atanmış takipçiler
settings-home-trackers-all = Tüm takipçiler
settings-keybinds-delay_ms = Gecikme (milisaniye)
settings-keybinds-edit = Düzenle
settings-keybinds-empty = Kayıtlı kısayol eylemi yok.
settings-keybinds-record = Kısayol kaydet
settings-keybinds-unbound = Atanmamış
settings-tracking-filtering-description = Titremeyi azaltma ile takip gecikmesi arasında denge kurun.
settings-tracking-position_constraints = Konum ve kısıtlamalar
settings-trackers-calibration_group = Manyetometre ve kalibrasyon
settings-trackers-calibration_mode = Kalibrasyon modu
settings-trackers-drift_compensation = Kayma telafisi
settings-value-seconds = { $label } (saniye)
settings-resets-delays = Sıfırlama gecikmeleri
settings-resets-delays-description = Her sıfırlamadan önce pozisyon almak için tanınan süre.
settings-resets-tap = Dokunarak sıfırla
settings-resets-tap-description = Desteklenen takipçilerde sıfırlama hareketlerini etkinleştirin.
settings-routing-cell-fixed = Sabit
settings-routing-cell-na = Uygulanamaz
settings-routing-output-driver_short = Sürücü
settings-routing-output-vrc_short = VRC
settings-osc-vrchat-send_head = Kafayı gönder
settings-osc-vrchat-send_toes = Ayak parmaklarını gönder
settings-osc-vrchat-use_oscquery = OSCQuery ile keşfet
settings-osc-vmc-avatar-pick = Avatar seç (.vrm veya .glb)…
settings-osc-vmc-avatar-clear = Avatarı temizle
settings-osc-vmc-avatar-none = Yüklü VRM avatarı yok
vrc_config-badge-matches = Uyumlu
vrc_config-badge-muted = Yoksayıldı
vrc_config-badge-review = İncele
vrc_config-empty = Kontrol edilecek ayar yok.
settings-serial-auto = Otomatik
settings-serial-baud = { $baud } baud
settings-serial-connect_tracker = USB üzerinden bir takipçi bağlayın ve seri bağlantı noktasını seçin.
settings-serial-connection_failed = Seri bağlantı başarısız oldu
settings-serial-device_disconnected = Seçili takipçinin bağlantısı kesildi.
settings-serial-device_info = Cihaz bilgisi
settings-serial-factory_reset-confirm = { $tracker } fabrika ayarlarına sıfırlansın mı?
settings-serial-factory_reset-loss = Takipçinin Wi-Fi bilgileri ve kalibrasyonu silinecektir.
settings-serial-unavailable = Bu cihaz bir seri konsol sağlamıyor.
settings-serial-waiting_output = Seri çıktı bekleniyor.
settings-logs-level-all = Tüm seviyeler
settings-logs-level-trace = İzleme
settings-logs-matches_empty = Seçili seviyeyle eşleşen günlük kaydı yok.
settings-logs-unavailable = Bu cihazda günlük akışı kullanılamıyor.
settings-config-title = Yapılandırma
settings-config-description = Geçerli yapılandırmayı görüntüleyin veya dosyalarının bulunduğu klasörü açın.
settings-config-inspect = Ham JSON'ı görüntüle
settings-config-refresh = Ham JSON'ı yenile
settings-config-hide = JSON'ı gizle

## Desktop tray, close guard, and Wave 8 UI
tray-show = { -app-name } uygulamasını göster
tray-quit = { -app-name } uygulamasından çık
tray-tooltip = { -app-name } Sunucusu
exit_warning-title = Takipçiler hâlâ bağlı
exit_warning-description =
    { $count ->
    [one] Şu anda 1 takipçi bağlı. { -app-name } kapatılırsa takip durur.
    *[other] Şu anda { $count } takipçi bağlı. { -app-name } kapatılırsa takip durur.
    }
exit_warning-confirm = Yine de çık
exit_warning-minimize = Tepsiye küçült
exit_warning-cancel = İptal
exit_warning-disable = Takipçiler bağlıyken beni bir daha uyarma
settings-continuous_calibration-unavailable = Kullanılamıyor
settings-continuous_calibration-use_pose = Pozu kullan
settings-continuous_calibration-reset_pose = Pozu sıfırla
settings-continuous_calibration-hide_poses = Dinlenme pozu seçeneklerini gizle
settings-continuous_calibration-loading = Sürekli kalibrasyon ayarları yükleniyor…
settings-continuous_calibration-settings_unavailable = Sürekli kalibrasyon ayarları kullanılamıyor.
settings-continuous_calibration-save_error = Sürekli kalibrasyon ayarları kaydedilemedi.
settings-continuous_calibration-debug-report = Tanılama raporu
settings-continuous_calibration-debug-copied = Kopyalandı
settings-continuous_calibration-debug-copy_requested = Kopyalama istendi
settings-continuous_calibration-debug-copy_failed = Kopyalanamadı. Elle kopyalamak için raporu seçin.
settings-continuous_calibration-debug-no_corrections = Bildirilen takipçi düzeltmesi yok.
settings-continuous_calibration-recorder-get_into_position = Pozisyon alın
settings-continuous_calibration-recorder-cancelled = Poz kaydı iptal edildi.
settings-continuous_calibration-recorder-unavailable = Poz kaydı kullanılamıyor.
settings-continuous_calibration-recorder-already_running = Zaten bir poz kaydı devam ediyor.
settings-continuous_calibration-recorder-start_error = Poz kaydı başlatılamadı.
settings-continuous_calibration-recorder-cancel_error = Poz kaydı iptal edilemedi.
tracking_checklist-checking = Takip kurulumu kontrol ediliyor…
tracking_checklist-status-checking = Kontrol ediliyor
tracking_checklist-status-clear = İşlem gerekmiyor
tracking_checklist-status-required = Gerekli
tracking_checklist-status-blocked = Önceki bir adım tarafından engellendi
tracking_checklist-status-warning = Önerilen
tracking_checklist-muted_session = Bu oturum için yoksayıldı
tracking_checklist-muted_permanent = Kalıcı olarak yoksayıldı
tracking_checklist-mute_session = Bu oturum için yoksay
tracking_checklist-mute_permanent = Kalıcı olarak yoksay
tracking_checklist-muted_steps = Yoksayılan adımlar ({ $count })
tracking_checklist-muted_empty = Yoksayılan adım yok.
tracking_checklist-permanent_unavailable = Kalıcı yoksaymalar kullanılamıyor. Oturum yoksaymaları oturum sona erene kadar geçerlidir.
tracking_checklist-error-open_network = Ağ ayarları açılamadı.
tracking_checklist-error-run_action = Bu eylem çalıştırılamadı.
tracking_checklist-error-save_mute = Bu kontrol listesi yoksayma ayarı kaydedilemedi.
vr_mode-unavailable_count = Kullanılamayan: { $count }
vr_mode-status_summary = Takipçi durum özeti
onboarding-assign_trackers-update_error = Takipçi atamaları güncellenemedi.
onboarding-assign_trackers-stale = Takipçi veya etkin profil değişti. Takipçiyi yeniden seçin.
onboarding-assign_trackers-replace_title = { $part } için atanan takipçi değiştirilsin mi?
onboarding-assign_trackers-replace_desc = { $tracker } takipçisinin ataması kaldırılacaktır.
onboarding-assign_trackers-replace_confirm = Takipçiyi değiştir
onboarding-assign_trackers-changed = Atanan takipçi değişti. Vücut bölümünü yeniden seçin.
onboarding-assign_trackers-reset_desc = Atanmış tüm takipçilerin ataması kaldırılacaktır.
onboarding-save_error = Kurulum kaydedilemedi. Tekrar deneyin.
onboarding-confirm_error = Kurulum onayı açılamadı.
onboarding-wifi-unavailable = Bu oturumda USB üzerinden Wi-Fi yapılandırması kullanılamıyor.
onboarding-wifi-generic_error = Takipçi USB üzerinden yapılandırılamadı.
onboarding-wifi-password_min = En az 8 bayt girin veya açık bir ağ için parolayı boş bırakın.
calibration-unit-metric = Metrik (cm)
calibration-unit-imperial = Emperyal (ft, in)
calibration-height-measure_vr = VR içinde ölç
calibration-height-measured = Boy ölçüldü ve uygulandı.
calibration-height-no_progress = Boy kalibrasyonu istendi. Henüz canlı ilerleme bildirilmedi.
calibration-height-manual = Boyu elle gir
calibration-height-feet = Feet
calibration-height-inches = İnç
calibration-height-cm = Santimetre
calibration-height-apply = Boyu uygula
calibration-height-unavailable = Bu oturumda girilen boyu uygulama kullanılamıyor.
calibration-height-devices_required = VR'da boyunuzu ölçmek için bir VR başlığı ve konum takibini destekleyen en az bir kontrolcü bağlayın.
calibration-height-replace_title = Özel vücut oranları değiştirilsin mi?
calibration-height-replace_desc = Boya göre ölçeklendirme, özel kemik uzunluklarınızı boya dayalı oranlarla değiştirir.
calibration-height-replace_confirm = Oranları değiştir
calibration-height-apply_error = Boyunuz uygulanamadı.
calibration-height-start_error = Boy kalibrasyonu başlatılamadı.
calibration-height-cancel_error = Boy kalibrasyonu iptal edilemedi.
calibration-height-standing = Ayakta boy
calibration-height-eye = Ayakta göz hizası
calibration-height-estimated = Tahmini
calibration-height-manual_source = Elle girildi
calibration-height-measured_source = VR'da ölçüldü
calibration-height-unknown = Kaynak bilinmiyor
calibration-height-from_skeleton = İskeletten
calibration-height-tip = Değişiklikler otomatik olarak kaydedilir. Yeniden ölçeklendirene kadar kemik uzunlukları değişmez.
calibration-height-clear = Ayakta boy değerini temizle
calibration-height-save = Gösterilen değeri kaydet
calibration-height-scale_standing = Ayakta ölçülen boya göre ölçeklendir
calibration-height-scale_eye = Göz hizasına göre ölçeklendir
calibration-height-scale_warning = Kemik uzunlukları ayakta dururken boyunuza göre sıfırlanır. Ölçülen veya elle girilen göz hizası değerleri değişmez.
calibration-height-reset_title = Kemik uzunlukları sıfırlansın mı?
calibration-height-eye_saved = Göz hizası ölçüldü. Kemik uzunlukları değişmedi.
calibration-height-skeleton = İskelet boyu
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
calibration-height-adopt_skeleton_eye = İskelet göz yüksekliğini kullan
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
calibration-autobone-keep_skeleton = İskelet boyunu koru
calibration-autobone-keep_desc = Göz hizasını hareketlerinize göre tahmin etmek için bu seçeneği kapatın. Ayakta dururken boyunuz değişmez.
calibration-autobone-eye_updated = Uygula'ya bastığınızda tahmini göz hizası { $heightCm } cm olarak kaydedilecek.
calibration-autobone-eye_fallback = Göz hizasını tahmin etmek için yeterli hareket olmadığından önceki değer korundu.
calibration-proportions-grouped = Gruplanmış / oranlar
calibration-proportions-precise = Hassas uzunluklar
calibration-proportions-adjust_ratios = Oranları ayarla: { $group }
calibration-proportions-ratios_desc = Bir oranı değiştirmek, toplam uzunluğu değiştirmeden bu gruptaki diğer uzunlukları yeniden dağıtır.
calibration-proportions-reset_title = Vücut oranları sıfırlansın mı?
calibration-proportions-reset_desc = Özel kemik uzunluklarınız, ayarlanan boyunuz için varsayılan değerlerle değiştirilecektir.
calibration-proportions-reset_button = Varsayılanlara sıfırla…
calibration-proportions-import = JSON içe aktar…
calibration-proportions-export = JSON dışa aktar…
calibration-proportions-empty = Etkin profil için bildirilmiş vücut ölçüsü yok.
calibration-proportions-grouped_hint = Bir grubun toplam uzunluğunu veya alt parçalarının nasıl bölündüğünü ayarlayın.
calibration-proportions-precise_hint = Tek tek ölçüleri santimetre cinsinden girin.
calibration-proportions-editing_unavailable = Bu oturumda ölçü düzenleme kullanılamıyor.
calibration-proportions-save_error = Bu ölçü kaydedilemedi.
calibration-proportions-reset_error = Vücut oranları sıfırlanamadı.
calibration-proportions-import_error = body-proportions.json içe aktarılamadı.
calibration-proportions-export_error = body-proportions.json dışa aktarılamadı.
calibration-proportions-export_title = Vücut oranlarını dışa aktar
calibration-proportions-export_format = Dışa aktarma biçimi
calibration-proportions-export_format_current = Güncel iskelet
calibration-proportions-export_format_v21 = v21 (eski)
calibration-proportions-export_saved = { $path } konumuna kaydedildi.
calibration-proportions-import_applied = Vücut oranları uygulandı.
calibration-proportions-import_converted = Vücut oranları dönüştürüldü ve uygulandı. Eski baş, kontrolcü ve takipçi ofsetlerinin karşılığı yoktur; bunların yerine güncel iskelet geometrisi kullanılır.
calibration-proportions-export_v21_note = v21, bel bölümlerini ve ayak bileği yüksekliğini eski uzunluklarda birleştirir. Ayrı bel oranları ve ayak bileği dönme noktaları korunmaz.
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
calibration-autobone-unavailable_desc = 1. Aşama sunucu yeniden yazım uyumluluk katmanı AutoBone kullanılabilirliğini bildirebilir ancak AutoBone'u çalıştırmaz. Poz kaydı ve tam çok aşamalı optimizasyon 2. Aşama için planlanmıştır.
calibration-autobone-alternative = İskeleti boyunuzu kullanarak ölçeklendirin veya tek tek ölçüleri elle ayarlayın.
calibration-autobone-scaled = Ölçeklendirilmiş oranlar
calibration-autobone-readiness-title = Takipçi hazırlık durumu
calibration-autobone-intro = Dizler yanlış yöne bakıyorsa önce montajı kalibre edin. Yanlış boy ayarı tahminleri etkiler.
calibration-autobone-beta_badge = Beta
calibration-autobone-beta_notice = AutoBone is currently in beta and its estimates may not be accurate yet. Prefer Height & legs or Manual adjustments, and verify results with VR check.
calibration-autobone-readiness-ready = Gerekli tüm takipçiler veri aktarıyor ve kayda hazır.
calibration-autobone-readiness-not_ready = AutoBone için etkin bir VR başlığı veya kafa takipçisi (Sürücü / OSC), bir gövde takipçisi ve her iki üst ve alt bacak takipçisi gerekir. VMC iskeletleri hariç tutulur.
calibration-autobone-readiness-head_pos = Kafa konumu
calibration-autobone-readiness-head_rot = Kafa dönüşü
calibration-autobone-readiness-torso = Gövde takipçisi
calibration-autobone-readiness-legs = Üst ve alt bacaklar
calibration-autobone-readiness-paused = AutoBone'u başlatmadan önce takibi devam ettirin.
calibration-autobone-readiness-busy = Önce boy veya takma kalibrasyonunun bitmesini bekleyin.
calibration-autobone-preserve_height-label = Mevcut ayakta boyu koru
calibration-autobone-preserve_height-desc = Varsayılan olarak ayarlanan boyunuzu sabit tutar. Kaydedilen hareket boyu güçlü biçimde kısıtladığında AutoBone'un boyu da tahmin etmesine izin vermek için kapatın.
calibration-autobone-guide-title = Kayıt adımları (40 saniye)
calibration-autobone-guide-step_1 = 1. Dik durun ve 4 saniye boyunca tam karşıya bakın.
calibration-autobone-guide-step_2 = 2. Her iki ayağınızın tabanı da yerde kalsın. Hafifçe çömelin, sırayla iki dizinize doğru uzanın ve tekrar çömelin.
calibration-autobone-guide-step_3 = 3. İlk duruşunuza dönün ve süre dolana kadar kıpırdamayın.
calibration-autobone-start = Kaydı Başlat
calibration-autobone-recording-title = Hareket kaydediliyor
calibration-autobone-cue-timer = Kalan süre: { $seconds } sn
calibration-autobone-recording-knees = Kendinizi zorlamadan iki kez çömelin. Her seferinde tam doğrulun.
calibration-autobone-recording-left = Hafifçe sola dönüp sol dizinize doğru uzanın. Tekrar doğrulun.
calibration-autobone-recording-right = Hafifçe sağa dönüp sağ dizinize doğru uzanın. Tekrar doğrulun.
calibration-autobone-recording-lower = Rahatsanız kalçanızı biraz daha indirip doğrulun.
calibration-autobone-recording-repeat = İki kez daha hafifçe çömelin. Topuklarınızı yerden kaldırmayın.
calibration-autobone-recording-return = Şimdi ilk duruşunuza dönün. Erken bitirseniz bile hareketsiz kalın.
calibration-autobone-recording-phase-startNeutral = Dik durun ve tam karşıya bakın.
calibration-autobone-recording-phase-endNeutral = Nötr duruşa dönün ve sabit kalın…
calibration-autobone-recording-timer = { $elapsed } / { $total } sn
calibration-autobone-recording-frames = { $frames } eşzamanlı kare
calibration-autobone-recording-coverage = Kafa ΔY { $hmdCm } cm · Diz bükülmesi { $kneeDeg }°
calibration-autobone-recording-torso = Torso lean { $torsoDeg }°
calibration-autobone-recording-finish_early = Erken Bitir
calibration-autobone-processing-title = Vücut oranları optimize ediliyor
calibration-autobone-processing-step = Yineleme { $step } / { $total } · Ayak bileği RMS { $rmsCm } cm
calibration-autobone-review-title = AutoBone tahminlerini inceleyin
calibration-autobone-review-weak = Bazı uzunluklar tipik oranlara dayanıyor veya sınıra ulaştı. Yanlış görünüyorlarsa boyu ve montajı kontrol edip yeniden kaydedin.
calibration-autobone-review-subtitle = Ayakların daha az kayması bu kayda daha iyi uyum gösterir. Uygulamadan önce uzunlukları kontrol edin. Profiliniz henüz değişmedi.
calibration-autobone-review-contact = Ayak bileklerinizin tahmini konumları kayıt sırasında değişti. Ayaklarınız yerinde kaldıysa yeni uzunlukları kontrol edip uygulayın. Adım attıysanız yeniden kaydedin.
calibration-autobone-summary-hip = Hip height (legs)
calibration-autobone-summary-knee = Knee height (lower leg)
calibration-autobone-summary-reliable = Reliable
calibration-autobone-summary-recheck = Suggest re-measuring
calibration-autobone-review-details = Bone-by-bone details ({ $count })
calibration-autobone-metric-fk_slide-label = Saf FK ayak kayması (bu kayıt)
calibration-autobone-metric-fk_slide-value = { $beforeCm } cm → { $afterCm } cm
calibration-autobone-metric-ankle_shift-label = Tahmini ayak bileği kayması (sabit ayak bileği yüksekliği modeli)
calibration-autobone-metric-ankle_shift-value = { $beforeCm } cm → { $afterCm } cm (p90 { $p90Cm } cm)
calibration-autobone-metric-samples-label = Kayıt kapsamı
calibration-autobone-metric-samples-value = { $usable } / { $total } kare · { $bands } omurga bandı
calibration-autobone-height-updated = Tahmini ayakta boy: { $heightCm } cm (Uygula'ya basıldığında kaydedilir).
calibration-autobone-height-fallback = Bu kayıt göz yüksekliğini yeterince kısıtlamadığı için ayakta boy değiştirilmeden korundu.
calibration-autobone-support-dataDriven = Veri odaklı
calibration-autobone-support-bandCoupled = Bant bağlantılı
calibration-autobone-support-priorGuided = Önsel güdümlü
calibration-autobone-support-clamped = Sınırlandırılmış
calibration-autobone-estimate-delta = { $prevCm } cm → { $nextCm } cm ({ $deltaCm } cm)
calibration-autobone-apply = Oranları Uygula
calibration-autobone-redo = Yeniden Kaydet
calibration-autobone-discard = Vazgeç
calibration-autobone-applied = AutoBone oranları profilinize uygulandı.
calibration-autobone-retry = Tekrar Dene
calibration-autobone-dismiss = Kapat
calibration-autobone-action_error = Bu AutoBone işlemi tamamlanamadı.
calibration-autobone-failure-title = AutoBone tamamlanamadı
calibration-autobone-failure-WorkerUnavailable = AutoBone arka plan çalışanı kullanılamıyor.
calibration-autobone-failure-MissingTrackers = Kayıt sırasında gerekli kafa, gövde veya bacak takipçilerinin veri aktarımı durdu.
calibration-autobone-failure-InterruptedByReset = Kayıt, bir iskelet sıfırlaması nedeniyle kesildi.
calibration-autobone-failure-InterruptedByPause = Takip duraklatıldığı için kayıt kesildi.
calibration-autobone-failure-InterruptedByConfigChange = Profil ayarları veya takipçi atamaları değiştiği için AutoBone kesildi.
calibration-autobone-failure-SourceChanged = Kayıt sırasında bir veya daha fazla takipçi kaynağı değişti ya da yeniden bağlandı.
calibration-autobone-failure-HmdTrackingUnstable = VR başlığı takibi beklenmedik şekilde sıçradı; takip kararlılığını kontrol edip tekrar deneyin.
calibration-autobone-failure-InsufficientData = Yeterli sayıda eşzamanlı kare yakalanamadı.
calibration-autobone-failure-InsufficientMovement = Yeterli çömelme, diz bükülmesi veya gövde hareketi algılanamadı.
calibration-autobone-failure-HighResidual = Tahmini vücut oranlarının kaydedilen hareketlerle uyumu yeterince iyileşmedi. Girdiğiniz boyu ve kayışların nasıl takıldığını kontrol edin.
calibration-autobone-failure-FkRegression = Yeni uzunluklarla hesaplanan ayak kayması arttı. Girdiğiniz boyu ve kayışların nasıl takıldığını kontrol edin.
calibration-autobone-failure-InfeasibleBounds = Kaydedilen geometri fiziksel kemik sınırlarıyla çakıştı.
calibration-autobone-failure-NumericalFailure = Optimizasyon kararsız sayısal değerlerle karşılaştı.
calibration-autobone-failure-Cancelled = AutoBone kalibrasyonu iptal edildi.
calibration-autobone-failure-WorkerFailed = AutoBone arka plan çalışanı beklenmedik şekilde başarısız oldu.
calibration-mounting-blocker-full_reset = Takma kalibrasyonuna başlamadan önce dik durun, doğrudan karşıya bakın ve tam sıfırlama yapın.
calibration-mounting-blocker-no_trackers = Takma kalibrasyonu yapmadan önce en az bir etkin takipçi bağlayın ve atayın.
calibration-mounting-blocker-positional_head = Adımlı takma kalibrasyonu, konum takipli bir başlık veya kafa takipçisi gerektirir.
calibration-mounting-auto_hint = Geri sayımı başlatın ve bitene kadar pozu koruyun.
calibration-mounting-fingers = Bileklerinizi düz tutun ve parmaklarınızı ön kollarınızla aynı doğrultuda uzatın.
calibration-mounting-toes = Ayak parmaklarınızı kıvırmadan yere düz basın.
glove_calibration-title = Eldiven kalibrasyonu
glove_calibration-prepare = Önce tam sıfırlama yapın ve parmak takipçilerinin takma kalibrasyonunu tamamlayın. Aşağıdaki iki adımda da takip edilen tüm eller kullanılır.
glove_calibration-trackers = Aynı elde bir bilek takipçisi ve en az bir parmak takipçisi bağlayın. Her birinin hangi bölgeye atandığını ve takip durumunu kontrol edin.
glove_calibration-open-hint = Adım 1/2. Ellerinizi açın ve parmaklarınızı düz tutun. Geri sayım bitene kadar kıpırdamayın.
glove_calibration-open = Açık el pozunu kaydet
glove_calibration-fist-hint = Adım 2/2. Ellerinizi yumruk yapın ve geri sayım bitene kadar bu pozu koruyun. Bu adımda kalibrasyon kaydedilir.
glove_calibration-fist = Yumruk pozunu al ve kaydet
glove_calibration-clear-hint = Bu profilde her iki el için kayıtlı eldiven kalibrasyonu silinsin mi? Her iki pozu da yeniden kaydetmeniz gerekecek.
glove_calibration-clear = Kalibrasyonu sil
glove_calibration-cleared = Eldiven kalibrasyonu silindi.
glove_calibration-saved = Eldiven kalibrasyonu uygulandı. Geçici takipçiler kalibrasyonu yalnızca bu oturum boyunca korur.
glove_calibration-recapture = Açık el pozunu yeniden kaydedin. Her iki poz için de aynı takipçileri kullanın.
glove_calibration-bend = Parmaklarınız yeterince bükülmedi. Yumruklarınızı daha sıkı kapatıp tekrar deneyin.
calibration-mounting-front = Önden
calibration-mounting-side = Yandan
calibration-mounting-feet_detail = Ayaklar yakından
calibration-mounting-alignment = Tam karşıya bakın. Ayaklarınızı kalça genişliğinde açın. Dizlerinizi de aynı açıklıkta tutun ve ayak parmaklarınızla aynı yöne çevirin.
calibration-mounting-live = Pozunuz
calibration-mounting-step_hint = Başlamadan önce sabit durun ve karşıya bakın. Doğrudan ileri doğru bir adım atın, durun ve takipçi yönelimleriniz hesaplanırken hareketsiz kalın.
calibration-mounting-step_start = Adımlı takma kalibrasyonunu başlat
calibration-mounting-step_canceled = Adımlı takma kalibrasyonu iptal edildi.
calibration-mounting-step_no_progress = Adımlı takma kalibrasyonu istendi. Henüz canlı ilerleme bildirilmedi.
calibration-mounting-manual-no_orientation = Bildirilen yönelim yok
calibration-mounting-manual-hint = Bir yön odaklandığında ok tuşlarını kullanın veya özel bir açı girin.
calibration-mounting-manual-gamepad_hint = Bir yön seçmek için ok tuşlarını veya D-pad'i kullanın. Uygulamak için onaylayın.
calibration-mounting-manual-custom_yaw = Özel yaw (derece)
calibration-mounting-manual-apply = Yönelimi uygula
calibration-mounting-manual-keep = Poz ve adım kalibrasyonunda bu yönü koru
calibration-mounting-manual-fixed = Yön sabitlendi
calibration-mounting-manual-unfixed = Sabit değil
calibration-mounting-manual-fixed_hint = Poz ve adım kalibrasyonu bu izleyiciyi atlar.
calibration-mounting-manual-unfixed_hint = Poz veya adım kalibrasyonu bu yönü güncelleyebilir.
calibration-mounting-manual-assign_first = Takma yönünü düzenlemek için önce bu izleyiciyi bir vücut bölümüne atayın.
calibration-mounting-manual-lock_current = Mevcut yönü sabitle
calibration-mounting-manual-unlock = Sabitlemeyi kaldır
calibration-mounting-manual-unavailable = Bu oturumda takma yönü değişiklikleri kullanılamıyor.
calibration-mounting-manual-save_error = Takma yönü kaydedilemedi.
calibration-mounting-select_error = Takma yöntemi seçilemedi.
tracker-detail-unavailable = Takipçi artık kullanılamıyor
tracker-detail-hardware_radio = Donanım ve radyo
tracker-detail-voltage = Pil voltajı
tracker-detail-charging = Şarj oluyor
tracker-detail-rssi = RSSI
tracker-detail-mcu = MCU
tracker-detail-enable_mag_first = Önce Takipçi ayarlarından manyetometre kullanımını etkinleştirin.
tracker-detail-save_offset = Ofseti kaydet
tracker-detail-forget_unavailable = Wi-Fi cihazlarını unutma özelliği kullanılamıyor.
tracker-detail-extra_unavailable = Ek takipçi denetimleri kullanılamıyor.
tracker-detail-info_error = Takipçi bilgileri yüklenemedi.
tracker-detail-telemetry_error = Takipçi telemetrisi yüklenemedi.
dongle-detail-unavailable = Dongle artık kullanılamıyor
dongle-detail-save_name = Adı kaydet
dongle-detail-rename_unavailable = Bu dongle yeniden adlandırılamıyor.
dongle-detail-info_error = Dongle bilgileri yüklenemedi.
dongle-detail-paired_unavailable = Eşleştirilmiş takipçi ayrıntıları kullanılamıyor.
dongle-detail-telemetry_error = Alıcı telemetrisi yüklenemedi.
dongle-detail-tracker_details = Takipçi ayrıntıları
firmware-update-title = Donanım yazılımı güncellemesi
firmware-update-description = Uyumlu takipçileri Wi-Fi veya USB üzerinden güncelleyin. Güncelleme bitene kadar cihazları açık ve bağlı tutun.
firmware-update-unavailable = Bu ana makinede donanım yazılımı güncellemeleri kullanılamıyor.
firmware-update-available = Kullanılabilir güncellemeler
firmware-update-checking = Bağlı takipçiler için uyumlu sürümler denetleniyor…
firmware-update-none = Bağlı takipçiler için uyumlu bir güncelleme yok.
firmware-update-local_file = Yerel donanım yazılımı (.bin) seç…
firmware-update-local_selected = Seçilen imaj: { $name }
firmware-update-unknown_version = Bilinmeyen sürüm
firmware-update-version_change = { $current } → { $available }
firmware-update-queue_selected = Seçilen güncellemeleri sıraya ekle
firmware-update-queue_title = Güncelleme sırası
firmware-update-retry = Yeniden dene
firmware-transport-ota = ESP OTA (TCP bağlantı noktası { $port })
firmware-transport-serial = Seri ({ $port })
firmware-stage-queued = Sırada
firmware-stage-downloading = Donanım yazılımı indiriliyor
firmware-stage-connecting = Bağlanıyor
firmware-stage-authenticating = Kimlik doğrulanıyor
firmware-stage-waiting-for-bootloader = Önyükleyici bekleniyor
firmware-stage-uploading = Yükleniyor
firmware-stage-verifying = Donanım yazılımı doğrulanıyor
firmware-stage-rebooting = Takipçi yeniden başlatılıyor
firmware-stage-provisioning = Wi-Fi ayarlanıyor
firmware-stage-complete = Tamamlandı
firmware-stage-failed = Başarısız
firmware-tool-intro = Takipçinizin kartı ve IMU'su için donanım yazılımını derleyin veya seçin, ardından desteklenen bir bağlantı üzerinden yazdırın.
firmware-tool-unavailable = Bu ana makinede donanım yazılımı derleme ve yazdırma kullanılamıyor.
firmware-tool-step-configure = Yapılandır
firmware-tool-step-build = Derle
firmware-tool-step-target = Cihaz seç
firmware-tool-step-flash = Yazdır
firmware-tool-current = (mevcut)
firmware-tool-board_imu = Kart ve IMU
firmware-tool-loading_sources = Donanım yazılımı kaynakları yükleniyor…
firmware-tool-reload_sources = Donanım yazılımı kaynaklarını yeniden yükle
firmware-tool-no_sources = Kullanılabilir donanım yazılımı kaynağı yok.
firmware-tool-choose_source = Bir donanım yazılımı kaynağı seçin
firmware-tool-choose_board = Kartınızı seçin
firmware-tool-choose_imu = Bir IMU seçin
firmware-tool-build_button = Donanım yazılımını derle
firmware-tool-select_local_bin = Yerel .bin imajı seç…
firmware-tool-back_configure = Yapılandırmaya dön
firmware-tool-retry_build = Derlemeyi yeniden dene
firmware-tool-choose_device = Bir cihaz seçin
firmware-tool-built_image = Derlenen imaj: { $label }
firmware-tool-no_targets = Uyumlu hedef bulunamadı. Kartınızı USB ile bağlayın veya OTA destekli bir takipçiyi açın.
firmware-tool-boot_button_hint = Yazdırmadan önce kartın boot düğmesini kullanarak kartı önyükleyici moduna alın.
firmware-tool-unknown_board_hint = Bu bağlantı noktası üzerinden kart türü algılanamıyor. Bağlı kartın seçilen imajla eşleştiğini doğrulayın.
firmware-tool-wifi_after_flash = Yazdırdıktan sonra Wi-Fi'yi ayarla
firmware-tool-wifi_usb_hint = Wi-Fi kimlik bilgileri derleme hizmetine değil, USB üzerinden doğrudan takipçiye gönderilir.
firmware-tool-keep_powered = Yazdırma sırasında cihazın gücünü ve bağlantısını kesmeyin.
firmware-tool-change_config = Yapılandırmayı değiştir
firmware-tool-flash_wifi = Wi-Fi üzerinden yazdır
firmware-tool-flash_usb = USB üzerinden yazdır
firmware-tool-retry_flash = Yazdırmayı yeniden dene
firmware-tool-build_another = Başka bir imaj derle

# Diagnostic charts

charts-history_window = Geçmiş penceresi
charts-now = Şimdi
charts-no_samples = Bu pencerede örnek yok
charts-latest_samples = Son örnekler
charts-seconds_ago = { $seconds } sn önce
charts-telemetry_unavailable = Canlı telemetri kullanılamıyor
charts-telemetry_waiting = Takipçi telemetrisi bekleniyor
charts-receiver_unavailable = Alıcı telemetrisi kullanılamıyor
charts-receiver_waiting = Alıcı telemetrisi bekleniyor
charts-rotation_euler = { $label } (Euler)
charts-gyro_mag = Jiroskop / manyetometre
charts-radio_rssi_loss = Radyo RSSI / kayıp
charts-min_max = Min/Maks
charts-series_loss = Kayıp
charts-column_gap = Boşluk
charts-packet_gaps = Paket boşlukları ve kayıplar
charts-no_receiver_history = Alıcı geçmişi yok
charts-no_gaps = Bu pencerede gözlemlenen boşluk yok
charts-gaps_summary =
    { $count ->
    [one] Bu pencerede { $count } boşluk · Kısa çubuklar: geciken · Uzun çubuklar: düşen
    *[other] Bu pencerede { $count } boşluk · Kısa çubuklar: geciken · Uzun çubuklar: düşen
    }
charts-packets_dropped = { $count } paket düştü
charts-no_confirmed_loss = doğrulanmış paket kaybı yok
charts-gap_timeline_label = Paket boşluğu zaman çizelgesi. Olayları incelemek için ok tuşlarını kullanın.
charts-observed_outage = gözlemlenen kesinti
tracker-detail-assign_error = Takipçi ataması değiştirilemedi.
tracker-detail-mag_error = Manyetometre kullanımı değiştirilemedi.
tracker-detail-offset_error = Kemik ofseti kaydedilemedi.
tracker-detail-forget_error = Wi-Fi takipçisi unutulamadı.
tracker-detail-mag_unsupported = Bu takipçide manyetometre yok.
dongle-detail-rename_error = Dongle yeniden adlandırılamadı.
calibration-mounting-calibrate_error = Takma yönü kalibre edilemedi.
calibration-mounting-full_reset_error = Tam sıfırlama çalıştırılamadı.
calibration-mounting-countdown = Takma yönü geri sayımı
calibration-mounting-stand_upright_hint = Basmadan önce dik durun ve tam karşıya bakın.
calibration-proportions-autobone = AutoBone (Beta)
settings-reset_default = Varsayılana sıfırla
preview-enable_render = 3B görüntülemeyi etkinleştir
preview-hidden_click_to_enable = 3B önizlemeyi yeniden etkinleştirmek için tıklayın
tracker-rotation-raw = Ham dönüş
tracker-rotation-output = Çıkış dönüşü
tracker-settings-model_preview-hide = Gizle
tracker-settings-model_preview-show = 3B önizlemeyi göster
widget-skeleton_visualizer-pause = Duraklat
widget-skeleton_visualizer-resume = Devam et
onboarding-assign_trackers-undo = Geri al
onboarding-assign_trackers-reset_confirm_count = Atanan { $count } takipçinin tümünün ataması kaldırılacak. Bu işlemi hemen ardından geri alabilirsiniz.
onboarding-assign_trackers-reset_undone = Önceki atamalar geri yüklendi.

# SlimeVR Config Import & Serial Console Controls
official-import-title = SlimeVR'dan İçe Aktar
official-import-description = Vücut oranlarını, takipçi atamalarını, montaj yönlerini, sürekli kalibrasyon ayarını ve OSC/VMC çıkışlarını içe aktarın. SlimeVR v21 (bağımsız veya Steam) için vrconfig.yml dosyasını, bağımsız v22 için global.json içeren ayar klasörünü seçin.
official-import-rescan = Yeniden tara
official-import-choose_file = Dosya Seç…
official-import-file_too_large = Seçilen yapılandırma dosyası okunamayacak kadar büyük.…
official-import-mode-new_profile = Yeni bir profile içe aktar
official-import-mode-new_profile_desc = Etkin profilinizin üzerine yazmak yerine içe aktarılan ayrı bir profil oluşturun ve ona geçin.
official-import-profile_name = Yeni profil adı
official-import-profile_name_placeholder = içe aktarılan
official-import-detected_heading = Algılanan SlimeVR Kurulumları
official-import-detected_scanning = Standart SlimeVR yapılandırma klasörleri taranıyor…
official-import-detected_empty = Standart konumlarda SlimeVR yapılandırma klasörü algılanmadı. Bir vrconfig.yml veya v22 JSON dosyası seçin ya da aşağıya bir klasör yolu girin.
official-import-badge-classic = vrconfig.yml (biçim { $version })
official-import-badge-v22 = SlimeVR v22
official-import-action = İçe aktar
official-import-path_placeholder = vrconfig.yml dosyası veya SlimeVR v22 yapılandırma klasörü yolu…
official-import-import_path = İçe Aktarma Yolu
official-import-summary-height = Boy { $heightCm } cm ({ $bones } özel kemik)
official-import-summary-bones_only = { $bones } özel kemik
official-import-summary-trackers = { $assigned }/{ $total } takipçi atandı
official-import-result-title = "{ $settingsProfile }" ayarlarına ve "{ $userProfile }" kullanıcısına içe aktarıldı
official-import-serial-autoscroll = Otomatik kaydır
official-import-serial-copy = Kopyala
official-import-serial-copied = Kopyalandı
official-import-serial-set_wifi = Wi-Fi Ayarla…
official-import-serial-wifi_title = Takipçi Wi-Fi Yapılandırması
official-import-serial-wifi_desc = Bağlı ESP takipçisine USB seri bağlantısı üzerinden Wi-Fi ağ kimlik bilgilerini gönderin.
official-import-serial-wifi_ssid = Ağ Adı (SSID)
official-import-serial-wifi_password = Parola

# First-close tray choice & desktop preferences
tray_first_close-title = { -app-name } kapatılsın mı?
tray_first_close-description = { -app-name } penceresini kapattığınızda ne olacağını seçin. Bunu daha sonra Ayarlar → Davranış → Kapatma davranışı bölümünden değiştirebilirsiniz.
tray_first_close-minimize = Sistem tepsisine küçült
tray_first_close-quit = { -app-name } uygulamasından çık
tray_first_close-remember = Seçimimi hatırla
settings-interface-behavior-close_behavior = Kapatma davranışı
settings-interface-behavior-close_behavior-description = Ana pencere kapatma düğmesine tıkladığınızda ne olacağını seçin.
settings-interface-behavior-close_behavior-ask = Her seferinde sor
settings-interface-behavior-close_behavior-minimize = Sistem tepsisine küçült
settings-interface-behavior-close_behavior-quit = Doğrudan çık
settings-sidebar-about = Hakkında
settings-sidebar-about_updates = Hakkında ve Güncellemeler
settings-about-description = Proje ayrıntıları, uygulama güncellemeleri, derleme bilgileri, sorumluluk reddi ve lisanslar.
settings-about-project = Proje
settings-about-build_time = Derleme zamanı
settings-about-git_sha = Derleme commit'i (SHA)
settings-about-disclaimer-title = Sorumluluk reddi
settings-about-disclaimer-body = { -app-name }, SlimeVR Server'ın değişikliklerle yeniden yazılmış ve farklı bir adla yayımlanmış sürümüdür. Üçüncü taraflarca geliştirilmiş bir sürümdür; SlimeVR ile bağlantısı yoktur ve SlimeVR tarafından desteklenmez veya onaylanmaz. SlimeVR bu sürümdeki sorunlardan sorumlu değildir; sorunları bu projeye bildirin. İlgili tüm adlar ve ticari markalar kendi sahiplerine aittir.
settings-interface-behavior-gamepad_navigation = Oyun kumandası ile gezinme
settings-interface-behavior-gamepad_navigation-description = Bağlı oyun kumandalarının { -app-name } arayüzünde gezinmesine izin verin.
settings-sidebar-maintenance = Eklenti Bakımı
settings-maintenance-description = SteamVR sürücülerini, kontrolcü kısayollarını ve bakım araçlarını yönetin.
settings-maintenance-driver-title = SteamVR OpenVR Sürücüsü
settings-maintenance-driver-update_failed_title = SteamVR OpenVR sürücüsü kaydedilemedi
settings-maintenance-driver-update_running = Uygun { -app-name } sürücüsünü yüklemek için SteamVR’ı kapatın ve “{ firmware_tool-retry }” seçeneğini belirleyin.
settings-maintenance-driver-update_missing = SteamVR yapılandırması bulunamadı. SteamVR’ı bir kez başlatın, ardından kapatın ve { -app-name } uygulamasının sürücüyü kaydedebilmesi için “{ firmware_tool-retry }” seçeneğini belirleyin.
settings-maintenance-driver-update_failed = { -app-name }, SteamVR sürücüsünü güncelleyemedi.
settings-maintenance-driver-update_ignore = Yoksay
settings-maintenance-driver-update_ignore_hint = Şu anda SteamVR’a ihtiyacınız yoksa (örneğin bağımsız bir başlıkla OSC kullanıyorsanız) sürücü kaydını atlamak için “{ settings-maintenance-driver-update_ignore }” seçeneğini belirleyin. Daha sonra { navbar-settings } → { settings-sidebar-maintenance } → { settings-maintenance-driver-register } yolundan elle kaydedebilirsiniz.
settings-maintenance-driver-description = Birlikte gelen { -bundled-driver-name } sürücüsünü yönetin ve yönetici ayrıcalığı olmadan { -bundled-driver-name } ile SlimeVR sürücüsü arasında geçiş yapın.
settings-maintenance-steamvr-runtime = SteamVR çalışma zamanı
settings-maintenance-driver-rust = Dahili sürücü ({ -bundled-driver-name })
settings-maintenance-driver-official = SlimeVR sürücüsü
settings-maintenance-driver-conflict = Hem { -bundled-driver-name } hem de SlimeVR sürücüleri etkin. Yinelenen sanal takipçileri önlemek için birine geçin.
settings-maintenance-driver-actions = Sürücü işlemleri
settings-maintenance-driver-actions-description = SteamVR şu anda çalışıyorsa değişiklikler SteamVR yeniden başlatıldıktan sonra geçerli olur.
settings-maintenance-driver-register = Kaydet ve Etkinleştir
settings-maintenance-driver-unregister = Kaydı Kaldır
settings-maintenance-driver-registered = Kayıtlı
settings-maintenance-driver-version_bundled = Dahili v{ $version }
settings-maintenance-driver-version_mismatch = Kayıtlı v{ $registered } · Dahili v{ $bundled }
settings-maintenance-driver-register_only = Kaydet
settings-maintenance-driver-flatpak = Sürücü, başlangıçta hem yerel Steam hem de Flatpak üzerinden kurulan Steam için kaydedilir. Otomatik kaydı durdurmak için kaydı kaldırın. Yeniden etkinleştirmek için sürücüyü tekrar kaydedin.
settings-maintenance-driver-possible_conflict = Hem { -bundled-driver-name } hem de SlimeVR sürücüsü kayıtlı. Yinelenen takipçileri önlemek için SteamVR'da yalnızca birini etkinleştirin.
settings-maintenance-driver-switch_rust = { -bundled-driver-name } kullan
settings-maintenance-driver-switch_official = SlimeVR Sürücüsüne Geç
settings-maintenance-state-running = Çalışıyor
settings-maintenance-state-not_running = Çalışmıyor
settings-maintenance-state-enabled = Etkin
settings-maintenance-state-disabled = Devre dışı
settings-maintenance-state-blocked = Engellendi
settings-maintenance-state-not_installed = Yüklü değil
settings-maintenance-bindings-title = SteamVR kontrolcü kısayolları
settings-maintenance-bindings-status = Kısayol hizmeti
settings-maintenance-bindings-autostart = SteamVR ile otomatik olarak etkinleştir
settings-maintenance-bindings-autostart-description = Sıfırlama, yerleşim kalibrasyonu ve takibi duraklatma için tuş atamak üzere SteamVR kontrolcü tuş atamalarında { -app-name } uygulamasını seçin.
settings-maintenance-bindings-actions = Gelişmiş tanılama
settings-maintenance-bindings-start = Başlat
settings-maintenance-bindings-stop = Durdur
settings-maintenance-bindings-restart = Yeniden başlat
settings-maintenance-bindings-disable = Devre dışı bırak
settings-maintenance-bindings-state-running = Çalışıyor
settings-maintenance-bindings-state-waiting_for_steamvr = SteamVR bekleniyor
settings-maintenance-bindings-state-stopped = Durduruldu
settings-maintenance-bindings-state-disabled = Devre dışı
settings-maintenance-bindings-state-failed = Başarısız
settings-maintenance-bindings-retry-paused = Otomatik denemeler durduruldu. Tekrar denemek için kısayol hizmetini veya SteamVR’ı yeniden başlatın.
settings-maintenance-bindings-unresponsive = OpenVR yanıt vermiyor. Sorun devam ederse { -app-name } uygulamasını yeniden başlatın.
settings-maintenance-bindings-feedback-waiting_steamvr = SteamVR çalışmıyor. SteamVR başlatıldığında kısayollar otomatik olarak etkinleşecek.
settings-maintenance-bindings-feedback-steamvr_required = Kısayolları elle etkinleştirmek için önce SteamVR’ı başlatın.
settings-maintenance-tools-title = Sistem Bakım Araçları
settings-maintenance-tools-description = Windows Güvenlik Duvarı istisnaları ve ESP USB-Seri sürücüleri Yönetici izinleri gerektirir; sessiz yetki yükseltmeyi ve hatalı antivirüs uyarılarını önlemek için ayrı, görünür bir konsol penceresinde çalıştırılır.
settings-maintenance-tools-external = Harici araçlar
settings-maintenance-tools-external-description = Birlikte gelen etkileşimli araçlar konsolunu başlatın veya uygulama klasörünü açın.
settings-maintenance-tools-open_script = Araçlar Konsolunu Aç
settings-maintenance-tools-open_app_dir = Uygulama Klasörünü Aç
settings-maintenance-backup-title = Yedekleme ve Geri Yükleme
settings-maintenance-backup-mobile_title = Yapılandırma Yedeği
settings-maintenance-backup-description = Profillerinizi, takipçi atamalarınızı ve uygulama ayarlarınızı taşınabilir bir .zip arşivine aktarın veya önceki bir yedekten geri yükleyin.
settings-maintenance-backup-mobile_description = Profillerinizi, takipçi atamalarınızı ve uygulama ayarlarınızı masaüstünde oluşturulan taşınabilir bir .zip yedeğinden geri yükleyin.
settings-maintenance-backup-include_media = VRM modellerini ve özel sesleri dahil et
settings-maintenance-backup-include_media-description = Kayıtlı VRM avatarlarını ve özel geri bildirim ses dosyalarını yedek arşivine ekler (dosya boyutunu artırır).
settings-maintenance-backup-actions = Yapılandırma arşivi
settings-maintenance-backup-actions-description = Bir yedek geri yüklenmeden önce mevcut ayarlarınızın güvenlik kopyası otomatik olarak kaydedilir.
settings-maintenance-backup-export = Yedeği Dışa Aktar (.zip)
settings-maintenance-backup-import = Yedeği İçe Aktar (.zip)
settings-maintenance-backup-save_title = Yapılandırma Yedeğini Dışa Aktar
settings-maintenance-backup-open_title = Yapılandırma Yedeğini İçe Aktar
settings-maintenance-backup-filter = Yapılandırma yedeği (.zip)
settings-maintenance-backup-too_large = Seçilen yedek { $maxMb } MB sınırını aşıyor.
settings-maintenance-backup-exported = { $files } dosya { $path } konumuna aktarıldı.
settings-maintenance-backup-exported_count = Yapılandırma yedeği dışa aktarıldı ({ $files } dosya).
settings-maintenance-backup-import-confirm_title = Yapılandırma yedeği geri yüklensin mi?
settings-maintenance-backup-import-confirm_body = Bu yedek { $date } tarihinde ({ -app-name } { $version }) oluşturuldu ve { $files } dosya ({ $media } medya dosyası) içeriyor. Geri yüklemeden önce mevcut ayarlar otomatik olarak yedeklenecektir.
settings-maintenance-backup-import-confirm_action = Yedeği Geri Yükle
settings-maintenance-backup-import-cancel = İptal
settings-maintenance-backup-imported = Yedekten { $files } dosya geri yüklendi. Önceki ayarlarınızın güvenlik kopyası otomatik olarak kaydedildi.
settings-maintenance-backup-imported_partial = Yedekten { $files } dosya geri yüklendi ancak bazı yerel uygulama depolama kayıtları geri yüklenemedi: { $error }. Önceki ayarlarınızın güvenlik kopyası otomatik olarak kaydedildi.
settings-maintenance-unregister_all-title = Tüm Sistem Entegrasyonlarını Kaldır
settings-maintenance-unregister_all-description = SteamVR sürücüsünün kaydını kaldırarak, SteamVR ile otomatik başlatmayı ve oturum açılışında başlatmayı kapatarak ve güvenli olduğunda Flatpak ana köprü dosyalarını temizleyerek bu kurulumu kaldırmaya hazırlar. Kalibrasyonunuz, profilleriniz ve kullanıcı verileriniz asla silinmez.
settings-maintenance-unregister_all-description_login_only = Oturum açılışında başlatmayı kapatarak bu kurulumu kaldırmaya hazırlar. Kalibrasyonunuz, profilleriniz ve kullanıcı verileriniz asla silinmez.
settings-maintenance-unregister_all-field = Kaldırma öncesi temizlik
settings-maintenance-unregister_all-field-description = Tüm kişisel verileri ve profilleri korurken işletim sistemi ve SteamVR kayıtlarını kaldırır.
settings-maintenance-unregister_all-action = Tüm Entegrasyonları Kaldır
settings-maintenance-unregister_all-confirm_title = Tüm sistem entegrasyonları kaldırılsın mı?
settings-maintenance-unregister_all-confirm_body = Bu işlem SteamVR OpenVR sürücüsünün kaydını kaldırır, SteamVR ile başlatmayı ve oturum açılışında başlatmayı kapatır ve SteamVR kapalıyken Flatpak ana köprü dizinlerini siler. Kullanıcı profilleriniz, kalibrasyonunuz ve kişisel verileriniz dokunulmadan kalır.
settings-maintenance-unregister_all-confirm_body_login_only = Bu işlem oturum açılışında başlatmayı kapatır. Kullanıcı profilleriniz, kalibrasyonunuz ve kişisel verileriniz dokunulmadan kalır.
settings-maintenance-unregister_all-confirm_action = Tümünü Kaldır
settings-maintenance-unregister_all-success = Tüm sistem entegrasyonları kaldırıldı. Profilleriniz, kalibrasyonunuz ve kişisel verileriniz değiştirilmedi.
settings-maintenance-unregister_all-partial = Bazı sistem entegrasyonları kaldırılamadı: { $details }. Diğer adımlar tamamlandı ve kişisel verileriniz değiştirilmedi.
settings-maintenance-unregister_all-failed = Sistem entegrasyonları kaldırılamadı: { $details }. Profilleriniz, kalibrasyonunuz ve kişisel verileriniz değiştirilmedi.
settings-maintenance-unregister_all-step-driver = SteamVR sürücüsü
settings-maintenance-unregister_all-step-steamvr_autolaunch = SteamVR ile başlat
settings-maintenance-unregister_all-step-launch_at_login = Oturum açılışında başlat
settings-shortcuts-registration_failed = Bir veya daha fazla genel kısayol sistem tarafından kaydedilemedi.
settings-interface-behavior-start_with_steamvr = SteamVR ile başlat
settings-interface-behavior-start_with_steamvr-description = SteamVR başladığında otomatik olarak açılması için { -app-name } uygulamasını bir SteamVR başlangıç katmanı (overlay) uygulaması olarak kaydeder.
settings-interface-behavior-close_with_steamvr = SteamVR ile kapat
settings-interface-behavior-close_with_steamvr-description = Bir oturum sırasında SteamVR kapandıktan sonra { -app-name } uygulamasını otomatik olarak kapatır.
settings-interface-behavior-steamvr_overlay = SteamVR katman uygulaması
settings-interface-behavior-steamvr_overlay-description = SteamVR paneli, { -app-name } uygulamasının masaüstü penceresini gösterir.
settings-interface-behavior-steamvr_tracker_alerts = Takipçi bağlantısı kesildiğinde uyar
settings-interface-behavior-steamvr_tracker_alerts-description = Takipçinin bağlantısı kesildiğinde veya takipçi yeniden bağlandığında VR’da uyarı göster.
settings-interface-behavior-steamvr_hid_tracker_alerts = HID takipçilerini de dahil et
settings-interface-behavior-steamvr_low_battery_alerts = Takipçiler için düşük pil uyarıları
settings-interface-behavior-steamvr_calibration_guide = VR kalibrasyon kılavuzu
settings-interface-behavior-steamvr_calibration_guide-description = Kalibrasyon adımlarını VR gözlüğünde göster. Katman uygulaması kapalıyken bile kalibrasyonu masaüstünden başlatabilirsiniz.

## Windows installer
installer-group-steamvr = SteamVR Entegrasyonu:
installer-group-system = Sistem seçenekleri (güvenlik duvarı ve ESP için yönetici izni gerekir):
installer-task-steamvr_keep = Mevcut SteamVR sürücüsünü değiştirme (VR çalışırken güvenli)
installer-task-steamvr_install = { -bundled-driver-name } sürücüsünü kur / güncelle ve etkinleştir (varsa SlimeVR sürücüsünü devre dışı bırakır)
installer-task-firewall = Windows Güvenlik Duvarı istisnalarını ekle / güncelle
installer-task-esp = ESP USB sürücülerini kur (yalnızca Wi-Fi takipçileri için, alıcı kullanıyorsanız gerekmez)
installer-uninstall-title = { -app-name } Uygulamasını Kaldır
installer-uninstall-desc = { -app-name } kaldırılırken silinecek ek öğeleri seçin. Ayarlarınız ve kalibrasyon verileriniz varsayılan olarak korunur.
installer-uninstall-purge-label = Tüm kişisel ayarları ve uygulama verilerini sil
installer-uninstall-purge-hint = Kalibrasyon profillerini, vücut oranlarını, VRM modellerini, yüklü eklentileri ve şu klasörlerdeki yerel verileri siler:
installer-uninstall-firewall-label = { -app-name } Windows Güvenlik Duvarı kurallarını kaldır
installer-uninstall-firewall-hint = Yönetici onayı gerektirir. İstemi reddetmek kaldırma işlemini iptal etmez.
installer-uninstall-continue = Kaldır
installer-uninstall-purge-confirm = Tüm { -app-name } ayarlarını, kalibrasyon profillerini, vücut oranlarını, VRM modellerini ve eklentileri kalıcı olarak silmek istediğinizden emin misiniz? Bu işlem geri alınamaz.

## Upstream parity & quality additions
settings-serial-clear_pairing = Eşleştirmeyi temizle
settings-serial-clear_pairing-confirm = { $tracker } üzerindeki eşleştirme temizlensin mi?
settings-serial-clear_pairing-loss = Bu cihazda depolanan eşleştirilmiş takipçi bağları silinecektir.
home-sort-label = Takipçileri sırala
home-sort-default = Varsayılan (cihaza göre)
home-sort-body_part = Vücut bölümü
home-sort-asc = Artan
home-sort-desc = Azalan
tracker-warmup-label = Termal kararlılık
tracker-warmup-startup_hold-short = Sabit tutun ({ $secs }s)
tracker-warmup-startup_hold-detail = Başlatma sonrası jiroskop sapmasının oturması için takipçiyi { $secs } saniye daha sabit tutun.
tracker-warmup-cold_start-short = Soğuk başlatma
tracker-warmup-cold_start-detail = Soğuk başlatma algılandı. Takipçiyi kapatın, oda sıcaklığına ısınmasını bekleyin ve tekrar açın.
tracker-warmup-warming_up-short = Isınıyor ({ $mins }d)
tracker-warmup-warming_up-detail = Sıcaklık kararlılığı henüz doğrulanmadı ({ $mins } dakikadır çalışıyor). Yalnızca bilgilendirme amaçlıdır; kalibrasyon bunu beklemez.
tracker-warmup-stable-short = Sıcaklık kararlı
tracker-warmup-stable-detail = IMU sıcaklığı kararlı hale geldi (< 0,5 °C değişim). Yalnızca bilgilendirme amaçlıdır.
settings-osc-vmc-avatar-add = VRM ekle
settings-osc-vmc-avatar-remove = { $name } kaldır
settings-interface-appearance-date_format = Tarih biçimi
settings-interface-appearance-date_format-description = Günlüklerde, Hakkında bilgisinde ve aygıt yazılımı derleme tarihlerinde tarihlerin nasıl görüntüleneceğini kontrol eder.
settings-interface-appearance-date_format-auto = Otomatik ({ $sample })
settings-interface-sounds-custom_title = Özel geri bildirim sesleri
settings-interface-sounds-custom_description = Tekil geri bildirim uyarıları için özel ses dosyaları (WAV, OGG, FLAC veya MP3) seçin.
settings-interface-sounds-default = Yerleşik varsayılan
settings-interface-sounds-choose = Seç
settings-interface-sounds-preview = Sesi önizle
settings-interface-sounds-reset = Sıfırla
settings-interface-sounds-slot-full_reset = Tam sıfırlama
settings-interface-sounds-slot-yaw_reset = Yaw sıfırlama
settings-interface-sounds-slot-mounting_reset = Takma kalibrasyonu
settings-interface-sounds-slot-countdown = Geri sayım sesi
settings-interface-sounds-slot-tracking_pause = Takibi duraklat
settings-interface-sounds-slot-tracking_play = Takibi sürdür
settings-interface-sounds-slot-mew = Sıfırlama sesi
tracker-status-fallback = Yedek
tracker-detail-drift_rate = Yaw kayma hızı
tracker-detail-mounting_axis_offset = Montaj ekseni sapması
tracker-detail-accel_calibration_anomaly = IMU calibration anomaly
tracker-detail-accel_calibration_anomaly_hint = High linear acceleration while stationary (accelerometer/gyroscope mismatch). Redo IMU calibration on this tracker or swap with another tracker to verify.
settings-routing-fallback-label = Bağlantı kesildiğinde gövde ve bacak yollarını koru
settings-routing-fallback-description = Zincirde çevrimiçi kardeş takipçiler kaldığı sürece gövde ve bacak zincirleri için SteamVR ve VRChat OSC çıkışlarını etkin tutar; oyun IK'sının devralması için kollarda/dirseklerde otomatik kapanır.
settings-general-tracker_mechanics-filtering-adaptive_smoothing = Hıza duyarlı yumuşatma
settings-general-tracker_mechanics-filtering-adaptive_smoothing-description = Hızlı hareketlerde yumuşatma gecikmesini azaltırken yavaş hareket veya hareketsizlikte akıcı filtrelemeyi korur.
settings-continuous_calibration-pause_not_upright-label = Ayakta/oturur dışındayken merkezlemeyi duraklat
settings-continuous_calibration-pause_not_upright-description = Durağan yaw kilidini etkin tutar ancak diz çökerken veya uzanırken hareketli yaw merkezlemesini duraklatır.
settings-sidebar-diagnostics = Bağlantı Tanılama
settings-diagnostics-description = Mevcut oturum için canlı bağlantı sağlığı, telemetri hızları, paket kaybı, yaw kayması ve kopma veya donma olayları.
settings-diagnostics-summary-title = Oturum özeti
settings-diagnostics-uptime = Oturum çalışma süresi
settings-diagnostics-active = Etkin takipçiler
settings-diagnostics-fallback = Yedekleme etkin
settings-diagnostics-drops = Kopmalar ve sorunlar
settings-diagnostics-trackers-title = Takipçi bağlantı sağlığı
settings-diagnostics-trackers-empty = Bu oturumda henüz takipçi algılanmadı.
settings-diagnostics-unavailable = Bağlantı tanılama mevcut ana bilgisayardan kullanılamıyor.
settings-diagnostics-frozen = Donmuş
settings-diagnostics-metric-rssi = RSSI { $value }
settings-diagnostics-metric-ping = Ping { $value }
settings-diagnostics-metric-tps = { $value } TPS
settings-diagnostics-metric-loss = Kayıp { $value }
settings-diagnostics-tracker-drops = { $count } kopma
settings-diagnostics-events-title = Oturum bağlantı olayları
settings-diagnostics-events-count = Son { $count } olay gösteriliyor
settings-diagnostics-events-empty = Bu oturumda bağlantı kopması, zaman aşımı veya donma olayı kaydedilmedi.
settings-diagnostics-clear_events = Olayları temizle
settings-diagnostics-reason-disconnected = Bağlantı kesildi
settings-diagnostics-reason-timed_out = Zaman aşımı
settings-diagnostics-reason-error = Hata
settings-diagnostics-reason-occluded = Engellendi
settings-diagnostics-reason-frozen = Dönüş dondu
settings-diagnostics-reason-reconnected = Yeniden bağlandı
settings-about-licenses-title = Açık Kaynak Lisansları
settings-about-licenses-description = Bu projenin lisans koşullarını, üst akış SlimeVR-Server bildirimlerini, yerleşik yazı tiplerini ve OpenVR SDK lisanslarını görüntüleyin.
settings-about-licenses-show = Lisansları görüntüle
settings-about-licenses-group-project = Bu Proje
settings-about-licenses-group-upstream = Üst Akış ve Üçüncü Taraf
settings-about-licenses-copy = Kopyala
settings-about-licenses-copied = Kopyalandı
settings-about-licenses-close = Kapat
settings-interface-appearance-fallback_font = Özel yedek yazı tipleri
settings-interface-appearance-fallback_font-description = Eksik karakterler için ana arayüz yazı tipinden sonra eklenecek virgülle ayrılmış yazı tipi adları. Varsayılan için boş bırakın.
settings-interface-appearance-fallback_font-placeholder = örn. Noto Sans, Segoe UI Emoji
linux_udev-banner-title = Linux USB / HID udev kuralları algılanmadı
linux_udev-banner-description = /etc/udev/rules.d içinde udev izinleri olmadan SlimeNRF alıcıları ve USB takipçiler açılamayabilir.
linux_udev-banner-show_steps = Kurulum komutu
linux_udev-banner-hide_steps = Komutu gizle
linux_udev-banner-dismiss = Kapat
settings-section-prev = Önceki ayar bölümü
settings-section-next = Sonraki ayar bölümü
settings-pull_next-hint = { $section } bölümüne geçmek için yukarı çekin
settings-pull_next-release = { $section } bölümüne geçmek için bırakın
settings-pull_prev-hint = { $section } bölümüne geçmek için aşağı çekin
settings-scroll_prev-hint = { $section } bölümüne geçmek için yukarı kaydırmaya devam edin
settings-scroll_next-hint = { $section } bölümüne geçmek için aşağı kaydırmaya devam edin
android-notification-connected = { $count } izleyici bağlı
android-notification-idle = Bağlı izleyici yok · arka planda çalışıyor
android-notification-exit = Çıkış
android-notification-permission-title = Arka plan bildirim izni
android-notification-permission-desc = { -app-name } arka planda çalışırken Android'in bağlı izleyici sayısını ve Çıkış düğmesini gösterebilmesi için bildirimlere izin verin.
android-notification-permission-status-granted = İzin verildi
android-notification-permission-status-default = İzin verilmedi
android-notification-permission-status-denied = Engellendi
android-notification-permission-request = Bildirimlere izin ver
android-notification-permission-open_settings = Uygulama ayarlarını aç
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
settings-continuous_calibration-bypass-label = Düzeltmeyi geçici olarak atla
settings-continuous_calibration-bypass-description = Düzeltilmemiş pozla karşılaştırmak için kayıtlı kalibrasyon değerlerini silmeden veya değiştirmeden öğrenilen düzeltmelerin uygulanmasını geçici olarak duraklatır.
settings-continuous_calibration-status-badge-bypassed = Atlanıyor
settings-continuous_calibration-status-text-bypassed = Düzeltmeler geçici olarak atlanıyor; kayıtlı kalibrasyon değerleri değiştirilmeden korunuyor.
settings-continuous_calibration-tracker-bypassed = Atlanıyor
tracker-continuous_calibration-bypassed = Sürekli kalibrasyon atlanıyor
home-continuous_calibration_bypassed_banner = Sürekli kalibrasyon atlanıyor. Yönetmek için tıklayın
tracker-firmware-fusion_backend-unknown = Fusion
game-offsets-title = Oyun ofsetleri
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
game-offsets-description = Açıkken değişiklikler hemen oyuna yansır. Kayıtlı değerlere dönmek için iptal edin veya bu sayfadan çıkın.
game-offsets-enabled = Oyunda ofsetleri kullan
game-offsets-foot-anchor = Foot output position
game-offsets-foot-anchor-desc = Where SteamVR and VRChat place each foot tracker along the foot. Applies even when game offsets are off; recalibrate in game after changing.
game-offsets-foot-anchor-instep = Instep near ankle
game-offsets-foot-anchor-ankle = Ankle center (Recommended)
game-offsets-foot-anchor-classic = Classic forefoot (SlimeVR)
game-offsets-edit = Oyun ofsetlerini düzenle
game-offsets-hip = Kalça
game-offsets-chest = Göğüs
game-offsets-knee = Dizler
game-offsets-elbow = Dirsekler
game-offsets-foot = Ayaklar
game-offsets-link = İki tarafı bağla
game-offsets-up = Yukarı / aşağı
game-offsets-forward = İleri / geri
game-offsets-knee-hint = Yukarı yönündeki pozitif değerler noktayı kalçaya yaklaştırır. İki eksen de uylukla birlikte döner.
game-offsets-elbow-hint = Yukarı yönündeki pozitif değerler noktayı omuza yaklaştırır. İki eksen de üst kolla birlikte döner.
game-offsets-foot-hint = Başlangıç noktası ayak bölümünün ucudur. Pozitif değerler noktayı yukarı veya ayak parmaklarına doğru kaydırır.
game-offsets-torso-hint = Pozitif değerler noktayı gövdeye göre yukarı veya ileri kaydırır.
game-offsets-reset = Bu noktayı sıfırla
game-offsets-reset-pair = İki tarafı da sıfırla
game-offsets-apply = Ofsetleri kaydet
game-offsets-original = İlk konum
game-offsets-draft = Önizleme
game-offsets-live = Canlı
game-offsets-front = Önden
game-offsets-side = Yandan
game-offsets-lift = Diz yukarıda
game-offsets-example = Örnek duruş
game-offsets-detail = Yakın plan
game-offsets-unrouted = Bu noktaya oyun çıkışı atanmamış
game-offsets-invalid = −{ $cm } ile +{ $cm } cm arasında bir değer girin.
game-offsets-failed = Ofsetler uygulanamadı. Tekrar deneyin.
game-offsets-unavailable = Ofsetleri düzenlemek için takip sunucusuna bağlanın.
game-offsets-saved = Ofsetler kaydedildi. Oyunda kullanmak için etkinleştirin.
game-offsets-recalibrate = Konum değişti. Oyunda tam vücut takibini yeniden kalibre edin.
game-offsets-dirty = Kaydedilmemiş değişiklikler
game-offsets-pick = İskelet üzerinde bir nokta seçin veya yukarıdaki düğmeleri kullanın.
game-offsets-proportions-enabled = Oyun içi oranlar
game-offsets-points-enabled = Bağlantı noktası ofsetleri
game-offsets-chain = Oyun içi iskelet
game-offsets-arm = Kol oranları
game-offsets-arm-length = Toplam kol uzunluğu
game-offsets-elbow-shift = Dirsek konumu
game-offsets-arm-hint = VRChat'teki Height modu içindir. Pozitif değerler üst kolu kısaltır ve ön kolu aynı miktarda uzatır. El bileği yerinde kalır.
game-offsets-arm-saved = Kayıtlı değer: %{ $percent }
game-offsets-arm-reset = Kol oranlarını sıfırla
game-offsets-leg = Bacak oranları
game-offsets-knee-shift = Diz yüksekliği
game-offsets-hip-anchor = Kalça referans noktası
game-offsets-hip-anchor-desc = %0 Kalça eklemlerinin ortası, %50 Leğen kemiği, %100 Bel. %50’nin üzerinde takipçi belin dönüşünü kısmen izler.
game-offsets-hip-anchor-legs = Kalça eklemlerinin ortası
game-offsets-hip-anchor-pelvis = Leğen kemiği
game-offsets-hip-anchor-waist = Bel
game-offsets-hip-anchor-custom = Özel
game-offsets-hip-position = Kalça referans konumu
game-offsets-chest-anchor = Göğüs referans noktası
game-offsets-chest-anchor-desc = Göğüs takipçisinin konumunu seçin. Ardından dönüşü ayrı olarak ayarlayabilirsiniz.
game-offsets-chest-anchor-upper = Üst göğüs
game-offsets-chest-anchor-center = Göğüs merkezi
game-offsets-chest-anchor-lower = Alt göğüs
game-offsets-chest-rotation = Alt göğüs dönüş ağırlığı
game-offsets-chest-rotation-desc = Takipçi %0’da üst göğsün, %100’de alt göğsün dönüşünü izler.
game-offsets-ankle-mode = Ayak bileği kaydırma modu
game-offsets-ankle-mode-desc = Kaydırma yönünü varsayılan olarak alt bacak belirler. Yalnızca takipçi kaydırıldığında yönü ayak belirler. Diz konumu ve bacak uzunluğu değişmez.
game-offsets-ankle-mode-skeleton = Oyun içi iskeleti ayarla
game-offsets-ankle-mode-tracker = Yalnızca ayak takipçisini kaydır
game-offsets-ankle-height = Ayak bileği yüksekliği
game-offsets-ankle-shift = Ayak bileği ileri / geri
game-offsets-leg-length = Toplam bacak uzunluğu
game-offsets-leg-hint = Gövde, ayakta dururken göz hizasını sabit tutmak için bacak uzunluğunu dengeler. Diz yüksekliğini düşürmek (−) uyluğu daha uzun ve alt bacağı daha kısa avatarlarla eşleşir (artırmak + tersini yapar): ayak yerdeyken dizi, bacak büküldüğünde veya kaldırıldığında ise hem dizi hem de serbest ayağı kaydırır. Pozitif değerler ayak bileğini yukarı veya ileri kaydırır.
game-offsets-torso = Gövde oranları
game-offsets-torso-length = Gövde uzunluğu
game-offsets-chest-shift = Göğüs uzunluğu
game-offsets-shoulder-width = Omuz genişliği
game-offsets-hip-width = Kalça genişliği
game-offsets-chest-shift-hint = Gövde uzunluğu üst gövdeyi bacak uzunluğundan bağımsız olarak ölçekler; dizleri bükmeye zorlamadan kalça, diz ve ayak bileklerini birlikte kaydırır. Pozitif göğüs uzunluğu değerleri göğsü uzatır ve beli aynı miktarda kısaltır.
game-offsets-torso-reset = Gövde oranlarını sıfırla
game-offsets-general = Genel oranlar
game-offsets-avatar = Bu avatarın oranları
game-offsets-avatar-save = Bu avatar için kaydet
game-offsets-avatar-reveal-id = Show full avatar ID
game-offsets-avatar-mask-id = Mask avatar ID
game-offsets-avatar-remark = Edit avatar remark
game-offsets-avatar-remark-placeholder = Avatar name remark (leave empty to clear)
game-offsets-avatar-remark-save = Save remark
game-offsets-no-avatar = Avatar tanınmadı. Genel oranlar kullanılıyor.
game-offsets-clear-avatar = Tanıma sonucunu temizle
game-offsets-clear-hint = Temizleme sonrasında kayıtlı profiller korunur ve avatar değişiklikleri izlenmeye devam eder.
game-offsets-discarded = Avatar veya profil değişti. Kaydedilmemiş değişiklikler silindi.
game-offsets-edit-general = Genel oranları düzenle
game-offsets-override-kept = Kaydettikten sonra da bu avatar kendi oranlarını kullanmaya devam edecek.
game-offsets-profiles = Kayıtlı avatar profilleri
game-offsets-empty-profiles = Kayıtlı avatar profili yok.
game-offsets-copy = Oranları taslağa kopyala
game-offsets-save-all = Avatara özel ve ortak değişiklikleri kaydet
game-offsets-shared-dirty = Tüm avatarlar için kaydedilmemiş değişiklikler
game-offsets-modes = VRChat'te son kaydedilen ayarlar
game-offsets-reread = Yeniden oku
game-offsets-modes-hint = Height modu avatarı boyunuza göre ölçeklendirir. Yalnızca Lock Both modu göğsün dönüşünün yanı sıra konumunu da kullanır.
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
game-offsets-shared = Katman anahtarları ve ayak takipçilerinin konumu tüm avatarlar için ortaktır. Bağlantı noktası ofsetleri de varsayılan olarak ortaktır.
game-offsets-avatar-points = Bu avatara özel bağlantı noktaları
game-offsets-avatar-points-desc = Ofsetleri yalnızca bu avatar için kaydedin. Ortak ofsetlere dönmek için kapatın.
game-offsets-leg-reset = Bacak oranlarını sıfırla
game-offsets-leg-adjusted = { $side } dizin konumu ayarlandı
game-offsets-leg-fallback = { $side } dizin konumu belirlenemedi. Eklemin ilk konumu kullanılıyor.
game-offsets-bend = Kollar bükülü
game-offsets-reach = Kollar uzatılmış
game-offsets-arm-missing = { $side } el bileği izlenmiyor. Dirseğin ilk konumu kullanılıyor.
game-offsets-arm-ambiguous = { $side } dirseğin yönü belirsiz. Dirseğin ilk konumu kullanılıyor.
game-offsets-arm-gap = { $side } el bileği oyundaki kolun erişim aralığının { $cm } cm dışında. Dirsek en yakın sınıra ayarlandı.
game-offsets-arm-adjusted = { $side } dirseğin konumu ayarlandı
body-check-title = İskeleti VR'da kontrol et
body-check-stop = VR kontrolünü durdur
body-check-joint = Eklem ölçümleri
body-check-mount = Takipçi konumu
body-check-controller = Ölçüm için kullanılacak kontrolcü
body-check-knee = { $side } diz
body-check-ankle = { $side } ayak bileği
body-check-elbow = { $side } dirsek
body-check-wrist = { $side } el bileği
body-check-hip = { $side } kalça
body-check-tip = Temas noktası (cm)
body-check-axes = Kontrolcünün koordinat başlangıcına göre +X sağa, +Y yukarı, +Z arkaya doğrudur. Beyaz noktayı temas noktasıyla hizalayın.
body-check-how = Paneli kapatın. Beyaz noktayı ekleminizin veya takipçinin üzerine getirin ve o kontrolcünün tetiğine basın. Ölçümü görmek için paneli yeniden açın.
body-check-colors = Turkuaz çizgiler iskeletinizi gösterir. Kehribar rengi noktalar takipçilerin tahmini konumlarını, yeşil noktalar ise ölçülen konumları gösterir.
body-check-live = Canlı
body-check-mark = Son ölçüm
body-check-values = Ölçüm noktası { $probe } cm · Hedef { $target } cm · Fark { $delta } cm
body-check-save = Takipçi konumunu kaydet
body-check-clear = Tahmini konumu kullan
body-check-saved = Ölçülen konum kullanılıyor
body-check-unavailable = Windows veya Linux paketini kullanın ve SteamVR sürücüsünü etkinleştirin.
body-check-waiting = SteamVR katmanı bekleniyor. SteamVR'ı başlatın ve sürücüyü bağlayın.
body-check-head = Başlığın izlenmesi bekleniyor. İzlemeyi sürdürün ve SteamVR sürücüsünü kontrol edin.
body-check-hand = Seçili kontrolcüyü görüş alanına getirin.
body-check-tracker = Bir takipçi bağlayın, bu vücut bölümüne atayın ve sıfırlamayı tamamlayın.
body-check-busy = VR kontrolüne devam etmek için kalibrasyonu tamamlayın.
body-check-error = Ölçüm başarısız oldu. Seçili takipçiyi kontrol edip tekrar deneyin.
body-check-physical = Fiziksel iskelet (camgöbeği)
body-check-game = Oyun içi iskelet (pembe kesik çizgiler)
body-check-bindings = Bağlantı noktaları (sarı kareler)
body-check-length-help = Aynı kontrolcüyü ve aynı temas noktasını kullanın. Ölçtüğünüz kol veya bacak bölümünün iki ucunu da vücudun aynı tarafında işaretleyin. Genişlik için iki omzu veya iki kalça eklemini işaretleyin. Gövde uzunluğu için üst göğsün üst ucunu ve leğen kemiğinin alt ucunu (Kalça) işaretleyin.
body-check-repeat-help = Tutarlılığı kontrol etmek için her noktayı en az 3 kez ölçün. Her nokta için son 5 ölçüm kullanılır. Ölçümlerde her zaman fiziksel iskelet esas alınır.
body-check-single = Tek ölçüm
body-check-repeat = Tekrarlı ölçüm
body-check-stable = Kararlı
body-check-unstable = Tutarsız
body-check-stats = Nokta başına en az ölçüm sayısı: { $count } · En geniş ölçüm aralığı: { $spread }
body-check-difference = İki taraf arasındaki fark: { $delta }
body-check-preview = Oranları VR'da önizle
body-check-preview-help = Önerilen iskelet pembe renkte, camgöbeği rengindeki mevcut iskeletinizin üzerinde gösterilir. Oyun içi iskelet ve bağlantı noktası ayarlarını geri yüklemek için önizlemeyi kapatın.
body-check-marked = İşaretlenen eklemler: { $joints }
body-check-remeasure = Her iki eklemin işaretini kontrol edip yeniden ölçün.
body-check-reset = İşaretleri temizle
body-check-confirm = Önerilen değişiklikleri uygulayın. Uzuv uzunlukları her iki taraf için de geçerlidir.
body-check-apply = Oranları uygula
body-check-applied = Vücut oranları güncellendi.
body-check-active = VR kontrolü etkin
body-check-panel-tab = VR kontrolü
body-check-preview-tab = 3D önizleme
body-check-open-panel = Paneli göster
body-check-hide-panel = Paneli gizle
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
settings-about-build_number = Derleme
settings-about-updates-title = Uygulama güncellemeleri
settings-about-updates-description = Takibi kesintiye uğratmadan yeni { -app-name } sürümlerini denetleyin.
settings-about-source = { -app-name } kaynak kodu
settings-about-releases = Uygulama sürümleri
settings-about-firmware = SlimeNRF donanım yazılımı
settings-about-tracker_source = Takipçi kaynak kodu
settings-about-receiver_source = Alıcı kaynak kodu
settings-about-firmware_releases = Donanım yazılımı sürümleri
settings-about-link_failed = Bağlantı açılamadı. Bunun yerine adresi kopyalayın.
settings-about-updates-running = Çalışan sürüm: { $version }
settings-about-updates-channel = Abone olduğunuz kanal
settings-about-updates-channel-stable = Kararlı
settings-about-updates-channel-beta = Beta
settings-about-updates-channel-nightly = Main
settings-about-updates-switch = { $version } sürümüne geç
settings-about-updates-keep = Mevcut sürümü koru
settings-about-updates-switch_install = Geç ve yeniden başlat
settings-about-updates-switch_hint = Her iki durumda da { $channel } kanalı aboneliğiniz devam eder.
settings-about-updates-switch_backup = Eski sürümler ayarlarınızı okuyamayabilir. { -app-name } geçişten önce ayarları ve profilleri channel-backups/ klasörüne yedekler.
settings-about-updates-channel-deferred = Kanal değişikliği mevcut güncelleme tamamlandıktan sonra uygulanacaktır.
settings-about-updates-auto_check = Başlangıçta güncellemeleri denetle
settings-about-updates-auto_check-description = Başlangıçta güncellemeleri denetle ve yeni sürüm hazır olduğunda bildir.
settings-about-updates-distribution = Kurulum türü
settings-about-updates-distribution-windows_installed = Windows yükleyicisi
settings-about-updates-distribution-standalone = Taşınabilir arşiv
settings-about-updates-distribution-standalone_mixed = Kullanıcı dosyaları içeren taşınabilir klasör
settings-about-updates-distribution-standalone_readonly = Yazılamayan taşınabilir konum
settings-about-updates-distribution-managed = Paket yöneticisi ({ $format })
settings-about-updates-managed-system = Sistem
settings-about-updates-distribution-mobile = Mobil uygulama paketi
settings-about-updates-distribution-development = Geliştirme derlemesi
settings-about-updates-distribution-unknown = Manuel kurulum
settings-about-updates-check = Güncellemeleri denetle
settings-about-updates-checking = Güncellemeler denetleniyor…
settings-about-updates-status-unavailable = Otomatik güncelleme denetimi bu derlemede etkin değil.
settings-about-updates-status-up_to_date = { $channel } kanalındaki en son sürümü kullanıyorsunuz.
settings-about-updates-status-no_platform = { $version } sürümü { $channel } kanalında mevcut, ancak bu platform için henüz bir paketi yok.
settings-about-updates-status-available = { $version } sürümü { $channel } kanalında mevcut.
settings-about-updates-status-downloading = { $version } indiriliyor…
settings-about-updates-status-ready = { $version } sürümü doğrulandı ve kuruluma hazır.
settings-about-updates-status-installing = { $version } kurulumu ve yeniden başlatma hazırlanıyor…
settings-about-updates-status-failed = Güncelleme başarısız oldu: { $reason }
settings-about-updates-notes_title = Sürüm notları
settings-about-updates-notes_empty = Bu sürüm için sürüm notu eklenmemiş.
settings-about-updates-download = Güncellemeyi indir
settings-about-updates-cancel = İndirmeyi iptal et
settings-about-updates-retry = Tekrar dene
settings-about-updates-install_restart = Güncelle ve yeniden başlat
settings-about-updates-status-unpublished = { $channel } kanalına abonesiniz. Bu kanalda henüz bir sürüm yayımlanmadı.
settings-about-updates-status-older = { $current } sürümünü kullanıyorsunuz. { $channel } kanalında { $version } sürümü mevcut. Önce ayarlarınızı yedekleyin. Eski sürümler bu ayarları okuyamayabilir.
settings-about-updates-open_download = Sürüm sayfasını aç
settings-about-updates-wait = Sonraki güncellemeyi bekle
settings-about-updates-switch_download = Geçiş için indir
settings-about-updates-android_older = Android bu yüklemeyi engelleyebilir. Uygulamayı kaldırmadan uyumlu bir sürümün çıkmasını bekleyin.
settings-about-updates-portable_older = Arşivi yeni bir klasöre çıkarın.
settings-about-updates-manual_mixed = Bu klasör paketli arşiv dışında ek dosyalar ({ $files }) içeriyor. Dosyalarınızın üzerine yazılmaması için { $version } sürümünü indirip yeni bir klasöre çıkarın.
settings-about-updates-manual_readonly = Uygulama bu konumda güncellenemiyor. { $version } sürümünü indirip yazılabilir bir konuma çıkarın veya yönetici izinleriyle güncelleyin.
settings-about-updates-manual_managed = { $format } üzerinden güncelleyin.
settings-about-updates-manual_unknown = Tanınmayan klasör yapıları için otomatik değiştirme devre dışıdır. { $version } sürümünü indirip ayrı bir klasöre çıkarın.
settings-about-updates-blocked = Güncellemek için yeniden başlatmadan önce etkin işlemleri tamamlayın: { $reason }
settings-about-updates-blocker-bvh = BVH kaydı sürüyor
settings-about-updates-blocker-motion = Hareket kaydı sürüyor
settings-about-updates-blocker-calibration = Kalibrasyon sürüyor
settings-about-updates-blocker-firmware = Donanım yazılımı güncellemesi sürüyor
settings-about-updates-blocker-steamvr = Etkin SteamVR oturumu
settings-about-updates-confirm_trackers-title = { $version } sürümünü kurmak için yeniden başlatılsın mı?
settings-about-updates-confirm_trackers-body =
    { $count ->
    [one] Şu anda 1 izleyici bağlı. Güncelleme takibi duraklatacak ve { -app-name } uygulamasını yeniden başlatacaktır.
    *[other] Şu anda { $count } izleyici bağlı. Güncelleme takibi duraklatacak ve { -app-name } uygulamasını yeniden başlatacaktır.
    }
settings-about-updates-confirm_trackers-confirm = Güncelle ve yeniden başlat
settings-about-updates-confirm_trackers-cancel = Takibe devam et
settings-about-updates-previous_error-title = Önceki güncelleme tamamlanamadı
settings-about-updates-previous_error-dismiss = Kapat
settings-about-updates-progress_known = { $received } / { $total } (%{ $percent })
settings-about-updates-progress_unknown = { $received } indirildi
settings-about-updates-package_status = Kabuk { $shellVersion } (derleme { $shellBuild }) · Paket { $packageVersion } (derleme { $packageBuild })
settings-about-updates-fast_ota_badge = Hızlı güncelleme
settings-about-updates-fast_ota_notice = Hafif paket güncellemesi. Kurulum programı çalıştırmadan hızlı bir yeniden başlatmayla uygulanır.
settings-about-updates-package_next_launch = Hazır — bir sonraki başlatmada uygulanacak.
settings-about-updates-package_ready_notice = Bu güncelleme indirildi ve bir sonraki başlatmada otomatik olarak uygulanacak.
settings-about-updates-staged_package_notice = { $channel } kanalından { $version } paketi zaten indirildi ve bir sonraki başlatmada etkinleştirilecek.
settings-about-updates-extensions_staged =
    { $count ->
    [one] 1 uzantı güncellemesi hazırlandı ve bir sonraki başlatmada uygulanacak.
    *[other] { $count } uzantı güncellemesi hazırlandı ve bir sonraki başlatmada uygulanacak.
    }
app_update-title = Yazılım güncellemesi
app_update-ready-title = Güncelleme hazır
app_update-target_version = Hedef sürüm { $version }
app_update-download_size = İndirme boyutu { $size }
app_update-later = Daha sonra
app_update-downloading-heading = Güncelleme indiriliyor…
app_update-downloading-continue_running = İndirme ve doğrulama sırasında { -app-name } çalışmaya devam eder.
app_update-download_background = Arka planda indir
app_update-ready-question = Yeni sürümü yüklemek için şimdi yeniden başlatılsın mı?
app_update-ready-later_hint = Beklerseniz indirilen güncelleme istediğiniz zaman yüklenmeye hazır olarak saklanır.
app_update-ready-not_now = Şimdi değil
app_update-restart_later = Daha sonra yeniden başlat
app_update-ready-restart_now = Yeniden başlat ve yükle
app_update-steamvr_deferred_notice = SteamVR çalışıyor. { -app-name } şimdi güncellenip yeniden başlatılacak; OpenVR sürücüsü değiştiyse SteamVR kapatıldıktan sonra otomatik olarak güncellenecek.
topbar-update-available = Güncelle { $version }
topbar-announcements = Duyurular
topbar-announcements-unread = Duyurular ({ $count } okunmamış)
announcements-title = Duyurular
announcements-unread_badge = { $count } okunmamış
announcements-mark_all_read = Tümünü okundu işaretle
announcements-refresh = Yenile
announcements-close = Kapat
announcements-unread_section = Okunmamış ({ $count })
announcements-read_section = Okunmuş ({ $count })
announcements-collapse = Daralt
announcements-expand = Genişlet
announcements-mark_read = Okundu işaretle
announcements-read_badge = Okundu
announcements-new_badge = Yeni
announcements-back = Geri
announcements-empty = Henüz duyuru yok.
announcements-loading = Duyurular yükleniyor…
announcements-error = Duyurular yenilenemedi: { $error }
announcements-retry = Tekrar dene
announcements-category-event = Etkinlik
announcements-category-notice = Bildirim
announcements-category-update = Güncelleme
announcements-category-maintenance = Bakım
announcements-action_error = Okundu durumu kaydedilemedi: { $error }
settings-sidebar-plugins = Eklentiler
settings-plugins-panels_description = Etkin eklentilerin sağladığı ayar panelleri.
settings-plugins-panel_error = Eklenti paneli görüntülenemedi: { $error }
settings-plugins-panel_retry = Tekrar dene
settings-plugins-page_unavailable = Bu eklenti sayfası kullanılamıyor.
settings-plugins-page_back = Ana Menüye Dön
settings-plugins-enabled = Etkin
settings-plugins-runtime-title = Yüklenen NSH uzantıları
settings-plugins-runtime-empty = Bu oturumda yüklenen NSH uzantısı yok.
settings-plugins-runtime-meta = v{ $version } · API { $api }
settings-plugins-refresh = Yenile
settings-plugins-state-running = Çalışıyor
settings-plugins-state-trial = Deneme
settings-plugins-state-incompatible = Uyumsuz
settings-plugins-state-failed = Başarısız
settings-plugins-state-unknown = Bilinmeyen
settings-plugins-state-disabled = Devre dışı
settings-plugins-state-paused = Duraklatıldı
settings-plugins-requires-extension = Duraklatıldı — { $id } uzantısının etkinleştirilmesi gerekir.
settings-plugins-state-pending = Sonraki açılışta etkinleşir
settings-plugins-runtime-restart_hint = Bir eklentiyi yükleme, güncelleme, etkinleştirme, devre dışı bırakma veya kaldırma { -app-name } yeniden başlatıldıktan sonra geçerli olur.
settings-plugins-runtime-restart = Şimdi yeniden başlat
settings-plugins-uninstall = Kaldır
settings-plugins-uninstall-cancel = Vazgeç
settings-plugins-uninstall-confirm = { $id } kaldırılsın mı? Dosyaları bu cihazdan silinecek.
settings-plugins-install-title = Uzantıyı yükle
settings-plugins-install-description = İmzalı bir uzantı paketini buraya bırakın veya bir dosya seçin. Bir uzantı { -app-name } uygulamasının yapabildiği her şeyi yapabilir; bu yüzden yalnızca güvendiğiniz bir imzacının imzaladığı paketleri yükleyin. Onaylandıktan hemen sonra etkinleşir.
settings-plugins-install-drop_hint = Uzantı paketini (.nshpkg) buraya bırakın
settings-plugins-install-choose = Paket seç…
settings-plugins-install-filter = NSH uzantı paketi (.nshpkg)
settings-plugins-install-confirm = { $name } yüklensin mi?
settings-plugins-install-confirm_detail = { $id }, sürüm { $version } (derleme { $build }). { $signer } altında imzalandı. Onaylandıktan hemen sonra etkinleşir.
settings-plugins-install = Yükle
settings-plugins-runtime-dev_restart_hint = Eklenti değişikliklerini uygulamak için { -app-name } uygulamasını elle yeniden başlatın.
settings-plugins-restart-blocked_update = Yeniden başlatmadan önce uygulama güncellemesinin tamamlanmasını bekleyin.
settings-plugins-state-uninstalling = Yeniden başlatmada kaldırılacak
settings-plugins-state-disabling = Yeniden başlatmada devre dışı bırakılacak
settings-plugins-state-updating = Yeniden başlatmada güncellenecek
settings-plugins-install-too_large = Seçilen dosya { $maxMb } MiB paket boyutu sınırını aşıyor.

## Device management
devices-title = Devices
devices-beta-badge = Beta
devices-beta-notice = Cihaz yönetimi şu anda beta aşamasındadır; alıcı kontrolleri, sensör kalibrasyonu ve yazılım güncellemeleri hâlâ iyileştirilmektedir. Yazılım yükleme, sıfırlama veya eşleştirmeyi kaldırma öncesinde cihaz durumunu kontrol edin.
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
devices-tracker-write-only-settings = Gelişmiş takipçi komutları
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
devices-cal-accel-guide = Takipçiyi istediğiniz sırayla 18 farklı yönde sabit tutun. Örneğin 6 yüzü ve 12 kenarı kullanabilirsiniz. Yönü değiştirmeden önce her duruşun kaydedilmesini bekleyin.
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
devices-fw-reconcile-offline = Alıcı hâlâ yeniden başlıyor veya bağlantısı kesik. Biraz bekleyip tekrar kontrol edin.
devices-fw-reconcile-same-build = Alıcı { $version } sürümüyle çevrimiçi ve önceki derlemeyle aynı. Aynı aygıt yazılımını yeniden yüklediyseniz güncelleme zaten tamamlanmıştır.
devices-fw-reconcile-same-build-generic = Alıcı öncekiyle aynı aygıt yazılımı derlemesiyle çevrimiçi. Aynı aygıt yazılımını yeniden yüklediyseniz güncelleme zaten tamamlanmıştır.
devices-fw-reconcile-unconfirmed = Etkinleştirme hâlâ doğrulanamadı. Aşağıdan alıcının aygıt yazılımı sürümünü kontrol edin veya tekrar deneyin.
devices-fw-reconcile-dismiss = Kontrol edildi olarak işaretle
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
devices-fw-usb-guide = Aygıtı USB üzerinden bağla. UF2 için aygıt yazılımı güncelleme modunu (DFU) aç ve sürücünün görünmesini bekle.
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
devices-fw-usb-opendfu = OpenDFU için alıcıyı DFU moduna geçir. Karta uygun .hex dosyasını ve doğru USB bağlantı noktasını seç.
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
devices-cal-3d-mag-legend = Yeşil: tarandı · Camgöbeği: anlık yön ve iz · Gri: kalan
devices-cal-3d-gyro-legend = X: kırmızı · Y: yeşil · Z: mavi. Takipçiyi döndürmeye başladığınızda 3D eksen dönüş yönüyle hizalanır.
devices-cal-3d-reset = Reset 3D progress
devices-cal-3d-wireless = Live 3D guidance appears when the tracker streams data through the wireless receiver.
devices-sleep-warning = { $name } will stop tracking until it wakes up.
devices-sleep-all-warning = Tracking will pause on { $count } trackers until they wake up.
devices-battery-value = { $value }%
devices-rssi-value = { $value } dBm
devices-fw-online-selected = Çevrimiçi: { $online } · Seçili: { $selected }
devices-fw-select-all = Çevrimiçi takipçilerin tümünü seç
devices-fw-clear-selection = Seçimi temizle
devices-fw-reading = Aygıt yazılımı bilgileri okunuyor…
devices-fw-unavailable = Aygıt yazılımı bilgilerine ulaşılamıyor
devices-fw-offline = Uykuda / çevrimdışı
devices-fw-matched-label = Eşleşenler
devices-fw-sleeping =
    { $count ->
    [one] Bir takipçi uykuda. Takipçiyi uyandırınca uygulama onu kablosuz güncelleme için otomatik olarak algılar.
    *[other] { $count } takipçi uykuda. Takipçileri uyandırınca uygulama onları kablosuz güncelleme için otomatik olarak algılar.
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
devices-fw-usb-empty = UF2 veya OpenDFU modunda bir USB aygıtı bağla.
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
devices-tab-active = { $label } · Devam ediyor
devices-dismiss = Kapat
devices-row-more = { $name } için diğer işlemler
devices-pair-slots = Eşleştirilmiş yuvalar: { $used } / { $max }
devices-channel-invalid-range = { $min } ile { $max } arasında bir tam sayı girin.
devices-channel-invalid-excluded = Alıcı, { $channel } numaralı kanalı kullanım dışı bırakmış.
devices-channel-filled = Kanal numarası olarak { $channel } girildi. Bu kanala geçmek için ayarı uygulayın.
devices-channel-clear-warning = Bu işlem sabit kanal ayarını siler ve otomatik kanal seçimine veya varsayılan kanala geri döner. Takipçilerin bağlantısı kısa süreliğine kesilip yeniden kurulabilir.
devices-fw-select-first = Aygıt yazılımını indirip cihazlarla eşleştirmek için soldan en az bir cihaz seçin.
devices-fw-clear-finished = Tamamlananları temizle
devices-fw-active-title = Devam eden aygıt yazılımı güncellemeleri
devices-fw-group-trackers =
    { $count ->
    [one] 1 takipçi
    *[other] { $count } takipçi
    }
devices-cal-batch-select-all = Tümünü seç
devices-cal-batch-clear = Seçimi temizle
devices-cal-batch-progress = Cihaz { $current } / { $total }
devices-cal-manual-section = Elle ayarlanan hassasiyet ofsetleri
devices-cal-mag-disabled-hint = Manyetometre kapalı. Kalibrasyondan önce açın.
devices-cal-3d-idle = Başlamadı · İlerlemeyi kaydetmek için kalibrasyonu başlatın
devices-cal-3d-recording = İlerleme kaydediliyor
devices-cal-3d-done = Kapsama hedefine ulaşıldı
devices-cal-phase-identify = Takipçi tanımlanıyor…
devices-cal-phase-wait-still = Takipçiyi sabit tutun…
devices-cal-phase-retrim = Sensörün ince ayarı yeniden yapılıyor…
devices-cal-phase-collect = Kalibrasyon örnekleri toplanıyor…
devices-cal-phase-wait-pose = Takipçiyi 18 pozun { $pose }. pozuna getirin ve sabit tutun
devices-cal-phase-capture-pose = 18 pozun { $pose }. pozu kaydediliyor…
devices-cal-phase-pose-done = Kaydedilen poz sayısı: { $count } / 18
devices-cal-phase-retry = Kalibrasyon adımı yeniden deneniyor…
devices-cal-phase-wait-rotation = Takipçiyi seçilen eksen etrafında döndürmeye başlayın
devices-cal-phase-record-rotation = Dönüş verileri kaydediliyor…
devices-cal-phase-fit = Kalibrasyon değerleri hesaplanıyor…
devices-cal-phase-freeze = Kalibrasyon modeli kilitleniyor…
devices-cal-phase-validate = Kalibrasyon doğrulanıyor…
devices-cal-phase-probation = Kararlılık kontrol ediliyor…
devices-cal-phase-apply-pending = Kalibrasyon uygulanıyor…
devices-cal-phase-confirm = Kalibrasyon onaylanıyor…
devices-cal-phase-storage = Kalibrasyon verileri flash belleğe kaydediliyor…
devices-cal-phase-coverage = Manyetik alan verilerinin kapsama oranı ölçülüyor…
devices-dev-hid-paused = Duraklatıldı
devices-dev-hid-clear = Listeyi temizle
devices-dev-hid-reset-filters = Filtreleri sıfırla
devices-dev-hid-cat-pose = Poz
devices-dev-hid-cat-info = Bilgi
devices-dev-hid-cat-status = Durum
devices-dev-hid-cat-registration = Kayıt
devices-dev-hid-cat-command = Komut
devices-dev-hid-cat-commandAck = Komut onayı (ACK)
devices-dev-hid-cat-trackerEvent = Takipçi olayı
devices-dev-hid-cat-firmwareInfo = Aygıt yazılımı bilgileri
devices-dev-hid-cat-ota = OTA
devices-dev-hid-cat-console = Konsol
devices-dev-hid-cat-other = Diğer
devices-dev-raw-recording = Veri toplanıyor
devices-dev-raw-copy-path = Yolu kopyala
devices-dev-raw-slot-paired = Yuva #{ $slot } · { $name }
devices-dev-vqf-unsaved = Uygulanmamış değişiklikler
devices-dev-vqf-discard = Değişiklikleri iptal et
devices-dev-vqf-yaml-dirty-hint = YAML dosyasını içe veya dışa aktarmadan önce bekleyen değişiklikleri uygulayın ya da iptal edin.
devices-dev-vqf-legend-lines = Çizgiler:
devices-dev-vqf-legend-bands = Gölgeli alanlar:
devices-pair-full = { $max } yuvanın tamamı kullanımda. Yer açmak için bir takipçinin eşleştirmesini kaldırın.
devices-pair-identify-hint = Yeni takipçileri tanımlamak için eşleştirmeyi durdurun.
devices-channel-use-current = Bildirilen kanalı göster
devices-cal-retry = Yeniden dene
devices-cal-mag-unconfirmed = Takipçi manyetometre değişikliğini onaylamadı. Anahtarı kontrol edip tekrar deneyin.
devices-fw-receiver-selected = Alıcı seçildi
devices-dev-raw-slot-offline = Yuva #{ $slot } · { $name } (çevrimdışı)
devices-dev-raw-disconnected = { $serial } bağlantısı kesildi
devices-dev-raw-manual-slot = Manuel yuva
devices-dev-vqf-replace = Başka bir kayıt yüklemek uygulanmamış VQF ayarlarınızı siler.
devices-dev-vqf-discard-load = Vazgeç ve yükle
devices-fw-cancel-batch = Toplu işlemi iptal et
devices-pair-target-reached = Hedefe ulaşıldı. Bitirmek için “Eşleştirmeyi durdur” seçeneğini seçin.
devices-wifi-forget-warning = Bu Wi-Fi cihazını unutmak üzerindeki tüm sensörleri kaldırır ve kayıtlı vücut atamalarını, montaj yönlerini ve adlarını siler.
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

settings-plugins-device_action-unknown_actor = Bir uzantı
settings-plugins-device_action-confirm_title = "{ $action }" işlemine izin verilsin mi?
settings-plugins-device_action-confirm_description = { $actor }, { $target } üzerinde "{ $action }" işlemini çalıştırmak istiyor.
settings-plugins-device_action-confirm_allow = İzin ver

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
