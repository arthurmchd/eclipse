---
tipo: módulo
arquivo: src-tauri/src/application/notices.rs
camada: aplicação
testes: src-tauri/tests/application/notices.rs
tags: [módulo, tauri]
---

# notices

> Decide quais avisos da bandeja o Eclipse em Tauri mostra e com que texto; no Electron, isso eram os `displayBalloon` do [[main]].

## Responsabilidade

- Transformar uma operação de login que falhou, um status que precisa de atenção e um erro da sobreposição em um aviso com título e texto.
- **Não** mostra nada: a trait `Notifier` fica com o [[toasts]].

## API pública

| Export | Tipo | Descrição |
|---|---|---|
| `Notice` | struct | Título e texto |
| `Notifier` | trait | `show(&Notice)` |
| `operation_notice(operation, language)` | função | Aviso da operação que falhou, se `status` for `failed`, com o título do que falhou |
| `status_notice(payload, language)` | função | Aviso de login que precisa de atenção, se `needsAttention` for `true` e o motivo for certo |
| `certain_reason(payload)` | função | O `attentionReason` do status, se for de `ATTENTION_REASONS` e não `unconfirmed` |
| `AttentionNotices` | struct | `status` e `operation`: um aviso por motivo em cada login |
| `open_failure_dialog(reason, language)`, `Dialog`, `DialogKind`, `OPENING_BLOCKED` | função, structs e constante | A caixa de "abrir as contas no Riot" que falhou: informação quando um login já está abrindo o jogo, erro com o motivo no resto |
| `error_notice(message, language)` | função | Aviso com o nome do app e a mensagem traduzida |
| `clip`, `MAX_CHARS`, `APP_NAME` | função e constantes | Corte em 240 caracteres e o nome "Eclipse" |

## Dependências

- Usa: [[language]], [[signInFlow]] (`Attention`, `ATTENTION_REASONS`).
- Usado por: [[main]].

## Invariantes e decisões

- **Notificação de atenção só com motivo certo (2026-12-16, [[ADR-058 Avisos só com certeza]]).** `status_notice` exige `attentionReason` de `ATTENTION_REASONS` diferente de `unconfirmed`; a espera sem sinal da Riot continua tirando a cobertura, mas não notifica. `AttentionNotices` guarda os motivos já avisados no login em andamento e não repete o mesmo; uma operação nova (outro `id`) ou o fim dela zera a lista.
- **O título diz o que falhou (ADR-058).** `operation_notice` usa `sign_in_failed` quando a falha foi em `prepare`, `sign_in` ou `verify`; `riot_failed` quando o pedido era só a Riot (`game: riot`); e `game_failed` no resto. Antes, toda falha era "Não foi possível abrir o jogo".
- **"O jogo está sendo aberto" é informação.** `open_failure_dialog` devolve `DialogKind::Information` só para `OPENING_BLOCKED` (o usuário abriu as contas durante um login), com o texto traduzido e sem o pedido de tentar de novo; as outras recusas são erro com o motivo traduzido entre o título e a dica da bandeja.
- **Os mesmos avisos do Electron.** Operação que falhou, login que precisa de atenção e erro da sobreposição, com títulos de [[language]] ([[ADR-034 Troca do Electron pelo Tauri]]). Desde 2026-12-16 com o título por tipo de falha e menos notificações de atenção (acima).
- **Só textos que já iam para a tela.** O texto vem da operação ou do status que os cartões já recebem, ou de uma mensagem traduzida; nenhum nome de conta, usuário ou senha.
- **Corte por caractere, não por byte.** 240 caracteres, como o `slice(0, 240)` do JS, sem partir um acento.

## Testes

`src-tauri/tests/application/notices.rs` cobre os três avisos nos dois idiomas, os casos que não viram aviso e o corte; desde 2026-12-16, também o título por etapa e por jogo, a atenção sem motivo certo que não notifica, a repetição barrada por motivo e por operação e a caixa de abrir as contas nos dois tipos.
