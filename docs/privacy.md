# Veri ve ağ kullanımı

Maille’nin güncelleme istemcisi, kullanım sayacı, bülten kaydı ve destek raporu gönderme işlevi kaldırılmıştır. Tanılama ekranı yereldir. Kopyala düğmesi raporu sistem panosuna yazar. Paylaşmadan önce içeriği kontrol edin.

- Maille, bağladığınız posta hizmetiyle oturum açmak, iletileri ve taslakları eşitlemek ve posta göndermek için haberleşir. OAuth oturum açma işlemi sağlayıcının tarayıcı sayfasında gerçekleşir.
- Bilinmeyen bir alan adı için sunucu keşfi alan adına ait otomatik yapılandırma adreslerini ve DNS kayıtlarını kullanabilir. Yapılandırma sorgusu adresin kullanıcı adını içermez. E-posta sunucusuna giriş işlemi kullanıcı adını gerektirir.
- Yeni profillerde uzak ileti görselleri ve ağ üzerinden gönderen logosu arama kapalıdır. Görselleri açarsanız görüntü sunucusu ağ adresinizi ve isteğin zamanını görebilir. Güvenilen gönderici tercihleri bu davranışı değiştirebilir.
- Yapay zekâ sağlayıcıları ve asistan bağlantıları isteğe bağlıdır. Yapılandırdığınız hizmet, kullandığınız özelliğe göre ileti içeriğine erişebilir. Dış hizmet kullanmak istemiyorsanız bunları kapalı tutun.
- Yazarken eklenen sınıflandırma etiketi taslak ve gönderilen metnin bir parçasıdır. Şifreleme sağlamaz.
- Yerel OAuth istemci bilgileri kullanıcı profilinde bulunur. Oturum belirteçlerini, parolaları ve özel anahtarları paylaşmayın.

Bu belge kaynak kodundaki davranışı açıklar. Bağımsız güvenlik denetimi veya tüm ağ trafiğinin doğrulanması anlamına gelmez.
