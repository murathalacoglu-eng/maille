# A mailto: link opened from another app.
system-mailto-invalid = Dette e-maillink er ikke gyldigt.
system-mailto-busy = Gør den besked, du skriver, færdig, eller luk den, og åbn så linket igen.
system-link-not-found = Maille kunne ikke finde den e-mail i dine konti.
system-link-not-understood = Maille kan ikke åbne det link.
system-eml-unreadable = Maille kan ikke åbne { $name }: det er ikke en e-mail, Maille kan læse.
system-eml-too-big = { $name } er for stor til at blive åbnet som en e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Åbn
system-notification-archive = Arkiver
system-notification-mark-read = Marker som læst
system-notification-trash = Slet
system-notification-mark-read-failed = Kunne ikke markere beskeden som læst.
system-notification-archive-failed = Kunne ikke arkivere beskeden.
system-notification-trash-failed = Kunne ikke slette beskeden.
system-notification-code-copied = Bekræftelseskoden er kopieret
system-notification-code-failed = Kunne ikke kopiere koden.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille kan ikke gemme din usendte mail: den kan ikke læse sin nøgle i nøgleringen. Afslut igen for at afslutte og miste den.
        [windows] Maille kan ikke gemme din usendte mail: den kan ikke læse sin nøgle i Legitimationsstyring. Afslut igen for at afslutte og miste den.
       *[linux] Maille kan ikke gemme din usendte mail: den kan ikke læse sin nøgle i nøgleringen. Afslut igen for at afslutte og miste den.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Åbn ved login virker fra Maille.app.
system-login-item-needs-macos-13 = Åbn ved login kræver macOS 13 eller nyere.
system-login-item-unavailable = Åbn ved login er ikke tilgængelig.
system-login-item-refused-macos = macOS tillod ikke Maille at åbne ved login. Tjek Systemindstillinger › Generelt › Login-emner.
system-login-item-off-failed = Kunne ikke slå åbning ved login fra.
system-login-item-macos-only = Åbn ved login findes indtil videre kun på macOS.
# Linux.
system-login-item-no-settings-folder = Kunne ikke finde din indstillingsmappe.
system-login-item-no-program = Kunne ikke finde Mailles programfil.
system-login-item-save-failed = Kunne ikke gemme login-emnet.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille er ikke installeret til dette skrivebord.
system-mail-app-failed = Kunne ikke gøre Maille til standardmailprogram.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } ulæste

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille er fri software under GNU General Public License v3.0 eller nyere, UDEN NOGEN FORM FOR GARANTI. Kildekoden findes via linket nedenfor. Den er bygget på GPUI og andre open source-biblioteker, hver under sin egen licens.
system-about-source-code = Kildekode
system-about-license = Licens
system-about-changelog = Ændringslog

# A mailbox that took more than a minute to load.
system-checking-too-slow = Mailserveren var for længe om at svare. Genindlæs for at prøve igen.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Åbn Maille
tray-check = Tjek for ny mail
tray-quit = Slut Maille
tray-still-running = Maille kører stadig
tray-still-running-detail = Maille tjekker for ny mail og giver dig besked. Åbn Maille igen for at få vinduet tilbage, eller tryk på { -mod }Q i det for at slutte.
