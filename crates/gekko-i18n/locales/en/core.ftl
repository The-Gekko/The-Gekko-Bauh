# gekko-bauh: core, gems and tray. English is the reference: every key lives here.
# The interface's messages are in ui.ftl.

## Errors

error-gem-unavailable = the { $gem } source is not available: { $reason }
error-gem-disabled = the { $gem } source is disabled
error-package-not-found = package not found: { $package }
error-cancelled = the operation was cancelled
error-offline = no internet connection
error-permission-denied = permission denied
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
appimage-no-sha1 = { $file }: the release does not publish a .zsync with its SHA-1; trusting the HTTPS download
appimage-updated = { $name } updated
appimage-unsupported-arch = AppImage only works on x86_64 and aarch64
appimage-no-catalog = installing AppImages from a catalog is not available yet
appimage-source-github-url = GitHub { $repo } (from the download URL)
appimage-release-missing = { $repo } has no “{ $tag }” release
appimage-nothing-matches = { $repo } { $tag }: nothing matches { $pattern }
appimage-invalid-zsync = { $url }: not a valid .zsync
appimage-not-https = { $name }: the download is not HTTPS
