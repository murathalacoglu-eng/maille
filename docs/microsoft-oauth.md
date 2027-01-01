# Microsoft ile giriş

Maille, Microsoft hesabı için tarayıcıda oturum açar. Maille’ye ait bir uygulama kaydı varsa aynı istemci kimliğini kullanabilirsiniz. Son kullanıcı için istemci kimliği derlemeye eklenmişse yerel kuruluma gerek yoktur.

## İlk kurulum

1. [Microsoft Entra yönetim merkezinde](https://entra.microsoft.com/) **Uygulama kayıtları → Yeni kayıt** yolunu izleyin. Uygulama adını Maille yapın. Outlook.com ve Hotmail ile kurumsal Microsoft 365 hesaplarını birlikte desteklemek için tüm kuruluş dizinlerindeki hesapları ve kişisel Microsoft hesaplarını seçin.
2. **Kimlik doğrulaması → Platform ekle → Mobil ve masaüstü uygulamaları** altında yönlendirme adresi olarak `http://localhost` ekleyin ve kaydedin. Maille her girişte geçici bir yerel bağlantı noktası kullanır.
3. Maille, oturum açan kullanıcı adına posta eşitleme (`IMAP.AccessAsUser.All`), gönderme (`SMTP.Send`) ve profil (`User.Read`) izinlerini giriş sırasında ister. **API izinleri** ekranında başlangıçta yalnızca `User.Read` görünebilir. Kuruluş yöneticisinin izinleri önceden incelemesi gerekiyorsa **İzin ekleyin → Microsoft Graph → Temsilci izinleri** altında eksik posta izinlerini tanımlayın. Maille’nin masaüstü oturumu için kullanıcı olmadan çalışan uygulama izinleri gerekmez.
4. Kayıt sayfasındaki **Genel Bakış → Uygulama (istemci) kimliği** değerini kopyalayın. Bu alan bir GUID’dir. Gizli anahtar oluşturmanız gerekmez.
5. Maille’de **Hesap ekle → Microsoft → İstemci kimliğini yapıştır** seçeneğine basın. Tarayıcıda Microsoft hesabınızı seçin ve izinleri onaylayın. Maille posta kutusuna IMAP erişimini kontrol eder.

Kimlik `~/.config/maille/microsoft-client-id.txt` dosyasına yalnızca bir kez yazılır. Windows’ta klasör `%USERPROFILE%\.config\maille` altındadır. Ortam değişkeni, `oauth.env` veya derlemeyle sağlanan geçerli `MAILLE_MICROSOFT_CLIENT_ID` varsa Maille onu kullanır. Sonraki hesaplar için **Microsoft** kartı tarayıcıyı doğrudan açar.

İstemci kimliği dosyasını Maille açıkken elle eklediyseniz taslaklarınızı kaydedip uygulamayı tamamen kapatın ve yeniden açın. Bu yerel ayar kurulum paketine taşınmaz. Dağıtım için derleme sırasında `MAILLE_BUILTIN_MICROSOFT_CLIENT_ID` kullanılabilir. İstemci kimliği oturum açma isteğinde görünür. Bu kimlik tek başına posta kutusu erişimi sağlamaz.

## Dış kullanıcılara açmadan önce

**Markalama ve özellikler** ekranında ana sayfa, kullanım koşulları ve gizlilik bildirimi bağlantılarını kontrol edin. [Yayımcı etki alanı doğrulaması](https://learn.microsoft.com/en-us/entra/identity-platform/howto-configure-publisher-domain) için uygulama kimliğini içeren bir dosya yayımlama yöntemini seçerseniz kimlik herkesçe okunabilir. [Microsoft yayımcı doğrulaması](https://learn.microsoft.com/en-us/entra/identity-platform/publisher-verification-overview) ayrı bir işlemdir. Kuruluşlar doğrulanmamış uygulamalar için yönetici onayı isteyebilir.

## Bağlantı sorunları

- Giriş ekranında yönlendirme hatası çıkarsa platform türünü ve `http://localhost` adresini kontrol edin.
- Tarayıcıda giriş başarılı olduğu halde posta kutusu açılmıyorsa kuruluşunuzun IMAP erişimine izin verip vermediğini kontrol edin. Gönderim için ayrıca SMTP AUTH ilkeleri geçerlidir.

Microsoft’un [masaüstü uygulaması kaydı](https://learn.microsoft.com/en-us/entra/identity-platform/scenario-desktop-app-registration), [dinamik izin isteme](https://learn.microsoft.com/en-us/entra/identity-platform/consent-types-developer), [temsilci izinleri](https://learn.microsoft.com/en-us/graph/permissions-reference#imapaccessasuserall) ve [Exchange Online OAuth izinleri](https://learn.microsoft.com/en-us/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth) belgelerinde ayrıntıları bulabilirsiniz.
