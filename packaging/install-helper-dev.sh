#!/usr/bin/env bash
# Instala (o quita) el helper root de gekko-bauh desde este árbol de trabajo, para desarrollo.
# El paquete de verdad (PKGBUILD) hará lo mismo en la fase 5.
#
#   cargo build --release -p gekko-helper        # como usuario, antes
#   sudo ./packaging/install-helper-dev.sh       # instala
#   sudo ./packaging/install-helper-dev.sh --uninstall
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_SRC="$ROOT/target/release/gekko-bauh-helper"
BIN_DST=/usr/lib/gekko-bauh/gekko-bauh-helper
DBUS_CONF=/usr/share/dbus-1/system.d/org.gekko.Bauh1.conf
DBUS_SERVICE=/usr/share/dbus-1/system-services/org.gekko.Bauh1.service
POLKIT_POLICY=/usr/share/polkit-1/actions/org.gekko.bauh.policy

if [[ $EUID -ne 0 ]]; then
    echo "Hay que ejecutarlo con sudo." >&2
    exit 1
fi

# Si el helper ya lo instaló un paquete (gekko-bauh-git), este script no toca nada: borraría o
# pisaría archivos que son de pacman (y `pacman -Qkk` los vería alterados).
for f in "$BIN_DST" "$DBUS_CONF" "$DBUS_SERVICE" "$POLKIT_POLICY"; do
    if owner="$(pacman -Qqo "$f" 2>/dev/null)"; then
        echo "$f es del paquete $owner: usa pacman (sudo pacman -R $owner), no este script." >&2
        exit 1
    fi
done

reload_dbus() {
    # Que el bus de sistema relea su configuración (dbus-broker o dbus-daemon).
    busctl call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ReloadConfig >/dev/null
}

if [[ "${1:-}" == "--uninstall" ]]; then
    rm -f "$BIN_DST" "$DBUS_CONF" "$DBUS_SERVICE" "$POLKIT_POLICY"
    rmdir --ignore-fail-on-non-empty "$(dirname "$BIN_DST")" 2>/dev/null || true
    reload_dbus
    echo "Helper desinstalado."
    exit 0
fi

if [[ ! -x "$BIN_SRC" ]]; then
    echo "No existe $BIN_SRC: compila antes como usuario con 'cargo build --release -p gekko-helper'." >&2
    exit 1
fi

install -Dm755 "$BIN_SRC" "$BIN_DST"
install -Dm644 "$ROOT/data/dbus/org.gekko.Bauh1.conf" "$DBUS_CONF"
install -Dm644 "$ROOT/data/dbus/org.gekko.Bauh1.service" "$DBUS_SERVICE"
install -Dm644 "$ROOT/data/polkit/org.gekko.bauh.policy" "$POLKIT_POLICY"
reload_dbus
echo "Helper instalado en $BIN_DST. D-Bus lo lanzará al primer uso."
