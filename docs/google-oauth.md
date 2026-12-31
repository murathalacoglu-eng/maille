# Google ile giriş

## Bir defalık geliştirici kurulumu

1. [Google Cloud Console](https://console.cloud.google.com/) içinde Maille için bir proje oluşturun. Gmail API’yi etkinleştirin. Profil fotoğrafı desteği için People API’yi de etkinleştirebilirsiniz.
2. Google Auth Platform üzerinde uygulama bilgilerini, hedef kitleyi ve test kullanıcılarını tanımlayın. Geliştirme aşamasında kendi test hesabınızı ekleyin.
3. İstemciler sayfasında **Desktop app** türünde bir OAuth istemcisi oluşturup JSON dosyasını indirin. Web uygulaması için oluşturulan istemci bu akışta çalışmaz.
4. Windows PowerShell içinde proje klasöründen `./scripts/setup-google.ps1` çalıştırıp indirdiğiniz dosyayı seçin. Betik mevcut bir yapılandırmanın üzerine yazmaz. Diğer platformlarda JSON’u kullanıcıya özel okuma izniyle `~/.config/maille/google-oauth.json` konumuna yerleştirin.
5. Maille’yi yeniden başlatın. **Hesap ekle → Google** seçeneği sistem tarayıcısını açar. Test hesabınızı seçip izinleri onaylayın. OAuth istemcisi ayarlı olduğunda uygulama şifresi gerekmez.

## Kimlik bilgileri

İstemci dosyası yalnızca bu bilgisayardaki kullanıcı profiline kaydedilir. JSON’u veya kullanıcıların oturum belirteçlerini depoya eklemeyin. Maille bir yönlendirme ya da belirteç adresini JSON’dan almaz. Oturum geçici bir yerel port, OAuth state ve PKCE S256 ile doğrulanır. Yenileme belirteci sistemin kimlik bilgisi deposuna yazılır.

Sırasıyla `MAILLE_GOOGLE_CLIENT_ID` ve `MAILLE_GOOGLE_CLIENT_SECRET` ortam değişkeni çifti, yerel JSON, aynı klasördeki `oauth.env` ve derlemede sağlanan `MAILLE_BUILTIN_GOOGLE_CLIENT_ID` ile `MAILLE_BUILTIN_GOOGLE_CLIENT_SECRET` çifti kullanılır. Dağıtım derlemesi istemciyi içerirse son kullanıcıların JSON kurmasına gerek kalmaz. Bir masaüstü uygulamasının içine gömülen istemci bilgilerini gizli tutabileceğinizi varsaymayın.

Girişte `gmail.modify` ve `userinfo.profile` istenir. Kalıcı silme için ayrıca genişletilmiş posta erişimi istenebilir. Genel dağıtım öncesinde Google’ın kısıtlı Gmail izinleri için doğrulama gerekliliklerini inceleyin.

[Google masaüstü OAuth kılavuzu](https://developers.google.com/identity/protocols/oauth2/native-app) · [Gmail izin kapsamları](https://developers.google.com/workspace/gmail/api/auth/scopes)
