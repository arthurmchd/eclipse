---
tipo: decisão
status: aceita
data: 2026-12-11
tags: [adr, interface, login, janelas]
---

# ADR-057 Coluna fechada durante todo o login

Revisa [[ADR-024 Coluna de login coberta durante o login]], [[ADR-053 Etapas do login na tela até o jogo abrir]] e, só durante um login do Eclipse, [[ADR-017 Cartões cedem a vez aos avisos da Riot]].

## Contexto

Relato do usuário em 2026-12-11:

> sempre esta acontecendo um problema na tela da esquerda que mostra as etapas de login, ou aparece um quadrado preto ou as animações saem meio bugado e simplesmente sem animaçao

Até aqui, antes de a conta entrar, a cobertura deixava um furo de 11 × 11 px no ponto `PANEL` que o [[riotWindowObserver]] lê para saber se um aviso da Riot escureceu a janela. A 2.34.1 fechou o furo enquanto a Riot está sem janela, mas ele reabria assim que uma janela da Riot voltava. O `sign-in.log` real mostra a Riot reabrindo com a interface no meio da etapa "Preparar a Riot" ("restarting it with the interface"). Nesse momento a janela nova ainda está preta, carregando, e:

- o furo mostrava a Riot preta: um quadrado escuro ao lado da etapa 2;
- o observador lia o ponto escuro como aviso (`dimmed`), e a sobreposição inteira sumia até a Riot clarear. Ao voltar, a tela de etapas era desenhada de novo, com as animações recomeçando.

## Decisão

Durante todo o login pelo Eclipse (operação `running`, sem `needsAttention` e sem `done`), a cobertura ocupa a coluna inteira, sem furo, e a escolta ignora o `dimmed` do observador. O que precisa do usuário chega só pelo fluxo de login, como já acontecia depois de a conta entrar.

- **2FA, CAPTCHA, termos, Riot ID, região e jogo recusado** continuam tirando a cobertura na hora, porque vêm do [[signInFlow]] como `needsAttention` ([[ADR-003 Sem contornar CAPTCHA ou 2FA]] não muda).
- **Riot minimizada** continua escondendo o Eclipse.
- **Fora de um login** nada muda: o observador lê o ponto da própria Riot, e um aviso dela esconde os cartões ([[ADR-017 Cartões cedem a vez aos avisos da Riot]]).

## Alternativas consideradas

- **Ignorar o escuro só até o painel ter sido visto claro naquela janela.** Tiraria a piscada, mas o quadrado preto continuaria aparecendo pelo furo enquanto a Riot carrega.
- **Fechar o furo só enquanto a janela da Riot é nova.** Dependeria de um prazo para a Riot terminar de carregar, que varia com o PC e com atualizações.
- **Manter o furo e mudar o ponto lido.** Qualquer ponto da coluna fica preto enquanto a Riot carrega.

## Consequências

- Some o quadrado escuro e a piscada da sobreposição no meio do login.
- Antes de a conta entrar, um aviso da Riot que o fluxo não conhece fica coberto até o prazo do fluxo acabar; aí a operação falha e a Riot aparece. Era a regra só depois do login ([[ADR-053 Etapas do login na tela até o jogo abrir]]), e agora vale no login inteiro.
- O ponto do observador deixa de ser lido na Riot durante o login. Ele lê a própria cobertura, clara, e não sai nada dele.
- Precisa de conferência na Riot real: a Riot reabrindo no meio do login sem quadrado nem piscada.

## Relacionado

- [[overlayCover]] · [[riotOverlay]] · [[riotWindowObserver]] · [[signInFlow]]
- [[Segurança e privacidade]]

Revisto na 2.40.0 pela [[ADR-058 Avisos só com certeza]] no que toca aos avisos: cada pedido de atenção leva um motivo, só os certos notificam, e a espera sem sinal da Riot é dita como fato.
