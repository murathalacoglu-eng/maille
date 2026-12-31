# A mailto: link opened from another app.
system-mailto-invalid = E-postlänken är inte giltig.
system-mailto-busy = Avsluta eller stäng meddelandet du skriver och öppna sedan länken igen.
system-link-not-found = Maille hittade inte det mejlet i dina konton.
system-link-not-understood = Maille kan inte öppna den länken.
system-eml-unreadable = Maille kan inte öppna { $name }: det är inte ett mejl som Maille kan läsa.
system-eml-too-big = { $name } är för stor för att öppnas som ett mejl.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Öppna
system-notification-archive = Arkivera
system-notification-mark-read = Markera som läst
system-notification-trash = Radera
system-notification-mark-read-failed = Det gick inte att markera meddelandet som läst.
system-notification-archive-failed = Det gick inte att arkivera meddelandet.
system-notification-trash-failed = Det gick inte att radera meddelandet.
system-notification-code-copied = Verifieringskoden har kopierats
system-notification-code-failed = Det gick inte att kopiera koden.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille kan inte spara din oskickade e-post: appen kan inte läsa nyckeln i nyckelringen. Avsluta igen för att avsluta och förlora den.
        [windows] Maille kan inte spara din oskickade e-post: appen kan inte läsa nyckeln i Autentiseringshanteraren. Avsluta igen för att avsluta och förlora den.
       *[linux] Maille kan inte spara din oskickade e-post: appen kan inte läsa nyckeln i nyckelringen. Avsluta igen för att avsluta och förlora den.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Öppna vid inloggning fungerar från Maille.app.
system-login-item-needs-macos-13 = Öppna vid inloggning kräver macOS 13 eller senare.
system-login-item-unavailable = Öppna vid inloggning är inte tillgängligt.
system-login-item-refused-macos = macOS tillät inte att Maille öppnas vid inloggning. Kontrollera Systeminställningar › Allmänt › Inloggningsobjekt.
system-login-item-off-failed = Det gick inte att stänga av öppning vid inloggning.
system-login-item-macos-only = Öppna vid inloggning finns bara på macOS just nu.
# Linux.
system-login-item-no-settings-folder = Det gick inte att hitta din inställningsmapp.
system-login-item-no-program = Det gick inte att hitta Mailles programfil.
system-login-item-save-failed = Det gick inte att spara inloggningsobjektet.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille är inte installerat för det här skrivbordet.
system-mail-app-failed = Det gick inte att göra Maille till standardapp för e-post.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } olästa

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille är fri programvara under GNU General Public License v3.0 eller senare, UTAN NÅGRA SOM HELST GARANTIER. Källkoden finns via länken nedan. Den bygger på GPUI och andra bibliotek med öppen källkod, vart och ett under sin egen licens.
system-about-source-code = Källkod
system-about-license = Licens
system-about-changelog = Ändringslogg

# A mailbox that took more than a minute to load.
system-checking-too-slow = E-postservern tog för lång tid på sig att svara. Läs in igen för att försöka på nytt.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Öppna Maille
tray-check = Hämta ny post
tray-quit = Avsluta Maille
tray-still-running = Maille körs fortfarande
tray-still-running-detail = Maille hämtar ny post och meddelar dig. Öppna Maille igen för att få tillbaka fönstret, eller tryck på { -mod }Q i det för att avsluta.
