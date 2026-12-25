# ESTUDO — Acórdãos do Conselho de Contribuintes e consultas tributárias da SEFAZ-TO (coleções `acordaos` e `consultas` da entidade `to`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, salvo a dos nomes; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar.
**Órgãos:** o COCRE (Conselho de Contribuintes e Recursos Fiscais), do Contencioso Administrativo Tributário, julga em
2ª instância os autos de infração da SEFAZ-TO: o recurso voluntário do contribuinte e o reexame necessário da decisão de
1ª instância favorável a ele. Faz no TO o papel do TARF no RS, do TAT em SC e no MS, do CCRF no PR e do CERF no ES. As
consultas são respondidas pela DTRI (Diretoria de Tributação).
**Hoje a `to` tem** só `servicos`, sem consultas nem acórdãos.

**Como foi feito:** cerca de 285 requisições em 24 e 25/12/2026, com um nome de cliente genérico
(`estudo-probe/1.0`), uma por vez em cada site e com 1 s ou mais entre elas: 250 ao repositório de arquivos do Estado
(`central.to.gov.br`), 12 ao portal (`www.to.gov.br`), 18 ao Diário Oficial (`diariooficial.to.gov.br` e
`doe.to.gov.br`), 4 ao endereço das consultas, que não existe hoje, e 1 ao arquivo da internet, que não respondeu. As 7
páginas de acórdãos (2.043) e os 82 recortes do Diário foram lidos inteiros, mais 12 edições completas do Diário. Dos
PDFs dos acórdãos foi baixada uma amostra de 166, espalhada pela numeração de cada ano (20 a 30 por ano). O AuliBot não
foi testado nestes endereços, porque o UA dele leva um e-mail que a sessão do Claude não envia. Nada foi gravado em
`data/`.

> **TL;DR: os acórdãos são uma fonte ótima e não precisam de OCR: o Diário Oficial tem a ementa e a decisão de quase
> todos, em texto. As consultas estão fora do ar.**
>
> - **2.043 acórdãos de 2020 a 2026**, em 7 páginas, uma por ano, cada um com o link do PDF e a ementa. O mais novo é o
>   509/2026, com o PDF de 18/12/2026. A numeração só pula o 168/2024.
> - **O PDF do acórdão é imagem na maior parte:** têm texto todos os de 2020, os primeiros de 2021, cerca de metade de
>   2023 e de 2026, e nenhum de 2022 na amostra (§4.1.2). Fora de 2020 e do começo de 2021, o texto é um OCR do scanner,
>   com erros.
> - **O Diário Oficial resolve:** a própria SEFAZ publica 82 recortes dele, de 2021 a 06/10/2026, e a busca do Diário
>   acha o resto. De 1.788 acórdãos de 2021 em diante, 1.785 estão lá em texto, com o cabeçalho, a ementa e a decisão.
> - **O resultado sobre a cobrança está escrito em 97%:** "condenar o sujeito passivo ao pagamento", "absolver o sujeito
>   passivo", "julgar nulo o auto de infração" (§5.3).
> - **Só 2020 tem o acórdão inteiro em texto limpo**, com o relatório e o voto (255). De 2021 em diante entram a ementa
>   e a decisão; o relatório e o voto pedem OCR (D-COCRE-6).
> - **Consultas: o endereço oficial (`dtri.sefaz.to.gov.br`) não existe no DNS** desde pelo menos 24/12/2026. Não dá
>   para medir nem coletar; a proposta é testar de novo mais adiante (D-TOCON-1).

## 1. Decisões (propostas)

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-COCRE-1** | **Os acórdãos do COCRE de 2020 em diante entram na coleção `acordaos` da `to`, num PR só** (scraper, registry, prompt, aba e MCP). São 2.041: 2.040 dos 2.043 da lista (255 de 2020 pelo PDF e 1.785 pelo Diário) e o 168/2024, que só está no Diário e leva o link do recorte. As páginas de 2015 a 2019 ficam de fora, como o corte de 2020 dos outros tribunais. | medição, precedente |
| **D-COCRE-2** | **Lista:** a página "Acórdãos" (`https://www.to.gov.br/sefaz/acordaos/60lhqampeqcw`) e o link dela para cada ano, porque o endereço do ano termina num código sorteado. Um `GET` por ano, sem paginação. **As 8 páginas vão à rede em toda rodada** (1,7 MB). | medição |
| **D-COCRE-3** | **Texto:** em 2020, o PDF do acórdão, que nasceu digital. De 2021 em diante, o Diário Oficial: os recortes da página "Publicações de ementas no Diário Oficial do Estado" e, para o que eles não têm, as edições inteiras achadas pela busca do Diário. Leitura com o `kit::pdf::texto_em_duas_colunas`, porque a página é em duas colunas. | medição |
| **D-COCRE-4** | **Identidade = (número, ano) do nome do arquivo na lista** ("Acórdão - 443.2026 - AI 2020.001562 - …"), com o ano da página. A numeração é uma só para as duas câmaras. O nome precisa ser normalizado antes (5 de 2026 usam o "ó" em duas partes, e 7 de 2021 trazem "2020"). O texto do Diário casa pelo número, dentro da faixa que o recorte diz conter, e é conferido pelo número do auto de infração quando os dois o trazem (1.527 iguais, 27 diferentes: em geral um dígito ou o ano, e nos 27 a ementa confirma o acórdão). A diferença gera aviso, não recusa. | medição |
| **D-COCRE-5** | **Título `Acórdão COCRE/TO nº 285/2026`**, sem zeros à esquerda, como o `TAT/MS`. A câmara, que o Diário escreve depois do ano desde o 63/2025 ("285/2026/2ªC"), vai para o resumo. O `indice.rs` já lê (2026, 285); ganha o caso de teste. | precedente |
| **D-COCRE-6** | **De 2021 em diante o documento tem a ementa e a decisão, sem o relatório e o voto.** O resumo diz isso, e o link leva ao PDF inteiro. O texto de OCR que alguns PDFs trazem não é usado: nos 36 textos da amostra de 2023 em diante, o próprio número do acórdão só sai legível em 6 ("26812026/1 ac"). A alternativa é gravar também esse OCR onde existe (cerca de 500 acórdãos, estimativa) ou instalar um OCR melhor e refazer os ~1.760 (estimativa). | a decidir |
| **D-COCRE-7** | **Resultado por extenso, sobre a cobrança, só quando a decisão o diz:** só "condenar" vira "cobrança mantida"; "condenar" com "absolver", ou "procedente em parte", vira "cobrança mantida em parte"; só "absolver" vira "cobrança cancelada"; "nulo" ou "nulidade" vira "lançamento anulado"; "extinto pela decadência" vira "cobrança extinta pela decadência"; "extinto pelo pagamento" idem. São 1.730 de 1.783 (97%). A leitura para antes de "O Representante Fazendário…" e "Participaram…", e pula a preliminar rejeitada. O resto repete a decisão. "Provido" nunca é traduzido. | medição, precedente |
| **D-COCRE-8** | **Texto gravado:** `ementa` = a do Diário (em 2020, a do PDF); a da lista só na falta das duas, porque a página repete a ementa do vizinho em alguns (§4.1.3). `## resumo` = o resultado, o tipo do recurso, a câmara, a votação, a data de publicação no Diário e a ementa, sem LLM. `## corpo` = o cabeçalho (processo, tipo, auto de infração, partes), a ementa e a decisão; em 2020, também o relatório e o voto. Saem o timbre e o rodapé repetidos em cada página, a lista de quem participou da sessão, o local, a data e as assinaturas (§5.1). | medição, precedente |
| **D-COCRE-9** | **Entram todos os tipos:** recurso voluntário, reexame necessário, impugnação direta e restituição de indébito. | medição |
| **D-COCRE-10** | **Os nomes das partes não são gravados, como no DF (D-TARFDF-9).** No lugar deles vai o papel ("o contribuinte", "a Fazenda Pública Estadual"), e o advogado sai. O nome de uma pessoa que o texto repete vira "[NOME OMITIDO]"; o de empresa solto no texto fica. Cerca de 1 em cada 5 partes é pessoa (estimativa pela forma do nome). O CPF completo, achado em 8 de 1.786 textos do Diário, vira "(...)". | **aprovada pelo mantenedor em 25/12/2026** |
| **D-COCRE-11** | **`link` = o PDF do acórdão** (`https://central.to.gov.br/download/501202`), que abre no próprio navegador. | medição |
| **D-COCRE-12** | **Registry:** `tribunal = "COCRE"`, `tribunal_nome = "Conselho de Contribuintes e Recursos Fiscais do Estado do Tocantins"`, `prompt_acordaos = "prompts/to-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o resultado (D-COCRE-7), o reexame necessário e que de 2021 em diante só há a ementa e a decisão. | precedente |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-TOCON-1** | **Nada é implementado agora.** O endereço oficial não existe no DNS, e não há cópia oficial em outro lugar. Testar de novo a cada rodada de estudos; bastam 2 requisições. | medição |
| **D-TOCON-2** | **Quando voltar, o estudo mede antes de decidir:** a lista (`/legislacao/consultas/consulta.htm`) e as páginas por ano, quantas são de 2020 em diante, se o texto traz o nome e o CNPJ do consulente e como o número e o ano aparecem. A coleção seria `consultas`, com o corte de 2020. | precedente |
| **D-TOCON-3** | **Não usar os sites que republicam as consultas.** Há consultas de 2024 em páginas de terceiros, mas sem garantia de texto completo nem de permanência. | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| Páginas "Acórdãos/<ano>" (`www.to.gov.br/sefaz/…`) | por acórdão: o link do PDF, o nome (número, auto de infração, parte) e a ementa | **a lista** |
| PDF do acórdão (`central.to.gov.br/download/<id>`) | o acórdão inteiro: ementa, relatório, voto, decisão | **o texto de 2020** e o link de todos |
| Página "Publicações de ementas no Diário Oficial do Estado" | 82 recortes do Diário, do 1/2021 ao 301/2026; 80 com texto, 2 são imagem | **o texto de 2021 a 06/10/2026** |
| Busca do Diário (`diariooficial.to.gov.br/busca`) | por texto, por documento ou por número da edição; devolve as edições inteiras, em PDF com texto | **os 2 recortes em imagem e tudo depois de 06/10/2026** |
| Consultas da DTRI (`dtri.sefaz.to.gov.br`) | uma página HTML por consulta, segundo os buscadores | fora do ar |

## 3. Acesso

- **Sem login, sem captcha, sem bloqueio** nos sites que respondem. O `robots.txt` do portal dá 404 e o do repositório
  de arquivos, 403; vale a D-FROTA-ROBOTS.
- **O repositório de arquivos** é um nginx simples, com `Content-Disposition: inline` e `Last-Modified`. Os 249
  downloads responderam 200, em ~1 a 2 s.
- **O Diário** responde sempre comprimido: o cliente tem de aceitar gzip. A busca por texto
  (`/busca?por=texto&texto=…&data-inicial=…&data-final=…`) devolveu 10 edições; não se sabe se é o total ou um teto, e
  por isso a rodada deve usar janelas curtas de datas. Por número de edição (`/busca?por=edicao&edicao=5910`) vem uma só.
  A edição baixa de `https://doe.to.gov.br/diario/<id>/download` (1 a 2 MB).
- **TLS 1.3 com a cadeia completa** (Let's Encrypt YR1 e YR2, Root YR) nos quatro sites, verificada sem ajuste.

| Coleta | Requisições | Bytes | Tempo a 1 s |
| --- | ---: | ---: | --- |
| A primeira | ~360 (9 páginas, 255 PDFs de 2020, 80 recortes, 4 pedidos pelas 2 edições de 2021, ~10 pelas de fim de 2026) | ~95 MB | ~8 min |
| Atualização | as 9 páginas, a busca do Diário desde a última data e as edições novas | 2 a 10 MB | < 1 min |
| Só se o PDF de todos for preciso (OCR) | +1.788 | ~3,5 GB (estimativa pela média da amostra) | ~1 h |

## 4. O acervo

### 4.1 Acórdãos

#### 4.1.1 A contagem

| Ano | Na lista | Faltam na numeração | No Diário, em texto | Sem texto no Diário |
| --- | ---: | --- | ---: | --- |
| 2020 | 255 | — | não procurado (o PDF tem texto) | — |
| 2021 | 162 | — | 162 | — |
| 2022 | 289 | — | 288 | o 115 |
| 2023 | 260 | — | 260 | — |
| 2024 | 263 | o 168 | 263 | — |
| 2025 | 305 | — | 305 | — |
| 2026 | 509 | — | 507 | o 417 e o 468 |
| **Total** | **2.043** | | **1.785** | **3** |

- **O 168/2024 está no Diário e não na lista.** Entra sem o PDF, com o link do recorte (D-COCRE-1).
- **Os recortes param em 06/10/2026** (até o 301), mas a lista vai ao 509. As edições de 19/10 a 22/12/2026, achadas em
  uma busca, trazem quase todos os outros. Os recortes entram na página com atraso; a busca, não.
- **Os 2 recortes que são imagem** (20 a 24 e 25 a 57 de 2021) foram trocados pelas edições inteiras 5.877 e 5.910, com
  texto: recuperaram os 38.
- **O Diário erra o ano em 7** cabeçalhos ("260/2025" no meio do recorte de 257 a 284/2026). A faixa do recorte corrige.

#### 4.1.2 Os PDFs que têm texto

| Ano | Na amostra | Com texto | Onde | Páginas (mediana, máx.) | Tamanho mediano |
| --- | ---: | ---: | --- | --- | ---: |
| 2020 | 20 | 20 | todos, nascidos no Word | 5,5 e 11 | 189 KB |
| 2021 | 23 | 6 | do 1 ao 24 (6 de 6); do 26 em diante, nenhum | 6 e 16 | 588 KB |
| 2022 | 20 | 0 | — | 6 e 12 | 905 KB |
| 2023 | 23 | 13 | do 1 ao 165 (13 de 13); do 168 em diante, nenhum | 6 e 17 | 887 KB |
| 2024 | 23 | 1 | o 195 | 6 e 18 | 1,6 MB |
| 2025 | 27 | 8 | do 105 ao 150 (7 de 7) e o 305 | 8 e 20 | 2,4 MB |
| 2026 | 30 | 14 | espalhados, do 54 ao 509 | 7 e 26 | 2,5 MB |
| **Total** | **166** | **62** | | | |

- **Dois tipos de texto:** os de 2020 e do começo de 2021 saíram do Word; os de 2023 em diante são OCR do programa do
  scanner. Nos 62, os quatro títulos do acórdão (EMENTA, RELATÓRIO, VOTO, DECISÃO) aparecem inteiros, cada um na sua
  linha. O número, não: de 2023 em diante só sai legível em 6 dos 36 textos (3 de 13 em 2023, 2 de 8 em 2025 e 1 de 14
  em 2026).
- Pela amostra, cerca de 770 dos 2.043 têm algum texto no PDF (estimativa), e só ~280 deles são texto limpo.

#### 4.1.3 A lista e o Diário

- **A ementa da lista é a do Diário em quase todos:** igual em 1.328 de 1.768 comparados, quase igual (95% ou mais) em
  270 e parecida em 147. **Em 23 ela é bem diferente:** no 290 e do 292 ao 296/2026, por exemplo, a página repete a
  ementa de um vizinho; no 295 o PDF confirma a do Diário. Por isso vale a do Diário (D-COCRE-8).
- **14 acórdãos de 2026 (368 a 381) estão sem ementa na lista**; no Diário eles têm.
- O nome do arquivo traz a parte e, desde 2022 em parte, o número do auto de infração.

| Tipo (1.783 lidos no Diário) | Acórdãos |
| --- | ---: |
| Recurso voluntário | 884 |
| Reexame necessário | 861 |
| Impugnação direta | 27 |
| Restituição de indébito | 9 |
| Os dois recursos juntos | 2 |

Votação: unanimidade em 1.658, maioria em 125. Desde o 63/2025 há duas câmaras de julgamento.

### 4.2 Consultas

- **O endereço está fora do ar por DNS, não por defeito da página:** `dtri.sefaz.to.gov.br` não existe (24 e
  25/12/2026, em 4 tentativas). `www.sefaz.to.gov.br` ainda responde, mas não tem as consultas.
- **É o endereço oficial:** a página "Procedimentos Tributários" da SEFAZ-TO ainda aponta para
  `http://dtri.sefaz.to.gov.br/legislacao/consultas/consulta.htm`, e a da legislação tem 10 links para o mesmo servidor
  (o código tributário e o regulamento do ICMS moram lá). Isso sugere uma migração ou uma falha a corrigir.
- **O que se sabe por fora:** os buscadores guardam páginas de 2020 e de 2021 (até a nº 65), e sites de terceiros
  republicaram consultas de junho e julho de 2024 (nº 27, 29 e 31). São dezenas por ano (estimativa). O arquivo da
  internet (`web.archive.org`) não respondeu em nenhuma das tentativas.

## 5. O documento (acórdãos)

### 5.1 No Diário (2021 em diante)

1. **Cabeçalho:** "ACÓRDÃO Nº: 285/2026/2ªC", "PROCESSO Nº:", "TIPO: REEXAME NECESSÁRIO", "AUTO DE INFRAÇÃO Nº:",
   "RECORRIDA:", "INSCRIÇÃO ESTADUAL Nº:" e "RECORRENTE:".
2. **"EMENTA":** o tema em maiúsculas, o desfecho e a tese em uma frase ("NULIDADE - É nula a reclamação tributária
   que…").
3. **"DECISÃO":** "Decidiu a 2ª Câmara de Julgamento do Conselho de Contribuintes e Recursos Fiscais, em reexame
   necessário, por unanimidade, confirmar a decisão de primeira instância, julgar improcedente auto de infração nº … e
   absolver o sujeito passivo da imputação que lhe faz no valor de R$ …". Traz o valor em reais em 1.195 de 1.783.
4. Quem falou pela Fazenda e pela parte, quem participou, quem presidiu, e o "PLENÁRIO DO CONSELHO …, aos … dias do mês
   de …".

- **Tamanho** da ementa com a decisão: mediana de 1.374 caracteres (1.093 no p10, 1.948 no p90, 6.325 no maior).
- **O fim do acórdão tem duas formas.** Até o 85/2025 é "PLENÁRIO DO CONSELHO …, aos … dias do mês de … de 2021."
  (com 1 exceção). A partir do 86/2025, os da 2ª Câmara (255) terminam em "SEGUNDA CÂMARA DE JULGAMENTO DO CONTENCIOSO
  ADMINISTRATIVO TRIBUTÁRIO, em Palmas/TO, aos 28 dias de agosto de 2025.", seguido do relator e do presidente. Um
  leitor que só conheça a primeira leva as assinaturas para o corpo e, no último acórdão de uma página, o ato seguinte
  (no 199/2026 entrou uma portaria de outra secretaria).
- **Leitura:** o texto de cada acórdão vai do seu cabeçalho até uma dessas duas linhas ou o cabeçalho seguinte. Um
  leitor de teste separou ementa e decisão em 1.783 dos 1.786 (com o 168/2024); os 3 que faltam são o 141/2023, o
  268/2025 e o 69/2026. **Atos vizinhos entram no meio:** se a coluna for lida na ordem errada, uma ordem de serviço cai
  dentro da decisão. Por isso a leitura em duas colunas é obrigatória.

### 5.2 No PDF de 2020

O acórdão inteiro, com mediana de ~9.700 caracteres sem contar os espaços. Os quatro títulos aparecem nos 20 da amostra.
Repetem-se em cada página o timbre e o rodapé (endereço, telefone, "Pág 1/5"), que saem. Um traz no texto um ano
diferente do da lista (o 108/2020, escrito "108/2019"): vale o da lista.

### 5.3 O que o resultado quer dizer

| O que a decisão diz | Resultado por extenso | Acórdãos |
| --- | --- | ---: |
| nulo, nulidade do auto (o processo se extingue sem julgar o mérito) | lançamento anulado | 450 |
| condenar | cobrança mantida | 393 |
| absolver | cobrança cancelada | 351 |
| condenar e absolver, ou procedente em parte | cobrança mantida em parte | 339 |
| extinto pela decadência | cobrança extinta pela decadência | 189 |
| extinto pelo pagamento | cobrança extinta pelo pagamento | 8 |
| **Com o resultado escrito** | | **1.730 (97%)** |
| julga só um valor, sem condenar nem absolver | repete a decisão | 32 |
| restituição de indébito | repete a decisão | 9 |
| outros (recurso fora do prazo, prescrição, decisão judicial, diligência) | repete a decisão | 12 |

- **"Dar provimento" não diz quanto da cobrança caiu:** no recurso voluntário provido, a cobrança ficou mantida em parte
  em 201, cancelada em 116 e extinta pela decadência em 29.
- **No reexame necessário** quem "recorre" é a Fazenda, e a decisão fala em "confirmar" ou "reformar" a 1ª instância, não
  em prover. Confirmar uma improcedência quer dizer cobrança cancelada.
- **Às vezes o Conselho julga só uma parte dos valores**, e o resto ficou decidido na 1ª instância ("ficando
  definitivamente julgada por sentença a parte procedente do campo 4.11"). O resumo repete essa frase quando ela existe.

### 5.4 Dados pessoais

- **A parte:** empresa em 1.407 dos 1.786 textos do Diário, provavelmente pessoa em 369 (pela forma do nome) e sem parte
  lida em 10. O nome também está no nome do arquivo, na lista.
- **CPF completo em 8** textos do Diário, que o coletor mascara; CNPJ em 11, que fica. Nenhum dos dois na lista.
- **Advogado citado** na decisão em 379, sem o número da OAB. Os conselheiros saem do corpo.

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit:** `kit::pdf` para os PDFs de 2020 e
  `kit::pdf::texto_em_duas_colunas` para o Diário, como no TAT de SC.
- **Um subcomando novo:** `auli-scraper-to acordaos` (`acordaos.rs`), fora do `all`, um `.md` por acórdão em
  `data/to/docs/acordaos/`, com o `## resumo` já montado: sem sinopse por LLM.
- **Um acórdão da lista sem texto no Diário fica pendente**, e a rodada o nomeia; entra na rodada em que a edição
  aparecer. Assim nenhum `.md` nasce só com a ementa, porque o que está gravado não é regravado.
- **Registry, prompt, aba e MCP** como nos outros tribunais (D-COCRE-12); o `entities.ts` regerado; o caso `Acórdão
  COCRE/TO nº 285/2026` → (2026, 285) no teste do `indice.rs`.
- **Pipeline:** `auli-scraper-to acordaos` → `scripts/build-packs.sh to acordaos` → restart e deploy.

## 7. Plano

1. **PR do `auli-scraper-to acordaos`** (D-COCRE-1..12). Testes com textos pequenos, com nomes e números trocados por
   fictícios, e os defeitos reintroduzidos de propósito, um por regra.
2. **Validação** sobre o que esta medição guardou (as páginas, os recortes, as 12 edições e a amostra de 2020): 1.786
   acórdãos do Diário (com o 168/2024), 3 pendentes; a rodada seguinte não grava nada.
3. **Depois do merge:** a 1ª coleta com o AuliBot (~8 min), o pack, o restart e o deploy pelo mantenedor, e os manuais.
4. **Consultas:** testar o endereço de novo (D-TOCON-1).

## 8. Riscos e pendências

- **O AuliBot não foi testado** no repositório de arquivos nem no Diário. Se um deles barrar, a decisão volta ao
  mantenedor.
- **A busca do Diário pode ter um teto de 10 edições por resposta.** Conferir na implementação, com uma janela de datas
  que tenha mais de 10; enquanto isso, janelas de até um mês.
- **235 PDFs de 2020 não foram abertos.** Os 20 da amostra são iguais na estrutura; o coletor lista o que não reconhecer.
- **O texto de 2021 em diante é curto** (a tese em uma frase e a decisão). Para o relatório e o voto seria preciso OCR em
  ~1.760 PDFs de ~7 páginas (estimativa); não há programa de OCR instalado, e instalar um é decisão do mantenedor.
- **O 115/2022, o 417/2026 e o 468/2026** não foram achados no Diário e ficam pendentes.
- **O endereço das páginas do ano tem um código sorteado** no fim; o coletor o descobre pela página "Acórdãos".

## 9. Achados laterais (fora do escopo)

- **Acórdãos de 2015 a 2019** no mesmo índice, com o mesmo formato, se o corte de 2020 mudar.
- **As sentenças de 1ª instância** têm página própria no portal da SEFAZ-TO.
- **A legislação tributária do TO** está fora do ar pelo mesmo motivo das consultas: os links do código tributário e do
  regulamento do ICMS apontam para o servidor que não existe.
- **A busca do Diário Oficial do TO** é aberta e por texto, e serve para qualquer outro ato da SEFAZ-TO.
