# Meldungen der Oberfläche (gekko-ui). Fehlende Schlüssel werden auf Englisch angezeigt.

## Felder der Paketansicht (info.*)

info-origin = Herkunft
info-version = Version
info-latest = Neueste Version
info-installed = Installierte Version
info-votes = Stimmen (AUR)
info-popularity = Beliebtheit (AUR)
info-maintainer = Betreuer
info-packager = Paketbauer
info-build-date = Erstellungsdatum
info-depends = Abhängigkeiten
info-out-of-date = Im AUR veraltet
info-ref = Referenz
info-commit = Commit
info-eol = Supportende
info-component = Komponente
info-installed-size = Installierte Größe
info-distribution = Distribution
info-file = Datei
info-file-github = Klon-Pfad
info-update-source = Aktualisierungsquelle
info-update-url = Update-URL
info-repository = Repository
info-branch = Branch
info-last-commit = Letzter Commit
info-stars = Sterne
info-archived = Archiviert
info-build-method = Build-Methode
info-artifacts = Installiert als
info-categories = Kategorien

## Themen

theme-matugen = Matugen / System
theme-aurora = Aurora (Dunkel)
theme-light = Hell
theme-source-aurora = Aurora
theme-source-light = Hell
theme-source-matugen-user = Matugen (gekko-bauh)
theme-source-matugen-cache = Matugen (GTK-Cache)
theme-source-gtk-system = System-GTK4
theme-source-matugen-fallback = Matugen (Aurora-Ausweichthema)

## Filter, Status, Herkunft, Typen und Suche

filter-all = Alle
filter-installed = Installiert
filter-available = Verfügbar
filter-updates = Aktualisierungen
filter-updates-count = Aktualisierungen ({ $count })
filter-gem-all = Alle

status-ready = Bereit
status-waiting-confirm = Warte auf Bestätigung: { $title }
status-done = Vorgang abgeschlossen
status-failed-or-cancelled = Der Vorgang wurde mit Fehlern beendet oder abgebrochen
status-working = Läuft…
status-building = Wird gebaut…

log-prefix-info = INFO
log-prefix-warning = HINWEIS
log-prefix-error = FEHLER
log-confirm-requested = ? Bestätigung angefordert: { $title }
log-task-succeeded = ✓ Aufgabe erfolgreich abgeschlossen
log-task-failed = ✗ Aufgabe nicht erfolgreich beendet (Fehler oder Abbruch)
log-cancel-requested = ⏹ Abbruch angefordert (Aufgabe #{ $task })

notice-warning-title = Hinweis
notice-error-title = Fehler
size-unknown = Unbekannt

origin-scope-system = System
origin-scope-user = Benutzer
origin-repo = Repo: { $repo }
origin-imported = Importiert

kind-app = App
kind-library = Bibliothek
kind-runtime = Laufzeitumgebung
kind-other = Paket

search-placeholder-mock = Pakete nach Name oder Beschreibung suchen…
search-placeholder-github = Auf GitHub suchen: besitzer/repo oder gh:Text eingeben…
search-placeholder-arch = In offiziellen Paketquellen und im AUR suchen (Enter oder 2+ Zeichen)…
search-placeholder-all = Pakete suchen (für GitHub besitzer/repo oder gh:Text eingeben)…
search-placeholder-generic = Pakete nach Name oder Beschreibung suchen…
search-tooltip-github = Für GitHub besitzer/repo, eine GitHub-URL oder gh:Text eingeben

## Bestätigungsdialog

confirm-lines-badge = { $count } Zeilen
confirm-pkgbuild-hint = Prüfe das PKGBUILD, bevor du fortfährst. Mit dem Bestätigen startet der Bau mit makepkg.
confirm-uncheck-hint = Du kannst Optionen abwählen, die nicht enthalten sein sollen
confirm-badge-remove = Entfernen
confirm-badge-aur = AUR · Bauen
confirm-badge-repo = Paketquelle
confirm-badge-pin = Version festhalten
confirm-badge-locked = Erforderlich
confirm-select-all = Alle auswählen
confirm-unselect-optional = Optionale abwählen
confirm-cancel = Abbrechen
confirm-accept = Bestätigen
confirm-build = Bauen

## Einstellungsfenster

settings-title = Einstellungen
settings-heading = Gekko-Bauh-Einstellungen
settings-subtitle = Wird in ~/.config/gekko-bauh/config.toml gespeichert, ohne eine vorhandene config.yml zu verändern.
settings-section-appearance = Erscheinungsbild und Sprache
settings-theme-label = Oberflächenthema
settings-theme-desc = Matugen folgt den GTK4-/Systemfarben.
settings-locale-label = Sprache (Locale)
settings-locale-desc = Ohne Wert wird die Systemsprache verwendet. Starte die App neu, um Sprachänderungen anzuwenden.
settings-locale-auto = Automatisch (Systemsprache)
settings-locale-custom = Benutzerdefiniert ({ $code })
settings-section-gems = Paketquellen (Gems)
settings-mark-all = Alle auswählen
settings-gems-hint = Sind alle ausgewählt, wird ohne Filter gespeichert (alle unterstützten Quellen). Bei Änderungen wird das Backend beim Speichern neu geladen.
settings-gem-arch = Arch Linux (pacman und AUR)
settings-gem-flatpak = Flatpak (Flathub)
settings-gem-eopkg = Solus (eopkg)
settings-gem-appimage = AppImage
settings-gem-github = GitHub-Repositories
settings-gems-empty-warning = Wähle mindestens eine Paketquelle aus.
settings-section-updates = Aktualisierungen und Infobereich
settings-interval-label = Prüfintervall (Minuten)
settings-interval-desc = Wie oft der Infobereich nach Aktualisierungen sucht.
settings-notifications-label = Desktop-Benachrichtigungen
settings-notifications-desc = Zeigt eine Benachrichtigung an, wenn neue Aktualisierungen verfügbar sind.
settings-tray-note = Hinweis: Der Infobereich (gekko-bauh-tray) liest die Konfiguration beim Start. Starte ihn neu, damit Änderungen an Intervall, Benachrichtigungen oder Quellen wirksam werden.
settings-save = Speichern
settings-save-error-title = Einstellungen konnten nicht gespeichert werden
settings-saved-title = Einstellungen gespeichert
settings-saved-body = Änderungen in config.toml gespeichert.
settings-saved-restart-app = Änderungen in config.toml gespeichert. Starte gekko-bauh neu, um die neue Sprache anzuwenden.
settings-saved-restart-tray = Änderungen in config.toml gespeichert. Starte den Infobereich (gekko-bauh-tray) neu, um die Änderungen anzuwenden.
settings-saved-restart-both = Änderungen in config.toml gespeichert. Starte gekko-bauh und den Infobereich (gekko-bauh-tray) neu, um Sprache und Infobereich-Einstellungen anzuwenden.
settings-backend-reload-warning = Backend konnte nicht neu geladen werden

## Hauptfenster, Tabelle, Detailansicht und Live-Protokoll

ui-startup-error = Fehler beim Starten der Paketverwalter: { $error }
ui-mode-mock = Simuliertes Backend (--mock)
ui-mode-real = Echtes System
ui-header-subtitle = Thema: { $theme } · { $mode }
ui-reload-theme = Thema neu laden
ui-refresh = Aktualisieren
ui-upgrade-all = Alle aktualisieren ({ $count })
ui-gem-caption = Quelle (Gem):
ui-import-appimage = AppImage importieren
ui-import-appimage-filter = AppImage-Dateien (*.AppImage)
ui-mock-caption = Mock-Tests:
ui-mock-install-yay = yay-bin installieren
ui-mock-install-broken = paquete-roto installieren
ui-mock-uninstall-neovim = neovim deinstallieren
ui-col-package = PAKET
ui-col-package-count = PAKET ({ $count })
ui-col-package-paged = PAKET ({ $shown } / { $total })
ui-col-gem = GEM / HERKUNFT
ui-col-kind = TYP
ui-col-version = VERSION
ui-col-action = AKTION
ui-empty-default = Keine Pakete für diesen Filter gefunden.
ui-empty-github = Gib für die GitHub-Suche besitzer/repo, eine GitHub-URL oder gh:Text ein (geklonte Repositories erscheinen unter Installiert).
ui-load-more = Weitere Pakete anzeigen ({ $shown } von { $total } angezeigt)
ui-tab-info = Informationen
ui-tab-history = Verlauf
ui-log-title = Live-Protokoll
ui-log-clear = Leeren
ui-log-toggle = Live-Protokoll ({ $count })
ui-cancel = Abbrechen
ui-row-aur-hint = AUR · wird gebaut
ui-row-repo-hint = Repo { $origin } · binär
ui-tooltip-aur = Arch User Repository: lädt das PKGBUILD herunter und baut mit makepkg
ui-tooltip-imported = AppImage manuell aus einer lokalen Datei importiert
ui-tooltip-arch-repo = Binäre pacman-Paketquelle
ui-badge-ignored = Ignoriert
ui-btn-info = Info
ui-btn-upgrade = Aktualisieren
ui-btn-upgrade-from-file = Aus Datei aktualisieren…
ui-btn-uninstall = Deinstallieren
ui-btn-install = Installieren
ui-btn-install-aur = Installieren (AUR)
ui-inspector-placeholder = Wähle ein Paket aus der Tabelle, um Informationen und Verlauf anzuzeigen.
ui-ignore-updates = Aktualisierungen ignorieren
ui-description = Beschreibung
ui-field-type = Typ
ui-license = Lizenz
ui-screenshots = Bildschirmfotos
ui-loading-info = Informationen werden geladen…
ui-history-empty = Für dieses Paket ist kein Verlauf verfügbar.
ui-history-not-installed = Nicht installiert
ui-history-current = Aktuell
ui-history-downgrade = Zu dieser Version zurückkehren
ui-update-url-hint = Direkter https://-Link, der immer auf die neueste .AppImage zeigt.
ui-update-url-placeholder = https://beispiel.de/App-x86_64.AppImage
ui-update-url-save = Speichern
ui-update-url-clear = Entfernen
