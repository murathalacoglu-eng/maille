# Maille geliştirme

[Kurulum](README.md#geliştirme) ve [geliştirici notları](docs/development.md) ile başlayın. Masaüstü arayüzü `src/`, posta motoru `core/src/` dizinindedir.

Değişiklikleri `cargo fmt --all --check` ve `cargo check --locked --all-targets` ile kontrol edin. Davranış değişikliklerini ilgili birim testleriyle sınayın. Yeni arayüz metinlerini `locales/` altındaki dil dosyalarına ekleyin.

Örneklerde kurgu veriler kullanın. Gerçek postaları, günlükleri ve OAuth dosyalarını depoya eklemeyin. [Lisans ve kaynak bildirimlerini](NOTICE.md) koruyun.
