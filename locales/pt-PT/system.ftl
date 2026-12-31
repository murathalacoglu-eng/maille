# A mailto: link opened from another app.
system-mailto-invalid = Esta ligação de e-mail não é válida.
system-mailto-busy = Termine ou feche a mensagem que está a escrever e depois abra a ligação de novo.
system-link-not-found = O Maille não encontrou esse e-mail nas suas contas.
system-link-not-understood = O Maille não consegue abrir essa ligação.
system-eml-unreadable = O Maille não consegue abrir { $name }: não é um e-mail que o Maille consiga ler.
system-eml-too-big = { $name } é demasiado grande para abrir como e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Abrir
system-notification-archive = Arquivar
system-notification-mark-read = Marcar como lida
system-notification-trash = Eliminar
system-notification-mark-read-failed = Não foi possível marcar a mensagem como lida.
system-notification-archive-failed = Não foi possível arquivar a mensagem.
system-notification-trash-failed = Não foi possível eliminar a mensagem.
system-notification-code-copied = Código de verificação copiado
system-notification-code-failed = Não foi possível copiar o código.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] O Maille não consegue guardar o correio por enviar: não consegue ler a chave no Porta-chaves. Saia de novo para sair e perdê-lo.
        [windows] O Maille não consegue guardar o correio por enviar: não consegue ler a chave no Gestor de Credenciais. Saia de novo para sair e perdê-lo.
       *[linux] O Maille não consegue guardar o correio por enviar: não consegue ler a chave no porta-chaves. Saia de novo para sair e perdê-lo.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Abrir ao iniciar sessão funciona a partir de Maille.app.
system-login-item-needs-macos-13 = Abrir ao iniciar sessão requer macOS 13 ou posterior.
system-login-item-unavailable = Abrir ao iniciar sessão não está disponível.
system-login-item-refused-macos = O macOS não permitiu que o Maille abrisse ao iniciar sessão. Verifique em Definições do Sistema › Geral › Elementos de início de sessão.
system-login-item-off-failed = Não foi possível desativar a abertura ao iniciar sessão.
system-login-item-macos-only = Abrir ao iniciar sessão só está disponível no macOS, por agora.
# Linux.
system-login-item-no-settings-folder = Não foi possível encontrar a pasta de definições.
system-login-item-no-program = Não foi possível encontrar o ficheiro do programa Maille.
system-login-item-save-failed = Não foi possível guardar o item de início de sessão.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = O Maille não está instalado para este ambiente de trabalho.
system-mail-app-failed = Não foi possível tornar o Maille a aplicação de correio predefinida.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread =
    { $n ->
        [one] { $n } não lida
       *[other] { $n } não lidas
    }

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. O Maille é software livre sob a GNU General Public License v3.0 ou posterior, SEM QUALQUER GARANTIA. O código-fonte está na ligação abaixo. É construído com GPUI e outras bibliotecas de código aberto, cada uma sob a sua própria licença.
system-about-source-code = Código-fonte
system-about-license = Licença
system-about-changelog = Registo de alterações

# A mailbox that took more than a minute to load.
system-checking-too-slow = O servidor de correio demorou demasiado a responder. Recarregue para tentar novamente.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Abrir o Maille
tray-check = Verificar correio
tray-quit = Sair do Maille
tray-still-running = O Maille continua a funcionar
tray-still-running-detail = Verifica o correio e avisa-o. Abra novamente o Maille para recuperar a janela ou prima { -mod }Q na mesma para sair.
