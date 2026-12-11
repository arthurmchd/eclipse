---
tipo: decisão
status: aceita
data: 2026-11-29
tags: [adr, interface]
---

# ADR-056 Só o fundo escuro

## Contexto

Desde a [[ADR-049 Fundo escuro opcional]], um botão com lua e sol na faixa da lista alternava o fundo da página dos [[cards]] entre claro (o padrão) e escuro, salvo como `pageTheme`. Pedido do usuário em 2026-11-29: "faça com que exista apenas o modo escuro e retire o icone de mudar (ja que agora so vai ter o modo escuro)".

## Decisão

- O fundo escuro da ADR-049 passa a ser o único: as regras `:root[data-page=dark]` viraram regras de `:root`, e `--backdrop` é `#111316`. O `<html>` já não recebe `data-page`.
- Saem o botão `#page-theme`, os textos "Tema escuro"/"Tema claro", `PAGE_THEMES`, `pageThemeOf` e `otherPageTheme` do `cardView.js`, e a configuração `pageTheme` do [[managerService]] e do [[store]]. `saveSettings` com `pageTheme` agora é recusado como chave desconhecida.
- A webview dos cartões nasce com o fundo `#111316`, no lugar de `#f2f1ee`, para não piscar clara antes de a página carregar.
- Como na ADR-049, só o fundo e o que fica direto sobre ele mudam. Busca, filtros, caixas, avisos, rodapé e cartões continuam como estavam. A cobertura das etapas do login continua da cor do painel da Riot ([[overlayCover]]).

## Alternativas consideradas

- **Esconder o botão e manter `pageTheme`:** deixaria uma configuração sem uso, que valeria `light` para quem nunca mudou.
- **Converter o valor salvo:** não há o que converter; o `pageTheme` antigo fica no arquivo de configurações sem efeito e some de `public_settings`.

## Consequências

- Uma configuração e um botão a menos. Quem usava o fundo claro passa ao escuro, sem opção de voltar.
- As regras escuras continuam com o prefixo `:root`, que lhes dá a precedência sobre as regras claras de base que antes vinha de `[data-page=dark]`. Um tema claro no futuro exigiria separar as cores de novo.
- Substitui a [[ADR-049 Fundo escuro opcional]] e o fundo claro fixo da [[ADR-047 Fundo claro e estilo do jogo só nos cartões]].

## Relacionado

- [[cards]]
- [[ADR-049 Fundo escuro opcional]]
