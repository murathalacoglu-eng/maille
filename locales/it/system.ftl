# A mailto: link opened from another app.
system-mailto-invalid = Questo link email non è valido.
system-mailto-busy = Completa o chiudi il messaggio che stai scrivendo, poi apri di nuovo il link.
system-link-not-found = Maille non ha trovato quell’email nei tuoi account.
system-link-not-understood = Maille non può aprire quel link.
system-eml-unreadable = Maille non può aprire { $name }: non è un’email che Maille sa leggere.
system-eml-too-big = { $name } è troppo grande per essere aperto come email.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Apri
system-notification-archive = Archivia
system-notification-mark-read = Segna come letto
system-notification-trash = Elimina
system-notification-mark-read-failed = Impossibile segnare il messaggio come letto.
system-notification-archive-failed = Impossibile archiviare il messaggio.
system-notification-trash-failed = Impossibile eliminare il messaggio.
system-notification-code-copied = Codice di verifica copiato
system-notification-code-failed = Impossibile copiare il codice.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille non può conservare la posta non inviata: non riesce a leggere la sua chiave nel Portachiavi. Esci di nuovo per uscire e perderla.
        [windows] Maille non può conservare la posta non inviata: non riesce a leggere la sua chiave in Gestione credenziali. Esci di nuovo per uscire e perderla.
       *[linux] Maille non può conservare la posta non inviata: non riesce a leggere la sua chiave nel portachiavi. Esci di nuovo per uscire e perderla.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = L’apertura al login funziona da Maille.app.
system-login-item-needs-macos-13 = L’apertura al login richiede macOS 13 o successivo.
system-login-item-unavailable = L’apertura al login non è disponibile.
system-login-item-refused-macos = macOS non ha consentito a Maille di aprirsi al login. Controlla Impostazioni di Sistema › Generali › Elementi login.
system-login-item-off-failed = Impossibile disattivare l’apertura al login.
system-login-item-macos-only = Per ora l’apertura al login è disponibile solo su macOS.
# Linux.
system-login-item-no-settings-folder = Impossibile trovare la cartella delle impostazioni.
system-login-item-no-program = Impossibile trovare il file del programma Maille.
system-login-item-save-failed = Impossibile salvare l’elemento di login.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille non è installato per questo desktop.
system-mail-app-failed = Impossibile impostare Maille come app di posta predefinita.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } da leggere

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille è software libero con licenza GNU General Public License v3.0 o successiva, SENZA ALCUNA GARANZIA. Il codice sorgente è al link qui sotto. È costruito su GPUI e altre librerie open source, ciascuna con la propria licenza.
system-about-source-code = Codice sorgente
system-about-license = Licenza
system-about-changelog = Novità

# A mailbox that took more than a minute to load.
system-checking-too-slow = Il server di posta ci ha messo troppo a rispondere. Ricarica per riprovare.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Apri Maille
tray-check = Controlla posta
tray-quit = Esci da Maille
tray-still-running = Maille è ancora attivo
tray-still-running-detail = Controlla la posta e ti avvisa. Apri di nuovo Maille per far tornare la finestra, o premi { -mod }Q al suo interno per uscire.
