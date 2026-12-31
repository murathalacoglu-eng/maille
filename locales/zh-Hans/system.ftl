# A mailto: link opened from another app.
system-mailto-invalid = 此电子邮件链接无效。
system-mailto-busy = 请完成或关闭你正在撰写的邮件，然后再次打开该链接。
system-link-not-found = Maille 在你的账户中找不到这封邮件。
system-link-not-understood = Maille 无法打开该链接。
system-eml-unreadable = Maille 无法打开 { $name }：它不是 Maille 能读取的邮件。
system-eml-too-big = { $name } 太大，无法作为邮件打开。

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = 打开
system-notification-archive = 归档
system-notification-mark-read = 标记为已读
system-notification-trash = 删除
system-notification-mark-read-failed = 无法将邮件标记为已读。
system-notification-archive-failed = 无法归档邮件。
system-notification-trash-failed = 无法删除邮件。
system-notification-code-copied = 已拷贝验证码
system-notification-code-failed = 无法拷贝验证码。

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille 无法保留你未发送的邮件：它无法读取钥匙串中的密钥。再次退出将会退出并丢失这些邮件。
        [windows] Maille 无法保留你未发送的邮件：它无法读取凭据管理器中的密钥。再次退出将会退出并丢失这些邮件。
       *[linux] Maille 无法保留你未发送的邮件：它无法读取密钥环中的密钥。再次退出将会退出并丢失这些邮件。
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = “登录时打开”需要从 Maille.app 运行。
system-login-item-needs-macos-13 = “登录时打开”需要 macOS 13 或更高版本。
system-login-item-unavailable = “登录时打开”不可用。
system-login-item-refused-macos = macOS 不允许 Maille 在登录时打开。请检查“系统设置 › 通用 › 登录项”。
system-login-item-off-failed = 无法关闭“登录时打开”。
system-login-item-macos-only = “登录时打开”目前仅在 macOS 上可用。
# Linux.
system-login-item-no-settings-folder = 找不到你的设置文件夹。
system-login-item-no-program = 找不到 Maille 的程序文件。
system-login-item-save-failed = 无法存储登录项。

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille 未针对此桌面安装。
system-mail-app-failed = 无法将 Maille 设为默认邮件应用。

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } 封未读

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj。Maille 是采用 GNU General Public License v3.0 或更高版本的自由软件，不提供任何担保。其源代码位于下方链接。它基于 GPUI 及其他开源库构建，各库遵循各自的许可证。
system-about-source-code = 源代码
system-about-license = 许可证
system-about-changelog = 更新日志

# A mailbox that took more than a minute to load.
system-checking-too-slow = 邮件服务器响应时间过长。请重新载入以重试。

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = 打开 Maille
tray-check = 收取邮件
tray-quit = 退出 Maille
tray-still-running = Maille 仍在运行
tray-still-running-detail = 它会收取邮件并通知你。再次打开 Maille 可恢复窗口，在窗口中按 { -mod }Q 可退出。
