# A mailto: link opened from another app.
system-mailto-invalid = Ez az e-mail-hivatkozás nem érvényes.
system-mailto-busy = Fejezze be vagy zárja be az éppen írt üzenetet, majd nyissa meg újra a hivatkozást.
system-link-not-found = A Maille nem találta ezt az e-mailt a fiókjaiban.
system-link-not-understood = A Maille nem tudja megnyitni ezt a hivatkozást.
system-eml-unreadable = A Maille nem tudja megnyitni ezt: { $name }. Ez nem olyan e-mail, amelyet el tud olvasni.
system-eml-too-big = { $name } túl nagy ahhoz, hogy e-mailként megnyíljon.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Megnyitás
system-notification-archive = Archiválás
system-notification-mark-read = Olvasottnak jelölés
system-notification-trash = Törlés
system-notification-mark-read-failed = Nem sikerült olvasottnak jelölni az üzenetet.
system-notification-archive-failed = Nem sikerült archiválni az üzenetet.
system-notification-trash-failed = Nem sikerült törölni az üzenetet.
system-notification-code-copied = Ellenőrző kód kimásolva
system-notification-code-failed = Nem sikerült kimásolni a kódot.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] A Maille nem tudja megőrizni az el nem küldött leveleit: nem tudja beolvasni a kulcsát a kulcskarikából. Lépjen ki újra, ha kilépne, és elvetné őket.
        [windows] A Maille nem tudja megőrizni az el nem küldött leveleit: nem tudja beolvasni a kulcsát a Hitelesítőadat-kezelőből. Lépjen ki újra, ha kilépne, és elvetné őket.
       *[linux] A Maille nem tudja megőrizni az el nem küldött leveleit: nem tudja beolvasni a kulcsát a kulcstartóból. Lépjen ki újra, ha kilépne, és elvetné őket.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = A bejelentkezéskor való megnyitás a Maille.app alkalmazásból működik.
system-login-item-needs-macos-13 = A bejelentkezéskor való megnyitáshoz macOS 13 vagy újabb kell.
system-login-item-unavailable = A bejelentkezéskor való megnyitás nem érhető el.
system-login-item-refused-macos = A macOS nem engedte, hogy a Maille bejelentkezéskor megnyíljon. Nézze meg itt: Rendszerbeállítások › Általános › Bejelentkezési elemek.
system-login-item-off-failed = Nem sikerült kikapcsolni a bejelentkezéskor való megnyitást.
system-login-item-macos-only = A bejelentkezéskor való megnyitás egyelőre csak macOS-en érhető el.
# Linux.
system-login-item-no-settings-folder = Nem található a beállítások mappája.
system-login-item-no-program = Nem található a Maille programfájlja.
system-login-item-save-failed = Nem sikerült menteni a bejelentkezési elemet.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = A Maille nincs telepítve ehhez az asztali környezethez.
system-mail-app-failed = Nem sikerült a Nimbrát alapértelmezett levelezőalkalmazássá tenni.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } olvasatlan

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. A Maille szabad szoftver a GNU General Public License v3.0 vagy újabb licenc alatt, SEMMIFÉLE GARANCIA NÉLKÜL. A forráskódja az alábbi hivatkozáson érhető el. A GPUI és más nyílt forráskódú könyvtárak alapján készült, amelyek mindegyike saját licenc alá tartozik.
system-about-source-code = Forráskód
system-about-license = Licenc
system-about-changelog = Változásnapló

# A mailbox that took more than a minute to load.
system-checking-too-slow = A levelezőszerver túl sokáig nem válaszolt. Töltse újra a próbálkozáshoz.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = A Maille megnyitása
tray-check = Levelek ellenőrzése
tray-quit = Kilépés a Nimbrából
tray-still-running = A Maille továbbra is fut
tray-still-running-detail = Ellenőrzi a leveleket és értesíti Önt. Az ablak visszahozásához nyissa meg újra a Nimbrát, a kilépéshez pedig nyomja meg benne a { -mod }Q billentyűket.
