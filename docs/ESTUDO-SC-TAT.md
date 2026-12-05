# ESTUDO — Acórdãos do TAT de Santa Catarina

O TAT (Tribunal Administrativo Tributário) é a segunda instância administrativa de SC, o irmão
catarinense do TARF do RS. Este estudo mapeia de onde tirar os acórdãos dele, mede uma amostra e
registra as decisões. Descoberta feita em 05/12/2026.

## 1. Decisões

| ID | Decisão | Quem |
| --- | --- | --- |
| **D-TAT-1** | **Fonte = as Publicações Eletrônicas do TAT** (PDFs), não a busca de julgados (§2) | medição |
| **D-TAT-2** | **Recorte: 2020 em diante** (1.358 edições), o mesmo corte do TARF do RS (D-TARF-9) e dos pareceres de SP | user, 05/12 |
| **D-TAT-3** | **Só acórdãos**: os documentos rotulados `Acórdão`, das câmaras. As `Decisão`, da Unidade de Julgamento Singular, ficam fora (§4) | user, 05/12 |
| **D-TAT-4** | Reaproveitar a coleção `tarf`, sem `Kind` novo, com o **tribunal por entidade** (`tribunal` no registry): o bloco de contexto do LLM diz "Acórdão TAT" em SC, e os textos de apoio do chat nomeiam o tribunal. A UI (menu, título da lista, seletor e histórico do chat) diz só **"Acórdãos"** em todos os estados (user, 05/12) (§6) | user, 05/12 |
| **D-TAT-5** | Identidade = número do acórdão (13 dígitos); `link` = o PDF da edição, com `#page=N` (§5) | user, 05/12 |
| **D-TAT-6** | `## resumo` = a ementa inteira, sem passo de LLM; o `assunto` (a `ementa` do cabeçalho) é o trecho em caixa alta antes da 1ª tese numerada (§8) | user, 05/12 |

## 2. Fontes avaliadas

| Fonte | Veredito | Por quê |
| --- | --- | --- |
| Busca de julgados, `www.tat.sc.gov.br/julgados` → `POST /Julgado/Lista` | **descartada** | O formulário exige **reCAPTCHA v3** (`googleRecaptchaToken`, chave `6Le5rdEm…`) e antiforgery. O `robots.txt` pede para não usar essa rota, com o motivo escrito: cada consulta faz um full-text no acervo inteiro. Não se contorna verificação de robô. |
| `sitemap.xml` | **descartada** | 501 URLs: 496 são **pautas** de sessão (agenda, sem decisão) com `lastmod` congelado em 20/07/2023. As pautas expõem nome e documento das partes e dos procuradores. |
| **Publicações Eletrônicas**, `www.tat.sc.gov.br/documento/lista/1` | **escolhida** | Uma página (3,5 MB) lista as **2.561 edições**, de 14/10/2014 a hoje, cada uma com o link do PDF. Cada edição tem a seção "Decisões / Acórdãos" com o **texto integral**. |

A página do serviço na SEF ("Consultar jurisprudências do TAT") só aponta para a busca.

## 3. Acesso

- **`www.tat.sc.gov.br`** (nginx, ASP.NET Core): o `robots.txt` libera `/` e traz `Crawl-delay: 10`. A
  coleta toca esse host **uma vez por rodada** (a listagem), então o crawl-delay não pesa.
- **`sat.sef.sc.gov.br`** (onde ficam os PDFs, `tax.NET/Sat.Pesef.Web/Publicacao/ViewCompleto.aspx?x=…`):
  `robots.txt` = `Disallow: /`. Pela regra geral da frota (D-FROTA-ROBOTS, 07/11) o robots não barra.
  Seguem as mitigações: UA institucional AuliBot, ≥ 1 s entre PDFs, cache e nunca autenticar.
- **O `x=` é estável.** Duas listagens baixadas com minutos de intervalo deram o mesmo `x` nas 2.561
  edições. Ele serve de chave de cache e de link.
- **O PDF é imutável** (é uma edição publicada). Uma rodada nova baixa a listagem e só os PDFs que
  ainda não estão no cache. Volume estimado do recorte: ~1.358 PDFs × ~110 KB ≈ 150 MB.

## 4. Amostra

Uma edição do meio de cada ano (`pdftotext`, contagem por linha de cabeçalho):

| Edição | Págs | KB | `Acórdão` | `Decisão` | `Ementa` | Seções do sumário |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| 25 (18/11/2014) | 75 | 583 | 30 | 3 | 46 | Decisões/Acórdãos, Edital Relatório, Edital Despacho |
| 166 (02/07/2015) | 39 | 286 | 10 | 3 | 38 | Decisões/Acórdãos, Edital Relatório |
| 393 (07/07/2016) | 13 | 98 | 2 | 4 | 13 | Decisões/Acórdãos, Edital Relatório |
| 619 (04/07/2017) | 16 | 114 | 5 | 0 | 15 | Pautas, Decisões/Acórdãos, Edital Relatório, Edital Intimação |
| 850 (09/07/2018) | 21 | 169 | 10 | 3 | 14 | Decisões/Acórdãos, Edital Relatório |
| 1085 (02/07/2019) | 24 | 195 | 7 | 5 | 17 | Decisões/Acórdãos, Edital Relatório |
| 1308 (22/07/2020) | 3 | 32 | 0 | 0 | 1 | Edital Relatório |
| 1524 (02/07/2021) | 3 | 33 | 0 | 0 | 1 | Edital Relatório |
| 1733 (27/06/2022) | 13 | 200 | 3 | 0 | 3 | Pautas, Trânsito em julgado: Decisões/Acórdãos |
| 1921 (17/07/2023) | 8 | 79 | 2 | 0 | 2 | Trânsito em julgado: Decisões/Acórdãos |
| 2100 (04/07/2024) | 15 | 119 | 1 | 7 | 8 | Pautas, Trânsito em julgado: Decisões/Acórdãos |
| 2279 (24/07/2025) | 38 | 217 | 3 | 0 | 16 | Trânsito em julgado: Decisões/Acórdãos |
| 2467 (06/07/2026) | 9 | 64 | 0 | 0 | 2 | Trânsito em julgado: Decisões/Acórdãos |
| 2561 (04/12/2026) | 52 | 530 | 5 | 0 | — | Trânsito em julgado: Decisões/Acórdãos, Termos de Ciência |

**O volume caiu a partir de 2020** (de dezenas de ementas por edição para 0–16). A amostra é fraca
para contar: a ordem de grandeza é ~5 mil documentos de 2020 em diante, contra ~25 mil desde 2014.
O número real só sai da coleta.

Distribuição das edições por ano: 2014 49 · 2015 232 · 2016 223 · 2017 228 · 2018 234 · 2019 237 ·
**2020 208 · 2021 223 · 2022 194 · 2023 183 · 2024 174 · 2025 184 · 2026 192**. A 1ª de 2020 é a nº 1204
(02/01/2020).

## 5. Estrutura do documento (2020+)

Todo documento da seção abre com o mesmo cabeçalho:

```text
ESTADO DE SANTA CATARINA
SECRETARIA DE ESTADO DA FAZENDA
TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO
<unidade>                         ← "Unidade de Julgamento Singular" | "Primeira Câmara" | "Segunda Câmara"
                                    | "Terceira Câmara" | "Câmara Especial de Recursos"
Código Pe/SEF: 260250741764.
Disponibilização: 03/12/2026.
ACÓRDÃO 2670000035874             ← ou "Acórdão …" (2024) ou "Decisão …" (singular)
N° Processo: 2570000026682.
Tipo de Petição: RECURSO ORDINARIO.
Ementa
<ementa, em caixa alta>
Relatório
<…>
Voto / Decisão
<…>
```

- **`Decisão` é sempre da Unidade de Julgamento Singular, e `Acórdão` sempre de câmara.** O D-TAT-3
  vira um filtro pelo rótulo, com a unidade como guarda. As cinco unidades são as do `select` da
  busca de julgados (`unidadesJulgamento`, códigos 1 a 5).
- **Caixa do rótulo varia**: `Acórdão` (2024) e `ACÓRDÃO` (2026). O casamento ignora caixa.
- **O PDF é em duas colunas, e nenhum modo do `pdftotext` dá a ordem de leitura.** O `-layout` põe as
  colunas lado a lado na mesma linha. Sem ele, o poppler **às vezes adianta o alto da coluna da
  direita**: na edição 2554, o "Relatório" do acórdão 2670000024015 saía antes do cabeçalho dele, no
  meio do acórdão anterior — 11 "sem ementa" nas primeiras 48 edições da 1ª rodada. A coleta lê as
  coordenadas (`pdftotext -bbox-layout`) e ordena os blocos de cada página por (coluna, topo):
  `kit::pdf::texto_em_duas_colunas`. Cabeçalho e rodapé de página (`EDITAIS DO TAT nº/Nº N`, `SEÇÃO I
  - CONTENCIOSO…`, o título da seção, `FLORIANÓPOLIS, <data>`, `pg.N`) saem por linha.
- **Onde um acórdão termina.** No cabeçalho do documento seguinte; no **próximo `Código Pe/SEF:`**,
  porque todo documento da edição tem exatamente um (na edição 2480 a seção "Documentos Diversos" —
  a Instrução Normativa TAT nº 01/2026 — tem o título na coluna da direita, depois do código na ordem
  de leitura); ou no título da seção seguinte do sumário (os Termos de Ciência não têm código).
- **Um acórdão não tem URL própria.** O `link` é o PDF da edição (opcionalmente com `#page=N`, que os
  leitores de PDF respeitam). O `x=` é estável (§3).

## 6. Encaixe no Auli

- **A coleção `tarf` já é a infraestrutura genérica de acórdãos**: árvore `docs/tarf/*.md` com
  `## resumo` nascido na coleta, pack `<id>-tarf`, índice `<id>-tarf-index.json`, aba de listagem, fonte
  do chat e `colecao: 'tarf'` no MCP. O que é do RS são os **rótulos**: "Acórdãos TARF" na aba
  (`auli-frontend/src/secoes/registro.ts`), o `tarf_prompt` default "TARF" (`auli-cli/src/entities.rs`)
  e as descrições das ferramentas do MCP.
- **D-TAT-4 (proposta):** ligar `tarf` em `collections` de SC e tornar o rótulo **por entidade** (um campo
  no registry, com "TARF" como default). Um `Kind` novo custaria variante no `auli-contract`, projeção,
  aba e MCP só para trocar um nome.
- **Prompt:** `config/prompts/sc-tarf.txt` (`prompt_tarf`), irmão do `rs-tarf.txt`, citando "TAT/SC".
- **Dados pessoais:** os acórdãos citam empresas pelo nome e, nos de ITCMD, **pessoas físicas** (doadora,
  donatária). É o mesmo caso do TARF do RS: o acervo fica como publicado e o `auli-anon` anonimiza no
  caminho até o LLM (`docs/RELATORIO-ANON-TARF.md`).

## 7. Plano (executado em 05/12, §8)

1. `auli-scraper-sc tat`: listagem ao vivo (1 GET) → filtra edições ≥ 2020 → PDF por edição
   (cache-first, cortesia só depois de ir à rede, como o #248) → `kit::pdf` → recorta os documentos
   pelo cabeçalho do §5 → só `Acórdão` → `data/sc/docs/tarf/acordao-<n>.md`, com
   `titulo`/`ementa`/`link`, `## resumo` = ementa e `## corpo` = o texto. Guarda de truncamento e
   colisão de slug como no TARF do RS.
2. Medir na coleta inteira: total de acórdãos, acórdão repetido entre edições, rótulos e unidades
   fora do §5, e documentos que atravessam páginas.
3. Registry (`collections` + rótulo + `prompt_tarf`), `gen-frontend-entities.mjs`, rótulo na aba e
   no MCP.
4. `scripts/build-packs.sh sc tarf` e o índice da aba.

## 8. Resultado da coleta (05/12/2026)

**3.599 acórdãos** de **1.358 edições** (2020 → 07/12/2026), com 0 PDF indisponível ou ilegível
(183 MB de cache, ~1 s por edição na 1ª coleta; uma re-coleta só baixa a listagem e as edições
novas). 18 acórdãos saem republicados em outra edição: fica a 1ª vista, que é a mais nova.

| Medida | Valor |
| --- | --- |
| Por unidade | Primeira Câmara 1.494 · Segunda 1.080 · Terceira 639 · Câmara Especial de Recursos 386 |
| Por ano do número (o acórdão de 2019 publicado em 2020 entra) | 2019 180 · 2020 510 · 2021 660 · 2022 528 · 2023 550 · 2024 239 · 2025 542 · 2026 364 · antes de 2019: 26 |
| Ementa (`## resumo`) | mediana 1.186 caracteres (112 a 4.505) |
| Assunto (cabeçalho da ementa) | mediana 226; igual à ementa inteira em 426 (sem tese numerada) |
| Corpo | mediana 18.491 caracteres (2.496 a 224.985) |
| Terminam na assinatura | 3.507 do relator + 91 do redator designado; 1 corrigido (abaixo) |
| Ruído de página no corpo | 0 (as 7 ocorrências de "Florianópolis," e "pauta de julgamento" são texto) |

**Três defeitos pegos na medição, cada um com teste e mutação:**

1. **Ordem das colunas** (§5): 11 "sem ementa" nas primeiras 48 edições pelo `pdftotext` sem
   `-layout`. Daí o `kit::pdf::texto_em_duas_colunas`.
2. **Título de seção falso**: a regra dos pontos do sumário casava formulários-modelo do corpo
   ("NF nº ......, de ......./.....", edição 2224), e um "título" "." encerrava o acórdão na 1ª linha
   "." do texto. Os títulos passam a vir só do sumário (antes do 1º documento) e com letra. Afetava
   1 acórdão (o 2570000010134, que voltou).
3. **Cabeçalho do documento seguinte no fim**: quando o corte vem pelo código de um documento que
   não é acórdão, o "ESTADO / SECRETARIA / TRIBUNAL" dele ficava no fim deste. 1 acórdão.
