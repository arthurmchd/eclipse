---
tipo: roadmap
tags: [limitações]
---

# Limitações conhecidas

## Riot

- **API local não é contrato público.** Os endpoints do Riot Client usados para sessão, autenticação e abertura de produtos podem mudar sem aviso. A [própria Riot](https://developer.riotgames.com/docs/lol#league-client-api) não garante documentação, disponibilidade nem aviso de mudanças.
- **Cartões dependem do desenho da tela de login.** A largura da coluna de login, a caixa "Ocultar contas" e os pontos que o [[riotWindowObserver]] lê são frações da janela da Riot. Um redesenho pode exigir ajuste ([[Atualização do Riot Client]]). A cópia privada presa a versões saiu em 2026-11-07 ([[ADR-028 Modo antigo removido]]).
- **Preenchimento de compatibilidade depende do layout.** [[loginForm]] usa posições medidas na v141 e as cores da caixa "Stay signed in" da v142. Um redesenho pode exigir ajuste. O caminho direto pela API não usa posições.
- **Elo sem chave só muda com o jogo aberto.** Desde 2026-11-08 ([[ADR-031 Elo lido do próprio jogo, sem chave]]). Conta nunca jogada desde a instalação fica sem elo, e conta parada não vê a perda de PDL por inatividade nem a nova temporada. Sem a chave da HenrikDev, o VALORANT não mostra RR, última partida, pico nem temporada passada; sem a da Riot, o LoL não mostra os cortes de Mestre+.
- **Pequena Lenda do TFT depende do log do TFT.** Desde a 2.42.1 ([[ADR-060 Pequena Lenda pelo log do TFT]]), ela é lida do `TFT.log` com o TFT aberto. Se a Riot mudar o formato do log, o cartão volta ao ícone de perfil sem aviso. Também não foi conferido se trocar de Pequena Lenda com o TFT aberto grava o grupo de novo no log. As Pequenas Lendas guardadas fora de `Loadouts/Companions` na CommunityDragon (cerca de 50 de 2 mil) também ficam no ícone de perfil.
- **Elo da temporada passada e banimentos são manuais.** A Riot API não informa. No VALORANT, a HenrikDev preenche quando disponível.
- **Login travado sem sinal da Riot termina com um fato, não com a causa.** Desde 2026-12-16 ([[ADR-058 Avisos só com certeza]]), quando a Riot não diz por que não confirmou o login, o Eclipse espera 3 min e diz só isso. Uma tela da Riot que o Eclipse não lê fica coberta só até os 12 s da checagem automática, e depois é revelada sem notificação. O caminho do CAPTCHA visível não foi conferido na Riot real.
- **Termos de uso.** Automatizar o Riot Client é zona cinzenta. O app não mexe nos jogos nem no Vanguard, mas o risco é do usuário.

## Windows

- **Cartões um instante atrás da Riot.** Os movimentos da janela da Riot chegam por evento entre processos; os cartões podem seguir com um pequeno atraso ([[ADR-012 Sobreposição presa à janela do Riot]]). Os flashes do login escondido saíram com ele em 2026-11-07.
- **DPAPI amarra os dados ao usuário e à máquina** ([[ADR-002 Segredos protegidos pelo DPAPI]]).
- **Só Windows.**
- **Setup sem assinatura.** O SmartScreen avisa na primeira execução, e não há atualização automática: uma versão nova é um Setup novo instalado por cima ([[ADR-030 Eclipse instalado por um Setup próprio]]).

## Validação

- O fluxo foi validado com testes isolados e os auxiliares foram compilados no Windows. **Não houve autenticação com contas reais nem abertura de partida durante a validação.** Falta conferir sessão nova, expirada e 2FA na instalação real.
- Para LoL e TFT, o "jogo aberto" é o lobby do League. O app não entra em filas.
