---
tipo: memória
categoria: projeto
criada: 2026-12-19
atualizada: 2026-12-20
tags: [memória, ambiente]
---

# Formatação do PC

Em 2026-12-19 o usuário formatou o PC. Antes, o agente enviou ao GitHub o branch `feat/etapas-do-login` com todo o trabalho até a 2.42.1 (testes passando: 115 JS e 590 Rust). Os branches antigos já estavam todos contidos no `origin/main`.

**Restaurado em 2026-12-20:** checkout de `feat/etapas-do-login`; Build Tools 2022 com C++, Node 26, Rust 1.100.1 e `tauri-cli` 2.13.1; `npm ci`; `.claude/launch.json`; a chave voltou de uma cópia de backup do usuário (a `.pub` confere com o `pubkey` do `tauri.conf.json`) e a variável `TAURI_SIGNING_PRIVATE_KEY` foi recriada. Testes de novo em 115 JS e 590 Rust. Depois, para o release `v2.42.1`: GitHub CLI pelo `winget` em `C:\Program Files\GitHub CLI\gh.exe`, login pelo código do dispositivo (o `!` do prompt roda bash, então o agente iniciou o `gh auth login --web` em segundo plano e passou o código ao usuário), `gh auth setup-git`, e o nome e o e-mail do git recriados iguais aos dos commits anteriores. Falta só o usuário digitar as senhas de novo no Eclipse instalado.

Dois tropeços deste PC: o relógio do Windows veio 3 horas atrasado com o serviço de horário parado, e o npm recusou o certificado do registro até ligar o `w32time`; e compilar duas coisas em Rust ao mesmo tempo esgota os 14 GB de RAM, então use `-j 4` e uma compilação de cada vez.

**Por quê:** "vou formatar o pc e quero que tudo necessario para continuar apos a formatação seja salva no github".

**Como aplicar:** na primeira conversa depois da formatação, conferir e, se faltar, ajudar com:

- Clonar `arthurmchd/eclipse` e fazer checkout de `feat/etapas-do-login`; instalar o ambiente de [[Desenvolvimento]] (`rustup`, Build Tools com C++, `cargo install tauri-cli --version "^2" --locked`, Node 22+, `npm ci`).
- A chave das atualizações (`%USERPROFILE%\.tauri\eclipse-updater.key` e `.pub`) não vai para o GitHub ([[ADR-045 Atualização pelo GitHub]]). O agente pediu ao usuário que a copiasse para fora do PC antes de formatar; perguntar se copiou, devolver à mesma pasta e recriar a variável de usuário `TAURI_SIGNING_PRIVATE_KEY` com o caminho dela. A chave não tem senha. Sem ela, nenhum Eclipse instalado aceita atualizações novas.
- As senhas e sessões salvas no Eclipse são protegidas pelo DPAPI ([[safeStorage]]) e não abrem num Windows reinstalado, mesmo com o `data.json` copiado. O usuário digita as senhas de novo em Editar conta.
- `.claude/launch.json` (configuração da prévia, ignorada pelo git) tem só `node scripts/dev/preview-server.js` na porta 5178; recriar se preciso.
- Ficaram fora do GitHub de propósito: `.client-integration/`, `backups/`, `scripts/merge-claude-*` e `scripts/verify-decrypt/` (dados e ferramentas locais de recuperação).

## Relacionado

- [[Memória]]
- [[Preparação para muitos usuários]]
- [[Limpeza de disco no fim do projeto]]
