# Messaggi dell'interfaccia (gekko-ui). Le chiavi mancanti vengono mostrate in inglese.

## Campi della scheda del pacchetto (info.*)

info-origin = Origine
info-version = Versione
info-latest = Ultima versione
info-installed = Versione installata
info-votes = Voti (AUR)
info-popularity = Popolarità (AUR)
info-maintainer = Manutentore
info-packager = Creatore pacchetto
info-build-date = Data di compilazione
info-depends = Dipendenze
info-out-of-date = Obsoleto nell'AUR
info-ref = Riferimento
info-commit = Commit
info-eol = Fine supporto
info-component = Componente
info-installed-size = Dimensione installata
info-distribution = Distribuzione
info-file = File
info-file-github = Percorso del clone
info-update-source = Fonte di aggiornamento
info-update-url = URL di aggiornamento
info-repository = Repository
info-branch = Branch
info-last-commit = Ultimo commit
info-stars = Stelle
info-archived = Archiviato
info-build-method = Metodo di compilazione
info-artifacts = Installato come
info-categories = Categorie

## Temi

theme-matugen = Matugen / Sistema
theme-aurora = Aurora (Scuro)
theme-light = Chiaro
theme-source-aurora = Aurora
theme-source-light = Chiaro
theme-source-matugen-user = Matugen (gekko-bauh)
theme-source-matugen-cache = Matugen (cache GTK)
theme-source-gtk-system = GTK4 di sistema
theme-source-matugen-fallback = Matugen (ripristino Aurora)

## Filtri, stato, origini, tipi e ricerca

filter-all = Tutti
filter-installed = Installati
filter-available = Disponibili
filter-updates = Aggiornamenti
filter-updates-count = Aggiornamenti ({ $count })
filter-gem-all = Tutte

status-ready = Pronto
status-waiting-confirm = In attesa di conferma: { $title }
status-done = Operazione completata
status-failed-or-cancelled = L'operazione è terminata con errori o è stata annullata
status-working = In corso…
status-building = Compilazione…

log-prefix-info = INFO
log-prefix-warning = AVVISO
log-prefix-error = ERRORE
log-confirm-requested = ? Conferma richiesta: { $title }
log-task-succeeded = ✓ Attività completata con successo
log-task-failed = ✗ Attività terminata senza successo (errore o annullamento)
log-cancel-requested = ⏹ Annullamento richiesto (attività #{ $task })

notice-warning-title = Avviso
notice-error-title = Errore
size-unknown = Sconosciuta

origin-scope-system = sistema
origin-scope-user = utente
origin-repo = repo: { $repo }
origin-imported = Importata

kind-app = App
kind-library = Libreria
kind-runtime = Runtime
kind-other = Pacchetto

search-placeholder-mock = Cerca pacchetti per nome o descrizione…
search-placeholder-github = Cerca su GitHub: scrivi proprietario/repo o gh:testo…
search-placeholder-arch = Cerca nei repository ufficiali e nell'AUR (Invio o scrivi 2+ lettere)…
search-placeholder-all = Cerca pacchetti (per GitHub scrivi proprietario/repo o gh:testo)…
search-placeholder-generic = Cerca pacchetti per nome o descrizione…
search-tooltip-github = Per GitHub scrivi proprietario/repo, un URL di GitHub o gh:testo

## Finestra di conferma

confirm-lines-badge = { $count } righe
confirm-pkgbuild-hint = Controlla il PKGBUILD prima di continuare. Accettando inizierà la compilazione con makepkg.
confirm-uncheck-hint = Puoi deselezionare le opzioni che non vuoi includere
confirm-badge-remove = Rimuovi
confirm-badge-aur = AUR · Compila
confirm-badge-repo = Repository
confirm-badge-pin = Fissa versione
confirm-badge-locked = Obbligatorio
confirm-select-all = Seleziona tutto
confirm-unselect-optional = Deseleziona opzionali
confirm-cancel = Annulla
confirm-accept = Accetta
confirm-build = Compila

## Finestra delle impostazioni

settings-title = Impostazioni
settings-heading = Impostazioni di Gekko Bauh
settings-subtitle = Salvate in ~/.config/gekko-bauh/config.toml senza toccare il vecchio config.yml.
settings-section-appearance = Aspetto e lingua
settings-theme-label = Tema dell'interfaccia
settings-theme-desc = Matugen segue i colori di GTK4 / di sistema.
settings-locale-label = Lingua (locale)
settings-locale-desc = Senza valore usa la lingua di sistema. Riavvia l'applicazione per applicare il cambio di lingua.
settings-locale-auto = Automatica (lingua di sistema)
settings-locale-custom = Personalizzata ({ $code })
settings-section-gems = Fonti di pacchetti (gem)
settings-mark-all = Seleziona tutte
settings-gems-hint = Se sono tutte selezionate salva senza filtro (tutte le fonti compatibili). Se cambiano, il backend viene ricostruito al salvataggio.
settings-gem-arch = Arch Linux (pacman e AUR)
settings-gem-flatpak = Flatpak (Flathub)
settings-gem-eopkg = Solus (eopkg)
settings-gem-appimage = AppImage
settings-gem-github = Repository GitHub
settings-gems-empty-warning = Seleziona almeno una fonte di pacchetti.
settings-section-updates = Aggiornamenti e area di notifica
settings-interval-label = Intervallo di controllo (minuti)
settings-interval-desc = Ogni quanto l'area di notifica cerca aggiornamenti.
settings-notifications-label = Notifiche del desktop
settings-notifications-desc = Mostra una notifica quando ci sono nuovi aggiornamenti.
settings-tray-note = Nota: l'area di notifica (gekko-bauh-tray) legge la configurazione all'avvio. Riavviala per applicare le modifiche a intervallo, notifiche o fonti.
settings-save = Salva
settings-save-error-title = Impossibile salvare le impostazioni
settings-saved-title = Impostazioni salvate
settings-saved-body = Modifiche salvate in config.toml.
settings-saved-restart-app = Modifiche salvate in config.toml. Riavvia gekko-bauh per applicare la nuova lingua.
settings-saved-restart-tray = Modifiche salvate in config.toml. Riavvia l'area di notifica (gekko-bauh-tray) per applicare le modifiche.
settings-saved-restart-both = Modifiche salvate in config.toml. Riavvia gekko-bauh e l'area di notifica (gekko-bauh-tray) per applicare la nuova lingua e le impostazioni dell'area di notifica.
settings-backend-reload-warning = Impossibile ricaricare il backend

## Finestra principale, tabella, scheda e log in diretta

ui-startup-error = errore all'avvio dei gestori di pacchetti: { $error }
ui-mode-mock = Backend simulato (--mock)
ui-mode-real = Sistema reale
ui-header-subtitle = Tema: { $theme } · { $mode }
ui-reload-theme = Ricarica tema
ui-refresh = Aggiorna
ui-upgrade-all = Aggiorna tutto ({ $count })
ui-gem-caption = Fonte (gem):
ui-import-appimage = Importa AppImage
ui-import-appimage-filter = File AppImage (*.AppImage)
ui-mock-caption = Test mock:
ui-mock-install-yay = Installa yay-bin
ui-mock-install-broken = Installa paquete-roto
ui-mock-uninstall-neovim = Disinstalla neovim
ui-col-package = PACCHETTO
ui-col-package-count = PACCHETTO ({ $count })
ui-col-package-paged = PACCHETTO ({ $shown } / { $total })
ui-col-gem = GEM / ORIGINE
ui-col-kind = TIPO
ui-col-version = VERSIONE
ui-col-action = AZIONE
ui-empty-default = Nessun pacchetto trovato con questo filtro.
ui-empty-github = Per cercare su GitHub scrivi proprietario/repo, un URL di GitHub o gh:testo (i repository clonati appaiono in Installati).
ui-load-more = Mostra altri pacchetti ({ $shown } di { $total } mostrati)
ui-tab-info = Informazioni
ui-tab-history = Cronologia
ui-log-title = Log in diretta
ui-log-clear = Pulisci
ui-log-toggle = Log in diretta ({ $count })
ui-cancel = Annulla
ui-row-aur-hint = AUR · da compilare
ui-row-repo-hint = repo { $origin } · binario
ui-tooltip-aur = Arch User Repository: scarica il PKGBUILD e compila con makepkg
ui-tooltip-imported = AppImage importata manualmente da un file locale
ui-tooltip-arch-repo = Repository binario di pacman
ui-badge-ignored = Ignorato
ui-btn-info = Info
ui-btn-upgrade = Aggiorna
ui-btn-upgrade-from-file = Aggiorna da file…
ui-btn-uninstall = Disinstalla
ui-btn-install = Installa
ui-btn-install-aur = Installa (AUR)
ui-inspector-placeholder = Seleziona un pacchetto dalla tabella per vederne informazioni e cronologia.
ui-ignore-updates = Ignora aggiornamenti
ui-description = Descrizione
ui-field-type = Tipo
ui-license = Licenza
ui-screenshots = Schermate
ui-loading-info = Caricamento informazioni…
ui-history-empty = Nessuna cronologia disponibile per questo pacchetto.
ui-history-not-installed = Non installato
ui-history-current = Attuale
ui-history-downgrade = Torna a questa versione
ui-update-url-hint = Link https:// diretto che punta sempre all'ultima .AppImage.
ui-update-url-placeholder = https://esempio.it/App-x86_64.AppImage
ui-update-url-save = Salva
ui-update-url-clear = Rimuovi
