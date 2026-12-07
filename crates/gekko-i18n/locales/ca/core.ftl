# gekko-bauh: nucli, gems i safata. Les claus que faltin es mostren en anglès.

## Errors

error-gem-unavailable = la font { $gem } no està disponible: { $reason }
error-gem-disabled = la font { $gem } està desactivada
error-package-not-found = paquet no trobat: { $package }
error-cancelled = s'ha cancel·lat l'operació
error-offline = sense connexió a internet
error-permission-denied = permís denegat: s'ha cancel·lat la contrasenya o no hi ha cap agent de polkit a la sessió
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

## Compartit per les fonts

error-not-installed = { $tool } no està instal·lat
error-no-home = no hi ha $HOME
error-unexpected-github-response = resposta inesperada de GitHub: { $error }
nothing-to-update = no hi ha res per actualitzar
confirm-uninstall-title = Desinstal·la
status-upgrading-name = Actualitzant { $name }
status-upgrading-count =
    { $count ->
        [one] Actualitzant { $count } paquet
       *[other] Actualitzant { $count } paquets
    }
status-removing = Traient { $name }
substatus-searching = { $gem }: cercant
command-exit-status = ha acabat amb { $status }

## Ajudant root (costat del client)

helper-waiting-authorization = Esperant autorització
helper-missing = l'ajudant { $bus } no està instal·lat: calen els fitxers de data/dbus i data/polkit
helper-system-bus = bus del sistema: { $error }

## Flatpak

flatpak-checking-remotes = flatpak: consultant els remots
flatpak-confirm-uninstall = Segur que vols desinstal·lar { $name }? Les seves dades a ~/.var/app es conserven.
flatpak-upgrading-scope = Actualitzant Flatpak ({ $scope })
flatpak-invalid-origin = origen de flatpak no vàlid: { $origin }
flatpak-invalid-value = valor no vàlid per a flatpak: { $value }
flatpak-system-installation = instal·lació del sistema: { $error }

## Solus (eopkg)

eopkg-timeout = s'ha superat el temps màxim d'espera
eopkg-reading-installed = eopkg: llegint el que hi ha instal·lat
eopkg-checking-updates = eopkg: cercant actualitzacions
eopkg-index-stale = L'índex dels repositoris està desfasat: la llista pot estar incompleta. Es sincronitza en actualitzar.
eopkg-confirm-uninstall = Segur que vols desinstal·lar { $name }? També es trauran les dependències que quedin òrfenes.
eopkg-removing-list = Es treuen: { $packages }
eopkg-syncing = Sincronitzant els repositoris de Solus
eopkg-appeared-on-sync = ha aparegut en sincronitzar
eopkg-confirm-upgrade-title = Actualitza paquets de Solus
eopkg-confirm-upgrade-body = eopkg els actualitza en una sola transacció:

## GitHub

github-git-timeout = git ha trigat massa
github-not-a-repo = no és un repositori de GitHub: { $name }
github-invalid-name = nom no vàlid: { $name }
github-target-exists = { $path } ja existeix; no se sobreescriu
github-cloning = Clonant { $repo }
github-dirty = { $repo } té canvis sense desar; no s'esborra. Si de debò els vols descartar, esborra { $path } a mà.

## AppImage

appimage-file-missing = { $name }: no s'ha trobat el seu fitxer .AppImage
appimage-no-update-info = { $name } no porta informació d'actualització
appimage-checking-published = Consultant la versió publicada de { $name }
appimage-already-latest = { $name } ja és a la versió publicada
appimage-invalid-file-name = { $name }: el nom del fitxer publicat no és vàlid
appimage-downloading = Baixant { $file }
appimage-downloading-url = baixant { $url }
appimage-verifying = Comprovant { $file }
appimage-sha1-mismatch = { $file }: el SHA-1 de la baixada no coincideix amb el publicat; no s'ha instal·lat
appimage-no-sha1 = { $file }: no es publica cap SHA-1 per comprovar-lo; es confia en la baixada per HTTPS
appimage-updated = { $name } actualitzada
appimage-unsupported-arch = AppImage només funciona en x86_64 i aarch64
appimage-source-github-url = GitHub { $repo } (per l'URL de baixada)
appimage-release-missing = { $repo } no té cap llançament «{ $tag }»
appimage-nothing-matches = { $repo } { $tag }: res no coincideix amb { $pattern }
appimage-invalid-zsync = { $url }: no és un .zsync vàlid
appimage-not-https = { $name }: la baixada no és HTTPS

## Arch (pacman i AUR)

arch-aur-no-response = sense resposta: { $error }
arch-aur-search-failed = la cerca ha fallat: { $error }
arch-computing-upgrade = Calculant l'actualització
arch-confirm-upgrade-title = Actualitza paquets
arch-confirm-upgrade-body = Revisa què s'actualitzarà. El que desmarquis es queda a la versió actual.
arch-repositories = repositoris
arch-missing-build-tools-title = Falten eines per compilar
arch-missing-build-tools-body = Els paquets de l'AUR s'han de compilar, i per a això cal instal·lar:
arch-resolving-aur = Resolent les dependències de l'AUR
arch-repo-dependency = dependència dels repositoris
arch-aur-builds = AUR, es compila: { $packages }
arch-confirm-aur-title = Instal·la des de l'AUR
arch-confirm-aur-body =
    { $count ->
        [one] Per a { $targets } cal compilar { $count } paquet de l'AUR. Abans de compilar podràs revisar cada PKGBUILD.
       *[other] Per a { $targets } cal compilar { $count } paquets de l'AUR. Abans de compilar podràs revisar cada PKGBUILD.
    }
arch-downloading-aur = Baixant { $name } de l'AUR
arch-review-pkgbuild = Revisa el PKGBUILD de { $name }
arch-installing-repo-deps = Instal·lant dependències dels repositoris
arch-building = Compilant { $name }
arch-makepkg-incomplete = makepkg no ha generat tots els paquets de { $name }: { $files }
arch-will-be-removed = es traurà
arch-installed-version = { $version } (instal·lat)
arch-no-local-db = no existeix { $path }
arch-reading-local-db = arch: llegint la base local
arch-checking-aur = arch: consultant l'AUR
arch-syncing-databases = Sincronitzant les bases de dades de pacman
arch-sync-failed = no s'han pogut baixar les bases noves ({ $error }); s'usen les del sistema
arch-checking-aur-status = Consultant l'AUR
arch-not-in-any-repo = { $name } no és a cap repositori ni a l'AUR
arch-computing-dependencies = Calculant dependències
arch-confirm-install-title = Confirma la instal·lació
arch-confirm-install-body = Per instal·lar { $name } també canvien aquests paquets:
arch-checking-dependencies = Comprovant dependències
arch-confirm-uninstall = Segur que vols desinstal·lar { $name }?
arch-skipped-local = no són a cap repositori ni a l'AUR, s'ometen: { $names }
arch-in-ignorepkg = { $name } és a IgnorePkg de /etc/pacman.conf; treu-lo d'allà per tornar-lo a actualitzar
arch-not-installed = { $name } no està instal·lat
arch-already-at = { $name } ja és a { $version }
arch-searching-version = Cercant { $name } { $version }
arch-version-unavailable = { $name } { $version } no és a la memòria cau, i l'Arch Linux Archive només té els repositoris oficials ({ $name } és de { $origin })
arch-confirm-downgrade-title = Torna a { $name } { $version }
arch-confirm-downgrade-from-archive = { $name } passarà de { $installed } a { $version }, baixat de l'Arch Linux Archive amb la seva signatura.
arch-confirm-downgrade-from-cache = { $name } passarà de { $installed } a { $version }, des de la memòria cau local.
arch-ignore-after-downgrade = No oferir actualitzacions de { $name }
arch-ignore-after-downgrade-why = Si no, la propera actualització el tornarà a pujar de versió
arch-downloading-version = Baixant { $name } { $version }
arch-invalid-version = versió no vàlida: { $version }
arch-archive-no-signature = { $name } { $version }: l'arxiu d'Arch no té la signatura (.sig); no s'instal·la sense ella
arch-archive-missing = { $name } { $version } no és a la memòria cau ni a l'Arch Linux Archive
arch-archive-trying = provant { $url }
arch-archive-downloaded = baixat { $path }
arch-pacman-conf-unreadable = no s'ha pogut llegir pacman.conf: { $error }
arch-plan-needs = { $package } necessita { $dependency }
arch-plan-unresolved = dependències sense resoldre: { $details }
arch-plan-conflict = { $package } entra en conflicte amb { $other }
arch-plan-conflicts = conflictes: { $details }
arch-plan-invalid-arch = arquitectura no vàlida: { $names }
arch-not-in-repos = { $name } no és als repositoris
arch-aur-not-found = { $name } no és a l'AUR
arch-aur-unsatisfiable = { $needed_by } necessita { $dependency }, que no està instal·lat ni és als repositoris ni a l'AUR
arch-aur-cycle = dependències circulars: { $chain }
arch-aur-no-pkgbuild = { $name }: el repositori de l'AUR no té PKGBUILD

## CLI

cli-usage = ús: gekko-bauh-cli [--mock] <search TEXT | installed | updates | install [ORIGEN/]NOM | remove NOM | upgrade [NOM...] | history NOM | downgrade NOM VERSIÓ | install-file appimage FILE | upgrade-file NOM FILE | set-update-url NOM [URL]>
cli-nothing-to-apply = no hi ha actualitzacions per aplicar
cli-package-not-found = no s'ha trobat el paquet { $name }
cli-continue = Continuar? [s/N]

## Safata (ajuda)

tray-usage =
    Ús: gekko-bauh-tray [--interval MINUTS] [--no-notify]

      --interval MINUTS  cada quant cercar actualitzacions (si no, `updates.check_interval` de
                         ~/.config/gekko-bauh/config.toml, o 5)
      --no-notify        només la icona, sense avisos de l'escriptori (si no, `updates.notifications`)

## Errors de l'ajudant root

helper-busy = l'ajudant ja està fent una altra transacció; espera que acabi
helper-pacman-locked = pacman està ocupat (existeix /var/lib/pacman/db.lck): espera que acabi l'altra operació
helper-polkit-failed = polkit no ha respost: { $error }
helper-invalid-request = l'ajudant ha rebutjat la petició: { $detail }
helper-spawn-failed = no s'ha pogut executar: { $error }

## Install from a file

error-no-install-file = { $gem } no pot instal·lar des d'un fitxer
task-install-file = Instal·lant { $file }

## AppImage import

appimage-not-appimage = { $file } no és una AppImage
appimage-already-imported = ja hi ha una AppImage anomenada { $name }; treu-la primer
appimage-import-title = Importa { $name }
appimage-import-body = Es copiarà { $file } ({ $size }) a { $dir } amb el seu llançador i icona. Versió: { $version }. El fitxer original es queda on és.
appimage-copying = Copiant { $file }
appimage-extracting = Llegint el llançador i la icona de { $name }
appimage-no-launcher = { $file } no porta .desktop: s'ha creat un llançador bàsic
appimage-imported = { $name } importada

## GitHub: build

github-build-title = Vols compilar { $repo }?
github-build-body =
    { $repo } ja està clonat. També es pot compilar i instal·lar amb { $method }:

    { $command }

    Compilar executa codi del repositori al teu ordinador (com el teu usuari, mai com a root). Fes-ho només si confies en { $repo }.
github-option-clone-only = Només clonar (sense compilar)
github-option-build = Compila i instal·la amb { $method }
github-tool-missing = { $repo } es pot compilar amb { $method }, però { $tool } no està instal·lat: només s'ha clonat.
github-no-build-method = { $repo } no té cap mètode de compilació compatible (PKGBUILD, pipx o cargo): només s'ha clonat.
github-building = Compilant { $repo } amb { $method }
github-installing-deps = Instal·lant les dependències de compilació de { $repo }
github-installing-build = Instal·lant el que ha compilat { $repo }
github-no-package-built = makepkg no ha generat cap paquet per a { $path }
github-build-timeout = la compilació ha trigat massa
github-uninstall-built-body = A més del clon, es desinstal·la el que es va instal·lar en compilar { $repo } amb { $method }: { $artifacts }
github-uninstalling-artifacts = Desinstal·lant { $artifacts }
github-rebuild-title = Vols recompilar { $repo }?
github-rebuild-body =
    { $repo } es va compilar amb { $method }. Vols recompilar-lo i reinstal·lar-lo amb els canvis nous?

    { $command }

## AppImage: AppImageHub catalog

appimage-catalog-failed = no s'ha pogut llegir el catàleg d'AppImageHub: { $error }
appimage-not-in-catalog = { $name } no és al catàleg d'AppImageHub
appimage-no-asset = l'últim llançament de { $repo } no porta cap AppImage per a { $arch }

# Actualizar una instalada desde un archivo
error-no-upgrade-from-file = { $gem } no pot actualitzar des d'un fitxer
task-upgrade-from-file = Actualitzant { $name } des de { $file }
appimage-upgrade-file-title = Actualitza { $name } des d'un fitxer
appimage-upgrade-file-body = { $file } ({ $size }) substituirà la versió instal·lada ({ $version }). Es conserven el llançador i l'ordre; la icona es pren del fitxer nou. El fitxer original es queda on és.
appimage-upgrade-file-other-title = És { $name }?
appimage-upgrade-file-other-body = El fitxer diu que és «{ $found }», però estàs actualitzant «{ $name }». Vols substituir-la igualment?
appimage-upgrade-file-same = { $file } ja és el fitxer instal·lat
appimage-updated-from-to = { $name } actualitzada: { $from } → { $to }

# URL fija de actualización
error-no-update-url = { $gem } no admet una URL d'actualització
appimage-invalid-update-url = { $url } no és una URL vàlida: ha de ser https:// i sense usuari ni contrasenya
appimage-update-url-not-appimage = { $url } no porta a un fitxer .AppImage
appimage-size-mismatch = { $file }: la baixada no té la mida anunciada
cli-update-url-set = { $name } s'actualitzarà des de { $url }
cli-update-url-cleared = { $name } ja no té URL d'actualització
