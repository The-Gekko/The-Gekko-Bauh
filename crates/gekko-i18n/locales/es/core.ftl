# gekko-bauh: núcleo, gems y bandeja. Tiene que tener las mismas claves que en/core.ftl.
# Los mensajes de la interfaz están en ui.ftl.

## Errores

error-gem-unavailable = la fuente { $gem } no está disponible: { $reason }
error-gem-disabled = la fuente { $gem } está desactivada
error-package-not-found = paquete no encontrado: { $package }
error-cancelled = se canceló la operación
error-offline = sin conexión a internet
error-permission-denied = permiso denegado: se canceló la contraseña o no hay agente de polkit en la sesión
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
appimage-no-sha1 = { $file }: no se publica un SHA-1 para comprobarlo; se confía en la descarga por HTTPS
appimage-updated = { $name } actualizada
appimage-unsupported-arch = AppImage solo funciona en x86_64 y aarch64
appimage-source-github-url = GitHub { $repo } (por la URL de descarga)
appimage-release-missing = { $repo } no tiene un release «{ $tag }»
appimage-nothing-matches = { $repo } { $tag }: nada coincide con { $pattern }
appimage-invalid-zsync = { $url }: no es un .zsync válido
appimage-not-https = { $name }: la descarga no es HTTPS

## Arch (pacman y AUR)

arch-aur-no-response = sin respuesta: { $error }
arch-aur-search-failed = la búsqueda falló: { $error }
arch-computing-upgrade = Calculando la actualización
arch-confirm-upgrade-title = Actualizar paquetes
arch-confirm-upgrade-body = Revisa lo que se va a actualizar. Lo que desmarques se queda en su versión actual.
arch-repositories = repositorios
arch-missing-build-tools-title = Faltan herramientas para compilar
arch-missing-build-tools-body = Para instalar paquetes del AUR hay que compilarlos, y para eso hace falta instalar:
arch-resolving-aur = Resolviendo dependencias del AUR
arch-repo-dependency = dependencia de los repositorios
arch-aur-builds = AUR, se compila: { $packages }
arch-confirm-aur-title = Instalar desde el AUR
arch-confirm-aur-body =
    { $count ->
        [one] Para { $targets } hay que compilar { $count } paquete del AUR. Antes de compilar podrás revisar cada PKGBUILD.
       *[other] Para { $targets } hay que compilar { $count } paquetes del AUR. Antes de compilar podrás revisar cada PKGBUILD.
    }
arch-downloading-aur = Descargando { $name } del AUR
arch-review-pkgbuild = Revisa el PKGBUILD de { $name }
arch-installing-repo-deps = Instalando dependencias de los repositorios
arch-building = Compilando { $name }
arch-makepkg-incomplete = makepkg no generó todos los paquetes de { $name }: { $files }
arch-will-be-removed = se quitará
arch-installed-version = { $version } (instalado)
arch-no-local-db = no existe { $path }
arch-reading-local-db = arch: leyendo la base local
arch-checking-aur = arch: consultando el AUR
arch-syncing-databases = Sincronizando las bases de datos de pacman
arch-sync-failed = no se pudieron descargar las bases nuevas ({ $error }); se usan las del sistema
arch-checking-aur-status = Consultando el AUR
arch-not-in-any-repo = { $name } no está en ningún repositorio ni en el AUR
arch-computing-dependencies = Calculando dependencias
arch-confirm-install-title = Confirmar instalación
arch-confirm-install-body = Para instalar { $name } también cambian estos paquetes:
arch-checking-dependencies = Comprobando dependencias
arch-confirm-uninstall = ¿Seguro que quieres desinstalar { $name }?
arch-skipped-local = no están en ningún repositorio ni en el AUR, se omiten: { $names }
arch-in-ignorepkg = { $name } está en IgnorePkg de /etc/pacman.conf; quítalo de ahí para volver a actualizarlo
arch-not-installed = { $name } no está instalado
arch-already-at = { $name } ya está en { $version }
arch-searching-version = Buscando { $name } { $version }
arch-version-unavailable = { $name } { $version } no está en la caché, y el Arch Linux Archive solo tiene los repositorios oficiales ({ $name } es de { $origin })
arch-confirm-downgrade-title = Volver a { $name } { $version }
arch-confirm-downgrade-from-archive = { $name } pasará de { $installed } a { $version }, descargado del Arch Linux Archive con su firma.
arch-confirm-downgrade-from-cache = { $name } pasará de { $installed } a { $version }, desde la caché local.
arch-ignore-after-downgrade = No ofrecer actualizaciones de { $name }
arch-ignore-after-downgrade-why = Si no, la próxima actualización lo volverá a subir de versión
arch-downloading-version = Descargando { $name } { $version }
arch-invalid-version = versión no válida: { $version }
arch-archive-no-signature = { $name } { $version }: el archivo de Arch no tiene la firma (.sig); no se instala sin ella
arch-archive-missing = { $name } { $version } no está en la caché ni en el Arch Linux Archive
arch-archive-trying = probando { $url }
arch-archive-downloaded = descargado { $path }
arch-pacman-conf-unreadable = no se pudo leer pacman.conf: { $error }
arch-plan-needs = { $package } necesita { $dependency }
arch-plan-unresolved = dependencias sin resolver: { $details }
arch-plan-conflict = { $package } choca con { $other }
arch-plan-conflicts = conflictos: { $details }
arch-plan-invalid-arch = arquitectura no válida: { $names }
arch-not-in-repos = { $name } no está en los repositorios
arch-aur-not-found = { $name } no está en el AUR
arch-aur-unsatisfiable = { $needed_by } necesita { $dependency }, que no está instalado ni en los repositorios ni en el AUR
arch-aur-cycle = dependencias circulares: { $chain }
arch-aur-no-pkgbuild = { $name }: el repositorio del AUR no tiene PKGBUILD

## Values

value-yes = sí

## CLI

cli-usage = uso: gekko-bauh-cli [--mock] <search TEXTO | installed | updates | install [ORIGEN/]NOMBRE | remove NOMBRE | upgrade [NOMBRE...] | history NOMBRE | downgrade NOMBRE VERSION | install-file appimage FILE | upgrade-file NOMBRE FILE | set-update-url NOMBRE [URL]>
cli-nothing-to-apply = no hay actualizaciones que aplicar
cli-package-not-found = no se encontró el paquete { $name }
cli-continue = ¿Continuar? [s/N]

## Errores del helper root (errores D-Bus con nombre)

helper-busy = el helper ya está haciendo otra transacción; espera a que termine
helper-pacman-locked = pacman está ocupado (existe /var/lib/pacman/db.lck): espera a que termine la otra operación
helper-polkit-failed = polkit no respondió: { $error }
helper-invalid-request = el helper rechazó la petición: { $detail }
helper-spawn-failed = no se pudo ejecutar: { $error }

## Install from a file

error-no-install-file = { $gem } no puede instalar desde un archivo
task-install-file = Instalando { $file }

## AppImage import

appimage-not-appimage = { $file } no es una AppImage
appimage-already-imported = ya hay una AppImage llamada { $name }; quítala primero
appimage-import-title = Importar { $name }
appimage-import-body = Se copiará { $file } ({ $size }) a { $dir } con su lanzador e icono. Versión: { $version }. El archivo original se queda donde está.
appimage-copying = Copiando { $file }
appimage-extracting = Leyendo el lanzador y el icono de { $name }
appimage-no-launcher = { $file } no trae .desktop: se creó un lanzador básico
appimage-imported = { $name } importada

## GitHub: build

github-build-title = ¿Compilar { $repo }?
github-build-body =
    { $repo } ya está clonado. También se puede compilar e instalar con { $method }:

    { $command }

    Compilar ejecuta código del repositorio en tu equipo (como tu usuario, nunca como root). Hazlo solo si confías en { $repo }.
github-option-clone-only = Solo clonar (sin compilar)
github-option-build = Compilar e instalar con { $method }
github-tool-missing = { $repo } se puede compilar con { $method }, pero { $tool } no está instalado: solo se clonó.
github-no-build-method = { $repo } no tiene un método de compilación soportado (PKGBUILD, pipx o cargo): solo se clonó.
github-building = Compilando { $repo } con { $method }
github-installing-deps = Instalando las dependencias de compilación de { $repo }
github-installing-build = Instalando lo que compiló { $repo }
github-no-package-built = makepkg no generó ningún paquete para { $path }
github-build-timeout = la compilación tardó demasiado
github-uninstall-built-body = Además del clon, se desinstala lo que se instaló al compilar { $repo } con { $method }: { $artifacts }
github-uninstalling-artifacts = Desinstalando { $artifacts }
github-rebuild-title = ¿Recompilar { $repo }?
github-rebuild-body =
    { $repo } se compiló con { $method }. ¿Recompilarlo y reinstalarlo con los cambios nuevos?

    { $command }

## AppImage: AppImageHub catalog

appimage-catalog-failed = no se pudo leer el catálogo de AppImageHub: { $error }
appimage-not-in-catalog = { $name } no está en el catálogo de AppImageHub
appimage-no-asset = el último release de { $repo } no trae AppImage para { $arch }

# Actualizar una instalada desde un archivo
error-no-upgrade-from-file = { $gem } no puede actualizar desde un archivo
task-upgrade-from-file = Actualizando { $name } desde { $file }
appimage-upgrade-file-title = Actualizar { $name } desde un archivo
appimage-upgrade-file-body = { $file } ({ $size }) reemplazará a la versión instalada ({ $version }). Se conservan el lanzador y el comando; el icono se toma del archivo nuevo. El archivo original se queda donde está.
appimage-upgrade-file-other-title = ¿Es { $name }?
appimage-upgrade-file-other-body = El archivo dice ser «{ $found }», pero estás actualizando «{ $name }». ¿Reemplazarla de todos modos?
appimage-upgrade-file-same = { $file } ya es el archivo instalado
appimage-updated-from-to = { $name } actualizada: { $from } → { $to }

# URL fija de actualización
error-no-update-url = { $gem } no admite una URL de actualización
appimage-invalid-update-url = { $url } no es una URL válida: tiene que ser https:// y sin usuario ni contraseña
appimage-update-url-not-appimage = { $url } no lleva a un archivo .AppImage
appimage-size-mismatch = { $file }: la descarga no tiene el tamaño anunciado
cli-update-url-set = { $name } se actualizará desde { $url }
cli-update-url-cleared = { $name } ya no tiene URL de actualización
