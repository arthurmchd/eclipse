---
tipo: índice
tags: [moc, memória]
---

# Memória

A memória do Claude Code neste projeto. O resto do vault guarda o porquê do código; esta pasta guarda o que o agente precisa lembrar entre conversas e que não cabe numa nota de módulo: preferências do usuário, combinados de trabalho e o estado de tarefas em andamento.

## Regras

- O agente lê este índice no começo de toda tarefa e abre as notas que tocam o assunto.
- Uma nota por fato, a partir do template [[Nota de memória]]. Categoria `preferência` (como o usuário quer que o agente trabalhe), `perfil` (quem é o usuário), `projeto` (trabalho em andamento, com datas absolutas) ou `referência` (onde achar algo fora do repositório).
- Antes de criar, procure uma nota que já cubra o fato e atualize-a. Nota que ficou errada é apagada, junto com a linha abaixo.
- O que o código, o git ou outra nota do vault já registram não vira memória: atualize a nota certa.
- O vault vai para o GitHub. Nada de senhas, tokens, nomes de contas Riot, e-mail ou outros dados pessoais.
- Toda nota nova ganha uma linha na lista abaixo.

## Notas

- [[Testes sem o usuário]]: só capturas das janelas do próprio Eclipse; nada de controlar a tela ou de Riot falsa
- [[Setup novo a cada mudança]]: subir a versão, gerar o Setup e instalar, sem perguntar
- [[Escolhas técnicas pelo agente]]: o usuário conta com a recomendação do agente em escolhas de tecnologia e de design
- [[Laboratório de velocidade do login]]: medição de 2026-11-21 na Riot real; onde o login perde tempo, digitação aplicada na 2.18.0, troca de conta por logout descartada (ADR-020)
- [[Preparação para muitos usuários]]: as cinco etapas feitas e publicadas na 2.19.1; falta a cópia da chave
- [[Respostas em português]]: sempre responder em português, mesmo depois de ler fontes em inglês
- [[Limpeza de disco no fim do projeto]]: em 2026-11-25 o cache de debug (85 GB) saiu; o cache do release, os Setups 2.29.x e `.client-integration/` ficam até o fim do projeto
- [[Formatação do PC]]: em 2026-12-19 tudo foi para o GitHub antes de formatar; restaurado em 2026-12-20 (ambiente, chave, branch), faltam só as senhas no Eclipse; usar `-j 4` no cargo
- [[Medição de CPU e memória]]: números de 2026-11-24 antes (2.28.4) e depois (2.29.0) das quatro primeiras otimizações, e o que ficou de fora e por quê
