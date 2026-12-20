---
tipo: módulo
arquivo: src-tauri/src/application/companions.rs
camada: aplicação
testes: src-tauri/tests/application/companions.rs
tags: [módulo]
---

# companions

> Traduz o `contentId` de uma Pequena Lenda do TFT no nome da imagem que o cartão mostra, pela lista pública da CommunityDragon.

## Responsabilidade

Baixa o `v1/companions.json` da CommunityDragon quando precisa, guarda na memória só os pares `contentId` → nome do ícone e responde ao [[rankWatcher]]. Não lê nada da Riot nem da conta; quem acha o `contentId` é o [[gameRanks]] ([[ADR-060 Pequena Lenda pelo log do TFT]]).

## API pública

| Item | Tipo | Descrição |
|---|---|---|
| `Companions::new(http, now)` | construtor | `http` é o `RankHttp` do [[rankApi]]; `now`, o relógio em ms |
| `Companions::live()` | construtor | Com o `UreqHttp` e o relógio do sistema; é o que o [[main]] usa |
| `icon(content_id)` | método | O nome do ícone (ex.: `tooltip_chibized_base_classic_tier1`) ou `None` |
| `companion_icons(lista)` | função | Os pares válidos de uma resposta; pública para os testes |
| `COMPANIONS_URL`, `RETRY_MS`, `TIMEOUT_MS` | constantes | O endereço, 30 min entre tentativas e 20 s de limite |

## Dependências

- Usa: [[rankApi]] (`RankHttp`, `UreqHttp`), [[gameRanks]] (`companion_icon`)
- Usado por: [[main]], que o liga ao gancho `companion_icon` do [[rankWatcher]]

## Invariantes e decisões

- **Só ícones da pasta de Pequenas Lendas.** Um par entra só com `contentId` de 36 caracteres hexadecimais e hífens e com `loadoutsIcon` em `/lol-game-data/assets/ASSETS/Loadouts/Companions/<nome>.png`, pelo `companion_icon`. As cerca de 50 Pequenas Lendas guardadas em `Characters/...` ficam de fora e o cartão mostra o ícone de perfil.
- **Um download, depois cache.** A lista tem cerca de 1 MB e 2 mil itens. Fica na memória até o Eclipse fechar.
- **No máximo um pedido a cada 30 minutos.** Uma falha, ou um id que não está na lista (uma Pequena Lenda nova), só faz pedir de novo depois de `RETRY_MS`. Uma resposta ruim não apaga a lista boa que já existe.
- **Sem dados da conta no pedido.** É um GET simples, sem cabeçalhos nem Riot ID.

## Testes

`tests/application/companions.rs`: filtro dos pares (id inválido, sem id, ícone fora da pasta), um só download para vários pedidos, espera de 30 minutos depois de falha e de id desconhecido, e lista boa mantida depois de uma resposta 500. O download real foi conferido uma vez à mão com o Chibi Zed da conta do usuário.

## Pontos de atenção

- Se a CommunityDragon mudar o caminho do `companions.json`, nenhuma Pequena Lenda é achada e o cartão fica no ícone de perfil.
