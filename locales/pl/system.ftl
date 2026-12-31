# A mailto: link opened from another app.
system-mailto-invalid = Ten link e-mail jest nieprawidłowy.
system-mailto-busy = Dokończ lub zamknij wiadomość, którą piszesz, a potem otwórz link ponownie.
system-link-not-found = Maille nie znalazła tej wiadomości na Twoich kontach.
system-link-not-understood = Maille nie może otworzyć tego linku.
system-eml-unreadable = Maille nie może otworzyć pliku { $name }: to nie jest e-mail, który potrafi odczytać.
system-eml-too-big = Plik { $name } jest za duży, by otworzyć go jako e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Otwórz
system-notification-archive = Archiwizuj
system-notification-mark-read = Oznacz jako przeczytane
system-notification-trash = Usuń
system-notification-mark-read-failed = Nie udało się oznaczyć wiadomości jako przeczytanej.
system-notification-archive-failed = Nie udało się zarchiwizować wiadomości.
system-notification-trash-failed = Nie udało się usunąć wiadomości.
system-notification-code-copied = Skopiowano kod weryfikacyjny
system-notification-code-failed = Nie udało się skopiować kodu.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille nie może zachować niewysłanej poczty: nie może odczytać swojego klucza z pęku kluczy. Zakończ ponownie, aby zamknąć aplikację i ją utracić.
        [windows] Maille nie może zachować niewysłanej poczty: nie może odczytać swojego klucza z Menedżera poświadczeń. Zakończ ponownie, aby zamknąć aplikację i ją utracić.
       *[linux] Maille nie może zachować niewysłanej poczty: nie może odczytać swojego klucza z bazy kluczy. Zakończ ponownie, aby zamknąć aplikację i ją utracić.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Otwieranie po zalogowaniu działa z Maille.app.
system-login-item-needs-macos-13 = Otwieranie po zalogowaniu wymaga systemu macOS 13 lub nowszego.
system-login-item-unavailable = Otwieranie po zalogowaniu jest niedostępne.
system-login-item-refused-macos = macOS nie pozwolił na otwieranie Nimbry po zalogowaniu. Sprawdź Ustawienia systemowe › Ogólne › Rzeczy otwierane podczas logowania.
system-login-item-off-failed = Nie udało się wyłączyć otwierania po zalogowaniu.
system-login-item-macos-only = Otwieranie po zalogowaniu jest na razie dostępne tylko w macOS.
# Linux.
system-login-item-no-settings-folder = Nie udało się znaleźć folderu ustawień.
system-login-item-no-program = Nie udało się znaleźć pliku programu Nimbry.
system-login-item-save-failed = Nie udało się zapisać elementu logowania.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille nie jest zainstalowana dla tego środowiska pulpitu.
system-mail-app-failed = Nie udało się ustawić Nimbry jako domyślnej aplikacji pocztowej.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = Nieprzeczytane: { $n }

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille jest wolnym oprogramowaniem na licencji GNU General Public License v3.0 lub nowszej, BEZ ŻADNEJ GWARANCJI. Jej kod źródłowy jest dostępny pod linkiem poniżej. Powstała na bazie GPUI i innych bibliotek open source, każdej na własnej licencji.
system-about-source-code = Kod źródłowy
system-about-license = Licencja
system-about-changelog = Lista zmian

# A mailbox that took more than a minute to load.
system-checking-too-slow = Serwer poczty zbyt długo nie odpowiadał. Odśwież, aby spróbować ponownie.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Otwórz Nimbrę
tray-check = Sprawdź pocztę
tray-quit = Zakończ Nimbrę
tray-still-running = Maille nadal działa
tray-still-running-detail = Sprawdza pocztę i powiadamia cię. Otwórz Nimbrę ponownie, aby przywrócić okno, lub naciśnij w nim { -mod }Q, aby ją zakończyć.
