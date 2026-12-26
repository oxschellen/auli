# ESTUDO — Soluções de Consulta da DPAF e Resoluções do Conselho de Recursos Fiscais de Roraima (coleções `consultas` e `acordaos` da entidade `rr`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar. A regra dos nomes (D-CRFRR-8 e D-RRCON-7) foi
**aprovada pelo mantenedor em 25/12/2026**.
**Órgão:** o Contencioso Administrativo Fiscal (CONAF) da SEFAZ-RR tem duas casas. O **CRF** (Conselho de Recursos
Fiscais, Câmara de Julgamento) julga em 2ª instância os autos de infração e decide os pedidos de restituição de tributo;
a decisão dele se chama **Resolução**. Faz em Roraima o papel do TARF no RS e do TAT no MS. A **DPAF** (Divisão de
Procedimentos Administrativos Fiscais) responde às consultas dos contribuintes com a **Solução de Consulta Tributária**,
o papel da GEOT em GO.
**Hoje a `rr` tem** `servicos`, sem consultas nem acórdãos.

**Como foi feito:** cerca de 300 requisições em 24 e 25/12/2026 ao `www.sefaz.rr.gov.br`, contando a triagem, com um
nome de cliente genérico (`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas. As 17 páginas de listagem (a
entrada do acervo, as duas pastas e os anos de 2020 a 2026) foram lidas inteiras: as contagens do §4 são do acervo todo.
Das consultas foram baixados todos os PDFs que não estão vazios (86). Das resoluções, 160: 132 sorteadas por ano (28,
34, 26, 16, 16 e 12, de 2020 a 2026, sem 2023) e 28 escolhidas (os 4 de 2023, 7 soltas na raiz e as de nome estranho ou
repetido). O texto saiu do `pdftotext -layout`. Das 45 resoluções escaneadas da amostra, a 1ª página foi lida na imagem.
O AuliBot não foi testado para estes PDFs, porque o UA dele leva um e-mail que a sessão do Claude não envia; o coletor
da `rr` já o usa nos serviços. Nada foi gravado em `data/`.

> **TL;DR: uma fonte só para os dois acervos, aberta e simples: uma pasta de PDFs por ano. O que falta é texto nos anos
> antigos, e a maior parte das resoluções é de pedido de restituição, não de auto de infração.**
>
> - **Resoluções:** 1.482 arquivos de 2020 a 2026, em 7 páginas sem paginação. Pela amostra, ~1.180 têm texto
>   (estimativa): tudo de 2022 em diante, quase metade de 2021 e só ~29 de 2020.
> - **De cada 10 resoluções, 9 são pedidos de restituição** de ICMS, IPVA ou ITCD (96 das 110 com texto na amostra, e as
>   45 escaneadas). Autos de infração são ~140 em todo o período (estimativa).
> - **OCR pouco acrescenta às resoluções:** as escaneadas são todas de restituição, com a mesma forma das outras.
> - **O resultado está escrito** na ementa e na decisão ("PEDIDO DEFERIDO", "julgando nulo o Auto de Infração"). Em 4 de
>   96 a decisão diz o contrário da ementa e do voto, por erro da fonte (D-CRFRR-6).
> - **2023 quase não foi publicado:** 6 resoluções, embora a numeração chegue ao menos à 179.
> - **Consultas:** 53 com texto (uma de 2022 e as outras de 2023 a 2026), 32 escaneadas e 6 arquivos vazios na origem.
>   Aqui o OCR faria falta: são respostas sobre ICMS, e somam 213 páginas.
> - **A 1ª coleta** são ~1.590 requisições, 1,4 GB e cerca de 1 h.

## 1. Decisões (propostas)

### Acórdãos (resoluções do CRF)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CRFRR-1** | **As resoluções do CRF de 2020 em diante que têm texto entram na coleção `acordaos` da `rr`**, auto de infração e pedido de restituição. São ~1.158 números (estimativa). As de restituição dizem o que o CRF exige para devolver o imposto pago em dobro ou a maior, pergunta comum no atendimento. **A alternativa** é ficar só com os autos de infração (~140, estimativa), pelo campo ASSUNTO e pela ementa. | a decidir |
| **D-CRFRR-2** | **Fonte:** o "Acervo Contencioso" (`https://www.sefaz.rr.gov.br/downloads/acervo-contencioso`), pasta `RESOLUÇÕES 2ª INSTÂNCIA`: um `GET` na pasta (`?dir=…`) e um por ano de 2020 em diante (`?dir=…%2F2026`), e um `GET` por PDF (`?file=…`). As 8 páginas vão à rede em toda rodada. Na raiz da pasta há 15 arquivos soltos; entram os 7 de 2022 em diante, dos quais 2 só existem ali (193/2022 e 165/2023). O texto de cada PDF fica em `cache/acordaos/`, e a rodada de atualização só baixa os endereços que ainda não viu. AuliBot do coletor da `rr`, 1 s entre pedidos. | medição |
| **D-CRFRR-3** | **O PDF sem texto fica de fora, sem OCR,** e a rodada o lista. O critério é o texto extraído (menos de 200 caracteres por página), não o ano. Pela amostra são ~305 arquivos (estimativa), 198 de 2020 e 107 de 2021. As 45 vistas na imagem são todas de restituição. O coletor guarda que o arquivo não tem texto, para não baixá-lo de novo. | medição |
| **D-CRFRR-4** | **Identidade = (número, ano).** O número vem do cabeçalho do texto, em duas formas: "RESOLUÇÃO Nº 190/2026" e, no modelo do SEI, "RESOLUÇÃO 247, DE 10 DE SETEMBRO DE 2024" (às vezes sem a palavra RESOLUÇÃO). É lido em 112 de 114 e confere com o nome do arquivo e a pasta em 107. Quando divergem, vale o do texto, **a não ser que outro arquivo do mesmo ano já tenha esse número no nome** (§5.3). Cópias do mesmo número viram um documento; entre versões diferentes vale a mais nova. O mesmo número com outro ano ("RESOLUÇÃO 17/2020" na pasta de 2021) fica com o ano da pasta, a não ser que o da sessão seja o do texto. | medição |
| **D-CRFRR-5** | **Título `Resolução CRF/RR nº 190/2026`**, sem zeros à esquerda. "Resolução" é o nome que o órgão usa e que se cita. O `indice.rs` já lê a forma `nº <n>/<ano>` como (2026, 190), a mesma do `Acórdão TAT/MS nº 1/2026` que está no teste; ganha só o caso novo. | precedente |
| **D-CRFRR-6** | **Resultado por extenso, com duas redações.** Na restituição: "restituição concedida", "negada" ou "concedida em parte", lido da ementa ("PEDIDO DEFERIDO", "INDEFERIMENTO DO PEDIDO", "PROCEDENTE"); o não conhecimento, a diligência e o arquivamento ficam com as palavras da fonte. No auto: "cobrança mantida", "mantida em parte" ou "auto de infração anulado", lido da decisão ("julgando parcial procedente o Auto de Infração"). **Quando a ementa e a decisão se contradizem** (4 de 96 na medição, 15 de 983 no acervo todo), vale a que o voto confirma e, se ele não o diz, a ementa; o documento avisa. "Provimento" sozinho nunca é traduzido. | medição, precedente |
| **D-CRFRR-7** | **Texto gravado:** `ementa` = o trecho de "EMENTA:" até o RELATÓRIO. `## resumo` = a linha do resultado, o tipo (restituição, recurso voluntário, recurso de ofício), o tributo, a votação, a data da sessão e a ementa, sem LLM, como no MS e na BA. `## corpo` = a sessão, o processo, o papel da parte (D-CRFRR-8) e o assunto, e daí da ementa até o fim do parágrafo da decisão ("RESOLVEM os membros…"), com o relatório e o voto. Saem o timbre, o cabeçalho e o rodapé de cada página, as assinaturas, o "Documento assinado eletronicamente", o "SALA DAS SESSÕES" e o "Termo Declaratório" da sessão por vídeo (33 de 110). | medição, precedente |
| **D-CRFRR-8** | **O nome das partes não é gravado, nem o de empresa nem o de pessoa** (a regra do DF, D-TARFDF-9, para todos os coletores novos): a linha da parte traz o papel ("o contribuinte", "a Fazenda Pública Estadual", "a Divisão de Procedimentos Administrativos Fiscais (1ª instância)", "o responsável solidário"), e com o nome saem o advogado, o CNPJ, a inscrição e o endereço do cabeçalho. O nome de pessoa que a ementa, o relatório, o voto ou a decisão repetem vira "[NOME OMITIDO]", pelo `auli_scraper_kit::pessoais`; o de empresa no meio do texto fica. Os conselheiros, procuradores e auditores que agem no cargo ficam no texto. O CPF (11 de 110), a placa, o RENAVAM e a conta bancária viram "[CPF omitido]", "[PLACA OMITIDA]" e "[número omitido]". | **aprovada pelo mantenedor em 25/12/2026** |
| **D-CRFRR-9** | **`link` = o endereço do PDF** (`…/acervo-contencioso?file=…`), como a página o escreve. Responde `application/pdf` como anexo: o navegador baixa o arquivo. **O nome do arquivo traz o nome da parte**, e o link o repete: quando a parte é uma pessoa, o `link` é a página da pasta do ano (`?dir=…%2F2026`), onde o arquivo se acha pelo número. São 213 das 1.159. | medição; o link da pessoa, **aprovado pelo mantenedor em 25/12/2026** |
| **D-CRFRR-10** | **A folha de "Retificação"** (1 na amostra, com os números trocados de três resoluções) não é uma resolução: o arquivo sem ementa e sem decisão fica de fora, com aviso. A errata na 1ª página de um arquivo (vista na triagem, em 2025) é pulada até o cabeçalho da resolução. | medição |
| **D-CRFRR-11** | **Registry:** `tribunal = "CRF"`, `tribunal_nome = "Conselho de Recursos Fiscais do Estado de Roraima"`, `prompt_acordaos = "prompts/rr-acordaos.txt"` e `acordaos` em `collections`. O prompt diz que a maioria é de restituição, que "deferido" devolve o imposto e não fala de cobrança, que quase nada de 2023 foi publicado, e como citar (`Resolução CRF/RR nº 190/2026`). | precedente |

### Consultas (soluções da DPAF)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-RRCON-1** | **As Soluções de Consulta de 2020 em diante que têm texto entram na coleção `consultas` da `rr`**, no mesmo PR das resoluções: a fonte e o leitor da listagem são os mesmos. São 53: 1 de 2022, 9 de 2023, 25 de 2024, 12 de 2025 e 6 de 2026. | medição |
| **D-RRCON-2** | **Fonte:** a pasta `CONSULTA DPAF 1ª INSTÂNCIA` do mesmo acervo, a página da pasta, uma por ano (7) e um `GET` por PDF. As 8 páginas vão à rede em toda rodada. | medição |
| **D-RRCON-3** | **As 32 em imagem ficam de fora e a rodada as lista** (8 de 2020, 15 de 2021, 8 de 2022 e a 4/2026, que foi impressa sem texto). São 213 páginas nítidas, sobre substituição tributária, DIFAL, energia e importação. Se um programa de OCR for instalado, são as primeiras a ler. Também ficam de fora os 6 arquivos de 0 byte de 2020 e a ata de sessão que está na pasta de 2023. | a decidir |
| **D-RRCON-4** | **Identidade = (número, ano) da linha "SOLUÇÃO DE CONSULTA TRIBUTÁRIA Nº 7/2024/SEFAZ/CONAF/DPAF"** (52 de 53). A de 2022 escreve "PROCESSO ESPECIAL DE CONSULTA – DECISÃO N.º 009/2022". O nome do arquivo não serve: em 34 começa pelo número do documento no SEI, em 3 não tem número e em 1 traz outro (o arquivo "2" é a 3/2024). | medição |
| **D-RRCON-5** | **Título `Solução de Consulta DPAF nº 7/2024`**, sem zeros e sem o nome do consulente, como na D-MGCON-5 e na D-PECON-5. O `indice.rs` lê (2024, 7) pela forma da `Solução de Consulta UDCR/UNERC nº 207/2026`, que já está no teste. | precedente |
| **D-RRCON-6** | **Texto gravado:** `ementa` = de "EMENTA:" até o RELATÓRIO, sem a abertura fixa "ICMS. OBRIGAÇÃO PRINCIPAL. Consulta." quando houver mais texto. `## resumo` = sinopse do LLM, como nas outras consultas. `## corpo` = da ementa até antes do "DESPACHO DECISÓRIO" (53 de 53), que só manda dar ciência e arquivar; nas 2 em que a decisão vem dentro dele, até a ciência. Saem as assinaturas e as linhas do SEI. | medição, precedente |
| **D-RRCON-7** | **O cabeçalho do consulente não é gravado:** nome, CNPJ (44 de 53), inscrição, endereço (42), e-mail (6) e telefone (3). No texto, a fonte repete o nome na abertura do relatório (24 de 53): o de pessoa vira "[NOME OMITIDO]", e o de empresa fica como publicado, como no MG e em PE. O CPF (1 de 53), o e-mail e o telefone que escaparem no corpo são mascarados. | **aprovada pelo mantenedor em 25/12/2026** |
| **D-RRCON-8** | **A resposta que não entra no mérito fica marcada.** Em 14 de 53 a ementa nega a consulta inteira ("Resposta prejudicada…", "Provimento negado com base no § 3º do art. 76 da Lei 072/94"), porque o contribuinte não expôs a dúvida com o dispositivo, já estava sob fiscalização ou repetia matéria já respondida. O corpo abre com um aviso da coleta, que a sinopse e o chat leem. "Provimento negado" numa consulta não quer dizer que o imposto é devido. | medição |
| **D-RRCON-9** | **Registry:** `prompt_consultas = "prompts/rr-consultas.txt"`, `rotulo_consulta = "Solução de Consulta"` e `consultas` em `collections`. O `link` é o do PDF, como na D-CRFRR-9. O prompt explica a D-RRCON-8, diz que a base é a Lei 072/94 e o RICMS/RR (Decreto 4.335-E/2001) da época e que as de 2020 a 2022 quase não entraram. | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Acervo Contencioso, `RESOLUÇÕES 2ª INSTÂNCIA`** | o PDF inteiro de cada resolução, por ano, de 2015 a 2026 | **a fonte dos acórdãos** |
| **Acervo Contencioso, `CONSULTA DPAF 1ª INSTÂNCIA`** | o PDF inteiro de cada solução de consulta, por ano, de 2015 a 2026 | **a fonte das consultas** |
| Acervo, `AUTO DE INFRAÇÃO DPAF 1ª INSTANCIA` e `DECISÕES 1ª INSTÂNCIA` | decisões de 1ª instância | fora: a coleção é da 2ª |
| Acervo, `ATAS 2ª INSTÂNCIA` e `PAUTA JULGAMENTO` | atas e pautas das sessões | fora (§9) |

## 3. Acesso

- **Página comum, renderizada no servidor** (Apache 2.4.69). Sem login, sem desafio, sem paginação: a pasta de um ano
  traz todos os arquivos, com o nome e o tamanho. O link é `?file=<pasta>%2F<ano>%2F<nome>.pdf`, com o nome já
  codificado.
- **TLS 1.3, cadeia completa:** `*.sefaz.rr.gov.br` ← Sectigo OV R36 ← Root R46 ← USERTrust. Não precisa de ajuste.
- `robots.txt`: 404. De todo modo vale a regra geral D-FROTA-ROBOTS.
- **Custo da 1ª coleta:** 16 páginas (~2 MB), 1.489 PDFs de resoluções (~1,33 GB) e 86 de consultas (~90 MB): ~1.590
  requisições. Cada PDF veio em 1,2 s em média (4,6 s o mais lento), então são ~59 min com 1 s entre pedidos. O texto
  fica no cache; o PDF não precisa ficar.
- **Atualização:** 16 páginas e os PDFs cujo endereço ainda não está no cache. Em 2026 saíram 180 resoluções e 7
  soluções, cerca de 4 arquivos por semana.

## 4. O acervo

### 4.1 Resoluções

| Pasta | Arquivos | Números distintos | Maior número | Faltam até ele | Com texto na amostra | Com texto (estimativa) |
| --- | ---: | ---: | ---: | ---: | --- | ---: |
| 2020 | 227 | 226 | 228 | 2 | 5 de 33 | 29 |
| 2021 | 203 | 203 | 233 | 30 | 19 de 36 | 96 |
| 2022 | 239 | 219 | 223 | 4 | 32 de 32 | 239 |
| 2023 | 4 | 4 | 4 | — | 3 de 4 | 3 |
| 2024 | 319 | 318 | 339 | 21 | 18 de 18 | 319 |
| 2025 | 310 | 309 | 357 | 48 | 18 de 18 | 310 |
| 2026 | 180 | 180 | 211 | 31 | 12 de 12 | 180 |
| **Total** | **1.482** | **1.459** | | | **107 de 153** | **1.176** |

- **O texto depende do ano e do tamanho do arquivo.** De janeiro de 2020 a agosto de 2021, o PDF com texto é quase
  sempre exportado do Word e tem menos de 800 KB; o de mais de 800 KB é a digitalização. Do nº 160/2021 em diante, o
  scanner já grava o texto. Essa regra, tirada da própria amostra, acerta nos 69 de 69 de 2020 e 2021, e dá a estimativa
  da tabela. O coletor não a usa: baixa e olha o texto (D-CRFRR-3).
- **De onde vem o texto nas 114 lidas:** do SEI em 50 (entre elas todas as resoluções de 2024 em diante), do OCR do
  scanner em 47 (quase todas de 2021 a 2023), do Word em 16 e 1 é a folha de retificação. O texto do scanner é bom no
  corpo e falha perto das assinaturas e carimbos.
- **2023 está quase todo fora:** a pasta tem as nº 1 a 4, a 165/2023 está solta na raiz e a 179/2023 está na pasta de
  2022. As outras não foram publicadas aqui. O arquivo da 4/2023 está corrompido na origem.
- **As lacunas de 2021, 2024, 2025 e 2026** (130 números) também não têm arquivo. Em 2025 e 2026 elas se concentram nos
  números mais altos, e podem ainda entrar.
- **Repetições:** 19 números de 2022 e o 189/2020 têm dois arquivos. Em 18 dos de 2022 o tamanho é o mesmo e o nome tem
  um "0" a mais; no outro (131/2022) o segundo é uma versão atualizada. Os 4 pares conferidos são iguais byte a byte.
- **A mais nova** é a 211/2026, da sessão de 23/09/2026. O PDF foi gerado em 18/11/2026.
- **Os tipos, nas 110 resoluções diferentes com texto:** 96 pedidos de restituição, 13 autos de infração e 1 folha de
  retificação. Só na amostra sorteada, os autos são 11 de 92, o que dá ~140 no período (estimativa). Nas 45 escaneadas,
  a 1ª página mostra um pedido de restituição em todas.

### 4.2 Consultas

| Pasta | Arquivos | Com texto | Em imagem | Vazios (0 byte) | Outro documento |
| --- | ---: | ---: | ---: | ---: | --- |
| 2020 | 14 | 0 | 8 | 6 | |
| 2021 | 15 | 0 | 15 | 0 | |
| 2022 | 9 | 1 | 8 | 0 | |
| 2023 | 10 | 9 | 0 | 0 | 1 ata de sessão |
| 2024 | 25 | 25 | 0 | 0 | |
| 2025 | 12 | 12 | 0 | 0 | |
| 2026 | 7 | 6 | 1 | 0 | |
| **Total** | **92** | **53** | **32** | **6** | **1** |

- **A numeração de 2023 em diante é completa:** 1 a 9, 1 a 25, 1 a 12 e 1 a 7 (a 4/2026 só em imagem). A mais nova é a
  7/2026, assinada em 23/12/2026.
- **O formato mudou em 2023:** até 2022 o título é "PROCESSO ESPECIAL DE CONSULTA Nº 7/2020" e as seções são "DA
  CONSULTA" e outras; desde 2023 é a "SOLUÇÃO DE CONSULTA TRIBUTÁRIA", feita no SEI. Os 4 de 2021 com o nome "DECISAO"
  são consultas como as outras.
- **Os temas mais citados nas 53 ementas:** crédito de ICMS (14), isenção (12), substituição tributária (9), DIFAL (7),
  exportação (6), energia (6), transporte (5) e antecipação (5).

## 5. O documento

### 5.1 A resolução

Todas seguem a mesma ordem, no Word de 2020 e no SEI de 2026:

1. **O timbre e o cabeçalho:** "RESOLUÇÃO Nº 190/2026", a sessão e a data ("SESSÃO 66ª EM: 02/09/21" ou "JULGADA NA: 98ª
   SESSÃO ORDINÁRIA DE 27/08/2026"), PROCESSO, REQUERENTE ou RECORRENTE, às vezes CNPJ e inscrição, ASSUNTO e RELATOR.
2. **"EMENTA:"**, em maiúsculas, com o tributo, o tema e, no fim, o resultado e a votação ("PEDIDO DEFERIDO – DECISÃO
   POR UNANIMIDADE DE VOTOS."). Em 6 das 110 a ementa vem antes do cabeçalho.
3. **RELATÓRIO, VOTO e DECISÃO.** A decisão é um parágrafo fixo: "RESOLVEM os membros da CÂMARA DE JULGAMENTO DO
   CONSELHO DE RECURSOS FISCAIS DO ESTADO DE RORAIMA, por unanimidade de votos, conhecer do pedido de restituição, para
   indeferi-lo, nos termos do … art. 21, da Lei 072/94, de acordo com o parecer da Procuradoria do Estado …".
4. **"SALA DAS SESSÕES …"**, as assinaturas e, em 33 das 110 (as da sessão por vídeo), o "TERMO DECLARATÓRIO" com a ata
   da reunião.

Um leitor de marcas simples achou, nas 114 lidas:

| Marca | Achada | Marca | Achada |
| --- | ---: | --- | ---: |
| número da resolução | 112 | RELATÓRIO | 111 |
| EMENTA | 110 | VOTO | 111 |
| ASSUNTO | 106 | DECISÃO, DISPOSITIVO ou CONCLUSÃO | 112 |
| data da sessão no cabeçalho | 102 | RESOLVEM (ou ACORDAM, DECIDE) | 112 |

As que mais falham são a folha de retificação e a 173/2022, em que o PDF separa as letras ("S E SSÃ O"). Quando a data
não está no cabeçalho, o fim da decisão a traz ("em Boa Vista – RR, 03 de dezembro de 2024").

**O tamanho:** 5 páginas na mediana (1 a 21) e 6,5 mil caracteres, 13,6 mil no p90 e 44,5 mil no maior. Da ementa ao fim
da decisão, 4,6 mil na mediana.

### 5.2 O que o resultado quer dizer

- **Na restituição não há cobrança em jogo:** o contribuinte pede de volta o que pagou. Nas 96: 46 concedidas, 40
  negadas, 3 em parte e 7 de outro tipo (não conhecida, em diligência, arquivada, ou ementa que o leitor não achou).
- **A fonte se contradiz em 4 de 96:** em 3, a ementa e o voto dizem "deferido" e o parágrafo da decisão traz
  "indeferi-lo", ou o contrário; na 182/2024, a ementa e o voto não conhecem do pedido, e o parágrafo o defere. O
  parágrafo é modelo copiado. Por isso a D-CRFRR-6 lê a ementa. No acervo todo o modelo copiado também é o da ementa, em
  7 dos 15 casos: aí o voto confirma o parágrafo.
- **No auto de infração, quem recorre pode ser o Estado.** O recurso de ofício sobe quando a 1ª instância cancelou o
  auto: "negar provimento ao recurso de ofício, julgando nulo o Auto de Infração" mantém o auto cancelado. Dos 13, a
  decisão diz o resultado sobre o auto em 12 (nulo, procedente ou parcial procedente); o 13º anula a decisão de 1ª
  instância e devolve o processo.

### 5.3 Quando o número diverge

Em 5 das 114 o número do texto não é o do nome ou da pasta. O caso que decide a regra é o de 2024: a retificação do
próprio CRF diz que onde se lê 193, 192 e 183/2024 leia-se 183, 182 e 182/2024. O arquivo `182_ 2024…` traz no texto o
183, que já é de outro arquivo, e o certo é o do nome. Já o arquivo `225…` traz no texto o 224/2025, que não tem outro
arquivo, e o certo é o do texto. Os outros são a 179/2023 na pasta de 2022, a 40/2024 solta na raiz com o nome sem
número e a própria retificação. O número não foi lido em 2 (uma impressa sem a barra, "1762022").

### 5.4 A solução de consulta

1. **O título** "SOLUÇÃO DE CONSULTA TRIBUTÁRIA Nº 7/2024/SEFAZ/CONAF/DPAF" e o cabeçalho: PROCESSO, CONSULENTE, CGF,
   CNPJ ou CPF, ENDEREÇO, CEP e, em algumas, e-mail e telefone.
2. **"EMENTA:"** (53 de 53): "ICMS. OBRIGAÇÃO PRINCIPAL. Consulta.", o tema e a resposta resumida, em itens numerados. A
   mediana é de ~600 caracteres.
3. **RELATÓRIO** (53, duas delas como "DA CONSULTA"), com as perguntas; **FUNDAMENTAÇÃO** (52), com a legislação
   transcrita e a resposta a cada item; **DESPACHO DECISÓRIO** (53), de rotina em 51; o local, a data e a assinatura eletrônica (53).

O texto tem 9,3 mil caracteres na mediana (3,8 mil a 42,9 mil), em 2 a 14 páginas.

### 5.5 Dados pessoais

- **Resoluções:** o nome da parte está no cabeçalho, no relatório, na decisão e no nome do arquivo. Em 110: CNPJ em 69,
  CPF em 11, menção a placa em 9, conta ou agência bancária em 9, RENAVAM em 1. Cerca de 22 têm uma parte sem marca de
  empresa no nome (contagem aproximada). O leitor não achou dado de saúde.
- **Consultas:** a fonte não esconde nada: nome, CNPJ, endereço e, em algumas, e-mail e telefone (D-RRCON-7).
- **Os conselheiros e auditores** aparecem nas assinaturas, que saem.

## 6. Encaixe no Auli

- **Um coletor novo na `rr`, com dois subcomandos:** `auli-scraper-rr acordaos` e `auli-scraper-rr consultas`, com o
  mesmo leitor da listagem. Texto pelo `kit::pdf` (poppler), mais a limpeza das linhas repetidas do SEI. Fora do `all`.
- **Sem `Kind` novo.** As resoluções saem com o `## resumo` montado, sem LLM; as consultas passam pela sinopse
  (`auli-collections rr sinopse`).
- **Registry, prompts, abas e MCP** pelas D-CRFRR-11 e D-RRCON-9; o `entities.ts` regerado; dois casos novos no teste do
  `indice.rs`.
- **Pipeline:** coletar → sinopse das consultas → `scripts/build-packs.sh rr` → restart e deploy pelo mantenedor.

## 7. Plano

1. **PR único** com os dois subcomandos, o registry, os prompts, as abas e o MCP. Testes com documentos pequenos tirados
   da amostra, com nomes e números trocados por fictícios: os dois modelos de cabeçalho, a ementa contrária à decisão, a
   cópia, o número trocado, a retificação, a consulta negada, o PDF sem texto. Os defeitos reintroduzidos de propósito.
2. **Validação sem rede** sobre os 246 PDFs desta medição: 109 resoluções e 53 soluções gravadas, e a lista do que ficou
   de fora com o motivo.
3. **Depois do merge:** a 1ª coleta com o AuliBot (~1 h), a sinopse das 53 consultas, o pack, o restart e o deploy pelo
   mantenedor, e os manuais.

## 8. Riscos e pendências

- **A estimativa de texto em 2020 e 2021** veio de uma regra conferida em 69 arquivos dos 430; o número exato, da 1ª
  coleta, está no §10.2.
- **Outras formas do cabeçalho podem aparecer** nas resoluções novas; o coletor lista o que não reconheceu, sem adivinhar.
- **O texto do scanner (2021 a 2023) tem erros** de letra, mais no fim do documento. Se a frase da decisão não for lida,
  vale o resultado da ementa.
- **A pasta pode mudar de nome ou o arquivo ser renomeado:** o link do `.md` quebra e a rodada baixa o arquivo de novo;
  a identidade (D-CRFRR-4) evita o documento dobrado.
- **OCR:** nenhum programa está instalado, e instalar é decisão do mantenedor. Faria falta para 32 consultas (213
  páginas). Nas resoluções seriam ~305 arquivos (~1.560 páginas, estimativa), todos de restituição pelo que se viu.
- **Os nomes que a regra não alcança** (D-CRFRR-8): a medida e os casos estão no §10.
- **O PDF trocado no mesmo endereço** não é baixado de novo (D-CRFRR-2), e o `.md` que já existe não muda.
- **O que está para decidir:** a restituição na coleção (D-CRFRR-1) e o OCR das consultas (D-RRCON-3).

## 9. Achados laterais

- **Decisões de 1ª instância** (`DECISÕES 1ª INSTÂNCIA` e `AUTO DE INFRAÇÃO DPAF 1ª INSTANCIA`), no mesmo acervo.
- **Resoluções e consultas de 2015 a 2019**, no mesmo formato de pasta, para o caso de o corte de 2020 mudar. Oito
  resoluções de 2019 estão soltas na raiz.
- **As atas e as pautas** das sessões do CRF.

## 10. Implementação (25/12/2026)

**O que foi feito**, no `auli-scraper-rr`, sem commit: `src/acervo.rs` (a listagem, o texto dos PDFs, a limpeza e as
máscaras, comuns às duas coleções), `src/acordaos.rs` e `src/consultas.rs`; os subcomandos `acordaos` e `consultas` no
`main.rs`; os prompts `rr-acordaos.txt` e `rr-consultas.txt`. Nenhuma dependência nova. O host já é o dos serviços da
`rr`, com o mesmo `ureq` e o mesmo AuliBot.

**Rodada sem rede**, com as 16 páginas e os 246 PDFs desta medição no cache e os outros marcados como sem texto:

| | Resoluções | Consultas |
| --- | ---: | ---: |
| Arquivos na listagem | 1.489 (e 8 de 2019, soltos na raiz) | 92 |
| PDFs baixados na medição | 160 | 86 |
| Com texto | 114 | 54 |
| Fora, com o motivo | 1 folha de retificação | 1 ata de sessão |
| Cópias do mesmo número | 4 | 0 |
| **Documentos gravados** | **109** | **53** |

- **Todas as 109 têm número, ementa, data da sessão e resultado.** 96 são de restituição: 47 concedidas, 42 negadas, 3 em
  parte, 2 não conhecidas, 1 em diligência e 1 arquivada. 13 são de auto de infração: 6 mantidos em parte, 5 anulados, 1
  mantido e 1 com a decisão de 1ª instância anulada. Em 3 a votação não é dita, porque a ementa e a decisão divergem.
- **As consultas:** 14 levam o aviso de que a DPAF não respondeu ao mérito.
- **Conferência com os originais:** um script listou, nos 162, as linhas do original que faltam no `.md`; são o timbre, o
  cabeçalho e o rodapé das páginas, o relator, as assinaturas, o termo da sessão por vídeo, o cabeçalho da consulente e o
  despacho de rotina. O começo e o fim de 16 documentos foram comparados com o original. O resultado de 43 resoluções foi
  lido ao lado da ementa e da decisão; nas outras 66 a ementa diz "PEDIDO DEFERIDO" ou "INDEFERIDO", e o script conferiu.
- **Dados pessoais:** CPF mascarado em 13 resoluções, placa em 7, RENAVAM, agência ou conta em 2. A busca por CPF, placa,
  conta, e-mail e telefone que sobrassem não achou nenhum. Nas consultas nada precisou dessas máscaras: esses dados
  estão só no cabeçalho, que não é gravado.
- **A segunda rodada não gravou nada.**

**O que mudou em relação ao estudo:**

1. A contradição entre a ementa e a decisão aparece em 4, e não em 3 (a 182/2024 é a quarta).
2. As consultas negadas são 14, e não 12. O aviso vai no alto do corpo, e não no resumo, porque o resumo é da sinopse e o
   chat só recebe o corpo.
3. O corpo da resolução começa pelas linhas do cabeçalho (sessão, processo, papel da parte e assunto), que dizem se o
   caso é de restituição ou de auto. Em 7 o assunto falta, e a ementa o diz.
4. Em 2 consultas a decisão está dentro do "DESPACHO DECISÓRIO": essa parte fica.
5. Três formas que o estudo não descrevia, achadas na conferência: a linha da ementa que começa por uma palavra do
   cabeçalho ("REQUERENTE-COMPROVAÇÃO…", na 224/2025); o título "RELATÓRIO" também acima do cabeçalho (a 57 e a 58/2025);
   e a linha "RELATÓRIO JULGADO NA: 94ª SESSÃO…" no cabeçalho (a 190/2026), que não é o relator.
6. Em cerca de 19 resoluções digitalizadas o texto do scanner corta ou embaralha as últimas palavras da decisão. O
   documento fica como está, e o resultado sai da ementa.

**Guardas:** param a rodada antes de gravar a página que não é do acervo, a pasta de um ano que falta, a listagem com
menos de 1.400 resoluções ou 85 consultas, 5 PDFs seguidos que não baixam e, com texto mas sem as marcas, mais de 5 em 100
resoluções ou mais de 5 consultas.

**Testes:** 33 novos, com documentos reduzidos e nomes e números fictícios. 35 defeitos reintroduzidos de propósito: 2
passaram na primeira vez e mostraram lacunas nos testes, corrigidas. Os números depois da revisão estão no §10.2.
`clippy`, `rustfmt` e `check-scraper-boundary.sh` limpos.

**O que falta:** a decisão sobre a D-CRFRR-1 e a D-RRCON-3 (§8), a integração (registry, MCP, abas, documentos),
regravar os `.md` (§10.2), a sinopse das consultas e os packs.

### 10.1 A regra dos nomes

Medida sobre a 1ª coleta inteira (1.155 resoluções e 53 consultas, depois do §10.3):

- **As partes:** as linhas do cabeçalho trazem ~196 pessoas, contando a firma com o nome do dono. Procurados nos documentos
  gravados o nome inteiro e cada duas palavras seguidas dele, sobram dois casos: a 336/2024, em que o texto erra letras do
  nome, e a 101/2022, em que ele separa as iniciais.
- **No texto:** 643 "[NOME OMITIDO]" em 252 resoluções e 5 em 5 consultas, contando quem o texto apresenta (sócio,
  procurador, motorista, herdeiro). CPF em 90 resoluções, placa em 39. Nenhum nome em título ou em nome de `.md`.
- **O link:** 213 das 1.155 levam à página da pasta do ano. Algumas são de empresa sem palavra de empresa no nome, que o
  kit toma por pessoa.
- **O que escapou,** em 16 documentos lidos inteiros e numa busca por "Sr.", "condutor", "sócio", "procurador" etc. em
  todos: pessoas que não são parte e que nenhum cargo apresenta (a 114/2022, a 161/2022 e a 246/2025); a firma individual
  de um terceiro (a 224/2025); a parte com erro de digitação (a 216/2024 e a 336/2024); uma palavra solta do nome (a
  86/2026 e a 219/2021); duas placas escritas com espaço e sem a palavra "placa" ao lado (a 211 e a 222/2022); e o
  endereço da parte, que o relatório repete em cerca de 5.
- **A empresa no meio do texto** fica, com o CNPJ e o endereço que o relatório repetir (a 257/2025). A linha
  "REQUERENTE:" que alguns votos repetem (a 57, a 58 e a 111/2025) leva o papel, como a do cabeçalho.

### 10.2 A revisão independente e o acervo inteiro (26/12/2026)

A 1ª coleta terminou durante a revisão, com o código de antes dela. O código revisto foi rodado sem rede sobre uma cópia
do cache:

| Resoluções | |
| --- | ---: |
| Arquivos na listagem | 1.489 |
| Em imagem, sem texto | 305 |
| Com texto | 1.184 |
| Cópias do mesmo número | 24 |
| Cópias com o número de outra (§10.3) | 4 |
| Folha de retificação, fora | 1 |
| **Documentos** (2020: 29; 2021: 97; 2022: 220; 2023: 5; 2024: 317; 2025: 307; 2026: 180) | **1.155** |

- **980 são de restituição:** 495 concedidas, 39 em parte, 377 negadas, 30 não conhecidas, 1 arquivada, 10 em diligência e
  28 com as palavras da decisão. **174 são de auto de infração:** 38 anulados, 38 mantidos em parte, 29 mantidos, 20
  cancelados, 2 com a decisão de 1ª instância anulada, 8 em diligência e 39 com as palavras da decisão. 1 é de outro
  assunto.
- **Conferência:** um segundo leitor comparou o resultado de todas com a ementa, o voto e o parágrafo da decisão, e as que
  divergiam foram lidas. Nas de auto, as que o leitor não casou sozinho também foram lidas. Dois errados passaram e
  estão corrigidos (§10.3); na 62/2022, na 93/2021 e na 267/2024 o voto diz outra coisa que a ementa e a decisão, e vale o que as duas
  dizem.
- **Perdidos e recuperados:** 12 resoluções. 6 não têm o título "RELATÓRIO" ou o escrevem "RELATÓRIO 79/SEFAZ/CAJ"; 3 com
  o número sem o ano ("RESOLUÇÃO: 301 de 22 novembro de 2024") passavam por anteriores a 2020; e 3 com o ano errado no
  texto tomavam o número de outra. Mais 7 estavam com o número ou o ano errado no título ("2/2057" na 257/2024).
- **A ementa** trazia o cabeçalho seguinte, com o nome da parte, em 11 resoluções, e as assinaturas do SEI em 12.
- **Resultados que estavam errados:** "reformar a decisão que manteve a procedência" e outras ~45 frases postas no leitor;
  "deferido para umas notas e indeferido para as demais", "parcial deferimento" e as contradições em que o voto confirma o
  parágrafo.
- **A data da sessão** só é dita quando é do ano da resolução ou do dezembro antes: em 22 a fonte erra o ano ou não a traz.
- **Sem o poppler,** a rodada baixaria tudo, não gravaria nada e terminaria sem erro: agora para na 5ª falha seguida. A
  página de um ano sem nenhum arquivo é avisada, e a consulta repetida não conta como erro de leitura.
- **Não corrigido:** o arquivo "152 153 154 155 156 157 158" de 2024 decide sete números e entra só como 152/2024; na
  244/2024 a ementa leva o relatório, que não tem título próprio.
- **Testes:** 45. Foram 104 defeitos reintroduzidos de propósito, todos pegos.

### 10.3 A conferência da 1ª coleta (26/12/2026)

Os 1.159 documentos foram lidos por programa, e, a olho, as 114 restituições de redação rara e todos os autos de infração.

- **Dois resultados estavam errados,** os dois em auto de infração. Na 69/2026 o parágrafo diz "PROCEDENTE", e a ementa e o
  voto, improcedente: vale agora o que o voto confirma, com a "[Nota da coleta: …]" que as restituições já tinham (16 no
  total). Na 103/2025 a decisão anula a de 1ª instância, e o resumo dizia o auto anulado, que é o da ementa.
- **O julgamento convertido em diligência** é dito também nos autos (8), e a frase da decisão não para mais no ponto de
  "art." e de "n°." (12).
- **Quatro arquivos são cópias** de outra resolução, com o número errado no nome: a 189/2024 (é a 188), a 5/2025 (a 4), a
  213/2025 (a 214) e a 290/2025 (a 289). Saem, com aviso; o texto certo delas não está no acervo.
- **Os nomes:** a linha "AUTORIDADE FISCAL" do cabeçalho fazia de uma frase da ementa o nome da parte (a 56 e a 68/2026);
  "Cópia de RG" e "Sócio Majoritário" passavam por nomes. Os 313 textos trocados foram lidos: as empresas sem palavra de
  empresa continuam tomadas por pessoa. Restam nomes de pessoa em cerca de 8 documentos.
- **O texto:** 3 telefones em 2 resoluções e os marcadores de lista do PDF em 8.
- **Testes:** 47 no crate; mais 14 defeitos reintroduzidos de propósito, todos pegos.
- **As árvores já estão regravadas** com este código; a segunda rodada não gravou nada.
