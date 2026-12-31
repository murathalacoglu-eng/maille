# A mailto: link opened from another app.
system-mailto-invalid = Tämä sähköpostilinkki ei ole kelvollinen.
system-mailto-busy = Viimeistele tai sulje kirjoittamasi viesti ja avaa linkki sitten uudelleen.
system-link-not-found = Maille ei löytänyt sitä sähköpostia tileiltäsi.
system-link-not-understood = Maille ei voi avata sitä linkkiä.
system-eml-unreadable = Maille ei voi avata tiedostoa { $name }: se ei ole sähköposti, jota Maille osaa lukea.
system-eml-too-big = { $name } on liian suuri avattavaksi sähköpostina.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Avaa
system-notification-archive = Arkistoi
system-notification-mark-read = Merkitse luetuksi
system-notification-trash = Poista
system-notification-mark-read-failed = Viestiä ei voitu merkitä luetuksi.
system-notification-archive-failed = Viestiä ei voitu arkistoida.
system-notification-trash-failed = Viestiä ei voitu poistaa.
system-notification-code-copied = Vahvistuskoodi kopioitu
system-notification-code-failed = Koodia ei voitu kopioida.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille ei voi säilyttää lähettämättömiä viestejäsi, koska se ei voi lukea avaintaan Avainnipusta. Lopeta uudelleen, niin lopetat ja ne katoavat.
        [windows] Maille ei voi säilyttää lähettämättömiä viestejäsi, koska se ei voi lukea avaintaan Tunnistetietojen hallinnasta. Lopeta uudelleen, niin lopetat ja ne katoavat.
       *[linux] Maille ei voi säilyttää lähettämättömiä viestejäsi, koska se ei voi lukea avaintaan avainnipusta. Lopeta uudelleen, niin lopetat ja ne katoavat.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Avaaminen sisäänkirjautuessa toimii Maille.app-paketista.
system-login-item-needs-macos-13 = Avaaminen sisäänkirjautuessa vaatii macOS 13:n tai uudemman.
system-login-item-unavailable = Avaaminen sisäänkirjautuessa ei ole käytettävissä.
system-login-item-refused-macos = macOS ei sallinut Maillen avautua sisäänkirjautuessa. Tarkista Järjestelmäasetukset › Yleiset › Sisäänkirjautumisen kohteet.
system-login-item-off-failed = Avaamista sisäänkirjautuessa ei voitu laittaa pois päältä.
system-login-item-macos-only = Avaaminen sisäänkirjautuessa on toistaiseksi käytettävissä vain macOS:ssä.
# Linux.
system-login-item-no-settings-folder = Asetuskansiotasi ei löytynyt.
system-login-item-no-program = Maillen ohjelmatiedostoa ei löytynyt.
system-login-item-save-failed = Sisäänkirjautumisen kohdetta ei voitu tallentaa.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maillea ei ole asennettu tälle työpöydälle.
system-mail-app-failed = Maillea ei voitu asettaa oletussähköpostisovellukseksi.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } lukematonta

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille on vapaa ohjelmisto, jonka lisenssi on GNU General Public License v3.0 tai uudempi, EHDOTTOMASTI ILMAN TAKUUTA. Sen lähdekoodi löytyy alla olevasta linkistä. Se on rakennettu GPUI:n ja muiden avoimen lähdekoodin kirjastojen varaan, joilla kullakin on oma lisenssinsä.
system-about-source-code = Lähdekoodi
system-about-license = Lisenssi
system-about-changelog = Muutosloki

# A mailbox that took more than a minute to load.
system-checking-too-slow = Sähköpostipalvelimen vastaus kesti liian kauan. Lataa uudelleen yrittääksesi taas.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Avaa Maille
tray-check = Tarkista uudet viestit
tray-quit = Lopeta Maille
tray-still-running = Maille on yhä käynnissä
tray-still-running-detail = Se tarkistaa uudet viestit ja ilmoittaa sinulle. Tuo ikkuna takaisin avaamalla Maille uudelleen tai lopeta painamalla ikkunassa { -mod }Q.
