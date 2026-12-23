# ESTUDO — Pareceres do RJ pelas consultas tributárias da SUT (coleção `pareceres` da entidade `rj`)

**Data:** 2026-12-11. **Estado:** estudo. A amostra (D-RJPAR-3) rodou em 11/12: 6 de 6 PDFs (§5.1). Dois achados
mudam o plano: a 01/26, a mais nova, **não tem camada de texto** (D-RJPAR-8, nova), e o PDF da 077/24 é **só o aviso
de revisão**, sem a resposta (muda a D-RJPAR-6). A 2ª amostra, também em 11/12 (11 de 11, §5.2), mediu os dois:
a 01/26 é **caso isolado** (a única sem texto em 13 respostas, e as outras 4 de 2026 impressas do mesmo jeito têm
texto), e os PDFs das consultas em revisão são **um arquivo só**, o aviso. O mantenedor aprovou as oito decisões em
12/12, e o `auli-scraper-rj pareceres` as implementa (§8). A 1ª rodada, em 12/12, trouxe 541 das 546 (§9): as
5 que faltam são do `legislacao.`, que passou a dar "IP bloqueado" ao próprio Chromium (vieram numa 2ª rodada, em
23/12: 560 com as novas de 2026); e a 065/22 tem os links trocados no portal.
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
> - **Os PDFs têm texto, quase todos:** das 13 respostas das duas amostras, 12 saem limpas pelo `pdftotext`. A 01/26
>   foi impressa pelo "Microsoft: Print To PDF" com o texto em curvas: só OCR lê (§5.1, D-RJPAR-8). As outras 4 de 2026
>   impressas do mesmo jeito têm texto (§5.2).

## 1. Decisões

| ID | Proposta | Quem |
| --- | --- | --- |
| **D-RJPAR-1** | **Recorte 2020 em diante**, como SP e o RS: 571 linhas do índice, 558 com PDF. As 514 de 2016–2019 ficam fora. | user, 12/12 |
| **D-RJPAR-2** | **O corpo vem do PDF, baixado pelo Chromium** (extensão da D-RJ-WAF). Por rodada: 1 navegação ao índice, sempre ao vivo, e 1 download por consulta inédita, com 1 s entre eles. A 1ª rodada baixa as 558; depois, 5 a 7 por mês (56 em 2025, 75 até 30/11/2026). O texto sai pelo `kit::pdf` (`pdftotext`). | user, 12/12 |
| **D-RJPAR-3** | **Antes do scraper, uma amostra de 6 PDFs** pelo Chromium (§5): medir camada de texto, estrutura (data, consulente, relato, resposta), tamanho e o próprio mecanismo de download. É uma rodada da sonda com URLs novas; o modo automático barrou uma rodada assim neste estudo (§2). Comando: `auli-scraper-rj sonda-pdf` (§5). | user, 11/12; feita 11/12 (§5.1), e uma 2ª de 11 no mesmo dia (§5.2) |
| **D-RJPAR-4** | **Identidade = o número normalizado:** três dígitos, a barra e o ano em dois dígitos, mais o sufixo quando houver (`001/26`, `001/23A`, `014/22R`, `065/22-esclarec`). O índice escreve "01/26" e "0 2 3/24"; os espaços saem. | user, 12/12 |
| **D-RJPAR-5** | **Ficam fora na v1:** as 11 sem arquivo e as 2 em `.docx` (010/21 e 081/20). A 055/23 não tem link, mas tem ementa: fica fora por não ter corpo. | user, 12/12 |
| **D-RJPAR-6** | **As 12 com aviso de revisão (ADI 7.476) ficam fora enquanto o PDF for só o aviso.** O índice trocou a ementa delas pelo aviso de que a resposta está sendo revista. A amostra mostrou que o PDF da 077/24 também é só o aviso (1 página, 379 caracteres): a resposta original não está no portal, e um registro só com o aviso não tem o que resumir. A 2ª amostra fechou a questão: os PDFs da 077/24, 018/23, 005/23 e 031/22 são **o mesmo arquivo** (179.827 B, md5 `971e0ff7…`), o aviso. Nem o "respostas-revistas" da 031/22 nem as resubidas de 2025 trazem resposta revista. O scraper reconhece o aviso pelo texto (curto, com "está sendo revisada") e lista sem falhar; quando a SEFAZ publicar a resposta revista, o PDF muda e a consulta entra. *(Proposta anterior, antes da amostra: entrar com o aviso como assunto e o assunto original tirado do PDF.)* | user, 12/12 |
| **D-RJPAR-8** | **PDF sem camada de texto entra só com o assunto do índice, como os processos físicos do SP TIT** (D-TIT-4, user 07/12), com um aviso no corpo de que o inteiro teor está só no PDF. A 01/26 tem o texto em curvas (§5.1). Ler exige OCR (`pdftoppm` + `tesseract` com o idioma `por`), a mesma dependência nova que o SP TIT deixou de lado (`ESTUDO-SP-TIT.md` §8). O `desembaralhar` do SP TIT não serve: ele traduz número de glifo em letra, e aqui não há glifo, só curva. A 2ª amostra (§5.2) mostrou que é caso isolado: nenhuma das 11 veio sem texto, nem as 4 de 2026 impressas pelo mesmo "Print To PDF". É 1 em 13 respostas, então o OCR não compensa uma dependência nova. O scraper conta e lista as sem texto: se a fatia crescer, a decisão volta. | user, 12/12 |
| **D-RJPAR-7** | **Sem classificação por tema.** O índice "por assunto" são páginas de categoria do WordPress (`/category/assuntos-a/` … `-v/`), e o buscador as data de 10/2023: não cobrem 2024 em diante. | user, 12/12 |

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
4. **Links trocados.** A linha "065/22" aponta para `c065-22-esclarec-…pdf`, e a "065/22 esclarec" para
   `c065-22-…pdf`. A 1ª rodada confirmou pelo corpo (§9): os links estão trocados, não os rótulos.
5. **Assunto curto:** mediana de 106 caracteres (mínimo 6, máximo 1.172). É bom para achar pelo tema, fraco
   para responder. O corpo é o que dá a sinopse.
6. **Processo** em vários formatos (`E-04/079/1234/20`, `SEI-040006/009191/2025`, `SEI- 040079/…`). Vai no corpo,
   não na identidade.

## 4. O que se sabe dos PDFs sem abri-los

- **Têm camada de texto, pelo menos os mais novos.** *(A amostra desmentiu em parte: a 01/26, a mais nova, não
  tem; §5.1.)* A busca na web citou trechos de dentro da 054/25 (FECP e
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

### 5.1 O resultado (11/12)

A 2ª rodada baixou as seis (a 1ª, as 5 do portal falharam pelo CORS; ver acima). A análise foi local, sobre os
arquivos em `data/rj/raw/cache/sonda-pdf/`, com o poppler (`pdfinfo`, `pdffonts`, `pdftotext`) e o Ghostscript.

| Consulta | Páginas | Tamanho | Gerado por | Caracteres extraídos |
|---|---:|---:|---|---:|
| 010/20 | 10 | 375.562 B | Word 2010 | 17.154 |
| 030/22 | 4 | 97.047 B | Word (Microsoft 365) | 7.979 |
| 050/24 | 4 | 228.108 B | Word (Microsoft 365) | 9.434 |
| 077/24 | 1 | 179.827 B | Word 2016 | 379 (só o aviso) |
| 052/25 | 3 | 290.904 B | Word (Microsoft 365) | 10.142 |
| 01/26 | 6 | 3.217.499 B | Microsoft: Print To PDF | 0 |

*Caracteres pelo `pdftotext` sem `-layout`; o "Gerado por" é o `Creator`/`Producer` do `pdfinfo`.*

- **A 01/26 não tem texto.** O `pdftotext` devolve só as 6 quebras de página, e o `txtwrite` do Ghostscript, só
  espaços. As 6 fontes estão embutidas inteiras (daí os 3,2 MB), mas o mapa de Unicode de cada uma tem uma entrada só
  (glifo 3 → espaço). E o texto visível nem passa por elas: os fluxos de conteúdo desenham as letras como curvas
  (operadores `m`/`l`/`c`, ~200 KB por fluxo). Inverter a tabela das fontes não recupera nada. A página 1 renderizada
  é uma consulta comum e nítida, com Assunto, "CONSULTA – 001/26", "I - RELATÓRIO" e o rodapé do SEI: o OCR a leria.
  É a D-RJPAR-8.
- **A 077/24 é só o aviso:** "A resposta dada à esta consulta está sendo revisada em virtude da decisão do Supremo
  Tribunal Federal que declarou: 'a inconstitucionalidade da expressão…' em AÇÃO DIRETA DE INCONSTITUCIONALIDADE 7.476
  RIO DE JANEIRO". O assunto original não está no PDF. É a D-RJPAR-6.
- **Estrutura das outras quatro:** cabeçalho do governo, "Assunto", o número ("CONSULTA N.º 010/2020", "Consulta n.º
  030/2022", "Consulta Tributária nº 50/2024", "Consulta nº 052 /2025", "CONSULTA – 001/26"), e três seções:
  relatório, análise e resposta. Os marcadores das seções variam ("I – RELATÓRIO", "RELATÓRIO.", "1. Relatório"; "3.
  Resposta"), e a resposta às vezes repete as perguntas da consulente, numeradas, com o "Sim" ou "Não" logo depois. O
  fecho é uma fórmula: "Fique a consulente ciente de que esta consulta perderá automaticamente a sua eficácia…" (010/20,
  030/22) ou "Esta consulta não produzirá os efeitos que lhe são próprios caso…" (052/25). A 050/24 tem notas de rodapé
  `[1]`, `[2]` no fim.
- **O assunto do PDF não serve como campo:** sem `-layout`, os rótulos "Assunto" e "Legislação" saem separados do
  texto; com `-layout`, o rótulo cai no meio do texto quebrado (050/24). O assunto fica o do índice, como o §6 propõe.
- **Data:** só a 010/20 traz a data da resposta ("CCJT, em 11 de fevereiro de 2020"). Nas outras, as datas do texto
  são de leis e decretos. O ano sai do número.
- **Consulente:** o corpo diz "a consulente", "a consulente, acima qualificada", "a empresa supraqualificada". Mas a
  050/24 transcreve as perguntas da petição, e uma delas começa com o nome da empresa. Como nos nomes de arquivo (§4),
  a publicação é do próprio órgão.
- **O `pdftotext -layout` do `kit::pdf` dá texto corrido:** uma coluna, parágrafo recuado, citações e listas no
  lugar. Duas sujeiras ficam no texto: o cabeçalho ou o rodapé de cada página (o bloco "Serviço Público Estadual /
  Processo E-04/… / Data … Fls___" e o cabeçalho do governo se repetem nas 10 páginas da 010/20; de 2025 em diante,
  cada página termina em "Parecer sobre Pedido de Consulta Tributária <doc> SEI <processo> / pg. N"), e o justificado
  vira espaços repetidos ("termos     do    voto"). As duas se limpam no parse.
- **O host não muda o formato:** a 052/25, do `legislacao.`, é um Word como as do portal, com as mesmas três
  seções.

### 5.2 A 2ª amostra (11/12)

Onze PDFs, para medir quantas consultas vêm sem texto (D-RJPAR-8) e o que trazem as resubidas em revisão
(D-RJPAR-6):

| Consulta | Por quê | Arquivo (em `…/uploads/sites/45/`) |
|---|---|---|
| 065/24 | `NN_AAAA` de 2024 | `2024/10/065_2024.pdf` |
| 001/25 | `NN_AAAA`, início de 2025 | `2025/02/001_2025.pdf` |
| 037/25 | `NN_AAAA`, fim de 2025 | `2025/09/037_2025.pdf` |
| 02/26 | vizinha da 01/26 | `2026/03/02_2026.pdf` |
| 16/26 | nome `16_26` | `2026/04/16_26.pdf` |
| 33/26 | a última `NN_AAAA` de 2026 | `2026/05/33_2026.pdf` |
| 37/26 | nome `Consulta-Tributaria-37-26` | `2026/06/Consulta-Tributaria-37-26.pdf` |
| 44/26 | 2026 com o nome antigo (`C044-26_SEI-…`) | `2026/08/C044-26_SEI-040006-005438-2026.pdf` |
| 018/23 | em revisão, subida de novo em 2025/05 | `2025/05/018_2023.pdf` |
| 005/23 | em revisão, subida de novo em 2025/07 | `2025/07/c005-23-20SEI-040079-007354-22.pdf` |
| 031/22 | em revisão, arquivo "respostas-revistas" | `2023/10/c031-SEI-040079.003975.2022_Consulta-n.o-031-2022_respostas-revistas.pdf` |

É uma rodada da `sonda-pdf` com URLs novas. Rodou em 11/12 às 23h pela regra de permissão local do mantenedor para o
comando exato, numa linha só. Grava ao lado das seis em `data/rj/raw/cache/sonda-pdf/`:

```bash
cd auli-server && ./target/release/auli-scraper-rj sonda-pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2024/10/065_2024.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2025/02/001_2025.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2025/09/037_2025.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2026/03/02_2026.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2026/04/16_26.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2026/05/33_2026.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2026/06/Consulta-Tributaria-37-26.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2026/08/C044-26_SEI-040006-005438-2026.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2025/05/018_2023.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2025/07/c005-23-20SEI-040079-007354-22.pdf \
  https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2023/10/c031-SEI-040079.003975.2022_Consulta-n.o-031-2022_respostas-revistas.pdf
```

**O resultado: 11 de 11.**

| Consulta | Páginas | Tamanho | Gerado por | Caracteres (sem espaço) |
|---|---:|---:|---|---:|
| 065/24 | 3 | 152.620 B | Word (Microsoft 365) | 6.278 |
| 001/25 | 6 | 177.648 B | Word (Microsoft 365) | 12.233 |
| 037/25 | 8 | 335.528 B | Word (Microsoft 365) | 17.855 |
| 02/26 | 4 | 472.793 B | Microsoft: Print To PDF | 8.467 |
| 16/26 | 3 | 526.719 B | Microsoft: Print To PDF | 6.350 |
| 33/26 | 7 | 616.319 B | Microsoft: Print To PDF | 18.905 |
| 37/26 | 10 | 789.453 B | Microsoft: Print To PDF | 17.974 |
| 44/26 | 6 | 291.206 B | Word (Microsoft 365) | 13.281 |
| 018/23, 005/23, 031/22 | 1 | 179.827 B | Word 2016 | 316 (o aviso) |

- **Os PDFs em revisão são um arquivo só.** 018/23, 005/23, 031/22 e a 077/24 da 1ª amostra têm o mesmo md5
  (`971e0ff74d708fcff027e308d280a36a`): o aviso da ADI 7.476. O nome "respostas-revistas" da 031/22 e as resubidas
  de 2025 (018/23 em 2025/05, 005/23 em 2025/07) não trazem resposta. Responde à D-RJPAR-6.
- **A 01/26 é caso isolado.** As outras 4 de 2026 impressas pelo "Microsoft: Print To PDF" têm texto: 0 caractere
  ilegível, e 27–29% das palavras são as mais comuns do português, como nas do Word. Sem texto: 1 em 13 respostas das
  duas amostras. Responde à D-RJPAR-8.
- **O nome do arquivo não diz nada:** `NN_AAAA` sai do Word (065/24, 001/25, 037/25) e do "Print To PDF" (02/26,
  33/26); o nome antigo `C0NN-…` também é de 2026 (44/26).
- **As de 2026 impressas vêm com os nomes apagados.** A 02/26 tem lacunas no lugar dos nomes ("Trust denominado
  “      Trust”", "A Sra. faleceu…"). Talvez seja por isso que foram impressas: tarja antes de publicar.
- **A mesma estrutura:** cabeçalho do governo, "Assunto", "CONSULTA 002/26", "I. RELATÓRIO". Nada novo para o parse.

## 6. Modelo proposto (molde SC)

- **Registro:** `numero` (D-RJPAR-4), `assunto` = o assunto do índice, `link` = o PDF em `https`, `corpo` = o
  texto do PDF, com o processo na 1ª linha.
- **Incremental, como os outros pareceres:** o índice vai sempre à rede (o defeito do SC no PR #248 era o índice do
  cache). Só a consulta inédita baixa o PDF e vira `.md`; a que já existe é pulada.
- **Guardas:** índice com menos de 500 linhas de 2020+; ano sem tabela; número que não normaliza. O PDF sem texto
  entra só com o assunto (D-RJPAR-8), e o que é só o aviso de revisão fica fora (D-RJPAR-6). Nenhum dos dois derruba
  a rodada; os dois são contados e listados.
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

## 8. Implementação (12/12)

`auli-scraper-rj pareceres` (`pareceres.rs`, PR `feat/rj-pareceres`), no modelo do §6. O que a implementação acrescentou
ou mudou:

- **Título:** `Consulta Tributária nº <número>` (D-RJPAR-4); o arquivo é o slug dele
  (`consulta-tributaria-no-065-22-esclarec.md`).
- **O número partido:** os "espaços" do §3 eram o número partido em dois links (`<a>03</a><a>5/25</a>`). O texto da
  célula se junta sem separador; a palavra do fim ("esclarec") vira sufixo com hífen.
- **Cache do texto extraído** em `data/rj/raw/cache/pareceres/texto/<slug>.txt`, como o SP TIT: a 1ª rodada (~558
  downloads) que cair no meio retoma sem baixar de novo. O aviso de revisão também vai ao cache, mas a rodada ao vivo
  o baixa de novo (D-RJPAR-6): são 12 downloads por rodada.
- **Cabeçalho e rodapé:** saem as linhas na mesma posição da margem em metade das páginas ou mais. Uma regra só de
  repetição apagava as perguntas da consulente que a resposta transcreve de novo (001/25, 37/26).
- **5 falhas seguidas** param a rodada; o que veio é gravado, e o código de saída fica ≠ 0.
- **065/22:** o índice troca os links da "065/22" e da "065/22 esclarec" (§3, item 4; confirmado na 1ª rodada, §9).
  A exceção `TROCADAS` devolve cada PDF à sua linha, e para a rodada com erro se uma das linhas sumir ou se os links
  deixarem de estar trocados: a exceção não fica velha em silêncio.
- **Testado:** o índice inteiro de 11/12 (`cache/sonda/`) dá as contas do §3 (571; 558 PDF, 6 no `legislacao.`; 11
  sem arquivo; 2 `.docx`; 12 avisos no assunto); a limpeza contra as 13 respostas das amostras; e2e com o Chromium
  contra dois servidores locais que barram o GET (bloqueio → Chromium, GET liberado, incremental, `--usecache` sem rede,
  falhas em sequência).

**A 1ª rodada** baixa ~546 PDFs (558 menos os 12 avisos, que voltam todas as rodadas) com 1 s entre eles, ~15 min. É
uma navegação pelo desafio da proteção: roda o mantenedor (o modo automático do Claude Code a barra), com o binário de
release:

```bash
cd auli-server && ./target/release/auli-scraper-rj pareceres
set -a; . ../.env; set +a; ./target/release/auli-collections rj sinopse
cd .. && scripts/build-packs.sh rj pareceres
```

Depois dos packs, a `rj` ganha `pareceres` no `config/registry.toml` (e `node scripts/tools/gen-frontend-entities.mjs`).

## 9. A 1ª rodada (12/12)

Rodada pelo Claude Code com o "pode rodar" do mantenedor, com o binário de release de `8d84e02`. **541 das 546**
em `data/rj/docs/pareceres/`; fora, como previsto: 11 sem arquivo, 2 `.docx` e 12 avisos de revisão (D-RJPAR-5 e 6).
A 01/26 entrou só com o assunto (D-RJPAR-8). As respostas mais curtas (010/23, 042/22, 1,2 KB) são revisões de uma
página, não falhas; nenhum aviso vazou para um `.md`.

- **O `legislacao.` (as 6 de 2025 que estão lá).** Na 1ª passada, a raiz não terminou de carregar em 120 s e o
  Chromium caiu: as 4 seguintes falharam na hora e a 6ª nem foi tentada (5 falhas em sequência). Na 2ª passada a raiz
  abriu e a 047/25 veio; as 052 a 056/25 receberam a página de "IP bloqueado" (1.605 B) **de dentro do Chromium**,
  o que nas amostras de 11/12 não acontecia (a 052/25 veio). O host passou a recusar o IP depois de ~550 downloads.
  Não se insiste nem se contorna: as 5 entram numa rodada de outro dia, que só pede elas. O `portal.` não foi junto:
  às 15h52, uma `sonda-pdf` da 030/22 entrou pelo índice e trouxe o PDF idêntico ao da amostra de 11/12 (mesmo md5).
  O GET simples, esse, já recebia "IP bloqueado" antes da rodada, com o UA de navegador do kit (em 02/11 recebia o
  desafio): o bloqueio por UA não diz nada do IP.
- **065/22: os links, não os rótulos.** Cada linha tem o número e o assunto certos e o PDF da outra. A "065/22"
  (assunto: "… – Esclarecimento sobre o correto procedimento") é o Parecer 173/2022, a resposta à consulta, cujo
  ASSUNTO é esse mesmo esclarecimento, e está em `c065-22-SEI-…pdf`; a "065/22 esclarec" (assunto: "… Procedimentos
  relativos ao destaque do ICMS nas NF-e") é o "Recurso à Consulta nº 065/22 – Esclarecimentos", em
  `c065-22-esclarec-…pdf`. Corrigido pela exceção `TROCADAS` (§8). Para refazer os dois `.md` sem rede: trocar entre si
  os dois textos em `cache/pareceres/texto/`, apagar os dois `.md` e rodar `auli-scraper-rj --usecache pareceres`. Num
  diretório à parte, a reconstrução das 541 pelo cache deu os mesmos bytes da rodada em 539 e, nas duas da 065/22,
  cada PDF na sua linha.
- **2ª rodada (23/12).** O `legislacao.` abriu sem bloqueio, e as 052 a 056/25 vieram, com 14 novas de 2026 (076 a
  090/26; a 088/26 não está no índice do portal, que passou de 571 para 585 consultas de 2020+): **560**, 19
  sinopses, 0 falhas.
