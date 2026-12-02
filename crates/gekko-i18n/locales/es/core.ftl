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

## Compartido por las fuentes

error-not-installed = { $tool } no está instalado
error-no-home = no hay $HOME
error-unexpected-github-response = respuesta de GitHub inesperada: { $error }
nothing-to-update = no hay nada que actualizar
confirm-uninstall-title = Desinstalar
status-upgrading-name = Actualizando { $name }
status-upgrading-count =
    { $count ->
        [one] Actualizando { $count } paquete
       *[other] Actualizando { $count } paquetes
    }
status-removing = Quitando { $name }
substatus-searching = { $gem }: buscando
command-exit-status = terminó con { $status }

## Helper root (lado del cliente)

helper-waiting-authorization = Esperando autorización
helper-missing = el helper { $bus } no está instalado: hacen falta los archivos de data/dbus y data/polkit
helper-system-bus = bus de sistema: { $error }

## Flatpak

flatpak-checking-remotes = flatpak: consultando los remotos
flatpak-confirm-uninstall = ¿Seguro que quieres desinstalar { $name }? Sus datos en ~/.var/app se conservan.
flatpak-upgrading-scope = Actualizando Flatpak ({ $scope })
flatpak-invalid-origin = origen de flatpak no válido: { $origin }
flatpak-invalid-value = valor no válido para flatpak: { $value }
flatpak-system-installation = instalación de sistema: { $error }

## Solus (eopkg)

eopkg-timeout = superó el tiempo máximo de espera
eopkg-reading-installed = eopkg: leyendo lo instalado
eopkg-checking-updates = eopkg: buscando actualizaciones
eopkg-index-stale = El índice de los repositorios está desfasado: la lista puede estar incompleta. Se sincroniza al actualizar.
eopkg-confirm-uninstall = ¿Seguro que quieres desinstalar { $name }? También se quitarán las dependencias que queden huérfanas.
eopkg-removing-list = Se quitan: { $packages }
eopkg-syncing = Sincronizando los repositorios de Solus
eopkg-appeared-on-sync = apareció al sincronizar
eopkg-confirm-upgrade-title = Actualizar paquetes de Solus
eopkg-confirm-upgrade-body = eopkg los actualiza en una sola transacción:

## GitHub

github-git-timeout = git tardó demasiado
github-not-a-repo = no es un repositorio de GitHub: { $name }
github-invalid-name = nombre no válido: { $name }
github-target-exists = { $path } ya existe; no se sobrescribe
github-cloning = Clonando { $repo }
github-dirty = { $repo } tiene cambios sin guardar; no se borra. Si de verdad quieres tirarlos, borra { $path } a mano.

## AppImage

appimage-file-missing = { $name }: no se encontró su archivo .AppImage
appimage-no-update-info = { $name } no trae información de actualización
appimage-checking-published = Consultando la versión publicada de { $name }
appimage-already-latest = { $name } ya está en la versión publicada
appimage-invalid-file-name = { $name }: el nombre del archivo publicado no es válido
appimage-downloading = Descargando { $file }
appimage-downloading-url = descargando { $url }
appimage-verifying = Comprobando { $file }
appimage-sha1-mismatch = { $file }: el SHA-1 de la descarga no coincide con el publicado; no se instaló
appimage-no-sha1 = { $file }: el release no publica un .zsync con su SHA-1; se confía en la descarga por HTTPS
appimage-updated = { $name } actualizada
appimage-unsupported-arch = AppImage solo funciona en x86_64 y aarch64
appimage-no-catalog = instalar AppImage desde un catálogo todavía no está
appimage-source-github-url = GitHub { $repo } (por la URL de descarga)
appimage-release-missing = { $repo } no tiene un release «{ $tag }»
appimage-nothing-matches = { $repo } { $tag }: nada coincide con { $pattern }
appimage-invalid-zsync = { $url }: no es un .zsync válido
appimage-not-https = { $name }: la descarga no es HTTPS
