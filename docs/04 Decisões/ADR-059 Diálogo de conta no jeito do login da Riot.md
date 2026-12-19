---
tipo: decisão
status: aceita
data: 2026-12-17
tags: [adr, interface, cartões]
---

# ADR-059 Diálogo de conta no jeito do login da Riot

Segue [[ADR-040 Visual da Riot e sons da interface]] no diálogo de adicionar e editar conta.

## Contexto

O usuário quis refazer o diálogo "Adicionar conta". De nove propostas numa página fora do projeto, escolheu a D, a do login da Riot, e pediu que ficasse "o mais parecido possível com a tela de login real da Riot em questão de animações, sons e qualquer outra coisa".

Em 2026-12-17 o agente leu, só para leitura, o pacote do Riot Client instalado (`RiotClientElectron/resources/app.asar`), sem extrair nada para o projeto e sem escrever na pasta da Riot:

- a lista de arquivos, para ver se a tela de login tem sons próprios;
- as folhas de estilo, para tirar as medidas, cores e tempos da tela de login (`.float-input`, `.input-label`, o botão `SignInButton`, `.login-form-messaging-error`);
- o componente do campo, para ver quando o rótulo sobe e o que o campo de senha mostra.

O que foi achado:

- **Sem sons.** O pacote só tem dois sons de notificação (pedido de amizade e mensagem) e o vídeo do punho. Nem a tela de login nem os botões tocam som.
- **Campo.** 48 px de altura, cantos de 4 px e borda de 2 px transparente. O fundo cinza é `rgba(128,128,128,.1)` (`#f2f2f2` no branco) e passa a `.2` (`#e6e6e6`) com o mouse em cima. No foco, o fundo fica transparente com a borda em `#1f1f1f`. Tudo troca em `.1s ease-out`.
- **Rótulo.** Fica dentro do campo, com 10 px, peso 800, espaçamento de .8 px e cor `#636363`. Fica no meio do campo quando ele está vazio e sem foco, e sobe para o alto com foco ou com texto. Não muda de tamanho, só desliza, também em `.1s ease-out`.
- **Senha.** Tem um olho de 24 px para mostrar e ocultar, e um ícone de 16 px quando o Caps Lock está ligado.
- **Botão de entrar.** Quadrado de 64 px com cantos de 20 px, seta de 32 px e o vermelho da Riot `rgb(213,50,53)`. Com o mouse em cima, ganha uma camada branca de 15% (10% ao apertar). Desligado, fica com o fundo do campo e a seta cinza.
- **Erro.** O texto do erro fica acima dos campos, em roxo `rgb(186,39,231)`. O campo com erro ganha fundo lilás `rgb(238,214,245)`.

## Decisão

O `#account-dialog` passa a ter a tela de login da Riot com esses valores:

- título centralizado;
- erro em roxo logo abaixo do título;
- campos cinza com o rótulo dentro;
- olho e aviso de Caps Lock na senha;
- ícones dos jogos como quadrados;
- botão quadrado com a seta, que só liga quando os campos obrigatórios estão preenchidos e gira enquanto salva;
- abaixo dele, os links em caixa alta: Cancelar, Várias contas ou Uma conta, e Remover conta.

O diálogo fica em silêncio: os sons do League ([[sounds]]) não tocam dentro dele, porque a tela real não tem som.

Nenhum arquivo da Riot entra no Eclipse. A seta, o olho e o ícone do Caps Lock são SVG desenhados no próprio HTML. A fonte continua a Inter.

## Alternativas consideradas

- **Manter os sons do League no diálogo.** Seria mais "Riot" no geral, mas não é como o login real funciona, e o pedido foi ficar igual ao login.
- **Usar o vídeo do punho ou os sons do pacote da Riot instalado.** Exigiria ler arquivos de `C:\Riot Games\` em tempo de execução, abrir a CSP para eles e depender da versão instalada. Isso não compensa num diálogo de cadastro.
- **Rótulo que encolhe ao subir**, como no Material Design. A Riot não encolhe o rótulo, só o desliza.

## Consequências

- O diálogo de conta não segue mais o tema do jogo: o vermelho, o cinza e o roxo são fixos, como na tela da Riot.
- Os valores vieram do Riot Client de 2026-12-17. Se a Riot mudar o login, o diálogo não acompanha sozinho.
- O teste `the account dialog follows the Riot sign-in screen…` (`cardView.test.js`) prende as medidas principais e os campos que `cards.js` lê, para uma mudança de estilo não quebrar o formulário.

## Relacionado

- [[cards]]
- [[sounds]]
- [[Estudo - Visual da Riot]]
- [[ADR-040 Visual da Riot e sons da interface]]
