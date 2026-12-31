# A mailto: link opened from another app.
system-mailto-invalid = Este enlace de correo no es válido.
system-mailto-busy = Termina o cierra el mensaje que estás escribiendo y vuelve a abrir el enlace.
system-link-not-found = Maille no encontró ese correo en tus cuentas.
system-link-not-understood = Maille no puede abrir ese enlace.
system-eml-unreadable = Maille no puede abrir { $name }: no es un correo que Maille pueda leer.
system-eml-too-big = { $name } es demasiado grande para abrirlo como correo.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Abrir
system-notification-archive = Archivar
system-notification-mark-read = Marcar como leído
system-notification-trash = Eliminar
system-notification-mark-read-failed = No se pudo marcar el mensaje como leído.
system-notification-archive-failed = No se pudo archivar el mensaje.
system-notification-trash-failed = No se pudo eliminar el mensaje.
system-notification-code-copied = Código de verificación copiado
system-notification-code-failed = No se pudo copiar el código.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille no puede conservar tu correo sin enviar: no puede leer su clave del llavero. Vuelve a salir para salir y perderlo.
        [windows] Maille no puede conservar tu correo sin enviar: no puede leer su clave del Administrador de credenciales. Vuelve a salir para salir y perderlo.
       *[linux] Maille no puede conservar tu correo sin enviar: no puede leer su clave del anillo de claves. Vuelve a salir para salir y perderlo.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Abrir al iniciar sesión funciona desde Maille.app.
system-login-item-needs-macos-13 = Abrir al iniciar sesión requiere macOS 13 o posterior.
system-login-item-unavailable = Abrir al iniciar sesión no está disponible.
system-login-item-refused-macos = macOS no permitió que Maille se abra al iniciar sesión. Revisa Ajustes del Sistema › General › Ítems de inicio.
system-login-item-off-failed = No se pudo desactivar la apertura al iniciar sesión.
system-login-item-macos-only = Abrir al iniciar sesión solo está disponible en macOS por ahora.
# Linux.
system-login-item-no-settings-folder = No se encontró tu carpeta de configuración.
system-login-item-no-program = No se encontró el archivo del programa de Maille.
system-login-item-save-failed = No se pudo guardar el elemento de inicio.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille no está instalado para este escritorio.
system-mail-app-failed = No se pudo convertir Maille en la app de correo predeterminada.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } sin leer

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille es software libre con licencia GNU General Public License v3.0 o posterior, SIN NINGUNA GARANTÍA. Su código fuente está en el enlace de abajo. Está hecho con GPUI y otras bibliotecas de código abierto, cada una con su propia licencia.
system-about-source-code = Código fuente
system-about-license = Licencia
system-about-changelog = Registro de cambios

# A mailbox that took more than a minute to load.
system-checking-too-slow = El servidor de correo tardó demasiado en responder. Vuelve a cargar para intentarlo de nuevo.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Abrir Maille
tray-check = Comprobar correo
tray-quit = Salir de Maille
tray-still-running = Maille sigue funcionando
tray-still-running-detail = Comprueba el correo y te avisa. Abre Maille de nuevo para recuperar la ventana, o pulsa { -mod }Q en ella para salir.
