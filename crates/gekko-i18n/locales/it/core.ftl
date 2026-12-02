# gekko-bauh: nucleo, gem e area di notifica. Le chiavi mancanti vengono mostrate in inglese.

## Errori

error-gem-unavailable = la fonte { $gem } non è disponibile: { $reason }
error-gem-disabled = la fonte { $gem } è disattivata
error-package-not-found = pacchetto non trovato: { $package }
error-cancelled = l'operazione è stata annullata
error-offline = nessuna connessione a internet
error-permission-denied = permesso negato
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
