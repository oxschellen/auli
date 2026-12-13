# ESTUDO — Acórdãos do CCRF do Paraná

O CCRF (Conselho de Contribuintes e Recursos Fiscais) é a segunda instância administrativa do PR.
Faz o papel que o TARF tem no RS e o TAT em SC. Este estudo mapeia de onde tirar os acórdãos dele,
mede o acervo e registra as decisões. Descoberta feita em 06/12/2026.

## 1. Decisões

| ID | Decisão | Quem |
| --- | --- | --- |
| **D-CCRF-1** | **Fonte = a infobase Folio `ACORDAOS_PESQ`** em `www.legislacaotributaria.pr.gov.br/sefacre`. É o link "Acórdão: Acesse aqui" da página do CCRF. A consulta pública do e-PAF fica de fora (§2). | medição |
| **D-CCRF-2** | **Recorte: 2020 em diante** (2.592 acórdãos), o mesmo corte do TARF do RS (D-TARF-9) e do TAT de SC (D-TAT-2) | user, 06/12 |
| **D-CCRF-3** | **Colegiados: 1ª Câmara, 2ª Câmara e Pleno**, nas duas séries (PAF e e-PAF). A 3ª e a 4ª Câmara acabaram em 2017 e 2015, então ficam fora do recorte. "Acórdãos outros" são 22 publicações do DOE de 1999 (§4). | medição |
| **D-CCRF-4** | Coleção `acordaos`, sem `Kind` novo, com `tribunal = "CCRF"` e `tribunal_nome = "Conselho de Contribuintes e Recursos Fiscais"` no registry. Segue o D-TAT-4: o contexto do LLM diz "Acórdão CCRF" e a UI diz só "Acórdãos". | user, 06/12 |
| **D-CCRF-5** | Identidade = (colegiado, série, número, ano), lida do **rótulo**, não da pasta. `link` = a URL do documento no Folio (§6). | user, 06/12 |
| **D-CCRF-6** | `## resumo` = a ementa inteira, sem passo de LLM. O `ementa` do cabeçalho (o assunto) = o 1º parágrafo dela. `## corpo` = cabeçalho + ementa + dispositivo, sem o bloco de assinaturas (§5). | user, 06/12 |

## 2. Fontes avaliadas

| Fonte | Veredito | Por quê |
| --- | --- | --- |
| **Folio `ACORDAOS_PESQ`**, `…/sefacre/lpext.dll` | **escolhida** | É a fonte que a própria página do CCRF aponta. A árvore se navega por GET, sem sessão, e cada acórdão é um documento com URL própria. Está em dia: já tem 208 acórdãos de 2026, e o mais novo da amostra foi publicado em 18/09/2026. |
| Consulta pública do e-PAF, `epaf-publico.fazenda.pr.gov.br` (Angular; API `api-epaf-publico…/service/consulta_publica`) | **descartada** | A consulta é **por número de processo** e exige **CAPTCHA de imagem** (`/service/captcha_imagem`). Não lista acórdãos, e verificação de robô não se contorna. É o único lugar com os PDFs dos processos eletrônicos. |
| Busca do Folio (`?f=hitlist&q=…`) | não precisa | Redireciona para um frame que depende de cookie de sessão. A árvore já dá tudo, então não vale a pena. |

O Folio tem quatro infobases: `ACORDAOS_PESQ`, `CONSULTAS_PESQ`, `LEIS_ORGANICAS` e `RICMS_5141`. As
outras três estão no §9.

## 3. Acesso

- **Host:** `www.legislacaotributaria.pr.gov.br` é Apache servindo o LivePublish (`lpext.dll`,
  templates da Loggos de 2005). TLS valida sem anchor embutido. Responde em ~0,2 s.
- **`robots.txt`:** `Allow: /` para `*`. Só barra quatro crawlers de SEO. Mitigações de sempre: UA
  AuliBot, ≥ 1 s entre pedidos, cache e nunca autenticar.
- **Codificação:** a página diz `iso8859-1`, mas o texto é **Windows-1252**. O travessão vem como
  `\x96`, que aparece até em rótulos (`EPAF-0001/2023 \x96 1ª Câmara`). Lido como Latin-1, ele vira
  um caractere de controle.
- **Sumário** (`?f=templates&fn=tools-contents.htm&cp=<nó>&2.0`): traz 20 filhos por página e
  segue por `next_toc_page_url` (`…&start=<id>&2.0`). **O `start` é inclusivo**: o último item de
  uma página volta como o primeiro da seguinte. Por isso as 2.713 linhas varridas dão **2.593
  documentos** (120 repetições, todas adjacentes).
- **Documento** (`/sefacre/lpext.dll/ACORDAOS_PESQ/<nó>/…/<id>?fn=document-frame.htm&f=templates&2.0`):
  um HTML de ~7 KB, quase todo JavaScript do visualizador. O texto vem depois de
  `<body bgcolor="#ffffff">` e para em `<FORM NAME="LPHitCountForm">`.
- **Custo de uma rodada:** o sumário de 2020 em diante são ~170 pedidos, uns 3,5 min com a
  cortesia, e ele vem **sempre da rede**. A lição do SC #248 e do SP/PR #251 é que uma listagem
  cache-first esconde o que é novo. O documento vai para o cache e só se baixa uma vez. A 1ª
  rodada faz ~2.750 pedidos, ~55 min; as seguintes fazem o sumário mais os acórdãos novos.

## 4. O acervo

Estrutura da árvore: `ACÓRDÃOS DO CCRF / <colegiado> / <ano> / [PAF | e-PAF] / <acórdão>`. A
divisão em séries começa em 2023 na 1ª Câmara, em 2024 na 2ª Câmara e em 2025 no Pleno. Antes
disso, o ano lista os acórdãos direto.

Documentos distintos de 2020 em diante, por colegiado (varredura de 06/12/2026):

| Ano | 1ª Câmara | 2ª Câmara | Pleno | Total |
| --- | ---: | ---: | ---: | ---: |
| 2020 | 109 | 127 | 81 | 317 |
| 2021 | 210 | 137 | 148 | 495 |
| 2022 | 219 | 199 | 105 | 523 |
| 2023 | 195 | 159 | 77 | 431 |
| 2024 | 156 | 111 | 72 | 339 |
| 2025 | 114 | 108 | 58 | 280 |
| 2026 | 89 | 96 | 23 | 208 |
| **Total** | **1.092** | **937** | **564** | **2.593** |

- **Séries:** 1.643 de antes da divisão, 602 PAF e 348 e-PAF. O e-PAF cresce: em 2026 já é a
  maioria nas câmaras.
- **Identidades:** são **2.592**. O 14/2024 da 2ª Câmara aparece em dois nós (`545e6` e `545e8`) com o
  mesmo texto. Fica um.
- **Rótulo × pasta:** colegiado e ano do rótulo batem com a pasta nos 2.593. Fora do recorte não é
  assim: a pasta 1ª Câmara/1999 tem acórdãos da 2ª Câmara e rótulos no formato antigo
  (`ACORDAO CCRF/PR N. 0005/00 1A.CAMARA`). Daí a identidade vir do rótulo.
- **Numeração:** o número PAF recomeça por colegiado e ano (`6/2025 1ª CÂMARA`). O número e-PAF é
  **global** no ano: nenhum dos 348 `EPAF-nnnn/aaaa` se repete entre colegiados.
- **Formatos de rótulo:** `Acórdão.........: N/AAAA Nª CÂMARA` (os pontos variam de 8 a 14),
  `Acórdão.........: N/AAAA PLENO`, `Acórdão: EPAF-NNNN/AAAA - Nª Câmara` (o separador às vezes é
  `\x96` ou falta) e `Acórdão: EPAF-NNNN/AAAA - Pleno`. Há também um `Acordão` sem acento.

Para comparar: o TARF do RS tem 4.713 acórdãos e o TAT de SC 3.599, os dois com o mesmo recorte.

## 5. Estrutura do documento

Amostra de um documento por colegiado/ano/série, 29 ao todo:

1. **Cabeçalho**: linhas `Rótulo.....: valor` até a 1ª linha em branco. O conjunto de campos varia:
   - PAF: `P.A.F`, `Recorrente`/`Recorrentes`, `Recorrido`/`Recorridos` (ou `Autuado`), `Relator(a)`,
     `Repres-SEFA`, `Data Publicação`, `Data Circulação` (ou `Data da Sessão`) e `Num. D.O.E`.
   - e-PAF: `PAF`, `Autuado(s)` (ou `Recorrente(s)`/`Recorrido(s)`), `Procurador(es)` (desde 2026),
     `Relator(a)`, `Repres. SEFA`, `Data da sessão`, `Data Publicação` e `Num. D.O.E`.

   O parser lê o par genérico "rótulo e valor", sem lista fixa de campos.
2. **Ementa**: o 1º parágrafo é a linha de assunto (`ICMS - Deixar de pagar o imposto… Decisão
   singular mantida.`). Os seguintes são as teses, às vezes numeradas, e o resultado (`Recurso
   ordinário não provido. Decisões unânimes.`).
3. **Dispositivo**: `Vistos, relatados e discutidos estes autos, acordam os Conselheiros…`, com os
   nomes do colegiado. Está em todos os PAF da amostra e em só 1 dos 8 e-PAF.
4. **Assinaturas**: uma régua de `____`, os nomes, `Presidente` e `Relator`. Ficam fora do corpo.

**A série PAF de 2024 em diante é de largura fixa** (6 dos 6 da amostra): linhas de ~70 colunas,
recuo de 5 `&nbsp;`, justificação com sequências de `&nbsp;` e uma quebra `<BR />` por linha. O
parágrafo termina em `<BR /><BR />`. Os anos sem série e todos os e-PAF vêm com um parágrafo por
`<BR />`. A normalização é a mesma para os dois: juntar as linhas de cada parágrafo e colapsar os
espaços.

**Tamanho:** de 0,7 a 3,1 mil caracteres por acórdão (~1,8 mil em média), ~4,7 MB de texto no
recorte.

**Limitação: não há o voto.** O Folio publica o que vai ao DOE: cabeçalho, ementa e dispositivo. O
relatório e o voto, o inteiro teor, só existem nos autos, e no e-PAF eles ficam atrás do CAPTCHA
(§2). Isso deixa o acervo mais raso que o do RS e o de SC, que trazem o texto integral. Para o RAG,
porém, a ementa é a parte que importa: é onde estão a tese e o resultado.

**Nomes:** o cabeçalho traz as partes (empresas e, às vezes, sócios como coautuados), os
procuradores, o relator e o representante da Fazenda. O RS já guarda as partes no corpo
(`RECORRENTE(S): …`), e o PR segue esse precedente: são publicações do DOE.

## 6. Encaixe no Auli

- **Registry** (`config/registry.toml`, entidade `pr`): `collections` ganha `acordaos`, e entram
  `tribunal = "CCRF"` e `tribunal_nome`. A UI, o MCP (`buscar_acordaos` com `uf = "PR"`) e o chat
  passam a enxergar a coleção sem código novo. O `entidades_com` só a mostra quando o store tem
  registros.
- **Scraper**: módulo `acordaos.rs` no `auli-scraper-pr`, com o subcomando `auli-scraper-pr acordaos`.
  Segue o molde do `tat.rs`: UA e cortesia vêm de `crate::pareceres`, a cortesia só conta depois de
  ir à rede, e vale "existe ⇒ pula". O acesso ao Folio é o módulo `folio.rs`, o mesmo das consultas,
  e o documento vai para o cache dele, `data/pr/raw/cache/folio/` (§10). O sumário é sempre lido ao
  vivo. Tem uma guarda de mínimo contra coleta truncada (`MIN = 2.400`).
- **Saída**: `data/pr/docs/acordaos/<slug>.md`, com o mesmo `DocHeader` do RS e de SC:
  - `titulo`: `ACÓRDÃO 6/2025 1ª CÂMARA` ou `ACÓRDÃO EPAF-0062/2025 1ª CÂMARA`;
  - `trilha`: vazia, como em todo cabeçalho de jurisprudência (`mddoc::cabecalho_jurisprudencia`);
    o colegiado já está no título;
  - `ementa`: o 1º parágrafo da ementa;
  - `link`: a URL do documento.

  O nome do arquivo é o slug do título, como no RS e em SC: `acordao-6-2025-1a-camara` e
  `acordao-epaf-0062-2025-1a-camara` (§10).
- **Packs**: `scripts/build-packs.sh pr acordaos`. Os pareceres do PR não mudam.
- **Link**: o `document-frame.htm`, que abre sozinho e mostra o acórdão sem o sumário ao lado
  (user, 06/12). O frameset (`fn=main-j.htm`) ficou de fora: quem chega pelo link quer aquele
  acórdão, não navegar a árvore. Os pareceres do PR usam o mesmo formato.

## 7. Plano

1. **Scraper**: ler o sumário (dedup por caminho, depois por identidade), baixar e normalizar o
   documento e gravar o `.md`.
   Verificar com testes de unidade sobre HTML fixo:
   - os cinco formatos de rótulo, incluindo `\x96` e `Acordão`;
   - a repetição na fronteira de página;
   - largura fixa → parágrafos;
   - cabeçalho com campos variáveis;
   - ementa com e sem `Vistos`;
   - assinaturas fora do corpo.
2. **Coleta real**: `auli-scraper-pr acordaos`. Verificar que saem 2.592 `.md`, zero rótulos sem
   identidade e zero `\x96` ou `&nbsp;` crus.
3. **Registry + packs**: `build-packs.sh pr acordaos`. Verificar que o pack tem 2.592 registros e
   que o boot de laboratório (porta 3999) passa.
4. **Ponta a ponta**: `buscar_acordaos` com `uf = "PR"` devolve acórdãos do CCRF, e a aba
   "Acórdãos" do PR lista os 2.592.
5. **Docs**: este estudo (§8, resultado), `auli_operations.md` (comando de atualização) e os
   totais nos manuais.

## 8. Riscos e pendências

- **Estabilidade dos IDs do Folio.** O link depende do id do nó (`54ac6`). Os sinais são bons:
  - um acórdão inserido depois ganha um id novo sem renumerar os outros (o 7/2025 da 1ª Câmara é
    `54c4a`, entre o `54a6d` e o `54a70`);
  - os anos antigos têm ids baixos (1998 = `20`).

  Ainda assim, não foi medido no tempo. A árvore de hoje está guardada em
  `data/pr/arquivo/estudo-ccrf-arvore-2020-2026-12-06.tsv` (fora do git). A 1ª coleta a compara
  identidade a identidade. Se um id mudar, o "existe ⇒ pula" deixaria o link velho, e a correção
  passa a ser regravar o `link` quando ele mudar.
- **Sem inteiro teor** (§5). Não tem remédio dentro das regras: o e-PAF tem CAPTCHA.
- **Acórdão retirado.** Se um acórdão sumir do sumário, o `.md` fica, como no RS (26253). O
  `auli remover` segue manual.

## 9. Achados laterais (fora do escopo)

- **`CONSULTAS_PESQ`**: as consultas tributárias do PR de **1989 a 2026, uma por documento**. Os
  pareceres do PR hoje vêm dos PDFs anuais, cujo link aponta para o PDF do ano inteiro. Esta infobase
  daria um link por consulta. Estudada em [ESTUDO-PR-Consultas-Folio.md](ESTUDO-PR-Consultas-Folio.md):
  ela cobre as mesmas consultas e corrige ~3% do acervo de hoje.
- **`LEIS_ORGANICAS` e `RICMS_5141`**: a legislação do PR no mesmo formato, base possível para uma
  coleção `legislacao` do PR (hoje só o RS tem).

## 10. Resultado (06/12/2026)

Implementado em `auli-scraper-pr acordaos` (`acordaos.rs`, 11 testes; 36 mutantes, todos mortos).

**2.594 acórdãos**: os 2.592 do sumário e 2 que não têm nó próprio (abaixo). O sumário de hoje bate
com a árvore do estudo identidade a identidade (2.592 = 2.592), e nenhum link mudou ao longo do dia.

| Colegiado | 2020 | 2021 | 2022 | 2023 | 2024 | 2025 | 2026 | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1ª Câmara | 109 | 210 + 1 | 219 | 195 | 156 | 114 | 89 | 1.093 |
| 2ª Câmara | 127 | 137 + 1 | 199 | 159 | 110 | 108 | 96 | 937 |
| Pleno | 81 | 148 | 105 | 77 | 72 | 58 | 23 | 564 |

O "+ 1" é o acórdão colado. O 14/2024 da 2ª Câmara, que aparece em dois nós, ficou uma vez só.

**O que mudou em relação ao plano:**

- **Nome do arquivo**: o slug do título (`acordao-6-2025-1a-camara`), e não `acordao-1c-0006-2025`.
  É o que o `mddoc` faz para toda a frota, e o título já carrega colegiado e série.
- **`trilha` vazia**: o cabeçalho de jurisprudência é o mesmo do RS e de SC.
- **Cache**: o do `folio.rs` (`data/pr/raw/cache/folio/`), compartilhado com as consultas.

**Achados da coleta:**

- **Acórdão colado no documento de outro.** O documento do 133/2021 da 1ª Câmara traz, depois das
  assinaturas, o 138/2021 inteiro, e o do 494/2021 da 2ª Câmara traz o 495/2021. Nenhum dos dois
  colados tem nó no sumário. O rótulo de um acórdão numa linha depois do cabeçalho corta o
  documento, e o colado vira um `.md` próprio, com o link do documento que o traz. Se o colado
  tiver nó próprio, fica o do nó. O rótulo repetido dentro do cabeçalho (EPAF-0052/2024 e
  EPAF-0057/2024 da 1ª Câmara) não corta.
- **Assinaturas em vários arranjos.** O papel mais comum é `Presidente Relator` (~2.000
  documentos). Quando o relator fica vencido, a linha é `Presidente Conselheiro(a) designado(a)`
  (154). Há ainda uma `Relatora`, erros de digitação (`Presidente ' Relator`, `Presidente
  Relato`), nomes e papéis numa linha só (104/2023 da 1ª Câmara) e um nome por linha com o papel
  embaixo (47/2023). A regra é a mesma para todos: saem as últimas linhas feitas só de nomes em
  caixa alta e de papéis, desde que haja um papel entre elas. Os papéis são os que aparecem no
  acervo, em lista fechada.
- **106 documentos sem `Num. D.O.E`.** São variantes legítimas do cabeçalho (§5), e o parser não
  tem lista fixa de campos.
