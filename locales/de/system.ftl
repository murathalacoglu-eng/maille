# A mailto: link opened from another app.
system-mailto-invalid = Dieser E-Mail-Link ist ungültig.
system-mailto-busy = Schließ zuerst die Nachricht ab, die du gerade schreibst, und öffne den Link dann erneut.
system-link-not-found = Maille hat diese E-Mail in deinen Konten nicht gefunden.
system-link-not-understood = Maille kann diesen Link nicht öffnen.
system-eml-unreadable = Maille kann { $name } nicht öffnen: Es ist keine E-Mail, die Maille lesen kann.
system-eml-too-big = { $name } ist zu groß, um als E-Mail geöffnet zu werden.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Öffnen
system-notification-archive = Archivieren
system-notification-mark-read = Als gelesen markieren
system-notification-trash = Löschen
system-notification-mark-read-failed = Die Nachricht konnte nicht als gelesen markiert werden.
system-notification-archive-failed = Die Nachricht konnte nicht archiviert werden.
system-notification-trash-failed = Die Nachricht konnte nicht gelöscht werden.
system-notification-code-copied = Bestätigungscode kopiert
system-notification-code-failed = Der Code konnte nicht kopiert werden.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille kann deine ungesendeten E-Mails nicht behalten: Der Schlüssel im Schlüsselbund ist nicht lesbar. Beende erneut, um sie zu verwerfen.
        [windows] Maille kann deine ungesendeten E-Mails nicht behalten: Der Schlüssel in der Anmeldeinformationsverwaltung ist nicht lesbar. Beende erneut, um sie zu verwerfen.
       *[linux] Maille kann deine ungesendeten E-Mails nicht behalten: Der Schlüssel im Schlüsselbund ist nicht lesbar. Beende erneut, um sie zu verwerfen.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = „Bei Anmeldung öffnen“ funktioniert nur mit Maille.app.
system-login-item-needs-macos-13 = „Bei Anmeldung öffnen“ erfordert macOS 13 oder neuer.
system-login-item-unavailable = „Bei Anmeldung öffnen“ ist nicht verfügbar.
system-login-item-refused-macos = macOS hat Maille das Öffnen bei der Anmeldung nicht erlaubt. Sieh in Systemeinstellungen › Allgemein › Anmeldeobjekte nach.
system-login-item-off-failed = Öffnen bei der Anmeldung konnte nicht ausgeschaltet werden.
system-login-item-macos-only = „Bei Anmeldung öffnen“ gibt es vorerst nur auf macOS.
# Linux.
system-login-item-no-settings-folder = Dein Einstellungsordner wurde nicht gefunden.
system-login-item-no-program = Mailles Programmdatei wurde nicht gefunden.
system-login-item-save-failed = Das Anmeldeobjekt konnte nicht gespeichert werden.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille ist für diesen Desktop nicht installiert.
system-mail-app-failed = Maille konnte nicht als Standard-E-Mail-App festgelegt werden.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } ungelesen

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille ist freie Software unter der GNU General Public License v3.0 oder neuer, OHNE JEGLICHE GEWÄHRLEISTUNG. Der Quellcode ist unter dem Link unten zu finden. Maille basiert auf GPUI und anderen Open-Source-Bibliotheken, jede unter ihrer eigenen Lizenz.
system-about-source-code = Quellcode
system-about-license = Lizenz
system-about-changelog = Änderungsprotokoll

# A mailbox that took more than a minute to load.
system-checking-too-slow = Der Mailserver hat zu lange nicht geantwortet. Neu laden, um es erneut zu versuchen.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Maille öffnen
tray-check = Nach neuen E-Mails sehen
tray-quit = Maille beenden
tray-still-running = Maille läuft weiter
tray-still-running-detail = Maille sieht nach neuen E-Mails und benachrichtigt dich. Öffne Maille erneut, um das Fenster zurückzuholen, oder drücke darin { -mod }Q, um Maille zu beenden.
