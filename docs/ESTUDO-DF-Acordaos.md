# ESTUDO — Acórdãos do Tribunal Administrativo de Recursos Fiscais do Distrito Federal (coleção `acordaos` da entidade `df`)

**Data:** 2026-12-24. **Estado:** as decisões do §1 foram aprovadas pelo mantenedor em 24/12/2026 e estão
implementadas no PR do `auli-scraper-df acordaos` (§10).
**Órgão:** o TARF/DF (Tribunal Administrativo de Recursos Fiscais, da Secretaria de Economia do DF) julga em 2ª
instância os processos tributários do DF: o recurso voluntário contra o lançamento, o reexame necessário da decisão de
1ª instância contrária à Fazenda, o recurso de jurisdição voluntária contra o indeferimento de um pedido do
contribuinte (isenção, imunidade, restituição, regime especial), os embargos de declaração e, no Pleno, o recurso
extraordinário contra a decisão de uma câmara. Faz no DF o papel do TARF no RS, do TAT em SC e no MS, do CCRF no PR, do
TIT em SP, do CCMG em MG, do TATE em PE, do CCMT em MT e do CERF no ES.
**Hoje a `df` tem** `servicos` e `faqs`, sem consultas nem acórdãos. A triagem de 24/12 achou as Soluções de Consulta
da COTRI só em sites que republicam o DODF (§9).

**Como foi feito:** 413 requisições HTTP em 24/12/2026, com um nome de cliente genérico (`estudo-probe/1.0`), uma por
vez e com 1 s ou mais entre elas, e 3 apertos de mão TLS para ver as cadeias. 410 foram ao
`www.receita.fazenda.df.gov.br`: as 21 listas inteiras (3 órgãos × 7 anos, de 2020 a 2026), 50 pedidos para entender
a lista e a contagem, 337 páginas de acórdão (1 da triagem e 168 de amostra, estas pedidas duas vezes por um erro meu
de gravação local na 1ª volta), o `robots.txt` e a raiz. 3 foram ao portal do TARF (`tarf.economia.df.gov.br`: a página inicial, a
de acórdãos e a de súmulas). **As contagens do §4 são das listas inteiras (4.039 acórdãos); as do §5 são de uma
amostra de 168 páginas, 8 por órgão e ano**, sorteadas com semente fixa. O AuliBot não foi testado nestes endereços,
porque o UA dele leva um e-mail que a sessão do Claude não envia; o coletor da `df` já o usa no
`www.receita.fazenda.df.gov.br` (serviços e FAQs). Nada foi gravado em `data/`.

> **TL;DR: fonte aberta, com 4.039 acórdãos de 2020 a 2026, cada um na sua página. A lista sai inteira com 1 pedido
> por órgão e ano. O texto é o publicado no DODF: cabeçalho, ementa e decisão, sem o relatório e o voto.**
>
> - **Três órgãos com numeração própria:** a 1ª Câmara (1.041), a 2ª Câmara (999) e o Tribunal Pleno (1.999). A
>   identidade é (órgão, número, ano), que a própria URL traz (D-TARFDF-3).
> - **A coleta inteira são ~4.060 pedidos** (21 listas e uma página por acórdão), ~220 MB e de 70 a 100 min na 1ª vez.
>   Nas seguintes, só as 21 listas e os acórdãos novos (D-TARFDF-2).
> - **A lista do ano não fecha:** da sessão ao DODF vão 65 dias na mediana e até 3,4 anos, e 1 em cada 10 acórdãos
>   sai no ano seguinte ao do seu número. Todas as listas vão à rede em toda rodada.
> - **O resultado sobre a cobrança quase nunca está escrito:** a ementa fecha no recurso ("Recurso Voluntário
>   conhecido e desprovido") em 83% da amostra e diz o resultado do lançamento em 2 de 167. Não se traduz nada
>   (D-TARFDF-7).
> - **Dado de saúde de pessoa nomeada:** 14 de 167 são pedidos de isenção de IPVA por deficiência, com o nome da pessoa
>   e a condição (autismo, visão monocular, um CID). A D-TARFDF-9 propõe não gravar os nomes das partes.
> - **9 súmulas vigentes** numa página do portal do TARF: entram junto (D-TARFDF-10).

## 1. Decisões (aprovadas em 24/12/2026)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-TARFDF-1** | **Os acórdãos do TARF/DF de 2020 em diante entram na coleção `acordaos` da `df`, num PR só** (scraper, registry, prompt, aba e MCP), como o CERF/ES e o TAT/MS. São 4.039. O ano do corte é o do número do acórdão (o filtro do próprio site), não o do julgamento: o 1/2026 da 1ª Câmara foi julgado em 04/11/2025. Os de antes de 2020 (604 numerados em 2019, 589 em 2010) ficam de fora, como o corte de 2020 dos outros tribunais. | precedente, medição |
| **D-TARFDF-2** | **Fonte:** a consulta de acórdãos da Receita do DF. A lista é `GET …/aplicacoes/tarf/TelaSaidaListaAcordaos.cfm?FromRec=1&NumeroResultados=1000&TipoRecurso=0&CamaraAcordao=<1,2,P>&NumeroAcordaoAno=<ano>`, um pedido por órgão e ano, de 2020 ao ano corrente (21 hoje; o maior, o Pleno de 2021, tem 397 linhas e 450 KB). O acórdão é `…/TelaSaidaAcordao.cfm?Camara=<1,2,P>&Acordao=<n>&AnoAcordao=<ano>`. **Pelo curl do kit** (`kit::http::get_via_curl`), como os serviços da `df`: o host derruba o `ureq` (WAF por impressão TLS). AuliBot, 1 s entre pedidos. **As listas vão à rede em toda rodada** (o ano anterior, e às vezes três anos atrás, ainda recebe acórdãos); a página do acórdão só é pedida para o que ainda não está na árvore, e o cache guarda só o trecho do acórdão (~4 KB, não os 56 KB da página com o menu do site), para o `--usecache`. | medição, precedente |
| **D-TARFDF-3** | **Identidade = (órgão, número, ano) da URL do acórdão**, conferida com o título da página ("ACÓRDÃO DA 1a. CÂMARA No. 173 / 2024", "ACÓRDÃO DO TRIBUNAL PLENO No. 97 / 2026"); se não bater, é erro. A numeração é de cada órgão: o 173/2024 existe nos três. **A lista é conferida com a contagem que ela mesma anuncia** ("1 a 397 de 397 encontrado(s)"); os buracos na numeração não são guarda, porque há números fora da sequência que existem (o 267/2021 da 1ª Câmara, com o 117 como último da série) e números que não foram publicados (§4.1). | medição |
| **D-TARFDF-4** | **Título `Acórdão TARF/DF 1ª Câmara nº 173/2024`, `Acórdão TARF/DF 2ª Câmara nº 86/2022` e `Acórdão TARF/DF Pleno nº 97/2026`**, sem zeros à esquerda, como o `Acórdão CERF 2ª Câmara nº 288/2026` do ES. O "/DF" separa do TARF do RS, que é o padrão do registry. O índice da aba lê (2024, 173) sem mudar o `indice.rs`, que ganha os casos de teste. | precedente |
| **D-TARFDF-5** | **A página que repete o acórdão vira um documento:** quando um acórdão julga dois ou três recursos juntos (o voluntário e o reexame necessário do mesmo processo), a página traz o acórdão inteiro uma vez por recurso, e as cópias diferem só na linha "Recurso". Na amostra são 6 de 168 (3,6%; ~145 no acervo). O documento lista os recursos ("Recurso Voluntário nº 82/2025 e Reexame Necessário nº 51/2025"). Cópias que diferem em outra linha são erro. | medição |
| **D-TARFDF-6** | **Entram todos os tipos.** Na amostra: recurso voluntário 70, recurso de jurisdição voluntária 33, embargos de declaração 27, reexame necessário 20, recurso extraordinário 16, recurso contra decisão do presidente 1 (de 167). O formulário do site lista mais cinco (pedido de avocação, recurso especial, recurso de ofício, recurso de ofício ao Pleno, reexame necessário ao Pleno), e o último aparece numa das páginas repetidas. O tipo vai para o resumo. | medição |
| **D-TARFDF-7** | **Sem resultado por extenso.** A ementa fecha no recurso ("Recurso Voluntário conhecido e desprovido", "Recurso de Jurisdição Voluntária conhecido e provido") em 139 de 167, e diz o que houve com o lançamento em 2. "Provido" e "desprovido" falam do recurso, e o recurso pode ser do contribuinte ou da Fazenda (§5.3): traduzir sem saber o lado inverte a resposta. O resumo diz **quem recorreu** ("do contribuinte" ou "da Fazenda Pública", lido da linha "Recorrentes") e traz a decisão como está; o prompt explica como ler o provimento em cada tipo. Precedente: "provido" nunca é traduzido sozinho (D-CERF-6, D-TATMS-6). | medição, precedente |
| **D-TARFDF-8** | **Texto gravado:** `ementa` = a manchete em maiúsculas da ementa (os temas, até a 1ª frase em texto corrido); quando a ementa não tem manchete, a 1ª frase. `## resumo` = uma linha com o tipo do recurso e quem recorreu, o órgão, a votação e as datas de julgamento e de publicação, e depois a ementa inteira e a decisão, sem LLM, como o CERF e o TAT/MS. `## corpo` = o cabeçalho (processo, recurso, partes conforme a D-TARFDF-9, representante da Fazenda, relator, datas), a ementa e a decisão. Saem o menu e o rodapé do site, as assinaturas, o aviso "Somente produzem efeito legais os textos publicados no D.O.D.F." e a nota "(Publicado no DODF nº …)" do fim da decisão, que está em 97 de 167; a data de publicação vem do campo "Data da Publicação", que todas têm. | medição, precedente |
| **D-TARFDF-9** | **Os nomes das partes e dos advogados não são gravados:** "Recorrentes" e "Recorridas" viram "o contribuinte" ou "a Fazenda Pública do Distrito Federal", e a linha "Advogado" sai. **Esta é a decisão que muda o precedente** (D-CERF-8 e D-TATMS-8 guardam a parte como publicada). O motivo: 14 dos 167 da amostra (8%, ~340 no acervo) são pedidos de isenção de IPVA ou ICMS por deficiência, com o nome da pessoa e a condição de saúde (autismo, visão monocular, "artrite reumatóide CID 10: M05"). Dado de saúde é dado sensível na LGPD (art. 11). Cerca de 35 dos 167 nomeiam uma pessoa física. O nome não ajuda a achar a tese. A amostra não o repete na ementa nem na decisão (0 de 167), mas o acervo inteiro repete o de pessoa física em 31 acórdãos: ali ele vira "[NOME OMITIDO]" (§10). O relator, o procurador e os conselheiros citados na decisão ficam, como agentes públicos. **A alternativa** é guardar como publicado, como o ES e o MS. | medição, user |
| **D-TARFDF-10** | **As 9 súmulas vigentes do TARF entram na mesma coleção**, lidas da página de súmulas do portal do TARF (`tarf.economia.df.gov.br/jurisprudencia/sumulas`, 1 pedido), com o título `Súmula TARF/DF nº 12/2025` (número e ano, como o site as escreve e como o `Súmula CERF nº 004/2015` do ES) e o link para a página. São as de nº 1 a 5, 8, 10, 11 e 12; as 6, 7 e 9 estão canceladas ou revogadas e ficam de fora. Estão fora do corte de ano, como as do CERF e do TAT/MS. O `## corpo` traz o enunciado, a referência, os precedentes e a indexação. | medição, precedente |
| **D-TARFDF-11** | **`link` = a página do acórdão** (`TelaSaidaAcordao.cfm?Camara=1&Acordao=173&AnoAcordao=2024`): cada acórdão tem endereço próprio e estável, sem login. | medição |
| **D-TARFDF-12** | **Registry:** `tribunal = "TARF"`, `tribunal_nome = "Tribunal Administrativo de Recursos Fiscais do Distrito Federal"`, `prompt_acordaos = "prompts/df-acordaos.txt"` e `acordaos` em `collections`. O prompt explica a jurisdição voluntária, o reexame necessário, o recurso extraordinário ao Pleno, como ler o provimento (D-TARFDF-7), que só a ementa e a decisão são publicadas e os tributos do DF (ICMS, ISS, IPTU/TLP, IPVA, ITBI, ITCD). O texto do MCP passa a citar o "TARF no DF". | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Consulta de acórdãos da Receita** (`www.receita.fazenda.df.gov.br/aplicacoes/tarf/`) | a lista por órgão e ano, e uma página por acórdão com o texto publicado no DODF | **a fonte** |
| Portal do TARF (`tarf.economia.df.gov.br`, Liferay) | a página "Consultar Acórdãos", que só embute o formulário da Receita; súmulas, boletins de jurisprudência, regimento | as súmulas (D-TARFDF-10) |
| Boletins de jurisprudência (PDFs no portal do TARF) | acórdãos escolhidos, por tema | fora: são uma seleção dos mesmos acórdãos |
| Soluções de Consulta da COTRI | a resposta da Receita às consultas formais, ~20 a 30 por ano | fora (§9) |

O formulário da página "Consultar Acórdãos" do portal é enviado, por script, ao `TelaSaidaListaAcordaos.cfm` da Receita
(ao `mobile.receita…` num celular). Nenhum acórdão tem PDF: a página da Receita é o texto.

## 3. Acesso

- **`www.receita.fazenda.df.gov.br`:** ColdFusion (`.cfm`), o mesmo servidor da Carta de Serviços que o coletor da `df`
  já lê. Sem cookie, sem desafio, sem login. TLS com cadeia completa (o curl verifica sem ajuste). É o host cujo WAF por impressão
  TLS derruba o `ureq` nos serviços (`df.rs`); o curl passa.
- **A lista aceita GET e POST** com os mesmos campos, e `NumeroResultados=1000` traz tudo numa página (o padrão é 10 por
  página, com links "Próxima"). O filtro `TipoRecurso` sozinho não filtra nada (devolveu os 675 de 2024); só vale com o
  número do recurso.
- **Tempos:** a maior lista (397 linhas) levou 0,9 s. A página do acórdão tem ~56 KB, dos quais ~4 KB são o acórdão; o
  resto é o menu do site, com a lista de todos os serviços da Carta.
- **`tarf.economia.df.gov.br`:** Liferay. **A cadeia TLS está errada:** o servidor manda o intermediário R12 da Let's
  Encrypt, mas a folha foi emitida pelo YR2, que não vem. O curl e o OpenSSL recusam ("unable to verify the first
  certificate"); o navegador passa porque busca o intermediário certo pelo AIA. É o mesmo defeito do AC (intermediário
  errado), resolvido lá embutindo o intermediário certo como âncora no `ureq`. Só as súmulas vêm desse host.
- **`robots.txt` da Receita:** `Allow: /`. De todo modo vale a regra geral D-FROTA-ROBOTS.

## 4. O acervo

### 4.1 A contagem

| Ano do número | 1ª Câmara | 2ª Câmara | Pleno | Total |
| --- | --- | --- | --- | --- |
| 2020 | 142 | 119 | 206 | 467 |
| 2021 | 118 | 116 | 397 | 631 |
| 2022 | 100 | 86 | 250 | 436 |
| 2023 | 165 | 123 | 297 | 585 |
| 2024 | 171 | 178 | 326 | 675 |
| 2025 | 187 | 226 | 281 | 694 |
| 2026 | 158 | 151 | 242 | 551 |
| **Total** | **1.041** | **999** | **1.999** | **4.039** |

- **Cada acórdão aparece uma vez** nas 21 listas (4.039 chaves distintas), e a lista sem órgão ("Escolha aqui a
  Câmara") de 2024 traz os mesmos 675 dos três órgãos: não há um quarto órgão.
- **Os buracos na numeração** (números entre 1 e o maior que não estão na lista): de 1 a 5 por órgão em 2022 a 2025.
  Em 2020 e 2021 são mais (25, 21 e 62 em 2020; 202, 11 e 26 em 2021), e parte vem de **números fora da série**: a 1ª
  Câmara de 2021 vai de 1 a 117 com 5 buracos e depois tem só 155, 160, 198, 267, 268 e 320. O 267 existe (um recurso
  de jurisdição voluntária de 2020, julgado em 05/07/2021); o 155 foi julgado em 04/12/2019. O site não diz se os
  números do meio existem e não foram publicados ou se a série saltou.
- **2026 ainda está entrando:** a 1ª Câmara tem 158 acórdãos e números até 171 (e um 264), porque os julgados de
  novembro e dezembro saem no DODF de janeiro em diante.
- **Da sessão ao DODF vão 65 dias na mediana** (22 no p10, 289 no p90, 1.255 no máximo, na amostra), e 17 dos 168
  saíram no ano seguinte ao do número. Por isso todas as listas, não só a do ano corrente, vão à rede (D-TARFDF-2).

### 4.2 Os tipos e as decisões

(Amostra de 167 páginas lidas; a 168ª é a do 267/2021, contada à parte por não ter a linha "Processo".)

| Tipo (linha "Recurso") | Na amostra | Quem recorre |
| --- | --- | --- |
| Recurso Voluntário | 70 | o contribuinte (69) |
| Recurso de Jurisdição Voluntária | 33 | o contribuinte (33), contra o indeferimento de um pedido |
| Embargos de Declaração | 27 | o contribuinte (27) |
| Reexame Necessário | 20 | a Fazenda Pública (19), de ofício |
| Recurso Extraordinário (ao Pleno) | 16 | o contribuinte (15) |
| Recurso Contra Decisão do Presidente | 1 | o contribuinte |

- **Votação:** "unanimidade" em 162 e "maioria" em 50 (as duas no mesmo acórdão em 45, quando a preliminar e o mérito
  são votados à parte); 10 com voto de desempate.
- **A decisão** começa por "Acorda a 1ª Câmara do TARF, à unanimidade, em conhecer do recurso, para … negar-lhe
  provimento …". Na amostra: negar provimento 77, dar provimento parcial 37, dar provimento 16, não conhecer 10; ~15 negam
  provimento com um "parcial" no meio (conhecimento parcial do recurso, redução da multa de ofício, voto vencido que
  dava provimento parcial); o resto mistura nulidade, embargos e mais de um recurso. O voto vencido vem escrito ("Foram
  votos vencidos os dos Cons. …").
- **Tributos** na abertura da ementa: ICMS 96, IPVA 11, ISS 6, IPTU 3, ITBI 3, ITCD 3, TLP 1; o resto abre por
  "EMBARGOS DE DECLARAÇÃO", "PROCESSUAL" ou "AUTO DE INFRAÇÃO".
- **Súmulas citadas** em 15 de 167, do TARF e do STJ (a 166 e a 555 do STJ, por exemplo).

### 4.3 O que foge do padrão

- **A página repetida por recurso** (D-TARFDF-5): 5 com duas cópias e 1 com três.
- **A linha "Processo" falta** no 267/2021 da 1ª Câmara: o cabeçalho começa em "Recurso". A leitura não pode esperar o
  processo como primeira linha.
- **"Advogado : Não identificado."** em 31 de 167.
- **A nota "(Publicado no DODF nº 18, de 27/01/2025, pág. 9)"** no fim da decisão está em 97 de 167; o campo "Data da
  Publicação" está em todas.
- **O menu do site** tem texto com codificação dupla ("ServiÃ§os"); o acórdão, não (0 de 168).

## 5. O documento

### 5.1 A estrutura

Cada página traz o acórdão numa tabela de impressão, em parágrafos `<p>Rótulo : <b>valor</b></p>`:

1. **Cabeçalho**, um campo por linha: "Processo Nº" (falta em 1), "Recurso" (o tipo e o número do recurso:
   "Recurso Voluntário - 159/2022"), "Recorrentes", "Advogado", "Recorridas", "Representante da Fazenda" (o procurador),
   "Relator", "Data do Julgamento" e "Data da Publicação" (por extenso: "10 de Dezembro de 2024").
2. **Título** centrado: "ACÓRDÃO DA 1a. CÂMARA No. 173 / 2024" ou "ACÓRDÃO DO TRIBUNAL PLENO No. 97 / 2026".
3. **Ementa:** um parágrafo "EMENTA : …" com a manchete em maiúsculas (os temas separados por ponto) e a tese em texto
   corrido, às vezes em itens numerados (32 de 167), fechando no recurso.
4. **Decisão:** um parágrafo "DECISÃO : Acorda a … Câmara do TARF, …", com os conselheiros ausentes e substitutos e,
   em 97, a nota de publicação no DODF.
5. **Assinaturas** (presidente e relator ou redator) numa tabela, e o aviso "Somente produzem efeito legais os textos
   publicados no D.O.D.F.".

O relatório e o voto não são publicados nesta página, nem em outra que se tenha achado.

### 5.2 O tamanho

| Trecho | Mediana | p90 | Máximo |
| --- | --- | --- | --- |
| O acórdão inteiro (cabeçalho, ementa, decisão) | 2.306 | 3.846 | 10.413 |
| A ementa | 1.161 | 2.439 | 5.935 |
| A decisão | 438 | 745 | 1.492 |
| A manchete (em 116 de 167 recortáveis por uma regra simples) | 133 | — | 494 |

(caracteres). É pouco texto para um resumo por LLM: o resumo montado (D-TARFDF-8) leva quase tudo.

### 5.3 O que o provimento quer dizer

- **No recurso voluntário**, quem recorre é o contribuinte: "desprovido" quer dizer que o lançamento ficou.
- **No reexame necessário**, a decisão de 1ª instância contrária à Fazenda sobe de ofício: "desprovido" quer dizer que
  a cobrança **continua cancelada** (no todo ou na parte reexaminada).
- **Na jurisdição voluntária** não há cobrança: o contribuinte pediu uma isenção, uma imunidade, uma restituição ou um
  regime especial, e o pedido foi negado. "Provido" quer dizer que o pedido foi aceito.
- **Nos embargos**, "acolhidos" ou "rejeitados" fala do esclarecimento do acórdão anterior, não do mérito.
- **O cabeçalho não traz a decisão de 1ª instância** (o TAT/MS traz). Sem ela, não dá para dizer se o lançamento ficou
  inteiro ou em parte; por isso a D-TARFDF-7 não traduz e diz quem recorreu.

### 5.4 Dados pessoais

- **A parte:** empresa na maioria; pessoa física em ~35 de 167; a Fazenda Pública como recorrente nos reexames (19) e
  como recorrida nos demais.
- **Dado de saúde de pessoa nomeada** em 14 de 167, todos recursos de jurisdição voluntária julgados no Pleno: isenção
  de IPVA (ou de ICMS na compra do carro) para pessoa com deficiência, com a condição descrita ("AUTISTA", "VISÃO
  MONOCULAR", "DEFICIENTE FÍSICO", "artrite reumatóide CID 10: M05"). O site e o DODF publicam assim (D-TARFDF-9).
- **Os advogados**, com a OAB, em 113 de 167; "Não identificado" em 31.
- **Nenhum CPF nem CNPJ** no texto (0 de 167). O número do processo está no cabeçalho.
- **O nome da parte não aparece fora do cabeçalho na amostra:** a ementa e a decisão dizem "a recorrente" (0 de 167
  repetem o nome). No acervo inteiro aparece (§10).
- Os conselheiros aparecem no relator, na decisão (ausentes e substitutos) e nas assinaturas; o procurador, no
  "Representante da Fazenda".

### 5.5 As súmulas

A página de súmulas do portal do TARF (atualizada em 19/09/2025) lista 12 súmulas, agrupadas pelo ano de aprovação, de
2014 a 2025, cada uma com o órgão julgador, a data de aprovação, o enunciado, a referência legislativa e
jurisprudencial, os precedentes, a indexação e a publicação no DODF. **9 estão vigentes**; a 6/2015 foi revogada pela
7/2018, a 7/2018 cancelada pela Resolução nº 01/2021, e a 9/2019 cancelada pelo Pleno em 10/09/2025. A 11/2023 aparece
três vezes, igual. A mais recente, a 12/2025, trata da visão monocular na isenção do IPVA e do ICMS.

## 6. Encaixe no Auli

- **Sem `Kind` novo, sem leitor novo no kit.** O texto vem do HTML pelo `kit::html::html_para_texto` (ou pelo `scraper`,
  como os serviços da `df`), e o transporte é o `kit::http::get_via_curl` que a `df` já usa.
- **Um coletor novo na `df`:** `auli-scraper-df acordaos` (`acordaos.rs`), fora do `all`, um `.md` por acórdão em
  `data/df/docs/acordaos/`, com o `## resumo` já montado: sem sinopse por LLM.
- **As súmulas** pelo `ureq` com o intermediário YR2 embutido como âncora (o remédio do AC). Se esse host também
  derrubar o `ureq`, o PR mede e usa o curl com o certificado.
- **Registry, prompt, aba e MCP** como o CERF (D-TARFDF-12); o `entities.ts` regerado; os casos `Acórdão TARF/DF 1ª
  Câmara nº 173/2024` → (2024, 173) e `Acórdão TARF/DF Pleno nº 97/2026` → (2026, 97) no teste do `indice.rs`.
- **Pipeline:** `auli-scraper-df acordaos` → `scripts/build-packs.sh df acordaos` → restart e deploy. **Sem restart
  entre a coleta e o fim do pack:** a pasta nova em `docs/` sem o manifesto barra o boot (aconteceu com o MS em
  24/12).

## 7. Plano

1. **PR do `auli-scraper-df acordaos`** (D-TARFDF-1..12): as 21 listas com a conferência da contagem, as páginas, a
   leitura do cabeçalho, das cópias e do texto, o tipo e quem recorreu, as súmulas; o registry, o prompt, a aba e o MCP.
   Testes com acórdãos reais pequenos, com nomes e números trocados por fictícios; os defeitos reintroduzidos de
   propósito, um por regra.
2. **Validação sem rede** sobre as 21 listas e as 168 páginas desta medição: as 168 lidas, nenhuma fora, e as listas
   batendo com a contagem anunciada.
3. **Depois do merge:** a 1ª coleta com o AuliBot (~4.060 pedidos, de 70 a 100 min), o pack, o restart e o deploy pelo
   mantenedor, e os manuais (o TARF/DF na tabela dos tribunais).

## 8. Riscos e pendências

- **A 1ª coleta é longa:** ~4.060 pedidos a 1 s, num host que já tem WAF. Se o WAF passar a barrar o ritmo, a coleta
  para em erro (o curl do kit tenta 3 vezes) e retoma do cache e da árvore na rodada seguinte.
- **Uma página que não se lê barra a gravação** (como no TAT/MS): a rodada lista todos os problemas e não grava nada.
  Com o cache, a rodada seguinte, depois do conserto, não volta à rede para o que já veio.
- **O `.md` gravado não é regravado** (regra da frota). Na amostra não há republicação nem retificação; se aparecer, o
  texto antigo fica.
- **Os números fora da série** (§4.1) podem esconder acórdãos que existem e não estão na lista. O coletor pega o que a
  lista dá; não há outra lista oficial para conferir.
- **Os tipos raros** (pedido de avocação, recurso especial, recurso de ofício) não apareceram na amostra; o PR mede na
  1ª coleta e aceita qualquer tipo, sem lista fechada.
- **D-TARFDF-9 diverge do ES e do MS.** Se for aprovada, vale perguntar se os acórdãos já no ar têm o mesmo problema
  (§9).

## 9. Achados laterais (fora do escopo)

- **Acórdãos de antes de 2020** na mesma consulta (604 numerados em 2019, 589 em 2010), para o caso de o corte mudar.
- **Soluções de Consulta da COTRI:** ~20 a 30 por ano, mais as declarações de inadmissibilidade e de ineficácia,
  publicadas no DODF. Só foram achadas em sites que republicam o DODF (LegisWeb, NormasBrasil), não numa base oficial
  da Receita. Uma coleção `consultas` da `df` pediria primeiro achar a fonte oficial (o SINJ-DF é o candidato).
  Achada em 25/12/2026: a API da Receita, no [ESTUDO-DF-Consultas.md](ESTUDO-DF-Consultas.md).
- **Boletins de jurisprudência** do TARF (PDFs no portal), com os acórdãos que o tribunal destaca por tema.
- **Dado de saúde nos acórdãos já no ar:** os pedidos de isenção por deficiência existem em outros estados; o ES e o MS
  guardam a parte como publicada (D-CERF-8, D-TATMS-8). Não foi medido aqui.

## 10. Implementação (24/12/2026)

O `auli-scraper-df acordaos` (`acordaos.rs`) segue o §3 e as decisões do §1. O leitor foi escrito e conferido sobre as
21 listas, as 169 páginas (a amostra do §4 e a página do 173/2024 da 1ª Câmara do §5) e a página de súmulas desta
medição. O único pedido novo foi um ao portal do TARF, para conferir a âncora do YR2 com o `ureq` 3.5.1 do workspace (a
do §3 foi com o 3.3.0): 200, com as mesmas 14 súmulas na página.

Rodado sem rede sobre elas, com um `.md` de marcação para cada acórdão das listas fora da amostra (para que só as 169
páginas fossem lidas): **4.039 acórdãos nas listas, as 169 páginas lidas sem nenhum problema e sem rótulo
desconhecido, e as 9 súmulas vigentes**; a rodada seguinte não grava nada. A leitura mostrou:

- **As cópias (D-TARFDF-5):** as 6 páginas repetidas viraram um documento cada, com os recursos na 1ª linha do resumo
  ("Recurso Voluntário nº 72/2026, Recurso Voluntário nº 73/2026 e Reexame Necessário nº 29/2026, do contribuinte,
  julgados pela 2ª Câmara …") e uma linha "Recurso" por recurso no corpo.
- **As partes (D-TARFDF-9):** nenhum nome das linhas "Recorrentes", "Recorridas" e "Advogado" das 169 páginas ficou
  no texto gravado. No reexame necessário a linha "Advogado" às vezes traz o procurador (o 8/2021 da 2ª Câmara), que
  fica pela linha "Representante da Fazenda". Nos embargos e no recurso extraordinário a recorrida é a câmara do TARF
  ("1.ª Câmara do TARF"), e fica como está escrita. O site escreve "null" no lugar do advogado ausente.
- **A 1ª linha do resumo (D-TARFDF-7, D-TARFDF-8):** "Recurso Voluntário nº 159/2022, do contribuinte, julgado pela 1ª
  Câmara do TARF/DF em 10/12/2024, por unanimidade; acórdão publicado em 27/01/2025." As 169 dizem quem recorreu e a
  votação ("por unanimidade e por maioria" quando a preliminar e o mérito são votados à parte).
- **A manchete:** nenhuma vazia; mediana de 146 caracteres, a maior com 660 (o 137/2026 da 2ª Câmara), como no §5.2.
- **A nota do DODF** vem também em maiúsculas ("(PUBLICADO NO DODF Nº 55, …)") e antes do ponto final ("… (Publicado
  no DODF nº 184, de 02/10/2026, pág. 3)."); sai nos dois casos, e o ponto fica.
- **As aspas:** o site escreve "?" no lugar das aspas curvas em algumas ementas ("ART. 65, IV, ?F?"); o texto fica
  como o site o publica.
- **As súmulas:** o título do grupo do ano ("2. ANO 2023") vem numa linha própria; a 011/2023 vem 3 vezes, igual, e
  vira uma; o "CANCELADA" da 009/2019 vem na linha do título; o enunciado da 12/2025 e o da 011/2023 dividem o
  parágrafo com a referência; a 001 e a 002/2014 têm "Data do Julgamento" no lugar da data de aprovação. A assinatura
  da 12/2025 e as linhas "Publicado no DODF" e "Endereço" ficam fora do corpo.

A ordem da rodada: as 21 listas, a página de súmulas (o outro host, com a outra cadeia TLS: a falha dele para a rodada
antes dos ~4.000 pedidos, e não depois) e as páginas dos acórdãos que ainda não estão na árvore. O cache guarda o
trecho do acórdão (~4 KB) e o trecho das súmulas; as listas vão à rede em toda rodada.

Testes: 8 acórdãos reais (o comum, com a página inteira; as 2 e as 3 cópias; o sem "Processo"; o do Pleno com
desempate; os embargos; o reexame da Fazenda; o extraordinário), com os nomes das partes, dos advogados, dos
conselheiros e dos procuradores e os números dos processos trocados por fictícios; a lista da 2ª Câmara de 2022 com os
recorrentes trocados; a lista vazia; o trecho das súmulas, com o nome dos presidentes trocado. 22 testes; 20 defeitos
reintroduzidos de propósito, todos pegos.

**A 1ª coleta (24/12/2026)** leu as 4.039 páginas e parou num problema, sem gravar nada: no 8/2022 do Pleno, o portal
pôs no nome do presidente, debaixo da decisão, os primeiros 100 caracteres da própria decisão, e a linha passou do
tamanho de uma assinatura. A linha longa depois da decisão que é o começo da decisão passou a ser lida como cópia; a
que não é continua parando a rodada. Nas 4.039 páginas só essa tem a cópia (outras 2 têm um nome mais longo que 60
caracteres, abaixo do limite). Com o ajuste, a rodada sobre o cache leu os 4.039 acórdãos e as 9 súmulas sem problema.

**Os nomes de pessoa no texto (24/12/2026, depois da coleta).** A amostra de 167 não tinha nenhum, e a leitura só tirava
as linhas do cabeçalho. Nas 4.039 páginas, 31 acórdãos (de 2021 e de 2024 a 2026) nomeiam uma pessoa física na ementa ou
na decisão ("do contribuinte FULANO DE TAL", "da pessoa física (FULANO DE TAL)"), quase todos sobre a compra de
mercadorias em nome de pessoa física. A D-TARFDF-9 passou a valer também ali (decisão do mantenedor, 24/12):

- **O nome que está nas linhas "Recorrentes" e "Recorridas"** sai de onde o texto o repete, inteiro, sem distinguir
  maiúsculas, acentos e o "de", e fica "[NOME OMITIDO]". As linhas misturam nomes e papéis ("FULANO e VIA S/A - Solidária
  a FULANO", "ESPÓLIO DE …", "Autuada Revel: …"), e a leitura separa um do outro.
- **O nome que não está nelas** (2 acórdãos: outro contribuinte e uma solidária) sai quando vem depois de "contribuinte
  Sr." ou entre parênteses depois de "pessoa física".
- **O do advogado não é procurado no texto:** nenhuma das 4.039 páginas o traz ali, e há ex-advogado que hoje é
  conselheiro, com o nome entre os que votam ou se declaram impedidos.
- **O nome de empresa fica:** não é dado pessoal, e a decisão às vezes só se entende com ele ("excluir a VIA S/A do polo
  passivo"). O empresário individual tem o nome da pessoa, e sai.
- **Os conselheiros, os procuradores e quem lavra o extrato** ficam, como agentes públicos.
- **A placa do veículo** ("o veículo de placa ABC-1234"), em 4 acórdãos do Pleno, um deles ao lado da condição de saúde
  do dono, vira "[PLACA OMITIDA]" (decisão do mantenedor, 24/12).

Rodado sem rede sobre as 4.039 páginas, só esses 35 acórdãos mudam, e só nos nomes e nas placas. Duas buscas
independentes nos 4.048 documentos, uma a partir dos cabeçalhos e outra só pelo texto, não acharam nome de parte nem de
advogado que tenha ficado. Os 35 `.md` foram regravados e o pack refeito antes de a coleção ir ao ar.

Testes do coletor: 29 nos acórdãos; 52 defeitos reintroduzidos de propósito nesta leitura, todos pegos.
