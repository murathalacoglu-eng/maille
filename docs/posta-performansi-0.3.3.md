# Maille 0.3.3 yerel arama

## Kullanıma geçiş

Yeni iletilerin Kime ve Bilgi bilgileri kaydedilirken hesap veritabanı da güncellenir. Kullanıcının posta kutusunu yeniden indirmesi gerekmez. Önceki sürümdeki iletiler için hazırlık, veritabanında 10 saniyelik sakin bir dönemden ve varsa eski gövde taşıma işleminden sonra başlar. Bu sırada arama kullanılabilir.

- Boşta çalışan görev bir işlemde en fazla 64 konuşma inceler. Her konuşmanın sonunda 2 MiB veya 20 ms eşiğine ulaşılıp ulaşılmadığına bakar. Tek bir konuşma bu eşiği aşabilir. Gruplar arasında yarım saniye bekler. Araya normal işler girdiğinde yeniden sakin bir dönem bekler.
- İlerleme bilgisi ve yeni kayıtlar aynı SQLite işlemi içinde yazılır. İşlem yarıda kalırsa son tamamlanan gruptan devam edilir. Kayıt boyutu 8 MiB'ı geçen eski konuşmalar veya 16 KiB sınırını aşan alıcı listeleri gerektiğinde mevcut ayrıntılı yöntemle aranır.
- Bu sürümde eklenen recipient_terms tablosunda her konuşmanın görünür iletilerindeki Kime ve Bilgi alanlarının adları ve adresleri ayrı ayrı tutulur. Tekrarlanan değerler bir kez eklenir. Bu tablo Gizli alıcı, ileti gövdesi ve ek kopyası içermez. Hesap veritabanı dizin kadar büyüyebilir.
- Yeni tablo yalnızca eşleşmeyecek adayları eler. Olumlu sonuçları, karma koşulları ve henüz hazırlanmamış iletileri normal arama doğrular. Aynı ileti değiştiğinde veya kaldırıldığında eski alıcı kaydı geçersiz olur.
- Metin aramasından sonra yalnızca okundu, okunmadı, yıldızlı ve standart klasör koşulları kaldığında SQLite özet satırına bakar. İletilerin kendi etiketleri varsa konuşma özeti farklı olabileceğinden Maille mevcut ayrıntılı kontrolü uygular. Birden fazla seçenek içeren gruplar ve özel klasörler de normal arama kurallarıyla değerlendirilir.
- Kısa başlangıçlar ve adresler için gereksiz eşleşme sayımı kaldırıldı. Yaklaşık sözcük aramasında, aynı hesap sözlüğüne ait en son 24 farklı sözcüğün alternatifleri bellekte tutulur. Bu önbellek diske yazılmaz ve sözlük bırakıldığında silinir.

## Doğrulama

Alıcı testi önce eski biçimde veri oluşturur, ardından aynı veritabanında alıcı bilgilerini hazırlayıp aynı sorguyu yineler. Her iki aşamada bulunan ileti kimlikleri ve sıraları eşit olmalıdır. Önceki aramanın ayrıntılı yanıt önbelleği işlemler arasında temizlenir. Hazırlık süresi kullanıcı bekleme aralıklarını içermez.

Ayrı testlerde Kime ve Bilgi ayrımı, birden fazla koşul, büyük ve küçük harfler, geri alma, içerik silme, yeni alıcının öncekinin yerini alması, sayfalama ve tam sayım denetlenir. Tek düzenlemeli sözcük eşleştirmesi a, b ve ş harflerinden oluşan 0–4 karakterlik dizelerin 14.641 çifti için genel algoritmayla karşılaştırılır.

## Windows ölçümleri

1.000 konuşmanın her biri yaklaşık 413 KB yapılandırılmış ileti verisi içeriyordu. Aranan adres çoğu konuşmada gönderendi. Derleme bittikten sonra aynı test içinde, hazırlık öncesi ve sonrasında ölçüm yapıldı.

| İşlem | Süre |
| --- | ---: |
| Kime alanında ilk arama, dizin yokken | 1.745 ms |
| Bir kez alıcı dizini oluşturma, bekleme aralıkları hariç | 1.752 ms |
| Kime alanında ilk arama, dizin hazırken | 21,3 ms |
| Aynı aramayı tekrarlama | 16,3 ms |
| Aynı kişiyi Kime veya Bilgi alanında bulma | 14,4 ms |

İlk arama süresi bu özel örnekte yaklaşık 82 kat kısaldı. Her sorguda aynı beş konuşma aynı sırada bulundu. Aranan kişi çoğu iletinin alıcısıysa ayrıntılı kontrol daha fazla iletide çalışır ve kazanç azalır.

Diğer deneyler aynı bilgisayarda üç ayrı çalıştırmadan alınmıştır. Önceki sürüm ile yeni sürümün ilk ölçümü sırasında derleme sürüyordu. Son ölçümde derleme bitmişti ve arayüz testleri çalışıyordu. Makine yükü süreleri etkilediği için tekil farklar her cihazda beklenen hız artışını göstermez.

| İşlem | 0.3.2 | 0.3.3 derleme sırasında | 0.3.3 derleme sonrası |
| --- | ---: | ---: | ---: |
| 20.000 konuşmada çöp ve spam hariç ilk 12 sonuç | 12 ms | 17 ms | 10 ms |
| Aynı 20.000 sonucu sayma | 296 ms | 85 ms | 58 ms |
| 20.000 konuşmada okunmamış filtresi, sıfır sonuç | 282 ms | 64 ms | 46 ms |
| 100.000 konuşmada okunmamış filtresi, sıfır sonuç | 1.736 ms | 431 ms | 275 ms |
| 1.028.096 sözcüklük sözlükte aynı yazım hatasını tekrar arama | 1.211 ms | 233 ms | 184 ms |
| 94.000 konuşmada tek harfli s araması | 517 ms | 413 ms | 196 ms |
| Aynı arşivde e araması | 562 ms | 405 ms | 191 ms |
| İptal istenmesinden aramanın sonlanmasına kadar geçen süre | 236 ms | 320 ms | 158 ms |
| 12 tuşluk denemenin yazma dahil toplam süresi | 1.362 ms | 1.198 ms | 1.082 ms |

İptal gecikmesi derleme sürerken arttı. SQLite bir işlemde uzun süre kaldığında uygulamanın iptali algılaması gecikebilir. Ayrıca 15.000 iletilik diğer arşivde, sözlük bellekte yokken sonuç vermeyen harf ve rakam karışımı bir sorgu 2 saniyenin üzerinde kaldı. Yaklaşık eşleşme önbelleği aynı sözcük tekrar arandığında yarar sağlar.

Bu veriler ağdan indirme, uygulama açılışı veya gerçek bir 300–500 GB arşiv üzerinde ölçülmedi. Kullanıcı iletileri test verisi olarak kullanılmadı.

## Tekrarlama

Testler örnek iletiler ve geçici veritabanları kullanır. Proje kökünden, yerel Rust ve proje bağımlılıkları hazırken çalıştırılabilir.

~~~powershell
$patch = 'patch.crates-io.imap-proto.path="vendor/imap-proto"'
cargo test --manifest-path core/Cargo.toml --lib --release --config $patch -- --test-threads=1 mailstore:: query::
cargo test --manifest-path core/Cargo.toml --lib --release --config $patch -- --ignored --nocapture --test-threads=1 mailstore::tests::
~~~
