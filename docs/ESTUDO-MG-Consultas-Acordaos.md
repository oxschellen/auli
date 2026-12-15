# ESTUDO — Consultas de Contribuinte da SEF-MG e acórdãos do CCMG (coleções `consultas` e `acordaos` da entidade `mg`)

**Data:** 2026-12-13. **Estado:** as decisões do §1 foram aprovadas pelo mantenedor em 13/12/2026 e estão
implementadas no `auli-scraper-mg` (§10). A 1ª coleta rodou em 14/12/2026 (§11).
**Órgãos:** a DOLT/SUTRI (Diretoria de Orientação e Legislação Tributária, da Superintendência de Tributação)
responde às consultas. O CCMG (Conselho de Contribuintes do Estado de Minas Gerais) julga o contencioso
administrativo e faz em MG o papel do TARF no RS, do TAT em SC, do CCRF no PR e do TIT em SP.
**Hoje a `mg` tem** `servicos` (153) e `faqs` (310), sem consultas nem acórdãos. Antes do estudo, as duas coleções
foram conferidas contra o portal (§0).

**Como foi feito:** cerca de 1.950 requisições em 13/12/2026, sempre uma de cada vez por host, com 1 s entre elas e
um nome de cliente genérico (`estudo-probe/1.0`). A maior parte foi a varredura do Diário Eletrônico do CC/MG (774
datas) e a da consulta por matéria (872 páginas), as duas no §5.6 e no §5.7. O AuliBot não foi testado nestes hosts,
porque o UA dele leva um e-mail que a sessão do Claude não envia. Uma amostra de 14 acórdãos e 10 consultas foi
baixada e lida com o `pdftotext`. Nada foi gravado em `data/`.

> **TL;DR: as consultas saem da busca do LegisFácil, e os acórdãos saem do Diário Eletrônico do CC/MG.**
>
> - **Consultas:** o `legisfacil.fazenda.mg.gov.br` (Next.js) tem uma API JSON, `POST /api/legisfacil/find-all`,
>   que lista por fonte e por ano o que o portal publica, com título, URL e ano, em páginas de até 500 itens e sem
>   sessão. É a única lista das consultas: as pastas do OpenCms não têm índice, desde 2024 o nome do arquivo traz o
>   nome do consulente (então não dá para adivinhá-lo) e as consultas não passam pelo Diário Eletrônico.
> - **Consultas de Contribuinte de 2020 em diante:** 1.199 registros, que são **1.195 consultas**: 681 em HTML (até
>   2023) e 518 em PDF (desde 2022). As 379 lacunas da numeração são números que não foram publicados (20 de 20
>   conferidos). Os dois formatos dão texto limpo. O molde é o do RJ: índice, documento e sinopse do LLM.
> - **Acórdãos do CCMG de 2020 em diante: 6.884**, de quatro colegiados (1ª, 2ª e 3ª Câmaras e Câmara Especial). São
>   PDFs do Word com texto e ementa, e o molde é o do CCRF/TIT: `## resumo` = ementa, sem LLM.
> - **O índice dos acórdãos é o Diário Eletrônico do CC/MG** (`diarioeletronicoccmg.fazenda.mg.gov.br`), que é a
>   publicação oficial. Um GET dá as datas de disponibilização e um POST por data dá os acórdãos do dia, com o link
>   do PDF. De 2020 a 2025 ele bate acórdão por acórdão com o LegisFácil (6.178 = 6.178). Em 2026 ele tem os 26 que
>   o LegisFácil perdeu, e o LegisFácil tem 17 PDFs que ainda não saíram no Diário.
> - **A consulta por matéria** (páginas estáticas do `www`) classifica 6.867 dos 6.884 acórdãos numa árvore
>   matéria → subtítulo → tópico, com o resultado do julgamento. É a candidata a `trilha` (D-CCMG-9).
> - **A lista do `ccmg.fazenda.mg.gov.br`** (páginas "por ano e câmara", "por data" e Ementário) está fora do ar
>   para todos: não carrega nem no navegador do mantenedor. Não faz falta.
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

## 1. Decisões (aprovadas em 13/12/2026)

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
| **D-CCMG-1** | **Fonte = o Diário Eletrônico do CC/MG** (§5.6): o calendário de datas (1 GET) e as decisões de cada data (1 POST), com o PDF no `www`. Na 1ª rodada são as 774 datas de 2020 em diante (cerca de 1 h). Depois, por rodada, o calendário e as datas novas, mais as 5 últimas já vistas, porque um acórdão pode ser republicado (1 em 713 em 2026). O LegisFácil com a sondagem das lacunas, que daria o mesmo resultado, fica como plano B (§8). | medição |
| **D-CCMG-2** | **Recorte: 2020 em diante** (6.884 acórdãos no Diário em 13/12/2026), o mesmo corte do TARF, do TAT, do CCRF e do TIT. | user |
| **D-CCMG-3** | **Colegiados: os quatro**, ou seja, a 1ª, a 2ª e a 3ª Câmaras e a Câmara Especial (CE, que julga o Recurso de Revisão). | user |
| **D-CCMG-4** | Coleção `acordaos`, sem `Kind` novo, com `tribunal = "CCMG"`, `tribunal_nome = "Conselho de Contribuintes do Estado de Minas Gerais"` e `prompt_acordaos = "prompts/mg-acordaos.txt"`, como D-TAT-4, D-CCRF-4 e D-TIT-5. | user |
| **D-CCMG-5** | **Identidade = (número, ano em 2 dígitos, câmara)**, tirados do nome do arquivo. Título como o PDF escreve: `Acórdão 25.293/26/1ª`, `Acórdão 6.090/26/CE`. As 3 cópias que estão em duas pastas de ano viram um documento, com o link da pasta do ano do número (§5.3). | user |
| **D-CCMG-6** | `## resumo` = a ementa inteira, sem LLM (D-CCRF-6, D-TAT-6, D-TIT-8). O `ementa` do cabeçalho (o assunto) = o trecho em caixa alta da ementa até o 1º ponto. `## corpo` = do cabeçalho do acórdão até a data da "Sala das Sessões", sem as assinaturas e sem o cabeçalho e o rodapé que se repetem em cada página. | user |
| **D-CCMG-7** | **O cache guarda o texto extraído, não o PDF** (D-TIT-9): cerca de 2,4 GB de PDF contra cerca de 160 MB de texto. | user |
| **D-CCMG-8** | **`link` = a URL do PDF no `www`**, a que o Diário publica, mas em `https`: as 9.109 linhas do Diário trazem `http://`, e o LegisFácil já usa `https://`. O servidor redireciona para `/export/sites/fazenda/…`, mas o link fica com a URL publicada. | medição |
| **D-CCMG-9** | **`trilha` = a classificação da consulta por matéria** (§5.7), no formato `Matéria > Subtítulo > Tópico`. É uma novidade nos acórdãos, que até aqui têm trilha vazia. 49% dos acórdãos de 2020+ (3.392 de 6.867) estão em mais de um tópico, e a proposta é levar todos, separados por ` · `, na ordem da árvore. Os 17 sem classificação ficam com trilha vazia. A árvore são 872 páginas, cerca de 1 h 45 min por rodada, e não tem como saber o que mudou: ela entra no subcomando à parte `acordaos-materias`, para rodar uma vez por mês, e cada rodada reescreve a trilha dos `.md`. | user |
| **D-CCMG-10** | **Acórdão que ainda não saiu no Diário fica de fora**, mesmo com o PDF no `www`. Hoje são 17, que o LegisFácil já indexa. O PDF deles ainda não tem o carimbo "Disponibilizado no Diário Eletrônico em …", então deve ser trocado quando sair. Entram na rodada em que forem publicados. | medição |

## 2. Fontes avaliadas

| Fonte | Veredito | Por quê |
| --- | --- | --- |
| **API do LegisFácil**, `legisfacil.fazenda.mg.gov.br/api/legisfacil/find-all` | **escolhida para as consultas; plano B dos acórdãos** | Lista o que o portal publica, por fonte e por ano, com a URL do documento, e responde sem login. É o que as páginas do portal mandam usar ("Para ter acesso a uma consulta específica… selecionar a fonte 'Consulta de Contribuinte'"). Está em dia: a consulta de número mais alto, a 175/2026, é de 26/11/2026. Nos acórdãos, indexa o PDF quando ele chega ao `www`, antes do Diário (17 hoje), e em 2026 perdeu 26 que estão publicados (§5.2). |
| **Diário Eletrônico do CC/MG**, `diarioeletronicoccmg.fazenda.mg.gov.br/opendiario/` | **escolhida para os acórdãos** | É onde o CC/MG publica as decisões (Decreto 46.185/2013 e Resolução 4.632/2014, Anexo Único, item 2.3), e a data dele é a que conta prazo. O calendário e a lista do dia respondem sem login nem sessão. De 2020 a 2025 bate acórdão por acórdão com o LegisFácil, e em 2026 tem os 26 que o LegisFácil perdeu (§5.6). |
| "Pesquisar Decisões" do mesmo Diário (`consultar_decisoes_resultado.jsp`, por período) | não precisa | Devolve 5 linhas por página, e a página seguinte depende da sessão (novembro/2026: 88 resultados em 18 páginas). A lista por data dá o mesmo em 1 pedido por dia. |
| Diário Eletrônico geral, `diarioeletronico.fazenda.mg.gov.br/opendiariogeral/` (pasta SUTRI) | sem consultas | A SUTRI publica ali editais de regime especial (153 com "edital"), e a busca por "consulta" na pasta dela dá 0. A "reformulação de ofício de consulta" do item 6.3 do Anexo não aparece. |
| Páginas do OpenCms (`…/legislacao_tributaria/consultas_contribuintes/` e as pastas de ano) | sem índice | A página só remete ao LegisFácil. A pasta `…/2025/` dá 404, e desde 2024 o nome do arquivo traz o consulente, então não se adivinha. |
| **Lista do CCMG**, `ccmg.fazenda.mg.gov.br/ac?ano=&camara=` (por ano e câmara) e `/ad?ano=&mes=` (por data de disponibilização) | **fora do ar** | É o XHR das páginas "por ano e câmara", "por data de disponibilização" e do Ementário no `www`. A conexão leva reset logo depois do GET para o Python, o curl e o Chromium headless. Com o UA de navegador (molde D-RJ-WAF, autorizado para 1 teste), a lista fica em "Carregando" nas 28 páginas, e no navegador do mantenedor também não carrega. Então não é filtro de robô: o serviço está fora para todos. O Diário dá a mesma lista. |
| "Consulta por palavra chave" (`…/acordaos/consulta-por-palavra-chave`) | fora do ar | Redireciona (307) para `http://www6.fazenda.mg.gov.br/sifweb/`, que não resolve no DNS. |
| **Consulta por matéria** (`…/acordaos/materia/tit<N>.html` → `<N>/subtit<M>.html` → `<N>/<M>/topico<K>.html`) | **escolhida para a `trilha`** | HTML estático no `www`, sem XHR. 47 matérias, 287 subtítulos e 538 tópicos, que classificam 6.867 dos 6.884 acórdãos de 2020+, com rito, data, resultado e vídeo da sessão (§5.7). Não serve de índice: chega depois do Diário (2 dos 706 de 2026 ainda sem tópico). |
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
- **`diarioeletronicoccmg.fazenda.mg.gov.br`:** OpenCms com módulo JSP próprio (jQuery 1.8, "Versão 0.28"). O
  `http://` redireciona para `https://…/opendiario/`. Duas rotas, sem cookie nem sessão:
  - `GET /opendiario/opencms/system/modules/br.gov.mg.sef.diarioeletronico/elements/carregaCalendario.jsp` devolve
    um JSON `{"data1": "06-03-2014", …}` com as 1.642 datas que têm disponibilização (até 11/12/2026).
  - `POST …/elements/consultar_pubdia_resultado_Decisao.jsp`, formulário `date=dd/mm/aaaa&tipo=decisao`, devolve a
    tabela HTML do dia, sem paginação. Cada linha traz PTA, data do julgamento, rito (SU/OR), o acórdão com o link
    do PDF, autuado e recorrente com CPF, CNPJ ou IE, procurador, câmara e o Comunicado ou a Intimação que o
    publicou. A 1ª linha é o cabeçalho.
  - Cada resposta levou de 0,5 a 5 s. As 774 datas de 2020 em diante saíram sem nenhuma falha.
- **`ccmg.fazenda.mg.gov.br`:** fora do ar para todos (§2).
- **Custo de uma rodada:**
  - **Consultas:** o índice são 7 POSTs. A 1ª rodada são cerca de 1.195 GETs (uns 25 min); as seguintes são o
    índice e as consultas inéditas, umas 15 por mês.
  - **Acórdãos:** na 1ª rodada, o índice são 775 pedidos ao Diário (cerca de 1 h) e os PDFs são cerca de 6.884, de
    347 KB em média (2 a 3 h com a cortesia). Depois, por rodada, o calendário, as datas novas mais as 5 últimas e os
    acórdãos inéditos: cerca de 2 datas e de 15 a 30 acórdãos por semana. A árvore por matéria (D-CCMG-9) são 872 páginas
    à parte, de 18 KB a 1,1 MB e de 5 a 8 s cada (cerca de 1 h 45 min).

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

### 5.1 O acervo (Diário de 13/12/2026)

Acórdãos distintos disponibilizados no Diário Eletrônico, pelo ano do próprio número (o `aa` de `25.293/26/1ª`):

| Ano | 1ª Câmara | 2ª Câmara | 3ª Câmara | Câmara Especial | Total |
| --- | --- | --- | --- | --- | --- |
| 2020 | 191 | 159 | 174 | 76 | 600 |
| 2021 | 301 | 541 | 402 | 175 | 1.419 |
| 2022 | 315 | 287 | 387 | 115 | 1.104 |
| 2023 | 307 | 279 | 367 | 103 | 1.056 |
| 2024 | 295 | 248 | 342 | 143 | 1.028 |
| 2025 | 287 | 251 | 325 | 108 | 971 |
| 2026 | 221 | 183 | 203 | 99 | 706 |
| **Total** | **1.917** | **1.948** | **2.200** | **819** | **6.884** |

De 2020 a 2025, o índice do LegisFácil tem os mesmos números, acórdão por acórdão. Em 2026 ele tem 697: 680 em
comum, 17 que o Diário ainda não publicou (D-CCMG-10) e 26 a menos (§5.2). Pelo campo `year` do LegisFácil, que é a
pasta, são 6.878 registros, porque 3 PDFs estão em duas pastas (§5.3).

Nenhum acórdão de número /19 foi disponibilizado em 2020. O 2020 baixo (74 datas no Diário, contra 125 a 129 nos
anos seguintes) não é falha do índice: a numeração de cada câmara é contínua nesse ano (§5.2).

### 5.2 Numeração e completude

- **A URL é previsível:** `…/conselho_contribuintes/acordaos/<AAAA>/<1|2|3|s>/<número><aa><1|2|3|ce>.pdf`. Por
  exemplo, a 25.293/26/1ª fica em `2026/1/25293261.pdf` e a 6.090/26/CE em `2026/s/609026ce.pdf`. As 9.109 linhas
  do Diário e os 6.878 registros do LegisFácil seguem esse padrão.
- **A numeração é contínua por câmara, inclusive de um ano para o outro.** De 2020 a 2025 falta um número só, o
  23.555/23/2ª, que dá 404 no `www` e não está no Diário: não foi publicado.
- **Em 2026, no Diário,** as faixas são: 1ª, de 25.182 a 25.405; 2ª, de 24.116 a 24.305; 3ª, de 25.464 a 25.684;
  CE, de 6.023 a 6.123. Dentro delas faltam 30 números: 17 já estão no `www` e no LegisFácil, sem o carimbo do
  Diário (D-CCMG-10), e o resto dá 404.
- **O LegisFácil perdeu 26 acórdãos de 2026** que estão no Diário e no `www`: 7 da 1ª, 8 da 2ª, 5 da 3ª e 6 da
  CE. A sondagem das lacunas do índice no `www` (78 URLs: as lacunas de 2026, o 23.555/23/2ª e 5 números acima do
  maior de cada câmara) achou exatamente esses 26, e o Diário não tem nenhum outro. Acima do maior número, 20 de
  20 dão 404.

### 5.3 O mesmo acórdão em duas pastas

Três PDFs estão em duas pastas de ano, com o mesmo nome de arquivo: o 24.073/22/1ª (pastas 2020 e 2022), o
23.337/23/2ª (2022 e 2023) e o 23.613/23/2ª (2023 e 2024). Por isso o LegisFácil tem 6.878 registros. O Diário e a
consulta por matéria apontam a pasta do ano do número nos três (2022, 2023 e 2023), o critério da D-CCMG-5.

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

### 5.6 O Diário Eletrônico do CC/MG

O Decreto 46.185/2013 criou o Diário Eletrônico da SEF-MG, e a Resolução 4.632/2014 (Anexo Único, item 2.3) põe nele
as "decisões da Câmara Especial e das Câmaras de Julgamento". A página do Diário no índice de Legislação Tributária
só traz essas duas normas. O link para o Diário do CC/MG está na home do Conselho
(`/secretaria/conselho_contribuintes/`).

- **Calendário:** 1.642 datas de 06/03/2014 a 11/12/2026, das quais 774 são de 2020 em diante (74, 129, 125, 125,
  110, 112 e 99 por ano).
- **As 774 datas de 2020 em diante** deram 9.109 linhas e 6.884 acórdãos distintos, sem nenhuma linha sem PDF. Um
  acórdão aparece em mais de uma linha quando há mais de uma parte ou coobrigado (até 12 linhas no mesmo dia). Em
  2026, só 1 de 713 saiu em duas datas (o 24.153/26/2ª, em 17/07 e 22/07).
- **O tipo de publicação**, em 2026: 699 linhas de Comunicado e 261 de Intimação. O rito: 625 SU e 335 OR.
- **A data da linha é a data de disponibilização**, a mesma do carimbo no rodapé do PDF e a da consulta por
  matéria (12.674 de 12.674 linhas). Pelo art. 3º do Decreto, a publicação é o 1º dia útil seguinte.
- **O link do PDF** é `http://www.fazenda.mg.gov.br/secretaria/conselho_contribuintes/acordaos/…` (D-CCMG-8).
- **Dados pessoais:** a tabela traz nome e CPF de pessoa física, como o cabeçalho do PDF. O scraper só lê o número,
  o link, a data, o rito e a câmara.
- **O mesmo Diário** tem as Pautas e os Atos da Presidência (`consultar_pubdia_resultado_Pauta.jsp` e `…_Ato.jsp`),
  fora do escopo.

### 5.7 A consulta por matéria

São páginas estáticas no `www`, montadas pelo CC/MG a partir de 01/01/2010 (há outra árvore até 31/12/2009):

- **47 matérias** (ALÍQUOTA DE ICMS, BASE DE CÁLCULO, IPVA, ITCD - CAUSA MORTIS, MERCADORIA - SAÍDA DESACOBERTADA…),
  **287 subtítulos** e **538 tópicos**, com `[OUTROS]` em vários níveis. Uma rodada são 872 páginas, sem falha, de
  18 KB a 1,1 MB (mediana de 22 KB).
- **Cada linha** traz o acórdão com o link do PDF e o link do vídeo da sessão no YouTube, no minuto do julgamento
  (6.865 de 6.867), mais rito (S/O), data de disponibilização, resultado, pedido de retificação e reforma, e o
  acórdão da CE que reviu a decisão, com a reforma (1.677 linhas).
- **Cobertura de 2020 em diante:** 6.867 dos 6.884 acórdãos do Diário (99,8%), e nenhum fora dele. Ficam sem tópico
  1 de 2020, 2 de 2021, 6 de 2023, 4 de 2024, 2 de 2025 e 2 de 2026.
- **Mais de um tópico:** 3.475 acórdãos têm uma classificação, 1.666 têm duas, 1.210 têm três e 516 têm de quatro a
  onze. São 12.674 linhas no total, das quais 870 caem em `[OUTROS]`. A trilha tem 3 níveis em 10.058 linhas e 2 em
  2.616 (subtítulo sem tópico).
- **Resultado:** 166 fórmulas. As mais comuns são "Lançamento procedente. Decisão unânime." (4.590 linhas),
  "Lançamento parcialmente procedente. Decisão unânime." (1.771) e "Impugnação improcedente. Decisão unânime." (707).
  Não entra no `.md` (o resultado já está na ementa).

## 6. Encaixe no Auli

- **Consultas:** um `.md` por consulta em `data/mg/docs/consultas/` (o nome é o slug do título, como nos outros estados), com `titulo` = o número (D-MGCON-5), trilha vazia, `ementa`, `link`,
  `## resumo` da sinopse e `## corpo`. O pipeline é `auli-scraper-mg consultas`, depois `auli-collections mg
  sinopse` e depois `scripts/build-packs.sh mg consultas`. No registry, a `mg` ganha `consultas` com o rótulo e o
  prompt da D-MGCON-8.
- **Acórdãos:** um `.md` por acórdão em `data/mg/docs/acordaos/` (o nome é o slug do título), mais a
  árvore câmara → ano, como a do CCRF, e a `trilha` da consulta por matéria (D-CCMG-9). O pipeline é
  `auli-scraper-mg acordaos` e depois `scripts/build-packs.sh mg acordaos`, sem sinopse. A trilha vem do
  `auli-scraper-mg acordaos-materias`, uma vez por mês, seguido do mesmo `build-packs`. No registry, entram os campos
  da D-CCMG-4.
- **Um crate só:** o `auli-scraper-mg` ganha três subcomandos (`consultas`, `acordaos` e `acordaos-materias`), ao
  lado de `servicos`, `faqs` e `all`.

## 7. Plano

1. **`consultas.rs`**, no molde do `auli-scraper-rj/src/consultas.rs`: o PDF pelo `kit::pdf::extrair`, sem as linhas
   que se repetem na mesma posição em metade das páginas ou mais; o HTML decodificado como Windows-1252 e passado
   pelo `kit::html::html_para_texto`.
2. **`acordaos.rs`**, no molde do CCRF e do TIT, com o índice do Diário (D-CCMG-1): o calendário, as decisões de
   cada data (a tabela HTML lida pelo `scraper`, só as colunas do acórdão), o PDF convertido em texto e o cache do
   texto (D-CCMG-7). O `materias.rs` percorre a árvore tit → subtit → tópico e grava a trilha (D-CCMG-9).
3. **Guardas** (todas antes de gravar):
   - o total de um ano caiu em relação à rodada anterior (o índice não encolhe), ou a API devolveu 400 ou 0;
   - o calendário do Diário veio vazio ou sem a última data já vista, ou uma data do calendário veio sem a tabela
     (nem a linha de cabeçalho);
   - a árvore por matéria classificou menos acórdãos que na rodada anterior: a trilha não é reescrita;
   - o número não saiu da URL;
   - dois arquivos do mesmo número com textos diferentes (D-MGCON-3);
   - registro com `restrict: true` fica fora e é contado (hoje são 0);
   - documento sem as marcas (EXPOSIÇÃO e RESPOSTA, ou EMENTA e DECISÃO) é listado e fica fora.
4. **Fixtures:** uma consulta em HTML, uma em PDF, um acórdão de câmara, um da CE, uma resposta JSON do `find-all`,
   o calendário e um dia do Diário (com os CPFs trocados) e um tópico da consulta por matéria.
5. **Rodadas incrementais** com o índice sempre da rede, que é a lição do SC #248 e do SP/PR #251. Só o documento
   inédito é baixado.
6. **UA:** o AuliBot (D-FROTA-UA), testado no 1º GET de cada host. O estudo usou um nome genérico (ver o início deste estudo).
7. **Ordem:** as consultas primeiro (menores, cerca de 25 min), depois os acórdãos.

## 8. Riscos e pendências

- **A API do LegisFácil é interna** e não tem documentação: um redesenho do front pode mudar a rota ou o corpo. As
  guardas do §7 param a rodada. Para as consultas não há plano B.
- **O Diário do CC/MG é uma aplicação antiga** (jQuery 1.8, "Versão 0.28"), mas publica desde 2014 e é a fonte
  oficial. Se ele mudar, o plano B dos acórdãos é o LegisFácil com a sondagem das lacunas (que em 13/12/2026 deu o
  mesmo resultado, §5.2) e, em último caso, sondar a faixa inteira de cada câmara, pagando os 404.
- **A consulta por matéria chega depois do Diário** (2 dos 706 de 2026 ainda sem tópico) e é montada à mão. A
  trilha de um acórdão novo pode ficar vazia até a rodada mensal seguinte.
- **As consultas de 2024 em diante não se conferem fora do índice** (§4.2).
- **Reformulações:** o índice não marca a reformulação a não ser pelo nome do arquivo ("Reformulacao"). Uma
  reformulação nomeada de outro jeito entraria como duplicata, e a guarda da D-MGCON-3 a pegaria.
- **O host `ccmg.`:** está fora do ar para todos desde, pelo menos, 13/12/2026. Se voltar e a SEF-MG mover os PDFs
  para lá, vale testar de novo antes de qualquer decisão no molde D-RJ-WAF.

## 9. Achados laterais (fora do escopo)

- **Orientações Tributárias da DOLT/SUTRI:** o LegisFácil tem 21, de 2004 a 2016, e nenhuma depois disso. São as
  orientações que o [ESTUDO-MG-Faqs.md](faqs/ESTUDO-MG-Faqs.md) §11.5 deixou de fora como candidatas a coleção
  própria. Ficam fora do corte de 2020.
- **As outras fontes do LegisFácil** (Comunicado, Decreto, Instrução Normativa, Lei, Portaria e Resolução) são
  legislação: candidatas à coleção `legislacao` do MG, se um dia vier.
- **O catálogo de serviços** já tem "Consultas e Orientações da Legislação do ICMS" e a categoria "Consulta de
  Contribuinte" (2 itens), que explicam como formular uma consulta. Não mudam nada aqui.
- **Cortesia abaixo de 1 s nos scrapers de serviços** da frota (§0).
- **73 perguntas frequentes fora da coleção `faqs` do MG**, em quatro páginas estáticas do `www` que o
  [ESTUDO-MG-Faqs.md](faqs/ESTUDO-MG-Faqs.md) não viu ("sem FAQ central"): a do CCMG
  (`/secretaria/conselho_contribuintes/servicos/duvidas_frequentes.html`, 39 perguntas sobre o contencioso), a do
  IPVA (`/empresas/legislacao_tributaria/ipva/duvidas_frequentes/`, 13) e as duas do RICMS (`…/ricms/
  duvidas_frequentes/icms_geral.html`, 10, e `icms_isencao.html`, 11). São candidatas a uma fase 2 das FAQs do MG.
- **O resto do CC/MG** (Súmulas, Pautas, Atas, Resultados, Ementário e o Diário das Pautas e dos Atos) fica fora.
  O Ementário depende do host `ccmg.`, que está fora do ar.
- **A Central de downloads** (consolidações em Word do RICMS, da Lei 6.763, do RPTA, do IPVA e do ITCD, de 2021 a
  2023) e a **Legislação Recente** (índice mensal de normas) são legislação.

## 10. Implementação (13/12)

Três subcomandos novos do `auli-scraper-mg`: `consultas` (`consultas.rs`), `acordaos` (`acordaos.rs`) e
`acordaos-materias` (`materias.rs`). Os três usam o AuliBot das FAQs, 1 s antes de cada requisição, uma de cada vez,
3 tentativas (`rede.rs`). O que a implementação acrescentou ou mudou em relação ao §1 e ao §7:

1. **O corpo das consultas vai além da data** (D-MGCON-6). Em 5 das 6 consultas em PDF da amostra, depois das
   assinaturas vem a lista "DISPOSITIVOS INTERPRETADOS:", e a 071/2022 traz a nota "(*) Consulta reformulada…". O
   estudo não tinha visto esse bloco. O corpo vai do título à data e, sem as assinaturas, retoma nesse bloco e vai até o
   fim.
2. **O corpo dos acórdãos leva o voto vencido** (D-CCMG-6). Em 3 dos 14 acórdãos da amostra, depois das assinaturas o
   cabeçalho se repete e vem "Voto proferido pela Conselheira…", até uma 2ª "Sala das Sessões". Ele entra no corpo, sem
   o cabeçalho repetido nem as assinaturas.
3. **A comparação da D-MGCON-3 olha a ementa e o texto de "EXPOSIÇÃO:" à data**, só letras e números. O cabeçalho
   fica de fora, porque o PDF tem os campos de regime e CNAE e o HTML não.
4. **Cabeçalho e rodapé das consultas por lista fechada**, não pela posição como no RJ (§7.1). Saem as quatro linhas
   do topo da página (com a variante "Secretaria de Estado de Fazenda de Minas Gerais" da 149/2023) e o rodapé "N/M",
   com ou sem o nome da consulente na mesma linha ou na de cima, desde que M seja o número de páginas com texto.
5. **293 das 774 datas do Diário não têm decisão.** A página diz `resultadoDecisao` "no" e "Nenhuma decisão encontrada
   para este dia." (§5.6 não contava esse caso). A guarda aceita "yes" com a linha de cabeçalho antes das decisões, ou
   "no" com esse aviso; o resto é erro.
6. **Os anos do LegisFácil vão de 2020 até o 1º ano sem nenhuma consulta**, sem relógio. 2020 vazio é erro. O total
   de cada ano fica em `data/mg/raw/consultas-indice.json`, e um ano que encolhe é erro.
7. **Documento sem as marcas não para a rodada.** A consulta sem EXPOSIÇÃO, RESPOSTA ou data, e o acórdão sem
   "Acórdão:", EMENTA, DECISÃO ou "Sala das Sessões", ficam fora e são listados no fim. Falha de rede ou de PDF deixa
   o código de saída ≠ 0, depois de gravar o que veio. 5 falhas seguidas param a rodada.
8. **O índice do Diário fica em `data/mg/raw/acordaos-diario.json`** (data → links). A rodada relê as datas novas e
   as 5 últimas já vistas e para com erro se uma data relida perdeu acórdãos. O `--usecache` lê esse índice e os
   textos do cache, sem rede.
9. **A árvore por matéria fica em `data/mg/raw/acordaos-materias.json`.** O `acordaos-materias` não tem `--usecache`:
   vai sempre à rede. Uma página da árvore sem filhos nem acórdãos é erro, e nada é gravado. Na trilha, o mesmo
   tópico não se repete num acórdão. A reescrita só toca o `.md` cuja trilha mudou; o acórdão que saiu da árvore perde
   a trilha.
10. **UA:** o AuliBot não foi testado nos três hosts (§7.6), pelo motivo do início deste estudo. A 1ª coleta é o
    teste.

**Testado** (sem gravar em `data/`): as 774 datas do Diário de 13/12 dão os 6.884 acórdãos da tabela do §5.1, ano a
ano e câmara a câmara, 0 links em `http` e todos na pasta do ano do número; as 873 páginas da árvore dão 6.867
classificados, na distribuição do §5.7; os 14 acórdãos e as 10 consultas da amostra são lidos sem sobra de cabeçalho,
rodapé ou assinatura. 24 testes novos, com fixtures sintéticas (nomes inventados, CPF 000.000.000-00). Cada guarda
foi conferida por mutação: com o defeito de volta, um teste falha.

**E2E** (13/12, o binário contra um servidor local que serve os dados do estudo, com a cortesia encurtada só na cópia
de teste):

- **Consultas:** o índice real dos 7 anos dá 1.199 registros e 1.195 consultas. As 15 que o estudo baixou viram 15
  `.md` limpos, 5 delas fora da amostra (028/2020, 117, 173 e 174/2026, 196/2024). A 2ª rodada só refaz o índice (8
  POSTs). O `--usecache` refaz os `.md` apagados sem nenhum pedido, iguais byte a byte. Com o índice reduzido, a
  guarda de encolhimento para a rodada antes de gravar. 5 documentos em 404 param a rodada, com saída 1.
- **Acórdãos:** as 774 datas reais dão 6.884 acórdãos (293 datas sem decisão), como no §5.1. 17 PDFs viram 17 `.md`,
  3 deles fora da amostra. A 2ª rodada lê o calendário e as 5 últimas datas, sem baixar PDF. O calendário sem a última
  data já lida para a rodada e não toca o índice gravado. Os 9 PDFs de 2026 que o Diário ainda não publicou ficam
  fora (D-CCMG-10).
- **Trilha:** as 873 páginas reais dão 6.867 acórdãos classificados e reescrevem a trilha dos 17. O `.md` criado com
  a trilha do arquivo sai igual ao reescrito. Uma página da árvore em 404 para a rodada sem tocar o arquivo nem os
  `.md`.
- **Achado do e2e:** o `find-all` dá `year` em número e `restrict` em booleano. A fixture tinha strings, e a 1ª
  rodada pararia na 1ª página. Corrigido, e a fixture segue a resposta real.

**A 1ª coleta** roda o mantenedor, com o binário de release:

```bash
cd auli-server && cargo build --release -p auli-scraper-mg
./target/release/auli-scraper-mg consultas            # ~1.200 downloads, ~25 min
set -a; . ../.env; set +a; ./target/release/auli-collections mg sinopse
./target/release/auli-scraper-mg acordaos-materias    # ~870 páginas, ~1 h 45 min
./target/release/auli-scraper-mg acordaos             # 774 datas (~1 h) + 6.884 PDFs (~2 a 3 h)
cd .. && scripts/build-packs.sh mg consultas && scripts/build-packs.sh mg acordaos
```

Depois dos packs, a `mg` ganha `consultas` e `acordaos` no `config/registry.toml` (D-MGCON-8, D-CCMG-4), com os dois
prompts, e `node scripts/tools/gen-frontend-entities.mjs`, num PR à parte, como o do RJ.

## 11. 1ª coleta (14/12)

Rodada pelo Claude, a pedido do mantenedor, com o binário de release do `main` (`6981604`): AuliBot, 1 s antes de
cada requisição, uma de cada vez. O AuliBot passou nos três hosts, sem bloqueio (o teste que o §10, item 10, deixou
para a coleta).

| Passo | Tempo | Resultado |
| --- | --- | --- |
| `consultas` | 1 h 10 min | 1.195 no índice; 1.180 `.md`, 12 fora, 3 falhas |
| `auli-collections mg sinopse` | ~55 min | 1.180 de 1.180 (4 falhas de validação na 1ª passada, refeitas na 2ª) |
| `acordaos-materias` | 1 h 28 min | 873 páginas, 20.375 classificados, 6.867 de 2020 em diante (como no §5.7) |
| `acordaos` | 3 h 42 min (20 min de datas, o resto em PDFs) | 774 datas, 6.884 acórdãos (como no §5.1); 6.869 `.md`, 15 fora, 0 falhas |

### 11.1 Consultas: 15 de fora na 1ª rodada, 1 depois da correção

- **12 fora, por grafias da fonte**: a linha da data sem o 2º "de" ("27 de janeiro 2020.", em 6 consultas) ou com
  "de" depois da vírgula ("SUTRI/SEF, de 8 de julho de 2021.", na 125/2021); "XPOSIÇÃO:" (121/2020, 108/2023) e "ESPOSTA:"
  (084/2023), que o HTML publica assim, sem a 1ª letra; o título sem "Nº" (018/2021). E a 166/2025, cujo arquivo traz
  a consulta 182/2024: essa fica fora, porque o defeito é da fonte.
- **3 falhas, por reformulação declarada no texto** (049/2022, 064/2023, 032/2024): dois arquivos do mesmo número
  com textos diferentes, um deles com "Reformulada para…" ou "(*) Consulta reformulada" e data posterior. O §4.3
  só previa a reformulação pelo nome do arquivo ("Reformulacao"). Agora ela vence também pelo texto.
- Com o parser corrigido (PR seguinte), o `--usecache` numa cópia dos dados dá **1.194 de 1.195**; só a 166/2025
  fica fora.

### 11.2 Acórdãos: 15 de fora na 1ª rodada, 5 depois da correção

- **4 anulados**, que continuam fora: o PDF virou o aviso da anulação ("Acórdão anulado por decisão…"), sem ementa
  (23.526/20/3ª, 23.819/21/3ª, 23.856/24/2ª e 24.241/26/2ª).
- **1 PDF com duas camadas de texto sobrepostas** na 1ª página (22.693/21/2ª), que continua fora.
- **10 por grafias e formas da fonte**: "MENTA" (24.174/22/3ª); o título da decisão escrito "Decisão"
  (22.569/21/2ª, 25.173/25/3ª) ou "DECISÃO/" (24.257/22/1ª), ou ausente (24.379/22/3ª, 24.420/23/1ª); o "Presidente"
  da assinatura na linha da "Sala das Sessões" (23.565/20/1ª); o PDF que acaba na decisão, com as iniciais e sem a
  "Sala das Sessões" (22.751/21/2ª, 6.053/26/CE); o cabeçalho "24.267/0026/2ª".
- **A correção**: a decisão passa a ser o "ACORDA a <colegiado>" (presente nos 6.869 aceitos), não o título; sem a
  "Sala das Sessões", o corpo vai até o fim do texto; "MENTA", o "Presidente" e o ano com 4 algarismos são aceitos.
  O `--usecache` numa cópia dá **6.879**; só os 5 acima ficam fora.
- **O acervo (6.879)**: 1ª Câmara 1.917, 2ª 1.945, 3ª 2.198, Câmara Especial 819. Por ano: 2020 599, 2021 1.417,
  2022 1.104, 2023 1.056, 2024 1.027, 2025 971, 2026 705. Com trilha, 6.863 (16 sem); 3.391 (49%) em mais de um
  tópico. Com voto vencido, 1.104.
- **O resultado, nas palavras dos acórdãos** (para o prompt `mg-acordaos.txt`): nas Câmaras, "Lançamento procedente",
  "parcialmente procedente" ou "improcedente", e também "Impugnação improcedente", "Reclamação deferida/indeferida",
  "Decadência reconhecida" e "Pedido de Retificação provido". Na Câmara Especial, o Recurso de Revisão é "conhecido"
  ou "não conhecido" e, conhecido, "provido", "parcialmente provido" ou "não provido". Em 483 dos 819 da CE ao menos
  um recurso não é conhecido, e 478 deles pela divergência jurisprudencial não comprovada. "Pelo voto de qualidade"
  (o do Presidente) aparece em 535 ementas.
- **O resultado grudado no último tema (corrigido em 14/12)**: quando a linha do resultado quebrava antes do
  "Decisão…" ("Lançamento parcialmente procedente. Improcedente a impugnação relativa à" / "exclusão do Simples
  Nacional. Decisões unânimes."), ou o tema de cima vinha sem ponto final ("…da Lei nº 6.763/75" / "Lançamento
  procedente. Decisão unânime."), o resultado ficava no parágrafo do último tema, no `## resumo`: 390 dos 6.879.
  Agora a linha que abre com a fórmula do resultado começa o parágrafo, se a decisão estiver nela ou na de baixo, e
  o plural "Decisões" conta. Uma simulação em Python da divisão em parágrafos, que reproduz os 6.879 resumos de
  antes, escolheu a regra: olhar a linha de baixo para qualquer linha partia temas no meio ("Correta a exigência da
  penalidade…" virava parágrafo), e dispensar o ponto para qualquer linha em maiúscula partia "…à exclusão do" /
  "Simples Nacional.". Com a fórmula, todo corte novo começa num resultado, nenhum corte antigo some, e 462 resumos
  mudam só em parágrafos. Restam 8 grudados: em 6, o resultado começa no meio da linha ("6.763/75. Lançamento
  procedente. Decisão"); em 2, ocupa três linhas ("Recurso inominado conhecido e parcialmente provido, nos termos…").
