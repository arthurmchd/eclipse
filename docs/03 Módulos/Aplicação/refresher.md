---
tipo: módulo
arquivo: src-tauri/src/application/refresher.rs
camada: aplicação
testes: src-tauri/tests/application/refresher.rs
tags: [módulo, tauri]
---

# refresher

> A fila de atualização de elos do Eclipse em Rust: o `refreshAll`, o `runRefresh`, o `scheduleRefresh` e o `nextRefreshAt` que no Electron moram no [[main]].

## Responsabilidade

- Atualizar os elos das contas pedidas (ou de todas), uma passada por vez, e agendar a próxima atualização pelo intervalo das configurações.
- **Não** fala com a Riot nem com as APIs: recebe o `refresh_account` do [[rankApi]] e o `check` do [[rankWatcher]] por ganchos.

## API pública

| Export | Tipo | Descrição |
|---|---|---|
| `Refresher` | struct | `request(ids)`, `schedule()`, `start()`, `stop()`, `next_refresh()`, `last_refresh()` |
| `RefreshStore` | trait | O que a fila precisa do [[store]]; implementada por `Mutex<Store>` |
| `RefreshHooks` | struct | `refresh_account`, `check_game`, `publish` e `now` |
| `iso(ms)` | função | Data no formato do `toISOString` |
| `FAILED` | constante | A linha fixa do `data.log` quando a passada não termina |

## Dependências

- Usa: [[store]], [[timers]].
- Usado por: [[main]] e o `AppPorts` ([[appPorts]]).

## Invariantes e decisões

- **`request` volta na hora.** A passada roda numa tarefa do [[timers]]; o [[managerService]] responde aos cartões sem esperar as APIs.
- **Uma passada por vez, e no máximo uma na fila.** Contas pedidas durante uma passada entram numa fila única, sem repetir; um pedido de todas transforma a fila em "todas"; um pedido de todas durante uma passada de todas é ignorado. Igual ao JS, conferido pelo mesmo cenário do `mainStartup.test.js`.
- **Sem chave de API, o jogo aberto primeiro e depois todas as contas.** Sem chave da Riot, TFT ou HenrikDev, a passada chama o `check` do [[rankWatcher]] e, desde 2026-11-15, também o `refresh_account` de cada conta, que busca o League no OP.GG ([[ADR-037 Elo do League pelo OP.GG]], [[opgg]]). Até lá, ela só lia o jogo aberto.
- **Só a passada de todas marca `lastRefresh`.** Uma passada parcial, uma interrompida pela saída do app e uma que falhou ao gravar não mexem nele. A falha vai ao `data.log` com o texto fixo `FAILED`.
- **`lastRefresh` só quando algum elo foi lido (2026-12-16, [[ADR-058 Avisos só com certeza]]).** Antes, uma passada de todas sem nenhuma leitura (sem rede, OP.GG ocupado, chaves recusadas) marcava a hora e os [[cards]] diziam "atualizado agora". Agora o gancho `refresh_account` devolve o `Refresh` do [[rankApi]], com `read`, e a passada só grava `lastRefresh` se uma conta leu algum jogo ou, sem chave, se o `check_game` do [[rankWatcher]] leu o jogo aberto. Para o agendamento não virar um laço de 5 s sem rede, a hora da passada fica em memória (`attempted`) e a próxima conta a partir da mais nova entre ela e `lastRefresh`. Não gravar não é falha: nada vai ao `data.log`.
- **A próxima atualização nunca vem antes de 5 segundos** e é `max(agora, última + intervalo)`. Intervalo 0 desliga o agendamento e publica `next-refresh` vazio. Ao iniciar, se a próxima já venceu (com 1 segundo de folga) e há contas, a passada começa na hora.
- **Parar é definitivo.** `stop` cancela o agendamento, corta a passada antes da próxima conta e faz pedidos novos serem ignorados.

- **Segunda leitura do OP.GG quando o usuário pede.** Desde 2026-11-15, pedido do usuário ([[ADR-037 Elo do League pelo OP.GG]]). Uma atualização pedida pelo usuário (`request`, usado pelo ↻, por salvar as configurações e por salvar uma conta) guarda as contas cujo `stats.lol` veio com `source: "opgg"` e, `FOLLOW_UP_MS` (8 s) depois, atualiza só essas de novo. Motivo: cada consulta faz o OP.GG atualizar o perfil, mas devolve o dado anterior; medido no mesmo dia, a atualização ficou pronta antes da consulta seguinte, poucos segundos depois. A segunda leitura não pede outra. As atualizações do relógio e da abertura do app não fazem segunda leitura, mas um pedido do usuário durante uma delas faz. Ela passa pela mesma fila e publica progresso, então o rodapé mostra "atualizando" de novo por um instante. Parar o Eclipse antes dos 8 s cancela a leitura.

## Testes

`src-tauri/tests/application/refresher.rs` cobre a passada sem leitura (hora antiga mantida, próxima depois do intervalo e não em 5 s, sem linha no log, com e sem chave), a fila (o cenário do JS, inclusive a conta que falha), o progresso e os eventos, a passada sem chave lendo o jogo e atualizando todas as contas, a segunda leitura do OP.GG (só a pedido do usuário, uma vez, também quando o pedido chega durante uma atualização automática, e cancelada ao parar), o agendamento a partir da última atualização, o início com atualização vencida e a parada no meio.

## Pontos de atenção

- No Electron, `refreshAll` devolve uma promessa que os cartões não usam. Em Rust não há o que esperar; o progresso chega pelos eventos `refresh-progress`.
