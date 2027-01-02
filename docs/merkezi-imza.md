# Maille merkezi imza

**Ayarlar → Yazma → İmzalar** bölümünde hesabı seçin. Merkezi imza alanına kurumun tam HTTPS adresini girip **Etkinleştir** düğmesine basın. İlk geçerli yanıt hesaba özel bir imza oluşturur ve onu varsayılan yapar. Diğer imzalar korunur. Ayrı bir varsayılan atanmış gönderici takma adları kendi seçimini kullanır.

- Kullanıcı etkinleştirmeden istek yapılmaz. İşlem yalnızca seçilen hesabın kayıtlı adresini gönderir. Alıcı, konu, ileti, hesap parolası ve OAuth belirteçleri gönderilmez. Hizmetin sahibi adresi ve bağlantının kaynak IP adresini görebilir.
- Adreste parola, sorgu parametreleri ve URL parçası kabul edilmez. Sunucu yönlendirmeleri izlenmez. Sunucu adresi ve otomatik yenileme yetkisi kurulumun yerel ayarlarında tutulur.
- **Yenile** hizmeti hemen çağırır ve başarılı olursa imzayı varsayılan yapar. Uygulama açıkken bağlı hesaplar yaklaşık saatte bir kontrol edilir. Son başarılı indirme üzerinden en az 24 saat geçtiğinde yeni kopya istenir. Bir kesinti son geçerli imzayı silmez. Yenileme, açık taslakları ve gönderilmiş iletileri değiştirmez.
- **Kapat** yerel otomatik yenilemeyi durdurur ve merkezi imzayı kaldırır. Hâlâ varsayılansa önceki varsayılan geri gelir. Daha önce sunucuya gönderilmiş bir adresi veya gönderilmiş bir postayı geri almaz.
- Yeni HTML iletilerinde görsel, aynı ileti içinde bir `Content-ID` ile ilişkilendirilen gömülü MIME ekidir. Alıcı imza sunucusundan resim istemez. İstemciye göre bu ek ataç olarak da listelenebilir. Salt metin görünümünde resim gösterilmez.

## Servis sözleşmesi

```http
POST /signature HTTP/1.1
Host: imza.example.org
Content-Type: application/json
Accept: image/png, image/jpeg

{"email":"kullanici@example.org"}
```

Başarılı yanıt `200 OK` ile birlikte `image/png` veya `image/jpeg` içerik türü ve doğrudan resim baytlarıdır. Adresin imzası yoksa `404` döndürün. HTML, resim bağlantısı ve Base64 metni kabul edilmez. Örnek alan adı temsilidir. Gerçek alan adı ve TLS sertifikası kuruma aittir.

600 × 150 piksel PNG iyi bir başlangıçtır. Maille girişte 10 MiB, bir kenarda 8192 piksel ve toplamda 12 milyon piksel sınırı uygular. İmza hazırlayıcı en-boy oranını koruyarak en fazla 600 × 192 piksel ve 100 KiB olacak şekilde resmi işler. Gerektiğinde daha da küçültür. Son görselin gerçek piksel ölçüleri HTML genişlik ve yüksekliği olarak da yazılır. Yakınlaştırma, ekran ölçeği ve dar alıcı ekranları fiziksel görünümü etkileyebilir.

## Örnek kurum servisi

[Python örneği](../examples/central-signature/service.py) bir adrese önceden hazırlanmış resmi döndürür. Servisin çalışacağı bilgisayarda resimleri web kökü ve Git çalışma alanı dışında, yalnızca yöneticinin yazabildiği bir dizine koyun. Her dosyanın adı, küçük harfli e-posta adresinin UTF-8 baytlarından hesaplanan SHA-256 özetinin küçük harfli onaltılık karşılığı ve `.png`, `.jpg` veya `.jpeg` uzantısıdır. Aynı adreste tek dosya tutun. Dosyanın içeriğini değiştirmek sonraki yenilemede yeni imzayı dağıtır.

Örneği çalıştırmak için PowerShell'de proje kökünden aşağıdaki komutları kullanabilirsiniz.

```powershell
$env:MAILLE_SIGNATURE_DIR = 'D:\Kurum\Imzalar'
python -B examples/central-signature/test_service.py
python -B examples/central-signature/service.py
```

Örnek sunucu yalnızca `127.0.0.1:8089` üzerinde dinler. Maille'ye girilen adres, bu servisin önündeki HTTPS ağ geçidinin tam adresi olmalıdır. Örnekte kullanıcı kimlik doğrulaması yoktur. E-posta adresini bilen biri imzayı isteyebilir. Erişimi kurum ağıyla veya VPN ile sınırlayın, istek gövdesini günlüklerde saklamayın ve istek hızını sınırlayın. Genel internete açık dağıtım için kurumun kimlik doğrulama ve yetkilendirme altyapısıyla ayrıca bütünleştirin.
