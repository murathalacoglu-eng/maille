# A mailto: link opened from another app.
system-mailto-invalid = Este link de e-mail não é válido.
system-mailto-busy = Termine ou feche a mensagem que você está escrevendo e abra o link de novo.
system-link-not-found = O Maille não encontrou esse e-mail nas suas contas.
system-link-not-understood = O Maille não consegue abrir esse link.
system-eml-unreadable = O Maille não consegue abrir { $name }: não é um e-mail que o Maille consiga ler.
system-eml-too-big = { $name } é grande demais para abrir como e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Abrir
system-notification-archive = Arquivar
system-notification-mark-read = Marcar como Lida
system-notification-trash = Apagar
system-notification-mark-read-failed = Não foi possível marcar a mensagem como lida.
system-notification-archive-failed = Não foi possível arquivar a mensagem.
system-notification-trash-failed = Não foi possível apagar a mensagem.
system-notification-code-copied = Código de verificação copiado
system-notification-code-failed = Não foi possível copiar o código.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] O Maille não consegue guardar seus e-mails não enviados: não consegue ler a chave dele nas Chaves. Saia de novo para sair e perdê-los.
        [windows] O Maille não consegue guardar seus e-mails não enviados: não consegue ler a chave dele no Gerenciador de Credenciais. Saia de novo para sair e perdê-los.
       *[linux] O Maille não consegue guardar seus e-mails não enviados: não consegue ler a chave dele no chaveiro. Saia de novo para sair e perdê-los.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Abrir ao iniciar sessão funciona a partir do Maille.app.
system-login-item-needs-macos-13 = Abrir ao iniciar sessão exige o macOS 13 ou posterior.
system-login-item-unavailable = Abrir ao iniciar sessão não está disponível.
system-login-item-refused-macos = O macOS não permitiu que o Maille abrisse ao iniciar sessão. Veja em Ajustes do Sistema › Geral › Itens de Início.
system-login-item-off-failed = Não foi possível desativar a abertura ao iniciar sessão.
system-login-item-macos-only = Abrir ao iniciar sessão por enquanto só está disponível no macOS.
# Linux.
system-login-item-no-settings-folder = Não foi possível encontrar sua pasta de configurações.
system-login-item-no-program = Não foi possível encontrar o arquivo do programa do Maille.
system-login-item-save-failed = Não foi possível salvar o item de início de sessão.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = O Maille não está instalado para este ambiente de trabalho.
system-mail-app-failed = Não foi possível tornar o Maille o app de e-mail padrão.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } não lidas

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. O Maille é software livre sob a GNU General Public License v3.0 ou posterior, SEM NENHUMA GARANTIA. O código-fonte está no link abaixo. Ele é feito com o GPUI e outras bibliotecas de código aberto, cada uma sob sua própria licença.
system-about-source-code = Código-fonte
system-about-license = Licença
system-about-changelog = Novidades

# A mailbox that took more than a minute to load.
system-checking-too-slow = O servidor de e-mail demorou demais para responder. Recarregue para tentar de novo.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Abrir o Maille
tray-check = Verificar E-mails
tray-quit = Encerrar Maille
tray-still-running = O Maille continua rodando
tray-still-running-detail = Ele verifica e-mails e avisa você. Abra o Maille de novo para trazer a janela de volta ou pressione { -mod }Q nela para encerrar.
