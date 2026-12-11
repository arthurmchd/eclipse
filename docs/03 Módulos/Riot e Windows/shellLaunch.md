---
tipo: módulo
arquivo: src-tauri/src/platform/windows/shell_launch.rs
camada: plataforma
testes: src-tauri/tests/platform/windows/shell_launch.rs
tags: [módulo]
---

# shellLaunch

> Pede ao Explorer do Windows que abra um programa, para que o processo novo seja filho do `explorer.exe` e não do Eclipse.

## Responsabilidade

- Uma função: `open_through_explorer`. Chega ao `IShellDispatch2` da área de trabalho e chama `ShellExecute` com o programa, os argumentos, a pasta e o modo da janela.
- Não decide o que abrir nem cai em outro caminho quando falha. Quem decide é o [[riotProcess]].
- Não devolve o processo criado: o Explorer só confirma que aceitou o pedido.

## API pública

| Item | Tipo | Descrição |
|---|---|---|
| `open_through_explorer(pedido)` | função | Abre o programa pelo Explorer; erro `NotFound`, `TimedOut` ou outro |
| `ShellRequest` | struct | Programa, argumentos numa linha, pasta e modo da janela |
| `SHOW_HIDDEN` / `SHOW_NORMAL` | constantes | `SW_HIDE` e `SW_SHOWNORMAL` |

## Dependências

- Usa: `windows` (COM e `Win32_UI_Shell`).
- Usado por: [[riotProcess]].

## Invariantes e decisões

- **O Explorer é quem cria o processo.** O caminho `IShellWindows` → `SID_STopLevelBrowser` → `IShellView` → `IShellFolderViewDual` → `IShellDispatch2::ShellExecute` faz o Explorer rodar o programa como num clique, com o ambiente e o nível de acesso dele ([[ADR-055 Riot Client aberto pelo Explorer]]).
- **Programa inexistente não chega ao Explorer.** O Explorer mostraria uma janela de erro ao usuário em vez de devolver a falha; o módulo confere o arquivo antes e devolve `NotFound`.
- **Thread própria com COM de apartamento único.** A chamada roda numa thread `eclipse-shell-launch` com `COINIT_APARTMENTTHREADED`, sem tocar no COM das outras threads.
- **Prazo de 10 s.** Um Explorer travado não prende o login: depois do prazo vem `TimedOut`, e a thread fica esperando sozinha. Quem chama não deve tentar outro caminho nesse caso, porque o Explorer ainda pode abrir o programa.

## Testes

`src-tauri/tests/platform/windows/shell_launch.rs`:
- Um programa inexistente é recusado com `NotFound` antes de falar com o Explorer.

O caminho até o Explorer não roda nos testes automáticos, porque abriria um processo de verdade. Foi conferido à mão em 2026-11-29 com o `PING.EXE` do Windows: o processo pai era o `explorer.exe` e os argumentos chegaram.

## Pontos de atenção

- **Depende da área de trabalho do Explorer.** Sem Explorer (outro shell, Explorer reiniciando, logo no começo da sessão do Windows) a função falha e o [[riotProcess]] cai no início direto.
- **Sem elevação.** Com o Eclipse rodando como administrador, o programa abre com o nível do Explorer.
