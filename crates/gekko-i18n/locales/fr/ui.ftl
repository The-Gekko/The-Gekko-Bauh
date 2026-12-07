# Messages de l'interface (gekko-ui). Les clés manquantes s'affichent en anglais.

## Champs de la fiche du paquet (info.*)

info-origin = Origine
info-version = Version
info-latest = Dernière version
info-installed = Version installée
info-votes = Votes (AUR)
info-popularity = Popularité (AUR)
info-maintainer = Mainteneur
info-packager = Empaqueteur
info-build-date = Date de compilation
info-depends = Dépendances
info-out-of-date = Obsolète dans l'AUR
info-ref = Référence
info-commit = Commit
info-eol = Fin de support
info-component = Composant
info-installed-size = Taille installée
info-distribution = Distribution
info-file = Fichier
info-file-github = Chemin du clone
info-update-source = Source de mise à jour
info-update-url = URL de mise à jour
info-repository = Dépôt
info-branch = Branche
info-last-commit = Dernier commit
info-stars = Étoiles
info-archived = Archivé
info-build-method = Méthode de compilation
info-artifacts = Installé sous
info-categories = Catégories

## Thèmes

theme-matugen = Matugen / Système
theme-aurora = Aurora (Sombre)
theme-light = Clair
theme-source-aurora = Aurora
theme-source-light = Clair
theme-source-matugen-user = Matugen (gekko-bauh)
theme-source-matugen-cache = Matugen (cache GTK)
theme-source-gtk-system = GTK4 du système
theme-source-matugen-fallback = Matugen (secours Aurora)

## Filtres, état, origines, types et recherche

filter-all = Tous
filter-installed = Installés
filter-available = Disponibles
filter-updates = Mises à jour
filter-updates-count = Mises à jour ({ $count })
filter-gem-all = Toutes

status-ready = Prêt
status-waiting-confirm = En attente de confirmation : { $title }
status-done = Opération terminée
status-failed-or-cancelled = L'opération s'est terminée avec des erreurs ou a été annulée
status-working = En cours…
status-building = Compilation…

log-prefix-info = INFO
log-prefix-warning = AVERTISSEMENT
log-prefix-error = ERREUR
log-confirm-requested = ? Confirmation demandée : { $title }
log-task-succeeded = ✓ Tâche terminée avec succès
log-task-failed = ✗ Tâche terminée sans succès (erreur ou annulation)
log-cancel-requested = ⏹ Annulation demandée (tâche #{ $task })

notice-warning-title = Avertissement
notice-error-title = Erreur
size-unknown = Inconnue

origin-scope-system = système
origin-scope-user = utilisateur
origin-repo = dépôt : { $repo }
origin-imported = Importée

kind-app = App
kind-library = Bibliothèque
kind-runtime = Runtime
kind-other = Paquet

search-placeholder-mock = Rechercher des paquets par nom ou description…
search-placeholder-github = Rechercher sur GitHub : tapez propriétaire/dépôt ou gh:texte…
search-placeholder-arch = Rechercher dans les dépôts officiels et l'AUR (Entrée ou 2+ lettres)…
search-placeholder-all = Rechercher des paquets (pour GitHub tapez propriétaire/dépôt ou gh:texte)…
search-placeholder-generic = Rechercher des paquets par nom ou description…
search-tooltip-github = Pour GitHub tapez propriétaire/dépôt, une URL GitHub ou gh:texte

## Boîte de dialogue de confirmation

confirm-lines-badge = { $count } lignes
confirm-pkgbuild-hint = Vérifiez le PKGBUILD avant de continuer. Accepter lancera la compilation avec makepkg.
confirm-uncheck-hint = Vous pouvez décocher les options que vous ne souhaitez pas inclure
confirm-badge-remove = Supprimer
confirm-badge-aur = AUR · Compiler
confirm-badge-repo = Dépôt
confirm-badge-pin = Figer la version
confirm-badge-locked = Obligatoire
confirm-select-all = Tout cocher
confirm-unselect-optional = Décocher les options
confirm-cancel = Annuler
confirm-accept = Accepter
confirm-build = Compiler

## Fenêtre de paramètres

settings-title = Paramètres
settings-heading = Paramètres de Gekko Bauh
settings-subtitle = Enregistrés dans ~/.config/gekko-bauh/config.toml sans modifier l'ancien config.yml.
settings-section-appearance = Apparence et langue
settings-theme-label = Thème de l'interface
settings-theme-desc = Matugen suit les couleurs de GTK4 / du système.
settings-locale-label = Langue (locale)
settings-locale-desc = Sans valeur, utilise la langue du système. Redémarrez l'application pour appliquer un changement de langue.
settings-locale-auto = Automatique (langue du système)
settings-locale-custom = Personnalisée ({ $code })
settings-section-gems = Sources de paquets (gems)
settings-mark-all = Tout cocher
settings-gems-hint = Tout cocher enregistre sans filtre (toutes les sources compatibles). Si les sources changent, le backend est reconstruit à l'enregistrement.
settings-gem-arch = Arch Linux (pacman et AUR)
settings-gem-flatpak = Flatpak (Flathub)
settings-gem-eopkg = Solus (eopkg)
settings-gem-appimage = AppImage
settings-gem-github = Dépôts GitHub
settings-gems-empty-warning = Sélectionnez au moins une source de paquets.
settings-section-updates = Mises à jour et zone de notification
settings-interval-label = Intervalle de vérification (minutes)
settings-interval-desc = Fréquence de recherche des mises à jour par la zone de notification.
settings-notifications-label = Notifications du bureau
settings-notifications-desc = Afficher une notification lorsque de nouvelles mises à jour sont disponibles.
settings-tray-note = Remarque : la zone de notification (gekko-bauh-tray) lit la configuration au démarrage. Redémarrez-la pour appliquer les changements d'intervalle, de notifications ou de sources.
settings-save = Enregistrer
settings-save-error-title = Impossible d'enregistrer les paramètres
settings-saved-title = Paramètres enregistrés
settings-saved-body = Modifications enregistrées dans config.toml.
settings-saved-restart-app = Modifications enregistrées dans config.toml. Redémarrez gekko-bauh pour appliquer la nouvelle langue.
settings-saved-restart-tray = Modifications enregistrées dans config.toml. Redémarrez la zone de notification (gekko-bauh-tray) pour appliquer les modifications.
settings-saved-restart-both = Modifications enregistrées dans config.toml. Redémarrez gekko-bauh et la zone de notification (gekko-bauh-tray) pour appliquer la nouvelle langue et les paramètres de notification.
settings-backend-reload-warning = Impossible de recharger le backend

## Fenêtre principale, tableau, fiche et journal en direct

ui-startup-error = erreur au démarrage des gestionnaires de paquets : { $error }
ui-mode-mock = Backend simulé (--mock)
ui-mode-real = Système réel
ui-header-subtitle = Thème : { $theme } · { $mode }
ui-reload-theme = Recharger le thème
ui-refresh = Actualiser
ui-upgrade-all = Tout mettre à jour ({ $count })
ui-gem-caption = Source (gem) :
ui-import-appimage = Importer une AppImage
ui-import-appimage-filter = Fichiers AppImage (*.AppImage)
ui-mock-caption = Tests mock :
ui-mock-install-yay = Installer yay-bin
ui-mock-install-broken = Installer paquete-roto
ui-mock-uninstall-neovim = Désinstaller neovim
ui-col-package = PAQUET
ui-col-package-count = PAQUET ({ $count })
ui-col-package-paged = PAQUET ({ $shown } / { $total })
ui-col-gem = GEM / ORIGINE
ui-col-kind = TYPE
ui-col-version = VERSION
ui-col-action = ACTION
ui-empty-default = Aucun paquet trouvé avec ce filtre.
ui-empty-github = Pour rechercher sur GitHub, tapez propriétaire/dépôt, une URL GitHub ou gh:texte (les dépôts clonés apparaissent dans Installés).
ui-load-more = Afficher plus de paquets ({ $shown } sur { $total } affichés)
ui-tab-info = Informations
ui-tab-history = Historique
ui-log-title = Journal en direct
ui-log-clear = Effacer
ui-log-toggle = Journal en direct ({ $count })
ui-cancel = Annuler
ui-row-aur-hint = AUR · compilé
ui-row-repo-hint = dépôt { $origin } · binaire
ui-tooltip-aur = Arch User Repository : télécharge le PKGBUILD et compile avec makepkg
ui-tooltip-imported = AppImage importée manuellement depuis un fichier local
ui-tooltip-arch-repo = Dépôt binaire pacman
ui-badge-ignored = Ignoré
ui-btn-info = Infos
ui-btn-upgrade = Mettre à jour
ui-btn-upgrade-from-file = Mettre à jour depuis un fichier…
ui-btn-uninstall = Désinstaller
ui-btn-install = Installer
ui-btn-install-aur = Installer (AUR)
ui-inspector-placeholder = Sélectionnez un paquet dans le tableau pour voir ses informations et son historique.
ui-ignore-updates = Ignorer les mises à jour
ui-description = Description
ui-field-type = Type
ui-license = Licence
ui-screenshots = Captures d'écran
ui-loading-info = Chargement des informations…
ui-history-empty = Aucun historique disponible pour ce paquet.
ui-history-not-installed = Non installé
ui-history-current = Actuelle
ui-history-downgrade = Revenir à cette version
ui-update-url-hint = Lien https:// direct menant toujours vers la dernière .AppImage.
ui-update-url-placeholder = https://exemple.fr/App-x86_64.AppImage
ui-update-url-save = Enregistrer
ui-update-url-clear = Retirer
