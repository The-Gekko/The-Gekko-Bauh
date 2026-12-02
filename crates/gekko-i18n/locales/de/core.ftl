# gekko-bauh: Kern, Gems und Infobereich. Fehlende Schlüssel werden auf Englisch angezeigt.

## Fehler

error-gem-unavailable = die Quelle { $gem } ist nicht verfügbar: { $reason }
error-gem-disabled = die Quelle { $gem } ist deaktiviert
error-package-not-found = Paket nicht gefunden: { $package }
error-cancelled = der Vorgang wurde abgebrochen
error-offline = keine Internetverbindung
error-permission-denied = Zugriff verweigert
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
