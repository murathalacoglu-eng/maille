# A mailto: link opened from another app.
system-mailto-invalid = Kjo lidhje emaili nuk është e vlefshme.
system-mailto-busy = Përfundoni ose mbyllni mesazhin që po shkruani, pastaj hapeni lidhjen përsëri.
system-link-not-found = Maille nuk e gjeti këtë email në llogaritë tuaja.
system-link-not-understood = Maille nuk mund ta hapë këtë lidhje.
system-eml-unreadable = Maille nuk mund ta hapë { $name }: nuk është email që Maille mund ta lexojë.
system-eml-too-big = { $name } është shumë i madh për t’u hapur si email.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Hap
system-notification-archive = Arkivo
system-notification-mark-read = Shëno si të lexuar
system-notification-trash = Fshi
system-notification-mark-read-failed = Mesazhi nuk u shënua dot si i lexuar.
system-notification-archive-failed = Mesazhi nuk u arkivua dot.
system-notification-trash-failed = Mesazhi nuk u fshi dot.
system-notification-code-copied = Kodi i verifikimit u kopjua
system-notification-code-failed = Kodi nuk u kopjua dot.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille nuk mund ta ruajë postën tuaj të padërguar: nuk e lexon dot çelësin e saj në Keychain. Mbylleni sërish për ta mbyllur dhe për ta humbur.
        [windows] Maille nuk mund ta ruajë postën tuaj të padërguar: nuk e lexon dot çelësin e saj te Menaxheri i kredencialeve. Mbylleni sërish për ta mbyllur dhe për ta humbur.
       *[linux] Maille nuk mund ta ruajë postën tuaj të padërguar: nuk e lexon dot çelësin e saj te unaza e çelësave. Mbylleni sërish për ta mbyllur dhe për ta humbur.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Hapja në hyrje funksionon nga Maille.app.
system-login-item-needs-macos-13 = Hapja në hyrje kërkon macOS 13 ose më të ri.
system-login-item-unavailable = Hapja në hyrje nuk ofrohet.
system-login-item-refused-macos = macOS nuk e lejoi Maille-n të hapet në hyrje. Kontrolloni System Settings › General › Login Items.
system-login-item-off-failed = Hapja në hyrje nuk u çaktivizua dot.
system-login-item-macos-only = Hapja në hyrje ofrohet për momentin vetëm në macOS.
# Linux.
system-login-item-no-settings-folder = Dosja e preferencave tuaja nuk u gjet.
system-login-item-no-program = Skedari i programit të Maille-s nuk u gjet.
system-login-item-save-failed = Elementi i hyrjes nuk u ruajt dot.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille nuk është instaluar për këtë desktop.
system-mail-app-failed = Maille nuk u bë dot aplikacioni i parazgjedhur i postës.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } të palexuara

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille është softuer i lirë me licencën GNU General Public License v3.0 ose më të re, PA ASNJË GARANCI. Kodi burimor gjendet te lidhja më poshtë. Është ndërtuar mbi GPUI dhe biblioteka të tjera me burim të hapur, secila me licencën e vet.
system-about-source-code = Kodi burimor
system-about-license = Licenca
system-about-changelog = Lista e ndryshimeve

# A mailbox that took more than a minute to load.
system-checking-too-slow = Serveri i postës u vonua shumë të përgjigjej. Ringarkoni për të provuar përsëri.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Hap Maille-n
tray-check = Kontrollo postën
tray-quit = Dil nga Maille
tray-still-running = Maille është ende në punë
tray-still-running-detail = Kontrollon postën dhe ju njofton. Hapeni sërish Maille-n për ta rikthyer dritaren, ose shtypni { -mod }Q në të për të dalë.
