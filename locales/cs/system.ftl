# A mailto: link opened from another app.
system-mailto-invalid = Tento e-mailový odkaz není platný.
system-mailto-busy = Dokonči nebo zavři rozepsanou zprávu a pak odkaz otevři znovu.
system-link-not-found = Maille ten e-mail ve tvých účtech nenašla.
system-link-not-understood = Maille tento odkaz neumí otevřít.
system-eml-unreadable = Maille nemůže otevřít { $name }: není to e-mail, který umí přečíst.
system-eml-too-big = { $name } je příliš velký na to, aby se otevřel jako e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Otevřít
system-notification-archive = Archivovat
system-notification-mark-read = Označit jako přečtené
system-notification-trash = Smazat
system-notification-mark-read-failed = Zprávu nešlo označit jako přečtenou.
system-notification-archive-failed = Zprávu nešlo archivovat.
system-notification-trash-failed = Zprávu nešlo smazat.
system-notification-code-copied = Ověřovací kód zkopírován
system-notification-code-failed = Kód nešlo zkopírovat.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Maille nemůže uchovat tvou neodeslanou poštu: nemůže přečíst svůj klíč v Klíčence. Ukonči ji znovu a pošta se ztratí.
        [windows] Maille nemůže uchovat tvou neodeslanou poštu: nemůže přečíst svůj klíč ve Správci pověření. Ukonči ji znovu a pošta se ztratí.
       *[linux] Maille nemůže uchovat tvou neodeslanou poštu: nemůže přečíst svůj klíč v klíčence. Ukonči ji znovu a pošta se ztratí.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Otevírání při přihlášení funguje z Maille.app.
system-login-item-needs-macos-13 = Otevírání při přihlášení vyžaduje macOS 13 nebo novější.
system-login-item-unavailable = Otevírání při přihlášení není k dispozici.
system-login-item-refused-macos = macOS nepovolil Nimbře otevírat se při přihlášení. Zkontroluj Nastavení systému › Obecné › Položky při přihlášení.
system-login-item-off-failed = Otevírání při přihlášení nešlo vypnout.
system-login-item-macos-only = Otevírání při přihlášení je zatím k dispozici jen v macOS.
# Linux.
system-login-item-no-settings-folder = Nepodařilo se najít tvou složku nastavení.
system-login-item-no-program = Nepodařilo se najít programový soubor Nimbry.
system-login-item-save-failed = Položku pro přihlášení nešlo uložit.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Maille není pro toto prostředí nainstalovaná.
system-mail-app-failed = Nimbru nešlo nastavit jako výchozí poštovní aplikaci.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = Nepřečtené: { $n }

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Maille je svobodný software pod licencí GNU General Public License v3.0 nebo novější, BEZ JAKÉKOLI ZÁRUKY. Zdrojový kód najdeš na odkazu níže. Je postavená na GPUI a dalších open-source knihovnách, každé pod vlastní licencí.
system-about-source-code = Zdrojový kód
system-about-license = Licence
system-about-changelog = Seznam změn

# A mailbox that took more than a minute to load.
system-checking-too-slow = Poštovní server odpovídal příliš dlouho. Načti znovu a zkus to ještě jednou.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Otevřít Nimbru
tray-check = Zkontrolovat poštu
tray-quit = Ukončit Nimbru
tray-still-running = Maille stále běží
tray-still-running-detail = Kontroluje poštu a upozorní tě. Okno vrátíš, když Nimbru znovu otevřeš, a ukončíš ji v něm klávesami { -mod }Q.
