# Maille yıllık posta arşivi

Ayarlar → Hesaplar → **Yıllık arşivi aç** ile ilgili hesap klasörünü açın. Windows’ta %APPDATA%\Maille\Arsiv\Hesaplar altındaki e-posta adresi gerçek dizine bağlanır. Yedek için bağlantının içindeki dört basamaklı yıl klasörlerini kopyalayın.

## Sunucudan silmeden önce

1. Saklamak istediğiniz yılda **Arşivde tut** seçeneğini açın. Diğer yıllar normal sunucu eşitlemesine devam eder. Bu düğme sunucudan ileti silmez.
2. Geçmiş indirmesinin bitmesini ve ilgili yılın eksik orijinal sayısının sıfıra düşmesini bekleyin. Korumalı yıllar büyük ekleri de indirmeye çalışır. Erişilemeyen veya henüz listelenmeyen bir ileti yedeğe giremez. Sayaç yalnızca yerel arşive giren iletileri kapsar.
3. İleti sayısını sunucuyla karşılaştırın. Özellikle en eski tarihleri, ekleri ve birden fazla yılı kapsayan yazışmaları kontrol edin. Başka bir diskte doğruladığınız bir kopya olmadan sunucuyu boşaltmayın.

## Yedekleme

Maille’yi tamamen kapatın. Bir yıl klasörünün **tamamını** başka bir konuma kopyalayın. Yıllık arşiv ve kişi kayıtları şifrelenmez. Yedeklerinize erişimi sınırlandırın.

- **messages.db** yılda bir SQLite dosyasıdır. İleti başlıklarını, aranabilir metni, sıkıştırılmış görüntüleme verisini ve küçük, eksiz orijinalleri içerir.
- **archive.json** hangi hesap ve yıl için oluşturulduğunu belirler. Bu eşleştirme kötü niyetli değişikliklere karşı kimlik doğrulaması sağlamaz. Yalnız kendi güvenilir yedeklerinizi kullanın.
- **attachments** klasöründe ekli ya da büyük iletiler özgün biçimleriyle sıkıştırılmış olarak ay bazında saklanır. Dosya adları içerikten türetilir.
- **search** yerel arama indeksidir. Eksikse arka planda yeniden oluşturulur. 0000 klasörü tarihsiz iletiler içindir.
- Önceki sürümün aylık EML klasörlerini de koruyun. Yalnız eski biçimdeki bağımsız EML dosyalarını kopyalamak otomatik içe aktarma başlatmaz.

Aşağıdaki komut kapalı uygulamanın kaynak ve kopya hesap klasörlerindeki yıllık veritabanlarını, tanımları ve ek dosyalarını SHA-256 ile karşılaştırır. Arama indeksi karşılaştırılmaz. Eski EML dosyaları kendi adlarındaki özetle kontrol edilir.

~~~powershell
.\scripts\Test-MailArchive.ps1 -Path 'E:\Yedek\hesap' -Reference "$env:APPDATA\Maille\Arsiv\Hesaplar\hesap@example.com"
~~~

## Geri yükleme

Aynı hesabı etkinleştirin, arşiv konumunu açın ve uygulamayı kapatın. Yedekteki yıl dizinini bu konuma yapıştırın. Var olan aynı adlı yılın üzerine yazmayın. Farklı kopyaları dosya yöneticisiyle birleştirmek verileri kaybettirebilir. Maille açıldığında yeni yıl klasörlerini denetler. Tanınan kopyalar yerel olarak korunur ve yeniden indekslenir. Bu işlem sunucuya ileti yüklemez. Büyük arşivlerde işlem zaman alır.

Yıl kopyası, hesap oturumu, bekleyen gönderimler, taslaklar, ayarlar ve kişi geçmişinin tam yedeği değildir. Ortak contacts.db hesapların yerel otomatik tamamlama kayıtlarını saklar.

## Arama

Örnek sorgular arasında **yıl:2025 fatura**, **kimden:ayşe**, **kime:deniz**, **konu:teklif**, **ek:pdf**, **boyut:>5MB** ve **okunmamış:evet** bulunur. İndirilmemiş eklerin içi aranamaz. Metin çıkarma, 16 MiB sınırındaki iletilerde en fazla dört adet, her biri en çok 2 MiB olan PDF, DOCX ve XLSX belgesi ve toplam 64 KiB metinle sınırlıdır. Taranmış görüntüler OCR işleminden geçirilmez.

## Eşitleme ve denetleme

Hesap ayarlarında **Posta eşitleme** satırı o sırada bilinen konuşmaların durumunu gösterir. Sunucudaki liste genişledikçe toplam değişebilir. **Eksikleri tamamla** indirme işini uyandırır. Sunucu bekleme süresi ve büyük ek sınırı geçerliliğini korur.

**Arşiv bütünlüğü → Doğrula** ile yıllık veritabanları, hesap eşleşmesi ve yerel kayıtlar kontrol edilir. Denetimin geçmesi sunucudaki bütün iletilerin ve ertelenen eklerin indirildiğini kanıtlamaz. **Arşivde tut** seçeneği ve bağımsız bir yedek olmadan sunucudaki tek kopyayı silmeyin.

## Başka bir bilgisayarda okumak

Windows 10 veya 11 x64 üzerinde `Maille-Arsiv.exe` uygulamasını çalıştırın ve kopyalanan yılın `messages.db` dosyasını seçin. Araç hesabı eklemeden, salt okunur olarak 100 ileti gösterir. Sonraki sayfaya geçebilir veya gönderende, alıcılarda, konuda, düz metinde ve ek adlarında arayabilirsiniz. Ekleri açmaz ve uzak içeriği yüklemez. Yüksek hacimli dizin araması ana uygulamadadır. Yedekleme için bir tek veritabanı dosyası yerine uygulamayı kapatıp yılın **tam klasörünü** kopyalayın.
