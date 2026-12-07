# Interface messages (gekko-ui). English is the reference: every UI key lives here.

## Package inspector fields (info.*)

info-origin = Origin
info-version = Version
info-latest = Latest version
info-installed = Installed version
info-votes = Votes (AUR)
info-popularity = Popularity (AUR)
info-maintainer = Maintainer
info-packager = Packager
info-build-date = Build date
info-depends = Dependencies
info-out-of-date = Out of date in AUR
info-ref = Reference
info-commit = Commit
info-eol = End of life
info-component = Component
info-installed-size = Installed size
info-distribution = Distribution
info-file = File
info-file-github = Clone path
info-update-source = Update source
info-update-url = Update URL
info-repository = Repository
info-branch = Branch
info-last-commit = Last commit
info-stars = Stars
info-archived = Archived
info-build-method = Build method
info-artifacts = Installed as
info-categories = Categories

## Themes

theme-matugen = Matugen / System
theme-aurora = Aurora (Dark)
theme-light = Light
theme-source-aurora = Aurora
theme-source-light = Light
theme-source-matugen-user = Matugen (gekko-bauh)
theme-source-matugen-cache = Matugen (GTK cache)
theme-source-gtk-system = System GTK4
theme-source-matugen-fallback = Matugen (Aurora fallback)

## Filters, status, origins, kinds and search

filter-all = All
filter-installed = Installed
filter-available = Available
filter-updates = Updates
filter-updates-count = Updates ({ $count })
filter-gem-all = All

status-ready = Ready
status-waiting-confirm = Waiting for confirmation: { $title }
status-done = Operation completed
status-failed-or-cancelled = Operation finished with errors or was cancelled
status-working = Working…
status-building = Building…

log-prefix-info = INFO
log-prefix-warning = WARNING
log-prefix-error = ERROR
log-confirm-requested = ? Confirmation requested: { $title }
log-task-succeeded = ✓ Task finished successfully
log-task-failed = ✗ Task finished unsuccessfully (error or cancellation)
log-cancel-requested = ⏹ Cancellation requested (task #{ $task })

notice-warning-title = Warning
notice-error-title = Error
size-unknown = Unknown

origin-scope-system = system
origin-scope-user = user
origin-repo = repo: { $repo }
origin-imported = Imported

kind-app = App
kind-library = Library
kind-runtime = Runtime
kind-other = Package

search-placeholder-mock = Search packages by name or description…
search-placeholder-github = Search GitHub: type owner/repo or gh:text…
search-placeholder-arch = Search official repositories and AUR (Enter or type 2+ letters)…
search-placeholder-all = Search packages (for GitHub type owner/repo or gh:text)…
search-placeholder-generic = Search packages by name or description…
search-tooltip-github = For GitHub type owner/repo, a GitHub URL, or gh:text

## Confirmation dialog

confirm-lines-badge = { $count } lines
confirm-pkgbuild-hint = Review the PKGBUILD before continuing. Accepting will start building with makepkg.
confirm-uncheck-hint = You can uncheck options you do not want to include
confirm-badge-remove = Remove
confirm-badge-aur = AUR · Build
confirm-badge-repo = Repository
confirm-badge-pin = Pin version
confirm-badge-locked = Required
confirm-select-all = Select all
confirm-unselect-optional = Uncheck optional
confirm-cancel = Cancel
confirm-accept = Accept
confirm-build = Build

## Settings window

settings-title = Settings
settings-heading = Gekko Bauh Settings
settings-subtitle = Saved in ~/.config/gekko-bauh/config.toml without modifying any legacy config.yml.
settings-section-appearance = Appearance and language
settings-theme-label = Interface theme
settings-theme-desc = Matugen follows GTK4 / system colors.
settings-locale-label = Language (locale)
settings-locale-desc = Without a value it uses the system language. Restart the app to apply language changes.
settings-locale-auto = Automatic (system language)
settings-locale-custom = Custom ({ $code })
settings-section-gems = Package sources (gems)
settings-mark-all = Select all
settings-gems-hint = Selecting all saves no filter (all compatible sources). Changing sources rebuilds the backend on save.
settings-gem-arch = Arch Linux (pacman and AUR)
settings-gem-flatpak = Flatpak (Flathub)
settings-gem-eopkg = Solus (eopkg)
settings-gem-appimage = AppImage
settings-gem-github = GitHub Repositories
settings-gems-empty-warning = Select at least one package source.
settings-section-updates = Updates and tray
settings-interval-label = Check interval (minutes)
settings-interval-desc = How often the tray checks for updates.
settings-notifications-label = Desktop notifications
settings-notifications-desc = Show a notification when new updates are found.
settings-tray-note = Note: the tray (gekko-bauh-tray) reads the configuration at startup. Restart it to apply interval, notification, or source changes.
settings-save = Save
settings-save-error-title = Failed to save settings
settings-saved-title = Settings saved
settings-saved-body = Changes saved to config.toml.
settings-saved-restart-app = Changes saved to config.toml. Restart gekko-bauh to apply the new language.
settings-saved-restart-tray = Changes saved to config.toml. Restart the tray (gekko-bauh-tray) to apply the changes.
settings-saved-restart-both = Changes saved to config.toml. Restart gekko-bauh and the tray (gekko-bauh-tray) to apply the new language and tray settings.
settings-backend-reload-warning = Could not reload backend

## Main window, table, inspector and live log

ui-startup-error = error starting package managers: { $error }
ui-mode-mock = Simulated backend (--mock)
ui-mode-real = Real system
ui-header-subtitle = Theme: { $theme } · { $mode }
ui-reload-theme = Reload theme
ui-refresh = Refresh
ui-upgrade-all = Upgrade all ({ $count })
ui-gem-caption = Source (gem):
ui-import-appimage = Import AppImage
ui-import-appimage-filter = AppImage files (*.AppImage)
ui-mock-caption = Mock tests:
ui-mock-install-yay = Install yay-bin
ui-mock-install-broken = Install paquete-roto
ui-mock-uninstall-neovim = Uninstall neovim
ui-col-package = PACKAGE
ui-col-package-count = PACKAGE ({ $count })
ui-col-package-paged = PACKAGE ({ $shown } / { $total })
ui-col-gem = GEM / SOURCE
ui-col-kind = TYPE
ui-col-version = VERSION
ui-col-action = ACTION
ui-empty-default = No packages found with this filter.
ui-empty-github = To search GitHub type owner/repo, a GitHub URL, or gh:text (cloned repositories appear under Installed).
ui-load-more = Show more packages ({ $shown } of { $total } shown)
ui-tab-info = Information
ui-tab-history = History
ui-log-title = Live log
ui-log-clear = Clear
ui-log-toggle = Live log ({ $count })
ui-cancel = Cancel
ui-row-aur-hint = AUR · builds from source
ui-row-repo-hint = repo { $origin } · binary
ui-tooltip-aur = Arch User Repository: downloads the PKGBUILD and builds with makepkg
ui-tooltip-imported = AppImage imported manually from a local file
ui-tooltip-arch-repo = Binary pacman repository
ui-badge-ignored = Ignored
ui-btn-info = Info
ui-btn-upgrade = Upgrade
ui-btn-upgrade-from-file = Update from file…
ui-btn-uninstall = Uninstall
ui-btn-install = Install
ui-btn-install-aur = Install (AUR)
ui-inspector-placeholder = Select a package from the table to view its information and history.
ui-ignore-updates = Ignore updates
ui-description = Description
ui-field-type = Type
ui-license = License
ui-screenshots = Screenshots
ui-loading-info = Loading information…
ui-history-empty = No history available for this package.
ui-history-not-installed = Not installed
ui-history-current = Current
ui-history-downgrade = Revert to this version
ui-update-url-hint = Direct https:// link that always points to the latest .AppImage.
ui-update-url-placeholder = https://example.com/App-latest-x86_64.AppImage
ui-update-url-save = Save
ui-update-url-clear = Remove
