# REGISTRO-scrapers — como cada portal foi investigado

> **Documento de MANUTENÇÃO, não de arquivo.** Um relatório por fonte: 14 de **serviços** por
> entidade + 1 de **pareceres** (RS), o **TARF** e 14 de **FAQs** (RS, SC, PR, SP, MG, MS, MT, GO, DF, AM, MA, PE, CE e RN). Cada seção registra como o portal foi investigado, o que ele
> tem de peculiar e por que o scraper faz o que faz — coisas que o CÓDIGO usa mas não explica, e que
> não estão documentadas em lugar nenhum do lado de lá.
>
> É o que se lê quando um scraper quebra: a cadeia TLS incompleta do AC, o WAF que só passa por
> `curl` no GO e no DF, o RSC flight do Next.js no AM, o catálogo hardcoded dentro do bundle JS no
> AP e no RR. Recuperar isto significaria refazer a investigação portal a portal, contra sites que
> já podem ter mudado.
>
> Referenciado por `SCRAPERS.md` (uma âncora por entidade), `docs/auli_pendencias.md` e comentários
> nos crates — âncoras `docs/REGISTRO-scrapers.md#<uf>` e `#rs-pareceres`. Renomeado de
> `descobertas.md` em 08/08/2026, para o nome dizer o que ele é.

## Índice

- [AC — Carta de Serviços SEFAZ-AC (sefaz.ac.gov.br)](#ac)
- [AL — SEFAZ-AL / Portal Alagoas Digital](#al)
- [AM — Portfólio de Serviços da SEFAZ-AM](#am)
- [AP — Portal SEFAZ-AP (www.sefaz.ap.gov.br)](#ap)
- [DF — SEFAZ-DF (Distrito Federal)](#df)
- [ES — Conecta Cidadão / portal.es.gov.br (SEFAZ-ES)](#es)
- [MA — Portal de Serviços SEFAZ-MA (portal-sgc.sefaz.ma.gov.br)](#ma)
- [PA — Ecossistema de serviços da SEFA-PA](#pa)
- [PB — SEFAZ-PB (Paraíba)](#pb)
- [RN — SEFAZ-RN (Rio Grande do Norte)](#rn)
- [RO — Agência Virtual SEFIN-RO](#ro)
- [RR — SEFAZ-RR (Roraima)](#rr)
- [SE — SEFAZ-SE (Sergipe)](#se)
- [TO — Carta de Serviços SEFAZ-TO (servicos.to.gov.br)](#to)
- [RS Pareceres — Portal de Legislação / Consultas Formais Respondidas](#rs-pareceres)
- [TARF — Tribunal Administrativo de Recursos Fiscais do RS (tarf.sefaz.rs.gov.br)](#tarf)
- [RS FAQs — Perguntas Frequentes do Portal de Serviços da Receita (atendimento.receita.rs.gov.br)](#rs-faqs)
- [SC FAQs — Perguntas Frequentes da SEF-SC (www.sef.sc.gov.br/perguntas)](#sc-faqs)
- [PR FAQs — Perguntas Frequentes do SAC da SEFA-PR (atendimento.fazenda.pr.gov.br/sacsefa)](#pr-faqs)
- [SP FAQs — Perguntas Frequentes da SEFAZ-SP (listas SharePoint por subsite)](#sp-faqs)
- [MG FAQs — Perguntas Frequentes do Portal SPED MG e da Base de Conhecimento do CSM](#mg-faqs)
- [MS FAQs — Perguntas Frequentes da FAQ do Fale Conosco MS (www.faleconosco.ms.gov.br/faq)](#ms-faqs)
- [MT FAQs — Nota MT, site da SEFAZ (www5) e Portal MT](#mt-faqs)
- [GO FAQs — Perguntas Frequentes do site Orientação Tributária (orientacaotributaria.sefaz.go.gov.br)](#go-faqs)
- [DF FAQs — Perguntas e Respostas do Portal da Receita e Perguntas Frequentes do ISS/NFS-e](#df-faqs)
- [AM FAQs — Perguntas Frequentes das páginas do Portfólio de Serviços (www.sefaz.am.gov.br)](#am-faqs)
- [MA FAQs — Perguntas Frequentes do Portal SGC (portal-sgc.sefaz.ma.gov.br/portal/perguntas-frequentes)](#ma-faqs)
- [PE FAQs — Perguntas e Respostas do IPVA e do ITCMD (www.sefaz.pe.gov.br/Servicos/…/Perguntas-e-Respostas.aspx)](#pe-faqs)
- [CE FAQs — Perguntas e respostas do Portal de Serviços da SEFAZ-CE (portalservicos.sefaz.ce.gov.br)](#ce-faqs)
- [RN FAQs — FAQ do programa Nota Potiguar (np.sefaz.rn.gov.br/portal)](#rn-faqs)
- [ES FAQs — portal Receita Orienta (s1-internet.sefaz.es.gov.br/ReceitaOrienta)](#es-faqs)
- [PB FAQs — páginas de informação do portal institucional (www.sefaz.pb.gov.br/info/…)](#pb-faqs)
- [PA FAQs — perguntas e respostas do site antigo da SEFA (antigo.sefa.pa.gov.br)](#pa-faqs)
- [PA serviços — o catálogo `pis` do WordPress do site novo (site-sefa-wordpress.sefa.pa.gov.br)](#pa-servicos-pis)
- [RO FAQs — as seções-pergunta das fichas da Agência Virtual (agenciavirtual.sefin.ro.gov.br)](#ro-faqs)
- [PI FAQs — as páginas de Documentos Eletrônicos e o PDF da FAQ da EFD (portal.sefaz.pi.gov.br)](#pi-faqs)
- [AC FAQs — a aba de perguntas do post "Isenção de ICMS para PCD" (sefaz.ac.gov.br)](#ac-faqs)
- [BA FAQs — o "Perguntas e Respostas" do Plantão Fiscal (portal.sefaz.ba.gov.br) e três páginas do site novo](#ba-faqs)
- [RJ FAQs — as dúvidas frequentes de Pagamentos, DECLAN-IPM e Ouvidoria (portal.fazenda.rj.gov.br)](#rj-faqs)
- [RJ pareceres — as consultas tributárias respondidas pela SUT (portal.fazenda.rj.gov.br/consulta-tributaria)](#rj-pareceres)
- [MG consultas — as Consultas de Contribuinte da DOLT/SUTRI pelo índice do LegisFácil (legisfacil.fazenda.mg.gov.br)](#mg-consultas)
- [MG acórdãos — os acórdãos do CC/MG pelo Diário Eletrônico e a trilha pela consulta por matéria](#mg-acordaos)
- [PE consultas — as Resoluções de Consulta da DLO pelo PDF consolidado (www.sefaz.pe.gov.br)](#pe-consultas)
- [PE acórdãos — os acórdãos do TATE pelas bibliotecas de inteiro teor (www.sefaz.pe.gov.br/Servicos/TATE)](#pe-acordaos)
- [MT consultas — as respostas às consultas tributárias pela base Domino da SEFAZ (app1.sefaz.mt.gov.br)](#mt-consultas)
- [MT acórdãos — as ementas do Conselho de Contribuintes pela Plenária Virtual (conecta.sefaz.mt.gov.br)](#mt-acordaos)
- [ES acórdãos — os acórdãos e as súmulas do CERF pela Consulta On-line (www3.sefaz.es.gov.br/cerf)](#es-acordaos)
- [GO consultas — os pareceres da GEOT pela árvore por assunto (appasp.economia.go.gov.br/pareceres)](#go-consultas)
- [MS acórdãos — os acórdãos e as súmulas do TAT pela Pesquisa de Acórdãos (www.sefaz.ms.gov.br)](#ms-acordaos)
- [DF acórdãos — os acórdãos do TARF pela consulta da Receita e as súmulas do portal do TARF](#df-acordaos)
- [BA acórdãos — os acórdãos das Câmaras do CONSEF pela listagem de arquivos da SEFAZ](#ba-acordaos)
- [GO acórdãos — os acórdãos do CAT pela busca de decisões e as súmulas do portal da Economia](#go-acordaos)
- [SE consultas e acórdãos — os pareceres da SEFAZ e os acórdãos do CONTRIB nas bibliotecas do SharePoint](#se-consultas-acordaos)
- [PB acórdãos — os acórdãos do CRF-PB pela Legislação da SEFAZ e as 4 súmulas](#pb-acordaos)
- [PI acórdãos e consultas — o TARF/PI e os pareceres da UNATRI pela busca do Portal da Legislação](#pi-acordaos)
- [RO acórdãos — os acórdãos do TATE pelos arquivos anuais e pelos posts do WordPress, as súmulas e os enunciados](#ro-acordaos)
- [RO consultas — os pareceres da GETRI pela busca de legislação da SEFIN](#ro-consultas)
- [AM acórdãos — os acórdãos do CRF-AM pela Consulta de Decisões](#am-acordaos)
- [RR acórdãos e consultas — as resoluções do CRF e as soluções da DPAF pelo Acervo Contencioso](#rr-acordaos)
- [AP acórdãos — os acórdãos do CERF/AP nas pastas do SIGDoc](#ap-acordaos)
- [MA acórdãos e consultas — o TARF/MA e as soluções de consulta pelo Diário Oficial do Estado](#ma-acordaos)
- [ES consultas — os pareceres da GETRI (s1-internet.sefaz.es.gov.br, "Pareceres Tributários")](#es-consultas)
- [DF consultas — as soluções e as ineficácias da COTRI pela API da Receita (ww1.receita.fazenda.df.gov.br)](#df-consultas)
- [AL consultas — os pareceres da Gerência de Tributação pela API do GCS (gcs2.sefaz.al.gov.br)](#al-consultas)

---

<a id="ac"></a>

# Relatório de descoberta — Carta de Serviços SEFAZ-AC (sefaz.ac.gov.br)

**Data:** 2026-07-06 · **Escopo:** descoberta + base para a 21ª entidade. · **Órgão:** Secretaria de
Estado da Fazenda do Acre (SEFAZ-AC). · **Robots:** desconsiderado (decisão do usuário).

> **TL;DR — WordPress + Elementor, HTML server-rendered (sem wp-json).** A "Carta de Serviços"
> (`?page_id=6732`) lista **17 serviços** agrupados em categorias (Notas Fiscais / Cadastros / IPVA +
> Geral); cada serviço é um **post** (`?p=NNNNN`) com descrição rica. O scraper: parseia a Carta →
> serviços (título, categoria, post) → busca cada post → extrai o corpo (`.elementor-widget-theme-post-content`).
> **⚠️ Gotcha TLS:** o servidor manda o **intermediário ERRADO** (Sectigo RSA OV antigo) faltando o
> **R36** (emissor real do leaf) → curl/rustls/certifi rejeitam. Fix: embutir o R36 como trust anchor
> (igual MA; provado).

---

## Plataforma

- **WordPress + Elementor** (título "Carta de Serviços"; `wp-content`, classes `elementor-*`). HTML
  server-rendered. **`wp-json` = 404** (REST API desativada) → não há JSON; parseamos o HTML.
- URL da Carta: `https://sefaz.ac.gov.br/2021/?page_id=6732`.

## ⚠️ TLS — cadeia quebrada (intermediário errado)

O servidor envia 2 certs: o **leaf** (`*.sefaz.ac.gov.br`, emitido por *Sectigo … CA OV **R36***) e um
intermediário **ERRADO** (*Sectigo RSA Organization Validation Secure Server CA*, um CA antigo que NÃO
emitiu o leaf). Falta o **R36** → nem o store do sistema nem o bundle Mozilla (certifi/rustls) fecham a
cadeia (`CERTIFICATE_VERIFY_FAILED`). Fix (provado): baixar o R36 do AIA do leaf
(`http://crt.sectigo.com/SectigoPublicServerAuthenticationCAOVR36.crt`) e **embuti-lo como trust
anchor** no rustls (`RootCerts::new_with_certs(&[R36])`) — o leaf encadeia direto nele. Mesmo padrão do
MA (PEM embutido no crate). O R36 é emitido pela *Sectigo Public Server Authentication Root R46*.

## Catálogo — a Carta (`?page_id=6732`)

Seção "Lista de Serviços": cards agrupados por **categoria** (heading `Serviços …`), cada card com
título + link `?p=NNNNN` (o post do serviço) + "Acesse a descrição completa do serviço »". **17 serviços:**

| categoria | nº | exemplos |
|---|---|---|
| (Geral) | 6 | Isenção de ICMS para PCD, Consulta Tributária, Certidão Negativa de Débitos, Notas Fiscais, Gráficas, Diversos |
| Notas Fiscais e Documentos Eletrônicos | 3 | Emitir Nota Fiscal Avulsa (Floresta / Mercadorias / Conserto) |
| Cadastros | 4 | Domicílio Eletrônico, Sefaz Online, Cadastro de Contribuintes, Cadastro de Credores |
| IPVA | 4 | IPVA Isenção (Táxi/Mototáxi, PCD, PJ), IPVA Baixa de débito |

Parse (regex): na seção "Lista de Serviços", casar `href="…?p=(\d+)">TÍTULO` (ignorar "Acesse…"),
atribuir a categoria pelo heading `Serviços …` anterior; dedup por post id.

## Detalhe — o post (`?p=NNNNN`)

O corpo do serviço (descrição rica) está no container **`.elementor-widget-theme-post-content`**
(aparece **1× por post** — isola do header/footer/sidebar). Extrair com o crate `scraper` (DOM):
`select(".elementor-widget-theme-post-content").text()` → `clean`. Ex. (IPVA Isenção Táxi): *"São
isentos de IPVA, além dos veículos reconhecidos pela Lei Complementar nº 114/2002, os veículos
destinados à condução de passageiros…"*.

## Modelagem (v1)

- **titulo** = título do card na Carta; **descricao** = corpo do post (`.elementor-widget-theme-post-content`).
- **classe** = a categoria (Geral / Notas Fiscais e Documentos Eletrônicos / Cadastros / IPVA).
- **público** = único "Serviços" (sem eixo de audiência). `ocorrencias` = {Serviços × categoria}.
- **link** = `https://sefaz.ac.gov.br/2021/?p={post}`; identidade = o post. **órgão** = "SEFAZ-AC".
- Guard = piso ~15 (os 17 da Carta).

## Pontos de decisão (D-AC*)

1. **D-AC-TLS** — embutir o intermediário R36 (Sectigo) como trust anchor (rustls), pois o servidor
   manda a cadeia errada. Documentar como exceção; se o cert for reemitido, o handshake avisa.
2. **D-AC-FONTE** — HTML (WordPress/Elementor), sem wp-json. Carta (`page_id=6732`) → 17 posts de serviço.
3. **D-AC-ROBOTS** — desconsiderado (decisão do usuário); coberto pela política D-PA-ROBOTS (UA AuliBot).
4. **Fragilidade** — parse de HTML Elementor (classes estáveis: `elementor-widget-theme-post-content`,
   headings `Serviços …`, links `?p=`); guard de contagem avisa se a Carta mudar.

## Evidência

Em `scratchpad/ac/`: `page.html` (a Carta), `post.html` (um serviço), `r36.pem` (intermediário Sectigo),
`chain.txt` (a cadeia quebrada). wp-json = 404.

---

<a id="al"></a>

# Descoberta — SEFAZ-AL (Secretaria de Estado da Fazenda de Alagoas)

- **UF:** AL
- **Órgão:** SEFAZ-AL
- **Fonte:** Portal Alagoas Digital (catálogo whole-of-government do estado)
- **Data da descoberta:** 07/07/2026
- **Status:** ✅ Fonte tier-1 confirmada. Pronto para TAREFA de implementação.
- **Escopo decidido:** apenas SEFAZ-AL (60 serviços). Multi-órgão fica de fora por ora (ver §9).

---

## 1. TL;DR

A SEFAZ-AL não mantém portal de serviços próprio: seus serviços vivem no **Portal Alagoas Digital**, um catálogo estadual único que serve os 71 órgãos do estado através de uma **API REST pública, documentada e sem autenticação**, publicada pelo próprio governo como "Dados Abertos".

Coleta: uma chamada filtrada por `organ_id` devolve os 60 serviços da SEFAZ; cada serviço é enriquecido por uma chamada de detalhe estruturada que mapeia quase 1:1 para o `ServicoRaw`. Sem HTML server-rendered, sem headless, sem auth. É a fonte mais limpa desde o RS.

---

## 2. Hierarquia discovery-first (o que foi avaliado)

| Camada | O que é | Veredito |
|---|---|---|
| **API REST `/api/v1`** | JSON público documentado, sem auth | ✅ **ESCOLHIDA** — tier-1 |
| HTML server-rendered `/orgaos`, `/orgao/{id}` | Portal paginado (`?page=N`) | ❌ Desnecessário — a API cobre tudo |
| Guia de Serviços `/guia-de-servicos*` | Páginas de serviço renderizadas | ❌ Mesmos dados, versão HTML |
| Headless | — | ❌ Nunca (doutrina) |

A própria página `/api/` documenta o contrato com a linha textual **"Autenticação: Não necessária"**. Não é inferência — é declaração da fonte.

---

## 3. Endpoint e parâmetros

**Base:** `https://alagoasdigital.al.gov.br/api/v1`

| Recurso | Uso no scraper |
|---|---|
| `GET /services.json?organ_id={UUID}` | Lista os 60 stubs da SEFAZ. **Filtro funciona** (confirmado: 60 filtrado == 60 client-side). |
| `GET /services/{id}.json` | Detalhe estruturado completo de cada serviço. |
| `GET /organs.json` | Resolve o `organ_id` da SEFAZ e valida que segue ativo. |

**`organ_id` da SEFAZ-AL:** `e1799779-d21d-411e-8387-03cbc106c6c1`

> ⚠️ **Nota sobre o filtro `organ_id`:** ele funciona com o UUID. A doc diz "passar no tipo inteiro" — está **errada** (os IDs não são inteiros). Ignore essa linha da doc. Alternativa robusta: puxar `services.json` inteiro (1664 itens, array único, sem paginação) e filtrar client-side por `organ == UUID`. Ambos os caminhos dão os mesmos 60.

---

## 4. Guardas dinâmicas (lição CE)

**Nunca hardcodar 60.** Os 60 são o valor observado hoje, não um contrato.

Sequência de guarda:

1. Resolver `organ_id` da SEFAZ via `organs.json` (procurar `acronym == "SEFAZ"` e `nature == "Estadual"`) — não hardcodar o UUID tampouco; derivar.
2. Buscar a lista filtrada; **ler o comprimento do array em runtime**.
3. Bail se o array vier vazio (miss). Array vazio = fonte quebrada ou UUID mudou, não "SEFAZ sem serviços".
4. Guard de coerência: todo item da lista deve ter `organ == UUID_SEFAZ`. Item fora do órgão = filtro falhou silenciosamente → bail.
5. **Escrever cache só depois de todas as guardas passarem.**

---

## 5. Schema do serviço → `ServicoRaw`

Detalhe confirmado com serviço real ("Regularização Espontânea Simples Nacional - SEFAZ", `588fba6f8c36c7239917ff55`). Campos:

| Campo API | Tipo | Destino / tratamento |
|---|---|---|
| `id` | string (ObjectId) | id do serviço |
| `name` | string | título |
| `active` | **bool** no detalhe | flag |
| `agendavel` | bool | metadado |
| `description` | **HTML + entidades** | `clean()`: strip tags + decode entidades |
| `free` / `maturity_level` | bool / string ("Semi-digital") | metadados |
| `other_informations` | **HTML + entidades** | canais/contato; `clean()` |
| `steps[]` | array | `title`, `description` (HTML), `cost{coin}`, `providing_channels[]{description,type}` |
| `estimated_time` | obj | `min`/`max` (podem ser null), `description` (HTML), `unit`, `type` |
| `applicants[]` | array | `type` (Cidadão/Empresa), `requirements` (string, pode vir "") |
| `audiences[]` / `categories[]` | array de taxonomia | `{id, name}` — normalizável se for facetar |
| `date` / `date_modified` | string `DD/MM/YYYY HH:MM` | parse de data |
| `organ` | string (UUID) | chave de faceta / guard de coerência |
| `url` / `url_relativa` | string | link canônico |

Cobertura: onde a SEFAZ preenche, preenche bem (steps com canais tipados, estimated_time, applicants). Alguns campos vêm esparsos (`requirements: ""`, `min/max: null`) — isso é característica da fonte, ingerir como está.

---

## 6. Pegadinhas de serde (para o TAREFA)

1. **`active` muda de tipo entre endpoints:** vem **string** `"true"` no `organs.json` e **bool** `true` no detalhe do serviço. `OrganRaw` e `ServicoRaw` precisam de deserializers diferentes, ou um custom que aceite ambos.
2. **Todo texto é HTML + entidades HTML** (`&ccedil;`, `&atilde;`, `<p>…</p>`). O `clean()` precisa strippar tags **e** decodificar entidades. Não basta remover `<>`.
3. **Datas em `DD/MM/YYYY HH:MM`** — não ISO.
4. **Dois formatos de ID de órgão convivem:** ObjectId Mongo legado (`596e172e…`) nos órgãos antigos, UUID (`e1799779…`) nos novos. SEFAZ é UUID. `organ_id` sempre string.
5. **`providing_channels[].type` é enum** (visto: `WEB`, `TELEFONE`). Não hardcodar o conjunto — o enum completo (provável: PRESENCIAL, EMAIL, APP…) só se revela varrendo os 60. Mini-lição-CE: descobrir dinâmico, tratar desconhecido como fallback, não como panic.

---

## 7. Quirks de dado da fonte (ingerir como está, não "consertar")

- **"Isenção de IPVA"** está tagueada sob o órgão **ARSAL** (`596e172e…`), não SEFAZ, apesar do texto dizer "perante a SEFAZ". Inconsistência de cadastro na origem. Com escopo SEFAZ-only, esse serviço **não entra** — decisão consciente, documentada aqui para não parecer omissão.

---

## 8. Estratégia de coleta

```text
1. GET organs.json → derivar UUID da SEFAZ (acronym=SEFAZ, nature=Estadual)
2. GET services.json?organ_id={UUID} → N stubs (N=60 hoje)
3. guardas §4 (bail se vazio ou incoerente)
4. para cada id: GET services/{id}.json   [≥1s entre chamadas; honrar --usecache; miss=bail]
5. clean() em cada campo HTML (strip tags + decode entidades)
6. escrever cache só após guardas
```

- **User-Agent:** `AuliBot/0.1 (github.com/oxschellen/auli; <contato>)`
- **Rate limit:** ≥1s. 60 detalhes ≈ 60s. Aceitável.
- **Cache:** `--usecache`, miss = bail.
- **Fetch:** array único (sem paginação) simplifica; uma chamada de lista + 60 de detalhe.

---

## 9. Decisões

- **D-AL-1 — Escopo SEFAZ-only.** Coletar apenas os 60 serviços do órgão SEFAZ, via filtro `organ_id`. O Portal Alagoas Digital é multi-órgão (1664 serviços, 71 órgãos) e seria a realização pura do D-PA-ACERVO — mas isso puxa saúde/trânsito/crédito para o acervo e sai do escopo "acervo das SEFAZes". O scraper nasce pronto para virar multi-órgão depois: basta relaxar o filtro. Oportunidade multi-órgão registrada, não implementada.
- **D-AL-2 — robots.txt / civic-purpose (PENDENTE de confirmação).** A API é publicada pelo próprio governo como "Dados Abertos" (LAI), sinal civic-purpose forte que praticamente esvazia a questão robots. Confirmar o conteúdo de `robots.txt` e formalizar como decisão D-XX (disregard justificado por LAI, se aplicável), no padrão das demais UFs.

---

## 10. Pendências antes do TAREFA

- [ ] `curl -sA "AuliBot/0.1" https://alagoasdigital.al.gov.br/robots.txt` — fechar D-AL-2.
- [ ] Varrer os 60 detalhes uma vez para enumerar o enum completo de `providing_channels[].type` (§6.5).
- [ ] Confirmar comportamento de `applicants[].requirements` quando preenchido (só vimos string vazia) — pode ser string ou array em outros serviços.

---

<a id="am"></a>

# Relatório de descoberta — Portfólio de Serviços da SEFAZ-AM

**Data da coleta:** 2026-07-05 · **Escopo:** só descoberta (nenhuma linha de scraper). · **Alvo:**
`https://www.sefaz.am.gov.br/portfolio-servicos/todos`

> **TL;DR.** O portal é **Next.js App Router** (não Pages Router). A hipótese da tarefa
> (`__NEXT_DATA__` / `/_next/data/{buildId}/*.json`) está **refutada**: não há `__NEXT_DATA__` nem
> rota `/_next/data`. Os dados vêm como **RSC (React Server Components) flight**, obtido com o header
> **`RSC: 1`** na própria URL da página (`text/x-component`) — ou inline no HTML via `self.__next_f.push`.
> **A listagem inteira e o conteúdo COMPLETO de cada detalhe (todos os accordions) vêm server-rendered
> numa única resposta cada — ZERO XHR lazy.** Rota de menor atrito confirmada: `ureq` GET + parse do
> flight RSC. Sem headless no scraper (headless foi usado só aqui, para *verificar* que não há XHR).

---

## Fase 1 — Framework e transporte

- `GET /portfolio-servicos/todos` → **HTTP/1.1 200**, `Server: Apache`, `Content-Type: text/html`.
  Header revelador: **`Vary: RSC,Next-Router-State-Tree,Next-Router-Prefetch`** → **Next.js App Router**.
- `grep -c __NEXT_DATA__` = **0**. Não há `/_next/data/{buildId}/…`. **buildId é irrelevante** para a
  coleta: o App Router serve o flight RSC pela própria URL + header `RSC: 1` (o `buildId` aparece no
  flight mas não é parâmetro de nenhuma rota de dados). → A restrição "extrair buildId por deploy" da
  tarefa **não se aplica** a este portal.
- Cookie de sessão sticky (`OLSESSIONID=sticky.sefazN`) — irrelevante para GETs anônimos.

**Como obter o JSON (as duas vias, equivalentes):**

```bash
# via A (recomendada): flight RSC puro
curl -s -H 'RSC: 1' 'https://www.sefaz.am.gov.br/portfolio-servicos/todos' -o todos.rsc      # text/x-component
# via B: inline no HTML
curl -s 'https://www.sefaz.am.gov.br/portfolio-servicos/todos' | grep -o 'self.__next_f.push(\[1,"'  # presente
```

## Fase 2 — Listagem (árvore de serviços)

No flight, o componente de listagem é `["$","$L8",null,{"items":[…]}]`. `items` é a **árvore pura em
JSON**: categoria → (subcategoria opcional) → serviço. Extração = achar `{"items":[` e ler o array por
balanceamento de colchetes.

- **19 categorias** de topo, **61 nós** de categoria/subcategoria, **278 serviços-folha**.
- Folhas em profundidade 2 (76) ou 3 (202) — nem toda categoria tem subcategoria.
- **Contagem bate com o contador dinâmico da página: 278 = "278 serviços encontrados"** ✅ (nunca
  hardcodar; ler sempre da árvore/contador — lição CE respeitada).

**Nó-folha (serviço) — mapa de campos → snapshot:**

```json
{ "id": 882,
  "name": "Pedir Inscrição Estadual: Comércio, Indústria Não incentivada e Transportes",
  "description": "Permite a obtenção de inscrição estadual para pessoas jurídicas …",
  "url": "/portfolio-servicos/detalhes/882?profile=todos",
  "actions": [ {"label":"Iniciar","url":"https://sistemas.sefaz.am.gov.br/…"},
               {"label":"Chat","url":"https://tawk.to/chat/…"},
               {"label":"Agendar Serviço","url":"https://online.sefaz.am.gov.br/agendamento/novo/882…"} ],
  "fontAwesomeIconClassName": null, "children": [] }
```

| campo do nó | → snapshot | observação |
|-------------|-----------|-----------|
| `id` | identidade | inteiro; = id da página de detalhe |
| `name` | `titulo` | — |
| `description` | `descricao` (curta) | = `resumo` do detalhe |
| `url` | `link` | interno `/portfolio-servicos/detalhes/{id}` **ou** externo/submenu (Fase 5) |
| `actions[]` | ações/atributos | botões (Iniciar/Chat/Agendar); "Agendar" ⇒ agendável (Fase 4) |
| `path` (breadcrumb, no detalhe) | categoria/classe | árvore de categoria também dá o caminho |

## Fase 3 — Detalhe (ponto crítico) — **RESOLVIDO**

Página `/portfolio-servicos/detalhes/{id}?profile=todos`, também RSC. O objeto `serviceDetails` vem
embutido no flight:

```json
{ "id":882, "name":"…", "url":"https://sistemas.sefaz.am.gov.br/…",  // destino "Iniciar"
  "resumo":"…",                         // = "O que é" / RESUMO (texto plano)
  "perfis":["Pessoa Jurídica"],         // público(s) — ver Fase 4
  "visibleSections":["RESUMO","PUBLICO_ALVO","COMO_PROCEDER","DOCUMENTACAO","LEGISLACAO","PERGUNTAS_FREQUENTES","CONTATO"],
  "comoProcederHtml":"$a", "documentacaoHtml":"$b", "perguntasRespostasHtml":"$c",  // refs de chunk
  "descricaoHtml":"<p>…</p>", "legislacaoHtml":"<p>…</p>",   // HTML inline
  "setorResponsavel":{"nome":"GERENCIA DE CADASTRO","sigla":"GCAD"},
  "email":"gcad@sefaz.am.gov.br", "phone":"(92) 3026-4641 / 4944", "tempoMedioEmDias":20,
  "taxa":{"descricao":null,"valor":null}, "chatUrl":"…", "podeSerAvaliado":true,
  "actions":[…], "canaisAtendimento":[…] }
```

**De onde vem o conteúdo dos accordions (a pergunta crítica):**

- **Tudo na resposta única do detalhe.** As seções longas usam **referências de chunk do flight**
  (`"$a"/"$b"/"$c"`), que resolvem para chunks-texto **no mesmo payload** no formato `a:T<hexlen>,<html>`
  (ex.: `comoProcederHtml → $a → a:Td68,<p>As solicita&ccedil;&otilde;es …`). `documentacaoHtml → $b`,
  `perguntasRespostasHtml → $c` idem (os chunks vêm colados ao anterior, sem `\n` — cuidado no parser).
  `resumo`, `descricaoHtml`, `legislacaoHtml` vêm **inline**.
- **Verificação empírica (headless, só para provar):** renderizei 882, 502 e 63 no Chrome e **expandi
  todos os accordions** (Documentação, Perguntas Frequentes, etc.). **Nenhuma requisição de rede** foi
  disparada na expansão (único POST na página = `sistemas.sefaz.am.gov.br/portal/api/logs`, analytics).
  Todos renderizaram o conteúdo completo. ⇒ **Não há XHR lazy; o scraper NÃO precisa de navegador.**
- `visibleSections` controla **quais** seções existem por serviço (ex.: id 63 não tem
  `PERGUNTAS_FREQUENTES`). Seções ausentes = não renderizadas (não vazias).
- **Encoding:** o HTML das seções usa **entidades** (`&ccedil;`, `&atilde;`, `&eacute;`, `&ordm;`…) →
  o scraper terá de **decodificar entidades** (mesma lição do GO: `kit::decode_entities` é tabela fixa
  e não cobre tudo → usar html5ever/`scraper`).

## Fase 4 — Semântica dos perfis

Contagens por rota (árvore RSC, 2026-07-05):

| rota | serviços-folha |
|------|----------------|
| `/todos` | **278** |
| `/pessoa-fisica` | 147 |
| `/pessoa-juridica` | 210 |
| `/orgaos-publicos` | 67 |
| `/agendaveis` | **278** (= todos) |

- **Público = filtro por rota (Hipótese A), COM sobreposição.** `pf ∩ pj = 98` (um serviço pode servir
  a vários públicos). `pf ∪ pj ∪ op = 279`. O detalhe também expõe `perfis:[…]` por serviço
  (Hipótese B disponível). ⇒ modelagem natural = **`ServicoPerPublico`** com públicos
  *Pessoa Física / Pessoa Jurídica / Órgãos Públicos* (multi-valor por serviço).
  - **Rota mais barata:** 3 fetches (`pessoa-fisica`, `pessoa-juridica`, `orgaos-publicos`) + união,
    deduzindo o público por pertencimento; OU 1 fetch `todos` + `perfis` de cada detalhe (278 detalhes).
- **`agendaveis` NÃO é público:** a rota `/agendaveis` devolve os **278** (não filtra no servidor).
  O atributo "agendável" real é **por-serviço, detectável pela ação "Agendar Serviço"** → **113 serviços**
  têm essa ação. ⇒ tratar agendável como **flag/atributo**, não como público (confirma a recomendação
  preliminar da tarefa).
- **⚠️ Inconsistência do portal:** o id **1436** aparece em um perfil (`pf/pj/op`) mas **não** na árvore
  `/todos` (por isso união=279 > 278). Registrar; decidir na implementação se entra pela união de perfis.

## Fase 5 — Inventário de tipos de link (dos 278 `url` da árvore `todos`)

| tipo | qtde | exemplo |
|------|------|---------|
| **interno com detalhe** `/portfolio-servicos/detalhes/{id}` | **239** | `/portfolio-servicos/detalhes/882` |
| **externo direto** (sem página de detalhe) | **35** | `sistemas.sefaz.am.gov.br`, `online.sefaz.am.gov.br`, `buscapreco…`, `portalnfce…`, `dfe-portal.svrs.rs.gov.br`, `www.transparenciafiscal.am.gov.br`, `www.gnre.pe.gov.br:444` |
| **`/submenu/{id}`** (institucional) | **4** | `/submenu/{id}` |

- Soma = **239 + 35 + 4 = 278** ✅ (= contador dinâmico).
- **39 serviços são "link-only"** (35 externos + 4 submenu): não têm `serviceDetails` próprio — só
  `name` + `description` + `url`. Decidir representação no snapshot (ver pontos de decisão).
- Domínios externos distintos: `sistemas.sefaz.am.gov.br` (13), `online.sefaz.am.gov.br` (10),
  `www.transparenciafiscal.am.gov.br` (6), `www.sefaz.am.gov.br` (5), + `buscapreco`, `portalnfce`,
  `dfe-portal.svrs.rs.gov.br`, `www.gnre.pe.gov.br:444` (1 cada). 5 serviços têm `actions:[]` (sem botões).

## Fase 6 — Duplicatas (nome idêntico, ids distintos)

**5 pares** publicados pelo portal:

| ids | nome |
|-----|------|
| 502 · 3285 | Parcelar Débitos: IPVA (Eletrônico) |
| 3382 · 3402 | Parcelar Débitos: IPVA (Representante Legal) |
| 3502 · 3503 | Parcelar Débitos: ITCMD (Eletrônico) |
| 501 · 3262 | Parcelar Débitos: ITCMD - Representante Legal (Protocolo Virtual) |
| 1203 · 3282 | Pedir Retificação de DAR (REDAR - ITCMD) |

Cada par tem ids distintos (categorias/fluxos diferentes) — reais, publicados. (O caso 3285 vs 502 da
tarefa confirmado.)

---

## Pontos de decisão a catalogar (candidatos a D-AM* em `docs/auli_pendencias.md` — NÃO decididos aqui)

1. **Agendáveis** → **flag/atributo** (ação "Agendar Serviço"), não público. Evidência: rota
   `/agendaveis` == `todos` (278); 113 serviços têm a ação. *Recomendação: flag.*
2. **Serviços link-only (39)** → sem `serviceDetails`. Representar com seções ausentes (não vazias);
   `link` = a URL externa/submenu. Distinção semântica importa no `auli-collections` (descrição só do
   campo `description` curto). *Recomendação: manter como serviço, seções ausentes.*
3. **Duplicatas publicadas (5 pares)** → **manter ambas** (fidelidade ao portal), identidade = `id`.
   *Recomendação: manter, registrar ids.*
4. **Público** → `ServicoPerPublico` multi-valor (PF/PJ/Órgãos Públicos), via união das 3 rotas de
   perfil OU via `perfis` do detalhe. Sobreposição real (pf∩pj=98). *Decidir a fonte na implementação.*
5. **`/submenu/{id}` (4)** → incluir como serviço ou excluir como página institucional. *Sem recomendação
   forte; inspecionar os 4 no momento da implementação.*
6. **id órfão 1436** (em perfil, não em `todos`) → decidir se a fonte de verdade é `todos` (278) ou a
   união dos perfis (279).
7. **Transporte** → `ureq` GET com header `RSC: 1` (ou parse do `__next_f` no HTML). Confirmar que o
   `ureq` recebe o flight (Apache/HTTP1.1, sem WAF observado). `--usecache`: miss = erro (nunca fallback).

## Restrições / observações

- **App Router / RSC:** sem `buildId` a extrair; a coleta usa a URL + `RSC: 1`. Formato flight = chunks
  `<ref>:<payload>`; refs `$a/$b/$c` resolvem chunks-texto `a:T<hexlen>,<html>` no mesmo payload (alguns
  colados sem `\n` — parser deve tolerar).
- **Encoding:** entidades HTML nas seções → decodificar (html5ever, não a tabela fixa do kit).
- **Sem headless no scraper:** provado que todo conteúdo é server-rendered (0 XHR na expansão dos
  accordions). Chrome foi usado só para esta verificação.
- **Rate limiting:** nenhum observado (algumas dezenas de GETs sem bloqueio).

## Evidência bruta (reprodutível)

Salva no diretório de trabalho da sessão (`scratchpad/am/`): `am-todos.html`, `am-todos.rsc`,
`am-{pessoa-fisica,pessoa-juridica,orgaos-publicos,agendaveis}.rsc`, `am-det-882.{html,rsc}`,
`sd-882.json` (objeto `serviceDetails` extraído), `items.json` (árvore da listagem). Comandos-chave
embutidos acima (Fases 1–2). Nenhuma evidência depende de estado autenticado.

## Critérios de aceitação

- [x] 6 fases executadas com evidência bruta salva e referenciada.
- [x] Ponto crítico (Fase 3) resolvido: conteúdo dos accordions é 100% server-rendered no RSC do
  detalhe (chunks `$a/$b/$c`), **zero XHR**.
- [x] Contagens batem: árvore RSC = 278 = contador dinâmico; soma dos tipos de link = 278.
- [x] Nenhuma linha de scraper implementada.

---

<a id="ap"></a>

# Relatório de descoberta — Portal SEFAZ-AP (www.sefaz.ap.gov.br)

**Data:** 2026-07-06 · **Escopo:** descoberta + base para a 20ª entidade (descrição rica). · **Órgão:**
Secretaria da Fazenda do Amapá (SEFAZ-AP).

> **TL;DR — SPA Angular (FUSE) cujos serviços com descrição rica estão HARDCODED no bundle JS** (não em
> API). A página `#/categorias/{cat}/{servico}` renderiza, em runtime, a partir de arrays `mock*`
> embutidos no chunk lazy `categorias_routes`. **49 serviços** em 5 categorias, cada um com `titulo` +
> `descricao` (blob HTML autocontido: "o que é" + Quem Pode Utilizar + Setor + Tipo). O scraper baixa o
> chunk (headless-free) e parseia os `mock*`. Fonte mais frágil da frota (JS webpack), mas as **chaves
> NÃO estão minificadas** (`route`/`titulo`/`descricao`), então o parse é estável; só o **hash do chunk
> muda por build** → descoberto dinamicamente via `runtime.js`.

---

## Plataforma

- **Angular 17 + template FUSE 19**, nginx. Home = shell SPA (2,3 KB) — o conteúdo é client-rendered.
- Há um **gateway anônimo** (`api-gateway.sefaz.ap.gov.br`, microserviços `links-api`/`noticias-api`/…)
  MAS os "serviços" da home (`links-api/links/acesso-rapido`) são **só links sem descrição** (≈22).
  O catálogo RICO é outra coisa: a página **`#/categorias`**.
- **`#/categorias/{cat}/{servico}`** (ex.: `/categorias/cadastro/mei`) mostra descrição, "Quem Pode
  Utilizar", "Setor Responsável", "Tipo de Atendimento". **Nenhuma API dispara** ao abrir — os dados são
  **hardcoded no chunk Angular** (arrays `mock*`), renderizados por `<app-page-servicos [dados]>`.
- **Por que não pegar do HTML renderizado:** o HTML servido é o shell vazio; o `<p>` com o conteúdo só
  existe DEPOIS do Angular rodar. Pegá-lo exigiria headless por página (~50 renders). O MESMO HTML já
  está no campo `descricao` do mock → parseamos o chunk (headless-free).

## Descoberta do chunk (hash dinâmico)

1. `GET https://www.sefaz.ap.gov.br/` → o shell referencia `runtime.<hash>.js` (num `<script src>`).
2. `GET /runtime.<hash>.js` → contém o mapa nome→hash:
   `"src_app_modules_landing_page_categorias_categorias_routes_ts":"<hash>"`.
3. `GET /src_app_modules_landing_page_categorias_categorias_routes_ts.<hash>.js` → o chunk com os `mock*`.

O NOME do chunk é estável; só o hash muda por deploy → sempre re-descobrir via runtime.

## Estrutura dos dados (`mock*`)

5 arrays, um por categoria (nome do array → slug de rota → nome exibido):

| array | slug (URL) | categoria | nº serviços |
|---|---|---|---|
| `mockCadastro` | `cadastro` | Cadastro | 10 |
| `mockIcms` | `icms` | ICMS | 15 |
| `mockItcd` | `itcmd` | ITCMD | 2 |
| `mockRegimeEspecial` | `regime-especial` | Regime Especial | 5 |
| `mockVeiculo` | `veiculos` | Veículos | 17 |

**Total: 49 serviços.** Cada item:

```js
{ route: 'mei',                          // (mockCadastro usa chaves JS; os outros usam "route" JSON)
  introducao: [{
    titulo: 'Pedido de Inscrição Estadual … MEI',
    descricao: `Este serviço permite … (NUIEF).<br><br><b>Quem Pode Utilizar:</b> …<br><br><b>Setor
                Responsável:</b> …`     // template literal (backtick), HTML autocontido
  }],
  documentos: [...], requisitos: [...], legislacao: [...], canais: [...]   // ignorados na v1
}
```

**Parser:** por categoria (fatia entre `const mock<X> =` e o próximo), casar por serviço
`route → introducao.titulo → introducao.descricao`:

- chaves com/sem aspas: `["']?route["']?\s*:` etc.;
- `descricao` é template literal — capturar entre backticks (0 backticks escapados no dado; alguns
  `${}` aparecem literais, cosmético). O HTML da `descricao` → `html_to_text` (html5ever, lição GO/TO).

## Modelagem (v1)

- **titulo** = `introducao.titulo`; **descricao** = `html_to_text(introducao.descricao)` (rica,
  mediana ~260 chars, com Quem Pode/Setor/Tipo embutidos).
- **classe** = a categoria (Cadastro/ICMS/ITCMD/Regime Especial/Veículos) — enriquece o `text_to_embed`.
- **público** = único "Serviços" (não há eixo de audiência). `ocorrencias` = {Serviços × categoria}.
- **link** = `https://www.sefaz.ap.gov.br/#/categorias/{slug}/{route}`; identidade = o link.
- **órgão** = "SEFAZ-AP". Guard = ≥ ~45 (piso; os `mock*` são estáticos).

## Pontos de decisão (D-AP*)

1. **D-AP-FONTE** — o catálogo rico é **hardcoded no chunk JS** (`mock*`), não em API. Parse do chunk
   (headless-free). Chaves estáveis; hash do chunk descoberto via `runtime.js` a cada rodada.
2. **D-AP-ESCOPO** — v1 = as 5 categorias de `#/categorias` (49 serviços, com descrição). Os links da
   `acesso-rapido` (≈22, sem descrição) ficam de fora (redundantes / pobres).
3. **D-AP-CAMPOS** — v1 usa só `introducao` (titulo+descricao, que já traz Quem Pode/Setor/Tipo). Os
   arrays `documentos`/`requisitos`/`legislacao` ficam para uma eventual v2.
4. **Fragilidade** — se a estrutura do `mock*` mudar (webpack renomear chaves, virar API), o parse
   quebra; o guard de contagem avisa.

## Evidência

Em `scratchpad/ap/`: `home.html`, `main.*.js`, `runtime.js` (mapa de chunks), `cat.js` (o chunk
`categorias_routes` com os `mock*`), `cap*.mjs` (capturas headless que provaram o zero-XHR do detalhe).

---

<a id="df"></a>

# Descoberta — SEFAZ-DF (Distrito Federal), 22ª entidade

## Fonte

- Portal institucional: `https://www.economia.df.gov.br` (Secretaria de Economia / Subsecretaria da Receita — a Fazenda do DF fica sob a SEEC).
- **Carta de Serviços** (fonte real): `https://www.receita.fazenda.df.gov.br/aplicacoes/CartaServicos/`
  - App **ColdFusion** (`.cfm`), HTML server-rendered.
  - `/` e `/index.cfm` → 403 / erro CF (não existem). Entrada útil:
    - `listaSubCategorias.cfm?codCategoriaServico=X&codTipoPessoa=Y` → **página de listagem**
    - `servico.cfm?codServico=Z&codTipoPessoa=Y&codSubCategoria=W` → **detalhe do serviço**

## Achado central — a listagem já é o catálogo inteiro

Qualquer `listaSubCategorias.cfm?...` (independente de `X`/`Y`) devolve **a mesma árvore completa**
de serviços embutida como **objeto JS** na página (~228 KB). Estrutura:

```text
'TEMA DE TOPO': { 'item': [
    'Subcategoria - Nome': { 'item': [
        {'url':'/aplicacoes/CartaServicos/servico.cfm?codTipoPessoa=6&codServico=298&codSubCategoria=272',
         'desc':'Solicitar Inclusão de Imóveis'},
        ...
    ]},
    ...
]}
```

- **472 serviços distintos** (`codServico`), com **título** no `'desc'`.
- **163 subcategorias** (chaves `'...': {'item':[...]}`) → candidata natural a **classe**.
- ~25 **temas de topo** (IPTU/TLP, IPVA, ITBI, ITCD, ISENÇÃO ICMS VEÍCULO, PROGRAMA NOTA LEGAL,
  CONTRIBUINTES DE ICMS/ISS, NOTA FISCAL AVULSA, CERTIDÃO CIDADÃO/EMPRESA, ...).
- ⇒ **1 único fetch** enumera todo o catálogo. Sem paginação, sem headless.

## Detalhe do serviço (`servico.cfm`) — descrição rica

Cada detalhe (~70 KB) tem um **accordion** (`div.panel-group#accordion` → `div.panel-body`) com ~5 painéis:
**Descrição**, prazo, requisitos/documentação, canais/como acessar, legislação, arquivos p/ download.
Concatenar os `panel-body` (strip de tags/entidades via html5ever) dá descrição limpa de ~400–1.300 chars.
(Há também um `var states=[...]` de autocomplete com os 472 títulos — ignorar; é ruído.)

## Público (`codTipoPessoa`)

Frequência nos 472: **7**=287, **6**=145, **22**=26, **8**=21. Semântica observada:

- `6` = Pessoa Física / Cidadão (ex. tema "IPTU/TLP")
- `7` = Pessoa Jurídica (títulos com sufixo "- PJ"; tema "IPTU/TLP - PJ")
- `8` = pessoa jurídica/negócios (REDESIM, Junta Comercial, SEBRAE, TERRACAP, TARF)
- `22` = nichos (NOTA FISCAL AVULSA, PRODUTOR RURAL, FEIRANTE AMBULANTE, REFORMA TRIBUTÁRIA)

## TLS / rede — ⚠️ WAF por fingerprint (JA3)

- O host **reseta a conexão do `ureq`** (rustls e native-tls: `Connection reset by peer`), mas responde
  **200 ao `curl`** (OpenSSL) com o mesmo UA/URL → allowlist por **fingerprint TLS (JA3)**, exatamente
  como o GO. Solução: toda a coleta via `kit::http::get_via_curl` (subprocess curl; requer curl no PATH).
- A cadeia de certificados em si fecha (curl `ssl_verify_result=0`); o bloqueio é do ClientHello do ureq.

## Identidade / chaves

- Identidade estável do serviço = `codServico`.
- Link = `https://www.receita.fazenda.df.gov.br/aplicacoes/CartaServicos/servico.cfm?codServico={cs}&codTipoPessoa={tp}&codSubCategoria={sc}`.
- Órgão = "SEFAZ-DF" (Subsecretaria da Receita / SEEC-DF).

## Molde de referência

Novo molde "ColdFusion CartaServicos": listagem = árvore JS única (parse por regex dos tuplos
`{'url':...,'desc':...}` + chave-pai = classe), detalhe = accordion `panel-body`. Extração de texto
= mesmo `html_to_text` (strip + html5ever) de GO/ES/TO/MA/AP/AC.

## Decisões pendentes (levar ao usuário)

1. **Riqueza**: rico (472 fetches de detalhe, ~5 min, cacheado) vs listagem-só (472 títulos + classe, instantâneo).
2. **Público**: split Cidadão/Empresa (via `codTipoPessoa`) vs público único "Serviços".
3. **classe**: subcategoria imediata (parse confiável, 163) — default proposto.

---

<a id="es"></a>

# Relatório de descoberta — Conecta Cidadão / portal.es.gov.br (SEFAZ-ES)

**Data:** 2026-07-05 · **Escopo:** só descoberta (nenhum scraper, nenhuma autenticação). · **Órgão:**
Secretaria de Estado da Fazenda do ES (SEFAZ-ES).

> **TL;DR — o ecossistema migrou para `portal.es.gov.br` (X-Via), e é o MESMO stack do MT.** O
> `conectacidadao.es.gov.br` e o `guiadeservicos.es.gov.br` do enunciado **não existem mais** como app
> próprio: tudo **307-redireciona para `portal.es.gov.br`** (SPA React "ES.GOV" sobre a plataforma
> **X-Via**, igual a `portal.mt.gov.br`). A fonte canônica é a API X-Via, **anônima**: SEFAZ =
> `departmentSlug: "secretaria-de-estado-da-fazenda"`; **`POST /v1/search`** `{groups:["CATALOG"],
> departmentSlug, from, size}` devolve os **45 serviços** já ricos (inclui `serviceLetterContent` = a
> carta completa, inline). **`resultTotal` = 45** é o contador dinâmico (invariante estilo MT).
> Implementação futura = **molde MT** (trocar host + departmentSlug). Contagem nunca hardcode.

---

## Fase 0 — robots.txt / redirecionamentos

| domínio | resultado | leitura |
|---|---|---|
| `conectacidadao.es.gov.br` | `/robots.txt` **307 → portal.es.gov.br**; home e `/Servicos?...` também **307 → portal.es.gov.br** | app antigo **migrado** |
| `guiadeservicos.es.gov.br` | **000** (não resolve / fora do ar) | **morto** |
| `sefaz.es.gov.br` | `/robots.txt` **404** | institucional (sem robots) |

O `portal.es.gov.br` (destino) responde à API anonimamente. Robots do PA (**D-PA-ROBOTS**) cobre o ES
como 2º caso — mitigações idênticas (UA AuliBot, ≥1s, cache, nunca autenticar); na prática a API não
bloqueia.

## Fase 1 — listagem SEFAZ e filtragem (ponto crítico) — **X-Via, molde MT**

`portal.es.gov.br` é uma **SPA React** (CRA: `main.*.chunk.js`) sobre a **X-Via Suite**
(`REACT_APP_PAGE_DESCRIPTION: "Portal web part of the X-Via Suite"`; hosts `*.api.prod.xvia.es.gov.br`).
O bundle expõe a API (base = `https://portal.es.gov.br`, sem prefixo de gateway para o catálogo):

| chamada | uso |
|---|---|
| `GET /v1/department` | 48 órgãos `{id (GUID), slug, name, shortName}` — **SEFAZ**: `slug="secretaria-de-estado-da-fazenda"`, `shortName="SEFAZ"`, `id=a09cdf7d-f164-4a58-8aab-d9cd9fbc3811` |
| **`POST /v1/search`** `{query:"", groups:["CATALOG"], departmentSlug, from, size}` | **listagem do órgão** → array de serviços ricos |
| `GET /v1/category` | categorias/temas |

**Sem paginação necessária:** `size=500` devolve os **45** de uma vez; `from`/`size` existem para
paginar se preciso. **Guard dinâmico:** cada item traz **`resultTotal: 45`** (o total do próprio índice
— idêntico ao invariante do MT: `únicos == resultTotal`). **Anônimo** (sem token/cookie). O `oi`
GUID/`od=SEFAZ` do enunciado era do app antigo — o novo filtro é `departmentSlug`.

## Fase 2 — formatos de URL

- **Legado morto:** `conectacidadao.es.gov.br/Servicos/Detalhes/{id}` → **307 → portal.es.gov.br** (o id
  numérico **não** é preservado). `guiadeservicos.es.gov.br` **não resolve** (000). → nenhum id legado
  reutilizável.
- **Canônico novo:** `https://portal.es.gov.br/servico/{slug}` (rende 200). Identidade do serviço =
  **`slug`** (estável, único; 0 duplicatas nos 45). `link` do snapshot = `…/servico/{slug}`.

## Fase 3 — payload de detalhe — **inline (sem fetch de detalhe)**

O `POST /v1/search` já traz o conteúdo COMPLETO por serviço (como o MT). Mapa campo → snapshot:

| campo | → snapshot | observação |
|---|---|---|
| `title` | `titulo` | — |
| `slug` | identidade + `link` (`/servico/{slug}`) | único |
| `description` | `descricao` (resumo) | texto curto |
| `serviceLetterContent` | `descricao` (rico) | **carta completa**, ~5 KB, **HTML** → decodificar/limpar (html5ever, lição GO/AM) |
| `category` / `categorySlug` | `classe` | 5 categorias (ver Fase 4) |
| `targets[]` | `publico` | normalizar (ver Fase 4) |
| `link` | canal/ação | 36/45 têm; ex. `acessocidadao.es.gov.br/Perfil/Servicos` (transacional) |
| `isOnline` / `isDigital` / `isFree` | atributos | flags |
| `active` | filtro | todos ativos |
| `resultTotal` | guard de contagem | 45 |

Todos os 45 têm `description` e `serviceLetterContent`. Detalhe via `/v1/catalog/{slug}` → 404 (não é
necessário; o conteúdo é inline).

## Fase 4 — público, categorias, agendável

- **Público = `targets[]`** — **precisa de normalização**: os dados trazem `cidadao` **e** `Cidadão`
  (mesmo público, grafias/caixa diferentes) além de `Empresa`. Normalizados por serviço:
  **Cidadão 43 · Empresa 17** (sobrepostos — 15 servem aos dois → `ServicoPerPublico`). Nenhum serviço
  sem target. (Nota de qualidade do portal: a duplicata `cidadao`/`Cidadão` é do dado publicado.)
- **Classe = `category`** — 5: **IMPOSTOS E MULTAS 23 · EMPRESAS 15 · AGRICULTURA E VIDA RURAL 3 ·
  DIREITOS E CIDADANIA 2 · DOCUMENTOS E CERTIDÕES 2**. `ocorrencias` = público × classe.
- **Agendável:** não há flag de público "agendável"; `isOnline`/`isDigital` são atributos (não público)
  — alinhado à decisão do AM (agendável = atributo, não faceta de público). A integração Agenda ES não
  aparece como target no catálogo SEFAZ.

## Fase 5 — cobertura (vs. serviços conhecidos da SEFAZ-ES)

**Cobertura excelente** — os 45 do catálogo incluem os serviços centrais: **CND** ("Certidão Negativa de
Débito ou Positiva com efeito de Negativa"), **DUA** ("Emissão de DUA", "Retificação de DUA"), **IPVA**
(parcelamento, isenção TÁXI/PcD/ônibus, restituição, boleto, não incidência), **ITCMD** (parcelamento,
restituição, apuração da base), **NFAe** ("Emissão de Nota Fiscal Avulsa" / "Avulsa Eletrônica -
Produtor Rural"), **Inscrição/Alteração/Baixa/Reativação Estadual - ICMS**, **Credenciamento ST**,
**AGV - Agência Virtual**, **e-DOCS - Envio de documentos à SEFAZ**, **Parcelamento ICMS**, isenções de
ICMS. → o Conecta/portal.es.gov.br é fonte suficiente; **não precisa** de fonte complementar do site
institucional.

---

## Pontos de decisão a catalogar (candidatos a D-ES*, NÃO decididos aqui)

1. **D-ES-ROBOTS** — coberto por **D-PA-ROBOTS** (ES = 2º caso). Mesmas mitigações; a API não bloqueia.
2. **D-ES-ID/URL** — identidade = **`slug`** (ids legados morreram no redirect); `link` =
   `portal.es.gov.br/servico/{slug}`.
3. **D-ES-ESCOPO** — nasce filtrado por SEFAZ (`departmentSlug`). **Multi-tenant estadual:** 48 órgãos
   sob a MESMA API X-Via (`/v1/department` + `POST /v1/search`) → mesma oportunidade de scraper genérico
   do PA (**D-PA-ACERVO**); registrar o ES como 2º caso.
4. **D-ES-PUBLICO** — normalizar `targets` (`cidadao`/`Cidadão` → Cidadão) antes de mapear para público;
   agendável tratado como atributo (não público), alinhado ao AM.
5. **D-ES-CONTAGEM** — guard = `resultTotal` (45) da resposta; nunca hardcode.
6. **D-ES-MOLDE-MT** — o scraper é **molde MT** (X-Via): `POST /v1/search` com `departmentSlug`, campos
   `title/slug/description/serviceLetterContent/category/targets`, invariante `resultTotal`. Reaproveitar
   a estrutura do `auli-scraper-mt` (trocar host `portal.es.gov.br` + slug SEFAZ + decode do HTML rico).

## Restrições / observações

- **X-Via / React SPA:** API anônima em `portal.es.gov.br/v1/*`; `POST /v1/search` (JSON), `GET
  /v1/department`. Sem `__NEXT_DATA__`, sem sessão.
- **`serviceLetterContent` é HTML** → decodificar entidades + limpar tags (html5ever).
- **Migração recente:** conectacidadao/guiadeservicos redirecionam/morreram; se algum voltar, é só
  espelho do portal.es.gov.br.
- **Sem rate limiting observado**; ainda assim aplicar as mitigações D-PA-ROBOTS.

## Evidência bruta (reprodutível)

Em `scratchpad/es/`: `robots-*.txt`, `portal-home.html`, `main.*.chunk.js` (bundles X-Via),
`dep.json` (48 órgãos), `sefaz-all.json` (45 serviços SEFAZ, `size=500`), `search.json`. Comandos-chave
embutidos acima.

## Critérios de aceitação

- [x] Fases 0–5 executadas com evidência bruta salva e referenciada.
- [x] Ponto crítico (Fase 1): a listagem/detalhe vem por **JSON X-Via** (`POST /v1/search`); filtro SEFAZ
  = `departmentSlug`; conteúdo (inclusive a carta) é **inline**.
- [x] Equivalência guiadeservicos↔conectacidadao: **ambos extintos** — tudo migrou para
  `portal.es.gov.br` (307).
- [x] Contagem dinâmica documentada: **`resultTotal` = 45** (invariante).
- [x] Nenhuma linha de scraper; nenhuma autenticação (Acesso Cidadão intocado).

---

<a id="ma"></a>

# Relatório de descoberta — Portal de Serviços SEFAZ-MA (portal-sgc.sefaz.ma.gov.br)

**Data:** 2026-07-06 · **Escopo:** descoberta + base para a 19ª entidade (descrição rica). · **Órgão:**
Secretaria de Estado da Fazenda do Maranhão (SEFAZ-MA).

> **TL;DR — Angular SPA + API REST Spring Boot (`/sgc/api`), catálogo JSON acessível com token
> ANÔNIMO.** O front loga com **credenciais públicas baked no bundle** (`{id_cliente:"41",
> senha:"<bcrypt>", portal:true}` → `POST /sgc/api/login`) e chama o catálogo com o token no header
> **`AuthorizationPortal`** (não o `Authorization` padrão). Catálogo = **`GET /sgc/api/portal/servicos`**
> (com filtros obrigatórios) → **38 serviços**; a descrição rica vem de **`GET /sgc/api/portal/conteudos/{idConteudo}`**
> (27 têm; 11 são link-only). **JSON é UTF-8** (só corpos de erro são latin1). **⚠️ Gotcha TLS:** o servidor
> manda cadeia incompleta (falta o intermediário GlobalSign) → curl/ureq rejeitam; solução = empacotar
> o intermediário como trust anchor (provado).

---

## Plataforma e auth

- **Angular SPA** (`runtime/polyfills/vendor/main.*.js`, `<base href="/">`) + **API Spring Boot** em
  `/sgc/api` (`apiUrl:"/sgc/api"` no bundle). Erros no formato Spring (`{timestamp,status,error,path}`).
- **Auth = client_credentials ANÔNIMO** (molde GO): o `environment` do bundle traz
  `clientId:"41"`, `secret:"$2a$12$…"` (bcrypt, **público** — servido a todo visitante). O front faz
  `POST /sgc/api/login` body `{id_cliente:"41", senha:"<secret>", portal:true}` → `{authtoken:"Bearer …",
  refreshtoken, …}`. **Sem login de usuário.** O token (JWT efêmero) é re-obtido a cada carga.
- **Header do token:** o interceptor Angular envia `AuthorizationPortal: Bearer <jwt>` (NÃO
  `Authorization` — este último dá 401). Descoberto no `intercept()`: `setHeaders:{AuthorizationPortal:e}`.

## ⚠️ TLS — cadeia de certificado incompleta (o gotcha)

O servidor (`*.sefaz.ma.gov.br`, GlobalSign, TLS 1.3 AES-128-GCM) manda **só a folha** — falta o
intermediário **`GlobalSign GCC R3 DV TLS CA 2020`** (a raiz GlobalSign R3 está no store do sistema).
curl/ureq/rustls rejeitam ("unable to verify the first certificate"); o browser passa via AIA-fetch.
**Solução (provada):** baixar o intermediário do AIA
(`http://secure.globalsign.com/cacert/gsgccr3dvtlsca2020.crt`) e **adicioná-lo como trust anchor**. No
Rust: `ureq::tls::RootCerts::new_with_certs(&[intermediário])` (rustls trata como anchor; a folha
encadeia direto nele). **Não** precisa de native-tls (o cipher é moderno). O PEM fica embutido no crate.

## Catálogo — `GET /sgc/api/portal/servicos`

Params OBRIGATÓRIOS (sem eles → 500): `flgPublicado=true&flgLocal=PORTAL&notOutros=false&page=0&pageSize=N`
(+ `nomeServico=&flgTipoServico=&flgDestaqueNovo=&flgPaginaPrincipal=&sortOrder=&sortField=`). Resposta
`{items:[…], total:38}`. **38 serviços.** `pageSize=1000` traz todos numa GET; **guard dinâmico = `total`**.

Campos do item (listagem magra):

| campo | → snapshot | observação |
|---|---|---|
| `id` | identidade | inteiro |
| `nomeServico` | `titulo` | — |
| `flgTipoServico` | **público** | `COMPANY`/`CITIZEN`/`PUBLIC_AGENCY`/`CERTIFICATE` |
| `idConteudo` | busca da descrição rica | 27/38 têm; 11 são link-only |
| `linkExterno` | `link` (quando houver) | destino externo (11) |
| `idServicoCategoria` | — | **0 em todos** → sem categoria (classe única "Geral") |

## Descrição rica — `GET /sgc/api/portal/conteudos/{idConteudo}`

Para os 27 com `idConteudo`: → `{titulo, descricao (HTML), introducao, …}`. A `descricao` é **HTML** →
`html_to_text` (html5ever, lição GO/ES/TO). Os 11 sem `idConteudo` (link-only) ficam só com título +
`linkExterno`.

## Modelagem (Cenário B por público, classe única)

- **titulo** = `nomeServico`; **descricao** = conteúdo (`conteudos/{idConteudo}.descricao`, HTML→texto);
  vazia p/ link-only.
- **público** = `flgTipoServico` mapeado: `COMPANY`→Empresa, `CITIZEN`→Cidadão, `PUBLIC_AGENCY`→Órgão
  Público, `CERTIFICATE`→Certidões. **1 público por serviço**. `classe` = "Geral" (não há categoria).
- **link** = `linkExterno` quando houver; senão `…/portal/conteudo/{idConteudo}`; senão `…/portal/servicos`.
- **identidade** = `id`; **órgão** = "SEFAZ-MA". `total` do catálogo = guard.

## Pontos de decisão (D-MA*)

1. **D-MA-TLS** — empacotar o intermediário GlobalSign como trust anchor (rustls). Documentar como
   exceção (o servidor deveria mandar a cadeia completa). Se o cert for reemitido por outro
   intermediário, o guard/erro de handshake avisa.
2. **D-MA-AUTH** — creds públicas baked (id_cliente=41 + secret bcrypt) → token anônimo; header
   `AuthorizationPortal`. **Não são segredo** (bundle público) — comentar no código p/ scanners (lição GO).
3. **D-MA-RICO** — buscar os 27 conteúdos (descrição rica) — decisão do usuário.
4. **D-MA-CONTAGEM** — guard = `total` da resposta (38 hoje), dinâmico.
5. **Escopo** — só SEFAZ (portal é da própria SEFAZ; `flgLocal=PORTAL`). Não multi-órgão.

## Evidência

Em `scratchpad/ma/`: `main.*.js` (bundle Angular, creds + apiUrl + interceptor), `all.json` (38
serviços), conteudo 3171, `inter.pem` (intermediário GlobalSign), `cap.mjs` (captura do XHR real).

---

<a id="pa"></a>

# Relatório de descoberta — ecossistema de serviços da SEFA-PA

**Data:** 2026-07-05 · **Escopo:** só descoberta (nenhum scraper, nenhuma autenticação). · **Órgão:**
Secretaria de Estado da Fazenda do Pará (SEFA-PA).

> **TL;DR — fonte canônica recomendada: `paradigital` (API Prodepa).** Das 4 fontes mapeadas, a única
> **anônima, estruturada e rica** hoje é o catálogo estadual **paradigital**, servido pela API Spring
> da Prodepa em `para-digital.sistemas.pa.gov.br`. A SEFA é o **órgão 48**: `GET /orgao/48` lista os
> **34 serviços**; `GET /servico/{id}` traz o detalhe completo (finalidade, etapas, requisitos,
> contatos, público, taxa, link). O candidato primário **portal-digital está FORA DO AR** (Cloudflare
> 522) e o **Joomla foi extinto** (o site SEFA virou SPA Angular + WordPress fechado). Nenhum conteúdo
> de carta de serviços exige login — só a *execução* (link para o `pservicos`).

> **Fonte trocada (07/11/2026, D-PASERV-1 = C):** os serviços do PA vêm do catálogo `pis` do WordPress do site novo
> (154 páginas, 127 serviços distintos) mais os 3 que só o paradigital tem — 130, num público único. Este relatório fica
> como o registro da escolha de julho. Ver [#pa-servicos-pis](#pa-servicos-pis).

---

## Fase 0 — robots.txt (documental, NÃO usado como gate)

| domínio | robots | resumo |
|---|---|---|
| `portal-digital.sefa.pa.gov.br` | **522** (Cloudflare, origin down) | inacessível — ver Fase 1 |
| `www.paradigital.pa.gov.br` | **200** | `User-agent: *` **sem `Disallow`** (libera tudo) + `Sitemap`. Sem bloqueio dirigido a bots/IA. |
| `www.sefa.pa.gov.br` | **410 Gone** | não publica robots (site novo, SPA Angular) |
| `app.sefa.pa.gov.br` | falha TLS | portal transacional; fora de escopo |

A **API canônica** (`para-digital.sistemas.pa.gov.br`) responde a tudo anonimamente; o front
(`paradigital`) libera por robots. Não há conflito com a decisão do mantenedor de desconsiderar robots
(**D-PA-ROBOTS**, abaixo) — na prática nada relevante é proibido.

## Fase 1 — portal-digital (candidato primário) — **FORA DO AR**

`portal-digital.sefa.pa.gov.br` retorna **HTTP 522** (Cloudflare "connection timed out" origin→CDN) em
**todas** as rotas, inclusive `/favicon.ico`, com UA de browser — ou seja **origin caído**, não
bot-block. DNS resolve para Cloudflare. Era uma SPA SEFA-específica com ids **MongoDB ObjectId** (24
hex, ex. `623d1fe9b820e763c7802275`). **Não é a mesma plataforma do paradigital** (que usa ids inteiros
/ backend Spring-Prodepa) → a hipótese multi-tenant #1↔#2 fica **refutada** pela evidência de id/stack.
Recomendação: **monitorar**; se voltar, revisitar (pode ter conteúdo SEFA-específico), mas hoje é
inutilizável.

## Fase 2 — paradigital (API Prodepa) — **confirmada, anônima**

`www.paradigital.pa.gov.br` é uma **SPA Quasar/Vue** (`#q-app`, `app.270248a1.js`). O bundle revela o
interceptor axios que monta toda URL como:

```text
BASE = https://para-digital.sistemas.pa.gov.br/para-digital-service/portal
```

Endpoints (todos **GET, anônimos**, `Content-Type: application/json`, sem sessão/cookie):

| endpoint | resposta | uso |
|---|---|---|
| `GET /orgao/` | `[{idOrgao, nome, …}]` — **63 órgãos** | descobrir o id da SEFA (= **48**) |
| `GET /orgao/{idOrgao}` | `[{id, nome}]` — **serviços do órgão** | **listagem SEFA: 34 serviços** |
| `GET /servico/{id}` | objeto rico (ver Fase 3) | detalhe |
| `GET /categoria/` | temas/categorias | classe |
| `GET /buscageral?pageSize&pageNumber&nome=X` | busca paginada | busca (exige `nome`) |
| `GET /top10` | destaques | — |

`POST /servico/list/` responde **500** (método não suportado) — a listagem real é por órgão. O tenant
não é header/param: cada catálogo é um **órgão** (`/orgao/{id}`). **Multi-tenant estadual verdadeiro:**
os 63 órgãos usam o MESMO contrato → ver **D-PA-ACERVO**.

## Fase 3 — payload de detalhe (`GET /servico/{id}`) — mapa de campos

Verificado nos 34 serviços SEFA (100% preenchidos). Mapa API → snapshot:

| campo API | → snapshot | observação |
|---|---|---|
| `nome` | `titulo` | — |
| `finalidade` | `descricao` (base) | "o que é", texto plano |
| `etapaServicos[].descricao` | passo a passo | lista ordenada (rico) |
| `requisitoServicos[].descricao` | documentos/requisitos | lista |
| `contatos[].contato` + `tipoContato.descricao` | contato | telefone/email/etc. |
| `tema.descricao` | `classe` | SEFA: **todos "Tributos e empresas"** (tema único) |
| `cidadao` / `empresa` / `estado` (bool) | `publico` | **sobrepostos** — ver distribuição |
| `linkAcesso` | `link` (ação) | 18 → `app.sefa` (transacional/login), 6 externos, 10 vazios |
| `taxa` / `valor` | taxa | — |
| `digital` / `presencial` / `site` | canal | — |
| `ativo` | filtro | 34/34 ativos |
| `orgaoCadastrado.idOrgao` (48) / `.site` | órgão | "SEFA-PA" |

**Distribuições (34 serviços SEFA, 2026-07-05):** público **Empresa 30 · Cidadão 21 · Estado/Órgão 3**
(um serviço pode ter mais de um → `ServicoPerPublico`). Tema: 1 (“Tributos e empresas”) — para a SEFA
a `classe` do paradigital não discrimina (todos iguais). Profundidade: **100%** têm finalidade +
etapas + requisitos + contatos.

## Fase 4 — Manual de Atendimento (Joomla) — **EXTINTO**

> **Correção (07/11/2026, D-PAFAQ-6):** o Joomla não foi extinto, mudou de host — vive em `antigo.sefa.pa.gov.br`,
> e o menu "Orientações" do site novo aponta para ele. Esta fase testou só o `www`. As FAQs do PA vêm de lá
> ([#pa-faqs](#pa-faqs)). O catálogo de serviços do site novo é o tipo `pis` do WordPress (154 páginas, abertas
> anônimas), que virou a fonte dos serviços ([#pa-servicos-pis](#pa-servicos-pis)).

`www.sefa.pa.gov.br` **não é mais Joomla**: foi reconstruído como **SPA Angular** (`main.*.js`,
`data-critters-container`, Cloudflare Turnstile). As URLs antigas do Manual
(`/index.php/orientacoes/…`, `/27-orientacoes/manual-de-atendimento/941-…`) retornam **o mesmo shell
Angular (31 649 b)** — o conteúdo com campos padronizados ("Quem pode solicitar", "Documentos
necessários", "Taxa"…) **não existe mais publicamente**. O novo backend é **WordPress**
(`site-sefa-wordpress.sefa.pa.gov.br/wp-json/wp/v2`) mas está **fechado (HTTP 401)**; a app aponta
"serviços" para o `pservicos` (transacional/login). → a fonte #3 do enunciado **não é mais aproveitável**.

## Fase 5 — comparação e escolha da fonte canônica

| critério | portal-digital (#1) | **paradigital (#2)** | Joomla/SEFA-site (#3) | pservicos (#4) |
|---|---|---|---|---|
| disponível anônimo | ❌ 522 (down) | ✅ **sim** | ❌ extinto/401 | ❌ login |
| estruturado (JSON) | ? (down) | ✅ **rico** | — | — |
| cobertura SEFA | ? | **34 serviços** | — | ~70–85 (transacional) |
| profundidade | ? | **finalidade+etapas+requisitos+contatos (100%)** | — | — |
| frescor | ? | serviços ativos, dados atuais | — | — |

**Recomendação: `paradigital` como fonte canônica** — `GET /orgao/48` (índice) + `GET /servico/{id}`
(conteúdo). É a única fonte pública, estruturada e rica hoje. O `pservicos` entra só como **destino de
link** (`linkAcesso`), nunca autenticado.

---

## Pontos de decisão a catalogar (candidatos a D-PA*, NÃO decididos aqui)

1. **D-PA-ROBOTS** — desconsiderar robots já decidido pelo mantenedor (conteúdo público, LAI, baixo
   volume). Formalizar com as mitigações obrigatórias no futuro scraper: **UA identificado do projeto**
   (`AuliBot/…+repo+email`, nunca UA de browser falso), **rate-limit ≥1s sem paralelismo por host**,
   **cache agressivo** (cada URL 1×/execução; `--usecache` miss=erro), **nunca autenticar**. Observação:
   o paradigital libera por robots, então a decisão é preventiva, não necessária aqui.
2. **D-PA-FONTE** — canônica = **paradigital** (`/orgao/48` + `/servico/{id}`). portal-digital (down) e
   Joomla (extinto) descartados; reavaliar se o portal-digital voltar.
3. **D-PA-RESTRITO** — nenhum *conteúdo* exige login (tudo público na API); só a *execução* aponta para
   o `pservicos` via `linkAcesso`. Representar `linkAcesso` vazio (10/34) / transacional (18/34) como
   metadado; serviço nunca é "link-only" de conteúdo. `link` do snapshot = `linkAcesso` quando houver.
4. **D-PA-ACERVO** — o paradigital é um **catálogo estadual multi-tenant** (63 órgãos, MESMO contrato
   `/orgao/{id}` + `/servico/{id}`). Oportunidade forte para um **scraper estadual genérico** (Acervo):
   um crate parametrizado por `idOrgao` cobriria os 63 órgãos sem novo código. Registrar; não implementar.
5. **D-PA-CONTAGEM** — guard dinâmico = `len(GET /orgao/48)` (34 hoje); **nunca** os números da imprensa
   (70/72/74/85, que são do `pservicos` transacional). Classe da SEFA é tema único → não usar como guard.
6. **D-PA-NAMING** — órgão = **"SEFA-PA"** (Secretaria da Fazenda; separador sigla–UF com `-`, política
   da frota). Público via flags → **Cidadão / Empresa / Estado** (`ServicoPerPublico`, sobrepostos).

## Restrições / observações

- **API Spring-Prodepa** (`para-digital.sistemas.pa.gov.br/para-digital-service/portal`): GET anônimo,
  respostas JSON; `booleans vêm como strings` `"True"/"False"`; sem paginação em `/orgao/{id}`.
- **Sem rota `/servico/:id` no front** paradigital (detalhe é modal em `/servicoOrgao`) → link canônico
  cidadão = `linkAcesso` (quando houver) ou a página do órgão.
- **portal-digital instável** (522 no dia da coleta) — se for reincorporado, medir de novo.
- **`app.sefa.pa.gov.br`** teve falha de TLS na Fase 0; é transacional (login), fora de escopo.

## Evidência bruta (reprodutível)

Em `scratchpad/pa/`: `robots-*.txt`, `pdg-home.html` + `pdg-app.js` (bundle Quasar), `orgaos.json`
(63 órgãos), `orgao48.json` (34 serviços SEFA), `det/*.json` (34 detalhes), `sefa-main.js` (bundle
Angular do site novo), `wptypes-*.json` (WP 401). Endpoints e exemplos embutidos acima.

## Critérios de aceitação

- [x] Fases 0–5 executadas com evidência bruta salva e referenciada.
- [x] Ponto crítico (Fase 1) resolvido: portal-digital está fora do ar; **existe** API JSON utilizável
  sem sessão — a do **paradigital** (Fase 2).
- [x] Hipótese multi-tenant #1↔#2 **refutada** (plataformas/ids distintos); porém o paradigital É
  multi-tenant estadual (63 órgãos, mesmo contrato).
- [x] Recomendação de fonte canônica fundamentada (cobertura + profundidade + frescor + disponibilidade).
- [x] Nenhuma linha de scraper; nenhuma tentativa de autenticação.

---

<a id="pb"></a>

# Descoberta — SEFAZ-PB (Paraíba), 24ª entidade

## Fonte

- Portal institucional: `https://www.sefaz.pb.gov.br/` = **Joomla** (generator "Envolute", `com_content`).
- **Carta de Serviços** (fonte real): `https://cartaservico.sefaz.pb.gov.br/` — app **PHP** server-rendered
  (Apache, PHP/7.4). `servicos.php` = listagem; `saibamais.php?id=N` = ficha do serviço.

## Listagem (`servicos.php`)

- Accordion aninhado: **categoria de topo → público ("Para Empresa"/"Para o Cidadão") → subcategoria →
  serviço** (`<li><a href="saibamais.php?id=N">Título</a></li>`).
- **101 serviços** (id 1..101). Cada id aparece **2×** na listagem (uma árvore por público) → dedup por id.
- `classe` = a subcategoria imediata = o botão de accordion mais próximo ANTES do link que **não** é
  rótulo de público. ~51 classes distintas (fino mas fiel, como DF/142).

## Ficha (`saibamais.php?id=N`) — rica

Ficha estruturada com pares `<h3>Rótulo:</h3><h6 class="h6">Valor</h6>`:
**O que é o serviço**, **Público-alvo**, Forma de prestação, Taxa, Agendamento, Exigências, Quanto
tempo leva, Etapas do serviço, Documentação necessária, Unidades Físicas, Horário de Atendimento,
Contato, Informações adicionais. Além disso:

- **título** em `<div class="inputbutton01" title="…">` (nome completo do serviço);
- **link real** do serviço em `onclick="redireciona('id','URL')"` (o botão ACESSAR SERVIÇO).

## Modelagem (molde TO/DF, rico)

- `titulo` e `descricao` vêm do detalhe; descrição = os pares (menos o Público-alvo) + "Acessar o
  serviço: {URL}"; campos vazios ("-") descartados.
- **público** = campo "Público-alvo" da ficha (lista por vírgula → Cidadão/Empresa, per-serviço).
- `classe` = subcategoria da listagem; `link` = `saibamais.php?id=N` (único, identidade); órgão SEFAZ-PB.
- `ocorrencias` = público-alvo × classe (1–2 por serviço).

## Rede / TLS

- `cartaservico.sefaz.pb.gov.br` responde 200 em HTTPS padrão (Apache); UA AuliBot aceito. Sem gotcha
  de fingerprint (ureq funciona, diferente de GO/DF).

## Decisão

Sem fork relevante: catálogo genuinamente rico (101 fichas estruturadas) → **buscar os 101 detalhes**
(molde TO/DF), público vindo do próprio dado. Sem headless.

---

<a id="rn"></a>

# Descoberta — SEFAZ-RN (Rio Grande do Norte)

## Fonte

- Portal: `https://www.sefaz.rn.gov.br/` = **WordPress** (tema `govrn_adi`) hospedando um **SPA React**
  (create-react-app: `static/js/main.chunk.js`). Conteúdo renderizado client-side; o mesmo shell de
  8,6 KB é servido para qualquer rota (`/servicos/...` etc.).
- **WP REST API pública** (`/wp-json/`, 200). O React consome custom post types via `wp/v2`.

## O que existe de "serviço"

- CPT **`servicos`** (`/wp-json/wp/v2/servicos`, **X-WP-Total = 15**): são **cards de atalho** da home,
  não uma Carta. Cada item = `title` + `acf.categories` (taxonomia WP) + `acf.link` (destino) +
  `acf.local_exibicao` (DESTAQUE / MAIS ACESSADOS). **Sem `content`/`excerpt`** (ambos vazios).
  - Destinos: **5** apontam para `/postagem/...` (posts WP com corpo rico em `acf['Matéria']`);
    **9** para apps externos (`uvt.sefaz.rn.gov.br/#/services/...`, `sei.rn.gov.br`, `np.sefaz...`);
    **1** ("Carta de Serviços") tem `acf.link = false` (sem destino).
- CPT **`central-servico`** = 1 item ("Central de serviços SEFAZ"), `acf = []` (vazio).
- CPT **`postagem`** = posts informativos (notícias/calendários/legislação); corpo em **`acf['Matéria']`**
  (o `content.rendered` é `null`). Categoria "Finanças e Impostos" tem 143 posts. É conteúdo de
  notícia/informação, **não** um catálogo de serviços estruturado.

## UVT (o "catálogo transacional")

- `uvt.sefaz.rn.gov.br` = app **AngularJS / IIS** (Microsoft-IIS/10.0; `js/core.js`+`components.js`
  hand-built, rotas `#/services/...` com `templateUrl` hardcoded) sobre `usuarios-api.sefaz.rn.gov.br`.
- É **transacional** (login, emitir certidão, consultar contribuinte, agendamento) — **não** expõe uma
  lista/catálogo público de serviços com descrições. `usuarios-api` sem swagger; `/api/servicos` = 404.

## Conclusão

RN **não tem uma Carta de Serviços descritiva** (como DF/CE/BA/TO). O único catálogo estruturado é o
CPT `servicos` = **15 cards menu-only** (título + categoria + link, sem descrição própria). Isso é o
molde **"vazia (menu-only)"** da frota (RJ/PE) — só que via API JSON limpa (WP REST), não HTML.

## Decisões (levar ao usuário)

1. **A — Menu-only (15 cards, descrição vazia):** molde RJ/PE. Título + categoria + link via WP REST.
   Rápido, consistente, mas 15 itens e a maioria são só links externos.
2. **B — Menu-only + enriquecer os 5 que apontam para `/postagem/`** (buscar `acf['Matéria']`): 5 ricos,
   10 só link. Aproveita o conteúdo disponível, mas fica inconsistente (descrição só em 1/3).
3. **C — Não integrar RN agora:** não há Carta descritiva; o catálogo real (UVT) é transacional e fora
   do escopo. Reavaliar se/quando o RN publicar uma Carta.

---

<a id="ro"></a>

# Relatório de descoberta — Agência Virtual SEFIN-RO

**Data:** 2026-07-05 · **Escopo:** só descoberta (nenhum scraper, nenhum refactor do CE, nenhuma
autenticação). · **Órgão:** Secretaria de Estado de Finanças de Rondônia (SEFIN-RO).

> **TL;DR — VEREDITO: RO é Sydle ONE, MESMA GERAÇÃO do PI (produto "conecta-360"), NÃO a do CE.** A
> hipótese "mesma plataforma do CE" está **parcialmente certa** (é Sydle ONE) mas **imprecisa na
> mecânica**: o CE usa a geração antiga (`getChildren` POST); **RO e PI usam a geração nova
> (`_search` GET)** e compartilham os MESMOS ObjectIds de classe de plataforma (conteúdo
> `5cd32901…`, catálogo `5ca3bca7…`, classification `5d66ec59…`). Fonte canônica = `GET _search`
> anônimo em `sydleone.sefin.ro.gov.br`, catálogo **"Serviços" = 194 serviços**. A implementação é
> **parametrização do `auli-scraper-pi`** (não do CE). Referências de confronto no repo:
> `auli-scraper-ce/src/ce.rs` e `auli-scraper-pi/src/pi.rs`.

---

## Fase 0 — robots

| domínio | robots | resumo |
|---|---|---|
| `agenciavirtual.sefin.ro.gov.br` | **200** | `User-agent: * / Allow: *`; `Disallow: /my-panel/`, `/t/` (libera o catálogo); Sitemap `sitemap_conecta-360.xml` (o produto Sydle "conecta-360") |
| `www.sefin.ro.gov.br` | **404** | JSP legado, sem robots |

Sem bloqueio ao catálogo. D-PA-ROBOTS cobre o RO como 3º caso preventivo (mitigações), embora aqui não
seja necessário.

## Fase 1 — confronto com o CE (ponto crítico) — **RO ≈ PI, ≠ CE**

O shell de `agenciavirtual.sefin.ro.gov.br/` traz `window.SYDLE.config` (Sydle ONE, como CE/PI):

```text
BASE_API_URL          = https://sydleone.sefin.ro.gov.br/api/1/
APPLICATION_IDENTIFIER = servicedesk-embedded   (+ servicedesk-embedded-guest p/ /one-form-guest)
activityIdentifier    = conecta-360
useCookieAuthentication = false  + Bearer anônimo embutido (efêmero → re-extrair do shell)
catalogs[] (classe 5ca3bca7d18bdb280c9c6c2c): 4 catálogos
```

**Teste dos dois contratos contra o RO (mesmo Bearer):**

| contrato | chamada | resultado |
|---|---|---|
| **PI (novo)** | `GET …/servicedesk-embedded/_classId/5cd32901…/_search?_body={bool:{must:[active,parent._id]}}` | **200** `{hits:{total,…}}` ✅ |
| CE (antigo) | `…/getChildren` (classe `5cd5e83d…`) | **400** `applicationIdentifier inválido` ❌ |

**Classes de plataforma idênticas RO ↔ PI** (prova de mesma geração): conteúdo
`5cd32901df14eb3d461160f0`, catálogo `5ca3bca7d18bdb280c9c6c2c`, classification
`5d66ec59e7c98a556a48d945`, getPageContent `645be3fb…`, sd-components `647a2d0f…`. O CE tem outros ids
(catálogo `5cd5e83d…`, sem classification) e outra mecânica. **Tenant:** o RO não usa header de conta
(o CE usa `X-Explorer-Account-Token: sefazce` + app `sefaz-ceara`); no RO o isolamento é por **host**
(`sydleone.sefin.ro.gov.br`) + app `servicedesk-embedded`. ObjectIds do RO ~abr/2024 (`662c18…`) vs
CE ~2023 — implantações sucessivas da mesma stack.

## Fase 2 — os 4 catálogos (classe `5ca3bca7…`, contagem dinâmica via `_search size:0`)

| `_id` catálogo | nome | serviços ativos | escopo |
|---|---|---|---|
| `662c1875ee982159b7b199c9` | **Serviços** | **194** | ✅ o deliverable |
| `662c1859ee982159b79a6479` | Temas | 42 | informativo — excluir |
| `662c1891ee982159b7b943d5` | Conteúdos | 28 | informativo — excluir |
| `6638f6984ad5362fc7eefe4e` | Dê sua Sugestão | 1 | formulário — excluir |

**Contagem = `hits.total` do `_search` filtrado por `parent._id` do catálogo** (dinâmico, nunca
hardcode). Sem paginação necessária (`size:500` traz os 194; terminar na página vazia se algum dia
paginar). **Escopo recomendado: só "Serviços"** — igual à decisão do CE (só `servico-geral`); Temas e
Conteúdos são informativos.

## Fase 3 — payload de detalhe + diff RO × CE

`_search` no catálogo Serviços já traz o item completo (sem chamada de detalhe). Campos usados:

| campo (RO, `_source`) | → snapshot | observação |
|---|---|---|
| `_id` (24-hex) | identidade | estável |
| `identifier` (slug) | link | ex.: `requisitar-csc` |
| `name` | `titulo` | — |
| `description` | `descricao` | **curta** (mediana 62, máx 290 chars) — todas não-vazias |
| `classification` (ref) | `classe` | classe `5d66ec59…` **NÃO resolvível anon (403)** → cai em "Geral" |
| `tags` | público | **null** em todos → sem eixo de público (Cenário A) |
| `contentHtml`/`contentMarkdown`/`content` | (rico, opcional) | conteúdo completo inline — v2 possível (como AM), fora do escopo base |

**Link canônico** = `https://agenciavirtual.sefin.ro.gov.br/catalogo-servicos+{identifier}+{_id}`
(rende 200 — formato do enunciado confirmado).

**Diff RO × CE:**

| | CE (`ce.rs`) | **RO** |
|---|---|---|
| mecânica | `getChildren` (POST) | **`_search` (GET, `?_body=` ES)** |
| app (URL) | `servicedesk-embedded` (+ body `sefaz-ceara`) | `servicedesk-embedded` |
| tenant | header `X-Explorer-Account-Token: sefazce` | **host** (`sydleone.sefin.ro.gov.br`), sem header |
| classe conteúdo | (getChildren no catálogo `648af76…`) | conteúdo `5cd32901…` / catálogo `5ca3bca7…` |
| classification | ausente | presente (mas 403 anon) |
| link | `servico-geral+{id}+{_id}` | `catalogo-servicos+{identifier}+{_id}` |
| público | Cenário A | Cenário A |

→ **RO = molde PI** (mesma geração), com host/catálogo/prefixo-de-link próprios.

## Fase 4 — público e escopo

- **Público:** `tags` = null em todos os 194 → **Cenário A** (público único "Serviços", como CE/PI).
  Não há filtro de público na URL nem campo estruturado. `agendável` não aparece como faceta.
- **Escopo dos tipos:** só **Serviços** (194). Temas (42) e Conteúdos (28) são informativos (repasses
  ICMS/IPVA, bases de cálculo, divulgações) — **excluir**, consistente com o CE.

## Fase 5 — destinos link-only

As descrições/conteúdos apontam para os sistemas transacionais (todos `*.sefin.ro.gov.br`):
`dare` (DARE), `ipva`, `epat` (processo eletrônico), `det` (domicílio eletrônico), `portalcontribuinte`,
`ssocontribuinte`/`sitafe-sso` (SSO — **login, nunca autenticar**, atenção à IN nº 29/2026),
`legislacao`. Esses são **destinos link-only**; o scraper registra a URL, jamais autentica. O `link`
canônico do snapshot é a página da Agência Virtual (`catalogo-servicos+…`), não o sistema destino.

---

## Pontos de decisão a catalogar (candidatos a D-RO*/D-XX)

1. **D-XX-SYDLE-COMPARTILHADO (a decisão mais importante):** **PI e RO são a MESMA geração Sydle ONE
   (conecta-360)** — mesmo contrato `_search`, mesmas classes de plataforma. Um scraper parametrizável
   por `{BASE_API_URL, app, catálogo_id, prefixo-de-link}` cobriria PI + RO (e futuros conecta-360). **O
   CE NÃO entra nessa parametrização** — é a geração antiga (`getChildren`, classes diferentes, header de
   conta). Prós de parametrizar PI/RO: um crate, N estados; contras: acoplar dois estados a um contrato
   de terceiros que evolui. **NÃO decidir/refatorar aqui.** (O "3º tenant PA/portal-digital" do enunciado
   ficou **inconclusivo**: na descoberta do PA aquele host estava fora do ar (522) e usamos o
   paradigital/Prodepa — outra plataforma; ver `docs/REGISTRO-scrapers.md#pa`.)
2. **Escopo dos tipos** — só `catalogo-servicos` (194), como o CE. Temas/Conteúdos fora.
3. **Id canônico** — `_id` (24-hex) estável; `identifier` (slug) estável. Link usa ambos
   (`{identifier}+{_id}`). Igual CE/PI.
4. **Guard de contagem** — `hits.total` do `_search` no catálogo Serviços (194 hoje), dinâmico.
5. **Descrição curta vs rica** — a base usa `description` (curta, como CE/PI); há `contentHtml` inline
   para uma eventual v2 rica (mesma oportunidade do AM/D-AM-V2). Registrar, não implementar.

## Restrições / observações

- **Sydle ONE conecta-360:** Bearer anônimo efêmero (re-extrair do shell a cada rodada, como CE/PI);
  `classification` 403 anon (classe = "Geral"); `_search` é **GET** (corpo ES url-encoded em `?_body=`).
- **Sem WAF/rate-limit observado** (host próprio `sydleone.sefin.ro.gov.br`, resposta rápida). Aplicar
  as mitigações D-PA-ROBOTS mesmo assim.
- **Nunca autenticar** — reforçado pela IN nº 29/2026 (novo modelo de acesso logado desde 15/06/2026).

## Evidência bruta (reprodutível)

Em `scratchpad/ro/`: `robots-*.txt`, `av-home.html` (shell Sydle), `token.txt`, `svcs.json` (194
serviços do catálogo Serviços), `s3.json`/`full.json` (amostras de detalhe), `a.json` (prova do
`_search`). Referências de confronto: `auli-server/crates/scrapers/auli-scraper-{ce,pi}/src/{ce,pi}.rs`.

## Critérios de aceitação

- [x] Relatório/contrato do CE localizado e usado como confronto (`auli-scraper-ce/src/ce.rs`; + PI).
- [x] Veredito explícito: **RO = Sydle ONE geração conecta-360 = molde PI (≠ CE)**, com payloads salvos.
- [x] Fases 0–5 executadas com evidência bruta salva.
- [x] Contagens dinâmicas por catálogo documentadas (via `hits.total` do `_search`).
- [x] Nenhuma linha de scraper; nenhum refactor do CE; nenhuma autenticação.

---

<a id="rr"></a>

# Descoberta — SEFAZ-RR (Roraima), 27ª entidade

## Fonte

- Portal: `https://www.sefaz.rr.gov.br/` = site **custom/estático** ("Portal de Aplicações"; JS puro
  `/script.js`, sem CMS/framework). O nav institucional só tem Ouvidoria / Transparência / Downloads —
  **nenhuma seção "Serviços" server-rendered**, nenhuma rota `/servicos` (404).
- Os serviços são apps transacionais **GeneXus/SIATE** em `portalweb.sefaz.rr.gov.br` (CND, DARE,
  Sintegra, CIPE, GIM…) — sem página "Central de Serviços" (tudo 404) e sem catálogo descritivo próprio.

## Achado central — catálogo embutido no `script.js`

O `script.js` da home traz um **array `const apps = [{category, title, description, href}, …]`** — um
catálogo **estruturado com descrição** (molde AP, mas array limpo, chaves não-minificadas):

```js
const apps = [
  { category: "cidadao", title: "Certidão Negativa",
    description: "Emite a certidão negativa de débitos estaduais para consulta e comprovação…",
    href: "https://portalweb.sefaz.rr.gov.br/cnd/servlet/wp_siate_emitircndcentralservicopublica" },
  …
];
```

- **20 entradas** → **16 hrefs distintos** (4 serviços aparecem em `cidadao` E `empresa`: Certidão
  Negativa, Consultar Pagamento DARE, Emissão CIPE, Validação CIPE → 2 ocorrências cada).
- `category`: empresa (14) / cidadao (6). `description`: 1 linha real (~71–108 chars, "curta").
  `href`: o app real (portalweb GeneXus, ou externo: Detran-RR, IBGE CNAE).

## Modelagem (molde AP/RN, parse do array JS)

- `titulo` = `title`; `descricao` = `description` (curta); **público** = `category` (Cidadão/Empresa);
  `classe` = "Serviços" (não há eixo de tema); `link` = `href` (identidade, dedup); `ocorrencias` =
  público × classe (o serviço em 2 categorias vira 2 ocorrências).
- 16 serviços, 20 ocorrências, 2 públicos.

## FAQ (não usado)

Há um chatbot `faq-chat.php?q=` com Q&A, mas é um **matcher** (retorna a melhor resposta), não um
catálogo listável — fora de escopo por ora.

## Rede

- Apache/HTTP2, UA AuliBot aceito. `script.js` é pequeno; sem gotcha aparente.

## Decisão

Fonte única e limpa (o `apps[]`) → parse direto, sem headless. Descrições curtas (o teto da fonte; os
apps GeneXus são transacionais, sem detalhe rico). Público = categoria.

---

<a id="se"></a>

# Descoberta — SEFAZ-SE (Sergipe), 26ª entidade

## Fonte

- Portal: `https://www.sefaz.se.gov.br/` = **SharePoint 2013** on-prem (MicrosoftSharePointTeamServices
  15.0; molde do PE). O REST `_api` é anônimo (parcial), mas o catálogo real é uma **página HTML**.
- Menu **SERVIÇOS → CARTAS DE SERVIÇOS** (`manuais_servicos.aspx`) aponta para o catálogo do cidadão:
  **`https://www.sefaz.se.gov.br/SitePages/servicos_cidadao.aspx`** (única página, ~890 KB).
- (Becos sem saída: "Servicos Importantes" = lista SP de só 12 atalhos; "Biblioteca de Servicos" = library
  de PDFs/ZIPs por tema — arquivos, não texto; `servicos_empresa.aspx` = 404. Tudo isso NÃO é a Carta.)

## `servicos_cidadao.aspx` — a Carta rica

Página única, **Bootstrap accordion**. **91 serviços**, cada um um painel:

- **Título** no heading: `<a href="#{id}">▾ Título</a>` (o `id` é a âncora/identidade do serviço).
- **Corpo** em `<div class="panel-collapse collapse" id="{id}"><div class="panel-body">` com campos
  `<p><strong>Rótulo:</strong> valor</p>`: Descrição do serviço, Legislação vinculada, Área responsável,
  Subsecretaria responsável, Requisitos exigidos, Onde solicitar, Forma de prestação, Canais de
  relacionamento, etc. Corpo típico ~900 chars (mediana), rico.

## Classe (tema)

Os serviços estão agrupados em 7 accordions-tema (`id="accordion_<tema>"`): DFe, ICMS, ITCMD, IPVA,
Simples Nacional, Contencioso, Cadastro de Contribuinte. Os 9 serviços "standalone" (Plantão Fiscal,
Consultas Tributárias, …) vêm ANTES do 1º tema → `classe = tema imediatamente anterior; senão "Serviços
Gerais"`. Distribuição: Cadastro 33, ICMS 17, IPVA 10, Serviços Gerais 9, Contencioso 8, Simples 6,
DFe 4, ITCMD 4 (= 91).

## Modelagem (molde PB/AC, rico, 1 GET)

- `titulo` = texto do heading (sem o "▾"); `descricao` = texto do `panel-body` (corte no próximo
  `panel-heading` p/ evitar vazamento; cap ~2500 chars — 1 painel do ITCMD tem ~22 KB de formulário).
- **público único "Serviços"** (a Carta é geral, cobre PF e PJ dentro dos requisitos — não há eixo de
  audiência por serviço); `classe` = tema; `link` = `servicos_cidadao.aspx#{id}` (identidade, único).

## Rede / TLS

- Apache/SharePoint, HTTPS padrão, UA AuliBot aceito. Sem gotcha de fingerprint (ureq funciona).

## Decisão

Catálogo genuinamente rico (91 fichas, 1 página) → parse HTML direto, sem headless, sem detalhe por
serviço. Público único; classe por tema.

---

<a id="to"></a>

# Relatório de descoberta — Carta de Serviços SEFAZ-TO (servicos.to.gov.br)

**Data:** 2026-07-05 · **Escopo:** descoberta + base para a implementação (18ª entidade). · **Órgão:**
Secretaria da Fazenda do Tocantins (SEFAZ-TO).

> **TL;DR — portal ASP.NET WebForms legado (HTML server-rendered, IIS 10), molde HTML-scraping (como
> BA/RJ), NÃO um SPA/JSON-API.** SEFAZ = órgão **`cod_empresa=37`**. Listagem (1 GET):
> `listar_servico.aspx?cod_empresa=37` → **45 serviços** (`card-servico-nome` + link
> `servico_detalhado.aspx?cod_assunto_documento_tipo={id}`). Detalhe rico por serviço (spans ASP.NET
> `lbl*` com id estável): descrição, público (`lblTipoRelacionamento`), categoria (`lblTxtServicoGrupo`),
> requisitos, documentos, taxa, prazo, legislação. **Cenário B** (público estruturado). Escopo escolhido:
> **descrição rica (45 detalhes)**.

---

## Fase 0 — robots

`servicos.to.gov.br/robots.txt` → **404** (IIS 10, sem robots). D-PA-ROBOTS cobre o TO como caso
preventivo (UA institucional AuliBot, cortesia entre GETs, nunca autenticar).

## Fase 1 — plataforma e listagem

- **ASP.NET WebForms / IIS 10** (páginas `.aspx`, jQuery 3.3.1 + Bootstrap admin theme, cookie
  `SERVICOS_SERVER_ID`). HTML server-rendered — **não** há JSON API nem SPA. Molde HTML-scraping.
- **Filtro por órgão:** SEFAZ = **`cod_empresa=37`** (achado no card "SECRETARIA DA FAZENDA / SEFAZ" da
  home). Contador dinâmico do card: **"45 serviços"** (guard).
- **Listagem completa (1 GET):** `https://servicos.to.gov.br/listar_servico.aspx?cod_empresa=37` →
  **45 serviços**, cada um: `<span class="card-servico-nome">{nome}</span>` +
  `<a href="servico_detalhado.aspx?cod_assunto_documento_tipo={id}">`. Nomes×links casam 1:1 (45/45).
  `detalhar_orgao.aspx` só mostra 4 (é a "vitrine"); a lista real é `listar_servico.aspx`.

## Fase 2 — enumeração

45 serviços, identidade = **`cod_assunto_documento_tipo`** (inteiro). Sem paginação (a lista vem
inteira). Contagem dinâmica = nº de links distintos na listagem (== contador "45"). Nunca hardcode.

## Fase 3 — payload de detalhe (`servico_detalhado.aspx?cod={id}`)

HTML server-rendered com o padrão gov.br "Carta de Serviços" (accordions). O conteúdo está em spans
ASP.NET com **id estável** (`ctl00_ContentPlaceHolder1_lbl*`) — mais robusto que parsear os accordions
aninhados. Mapa campo → snapshot:

| span (`lbl*`) | conteúdo | → snapshot |
|---|---|---|
| `lblTxtServico` | nome do serviço | `titulo` (ou o da listagem) |
| `lblTxtConceituacao` | "O que é" | `descricao` (lead) |
| `lblTxtRequisitoAcesso` | "Como solicitar" | `descricao` |
| `lblTxtDocumentacao` | "Documentos necessários" | `descricao` |
| `lblTituloTaxa` | "Custos e despesas envolvidas …" | `descricao` |
| `lblTituloPrazoExecutar` | "Prazo para conclusão …" | `descricao` |
| `lblTituloLegislacao` | "Legislação …" | `descricao` (opcional) |
| **`lblTipoRelacionamento`** | **público** ("Cidadão Empresa", "Órgão Público"…) | `publico` |
| **`lblTxtServicoGrupo`** | **categoria** ("Finanças, Impostos e Gestão Pública") | `classe` |
| `lblOrgaoGestor`/`lblSetorRecebedor` | órgão/setor (canal) | (contato, opcional) |

O HTML dos spans usa **entidades** (`&ccedil;`, `&eacute;`…) → decodificar (html5ever/`scraper`, lição
GO/ES). `descricao` rica = Conceituação + Como solicitar + Documentos + Custos + Prazo (seções não-vazias).

## Fase 4 — público e categoria (Cenário B)

- **Público = `lblTipoRelacionamento`** — vocabulário FIXO concatenado por espaço: observados
  **"Cidadão", "Empresa", "Cidadão Empresa", "Órgão Público"**. Parsear por vocabulário (longest-first:
  `Órgão Público` antes de `Cidadão`/`Empresa`) para não quebrar o "Órgão Público" (um valor, dois
  tokens). `ocorrencias` = público × classe.
- **Classe = `lblTxtServicoGrupo`** — a categoria; varia (maioria "Finanças, Impostos e Gestão Pública";
  há serviços cross-listados, ex. "Saúde e Vigilância Sanitária…"). Usar o valor cru (fidelidade),
  fallback "Geral".

## Fase 5 — destinos link-only

Muitos serviços apontam para os sistemas transacionais da própria SEFAZ-TO (`sefaz.to.gov.br`: CND,
DARE, etc.) e para `www.to.gov.br/sefaz` — **destinos link-only** citados no conteúdo. O `link` canônico
do snapshot é a página `servico_detalhado.aspx?cod={id}`; nunca autenticar nos sistemas destino.

## Pontos de decisão (candidatos a D-TO*)

1. **Escopo** — só SEFAZ (`cod_empresa=37`). O portal é **multi-órgão** (dezenas de `cod_empresa`) →
   3ª ocorrência da oportunidade "scraper estadual genérico" (D-PA-ACERVO), mas em ASP.NET/HTML, não
   JSON — parametrização menos direta. Registrar; não fazer agora.
2. **Robots** — coberto por D-PA-ROBOTS (TO = 3º caso; 404 = sem robots, sem bloqueio).
3. **Descrição rica** — escolhido: buscar os 45 detalhes (1 listagem + 45 GETs), montando a `descricao`
   das seções da Carta.
4. **Guard de contagem** — nº de links distintos na `listar_servico.aspx` (== "45"), dinâmico.

## Evidência bruta

Em `scratchpad/to/`: `home.html`, `lista37.html` (listagem SEFAZ), `det8017.html` (detalhe-modelo),
`sefaz37.html`. Endpoints e o mapa de `lbl*` acima.

---

<a id="rs-pareceres"></a>

# RS Pareceres — Portal de Legislação (Consultas Formais Respondidas)

**Data:** 2026-07-13 · **Escopo:** scraper da coleção **pareceres** do RS (não é entidade nova; o RS já
existe — coleta `pareceres` do `auli-scraper-rs`). · **Fonte:** `legislacao.sefaz.rs.gov.br/Site`
(Portal de Legislação, ASP.NET WebForms / IIS 10, **windows-1252**).

## Autorização / robots

`robots.txt` = `Disallow: /`; a busca declara-se **"Acesso Restrito"** (título + meta
`NOINDEX,NOFOLLOW`). A coleta destes pareceres **públicos** foi **autorizada pelo mantenedor** (a própria
SEFAZ-RS). UA institucional `AuliBot`, cortesia 500 ms, retry (o servidor pendura de vez em quando).

## Transporte — curl subprocess (como GO/DF/SE)

Com `ureq` a paginação sempre volta à página 1 / entrega resposta degradada — a camada na frente do IIS
serve conteúdo diferente ao ClientHello/headers do `ureq`. O **curl** — com os MESMOS cookie+viewstate —
devolve a página certa. Então listagem e detalhe vão por **curl subprocess**, com um **cookie jar** que
mantém a sessão `ASP.NET_SessionId`: **o postback pendura a conexão sem o cookie**, então o GET da página
1 é sempre fresco para semeá-lo.

## Listagem — o ponto crítico (estado de sessão + full-form)

`Search.aspx?CodArea=3&CodGroup=159` **NÃO é um grupo de pareceres**: cru (busca padrão), tem **367 docs
mistos** — 177 instruções normativas, 175 decretos, 26 pareceres, 7 leis. Os **372 pareceres** que o
navegador mostra vêm de um **filtro guardado na sessão**: o checkbox **"Consultas Formais Respondidas"**
(`RepeaterAreasGrupos$ctl01$cblAreasGrupos$4`) do `FormBuscaAvancada`, submetido por `BtnBuscar_Click`.

A paginação é postback WebForms (`__EVENTTARGET=LinkToPage`, `__EVENTARGUMENT=<pág>`). **Só o `__VIEWSTATE`
NÃO basta:** sem os campos do form o servidor perde o filtro e reverte à busca padrão (mistos). É preciso
**reenviar o formulário INTEIRO** a cada página — todos os inputs/hidden, o checkbox marcado, os selects —
como o browser faz (`collect_form_fields`). Com full-form, todas as ~19 páginas ficam em pareceres →
**372** (367 "PARECER" + 5 "INFORMAÇÃO"; a coleção inclui os dois tipos). Diagnóstico decisivo: `curl`
replicando o cookie+viewstate exatos do scraper devolvia a página 2 certa; a diferença estava no
formulário não reenviado, não no transporte.

Cada resultado: `<h5><a href="javascript:goDocument(<inpKey>,'')">TÍTULO</a></h5><p>ASSUNTO</p>`.

## Detalhe

`DocumentView.aspx?inpKey=N` — **público/anônimo** (não precisa da sessão), corpo em `#DOCContent .content`
(número + assunto + texto integral). Entidades HTML jurídicas/latinas decodificadas localmente
(`&ndash;`, `&ccedil;`, `&ordm;`, `&otilde;`, … — o `kit::decode_entities` só cobre um punhado).

## Saída / validação

Grava **só o intermediário** `data/rs/ref/rs-pareceres-temp.txt` (numero/assunto/corpo/link, **sem
`resumo`** — o estágio de resumo autorado é posterior e preserva o resumo já existente), e para. Validação:
**330 das 332 chaves do `.txt` autorado reproduzidas**, + ~43 pareceres novos; 1 corpo vazio (doc sem
`#DOCContent`). Intermediário é gitignored (`data/*/ref/*-temp.txt`).

**A página de verificação (31/12/2026).** O "1 corpo vazio" acima não era um documento sem texto. O portal às vezes
responde, com HTTP 200, um script do FortiWeb (marca `fwb_dat`) no lugar da página pedida: apareceu mais ou menos uma
vez em cada coleta completa, cada vez numa consulta, e o pedido seguinte trouxe a página certa. Na primeira carga caiu
no **Parecer 13271**, que ficou sem corpo, com um resumo tirado só do título, até ser refeito em 31/12. O coletor agora
trata essa página como falha e a pede de novo (detalhe e listagem), não guarda no cache página sem corpo e não grava
consulta sem texto.

## Checklist

- [x] Transporte curl + cookie jar (sessão) resolvidos.
- [x] Ponto crítico (full-form pagination preserva o filtro "Consultas Formais Respondidas"): 372.
- [x] Detalhe público confirmado (`#DOCContent`).
- [ ] Estágio de resumo autorado (`-temp.txt` → `rs-portal-pareceres.txt`) — próximo incremento.

---

<a id="tarf"></a>

# Descoberta — TARF / Tribunal Administrativo de Recursos Fiscais (tarf.sefaz.rs.gov.br)

**Discovery:** 08/08/2026. **Implantado:** mesma data (PRs #127 e #132) — o bloco final desta seção
registra o que a implementação confirmou, decidiu e descobriu depois.

## Fonte

- Ponto de partida: `https://tarf.sefaz.rs.gov.br/pesquisa?termo=&areas=&grupos=14543&assuntos=&dataInicio=&dataFim=`
- **Angular SPA** chamada internamente **"Legislacao 3.0"** (`<app-root>`, bundles webpack).
- Sistema **multiárea**: o mesmo backend serve `cage`, `receita`, `tarf` e `tesouro` (rotas
  `/areas/{area}` no bundle). O mesmo scraper cobriria as outras áreas da legislação da SEFAZ-RS com
  custo marginal baixo.
- `robots.txt` bloqueia acesso automatizado genérico; o discovery foi feito por `curl` local,
  garimpando o `main.bundle.js` — que está **pretty-printed**, o que facilitou ler os services
  Angular gerados por OpenAPI.

## Método

1. `curl` na URL de pesquisa → HTML de SPA vazio ⇒ os dados vêm por XHR.
2. Download do `main.bundle.js` + greps para mapear os services do `LegislacaoAPIClient` e as rotas
   `/api/...`.
3. Leitura do corpo dos services (assinaturas + montagem de `HttpParams`) para extrair os nomes
   EXATOS e a capitalização dos parâmetros — que é irregular (ver a tabela abaixo).
4. Testes de fumaça com `curl` direto.

## Contrato da API

### Listagem — `GET /api/PesquisaDocumentos`

| Parâmetro | Obs |
|---|---|
| `TamanhoPagina` | obrigatório |
| `NumeroPagina` | obrigatório, começa em 1 |
| `grupos` | **minúsculo**, repetível (`grupos=A&grupos=B`) — é array |
| `areas` | minúsculo, repetível — é array |
| `assuntos` | minúsculo, repetível — é array |
| `NumeroDoc`, `Termos` | opcionais |
| `DataInicio` / `DataFim` | opcionais; a SPA envia `.toISOString()` |

```text
GET /api/PesquisaDocumentos?TamanhoPagina=5&NumeroPagina=1&grupos=14543
```

```json
{
  "totalItens": 22590,
  "numeroPagina": 1, "tamanhoPagina": 5, "totalPaginas": 4518,
  "resultado": [
    { "titulo": "ACÓRDÃO 510/24", "grupo": "ACÓRDÃOS A PARTIR DE 2005",
      "grupoId": "b750f7f4-2628-4d5e-a669-1621a14e41d8", "area": "TARF",
      "numero": 51024, "dataDocumento": "2026-07-17T14:18:52", "ementa": "",
      "id": "ee87f4bc-12b9-4666-02cb-08dee4034157",
      "dataCriacao": "…", "dataAtualizacao": "…" }
  ],
  "temPaginaPosterior": true
}
```

- **Grupo 14543 = "ACÓRDÃOS A PARTIR DE 2005"**, 22.590 itens na data do discovery. O item traz o
  `grupoId` GUID; o filtro da query usa o id **numérico**.
- A `ementa` vem **vazia na listagem** — a real está no corpo.
- `numero` é o número do acórdão achatado (510/24 → `51024`).

### Metadados — `GET /api/Documentos/{id}`

Só metadados (campos da listagem + `assuntos: []`). **Não contém o corpo.**

### Corpo — `GET /api/documentos/{id}/DocumentoHtml`

- `NumeroPagina` (≥1) e `TamanhoPagina` (**entre 10 e 4000**, validado pelo servidor com mensagem
  explícita) são obrigatórios.
- Pagina os **dispositivos** do documento, no mesmo envelope da listagem.
- Cada item tem `id` (GUID do dispositivo) e `texto` (HTML).

O `texto` traz um cabeçalho em `<table>` com campos rotulados: ACÓRDÃO Nº, RECURSO Nº,
RECORRENTE(S) (com nomes de empresa e de pessoas físicas), RECORRIDA(S), PROCESSO Nº, AUTO DE
LANÇAMENTO Nº, DECISÃO DE 1ª INSTÂNCIA Nº e **EMENTA** — a ementa em CAIXA ALTA seguida de
parágrafos de fundamentação. Depois, o corpo do acórdão.

### Endpoints mapeados e não usados

`DocumentoPdf`, `informacao`, `IndiceDocumento`, `MenuDocumento`, `Assuntos`,
`Assuntos/GetByArea`, `Grupos` (útil se um dia quisermos enumerar grupos em vez de fixar 14543).
`/api/PesquisaConteudoDocumentos` é a busca DENTRO de um documento aberto (recebe `IdDocumento`),
não a listagem — descartado.

## Reproduzir o discovery

```bash
curl -s 'https://tarf.sefaz.rs.gov.br/main.bundle.js' -o /tmp/tarf-main.js
curl -s 'https://tarf.sefaz.rs.gov.br/api/PesquisaDocumentos?TamanhoPagina=5&NumeroPagina=1&grupos=14543'
curl -s 'https://tarf.sefaz.rs.gov.br/api/Documentos/ee87f4bc-12b9-4666-02cb-08dee4034157'
curl -s 'https://tarf.sefaz.rs.gov.br/api/documentos/ee87f4bc-12b9-4666-02cb-08dee4034157/DocumentoHtml?NumeroPagina=1&TamanhoPagina=4000'
```

## O que a implementação decidiu (08/08/2026)

O discovery fechou com seis pendências "para quando o assunto voltar". Ele voltou no mesmo dia; o
que ficou decidido:

- **Kind `tarf`** (o discovery cogitava `acordaos-tarf`), árvore `.md` no vocabulário unificado das
  demais coleções. Constantes em `auli-scraper-rs/src/tarf.rs`: grupo `14543`, página de listagem
  500, página de dispositivos 4000, lote de gravação 200.
- **Sem sinopse LLM.** O `## resumo` é a **fundamentação que o próprio acórdão traz no cabeçalho**,
  extraída na coleta; sem fundamentação, o fallback é a própria ementa. Nada é gerado por modelo —
  é uma diferença real frente aos pareceres, e é o que faz a coleção não depender de um passo LLM.
- **Regra do parser, unificada entre os dois layouts de tabela:** varrer TODAS as tabelas atrás da
  linha rotulada `EMENTA`; a ementa é o **primeiro parágrafo** da célula, e a fundamentação é o
  resto dela mais as linhas seguintes de rótulo vazio. Medido em amostra estratificada por ano
  (103 documentos) antes de fixar.
- **Árvore append-only** (`escrever_lote_se_ausente_com_resumo`): "existe ⇒ pula". Isso responde a
  pendência da mutabilidade — as atualizações (`dataAtualizacao`) são **ignoradas**. Decisão
  consciente, não omissão: revisitar se aparecer evidência de acórdão materialmente alterado.
- **Múltiplos dispositivos**: o `DocumentoHtml` é paginado de verdade, não se assume `totalItens=1`.

## O que só apareceu ao rodar

- **A contagem não fecha por identidade.** A varredura completa das 46 páginas achou 22.588 dos
  22.590 anunciados, e **68 slugs duplicados** — acórdãos distintos cujo número colide no nome de
  arquivo. A guarda de invariante teve de virar tolerante (três passadas acumulando antes de abortar),
  senão derrubaria uma coleta de 6h no fim.
- **Um terceiro layout**, ~1,5% do acervo (~340 acórdãos do Pleno): a ementa vem inline, num
  `<p><strong>EMENTA</strong>:`, sem âncora para o fim da fundamentação. **Ainda sem regra** — a
  decisão espera o censo que uma rodada completa produz.
- **`data/rs/raw/tarf-anomalias.txt`** é o registro dessas exceções, e é reescrito a cada rodada
  (logo, só vale como censo depois de uma rodada que vá até o fim). Na parcial de 3.800 documentos:
  68 `SLUG-DUPLICADO`, 18 `SEM-EMENTA`, 2 `FALHA-CORPO`.
- **Um acórdão com hífen no lugar da barra** (`Acórdão do pleno 100-25`) — não casa com a chave
  cronológica e vai para o fim da lista da aba, sem data inventada. Um em 3.800.
- **Dado pessoal no corpo**: nomes de recorrentes (empresas e pessoas físicas), números de processo
  e de auto de lançamento. São documentos públicos do portal, mas o fato está aqui de propósito,
  para quem for pensar em exposição ou em geração automática de texto sobre eles.

## Estado

**07/11/2026 — só de 2020 em diante (D-TARF-9, decisão do mantenedor): 4.712 acórdãos.** Os 17.802 de 2005–2019
saíram do acervo sem nova coleta: os `.md` foram arquivados em `data/rs/arquivo/rs-tarf-2005-2019.tar.gz` (conferido
com `tar d`), o `build-packs.sh rs tarf` reaproveitou os 4.712 vetores e o `auli remover` tirou os órfãos do pack
(327 → 69 MB). O `tarf.rs` descarta da listagem o que tem ano anterior a 2020 no número, antes de decidir quem é
inédito — sem isso a rodada seguinte buscaria de novo os 17.802 corpos. Número sem ano reconhecível fica ("Acórdão
00121" e "Acórdão 36721", pela leitura mais provável 001/21 e 367/21). O histórico abaixo é anterior ao corte.

**Acervo completo, atualizado em 18/10/2026: 22.514 acórdãos na árvore.** A pausa em 3.800 ficou para
trás; desde então a coleta é incremental — `auli-scraper-rs tarf` refaz a listagem inteira (46 GETs)
e só busca o corpo do que ainda não tem `.md`, e o `build-packs.sh rs` vetoriza só o novo. A rodada de
18/10 levou ~10 min e acrescentou 38 (22.476 → 22.514).

Como a conta fecha, na listagem dessa data:

| | |
|---|---|
| anunciados pelo portal (`totalItens`) | 22.627 |
| − `SLUG-DUPLICADO` (revisões do mesmo acórdão) | 68 |
| = únicos na listagem | 22.559 |
| − `SEM-EMENTA` | 29 |
| − `FALHA-CORPO` | 17 |
| = com `.md` na árvore | 22.513 |
| + acórdão que saiu da listagem e segue na árvore | 1 |
| **= árvore** | **22.514** |

As exceções são re-tentadas a cada rodada (do cache, quando o corpo já veio), então reaparecem no
`tarf-anomalias.txt` sem ser regressão. Esse arquivo é reescrito **durante** a rodada — para comparar
com a anterior, copie-o antes de rodar. Três `FALHA-CORPO` falham sempre, confirmadas por requisição
direta:

- **233/23** — o corpo tem 14 MB (o curl o traz em 76 s), quase tudo em 11 imagens, e passava do limite
  de 10 MB da resposta no scraper. **Recuperável desde 01/01/2027**, com o limite em 64 MB. As imagens
  (telas e fotos de produtos) ficam fora do texto.
- **202/23** e **457/23** — `504` do gateway do portal depois de ~88 s. **Recuperáveis desde 01/01/2027**: a rota
  `RedacoesAnteriores` entrega o mesmo acórdão (24 e 21 MB, quase tudo imagem), conferido com o `DocumentoPdf`. O
  coletor só a usa quando o `DocumentoHtml` falha e há uma versão só de cada dispositivo.

Na mesma data, nove dos "sem ementa" de 2020 em diante passaram a entrar: seis com a ementa sem o rótulo, um com o
rótulo vazio, um sem ementa (entra pela decisão) e um cuja cópia mais recente está vazia. Ficam de fora três, cuja página só
tem o número: 400/24, Pleno 001/24 e Pleno 045/23. Detalhe em [lista-tarf-sem-ementa.md](lista-tarf-sem-ementa.md#mudou-2027).

**ACÓRDÃO 066/26** (`aa0f538a-fb65-4d2b-ada4-08deb7f7f86a`, pedido de esclarecimento) saiu da listagem
do portal e não reaparece com outro id. A árvore é append-only, então ele continua no acervo e
citável pelo chat; tirá-lo é decisão humana (apagar o `.md` e rodar o `build-packs.sh rs`).

---

<a id="rs-faqs"></a>

# RS FAQs — Perguntas Frequentes do Portal de Serviços da Receita (atendimento.receita.rs.gov.br)

**Scraper:** coleção `faqs` do `auli-scraper-rs` (`auli-scraper-rs faqs`, ou `all` = FAQs + serviços), a
primeira coleção de FAQs do acervo — anterior ao REGISTRO, e por isso sem seção até a troca de raiz de
06/11/2026, registrada aqui. Módulo `src/faqs/` (`mod.rs` caminha, `fetch.rs` busca, `html.rs` extrai).

## Fonte

Portal "Matriz" da PROCERGS. Cada página declara em `data-matriz-source-uri` a chamada AJAX que traz o seu
miolo (`/_service/conteudo/pagedlistfilho?id=<N>&templatename=<template>`), e o **template** diz o que a
página é: `pagina.listapagina.categoriafaq[.comnavegacao]` = **menu** (filhos = categorias ou listas),
`pagina.listapagina.sanfona.comnavegacao` = **lista de FAQ** (sanfona de pergunta/resposta); qualquer outro
template é `Geral` (nó sem filhos e sem itens). O scraper lê a raiz, pede o AJAX com `currentPage=1&pageSize=100`,
fatia o `body` (JSON) por `class="panel panel-default"` e desce recursivamente pelos menus; a trilha (`origin`)
vem do breadcrumb da página-folha. Na coleta de 01/11/2026 eram 330 nós (60 menus, 251 listas, 19 `Geral`) e
644 arquivos no cache — ~650 requisições por rodada.

## As armadilhas

1. **O F5 na frente do `_service/*` (desde out/2026)** rejeita o ureq pela impressão do cliente e devolve o
   desafio JS do Bot Defense **com HTTP 200** (`window["bobcmn"]`/TSPD); o bloqueio do ASM é
   `<title>Request Rejected</title>`. Por isso o AJAX vai por `get_via_curl` com o `Accept` de um `$.getJSON`
   (`application/json, text/javascript, */*; q=0.01`), as páginas seguem no ureq, e nenhuma das duas páginas
   do F5 entra no cache (cache-first SEMPRE: gravada uma vez, envenenaria todas as rodadas seguintes) — na
   página quem a recusa é `f5::bloqueio_f5`; no AJAX, o desafio não é JSON e a leitura do `body` falha antes
   de gravar. As páginas de conteúdo ainda passam com UA de navegador (D-FROTA-UA: legado,
   nunca testado com `AuliBot` neste host).
2. **A raiz mudou de template em nov/2026.** `/perguntas-frequentes` virou um **índice novo**: sem
   `data-matriz-source-uri`, sem `panel panel-default`, ~5 MB com **1.854 perguntas de 233 páginas inline**
   (links `/<página>#panel-<N>`, 2.701 "Publicação:") agrupadas em oito acordeões (`#abx-icms`, `-ipva`,
   `-itcd`, `-taxas`, `-nfg`, `-ecac`, `-cert`, `-pref`). A caminhada o classifica como `Geral` e colhe **zero** — o que a
   guarda de `faqs::run` transforma em erro sem tocar snapshot nem árvore. O portal preservou a raiz antiga em
   **`/perguntas-frequentes-antigo`** (`id=108&templatename=pagina.listapagina.categoriafaq.comnavegacao`) — o
   **mesmo nó**: no cache de 01/11 a raiz `/perguntas-frequentes` declarava exatamente esse `id=108` —, e as
   páginas-filhas não mudaram de URL; a raiz do scraper passou a apontar para lá (06/11/2026). O 1º nível da
   árvore é o que o `body` do `id=108` lista (17 nós em 01/11), não a barra "Seções" das páginas de categoria.
   "-antigo" é nome de página em despedida: se sumir, a mesma guarda avisa. O índice novo foi estudado em
   [`ESTUDO-RS-Faqs-Indice.md`](faqs/ESTUDO-RS-Faqs-Indice.md) (06/11/2026): o `panel-N` dele é o mesmo do AJAX, todo
   painel dele está na coleta com o mesmo texto, a trilha sai igual em 94% das páginas, e a diferença 1.990 →
   1.854 são 107 cópias da caminhada (o mesmo painel em duas URLs) e as 29 do Piloto RTC – IBS, que ele não lista.
   Ele é gerado, não ao vivo; fica como guarda e plano B (D-RSFAQ-1..6, pendências §20).
3. **Queda parcial é silenciosa.** Erro ao caminhar uma página vira `eprintln!` e o laço segue; falha no AJAX
   devolve nó vazio — uma categoria que caia leva a subárvore inteira. Vale também para o F5: abaixo da raiz,
   o desafio/bloqueio é um erro como outro qualquer (`Error walking` / `Error fetching body`). Quem pega isso é a guarda de
   encolhimento de `scripts/tools/update-rs-faqs.sh` (compara com o `.anterior`).
4. **Botões de UI dentro do painel.** Depois da linha "Publicação:", cada `panel-body` tem `<button
   onclick="copiarLink(N)">Copiar link</button>` e `<button onclick="copiar(N)">Copiar resposta</button>` (2 por
   painel, nenhum outro `<button>` no acervo). Até 06/11/2026 o texto deles entrava em toda resposta — e nos
   vetores; o conversor agora descarta o `<button>` inteiro (D-RSFAQ-3).
5. **Páginas-alias.** O portal publica alguns painéis em duas URLs (`/integracao` e `/notaintegrada`,
   `/1-2-declaracao-de-conteudo-eletronica-dc-e` e `/faq-dc-e`…), e a caminhada visita as duas: em 06/11/2026, 107 dos
   1.990 itens eram cópias. O `panel-N` é global, então o snapshot fica com a primeira ocorrência de cada painel na
   ordem da caminhada (D-RSFAQ-4); a árvore da aba de FAQs segue com as duas páginas, como o portal.
6. **Itens de menu que são PDF** (D-RSFAQ-7, 07/11/2026). Sete itens redirecionam (303) para um PDF em
   `/upload/arquivos/…`, e o ureq recusava o corpo ("stream did not contain valid UTF-8"): nunca entraram no acervo.
   Entram os cinco PDFs de perguntas, pela lista `FaqSource::pdfs` (texto pelo `kit::pdf`; link `<item>#page=N` — o
   item redireciona para o PDF vigente): a NFCom (`/faq-nfcom`, GES Comunicações, 11/2025, 25 em 5 seções), o GES
   Bebidas (`/faq-ges-bebidas`, 07/2026, 83 em 9 capítulos), o GES Comunicações (`/duvidas-gerais-ges-com`, 07/2022, 36
   em 3 capítulos), o Convênio ICMS 201/17 (`/convenio-icms-201-17`, 2023, 13) e a Autorregularização
   (`/programas-de-autorregularizacao`, 09/2022, 16) — **173 perguntas**. Em 21/12/2026 entrou o
   sexto, que o portal pôs no menu GES Bebidas: a NFC-e sem GTIN
   (`/pdf-perguntas-e-respostas-emissao-de-nfc-e-sem-gtin`, 12/2026, 15) — **188**. Um leitor só (`faqs/pdf.rs`) para os
   seis moldes do Word: cabeçalho e rodapé = as linhas que se repetem em metade das páginas ou mais; o sumário sai (e não é
   lista-mestra: o de Bebidas não tem a 5.10 nem a 5.11); a numeração do corpo manda — "N.M." em capítulos "N. TÍTULO"
   nos GES, "N." ou "N)" corrida nos outros, "Seção N:" na NFCom (a Seção 2 recomeça no 7: aviso); item numerado sem
   "?" fica fora ("14) Legislação compilada:", no Convênio: aviso); "R.:"/"R:" sai da resposta; item de lista abre
   parágrafo. Trilha = breadcrumb do menu-pai | item | seção ou capítulo (o PDF sem nenhum dos dois é uma página de FAQ
   só). As tabelas do Word saem achatadas em texto, e as imagens se perdem. Ficam fora, com "é um PDF, não uma página"
   no log: o "Manual para Declaração de ITCD" (manual, decisão do mantenedor), o `/nfcom-faq` (o mesmo PDF da NFCom, no
   menu GES Comunicações) e as orientações de transporte internacional (não são perguntas).

## Guardas e transporte

- `Err` sem gravar nada: zero FAQs na caminhada; página da **raiz** que devolva o desafio/bloqueio do F5.
  Nas páginas-filhas, e no AJAX de qualquer nó, o mesmo erro só derruba a subárvore daquele nó (armadilha 3)
  — o AJAX da raiz leva a árvore toda, e aí quem para é a guarda de zero FAQs.
- Cache-first sempre (`data/rs/raw/cache/faqs/`, página e `_body` por URL); `--usecache` = miss vira erro.
  Trocar a raiz cria um arquivo de cache novo para ela; o das filhas continua válido.
- `retry` 3× com backoff; AJAX por `curl`, páginas por ureq; UA de navegador nos dois. Os PDFs vão por ureq com o
  AuliBot, e o cache guarda o texto extraído (`<url>_pdf.txt`).
- Saída: `data/rs/raw/rs-faqs-tree.json` (a árvore que a aba de FAQs consome — único artefato sem outra
  fonte) e `data/rs/rs-faqs-snapshot.json`, nessa ordem e atômicos. Cada pergunta com o próprio link,
  `<página>#panel-N` — o hash que o portal usa para abrir o painel (`expandirAccordionPorHash`) e o que o botão
  "Copiar link" copia (D-RSFAQ-5); o snapshot sem as cópias de painel (armadilha 5).
- Atualização: `scripts/tools/update-rs-faqs.sh` (apaga o cache antes; guarda de encolhimento; confere o poppler,
  que os PDFs exigem).

---

<a id="sc-faqs"></a>

# SC FAQs — Perguntas Frequentes da SEF-SC (www.sef.sc.gov.br/perguntas)

**Discovery e implantação:** 31/10 a 01/11/2026. Estudo completo, com as medições
e as decisões D-SCFAQ-1..8: [`docs/faqs/ESTUDO-SC-Faqs.md`](faqs/ESTUDO-SC-Faqs.md). Coleção `faqs` do
`auli-scraper-sc` (`auli-scraper-sc faqs`, ou `all` = serviços + FAQs). **1.306 perguntas** na rodada de
01/11.

## Fonte

O mesmo portal Next.js (Pages Router) dos serviços. A base antiga,
`caf2.sef.sc.gov.br/.../ConsultarBaseConhecimento.aspx`, hoje redireciona (307) para `/perguntas`. Os chunks
JS não chamam API externa: os dados saem do `getServerSideProps`, pelo `/_next/data/<buildId>/…`. O
`buildId` vem do HTML de `/perguntas` e muda a cada deploy, então o cache usa a URL lógica, sem ele.

- **Árvore:** `GET /_next/data/<buildId>/perguntas.json` → `respostaApi.assuntosBusca`, com 31 raízes. As
  raízes são as do JSON, não os 15 cards do HTML; as 16 extras dão 0 perguntas, exceto a `72` (DTEC), com 1.
  Não declarar o `IconeBase64`, que traz PNGs inteiros.
- **Perguntas:** `GET /_next/data/<buildId>/perguntas/buscar.json?assunto=<raiz>`, uma chamada por raiz,
  sem paginação. A lista já traz a resposta íntegra; não há detalhe por pergunta. Só `assunto`, `texto` e
  `numero` são reconhecidos. Qualquer outro nome volta `buscar:false` em silêncio, por isso `buscar:false`
  é erro, não "zero resultados".
- **Link oficial:** `/perguntas/buscar?numero=<BaseConhecimentoID>`. A `/perguntas/<AssuntoID>` mostra só
  parte do assunto; para o nó da aba, o link é `/perguntas/buscar?assunto=<AssuntoID>`.

## As três armadilhas

1. **O dobro.** `assunto=<nó intermediário>` devolve cada descendente duas vezes (`75` → 44 linhas, 22
   únicas; `2955` → 134/67). O dobro vem da fonte e é determinístico. Dedup por `BaseConhecimentoID`
   dentro de cada raiz, com `linhas → únicas` no log. A guarda de verdade é estrutural: uma pergunta
   tem um `Assunto`, então pertence a uma raiz só, e `Σ únicas por raiz == únicas no total`.
2. **A árvore tem só 2 níveis.** O 3º (ex.: Benefícios Fiscais › TTD/Fundos › Aspectos Gerais, `166`)
   só aparece no `Assunto{AssuntoID, Nome, SuperiorHierarquicoID}` de cada pergunta. Em Benefícios
   Fiscais, 49 de 67 perguntas estão num assunto ausente da árvore. O mapa de assuntos é a árvore
   **completada pelas perguntas**, e a trilha sobe por `SuperiorHierarquicoID`. Rodada de 01/11:
   4 trilhas de 1 nível, 513 de 2, 789 de 3.
3. **HTML às vezes.** `Questao`/`Resposta` vêm ora em texto puro com `\n`, ora em HTML (`p`, `br`, `a`,
   `font`, `span`, `strong` + entidades; 22 de 67 em Benefícios Fiscais). O `html_para_texto` (desde 07/11/2026, o do kit, com `quebras_do_fonte`) converte
   `<a href>` → `texto "url"`, bloco → quebra de linha, tira o resto e decodifica as entidades. O texto
   puro passa sem mudar, inclusive as quebras no meio da frase que vêm da fonte. Nenhum `[[url âncora]]`
   (o formato dos serviços) no acervo.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: `buscar != true` ou `errorCode` preenchido em qualquer
  chamada; uma pergunta em duas raízes; cadeia de pais que não resolve; zero perguntas no total;
  pergunta sem texto de `Questao` (D-SCFAQ-3f; `Resposta` vazia passa).
  `Visibilidade ≠ 2` só avisa: em 01/11, todas eram 2.
- **Sempre à rede.** Diferente do resto do kit (cache-first), o cache em `data/sc/raw/cache/faqs/` só é
  lido com `--usecache`, que reproduz snapshot e árvore byte a byte. Ler do cache por padrão faria a
  atualização seguinte repetir a primeira coleta em silêncio, como aconteceu com os serviços do SC em
  31/10.
- 33 GETs com o UA `AuliBot` e 1 s de cortesia (as constantes do `pareceres.rs`); `ureq` passa.
- Saída: `data/sc/raw/sc-faqs-tree.json` (o `FaqNode` de `auli_scraper_kit::faqtree`, o mesmo do RS;
  um nó pode ser `Menu` e ter `faq_items`; nó sem pergunta na subárvore é omitido) e
  `data/sc/sc-faqs-snapshot.json`, nessa ordem e atômicos.
- Atualização: `scripts/tools/update-sc-faqs.sh` (guarda de encolhimento contra o `.anterior`).

## Limitação conhecida — 4º nível

A `perguntas.json` só tem 2 níveis. O 3º entra no mapa de assuntos pelo `Assunto` das perguntas
(`completar_mapa`), então um assunto só está no mapa se está na árvore **ou** tem ao menos uma
pergunta pendurada diretamente nele. Se a SEF-SC criar um 4º nível `A › B › C › D` em que só `D`
tem pergunta, a subida de `D` chega a `C`, que não está em lugar nenhum, e a coleta inteira para
**antes de gravar** (guarda D-SCFAQ-3c, teste `pai_fora_do_mapa_e_erro`):

```
assunto <C> fora do mapa de assuntos — a cadeia de pais de <D> não resolve
```

É a falha certa, alta e sem tocar no acervo, mas não se resolve sozinha. Em 01/11/2026 não havia
4º nível (trilhas 4/513/789 de 1/2/3 níveis); a limitação é latente.

**Remédio, se acontecer** (não implementado — é código para um caso que não existe). A página do
assunto, `GET /_next/data/<buildId>/perguntas/<id>.json?id=<id>`, traz em `respostaApi.assunto` o
`Nome` e os `Subassuntos` **reais** (a do `75` lista 166, 169, 293, 168 e 167, que a `perguntas.json`
mostra como `[]`). Mas ela traz `SuperiorHierarquicoID: null` em tudo, inclusive no próprio assunto
(conferido em 01/11/2026). Então buscar a página do elo ausente `C` não diz quem é o pai dele: o
remédio é **descer**. A partir dos assuntos já no mapa, busca-se a página de cada um e acrescentam-se
os `Subassuntos` com o pai que a própria descida conhece, até `C` aparecer, com um teto de
profundidade contra ciclo.

---

<a id="pr-faqs"></a>

# PR FAQs — Perguntas Frequentes do SAC da SEFA-PR (atendimento.fazenda.pr.gov.br/sacsefa)

**Discovery e implantação:** 01/11/2026. Estudo completo, com as medições e as decisões D-PRFAQ-1..9:
[`docs/faqs/ESTUDO-PR-Faqs.md`](faqs/ESTUDO-PR-Faqs.md). Coleção `faqs` do `auli-scraper-pr` (`auli-scraper-pr faqs`,
ou `all` = serviços + FAQs). **1.321 perguntas** em 48 referentes e 274 assuntos na rodada de 01/11.

## Fonte

As 6 fichas "perguntas frequentes" da Carta de Serviços (`www.fazenda.pr.gov.br`, o Drupal dos serviços)
levam todas ao **Portal de Atendimento do SAC**, uma aplicação PHP à parte, em outro host. HTML
server-side, sem API, sem sessão para as páginas, sem `robots.txt` (404).

- **Índice:** `GET /sacsefa/portal/index` → 48 links `assuntosReferente/<id>`, com o nome longo do
  referente no `h4` do mesmo cabeçalho ("IPVA - Imposto sobre a Propriedade de Veículos Automotores").
  Os ids têm lacunas, e toda lacuna dá 302 para o `index` (referente desativado — a ficha do ITCMD da
  Carta apontava para o `19` até a coleta de serviços de 01/11/2026; o ITCMD de hoje é o `60`). **O `index`
  é a fonte de verdade**; nunca
  varrer ids.
- **Referente:** `GET /sacsefa/portal/assuntosReferente/<id>` traz o referente inteiro, sem paginação:
  cards de assunto (`headPanel<idAssunto>`) → painéis de pergunta (`heading<N>` + `collapse<N>`), com
  `Pergunta Nº <N>` no cabeçalho e `Referente:`/`Assunto:` + a resposta em `<p>` no corpo. De
  52 KB a 594 KB (o ITCMD, 185 perguntas); 6,3 MB os 48.
- **Link:** não há rota por pergunta (`pergunta/<N>` e afins dão 302; a busca é `POST`). O link é a
  página do referente + `#heading<N>`. A âncora não abre o painel (ele fica num card recolhido, e a
  página não lê `location.hash`): o usuário cai no topo do referente certo.

## As quatro armadilhas

1. **TLS com cadeia incompleta.** O servidor manda só o folha `*.fazenda.pr.gov.br`, emitido pelo
   **Sectigo Public Server Authentication CA DV R36** — outro intermediário, não o OV R36 do AC. `curl`
   e `ureq` falham com o store do sistema. O PEM do DV R36 (AIA do folha, válido até 21/03/2036) vai
   embutido como trust anchor do rustls num agent só do módulo `faqs` (o molde do AC). **O folha vence
   em 21/11/2026**: se a renovação vier de outro emissor, a coleta falha alta no handshake e o PEM tem
   de ser trocado — o procedimento (conferir o emissor novo com `openssl s_client`) está na mensagem de
   falha do `update-pr-faqs.sh`. O `www.fazenda.pr.gov.br` manda a cadeia completa e não precisa disso.
2. **`<` como texto.** As respostas usam `<` como seta de menu ("Cadastro de Contribuintes < Alteração
   Cadastral < Dados Cadastrais", 12 ocorrências) e a 1775 cita `<Consulta Pendencias>`. O `<[^>]+>` do
   SC apagaria texto em 2 respostas (a 1775 e a 2274, onde a seta vem antes de um `<b>`). A conversão
   só tira as tags de uma **lista fechada** (`a b br center div em font hr i img li ol p span strong sub
   sup u ul`); qualquer outro `<…>` fica.
3. **"Assunto:" dentro da pergunta.** A 2247 (referente 28) tem `Assunto: "Outorga de..."` no texto
   da pergunta. Cada campo é lido só na sua metade do painel — número e pergunta no cabeçalho,
   `Assunto:` e resposta no corpo —, senão a guarda de assunto dispara (foi o que ela fez na 1ª rodada).
4. **Pergunta repetida e imagem.** Há 17 pares de pergunta com o mesmo texto no mesmo referente (em
   assuntos diferentes): sem a âncora `#heading<N>`, a url seria a mesma e os `.md` colidiriam. E 11
   respostas trazem tabela ou ícone em imagem (`/sacsefa/images/…`), 3 delas só a imagem: `<img src>`
   vira `"<url absoluta>"`, a convenção da âncora vazia.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: `index` sem referente; referente sem nenhuma pergunta na
  página (o 302 de um referente desativado cai no `index`, que reusa `perguntaFrequentePanelHeader` e
  `heading<N>` para os cards de referente — nada disso vira pergunta); nº de
  `perguntaFrequentePanelHeader` no HTML ≠ painéis parseados; `heading<N>` ≠ `Pergunta Nº`; `Assunto:`
  do painel ≠ título do card que o contém; um número de pergunta em dois lugares; pergunta sem texto.
  Só avisam: resposta vazia depois da conversão e resposta com tag de estrutura fora da lista fechada
  (`table`/`tr`/`td`, `h1`–`h6`, `blockquote`, `pre`, `form`…), que sairia literal no `.md` (0 e 0 em 01/11).
- **Sempre à rede**, como no SC: o cache em `data/pr/raw/cache/faqs/` só é lido com `--usecache`, que
  reproduz snapshot e árvore byte a byte.
- 49 GETs com o UA `AuliBot` e 1 s de cortesia (as constantes do `pareceres.rs`), ~1 min.
- Saída: `data/pr/raw/pr-faqs-tree.json` (raiz → 48 `Menu` de referente → 274 `Faq` de assunto, cada
  pergunta com o próprio `url`) e `data/pr/pr-faqs-snapshot.json`, nessa ordem e atômicos. Trilha
  sempre de 2 níveis: `<nome longo do index> | <assunto>`.
- Resposta = todos os `<p>` do corpo, um por linha, com o corpo limitado ao `<script` da página (o último
  painel encosta no rodapé, que também tem `<p>`). Em 01/11/2026, um `<p>` por painel em 1.321/1.321.
- Atualização: `scripts/tools/update-pr-faqs.sh` (guarda de encolhimento contra o `.anterior`).

---

<a id="sp-faqs"></a>

# SP FAQs — Perguntas Frequentes da SEFAZ-SP (listas SharePoint por subsite)

**Discovery e implantação:** 01/11/2026. Estudo, medições e decisões D-SPFAQ-1..9:
[`docs/faqs/ESTUDO-SP-Faqs.md`](faqs/ESTUDO-SP-Faqs.md). Coleção `faqs` do `auli-scraper-sp` (`auli-scraper-sp faqs`, ou
`all` = serviços + FAQs). **2.665 perguntas** em 64 subsites com conteúdo na rodada de 01/11.

## Fonte

O mesmo portal SharePoint (`portal.fazenda.sp.gov.br`) e a mesma `_api` anônima dos serviços. A página
central `/Paginas/perguntas-frequentes.aspx` não traz pergunta no HTML: é um plugin JS
(`/BibliotecaDeScripts/pluginPerguntasFrequentes.js`) que faz duas chamadas, e o scraper repete as duas.

- **Subsites:** `GET /servicos/_api/web/lists/getByTitle('Homes 360')/items?$select=Id,Title,URLHome` →
  99 Homes. O `URLHome` vem de quatro jeitos: relativo com barra (94), relativo **sem** a barra
  (`/servicos/isencao-icms-veiculos` — o botão do portal monta um link quebrado com ele; o scraper põe a
  barra), ausente (3) e absoluto para outro domínio (o de Recursos Humanos, em `www.sfp.sp.gov.br` — o
  plugin não o lê, e o scraper o pula com aviso). `/_api/web/webs` não é público: a `Homes 360` é a fonte.
- **Perguntas:** `GET <URLHome>_api/web/lists/getByTitle('Perguntas Frequentes')/items?$select=Id,Title,
  Resposta,Assunto&$orderby=Title&$top=1000`, uma por subsite. 95 listas respondem 200 (31 vazias); nenhuma
  passa de 1.000, mas o `d.__next` é seguido. `Assunto` é MultiChoice (`results: [...]`): 388 perguntas têm
  mais de um. O `ItemCount` da lista conta rascunhos que o anônimo não vê — não serve de guarda.
- **Link:** o que o botão "copiar link" do portal copia (`TemplatePerguntasFrequentesGeral.html`):
  `<URLHome>Paginas/perguntas-frequentes.aspx#ID=<Id>`. O `DispForm.aspx` do item dá 401. O `#ID=` separa as
  perguntas de mesmo texto no mesmo subsite (32 em 01/11) — sem ele, os `.md` colidiriam.

## As armadilhas

1. **O `Id` é por lista.** A identidade é (subsite, `Id`); o `Id 68` existe em vários subsites.
2. **HTML do editor SharePoint.** A `Resposta` vem com entidades numéricas por toda parte (`&#58;` 12 mil
   vezes, `&#160;`, emojis `&#128073;`), o U+200B do editor, quebras de linha cruas, `<style>`, `<svg>`,
   tabelas e `href`/`src` relativos com entidades (`https&#58;//`, `/servicos/…`). Diferente do PR, o editor
   escapa o `<` do texto (`&lt;escrituras&gt;`): toda tag sai, e as entidades só são decodificadas depois.
   O espaço cru é colapsado antes de os blocos virarem linha (senão a frase se parte), `<style>`/`<svg>`
   saem com o conteúdo, célula de tabela vira espaço ("CST_ICMS 53") — não `|`, porque as respostas citam
   registros SPED (`|C197|SP90090278|…`) — e `href`/`src` relativos ganham o domínio. O decodificador é o
   `decode_html` do `pareceres.rs`, que já tratava as numéricas.
3. **O `Title` é texto puro.** A pergunta 530 do SAT tem "(`<IM>`)" de verdade: o título só passa pelo
   `clean`, nunca pela retirada de tags.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: nenhum Home com `URLHome` do portal; `Id` repetido numa lista;
  pergunta sem texto; zero perguntas no total; qualquer chamada que falhe (inclusive uma página `__next`).
  Resposta vazia só avisa (0 em 01/11).
- **Sempre à rede**, como no SC e no PR: o cache em `data/sp/raw/cache/faqs/` só é lido com `--usecache`, que
  reproduz snapshot e árvore byte a byte.
- 97 GETs com o UA `AuliBot` e 1 s de cortesia (as constantes do `pareceres.rs`), ~2 min. A lista do Profisco
  estourou o timeout de 60 s uma vez na 1ª rodada e passou na 2ª tentativa.
- Saída: `data/sp/raw/sp-faqs-tree.json` (raiz → 64 `Menu` de subsite → 365 `Faq` de assunto; a pergunta com
  vários assuntos aparece em cada um, como no portal, num total de 3.068 itens) e
  `data/sp/sp-faqs-snapshot.json` (um `FaqRaw` por pergunta, trilha `<Home> | <assunto>, <assunto>`), nessa
  ordem e atômicos.
- Atualização: `scripts/tools/update-sp-faqs.sh` (guarda de encolhimento contra o `.anterior`).

## Limitação conhecida — dois subsites com o link quebrado no próprio portal

O link do botão "copiar link" leva a uma página inexistente em dois subsites: `cfaiim` (Conta Fiscal AIIM, 33
perguntas, página 404) e `evolucao-funcional` (1 pergunta, 401 — intranet). O scraper usa o mesmo formato do
portal; quem abre a pergunta desses dois cai no erro do SharePoint. O `sefazidentity` redireciona (301) para
`www.sfp.sp.gov.br` e funciona.

---

<a id="mg-faqs"></a>

# MG FAQs — Perguntas Frequentes do Portal SPED MG e da Base de Conhecimento do CSM

**Discovery e implantação:** SPED em 01/11/2026, CSM em 02/11/2026. Estudo, medições e decisões
D-MGFAQ-1..15: [`docs/faqs/ESTUDO-MG-Faqs.md`](faqs/ESTUDO-MG-Faqs.md) (§10 = o SPED, §11 = o CSM). Coleção `faqs` do
`auli-scraper-mg` (`auli-scraper-mg faqs`, ou `all` = serviços + FAQs). **310 perguntas** na rodada de 02/11:
SPED 149 (NF-e 87, NFC-e 62) e CSM 161 (rejeições de DF-e 61, Sintegra - PED 100).

## Fonte 1 — o Portal SPED MG (`faqs.rs`)

Outro host que o CSM ServiceNow dos serviços: OpenCms exportando HTML estático (sem API, sem AJAX, `robots.txt`
404).

- **Módulos:** a barra da home (`<a class="menu menu-N" href="/spedmg/<sigla>/" title="…">`) — 15. O nome vem da
  sigla e do `title`: "NF-e - Nota Fiscal Eletrônica".
- **Entrada de FAQ:** o menu lateral de cada módulo. Seis têm "Perguntas e Respostas", com o caminho que cada um
  quis (`nfe/Perguntas-Frequentes/`, `cte/faq/`, `cteos/Perguntas-e-Respostas/`, `efd/faq/`, `mdfe/perguntas/`…) —
  não dá para adivinhar a URL. **Só NF-e e NFC-e são FAQ em HTML no SPED**: a página do CT-e e a do CT-e OS
  apontam para o portal nacional do CT-e, a do MDF-e para o da SVRS, e a da EFD para dois PDFs e um `.docx`. O
  scraper avisa esses quatro e segue; os outros nove não têm a entrada.
- **Índice:** título de seção em `<p><strong>` (romano: "I. Conceito, uso e obrigatoriedade da NF-e") e, abaixo,
  uma tabela: linha com o número e o link é pergunta; linha sem link é **sub-tópico** (no NF-e, os 8 da seção III).
  O link vai para `respostas_<romano>/index.html#<âncora>`.
- **Respostas:** uma página por seção, exportada do Word, cortada entre o `<div id="conteudo">` e o menu lateral.

## As armadilhas do SPED

1. **A âncora é por página, não por módulo.** `#1` existe na I e na II do NF-e; a NFC-e usa `#a1`, `#b1`… (a letra
   da seção). A identidade é (página, âncora), e o link é o do índice, exato.
2. **Cada página de respostas é de um jeito.** Âncora `<a name="N">` (NF-e), `<a id="aN">` (NFC-e), nenhuma (NF-e
   VIII e IX, e a 1ª pergunta da I), pergunta numerada em texto ("8. É possível…") ou só pelo `<ol start="2">`
   (NFC-e I), pergunta e resposta no **mesmo `<p>`** separadas por `<br>` (NF-e VIII). A pergunta é localizada
   pela âncora que o índice anuncia, trocada por uma marca antes da conversão para texto; sem ela, pela primeira
   linha, depois da pergunta anterior, que começa com o `N.` do índice. As âncoras que o índice não anuncia
   (`emissao`, os `OLE_LINK` do Word) são ignoradas. Nas 7 sem âncora, o link abre o topo da página, como no portal.
3. **O índice e a página não escrevem a pergunta igual** (9 de 149: "ás"/"às", "IEmpresa"/"Empresa", "–
   NF-e"/"(NF-e)"). O texto vem da página, que é o que se lê no destino do link e tem as correções; o do índice
   serve de conferência.
4. **O sub-tópico é do índice.** A página o repete como "• Título" antes da pergunta que o abre (6 dos 8) ou o
   omite ("Pessoa Física", "Novas Informações com Versão 3.10"). A linha "• <sub-tópico>" no fim de uma resposta
   sai; no meio, é texto.
5. **HTML do editor:** só `&nbsp;` e `&gt;` como entidades e nenhum `<` cru nas 17 páginas → toda tag sai e as
   entidades são decodificadas depois (a regra do SP); célula vira espaço; 3 `href` relativos ganham o host.
   "novo conteúdo" (marcador editorial em vermelho, na IX.3) fica, como está.

## Fonte 2 — a base "SRE - Dúvidas Frequentes" do CSM (`csm.rs`)

O mesmo ServiceNow dos serviços (`atendimento2.fazenda.mg.gov.br/csm`). **`robots.txt` = `Disallow: /`** no host
inteiro: a coleta é decisão do mantenedor, sem autorização da SEF-MG ([auli_pendencias.md](auli_pendencias.md)
§42). 81 artigos em três categorias; a natureza vem da categoria, numa lista fechada no código:

| Categoria | Artigos | Vira |
|---|---|---|
| DF-e - Correção de Erros / Rejeições | 61 | 61 perguntas: o título ("Rejeição 215: Falha no schema XML.") e a seção "Resposta para o Erro" |
| Sintegra - PED | 1 | 100 perguntas: um par P./R. da tabela por pergunta, sem o `N)` |
| Orientações Tributárias DOLT/SUTRI | 19 | fora — documentos de 4 a 65 mil caracteres, não FAQ (não são baixados) |

As armadilhas do CSM, na mesma numeração:

6. **A lista só vem com sessão.** A página `kb_search` não traz os resultados: o widget "Knowledge Result" os pede
   num POST que exige o cookie e o token `g_ck` que a página HTML entrega a qualquer visitante (sem login). Sem
   eles, `invalid_token: true`. Um GET da página abre a sessão; o POST, com a janela `end: 100`, traz a base inteira
   e a contagem do portal (`meta.count`).
7. **Filtrar pela base.** Sem o filtro a busca devolve 235: a base "SRE - Serviços públicos" é a dos serviços do
   `mg.rs`, já no acervo.
8. **Robô não recebe o texto.** Com o AuliBot, o ServiceNow responde `isCrawlerBot: true` e omite o artigo: o
   módulo usa o UA do kit, como os serviços (D-MGFAQ-8).
9. **O que a página do artigo engana:** a "Descrição do Erro" vem cortada em ~40 caracteres (a pergunta é o
   título, que para em 100 em 6 deles — limite da base); o "Assunto" (só na 690) repete o título; o editor emite
   entidades numéricas (`&#34;`, `&#61;`, `&#43;`), decodificadas antes das do kit. A lista vem por visualizações:
   as rejeições saem pelo título, para o snapshot só mudar quando a base muda.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: home sem módulo; página sem `#conteudo` ou sem menu lateral; link de
  pergunta do índice fora de linha de tabela (contagem crua ≠ parseados); (página, âncora) repetida; pergunta do
  índice não localizada na página; linha localizada que não é a pergunta do índice (menos da metade das palavras
  do índice — a menor medida é 0,91); página de "Perguntas…" que linka páginas do SPED mas nenhuma de respostas
  (índice com markup novo — sem isto o NF-e sumiria com um aviso); zero perguntas no total; qualquer chamada que
  falhe. Resposta vazia só avisa (0 em 01/11).
- `Err` antes de gravar, no CSM: sessão recusada; busca vazia ou com menos itens que o `meta.count`; artigo de
  outra base, sem exatamente uma categoria, de categoria fora da lista ou repetido; página servida a robô ou sem o
  número do artigo; rejeição sem "Resposta para o Erro"; tabela do PED sem pares P./R. alternados ou com buraco
  na numeração; pergunta ou resposta vazia.
- **Sempre à rede**, como no SC, no PR e no SP: o cache em `data/mg/raw/cache/faqs/` só é lido com `--usecache`
  (no CSM, a lista e os artigos, sem sessão), que reproduz a árvore byte a byte e o snapshot a menos do
  `coletado_em`. Os serviços do MG seguem cache-first.
- SPED: 37 GETs com o UA `AuliBot`. CSM: 64 requisições (a página, o POST, 62 artigos) com o UA do kit. 1 s de
  cortesia nos dois, ~2 min.
- Saída: `data/mg/raw/mg-faqs-tree.json` (raiz → `Menu` por módulo do SPED → seção: `Faq` sem sub-tópico, `Menu`
  com um `Faq` por sub-tópico quando tem; a III.1 do NF-e, que vem antes do primeiro sub-tópico, fica nos
  `faq_items` do `Menu` da seção, e a aba a mostra depois dos filhos; depois, `Menu` "SRE - Dúvidas Frequentes" → um
  `Faq` por categoria) e `data/mg/mg-faqs-snapshot.json` (um `FaqRaw` por pergunta, trilha `<módulo> | <seção>`,
  `<módulo> | <seção> | <sub-tópico>` ou `SRE - Dúvidas Frequentes | <categoria>`), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-mg-faqs.sh` (guarda de encolhimento contra o `.anterior`).

---

<a id="ms-faqs"></a>

# MS FAQs — Perguntas Frequentes da FAQ do Fale Conosco MS (www.faleconosco.ms.gov.br/faq)

**Discovery e implantação:** 02/11/2026. Estudo, medições e decisões D-MSFAQ-1..12:
[`docs/faqs/ESTUDO-MS-Faqs.md`](faqs/ESTUDO-MS-Faqs.md) (§8 = a sondagem da API e a implementação). Coleção `faqs` do
`auli-scraper-ms` (`auli-scraper-ms faqs`, ou `all` = serviços + FAQs). **1.200 perguntas** em 71 assuntos e 384
subtemas na rodada de 02/11.

## Fonte

O site da SEFAZ-MS (WordPress) não tem FAQ própria — as páginas de tema linkam "Perguntas Frequentes – SEFAZ MS" para
a FAQ do Fale Conosco, uma aplicação AngularJS 1.2 sobre uma API REST pública: POST
`https://www.faleconosco.ms.gov.br/faq/recursos/faq/<ação>` com corpo `[{"key": …, "value": …}]`, sem sessão. Sem
`robots.txt` (404); o AuliBot passa.

- **Assuntos:** `listassunto` → 71, cada um com `qtdeFaq`, a contagem do portal (a guarda natural).
- **Subtemas:** `listdetalhamentoassunto` (`idAssunto`) → 384 ao todo (o NF-e tem 24).
- **Perguntas:** `listfaqpordetalhamentoassunto` (`idAssunto`, `idDetalhamentoAssunto`) → `id`, `pergunta` e uma
  prévia da resposta.
- **Resposta:** `getrespostafaq` (`idFaq`) → `{"data": ["<html>"]}`.

## As armadilhas

1. **A resposta da lista é uma prévia.** Cortada em ~100 caracteres, no meio da tag e do link; a inteira é uma
   chamada por pergunta — 1.200 das 1.656 requisições da rodada.
2. **A página de ouvidoria (`ouvidoria.jsf`) não é o catálogo.** Lista 70 assuntos; a API tem 71 — faltam BP-e (26
   perguntas) e NFGas (1).
3. **Sem rota por pergunta.** A pergunta abre num clique dentro da página do subtema. O link é o do subtema com
   `?idFaq=<id>`, que o AngularJS 1.2 ignora na rota (abre o subtema) e que separa no acervo as duas perguntas que o
   portal repete no mesmo subtema em versões diferentes.
4. **HTML do Word.** Comentários condicionais com `<xml>` e `<style>`, e entidades nomeadas que o kit não conhece
   (`&ndash;`, `&ordm;`, `&sect;`, `&ldquo;`…) → o texto sai pelo parser HTML (`scraper`), que decodifica tudo e
   descarta os comentários.
5. **A ordem dos assuntos é da API**, e não é alfabética nem por id: a coleta ordena assuntos e subtemas pelo nome e
   as perguntas pelo `id`.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: lista de assuntos vazia; resposta fora do formato `{"data": [...]}`;
  perguntas únicas de um assunto ≠ `qtdeFaq`; acervo vazio; pergunta sem texto; qualquer chamada que falhe. Avisos:
  subtema sem perguntas, resposta vazia (0 e 0 em 02/11).
- **Sempre à rede**; o cache em `data/ms/raw/cache/faqs/` (chave = a url da ação com os parâmetros na query) só é
  lido com `--usecache`, que reproduz a árvore byte a byte e o snapshot a menos do `coletado_em`.
- 1.656 POSTs com o UA `AuliBot` e 1 s de cortesia, ~30 min.
- Saída: `data/ms/raw/ms-faqs-tree.json` (raiz → `Menu` por assunto → `Faq` por subtema) e
  `data/ms/ms-faqs-snapshot.json` (um `FaqRaw` por pergunta, trilha `<assunto> | <subtema>`), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-ms-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

---

<a id="mt-faqs"></a>

# MT FAQs — Nota MT, site da SEFAZ (www5) e Portal MT

**Discovery e implantação:** 02/11/2026 (Nota MT) e 07/11/2026 (fase 2: site da SEFAZ e Portal MT). Estudo,
medições e decisões D-MTFAQ-1..14: [`docs/faqs/ESTUDO-MT-Faqs.md`](faqs/ESTUDO-MT-Faqs.md) (§8 e §10). Coleção `faqs` do
`auli-scraper-mt` (`auli-scraper-mt faqs`, ou `all` = serviços + FAQs). **194 perguntas** em 15 grupos de três
fontes na rodada de 07/11: Nota MT 135, site da SEFAZ 48, Portal MT 11.

## Fonte

A FAQ do Nota MT, o programa de cidadania fiscal da SEFAZ-MT. A página `notamt/duvida` é um shell Angular; o módulo
da dúvida (chunk lazy) chama `GET https://www.sefaz.mt.gov.br/notamt/api/duvidas` — sem sessão, sem corpo — e
agrupa o resultado num acordeão. **Uma chamada** traz tudo: `id`, `descDuvida`, `descResposta` (a resposta
inteira), `descGrupoDuvida` (`"3 - PRÊMIOS E ENTIDADES"`), `statusDuvida` (`{ativo, valor, id}`) e
`numrOrdemDuvida`. O `robots.txt` do host é inalcançável (o https redireciona para o http e de volta, em laço);
o AuliBot passa.

O **site da SEFAZ** (`www5.sefaz.mt.gov.br`, Liferay): a página "Todos os Serviços" (`/servicos`) lista as 24
áreas de serviço; o menu de cada área (`div.mosaic-relateds-list`) tem, ou não, o item "Perguntas frequentes"; a
página dele traz as perguntas em negrito, terminadas em "?", no `div.mosaic-content` (`kit::linhas`). Em 07/11, 5
áreas têm o item: Contencioso Administrativo Tributário (21), Declarações Fiscais — DIMP (11) e Documentos Fiscais
— NFA-e (16) com perguntas; Autorregularização com a página vazia; ITCD apontando para o Portal do Conhecimento,
que não as tem mais. O `robots.txt` declara `Crawl-delay: 30`, honrado.

O **Portal MT** (`portal.mt.gov.br`, X-Via, o portal do Estado): `GET /v1/department/secretaria-de-estado-de-fazenda`
dá o id da SEFAZ, e `POST /v1/faq {"uo": [<id>]}` as perguntas dela (11 em 07/11), com a resposta em HTML, a
categoria, o tipo e o status; cada pergunta tem a página própria, `/perguntas-frequentes/<id>`.

## As armadilhas

1. **O hub "Perguntas frequentes" do `www5` não tem perguntas.** Ele manda para um Portal do Conhecimento que foi
   refeito sem elas (404), e os PDFs "FAQ Cadastro" e "FAQ ITCD" são de 2017 e nada os linka (fora, D-MTFAQ-10).
   As perguntas atuais estão nas páginas das áreas de serviço, que se acham pelo menu de cada área — nunca por
   lista no código (D-MTFAQ-11). O catálogo X-Via dos serviços não tem FAQ; a FAQ do portal do Estado, sim.
2. **Sem rota por pergunta.** O SPA só tem a rota `duvida`: todas as 135 perguntas têm o mesmo link, e o nome do
   `.md` (pergunta + hash de link e pergunta) depende só da pergunta — repetida, um arquivo sobrescreveria o outro.
   Guarda `Err` (0 repetidas em 02/11).
3. **A ordem da API é embaralhada.** A coleta ordena os grupos pelo número do prefixo e as perguntas pela
   `numrOrdemDuvida` (uma sem ordem, a 136, vai para o fim do grupo; o `id` desempata).
4. **HTML simples e às vezes malformado** (`</li>•item</li></br>`): `<br>`, listas, `<b>`, dois links. Conversão
   por regex (link → `texto "url"`, bloco → quebra de linha, resto sai); nenhuma entidade em 02/11.
5. **Grupo sozinho não diz de quê.** "PROGRAMA" e "CADASTRO" são do Nota MT: a trilha é `Nota MT | <GRUPO>` (entra
   no texto vetorizado) e a árvore tem o nível da fonte (a aba de FAQs começa pelos filhos da raiz). As outras
   fontes seguem o molde: `SEFAZ-MT | <área>` e `Portal MT | <categoria>` (sem categoria, o tipo: "Institucional").
6. **Uma pergunta partida em dois negritos.** A 6ª da NFA-e vem como `<strong>…da NFA-</strong><strong>e?</strong>`;
   o `kit::linhas` junta as duas. A sondagem tinha contado 15; a página numera de 1 a 16.
7. **"Resposta:" no começo.** O Contencioso abre toda resposta com `<strong>Resposta:</strong>`; sai na coleta.
8. **30 s entre as chamadas ao `www5`** (`Crawl-delay`): 30 GETs, **~15 minutos** por rodada. Nos outros hosts, 1 s.
9. **O id da SEFAZ no X-Via não é fixo no código:** vem do `GET` do órgão a cada rodada. Pergunta de outro órgão na
   resposta é a API que mudou o filtro (`Err`).

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: resposta fora do formato (array de dúvidas com todos os campos); `id`
  repetido; grupo fora de `N - NOME`; acervo vazio (nenhuma dúvida ativa); pergunta sem texto; pergunta repetida
  no mesmo link; a chamada que falhe. No `www5`: menos de 15 áreas em "Todos os Serviços"; página de perguntas sem
  exatamente um `div.mosaic-content`; pergunta sem resposta; nenhuma área com perguntas. No X-Via: órgão ou FAQ
  fora do formato; pergunta de outro órgão; nenhuma pergunta. Avisos: dúvidas e perguntas inativas (ficam fora),
  página de área sem pergunta (Autorregularização e ITCD em 07/11), resposta vazia.
- **Sempre à rede**; o cache em `data/mt/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a
  byte e o snapshot a menos do `coletado_em`.
- UA `AuliBot`: 1 GET ao Nota MT, 30 ao `www5` (30 s entre eles), 1 GET e 1 POST ao X-Via (cache por URL e
  corpo); ~15 minutos.
- Saída: `data/mt/raw/mt-faqs-tree.json` (raiz → `Menu` por fonte → `Faq` por grupo; o grupo leva o link da página,
  e o item do Portal MT, o da própria pergunta) e `data/mt/mt-faqs-snapshot.json` (um `FaqRaw` por pergunta),
  nessa ordem e atômicos.
- Atualização: `scripts/tools/update-mt-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

---

<a id="go-faqs"></a>

# GO FAQs — Perguntas Frequentes do site Orientação Tributária (orientacaotributaria.sefaz.go.gov.br)

**Discovery e implantação:** 02/11/2026. Estudo, medições e decisões D-GOFAQ-1..10:
[`docs/faqs/ESTUDO-GO-Faqs.md`](faqs/ESTUDO-GO-Faqs.md). Coleção `faqs` do `auli-scraper-go` (`auli-scraper-go faqs`, ou
`all` = serviços + FAQs). **1.298 perguntas** em 115 termos de categoria (44 temas) na rodada de 02/11.

## Fonte

O site "Orientação Tributária" da Economia-GO, um SharePoint 16 instalado no órgão, linkado pela página de orientação
tributária do `goias.gov.br`. A REST `_api` é anônima: `GET /_api/web/lists/getbytitle('Perguntas Frequentes')/items`
com `$top=5000` traz a lista inteira (`Pergunta0` e `Resposta` em HTML, `CategoriaId` = o `TermGuid`, o campo oculto
`m611689e352b49adae244c5880ecdf12` = `Nome|TermGuid`, `Modified`). Sem `robots.txt` (404). A mesma `_api` lista a
biblioteca `Pareceres` (1.266 documentos) — fora desta coleção.

## As armadilhas

1. **O host "canônico" está quebrado.** A página declara `orientacaotributaria.economia.go.gov.br` como canônico, mas
   ele responde 404 a tudo; o site e os links são do `…sefaz.go.gov.br`.
2. **A REST não dá o caminho da categoria.** O `Label` do campo de taxonomia é o índice na lista oculta (`"3"`), o
   campo oculto dá só o nome do termo, e "Informações Gerais" nomeia ~20 termos de temas diferentes. A lista oculta
   da taxonomia exige login (401); `TaxCatchAll` e `FieldValuesAsText` não servem; o `owssvr.dll` é barrado pelo WAF
   (403). O caminho ("Decreto nº 4.852/97 - RCTE:Informações Gerais") vem do **formulário público do item**
   (`DispForm.aspx?ID=`), que embute o item em JSON com a categoria pelo caminho (`IsPathRendered`): um formulário
   por termo, o do menor `Id`.
3. **Termo renomeado.** O campo oculto guarda o nome de quando o item foi salvo: 3 itens de 2018 dizem
   "Informações Fiscais" num termo que hoje é "Informações Gerais". Vale o formulário; a conferência que pega
   formulário mal lido é por termo (o caminho termina no nome que algum item dá ao termo).
4. **A FAQ está parada.** O site avisa "atualizadas até 31/12/2019" (07/07/2021); há itens alterados até 26/08/2022.
   A trilha abre com `Orientação Tributária (até <ano da alteração mais recente>)` (decisão do mantenedor).
5. **Perguntas repetidas** (49 textos, 99 itens) → o link é o formulário de cada item.
6. **HTML do editor SharePoint** (o mesmo das FAQs do SP): `&#58;` no lugar de `:` até nos `href`, links relativos
   para PDFs de pareceres e manuais, tabelas, imagens, símbolos matemáticos (`&#119872;`). Respostas só com imagem
   (6) viram o link da imagem.
7. **Dados pessoais no formulário:** autor e editor (nome e e-mail de servidores). O scraper só lê o `"Categoria"`.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: resposta da `_api` fora do formato; `__next` (a lista passou de 5.000);
  lista vazia; `Id` repetido; pergunta vazia; item sem categoria ou sem o nome do termo; formulário sem exatamente
  um `"Categoria"`; caminho com nível vazio ou que não termina no nome de nenhum item do termo; qualquer GET que
  falhe. Avisos: itens com nome antigo do termo (3), respostas vazias (0).
- **Sempre à rede**; o cache em `data/go/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a
  byte e o snapshot a menos do `coletado_em`.
- 116 GETs (a lista + 115 formulários) pelo `ureq`, UA `AuliBot`, 1 s de cortesia, ~2 min. O WAF JA3 do GO é só do
  `api.go.gov.br` (serviços).
- Saída: `data/go/raw/go-faqs-tree.json` (raiz → `Menu` com a marca do site → os níveis do caminho; nós na home do
  site, que é pública — a página de FAQ exige login —, itens com o formulário) e `data/go/go-faqs-snapshot.json`
  (um `FaqRaw` por pergunta), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-go-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

---

<a id="df-faqs"></a>

# DF FAQs — Perguntas e Respostas do Portal da Receita e Perguntas Frequentes do ISS/NFS-e

**Discovery e implantação:** 02/11/2026. Estudo, medições e decisões D-DFFAQ-1..10:
[`docs/faqs/ESTUDO-DF-Faqs.md`](faqs/ESTUDO-DF-Faqs.md). Coleção `faqs` do `auli-scraper-df` (`auli-scraper-df faqs`, ou
`all` = serviços + FAQs). **993 perguntas** na rodada de 02/11: 900 da Receita (22 temas, 81 tipos de atendimento) e
93 do ISS/NFS-e (6 seções).

## Fonte

- **(A) Receita** — `www.receita.fazenda.df.gov.br/aplicacoes/perguntasfrequentes/` (ColdFusion, o host da Carta de
  Serviços): `perguntasfrequentes.cfm` é uma casca com um formulário por tema (`codAssunto` + o `select` dos tipos de
  atendimento); as perguntas chegam por `POST perguntasFreqBusca_div.cfm` (`selectTipoAtendimento`, `codAssunto`,
  `buscaPergunta`), com `tipo=0` = o tema inteiro. `robots.txt`: `Allow: /`.
- **(B) ISS/NFS-e** — `iss.fazenda.df.gov.br/online/Default/PerguntasFrequentes.aspx` (ASP.NET, plataforma terceirizada
  sob o domínio oficial): uma página, `<h5>` por seção e pares `div.accordionHeader`/`div.accordionContent`. Sem
  `robots.txt` (404).
- Fora: o site do Nota Legal (403 ao AuliBot; o tema está na Receita com 58 perguntas).

## As armadilhas

1. **O WAF JA3 da Carta vale para a FAQ** (mesmo host): o `ureq` leva reset; o curl passa — e passa com o AuliBot.
   O kit ganhou o POST de formulário pelo curl e o UA como parâmetro do caminho curl.
2. **Respostas truncadas no meio de um comentário do Word.** O banco corta o campo em ~64 KB; 3 respostas acabam
   num `<!-- [if gte mso 9]><xml>…` sem `-->`. Num parse único do fragmento, o comentário aberto engole as perguntas
   seguintes (no navegador, o tema ITCD mostra 13 das 28). O fragmento é cortado nos embrulhos de cada pergunta
   (`div#collapsePerguntasFrequentes`, id repetido) antes do parse.
3. **Lixo do Word nas respostas** — CSS `mso-` e XML em comentários condicionais (33 respostas): o conversor tira
   `<style>`, `<script>` e comentários inteiros. O `html_to_text` dos serviços não serve (deixa o CSS vazar e apaga
   os links).
4. **`href` que não é endereço:** caminho de arquivo do Outlook (`file:///C:/Users/…`), um parágrafo inteiro no lugar
   da URL, `javascript:` no ISS — só `http(s)` e `mailto` entram no texto.
5. **Prefixo "R."** em 723 respostas, com variantes (`R:`, `R .`, `R.:`, colado, dobrado, `R` sem pontuação) — sai só
   no começo.
6. **Perguntas de texto repetido:** 50 textos em mais de um id na Receita (30 com respostas diferentes), 18 entre
   seções do ISS. A app não tem endereço por pergunta → o link leva o id (`#collapse<id>`) na Receita e a seção
   (`#<slug>`) no ISS; senão um `.md` sobrescreveria outro.
7. **O ISS não tem identidade estável:** os GUIDs dos itens mudam a cada carga. Repetição dentro da mesma seção (2,
   uma só com outras quebras de linha) sai uma vez; resposta diferente de verdade é `Err`.
8. **Os tipos de atendimento não são as classes dos serviços** (0 de 81): são a taxonomia do Atendimento Virtual. O
   sufixo `" - serviço"` (49 rótulos) sai da trilha.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: menos de 18 temas; tema repetido ou sem título na casca; `codAssunto` ou
  tipo não numérico; embrulho sem exatamente um `div.card`, card sem link ou sem resposta; tipo com pergunta fora do
  tema; id repetido entre temas; pergunta vazia; menos de 800 perguntas da Receita ou de 80 do ISS; repetição
  divergente na mesma seção do ISS; erro do ColdFusion; qualquer chamada que falhe. Avisos: pergunta em dois tipos
  (fica o primeiro; 0), tema sem perguntas (0), repetição na seção do ISS (2), resposta vazia (0).
- **Sempre à rede**; o cache em `data/df/raw/cache/faqs/` (chave = URL + campos do POST) só é lido com `--usecache`,
  que reproduz a árvore byte a byte e o snapshot a menos do `coletado_em`.
- Receita pelo curl (1 GET + 103 POSTs), ISS pelo `ureq` (1 GET); UA `AuliBot`, 1 s de cortesia, ~2 min.
- Saída: `data/df/raw/df-faqs-tree.json` (raiz → `Receita-DF` → temas → tipos, e `ISS/NFS-e` → seções, na ordem do
  portal; nós na página da fonte, itens com o link de cada pergunta) e `data/df/df-faqs-snapshot.json` (um `FaqRaw`
  por pergunta), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-df-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

---

<a id="am-faqs"></a>

# AM FAQs — Perguntas Frequentes das páginas do Portfólio de Serviços (www.sefaz.am.gov.br)

**Discovery e implantação:** 02/11/2026. Estudo, medições e decisões D-AMFAQ-1..10:
[`docs/faqs/ESTUDO-AM-Faqs.md`](faqs/ESTUDO-AM-Faqs.md). Coleção `faqs` do `auli-scraper-am` (`auli-scraper-am faqs`, ou
`all` = serviços + FAQs). **176 perguntas** na rodada de 02/11, de 47 das 306 páginas da árvore (285 lidas, 109 cópias
entre páginas irmãs).

## Fonte

- **A seção "Perguntas Frequentes" do detalhe** de cada página do Portfólio de Serviços —
  `GET /portfolio-servicos/detalhes/{id}` com `RSC: 1` (o flight RSC, o mesmo transporte dos serviços). No
  `serviceDetails`, `visibleSections` diz se a seção aparece e `perguntasRespostasHtml` traz o HTML — inline ou como
  referência `"$c"` a um bloco de texto `c:T<tamanho hex>,<html>` do mesmo flight.
- O índice é a árvore `items` de `/portfolio-servicos/todos` (a dos serviços): os 243 serviços com detalhe e as 63
  categorias com página — uma delas, a 302, tem perguntas. `robots.txt`: não existe (404).
- Fora: o Portal do Servidor Fazendário (64 páginas no mesmo flight, 5 com FAQ — RH dos servidores); as Perguntas e
  Respostas do GCC (casca Struts2-jQuery, conteúdo por JS — pendência); a FAQ do Portal NFC-e (PDF de 2017).

## As armadilhas

1. **Os blocos de texto do flight vêm colados** (`…</p>b:T…`, sem `\n`) e o tamanho é em **bytes**. Buscar `c:T`
   direto acharia o `1c:T` (os ids de linha são hex e passam de 30 num detalhe): o flight é lido de linha em linha
   desde o começo.
2. **Seção oculta com marcação no campo** (a 1143: 1.264 bytes de `<p>&nbsp;</p>`): o portão é `visibleSections`, não
   o campo.
3. **O flight da listagem tem mais do que a árvore:** 370 ids em URLs de detalhe, 64 deles no bloco
   `linksPortalServidorFazendario`. O índice é a árvore `items`, como nos serviços.
4. **HTML de editor livre.** Perguntas numeradas `1)`, `1.`, `1 -`, `1 –` em `<p>`, `<h3>`, `<div>` ou `<li>`; pergunta
   e resposta no mesmo `<p>`, separadas por `<br>` (às vezes `<br data-start=…>`); `<div>` aninhado; tabela e
   listas na resposta; comentários do Word (4 páginas); links (16 páginas). O conversor das FAQs do DF dá as linhas.
5. **Número que não é pergunta:** `2.1)` é subtítulo dentro da resposta do REDAR; o REDAR tem 2 tópicos numerados sem
   "?" em 5 (viram a pergunta inteira); um passo a passo numerado sem "?" não pode virar perguntas — daí a regra dos
   50 %.
6. **Seção sem nenhuma pergunta** (302, texto corrido sobre regime especial) → 1 FAQ, "Dúvidas frequentes — <nome>".
7. **Cópias entre páginas irmãs:** o Refis em 5 páginas, parcelamentos, REDAR, certidões, PCD, IE — ficam na de menor
   id.
8. **`?profile=…` e `?gerarTaxa=true&profile=…`** nas URLs da árvore: o detalhe é o mesmo (conferido no 882); o link
   sai sem query, como o dos serviços.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: flight sem a âncora; `visibleSections` ou `perguntasRespostasHtml` fora de
  "uma vez só"; seção visível com o campo `null`, com referência que não leva a um bloco ou com HTML sem texto;
  referência RSC de outro tipo; pergunta sem resposta; a mesma pergunta duas vezes na página com respostas diferentes;
  menos de 280 páginas, de 40 com perguntas ou de 150 perguntas; qualquer GET que falhe. Avisos: numeração fora de
  ordem (0), linhas antes da primeira pergunta (0).
- **Sempre à rede**; o cache em `data/am/raw/cache/faqs/` (chave = URL) só é lido com `--usecache`, que reproduz a
  árvore byte a byte e o snapshot a menos do `coletado_em`.
- `ureq`, UA `AuliBot`, 1 s de cortesia; 307 GETs (~230 KB cada), ~13 min.
- Saída: `data/am/raw/am-faqs-tree.json` (raiz → categorias de topo → páginas, na ordem do portfólio; a categoria com
  perguntas próprias as tem no próprio nó; nós no detalhe, ou na listagem quando a categoria não tem perguntas) e
  `data/am/am-faqs-snapshot.json` (um `FaqRaw` por pergunta), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-am-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

---

<a id="ma-faqs"></a>

# MA FAQs — Perguntas Frequentes do Portal SGC (portal-sgc.sefaz.ma.gov.br/portal/perguntas-frequentes)

**Discovery e implantação:** 06/11/2026. Estudo, medições e decisões D-MAFAQ-1..4:
[`docs/faqs/ESTUDO-MA-Faqs.md`](faqs/ESTUDO-MA-Faqs.md). Coleção `faqs` do `auli-scraper-ma` (`auli-scraper-ma faqs`, ou
`all` = serviços + FAQs). **336 perguntas** em 20 raízes e 55 subcategorias na rodada de 06/11.

## Fonte

A página "Perguntas Frequentes" do Portal SGC — o mesmo SPA Angular sobre a API Spring dos serviços (`#ma`). O módulo
da página (chunk lazy `src_app_portal_faq_faq_module_ts`, achado pelo mapa de chunks do `runtime.js`) chama
`GET /sgc/api/faq/perguntas/faq?publicado=true` com o mesmo token anônimo (login com as credenciais públicas do
bundle, header `AuthorizationPortal`); sem token, 401. **Uma chamada** traz tudo: `id`, `pergunta` (texto puro),
`resposta` (HTML de editor rico), `ativo`, `publicado` e `categoria` (`{id, nome, ordem, ativo, publico,
categoriaPai}`). Nenhum host da SEFAZ-MA tem `robots.txt` (404).

## As armadilhas

1. **O filtro é obrigatório e é o único que vale.** Sem `publicado=true` vêm 353 itens: os 17 a mais são da categoria
   inativa "DFE.02 - CANAL VERDE", que a página não mostra — e que dizem `publicado: true` no próprio item. A coleta
   manda o filtro exatamente como a página e não filtra por flag nenhum do lado dela.
2. **A `categoriaPai` aninhada vem rasa.** Dentro de uma subcategoria, a mãe chega com `ordem: null` e `ativo: false`
   (valores de omissão); na pergunta pendurada direto na raiz, a mesma categoria vem completa (`ordem` 0–20). Nome e
   ordem da raiz saem só daí — como na página, que só desenha um grupo que tem pergunta própria. Por isso toda raiz
   com subcategorias tem 1 pergunta de apresentação ("Sobre o IPVA", "Sobre a EFD"…), e subcategoria cuja raiz não
   tem nenhuma é `Err` (a página não a mostraria).
3. **Sem rota por pergunta.** O template é um acordeão (`ngbCollapse` + `innerHTML`) sem `id`, âncora nem parâmetro:
   as 336 têm o link da página, e o nome do `.md` (pergunta + hash de link e pergunta) depende só da pergunta. Duas
   "Sobre a seção" (RTC e Ativação de Novas Empresas) colidiriam → a pergunta que aparece em mais de uma raiz ganha o
   nome da raiz entre parênteses (D-MAFAQ-2); repetida dentro da mesma raiz é `Err`.
4. **Espaços nos nomes** (`" REFIS - …"`, `"NOVO SISTEMA DE  DOWNLOAD …"`) e nas perguntas (`"IP.01.001 -  Qual…"`):
   normalizados. **`U+FEFF`** colado ao texto em 6 respostas: removido (o `clean` do kit não o tira).
5. **HTML de editor rico**: `<p>`, `<br>`, `<strong>`, listas, 370 links, muito `<p><br></p>`; sem imagem nem iframe.
   Conversão por regex (link → `texto "url"`, bloco → quebra de linha, entidades decodificadas, linhas vazias fora).
   Três `href` vêm malformados na fonte (um e-mail sem `mailto:`, um host sem esquema, um trecho de texto) e ficam
   como vieram.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: resposta fora do formato; `id` repetido; categoria sem nome; categoria de
  três níveis; subcategoria sem raiz com pergunta própria; acervo vazio; pergunta sem texto; pergunta repetida
  depois da desambiguação; o login ou a chamada que falhe. Aviso: resposta vazia depois da conversão (0 em 06/11).
- **Sempre à rede**; o cache em `data/ma/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a
  byte e o snapshot a menos do `coletado_em`.
- 1 login + 1 GET com o UA `AuliBot`, segundos. O agente é o dos serviços, com o intermediário GlobalSign embutido;
  desde 11/2026 o `portal-sgc` manda a cadeia inteira, e a âncora segue valendo (mesmo emissor).
- Ordem: raízes pela `ordem`, subcategorias pelo `id` (como a página), perguntas pelo texto (`id` desempata).
- Saída: `data/ma/raw/ma-faqs-tree.json` (raiz → `Faq` por raiz sem subcategoria, `Menu` com a pergunta de
  apresentação e um `Faq` por subcategoria nas outras; tudo com o link da página, itens sem `url`) e
  `data/ma/ma-faqs-snapshot.json` (um `FaqRaw` por pergunta, trilha `<raiz>` ou `<raiz> | <subcategoria>`), nessa
  ordem e atômicos.
- Atualização: `scripts/tools/update-ma-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

---

<a id="pe-faqs"></a>

# PE FAQs — Perguntas e Respostas do IPVA e do ITCMD (www.sefaz.pe.gov.br/Servicos/…/Perguntas-e-Respostas.aspx)

**Discovery e implantação:** 06/11/2026. Estudo, medições e decisões D-PEFAQ-1..6:
[`docs/faqs/ESTUDO-PE-Faqs.md`](faqs/ESTUDO-PE-Faqs.md). Coleção `faqs` do `auli-scraper-pe` (`auli-scraper-pe faqs`, ou
`all` = serviços + FAQs). **59 perguntas** (IPVA 40, ITCMD 19) na rodada de 06/11.

## Fonte

Duas páginas de publicação do mesmo SharePoint 2013 dos serviços: `/Servicos/IPVA/Paginas/Perguntas-e-Respostas.aspx`
e `/Servicos/ICD/Paginas/Perguntas-e-Respostas.aspx`, ambas atualizadas para 2025/2026 (EC 137/2025, LC 563/2025). A
`_api` e o `listdata.svc` respondem 403 ("Acesso Negado") → HTML server-side, lista curada (molde PA/PR), 2 GETs de
~800 KB com 1 s entre eles. O corpo de cada página é o único `div.ms-rtestate-field[id$="_RichHtmlField"]`.
`robots.txt` gerido pela Cloudflare: `User-agent: *` → `Allow: /`, `Content-Signal: search=yes,ai-train=no,
use=reference`; ~35 robôs nomeados com `Disallow: /`, não o AuliBot.

## As armadilhas

1. **A pergunta é o número, não o negrito.** O negrito é irregular (`<b>` depois de `<a name>`, número e texto em
   `<strong>` separados, `<strong>` partido no meio da palavra). A coleta segmenta pela sequência: `N. ` com N = a
   anterior + 1 abre pergunta; `N.M - ` com N = a atual, M = o subitem seguinte e texto terminado em "?" também
   (IPVA 5.1; ITCMD 11.1, 11.2). Os 4.1/4.2 do ITCMD não terminam em "?" — são partes da resposta 4.
2. **As respostas têm listas numeradas** (IPVA: 14 linhas; ITCMD: 2) que recomeçam em 1 e nunca alcançam a pergunta
   seguinte. Número acima do esperado é `Err` (a numeração pulou); o número da pergunta atual repetido numa linha
   com "?" também — seria o sinal de uma lista que "roubou" a vez da pergunta.
3. **Espaço depois do ponto.** Na tabela de alíquotas do ITCMD, "19.600,00" e "34.600,00" casariam "19." e "34.".
4. **Tabelas são resposta** (calendário de vencimentos do IPVA, alíquotas do ITCMD): as células embrulham o texto em
   `<p>`, então linha com mais de uma célula vira UMA linha, células com ` | `. Linha de uma célula só (as caixas
   "IMPORTANTE") segue como bloco.
5. **O IPVA fecha com `<hr>` + rodapé** da Gerência de IPVA ("O órgão que normatiza… Estamos prontos a lhe prestar
   serviços"): o `<hr>` corta a resposta até a próxima pergunta. O que vem antes da 1ª pergunta também sai (ITCMD:
   a nota da LC 563/2025).
6. **Entidades numéricas** (`&#58;` ~2,6 mil vezes, `&#160;`) e `U+200B` em rajadas: DOM (html5ever) + `clean`, não
   regex + `decode_entities`.
7. **Âncoras parciais.** 16 das 39 perguntas de 1º nível do IPVA têm `<a name="N">`: essas levam `página#N`; as outras
   (e todo o ITCMD) levam a página.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: página sem o campo de conteúdo ou com mais de um; página sem pergunta;
  numeração que pula; número repetido; pergunta sem resposta; par (link, pergunta) repetido; um GET que falhe.
- **Sempre à rede**; o cache em `data/pe/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a
  byte e o snapshot a menos do `coletado_em`.
- `ureq` com o UA `AuliBot` (D-FROTA-UA, D-PEFAQ-5) — o mesmo `crate::UA` dos serviços desde 06/11/2026 (D-PE4).
- Saída: `data/pe/raw/pe-faqs-tree.json` (raiz → um `Faq` por tributo; item com `url` só quando tem âncora) e
  `data/pe/pe-faqs-snapshot.json` (um `FaqRaw` por pergunta, trilha = o tributo), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-pe-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

---

<a id="ce-faqs"></a>

# CE FAQs — Perguntas e respostas do Portal de Serviços da SEFAZ-CE (portalservicos.sefaz.ce.gov.br)

**Discovery e implantação:** 03/11/2026. Estudo, medições e decisões D-CEFAQ-1..10:
[`docs/faqs/ESTUDO-CE-Faqs.md`](faqs/ESTUDO-CE-Faqs.md). Coleção `faqs` do `auli-scraper-ce` (`auli-scraper-ce faqs`, ou `all` =
serviços + FAQs). **2.706 perguntas** na rodada de 03/11, de 93 dos 96 artigos de FAQ (3.179 lidas, 473 cópias).

## Fonte

- **Os artigos de FAQ do catálogo `conteudo-geral`** ("Conteúdo - Geral", `_id 648af6fc64778b7336bf45d3`), o irmão do
  `servico-geral` dos serviços, na mesma API do Sydle ONE (`…/api/1/servicedesk-embedded/_classId/5cd5e83d…/`), com o
  mesmo Bearer anônimo do shell:
  - `POST getChildren` (o corpo dos serviços com `id`/`rootId` = a raiz e `path` = `conteudo-geral`; `pageSize` 10,
    até a página vazia): 43 páginas com itens + a vazia, **428 conteúdos** (`hits` diz 438 — o mesmo índice inflado
    dos serviços);
  - seleção pelo nome, `(?i)d[úu]vidas|pergunta|faq` (D-CEFAQ-2): **96 artigos** (a lista está no fim desta seção);
  - `POST getItem` `{"application":"sefaz-ceara","id":"<_id>"}` por artigo: o artigo inteiro. É o único método de
    leitura liberado ao anônimo — `get`, `getContent`, `getPage`, `getArticle`, `getDocument`, `getById` e `getFaq` dão
    403 `ERROR_USER_UNAUTHORIZED_TO_EXECUTE_METHOD`; `getChildren` com o `_id` do artigo dá `hits: 0` (é folha).
- O campo é o **`contentMarkdown`**. O `content`, ao lado, é um derivado com perda: sem as perguntas e com o
  `handleState(r)"` do atributo no texto.
- Fora (D-CEFAQ-7): `www.sefaz.ce.gov.br/perguntas-frequentes/` (301 → `www.ce.gov.br/sefaz/perguntas-frequentes/`, que
  não responde); as FAQs do **DAE** (`servicos.sefaz.ce.gov.br/internet/dae/…`) e da **NFA**
  (`www2.sefaz.ce.gov.br/nfaweb/perguntasFrequentes.do`) — o handshake TLS 1.2/1.3 não fecha; os PDFs "Perguntas
  Frequentes 7.x" (a FAQ federal da EFD, espelhada); a wiki do Siafe. Os 332 conteúdos do `conteudo-geral` que não
  são FAQ (Pareceres CECON, Comunicados COTRI, Notas Explicativas…) são pendência própria (§18 das pendências).

## As armadilhas

1. **Dois templates.** O de 2026 (85 artigos): pergunta em `<h2>` no `div.heading`, resposta em HTML com entidades
   (48 diferentes, de `&atilde;` a `&clubs;` — decodificadas pelo html5ever). O de 2024 (8 artigos — CTe,
   Geração/Exclusão de Débitos, Localização e Liberação, Alteração EFD, Procedimentos de Escrituração, Restituição de
   Taxas, isenções, Representação fiscal): pergunta na linha `## ` e resposta em **markdown**, onde a quebra de linha é
   estrutura (listas `- C860 …`, itens `a)`, parágrafos — 116 respostas multi-linha em texto puro). No HTML a quebra
   do fonte é espaço; no markdown, quebra.
2. **`>` dentro do atributo.** A tag do template de 2024 é `<sy-collapse ref="(r) => handleState(r)" … trigger-by=…>`:
   a resposta começa depois da **linha** da tag, não no primeiro `>`. A `<sy-collapse>` nunca fecha — a resposta vai
   até o fim do bloco, e o último bloco traz o `<script>` do botão "Expandir todas" (sai inteiro).
3. **A resposta pode ter `<h2>` próprio** ("Quais os canais de atendimento sobre mercadorias em trânsito?", template de
   2024, com `<h2>Unidades de atendimento</h2>` na resposta): a pergunta é procurada só no cabeçalho, antes da linha
   da `<sy-collapse>`.
4. **A mesma pergunta duas vezes no artigo.** O portal sufixa a âncora (`…-2`; 187 âncoras com sufixo), e 59 dessas
   repetições têm **outra resposta**. Com o `url` do artigo, dariam o mesmo `.md` (nome = slug da pergunta + hash de
   url + pergunta) e o `process` recusaria: o `url` é o artigo **com a âncora**, `…/<identifier>+<_id>#section-<slug>`.
5. **Âncora repetida sem sufixo** (1, na Escrituração): `ICMS/IPI` e `ICMS|IPI` dão o mesmo slug, com respostas
   diferentes. As duas entram, com aviso — a pergunta difere, o `.md` também.
6. **Cópias** — entre artigos e dentro do mesmo artigo (o Diferimento repete 5 das suas 17): 473. Comparadas a menos
   de espaços (7 grupos só diferem por um `<br>` no meio da frase); ficam no artigo de menor `_id`. A "Restituição de
   Taxas" inteira está em outro artigo e some da árvore. Os dois pares de artigos de mesmo nome ("Dúvidas sobre a
   Legislação", "Dúvidas sobre ICMS relacionado aos combustíveis") **não** são duplicatas inteiras: cada um fica com
   perguntas próprias.
7. **Artigos de FAQ sem seções** (3, `contentFormat: HTML`): "Bancos Conveniados e PIX" (lista), "Desvinculação de
   débitos" (`-`) e "Reforma Tributária – Perguntas e Respostas pelo Ministério da Fazenda" (link para o gov.br).

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: listagem com `_id` repetido ou acima de 80 páginas; `getItem` com outro
  `_id` ou corpo que não é o envelope; artigo com nº de âncoras `id="section-` ≠ nº de blocos; bloco sem âncora, sem o
  seu `<sy-collapse>` (ou com o gatilho fora da tag), sem pergunta ou sem resposta; mais de 10 artigos sem seções;
  a mesma pergunta na mesma âncora com respostas diferentes; menos de 80 artigos com perguntas ou de 2.400 perguntas;
  qualquer chamada que falhe. Avisos: âncora repetida (1); artigo sem seções (3, com o nome).
- **Sempre à rede**; o cache em `data/ce/raw/cache/faqs/` (chave = URL do método + `#conteudo-geral&page=N` ou
  `#<_id>`) só é lido com `--usecache`, que reproduz a árvore byte a byte e o snapshot a menos do `coletado_em`.
- `ureq`, UA `AuliBot` (os serviços do CE seguem com o UA de navegador, decisão registrada), 400 ms de cortesia;
  1 GET (shell) + 44 POSTs `getChildren` + 96 POSTs `getItem`, ~1 min.
- Saída: `data/ce/raw/ce-faqs-tree.json` (raiz → artigos, na ordem da listagem → perguntas; o nó aponta para o artigo,
  a pergunta para a sua âncora) e `data/ce/ce-faqs-snapshot.json` (um `FaqRaw` por pergunta: `origin` = o nome do
  artigo, íntegro), nessa ordem e atômicos.
- Conferência: uma implementação independente em Python sobre o cache da rodada dá o mesmo snapshot, item a item.
- Atualização: `scripts/tools/update-ce-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

## Os 96 artigos de FAQ (03/11/2026, na ordem da listagem)

Perguntas = as que ficam no acervo depois das cópias.

| # | Artigo | `_id` | Perguntas |
|---|---|---|---|
| 1 | Dúvidas Gerais sobre IPVA | `650360ffd048b208a5468b09` | 7 |
| 2 | Dúvidas acerca da Contribuição sobre Bens e Serviços (CBS) | `66f690ee6e78d03226d13ead` | 6 |
| 3 | Dúvidas acerca do Fundo Nacional de Desenvolvimento Nacional | `66f690f36e78d03226d1819b` | 7 |
| 4 | Dúvidas acerca do Imposto sobre Bens e Serviços (IBS) | `66f690fa6e78d03226d2c565` | 27 |
| 5 | Dúvidas de Acesso e Erros do Sistema | `6a198b2060562f7e9f0d7451` | 8 |
| 6 | Dúvidas em relação a serviços e mercadorias do exterior | `6504811762f08b64cdd5f1bc` | 19 |
| 7 | Dúvidas gerais outros temas decorrentes da Reforma Tributária | `66f691002712ed018a0d0f5c` | 5 |
| 8 | Dúvidas gerais sobre o IPVA 2026 | `658d6441555b84511e3d79d6` | 8 |
| 9 | Dúvidas gerais sobre o SIMBA | `66f1bb8015b7d474f44d7fb7` | 10 |
| 10 | Dúvidas sobre Devolução do ICMS | `670fc29ac24b754fd8f02bca` | 9 |
| 11 | Dúvidas sobre ICMS relacionado aos combustíveis | `6504811a62f08b64cdd63f4b` | 26 |
| 12 | Dúvidas sobre ICMS relacionado aos combustíveis | `67d42a3e03bb4b5b8b3af690` | 31 |
| 13 | Dúvidas sobre ICMS relacionado aos serviços de comunicação | `6504811b62f08b64cdd64cd8` | 29 |
| 14 | Dúvidas sobre ICMS relacionado à energia elétrica | `6504811a62f08b64cdd63edb` | 14 |
| 15 | Dúvidas sobre Liberação de Mercadorias | `6504811a62f08b64cdd63f1b` | 23 |
| 16 | Dúvidas sobre Procedimentos para Emissão e Escrituração de Documentos Fiscais de Contribuintes no Regime Normal de ICMS | `671f9464bee91b2025a12e41` | 21 |
| 17 | Dúvidas sobre Regras de Transição decorrentes da Reforma Tributária | `66f6910525a1cd0148581e23` | 21 |
| 18 | Dúvidas sobre Suspensão e Cassação | `6504811962f08b64cdd62ce8` | 15 |
| 19 | Dúvidas sobre a Legislação | `650360f5d048b208a541c4b4` | 57 |
| 20 | Dúvidas sobre a Legislação | `6504811862f08b64cdd5fbaf` | 12 |
| 21 | Dúvidas sobre a devedor contumaz e suas implicações | `66f1bb7015b7d474f44bf388` | 8 |
| 22 | Dúvidas sobre a não-cumulatividade do ICMS | `6504811762f08b64cdd56aa9` | 8 |
| 23 | Dúvidas sobre a responsabilidade solidária do ICMS | `6504811762f08b64cdd564fd` | 9 |
| 24 | Dúvidas sobre a transferência de crédito do ICMS | `6504811a62f08b64cdd62d2b` | 15 |
| 25 | Dúvidas sobre alterações na Constituição Federal decorrentes da Reforma Tributária | `66f691ac2712ed018a1cdb69` | 9 |
| 26 | Dúvidas sobre alterações no Ato das Disposições Constitucionais Transitórias (ADCT) decorrentes da Reforma Tributária | `66f690e825a1cd0148538852` | 7 |
| 27 | Dúvidas sobre cálculos e valores relacionados ao ICMS | `6504811862f08b64cdd61434` | 42 |
| 28 | Dúvidas sobre diferimento do ICMS | `6504811762f08b64cdd578ba` | 12 |
| 29 | Dúvidas sobre isenções | `6503592f49e79469ba11764a` | 8 |
| 30 | Dúvidas sobre isenções e descontos | `650360efd048b208a53df6f1` | 27 |
| 31 | Dúvidas sobre isenções, descontos e benefícios | `6504811862f08b64cdd5fd69` | 25 |
| 32 | Dúvidas sobre o local da operação e da prestação | `6504811762f08b64cdd5f209` | 19 |
| 33 | Dúvidas sobre os contribuintes do ICMS | `6504811762f08b64cdd5f20b` | 12 |
| 34 | Dúvidas sobre produtos específicos | `6504811862f08b64cdd5f75d` | 15 |
| 35 | Dúvidas sobre reduções da base de cálculo | `6504811762f08b64cdd57367` | 9 |
| 36 | Dúvidas sobre representação fiscal para fins penais em Ilícitos Penais Cometidos por Meio de Fraudes Fiscais e suas implicações para o contribuinte | `66f1bb55542b7404da08e65f` | 3 |
| 37 | Dúvidas sobre transporte de mercadorias e passageiros | `6504811862f08b64cdd5fd4c` | 25 |
| 38 | Perguntas e Respostas Frequentes | `6638d071ccb4702dbe021ca7` | 27 |
| 39 | Principais Dúvidas Sobre BPe - Bilhete de Passagem Eletronico | `64da50f7170f5a26dc5ea02a` | 20 |
| 40 | Principais Dúvidas Sobre Pagamento de IPVA | `64da50f6170f5a26dc5e9135` | 15 |
| 41 | Principais Dúvidas sobre Acompanhamento Processual | `64da5102170f5a26dc5efb8f` | 6 |
| 42 | Principais Dúvidas sobre Alteração e Atualização EFD | `64da510a170f5a26dc5f3761` | 75 |
| 43 | Principais Dúvidas sobre Alteração e atualização Cadastral | `64da50f7170f5a26dc5e9e84` | 15 |
| 44 | Principais Dúvidas sobre Aproveitamento e Compensação de Crédito/Débito | `64da5103170f5a26dc5f0776` | 28 |
| 45 | Principais Dúvidas sobre Autorregularização | `64de7ebdd29b0c14e1a7136e` | 14 |
| 46 | Principais Dúvidas sobre Bancos Conveniados e PIX | `6501e95d3c373727041947fe` | sem seções |
| 47 | Principais Dúvidas sobre CTe - Conhecimento de Transporte Eletrônico | `64da50f7170f5a26dc5e9ea5` | 46 |
| 48 | Principais Dúvidas sobre Cadastro de Empresa | `64da50f7170f5a26dc5e9e65` | 44 |
| 49 | Principais Dúvidas sobre Compensação, Restituição e Ressarcimento | `64da5104170f5a26dc5f152a` | 12 |
| 50 | Principais Dúvidas sobre Consulta | `64da50f8170f5a26dc5eb6f7` | 45 |
| 51 | Principais Dúvidas sobre Consultas Processuais | `64da5106170f5a26dc5f23a3` | 29 |
| 52 | Principais Dúvidas sobre Consultas de operações e prestações registradas no SITRAM | `64da5106170f5a26dc5f23c7` | 64 |
| 53 | Principais Dúvidas sobre Contribuinte de Outra UF | `64da50ea170f5a26dc5e655a` | 2 |
| 54 | Principais Dúvidas sobre Credenciamento de Empresa | `64da5103170f5a26dc5f091a` | 2 |
| 55 | Principais Dúvidas sobre Desvinculação de débitos | `64da5026170f5a26dc5c717e` | sem seções |
| 56 | Principais Dúvidas sobre Editais | `64da50ec170f5a26dc5e6e4c` | 4 |
| 57 | Principais Dúvidas sobre Envio, Incorporação e Retificação de EFD | `64da5109170f5a26dc5f3282` | 53 |
| 58 | Principais Dúvidas sobre Exclusão/Desenquadramento do SIMEI/Simples Nacional | `64de7861d29b0c14e16135d6` | 20 |
| 59 | Principais Dúvidas sobre Exoneração, Correção ou Impugnação de Débitos | `64da50fc170f5a26dc5ed956` | 1 |
| 60 | Principais Dúvidas sobre Geração/Exclusão de Débitos | `64da5107170f5a26dc5f289f` | 3 |
| 61 | Principais Dúvidas sobre Informação Geral e Legislação | `64da5100170f5a26dc5eefa5` | 91 |
| 62 | Principais Dúvidas sobre Isenção e Dispensa de ICMS | `64da5102170f5a26dc5efc82` | 22 |
| 63 | Principais Dúvidas sobre Isenção, Dispensa, Não-incidência e Anistia de IPVA | `64da50ec170f5a26dc5e6e13` | 9 |
| 64 | Principais Dúvidas sobre Livros e Documentos Fiscais | `64da50ff170f5a26dc5ee817` | 38 |
| 65 | Principais Dúvidas sobre Localização e Liberação de mercadoria | `64da5107170f5a26dc5f2e1c` | 21 |
| 66 | Principais Dúvidas sobre MDFe - Manifesto Eletrônico de Cargas | `64da50f6170f5a26dc5e914e` | 17 |
| 67 | Principais Dúvidas sobre MFe - Módulo Fiscal Eletrônico/CFe - Cupom Fiscal Eletrônico | `64da50f8170f5a26dc5eb79d` | 56 |
| 68 | Principais Dúvidas sobre NF3e - Nota Fiscal de Energia Elétrica Eletrônica | `65034342bbf1401cc0760cea` | 22 |
| 69 | Principais Dúvidas sobre NFAe - Nota Fiscal Avulsa Eletrônica | `64da50f6170f5a26dc5e913d` | 22 |
| 70 | Principais Dúvidas sobre NFCe - Nota Fiscal de Consumidor Eletrônica | `64da50f7170f5a26dc5e9b08` | 26 |
| 71 | Principais Dúvidas sobre NFe - Nota Fiscal Eletrônica | `64da5102170f5a26dc5efa67` | 138 |
| 72 | Principais Dúvidas sobre Obrigatoriedade/Dispensa de Registro | `64da5109170f5a26dc5f34f4` | 195 |
| 73 | Principais Dúvidas sobre Opção ao Regime | `64de7848d29b0c14e15dfb68` | 16 |
| 74 | Principais Dúvidas sobre Pagamento e Parcelamento | `64de7855d29b0c14e161008a` | 17 |
| 75 | Principais Dúvidas sobre Pagamento e Parcelamento de Taxas | `6501c806a8327f2a095fb583` | 24 |
| 76 | Principais Dúvidas sobre Pagamento, Parcelamento e Autorregularização do ICMS | `64da5103170f5a26dc5f08aa` | 58 |
| 77 | Principais Dúvidas sobre Procedimentos de Escrituração | `64da510a170f5a26dc5f377d` | 252 |
| 78 | Principais Dúvidas sobre Regimes Especiais de Tributação e Recolhimento | `64da5107170f5a26dc5f2908` | 20 |
| 79 | Principais Dúvidas sobre Restituição de Taxas | `6501c993a8327f2a09a51c14` | 0 (só cópias) |
| 80 | Principais Dúvidas sobre Restituição e Ressarcimento | `64da50ea170f5a26dc5e655c` | 2 |
| 81 | Principais Dúvidas sobre Substituição Tributária | `64da50ee170f5a26dc5e75b7` | 27 |
| 82 | Principais Dúvidas sobre Tributação e Alíquotas de Produtos | `64da5104170f5a26dc5f1727` | 302 |
| 83 | Principais Dúvidas sobre [FECOP] Fundo Estadual de Combate à Pobreza | `64da50fe170f5a26dc5edf02` | 4 |
| 84 | Principais Dúvidas sobre a Descontinuação do MFe - Módulo Fiscal Eletrônico | `680f5d580b24775f91469fbe` | 13 |
| 85 | Principais Dúvidas sobre a utilização de Sistemas de ICMS | `64da5104170f5a26dc5f1688` | 46 |
| 86 | Principais Dúvidas sobre o Centro de Memória | `64da50fe170f5a26dc5edfa4` | 7 |
| 87 | Principais Dúvidas sobre o Programa Empreendedor Legal ? Moda Ceará | `66b5148c46c6e1738b274a26` | 4 |
| 88 | Principais Dúvidas sobre o Simples Nacional | `64de7ea9d29b0c14e1a6c200` | 47 |
| 89 | Principais dúvidas do Menu: Manifestação do Destinatário | `6a2830ec26fd8047bca34a14` | 2 |
| 90 | Principais dúvidas sobre DIMP - Declaração de Informações de Meios de Pagamentos | `692079c24745cf1198617e25` | 14 |
| 91 | Principais dúvidas sobre SITRAM e Ambiente Seguro | `64da5105170f5a26dc5f20b6` | 32 |
| 92 | Principais dúvidas sobre a emissão de DAE de pagamento de ITCD01 | `68f255822bfc484943cac302` | 12 |
| 93 | Principais dúvidas sobre o Atendimento por agendamento | `680fda2fc5e9af5e784df4cd` | 15 |
| 94 | Principais dúvidas sobre o Menu: Downloads | `6a28349cc78eb856cb55c60e` | 1 |
| 95 | Reforma Tributária – Perguntas e Respostas pelo Ministério da Fazenda | `66faa50d1cbb061624cd362e` | sem seções |
| 96 | Principais Dúvidas sobre Ouvidoria e Corregedoria | `64da50ee170f5a26dc5e7586` | 1 |

---

<a id="rn-faqs"></a>

# RN FAQs — FAQ do programa Nota Potiguar (np.sefaz.rn.gov.br/portal)

**Discovery e implantação:** 06/11/2026. Estudo, medições e decisões D-RNFAQ-1..7:
[`docs/faqs/ESTUDO-RN-Faqs.md`](faqs/ESTUDO-RN-Faqs.md). Coleção `faqs` do `auli-scraper-rn` (`auli-scraper-rn faqs`, ou `all`
= serviços + FAQs). **23 perguntas** na rodada de 06/11.

## Fonte

O site da SEFAZ-RN (WordPress, `#rn`) não tem FAQ tributária: nenhum tipo de conteúdo de FAQ no `wp-json`, a Loteria
Estadual (29 perguntas) fora do escopo, e as "FAQs" de IPVA e ITCD são PDFs. A FAQ está no **Nota Potiguar**, o
programa de cidadania fiscal: `np.sefaz.rn.gov.br` → `/portal`, AngularJS sobre IIS/ASP.NET, sem `robots.txt` (404).
O HTML das telas vem escrito no próprio bundle — `js/templates.js` (~1 MB, nome fixo), um módulo por tela que chama
`$templateCache.put("<tela>", "…" + "…" + …)`. A da coleta é `components/oaplicativo/views/faq.html` (rota
`#/o-aplicativo/faq`): `<h3>` por pergunta e a resposta nos `<p>`/`<ul>` até o próximo `<h3>`. **1 GET**.

## As armadilhas

1. **Duas telas de FAQ.** "O Aplicativo" (23) e "Comunicação" (`components/comunicacao/views/faq.html`, rota
   `#/comunicacao/faq`, 22): as 22 também estão na primeira, 10 com a mesma resposta e 12 em redação mais curta. A
   coleta lê "O Aplicativo" (tem o desconto no IPVA e as respostas atualizadas) e usa a outra só como conferência:
   pergunta dela que falte na v1 é aviso no log.
2. **O HTML é JavaScript.** O argumento do `put` é uma concatenação de literais de string com escapes (`\"`, `\n`,
   `\uXXXX`); o scraper os lê um a um (literal, `+`, literal… até `)`), sem `eval` e sem regex sobre o JS inteiro.
   Literal sem fim ou um token que não seja `+`/`)` é `Err`.
3. **Sem âncora por pergunta.** O app usa `hashPrefix("")` e a rota é da tela: as 23 têm o mesmo link,
   `https://np.sefaz.rn.gov.br/portal/#/o-aplicativo/faq`, e a pergunta é a identidade do `.md` (repetida é `Err`).
4. **PDF ao lado.** A tela linka `downloads/manuais/faq-np.pdf` ("Perguntas e Respostas — NOVO!", 4,9 MB, de
   20/07/2023); PDF fica fora (D-RNFAQ-3).

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: o GET que falhe; o `templates.js` sem a tela; literal quebrado; `<h3>`
  vazio; tela sem pergunta; pergunta sem resposta; menos de 15 perguntas (piso); pergunta repetida. Aviso: pergunta só
  na tela de conferência, ou a de conferência ilegível.
- **Sempre à rede**; o cache em `data/rn/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a
  byte e o snapshot a menos do `coletado_em`.
- `ureq` com o UA AuliBot do crate (`crate::UA`, o mesmo dos serviços), 1 GET, segundos.
- Saída: `data/rn/raw/rn-faqs-tree.json` (raiz `Menu` → um `Faq` "Nota Potiguar" com as 23, itens sem `url`) e
  `data/rn/rn-faqs-snapshot.json` (um `FaqRaw` por pergunta, trilha "Nota Potiguar"), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-rn-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).


---

<a id="es-faqs"></a>

# ES FAQs — portal Receita Orienta (s1-internet.sefaz.es.gov.br/ReceitaOrienta)

**Discovery e implantação:** 07/11/2026. Estudo, medições e decisões D-ESFAQ-1..8:
[`docs/faqs/ESTUDO-ES-Faqs.md`](faqs/ESTUDO-ES-Faqs.md). Coleção `faqs` do `auli-scraper-es` (`auli-scraper-es faqs`, ou `all` =
serviços + FAQs). **1.003 perguntas** na rodada de 07/11 (ICMS 874, Nota Premiada Capixaba 42, IPVA 35, ITCMD 32,
Reforma Tributária 18, Agendar Atendimento 2), de 46 assuntos em 6 categorias.

## Fonte

O Receita Orienta é um portal à parte (ASP.NET/IIS), não o `portal.es.gov.br` dos serviços; o site institucional
(`sefaz.es.gov.br`) só aponta para ele ("Perguntas Frequentes" → `s1-internet…/faleconosco` → `/ReceitaOrienta`).
Sem `robots.txt` (404). HTML servido pronto, sem token nem JavaScript para o conteúdo. A navegação é a fonte
(D-ESFAQ-1): a barra de menu de qualquer página de categoria lista as 6 categorias; a semente é a categoria ICMS
(`/categoria/61`, D-ESFAQ-7), porque a home tem 17,8 MB de imagens em base64. Cada categoria lista os assuntos
(`href=Assunto/{id}/{Categoria}/{catId}`, relativo); cada assunto é uma página com o acordeão inteiro. 52 GETs
(6 categorias + 46 assuntos, ~3,7 MB) com 1 s entre eles.

## As armadilhas

1. **A busca não é fonte.** A `BuscaV2` devolve um JSON embutido (`var modelo = {…}`) com 1.176 perguntas — 173 a mais
   que a navegação: 155 de 12 assuntos despublicados (a página do assunto responde "Erro: Você não deveria estar
   aqui.") e 18 de 4 subassuntos que o portal não exibe; e traz o `nomeLogin` de quem cadastrou. Não é usada.
2. **Três tipos de cabeçalho no acordeão.** `heading{ID}_faq` = pergunta direto no assunto; `heading{SID}_sa` =
   subassunto; `heading{ID}_saf` = pergunta do subassunto, dentro do `collapse{SID}_sa`. O subassunto da pergunta sai
   do ancestral `collapse{SID}_sa`, não da ordem do documento.
3. **Títulos repetidos na mesma página**, em subassuntos diferentes (10 hoje: "a) Quem pode requerer a isenção?" em
   PcD e em taxistas). O link leva a âncora da pergunta (`#heading{ID}_…`), e o nome do `.md` sai de link + pergunta:
   não colidem.
4. **O anexo fica fora do corpo**, num `.card-footer` com `href='/ReceitaOrienta/Categoria/DownloadAnexo/{id}'`
   (relativo, aspas simples): vira a linha final `Anexo: <url absoluta>` da resposta. 31 anexos (`.doc`/PDF), não
   baixados. Uma resposta depende dele ("Em anexo está o laudo para preenchimento").
5. **O nome da categoria no menu** traz o separador `<p> |</p>` dentro do link: o nome é só o texto direto do `<a>`.
6. **A categoria colapsa** na trilha e na árvore quando tem um assunto só, de mesmo nome (IPVA, ITCMD, Nota Premiada
   Capixaba, Reforma Tributária, Agendar Atendimento — D-ESFAQ-3).

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: o GET que falhe; menu sem categoria; categoria sem assunto; página
  "Você não deveria estar aqui"; página sem `#accordion` ou sem pergunta; cabeçalho sem título; pergunta de
  subassunto fora de um `collapse…_sa` ou num subassunto sem cabeçalho; pergunta sem `collapse` ou sem
  `.user-content`; resposta vazia; subassunto sem pergunta; id de pergunta repetido; menos de 900 perguntas (piso).
- **Sempre à rede**; o cache em `data/es/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a
  byte e o snapshot a menos do `coletado_em`.
- `ureq`/rustls (TLS 1.2, GCM, cadeia completa com o Sectigo OV R36) com o UA AuliBot (`crate::UA`, D-ESFAQ-8).
- Resposta pelo conversor do kit (`kit::html::html_para_texto`; link → `texto "url"`, bloco e `<hr>` → linha,
  entidades no fim); "Atualizado em" fica (645 respostas).
- Saída: `data/es/raw/es-faqs-tree.json` (raiz → categoria → assunto → subassunto; item com o link da pergunta) e
  `data/es/es-faqs-snapshot.json` (um `FaqRaw` por pergunta), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-es-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

---

<a id="pb-faqs"></a>

# PB FAQs — páginas de informação do portal institucional (www.sefaz.pb.gov.br/info/…)

**Discovery e implantação:** 07/11/2026. Estudo, medições e decisões D-PBFAQ-1..8:
[`docs/faqs/ESTUDO-PB-Faqs.md`](faqs/ESTUDO-PB-Faqs.md). Coleção `faqs` do `auli-scraper-pb` (`auli-scraper-pb faqs`, ou `all` =
serviços + FAQs). **200 perguntas** na rodada de 07/11, de 9 páginas.

## Fonte

O portal institucional (Joomla) não tem FAQ central: as perguntas estão em páginas de informação, uma lista curada de
9 (a 10ª, DeSTDA, ficou fora — a PB deixou de aceitar a declaração desde a competência de janeiro de 2026, D-PBFAQ-1).
`robots.txt` padrão do Joomla (só as pastas do sistema). Corpo em `div.item-page div.content-text`; as abas são do
plugin Tabs da Regular Labs (`.tab-pane` com `.nn_tabs-title`), todas no HTML. 9 GETs (~1,3 MB) com 1 s.

## As armadilhas

1. **Cada página marca a pergunta de um jeito** (`<h4>`, `<strong>`, `<b>`, `<li><strong>`; "1.", "1 -", "P1.", sem
   número), e muitas vezes no mesmo `<p>` da resposta, separada por `<br>`. A seção vira **linhas** (bloco e `<br>`
   quebram), e pergunta é a linha cujo texto com letras está todo em destaque e termina em "?".
2. **Subtítulos em negrito dentro das respostas** ("Sim. Mas o que fazer?" no REDESIM): quando a maioria das perguntas
   da seção é numerada, só as numeradas contam.
3. **Negrito partido pelo editor** (`1<strong>3 - Como…?</strong>` na ST) e **aspas depois do "?"** (DeSTDA): trecho sem
   letra fora do negrito não desfaz o destaque; o "?" é conferido sem aspas e espaços finais.
4. **E-mail protegido do Joomla** (36 nas páginas): `<span id="cloak…">Este endereço de email está sendo protegido de
   spambots…</span><script>…</script>`. A coleta monta o `addy_text…` do script e põe o texto visível (num deles o
   `mailto` do portal tem erro de digitação, e o texto está certo).
5. **Link aberto até a linha seguinte** (`<a href="mailto:…">` sem fechar antes do endereço): o percurso fecha o link na
   quebra.
6. **Tabela de anexos** do `com_attachments` dentro do corpo (SPED): fica fora.
7. **Grupos da ST** ("COMÉRCIO EXTERIOR - PERGUNTAS FREQUENTES"…): viram trilha, sem o sufixo, e saem da resposta anterior.
8. **Índice antes das perguntas** (Simples): só o número está em negrito, então não é pergunta; o que vem antes da 1ª
   pergunta sai.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: o GET que falhe; página sem corpo; aba da FAQ que sumiu; página sem pergunta;
  pergunta sem resposta; par (link, pergunta) repetido; e-mail protegido que sobrou no texto; menos de 180 perguntas
  (piso). Aviso: numeração que pula ou repete (a MDF-e não tem a 6).
- **Sempre à rede**; o cache em `data/pb/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a
  byte e o snapshot a menos do `coletado_em`.
- `ureq`/rustls (TLS 1.2, GCM, cadeia completa) com o UA AuliBot (`crate::UA`, D-PBFAQ-8).
- Pergunta = o texto puro da linha (sem URL); resposta pelo conversor do kit (`kit::html::html_para_texto`), sem o
  prefixo "R –"/"R."/"R:" (42).
- Saída: `data/pb/raw/pb-faqs-tree.json` (raiz → página → aba-assunto ou grupo) e `data/pb/pb-faqs-snapshot.json` (um
  `FaqRaw` por pergunta; trilha `Página | Aba` no Cadastro e na Cobrança, `Página [| Grupo]` nas outras; link com
  `#<id da aba>` quando a FAQ está numa aba), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-pb-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).
- **07/11/2026 — a segmentação foi para o kit** (`kit::linhas`, D-PAFAQ-3), com a regra da continuação da numeração:
  a linha em negrito que continua a sequência abre pergunta mesmo sem "?". Recuperou a 3 de Combustíveis da ST ("3 -
  Considerando uma operação de Venda de Etanol Hidratado…", que estava na resposta da 2): **201 perguntas**.

---

<a id="pa-faqs"></a>

# PA FAQs — perguntas e respostas do site antigo da SEFA (antigo.sefa.pa.gov.br)

**Discovery e implantação:** 07/11/2026. Estudo, medições e decisões D-PAFAQ-1..6:
[`docs/faqs/ESTUDO-PA-Faqs.md`](faqs/ESTUDO-PA-Faqs.md). Coleção `faqs` do `auli-scraper-pa` (`auli-scraper-pa faqs`, ou `all` =
serviços + FAQs). **154 perguntas** na rodada de 07/11, de 11 páginas.

## Fonte

O site novo (`www.sefa.pa.gov.br`, Angular + WordPress headless) não tem FAQ; o menu "Orientações" dele aponta para o
site antigo, que continua no ar em `antigo.sefa.pa.gov.br` (Joomla). Lá, o "Perguntas e Respostas" do Manual de
Atendimento é um índice de 30 links (13 PDFs, 4 de outros órgãos, 5 sem link, 1 subsite fora do ar, 7 artigos); a busca
do Joomla acha mais páginas. Lista curada de 11 (D-PAFAQ-1, opção A), pelo link do título de cada artigo (o
canônico). `robots.txt` padrão Joomla com `/arquivos/` e `/legislacao/` fechados; as páginas usadas estão abertas.
TLS 1.3, cadeia completa. 11 GETs (~1 MB) com 1 s.

## As armadilhas

1. **A pergunta é um trecho em negrito no meio do texto**, como na PB: segmentação do kit (`kit::linhas`).
2. **Três páginas não usam negrito** (PIX, Imunidades e Isenções, Parcelamento "1.1 -"): numa seção sem nenhuma pergunta
   em negrito, valem as linhas numeradas que terminam em "?".
3. **Pergunta em negrito que não termina em "?"** ("8. A CONSULTA … PODE SER FEITA … DE DUAS FORMAS DISTINTAS." na
   Denegação; "2- Qualquer valor deve ser retificado? Mesmo que a diferença seja de centavos." no Cruzamento EFD x NF-e):
   numa seção numerada, a linha em negrito que continua a sequência abre pergunta.
4. **A Alíquota Modal 19% existe em dois artigos idênticos** (20715 e 20716); fica o 20716, o do índice — que o índice
   linka por uma URL de edição (`/orientacoes?layout=edit&id=20716`).
5. **Respostas longas e listas que a página corta:** a 25 da DIEF 2016 é a tabela de mensagens de validação (33.522
   caracteres; só os primeiros 6.000 entram no vetor); a 3 da Alíquota termina em ":" sem a lista — é da página.

## Guardas e transporte

- `Err` antes de gravar qualquer arquivo: o GET que falhe; página sem o artigo (`div.w3-card-12.internas`); página sem
  pergunta; pergunta sem resposta; par (link, pergunta) repetido; e-mail protegido que sobrou no texto; menos de 135
  perguntas (piso). Aviso: numeração que pula ou repete (o Parcelamento numera "1.1, 1.2…").
- **Sempre à rede**; o cache em `data/pa/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a
  byte e o snapshot a menos do `coletado_em`.
- `ureq`/rustls com o UA AuliBot (`crate::UA`, D-PAFAQ-5). Resposta pelo conversor do kit, sem o prefixo "R –".
- Saída: `data/pa/raw/pa-faqs-tree.json` (raiz = o índice → um nó por página) e `data/pa/pa-faqs-snapshot.json` (um
  `FaqRaw` por pergunta; trilha = a página; link = a página), nessa ordem e atômicos.
- Atualização: `scripts/tools/update-pa-faqs.sh` (apaga o cache antes; guarda de encolhimento contra o `.anterior`).

---

<a id="pa-servicos-pis"></a>

# PA serviços — o catálogo `pis` do WordPress do site novo (site-sefa-wordpress.sefa.pa.gov.br)

**Discovery e implantação:** 07/11/2026. Estudo, medições e decisões D-PASERV-1..4:
[`docs/ESTUDO-PA-Servicos-pis.md`](ESTUDO-PA-Servicos-pis.md). Coleção `servicos` do `auli-scraper-pa`. **130 serviços**
na rodada de 07/11: 127 do `pis` e 3 do paradigital. Substitui os 34 do paradigital ([#pa](#pa)).

## Fonte

O site novo (`www.sefa.pa.gov.br`, Angular) lê o tipo `pis` do WordPress headless: `GET /wp-json/wp/v2/pis` (anônimo,
154 páginas em 2 de 100) e `/pis-categories` (19 temas). Cada página tem `content`, até 8 blocos ACF
(`tituloN`/`descricaoN`) e o `service_link`; o link público é `/internal/services/<id>`, com cada dígito do id trocado
por uma letra. Os 3 serviços que o `pis` não tem ("Dispensa de pagamento IPVA", "Pedido de Ressarcimento do IPVA",
"Registro de veículo novo") vêm do paradigital (`GET /servico/{1034,1115,1116}`), com o conteúdo e o link de lá.

## As armadilhas

1. **15 páginas são índice de tema**, não serviço: o site as lista no bundle, e o scraper copia a lista. "CADIN" e
   "Consulta Protocolo" têm nome de tema mas são serviços.
2. **12 serviços estão publicados duas vezes**, um post por tema, às vezes com textos que divergem: viram um serviço,
   com o texto do post alterado por último e os temas dos dois. A chave é o título só com letras e números.
3. **"Home" não é tema** (é o destaque da página inicial); serviço sem tema vai para "Geral".
4. **Os blocos ACF vêm em HTML formatado ou em texto puro**: a quebra do fonte só conta no campo sem tag de bloco.
5. **Sem público-alvo**: público único "Serviços" (slug `servicos-gerais`); as abas Cidadão/Empresa/Estado do paradigital
   saíram.

## Guardas e transporte

- `Err` antes de gravar: os temas ou a soma das páginas diferentes do `X-WP-Total` (lido do corpo, com `_envelope`);
  página-índice da lista ausente do catálogo; tema fora de `pis-categories`; descrição vazia; menos de 110 serviços do
  `pis`.
- **Sempre à rede**; o cache em `data/pa/raw/cache/servicos/` só é lido com `--usecache` (reproduz o snapshot a menos do
  `coletado_em`) e só é gravado depois das guardas.
- `ureq`/rustls com o UA AuliBot (`crate::UA`), 1,1 s entre os GETs, 6 GETs por rodada.
- Atualização: `scripts/tools/atualizar-servicos.sh pa`.

---

<a id="ro-faqs"></a>

# RO FAQs — as seções-pergunta das fichas da Agência Virtual (agenciavirtual.sefin.ro.gov.br)

**Discovery e implantação:** 07/11/2026, num estudo conjunto com o PI (os dois são Sydle ONE conecta-360). Estudo,
medições e decisões D-SYDFAQ-1..8: [`docs/faqs/ESTUDO-RO-PI-Faqs.md`](faqs/ESTUDO-RO-PI-Faqs.md). Coleção `faqs` do
`auli-scraper-ro` (`auli-scraper-ro faqs`, ou `all`). **211 perguntas de 46 fichas** na rodada de 07/11.

## Fonte

O RO não tem página de FAQ: a rota `/perguntas-frequentes/` é a casca da SPA, o índice A-Z (`faq.sefin.ro.gov.br`) é uma
lista de links e o `www.sefin.ro.gov.br` não tem FAQ. As perguntas estão nas fichas de serviço: depois das 6 seções do
modelo (O que é?, Legislação, Etapas e prazos, Onde e como solicitar, Documentação, Taxa), 57 fichas trazem seções cujo
título é uma pergunta, no mesmo molde das FAQs do CE (`section-wrapper`, `#section-<slug>`). Um `_search` (GET, o token
anônimo do HTML inicial) traz os 224 artigos inteiros e os catálogos. 2 GETs.

## As armadilhas

1. **A pergunta é uma seção da ficha**: título terminado em "?", fora o "O que é?" da ficha. O parser de seções é o do
   CE, que foi para o kit (`kit::sydle`, D-SYDFAQ-6).
2. **Duas seções agrupam perguntas** ("DFe-Download – Perguntas e respostas", 10 em `<h3>` — `kit::linhas`; "Perguntas
   e Respostas" da Substituição Tributária, 10 com os rótulos "Pergunta:"/"Resposta:" — regra própria). As "Perguntas e
   Respostas" da Ouvidoria não têm pergunta.
3. **Fichas irmãs repetem perguntas**: 21 cópias saem (espaços não contam), ficando na ficha de menor `_id`. A mesma
   pergunta com outra resposta ("Quando o benefício pode ser utilizado?": 2 anos no taxista, 4 na PcD) fica nas duas.
4. **O `_search` tem 21 MB** (as imagens dos artigos vêm em base64): o `ureq` para em 10 MB, e o `GetOpts` do kit ganhou
   o `limite_bytes`.
5. **Um artigo em HTML tem blocos sem título** (a UPF): só os artigos em MARKDOWN são lidos, como no CE.
6. O link usa o catálogo do artigo (`catalogo-servicos+…`, `catalogo-conteudos+…`), lido no mesmo `_search`.

## Guardas e transporte

- `Err` antes de gravar: o `_search` trouxe menos do que achou (ou bateu no teto de 500); o molde das seções mudou;
  pergunta ou rótulo sem resposta; ficha fora de um catálogo conhecido; par (url, pergunta) repetido; menos de 180.
- **Sempre à rede**; o cache em `data/ro/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a byte e
  o snapshot a menos do `coletado_em`.
- UA AuliBot (`ro::USER_AGENT`), 1 s entre os GETs, `ureq`/rustls.
- Atualização: `scripts/tools/update-ro-faqs.sh`.

---

<a id="pi-faqs"></a>

# PI FAQs — as páginas de Documentos Eletrônicos e o PDF da FAQ da EFD (portal.sefaz.pi.gov.br)

**Discovery e implantação:** 07/11/2026, no estudo conjunto com o RO ([`docs/faqs/ESTUDO-RO-PI-Faqs.md`](faqs/ESTUDO-RO-PI-Faqs.md),
D-SYDFAQ-1..8). Coleção `faqs` do `auli-scraper-pi` (`auli-scraper-pi faqs`, ou `all`). **134 perguntas** na rodada de
07/11: 99 de 8 páginas e 35 do PDF.

## Fonte

A árvore de temas "Informações sobre a legislação tributária | Perguntas Frequentes" do portal (Sydle ONE) existe, mas
está vazia, como toda a taxonomia "Temas e categorias" criada em 03/2026. A FAQ está na seção "Perguntas Frequentes" das
**8 páginas de Documentos Eletrônicos** (NF-e, NFC-e, EFD, MDF-e, CT-e, DeSTDA, NFF, BP-e — os artigos ligados à pasta
`69d6979d…`; `linkedParents` é `nested`) e no **PDF "Perguntas Frequentes EFD ICMS IPI"** (versão 1.0, nov/2021) da pasta
"Legislação e Documentos EFD → 4. Perguntas Frequentes" do repositório de documentos, que o método `obterPastaComItens`
lista a um GET anônimo (o endereço antigo do PDF redireciona para a SPA). 5 GETs.

## As armadilhas

1. **A pergunta é a linha em negrito terminada em "?"** (`kit::linhas`). No CT-e ela é um link para o `portal-h` (o
   ambiente de homologação), sem negrito; na DeSTDA, um `<h4>` do Elementor com o mesmo link. O link vira destaque.
2. **O texto-modelo "Título da sanfona" do Elementor** sobrou em duas perguntas ("Título da sanfoO que é a inutilização
   de número do CT-e?na", "A declaração pode ser retificada?Título da sanfona") e sai.
3. **O PDF é o 1º da frota.** O texto sai do `pdftotext -layout` (poppler, como processo); o cache guarda o texto, e o
   `--usecache` não precisa do poppler. O parágrafo começa recuado e continua na margem; o rodapé de cada página sai.
4. **O sumário do PDF tem pontilhado de um ponto só** em três entradas ("fazer? . 5", "(bloco H)?.. 7"): sem tratá-lo,
   uma entrada engole a seguinte. A guarda é a numeração contínua do sumário.
5. **Três perguntas começam no topo da página** (1.5.2, 2.7, 4.9) — logo depois do `\f`; o link leva `#page=N`.
6. **O PDF é de 2021**: duas respostas citam o RICMS antigo (Decreto 13.500/2008); a trilha leva a data da capa
   ("Perguntas Frequentes EFD ICMS IPI – Versão 1.0 (Novembro de 2021) | Capítulo").

## Guardas e transporte

- `Err` antes de gravar: o `_search` trouxe menos do que achou; página sem a seção "Perguntas Frequentes" (ou com
  duas), sem pergunta, ou pergunta sem resposta; resto do editor no texto; a pasta com outro número de PDFs que um
  (versão nova: rever o escopo); capa sem data; sumário que pula um número; entrada do sumário fora do corpo; par (url,
  pergunta) repetido; menos de 90 nas páginas ou 30 no PDF. **Aviso**: artigo nas 10 pastas de FAQ hoje vazias.
- **Sempre à rede**; o cache em `data/pi/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a byte e
  o snapshot a menos do `coletado_em`.
- UA AuliBot (`crate::UA`; os serviços do PI seguem com o UA de navegador, pendência §11 — o AuliBot passa no portal),
  1 s entre os GETs, `ureq`/rustls.
- Atualização: `scripts/tools/update-pi-faqs.sh` (confere o `pdftotext` antes).

---

<a id="ac-faqs"></a>

# AC FAQs — a aba de perguntas do post "Isenção de ICMS para PCD" (sefaz.ac.gov.br)

**Discovery e implantação:** 07/11/2026. Estudo e decisões D-ACFAQ-1..2: [`docs/faqs/ESTUDO-AC-Faqs.md`](faqs/ESTUDO-AC-Faqs.md).
Coleção `faqs` do `auli-scraper-ac` (`auli-scraper-ac faqs`, ou `all`). **17 perguntas** na rodada de 07/11.

## Fonte

A SEFAZ-AC não tem FAQ própria: no WordPress do site (busca da API e as 30 páginas) e nos sistemas que a home linka
(Nota Premiada Acreana — Angular + Strapi, 10 telas —, DEC, sefazonline, autorregularização, SINF, Escola Fazendária),
nenhuma página de perguntas. A única são as 17 da aba "PERGUNTAS FREQUENTES" do post 9727, "Isenção de ICMS para PCD",
que também é uma ficha da Carta de Serviços: o texto está no acervo de serviços inteiro, e aqui cada pergunta vira um
documento (D-ACFAQ-1, opção A). 1 GET.

## As armadilhas

1. **O post é um acordeão do Elementor** (4 abas; a de perguntas é a última): só a aba "PERGUNTAS FREQUENTES" é lida —
   segmentado inteiro, a última resposta levaria as abas seguintes.
2. **Uma pergunta vem partida por `<br>` entre dois negritos** ("…mas não</strong><br /><strong>utilizei, posso
   solicitar novamente?"): os dois negritos viram um antes da segmentação, sem mexer no `kit::linhas`.
3. **TLS**: o leaf é do Sectigo R36 e o servidor não manda o intermediário certo — o mesmo agente dos serviços, com o R36
   como âncora.

## Guardas e transporte

- `Err` antes de gravar: nenhuma ou mais de uma aba de perguntas; aba sem pergunta; pergunta sem resposta; pergunta
  repetida; menos de 15.
- **Sempre à rede**; o cache em `data/ac/raw/cache/faqs/` só é lido com `--usecache`, que reproduz a árvore byte a byte e
  o snapshot a menos do `coletado_em`.
- UA AuliBot (o do `ac.rs`), `ureq`/rustls com o R36.
- Atualização: `scripts/tools/update-ac-faqs.sh`.

---

<a id="ba-faqs"></a>

# BA FAQs — o "Perguntas e Respostas" do Plantão Fiscal (portal.sefaz.ba.gov.br) e três páginas do site novo

**Discovery e implantação:** 07/11/2026. Estudo e decisões D-BAFAQ-1..5: [`docs/faqs/ESTUDO-BA-Faqs.md`](faqs/ESTUDO-BA-Faqs.md).
Coleção `faqs` do `auli-scraper-ba` (`auli-scraper-ba faqs`, ou `all`). **830 perguntas** na rodada de 07/11.

## Fonte

As páginas de ICMS, IPVA, ITD e Taxas do site novo (`www.sefaz.ba.gov.br`, WordPress) linkam o "Perguntas e Respostas"
do Plantão Fiscal, que continua no portal antigo: `portal.sefaz.ba.gov.br/default/perguntas_respostas/`, um frameset
cujo `menu.htm` tem um `<select>` por menu. Entram (D-BAFAQ-1 A) os menus **Inspetoria** (15 páginas HTML e 4 PDFs),
**Legislação** (13 PDFs, de 04/2020) e **Contencioso** (1 página), pela lista `PLANTAO` do `faqs.rs`; ficam fora as
**Finanças Públicas** (para órgãos do Estado e fornecedores), a TEF ("Conteúdo em Atualização"), o Simples Nacional (404)
e a NFC-e 1.1 (2015, superada pela 1.6 — D-BAFAQ-4). Do site novo: as "Dúvidas Frequentes" do **Balcão Virtual** (27, em
3 abas), o **Cadastro Sincronizado** (18), pela API do WordPress, e o PDF da **taxa de incêndio** (11). 37 GETs.

Trilha: `Plantão Fiscal | <menu> | <página>` (+ a seção da NF-e, o grupo do SINTEGRA, a seção da NFC-e) ou
`Site da SEFAZ-BA | <página>` (+ a aba do Balcão). Os PDFs levam o mês da criação no nome ("Alíquota (abr/2020)",
D-BAFAQ-2); as páginas HTML, o do `Last-Modified` só quando é posterior à migração de 27/08/2023, que deu a mesma data a
quase todas — hoje, só o ITD ("ITD (mai/2025)"). Link: a página (sem âncora), o PDF com `#page=N`, ou a âncora do item no
Balcão.

## As armadilhas

1. **windows-1252 rotulado de iso-8859-1**: "–" e as aspas curvas vêm em 0x80–0x9F. A faixa vai pela tabela do
   windows-1252, o resto é latin1.
2. **A página inteira é tabela de layout**, e o `kit::linhas` trata uma tabela como uma linha só: as tags de tabela viram
   `<div>` antes da segmentação.
3. **Três jeitos de marcar a pergunta**: `<strong>` (o comum), um `<span>` de classe que o `<style>` declara em negrito
   (a 64 do SINTEGRA) e só o número em negrito ("`<strong>23. </strong>Como…?`"). Os dois últimos viram `<strong>` antes.
4. **SINTEGRA**: os números sozinhos em negrito ("10."…"19.") listam tipos de registro dentro de uma resposta, e a 49 vem
   sem ponto ("49 Deve…?") — duas regras novas do `kit::linhas` (o número exige letra; o número sem separador vale na
   pergunta marcada que continua a numeração). Os subtítulos "Registro Tipo NN – …" ficam no fim da resposta anterior:
   saem dela e viram o grupo das perguntas seguintes ("Quem informa esse registro?" só faz sentido com ele). Saem também
   o "topo ˆ", o índice de registros e os dois links do rodapé.
5. **NF-e em seções expansíveis** (`div.switchcontent`, título no link `expandcontent('NN')` — com entidades); as três
   primeiras perguntas de uma seção têm "(Atualizado em 31/12/08)" depois do "?": o `kit::linhas` passou a ignorar a nota
   entre parênteses no fim.
6. **PDFs** (`kit::pdf`): a pergunta é a linha na margem (recuo até 3) com o número seguinte; o salto de um é aviso (a
   NFC-e pula a 6); "13.780/12 e Ajuste SINIEF…" no começo da linha é decreto, não a pergunta 13; romano em caixa alta
   só abre seção se a próxima linha for a pergunta esperada ("I - CARGA DE INCÊNDIO…" é item); a resposta pode abrir com
   "Resposta:"/"RESP.", e os parágrafos saem do recuo relativo do `-layout` (inciso e alínea no começo da linha abrem
   parágrafo).
7. **Balcão Virtual**: o `id` do cabeçalho do acordeão se repete entre as abas (as mesmas perguntas, a resposta de cada
   canal); a âncora é o `aria-controls`.
8. **TLS**: o `portal` só negocia TLS 1.2 com cifras CBC (o `native-tls` dos serviços); o `www` manda o leaf do Sectigo
   R36 sem o intermediário (o R36 como âncora rustls, o PEM do AC).

## Guardas e transporte

- `Err` antes de gravar: página ou PDF sem pergunta; pergunta sem resposta; (link, pergunta) repetido; seção da NF-e sem
  título; Balcão com abas ≠ acordeões; menos de 700. Opção nova no `menu.htm` (fora de `PLANTAO` e da lista de fora) é
  aviso.
- **Sempre à rede**; o cache em `data/ba/raw/cache/faqs/` só é lido com `--usecache` (dos PDFs, o texto extraído e a data
  de criação — o `--usecache` não precisa do poppler; das páginas, também o `Last-Modified`).
- UA AuliBot (`crate::UA`; os serviços da BA seguem com o UA de navegador, por legado), 1 s entre os GETs. Exige o
  `pdftotext` e o `pdfinfo` (poppler-utils).
- Atualização: `scripts/tools/update-ba-faqs.sh` (confere o poppler antes).

---

<a id="rj-faqs"></a>

# RJ FAQs — as dúvidas frequentes de Pagamentos, DECLAN-IPM e Ouvidoria (portal.fazenda.rj.gov.br)

**Discovery e implantação:** 11/12/2026. Estudo e decisões D-RJFAQ-1..6: [`docs/faqs/ESTUDO-RJ-Faqs.md`](faqs/ESTUDO-RJ-Faqs.md).
Coleção `faqs` do `auli-scraper-rj` (`auli-scraper-rj faqs`, ou `all`). **110 perguntas** na rodada de 11/12.

## Fonte

A SEFAZ-RJ não tem página central de FAQ nem API acessível: as FAQs são páginas de subsites do WordPress multisite em
`portal.fazenda.rj.gov.br`, achadas por busca na web e abertas pela sonda (`auli-scraper-rj sonda`). Entram três
(D-RJFAQ-1): `/pagamentos/duvidas-frequentes/` (52, em 9 temas), `/declan-ipm/duvidas-frequentes/` (51, em 21 seções)
e `/ouvidoria/perguntas-frequentes-faq/` (7). Fora: o SCDI (404), a pesquisa de perguntas do Fale Conosco (bloqueada
até ao Chromium na sonda) e os outros subsites, não sondados (D-RJFAQ-5, -6).

Trilha: `Pagamentos | <tema>`, `DECLAN-IPM | <seção>` ou `Ouvidoria`. Link: a página com `#ea-header-<N>` no Easy
Accordion; a página no DECLAN-IPM, cujos `<h3>` não têm âncora (D-RJFAQ-4).

## As armadilhas

1. **A proteção anti-robô do catálogo cobre a família `fazenda.rj.gov.br`**: o AuliBot recebe "IP bloqueado". As
   páginas vêm pelo `rj::buscar_paginas` (D-RJFAQ-2): GET simples na 1ª e, se vier o bloqueio, um Chromium para as
   três, 1 s entre elas.
2. **Dois moldes de acordeão.** Easy Accordion (Pagamentos, Ouvidoria): o tema não está no bloco — é o
   `h2.wp-block-heading` anterior a ele (a Ouvidoria não tem). Acordeão do tema (DECLAN-IPM): o título da seção está
   no botão (`aria-controls` = o id do colapso), fora do corpo.
3. **DECLAN-IPM, seção 19:** sem `<h3>`; a pergunta é o título da seção, e o corpo traz a 19.1 num parágrafo todo em
   negrito. O parágrafo negrito numerado "N.M – …?" conta como pergunta só inteiro em negrito.
4. **DECLAN-IPM, seção 2 ("Prazo de entrega"):** aviso de prazo de 2025, não pergunta — fica fora pelo nome
   (`SECOES_FORA`, D-RJFAQ-3); outra seção sem pergunta é erro.

## Guardas e transporte

- `Err` antes de gravar: página sem acordeão (com o `<title>` no recado — é assim que chegam o 404 e o bloqueio);
  cartão sem cabeçalho com âncora ou sem corpo; bloco ou seção sem pergunta; texto antes da 1ª pergunta de uma
  seção; resposta vazia; (link, pergunta) repetido; menos de 90.
- **Sempre à rede**; o cache em `data/rj/raw/cache/faqs/` só é gravado depois das guardas e só é lido com
  `--usecache`.
- UA de navegador (o do Chromium e o do GET simples), como o catálogo: o AuliBot recebe o bloqueio (D-RJ-WAF).
- Atualização: `scripts/tools/update-rj-faqs.sh`.

---

<a id="rj-pareceres"></a>

# RJ pareceres — as consultas tributárias respondidas pela SUT (portal.fazenda.rj.gov.br/consulta-tributaria)

**Discovery:** 11/12/2026; **implementação:** 12/12/2026. Estudo e decisões D-RJPAR-1..8:
[`docs/ESTUDO-RJ-Consultas.md`](ESTUDO-RJ-Consultas.md). Coleção `pareceres` do `auli-scraper-rj`
(`auli-scraper-rj pareceres`, fora do `all`): um `.md` por consulta em `data/rj/docs/pareceres/`, sem snapshot. O
índice de 11/12 tem **571 consultas de 2020 em diante**, 558 com PDF.

## Fonte

O índice `/consulta-tributaria/consultas-realizadas/` (WordPress): um `<h3>` por ano e, depois dele, uma
`figure.wp-block-table` com número (o link do arquivo), processo e assunto. O corpo é o texto do PDF da resposta, pelo
`pdftotext -layout` (`kit::pdf`): 552 no próprio subsite e 6 no `legislacao.fazenda.rj.gov.br`.

Título: `Consulta Tributária nº <número>`, com o número normalizado (D-RJPAR-4): `001/26`, `023A/21`, `014/22R`,
`065/22-esclarec`. `ementa` = o assunto do índice; link = o PDF em `https`; o corpo começa pelo processo.

## As armadilhas

1. **O bloqueio cobre os PDFs.** Como o catálogo e as FAQs: GET simples no índice (o critério de saída da D-RJ-WAF) e,
   se vier o bloqueio, um Chromium que entra pelo índice e baixa os PDFs por um `fetch()` de dentro da página
   (`pdfs::Aba`). A raiz do portal redireciona para o `www.`, outra origem, e o CORS barraria o `fetch()`: a aba entra
   pelo índice no `portal.` e pela raiz no `legislacao.`. Os do portal vêm primeiro; o outro host pede uma navegação.
2. **O número vem partido.** O índice parte o número em dois links (`<a>03</a><a>5/25</a>`) e o escreve com espaços
   ("0 2 3/24"): o texto da célula se junta sem separador antes de normalizar. Vale o 1º link da célula do número; o
   da 016/20 no assunto aponta para o PDF da 028.
3. **Cabeçalho de 2024+ em `<td>`** ("Consulta nº"), em `<th>` até 2023.
4. **O PDF pode ser só o aviso de revisão da ADI 7.476** (12 consultas, um arquivo só): fica fora e volta à rede em
   toda rodada (D-RJPAR-6). **Ou não ter camada de texto** (a 01/26, texto em curvas): entra com o assunto do índice e
   um aviso (D-RJPAR-8).
5. **Cabeçalho e rodapé de página no texto.** Saem as linhas que ocupam a mesma posição na margem (8 do alto, 3 do pé)
   em metade das páginas ou mais, com o número do fim trocado: o bloco do processo que a 010/20 repete nas 10 páginas
   e o "Parecer sobre Pedido de Consulta Tributária … / pg. N". A posição e a metade guardam as perguntas da
   consulente transcritas duas vezes (001/25, 37/26), que uma regra só de repetição apagava.
6. **065/22 e "065/22 esclarec": o índice troca os links** (confirmado pelo corpo em 12/12). A "065/22" aponta o
   recurso (`c065-22-esclarec-…pdf`) e a "065/22 esclarec", o Parecer 173/2022 (`c065-22-SEI-…pdf`); o número e o
   assunto de cada linha estão certos. A exceção `TROCADAS` destroca os dois links ao ler o índice.
7. **O `legislacao.` recusa o IP depois de muitos downloads** (12/12, 1ª rodada): a raiz pendurou 120 s e derrubou o
   Chromium numa passada; na seguinte, depois de 1 PDF, as 5 restantes receberam "IP bloqueado" de dentro do Chromium.
   Não se contorna: a rodada de outro dia pede só elas.

## Guardas e transporte

- `Err` antes de baixar: ano sem tabela, tabela sem ano, linha sem três colunas, número que não normaliza ou de outro
  ano, menos de 500 consultas, ano faltando entre 2020 e o mais novo, dois números no mesmo arquivo; as linhas da
  065/22 sumidas ou com os links não mais trocados (o portal corrigiu: tirar a exceção `TROCADAS`).
- Fora e listadas no fim: sem arquivo e arquivo que não é PDF (D-RJPAR-5), só o aviso (D-RJPAR-6); só com o assunto:
  sem camada de texto (D-RJPAR-8).
- **Incremental:** a consulta com `.md` nem baixa o PDF. O texto extraído fica em
  `data/rj/raw/cache/pareceres/texto/<slug>.txt`: a rodada que caiu retoma sem baixar de novo. O índice vai sempre à
  rede; o `--usecache` lê o índice e os textos do cache, sem rede.
- 1 s antes de cada download; 5 falhas seguidas param a rodada; falha deixa o código de saída ≠ 0, depois de gravar o
  que veio.
- Testes: o índice real recortado (`tests/fixtures/rj-consultas-indice.html`), a normalização, as guardas, a limpeza;
  e2e com o Chromium contra dois servidores locais (bloqueio, GET, incremental, `--usecache`, falhas).
- Pipeline: `auli-scraper-rj pareceres` → `auli-collections rj sinopse` → `scripts/build-packs.sh rj pareceres`. No
  registry, a `rj` ganha `pareceres` quando os packs estiverem prontos.

---

<a id="mg-consultas"></a>

# MG consultas — as Consultas de Contribuinte da DOLT/SUTRI pelo índice do LegisFácil (legisfacil.fazenda.mg.gov.br)

**Discovery e implementação:** 13/12/2026. Estudo e decisões D-MGCON-1..8 (aprovadas em 13/12):
[`docs/ESTUDO-MG-Consultas-Acordaos.md`](ESTUDO-MG-Consultas-Acordaos.md), §4 e §10. Coleção `consultas` do
`auli-scraper-mg` (`auli-scraper-mg consultas`, fora do `all`): um `.md` por consulta em `data/mg/docs/consultas/`,
sem snapshot. O índice de 13/12 tem **1.199 registros de 2020 em diante, 1.195 consultas**.

## Fonte

A busca do LegisFácil (Next.js) tem uma API JSON sem sessão: `POST /api/legisfacil/find-all` com
`{"page":N,"size":500,"txtSearch":"consulta","fontes":["Consulta de Contribuinte"],"anoInicio":A,"anoFim":A}`, que
devolve `totalItems`, `totalPages` e `documents` (`title`, `url`, `year` em número, `restrict` em booleano, `category`). É a única
lista: as pastas do OpenCms do `www.fazenda.mg.gov.br` não têm índice, e desde 2024 o nome do arquivo leva o nome do
consulente. O documento é o arquivo da URL: HTML exportado do Word, em Windows-1252, até 2023; PDF (pelo `pdftotext
-layout`, `kit::pdf`) desde 2022.

Título: `Consulta de Contribuinte nº NNN/AAAA`, sem o nome do consulente (D-MGCON-5). `ementa` = o parágrafo entre os
campos do cabeçalho (PTA, consulente, regime, CNAE, origem) e "EXPOSIÇÃO:"; `## resumo` = sinopse do LLM; corpo = do
título à linha da data ("…DOLT/SUTRI…, <data>."), mais o bloco "DISPOSITIVOS INTERPRETADOS"/"(*)" que vem depois das
assinaturas. Link = a URL do índice (D-MGCON-7).

## As armadilhas

1. **O número sai do nome do arquivo, não do título.** Um título é "Cc220_2021.html". O número é o `cc<NNN>` do
   nome e o ano é o `year` do índice; o título do documento ("CONSULTA DE CONTRIBUINTE Nº 014 /2020", às vezes com
   "(*)") tem de bater com os dois.
2. **O mesmo número em dois arquivos** (§4.3 do estudo): HTML e PDF, ou dois PDFs. Entra o HTML, ou o de URL menor, e
   a rodada lê os outros e compara ementa e texto (só letras e números). A reformulação (nome com "Reformulacao") vence
   a original (D-MGCON-4); duas reformulações do mesmo número = erro. **A reformulação nem sempre diz no nome**: na 1ª
   coleta, 049/2022, 064/2023 e 032/2024 tinham dois arquivos de textos diferentes, e o outro era a reformulação, que
   só o texto declara ("Reformulada para…" sob o título, ou "(*) Consulta reformulada…"). Textos diferentes em que só
   um se diz reformulado: entra esse, com o seu link. Senão, falha daquela consulta.
3. **56 URLs com `consultas_contribuintes/` duplicado** são as que abrem: o link fica como o índice o dá.
4. **O HTML é a página inteira do OpenCms.** O texto vai do `id="conteudo"` ao `<footer>` (o rodapé do site traz
   "PLATAFORMAS DIGITAIS"), decodificado de Windows-1252 antes do `kit::html::html_para_texto`.
5. **Cabeçalho e rodapé de página no PDF.** Saem as quatro linhas do topo ("Secretaria de Estado de Fazenda", com a
   variante "…de Minas Gerais" da 149/2023, "Subsecretaria da Receita Estadual", "Superintendência de Tributação",
   "Educação Fiscal: …") e o rodapé "N/M", com ou sem o nome da consulente na mesma linha ou sozinho na de cima,
   desde que M seja o número de páginas com texto.
6. **A ementa do PDF pode ter o CNAE quebrado em duas linhas.** A ementa começa depois da 1ª linha em branco que
   segue o último campo.
7. **As marcas têm grafias da fonte** (1ª coleta, 14/12): a data sem o "de" antes do ano ("27 de janeiro 2020.", 6
   consultas) ou com um "de" antes do dia ("de 8 de julho de 2021.", 125/2021); o título sem o "Nº" (018/2021); "XPOSIÇÃO:" e
   "ESPOSTA:" sem a primeira letra, que é como o HTML publicado está (121/2020, 108/2023, 084/2023).
8. **O arquivo publicado pode ser de outra consulta**: o da 166/2025 traz a 182/2024. Fica fora, listada a cada rodada.

## Guardas e transporte

- `Err` antes de baixar: o LegisFácil devolveu 0 em 2020; `totalItems` diferente do que as páginas trouxeram; registro
  de outra fonte ou de outro ano; número que não sai do nome do arquivo; um ano com menos consultas que na rodada
  anterior (`data/mg/raw/consultas-indice.json`). Os anos vão de 2020 até o 1º ano vazio.
- Fora e contado: registro com `restrict` verdadeiro (0 em 13/12). Fora e listado no fim: documento sem EXPOSIÇÃO,
  RESPOSTA ou a linha da data, ou com o título de outro número.
- **Incremental:** a consulta com `.md` nem baixa o documento. O texto extraído fica em
  `data/mg/raw/cache/consultas/texto/<slug>.txt`. O índice vai sempre à rede (a lição do SC #248); o `--usecache` lê
  índice e textos do cache, sem rede.
- AuliBot (o UA das FAQs), 1 s antes de cada requisição, 3 tentativas (5 s e 10 s), corpo vazio = falha; 5 falhas
  seguidas param a rodada; falha deixa o código de saída ≠ 0, depois de gravar o que veio.
- Testes: um `find-all` sintético, uma consulta em HTML e uma em PDF (nomes inventados), o agrupamento, as guardas, o
  rodapé, a comparação de dois arquivos (e a reformulação que só o texto declara), as grafias da fonte e o
  Windows-1252. 10 testes. E2E contra um servidor local com o índice real de 13/12 (estudo §10): 1.195 consultas,
  incremental, `--usecache` sem rede, guarda de encolhimento, falhas em sequência.
- **1ª coleta (14/12):** 1.180 `.md` de 1.195 em 70 min; com as grafias e a reformulação pelo texto (armadilhas 2 e 7),
  1.194 pelo cache, sem rede. Fora só a 166/2025 (armadilha 8). Sinopse 1.180/1.180 (4 na 2ª passada).
- Pipeline: `auli-scraper-mg consultas` → `auli-collections mg sinopse` → `scripts/build-packs.sh mg consultas`. No
  registry, a `mg` tem `consultas`, com `rotulo_consulta = "Consulta de Contribuinte"` e prompt próprio.

---

<a id="mg-acordaos"></a>

# MG acórdãos — os acórdãos do CC/MG pelo Diário Eletrônico e a trilha pela consulta por matéria

**Discovery e implementação:** 13/12/2026. Estudo e decisões D-CCMG-1..10 (aprovadas em 13/12):
[`docs/ESTUDO-MG-Consultas-Acordaos.md`](ESTUDO-MG-Consultas-Acordaos.md), §5 e §10. Coleção `acordaos` do
`auli-scraper-mg` (`auli-scraper-mg acordaos`, e `acordaos-materias` para a trilha; os dois fora do `all`): um `.md`
por acórdão em `data/mg/docs/acordaos/`, sem snapshot. O Diário de 13/12 tem **6.884 acórdãos de 2020 em diante**,
da 1ª, 2ª e 3ª Câmaras e da Câmara Especial.

## Fonte

O Diário Eletrônico do CC/MG (`diarioeletronicoccmg.fazenda.mg.gov.br/opendiario/…/elements/`), a publicação oficial:
`GET carregaCalendario.jsp` dá as datas (JSON `{"data1":"dd-mm-aaaa",…}`, 774 de 2020 em diante) e
`POST consultar_pubdia_resultado_Decisao.jsp` com `date=dd/mm/aaaa&tipo=decisao` dá as decisões do dia, numa tabela
com o link do PDF na 4ª coluna. O PDF está no `www.fazenda.mg.gov.br/…/acordaos/<ano>/<1|2|3|s>/`, pelo `pdftotext`.

Título como o PDF escreve: `Acórdão 25.293/26/1ª`, `Acórdão 6.090/26/CE` (D-CCMG-5). `ementa` = o assunto, o tema
em caixa alta do início da EMENTA; `## resumo` = a EMENTA inteira, em parágrafos, sem LLM (D-CCMG-6); corpo = do
"Acórdão:" do cabeçalho à "Sala das Sessões" (ou ao fim, no PDF que acaba na decisão), mais o voto vencido. Link = a URL do Diário em `https` (D-CCMG-8).
`trilha` = a classificação da consulta por matéria (D-CCMG-9), a 1ª entre os acórdãos.

## As armadilhas

1. **293 das 774 datas não têm decisão.** A página diz `resultadoDecisao` "no" e "Nenhuma decisão encontrada para
   este dia." Com decisão, "yes" e a tabela; a linha de cabeçalho (PTA … Acordão) tem tantas colunas quanto as
   decisões.
2. **Um acórdão ocupa várias linhas** (uma por parte ou coobrigado, até 12 no dia) e, raramente, sai em duas datas.
   A identidade é o nome do PDF: `<número><aa><câmara>.pdf`, câmara `1`/`2`/`3`/`ce`, com a pasta da câmara (`s` =
   CE) conferida. 3 acórdãos estão em duas pastas de ano: fica a do ano do número.
3. **O Diário dá os links em `http`.** Viram `https` (D-CCMG-8).
4. **Cabeçalho e rodapé de página no PDF:** o "CONSELHO DE CONTRIBUINTES DO ESTADO DE MINAS GERAIS" do topo, o
   "<número> <página>" e o "Disponibilizado no Diário Eletrônico em … - Cópia WEB" do pé saem do texto.
5. **A EMENTA é uma sequência de temas.** Cada tema abre com duas palavras em caixa alta depois de um ponto; o
   resultado ("Lançamento procedente. Decisão unânime.") fecha. Um tema quebrado no meio ("…RECOLHIMENTO A" / "MENOR –
   SUCESSÃO") continua no mesmo parágrafo, porque a linha de cima não termina em ponto. O resultado é parágrafo
   próprio também quando a decisão quebra para a linha de baixo ("…relativa à" / "exclusão do Simples Nacional.
   Decisões unânimes.") ou o tema de cima vem sem ponto, desde que a linha abra com a fórmula do resultado
   ("Lançamento parcialmente procedente", "Improcedente a impugnação", "Recurso de Revisão"…): eram 390 grudados na
   1ª coleta, restam 8 (estudo §11.2).
6. **O voto vencido** (3 de 14 na amostra) vem depois das assinaturas, com o cabeçalho repetido, de "Voto proferido…"
   até uma 2ª "Sala das Sessões". Entra no corpo.
7. **O PDF de um link pode ser de outro acórdão:** o "Acórdão:" do cabeçalho tem de bater com o nome do arquivo.
8. **A consulta por matéria são ~870 páginas estáticas** (`materia/materias.html` → `tit<N>.html` →
   `<N>/subtit<M>.html` → `<N>/<M>/topico<K>.html`), com o PDF no 1º `<td>` de cada linha, em
   `/export/sites/fazenda/…`. 49% dos acórdãos estão em mais de um tópico: todas as trilhas vão, na ordem da árvore,
   separadas por ` · `.
9. **As marcas têm grafias e formas da fonte** (1ª coleta, 14/12): "MENTA" sem a 1ª letra; o título da decisão
   escrito "Decisão" ou "DECISÃO/", ou ausente; o "Presidente" da assinatura na linha da "Sala das Sessões"; o PDF
   que acaba na decisão, com as iniciais e sem a "Sala das Sessões"; o ano com 4 algarismos no cabeçalho
   ("24.267/0026/2ª"). Por isso a decisão é o "ACORDA a <colegiado>" (em todos os 6.869 da 1ª rodada), não o título.
10. **Acórdão anulado:** o PDF vira o aviso da anulação, sem ementa (4 na 1ª coleta). Fica fora, listado a cada
    rodada, como o PDF com duas camadas de texto sobrepostas na 1ª página (22.693/21/2ª).

## Guardas e transporte

- `Err` antes de baixar: o calendário vazio, fora do formato ou sem a última data já vista; uma data sem
  `resultadoDecisao`, "no" sem o aviso, "yes" sem a linha de cabeçalho antes das decisões ou sem decisão, decisão sem
  o link do PDF; uma data relida com menos acórdãos; link do qual não sai a identidade; menos de 6.500 acórdãos.
- Fora e listados no fim: PDF com menos de 500 letras e algarismos (sem camada de texto); sem "Acórdão:", EMENTA, o
  "RELATÓRIO" ou a "DECISÃO" que a fecha, ou o "ACORDA a <colegiado>"; ou que é outro acórdão.
- **Incremental:** o índice do Diário fica em `data/mg/raw/acordaos-diario.json` (data → links); cada rodada lê o
  calendário e relê as datas novas e as 5 últimas. O acórdão com `.md` nem baixa o PDF. O texto extraído fica em
  `data/mg/raw/cache/acordaos/texto/<slug>.txt` (D-CCMG-7). O `--usecache` lê o índice gravado e os textos, sem
  rede.
- **A trilha** (`acordaos-materias`, sempre à rede, sem `--usecache`): página da árvore sem filhos nem acórdãos =
  erro; menos acórdãos classificados que na rodada anterior = erro. Nos dois casos nada é gravado. Grava
  `data/mg/raw/acordaos-materias.json` e reescreve só o `.md` cuja trilha mudou; o `acordaos` lê o mesmo arquivo ao
  criar os novos.
- AuliBot (o UA das FAQs), 1 s antes de cada requisição, 3 tentativas; 5 falhas seguidas param a rodada; falha deixa
  o código de saída ≠ 0, depois de gravar o que veio.
- Testes: um calendário, um dia com e um sem decisão, um acórdão de câmara (com voto vencido) e um da CE, um tópico
  da consulta por matéria (nomes inventados, CPF 000.000.000-00); identidade, guardas, parágrafos da ementa, assunto,
  reescrita da trilha, grafias da fonte, o resultado como parágrafo. 17 testes. E2E contra um servidor local com as 774 datas e as 873 páginas
  reais (estudo §10): 6.884 acórdãos, 6.867 classificados, incremental, `--usecache` sem rede, calendário sem a
  última data, árvore quebrada.
- **1ª coleta (14/12):** a trilha em 1 h 28 min (873 páginas, 6.867 de 2020 em diante); os acórdãos em 3 h 42 min,
  6.869 `.md` de 6.884; com as grafias da armadilha 9, 6.879 pelo cache, sem rede. Fora os 5 da armadilha 10. Estudo
  §11.
- Pipeline: `auli-scraper-mg acordaos-materias` (uma vez por mês) e `auli-scraper-mg acordaos` →
  `scripts/build-packs.sh mg acordaos`, sem sinopse. No registry, a `mg` ganha `acordaos` (`tribunal = "CCMG"`)
  quando os packs estiverem prontos.

---

<a id="pe-consultas"></a>

# PE consultas — as Resoluções de Consulta da DLO pelo PDF consolidado (www.sefaz.pe.gov.br)

**Discovery e implementação:** 14/12/2026. Estudo e decisões D-PECON-1..10 (aprovadas em 14/12):
[`docs/ESTUDO-PE-Consultas-Acordaos.md`](ESTUDO-PE-Consultas-Acordaos.md), §4 e §10. Coleção `consultas` do
`auli-scraper-pe` (`auli-scraper-pe consultas`, fora do `all`): um `.md` por resolução em `data/pe/docs/consultas/`,
sem snapshot. O PDF consolidado de 10/12 dá **328 Resoluções de Consulta de mérito (2022–2026) e o Despacho DLO nº
001/2024**.

## Fonte

O item "Resoluções de Consulta" do menu do site abre um PDF consolidado
(`/Legislacao/Tributaria/Documents/Legislacao/Resoluções de Consulta/Resolução de Consultas.pdf`, 143 páginas), que a
DLO regrava a cada publicação. As anotações de link (`pdfinfo -url`, `kit::pdf::links`) dão os 590 arquivos
(`…/<ano>/RC<NNN>_<ano>.pdf`, as CNA e o despacho); o texto (`kit::pdf::extrair`) dá a seção de cada um; o índice
por assunto, nas primeiras páginas, dá a trilha. O inteiro teor é o PDF de cada resolução, a página do SEI impressa
pelo navegador.

Título: `Resolução de Consulta nº NN/AAAA` (o despacho: `Despacho DLO nº 001/2024`), sem o consulente (D-PECON-5).
`ementa` = do "EMENTA:" do parágrafo de cabeçalho até "A Diretoria de Legislação…" (o despacho não tem: vale o
assunto do índice); `## resumo` = sinopse do LLM; corpo = do título ("RESOLUÇÃO DE CONSULTA" ou, em 2022, "CONSULTA
FISCAL") até o fim da RESPOSTA (no despacho, do INTEIRO TEOR). Link = a URL do PDF da resolução. `trilha` = os
assuntos do índice, separados por ` · ` (D-PECON-8).

## As armadilhas

1. **A seção decide o que entra.** As RC de 2022 da seção "Consultas não acolhidas" são despachos de não acolhimento
   numerados como resolução; de 2023 em diante eles têm série própria (CNA). Entram só as seções "Resoluções de
   Consultas <ano>" e "Despacho DLO 2024"; a resolução de mérito cujo texto diz "resolve não acolher" fica fora e é
   listada.
2. **O índice por assunto é uma faixa por letra.** O título da letra cruza o meio da página e abre um bloco em duas
   colunas. Lido coluna por coluna da página, as resoluções do fim de uma letra caem no assunto da letra seguinte.
   `kit::pdf::texto_em_faixas` corta a página nas linhas que cruzam o meio e junta os pedaços de uma mesma linha que o
   poppler separa. 152 assuntos, até 5 por resolução.
3. **A impressão do navegador em cada página** (data e hora, "SEI/GOVPE - <nº> - SEFAZ - <tipo>", a URL do SEI e
   "n/m") e o bloco de assinatura eletrônica do SEI saem do corpo. As ligaduras do PDF ("ﬁ", "ﬂ") viram letras.
4. **O título do documento tem de bater** com o número e o ano do nome do arquivo ("Nº 01/2022", "N° 39/2026").
5. **As marcas têm grafias da fonte** (1ª coleta, 15/12): "DO RELATÓRIO", "1. RELATÓRIO" ou nenhum título (o cabeçalho
   acaba no 1º parágrafo numerado); "DA RESPOSTA", e "CONCLUSÃO" ou "3. CONCLUSÃO" quando não há resposta; a ementa
   sem o rótulo "EMENTA:", do último campo do cabeçalho até "A Diretoria de Legislação", em caixa alta e sem outro
   rótulo no meio. Eram 7 das 9 fora da 1ª rodada.

## Guardas e transporte

- `Err` antes de baixar: link fora do padrão `RC<NNN>_<ano>` ou com a pasta de um ano e o arquivo de outro; um ano ou
  série com menos links que na rodada anterior (`data/pe/raw/consultas-indice.json`); resolução de mérito sem link;
  arquivo do índice sem seção no texto; menos de 300 resoluções.
- Fora e listado no fim: documento sem o RELATÓRIO, a RESPOSTA (no despacho, o INTEIRO TEOR), a EMENTA ou as
  assinaturas depois da última seção, com o número de outra resolução, ou que diz "resolve não acolher" ou "decide
  arquivar" (o arquivamento a pedido); PDF escaneado, sem texto.
- **Incremental:** o PDF consolidado vai sempre à rede (a lição do SC #248); a resolução com `.md` nem baixa o
  arquivo. O texto extraído fica em `data/pe/raw/cache/consultas/texto/<slug>.txt`. O `--usecache` lê o índice e os
  textos do cache, sem rede.
- AuliBot (o UA das FAQs), 1 s antes de cada requisição, 4 tentativas (15, 30 e 45 s, pelas rajadas de 502/504 do
  host); 5 falhas seguidas param a rodada; falha deixa o código de saída ≠ 0, depois de gravar o que veio.
- Testes: o texto e os links do PDF consolidado reduzidos, o índice por assunto em faixas, uma resolução de 2022, uma
  de 2026 e o despacho (nomes inventados, CNPJ 00.000.000/0000-00); seções, guardas, leitura, as grafias da
  armadilha 5, a escaneada pela entrada do PDF consolidado. 11 testes, e 2 no kit (`texto_em_faixas`, `links`). Validado no PDF consolidado real de 10/12 e em 4
  resoluções reais (estudo §10).
- **1ª coleta (15/12):** 9 min, 590 arquivos, 329 de mérito (328 resoluções e o despacho); 320 `.md` e 9 fora; com
  as grafias da armadilha 5, **327** pelo cache, sem rede. Fora a RC 131/2022 (arquivamento) e a 147/2022
  (escaneada). Sinopse 320/320 em ~12 min e 7/7 depois, sem falha. Estudo §11.
- **A RC 147/2022 (18/12, D-PECON-11):** a escaneada entra pela entrada dela no PDF consolidado, com o cabeçalho, a
  ementa, a resposta e a data do DOE, e o aviso de que o inteiro teor é imagem: **328**. Estudo §11.3.
- Pipeline: `auli-scraper-pe consultas` → `auli-collections pe sinopse` → `scripts/build-packs.sh pe consultas`. No
  registry, a `pe` tem `consultas` (`rotulo_consulta = "Resolução de Consulta"`, `prompts/pe-consultas.txt`).

---

<a id="pe-acordaos"></a>

# PE acórdãos — os acórdãos do TATE pelas bibliotecas de inteiro teor (www.sefaz.pe.gov.br/Servicos/TATE)

**Discovery e implementação:** 14/12/2026. Estudo e decisões D-TATE-1..10 (aprovadas em 14/12):
[`docs/ESTUDO-PE-Consultas-Acordaos.md`](ESTUDO-PE-Consultas-Acordaos.md), §5 e §10. Coleção `acordaos` do
`auli-scraper-pe` (`auli-scraper-pe acordaos`, fora do `all`): um `.md` por acórdão em `data/pe/docs/acordaos/`, sem
snapshot. As bibliotecas de 14/12 têm **3.955 acórdãos de 2020 em diante**: 2.750 das Turmas Julgadoras (1ª à 5ª) e
1.205 do Pleno.

## Fonte

Cinco bibliotecas de documentos do SharePoint 2013, lidas pela view `Forms/AllItems.aspx` (a `_api` e o
`listdata.svc` dão 403), 30 linhas por página, ordenada por "Modificado": `Acordo Inteiro Teor` (2015–2020, só 2020
entra), `AcórdaosInteiroTeor_a_partir_2021/Acrdos de Turmas` e `…/Acrdos do Pleno`,
`AcordaosInteiroTeor_a_partir_2025/acordaos_do_turma_2025` e `…/acordaos_do_pleno_2025`. A coluna de agrupamento
dá o colegiado e o ano ("Turma 1/2025", "2026" no Pleno, "Pleno/2020"); "1ª Inst.2020" fica fora (D-TATE-3). O PDF,
pelo `pdftotext`; o escaneado (quase todo de 2020 e 2021, alguns até 2024), pelo Ementário do TATE de 2013–2024
(dois PDFs).

Título `Acórdão 1ª TJ nº 0084/2025`, `Acórdão Pleno nº 0001-A/2025` (D-TATE-5), com o número em 4 algarismos e sem a
cadeira. `ementa` = o trecho em caixa alta do começo da ementa; `## resumo` = a ementa com o dispositivo, sem LLM
(D-TATE-7); corpo = o texto do PDF sem as folhas de rosto do e-Fisco, as assinaturas e o rodapé de validação. Link =
a URL do PDF na biblioteca.

## As armadilhas

1. **O nome do arquivo é digitado à mão.** O número e o sufixo "-A" saem de um parse tolerante (`Nº 0001_2025`,
   `001_2023`, `0001.2025`, `0105A.2025`, `0016-A.2025`, `0144-A_20224`, `Nº206.2022 (15)`); o ano do nome não conta,
   vale o da coluna (há "21016" e "20224").
2. **A mesma identidade em dois arquivos.** A cópia de mesmo nome em duas bibliotecas (o Pleno de 2026) fica com a da
   biblioteca mais nova; entre o original e a republicação (`REP`, `REPUB`, `REPUBL`, `REPUBLICADO`, `ERRATA` no
   nome), fica a republicação. O resto é falha, listada. "OBSERVAÇÃO ACÓRDÃOS 128 e 129 PLENO" não é acórdão.
3. **Três formatos de documento.** O dossiê do e-Fisco (folhas de rosto "Documento inserido como arquivo…", resumo =
   o "Conteúdo do Acórdão", com o rótulo "EMENTA:" ou "ACÓRDÃO EMENTA:" tirado); o padrão do DOE (resumo = da ementa,
   depois do "EMENTA:" ou, sem ele, do relator, até a data do julgamento "(d.j. 24.09.24)" ou o fim do parágrafo); o
   escaneado.
4. **O parágrafo do DOE pode ser de vários acórdãos** ("ACÓRDÃOS DA 2ª TJ NºS 098, 099, 100 e 101/2024") ou citar
   outro ("ACÓRDÃO DA 3ª TJ Nº 062/2023" num acórdão do Pleno). Vale o número do próprio colegiado; o PDF cujo
   parágrafo é de outro acórdão fica fora e é listado.
5. **A página do SEI impressa pelo navegador** (data, hora, "SEI/GOVPE", URL, "n/m") sai, e a quebra dessas páginas
   não corta o parágrafo. Saem também o "Página N de M" e o endereço da SEFAZ no rodapé, com o CEP.
6. **O Ementário das Turmas não tem a data do julgamento até 2021.** O verbete vai do "ACORDA" (sem ele, do
   "decide") até a 1ª linha terminada em ponto ou o ponto antes do "Recife, <data>" da assinatura. O número aparece
   como "ACÓRDÃO DA 1ª TJ 0001/2021", "2° TJ", "Nª" ou sem "Nº".
7. **O número e o rótulo têm grafias da fonte** (1ª coleta, 15/12): a publicação conjunta com "Nº" sem o "S" (2ª TJ
   0148–0170/2024); o sufixo com sublinhado ("0009_A"); o rótulo espaçado ("E M E N TA :"), que sem a grafia levava o
   parse a outro "EMENTA:" do texto (em 12 de 15, o da decisão de 1ª instância citada no relatório), e o acórdão
   saía com a ementa errada.
8. **O e-Fisco imprime markup no "Conteúdo do Acórdão":** a marca `&lt;style…&gt;` escapada, o resto do CSS do Word
   (`mso-…"="">`) e entidades escapadas duas vezes. Sai antes do parse.
9. **A ementa em caixa alta pode ser só o rótulo do tributo ou o número do item** ("ICMS.", "1."): com menos de 15
   letras, a `ementa` são as primeiras frases do resumo (até 300 caracteres). O número do item com espaço
   ("PROVIMENTO. 1 .") sai.
10. **O grupo da view é digitado à mão:** "tURMA 1/2021" (1ª TJ 0047 e 0048/2021). A Turma casa sem caixa; a linha
    com um grupo que a biblioteca não usa fica fora e é listada (⤫), e só a 1ª instância sai sem lista.
11. **Fora, listados a cada rodada** (1ª coleta): 3 PDFs iguais ao do acórdão vizinho (2ª TJ 0082/2021, 0155/2022,
    0279/2023), 10 PDFs só com o relatório e o voto, sem a ementa publicada (o Pleno 0001–0007, 0010 e 0012/2022 e a
    1ª TJ 0058/2022; os 10 estão no Ementário), e 14 escaneados sem a ementa no Ementário. Desde 18/12 (D-TATE-11),
    os 10 entram pelo Ementário, e ficam fora 17. No Pleno 0001 e 0006/2022 o voto cita acórdãos do Pleno de outros
    anos, que não contam; o PDF do vizinho traz o número de outro acórdão do mesmo ano, e esse conta.
12. **O carimbo da assinatura digital tem duas colunas estreitas**, com o nome e o CPF de quem assinou, e o texto do PDF
    traz o número em pedaços, em linhas alternadas. O `juntar_partidos` do `auli-anon` os junta antes de saírem as
    linhas só com o número da página, e o CPF vira `[CPF 1]`, como os outros.

## Guardas e transporte

- `Err` antes de baixar: a view sem a tabela, sem a coluna "Modificado" ou a de ano, ou com a data fora do formato;
  uma biblioteca com mais de 1.000 páginas; menos de 3.800 acórdãos.
- Fora e listados no fim: nome sem número; PDF sem as marcas ("Conteúdo do Acórdão" ou o parágrafo do DOE), com a
  ementa vazia ou cujo parágrafo é de outro acórdão; PDF com menos de 500 letras e algarismos (escaneado) fora do
  Ementário; linha da view com um grupo fora do padrão da biblioteca. Falha (código ≠ 0): dois arquivos da mesma identidade sem regra que decida, falha de rede ou de PDF.
- **Incremental:** a lista das bibliotecas fica em `data/pe/raw/acordaos-bibliotecas.json`, com a data de modificação
  mais recente de cada uma; a rodada lê a view só até a 1ª página mais velha que ela, e a lista só cresce. O acórdão
  com `.md` nem baixa o PDF. O texto extraído fica em `data/pe/raw/cache/acordaos/texto/<slug>.txt` (D-TATE-9), e o
  dos Ementários em `data/pe/raw/cache/acordaos/`. O arquivo modificado ou republicado depois da coleta é listado
  (🔁), e o `.md` não muda sozinho. O `--usecache` lê a lista gravada e os textos, sem rede.
- AuliBot, 1 s antes de cada requisição, 4 tentativas (15, 30 e 45 s); 5 falhas seguidas param a rodada.
- Testes: uma página da view, um acórdão do e-Fisco, dois do DOE (com e sem o rótulo EMENTA), um trecho do Ementário
  (nomes inventados, CPF 000.000.000-00); identidade, republicação, cópias, publicação conjunta, página impressa,
  ementa curta, as grafias e o markup das armadilhas 7–10, o PDF só com relatório e voto. 16 testes no `acordaos.rs`, 2 no `biblioteca.rs`. Validado
  em 62 acórdãos reais e nas listas completas do estudo (3.955, sem conflito de identidade) (estudo §10).
- **1ª coleta (15/12):** a lista em ~13 min (298 páginas), os PDFs em ~2 h 15 min: 3.891 `.md` de 3.953, 62 fora, sem
  falha; com as grafias das armadilhas 7–9, **3.926** pelo cache, sem rede (182 `.md` reescritos), e 27 fora
  (armadilha 11). A 2ª rodada, com o "tURMA", trouxe os 2 de 2021: **3.928** `.md` dos 3.955 da lista. Estudo §11.
- **Os 10 só com relatório e voto (18/12, D-TATE-11):** o PDF com texto sem o "Conteúdo do Acórdão" e sem o número
  de nenhum acórdão do colegiado no ano entra com a ementa e o dispositivo do Ementário e o corpo do PDF: o Pleno
  0001–0007, 0010 e 0012/2022 e a 1ª TJ 0058/2022. O PDF do vizinho (número de outro acórdão do mesmo ano) continua
  fora: **3.938**, e 17 fora (os 3 do vizinho e os 14 escaneados sem a ementa no Ementário). Estudo §11.3.
- Pipeline: `auli-scraper-pe acordaos` → `scripts/build-packs.sh pe acordaos`, sem sinopse. No registry, a `pe` tem
  `acordaos` (`tribunal = "TATE"`, `prompts/pe-acordaos.txt`).

---

<a id="mt-consultas"></a>

# MT consultas — as respostas às consultas tributárias pela base Domino da SEFAZ (app1.sefaz.mt.gov.br)

**Discovery e implementação:** 21/12/2026. Estudo e decisões D-MTCON-1..10 (aprovadas em 21/12):
[`docs/ESTUDO-MT-Consultas-Acordaos.md`](ESTUDO-MT-Consultas-Acordaos.md), §4 e §10. Coleção `consultas` do
`auli-scraper-mt` (`auli-scraper-mt consultas`, fora do `all`): um `.md` por consulta em `data/mt/docs/consultas/`, sem
snapshot. A lista de 21/12 tem **1.529 consultas de 2020 em diante** (4.053 páginas desde 1990).

## Fonte

A base Domino `https://app1.sefaz.mt.gov.br/sistema/legislacao/respostaconsulta.nsf`, a "Ferramenta de Busca: Consultas
Tributárias" do Portal da Legislação, sem login. A view `ConsultaData?ReadViewEntries&ExpandView&Count=1000&Start=<posição>`
devolve XML: as datas de aprovação (categorias) e, em cada uma, os documentos, com o UNID, os assuntos e o número. A
página de cada consulta é `/0/<UNID>?OpenDocument`, em Windows-1252; o texto vai do rótulo "Texto" ao último `<hr>`.

Título: `Informação UDCR/UNERC nº 099/2026` e, desde outubro de 2026, `Solução de Consulta UDCR/UNERC nº 207/2026`
(D-MTCON-4). `ementa` = a da tabela do começo do texto (em quase todas desde maio de 2023, rara antes); `## resumo` =
sinopse do LLM; corpo = do título até a linha da data. Link = a página da consulta. `trilha` = os assuntos da view,
separados por ` · ` (D-MTCON-8).

## As armadilhas

1. **A base tem uma view por interessado, com o nome e o CNPJ do consulente** ao lado do número da consulta, que o texto
   esconde. O scraper não a lê, e nenhum outro uso da base deve lê-la (D-MTCON-2).
2. **O número se repete entre as áreas até 2023** (117 vezes no mesmo ano). A primeira sigla identifica a área; a
   segunda vem com erros ("CDCR/SUNOR", "UDCR/UERC") e não conta. A primeira também erra, ou vem trocada com a segunda
   ("GDDF/SUIRP", "UCDCR/UNERC", "UNERC/UDCR"): a tabela `GRAFIAS` as lê.
3. **O número da view tem erros de digitação** ("137", "068/202-…", "095//2026-…"): vale o do título do documento. O
   título às vezes erra o ano (161/2026 e 184/2025) ou o corta ("168/202"): vale o que bate com a data da aprovação.
   A view guarda o nome antigo da CDCR/SUCOR (CRDI/SUNOR) em 4 informações de 2021: vale o título.
4. **A mesma consulta em duas páginas** (183/2020, 201/2020, 026/2021 e 057/2023): textos com 95% ou mais das palavras em
   comum são a mesma; fica a de data coerente. Duas consultas diferentes chegam a 87%, por causa dos trechos padrão.
5. **Duas informações na mesma página.** Entre 2020 e 2022, "Vide abaixo a Informação n° 132/2022 - CDDF/SUIRP"
   abre a resposta de outra área, com título e assinaturas próprios. A segunda não tem página própria: o corpo traz as
   duas, sem os dois blocos de assinaturas, e o título é o da primeira.
6. **O `/icons/ecblank.gif` calça os recuos do texto**, e viraria um endereço no meio da frase. Sai antes da conversão;
   as imagens de verdade ficam em `…/Texto/…` e viram o endereço delas.
7. **O XML da view repete, no começo de cada página, a última linha da anterior.**
8. **O título vem em muitas grafias:** "NFORMAÇÃO", "FORMAÇÃO", "INFORMAÇÂO", "INFORMAÇÕES", o número colado ao ano
   ("Nº 1842026"), ponto no fim, a nota "- Retificada pela Informação nº …". Antes dele, às vezes, restos do rótulo
   "Texto" ("xto", "exto") ou a "Nota Explicativa" da base, colados no campo.
9. **Há página sem título** (11 na coleta de 21/12): começa pela ementa ou pelo relato. Entra com o número da view e o
   nome "Informação", o único antes da primeira Solução de Consulta (186/2026); de 2026 em diante, fica fora.
10. **A CDDF/SUIRP assina sem "De acordo" nem "Aprovada"** (2021 a 2023): depois da data, só nome e cargo. E a ementa
    da UDCR/UNERC às vezes vem com o rótulo "ASSUNTO:".

## Guardas e transporte

- `Err` antes de baixar as páginas: a view que não emenda na anterior; as datas ou os documentos que não somam o que a
  própria view anuncia (`toplevelentries`, `children`); um ano com menos páginas que na rodada anterior
  (`data/mt/raw/consultas-indice.json`).
- Fora e listada no fim: a página cujo texto não começa pelo título e não é uma página sem título (a primeira linha
  tenta ser um título, outra linha é um, a view não dá o número ou o ano é 2026 ou depois); o número que não se
  resolve; o bloco de assinaturas não reconhecido; duas páginas do mesmo número com textos diferentes. As consultas da
  UDCR/UNERC sem ementa são listadas à parte e entram.
- **Incremental:** a view vai sempre à rede, inteira (a lição do SC #248); a consulta cujo UNID está no link de um `.md`
  não é baixada. As páginas ficam em `data/mt/raw/cache/consultas/`, só as que têm o campo "Texto". O `--usecache` lê a
  view e as páginas do cache, sem rede.
- AuliBot (o UA das FAQs), 1 s antes de cada requisição, 3 tentativas (5 e 10 s); 5 falhas seguidas param a rodada;
  falha deixa o código de saída ≠ 0, depois de gravar o que veio.
- Testes: a view reduzida, uma Solução de Consulta com ementa e uma página com duas informações (nomes inventados);
  paginação, guardas, grafias do número e do título, a página sem título, os restos do rótulo, assinaturas, repetidas.
  14 testes. Validado nas 163 páginas reais do estudo e na 1ª coleta, de 21/12 (AuliBot, cerca de 30 min): das 1.533
  páginas, **1.529 consultas, 4 repetidas, nenhuma fora**, depois das grafias que ela revelou (estudo §10.1).
- Pipeline: `auli-scraper-mt consultas` → `auli-collections mt sinopse` → `scripts/build-packs.sh mt consultas`. No
  registry, a `mt` tem `consultas` (`rotulo_consulta = "Solução de Consulta"`, `prompts/mt-consultas.txt`).

---

<a id="mt-acordaos"></a>

# MT acórdãos — as ementas do Conselho de Contribuintes pela Plenária Virtual (conecta.sefaz.mt.gov.br)

**Discovery e implementação:** 21 e 23/12/2026. Estudo e decisões D-CCMT-1..9 (aprovadas em 21/12):
[`docs/ESTUDO-MT-Consultas-Acordaos.md`](ESTUDO-MT-Consultas-Acordaos.md), §5 e §11. Coleção `acordaos` do
`auli-scraper-mt` (`auli-scraper-mt acordaos`, fora do `all`): um `.md` por processo em `data/mt/docs/acordaos/`, com
o `## resumo` montado na coleta, sem LLM. A lista de 23/12 tem **126 ementas**, publicadas de 04/12/2025 a 15/12/2026.

## Fonte

A "Consulta de ementas" da Plenária Virtual (`https://conecta.sefaz.mt.gov.br/plenarias?id=consulta_ementas`), um portal
ServiceNow. O widget "Lista simples HTML (Plenária)" (`rectangle_id` `5ca0d5b6fb59aa10f6d5f9d38eefdce5`) lista a tabela
`x_sde21_plenaria_processos_julgados`, 10 por página, com processo, data de publicação, resultado, ementa e o link do
arquivo. Um GET da página dá os cookies e o token `g_ck`; cada página vem de `POST
/api/now/sp/rectangle/<rectangle_id>?id=consulta_ementas`, com `{"currentPage": n}` e os filtros vazios, e responde 201.

Título: `Acórdão CCMT – Processo nº 51521148/2026` (D-CCMT-5): o site não publica número de acórdão. `ementa` = o
cabeçalho, até "I. CASO EM EXAME"; `## resumo` = o resultado por extenso, a data de publicação, o cabeçalho, o
dispositivo e a tese; corpo = o aviso de que só a ementa é publicada, o resultado e a ementa inteira (D-CCMT-7). Link =
o arquivo no Google Drive na forma `https://drive.google.com/file/d/<id>/view` (D-CCMT-9). `trilha` vazia.

## As armadilhas

1. **O resultado fala do lançamento, não do recurso.** "Procedente" quer dizer que o contribuinte perdeu. Vai por
   extenso, com o termo do site entre parênteses: "lançamento mantido (Procedente)", "lançamento cancelado
   (Improcedente)", "lançamento mantido em parte (Procedente Parcial)" (D-CCMT-6). O prompt manda seguir o dispositivo.
2. **O começo varia:** "Processo nº …", "E-PROCESS Nº …", "e-Process nº …", "E-process …" e o rótulo "EMENTA", sozinho
   na linha ou antes do cabeçalho ("EMENTA:", "Ementa:", "EMENTA."). Saem.
3. **Uma ementa vem numa linha só** (51439648/2025): os títulos das seções são separados antes da leitura.
4. **O fim traz o local, a data e a assinatura** em 5 ("Cuiabá/MT, 03 de março de 2026." e o nome, o cargo e a
   matrícula do diretor da turma; numa, "Cuiabá (MT), …" na mesma linha do dispositivo). Saem a partir do local.
5. **O texto colado do PDF:** 10 ementas têm a linha quebrada no meio da frase, emendada quando a seguinte continua em
   minúscula ou em algarismo que não abre parágrafo; numa (51362333/2025), o timbre do PDF ("Governo do Estado de Mato
   Grosso", "SEFAZ - Secretaria de Estado de Fazenda", "Conselho de Contribuintes") no meio de uma frase e 8 números
   de parágrafo sozinhos na linha. Fica uma quebra: o "47-E" que perdeu o hífen.
6. **Os links do Drive vêm em 8 formas** (`uc?id=…&export=download`, `u/6/uc?id=…`, `file/d/<id>/view?usp=…`): todas
   trazem o id.
7. **Um processo tem 7 dígitos** (5838446/2020).

## Guardas e transporte

- `Err` antes de gravar qualquer `.md`: a página que volta com outro número; o total de páginas que muda no meio da
  rodada; a página do meio com menos de 10 ementas, ou a última vazia; o processo repetido; o resultado fora dos três;
  a ementa vazia (no MG, o mesmo sistema omite o texto para robôs); o processo, a data ou o link fora do padrão; a
  ementa sem cabeçalho.
- **Toda rodada lê a lista inteira** (D-CCMT-3): 14 pedidos. O processo que já tem `.md` é pulado. As páginas ficam em
  `data/mt/raw/cache/acordaos/`; o `--usecache` as lê sem rede.
- AuliBot (o UA das FAQs), 1 s antes de cada pedido, 3 tentativas no POST (5 e 10 s).
- Testes: uma página com seis ementas reais (nomes trocados por inventados), paginação, guardas, o resultado, o começo,
  a ementa numa linha só, as linhas quebradas, as assinaturas e as formas do link. 9 testes. Rodado sem rede sobre a
  lista de 23/12 e na 1ª coleta com o AuliBot, no mesmo dia: **126 ementas, nenhuma fora**, iguais nas duas. O portal
  manda o texto ao AuliBot.
- Pipeline: `auli-scraper-mt acordaos` → `scripts/build-packs.sh mt acordaos`, sem sinopse. No registry, a `mt` tem
  `acordaos` (`tribunal = "CCMT"`, `prompts/mt-acordaos.txt`).

---

<a id="es-acordaos"></a>

# ES acórdãos — os acórdãos e as súmulas do CERF pela Consulta On-line (www3.sefaz.es.gov.br/cerf)

**Discovery e implementação:** 23/12/2026. Estudo e decisões D-CERF-1..10 (aprovadas em 23/12):
[`docs/ESTUDO-ES-Acordaos.md`](ESTUDO-ES-Acordaos.md), §10. Coleção `acordaos` do `auli-scraper-es`
(`auli-scraper-es acordaos`, fora do `all`): um `.md` por acórdão ou súmula em `data/es/docs/acordaos/`, com o
`## resumo` montado na coleta, sem LLM. A lista de 23/12 tem **4.529 arquivos de 2020 em diante** (sem as 1.005 cópias
de 2021 que estão na pasta de 2020) e **5 súmulas**.

## Fonte

A "Consulta On-line aos Acórdãos" do Conselho Estadual de Recursos Fiscais (`https://www3.sefaz.es.gov.br/cerf/`). A
árvore inteira — acórdãos por ano e órgão, pautas e súmulas — vem de `GET /cerf/api/menu` (JSON, 1,6 MB): cada pasta é
um objeto, e a lista `_FILES_` traz os arquivos (`display`, `file`). Cada acórdão é um HTML do Word, em Windows-1252
(o cabeçalho da resposta declara `charset=windows-1252; charset=utf-8`), em
`/cerf/doc/<categoria>/<ano>/<caminho>`, com `encodeURIComponent` em cada parte, como no `menu.js` do site: as barras
do caminho viram `%2F`, e com a barra normal o endereço dá 404. As súmulas ficam na pasta `_ROOT_`, que sai do
endereço. Sem login, sem desafio; TLS 1.2 com a cadeia completa (Sectigo).

Título (D-CERF-5): `Acórdão CERF 1ª Câmara nº 260/2020`, `Acórdão CERF 2ª Câmara nº 288/2026`, `Acórdão CERF Pleno
(Revista) nº 001/2026`, `Acórdão CERF Pleno (Voluntário) nº 003/2025`, `Súmula CERF nº 004/2015`. `ementa` = a manchete
da EMENTA (o enunciado, na súmula); `## resumo` = o resultado por extenso, a votação, a publicação no DIO/ES e a ementa
(D-CERF-6, D-CERF-7); corpo = do tipo do recurso ao fim da decisão. Link = o endereço do HTML. `trilha` vazia.

## As armadilhas

1. **O número se repete no mesmo ano:** cada Câmara numera do 1, e o Pleno numera à parte a revista e o voluntário. A
   identidade leva o órgão e, no Pleno, o tipo, que vem da subpasta e é conferido com a 1ª linha do bloco.
2. **Todas as fontes do número erram às vezes:** a linha "Publica Acórdão nº NNN/AAAA" vem copiada do arquivo
   anterior (20 vezes) ou digitada errado ("1490/2021"); o título do bloco fica com o ano do modelo ("013/2010" num de
   2021); o 035/2025 e o 036/2025 trazem "2024" no título e no nome do arquivo; o 193/2026 está também na pasta de
   2024; o rótulo do 227/2023 diz 226. A "Publica" e o título do bloco propõem o número e o ano, o nome do arquivo só
   confirma; vale a leitura com o ano da pasta e, entre elas, a mais repetida; o empate é problema (D-CERF-3, revista;
   estudo §11). O órgão sai do título do bloco e é conferido com a pasta.
3. **A pasta de 2020 tem duas cópias de 2021** (`2020/2021`, `2020/2021 - Copia`, 1.005 arquivos): a subpasta com
   nome de ano dentro de um ano é pulada sem baixar. As 6 erratas avulsas ("Errata AC049-2020.htm") também.
4. **A versão corrigida** (`AC049_2020-ERRATA.htm`, ao lado do original) fica no lugar do original; o resumo traz a
   data da errata. O **"parte 02"** (`AC140_2021-parte 02.htm`, os votos do 140/2021) vai para o fim do corpo do
   acórdão do mesmo nome.
5. **"Provido" depende de quem recorreu** (a Fazenda, na revista; a Turma, no recurso de ofício). O resultado sai da
   ação fiscal: "cobrança mantida (ação fiscal procedente)", "cobrança cancelada (ação fiscal improcedente)",
   "cobrança mantida em parte (ação fiscal parcialmente procedente)"; com a ação fiscal procedente e o auto de
   infração parcialmente subsistente (a multa reduzida), "cobrança mantida em parte". A decisão manda sobre a
   manchete, que diz outra coisa em 9 dos 4.519; com duas votações, vale a última; a manchete só conta quando a
   decisão não diz. Sem nenhuma (anulação, diligência, recurso não conhecido), "sem decisão sobre a cobrança", e o
   resumo repete a decisão.
6. **O acórdão anulado** (258/2020) traz "Acórdão258/2020 NULO" depois do DIO: fica de fora.
7. **O fim:** a intimação (em 2020), a lista de quem participou da sessão, o local, a data e as assinaturas saem; o
   `<title>` do `<head>` não entra no texto. A lista às vezes vem com sobra do Word (".Participaram", "PParticiparam",
   "Par Participaram") ou não vem, e o fim é o "Vitória, <data>".
8. **O Word varia o resto** (86 arquivos na 1ª coleta, estudo §11): o rótulo EMENTA sozinho na linha, com sobra na
   frente ou ausente; a decisão sem o rótulo DECISÃO; a "Publica" grudada na linha anterior; o tipo do recurso grudado
   no "Art. 1.º" ou sem o R; o título do bloco sem o A ("CÓRDÃO N.º"). O bloco começa no título "ACÓRDÃO N.º …", com o
   tipo na linha antes.
9. **Os nomes não são gravados** (D-CERF-8, revista em 26/12/2026, estudo §12): as linhas das partes dizem o papel, a do
   advogado sai, e no texto o nome de pessoa e o CPF saem (`kit::pessoais`). A linha do cabeçalho com um rótulo que o
   leitor não conhece para a rodada, porque pode trazer um nome.

## Guardas e transporte

- A rodada lê tudo antes de gravar e junta numa lista o que não reconheceu: o título do bloco que falta, o número em
  que as fontes empatam, o órgão ou o tipo da pasta que não bate com o do texto, o bloco sem o tipo do recurso, a
  EMENTA sem manchete, a DECISÃO ou o fim que faltam, dois resultados numa votação só, a manchete com dois resultados
  quando a decisão não diz nenhum, a mesma identidade com texto diferente (fora da versão corrigida), o "parte 02" sem
  o acórdão principal. Com a lista não vazia, nada é gravado. A lista vazia, ou uma pasta de ano que
  não é ano, também param.
- **A lista vem sempre da rede**; o HTML fica em `data/es/raw/cache/acordaos/`, por endereço, e a rodada de
  atualização só baixa os endereços novos. O documento que já tem `.md` é pulado. O `--usecache` lê tudo do cache.
- AuliBot (o UA das FAQs da `es`), 1 s antes de cada pedido, 3 tentativas (5 e 10 s). A 1ª coleta (23/12) baixou as
  4.528 páginas em 1 h 23 min, sem nenhum aviso de rede.
- Testes: 9 acórdãos e súmulas reais (os nomes, a inscrição e os números do processo trocados por inventados), a
  seleção da lista, o endereço, o Windows-1252, a identidade, o Pleno, o resultado, a intimação, a errata, o nulo, a
  súmula, as variações do Word e a rodada inteira com as guardas. 13 testes; 26 defeitos reintroduzidos de propósito
  no PR #281 e 17 no PR #282, todos pegos. Rodado sem rede sobre o cache da 1ª coleta (4.523 arquivos de
  acórdãos e as 5 súmulas): **4.524 documentos**, 4.519 acórdãos e 5 súmulas, o nulo fora.
- Pipeline: `auli-scraper-es acordaos` → `scripts/build-packs.sh es acordaos`, sem sinopse. No registry, a `es` tem
  `acordaos` (`tribunal = "CERF"`, `prompts/es-acordaos.txt`).

<a id="go-consultas"></a>

# GO consultas — os pareceres da GEOT pela árvore por assunto (appasp.economia.go.gov.br/pareceres)

**Discovery e implementação:** 23/12/2026. Estudo e decisões D-GOCON-1..9 (aprovadas em 23/12):
[`docs/ESTUDO-GO-Consultas.md`](ESTUDO-GO-Consultas.md), §10 e §11 (a 1ª coleta). Coleção `consultas` do
`auli-scraper-go` (`auli-scraper-go consultas`, fora do `all`): um `.md` por parecer em `data/go/docs/consultas/`,
pendente de sinopse. A árvore de 23/12 tem **695 pareceres de 2020 em diante**, todos `.docx`: **693 documentos**, mais
2 cópias.

## Fonte

A árvore de pareceres por assunto da Gerência de Orientação Tributária (`https://appasp.economia.go.gov.br/pareceres/`),
uma página ASP clássica em ISO-8859-1 que lista todos os arquivos: `href='\pareceres\arquivos\<assunto>\<sub>\<arquivo>'`,
com barras invertidas e aspas simples. O menu "Pareceres" do site novo da Orientação Tributária
(`orientacaotributaria.economia.go.gov.br/spo-web`) aponta para ela. Cada parecer é um `.docx` exportado do SEI
(`P_124_2023_SEI.docx`), lido pelo `kit::docx` (o zip e o XML do Word, sem LibreOffice). Sem login, sem desafio; IIS
atrás de um F5 BigIP; TLS 1.2 com a cadeia completa (Let's Encrypt). A biblioteca "Pareceres" do SharePoint das FAQs
(`orientacaotributaria.sefaz.go.gov.br`) é o arquivo de 2000 a 2019 e não é lida.

Título (D-GOCON-4): `Parecer GEOT nº 124/2023`, o número sem zeros à esquerda. `ementa` = a linha "Assunto:" do
cabeçalho; `trilha` = os assuntos da árvore, níveis por ` | ` e assuntos por ` · `; corpo = da linha "PARECER … Nº
n/aaaa" até a data (ou até o "É o parecer."); link = o arquivo no primeiro assunto, com cada parte codificada em UTF-8.

## As armadilhas

1. **O mesmo parecer em até 7 assuntos** (194 dos 695): um documento só, com todos os assuntos na trilha, baixado uma
   vez. O nome do arquivo varia entre as cópias (`P_051_2023` e `P_51_2023`); a identidade é (número, ano).
2. **Quatro nomes de 2020 têm um espaço depois do `P_`** (`P_ 015_2020_SEI.docx`). O endereço leva o espaço (`%20`).
3. **A pasta tem o nome do assunto, salvo por espaços em dobro** (6 dos 1.206 links): a trilha os junta.
4. **Vale o número do texto, não o do nome** (D-GOCON-3 revista): na coleta de 23/12, 5 nomes traziam outro número (o
   `P_100_2025` é o 102/2025), e 2 arquivos eram cópia de outro (o `P_104_2021` é o 104/2020). Entre dois arquivos com
   o mesmo número no texto, fica o que o tem também no nome; o outro fica de fora, com aviso. O de nome errado grava o
   `.md` do número do texto, então a rodada pula também o arquivo cujo link já está num `.md`, para não o reler; o
   número do texto que já tem `.md` vindo de outro arquivo é cópia.
5. **O fim do corpo é a data, não "É o parecer."**, que falta em 8 de 36. A data é a última antes da primeira
   assinatura eletrônica: o texto cita datas de outros atos. O único de 2026 não tem assinatura eletrônica, só o nome.
   Sem a data (o 93/2021), o fim é o último "É o parecer." antes das assinaturas.
6. **O modelo do SEI às vezes fica sem preencher** ("Gabinete do << Cargo do Titular >> do (a) …", 6 de 36; "… da …"
   no 196/2022): o trecho sai da data. O marcador "[Cargo/função do usuário]" vem depois da data e sai com as
   assinaturas.
7. **O consulente vem escondido como "(...)", mas o CNPJ escapou em 2 de 36:** o CPF e o CNPJ viram `[CPF 1]` e
   `[CNPJ 1]` (D-GOCON-7), pela regra única do `auli-anon`. O número de 14 algarismos sem barra e sem "CNPJ" na linha
   fica: as listas de mercadorias trazem códigos assim, e alguns passam na conta dos dígitos. O processo SEI fica no cabeçalho, que não entra.
8. **A numeração automática do Word** não está no texto: o `kit::docx` a escreve, decimal, romana ("I. RELATÓRIO" no
   209/2022) ou por letra ("a)"). As caixas de texto, onde os de 2020 guardam as assinaturas (3, 4 e 5/2020), viram
   linhas depois do parágrafo, sem a cópia do `mc:Fallback`, e saem com o que vem depois da data. Outro formato de
   número (o ordinal), caixa de texto dentro de tabela e tabela dentro de tabela são erro do leitor, e o parecer fica
   fora.
9. **Desafio ou erro com 200:** a árvore sem `ListaGrupo` e o arquivo que não começa por `PK` são falha, e nada vai
   para o cache.

## Validação

- `kit::docx`: 5 testes; nos 36 `.docx` da amostra, o texto bate linha a linha com o do leitor em Python do estudo,
  salvo a numeração automática, que o Python não escrevia, e as células com mais de um parágrafo, que o Rust junta.
- `consultas.rs`: 5 testes (a árvore, as formas de 2020 a 2026, o que fica fora). 21 defeitos reintroduzidos de
  propósito no kit e no coletor, todos pegos. Rodado sem rede sobre a árvore cortada nos 36 da amostra (51 links):
  **36 documentos**, nenhum fora, 1 sem "Assunto:" (o 146/2020); a rodada seguinte não grava nada.
- A 1ª coleta (23/12, AuliBot, ~14 min, sem falha de rede): 683 gravados e 12 fora, os casos das armadilhas 4, 5 e
  8. Com a correção, sem rede e sobre o cache, a rodada parte dos 682 e grava os 11 que faltam (com o 196/2022
  regravado sem o modelo); da pasta vazia, grava os mesmos 693, byte a byte. A seguinte não grava nada. `kit::docx` 7
  testes, `consultas.rs` 9; 15 defeitos reintroduzidos de propósito nessa correção, todos pegos.
- Pipeline: `auli-scraper-go consultas` → `auli-collections go sinopse` → `scripts/build-packs.sh go consultas`. No
  registry, a `go` tem `consultas` (`rotulo_consulta = "Parecer"`, `prompts/go-consultas.txt`).

<a id="ms-acordaos"></a>

# MS acórdãos — os acórdãos e as súmulas do TAT pela Pesquisa de Acórdãos (www.sefaz.ms.gov.br)

**Discovery e implementação:** 24/12/2026. Estudo e decisões D-TATMS-1..12 (as 11 primeiras aprovadas em 24/12, a 12 em 26/12):
[`docs/ESTUDO-MS-Acordaos.md`](ESTUDO-MS-Acordaos.md), §10. Coleção `acordaos` do `auli-scraper-ms`
(`auli-scraper-ms acordaos`, fora do `all`): um `.md` por acórdão ou súmula em `data/ms/docs/acordaos/`, com o
`## resumo` montado na coleta, sem LLM. A medição de 24/12 tem **2.826 acórdãos de 2020 a 2026** e **17 súmulas
vigentes**.

## Fonte

A "Pesquisa de Acórdãos" do Tribunal Administrativo Tributário (`https://www.sefaz.ms.gov.br/pesquisa-de-acordaos/`),
um WordPress atrás de um Envoy. A página sem parâmetro traz o menu dos anos ("Acórdãos TAT 2026", com o `post_id` no
`href`, 10 anos por página do menu); a página de cada ano (`?post_id=<id>`, de 1,2 a 2,6 MB) traz no
`div.entry-content` o texto de todos os acórdãos do ano, como saíram no DOE, um `<p>` por parágrafo e `<br>` no
cabeçalho. Não há arquivo por acórdão. As súmulas vêm da Resolução/TAT/MS nº 8/2022, que as consolida (PDF de texto, 4
páginas, lido pelo `kit::pdf`). Sem login, sem desafio; TLS 1.2 com a cadeia completa (Let's Encrypt YR1).

Título (D-TATMS-4): `Acórdão TAT/MS nº 1/2026`, sem os zeros à esquerda que o site escreve em 2026; `Súmula TAT/MS nº
14`. `ementa` = a manchete depois de "EMENTA:" (o enunciado, na súmula); `## resumo` = o resultado por extenso (ou a
decisão), o tipo do recurso e a decisão de 1ª instância, a votação, a publicação no DOE e a ementa (D-TATMS-6,
D-TATMS-7); corpo = do cabeçalho ao fim da decisão. Link = a página do ano com o fragmento `#:~:text=` do cabeçalho
(D-TATMS-10); o PDF, na súmula. `trilha` vazia.

## As armadilhas

1. **O cabeçalho sem "n."** ("ACÓRDÃO 594/2026 –", 128 vezes, quase todas em 2026): a leitura que exige o "n." perde
   um em cada cinco acórdãos de 2026.
2. **O fim do conteúdo:** depois do último acórdão vem a frase "Nenhum resultado encontrado para essa busca." (da
   caixa de busca) e o rodapé; o conteúdo é cortado antes dela.
3. **A mesma identidade duas vezes:** 3 cópias iguais na mesma página (193/2026, 463/2025, 386/2024) viram uma; o
   328/2023 volta na página de 2025, republicado com o nome da parte corrigido, e fica a versão de publicação mais
   recente, com aviso. Com o mesmo dia, é problema.
4. **"Provido" depende de quem recorreu** (o contribuinte no voluntário, a 1ª instância de ofício no reexame). O
   resultado sai só da manchete, quando ela diz "EXIGÊNCIA FISCAL PROCEDENTE / IMPROCEDENTE / PROCEDENTE EM PARTE"
   (também "PARCIALMENTE", "INTEGRALMENTE"), com o escopo que vier ("na parte recorrida"): "cobrança mantida na parte
   recorrida (exigência fiscal procedente na parte recorrida)". Com mais de um na manchete, todos, na ordem. Sem
   nenhum (42%), o resumo começa por "Decisão:" e repete a decisão depois da votação.
5. **As variações do texto:** o rótulo "EMENTA." ou nenhum (a manchete é a linha depois do cabeçalho); o cabeçalho
   partido em duas linhas; a decisão sem a linha "ACÓRDÃO" antes, ou continuada num parágrafo que começa em
   minúscula; "à unanimidade" e "por unanimidade de votos"; o dia 1 como "1º/9/2021"; o especial como "RECURSO:
   Especial" e "RECURSOS ESPECIAIS".
6. **O que sai do corpo:** as linhas de publicação (vão para o resumo), o local e a data, as assinaturas e o "Tomaram
   parte no julgamento", com os nomes dos conselheiros. Do cabeçalho saem o nome das partes (fica o papel), a inscrição
   estadual e os advogados, e do texto, o nome de pessoa (D-TATMS-12, `kit::pessoais`).
7. **Os números que faltam:** o 75/2024 e o 348/2025 não saíram no DOE.

## Guardas e transporte

- A rodada lê tudo antes de gravar e junta numa lista o que não reconheceu: a linha fora de um acórdão (antes do 1º
  cabeçalho, ou a publicação sem acórdão depois), o acórdão sem o "Vistos…" ou sem a manchete, o tipo de recurso
  desconhecido, a página de ano sem acórdão (salvo a do ano mais novo) ou com mais de 5 números faltando (se o site
  passar a paginar o conteúdo), duas versões diferentes do mesmo acórdão com a mesma data, as súmulas que não se leem.
  Com a lista não vazia, nada é gravado. O menu sem um dos anos de 2020 em diante para a rodada antes das páginas.
- **Todas as páginas vão à rede em toda rodada** (o menu, os 7 anos e o PDF: 9 pedidos, ~13 MB); o cache
  (`data/ms/raw/cache/acordaos/`) guarda a última cópia, e o texto já extraído do PDF, para o `--usecache`. O
  documento que já tem `.md` é pulado: a republicação posterior à coleta não chega ao `.md`.
- AuliBot (o UA das FAQs da `ms`), 1 s antes de cada pedido, 3 tentativas (5 e 10 s).
- Testes: 7 acórdãos reais (os nomes das partes, dos advogados e dos conselheiros e os números do processo, do ALIM,
  da inscrição e da OAB trocados por fictícios), o menu, o PDF das súmulas até a 9 e as guardas da rodada. 24 testes;
  39 defeitos reintroduzidos de propósito, todos pegos. Rodado sem rede sobre as 7 páginas e o PDF da medição:
  **2.843 documentos**, 2.826 acórdãos e 17 súmulas; a rodada seguinte não grava nada.
- Pipeline: `auli-scraper-ms acordaos` → `scripts/build-packs.sh ms acordaos`, sem sinopse. No registry, a `ms` tem
  `acordaos` (`tribunal = "TAT"`, `prompts/ms-acordaos.txt`).

<a id="df-acordaos"></a>

# DF acórdãos — os acórdãos do TARF pela consulta da Receita e as súmulas do portal do TARF

**Discovery e implementação:** 24/12/2026. Estudo e decisões D-TARFDF-1..12 (aprovadas em 24/12):
[`docs/ESTUDO-DF-Acordaos.md`](ESTUDO-DF-Acordaos.md), §10. Coleção `acordaos` do `auli-scraper-df`
(`auli-scraper-df acordaos`, fora do `all`): um `.md` por acórdão ou súmula em `data/df/docs/acordaos/`, com o
`## resumo` montado na coleta, sem LLM. A medição de 24/12 tem **4.039 acórdãos de 2020 a 2026** (1.041 da 1ª Câmara,
999 da 2ª e 1.999 do Pleno) e **9 súmulas vigentes**.

## Fonte

A consulta de acórdãos do Tribunal Administrativo de Recursos Fiscais na Receita do DF
(`https://www.receita.fazenda.df.gov.br/aplicacoes/tarf/`), em ColdFusion, o mesmo host dos serviços e das FAQs. A
lista `TelaSaidaListaAcordaos.cfm?FromRec=1&NumeroResultados=1000&TipoRecurso=0&CamaraAcordao=<1|2|P>&NumeroAcordaoAno=<ano>`
traz numa página todos os acórdãos de um órgão e um ano, com a contagem ("de <b>86</b> encontrado(s)") e três links por
linha; a página de cada acórdão, `TelaSaidaAcordao.cfm?Camara=1&Acordao=173&AnoAcordao=2024`, traz o cabeçalho
(`<p>Rótulo : <b>valor</b></p>`), o título, a EMENTA e a DECISÃO, como saíram no DODF. As súmulas vêm da página de
súmulas do portal do TARF (`https://tarf.economia.df.gov.br/jurisprudencia/sumulas`, Liferay), no artigo "Súmulas".

Título (D-TARFDF-4): `Acórdão TARF/DF 1ª Câmara nº 173/2024`, `Acórdão TARF/DF 2ª Câmara nº …`, `Acórdão TARF/DF Pleno
nº 97/2026` (cada órgão numera os seus); `Súmula TARF/DF nº 12/2025`. `ementa` = a manchete em maiúsculas da ementa (o
enunciado, na súmula); `## resumo` = os recursos, quem recorreu, o órgão, o julgamento, a votação e a publicação, a
ementa e a decisão (D-TARFDF-7, D-TARFDF-8); corpo = o cabeçalho, o título, a ementa e a decisão. Link = a página do
acórdão (D-TARFDF-11); a página de súmulas, na súmula. `trilha` vazia.

## As armadilhas

1. **O WAF por impressão TLS:** o host derruba o `ureq` (como nos serviços); tudo vai pelo curl do kit.
2. **O intermediário errado no portal do TARF:** o `tarf.economia.df.gov.br` manda o R12 no lugar do YR2, que emitiu o
   certificado; nem o curl nem o rustls acham a cadeia. O `acordaos.rs` embute o YR2 (válido até 02/09/2028) como
   âncora do `ureq`, como o R36 do AC. Quando o certificado do portal for renovado por outro intermediário, a página de
   súmulas para a rodada: trocar o PEM.
3. **A página repetida:** o acórdão que julga dois ou três recursos juntos vem inteiro uma vez por recurso, e as cópias
   diferem só na linha "Recurso" (6 de 168 na amostra); vira um documento com os recursos listados. Cópias que diferem
   em outra linha são problema.
4. **As partes (D-TARFDF-9):** os nomes de "Recorrentes" e "Recorridas" viram "o contribuinte" ou "a Fazenda Pública
   do Distrito Federal", e a linha "Advogado" sai; ~8% dos acórdãos são pedidos de isenção por deficiência, com o nome
   e a condição de saúde. A recorrida dos embargos e do extraordinário é a câmara ("1.ª Câmara do TARF") e fica. Um
   rótulo de cabeçalho desconhecido sai do corpo, e a rodada avisa. O nome de pessoa física que a ementa ou a decisão
   repetem vira "[NOME OMITIDO]" (31 acórdãos), e a placa de um veículo, "[PLACA OMITIDA]" (4); o nome de empresa fica.
5. **"Provido" depende de quem recorreu:** o cabeçalho não traz a decisão de 1ª instância, e o resultado não é
   traduzido; a 1ª linha do resumo diz quem recorreu ("do contribuinte", "da Fazenda Pública do Distrito Federal").
6. **O que sai:** o menu e o rodapé do site, as assinaturas, o aviso "Somente produzem efeito legais…" e a nota
   "(Publicado no DODF nº …)" do fim da decisão, em maiúsculas ou em minúsculas, antes ou depois do ponto final.
7. **As súmulas:** o grupo do ano ("2. ANO 2023") numa linha própria, a 011/2023 três vezes igual, a situação
   ("CANCELADA", "(Revogada pela …)") na linha do título ou na seguinte, o enunciado no mesmo parágrafo da referência,
   "Data do Julgamento" nas de 2014.

## Guardas e transporte

- A rodada lê tudo antes de gravar e junta numa lista o que não reconheceu: a lista sem a contagem, com menos ou mais
  acórdãos do que anuncia, ou com acórdão de outro órgão ou ano; a lista vazia (salvo no ano corrente); a página sem o
  título, com o título de outro acórdão, sem a ementa, sem a decisão, com texto depois da decisão que não é assinatura
  (mais de 80 caracteres), ou com cópias que diferem fora da linha "Recurso"; a súmula que não se lê, ou a mesma súmula
  com textos diferentes. Com a lista não vazia, nada é gravado.
- **As listas vão à rede em toda rodada** (21 pedidos, um por órgão e ano de 2020 ao ano corrente), e a página de
  súmulas logo depois (1 pedido, antes das páginas dos acórdãos: a falha do outro host para a rodada no começo). A
  página do acórdão só é pedida quando o `.md` dele ainda não está na árvore; o cache
  (`data/df/raw/cache/acordaos/`) guarda o trecho do acórdão (~4 KB, sem o menu) e o trecho das súmulas, e a rodada
  seguinte não volta à rede para a página que já veio. A 1ª coleta é de ~4.060 pedidos (70–100 min).
- AuliBot (`crate::UA`), 1 s antes de cada pedido, 3 tentativas (5 e 10 s).
- Testes: 8 acórdãos reais (os nomes das partes, dos advogados, dos conselheiros e dos procuradores e os números dos
  processos trocados por fictícios), a lista da 2ª Câmara de 2022 com os recorrentes trocados, a lista vazia, o trecho
  das súmulas e as guardas da rodada. 22 testes; 20 defeitos reintroduzidos de propósito, todos pegos. Rodado sem rede
  sobre as 21 listas, as 169 páginas e a página de súmulas da medição: as 169 lidas sem problema e as 9 súmulas; a
  rodada seguinte não grava nada.
- Pipeline: `auli-scraper-df acordaos` → `scripts/build-packs.sh df acordaos`, sem sinopse e **sem restart entre os
  dois** (a pasta nova sem manifesto barra o boot). No registry, a `df` tem `acordaos` (`tribunal = "TARF"`,
  `prompts/df-acordaos.txt`).

<a id="ba-acordaos"></a>

# BA acórdãos — os acórdãos das Câmaras do CONSEF pela listagem de arquivos da SEFAZ

**Discovery e implementação:** 24/12/2026. Estudo e decisões D-CONSEF-1..12 (aprovadas em 24/12):
[`docs/ESTUDO-BA-Acordaos.md`](ESTUDO-BA-Acordaos.md), §10. Coleção `acordaos` do `auli-scraper-ba`
(`auli-scraper-ba acordaos`, fora do `all`): um `.md` por acórdão em `data/ba/docs/acordaos/`, com o `## resumo` montado
na coleta, sem LLM. A listagem de 24/12 tem **5.420 PDFs das Câmaras de 2020 a 2026**, de 5.398 números diferentes. As
Juntas de Julgamento Fiscal, a 1ª instância, ficam de fora.

## Fonte

A listagem `https://mbusca.sefaz.ba.gov.br/CONSEF/index.txt` (~4,9 MB): um CSV do PowerShell, com BOM e CRLF, a 1ª linha
`#TYPE …`, o cabeçalho `"FullName","LastWriteTime"` e uma linha por arquivo, refeito todo dia às 19 h. Cada acórdão é um
PDF (`/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf`), com o texto extraído pelo `pdftotext -layout` do kit. A
pesquisa do site do CONSEF é de um terceiro (`searchbar.org`) e não é usada (D-CONSEF-2).

Título (D-CONSEF-4): `Acórdão CJF nº 0120-11/23` (nº 120 da 1ª Câmara em 2023; o 12 é a 2ª); a retificação, `Acórdão CJF
nº 0037-11/24-A`. `ementa` = a manchete em maiúsculas da ementa; `## resumo` = o resultado do lançamento, o recurso, a
câmara, o julgamento, a votação e a publicação, a ementa e a resolução; corpo = o cabeçalho, a ementa, o relatório, os
votos e a resolução. Link = o PDF. `trilha` vazia.

## As armadilhas

1. **O número tem três testemunhas, e as três erram:** o título, o rodapé de cada página e o nome do arquivo. Vale o do
   título; quando o rodapé e o nome dizem juntos outro número ("0940-11/24" no 0094-11/24), vale o deles. Dois PDFs com
   o mesmo título e o mesmo texto são cópias, mesmo com nomes diferentes (o "A-0261-11.25-VD.pdf" é o 0262-11/25); com
   textos diferentes, o que tem outro número no nome do arquivo, livre, fica com ele. O acórdão com o título de um PDF
   que não baixou espera a próxima rodada: o `.md` gravado com o número do outro não seria corrigido depois. Cada caso é
   um aviso na saída.
2. **A pasta não basta:** 15 acórdãos da 2ª Câmara de 2020 (0073 a 0087-12/20) só estão na pasta das Juntas. Entram os
   PDFs de qualquer pasta de ano com o código 11 ou 12 no nome.
3. **A letra no fim** é quase sempre a retificação, e o resumo diz que é quando o PDF diz ("RETIFICAÇÃO DE ACÓRDÃO"); o
   0216-11/26-A é outro processo com o mesmo número.
4. **O resultado sai da resolução, e só o do lançamento** (D-CONSEF-7): o último "julgou"/"julgar" antes de "Auto de
   Infração" ou "Notificação Fiscal". "Decretar NULA a Decisão recorrida" anula a decisão da Junta, e não a cobrança:
   nesses, e nos prejudicados, o resumo começa por "Decisão:" com as palavras da resolução. Quando ela só
   "modifica a Decisão recorrida que julgou …", o dito pode ser o da Junta ou o da Câmara: vale o que a ementa disser do
   auto, e, sem ele, "Decisão:".
5. **A resolução transcrita:** o relatório e o voto às vezes trazem a resolução da Junta inteira; vale a última do PDF.
6. **O que sai:** o timbre e o rodapé das páginas, as assinaturas depois da data da sessão, os comentários de revisão do
   Word na margem ("Comentado [VC1]: …") e os CPFs e CNPJs (`[CPF 1]` e `[CNPJ 1]`, D-CONSEF-9), pela regra única do
   `auli-anon`. Os nomes também (26/12/2026, estudo §11): a linha da parte e a resolução dizem
   o papel, e o nome de pessoa, a placa, o RG, o e-mail e o telefone saem do texto (`kit::pessoais` e `sem_nomes`).
7. **Os erros de digitação do cabeçalho:** "RECUROS", "RECORRRENTE", "RECURSOS1", "ACÓRDAÕ", "1º/12/2021"; o mês
   "agsoto" e o ano "21023" ficam sem data no resumo.
8. **Os PDFs que não se leem** ficam de fora, com o motivo na saída, em toda rodada: o pedaço solto
   (`A-0226-11.20-VD 14.09.pdf`), o cortado na 1ª página (o 0025-11/23) e a minuta sem número (o 0124-11/23).

## Guardas e transporte

- Param a rodada sem gravar nada: a listagem sem o cabeçalho, com uma linha fora do formato, com menos de 5.000 PDFs das
  Câmaras ou sem a pasta de um ano; 5 PDFs seguidos que não baixam; mais de 2 em 100 sem as marcas do acórdão. O PDF
  isolado que não baixa não impede o resto, a rodada termina em erro, e a seguinte tenta só os que faltam. A listagem
  cujo PDF mais novo tem mais de 60 dias é um aviso.
- **A listagem vai à rede em toda rodada;** cada PDF é pedido uma vez, e o cache (`data/ba/raw/cache/acordaos/`) guarda
  o texto, não o PDF. O PDF sem texto (só imagem; nenhum na amostra) não fica no cache e é pedido de novo a cada rodada.
  A 1ª coleta é de 5.420 PDFs (~3,2 GB, ~4 h 20 min); interrompida, continua do cache.
- AuliBot (`crate::UA`), 1 s antes de cada PDF, o `bytes` das FAQs (com as tentativas dele).
- Testes: 6 acórdãos reais sem o miolo (os nomes das partes, dos conselheiros e dos procuradores, os números dos autos e
  o CPF trocados por fictícios) e 18 linhas da listagem. 36 testes; 59 defeitos reintroduzidos de propósito, todos
  pegos. Rodado sem rede sobre 332 PDFs das Câmaras da medição: 326 acórdãos, 3 PDFs de fora.
- O chat recebe o corpo, e não o `## resumo`: o prompt manda ler o resultado na RESOLUÇÃO.
- Pipeline: `auli-scraper-ba acordaos` → `scripts/build-packs.sh ba acordaos`, sem sinopse e **sem restart entre os
  dois** (a pasta nova sem manifesto barra o boot). O `indice.rs` lê o ano e o número de "0120-11/23" (o "-11" é a
  câmara). No registry, a `ba` tem `acordaos` (`tribunal = "CONSEF"`, `prompts/ba-acordaos.txt`).

<a id="go-acordaos"></a>

# GO acórdãos — os acórdãos do CAT pela busca de decisões e as súmulas do portal da Economia

**Discovery e implementação:** 24 e 25/12/2026. Estudo e decisões D-CATGO-1..12 (propostas, salvo a dos nomes,
D-CATGO-9, aprovada em 25/12/2026): [`docs/ESTUDO-GO-Acordaos.md`](ESTUDO-GO-Acordaos.md), §10. Coleção `acordaos` do
`auli-scraper-go` (`auli-scraper-go acordaos`, fora do `all`): um `.md` por acórdão em `data/go/docs/acordaos/`, com o
`## resumo` montado na coleta, sem LLM. São **9.858 acórdãos** julgados de 07/01/2020 a 07/07/2026 (quase nada depois de
abril), das quatro Câmaras e do Conselho Superior, e as **14 súmulas vigentes**. As sentenças de 1ª instância ficam de
fora.

## Fonte

Tudo sai de `https://www.sefaz.go.gov.br/CAT/Processos/consultarProcesso/000AppBehind.asp`, por GET:
`zion.SystemAction=PautaProcesso.listarProcessos()` com `DataInicial`, `DataFinal`, `Fase=99` e `page` é a lista (30
linhas por página, com o número do acórdão, o processo e a ementa); `PautaProcesso.consultarProcesso()` com
`NumeroProcesso` é a ficha, com uma tabela por julgamento e a decisão. As súmulas são a tabela de
`https://goias.gov.br/economia/sumulas/`.

Título (D-CATGO-5): `Acórdão CAT/GO nº 12/2026` e `Súmula CAT/GO nº 3`. `ementa` = o começo da ementa, em frases
inteiras até 500 caracteres; `## resumo` = o resultado sobre a cobrança, o recurso, o órgão, a votação, a data e a
ementa; corpo = o cabeçalho, a ementa e a decisão, sem os nomes das partes e dos advogados (D-CATGO-9). Link = a ficha,
com um fragmento de texto no número. `trilha` vazia.

## As armadilhas

1. **O número sai até 3 anos depois do julgamento,** e aparece num mês antigo: por isso a lista inteira vai à rede em
   toda rodada. A ficha do cache só serve se traz todos os números que a lista pede.
2. **Os comentários do HTML têm linhas e campos de verdade,** com o mesmo `fReport('')`: saem antes da leitura.
3. **Além da última página, o site repete a última:** só se pede a página que a anterior liga (`fPage(N+1)`).
4. **O voto vencido diz o resultado contrário** ("Vencidos os Conselheiros … e considerar improcedente o auto"), às
   vezes depois de um número com ponto ("Decreto n.º 6.930/09. Vencidos"): sai antes de o resultado ser lido. O estado
   que uma decisão de baixo deu ("a sentença que considerou procedente o auto") só conta quando esta a confirma, mantém
   ou restabelece; anulada ou reformada, não. "Reconhecer a extinção do crédito tributário" (a remissão ou a decadência
   total) é "cobrança extinta" (277), e não improcedência.
5. **"Participaram do julgamento…" vem também no meio da decisão,** uma vez por ponto votado, e em 1 de 83 diz o que
   cada um votou: essa fica.
6. **A data:** com vista ou adiamento, vale a "Data efetiva do Julgamento"; o recorte de 2020 é pela "Data do
   Julgamento", a da busca. A "Data de Publicação na Internet" é a da pauta, e não é gravada.
7. **O campo das partes corta o nome comprido** (a partir de 39 caracteres) e a lista comprida ("… - ."; quem ficou de
   fora dela sai pelas listas da decisão), e a grafia muda de um julgamento para o outro: os nomes que saem do texto são
   os de todos os julgamentos da ficha, e o resto do nome cortado sai junto.
8. **Na tabela das súmulas,** a cancelada (a 9) só se conhece pelo "CANCELADA" depois do link do extrato.
9. **A ordem dos julgados do mesmo dia muda a cada pedido:** um acórdão sai em duas páginas, e outro, em nenhuma (115
   das 9.867 linhas na 1ª coleta). O mês com linha repetida é lido de novo, até 8 vezes, até a conta fechar.
10. **3 números têm o ano errado** (2027 e 2029, para acórdãos de 2024 e 2025) e ficam de fora, também quando esse ano
    chegar.
11. **O 1013/2020 e o 1014/2020 são hoje a aprovação das Súmulas 3 e 4:** o CAT deu os mesmos números, com 4 algarismos,
    às duas, e ficou o que a lista traz primeiro. Os acórdãos "01013/20" e "01014/20" estão de fora: para trocar,
    `donos` tem de preferir o número de 5 algarismos, os dois `.md` têm de sair, e falta baixar a ficha do 01014/20.

## Guardas e transporte

- Um registro com problema não para a rodada: o número em dois processos, a ficha sem o número da lista e o acórdão sem
  ementa ou decisão são listados como "fora". O mês com salto na numeração das linhas, a página que não se reconhece e a
  ficha que não vem são falhas: o resto é gravado, e a rodada termina em erro, para rodar de novo. 5 falhas seguidas
  param os pedidos (na lista, sem gravar nada). O `.md` cujo número saiu da fonte é avisado, e fica. O mês que veio
  vazio também é avisado. A ficha do cache só serve inteira e com a ementa e a decisão do acórdão pedido.
- AuliBot (`crate::faqs::UA`), 2 s antes de cada pedido, 4 tentativas com 30 s, 1 e 2 min de espera (o servidor já deu
  503 a buscas pesadas). O `ureq` completa o TLS dos dois hosts.
- A 1ª coleta (25 e 26/12/2026) leu 744 páginas de lista (9.867 linhas) e 8.259 fichas em ~6 h: 9.858 acórdãos, as 14
  súmulas e 9 registros de fora (os 3 da armadilha 10, os 2 da 11, 2 pedidos de restituição numerados à parte, o
  601/2020, sem a decisão, e o 1068/2020, sem a ementa). Interrompida, continua do cache.
- Testes: uma lista, uma ficha com 6 julgamentos e a tabela das súmulas, reduzidas, com nomes, processos e números
  fictícios. 21 testes; 87 defeitos reintroduzidos de propósito (27 na revisão, 28 na conferência da coleta), todos
  pegos. A coleta inteira foi conferida: 8.212 com o resultado traduzido e 1.646 com as palavras da decisão. Rodado sem
  rede sobre os 28 meses e as 64 fichas da medição: 3.049 acórdãos na lista e 83 nas fichas, 72 com o resultado
  traduzido, os 83 conferidos com a decisão, e nenhum nome das 66 pessoas das partes e dos 75 advogados no texto.
- O chat recebe o corpo, e não o `## resumo`: o prompt manda ler o resultado na DECISÃO.
- Pipeline: `auli-scraper-go acordaos` → `scripts/build-packs.sh go acordaos`, sem sinopse e **sem restart entre os
  dois** (a pasta nova sem manifesto barra o boot).

<a id="se-consultas-acordaos"></a>

# SE consultas e acórdãos — os pareceres da SEFAZ e os acórdãos do CONTRIB nas bibliotecas do SharePoint

**Discovery e implementação:** 24 e 25/12/2026. Estudo e decisões D-CCSE-1..12 e D-SECON-1..10 (propostas, salvo as dos
nomes de pessoa, aprovadas em 25/12/2026): [`docs/ESTUDO-SE-Consultas-Acordaos.md`](ESTUDO-SE-Consultas-Acordaos.md),
§10. Coleções `acordaos` e `consultas` do `auli-scraper-se`, fora do `all`. De 2020 em diante: **6.655 acórdãos** em
6.665 PDFs e **128 pareceres** em 140 PDFs.

## Fonte

`https://legislacaoonline.sefaz.se.gov.br`, SharePoint 2013 aberto. Duas bibliotecas, "Conselho de Contribuinte" e
"Pareceres Tributrios" (o endereço é assim), na visão plana `Forms/AllItems.aspx?RootFolder=*`, só PDFs, por ID
decrescente, 30 por página.

Títulos: `Acórdão CONTRIB/SE nº 202530041` (o ano, a série e a ordem; a série 1 é a 1ª Câmara, a 2 é a 2ª, e a 3 é o
Pleno com a 3ª Câmara) e `Parecer Consultivo SEFAZ/SE nº 13/2026` (há também Normativo e Deliberativo, com numeração
própria). Link = o PDF. `trilha` = vazia nos acórdãos e os assuntos (as pastas) nos pareceres.

## As armadilhas

1. **O voto publicado nem sempre venceu** (D-CCSE-7): em 316 dos 6.655 a ementa e o voto propõem um resultado, e a
   certidão decide outro. Vale a certidão, e a ementa, o resumo e o corpo avisam.
2. **"Negar provimento" não diz quem ganhou:** no reexame necessário quer dizer cobrança cancelada. O resultado sai do
   que a certidão diz do auto, e "nulidade da decisão" não é a do auto.
3. **O voto conta o voto dos outros** ("que votou pela improcedência"): o resultado depois de "que" não conta.
4. **A coluna do número erra:** a lista repete o 202020005 onde o PDF diz 202020019. Vale o PDF. O nome do arquivo é o
   número do auto, que se repete.
5. **Há acórdão sem ementa** (83 em 6.655): a `ementa` diz isso e traz a decisão.
6. **A próxima página** é a do link com o `p_ID` da última linha; a página traz também o da anterior.
7. **O mesmo parecer em dois assuntos** (12): fica a cópia que esconde o consulente, e depois a de ID maior.
8. **O anonimato dos pareceres falha:** inscrição estadual, OAB e e-mail particular viram "[...]", o CPF e o CNPJ,
   `[CPF 1]` e `[CNPJ 1]`, e o nome de pessoa, "[NOME OMITIDO]". O nome de empresa solto não se acha por regra: a rodada mostra os trechos dos documentos
   novos, para conferir.
9. **O nome das partes não é gravado** (D-CCSE-9, aprovada pelo mantenedor em 25/12/2026): a certidão diz "o
   contribuinte" e "a Fazenda Pública Estadual", e o nome de pessoa e a placa no texto viram "[NOME OMITIDO]" e "[PLACA
   OMITIDA]" (`kit::pessoais`). A linha da parte traz um nome só: a de empresa não vai ao kit, que o partiria no "e"; a
   de firma individual vai também sem o ramo. Os parentes e os donos dos bens ("sua tia Fulana de Tal", "o falecimento
   de", "a doação feita por") são regra do crate, e também o e-mail (o do Estado fica), o telefone e o endereço da casa.
10. **O `parecer-174.pdf`** é de 2013, embora a lista diga 2025: fica de fora em toda rodada.

## Guardas e transporte

- Param a rodada sem gravar nada: uma página da lista sem linhas ou fora da ordem dos IDs; menos de 6.500 acórdãos ou de
  135 pareceres na lista; 5 PDFs seguidos que não baixam; mais de 2% dos acórdãos sem leitura. O PDF isolado que não
  baixa fica para a rodada seguinte.
- **A lista vai à rede em toda rodada** e só é guardada no cache (`lista.html`, um TSV) quando chega ao fim. A dos
  acórdãos para na 1ª página em que todos os IDs já estão nela.
- A 1ª coleta (26/12/2026) leu 6.659 PDFs em ~2 h 40 min: 4 repetem o número de outro. Ficam de fora em toda rodada 6
  acórdãos: 3 PDFs só com o voto, sem número, e 3 de 2012 a 2015, no modelo antigo. Em 41 a certidão não diz o resultado
  do auto (o resumo repete a decisão).
- 1 s antes de cada pedido, 3 tentativas. UA AuliBot (`crate::UA`); os serviços da SE seguem com o de navegador, por legado.
- Testes: 39 no crate, 3 exemplos com nomes e números fictícios; 110 defeitos reintroduzidos (41 do autor, 33 da revisão
  e 36 da conferência), todos pegos. A coleta inteira foi conferida com os PDFs.
- Pipeline: `auli-scraper-se consultas` → `auli-collections se sinopse` → `scripts/build-packs.sh se consultas`;
  `auli-scraper-se acordaos` → `scripts/build-packs.sh se acordaos`. **Sem restart entre a coleta e o pack.**

<a id="pb-acordaos"></a>

# PB acórdãos — os acórdãos do CRF-PB pela Legislação da SEFAZ e as 4 súmulas

**Discovery e implementação:** 24 e 25/12/2026. Estudo e decisões D-CRFPB-1..12 (propostas, salvo a dos nomes,
D-CRFPB-9, aprovada em 25/12/2026): [`docs/ESTUDO-PB-Consultas-Acordaos.md`](ESTUDO-PB-Consultas-Acordaos.md), §10.
Coleção `acordaos` do `auli-scraper-pb` (`auli-scraper-pb acordaos`, fora do `all`): um `.md` por acórdão em
`data/pb/docs/acordaos/`, com o `## resumo` montado na coleta, sem LLM. A coleta de 26/12/2026 tem **4.423 acórdãos** de
2020 em diante, do Tribunal Pleno e das duas Câmaras, e as **4 súmulas** ratificadas em 2019; dos 4.433 da listagem, 10
ficam fora (abaixo). As consultas da SEFAZ-PB estão atrás de login e não são coletadas (D-PBCON-1).

## Fonte

`https://www.sefaz.pb.gov.br/legislacao/58-acordaos/<id>-ac-<ano>?format=feed&type=rss&start=<20n>` é a listagem de um
ano, até a página sem `<item>`; o `<id>` de cada pasta sai do menu de `/search-legislacao`. A página do artigo traz o
acórdão inteiro (quase todos os de 2020) ou o PDF. As súmulas foram transcritas do Diário Oficial Eletrônico da SEFAZ nº
950, de 19/11/2019, e o link delas é a página da Portaria nº 00311/2019/SEFAZ, que não traz o anexo.

Título (D-CRFPB-5): `Acórdão CRF/PB nº 505/2026` e `Súmula CRF/PB nº 3`. `ementa` = a manchete em maiúsculas;
`## resumo` = o resultado sobre a cobrança, o recurso, a câmara, a data da sessão e a votação, os parágrafos da ementa e
a decisão; corpo = o cabeçalho, a ementa, a decisão, o relatório e o voto. Link = a página do artigo. `trilha` vazia.

Nomes (D-CRFPB-9, a regra do DF): a linha da parte diz o papel, a do advogado sai, e no texto a pessoa vira "[NOME
OMITIDO]", a placa, "[PLACA OMITIDA]", o CPF e o CNPJ, `[CPF 1]` e `[CNPJ 1]`, o e-mail, "[e-mail omitido]", e o telefone, "[telefone
omitido]". A empresa, os conselheiros, os auditores e os julgadores ficam. São 5.759 nomes em 1.511 acórdãos e 62
telefones em 42. Também saem o nome da parte escrito com outra grafia e o do empresário individual na tela do cadastro
colada no acórdão. Escapam o primeiro nome solto depois de "Sr.", em cerca de 20 acórdãos, uma dezena de nomes inteiros
que nada apresenta como pessoa e a firma individual citada como empresa (estudo, §10).

## As armadilhas

1. **O PDF está em dois lugares:** até novembro de 2026, no anexo do Joomla (`/attachments/article/<id>/`, com espaço e
   acento crus no `href`); desde dezembro, num link no texto para `/images/anexos/`, já codificado.
2. **O número da listagem vale mais que o do PDF**, porque a série é quase sem buracos; a exceção é o "90398/2022", sem
   vizinho na série, que é o 398/2022. Cada divergência é um aviso.
3. **A pasta do ano não diz o ano:** 68 entradas estão na de outro ano, e a ordem não é a da postagem. Por isso a
   listagem vai inteira à rede.
4. **30 números estão em dois ou três artigos:** vale o de id maior. O `.md` já gravado não muda, e a rodada avisa.
5. **"Provimento" fala do recurso, não da cobrança.** O resultado é o que a decisão diz do auto de infração. O "julgou
   …" é o da decisão recorrida, e só vale quando ela foi mantida: "alterar, quanto aos valores, a decisão que julgou …"
   (8 de 82) se resolve pela manchete, e "declarar nula a decisão que julgou …" fica sem tradução. O agravo fica sempre
   sem ela: só decide se o recurso veio no prazo.
6. **A decisão pode ser a de outro processo** (o 200/2021): quando a manchete ou o voto dizem outro resultado, o resumo
   só repete a decisão, e a rodada avisa. O mesmo quando o voto é sobre o auto de infração de outra empresa (o
   270/2020). Só o número do auto diferente é aviso, e não cala o resultado (o 81/2020, com o relatório de outro auto do
   mesmo contribuinte).
7. **A moldura das páginas** já teve 4 endereços: sai o que se repete nas pontas de 6 em cada 10 páginas e, nos 7
   acórdãos que juntam páginas de dois modelos, o que tem a forma dela. O carimbo da assinatura digital, com nome e CPF,
   cai no meio da página e tem regra própria.
8. **O número do processo também tem 11 dígitos** e pode passar no teste do CPF: a máscara do kit o deixa.
9. **O voto divergente vem antes do "RELATÓRIO"** do relator vencido, com o título "RELATÓRIO DIVERGENTE", "VOTO
   DIVERGENTE" ou só "VOTO" (18 acórdãos, até 61 mil caracteres): o texto começa no primeiro título de relatório ou de
   voto.
10. **O cabeçalho troca o recorrente e a recorrida** em cerca de 60: vale o recurso que a decisão nomeia, quando a
    manchete não confirma o do cabeçalho.
11. **O artigo do 322/2021 traz o PDF do 321/2021** e fica fora (`ARQUIVO_TROCADO`). **O 443/2020 traz a decisão do
    442/2020** com o voto de outra empresa, e também fica: o texto sem o número do processo só entra, com o do título da
    listagem, se a decisão e o voto citam o mesmo auto de infração.
12. **O voto transcreve cabeçalhos de outros acórdãos**, com a parte e o advogado deles: a regra dos nomes lê todas as
    linhas de parte do texto, e não só as do alto, mas não o parágrafo inteiro que começa com "Recorrida:".
13. **O relatório vem sem título em 22**, e o primeiro título é o "VOTO": o texto começa depois do cabeçalho e da cópia
    dele.
14. **O cabeçalho pode ser o modelo de outra câmara** (22 acórdãos): vale a que a linha da sessão e a do "Participaram
    do presente julgamento" dizem as duas, menos quando o cabeçalho diz "Tribunal Pleno".
15. **O órgão da Fazenda na linha da parte** é digitado de muitas formas ("GER. EXECUTIVA", "GERENÊNCIA DXECUTIVA"), e o
    rótulo pode vir errado, repetido ou no meio da linha de outro campo. As impugnações à exclusão do Simples têm
    "Impugnante" e "Impugnada". Em 5 embargos a parte é o auditor que autuou, e a linha diz "o autuante".

## Guardas e transporte

- Param sem gravar nada: o menu sem a pasta de um ano já passado, a pasta vazia, a página que não é o RSS, menos de
  4.400 números, mais de 2% do acervo (e mais de 3) sem as marcas do acórdão. Com 5 acórdãos seguidos que não baixam, a
  rodada não pede os outros, grava os lidos e termina em erro. O que não se lê é listado com o motivo e volta na rodada
  seguinte, como o que não baixou; o original fica no cache com `#recusado` no endereço, e só o `--usecache` o lê.
- O artigo que aparece em duas páginas da mesma pasta vira aviso: a ordem mudou durante a leitura, e é preciso rodar de
  novo.
- AuliBot (`crate::UA`), 1 s antes de cada pedido, 3 tentativas. O `ureq` já lia este host nas FAQs.
- O cache guarda o texto do PDF ou o miolo da página, sob o endereço do artigo: o nome do PDF traz o nome da parte.
- As rodadas de 26/12: a 1ª deixou 82 fora (77 sem uma das marcas e 5 que não baixaram); as seguintes, com a rede,
  trouxeram 50; e a releitura do cache, com as formas novas (o número do processo, a linha do relator e a decisão
  escritos de outro jeito), mais 23.
- Os 10 de fora: 8 sem texto e sem PDF na origem (210 e 214/2021, 382 e 481/2022, 153/2023, 55/2024, 372/2025 e
  442/2026; o 481/2022 e o 442/2026 têm um anexo em Word, que o coletor não lê), e, de propósito, o 322/2021 e o
  443/2020 (armadilha 11). Voltam em toda rodada, listados com o motivo: não é falha.
- Resultado: 2.296 mantida em parte, 839 mantida, 489 cancelada, 361 anulada, e 438 só com a decisão, 16 deles com o
  aviso de divergência.
- Testes: 54 no módulo (79 no crate), com 5 fixtures reduzidas, de nomes e números fictícios; 265 defeitos
  reintroduzidos de propósito, todos pegos (13 deles só depois de um caso de teste novo), menos 2, em código que não
  fazia nada e saiu.
- O chat recebe o corpo, e não o `## resumo`: o prompt manda ler o resultado na decisão, e diz que os nomes foram
  tirados.
- Pipeline: `auli-scraper-pb acordaos` → `scripts/build-packs.sh pb acordaos`, sem sinopse e **sem restart entre os
  dois** (a pasta nova sem manifesto barra o boot).

<a id="pi-acordaos"></a>

# PI acórdãos e consultas — o TARF/PI e os pareceres da UNATRI pela busca do Portal da Legislação

**Discovery e implementação:** 25/12/2026. Estudo e decisões D-TARFPI-1..12 e D-PICON-1..8 (propostas, salvo a dos
nomes, D-TARFPI-8, aprovada em 25/12/2026): [`docs/ESTUDO-PI-Consultas-Acordaos.md`](ESTUDO-PI-Consultas-Acordaos.md),
§10. Coleções `acordaos` e `consultas` do `auli-scraper-pi` (comandos `acordaos` e `consultas`, fora do `all`). São
**2.148 acórdãos** de 2020 a 2026 (2.177 entradas na lista, de 2.149 julgamentos) e **82 pareceres**, de 2022 a
22/01/2025.

## Fonte

A busca `https://portaldalegislacao.sefaz.pi.gov.br/vivisimo/cgi-bin/query-meta`, com
`query=tipo:Acórdão AND data_publicacao:[2020-01-01..2020-04-30]` (ou `tipo:Consulta`) e os parâmetros `num=200` e
`render.list-show=200` juntos, que põem até 200 resultados numa página. Cada resultado tem o título com a parte, a data,
a ementa e o endereço do PDF (`…/ARQUIVO_PRINCIPAL_LEGISLACAO/<pasta>/…`). A API JSON do portal pede credencial (401) e
não é usada.

Títulos: `Acórdão TARF/PI nº 159/2020` e `Parecer UNATRI nº 263/2023`. Acórdão: `ementa` = os temas até o item "I.";
`## resumo` = o resultado sobre a cobrança, o recurso, o órgão, a sessão, a votação e a ementa inteira; corpo = da
identificação do processo à decisão. Parecer: `ementa` = o "ASSUNTO:"; corpo = do número ao "É o parecer."; `## resumo`
= a sinopse. Link = o PDF; na decisão sem arquivo (19), ou com o nome de uma pessoa no endereço (466), a busca pelo
número.

## As armadilhas

1. **O teto é de 200 por consulta**, mesmo paginando, e sem aviso: a janela que não mostra o que diz ter é partida.
2. **O número vem do PDF**, conferido com a lista (o "346/2023" de uma entrada é o 405/2023). A exceção é o número do
   PDF que já é de outro julgamento na lista, ou de antes de 2020: vale o da lista. Cada caso é um aviso.
3. **28 números têm duas entradas do mesmo julgamento** (cópias; vale a que tem texto) e **um tem dois julgamentos** (o
   213/2024): os dois entram, e o mais novo leva o órgão no título.
4. **"Provido" não é o resultado:** ele sai do que a ementa (ou a decisão) diz do auto de infração. "Reformar a Decisão
   de Primeira Instância que considerou o Auto PROCEDENTE" não diz o resultado novo: o resumo repete as palavras. O
   mesmo em 4 acórdãos que se contradizem ("Recurso Voluntário não provido … Auto de Infração IMPROCEDENTE") e em 3 que
   dizem "PROCEDENTE EM PARTE" e mandam o processo a novo julgamento (do 242 ao 244/2023). O leitor só aceita as formas
   conhecidas; frase nova cai em "Decisão:", com as palavras do tribunal.
5. **PDFs em imagem (25) e decisões sem arquivo (19):** entram só com a ementa e a data da lista, com aviso no corpo. O
   PDF em imagem pode ter a assinatura digital em texto, com CPF: por isso o corte é por caracteres por página (300), e
   não por "vazio".
6. **O campo "RECORRENTE" erra**, também no recurso de revista: o resumo não diz quem recorreu, e o prompt manda
   conferir no relatório.
7. **O nome das partes não é gravado** (D-TARFPI-8, a regra do DF, com o `auli_scraper_kit::pessoais`): as linhas das
   partes dizem o papel, sem advogado, CNPJ, inscrição e endereço; o nome de pessoa repetido no texto vira "[NOME
   OMITIDO]", e a placa, "[PLACA OMITIDA]". A empresa com LTDA ou S/A que se chama "FULANO E SICRANO" não é uma pessoa:
   o crate decide isso antes de chamar o kit. O endereço do PDF traz o nome da parte: com o nome de uma pessoa, o link é
   a busca.
8. **O que mais sai:** o cabeçalho e o número das páginas (também no meio da decisão), a página de formulário que vem
   antes de um acórdão, os participantes, as assinaturas e os CPFs e CNPJs (`[CPF 1]` e
   `[CNPJ 1]`).
9. **Os pareceres já escondem o consulente;** o nome e a inscrição que escaparam em 2, e o número do processo em 2,
   viram "XXXX".
10. **A forma varia** (25 acórdãos): a ementa sem o rótulo ou com "I. EMENTA:", o número escrito "149/25" ou "258//2021"
    e o relatório sem o título. O leitor aceita as quatro.

## Guardas e transporte

- Param a rodada sem gravar nada: a página que não é da busca; a soma das janelas diferente do total do período, ou
  menor que 2.100; 5 PDFs seguidos que não baixam; mais de 5 em 100 acórdãos sem as marcas; menos de 80 pareceres.
- Não param, mas avisam: o PDF que não baixou, ou que veio cortado (sem `%%EOF`: não vai para o cache); o resultado
  repetido na lista; o número com dois julgamentos.
- A 1ª coleta (26/12/2026) levou ~1 h. Fica de fora em toda rodada só o 345/2021: o PDF não diz o número.
- A lista vai à rede em toda rodada (24 pedidos nos acórdãos e 1 nas consultas, ~8 MB). Cada PDF é pedido uma vez.
- AuliBot (`crate::UA`), 1 s antes de cada pedido, 3 tentativas. PDF de até 100 MB (o maior da medição tem 19).
- Testes: 50, com 26 defeitos reintroduzidos de propósito na escrita, 24 na revisão e 10 na conferência. Rodado sem rede
  sobre a lista inteira, 139 PDFs de acórdão e os 82 de parecer.
- O chat recebe o corpo, e não o `## resumo`: o prompt manda ler o resultado na ementa e na DECISÃO.
- Pipeline: `auli-scraper-pi acordaos` → `scripts/build-packs.sh pi acordaos`; `auli-scraper-pi consultas` →
  `auli-collections pi sinopse` → `scripts/build-packs.sh pi consultas`. Sem restart entre a coleta e o pack.

<a id="ro-acordaos"></a>

# RO acórdãos — os acórdãos do TATE pelos arquivos anuais e pelos posts do WordPress, as súmulas e os enunciados

**Discovery e implementação:** 24 e 25/12/2026. Estudo e decisões D-TATERO-1..12 (propostas, salvo a dos nomes,
D-TATERO-12, aprovada em 25/12/2026): [`docs/ESTUDO-RO-Consultas-Acordaos.md`](ESTUDO-RO-Consultas-Acordaos.md), §10.
Coleção `acordaos` do `auli-scraper-ro` (`auli-scraper-ro acordaos`, fora do `all`): um `.md` por acórdão em
`data/ro/docs/acordaos/`, com o `## resumo` montado na coleta, sem LLM. São **4.121 acórdãos** de 2020 a julho de 2026
(4.006 com a folha e 115 de PDF escaneado, só com a ementa da lista) e **17 súmulas e enunciados**. A 1ª instância, que
está nos mesmos posts, fica de fora.

## Fonte

- `…/wp-json/wp/v2/pages?slug=consultar-ementas,sumulas-do-tate-ro,enunciados-tate-ro` traz os links dos 4 arquivos
  anuais (`2020-EMENTAS.docx`, `2021-EMENTAS.docx`, `EMENTAS-2022.pdf`, `2023-EMENTAS-6.pdf`) e dos 17 PDFs.
- `…/wp-json/wp/v2/posts?per_page=100&offset=<n>` traz os posts inteiros, uma tabela por mês e instância: processo,
  ementa curta e link do PDF. O órgão sai da categoria, e o mês, do título.

Título (D-TATERO-4): `Acórdão TATE/RO 1ª Câmara nº 246/2020`; no número repetido, `… nº 224/2022 (PAT 20182900100001)`;
no escaneado, `Acórdão TATE/RO – PAT nº 20192900400001 (sessão de 09/2025)`. `ementa` = a manchete em maiúsculas;
`## resumo` = o resultado sobre a cobrança, o recurso, o órgão, a data, a votação e os valores, a ementa e a decisão;
corpo = o cabeçalho, o relatório e o voto quando há, a ementa e a decisão. Link = o PDF do caso ou, sem ele, o arquivo
do ano, com `#page=` no PDF. `trilha` vazia.

## As armadilhas

1. **O Word declara uma numeração `none`,** que o `kit::docx` recusa: o coletor apaga o número desses níveis antes de
   ler.
2. **Uma folha do Word tem os rótulos do cabeçalho todos numa célula** ("PROCESSO RECURSO RECORRENTE …"). Sem reconhecer
   esse começo, ela se junta à anterior, e o carimbo de retirada de pauta de uma leva a outra.
3. **90 folhas não foram julgadas** ("RETIRADO DE PAUTA", "JULGAMENTO SUSPENSO", número XXX), e o número delas quase
   sempre foi para outro caso. O carimbo é uma caixa de texto no Word e uma linha solta no PDF.
4. **O número se repete** em casos diferentes, por erro de digitação da câmara ou do ano. O primeiro pela data da sessão
   fica sem o processo. O título já gravado não muda de dono.
5. **"Provido" fala do recurso, não da cobrança.** Vale o termo mantido ou o segundo da reforma. Em 7 folhas a decisão e
   a ementa divergem: o resumo não traduz, e a rodada avisa.
6. **No PDF vale a última folha:** o voto transcreve outros acórdãos, também com "Vistos, relatados". Em alguns a folha
   vem na frente do voto.
7. **O "Termo de assinatura do acórdão" tem outro número e outra data:** a página inteira sai.
8. **O TATE troca os PDFs de nome** ("…-MASCARADO.pdf"): o cache é pelo (processo, órgão, mês), e não pelo endereço.
9. **O processo escrito na lista não é sempre o do arquivo** (23 linhas): vale o do nome do arquivo.
10. **A linha "RECURSO" às vezes diz outro recurso** (36 folhas): quando a decisão e a ementa concordam noutro, vale o
    delas. Quando as duas divergem na votação (40), o resumo não a diz.
11. **A data da sessão vem sem um "de" ou com uma letra a mais** em 18 folhas ("10 fevereiro de 2020").
12. **O nome da parte está também no voto,** no cabeçalho que ele repete e nos acórdãos que transcreve, às vezes com a
    letra trocada ("RECORRIDÁ :"): essas linhas dizem só o papel.
13. **A Súmula 1 está numa página do Diário em 3 colunas,** e as de 2021 em diante não têm a data antes da assinatura: o
    texto acaba nas aspas.

## Os nomes

Os das partes não são gravados, nem de pessoa nem de empresa (D-TATERO-12, aprovada em 25/12/2026, como a D-TARFDF-9): o
cabeçalho diz "o contribuinte", "o responsável solidário" ou "a Fazenda Pública Estadual". O de pessoa no resto do texto
vira "[NOME OMITIDO]", e a placa, "[PLACA OMITIDA]" (`kit::pessoais`). Ficam o de empresa no meio do texto e o de quem
julga. O e-mail e o telefone saem também. Na 1ª coleta: 1.017 nomes em 239 documentos e 35 placas em 13; restam nomes em
cerca de 20, sem nada que os apresente.

## Guardas e transporte

- Param sem gravar nada: arquivo anual ausente ou com poucas folhas (550, 940, 930 e 630), menos de 950 casos de 2024 em
  diante, menos de 17 súmulas e enunciados, 5 PDFs seguidos que não baixam, mais de 2% sem as marcas do acórdão. O que
  não se lê é listado com o motivo; o que não baixou volta na rodada seguinte, e a rodada termina em erro.
- AuliBot (`ro::USER_AGENT`), 1 s antes de cada pedido, 3 tentativas. O `ureq` lê o host (conferido em 25/12/2026).
- A 1ª coleta (26/12/2026) levou ~50 min, com 4 casos de fora: um de abril de 2026, que a lista traz sem PDF, um PDF só
  com o voto e dois com a folha completa e o número por preencher (PAT 20222906300669 e 20232700200050). Interrompida,
  continua do cache. O PDF que dá 404 não fica no cache: 3 folhas de abril de 2023 (101, 102 e 103/2023 da 1ª Câmara)
  somem de uma árvore refeita com `--usecache`.
- O chat recebe o corpo, e não o `## resumo`: o prompt manda ler o resultado na decisão.
- Pipeline: `auli-scraper-ro acordaos` → `scripts/build-packs.sh ro acordaos`, sem sinopse e **sem restart entre os
  dois** (a pasta nova sem manifesto barra o boot).

<a id="ro-consultas"></a>

# RO consultas — os pareceres da GETRI pela busca de legislação da SEFIN

**Discovery e implementação:** 24 e 25/12/2026. O mesmo [estudo](ESTUDO-RO-Consultas-Acordaos.md), decisões D-ROCON-1..9
(propostas). Coleção `consultas` do `auli-scraper-ro` (`auli-scraper-ro consultas`, fora do `all`): **19 pareceres** de
2020 em diante, 18 com o texto.

## Fonte

A lista é `GET https://legislacao.sefin.ro.gov.br/pesquisar_lei` com `categories=128,124,121` (Pareceres, Pareceres
Normativos, Informações Fiscais) e os anos um a um, de 2020 a 2035; o texto é `GET /pesquisar_detalhe_lei/<lei>`, campo
`texto_html`. Título `Parecer GETRI nº 26/2024` ou `Parecer Normativo GETRI nº 46/2026`, do campo `identificador`,
conferido com o número do texto. `ementa` = o campo `titulo`. Corpo = o número e a data, o "Assunto" do cabeçalho quando
há, e o texto da "EMENTA" ou do "RELATÓRIO" até o local e a data. Link = `/normas/<lei>`.

## As armadilhas

1. **Os PDFs do portal antigo mostram os nomes que a API esconde** com `***`: não são usados nem linkados.
2. **`publicacao` é o dia em que o texto entrou no sistema**; a data é a do fim do texto ou, sem ela, `publicacaodoe`.
3. **O 348/2020 só tem a ementa na API:** entra com um aviso. O texto vazio de qualquer outro é erro, e o parecer volta
   na rodada seguinte (o cache só vale no `--usecache`).

Guardas: a lista com menos de 15 ou menor que o `total_count` para a rodada; o texto de outro parecer fica de fora, com
o motivo. 20 pedidos na 1ª vez. Pipeline: `auli-scraper-ro consultas` → `auli-collections ro sinopse` →
`scripts/build-packs.sh ro consultas`, sem restart no meio.

Testes das duas: 55, com 2 fixtures reduzidas, de nomes e números fictícios; 100 defeitos reintroduzidos de propósito,
todos pegos (7 só depois de o teste melhorar).

<a id="am-acordaos"></a>

# AM acórdãos — os acórdãos do CRF-AM pela Consulta de Decisões

**Discovery e implementação:** 24 e 25/12/2026. Estudo e decisões D-CRFAM-1..12 (propostas, salvo a dos nomes,
D-CRFAM-10, aprovada em 25/12/2026): [`docs/ESTUDO-AM-Consultas-Acordaos.md`](ESTUDO-AM-Consultas-Acordaos.md), §10.
Coleção `acordaos` do `auli-scraper-am` (`auli-scraper-am acordaos`, fora do `all`): um `.md` por acórdão em
`data/am/docs/acordaos/`, com o `## resumo` montado na coleta, sem LLM. São **882 acórdãos** de agosto de 2020 a outubro
de 2026, das três Câmaras e do Pleno. Os 12 do começo de 2020 que só estão no sistema antigo ficam de fora (D-CRFAM-2).

## Fonte

`POST https://sistemas.sefaz.am.gov.br/crf/rest/site/decisoes`, em formulário, com `draw`, `start`, `length=100`,
`ordem=recentes` e `dtSessaoInicio=20200101`; sem o `draw`, a API responde 400. Cada linha traz o número
("068/2026-1ªC"), o código verificador, o processo, a interessada, o recurso, o relator, a sessão e a ementa, cortada em
600 caracteres. O PDF está em `/crf/consultas/decisao/documento/<código verificador>`, sem login.

Título (D-CRFAM-5): `Acórdão CRF/AM 1ª Câmara nº 68/2026`, `Acórdão CRF/AM Pleno nº 5/2021`. `ementa` = a do PDF;
`## resumo` = o resultado, o recurso, o processo, o órgão, a sessão e a votação, e a ementa; corpo = o cabeçalho, a
ementa, o relatório, o voto e a decisão, sem os nomes das partes (D-CRFAM-10). Link = o PDF. `trilha` vazia.

## As armadilhas

1. **O PDF parte as palavras depois da letra C** ("C ONHEC IDO"). O vão falso tem menos de 0,7 do vão comum da linha; o
   de verdade ("LC 19/97"), 0,8 ou mais. Só o `-bbox-layout` dá a posição.
2. **A assinatura digital está na vertical, na margem,** e os modos de texto do `pdftotext` a põem no meio das frases.
   Sai pela altura da linha.
3. **O rodapé já mudou de texto duas vezes.** Sai pela posição (abaixo de 0,87 da altura da página), e não pelas
   palavras: a lista de palavras deixava passar o "Manaus-AM" sozinho de 2026.
4. **"Provido" fala do recurso, não da cobrança.** O recurso de ofício provido ora mantém, ora cancela. Vale o "julgar
   improcedente a ação fiscal" da decisão.
5. **O fim do voto pode contradizer a decisão** (o 39/2022 da 1ª Câmara): vale a decisão, que a ementa confirma. Quando
   a ementa diz outro resultado (o 27/2024 e o 61/2022 da 1ª Câmara), o resumo repete a decisão, sem traduzir.
6. **O 27/2024 do Pleno não tem a decisão:** a fonte repetiu o voto no lugar dela. O resultado sai da ementa, com aviso.
7. **Alguns PDFs são imagem** (35 de 882): entram com os campos e a ementa da lista, e o texto diz isso.
8. **A tabela com letras espaçadas** (o 1/2026 do Pleno) sai com as colunas misturadas.
9. **"Nulo, sem prejuízo do refazimento"** (o 28/2024 da 2ª Câmara) quer dizer que o Fisco pode refazer: é "com
   refazimento".
10. **O voto transcreve o cabeçalho de outros acórdãos,** com as partes (o 34/2022 da 2ª Câmara), e os do STF, com os
    advogados: esses nomes também saem.
11. **O PDF cortado perto do fim passa pelo `pdftotext` sem erro,** com menos texto: o coletor exige o `%%EOF`.

## Guardas e transporte

- Param sem gravar nada: a lista com menos de 850 acórdãos, sem um ano, com uma linha repetida ou com total que não
  bate; mais de 2% da lista de fora; mais de 10% em imagem. Ficam de fora, com o motivo, o PDF que não se lê ou que é de
  outro acórdão, a linha da lista fora do formato e o número que está em duas linhas. Depois de 5 PDFs seguidos que não
  baixam, a rodada grava os já lidos e termina em erro; o que não baixou volta na seguinte.
- AuliBot (`faqs::UA`), 1 s antes de cada pedido, 3 tentativas. TLS 1.2 com a cadeia completa: o `ureq` passa.
- O cache guarda o XHTML do `pdftotext`, não o PDF: ~250 KB por acórdão. Só o que se lê é guardado, e o que ficou pela
  metade é pedido de novo.
- A 1ª coleta (26/12/2026) fez 891 pedidos em ~25 min, sem nenhum de fora. Interrompida, continua do cache.
- Testes: 34, com 2 PDFs reais reduzidos, de nomes e números fictícios; 81 defeitos reintroduzidos de propósito, todos
  pegos. A coleta inteira foi conferida: 847 com o texto do PDF e 35 em imagem; 869 com o resultado traduzido, 10 com as
  palavras da decisão e 3 sem nenhum (imagem com a ementa cortada).
- **Nomes:** das 96 partes sem LTDA nem S/A no nome, 83 não aparecem em nenhum texto gravado; as outras 13 são empresas.
  O que escapa e o que sai a mais está no §10 do estudo.
- O chat recebe o corpo, e não o `## resumo`: o prompt manda ler o resultado na decisão.
- Pipeline: `auli-scraper-am acordaos` → `scripts/build-packs.sh am acordaos`, sem sinopse e **sem restart entre os
  dois** (a pasta nova sem manifesto barra o boot).

<a id="rr-acordaos"></a>

# RR acórdãos e consultas — as resoluções do CRF e as soluções da DPAF pelo Acervo Contencioso

**Discovery e implementação:** 24 e 25/12/2026. Estudo e decisões D-CRFRR-1..11 e D-RRCON-1..9 (propostas, salvo as dos
nomes, D-CRFRR-8 e D-RRCON-7, aprovadas em 25/12/2026):
[`docs/ESTUDO-RR-Consultas-Acordaos.md`](ESTUDO-RR-Consultas-Acordaos.md), §10. Coleções `acordaos` e `consultas` do
`auli-scraper-rr` (dois subcomandos, fora do `all`): um `.md` por documento em `data/rr/docs/`. São **1.155 resoluções**
e **53 soluções de consulta**, de 2020 em diante, só as que têm texto (305 resoluções são imagem). Nas resoluções o
`## resumo` é montado na coleta, sem LLM; nas consultas é a sinopse do `auli-collections rr sinopse`.

## Fonte

`https://www.sefaz.rr.gov.br/downloads/acervo-contencioso`: `?dir=<pasta>` traz as subpastas dos anos e os arquivos
soltos; `?dir=<pasta>%2F<ano>`, todos os arquivos do ano, com o nome e o tamanho; `?file=…`, o PDF. As pastas são
`RESOLUÇÕES 2ª INSTÂNCIA` e `CONSULTA DPAF 1ª INSTÂNCIA`. Em 25/12/2026: 1.489 arquivos de resoluções (7 soltos na raiz;
mais 8 de 2019, que não entram) e 92 de consultas (6 deles com 0 byte).

`ementa` = o trecho de "EMENTA:"; corpo = nas resoluções, o cabeçalho (sessão, processo, papel da parte, assunto), a
ementa, o relatório, o voto e a decisão; nas consultas, da ementa até o despacho. Link = o PDF ou, nas resoluções em que
a parte é uma pessoa (213 das 1.155), a página da pasta do ano. `trilha` vazia.

## As armadilhas

1. **O PDF antigo é imagem:** quase todas as resoluções de 2020, metade das de 2021 e as consultas de 2020 a 2022. O
   critério é o texto, e não o ano nem o tamanho. O cache guarda "[PDF sem texto]", para não baixar de novo.
2. **O número do nome do arquivo erra, e o do texto também:** vale o do texto, a não ser que ele já seja de outro
   arquivo do mesmo ano (a 182/2024 traz no texto o 183; se o texto inteiro é o do outro, é cópia e sai: 4) ou que só o
   ano seja outro e não seja o da sessão ("17/2020" na pasta de 2021).
3. **A decisão contradiz a ementa** em 15 de 980 pedidos de restituição e em 1 auto de infração: uma das duas é modelo
   copiado. Vale a que o voto confirma e, se ele não o diz, a ementa (no auto, a decisão); o documento leva uma "[Nota
   da coleta: …]".
4. **O recurso de ofício é do Estado:** "negar provimento, julgando nulo o Auto" mantém o auto anulado. O resultado é o
   que se diz do auto, fora o da decisão que se desfaz ("reformar a decisão que manteve a…"), a tese recusada ("rejeitar
   a preliminar de nulidade") e os votos vencidos. O que o leitor não reconhece fica com as palavras da decisão.
5. **O cabeçalho muda de lugar:** no modelo do SEI a ementa pode vir antes dele; em outros há um "RELATÓRIO" acima dele.
   E uma linha da ementa pode começar por "REQUERENTE-…". Em 23 há, entre a ementa e o relatório, um segundo cabeçalho
   ou as assinaturas do SEI; 4 não têm o título "RELATÓRIO".
6. **O texto separa as letras** em alguns PDFs ("R E L A T Ó R IO"): as marcas são comparadas só pelas letras.
7. **"Provimento negado" numa consulta** não é resposta: em 14 de 53 a DPAF não entrou no mérito, e o corpo avisa.
8. **O nome do arquivo passa de 255 bytes** quando codificado: a chave do cache é o caminho decodificado.
9. **O nome da parte está em cinco lugares:** o cabeçalho (que alguns votos repetem), o relatório, a decisão, a ementa e
   o nome do arquivo, às vezes com letras diferentes ("LUIZ" e "LUIS", "SOUZA" e "SOUSA").

## Guardas e transporte

- Param a rodada sem gravar: a página que não é do acervo, a pasta de um ano que falta, menos de 1.400 resoluções ou 85
  consultas na listagem, 5 PDFs seguidos que não baixam ou que o poppler não chegou a ler, e PDFs demais com texto e sem
  as marcas (5 em 100 resoluções; 5 consultas). O que não se lê é listado com o motivo. O PDF que não baixou faz a
  rodada terminar em erro, com o resto gravado.
- Nomes (D-CRFRR-8 e D-RRCON-7): a linha da parte traz o papel ("o contribuinte", "a Divisão de Procedimentos
  Administrativos Fiscais (1ª instância)"…); o nome de pessoa no texto vira "[NOME OMITIDO]"; o de empresa no meio do
  texto fica. O cabeçalho da consulente não é gravado. Mascarados: CPF, placa ("[PLACA OMITIDA]"), RENAVAM, agência e
  conta, e-mail e telefone. Das ~196 pessoas nas partes das 1.155 sobrou o nome em duas, com letras erradas ou separadas
  no texto; o que a regra não alcança está no §10.1 do estudo.
- AuliBot (`crate::rr::USER_AGENT`), `ureq`, 1 s antes de cada pedido, 3 tentativas com 5 e 10 s de espera.
- Testes: 47, com páginas e textos reduzidos e dados fictícios; 118 defeitos reintroduzidos de propósito, todos pegos.
  Rodado sem rede sobre o cache da 1ª coleta: 1.155 resoluções e 53 consultas; a segunda rodada não gravou nada.
- Pipeline: `auli-scraper-rr acordaos` e `consultas` → `auli-collections rr sinopse` → `scripts/build-packs.sh rr`,
  **sem restart entre a coleta e os packs** (a pasta nova sem manifesto barra o boot).

<a id="ap-acordaos"></a>

# AP acórdãos — os acórdãos do CERF/AP nas pastas do SIGDoc

**Discovery e implementação:** 24 a 26/12/2026. Estudo e decisões D-CERFAP-1..12 (propostas, salvo a dos nomes,
D-CERFAP-9, aprovada em 25/12/2026): [`docs/ESTUDO-AP-Consultas-Acordaos.md`](ESTUDO-AP-Consultas-Acordaos.md), §10.
Coleção `acordaos` do `auli-scraper-ap` (`auli-scraper-ap acordaos`, fora do padrão `servicos`): **204 acórdãos** de
2020 a 2026, em 208 arquivos. As consultas não são publicadas (D-APCON-1).

## Fonte

A pasta pública "Acórdãos" do SIGDoc (`https://sigdoc.ap.gov.br`), o sistema de documentos do estado, em JSF, sem login.
O endereço dela sai da página do CERF
(`https://sefaz.portal.ap.gov.br/conteudo/institucional/conselho-estadual-de-recursos-fiscais-cerf`): "Acórdãos" → "POR
ANO" → a pasta de cada ano, sem paginação. Cada arquivo tem uma página (`verArquivo.jsf?token=…&tid=…`), que traz o
endereço do PDF (`/public/arquivo/<uuid>/download`).

Título (D-CERFAP-7): `Acórdão CERF/AP nº 42/2026`. `ementa` = a manchete; `## resumo` = o resultado por extenso (ou a
decisão), o tipo do recurso, a data, a votação e a ementa; corpo = o cabeçalho com o papel das partes, a ementa e a
decisão. Link = a página do arquivo (D-CERFAP-11), que não traz nome. `trilha` vazia. O relatório e o voto não são
publicados.

## As armadilhas

1. **TLS sem o intermediário** (D-CERFAP-3): o Sectigo DV R36 vai embutido, e é a única raiz do coletor. É também o
   emissor do portal da SEFAZ. Se um dos dois trocar de emissor, a rodada para na primeira página.
2. **O PDF é a página do Diário Oficial** (170 de 207), em duas colunas, com outros atos:
   `kit::pdf::texto_em_duas_colunas`. Em 3 (1/2024, 3/2024 e 33/2022) essa leitura separa o cabeçalho, e só a página
   dele vem por `texto_em_faixas`.
3. **A marca do Diário abre e fecha:** `<#E.G.B#…/>` fecha o ato; sem a barra, abre outro, que pode cair no meio do
   acórdão (32/2024).
4. **O número se confere no texto** (D-CERFAP-6): ficam fora o 1/2021 (cópia do 1/2020), o 14/2021 (o site responde
   erro), o 7/2024 (a página de outros acórdãos) e o 1/2026 (imagem). O 23/2025 também tem a página errada, mas está
   inteiro no arquivo do 22/2025, e entra com o link dele. Cada rodada pede os 5 de novo.
5. **"ACÓRDÃO Nº 022/2022" no meio do texto é citação:** a linha do título acaba no ano e tem o cabeçalho logo depois.
6. **"Negar provimento" no recurso de ofício mantém a cobrança cancelada** (D-CERFAP-8). O resultado sai do que a
   decisão diz da ação fiscal; o "que julgou" depois de "reformando" é o antigo, e a nulidade do julgamento não é a do
   auto. Sem isso (78 de 204), o resumo traz as palavras da decisão. Em 2 (18/2023 e 23/2022) a decisão dá a cobrança
   inteira por cancelada ou mantida e a ementa diz que ficou uma parte: o texto leva um aviso, e não o resultado.
7. **O `jsessionid`** no meio dos endereços sai do link. O nome do arquivo tem muitas grafias, até o ano partido ("202
   1").
8. **Os nomes das partes não são gravados** (D-CERFAP-9), nem o CNPJ e a inscrição estadual; o de pessoa que o texto
   repete vira "[NOME OMITIDO]" (`kit::pessoais`), e o código da doença, "[CID omitido]" (regra do crate).

## Guardas e transporte

- Param a rodada sem gravar nada: uma pasta que não se acha; menos de 203 arquivos; 5 seguidos que não vêm; mais de 10
  sem o próprio acórdão. 1 s antes de cada pedido, 3 tentativas, AuliBot. O cache guarda o texto do PDF.
- Testes: 29, com 3 exemplos de nomes e números fictícios; 62 defeitos reintroduzidos, 61 pegos (o outro não muda nenhum
  documento). A 1ª coleta (26/12/2026) fez 426 pedidos em 11 min: 204 documentos; a rodada seguinte não grava nada.
- Pipeline: `auli-scraper-ap acordaos` → `scripts/build-packs.sh ap acordaos`. **Sem restart entre a coleta e o pack.**

<a id="ma-acordaos"></a>

# MA acórdãos e consultas — o TARF/MA e as soluções de consulta pelo Diário Oficial do Estado

**Discovery e implementação:** 25/12/2026. Estudo e decisões D-TARFMA-1..11 e D-MACON-1..7 (propostas, salvo a dos
nomes, D-TARFMA-9, aprovada em 25/12/2026): [`docs/ESTUDO-MA-Consultas-Acordaos.md`](ESTUDO-MA-Consultas-Acordaos.md),
§10. Coleções `acordaos` e `consultas` do `auli-scraper-ma` (comandos `acordaos` e `consultas`, fora do `all`). São
**2.590 acórdãos** de 2020 a 2026, em 199 edições (a busca acha 203), e **65 soluções de consulta** de 2023 a 2025, em 7
edições.

## Fonte

A busca do Diário, `https://www.diariooficial.ma.gov.br/ajax.busca.php?termo="…"&datai=AAAA-01-01&dataf=AAAA-12-31`, um
pedido por frase e por ano. Responde em JSON, com os cartões das edições em HTML (`EX20261222` = o Executivo de
22/12/2026). As frases: "ACORDAM os membros do Tribunal Administrativo de Recursos Fiscais"; "Solução de Consulta" e
"Corpo Técnico para a Tributação". A edição vem de `/download.php?arqv=1&arq=EX…`, um PDF com texto (8,8 MB o maior).
Sem login e sem desafio.

Títulos: `Acórdão TARF/MA nº 50/2026`, `Acórdão TARF/MA nº 1/2022 (Dossiê anterior)`,
`Solução de Consulta SEFAZ/MA nº 22/2025`. Acórdão: `ementa` = a ementa; `## resumo` = o resultado sobre a cobrança, o
recurso, o órgão, a sessão, a votação e a edição; corpo = do cabeçalho à data. Solução: `ementa` = a ementa; corpo = do
título à data; `## resumo` = a sinopse. Link = a edição, com `#page=N`.

## As armadilhas

1. **O ano impresso erra** em 10 publicações ("200136/202", "000084/2024" num acórdão de 2025). O 1º algarismo do número
   repete o fim do ano; no número que começa em 0, vale o ano da sessão.
2. **O "Dossiê Anterior"** (9) tem numeração própria, `001/2022`, que colide com a do processo eletrônico: leva a marca
   no título.
3. **56 números saíram mais de uma vez:** vale a edição mais recente. O dossiê `000/2025` saiu de novo como `002/2025`,
   e o do número errado sai. A nota "(Republicado por incorreção)" pode estar na linha de baixo do título.
4. **O Diário publica fora de ordem:** buracos de até 63 números na numeração abrem e fecham sozinhos (o mais lento, em
   209 dias).
5. **"Provido" não é o resultado:** ele sai do que a decisão diz do lançamento e, se ela não disser, da ementa (1.164
   dos 2.590). "Reformar a decisão que declarou a procedência" não diz o resultado novo: o resumo repete as palavras.
6. **O alto da página cai no meio do texto,** e a palavra partida no fim da linha é refeita, em minúsculas e em
   maiúsculas; o hífen de "negar-lhe", "MVA-ST" e "321-M" fica.
7. **As soluções nº 1 a 8/2023 saíram como "Edital de Intimação".** A frase "Solução de Consulta" não acha a edição de 7
   delas. Fora de 2023, o edital é só uma intimação.
8. **Os nomes (D-TARFMA-9):** a linha da parte e o "Vistos" dizem "o contribuinte"; a inscrição estadual sai. A linha
   pode vir sem os dois-pontos ou colada na de cima, e aí o nome escaparia. Conselheiros e relatores ficam.
9. **Linhas de tabela de outra matéria da página** entram no meio do texto (4 documentos): só telefone e e-mail, ou uma
   data com o cargo ou o setor. `linhas` tira essas formas; outra que apareça entraria sem aviso.
10. **O que a decisão recusa não é o resultado:** "rejeitar a preliminar de nulidade do lançamento" e "anular a decisão
    que declarou a procedência" não dão resultado.

## Guardas e transporte

- Param a rodada sem gravar nada: a busca que não traz todas as edições que diz ter (um pedido traz no máximo 100; o ano
  com mais teve 50), com menos de 195 edições ou sem nenhuma de um ano; 5 edições seguidas que não baixam; mais de 2 em
  100 acórdãos que não se leem; um buraco de mais de 5 números aberto há mais de 240 dias; menos de 60 soluções.
- As buscas vão à rede em toda rodada (7 nos acórdãos e 14 nas consultas). Cada edição é pedida uma vez. A 1ª coleta
  (26/12/2026) fez 242 pedidos em 9 min, sem falha; faltam 6 números, que não estão em nenhuma edição baixada.
- AuliBot (a constante do crate), 1 s antes de cada pedido, 3 tentativas. PDF de até 100 MB.
- O `.md` já gravado não é trocado: a rodada lista os acórdãos republicados depois, para apagar e rodar de novo.
- Testes: 30, com 48 defeitos reintroduzidos de propósito. Rodado sem rede sobre as 221 edições.
- O chat recebe o corpo, e não o `## resumo`: o prompt manda ler o resultado na decisão e na ementa.
- Pipeline: `auli-scraper-ma acordaos` → `scripts/build-packs.sh ma acordaos`; `auli-scraper-ma consultas` →
  `auli-collections ma sinopse` → `scripts/build-packs.sh ma consultas`. Sem restart entre a coleta e o pack.

<a id="es-consultas"></a>

# ES consultas — os pareceres da GETRI (s1-internet.sefaz.es.gov.br, "Pareceres Tributários")

**Discovery e implementação:** 25/12/2026; revisão em 26/12. Estudo e decisões D-ESCON-1..12 (propostas, salvo a dos
nomes, D-ESCON-7, aprovada em 25/12/2026): [`docs/ESTUDO-ES-Consultas.md`](ESTUDO-ES-Consultas.md), §10. Coleção
`consultas` do `auli-scraper-es` (`auli-scraper-es consultas`, fora do `all`): um `.md` por parecer em
`data/es/docs/consultas/`, pendente de sinopse. São **376 pareceres** de 2020 em diante (380 na lista de 25/12, 4 de
fora).

## Fonte

`POST https://s1-internet.sefaz.es.gov.br/site-internet/informacoes/tributacao/pareceres/procurar`, com
`{"ementa":"","rotaPaginacao":null}`; as páginas seguintes repetem o pedido com o endereço que a própria página traz no
botão "Proxima pagina". A resposta é um trecho de HTML com número, ementa e link do PDF, 25 por página, do mais novo
para o mais antigo, sem data. O coletor para na primeira página com um parecer de antes de 2020; se a lista acaba antes
disso, ou vem fora de ordem, a rodada para sem gravar. A linha sem link ou com o número fora do formato fica nos de
fora. Sem login nem desafio, TLS com cadeia completa; é o servidor das FAQs da `es`.

Título (D-ESCON-5): `Parecer GETRI nº 853/2026`, sem zeros à esquerda. `ementa` = a do PDF; `trilha` =
`Parecer Consultivo` ou `Parecer Informativo` (vazia nos 14 que não dizem o tipo); corpo = "Assunto:", "Dispositivos
interpretados:", o texto do relatório até a data e, do despacho, a frase que cancela outro parecer e a ressalva; link =
o endereço do PDF que respondeu.

## As armadilhas

1. **A lista corta a ementa em 1.024 caracteres** (~60 casos): vale a do PDF.
2. **A última data do texto não é a do parecer.** Em 36 (24 de 2022), a data se repete depois das assinaturas, no
   despacho de aprovação. Nem a primeira: 6 transcrevem uma resolução ou um parecer com local e data. Vale a última
   antes da 1ª marca "(assinado digitalmente)"; 6 têm a data depois da assinatura, e o texto vai então até a marca, com
   a data no fim.
3. **O número da lista pode estar errado:** o "1339/2022" é o 79/2022 (vale o texto), e o PDF do "21/2020" é o do
   21/2021 (arquivo trocado, fica de fora).
4. **Link com o ponto repetido antes de "pdf"** (706 e 837/2026) dá 404: o coletor tenta também com um ponto só. O 837
   não vem de nenhum dos dois jeitos.
5. **O cabeçalho e o rodapé mudam com a época** e às vezes quebram uma palavra ("ORIENTA ÇÃ O"): a comparação é sem
   espaços nem acentos, e só nas bordas da página. Ali também caem linhas do texto: a só de números só sai se for o
   número da página ("19.559,67?" é o fim de uma frase), e a do número de um parecer, se outra página a repetir (uma vez
   só, é o título de um parecer transcrito). O carimbo do e-Docs (código, data e "PÁGINA n / n") cai no meio da página e
   sai em qualquer altura.
6. **Sílabas separadas no fim da linha** em uns 12 pareceres de 2020 e 2021 ("merca-" / "doria"): a palavra volta a ser
   uma quando aparece inteira noutro ponto do texto; as compostas ficam com o hífen.
7. **Quem consultou está no cabeçalho até 2023** (90 pareceres): nada disso é gravado. No texto, o nome da empresa, a
   inscrição estadual e o e-mail viram "(...)", o CNPJ, `[CNPJ 1]`, e o nome de pessoa, "[NOME OMITIDO]". O parecer que traz o CPF
   de alguém fica de fora, e a rodada diz qual é.
8. **O despacho revoga pareceres que o texto não cita** (19 têm a frase; em 9 só ela diz): a frase entra no fim do
   corpo. A revogação genérica dos "pareceres com orientação divergente" não entra. **E o do 196/2022 "aprova com
   ressalva"** e troca a resposta à pergunta 2: o texto dele entra também.
9. **O parecer cancelado some da lista:** nenhum dos 19 cancelados ou revogados está nela. O `.md` que perde o link é
   avisado em cada rodada; apagar é com o `auli remover`.

## Validação

- Sem rede, sobre as páginas e os 379 PDFs da medição: 376 documentos, todos com ementa e acabando na data; nenhuma
  linha dos PDFs perdida entre o relatório e a data, fora a moldura das páginas; a rodada seguinte não grava nada. As
  notas de rodapé que o PDF põe embaixo das assinaturas (6 pareceres) ficam de fora.
- A revisão (26/12) corrigiu 24 dos 376 documentos: 17 linhas perdidas na moldura, a ressalva do 196/2022, 5 com sílabas
  partidas em maiúsculas e 1 nome de pessoa.
- 29 testes, conferidos por mutação (59 defeitos repostos, todos pegos).
- 1ª coleta (26/12/2026): 10 min, 380 na lista, 376 documentos e os mesmos 4 de fora. Nenhum parecer cancelado está no
  acervo.

<a id="df-consultas"></a>

# DF consultas — as soluções e as ineficácias da COTRI pela API da Receita (ww1.receita.fazenda.df.gov.br)

**Discovery e implementação:** 25/12/2026. Estudo e decisões D-DFCON-1..11 (propostas, salvo a dos nomes de pessoa, na
D-DFCON-9, aprovada em 25/12/2026): [`docs/ESTUDO-DF-Consultas.md`](ESTUDO-DF-Consultas.md), §10. Coleção `consultas` do
`auli-scraper-df` (`auli-scraper-df consultas`, fora do `all`): um `.md` por documento em `data/df/docs/consultas/`,
pendente de sinopse. São **297 documentos** de 2020 a 2026: 157 soluções de consulta e 140 declarações de ineficácia.

## Fonte

`POST https://ww1.receita.fazenda.df.gov.br/WPI/api/informacoes-tributarias/informacoes-tributarias-consulta`, a API da
página "Informações Tributárias" da Receita, com `{"CodigoTipo":24,"Ano":"2026","OpcaoPesquisa":"Documento"}` (24 =
solução, 23 = ineficácia). A resposta é a lista com o texto completo de cada documento, uma página HTML exportada do
Word. Sem login, sem desafio, TLS 1.3 com a cadeia completa; o `ureq` é aceito, ao contrário do
`www.receita.fazenda.df.gov.br`. As declarações de inadmissibilidade (tipo 22, 260) ficam de fora: recusam a consulta
sem responder.

Título: `Solução de Consulta COTRI nº 24/2026` ou `Declaração de Ineficácia COTRI nº 3/2024`. `ementa` = o texto entre
as linhas do alto e o "Relatório"; `trilha` = o primeiro tributo da ementa; corpo = a publicação no DODF, o aviso de
revogação ou de recurso, o parecer até antes do "À consideração", a decisão do coordenador e a observação da Receita;
link = a página do documento no site.

## As armadilhas

1. **A API corta em 200 linhas sem avisar:** o ano é obrigatório, e a lista com 200 para a rodada.
2. **O 503 é passageiro, mas já durou mais de um minuto:** 5 tentativas, com espera de 5 a 40 s. O ano sem documentos
   responde `[]`, aceito só no ano corrente.
3. **5 registros trazem o texto de outro documento** (a solução 2/2020 e as ineficácias 27, 28 e 29/2022 e 17/2026): o
   tipo do título não é o da API. Ficam de fora, com aviso, a cada rodada. A ineficácia 4/2023 se intitula 04/2022, mas
   é ela mesma.
4. **As aspas e os travessões vêm como U+0080 a U+009F** (os números do Windows-1252): viram entidade numérica, que a
   decodificação do HTML lê certo.
5. **O texto tachado é lei revogada** (3 documentos): vai como `[tachado: …]`.
6. **A revogação só aparece numa linha do alto** ("REVOGADA PELA SC 10/2023", na 9/2023), sem campo na API: vai para o
   corpo.
7. **O fim do parecer** é o "À consideração …" (285) ou, sem ele, o último grupo de linhas do fecho (12). Em 14, as
   notas de rodapé vêm depois da assinatura e saem com ela. Se sobrar um cargo de auditor no corpo, o documento fica de
   fora.
8. **A inscrição no CF/DF, o processo e o protocolo** viram "(...)"; o número dos julgados citados fica. **O nome de
   pessoa, a placa, o CPF e o CNPJ** saem pelo kit (`pessoais`, D-TARFDF-9): nos 297 de 25/12 não há nenhum a trocar.
9. **O número repetido na lista** seria um documento perdido em silêncio: o coletor avisa a cada rodada. Hoje não há.

## Validação

- Sem rede, sobre as respostas guardadas: 302 registros, **297 documentos**, 5 de fora; a rodada seguinte não grava
  nada. A ementa, o parecer e a decisão dos 297 são trechos contínuos do texto original, lido por outro programa.
- Revisão independente (26/12): os 297 batem com o original caractere a caractere, lidos por outro programa.
- 1ª coleta (26/12/2026): 33 s, 297 documentos e os mesmos 5 de fora; a conferência não achou nada a corrigir.
- `consultas.rs`: 18 testes; 43 defeitos reintroduzidos de propósito, 41 pegos e 2 em regras sem efeito, que saíram.
- Pipeline: `auli-scraper-df consultas` → `auli-collections df sinopse` → `scripts/build-packs.sh df consultas`.

<a id="al-consultas"></a>

# AL consultas — os pareceres da Gerência de Tributação pela API do GCS (gcs2.sefaz.al.gov.br)

**Discovery e implementação:** 25/12/2026. Estudo e decisões D-ALCON-1..11 (propostas, salvo a regra dos nomes, na
D-ALCON-7, aprovada em 25/12/2026): [`docs/ESTUDO-AL-Consultas-Acordaos.md`](ESTUDO-AL-Consultas-Acordaos.md), §10.
Coleção `consultas` do `auli-scraper-al` (`auli-scraper-al consultas`, fora do `all`): um `.md` por consulta em
`data/al/docs/consultas/`, pendente de sinopse. São **165 soluções de consulta** de 2020 a 2026.

## Fonte

O GCS, o sistema de legislação da SEFAZ-AL.
`POST https://gcs2.sefaz.al.gov.br/sfz-gcs-api/api/administrativo/documento/consultar?pagina=N` com
`{"especieLegislativa":"TIP114","codigoCategoria":"CAT001","periodoInicial":…,"periodoFinal":…}`, 10 por página, e um
`GET …/documentos/visualizarDocumento?acess=1&key=<chave codificada duas vezes>` por consulta, com o PDF em base64. Sem
login nem desafio, TLS 1.3 com a cadeia completa; o `ureq` é aceito.

Título: `Solução de Consulta nº 349/2026`. `ementa` = a do PDF; corpo = do fim da ementa até a data ou as assinaturas,
com as notas que vêm depois delas; link = a página do portal, que baixa o PDF e fecha a aba.

## As armadilhas

1. **O número da lista erra em 2:** o nome do arquivo diz que a 622/2022 é a 11/2022, e que a 292 de 01/01/2026 é a
   292/2025. Fora de janeiro, o ano do nome não vale: três "-24" de abril de 2025 são erro do nome. O texto não ajuda: o
   número vem em "XXXX".
2. **A ementa da lista vem cortada em 40** ("..." ou "(...)") e troca traço e aspas por "¿". O coletor acha no PDF o
   trecho, comparando só letras e números, e vai até o fim do parágrafo. Em 4 vale a da lista.
3. **"PARECER NULO CONFORME SOLUÇÃO DE CONSULTA N.º 60/2026"** está no alto do PDF da 5/2026, sem campo na API: vai para
   a ementa e para o corpo. **A 280/2026 foi anulada pela 296/2026, e só a ementa desta o diz** ("NULIDADE DO PARECER
   GTR N.º 219/2026"): o coletor acha a anulada pelo número do parecer no nome do arquivo e lhe põe o mesmo aviso.
4. **Em 7 PDFs há cabeçalho ou rodapé em todas as páginas:** sai a linha que se repete em todas, no alto ou no pé.
5. **As notas de rodapé vêm depois das assinaturas em 10** e voltam ao fim do corpo; o que o SEI e o editor deixam
   depois delas sai (na 12/2021, com o CPF de um servidor).
6. **O CNPJ escapou em 7 e a inscrição estadual em 5**, e na 7/2022 o nome da empresa: o CNPJ vira `[CNPJ 1]`, e
   os outros dois, "XXXX". Nome de pessoa e placa viram "[NOME OMITIDO]" e "[PLACA OMITIDA]" (regra do DF, aprovada em 25/12); nas 165 não há nenhum.
7. **A 7/2022 vem em HTML e a 6/2022 só tem a ementa**, sem arquivo na resposta. Outra só com a ementa fica na lista de
   fora e é pedida de novo na rodada seguinte.
8. **O PDF da 15/2022 perde o "ti"** ("norma vo"), em ~70 palavras; fica assim.

## Validação

Sem rede, sobre as 165 respostas da medição: 165 documentos, nenhum fora; a rodada seguinte não grava nada. Nenhum CNPJ,
CPF, inscrição, cabeçalho ou assinatura sobrou, conferido outra vez na revisão independente de 26/12 (palavra por
palavra, nos 163 PDFs). 27 testes; 59 defeitos reintroduzidos de propósito (33 na implementação, 20 na revisão, 6 na
conferência). A 1ª coleta (26/12/2026) levou 6 min: 165 documentos, nenhum fora. Pipeline: `auli-scraper-al consultas` →
`auli-collections al sinopse` → `scripts/build-packs.sh al consultas`.
