# Scrapers por entidade (`auli-scraper-<id>`)

Referência das 9 implementações de scraper da frota Auli. Cada crate é um **binário por
entidade** que raspa o catálogo de serviços (e, conforme o estado, as FAQs, as consultas e os acórdãos: a
[tabela de cobertura](../../../README.md#content-types) está no README) de uma SEFAZ estadual
e grava um **snapshot v3** que o `auli-collections` deriva em artefatos e o `auli update` vetoriza.

Fonte da verdade das entidades: [`config/registry.toml`](../../../config/registry.toml). Este doc
descreve o *como* de cada scraper; a lista de entidades vive lá.

> Última atualização: 2026-07-13 (frota com 27 entidades; + coleta de **pareceres** do RS).

---

## 1. Arquitetura comum

Todos os scrapers seguem o mesmo esqueleto:

- **Um crate binário por entidade** (D-F2.1). Cada um conhece só o seu `ENTITY` e **não lê o
  registry** — a entidade é hard-coded no crate.
- **Sem navegador headless — uma exceção.** Só o `auli-scraper-rj` depende de `headless_chrome` (D-RJ-WAF,
  02/11/2026: o portal da SEFAZ-RJ só serve o catálogo a quem executa o desafio JavaScript da proteção
  anti-robô); o `check-scraper-boundary.sh` barra qualquer outro. O RS já usou, hoje não. Doutrina vigente:
  *discovery-first; API JSON > HTML server-side; navegador só por exceção registrada*.
- Dependem de **`auli-contract`** (tipos + I/O do snapshot, shape per-público) +
  **`auli-scraper-kit`** (o cardápio comum abaixo) — **nunca** de `fastembed`/`ort`/vector-store.
  Recíproca (D-C1): nada fora de `scrapers/` depende do kit.
  O kit depende também do **`auli-anon`**, que é leve, para achar e marcar CPF, CNPJ e chave de nota
  (`auli_anon::documentos`, a regra única, a mesma do chat).
- **CLI uniforme:** `auli-scraper-<id> [--usecache] <coleção>` — `servicos` em todos; `faqs`, `consultas` e
  `acordaos` onde a entidade tem a coleção (a tabela de cobertura do [README](../../../README.md#content-types)), e
  `all` (serviços + FAQs) onde há FAQs. Fora do padrão, o `acordaos-materias` do MG; apelidos: `tarf` (RS), `tat`
  (SC) e `pareceres` (até 31/03/2027).
- **Saída:** `data/<id>/<id>-servicos-snapshot.json` (schema v3), gravado por
  `kit::snapshot::write_servicos`. Cache de páginas/respostas em `data/<id>/raw/cache/` (gitignored).
- **Pipeline downstream:** `auli-collections <id>` (deriva `raw/*.json` + `.txt`) →
  `scripts/build-packs.sh <id>` (vetoriza BGE-M3) → `scripts/build-frontend-public.sh <id>`.

### Cardápio do kit (o "como raspar" compartilhado)

Extraído das cópias por-entidade (as ~500 linhas duplicadas de fetch/UA/clean/scraper_info):

| Item | O que faz | Quem NÃO usa (exceção documentada) |
|---|---|---|
| `kit::http::get_string(agent, url, &GetOpts)` | GET com retry 3× + backoff ×2; `GetOpts { log_prefix, accept, headers, attempts, base_delay, limite_bytes }` (`limite_bytes`: o teto do corpo, quando os 10 MB do `ureq` não bastam — as FAQs do RO trazem 21 MB) | ba (charset latin1), mg (headers+`Value`), rs-faqs (infra própria) |
| `kit::http::post_json(agent, url, headers, body, &GetOpts)` | POST JSON com retry (ce/mt) | — |
| `kit::clean(s)` | zero-width + nbsp + squeeze | — |
| `kit::clean_decoded(s)` / `kit::decode_entities(s)` | decode de entidades HTML + squeeze (pr/ba) — **sem** strip de zero-width | — |
| `kit::html::html_para_texto(s, Opcoes { base, quebras_do_fonte })` | HTML das respostas de FAQ → texto: bloco vira linha, link vira `texto "url"` (uma vez só quando o texto é a URL), tag HTML sai, `<` que é texto fica, entidades decodificadas uma vez (D-KITHTML-1..8, `docs/ESTUDO-kit-html-para-texto.md`). `kit::html::endereco(href, base)` decide se um `href` vale ir para o texto | pe e rn (percorrem o DOM); o `tarf.rs` do rs (outro contrato) |
| `kit::linhas::{linhas, segmentar}` (+ `sem_cloak`, `sem_prefixo_r`, `numeracao_irregular`) | FAQ em linhas para os portais em que a pergunta é um trecho em negrito no meio do texto: pergunta = linha toda em destaque terminada em "?" (só as numeradas quando a maioria é numerada; a linha em negrito que continua a numeração também, se tem letra — o "10." sozinho é item da resposta —, e a marcada com o número sem separador, "49 Deve…?", se continua a numeração; a nota entre parênteses depois do "?" não conta; numa seção sem negrito, as numeradas); grupos "… - PERGUNTAS FREQUENTES"; e-mail protegido do Joomla → o texto visível (D-PBFAQ-2, D-PAFAQ-2, -3) | pb e pa (os dois Joomla) |
| `kit::sydle::secoes(md, base)` | as seções (`<div class="section-wrapper">`, `#section-<slug>`) de um artigo do Sydle ONE, nos moldes de 2024 (`## `, markdown) e 2026 (`<h2>`, HTML): slug, título e corpo em texto (e o corpo cru); erro quando o molde muda (D-SYDFAQ-6, `docs/faqs/ESTUDO-RO-PI-Faqs.md`) | ce e ro (FAQs) |
| `kit::pdf::{extrair, mes_ano}` | o texto (`pdftotext -layout`) e o `(ano, mês)` da criação (`pdfinfo -isodates`) de um PDF, pelo poppler como processo; erro se o corpo não é PDF ou falta o poppler-utils (os testes usam o texto extraído como fixture) | pi, ba e rs (FAQs) |
| `kit::pdf::{texto_em_duas_colunas, ordenar_colunas}` | o texto de um PDF em duas colunas na ordem de leitura: lê as coordenadas (`pdftotext -bbox-layout`) e ordena os blocos de cada página por (coluna, topo) — o `-layout` põe as colunas lado a lado e o modo sem ele às vezes adianta o alto da coluna da direita; `ordenar_colunas` é o miolo puro, testável | sc (TAT) |
| `kit::pessoais::Marcas` (do `auli-anon`) | o CPF, o CNPJ e a chave de nota de um documento viram `[CPF 1]`, `[CNPJ 1]` e `[CHAVE_NFE 1]`, contados por documento na ordem de leitura; o mesmo número tem a mesma marca. `marcas.fechar(&mut [ementa, resumo, corpo])` é o último passo antes de gravar (o `kit::docs::emitir_consultas` já o faz; nos acórdãos do SE, que tiram tudo ao ler, só `em_ordem`). O texto que ainda vai ser cortado, resumido ou lido por outra regra passa antes por `tirar` (ou por `sem_cpf`, quando a marca do CPF ajuda a achar o nome ao lado), com as mesmas `Marcas`: o número partido ao meio não se reconhece mais. Quem tira a linha só com o número da página, ou lê o carimbo da assinatura digital, que parte o CPF de quem assinou, chama antes `juntar_partidos`, e quem corta numa palavra, `sem_marca_partida`. Coletor não escreve regra própria para esses três (o `scripts/tools/check-dados-pessoais.sh` confere); o documento gravado antes da troca (fim de dezembro de 2026) traz as marcas antigas, sem número, e no ES a de asteriscos continua `[CPF omitido]` | — (todas as coleções de consultas e acórdãos o usam) |
| `kit::cache::read_or_bail(dir, url, use_cache)` | cache-read + miss-vira-erro do `--usecache` | ce (terminador de paginação), rs-faqs (mensagem própria) |
| `kit::USER_AGENT` | UA de navegador (Firefox/124 Linux) — a exceção da frota, só com motivo (D-FROTA-UA) | — (os 3 antigos Chrome eram cópia acidental; recoleta ao vivo confirmou ≡) |
| `ScraperInfo::new(nome, versao)` (contrato) | substitui o `fn scraper_info()` boilerplate | — |

**Regra do UA (D-FROTA-UA, decisão do mantenedor, 02/11/2026):** o padrão é o UA institucional
`AuliBot/x.y (+url; contato)`, declarado em cada crate (como desde a D-PA-ROBOTS). O `kit::USER_AGENT`
(navegador) só onde o portal exigir — o RJ responde ao AuliBot com "IP bloqueado"; o ServiceNow do MG
omite o texto do artigo — ou por decisão registrada (robots restritivo: BA, CE), sempre **com o
motivo comentado no call site**. Os usos anteriores à regra, nunca testados com o AuliBot, ficam como
estão e dizem isso no comentário; trocar só com recoleta verificada (lista em
`docs/auli_scraper_pendências.md` §11). O caminho curl (`kit::http::get_via_curl` e `post_form_via_curl`) recebe
o UA de quem chama.

As variantes *line-based* de limpeza
(`clean_text`, que preserva quebras) têm semântica própria por formato e **ficam locais** (ba, mg,
pr, rs).

### Modelo de dados (contrato v3)

Um serviço = um `ServicoRaw { titulo, descricao, link, orgao, ocorrencias[] }`. Cada
`Ocorrencia { publico, classe }` registra onde o serviço aparece no portal. Um serviço listado
sob vários públicos/classes tem **uma ocorrência por listagem** (o schema v2 nativo — não se perde
o caso multi-classe).

### Duas estratégias de identidade

| Estratégia | Como | Quem usa |
|---|---|---|
| **`aggregate_servicos` (kit)** | dedup **por `link`**; monta `Servico` per-público e agrega | sc, pr, mg, pe, ba |
| **`ServicoRaw` direto** | o crate monta os registros; o link **não** é a chave única | rs, sp, rj, ce, ms, mt, go |

O `ServicoRaw` direto existe porque em alguns portais o link não identifica: SP (vários serviços
compartilham a URL de login), RJ (identidade `(link, titulo)`), CE (identidade `_id`; slug não é
único). MS usa o direto por outro motivo: o link **é** único (id numérico embutido), mas as
`ocorrencias` são o produto P(s)×C(s) de taxonomias independentes — o crate monta o fold, não o
`aggregate_servicos`.

---

## 2. Tabela-resumo

| id | Órgão / Estado | Fonte & técnica | Fetch | Públicos | Serviços | Descrição | Identidade | Testes | TLS |
|----|----------------|-----------------|-------|----------|----------|-----------|-----------|--------|-----|
| **rs** | SEFAZ-RS / Rio Grande do Sul | HTTP `ureq`; FAQs (AJAX) + serviços (API JSON `tudofacil`) | JSON+HTML | 5 | 586 | rica (~444) | direto | 5 | rustls |
| **sc** | SEF-SC / Santa Catarina | API JSON Next.js | JSON | 5 | 208 | rica (~736) | agregada | 6 | rustls |
| **sp** | SEFAZ-SP / São Paulo | SharePoint REST `_api` anônimo (2 listas) | JSON | 4 | 537 | curta (~80) | direto | 8 | rustls |
| **pr** | SEFA-PR / Paraná | Drupal server-side; mega-menu "Serviços para você!" | HTML | 7 | 141 | rica (~1185) | agregada | 7 | rustls |
| **mg** | SEF-MG / Minas Gerais | ServiceNow CSM (API JSON) | JSON | 3 | 148 | rica (~3625) | agregada | 3 | rustls |
| **pe** | SEFAZ-PE / Pernambuco | SharePoint 2013 on-prem; menu `#menu_servicos`, 1 GET | HTML | 3 | 38 | **vazia** (menu-only) | agregada | 6 | rustls |
| **ba** | SEFAZ-BA / Bahia | ASP clássico; listagem + fichas de detalhe | HTML | 1 | 204 | rica (~1649) | agregada | 5 | **native-tls** |
| **rj** | SEFAZ-RJ / Rio de Janeiro | WordPress; 1 página, Chromium headless (D-RJ-WAF) | HTML | 1 | 91 | **vazia** (v1) | direto | 10 | rustls |
| **ce** | SEFAZ-CE / Ceará | SPA Sydle ONE; API JSON `getChildren` (POST) | JSON | 1 | 382 | curta (~79) | direto | 6 | rustls |
| **ms** | SEFAZ-MS / Mato Grosso do Sul | WordPress server-rendered; listagem própria, filtros `?usuario=`/`?categoria=`, `pp` alto | HTML | 5 | 276 | **vazia** (v1) | direto | 7 | rustls |
| **mt** | SEFAZ-MT / Mato Grosso | X-Via Portal (SPA React); API pública `POST /v1/search/department`, sem token | JSON | 2 | 27 | rica (~168) | direto | 8 | rustls |
| **go** | SEFAZ-GO / Goiás (Secr. Economia) | Portal Expresso (SPA); API WSO2 `servicosOrgaos/20`, token client_credentials anônimo | JSON | 1 | 103 | rica (inline) | direto | 8 | **curl (WAF JA3)** |
| **pi** | SEFAZ-PI / Piauí | SPA Sydle ONE; API JSON `_search` (**GET**), catálogo "Carta de Serviços", Bearer anônimo do shell | JSON | 1 | 29 | curta | direto | 10 | rustls |
| **am** | SEFAZ-AM / Amazonas | Next.js **App Router**; flight **RSC** (header `RSC: 1`), árvore `items`; público via 3 rotas de perfil | JSON (RSC) | 3 | 278 | curta (resumo) | direto | 9 | rustls |
| **pa** | SEFA-PA / Pará | WordPress do site novo, tipo `pis` (WP REST, `_envelope`) + 3 serviços do paradigital (API Prodepa, `GET /servico/{id}`), anônimo | JSON | 1 | 130 | **rica** (blocos ACF) | direto | 17 | rustls |
| **es** | SEFAZ-ES / Espírito Santo | portal.es.gov.br (X-Via, molde MT); `POST /v1/search` por `departmentSlug`, anônimo | JSON | 2 | 45 | **rica** (`serviceLetterContent` HTML) | direto | 8 | rustls |
| **ro** | SEFIN-RO / Rondônia | Agência Virtual (Sydle ONE conecta-360, molde PI); `GET _search`, catálogo "Serviços", Bearer anônimo | JSON | 1 | 194 | curta | direto | 8 | rustls |
| **to** | SEFAZ-TO / Tocantins | Carta de Serviços (ASP.NET/IIS, HTML); `listar_servico.aspx?cod_empresa=37` + detalhe por span `lbl*` | HTML | 4 | 45 | **rica** (Carta) | direto | 8 | rustls |
| **ma** | SEFAZ-MA / Maranhão | Portal SGC (Angular + Spring); login anônimo público + `GET /portal/servicos` + `conteudos/{id}` | JSON | 4 | 38 | **rica** (conteúdo) | direto | 6 | **rustls + cert** |
| **ap** | SEFAZ-AP / Amapá | SPA Angular; catálogo **hardcoded no bundle JS** (`mock*` no chunk lazy, descoberto via runtime) | JS (bundle) | 1 | 49 | **rica** (embutida) | direto | 5 | **rustls + cert** |
| **ac** | SEFAZ-AC / Acre | WordPress + Elementor; Carta (`page_id=6732`) → 17 posts (`?p=`), corpo em `.elementor-widget-theme-post-content` | HTML | 1 | 17 | **rica** (post) | direto | 4 | **rustls + cert** |
| **df** | SEFAZ-DF / Distrito Federal | Carta de Serviços (ColdFusion); a listagem embute a **árvore JS inteira** (1 fetch → 476), detalhe `servico.cfm` accordion `.panel-body` | HTML | 2 | 476 | **rica** (~1.077) | direto | 4 | **curl (WAF JA3)** |
| **rn** | SEFAZ-RN / Rio Grande do Norte | WordPress + SPA React; WP REST `wp/v2/servicos` (15 cards), enriquece os que linkam `/postagem/` com o ACF `Matéria` | JSON | 1 | 15 | **parcial** (5/15, post) | direto | 4 | rustls |
| **pb** | SEFAZ-PB / Paraíba | Carta de Serviços (PHP); `servicos.php` accordion → `saibamais.php?id=N` ficha rica (pares `<h3>/<h6>`) | HTML | 2 | 101 | **rica** (~1584) | direto | 4 | rustls |
| **al** | SEFAZ-AL / Alagoas | Portal Alagoas Digital (API REST pública, "Dados Abertos"); `organs.json`→`services.json?organ_id`→`services/{id}.json` | JSON | 7 | 60 | **rica** (~1030) | direto | 6 | rustls |
| **se** | SEFAZ-SE / Sergipe | SharePoint 2013; Carta = 1 página (`servicos_cidadao.aspx`, Bootstrap accordion, 91 painéis), 1 GET | HTML | 1 | 91 | **rica** (~900) | direto | 4 | **curl (EOF ureq)** |
| **rr** | SEFAZ-RR / Roraima | Site custom; catálogo no array `apps` do `script.js` (`{category,title,description,href}`) | JS (bundle) | 2 | 16 | curta (~97) | direto | 3 | rustls |

Contagens de serviços = snapshot atual em `main`. Total de testes da frota: **167** (todos os crates cobertos).

---

## 3. Padrões transversais (gotchas)

### TLS — cipher-check antes de assumir

`ureq` usa **rustls** por padrão, que **só suporta ciphers AEAD (GCM/ChaCha20)**. Servidores gov
antigos podem oferecer só **TLS 1.2 CBC** — aí o handshake do rustls é resetado (`Connection
reset by peer`) enquanto curl/OpenSSL conectam. **Só o BA** caiu nisso (IIS antigo, CBC-only) e usa
**native-tls (OpenSSL)**. Diagnóstico de um novo portal:

```bash
curl -sS URL              # se 200 → não é rede/robots
openssl s_client -connect host:443 -cipher ECDHE-RSA-AES128-GCM-SHA256   # NONE → CBC-only → precisa native-tls
```

### Guards que falham alto (princípio D-RJ5)

Scrapers mais novos (rj, ce) validam contagens mínimas e **falham alto** se a página vier capada,
em vez de gravar um snapshot degradado. O **cache só grava depois dos guards** — uma resposta
capada nunca envenena o cache.

### Cache

`kit::cache` grava 1 arquivo por URL lógica em `data/<id>/raw/cache/`. `--usecache` lê só do cache
(sem rede). Para APIs paginadas (CE), a chave inclui o `pageSize` (respostas de pageSize diferente
não são reaproveitadas).

### Robots / etiqueta

**Regra do robots (D-FROTA-ROBOTS, decisão do mantenedor, 07/11/2026):** o `robots.txt` não é critério de
coleta — vale para todo portal e toda coleção (`docs/auli_pendencias.md` §44). Ficam obrigatórias as
mitigações da D-PA-ROBOTS: UA AuliBot (regra do UA acima), cortesia ≥ 1 s sem paralelismo, cache, nunca
autenticar. O robots de cada fonte continua registrado no estudo, como fato.

Portais com robots restritivo (BA, CE) usam **User-Agent de navegador** e coleta de baixíssima
frequência (cortesia entre fetches). São catálogos públicos, coleta rara. PE saiu da lista em 06/11/2026: o
robots dele libera `*` (D-PE4), e as duas coleções de PE passaram ao AuliBot. Desde a D-FROTA-ROBOTS, BA e CE
não têm mais motivo para o UA de navegador: são candidatos ao AuliBot, com recoleta verificada.

---

## 4. Detalhe por entidade

### rs — SEFAZ-RS (Rio Grande do Sul)

- **FAQs e pareceres** além de serviços (`auli-scraper-rs [--usecache] faqs|servicos|consultas`).
- **Serviços:** API JSON do Tudo Fácil (`fazenda.rs.gov.br/_service/tudofacil/capaservicos`) — não
  precisa mais de headless Chrome (era o único que usava).
- **FAQs:** `atendimento.receita.rs.gov.br/perguntas-frequentes-antigo`, via AJAX (raiz `categoriafaq`
  preservada pelo portal; desde nov/2026 `/perguntas-frequentes` é um índice novo com as perguntas inline —
  estudado como guarda e plano B, `docs/faqs/ESTUDO-RS-Faqs-Indice.md`). Link por pergunta (`<página>#panel-N`), uma
  ocorrência por painel no snapshot (o portal tem páginas-alias) e resposta sem o texto dos botões de UI
  (D-RSFAQ-3..5). Seis itens de menu redirecionam para PDFs de perguntas (NFCom, GES Bebidas, GES Comunicações,
  Convênio 201/17, Autorregularização, NFC-e sem GTIN — 188): entram pela lista `FaqSource::pdfs`, lidos por um leitor só
  (`faqs/pdf.rs`, `kit::pdf`: cabeçalho/rodapé repetidos e sumário fora, a numeração do corpo manda, link
  `<item>#page=N`; D-RSFAQ-7); o manual do ITCD e outros dois itens-PDF ficam fora.
- **Consultas** (os Pareceres — "Consultas Formais Respondidas"; módulo `consultas.rs`): Portal de Legislação (`legislacao.sefaz.rs.gov.br`,
  ASP.NET WebForms/IIS, windows-1252) via **curl subprocess** (ureq recebe resposta degradada; cookie
  de sessão obrigatório, senão o servidor pendura). O filtro "Consultas Formais Respondidas" é **estado
  de sessão**: a paginação (`LinkToPage`) precisa reenviar o **formulário inteiro** (`collect_form_fields`)
  — só o VIEWSTATE não basta, ou o servidor volta à busca padrão (26 pareceres em 367 docs mistos);
  full-form → **372** (pareceres+informações). Detalhe `DocumentView.aspx?inpKey=N` (público, `#DOCContent`).
  Grava um `.md` por consulta inédita em `data/rs/docs/consultas/` (sem `resumo` — a sinopse é posterior).
  Descoberta em `docs/REGISTRO-scrapers.md#rs-pareceres`.
- 586 serviços, 5 públicos (Cidadãos/Empresas/Fornecedores/Agentes/Servidores). `ServicoRaw`
  direto. 5 testes (+ testes de parse/form/charset dos pareceres).

### sc — SEF-SC (Santa Catarina)

- **API JSON Next.js** (`www.sef.sc.gov.br`) — o portal expõe os dados de build/página em JSON.
- 208 serviços, 5 públicos (Cidadão/Empresa/Servidor Público/Estudante/Prefeitura). Agregada.
- 6 testes (normalize_links, parse_build_id, StringOrNum, parse listagem/detalhe, build_descricao).
- **FAQs** (`auli-scraper-sc faqs`): base `/perguntas`, uma chamada
  `/_next/data/<buildId>/perguntas/buscar.json?assunto=<raiz>` por raiz da árvore `perguntas.json`;
  dedup do dobro dos nós intermediários, 3º nível vindo do `Assunto` de cada pergunta, HTML → texto.
  Sempre à rede (cache só com `--usecache`). 1.306 perguntas (01/11/2026), 11 testes. Descoberta em
  `docs/REGISTRO-scrapers.md#sc-faqs`.

### sp — SEFAZ-SP (São Paulo)

- **SharePoint REST `_api` anônimo** (`portal.fazenda.sp.gov.br/servicos/_api/web/lists`) — duas
  listas ('Serviços' e 'Homes 360') em JSON. Sem HTML parse.
- Um serviço pertence a várias **facetas** (Cidadão/Empresa/Servidor/Tributo) → múltiplas
  ocorrências. `ServicoRaw` **direto**: vários serviços compartilham a URL de login, então o link
  não é único.
- 537 serviços, 4 públicos. Descrições **curtas** (blurb do card, ~80 chars). 8 testes
  (clean, canonical, parse verbose/facet, build_corpo, build_servico — ocorrência por faceta).
- **FAQs** (`auli-scraper-sp faqs`): uma lista SharePoint `Perguntas Frequentes` por subsite, enumerados
  pela `Homes 360` (a chamada do plugin da página central), pela mesma `_api` anônima. HTML do editor
  SharePoint → texto (entidades numéricas, espaço cru, `<style>`/`<svg>`, tabelas, `href`/`src` relativos);
  `Assunto` MultiChoice → trilha `Home | A, B`; link = o do botão "copiar link" (`…perguntas-frequentes.aspx#ID=`).
  Sempre à rede (cache só com `--usecache`). 2.665 perguntas em 64 subsites (01/11/2026), 15 testes.
  Descoberta em `docs/REGISTRO-scrapers.md#sp-faqs`.
- **Acórdãos do TIT** (`auli-scraper-sp acordaos [--desde AAAA-MM]`): a Consulta de Acórdãos do TIT
  (`www.fazenda.sp.gov.br/VDTIT/ConsultarVotos.aspx?instancia=2`), ASP.NET WebForms sem CAPTCHA. Busca
  por mês de publicação, grade de 6 linhas por postback `Page$N`, PDF do inteiro teor por postback do
  `lnkArquivo` (não há URL por acórdão) → `kit::pdf`. A sessão (`ASP.NET_SessionId`) vai à mão no
  `Cookie`; os `select` mandam `0`. Sem `--desde`, os últimos 3 meses; `--desde 2020-01` refaz o
  recorte. Ficam de fora diligências, despachos de admissibilidade, avisos sem acórdão e primeira
  instância; processo físico (PDF em imagem) entra só com a ementa. O PDF tem de trazer o AIIM da linha
  na tabela `DRT Número Ano AIIM Câmara` (o TIT já serviu o PDF de outro AIIM): senão é falha da linha,
  e o texto sai do cache para a próxima rodada baixar de novo. PDF do PDFCreator (2020–2025) com fontes
  sem `ToUnicode` sai do `pdftotext` com o número do glifo no lugar da letra: `desembaralhar` (ordem
  padrão do Macintosh, glifo + 29 até o til, tabela acima) e a mesma guarda no texto decodificado. PDF
  sem texto legível (digitalizado, ou com o corpo noutra fonte: mais de 1 glifo ilegível por mil
  letras) entra, como o físico, só com a ementa, da grade ou do PDF se ela se lê inteira. Link = a
  consulta filtrada pelo processo. O cache guarda o texto do PDF, não o PDF. Estudo:
  `docs/ESTUDO-SP-TIT.md` §10–§11.

### pr — SEFA-PR (Paraná)

- **Drupal server-side** (`fazenda.pr.gov.br/Pagina/Carta-de-servicos`), HTML pronto (padrão de
  referência dos scrapers HTML mais novos).
- Mega-menu **"Serviços para você!"** em 7 abas (público) × grupos (classe); um mesmo link aparece
  sob várias abas → agregação por link.
- 141 serviços, 7 públicos (Cidadão/Empresa/Município/Produtor rural/Receita-PR/Programas/Legislação).
  Descrições ricas (~1185). 7 testes (parse_panel do mega-menu, canonical/canonical_any,
  normalize_body_links, html_block_to_text, decode_entities).
- **FAQs** (`auli-scraper-pr faqs`): Portal de Atendimento do SAC (`atendimento.fazenda.pr.gov.br/sacsefa`),
  outro host, PHP server-side. `index` (48 referentes) + uma página `assuntosReferente/<id>` por
  referente, com todas as perguntas em cards de assunto. Cadeia TLS incompleta → Sectigo **DV** R36
  embutido como trust anchor (não o OV R36 do AC); HTML → texto com lista fechada de tags (o texto usa
  `<` como seta); link = página + `#heading<N>`. Sempre à rede (cache só com `--usecache`). 1.321
  perguntas (01/11/2026), 18 testes. Descoberta em `docs/REGISTRO-scrapers.md#pr-faqs`.
- **Consultas e acórdãos** (`auli-scraper-pr consultas|acordaos`): o Folio LivePublish da SEFA
  (`legislacaotributaria.pr.gov.br/sefacre`, módulo `folio.rs`), um documento por consulta
  (`CONSULTAS_PESQ`, 2007+) ou por acórdão do CCRF (`ACORDAOS_PESQ`, 2020+). Windows-1252, sumário
  paginado com `start` inclusivo, listagem sempre ao vivo e documento em cache. Estudos:
  `docs/ESTUDO-PR-Consultas-Folio.md` e `docs/ESTUDO-PR-CCRF.md`.

### mg — SEF-MG (Minas Gerais)

- **ServiceNow CSM** (`atendimento2.fazenda.mg.gov.br`), API JSON da Service Portal page.
- 148 serviços, 3 públicos (Cidadão/Empresas/Produtor Rural). Agregada. **Descrições mais ricas da
  frota** (~3625 chars). 3 testes.
- **FAQs** (`auli-scraper-mg faqs`): Portal SPED MG (`portalsped.fazenda.mg.gov.br/spedmg`), outro host,
  OpenCms com HTML estático. Módulos pela barra da home, entrada "Perguntas…" pelo menu lateral de cada um (só
  NF-e e NFC-e são FAQ em HTML; CT-e, CT-e OS, MDF-e e EFD apontam para fora). Índice = autoridade (seção,
  sub-tópico, âncora); a pergunta é localizada na página de respostas pela âncora (`name`/`id`) ou, sem ela, pelo
  `N.`; link = o do índice (`respostas_<romano>/index.html#<âncora>`). Sempre à rede (cache só com
  `--usecache`). 149 perguntas (01/11/2026), 20 testes. Descoberta em `docs/REGISTRO-scrapers.md#mg-faqs`.
- **FAQs, 2ª fonte** (`csm.rs`): a base "SRE - Dúvidas Frequentes" da Base de Conhecimento do mesmo CSM.
  `robots.txt` = `Disallow: /` — coleta por decisão do mantenedor (`docs/auli_pendencias.md` §42), UA do kit.
  A lista vem de um POST ao widget "Knowledge Result", com a sessão anônima (cookie + token `g_ck` da página
  `kb_search`); cada artigo pela page API. Natureza pela categoria (lista fechada): 61 rejeições de DF-e, os
  100 pares P./R. do PED; as 19 orientações da DOLT/SUTRI ficam fora. 161 perguntas (02/11/2026), 20 testes.
- **Consultas** (`auli-scraper-mg consultas`, `consultas.rs`, D-MGCON-1..8): as Consultas de Contribuinte de 2020 em
  diante pelo índice do LegisFácil (`POST legisfacil.fazenda.mg.gov.br/api/legisfacil/find-all`, um ano por vez,
  sempre à rede; 1.195 em 13/12/2026), o arquivo em `www.fazenda.mg.gov.br` (HTML Windows-1252 até 2023, PDF pelo
  `pdftotext` depois). Número e ano pelo nome do arquivo; dois arquivos do mesmo número = o mesmo texto ou erro; a
  reformulação vence, pelo nome do arquivo ou pelo texto. `ementa` = o parágrafo depois dos campos; corpo = do título à
  data da DOLT/SUTRI, mais a lista "DISPOSITIVOS INTERPRETADOS" e as notas "(*)". Incremental pelo `.md`, texto
  extraído em cache. 1.194 consultas (14/12/2026), 10 testes.
  `docs/REGISTRO-scrapers.md#mg-consultas`.
- **Acórdãos do CC/MG** (`auli-scraper-mg acordaos`, `acordaos.rs`, D-CCMG-1..10): a lista pelo Diário Eletrônico
  (calendário + um POST por data, 2020+; 6.884 em 13/12/2026), o índice do Diário guardado em
  `data/mg/raw/acordaos-diario.json` e relido só nas datas novas e nas 5 últimas. Identidade pelo nome do PDF
  (`<número><aa><câmara>.pdf`, 1ª/2ª/3ª/CE). `ementa` = a EMENTA inteira em parágrafos; assunto = o tema em
  maiúsculas; corpo = do "Acórdão:" à "Sala das Sessões" (ou ao fim, sem ela) e o voto vencido; a decisão é o
  "ACORDA a <colegiado>"; o resultado da ementa é parágrafo próprio. 6.879 acórdãos (14/12/2026), 14 testes.
  `docs/REGISTRO-scrapers.md#mg-acordaos`.
- **Trilha das matérias** (`auli-scraper-mg acordaos-materias`, `materias.rs`, D-CCMG-9): a consulta por matéria do
  CC/MG (`…/acordaos/materia/materias.html` → `tit` → `subtit` → `topico`, ~870 páginas) dá a trilha
  `matéria > título > tópico` de cada acórdão (várias, separadas por ` · `). Grava
  `data/mg/raw/acordaos-materias.json` e reescreve a trilha dos `.md` que já existem; o `acordaos` a lê ao criar os
  novos. Guarda: menos acórdãos classificados que na rodada anterior = erro, nada gravado. 4 testes.

### pe — SEFAZ-PE (Pernambuco)

- **SharePoint 2013 on-prem**, server-side. Fase 1 raspa **só o menu global `#menu_servicos`**
  (1 GET) — **D-PE1**.
- **Descrições vazias** (menu-only); fase 2 (corpo das páginas `/Servicos/...`) ficou para depois.
- 35 serviços em 40 ocorrências, 3 públicos (Cidadãos 9 / Empresas 22 / Municípios 9; os mesmos números
  desde ago/2026). Agregada (e-Fisco aparece nos 3 públicos → 3 ocorrências; DAE 10, DAE 20 e GNRE
  Online em 2). Links externos (efisco, gnre, arevirtualws) preservados. 6 testes.
- **D-PE4:** UA `AuliBot` desde 06/11/2026 (o robots.txt libera `*`; na troca, recoleta com snapshot
  idêntico ao do UA de navegador), 1 GET + cache.
- **FAQs** (`auli-scraper-pe faqs`, `faqs.rs`): as páginas "Perguntas e Respostas" do IPVA e do ITCMD — lista
  curada de 2 páginas de publicação (a `_api` e o `listdata.svc` dão 403), corpo no único `div[id$="_RichHtmlField"]`.
  DOM → linhas (tabela de várias células vira uma linha com ` | `; link vira `texto "url"`, relativo absolutizado);
  pergunta = linha cujo número continua a sequência (`N. ` ou `N.M - ` com "?"), resposta até a próxima ou o `<hr>`
  (rodapé do IPVA fora). Link da página, com `#N` onde há `<a name="N">`. Trilha = o tributo. UA AuliBot: o
  `robots.txt` de hoje (Cloudflare) libera `*` com `ai-train=no, use=reference`. Sempre à rede. 59 perguntas
  (06/11/2026), 20 testes. Descoberta em `docs/REGISTRO-scrapers.md#pe-faqs`.
- **Consultas** (`auli-scraper-pe consultas`, `consultas.rs`, D-PECON-1..11): as Resoluções de Consulta da DLO pelo
  PDF consolidado do menu (sempre à rede): os links pelo `kit::pdf::links`, a seção de cada um pelo texto, a trilha
  pelo índice por assunto, lido por faixa (`kit::pdf::texto_em_faixas`). Entram as de mérito (328 de 2022–2026 em
  10/12/2026) e o Despacho DLO nº 001/2024; os não acolhimentos ficam fora. O inteiro teor é o PDF do SEI impresso
  pelo navegador, sem a impressão nem as assinaturas; a escaneada entra pela entrada dela no PDF consolidado. Guarda: um ano que perde links = erro
  (`data/pe/raw/consultas-indice.json`). 328 resoluções (18/12/2026), 12 testes. `docs/REGISTRO-scrapers.md#pe-consultas`.
- **Acórdãos do TATE** (`auli-scraper-pe acordaos`, `acordaos.rs` e `biblioteca.rs`, D-TATE-1..11): as cinco
  bibliotecas de inteiro teor pela view `Forms/AllItems.aspx` (a `_api` dá 403), ordenada por "Modificado"; a lista
  fica em `data/pe/raw/acordaos-bibliotecas.json` e a rodada seguinte lê só as páginas novas. Turmas e Pleno de 2020
  em diante (3.955 em 14/12/2026); identidade (colegiado, número, "-A", ano), a republicação vence. Resumo = a ementa
  com o dispositivo, sem LLM: o "Conteúdo do Acórdão" do e-Fisco (sem o markup que ele imprime) ou o parágrafo do
  DOE; o escaneado e o PDF só com relatório e voto entram pelo Ementário do TATE. 3.938 acórdãos (18/12/2026; 17 fora,
  listados), 20 testes.
  `docs/REGISTRO-scrapers.md#pe-acordaos`.

### ba — SEFAZ-BA (Bahia)

- **ASP clássico server-rendered** (`portal.sefaz.ba.gov.br/scripts/cartadeservicos/`). Padrão PR
  completo: **listagem única + fichas de detalhe** (204 serviços; 206 hrefs, 2 comentados).
- **native-tls (OpenSSL)** — o servidor só oferece ciphers TLS 1.2 CBC, incompatíveis com rustls.
- `canonical()` encoda **espaço literal** (`%20`) em slugs `id=` — sem isso, 2 fichas falhavam.
- **D-BA1..4:** público do `panel-title` da ficha (fallback slugificado); classe do `<small>`;
  ficha que falha degrada (Cidadãos/Geral/vazio) sem derrubar a coleta; guarda de charset (UTF-8 →
  latin-1). 1 público (Cidadãos — o portal não tem split), descrições ricas (~1649). 5 testes.
- **FAQs** (`auli-scraper-ba faqs`, `faqs.rs`, D-BAFAQ-1 A): o "Perguntas e Respostas" do **Plantão Fiscal**, que segue no
  portal antigo (`portal.sefaz.ba.gov.br/default/perguntas_respostas/`, linkado pelas páginas de ICMS, IPVA, ITD e Taxas
  do site novo) — os menus Inspetoria, Legislação e Contencioso por uma lista curada (`PLANTAO`; fora as Finanças
  Públicas, a TEF vazia, o Simples Nacional 404 e a NFC-e 1.1 superada; opção nova no `menu.htm` é aviso) — e três do
  site novo (`www.sefaz.ba.gov.br`, WordPress): o Balcão Virtual (acordeão por aba, âncora pelo `aria-controls`), o
  Cadastro Sincronizado (`kit::linhas`) e o PDF da taxa de incêndio. Páginas do portal (windows-1252): as tabelas de
  layout viram blocos, o negrito por classe CSS e o do número sozinho viram negrito da pergunta, e o `kit::linhas`
  segmenta; a NF-e por seção expansível; no SINTEGRA, os subtítulos "Registro Tipo NN – …" viram grupo. PDFs (`kit::pdf`):
  a pergunta é a linha (recuo até 3) com o número seguinte (salto de 1 é aviso; "13.780/12" não é a 13), romano em caixa
  alta seguido da pergunta esperada abre seção, o mês da criação vai na trilha ("Alíquota (abr/2020)", D-BAFAQ-2) e o
  link leva `#page=N`; nas páginas, o mês do `Last-Modified` só quando posterior à migração de 08/2023 (o ITD). Transporte: `native-tls` no portal (o dos serviços), o R36 como âncora no `www` (o do AC);
  AuliBot (`crate::UA`); 37 GETs. 830 perguntas (07/11/2026), 22 testes. `docs/REGISTRO-scrapers.md#ba-faqs`.
- **Acórdãos do CONSEF** (`auli-scraper-ba acordaos`, `acordaos.rs`, D-CONSEF-1..12): os das Câmaras de Julgamento
  Fiscal de 2020 em diante, em PDF. A listagem `/CONSEF/index.txt` do `mbusca.sefaz.ba.gov.br` (um CSV com todos os
  arquivos, refeito todo dia) vai à rede em toda rodada; cada PDF é pedido uma vez, e o cache guarda o texto
  (`kit::pdf`). A identidade é o título dentro do PDF, conferido com o rodapé das páginas e o nome do arquivo; a
  retificação ("0037-11/24-A") é outro documento. `## resumo` = o resultado do lançamento, o recurso, o julgamento, a
  votação, a ementa e a resolução, sem LLM. A linha da parte e a resolução dizem o papel dela, e os nomes de pessoas e os
  outros dados pessoais saem do texto (`kit::pessoais`). Fora do `all`. A 1ª coleta é de ~5.420 PDFs (~4 h); sem restart
  entre ela e o pack. 79 testes no crate. `docs/REGISTRO-scrapers.md#ba-acordaos`.

### rj — SEFAZ-RJ (Rio de Janeiro)

- **WordPress server-rendered** (`portal2.fazenda.rj.gov.br/nossos-servicos/`), **UMA página**.
- **D-RJ-WAF (02/11/2026):** o portal barra UA de robô (página de "IP bloqueado") e dá aos demais um
  desafio JavaScript. A página vem por um **Chromium headless** (o do Playwright, ou `AULI_CHROME_PATH`),
  depois de um GET simples pelo `ureq` que é o critério para desfazer a exceção: se o portal voltar a servir a
  página, o Chromium nem abre. Rede sempre; cache só com `--usecache`. `docs/auli_pendencias.md` §43.
- **Parser agnóstico de CSS do tema:** menu = maior grupo de âncoras internas sob o mesmo contêiner;
  seção = alvo da âncora (3 formatos cobertos por teste).
- **D-RJ2 — identidade `(link, titulo)`:** o link não é único (CISC 2×, DARJ/ITD compartilham URL);
  mesmo par em várias categorias → um serviço com N ocorrências. `ServicoRaw` direto.
- **D-RJ3:** sem descrições (página não tem corpo). **D-RJ4:** público único "Serviços", classe =
  categoria. **D-RJ5:** guards (mín. 12 categorias / 60 ocorrências), cache pós-guards.
- 91 serviços (14 categorias). **10 testes**.
- **FAQs** (`auli-scraper-rj faqs`, `faqs.rs`, D-RJFAQ-1..6): três páginas de dúvidas frequentes de subsites do
  WordPress multisite em `portal.fazenda.rj.gov.br` — Pagamentos, DECLAN-IPM e Ouvidoria —, pelo mesmo caminho do
  catálogo (`rj::buscar_paginas`: GET simples na 1ª; se vier o bloqueio, um Chromium para as três, 1 s entre elas).
  Easy Accordion (Pagamentos, Ouvidoria): tema = o `h2.wp-block-heading` anterior ao bloco, link `#ea-header-<N>`.
  Acordeão do tema (DECLAN-IPM): seção = o botão do colapso, pergunta = `<h3>` ou parágrafo todo em negrito
  "N.M – …?", link = a página; a seção-pergunta sem `<h3>` (a 19) vira pergunta, o aviso de prazo fica fora.
  110 perguntas (11/12/2026), 12 testes. `docs/REGISTRO-scrapers.md#rj-faqs`.
- **Consultas** (`auli-scraper-rj consultas`, `consultas.rs`, D-RJPAR-1..8): as consultas tributárias de 2020 em
  diante do índice `/consulta-tributaria/consultas-realizadas/` (571 em 11/12/2026, 558 com PDF), o corpo pelo
  `pdftotext` dos PDFs. Mesmo caminho: GET simples no índice e, se vier o bloqueio, um Chromium que entra pelo índice e
  baixa os PDFs por `fetch()` de dentro da página (`pdfs::Aba`). Fora: sem arquivo, `.docx` e o PDF que é só o aviso de
  revisão da ADI 7.476; o PDF sem camada de texto entra com o assunto do índice. Incremental pelo `.md`, com o texto
  extraído em cache. 13 testes. `docs/REGISTRO-scrapers.md#rj-pareceres`.

### ce — SEFAZ-CE (Ceará)

- **SPA pura (Sydle ONE)** — sem HTML server-rendered. A listagem vem da **API JSON `getChildren`
  (POST)** no catálogo `servico-geral` (`portalservicos.sefaz.ce.gov.br/api/1/...`).
- **Auth:** Bearer token **anônimo e público** embutido no shell HTML (`useCookieAuthentication:
  false`); efêmero → o crate o **extrai fresh do shell a cada rodada**.
- **⚠️ Gotcha do `pageSize`:** o servidor entrega MENOS resultados quanto MAIOR o `pageSize`
  (10→382, 100→292, 500→0). Usa **`pageSize=10`** (o do front); paginação termina na **página
  vazia** (não em página curta), e **`hits` não é confiável** (dizia 392 com 382 reais).
- **D-CE2 — identidade `_id`:** o `identifier` (slug) não é único; link canônico
  `…/servico-geral+<identifier>+<_id>`. Descrição **inline** na listagem → sem chamada de detalhe.
- 382 serviços, 1 público ("Serviços", classe "Geral"). Guard mín. 350. 6 testes. `ServicoRaw` direto.
- **FAQs** (`auli-scraper-ce faqs`, `faqs.rs`): os artigos "Principais Dúvidas sobre …" do catálogo irmão
  `conteudo-geral`, pela mesma API — `getChildren` (o `build_body`/`fetch_page` dos serviços, com raiz e `path`) lista
  428 conteúdos, o nome seleciona os de FAQ (`d[úu]vidas|pergunta|faq`, 96) e o **`getItem`** (o único método de
  leitura liberado ao anônimo) traz o `contentMarkdown`. Um bloco `section-wrapper` por pergunta, em dois templates:
  2026 (pergunta em `<h2>`, resposta HTML com entidades) e 2024 (pergunta na linha `## `, resposta markdown — a
  quebra de linha do fonte é quebra; no HTML, espaço). A resposta começa depois da linha da tag `<sy-collapse>` (o
  `ref="(r) => …"` do template de 2024 tem `>` no atributo). `url` = artigo + `#section-<slug>` (sem a âncora, 59
  perguntas repetidas no mesmo artigo com outra resposta dariam o mesmo `.md`). Cópias (a menos de espaços) ficam
  no artigo de menor `_id`. Artigos `HTML`/sem seções ficam fora com log (3). AuliBot (os serviços seguem com o UA
  de navegador). 2.706 perguntas de 93 artigos (3.179 lidas, 473 cópias, 03/11/2026), 14 testes. Descoberta em
  `docs/REGISTRO-scrapers.md#ce-faqs`.
- POC de discovery em `~/Desktop/poc-ce/` (fora do repo).

### ms — SEFAZ-MS (Mato Grosso do Sul)

- **WordPress server-rendered** (catálogo próprio `sefaz.ms.gov.br/servicos/`, tema `new-ms`) — o
  Portal Único `ms.gov.br` (SPA) é só o destino dos links canônicos (id numérico embutido no slug)
  e a fonte futura de descrições (Fase 2). Sem headless, sem API.
- **Grade descoberta DA PÁGINA** (nada hardcoded): filtros `?usuario=<perfil>` (5 públicos) e
  `?categoria=<slug>` (19 classes), coletados por âncora na listagem "Todos". `pp` alto (`load
  more` cumulativo) traz o catálogo inteiro em 1 GET por filtro (~26 GETs no total).
- **D-MS3 — ocorrências = P(s) × C(s):** perfis e categorias são taxonomias **independentes**; um
  serviço tem um conjunto de perfis e um de categorias, e as `ocorrencias` são o produto. Fallback
  "Geral" para órfãos (0 hoje).
- **D-MS5 — invariante sem contador:** o "Mostrando X de N" do portal é **JS-only** (não existe no
  HTML). O guard é cruzado — `união(filtros) ⊆ Todos` (link de filtro fora do "Todos" = capado) +
  cap-detect por `pp` + piso 240. `N` = âncoras distintas do "Todos" (dinâmico).
- **D-MS2 — identidade `link`** (único por construção). **D-MS4 — v1 sem descrição** (a listagem é
  título+link). **D-MS6 — rótulos fiéis** (inclui o slug-typo `comunicacao-e-transparencia`).
- 282 serviços (647 ocorrências, 02/11/2026), 5 públicos. 7 testes. `ServicoRaw` direto.
- **FAQs** (`auli-scraper-ms faqs`, `faqs.rs`): a FAQ do Fale Conosco MS (`www.faleconosco.ms.gov.br/faq`),
  outro host — AngularJS sobre uma API REST pública (POST `recursos/faq/<ação>`, corpo `[{key, value}]`).
  Assuntos (com a contagem `qtdeFaq`, a guarda) → subtemas → perguntas; a lista traz só a prévia da resposta, a
  inteira é `getrespostafaq` por pergunta (1.656 POSTs, ~30 min). Link = subtema + `?idFaq=`; HTML do Word → texto
  pelo parser. Sempre à rede. 1.200 perguntas (02/11/2026), 9 testes. Descoberta em
  `docs/REGISTRO-scrapers.md#ms-faqs`.
- **Acórdãos do TAT** (`auli-scraper-ms acordaos`, `acordaos.rs`, D-TATMS-1..12): a "Pesquisa de Acórdãos"
  (`www.sefaz.ms.gov.br/pesquisa-de-acordaos/`), o mesmo WordPress dos serviços. O menu dá o `post_id` de cada ano, e a
  página do ano traz o texto de todos os acórdãos dele, como saíram no DOE; todas vão à rede em toda rodada (9
  pedidos com o PDF das súmulas). Identidade = (número, ano) do cabeçalho "ACÓRDÃO n. 001/2026 –" (o "n." às vezes
  falta); título `Acórdão TAT/MS nº 1/2026`. O resultado sai da manchete ("EXIGÊNCIA FISCAL PROCEDENTE"), por extenso
  e com o escopo, nunca do "provido"; sem ele, a decisão. As 17 súmulas vigentes vêm da Resolução/TAT/MS nº 8/2022
  (`kit::pdf`). O cabeçalho diz o papel das partes e o município, sem o nome, a inscrição e os advogados
  (`kit::pessoais`). Guardas: tudo o que não é reconhecido vai para uma lista, e com a lista cheia nada é gravado. 44
  testes no crate. `docs/REGISTRO-scrapers.md#ms-acordaos`.

### mt — SEFAZ-MT (Mato Grosso)

- **SPA React (X-Via Portal**, o front do X-Road de MT) — sem HTML server-rendered. A listagem por
  órgão vem da API pública **`POST /v1/search/department`** com corpo `{groups:["CATALOG"],
  departmentSlug:"secretaria-de-estado-de-fazenda"}` → **array JSON** de serviços.
- **D-MT3 — anônimo:** sem token, sem Keycloak. O `#error=login_required` no fragment da URL é
  ruído do silent-SSO (`prompt=none`) do shell; o catálogo em si é público (curl reproduz).
- **Listagem rica, sem detalhe:** cada item traz `title`, `description` (inline, ~168 chars médios),
  `category`+`categorySlug` e `targets` — nenhuma chamada de detalhe.
- **D-MT4 — Cenário B:** públicos = `targets` (Cidadão, Empresa); `classe` = `category` (uma por
  serviço); `ocorrencias` = targets × category. Fallback "Geral" para órfãos (0 hoje).
- **D-MT2 — identidade `slug`**; link canônico `…/app/catalog/<categorySlug>/<slug>`.
- **D-MT5 — invariante:** a API dá o próprio total em `resultTotal` → guard duro `únicos ==
  resultTotal` + piso 15. Sem paginação (1 POST traz o catálogo do órgão inteiro).
- 27 serviços (42 ocorrências), 2 públicos. 8 testes. `ServicoRaw` direto. Escopo = só o órgão
  SEFAZ (a Carta PDF ~85 é fonte GPAS divergente — só cross-check, D-MT1).
- **FAQs** (`auli-scraper-mt faqs`, `faqs.rs`), três fontes, cada uma um ramo da árvore:
  - a FAQ do programa Nota MT (`www.sefaz.mt.gov.br/notamt/duvida`): Angular sobre uma API REST pública,
    `GET notamt/api/duvidas`, uma chamada com tudo. Grupos pelo número do prefixo, perguntas pela ordem do portal;
    link único (a página), daí a guarda de pergunta repetida; trilha `Nota MT | <GRUPO>`;
  - as páginas "Perguntas frequentes" das áreas de serviço do site da SEFAZ (`www5`, Liferay; `faqs/site.rs`):
    "Todos os Serviços" → o menu de cada área → a página, lida com o `kit::linhas`; 30 s entre as chamadas
    (`Crawl-delay`), ~15 minutos; trilha `SEFAZ-MT | <área>`;
  - as perguntas da SEFAZ na FAQ do Portal MT (X-Via; `faqs/portal.rs`): o id do órgão pelo `GET`, as perguntas
    pelo `POST /v1/faq`; link da própria pergunta; trilha `Portal MT | <categoria>`.

  Sempre à rede. 194 perguntas (07/11/2026: 135 + 48 + 11), 40 testes. Descoberta em
  `docs/REGISTRO-scrapers.md#mt-faqs`.
- **Consultas** (`auli-scraper-mt consultas`, `consultas.rs`, D-MTCON-1..10): as respostas às consultas tributárias
  pela base Domino pública `respostaconsulta.nsf` (`app1.sefaz.mt.gov.br`): a view `ConsultaData` em XML, inteira e
  sempre à rede (7 requisições), e uma página HTML em Windows-1252 por consulta. **A view por interessado, que traz o
  nome e o CNPJ do consulente, não é lida** (D-MTCON-2). Números de 2020 em diante (1.529 na lista de 21/12/2026).
  Identidade (área, número, sufixo, ano); inédita pelo UNID do link. Trilha = os assuntos da view; ementa = a da tabela
  do começo do texto. Guardas: a view confere as próprias contagens, e um ano que perde páginas = erro
  (`data/mt/raw/consultas-indice.json`). 15 testes. `docs/REGISTRO-scrapers.md#mt-consultas`.
- **Ementas do CC/MT** (`auli-scraper-mt acordaos`, `acordaos.rs`, D-CCMT-1..9): a "Consulta de ementas" da Plenária
  Virtual (`conecta.sefaz.mt.gov.br`, ServiceNow), pela sessão anônima do `csm.rs` do MG: o GET da página dá o cookie
  e o token `g_ck`, e um POST por página dá 10 ementas (13 POSTs, 126 ementas em 23/12/2026, desde 04/12/2025). O
  site publica só a ementa: o corpo começa pelo aviso. Identidade = o processo; o resultado, que fala do lançamento,
  vai por extenso; o link é o arquivo no Drive na forma `/file/d/<id>/view`, sem ler o arquivo. Guardas: a paginação
  que não fecha, o processo repetido, o resultado desconhecido e a ementa vazia. 10 testes.
  `docs/REGISTRO-scrapers.md#mt-acordaos`.

### go — SEFAZ-GO (Goiás / Secretaria de Estado da Economia)

- **SPA Angular (Portal Expresso)** — sem HTML server-rendered. A listagem por órgão vem da API
  WSO2 **`GET /expresso/2.0.0/servicosOrgaos/20`** (órgão Economia = id 20); `/orgaos`
  (`qtdeServicosPublicados` = invariante) e `/categorias` (id→nome da classe) completam. Descrição
  (`infoServico`) é HTML inline — limpa via html5ever (as entidades `&ccedil;`/`&atilde;`/… ficam
  fora da tabela do `kit::decode_entities`).
- **D-GO3 — auth client_credentials ANÔNIMO:** `POST sso.go.gov.br/oauth2/token` (Basic com as
  credenciais **públicas** do bundle Angular — não são segredo) → Bearer efêmero. Sem login.
- **⚠️ D-GO-WAF — WAF por fingerprint TLS (JA3):** `api.go.gov.br` só aceita o ClientHello do
  curl/browser; o `ureq` (rustls **e** native-tls) recebe "Acesso Negado" (medido no spike: diferem
  nas extensões — falta ALPN, sobra session_ticket; o `TlsConfig` do ureq 3 não expõe ALPN/cipher).
  Por isso os GETs de catálogo usam **`kit::http::get_via_curl`** (subprocess curl — dependência de
  runtime). O **token** sai pelo `ureq` normal (o host de SSO não tem o WAF).
- **D-GO2** id=`go`, name/orgao=`SEFAZ-GO` (a SEFAZ virou Secretaria da Economia; o `go.txt` carrega
  a ponte). **D-GO4** Cenário A (público único "Serviços"); `classe` = categoria. **D-GO5** slug cru
  (braille `⠳` incluído). Identidade = `idServico`.
- 103 serviços (132 ocorrências, 02/11/2026), 1 público. 8 testes. `ServicoRaw` direto.
- **FAQs** (`auli-scraper-go faqs`, `faqs.rs`): o SharePoint "Orientação Tributária"
  (`orientacaotributaria.sefaz.go.gov.br`), outro host, sem o WAF do `api.go.gov.br` — `ureq` normal. A lista
  "Perguntas Frequentes" num GET da `_api` anônima; o caminho da categoria (a REST só dá o nome do termo) vem do
  formulário público do item (`DispForm.aspx`), um por termo (115). Link = o formulário de cada item; trilha
  `Orientação Tributária (até <ano>) | <tema> | <termo>` (a FAQ está parada desde 2022); HTML do editor
  SharePoint → texto como no SP. Sempre à rede. 1.298 perguntas (02/11/2026), 15 testes. Descoberta em
  `docs/REGISTRO-scrapers.md#go-faqs`.
- **Consultas** (`auli-scraper-go consultas`, `consultas.rs`, D-GOCON-1..9): os pareceres da GEOT pela árvore por
  assunto (`appasp.economia.go.gov.br/pareceres/`), uma página em ISO-8859-1, inteira e sempre à rede, e um `.docx`
  por parecer, lido pelo `kit::docx` (zip + XML, sem LibreOffice). Números de 2020 em diante (695 em 23/12/2026).
  Identidade (número, ano) do texto, não do nome do arquivo (5 nomes errados e 2 cópias na 1ª coleta: 693
  documentos); o mesmo parecer em vários assuntos é um documento só. Trilha = os assuntos da árvore; ementa = a linha "Assunto:"; o CPF e o CNPJ viram `[CPF 1]` e
  `[CNPJ 1]`, menos o número de 14 algarismos sem barra e sem "CNPJ" na linha, que pode ser código de produto. O texto lido fica
  em `cache/consultas/` (mudar o `kit::docx` pede apagar o cache). Descoberta em
  `docs/REGISTRO-scrapers.md#go-consultas`.
- **Acórdãos do CAT** (`auli-scraper-go acordaos`, `acordaos.rs`, D-CATGO-1..12): a busca de decisões do Conselho
  Administrativo Tributário (`www.sefaz.go.gov.br/CAT/Processos/consultarProcesso/`, ASP em Windows-1252, por GET e sem
  sessão): a lista por mês do julgamento, de 2020 em diante, inteira e sempre à rede (~370 páginas, ~15 min, e o dobro
  na 1ª coleta: o mês em que o site repete uma linha é lido de novo), e uma ficha por processo com acórdão ainda sem
  `.md`. Identidade (número, ano); título `Acórdão CAT/GO nº 12/2026`. O resultado sai da decisão ("considerou
  procedente o auto de infração"), por extenso ("cobrança mantida", "cobrança extinta" na remissão e na decadência),
  fora dos votos vencidos; sem ele, ou com dois diferentes, a decisão. As partes e o advogado não são gravados: fica "o
  contribuinte", e o nome de pessoa no texto vira "[NOME OMITIDO]" (`kit::pessoais`). As 14 súmulas vigentes vêm de
  `goias.gov.br/economia/sumulas/`. O voto (`.doc`) não entra. 2 s entre os pedidos; as páginas ficam em
  `cache/acordaos/`, e a rodada interrompida continua de lá. 9.858 acórdãos e as 14 súmulas (26/12/2026), 22 testes.
  `docs/REGISTRO-scrapers.md#go-acordaos`.

### pi — SEFAZ-PI (Piauí)

- **SPA Sydle ONE (molde CE)** — sem HTML server-rendered. A classe de conteúdo `5cd32901…` guarda o
  CMS inteiro (~8421 docs: notícias, legislação, páginas); os serviços do cidadão são o catálogo
  **"Carta de Serviços"** (`parent._id = 69381cec…`). Listagem = **`GET _search`** (ElasticSearch, o
  corpo ES vai url-encoded em `?_body=`) → `{hits:{total,hits[]}}`. Cada item traz `name`,
  `description` (texto plano) e `friendlyUrl`; sem chamada de detalhe.
- **Auth:** Bearer **anônimo** embutido no shell (`useCookieAuthentication:false`), efêmero →
  re-extraído do shell a cada rodada (idêntico ao CE). Sem token, `_search` = 403.
- **⚠️ Gotcha de transporte — o edge Azion reseta TODO POST** do nosso cliente (curl/ureq/Chromium:
  h2 `PROTOCOL_ERROR`, h1.1 `eof`). Mas `_search` é **GET** e GET passa — então o scraper só usa GET
  (ureq h1.1, sem browser-headers). Não precisou do `get_via_curl` (o GET do ureq não é bloqueado).
- **Cenário A** (como CE/RJ): os serviços têm `tags`/`classification`, mas essas classes **não
  autorizam `_search` anônimo (403)** e o `getTags` é POST (bloqueado) — facetas irresolúveis sem
  login. Público único "Serviços", classe "Geral". Identidade = `_id`; link = `…/<friendlyUrl>`
  (rota SPA `/:pathWithId`; sem `friendlyUrl` → `…/<_id>`). Órgão "SEFAZ-PI".
- 29 serviços (Carta de Serviços). 10 testes. `ServicoRaw` direto.
- **FAQs** (`auli-scraper-pi faqs`, `faqs.rs`, D-SYDFAQ-2, -5, -8): a árvore de temas "Perguntas Frequentes" do portal
  está vazia; a FAQ é a seção "Perguntas Frequentes" das **8 páginas de Documentos Eletrônicos** (os artigos ligados à
  pasta `69d6979d…` — `linkedParents` é `nested`) e o **PDF "Perguntas Frequentes EFD ICMS IPI"** do repositório de
  documentos. Páginas: pergunta = linha em negrito terminada em "?" (`kit::linhas`), depois de dois reparos — o link
  para o `portal-h` (homologação) vira destaque e o texto-modelo "Título da sanfona" do Elementor sai. PDF: a pasta
  "4. Perguntas Frequentes" pelo `obterPastaComItens` (GET anônimo; exatamente um PDF), o texto pelo `kit::pdf`
  (`pdftotext -layout`, poppler como processo; o cache guarda o texto), as perguntas pelo sumário (numeração contínua; cada
  entrada no corpo), trilha "… Versão 1.0 (Novembro de 2021) | Capítulo", link = o PDF com `#page=N`. Aviso quando as
  pastas de FAQ vazias ganham artigo. AuliBot (`crate::UA`). 5 GETs. 134 perguntas (99 + 35, 07/11/2026), 19 testes. `docs/REGISTRO-scrapers.md#pi-faqs`.
- **Acórdãos do TARF/PI e pareceres da UNATRI** (`auli-scraper-pi acordaos`, `auli-scraper-pi consultas`; `acordaos.rs`,
  `consultas.rs` e a `busca.rs` em comum; D-TARFPI-1..12, D-PICON-1..8): os dois vêm da busca do Portal da Legislação
  (`/vivisimo/cgi-bin/query-meta`), um GET por janela de 4 meses, com até 200 resultados por página (a janela que não
  mostra tudo é partida por meses; a soma tem de bater com o total do período). Cada resultado traz título, data, ementa
  e o PDF, lido pelo `pdftotext -layout` do kit; o cache guarda o texto, pelo número da pasta. Os acórdãos têm
  `## resumo` montado na coleta; o dos pareceres é a sinopse do `auli-collections pi sinopse`. As partes viram o papel
  ("o contribuinte"), e o nome de pessoa no texto, "[NOME OMITIDO]" (`kit::pessoais`). Fora do `all`. 2.148 acórdãos e
  82 pareceres (26/12/2026), 55 testes. `docs/REGISTRO-scrapers.md#pi-acordaos`.

### am — SEFAZ-AM (Amazonas)

- **Next.js App Router (RSC), NÃO Pages Router** — sem `__NEXT_DATA__` nem `/_next/data/{buildId}`
  (buildId irrelevante). A listagem inteira vem **server-rendered no flight RSC**, obtido com o header
  **`RSC: 1`** na própria URL (`text/x-component`). No flight, o componente `$L8` traz `{"items":[…]}`
  = a **árvore pura em JSON** categoria → (subcategoria) → serviço; extraída pela âncora única
  `{"items":[` + balanceamento de colchetes. **Zero XHR:** o conteúdo do detalhe (accordions) é todo
  server-rendered — verificado expandindo no Chrome (não dispara rede). Coleta = `ureq` GET, sem navegador.
- **Público via 3 rotas de perfil** (`/portfolio-servicos/{pessoa-fisica,pessoa-juridica,orgaos-publicos}`):
  `ocorrencias` = {público × classe} por pertencimento; públicos **se sobrepõem** (um serviço pode ser
  PF+PJ). **classe** = categoria de topo da árvore (19). `agendaveis` NÃO é público (a rota devolve tudo)
  — atributo, ignorado como faceta. Identidade = `id`; `link` absolutiza relativos e tira `?profile=`.
  **Escopo: só a listagem** (resumo curto); o conteúdo rico do detalhe ficou de fora por decisão.
- 278 serviços, 423 ocorrências, 3 públicos (PF 147 / PJ 210 / Órgãos 66). 9 testes. `ServicoRaw` direto.
  Links: 239 detalhe / 34 externo / 4 submenu / 1 interno. Detalhes de descoberta em `docs/REGISTRO-scrapers.md#am`.
- 02/11/2026: 283 serviços. O 3223, na listagem mas em nenhuma rota de perfil, entra com PF e PJ por decisão do
  mantenedor (`PUBLICO_SEM_ROTA`; `docs/auli_scraper_pendências.md` §17); outro serviço sem rota é pulado, com aviso.
- **FAQs** (`auli-scraper-am faqs`, `faqs.rs`): a seção "Perguntas Frequentes" do detalhe de cada página da árvore
  (serviços e categorias com página), no flight RSC do detalhe — o campo `perguntasRespostasHtml` é inline ou uma
  referência `$x` a um bloco de texto do mesmo flight (lido em bytes, de linha em linha: os blocos vêm colados).
  Portão = `visibleSections`. HTML de editor livre → linhas (o conversor do kit, `kit::html`); pergunta = linha numerada
  (`1)`/`1.`/`1 -`, não `2.1)`) quando ≥ 50 % delas têm "?", senão a linha com "?"; sem nenhuma, 1 FAQ pela página.
  Cópias idênticas entre páginas ficam na de menor id. Escopo = a árvore do `servicos` (o Portal do Servidor
  Fazendário do mesmo flight fica fora). AuliBot. 176 perguntas de 47 páginas (306 lidas, 109 cópias, 02/11/2026),
  20 testes. Descoberta em `docs/REGISTRO-scrapers.md#am-faqs`.
- **Acórdãos do CRF** (`auli-scraper-am acordaos`, `acordaos.rs`, D-CRFAM-1..12): a Consulta de Decisões do Conselho de
  Recursos Fiscais (`sistemas.sefaz.am.gov.br/crf`), uma lista em JSON por `POST` (9 páginas de 100, sempre da rede,
  porque o acórdão entra nela semanas ou meses depois da sessão) e um PDF por acórdão ainda sem `.md`. Identidade
  (órgão, número, ano), conferida com o PDF; título `Acórdão CRF/AM 1ª Câmara nº 68/2026`. O texto sai do
  `pdftotext -bbox-layout`, pela posição das palavras: o PDF parte as que têm C ("REC URSO"), e a assinatura digital
  está na vertical, na margem. O resultado é o que a decisão diz da ação fiscal ou da restituição; se a ementa diz
  outro, o resumo repete a decisão. As partes viram "o contribuinte", e o nome de pessoa no texto, "[NOME OMITIDO]"
  (`kit::pessoais`). O PDF em imagem (35 dos 882) entra com a ementa da lista. 1 s entre os pedidos; o XHTML fica em
  `cache/acordaos/`, e a rodada interrompida continua de lá. 882 acórdãos (26/12/2026), 34 testes.
  `docs/REGISTRO-scrapers.md#am-acordaos`.

### pa — SEFA-PA (Pará)

- **Catálogo `pis` do WordPress do site novo** (`pis.rs`, D-PASERV-1 = C): `GET /wp-json/wp/v2/pis?per_page=100&page=N`
  e `/pis-categories`, anônimos, com `_envelope` (os cabeçalhos no corpo: a guarda do `X-WP-Total` vale com o cache).
  154 páginas: saem as **15 páginas-índice** que o próprio site lista no bundle (`INDICES`), e as **cópias** (um post por
  tema) viram um serviço — o texto da alterada por último, os temas de todas; chave = título só com letras e números.
  `descricao` = `content` + cada bloco ACF com texto ("Título:" + texto) + "Acessar o serviço: `service_link`", pelo
  `kit::html` com a base `https://www.sefa.pa.gov.br`; a quebra do fonte só conta no campo sem tag de bloco. `classe` =
  cada tema (sem "Home"; sem tema → "Geral"); `link` = `…/internal/services/<id em letras>` (`a`=0…`j`=9).
- **Os 3 que só o paradigital tem** (`pa.rs`, `SO_PARADIGITAL`): `GET /servico/{1034,1115,1116}` da API Prodepa
  (`para-digital.sistemas.pa.gov.br/para-digital-service/portal`); descrição = finalidade + "Como proceder" +
  "Requisitos" + "Acesso", link = `…/servico/{id}` do paradigital, classe IPVA. Se aparecerem no `pis`, fica o do `pis`.
- **Público único "Serviços"** (D-PASERV-2, slug `servicos-gerais`): o `pis` não diz para quem é o serviço. Órgão "SEFA-PA".
- UA AuliBot (`crate::UA`) + **≥1s** entre GETs (D-PA-ROBOTS, D-PASERV-4); sempre à rede, cache só com `--usecache`,
  gravado depois das guardas. 6 GETs. Guardas: `X-WP-Total`, página-índice ausente, tema desconhecido, descrição
  vazia, piso de 110.
- 130 serviços, 141 ocorrências (07/11/2026). 17 testes. `ServicoRaw` direto. `docs/REGISTRO-scrapers.md#pa-servicos-pis`.
  O paradigital cobre **63 órgãos** com o mesmo contrato → oportunidade de scraper genérico (D-PA-ACERVO).
- **FAQs** (`auli-scraper-pa faqs`, `faqs.rs`): do **site antigo** da SEFA (`antigo.sefa.pa.gov.br`, Joomla, para onde o
  menu "Orientações" do site novo aponta) — o Joomla não foi extinto, mudou de host. Lista curada de 11 páginas de
  perguntas e respostas (o índice do Manual de Atendimento é uma lista de links, a maioria PDF); corpo em
  `div.w3-card-12.internas`, segmentação do kit (`kit::linhas`), resposta pelo conversor do kit; trilha = a página.
  11 GETs. 154 perguntas (07/11/2026), 9 testes. `docs/REGISTRO-scrapers.md#pa-faqs`.

### es — SEFAZ-ES (Espírito Santo)

- **portal.es.gov.br = SPA React sobre X-Via (MESMO stack do MT).** O `conectacidadao`/`guiadeservicos`
  do enunciado migraram/morreram (307 → portal.es.gov.br). Listagem por órgão = **`POST /v1/search`**
  `{query:"", groups:["CATALOG"], departmentSlug, from, size}` → **array JSON anônimo**. SEFAZ =
  `departmentSlug "secretaria-de-estado-da-fazenda"` (achado via `GET /v1/department`).
- Cada item traz o conteúdo COMPLETO inline (sem chamada de detalhe): `title`, `description` (resumo),
  **`serviceLetterContent`** (a carta, **HTML** → `html_to_text` com html5ever), `category` (classe),
  `targets` (público). `descricao` = resumo + carta. **público via `targets` NORMALIZADOS** (o dado
  publicado traz `cidadao` E `Cidadão` — colapsam num só; Cidadão/Empresa, sobrepostos). `classe` =
  `category` (5). Identidade = `slug`; `link` = `…/servico/{slug}`.
- **Invariante `únicos == resultTotal`** (a API dá o próprio total, lição MT). UA institucional
  **AuliBot** + ≥1s (D-PA-ROBOTS, ES = 2º caso). O X-Via tem 48 órgãos sob a mesma API → D-PA-ACERVO
  ganha 2º caso.
- 45 serviços, 60 ocorrências, 2 públicos (Cidadão 43 / Empresa 17). 8 testes. `ServicoRaw` direto.
  Detalhes de descoberta em `docs/REGISTRO-scrapers.md#es`.
- **FAQs** (`auli-scraper-es faqs`, `faqs.rs`): outro portal, o **Receita Orienta** (`s1-internet.sefaz.es.gov.br`,
  ASP.NET, HTML servido pronto). A navegação é a fonte: a barra de menu da categoria ICMS (a semente) lista as 6
  categorias → cada categoria lista os assuntos → cada assunto é uma página com o acordeão inteiro (`heading{ID}_faq`
  direto no assunto; `heading{SID}_sa` → `heading{ID}_saf` no subassunto; resposta no `.card-body.user-content`,
  anexo no `.card-footer`). A busca `BuscaV2` fica fora: devolve também o que o portal despublicou. Resposta pelo
  conversor do kit (`kit::html`); trilha `Categoria | Assunto [| Subassunto]` (a categoria some quando tem um assunto só, de
  mesmo nome); link = página + `#heading{ID}_…`. `ureq`/rustls, UA AuliBot, 52 GETs com 1 s. 1.003 perguntas
  (07/11/2026), 20 testes. `docs/REGISTRO-scrapers.md#es-faqs`.
- **Acórdãos do CERF** (`auli-scraper-es acordaos`, `acordaos.rs`, D-CERF-1..10): a "Consulta On-line aos Acórdãos"
  (`www3.sefaz.es.gov.br/cerf/`). A árvore inteira vem num JSON (`/cerf/api/menu`, sempre da rede) e cada acórdão é um
  HTML do Word em Windows-1252, no endereço que o `menu.js` monta com o caminho inteiro codificado (`%2F` nas barras;
  com a barra normal, 404); o HTML fica em cache por endereço. Pastas de 2020 em diante, sem as cópias de 2021 dentro
  de 2020 e as erratas avulsas, e as 5 súmulas. Identidade = (ano, órgão, tipo no Pleno, número) da linha "Publica
  Acórdão nº NNN/AAAA, da <órgão>", porque a pasta, o nome e o rótulo erram; título `Acórdão CERF 2ª Câmara nº
  288/2026`. O resultado sai da "ação fiscal procedente / improcedente / parcialmente procedente", por extenso
  ("cobrança mantida"), nunca do "provido". As linhas das partes dizem o papel, sem o nome e sem o advogado
  (`kit::pessoais`). Guardas: tudo o que não é reconhecido vai para uma lista, e com a lista cheia nada é gravado. 76
  testes no crate. `docs/REGISTRO-scrapers.md#es-acordaos`.
- **Consultas** (`auli-scraper-es consultas`, `consultas.rs`, D-ESCON-1..12): os pareceres da GETRI pela página
  "Pareceres Tributários" (`s1-internet.sefaz.es.gov.br`, o servidor das FAQs): lista paginada por `POST` (25 por
  página, inteira e sempre à rede, até passar de 2020; 16 pedidos) e um PDF por parecer, lido pelo `kit::pdf`. Números
  de 2020 em diante (380 na lista de 26/12/2026: 376 documentos e 4 de fora, com o motivo em toda rodada, baixados de
  novo a cada uma). Identidade (número, ano) do texto, conferida com a lista. Trilha = `Parecer Consultivo` ou
  `Parecer Informativo` (vazia em 14); ementa = a do PDF; corpo = do relatório até a data, mais a frase do despacho que cancela
  outro parecer ou a ressalva que troca uma resposta. O nome, a inscrição estadual e o e-mail da empresa que
  consultou viram "(...)", e o CNPJ, `[CNPJ 1]`; o nome de pessoa, "[NOME OMITIDO]" (`kit::pessoais`, a regra do DF). O texto lido fica em
  `cache/consultas/`. O `.md` cujo link sai da lista é avisado; a lista fora de ordem para a rodada. 29 testes.
  Descoberta em `docs/REGISTRO-scrapers.md#es-consultas`.

### ro — SEFIN-RO (Rondônia)

- **Agência Virtual = SPA Sydle ONE, geração "conecta-360" (MESMO contrato do PI, NÃO do CE).** Shell em
  `agenciavirtual.sefin.ro.gov.br` (Bearer anônimo embutido → re-extrair a cada rodada), API em
  `sydleone.sefin.ro.gov.br` (tenant por **host**, sem header de conta como o CE). Listagem = **`GET
  _search`** (ES, `?_body=` url-encoded) na classe de conteúdo `5cd32901…` (compartilhada com o PI),
  filtrando o catálogo **"Serviços"** (`parent._id 662c1875…`). O CE (geração antiga) usa `getChildren`
  → dá 400 no RO; a prova está em `docs/REGISTRO-scrapers.md#ro`.
- **Cenário A** (como CE/PI): `tags` null e `classification` 403 anon → público único "Serviços", classe
  "Geral". Identidade = `_id`; `link` = `…/catalogo-servicos+{identifier}+{_id}`. **Escopo = só "Serviços"**
  (194); "Temas" (42) e "Conteúdos" (28) são informativos, fora. Invariante `únicos == total ES`.
- UA institucional **AuliBot** (D-PA-ROBOTS preventivo). Há `contentHtml` inline p/ uma v2 rica (como o AM).
- 194 serviços, 1 público. 8 testes. `ServicoRaw` direto. **RO + PI = mesma geração Sydle → oportunidade
  de scraper parametrizável** (não o CE); ver D-XX em `docs/auli_pendencias.md` §16.
- **FAQs** (`auli-scraper-ro faqs`, `faqs.rs`, D-SYDFAQ-1, -3, -4): não há página de FAQ — são as **seções-pergunta
  das fichas** (título terminado em "?", fora as 6 seções do modelo da ficha), no molde das FAQs do CE (`kit::sydle`),
  e as perguntas de dentro das seções "… Perguntas e respostas" (rótulos "Pergunta:"/"Resposta:" ou `kit::linhas`).
  Um `_search` traz os artigos inteiros e os catálogos (21 MB: `limite_bytes`); link = `…/<catálogo>+<identifier>+
  <_id>#section-<slug>`; cópias entre fichas irmãs ficam na de menor `_id`. AuliBot. 2 GETs. 211 perguntas de 46 fichas
  (07/11/2026), 14 testes. `docs/REGISTRO-scrapers.md#ro-faqs`.
- **Acórdãos do TATE** (`auli-scraper-ro acordaos`, `acordaos.rs`, D-TATERO-1..12): de 2020 a 2023, a folha de cada
  acórdão nos 4 arquivos anuais da página "Consultar Ementas" (Word até 2021, PDF depois); de 2024 em diante, o PDF de
  cada caso, pelos links dos posts do WordPress (`tate.sefin.ro.gov.br/wp-json/wp/v2`). Os PDFs das Câmaras de 2023 dão
  o relatório e o voto quando têm texto. Os nomes das partes não são gravados (o papel no lugar), e o de pessoa e a
  placa no meio do texto viram "[NOME OMITIDO]" e "[PLACA OMITIDA]" (`kit::pessoais`); o e-mail e o telefone saem
  também. Identidade (órgão, número, ano) como a folha os escreve, com o processo no título quando o número se repete. O
  resultado sai da decisão ("mantendo … PROCEDENTE", "de procedente para IMPROCEDENTE"), nunca do "provido". O PDF
  escaneado de 2024 em diante entra com a ementa curta da lista. Mais as 7 súmulas e os 10 enunciados. 4.121 acórdãos
  (115 deles escaneados; 26/12/2026), 51 testes. Na 1ª vez, ~1.625 pedidos (~50 min, ~1 GB); depois, 4 e os PDFs novos.
  1 s entre os pedidos; o texto fica em `cache/acordaos/`, e a rodada interrompida continua de lá.
  `docs/REGISTRO-scrapers.md#ro-acordaos`.
- **Pareceres da GETRI** (`auli-scraper-ro consultas`, `consultas.rs`, D-ROCON-1..9): a API JSON da busca de legislação
  (`legislacao.sefin.ro.gov.br`), 1 pedido da lista e 1 por parecer novo. Os PDFs do portal antigo não são usados nem
  linkados, porque mostram os nomes que a API esconde. O resumo é a sinopse do `auli-collections ro sinopse`. 19
  pareceres (26/12/2026), 8 testes. `docs/REGISTRO-scrapers.md#ro-consultas`.

### to — SEFAZ-TO (Tocantins)

- **Carta de Serviços em `servicos.to.gov.br` — ASP.NET WebForms / IIS (HTML server-rendered)**, molde
  HTML-scraping (como BA/RJ), NÃO SPA/JSON. SEFAZ = órgão **`cod_empresa=37`**. **Listagem (1 GET):**
  `listar_servico.aspx?cod_empresa=37` → 45 serviços (identidade = `cod_assunto_documento_tipo`).
  **Detalhe (1 GET/serviço):** `servico_detalhado.aspx?cod=…` — conteúdo rico (padrão gov.br Carta) em
  spans com id ASP.NET estável (`ctl00_…_lbl*`), parseados por id via `scraper` (html5ever decodifica
  as entidades). Robusto contra os accordions aninhados.
- **Cenário B:** `descricao` = Conceituação + Como solicitar + Documentos + Custos + Prazo (seções
  não-vazias, ~1,1 KB mediana). **público** = `lblTipoRelacionamento` (vocabulário fixo concatenado —
  Cidadão/Empresa/Órgão Público/Servidor; parse longest-first p/ não quebrar "Órgão Público"). **classe**
  = `lblTxtServicoGrupo`. `link` = a própria página de detalhe. UA institucional AuliBot + cortesia 500ms
  (D-PA-ROBOTS, 3º caso).
- 45 serviços, 79 ocorrências, 4 públicos (Cidadão 35 / Empresa 38 / Órgão Público 5 / Servidor 1),
  2 classes. 8 testes. `ServicoRaw` direto. Descoberta em `docs/REGISTRO-scrapers.md#to`. Portal multi-órgão →
  3ª ocorrência de D-PA-ACERVO (mas em ASP.NET/HTML).

### ma — SEFAZ-MA (Maranhão)

- **Portal SGC = SPA Angular + API REST Spring Boot** (`/sgc/api`). **Auth ANÔNIMA** (molde GO): o front
  loga com **credenciais públicas baked no bundle** (`{id_cliente:"41", senha:"<bcrypt>", portal:true}`
  → `POST /sgc/api/login` → `{authtoken}`), token no header **`AuthorizationPortal`** (não `Authorization`).
  Catálogo = **`GET /sgc/api/portal/servicos`** (filtros obrigatórios `flgPublicado=true&flgLocal=PORTAL&notOutros=false&page&pageSize`)
  → `{items, total}`; **guard = `total`**. Descrição rica = **`GET /sgc/api/portal/conteudos/{idConteudo}`**
  (HTML → `html_to_text`; 27/38 têm; 11 link-only). JSON é UTF-8 (só erros são latin1).
- **⚠️ Gotcha TLS (novo na frota): cadeia de certificado incompleta.** O servidor manda só a folha
  (falta o intermediário GlobalSign GCC R3); curl/ureq/rustls rejeitam ("unable to verify the first
  certificate"), o browser passa via AIA. Fix: **embutir o intermediário como trust anchor** no rustls
  (`RootCerts::new_with_certs(&[cert])`) — NÃO precisa de native-tls (cipher é TLS 1.3 AEAD). Difere do
  BA (que usa native-tls por causa de cipher CBC).
- **público** = `flgTipoServico` mapeado (COMPANY→Empresa, CITIZEN→Cidadão, PUBLIC_AGENCY→Órgão Público,
  CERTIFICATE→Certidões); `classe` = "Geral" (sem categoria). `link` = `linkExterno` / página de conteúdo.
- 38 serviços, 4 públicos (Empresa 22 / Cidadão 10 / Órgão Público 2 / Certidões 4). 6 testes.
  `ServicoRaw` direto. Descoberta em `docs/REGISTRO-scrapers.md#ma`.
- **FAQs** (`auli-scraper-ma faqs`, `faqs.rs`): a página "Perguntas Frequentes" do mesmo portal
  (`/portal/perguntas-frequentes`), mesmo login e mesmo token — `GET /sgc/api/faq/perguntas/faq?publicado=true`,
  uma chamada com tudo (sem o filtro vêm também as perguntas de uma categoria inativa). Árvore de dois níveis
  (raiz → subcategoria); nome e ordem da raiz lidos da pergunta pendurada direto nela (a `categoriaPai`
  aninhada vem rasa, `ordem: null`). Link único (a página), daí a guarda de pergunta repetida — a repetida em
  duas raízes ganha o nome da raiz (D-MAFAQ-2). Trilha `<raiz> | <subcategoria>`; HTML → texto por regex.
  Sempre à rede. 336 perguntas (06/11/2026), 18 testes. Descoberta em `docs/REGISTRO-scrapers.md#ma-faqs`.
- **Acórdãos do TARF/MA e soluções de consulta** (`auli-scraper-ma acordaos`, `auli-scraper-ma consultas`;
  `acordaos.rs`, `consultas.rs` e o `diario.rs` em comum; D-TARFMA-1..11, D-MACON-1..7): os dois vêm do caderno do
  Executivo do Diário Oficial do Estado. A busca (`/ajax.busca.php`, uma frase exata por ano) dá as edições, e cada PDF
  é lido pelo `kit::pdf` em faixas (o Diário mistura página inteira e duas colunas). O cache guarda o texto da edição,
  num só lugar para as duas coleções. Os acórdãos têm `## resumo` montado na coleta e saem sem os nomes das partes
  (`kit::pessoais`); o das soluções é a sinopse do `auli-collections ma sinopse`. Fora do `all`. 2.590 acórdãos e 65
  soluções (26/12/2026), 32 testes. `docs/REGISTRO-scrapers.md#ma-acordaos`.

### ap — SEFAZ-AP (Amapá)

- **SPA Angular (FUSE); o catálogo rico está HARDCODED no bundle JS**, não em API. A página
  `#/categorias/{cat}/{servico}` renderiza em runtime a partir de arrays `mock*` embutidos no chunk lazy
  `categorias_routes` (nenhuma API dispara; o HTML servido é o shell vazio). Pegar do DOM exigiria
  headless por página — pegamos do JS (headless-free): as **chaves `route`/`titulo`/`descricao` NÃO são
  minificadas** (estável); só o **hash do chunk muda por deploy** → descoberto via `runtime.js`.
- **Descoberta do chunk:** shell → `runtime.<hash>.js` → mapa `"<CHUNK_NAME>":"<hash>"` → o chunk. **Parse**
  (regex): por categoria (`const mock<X> =`), casa `route → introducao.titulo → introducao.descricao`; a
  `descricao` é template literal HTML autocontido (o que é + Quem Pode/Setor/Tipo) → `html_to_text`.
- 5 categorias = **classe** (Cadastro 10 / ICMS 15 / ITCMD 2 / Regime Especial 5 / Veículos 17);
  público único "Serviços". `link` = `…/#/categorias/{slug}/{route}`; identidade = link. É a **fonte mais
  frágil da frota** (parse de JS webpack), mas as chaves estáveis a tornam robusta na prática.
- **⚠️ Gotcha TLS (certificado de 09/2026):** o leaf é emitido pelo **Soluti V2 GR46 OV TLS CA 2025**, mas o
  servidor manda intermediários GlobalSign que não são o emissor → rustls recusa (`UnknownIssuer`). Fix: embutir
  o Soluti (baixado do AIA do leaf) como trust anchor no rustls (`RootCerts::new_with_certs`), como o AC.
- 49 serviços. 5 testes. `ServicoRaw` direto. Descoberta em `docs/REGISTRO-scrapers.md#ap`.
- **Acórdãos do CERF/AP** (`auli-scraper-ap acordaos`, `acordaos.rs`, D-CERFAP-1..12): a pasta pública "Acórdãos" do
  SIGDoc (`sigdoc.ap.gov.br`), achada pela página do CERF no portal da SEFAZ, com um PDF por acórdão, de 2020 em diante.
  O servidor não manda o intermediário do TLS: o Sectigo DV R36 vai embutido, como o Soluti dos serviços. Quase todo PDF
  é a página inteira do Diário Oficial, em duas colunas: o acórdão vai do título com o número do arquivo à marca de fim
  da publicação. As pastas vão à rede em toda rodada (10 pedidos), e cada arquivo é pedido uma vez (a página dele e o
  PDF); o que não traz o próprio acórdão volta a ser pedido em toda rodada, e fica fora com o motivo, a não ser que
  outro arquivo o traga inteiro (o 23/2025). O `## resumo` é montado, sem LLM; os nomes das partes viram o papel, e o de
  pessoa, "[NOME OMITIDO]" (`kit::pessoais`). Fora do padrão (`servicos`). 208 arquivos, 204 acórdãos (26/12/2026),
  11 min, 30 testes. `docs/REGISTRO-scrapers.md#ap-acordaos`.

### ac — SEFAZ-AC (Acre)

- **WordPress + Elementor**, HTML server-rendered (`wp-json` = 404). A **Carta de Serviços**
  (`?page_id=6732`) lista **17 serviços** em cards agrupados por categoria (Geral / Notas Fiscais e
  Documentos Eletrônicos / Cadastros / IPVA); cada card aponta para um **post** (`?p=NNNNN`) com a
  descrição rica. Parse: regex na seção "Lista de Serviços" (cards `?p=` + heading `Serviços …` =
  categoria). Detalhe: o corpo do serviço está em **`.elementor-widget-theme-post-content`** (1× por
  post) — `scraper` seleciona o container e pega o texto, **removendo `<style>`/`<script>`** (o
  Elementor injeta CSS inline dentro do container).
- **⚠️ Gotcha TLS:** o servidor manda o intermediário ERRADO (Sectigo RSA OV antigo) faltando o **R36**
  (emissor real do leaf) → nem o store do sistema nem o Mozilla/rustls fecham a cadeia. Fix: embutir o
  R36 como trust anchor no rustls (`RootCerts::new_with_certs`), como o MA. Diagnóstico:
  `openssl s_client -showcerts` mostra o intermediário que não bate com o issuer do leaf.
- **classe** = categoria; público único "Serviços"; `link` = `…/?p={post}`; identidade = o post.
- 17 serviços, 4 classes (Geral 6 / Notas Fiscais 3 / Cadastros 4 / IPVA 4). 4 testes. `ServicoRaw`
  direto. Descoberta em `docs/REGISTRO-scrapers.md#ac`.
- **FAQs** (`auli-scraper-ac faqs`, `faqs.rs`, D-ACFAQ-1 A): a SEFAZ-AC não tem FAQ própria; a única é a aba "PERGUNTAS
  FREQUENTES" do post "Isenção de ICMS para PCD" (`?p=9727`), que também é ficha de serviço. Só a aba é lida
  (`.elementor-toggle-item` com esse título); pergunta = linha em negrito terminada em "?" (`kit::linhas`), com os
  negritos partidos por `<br>` juntados antes. Trilha e link = o post. R36 como âncora (`ac::build_agent`), AuliBot.
  1 GET. 17 perguntas (07/11/2026), 7 testes. `docs/REGISTRO-scrapers.md#ac-faqs`.

---

### df — SEFAZ-DF (Distrito Federal)

- **Carta de Serviços em ColdFusion** (`receita.fazenda.df.gov.br/aplicacoes/CartaServicos/`). Achado
  central: **qualquer** `listaSubCategorias.cfm?...` (independente dos params) embute a **árvore
  inteira** do catálogo como um objeto JS — subcategorias mapeando para
  `{'item':[{'url':'…servico.cfm?…','desc':'Título'}, …]}`. Logo **1 fetch** enumera os **476**
  serviços; cada `servico.cfm` traz a descrição rica num **accordion** (`div.panel-body`: Descrição,
  prazo, requisitos, canais, legislação). Parse por regex dos tuplos `url`/`desc`; a **classe** é a
  chave-pai imediata (subcategoria, 142 distintas). Sem headless.
- **⚠️ Gotcha WAF (JA3):** o host **reseta a conexão do `ureq`** (rustls/native-tls) mas responde 200 ao
  `curl` — allowlist por fingerprint TLS, como o GO. Toda a coleta via `kit::http::get_via_curl`
  (subprocess curl; requer `curl` no PATH). A cadeia de certificados em si fecha (o bloqueio é do
  ClientHello do ureq).
- **UA:** o `AuliBot` da frota (`crate::UA`) nas duas coleções desde 06/11/2026 — na troca, a recoleta
  devolveu os 475 serviços idênticos aos de 02/11 (+1 novo do portal). Até ali os serviços iam com o UA de
  navegador, por legado.
- **público** = `codTipoPessoa`: Cidadão (6/22, 171 svc) e Empresa (7/8, 305 svc); **classe** =
  subcategoria; `link` = a URL absoluta do `servico.cfm` (única por serviço); identidade = `codServico`.
- 476 serviços (06/11/2026; 472 na descoberta), 139 classes, descrição rica (~1.077). 4 testes. `ServicoRaw`
  direto. Descoberta em `docs/REGISTRO-scrapers.md#df`.
- **FAQs** (`auli-scraper-df faqs`, `faqs.rs`): duas fontes. As Perguntas e Respostas do Portal da Receita (mesmo
  host, mesmo WAF → curl, agora com o AuliBot): a casca dá os temas e os tipos de atendimento, e as perguntas chegam
  por POST de formulário (`kit::http::post_form_via_curl`) — o tema inteiro e cada tipo, que vira o 3º nível da
  trilha. O fragmento é cortado por pergunta antes do parse (respostas do Word truncadas no meio de um comentário
  engolem as seguintes). E as Perguntas Frequentes do ISS/NFS-e (`iss.fazenda.df.gov.br`, `ureq`), por seção. Link
  com o id (`#collapse<id>`) ou a seção (`#<slug>`): há perguntas de texto repetido. Conversor das FAQs do SP/GO, só
  `http(s)`/`mailto` no texto, sem o prefixo "R.". 993 perguntas (900 + 93, 02/11/2026), 15 testes. Descoberta em
  `docs/REGISTRO-scrapers.md#df-faqs`.
- **Acórdãos do TARF** (`auli-scraper-df acordaos`, `acordaos.rs`, D-TARFDF-1..12): a consulta de acórdãos da Receita
  (mesmo host, mesmo WAF → curl). A lista de cada órgão (1ª Câmara, 2ª Câmara, Pleno) e ano vem numa página, com a
  contagem, e vai à rede em toda rodada (21 pedidos); a página do acórdão só para o que falta na árvore, e o cache
  guarda o trecho. Identidade = (órgão, número, ano) da URL, conferida com o título; título `Acórdão TARF/DF 1ª Câmara
  nº 173/2024`. A página repetida por recurso vira um documento. Os nomes das partes e dos advogados não são gravados
  ("o contribuinte", "a Fazenda Pública do Distrito Federal"); o resultado não é traduzido, e o resumo diz quem
  recorreu. As 9 súmulas vigentes vêm do portal do TARF pelo `ureq`, com o intermediário YR2 embutido (o servidor
  manda o errado). Guardas: tudo o que não é reconhecido vai para uma lista, e com a lista cheia nada é gravado. 26
  testes. `docs/REGISTRO-scrapers.md#df-acordaos`.
- **Consultas** (`auli-scraper-df consultas`, `consultas.rs`, D-DFCON-1..11): as Soluções de Consulta e as Declarações
  de Ineficácia da COTRI de 2020 em diante, pela API em JSON do `ww1.receita.fazenda.df.gov.br` (outro servidor, que
  aceita o `ureq`): um POST por tipo e ano traz a lista com o texto inteiro, em HTML do Word. 14 pedidos por rodada,
  sempre da rede. Identidade = (tipo, número, ano) da API, com o tipo conferido no título do texto; 5 registros trazem o
  texto de outro documento e ficam de fora. Param a rodada: 200 linhas (o teto da API), tipo ou ano trocado e ano
  fechado vazio. 297 documentos (26/12/2026), 18 testes. O nome de pessoa, a placa, o CPF e o CNPJ saem pelo kit (D-TARFDF-9).
  `docs/REGISTRO-scrapers.md#df-consultas`.

---

### rn — SEFAZ-RN (Rio Grande do Norte)

- **WordPress + SPA React** (tema `govrn_adi`; o mesmo shell de 8,6 KB serve qualquer rota). O portal
  **não tem uma Carta de Serviços descritiva** — o único catálogo estruturado é o CPT **`servicos`** da
  WP REST (`/wp-json/wp/v2/servicos?per_page=100`, **15 cards**): `title` + `acf.categories` (classe) +
  `acf.link` (destino), **sem corpo próprio**. A UVT (`uvt.sefaz.rn.gov.br`) é app AngularJS/IIS
  **transacional**, sem catálogo público → fora de escopo.
- **Modelagem (decisão B):** monta os 15 cards e **enriquece** os que apontam para um post
  (`/postagem/<slug>/`) buscando o corpo no ACF **`Matéria`** (o `content.rendered` desse tema é `null`);
  os demais (apps externos UVT/SEI, ou `acf.link=false`) ficam com descrição vazia. 5/15 ricos.
- `titulo`/`Matéria`/categoria vêm com entidades HTML → `html_to_text` (html5ever). `link` = `acf.link`
  (absolutizado se relativo; permalink do card quando `acf.link=false`); identidade = o link; público
  único "Serviços"; classe = categoria WP (`Finanças e Impostos` em 12/15). UA institucional AuliBot.
- **FAQs** (`auli-scraper-rn faqs`, `faqs.rs`): não vêm do site da SEFAZ (sem FAQ tributária no WordPress), e sim do
  **Nota Potiguar** — a tela "FAQ" do portal AngularJS (`np.sefaz.rn.gov.br/portal`), cujo HTML está escrito no
  `js/templates.js` (`$templateCache.put`, literais de string JS lidos um a um). 1 GET; `<h3>` = pergunta, o que
  vem até o próximo = resposta; link da tela (`#/o-aplicativo/faq`), trilha "Nota Potiguar"; a outra tela de FAQ
  (`#/comunicacao/faq`) só confere. 23 perguntas (06/11/2026), 11 testes. `docs/REGISTRO-scrapers.md#rn-faqs`.
- 15 serviços, 4 classes. 4 testes. `ServicoRaw` direto. Descoberta em `docs/REGISTRO-scrapers.md#rn`.

---

### pb — SEFAZ-PB (Paraíba)

- **Carta de Serviços em PHP** (`cartaservico.sefaz.pb.gov.br`, server-rendered; o portal institucional
  `www.sefaz.pb.gov.br` é Joomla). `servicos.php` = accordion aninhado (categoria → público → subcategoria
  → serviço) com links `saibamais.php?id=N` (**101 serviços**, cada id aparece 2× — árvores por público
  → dedup por id). Cada `saibamais.php?id=N` é uma **ficha rica** com pares `<h3>Rótulo:</h3><h6>Valor</h6>`
  (O que é, Público-alvo, Forma, Taxa, Exigências, Etapas, Documentação, Horário, Contato).
- **Modelagem (molde TO/DF):** `titulo` = `title=` do `inputbutton01`; `descricao` = os pares (menos o
  Público-alvo) + "Acessar o serviço: {URL}" (URL do `redireciona('id','URL')`, decodificada — o onclick
  às vezes vem com `&amp;amp;`); campos vazios ("-") descartados. **público** = campo "Público-alvo" da
  ficha (Cidadão/Empresa, per-serviço); `classe` = subcategoria imediata da listagem (botão de accordion
  mais próximo que não é rótulo de público); `link` = `saibamais.php?id=N` (identidade). `ocorrencias` =
  público × classe.
- 101 serviços, 164 ocorrências, 51 classes, descrição rica (~1584). 4 testes. `ServicoRaw` direto.
  UA AuliBot. Descoberta em `docs/REGISTRO-scrapers.md#pb`.
- **FAQs** (`auli-scraper-pb faqs`, `faqs.rs`): do portal institucional (Joomla), não da Carta — uma lista curada de 9
  páginas de informação (Cadastro em 10 abas, SPED, Substituição Tributária, MDF-e, NFA-e, Simples, GIM, AIDF,
  Cobrança Automática). Cada uma marca a pergunta de um jeito; a seção vira linhas (bloco e `<br>` quebram) e pergunta
  é a linha toda em negrito que termina em "?", só as numeradas quando a maioria é numerada. E-mail protegido do
  Joomla → o texto visível; tabela de anexos fora; prefixo "R –" fora; grupos da ST na trilha. Segmentação e
  resposta pelo kit (`kit::linhas`, `kit::html`; desde 07/11, 201 perguntas — a regra da continuação da numeração
  recuperou a 3 de Combustíveis). 9 GETs. 200 perguntas (07/11/2026), 21 testes. `docs/REGISTRO-scrapers.md#pb-faqs`.
- **Acórdãos do CRF-PB** (`auli-scraper-pb acordaos`, `acordaos.rs`, D-CRFPB-1..12): a categoria "Acórdãos" da
  Legislação (`www.sefaz.pb.gov.br/legislacao/58-acordaos`, Joomla), uma pasta por ano, lida pelo RSS de 20 em 20; os
  endereços das pastas saem do menu de `/search-legislacao`. A listagem de 2020 em diante vai inteira à rede em toda
  rodada (235 pedidos, ~7 min); cada acórdão sem `.md` custa 1 pedido da página e, com anexo, 1 do PDF (poppler).
  Identidade (número, ano) da listagem, conferida com o PDF; título `Acórdão CRF/PB nº 505/2026`. O resultado sai da
  decisão ("julgou improcedente o Auto de Infração"), conferido com a manchete e o voto. As 4 súmulas estão no crate.
  1 s entre os pedidos; o texto fica em `cache/acordaos/`, e a rodada interrompida continua de lá. As partes viram o
  papel ("o contribuinte"), e o nome de pessoa no texto, "[NOME OMITIDO]" (`kit::pessoais`). 4.423 acórdãos (26/12/2026;
  10 da listagem ficam fora), 80 testes. `docs/REGISTRO-scrapers.md#pb-acordaos`.

---

### al — SEFAZ-AL (Alagoas)

- A SEFAZ-AL **não tem portal próprio**: seus serviços vivem no **Portal Alagoas Digital** (catálogo
  estadual), exposto por uma **API REST pública "Dados Abertos", sem auth** (`robots.txt` libera tudo).
  A fonte mais limpa desde o RS. Fetch: `organs.json` → `services.json?organ_id={UUID}` → `services/{id}.json`.
- **Guardas dinâmicas (lição CE):** o `organ_id` da SEFAZ é **derivado** (`acronym=SEFAZ` + `nature=Estadual`,
  exige 1 match), não hardcodado; o tamanho da lista é lido em runtime; bail se vazia; **guarda de
  coerência** exige `organ==UUID` em todo stub (senão o filtro falhou). Escopo SEFAZ-only (D-AL-1); o
  portal é multi-órgão (1664 serviços/71 órgãos) → D-PA-ACERVO puro, não implementado.
- **Modelagem:** `titulo` = `name`; `descricao` = `description` + prazo (`estimated_time`) + etapas
  (`steps`, com canais tipados) + requisitos (`applicants[].requirements` não-vazios) + outras informações
  (tudo HTML → texto). **público** = `audiences[]` (vocab controlado: Empresa/Cidadão/Produtor Rural/
  Servidor/Setor Público/Estudantes — **NÃO** `applicants[].type`, que é texto livre); `classe` =
  `categories[]` (grosso: ~tudo "Economia e Finanças"); `link` = `url`; `ocorrencias` = público × classe.
- **Gotchas:** `active` é **string** `"true"` em `organs.json` e **bool** no detalhe → `serde_json::Value`;
  `requirements`/`estimated_time.min|max` são **nuláveis**; textos trazem tags **entity-encodadas**
  (`&lt;b&gt;`) → `html_to_text` faz strip **antes e depois** do decode; o público fallback é
  **"Contribuinte"** (nunca "Serviços", cujo slug `servicos` colidiria com o arquivo agregado).
- 60 serviços, 166 ocorrências, 7 públicos, 3 classes, descrição rica (~1030). 6 testes. `ServicoRaw`
  direto. UA AuliBot + 500 ms. Descoberta/validação em `docs/REGISTRO-scrapers.md#al`.
- **Consultas** (`auli-scraper-al consultas`, `consultas.rs`, D-ALCON-1..11): os pareceres da Gerência de Tributação que
  respondem às consultas fiscais, de 2020 em diante, pela API em JSON do GCS (`gcs2.sefaz.al.gov.br`): um POST por
  página da lista, até vir uma vazia, e um GET por consulta, com o PDF em base64 (uma vem em HTML e uma só tem a
  ementa). Identidade = o número e o ano da lista, que o nome do arquivo corrige em 2; o mesmo número em duas consultas
  para a rodada. A inscrição estadual vira "XXXX"; nome de pessoa, placa, CPF e CNPJ saem pelo `kit::pessoais` (D-TARFDF-9),
  e o aviso de parecer nulo abre a ementa e o corpo, também quando só a ementa da consulta que anula o diz (a 280/2026).
  165 consultas (26/12/2026), 28 testes. `docs/REGISTRO-scrapers.md#al-consultas`.

---

### se — SEFAZ-SE (Sergipe)

- Portal **SharePoint 2013** (molde do PE), mas a Carta de Serviços é **uma única página HTML**:
  `SitePages/servicos_cidadao.aspx` (~890 KB, chegada pelo menu SERVIÇOS → CARTAS DE SERVIÇOS →
  `manuais_servicos.aspx`). **1 GET**, sem detalhe por serviço. (Becos: "Servicos Importantes" = lista
  SP de 12 atalhos; "Biblioteca de Servicos" = library de PDFs/ZIPs; `servicos_empresa.aspx` = 404.)
- **91 serviços**, cada um um painel Bootstrap: `titulo` no heading (`<a href="#{id}">▾ Título</a>`,
  `id` = âncora/identidade); `descricao` no `panel-body` (campos `<p><strong>Rótulo:</strong> valor</p>`:
  Descrição, Legislação, Área responsável, Requisitos, Onde solicitar, Forma de prestação, Canais).
  Corpo cortado no próximo `panel-heading` (evita vazamento com `<div>` aninhado) + cap 2500 (1 painel
  do ITCMD tem ~22 KB de formulário).
- **público único "Serviços"** (a Carta é geral, cobre PF e PJ nos requisitos); `classe` = tema do
  accordion que contém o painel (`accordion_<tema>` → DFe/ICMS/ITCMD/IPVA/Simples Nacional/Contencioso/
  Cadastro de Contribuinte; standalone antes do 1º tema → "Serviços Gerais"); `link` = `…#{id}`.
- **⚠️ Gotcha de rede:** o `ureq` falha com `unexpected end of file` na página de 890 KB (o SharePoint
  encerra a conexão de um jeito que o rustls rejeita mas o curl tolera) → coleta via `get_via_curl`
  (curl no PATH), como o GO/DF (mas por EOF, não por JA3).
- 91 serviços, 8 classes (Cadastro 33 / ICMS 17 / IPVA 10 / Gerais 9 / Contencioso 8 / Simples 6 / DFe 4
  / ITCMD 4), descrição rica (~900). 4 testes. `ServicoRaw` direto. Descoberta em `docs/REGISTRO-scrapers.md#se`.
- **Acórdãos do CONTRIB/SE e pareceres da SEFAZ** (`auli-scraper-se acordaos` e `consultas`, `acordaos.rs`,
  `consultas.rs`, `biblioteca.rs`, D-CCSE-1..12 e D-SECON-1..10): duas bibliotecas de PDFs do SharePoint
  `legislacaoonline.sefaz.se.gov.br`, de 2020 em diante. A lista vai à rede em toda rodada, do ID maior para o menor; a
  dos acórdãos para na 1ª página já conhecida. Cada PDF é pedido uma vez, e o cache guarda o texto (`kit::pdf`). Aqui o
  `ureq` funciona, sem o `curl` dos serviços. Acórdãos: a identidade é o número da certidão; o `## resumo` é montado,
  sem LLM, e o texto avisa quando o voto publicado propõe outro resultado. Pareceres: espécie, número e ano do título; o
  que escapou do anonimato vira "[...]" ou "[NOME OMITIDO]"; o resumo é a sinopse. Nos dois, o nome de pessoa, o CPF e o CNPJ
  saem pelo `kit::pessoais`, e a linha das partes do acórdão diz só o papel; do acórdão saem também o e-mail particular,
  o telefone e o endereço da casa. Fora do `all`. 6.655 acórdãos e 128 pareceres (26/12/2026), 39 testes nos três
  arquivos. `docs/REGISTRO-scrapers.md#se-consultas-acordaos`.

---

### rr — SEFAZ-RR (Roraima)

- Portal `www.sefaz.rr.gov.br` = site **custom/estático** ("Portal de Aplicações", JS puro, sem CMS). O
  nav só tem Ouvidoria/Transparência/Downloads — **sem catálogo server-rendered**; os serviços são apps
  GeneXus/SIATE em `portalweb.sefaz.rr.gov.br` (sem landing "Central de Serviços", tudo 404).
- **Achado (molde AP):** o `script.js` da home embute `const apps = [{category, title, description,
  href}, …]` — catálogo estruturado com descrição. **20 entradas → 16 hrefs distintos** (4 serviços em
  `cidadao` E `empresa`). Parse por regex do array; dedup por `href` acumulando o outro público.
- `titulo`=`title`; `descricao`=`description` (curta, ~97 chars — teto da fonte; os apps GeneXus são
  transacionais, sem detalhe); **público**=`category` (Cidadão/Empresa); `classe`="Serviços" (sem eixo de
  tema); `link`=`href` (identidade). O FAQ (`faq-chat.php`) é um matcher, não catálogo → fora de escopo.
- 16 serviços, 20 ocorrências (Empresa 14 / Cidadão 6), 2 públicos. 3 testes. `ServicoRaw` direto.
  UA AuliBot. Descoberta em `docs/REGISTRO-scrapers.md#rr`.
- **Resoluções do CRF e soluções de consulta da DPAF** (`auli-scraper-rr acordaos` e `consultas`; `acervo.rs`,
  `acordaos.rs`, `consultas.rs`; D-CRFRR-1..11 e D-RRCON-1..9): duas pastas do Acervo Contencioso
  (`www.sefaz.rr.gov.br/downloads/acervo-contencioso?dir=…`), uma página por ano, de 2020 em diante, sem paginação e
  sempre da rede; um PDF por documento, pedido uma vez, e só o texto (`pdftotext -layout`) fica no cache. O PDF em
  imagem (menos de 200 caracteres por página) fica de fora, é listado e não é baixado de novo. Identidade (ano, número)
  do texto, e não do nome do arquivo; títulos `Resolução CRF/RR nº 190/2026` e `Solução de Consulta DPAF nº 7/2024`. Nas
  resoluções, o resultado sai da ementa na restituição e da decisão no auto de infração; quando as duas se contradizem,
  vale a que o voto confirma, com uma nota no texto. A cópia de outra resolução com o número errado no nome sai (4). O
  nome das partes não é gravado, e o de pessoa sai do texto (`kit::pessoais`); quando a parte é uma pessoa, o link é a
  página da pasta do ano, porque o nome do arquivo o repete. 1 s entre os pedidos. 1.155 resoluções e 53 soluções
  (26/12/2026), 47 testes. `docs/REGISTRO-scrapers.md#rr-acordaos`.

---

## 5. Checklist de integração de uma nova entidade

1. Crate em `auli-server/crates/scrapers/auli-scraper-<id>/`. O `members` do
   [`auli-server/Cargo.toml`](../../Cargo.toml) usa o glob `crates/scrapers/*` — **não precisa
   editá-lo** para uma entidade nova.
2. `cargo test -p auli-scraper-<id>` — o gate verde de verdade. O coletor de consultas ou de acórdãos passa também pelo
   `scripts/tools/check-dados-pessoais.sh`, à mão: o GitHub não o roda (`docs/auli_pendencias.md` §47).
3. **Registrar em [`config/registry.toml`](../../../config/registry.toml)** (bloco `[[entities]]`) +
   criar `config/prompts/<id>.txt`. ⚠️ Passo fácil de esquecer — sem ele, `auli-collections <id>`
   falha com "Entidade desconhecida".
4. `node scripts/tools/gen-frontend-entities.mjs` → regenera `auli-frontend/src/shared/entities.ts`
   (validar com `scripts/tools/check-registry-sync.sh`).
5. `cargo run -p auli-scraper-<id> -- servicos` → grava o snapshot.
6. `cargo run -p auli-collections -- <id>` → deriva `data/<id>/raw/*`.
7. `cargo build --release` → `scripts/build-packs.sh <id>` (BGE-M3) → `scripts/build-frontend-public.sh <id>`.
8. Smoke-test: subir `auli server` e bater em `POST /v1/question` com `{"entity":"<id>"}`.

**Gitignored** (derivados, não commitar): `data/<id>/raw/`, `data/<id>/packs/`. **Versionado:**
o snapshot + `auli-frontend/public/<id>/`.

Antes de confiar num scraper de API JSON, **confira a contagem raspada contra uma contagem manual
no navegador** (a lição do CE: um `pageSize` errado escondeu 24% do catálogo).

---

## 6. Dívidas conhecidas

- **Cobertura de testes desigual:** todos os crates têm testes (3–8) desde a rodada sc/sp/pr, mas
  o **mg tem só 3** nos serviços (as FAQs têm 40) e nenhum exercita a paginação/loop de coleta ponta a ponta (só funções puras).
- **pe — descrições vazias** (menu-only, D-PE1). Fase 2 (corpo das páginas) melhoraria o RAG.
- **rj — descrições vazias** (v1, D-RJ3). Página não tem corpo; exigiria outra fonte.
