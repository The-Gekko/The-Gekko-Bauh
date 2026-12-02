# gekko-bauh: núcleo, gems e bandeja. As chaves que faltarem aparecem em inglês.

## Erros

error-gem-unavailable = a fonte { $gem } não está disponível: { $reason }
error-gem-disabled = a fonte { $gem } está desativada
error-package-not-found = pacote não encontrado: { $package }
error-cancelled = a operação foi cancelada
error-offline = sem conexão com a internet
error-permission-denied = permissão negada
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
