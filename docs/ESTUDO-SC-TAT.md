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
| D-TAT-4 | Reaproveitar a coleção `tarf` com **rótulo por entidade** ("Acórdãos TAT" em SC), sem `Kind` novo (§6) | proposta |
| D-TAT-5 | Identidade = número do acórdão (13 dígitos); `link` = o PDF da edição (§5) | proposta |
| D-TAT-6 | `## resumo` = a ementa, como no TARF do RS: **sem passo de LLM** | proposta |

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
- **O PDF é em duas colunas.** O `pdftotext` sem `-layout` lê na ordem do fluxo (coluna esquerda,
  depois direita), que é a ordem do texto. Cabeçalho e rodapé de página (`EDITAIS DO TAT nº 2561 SEÇÃO
  I - CONTENCIOSO…`, o título da seção repetido) se intercalam no corpo e precisam sair.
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

## 7. Plano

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
