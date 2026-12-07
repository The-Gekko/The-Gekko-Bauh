# gekko-bauh : noyau, gems et zone de notification. Les clés manquantes s'affichent en anglais.

## Erreurs

error-gem-unavailable = la source { $gem } n'est pas disponible : { $reason }
error-gem-disabled = la source { $gem } est désactivée
error-package-not-found = paquet introuvable : { $package }
error-cancelled = l'opération a été annulée
error-offline = pas de connexion à internet
error-permission-denied = permission refusée : le mot de passe a été annulé ou il n'y a pas d'agent polkit dans la session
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

## Commun à toutes les sources

error-not-installed = { $tool } n'est pas installé
error-no-home = $HOME n'est pas défini
error-unexpected-github-response = réponse inattendue de GitHub : { $error }
nothing-to-update = il n'y a rien à mettre à jour
confirm-uninstall-title = Désinstaller
status-upgrading-name = Mise à jour de { $name }
status-upgrading-count =
    { $count ->
        [one] Mise à jour de { $count } paquet
       *[other] Mise à jour de { $count } paquets
    }
status-removing = Suppression de { $name }
substatus-searching = { $gem } : recherche
command-exit-status = terminé avec { $status }

## Assistant root (côté client)

helper-waiting-authorization = En attente d'autorisation
helper-missing = l'assistant { $bus } n'est pas installé : les fichiers de data/dbus et data/polkit sont nécessaires
helper-system-bus = bus système : { $error }

## Flatpak

flatpak-checking-remotes = flatpak : consultation des dépôts distants
flatpak-confirm-uninstall = Voulez-vous vraiment désinstaller { $name } ? Ses données dans ~/.var/app sont conservées.
flatpak-upgrading-scope = Mise à jour de Flatpak ({ $scope })
flatpak-invalid-origin = origine flatpak non valide : { $origin }
flatpak-invalid-value = valeur non valide pour flatpak : { $value }
flatpak-system-installation = installation système : { $error }

## Solus (eopkg)

eopkg-timeout = le temps d'attente maximal a été dépassé
eopkg-reading-installed = eopkg : lecture de ce qui est installé
eopkg-checking-updates = eopkg : recherche des mises à jour
eopkg-index-stale = L'index des dépôts est obsolète : la liste peut être incomplète. Il est synchronisé lors de la mise à jour.
eopkg-confirm-uninstall = Voulez-vous vraiment désinstaller { $name } ? Les dépendances devenues orphelines seront aussi supprimées.
eopkg-removing-list = Suppression : { $packages }
eopkg-syncing = Synchronisation des dépôts de Solus
eopkg-appeared-on-sync = apparu lors de la synchronisation
eopkg-confirm-upgrade-title = Mettre à jour les paquets Solus
eopkg-confirm-upgrade-body = eopkg les met à jour en une seule transaction :

## GitHub

github-git-timeout = git a pris trop de temps
github-not-a-repo = ce n'est pas un dépôt GitHub : { $name }
github-invalid-name = nom non valide : { $name }
github-target-exists = { $path } existe déjà ; il n'est pas écrasé
github-cloning = Clonage de { $repo }
github-dirty = { $repo } a des modifications non enregistrées ; il n'est pas supprimé. Si vous voulez vraiment les abandonner, supprimez { $path } à la main.

## AppImage

appimage-file-missing = { $name } : son fichier .AppImage est introuvable
appimage-no-update-info = { $name } ne contient aucune information de mise à jour
appimage-checking-published = Consultation de la version publiée de { $name }
appimage-already-latest = { $name } est déjà à la version publiée
appimage-invalid-file-name = { $name } : le nom du fichier publié n'est pas valide
appimage-downloading = Téléchargement de { $file }
appimage-downloading-url = téléchargement de { $url }
appimage-verifying = Vérification de { $file }
appimage-sha1-mismatch = { $file } : le SHA-1 du téléchargement ne correspond pas à celui publié ; non installé
appimage-no-sha1 = { $file } : aucun SHA-1 n'est publié pour le vérifier ; le téléchargement HTTPS est jugé fiable
appimage-updated = { $name } mise à jour
appimage-unsupported-arch = AppImage ne fonctionne que sur x86_64 et aarch64
appimage-source-github-url = GitHub { $repo } (d'après l'URL de téléchargement)
appimage-release-missing = { $repo } n'a pas de version « { $tag } »
appimage-nothing-matches = { $repo } { $tag } : rien ne correspond à { $pattern }
appimage-invalid-zsync = { $url } : ce n'est pas un .zsync valide
appimage-not-https = { $name } : le téléchargement n'est pas en HTTPS

## Arch (pacman et AUR)

arch-aur-no-response = pas de réponse : { $error }
arch-aur-search-failed = la recherche a échoué : { $error }
arch-computing-upgrade = Calcul de la mise à jour
arch-confirm-upgrade-title = Mettre à jour les paquets
arch-confirm-upgrade-body = Vérifiez ce qui sera mis à jour. Ce que vous décochez reste à sa version actuelle.
arch-repositories = dépôts
arch-missing-build-tools-title = Il manque des outils de compilation
arch-missing-build-tools-body = Les paquets de l'AUR doivent être compilés, et pour cela il faut installer :
arch-resolving-aur = Résolution des dépendances de l'AUR
arch-repo-dependency = dépendance des dépôts
arch-aur-builds = AUR, compilé : { $packages }
arch-confirm-aur-title = Installer depuis l'AUR
arch-confirm-aur-body =
    { $count ->
        [one] Pour { $targets }, il faut compiler { $count } paquet de l'AUR. Vous pourrez vérifier chaque PKGBUILD avant la compilation.
       *[other] Pour { $targets }, il faut compiler { $count } paquets de l'AUR. Vous pourrez vérifier chaque PKGBUILD avant la compilation.
    }
arch-downloading-aur = Téléchargement de { $name } depuis l'AUR
arch-review-pkgbuild = Vérifiez le PKGBUILD de { $name }
arch-installing-repo-deps = Installation des dépendances des dépôts
arch-building = Compilation de { $name }
arch-makepkg-incomplete = makepkg n'a pas produit tous les paquets de { $name } : { $files }
arch-will-be-removed = sera supprimé
arch-installed-version = { $version } (installé)
arch-no-local-db = { $path } n'existe pas
arch-reading-local-db = arch : lecture de la base locale
arch-checking-aur = arch : consultation de l'AUR
arch-syncing-databases = Synchronisation des bases de données de pacman
arch-sync-failed = impossible de télécharger les nouvelles bases ({ $error }) ; celles du système sont utilisées
arch-checking-aur-status = Consultation de l'AUR
arch-not-in-any-repo = { $name } n'est dans aucun dépôt ni dans l'AUR
arch-computing-dependencies = Calcul des dépendances
arch-confirm-install-title = Confirmer l'installation
arch-confirm-install-body = Installer { $name } modifie aussi ces paquets :
arch-checking-dependencies = Vérification des dépendances
arch-confirm-uninstall = Voulez-vous vraiment désinstaller { $name } ?
arch-skipped-local = absents des dépôts et de l'AUR, ignorés : { $names }
arch-in-ignorepkg = { $name } est dans IgnorePkg de /etc/pacman.conf ; retirez-le de là pour le mettre à jour à nouveau
arch-not-installed = { $name } n'est pas installé
arch-already-at = { $name } est déjà en version { $version }
arch-searching-version = Recherche de { $name } { $version }
arch-version-unavailable = { $name } { $version } n'est pas dans le cache, et l'Arch Linux Archive ne contient que les dépôts officiels ({ $name } vient de { $origin })
arch-confirm-downgrade-title = Revenir à { $name } { $version }
arch-confirm-downgrade-from-archive = { $name } passera de { $installed } à { $version }, téléchargé depuis l'Arch Linux Archive avec sa signature.
arch-confirm-downgrade-from-cache = { $name } passera de { $installed } à { $version }, depuis le cache local.
arch-ignore-after-downgrade = Ne pas proposer de mises à jour pour { $name }
arch-ignore-after-downgrade-why = Sinon, la prochaine mise à jour le fera remonter de version
arch-downloading-version = Téléchargement de { $name } { $version }
arch-invalid-version = version non valide : { $version }
arch-archive-no-signature = { $name } { $version } : l'archive d'Arch n'a pas de signature (.sig) ; il n'est pas installé sans elle
arch-archive-missing = { $name } { $version } n'est ni dans le cache ni dans l'Arch Linux Archive
arch-archive-trying = essai de { $url }
arch-archive-downloaded = téléchargé : { $path }
arch-pacman-conf-unreadable = impossible de lire pacman.conf : { $error }
arch-plan-needs = { $package } a besoin de { $dependency }
arch-plan-unresolved = dépendances non résolues : { $details }
arch-plan-conflict = { $package } est en conflit avec { $other }
arch-plan-conflicts = conflits : { $details }
arch-plan-invalid-arch = architecture non valide : { $names }
arch-not-in-repos = { $name } n'est pas dans les dépôts
arch-aur-not-found = { $name } n'est pas dans l'AUR
arch-aur-unsatisfiable = { $needed_by } a besoin de { $dependency }, qui n'est ni installé, ni dans les dépôts, ni dans l'AUR
arch-aur-cycle = dépendances circulaires : { $chain }
arch-aur-no-pkgbuild = { $name } : le dépôt de l'AUR n'a pas de PKGBUILD

## CLI

cli-usage = usage : gekko-bauh-cli [--mock] <search TEXTE | installed | updates | install [ORIGINE/]NOM | remove NOM | upgrade [NOM...] | history NOM | downgrade NOM VERSION | install-file appimage FILE | upgrade-file NOM FILE | set-update-url NOM [URL]>
cli-nothing-to-apply = il n'y a aucune mise à jour à appliquer
cli-package-not-found = paquet introuvable : { $name }
cli-continue = Continuer ? [o/N]

## Zone de notification (aide)

tray-usage =
    Usage : gekko-bauh-tray [--interval MINUTES] [--no-notify]

      --interval MINUTES  fréquence de recherche des mises à jour (sinon `updates.check_interval`
                          de ~/.config/gekko-bauh/config.toml, ou 5)
      --no-notify         icône seule, sans notifications du bureau (sinon `updates.notifications`)

## Erreurs de l'assistant root

helper-busy = l'assistant effectue déjà une autre transaction ; attendez qu'elle se termine
helper-pacman-locked = pacman est occupé (/var/lib/pacman/db.lck existe) : attendez la fin de l'autre opération
helper-polkit-failed = polkit n'a pas répondu : { $error }
helper-invalid-request = l'assistant a refusé la demande : { $detail }
helper-spawn-failed = impossible de l'exécuter : { $error }

## Install from a file

error-no-install-file = { $gem } ne peut pas installer depuis un fichier
task-install-file = Installation de { $file }

## AppImage import

appimage-not-appimage = { $file } n'est pas une AppImage
appimage-already-imported = il existe déjà une AppImage nommée { $name } ; supprimez-la d’abord
appimage-import-title = Importer { $name }
appimage-import-body = { $file } ({ $size }) sera copié dans { $dir } avec son lanceur et son icône. Version : { $version }. Le fichier d'origine reste à sa place.
appimage-copying = Copie de { $file }
appimage-extracting = Lecture du lanceur et de l'icône de { $name }
appimage-no-launcher = { $file } n'a pas de .desktop : un lanceur de base a été créé
appimage-imported = { $name } importée

## GitHub: build

github-build-title = Compiler { $repo } ?
github-build-body =
    { $repo } a été cloné. Il peut aussi être compilé et installé avec { $method } :

    { $command }

    La compilation exécute du code du dépôt sur votre ordinateur (avec votre utilisateur, jamais en root). Ne le faites que si vous faites confiance à { $repo }.
github-option-clone-only = Seulement cloner (sans compiler)
github-option-build = Compiler et installer avec { $method }
github-tool-missing = { $repo } peut être compilé avec { $method }, mais { $tool } n'est pas installé : il a seulement été cloné.
github-no-build-method = { $repo } n'a pas de méthode de compilation prise en charge (PKGBUILD, pipx ou cargo) : il a seulement été cloné.
github-building = Compilation de { $repo } avec { $method }
github-installing-deps = Installation des dépendances de compilation de { $repo }
github-installing-build = Installation de ce que { $repo } a compilé
github-no-package-built = makepkg n'a produit aucun paquet pour { $path }
github-build-timeout = la compilation a pris trop de temps
github-uninstall-built-body = En plus du clone, ceci désinstalle ce qui a été installé lors de la compilation de { $repo } avec { $method } : { $artifacts }
github-uninstalling-artifacts = Désinstallation de { $artifacts }
github-rebuild-title = Recompiler { $repo } ?
github-rebuild-body =
    { $repo } a été compilé avec { $method }. Le recompiler et le réinstaller avec les nouveaux changements ?

    { $command }

## AppImage: AppImageHub catalog

appimage-catalog-failed = impossible de lire le catalogue AppImageHub : { $error }
appimage-not-in-catalog = { $name } n'est pas dans le catalogue AppImageHub
appimage-no-asset = la dernière version de { $repo } ne contient pas d'AppImage pour { $arch }

# Actualizar una instalada desde un archivo
error-no-upgrade-from-file = { $gem } ne peut pas mettre à jour depuis un fichier
task-upgrade-from-file = Mise à jour de { $name } depuis { $file }
appimage-upgrade-file-title = Mettre à jour { $name } depuis un fichier
appimage-upgrade-file-body = { $file } ({ $size }) remplacera la version installée ({ $version }). Le lanceur et la commande sont conservés ; l'icône est reprise du nouveau fichier. Le fichier d'origine reste à sa place.
appimage-upgrade-file-other-title = Est-ce { $name } ?
appimage-upgrade-file-other-body = Le fichier indique être « { $found } », mais vous mettez à jour « { $name } ». La remplacer quand même ?
appimage-upgrade-file-same = { $file } est déjà le fichier installé
appimage-updated-from-to = { $name } mise à jour : { $from } → { $to }

# URL fija de actualización
error-no-update-url = { $gem } n'accepte pas d'URL de mise à jour
appimage-invalid-update-url = { $url } n'est pas une URL valide : elle doit être en https:// et sans utilisateur ni mot de passe
appimage-update-url-not-appimage = { $url } ne mène pas à un fichier .AppImage
appimage-size-mismatch = { $file } : le téléchargement n'a pas la taille annoncée
cli-update-url-set = { $name } sera mise à jour depuis { $url }
cli-update-url-cleared = { $name } n'a plus d'URL de mise à jour
