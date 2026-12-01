# gekko-bauh: núcleo, gems y bandeja. Tiene que tener las mismas claves que en/core.ftl.
# Los mensajes de la interfaz están en ui.ftl.

## Errores

error-gem-unavailable = la fuente { $gem } no está disponible: { $reason }
error-gem-disabled = la fuente { $gem } está desactivada
error-package-not-found = paquete no encontrado: { $package }
error-cancelled = se canceló la operación
error-offline = sin conexión a internet
error-permission-denied = permiso denegado
error-command-failed = falló el comando { $command }: { $message }
error-no-ignore-updates = { $gem } no permite ignorar actualizaciones
error-no-downgrade = { $gem } no permite volver a una versión anterior
error-questions-corrupted = error interno: las preguntas pendientes quedaron corruptas

## Tareas

task-search = Buscando «{ $text }»
task-installed = Leyendo paquetes instalados
task-updates = Buscando actualizaciones
task-install = Instalando { $name }
task-uninstall = Desinstalando { $name }
task-upgrade = Actualizando
task-downgrade = Volviendo { $name } a { $version }

## Configuración

config-no-home = no se sabe dónde está la configuración (no hay $HOME ni $XDG_CONFIG_HOME)
config-ignored = configuración ignorada: { $error }
config-migration-not-saved = no se pudo guardar la configuración migrada: { $error }

## Bandeja

tray-checking = Buscando actualizaciones…
tray-up-to-date = Todo al día
tray-check-failed = No se pudo revisar: { $error }
tray-updates-available =
    { $count ->
        [one] { $count } actualización disponible
       *[other] { $count } actualizaciones disponibles
    }
tray-menu-open = Abrir gekko-bauh
tray-menu-check = Buscar actualizaciones
tray-menu-quit = Salir
tray-notification-open = Abrir gekko-bauh
tray-check-timeout = la revisión tardó demasiado
tray-check-failed-silently = falló sin decir por qué
tray-open-failed = no se pudo abrir gekko-bauh: { $error }
tray-notify-failed = no se pudo mostrar el aviso: { $error }
tray-already-running = ya hay una bandeja corriendo.
tray-no-session-bus = no hay bus de sesión de D-Bus: { $error }
tray-no-notifications = sin avisos del escritorio: { $error }
tray-no-status-icons = el escritorio no muestra iconos de bandeja ({ $error }); sigo solo con los avisos.
tray-nothing-to-show = no hay ni bandeja ni avisos del escritorio: no hay cómo avisar
tray-interval-invalid = --interval pide un número de minutos mayor que 0
tray-unknown-option = opción desconocida: { $option }
tray-usage =
    Uso: gekko-bauh-tray [--interval MINUTOS] [--no-notify]

      --interval MINUTOS  cada cuánto buscar actualizaciones (si no, `updates.check_interval` de
                          ~/.config/gekko-bauh/config.toml, o 5)
      --no-notify         solo el icono, sin avisos del escritorio (si no, `updates.notifications`)
