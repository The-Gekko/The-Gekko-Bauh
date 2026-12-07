# gekko-bauh: core, gems and tray. English is the reference: every key lives here.
# The interface's messages are in ui.ftl.

## Errors

error-gem-unavailable = the { $gem } source is not available: { $reason }
error-gem-disabled = the { $gem } source is disabled
error-package-not-found = package not found: { $package }
error-cancelled = the operation was cancelled
error-offline = no internet connection
error-permission-denied = permission denied: the password was cancelled or there is no polkit agent in the session
error-command-failed = the command { $command } failed: { $message }
error-no-ignore-updates = { $gem } does not support ignoring updates
error-no-downgrade = { $gem } does not support going back to an earlier version
error-questions-corrupted = internal error: the pending questions are corrupted

## Tasks

task-search = Searching for “{ $text }”
task-installed = Reading installed packages
task-updates = Checking for updates
task-install = Installing { $name }
task-uninstall = Uninstalling { $name }
task-upgrade = Upgrading
task-downgrade = Reverting { $name } to { $version }

## Configuration

config-no-home = cannot tell where the configuration lives (neither $HOME nor $XDG_CONFIG_HOME is set)
config-ignored = configuration ignored: { $error }
config-migration-not-saved = could not save the migrated configuration: { $error }

## Tray

tray-checking = Checking for updates…
tray-up-to-date = Everything is up to date
tray-check-failed = Could not check: { $error }
tray-updates-available =
    { $count ->
        [one] { $count } update available
       *[other] { $count } updates available
    }
tray-menu-open = Open gekko-bauh
tray-menu-check = Check for updates
tray-menu-quit = Quit
tray-notification-open = Open gekko-bauh
tray-check-timeout = the check took too long
tray-check-failed-silently = it failed without saying why
tray-open-failed = could not open gekko-bauh: { $error }
tray-notify-failed = could not show the notification: { $error }
tray-already-running = a tray is already running.
tray-no-session-bus = there is no D-Bus session bus: { $error }
tray-no-notifications = no desktop notifications: { $error }
tray-no-status-icons = the desktop does not show tray icons ({ $error }); continuing with notifications only.
tray-nothing-to-show = there is neither a tray nor desktop notifications: no way to notify
tray-interval-invalid = --interval needs a number of minutes greater than 0
tray-unknown-option = unknown option: { $option }
tray-usage =
    Usage: gekko-bauh-tray [--interval MINUTES] [--no-notify]

      --interval MINUTES  how often to check for updates (otherwise `updates.check_interval`
                          from ~/.config/gekko-bauh/config.toml, or 5)
      --no-notify         icon only, no desktop notifications (otherwise `updates.notifications`)

## Shared by the sources

error-not-installed = { $tool } is not installed
error-no-home = $HOME is not set
error-unexpected-github-response = unexpected response from GitHub: { $error }
nothing-to-update = there is nothing to update
confirm-uninstall-title = Uninstall
status-upgrading-name = Upgrading { $name }
status-upgrading-count =
    { $count ->
        [one] Upgrading { $count } package
       *[other] Upgrading { $count } packages
    }
status-removing = Removing { $name }
substatus-searching = { $gem }: searching
command-exit-status = exited with { $status }

## Root helper (client side)

helper-waiting-authorization = Waiting for authorization
helper-missing = the helper { $bus } is not installed: the data/dbus and data/polkit files are needed
helper-system-bus = system bus: { $error }

## Flatpak

flatpak-checking-remotes = flatpak: checking the remotes
flatpak-confirm-uninstall = Are you sure you want to uninstall { $name }? Its data in ~/.var/app is kept.
flatpak-upgrading-scope = Upgrading Flatpak ({ $scope })
flatpak-invalid-origin = invalid flatpak origin: { $origin }
flatpak-invalid-value = invalid value for flatpak: { $value }
flatpak-system-installation = system installation: { $error }

## Solus (eopkg)

eopkg-timeout = exceeded the maximum waiting time
eopkg-reading-installed = eopkg: reading what is installed
eopkg-checking-updates = eopkg: checking for updates
eopkg-index-stale = The repository index is out of date: the list may be incomplete. It is synced when upgrading.
eopkg-confirm-uninstall = Are you sure you want to uninstall { $name }? Dependencies left orphaned will also be removed.
eopkg-removing-list = Removing: { $packages }
eopkg-syncing = Syncing the Solus repositories
eopkg-appeared-on-sync = appeared after syncing
eopkg-confirm-upgrade-title = Upgrade Solus packages
eopkg-confirm-upgrade-body = eopkg upgrades them in a single transaction:

## GitHub

github-git-timeout = git took too long
github-not-a-repo = not a GitHub repository: { $name }
github-invalid-name = invalid name: { $name }
github-target-exists = { $path } already exists; it is not overwritten
github-cloning = Cloning { $repo }
github-dirty = { $repo } has unsaved changes; it is not deleted. If you really want to discard them, delete { $path } by hand.

## AppImage

appimage-file-missing = { $name }: its .AppImage file was not found
appimage-no-update-info = { $name } carries no update information
appimage-checking-published = Checking the published version of { $name }
appimage-already-latest = { $name } is already at the published version
appimage-invalid-file-name = { $name }: the published file name is not valid
appimage-downloading = Downloading { $file }
appimage-downloading-url = downloading { $url }
appimage-verifying = Verifying { $file }
appimage-sha1-mismatch = { $file }: the download's SHA-1 does not match the published one; it was not installed
appimage-no-sha1 = { $file }: no SHA-1 is published to check it; trusting the HTTPS download
appimage-updated = { $name } updated
appimage-unsupported-arch = AppImage only works on x86_64 and aarch64
appimage-source-github-url = GitHub { $repo } (from the download URL)
appimage-release-missing = { $repo } has no “{ $tag }” release
appimage-nothing-matches = { $repo } { $tag }: nothing matches { $pattern }
appimage-invalid-zsync = { $url }: not a valid .zsync
appimage-not-https = { $name }: the download is not HTTPS

## Arch (pacman and AUR)

arch-aur-no-response = no response: { $error }
arch-aur-search-failed = the search failed: { $error }
arch-computing-upgrade = Computing the upgrade
arch-confirm-upgrade-title = Upgrade packages
arch-confirm-upgrade-body = Review what will be upgraded. Whatever you untick stays at its current version.
arch-repositories = repositories
arch-missing-build-tools-title = Build tools are missing
arch-missing-build-tools-body = AUR packages have to be built, and that needs installing:
arch-resolving-aur = Resolving AUR dependencies
arch-repo-dependency = dependency from the repositories
arch-aur-builds = AUR, built: { $packages }
arch-confirm-aur-title = Install from the AUR
arch-confirm-aur-body =
    { $count ->
        [one] { $targets } needs { $count } AUR package to be built. You will be able to review each PKGBUILD before building.
       *[other] { $targets } needs { $count } AUR packages to be built. You will be able to review each PKGBUILD before building.
    }
arch-downloading-aur = Downloading { $name } from the AUR
arch-review-pkgbuild = Review the PKGBUILD of { $name }
arch-installing-repo-deps = Installing dependencies from the repositories
arch-building = Building { $name }
arch-makepkg-incomplete = makepkg did not produce every package of { $name }: { $files }
arch-will-be-removed = will be removed
arch-installed-version = { $version } (installed)
arch-no-local-db = { $path } does not exist
arch-reading-local-db = arch: reading the local database
arch-checking-aur = arch: checking the AUR
arch-syncing-databases = Syncing the pacman databases
arch-sync-failed = could not download the new databases ({ $error }); using the system ones
arch-checking-aur-status = Checking the AUR
arch-not-in-any-repo = { $name } is not in any repository nor in the AUR
arch-computing-dependencies = Computing dependencies
arch-confirm-install-title = Confirm installation
arch-confirm-install-body = Installing { $name } also changes these packages:
arch-checking-dependencies = Checking dependencies
arch-confirm-uninstall = Are you sure you want to uninstall { $name }?
arch-skipped-local = not in any repository nor in the AUR, skipped: { $names }
arch-in-ignorepkg = { $name } is in IgnorePkg in /etc/pacman.conf; remove it from there to update it again
arch-not-installed = { $name } is not installed
arch-already-at = { $name } is already at { $version }
arch-searching-version = Looking for { $name } { $version }
arch-version-unavailable = { $name } { $version } is not in the cache, and the Arch Linux Archive only has the official repositories ({ $name } is from { $origin })
arch-confirm-downgrade-title = Go back to { $name } { $version }
arch-confirm-downgrade-from-archive = { $name } will go from { $installed } to { $version }, downloaded from the Arch Linux Archive with its signature.
arch-confirm-downgrade-from-cache = { $name } will go from { $installed } to { $version }, from the local cache.
arch-ignore-after-downgrade = Do not offer updates for { $name }
arch-ignore-after-downgrade-why = Otherwise the next upgrade will bring it back up
arch-downloading-version = Downloading { $name } { $version }
arch-invalid-version = invalid version: { $version }
arch-archive-no-signature = { $name } { $version }: the Arch archive has no signature (.sig); it is not installed without it
arch-archive-missing = { $name } { $version } is not in the cache nor in the Arch Linux Archive
arch-archive-trying = trying { $url }
arch-archive-downloaded = downloaded { $path }
arch-pacman-conf-unreadable = could not read pacman.conf: { $error }
arch-plan-needs = { $package } needs { $dependency }
arch-plan-unresolved = unresolved dependencies: { $details }
arch-plan-conflict = { $package } conflicts with { $other }
arch-plan-conflicts = conflicts: { $details }
arch-plan-invalid-arch = invalid architecture: { $names }
arch-not-in-repos = { $name } is not in the repositories
arch-aur-not-found = { $name } is not in the AUR
arch-aur-unsatisfiable = { $needed_by } needs { $dependency }, which is not installed nor in the repositories nor in the AUR
arch-aur-cycle = circular dependencies: { $chain }
arch-aur-no-pkgbuild = { $name }: the AUR repository has no PKGBUILD

## Values

value-yes = yes

## CLI

cli-usage = usage: gekko-bauh-cli [--mock] <search TEXT | installed | updates | install [ORIGIN/]NAME | remove NAME | upgrade [NAME...] | history NAME | downgrade NAME VERSION | install-file appimage FILE | upgrade-file NAME FILE | set-update-url NAME [URL]>
cli-nothing-to-apply = there are no updates to apply
cli-package-not-found = package not found: { $name }
cli-continue = Continue? [y/N]

## Root helper errors (named D-Bus errors)

helper-busy = the helper is already running another transaction; wait for it to finish
helper-pacman-locked = pacman is busy (/var/lib/pacman/db.lck exists): wait for the other operation to finish
helper-polkit-failed = polkit did not respond: { $error }
helper-invalid-request = the helper rejected the request: { $detail }
helper-spawn-failed = could not run it: { $error }

## Install from a file

error-no-install-file = { $gem } cannot install from a file
task-install-file = Installing { $file }

## AppImage import

appimage-not-appimage = { $file } is not an AppImage
appimage-already-imported = there is already an AppImage called { $name }; remove it first
appimage-import-title = Import { $name }
appimage-import-body = { $file } ({ $size }) will be copied to { $dir } with its launcher and icon. Version: { $version }. The original file stays where it is.
appimage-copying = Copying { $file }
appimage-extracting = Reading the launcher and icon of { $name }
appimage-no-launcher = { $file } has no .desktop: a basic launcher was created
appimage-imported = { $name } imported

## GitHub: build

github-build-title = Build { $repo }?
github-build-body =
    { $repo } was cloned. It can also be built and installed with { $method }:

    { $command }

    Building runs code from the repository on your computer (as your user, never as root). Only do it if you trust { $repo }.
github-option-clone-only = Only clone (do not build)
github-option-build = Build and install with { $method }
github-tool-missing = { $repo } can be built with { $method }, but { $tool } is not installed: it was only cloned.
github-no-build-method = { $repo } has no supported build method (PKGBUILD, pipx or cargo): it was only cloned.
github-building = Building { $repo } with { $method }
github-installing-deps = Installing the build dependencies of { $repo }
github-installing-build = Installing what { $repo } built
github-no-package-built = makepkg did not produce any package for { $path }
github-build-timeout = the build took too long
github-uninstall-built-body = Besides the clone, this uninstalls what was installed when building { $repo } with { $method }: { $artifacts }
github-uninstalling-artifacts = Uninstalling { $artifacts }
github-rebuild-title = Rebuild { $repo }?
github-rebuild-body =
    { $repo } was built with { $method }. Rebuild and reinstall it with the new changes?

    { $command }

## AppImage: AppImageHub catalog

appimage-catalog-failed = could not read the AppImageHub catalog: { $error }
appimage-not-in-catalog = { $name } is not in the AppImageHub catalog
appimage-no-asset = the latest release of { $repo } has no AppImage for { $arch }

# Actualizar una instalada desde un archivo
error-no-upgrade-from-file = { $gem } cannot update from a file
task-upgrade-from-file = Updating { $name } from { $file }
appimage-upgrade-file-title = Update { $name } from a file
appimage-upgrade-file-body = { $file } ({ $size }) will replace the installed version ({ $version }). The launcher and command are kept; the icon is taken from the new file. The original file stays where it is.
appimage-upgrade-file-other-title = Is this { $name }?
appimage-upgrade-file-other-body = The file says it is “{ $found }”, but you are updating “{ $name }”. Replace it anyway?
appimage-upgrade-file-same = { $file } is already the installed file
appimage-updated-from-to = { $name } updated: { $from } → { $to }

# URL fija de actualización
error-no-update-url = { $gem } does not support an update URL
appimage-invalid-update-url = { $url } is not a valid URL: it must be https:// and have no user or password
appimage-update-url-not-appimage = { $url } does not lead to an .AppImage file
appimage-size-mismatch = { $file }: the download does not have the announced size
cli-update-url-set = { $name } will be updated from { $url }
cli-update-url-cleared = { $name } no longer has an update URL
