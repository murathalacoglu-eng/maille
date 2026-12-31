# A mailto: link opened from another app.
system-mailto-invalid = Deze e-maillink is niet geldig.
system-mailto-busy = Maak het bericht dat je schrijft af of sluit het, en open de link dan opnieuw.
system-link-not-found = Maille kon die e-mail niet vinden in je accounts.
system-link-not-understood = Maille kan die link niet openen.
system-eml-unreadable = Maille kan { $name } niet openen: het is geen e-mail die Maille kan lezen.
system-eml-too-big = { $name } is te groot om als e-mail te openen.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Open
system-notification-archive = Archiveer
system-notification-mark-read = Markeer als gelezen
system-notification-trash = Verwijder
system-notification-mark-read-failed = Kan het bericht niet als gelezen markeren.
system-notification-archive-failed = Kan het bericht niet archiveren.
system-notification-trash-failed = Kan het bericht niet verwijderen.
system-notification-code-copied = Verificatiecode gekopieerd
system-notification-code-failed = Kan de code niet kopiëren.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille kan je onverstuurde e-mail niet bewaren: de sleutel in de sleutelhanger is niet leesbaar. Stop nogmaals om te stoppen en de e-mail kwijt te raken.
        [windows] Maille kan je onverstuurde e-mail niet bewaren: de sleutel in Referentiebeheer is niet leesbaar. Stop nogmaals om te stoppen en de e-mail kwijt te raken.
       *[linux] Maille kan je onverstuurde e-mail niet bewaren: de sleutel in de sleutelbos is niet leesbaar. Stop nogmaals om te stoppen en de e-mail kwijt te raken.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Openen bij inloggen werkt vanuit Maille.app.
system-login-item-needs-macos-13 = Openen bij inloggen vereist macOS 13 of nieuwer.
system-login-item-unavailable = Openen bij inloggen is niet beschikbaar.
system-login-item-refused-macos = macOS stond niet toe dat Maille opent bij inloggen. Kijk in Systeeminstellingen › Algemeen › Inlogonderdelen.
system-login-item-off-failed = Kan openen bij inloggen niet uitschakelen.
system-login-item-macos-only = Openen bij inloggen is voorlopig alleen beschikbaar op macOS.
# Linux.
system-login-item-no-settings-folder = Kan je instellingenmap niet vinden.
system-login-item-no-program = Kan het programmabestand van Maille niet vinden.
system-login-item-save-failed = Kan het inlogonderdeel niet bewaren.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille is niet geïnstalleerd voor dit bureaublad.
system-mail-app-failed = Kan Maille niet de standaard-mailapp maken.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } ongelezen

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille is vrije software onder de GNU General Public License v3.0 of later, ZONDER ENIGE GARANTIE. De broncode staat via de link hieronder. Maille is gebouwd op GPUI en andere opensourcebibliotheken, elk onder een eigen licentie.
system-about-source-code = Broncode
system-about-license = Licentie
system-about-changelog = Wijzigingen

# A mailbox that took more than a minute to load.
system-checking-too-slow = De mailserver deed er te lang over om te antwoorden. Laad opnieuw om het nog eens te proberen.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Open Maille
tray-check = Haal e-mail op
tray-quit = Stop Maille
tray-still-running = Maille is nog actief
tray-still-running-detail = Maille haalt e-mail op en stuurt je meldingen. Open Maille opnieuw om het venster terug te halen, of druk daarin op { -mod }Q om te stoppen.
