# ESTUDO-RJ-Faqs — Perguntas frequentes da SEFAZ-RJ (coleção `faqs` da entidade `rj`)

**Data:** 2026-12-11 (busca na web + sonda pelo Chromium, D-RJ-WAF estendida à descoberta). · **Estado:** **decidido e
coletado em 11/12/2026** — o mantenedor decidiu as três páginas e a coleta pelo Chromium (D-RJFAQ-1, -2); a coleta deu
**110 perguntas** (§7). · **Órgão:** Secretaria de Estado de Fazenda do Rio de Janeiro (SEFAZ-RJ). · **Antes, a `rj`
tinha só `servicos`** (catálogo "Nossos Serviços", 91, pelo Chromium desde 02/11 —
[auli_scraper_pendências.md](../auli_scraper_pendências.md) §4).

> **TL;DR — três páginas de FAQ vivas, 110 perguntas, todas atrás da proteção anti-robô.**
>
> Não há página central. As FAQs são páginas de subsites do WordPress multisite em `portal.fazenda.rj.gov.br`:
> **Pagamentos** (52 perguntas em 9 seções: IPVA, ITD, ICMS, ICMS Importação, Auto de Infração, Taxas, Restituição,
> Outras Receitas, Outras Dúvidas; atualizada em 26/12/25), **DECLAN-IPM** (51 em 22 seções; 19/03/26) e
> **Ouvidoria** (7; 25/09/24). A do SCDI, que o buscador ainda indexa, dá "Página não encontrada". A pesquisa de
> perguntas do Fale Conosco devolveu a página de "IP bloqueado" até ao Chromium.
>
> O portal inteiro (a família `fazenda.rj.gov.br`) só serve páginas a um navegador que execute o desafio JavaScript;
> o AuliBot recebe "IP bloqueado". Coletar as FAQs é estender a D-RJ-WAF da página do catálogo a mais três páginas
> por rodada.

---

## 1. O que foi avaliado (11/12/2026)

**Sem tocar o portal:** o catálogo de serviços em cache (02/11) e uma busca na web. O catálogo linka ~25 hosts da
SEFAZ-RJ e nenhuma página de FAQ. O AuliBot recebe a página de "IP bloqueado" (1.605 B) no `portal2` e no
`atendimentodigitalrj`: o bloqueio cobre a família, não só o portal.

**Pelo Chromium:** `auli-scraper-rj sonda` (PR #260), rodado de `auli-server/` às 20:19 com as cinco URLs achadas na
busca, uma navegação por URL, 1 s entre elas. O HTML renderizado ficou em `data/rj/raw/cache/sonda/`.

| Página | Resultado | Conteúdo |
|---|---|---|
| `/pagamentos/duvidas-frequentes/` | ✅ 120 KB | **52 perguntas**, 9 blocos do plugin Easy Accordion, um por tema |
| `/declan-ipm/duvidas-frequentes/` | ✅ 118 KB | **49 perguntas em `<h3>`** dentro de 22 seções do acordeão do tema, mais 2 seções sem `<h3>` (§2) |
| `/ouvidoria/perguntas-frequentes-faq/` | ✅ 48 KB | **7 perguntas**, 1 bloco Easy Accordion |
| `/scdi/perguntas-frequentes/` | 404 do WordPress | "Ops! Página não encontrada"; o buscador ainda mostra a página "Atualizada em 26/09/24" |
| `/fale-conosco` | ❌ "IP bloqueado" | o Chromium recebeu a página de bloqueio, a única das cinco (§4) |

Os menus das três páginas não linkam nenhuma outra FAQ. Eles linkam outros subsites (`ipva`, `itd`, `icms`,
`cadastro`, `taxas`, `dec`, `gre`), que não foram sondados.

## 2. Estrutura das páginas

**Pagamentos e Ouvidoria (Easy Accordion).** Cada bloco `div.sp-easy-accordion` é um tema; o heading anterior ao
bloco dá o nome (`IPVA`, `ITD`…). Cada pergunta é um `h3.ea-header` com um `<a id="ea-header-<N>">`, e a resposta é o
painel `#collapse<N>` que o `data-sptarget` aponta. As perguntas vêm numeradas por tema ("1) Como efetuar o pagamento
do IPVA?"). Respostas de 18 a 5.129 caracteres, com e-mails e links; nenhuma vazia.

**DECLAN-IPM (acordeão do tema).** 22 seções Bootstrap: o botão (`aria-controls="collapse-parent-<N>"`) dá o título
da seção ("1 – Obrigatoriedade de entrega") e o `div.accordion-body` traz as perguntas em `<h3 class="wp-block-heading">`
("1.1 – Quem está obrigado…"), com a resposta nos irmãos até o próximo `<h3>`. Duas seções não têm `<h3>`:

- a 19 tem a pergunta no próprio título ("19 – Como devo proceder para obter a segunda via do recibo…?") e a resposta
  no corpo; o corpo traz também uma subpergunta em parágrafo negrito, não em `<h3>` ("19.1 – Ao transmitir a
  declaração … O que fazer?"), achada na implementação;
- a 2, "Prazo de entrega", é um aviso, não uma pergunta: "DECLAN-IPM Normal até: 23/05/2025…" — prazo de 2025 numa
  página atualizada em 19/03/26.

Os `<h3>` não têm `id`: o link por pergunta só chega à página (ou à seção, se `#collapse-parent-<N>` servir de
âncora — não testado).

**Números (11/12/2026):** Pagamentos 52, DECLAN-IPM 49 + 2 (a seção 19 e a 19.1), Ouvidoria 7 — **110**.

## 3. Modelagem proposta

Lista curada de 3 páginas (molde PE/PA): sem índice central e sem API acessível, o total é uma página por subsite.

| `FaqRaw` | Pagamentos / Ouvidoria | DECLAN-IPM |
|---|---|---|
| `pergunta` | o texto do `h3.ea-header`, com o número ("1) …") | o `<h3>`, com o número ("1.1 – …"); na seção 19, o título da seção |
| `resposta` | o painel `#collapse<N>` pelo `kit::html::html_para_texto` | os irmãos até o próximo `<h3>`, idem |
| `origin` | `Pagamentos \| IPVA` (o tema do bloco); `Ouvidoria` | `DECLAN-IPM \| 1 – Obrigatoriedade de entrega` (a seção) |
| `url` | a página + `#ea-header-<N>` | a página (os `<h3>` não têm âncora) |

**Guardas (`Err`):** página que não é a pedida (bloqueio, desafio ou 404 pelo título); bloco ou seção sem pergunta,
fora a 2 do DECLAN; resposta vazia; pergunta repetida com o mesmo link.

## 4. Pontos abertos

- **Fale Conosco.** A única das cinco que o Chromium não abriu, depois de quatro páginas em ~13 s. Não ficou bloqueio
  de IP: cinco minutos depois a sonda das consultas (§6) passou. Fica a dúvida entre regra própria da página do
  formulário e bloqueio por frequência de curta duração. A pesquisa de perguntas dele (setor Legislação) pode ser a
  maior base de FAQ do RJ, e não se sabe o tamanho.
- **SCDI.** A FAQ do comércio exterior saiu do ar ou mudou de endereço; o menu da página 404 não aponta outra.
- **Outros subsites** (`ipva`, `itd`, `icms`, `cadastro`, `taxas`, `dec`, `gre`): podem ter FAQ própria; cada sonda é
  uma navegação a mais pelo Chromium.

## 5. Decisões

O mantenedor decidiu em 11/12/2026 as duas primeiras ("all three pages, go ahead with the collection"). As outras
quatro entraram na implementação como propostas aqui.

- **D-RJFAQ-1 — Escopo v1 — DECIDIDA: as três páginas.** Pagamentos + DECLAN-IPM + Ouvidoria (110). A Ouvidoria
  não é tributária (Fala.BR, identidade do manifestante), mas é FAQ da SEFAZ; a alternativa era deixar só as duas
  tributárias (103).
- **D-RJFAQ-2 — Coleta pelo Chromium — DECIDIDA.** A D-RJ-WAF passa a cobrir a coleta das FAQs, três navegações por
  rodada, 1 s entre elas, com o mesmo critério de saída do catálogo (um GET simples antes; se o portal servir a
  página, o navegador nem abre).
- **D-RJFAQ-3 — DECLAN-IPM seção 2 fora:** é um aviso de prazo, não pergunta, e está desatualizado.
- **D-RJFAQ-4 — Link:** `#ea-header-<N>` onde existe; a página no DECLAN-IPM.
- **D-RJFAQ-5 — Fale Conosco e outros subsites fora da v1:** sondar depois, uma página por vez, se o mantenedor
  quiser estender a sonda.
- **D-RJFAQ-6 — SCDI fora:** 404.

## 6. Achado à parte: as consultas tributárias (candidato a `pareceres`)

`/consulta-tributaria/consultas-realizadas/` (sonda das 20:27, 465 KB) é o índice das respostas a consultas da
SEFAZ-RJ: **uma tabela por ano, de 2016 a 2026**, com "Consulta nº" (`01/26`, `001/25`), "Processo nº"
(`SEI-040006/009191/2025`) e "Assunto" — uma ementa curta (mediana 110 caracteres, máx. 1.271) — e o link para o PDF
da resposta.

| | 2016–2019 | 2020–2026 | total |
|---|---|---|---|
| consultas | 514 | **571** (82, 92, 68, 93, 105, 56, 75) | 1.085 |

55 linhas não têm PDF; dos 1.030 PDFs, 1.024 estão no próprio subsite (`/consulta-tributaria/wp-content/uploads/…`,
atrás da mesma proteção) e 6 no `legislacao.fazenda.rj.gov.br`. Com o corte de 2020 adotado em SP e no RS, seriam
~571 pareceres. O corpo está no PDF: coletar pede baixar os PDFs através da proteção, o que é outra extensão da
D-RJ-WAF e outro estudo.

## 7. Coleta de 11/12/2026

`auli-scraper-rj faqs` (`faqs.rs`), rodado de `auli-server/`: o GET simples na página de Pagamentos recebeu o
bloqueio; o Chromium abriu as três páginas. **110 perguntas**: Pagamentos 52 em 9 temas, DECLAN-IPM 51 em 21 seções
(o aviso de prazo fora), Ouvidoria 7. Snapshot e árvore iguais aos da leitura das páginas da sonda das 20:19 —
nenhuma das três mudou nas duas horas. `--usecache` reproduz (árvore idêntica byte a byte, snapshot a menos do
`coletado_em`). 110 `.md` e 110 vetores (`build-packs.sh rj faqs`); a árvore `docs/servicos` e o pack de serviços saíram com o
mesmo md5. Uma resposta (o auto de infração, 5.921 caracteres) passa do teto de 6.000 do vetor com a trilha e a
pergunta.

Smoke `/v1/retrieve` num servidor de laboratório só com os packs do RJ, cinco perguntas escritas de outro jeito: o
alvo em 1º em quatro ("quem é obrigado a entregar a DECLAN-IPM" → 1.1; "segunda via do recibo" → 19; "restituição de
ICMS pago a mais" → Restituição 3; "quando procurar a ouvidoria" → Ouvidoria 1); em "como pago o IPVA do meu carro",
a 1) do IPVA veio em 3º, atrás de duas do mesmo tema (0,326 / 0,339 / 0,342).

Texto: nenhuma tag, entidade ou caractere invisível nas respostas; links relativos absolutizados. Um `<` no texto
("valor da taxa<") é do portal (`valor da taxa&lt;</a>`) e fica.
