# Maille değişiklikleri

## 0.6.0

- Hızlı klasörlerin başına Gelen Kutusu, Gönderilenler ve Taslaklar sabitlendi. Boş sistem kısayolları gizleniyor. İleti taşıma ve geri alma menüye yansıyor.
- Hesap ayarlarına indirme durumu, eksikleri tamamlama, yıllık boyutlar ve arşiv doğrulaması eklendi. Windows paketi salt okunur Maille Arşiv uygulamasını içeriyor.
- Yıllık Tantivy dizinlerinde birleştirme tamamlanıyor. Türkçe aramaya tarih, ek ve yıldız filtreleri ile kişi ve klasör önerileri eklendi.
- Hesaba özel merkezi imza HTTPS üzerinden PNG veya JPEG alıyor. Resim sabit piksel ölçüleriyle iletiye gömülüyor.
- Dar görünümde okuma alanı, seçili renkli satırlar ve açık temadaki metin kontrastı düzeltildi.

## 0.5.1

- Yeni Google hesaplarında oturum tarayıcıda açılır. Maille gelen postayı IMAP ile alır, gönderim için SMTP kullanır. Google uygulama şifresi gerekmez.
- Maille, hesabı kaydetmeden önce Google'ın doğruladığı adresi ve IMAP girişini kontrol eder. [Google ile giriş](docs/google-oauth.md)

## 0.5.0

- İleti arşivi hesap ve yıl bazında tutulur. Ekli iletilerin özgün MIME içeriği ayrı dosyalarda saklanır. Korunan yıllar büyük ekleri de indirme sırasına alır. [Yedekleme ve geri yükleme](docs/arsiv.md)
- Arama için yıllık Tantivy indeksleri ve Türkçe filtreler eklendi. İndirilen DOCX, XLSX ve metin katmanı içeren PDF eklerinin metni sınırlar dahilinde aranabilir.
- Otomatik tamamlama kayıtları ortak bir yerel veritabanında hesap bazında saklanır. Aynı adresten farklı bir adla posta geldiğinde en yeni gönderen adı kullanılır. Eski arşivler, alıcı listeleri ve boş adlar bu bilgiyi değiştirmez. Elle kaydedilmiş kişi adları önceliğini korur.

## 0.4.1

- Tam iletiler artık her hesap için ayrı, yıl ve aya göre düzenlenmiş EML klasörlerinde saklanır. Ayarlar → Hesaplar üzerinden **Aylık EML arşivini aç** düğmesiyle erişebilirsiniz. Önceki sürümdeki kayıtlı özgün iletiler arka planda taşınır.
- Önbelleğin temizlenmesi, hesabın kaldırılması veya sunucuda bir iletinin silinmesi tamamlanmış EML dosyalarını silmez. Arşivde kalan iletiler posta listesinden ve aramadan kalkabilir. Otomatik geri yükleme henüz yoktur. [Arşiv kapsamı ve kopya denetimi](docs/arsiv.md) sayfasında ayrıntılar bulunur.
- Posta geçmişi listelenirken ilk iletilerin içerikleri de indirilir. Listeyi önden hazırlayan işlem diskte hazır olan satırları kullanır. Kayıtlı bir taslağın sayısı güncellenirken eski klasör sayısının öncelik alması düzeltildi.
- Yeni sürümde tam iletiler kimliklerini içerik özetinden alır. Birden fazla etikette bulunan aynı tarihli, birebir aynı ileti tek dosyada tutulur. Hasarlı kopyalar yenisi alınırken ayrı tutulur.

## 0.4.0

- Eklerin otomatik indirme sınırı Ayarlar → Genel bölümünden seçilir. Varsayılan 2 MB, diğer seçenekler Kapalı, 5 MB, 10 MB ve Tümü. Sınır dosya başına uygulanır. İletideki **Eki indir** veya **Tüm ekleri indir** düğmeleriyle büyük dosyalar da alınabilir. Birden fazla ek arasından seçim yapıldığında yalnızca seçilenler indirilir.
- İndirme süresi varsayılan olarak Tümü oldu. Hesaplara özel süreler korunur. Posta geçmişi klasörleri tek tek ziyaret etmeden arka planda alınır. Liste, ekranda görünen bölümden ilerideki satırları da önceden okur.
- Tam iletiler otomatik olarak ayrı EML dosyalarında saklanır. Büyük ekler bekletildiğinde ileti metni ve ek bilgileri kullanılabilir. Eksik içerik tam EML olarak kaydedilmez. Bazı sunucular ve imzalı iletiler tüm iletiyi aktarmayı gerektirebilir. Yerel posta temizlendiğinde çevrimdışı kopyalar da silinir.
- Windows kurulumunda oturum açıldığında başlatma varsayılan olarak açıktır. Kullanıcı sonradan kapatabilir. Diskte 2 GB veya daha az boş yer kaldığında arka plandaki arşiv indirme işlemi duraklar.

## 0.3.3

- Alıcı aramasında Kime ve Bilgi alanları aynı hesapta ayrı tutulur. Eşleşmeyen uzun yazışmaların gövdelerini açmadan elemek mümkün. Eski iletiler uygulama boşta kaldıkça küçük gruplar halinde hazırlanır. İşlem tamamlanana kadar mevcut arama yöntemi kullanılabilir.
- Okundu, okunmadı, yıldız ve standart klasör koşulları sonuçlar oluşturulmadan önce SQLite içinde uygulanır. Sayfalama ve sonuç sayısı aynı koşulları kullanır.
- Kısa aramalardaki gereksiz sayım ve tek harflik yazım hatalarında yapılan hesaplama azaltıldı. Son 24 sözcüğün alternatifleri hesap sözlüğü bellekte kaldığı sürece tekrar kullanılabilir.

## 0.3.2

- Ayarlar → Hesaplar listesinde her adresin yanındaki klasör düğmesi, o hesabın yerel verilerini açar. Windows’ta Hesaplar altında e-posta adresiyle oluşturulan klasör bağlantıları mevcut arşivi kullanır. Hesap listeden kaldırıldığında bağlantı da kaldırılır. Bağlantı kullanılamıyorsa düğme asıl klasörü açar.
- Başarıyla gönderilen iletilerin Kime, Bilgi ve Gizli alıcıları otomatik tamamlamada öncelik kazanır. Başka bir bağlı hesaba yazıldığında o adres de önerilebilir. Adresin nokta, kısa çizgi, alt çizgi ve artı işaretinden sonraki bölümüyle arama yapılabilir.
- Dolu öneri defterinde tüm adresleri kopyalayıp sıralama kaldırıldı. Ekranda yinelenen kayıtların aynı öneriyi tekrar tekrar öne çıkarması önlendi.
- Büyük sistem rehberlerinde adresle arama ve ilk fotoğraf kaydı hızlandırıldı.

## 0.3.1

- Windows 10 ve 11’de en üst pencere başlık çubuğunun arka planı #DAE2F9 oldu. Yüksek karşıtlık açıkken Windows renkleri kullanılır.

## 0.3.0

- Eksik konuşmalar tarih sırasına göre kuyruktan alınır. Kayıt ve indirme durumu birlikte güncellenir. Eski yerel arşiv ilk açılışta bir kez taranır.
- Büyük gövdeler ve HTML bölümleri ayrı, sıkıştırılmış dosyalarda tutulur. Önceki sürümden gelen büyük kayıtlar boşta küçük gruplar halinde taşınır. SQLite boşalan sayfaları yeniden kullanır. Veritabanı dosyası hemen küçülmeyebilir.
- Yerel arama ilk sayfa hazır olduğunda sonuç toplamayı durdurur. Sık geçen sözcüklerin eşleşmeleri bellekte bit dizileriyle tutulur. Adres önerileri ad ve adreslerin aramaya uygun biçimini tekrar kullanır. İletide mevcut olan Gizli alıcılar da öğrenilir.
- Ayarlar → Hesaplar → ilgili hesap → Depolama bölümündeki **Özgün iletileri .eml dosyalarında sakla** seçeneği varsayılan olarak kapalıdır. Açıldığında normal eşitlemenin ardından sunucudan ekleriyle birlikte özgün iletiler alınır. Seçtiğiniz saklama süresi uygulanır. Taslaklar, spam ve çöp kapsam dışıdır.
- EML kopyaları hesap klasöründe `mail/originals` altında okunabilir biçimde tutulur. Yerel diske erişebilen biri bu dosyaları açabilir. Ek internet ve disk kullanımını dikkate alın. Seçeneği kapatmak yeni indirmeleri durdurur. Yerel postayı temizlemek bu dosyaları da siler. Sunucudaki silme ve saklama kuralları yerel kopyaları etkileyebilir. Kalıcı yedek için bağımsız kopya gerekir.
- EML indirilirken düz metin, HTML, CSV, TSV ve Markdown eklerinin metni yerel aramaya katılır. Kaynak kullanımı için en fazla 16 MiB büyüklüğündeki iletilerin ilk 256 MIME bölümüne bakılır. Ek başına üst sınır 512 KiB, ileti başına dizine alınan ek metni 64 KiB’tır. PDF, Office ve taranmış görsel içeriği bu sürümün kapsamı dışındadır.
- Yerel veritabanı şeması güncellendi. Eski sürümler bu yeni şemayı açamaz. Geçişten önce uygulama kapalıyken hesap klasörünüzü yedekleyin.

## 0.2.1

- Hızlı klasörler açıkken sol menü daraltıldığında hesap simgeleri, okunmamış sayıları, birleşik gelen kutusu ve ayarlar görünür kalır.
- Ayarlar → Görünüm → Menü arka planı bölümünde 15 hazır tasarım ve kendi resminizi ekleme seçeneği var. PNG, JPEG, GIF ve WebP desteklenir. Dosya sınırı 10 MB. Maille küçültülmüş kopyayı bu bilgisayarda tutar. Kaldır, özgün dosyayı korur.
- Windows başlık çubuğu desteklenen pencerelerde açık mavi (#DEE2F0). Yüksek karşıtlıkta sistem renkleri korunur.
- İleti listesinin üstündeki Tümü ve Okunmamış sekmelerinin yanında tarih, gönderen, konu ve ek seçenekleri var. Ok sıralamayı tersine çevirir. Sıralama yüklenmiş iletilere uygulanır. Tarih başlıklarına tıklayarak grupları açıp kapatabilirsiniz.
- Yanıtla, Tümünü Yanıtla ve İlet yan yana. Dar pencerelerde simgeler görünür. İletiler, yazma kartına veya ayrı yazma penceresine sürüklenerek özgün .eml dosyası biçiminde eklenebilir.
- Önerinin yanındaki × adresi arama ve alıcı önerilerinden kaldırır. O adrese yeniden başarılı bir gönderim yapıldığında adres önerilere dönebilir. Kişiler ve eski iletiler silinmez.
- Ayarlar → Yazma → Gizlilik derecesi bölümünde hesap seçerek kurum adını, beş açıklamayı ve yanıtlarda etiketin korunmasını ayrı ayrı düzenleyebilirsiniz. Daha önceki genel ayarlar her hesap için başlangıç değeri olarak kullanılır.

## 0.2.0

- Windows’ta gelen kutusundan çöpe kadar 11 hedef sol panelin başında. Özel klasörler, etiketler ve diğer posta kutuları aşağıda. Daha önce gizlenen klasörler gizli kalır.
- Birden fazla hesapta soldaki simgelerden tek hesaba veya birleşik gelen kutusuna geçilebilir. Hesaplar ve klasörler ayrı kaydırılır.
- Okunacaklar seçili hesaptaki veya birleşik görünümdeki okunmamış iletileri listeler. Yapılacaklar anımsatıcıları açar. Önemli için sağlayıcıda uygun bir görünüm yoksa yıldızlı ve okunmamış iletiler gösterilir.
- Arama kutusu ileti listesinin üstünde. Liste kapalıysa arama sol panelde kalır.
- Ayarlar → Görünüm altında Hızlı klasörler ve Orman görünümü bağımsız olarak kapatılabilir. Mevcut posta dosyaları ve kayıtlı hesaplar dönüştürülmez.
- Kısa pencerelerde kısayolların satır yüksekliği azalır. Sabitlenen bölüm başlığına tıklamak o bölümü açar.
- Ekran okuyucu birleşik gelen kutusunu “Tüm gelen kutuları” olarak duyurur. Gizlilik derecesi kapalıyken kurum adı araması ilgili ayara götürür.

## 31 Aralık 2026

- Maille adı, mavi zarf simgesi ve Outlook 2016 renk teması eklendi.
- Kaydırma çubukları varsayılan olarak açıldı.
- İleti yazarken kurum adı ve gizlilik derecesi seçilebiliyor. Yanıt ve iletme sırasında özgün iletinin etiketi devralınabiliyor.
- Google masaüstü OAuth istemcisi için [yerel kurulum](docs/google-oauth.md) eklendi.
- Otomatik güncelleme, kullanım sayacı, destek raporu gönderimi ve uygulama bülteni kaldırıldı. [Ağ tercihleri](docs/privacy.md) değişti.
- Posta motoru ve IMAP ayrıştırıcısı kaynak ağacına alındı.

Özgün sürümlerin bilgileri [lisans notlarında](NOTICE.md) bulunur.
