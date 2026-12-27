# ESTUDO — Acórdãos do Conselho de Recursos Fiscais e consultas da SEFAZ-PB (coleções `acordaos` e `consultas` da entidade `pb`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, menos a D-CRFPB-9;
o coletor dos acórdãos as adota, com as mudanças do §10. A coleta foi feita em 26/12/2026, com 4.423 acórdãos e as 4
súmulas, e a árvore foi refeita no mesmo dia com as correções do fim do §10. O pack dela está na pasta de produção
desde 27/12/2026; faltam o restart e o deploy. **Órgãos:** o CRF-PB (Conselho de Recursos Fiscais, da Secretaria de
Estado da Fazenda da Paraíba) julga em 2ª instância os autos de infração do Estado, no Tribunal Pleno e em duas
Câmaras: o recurso voluntário do contribuinte, o recurso de ofício (também chamado "hierárquico") da decisão de 1ª
instância contrária à Fazenda, os embargos de declaração e o agravo. A 1ª instância é a GEJUP (Gerência Executiva de
Julgamento de Processos Fiscais). O CRF faz na Paraíba o papel do TARF no RS e no DF, do TAT em SC e no MS, do CCRF no
PR, do TIT em SP e do CONSEF na BA. Quem responde às consultas é a GET (Gerência Executiva de Tributação). **Hoje a
`pb` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** 371 requisições ao `www.sefaz.pb.gov.br` (215 em 24/12 e 156 em 25/12/2026) e 8 ao
`www4.sefaz.pb.gov.br`, com um nome de cliente genérico (`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre
elas, além de 14 páginas da listagem e 6 acórdãos que a triagem de 24/12 já tinha baixado. **A listagem foi lida
inteira (227 páginas, 4.464 entradas): os números do §4 são dela.** Os documentos são uma amostra: **82 acórdãos
distintos** (76 sorteados com semente fixa em faixas de numeração por ano, ou escolhidos por serem estranhos, e os 6
da triagem), 19 de 2020 e 10 ou 11 de cada ano de 2021 a 2026. **Os números do §5 são desses 82.** O AuliBot não foi
testado agora, porque o UA dele leva um e-mail que a sessão do Claude não envia; o coletor da `pb` já o usa neste
mesmo site, nas FAQs. Nada foi gravado em `data/`.

> **TL;DR: os acórdãos são uma fonte aberta e boa, com 4.433 acórdãos de 2020 a 2026 e o inteiro teor (ementa, decisão,
> relatório e voto). As consultas não são públicas: ficam atrás de login.**
>
> - **Uma listagem por ano no site da SEFAZ**, que também sai em RSS, com 20 por página: 235 requisições leves para ver
>   tudo. Sem login, sem desafio, cadeia TLS completa.
> - **A numeração é quase sem buracos:** em 7 anos faltam só o 408/2020 e o 485/2026.
> - **Em 2020 o texto está na própria página; do fim de 2020 em diante, num PDF anexo.** Os 63 PDFs lidos têm texto,
>   nenhum é escaneado (D-CRFPB-3).
> - **O resultado sobre a cobrança está escrito em 79 de 82:** a decisão diz se o auto de infração ficou procedente,
>   parcialmente procedente, improcedente ou nulo. O voto repete a mesma frase, e a comparação dos dois pegou um acórdão
>   com a decisão de outro processo colada por engano (D-CRFPB-7).
> - **A 1ª coleta é longa:** ~8.600 requisições, ~3,3 GB e ~5 h 35 min (estimativa). As seguintes levam ~7 min, mais 2
>   requisições por acórdão novo.
> - **O CPF aparece em 5 de 82**, 3 deles dentro da razão social de um MEI: é mascarado (D-CRFPB-9).

## 1. Decisões (propostas)

"Medição" quer dizer que a proposta saiu dos números do estudo; "precedente", que segue o que já foi aprovado em outro
estado; "a decidir", que vale o mantenedor olhar.

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CRFPB-1** | **Os acórdãos do CRF-PB de 2020 em diante entram na coleção `acordaos` da `pb`, num PR só** (scraper, registry, prompt, aba e MCP), do Tribunal Pleno e das duas Câmaras. São 4.433. O ano do corte é o do número do acórdão, não o da pasta do site. As pastas de 2014 a 2019 ficam de fora, como o corte dos outros tribunais. | precedente |
| **D-CRFPB-2** | **Fonte: a categoria "Acórdãos" da Legislação (`/legislacao/58-acordaos`), uma subcategoria por ano, lida pelo RSS dela:** `GET /legislacao/58-acordaos/401-ac-2026?format=feed&type=rss&start=<20n>`, de 20 em 20, até a página sem nenhum `<item>`. O RSS traz o título, o link e a data de postagem em ~14 KB; a página HTML traz o mesmo sem a data, em ~110 KB. Os endereços dos anos saem do menu da página de busca da Legislação (`/search-legislacao`, "Ac. 2026" → `401-ac-2026`), que ganha um por ano. **As 7 pastas vão inteiras à rede em toda rodada** (235 requisições com o menu, ~3 MB, ~7 min): há acórdão na pasta do ano errado e postagem fora de ordem (§4.3). **A alternativa** é ler só as pastas do ano corrente e do anterior (~62 requisições, ~2 min), com o risco de perder o que for postado nas mais velhas. AuliBot do coletor, 1 s entre pedidos. | medição |
| **D-CRFPB-3** | **O texto sai do PDF anexo, quando o artigo tem um; senão, da própria página.** É decidido artigo por artigo, nunca pelo ano: em 2020 a página traz o texto até pelo menos o nº 515, e o 530/2020 já é um PDF. São 1 `GET` do artigo e, com anexo, 1 do PDF, no endereço que o artigo dá: até novembro de 2026, o anexo do Joomla (`/attachments/article/<id>/`); desde dezembro, um link no meio do texto (`/images/anexos/2026/12/`). O PDF passa pelo `kit::pdf` e a página pelo `kit::html::html_para_texto`. O cache guarda o texto do PDF ou, sem anexo, o miolo da página, e não o PDF (D-CONSEF-2). | medição |
| **D-CRFPB-4** | **Identidade = (número, ano) do título na listagem; o PDF confere** (mudou na implementação, §10). A listagem é uma série quase sem buracos, com 1 erro em 4.464 títulos, e o texto das páginas de 2020 não traz o número do acórdão em 16 de 19. Nos 62 PDFs de título normal os dois batem; no outro o site escreveu "90398/2022" e o PDF diz 0398/2022. A leitura do título aceita "Nº.", "N°", zeros à esquerda e a barra dobrada ("000020//2022", 3 vezes). Se os dois divergirem, a rodada avisa, e vale o da listagem, salvo quando ele está fora da série do ano (sem o número anterior nem o seguinte), como o 90398; a rodada reconhece o que já gravou pelo id do artigo no `link`, para não pedir o "90398/2022" de novo toda vez. **30 números estão em dois ou três artigos** (31 cópias a mais): vale o artigo de id maior, o postado por último, e os outros nem são pedidos. | medição |
| **D-CRFPB-5** | **Título `Acórdão CRF/PB nº 505/2026`**, sem zeros à esquerda (o site escreve `000472/2020`, `0688/2022` e `505/2026`). "CRF/PB" é como o Conselho assina o rodapé das páginas, e separa do CCRF do PR. O índice da aba lê (2026, 505) sem mudar o `indice.rs`, pelo mesmo caminho do `Acórdão TAT/MS nº 1/2026`; ganha o caso de teste. | precedente |
| **D-CRFPB-6** | **Entram todos os tipos.** Na amostra: recurso voluntário 36, recurso de ofício 21, os dois 16, embargos de declaração 8, agravo 1. O tipo sai de quem recorre no cabeçalho ("Recorrente: GERÊNCIA EXECUTIVA DE JULGAMENTO…" é o recurso de ofício), porque a listagem não o traz. Vai para o resumo como "recurso de ofício", também quando o texto diz "hierárquico". | medição |
| **D-CRFPB-7** | **O resultado por extenso sai da decisão, nunca do "provido".** Entre "A C O R D A M" e "Intimações", o verbo com o objeto: "julgou/julgar/julgando [PARCIALMENTE PROCEDENTE] o Auto de Infração" ou "a procedência do Auto de Infração". Procedente → cobrança mantida; parcialmente procedente → mantida em parte; improcedente → cancelada; nulo → anulada. São 79 de 82. **A mesma frase no fim do voto confere:** bate em 76, falta em 2 (vale a da decisão) e diverge em 1 (§5.3). A manchete também confere, quando diz o resultado. Se uma das duas divergir da decisão, o resumo não traduz nada, repete a decisão e a rodada avisa. Quando a decisão só altera a recorrida ("alterar, quanto aos valores, a decisão que julgou parcialmente procedente o Auto", 8 de 82), vale a manchete. Sem a frase (2 embargos e 1 agravo), a "Decisão:" vem logo depois da linha do recurso. O "julgou …" da decisão recorrida só vale quando ela foi mantida; quando foi anulada, ou quando não se diz o que houve com ela, vale a manchete, e sem ela o resumo não traduz nada. Nos embargos, a frase fala do acórdão embargado e diz como a cobrança ficou; o resumo diz primeiro que são embargos. O agravo nunca diz como a cobrança ficou: ele só decide se o recurso ou a impugnação veio no prazo. | medição, precedente |
| **D-CRFPB-8** | **Texto gravado:** `ementa` = a manchete em maiúsculas (82 de 82). `## resumo` = uma linha com o resultado, o tipo do recurso, a câmara, a data da sessão e a votação; depois os parágrafos da ementa e a decisão, que traz o valor. Sem LLM, como na BA. `## corpo` = o cabeçalho, a ementa, a decisão, o relatório e o voto. Saem a moldura das páginas (§5.4), a cópia do cabeçalho e da ementa que o PDF repete antes do relatório, as assinaturas, o "Participaram do presente julgamento…", o "P.R.I." e a linha "Autuante:", com o nome do auditor. | medição, precedente |
| **D-CRFPB-9** | **Os nomes das partes e dos advogados não são gravados**, pela regra do DF (D-TARFDF-9; antes, a proposta era guardar como publicado). A linha da parte diz o papel ("Recorrente: o contribuinte", "a Fazenda Pública Estadual", "o responsável solidário"), a do advogado sai, e a GEJUP e o Conselho ficam. O nome de pessoa que a ementa, a decisão ou o corpo repetem vira "[NOME OMITIDO]", e a placa de veículo, "[PLACA OMITIDA]", pelo `kit::pessoais`; também o da parte de outro acórdão, transcrito no voto. O telefone vira "[telefone omitido]". O nome de empresa no meio do texto fica, e o de conselheiro, julgador, procurador e auditor também. O CPF vira "[CPF omitido]", pela máscara do kit, que deixa o número do processo, também de 11 dígitos. O e-mail vira "[e-mail omitido]": o do advogado traz o nome dele. | medição, user, **aprovada pelo mantenedor em 25/12/2026** |
| **D-CRFPB-10** | **`link` = a página do artigo, não o PDF.** Existe para todos (o de 2020 não tem PDF), abre sem login e mostra o botão do anexo. O nome do arquivo PDF traz o nome da parte, e a pasta dele já mudou. O endereço se acerta sozinho: com o id certo e o resto errado, o site redireciona ao endereço de hoje (testado em 1). **A data do documento é a da sessão**, lida da decisão (82 de 82), não a da pasta nem a da postagem. | medição |
| **D-CRFPB-11** | **As 4 súmulas do CRF-PB entram na mesma coleção**, com o título `Súmula CRF/PB nº 3`, como as do ES e do MS. 11 dos 82 acórdãos as citam, quase sempre a 03 (a inconstitucionalidade de lei não se julga no CRF). O texto oficial só está no Diário Oficial (nº 950, de 19/11/2019), que não tem endereço direto; a página da Portaria nº 00311/2019/SEFAZ, que as ratifica, está no site sem o anexo. Como são 4 e não mudam desde 2019, a proposta é um arquivo de texto no crate, transcrito do Diário, com o link para a página da portaria. **A alternativa** é deixá-las de fora. | a decidir |
| **D-CRFPB-12** | **Registry:** `tribunal = "CRF"`, `tribunal_nome = "Conselho de Recursos Fiscais da Paraíba"`, `prompt_acordaos = "prompts/pb-acordaos.txt"` e `acordaos` em `collections`. O prompt explica que "hierárquico" é o recurso de ofício, como ler o resultado (D-CRFPB-7), que os embargos falam de um acórdão anterior, e que o texto na internet não substitui o dos autos (o aviso é do próprio site). O texto do MCP passa a citar o "CRF na PB". | precedente |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-PBCON-1** | **A `pb` fica sem a coleção `consultas` por ora.** As respostas da GET existem, mas a única porta é uma função do SERvirtual que pede login (§5.6). Não há o que coletar, e o login não é contornado. | medição |
| **D-PBCON-2** | **O Diário Oficial não serve de fonte:** ele publica só o extrato do processo, sem a pergunta nem a resposta. | medição |
| **D-PBCON-3** | **O caminho é pedir:** um pedido à SEFAZ-PB, pela lei de acesso à informação, para publicar a "Consolidação de Consultas Fiscais" com o consulente escondido. É do mantenedor. Se a função abrir, o estudo é refeito. | a decidir |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Acórdãos na Legislação** (`www.sefaz.pb.gov.br/legislacao/58-acordaos`) | o inteiro teor, por ano e mês, de 2014 a 2026; 386 páginas ao todo, 227 de 2020 em diante | **a fonte** |
| O mesmo em RSS (`?format=feed&type=rss`) | título, link, mês e data da postagem | a listagem (D-CRFPB-2) |
| Busca da Legislação (`/search-legislacao`) | o menu com a pasta de cada ano, de 2014 a 2026 | os endereços dos anos |
| Página do CRF (`/info/2016-01-11-17-25-20/crf`) | o regimento, as pautas e links para o site antigo `legisla.receita.pb.gov.br`, que não existe mais no DNS | só navegação |
| Portaria nº 00311/2019/SEFAZ | ratifica as súmulas 01 a 04; o anexo com o texto não está na página | link das súmulas |
| Diário Oficial Eletrônico (`www4.sefaz.pb.gov.br/atf`, função `DOE_053`) | edições quase diárias, em PDF; busca só por data, até 30 dias; a de 24/12/2026 é a 2.707 | o texto das súmulas (nº 950) |
| "Consolidação de Consultas Fiscais da Gerência de Tributação" (SERvirtual) | as consultas | atrás de login (§5.6) |

## 3. Acesso

- **Joomla atrás de um Apache, sem login nem desafio.** As 371 respostas foram 200. A página da listagem levou 0,7 s em
  RSS, a do artigo 1,0 s (111 KB em média, quase tudo moldura do site) e o PDF 1,7 s (~700 KB em média).
- **TLS 1.2, cadeia completa:** `*.sefaz.pb.gov.br` ← Sectigo Public Server Authentication CA DV R36 ← Root R46. O
  coletor das FAQs da `pb` já lê este host sem âncora embutida.
- **O `robots.txt` proíbe `/images/`**, entre as pastas internas do Joomla, e os PDFs de dezembro de 2026 passaram para
  `/images/anexos/2026/12/`; antes ficavam em `/attachments/article/<id>/`. Vale a regra geral D-FROTA-ROBOTS.
- **A paginação do RSS é fixa em 20** (`limit=100` é ignorado), e a página depois da última vem com zero itens.
- **O RSS traz o nome e o e-mail do servidor que postou.** O coletor não os lê, e eles não vão para os testes.
- **O endereço do PDF tem espaço, acento e parênteses**, e vem cru no `href`: tem de ser codificado antes do pedido.

### 3.1 O custo

| Parte | Requisições | Volume | Tempo (1 s entre pedidos) |
| --- | --- | --- | --- |
| Listagem (o menu, 227 páginas e 7 vazias) | 235 | ~3 MB | ~7 min |
| Artigos (um por número) | 4.433 | ~490 MB | ~2 h 30 min |
| PDFs (menos os ~520 de 2020 com texto na página) | ~3.910 | ~2,8 GB | ~3 h |
| **1ª coleta (estimativa)** | **~8.580** | **~3,3 GB** | **~5 h 35 min** |

A rodada de atualização lê a listagem e pede só os números que ainda não têm `.md`. Em 2026 saíram ~42 acórdãos por
mês: ~7 min de listagem e ~4 min de documentos.

## 4. O acervo dos acórdãos

### 4.1 A contagem

| Pasta do ano | Categoria | Páginas | Entradas | Números distintos do ano | Faltam |
| --- | --- | --- | --- | --- | --- |
| 2020 | `285-ac-2020` | 27 | 532 | 530 | o 408 |
| 2021 | `302-ac-2021` | 36 | 717 | 711 | — |
| 2022 | `320-ac-2022` | 35 | 691 | 691 | — |
| 2023 | `348-ac-2023` | 33 | 649 | 646 | — |
| 2024 | `365-ac-2024` | 36 | 702 | 689 | — |
| 2025 | `383-ac-2025` | 31 | 605 | 662 | — |
| 2026 | `401-ac-2026` | 29 | 568 | 504 | o 485 |
| **Total** | | **227** | **4.464** | **4.433** | **2** |

- O número é a ordem no ano, uma série só para o Pleno e as Câmaras. O mais novo é o 505/2026, da sessão de
  16/12/2026, postado em 17/12.
- **O 398/2022 não falta:** é o que o site escreveu "90398/2022".
- **A coluna dos números conta pelo ano do número, não pela pasta.** Por isso 2025 tem mais números (662) que entradas
  na pasta (605).
- **Da sessão à postagem vão 15 dias na mediana** (34 no p90 e 71 no máximo, em 54 acórdãos de 2021 em diante). Em
  2020 a demora chegou a 132 dias.

### 4.2 Os repetidos

30 números aparecem em mais de um artigo: 29 em dois e o 44/2024 em três. São 11 de 2024, 6 de 2025, 4 de 2021, 4 de
2023, 2 de 2020, 2 de 2026 e 1 de 2022. Foram abertos 4 pares:

- dois com PDF (163/2023 e 440/2025), e os arquivos são idênticos byte a byte;
- dois de 2020 com o texto na página, e o mais novo traz uma correção: no 336/2020, a linha do título e outros
  retoques; no 498/2020, a lista dos conselheiros.

Em outros 2 (052/2021 e 044/2024) só o artigo foi aberto, e o PDF tem o mesmo nome nas cópias. Os outros 24 não foram
abertos. O artigo de id maior é o último postado, e a regra da D-CRFPB-4 fica com ele.

### 4.3 O que foge do padrão na listagem

- **68 entradas estão na pasta de outro ano:** 63 de 2025 na de 2026, 2 de 2022 na de 2021, 1 de 2023 na de 2022, 1 de
  2025 na de 2024 e 1 de 2026 na de 2025. Os números 1 a 60 de 2025 só estão na pasta de 2026.
- **A ordem não é a da postagem.** Há 77 inversões de id nas 7 pastas, muitas de vizinhos; em 2020, porém, acórdãos de
  agosto foram postados em dezembro e entraram no meio da lista. "Ler até achar um conhecido" perderia esses.
- **O título tem ~130 formas** ("ACÓRDÃO Nº.000531/2020 PROCESSO N° …", "ACÓRDÃO Nº 505/2026 PROCESSO Nº … - e-processo
  nº …"). Uma expressão só, que aceite a barra dobrada, lê os 4.464.

## 5. O documento

### 5.1 A estrutura

| Parte | Como começa | Na amostra |
| --- | --- | --- |
| Cabeçalho | "PROCESSO Nº", "ACÓRDÃO Nº", a câmara, "Recorrente:", "Recorrida:", "Repartição Preparadora:", "Autuante:", "Relator:" | a parte e a preparadora em 82; a câmara em 80, e nas outras 2 na decisão |
| Ementa | a manchete em maiúsculas, com os temas e o desfecho; depois os parágrafos da tese | 82 |
| Decisão | "Vistos, relatados e discutidos…" e "A C O R D A M à unanimidade e de acordo com o voto…" | 82 (num deles, "C O R D A M", sem o A) |
| Fecho | "Intimações necessárias…", "P.R.I.", a câmara e a data da sessão, as assinaturas, "Participaram do presente julgamento…" | a data e o "Participaram" em 82 |
| Relatório | a linha "RELATÓRIO" (em 2020, "Relatório") | 82 |
| Voto | a linha "VOTO"; termina com "VOTO pelo recebimento…", que repete a decisão | 82; a linha sozinha em 81 |

- **Órgãos:** Primeira Câmara 32, Segunda Câmara 31, Tribunal Pleno 19. **Votação:** unanimidade em 80, maioria em 2.
- **O voto divergente** tem título próprio em 2 de 82 ("VOTO DIVERGENTE" ou parecido) e fica no corpo.
- **Em 2 de 2020 (316 e 437) a manchete vem duas vezes:** no alto da página, antes do cabeçalho, e no lugar dela. A
  leitura começa no cabeçalho, e a cópia de cima sai.
- **Em 1 (128/2021) o alto das páginas do PDF diz "0128 /2020"**, enquanto a linha do título diz 2021. Por isso a
  identidade sai da linha "ACÓRDÃO Nº", não do alto da página.
- **O relatório cita outros acórdãos e outras datas de sessão.** A data certa é a última antes do "Participaram do
  presente julgamento"; a primeira do texto erra no 1/2022, que anula um julgamento anterior.

### 5.2 O tamanho

| Trecho | Mínimo | Mediana | p90 | Máximo |
| --- | --- | --- | --- | --- |
| O acórdão inteiro (82) | 8.567 | 22.976 | 47.640 | 90.304 |
| — os de página HTML (19) | 8.567 | 18.704 | 29.545 | 47.640 |
| — os de PDF (63) | 9.884 | 24.131 | 54.677 | 90.304 |
| A manchete | — | 281 | — | 954 |
| Os parágrafos da ementa | — | 629 | — | 1.985 |
| A decisão | 398 | 1.102 | 1.541 | 2.680 |

(caracteres). Os PDFs têm de 6 a 37 páginas (mediana 11) e de 179 KB a 1,3 MB.

### 5.3 O que o resultado quer dizer

O recurso pode ser de qualquer lado, e "desprovido" não diz o que houve com a cobrança. Nos acórdãos com um recurso só
e com a frase lida:

| Recurso | Decisão | Cobrança mantida | Mantida em parte | Cancelada | Anulada |
| --- | --- | --- | --- | --- | --- |
| De ofício | desprovido | 0 | 9 | 6 | 4 |
| De ofício | provido, no todo ou em parte | 1 | 1 | 0 | 0 |
| Voluntário | desprovido | 15 | 12 | 1 | 1 |
| Voluntário | provido, no todo ou em parte | 1 | 5 | 1 | 0 |

- **A frase da decisão dá o resultado em 79 de 82:** 78 como "julgou … o Auto de Infração" e o 409/2026 como "mantendo
  a procedência do Auto de Infração". São 47 mantidas em parte, 18 mantidas, 9 canceladas e 5 anuladas.
- **A manchete diz o mesmo em 58** ("AUTO DE INFRAÇÃO PARCIALMENTE PROCEDENTE"), e o fim do voto em 77. Serve para
  conferir, não para substituir.
- **O 200/2021 tem a decisão errada na fonte.** A manchete e o voto falam de um recurso voluntário
  desprovido e de um auto procedente; a decisão fala de um recurso hierárquico e de outro auto, julgado improcedente.
  É o caso "voluntário desprovido, cancelada" da tabela. Só a comparação com o voto o pega (D-CRFPB-7).
- **Os 3 sem a frase:** dois embargos (um anula o julgamento anterior, o outro corrige um erro material) e um agravo
  (o prazo da impugnação foi contado errado). "Nulidade" ali é do julgamento ou do termo de revelia, não da cobrança:
  a regra exige o auto de infração como objeto.
- **"Parcialmente improcedente"** aparece uma vez (398/2022) e é o mesmo que "parcialmente procedente".

### 5.4 A moldura das páginas do PDF

O alto e o pé de cada página repetem o nome da Secretaria, "ACÓRDÃO 505/2026", o número da página e o endereço do Conselho,
que teve 4 formas desde 2021. Eles caem no meio das frases da decisão. **A regra é tirar a linha que se repete no alto ou no
pé de 6 em cada 10 páginas**, com os números trocados por um só símbolo: limpa 62 dos 63 PDFs sem listar endereço nenhum, e
a decisão continua a ser achada nos 63. O que sobra é o carimbo "Documento assinado por:" de um deles, em todas as páginas,
com nome e CPF de um servidor; ele sai por uma regra própria. Na coleta inteira, 7 acórdãos juntam páginas de dois modelos, e
a moldura de um deles não chega às 6 em 10: essa sai pela forma (o endereço do Conselho, "ACÓRDÃO 505/2026" em maiúsculas).

As páginas de 2020 foram coladas do Word. Das 18 abertas, 17 têm texto dentro de tabelas, 3 têm imagens que o site
perdeu (`placeholder.png`) e 1 tem notas de rodapé com links para o computador de quem escreveu (`file:///S:/…`). O
link `file:` sai do texto.

### 5.5 Dados pessoais

- **A parte:** empresa na grande maioria. Em 10 de 82 a parte é nomeada só com o nome de uma pessoa (firma individual,
  MEI ou pessoa física), e em outros 3 com o nome e "ME" ou "EPP". O nome volta no texto 5 vezes na mediana.
- **O CPF** em 5 (D-CRFPB-9). O CNPJ em 2 e a inscrição estadual em 67, que ficam.
- **Os advogados** no cabeçalho em 13 e a OAB no texto em 19; e-mail de advogado ou contador em 4.
- **Nenhum dado de saúde** na amostra. Nenhuma ementa ou decisão dos 82 fala de IPVA ou ITCD.
- **9 falam da responsabilidade de sócios ou administradores**; o nome que aparecer sai (D-CRFPB-9).

### 5.6 As consultas

- **A porta é uma só e está fechada.** O menu do SERvirtual tem "Consultas Fiscais" → "Consolidação de Consultas
  Fiscais da Gerência de Tributação", que abre a função `LEGf_ConsultarConsolidacaoFiscalGerTrib` do sistema ATF. Sem
  sessão, ela redireciona para a página de erro "usuário não logado" e daí para o login. A triagem parou aí.
- **Na busca da Legislação não há categoria** de pareceres nem de consultas entre leis, decretos, portarias, atos,
  resoluções, editais, acórdãos e convênios.
- **O Diário Oficial publica só o extrato.** A edição de 24/12/2026 (12 páginas, a única lida para isso) traz uma
  lista de processos com número, contribuinte, assunto e decisão; um deles é "CONSULTA FISCAL", com a decisão
  "CONSULTA FISCAL COM RECURSO OBRIGATÓRIO". Nem a pergunta nem a resposta.
- **As respostas existem e são numeradas** no formato `2009.01.02.00785`. Alguns acórdãos do CRF as citam ou
  transcrevem um trecho (ao menos o 197/2020 e o 58/2023): quem perguntar por elas acha o que estiver nos acórdãos.
- **Quantas são não se sabe:** não há listagem pública que dê a conta.

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit.** O RSS é XML simples; o PDF passa pelo `kit::pdf` e a página de 2020
  pelo `kit::html::html_para_texto`. A regra da moldura (§5.4) e a máscara do CPF ficam no crate; o `sem_cpf` da BA
  passa a ter um segundo uso, e pode ir para o kit.
- **Um coletor novo na `pb`:** `auli-scraper-pb acordaos` (`acordaos.rs`), fora do `all`, um `.md` por acórdão em
  `data/pb/docs/acordaos/`, com o `## resumo` já montado: sem sinopse por LLM.
- **Registry, prompt, aba e MCP** como o CONSEF e o TAT/MS (D-CRFPB-12); o `entities.ts` regerado; o caso
  `Acórdão CRF/PB nº 505/2026` → (2026, 505) no teste do `indice.rs`.
- **Pipeline:** `auli-scraper-pb acordaos` → `scripts/build-packs.sh pb acordaos` → restart e deploy. **Sem restart
  entre a coleta e o pack:** a pasta nova sem pack impede o servidor de subir.

## 7. Plano

1. **PR do `auli-scraper-pb acordaos`** (D-CRFPB-1..12). Testes com acórdãos pequenos tirados da amostra, com nomes e
   números trocados por fictícios: uma página de 2020, uma com a manchete repetida no alto, um PDF comum, um com os
   dois recursos, embargos, a decisão que não bate com o voto, o MEI com CPF no nome e o título com a barra dobrada.
   Cada regra com o defeito reintroduzido de propósito.
2. **Validação sem rede** sobre as 227 páginas da listagem e os 82 documentos desta medição: 4.433 números, só 2
   faltando, 82 lidos, 78 com o resultado traduzido e 1 com o aviso
   de divergência; a rodada seguinte não grava nada.
3. **Depois do merge:** a 1ª coleta (~5 h 35 min) numa janela sem deploy, com a lista do que não se encaixou, o pack,
   o restart e o deploy pelo mantenedor, e os manuais (o CRF/PB na tabela dos tribunais).

## 8. Riscos e pendências

- **As regras do §5 foram medidas em 82 de 4.433 (2%).** A 1ª coleta vai mostrar formas novas, como nos outros
  tribunais. O coletor lista o que não encaixa e segue, sem adivinhar; mais de 2% do acervo sem as marcas do acórdão é
  erro.
- **O ponto exato da troca da página para o PDF** está entre o 516/2020 e o 530/2020. Não importa para a D-CRFPB-3, só
  para a conta de ~520 páginas com texto.
- **O recurso de consulta ao CRF:** a triagem viu, num resultado de busca, um acórdão que julga o recurso de um
  parecer da GET. Nenhum dos 82 é assim. Sem auto de infração, o resumo cai no "Decisão:", o que está certo; o prompt
  deve dizê-lo.
- **O `.md` gravado não é regravado**, como em toda a frota: um artigo corrigido depois da coleta fica com o texto
  velho. Hoje são 30 números repostados em 7 anos, e a rodada avisa quando o id de um número já gravado mudar.
- **Súmulas mais novas que as de 2019** não apareceram em nenhum dos 82, mas a lista de portarias não foi varrida
  atrás delas.
- **As tabelas de valores** dentro do voto saem alinhadas por espaços no `pdftotext -layout`. Em 11 dos 58 PDFs
  baixados agora há uma ou duas imagens coladas no meio do voto; nas duas que foram olhadas, uma tabela de valores e
  uma notificação do processo. Esse conteúdo se perde sem OCR, mas o valor final está escrito na decisão.

## 9. Achados laterais (fora do escopo)

- **Acórdãos de 2014 a 2019** na mesma listagem e no mesmo formato de página (~3.250 entradas, estimativa pelas 386
  páginas), para o caso de o corte de 2020 mudar.
- **O Diário Oficial Eletrônico da SEFAZ-PB** abre com uma sessão de visitante, em PDF com texto, quase todo dia: 2.707
  edições até 24/12/2026. Serve para achar portarias e o que o site não publicou.
- **O regimento interno do CRF** (Portaria nº 00080/2021/SEFAZ) e as **pautas de julgamento** estão no site.

## 10. Implementação (25/12/2026)

**O que foi feito:** o subcomando `auli-scraper-pb acordaos` (`src/acordaos.rs`, fora do `all`), 5 fixtures e o prompt
`config/prompts/pb-acordaos.txt`. O `Cargo.toml` não mudou. As D-CRFPB-1 a 11 estão no crate; da D-CRFPB-12, só o prompt:
o registry, a aba, o MCP e o teste do `indice.rs` são da integração. As 4 súmulas estão no próprio `acordaos.rs`. Nada foi
coletado do site: a validação usou os downloads do estudo.

**O resultado sem rede** (as 227 páginas da listagem, 14 delas remontadas a partir das entradas lidas do HTML, e os 82
acórdãos da amostra):

| Medida | Resultado |
| --- | --- |
| Números na listagem | 4.433; sem artigo com esse número: 408/2020, 485/2026 e 398/2022 (este é o "90398/2022") |
| Acórdãos lidos | 82 de 82, nenhum fora; com as 4 súmulas, 86 arquivos |
| Resultado da cobrança por extenso | 78: 47 mantida em parte, 18 mantida, 8 cancelada, 5 anulada |
| Só com a decisão | 4: 2 embargos, 1 agravo e o 200/2021, com o aviso da divergência |
| Data da sessão, câmara, tipo do recurso e votação | 82 de 82, iguais aos do estudo |
| Manchete | igual à do estudo em 82 de 82 |
| CPF | mascarado em 3; o de outro estava só na linha da parte, e o de mais um, no carimbo, que saem; nenhum ficou |
| Nomes | 128 trechos trocados por "[NOME OMITIDO]" em 31 acórdãos, 3 placas em 2 e os e-mails em 4 |
| Tamanho do corpo | de 8.157 a 87.886 caracteres (mediana 21.171) |
| Segunda rodada | 0 arquivos novos, 0 regravados |

Em 6 dos 82 o cache teve um pedaço montado à mão: a página do artigo dos 5 PDFs que vieram da triagem, e o PDF do 44/2024,
que é o da cópia mais velha, porque o da mais nova não foi baixado no estudo.

Cada linha dos 82 originais foi procurada no corpo gravado. As que faltam são a moldura, as assinaturas, o "Participaram…",
o autuante, os nomes e a segunda cópia do cabeçalho e da ementa. No 278/2023 e no 510/2023 essa segunda cópia é outra ementa, a do
relator vencido, e também não entra.

**O que mudou em relação ao estudo:**

- **A identidade é a da listagem** (D-CRFPB-4). Com a regra do PDF, um acórdão feito sobre o arquivo do anterior, com o
  número dele, tomaria o lugar do outro. O PDF só vale quando o número da listagem não tem vizinho na série.
- **Os anexos de dezembro de 2026** não são anexos do Joomla, e sim um link no texto, já codificado (o 476/2026 e o
  505/2026). O primeiro teste do coletor não os via.
- **A manchete também confere o resultado**, e é ela que decide quando a decisão só altera a recorrida (D-CRFPB-7).
- **As notas de rodapé depois da assinatura ficam** (o 338/2026 transcreve ali a Súmula 03).
- **O carimbo da assinatura digital** de um deles cai também no meio da página, e tem regra própria.
- **O que não se lê como acórdão é pedido de novo na rodada seguinte**: o artigo pode ter sido postado pela metade ou com o
  arquivo errado. O original fica à parte no cache, com `#recusado` no endereço, e só o `--usecache` o lê.
- **O título que não se lê** vira aviso e não para a rodada; o número em artigos de processos diferentes também avisa. Hoje
  não há nenhum dos dois.

**Os nomes** (D-CRFPB-9): os 82 acórdãos têm 15 partes nomeadas como pessoa e 13 linhas de advogado. Nenhum desses nomes
ficou nos arquivos, nem inteiro nem em pedaços de duas palavras. As sequências de nomes próprios que restam nos 82 corpos
foram listadas e lidas, e 3 corpos foram lidos inteiros. Escaparam 4 pessoas, em 4 acórdãos: um advogado citado só como
"Dr.", um responsável escrito com uma letra trocada, um motorista na linha de uma tabela e o advogado de um julgado do STJ
transcrito. O endereço dos artigos só tem o número do acórdão e o do processo (0 nomes nos 4.464 da listagem). A linha com o
nome de uma empresa só não passa pela regra dos nomes, que partia "… E CEREAIS LTDA" no "e" e tirava do texto metade do
nome, em 6 acórdãos.

**A revisão independente (26/12/2026)** leu a decisão dos 82 e comparou com o resultado gravado: nenhuma divergência. Com
frases que a amostra não tem, a leitura errava e foi corrigida: "declarar nula a decisão singular que julgou procedente o
Auto" saía como cobrança mantida, "julgar improcedente a impugnação contra o Auto", como cancelada, e "declarar nula a
intimação do Auto", como anulada. Agora ficam sem o resultado por extenso, e o resumo traz a decisão. A votação com as duas
palavras ("à unanimidade, conhecer … e, por maioria, dar provimento") também fica sem tradução. Nada mudou nos 82.

**Guardas:** param sem gravar nada o menu sem a pasta de um ano já passado, a pasta vazia, a página que não é o RSS, menos
de 4.400 números e mais de 2% (e mais de 3) sem as marcas do acórdão, contados os que já estão na árvore: sem eles, os que
nunca se leem, que voltam em toda rodada, parariam uma de poucos acórdãos novos. Com 5 acórdãos seguidos que não baixam, a
rodada não pede os outros, grava os lidos e termina em erro; ela vai do mais novo ao mais velho, para que os que nunca
baixam não impeçam os novos. O artigo que aparece em duas páginas da mesma pasta vira aviso: a ordem mudou durante a
leitura, e outro pode ter ficado de fora (nas páginas do estudo não há nenhum). A rodada interrompida continua do cache: só
a listagem é pedida de novo.

**A coleta (26/12/2026)** teve duas etapas com a rede e uma leitura só do cache:

| Etapa | Acórdãos na árvore | Fora |
| --- | --- | --- |
| 1ª rodada | 4.351, e 4.350 depois da conferência, que tirou o 322/2021 | 82: 77 sem uma das marcas e 5 que não baixaram |
| Rodadas seguintes, com a rede | 4.400 (+50) | 32 e o 322/2021 |
| Releitura do cache, com as formas novas | **4.423** (+23) | **9 e o 322/2021** |

São **4.427 arquivos, com as 4 súmulas**, e a conta fecha com os 4.433 da listagem. A conferência da 1ª rodada mudou 177
documentos. Na releitura, 84 mudaram, todos pela regra dos nomes corrigida no kit; as formas novas não mudaram nenhum. A
conferência dos 73 que entraram depois da 1ª rodada mudou 112, e nenhum mudou de resultado. As últimas correções, no fim
desta seção, mudaram 216, e a conferência delas, mais 20:

| Medida | 1ª rodada | Conferida | Releitura | Os 73 | Final |
| --- | --- | --- | --- | --- | --- |
| Acórdãos | 4.351 | 4.350 | 4.423 | 4.423 | 4.423 |
| Cobrança mantida em parte | 2.252 | 2.259 | 2.297 | 2.297 | 2.296 |
| Cobrança mantida | 834 | 831 | 841 | 841 | 839 |
| Cobrança cancelada | 475 | 478 | 489 | 489 | 489 |
| Cobrança anulada | 350 | 356 | 361 | 361 | 361 |
| Só com a decisão | 440 | 426 | 435 | 435 | 438, 16 deles com o aviso da divergência |
| Trechos trocados por "[NOME OMITIDO]" | 5.862 | 5.507 | 5.394 | 5.480 | 5.759, em 1.511 documentos |
| Telefones trocados por "[telefone omitido]" | | | | | 62, em 42 documentos |

O que a conferência da 1ª rodada achou errado e corrigiu:

- **O resultado de 5.** O 14/2020, o 262/2024 e o 277/2026 alteram uma decisão que tinha julgado o auto parcialmente
  procedente, e a manchete diz "procedente": saíam como cobrança mantida, e agora ficam sem o resultado por extenso. O
  345/2021 ("PARCIAL PROCEDENTE") passou de mantida a mantida em parte, e o 396/2023, em que a manchete e a decisão
  discordam, ficou sem ele. Outros 18 ganharam o resultado, que a decisão dizia com uma forma que a leitura não conhecia.
- **O voto divergente, que costuma ser o vencedor, faltava em 18** (de 13 mil a 61 mil caracteres cada um): ele vem antes do
  "RELATÓRIO" do relator vencido, com os títulos "RELATÓRIO DIVERGENTE", "RELATÓRIO VOTO DIVERGENTE", "VOTO DIVERGENTE" ou
  só "VOTO". O texto agora começa no primeiro deles.
- **O tipo do recurso em 71**, que o cabeçalho troca ou omite: vale o da decisão, quando a manchete não confirma o do
  cabeçalho (D-CRFPB-6).
- **A data da sessão em 8:** o 443/2026 trazia a de outra decisão, e o 13 a 17, o 49 e o 50/2021 dizem "2020" na fonte e
  ficam sem ela, com aviso.
- **O 322/2021 saiu:** o artigo dele traz o PDF do 321/2021. Entra sozinho se o site trocar o arquivo e o cache for apagado.
- **Os nomes:** um parágrafo que começa com "Recorrida:" fazia de "Lei nº", "obrigação acessória" ou "Erradicação da
  Pobreza" um nome de pessoa, e apagava a expressão no documento todo; o mesmo com "(NOVA RAZÃO SOCIAL: …)" e "(I.E.
  BAIXADA)". E um acórdão lista vendas a pessoas físicas, com o nome partido em volta do CPF: essas linhas saíram (são
  3.599; as 116 das quebras de página só saíram na conferência dos 73, abaixo).
- **O PDF com apóstrofo no nome** (`&#039;`) não baixava: eram os 5, que entraram na rodada seguinte.

**Os 32 que continuavam fora** foram abertos um a um. Em 24 o acórdão está na origem, com um deslize de forma, e 23
entraram. Neles, a decisão e o voto citam o mesmo auto de infração:

| O deslize | Acórdãos | A regra |
| --- | --- | --- |
| "PProcesso nº", "PROCESSO: 1234567890-1", "PROCESSO N1234567890-1" | 61, 157 e 496/2020; 24 e 112/2021 | sem o "Nº", só com os 11 dígitos logo depois |
| O texto não traz o número do processo (no 308, ele está colado na manchete: "título)PROCESSO Nº") | 225, 238 e 308/2020 | vale o do título da listagem, com aviso, se a decisão e o voto citam o mesmo auto |
| "Relatora CONS.ª" sem os dois-pontos, "Relatores(as):" | 19 e 126/2020; 368/2026 | o "CONS." tem de vir logo depois |
| "Conselheira Divergente:" entre a relatora e a manchete | 166 e 426/2020 | a linha faz parte do cabeçalho |
| "A C O R D A M os membros" colado na tese de cima, ou depois de "-" ou "." | 338, 356, 372 e 438/2020 | começa um parágrafo, só nas páginas |
| A decisão sem o começo ("unanimidade e de acordo com o voto…") | 34, 36 e 66/2020 | só na primeira linha depois do "Vistos" |
| A manchete sem linha vazia depois do relator | 81, 114 e 452/2022 | o relator acaba na linha que termina em ponto |

O resultado saiu da decisão em 21; o 426/2020, que anula a decisão de 1ª instância, e o 452/2022, com uma frase que a
leitura não traduz, ficam sem ele.

**A conferência dos 73 (26/12/2026)** comparou com o original, um a um, os 50 e os 23 que entraram depois da 1ª rodada. O
número, o processo, a data, o recurso, a votação, a manchete e o resultado estavam certos nos 73. O 37/2020 é mesmo o
37/2020, embora o endereço do artigo diga 38. O que estava errado, com a mesma regra passada depois nos 4.423:

- **O relatório faltava em 22 dos 73**, de 3 a 9 mil caracteres cada um: ele vem sem título, ou com o título escrito de
  outra forma, e o texto começava no "VOTO". Agora começa depois do cabeçalho. Nenhum da 1ª rodada tinha perdido o seu.
- **A câmara em 22** (o 227/2020 e 21 da 1ª rodada, quase todos de abril e maio de 2023): o cabeçalho é o modelo de outra
  câmara. Vale a que a linha da sessão e a do "Participaram do presente julgamento" dizem as duas, menos quando o cabeçalho
  diz "Tribunal Pleno": em outubro e novembro de 2023 as duas linhas erram, e votaram os sete.
- **O nome da parte escrito com outra grafia** que a do cabeçalho, ou sem um dos sobrenomes, ficava em 23, 22 deles da 1ª
  rodada. E o nome ao lado do CPF, em listas de notas de 2 acórdãos.
- **Os nomes de compradores** da lista de vendas a pessoas físicas, em 116 linhas, nas quebras de página. Os 220 nomes das
  3.599 linhas com CPF foram procurados no texto gravado: só ficam os de lojas com CNPJ.
- **Conselheiros saíam como se fossem partes** em 8, e a linha "Voto Vista:" ou "Voto Divergente:" do cabeçalho faltava em
  18.
- **O cabeçalho e a manchete repetidos** no começo do texto em 6, e a assinatura do assessor em 2.

**Os 10 de fora:**

- **8 não têm texto nem PDF na origem:** 210 e 214/2021, 382 e 481/2022, 153/2023, 55/2024, 372/2025 e 442/2026. O artigo
  só traz o aviso padrão do site, e o log diz "sem texto e sem PDF na origem". O 481/2022 e o 442/2026 têm um anexo em Word,
  que o coletor não lê, e o log diz isso também.
- **O 443/2020 fica fora de propósito:** a página traz o cabeçalho, a manchete e a decisão do 442/2020, com o relatório e o
  voto de outra empresa. Com o número do processo da listagem, a decisão de um sairia em nome do outro.
- **O 322/2021 fica fora de propósito:** o artigo traz o PDF do 321/2021.

**O voto sobre outro auto de infração.** A decisão e o voto citam os números dos autos em quase todos, e a rodada agora
compara os dois em cada acórdão. Em 5 nenhum número é o mesmo, e a rodada avisa:

| Acórdão | O que há | O resumo |
| --- | --- | --- |
| 270/2020 | a decisão e a manchete são de um auto, e o relatório e o voto, dos autos de outra empresa | **só repete a decisão**, com o aviso, como o 200/2021 |
| 200/2021 | a decisão é de outro processo, de outra empresa, e a manchete diz outro resultado | já só repetia a decisão |
| 20/2020 | a decisão é a do 19/2020 | já só repetia a decisão |
| 81/2020 | o relatório fala de outro auto do mesmo contribuinte, mas a decisão e a manchete dele concordam | fica como está: "mantida em parte" |
| 31/2020 | é o mesmo auto, com um zero a mais no número | fica como está |

O aviso sozinho não muda nada. O resultado só se cala quando a inscrição estadual da decisão e a do voto também são outras:
o voto é de outra empresa, e nada mais confirma o que a decisão diz. É o caso do 270 e do 200. O 12/2020, com o número
trocado num só lugar, não avisa, porque o outro lugar traz o certo.

**As linhas das partes.** O órgão da Fazenda escrito de outra forma ("GER. EXECUTIVA", "GERÊNCIA DE JULGAMENTO", "SECRETARIA
DE ESTADO DA FAZENDA") aparecia como "o contribuinte". A correção mudou o cabeçalho de 96 acórdãos: em 31 a linha agora diz
o órgão, em 60 aparece uma linha que faltava, com o rótulo que a leitura não conhecia, e em 5 embargos do próprio auditor
que autuou a linha diz "o autuante", e não "o contribuinte". O tipo do recurso dos 96 foi comparado com a decisão, e a
primeira linha do resumo só mudou no 83/2020, que tem os dois recursos, o de ofício e o voluntário, como o voto diz. O
resultado não mudou em nenhum.

Com isso, 77 acórdãos sem nenhuma linha da Fazenda passaram a 3. O que eles eram:

- 28 com a Fazenda escrita como "o contribuinte";
- 39 sem recorrente nem recorrida: 31 são impugnações à exclusão do Simples Nacional ("Impugnante" e "Impugnada") e 8,
  questões sobre o prazo da defesa ("Suscitante" e "Suscitado"). As duas linhas não eram gravadas, e agora são;
- 2 recursos sem nenhuma das duas linhas e 8 com uma só, quase todos com o rótulo no meio da linha de outro campo; em 3
  destes (335/2020, 268/2021 e 126/2024) a outra linha falta no cabeçalho da própria origem, e o texto fica como ela.

Nos embargos, a outra parte é o próprio Conselho, e no agravo, quase sempre (108 dos 111) o centro ou a unidade de
atendimento que recusou o recurso; as duas linhas já estavam certas.

**Sem correção:** 38 documentos começam por "Processo", porque nem o cabeçalho nem a decisão nomeiam o recurso: são as 31
impugnações e 7 das questões sobre o prazo, acima. O voto do 34/2020 acaba no meio e no 238/2020 falta um trecho, na própria
origem.

**Os dados pessoais que faltavam** saíram com regras do crate, sem mexer no kit:

- **O telefone**, com o DDD entre parênteses ou depois de "fone", "fax" ou "telefone", vira "[telefone omitido]", a marca de
  RO e RR. Uma busca por essas formas na árvore não acha mais nenhum. O e-mail partido no fim da linha também sai.
- **O nome na tela do cadastro colada no acórdão**: só o do empresário individual, que a tela diz ao lado ("EMPRESÁRIO
  (INDIVIDUAL)"). As telas de 17 acórdãos foram lidas, e as sociedades ficam.
- **A pessoa citada uma vez** sai quando o texto a apresenta: com o CPF, a OAB ou o CRC depois de outra qualificação, como
  advogado ou procurador da empresa, como dono da CNH, na firma individual ("FULANO DE TAL - ME") ou com a nota de rodapé
  colada ao nome.

As mudanças dos 216 documentos foram lidas uma a uma: só saíram pessoas, telefones e um e-mail, e nenhum conselheiro,
auditor, julgador ou procurador do Estado.

**A conferência das últimas correções** abriu os 216 originais. As partes, o tipo do recurso e o resultado dos 96 cabeçalhos
estavam certos. Também foram abertos os 66 acórdãos em que o nome da linha da parte começa como o de um órgão da Fazenda
("FAZENDA", "CENTRAL", "UNIDADE", "GERALDO"): o contribuinte e a Fazenda estão no lado certo em todos. O que estava errado, com a
mesma regra passada nos 4.423, mudou 20 documentos:

- **O resultado de 5 agravos** (431/2020, 53 e 414/2021, 225/2022 e 281/2026): o resumo dizia "cobrança mantida" ou "mantida em
  parte", que é o que a 1ª instância julgou. O Conselho só manteve a intempestividade do recurso. Agora os 111 agravos ficam
  sem o resultado por extenso.
- **O resultado que faltava em 3** (588 e 590/2024 e 253/2025), que escrevem "o Auto Infração", sem o "de": mantida em parte.
- **A moldura das páginas em 7** (430/2022, 534/2025 e 64, 76, 190, 236 e 272/2026), que juntam páginas de dois modelos (§5.4).
- **O nome de pessoa em 5:** um partido em dois parágrafos do resumo pelo carimbo da assinatura; três com o nome da parte em
  minúsculas, com uma inicial no meio ou na linha com os outros sócios; e um com o "ME" colado na palavra seguinte.

**O que nenhuma regra segura pega, e fica:** em cerca de 20 acórdãos, só o primeiro nome depois de "Sr." ou "Sra."; e, em
cerca de uma dezena, um nome inteiro sem nada que o apresente como pessoa, com a grafia muito diferente da do cabeçalho ou
de um julgado transcrito de outro tribunal. A conta é a de buscas pelo tratamento, pelo CPF, pela OAB e pelo CRC: o nome
solto, sem nenhum deles, não aparece nela. A firma individual citada como empresa ("a empresa FULANO DE TAL"), sem "ME" e
fora da linha da parte, também fica, e a que uma tabela parte em duas linhas.

**Da regra do kit, tirado a mais:** a razão social de uma empresa, sem "LTDA"; dois meses do 368/2026, escritos como um
nome; e parte do nome da relatoria num cabeçalho transcrito no 558/2025.

**Testes:** 54 no módulo (79 no crate), com documentos reduzidos e nomes, números e CPFs fictícios. Na implementação foram
reintroduzidos 32 defeitos, na revisão, mais 22, na conferência da 1ª rodada, mais 19, nas formas novas, mais 34, na
conferência dos 73, mais 28, nas últimas correções, mais 111, e na conferência delas, mais 19, um por vez. Os que passaram
ganharam um caso de teste (13)
ou mostraram um pedaço de código que não mudava nenhum documento, e que saiu (2); agora todos são pegos. `clippy` e
`rustfmt` limpos. A segunda rodada do cache não grava nada.

**O que falta:** o restart e o deploy. O pack dos 4.427 arquivos foi feito e está na pasta de produção desde 27/12/2026, e a
coleção é ligada no mesmo PR do coletor (registry, MCP, aba e documentos).
