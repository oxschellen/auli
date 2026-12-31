# Estudo-consulta-unificada-frontend — a consulta "Geral" na tela do chat

**Data:** 30/12/2026 · **Status:** em produção desde 30/12/2026 (PR #341, frontend v0.1.94). A coluna do
chat (§11) saiu de outro jeito, no PR #343, em produção desde 31/12/2026: ela acompanha a janela, entre 836px e
1120px (D-UI-11). O que vale hoje está no `docs/auli_code.md`, §3.4.2 e D-UI-11.
**Base:** `main` em `1f30dc3` (30/12/2026), frontend v0.1.93.
**Par deste estudo:** `estudo-chat-unificado.md` (servidor e prompt). Este cobre a Fase 2 dele e
substitui a §9.4.
**Leitura prévia:** `auli-frontend/src/secoes/chat/` (`SystemMessage.tsx`, `Fontes.tsx`,
`SelectQuestionType.tsx`, `lib/`), e as decisões D-UI-\* e D-SF-\* do `docs/auli_code.md`.

> Documento único para o Claude Code: o estudo, o passo a passo e, no Anexo, dois patches: o da consulta
> Geral (código e testes) e o da coluna mais larga, que é independente e pode entrar já (§11). Trabalhe **um passo de cada vez** e confirme comigo (Carlos) nos portões da §8. Branch nova a
> partir da `main`. Nada de push, merge ou deploy sem confirmação.
> Se a `main` tiver andado, o repositório vence: refaça o encaixe, não force o patch.

---

## 1. O pedido e a resposta curta

O chat ganha a opção **Geral**: uma pergunta, as cinco fontes, duas respostas. O servidor faz a busca e a
redação. A tela precisa de quatro coisas:

1. oferecer a opção no menu, só onde ela existe;
2. mostrar a resposta simplificada e, a um clique, a completa;
3. transformar em selo a citação de qualquer fonte, e não só de Serviço e FAQ;
4. listar até 40 fontes, com títulos longos, de um jeito que dê para ler.

Cabe **no frontend e no script que gera o `entities.ts`**: 22 arquivos, 576 linhas novas (240 delas de
teste) e 117 removidas. O contrato da API não muda de forma: o `type` ganha o valor `5`, e o campo `fontes`,
que já existe, passa a vir preenchido nele.

**Aplique depois do portão da Fase 1 do servidor**, não antes. O motivo está na §7.

## 2. O que a tela espera do servidor

É tudo o que liga os dois estudos. Se o servidor sair diferente disto, o ajuste é aqui.

| O quê | O que a tela espera | O que acontece se faltar |
| --- | --- | --- |
| Pedido | `{ question, entity, type: 5 }`, sem `codigo` | — |
| `prompt_geral` no `registry.toml` | O gerador escreve `geral: true` na entidade | A opção não aparece no menu |
| `answer` | Um texto só, com os títulos **Resposta simplificada** e **Resposta completa** em negrito | Com um título só, essa parte aparece aberta e há um botão de copiar. Sem nenhum, o texto sai corrido |
| `fontes[].rotulo` | O mesmo do texto (`Parecer 6`, `Acórdão TARF 1`), sem repetir | A citação fica como texto entre colchetes |
| `fontes[].titulo` | O formato da §9.2 do estudo do servidor: norma e dispositivo antes da pergunta; número e ementa | A lista funciona, mas "Parecer 6" fica sem o número do parecer |
| `fontes` quando a redação falha | A lista vem mesmo assim (D-GER-11) | Só a mensagem de erro, sem as fontes |
| Tempo | Resposta em até 70 s, que é quando o navegador desiste | "A requisição excedeu o tempo limite", sem fontes |

## 3. As decisões

Continuam a numeração do estudo do servidor (D-GER-1 a 12).

| | O quê | Por quê |
| --- | --- | --- |
| **D-GER-13** | A Geral é a primeira do menu, e o padrão continua sendo Serviços + FAQs. A ordem é uma lista escrita no código | O `Object.keys` devolve chaves numéricas em ordem crescente, e o "5" cairia no fim |
| **D-GER-14** | O que é citação quem diz é a **lista de fontes da resposta**, e não uma lista de palavras do código | O rótulo muda com a entidade: "Acórdão TARF" no RS, "Acórdão TAT" em SC. Com a lista, nenhum estado novo mexe neste arquivo |
| **D-GER-15** | A simplificada fica à vista; a completa abre pelo botão "Ver resposta completa" | Aberta, a completa empurra as fontes para longe |
| **D-GER-16** | Um botão de copiar para cada versão, e cada cópia leva no fim as fontes **que ela cita**, com título e link | Fora do Auli, `[Legislação 1]` é a posição numa lista que quem recebe não tem |
| **D-GER-17** | Na lista de fontes, a coluna do rótulo tem a largura do rótulo mais longo, e na tela larga o título quebra ao lado dele | Com títulos de mediana 124 caracteres, quase todos caíam para a linha de baixo (§4.3) |
| **D-GER-18** | Em tela baixa, o menu de tipos ganha rolagem | Com cinco opções ele passa de 350px e abre para cima: no celular deitado, a Geral saía da tela |

O patch segue as recomendações do estudo do servidor nas seis perguntas da §8 dele. **Elas ainda não foram
decididas.** O que muda no código se a escolha for outra:

| Pergunta | O patch faz | Para trocar |
| --- | --- | --- |
| 1. Como gerar as duas respostas | Uma chamada, dois títulos no texto | Com duas chamadas, o servidor teria de juntar os textos sob os mesmos títulos |
| 2. Completa aberta ou fechada | Fechada | `useState(false)` em `RespostaCompleta.tsx` |
| 3. O nome da segunda | "Resposta completa" | Os rótulos em `RespostaCompleta.tsx` e `SystemMessage.tsx`. O título no texto do modelo é outro assunto: mora no prompt e em `lib/secoes.ts` |
| 4. Lugar no menu e padrão | Primeira; padrão segue "1" | `ORDEM` e `DEFAULT_TYPE` em `lib/tipoDeConsulta.ts` |
| 5. Quais estados | Os que tiverem `prompt_geral` | `registry.toml`. Estado sem as cinco fontes derruba um teste, de propósito (§4.1) |
| 6. Minhas Notas na Geral | Não: o código do usuário só vai no tipo 1 | A condição em `hooks/useConversa.ts` |

## 4. O desenho

### 4.1 O tipo 5

`tiposDisponiveis` filtra uma ordem fixa. A Geral não depende de uma coleção, e sim do interruptor da
entidade:

```ts
const ORDEM: QuestionType[] = ["5", "1", "2", "3", "4"];

export function tiposDisponiveis(entity: Entity): QuestionType[] {
  return ORDEM.filter((tipo) => {
    if (tipo === "5") return entity.geral;
    const colecao = COLECAO_DO_TIPO[tipo];
    return colecao === null || hasCollection(entity, colecao);
  });
}
```

`entity.geral` sai do gerador: `Boolean(e.prompt_geral)`. O texto de apresentação cita as cinco fontes pelo
nome, então há um teste que falha se alguém ligar a Geral num estado que não tem todas. Ligar SP, SC ou PR
pede antes um texto sem a legislação.

O histórico ("Minhas perguntas"), a linha de contexto da resposta e a preferência gravada já funcionam para
o tipo novo, porque leem as mesmas tabelas.

### 4.2 A resposta

```text
┌ Geral · respondida em 12 s ─────────────────┐
│ ┌ RESPOSTA SIMPLIFICADA ──────────────────┐ │
│ │ Não. A saída para outro estabelecimento │ │
│ │ … [Legislação 1] [Parecer 6]            │ │
│ └─────────────────────────────────────────┘ │
│ [ › Ver resposta completa ]                 │
│ ─────────────────────────────────────────── │
│ Fontes                       39 recuperadas │
│ CITADAS NA RESPOSTA                         │
│ Legislação 1   Decreto 37699-1997 — RICMS…  │
│ Parecer 6      PARECER Nº 25091 — REMESSA…  │
│ › 32 também consideradas                    │
│ ─────────────────────────────────────────── │
│   Log da consulta · Copiar simplificada     │
│                     · Copiar completa       │
└─────────────────────────────────────────────┘
```

- `dividirSecoes()` aceita os dois títulos novos e os põe nas duas seções que já existem. "Resumo" e
  "Detalhes" seguem valendo para os outros tipos.
- `soltarTitulos()` é nova. A completa tem até cinco blocos com título em negrito ("**O que diz a lei**").
  Sem uma linha em branco em volta, o markdown cola o título no parágrafo de baixo ou no fim da lista de
  cima. É o mesmo defeito que a D-UI-5 já tinha achado no "Resumo".
- "Citadas na resposta" conta as duas versões. Uma fonte citada só na completa aparece na lista mesmo com
  a completa fechada.
- Se a redação demorar demais ou falhar, a mensagem do servidor aparece como texto e a lista de fontes já
  vem aberta, porque o texto não cita nenhuma.

### 4.3 As fontes

A lista foi testada com os documentos reais que a base do RS devolve hoje para a pergunta da transferência
entre filiais: 10 de legislação, 10 pareceres, 4 acórdãos, 5 serviços e 10 FAQs. São 39 títulos, com mediana de
124 caracteres e máximo de 367.

A §9.4 previa trocar a largura fixa de 64px por 112px. Sozinha, a troca não resolvia: o título longo não
cabe na mesma linha e cai inteiro para baixo do rótulo, com qualquer largura. O patch faz o título quebrar
**ao lado**, a partir de 768px, e no celular mantém os dois empilhados.

**Isso muda também o tipo 1.** FAQ com pergunta longa, que hoje fica embaixo do rótulo, passa para o lado.
Conferido no computador e no celular, com vereditos da triagem: o selo "depende de condição" continua no lugar.

### 4.4 As citações

O patch lê o que está entre colchetes e compara com os rótulos de `fontes`, sem contar acento, caixa nem
tipo de espaço. Aceita `[Serviço 2, FAQ 4]` e `[Serviço 2 e FAQ 4]`.

Uma mudança para todos os tipos: citação de fonte que **não está na lista** (`[Serviço 9]`, quando vieram 5)
hoje vira um selo que não leva a lugar nenhum. Agora fica como texto.

## 5. O que mudou em relação à §9.4 do estudo do servidor

Implementar mostrou alguns pontos que o esboço não tinha:

| Ponto | §9.4 | Aqui | Por quê |
| --- | --- | --- | --- |
| Nome da coleção no texto de apresentação | "pareceres" | "consultas formais" | É o nome que o menu e a aba usam desde 12/12/2026 |
| Texto de exemplo da caixa | "Pergunte sobre qualquer tema tributário…" | "Pergunte a todas as fontes de uma vez…" | O acervo não cobre qualquer tema (imposto de renda, por exemplo) |
| Copiar a simplificada | Só o texto | O texto e as fontes que ela cita | Mesmo motivo da completa, e é a que mais será copiada |
| Largura do rótulo | 112px fixos | Pela lista, com o título ao lado | §4.3 |
| Títulos dos blocos da completa | — | `soltarTitulos()` | §4.2 |
| Caractere invisível no rótulo | — | Ignorado | O modelo às vezes o escreve depois do colchete; o `protegerMarcas` já trata disso nas marcas de CPF e CNPJ |
| Menu em tela baixa | — | Rolagem | D-GER-18 |
| Só uma das versões veio | "Um copiar só" | Isso, e a completa sozinha aparece aberta | Um botão "ver completa" sem nada acima dele esconderia a resposta |

**A `main` também andou desde a base do estudo do servidor** (`d24778b`). Para quem for fazer a Fase 1:

- A função `recortar()` da §9.1 **já existe** no `rag.rs`, igual, e o tipo 3 já corta cada acórdão em 30 mil
  letras (#334). O primeiro item da Fase 0 está feito, e a Geral deve reaproveitar a função.
- Os dois pares da multa por falta de nota fiscal foram escritos (`1f30dc3`). A lacuna da §3.5 fechou, e a
  pergunta 5 do portão agora deve ser **respondida** com as alíneas "a" e "d", e não dizer que falta fonte.
- A #334 registra o erro de limite de uso da API visto em produção em 30/12. A conferência da cota na Fase 0
  deixou de ser só prevenção.

## 6. O que foi verificado

Sobre o `1f30dc3`: `tsc` limpo, `npm run lint` sem avisos, `format:check` ok, `npm run build` ok,
`check-sem-navi.sh` ok, e **472 testes** passando (eram 452). A árvore resultante é
`1bda3366520d4cb66b0196b03e576fe2eb85f4c0`.

**Com a Geral ligada:** com `prompt_geral` na entidade `rs` do registry, o gerador muda só o RS para
`geral: true`, e os 472 testes seguem passando. Com ele também em `sc`, o teste das cinco fontes falha, como
deve.

**Por mutação:** onze defeitos recolocados, um por vez. Cada um derrubou ao menos um teste.

| Defeito recolocado | Testes que caíram |
| --- | --- |
| A Geral por último no menu | 1 |
| A Geral oferecida em toda entidade | 3 |
| O código do usuário vai também na Geral | 1 |
| Rótulo fora da lista vira selo | 4 |
| O caractere invisível não é tirado do rótulo | 1 |
| Os títulos da Geral não são reconhecidos | 5 |
| O título do bloco cola no texto | 1 |
| A completa nasce aberta | 2 |
| A cópia sai do texto já com links | 1 |
| A cópia leva todas as fontes, e não só as citadas | 3 |
| Dois botões de copiar com uma versão só | 2 |

**No Chrome headless**, com a API simulada (o exemplo da §6 do estudo do servidor e as 39 fontes reais):

- 1440×900 claro e escuro, e 390×844: menu, estado inicial, resposta fechada e aberta, fontes, clique no selo
  até a fonte realçada. Sem rolagem horizontal em nenhuma.
- O corpo enviado é `{"question": …, "entity": "rs", "type": 5}`.
- Menu em 844×390 e 740×360: antes da D-GER-18 ele começava 52px e 86px acima do topo da tela; agora cabe.
- Tipo 1 com triagem, em 1440 e 390: Resumo, Detalhes, selos e vereditos no lugar.

**Não verificado:**

- O servidor real e a LLM. A resposta simulada foi escrita à mão; falta ver se o modelo respeita
  os dois títulos.
- `[Legislação 1 e 2]`, com o segundo número solto, fica como texto. O prompt pede um colchete por documento.
  Se aparecer na leitura das 16 respostas da Fase 1, vale tratar em `rotulosDe()`.
- Safari e iOS, leitor de tela, e o menu com o teclado virtual aberto.

## 7. Passo a passo

**Por que depois da Fase 1.** Sem o código novo, o servidor trata o tipo 5 como Serviços + FAQs
(`from_code` manda o valor desconhecido para o padrão). A tela mostraria "Geral" e "Resposta simplificada"
sobre uma resposta de outra coleção, sem erro nenhum. Além disso, com este patch na `main`, pôr
`prompt_geral` no registry já liga a opção no próximo deploy do frontend, antes da leitura das 16 respostas.

Na Fase 1, deixe o `gen-frontend-entities.mjs` como está: a mudança dele vem neste patch.

### Passo 1 — Conferir o servidor

```bash
curl -s https://api.auli.com.br/v1/question -H 'Content-Type: application/json' \
  -d '{"question":"Incide ICMS na transferência de mercadoria entre filiais, e como fica o crédito?","entity":"rs","type":5}' \
  | jq '{inicio: .answer[0:80], rotulos: [.fontes[].rotulo]}'
```

Tem de vir "**Resposta simplificada**" no início e rótulos das cinco fontes. Se vierem só `Serviço` e `FAQ`,
o servidor no ar ainda é o antigo: pare.

### Passo 2 — Extrair os patches

Os dois patches estão no Anexo, em blocos cercados por `~~~~~patch`, e o script extrai ambos. Rode com este
arquivo em `docs/`. Se um hash divergir, pare e me avise.

```bash
cd ~/Desktop/auli
mkdir -p /tmp/dger && python3 - <<'PY'
import re, pathlib, hashlib
doc = pathlib.Path("docs/estudo-consulta-unificada-frontend.md").read_text(encoding="utf-8")
for nome, corpo in re.findall(r"^~~~~~patch (\S+)\n(.*?)^~~~~~$", doc, re.S | re.M):
    pathlib.Path("/tmp/dger", nome).write_text(corpo, encoding="utf-8")
    print(hashlib.sha256(corpo.encode("utf-8")).hexdigest(), nome)
PY
```

Esperado:

```text
f5ad153c69f01eb26525d0c214245f9befadadccc070808a1bf876d255345a8c  0001-consulta-geral-na-tela.patch
f099928b0e5a4cd869d40ad731f38427e46752a5ce10ab5888a5fc596c0ffcae  0002-coluna-do-chat.patch
```

### Passo 3 — Aplicar numa branch e ligar no RS

```bash
git status --short                 # só este estudo pode aparecer; se houver mais, pare e me pergunte
git switch -c consulta-geral-tela
git am -3 /tmp/dger/0001-consulta-geral-na-tela.patch
git rev-parse HEAD^{tree}          # se a base era o 1f30dc3: 1bda3366520d4cb66b0196b03e576fe2eb85f4c0
node scripts/tools/gen-frontend-entities.mjs
git diff                           # uma linha: "geral: true" no rs
```

O patch traz `geral: false` em todas as entidades, porque na base dele o registry ainda não tinha
`prompt_geral`. Leve a linha do RS num commit próprio: é ela que liga a opção.

Se o `git am` parar em conflito, resolva preservando as duas intenções. Se for no `entities.ts`, não resolva
à mão: rode o gerador. Não use `git am --skip`.

### Passo 4 — Verificar

```bash
cd auli-frontend
npm ci && npm run format:check && npm run lint && npm test && npm run build
cd .. && bash scripts/tools/check-registry-sync.sh && bash scripts/tools/check-sem-navi.sh
```

### Passo 5 — Conferir no navegador (portão humano)

Com `npm run dev`, que fala com a API de produção:

1. No RS, o menu abre com "Geral" em primeiro, e "Serviços + FAQs" segue marcado. Em SP, não há "Geral".
2. Enviar a pergunta da transferência: simplificada à vista, botão, fontes das cinco coleções.
3. Abrir a completa: cada bloco com o título na sua linha.
4. Clicar num selo de cada fonte: a tela vai até ela e a realça.
5. "Copiar simplificada" e "Copiar completa", coladas num e-mail: o texto certo, e só as fontes citadas nele.
6. A pergunta da certidão de situação fiscal: a lista de fontes não pode sugerir que um parecer sem relação
   sustentou a resposta.
7. Trocar para "Serviços + FAQs" e perguntar: Resumo e Detalhes como sempre, fontes com o título ao lado.
8. No celular, em pé e deitado: o menu inteiro alcançável, e os três botões do pé sem cortar.
9. Reabrir uma pergunta da Geral em "Minhas perguntas": o seletor volta para "Geral".

### Passo 6 — Registrar e fechar

- `docs/auli_code.md`: a tabela da §3 (D-GER-13 a 18) junto das D-GER-1 a 12 do servidor. A D-SF-10 diz que
  a lista de fontes é só de Serviços + FAQs: acrescente a Geral.
- `docs/auli_features.md`, §3.1: "Quatro fontes, e o usuário escolhe qual consultar" ganha a Geral. A lista
  dali já omitia a Legislação; corrija junto.
- `auli-frontend/DESCRIPTION.md`: a Geral entre os tipos do `type`, e o `RespostaCompleta.tsx` na lista do
  chat.
- Versão do frontend num commit `chore(frontend): v0.1.94` separado.
- Deploy com `scripts/deploy-frontend.sh`, depois do servidor.

**Para desligar:** tire o `prompt_geral` do registry, rode o gerador e publique o frontend. O código fica, e a
opção some.

## 8. Portões humanos: o que eu preciso aprovar

- **As seis perguntas do estudo do servidor** (tabela da §3).
- **Os textos novos**, que são a primeira coisa que quem chega lê:

  | Onde | Texto |
  | --- | --- |
  | Menu | "Geral" · "Todas as fontes numa resposta fundamentada" |
  | Apresentação | "**Geral** procura na legislação, nas consultas formais, nos acórdãos, nos serviços e nas FAQs, e responde em duas versões: simplificada e completa." |
  | Caixa | "Pergunte a todas as fontes de uma vez…" |
  | Exemplo 1 | "Incide ICMS na transferência de mercadoria entre filiais, e como fica o crédito?" |
  | Exemplo 2 | "Qual a base de cálculo do ITCD na doação com reserva de usufruto?" |
  | Exemplo 3 | "O que acontece com a empresa do Simples que passa do sublimite?" |

- **Copiar a simplificada com as fontes.** A alternativa é só o texto, que deixa `[Legislação 1]` sem
  explicação para quem recebe.
- **A lista de fontes do tipo 1**, que muda junto (§4.3).

## 9. Observações, sem decisão

- **"Parecer 6" pode ser lido como o número do parecer.** A dica do selo e a lista mostram "PARECER Nº 25091",
  mas só para quem passa o mouse ou desce a página.
- **Ementa em maiúsculas pesa na lista.** O Acórdão Pleno 153/25 ocupa cinco linhas no computador (quatro
  com a coluna da §11) e oito no celular.
- **Quem voltar para uma versão antiga do frontend** perde do histórico as perguntas feitas na Geral: o leitor
  antigo descarta o tipo que não conhece, e a gravação seguinte apaga de vez.

## 10. Fora de escopo

- Selos e lista de fontes nos tipos 2, 3 e 4. A tela já aceita: basta o servidor mandar `fontes`.
- A resposta aparecendo aos poucos, a triagem na Geral e Minhas Notas na Geral (§12 do estudo do servidor).
- Texto de apresentação que muda com as fontes de cada estado. Só faz falta quando um segundo estado ligar a
  Geral.

## 11. A coluna do chat mais larga

Pedido de 30/12/2026: a área da resposta 5% mais larga de cada lado, no desktop. A coluna passa de 760 para
**836px** (38px por lado), em todos os tipos de consulta.

| | O quê | Por quê |
| --- | --- | --- |
| **D-UI-11** | As mensagens, o estado inicial e a caixa de mensagem leem a largura de uma constante só, `CHAT_WIDTH` | Os três se alinham (D-UI-4), e o número estava repetido em quatro lugares |

A caixa de mensagem ganhou também uma margem mínima de 12px. Sem ela, a coluna nova encostaria a caixa nos
dois painéis em janelas entre 1280 e 1348px.

Medido no Chrome, com os dois painéis abertos a partir de 1280px:

| Janela | Coluna antes | Coluna agora | Caixa agora |
| --- | --- | --- | --- |
| 1920 e 1440px | 760px | 836px | 836px |
| 1366px | 760px | 836px | 830px |
| 1280px | 760px | 768px | 744px |
| 1024px | 760px | 800px | 776px |
| 390px (celular) | 390px | 390px | 365px |

A 1280px, a barra lateral e "Minhas perguntas" deixam 768px livres, então quase não há ganho. Com um dos
dois recolhido, a coluna chega aos 836px.

**Não depende do servidor nem do outro patch.** Pode ir num PR próprio, antes. Aplicados os dois, em qualquer
ordem, a árvore é a mesma (`97a0e467dfa3ebfd02eeebcd5646e394f7ba2170`), com os 472 testes passando.

```bash
git switch -c largura-do-chat main
git am -3 /tmp/dger/0002-coluna-do-chat.patch
git rev-parse HEAD^{tree}          # se a base era o 1f30dc3: e7d0b5b8a44df7cf0826be16dc9d29217d0bfd2c
```

Verifique como no Passo 4. Se este entrar primeiro, o hash do Passo 3 deixa de valer: o esperado lá passa a
ser o da árvore com os dois. No `docs/auli_code.md`, registre a D-UI-11 e corrija os 760px na D-UI-4 e na
D-HIST-7.

---

## Anexo — os patches

Dois arquivos `git format-patch` íntegros. Extraia com o script do Passo 2.

~~~~~patch 0001-consulta-geral-na-tela.patch
From ff7a00537a9b2b31a67064e7fa0e0c7261b5537c Mon Sep 17 00:00:00 2001
From: oxschellen <oxschellen@gmail.com>
Date: Wed, 30 Dec 2026 22:18:19 -0300
Subject: [PATCH] =?UTF-8?q?feat(chat):=20a=20consulta=20Geral=20na=20tela?=
 =?UTF-8?q?=20=E2=80=94=20todas=20as=20fontes,=20em=20duas=20respostas=20(?=
 =?UTF-8?q?D-GER-13..18)?=
MIME-Version: 1.0
Content-Type: text/plain; charset=UTF-8
Content-Transfer-Encoding: 8bit

A opção só aparece na entidade com `prompt_geral` no registry (D-GER-9): sem ele, `geral` sai
`false` do gerador e nada muda na tela.

- tipoDeConsulta: o tipo "5", primeiro do menu, ligado por `entity.geral`; o padrão segue o "1"
- citacoes: o que é citação quem diz é a lista de fontes da resposta, e não uma lista de palavras
  daqui; vale para qualquer coleção e tribunal, e aceita duas fontes num colchete
- secoes: "Resposta simplificada" e "Resposta completa" caem nas duas seções de sempre
- SystemMessage: a completa atrás de um botão (RespostaCompleta) e um copiar para cada versão, com
  as fontes que ela cita
- Fontes: a coluna do rótulo pela lista, e o título longo ao lado dele na tela larga
- SelectQuestionType: em tela baixa a lista ganha rolagem, em vez de sair por cima
---
 auli-frontend/src/api/chat.ts                 |   2 +-
 auli-frontend/src/contexto/entities.ts        |  30 +++
 auli-frontend/src/secoes/chat/Chat.test.tsx   |   7 +-
 auli-frontend/src/secoes/chat/Fontes.tsx      |  35 +++-
 auli-frontend/src/secoes/chat/Pensando.tsx    |   2 +-
 .../src/secoes/chat/RespostaCompleta.tsx      |  41 ++++
 .../src/secoes/chat/SelectQuestionType.tsx    |   3 +
 .../secoes/chat/SystemMessage.geral.test.tsx  | 110 +++++++++++
 .../src/secoes/chat/SystemMessage.tsx         | 183 ++++++++++++------
 .../secoes/chat/hooks/useQuestionType.test.ts |  20 +-
 .../src/secoes/chat/lib/citacoes.test.ts      |  60 ++++--
 auli-frontend/src/secoes/chat/lib/citacoes.ts |  62 +++---
 .../src/secoes/chat/lib/fontes.test.ts        |  21 +-
 auli-frontend/src/secoes/chat/lib/fontes.ts   |  16 ++
 .../src/secoes/chat/lib/secoes.test.ts        |  27 ++-
 auli-frontend/src/secoes/chat/lib/secoes.ts   |  23 ++-
 .../secoes/chat/lib/textoDosTipos.test.tsx    |  12 +-
 .../src/secoes/chat/lib/textoDosTipos.ts      |  13 ++
 .../src/secoes/chat/lib/tipoDeConsulta.ts     |  19 +-
 auli-frontend/src/secoes/chat/tipos.ts        |   2 +-
 auli-frontend/src/secoes/registro.test.ts     |   1 +
 scripts/tools/gen-frontend-entities.mjs       |   4 +
 22 files changed, 576 insertions(+), 117 deletions(-)
 create mode 100644 auli-frontend/src/secoes/chat/RespostaCompleta.tsx
 create mode 100644 auli-frontend/src/secoes/chat/SystemMessage.geral.test.tsx

diff --git a/auli-frontend/src/api/chat.ts b/auli-frontend/src/api/chat.ts
index a06b841..ff9ae32 100644
--- a/auli-frontend/src/api/chat.ts
+++ b/auli-frontend/src/api/chat.ts
@@ -42,7 +42,7 @@ interface RespostaDoServidor {
   /** UUID do registro de auditoria (D-LOG-2). **Ausente quando a gravação falhou** — o chat não
    *  falha por causa do log, só deixa de oferecer o ícone. */
   log_id?: string;
-  /** Fontes recuperadas (D-SF-10). Só vem em Serviços + FAQs; ausente nos demais tipos. */
+  /** Fontes recuperadas (D-SF-10). Só vem em Serviços + FAQs e na Geral; ausente nos demais tipos. */
   fontes?: Fonte[];
   /** A nota do usuário que responde à pergunta (D-USR-*). Com ela, `answer` é a resposta mista. */
   nota?: Nota;
diff --git a/auli-frontend/src/contexto/entities.ts b/auli-frontend/src/contexto/entities.ts
index 7200e10..006ea61 100644
--- a/auli-frontend/src/contexto/entities.ts
+++ b/auli-frontend/src/contexto/entities.ts
@@ -25,6 +25,9 @@ export interface Entity {
    *  nome à descrição, ao placeholder e aos exemplos do tipo "3" do chat (a aba e o seletor dizem
    *  só "Acórdãos"). Default do registry: o TARF do RS. */
   tribunal: { sigla: string; nome: string };
+  /** Se o chat oferece a consulta Geral (tipo "5"): a entidade tem `prompt_geral` no registry
+   *  (D-GER-9). Sem ele, o servidor não tem com que redigir a resposta. */
+  geral: boolean;
 }
 
 export const ENTITIES: Entity[] = [
@@ -35,6 +38,7 @@ export const ENTITIES: Entity[] = [
     state: "Rio Grande do Sul",
     collections: ["servicos", "faqs", "consultas", "conteudos", "acordaos", "legislacao"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+    geral: false,
   },
   {
     id: "sc",
@@ -43,6 +47,7 @@ export const ENTITIES: Entity[] = [
     state: "Santa Catarina",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "TAT", nome: "Tribunal Administrativo Tributário" },
+    geral: false,
   },
   {
     id: "pr",
@@ -51,6 +56,7 @@ export const ENTITIES: Entity[] = [
     state: "Paraná",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "CCRF", nome: "Conselho de Contribuintes e Recursos Fiscais" },
+    geral: false,
   },
   {
     id: "sp",
@@ -59,6 +65,7 @@ export const ENTITIES: Entity[] = [
     state: "São Paulo",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "TIT", nome: "Tribunal de Impostos e Taxas" },
+    geral: false,
   },
   {
     id: "mg",
@@ -67,6 +74,7 @@ export const ENTITIES: Entity[] = [
     state: "Minas Gerais",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "CCMG", nome: "Conselho de Contribuintes do Estado de Minas Gerais" },
+    geral: false,
   },
   {
     id: "pe",
@@ -75,6 +83,7 @@ export const ENTITIES: Entity[] = [
     state: "Pernambuco",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "TATE", nome: "Tribunal Administrativo Tributário do Estado de Pernambuco" },
+    geral: false,
   },
   {
     id: "ba",
@@ -83,6 +92,7 @@ export const ENTITIES: Entity[] = [
     state: "Bahia",
     collections: ["servicos", "faqs", "acordaos"],
     tribunal: { sigla: "CONSEF", nome: "Conselho de Fazenda Estadual da Bahia" },
+    geral: false,
   },
   {
     id: "rj",
@@ -91,6 +101,7 @@ export const ENTITIES: Entity[] = [
     state: "Rio de Janeiro",
     collections: ["servicos", "faqs", "consultas"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+    geral: false,
   },
   {
     id: "ce",
@@ -99,6 +110,7 @@ export const ENTITIES: Entity[] = [
     state: "Ceará",
     collections: ["servicos", "faqs"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+    geral: false,
   },
   {
     id: "ms",
@@ -107,6 +119,7 @@ export const ENTITIES: Entity[] = [
     state: "Mato Grosso do Sul",
     collections: ["servicos", "faqs", "acordaos"],
     tribunal: { sigla: "TAT", nome: "Tribunal Administrativo Tributário do Estado de Mato Grosso do Sul" },
+    geral: false,
   },
   {
     id: "mt",
@@ -115,6 +128,7 @@ export const ENTITIES: Entity[] = [
     state: "Mato Grosso",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "CCMT", nome: "Conselho de Contribuintes do Estado de Mato Grosso" },
+    geral: false,
   },
   {
     id: "go",
@@ -123,6 +137,7 @@ export const ENTITIES: Entity[] = [
     state: "Goiás",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "CAT", nome: "Conselho Administrativo Tributário do Estado de Goiás" },
+    geral: false,
   },
   {
     id: "pi",
@@ -131,6 +146,7 @@ export const ENTITIES: Entity[] = [
     state: "Piauí",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais do Estado do Piauí" },
+    geral: false,
   },
   {
     id: "am",
@@ -139,6 +155,7 @@ export const ENTITIES: Entity[] = [
     state: "Amazonas",
     collections: ["servicos", "faqs", "acordaos"],
     tribunal: { sigla: "CRF", nome: "Conselho de Recursos Fiscais do Amazonas" },
+    geral: false,
   },
   {
     id: "pa",
@@ -147,6 +164,7 @@ export const ENTITIES: Entity[] = [
     state: "Pará",
     collections: ["servicos", "faqs"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+    geral: false,
   },
   {
     id: "es",
@@ -155,6 +173,7 @@ export const ENTITIES: Entity[] = [
     state: "Espírito Santo",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "CERF", nome: "Conselho Estadual de Recursos Fiscais do Espírito Santo" },
+    geral: false,
   },
   {
     id: "ro",
@@ -163,6 +182,7 @@ export const ENTITIES: Entity[] = [
     state: "Rondônia",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "TATE", nome: "Tribunal Administrativo de Tributos Estaduais de Rondônia" },
+    geral: false,
   },
   {
     id: "to",
@@ -171,6 +191,7 @@ export const ENTITIES: Entity[] = [
     state: "Tocantins",
     collections: ["servicos"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+    geral: false,
   },
   {
     id: "ma",
@@ -179,6 +200,7 @@ export const ENTITIES: Entity[] = [
     state: "Maranhão",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais do Maranhão" },
+    geral: false,
   },
   {
     id: "ap",
@@ -187,6 +209,7 @@ export const ENTITIES: Entity[] = [
     state: "Amapá",
     collections: ["servicos", "acordaos"],
     tribunal: { sigla: "CERF", nome: "Conselho Estadual de Recursos Fiscais do Amapá" },
+    geral: false,
   },
   {
     id: "ac",
@@ -195,6 +218,7 @@ export const ENTITIES: Entity[] = [
     state: "Acre",
     collections: ["servicos", "faqs"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+    geral: false,
   },
   {
     id: "df",
@@ -203,6 +227,7 @@ export const ENTITIES: Entity[] = [
     state: "Distrito Federal",
     collections: ["servicos", "faqs", "consultas", "acordaos"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais do Distrito Federal" },
+    geral: false,
   },
   {
     id: "rn",
@@ -211,6 +236,7 @@ export const ENTITIES: Entity[] = [
     state: "Rio Grande do Norte",
     collections: ["servicos", "faqs"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+    geral: false,
   },
   {
     id: "pb",
@@ -219,6 +245,7 @@ export const ENTITIES: Entity[] = [
     state: "Paraíba",
     collections: ["servicos", "faqs", "acordaos"],
     tribunal: { sigla: "CRF", nome: "Conselho de Recursos Fiscais da Paraíba" },
+    geral: false,
   },
   {
     id: "al",
@@ -227,6 +254,7 @@ export const ENTITIES: Entity[] = [
     state: "Alagoas",
     collections: ["servicos", "consultas"],
     tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+    geral: false,
   },
   {
     id: "se",
@@ -235,6 +263,7 @@ export const ENTITIES: Entity[] = [
     state: "Sergipe",
     collections: ["servicos", "consultas", "acordaos"],
     tribunal: { sigla: "CONTRIB", nome: "Conselho de Contribuintes do Estado de Sergipe" },
+    geral: false,
   },
   {
     id: "rr",
@@ -243,6 +272,7 @@ export const ENTITIES: Entity[] = [
     state: "Roraima",
     collections: ["servicos", "consultas", "acordaos"],
     tribunal: { sigla: "CRF", nome: "Conselho de Recursos Fiscais do Estado de Roraima" },
+    geral: false,
   },
 ];
 
diff --git a/auli-frontend/src/secoes/chat/Chat.test.tsx b/auli-frontend/src/secoes/chat/Chat.test.tsx
index 024e4de..e2c76b4 100644
--- a/auli-frontend/src/secoes/chat/Chat.test.tsx
+++ b/auli-frontend/src/secoes/chat/Chat.test.tsx
@@ -17,9 +17,9 @@ vi.mock("axios", () => ({
 /** O Chat exige uma entidade: a da aba de estado em que ele estaria. */
 const RS = getEntity("rs")!;
 
-const montar = () =>
+const montar = (entity = RS) =>
   renderWithProvider(
-    <EntityProvider entity={RS}>
+    <EntityProvider entity={entity}>
       <Chat />
     </EntityProvider>,
   );
@@ -170,11 +170,12 @@ describe("o código do usuário na consulta (D-USR-13)", () => {
   it.each([
     ["1", "1234567890"],
     ["2", undefined],
+    ["5", undefined],
   ])("tipo %s manda o código %s: as notas só entram em Serviços + FAQs", async (tipo, codigo) => {
     vi.mocked(axios.post).mockClear();
     localStorage.setItem("auli.questionType", tipo);
     act(() => guardarCodigo("1234567890"));
-    montar();
+    montar({ ...RS, geral: true });
     fireEvent.change(screen.getByLabelText("Sua pergunta"), {
       target: { value: "Qual o prazo para pagar o ICMS da empresa?" },
     });
diff --git a/auli-frontend/src/secoes/chat/Fontes.tsx b/auli-frontend/src/secoes/chat/Fontes.tsx
index 783179c..c71533f 100644
--- a/auli-frontend/src/secoes/chat/Fontes.tsx
+++ b/auli-frontend/src/secoes/chat/Fontes.tsx
@@ -25,13 +25,28 @@ interface FontesProps {
   destaque?: string | null;
 }
 
-const Item = ({ f, idBase, ativo }: { f: Fonte; idBase: string; ativo: boolean }) => {
+/** A coluna dos rótulos, pelo mais longo da lista: "Serviço 5" pede bem menos que "Acórdão TARF 3". */
+const larguraDoRotulo = (fontes: Fonte[]) => `${Math.max(...fontes.map((f) => f.rotulo.length))}ch`;
+
+const Item = ({
+  f,
+  idBase,
+  ativo,
+  largura,
+}: {
+  f: Fonte;
+  idBase: string;
+  ativo: boolean;
+  largura: string;
+}) => {
   const descartada = f.triagem === "descarta";
   return (
     <Flex
       id={`${idBase}-${ancora(f.rotulo)}`}
-      align="center"
-      wrap="wrap"
+      // Na tela larga, o título longo quebra AO LADO do rótulo, e não embaixo dele; na estreita, os
+      // dois empilham.
+      align="baseline"
+      wrap={{ base: "wrap", md: "nowrap" }}
       columnGap={2.5}
       rowGap={0.5}
       px={2}
@@ -45,7 +60,7 @@ const Item = ({ f, idBase, ativo }: { f: Fonte; idBase: string; ativo: boolean }
       <Text
         as="span"
         flex="none"
-        minW="64px"
+        minW={largura}
         fontSize="12px"
         fontWeight="700"
         color={ativo ? "accent.strong" : "inherit"}
@@ -73,6 +88,7 @@ const Item = ({ f, idBase, ativo }: { f: Fonte; idBase: string; ativo: boolean }
           as="span"
           fontSize="12px"
           fontWeight="600"
+          flex="none"
           px={1.5}
           lineHeight="20px"
           borderRadius="6px"
@@ -132,8 +148,8 @@ const Alternar = ({
 );
 
 /**
- * As fontes da resposta de Serviços + FAQs, em três grupos (D-UI-8; antes era uma lista única
- * recolhida, D-SF-10).
+ * As fontes da resposta de Serviços + FAQs e da Geral, em três grupos (D-UI-8; antes era uma lista
+ * única recolhida, D-SF-10).
  *
  * As **citadas** ficam sempre à vista: são poucas e são o que sustenta o texto. As **consideradas**
  * — inclusive as `condicional`, a alternativa que o texto às vezes omite — abrem por padrão só
@@ -142,6 +158,7 @@ const Alternar = ({
  */
 export const Fontes = ({ fontes, citados, idBase, destaque = null }: FontesProps) => {
   const g = agruparFontes(fontes, citados);
+  const comum = { idBase, largura: larguraDoRotulo(fontes) };
   const [consideradasAbertas, setConsideradasAbertas] = useState(g.citadas.length === 0);
   const [descartadasAbertas, setDescartadasAbertas] = useState(false);
 
@@ -170,7 +187,7 @@ export const Fontes = ({ fontes, citados, idBase, destaque = null }: FontesProps
       {g.citadas.length > 0 && (
         <Grupo titulo="Citadas na resposta">
           {g.citadas.map((f) => (
-            <Item key={f.rotulo} f={f} idBase={idBase} ativo={destaque === f.rotulo} />
+            <Item key={f.rotulo} f={f} {...comum} ativo={destaque === f.rotulo} />
           ))}
         </Grupo>
       )}
@@ -179,7 +196,7 @@ export const Fontes = ({ fontes, citados, idBase, destaque = null }: FontesProps
         (consideradasAbertas ? (
           <Grupo titulo="Também consideradas">
             {g.consideradas.map((f) => (
-              <Item key={f.rotulo} f={f} idBase={idBase} ativo={destaque === f.rotulo} />
+              <Item key={f.rotulo} f={f} {...comum} ativo={destaque === f.rotulo} />
             ))}
           </Grupo>
         ) : (
@@ -198,7 +215,7 @@ export const Fontes = ({ fontes, citados, idBase, destaque = null }: FontesProps
           {descartadasAbertas && (
             <Flex direction="column" gap={1} mt={1}>
               {g.descartadas.map((f) => (
-                <Item key={f.rotulo} f={f} idBase={idBase} ativo={destaque === f.rotulo} />
+                <Item key={f.rotulo} f={f} {...comum} ativo={destaque === f.rotulo} />
               ))}
             </Flex>
           )}
diff --git a/auli-frontend/src/secoes/chat/Pensando.tsx b/auli-frontend/src/secoes/chat/Pensando.tsx
index 4a44843..228f2f0 100644
--- a/auli-frontend/src/secoes/chat/Pensando.tsx
+++ b/auli-frontend/src/secoes/chat/Pensando.tsx
@@ -8,7 +8,7 @@ import { useEffect, useState } from "react";
  * como app travado.
  *
  * As etapas são **por tempo decorrido, não progresso real** — o servidor não informa a fase. Por
- * isso as frases valem para os quatro tipos de consulta (nem todos têm triagem) e nenhuma promete
+ * isso as frases valem para todos os tipos de consulta (nem todos têm triagem) e nenhuma promete
  * prazo. Os limites seguem o que se mediu no `rs` com `medium`: triagem ~5 s, total
  * 7–9 s.
  *
diff --git a/auli-frontend/src/secoes/chat/RespostaCompleta.tsx b/auli-frontend/src/secoes/chat/RespostaCompleta.tsx
new file mode 100644
index 0000000..65ffffe
--- /dev/null
+++ b/auli-frontend/src/secoes/chat/RespostaCompleta.tsx
@@ -0,0 +1,41 @@
+import { Box, chakra } from "@chakra-ui/react";
+import { useState } from "react";
+import type { ReactNode } from "react";
+import { MdChevronRight, MdExpandMore } from "react-icons/md";
+
+/**
+ * A segunda resposta da consulta Geral, fechada até alguém pedir (D-GER-15). A simplificada, logo
+ * acima, responde sozinha; a completa pode passar de 900 palavras, e aberta empurraria as fontes para
+ * longe da vista.
+ */
+export const RespostaCompleta = ({ children }: { children: ReactNode }) => {
+  const [aberta, setAberta] = useState(false);
+  return (
+    <Box as="section" aria-label="Resposta completa">
+      <chakra.button
+        type="button"
+        aria-expanded={aberta}
+        onClick={() => setAberta((v) => !v)}
+        display="flex"
+        alignItems="center"
+        gap={1}
+        minH="40px"
+        pl={2.5}
+        pr={3.5}
+        mb={aberta ? 3 : 0}
+        border="1px solid"
+        borderColor="border"
+        borderRadius="10px"
+        color="accent"
+        fontSize="15px"
+        fontWeight="600"
+        cursor="pointer"
+        _hover={{ bg: "bg.overlay" }}
+      >
+        {aberta ? <MdExpandMore size={20} /> : <MdChevronRight size={20} />}
+        {aberta ? "Recolher resposta completa" : "Ver resposta completa"}
+      </chakra.button>
+      {aberta && children}
+    </Box>
+  );
+};
diff --git a/auli-frontend/src/secoes/chat/SelectQuestionType.tsx b/auli-frontend/src/secoes/chat/SelectQuestionType.tsx
index fffae46..d068807 100644
--- a/auli-frontend/src/secoes/chat/SelectQuestionType.tsx
+++ b/auli-frontend/src/secoes/chat/SelectQuestionType.tsx
@@ -88,6 +88,9 @@ export const SelectQuestionType = ({
           bottom="calc(100% + 10px)"
           left={0}
           w="min(340px, calc(100vw - 32px))"
+          // Tela baixa (celular deitado): a lista abre para cima e a primeira opção sairia da tela.
+          maxH="calc(100dvh - 160px)"
+          overflowY="auto"
           p={1.5}
           bg="bg.canvas"
           border="1px solid"
diff --git a/auli-frontend/src/secoes/chat/SystemMessage.geral.test.tsx b/auli-frontend/src/secoes/chat/SystemMessage.geral.test.tsx
new file mode 100644
index 0000000..17c95b2
--- /dev/null
+++ b/auli-frontend/src/secoes/chat/SystemMessage.geral.test.tsx
@@ -0,0 +1,110 @@
+// @vitest-environment jsdom
+import { beforeEach, describe, expect, it, vi } from "vitest";
+import { fireEvent, screen } from "@testing-library/react";
+import { renderWithProvider } from "../../test/render";
+import { SystemMessage } from "./SystemMessage";
+import type { Fonte } from "../../api/chat";
+
+/** A resposta da consulta Geral (tipo "5"): duas versões num texto só, e fontes de cinco coleções. */
+const fontes: Fonte[] = [
+  { rotulo: "Legislação 1", titulo: "RICMS, Livro I · Art. 4º, § 2º", link: "https://l/1" },
+  { rotulo: "Parecer 6", titulo: "PARECER Nº 25091", link: "https://p/6" },
+  { rotulo: "Acórdão TARF 1", titulo: "153/25", link: "https://a/1" },
+];
+const resposta = [
+  "**Resposta simplificada**",
+  "Não incide ICMS [Legislação 1].",
+  "",
+  "**Resposta completa**",
+  "**Como a Receita interpreta**",
+  "A opção vale para todo o país [Parecer 6].",
+].join("\n");
+
+const copiado = vi.fn(() => Promise.resolve());
+beforeEach(() => {
+  copiado.mockClear();
+  vi.stubGlobal("navigator", { ...navigator, clipboard: { writeText: copiado } });
+});
+
+const montar = (messageText: string, tipo: "1" | "5" = "5") =>
+  renderWithProvider(
+    <SystemMessage id="m" messageText={messageText} tipo={tipo} fontes={fontes} />,
+  );
+
+describe("resposta da consulta Geral", () => {
+  it("a simplificada à vista, a completa atrás do botão", () => {
+    montar(resposta);
+    expect(screen.getByRole("region", { name: "Resposta simplificada" })).toHaveTextContent(
+      "Não incide ICMS",
+    );
+    expect(screen.queryByText(/A opção vale para todo o país/)).toBeNull();
+    const botao = screen.getByRole("button", { name: "Ver resposta completa" });
+    expect(botao).toHaveAttribute("aria-expanded", "false");
+    fireEvent.click(botao);
+    expect(screen.getByText(/A opção vale para todo o país/)).toBeInTheDocument();
+    expect(botao).toHaveAttribute("aria-expanded", "true");
+    expect(botao).toHaveTextContent("Recolher resposta completa");
+  });
+
+  it("o título de um bloco da completa não cola no texto de baixo", () => {
+    montar(resposta);
+    fireEvent.click(screen.getByRole("button", { name: "Ver resposta completa" }));
+    expect(screen.getByText("Como a Receita interpreta").closest("p")!.textContent).toBe(
+      "Como a Receita interpreta",
+    );
+  });
+
+  it("citação de qualquer uma das fontes vira selo, e a citada só na completa já aparece na lista", () => {
+    montar(resposta);
+    expect(
+      screen.getByRole("button", {
+        name: "Legislação 1: RICMS, Livro I · Art. 4º, § 2º. Ver nas fontes",
+      }),
+    ).toBeInTheDocument();
+    expect(screen.getByText("PARECER Nº 25091").closest("a")).toHaveAttribute(
+      "href",
+      "https://p/6",
+    );
+    expect(screen.getByRole("button", { name: "1 também considerada" })).toBeInTheDocument();
+  });
+
+  it("cada botão copia a sua versão, com as fontes que ELA cita", () => {
+    montar(resposta);
+    fireEvent.click(screen.getByRole("button", { name: /^Copiar a resposta simplificada/ }));
+    expect(copiado).toHaveBeenLastCalledWith(
+      "Não incide ICMS [Legislação 1].\n\nFontes citadas:\n" +
+        "- Legislação 1: RICMS, Livro I · Art. 4º, § 2º — https://l/1",
+    );
+    fireEvent.click(screen.getByRole("button", { name: /^Copiar a resposta completa/ }));
+    expect(copiado).toHaveBeenLastCalledWith(
+      "**Como a Receita interpreta**\nA opção vale para todo o país [Parecer 6].\n\n" +
+        "Fontes citadas:\n- Parecer 6: PARECER Nº 25091 — https://p/6",
+    );
+  });
+
+  it("só com a simplificada (nada nas fontes): sem botão da completa e um copiar só", () => {
+    montar("**Resposta simplificada**\nNão há resposta nas fontes disponíveis.");
+    expect(screen.queryByRole("button", { name: /resposta completa/ })).toBeNull();
+    expect(screen.getAllByRole("button", { name: /^Copiar/ })).toHaveLength(1);
+  });
+
+  it("só com a completa: ela aparece aberta, sem nada escondido", () => {
+    montar("**Resposta completa**\nA opção vale para todo o país [Parecer 6].");
+    expect(screen.getByRole("region", { name: "Resposta completa" })).toHaveTextContent(
+      "A opção vale para todo o país",
+    );
+  });
+
+  it("o aviso de demora do servidor sai como texto, com a lista de fontes aberta", () => {
+    montar("A redação demorou mais que o esperado. As fontes encontradas estão na lista abaixo.");
+    expect(screen.getByText(/A redação demorou/)).toBeInTheDocument();
+    expect(screen.getByText("PARECER Nº 25091")).toBeInTheDocument();
+  });
+
+  it("nos outros tipos nada muda: Resumo e Detalhes à vista, um copiar só", () => {
+    montar("**Resumo**\nUse a GA.\n\n**Detalhes**\n- item", "1");
+    expect(screen.getByRole("region", { name: "Resumo" })).toBeInTheDocument();
+    expect(screen.getByRole("region", { name: "Detalhes" })).toHaveTextContent("item");
+    expect(screen.getAllByRole("button", { name: /^Copiar/ })).toHaveLength(1);
+  });
+});
diff --git a/auli-frontend/src/secoes/chat/SystemMessage.tsx b/auli-frontend/src/secoes/chat/SystemMessage.tsx
index 1df5b1e..ca3d4bf 100644
--- a/auli-frontend/src/secoes/chat/SystemMessage.tsx
+++ b/auli-frontend/src/secoes/chat/SystemMessage.tsx
@@ -15,7 +15,9 @@ import {
 import { LogModal } from "./LogModal";
 import { Fontes } from "./Fontes";
 import { CitacaoSelo } from "./CitacaoSelo";
-import { dividirSecoes } from "./lib/secoes";
+import { RespostaCompleta } from "./RespostaCompleta";
+import { dividirSecoes, soltarTitulos } from "./lib/secoes";
+import { comFontesCitadas } from "./lib/fontes";
 import { ancora, marcarCitacoes, rotuloDoHref, rotulosCitados } from "./lib/citacoes";
 import { useTipos } from "./lib/textoDosTipos";
 import type { QuestionType } from "./lib/tipoDeConsulta";
@@ -61,6 +63,41 @@ const Secao = ({ rotulo, children }: { rotulo: string; children: ReactNode }) =>
   </Box>
 );
 
+/** Um botão do pé da resposta: o log e os de copiar. */
+const Acao = ({
+  dica,
+  rotulo,
+  icone,
+  onClick,
+  children,
+}: {
+  dica: string;
+  rotulo: string;
+  icone: ReactNode;
+  onClick: () => void;
+  children: ReactNode;
+}) => (
+  <Tooltip content={dica}>
+    <Button
+      borderRadius="8px"
+      aria-label={rotulo}
+      size="xs"
+      h="32px"
+      px={2.5}
+      gap={1.5}
+      fontSize="13px"
+      fontWeight="normal"
+      color="fg.muted"
+      bg="transparent"
+      _hover={{ bg: "bg.overlay" }}
+      onClick={onClick}
+    >
+      {icone}
+      {children}
+    </Button>
+  </Tooltip>
+);
+
 export const SystemMessage = ({
   id,
   messageText,
@@ -78,14 +115,12 @@ export const SystemMessage = ({
   const comFontes = natureza === "resposta" && !!fontes && fontes.length > 0;
 
   // Citações só viram selos quando há lista de fontes para onde levar (D-UI-7).
-  const texto = useMemo(
-    () => (comFontes ? marcarCitacoes(messageText) : messageText),
-    [comFontes, messageText],
-  );
-  const citados = useMemo(
-    () => (comFontes ? rotulosCitados(messageText) : new Set<string>()),
-    [comFontes, messageText],
+  const rotulos = useMemo(
+    () => (comFontes ? fontes!.map((f) => f.rotulo) : []),
+    [comFontes, fontes],
   );
+  const texto = useMemo(() => marcarCitacoes(messageText, rotulos), [messageText, rotulos]);
+  const citados = useMemo(() => rotulosCitados(messageText, rotulos), [messageText, rotulos]);
   const secoes = useMemo(() => dividirSecoes(texto), [texto]);
   const titulos = useMemo(() => new Map((fontes ?? []).map((f) => [f.rotulo, f.titulo])), [fontes]);
 
@@ -108,8 +143,8 @@ export const SystemMessage = ({
     () => ({
       ...compactMarkdownComponents,
       a: ({ href, children }) => {
-        const rotulo = rotuloDoHref(href);
-        if (rotulo && comFontes) {
+        const rotulo = rotuloDoHref(href, rotulos);
+        if (rotulo) {
           return (
             <CitacaoSelo
               rotulo={rotulo}
@@ -121,7 +156,7 @@ export const SystemMessage = ({
         return <MarkdownLink href={href}>{children}</MarkdownLink>;
       },
     }),
-    [comFontes, titulos, citar],
+    [rotulos, titulos, citar],
   );
 
   // O erro (tempo esgotado, servidor fora, limite) é um balão simples: não há o que copiar nem
@@ -144,6 +179,22 @@ export const SystemMessage = ({
     );
   }
 
+  // A Geral responde em duas versões. Se o modelo escreveu uma só, o cartão é o de sempre.
+  const geral = tipo === "5";
+  const duasRespostas = geral && !!secoes.resumo && !!secoes.detalhes;
+  const nomeDoResumo = geral ? "Resposta simplificada" : "Resumo";
+  const detalhes = secoes.detalhes !== null && (
+    <Markdown components={components}>
+      {geral ? soltarTitulos(secoes.detalhes) : secoes.detalhes}
+    </Markdown>
+  );
+  // Do texto CRU, e não de `secoes`, que já traz as citações trocadas por links.
+  const copiarVersao = (secao: "resumo" | "detalhes", aviso: string) =>
+    utilsCopyTextToClipboard(
+      comFontesCitadas(dividirSecoes(messageText)[secao] ?? "", fontes ?? []),
+      aviso,
+    );
+
   return (
     <Flex id={idBase} px={3} py={2} w="100%" scrollMarginTop="72px">
       <Flex
@@ -193,7 +244,7 @@ export const SystemMessage = ({
         {secoes.resumo !== null && (
           <Box
             as="section"
-            aria-label="Resumo"
+            aria-label={nomeDoResumo}
             bg="bg.resumo"
             borderRadius="12px"
             px={{ base: 3.5, md: 4.5 }}
@@ -205,72 +256,90 @@ export const SystemMessage = ({
               fontWeight="700"
               letterSpacing="0.08em"
               color="accent.strong"
+              textTransform="uppercase"
               mb={1}
             >
-              RESUMO
+              {nomeDoResumo}
             </Text>
             <Markdown components={components}>{secoes.resumo}</Markdown>
           </Box>
         )}
 
-        {secoes.detalhes !== null && (
-          <Secao rotulo="Detalhes">
-            <Markdown components={components}>{secoes.detalhes}</Markdown>
-          </Secao>
-        )}
+        {detalhes &&
+          (duasRespostas ? (
+            <RespostaCompleta>{detalhes}</RespostaCompleta>
+          ) : (
+            <Secao rotulo={geral ? "Resposta completa" : "Detalhes"}>{detalhes}</Secao>
+          ))}
 
         {comFontes && (
           <Fontes fontes={fontes!} citados={citados} idBase={idBase} destaque={destaque} />
         )}
 
-        <Flex justify="flex-end" gap={1} pt={2} borderTop="1px solid" borderColor="border">
+        <Flex
+          justify="flex-end"
+          wrap="wrap"
+          gap={1}
+          pt={2}
+          borderTop="1px solid"
+          borderColor="border"
+        >
           {/* Só existe quando o backend devolveu `log_id` — sem registro gravado não há o que
               abrir, e o botão some em vez de levar a um 404. */}
           {logId && (
-            <Tooltip content="Ver o log desta resposta">
-              <Button
-                borderRadius="8px"
-                aria-label="Ver o log de auditoria desta resposta"
-                size="xs"
-                h="32px"
-                px={2.5}
-                gap={1.5}
-                fontSize="13px"
-                fontWeight="normal"
-                color="fg.muted"
-                bg="transparent"
-                _hover={{ bg: "bg.overlay" }}
-                onClick={() => setLogAberto(true)}
-              >
-                <MdReceiptLong size={16} color="var(--chakra-colors-fg-muted)" />
-                Log da consulta
-              </Button>
-            </Tooltip>
+            <Acao
+              dica="Ver o log desta resposta"
+              rotulo="Ver o log de auditoria desta resposta"
+              icone={<MdReceiptLong size={16} color="var(--chakra-colors-fg-muted)" />}
+              onClick={() => setLogAberto(true)}
+            >
+              Log da consulta
+            </Acao>
           )}
-          <Tooltip content="Copiar resposta">
-            <Button
-              borderRadius="8px"
-              aria-label="Copiar resposta para a área de transferência"
-              size="xs"
-              h="32px"
-              px={2.5}
-              gap={1.5}
-              fontSize="13px"
-              fontWeight="normal"
-              color="fg.muted"
-              bg="transparent"
-              _hover={{ bg: "bg.overlay" }}
-              onClick={() => {
+          {duasRespostas ? (
+            <>
+              <Acao
+                dica="Copiar a resposta simplificada, com as fontes citadas"
+                rotulo="Copiar a resposta simplificada para a área de transferência"
+                icone={<MdCopyAll size={16} color="var(--chakra-colors-fg-muted)" />}
+                onClick={() =>
+                  copiarVersao(
+                    "resumo",
+                    "A resposta simplificada foi copiada para a área de transferência",
+                  )
+                }
+              >
+                Copiar simplificada
+              </Acao>
+              <Acao
+                dica="Copiar a resposta completa, com as fontes citadas"
+                rotulo="Copiar a resposta completa para a área de transferência"
+                icone={<MdCopyAll size={16} color="var(--chakra-colors-fg-muted)" />}
+                onClick={() =>
+                  copiarVersao(
+                    "detalhes",
+                    "A resposta completa foi copiada para a área de transferência",
+                  )
+                }
+              >
+                Copiar completa
+              </Acao>
+            </>
+          ) : (
+            <Acao
+              dica="Copiar resposta"
+              rotulo="Copiar resposta para a área de transferência"
+              icone={<MdCopyAll size={16} color="var(--chakra-colors-fg-muted)" />}
+              onClick={() =>
                 utilsCopyTextToClipboard(
                   messageText,
                   "A resposta foi copiada para a área de transferência",
-                );
-              }}
+                )
+              }
             >
-              <MdCopyAll size={16} color="var(--chakra-colors-fg-muted)" />
               Copiar resposta
-            </Button>
-          </Tooltip>
+            </Acao>
+          )}
         </Flex>
       </Flex>
 
diff --git a/auli-frontend/src/secoes/chat/hooks/useQuestionType.test.ts b/auli-frontend/src/secoes/chat/hooks/useQuestionType.test.ts
index 94498eb..6ebf459 100644
--- a/auli-frontend/src/secoes/chat/hooks/useQuestionType.test.ts
+++ b/auli-frontend/src/secoes/chat/hooks/useQuestionType.test.ts
@@ -8,13 +8,14 @@ import type { Entity } from "../../../contexto/entities";
 const STORAGE_KEY = "auli.questionType";
 
 /** Entidade sintética: as coleções são o que importa aqui, o resto é preenchimento. */
-const entidade = (collections: Entity["collections"]): Entity => ({
+const entidade = (collections: Entity["collections"], geral = false): Entity => ({
   id: "xx",
   name: "SEFAZ-XX",
   uf: "XX",
   state: "Estado",
   collections,
   tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+  geral,
 });
 
 /** O acervo completo de hoje — o do RS, única entidade com TARF e com legislação. */
@@ -37,6 +38,15 @@ describe("tiposDisponiveis", () => {
     expect(tiposDisponiveis(entidade(["servicos", "legislacao"]))).toEqual(["1", "4"]);
   });
 
+  it("a Geral vem primeiro, e só onde o registry a liga — ter as cinco coleções não basta", () => {
+    expect(tiposDisponiveis(entidade(["servicos", "faqs", "consultas"], true))).toEqual([
+      "5",
+      "1",
+      "2",
+    ]);
+    expect(tiposDisponiveis(COMPLETA)).not.toContain("5");
+  });
+
   it("o tipo padrão existe mesmo sem coleção nenhuma", () => {
     // Serviços+FAQs tolera coleção ausente (a parte que falta sai vazia do contexto), então ele
     // nunca some — some o SELETOR, quando sobra uma opção só.
@@ -77,6 +87,14 @@ describe("useQuestionType", () => {
     expect(localStorage.getItem(STORAGE_KEY)).toBe("4");
   });
 
+  it("a Geral é aceita onde está ligada, e o padrão continua sendo Serviços + FAQs", () => {
+    const { result } = renderHook(() => useQuestionType(entidade(["servicos"], true)));
+    expect(result.current.questionType).toBe("1");
+    act(() => result.current.updateQuestionType("5"));
+    expect(result.current.questionType).toBe("5");
+    expect(localStorage.getItem(STORAGE_KEY)).toBe("5");
+  });
+
   it("a legislação é recusada onde a entidade não a tem", () => {
     // Hoje é o caso das outras 26: a coleção existe no código e não no acervo delas.
     const { result } = renderHook(() => useQuestionType(entidade(["servicos", "faqs"])));
diff --git a/auli-frontend/src/secoes/chat/lib/citacoes.test.ts b/auli-frontend/src/secoes/chat/lib/citacoes.test.ts
index 06c271c..48da1e1 100644
--- a/auli-frontend/src/secoes/chat/lib/citacoes.test.ts
+++ b/auli-frontend/src/secoes/chat/lib/citacoes.test.ts
@@ -1,28 +1,66 @@
 import { describe, it, expect } from "vitest";
 import { ancora, marcarCitacoes, rotuloDoHref, rotulosCitados } from "./citacoes";
 
+const FONTES = [
+  "Legislação 1",
+  "Legislação 2",
+  "Parecer 6",
+  "Acórdão TARF 1",
+  "Serviço 1",
+  "Serviço 2",
+  "FAQ 4",
+];
+
 describe("citações", () => {
-  it("vira link para a âncora da fonte, com rótulo canônico", () => {
-    expect(marcarCitacoes("Use a GA [Serviço 1] e veja [FAQ 4].")).toBe(
+  it("vira link para a âncora da fonte, com o rótulo da lista", () => {
+    expect(marcarCitacoes("Use a GA [Serviço 1] e veja [FAQ 4].", FONTES)).toBe(
       "Use a GA [Serviço 1](#fonte-servico-1) e veja [FAQ 4](#fonte-faq-4).",
     );
-    expect(marcarCitacoes("[Servico 2]")).toBe("[Serviço 2](#fonte-servico-2)");
+    expect(marcarCitacoes("[Servico 2]", FONTES)).toBe("[Serviço 2](#fonte-servico-2)");
+  });
+
+  it("vale para o rótulo de qualquer fonte, o tribunal incluído", () => {
+    expect(marcarCitacoes("[Parecer 6] [Acórdão TARF 1]", FONTES)).toBe(
+      "[Parecer 6](#fonte-parecer-6) [Acórdão TARF 1](#fonte-acordao-tarf-1)",
+    );
+    expect(marcarCitacoes("[Acórdão TAT 3]", ["Acórdão TAT 3"])).toBe(
+      "[Acórdão TAT 3](#fonte-acordao-tat-3)",
+    );
+  });
+
+  it("aceita o espaço estreito e o caractere invisível que o modelo às vezes escreve", () => {
+    expect(marcarCitacoes("[Legislação\u202f1]", FONTES)).toBe(
+      "[Legislação 1](#fonte-legislacao-1)",
+    );
+    expect(marcarCitacoes("[\u200bFAQ\u202f4]", FONTES)).toBe("[FAQ 4](#fonte-faq-4)");
+  });
+
+  it("várias fontes num colchete só viram um link cada", () => {
+    const links = "[Serviço 2](#fonte-servico-2) [FAQ 4](#fonte-faq-4)";
+    expect(marcarCitacoes("[Serviço 2, FAQ 4]", FONTES)).toBe(links);
+    expect(marcarCitacoes("[Serviço 2 e FAQ 4]", FONTES)).toBe(links);
   });
 
-  it("não mexe em link que o modelo já escreveu nem em outros colchetes", () => {
-    const md = "[Serviço 1](https://portal/x) e [nota]";
-    expect(marcarCitacoes(md)).toBe(md);
+  it("não mexe em link que o modelo já escreveu nem em colchete que não é fonte", () => {
+    const md = "[Serviço 1](https://portal/x), [nota], [CPF 1], [Serviço 9] e [Serviço 2, nota]";
+    expect(marcarCitacoes(md, FONTES)).toBe(md);
   });
 
   it("âncora e href fazem o caminho de ida e volta", () => {
     expect(ancora("Serviço 12")).toBe("fonte-servico-12");
-    expect(rotuloDoHref("#fonte-servico-12")).toBe("Serviço 12");
-    expect(rotuloDoHref("#fonte-faq-3")).toBe("FAQ 3");
-    expect(rotuloDoHref("https://portal")).toBeNull();
-    expect(rotuloDoHref(undefined)).toBeNull();
+    expect(rotuloDoHref("#fonte-acordao-tarf-1", FONTES)).toBe("Acórdão TARF 1");
+    expect(rotuloDoHref("#fonte-faq-9", FONTES)).toBeNull();
+    expect(rotuloDoHref("https://portal", FONTES)).toBeNull();
+    expect(rotuloDoHref(undefined, FONTES)).toBeNull();
   });
 
   it("lista os rótulos citados, sem repetição", () => {
-    expect([...rotulosCitados("[Serviço 1] [FAQ 2] [Serviço 1]")]).toEqual(["Serviço 1", "FAQ 2"]);
+    const md = "[Serviço 1] [FAQ 4] [Serviço 1] [CPF 1] [Legislação 1, Legislação 2]";
+    expect([...rotulosCitados(md, FONTES)]).toEqual([
+      "Serviço 1",
+      "FAQ 4",
+      "Legislação 1",
+      "Legislação 2",
+    ]);
   });
 });
diff --git a/auli-frontend/src/secoes/chat/lib/citacoes.ts b/auli-frontend/src/secoes/chat/lib/citacoes.ts
index 899cf04..7f5fa7b 100644
--- a/auli-frontend/src/secoes/chat/lib/citacoes.ts
+++ b/auli-frontend/src/secoes/chat/lib/citacoes.ts
@@ -1,47 +1,65 @@
 import { DIACRITICOS } from "../../../lib/textSearch";
 
 /**
- * Citações por afirmação (`[Serviço 2]`, `[FAQ 4]` — D-SF-7) viram selos clicáveis (D-UI-7).
+ * Citações por afirmação (`[Serviço 2]`, `[Parecer 6]`, `[Acórdão TARF 1]` — D-SF-7, D-GER-10) viram
+ * selos clicáveis (D-UI-7).
  *
  * O texto do modelo é markdown; a citação crua é um "link de referência" sem definição, que o
  * react-markdown desenha como texto com colchetes. Aqui ela vira um link de verdade para uma âncora
- * `#fonte-servico-2`, e o `SystemMessage` troca esse link pelo selo. Só os rótulos de serviços e
- * FAQs: são os únicos que o prompt pede e os únicos que a lista de fontes (D-SF-10) tem.
+ * `#fonte-servico-2`, e o `SystemMessage` troca esse link pelo selo.
+ *
+ * O que é citação quem diz é a LISTA DE FONTES da própria resposta (D-GER-14), e não uma lista de
+ * palavras daqui: o rótulo muda com a entidade ("Acórdão TARF" no RS, "Acórdão TAT" em SC), e
+ * colchete que não é fonte (`[CPF 1]`, `[nota]`) fica como está.
  */
-const CITACAO = /\[(Servi[çc]o|FAQ)\s+(\d+)\](?!\()/gi;
-const PREFIXO = "#fonte-";
+const ENTRE_COLCHETES = /\[([^\][()]{3,120})\](?!\()/g;
+
+/** A forma de comparar rótulos, que é também a da âncora: sem acento, sem caixa e com hífen no lugar
+ *  de qualquer espaço. O modelo escreve "Servico 2", e às vezes um espaço estreito (U+202F) ou um
+ *  caractere invisível (U+200B) — os mesmos do `protegerMarcas`. */
+const chave = (rotulo: string) =>
+  rotulo
+    .normalize("NFD")
+    .replace(DIACRITICOS, "")
+    .replace(/\u200b/g, "")
+    .toLowerCase()
+    .trim()
+    .replace(/\s+/g, "-");
+
+const porChave = (rotulos: string[]) => new Map(rotulos.map((r) => [chave(r), r]));
 
-/** "Servico 2" / "faq 4" → o rótulo canônico da lista de fontes: "Serviço 2", "FAQ 4". */
-function canonico(tipo: string, n: string): string {
-  return `${/^faq$/i.test(tipo) ? "FAQ" : "Serviço"} ${Number(n)}`;
+/** Os rótulos de um colchete, na grafia da lista: um só, ou vários (`[Serviço 2, FAQ 4]`). `null` se
+ *  algum deles não é fonte desta resposta. */
+function rotulosDe(miolo: string, fontes: Map<string, string>): string[] | null {
+  const achados = miolo.split(/\s*[,;]\s*|\s+e\s+/).map((parte) => fontes.get(chave(parte)));
+  return achados.every((r) => r !== undefined) ? achados : null;
 }
 
 /** "Serviço 2" → "fonte-servico-2" (sem acento nem espaço: vale como id de elemento e como URL). */
 export function ancora(rotulo: string): string {
-  return (
-    "fonte-" + rotulo.normalize("NFD").replace(DIACRITICOS, "").toLowerCase().replace(/\s+/g, "-")
-  );
+  return "fonte-" + chave(rotulo);
 }
 
 /** O inverso de `ancora`, a partir do href do link: "#fonte-servico-2" → "Serviço 2". */
-export function rotuloDoHref(href: string | undefined): string | null {
-  if (!href?.startsWith(PREFIXO)) return null;
-  const m = /^#fonte-(servico|faq)-(\d+)$/.exec(href);
-  return m ? canonico(m[1], m[2]) : null;
+export function rotuloDoHref(href: string | undefined, rotulos: string[]): string | null {
+  return rotulos.find((r) => `#${ancora(r)}` === href) ?? null;
 }
 
 /** Troca cada citação por um link para a âncora da fonte. Citação já seguida de `(` é link do
  *  próprio modelo e fica como está. */
-export function marcarCitacoes(md: string): string {
-  return md.replace(CITACAO, (_, tipo: string, n: string) => {
-    const rotulo = canonico(tipo, n);
-    return `[${rotulo}](#${ancora(rotulo)})`;
+export function marcarCitacoes(md: string, rotulos: string[]): string {
+  const fontes = porChave(rotulos);
+  return md.replace(ENTRE_COLCHETES, (inteiro, miolo: string) => {
+    const achados = rotulosDe(miolo, fontes);
+    return achados ? achados.map((r) => `[${r}](#${ancora(r)})`).join(" ") : inteiro;
   });
 }
 
-/** Os rótulos citados no texto, canônicos. */
-export function rotulosCitados(md: string): Set<string> {
+/** Os rótulos citados no texto, na grafia da lista. */
+export function rotulosCitados(md: string, rotulos: string[]): Set<string> {
+  const fontes = porChave(rotulos);
   const vistos = new Set<string>();
-  for (const m of md.matchAll(CITACAO)) vistos.add(canonico(m[1], m[2]));
+  for (const m of md.matchAll(ENTRE_COLCHETES))
+    rotulosDe(m[1], fontes)?.forEach((r) => vistos.add(r));
   return vistos;
 }
diff --git a/auli-frontend/src/secoes/chat/lib/fontes.test.ts b/auli-frontend/src/secoes/chat/lib/fontes.test.ts
index 0738c3a..959bf07 100644
--- a/auli-frontend/src/secoes/chat/lib/fontes.test.ts
+++ b/auli-frontend/src/secoes/chat/lib/fontes.test.ts
@@ -1,5 +1,5 @@
 import { describe, it, expect } from "vitest";
-import { agruparFontes } from "./fontes";
+import { agruparFontes, comFontesCitadas } from "./fontes";
 import type { Fonte } from "../../../api/chat";
 
 const f = (rotulo: string, triagem?: Fonte["triagem"]): Fonte => ({
@@ -30,3 +30,22 @@ describe("agruparFontes", () => {
     expect(g.descartadas).toHaveLength(0);
   });
 });
+
+describe("comFontesCitadas", () => {
+  const fontes: Fonte[] = [
+    { rotulo: "Legislação 1", titulo: "Art. 4º", link: "https://l/1" },
+    { rotulo: "Legislação 2", titulo: "Art. 12", link: "https://l/2" },
+    { rotulo: "Parecer 6", titulo: "PARECER Nº 25091", link: "" },
+  ];
+
+  it("acrescenta só as fontes que o texto cita, na ordem da lista", () => {
+    expect(comFontesCitadas("Não incide [Parecer 6] [Legislação 1].", fontes)).toBe(
+      "Não incide [Parecer 6] [Legislação 1].\n\nFontes citadas:\n" +
+        "- Legislação 1: Art. 4º — https://l/1\n- Parecer 6: PARECER Nº 25091",
+    );
+  });
+
+  it("sem citação, o texto sai como está", () => {
+    expect(comFontesCitadas("Não há resposta.", fontes)).toBe("Não há resposta.");
+  });
+});
diff --git a/auli-frontend/src/secoes/chat/lib/fontes.ts b/auli-frontend/src/secoes/chat/lib/fontes.ts
index c926f4e..a1f3950 100644
--- a/auli-frontend/src/secoes/chat/lib/fontes.ts
+++ b/auli-frontend/src/secoes/chat/lib/fontes.ts
@@ -1,4 +1,5 @@
 import type { Fonte } from "../../../api/chat";
+import { rotulosCitados } from "./citacoes";
 
 /**
  * A lista de fontes em três grupos (D-UI-8), na ordem do contexto dentro de cada um:
@@ -23,3 +24,18 @@ export function agruparFontes(fontes: Fonte[], citados: Set<string>): FontesAgru
   }
   return g;
 }
+
+/**
+ * O texto a copiar, com as fontes que ELE cita no fim (D-GER-16). Fora do Auli, `[Legislação 1]` é a
+ * posição numa lista que quem recebe não tem.
+ */
+export function comFontesCitadas(texto: string, fontes: Fonte[]): string {
+  const citados = rotulosCitados(
+    texto,
+    fontes.map((f) => f.rotulo),
+  );
+  const linhas = fontes
+    .filter((f) => citados.has(f.rotulo))
+    .map((f) => `- ${f.rotulo}: ${f.titulo}${f.link && ` — ${f.link}`}`);
+  return linhas.length > 0 ? `${texto}\n\nFontes citadas:\n${linhas.join("\n")}` : texto;
+}
diff --git a/auli-frontend/src/secoes/chat/lib/secoes.test.ts b/auli-frontend/src/secoes/chat/lib/secoes.test.ts
index 2fadda3..ab6f257 100644
--- a/auli-frontend/src/secoes/chat/lib/secoes.test.ts
+++ b/auli-frontend/src/secoes/chat/lib/secoes.test.ts
@@ -1,5 +1,5 @@
 import { describe, it, expect } from "vitest";
-import { dividirSecoes } from "./secoes";
+import { dividirSecoes, soltarTitulos } from "./secoes";
 
 describe("dividirSecoes", () => {
   it("separa rótulo em negrito sozinho na linha", () => {
@@ -37,4 +37,29 @@ describe("dividirSecoes", () => {
     expect(s.detalhes).toBeNull();
     expect(s.resumo).toContain("**Resumo**\nB.");
   });
+
+  it("os títulos da consulta Geral caem nas mesmas duas seções", () => {
+    const s = dividirSecoes(
+      "**Resposta simplificada**\nNão incide.\n\n**Resposta completa**\n**O que diz a lei**\n- item",
+    );
+    expect(s).toEqual({
+      antes: "",
+      resumo: "Não incide.",
+      detalhes: "**O que diz a lei**\n- item",
+    });
+  });
+
+  it("prosa que começa com o título da Geral NÃO é rótulo", () => {
+    expect(dividirSecoes("Resposta completa só com o contrato social.").detalhes).toBeNull();
+  });
+});
+
+describe("soltarTitulos", () => {
+  it("isola a linha que é só um título em negrito, e só ela", () => {
+    expect(soltarTitulos("- item\n**Como fazer**\nPeça no portal.")).toBe(
+      "- item\n\n**Como fazer**\n\nPeça no portal.",
+    );
+    const prosa = "**Atenção** ao prazo.\n- **Parecer nº 1**: vale.";
+    expect(soltarTitulos(prosa)).toBe(prosa);
+  });
 });
diff --git a/auli-frontend/src/secoes/chat/lib/secoes.ts b/auli-frontend/src/secoes/chat/lib/secoes.ts
index 8a434e4..436ccd2 100644
--- a/auli-frontend/src/secoes/chat/lib/secoes.ts
+++ b/auli-frontend/src/secoes/chat/lib/secoes.ts
@@ -9,6 +9,9 @@
  *
  * Só é rótulo a linha em que a palavra está MARCADA (negrito, título ou dois-pontos) ou sozinha:
  * "Resumo do caso: …" no meio do texto é prosa, não seção.
+ *
+ * A consulta Geral usa os títulos "Resposta simplificada" e "Resposta completa" (D-GER-8), que caem
+ * nas mesmas duas seções: a parte curta e a parte longa. O nome que aparece na tela é de quem desenha.
  */
 export interface Secoes {
   /** O que vem antes da primeira seção (normalmente vazio). */
@@ -18,10 +21,17 @@ export interface Secoes {
 }
 
 const ROTULO =
-  /^[ \t]*(#{1,6}[ \t]*)?(\*\*|__)?[ \t]*(resumo|detalhes)[ \t]*(:)?[ \t]*(\*\*|__)?[ \t]*(:)?[ \t]*(.*)$/i;
+  /^[ \t]*(#{1,6}[ \t]*)?(\*\*|__)?[ \t]*(resumo|detalhes|resposta simplificada|resposta completa)[ \t]*(:)?[ \t]*(\*\*|__)?[ \t]*(:)?[ \t]*(.*)$/i;
 
 type Nome = "antes" | "resumo" | "detalhes";
 
+const SECAO: Record<string, Nome> = {
+  resumo: "resumo",
+  detalhes: "detalhes",
+  "resposta simplificada": "resumo",
+  "resposta completa": "detalhes",
+};
+
 export function dividirSecoes(texto: string): Secoes {
   const partes: Record<Nome, string[]> = { antes: [], resumo: [], detalhes: [] };
   const vistas = new Set<Nome>();
@@ -35,7 +45,7 @@ export function dividirSecoes(texto: string): Secoes {
       const [, titulo, negritoA, palavra, doisPontosA, negritoB, doisPontosB, resto] = m;
       const negrito = Boolean(negritoA && negritoB);
       const marcado = Boolean(titulo) || negrito || Boolean(doisPontosA || doisPontosB);
-      const nome = palavra.toLowerCase() as Nome;
+      const nome = SECAO[palavra.toLowerCase()];
       // Negrito só abre de um lado ("**Resumo texto") não é rótulo; e a seção não se repete.
       if (
         (marcado || resto.trim() === "") &&
@@ -58,3 +68,12 @@ export function dividirSecoes(texto: string): Secoes {
     detalhes: vistas.has("detalhes") ? juntar("detalhes") : null,
   };
 }
+
+/**
+ * Põe em parágrafo próprio cada linha que é só um título em negrito. A resposta completa da Geral tem
+ * até cinco blocos ("**O que diz a lei**"), e sem a linha em branco o markdown cola o título no texto
+ * de baixo — ou no fim da lista de cima.
+ */
+export function soltarTitulos(md: string): string {
+  return md.replace(/^(\*\*[^*\n]+\*\*:?)[ \t]*$/gm, "\n$1\n");
+}
diff --git a/auli-frontend/src/secoes/chat/lib/textoDosTipos.test.tsx b/auli-frontend/src/secoes/chat/lib/textoDosTipos.test.tsx
index 358cd47..0a419c6 100644
--- a/auli-frontend/src/secoes/chat/lib/textoDosTipos.test.tsx
+++ b/auli-frontend/src/secoes/chat/lib/textoDosTipos.test.tsx
@@ -3,7 +3,7 @@ import { describe, expect, it } from "vitest";
 import type { ReactNode } from "react";
 import { renderHook } from "@testing-library/react";
 import { EntityProvider } from "../../../contexto/EntityContext";
-import { getEntity } from "../../../contexto/entities";
+import { ENTITIES, getEntity } from "../../../contexto/entities";
 import { TIPOS, useTipos } from "./textoDosTipos";
 
 const naAba = (id: string) => {
@@ -47,3 +47,13 @@ describe("textos dos tipos de consulta — o tribunal do tipo 3 (D-TAT-4)", () =
     expect(renderHook(() => useTipos()).result.current).toBe(TIPOS);
   });
 });
+
+describe("o texto da Geral", () => {
+  it("nomeia as cinco fontes: entidade sem uma delas precisa de texto próprio antes de ligar", () => {
+    const fontes = ["legislacao", "consultas", "acordaos", "servicos", "faqs"] as const;
+    const incompletas = ENTITIES.filter(
+      (e) => e.geral && !fontes.every((c) => e.collections.includes(c)),
+    );
+    expect(incompletas.map((e) => e.id)).toEqual([]);
+  });
+});
diff --git a/auli-frontend/src/secoes/chat/lib/textoDosTipos.ts b/auli-frontend/src/secoes/chat/lib/textoDosTipos.ts
index 3a723b6..63d06df 100644
--- a/auli-frontend/src/secoes/chat/lib/textoDosTipos.ts
+++ b/auli-frontend/src/secoes/chat/lib/textoDosTipos.ts
@@ -77,6 +77,19 @@ export const TIPOS: Record<QuestionType, TextoDoTipo> = {
       "Quais penalidades se aplicam à falta de recolhimento do ICMS?",
     ],
   },
+  // As cinco fontes são nomeadas aqui: entidade sem uma delas pede texto próprio (há teste).
+  "5": {
+    rotulo: "Geral",
+    descricao: "Todas as fontes numa resposta fundamentada",
+    apresentacao:
+      "procura na legislação, nas consultas formais, nos acórdãos, nos serviços e nas FAQs, e responde em duas versões: simplificada e completa.",
+    placeholder: "Pergunte a todas as fontes de uma vez…",
+    exemplos: [
+      "Incide ICMS na transferência de mercadoria entre filiais, e como fica o crédito?",
+      "Qual a base de cálculo do ITCD na doação com reserva de usufruto?",
+      "O que acontece com a empresa do Simples que passa do sublimite?",
+    ],
+  },
 };
 
 /** Os textos com o tribunal de uma entidade no tipo "3". */
diff --git a/auli-frontend/src/secoes/chat/lib/tipoDeConsulta.ts b/auli-frontend/src/secoes/chat/lib/tipoDeConsulta.ts
index aab6e9c..5baf022 100644
--- a/auli-frontend/src/secoes/chat/lib/tipoDeConsulta.ts
+++ b/auli-frontend/src/secoes/chat/lib/tipoDeConsulta.ts
@@ -3,13 +3,14 @@ import { hasCollection } from "../../../contexto/entities";
 
 /**
  * O tipo de consulta enviado com a pergunta do chat: "1" = Serviços+FAQs (padrão), "2" = Consultas Formais,
- * "3" = Acórdãos (TARF no RS, TAT em SC), "4" = Legislação.
+ * "3" = Acórdãos (TARF no RS, TAT em SC), "4" = Legislação, "5" = Geral (todas as fontes numa
+ * resposta só).
  *
  * Os valores são **contrato com o backend** (`QueryType::from_code` no `rag.rs`) e não podem ser
  * reordenados: "2" é a coleção das consultas (que se chamava `pareceres` até 12/12/2026) desde a
  * primeira versão da tab do auditor.
  */
-export type QuestionType = "1" | "2" | "3" | "4";
+export type QuestionType = "1" | "2" | "3" | "4" | "5";
 
 export const DEFAULT_TYPE: QuestionType = "1";
 
@@ -21,21 +22,27 @@ export const DEFAULT_TYPE: QuestionType = "1";
  * isso, escolher "Acórdãos" em SP mandaria uma pergunta que só pode voltar como "não está
  * disponível para esta entidade" — um caminho que a interface não deveria oferecer.
  */
-const COLECAO_DO_TIPO: Record<QuestionType, Collection | null> = {
+const COLECAO_DO_TIPO: Record<Exclude<QuestionType, "5">, Collection | null> = {
   "1": null,
   "2": "consultas",
   "3": "acordaos",
   "4": "legislacao",
 };
 
-/** Os tipos que fazem sentido para esta entidade, na ordem de exibição. */
+/** A ordem do menu (D-GER-13). Escrita à mão porque o `Object.keys` devolve as chaves numéricas em
+ *  ordem crescente, e a Geral, que é o "5", vem primeiro. */
+const ORDEM: QuestionType[] = ["5", "1", "2", "3", "4"];
+
+/** Os tipos que fazem sentido para esta entidade, na ordem de exibição. A Geral não é de UMA coleção:
+ *  quem a liga é o `prompt_geral` do registry (D-GER-9). */
 export function tiposDisponiveis(entity: Entity): QuestionType[] {
-  return (Object.keys(COLECAO_DO_TIPO) as QuestionType[]).filter((tipo) => {
+  return ORDEM.filter((tipo) => {
+    if (tipo === "5") return entity.geral;
     const colecao = COLECAO_DO_TIPO[tipo];
     return colecao === null || hasCollection(entity, colecao);
   });
 }
 
 export function isQuestionType(value: string | null): value is QuestionType {
-  return value === "1" || value === "2" || value === "3" || value === "4";
+  return ORDEM.includes(value as QuestionType);
 }
diff --git a/auli-frontend/src/secoes/chat/tipos.ts b/auli-frontend/src/secoes/chat/tipos.ts
index 702d343..939bcc6 100644
--- a/auli-frontend/src/secoes/chat/tipos.ts
+++ b/auli-frontend/src/secoes/chat/tipos.ts
@@ -25,7 +25,7 @@ export interface Message {
    *  Ausente fora das respostas e quando o log falhou — e é essa ausência que
    *  esconde o ícone: não existe registro para abrir. */
   logId?: string;
-  /** Lista de fontes recuperadas (D-SF-10) — só em respostas de Serviços + FAQs. */
+  /** Lista de fontes recuperadas (D-SF-10) — só em respostas de Serviços + FAQs e da Geral. */
   fontes?: Fonte[];
   /** A nota do usuário, mostrada antes do texto (D-USR-*) — o `text` é então a resposta mista. */
   nota?: Nota;
diff --git a/auli-frontend/src/secoes/registro.test.ts b/auli-frontend/src/secoes/registro.test.ts
index 15f3425..ee18106 100644
--- a/auli-frontend/src/secoes/registro.test.ts
+++ b/auli-frontend/src/secoes/registro.test.ts
@@ -10,6 +10,7 @@ const so = (...collections: Entity["collections"]): Entity => ({
   state: "Estado XX",
   collections,
   tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
+  geral: false,
 });
 
 describe("registro das seções", () => {
diff --git a/scripts/tools/gen-frontend-entities.mjs b/scripts/tools/gen-frontend-entities.mjs
index 61098d1..0c00b25 100644
--- a/scripts/tools/gen-frontend-entities.mjs
+++ b/scripts/tools/gen-frontend-entities.mjs
@@ -61,6 +61,7 @@ const body = entities
       `    state: ${JSON.stringify(e.state)},\n` +
       `    collections: [${(e.collections ?? []).map((c) => JSON.stringify(c)).join(", ")}],\n` +
       `    tribunal: { sigla: ${JSON.stringify(e.tribunal ?? TRIBUNAL.sigla)}, nome: ${JSON.stringify(e.tribunal_nome ?? TRIBUNAL.nome)} },\n` +
+      `    geral: ${Boolean(e.prompt_geral)},\n` +
       `  },`,
   )
   .join("\n");
@@ -92,6 +93,9 @@ export interface Entity {
    *  nome à descrição, ao placeholder e aos exemplos do tipo "3" do chat (a aba e o seletor dizem
    *  só "Acórdãos"). Default do registry: o TARF do RS. */
   tribunal: { sigla: string; nome: string };
+  /** Se o chat oferece a consulta Geral (tipo "5"): a entidade tem \`prompt_geral\` no registry
+   *  (D-GER-9). Sem ele, o servidor não tem com que redigir a resposta. */
+  geral: boolean;
 }
 
 export const ENTITIES: Entity[] = [
-- 
2.43.0

~~~~~

~~~~~patch 0002-coluna-do-chat.patch
From 7c0900053120777ed518f353ff7063c43dee7866 Mon Sep 17 00:00:00 2001
From: oxschellen <oxschellen@gmail.com>
Date: Wed, 30 Dec 2026 22:32:01 -0300
Subject: [PATCH] feat(chat): coluna do chat 10% mais larga no desktop, 5% de
 cada lado (D-UI-11)
MIME-Version: 1.0
Content-Type: text/plain; charset=UTF-8
Content-Transfer-Encoding: 8bit

De 760 para 836px, numa constante só (`CHAT_WIDTH`): as mensagens, o estado inicial e a caixa de
mensagem seguem alinhados. Onde a janela não comporta a coluna inteira, a caixa guarda 12px de
margem em vez de encostar nos painéis.
---
 auli-frontend/src/secoes/chat/Compositor.tsx    | 5 +++--
 auli-frontend/src/secoes/chat/EstadoInicial.tsx | 3 ++-
 auli-frontend/src/secoes/chat/Input.tsx         | 7 +++++--
 auli-frontend/src/secoes/chat/Messages.tsx      | 3 ++-
 auli-frontend/src/ui/layout.ts                  | 4 ++++
 5 files changed, 16 insertions(+), 6 deletions(-)

diff --git a/auli-frontend/src/secoes/chat/Compositor.tsx b/auli-frontend/src/secoes/chat/Compositor.tsx
index e646261..c7c0219 100644
--- a/auli-frontend/src/secoes/chat/Compositor.tsx
+++ b/auli-frontend/src/secoes/chat/Compositor.tsx
@@ -5,7 +5,7 @@ import { MdEdit, MdKeyboardArrowDown, MdKeyboardArrowUp } from "react-icons/md";
 import { LuPanelRight } from "react-icons/lu";
 import { Input } from "./Input";
 import { useIsKeyboardVisible } from "./hooks/useIsKeyboardVisible";
-import { HISTORICO_WIDTH, SIDEBAR_VAR, SIDEBAR_WIDTH, Z } from "../../ui/layout";
+import { CHAT_WIDTH, HISTORICO_WIDTH, SIDEBAR_VAR, SIDEBAR_WIDTH, Z } from "../../ui/layout";
 
 /** O botão de "Minhas perguntas", na linha acima da caixa de mensagem. São dois no DOM — um por
  *  modo, escolhidos por CSS (`hideBelow`/`hideFrom`), como os dois botões da barra lateral
@@ -113,7 +113,8 @@ export function Compositor({
       <Flex
         display={{ base: recolhido ? "none" : "flex", md: "flex" }}
         justify="space-between"
-        maxW="760px"
+        w={{ md: "calc(100% - 24px)" }}
+        maxW={CHAT_WIDTH}
         mx={{ base: 3, md: "auto" }}
       >
         <chakra.button
diff --git a/auli-frontend/src/secoes/chat/EstadoInicial.tsx b/auli-frontend/src/secoes/chat/EstadoInicial.tsx
index cda7c4e..de1037e 100644
--- a/auli-frontend/src/secoes/chat/EstadoInicial.tsx
+++ b/auli-frontend/src/secoes/chat/EstadoInicial.tsx
@@ -2,6 +2,7 @@ import { Box, Flex, Heading, Text, chakra } from "@chakra-ui/react";
 import { MdInfoOutline } from "react-icons/md";
 import type { QuestionType } from "./lib/tipoDeConsulta";
 import { useTipos } from "./lib/textoDosTipos";
+import { CHAT_WIDTH } from "../../ui/layout";
 
 interface EstadoInicialProps {
   tipo: QuestionType;
@@ -20,7 +21,7 @@ export const EstadoInicial = ({ tipo, onExemplo }: EstadoInicialProps) => {
   return (
     <Flex
       w="100%"
-      maxW="760px"
+      maxW={CHAT_WIDTH}
       mx="auto"
       direction="column"
       gap={6}
diff --git a/auli-frontend/src/secoes/chat/Input.tsx b/auli-frontend/src/secoes/chat/Input.tsx
index 6a4800c..547e973 100644
--- a/auli-frontend/src/secoes/chat/Input.tsx
+++ b/auli-frontend/src/secoes/chat/Input.tsx
@@ -3,6 +3,7 @@ import { MdArrowUpward } from "react-icons/md";
 import { useId } from "react";
 import type { ChangeEvent, ReactNode, RefObject } from "react";
 import { isPromptValid, charsRemaining } from "./lib/prompt";
+import { CHAT_WIDTH } from "../../ui/layout";
 
 interface InputProps {
   textareaRef: RefObject<HTMLTextAreaElement | null>;
@@ -54,9 +55,11 @@ export const Input = ({
       role="group"
       aria-label="Caixa de mensagem"
       display={{ base: recolhido ? "none" : "block", md: "block" }}
-      // Coluna de leitura (D-UI-4): no desktop a caixa alinha com as mensagens, em 760px.
+      // Coluna de leitura (D-UI-4): no desktop a caixa alinha com as mensagens. O `calc` guarda a
+      // margem onde a janela não comporta a coluna inteira (1280px com os dois painéis abertos).
       mx={{ base: 3, md: "auto" }}
-      maxW="760px"
+      w={{ md: "calc(100% - 24px)" }}
+      maxW={CHAT_WIDTH}
       mb={1.5}
       p={1.5}
       bg="bg.canvas"
diff --git a/auli-frontend/src/secoes/chat/Messages.tsx b/auli-frontend/src/secoes/chat/Messages.tsx
index 31fb8fb..b62d6a9 100644
--- a/auli-frontend/src/secoes/chat/Messages.tsx
+++ b/auli-frontend/src/secoes/chat/Messages.tsx
@@ -3,6 +3,7 @@ import { UserMessage } from "./UserMessage";
 import { SystemMessage } from "./SystemMessage";
 import { Pensando } from "./Pensando";
 import type { Message, SetPrompt } from "./tipos";
+import { CHAT_WIDTH } from "../../ui/layout";
 
 interface MessagesProps {
   messages: Message[];
@@ -13,7 +14,7 @@ export const Messages = ({ messages, setPrompt }: MessagesProps) => {
   return (
     <Flex
       w="100%"
-      maxW="760px"
+      maxW={CHAT_WIDTH}
       mx="auto"
       flexDirection="column"
       position="relative"
diff --git a/auli-frontend/src/ui/layout.ts b/auli-frontend/src/ui/layout.ts
index 6ac65fd..7bac597 100644
--- a/auli-frontend/src/ui/layout.ts
+++ b/auli-frontend/src/ui/layout.ts
@@ -33,6 +33,10 @@ export const HEADER_HEIGHT = "52px";
  *  dele vira drawer). A barra de composição, que é `fixed`, recua esta largura à direita. */
 export const HISTORICO_WIDTH = "288px";
 
+/** Largura da coluna do chat: as mensagens, o estado inicial e a caixa de mensagem, que se alinham
+ *  (D-UI-4). Era 760px; ganhou 5% de cada lado (D-UI-11). */
+export const CHAT_WIDTH = "836px";
+
 /** As camadas do app, da mais baixa à mais alta. Quem precisa de `zIndex` lê daqui: a relação entre
  *  elas morava em comentários espalhados por doze arquivos. */
 export const Z = {
-- 
2.43.0

~~~~~
