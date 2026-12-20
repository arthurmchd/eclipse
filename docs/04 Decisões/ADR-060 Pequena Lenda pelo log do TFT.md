---
tipo: decisão
status: aceita
data: 2026-12-17
tags: [adr, tft, cartões, privacidade]
---

# ADR-060 Pequena Lenda pelo log do TFT

## Contexto

Desde a 2.27.0, o hexágono do cartão do TFT deveria mostrar a Pequena Lenda escolhida na conta. Para isso, o [[gameRanks]] lia `/lol-cosmetics/v1/inventories/tft/companions` no cliente do League. Em 2026-12-17 o usuário notou que o hexágono mostrava o ícone de perfil do LoL. No `data.json` real, nenhuma conta tinha `companion`, embora cinco tivessem `splash`, que é lido do mesmo cliente.

O motivo: desde 2026-11-04 (patch 18.6), o TFT tem cliente próprio (`TFTClient.exe`, em Unreal), e a Riot está separando os cosméticos do League e do TFT. O usuário lembrou disso. Em 2026-12-17, com o TFT aberto e com a autorização do usuário, o agente olhou só para leitura:

- **Presença no Riot Client:** `/chat/v4/presences` traz, no TFT, só `accountRank` no `private` e um ícone genérico em `packedData`.
- **Cliente do TFT:** não abre porta local, e o Riot Client responde 404 em `/parties/v1/...`.
- **Log do TFT:** `%LOCALAPPDATA%\TFT\Saved\Logs\TFT.log` grava, quando o TFT abre, o grupo da conta com `{"puuid":"…", …, "metadata":{"memberData":{"TFT.Tactician":"<contentId>"}}}`. As quatro entradas eram da conta aberta, conferida pelo `puuid` da sessão, e apontavam o Chibi Zed, que o usuário confirmou ser o equipado.
- **Lista da CommunityDragon:** o `contentId` é o mesmo do `v1/companions.json` da CommunityDragon, que dá o `loadoutsIcon`. Os oito `companionContentId` do `TFTEoGStats.json` da última partida também foram achados ali.

## Decisão

Com o TFT aberto, o [[rankWatcher]] lê a Pequena Lenda pelo log do TFT:

1. O [[gameRanks]] pega o `puuid` e o Riot ID da sessão do Riot Client (`GET /chat/v1/session`).
2. Lê os últimos 16 MiB do `TFT.log` (`read_tail`, caminho pelo [[paths]]) e tira só o último `TFT.Tactician` desse `puuid` (`tft_tactician`), validado como UUID.
3. O [[companions]] baixa uma vez o `v1/companions.json` da CommunityDragon. Ele guarda na memória só os pares `contentId` → nome do ícone, aceitos pelo mesmo filtro de antes (`companion_icon`). Uma falha ou um id desconhecido só faz pedir de novo depois de 30 minutos.
4. A conta salva com aquele Riot ID ganha `lol.companion`, o mesmo campo e o mesmo formato de antes. Os cartões não mudam.

A leitura no cliente do League (`lol-cosmetics`) sai.

## Alternativas consideradas

- **`TFTEoGStats.json`:** só existe depois de uma partida, e não diz qual dos oito jogadores é a conta.
- **Guardar o `contentId` e resolver nos cartões:** os cartões não fazem pedidos de rede (`connect-src 'none'`), e abrir a CSP para a CommunityDragon seria mais superfície.
- **Embutir a lista no Eclipse:** ficaria velha a cada Pequena Lenda nova.
- **Tirar o hexágono:** o usuário quer a Pequena Lenda.

## Consequências

- **O que o Eclipse lê e guarda.** Passa a ler um arquivo do TFT, só leitura e só na memória. O log tem tokens e dados de grupo, mas o Eclipse tira dele apenas um UUID, e na conta fica só o nome do ícone. Nada do log vai para o `data.log` nem para a rede.
- **Novo pedido de rede.** O processo do Eclipse, e não só os cartões, faz um pedido à CommunityDragon: um GET sem dados da conta, no máximo uma vez a cada 30 minutos quando falta um id. A CommunityDragon já recebia o IP pelas imagens.
- **Quando atualiza.** Só com o TFT aberto, e só depois de o TFT gravar o grupo no log, o que acontece ao abrir. Trocar de Pequena Lenda com o TFT aberto aparece se o TFT gravar o grupo de novo, o que não foi conferido.
- **Fragilidade.** Depende do formato do log, que a Riot pode mudar sem aviso. Se mudar, o cartão volta ao ícone de perfil, sem erro na tela.
- Revisa a parte da Pequena Lenda da 2.27.0 ([[cards]], [[gameRanks]]).

## Relacionado

- [[gameRanks]]
- [[rankWatcher]]
- [[companions]]
- [[Segurança e privacidade]]
