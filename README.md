<p align="center"><img src="assets/maille.svg" width="112" alt="Maille"></p>

# Maille

Maille, Rust ve GPUI ile yazılmış bir masaüstü e-posta istemcisidir. Windows, macOS ve Linux için kaynak kodu bu depoda bulunur. Uygulama geliştirme aşamasındadır.

## Windows kurulumu

Windows 10 veya 11 yüklü 64 bit bir bilgisayarda `Maille-Setup-0.6.0.exe` dosyasını açın. Kurulum dilini seçin ve isterseniz masaüstü kısayolunu işaretleyin. Kurulumdan sonra Başlat menüsünden **Maille** uygulamasını açın. WebView2 eksikse kurulum bu bileşeni Microsoft’tan indirir. Uygulamayı kaldırdığınızda yerel posta ve ayarlar korunur.

Kurulum dosyası kaynak kodu arşivine dahil değildir. Yerel derlemede `dist` klasöründe oluşturulur.

## Kullanım

- **Hızlı klasörler** görünümünde Gelen Kutusu, Gönderilenler ve Taslaklar üstte sabittir. Diğer sistem kısayolları içerik varsa görünür. Açık klasör, son ileti taşındığında siz başka bir yere geçene kadar görünür kalır. Oluşturduğunuz klasörler boşken de taşıma hedefidir.
- **Tarih ve ek filtrelerini** birlikte kullanabilirsiniz. Örneğin `kimden:tedarikci ekli:evet yıl:2026 -konu:iptal` veya `itibaren:2026-01-01 önce:2026-02-01`.
- **[Merkezi imza](docs/merkezi-imza.md)** isteğe bağlıdır. Etkinleştirilen hesabın adresi tanımladığınız HTTPS servisine gönderilir. Yeni iletiler sunucudaki görselin son geçerli yerel kopyasını gömülü ek olarak kullanır.
- **[Yıllık arşiv ve doğrulama](docs/arsiv.md)** için hesap ayarlarını açın. Bir yılın kopyasını çevrimdışı okumak için `Maille-Arsiv.exe` kullanabilirsiniz.

- **Google ve Microsoft hesapları** için Hesap ekle ekranında ilgili sağlayıcıyı seçin. İlk kurulum gerekiyorsa [Google JSON dosyasını seçin](docs/google-oauth.md) veya [Microsoft istemci kimliğini yapıştırın](docs/microsoft-oauth.md). Sonraki girişler tarayıcıda açılır.
- **Outlook 2016** temasını Ayarlar → Görünüm → Renkler bölümünden seçin. Klasik görünüm için açık modu kullanın.
- **Kaydırma çubukları** kaydırılabilir içerikte varsayılan olarak görünür. Görünüm bölümünden kapatabilirsiniz.
- **Gizlilik derecesi** seçeneğini Ayarlar → Yazma bölümünden açın. Kurum adını ve beş derecenin metnini burada düzenleyebilirsiniz. Boş bırakılan alanlarda özgün etiketler kullanılır. Gönder veya Daha sonra gönder seçildiğinde Tasnif Dışı seçili gelir. 1–5 ile bir derece, 0 ile Etiketsiz seçilebilir. Enter onaylar, Esc taslağa döner. Mevcut etiketi koruma açıksa yanıt ve iletmelerde tanınan derece yeniden sorulmaz. Etiket iletiyi şifrelemez veya erişimi kısıtlamaz.
- **İlk eşitleme** tüm posta geçmişini arka planda indirir. Klasörleri tek tek açmanız gerekmez. Süreyi her hesap için değiştirebilirsiniz. Sağlayıcının hız ve kota sınırlarına göre ilk eşitleme zaman alabilir.
- **Ekleri otomatik indir** ayarı Ayarlar → Genel bölümündedir. Varsayılan sınır her dosya için 2 MB’dir. Kapalı, 5 MB, 10 MB ve Tümü seçenekleri de vardır. İletide **Eki indir** ya da **Tüm ekleri indir** düğmesini kullanabilirsiniz. Birkaç ek seçerseniz yalnızca seçtikleriniz indirilir. Henüz indirilmemiş dosyalar için internet bağlantısı gerekir.
- **[Yıllık arşiv](docs/arsiv.md)** için Ayarlar → Hesaplar sayfasında **Yıllık arşivi aç** düğmesini seçin. Sunucudan silinecek iletileri önceden korumak için ilgili yılda **Arşivde tut** seçeneğini açın. Tam yedek almadan önce indirmelerin bitmesini bekleyin.
- **İletiyi ek olarak gönderme** için listedeki iletiyi açık yazma penceresine sürükleyin. Her seçili satırdan bir özgün `.eml` dosyası eklenir. Gruplu konuşmada yalnızca son görünen ileti alınır. Özgün iletinin ekleri ve başlıkları da paylaşılır. Ek hazırlandıktan sonra alıcıları kontrol edip gönderin.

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
