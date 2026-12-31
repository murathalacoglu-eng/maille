# A mailto: link opened from another app.
system-mailto-invalid = 이 이메일 링크는 유효하지 않습니다.
system-mailto-busy = 작성 중인 메시지를 완료하거나 닫은 다음 링크를 다시 여십시오.
system-link-not-found = 계정에서 해당 이메일을 찾지 못했습니다.
system-link-not-understood = Maille에서 이 링크를 열 수 없습니다.
system-eml-unreadable = Maille에서 { $name } 파일을 열 수 없습니다. Maille가 읽을 수 있는 이메일이 아닙니다.
system-eml-too-big = { $name } 파일이 너무 커서 이메일로 열 수 없습니다.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = 열기
system-notification-archive = 보관
system-notification-mark-read = 읽음으로 표시
system-notification-trash = 삭제
system-notification-mark-read-failed = 메시지를 읽음으로 표시할 수 없습니다.
system-notification-archive-failed = 메시지를 보관할 수 없습니다.
system-notification-trash-failed = 메시지를 삭제할 수 없습니다.
system-notification-code-copied = 인증 코드 복사됨
system-notification-code-failed = 코드를 복사할 수 없습니다.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] 키체인의 키를 읽을 수 없어 보내지 않은 메일을 보관할 수 없습니다. 메일을 잃더라도 종료하려면 다시 종료하십시오.
        [windows] 자격 증명 관리자의 키를 읽을 수 없어 보내지 않은 메일을 보관할 수 없습니다. 메일을 잃더라도 종료하려면 다시 종료하십시오.
       *[linux] 키링의 키를 읽을 수 없어 보내지 않은 메일을 보관할 수 없습니다. 메일을 잃더라도 종료하려면 다시 종료하십시오.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = 로그인 시 열기는 Maille.app에서만 작동합니다.
system-login-item-needs-macos-13 = 로그인 시 열기를 사용하려면 macOS 13 이상이 필요합니다.
system-login-item-unavailable = 로그인 시 열기를 사용할 수 없습니다.
system-login-item-refused-macos = macOS에서 로그인 시 Maille를 열도록 허용하지 않았습니다. 시스템 설정 › 일반 › 로그인 항목을 확인하십시오.
system-login-item-off-failed = 로그인 시 열기를 끌 수 없습니다.
system-login-item-macos-only = 로그인 시 열기는 현재 macOS에서만 사용할 수 있습니다.
# Linux.
system-login-item-no-settings-folder = 설정 폴더를 찾을 수 없습니다.
system-login-item-no-program = Maille 프로그램 파일을 찾을 수 없습니다.
system-login-item-save-failed = 로그인 항목을 저장할 수 없습니다.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = 이 데스크톱에 Maille가 설치되어 있지 않습니다.
system-mail-app-failed = Maille를 기본 메일 앱으로 설정할 수 없습니다.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = 읽지 않음 { $n }개

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille는 GNU General Public License v3.0 이상에 따른 자유 소프트웨어이며, 어떠한 보증도 제공하지 않습니다. 소스는 아래 링크에서 볼 수 있습니다. GPUI 및 기타 오픈 소스 라이브러리를 기반으로 하며, 각 라이브러리에는 고유한 라이선스가 적용됩니다.
system-about-source-code = 소스 코드
system-about-license = 라이선스
system-about-changelog = 변경 사항

# A mailbox that took more than a minute to load.
system-checking-too-slow = 메일 서버의 응답이 너무 오래 걸렸습니다. 다시 시도하려면 새로 고치십시오.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Maille 열기
tray-check = 새로운 메일 확인
tray-quit = Maille 종료
tray-still-running = Maille가 계속 실행 중입니다
tray-still-running-detail = 새로운 메일을 확인하고 알려 줍니다. 윈도우를 다시 표시하려면 Maille를 다시 여십시오. 종료하려면 윈도우에서 { -mod }Q를 누르십시오.
