# A mailto: link opened from another app.
system-mailto-invalid = Ce lien e-mail n’est pas valide.
system-mailto-busy = Terminez ou fermez le message en cours de rédaction, puis rouvrez le lien.
system-link-not-found = Maille n’a pas trouvé cet e-mail dans vos comptes.
system-link-not-understood = Maille ne peut pas ouvrir ce lien.
system-eml-unreadable = Maille ne peut pas ouvrir { $name } : ce n’est pas un e-mail que Maille sait lire.
system-eml-too-big = { $name } est trop volumineux pour être ouvert comme e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Ouvrir
system-notification-archive = Archiver
system-notification-mark-read = Marquer comme lu
system-notification-trash = Supprimer
system-notification-mark-read-failed = Impossible de marquer le message comme lu.
system-notification-archive-failed = Impossible d’archiver le message.
system-notification-trash-failed = Impossible de supprimer le message.
system-notification-code-copied = Code de vérification copié
system-notification-code-failed = Impossible de copier le code.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille ne peut pas conserver vos messages non envoyés : impossible de lire sa clé dans le trousseau. Quittez à nouveau pour quitter et les perdre.
        [windows] Maille ne peut pas conserver vos messages non envoyés : impossible de lire sa clé dans le Gestionnaire d’identification. Quittez à nouveau pour quitter et les perdre.
       *[linux] Maille ne peut pas conserver vos messages non envoyés : impossible de lire sa clé dans le trousseau. Quittez à nouveau pour quitter et les perdre.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = L’ouverture à la connexion fonctionne depuis Maille.app.
system-login-item-needs-macos-13 = L’ouverture à la connexion nécessite macOS 13 ou ultérieur.
system-login-item-unavailable = L’ouverture à la connexion n’est pas disponible.
system-login-item-refused-macos = macOS n’a pas autorisé Maille à s’ouvrir à la connexion. Vérifiez Réglages Système › Général › Ouverture.
system-login-item-off-failed = Impossible de désactiver l’ouverture à la connexion.
system-login-item-macos-only = L’ouverture à la connexion n’est disponible que sur macOS pour l’instant.
# Linux.
system-login-item-no-settings-folder = Impossible de trouver votre dossier de réglages.
system-login-item-no-program = Impossible de trouver le fichier programme de Maille.
system-login-item-save-failed = Impossible d’enregistrer l’élément d’ouverture.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille n’est pas installé pour ce bureau.
system-mail-app-failed = Impossible de définir Maille comme app de messagerie par défaut.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n ->
        [one] { $n } non lu
       *[other] { $n } non lus
    }

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille est un logiciel libre sous licence GNU General Public License v3.0 ou ultérieure, fourni ABSOLUMENT SANS GARANTIE. Son code source se trouve au lien ci-dessous. Il repose sur GPUI et d’autres bibliothèques open source, chacune sous sa propre licence.
system-about-source-code = Code source
system-about-license = Licence
system-about-changelog = Notes de version

# A mailbox that took more than a minute to load.
system-checking-too-slow = Le serveur de messagerie a mis trop de temps à répondre. Rechargez pour réessayer.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Ouvrir Maille
tray-check = Relever le courrier
tray-quit = Quitter Maille
tray-still-running = Maille est toujours ouvert
tray-still-running-detail = Il relève le courrier et vous prévient. Ouvrez à nouveau Maille pour retrouver la fenêtre, ou appuyez sur { -mod }Q dans celle-ci pour quitter.
