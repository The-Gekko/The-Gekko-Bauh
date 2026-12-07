# Mensagens da interface (gekko-ui). As chaves que faltarem aparecem em inglês.

## Campos da ficha do pacote (info.*)

info-origin = Origem
info-version = Versão
info-latest = Última versão
info-installed = Versão instalada
info-votes = Votos (AUR)
info-popularity = Popularidade (AUR)
info-maintainer = Mantenedor
info-packager = Empacotador
info-build-date = Data de compilação
info-depends = Dependências
info-out-of-date = Desatualizado no AUR
info-ref = Referência
info-commit = Commit
info-eol = Fim de suporte
info-component = Componente
info-installed-size = Tamanho instalado
info-distribution = Distribuição
info-file = Arquivo
info-file-github = Caminho do clone
info-update-source = Fonte de atualização
info-update-url = URL de atualização
info-repository = Repositório
info-branch = Branch
info-last-commit = Último commit
info-stars = Estrelas
info-archived = Arquivado
info-build-method = Método de compilação
info-artifacts = Instalado como
info-categories = Categorias

## Temas

theme-matugen = Matugen / Sistema
theme-aurora = Aurora (Escuro)
theme-light = Claro
theme-source-aurora = Aurora
theme-source-light = Claro
theme-source-matugen-user = Matugen (gekko-bauh)
theme-source-matugen-cache = Matugen (cache GTK)
theme-source-gtk-system = GTK4 do sistema
theme-source-matugen-fallback = Matugen (reserva Aurora)

## Filtros, status, origens, tipos e busca

filter-all = Todos
filter-installed = Instalados
filter-available = Disponíveis
filter-updates = Atualizações
filter-updates-count = Atualizações ({ $count })
filter-gem-all = Todas

status-ready = Pronto
status-waiting-confirm = Aguardando confirmação: { $title }
status-done = Operação concluída
status-failed-or-cancelled = A operação terminou com erros ou foi cancelada
status-working = Trabalhando…
status-building = Compilando…

log-prefix-info = INFO
log-prefix-warning = AVISO
log-prefix-error = ERRO
log-confirm-requested = ? Confirmação solicitada: { $title }
log-task-succeeded = ✓ Tarefa concluída com sucesso
log-task-failed = ✗ Tarefa concluída sem sucesso (erro ou cancelamento)
log-cancel-requested = ⏹ Cancelamento solicitado (tarefa #{ $task })

notice-warning-title = Aviso
notice-error-title = Erro
size-unknown = Desconhecido

origin-scope-system = sistema
origin-scope-user = usuário
origin-repo = repo: { $repo }
origin-imported = Importada

kind-app = App
kind-library = Biblioteca
kind-runtime = Runtime
kind-other = Pacote

search-placeholder-mock = Buscar pacotes por nome ou descrição…
search-placeholder-github = Buscar no GitHub: digite dono/repo ou gh:texto…
search-placeholder-arch = Buscar nos repositórios oficiais e no AUR (Enter ou 2+ letras)…
search-placeholder-all = Buscar pacotes (para o GitHub digite dono/repo ou gh:texto)…
search-placeholder-generic = Buscar pacotes por nome ou descrição…
search-tooltip-github = Para o GitHub digite dono/repo, uma URL do GitHub ou gh:texto

## Diálogo de confirmação

confirm-lines-badge = { $count } linhas
confirm-pkgbuild-hint = Revise o PKGBUILD antes de continuar. Ao aceitar, a compilação com makepkg será iniciada.
confirm-uncheck-hint = Você pode desmarcar as opções que não quiser incluir
confirm-badge-remove = Remover
confirm-badge-aur = AUR · Compilar
confirm-badge-repo = Repositório
confirm-badge-pin = Fixar versão
confirm-badge-locked = Obrigatório
confirm-select-all = Marcar todos
confirm-unselect-optional = Desmarcar opcionais
confirm-cancel = Cancelar
confirm-accept = Aceitar
confirm-build = Compilar

## Janela de configurações

settings-title = Configurações
settings-heading = Configurações do Gekko Bauh
settings-subtitle = Salvas em ~/.config/gekko-bauh/config.toml sem alterar o config.yml anterior.
settings-section-appearance = Aparência e idioma
settings-theme-label = Tema da interface
settings-theme-desc = O Matugen segue as cores do GTK4 / sistema.
settings-locale-label = Idioma (locale)
settings-locale-desc = Sem valor, usa o idioma do sistema. Reinicie o aplicativo para aplicar a troca de idioma.
settings-locale-auto = Automático (idioma do sistema)
settings-locale-custom = Personalizado ({ $code })
settings-section-gems = Fontes de pacotes (gems)
settings-mark-all = Marcar todas
settings-gems-hint = Marcar todas salva sem filtro (todas as fontes compatíveis). Se mudarem, o backend é reconstruído ao salvar.
settings-gem-arch = Arch Linux (pacman e AUR)
settings-gem-flatpak = Flatpak (Flathub)
settings-gem-eopkg = Solus (eopkg)
settings-gem-appimage = AppImage
settings-gem-github = Repositórios do GitHub
settings-gems-empty-warning = Selecione pelo menos uma fonte de pacotes.
settings-section-updates = Atualizações e bandeja
settings-interval-label = Intervalo de verificação (minutos)
settings-interval-desc = Com que frequência a bandeja busca atualizações.
settings-notifications-label = Notificações da área de trabalho
settings-notifications-desc = Mostra um aviso quando houver novas atualizações.
settings-tray-note = Nota: a bandeja (gekko-bauh-tray) lê a configuração ao iniciar. Reinicie-a para aplicar mudanças de intervalo, notificações ou fontes.
settings-save = Salvar
settings-save-error-title = Não foi possível salvar as configurações
settings-saved-title = Configurações salvas
settings-saved-body = Alterações salvas em config.toml.
settings-saved-restart-app = Alterações salvas em config.toml. Reinicie o gekko-bauh para aplicar o novo idioma.
settings-saved-restart-tray = Alterações salvas em config.toml. Reinicie a bandeja (gekko-bauh-tray) para aplicar as alterações.
settings-saved-restart-both = Alterações salvas em config.toml. Reinicie o gekko-bauh e a bandeja (gekko-bauh-tray) para aplicar o idioma e as configurações da bandeja.
settings-backend-reload-warning = Não foi possível recarregar o backend

## Janela principal, tabela, ficha e log ao vivo

ui-startup-error = erro ao iniciar os gerenciadores de pacotes: { $error }
ui-mode-mock = Backend simulado (--mock)
ui-mode-real = Sistema real
ui-header-subtitle = Tema: { $theme } · { $mode }
ui-reload-theme = Recarregar tema
ui-refresh = Recarregar
ui-upgrade-all = Atualizar tudo ({ $count })
ui-gem-caption = Fonte (gem):
ui-import-appimage = Importar AppImage
ui-import-appimage-filter = Arquivos AppImage (*.AppImage)
ui-mock-caption = Testes mock:
ui-mock-install-yay = Instalar yay-bin
ui-mock-install-broken = Instalar paquete-roto
ui-mock-uninstall-neovim = Desinstalar neovim
ui-col-package = PACOTE
ui-col-package-count = PACOTE ({ $count })
ui-col-package-paged = PACOTE ({ $shown } / { $total })
ui-col-gem = GEM / ORIGEM
ui-col-kind = TIPO
ui-col-version = VERSÃO
ui-col-action = AÇÃO
ui-empty-default = Nenhum pacote encontrado com este filtro.
ui-empty-github = Para buscar no GitHub digite dono/repo, uma URL do GitHub ou gh:texto (repositórios clonados aparecem em Instalados).
ui-load-more = Mostrar mais pacotes ({ $shown } de { $total } mostrados)
ui-tab-info = Informações
ui-tab-history = Histórico
ui-log-title = Log ao vivo
ui-log-clear = Limpar
ui-log-toggle = Log ao vivo ({ $count })
ui-cancel = Cancelar
ui-row-aur-hint = AUR · compila da fonte
ui-row-repo-hint = repo { $origin } · binário
ui-tooltip-aur = Arch User Repository: baixa o PKGBUILD e compila com makepkg
ui-tooltip-imported = AppImage importada manualmente de um arquivo local
ui-tooltip-arch-repo = Repositório binário do pacman
ui-badge-ignored = Ignorado
ui-btn-info = Info
ui-btn-upgrade = Atualizar
ui-btn-upgrade-from-file = Atualizar de arquivo…
ui-btn-uninstall = Desinstalar
ui-btn-install = Instalar
ui-btn-install-aur = Instalar (AUR)
ui-inspector-placeholder = Selecione um pacote da tabela para ver suas informações e histórico.
ui-ignore-updates = Ignorar atualizações
ui-description = Descrição
ui-field-type = Tipo
ui-license = Licença
ui-screenshots = Capturas de tela
ui-loading-info = Carregando informações…
ui-history-empty = Sem histórico disponível para este pacote.
ui-history-not-installed = Não instalado
ui-history-current = Atual
ui-history-downgrade = Voltar para esta versão
ui-update-url-hint = Link https:// direto que aponte sempre para a última .AppImage.
ui-update-url-placeholder = https://exemplo.com/App-x86_64.AppImage
ui-update-url-save = Salvar
ui-update-url-clear = Remover
