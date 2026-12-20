# Estudo-users — Minhas Notas: as perguntas e respostas do próprio usuário

**Data:** 19/12/2026 · **Status:** aplicado na branch `minhas-notas` em 20/12/2026, ainda não publicado.
**Base:** `main` em `cba2d84` (17/12/2026), frontend v0.1.91, servidor v0.5.0.

> Documento único para o Claude Code: o estudo e o passo a passo (§12). Trabalhe **um passo de cada vez** e confirme comigo (Carlos) nos portões marcados.
> Branch nova a partir do `main`. Nada de push, merge ou deploy sem confirmação.

---

## 1. A ideia

Atrair quem já percebeu a rapidez da busca do Auli, mas receia usar as respostas padronizadas. Cada
usuário passa a ter as suas próprias perguntas e respostas. O chat as procura junto com Serviços + FAQs e
mostra primeiro o que a pessoa escreveu.

## 2. O que fica definido

| | Tema | Definição |
| --- | --- | --- |
| **1** | A aba | Chama-se **Minhas Notas** e fica no mesmo lugar do menu. |
| **2** | A aba | Não há mais notas gerais, como as de hoje. |
| **3** | A aba | Contém uma lista de perguntas e respostas inseridas pelo usuário, que é identificado por um código. |
| **4** | A aba | Depende da entidade (estado): cada estado tem a sua lista. |
| **5** | O usuário | Há um usuário padrão, que não tem acesso a Minhas Notas na interface. |
| **6** | O usuário | Há um ícone do usuário no cabeçalho. Ao clicar nele, abre o menu de ingresso, que tem também a opção de sair. |
| **7** | O código | É escolhido pela pessoa: só letras e números, de 10 a 12 posições. Códigos óbvios são aceitos. |
| **8** | O código | Na criação, se o código já existir, o Auli apenas recusa. |
| **9** | O código | Um aviso pede que a pessoa use um código seguro e o anote, porque depois não há forma de recuperá-lo. |
| **10** | O código | Quem entra não precisa gravar nenhuma nota. |
| **11** | Entrada | As notas entram por um formulário em Minhas Notas e são vetorizadas ao salvar, no próprio `auli server`. |
| **12** | Arquivos | São dois por usuário, um para as notas e outro para os vetores, com o estado e o hash do código no nome. Ficam em `data/users/`, no servidor desktop, onde roda o `auli server`. |
| **13** | O chat | As notas são pesquisadas por RAG junto com Serviços + FAQs. |
| **14** | O chat | A resposta mostra primeiro a resposta do próprio usuário. Em seguida, no mesmo processo, vem uma resposta mista breve: Auli + usuário. |
| **15** | O chat | Não há mascaramento das Minhas Notas. |

## 3. O ingresso

```text
Auli   [RS SEFAZ-RS ×] [+]                      ☾  (👤)

Sem código                     Com código
┌──────────────────┐           ┌──────────────────┐
│ Criar meu código │           │ Sair             │
│ Já tenho código  │           └──────────────────┘
└──────────────────┘
```

O ícone fica à direita no cabeçalho, ao lado do botão de tema. **Criar meu código** abre:

```text
Escolha seu código
[ ____________ ]
Letras e números, de 10 a 12.

⚠ Use um código seguro, difícil de adivinhar.
  Quem souber o código pode ver e alterar suas notas.

  Anote-o agora. Depois de criado, não há como recuperá-lo.

[ Criar meu código ]
```

- **Usuário padrão** é quem não tem código neste navegador. Para ele, o Auli funciona como hoje.
- **Já tenho código** abre um campo para digitá-lo. Serve para quem volta ou está em outro computador.
- **O navegador lembra o código**, para a pessoa não digitá-lo a cada visita. **Sair** o apaga do
  navegador; as notas continuam no servidor.
- **Código que já existe:** a tela diz apenas "Escolha outro código."
- "Letras" são as de A a Z, sem acento e sem cedilha, e maiúscula e minúscula valem o mesmo.
- O código é o mesmo em todos os estados. O que muda de um estado para outro é a lista de notas.

## 4. Os arquivos

```text
data/users/
  rs-a91f…-notas.json       ← a fonte: o que a pessoa escreveu
  rs-a91f…-vetores.json     ← o índice, feito a partir das notas
  sc-a91f…-notas.json
  sc-a91f…-vetores.json
```

O nome segue o padrão dos vetores do Auli (`rs-faqs.json`), com o hash do código no meio. Como ele sozinho
identifica o usuário, é o hash completo, SHA-256, que o servidor já usa. O código em si não fica gravado.

Uma nota:

```json
{ "id": "n7", "pergunta": "…", "resposta": "…", "em": "2026-12-19" }
```

- **O arquivo das notas nasce vazio** quando o código é criado. É por ele que o Auli sabe que o código
  existe, para recusar um repetido e para aceitar quem volta. A conferência olha todos os estados.
- **A pasta não vai para o GitHub nem para o site.** O `.gitignore` já exclui tudo em `data/`, e o deploy
  copia só as pastas dos estados que estão no `registry.toml`.
- **Só o arquivo das notas precisa de backup.** O dos vetores se refaz a partir dele. As notas não se
  refazem pela coleta, como quase tudo em `data/`: apagar `data/` as apaga também.

## 5. A entrada e a vetorização

```text
formulário → auli server → grava a nota
                         → calcula o vetor e grava
                         → já vale na próxima pergunta
```

O formulário tem **Pergunta**, **Resposta** e **Salvar**, com a frase "Não inclua dados de contribuintes".

A rotina de coleta (scraper, snapshot, `auli-collections`, árvore `.md`) não se aplica: ela existe para
texto que vem de um site externo, em lote. Aqui a pessoa já entrega a pergunta e a resposta separadas. O
`auli update` também fica de fora: ele carrega o modelo a cada execução e exige reiniciar o servidor. O
`auli server` já tem o modelo carregado para vetorizar as perguntas do chat.

| Peça de hoje | Uso nas notas |
| --- | --- |
| `compose_faq_text_to_embed` | Monta o texto `P: … R: …` igual ao das FAQs, para nota e FAQ ficarem na mesma régua |
| `Engine::embed` | Calcula o vetor |
| `key_hash` | Só refaz o vetor se a nota mudou |
| Formato dos packs | O arquivo `-vetores.json` |
| `escrever_atomico` | Grava os arquivos sem risco de ficarem pela metade |
| `ReadStore` | Faz a busca na hora da pergunta |

- **Ordem.** Grava-se primeiro a nota e depois o vetor. Se o servidor cair no meio, a nota já está salva.
- **Tempo.** Medido em 20/12/2026: menos de 0,1 s para uma nota curta, 2,2 s para uma de 10.000 caracteres.
- **Corte.** O vetor cobre os primeiros 6.000 caracteres da nota, como nas FAQs. O resto é guardado e
  mostrado, mas a busca não o vê.
- **Fila.** O modelo atende um texto por vez: salvar uma nota e perguntar no chat ao mesmo tempo faz um
  esperar o outro por um instante.
- **Exceção.** Hoje o servidor não grava vetores, por construção. Passa a gravar, só na pasta dos usuários.

## 6. A pergunta no chat

1. A pergunta é vetorizada uma vez, como hoje.
2. O mesmo vetor busca em Serviços, em FAQs e nas notas daquele usuário naquele estado.
3. A tela mostra a nota da pessoa e, abaixo dela, a resposta mista breve.

```text
SUA RESPOSTA
O parcelamento cancelado pode ser reativado em até…

AULI + VOCÊ
Breve, com as citações [Serviço 2] [FAQ 4]
```

Para o usuário padrão, ou quando nenhuma nota se aproxima da pergunta, a resposta é a de hoje. O que conta
como "próxima" é uma distância máxima, a calibrar com perguntas reais (§11).

- O código só acompanha a pergunta no tipo **Serviços + FAQs**.
- Só a nota mais próxima entra na resposta.
- Com nota, a resposta mista toma o lugar da resposta de hoje, com prompt próprio.
- Se a triagem descartar todos os documentos, abaixo da nota sai o texto fixo de hoje, sem resposta mista.
- Um erro na busca das notas não derruba a consulta: sai a resposta de hoje.

## 7. O texto do Sobre

O Sobre diz hoje que não há cadastro nem login, e que CPF, CNPJ, telefone e e-mail não chegam ao provedor do
modelo. Para as notas isso deixa de valer, porque o modelo lê a nota como foi escrita para redigir a
resposta mista. O texto muda **antes** da publicação. Proposta:

> Se você criar um código, as suas Minhas Notas ficam guardadas no servidor da Auli. Quando ajudam a
> responder uma pergunta, são enviadas ao modelo de linguagem exatamente como você as escreveu. Não inclua
> nelas dados de contribuintes. O código não pede nome nem e-mail, e não há como recuperá-lo.

## 8. O que muda no repositório

São dois commits, com 59 arquivos, 2.334 linhas novas e 122 removidas. Cerca de 500 das novas são testes. Um
terceiro traz as correções da revisão (§10).

| Parte | Mudança |
| --- | --- |
| `auli-cli/src/usuarios.rs` | Novo. Os dois arquivos de cada usuário, a vetorização ao salvar e a busca |
| `auli-cli/src/api/` | As cinco rotas, com limite de uso próprio; `/v1/question` aceita o código e devolve a nota |
| `auli-cli/src/rag.rs` | Procura a nota, monta o contexto da resposta mista e registra a nota no log |
| `config/prompts/minhas-notas.txt` | Novo. O prompt **provisório** da resposta mista |
| `registry.toml`, `entities.ts`, `corpus.rs` | Sai a coleção `notas` de hoje |
| `app/MenuDoUsuario.tsx` | Novo. O ícone, o menu e as telas do código |
| `contexto/usuario.ts`, `api/usuario.ts` | Novos. O código neste navegador e as chamadas ao servidor |
| `secoes/notas/` | A lista, com criar, editar, apagar, copiar e buscar |
| `secoes/registro.ts`, `Home.tsx` | A aba depende do código; ao sair, volta ao chat |
| `secoes/chat/` | O cartão "Sua resposta" e, abaixo, "Auli + você" |
| `public/about.md` | O texto da §7 e os ajustes nas frases que deixariam de valer |
| `docs/` e READMEs | As decisões como D-USR-1 a 15 (auli_code.md §3.14); saem as menções às notas gerais |

### As rotas

Todas são POST, com o código no corpo. Na URL ele ficaria no histórico e nos logs de acesso.

| Rota | Corpo | Resposta |
| --- | --- | --- |
| `/v1/usuario/criar` | `codigo`, `entity` | `ok`, ou 409 se já existe |
| `/v1/usuario/entrar` | `codigo` | `ok`, ou 404 se não existe |
| `/v1/notas/listar` | `codigo`, `entity` | `notas` |
| `/v1/notas/salvar` | `codigo`, `entity`, `id` (só ao editar), `pergunta`, `resposta` | `notas` |
| `/v1/notas/apagar` | `codigo`, `entity`, `id` | `notas` |
| `/v1/question` | o de hoje, mais `codigo` (opcional) | o de hoje, mais `nota` (quando houver) |

## 9. Escolhas que fiz no código, baratas de trocar

Não estão na §2. Cada uma é um número ou uma linha.

| Escolha | Onde |
| --- | --- |
| Pergunta com até 500 caracteres, resposta com até 10.000, 500 notas por estado | `usuarios.rs` e, para os textos, `NotaForm.tsx` |
| 2 pedidos por segundo por IP, com folga de 20 | `ratelimit.rs` |
| Distância máxima de 0,45 para a nota contar como próxima | `rag.rs`, `NOTA_DISTANCIA_MAX` |
| Para o usuário padrão, a aba aparece apagada no menu, como as de estado sem coleção | `registro.ts` |
| O ícone só aparece com um estado aberto, porque o código nasce com a lista de um estado | `AppHeader.tsx` |
| Resposta da nota é texto puro: os links funcionam, o markdown não | `NotaItem.tsx`, `NotaDoUsuario.tsx` |
| Apagar uma nota pede confirmação na caixa do próprio navegador | `NotasList.tsx` |

## 10. O que foi verificado

Aplicado sobre o `cba2d84`. A árvore resultante é `ea2a3c3d1b779829053fbaee1469d74191fae167`, e um
`git am` do patch num clone limpo reproduz esse mesmo hash.

- **Servidor:** `cargo fmt` limpo e `clippy` limpo no `auli-cli` e no `auli-core`; `cargo test --workspace` passa, com 11 testes novos da
  gravação e 5 das rotas.
- **Interface:** Prettier, `tsc`, lint e build limpos; **431 testes** passam.
- **Guardas:** `check-sem-navi.sh`, `check-registry-sync.sh` e markdownlint.
- **Mutação:** sete defeitos foram recolocados na interface, um por vez. Seis derrubaram um teste. O que
  passou (a tela de quem saiu sobrar para quem entra) ganhou um teste, que agora o pega.
- **Telas:** no Chrome headless, com a API simulada, em 1360×820 claro e 390×800 escuro: menu, código
  recusado, código criado, lista vazia, criar nota, lista aberta, pergunta com nota e sair.

**Revisão de 20/12/2026**, com o BGE-M3 real e um LLM de mentira:

- **Corrigido:** com o LLM fora do ar ou pendurado, a nota achada se perdia. Agora aparece, com um aviso no
  lugar da resposta mista.
- **Corrigido:** trocar o modelo de vetorização deixava os vetores antigos valendo, e a nota sumia da busca
  em silêncio. O hash passou a incluir o modelo.
- **A distância de 0,45**, com 6 notas e 21 perguntas inventadas: a nota apareceu em 11 das 12 que ela
  respondia, em 1 das 6 de tema vizinho e em nenhuma das 3 sem relação. Nos logs do RS, o mesmo corte
  deixaria passar 65% das FAQs que a triagem descartou: as duas faixas se sobrepõem, e nenhum corte separa
  tudo. Se as notas reais mostrarem o mesmo, a triagem do RS pode julgar também a nota.

**Não verificado:**

- **A resposta mista com notas reais.** Há quatro exemplos com notas inventadas (§11).
- **A distância com notas reais.**
- Os packs reais, os testes marcados como `ignored` (pedem modelo), Safari, iOS, Firefox e leitor de tela.

## 11. Em aberto

**Como a resposta mista junta a nota com a fonte oficial.** O prompt do RS foi refeito em outubro para o
modelo não combinar documentos distintos, porque isso gerava respostas erradas. A resposta mista pede uma
combinação. Falta definir como ela junta as duas partes sem perder o que veio da nota e o que é oficial.

Para o código funcionar, o patch traz um prompt **provisório**: até três itens, **Confirma**, **Acrescenta**
e **Diverge**, com a origem de cada afirmação e no máximo 120 palavras. É uma proposta para ver na tela, não
uma definição. Trocá-lo é editar `config/prompts/minhas-notas.txt` e reiniciar o servidor, sem recompilar.

Decisão de 20/12/2026: o prompt provisório fica por ora, e será refinado depois. Quatro respostas do modelo
real, com notas inventadas no RS, mostram por onde começar:

| Nota | O que a resposta mista fez |
| --- | --- |
| IPVA: isento com 10 anos (errada de propósito) | Certo: apontou a divergência com os 20 anos da FAQ |
| Simples não entrega GIA | Pôs em **Diverge** o que a FAQ, na verdade, confirma |
| Documentos para isenção de IPVA de PCD | Disse que o Portal não traz informação, com quatro documentos aplicáveis no contexto |
| Segunda via de guia de ICMS | Pôs em **Diverge** o que os documentos só não mencionam, e citou por link, sem `[FAQ n]` |

**Observações, sem decisão:**

- Ao sair, a conversa que já está na tela continua nela até a página ser recarregada, inclusive as notas
  mostradas. A aba Minhas Notas fecha na hora.
- Como códigos óbvios são aceitos, quem tentar códigos comuns pode abrir as notas de outra pessoa. O limite
  por IP atrasa isso, mas não impede. O aviso na criação diz que quem souber o código vê as notas.

## 12. Passo a passo para o Claude Code

### Passos 1 e 2 — O patch, numa worktree (feito)

```bash
git worktree add -b minhas-notas ../auli-minhas-notas main
```

**Não troque de branch na pasta de produção:** o `start_server.sh` compila o que estiver no checkout, e um
reinício publicaria a função inacabada.

### Passo 3 — Verificar

```bash
cd auli-server && cargo fmt --all --check && cargo clippy --all-targets && cargo test --workspace
cd ../auli-frontend && npm ci && npm run format:check && npx tsc --noEmit && npm run lint && npm test && npm run build
cd .. && bash scripts/tools/check-sem-navi.sh && bash scripts/tools/check-registry-sync.sh
```

Rode também os testes `ignored` que pedem o modelo, já que aqui eles não rodaram. Se algum falhar, veja
antes se já falhava no `main`.

### Passo 4 — Subir o servidor e testar com o modelo real

Há um servidor de produção nesta máquina. **Pergunte-me antes de pará-lo ou reiniciá-lo.** Para testar sem
tocar nele, suba um segundo em outra porta (`auli server --port PORTA`), com
`AULI_DATA_DIR` apontando para uma pasta com links para as de `data/` e um `users/` próprio,
`AULI_CONFIG_DIR` para a `config/` da branch e `AULI_LOG_DIR` para uma pasta de teste. Ele carrega outro
modelo na memória: confira antes se há folga. O binário precisa de **outro nome**: o `start_server.sh`
encerra tudo o que casar com `release/auli server`.

```bash
curl -s localhost:PORTA/v1/usuario/criar -H 'Content-Type: application/json' \
  -d '{"codigo":"teste12345","entity":"rs"}'
curl -s localhost:PORTA/v1/notas/salvar -H 'Content-Type: application/json' \
  -d '{"codigo":"teste12345","entity":"rs","pergunta":"Como reativar parcelamento cancelado?","resposta":"Texto de teste."}'
ls -l "$AULI_DATA_DIR/users/"      # um -notas.json e um -vetores.json; o código não aparece em nenhum
```

Confira que:

1. criar o mesmo código de novo devolve 409;
2. apagar o `-vetores.json` à mão e perguntar de novo o refaz;
3. o log da consulta traz a nota, mas **não** traz o código.

### Passo 5 — Medir a distância (portão humano)

Grave cerca de dez notas reais, comigo. Para cada uma, faça duas perguntas que ela responde e uma de tema
vizinho que ela **não** responde. A linha `nota 1` da seção ADERÊNCIA do log traz a distância, mesmo quando
a nota fica de fora. Mostre-me a tabela e proponha o valor de `NOTA_DISTANCIA_MAX`. Eu decido.

### Passo 6 — Ler respostas mistas (portão humano)

Com as mesmas notas, junte de cinco a dez respostas mistas, com pelo menos uma nota que contrarie a fonte
oficial. Mostre-me cada uma ao lado da nota e dos documentos usados. É aqui que retomamos a questão da §11.
**Não publique com o prompt provisório sem a minha aprovação.**

### Passo 7 — Conferir no navegador (portão humano)

Sem `VITE_API_URL`, o frontend local chama a **produção**. Aponte para o servidor de teste:

```bash
cd auli-frontend && VITE_API_URL=http://localhost:PORTA/v1/question npm run dev
```

1. Sem código: ícone em contorno, Minhas Notas apagada no menu, chat como hoje.
2. **Criar meu código:** o aviso aparece; com 9 posições ou acento o botão fica inativo; código repetido
   mostra "Escolha outro código."
3. Criado o código: ícone preenchido e aba liberada. Recarregar a página mantém.
4. Criar, editar, copiar, buscar e apagar uma nota.
5. Trocar de estado: a lista é outra, o código é o mesmo.
6. Perguntar algo que a nota responde: "Sua resposta" em cima, "Auli + você" embaixo.
7. Mudar o tipo para Consultas Formais: a nota não aparece.
8. **Sair** com Minhas Notas aberta: volta ao chat. **Já tenho código:** as notas voltam.
9. Celular, e os dois temas.

### Passo 8 — O texto do Sobre (portão humano)

Mostre-me o `git diff main -- auli-frontend/public/about.md` para eu aprovar. Ele vai ao ar junto com a
função, nunca depois.

### Passo 9 — O arquivo das notas gerais (portão humano)

O `data/rs/ref/rs-portal-notas.txt` perde o uso, mas o `build-frontend-public.sh` continuaria copiando-o
para o site. Ele não está no git. Mostre-me o conteúdo, guarde uma cópia fora de `data/` e só então, com o
meu sim, retire-o.

### Passo 10 — Documento, versão e publicação (portão humano)

1. Mude o **Status** deste documento para publicado, com a data.
2. `npx markdownlint-cli2 docs/Estudo-users.md docs/auli_code.md` sem erros.
3. Suba a versão do frontend num commit separado, como de costume: `chore(frontend): v0.1.92`.
4. Inclua `data/users/` no backup. A coleta não o refaz.
5. Pare e me mostre o resumo. Com a minha confirmação: push, PR e merge.
6. Publique nesta ordem: **primeiro o servidor** (`./start_server.sh`), depois o site
   (`scripts/deploy-frontend.sh`). Na ordem inversa, o ícone apareceria sem as rotas.
7. Apague de `data/users/` os arquivos do código de teste, se você usou a pasta real.

**Para voltar atrás:** reverta o commit do PR e publique de novo. Os arquivos de `data/users/` ficam; não
os apague.

## Anexo — o patch

O patch saiu deste documento ao ser aplicado: o código está no git, nos dois primeiros commits da branch
`minhas-notas`.
