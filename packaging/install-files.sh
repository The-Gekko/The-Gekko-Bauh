#!/usr/bin/env bash
# Copia lo que instala gekko-bauh (binarios ya compilados + archivos de data/) bajo DESTDIR, con el
# prefijo PREFIX. Lo usan los PKGBUILD (`package()`, PREFIX=/usr) e `install.sh` (compilación por
# fuentes en Solus, PREFIX=/usr/local). Imprime, una por línea, la ruta final de cada archivo
# instalado: `install.sh` la guarda como manifiesto para poder desinstalar.
#
#   packaging/install-files.sh DESTDIR PREFIX [TARGET_DIR]
#
# TARGET_DIR es donde están los binarios (por omisión, target/release).
set -euo pipefail

DESTDIR="${1?falta DESTDIR (\"\" para instalar directo en el sistema)}"
PREFIX="${2:?falta PREFIX (/usr o /usr/local)}"
TARGET_DIR="${3:-target/release}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

case "$PREFIX" in
    /usr | /usr/local) ;;
    *) echo "PREFIX tiene que ser /usr o /usr/local" >&2; exit 2 ;;
esac

# D-Bus lee su configuración de /usr/share o de /etc; polkit, sus acciones solo de /usr/share. Con
# /usr/local van a los lugares de administración que sí se leen.
if [[ "$PREFIX" == /usr ]]; then
    DBUS_CONF_DIR=/usr/share/dbus-1/system.d
else
    DBUS_CONF_DIR=/etc/dbus-1/system.d
fi
POLKIT_DIR=/usr/share/polkit-1/actions
HELPER="$PREFIX/lib/gekko-bauh/gekko-bauh-helper"

put() { # modo origen destino-final
    install -Dm"$1" "$2" "$DESTDIR$3"
    echo "$3"
}

for bin in gekko-bauh gekko-bauh-cli gekko-bauh-tray; do
    put 755 "$ROOT/$TARGET_DIR/$bin" "$PREFIX/bin/$bin"
done

# El servicio root: lo arranca D-Bus al primer uso, nunca el usuario.
put 755 "$ROOT/$TARGET_DIR/gekko-bauh-helper" "$HELPER"
put 644 "$ROOT/data/dbus/org.gekko.Bauh1.conf" "$DBUS_CONF_DIR/org.gekko.Bauh1.conf"
put 644 "$ROOT/data/polkit/org.gekko.bauh.policy" "$POLKIT_DIR/org.gekko.bauh.policy"
# El .service dice dónde está el helper: se ajusta al prefijo.
service="$(mktemp)"
trap 'rm -f "$service"' EXIT
sed "s|^Exec=.*|Exec=$HELPER|" "$ROOT/data/dbus/org.gekko.Bauh1.service" >"$service"
put 644 "$service" "$PREFIX/share/dbus-1/system-services/org.gekko.Bauh1.service"

# El .desktop se llama como el app id de GTK: así Wayland le asocia el icono a la ventana.
put 644 "$ROOT/data/org.gekko.bauh.desktop" "$PREFIX/share/applications/org.gekko.bauh.desktop"
for size in 16 32 48 64 128 256 512; do
    put 644 "$ROOT/data/icons/gekko-bauh-$size.png" \
        "$PREFIX/share/icons/hicolor/${size}x${size}/apps/gekko-bauh.png"
done
# El icono de la bandeja cuando hay actualizaciones (solo existe en 256: el tema lo escala).
put 644 "$ROOT/data/icons/gekko-bauh-update-256.png" \
    "$PREFIX/share/icons/hicolor/256x256/apps/gekko-bauh-update.png"

put 644 "$ROOT/LICENSE" "$PREFIX/share/licenses/gekko-bauh/LICENSE"
