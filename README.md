<p align="center"><img src="assets/maille.svg" width="112" alt="Maille"></p>

# Maille

Maille, Rust ve GPUI ile yazılmış bir masaüstü e-posta istemcisidir. Windows, macOS ve Linux için kaynak kodu bu depoda bulunur. Uygulama geliştirme aşamasındadır.

## Kullanım

- **Google hesabı** için [yerel OAuth kurulumunu](docs/google-oauth.md) tamamlayın. Ardından Hesap ekle → Google yolunu izleyin.
- **Outlook 2016** temasını Ayarlar → Görünüm → Renkler bölümünden seçin. Klasik görünüm için açık modu kullanın.
- **Kaydırma çubukları** kaydırılabilir içerikte varsayılan olarak görünür. Görünüm bölümünden kapatabilirsiniz.
- **Gizlilik derecesi** için Ayarlar → Yazma bölümünde bir varsayılan seçin. Kurum adı isteğe bağlıdır. Yazma ekranında etikete tıklayarak beş düzeyden birini veya Etiketsiz seçeneğini belirleyin. Bu işaret görseldir. İletiyi şifrelemez veya erişimi kısıtlamaz.

## Geliştirme

Rust 1.100 veya üzeri gerekir. GPUI kaynaklarını hazırlamak için Git Bash içinde `bash scripts/gpui-patch.sh sync` çalıştırın. Windows’ta MSVC araçları, Windows SDK, Perl ve NASM kurulu bir geliştirici terminalinde aşağıdaki komutları kullanın.

```powershell
cargo check --locked --all-targets --features vendored-openssl
$env:MAILLE_DEMO = "1"
cargo run --locked --features vendored-openssl
```

Örnek veriden çıkmak için `Remove-Item Env:MAILLE_DEMO` komutunu çalıştırıp uygulamayı yeniden başlatın. Gerçek posta hesabınızı yalnızca güvendiğiniz bir derlemeye bağlayın.

[Veri ve ağ kullanımı](docs/privacy.md) · [Geliştirici notları](docs/development.md) · [Lisans ve kaynak bilgisi](NOTICE.md)
