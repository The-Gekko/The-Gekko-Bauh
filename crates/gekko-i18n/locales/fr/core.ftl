# gekko-bauh : noyau, gems et zone de notification. Les clés manquantes s'affichent en anglais.

## Erreurs

error-gem-unavailable = la source { $gem } n'est pas disponible : { $reason }
error-gem-disabled = la source { $gem } est désactivée
error-package-not-found = paquet introuvable : { $package }
error-cancelled = l'opération a été annulée
error-offline = pas de connexion à internet
error-permission-denied = permission refusée
error-command-failed = la commande { $command } a échoué : { $message }
error-no-ignore-updates = { $gem } ne permet pas d'ignorer les mises à jour
error-no-downgrade = { $gem } ne permet pas de revenir à une version précédente
error-questions-corrupted = erreur interne : les questions en attente sont corrompues

## Tâches

task-search = Recherche de « { $text } »
task-installed = Lecture des paquets installés
task-updates = Recherche des mises à jour
task-install = Installation de { $name }
task-uninstall = Désinstallation de { $name }
task-upgrade = Mise à jour
task-downgrade = Retour de { $name } à { $version }

## Configuration

config-no-home = impossible de savoir où se trouve la configuration (ni $HOME ni $XDG_CONFIG_HOME)
config-ignored = configuration ignorée : { $error }
config-migration-not-saved = impossible d'enregistrer la configuration migrée : { $error }

## Zone de notification

tray-checking = Recherche des mises à jour…
tray-up-to-date = Tout est à jour
tray-check-failed = Vérification impossible : { $error }
tray-updates-available =
    { $count ->
        [one] { $count } mise à jour disponible
       *[other] { $count } mises à jour disponibles
    }
tray-menu-open = Ouvrir gekko-bauh
tray-menu-check = Rechercher des mises à jour
tray-menu-quit = Quitter
tray-notification-open = Ouvrir gekko-bauh
tray-check-timeout = la vérification a pris trop de temps
tray-check-failed-silently = échec sans explication
tray-open-failed = impossible d'ouvrir gekko-bauh : { $error }
tray-notify-failed = impossible d'afficher la notification : { $error }
tray-already-running = une icône de notification est déjà en cours d'exécution.
tray-no-session-bus = pas de bus de session D-Bus : { $error }
tray-no-notifications = pas de notifications du bureau : { $error }
tray-no-status-icons = le bureau n'affiche pas les icônes de notification ({ $error }) ; je continue avec les notifications seulement.
tray-nothing-to-show = ni zone de notification ni notifications du bureau : aucun moyen de prévenir
tray-interval-invalid = --interval demande un nombre de minutes supérieur à 0
tray-unknown-option = option inconnue : { $option }

## Values

value-yes = oui
