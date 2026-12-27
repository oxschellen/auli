# ESTUDO — Acórdãos das Câmaras de Julgamento Fiscal do CONSEF da Bahia (coleção `acordaos` da entidade `ba`)

**Data:** 2026-12-24. **Estado:** as decisões do §1 foram aprovadas pelo mantenedor em 24/12/2026 e
estão implementadas no PR do `auli-scraper-ba acordaos` (§10).
**Órgão:** o CONSEF (Conselho de Fazenda Estadual, da Secretaria da Fazenda da Bahia) julga os processos
administrativos fiscais da Bahia nas duas instâncias. A 1ª é a das Juntas de Julgamento Fiscal (JJF, hoje sete), que
julgam a defesa contra o auto de infração e a notificação fiscal; a 2ª é a das Câmaras de Julgamento Fiscal (CJF, hoje
duas), que julgam o recurso voluntário do contribuinte, o recurso de ofício da decisão de Junta contrária à Fazenda e a
representação da PGE/PROFIS. As CJF fazem na Bahia o papel do TARF no RS e no DF, do TAT em SC e no MS, do CCRF no PR,
do TIT em SP, do CCMG em MG, do TATE em PE, do CCMT em MT e do CERF no ES.
**Hoje a `ba` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** cerca de 91 requisições HTTP em 24/12/2026, com um nome de cliente genérico (`estudo-probe/1.0`),
uma por vez e com 1 s ou mais entre elas. 16 foram da triagem da manhã: a página inicial da SEFAZ, a página de busca,
o JavaScript dela, 10 consultas à API da busca (`api.searchbar.org`), 2 tentativas de listar pastas e 1 PDF. 75 foram
ao `mbusca.sefaz.ba.gov.br` à tarde: o `robots.txt` (2), três endereços de sitemap e um HEAD, a listagem
`/CONSEF/index.txt` e 2 HEADs dela, 63 PDFs de amostra, os 2 PDFs de um par de versões e 1 pedido pelo `ureq` para
ver o TLS. **As contagens do §4 são da listagem inteira (64.954 arquivos); as do §5 são de uma amostra de 63 PDFs de
2020 a 2026, 6 das Câmaras e 3 das Juntas por ano**, sorteados com semente fixa. O AuliBot não foi testado neste host,
porque o UA dele leva um e-mail que a sessão do Claude não envia. Nada foi gravado em `data/`.

> **TL;DR: a lista de todos os acórdãos está no próprio host da SEFAZ, sem depender da busca de terceiro. São 5.383
> acórdãos das Câmaras de 2020 a 2026, cada um num PDF com texto (não escaneado) e com o acórdão inteiro: ementa,
> relatório, voto e resolução.**
>
> - **A busca do site é um serviço de terceiro, mas não é preciso usá-la.** A página de pesquisa consulta o
>   `api.searchbar.org` com um token embutido no JavaScript, e o índice de lá tem ~16 mil dos 65 mil arquivos, com
>   datas erradas. O próprio `mbusca.sefaz.ba.gov.br` publica `/CONSEF/index.txt`, a listagem de todos os arquivos do
>   CONSEF, refeita todo dia (D-CONSEF-2).
> - **5.383 acórdãos das CJF de 2020 em diante** (2.411 da 1ª Câmara, 2.972 da 2ª), mais 9 retificações. As Juntas
>   têm mais 12.642 arquivos no mesmo período, mas são a 1ª instância e ficam de fora (D-CONSEF-1).
> - **A coleta inteira são ~5.400 pedidos**, ~3,2 GB de PDF e ~4 h 20 min na 1ª vez. Nas seguintes, a listagem e os
>   PDFs novos. O cache guarda o texto, não o PDF.
> - **O resultado sobre a cobrança está escrito:** a resolução diz se o auto de infração ficou procedente, procedente
>   em parte, improcedente ou nulo em 42 de 42 acórdãos das Câmaras na amostra. O resumo traduz isso, nunca o
>   "provido" (D-CONSEF-7).
> - **As partes são empresas quase sempre**, e a amostra não tem dado de saúde. Fica a parte como publicada, como no
>   ES e no MS; os CPFs de terceiros que aparecem no relatório (4 de 63) são mascarados (D-CONSEF-9).
> - **O texto oficial das súmulas não foi achado publicado** (D-CONSEF-10); alguns acórdãos as citam (§10).

## 1. Decisões (aprovadas em 24/12/2026)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CONSEF-1** | **Os acórdãos das Câmaras de Julgamento Fiscal de 2020 em diante entram na coleção `acordaos` da `ba`, num PR só** (scraper, registry, prompt, aba e MCP), como o TARF/DF e o TAT/MS. São 5.383, mais 9 retificações (D-CONSEF-5). O ano do corte é o do número do acórdão (o "/23" de "0120-11/23"). **As Juntas ficam de fora:** são a 1ª instância, têm 12.642 arquivos no mesmo período, e a decisão delas contrária à Fazenda sobe às Câmaras de ofício. A coleção é a da 2ª instância em toda parte (README, MCP, aba). **A alternativa** é pôr as Juntas também, mais tarde ou no mesmo PR: +~10 h na 1ª coleta e +~5 GB de PDF. | medição, precedente |
| **D-CONSEF-2** | **Fonte: a listagem `/CONSEF/index.txt` do `mbusca.sefaz.ba.gov.br`**, um CSV exportado pelo PowerShell (`FullName`, `LastWriteTime`) com todos os arquivos do CONSEF, refeito todo dia às 19 h de Brasília (o servidor dá o de hoje como gravado em 23/12/2026 às 19:00, e o próprio arquivo registra o anterior às 19:00 de 22/12). Um pedido de ~4,9 MB por rodada, sempre à rede. Dela saem os PDFs das pastas de Câmara (`2023 acórdãos câmaras`, `2024 - acórdãos câmaras`…: o nome muda de ano para ano, e a pasta é reconhecida pelo ano no começo e pela palavra "câmara"). Cada PDF é pedido uma vez; o texto sai pelo `kit::pdf` (`pdftotext -layout`), e o cache guarda o texto por URL, não o PDF. `ureq` com o AuliBot, 1 s antes de cada pedido. **Não se usa a API do `searchbar.org`** (terceiro, token embutido, índice parcial, datas erradas: §2), **nem o `sitemap.xml`**, parado desde julho de 2025. | medição |
| **D-CONSEF-3** | **Identidade = (número, câmara, ano) do título dentro do PDF** ("ACÓRDÃO CJF Nº 0120-11/23-VD": nº 120 da câmara 11, a 1ª, de 2023; a 12 é a 2ª), não do nome do arquivo: o nome vem escrito de 23 jeitos ("A-0120-11.23-VD.pdf" em 4.968, mas também "A-0081-11 21-VD.pdf", "A-0219-11.22- A- VD.pdf", "A-0226-11.20-VD 14.09.pdf"), e 6 arquivos estão na pasta de outro ano, 4 deles com um ano que não pode ser o do acórdão ("A-0145-11.11-VD.pdf" na pasta de 2022). Na amostra, o título bate com o nome nos 63. O PDF sem esse título é problema. | medição |
| **D-CONSEF-4** | **Título `Acórdão CJF nº 0120-11/23`**, a citação como o CONSEF a escreve, sem o "-VD" (que nem todos os de 2020 têm). O número é o que o contribuinte e o advogado têm em mãos, e o `obter_acordao` pede o número exato. O `indice.rs` hoje leria a câmara ("11") como o número: ganha o formato `<seq>-<órgão>/<AA>`, com casos de teste. **A alternativa** é `Acórdão CONSEF/BA 1ª Câmara nº 120/2023`, como o DF, sem mudar o índice, mas longe da citação. | medição, precedente |
| **D-CONSEF-5** | **A retificação é um documento próprio.** O arquivo com "-A" ("A-0037-11.24-VD-A.pdf") é a "RETIFICAÇÃO DA RESOLUÇÃO": o acórdão republicado com a resolução corrigida (no par medido, o valor devido caiu de R$ 29.486,82 para R$ 8.445,98), com o título "ACÓRDÃO CJF Nº 0037-11/24-VD-A" e outra data de publicação. Vira `Acórdão CJF nº 0037-11/24-A`, e o resumo começa dizendo que é a retificação do 0037-11/24. Os dois ficam: a árvore não reescreve um `.md`, e o original saiu antes. São 9 de 2020 a 2026, com o "A" escrito de 5 jeitos ("-VD-A", "-A-VD", "- A- VD", "21A-VD", "-A"). Dois arquivos com o mesmo título e o mesmo texto viram um (há 2 pares assim: um arquivo em duas pastas e uma cópia "-VD 14.09"); com textos diferentes e sem o "A", fica o de `LastWriteTime` mais recente, com aviso (como o 328/2023 do TAT/MS). | medição, precedente |
| **D-CONSEF-6** | **Entram todos os tipos.** Na amostra das Câmaras: recurso voluntário 22, recurso de ofício 14, os dois 6 (de 42); fora dela apareceu a representação da PGE/PROFIS. O tipo vai para o resumo. | medição |
| **D-CONSEF-7** | **O resultado por extenso sai da resolução, nunca do "provido".** A resolução diz o que ficou do lançamento ("manter a Decisão recorrida que julgou PROCEDENTE o Auto de Infração", "julgar PROCEDENTE EM PARTE", "IMPROCEDENTE", "NULO") em 42 de 42; vale o último, que é o da Câmara. Procedente → cobrança mantida; em parte → mantida em parte; improcedente → cancelada; nulo → anulada. Sem ele, o resumo começa por "Decisão:" com as palavras da resolução. "Provido" fala do recurso, e o recurso de ofício é da Fazenda: traduzir pelo "provido" inverte a resposta (D-TATMS-6, D-TARFDF-7). | medição, precedente |
| **D-CONSEF-8** | **Texto gravado:** `ementa` = a manchete em maiúsculas da ementa (os temas, até a 1ª frase em texto corrido), como no DF. `## resumo` = uma linha com o tipo do recurso, a câmara, a data do julgamento ("Sala Virtual das Sessões do CONSEF, 28 de abril de 2023", nos 42, escrito também "de Sessões", "das sessões", "Sala virtual" e, em 1, "Sala das Sessões"), a votação, a publicação ("INTERNET 15/05/2023") e o resultado; depois a ementa inteira e a resolução. Sem LLM. `## corpo` = o cabeçalho, a ementa, o relatório, o voto (e o voto divergente, vencido ou em separado) e a resolução. Saem o rodapé de cada página ("ACÓRDÃO CJF Nº 0120-11/23-VD   4") e as assinaturas depois da data. O embedding é do título, da ementa e do resumo: o corpo longo (mediana de 30 mil caracteres) não pesa na busca. | medição, precedente |
| **D-CONSEF-9** | **A parte fica como publicada, e os CPFs são mascarados.** As partes são empresas quase sempre (2 de 42 nas Câmaras são firmas individuais com o nome do dono), e nenhum dos 63 tem dado de saúde. O nome da parte se repete no corpo uma vez na mediana (até 5), quase sempre na resolução ("lavrado contra" a empresa). Precedente: D-CERF-8 e D-TATMS-8 guardam a parte. Mas 4 de 63 trazem no relatório o CPF de um terceiro (o contador, o produtor, o motorista do caminhão): todo número no formato `000.000.000-00` vira "[CPF omitido]". **A alternativa** é a do DF (D-TARFDF-9): trocar o nome do cabeçalho por "o contribuinte" no texto inteiro, que pega a resolução mas deixa escapar as grafias diferentes. **Revista em 26/12/2026 (§11):** vale aqui a regra do DF. A linha da parte e a resolução dizem o papel ("o contribuinte" ou "a Fazenda Pública Estadual"), e o nome de pessoa no texto vira "[NOME OMITIDO]". | medição, precedente |
| **D-CONSEF-10** | **Sem súmulas.** O regimento interno do CONSEF prevê súmulas aprovadas pela Câmara Superior, mas não há nenhuma na listagem do CONSEF nem publicada em outro lugar que a busca tenha achado. (Elas existem, e os acórdãos as citam: §10.) | medição |
| **D-CONSEF-11** | **`link` = o PDF** (`https://mbusca.sefaz.ba.gov.br/CONSEF/2023%20ac%C3%B3rd%C3%A3os%20c%C3%A2maras/A-0120-11.23-VD.pdf`): cada acórdão tem endereço próprio e estável, sem login, o mesmo que a busca do site mostra. | medição |
| **D-CONSEF-12** | **Registry:** `tribunal = "CONSEF"`, `tribunal_nome = "Conselho de Fazenda Estadual da Bahia"`, `prompt_acordaos = "prompts/ba-acordaos.txt"` e `acordaos` em `collections`. O prompt explica as duas instâncias (só as Câmaras estão no acervo), o recurso de ofício, a representação da PGE, a numeração ("0120-11/23" = nº 120 da 1ª Câmara em 2023; 12 = a 2ª), a retificação e como ler o resultado (D-CONSEF-7). O texto do MCP passa a citar o "CONSEF na BA". | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Listagem `/CONSEF/index.txt`** (`mbusca.sefaz.ba.gov.br`) | todos os 64.954 arquivos do CONSEF (2002–2026), com a data de gravação; refeita todo dia | **a lista** |
| **PDFs em `/CONSEF/<ano> acórdãos câmaras/`** (mesmo host) | o acórdão inteiro, em texto | **o documento** |
| `/CONSEF/sitemap.xml` (mesmo host) | 60.087 arquivos, de 2002 a julho de 2025 | não: parado desde 29/07/2025, sem 2026 |
| Pesquisa de Jurisprudência (`mbusca.sefaz.ba.gov.br/pesquisa/`) sobre a API do `searchbar.org` | busca por termo, com metadados (relator, junta, autuado) tirados do texto | não: terceiro, token embutido, ~16 mil documentos, datas erradas |
| `/CONSEF/` sem arquivo | — | 403 (sem listagem de pasta) |

A página de pesquisa é um aplicativo de JavaScript que chama `https://api.searchbar.org/v1/page/?q=…&tag=CONSEFACORDAOS`
com um `Authorization: Bearer` fixo, embutido no próprio JavaScript da SEFAZ. O índice de lá diz ter 15.831 documentos
do CONSEF (um quarto dos arquivos), e o campo de data não serve para filtrar por ano: um acórdão de 2026 aparece com
01/01/2025, outro com 28/08/2321. Usar a API seria depender de um contrato entre a SEFAZ e o fornecedor que não é
nosso, com um token que pode mudar sem aviso. A listagem do próprio host torna isso desnecessário.

O `robots.txt` aponta um `/sitemap.xml` que não existe (404) e não fecha o `/CONSEF/` (fecha `/DNBP/`, `/HNBP/` e
`/TNBP/`); a regra da frota é a D-FROTA-ROBOTS.

## 3. Acesso

- **Host:** `mbusca.sefaz.ba.gov.br`, IIS 10, em HTTP e HTTPS. A cadeia TLS fecha: o curl e o `ureq` 3.5.1 com as
  raízes padrão receberam 200. Sem login, sem desafio, sem WAF visto.
- **A listagem** (`/CONSEF/index.txt`) tem 4,9 MB e começa com `#TYPE Selected.System.IO.FileInfo` e o cabeçalho
  `"FullName","LastWriteTime"`; a data é `dd/mm/aaaa hh:mm:ss`. Os caminhos têm espaço e acento ("2024 - acórdãos
  câmaras"), e a URL é o caminho com percent-encoding.
- **Os PDFs** das Câmaras têm 585 KB na média (de 53 KB a 996 KB; o Word "imprime para PDF" e embute as fontes) e
  levaram 1,85 s cada na amostra. A 1ª coleta: 5.394 PDFs, ~3,2 GB, ~4 h 20 min com 1 s de cortesia. O texto que fica
  no cache é ~37 KB por acórdão (~200 MB).

## 4. O acervo

### 4.1 Acórdãos das Câmaras por ano (da listagem, pelo número no nome do arquivo)

| Ano | 1ª Câmara (11) | 2ª Câmara (12) | Total | Com dois arquivos |
| --- | ---: | ---: | ---: | ---: |
| 2020 | 374 | 358 | 732 | 2 |
| 2021 | 371 | 411 | 782 | 2 |
| 2022 | 384 | 412 | 796 | 3 |
| 2023 | 388 | 478 | 866 | 0 |
| 2024 | 342 | 529 | 871 | 1 |
| 2025 | 315 | 504 | 819 | 2 |
| 2026 | 237 | 280 | 517 | 1 |
| **Total** | **2.411** | **2.972** | **5.383** | **11** |

O ano é o do nome do arquivo; na coleta vale o do título, e os 4 nomes com ano impossível (§4.2) mudam a conta em
até 4. O 2026 vai até a listagem de 22/12; a publicação vem semanas depois do julgamento. As Juntas têm, no mesmo
período, 1.624, 1.610, 1.515, 1.543, 3.245, 1.739 e 1.366 arquivos (12.642). Antes de 2020, a listagem vai até 2002.

### 4.2 Os nomes de arquivo e as pastas

- O nome segue "A-<número>-<câmara>.<ano>-VD.pdf" em 4.968 dos 5.394 arquivos; os outros 426 se espalham por 22
  formas, com espaço, vírgula ou hífen entre a câmara e o ano, sem o "-VD", ou com uma data depois ("-VD 14.09", 114).
  Por isso a identidade vem do título (D-CONSEF-3).
- 6 arquivos estão na pasta de outro ano: "A-0319-12.19A.pdf" (2019) e "A-0372-11.12-VD.pdf" na de 2020,
  "A-0059-11 03.pdf" na de 2021, "A-0062-12.03-VD.pdf" e "A-0145-11.11-VD.pdf" na de 2022, e "A-0025-11.22-VD.pdf" na
  de 2023 (há outro, com o mesmo nome, na de 2022: são acórdãos diferentes, §10).
- A pasta muda de nome: "2002 acórdão câmara", "2014 acórdãos câmara", "2023 acórdãos câmaras", "2024 - acórdãos
  câmaras". Há uma `Teste_PDFs_2026` com 4 arquivos, que não é pasta de Câmara.
- Nas Juntas de 2024, a 7ª Junta (notificações fiscais) tem 1.407 arquivos, 670 com o nome da parte no nome do
  arquivo.

### 4.3 Os dois arquivos

Das 11 identidades com dois arquivos, 9 são uma retificação com "A" no nome, 1 é o mesmo arquivo em duas pastas e 1
é uma cópia com uma data no nome (estes 2 últimos, conferidos no §10, não são cópias). O par medido, o do 0037-11/24, mostra o que é a retificação: o "-A" é a "RETIFICAÇÃO
DA RESOLUÇÃO", com outra data de publicação (11.06.2024 contra 19/03/2024), outra data de sessão e outro valor devido
(D-CONSEF-5).

## 5. O documento

### 5.1 A estrutura

O texto do `pdftotext -layout`, nos 63 da amostra:

1. **Cabeçalho**, um campo por linha, "RÓTULO - valor": "PROCESSO - A. I. Nº <número>", "RECORRENTE", "RECORRIDA"
   (ou "RECORRENTES", "RECORRIDOS"), "RECURSO" ("RECURSO VOLUNTÁRIO – Acórdão <n>ª JJF nº <número>"; às vezes escrito
   "RECUROS"), "ORIGEM" (a inspetoria) e "PUBLICAÇÃO" ("INTERNET 15/05/2023"; "11.06.2024" no par do §4.3), que falta
   em 1 dos 42. Nas Juntas, "A. I. Nº", "AUTUADO", "AUTUANTE" (ou "N.F. Nº", "NOTIFICADO", "NOTIFICANTE").
2. **O órgão e o título**, recuados: "1ª CÂMARA DE JULGAMENTO FISCAL" e "ACÓRDÃO CJF Nº 0120-11/23-VD" (também
   "ACORDÃO" e "Nº."), nos 63.
3. **A ementa**, recuada à direita: os temas em maiúsculas e a tese, fechando no recurso e na votação ("Mantida a
   Decisão recorrida. Recurso NÃO PROVIDO. Decisão unânime."). Mediana de 706 caracteres; nenhuma vazia.
4. **RELATÓRIO, VOTO e RESOLUÇÃO**, títulos em linha própria nos 42 das Câmaras; "VOTO DIVERGENTE" em 5, "VOTO EM
   SEPARADO" em 1, "VOTO VENCIDO" em 1.
5. **O fim:** "Sala Virtual das Sessões do CONSEF, 28 de abril de 2023." (a data do julgamento, nos 42, com as
   variantes da D-CONSEF-8) e as assinaturas: o presidente, o relator e o representante da PGE/PROFIS.
6. **O rodapé de cada página:** o número do acórdão e o da página.

### 5.2 Os tamanhos

| | Páginas (mediana / máx.) | Caracteres (mediana / p90 / máx.) |
| --- | --- | --- |
| Câmaras (42) | 7 / 34 | 30.366 / 61.768 / 153.823 |
| Juntas (21) | 7 / 20 | 25.221 / 40.441 / 79.990 |

É o tamanho dos acórdãos de texto inteiro que já estão no ar: MG tem mediana de 30 KB por `.md` (máx. 275 KB), SP de
21 KB (máx. 1,1 MB), RS de 17 KB.

### 5.3 O resultado

- **Na ementa das Câmaras:** "Recurso NÃO PROVIDO" 32, "PROVIDO" 4, provido em parte 8; "Decisão unânime" 35,
  "não unânime" 7 e "por maioria" 3.
- **Na resolução das Câmaras, o lançamento:** procedente 12, procedente em parte 20, improcedente 4, nulo 6 (de 42).
  A votação está nas 42.
- **"Provido" depende do lado:** no recurso voluntário quem recorre é o contribuinte; no recurso de ofício, a decisão
  da Junta contrária à Fazenda sobe sozinha. "Recurso de Ofício NÃO PROVIDO" quer dizer que fica cancelado o que a
  Junta cancelou. Por isso a D-CONSEF-7 lê o lançamento, e não o recurso.

### 5.4 Dados pessoais

- **As partes** das Câmaras: a Fazenda Pública Estadual é a recorrente em 19 (o recurso de ofício); as outras são
  empresas, menos 2 firmas individuais com o nome do dono.
- **Dado de saúde:** nenhum nos 63.
- **CPF:** 4 de 63 trazem no relatório o CPF de um terceiro: o contador da empresa, o produtor, o motorista
  (D-CONSEF-9).
- **O nome da parte no corpo:** uma vez na mediana (até 5), em 34 de 37 na resolução ("lavrado contra" a empresa); o
  resto do texto diz "o autuado", "a recorrente", "o sujeito passivo".

### 5.5 Súmulas

Nenhuma na listagem, e o texto oficial não foi achado publicado (D-CONSEF-10). Elas existem: os acórdãos as citam (§10).

## 6. Encaixe no Auli

- **Coleção `acordaos` da `ba`**, `tribunal = "CONSEF"` (D-CONSEF-12), como as outras dez.
- **`auli-scraper-ba acordaos`**, fora do `all`, num `acordaos.rs` novo. O `kit::pdf` já é dependência da `ba` (as
  FAQs do Plantão Fiscal) e já exige o poppler.
- **`indice.rs`** ganha o formato `<seq>-<órgão>/<AA>` (D-CONSEF-4).
- **O embedding** é do título, da ementa e do resumo; o corpo é lido do `.md` só no `obter_acordao`. O pack cresce
  pelo número de documentos, não pelo tamanho do corpo.
- **O MCP** devolve o corpo inteiro no `obter_acordao`; o maior da amostra tem 154 mil caracteres, dentro do que SP e
  MG já devolvem.

## 7. Plano

1. `acordaos.rs`: a listagem → as pastas de Câmara de 2020 em diante → cada PDF (cache de texto por URL) → o título,
   o cabeçalho, as seções, a resolução → os documentos; as guardas do §8; testes com PDFs reais (texto extraído, com
   os nomes e números de pessoas trocados) e com a listagem recortada.
2. Registry, prompt, `entities.ts`, MCP e aba, `indice.rs`; docs (REGISTRO, SCRAPERS, pendências, operations,
   README, este estudo §10).
3. Validação sem rede sobre os 63 PDFs e a listagem desta medição.
4. Depois do merge: a 1ª coleta (~4 h 20 min), o pack **sem restart entre a coleta e o pack**, o restart e o deploy, e
   os manuais.

## 8. Riscos e pendências

- **A listagem não tem contrato:** é um arquivo de trabalho da SEFAZ (o `sitemap.xml` ao lado parou em julho de 2025).
  Guarda: a rodada avisa quando o arquivo mais novo das pastas de Câmara tem mais de 60 dias, e para quando a
  listagem não traz uma pasta de Câmara de algum ano de 2020 ao anterior.
- **O nome da pasta do ano novo** é imprevisível; a pasta é reconhecida pelo ano e por "câmara". Uma pasta de Câmara
  de 2027 com outro nome passaria despercebida até o aviso de 60 dias.
- **A resolução que não diz o lançamento** (a representação da PGE, uma diligência) fica com "Decisão:"; a amostra não
  teve nenhuma, então a frequência real só aparece na coleta.
- **O texto do PDF:** a ementa vem numa coluna recuada, e o `-layout` a quebra em linhas curtas com espaços de
  alinhamento; o leitor junta as linhas e os espaços.
- **A 1ª coleta é longa** (~4 h 20 min, 3,2 GB). O PDF não fica no disco; se a rodada cair, o cache de texto faz a
  seguinte retomar de onde parou.
- **A retificação que sai depois da coleta** é um arquivo novo e vira um documento novo (D-CONSEF-5); a que trocar o
  PDF no mesmo nome não é vista, porque o cache é por URL.

## 9. Achados laterais (fora do escopo)

- **As Juntas** (12.642 arquivos de 2020 a 2026) podem entrar depois, pela mesma listagem e pelo mesmo leitor, com
  "AUTUADO"/"NOTIFICADO" no cabeçalho e o resultado do auto na ementa em 15 de 21 da amostra.
- **O acervo antigo** vai a 2002 (cerca de 47 mil arquivos antes de 2020).

## 10. Implementação (24/12/2026)

O `auli-scraper-ba acordaos` (`acordaos.rs`) segue as decisões do §1. O leitor foi escrito e conferido sobre 332 PDFs
das Câmaras: os 42 da amostra do §5 e mais 290, 44 com as formas mais raras de nome de arquivo, 35 sorteados por ano e 1
buscado para conferir um par. Rodado sem rede sobre eles: **326 acórdãos**, 1 de 2019 (a retificação
"A-0319-12.19A.pdf", na pasta de 2020), 3 PDFs fora e 2 repetidos. A rodada seguinte não grava nada. Depois, 100 dos 326
foram lidos contra o PDF por revisores independentes: o resultado, o número, o recurso e a votação conferem nos 100.

O que a amostra maior e a revisão corrigiram neste estudo:

- **São 5.420 PDFs, e não 5.394** (§4.1): 26 com o código de uma Câmara no nome estão em pastas de Junta. 11 são de 2025
  e também estão na pasta das Câmaras; os outros 15, da 2ª Câmara de 2020 (0073 a 0087-12/20), só estão lá. Os números
  diferentes, pelo nome do arquivo, são 5.398, e não 5.383.
- **O título também erra** (D-CONSEF-3): em 3 dos 332 ele traz outro número (0940-11/24 no 0094-11/24, 0328-12/24 no
  0328-11/24 e 0401-11/24 no 0401-12/24). O rodapé das páginas repete o número, e erra em 7. O título vale, salvo quando
  o nome do arquivo e o rodapé dizem juntos outro número: aí vale o deles, como nesses 3. Se dois acórdãos de textos
  diferentes têm o mesmo título, o que tem outro número no nome do arquivo fica com o do nome (não aconteceu na
  amostra). Sempre com aviso.
- **O nome do arquivo também erra:** o "A-0261-11.25-VD.pdf" é o 0262-11/25, publicado duas vezes com dois nomes. Os
  textos são iguais, e vira um documento.
- **Os dois "A-0025-11.22-VD.pdf" são acórdãos diferentes** (§4.2, §4.3): o da pasta de 2023 é o 0025-11/23, cortado na
  1ª página, e fica de fora.
- **O "A-0226-11.20-VD 14.09.pdf" não é uma cópia:** é a última página solta do 0226-11/20, e fica de fora.
- **A letra não é sempre a retificação** (D-CONSEF-5): o 0216-11/26-A é outro processo com o mesmo número. O resumo diz
  "Retificação do Acórdão CJF nº …" só quando o PDF diz "RETIFICAÇÃO". E o "A-0219-11.22- A- VD.pdf" não tem a letra no
  título: é o 0219-11/22 republicado, e vale por ser o gravado por último.
- **O terceiro PDF de fora** é o "A-0124-11.23-VD.pdf": uma minuta publicada sem o número, com o rodapé "PAUTA DE
  JULGAMENTO".
- **O pedido de reconsideração** (7 de 326) é o 4º tipo de recurso (D-CONSEF-6), além da representação da PGE/PROFIS
  (8).
- **O CONSEF tem súmulas** (D-CONSEF-10, §5.5), aprovadas pela Câmara Superior: 30 dos 326 acórdãos citam a 1, a 7, a 8,
  a 11 ou a 12, e alguns a transcrevem (o 0322-12/24, a nº 7, de 29/08/2019). O que falta é o texto oficial publicado, e
  por isso elas seguem fora da coleção; o prompt manda citá-las pelo acórdão.
- **O CPF tem outras formas** (D-CONSEF-9): sem pontuação, na razão social da firma individual (2 dos 326), e, embora
  não na amostra, partido no hífen do fim da linha, colado ao "nº" ou com outro separador ("123456789-09",
  "123.456.789/09"), como nos acórdãos de outros estados. Todas são mascaradas; a sem pontuação e a com outro separador,
  só quando os dígitos verificadores conferem, para não apagar números de processo.

O resultado (D-CONSEF-7) saiu em 319 dos 326: mantida em parte 161, mantida 83, cancelada 50, anulada 25. Os 7 sem
resultado começam por "Decisão:": 5 recursos prejudicados, 1 que anulou a decisão da Junta e o 0002-11/25. Neste e no
0045-11/24 a resolução só "modifica a Decisão recorrida que julgou PROCEDENTE EM PARTE", e o dito pode ser o da Junta ou
o da Câmara (no 0045-11/24 é o da Câmara: a Junta tinha julgado procedente). Nessa forma o resultado sai da ementa, se
ela o disser. A ementa também
diz o resultado do auto em 42 dos 326, e nos 42 é o mesmo. A votação saiu nos 326. A data da publicação falta em 21: 16
não a trazem, e 5 a trazem com o ano digitado errado ("21023"); a da sessão falta em 1 ("14 de agsoto de 2026"). Em 19 a
publicação é anterior à sessão, como está no PDF ("15/02/2020" num julgado de 16/12/2020). A manchete tem mediana de 115
caracteres. O título, a manchete e o resumo passam do teto de 6.000 caracteres do embedding em 1 (o 0244-11/24, com uma
ementa de 5,5 mil).

Alguns PDFs saíram do Word com os comentários de revisão na margem ("Comentado [VC1]: …", 3 dos 326), que o `pdftotext`
põe na linha ao lado do texto; eles saem, com as linhas em que continuam. Os outros dados pessoais ficam como publicados (a CNH de um motorista, o
endereço profissional de um contador, e-mails de advogados): a D-CONSEF-9 só trata do CPF. Deixou de valer em 26/12/2026 (§11).

**O chat não recebe o `## resumo`**, só o título, a manchete e o corpo (o resumo vai para o embedding, a aba e o MCP).
Por isso o prompt manda ler o resultado na RESOLUÇÃO, no fim do corpo, e a retificação no parágrafo logo depois do
cabeçalho do processo.

O corte de 2% de PDFs sem as marcas do acórdão dá ~108 dos 5.420; na amostra, que puxa para os nomes de arquivo raros,
são 3 de 332.

Testes: 6 acórdãos reais sem o miolo do relatório e do voto (o comum; a retificação; os dois recursos com voto de
qualidade; o pedido de reconsideração, com a resolução da Junta transcrita; o prejudicado; o do CPF), com os nomes e os
números dos autos trocados por fictícios, e 18 linhas da listagem. 39 testes; 75 defeitos reintroduzidos de propósito,
todos pegos. No `indice.rs`, a chave cronológica ganhou o formato "0120-11/23": nenhum dos 63.036 títulos que já estão
nos índices o tem.

## 11. Os nomes (26/12/2026)

O mantenedor estendeu à BA a regra do DF (D-TARFDF-9), e a D-CONSEF-9 mudou. O coletor usa o `kit::pessoais`, como o DF, SE
e PI, com o que é próprio do CONSEF em volta:

- **A linha da parte diz o papel:** "o contribuinte", "a Fazenda Pública Estadual" ou os dois, para pessoa e para empresa,
  também com o rótulo digitado errado e com a parte na linha do processo ou do recurso. Nenhum cabeçalho traz responsável
  solidário nem advogado. O nome da Fazenda também vem com erro ("FAZENDA P´PUBLICA ETSADUAL"): na primeira versão ela
  virava "o contribuinte" em 16 linhas de 15 acórdãos, e a revisão corrigiu.
- **A resolução também:** "lavrado contra FICTÍCIA LTDA." vira "lavrado contra o contribuinte".
- **No resto do texto,** o nome de pessoa vira "[NOME OMITIDO]": o da parte repetido, também na firma que leva o nome do dono
  ("FULANO DE TAL EIRELI", "FULANO DE TAL & CIA. LTDA."), e o de quem o texto apresenta (sócio, advogado, preposto,
  engenheiro, motorista, cliente, herdeiro). A placa, o RG, o e-mail e o telefone também saem, e o CPF já saía.
- **Onde a palavra que apresenta também traz empresas** ("remetente", "razão social", "vendas para", antes de um CNPJ), o
  nome só sai quando começa por um prenome comum, de uma lista de 446. Sai também o segundo e o terceiro nome de uma
  relação ("Fulano de Tal, Beltrano Exemplo e Sicrana de Tal"), e o parente que leva dois nomes da parte.
- **Ficam** a empresa citada no texto, quem julga, quem autua, quem fala pelo Estado, os autores e os precedentes, e o e-mail
  do Estado. O número da OAB fica, como no DF e em PI.
- **O "Dr." sozinho não basta,** porque quase sempre é o procurador do Estado ou um autor: só sai quando a frase fala da
  parte ("Registrada a presença do Dr. …", "aos cuidados do Dr. …").

**A rodada sem rede, comparada documento por documento com o acervo em produção:** os mesmos 5.357 nomes de arquivo, e
nenhuma diferença no título, no link, na linha do resultado, nas datas e nos valores em reais. O que mudou:

| O que mudou | Vezes | Acórdãos |
| --- | --- | --- |
| O papel no lugar do nome, nas linhas das partes | 10.716 | 5.357 |
| "lavrado contra o contribuinte" (no resumo e no corpo) | 10.708 | 5.354 |
| Nome de pessoa | 4.367 | 2.266 |
| E-mail | 256 | 172 |
| Telefone | 105 | 72 |
| Placa | 94 | 38 |
| RG | 7 | 7 |
| CPF com um dígito a menos, que a máscara antiga não via | 5 | 4 |

Além da regra, 6 acórdãos ganharam uma quebra de linha: a parte vinha colada à linha de cima, com o rótulo sem a primeira
letra ("ECORRENTE - …"). Dos 5.357, 63 dos anos de 2020 a 2026 foram lidos inteiros, e os 2.145 textos diferentes trocados
por "[NOME OMITIDO]", um a um. A revisão leu mais 60 sorteados, ao lado do texto em produção.

**O que ficou à vista.** Nenhuma parte que é pessoa ficou com o nome no texto. Das outras pessoas, uma busca pelos prenomes
conhecidos acha cerca de 80 nomes, em cerca de 65 acórdãos. É um piso, porque não vê o prenome sozinho nem o nome raro. São,
na maior parte, firmas individuais, clientes e fornecedores em listas de notas fiscais; o resto são advogados que o texto
também chama de procurador, contatos, técnicos, sócios e parentes, quase todos sem uma palavra que os apresente. A regra
para aí de propósito: cada forma a mais pegava poucos nomes e começava a levar empresas e servidores. Ficam também o
endereço, o CNPJ, a inscrição estadual e, em 3 ou 4 acórdãos, o número da CNH. No sentido contrário, uns 8 pedaços de nome
de empresa e cerca de 9 servidores apresentados só por "Sr." ou numa lista de presença saíram sem precisar. O link abre o
PDF do CONSEF, que publica os nomes.

**O acervo já gravado não se corrige sozinho:** a rodada não regrava um `.md` que existe. Para valer em produção, a pasta
`data/ba/docs/acordaos` é refeita com `--usecache`, e depois vem o `scripts/build-packs.sh ba acordaos`. A rodada com
`--usecache` leva cerca de 80 segundos e acaba com o erro dos 6 PDFs que têm 0 byte na origem, depois de gravar os 5.357.

Dez testes novos, com nomes fictícios, cobrem cada forma do cabeçalho e da resolução, as pessoas do texto e o que deve
ficar; 88 defeitos reintroduzidos de propósito na primeira versão da regra, 124 na segunda e 41 na revisão, todos pegos.
Cada forma da segunda versão também foi tirada, uma de cada vez, numa rodada do acervo inteiro: ficaram só as que mudam
algum acórdão.
