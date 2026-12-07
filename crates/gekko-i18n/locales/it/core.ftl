# gekko-bauh: nucleo, gem e area di notifica. Le chiavi mancanti vengono mostrate in inglese.

## Errori

error-gem-unavailable = la fonte { $gem } non è disponibile: { $reason }
error-gem-disabled = la fonte { $gem } è disattivata
error-package-not-found = pacchetto non trovato: { $package }
error-cancelled = l'operazione è stata annullata
error-offline = nessuna connessione a internet
error-permission-denied = permesso negato: la password è stata annullata o non c'è un agente polkit nella sessione
error-command-failed = il comando { $command } non è riuscito: { $message }
error-no-ignore-updates = { $gem } non permette di ignorare gli aggiornamenti
error-no-downgrade = { $gem } non permette di tornare a una versione precedente
error-questions-corrupted = errore interno: le domande in sospeso sono corrotte

## Attività

task-search = Ricerca di «{ $text }»
task-installed = Lettura dei pacchetti installati
task-updates = Ricerca degli aggiornamenti
task-install = Installazione di { $name }
task-uninstall = Disinstallazione di { $name }
task-upgrade = Aggiornamento in corso
task-downgrade = Ritorno di { $name } alla versione { $version }

## Configurazione

config-no-home = non si sa dove sia la configurazione (manca sia $HOME sia $XDG_CONFIG_HOME)
config-ignored = configurazione ignorata: { $error }
config-migration-not-saved = impossibile salvare la configurazione migrata: { $error }

## Area di notifica

tray-checking = Ricerca degli aggiornamenti…
tray-up-to-date = Tutto aggiornato
tray-check-failed = Impossibile controllare: { $error }
tray-updates-available =
    { $count ->
        [one] { $count } aggiornamento disponibile
       *[other] { $count } aggiornamenti disponibili
    }
tray-menu-open = Apri gekko-bauh
tray-menu-check = Cerca aggiornamenti
tray-menu-quit = Esci
tray-notification-open = Apri gekko-bauh
tray-check-timeout = il controllo ha richiesto troppo tempo
tray-check-failed-silently = non è riuscito senza dire perché
tray-open-failed = impossibile aprire gekko-bauh: { $error }
tray-notify-failed = impossibile mostrare la notifica: { $error }
tray-already-running = c'è già un'icona di notifica in esecuzione.
tray-no-session-bus = nessun bus di sessione D-Bus: { $error }
tray-no-notifications = nessuna notifica del desktop: { $error }
tray-no-status-icons = il desktop non mostra le icone di notifica ({ $error }); continuo solo con le notifiche.
tray-nothing-to-show = né area di notifica né notifiche del desktop: nessun modo per avvisare
tray-interval-invalid = --interval richiede un numero di minuti maggiore di 0
tray-unknown-option = opzione sconosciuta: { $option }

## Values

value-yes = sì

## Comune a tutte le fonti

error-not-installed = { $tool } non è installato
error-no-home = $HOME non è impostata
error-unexpected-github-response = risposta inattesa da GitHub: { $error }
nothing-to-update = non c'è niente da aggiornare
confirm-uninstall-title = Disinstalla
status-upgrading-name = Aggiornamento di { $name }
status-upgrading-count =
    { $count ->
        [one] Aggiornamento di { $count } pacchetto
       *[other] Aggiornamento di { $count } pacchetti
    }
status-removing = Rimozione di { $name }
substatus-searching = { $gem }: ricerca
command-exit-status = terminato con { $status }

## Assistente root (lato client)

helper-waiting-authorization = In attesa di autorizzazione
helper-missing = l'assistente { $bus } non è installato: servono i file di data/dbus e data/polkit
helper-system-bus = bus di sistema: { $error }

## Flatpak

flatpak-checking-remotes = flatpak: consultazione dei remoti
flatpak-confirm-uninstall = Vuoi davvero disinstallare { $name }? I suoi dati in ~/.var/app vengono conservati.
flatpak-upgrading-scope = Aggiornamento di Flatpak ({ $scope })
flatpak-invalid-origin = origine flatpak non valida: { $origin }
flatpak-invalid-value = valore non valido per flatpak: { $value }
flatpak-system-installation = installazione di sistema: { $error }

## Solus (eopkg)

eopkg-timeout = superato il tempo massimo di attesa
eopkg-reading-installed = eopkg: lettura di ciò che è installato
eopkg-checking-updates = eopkg: ricerca degli aggiornamenti
eopkg-index-stale = L'indice dei repository non è aggiornato: l'elenco potrebbe essere incompleto. Viene sincronizzato durante l'aggiornamento.
eopkg-confirm-uninstall = Vuoi davvero disinstallare { $name }? Verranno rimosse anche le dipendenze rimaste orfane.
eopkg-removing-list = Vengono rimossi: { $packages }
eopkg-syncing = Sincronizzazione dei repository di Solus
eopkg-appeared-on-sync = comparso dopo la sincronizzazione
eopkg-confirm-upgrade-title = Aggiorna i pacchetti di Solus
eopkg-confirm-upgrade-body = eopkg li aggiorna in un'unica transazione:

## GitHub

github-git-timeout = git ha impiegato troppo tempo
github-not-a-repo = non è un repository GitHub: { $name }
github-invalid-name = nome non valido: { $name }
github-target-exists = { $path } esiste già; non viene sovrascritto
github-cloning = Clonazione di { $repo }
github-dirty = { $repo } ha modifiche non salvate; non viene eliminato. Se vuoi davvero scartarle, elimina { $path } a mano.

## AppImage

appimage-file-missing = { $name }: il suo file .AppImage non è stato trovato
appimage-no-update-info = { $name } non contiene informazioni di aggiornamento
appimage-checking-published = Consultazione della versione pubblicata di { $name }
appimage-already-latest = { $name } è già alla versione pubblicata
appimage-invalid-file-name = { $name }: il nome del file pubblicato non è valido
appimage-downloading = Download di { $file }
appimage-downloading-url = download di { $url }
appimage-verifying = Verifica di { $file }
appimage-sha1-mismatch = { $file }: lo SHA-1 del download non corrisponde a quello pubblicato; non è stato installato
appimage-no-sha1 = { $file }: non viene pubblicato uno SHA-1 per verificarlo; ci si fida del download HTTPS
appimage-updated = { $name } aggiornata
appimage-unsupported-arch = AppImage funziona solo su x86_64 e aarch64
appimage-source-github-url = GitHub { $repo } (dall'URL di download)
appimage-release-missing = { $repo } non ha una release «{ $tag }»
appimage-nothing-matches = { $repo } { $tag }: niente corrisponde a { $pattern }
appimage-invalid-zsync = { $url }: non è un .zsync valido
appimage-not-https = { $name }: il download non è HTTPS

## Arch (pacman e AUR)

arch-aur-no-response = nessuna risposta: { $error }
arch-aur-search-failed = la ricerca non è riuscita: { $error }
arch-computing-upgrade = Calcolo dell'aggiornamento
arch-confirm-upgrade-title = Aggiorna i pacchetti
arch-confirm-upgrade-body = Controlla cosa verrà aggiornato. Ciò che deselezioni resta alla versione attuale.
arch-repositories = repository
arch-missing-build-tools-title = Mancano gli strumenti di compilazione
arch-missing-build-tools-body = I pacchetti dell'AUR vanno compilati, e per farlo bisogna installare:
arch-resolving-aur = Risoluzione delle dipendenze dell'AUR
arch-repo-dependency = dipendenza dai repository
arch-aur-builds = AUR, da compilare: { $packages }
arch-confirm-aur-title = Installa dall'AUR
arch-confirm-aur-body =
    { $count ->
        [one] Per { $targets } bisogna compilare { $count } pacchetto dell'AUR. Prima di compilare potrai controllare ogni PKGBUILD.
       *[other] Per { $targets } bisogna compilare { $count } pacchetti dell'AUR. Prima di compilare potrai controllare ogni PKGBUILD.
    }
arch-downloading-aur = Download di { $name } dall'AUR
arch-review-pkgbuild = Controlla il PKGBUILD di { $name }
arch-installing-repo-deps = Installazione delle dipendenze dai repository
arch-building = Compilazione di { $name }
arch-makepkg-incomplete = makepkg non ha generato tutti i pacchetti di { $name }: { $files }
arch-will-be-removed = verrà rimosso
arch-installed-version = { $version } (installato)
arch-no-local-db = { $path } non esiste
arch-reading-local-db = arch: lettura del database locale
arch-checking-aur = arch: consultazione dell'AUR
arch-syncing-databases = Sincronizzazione dei database di pacman
arch-sync-failed = impossibile scaricare i nuovi database ({ $error }); si usano quelli di sistema
arch-checking-aur-status = Consultazione dell'AUR
arch-not-in-any-repo = { $name } non è in nessun repository né nell'AUR
arch-computing-dependencies = Calcolo delle dipendenze
arch-confirm-install-title = Conferma l'installazione
arch-confirm-install-body = Per installare { $name } cambiano anche questi pacchetti:
arch-checking-dependencies = Verifica delle dipendenze
arch-confirm-uninstall = Vuoi davvero disinstallare { $name }?
arch-skipped-local = non sono in nessun repository né nell'AUR, vengono saltati: { $names }
arch-in-ignorepkg = { $name } è in IgnorePkg di /etc/pacman.conf; toglilo da lì per aggiornarlo di nuovo
arch-not-installed = { $name } non è installato
arch-already-at = { $name } è già alla versione { $version }
arch-searching-version = Ricerca di { $name } { $version }
arch-version-unavailable = { $name } { $version } non è nella cache, e l'Arch Linux Archive contiene solo i repository ufficiali ({ $name } proviene da { $origin })
arch-confirm-downgrade-title = Torna a { $name } { $version }
arch-confirm-downgrade-from-archive = { $name } passerà da { $installed } a { $version }, scaricato dall'Arch Linux Archive con la sua firma.
arch-confirm-downgrade-from-cache = { $name } passerà da { $installed } a { $version }, dalla cache locale.
arch-ignore-after-downgrade = Non proporre aggiornamenti per { $name }
arch-ignore-after-downgrade-why = Altrimenti il prossimo aggiornamento lo riporterà alla versione nuova
arch-downloading-version = Download di { $name } { $version }
arch-invalid-version = versione non valida: { $version }
arch-archive-no-signature = { $name } { $version }: l'archivio di Arch non ha la firma (.sig); senza di essa non si installa
arch-archive-missing = { $name } { $version } non è né nella cache né nell'Arch Linux Archive
arch-archive-trying = provo { $url }
arch-archive-downloaded = scaricato { $path }
arch-pacman-conf-unreadable = impossibile leggere pacman.conf: { $error }
arch-plan-needs = { $package } richiede { $dependency }
arch-plan-unresolved = dipendenze non risolte: { $details }
arch-plan-conflict = { $package } è in conflitto con { $other }
arch-plan-conflicts = conflitti: { $details }
arch-plan-invalid-arch = architettura non valida: { $names }
arch-not-in-repos = { $name } non è nei repository
arch-aur-not-found = { $name } non è nell'AUR
arch-aur-unsatisfiable = { $needed_by } richiede { $dependency }, che non è installato né nei repository né nell'AUR
arch-aur-cycle = dipendenze circolari: { $chain }
arch-aur-no-pkgbuild = { $name }: il repository dell'AUR non ha un PKGBUILD

## CLI

cli-usage = uso: gekko-bauh-cli [--mock] <search TESTO | installed | updates | install [ORIGINE/]NOME | remove NOME | upgrade [NOME...] | history NOME | downgrade NOME VERSIONE | install-file appimage FILE | upgrade-file NOME FILE | set-update-url NOME [URL]>
cli-nothing-to-apply = non ci sono aggiornamenti da applicare
cli-package-not-found = pacchetto non trovato: { $name }
cli-continue = Continuare? [s/N]

## Area di notifica (aiuto)

tray-usage =
    Uso: gekko-bauh-tray [--interval MINUTI] [--no-notify]

      --interval MINUTI  ogni quanto cercare aggiornamenti (altrimenti `updates.check_interval`
                         di ~/.config/gekko-bauh/config.toml, o 5)
      --no-notify        solo l'icona, senza notifiche del desktop (altrimenti `updates.notifications`)

## Errori dell'assistente root

helper-busy = l'assistente sta già eseguendo un'altra transazione; attendi che finisca
helper-pacman-locked = pacman è occupato (esiste /var/lib/pacman/db.lck): attendi che finisca l'altra operazione
helper-polkit-failed = polkit non ha risposto: { $error }
helper-invalid-request = l'assistente ha rifiutato la richiesta: { $detail }
helper-spawn-failed = impossibile eseguirlo: { $error }

## Install from a file

error-no-install-file = { $gem } non può installare da un file
task-install-file = Installazione di { $file }

## AppImage import

appimage-not-appimage = { $file } non è una AppImage
appimage-already-imported = c'è già una AppImage chiamata { $name }; rimuovila prima
appimage-import-title = Importa { $name }
appimage-import-body = { $file } ({ $size }) verrà copiato in { $dir } con il suo avviatore e la sua icona. Versione: { $version }. Il file originale resta dov'è.
appimage-copying = Copia di { $file }
appimage-extracting = Lettura dell'avviatore e dell'icona di { $name }
appimage-no-launcher = { $file } non ha un .desktop: è stato creato un avviatore di base
appimage-imported = { $name } importata

## GitHub: build

github-build-title = Compilare { $repo }?
github-build-body =
    { $repo } è stato clonato. Si può anche compilare e installare con { $method }:

    { $command }

    La compilazione esegue codice del repository sul tuo computer (con il tuo utente, mai come root). Fallo solo se ti fidi di { $repo }.
github-option-clone-only = Solo clonare (senza compilare)
github-option-build = Compila e installa con { $method }
github-tool-missing = { $repo } si può compilare con { $method }, ma { $tool } non è installato: è stato solo clonato.
github-no-build-method = { $repo } non ha un metodo di compilazione supportato (PKGBUILD, pipx o cargo): è stato solo clonato.
github-building = Compilazione di { $repo } con { $method }
github-installing-deps = Installazione delle dipendenze di compilazione di { $repo }
github-installing-build = Installazione di ciò che ha compilato { $repo }
github-no-package-built = makepkg non ha generato alcun pacchetto per { $path }
github-build-timeout = la compilazione ha richiesto troppo tempo
github-uninstall-built-body = Oltre al clone, viene disinstallato ciò che è stato installato compilando { $repo } con { $method }: { $artifacts }
github-uninstalling-artifacts = Disinstallazione di { $artifacts }
github-rebuild-title = Ricompilare { $repo }?
github-rebuild-body =
    { $repo } è stato compilato con { $method }. Ricompilarlo e reinstallarlo con le nuove modifiche?

    { $command }

## AppImage: AppImageHub catalog

appimage-catalog-failed = impossibile leggere il catalogo di AppImageHub: { $error }
appimage-not-in-catalog = { $name } non è nel catalogo di AppImageHub
appimage-no-asset = l'ultima release di { $repo } non contiene un'AppImage per { $arch }

# Actualizar una instalada desde un archivo
error-no-upgrade-from-file = { $gem } non può aggiornare da un file
task-upgrade-from-file = Aggiornamento di { $name } da { $file }
appimage-upgrade-file-title = Aggiorna { $name } da un file
appimage-upgrade-file-body = { $file } ({ $size }) sostituirà la versione installata ({ $version }). Avviatore e comando vengono mantenuti; l'icona viene presa dal nuovo file. Il file originale resta dov'è.
appimage-upgrade-file-other-title = È { $name }?
appimage-upgrade-file-other-body = Il file dice di essere «{ $found }», ma stai aggiornando «{ $name }». Sostituirla comunque?
appimage-upgrade-file-same = { $file } è già il file installato
appimage-updated-from-to = { $name } aggiornata: { $from } → { $to }

# URL fija de actualización
error-no-update-url = { $gem } non supporta un URL di aggiornamento
appimage-invalid-update-url = { $url } non è un URL valido: deve essere https:// e senza utente né password
appimage-update-url-not-appimage = { $url } non porta a un file .AppImage
appimage-size-mismatch = { $file }: il download non ha la dimensione annunciata
cli-update-url-set = { $name } verrà aggiornata da { $url }
cli-update-url-cleared = { $name } non ha più un URL di aggiornamento
