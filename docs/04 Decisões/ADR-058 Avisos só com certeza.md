---
tipo: decisão
status: aceita
data: 2026-12-16
tags: [adr, interface, login, avisos]
---

# ADR-058 Avisos só com certeza

Revisa [[ADR-053 Etapas do login na tela até o jogo abrir]] e [[ADR-057 Coluna fechada durante todo o login]] no que toca aos avisos. Não muda [[ADR-003 Sem contornar CAPTCHA ou 2FA]].

## Contexto

Pedido do usuário em 2026-12-16:

> precisamos atualizar toda a area de onde acontece os avisos de erros, atualmente tudo é muito mal explicado para o usuario ou sempre da um falso aviso. quero que os erros que apareçam na tela nao seja uma adivinha e sim apareça o aviso apenas quando tiver realmente certeza.

Um levantamento do código e do `sign-in.log` real (só leitura, 149 logins desde 2026-11-15) mostrou:

- **Dos 24 avisos e falhas mostrados, só 17 tinham certeza**: o código de 2FA (`multifactor`) e "Usuário ou senha incorretos" (`auth_failure`), que acertaram sempre.
- **"A Riot ainda não terminou o login"** é, na prática, um cronômetro de 12 s: o formulário de login da Riot sempre traz a configuração do hCaptcha, e o código lê isso como desafio. Três vezes ele apareceu sem motivo nenhum, porque o `recover()` do [[signInFlow]] relê o estado depois de uma falha e publica o aviso como efeito colateral, meio segundo antes do erro de verdade.
- **Um 2FA pode virar o aviso vago**: se a resposta da Riot traz `multifactor` e também o objeto do captcha, o captcha ganha.
- **"Não foi possível falar com o serviço de autenticação da Riot"** (7 vezes) vem de uma única leitura que falhou no meio da espera; tentar de novo funcionou logo depois.
- **"O Eclipse ainda não reconhece este Riot Client mais novo"** culpou a versão 144, que entrou normalmente seis minutos depois.
- **"Não foi possível acompanhar a janela do Riot. Reinicie"** apareceu 6 vezes horas depois do último jogo, com ninguém usando o PC.
- **Os textos escondem o motivo**: a barra do cartão diz sempre "Conclua a verificação na tela da Riot", toda falha chega com o título "Não foi possível abrir o jogo", e o host dos cartões troca qualquer erro por um texto genérico. Códigos crus ("Erro de login da Riot: authentication_error") e textos só em inglês chegam à tela.
- **Bugs que dão aviso falso ou nenhum**: o botão "Atualizar agora" não faz nada (falta `installUpdate` na lista do host); depois de uma falha no download, a atualização diz "não foi possível" sem tentar; o prazo fixo de 10 min da página dos cartões declara falha enquanto o Eclipse ainda espera a atualização do jogo (até 20 min); um erro ao guardar a sessão depois de o jogo abrir transforma o jogo aberto em falha; a nota de "atualizado agora" aparece mesmo quando nenhum elo foi lido.

## Decisão

**Um aviso só aparece com prova.** Cada coisa que o Eclipse mostra cai numa de três classes, e só a primeira pode usar linguagem de erro ou pedir a atenção do usuário.

1. **Certeza.** Um sinal explícito: um código da Riot com significado conhecido, um código do Windows, uma ação do usuário ou um estado conferido. Exemplos: `multifactor`, `captcha_not_allowed`, `auth_failure`, `rate_limited`, um `loginState` bloqueante conhecido da sessão do jogador, `eula_not_accepted`, `launch_failed_product_not_up_to_date`, o processo da Riot que sumiu, a senha que o DPAPI não abre. O aviso diz o motivo e o que fazer, com texto próprio para cada código.
2. **Espera.** Um prazo correndo ou um estado que pode ter outra causa. Vira só texto neutro de progresso na tela de etapas ("Ainda esperando a Riot confirmar o login…"), sem notificação do Windows, sem "erro" e sem causa adivinhada.
3. **Fim de prazo.** Quando a espera acaba, a operação falha dizendo o fato (o que não aconteceu e em quanto tempo) e o que o usuário pode fazer. Nunca diz uma causa que o Eclipse não viu.

### Regras que saem disso

- **Pedido de atenção com motivo.** O status do [[signInFlow]] que tira a cobertura leva um código de uma lista fechada. Só os motivos certos (2FA, verificação de segurança, ação pedida pela conta, termos do jogo, jogo recusado) geram a notificação do Windows. O motivo `unconfirmed` (a Riot não confirmou o login depois de 12 s, sem dizer por quê) continua tirando a cobertura, porque a Riot pode estar mostrando algo que o Eclipse não lê ([[ADR-057 Coluna fechada durante todo o login]]), mas é dito como fato e não notifica.
- **O motivo que a Riot dá ganha do captcha.** `multifactor` e erros explícitos valem mesmo quando a resposta traz o objeto do captcha.
- **Estados bloqueantes da sessão do jogador têm texto próprio** (termos, Riot ID, região, idade, conta restrita), em vez do aviso vago.
- **Leitura que falha uma vez não derruba o login.** Na espera pela conta, uma falha de leitura da API local é tolerada por até 10 s. Se o processo da Riot sumiu, o aviso diz isso; se ela só parou de responder, diz que ela parou de responder.
- **Ler o estado não mostra nada.** O diagnóstico depois de uma falha só escreve no log.
- **Jogo aberto é sucesso.** Depois da etapa "Jogo aberto", nenhum erro de bastidor (guardar sessão, fechar a janela da Riot, salvar dados) vira falha; vai para o log. Um cancelar nesse ponto não fecha o jogo.
- **Uma falha, um lugar certo.** A barra do cartão mostra o texto do motivo; o título da notificação diz o que falhou (login, jogo, Riot); o host dos cartões entrega a mensagem de uma lista fechada de falhas conhecidas, em vez de trocar tudo pelo genérico; a linha de aviso dos cartões não some sozinha por um evento de fundo.
- **Nada técnico ou em inglês na tela** para quem usa o português. Códigos viram frases.
- **Falhas de fundo se recuperam antes de avisar.** O acompanhamento da janela da Riot tenta de novo sozinho; só avisa se não voltar.

## Alternativas consideradas

- **Só reescrever os textos.** Deixaria o cronômetro de 12 s, o efeito colateral do `recover()` e a leitura única que derruba o login: os mesmos alarmes, com outras palavras.
- **Tirar todos os avisos de espera.** Um CAPTCHA visível que o Eclipse não lê ficaria coberto até o prazo de 3 min. A espera continua tirando a cobertura, só sem alarme.
- **Esperar mais antes de avisar.** Troca um palpite cedo por um palpite tarde; o problema é a falta de prova, não o tempo.

## Consequências

- Menos notificações e nenhuma com causa inventada; as que sobram dizem o motivo real.
- Um login que trava sem sinal da Riot termina com um texto de fato ("A Riot não confirmou o login em 3 minutos"), menos específico que o palpite de antes, mas verdadeiro.
- Tolerar falhas de leitura na espera muda o "fail-closed" de [[Limitações conhecidas]]: o login ainda só segue com a autorização confirmada pela Riot; o que muda é que um soluço da API local não o encerra.
- Cada texto novo entra em [[language]] e no `cardsText.js` nos dois idiomas.
- Precisa de conferência na Riot real para o caminho do CAPTCHA visível, que os testes só cobrem com dependências falsas.

## Relacionado

- [[signInFlow]] · [[riotAuthentication]] · [[signInService]] · [[notices]] · [[cards]] · [[managerHost]] · [[manager-preload]] · [[riotWindowObserver]] · [[appUpdater]] · [[refresher]] · [[safeStorage]]
- [[Segurança e privacidade]]
