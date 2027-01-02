# Maille aylık posta arşivi

Ayarlar → Hesaplar → **Aylık EML arşivini aç** seçeneği o hesabın dosyalarını gösterir. Windows’ta `%APPDATA%\Maille\Arsiv\Hesaplar` altında e-posta adresiyle bir kısayol oluşturulur. Asıl dizin `%APPDATA%\Maille\Arsiv\store-<hesap kimliği>` altında bulunur. Yedek alırken kısayolun hedefindeki ay klasörlerini kopyalayın.

```text
2026-01/
    2026-01-31_17-04-58_<sha256>.eml
2026-02/
    2026-02-01_00-01-02_<sha256>.eml
Tarihsiz/
```

- İleti başlığındaki tarih, göndericinin saat dilimindeki haliyle kullanılır. Bulunamazsa posta kaydındaki zaman UTC olarak kullanılır. Her ikisi de eksikse ileti `Tarihsiz` klasörüne gider.
- `.eml` sağlayıcıdan alınan özgün baytları içerir. Adın sonundaki 64 onaltılık karakter içeriğin SHA-256 özetidir. Aynı hesaptaki aynı tarih ve aynı içeriğe sahip kopyalar tek dosyayı paylaşır. Dosya adlarını değiştirmeyin. `.tmp` henüz tamamlanmamış yazma işlemini, `.damaged` ise doğrulanamayan eski kopyayı gösterir.
- Önceki sürümde dizine kaydedilmiş tam dosyalar arka planda küçük gruplar halinde aktarılır. Eski dosya ancak içerik doğrulanıp yeni dosya yazıldıktan ve dizin güncellendikten sonra kaldırılır. Aktarım sürerken eski `mail\originals` klasörüne dokunmayın.
- `mail\parts` hızlı görüntüleme ve tek tek alınan ekler için önbellektir. Önbellek, arama dizini ve hesap ayarları ayrı tutulur. Arşivdeki EML dosyaları şifresizdir. Paylaşımlı bilgisayarda ve yedekleme konumunda klasör erişimlerini gözetin.
- Tamamlanmış EML dosyaları sunucudaki silme, hesap kaldırma veya önbellek temizleme sonrasında kalır. Disk kullanımı ve gizlilik açısından arşiv kopyalarını ayrıca yönetin.

## Yedek kapsamı

**Sunucudaki kutuyu henüz boşaltmayın.** İlk eşitleme sürerken, bağlantı kesildiğinde veya indirme sınırına takılan ekler olduğunda arşiv eksik olabilir. Taslaklar kapsam dışındadır. Tek bir eki indirmek de tüm özgün iletinin indirildiğini göstermez. Tüm ekler gerekiyorsa otomatik indirme sınırını **Tümü** olarak seçin ve eşitlemenin tamamlanmasını bekleyin. İletilerin klasörleri, etiketleri, okunma bilgisi ve sunucu kayıtları EML yedeğinden otomatik kurulmaz.

## Kopyayı denetleme

Hesabın ay klasörlerini ayrı bir diske kopyaladıktan sonra proje dizininde PowerShell ile çalıştırın. İlk yol kopyayı, ikinci yol kaynak hesabı gösterir.

```powershell
.\scripts\Test-MailArchive.ps1 -Path 'E:\Yedek\hesap' -Reference "$env:APPDATA\Maille\Arsiv\Hesaplar\hesap@example.com"
```

Araç dosyalara yazmaz. Kopyadaki dosyaları tek tek okur ve adlarındaki özetle karşılaştırır. `Verified` doğrulanan, `Damaged` bozuk, `Unexpected` biçimi beklenmeyen, `Missing` kaynakta olup kopyada bulunmayan EML sayısıdır. `-Reference` verilmezse yalnızca mevcut dosyaların bütünlüğü denetlenir. Yeni postalar kontrol sırasında kaynak dizine eklenebileceğinden son karşılaştırmayı Maille kapalıyken yapın.

Bu kontrol kaynak ile sunucunun aynı sayıda ileti içerdiğini kanıtlamaz. Şu an dosyalar EML destekleyen okuyucularda açılabilir. Arşivi Maille listesine yeniden ekleme, sunucu temizleme ve otomatik bulut yedekleme bu sürümde yapılmaz.
