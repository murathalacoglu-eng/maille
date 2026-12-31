# A mailto: link opened from another app.
system-mailto-invalid = This email link is not valid.
system-mailto-busy = Finish or close the message you are writing, then open the link again.
# A link to an email (`maille://message/…`) opened from another app: no account has that
# email, or the link is not one this version reads.
system-link-not-found = Maille couldn't find that email in your accounts.
system-link-not-understood = Maille can't open that link.
# An .eml file opened from the file manager, or a message attached to another, that
# can't be shown. { $name } is the file's name.
system-eml-unreadable = Maille can't open { $name }: it isn't an email Maille can read.
system-eml-too-big = { $name } is too big to open as an email.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Open
system-notification-archive = Archive
system-notification-mark-read = Mark as Read
system-notification-trash = Delete
system-notification-mark-read-failed = Could not mark the message as read.
system-notification-archive-failed = Could not archive the message.
system-notification-trash-failed = Could not delete the message.
# Said once the Copy code button of a new mail's notification was clicked.
system-notification-code-copied = Verification code copied
system-notification-code-failed = Could not copy the code.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille can’t keep your unsent mail: it can’t read its Keychain key. Quit again to quit and lose it.
        [windows] Maille can’t keep your unsent mail: it can’t read its Credential Manager key. Quit again to quit and lose it.
       *[linux] Maille can’t keep your unsent mail: it can’t read its keyring key. Quit again to quit and lose it.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Open at login works from Maille.app.
system-login-item-needs-macos-13 = Open at login needs macOS 13 or later.
system-login-item-unavailable = Open at login is not available.
system-login-item-refused-macos = macOS did not allow Maille to open at login. Check System Settings › General › Login Items.
system-login-item-off-failed = Could not turn off opening at login.
system-login-item-macos-only = Open at login is only available on macOS for now.
# Linux.
system-login-item-no-settings-folder = Could not find your settings folder.
system-login-item-no-program = Could not find Maille's program file.
system-login-item-save-failed = Could not save the login item.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille is not installed for this desktop.
system-mail-app-failed = Could not make Maille the default mail app.

# Windows: what the taskbar button's badge says to a screen reader, and the tray icon's tooltip, under Maille; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } unread

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille is free software under the GNU General Public License v3.0 or later, with ABSOLUTELY NO WARRANTY. Its source is at the link below. It's built on GPUI and other open-source libraries, each under its own license.
system-about-source-code = Source code
system-about-license = License
system-about-changelog = Changelog

# A mailbox that took more than a minute to load.
system-checking-too-slow = The mail server took too long to answer. Reload to try again.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Open Maille
tray-check = Check for Mail
tray-quit = Quit Maille

# Linux, on a desktop with no tray: a notification, the first time the window is closed.
tray-still-running = Maille is still running
tray-still-running-detail = It checks for mail and notifies you. Open Maille again to bring the window back, or press { -mod }Q in it to quit.
