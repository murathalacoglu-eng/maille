<p align="center"><img src="assets/maille.svg" width="112" alt="Maille"></p>

# Maille

Maille, Rust ve GPUI ile yazılmış bir masaüstü e-posta istemcisidir. Windows, macOS ve Linux için kaynak kodu bu depoda bulunur. Uygulama geliştirme aşamasındadır.

## Windows kurulumu

Windows 10 veya 11 yüklü 64 bit bir bilgisayarda `Maille-Setup-0.1.93.exe` dosyasını açın. Kurulum dilini seçin ve isterseniz masaüstü kısayolunu işaretleyin. Kurulumdan sonra Başlat menüsünden **Maille** uygulamasını açın. WebView2 eksikse kurulum bu bileşeni Microsoft’tan indirir. Uygulamayı kaldırdığınızda yerel posta ve ayarlar korunur.

Kurulum dosyası kaynak kodu arşivine dahil değildir. Yerel derlemede `dist` klasöründe oluşturulur.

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

Windows x64 MSVC ile kurulum dosyası üretmek için Inno Setup 6 ve Türkçe dil dosyası kurulu olmalıdır. PowerShell içinde şu komutları çalıştırın.

```powershell
cargo build --locked --release --bins --features vendored-openssl
if ($LASTEXITCODE -eq 0) { .\scripts\package-windows.ps1 }
```

Paketleme betiği Microsoft WebView2 kurulum yardımcısını indirip imzasını doğrular. Dinamik WebView2 kullanan GNU derlemelerinde `-WebViewLoader` parametresiyle kullanılan `webview2-com-sys` paketinin `x64\WebView2Loader.dll` dosyasını belirtin.

[Veri ve ağ kullanımı](docs/privacy.md) · [Geliştirici notları](docs/development.md) · [Lisans ve kaynak bilgisi](NOTICE.md)
