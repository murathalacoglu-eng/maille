# A mailto: link opened from another app.
system-mailto-invalid = Це посилання на ел. пошту недійсне.
system-mailto-busy = Завершіть або закрийте лист, який пишете, а потім знову відкрийте посилання.
system-link-not-found = Maille не знайшла цей лист у ваших облікових записах.
system-link-not-understood = Maille не може відкрити це посилання.
system-eml-unreadable = Maille не може відкрити { $name }: це не лист, який Maille вміє читати.
system-eml-too-big = { $name } завеликий, щоб відкрити його як лист.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Відкрити
system-notification-archive = Архівувати
system-notification-mark-read = Позначити прочитаним
system-notification-trash = Видалити
system-notification-mark-read-failed = Не вдалося позначити лист прочитаним.
system-notification-archive-failed = Не вдалося архівувати лист.
system-notification-trash-failed = Не вдалося видалити лист.
system-notification-code-copied = Код підтвердження скопійовано
system-notification-code-failed = Не вдалося скопіювати код.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille не може зберегти ваші ненадіслані листи: не вдається прочитати її ключ у Зв’язці ключів. Вийдіть ще раз, щоб вийти й утратити їх.
        [windows] Maille не може зберегти ваші ненадіслані листи: не вдається прочитати її ключ у Диспетчері облікових даних. Вийдіть ще раз, щоб вийти й утратити їх.
       *[linux] Maille не може зберегти ваші ненадіслані листи: не вдається прочитати її ключ у в’язці ключів. Вийдіть ще раз, щоб вийти й утратити їх.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Відкриття під час входу працює з Maille.app.
system-login-item-needs-macos-13 = Для відкриття під час входу потрібна macOS 13 або новіша.
system-login-item-unavailable = Відкриття під час входу недоступне.
system-login-item-refused-macos = macOS не дозволила Maille відкриватися під час входу. Перевірте «Системні параметри › Загальні › Об’єкти входу».
system-login-item-off-failed = Не вдалося вимкнути відкриття під час входу.
system-login-item-macos-only = Відкриття під час входу поки доступне лише на macOS.
# Linux.
system-login-item-no-settings-folder = Не вдалося знайти папку ваших налаштувань.
system-login-item-no-program = Не вдалося знайти файл програми Maille.
system-login-item-save-failed = Не вдалося зберегти об’єкт входу.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille не встановлено для цього робочого столу.
system-mail-app-failed = Не вдалося зробити Maille поштовою програмою за замовчуванням.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = Непрочитаних: { $n }

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille є вільним програмним забезпеченням за ліцензією GNU General Public License v3.0 або новішою, БЕЗ БУДЬ-ЯКИХ ГАРАНТІЙ. Її вихідний код доступний за посиланням нижче. Вона побудована на GPUI та інших бібліотеках з відкритим кодом, кожна з яких має власну ліцензію.
system-about-source-code = Вихідний код
system-about-license = Ліцензія
system-about-changelog = Журнал змін

# A mailbox that took more than a minute to load.
system-checking-too-slow = Поштовий сервер відповідав задовго. Оновіть, щоб спробувати ще раз.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Відкрити Maille
tray-check = Перевірити пошту
tray-quit = Вийти з Maille
tray-still-running = Maille досі працює
tray-still-running-detail = Вона перевіряє пошту й надсилає сповіщення. Щоб повернути вікно, відкрийте Maille знову, а щоб вийти з неї, натисніть у ньому { -mod }Q.
