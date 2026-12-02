#!/usr/bin/env bash
# gekko-bauh: instalador y desinstalador.
#
#   Instalar o actualizar:  curl -fsSL https://raw.githubusercontent.com/The-Gekko/The-Gekko-Bauh/main/install.sh | bash
#   Desinstalar:            ... | bash -s -- uninstall [--purge]
#   Desde un clon:          ./install.sh [install|uninstall] [OPCIONES]
#
# - Arch y derivadas (pacman): construye e instala el paquete `gekko-bauh-git` con makepkg, así que
#   pacman lo conoce y lo actualiza o quita como cualquier otro.
# - Solus (eopkg): compila sin la parte de Arch y copia los archivos en /usr/local, con un manifiesto
#   para poder desinstalar.
# - Si encuentra la versión Python anterior (instalada con pipx), ofrece quitarla.
set -euo pipefail

if [ -z "${BASH_VERSION:-}" ]; then
    echo "Este instalador necesita bash." >&2
    exit 1
fi

REPO="The-Gekko/The-Gekko-Bauh"
REF="${GEKKO_BAUH_REF:-main}"
PREFIX=/usr/local
MANIFEST="$PREFIX/share/gekko-bauh/install-manifest.txt"
AUTOSTART="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/gekko-bauh-tray.desktop"
SOLUS_FEATURES="flatpak,eopkg,appimage,github"

action=install
assume_yes=0
autostart=ask
purge=0

usage() {
    cat <<'EOF'
Uso: install.sh [install|uninstall] [OPCIONES]

Acciones:
  install        Instala o actualiza gekko-bauh (por omisión)
  uninstall      Lo desinstala

Opciones:
  --yes, -y      Responde «sí» a las preguntas (sudo sigue pidiendo su contraseña)
  --autostart    Arranca la bandeja al iniciar sesión, sin preguntar
  --no-autostart No configura el arranque de la bandeja
  --purge        (con uninstall) borra también la configuración y la caché
                 (~/.config/gekko-bauh y ~/.cache/gekko-bauh)
  --help, -h     Esta ayuda

Entorno:
  GEKKO_BAUH_REF rama o etiqueta a compilar en Solus (por omisión: main)
EOF
}

say() { printf '\033[1;34m→\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m!\033[0m %s\n' "$*" >&2; }
die() { printf '\033[1;31m✗\033[0m %s\n' "$*" >&2; exit 1; }

confirm() { # pregunta [defecto s|n]
    local default="${2:-s}" answer
    if [[ $assume_yes -eq 1 ]]; then return 0; fi
    if [[ ! -r /dev/tty ]]; then [[ $default == s ]]; return; fi
    read -r -p "$1 [$([[ $default == s ]] && echo S/n || echo s/N)] " answer </dev/tty || answer=""
    answer="${answer:-$default}"
    [[ $answer =~ ^[sSyY] ]]
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        install | uninstall) action="$1" ;;
        --yes | -y) assume_yes=1 ;;
        --autostart) autostart=yes ;;
        --no-autostart) autostart=no ;;
        --purge) purge=1 ;;
        --help | -h) usage; exit 0 ;;
        *) usage >&2; die "opción desconocida: $1" ;;
    esac
    shift
done
if [[ $purge -eq 1 && $action != uninstall ]]; then die "--purge solo va con uninstall"; fi
if [[ $EUID -eq 0 ]]; then die "Ejecútalo como tu usuario: pedirá sudo cuando haga falta."; fi

distro() {
    if command -v pacman >/dev/null && command -v makepkg >/dev/null; then
        echo arch
    elif command -v eopkg >/dev/null; then
        echo solus
    else
        echo other
    fi
}

# Directorio de trabajo temporal que se borra al salir.
WORK="$(mktemp -d -t gekko-bauh-install.XXXXXX)"
trap 'rm -rf "$WORK"' EXIT

# El árbol del repo: el checkout donde está este script o, por curl, un clon de $REF.
source_tree() {
    local here=""
    if [[ -n "${BASH_SOURCE[0]:-}" && -f "${BASH_SOURCE[0]}" ]]; then
        here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    fi
    if [[ -n "$here" && -f "$here/Cargo.toml" && -f "$here/packaging/install-files.sh" ]]; then
        echo "$here"
        return
    fi
    command -v git >/dev/null || die "Hace falta git."
    git clone --quiet --depth 1 --branch "$REF" "https://github.com/$REPO.git" "$WORK/src" >&2
    echo "$WORK/src"
}

migrate_from_python() {
    if command -v pipx >/dev/null && pipx list --short 2>/dev/null | grep -q '^gekko-bauh '; then
        warn "Está instalada la versión Python anterior (pipx)."
        if confirm "¿Quitarla? (tu configuración en ~/.config/gekko-bauh se conserva)"; then
            pipx uninstall gekko-bauh >/dev/null && say "Versión Python quitada."
        fi
    fi
    # Su lanzador propio en el menú (el de esta versión se llama org.gekko.bauh.desktop).
    local old="$HOME/.local/share/applications/gekko-bauh.desktop"
    if [[ -f "$old" ]] && grep -q "\.local/bin/gekko-bauh\|pipx" "$old"; then
        rm -f "$old" && say "Quitado el lanzador de la versión Python."
    fi
}

install_arch() {
    local tree="$1"
    say "Instalando las herramientas para compilar (base-devel, git)…"
    sudo pacman -S --needed --noconfirm base-devel git
    cp "$tree/packaging/aur/gekko-bauh-git/PKGBUILD" "$WORK/"
    say "Compilando el paquete gekko-bauh-git (tarda unos minutos)…"
    (cd "$WORK" && makepkg -sic --noconfirm)
}

install_solus() {
    local tree="$1"
    say "Instalando lo necesario para compilar…"
    sudo eopkg install -y -c system.devel
    sudo eopkg install -y rust gtk4-devel flatpak-devel git curl
    say "Compilando (tarda unos minutos)…"
    (cd "$tree" && cargo build --release --locked --no-default-features \
        --features "$SOLUS_FEATURES" -p gekko-ui -p gekko-cli -p gekko-tray -p gekko-helper)
    if [[ -f "$MANIFEST" ]]; then
        say "Quitando la instalación anterior…"
        remove_manifest
    fi
    say "Instalando en $PREFIX…"
    sudo bash "$tree/packaging/install-files.sh" "" "$PREFIX" >"$WORK/manifest"
    echo "$MANIFEST" >>"$WORK/manifest"
    sudo install -Dm644 "$WORK/manifest" "$MANIFEST"
    reload_system_bus
}

reload_system_bus() {
    busctl call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ReloadConfig \
        >/dev/null 2>&1 || true
}

remove_manifest() {
    local f
    while IFS= read -r f; do
        # Solo rutas que pudo haber escrito install-files.sh: nunca otra cosa del sistema.
        case "$f" in
            "$PREFIX"/* | /etc/dbus-1/system.d/org.gekko.Bauh1.conf | /usr/share/polkit-1/actions/org.gekko.bauh.policy)
                sudo rm -f "$f" ;;
            *) warn "No se borra (fuera de lo esperado): $f" ;;
        esac
    done <"$MANIFEST"
    sudo rmdir "$PREFIX/lib/gekko-bauh" "$PREFIX/share/gekko-bauh" "$PREFIX/share/licenses/gekko-bauh" 2>/dev/null || true
    reload_system_bus
}

setup_autostart() {
    case "$autostart" in
        no) return ;;
        ask) confirm "¿Arrancar la bandeja de actualizaciones al iniciar sesión?" n || return 0 ;;
    esac
    mkdir -p "$(dirname "$AUTOSTART")"
    cat >"$AUTOSTART" <<'EOF'
[Desktop Entry]
Type=Application
Name=gekko-bauh (bandeja)
Exec=gekko-bauh-tray
Icon=gekko-bauh
NoDisplay=true
X-GNOME-Autostart-enabled=true
EOF
    say "La bandeja arrancará con la sesión (en Hyprland usa «exec-once = gekko-bauh-tray»)."
}

do_install() {
    local kind tree
    kind="$(distro)"
    [[ $kind != other ]] || die "Distribución no soportada: hace falta pacman (Arch) o eopkg (Solus)."
    migrate_from_python
    tree="$(source_tree)"
    case "$kind" in
        arch) install_arch "$tree" ;;
        solus) install_solus "$tree" ;;
    esac
    setup_autostart
    say "Listo: abre «bauh Gekko Edition» desde el menú o ejecuta gekko-bauh."
}

do_uninstall() {
    local done_something=0 pkg
    for pkg in gekko-bauh-git gekko-bauh; do
        if command -v pacman >/dev/null && pacman -Q "$pkg" >/dev/null 2>&1; then
            say "Quitando el paquete $pkg…"
            sudo pacman -Rns --noconfirm "$pkg"
            done_something=1
        fi
    done
    if [[ -f "$MANIFEST" ]]; then
        say "Quitando los archivos de $PREFIX…"
        remove_manifest
        done_something=1
    fi
    if [[ -f "$AUTOSTART" ]]; then
        rm -f "$AUTOSTART"
        done_something=1
    fi
    if [[ $purge -eq 1 ]]; then
        rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/gekko-bauh" "${XDG_CACHE_HOME:-$HOME/.cache}/gekko-bauh"
        say "Configuración y caché borradas."
        local data="${XDG_DATA_HOME:-$HOME/.local/share}/gekko-bauh"
        if [[ -d "$data" ]]; then warn "Se conserva $data (tus AppImage instaladas y repos clonados)."; fi
        done_something=1
    fi
    if [[ $done_something -eq 1 ]]; then
        say "gekko-bauh desinstalado."
    else
        warn "No había nada instalado."
        exit 1
    fi
}

case "$action" in
    install) do_install ;;
    uninstall) do_uninstall ;;
esac
