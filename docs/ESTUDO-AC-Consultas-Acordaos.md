# ESTUDO — Acórdãos do TATE/AC e do CONCEA e consultas tributárias do Acre (coleções `acordaos` e `consultas` da entidade `ac`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, salvo a dos nomes; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar.
**Órgãos:** o TATE (Tribunal Administrativo de Tributos Estaduais), da SEFAZ-AC, julga em 2ª instância os recursos
contra as decisões do Diretor de Administração Tributária. Até 2021 os acórdãos saíam com o nome anterior, CONCEA
(Conselho de Contribuintes do Estado do Acre). Faz no AC o papel do TARF no RS e no DF, do TAT em SC e no MS, do CCRF
no PR, do TIT em SP, do CCMG em MG, do TATE em PE, do CCMT em MT, do CERF no ES e do CONSEF na BA. As consultas dos
contribuintes são respondidas pela Diretoria de Administração Tributária, por parecer técnico.
**Hoje a `ac` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** 269 requisições ao `sefaz.ac.gov.br` (a página do TATE, o `robots.txt`, 236 arquivos com texto e
uma amostra de 25 digitalizados; 6 esperas estouradas, repetidas com sucesso) e 142 ao `diario.ac.gov.br` (o Diário
Oficial do Estado: a busca e 48 downloads de edições), em 24 e 25/12/2026, com um nome de cliente genérico
(`estudo-probe/1.0`), uma por vez em cada endereço e com 1 s ou mais entre elas, mais um aperto de mão TLS em cada um.
**Lido inteiro:** a lista do TATE (931 arquivos de 2020 em diante), os 166 PDFs de 2020 e 2021, os 70 Word de 2024 e as
44 edições do Diário que a busca achou com acórdãos. **Por amostra:** 25 dos 695 PDFs de 2024 a 2026 do site, sorteados
(8, 10 e 7 por ano). Os textos foram lidos por programas que procuram os marcadores do §5 e, a olho, cerca de 15 em
parte. O AuliBot não foi testado no Diário, porque o UA dele leva um e-mail que a sessão do Claude não envia; o coletor
da `ac` já o usa no `sefaz.ac.gov.br`. Nada foi gravado em `data/`.

> **TL;DR: os PDFs do site do TATE são quase todos imagem, mas o Diário Oficial do Estado publica cada acórdão em
> texto: cabeçalho, ementa e decisão. Dá para coletar 938 dos 959 acórdãos de 2020 a 2026 sem OCR. As consultas não são
> publicadas.**
>
> - **No site, 931 arquivos com o inteiro teor:** os de 2024 a 2026 são digitalizações sem texto (23 dos 25 da
>   amostra), e os de 2020 e 2021 têm um texto de OCR sem nenhum acento.
> - **No Diário, os mesmos acórdãos em texto limpo**, em 44 edições, que a busca do próprio Diário acha: todos os de
>   2021, 2024 e 2025, 154 dos 155 de 2026 e 32 dos 52 de 2020. Traz ainda 32 números que o site não tem.
> - **Sem o relatório e o voto**, que o Diário não publica. O link leva ao PDF do site, com o inteiro teor.
> - **A 1ª coleta são ~70 requisições, ~630 MB e ~5 min**, porque cada edição do Diário vem inteira (de 1 a 66 MB). O
>   coletor guarda só o texto.
> - **O resultado fala do recurso, não da cobrança** ("pelo improvimento do recurso voluntário"). O resumo repete a
>   decisão e diz quem recorreu (D-TATEAC-6).
> - **Não há acórdãos de 2022 nem de 2023**, nem no site nem no Diário.
> - **Consultas: nenhuma resposta publicada** no site da SEFAZ nem no Diário. Nada a coletar (D-ACCON-1).

## 1. Decisões (propostas)

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-TATEAC-1** | **Os acórdãos do TATE e do CONCEA de 2020 em diante entram na coleção `acordaos` da `ac`, num PR só** (scraper, registry, prompt, aba e MCP). São 938 com texto no Diário. Entram todos os tipos: recurso voluntário, de ofício, os dois juntos, pedido de reconsideração e embargos. Os 431 de 2010 a 2019 do site ficam de fora, como o corte de 2020 dos outros tribunais. | medição, precedente |
| **D-TATEAC-2** | **A fonte do texto é o Diário Oficial do Estado, e a do link é o site do TATE.** A busca do Diário (`POST https://diario.ac.gov.br/`, campos `ano_palavra`, `paginaIni`, `palavraTipo` vazio e `palavra`) acha as edições; o `download.php` do resultado traz a edição inteira em PDF. A alternativa é instalar um programa de OCR e ler os ~690 PDFs digitalizados (~6.300 páginas, estimativa), o que daria também o relatório e o voto. As duas somam: o OCR pode vir depois, sobre os mesmos documentos. | medição, **a decidir** |
| **D-TATEAC-3** | **Duas buscas por ano, juntas:** "ACORDAM os membros" (acha 43 das 44 edições) e o nome do tribunal, "Tribunal Administrativo de Tributos Estaduais" de 2024 em diante e "Conselho de Contribuintes do Estado do Acre" até 2021 (acha a que falta, de 02/09/2021). Os termos vão **sem acento**: a busca exata com "ACÓRDÃO" devolveu zero. A edição que não traz acórdão nenhum fica anotada no cache e não é baixada de novo. | medição |
| **D-TATEAC-4** | **Identidade = (número, ano) da linha "ACÓRDÃO Nº 12/2026" do texto do Diário.** O mesmo número saiu mais de uma vez em 56 casos, quase sempre com "REPUBLICADO POR INCORREÇÃO": vale a publicação mais recente. | medição |
| **D-TATEAC-5** | **Título `Acórdão TATE/AC nº 12/2026`**, sem zeros à esquerda, como a D-TATMS-4; o "/AC" separa do TATE de PE. Os de 2020 e 2021 levam o nome do órgão que assinou: `Acórdão CONCEA/AC nº 10/2020`. O `indice.rs` já lê os dois, (2026, 12) e (2020, 10), pela regra do número antes da última barra; ganha os casos de teste. A alternativa é "TATE/AC" em todos. | precedente, **a decidir** |
| **D-TATEAC-6** | **O resumo repete a decisão como está escrita e não a traduz para a cobrança.** A decisão diz "pelo improvimento do recurso voluntário" em 652 e quase nunca o efeito: dos 142 com provimento total ou parcial, só 21 dizem o que muda ("no sentido de cancelar os juros moratórios…"). Ao lado vai quem recorreu, tirado do tipo: no voluntário, o contribuinte; no de ofício e na remessa necessária, a própria administração, por obrigação. "Provido" sozinho nunca vira "cobrança cancelada" (D-CERF-6). | medição, precedente |
| **D-TATEAC-7** | **Texto gravado:** `ementa` = o trecho em maiúsculas do começo da ementa, até o item "1.". `## resumo` = a decisão, o tipo de recurso com quem recorreu, a votação, a data da sessão, a data de publicação no Diário e os itens numerados da ementa, sem LLM, como o CERF, o CCMT e o TAT/MS. `## corpo` = o cabeçalho (número, processo, recorrente, advogado, recorrido, relator), a ementa inteira e a decisão, até "nos termos do voto do Relator". Saem o campo vazio "DATA DE PUBLICAÇÃO", a lista de quem participou, as assinaturas e o cabeçalho das páginas do Diário. O fim do corpo avisa que o relatório e o voto estão no PDF do link. | medição, precedente |
| **D-TATEAC-8** | **Os 20 acórdãos de 2020 que o Diário não traz (15 e 17 a 35) ficam de fora na 1ª rodada**, listados. 17 tratam do mesmo tema (medicamentos), 19 negam o recurso, e em 14 o mesmo processo tem outro acórdão em 2021, que está no Diário (no único lido, um pedido de reconsideração não conhecido: o mérito fica só no de 2020). O texto do site é de OCR, sem acentos ("ISENQAO", "TRIBUTARIO"). O 52/2026, só no site e em imagem, também fica de fora. | medição |
| **D-TATEAC-9** | **`link` = o PDF ou Word do acórdão no site do TATE.** O arquivo se acha pelo número e pelo ano do nome, **conferidos pelo número do processo**: 873 batem nos dois, 21 batem só no número (quase todos com um dígito trocado no processo) e 10 têm o processo sob outro número no nome, caso em que vale o processo (§4.3). Os 31 sem arquivo no site levam à edição do Diário. | medição |
| **D-TATEAC-10** | **Os nomes das partes não são gravados, como no DF (D-TARFDF-9).** No lugar deles vai o papel ("o contribuinte", "a Fazenda Pública Estadual"), e o advogado sai. O nome de uma pessoa que o texto repete vira "[NOME OMITIDO]"; o de empresa solto no texto fica. A OAB dos advogados sai com eles. O CPF completo, que aparece em 2 acórdãos, é mascarado; o CNPJ do cabeçalho, em 27, sai com a parte. | **aprovada pelo mantenedor em 25/12/2026** |
| **D-TATEAC-11** | **A leitura tem uma prova por acórdão:** cada cabeçalho "ACÓRDÃO Nº … PROCESSO Nº" tem de ter um, e só um, "ACORDAM os membros" depois dele e antes do cabeçalho seguinte. Quando não tem, a edição é relida por colunas (`kit::pdf::texto_em_duas_colunas`); se ainda não tiver, o acórdão fica de fora com o motivo. | medição |
| **D-TATEAC-12** | **Registry:** `tribunal = "TATE"`, `tribunal_nome = "Tribunal Administrativo de Tributos Estaduais do Acre"`, `prompt_acordaos = "prompts/ac-acordaos.txt"` e `acordaos` em `collections`. O prompt diz que só o cabeçalho, a ementa e a decisão estão no texto, que o inteiro teor está no link, que até 2021 o órgão era o CONCEA e que "provido" fala do recurso. O texto do MCP passa a citar o "TATE no AC". | precedente |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-ACCON-1** | **Nenhuma coleção `consultas` para a `ac` por enquanto.** A SEFAZ responde às consultas, mas não publica as respostas: nenhuma foi achada no site nem no Diário Oficial (§2.2). | medição |
| **D-ACCON-2** | **Reabrir se a SEFAZ-AC publicar.** A portaria da estrutura interna (247/2024) dá a uma unidade a tarefa de divulgar as respostas "em meio eletrônico". Vale conferir uma vez por ano a página da legislação e a busca do site. Um pedido pela Lei de Acesso à Informação é uma decisão do mantenedor. | a decidir |

## 2. Fontes avaliadas

### 2.1 Acórdãos

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Diário Oficial do Estado** (`diario.ac.gov.br`) | o cabeçalho, a ementa e a decisão de cada acórdão, em texto, em lotes de 1 a ~100 por edição | **a fonte do texto** |
| **Página do TATE** (`sefaz.ac.gov.br/2021/?page_id=19255`) | 1.362 arquivos de 2010 a 2026 numa página só, com o inteiro teor; 931 de 2020 em diante | **o link** |
| Os 70 Word de 2024 da mesma página | só a folha de rosto (cabeçalho, ementa e decisão), o mesmo que o Diário traz | não usada |
| As pautas de julgamento | as sessões marcadas, na página do TATE e no Diário | fora |

O site e o Diário mostram coisas diferentes do mesmo acórdão: o site tem o relatório e o voto, em imagem; o Diário tem a
ementa e a decisão, em texto.

### 2.2 Consultas

| Onde | O que foi visto |
| --- | --- |
| Página do serviço (`sefaz.ac.gov.br/2021/?p=442`) e a do Estado (`www.ac.gov.br/servico/consulta-tributaria`) | explicam como fazer a consulta; a resposta é um parecer técnico (Decreto 462/87). Sem lista de respostas |
| Legislação e processo administrativo no site da SEFAZ | nenhum link para pareceres ou consultas |
| Busca do site por "parecer", "solução de consulta" e "consulta tributária" (1ª página de cada) | só normas, avisos e a página do serviço |
| Diário Oficial, 4 buscas ("processo de consulta", "resposta a consulta", "Parecer DETRIB", "consulente") em 5 anos | nenhuma resposta a consulta tributária; os trechos vistos são de outros assuntos |

## 3. Acesso

- **`diario.ac.gov.br`:** PHP, páginas em ISO-8859-1, sem login nem desafio. A busca é um `POST` do formulário para a
  própria página, com 10 resultados por página, do mais novo para o mais antigo, cada um com a data, o tamanho, um
  trecho e o link `download.php?arquivo=…`. TLS 1.3, cadeia completa (Sectigo OV R36), verificada sem ajuste.
- **O `robots.txt` do Diário** proíbe `/*download` e quase todo o resto do site. Vale a regra geral D-FROTA-ROBOTS, mas
  é bom o mantenedor saber.
- **As edições vêm inteiras:** de 1 a 66 MB, 7,75 MB na mediana. As 44 somam 628 MB e baixaram em ~150 s. O servidor não
  oferece as páginas soltas.
- **`sefaz.ac.gov.br`:** WordPress. A cadeia TLS quebrada que o REGISTRO descreve parece consertada: em 25/12/2026 o
  servidor enviou o intermediário R36 certo e a verificação passou sem ajuste. O `robots.txt` veio vazio. É lento: 6
  das 268 respostas passaram dos 60 s, e as outras levaram até ~34 s.
- **Custo da 1ª coleta:** ~25 buscas, 44 edições e 1 página do TATE, ~70 requisições. As buscas vão à rede em toda
  rodada, para o ano corrente e o anterior; só as edições novas são baixadas. Em 2026 foram 10.

## 4. O acervo

### 4.1 A contagem

| Ano | Com texto no Diário | Arquivos no site | Números no site | Total de acórdãos conhecidos | Maior número |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2020 | 32 | 52 | 52 | 52 | 53 |
| 2021 | 114 | 114 | 114 | 114 | 114 |
| 2022 e 2023 | 0 | 0 | 0 | 0 | — |
| 2024 | 261 | 264 | 260 | 261 | 261 |
| 2025 | 377 | 376 | 376 | 377 | 377 |
| 2026 (até 25/12) | 154 | 125 | 125 | 155 | 156 |
| **Total** | **938** | **931** | **927** | **959** | |

- **A numeração é quase completa:** só o 16/2020 e o 18/2026 não aparecem em lugar nenhum.
- **32 números só estão no Diário:** o 154/2024, o 374/2025 e 30 de 2026. Um deles, o 129/2026, tem o arquivo no site
  com outro número no nome (§4.3).
- **O último publicado** saiu na edição de 26/11/2026; a sessão mais recente é a de 24/09/2026.
- **Da sessão ao Diário** vão 16 dias na mediana em 2024, 34 em 2025 e 126 em 2026: neste ano a publicação começou só
  em 05/08. Os julgados do fim do ano saem no ano seguinte (os de 2024 foram até 23/01/2025).
- **As edições por ano da publicação:** 3 em 2020, 6 em 2021, 9 em 2024, 16 em 2025 e 10 em 2026.
- **Três acórdãos que estão no Diário escaparam do leitor do estudo** (4/2020, 5/2020 e 154/2025) e foram achados pelo
  número do processo. As contagens do §4.2 em diante são dos outros 935.

### 4.2 Os tipos e as decisões

| Tipo de recurso | Acórdãos |
| --- | ---: |
| Voluntário | 865 |
| De ofício (ou remessa necessária) e voluntário | 22 |
| Pedido de reconsideração | 16 |
| De ofício ou remessa necessária | 11 |
| Embargos | 3 |
| Sem o tipo na decisão nem no fim da ementa | 18 |

| Resultado do recurso | Acórdãos |
| --- | ---: |
| Improvido | 683 |
| Provido | 94 |
| Não conhecido | 77 |
| Provido em parte | 48 |
| Perda do objeto | 23 |
| Outros (arquivamento sem análise do mérito e 2 sem o texto da decisão) | 10 |

- **Votação:** unânime em 880, por maioria em 53.
- **Os temas mais citados na ementa:** substituição tributária 332, antecipação 243, isenção 186, diferencial de
  alíquota 183, medicamentos 104.
- **Muitos acórdãos em série:** os 935 têm 368 começos de ementa diferentes, e a mesma ementa chega a servir a 49
  processos da mesma empresa. A busca do Auli vai trazer vários quase iguais para a mesma pergunta.

### 4.3 O nome do arquivo no site erra

- **O número no nome do arquivo nem sempre é o do acórdão.** Em 2021, do 88 ao 93 e no 43 e 44, o nome traz o processo
  de outro acórdão; o texto do próprio PDF concorda com o Diário, não com o nome. O 1 e o 2 de 2020 estão trocados.
- **4 números de 2024 têm dois arquivos** (150 a 153, o Word e o PDF), e 6 nomes fogem do padrão ("159 - …" sem o ano,
  "168 2024 …" sem o hífen).
- **Os formatos do nome:** `10-20 …` em 2020, `60 - 2021 …` de 2021 a 2025 e `AC-2026-01 - …` em 2026. O número do
  processo está em todos os 931.

## 5. O documento

### 5.1 A estrutura no Diário

1. **Cabeçalho:** "ACÓRDÃO Nº 95/2024", "PROCESSO Nº", "RECORRENTE", "ADVOGADO", "RECORRIDO", "PROCURADOR DO ESTADO",
   "RELATOR" e "DATA DE PUBLICAÇÃO", este sempre vazio. Todos os campos estão em 928 ou mais dos 935.
2. **"E M E N T A"** (935 de 935): os temas em maiúsculas, os itens numerados com a tese (928 de 935) e, no fim, o
   resultado ("5. Recurso voluntário improvido. Decisão por maioria.").
3. **"Vistos, relatados e discutidos estes autos, em que é recorrente (…), ACORDAM os membros do Tribunal
   Administrativo de Tributos Estaduais, por maioria de votos, decidem pelo improvimento do recurso voluntário, tudo nos
   termos do voto do Relator"** (931 de 935).
4. **"Participaram do julgamento…"**, o Procurador do Estado e "Sala das Sessões, Rio Branco, Capital do Estado do Acre,
   26 de agosto de 2024". A data foi lida em 928 de 935.
5. **Assinaturas** do presidente, do relator e do procurador.

O relatório e o voto não saem no Diário em nenhum dos 935.

### 5.2 O que atrapalha a leitura

- **Duas colunas em parte das edições.** Em 40 das 44 o texto simples do `pdftotext` dá um "ACORDAM" por cabeçalho, com
  poucas exceções. Em 4 (29/05/2025, 17/09/2025, 05/08/2026 e 25/09/2026) ele mistura as colunas e junta dois
  acórdãos; lidas por coluna, as 4 se resolvem. Outras têm uma coluna só, como as de 2020, e nelas a leitura por
  coluna estraga o texto. Por isso a prova da D-TATEAC-11 escolhe o modo de leitura.
- **Em 167 dos 935 o cabeçalho é uma tabela** e o texto traz primeiro todos os rótulos ("ACÓRDÃO Nº PROCESSO Nº
  RECORRENTE: ADVOGADO: …") e depois os valores, na mesma ordem.
- **A quebra de página do Diário** cai no meio do acórdão, com a data por extenso, o número da edição e "DIÁRIO
  OFICIAL".
- **Palavras coladas** em parte das edições, sobretudo na de 23/11/2020 ("CONSELHO DECONTRIBUINTESDOESTADODOACRE").
- **4 acórdãos saem sem a ementa ou sem a decisão** na leitura do estudo: 1/2020, 11/2020, 336/2025 e 373/2025. São os
  primeiros casos a olhar na implementação.

### 5.3 O tamanho

| Trecho (caracteres) | Mediana | p90 | Máximo |
| --- | ---: | ---: | ---: |
| Do cabeçalho a "nos termos do voto" | 2.342 | 4.927 | 12.947 |
| A ementa | 1.762 | 4.321 | 12.250 |

### 5.4 Os arquivos do site

| Arquivos | Páginas (mediana) | Texto |
| --- | --- | --- |
| 2020, 52 PDFs | 5 | OCR, sem nenhuma letra acentuada em 70 mil palavras |
| 2021, 114 PDFs | 7 | OCR, sem nenhuma letra acentuada em 308 mil palavras |
| 2024, 70 Word | — | digital, só a folha de rosto (mediana de 3.309 caracteres) |
| 2024 a 2026, 695 PDFs (amostra de 25) | 10 | 23 são imagem; 2, de 2025, têm texto digital com o voto |

A amostra dá, por estimativa, 1,3 GB e 6.300 páginas para os 695.

### 5.5 O que o resultado quer dizer

- **Quem recorre é quase sempre o contribuinte.** "Recurso voluntário improvido" quer dizer que a decisão de 1ª
  instância contra ele ficou de pé.
- **No recurso de ofício é o contrário.** Quando a 1ª instância cancela o auto, o processo sobe por obrigação: "pelo
  improvimento do recurso de ofício no sentido de manter integralmente a decisão recorrida que cancelou o Auto de
  Infração". Ali "improvido" é favorável ao contribuinte. São 11 só de ofício e 22 com os dois recursos.
- **A decisão de 1ª instância não vem no cabeçalho**, ao contrário do MS. Por isso o resumo não deduz a situação da
  cobrança.

### 5.6 Dados pessoais

- **A parte vem nomeada**, no texto e no nome do arquivo. Por estimativa, pelas palavras do nome, ~720 são empresas e
  ~145 são pessoas ou firmas individuais; no resto o nome não foi lido ou é a própria administração.
- **CPF completo em 2**, um deles com o estado civil e a profissão, e **CNPJ em 27**.
- **Advogados com a OAB** em 557.

## 6. Encaixe no Auli

- **Sem `Kind` novo.** O leitor de duas colunas já existe no kit (`kit::pdf::texto_em_duas_colunas`, feito para SC). O
  caso novo é escolher o modo pela prova da D-TATEAC-11.
- **O download de até 66 MB** pede um limite de bytes maior no pedido e um prazo folgado. O cache guarda o texto das
  páginas com acórdão, não o PDF, como os do TIT/SP.
- **Um coletor novo na `ac`:** `auli-scraper-ac acordaos` (`acordaos.rs`), fora do `all`, um `.md` por acórdão em
  `data/ac/docs/acordaos/`, com o `## resumo` já montado: sem sinopse por LLM.
- **Registry, prompt, aba e MCP** como o TAT/MS (D-TATEAC-12), e os casos `Acórdão TATE/AC nº 12/2026` → (2026, 12) e
  `Acórdão CONCEA/AC nº 10/2020` → (2020, 10) no teste do `indice.rs`.

## 7. Plano

1. **PR do `auli-scraper-ac acordaos`** (D-TATEAC-1 a 12), com testes sobre trechos pequenos e nomes fictícios: a edição
   de uma coluna, a de duas, a mistura das colunas, o cabeçalho em tabela, a republicação e o recurso de ofício.
2. **Validação sem rede** sobre as 44 edições já lidas: 938 acórdãos, com a lista dos que ficarem de fora.
3. **A 1ª coleta** com o AuliBot (~5 min), o pack, o restart e o deploy pelo mantenedor, e os manuais.
4. **Depois, se o mantenedor quiser o inteiro teor:** o OCR dos ~690 PDFs, num estudo à parte.

## 8. Riscos e pendências

- **A busca do Diário pode perder uma edição.** A prova é a numeração: um buraco no ano corrente é avisado na rodada.
  Hoje sobram o 16/2020 e o 18/2026.
- **O `.md` gravado não é regravado** (regra da frota), e aqui 56 de 935 acórdãos (6%) foram publicados de novo, de
  poucos dias a 9 meses depois. A rodada avisa quando uma edição nova traz um número já gravado; a troca é apagar o
  `.md` e coletar de novo.
- **A numeração de 2026 ainda cresce**: as sessões de outubro a dezembro não tinham saído até 25/12.
- **O endereço da pasta do site** (`/wp-content/uploads/2021/CONCEA/…`) é antigo; se a SEFAZ mudar o site, os links
  quebram.
- **O AuliBot não foi testado no Diário.**

## 9. Achados laterais (fora do escopo)

- **Acórdãos de 2010 a 2019 no site:** 431 arquivos, para o caso de o corte de 2020 mudar.
- **O Diário pode servir às outras coleções da `ac`:** as portarias e os decretos da SEFAZ também saem ali, em texto.
- **Súmulas do TATE:** uma norma publicada no Diário de 30/12/2025 prevê súmulas das decisões reiteradas. Nenhuma foi achada na
  página do TATE.
- **A nota do REGISTRO sobre a cadeia TLS da SEFAZ-AC** pode estar vencida (§3).
