# A mailto: link opened from another app.
system-mailto-invalid = Bu e-posta bağlantısı geçerli değil.
system-mailto-busy = Yazdığınız iletiyi bitirin veya kapatın, sonra bağlantıyı yeniden açın.
system-link-not-found = Maille bu e-postayı hesaplarınızda bulamadı.
system-link-not-understood = Maille bu bağlantıyı açamıyor.
system-eml-unreadable = Maille { $name } dosyasını açamıyor: Maille'nın okuyabildiği bir e-posta değil.
system-eml-too-big = { $name } bir e-posta olarak açılamayacak kadar büyük.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Aç
system-notification-archive = Arşivle
system-notification-mark-read = Okundu Olarak İşaretle
system-notification-trash = Sil
system-notification-mark-read-failed = İleti okundu olarak işaretlenemedi.
system-notification-archive-failed = İleti arşivlenemedi.
system-notification-trash-failed = İleti silinemedi.
system-notification-code-copied = Doğrulama kodu kopyalandı
system-notification-code-failed = Kod kopyalanamadı.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille gönderilmemiş postalarınızı tutamıyor: Anahtar Zinciri’ndeki anahtarını okuyamıyor. Çıkıp postaları kaybetmek için yeniden çıkın.
        [windows] Maille gönderilmemiş postalarınızı tutamıyor: Kimlik Bilgileri Yöneticisi’ndeki anahtarını okuyamıyor. Çıkıp postaları kaybetmek için yeniden çıkın.
       *[linux] Maille gönderilmemiş postalarınızı tutamıyor: anahtarlıktaki anahtarını okuyamıyor. Çıkıp postaları kaybetmek için yeniden çıkın.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Girişte açma, Maille.app’ten çalışır.
system-login-item-needs-macos-13 = Girişte açma için macOS 13 veya üstü gerekir.
system-login-item-unavailable = Girişte açma kullanılamıyor.
system-login-item-refused-macos = macOS, Maille’nin girişte açılmasına izin vermedi. Sistem Ayarları › Genel › Giriş Öğeleri’ni kontrol edin.
system-login-item-off-failed = Girişte açma kapatılamadı.
system-login-item-macos-only = Girişte açma şimdilik yalnızca macOS’te kullanılabilir.
# Linux.
system-login-item-no-settings-folder = Ayarlar klasörünüz bulunamadı.
system-login-item-no-program = Maille’nin program dosyası bulunamadı.
system-login-item-save-failed = Giriş öğesi kaydedilemedi.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille bu masaüstü için yüklü değil.
system-mail-app-failed = Maille varsayılan posta uygulaması yapılamadı.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } okunmamış

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille, GNU General Public License v3.0 veya sonrası altında sunulan özgür bir yazılımdır ve HİÇBİR GARANTİ içermez. Kaynak kodu aşağıdaki bağlantıdadır. GPUI ve her biri kendi lisansına tabi diğer açık kaynak kitaplıklar üzerine kurulmuştur.
system-about-source-code = Kaynak kodu
system-about-license = Lisans
system-about-changelog = Değişiklik günlüğü

# A mailbox that took more than a minute to load.
system-checking-too-slow = Posta sunucusunun yanıt vermesi çok uzun sürdü. Yeniden denemek için yenileyin.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Maille’yi Aç
tray-check = Yeni Postaları Denetle
tray-quit = Maille’den Çık
tray-still-running = Maille hâlâ çalışıyor
tray-still-running-detail = Yeni postaları denetler ve sizi bilgilendirir. Pencereyi geri getirmek için Maille’yi yeniden açın, çıkmak için pencerede { -mod }Q tuşlarına basın.
