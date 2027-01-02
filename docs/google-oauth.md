# Google ile giriş

## Bir defalık geliştirici kurulumu

1. [Google Cloud Console](https://console.cloud.google.com/) içinde Maille için bir proje oluşturun. Önceki sürümlerden kalan Gmail API hesapları için Gmail API’yi etkin tutun. Profil fotoğrafı desteği için People API’yi de etkinleştirebilirsiniz.
2. Google Auth Platform üzerinde uygulama bilgilerini, hedef kitleyi ve test kullanıcılarını tanımlayın. Geliştirme aşamasında kendi test hesabınızı ekleyin.
3. İstemciler sayfasında **Desktop app** türünde bir OAuth istemcisi oluşturup JSON dosyasını indirin. Web uygulaması için oluşturulan istemci bu akışta çalışmaz.
4. Maille 0.1.94 veya sonrasında **Hesap ekle → Google → Google JSON dosyasını seç** yolunu izleyin. Kendi projenizin indirdiğiniz JSON dosyasını açın. Maille istemci bilgilerini kullanıcı profilindeki `~/.config/maille/google-oauth.json` dosyasına kaydeder. Mevcut dosyanın üzerine yazmaz.
5. Sistem tarayıcısında Google hesabınızı seçip izinleri onaylayın. Sonraki hesaplar için **Hesap ekle → Google** doğrudan tarayıcıyı açar. Uygulama şifresi gerekmez.

Windows’ta kurulumdan önce bilgisayarı hazırlamak için isteğe bağlı olarak proje klasöründe PowerShell ile `./scripts/setup-google.ps1` çalıştırabilirsiniz. Betik çalışırken Maille açıksa uygulamayı yeniden başlatın.

## Kimlik bilgileri

İstemci dosyası yalnızca bu bilgisayardaki kullanıcı profiline kaydedilir. JSON’u veya kullanıcıların oturum belirteçlerini depoya eklemeyin. Maille bir yönlendirme ya da belirteç adresini JSON’dan almaz. Oturum geçici bir yerel port, OAuth state ve PKCE S256 ile doğrulanır. Yenileme belirteci sistemin kimlik bilgisi deposuna yazılır.

Sırasıyla `MAILLE_GOOGLE_CLIENT_ID` ve `MAILLE_GOOGLE_CLIENT_SECRET` ortam değişkeni çifti, yerel JSON, aynı klasördeki `oauth.env` ve derlemede sağlanan `MAILLE_BUILTIN_GOOGLE_CLIENT_ID` ile `MAILLE_BUILTIN_GOOGLE_CLIENT_SECRET` çifti kullanılır. Dağıtım derlemesi istemciyi içerirse son kullanıcıların JSON kurmasına gerek kalmaz. Bir masaüstü uygulamasının içine gömülen istemci bilgilerini gizli tutabileceğinizi varsaymayın.

## Posta bağlantısı

0.5.1 ile masaüstünde eklenen Google hesapları tarayıcıda OAuth ile doğrulanır. Maille, kimlik ve profil için `openid`, `userinfo.email` ve `userinfo.profile` kapsamlarını, [IMAP ve SMTP için Google’ın istediği](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) `https://mail.google.com/` kapsamını ister. Bu izin kalıcı silmeyi de kapsar. Genel dağıtımdan önce Google Auth Platform'da tam posta kapsamının inceleme durumunu kontrol edin.

Maille posta alırken `imap.gmail.com:993`, gönderirken `smtp.gmail.com:465` adreslerine TLS ile bağlanır. Kimlik doğrulamada XOAUTH2 kullanılır. Google'ın doğruladığı adres ile sunucuların eşleşmesi gerekir. Bağlantı bilgilerini Ayarlar → Hesaplar altında kontrol edebilirsiniz.

Eski Gmail API hesapları kendi ileti kimliklerini ve bağlantılarını korur. Hesabı yeniden eklemeniz gerekiyorsa yerel arşivleri ve gönderilmemiş iletileri önce yedekleyin. IMAP yalnızca sunucunun gösterdiği klasörleri eşitler. Gizli etiketli bir ileti farklı bir görünür klasörde de yer alabilir.

[Google masaüstü OAuth kılavuzu](https://developers.google.com/identity/protocols/oauth2/native-app) · [Gmail izin kapsamları](https://developers.google.com/workspace/gmail/api/auth/scopes)

## Git ile yayınlama

Bu depoda yalnızca uygulama kodu ve örnek değerler bulunmalıdır. Google’dan indirilen JSON dosyalarını ve oturum belirteçlerini kullanıcı profilinde saklayın. Windows kurulumunu veya günlükleri bir kaynak kodu arşivine eklemeyin. Başka bir dağıtım, kendi Desktop app istemcisini oluşturmalıdır. Masaüstü istemcisi kimlikleri dağıtıldığında kopyalanabilir. PKCE oturum açma akışını korur, dağıtılan bir uygulamanın kimliğinin kopyalanmasını önleyemez.

`python scripts/check-google-credentials.py` Git dizinine eklenen dosyaları, `python scripts/check-google-credentials.py --tree HEAD` son commit’in dosyalarını tarar. İnceleme yerel olarak yapılır. Denetim, olası bir eşleşmenin türünü ve Git nesne kimliğinin başını yazdırır. Nesneyi bulmak için `git ls-files --stage` veya `git rev-list --objects HEAD` çıktısını yerelde filtreleyin. İçerikleri paylaşmayın.

Her yeni klonda Python 3 bulunan bir ortamda mevcut Git kancalarını koruyarak şu komutları ilgili kancaya ekleyin. Git Bash için dosya başına `#!/bin/sh` ekleyin ve kancalara çalıştırma izni verin.

- `.git/hooks/pre-commit` içinde `python scripts/check-google-credentials.py || exit 1`
- `.git/hooks/pre-push` içinde `python scripts/check-google-credentials.py --pre-push || exit 1`

Gönderim denetimi Git’in standart girdisinden güncellemeleri okur. Birden fazla kanca bu girdiyi kullanacaksa her birine aynı satırları iletin. Yeni bir dala ilk gönderimde tüm erişilebilir geçmiş, mevcut bir dala gönderimde yeni nesneler taranır. İmzalı arşivlerin, sıkıştırılmış kurulum dosyalarının veya farklı biçimde kodlanmış sırların tespit edilmesi garanti edilmez. Yerel kancalar atlanabilir. Gerçek bir anahtar yayımlandıysa ilgili sağlayıcıda anahtarı değiştirin ve sızıntının kapsamını inceleyin.
