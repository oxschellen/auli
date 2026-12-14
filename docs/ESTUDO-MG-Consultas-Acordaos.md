# ESTUDO — Consultas de Contribuinte da SEF-MG e acórdãos do CCMG (coleções `consultas` e `acordaos` da entidade `mg`)

**Data:** 2026-12-13. **Estado:** estudo, sem código. As decisões do §1 são propostas e aguardam o mantenedor.
**Órgãos:** a DOLT/SUTRI (Diretoria de Orientação e Legislação Tributária, da Superintendência de Tributação)
responde às consultas. O CCMG (Conselho de Contribuintes do Estado de Minas Gerais) julga o contencioso
administrativo e faz em MG o papel do TARF no RS, do TAT em SC, do CCRF no PR e do TIT em SP.
**Hoje a `mg` tem** `servicos` (153) e `faqs` (310), sem consultas nem acórdãos. Antes do estudo, as duas coleções
foram conferidas contra o portal (§0).

**Como foi feito:** cerca de 200 requisições em 13/12/2026, com 1 s entre elas e um nome de cliente genérico
(`estudo-probe/1.0`). O AuliBot não foi testado nestes hosts, porque o UA dele leva um e-mail que a sessão do Claude não
envia. Uma amostra de 14 acórdãos e 10 consultas foi baixada e lida com o `pdftotext`. Nada foi gravado em `data/`.

> **TL;DR: as duas coleções saem do mesmo índice, público e sem login, que é a busca do LegisFácil.**
>
> - **O índice:** o `legisfacil.fazenda.mg.gov.br` (Next.js) tem uma API JSON, `POST /api/legisfacil/find-all`, que
>   lista por fonte e por ano o que o portal publica, com título, URL e ano, em páginas de até 500 itens e sem sessão.
>   Para as consultas, é a única lista que existe. As pastas do OpenCms não têm índice, e desde 2024 o nome do
>   arquivo traz o nome do consulente, então não dá para adivinhá-lo.
> - **Consultas de Contribuinte de 2020 em diante:** 1.199 registros, que são **1.195 consultas**: 681 em HTML (até
>   2023) e 518 em PDF (desde 2022). As 379 lacunas da numeração são números que não foram publicados (20 de 20
>   conferidos). Os dois formatos dão texto limpo. O molde é o do RJ: índice, documento e sinopse do LLM.
> - **Acórdãos do CCMG de 2020 em diante:** 6.878 registros, que são **6.875 acórdãos** de quatro colegiados (1ª, 2ª
>   e 3ª Câmaras e Câmara Especial). São PDFs do Word com texto e ementa. A numeração é contínua por câmara. Em
>   2026 o índice deixa de fora parte do que está publicado (3 de 8 lacunas testadas existem no portal), e a correção
>   é sondar as lacunas pela URL, que é previsível. O molde é o do CCRF/TIT: `## resumo` = ementa, sem LLM.
> - **A lista oficial dos acórdãos** (`ccmg.fazenda.mg.gov.br`, chamada pelas páginas "por ano e câmara" e "por
>   data") derruba a conexão de quem não é navegador logo depois do GET. Não foi contornada e não faz falta.
> - **Dado pessoal novo na frota:** desde 2024, o título e o nome do arquivo da consulta trazem o nome do
>   consulente, e cerca de 2% são pessoas físicas. A proposta é um título sem o nome (D-MGCON-5).

## 0. Antes do estudo: revisão de serviços e FAQs (13/12/2026)

A comparação foi contra a coleta de 02/11. O snapshot das FAQs de 07/11 é só a regeração do conversor do kit.

- **Serviços (153):** o catálogo segue com 21 categorias e 153 itens. 11 sys_ids trocaram. Em 7 casos é o mesmo
  serviço, recriado com sys_id novo (o ServiceNow recria itens). Os outros 4 mudaram de nome:
  - "Pagamento de ITCD" virou "Pagamento de ITCD - Emissão de DAE";
  - o protocolo do termo de autodenúncia virou "Termo de Autodenúncia eletrônico (TA-e)";
  - as duas restituições do "CET / Detran-MG" passaram a dizer só "Detran-MG".

  O sys_id antigo ainda abre a página do item (conferido em um), então nenhum link quebrou em produção. A rodada de
  atualização (`scripts/tools/atualizar-servicos.sh mg`) não é urgente.
- **FAQs (310):** as 149 do SPED estão com o mesmo texto. Nas 10 páginas da NF-e, só mudou o banner "AVISO" do topo,
  que é cromo do site e fica fora do que o parse lê. Na home mudou o quadro de paralisações, e as 7 páginas da NFC-e
  são idênticas byte a byte. A base "SRE - Dúvidas Frequentes" do CSM segue com 81 artigos (`total_articles_count`).
  O texto dos 62 artigos coletados não foi conferido, porque isso pede a sessão `g_ck` e o UA do kit, e essa coleta
  é do mantenedor.
- **Código:** não há nada a corrigir no MG. Fica registrado um ponto da frota inteira: a D-FROTA-ROBOTS pede cortesia
  de pelo menos 1 s, e o `mg.rs` usa 200 ms, assim como outros 15 scrapers de serviços e o de consultas do RS usam entre 300 e 500 ms.
- **Como foi feito:** só GETs, com nome de cliente genérico e 1 s entre eles. Nada foi gravado em `data/` nem no
  cache.

## 1. Decisões (propostas)

"Medição" quer dizer que a proposta saiu dos números do estudo. "User" quer dizer que a escolha é do mantenedor.

### Consultas

| ID | Proposta | Base |
| --- | --- | --- |
| **D-MGCON-1** | **Fonte = o índice do LegisFácil** (`find-all`, fonte "Consulta de Contribuinte", termo "consulta", um POST por ano), e o documento vem do `www.fazenda.mg.gov.br` pela URL do índice. | medição |
| **D-MGCON-2** | **Recorte: 2020 em diante** (1.195 consultas), o mesmo corte de SP, RS e RJ. | user |
| **D-MGCON-3** | **Identidade = (número, ano).** O número sai da URL (`cc<NNN>`, presente em 1.199 de 1.199) e o ano sai do campo `year` (que bate com a pasta em 1.199 de 1.199). O título do índice não serve, porque um deles é "Cc220_2021.html". Quando o índice traz dois arquivos com o mesmo número (§4.3), entra só um: o HTML, se houver; entre dois PDFs, o de URL menor. A rodada confere que os textos são iguais e, se não forem, é `Err`. | medição |
| **D-MGCON-4** | **A reformulação substitui a original.** A 109/2025 tem um 2º arquivo, "Reformulacao". Entra um documento só, com o texto e o link da reformulação, porque a resposta original deixou de valer. A alternativa é publicar as duas, com títulos distintos. | user |
| **D-MGCON-5** | **Título = `Consulta de Contribuinte nº NNN/AAAA`, sem o nome do consulente** que o índice traz desde 2024; o resto da frota também titula pelo número. O corpo fica como publicado, com o cabeçalho (PTA, consulente, regime, CNAE e origem). É o precedente do TARF, do TAT e do TIT: o acervo fica como publicado e o `auli-anon` anonimiza no caminho até o LLM. O link leva o nome no arquivo, e não há como evitar. | user |
| **D-MGCON-6** | `ementa` = o parágrafo da ementa (entre o cabeçalho e "EXPOSIÇÃO:"). `## resumo` = sinopse do LLM, como nas outras consultas. `## corpo` = do "CONSULTA DE CONTRIBUINTE Nº" até a linha da data ("…DOLT/SUTRI…, <data>."), sem as assinaturas e sem o cabeçalho e o rodapé de página do PDF. | user |
| **D-MGCON-7** | **`link` = a URL do índice**, inclusive nas 56 com `consultas_contribuintes/` duplicado, porque são essas que abrem (§4.4). | medição |
| **D-MGCON-8** | Registry: `rotulo_consulta = "Consulta de Contribuinte"` e `prompt_consultas = "prompts/mg-consultas.txt"`. | user |

### Acórdãos

| ID | Proposta | Base |
| --- | --- | --- |
| **D-CCMG-1** | **Fonte = o índice do LegisFácil** (fonte "Acórdão", termo "acórdão", POST por ano, página de 500) **mais uma sondagem no `www`**: dos números que faltam dentro da faixa de cada câmara e de alguns acima do maior. A URL é previsível. A lista oficial do `ccmg.fazenda.mg.gov.br` fica de fora (§2). | medição |
| **D-CCMG-2** | **Recorte: 2020 em diante** (6.875 acórdãos), o mesmo corte do TARF, do TAT, do CCRF e do TIT. | user |
| **D-CCMG-3** | **Colegiados: os quatro**, ou seja, a 1ª, a 2ª e a 3ª Câmaras e a Câmara Especial (CE, que julga o Recurso de Revisão). | user |
| **D-CCMG-4** | Coleção `acordaos`, sem `Kind` novo, com `tribunal = "CCMG"`, `tribunal_nome = "Conselho de Contribuintes do Estado de Minas Gerais"` e `prompt_acordaos = "prompts/mg-acordaos.txt"`, como D-TAT-4, D-CCRF-4 e D-TIT-5. | user |
| **D-CCMG-5** | **Identidade = (número, ano em 2 dígitos, câmara)**, tirados do nome do arquivo. Título como o PDF escreve: `Acórdão 25.293/26/1ª`, `Acórdão 6.090/26/CE`. As 3 cópias que estão em duas pastas de ano viram um documento, com o link da pasta do ano do número (§5.3). | user |
| **D-CCMG-6** | `## resumo` = a ementa inteira, sem LLM (D-CCRF-6, D-TAT-6, D-TIT-8). O `ementa` do cabeçalho (o assunto) = o trecho em caixa alta da ementa até o 1º ponto. `## corpo` = do cabeçalho do acórdão até a data da "Sala das Sessões", sem as assinaturas e sem o cabeçalho e o rodapé que se repetem em cada página. | user |
| **D-CCMG-7** | **O cache guarda o texto extraído, não o PDF** (D-TIT-9): cerca de 2,4 GB de PDF contra cerca de 160 MB de texto. | user |
| **D-CCMG-8** | **`link` = a URL do PDF no `www`**, a que o índice publica. O servidor redireciona para `/export/sites/fazenda/…`, mas o link fica com a URL publicada. | medição |

## 2. Fontes avaliadas

| Fonte | Veredito | Por quê |
| --- | --- | --- |
| **API do LegisFácil**, `legisfacil.fazenda.mg.gov.br/api/legisfacil/find-all` | **escolhida (para as duas)** | Lista o que o portal publica, por fonte e por ano, com a URL do documento, e responde sem login. É o que as páginas do portal mandam usar ("Para ter acesso a uma consulta específica… selecionar a fonte 'Consulta de Contribuinte'"). Está em dia: a consulta de número mais alto, a 175/2026, é de 26/11/2026, e a amostra de acórdãos vai até um disponibilizado em 06/11/2026. |
| Páginas do OpenCms (`…/legislacao_tributaria/consultas_contribuintes/` e as pastas de ano) | sem índice | A página só remete ao LegisFácil. A pasta `…/2025/` dá 404, e desde 2024 o nome do arquivo traz o consulente, então não se adivinha. |
| **Lista oficial do CCMG**, `ccmg.fazenda.mg.gov.br/ac?ano=&camara=` (por ano e câmara) e `/ad?ano=&mes=` (por data de disponibilização) | **descartada** | É o XHR das páginas do `www`. O TLS fecha normalmente, mas a conexão leva reset logo depois do GET para o Python e para o curl. Não foi testada com cabeçalhos de navegador, porque isso seria contornar o filtro. Daria a lista oficial com uma decisão no molde da D-RJ-WAF (Chromium), mas o LegisFácil, com a sondagem, já cobre. |
| Consulta por matéria (`…/acordaos/materia/…`) | não precisa | É um índice temático de tópicos, não uma lista completa. |
| SIARE | fora | É o protocolo da consulta, com login. |
| Sites de terceiros (LegisWeb e outros) | descartados | Não são fonte oficial. |

## 3. Acesso

- **`www.fazenda.mg.gov.br`:** OpenCms. O `robots.txt` dá 404, o TLS valida sem âncora embutida, e cada resposta
  leva de 0,4 a 1 s. Os PDFs e HTMLs redirecionam para `/export/sites/fazenda/<mesmo caminho>`.
  **Codificação:** o HTML das consultas é Latin-1 (o cabeçalho HTTP diz `ISO-8859-1`), e a meta da página traz
  `charset=` vazio. É export do Word (`MsoNormal`), então deve ser lido como Windows-1252, como no CCRF.
- **`legisfacil.fazenda.mg.gov.br`:** Next.js App Router. O `robots.txt` dá 404 e as páginas têm
  `<meta name="robots" content="noindex">`. A API:
  - `GET /api/legisfacil/find-all-source` lista 9 fontes, todas `"permissao": "PUBLICA"`: Acórdão, Comunicado,
    Consulta de Contribuinte, Decreto, Instrução Normativa, Lei, Orientação Tributária, Portaria e Resolução. Cada
    fonte traz o caminho dela no OpenCms.
  - `POST /api/legisfacil/find-all` recebe `{"page", "size", "txtSearch", "fontes": ["<nome>"], "anoInicio",
    "anoFim"}`. O `txtSearch` e o `fontes` são obrigatórios: sem eles, a resposta é 400 com o campo nomeado. A
    fonte vai **pelo nome**; pelo id, a busca devolve 0. O `size` aceita até 500 (o ano de 2021 dos acórdãos, com
    1.419 itens, veio em 3 páginas). A resposta é `{page, totalPages, totalItems, documents: [{id, title, url,
    year, restrict, fragmentText, category, extension, …}]}`, sem cookie nem sessão.
  - **O termo:** a busca é textual. "consulta" e "acórdão" pegam tudo: com um 2º termo ("resposta" e "ementa"), os
    totais por ano são os mesmos nas consultas (7 de 7 anos) e, nos acórdãos, ficam 1 abaixo em 3 anos.
  - O bundle também tem login (next-auth), histórico e um chat (`/api/chat/question`). Nada disso foi usado.
- **`ccmg.fazenda.mg.gov.br`:** dá reset depois do GET (§2).
- **Custo de uma rodada:**
  - **Consultas:** o índice são 7 POSTs. A 1ª rodada são cerca de 1.195 GETs (uns 25 min); as seguintes são o
    índice e as consultas inéditas, umas 15 por mês.
  - **Acórdãos:** o índice são cerca de 16 POSTs, a 1ª rodada são cerca de 6.875 PDFs de 347 KB em média (2 a 3 h
    com a cortesia) e a sondagem são umas 60 URLs. Depois, por rodada, o índice, os acórdãos inéditos e a sondagem.

## 4. Consultas de Contribuinte

### 4.1 O acervo (índice de 13/12/2026)

| Ano | Registros | Números distintos | HTML | PDF | Maior nº | Números sem consulta |
| --- | --- | --- | --- | --- | --- | --- |
| 2020 | 185 | 185 | 185 | 0 | 233 | 48 |
| 2021 | 222 | 222 | 222 | 0 | 270 | 48 |
| 2022 | 184 | 183 | 183 | 1 | 241 | 58 |
| 2023 | 154 | 153 | 91 | 63 | 212 | 59 |
| 2024 | 160 | 159 | 0 | 160 | 200 | 41 |
| 2025 | 166 | 165 | 0 | 166 | 243 | 78 |
| 2026 | 128 | 128 | 0 | 128 | 175 | 47 |
| **Total** | **1.199** | **1.195** | **681** | **518** | | **379** |

O ritmo é de 150 a 220 consultas publicadas por ano, ou 12 a 18 por mês.

### 4.2 Completude

- **As lacunas são números não publicados.** Em 2020 e 2021 o nome do arquivo é previsível (`cc<NNN>_<AAAA>.html`).
  Das 20 lacunas sorteadas nesses anos, 19 dão 404 no portal. A 20ª é a 220/2021, que está no índice com o título
  "Cc220_2021.html" e que o parse por título não tinha reconhecido.
- **Desde 2024 a completude não se confere de fora**, porque o nome do arquivo traz o consulente. Fica a palavra do
  índice, que bateu em 2020–2021.

### 4.3 Mais de um arquivo para o mesmo número

| Consulta | No índice |
| --- | --- |
| 049/2022 | um HTML e um PDF com o nome do consulente |
| 064/2023 | um HTML e um PDF |
| 032/2024 | dois PDFs, um sem e outro com o nome do consulente |
| 109/2025 | a original e a "Reformulacao" (D-MGCON-4) |

### 4.4 URLs

- 1.138 seguem `…/consultas_contribuintes/<AAAA>/cc<NNN>_<AAAA>[_<Consulente>].{html,pdf}`.
- 56, todas de 2026, estão em `…/consultas_contribuintes/consultas_contribuintes/2026/…`. **Essa é a URL que abre:**
  sem a pasta duplicada, dá 404.
- 5 fogem do padrão no nome do arquivo (2 sem o ano e 3 com hífen no lugar do `_`), mas todas começam por
  `cc<NNN>`.

### 4.5 O documento

O HTML tem cerca de 36 KB e o PDF cerca de 180 KB. O texto tem mediana de 8,4 mil caracteres (de 4,5 mil a 18,6 mil
na amostra), e as 10 consultas da amostra têm as mesmas seções:

```text
CONSULTA DE CONTRIBUINTE Nº 028/2020
PTA Nº : 45.0000…
CONSULENTE : <razão social ou nome>
REGIME DE RECOLHIMENTO : …        (nos PDFs)
CNAE PRINCIPAL : …                (nos PDFs)
ORIGEM : <município> - MG
<EMENTA: tema em caixa alta – tema – … – a tese em uma ou duas frases>
EXPOSIÇÃO: …
CONSULTA: 1 – … 2 – …
RESPOSTA: …
DOT/DOLT/SUTRI/SEF, 22 de janeiro de 2020.                       (HTML)
Divisão de Orientação Tributária/DOLT/SUTRI, 26 de novembro de 2026.   (PDF)
<assinaturas dos servidores>
```

- Os PDFs saem do Word ("Microsoft Word para Microsoft 365"), e o `pdftotext` leu limpo todos os da amostra e dos
  testes (8 de 8). Cada página repete o cabeçalho "Secretaria de Estado de Fazenda / Subsecretaria da Receita
  Estadual / Superintendência de Tributação / Educação Fiscal: Compromisso de cada um. Benefício para todos." e
  termina com o rodapé "1/3", que precisam sair do corpo.
- O HTML tem o texto dentro da página do OpenCms (menu e rodapé do site). O corpo vai do "CONSULTA DE CONTRIBUINTE
  Nº" até a linha da data.

### 4.6 Dados pessoais

- 388 títulos e 385 nomes de arquivo trazem o consulente (1 em 2022, 93 em 2024, 166 em 2025 e 128 em 2026). Por
  heurística, de 8 a 9 desses nomes são de pessoas físicas, cerca de 2%. O estudo não reproduz nenhum.
- O corpo de todas tem a linha `CONSULENTE` e o número do PTA. No resto da frota, a fonte publica sem o nome (o RS
  escreve "Requerente : XXX"; SP, PR, SC e RJ dizem "a consulente"), então o MG é a primeira fonte que publica o nome.
  A proposta (D-MGCON-5) tira o nome do título e mantém o corpo como publicado, no precedente dos acórdãos.

## 5. Acórdãos do CCMG

### 5.1 O acervo (índice de 13/12/2026)

Acórdãos distintos, pelo ano do próprio número (o `aa` de `25.293/26/1ª`), já sem as 3 cópias do §5.3:

| Ano | 1ª Câmara | 2ª Câmara | 3ª Câmara | Câmara Especial | Total |
| --- | --- | --- | --- | --- | --- |
| 2020 | 191 | 159 | 174 | 76 | 600 |
| 2021 | 301 | 541 | 402 | 175 | 1.419 |
| 2022 | 315 | 287 | 387 | 115 | 1.104 |
| 2023 | 307 | 279 | 367 | 103 | 1.056 |
| 2024 | 295 | 248 | 342 | 143 | 1.028 |
| 2025 | 287 | 251 | 325 | 108 | 971 |
| 2026 | 224 | 177 | 202 | 94 | 697 |
| **Total** | **1.920** | **1.942** | **2.199** | **814** | **6.875** |

Pelo ano do índice (o campo `year`, que é a pasta), são 6.878 registros: 601 em 2020, 1.105 em 2022 e 1.029 em
2024.

O 2020 baixo não é falha do índice: a numeração de cada câmara é contínua nesse ano (§5.2).

### 5.2 Numeração e completude

- **A URL é previsível:** `…/conselho_contribuintes/acordaos/<AAAA>/<1|2|3|s>/<número><aa><1|2|3|ce>.pdf`. Por
  exemplo, a 25.293/26/1ª fica em `2026/1/25293261.pdf` e a 6.090/26/CE em `2026/s/609026ce.pdf`. Os 6.878 registros
  seguem esse padrão. Em 3 deles a pasta não é a do ano do número (§5.3).
- **A numeração é contínua por câmara, inclusive de um ano para o outro.** De 2020 a 2025 falta um número só, o
  23.555/23/2ª. Em 2026 as faixas são: 1ª, de 25.182 a 25.421; 2ª, de 24.116 a 24.307; 3ª, de 25.464 a 25.684; CE, de 6.023 a
  6.123.
- **Em 2026 faltam 57 números dentro das faixas.** Dos 8 testados no portal, 3 estão publicados e não aparecem no
  índice sob nenhum ano, e 5 dão 404, ou seja, ainda não foram publicados. Acima do maior número de cada câmara, os 4
  testados dão 404. O índice, portanto, atrasa ou perde parte do que está publicado, e a sondagem das lacunas
  (D-CCMG-1) resolve.

### 5.3 O mesmo acórdão em duas pastas

Três PDFs estão em duas pastas de ano, com o mesmo nome de arquivo: o 24.073/22/1ª (pastas 2020 e 2022), o
23.337/23/2ª (2022 e 2023) e o 23.613/23/2ª (2023 e 2024). Por isso são 6.878 registros e 6.875 acórdãos.

### 5.4 O documento

São PDFs do Word, de 7 a 12 páginas e 347 KB em média, com texto de mediana 23 mil caracteres (de 5,6 mil a 56 mil
na amostra). Os 14 da amostra têm as mesmas seções:

```text
CONSELHO DE CONTRIBUINTES DO ESTADO DE MINAS GERAIS
Acórdão: 25.293/26/1ª                Rito: Sumário | Ordinário
PTA/AI: …
Impugnação: … | Recurso de Revisão: …                (na CE)
Impugnante | Recorrente | Autuado | Coobrigado: <nome>, IE ou CPF
Proc. S. Passivo: <procuradores>
Origem: DF/<município>
EMENTA
<TEMA – TEMA – TEMA. A tese… Lançamento procedente. Decisão unânime.>
RELATÓRIO …
DECISÃO …
Sala das Sessões, <data>.
<assinaturas>
```

- 14 de 14 têm EMENTA, RELATÓRIO, DECISÃO e "Sala das Sessões", e o texto vem limpo pelo `pdftotext`.
- Cada página repete "CONSELHO DE CONTRIBUINTES DO ESTADO DE MINAS GERAIS" no topo e, embaixo, "<número> <página>" e
  "Disponibilizado no Diário Eletrônico em dd/mm/aaaa - Cópia WEB". Essa é a data de publicação, presente em 12 dos
  14. Os outros 2, de 2021 e 2023, só têm a data da sessão.

### 5.5 Dados pessoais

O cabeçalho dá nome às partes, com IE e, quando é pessoa física, CPF, e também aos procuradores. 10 dos 14 da
amostra citam um CPF. É o caso do TARF (183 acórdãos com CPF), do TAT e do TIT: o acervo fica como publicado e o
`auli-anon` anonimiza no caminho até o LLM.

## 6. Encaixe no Auli

- **Consultas:** um `.md` por consulta em `data/mg/docs/consultas/` (o nome é o slug do título, como nos outros estados), com `titulo` = o número (D-MGCON-5), trilha vazia, `ementa`, `link`,
  `## resumo` da sinopse e `## corpo`. O pipeline é `auli-scraper-mg consultas`, depois `auli-collections mg
  sinopse` e depois `scripts/build-packs.sh mg consultas`. No registry, a `mg` ganha `consultas` com o rótulo e o
  prompt da D-MGCON-8.
- **Acórdãos:** um `.md` por acórdão em `data/mg/docs/acordaos/` (o nome é o slug do título), mais a
  árvore câmara → ano, como a do CCRF. O pipeline é `auli-scraper-mg acordaos` e depois `scripts/build-packs.sh mg
  acordaos`, sem sinopse. No registry, entram os campos da D-CCMG-4.
- **Um crate só:** o `auli-scraper-mg` ganha dois subcomandos, ao lado de `servicos`, `faqs` e `all`.

## 7. Plano

1. **`consultas.rs`**, no molde do `auli-scraper-rj/src/consultas.rs`: o PDF pelo `kit::pdf::extrair`, sem as linhas
   que se repetem na mesma posição em metade das páginas ou mais; o HTML decodificado como Windows-1252 e passado
   pelo `kit::html::html_para_texto`.
2. **`acordaos.rs`**, no molde do CCRF e do TIT: índice, sondagem das lacunas, PDF convertido em texto e cache do
   texto (D-CCMG-7).
3. **Guardas** (todas antes de gravar):
   - o total de um ano caiu em relação à rodada anterior (o índice não encolhe), ou a API devolveu 400 ou 0;
   - o número não saiu da URL;
   - dois arquivos do mesmo número com textos diferentes (D-MGCON-3);
   - registro com `restrict: true` fica fora e é contado (hoje são 0);
   - documento sem as marcas (EXPOSIÇÃO e RESPOSTA, ou EMENTA e DECISÃO) é listado e fica fora.
4. **Fixtures:** uma consulta em HTML, uma em PDF, um acórdão de câmara, um da CE e uma resposta JSON do `find-all`.
5. **Rodadas incrementais** com o índice sempre da rede, que é a lição do SC #248 e do SP/PR #251. Só o documento
   inédito é baixado.
6. **UA:** o AuliBot (D-FROTA-UA), testado no 1º GET de cada host. O estudo usou um nome genérico (ver o início deste estudo).
7. **Ordem:** as consultas primeiro (menores, cerca de 25 min), depois os acórdãos.

## 8. Riscos e pendências

- **A API do LegisFácil é interna** e não tem documentação: um redesenho do front pode mudar a rota ou o corpo. As
  guardas do §7 param a rodada. Para os acórdãos há plano B, que é sondar a faixa inteira de cada câmara (a numeração
  é contínua), pagando os 404. Para as consultas não há plano B.
- **O índice dos acórdãos perde parte do publicado em 2026** (§5.2). A sondagem cobre, desde que a URL continue
  previsível.
- **As consultas de 2024 em diante não se conferem fora do índice** (§4.2).
- **Reformulações:** o índice não marca a reformulação a não ser pelo nome do arquivo ("Reformulacao"). Uma
  reformulação nomeada de outro jeito entraria como duplicata, e a guarda da D-MGCON-3 a pegaria.
- **O host `ccmg.`:** se a SEF-MG mover os PDFs dos acórdãos para lá, a coleta para, e fica a decisão do molde
  D-RJ-WAF.

## 9. Achados laterais (fora do escopo)

- **Orientações Tributárias da DOLT/SUTRI:** o LegisFácil tem 21, de 2004 a 2016, e nenhuma depois disso. São as
  orientações que o [ESTUDO-MG-Faqs.md](faqs/ESTUDO-MG-Faqs.md) §11.5 deixou de fora como candidatas a coleção
  própria. Ficam fora do corte de 2020.
- **As outras fontes do LegisFácil** (Comunicado, Decreto, Instrução Normativa, Lei, Portaria e Resolução) são
  legislação: candidatas à coleção `legislacao` do MG, se um dia vier.
- **O catálogo de serviços** já tem "Consultas e Orientações da Legislação do ICMS" e a categoria "Consulta de
  Contribuinte" (2 itens), que explicam como formular uma consulta. Não mudam nada aqui.
- **Cortesia abaixo de 1 s nos scrapers de serviços** da frota (§0).
