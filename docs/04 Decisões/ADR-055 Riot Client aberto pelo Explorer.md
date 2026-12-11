---
tipo: decisão
status: aceita
data: 2026-11-29
tags: [adr, riot, windows, desempenho]
---

# ADR-055 Riot Client aberto pelo Explorer

## Contexto

O usuário mostrou o Gerenciador de Tarefas com "Eclipse (12)" usando 1,6 GB e o consumo de energia "Alto". Quase tudo era o League (1,15 GB) e o Riot Client (378 MB); o Eclipse e a WebView2 somavam uns 125 MB. O Gerenciador agrupa cada processo sob quem o criou, e o [[riotProcess]] criava o `RiotClientServices.exe` direto do Eclipse. O Riot virava filho do Eclipse, e o League, neto. Pedido do usuário: "acho bom separar, pois o usuario que nao entende pode pensar que o eclipse realmente ocupa tudo isso sozinho".

As flags `DETACHED_PROCESS` e `CREATE_NEW_PROCESS_GROUP` só desligam o console e o Ctrl+C. O Windows continua registrando o Eclipse como pai.

## Decisão

- O Riot Client é aberto pelo Explorer: o Eclipse pega o `IShellDispatch2` da área de trabalho (`IShellWindows` → `SID_STopLevelBrowser` → `IShellView` → `IShellFolderViewDual`) e chama `ShellExecute`, com os mesmos argumentos e a pasta do executável. Quem cria o processo é o `explorer.exe`, como num clique no atalho ([[shellLaunch]]).
- Se o Explorer não atende (sem área de trabalho, Explorer reiniciando, outro shell, Eclipse num AppContainer), o Eclipse volta ao início direto de antes, com o ambiente do [[windowsEnvironment]].
- Se o Explorer não responde em 10 s, o início falha sem tentar o caminho direto, para não abrir o Riot duas vezes.

## Alternativas consideradas

- **Trocar o pai pelo `PROC_THREAD_ATTRIBUTE_PARENT_PROCESS`:** guarda o ambiente e as flags, mas é a técnica de "falsificar o processo pai" (MITRE T1134.004). Antivírus e o anticheat da Riot vigiam isso; um gerenciador de contas não deve se parecer com malware.
- **Rodar `explorer.exe <caminho>`:** não passa `--headless`, e o Explorer pode mostrar uma janela de erro em vez de devolver a falha.
- **Agendador de Tarefas:** cria uma tarefa no sistema do usuário só para abrir um programa.
- **Deixar como estava:** o consumo real é o mesmo, mas a soma engana quem olha o Gerenciador.

## Consequências

- O Riot Client e o League aparecem fora do grupo do Eclipse. O consumo do Riot e do jogo não muda; muda só onde ele aparece.
- O Riot recebe o ambiente do Explorer, não o do Eclipse. É o ambiente normal do usuário, com o `LOCALAPPDATA` certo; a correção do [[windowsEnvironment]] só vale para o caminho direto.
- Com o Eclipse rodando como administrador, o Riot passa a abrir sem elevação, como no atalho. A automação do formulário ([[loginForm]]) continua funcionando: um processo elevado pode automatizar um não elevado.
- O início ganha uma chamada COM entre processos, de dezenas de milissegundos.
- Fechar o Eclipse já não fechava o Riot; continua assim.
- Não conferido na Riot real: a conferência foi com um programa do Windows aberto pelo mesmo caminho, olhando o processo pai.

## Relacionado

- [[riotProcess]]
- [[shellLaunch]]
- [[Medição de CPU e memória]]
