# Maille 0.3.0 yerel posta performansı

## Sonuçlar

Aşağıdaki testler Windows'ta geçici hesap klasörlerinde, üretilmiş iletilerle çalıştırıldı. Gerçek posta hesapları kullanılmadı. Süreler yerel işlemleri gösterir. Bağlantı hızı ve sağlayıcının indirme sınırları dahil değildir.

| Deney | Sonuç |
| --- | --- |
| 100.000 konuşma, 99.000'i indirilmiş. Sıradaki 32 kaydı 20 kez seçme | Önceki sorgu 1.013 ms, kuyruk 0,574 ms. 20 sonuç listesinin tamamı eşit |
| Aynı deneyi ilk geliştirme aşamasında tekrarlama | Önceki sorgu 943 ms, kuyruk 0,563 ms |
| 20.000 konuşma, 1.274 MB veritabanı, spam ve çöp hariç sözcük araması | İlk 12 sonuç 11,8 ms. 20.000 sonucu sayma 351 ms |
| 15.000 iletide alıcıya göre arama | İlk 30 sonuç 26,4 ms. Aynı aramanın tekrarı 26,8 ms |
| 1.000 uzun yazışma, konuşma başına yaklaşık 413 KB yapılandırılmış içerik | İlk alıcı araması 2,80 sn, aynı aramanın tekrarı 289 ms. Her ikisinde de 5 sonuç |
| 100.000 kayıtta 1.028.096 farklı sözcük | Konu aramasında ilk 10 sonuç 122 ms. Sonuçsuz yaklaşık sözcük aramaları 1,7–2,8 sn |
| 50.000 sistem kişisi | Tek başına ilk kayıt ve açılış toplam 4,61 sn. Eşzamanlı yük altında 5 sn eşiği aşıldı |

Bu ölçümler tek makinede alındı. Çekirdek test derlemesinde bağımlılıklar release, `maille-core` ise derleme süresini kısaltmak için `opt-level=0` ile çalıştı. Arama ölçümleri sırasında paket derlemesi de çalışıyordu. Süreler üretim garantisi değildir. Önceki sürümün sorgusuyla birebir karşılaştırılan deney kuyruk seçimidir. Bu testte gövde yerine küçük örnek kayıtlar kullanılır. Diğer satırlar yeni uygulamanın bağımsız ölçümleridir.

## Nelerin boyutu büyür?

- Hesap başına SQLite veritabanı, liste ve klasör bilgilerini, küçük gövdeleri, kişilere göre arama bilgilerini ve FTS5 dizinini barındırır. Dizin sözcük sayısıyla büyür. Tek veritabanı için sabit bir üst boyut sınırı yoktur.
- Yapılandırılmış gövde ve HTML ayrı ayrı değerlendirilir. 64 KiB ile 128 MiB arasındaki parçalar sıkıştırılarak hesap dizinindeki `mail/parts` altında saklanır. Bu işlem mevcut kayıt biçimini kullanır. Ayrı yazılamayan içerik veritabanında kalır.
- Önceki sürümden kalan içerik, yazıcı kuyruğu boş olduğunda en fazla 256 satırlık gruplar hâlinde işlenir. Yaklaşık 1 MiB taşındığında grup erken sonlandırılır. Boş SQLite sayfaları sonraki yazmalarda yeniden kullanılır.
- Özgün EML dosyaları isteğe bağlıdır. Etkinleştirildiğinde ekler de dahil olduğu için disk kullanımı artar. Aynı ileti için görüntüleme verisi ve özgün dosya birlikte bulunabilir. EML silme ve saklama süresine bağlı bir yerel kopyadır.
- Arama sırasında yoğun eşleşmeler 4.096 kimliklik sayfalarda bitlerle gösterilir. Seyrek eşleşmeler kimlik olarak kalır. Sonuç sayfası dolunca satır okuma durur. Tam sayım yine tüm adayları değerlendirir.
- Uzun konuşmalarda ilk alıcı araması ile yeni bir sözlükte yaklaşık arama daha maliyetlidir. 300–500 GB fiziksel arşiv, uzun süreli disk doluluğu ve düşük RAM'li farklı cihazlar bu ölçümlerde denenmedi.

## Deneyleri tekrarlama

Çekirdek testlerindeki ölçüm adları aşağıdadır. Depodaki IMAP yaması belirtilerek proje kökünde çalıştırılabilir. Ölçümleri karşılaştırırken aynı makine ve aynı derleme seçenekleri kullanılmalıdır.

```powershell
cargo test --manifest-path core/Cargo.toml --lib --release --config 'patch.crates-io.imap-proto.path="vendor/imap-proto"' -- --ignored --nocapture --test-threads=1 measure_incremental_fill counting_in_a_large_mailbox an_address_in_a_large_mailbox a_recipient_of_long_conversations near_words_in_a_large_mailbox
```

Ek doğrulamalar arasında veritabanı yükseltme, kesintiden sonra sıranın korunması, işlem geri alma, büyük gövdenin yeniden açılması, kayıp dosyanın yeniden sıraya alınması, EML'nin bayt düzeyinde eşitliği, ek metninin bulunması ve yerel posta temizliği yer alır.
