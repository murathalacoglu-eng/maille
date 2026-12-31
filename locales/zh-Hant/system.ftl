# A mailto: link opened from another app.
system-mailto-invalid = 此電子郵件連結無效。
system-mailto-busy = 請先完成或關閉你正在撰寫的郵件，然後再次打開連結。
system-link-not-found = Maille 在你的帳號中找不到這封郵件。
system-link-not-understood = Maille 無法開啟該連結。
system-eml-unreadable = Maille 無法開啟 { $name }：它不是 Maille 能讀取的郵件。
system-eml-too-big = { $name } 太大，無法作為郵件開啟。

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = 打開
system-notification-archive = 封存
system-notification-mark-read = 標示為已讀
system-notification-trash = 刪除
system-notification-mark-read-failed = 無法將郵件標示為已讀。
system-notification-archive-failed = 無法封存郵件。
system-notification-trash-failed = 無法刪除郵件。
system-notification-code-copied = 已拷貝驗證碼
system-notification-code-failed = 無法拷貝驗證碼。

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille 無法保存你未寄出的郵件：它無法讀取其鑰匙圈金鑰。再次結束即會結束並遺失這些郵件。
        [windows] Maille 無法保存你未寄出的郵件：它無法讀取其認證管理員金鑰。再次結束即會結束並遺失這些郵件。
       *[linux] Maille 無法保存你未寄出的郵件：它無法讀取其金鑰圈金鑰。再次結束即會結束並遺失這些郵件。
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = 「登入時打開」需從 Maille.app 執行才能使用。
system-login-item-needs-macos-13 = 「登入時打開」需要 macOS 13 或以上版本。
system-login-item-unavailable = 無法使用「登入時打開」。
system-login-item-refused-macos = macOS 不允許 Maille 在登入時打開。請檢查「系統設定 › 一般 › 登入項目」。
system-login-item-off-failed = 無法關閉「登入時打開」。
system-login-item-macos-only = 「登入時打開」目前僅適用於 macOS。
# Linux.
system-login-item-no-settings-folder = 找不到你的設定資料夾。
system-login-item-no-program = 找不到 Maille 的程式檔案。
system-login-item-save-failed = 無法儲存登入項目。

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille 尚未為此桌面環境安裝。
system-mail-app-failed = 無法將 Maille 設為預設郵件應用程式。

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } 封未讀

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj。Maille 是採用 GNU General Public License v3.0 或更新版本的自由軟體，完全不提供任何擔保。原始碼請見下方連結。它以 GPUI 和其他開放原始碼程式庫打造，各自採用其授權條款。
system-about-source-code = 原始碼
system-about-license = 授權條款
system-about-changelog = 更新紀錄

# A mailbox that took more than a minute to load.
system-checking-too-slow = 郵件伺服器回應時間過長。請重新載入再試一次。

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = 打開 Maille
tray-check = 收取郵件
tray-quit = 結束 Maille
tray-still-running = Maille 仍在執行
tray-still-running-detail = 它會收取郵件並通知你。再次打開 Maille 可恢復視窗，在視窗中按 { -mod }Q 可結束。
