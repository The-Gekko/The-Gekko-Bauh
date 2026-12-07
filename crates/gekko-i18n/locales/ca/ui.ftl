# Missatges de la interfície (gekko-ui). Les claus que faltin es mostren en anglès.

## Camps de la fitxa del paquet (info.*)

info-origin = Origen
info-version = Versió
info-latest = Última versió
info-installed = Versió instal·lada
info-votes = Vots (AUR)
info-popularity = Popularitat (AUR)
info-maintainer = Mantenidor
info-packager = Empaquetador
info-build-date = Data de compilació
info-depends = Dependències
info-out-of-date = Desactualitzat a l'AUR
info-ref = Referència
info-commit = Commit
info-eol = Fi de suport
info-component = Component
info-installed-size = Mida instal·lada
info-distribution = Distribució
info-file = Fitxer
info-file-github = Ruta del clon
info-update-source = Font d'actualització
info-update-url = URL d'actualització
info-repository = Repositori
info-branch = Branca
info-last-commit = Últim commit
info-stars = Estrelles
info-archived = Arxivat
info-build-method = Mètode de compilació
info-artifacts = Instal·lat com a
info-categories = Categories

## Temes

theme-matugen = Matugen / Sistema
theme-aurora = Aurora (Fosc)
theme-light = Clar
theme-source-aurora = Aurora
theme-source-light = Clar
theme-source-matugen-user = Matugen (gekko-bauh)
theme-source-matugen-cache = Matugen (memòria cau GTK)
theme-source-gtk-system = GTK4 del sistema
theme-source-matugen-fallback = Matugen (respatller Aurora)

## Filtres, estat, orígens, tipus i cerca

filter-all = Tots
filter-installed = Instal·lats
filter-available = Disponibles
filter-updates = Actualitzacions
filter-updates-count = Actualitzacions ({ $count })
filter-gem-all = Totes

status-ready = Llest
status-waiting-confirm = Esperant confirmació: { $title }
status-done = Operació completada
status-failed-or-cancelled = L'operació ha acabat amb errors o s'ha cancel·lat
status-working = Treballant…
status-building = Compilant…

log-prefix-info = INFO
log-prefix-warning = AVÍS
log-prefix-error = ERROR
log-confirm-requested = ? Confirmació sol·licitada: { $title }
log-task-succeeded = ✓ Tasca finalitzada amb èxit
log-task-failed = ✗ Tasca finalitzada sense èxit (error o cancel·lació)
log-cancel-requested = ⏹ Cancel·lació sol·licitada (tasca #{ $task })

notice-warning-title = Avís
notice-error-title = Error
size-unknown = Desconeguda

origin-scope-system = sistema
origin-scope-user = usuari
origin-repo = repo: { $repo }
origin-imported = Importada

kind-app = App
kind-library = Biblioteca
kind-runtime = Runtime
kind-other = Paquet

search-placeholder-mock = Cerca paquets per nom o descripció…
search-placeholder-github = Cerca a GitHub: escriu propietari/repo o gh:text…
search-placeholder-arch = Cerca als repositoris oficials i a l'AUR (Retorn o escriu 2+ lletres)…
search-placeholder-all = Cerca paquets (per a GitHub escriu propietari/repo o gh:text)…
search-placeholder-generic = Cerca paquets per nom o descripció…
search-tooltip-github = Per a GitHub escriu propietari/repo, un URL de GitHub o gh:text

## Diàleg de confirmació

confirm-lines-badge = { $count } línies
confirm-pkgbuild-hint = Revisa el PKGBUILD abans de continuar. En acceptar començarà la compilació amb makepkg.
confirm-uncheck-hint = Pots desmarcar les opcions que no vulguis incloure
confirm-badge-remove = Treu
confirm-badge-aur = AUR · Compila
confirm-badge-repo = Repositori
confirm-badge-pin = Fixa la versió
confirm-badge-locked = Obligatori
confirm-select-all = Marca'ls tots
confirm-unselect-optional = Desmarca els opcionals
confirm-cancel = Cancel·la
confirm-accept = Accepta
confirm-build = Compila

## Finestra de configuració

settings-title = Configuració
settings-heading = Configuració de Gekko Bauh
settings-subtitle = Es desa a ~/.config/gekko-bauh/config.toml sense tocar l'anterior config.yml.
settings-section-appearance = Aparença i idioma
settings-theme-label = Tema de la interfície
settings-theme-desc = Matugen segueix els colors de GTK4 / sistema.
settings-locale-label = Idioma (locale)
settings-locale-desc = Sense valor usa l'idioma del sistema. Reinicia l'aplicació per aplicar un canvi d'idioma.
settings-locale-auto = Automàtic (idioma del sistema)
settings-locale-custom = Personalitzat ({ $code })
settings-section-gems = Fonts de paquets (gems)
settings-mark-all = Marca-les totes
settings-gems-hint = Si estan totes marcades es desa sense filtre (totes les compatibles). Si canvien, el backend es reconstrueix en desar.
settings-gem-arch = Arch Linux (pacman i AUR)
settings-gem-flatpak = Flatpak (Flathub)
settings-gem-eopkg = Solus (eopkg)
settings-gem-appimage = AppImage
settings-gem-github = Repositoris de GitHub
settings-gems-empty-warning = Selecciona almenys una font de paquets.
settings-section-updates = Actualitzacions i safata
settings-interval-label = Interval de comprovació (minuts)
settings-interval-desc = Freqüència amb què la safata cerca actualitzacions.
settings-notifications-label = Avisos de l'escriptori
settings-notifications-desc = Mostra un avís quan hi hagi actualitzacions noves.
settings-tray-note = Nota: la safata (gekko-bauh-tray) llegeix la configuració en arrencar. Reinicia-la perquè agafi els canvis d'interval, avisos o fonts.
settings-save = Desa
settings-save-error-title = No s'ha pogut desar la configuració
settings-saved-title = Configuració desada
settings-saved-body = Canvis desats a config.toml.
settings-saved-restart-app = Canvis desats a config.toml. Reinicia gekko-bauh per aplicar el nou idioma.
settings-saved-restart-tray = Canvis desats a config.toml. Reinicia la safata (gekko-bauh-tray) perquè apliqui els canvis.
settings-saved-restart-both = Canvis desats a config.toml. Reinicia gekko-bauh i la safata (gekko-bauh-tray) per aplicar el nou idioma i els canvis de la safata.
settings-backend-reload-warning = No s'ha pogut recarregar el backend

## Finestra principal, taula, fitxa i registre en directe

ui-startup-error = error en iniciar els gestors de paquets: { $error }
ui-mode-mock = Backend simulat (--mock)
ui-mode-real = Sistema real
ui-header-subtitle = Tema: { $theme } · { $mode }
ui-reload-theme = Recarrega el tema
ui-refresh = Actualitza la llista
ui-upgrade-all = Actualitza-ho tot ({ $count })
ui-gem-caption = Font (gem):
ui-import-appimage = Importa una AppImage
ui-import-appimage-filter = Fitxers AppImage (*.AppImage)
ui-mock-caption = Proves mock:
ui-mock-install-yay = Instal·la yay-bin
ui-mock-install-broken = Instal·la paquete-roto
ui-mock-uninstall-neovim = Desinstal·la neovim
ui-col-package = PAQUET
ui-col-package-count = PAQUET ({ $count })
ui-col-package-paged = PAQUET ({ $shown } / { $total })
ui-col-gem = GEM / ORIGEN
ui-col-kind = TIPUS
ui-col-version = VERSIÓ
ui-col-action = ACCIÓ
ui-empty-default = No s'han trobat paquets amb aquest filtre.
ui-empty-github = Per cercar a GitHub escriu propietari/repo, un URL de GitHub o gh:text (els repositoris clonats apareixen a Instal·lats).
ui-load-more = Mostra més paquets ({ $shown } de { $total } mostrats)
ui-tab-info = Informació
ui-tab-history = Historial
ui-log-title = Registre en directe
ui-log-clear = Neteja
ui-log-toggle = Registre en directe ({ $count })
ui-cancel = Cancel·la
ui-row-aur-hint = AUR · es compila
ui-row-repo-hint = repo { $origin } · binari
ui-tooltip-aur = Arch User Repository: baixa el PKGBUILD i el compila amb makepkg
ui-tooltip-imported = AppImage importada manualment des d'un fitxer local
ui-tooltip-arch-repo = Repositori binari de pacman
ui-badge-ignored = Ignorat
ui-btn-info = Info
ui-btn-upgrade = Actualitza
ui-btn-upgrade-from-file = Actualitza des d'un fitxer…
ui-btn-uninstall = Desinstal·la
ui-btn-install = Instal·la
ui-btn-install-aur = Instal·la (AUR)
ui-inspector-placeholder = Selecciona un paquet de la taula per veure'n la informació i l'historial.
ui-ignore-updates = Ignora actualitzacions
ui-description = Descripció
ui-field-type = Tipus
ui-license = Llicència
ui-screenshots = Captures de pantalla
ui-loading-info = Carregant informació…
ui-history-empty = No hi ha historial disponible per a aquest paquet.
ui-history-not-installed = No instal·lat
ui-history-current = Actual
ui-history-downgrade = Torna a aquesta versió
ui-update-url-hint = Enllaç https:// directe que porti sempre a l'última .AppImage.
ui-update-url-placeholder = https://exemple.com/App-x86_64.AppImage
ui-update-url-save = Desa
ui-update-url-clear = Treu
