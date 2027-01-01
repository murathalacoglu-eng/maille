# Maille 0.3.2 • Hesap klasörleri ve otomatik tamamlama

## Hesap klasörünü açma

**Ayarlar → Hesaplar** listesindeki klasör simgesi, ilgili hesabın dosyalarını açar. Hesabın eşitlemesi kapalıyken de kullanılabilir. Yerel veri dizini henüz oluşmadıysa Maille bunu bildirir.

Windows'ta standart kurulumda adresler %APPDATA%\Maille\Hesaplar altında görünür. Örneğin hesap adı info@example.com ise aynı adlı klasör bağlantısı o hesabın mevcut veri dizinini gösterir. Taşınabilir kurulumda bu bağlantılar Data\Hesaplar altındadır.

- Windows'ta NTFS klasör bağlantısı kullanılır. Arşivin ikinci kopyası oluşmaz. Yedekleme yazılımınız bağlantıları izliyorsa aynı veriyi iki kez işlememesi için Hesaplar bağlantılarını yedek kapsamı dışında tutun ve asıl veri dizinlerini koruyun.
- **Bu dizinde dosya silmek veya düzenlemek asıl verileri değiştirir.** Kullanıcı adıyla görünen klasör, bağımsız bir yedek değildir. Özgün EML kopyalarının saklanması, hesabın depolama ayarından ayrıca seçilir.
- Aynı isimde başka bir klasör varsa üzerine yazılmaz. Bağlantı oluşturulamıyorsa düğme asıl veri dizinini açar. Hesabı listeden kaldırma işlemi mevcut oturum kapatma ve yerel verileri temizleme kurallarını izler.

## Alıcı önerileri

Başarılı doğrudan gönderimlerde Kime, Bilgi ve Gizli alıcıları öğrenilir. Hesap başına 3.000 kayıt tutan öneri defterinde yakın zamanda yazılan adresler daha yüksek puan alır. Son gönderimin etkisi zamanla azalır. Kullanıcı kendi gönderen kimliğini önerilerde görmez. Gönderen hesap, başka bir bağlı hesaba yazmışsa o alıcı önerilebilir. Seçilmiş alıcılar tekrar önerilmez.

Adresteki nokta, kısa çizgi, alt çizgi ve artı işaretinden sonraki bölümler de aranır. Örneğin ali.yilmaz@example.com için yil yazılabilir. Öneri listesindeki × ile gizlenen bir adres, o adrese yeniden başarıyla gönderim yapıldığında tekrar önerilebilir. Eski postaların tümünü tarayan yeni bir işlem başlatılmaz.

## Windows ölçümleri

Aynı bilgisayarda, oluşturulmuş kişilerle Rust release ve opt-level=1 kullanıldı. Test çalışırken makinedeki diğer işlemler değişebildi. Süreler her bilgisayar için garanti değildir.

| Deney | Önce | 0.3.2 |
| --- | ---: | ---: |
| 3.000 kişilik deftere ekleme sonrası kapasiteyi geri kazanma | 1,068 ms | 0,0423 ms |
| 50.000 sistem kişisi ve 5.000 fotoğraf ile ilk kayıt ve açma | 6,629 sn | 3,719 sn |
| Aynı rehberde person4999@ sorgusu | 194 ms | 11,8 ms |

İlk satırda önceki ve güncel Book::prune ile Known::score işlevleri kullanıldı. Her çalıştırmada 100 ısınma adımından sonra 1.000 işlem zamanlandı. Üç çalıştırmadaki ortanca sürelerin ortancası verildi. Disk yazma ve arayüz süresi dahil değildir.

Diğer iki satır system_contacts::tests::fifty_thousand_contacts_are_handed_over_and_read_back_quickly testinin önceki ve sonraki birer çalıştırmasıdır. Sistem rehberinin içe aktarılması ile posta gönderiminden öğrenilen öneriler ayrı işlemlerdir. Bu ölçümler e-posta gövdesi aramasını veya büyük arşiv eşitlemesini kapsamaz.

## Posta araması ve indirme kuyruğu

Bu sürümde posta aramasının depolama yapısı değişmedi. EXE derlenirken aynı makinede yapılan ayrı ölçümlerde aşağıdaki sonuçlar alındı.

| Deney | Süre |
| --- | ---: |
| 20.000 konuşmada spam ve çöp hariç sözcük araması, ilk 12 sonuç | 12,0 ms |
| Aynı aramanın tüm sonuçlarını sayma | 296 ms |
| 15.000 iletide alıcı araması, 30 sonuç | 29,1 ms |
| 1.000 uzun konuşmada alıcı araması, 5 sonuç | İlk 2,81 sn, tekrarı 223 ms |
| 100.000 konuşmanın %99'u indirilmişken 20 defa 32 kayıt seçme | Eski sorgu 1.489 ms, kuyruk 0,600 ms |

İndirme kuyruğu satırında ölçülen süre yalnızca sıradaki kayıtları bulma süresidir. Ağ üzerinden indirme dahil değildir. 300–500 GB büyüklüğünde gerçek posta arşiviyle ölçüm yapılmadı.

## Sonraki performans çalışması

[Posta arama ölçümlerinde](posta-performansi-0.3.0.md) uzun konuşmalarda ilk alıcı araması pahalıydı. Sonraki deneyde alıcı adreslerinin ayrı bir SQLite dizininden okunması, konuşma gövdesi okunmadan ilk sayfanın bulunması ve aynı sonuçların döndüğünün doğrulanması hedefleniyor. Ek disk kullanımı ve eşitleme sırasında yazma maliyeti de ölçülmeli.
