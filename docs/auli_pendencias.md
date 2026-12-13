# Pendências — auli-contract e integração de dados

Registro dos assuntos em aberto **após** o merge do `auli-contract` (PR #3) no `main`. O refactor
fez a **struct tipada** (`auli_contract::Table<P>`) virar a fonte única do dado: o scraper grava o
contrato em `data/<id>/raw/<id>-<kind>.json` e o `auli update` o consome.

> **02/11/2026 — as pendências de scrapers saíram daqui** para
> [auli_scraper_pendências.md](auli_scraper_pendências.md). No lugar de cada uma ficou um ponteiro, com o
> título e o número da seção mantidos, para as citações do código (`auli_pendencias.md §36`, `§41`, `§43`…)
> continuarem chegando ao texto.

> **Revisão 2026-07-02 (pós fases 1 e 2).** O modelo evoluiu: o **snapshot v2**
> (um por coleção: `data/<id>/<id>-<kind>-snapshot.json`, tipos em `auli_contract::snapshot`) virou a fronteira
> scraper→collections; a coleta saiu para os binários **`auli-scraper-<e>`** e o
> **`auli-collections <e>`** só deriva os artefatos (contrato/prints/index/per-público).
>
> **Revisão 2026-07-03 (multi-estado + deploy).** Quase tudo abaixo foi **resolvido** nesta sessão.
> As **4 entidades estão no ar e raspadas ao vivo**: `rs` (serviços 586 + FAQs 1937), `sc` (208),
> `sp` (537), `pr` (141) — todas com packs `strategy_version: 2`, kind `servicos`. O server sobe
> carregando as 4, valida cada manifesto contra a identidade local, `/v1/health → OK`,
> `api.auli.com.br` roteia, e o RAG responde por estado citando os links certos (verificado ponta a
> ponta). Status item a item abaixo.
>
> **Revisão 2026-07-04 (scraper RS sem navegador + mg).** Duas correções ao quadro acima:
>
> 1. **Serviços do RS agora sem headless Chrome** (PR #10). Os cards das 5 listagens eram tidos como
>    "JS-rendered" e vinham do Chrome; na verdade são montados no cliente por `capaservicos.js` a
>    partir de um endpoint JSON interno do CMS (`/_service/tudofacil/capaservicos?parent=<ids>&page=<n>`,
>    com `parent` no atributo `data-servico-parent` do shell server-rendered). Não há barreira de JS
>    de fato, então o `ureq` basta: `extrair_servicos_da_api` reproduz **byte a byte** o snapshot e os
>    artefatos `raw/` do scrape com Chrome. `headless_chrome` foi removido (−18 crates) e **nenhum**
>    estado usa mais navegador.
>    `D-RS-OBSCURA: gate de equivalência (Obscura) aprovado em 2026-07-04, mas a adoção foi o caminho`
>    `ureq/API JSON — mais leve e robusto; headless_chrome removido.`
> 2. **`mg` entrou**: são **5** entidades no ar (rs, sc, sp, pr, mg), não 4. E os snapshots são **v3**
>    por coleção (`<id>-<kind>-snapshot.json`, full-overwrite, sem merge), não v2.

---

## 1. Verificação ponta a ponta — ✅ **feita (2026-07-03)**

O scrape ao vivo rodou para os 4 estados → snapshot v2 → `auli-collections <e>` → `build-packs.sh <e>`
→ boot. O server carregou `[pr, rs, sc, sp]`, cada manifesto validado, e o **smoke test de RAG**
respondeu por estado com o serviço/link corretos:

- **rs** — certidão negativa → Certidão de Situação Fiscal (`sefaz.rs.gov.br/sat/…`)
- **sc** — regularidade fiscal → Emitir CND (`sat.sef.sc.gov.br/…`)
- **sp** — cadastro ICMS → CADESP (`portal.fazenda.sp.gov.br/servicos/cadesp/…`)
- **pr** — serviços ao cidadão → FAQ/agendamento (`fazenda.pr.gov.br/…`)

> **Resíduo resolvido:** os packs antigos `rs-pareceres`/`rs-notas` (strategy=1) **foram removidos**
> na reconstrução — `data/rs/packs/` tem só `rs-faqs.json`, `rs-servicos.json` e o manifesto.

---

## 2. Frontend desacoplado do contrato (árvore de FAQ) — ✅ **resolvido (opção a)**

A aba de FAQs voltou a ter fonte: o scraper agora **serializa a árvore** (`faqs-tree.json`, com
`page_type`/`children`) ao lado do snapshot
([faqs/mod.rs](auli-server/crates/scrapers/auli-scraper-rs/src/faqs/mod.rs)), e o frontend a busca
([FaqsList.tsx:17](auli-frontend/src/pages/faqslist/FaqsList.tsx#L17), `faqs-tree.json`). O
`build-frontend-public.sh` agora **pula os contratos do engine** (`<id>-faqs.json`/`<id>-servicos.json`,
que a UI não consome) — sem peso morto nem colisão de nome em `public/`.

---

## 3. Fórmula de `text_to_embed` de serviços — **provisória (validada ponta a ponta)**

Continua `tipo | classe` + título + 300 chars do corpo
([servicos/mod.rs](auli-server/crates/auli-collections/src/servicos/mod.rs), `servico_text_to_embed`).
Ainda **rotulada provisória no código**, mas o smoke test do item 1 mostrou recuperação boa nos 4
estados (respostas citam o serviço principal certo). Falta só a decisão de **fixar** a fórmula (ou
ajustá-la) e tirar o rótulo. FAQs seguem em `origin + pergunta` (`faq_from_raw`), estável.

---

## 4. `pareceres` / `notas` / `conteudos` — **adiados (sem fonte struct)**

Inalterado. São conteúdos **autorados** (em `data/<id>/ref/`), sem scraper — não há `Table<P>`. O
`auli update` os pula; o server sobe com a coleção vazia. Para reentrarem nos packs: modelar cada um
como struct no `auli-contract` (+ `text_to_embed`/`stored_repr`) e ter um produtor que preencha o
contrato.

---

## 5. Vocabulário de kinds (`servicos` ↔ `services`) — ✅ **resolvido (auditoria PR #4)**

A auditoria de consistência **unificou o kind vetorial `services` → `servicos` ponta a ponta**
(`corpus`/`update`/`rag`/`packs`/`manifest`). Não há mais tradução por convenção: o `registry.toml`,
o scraper, a UI e o engine falam um vocabulário só. Os packs saem `<id>-servicos.json`.

---

## 6. Conteúdo dos docs de scrapers desatualizado — ✅ **resolvido**

`docs/auli_code.md` (§3.1 layout, §5 scrapers/cobertura, §7 resumo) e o runbook `docs/auli_operations.md`
foram atualizados para as **9 entidades**: RS descrito como **API JSON `tudofacil`** (não mais
headless), tabela/cobertura completas (pe/ba/rj/ce), contagens atuais, o rótulo `snapshot v2 → v3`,
e a nota do `auli-docs/` obsoleto removida. Referência viva:
[`crates/scrapers/SCRAPERS.md`](auli-server/crates/scrapers/SCRAPERS.md).

---

## 7. Fronteira do snapshot absorvida pelo contrato (D-C1/2/3) — ✅ **resolvido**

O **I/O do snapshot** (`load`/`write_faqs`/`write_servicos`/`snapshot_path`) e o shape per-público
`ServicoPerPublico` saíram do `auli-scraper-kit` para o `auli-contract`:

- **D-C1:** a fronteira (tipos + versão + caminho + leitura/escrita) mora só no contrato; o kit
  fica com o "como raspar" (cache, agente `ureq`, agregação). Recíproca: **nada fora de
  `crates/scrapers/` depende do kit**.
- **D-C2:** `ServicoPerPublico` (o JSON per-público que o frontend consome) é contrato, não infra de
  scraper — os scrapers e o `process` usam o alias `auli_contract::ServicoPerPublico as Servico`.
- **D-C3:** o `auli-collections` **larga a dep do kit** e usa `auli_contract::snapshot::load` — seu
  grafo não puxa mais `ureq` (o alvo pesado; `time` fica, via contrato, mas é leve e só do write).

Verificado: build/test/clippy verdes; invariante geográfico vazio; golden do `auli-collections`
sem diff.

---

## 8. Entidade `ms` (SEFAZ-MS) integrada — ✅ **resolvida (10ª entidade)**

Scraper `auli-scraper-ms` no molde HTML (RJ/PR): catálogo próprio `sefaz.ms.gov.br/servicos/`
(WordPress server-rendered), grade **5 perfis × 19 categorias** descoberta da própria página,
`ServicoRaw` direto com `ocorrencias` = P(s)×C(s) (D-MS3). **276 serviços, 601 ocorrências**, 0
órfãos; snapshot v3 → `auli-collections ms` → packs BGE-M3 (276) → boot com manifesto validado →
RAG responde citando o link canônico `ms.gov.br`.

- **D-MS5 — invariante sem contador:** o "Mostrando X de N" do portal é **JS-only** (não existe no
  HTML server-rendered; o "277" citado na descoberta era ruído de coordenada SVG). O guard foi
  re-ancorado em sinais que existem e se cruzam: `união(filtros) ⊆ Todos` (link de filtro fora do
  "Todos" ⇒ listagem capada) + cap-detect por `pp` + piso estático 240. `N` = âncoras distintas do
  "Todos" (dinâmico, 276 hoje).
- Demais decisões: D-MS1 (fonte = catálogo próprio; Portal Único = link canônico + fonte da Fase 2),
  D-MS2 (identidade = link), D-MS4 (v1 sem descrição), D-MS6 (rótulos fiéis, inclui typo
  `comunicacao-e-transparencia`). Detalhe em [`crates/scrapers/SCRAPERS.md`](auli-server/crates/scrapers/SCRAPERS.md).
- **Fase 2 (futura):** descrições dos 276 via API de detalhe do Portal Único (SPA) — os ids
  numéricos já vêm nos links.

---

## 9. Entidade `mt` (SEFAZ-MT) integrada — ✅ **resolvida (11ª entidade)**

Scraper `auli-scraper-mt` no molde CE (JSON direto): o "Catálogo de Serviços do X-Via Portal" (SPA
React de MT) expõe a listagem por órgão na **API pública `POST /v1/search/department`** — **anônima,
sem token, sem Keycloak** (o `#error=login_required` do shell é ruído do silent-SSO, não do
catálogo). **27 serviços, 42 ocorrências**, 0 órfãos; descrição rica inline (sem chamada de detalhe).
Pipeline: snapshot v3 → `auli-collections mt` (2 tabs) → packs BGE-M3 (27) → boot com manifesto
validado → RAG responde citando o link canônico `portal.mt.gov.br/app/catalog/…`.

- **D-MT1** fonte = catálogo X-Via filtrado pelo órgão SEFAZ (escopo só SEFAZ); a "Carta de Serviços"
  (PDF Liferay ~85, base GPAS) é fonte divergente → só cross-check.
- **D-MT2** identidade = `slug`; link canônico `…/app/catalog/<categorySlug>/<slug>`.
- **D-MT3** anonimato estrito satisfeito (API pública, sem login).
- **D-MT4 (Cenário B)** públicos = `targets` (Cidadão, Empresa); `classe` = `category`; `ocorrencias`
  = targets × category.
- **D-MT5** invariante dinâmico `únicos == resultTotal` (a API dá o próprio total) + piso 15; sem
  paginação (1 POST traz o catálogo do órgão). Detalhe em
  [`crates/scrapers/SCRAPERS.md`](auli-server/crates/scrapers/SCRAPERS.md).

---

## 10. Extração das funções comuns da frota para o kit — ✅ **resolvida (Camada 1)**

As cópias por-entidade de `fetch`/retry, `USER_AGENT`, `clean` e `scraper_info` (~500 linhas
duplicadas nas 11 entidades) foram extraídas para o `auli-scraper-kit`: `http::{get_string,
post_json}` (retry + backoff, `GetOpts` com `headers`), `USER_AGENT`, `clean`/`clean_decoded`/
`decode_entities`, `cache::read_or_bail`; e `ScraperInfo::new` no contrato. **Equivalência provada por
entidade** (recompute `--usecache` ≡ snapshot commitado, byte a byte) e os 3 UAs Chrome (mg/sc/rs)
migrados para Firefox com **recoleta ao vivo verificada** (eram cópia acidental, nenhum portal exige
Chrome). Cardápio + regra do UA em [`SCRAPERS.md`](auli-server/crates/scrapers/SCRAPERS.md).

Exceções que ficam locais (com comentário): `fetch` do ba (charset latin1 + native-tls), do mg (page
API ServiceNow: headers + `Value` + parse-antes-de-cachear) e do rs-faqs (cache path-based próprio +
retry genérico); o `clean_text` line-based (ba/mg/pr/rs); e o cache-terminador de paginação do ce.

**Pendências abertas (fora desta TAREFA)** — Camada 2 do kit e User-Agent institucional na frota: movidas
para [auli_scraper_pendências.md](auli_scraper_pendências.md) §10 e §11.

---

## 11. Entidade `go` (SEFAZ-GO / Economia) integrada — ✅ **resolvida (12ª entidade)**

Scraper `auli-scraper-go` (molde CE/MT): API do **Portal Expresso** (WSO2), `servicosOrgaos/20` do
órgão Economia. **94 serviços, 120 ocorrências**, 3 sem categoria (Geral); descrição HTML rica
(html5ever). Pipeline: snapshot v3 → `auli-collections go` → packs BGE-M3 (94) → boot com manifesto
validado → RAG responde citando `go.gov.br/servicos/servico/…` e usando "Secretaria de Estado da
Economia" (a ponte do prompt).

- **D-GO1** fonte = Expresso `servicosOrgaos/20`; CKAN descartado (não tem o catálogo).
- **D-GO2** id=`go`, name/orgao=`SEFAZ-GO` (a SEFAZ virou Secretaria da Economia; o `go.txt` faz a
  ponte institucional). **D-GO3** client_credentials anônimo (credenciais públicas do bundle).
  **D-GO4** Cenário A (público único; classe=categoria via `/categorias`). **D-GO5** slug cru (braille).

**D-GO-WAF (o achado do spike JA3):** `api.go.gov.br` faz allowlist por fingerprint TLS; o `ureq`
(rustls E native-tls) leva "Acesso Negado", curl passa — com token/headers/HTTP idênticos. Medido:

| cliente | JA3 hash | passa? |
|---|---|---|
| curl (baseline) | `32e4b881…a769` | ✅ |
| ureq rustls | `7822ed71…a179` | ❌ |
| ureq native-tls | `284deaea…5422` | ❌ |

Campo divergente = **extensões** (curl tem ALPN 16 + ext 49; ureq tem session_ticket 35; ciphers do
native-tls idênticos ao curl). O `TlsConfig` do ureq 3.3.0 não expõe ALPN/cipher-list/connector →
§4 do spike morta. Decisão: **`kit::http::get_via_curl`** (subprocess curl contido no kit; só os GETs
de catálogo — o token sai por `ureq`, o SSO não tem WAF). Diagnóstico completo em `go_waf.md`.
**Dependência de runtime: `curl` no PATH** (registrado no runbook — desktop E túnel).

## 12. Entidade `pi` (SEFAZ-PI) integrada — ✅ **resolvida (13ª entidade)**

Portal `portal.sefaz.pi.gov.br` = **SPA Sydle ONE (molde CE)**, edge Azion.

- **D-PI1 — fonte:** a classe de conteúdo `5cd32901…` guarda o CMS inteiro (~8421 docs: notícias,
  legislação, páginas institucionais). O catálogo **cidadão** é **"Carta de Serviços"**
  (`parent._id = 69381ceceecdd6684a84c49c`) → **29 serviços ativos**. Listagem via **`GET _search`**
  (ElasticSearch; corpo ES url-encoded em `?_body=`). Escopo confirmado com o usuário: **só a Carta de
  Serviços** (os catálogos "Serviços de Pessoal", "Tesouro/servidor", etc. NÃO entram — não são a
  carta-cidadã).
- **D-PI2 — auth:** Bearer **anônimo** embutido no shell (`useCookieAuthentication:false`), efêmero →
  re-extraído do shell a cada rodada (idêntico ao CE). Sem token, `_search` = 403.
- **⚠️ D-PI-POST — o edge Azion reseta TODO POST** do nosso cliente (curl/ureq/Chromium: h2
  `PROTOCOL_ERROR`, h1.1 `eof`); **GET passa**. Como `_search` é GET, o scraper **só usa GET** (ureq
  h1.1, sem browser-headers) — não precisou do `get_via_curl` (diferente do GO: aqui o GET do ureq não
  é bloqueado por JA3). O ground-truth do XHR foi capturado com Chrome real + `--disable-http2`
  (Playwright), pois o Chromium bundled também falha no h2 desse edge.
- **D-PI3 — Cenário A:** os serviços têm `tags`/`classification`, mas essas classes **não autorizam
  `_search` anônimo (403)** e o `getTags` é POST (bloqueado) — facetas irresolúveis sem login. Público
  único "Serviços", classe "Geral". Identidade = `_id`; link = `…/<friendlyUrl>` (rota `/:pathWithId`;
  sem `friendlyUrl` → `…/<_id>`). Órgão "SEFAZ-PI".
- Cache com chave lógica CURTA (`SEARCH_URL#<catálogo>`): a URL real carrega o `_body` gigante
  url-encoded, longo demais para virar nome de arquivo. 10 testes. `ServicoRaw` direto.

## 13. Entidade `am` (SEFAZ-AM) integrada — ✅ **resolvida (14ª entidade)**

Portal `www.sefaz.am.gov.br/portfolio-servicos` = **Next.js App Router (RSC)**. Descoberta completa em
`docs/REGISTRO-scrapers.md#am`.

- **D-AM1 — transporte (App Router, não Pages Router):** sem `__NEXT_DATA__` nem `/_next/data/{buildId}`
  (buildId irrelevante). A listagem inteira vem no **flight RSC** via header **`RSC: 1`** na URL
  (`text/x-component`). Componente `$L8` → `{"items":[…]}` = árvore JSON categoria→(subcat)→serviço,
  extraída pela âncora única + balanceamento. `ureq` GET basta (Apache/HTTP1.1, sem WAF).
- **D-AM2 — zero XHR (ponto crítico da descoberta):** o conteúdo do detalhe (accordions: passo a passo,
  documentação, legislação, FAQ, contato) é **todo server-rendered** no RSC do detalhe (chunks
  `$a/$b/$c` no mesmo payload); expandir os accordions no browser NÃO dispara rede. → o scraper nunca
  precisa de navegador (headless foi usado só para _provar_ isso na descoberta).
- **D-AM3 — escopo = só a listagem:** por decisão, coletamos só o `resumo` curto da listagem (não os
  278 detalhes). O conteúdo rico do detalhe fica para uma eventual **v2** — ver **D-AM-V2** abaixo
  (movida para [auli_scraper_pendências.md](auli_scraper_pendências.md) §5).
- **D-AM4 — público:** 3 rotas de perfil (`pessoa-fisica/juridica/orgaos-publicos`) com **sobreposição**
  (pf∩pj=98); `ocorrencias` = {público × classe} por pertencimento. **classe** = categoria de topo (19).
  `agendaveis` NÃO é público (a rota devolve os 278) — atributo, ignorado como faceta. **Duplicatas**
  publicadas (nome igual, `id` distinto: 5 pares) **mantidas** (fidelidade). Identidade = `id`.
- **D-AM5 — anomalia do portal:** o id **1436** aparece em uma rota de perfil mas não em `/todos`;
  a fonte de verdade é `/todos` (278) — o 1436 fica fora. Registrado.
- 278 serviços, 423 ocorrências, 3 públicos (PF 147 / PJ 210 / Órgãos 66). 9 testes. `ServicoRaw` direto.

### D-AM-V2 — descrição rica do detalhe (pendência aberta, NÃO feita)

Movida para [auli_scraper_pendências.md](auli_scraper_pendências.md) §5.

## 14. Entidade `pa` (SEFA-PA) integrada — ✅ **resolvida (15ª entidade)**

Fonte = catálogo estadual **paradigital** (API Prodepa/Spring), escolhida na descoberta (`docs/REGISTRO-scrapers.md#pa`);
o candidato `portal-digital` estava fora do ar (522) e o Joomla foi extinto.

- **D-PA-FONTE — API anônima:** `para-digital.sistemas.pa.gov.br/para-digital-service/portal`, tudo GET
  sem login. Multi-tenant por órgão: SEFA = **órgão 48**. `GET /orgao/48` → `[{id, nome}]` (listagem
  magra) → obriga o detalhe `GET /servico/{id}` (rico: finalidade, `etapaServicos`, `requisitoServicos`,
  contatos, tema, flags de público, `linkAcesso`). 34 serviços.
- **D-PA-ROBOTS — robots desconsiderado (decisão do mantenedor)** por ser conteúdo público (LAI), baixo
  volume. **Mitigações aplicadas no scraper:** UA institucional **`AuliBot/0.1 (+repo; email)`** (1ª
  entidade da frota a usá-lo, não o UA Firefox do kit), **cortesia ≥1s** entre GETs (sem paralelismo),
  cache agressivo (cada URL 1×; `--usecache` miss=erro), **nunca autenticar**. Na prática o paradigital
  libera por robots — a mitigação é preventiva.
- **D-PA-MODELO:** `ServicoRaw` direto; identidade = `id`; `descricao` = finalidade + "Como proceder"
  (etapas) + "Requisitos" + "Acesso" (linkAcesso); `classe` = `tema.descricao` (SEFA: tema único
  "Tributos e empresas"); `publico` via flags `cidadao/empresa/estado` (sobrepostos → 3 públicos,
  `ocorrencias` = público × classe); `link` = `paradigital.pa.gov.br/servico/{id}`; órgão "SEFA-PA".
  54 ocorrências (Cidadão 21 / Empresa 30 / Estado 3). 8 testes.
- **⏳ D-PA-ACERVO e D-PA-PORTALDIGITAL (abertas):** movidas para
  [auli_scraper_pendências.md](auli_scraper_pendências.md) §8 e §6.

> **07/11/2026 — fonte trocada (D-PASERV-1 = C):** os serviços vêm do catálogo `pis` do WordPress do site novo, mais os 3
> que só o paradigital tem — 130, público único "Serviços". [auli_scraper_pendências.md](auli_scraper_pendências.md) §22,
> [REGISTRO-scrapers.md#pa-servicos-pis](REGISTRO-scrapers.md#pa-servicos-pis).

## 15. Entidade `es` (SEFAZ-ES) integrada — ✅ **resolvida (16ª entidade)**

Fonte = `portal.es.gov.br` (SPA React sobre **X-Via**, MESMO stack do MT). O `conectacidadao`/
`guiadeservicos` do enunciado migraram/morreram (307 → portal.es.gov.br). Descoberta em `docs/REGISTRO-scrapers.md#es`.

- **D-ES-FONTE / D-ES-MOLDE-MT:** listagem por órgão = **`POST /v1/search`**
  `{query:"", groups:["CATALOG"], departmentSlug, from, size}`, **anônima**. SEFAZ =
  `departmentSlug "secretaria-de-estado-da-fazenda"` (via `GET /v1/department`). Molde MT: array JSON,
  conteúdo rico inline, invariante `únicos == resultTotal`, sem paginação (um `size` alto basta).
- **D-ES-MODELO:** identidade = `slug`; `descricao` = `description` (resumo) + `serviceLetterContent`
  (a carta, **HTML** → `html_to_text` com html5ever); `classe` = `category` (5); `link` =
  `portal.es.gov.br/servico/{slug}`; órgão "SEFAZ-ES".
- **D-ES-PUBLICO:** público = `targets` **normalizados** — o dado publicado traz `cidadao` **E**
  `Cidadão` (mesma pessoa, grafias diferentes) → colapsam num só "Cidadão" (senão duplicaria a
  ocorrência). Resultado: Cidadão 43 / Empresa 17 (sobrepostos). `agendável` = atributo, não público
  (alinhado ao AM).
- **D-ES-ROBOTS:** coberto por **D-PA-ROBOTS** (ES = 2º caso) — UA institucional AuliBot + ≥1s + cache;
  a API não bloqueia. Nenhuma autenticação (Acesso Cidadão intocado).
- 45 serviços, 60 ocorrências, 2 públicos. 8 testes. `ServicoRaw` direto. O X-Via do ES tem **48
  órgãos** sob a mesma API → **D-PA-ACERVO** ganha 2º caso (scraper estadual genérico serviria PA/Prodepa
  **e** ES/X-Via).

## 16. Entidade `ro` (SEFIN-RO) integrada — ✅ **resolvida (17ª entidade)**

Agência Virtual = SPA **Sydle ONE geração "conecta-360" (= molde PI, NÃO o CE)**. Descoberta em
`docs/REGISTRO-scrapers.md#ro`.

- **D-RO-FONTE:** shell em `agenciavirtual.sefin.ro.gov.br` (Bearer anônimo efêmero → re-extrair a cada
  rodada), API em `sydleone.sefin.ro.gov.br` (**tenant por host**, sem header de conta como o CE). App
  `servicedesk-embedded`. Listagem = **`GET _search`** (ES, `?_body=`) na classe de conteúdo
  `5cd32901…` (a MESMA do PI), filtrando o catálogo **"Serviços"** (`parent._id 662c1875…`). Escopo = só
  "Serviços" (194); "Temas" (42)/"Conteúdos" (28) informativos, fora (consistente com o CE).
- **D-RO-MODELO — Cenário A:** `tags` null e `classification` **403 anon** → público único "Serviços",
  classe "Geral". Identidade = `_id`; `link` = `agenciavirtual…/catalogo-servicos+{identifier}+{_id}`.
  Invariante `únicos == total ES`. UA institucional AuliBot (D-PA-ROBOTS preventivo).
- 194 serviços, 1 público. 8 testes.

### D-XX-SYDLE-COMPARTILHADO (aberta — a decisão de arquitetura mais importante)

Movida para [auli_scraper_pendências.md](auli_scraper_pendências.md) §9.

## 17. Entidade `to` (SEFAZ-TO) integrada — ✅ **resolvida (18ª entidade)**

Carta de Serviços em `servicos.to.gov.br` — **ASP.NET WebForms / IIS (HTML server-rendered)**, molde
HTML-scraping (como BA/RJ), NÃO SPA/JSON. Descoberta em `docs/REGISTRO-scrapers.md#to`.

- **D-TO-FONTE:** SEFAZ = órgão **`cod_empresa=37`**. Listagem (1 GET) `listar_servico.aspx?cod_empresa=37`
  → 45 serviços; identidade = `cod_assunto_documento_tipo`. Detalhe (1 GET/serviço)
  `servico_detalhado.aspx?cod=…` — conteúdo rico (padrão gov.br "Carta de Serviços") em spans com id
  ASP.NET estável (`ctl00_…_lbl*`), parseados por id via `scraper` (html5ever decodifica entidades) —
  mais robusto que os accordions aninhados.
- **D-TO-MODELO — Cenário B:** `descricao` = Conceituação + Como solicitar + Documentos + Custos + Prazo
  (seções não-vazias, ~1,1 KB mediana). **público** = `lblTipoRelacionamento` (vocabulário fixo
  concatenado — Cidadão/Empresa/Órgão Público/Servidor; parse longest-first p/ "Órgão Público" não virar
  dois). **classe** = `lblTxtServicoGrupo`. `ocorrencias` = público × classe. `link` = a página de
  detalhe. UA institucional AuliBot + cortesia 500ms (D-PA-ROBOTS, 3º caso; robots.txt = 404).
- 45 serviços, 79 ocorrências, 4 públicos (Cidadão 35 / Empresa 38 / Órgão Público 5 / Servidor 1),
  2 classes. 8 testes. Portal multi-órgão → **3ª ocorrência de D-PA-ACERVO** (mas em ASP.NET/HTML, não
  JSON — parametrização menos direta que PA/ES).

## 18. Entidade `ma` (SEFAZ-MA) integrada — ✅ **resolvida (19ª entidade)**

Portal SGC (`portal-sgc.sefaz.ma.gov.br`) = **SPA Angular + API REST Spring Boot** (`/sgc/api`).
Descoberta em `docs/REGISTRO-scrapers.md#ma`.

- **D-MA-AUTH — anônima (molde GO):** o front loga com **credenciais PÚBLICAS baked no bundle**
  (`{id_cliente:"41", senha:"<bcrypt>", portal:true}` → `POST /sgc/api/login` → `{authtoken}`); token no
  header **`AuthorizationPortal`** (não `Authorization`). **Não são segredo** (servidas a todo visitante)
  — comentário no código p/ scanners (lição GO). Re-login a cada rodada (JWT efêmero).
- **D-MA-CATALOGO:** `GET /portal/servicos` com filtros obrigatórios (`flgPublicado=true&flgLocal=PORTAL&notOutros=false&page&pageSize`)
  → `{items, total}` (38). Descrição rica = `GET /portal/conteudos/{idConteudo}` (HTML→texto; 27 têm, 11
  link-only). JSON é UTF-8. Guard = `total` (invariante `únicos == total`).
- **⚠️ D-MA-TLS (gotcha novo):** o servidor manda **cadeia incompleta** (só a folha; falta o
  intermediário GlobalSign GCC R3). curl/ureq/rustls rejeitam; browser passa via AIA. Fix: **embutir o
  intermediário como trust anchor** (`RootCerts::new_with_certs`) — rustls padrão, SEM native-tls (cipher
  moderno). Difere do BA (native-tls por CBC). Se o cert for reemitido por outro intermediário, o
  handshake falha e avisa.
- **D-MA-MODELO:** `público` = `flgTipoServico` (COMPANY/CITIZEN/PUBLIC_AGENCY/CERTIFICATE →
  Empresa/Cidadão/Órgão Público/Certidões); `classe` = "Geral" (portal não usa categoria). `link` =
  `linkExterno` ou página de conteúdo. Identidade = `id`.
- 38 serviços, 38 ocorrências, 4 públicos. 6 testes.

## 19. Entidade `ap` (SEFAZ-AP) integrada — ✅ **resolvida (20ª entidade)**

Portal `www.sefaz.ap.gov.br` = **SPA Angular (FUSE)**. Descoberta em `docs/REGISTRO-scrapers.md#ap`.

- **D-AP-FONTE — catálogo hardcoded no bundle JS:** a página `#/categorias/{cat}/{servico}` mostra
  descrição rica, mas **nenhuma API dispara** — os dados são arrays `mock*` embutidos no chunk lazy
  `categorias_routes`, renderizados em runtime. O HTML servido é o shell vazio (pegar do DOM exigiria
  headless por página; ~50 renders). Pegamos do JS: **headless-free**. As chaves `route`/`titulo`/
  `descricao` **não são minificadas** → parse estável; só o **hash do chunk muda por deploy**.
- **D-AP-CHUNK — descoberta do hash:** shell → `runtime.<hash>.js` → mapa `"<CHUNK_NAME>":"<hash>"` →
  `<CHUNK_NAME>.<hash>.js`. Parse (regex) por categoria (`const mock<X> =`) casando
  `route → introducao.titulo → introducao.descricao`; `descricao` é template literal HTML → `html_to_text`.
- **D-AP-MODELO:** 5 categorias = **classe** (Cadastro/ICMS/ITCMD/Regime Especial/Veículos); público
  único "Serviços"; `link` = `…/#/categorias/{slug}/{route}`; identidade = link. `introducao.descricao`
  já traz "o que é" + Quem Pode Utilizar + Setor + Tipo. v2 possível: `documentos`/`requisitos`/`legislacao`.
- **Fragilidade:** é a fonte mais frágil da frota (parse de JS webpack). Se o `mock*` mudar de forma
  (chaves minificadas, virar API), o parse quebra; o guard de contagem (piso 44) avisa.
- 49 serviços, 1 público. 4 testes. `ServicoRaw` direto.

## 20. Entidade `ac` (SEFAZ-AC) integrada — ✅ **resolvida (21ª entidade)**

Portal `sefaz.ac.gov.br` = **WordPress + Elementor** (HTML server-rendered). Descoberta em `docs/REGISTRO-scrapers.md#ac`.

- **D-AC-FONTE:** `wp-json` = 404 (sem REST). A **Carta de Serviços** (`?page_id=6732`) lista **17
  serviços** em cards por categoria (Geral / Notas Fiscais / Cadastros / IPVA); cada card → post
  (`?p=NNNNN`) com descrição rica. Parse (regex) da Carta + `scraper` no detalhe: o corpo está em
  `.elementor-widget-theme-post-content` (1× por post) — **removendo `<style>`/`<script>`** (o Elementor
  injeta CSS inline no container; sem remover, a descrição vem poluída de CSS).
- **⚠️ D-AC-TLS:** o servidor manda o intermediário ERRADO (Sectigo RSA OV antigo) faltando o **R36**
  (emissor real do leaf) → nem sistema nem Mozilla/rustls fecham. Fix: embutir o R36 como trust anchor
  no rustls (`RootCerts::new_with_certs`), como o MA. (Diferente do MA, onde faltava o intermediário;
  aqui o servidor manda o intermediário ERRADO.)
- **D-AC-MODELO:** classe = categoria (Geral 6 / Notas Fiscais e Documentos Eletrônicos 3 / Cadastros 4 /
  IPVA 4); público único "Serviços"; `link` = `…/?p={post}`; identidade = o post. Robots desconsiderado
  (decisão do usuário; UA AuliBot).
- 17 serviços, 4 classes. 4 testes.

## 21. Entidade `df` (SEFAZ-DF) integrada — ✅ **resolvida (22ª entidade)**

Portal da Receita/SEEC-DF: **Carta de Serviços em ColdFusion** (`receita.fazenda.df.gov.br/aplicacoes/CartaServicos/`).
Descoberta em `docs/REGISTRO-scrapers.md#df`.

- **D-DF-FONTE:** **qualquer** `listaSubCategorias.cfm?...` (independente dos params) embute a **árvore
  inteira** do catálogo como objeto JS — subcategorias → `{'item':[{'url':'…servico.cfm?…','desc':'Título'}]}`.
  Logo **1 fetch** enumera os **472** serviços; cada `servico.cfm` traz descrição rica num **accordion**
  (`div.panel-body`). Parse (regex) dos tuplos `url`/`desc`; classe = chave-pai imediata (subcategoria,
  142 distintas). `index.cfm`/`/` = 404/erro CF (não existem). Sem headless.
- **⚠️ D-DF-WAF (JA3):** o host **reseta a conexão do `ureq`** (rustls/native-tls: `Connection reset by
  peer`) mas responde **200 ao `curl`** com o mesmo UA/URL → allowlist por fingerprint TLS, **igual ao
  GO** (§11). Toda a coleta via `kit::http::get_via_curl` (subprocess curl; requer `curl` no PATH). A
  cadeia de certificados fecha (curl `ssl_verify_result=0`); o bloqueio é do ClientHello do ureq.
- **D-DF-MODELO:** público = `codTipoPessoa` (Cidadão 6/22 = 168; Empresa 7/8 = 304); classe =
  subcategoria; `link` = URL absoluta do `servico.cfm` (única por serviço); identidade = `codServico`
  (0 serviços multi-subcategoria → 1:1). `ServicoRaw` direto.
- 472 serviços, 142 classes, descrição rica (~893). 4 testes.

## 22. Entidade `rn` (SEFAZ-RN) integrada — ✅ **resolvida (23ª entidade)**

Portal `www.sefaz.rn.gov.br` = **WordPress + SPA React**; a UVT (`uvt.sefaz.rn.gov.br`) é app
AngularJS/IIS transacional. Descoberta em `docs/REGISTRO-scrapers.md#rn`.

- **D-RN-FONTE:** o RN **não tem uma Carta de Serviços descritiva**. O único catálogo estruturado é o
  CPT **`servicos`** da WP REST (`/wp-json/wp/v2/servicos`, **15 cards**): `title` + `acf.categories`
  (classe) + `acf.link` (destino), **sem corpo próprio**. A UVT é transacional (login/emitir), sem
  catálogo público (`usuarios-api` sem swagger, `/api/servicos`=404) → fora de escopo.
- **D-RN-MODELO (decisão B do usuário):** montar os 15 cards e **enriquecer** os que apontam para um
  post (`/postagem/<slug>/`) buscando o corpo no ACF **`Matéria`** (o `content.rendered` desse tema é
  `null`); os demais (UVT/SEI externos, ou `acf.link=false`) ficam com descrição vazia. **5/15 ricos.**
  `titulo`/`Matéria`/categoria vêm com entidades HTML → `html_to_text`. `link` = `acf.link`
  (absolutizado se relativo; permalink quando `false`); identidade = link; público único; classe =
  categoria WP. `ServicoRaw` direto, UA AuliBot.
- **D-RN-ACERVO (aberta):** movida para [auli_scraper_pendências.md](auli_scraper_pendências.md) §7.
- 15 serviços (5 ricos), 4 classes. 4 testes.

## 23. Entidade `pb` (SEFAZ-PB) integrada — ✅ **resolvida (24ª entidade)**

Carta de Serviços em **PHP** (`cartaservico.sefaz.pb.gov.br`; o portal institucional
`www.sefaz.pb.gov.br` é Joomla). Descoberta em `docs/REGISTRO-scrapers.md#pb`.

- **D-PB-FONTE:** `servicos.php` = accordion aninhado (categoria → público → subcategoria → serviço) com
  links `saibamais.php?id=N` (**101 serviços**; cada id aparece **2×** — árvores por público → dedup por
  id). Cada `saibamais.php?id=N` = ficha rica com pares `<h3>Rótulo:</h3><h6>Valor</h6>`. Sem headless.
- **D-PB-MODELO (molde TO/DF):** `titulo` = `title=` do `inputbutton01`; `descricao` = os pares (menos o
  Público-alvo) + "Acessar o serviço: {URL}" (URL do `redireciona('id','URL')`, decodificada — o onclick
  às vezes vem com `&amp;amp;` duplo-encodado → html_to_text + colapsar `&amp;`); campos "-" descartados.
  **público** = campo "Público-alvo" da ficha (Cidadão/Empresa, per-serviço, pode ser ambos); `classe` =
  subcategoria imediata da listagem (botão de accordion mais próximo ≠ rótulo de público); `link` =
  `saibamais.php?id=N` (identidade). `ocorrencias` = público × classe. ureq OK (sem gotcha JA3).
- 101 serviços, 164 ocorrências, 51 classes, descrição rica (~1584). 4 testes.

## 24. Entidade `al` (SEFAZ-AL) integrada — ✅ **resolvida (25ª entidade)**

A SEFAZ-AL não tem portal próprio: serviços no **Portal Alagoas Digital** (API REST pública "Dados
Abertos", sem auth). Descoberta/validação em `docs/REGISTRO-scrapers.md#al`.

- **D-AL-FONTE:** `organs.json` (deriva o UUID da SEFAZ: `acronym=SEFAZ` + `nature=Estadual`, 1 match) →
  `services.json?organ_id={UUID}` (stubs) → `services/{id}.json` (detalhe rico). `robots.txt` libera
  tudo (`Disallow:` vazio) — D-AL-2 trivial, sem disregard. Sem headless.
- **D-AL-GUARDA (lição CE):** não hardcodar 60 nem o UUID; ler o tamanho da lista em runtime; bail se
  vazia; **guarda de coerência** `organ==UUID` em todo stub (senão o filtro falhou); cache só após guardas.
- **D-AL-MODELO:** `titulo`=`name`; `descricao`=`description`+prazo+etapas(canais)+requisitos+outras
  (HTML→texto); **público** = `audiences[]` (vocab controlado — **corrigido na validação:** NÃO
  `applicants[].type`, que é texto livre com 35+ valores); `classe` = `categories[]` (grosso: ~tudo
  "Economia e Finanças"); `link`=`url`; `ocorrencias`=público×classe.
- **Gotchas confirmados na validação:** `active` string↔bool (organs vs detalhe) → `serde_json::Value`;
  `requirements`/`estimated_time.min|max` **nuláveis**; enum `providing_channels[].type` =
  {WEB,TELEFONE,APLICATIVO-MOVEL,E-MAIL} (não o chutado PRESENCIAL/EMAIL/APP) + fallback; textos com tags
  **entity-encodadas** (`&lt;b&gt;`) → strip antes E depois do decode; público fallback = **"Contribuinte"**
  (não "Serviços": slug `servicos` colidiria com o arquivo agregado `al-servicos.json`).
- **D-AL-1 (escopo SEFAZ-only, aberta):** movida para [auli_scraper_pendências.md](auli_scraper_pendências.md) §8.
- 60 serviços, 166 ocorrências, 7 públicos, 3 classes, descrição rica (~1030). 6 testes.

## 25. Entidade `se` (SEFAZ-SE) integrada — ✅ **resolvida (26ª entidade)**

Portal SharePoint 2013 (molde do PE), mas a Carta é uma **única página HTML**. Descoberta em
`docs/REGISTRO-scrapers.md#se`.

- **D-SE-FONTE:** a Carta de Serviços é `SitePages/servicos_cidadao.aspx` (~890 KB, Bootstrap accordion,
  **91 painéis**), chegada pelo menu SERVIÇOS → CARTAS DE SERVIÇOS. **1 GET**, sem detalhe por serviço.
  Becos descartados: "Servicos Importantes" (lista SP de 12 atalhos), "Biblioteca de Servicos" (library
  de PDFs/ZIPs por tema), `servicos_empresa.aspx` (404).
- **D-SE-MODELO:** `titulo` = heading (`<a href="#{id}">▾ Título</a>`, `id` = identidade); `descricao` =
  `panel-body` (campos `<strong>Rótulo:</strong> valor`), cortado no próximo `panel-heading` (evita vazar
  com `<div>` aninhado) + cap 2500 (1 painel do ITCMD tem ~22 KB); **público único "Serviços"**; `classe`
  = tema do `accordion_<tema>` que contém o painel (DFe/ICMS/ITCMD/IPVA/Simples/Contencioso/Cadastro;
  standalone antes do 1º tema → "Serviços Gerais"); `link` = `…#{id}`.
- **⚠️ D-SE-REDE:** o `ureq` falha com `unexpected end of file` na página de 890 KB (o SharePoint fecha a
  conexão de um jeito que o rustls rejeita, o curl tolera) → coleta via `kit::http::get_via_curl` (curl
  no PATH), como GO/DF — mas por **EOF**, não por JA3.
- **Raw string Rust:** o `href="#id"` contém `"#`, que fecha `r#"…"#` cedo → usar `r##"…"##` nas regex/
  fixtures que contêm âncoras.
- 91 serviços, 8 classes, descrição rica (~900). 4 testes.

## 26. Entidade `rr` (SEFAZ-RR) integrada — ✅ **resolvida (27ª entidade)**

Portal `www.sefaz.rr.gov.br` = site custom sem catálogo server-rendered. Descoberta em `docs/REGISTRO-scrapers.md#rr`.

- **D-RR-FONTE:** o nav só tem Ouvidoria/Transparência/Downloads; os serviços são apps GeneXus/SIATE em
  `portalweb.sefaz.rr.gov.br` (sem landing "Central de Serviços", tudo 404). MAS o `script.js` da home
  embute `const apps = [{category, title, description, href}, …]` (molde AP) — catálogo estruturado com
  descrição curta. **20 entradas → 16 hrefs distintos** (4 em `cidadao` E `empresa`).
- **D-RR-MODELO:** parse (regex) do array; `titulo`=`title`; `descricao`=`description` (curta ~97, teto da
  fonte); **público**=`category` (Cidadão/Empresa); `classe`="Serviços"; `link`=`href` (identidade, dedup
  acumulando o outro público). O FAQ (`faq-chat.php`) é matcher, não catálogo → fora de escopo.
- 16 serviços, 20 ocorrências (Empresa 14 / Cidadão 6), 2 públicos. 3 testes.

## 27. Resíduos das TAREFAs concluídas — os `TAREFA-*.md` foram apagados (2026-07-25, 08/08, 09/08)

As cinco especificações abaixo foram entregues e mergeadas, e os arquivos saíram da raiz do repo.
Esta seção guarda **só o que não está no código**: o que ficou em aberto, e os pontos em que a spec
divergia da implementação final. Onde houver divergência, **o código é a verdade** — a spec ficou
congelada no plano.

> **Se você chegou aqui vindo de um doc-comment:** o código cita as TAREFAs pelo nome
> (`TAREFA-SERVICOS-MD`, `TAREFA-FAQS-MD`, `TAREFA-FAQ-PR`, `TAREFA-EXTRACAO`, `TAREFA-CANONIZADOR`)
> em ~20 lugares. Os arquivos não existem mais — **é esta seção que os substitui**. As citações são
> linhagem deliberada, não links quebrados.
>
> **Segunda leva, apagada em 08/08/2026.** Mesmo tratamento, mas com um ponteiro melhor: cada uma
> tem o número do PR, e a mensagem de merge dele carrega o raciocínio. `TAREFA-TARF-SCRAPER`
> (#127), `TAREFA-FORMATO-MD` (#128), `TAREFA-MARCADORES` (#129), `TAREFA-DOCUMENTO` (#132/#133/#134)
> e `TAREFA-CONFIG` (#135). O `PEDIDO-verificacoes-TARF` saiu por outro motivo: as três perguntas
> dele foram respondidas pela implementação. A arquitetura que a `TAREFA-DOCUMENTO` entregou está
> descrita em [docs/auli_code.md](docs/auli_code.md) §3.13 — não aqui.

### TAREFA-SERVICOS-MD (PR #107) e TAREFA-FAQS-MD (PR #108) — ✅ entregues

Serviços e FAQs viraram árvores `.md` (`data/<id>/docs/{servicos,faqs}/*.md`), a FONTE do
`auli update`, irmãs da de pareceres. As 27 entidades migraram na campanha de jul/2026 — cada
migração exigiu **re-raspar**, porque a árvore deriva do snapshot e as entidades materializadas antes
dessa fronteira não tinham um (daí o `migrar-arvore-servicos.sh`, hoje [scripts/tools/atualizar-servicos.sh](scripts/tools/atualizar-servicos.sh)).
A campanha rendeu um efeito colateral: 13 das 25 entidades voltaram com o catálogo corrigido, porque
os portais tinham mudado desde a coleta anterior.

**✅ Fechado em 02/08/2026 — os dois fallbacks de transição (D9) saíram do
[update.rs](auli-server/crates/auli-cli/src/update.rs).**

1. **`servicos`** — o portal do Amapá voltou (200) e o `scripts/tools/atualizar-servicos.sh ap` (então
   `migrar-arvore-servicos.sh`) migrou a última entidade: 49 serviços em `data/ap/docs/servicos/`.
   O gate do diff passou limpo — todos os artefatos de `raw/` idênticos ao backup, ou seja, o portal
   não mudou desde a coleta de 06/07 e a migração foi só troca de fonte.
2. **`faqs`** — o ramo já era inalcançável e o aviso, enganoso: imprimia `⚠️ <id>: sem árvore
   docs/faqs` em toda rodada, recomendando um `process` que não tinha o que produzir (só o RS tem
   FAQs, e o RS já tinha a árvore).

Com os dois fora, `auli update` lê **só** as árvores `docs/<kind>/*.md`; coleção sem árvore é
pulada em silêncio. A flag `--source`, que existia para apontar o JSON legado em `raw/`, saiu junto
— ficou sem leitor. Os hashes do pack do `ap` antes e depois da remoção são idênticos
(`3b956d3ec3238ac7` / `docs_hash 22ffb1e65d91211e`): nada do que é produzido mudou.

### TAREFA-FAQ-PR (PR #109) — ✅ entregue

A key de embedding das FAQs passou de `breadcrumb + pergunta` para `assunto + P: pergunta + R: resposta`
(`compose_faq_text_to_embed`). `STRATEGY_VERSION` **resetado 4 → 1** (D-FAQPR-7), todas as entidades
re-vetorizadas, smoke aprovado em 2026-07-25: o top-1 de _"quero emitir certidão de regularidade
fiscal"_ é uma FAQ cujo breadcrumb diz `2. IPVA ou Veículos` — pela fórmula antiga o contexto
indexado apontava para o lado errado. É o caso exato que a TAREFA existia para resolver.

**Duas decisões da spec foram superadas na execução:**

- **D-FAQPR-5 revogada.** A spec proibia truncamento silencioso e mandava erro alto agregado. Decisão
  do mantenedor: **truncar em 8192 tokens + avisar**, nomeando os `.md` afetados (`avisar_faqs_truncadas`).
  Hoje nenhuma FAQ chega perto do teto.
- **D-FAQPR-4 superada.** O estimador `chars/4` deu lugar ao **tokenizer real** do fastembed
  (`Embedder::conta_tokens`), e `EMBED_MAX_TOKENS` subiu para **8192** (o `max_length` era 512).

**Aberto:** `data/eval/faq_pr_consultas.txt` — 32 consultas reais colhidas dos `logs/`, 22 delas
rotuladas com fragmentos aceitáveis. É o insumo dos harnesses
`crates/auli-cli/tests/{ab_faq_pr,ab_pool}.rs`, e mora **só em disco**: `data/*` é gitignored. O
conjunto rotulado custou trabalho manual (pooling estilo TREC) e não sobrevive à perda da máquina.
Já **encerrado:** não existe mais nenhum manifesto `strategy_version: 4` — a janela de rollback do
P6.3 fechou.

### TAREFA-EXTRACAO + TAREFA-CANONIZADOR (PRs #104–#106) — ✅ entregues, **só no RS**

Pipeline do knowledge graph em três subcomandos do `auli-collections`: **`extrair`** (LLM, one-shot)
→ **`canonizar`** (determinístico) → **`grafo`** (determinístico). Números reais do RS:
372/372 pareceres extraídos com **zero falhas** (`erros.jsonl` nem chegou a existir); **1.894
ocorrências** de dispositivo colapsadas em **719 chaves canônicas**; `grafo.json` com 113 nós
(97 dispositivos + 16 temas).

**Spec desatualizada:** o D7 da EXTRACAO fixava `max_completion_tokens = 2048`. O valor real é
**16384**, com resgate `reasoning_effort: low` no retry — com 2048 o gpt-oss entrava em runaway de
reasoning e estourava o teto sem emitir o JSON.

**Aberto:**

- **Cauda dura: 431 das 1.894 ocorrências (22,7%)** ficaram `canonizavel: false`, dentro da previsão
  de ~25% da spec. O grosso é **anáfora** (`§ 4º do referido artigo 31`), que por construção não se
  resolve sem o corpo do parecer — a v2 das regras precisaria de contexto, não de mais regex.
- **Vocabulário controlado de temas** — declarado fora de escopo nas duas TAREFAs e nunca feito. É o
  que falta para os temas virarem faceta confiável no grafo, em vez de texto livre do LLM.
- **Outros estados** — a tabela de aliases de norma (K5) é hardcoded em `ricms-rs`. Rodar SC/PR/SP
  exige a tabela do regulamento de cada um; o resto do pipeline generaliza.

### TAREFA-LOG-DA-PERGUNTA (PR #136) — ✅ entregue, apagada em 09/08/2026

O ícone no chat que abre o log de auditoria daquela resposta. **As seis decisões `D-LOG-1..6` são
citadas em ~10 lugares do código** (`rag.rs`, `mcp.rs`, `api/handlers/log.rs`, `api/mod.rs`,
`tests/log_api.rs`) — as citações são linhagem, não links quebrados, e o raciocínio de cada uma está
no doc-comment do ponto que a implementa. O resumo:

- **D-LOG-1 — UUID v7 no nome do arquivo**, gerado dentro do `log_question`, nas duas faces (chat e
  MCP). Foi revisto durante a execução: era v4. O v7 carrega o timestamp em ms nos 48 bits mais
  significativos, então o nome ordena cronologicamente **até o milissegundo**. Custa entropia (74
  bits contra 122) — irrelevante para uma capability, e o instante que ele revela já está no nome.
  Logs antigos ficam sem UUID e não são linkáveis; nenhuma migração retroativa.
- **D-LOG-2 — a gravação passa a ser não-fatal.** Descoberto durante a execução que **o chat
  FALHAVA por causa do log**: o `rag.rs` fazia `log_question(…)?` e o handler convertia o `Err` em
  texto de resposta — com o disco cheio, o usuário recebia "Permission denied (os error 13)" como se
  fosse a resposta, depois de o LLM já ter rodado. MCP e `/v1/retrieve` ficaram fora do escopo.
- **D-LOG-3 — `GET /v1/log/{uuid}`.** A validação estrita do formato UUID **é** a defesa contra path
  traversal, por construção: entrada que não é UUID é 400, sem sanitizar caminho. Não existe rota
  que liste, conte ou enumere. O 404 usa a MESMA mensagem para nunca-existiu e para podado pela
  retenção, sem vazar qual dos dois.
- **D-LOG-4/5 — o conteúdo é mostrado COMO ESTÁ**, inclusive o par pergunta original / anonimizada.
  Mostrar o mascaramento funcionando é privacidade visível, não vazamento: o leitor é o próprio
  autor da pergunta.
- **D-LOG-6 — retenção inalterada.**

**A colisão que a D-LOG-1 consertou de tabela.** O nome do log tinha resolução de SEGUNDO e o
arquivo era aberto em `append`: duas perguntas no mesmo segundo viravam **um arquivo com dois
registros**, podendo intercalar sob `O_APPEND`. Sem o conserto, a rota nova serviria a pergunta e a
PII de outra pessoa. O teste `rag.rs` que fixa isso aponta para cá.

**Aberto:** nada. O portão humano (L3) passou em 09/08/2026.

---

## 28. Dívida de formatação zerada + guarda no CI — ✅ resolvida (2026-07-25)

**O sintoma:** rodar `cargo fmt` num crate qualquer reformatava código alheio e enchia o diff de
ruído. **A causa não era config:** os 36 crates são edition 2024 na mesma toolchain, e o único
`rustfmt.toml` do repo (em `auli-collections`) continha apenas os defaults escritos por extenso — mas,
por ser a única config, fazia aquele crate divergir dos outros 35. O código simplesmente **nunca
tinha sido formatado**: `cargo fmt --all -- --check` acusava **723 divergências / ~10 mil linhas**.

Foi testado se dava para evitar a reformatação alinhando a config ao estilo já escrito:
`use_small_heuristics = "Max"` derrubava para 438 hunks, mas as divergências restantes **invertiam de
direção** (o rustfmt passava a querer colapsar cadeias que o código quebrou). O código era
inconsistente consigo mesmo ⇒ não havia config que zerasse; qualquer saída passava por uma
reformatação em massa.

**Decisão: defaults do rustfmt, sem `rustfmt.toml` nenhum** — o padrão do ecossistema, que qualquer
editor com format-on-save reproduz sem configurar nada. Commit `95938f5` (114 arquivos,
`+4088/-1136`, só formatação; 430 testes verdes antes e depois, e os 6 warnings do clippy conferidos
como preexistentes contra o HEAD anterior). O `.git-blame-ignore-revs` (`79048f9`) faz o `git blame`
atravessá-lo — o GitHub honra sozinho; localmente, uma vez por clone:
`git config blame.ignoreRevsFile .git-blame-ignore-revs`.

**Guarda:** [.github/workflows/fmt.yml](.github/workflows/fmt.yml) roda `cargo fmt --check` em PR e
push. Barato pelo mesmo critério do `scraper-boundary`: o rustfmt parseia, não compila (nada de
fastembed/ort).

**⏳ Risco em aberto — deriva de versão do rustfmt.** Não existe `rust-toolchain.toml`: a máquina do
o desenvolvimento local usa 1.96.0 stable e o runner do GitHub usa a stable que estiver instalada nele. O rustfmt é
estável entre versões, mas se algum dia o CI acusar divergência que não reproduz local, a causa é
essa — e o remédio é pinar a toolchain (o que também tornaria o build reprodutível, decisão maior que
afeta todo mundo, por isso não foi feita agora).

---

## 29. Página **Sobre**: duas afirmações falsas — ✅ **resolvidas (2026-08-02)**

O commit `509a021` atualizou [about.md](auli-frontend/public/about.md) e removeu duas alegações
mortas da lista de tecnologias — **ChromaDB** e **Ollama**, aposentados quando a busca passou a ser o
crate `vector-store` embutido e os embeddings o BGE-M3 via fastembed, ambos in-process. Sobraram
outras duas, da mesma família, registradas abaixo.

> **Resolvidas pelo mantenedor em 2026-08-02.** A linha do JWT foi retirada. A seção Privacidade foi
> reescrita em torno do que é verdadeiro e verificável: a Auli **não identifica quem pergunta** (sem
> cadastro, cookie de rastreamento ou IP em disco), **registra a pergunta como escrita** — com o
> aviso explícito de que dado pessoal digitado pelo usuário fica gravado — e **mascara CPF/CNPJ/
> telefone/e-mail antes de qualquer chamada ao provedor do modelo**. A promessa genérica de "sem
> coleta de dados pessoais" saiu: ela induzia exatamente o comportamento contra o qual parecia
> proteger. O gatilho da revisão foi a inclusão do MCP no log de auditoria, que tornou o texto
> antigo ainda mais distante do comportamento real.

**1. "Autenticação JWT (RS256)" — não existe.** `grep -rl "jsonwebtoken\|RS256"` no workspace
inteiro (`.rs`, `.toml`, `.ts`, `.tsx`) devolve **zero**. O que protege o servidor hoje é rate
limiting — o próprio (`api/ratelimit.rs`) mais o do Cloudflare —, e o item **D-MCP-9** desta mesma
página já registra "hoje sem autenticação: é conteúdo público e somente-leitura". Herança de uma
arquitetura anterior, igual ao ChromaDB.

**2. A seção Privacidade promete mais do que o sistema entrega.** Ela afirma que o sistema registra
"apenas a pergunta e a resposta gerada — sem ... coleta de dados pessoais". Isso conflita com a
doutrina do log fechada em 2026-07-25 (§7.0 do `docs/auli_operations.md`): o log de auditoria é
**deliberadamente íntegro** e guarda a pergunta crua e a resposta restaurada. Na auditoria dos 118
arquivos, **3 tinham PII do usuário** na pergunta e 1 na resposta. Se a pessoa digita o CNPJ, ele vai
para o disco.

Esta segunda **já estava mapeada** em [docs/auli-anon_pendencias.md](docs/auli-anon_pendencias.md) ("Aba
'Sobre' (frontend). Não prometer 'dados 100% anônimos'"), com a redação sugerida — que é verdadeira
e continua favorável, porque descreve a fronteira que o `auli-anon` de fato protege:

> identificadores estruturados (CPF, CNPJ, telefone, e-mail, …) são mascarados automaticamente antes
> de sair do processo

O disclaimer de IA que o mesmo commit acrescentou (rodapé do chat + seção "Aviso importante") cobre
**variação e imprecisão da resposta**, que é outro eixo — não substitui nenhuma das duas correções
acima.

---

## 31. `update` incremental — FEITO E FECHADO (2026-08-10)

> **As catorze decisões (`D-INC-1..14`) estão resumidas na §3.6.1 do
> [auli_code.md](auli_code.md#361-formato-2-do-pack-e-update-incremental--as-catorze-decisões-d-inc-).**
> A `TAREFA-UPDATE-INCREMENTAL.md`, que era a especificação vigente, foi removida em 12/08/2026
> depois de executada (PRs #139–#143) — texto integral no git. Ela mandava sobre o estudo de 09/08
> onde os dois divergiam. O resumo abaixo continua valendo como contexto, com as duas conclusões que
> caíram marcadas no lugar.
>
> **Encerrada em 10/08/2026. Nenhuma fase aberta.**
>
> - **Fase 1 — feita e no ar** (PR #139). O `id` do pack é o `doc_path`, cada record carrega o
>   `key_hash` da key que o vetorizou, a escrita é atômica e ordenada, e o `pack_format` é validado
>   no boot. As 27 entidades foram regeneradas: **48.408 vetores idênticos aos anteriores**, um a um.
> - **Fase 2 — CANCELADA.** O pré-flight mediu 27/27 entidades em sincronia, e sem divergências a
>   migração não comprava nada sobre re-embeddar. O registro vivia em `TAREFA-FASE-2-MIGRACAO.md`,
>   removida em 12/08/2026 com as demais TAREFAs executadas — está no git.
> - **Fases 3 e 5 — feitas** (PR #140), no mesmo pacote: a 5 é a guarda que invalida o cache quando a
>   identidade de embedding muda, e entregá-la depois deixaria uma janela em que o cache existe sem
>   ela. O `key_hash` deixou de ser um resíduo gravado e não lido — é ele que decide, documento a
>   documento, o que é re-vetorizado.
> - **Fase 4 — feita** (PR #141): o `auli update` escreve um log de órfãos e **nunca remove**; apagar
>   exige `auli remover`, subcomando e não flag, que aplica `aprovados ∩ órfãos_atuais`. A
>   implementação corrigiu a própria especificação: o subcomando **consome** o log em vez de
>   regenerá-lo, porque o log É a aprovação — reescrevê-lo com os não aprovados devolveria ao arquivo
>   as linhas que o humano apagou, e a próxima rodada as leria como "sim".
>
> **⚠️ O ganho real corrige o número projetado abaixo.** Medido nas duas entidades, com o pack
> resultante byte-idêntico ao de produção: `sc` 279 s → **9,6 s** (29×) e `rs` 4.291 s → **297 s**
> (14,5×). Não é "segundos", como a projeção sugeria: serviços e faqs são re-vetorizados toda rodada
> por doutrina (D-INC-8) e formam um piso de 2.533 registros no RS. O que o incremental elimina é o
> TARF — 22.476 acórdãos que custavam ~70 minutos e passam a custar zero quando nada mudou.

O custo **não está em embeddar devagar, está em re-embeddar o que não mudou**.

O throughput do embedder satura em **~6 texts/s** e é insensível a hardware: medido de 1 a 32
threads, de 8 para 24 (o triplo dos núcleos) compram-se 17%, e com 32 piora — existe um componente
serial/limitado por memória que núcleo nenhum atravessa. Paralelismo entre PROCESSOS também não
escapa: 4×6 threads deram 4,6 texts/s agregados, pior que 5,3 de um processo com 24. Consequência
grátis: `EMBED_THREADS=8` entrega ~85% do throughput com um terço dos núcleos.

**O problema.** O `update` é `Writer::reset` + `upsert` por coleção (`update.rs`, ~linha 369). Toda
execução re-vetoriza a entidade inteira do zero. Chegaram 40 pareceres novos em SP? Os 15.605 são
re-embeddados. A ~6 texts/s medidos, isso são **~46 min** para produzir ~40 vetores inéditos.

Um update incremental faria o caso típico cair para **segundos**. É ganho de duas ordens de
grandeza — e, pela saturação acima, nenhum hardware chega perto disso.

**Por que o `reset` existe** — e é aqui que mora o trabalho de verdade. Não é preguiça: os ids são
**posicionais**, `id-1..id-N` atribuídos pela ordem alfabética da árvore. Inserir um documento no
meio desloca o id de todos os seguintes, e sem o `reset` sobrariam órfãos `id-(N+1)..`. O `upsert`
já substitui por id (`vector-store/src/write.rs:45`); o que falta é o id ser **estável**.

**Esboço** — **os três já foram decididos** na TAREFA (`D-INC-1`, `D-INC-2` e `D-INC-9`/`D-INC-10`);
fica como história de onde a decisão saiu:

1. **Id estável e derivado do conteúdo.** O candidato natural já existe: o `mddoc::slug` usado na
   materialização e no `doc_path` dos pareceres. Trocar `id-N` pelo slug torna o id independente de
   posição, e o `reset` deixa de ser necessário.
2. **Saber o que mudou sem embeddar.** Guardar por registro o hash do `text_to_embed` (a key, não o
   documento — é a key que determina o vetor). Diferença de hash ⇒ re-embeddar; igual ⇒ reaproveitar
   o vetor que já está no pack.
3. **Remoções.** Documento que sumiu da árvore = id presente no pack e ausente no disco; hoje o
   `reset` resolve por construção, no incremental vira um diff explícito de conjuntos de id.

> ### Estudo de 09/08/2026 — o esboço acima virou proposta, e duas coisas mudaram
>
> O **`ESTUDO-identidade-e-update-incremental.md`** — removido em 12/08/2026 por estar superado, e
> com várias conclusões corrigidas depois; recuperável pelo git — mediu a árvore inteira (48.408 documentos) e fechou as três perguntas abertas do esboço. O que
> vale ler lá está resumido aqui; o que **contradiz** esta seção está marcado.
>
> **A identidade é o `doc_path`, e não a URL.** A pergunta que motivou o estudo era se a URL serviria
> de chave. Não serve: em `pr/pareceres` e `rs/faqs` ela aponta para o **contêiner** — um PDF com um
> ano de consultas (180 numa URL), uma página temática com 30 perguntas. São 4.007 documentos, 8,3%
> do acervo, e não é conserto de scraper: nesses portais o documento não tem endereço próprio. O
> `doc_path` já cobre os sete casos, é 100% único, e **já está dentro do `DocumentoPack`**.
>
> **⚠️ CORRIGE o item 4 dos riscos abaixo: a migração NÃO precisa re-embeddar.** Cada registro do
> pack é `{id, embedding, document}`, e o `document` traz o `doc_path`. Trocar `id-N` por `doc_path`
> é reescrever um campo a partir do payload que já está no arquivo — verificado em `rr-servicos` e
> `sc-pareceres`, 100% presente, único e na ordem alfabética da árvore. O `key_hash` exige reler a
> árvore e recompor a key: I/O e string, não inferência. **A ironia registrada abaixo não se aplica**,
> e com ela cai a barreira que travava a decisão (não há "o SP some por uma hora").
>
> **Os documentos não são imutáveis.** 68 dos 22.590 acórdãos do TARF são republicações do mesmo
> número — 0,30%, medido no `tarf-anomalias.txt`, e o `dedup_por_slug` já resolve mantendo a data
> mais recente. Isso obriga a escolher entre duas identidades: o GUID da URL identifica a **revisão**
> (re-edição vira documento novo, a anterior vira órfã); o `slug(numero)` identifica o **acórdão**
> (re-edição é o mesmo documento com corpo novo). A árvore usa a segunda, que é a certa aqui — mas
> transforma "imutável" em **estável na chave, mutável no conteúdo**.
>
> **O ganho, com número.** 680–1.020 acórdãos novos por ano no TARF; ~1.000 pareceres/ano no SP. Uma
> re-coleta mensal toca ~0,6% do acervo e re-vetoriza 100% dele: **72 minutos para ~140 vetores**.
>
> ~~**A peça que falta é uma só:** o `key_hash` no pack.~~ **Feito** (PR #139/#140): ele é gravado e
> lido. O texto abaixo fica como registro de por que ele não existia. O `pack()` descarta a key de propósito ("já
> foi consumida — o vetor É ela"), então hoje não há como saber se um documento mudou sem
> re-embeddá-lo. São 8 ou 16 bytes por registro.
>
> ~~**Antes de escrever código:** medir a taxa de mudança real entre duas coletas. Hoje ela é estimada
> por data de publicação e **nunca foi observada**. Grava-se o `key_hash` numa coleta, confere-se na
> seguinte, e o número sai em uma rodada. Acima de ~5%, o desenho merece revisão.~~
> **Cancelado como portão pelo `D-INC-12`.** A medição existia para decidir _se_ o desenho valia; a
> pergunta se esvaziou quando serviços e faqs saíram do incremental por doutrina (`D-INC-8`) e sobrou
> a jurisprudência, append-only e com re-edição medida em 0,30%. Vira subproduto: o primeiro update
> incremental real imprime quantos vetores reaproveitou.
>
> ~~**O risco que mais preocupa** não é o incremental errar o vetor — é o diff de remoção. Uma falha de
> scraper que devolva a árvore pela metade vira "remover 11 mil acórdãos", e **o `docs_hash` não
> protege**: ele valida o pack contra a árvore, e a árvore já estaria errada. O estudo propõe um teto
> que recuse deltas de remoção acima de um limiar sem confirmação explícita.~~
> **O risco é real, mas o teto foi dissolvido pelo `D-INC-9`.** Órfão na jurisprudência **nunca** é
> removido automaticamente: vira linha num log regenerado a cada rodada, e a aplicação exige um
> subcomando deliberado (`D-INC-10`), não uma flag — que acabaria dentro do `update-*.sh` e apagaria
> o portão humano sem ninguém decidir apagá-lo. Sem remoção automática não há X% a calibrar, e o caso
> degenerado "árvore vazia" vira um log que ninguém aprovaria.

**Riscos e pontos a resolver:**

- ~~Trocar o esquema de id **muda o formato do pack** ⇒ um reembed geral de migração (uma vez só) ou
  um caminho de compatibilidade. Ironia registrada: para nunca mais re-embeddar tudo, re-embedda-se
  tudo uma última vez.~~ **Derrubado pelo estudo de 09/08/2026** (ver o bloco acima): o `doc_path` já
  está no payload de cada registro, então a migração reescreve o campo `id` sem tocar num vetor.
- O `docs_hash` do manifesto (`manifest::validate_docs_hash`) cobre a árvore inteira e protege o boot
  contra pack/árvore divergentes. Ele **continua valendo como está** — é ortogonal ao incremental —,
  mas convém reconferir a interação antes de mexer.
- A guarda `recusar_pareceres_sem_sinopse` roda sobre a árvore toda e deve continuar rodando sobre a
  árvore toda, não só sobre o delta: uma sinopse apagada em documento antigo precisa seguir sendo
  recusada.
- Determinismo: o pack resultante de um incremental tem que ser **idêntico** ao de um update do zero.
  Isso pede um teste — vetorizar do zero vs. incremental e comparar byte a byte — que é a única
  garantia real de que o atalho não introduziu deriva.

### 31.1 A RAM — ✅ **resolvida em 2026-08-09** (diagnóstico corrigido e conserto aplicado)

> **Correção.** Esta seção afirmava que a RAM vinha do `update` carregar a coleção inteira em
> memória (`preparar` montando um `Vec<Documento>` com o corpo de cada documento) e concluía que
> "quem atacar a §31 paga as duas de uma vez". **Ambas as partes estavam erradas**, e a segunda é a
> mais cara: mandava quem fosse consertar a RAM para dentro do update incremental, que é trabalho de
> semanas, quando o conserto real são ~10 linhas e não depende da §31 em nada.
>
> O `Vec<Documento>` foi medido: **256 MB** para a árvore do RS, 88% dela. Real, desnecessário e
> irrelevante diante do que segue.

**A causa.** O BGE-M3 é multi-vetor: o ONNX devolve **três** saídas — `dense`, `sparse` e `colbert`
([`fastembed/bgem3_embedding/init.rs:22`](https://docs.rs/fastembed)). O `embed_dense` usa `out.dense`
e descarta as outras duas ([embed.rs](../auli-server/crates/auli-core/src/embed.rs)) — **mas só no
fim**. Dentro do `fastembed`, `all_dense` / `all_sparse` / `all_colbert` acumulam ao longo de todo o
laço, e o laço percorre a lista que passamos. E passamos a coleção inteira numa chamada só
([update.rs, `ingest_items`](../auli-server/crates/auli-cli/src/update.rs)).

O `colbert` não é um vetor por documento — é **um vetor de 1024 floats por token**
(`[batch, seq_len-1, 1024]`). Daí a escala:

| coleção | documentos | chars/doc | tokens ≈ | `colbert` previsto | RSS medido |
|---|---|---|---|---|---|
| sp pareceres | 15.605 | 1.934 | 483 | **30,9 GB** | **35,4 GB** (`time -v`, 08/08) |
| rs tarf | 22.476 | 1.349 | 337 | **31,0 GB** | ~46 GB projetado (rodada de 09/08) |
| rs pareceres | 372 | 1.318 | 330 | 0,5 GB | — |

O `dense`, que é o único que usamos, são **0,09 GB** para os 22.476 acórdãos. Construímos 31 GB para
jogar fora.

**O que a tabela antiga media.** Os números de 08/08 seguem válidos como medição — o que muda é a
explicação. O modelo acima **prevê 30,9 GB para o SP e o `time -v` mediu 35,4**: é a confirmação de
que o `colbert` é o termo dominante, e não o corpo dos documentos. (Os 24,7 GB do HANDOFF da manhã
de 08/08 continuam sem explicação; provavelmente instrumentação distinta.)

**O pico é por coleção, não cumulativo** — o `Bgem3Output` é liberado ao fim de cada `ingest_items`.
Quem dita o pico é a MAIOR coleção da entidade, não a soma.

**O conserto, e por que não é a §31.** Fatiar a chamada: em vez de um `embed_dense` com N textos,
lotes de `FATIA = 256`, acumulando só o `dense` e deixando o `sparse`/`colbert` de cada fatia morrer
no fim da volta. O lugar é o `embed_dense` do `auli-core`, não o `update`: toda chamada herda, e a
face do servidor (uma pergunta por vez) não muda. **Seis linhas.**

Isso é **ortogonal ao update incremental**. A §31 continua valendo pelo tempo — re-embeddar 15.605
pareceres para produzir 40 vetores novos —, mas a RAM saiu antes e sozinha.

#### Aplicado e medido (09/08/2026)

| | pico de RSS |
|---|---|
| `sc` (1.951 docs) **antes** | 4,50 GB |
| `sc` (1.951 docs) **depois** | **1,64 GB** |

Descontando o modelo, que sozinho ocupa ~1,1 GB: **o dado passou de 3,4 GB para ~0,5 GB**. E esse
meio giga é o transitório de UMA fatia — não cresce mais com o tamanho da coleção, que era a
propriedade que faltava.

**Os vetores não mudaram**, verificado de três formas independentes:

1. `fatiar_a_entrada_nao_muda_um_unico_vetor` (novo, `#[ignore]`) — compara uma chamada única contra
   fatias de 1, 2 e 3 sobre cinco textos de comprimentos desiguais, exigindo igualdade **bit a bit**,
   não cosseno;
2. os dois testes antigos da doutrina do lote seguem passando contra o modelo real;
3. `build-packs.sh` re-rodado em `rr` e `sc` — os três `.json` de pack saíram **byte a byte
   idênticos** aos anteriores.

**Consequência prática.** O `update` passa a caber em qualquer máquina: o pico deixou de escalar com
o acervo. Antes, o teto era o tamanho da maior coleção — a rodada do RS de 09/08 chegou a **42,5 GB**
numa máquina de 60, e um servidor de 16 GB não daria conta do SP.

---

## 32. Redesenho do frontend, entrega 3: botão "Entrar" no cabeçalho (aberta — 2026-08-02)

Última das três partes de um redesenho cujas duas primeiras já estão em produção na `v0.1.60`. As
outras duas **evitaram deliberadamente** o `AppHeader.tsx` para que ele fosse mexido de uma vez só,
aqui.

| entrega | o que era | estado |
| --- | --- | --- |
| 1 | navegação em sidebar agrupada, no lugar das 9 abas planas | ✅ PR #118 |
| 2 | seletor de tipo de consulta dentro da caixa de mensagem | ✅ PR #119 |
| 3 | **botão "Entrar" no cabeçalho — casca, sem backend** | aberta |

**O escopo declarado é só a casca.** Nada de autenticação de verdade: sem provedor, sem sessão, sem
token, sem rota protegida. A motivação registrada na entrega 1 era outra — a barra de abas "não tem
para onde crescer quando o login chegar" —, ou seja, o botão existe para reservar o lugar e provar
que o cabeçalho comporta o crescimento.

**Onde mexe.** Só em [`AppHeader.tsx`](../auli-frontend/src/shared/AppHeader.tsx). O cabeçalho hoje é
um `Flex` de três colunas, com `minW="96px"` nas laterais para manter o "Auli" centralizado:

- **esquerda** — a pílula `UF + trocar` (só aparece com entidade escolhida);
- **centro** — "Auli" e o subtítulo (`v.0.1.60 · SEFAZ-RS`);
- **direita** — o `ColorModeButton`, sozinho.

O "Entrar" naturalmente cai à direita, ao lado do botão de tema. O `minW="96px"` das laterais
provavelmente precisa subir para os dois lados continuarem simétricos e o título não sair do centro.

**O que a tarefa NÃO decidiu, e é o que a pendência guarda:**

- **O que o botão faz sem backend.** Abre um diálogo com "em breve"? Não faz nada e fica
  `aria-disabled`? Aponta para um formulário externo? Casca que não comunica o que é vira ruído.
- **Se há estado a fingir.** Um "Entrar" que nunca muda para "Sair"/avatar é meia casca; um que muda
  exige decidir onde mora esse estado — e hoje o único estado global do app é a entidade
  (`EntityContext`, persistida em `localStorage`).
- **Para que serviria a conta**, quando existir. Isso não é detalhe de UI: hoje **nada** no sistema é
  por usuário — o log de auditoria é deliberadamente anônimo (§7.0 do `auli_operations.md`: "não
  registramos nomes ou IPs"), e a `about.md` afirma ao usuário que "a Auli não sabe quem você é". Um
  login real colidiria com essa promessa e exigiria revisá-la **antes**, não depois. A casca não
  colide; o que ela promete, sim.

**Restrições herdadas das entregas 1 e 2** (não reabrir sem motivo):

- O cabeçalho é `position: sticky` com `zIndex={100}`, acima do `zIndex={20}` da barra de composição
  do chat — que é `fixed` e recua a largura da sidebar (ver `shared/layout.ts` e a PR #121).
- A superfície é `bg.inverted` (preta nos dois modos), então o botão precisa das folhas `fg.inverted`
  / `border.inverted`, como a pílula de troca de estado já faz. Ver a tabela de tokens no
  `auli-frontend/THEME.md`.
- O guarda-corpo de cor (`no-restricted-syntax`) proíbe literal de cor em componente; qualquer tom
  novo entra como token semântico no `system.js` **e** na tabela do `THEME.md`.

---

## 33. Clippy e testes: sem guarda no CI — **decidido que fica assim** (2026-08-21)

Irmã da §28, com um desfecho diferente: a dívida foi zerada, o gate **não** foi criado — e em
21/08/2026 o mantenedor decidiu que **não será**. Esta seção deixa de ser uma pendência aberta e passa
a ser o registro de uma escolha, com o que se sabia quando ela foi feita. Não reabrir sem fato
novo; o que vier depois vira nota aqui embaixo, não um PR de workflow.

**O sintoma.** `cargo clippy --workspace --all-targets -- -D warnings` reprovava desde o bump para o
Rust 1.96 — 5 erros de lints que não existiam quando o código foi escrito (`collapsible_if` em
`auli-scraper-pe`, `unnecessary_get_then_check` e três `unnecessary_literal_unwrap` em `mcp.rs`).
Apareceu ao verificar a Fase 4 do `auli-anon`; zerado no PR #123, sem mudança de comportamento.

**Uma sugestão do clippy foi recusada, de propósito.** Em `top_k_e_limitado_como_no_retrieve`
([mcp.rs](auli-server/crates/auli-cli/src/mcp.rs)), a correção que o lint sugere deixaria
`assert_eq!(DEFAULT_TOP_K.clamp(1, MAX_TOP_K), 5)` — que testa o `clamp` da std e apaga o que o teste
existe para provar: que a `Option` ausente cai no padrão. A expressão passou a vir por closure, com o
porquê em comentário no código. **Lição:** lint que incide sobre teste às vezes pede para apagar a
asserção; ler antes de aplicar.

**Por que não há workflow de clippy.** O argumento que torna o `fmt.yml` barato **não vale aqui**: o
rustfmt parseia, o clippy **compila**. No workspace inteiro isso puxa `fastembed`/`ort` — exatamente
o custo que o `scraper-boundary` existe para evitar. Um gate honesto precisaria escolher entre
escopar aos crates leves (`scrapers/*` + `auli-contract`) e aceitar o workspace inteiro com cache de
`~/.cargo` e `target/`. **A escolha não será feita** (ver a decisão no fim desta seção).

**⏳ Consequência assumida:** enquanto não houver gate, esta dívida só aparece para quem roda
localmente e **volta a crescer no próximo bump de toolchain** — foi assim que os 5 chegaram. O mesmo
risco de deriva de versão descrito no fim da §28 vale aqui, e com mais força: o clippy muda de lints
entre versões bem mais do que o rustfmt muda de estilo.

**A previsão se cumpriu, e a medida está aqui (2026-08-21, bump 1.96 → 1.98).** O lint novo foi o
`useless_borrows_in_formatting`, em 3 sítios: `&x.chars().take(n).collect::<String>()` dentro de
`bail!` (auli-scraper-ro e auli-scraper-pi, que é o mesmo código porque o RO é molde-PI) e de
`eprintln!` (`tests/packs_smoke.rs`). Custo do conserto: **3 caracteres**, sem mudança de
comportamento. O `cargo fmt --check` passou intocado e os 624 testes passaram nas duas toolchains —
ou seja, num bump de duas versões, o clippy foi o **único** dos três a acusar algo, que é
exatamente o argumento de que ele merece gate e o rustfmt sozinho não basta.

Dois números que a medição também produziu: o build release do workspace levou **36 s** com o cache
quente (`fastembed`/`ort` já compilados), e o `clippy --workspace --all-targets` compila o mesmo
grafo. O custo de CI é o do **cache frio**, não o deste número — o que a medição deu foi o piso, não
o teto, e o teto continua sem medir.

**Aproveitando o mesmo bump, uma pergunta vizinha foi respondida:** trocar de `rustc` **não** move
os vetores. O `rr` foi re-vetorizado do zero (cache desligado, manifesto apagado, 17 registros
embedados de verdade) com o binário 1.98, numa cópia isolada — o pack saiu **byte a byte idêntico**
ao gerado sob 1.96 (`c49ed0b5…`). Isso não estava em lugar nenhum, e a §34.2 só afirma o contrário
para bump de `fastembed`/`ort`. Um bump de compilador não exige refazer pack.

### 33.1 A decisão: não haverá gate de teste nem de clippy no CI (2026-08-21)

**Decidido pelo mantenedor, com o quadro completo na mesa.** Fica registrado o que se sabia, para que
quem reabrir a discussão comece do mesmo ponto e não do zero.

**O que o CI cobre hoje, e o que não cobre.** Quatro workflows: `fmt` (`cargo fmt --check`),
`frontend` (`lint` + `test` + `build`), `registry-sync` e `scraper-boundary`. O lado **Rust** tem
somente a formatação — não roda `cargo test` nem `cargo clippy`. São **629 funções de teste** no
workspace que nunca rodaram numa máquina que não seja a de quem programa. A assimetria com o
frontend, que tem os três, é real e é deliberada a partir de agora.

**O que se perde, dito sem eufemismo.** A rede de segurança do lado Rust é a disciplina local de
rodar `cargo test --workspace` e `cargo clippy -- -D warnings` antes de abrir PR. Isso funciona
enquanto for lembrado; não é uma garantia, é um hábito. O caso concreto que ilustra: em 20/08 uma
rodada de `cargo test --workspace` deu **74 passed, 1 failed** em `auli-contract --lib`, e a falha
não reproduziu em 15 tentativas — sem CI não há histórico, nome do teste nem backtrace guardados, e
um flake assim não deixa rastro. E a dívida de clippy **volta a crescer a cada bump de toolchain**,
como os 5 do 1.96 e os 3 do 1.98 mostraram; o conserto é barato quando se percebe, e invisível
enquanto não se percebe.

**O que sustenta a decisão.** O custo do gate não é o dos 36 s com cache quente: é o do cache frio,
compilando `fastembed`/`ort`, em toda execução em que o cache do runner falhar ou expirar — e é
exatamente o custo que o `scraper-boundary` foi desenhado para evitar. O projeto tem **um** mantenedor,
que roda a suíte local em toda entrega e registra a medição no corpo do PR (o histórico de commits
mostra isso). Um gate acrescentaria minutos de espera e uma superfície de manutenção de CI para
proteger contra um esquecimento que, na prática do repositório, não aconteceu.

**Se um dia reabrir**, os fatos que mudariam a conta são: um segundo mantenedor, uma regressão que
chegue a produção por falta de gate, ou o cache do Actions passar a ser confiável o bastante para o
grafo com `fastembed`/`ort`. Os dois caminhos técnicos seguem sendo os mesmos — crates leves ou
workspace com cache —, e a ordem de grandeza do caminho barato já está medida acima.

---

## 34. Dependências Rust: lockfile atualizado, **`fastembed`/`ort` segurados** (parcial — 2026-08-04; 2º refresh 2026-11-05, §34.6)

Análise minuciosa de tudo que dava para subir no workspace. O lockfile andou (PR #124, um arquivo,
nenhuma linha de código); o embedder **não**, de propósito — e o motivo é o miolo desta seção.

### 34.1 O que entrou — ✅ resolvido

`cargo update` moveu **109 pacotes** dentro do semver: tokio 1.52.3 → 1.53.1, regex 1.12.4 → 1.13.1,
rustls 0.23.40 → 0.23.43, hyper 1.10.1 → 1.11.0, http 1.4.2 → 1.5.0, serde 1.0.229, clap 4.6.5,
time 0.3.55, anyhow 1.0.104.

Rodei os 452 pacotes do lock contra a **OSV** (não há `cargo-audit` instalado). Eram 4 alertas; 3
saíram:

| Pacote | Aviso | Nota |
|---|---|---|
| anyhow 1.0.102 → 1.0.104 | RUSTSEC-2026-0190 — unsoundness em `Error::downcast_mut` | não chamamos `downcast_mut` em lugar nenhum |
| crossbeam-epoch 0.9.18 → 0.9.20 | RUSTSEC-2026-0204 — deref inválido no `fmt::Display` de `Atomic`/`Shared` | transitivo via rayon ← tokenizers ← fastembed |
| quinn-proto 0.11.14 → 0.11.16 | RUSTSEC-2026-0185 / GHSA-4w2j-m93h-cj5j — **HIGH**, exaustão de memória remota | **não compilava aqui** (`http3` opcional do reqwest; `cargo tree --invert --target all` não o acha). Só existia no lock — mas some dele e deixa de ser falso positivo de auditoria |

Sobra `paste 1.0.15` (não mantido, informativo, **sem correção upstream**), transitivo via
tokenizers ← fastembed. Nada a fazer deste lado.

### 34.2 A armadilha: subir `fastembed` muda os vetores — **medido**

**O `fastembed` pina o `ort` por igualdade exata** — `5.17.2 → ort =2.0.0-rc.12`,
`5.17.4 → ort =2.0.0-rc.13`. Não existe pegar as correções de um e segurar o outro: **o par anda
junto ou não anda**.

Sonda reproduzindo a construção do `Embedder` ([embed.rs](auli-server/crates/auli-core/src/embed.rs))
— BGEM3Q, `max_length` 8192, `batch_size` 1, o modelo local de `models/` —, 6 frases, sob os dois
pares:

| Texto | cosseno rc.12 × rc.13 |
|---|---|
| PARECER — ICMS, crédito de energia elétrica | **0,983785** |
| PARECER — ICMS, ST de medicamentos | **0,987717** |
| IPVA — isenção para PCD | **0,984923** |
| Como emitir a guia do ITCD? | 1,000000 |
| Alíquota do ICMS interestadual, bens importados | **0,986802** |
| Regime especial para contribuinte substituto | 1,000000 |

- **Controle:** duas execuções do _mesmo_ build dão arquivos byte-idênticos → a diferença é da
  versão, não do processo.
- **Escala:** textos **distintos** ficam entre 0,31 e 0,63 de cosseno. A faixa angular útil vai de
  ~0,63 a 1,0.

Quatro das seis frases mudam de vetor, na **mesma ordem de grandeza do vazamento de padding que
forçou a `STRATEGY_VERSION` v4** (cosseno 0,978 — e `embed::testes_ordem` registra que aquilo
"trocava documentos na fronteira do top-k").

**E a guarda de boot não pega.** `EmbedIdentity` é `(embed_model_id, embed_dim, strategy_version)`
([manifest.rs](auli-server/crates/auli-core/src/manifest.rs)); **nenhum dos três muda com o `ort`**.
Packs construídos sob rc.12 seriam servidos por um encoder de query rc.13 sem uma linha de
reclamação no boot. Os testes existentes também não pegam: `embedding_e_deterministico_entre_chamadas`
e `embedding_independe_da_ordem_e_da_composicao_do_lote` comparam **dentro de um build**.

**Regra que fica:** a identidade do espaço de embeddings não está só no modelo — está também no
runtime que executa o modelo. Subir `fastembed` é tarefa própria: **bump de `STRATEGY_VERSION` +
re-ingestão completa das entidades**, decidido de propósito e não de carona num refresh de lockfile.

**A receita para repetir a atualização sem arrastar o embedder** (`cargo update --exclude` **não
existe** no cargo 1.96 — a tentativa óbvia falha):

```bash
cargo update
cargo update -p fastembed --precise 5.17.2   # o pin exato traz o ort de volta sozinho
```

### 34.3 Um item que merecia checagem e passou

**zlib-rs 0.6.6 → 0.6.7** é o backend deflate do `zip`, e o
[bundle.rs](auli-server/crates/auli-cli/src/bundle.rs) exige zip **byte-idêntico** com nível fixo 6 —
mudar a compressão mudaria todos os `sha256` do manifesto de downloads de uma vez. Comprimi o mesmo
corpus de markdown tributário nas duas versões: `sha256` **igual** nos níveis 1, 6 e 9. As mudanças
da 0.6.7 são LoongArch/LSX, não tocam x86-64.

### 34.4 Aberto — o que a análise levantou e o PR não fez

**⏳ Teste de vetor-ouro no `embed.rs`.** É o que fecharia o buraco da §34.2: algumas frases com
vetores conhecidos gravados, `#[ignore]` como os outros, falhando alto no próximo bump de `ort`.
Ficou de fora por ser código novo e merecer decisão própria. **Enquanto não existir, o único
guarda-costas é esta seção.**

**⏳ `tower-http` pede `features = ["full"]` para usar só o `CorsLayer`**
([Cargo.toml](auli-server/crates/auli-cli/Cargo.toml), [api/mod.rs](auli-server/crates/auli-cli/src/api/mod.rs)),
arrastando async-compression/flate2/zstd/brotli/fs para o build. Estreitar para `["cors"]` rende mais
que qualquer bump de versão e independe dele. A 0.7.0 em si é de baixo risco — os quebras são em
compression, follow-redirect, services/fs e trace/classify; em CORS a única mudança é relaxar o
`Vary`.

**⏳ `rmcp 2.2 → 3.x` é migração de protocolo, não bump.** A 3.0 implementa o MCP 2026-07-28, que
**remove as sessões do protocolo** (sem `Mcp-Session-Id`, sem GET standalone, sem término por DELETE,
sem retomada por `Last-Event-ID`) — e é exatamente o caminho que o `LocalSessionManager` monta em
[api/mod.rs](auli-server/crates/auli-cli/src/api/mod.rs). `stateful_mode` vira `legacy_session_mode`;
`call_tool` passa a devolver enums cientes de MRTR. Há guia oficial de migração. Ver também a seção
**MCP v2**.

**❌ `sha2 0.10.9 → 0.11.0` — descartado.** Verificado compilando: a 0.11 troca `GenericArray` por
`hybrid_array::Array`, que **não implementa `LowerHex`**, e o `format!("{:x}", hasher.finalize())` do
`bundle.rs` para de compilar. Em troca de nada — o digest SHA-256 é o mesmo e não há aviso de
segurança.

**Higiene do lock, para quem for auditar:** há **dois majors de reqwest** (0.12.28 via hf-hub,
0.13.4 via auli-llm) e o `quinn` inteiro, e nenhum aparece na árvore compilada — são entradas de
dependência **opcional** que o lock guarda mas o build nunca toca.

### 34.5 O elo com a §33

**Nenhum workflow da CI compila Rust** — `fmt`, `frontend`, `registry-sync` e `scraper-boundary`
parseiam ou rodam script, e a decisão continua certa pelo mesmo motivo da §33 (clippy puxaria
`fastembed`/`ort`). A consequência concreta, agora com um caso nomeado: **um `cargo update` que
mudasse os embeddings passaria por toda a CI sem um vermelho.** Quem sustentou o PR #124 foi a suíte
local — 483 testes, os três `--ignored` do embedder contra o modelo real, e `cargo fmt --check`.

Desde 21/08/2026 isso deixou de ser um estado provisório: a §33.1 registra a decisão de **não**
criar o gate. Este parágrafo descreve, portanto, o desenho escolhido — não uma lacuna a fechar.

### 34.6 Segundo refresh do lockfile (05/11/2026) — ✅ resolvido

**Por quê:** o `cargo-audit` (compilado numa pasta temporária, base RustSec de 05/11) acusava **21
vulnerabilidades** no lock do `main`: `rustls` 0.23.43 (4 — RUSTSEC-2026-0349, rebaixamento para
troca de chave clássica; -0348, até 1 GiB alocado antes da autenticação; -0346, `Debug` expõe
segredos; -0285, mensagens de handshake TLS 1.3 aceitas fora do nível de cifra), `rustls-webpki`
0.103.13 (-0382, intermediários desconfiados), `webpki-roots`/`webpki-root-certs` 1.0.9 (-0381/-0383,
emSign), `h2` 0.4.15 (-0258), `zstd`/`zstd-safe`/`zstd-sys` (4, mais 10 avisos de unsoundness),
`quinn-proto` 0.11.16 (5 — não compila, só está no lock, como na §34.1) e `zip` 8.6.0 (4). Mais o
unsound do `tokio` 1.53.1 (-0386), o `chacha20` 0.10.1 retirado e o `paste` sem manutenção. O
`rustls` e o `webpki` entram no servidor (chamadas ao LLM, download do modelo) e em todos os
scrapers.

**O que entrou:** a receita da §34.2, sem tirar nem pôr — `cargo update` (157 pacotes) e
`cargo update -p fastembed --precise 5.17.2`, que traz o `ort` de volta a 2.0.0-rc.12. Na árvore
compilada do `fastembed`, 56 dos 181 pacotes mudaram, e **nenhum do caminho numérico**: `ort`,
`ort-sys`, `tokenizers`, `ndarray`, `safetensors` e `half` ficaram onde estavam. **21 → 4**: sobram os
quatro do `zip` 8.6.0 (RUSTSEC-2026-0367/-0368/-0369/-0429), todos em `extract()`/`ZipStreamReader`.
O código só **escreve** zip (`ZipWriter` no [bundle.rs](auli-server/crates/auli-cli/src/bundle.rs));
o `ZipArchive` aparece só nos testes, sem `extract`. Não são exploráveis aqui e somem com o `zip` 9.
Fica o `paste`, sem correção upstream.

**Verificação** (rustc 1.98.0): `cargo test --workspace` — **817 passaram**, 0 falhas, 10
ignorados, sem warnings —, os três `--ignored` do embedder contra o modelo real e
`cargo fmt --check`. E as duas sondas byte a byte que esta seção pede, cada uma com o binário de
antes (release, lock antigo) contra o novo (debug, lock novo), sem tocar no `target/release` do
servidor no ar:

- **Vetores:** o `rr` re-vetorizado do zero (pasta vazia, os 17 registros embedados de verdade). O
  `rr-servicos.json` saiu **idêntico** entre os dois binários **e** ao de produção; o manifesto
  difere só no `built_at`.
- **Zips:** `auli bundle` das 27 entidades pelos dois binários — os **27 zips idênticos**
  (`zlib-rs` 0.6.7 → 0.6.8, `miniz_oxide` 0.8 → 0.9, `flate2` e `crc32fast` não mudaram a saída);
  o `downloads.json` difere só no `gerado_em`. É a mesma checagem da §34.3, agora para todo o
  acervo.

**Recência:** 24 dos 154 crates que mudaram têm menos de uma semana de registro. Entre os que
compilam aqui: `ureq` 3.5.1 (02/11 — todos os scrapers), `openssl` 0.10.82 (01/11, o `native-tls`),
`toml` 1.2.0 (04/11), `winnow` 1.0.5 e `mime` 0.3.18 (05/11), além do `cc` 1.11.0, que só roda no
build. Nenhuma correção de segurança depende deles: as versões que fecham os avisos são de 06 a
23/10 (`h2` 0.4.20 de 06/10, `rustls` 0.23.46 de 14/10, `zstd` de 16/10, `tokio` 1.54.1 de 21/10).
Como no frontend (PR #193), esperar uma semana antes do merge é escolha, não requisito.

**O que segue aberto** (atualiza a §34.4):

- **`zip` 8.6 → 9.4** limpa os quatro avisos restantes. Exige repetir a sonda dos zips acima.
- **`cloakrs` `=0.3.0`**: saíram 0.3.1 e 0.3.2 (22–23/09) e 0.4.0 (29/09). O teste `#[ignore]` de
  [auli-anon/src/lib.rs](auli-server/crates/auli-anon/src/lib.rs) ("defeito upstream em
  cloakrs-patterns 0.3.0") pode estar resolvido na 0.3.x — vale conferir antes de qualquer coisa,
  porque é o anonimizador.
- **`fastembed` 7.6.0** (com `ort` rc.15): continua tarefa própria — `STRATEGY_VERSION` + re-ingestão.
- **`rmcp` 3.9.0**: continua migração de protocolo, não bump.
- **`tower-http`**: o estreitamento de `full` para `["cors"]` segue em aberto, e o `full` arrasta para
  o build compressão (zstd, brotli) — parte do que esta auditoria apontou. Depois dele, a 0.7.1.
- **`scraper` 0.27 → 0.29** (19 crates de scraper): não avaliado.
- **`sha2` 0.11.1**: a recusa da §34.4 foi medida na 0.11.0; não reconferida.
- **Toolchain:** rustc 1.99.1 disponível; pela §33, trocar de `rustc` não move vetores.
- **Teste de vetor-ouro:** continua sem existir. Desta vez a sonda do `rr` fez o papel dele.

---

## MCP v2 (aberta — o que a v1 deliberadamente deixou de fora)

A v1 (`auli-retrieval` + `/v1/retrieve` + `/mcp`, gates G1..G5) subiu com três ferramentas e rate
limit; a quarta (`consultar_servicos_faqs`) entrou depois — ver o item riscado abaixo. Em 08/08/2026
as duas de jurisprudência ganharam o parâmetro opcional `colecao` (`pareceres`, o padrão, ou `tarf`),
com compatibilidade byte a byte para quem não o manda (#132). Em 20/08/2026 entrou a **quinta**,
`buscar_legislacao` — ver o item riscado abaixo. O que ficou registrado como próximo passo:

- **Auth opcional no `/mcp` (D-MCP-9).** Hoje sem autenticação: é conteúdo público e somente-leitura,
  atrás do tunnel e com rate limit próprio (10 req/s, burst 30). Uma API key por header
  `Authorization` é o passo natural se o acervo deixar de ser inteiramente público — ou se o custo
  de CPU do embedder passar a incomodar.
- **Rate limit do `/mcp` em JSON-RPC.** O 429 sai como JSON simples, não como erro JSON-RPC.
  Correto no nível HTTP e os clientes tratam, mas um middleware próprio para `/mcp` daria uma
  mensagem melhor ao assistente.
- ~~**A legislação não é visível por MCP (D-LEG-14).**~~ ✅ **resolvida (2026-08-20)** — entrou
  como **`buscar_legislacao`**, ferramenta própria e não um valor de `colecao`. O motivo é
  estrutural e está no D-LEG-14a: as duas ferramentas de jurisprudência devolvem `ParecerHit`
  (`numero`, `assunto`, `resumo`, `link`), e um par de legislação não tem número nem resumo — três
  dos quatro campos sairiam vazios, e o `obter_parecer` ficaria sem chave de busca. Segue o caminho
  dos serviços/FAQs (`DocumentoPack` → `rag::blocos`), com as MESMAS constantes do tipo 4 do chat.
  O `listar_entidades` passou a reportar cinco kinds.
- ~~**Ferramenta `buscar_servicos_faqs` (D-MCP-7).**~~ ✅ **resolvida (2026-08-02)** — entrou como
  **`consultar_servicos_faqs`** (o nome mudou porque as tools `buscar_*` devolvem JSON de hits e
  esta devolve o bloco de contexto do chat, não uma lista). Reusa `rag::retrieve` e
  `rag::montar_rag_servicos_faqs`, com as MESMAS constantes do chat — a saída é byte a byte a do
  portal, e calibrar as bandas (item abaixo) move as duas faces junto. `listar_entidades` passou a
  reportar os três kinds.
- ~~**`buscar_pareceres` multi-UF numa chamada.**~~ ❌ **decidido: NÃO fazer (2026-08-02).** Fica uma
  UF por chamada, com o assistente iterando. O custo real é um round-trip por estado numa pergunta
  comparativa — barato perto do que a alternativa traria: juntar UFs numa resposta só convida a
  ordenar os resultados entre elas, e **score de cosseno só é comparável dentro da mesma identidade
  de embedding**. Hoje todos os packs compartilham a identidade, então funcionaria; no dia em que
  uma entidade for reembedada com outro modelo, viraria erro silencioso de ranqueamento. Iterar
  mantém cada resposta dentro de um pack só. (O assistente ainda pode comparar entre chamadas —
  isso o servidor não controla —, mas ele não é induzido a isso pela forma da resposta.)
- **Calibração das bandas.** `SVC_BAND`/`FAQ_BAND`/`PAR_BAND` seguem em `f32::INFINITY` (mantendo
  a paridade com o comportamento antigo de "pega tudo até o teto"). Agora que o `/v1/retrieve`
  **expõe os scores**, dá para calibrar com dados reais: rodar os ~10 testes do SC, ler os arrays
  de distância e baixar cada banda para logo acima de onde os matches genuínos se separam do
  enchimento. É a pendência com maior efeito sobre a qualidade da resposta, e ganhou um argumento
  novo em 08/08/2026: com as bandas em infinito, uma busca que não acha NADA devolve `n_results`
  distratores ao LLM em vez de contexto vazio — medido em
  [docs/ESTUDO-busca-hibrida.md](docs/ESTUDO-busca-hibrida.md) §3. (Ao mexer nelas, rodar
  `scripts/tools/parity-replay.py` — ver `docs/auli_operations.md` §6.1 — para ver EXATAMENTE quais documentos
  mudam de contexto.)

### Latência percebida no chat via MCP (medido 2026-07-21)

Primeiro uso real (degrau 2): o assistente encadeou `listar_entidades` → `buscar_pareceres` →
`obter_parecer` corretamente, mas a resposta veio **lenta**. Diagnóstico medido — **o servidor NÃO
é o gargalo**:

| Etapa | Custo | Nosso? |
| ----- | ----- | ------ |
| 3 tool calls sequenciais = ~4 turnos de LLM | dominante | não — é como tool-chaining funciona |
| Modelo ingerir o texto devolvido (10–24 KB numa pergunta com `obter_parecer`) | relevante | em parte (tamanho do payload) |
| Embed + varredura vetorial (até SP, 15.605 docs) | 17–49 ms | já rápido |
| Round-trip pelo tunnel Cloudflare | ~140 ms | não |

Tamanhos medidos: `buscar_pareceres` top_k=5 ≈ **10 KB** (5 hits, cada um com a sinopse inteira);
`obter_parecer` = **13,6 KB** (SC) e até **54 KB** no pior caso do SP. O modelo lê tudo isso antes
de responder — é daí que vem a lentidão, não do nosso compute (~50 ms).

Alavancas reais, se a lentidão incomodar no uso contínuo (nenhuma urgente):

- **Sem código, do lado do usuário:** pedir menos quando precisa de menos — "só títulos e links,
  não o texto integral" pula o `obter_parecer` (o payload de 14–54 KB) e o modelo responde direto
  dos hits da busca.
- **Enxugar a sinopse no `buscar_pareceres`.** O grosso dos 10 KB é o campo `resumo` inteiro dos 5
  hits, com blocos de palavras-chave. Um preview mais curto por hit corta o payload do turno do
  meio — MAS a sinopse é justamente o que deixa o modelo julgar relevância; é troca real, não ganho
  de graça. Medir antes/depois com o tamanho do `buscar_pareceres`, não com o `parity-replay.py`
  (que é ordem de recuperação, não payload).
- **Handshake só na 1ª chamada.** `initialize`/`tools/list` rodam uma vez por sessão; as chamadas
  seguintes reaproveitam. Não é recorrente.

## 35. Página **Sobre** e manuais MCP não mencionam o TARF — ✅ **resolvida (2026-08-09)**

Achado ao revisar os quatro documentos vivos. Não é afirmação falsa como as da §29 — é **omissão**,
e ela aparece justamente no texto voltado ao público.

> **Resolvida na mesma tarde em que a coleta fechou.** A decisão que estava travada ("escrever sem
> número agora ou esperar o fecho") deixou de ser decisão: com 22.476 acórdãos definitivos, o número
> exato é publicável. Corrigidos os três pontos do `about.md`, o `manuais/README.md` e os manuais do
> Claude e do ChatGPT.
>
> **A varredura achou o que a seção não previa.** Além da omissão, três lugares afirmavam _"o acervo
> está em coleta e cresce a cada rodada"_ — verdade quando foram escritos, falsa desde hoje. Aviso
> falso é pior que aviso nenhum: ensina o leitor a desconfiar de um número que já está certo. É a
> mesma frase que saiu do `TarfList.tsx` (5e3fade) e do README dos zips (4c2fdcc); estes três eram os
> últimos. Quem for corrigir omissão em documento vivo, faça a varredura pela afirmação temporal
> também — a omissão está onde se procura, a frase que envelheceu não.

O [about.md](auli-frontend/public/about.md) descreve o acervo em três lugares como "serviços,
perguntas frequentes e pareceres" (linhas 13, 27 e 39). Os acórdãos do TARF estão no chat como fonte
própria, na aba, no MCP e nos zips de download desde 08/08 — quem lê a página conclui que não
existem. A linha 39, que fala do conector MCP, cita "o acervo de pareceres e respostas a consultas"
sem o parâmetro `colecao`.

**Por que não corrigi antes:** o total do TARF mudava a cada rodada de coleta (3.800 de ~22.522), e o
texto do Sobre é do tipo que se escreve uma vez. Corrigir naquele momento significaria ou omitir o
número — o que era aceitável, o Sobre não dava números — ou voltar nele quando a coleta fechasse. A
coleta fechou, e a segunda opção deixou de custar uma segunda visita.

Os manuais em `manuais/` estavam na mesma situação por decisão explícita e registrada: eles ganharam
a descrição do parâmetro `colecao`, mas **não** um total do TARF, para não publicar um número que
mudava toda semana (#132). Com o acervo fechado, o total entrou na mesma regra dos demais — número
exato, mantido à mão.

### 35.1 O README na mesma passada — e por que "~30 mil" seria pior que o número exato — ✅ **resolvida (2026-08-09)**

O `README.md` também omite o TARF: o cabeçalho descreve o acervo como "services, FAQs, legal
opinions (_pareceres_) and administrative notes (_notas_)". Ele carrega números em **quatro**
lugares — cabeçalho (l. 11), linha dos scrapers (l. 222), tabela das coleções (l. 297–299) e linha
de status (l. 315).

> **Eram sete, não quatro.** A varredura por `pareceres` no arquivo achou mais três menções que esta
> seção não tinha contado: a lista de fontes de vetorização (l. 50), o seletor de tipo de consulta do
> frontend (l. 183) e a linha do `build-packs` que dizia derivar "o índice de pareceres" quando
> deriva dois. Contar os lugares de um documento pelo que se lembra dele subconta; contar por `grep`
> não.

**Conferidos em 09/08/2026: os quatro estão exatos.** 4.205 serviços, 19.780 pareceres e 1.947 FAQs
somam 25.932; com os `.md` do `tarf` fecham os 30.332 arquivos de `data/*/docs/`, sem sobra. O
README não está desatualizado — está **incompleto**.

**A armadilha do número redondo.** A tentação natural é trocar os fixos por "~30 mil documentos",
que é o total de hoje. Mas hoje o `tarf` está pela metade: quando a coleta fechar, o acervo vai a
**~48.500** — o arredondamento erra por 60% em poucos dias. Arredondar não impede o apodrecimento,
só o esconde: um número exato e errado alguém corrige, um "~30 mil" vago ninguém audita.

> **A previsão fechou:** 4.205 + 1.947 + 19.780 + 22.476 = **48.408**, contra os "~48.500"
> projetados. O "~30 mil" teria errado por 61%.

**O que muda de verdade quando a coleta fechar:** com 22.590 acórdãos, o TARF sozinho passa a ser
maior que **todos os pareceres somados** (19.780). O cabeçalho não ganha um quarto item na lista —
ganha o **primeiro**.

> Confirmado com 22.476. Os 114 que separam esse número dos 22.590 do portal são **29** sem ementa
> (19 publicados assim pelo tribunal, 10 que o portal declara `ACÓRDÃO INEXISTENTE` — ver #137) mais
> **85** descartados antes do parser na própria coleta.
> A tabela de coleções passou a ser ordenada por volume, com uma linha dizendo que a ordem é o
> conteúdo: o TARF sozinho pesa mais que todos os pareceres.

**Recomendação:** manter a precisão e matar a palavra que apodrece. Hoje se lê "indexed **today**",
sem data — é isso que envelhece, não o algarismo. Um número exato com data nunca fica errado, só
fica antigo, e num projeto de dados abertos ele é **verificável**: quem baixa o `.zip` confere.

> Aplicado: "indexed today" virou "As of 2026-08-09 the corpus is **48.408 documents**".

**Contra gerar do manifesto:** o README é arquivo estático no GitHub. Gerá-lo exigiria script, passo
de CI e um commit a cada mudança, para um documento que se move poucas vezes por ano. O lugar do
número vivo é o frontend, que já lê as contagens dos índices em tempo de execução.

---

## 36. Cache dos scrapers: o remédio é **validação na leitura**, não atomicidade (aberta — 2026-08-11)

Movida para [auli_scraper_pendências.md](auli_scraper_pendências.md) §15.

---

## 37. Busca: termo de **1 caractere** marca meia página (PAGA — 2026-08-20)

Encontrada ao revisar a aba Legislação depois que a linha passou a abrir e mostrar a resposta
(D-LEG-11a). Buscar `impostos competem à União` deixava a letra **`a` marcada dentro de quase toda
palavra** do resultado — "Qu**a**is", "d**a**", "estr**a**ngeiros". O `à` normaliza para `a` e vira
substring de tudo.

A causa estava no [`parseQuery`](auli-frontend/src/shared/textSearch.ts), que fatiava a query por
espaço sem descartar nada. **Não era da Legislação nem regressão**: o `parseQuery` serve seis abas e
sempre se comportou assim — a linha do título já marcava desse jeito. O que mudou foi a
visibilidade, com o corpo da resposta em tela.

### O conserto — e a medição que mudou o desenho

A pendência previa `.filter((t) => t.length > 1)`. **Medir contra os corpora reais mostrou que essa
regra estava errada**: descartar dígito isolado muda o conjunto filtrado. `art 5 do regulamento`
saltaria de 70 para 92 pareceres, de 1.819 para 1.843 acórdãos, de 38 para 46 FAQs — porque `5` está
em 86% dos itens, não em 100%.

O corte ficou em **letra isolada** (`/^[a-z]$/`), não em tamanho. Em português as palavras de uma
letra são todas átonas — `a`/`à`, `e`/`é`, `o` —, o NFD as colapsa nessas três, e as três estão em
**100% dos itens** dos corpora medidos. Dígito isolado passa. Com isso o conjunto devolvido não muda
em aba nenhuma, que é o que autorizou mexer nas seis de uma vez.

O filtro vive no `parseQuery` e não no `highlight` de propósito: o invariante do módulo é que
marcação e filtro consomem a MESMA lista de termos. Consertar só a marcação faria os dois
divergirem.

**Caso-limite decidido:** query inteira de letras isoladas (`a`, `a e o`) devolve a lista inteira,
como a query vazia — mesma regra já documentada no módulo.

### O que ficou de guarda

- `textSearch.test.ts` — a **regra**: letra isolada sai, dígito isolado fica, caso-limite. Roda em
  todo lugar, inclusive no CI, e é ela que pega a regressão de código.
- `textSearch.corpus.test.ts` — a **premissa empírica**, contra os artefatos reais de `public/rs/`
  que o frontend serve, nas seis abas (509 + 372 + 22.476 + 2.276 + serviços + conteúdos). Este
  **se declara pulado onde não há acervo**: `public/rs/*.json` é gerado pelo
  `build-frontend-public.sh` a partir de `data/`, que não é versionado — no CI os arquivos não
  existem. Na prática ele roda na máquina de quem integra uma entrega nova, que é exatamente quem
  pode mudar a premissa.

Verificado por mutação nos dois cenários: com o acervo montado, repondo o defeito morrem quatro
testes; **sem** o acervo (o CI), morre um — o do dígito isolado, na guarda da regra. A cobertura do
CI não depende do dado.

---

## 38. Tributum: a régua está no ar, a estante está vazia (aberta — 2026-08-22)

A seção editorial entrou em quatro passos — **#162** (catálogo único e visualizador de PDF), **#163**
(o critério vira aba e a `autorizacao` vira campo), **#164** (a v2 dos critérios e o rodapé de
Curador) e `ebaced9` (Critérios abre o grupo). No ar está a **política inteira com o conteúdo de
exemplo**: as duas guardas de [types.ts](auli-frontend/src/tributum/types.ts) — `ehPlaceholder`
(D-TRIB-7) e `temPdfHospedado` (D-TRIB-8/10) — existem, têm teste verificado por mutação, e o
`npm test` do [frontend.yml](.github/workflows/frontend.yml) as roda a cada PR. O catálogo tem **9
itens, e os 9 são exemplo**.

### 38.1 O `contato` do Curador: o texto publicado promete o que a tela não mostra

O [tributum-criterios.md](auli-frontend/public/tributum-criterios.md) afirma: "O Curador e o
contato estão no rodapé de cada estante". O bloco `curadores` do
[tributum.json](auli-frontend/public/tributum.json) traz **só `nome`** nas quatro estantes, o campo
`Curador.contato` é opcional, e o [RodapeCurador](auli-frontend/src/tributum/RodapeCurador.tsx)
renderiza o nome sozinho — sem erro, sem aviso. Quem lê o critério e vai ao rodapé não encontra o que
foi prometido.

**Resolvido como pendência de dado, não de código (22/08/2026):** o mantenedor informará o contato
de Wagner Bomfim mais tarde. Até lá o rodapé fica com o nome sozinho — e **o assunto não volta à
pauta**; ele entra quando o dado chegar.

O custo, quando chegar, é **uma linha por estante no JSON**, sem deploy: o rodapé já decide sozinho
entre `mailto:`, link e texto puro. O dado é de outra pessoa, e endereço alheio não se publica por
conta própria — tem de vir de quem será contactado.

O teste `"as quatro estantes declaram curador"` ([types.test.ts](auli-frontend/src/tributum/types.test.ts))
confere o **nome**, não o contato, de propósito — o nome é obrigatório pelo desenho, o contato não.
Se a decisão for exigir contato, a guarda muda no mesmo commit.

### 38.2 O catálogo é de exemplo — e a TAREFA do conteúdo real está escrita, não executada

Os 9 itens (2 artigos, 5 instituições, 1 dataset, 1 análise) têm todos `placeholder: true` e selo na
tela. **Não é defeito:** é a D-TRIB-7 funcionando — só `placeholder: false` explícito publica. Mas
régua sem nada para medir é o estado do Tributum desde o #162.

[TAREFA-TRIBUTUM-CONTEUDO.md](docs/TAREFA-TRIBUTUM-CONTEUDO.md) (22/08/2026) propõe a passagem e vai
além do conteúdo: institui um **regime de conservação** (D-TRIB-17..21) — `verificado_em` em todo
item publicado, `link_status` que **bloqueia o merge** enquanto houver link quebrado, o script
`scripts/tributum-links.mjs` e um workflow trimestral que abre **issue, não PR**. O motivo é
concreto: portal `gov.br` troca UID de página sem redirecionar, e catálogo de links apodrece em
silêncio. **O regime foi recusado — §38.3.** O conteúdo, não.

**Estado: nada disso foi executado.** O `tributum.json` de 71 itens que a TAREFA diz acompanhar
existe em `~/Downloads/tributum.json` (41 KB; 26 artigos, 19 instituições, 20 datasets, 6 análises —
70 com `placeholder: false`), **fora do repositório e não versionado**. Se a TAREFA for adiada, é
esse arquivo que se perde: convém trazê-lo para dentro antes de decidir o resto.

Fica de pé o ponto que a execução não resolve sozinha: **os 71 links foram conferidos por quem
escreveu a TAREFA, em 22/08**, e enquanto ninguém os reconferir aqui, "verificado" é afirmação de
terceiro e não medição nossa.

### 38.3 A decisão: não haverá revalidação trimestral nem issue automática (2026-08-22)

**Decidido pelo mantenedor.** Cai a **D-TRIB-17..21 inteira**: revalidação trimestral,
`verificado_em`, `link_status` bloqueando o merge, o script e o `tributum-links.yml` com `cron` e
`gh issue create`. Do §3 da TAREFA não entra nada. O **conteúdo** — os 71 itens — não depende disso
e segue executável.

**O que se perde, dito sem eufemismo.** A podridão de link é real e é silenciosa: `gov.br` roda
Plone e troca UID de página sem redirecionar, o Ipea migrou de `handle` para `items/uuid`, revistas
OJS movem volumes de lugar. Sem a rodada trimestral, **nada no repositório detecta isso** — o
primeiro a perceber é o leitor que clica, numa estante que afirma curadoria. Um link morto aqui é
pior que uma estante vazia, e essa continua sendo a razão pela qual a TAREFA propôs o regime.

**O que sustenta a decisão.** É a mesma conta da §33.1, e ela pesa mais aqui: o gate da D-TRIB-20
**bloqueia o `main`** até alguém resolver cada `link_status`, de três em três meses, para sempre.
Um `cron` que abre issue que ninguém fecha vira ruído; um gate que ninguém limpa vira `main`
travado. O projeto tem um mantenedor, e o Tributum tem Curador nomeado — cuja tarefa, pelo próprio
critério editorial, é justamente ler, escolher e apresentar. A conferência dos links cabe nessa
pessoa **quando ela mexe no catálogo**, que é quando ela já está com o arquivo aberto, e não numa
data do calendário em que talvez não esteja.

Conferir um link continua possível a qualquer momento — quem edita o catálogo abre o endereço, e
nada disso precisa estar versionado. O que esta decisão recusa é o **regime**: a data no calendário,
a issue que se abre sozinha e o gate que trava o merge.

**Se um dia reabrir**, os fatos que mudariam a conta: um segundo Curador, um link morto encontrado
em produção, ou o catálogo crescer além do que uma pessoa relê ao mexer nele.

---

## 39. O nome próprio do mantenedor: o que o #166 tirou, e as duas decisões que devolveu (aberta — 2026-08-22)

`801e288` (#166) tirou o nome da **prosa** dos documentos. Sobraram três grupos — e os dois primeiros
sobraram por serem decisão de quem tem o nome, não limpeza de texto.

**1. O e-mail no User-Agent do AuliBot — 17 lugares.** `carlos.schellenberger@gmail.com` aparece em
16 arquivos `.rs` (15 crates de scraper; o `rs` duas vezes, em `pareceres.rs` e `tarf.rs`) e na linha
116 de [REGISTRO-restart-incremental.md](docs/REGISTRO-restart-incremental.md). A regra aqui é
**substituir, nunca apagar**: esse e-mail é o canal pelo qual o site raspado pede que o bot pare, e é
sobre ele que se apoiam os cabeçalhos `//! ROBOTS/ACESSO` e a D-PA-ROBOTS (UA institucional +
cortesia de ≥1 s). Bot sem contato é postura pior que bot com contato pessoal. Trocar por canal
não-pessoal — uma caixa do projeto, um endereço de issues — exige que o canal **exista antes**, e os
textos dos cabeçalhos vão na mesma passada, porque descrevem o que o UA declara.

**2. O titular do copyright MIT — 3 lugares:** `LICENSE:3`, `auli-frontend/LICENSE:3` e
`README.md:335`. Aqui o nome não é resíduo de prosa: titular de direito autoral é quem detém os
direitos. Trocar por entidade ("Projeto Auli e Contribuidores") é mudança jurídica, não cosmética, e
só quem cede pode decidir.

**3. Fora de escopo — não mexer.** `Carlos Alberto` nos testes do
[nome_pessoa.rs](auli-server/crates/auli-anon/src/reconhecedores/nome_pessoa.rs#L127) é caso de teste
do reconhecedor; `Carlos Barbosa` em [ESTUDO-anon-ner-v2.md](docs/ESTUDO-anon-ner-v2.md) e
[auli-anon_pendencias.md](docs/auli-anon_pendencias.md) é **município gaúcho**, e o exemplo existe
justamente por ser homônimo de prenome; os nomes nas fixtures de TARF são de terceiros em documento
público raspado. Nada disso é o mantenedor — e uma varredura cega por `carlos` quebraria testes.

**Não há guarda no CI para o nome**, ao contrário da unidade de atendimento
([check-sem-navi.sh](scripts/tools/check-sem-navi.sh), #165). Escrever uma só faz sentido depois de
**1** e **2** decididos: hoje ela reprovaria o próprio `main`.

---

## 40. Serviços + FAQs: a resposta fundia serviços excludentes — prompt v2 e 5 + 10 (aberta — 2026-10-04)

Decisões e mecanismo em [docs/auli_code.md](docs/auli_code.md) §3.4.1 (D-SF-\*). Em resumo: os
serviços são alternativas para situações excludentes (regime geral × Simples Nacional, cidadão ×
empresa), a busca densa traz justamente os irmãos, e o chat — com 30 documentos e um prompt que
pedia "a orientação completa" — fundia regras que não se aplicam juntas. Entraram o `rs.txt` v2,
que proíbe a síntese entre documentos, e o corte para 5 serviços + 10 FAQs.

**O que fica aberto:**

1. **Validação v1 × v2.** Reenviar ao servidor local as perguntas reais em que a mistura foi vista
   e comparar as respostas. Critério: nenhuma afirmação de um documento atribuída a outro; quando
   houver irmãos excludentes, as alternativas aparecem separadas com a condição que decide. O
   `parity-replay.py` reenvia a partir dos logs, mas descarta a resposta — precisa de uma variante
   que a guarde. Atenção: contra logs anteriores a 04/10 ele acusa divergência de contexto por
   construção (D-SF-5).
2. **Replicar o prompt** para os outros 26 estados, **depois** da validação. O `sc.txt` é idêntico
   ao `rs.txt` v1; os demais diferem em ~9 linhas e precisam de merge à mão.
3. **Se o par prompt + corte não bastar:** extrair offline uma **condição de aplicação** por
   serviço, no molde do `extracao-servicos.txt` (só o que estiver explícito no texto). Os serviços
   em que ela sair vazia são exatamente os mal descritos — e essa lista tem valor por si, para
   quem cuida do conteúdo do portal.
4. **Não reabrir sem dado:** as bandas continuam ∞/piso 0. O corte 5 + 10 é teto; a calibragem
   segue a doutrina do `ESTUDO-busca-hibrida.md` §9.
5. **A triagem (D-SF-9) precisa de medida própria.** Três números a ler nos logs depois de uma
   semana de uso: a latência somada (a seção TEMPOS e o `tempo:` da TRIAGEM — o frontend corta em
   70 s); a taxa de falha (linhas `FALHOU` na seção TRIAGEM — cada uma é uma resposta que voltou ao
   contexto integral); e os **descartes errados** — documento descartado que era o certo. Este
   último é o que decide se a triagem fica: ela troca ruído por risco de recall, e o `motivo` de
   cada veredito está no log justamente para essa leitura.
6. **Candidata: o veredito da triagem junto ao bloco do documento** (ex.: `Triagem: condicional —
   <motivo>` no cabeçalho), para a redação saber o que a triagem sinalizou — hoje ele morre no log
   ([REGISTRO-triagem.md](REGISTRO-triagem.md) §7.1). Alavanca barata, **anterior** ao item 3:
   ataca o `condicional` que não vira alternativa e também o `aplica` ignorado (a GIA na 1ª consulta
   da §7 do registro). **Ordem decidida em 04/10/2026: só depois da validação v1 × v2 (item 1)** —
   mexe no prompt e no contexto, e mudar antes contaminaria a comparação. No único caso medido
   (n = 5) não teve efeito, mas ali o irmão real nem foi recuperado; medir com um caso em que foi.
7. **Modo JSON na triagem (`response_format`): adiado até haver a taxa de `FALHOU` do item 5.** Uma
   falha em 5 (o `}}]` da §7 do registro) é amostra pequena demais para justificar um campo novo no
   `auli_llm::LlmParams`. Decidido em 04/10/2026.

---

## 41. FAQs do SP: dois pontos deixados pela revisão do #179 (aberta — 2026-11-02)

Movida para [auli_scraper_pendências.md](auli_scraper_pendências.md) §14.

## 42. MG: o `atendimento2` declara `Disallow: /` — robots desconsiderado (✅ decidida e aplicada — 2026-11-02)

**Fato.** `https://atendimento2.fazenda.mg.gov.br/robots.txt` = `User-agent: *` / `Disallow: /`
(verificado em 02/11/2026). Vale para o host inteiro, inclusive o catálogo de onde o
[`mg.rs`](auli-server/crates/scrapers/auli-scraper-mg/src/mg.rs) tira os 153 serviços — que até hoje
não tinha registro de robots.

**Decisão do mantenedor (02/11/2026): desconsiderar**, no padrão da D-PA-ROBOTS (conteúdo público, LAI,
baixo volume), cobrindo os serviços e a fase 2 das FAQs do MG — a base "SRE - Dúvidas Frequentes" do
CSM, 81 artigos ([ESTUDO-MG-Faqs.md](faqs/ESTUDO-MG-Faqs.md) §3; ratifica a D-MGFAQ-8). Diferente dos
pareceres do RS, que também estão sob `Disallow: /`: lá a coleta se apoia na autorização da própria
SEFAZ-RS; aqui não há autorização da SEF-MG.

Duas exceções à D-PA-ROBOTS, ambas impostas pelo portal:

1. **UA de navegador** (o `USER_AGENT` do kit), não o AuliBot: o ServiceNow marca o AuliBot como
   `isCrawlerBot` e omite o texto do artigo. Os serviços já usam o UA do kit no mesmo host.
2. **Sessão anônima.** A lista da base só vem do POST ao widget "Knowledge Result"
   (`/api/now/sp/widget/ff26f2b1db12220099f93691f0b8f5ce`, payload no formato do
   `Knowledge Portal Service.jsdbx`), que exige o cookie e o token `g_ck` que a página HTML entrega a
   qualquer visitante — sem login, sem credencial. Sem eles a resposta é `invalid_token: true` (é o
   "vazio" do estudo); a `sn_km_api` responde 401.

**Mitigações:** cortesia ≥1 s sem paralelismo, cache, coleta rara (64 requisições: 1 página, 1 POST, 62
artigos — as orientações não são baixadas). **Filtrar pela base** `f18a2fc11bbec61029f686afe54bcbed`: sem filtro a busca devolve 235, porque
inclui a "SRE - Serviços públicos" (`bccaaf011bbec61029f686afe54bcbfc`), que é a base dos serviços já
no acervo.

**Aplicada (02/11/2026)** no [`csm.rs`](auli-server/crates/scrapers/auli-scraper-mg/src/csm.rs): a lista trouxe
81 de 81 (`meta.count`), 62 artigos baixados (as 19 orientações da DOLT/SUTRI ficam fora), 161 perguntas. Medições e decisões em [ESTUDO-MG-Faqs.md](faqs/ESTUDO-MG-Faqs.md) §11.

---

## 43. RJ: o portal da SEFAZ-RJ barra coleta automatizada — serviços de volta pela D-RJ-WAF, FAQs em espera (aberta — 2026-11-02)

Movida para [auli_scraper_pendências.md](auli_scraper_pendências.md) §4 (texto integral, inclusive a
decisão D-RJ-WAF citada no `auli-scraper-rj`, no `atualizar-servicos.sh` e no `check-scraper-boundary.sh`).

---

## 44. O `robots.txt` deixa de ser critério de coleta — regra geral da frota (D-FROTA-ROBOTS) (✅ decidida — 2026-11-07)

**Decisão do mantenedor (07/11/2026): ignorar o `robots.txt` como regra geral da frota.** Vale para todo portal
de SEFAZ, para qualquer coleção (serviços, FAQs, pareceres…) e para os casos futuros, sem decisão caso a caso. O
fundamento é o da D-PA-ROBOTS: conteúdo público (LAI), baixo volume, coleta rara.

**O que não muda — as mitigações da D-PA-ROBOTS continuam obrigatórias:** UA institucional AuliBot com contato
(D-FROTA-UA; UA de navegador só onde o portal exigir, com o motivo no código), cortesia ≥ 1 s entre requisições
sem paralelismo, cache (cada URL uma vez por rodada) e **nunca autenticar**. O `robots.txt` continua sendo lido e
registrado no estudo de cada fonte, como fato, mas não barra a coleta.

**O que a regra fecha:**

- os registros caso a caso — D-PA-ROBOTS, D-ES-ROBOTS, D-AC-ROBOTS, D-BA4 e §42 (MG) — passam a ser
  instâncias desta regra;
- a **D-MTFAQ-3** (`www5` do MT, `Disallow: /` para `*`): a parte de robots está decidida
  ([auli_scraper_pendências.md](auli_scraper_pendências.md) §1);
- as **FAQs da SEFAZ-BA** (`Disallow: /` nos dois hosts), que a triagem de 07/11/2026 deixou à espera desta
  decisão.

**O que a regra não fecha:**

- os bloqueios impostos pelo portal, que não são robots: o WAF do RJ (D-RJ-WAF), o JA3 do GO e do DF, o
  ServiceNow do MG que omite o texto para o AuliBot;
- os pareceres do RS seguem apoiados na autorização da SEFAZ-RS, não nesta regra;
- o motivo "robots restritivo" que BA e CE davam para o UA de navegador deixa de existir. Os dois viram
  candidatos ao AuliBot, com recoleta verificada como a de PE (#202). Não foi feito
  ([auli_scraper_pendências.md](auli_scraper_pendências.md) §11).

---

## 45. Grafo de pareceres: citações compostas viram chaves misturadas no canonizador (aberta — 2026-11-13)

Achado ao atualizar o grafo do RS (13/11). O `canonizar` (`auli-collections/src/canonizar.rs`)
trata cada citação literal como UM dispositivo e extrai os componentes por regex sobre o texto todo.
Numa citação composta, os componentes das duas partes se juntam numa chave que não existe:

- `artigo 23, II, do Livro I, combinado com item II do Apêndice IV do Regulamento do ICMS` →
  `ricms-rs:lI:apIV:art23` (artigo do Livro I + Apêndice IV);
- `inciso IX do artigo 4.º, combinado com a alínea "f" do inciso I do artigo 16, ambos do Livro I
  do RICMS` → `ricms-rs:lI:art4:incIX:alf` (a alínea do art. 16 atribuída ao art. 4).

No RS: **31 ocorrências** já no índice com "combinado com / conjugado com / c/c", **17 chaves**
com Livro e Apêndice juntos. E **32** outras caem na cauda porque a regra de anáfora descarta
"seu/desse/mesmo" mesmo quando a norma está nomeada na própria citação ("…do Regulamento do ICMS,
combinado com o seu Apêndice IV"). Para os "pareceres relacionados" (co-citação por chave
EXATA) o efeito é recall menor: a chave misturada só casa com quem cita o mesmo par.

Correlatos: o inciso no formato `artigo 23, II` (sem a palavra "inciso") é perdido em 36
ocorrências, e o `item` dos Apêndices em romano (`item IX`) não é capturado.

**Proposta (não decidida):** separar a citação composta em uma ocorrência por parte, herdando a
norma de `ambos/todos do …` e de `seu/desse/mesmo Regulamento`; aceitar `artigo N, <romano>` como
inciso e `item <romano>`. Muda chaves do grafo (corrige as 17), por isso pede decisão e uma rodada
de `canonizar` + `grafo` com a comparação antes/depois. **Decisão do mantenedor em 13/11:** por ora,
só a EC com data por extenso entrou (`ec:87/15`); o resto fica aqui.

---

## 46. PRs #242 e #243: abertos, para implementação futura (aberta — 2026-12-11)

Os dois PRs de 14/11 ficam **abertos e sem merge**, marcados pelo mantenedor em 11/12 para
implementação futura. Nenhum dos dois está em produção.

- **#242** (`feat/mcp-pareceres-relacionados`): o `buscar_pareceres` do MCP passa a trazer até 5
  pareceres relacionados por co-citação no grafo, como o chat de Pareceres já faz (só o RS tem
  `dispositivos-index.json`). O CI passou em 14/11. Em 11/12 está 34 commits atrás do `main` e
  **conflita** em 5 arquivos: `auli-cli/src/mcp.rs`, `McpList.tsx`, `docs/auli_code.md` e os dois
  manuais MCP. Depois dele entraram os atalhos `buscar_acordaos`/`obter_acordao` (#254) e a coleção
  `tarf` virou `acordaos` (#250), e o texto do PR ainda fala em "TARF".
- **#243** (`feat/rag-dense-fase0`): a Fase 0 da busca híbrida, só medição (nada de produção muda).
  Nos packs do RS de 13/11, buscando pelo título, que é o número ("PARECER Nº 25148"), o esparso
  põe o próprio parecer em 1º em 92% dos casos, contra 18% do denso (acórdãos: 57% contra 5%). A
  híbrida (RRF, profundidade 10) fica no meio no 1º lugar (47,5%), mas põe o parecer entre os 10
  primeiros em 100% dos casos, contra 50,9% do denso. Para o termo raro, ela não resolve. As Fases 1–4 do
  `docs/Estudo-rag-dense.md` aguardam decisão. Em 11/12 está 33 commits atrás do `main` e o
  merge ainda é limpo.

**Ao retomar:** rebase sobre o `main` e CI de novo nos dois; no #242, resolver os 5 conflitos e
atualizar o texto do PR para a coleção `acordaos`.

**Atualizados em 12/12/2026 (pedido do mantenedor), sobre os nomes de depois do rename `pareceres` →
`consultas` (D-CON-7):** os dois têm a `main` mesclada (merge commit, sem force-push), CI verde e
merge limpo. Seguem **abertos**: o merge é decisão do mantenedor.

- **#242** refeito, não rebaseado: o merge da `main` deixou a árvore igual à `main`, e um commit novo
  traz a implementação no miolo comum das buscas (`AuliMcp::buscar`), só na coleção `consultas`. Vale
  para o `buscar_consultas` e para a obsoleta `buscar_pareceres` com `colecao` consultas; os acórdãos
  não mudam. Título agora "o buscar_consultas traz as consultas relacionadas por grafo (RS)".
  Conferido numa instância de lab: RS 3 resultados + 2 relacionadas marcadas; SC e acórdãos sem nada
  novo.
- **#243**: o harness usava `Kind::Tarf`/`Kind::Pareceres` e não compilava. Agora usa
  `Kind::Acordaos`/`Kind::Consultas`, e o "Reproduzir" do relatório usa o `AULI_F0_KINDS` de hoje. As
  medições de 14/11 ficam como registro, com os nomes de então.

---

## D-NAMING (pendência separada — MG, NÃO é do GO) — ✅ resolvida em 01/11/2026

Política da frota: separador sigla–UF sempre `-`. O `orgao` do **MG** passou de `"SEF/MG"` para
`"SEF-MG"` em [`auli-scraper-mg/src/mg.rs:241`](auli-server/crates/scrapers/auli-scraper-mg/src/mg.rs#L241),
o mesmo do `registry.toml`, num commit próprio (fora do squash das FAQs do MG). Verificação: o snapshot foi
refeito do cache de serviços coletado sem cache na mesma noite (02/11 00:34Z), para a diferença ficar
isolada — 153 de 153 itens com `SEF-MG`, nenhuma outra mudança no snapshot, nos 153 `.md` e nos JSONs de
`raw/`; packs refeitos. O "SEF/MG" que sobra dentro de algumas descrições é texto do portal (ingerido como
está), e o `config/prompts/mg.txt` também escreve "SEF/MG" em prosa — nenhum dos dois é o campo `orgao`.

---

## Itens relacionados (revisões de código anteriores)

- **`public/<id>/servicos.json` (~660KB) e contratos do engine — ✅ resolvido:** o `build-frontend-public.sh`
  copia só os artefatos que a UI busca (per-público + index + `faqs-tree.json` + `ref/`), prefixando
  com `<id>-`; os contratos `<id>-{faqs,servicos}.json` **não** vão para `public/`.
- **Gate de coleção no frontend — ✅ resolvido (auditoria #4):** `ServicosList` gateia em
  `hasCollection` como as irmãs; coleção ausente rende `CollectionEmpty` (sem 404). **Menor/aberto:**
  [Home.tsx](auli-frontend/src/pages/home/Home.tsx) ainda lista as abas de forma estática (a barra
  mostra todas), mas cada lista se auto-gateia — logo estados sem uma coleção mostram
  `CollectionEmpty`, não erro.
- **Prompts `config/prompts/*.txt` — ✅ resolvido (TAREFA-MARCADORES, #129):** a nota da auditoria #14
  registrava que os prompts divergiam no marcador de serviço (`rs.txt` tinha `## servico`;
  `sc/pr/sp.txt` só `## pergunta`). Os quatro invólucros do contexto RAG viraram um só
  (`## documento {i}: {rótulo}`) e os 31 prompts foram alinhados no mesmo commit do código.
  Conferido em 08/08/2026: **32 de 32** prompts de RAG citam `## documento`, **nenhum** cita
  `## servico` (os três de fora — `extracao*.txt`, `sinopse.txt` — não consomem contexto RAG).
- **Comentário histórico:** [derive_faqs.rs:29](auli-server/crates/auli-collections/src/derive_faqs.rs#L29)
  cita `EmbedStrategy::QuestionKey` (tipo já removido) — referência de lineage, cosmética.
- **Formato de links/slugs não uniforme — aceito (não corrigir por ora):** FAQs do RS emitem
  `[texto](url)`; os serviços (RS/SC/PR/SP/MG) emitem `texto "url"`. O `linkify.tsx` do frontend
  linkifica URLs cruas nos dois casos, então funciona, mas o texto enviado ao LLM não é homogêneo.
  Idem os slugs de servidores: `servicos-a-servidores-publicos` (RS/SC) vs `servicos-a-servidores`
  (SP). Uniformizar re-gera todos os packs (muda o texto embarcado / o espaço vetorial) sem ganho
  funcional — **documentado como dívida aceita**.
