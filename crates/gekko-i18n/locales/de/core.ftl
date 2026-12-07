# gekko-bauh: Kern, Gems und Infobereich. Fehlende Schlüssel werden auf Englisch angezeigt.

## Fehler

error-gem-unavailable = die Quelle { $gem } ist nicht verfügbar: { $reason }
error-gem-disabled = die Quelle { $gem } ist deaktiviert
error-package-not-found = Paket nicht gefunden: { $package }
error-cancelled = der Vorgang wurde abgebrochen
error-offline = keine Internetverbindung
error-permission-denied = Zugriff verweigert: das Passwort wurde abgebrochen oder in der Sitzung läuft kein polkit-Agent
error-command-failed = der Befehl { $command } ist fehlgeschlagen: { $message }
error-no-ignore-updates = { $gem } unterstützt das Ignorieren von Aktualisierungen nicht
error-no-downgrade = { $gem } unterstützt keine Rückkehr zu einer früheren Version
error-questions-corrupted = interner Fehler: die offenen Rückfragen sind beschädigt

## Aufgaben

task-search = Suche nach „{ $text }“
task-installed = Installierte Pakete werden gelesen
task-updates = Suche nach Aktualisierungen
task-install = { $name } wird installiert
task-uninstall = { $name } wird deinstalliert
task-upgrade = Aktualisierung läuft
task-downgrade = { $name } wird auf { $version } zurückgesetzt

## Konfiguration

config-no-home = der Ort der Konfiguration ist unbekannt (weder $HOME noch $XDG_CONFIG_HOME ist gesetzt)
config-ignored = Konfiguration ignoriert: { $error }
config-migration-not-saved = die übernommene Konfiguration konnte nicht gespeichert werden: { $error }

## Infobereich

tray-checking = Suche nach Aktualisierungen…
tray-up-to-date = Alles ist aktuell
tray-check-failed = Prüfung fehlgeschlagen: { $error }
tray-updates-available =
    { $count ->
        [one] { $count } Aktualisierung verfügbar
       *[other] { $count } Aktualisierungen verfügbar
    }
tray-menu-open = gekko-bauh öffnen
tray-menu-check = Nach Aktualisierungen suchen
tray-menu-quit = Beenden
tray-notification-open = gekko-bauh öffnen
tray-check-timeout = die Prüfung hat zu lange gedauert
tray-check-failed-silently = ohne Angabe von Gründen fehlgeschlagen
tray-open-failed = gekko-bauh konnte nicht geöffnet werden: { $error }
tray-notify-failed = die Benachrichtigung konnte nicht angezeigt werden: { $error }
tray-already-running = es läuft bereits ein Infobereich-Symbol.
tray-no-session-bus = kein D-Bus-Sitzungsbus: { $error }
tray-no-notifications = keine Desktop-Benachrichtigungen: { $error }
tray-no-status-icons = der Desktop zeigt keine Infobereich-Symbole ({ $error }); es geht nur mit Benachrichtigungen weiter.
tray-nothing-to-show = weder Infobereich noch Desktop-Benachrichtigungen: keine Möglichkeit zu benachrichtigen
tray-interval-invalid = --interval braucht eine Anzahl Minuten größer als 0
tray-unknown-option = unbekannte Option: { $option }

## Values

value-yes = ja

## Gemeinsam für alle Quellen

error-not-installed = { $tool } ist nicht installiert
error-no-home = $HOME ist nicht gesetzt
error-unexpected-github-response = unerwartete Antwort von GitHub: { $error }
nothing-to-update = es gibt nichts zu aktualisieren
confirm-uninstall-title = Deinstallieren
status-upgrading-name = { $name } wird aktualisiert
status-upgrading-count =
    { $count ->
        [one] { $count } Paket wird aktualisiert
       *[other] { $count } Pakete werden aktualisiert
    }
status-removing = { $name } wird entfernt
substatus-searching = { $gem }: Suche läuft
command-exit-status = beendet mit { $status }

## Root-Helfer (Client-Seite)

helper-waiting-authorization = Warte auf Autorisierung
helper-missing = der Helfer { $bus } ist nicht installiert: die Dateien aus data/dbus und data/polkit werden benötigt
helper-system-bus = Systembus: { $error }

## Flatpak

flatpak-checking-remotes = flatpak: Remotes werden abgefragt
flatpak-confirm-uninstall = { $name } wirklich deinstallieren? Die Daten in ~/.var/app bleiben erhalten.
flatpak-upgrading-scope = Flatpak wird aktualisiert ({ $scope })
flatpak-invalid-origin = ungültige Flatpak-Herkunft: { $origin }
flatpak-invalid-value = ungültiger Wert für flatpak: { $value }
flatpak-system-installation = Systeminstallation: { $error }

## Solus (eopkg)

eopkg-timeout = die maximale Wartezeit wurde überschritten
eopkg-reading-installed = eopkg: Installiertes wird gelesen
eopkg-checking-updates = eopkg: Suche nach Aktualisierungen
eopkg-index-stale = Der Index der Paketquellen ist veraltet: die Liste kann unvollständig sein. Er wird beim Aktualisieren synchronisiert.
eopkg-confirm-uninstall = { $name } wirklich deinstallieren? Verwaiste Abhängigkeiten werden ebenfalls entfernt.
eopkg-removing-list = Wird entfernt: { $packages }
eopkg-syncing = Die Solus-Paketquellen werden synchronisiert
eopkg-appeared-on-sync = nach der Synchronisierung hinzugekommen
eopkg-confirm-upgrade-title = Solus-Pakete aktualisieren
eopkg-confirm-upgrade-body = eopkg aktualisiert sie in einem einzigen Vorgang:

## GitHub

github-git-timeout = git hat zu lange gebraucht
github-not-a-repo = kein GitHub-Repository: { $name }
github-invalid-name = ungültiger Name: { $name }
github-target-exists = { $path } existiert bereits; es wird nicht überschrieben
github-cloning = { $repo } wird geklont
github-dirty = { $repo } hat ungespeicherte Änderungen; es wird nicht gelöscht. Wenn du sie wirklich verwerfen willst, lösche { $path } von Hand.

## AppImage

appimage-file-missing = { $name }: die .AppImage-Datei wurde nicht gefunden
appimage-no-update-info = { $name } enthält keine Aktualisierungsinformationen
appimage-checking-published = Veröffentlichte Version von { $name } wird abgefragt
appimage-already-latest = { $name } ist bereits auf der veröffentlichten Version
appimage-invalid-file-name = { $name }: der veröffentlichte Dateiname ist ungültig
appimage-downloading = { $file } wird heruntergeladen
appimage-downloading-url = lade { $url } herunter
appimage-verifying = { $file } wird geprüft
appimage-sha1-mismatch = { $file }: der SHA-1 des Downloads stimmt nicht mit dem veröffentlichten überein; nicht installiert
appimage-no-sha1 = { $file }: es wird keine SHA-1 zum Prüfen veröffentlicht; dem HTTPS-Download wird vertraut
appimage-updated = { $name } aktualisiert
appimage-unsupported-arch = AppImage funktioniert nur auf x86_64 und aarch64
appimage-source-github-url = GitHub { $repo } (über die Download-URL)
appimage-release-missing = { $repo } hat kein Release „{ $tag }“
appimage-nothing-matches = { $repo } { $tag }: nichts passt zu { $pattern }
appimage-invalid-zsync = { $url }: keine gültige .zsync
appimage-not-https = { $name }: der Download ist nicht HTTPS

## Arch (pacman und AUR)

arch-aur-no-response = keine Antwort: { $error }
arch-aur-search-failed = die Suche ist fehlgeschlagen: { $error }
arch-computing-upgrade = Aktualisierung wird berechnet
arch-confirm-upgrade-title = Pakete aktualisieren
arch-confirm-upgrade-body = Prüfe, was aktualisiert wird. Was du abwählst, bleibt auf der aktuellen Version.
arch-repositories = Paketquellen
arch-missing-build-tools-title = Es fehlen Werkzeuge zum Bauen
arch-missing-build-tools-body = AUR-Pakete müssen gebaut werden, und dafür muss Folgendes installiert werden:
arch-resolving-aur = AUR-Abhängigkeiten werden aufgelöst
arch-repo-dependency = Abhängigkeit aus den Paketquellen
arch-aur-builds = AUR, wird gebaut: { $packages }
arch-confirm-aur-title = Aus dem AUR installieren
arch-confirm-aur-body =
    { $count ->
        [one] Für { $targets } muss { $count } AUR-Paket gebaut werden. Vor dem Bauen kannst du jedes PKGBUILD prüfen.
       *[other] Für { $targets } müssen { $count } AUR-Pakete gebaut werden. Vor dem Bauen kannst du jedes PKGBUILD prüfen.
    }
arch-downloading-aur = { $name } wird aus dem AUR heruntergeladen
arch-review-pkgbuild = Prüfe das PKGBUILD von { $name }
arch-installing-repo-deps = Abhängigkeiten aus den Paketquellen werden installiert
arch-building = { $name } wird gebaut
arch-makepkg-incomplete = makepkg hat nicht alle Pakete von { $name } erzeugt: { $files }
arch-will-be-removed = wird entfernt
arch-installed-version = { $version } (installiert)
arch-no-local-db = { $path } existiert nicht
arch-reading-local-db = arch: lokale Datenbank wird gelesen
arch-checking-aur = arch: AUR wird abgefragt
arch-syncing-databases = Die pacman-Datenbanken werden synchronisiert
arch-sync-failed = die neuen Datenbanken konnten nicht heruntergeladen werden ({ $error }); es werden die des Systems verwendet
arch-checking-aur-status = AUR wird abgefragt
arch-not-in-any-repo = { $name } ist in keiner Paketquelle und nicht im AUR
arch-computing-dependencies = Abhängigkeiten werden berechnet
arch-confirm-install-title = Installation bestätigen
arch-confirm-install-body = Für die Installation von { $name } ändern sich auch diese Pakete:
arch-checking-dependencies = Abhängigkeiten werden geprüft
arch-confirm-uninstall = { $name } wirklich deinstallieren?
arch-skipped-local = in keiner Paketquelle und nicht im AUR, werden übersprungen: { $names }
arch-in-ignorepkg = { $name } steht in IgnorePkg in /etc/pacman.conf; entferne es dort, um es wieder zu aktualisieren
arch-not-installed = { $name } ist nicht installiert
arch-already-at = { $name } ist bereits auf { $version }
arch-searching-version = Suche { $name } { $version }
arch-version-unavailable = { $name } { $version } ist nicht im Cache, und das Arch Linux Archive enthält nur die offiziellen Paketquellen ({ $name } stammt aus { $origin })
arch-confirm-downgrade-title = Zurück zu { $name } { $version }
arch-confirm-downgrade-from-archive = { $name } geht von { $installed } auf { $version }, heruntergeladen aus dem Arch Linux Archive mit Signatur.
arch-confirm-downgrade-from-cache = { $name } geht von { $installed } auf { $version }, aus dem lokalen Cache.
arch-ignore-after-downgrade = Keine Aktualisierungen für { $name } anbieten
arch-ignore-after-downgrade-why = Sonst hebt die nächste Aktualisierung die Version wieder an
arch-downloading-version = { $name } { $version } wird heruntergeladen
arch-invalid-version = ungültige Version: { $version }
arch-archive-no-signature = { $name } { $version }: im Arch-Archiv fehlt die Signatur (.sig); ohne sie wird nicht installiert
arch-archive-missing = { $name } { $version } ist weder im Cache noch im Arch Linux Archive
arch-archive-trying = versuche { $url }
arch-archive-downloaded = heruntergeladen: { $path }
arch-pacman-conf-unreadable = pacman.conf konnte nicht gelesen werden: { $error }
arch-plan-needs = { $package } braucht { $dependency }
arch-plan-unresolved = nicht aufgelöste Abhängigkeiten: { $details }
arch-plan-conflict = { $package } steht in Konflikt mit { $other }
arch-plan-conflicts = Konflikte: { $details }
arch-plan-invalid-arch = ungültige Architektur: { $names }
arch-not-in-repos = { $name } ist nicht in den Paketquellen
arch-aur-not-found = { $name } ist nicht im AUR
arch-aur-unsatisfiable = { $needed_by } braucht { $dependency }, das weder installiert noch in den Paketquellen oder im AUR ist
arch-aur-cycle = zirkuläre Abhängigkeiten: { $chain }
arch-aur-no-pkgbuild = { $name }: das AUR-Repository hat kein PKGBUILD

## CLI

cli-usage = Aufruf: gekko-bauh-cli [--mock] <search TEXT | installed | updates | install [HERKUNFT/]NAME | remove NAME | upgrade [NAME...] | history NAME | downgrade NAME VERSION | install-file appimage FILE | upgrade-file NAME FILE | set-update-url NAME [URL]>
cli-nothing-to-apply = es gibt keine Aktualisierungen anzuwenden
cli-package-not-found = Paket nicht gefunden: { $name }
cli-continue = Fortfahren? [j/N]

## Infobereich (Hilfe)

tray-usage =
    Aufruf: gekko-bauh-tray [--interval MINUTEN] [--no-notify]

      --interval MINUTEN  wie oft nach Aktualisierungen gesucht wird (sonst `updates.check_interval`
                          aus ~/.config/gekko-bauh/config.toml, oder 5)
      --no-notify         nur das Symbol, keine Desktop-Benachrichtigungen (sonst `updates.notifications`)

## Fehler des Root-Helfers

helper-busy = der Helfer führt bereits einen anderen Vorgang aus; warte, bis er fertig ist
helper-pacman-locked = pacman ist beschäftigt (/var/lib/pacman/db.lck existiert): warte, bis der andere Vorgang fertig ist
helper-polkit-failed = polkit hat nicht geantwortet: { $error }
helper-invalid-request = der Helfer hat die Anfrage abgelehnt: { $detail }
helper-spawn-failed = konnte nicht ausgeführt werden: { $error }

## Install from a file

error-no-install-file = { $gem } kann nicht aus einer Datei installieren
task-install-file = { $file } wird installiert

## AppImage import

appimage-not-appimage = { $file } ist keine AppImage
appimage-already-imported = es gibt bereits eine AppImage namens { $name }; entferne sie zuerst
appimage-import-title = { $name } importieren
appimage-import-body = { $file } ({ $size }) wird mit Starter und Symbol nach { $dir } kopiert. Version: { $version }. Die Originaldatei bleibt, wo sie ist.
appimage-copying = { $file } wird kopiert
appimage-extracting = Starter und Symbol von { $name } werden gelesen
appimage-no-launcher = { $file } enthält keine .desktop-Datei: es wurde ein einfacher Starter erstellt
appimage-imported = { $name } importiert

## GitHub: build

github-build-title = { $repo } bauen?
github-build-body =
    { $repo } wurde geklont. Es kann auch mit { $method } gebaut und installiert werden:

    { $command }

    Beim Bauen wird Code aus dem Repository auf deinem Computer ausgeführt (als dein Benutzer, nie als root). Tu es nur, wenn du { $repo } vertraust.
github-option-clone-only = Nur klonen (nicht bauen)
github-option-build = Mit { $method } bauen und installieren
github-tool-missing = { $repo } kann mit { $method } gebaut werden, aber { $tool } ist nicht installiert: es wurde nur geklont.
github-no-build-method = { $repo } hat keine unterstützte Bauweise (PKGBUILD, pipx oder cargo): es wurde nur geklont.
github-building = { $repo } wird mit { $method } gebaut
github-installing-deps = Bauabhängigkeiten von { $repo } werden installiert
github-installing-build = Was { $repo } gebaut hat, wird installiert
github-no-package-built = makepkg hat für { $path } kein Paket erzeugt
github-build-timeout = das Bauen hat zu lange gedauert
github-uninstall-built-body = Neben dem Klon wird deinstalliert, was beim Bauen von { $repo } mit { $method } installiert wurde: { $artifacts }
github-uninstalling-artifacts = { $artifacts } wird deinstalliert
github-rebuild-title = { $repo } neu bauen?
github-rebuild-body =
    { $repo } wurde mit { $method } gebaut. Mit den neuen Änderungen neu bauen und installieren?

    { $command }

## AppImage: AppImageHub catalog

appimage-catalog-failed = der AppImageHub-Katalog konnte nicht gelesen werden: { $error }
appimage-not-in-catalog = { $name } ist nicht im AppImageHub-Katalog
appimage-no-asset = das neueste Release von { $repo } enthält keine AppImage für { $arch }

# Actualizar una instalada desde un archivo
error-no-upgrade-from-file = { $gem } kann nicht aus einer Datei aktualisieren
task-upgrade-from-file = { $name } wird aus { $file } aktualisiert
appimage-upgrade-file-title = { $name } aus einer Datei aktualisieren
appimage-upgrade-file-body = { $file } ({ $size }) ersetzt die installierte Version ({ $version }). Starter und Befehl bleiben erhalten; das Symbol kommt aus der neuen Datei. Die Originaldatei bleibt, wo sie ist.
appimage-upgrade-file-other-title = Ist das { $name }?
appimage-upgrade-file-other-body = Die Datei gibt sich als „{ $found }“ aus, du aktualisierst aber „{ $name }“. Trotzdem ersetzen?
appimage-upgrade-file-same = { $file } ist bereits die installierte Datei
appimage-updated-from-to = { $name } aktualisiert: { $from } → { $to }

# URL fija de actualización
error-no-update-url = { $gem } unterstützt keine Update-URL
appimage-invalid-update-url = { $url } ist keine gültige URL: sie muss mit https:// beginnen und darf weder Benutzer noch Passwort enthalten
appimage-update-url-not-appimage = { $url } führt zu keiner .AppImage-Datei
appimage-size-mismatch = { $file }: der Download hat nicht die angekündigte Größe
cli-update-url-set = { $name } wird von { $url } aktualisiert
cli-update-url-cleared = { $name } hat keine Update-URL mehr
