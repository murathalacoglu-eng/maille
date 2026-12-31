# A mailto: link opened from another app.
system-mailto-invalid = Acest link de e-mail nu este valid.
system-mailto-busy = Terminați sau închideți mesajul pe care îl scrieți, apoi deschideți din nou linkul.
system-link-not-found = Maille nu a găsit acest e-mail în conturile dvs.
system-link-not-understood = Maille nu poate deschide acest link.
system-eml-unreadable = Maille nu poate deschide { $name }: nu este un e-mail pe care Maille îl poate citi.
system-eml-too-big = { $name } este prea mare pentru a fi deschis ca e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Deschide
system-notification-archive = Arhivează
system-notification-mark-read = Marchează ca citit
system-notification-trash = Șterge
system-notification-mark-read-failed = Mesajul nu a putut fi marcat ca citit.
system-notification-archive-failed = Mesajul nu a putut fi arhivat.
system-notification-trash-failed = Mesajul nu a putut fi șters.
system-notification-code-copied = Codul de verificare a fost copiat
system-notification-code-failed = Codul nu a putut fi copiat.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille nu poate păstra mesajele netrimise: nu poate citi cheia din portchei. Ieșiți din nou pentru a închide și a le pierde.
        [windows] Maille nu poate păstra mesajele netrimise: nu poate citi cheia din Managerul de acreditări. Ieșiți din nou pentru a închide și a le pierde.
       *[linux] Maille nu poate păstra mesajele netrimise: nu poate citi cheia din inelul de chei. Ieșiți din nou pentru a închide și a le pierde.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Deschiderea la autentificare funcționează din Maille.app.
system-login-item-needs-macos-13 = Deschiderea la autentificare necesită macOS 13 sau o versiune ulterioară.
system-login-item-unavailable = Deschiderea la autentificare nu este disponibilă.
system-login-item-refused-macos = macOS nu a permis deschiderea Maille la autentificare. Verificați Configurări sistem › General › Articole de autentificare.
system-login-item-off-failed = Deschiderea la autentificare nu a putut fi dezactivată.
system-login-item-macos-only = Deschiderea la autentificare este disponibilă deocamdată doar pe macOS.
# Linux.
system-login-item-no-settings-folder = Dosarul de setări nu a fost găsit.
system-login-item-no-program = Fișierul programului Maille nu a fost găsit.
system-login-item-save-failed = Elementul de pornire nu a putut fi salvat.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille nu este instalată pentru acest desktop.
system-mail-app-failed = Maille nu a putut fi setată ca aplicație de e-mail implicită.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = Necitite: { $n }

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille este software liber sub licența GNU General Public License v3.0 sau ulterioară, FĂRĂ NICIO GARANȚIE. Codul sursă se află la linkul de mai jos. Este construită pe GPUI și alte biblioteci open-source, fiecare sub propria licență.
system-about-source-code = Cod sursă
system-about-license = Licență
system-about-changelog = Noutăți

# A mailbox that took more than a minute to load.
system-checking-too-slow = Serverul de e-mail a răspuns prea greu. Reîncărcați pentru a încerca din nou.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Deschide Maille
tray-check = Verifică mesajele noi
tray-quit = Ieși din Maille
tray-still-running = Maille este încă pornită
tray-still-running-detail = Verifică mesajele noi și vă anunță. Deschideți din nou Maille pentru a readuce fereastra sau apăsați { -mod }Q în ea pentru a ieși.
