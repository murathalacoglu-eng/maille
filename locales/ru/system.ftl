# A mailto: link opened from another app.
system-mailto-invalid = Эта ссылка на адрес электронной почты недействительна.
system-mailto-busy = Допишите или закройте письмо, которое сейчас пишете, затем снова откройте ссылку.
system-link-not-found = Maille не нашла это письмо в ваших аккаунтах.
system-link-not-understood = Maille не может открыть эту ссылку.
system-eml-unreadable = Maille не может открыть { $name }: это не письмо, которое Maille умеет читать.
system-eml-too-big = { $name } слишком большой, чтобы открыть его как письмо.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Открыть
system-notification-archive = Архивировать
system-notification-mark-read = Прочитано
system-notification-trash = Удалить
system-notification-mark-read-failed = Не удалось отметить письмо как прочитанное.
system-notification-archive-failed = Не удалось архивировать письмо.
system-notification-trash-failed = Не удалось удалить письмо.
system-notification-code-copied = Код подтверждения скопирован
system-notification-code-failed = Не удалось скопировать код.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille не может сохранить неотправленную почту: не удаётся прочитать её ключ в связке ключей. Выйдите ещё раз, чтобы выйти и потерять её.
        [windows] Maille не может сохранить неотправленную почту: не удаётся прочитать её ключ в диспетчере учетных данных. Выйдите ещё раз, чтобы выйти и потерять её.
       *[linux] Maille не может сохранить неотправленную почту: не удаётся прочитать её ключ в связке ключей. Выйдите ещё раз, чтобы выйти и потерять её.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Открытие при входе работает из Maille.app.
system-login-item-needs-macos-13 = Для открытия при входе нужна macOS 13 или новее.
system-login-item-unavailable = Открытие при входе недоступно.
system-login-item-refused-macos = macOS не разрешила Maille открываться при входе. Проверьте «Системные настройки › Основные › Объекты входа».
system-login-item-off-failed = Не удалось отключить открытие при входе.
system-login-item-macos-only = Открытие при входе пока доступно только в macOS.
# Linux.
system-login-item-no-settings-folder = Не удалось найти папку настроек.
system-login-item-no-program = Не удалось найти файл программы Maille.
system-login-item-save-failed = Не удалось сохранить объект входа.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille не установлена для этого рабочего стола.
system-mail-app-failed = Не удалось сделать Maille почтовым приложением по умолчанию.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = Непрочитанных: { $n }

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille является свободным ПО под лицензией GNU General Public License v3.0 или более поздней, БЕЗ КАКИХ-ЛИБО ГАРАНТИЙ. Исходный код доступен по ссылке ниже. Приложение построено на GPUI и других библиотеках с открытым исходным кодом, каждая под своей лицензией.
system-about-source-code = Исходный код
system-about-license = Лицензия
system-about-changelog = Список изменений

# A mailbox that took more than a minute to load.
system-checking-too-slow = Почтовый сервер слишком долго отвечал. Обновите, чтобы повторить.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Открыть Maille
tray-check = Проверить почту
tray-quit = Завершить Maille
tray-still-running = Maille продолжает работать
tray-still-running-detail = Она проверяет почту и присылает уведомления. Чтобы вернуть окно, откройте Maille снова, а чтобы завершить её, нажмите в нём { -mod }Q.
