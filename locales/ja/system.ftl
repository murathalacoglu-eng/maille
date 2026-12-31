# A mailto: link opened from another app.
system-mailto-invalid = このメールリンクは無効です。
system-mailto-busy = 作成中のメッセージを完了するか閉じてから、もう一度リンクを開いてください。
system-link-not-found = そのメールはお使いのアカウントに見つかりませんでした。
system-link-not-understood = Maille はそのリンクを開けません。
system-eml-unreadable = Maille は { $name } を開けません。Maille が読み取れるメールではありません。
system-eml-too-big = { $name } はメールとして開くには大きすぎます。

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = 開く
system-notification-archive = アーカイブ
system-notification-mark-read = 既読にする
system-notification-trash = 削除
system-notification-mark-read-failed = メッセージを既読にできませんでした。
system-notification-archive-failed = メッセージをアーカイブできませんでした。
system-notification-trash-failed = メッセージを削除できませんでした。
system-notification-code-copied = 確認コードをコピーしました
system-notification-code-failed = コードをコピーできませんでした。

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] キーチェーンの鍵を読み取れないため、未送信のメールを保存できません。もう一度終了すると、メールは失われます。
        [windows] 資格情報マネージャーの鍵を読み取れないため、未送信のメールを保存できません。もう一度終了すると、メールは失われます。
       *[linux] キーリングの鍵を読み取れないため、未送信のメールを保存できません。もう一度終了すると、メールは失われます。
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = ログイン時に開く機能は、Maille.appから使えます。
system-login-item-needs-macos-13 = ログイン時に開くには、macOS 13以降が必要です。
system-login-item-unavailable = ログイン時に開く機能は利用できません。
system-login-item-refused-macos = macOSがMailleのログイン時の起動を許可しませんでした。「システム設定 › 一般 › ログイン項目」を確認してください。
system-login-item-off-failed = ログイン時に開く設定をオフにできませんでした。
system-login-item-macos-only = ログイン時に開く機能は、現在macOSでのみ利用できます。
# Linux.
system-login-item-no-settings-folder = 設定フォルダが見つかりませんでした。
system-login-item-no-program = Mailleのプログラムファイルが見つかりませんでした。
system-login-item-save-failed = ログイン項目を保存できませんでした。

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Mailleはこのデスクトップにインストールされていません。
system-mail-app-failed = Mailleをデフォルトのメールアプリにできませんでした。

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = 未読{ $n }件

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. MailleはGNU General Public License v3.0以降のフリーソフトウェアであり、一切の保証はありません。ソースコードは下のリンクにあります。GPUIをはじめ、それぞれのライセンスに基づくオープンソースのライブラリで作られています。
system-about-source-code = ソースコード
system-about-license = ライセンス
system-about-changelog = 変更履歴

# A mailbox that took more than a minute to load.
system-checking-too-slow = メールサーバーの応答に時間がかかりすぎました。再読み込みしてもう一度お試しください。

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Mailleを開く
tray-check = 新着メールを確認
tray-quit = Mailleを終了
tray-still-running = Mailleは動作中です
tray-still-running-detail = 新着メールを確認して通知します。もう一度Mailleを開くとウインドウが戻ります。終了するには、ウインドウで{ -mod }Qを押します。
