---
tipo: módulo
arquivo: src-tauri/src/riot/riot_process.rs
camada: riot
testes: src-tauri/tests/riot/riot_process.rs
tags: [módulo]
---

# riotProcess

> Inicia o `RiotClientServices.exe` pelo Explorer, fora da árvore de processos do Eclipse, em modo `--headless` por padrão.

## Responsabilidade

- Uma função: `launch_client`. Inicia o processo do Riot Client e volta assim que o Windows confirma o início.
- Não espera o serviço ficar pronto. Quem espera é o [[signInFlow]] ou o [[riotClient]].
- Não pede jogo nem produto.

## API pública

| Item | Tipo | Descrição |
|---|---|---|
| `launch_client(exe, visível)` | função | Inicia o cliente desacoplado do Eclipse |
| `launch_with(exe, visível, início)` | função | O mesmo, com o início trocável para os testes |
| `start(plano, pelo Explorer, direto)` | função | Tenta o Explorer e cai no início direto se ele não atender |
| `spawn_through_explorer(plano)` | função | Pede o início ao Explorer pelo [[shellLaunch]] |
| `plan(exe, visível, ambiente)` | função | Monta o `LaunchPlan` (argumentos, flags e ambiente) sem executar nada |
| `spawn_detached(plano)` | função | Executa um plano direto, como filho do Eclipse |

Modos:

| Chamada | Argumentos | Flags | Quem usa |
|---|---|---|---|
| escondido | `--headless` | `DETACHED_PROCESS`, `CREATE_NEW_PROCESS_GROUP`, `CREATE_NO_WINDOW` | Reinício no [[signInFlow]] |
| visível | nenhum | `DETACHED_PROCESS`, `CREATE_NEW_PROCESS_GROUP` | [[riotInterface]] (formulário nativo e abertura do cliente), `start_client` e o início visível do [[signInFlow]] |

Pelo Explorer, o processo começa na pasta do executável com o ambiente do Explorer, escondido (`SW_HIDE`) no modo escondido e normal no visível. No início direto, recebe o ambiente inteiro do [[windowsEnvironment]], sem entrada nem saída padrão.

## Dependências

- Usa: [[shellLaunch]] (`open_through_explorer`) e [[windowsEnvironment]] (`environment_for_riot`).
- Usado por: [[riotClient]] e [[riotInterface]] (interface para o formulário nativo).

## Invariantes e decisões

- **`--headless` é uma opção do `RiotClientServices`.** Esconder a janela do processo sozinho não impede que o processo filho dele mostre a interface do cliente.
- **Produto só depois da verificação.** A escolha do jogo fica de propósito para depois de verificar a conta. Nenhum argumento de produto é passado aqui.
- **Riot fora do grupo do Eclipse.** Desde 2026-11-29 ([[ADR-055 Riot Client aberto pelo Explorer]]) quem cria o Riot é o Explorer. O Gerenciador de Tarefas agrupa por processo pai; criado pelo Eclipse, o Riot e o League apareciam somados no grupo do Eclipse. As flags `DETACHED_PROCESS` e `CREATE_NEW_PROCESS_GROUP` não mudam o pai.
- **Volta ao caminho direto só se o Explorer recusar.** Explorer ausente ou sem área de trabalho cai no início direto de antes. Explorer que não responde em 10 s vira erro, sem início direto, para não abrir o Riot duas vezes.
- **Sem trocar o pai à força.** `PROC_THREAD_ATTRIBUTE_PARENT_PROCESS` faria o mesmo, mas é a técnica de falsificar o processo pai que antivírus e anticheat vigiam.
- **Processo independente.** O Riot continua rodando se o app fechar, e o app não espera o processo terminar.
- **Perfil do Windows certo.** No início direto, o ambiente passa por `environment_for_riot`, que corrige o `LOCALAPPDATA` de um AppContainer temporário. Pelo Explorer, o ambiente já é o normal do usuário.
- **Interface só visível.** Desde 2026-11-07 ([[ADR-028 Modo antigo removido]]) saiu a opção que criava a interface escondida para o monitor de janelas. A interface só é pedida no modo visível.
- **Erro sem detalhes do sistema.** Qualquer falha de `spawn` vira "Could not start the Riot Client. Check its path and Windows permissions".

## Testes

`src-tauri/tests/riot/riot_process.rs`:
- O modo escondido usa `--headless` e não cria janela.
- O modo visível abre a interface oficial, nunca escondida.
- O processo recebe o `LOCALAPPDATA` que a Riot espera.
- Uma falha ao iniciar não expõe detalhes do comando do sistema.
- O cliente começa na própria pasta e só fica escondido no modo `--headless`.
- Com o Explorer atendendo, o início direto não roda; sem ele, roda o mesmo plano; com o Explorer travado, nada roda e o erro volta.

O caminho real pelo Explorer foi conferido em 2026-11-29 com o `PING.EXE` do Windows: o processo pai era o `explorer.exe`. Não foi conferido com o Riot Client.

## Pontos de atenção

- **Depende do `--headless`.** Se a opção deixar de existir ou mudar de efeito, o reinício pode mostrar a interface: [[Atualização do Riot Client]].
- **Só funciona com os serviços parados.** Se `RiotClientServices.exe` já roda em `--headless`, uma nova chamada visível não cria interface. O [[riotInterface]] trata esse caso.
- **Volta cedo.** O início só confirma que o processo começou. Pelo Explorer, nem isso: só que o Explorer aceitou o pedido. Um cliente que fecha logo depois não é detectado aqui.
