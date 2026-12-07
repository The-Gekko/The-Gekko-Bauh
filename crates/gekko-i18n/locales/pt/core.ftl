# gekko-bauh: núcleo, gems e bandeja. As chaves que faltarem aparecem em inglês.

## Erros

error-gem-unavailable = a fonte { $gem } não está disponível: { $reason }
error-gem-disabled = a fonte { $gem } está desativada
error-package-not-found = pacote não encontrado: { $package }
error-cancelled = a operação foi cancelada
error-offline = sem conexão com a internet
error-permission-denied = permissão negada: a senha foi cancelada ou não há agente do polkit na sessão
error-command-failed = o comando { $command } falhou: { $message }
error-no-ignore-updates = { $gem } não permite ignorar atualizações
error-no-downgrade = { $gem } não permite voltar a uma versão anterior
error-questions-corrupted = erro interno: as perguntas pendentes estão corrompidas

## Tarefas

task-search = Buscando “{ $text }”
task-installed = Lendo os pacotes instalados
task-updates = Buscando atualizações
task-install = Instalando { $name }
task-uninstall = Desinstalando { $name }
task-upgrade = Atualizando
task-downgrade = Voltando { $name } para { $version }

## Configuração

config-no-home = não se sabe onde está a configuração (não há $HOME nem $XDG_CONFIG_HOME)
config-ignored = configuração ignorada: { $error }
config-migration-not-saved = não foi possível salvar a configuração migrada: { $error }

## Bandeja

tray-checking = Buscando atualizações…
tray-up-to-date = Tudo em dia
tray-check-failed = Não foi possível verificar: { $error }
tray-updates-available =
    { $count ->
        [one] { $count } atualização disponível
       *[other] { $count } atualizações disponíveis
    }
tray-menu-open = Abrir gekko-bauh
tray-menu-check = Buscar atualizações
tray-menu-quit = Sair
tray-notification-open = Abrir gekko-bauh
tray-check-timeout = a verificação demorou demais
tray-check-failed-silently = falhou sem dizer por quê
tray-open-failed = não foi possível abrir gekko-bauh: { $error }
tray-notify-failed = não foi possível mostrar a notificação: { $error }
tray-already-running = já há uma bandeja em execução.
tray-no-session-bus = não há barramento de sessão do D-Bus: { $error }
tray-no-notifications = sem notificações da área de trabalho: { $error }
tray-no-status-icons = a área de trabalho não mostra ícones de bandeja ({ $error }); sigo só com as notificações.
tray-nothing-to-show = não há bandeja nem notificações da área de trabalho: não há como avisar
tray-interval-invalid = --interval pede um número de minutos maior que 0
tray-unknown-option = opção desconhecida: { $option }

## Values

value-yes = sim

## Comum a todas as fontes

error-not-installed = { $tool } não está instalado
error-no-home = $HOME não está definido
error-unexpected-github-response = resposta inesperada do GitHub: { $error }
nothing-to-update = não há nada para atualizar
confirm-uninstall-title = Desinstalar
status-upgrading-name = Atualizando { $name }
status-upgrading-count =
    { $count ->
        [one] Atualizando { $count } pacote
       *[other] Atualizando { $count } pacotes
    }
status-removing = Removendo { $name }
substatus-searching = { $gem }: buscando
command-exit-status = terminou com { $status }

## Auxiliar root (lado do cliente)

helper-waiting-authorization = Aguardando autorização
helper-missing = o auxiliar { $bus } não está instalado: são necessários os arquivos de data/dbus e data/polkit
helper-system-bus = barramento do sistema: { $error }

## Flatpak

flatpak-checking-remotes = flatpak: consultando os remotos
flatpak-confirm-uninstall = Tem certeza de que quer desinstalar { $name }? Os dados em ~/.var/app são mantidos.
flatpak-upgrading-scope = Atualizando Flatpak ({ $scope })
flatpak-invalid-origin = origem flatpak inválida: { $origin }
flatpak-invalid-value = valor inválido para flatpak: { $value }
flatpak-system-installation = instalação do sistema: { $error }

## Solus (eopkg)

eopkg-timeout = o tempo máximo de espera foi excedido
eopkg-reading-installed = eopkg: lendo o que está instalado
eopkg-checking-updates = eopkg: buscando atualizações
eopkg-index-stale = O índice dos repositórios está desatualizado: a lista pode estar incompleta. Ele é sincronizado ao atualizar.
eopkg-confirm-uninstall = Tem certeza de que quer desinstalar { $name }? As dependências que ficarem órfãs também serão removidas.
eopkg-removing-list = Serão removidos: { $packages }
eopkg-syncing = Sincronizando os repositórios do Solus
eopkg-appeared-on-sync = apareceu ao sincronizar
eopkg-confirm-upgrade-title = Atualizar pacotes do Solus
eopkg-confirm-upgrade-body = O eopkg os atualiza em uma única transação:

## GitHub

github-git-timeout = o git demorou demais
github-not-a-repo = não é um repositório do GitHub: { $name }
github-invalid-name = nome inválido: { $name }
github-target-exists = { $path } já existe; não é sobrescrito
github-cloning = Clonando { $repo }
github-dirty = { $repo } tem alterações não salvas; não é apagado. Se quiser mesmo descartá-las, apague { $path } à mão.

## AppImage

appimage-file-missing = { $name }: o arquivo .AppImage não foi encontrado
appimage-no-update-info = { $name } não traz informações de atualização
appimage-checking-published = Consultando a versão publicada de { $name }
appimage-already-latest = { $name } já está na versão publicada
appimage-invalid-file-name = { $name }: o nome do arquivo publicado é inválido
appimage-downloading = Baixando { $file }
appimage-downloading-url = baixando { $url }
appimage-verifying = Verificando { $file }
appimage-sha1-mismatch = { $file }: o SHA-1 do download não confere com o publicado; não foi instalado
appimage-no-sha1 = { $file }: não é publicado um SHA-1 para verificá-lo; confia-se no download por HTTPS
appimage-updated = { $name } atualizada
appimage-unsupported-arch = AppImage só funciona em x86_64 e aarch64
appimage-source-github-url = GitHub { $repo } (pela URL de download)
appimage-release-missing = { $repo } não tem uma versão “{ $tag }”
appimage-nothing-matches = { $repo } { $tag }: nada corresponde a { $pattern }
appimage-invalid-zsync = { $url }: não é um .zsync válido
appimage-not-https = { $name }: o download não é HTTPS

## Arch (pacman e AUR)

arch-aur-no-response = sem resposta: { $error }
arch-aur-search-failed = a busca falhou: { $error }
arch-computing-upgrade = Calculando a atualização
arch-confirm-upgrade-title = Atualizar pacotes
arch-confirm-upgrade-body = Revise o que será atualizado. O que você desmarcar fica na versão atual.
arch-repositories = repositórios
arch-missing-build-tools-title = Faltam ferramentas de compilação
arch-missing-build-tools-body = Os pacotes do AUR precisam ser compilados, e para isso é preciso instalar:
arch-resolving-aur = Resolvendo dependências do AUR
arch-repo-dependency = dependência dos repositórios
arch-aur-builds = AUR, compilado: { $packages }
arch-confirm-aur-title = Instalar do AUR
arch-confirm-aur-body =
    { $count ->
        [one] Para { $targets } é preciso compilar { $count } pacote do AUR. Antes de compilar você poderá revisar cada PKGBUILD.
       *[other] Para { $targets } é preciso compilar { $count } pacotes do AUR. Antes de compilar você poderá revisar cada PKGBUILD.
    }
arch-downloading-aur = Baixando { $name } do AUR
arch-review-pkgbuild = Revise o PKGBUILD de { $name }
arch-installing-repo-deps = Instalando dependências dos repositórios
arch-building = Compilando { $name }
arch-makepkg-incomplete = o makepkg não gerou todos os pacotes de { $name }: { $files }
arch-will-be-removed = será removido
arch-installed-version = { $version } (instalado)
arch-no-local-db = { $path } não existe
arch-reading-local-db = arch: lendo a base local
arch-checking-aur = arch: consultando o AUR
arch-syncing-databases = Sincronizando as bases de dados do pacman
arch-sync-failed = não foi possível baixar as bases novas ({ $error }); usando as do sistema
arch-checking-aur-status = Consultando o AUR
arch-not-in-any-repo = { $name } não está em nenhum repositório nem no AUR
arch-computing-dependencies = Calculando dependências
arch-confirm-install-title = Confirmar instalação
arch-confirm-install-body = Para instalar { $name } também mudam estes pacotes:
arch-checking-dependencies = Verificando dependências
arch-confirm-uninstall = Tem certeza de que quer desinstalar { $name }?
arch-skipped-local = não estão em nenhum repositório nem no AUR, ignorados: { $names }
arch-in-ignorepkg = { $name } está em IgnorePkg de /etc/pacman.conf; tire-o de lá para voltar a atualizá-lo
arch-not-installed = { $name } não está instalado
arch-already-at = { $name } já está em { $version }
arch-searching-version = Buscando { $name } { $version }
arch-version-unavailable = { $name } { $version } não está no cache, e o Arch Linux Archive só tem os repositórios oficiais ({ $name } é de { $origin })
arch-confirm-downgrade-title = Voltar para { $name } { $version }
arch-confirm-downgrade-from-archive = { $name } passará de { $installed } para { $version }, baixado do Arch Linux Archive com sua assinatura.
arch-confirm-downgrade-from-cache = { $name } passará de { $installed } para { $version }, a partir do cache local.
arch-ignore-after-downgrade = Não oferecer atualizações de { $name }
arch-ignore-after-downgrade-why = Senão, a próxima atualização voltará a subir a versão
arch-downloading-version = Baixando { $name } { $version }
arch-invalid-version = versão inválida: { $version }
arch-archive-no-signature = { $name } { $version }: o arquivo do Arch não tem a assinatura (.sig); não é instalado sem ela
arch-archive-missing = { $name } { $version } não está no cache nem no Arch Linux Archive
arch-archive-trying = tentando { $url }
arch-archive-downloaded = baixado { $path }
arch-pacman-conf-unreadable = não foi possível ler o pacman.conf: { $error }
arch-plan-needs = { $package } precisa de { $dependency }
arch-plan-unresolved = dependências não resolvidas: { $details }
arch-plan-conflict = { $package } conflita com { $other }
arch-plan-conflicts = conflitos: { $details }
arch-plan-invalid-arch = arquitetura inválida: { $names }
arch-not-in-repos = { $name } não está nos repositórios
arch-aur-not-found = { $name } não está no AUR
arch-aur-unsatisfiable = { $needed_by } precisa de { $dependency }, que não está instalado nem nos repositórios nem no AUR
arch-aur-cycle = dependências circulares: { $chain }
arch-aur-no-pkgbuild = { $name }: o repositório do AUR não tem PKGBUILD

## CLI

cli-usage = uso: gekko-bauh-cli [--mock] <search TEXTO | installed | updates | install [ORIGEM/]NOME | remove NOME | upgrade [NOME...] | history NOME | downgrade NOME VERSÃO | install-file appimage FILE | upgrade-file NOME FILE | set-update-url NOME [URL]>
cli-nothing-to-apply = não há atualizações para aplicar
cli-package-not-found = pacote não encontrado: { $name }
cli-continue = Continuar? [s/N]

## Bandeja (ajuda)

tray-usage =
    Uso: gekko-bauh-tray [--interval MINUTOS] [--no-notify]

      --interval MINUTOS  a cada quanto tempo buscar atualizações (senão `updates.check_interval`
                          de ~/.config/gekko-bauh/config.toml, ou 5)
      --no-notify         só o ícone, sem notificações da área de trabalho (senão `updates.notifications`)

## Erros do auxiliar root

helper-busy = o auxiliar já está fazendo outra transação; espere ela terminar
helper-pacman-locked = o pacman está ocupado (/var/lib/pacman/db.lck existe): espere a outra operação terminar
helper-polkit-failed = o polkit não respondeu: { $error }
helper-invalid-request = o auxiliar recusou o pedido: { $detail }
helper-spawn-failed = não foi possível executar: { $error }

## Install from a file

error-no-install-file = { $gem } não pode instalar a partir de um arquivo
task-install-file = Instalando { $file }

## AppImage import

appimage-not-appimage = { $file } não é uma AppImage
appimage-already-imported = já existe uma AppImage chamada { $name }; remova-a primeiro
appimage-import-title = Importar { $name }
appimage-import-body = { $file } ({ $size }) será copiado para { $dir } com seu lançador e ícone. Versão: { $version }. O arquivo original fica onde está.
appimage-copying = Copiando { $file }
appimage-extracting = Lendo o lançador e o ícone de { $name }
appimage-no-launcher = { $file } não traz .desktop: foi criado um lançador básico
appimage-imported = { $name } importada

## GitHub: build

github-build-title = Compilar { $repo }?
github-build-body =
    { $repo } foi clonado. Também pode ser compilado e instalado com { $method }:

    { $command }

    Compilar executa código do repositório no seu computador (como seu usuário, nunca como root). Faça isso só se confiar em { $repo }.
github-option-clone-only = Só clonar (sem compilar)
github-option-build = Compilar e instalar com { $method }
github-tool-missing = { $repo } pode ser compilado com { $method }, mas { $tool } não está instalado: foi só clonado.
github-no-build-method = { $repo } não tem um método de compilação compatível (PKGBUILD, pipx ou cargo): foi só clonado.
github-building = Compilando { $repo } com { $method }
github-installing-deps = Instalando as dependências de compilação de { $repo }
github-installing-build = Instalando o que { $repo } compilou
github-no-package-built = o makepkg não gerou nenhum pacote para { $path }
github-build-timeout = a compilação demorou demais
github-uninstall-built-body = Além do clone, isto desinstala o que foi instalado ao compilar { $repo } com { $method }: { $artifacts }
github-uninstalling-artifacts = Desinstalando { $artifacts }
github-rebuild-title = Recompilar { $repo }?
github-rebuild-body =
    { $repo } foi compilado com { $method }. Recompilá-lo e reinstalá-lo com as mudanças novas?

    { $command }

## AppImage: AppImageHub catalog

appimage-catalog-failed = não foi possível ler o catálogo do AppImageHub: { $error }
appimage-not-in-catalog = { $name } não está no catálogo do AppImageHub
appimage-no-asset = a última versão de { $repo } não traz AppImage para { $arch }

# Actualizar una instalada desde un archivo
error-no-upgrade-from-file = { $gem } não pode atualizar a partir de um arquivo
task-upgrade-from-file = Atualizando { $name } a partir de { $file }
appimage-upgrade-file-title = Atualizar { $name } a partir de um arquivo
appimage-upgrade-file-body = { $file } ({ $size }) substituirá a versão instalada ({ $version }). O lançador e o comando são mantidos; o ícone é obtido do novo arquivo. O arquivo original fica onde está.
appimage-upgrade-file-other-title = É { $name }?
appimage-upgrade-file-other-body = O arquivo diz ser “{ $found }”, mas você está atualizando “{ $name }”. Substituir mesmo assim?
appimage-upgrade-file-same = { $file } já é o arquivo instalado
appimage-updated-from-to = { $name } atualizada: { $from } → { $to }

# URL fija de actualización
error-no-update-url = { $gem } não aceita uma URL de atualização
appimage-invalid-update-url = { $url } não é uma URL válida: tem de ser https:// e sem usuário nem senha
appimage-update-url-not-appimage = { $url } não leva a um arquivo .AppImage
appimage-size-mismatch = { $file }: o download não tem o tamanho anunciado
cli-update-url-set = { $name } será atualizada a partir de { $url }
cli-update-url-cleared = { $name } não tem mais URL de atualização
