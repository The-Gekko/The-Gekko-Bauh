# gekko-bauh: nucli, gems i safata. Les claus que faltin es mostren en anglès.

## Errors

error-gem-unavailable = la font { $gem } no està disponible: { $reason }
error-gem-disabled = la font { $gem } està desactivada
error-package-not-found = paquet no trobat: { $package }
error-cancelled = s'ha cancel·lat l'operació
error-offline = sense connexió a internet
error-permission-denied = permís denegat
error-command-failed = ha fallat l'ordre { $command }: { $message }
error-no-ignore-updates = { $gem } no permet ignorar actualitzacions
error-no-downgrade = { $gem } no permet tornar a una versió anterior
error-questions-corrupted = error intern: les preguntes pendents s'han corromput

## Tasques

task-search = Cercant «{ $text }»
task-installed = Llegint els paquets instal·lats
task-updates = Cercant actualitzacions
task-install = Instal·lant { $name }
task-uninstall = Desinstal·lant { $name }
task-upgrade = Actualitzant
task-downgrade = Tornant { $name } a { $version }

## Configuració

config-no-home = no se sap on és la configuració (no hi ha $HOME ni $XDG_CONFIG_HOME)
config-ignored = configuració ignorada: { $error }
config-migration-not-saved = no s'ha pogut desar la configuració migrada: { $error }

## Safata

tray-checking = Cercant actualitzacions…
tray-up-to-date = Tot està al dia
tray-check-failed = No s'ha pogut comprovar: { $error }
tray-updates-available =
    { $count ->
        [one] { $count } actualització disponible
       *[other] { $count } actualitzacions disponibles
    }
tray-menu-open = Obre gekko-bauh
tray-menu-check = Cerca actualitzacions
tray-menu-quit = Surt
tray-notification-open = Obre gekko-bauh
tray-check-timeout = la comprovació ha trigat massa
tray-check-failed-silently = ha fallat sense dir per què
tray-open-failed = no s'ha pogut obrir gekko-bauh: { $error }
tray-notify-failed = no s'ha pogut mostrar l'avís: { $error }
tray-already-running = ja hi ha una safata en marxa.
tray-no-session-bus = no hi ha bus de sessió de D-Bus: { $error }
tray-no-notifications = sense avisos de l'escriptori: { $error }
tray-no-status-icons = l'escriptori no mostra icones de safata ({ $error }); continuo només amb els avisos.
tray-nothing-to-show = no hi ha ni safata ni avisos de l'escriptori: no hi ha manera d'avisar
tray-interval-invalid = --interval demana un nombre de minuts més gran que 0
tray-unknown-option = opció desconeguda: { $option }

## Values

value-yes = sí
