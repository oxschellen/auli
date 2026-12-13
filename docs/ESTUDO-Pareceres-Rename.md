# ESTUDO — Renomear a coleção `pareceres` para `consultas`

**Pedido (12/12/2026):** renomear a coleção `pareceres` para `consultas`, **por inteiro, como o
`tarf` → `acordaos`** ([ESTUDO-renomear-tarf-acordaos.md](ESTUDO-renomear-tarf-acordaos.md)), e
com ela os diretórios `data/<id>/docs/pareceres/` de cada estado.

**Já decidido pelo user (12/12):** o nome novo é `consultas`; o escopo é o completo — a opção C do
estudo do `tarf`: a coleção inteira muda de nome, e o antigo vale como **apelido na borda pública**
por uma transição. No frontend, o texto visível passa a ser **"Consultas Formais"** no lugar de
"Pareceres" (D-CON-5). As ferramentas do MCP ganham o par novo `buscar_consultas`/`obter_consulta`,
e as antigas seguem até o prazo (D-CON-2 = b). O prazo dos nomes antigos é **31/03/2027**, o mesmo
do apelido `tarf` (D-CON-3). As decisões que faltam estão no §9.

**Estado:** as nove decisões tomadas (12/12); **PR #267 MERGEADO `0016775` (12/12)** (§10, itens 2,
3 e 6), com o script de migração `scripts/tools/migrar-pareceres-consultas.py`, testado numa cópia do
RS: 387 ids reescritos, embeddings idênticos byte a byte, `auli update` completo com
`387 reaproveitados, 0 a vetorizar` (3 s). **PR #268 MERGEADO `a1350e5` (12/12)**, de seguimento: o vetor da resposta do `/v1/retrieve` vira `jurisprudencia`
(D-CON-8) e o script passa a manter as datas de "atualizado em" (D-CON-9), testado numa cópia do SC:
`1761 reaproveitados, 0 a vetorizar`, `📅 … consultas 2026-12-05` (a de antes) e o `sc.zip` em
2026-12-06 (o de antes).

**Migração RODADA 12/12 (§7)** nos cinco, a partir da `main` `a1350e5`: script → `build-packs.sh <id>`
completo → órfãos apagados (`raw/<id>-pareceres-index.json` nos cinco, `ref/<id>-portal-pareceres.txt`
em RS/SC/PR/SP) → RS `canonizar`. Todas as coleções com **0 a vetorizar** (RS 387, RJ 541, SC 1.761,
PR 2.072, SP 7.455 consultas = 12.216). Datas mantidas: consultas RS 05/12, SC 05/12, PR 06/12,
SP 06/12, RJ 12/12; zips RS 06/12, SC 06/12, PR 07/12, SP 08/12, RJ 12/12. O `dispositivos-index.json`
do RS saiu igual ao de antes salvo o nome do campo (758 chaves). **Verificação (§10, item 5)** numa
instância de lab (porta 3099, binário da `main`, já parada): boot 27/27; `mcp-smoke.sh` ok (9
ferramentas, `buscar_pareceres` com aviso, `colecao: "tarf"` e `"pareceres"` na obsoleta com os dois
avisos); `listar_entidades` com `consultas` nos cinco; `/v1/retrieve` com `jurisprudencia` e sem a chave
`pareceres`, 0 degradados nos quatro kinds do RS; `grep -r "docs/pareceres" data/*/packs` vazio;
relacionados por grafo no RS: 39 de 39 sementes com o mesmo resultado de antes; teste ignorado
`retrieve_api` contra os packs reais, 2 passed. **Restart e deploy feitos pelo user (12/12), CONCLUÍDO:**
servidor no binário da `main` (`/proc/<pid>/exe` = `target/release/auli` de 21:12, processo de
21:18); `/v1/retrieve` em produção com `jurisprudencia`; no site, `<id>-consultas-index.json` 200 nos
cinco, `<id>-atualizacoes.json` com as datas de antes e o `downloads.json` com `consultas` e as datas
de antes dos zips (o `<id>-pareceres-index.json` responde 200 só pelo fallback da SPA — é o
`index.html`, o JSON antigo saiu).

## 1. Recomendação

- **Um PR de código só**, como no `tarf`: o nome é um só (`Kind::as_str()`), e ele está em todos os
  papéis ao mesmo tempo (§3).
- **Ferramentas do MCP com nome novo** (`buscar_consultas`, `obter_consulta`), e as antigas
  (`buscar_pareceres`, `obter_parecer`) **seguem listadas até um prazo**, cada chamada com o aviso
  da troca (D-CON-2). É a diferença grande para o `tarf`: lá o nome antigo era um valor de
  parâmetro; aqui ele está também no **nome das ferramentas**, que é o que um assistente já
  configurado chama.
- **Vetores reaproveitados, não recalculados** (D-CON-4): o texto vetorizado não leva o nome da
  coleção (§7), então reescrever os caminhos nos packs dá o mesmo resultado de revetorizar ~61 min.
- **Antes do rename, fechar o RJ com o nome de hoje** (packs, registry, deploy). Ele migra junto com
  os outros quatro.

## 2. Por que `consultas`

O que os cinco estados publicam, pelo próprio título dos documentos:

| Estado | `.md` | Título no portal | O que é |
| --- | ---: | --- | --- |
| SP | 7.455 | "RESPOSTA À CONSULTA TRIBUTÁRIA 29588/2024" | resposta à consulta |
| PR | 2.072 | "CONSULTA Nº 165/2022" | consulta do Setor Consultivo |
| SC | 1.761 | "CONSULTA COPAT nº 0037/26" | consulta respondida pela COPAT |
| RJ | 541 | "Consulta Tributária nº 001/26" | consulta; o corpo é o "PARECER Nº 173/2022/SEFAZ/COOCJT" que a responde |
| RS | 387 | "PARECER Nº 24095", "Informação n.º 15001" | pareceres e informações da Receita Estadual, em resposta a consultas |
| | **12.216** | | |

Quatro de cinco chamam o documento de consulta. No RS e no RJ, o documento que responde é
formalmente um parecer, mas responde a uma consulta: `consultas` cobre os cinco, e `pareceres`
descreve só o RS.

**O nome já foi `Consulta` uma vez.** A struct do documento se chamou `Parecer`, depois `Consulta`,
e hoje é `Documento` (`auli-contract/src/lib.rs`). Naquela troca, o kind ficou `"pareceres"`
"por compatibilidade — rota `/v1/{kind}/list`, sufixo da coleção vetorial, nomes de pack e labels
não mudam". Este estudo é o passo que ficou de fora.

**O que não muda:** o **título de cada documento** ("PARECER Nº 24095", "CONSULTA COPAT nº 0037/26"…).
Ele é o nome que o órgão dá ao documento, é a identidade dele (o slug do `.md` sai do título) e é o
que o usuário cita. O rename é do nome da **coleção**.

## 3. O que o nome `pareceres` é hoje

Como no `tarf` (§2 daquele estudo), `Kind::as_str()` é **o mesmo texto em todos os papéis**: o
subdiretório da árvore (`docs/<kind>/`), o sufixo da coleção vetorial, o nome do pack, o parâmetro
da rota `/v1/{kind}/list`, o rótulo do `registry.toml` e o argumento da CLI. Renomear só o diretório
criaria um segundo nome para a mesma coleção, o defeito que o enum existe para impedir.

O `pareceres` tem **papéis que o `tarf` não tinha**:

1. **Nome de duas ferramentas do MCP:** `buscar_pareceres` (que também busca acórdãos, pelo
   `colecao`; legislação não) e `obter_parecer`.
2. **Coleção padrão:** `colecao` ausente quer dizer `pareceres` (`mcp.rs`), o que mantém o cliente
   antigo funcionando "byte a byte".
3. **Rótulo no contexto do LLM:** `## documento N: Parecer` e `Parecer relacionado` (a expansão
   por grafo do RS). Os cinco prompts `<id>-pareceres.txt` descrevem esses marcadores, então
   rótulo e prompts mudam juntos.
4. **Rótulo do tipo de consulta "2"** do chat ("Pareceres") e da aba.
5. **Campo do grafo do RS:** `dispositivos-index.json` guarda, por dispositivo, a lista
   `"pareceres": [...]` dos números que o citam. Quem lê: `auli-retrieval` (os relacionados) e a
   visualização `tools/grafo/grafo-rs.html`.

## 4. Inventário

### 4.1 Código

O identificador minúsculo `pareceres` está em **109 arquivos** fora dos `.md`, e o tipo ou rótulo
`Pareceres` em 42 (contagem por palavra inteira; `aparecer`/`comparecer` não entram).

| Área | Onde | O que carrega o nome |
| --- | --- | --- |
| Contrato | `auli-contract/src/kind.rs`, `lib.rs`, `mddoc.rs` | `Kind::Pareceres`, `as_str() = "pareceres"`, `rotulo() = "Parecer"`, `titulo() = "Pareceres"`, `plural()`; o `"kind":"pareceres"` gravado no `document` de cada record do pack; `kind_pareceres()` (default do JSON legado); o mecanismo de apelido (`parse_publico`, `APELIDO_ACORDAOS`, `aviso_apelido`), hoje feito só para o `tarf` |
| Núcleo | `auli-core/src/corpus.rs`, `manifest.rs` | `corpus::PARECERES` (`kind: "pareceres"`), a mensagem de tipos válidos; o mapa de hashes por subpasta de `docs/` |
| Recuperação | `auli-retrieval/src/lib.rs` (87 menções) | `pareceres_relacionados` e a leitura do `dispositivos-index.json` |
| Servidor | `auli-cli/src/mcp.rs`, `rag.rs`, `update.rs`, `entities.rs`, `remocoes.rs`, `bundle.rs`, `api/dto.rs`, `api/handlers/retrieve.rs`, `tests/retrieve_api.rs` | as duas ferramentas e o `colecao` padrão; `QueryType::ColecaoUnica(Pareceres).label()` (o `tipo: pareceres` do log de Q&A, com comentário de "contrato de grep"); `ROTULO_PARECER_RELACIONADO`; `prompt_pareceres`; a pasta do zip; a rota |
| Coleções | `auli-collections/src/derive_pareceres.rs`, `indice.rs`, `sinopse.rs`, `grafo.rs`, `canonizar.rs`, `extracao.rs`, `main.rs` | `indice pareceres`; o bootstrap que lê `ref/<id>-portal-pareceres.txt`; o campo `pareceres` do grafo |
| Scrapers | `auli-scraper-{rs,sc,pr,sp,rj}/src/pareceres.rs` e `main.rs`; kit `docs.rs` (`emitir_pareceres`), `cache.rs` | o comando `auli-scraper-<id> pareceres`; `DOCS_DIR = "../data/<id>/docs/pareceres"`; o namespace de cache `"pareceres"`; os intermediários `ref/<id>-pareceres-temp.txt` (RS, SC, SP) |
| Frontend | `contexto/entities.ts` (gerado), `secoes/registro.ts`, `jurisprudencia/PareceresList.tsx`, `PareceresAccordion.tsx`, `pareceres.ts` e testes, `JurisprudenciaList.tsx`, `chat/lib/tipoDeConsulta.ts`, `textoDosTipos.ts`, `downloads/downloads.ts`, `mcp/McpList.tsx`, `lib/textSearch.ts` | `Collection = … \| "pareceres"`; a seção `id: "pareceres"` (âncora de `tab-pareceres`), rótulo "Pareceres"; tipo `"2"` → `"pareceres"`; o índice `<id>-pareceres-index.json`; o texto da aba MCP |
| Config | `config/registry.toml`, `config/prompts/{rs,sc,pr,sp,rj}-pareceres.txt` | `collections = [… "pareceres" …]`; o campo `prompt_pareceres` |
| Scripts | `build-packs.sh`, `build-frontend-public.sh`, `deploy-frontend.sh`, `tools/mcp-smoke.sh`, `tools/rs-do-zero.sh`, `tools/parity-replay.py`, os `tools/update-*.sh` | argumento, mensagens, o smoke do MCP; nos `update-*-faqs.sh`, só o comentário de que o cache dos pareceres não se apaga |
| Ferramentas | `tools/grafo/grafo-rs.html`; `auli-server/tools/converter-fmt-md` | a visualização lê o campo `pareceres`; o conversor é de uso único (no `tarf`, ficou como estava) |

### 4.2 Dados em disco (fora do git)

| Caminho | Conteúdo |
| --- | --- |
| `data/{rs,sc,pr,sp,rj}/docs/pareceres/` | **12.216 `.md`** (387 + 1.761 + 2.072 + 7.455 + 541), com as sinopses dentro: mover o diretório não custa LLM |
| `data/<id>/packs/<id>-pareceres.json` | RS 5,4 MB, SC 25 MB, PR 29 MB, SP 109 MB; o do RJ sai em 12/12. **Cada record grava o nome duas vezes:** `id` = `docs/pareceres/<slug>.md` e `"kind":"pareceres"` dentro do `document` |
| `data/<id>/packs/<id>.manifest.json` | `collections[].kind = "pareceres"`, `file = "<id>-pareceres.json"`, `docs_hashes["pareceres"]` |
| `data/<id>/raw/<id>-pareceres-index.json` | o índice da aba (RS, SC, PR, SP; o do RJ sai com o `build-packs`) |
| `data/<id>/raw/cache/pareceres/` | cache dos scrapers dos cinco; no RJ, também o texto extraído dos PDFs (`texto/`), que poupa ~546 downloads |
| `data/<id>/ref/<id>-portal-pareceres.txt` | RS, SC, PR, SP, de 18–19/07: a entrada do bootstrap `derive_pareceres` (a ingestão do legado), que não roda mais na operação normal |
| `data/rs/extracao/dispositivos-index.json` | o campo `"pareceres"` de cada dispositivo (§3, item 5) |
| `data/sp/arquivo/sp-pareceres-2012-2019.tar.gz`, `data/pr/arquivo/pr-pareceres-pdf-2026-12-06.tar.gz` | histórico; fica como está |

### 4.3 Superfícies públicas — o que um cliente de fora enxerga

| Superfície | Hoje | Efeito da troca |
| --- | --- | --- |
| MCP: nomes das ferramentas | `buscar_pareceres`, `obter_parecer` | um assistente configurado chama pelo nome: se a ferramenta some da lista, a chamada falha (D-CON-2) |
| MCP: `colecao` | `"pareceres"` (e padrão quando ausente) | sem apelido, quem manda `"pareceres"` recebe erro; o padrão passa a ser `consultas`, sem quebra |
| MCP: instruções do servidor, `listar_entidades` | citam `buscar_pareceres` e "7455 pareceres" | só o texto muda |
| HTTP `GET /v1/{kind}/list`, `POST /v1/retrieve` | `/v1/pareceres/list`, `kind: "pareceres"` | quebra quem chama pelo nome antigo (o frontend não chama a rota) |
| HTTP `POST /v1/retrieve`, resposta | o vetor `pareceres` (consultas e acórdãos) | vira `jurisprudencia`, sem apelido (D-CON-8): quem lê o campo antigo precisa trocar a leitura |
| Site estático | `public/<id>/<id>-pareceres-index.json` | o deploy publica o nome novo, junto com o frontend que o lê |
| Downloads | pasta `pareceres/` dentro de `<id>.zip` | o próximo zip vem com `consultas/` |
| Log de Q&A | `tipo: pareceres` | o log antigo fica com `pareceres`; quem analisa logs aceita os dois |
| Manuais e aba MCP | `manuais/manual-auli-mcp-{claude,chatgpt,copilot,copilot-studio}.md` e `McpList.tsx` ensinam `buscar_pareceres` | mudam junto, com a data do prazo, como no `tarf` |

**Não mudam:** o tipo do chat é o **número** `"2"` (o `localStorage` e o histórico gravam `"2"`), e as
abas guardam ids de entidade, não de coleção. Nenhum dado do navegador do usuário quebra.

## 5. O que este rename tem de novo em relação ao `tarf`

1. **As ferramentas do MCP têm o nome antigo** (§6).
2. **"Consulta" já quer dizer outra coisa na interface:** a pergunta feita ao chat. "Tipo de
   consulta", "Log da consulta", "Fontes consultadas" e, no código, `tipoDeConsulta.ts`,
   `SelectQuestionType` ("o seletor do tipo de consulta"). Com a coleção `consultas`, o seletor
   leria "Tipo de consulta: Consultas". O rótulo visível da coleção precisa desambiguar (D-CON-5).
3. **No RS, o documento é um parecer.** O título dele não muda (§2), mas o prompt do RS fala de
   "pareceres" e o marcador do contexto passaria a dizer "Consulta" (D-CON-5).
4. **O grafo do RS** tem o nome num campo de arquivo derivado (§3, item 5).
5. **Dois PRs abertos mexem nos mesmos arquivos:**
   - **#242** (`buscar_pareceres` com os relacionados por grafo): `mcp.rs`, `rag.rs`,
     `auli-retrieval/src/lib.rs`, `McpList.tsx`, dois manuais e dois docs vivos.
   - **#243** (busca híbrida, fase 0): `auli-core/src/embed.rs`, quase sem sobreposição.

   Os dois estão parados por decisão do user (§46 das pendências). Quem entrar depois reescreve os
   trechos (D-CON-7).
6. **O RJ está no meio do caminho:** a 1ª coleção, os packs e a entrada do registry são de 12/12.

## 6. As ferramentas do MCP (D-CON-2)

| | O que muda | A favor | Contra |
| --- | --- | --- | --- |
| **(a) manter os nomes** | só o valor do `colecao` muda (`pareceres` vira apelido) | zero quebra para quem chama | o rename fica pela metade justamente no nome que o usuário mais vê; `buscar_pareceres` com `colecao: "consultas"` |
| **(b) par novo + antigas com prazo** (decidida, user 12/12) | entram `buscar_consultas`/`obter_consulta`, simétricas a `buscar_acordaos`/`obter_acordao` e `buscar_legislacao` (cada uma só da sua coleção); as antigas seguem, com o `colecao` de hoje, até o prazo, e cada chamada a elas traz o aviso da troca (o mecanismo do `tarf`: 2º bloco do resultado) | ninguém quebra até o prazo; depois, um conjunto regular de ferramentas, uma por coleção | até o prazo a lista tem duas ferramentas a mais, e o modelo pode escolher a antiga: as descrições das antigas precisam dizer "obsoleta, use `buscar_consultas`" |
| **(c) nome neutro** | `buscar_jurisprudencia`/`obter_documento`, para todas as coleções | um nome que não precisa mudar se vier outra coleção | troca de nome sem pedido; o vocabulário das outras ferramentas (`buscar_acordaos`, `buscar_legislacao`) é por coleção |

## 7. Migração dos dados

A ordem é a do `tarf`: a árvore muda o `docs_hash`, e o boot recusa até o `build-packs` rodar.
**Não reiniciar o servidor no meio.**

1. Merge do código (o binário novo só lê `docs/consultas/` e `<id>-consultas.json`).
2. Por entidade com a coleção (rs, sc, pr, sp, rj):
   - `mv data/<id>/docs/pareceres data/<id>/docs/consultas`;
   - `mv data/<id>/raw/cache/pareceres data/<id>/raw/cache/consultas` (o namespace do cache segue o
     nome; no RJ é o que evita baixar de novo os ~546 PDFs numa reconstrução);
   - **apagar** os `ref/<id>-portal-pareceres.txt` (RS, SC, PR, SP; 184 MB) — o bootstrap sai do
     código (D-CON-6). Os `ref/<id>-pareceres-temp.txt` não existem mais no disco e nenhum código os
     grava: só sobraram em comentários dos scrapers, que o rename corrige;
   - RS: regerar o `dispositivos-index.json` pelo `canonizar` (determinístico, sem LLM), para o
     campo sair com o nome novo; até lá, o `serde(alias = "pareceres")` lê o arquivo de antes
     (D-CON-6);
   - **as datas (D-CON-9):** o hash da árvore (`hash_docs_map`) e o do zip (`hash_fontes`) levam o
     caminho de cada arquivo, que vira `consultas/…`, e hash diferente leva `hoje` (D-ATU-1). O
     script recalcula os dois em Python, confere que o de HOJE bate com o gravado (no manifesto e
     no `downloads.json` do último deploy) e só então grava, sob o nome novo, o hash que a árvore
     renomeada vai dar — a data de antes fica. Não bateu (a árvore andou depois do último
     build-packs ou deploy) → aviso, e a data vai para o dia da migração, que aí é a certa.
3. **Vetores (D-CON-4).** O `text_to_embed` da jurisprudência é título, ementa e sinopse
   (`compose_text_to_embed`, `auli-contract/src/lib.rs`), sem o nome da coleção: os vetores de antes
   e de depois são os mesmos.
   - **(a) revetorizar:** `scripts/build-packs.sh <id>` — a rodada **completa**, não a parcial
     `<id> consultas` (a parcial preserva a entrada antiga do manifesto, e o boot recusaria, como no
     `tarf`). No ritmo medido em SC em 05/12 (~3,3 docs/s), 12.216 documentos dão **~61 min**; SP
     sozinho, ~37 min.
   - **(b) reescrever os caminhos e reaproveitar** (**decidida, user 12/12**): um script de uma vez
     renomeia o pack `<id>-pareceres.json` → `<id>-consultas.json` e troca, em cada record,
     `docs/pareceres/` → `docs/consultas/` no `id`. Só isso: o `key_hash` é o hash do
     `text_to_embed` (`key_hash`, `auli-cli/src/update.rs`), e o payload é **sempre reconstruído da
     árvore**, mesmo com o vetor vindo do cache — então o `"kind"` dentro do `document` não precisa
     ser reescrito, o `auli update` regrava. O `auli update` casa por `(id, key_hash)` e reaproveita
     os 12.216 vetores; o `build-packs` completo só regrava manifestos e índices (minutos).
     **Conferência:** a linha `🔢 consultas: N registros — N reaproveitados, 0 a vetorizar` de cada
     entidade; qualquer coisa a vetorizar quer dizer que o script deixou um `id` para trás. Primeiro
     numa cópia do RS (387), num diretório à parte. No `tarf`,
     com 8.312 documentos, a escolha foi revetorizar; aqui são 47% a mais, e o SP sozinho custa quase
     o que o `tarf` custou inteiro.
4. Apagar os órfãos: `<id>-pareceres.json` e `raw/<id>-pareceres-index.json`. O
   `build-frontend-public.sh` copia tudo de `raw/` para o site, então um índice antigo esquecido
   voltaria a ser publicado.
5. Reiniciar o servidor (`./start_server.sh`) e publicar o site (`scripts/deploy-frontend.sh`, a
   partir da `main`).
6. Arquivo: os `.tar.gz` de SP e PR ficam como estão; restaurar deles exige pôr os `.md` em
   `docs/consultas/`.

## 8. Riscos

- **Boot recusando** se o servidor reiniciar entre o `mv` e o `build-packs` (a mesma regra de toda
  coleta).
- **Assistentes configurados** com `buscar_pareceres` ou `colecao: "pareceres"` em prompt: é para eles
  o apelido e as ferramentas antigas com prazo.
- **O modelo escolhendo a ferramenta antiga** enquanto as duas coexistem: a descrição da antiga diz
  que é obsoleta e qual usar.
- **A palavra "consulta" com dois sentidos** na interface (§5, item 2).
- **Testes que dependem do nome:** `kind.rs` (`plural() == as_str()` nos pareceres segue valendo com
  `consultas`), `mcp.rs` (os nomes das ferramentas, o `colecao`), `retrieve_api.rs`, os testes do
  frontend. Cada apelido ganha um teste que falha sem ele (mutação), como no `tarf`.
- **O log de Q&A:** o comentário do `rag.rs` chama o `tipo: pareceres` de "contrato de grep", e o
  `scripts/tools/parity-replay.py` lê esse cabeçalho (`TIPO_COD = {…, "pareceres": 2}`). Ele e quem
  mais ler logs passam a aceitar os dois.
- **Documentação:** os vivos mudam (`README.md`, `docs/auli_operations.md`, `auli_features.md`,
  `auli_code.md`, `auli-frontend/DESCRIPTION.md`, `SCRAPERS.md`, `scripts/README.md`,
  `auli-collections/description.md`, os quatro manuais e o `manuais/README.md`). Os estudos,
  registros e relatórios antigos ficam como estão: descrevem o que era verdade quando foram escritos.

## 9. Decisões para o user

| ID | Pergunta | Recomendação |
| --- | --- | --- |
| D-CON-1 | Nome e escopo | **Decidido (user, 12/12):** `consultas`, a coleção inteira, com apelido na borda (a opção C do `tarf`) |
| D-CON-2 | As ferramentas do MCP: manter os nomes (a), par novo com as antigas até o prazo (b) ou nome neutro (c)? | **Decidido (user, 12/12): (b)** — `buscar_consultas`/`obter_consulta`; `buscar_pareceres`/`obter_parecer` seguem listadas até o prazo do D-CON-3, com o aviso em cada chamada e a descrição dizendo que são obsoletas |
| D-CON-3 | Até quando o nome antigo vale nas bordas — ferramentas antigas, `colecao: "pareceres"`, `/v1/pareceres/list`, `kind` do `/v1/retrieve`, `prompt_pareceres` no registry, o argumento `pareceres` dos scrapers? | **Decidido (user, 12/12): 31/03/2027, a mesma data do apelido `tarf`** — um prazo só para todos os nomes antigos, com o aviso em cada chamada (o texto do `kind::aviso_apelido`, generalizado para mais de um apelido; com a data igual, o `PRAZO_APELIDO_TARF` pode virar o prazo único da tabela) |
| D-CON-4 | Vetores: revetorizar (~61 min, sem ferramenta) ou reescrever os caminhos e reaproveitar (minutos, script de uma vez)? | **Decidido (user, 12/12): reaproveitar** — o script renomeia o pack e troca o `id` de cada record; conferência pelo "0 a vetorizar" (§7, item 3) |
| D-CON-5 | O nome visível: menu, título da aba, seletor do chat, coluna dos Downloads, rótulo no contexto do LLM | **Decidido (user, 12/12): "Consultas Formais"** no menu, no título da aba (`PareceresList.tsx`), no seletor do chat (`textoDosTipos.ts`) e na coluna dos Downloads (`downloads.ts`) — PR #266, em produção 12/12. O "Formais" também desfaz o "Tipo de consulta: Consultas". **No contexto do LLM — decidido (user, 12/12): um rótulo por estado**, como os acórdãos já fazem com o `tribunal` (`EntityConfig::rotulo`). Rótulos **confirmados (user, 12/12)**, tirados do título que cada portal dá aos documentos: RS **Parecer** (382 "PARECER nº…" + 5 "Informação nº…"; o contexto do RS não muda), SC **Consulta COPAT**, PR **Consulta**, SP **Resposta à Consulta Tributária**, RJ **Consulta Tributária**; sem rótulo declarado, o genérico **Consulta**. O rótulo do relacionado vai por extenso por estado (o gênero muda: "Parecer relacionado", "Consulta relacionada"); hoje só o RS tem o grafo. Só o singular varia: o plural (`titulo`) aparece só no aviso "ainda não está disponível", que é das entidades SEM a coleção. Cada prompt de SC, PR, SP e RJ passa a nomear o seu rótulo no lugar de "Parecer ou Parecer relacionado" |
| D-CON-6 | Até onde vai o nome novo nos identificadores internos: módulos `pareceres.rs` dos scrapers, `emitir_pareceres` do kit, `derive_pareceres`, `PareceresList`/`PareceresAccordion`, a seção `id: "pareceres"`, o namespace de cache, os `ref/*.txt` do bootstrap, o campo `pareceres` do grafo do RS? | **Decidido (user, 12/12): trocar tudo**, como o `tarf` (D-ACO-4) — componentes, seção, kit, módulos dos scrapers, constantes do `rag`, namespace do cache, campo do grafo —, com `serde(alias = "pareceres")` na leitura do grafo e `pareceres` como apelido do argumento dos scrapers até 31/03/2027. A seção `id` só existe nos ids internos da página (não vai à URL nem ao `localStorage`), então trocá-la não quebra nada para o usuário. **O bootstrap sai (user, 12/12):** `derive_pareceres.rs`, o subcomando `auli-collections <id> pareceres` e o parágrafo do `auli_operations.md` são apagados no PR, e os quatro `ref/<id>-portal-pareceres.txt` (184 MB) na migração (§7). Sem uso desde a G5 (08/2026), e perigoso: rodado no SP, devolveria à árvore as ~8.500 consultas 2012–2019 cortadas em 07/11 (o `.txt` ainda tem as 15.605); o do PR é a versão PDF de antes do Folio. Nada se perde: o SP antigo está no `.tar.gz`, e os de SC e RS são subconjuntos das árvores de hoje (1.743 de 1.761, 372 de 387) |
| D-CON-7 | Ordem com os PRs #242 e #243 | **Decidido (user, 12/12): o rename entra primeiro; os dois seguem parados** (§46 do `auli_pendencias`) e, quando voltarem, se refazem uma vez sobre os nomes finais. Os dois já precisam de retrabalho de qualquer jeito (12/12): o **#242** conflita com a `main` em 5 arquivos (`mcp.rs`, `McpList.tsx`, `auli_code.md` e os dois manuais do MCP), e 53 das 247 linhas que ele acrescenta falam em parecer — a função vai para o `buscar_consultas` (o `buscar_pareceres` obsoleto usa o mesmo código até 31/03/2027); o **#243** casa sem conflito de texto mas **não compila mais**: o `fase0_hibrida.rs` usa `Kind::Tarf`, que o rename do `tarf` tirou em 05/12 — volta com `Kind::Acordaos` e `Kind::Consultas` |
| D-CON-8 | O vetor `pareceres` da resposta do `POST /v1/retrieve` (consultas e acórdãos): fica, por ser contrato público, ou troca? | **Decidido (user, 12/12): sai, sem apelido** — vira `jurisprudencia` (o nome que o handler e o frontend já usam para consultas + acórdãos); `ParecerHit`/`decode_parecer` viram `JurisprudenciaHit`/`decode_jurisprudencia` (D-CON-6) |
| D-CON-9 | O "atualizado em" das consultas (aba) e do zip do estado (Downloads), que a migração levaria ao dia dela sem conteúdo novo | **Decidido (user, 12/12): ficam as datas de antes** — um passo do script de migração (§7) |

## 10. Plano de implementação (depois das decisões)

1. **Fechar o RJ com o nome de hoje:** packs (12/12), PR do registry (`rj` ganha a coleção), deploy
   do site e reinício do servidor.
2. **PR de código, um só:**
   - `Kind::Consultas` e os apelidos na borda (generalizar `parse_publico`/`aviso_apelido` para uma
     tabela de apelidos com prazo);
   - corpus, update, MCP (ferramentas novas e antigas, D-CON-2), rota, rag (rótulos), bundle,
     índice, sinopse, grafo, scrapers (`DOCS_DIR`, comando, cache), registry (`collections`,
     `prompt_consultas`), prompts `<id>-consultas.txt`, frontend (`Collection`, seção, tipo `"2"`,
     componentes, textos, `gen-frontend-entities`) e scripts;
   - mutação de cada apelido: sem ele, o teste do nome antigo falha.
3. **O script de migração dos packs** (D-CON-4 = reaproveitar), testado num diretório à parte com
   a cópia de um estado pequeno (RS, 387) antes dos outros.
4. **Migração** (§7) logo depois do merge, sem reiniciar o servidor no meio.
5. **Verificação:**
   - `listar_entidades` mostra `consultas` nos cinco;
   - `buscar_consultas` responde, e `buscar_pareceres` também, com o aviso;
   - `colecao: "pareceres"` responde com o aviso;
   - a aba carrega nos cinco estados, e o zip traz `consultas/`;
   - `grep -r "docs/pareceres" data/*/packs` vazio;
   - no RS, os relacionados por grafo seguem vindo.
6. **Docs vivos e manuais** no mesmo PR, com o prazo.
