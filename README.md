<p align="center">
  <img src=".github/assets/banner.jpg" width="100%" alt="gekko-bauh · Gestor de paquetes: todo en una ventana (AUR, Flatpak, eopkg, AppImage · Rust), con Samilly y Gekko"/>
</p>

# gekko-bauh (bauh Gekko Edition)

Gestor gráfico de paquetes para Linux, escrito en Rust con GTK4. Junta en una sola ventana:

- **Arch Linux:** repositorios oficiales y de terceros (Chaotic AUR incluido) con libalpm, y el **AUR**
  (resolución de dependencias, revisión obligatoria del PKGBUILD y compilación con `makepkg`).
- **Flatpak:** instalaciones de sistema y de usuario.
- **Solus (eopkg).**
- **AppImage:** las instaladas, importar un `.AppImage` que ya tengas y el catálogo de
  [AppImageHub](https://appimage.github.io).
- **GitHub:** clonar repositorios, seguirles el paso y, si lo pides, compilarlos e instalarlos con su
  PKGBUILD, `pipx` o `cargo`.

Incluye una bandeja que avisa de actualizaciones, una CLI y está traducido a 7 idiomas (catalán, alemán,
inglés, español, francés, italiano y portugués).

Hasta la versión 0.10.8 este proyecto fue una aplicación en Python + Qt (un fork de
[bauh](https://github.com/vinifmor/bauh) de Vinicius Moreira). Desde la 0.11.0 está escrito en Rust.

## Instalación

```sh
curl -fsSL https://raw.githubusercontent.com/The-Gekko/The-Gekko-Bauh/main/install.sh | bash
```

- **Arch y derivadas:** construye e instala el paquete `gekko-bauh-git` con `makepkg` (pacman lo actualiza y
  lo quita como cualquier otro). A mano: `cd packaging/aur/gekko-bauh-git && makepkg -sic`; la versión estable
  desde la última etiqueta está en `packaging/aur/gekko-bauh`.
- **Solus:** compila sin la parte de Arch (`--no-default-features`) e instala en `/usr/local`, con un manifiesto
  para poder desinstalar.
- Si encuentra la versión Python anterior (pipx), ofrece quitarla; la configuración se conserva.

Desinstalar: `... | bash -s -- uninstall` (con `--purge` borra también configuración y caché). Opciones:
`--yes`, `--autostart` (la bandeja arranca con la sesión), `--no-autostart`. Ver `./install.sh --help`.

Lo que se instala (con el paquete, en `/usr`; en Solus, en `/usr/local`):

| Archivo | Qué es |
|---|---|
| `/usr/bin/gekko-bauh` | La aplicación (GTK4). |
| `/usr/bin/gekko-bauh-cli` | La línea de órdenes. |
| `/usr/bin/gekko-bauh-tray` | El icono de bandeja con avisos de actualizaciones. |
| `/usr/lib/gekko-bauh/gekko-bauh-helper` | El servicio root que ejecuta las transacciones (lo arranca D-Bus solo al usarlo). |
| `org.gekko.Bauh1` (D-Bus) y `org.gekko.bauh.policy` (polkit) | Lo que permite llamar al servicio root con autorización. |

Reemplaza a la versión Python (mismos ejecutables, mismo icono, misma configuración). Si la tenías instalada con
pipx, quítala con `pipx uninstall gekko-bauh` para que no gane en el `PATH`.

### Requisitos de la sesión

- **Agente de polkit**, para pedir la contraseña al instalar o actualizar. GNOME y KDE lo traen; en Hyprland y
  compositores mínimos hace falta uno, por ejemplo `hyprpolkitagent`.
- **Bandeja del sistema** (opcional), para ver el icono: KDE la trae; en GNOME hace falta la extensión
  AppIndicator; en Hyprland, el módulo `tray` de waybar. Sin bandeja, `gekko-bauh-tray` sigue funcionando solo con
  avisos del escritorio.
- **Compilar del AUR:** `base-devel` y `git` (la aplicación ofrece instalarlos si faltan).

## Uso

### Aplicación

Desde el menú («bauh Gekko Edition») o con `gekko-bauh`. `gekko-bauh --mock` abre la interfaz con datos de
prueba, sin tocar el sistema.

### Bandeja

```sh
gekko-bauh-tray [--interval MINUTOS] [--no-notify]
```

Revisa actualizaciones cada `updates.check_interval` minutos (por omisión 5) y avisa solo de lo nuevo. Para que
arranque con la sesión en Hyprland: `exec-once = gekko-bauh-tray`.

### CLI

```sh
gekko-bauh-cli search TEXTO          # buscar en todas las fuentes
gekko-bauh-cli installed             # lo instalado
gekko-bauh-cli updates               # actualizaciones disponibles
gekko-bauh-cli install [ORIGEN/]NOMBRE
gekko-bauh-cli remove NOMBRE
gekko-bauh-cli upgrade [NOMBRE...]   # todo, o solo lo indicado
gekko-bauh-cli history NOMBRE
gekko-bauh-cli downgrade NOMBRE VERSIÓN
gekko-bauh-cli install-file appimage ARCHIVO.AppImage
gekko-bauh-cli upgrade-file NOMBRE ARCHIVO.AppImage   # actualizar una AppImage con una versión bajada a mano
gekko-bauh-cli set-update-url NOMBRE [URL]            # URL fija de la que se actualiza (sin URL, se quita)
```

`ORIGEN` desambigua cuando un nombre existe en varias fuentes: `aur/pfetch`, `appimagehub/Obsidian`,
`dueño/repo` para GitHub. Para buscar texto libre en GitHub se usa el prefijo `gh:` (la API sin token admite
pocas consultas por hora).

Las AppImage que no publican cómo actualizarse (sin `.upd_info` ni release de GitHub) tienen dos caminos:

- **URL fija** (`set-update-url`): para las que siempre se descargan del mismo enlace, como
  `https://launcher-public-service-prod06.ol.epicgames.com/launcher/api/installer/download/EpicGamesLauncher-x86_64.AppImage`.
  La bandeja y «actualizaciones» consultan a dónde redirige (sin descargar) y lo comparan con lo instalado (URL
  final, ETag y tamaño); la versión se lee de la ruta cuando la lleva. Al ponerla se comprueba que lleve a un
  `.AppImage`, y si lo publicado mide lo mismo que lo instalado, se da por al día.
- **Desde un archivo** (`upgrade-file` o, en la aplicación, «Actualizar desde archivo…»): para las que se bajan
  a mano. La versión nueva reemplaza a la instalada, conserva su lanzador y su comando, y toma el icono del
  archivo nuevo. Si el archivo dice ser otra app, se pregunta antes.

## Configuración

`~/.config/gekko-bauh/config.toml` (la aplicación la edita desde **Ajustes**):

```toml
locale = "es"                          # idioma; sin la clave, el del sistema
gems = ["arch", "flatpak", "appimage"] # fuentes activas; sin la clave, todas las que funcionen

[updates]
check_interval = 5                     # minutos entre revisiones de la bandeja
notifications = true                   # avisos del escritorio

[ui]
theme = "matugen"
```

La primera vez se toma lo que sirve del `config.yml` de la versión Python (que no se modifica). También se
respetan sus otros archivos: `arch/updates_ignored.txt` y `appimage/updates_ignored.txt` (paquetes cuyas
actualizaciones se ignoran) y `repos_dir` de `github.yml`.

Dónde guarda cada cosa:

| Ruta | Contenido |
|---|---|
| `~/.cache/gekko-bauh/alpm/` | Copia de las bases de sync de pacman para ver actualizaciones sin root (como `checkupdates`). |
| `~/.cache/gekko-bauh/aur/` | Clones de los PKGBUILD del AUR. |
| `~/.cache/gekko-bauh/appimage/` | Catálogo de AppImageHub (un día) y lo publicado por cada AppImage (una hora). |
| `~/.cache/gekko-bauh/github/` | Registro de lo compilado desde GitHub (`installed.json`) y su directorio de compilación. |
| `~/.local/share/gekko-bauh/appimage/installed/` | Las AppImage instaladas, cada una con su `data.json`. |
| `~/.local/share/gekko-bauh/github/repos/` | Los repositorios clonados. |

## Seguridad

- **La aplicación nunca ve la contraseña.** Lo que necesita root lo ejecuta `gekko-bauh-helper`, un servicio de
  D-Bus que comprueba la acción de polkit `org.gekko.bauh.transaction` en cada llamada. Solo acepta operaciones
  cerradas (instalar, quitar, actualizar, instalar archivos de paquete, sincronizar eopkg), valida cada nombre
  y ruta antes de pedir autorización y llama a `/usr/bin/pacman` o `/usr/bin/eopkg` sin shell, con un entorno
  limpio y los objetivos después de `--`. Una sola transacción a la vez.
- **El plan de cada transacción se calcula con libalpm como usuario** y se muestra antes de ejecutarlo; pacman lo
  ejecuta. En Arch solo se actualiza con `-Syu` (lo no elegido queda con `--ignore`).
- **AUR:** se revisa cada PKGBUILD antes de compilar, y se compila como usuario.
- **Volver a una versión anterior** usa la caché de pacman o el Arch Linux Archive, siempre con su firma.
- **AppImage:** se verifica el SHA-1 publicado en el `.zsync` cuando el proyecto lo publica; con URL fija (que
  no publica SHA-1) se comprueba el tamaño anunciado, y toda descarga tiene que ser un ejecutable ELF antes de
  reemplazar nada. Al importar, el
  archivo se copia (el original no se toca) y de su interior solo se extraen el `.desktop` y el icono; el nombre
  y la versión salen de ese `.desktop` (`Name=` y `X-AppImage-Version=`) y, si no los trae, del nombre del
  archivo.
- **GitHub:** clonar no ejecuta nada. Compilar es una opción aparte, con el comando a la vista, y corre como
  usuario; lo instalado se registra para poder desinstalarlo.
- El código no usa `unsafe`, salvo una excepción documentada: `gekko-mem`, una llamada a `malloc_trim` de
  glibc para devolver al sistema la memoria que libalpm y libflatpak liberan.

## Arquitectura

Workspace de Cargo:

| Crate | Qué hace |
|---|---|
| `gekko-core` | El contrato: modelo de paquetes, eventos, el trait `Gem` que implementa cada fuente, el `Backend` que las reúne, la configuración y un backend de prueba (`--mock`). |
| `gekko-gems` | Qué fuentes están activas y funcionan en este sistema. |
| `gem-arch` | pacman/libalpm, AUR, ignorados, historial y versiones anteriores. |
| `gem-flatpak` | libflatpak y la CLI `flatpak`. |
| `gem-eopkg` | Solus: lectura con `eopkg` y sincronización del índice. |
| `gem-appimage` | AppImage instaladas, actualizaciones, importación y catálogo de AppImageHub. |
| `gem-github` | Clones de GitHub y su compilación. |
| `gekko-helper` | El servicio root (binario) y su cliente (biblioteca). |
| `gekko-ui` | La interfaz GTK4 + relm4. |
| `gekko-cli` | La línea de órdenes. |
| `gekko-tray` | La bandeja (StatusNotifierItem, sin GTK). |
| `gekko-i18n` | Traducciones con Fluent (`locales/<idioma>/{core,ui}.ftl`). |
| `gekko-mem` | Devolver memoria liberada al sistema (`malloc_trim`). |

Las operaciones largas emiten eventos (estado, progreso, líneas de log, preguntas de confirmación) que la
interfaz, la CLI o la bandeja muestran a su manera.

## Desarrollo

Requisitos: Rust estable (1.93 o más nuevo), `pkgconf`, `gtk4`, `flatpak` y `pacman` (libalpm).

```sh
cargo build                      # todo el workspace
cargo test                       # pruebas (no tocan el sistema)
cargo clippy --all-targets -- -D warnings
cargo fmt --all
cargo deny check                 # licencias y avisos de seguridad
cargo run -p gekko-ui -- --mock  # la interfaz con datos de prueba
cargo run -p gekko-ui -- --self-test   # comprobación de la interfaz con el sistema real (solo lectura)
```

Las pruebas que leen el sistema real o la red están marcadas `#[ignore]` y se corren a mano con
`cargo test -p <crate> -- --ignored --nocapture`.

Para probar el servicio root sin instalar el paquete:

```sh
cargo build --release -p gekko-helper
sudo ./packaging/install-helper-dev.sh            # instala
sudo ./packaging/install-helper-dev.sh --uninstall
```

El script no hace nada si el servicio ya lo instaló el paquete.

Para traducir: cada idioma tiene `core.ftl` (núcleo, fuentes, bandeja y CLI) y `ui.ftl` (interfaz) en
`crates/gekko-i18n/locales/`. Inglés y español deben tener las mismas claves; a los demás idiomas les puede
faltar alguna (se muestra en inglés). `cargo test -p gekko-i18n -- --nocapture` dice qué falta y comprueba que
cada clave usada en el código exista.

## Licencia

GPL-3.0-or-later (ver `LICENSE`): libalpm es GPL y se enlaza directamente. Basado en
[bauh](https://github.com/vinifmor/bauh) de Vinicius Moreira (zlib).
