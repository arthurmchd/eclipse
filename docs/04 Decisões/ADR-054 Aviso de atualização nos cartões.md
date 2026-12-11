---
tipo: decisão
status: aceita
data: 2026-11-26
tags: [adr, segurança, distribuição, interface]
---

# ADR-054 Aviso de atualização nos cartões

## Contexto

Na 2.32.2 o usuário atualizou um segundo notebook da 2.28.1 e achou ruim o caminho: o aviso é um balão do Windows que some sozinho, e a instalação fica num item do menu da bandeja que quase ninguém abre ([[ADR-045 Atualização pelo GitHub]]). Pedido dele: "tem como aparecer um aviso na tela caso tenha alguma atualização disponível?".

A tela que o usuário vê o tempo todo é a dos [[cards]], sobre a Riot. Hoje ela não sabe que existe uma versão nova, e não tem como pedir a instalação.

## Decisão

Quando o [[updates]] acha uma versão nova, os cartões mostram uma faixa no topo: "Eclipse <versão> disponível", com o botão **Atualizar agora** e um × que esconde a faixa até a próxima versão. O clique no botão faz o mesmo que o item da bandeja.

- **Dado novo para a página.** O `init` passa a trazer `update` (`{ version, installing }`), e um canal novo, `update-status`, leva o mesmo objeto quando ele muda. A versão é só a que já passou por `valid_version`; nada de notas, endereço ou assinatura vai para a página.
- **Comando novo da página.** `installUpdate`, sem argumentos. Ele só pede ao [[updates]] a instalação da versão que o próprio Rust achou e guardou. A página não escolhe versão, endereço nem arquivo.
- **As regras da ADR-045 continuam.** Só com um clique do usuário; recusado com um login em andamento (a faixa diz para esperar o login); o Setup só roda com a assinatura conferida pelo plugin no [[appUpdater]]; com "Procurar atualizações" desligado, não há pergunta ao GitHub e a faixa não aparece.
- **A bandeja e o balão ficam.** Quem está sem a Riot aberta continua com o balão e o item da bandeja.
- **A instalação vai para uma thread.** O download leva segundos, e o comando da página responde na hora; uma falha mostra o mesmo alerta da bandeja e devolve o botão.

## Alternativas consideradas

- **Instalar sozinho, sem clique:** mais simples para o usuário, mas fecharia o Eclipse sem aviso, talvez no meio do uso, e a ADR-045 recusou isso de propósito.
- **Abrir uma janela própria do Eclipse com o aviso:** chama mais atenção, mas o Eclipse não tem janela fora da Riot e passaria a ter só para isso.
- **Balão do Windows que não some:** o Windows não garante isso, e o balão continua fora da tela que o usuário olha.
- **Aviso só no rodapé, sem botão:** não resolve, porque a instalação continuaria escondida na bandeja.

## Consequências

- A atualização chega com um clique na tela que o usuário já usa.
- **A página dos cartões ganha um comando que dispara uma instalação.** Um script injetado nos cartões poderia apertar esse botão sem o usuário. O dano fica limitado: só roda a versão mais nova que o Rust achou no endereço fixo, com a assinatura conferida, e nunca no meio de um login. Quem escreve a página continua preso pela CSP sem script de fora ([[Segurança e privacidade]]).
- O canal `update-status` não leva dado de conta.
- Uma regra a mais para cuidar no [[manager-preload]] e no `ManagerService`: o canal e o comando têm de estar nas listas fechadas dos dois lados.

## Relacionado

- [[ADR-045 Atualização pelo GitHub]]
- [[updates]]
- [[appUpdater]]
- [[cards]]
- [[manager-preload]]
- [[Segurança e privacidade]]
