# A mailto: link opened from another app.
system-mailto-invalid = Denne e-postlenken er ikke gyldig.
system-mailto-busy = Fullfør eller lukk meldingen du skriver, og åpne så lenken igjen.
system-link-not-found = Maille fant ikke den e-posten i kontoene dine.
system-link-not-understood = Maille kan ikke åpne den lenken.
system-eml-unreadable = Maille kan ikke åpne { $name }: det er ikke en e-post Maille kan lese.
system-eml-too-big = { $name } er for stor til å åpnes som en e-post.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Åpne
system-notification-archive = Arkiver
system-notification-mark-read = Marker som lest
system-notification-trash = Slett
system-notification-mark-read-failed = Kunne ikke markere meldingen som lest.
system-notification-archive-failed = Kunne ikke arkivere meldingen.
system-notification-trash-failed = Kunne ikke slette meldingen.
system-notification-code-copied = Bekreftelseskoden er kopiert
system-notification-code-failed = Kunne ikke kopiere koden.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille kan ikke beholde den usendte e-posten din: den kan ikke lese nøkkelen sin i nøkkelringen. Avslutt igjen for å avslutte og miste den.
        [windows] Maille kan ikke beholde den usendte e-posten din: den kan ikke lese nøkkelen sin i Legitimasjonsbehandling. Avslutt igjen for å avslutte og miste den.
       *[linux] Maille kan ikke beholde den usendte e-posten din: den kan ikke lese nøkkelen sin i nøkkelringen. Avslutt igjen for å avslutte og miste den.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Åpne ved pålogging fungerer fra Maille.app.
system-login-item-needs-macos-13 = Åpne ved pålogging krever macOS 13 eller nyere.
system-login-item-unavailable = Åpne ved pålogging er ikke tilgjengelig.
system-login-item-refused-macos = macOS lot ikke Maille åpnes ved pålogging. Sjekk Systeminnstillinger › Generelt › Påloggingsobjekter.
system-login-item-off-failed = Kunne ikke slå av åpning ved pålogging.
system-login-item-macos-only = Åpne ved pålogging er foreløpig bare tilgjengelig på macOS.
# Linux.
system-login-item-no-settings-folder = Fant ikke innstillingsmappen din.
system-login-item-no-program = Fant ikke programfilen til Maille.
system-login-item-save-failed = Kunne ikke lagre påloggingsobjektet.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille er ikke installert for dette skrivebordet.
system-mail-app-failed = Kunne ikke gjøre Maille til standard e-postprogram.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } uleste

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille er fri programvare under GNU General Public License v3.0 eller nyere, UTEN NOEN SOM HELST GARANTI. Kildekoden finner du via lenken nedenfor. Den er bygget på GPUI og andre bibliotek med åpen kildekode, hvert under sin egen lisens.
system-about-source-code = Kildekode
system-about-license = Lisens
system-about-changelog = Endringslogg

# A mailbox that took more than a minute to load.
system-checking-too-slow = E-posttjeneren brukte for lang tid på å svare. Last inn på nytt for å prøve igjen.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Åpne Maille
tray-check = Se etter e-post
tray-quit = Avslutt Maille
tray-still-running = Maille kjører fortsatt
tray-still-running-detail = Maille ser etter e-post og varsler deg. Åpne Maille igjen for å få vinduet tilbake, eller trykk { -mod }Q i det for å avslutte.
