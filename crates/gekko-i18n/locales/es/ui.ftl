# Mensajes de la interfaz (gekko-ui). Tiene que tener las mismas claves que en/ui.ftl.

## Campos de la ficha del paquete (info.*)

info-origin = Origen
info-version = Versión
info-latest = Última versión
info-installed = Versión instalada
info-votes = Votos (AUR)
info-popularity = Popularidad (AUR)
info-maintainer = Mantenedor
info-packager = Empaquetador
info-build-date = Fecha de compilación
info-depends = Dependencias
info-out-of-date = Desactualizado en AUR
info-ref = Referencia
info-commit = Commit
info-eol = Fin de soporte
info-component = Componente
info-installed-size = Tamaño instalado
info-distribution = Distribución
info-file = Archivo
info-file-github = Ruta del clon
info-update-source = Fuente de actualización
info-update-url = URL de actualización
info-repository = Repositorio
info-branch = Rama
info-last-commit = Último commit
info-stars = Estrellas
info-archived = Archivado
info-build-method = Método de compilación
info-artifacts = Instalado como
info-categories = Categorías

## Temas

theme-matugen = Matugen / Sistema
theme-aurora = Aurora (Oscuro)
theme-light = Claro
theme-source-aurora = Aurora
theme-source-light = Claro
theme-source-matugen-user = Matugen (gekko-bauh)
theme-source-matugen-cache = Matugen (caché GTK)
theme-source-gtk-system = GTK4 del sistema
theme-source-matugen-fallback = Matugen (respaldo Aurora)

## Filtros, estado, orígenes, tipos y búsqueda

filter-all = Todos
filter-installed = Instalados
filter-available = Disponibles
filter-updates = Actualizaciones
filter-updates-count = Actualizaciones ({ $count })
filter-gem-all = Todas

status-ready = Listo
status-waiting-confirm = Esperando confirmación: { $title }
status-done = Operación completada
status-failed-or-cancelled = La operación terminó con errores o fue cancelada
status-working = Trabajando…
status-building = Compilando…

log-prefix-info = INFO
log-prefix-warning = AVISO
log-prefix-error = ERROR
log-confirm-requested = ? Confirmación solicitada: { $title }
log-task-succeeded = ✓ Tarea finalizada con éxito
log-task-failed = ✗ Tarea finalizada sin éxito (error o cancelación)
log-cancel-requested = ⏹ Cancelación solicitada (tarea #{ $task })

notice-warning-title = Aviso
notice-error-title = Error
size-unknown = Desconocido

origin-scope-system = sistema
origin-scope-user = usuario
origin-repo = repo: { $repo }
origin-imported = Importada

kind-app = App
kind-library = Biblioteca
kind-runtime = Runtime
kind-other = Paquete

search-placeholder-mock = Buscar paquetes por nombre o descripción…
search-placeholder-github = Buscar en GitHub: escribe dueño/repo o gh:texto…
search-placeholder-arch = Buscar en repositorios oficiales y AUR (Enter o escribe 2+ letras)…
search-placeholder-all = Buscar paquetes (para GitHub escribe dueño/repo o gh:texto)…
search-placeholder-generic = Buscar paquetes por nombre o descripción…
search-tooltip-github = Para GitHub escribe dueño/repo, una URL de GitHub o gh:texto

## Diálogo de confirmación

confirm-lines-badge = { $count } líneas
confirm-pkgbuild-hint = Revisa el PKGBUILD antes de continuar. Al aceptar se iniciará la compilación con makepkg.
confirm-uncheck-hint = Puedes desmarcar las opciones que no quieras incluir
confirm-badge-remove = Quitar
confirm-badge-aur = AUR · Compilar
confirm-badge-repo = Repositorio
confirm-badge-pin = Fijar versión
confirm-badge-locked = Obligatorio
confirm-select-all = Marcar todos
confirm-unselect-optional = Desmarcar opcionales
confirm-cancel = Cancelar
confirm-accept = Aceptar
confirm-build = Compilar

## Ventana de ajustes

settings-title = Ajustes
settings-heading = Ajustes de Gekko Bauh
settings-subtitle = Se guardan en ~/.config/gekko-bauh/config.toml sin tocar el config.yml anterior.
settings-section-appearance = Apariencia e idioma
settings-theme-label = Tema de la interfaz
settings-theme-desc = Matugen sigue los colores de GTK4 / sistema.
settings-locale-label = Idioma (locale)
settings-locale-desc = Sin valor usa el idioma del sistema. Reinicia la aplicación para aplicar un cambio de idioma.
settings-locale-auto = Automático (idioma del sistema)
settings-locale-custom = Personalizado ({ $code })
settings-section-gems = Fuentes de paquetes (gems)
settings-mark-all = Marcar todas
settings-gems-hint = Si están todas marcadas se guarda sin filtro (todas las compatibles). Si cambian, se reconstruye el backend al guardar.
settings-gem-arch = Arch Linux (pacman y AUR)
settings-gem-flatpak = Flatpak (Flathub)
settings-gem-eopkg = Solus (eopkg)
settings-gem-appimage = AppImage
settings-gem-github = Repositorios de GitHub
settings-gems-empty-warning = Selecciona al menos una fuente de paquetes.
settings-section-updates = Actualizaciones y bandeja
settings-interval-label = Intervalo de revisión (minutos)
settings-interval-desc = Frecuencia con la que la bandeja busca actualizaciones.
settings-notifications-label = Notificaciones del escritorio
settings-notifications-desc = Muestra un aviso cuando haya actualizaciones nuevas.
settings-tray-note = Nota: la bandeja (gekko-bauh-tray) lee la configuración al arrancar. Reiníciala para que tome los cambios de intervalo, notificaciones o fuentes.
settings-save = Guardar
settings-save-error-title = Error al guardar ajustes
settings-saved-title = Ajustes guardados
settings-saved-body = Cambios guardados en config.toml.
settings-saved-restart-app = Cambios guardados en config.toml. Reinicia gekko-bauh para aplicar el nuevo idioma.
settings-saved-restart-tray = Cambios guardados en config.toml. Reinicia la bandeja (gekko-bauh-tray) para que aplique los cambios.
settings-saved-restart-both = Cambios guardados en config.toml. Reinicia gekko-bauh y la bandeja (gekko-bauh-tray) para aplicar el idioma y los ajustes de bandeja.
settings-backend-reload-warning = No se pudo recargar el backend

## Ventana principal, tabla, ficha y log en vivo

ui-startup-error = error al iniciar los gestores reales: { $error }
ui-mode-mock = Backend simulado (--mock)
ui-mode-real = Sistema real
ui-header-subtitle = Tema: { $theme } · { $mode }
ui-reload-theme = Recargar tema
ui-refresh = Refrescar
ui-upgrade-all = Actualizar todo ({ $count })
ui-gem-caption = Origen (gem):
ui-import-appimage = Importar AppImage
ui-import-appimage-filter = Archivos AppImage (*.AppImage)
ui-mock-caption = Pruebas mock:
ui-mock-install-yay = Instalar yay-bin
ui-mock-install-broken = Instalar paquete-roto
ui-mock-uninstall-neovim = Desinstalar neovim
ui-col-package = PAQUETE
ui-col-package-count = PAQUETE ({ $count })
ui-col-package-paged = PAQUETE ({ $shown } / { $total })
ui-col-gem = GEM / ORIGEN
ui-col-kind = TIPO
ui-col-version = VERSIÓN
ui-col-action = ACCIÓN
ui-empty-default = No se encontraron paquetes con este filtro.
ui-empty-github = Para buscar en GitHub escribe dueño/repo, una URL de GitHub o gh:texto (los repositorios clonados aparecen en Instalados).
ui-load-more = Mostrar más paquetes ({ $shown } de { $total } mostrados)
ui-tab-info = Información
ui-tab-history = Historial
ui-log-title = Log en vivo
ui-log-clear = Limpiar
ui-log-toggle = Log en vivo ({ $count })
ui-cancel = Cancelar
ui-row-aur-hint = AUR · se compila
ui-row-repo-hint = repo { $origin } · binario
ui-tooltip-aur = Arch User Repository: se descarga el PKGBUILD y se compila con makepkg
ui-tooltip-imported = AppImage importada manualmente desde un archivo local
ui-tooltip-arch-repo = Repositorio binario de pacman
ui-badge-ignored = Ignorado
ui-btn-info = Info
ui-btn-upgrade = Actualizar
ui-btn-upgrade-from-file = Actualizar desde archivo…
ui-btn-uninstall = Desinstalar
ui-btn-install = Instalar
ui-btn-install-aur = Instalar (AUR)
ui-inspector-placeholder = Selecciona un paquete de la tabla para ver su información e historial.
ui-ignore-updates = Ignorar actualizaciones
ui-description = Descripción
ui-field-type = Tipo
ui-license = Licencia
ui-screenshots = Capturas de pantalla
ui-loading-info = Cargando información…
ui-history-empty = Sin historial disponible para este paquete.
ui-history-not-installed = No instalado
ui-history-current = Actual
ui-history-downgrade = Volver a esta versión
ui-update-url-hint = Enlace https:// directo que lleve siempre a la última .AppImage.
ui-update-url-placeholder = https://ejemplo.com/App-x86_64.AppImage
ui-update-url-save = Guardar
ui-update-url-clear = Quitar
