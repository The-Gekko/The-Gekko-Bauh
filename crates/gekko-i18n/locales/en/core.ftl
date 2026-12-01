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
