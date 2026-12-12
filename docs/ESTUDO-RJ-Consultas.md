# ESTUDO — Pareceres do RJ pelas consultas tributárias da SUT (coleção `pareceres` da entidade `rj`)

**Data:** 2026-12-11. **Estado:** estudo. A amostra (D-RJPAR-3) foi decidida em 11/12 e tem comando próprio; as
outras decisões ficam para depois dela, que pode mudar a D-RJPAR-6 (o assunto original está no PDF?).
**Órgão:** Superintendência de Tributação (SUT) da SEFAZ-RJ, Coordenadoria de Consultas Jurídico-Tributárias.
**Hoje a `rj` tem** `servicos` (91) e `faqs` (110), e nenhum parecer.

**Feito sem tocar o portal além de três requisições:**

- o índice gravado pela sonda de 11/12 às 20:27 (`data/rj/raw/cache/sonda/`, 465 KB, "Atualizada em 30/11/26");
- uma busca na web;
- dois GETs com o AuliBot, um PDF em cada host.

> **TL;DR — o índice é limpo e cabe no modelo de pareceres; o corpo está em PDF atrás da mesma proteção.**
>
> - **O índice:** `/consulta-tributaria/consultas-realizadas/` traz **1.085 consultas de 2016 a 2026**, uma tabela por
>   ano, com número, processo e assunto. O assunto é uma ementa curta, com mediana de 106 caracteres. O número linka o
>   arquivo da resposta.
> - **De 2020 em diante, o corte de SP e do RS,** são **571 consultas**: 558 com PDF, 2 com `.docx` e 11 sem arquivo
>   (não utilizadas, anulada, substituída).
> - **O bloqueio:** os PDFs, no próprio subsite e no `legislacao.fazenda.rj.gov.br`, dão ao AuliBot a mesma página de
>   "IP bloqueado" do catálogo. Trazer o corpo é estender a D-RJ-WAF a baixar arquivos: ~558 na 1ª rodada, e depois
>   só as consultas novas, 5 a 7 por mês.
> - **Os PDFs têm texto:** o buscador cita trechos de dentro deles (§4). Falta uma amostra para medir a estrutura.

## 1. Decisões propostas

| ID | Proposta | Quem |
| --- | --- | --- |
| **D-RJPAR-1** | **Recorte 2020 em diante**, como SP e o RS: 571 linhas do índice, 558 com PDF. As 514 de 2016–2019 ficam fora. | aguarda |
| **D-RJPAR-2** | **O corpo vem do PDF, baixado pelo Chromium** (extensão da D-RJ-WAF). Por rodada: 1 navegação ao índice, sempre ao vivo, e 1 download por consulta inédita, com 1 s entre eles. A 1ª rodada baixa as 558; depois, 5 a 7 por mês (56 em 2025, 75 até 30/11/2026). O texto sai pelo `kit::pdf` (`pdftotext`). | aguarda |
| **D-RJPAR-3** | **Antes do scraper, uma amostra de 6 PDFs** pelo Chromium (§5): medir camada de texto, estrutura (data, consulente, relato, resposta), tamanho e o próprio mecanismo de download. É uma rodada da sonda com URLs novas; o modo automático barrou uma rodada assim neste estudo (§2). Comando: `auli-scraper-rj sonda-pdf` (§5). | user, 11/12 |
| **D-RJPAR-4** | **Identidade = o número normalizado:** três dígitos, a barra e o ano em dois dígitos, mais o sufixo quando houver (`001/26`, `001/23A`, `014/22R`, `065/22-esclarec`). O índice escreve "01/26" e "0 2 3/24"; os espaços saem. | aguarda |
| **D-RJPAR-5** | **Ficam fora na v1:** as 11 sem arquivo e as 2 em `.docx` (010/21 e 081/20). A 055/23 não tem link, mas tem ementa: fica fora por não ter corpo. | aguarda |
| **D-RJPAR-6** | **As 12 com aviso de revisão (ADI 7.476) entram,** com o aviso como assunto. O índice trocou a ementa delas pelo aviso de que a resposta está sendo revista, e o aviso é o estado atual da consulta. O assunto original sai do PDF, no corpo. | aguarda |
| **D-RJPAR-7** | **Sem classificação por tema.** O índice "por assunto" são páginas de categoria do WordPress (`/category/assuntos-a/` … `-v/`), e o buscador as data de 10/2023: não cobrem 2024 em diante. | aguarda |

## 2. Acesso

- **O bloqueio cobre os arquivos.** Em 11/12, um GET com o AuliBot no `…/2026/03/01_2026.pdf` do subsite e outro no
  `legislacao.fazenda.rj.gov.br/wp-content/uploads/052.pdf` receberam, os dois, status 200 com `text/html` de
  1.605 B: a página de "IP bloqueado". É a mesma família `fazenda.rj.gov.br` do catálogo e das FAQs
  ([auli_scraper_pendências.md](auli_scraper_pendências.md) §4).
- **O índice passa pelo Chromium.** A sonda das 20:27 trouxe a página inteira.
- **A sonda de outras páginas foi barrada.** Neste estudo, o modo automático do Claude Code barrou a sonda do índice
  por assunto e da home do subsite. A regra local do mantenedor libera só a sonda sem URL e a das consultas
  realizadas. O que se sabe dessas páginas veio da busca na web.

## 3. O índice

Uma página WordPress (`page-id-56` do subsite 45). Cada ano é um `<h3>` seguido de uma `figure.wp-block-table`, com
3 colunas: **Consulta nº** (o número linka o arquivo), **Processo nº** e **Assunto**. O cabeçalho da tabela vem
escrito de dois jeitos ("nº" e "n°").

| Ano | 2020 | 2021 | 2022 | 2023 | 2024 | 2025 | 2026 (até 30/11) | 2020+ | 2016–2019 |
|---|---|---|---|---|---|---|---|---|---|
| linhas | 82 | 92 | 68 | 93 | 105 | 56 | 75 | **571** | 514 |
| com PDF | 78 | 87 | 67 | 90 | 105 | 56 | 75 | **558** | 473 |

**Arquivos (2020+):**

- 552 PDFs no próprio subsite (`/consulta-tributaria/wp-content/uploads/sites/45/<ano>/<mês>/…`);
- 6 no `legislacao.fazenda.rj.gov.br` (047, 052–056/25);
- 2 em `.docx`;
- 11 linhas sem arquivo: 8 "NÃO UTILIZADO", "ANULADO" (034/22), "Substituida pela Consulta de n.º 15/2023" (007/23)
  e a 055/23, que tem ementa e não tem link.

**O que o parser precisa tratar:**

1. **`http` e `https` misturados:** 160 dos 558 links são `http`. Um `fetch()` de dentro da página `https`
   barraria esses como conteúdo misto, então o link passa a `https` antes.
2. **Mais de um link na mesma célula:** em 7 linhas de 2020+, quase sempre o mesmo PDF repetido. Em três, são
   arquivos diferentes: 035/25 tem dois PDFs, 005/23 aponta para o upload e para um caminho antigo `?lve`, e 016/20
   aponta para o próprio PDF e para o da 028. Vale o primeiro.
3. **Sufixos no número:** 001/23A, 014/22A, 014/22R (recurso da 014/22), 023A/21, 047A/20 e "065/22 esclarec". Sem
   o sufixo, cinco números se repetiriam no ano.
4. **Links trocados?** A linha "065/22" aponta para `c065-22-esclarec-…pdf`, e a "065/22 esclarec" para
   `c065-22-…pdf`. Parecem trocados no portal; a amostra não cobre isso, e o corpo decide.
5. **Assunto curto:** mediana de 106 caracteres (mínimo 6, máximo 1.172). É bom para achar pelo tema, fraco
   para responder. O corpo é o que dá a sinopse.
6. **Processo** em vários formatos (`E-04/079/1234/20`, `SEI-040006/009191/2025`, `SEI- 040079/…`). Vai no corpo,
   não na identidade.

## 4. O que se sabe dos PDFs sem abri-los

- **Têm camada de texto, pelo menos os mais novos.** A busca na web citou trechos de dentro da 054/25 (FECP e
  Convênio ICMS 52/91) e da 056/25 (ST de autopeças), e os títulos de PDFs de 2024 (C085-24, c049-24). Um PDF
  escaneado não daria trecho.
- **Cabeçalho:** "Superintendência de Tributação / Coordenadoria de Consultas Jurídico-Tributárias", segundo os
  trechos.
- **O consulente pode estar no texto.** Pelo menos 10 dos 558 nomes de arquivo trazem a razão social (ex.:
  `c002-24-…-BREW-CENTER-CERVEJAS-ESPECIAIS-LTDA-…pdf`). A amostra diz se o corpo traz o nome. A publicação é do
  próprio órgão; o caminho para o LLM já passa pelo `auli-anon`.
- **Data:** o índice não traz data; o PDF traz (o legisweb data a 053/25 de 31/12/2025). O modelo de pareceres não
  tem campo de data; ela fica no corpo.

## 5. A amostra (D-RJPAR-3)

Seis consultas, uma de cada situação:

| Consulta | Por quê | Arquivo |
|---|---|---|
| 010/20 | a mais antiga do recorte, processo `E-04` | `…/2023/10/c010-E-04-005394-17.pdf` |
| 030/22 | meio do recorte | `…/2023/10/c030-22-SEI-040079-004380-2021.pdf` |
| 050/24 | 2024, nome com sufixo `-2` | `…/2024/07/C050-24-SEI-040006-012361-24-2.pdf` |
| 077/24 | com aviso de revisão (ADI 7.476) | `…/2024/10/C077-24-SEI-040006-024502-2024.pdf` |
| 052/25 | no outro host | `legislacao.fazenda.rj.gov.br/wp-content/uploads/052.pdf` |
| 01/26 | a mais nova, link `http` | `…/2026/03/01_2026.pdf` |

**O comando:** `cd auli-server && ./target/release/auli-scraper-rj sonda-pdf`, sem URL, baixa as seis
(`pdfs::AMOSTRA_PDFS`); com URLs, as que forem dadas. Grava os arquivos em `data/rj/raw/cache/sonda-pdf/`, sem parse
nem snapshot. Para cada host, a aba abre antes uma página dele, o que resolve o desafio daquele host: no `portal.`, o
índice (`/consulta-tributaria/consultas-realizadas/`); no `legislacao.`, a raiz. A raiz do portal não serve:
`https://portal.fazenda.rj.gov.br/` redireciona para `www.fazenda.rj.gov.br/portal-fazenda/`, outra origem, e de lá o
`fetch()` é barrado pelo CORS (1ª rodada, 11/12: os 5 PDFs do portal deram "Failed to fetch"; o do `legislacao.`
veio). Se a aba parar em outra origem que a do PDF, a sonda recusa com esse motivo. Depois, um `fetch()` de dentro da
página, pela mesma origem e com os cookies do desafio, traz o arquivo, que volta em base64 pelo `tab.evaluate`. O link
`http` do portal passa a `https`. Só grava o que tem a assinatura `%PDF-` e status 200; a página de bloqueio, que vem
com 200, é nomeada no erro. 1 s entre os downloads. Testado contra um servidor local, com o Chromium de verdade: PDF
idêntico ao servido, bloqueio disfarçado de PDF recusado, troca de host com nova navegação, raiz que redireciona
para outra origem recusada com o motivo.

Se o `fetch()` não passar no portal, as alternativas são o `register_response_handling` do crate e o
`Browser.setDownloadBehavior` pelo `call_method`.

**O que medir:**

- texto ou imagem;
- páginas e tamanho;
- onde estão a data, o consulente, o relato e a resposta;
- se o `pdftotext -layout` do `kit::pdf` dá texto corrido;
- se o assunto original das consultas em revisão está no PDF.

## 6. Modelo proposto (molde SC)

- **Registro:** `numero` (D-RJPAR-4), `assunto` = o assunto do índice, `link` = o PDF em `https`, `corpo` = o
  texto do PDF, com o processo na 1ª linha.
- **Incremental, como os outros pareceres:** o índice vai sempre à rede (o defeito do SC no PR #248 era o índice do
  cache). Só a consulta inédita baixa o PDF e vira `.md`; a que já existe é pulada.
- **Guardas:** índice com menos de 500 linhas de 2020+; ano sem tabela; número que não normaliza; PDF sem texto.
- **Pipeline:** `auli-scraper-rj pareceres` → `auli-collections rj sinopse` → `scripts/build-packs.sh rj pareceres`.
  No registry, a `rj` ganha `pareceres`.
- **Custo:** a 1ª rodada são ~558 downloads (~15 min com 1 s de cortesia) e ~558 sinopses do LLM. Depois, por
  rodada, 1 navegação e as novas.

## 7. Alternativas descartadas

- **Só o índice, sem corpo:** 560 registros com a ementa curta e o link. Não baixa nada além da página, mas não tem
  o que resumir, e o `obter_parecer` devolveria vazio.
- **Diário Oficial:** as portarias SUT e SEFAZ/SUPTRIB que divulgam as consultas respondidas (ex.: nº 747 de
  01/08/2025, nº 10 de 11/11/2025) trazem só número e assunto, o que o índice já tem.
- **Sites de terceiros** (legisweb, normasbrasil): não são fonte oficial.
- **Pedir à SEFAZ-RJ que libere o AuliBot:** resolveria o acesso da frota toda ao RJ. Está fora do alcance do
  projeto hoje, e a D-RJ-WAF foi decidida sem pedido.
