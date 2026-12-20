---
tipo: módulo
arquivo: src/integration/manager/manager-preload.js
camada: integração
testes: [test/integration/manager/manager-preload.test.js, src-tauri/tests/integration/manager/manager_host.rs]
tags: [módulo, interface]
---

# manager-preload

> Monta o `window.api` da webview dos cartões sobre o comando único `manager` do [[managerHost]].

## Responsabilidade

Cria `window.api`, encaminha métodos nomeados ao comando `manager` do [[managerHost]] e transforma a consulta periódica de eventos em assinaturas usadas pelos [[cards]]. O arquivo é JavaScript, mas não roda no Node: o [[managerHost]] o embute no executável e o injeta na webview `cards` como script de inicialização. Não oferece acesso a comandos arbitrários nem às senhas armazenadas.

## API pública

`createManagerApi(options)` recebe um `ipcRenderer` com `invoke`, temporizadores (o relógio saiu em 2026-12-16), um `onUnload` e, desde a 2.29.0, `hidden` (a página está escondida?) e `onVisibility` (avisa quando isso muda), para os testes trocarem tudo. O `window.api` tem os métodos de contas (`init`, `saveAccount`, `deleteAccount`), elos (`refresh`), login (`runningGames`, `signIn`, `cancelSignIn`), configurações (`saveSettings`), as assinaturas de eventos e as ações das cópias dos controles da Riot: `minimizeRiot()` e `closeRiot()`, desde 2026-11-21 `dragRiot()`, e desde a 2.33.0 `installUpdate()` e `onUpdateStatus` ([[ADR-054 Aviso de atualização nos cartões]]) ([[ADR-041 Arraste da Riot pela área do Eclipse]]). Cada uma manda `windowAction` com um valor fixo e ignora argumentos ([[ADR-015 Controles da janela do Riot desenhados pelo Eclipse]]). `revealRiot()` saiu em 2026-11-06, com a cópia do perfil nos [[cards]]. `patchAccount`, `forgetSession`, `copy`, `showRiotClient`, `pickClientPath`, `openDataFolder` e `closeManager` saíram em 2026-11-07 com a janela antiga ([[ADR-028 Modo antigo removido]]).

As assinaturas são `onAccountUpdated`, `onRefreshProgress`, `onNextRefresh`, `onSignInStatus` e `onSignInOperation`; cada uma devolve o cancelamento do listener.

## Dependências

- Usa: o `invoke` do Tauri, que o `bridge_script` do [[managerHost]] passa no lugar do `ipcRenderer`, e relógio e temporizadores injetáveis.
- Usado por: [[managerHost]] (`bridge_script`) e [[cards]].

## Invariantes e decisões

- **Só o que os cartões usam.** Cada função da API corresponde a um comando do [[managerService]] chamado pelos [[cards]]; nada sobra para outra interface.
- **Atualização sem escolha da página (2.33.0).** `installUpdate()` ignora argumentos e manda `installUpdate` sem nada; a versão e o arquivo são os que o Rust guardou. O canal `update-status` entrou na lista fechada, e numa reconexão (`reset`) o status do `init` é publicado de novo.
- **Só um comando nomeado.** Toda chamada vira `invoke('manager', { method, args })`, com método e argumentos da função pública correspondente. O consumidor não recebe um `invoke` genérico.
- **Eventos com cursor.** Consulta `events(cursor)` em intervalos de 500 ms, sem requisições simultâneas. Só entrega os cinco canais permitidos e avança o cursor válido.
- **Página escondida não pergunta (2026-11-24, 2.29.0).** Pedido do usuário: aplicar as otimizações do relatório de desempenho ([[Medição de CPU e memória]]). Com `document.hidden`, cada rodada termina sem chamar o Rust, a não ser que um login esteja esperando o resultado: aí continua, para o `signIn` terminar como antes. Quando a página volta a ficar à vista, consulta na hora, sem esperar a rodada. Os eventos que chegaram nesse meio tempo vêm todos juntos; se a fila do serviço tiver passado do limite, o reinício do histórico já relê tudo pelo `init`. A página só fica escondida quando o [[riotOverlay]] põe as webviews para descansar.
- **Recupera perda de histórico.** Quando a fila pública informa reinício do histórico, lê `init` novamente e sincroniza contas, horário de atualização e operação.
- **Login sobrevive à visualização.** `signIn` recebe imediatamente o identificador da operação e aguarda seu fim por eventos ou `operation`, mantendo o retorno esperado pela interface. O serviço em segundo plano continua sendo dono do trabalho.
- **Sem prazo próprio (2026-12-16, [[ADR-058 Avisos só com certeza]]).** Até a 2.39.3 a espera do `signIn` desistia em dez minutos e dizia "Sign-in is taking longer", enquanto o Rust ainda esperava a atualização do jogo (até 20 min): um falso aviso de falha. Agora só o Rust decide o fim; a página espera a operação terminar. Se a operação que o Rust informa for outra (o login esperado sumiu), a espera resolve com `unknown: true`, e os [[cards]] não mostram nada. Falha sem texto devolve `error` vazio, para os cartões usarem o próprio texto traduzido em vez de um inglês fixo.
- **Descarte não cancela o login.** Ao descarregar a página, remove listeners, limpa o timer e resolve as esperas locais com `unknown: true`, sem aviso (antes, "The account view was closed"). Não envia cancelamento ao serviço.
- **Valores salvos não voltam.** Cadastro e edição enviam o texto recém-digitado, enquanto o estado recebido contém contas públicas e chaves mascaradas. Nenhuma função lê ou copia uma senha guardada.
- **Embutido no executável.** O `bridge_script` do [[managerHost]] põe o arquivo (`include_str!`) dentro de uma função, com `module` vazio, e troca o `ipcRenderer.invoke` pelo `invoke` do Tauri. Também passa `document.hidden` e o evento `visibilitychange` da página. O `window.api` sai congelado. Desde 2026-11-15 o arquivo não tem mais o ramo do Electron (`contextBridge`). Sem `contextIsolation`, a ponte vive no mesmo mundo da página; a defesa é a validação no Rust ([[ADR-033 Sobreposição no Tauri]]).

## Testes

`test/integration/manager/manager-preload.test.js`, no Node com `invoke`, relógio e temporizadores falsos, confere o mapeamento das funções e a forma dos argumentos, os eventos depois do cursor inicial e só nos canais permitidos, a espera da operação depois da resposta curta do login, falha e cancelamento sem repetir credenciais, a espera sem prazo próprio, a operação trocada e o descarte resolvendo como desconhecidos sem cancelar o serviço, e a página escondida sem consultas, salvo com um login esperando, e consultando na hora ao voltar. `src-tauri/tests/integration/manager/manager_host.rs` confere que o `bridge_script` traz este arquivo inteiro sobre o comando `manager`, com a visibilidade da página. Não autenticam contas reais.

## Pontos de atenção

- O serviço `events` e o conjunto de canais devem evoluir junto com este módulo e os [[cards]].
- Erros de uma consulta periódica não substituem o estado por uma lista vazia.
