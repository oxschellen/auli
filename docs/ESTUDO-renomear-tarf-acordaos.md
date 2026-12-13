# ESTUDO — Renomear a coleção `tarf` para `acordaos`

**Pedido (05/12/2026):** trocar o diretório `data/<id>/docs/tarf/` por `data/<id>/docs/acordaos/`.

**Motivo de fundo:** desde o #249 a coleção `tarf` guarda os acórdãos de **dois** tribunais, o TARF do
RS e o TAT de SC, e a UI já diz só "Acórdãos". O nome do diretório (e de tudo o que ele arrasta) é
o último lugar que ainda chama de "TARF" um acórdão catarinense.

Este estudo mapeia o que muda, propõe o escopo e registra as decisões.

> **Decidido e implementado em 05/12/2026** (branch `refactor/tarf-para-acordaos`): o user escolheu
> a convenção (1) do §9 para o argumento dos scrapers; nas outras, valeram as recomendações —
> **D-ACO-1 = C** (a coleção inteira vira `acordaos`, com apelido `tarf` na borda pública: o
> `colecao` do MCP, a rota `/v1/{kind}/list` e o campo `prompt_tarf` do registry), **D-ACO-2** =
> apelido até um PR próprio que o remova, **D-ACO-3 = revetorizar**, **D-ACO-4** = trocar todo
> identificador (seção `acordaos` do frontend, `AcordaosList`, `prompt_acordaos`,
> `config/prompts/<id>-acordaos.txt`, cache e anomalias do RS) e o argumento dos scrapers (§9),
> com `tarf`/`tat` como apelidos. As ferramentas avulsas `auli-server/tools/anon-tarf` e
> `converter-fmt-md` ficaram como estão: são de uso único, fora do pipeline.

> **D-ACO-2 revista em 06/12/2026 (decisão do user):** o apelido `tarf` **não** sai na próxima revisão
> do MCP — muitos usuários o mandam. Os dois nomes convivem **até 31/03/2027** (prazo estendido de
> 06/03 para 31/03 no mesmo dia), e toda chamada com o nome antigo recebe um aviso da troca e do
> prazo, com o mesmo texto em toda borda (`kind::aviso_apelido`):
> - MCP (`colecao: "tarf"`, #252): num 2º bloco do resultado (o 1º segue sendo só o JSON) ou ao fim
>   da mensagem de erro;
> - `/v1/tarf/list` e o `kind: "tarf"` do `/v1/retrieve`: num campo `"aviso"` do JSON, ausente para
>   quem usa o nome novo — quem lê a resposta é, em geral, uma IA, e um campo ela lê (um cabeçalho
>   `Sunset`, não).
>
> A aba MCP da UI e os quatro manuais anunciam a mesma data (`PRAZO_APELIDO_TARF` em
> `auli-contract/src/kind.rs` e em `McpList.tsx`). A remoção, em todas as bordas, é o PR próprio
> de depois do prazo.

## 1. Recomendação

**Renomear a coleção inteira, não só o diretório (opção C, §4):** `tarf` → `acordaos` em todos os
papéis do nome, com **alias `tarf`** nas superfícies públicas (MCP, rota HTTP, registry) por uma
transição. Renomear só o diretório cria um segundo nome para a mesma coleção, que é exatamente o
defeito que o enum `Kind` existe para impedir (§2).

**A migração dos dados tem dois custos possíveis (D-ACO-3):** revetorizar tudo, ~42 min, sem
ferramenta nova; ou reescrever os caminhos dentro dos packs e reaproveitar os vetores, ~1 min,
com um script de uma vez só.

## 2. O que o nome `tarf` é hoje

O `Kind::as_str()` (`auli-contract/src/kind.rs`) diz, na doutrina do projeto:

> O nome da coleção. **É o mesmo string em todos os papéis**, de propósito: o subdiretório da árvore
> (`docs/<kind>/`), o sufixo da coleção vetorial (`<id>-<kind>`), o nome do pack, o parâmetro da rota
> `/v1/{kind}/list`, o rótulo do `registry.toml` e o argumento da CLI.

E o cabeçalho do módulo conta por que: antes do enum, o nome era um literal repetido em oito
lugares, e errar um deles "compila, roda e só aparece na tela do usuário (um `docs/tarf` lido para
dentro do pack de pareceres…)". Então o diretório **não é** um nome à parte: ele é o `as_str()` da
coleção, e o mesmo texto está gravado nos dados (§3.2).

**O que não muda em nenhuma opção:** a **sigla TARF**, nome do tribunal do RS. Ela é o
`tribunal` padrão do registry, aparece nos prompts e no marcador do contexto do LLM ("Acórdão TARF"
no RS, "Acórdão TAT" em SC) e não é identificador de coleção.

## 3. Inventário

### 3.1 Código (≈35 arquivos com o identificador minúsculo)

| Área | Onde | O que carrega o nome |
| --- | --- | --- |
| Contrato | `auli-contract/src/kind.rs`, `lib.rs` | `Kind::Tarf`, `as_str() = "tarf"`, `serde(rename_all = "lowercase")` (o `"kind":"tarf"` gravado nos packs), testes que **recusam** `"acordaos"` como nome (`kind.rs:196`) |
| Núcleo | `auli-core/src/corpus.rs`, `manifest.rs` | `corpus::TARF` (`kind: "tarf"`); o mapa de hashes da árvore é lido do disco (uma chave por subpasta de `docs/`) |
| Servidor | `auli-cli/src/update.rs`, `entities.rs`, `mcp.rs`, `rag.rs`, `bundle.rs`, `api/` | `--kind tarf`; `prompt_tarf`/`tarf_prompt`; `KIND_TARF` e `colecao: 'tarf'` no MCP (teste recusa `"acordaos"`, `mcp.rs:724`); `QueryType::ColecaoUnica(Tarf).label() = "tarf"` (vai para o log); pasta do bundle; rota `/v1/{kind}/list` |
| Recuperação | `auli-retrieval/src/lib.rs` | testes com `Kind::Tarf` |
| Coleções | `auli-collections/src/indice.rs`, `main.rs` | `indice tarf` (CLI), `docs_dir` = `docs/<as_str>` |
| Scrapers | `auli-scraper-rs/src/tarf.rs`, `main.rs`; `auli-scraper-sc/src/tat.rs` | `DOCS_DIR = "../data/<id>/docs/tarf"`, `ANOMALIAS = ../data/rs/raw/tarf-anomalias.txt`, cache `raw/cache/tarf`, comando `auli-scraper-rs tarf` |
| Frontend | `contexto/entities.ts` (gerado), `secoes/registro.ts`, `chat/lib/tipoDeConsulta.ts`, `jurisprudencia/TarfList.tsx`, `mcp/McpList.tsx`, testes | `Collection = … \| "tarf"`; seção `id: "tarf"` (âncora dos ids `tab-tarf`/`tabpanel-tarf`); tipo `"3"` → `"tarf"`; o índice `<id>-tarf-index.json` |
| Config | `config/registry.toml`, `config/prompts/{rs,sc}-tarf.txt` | `collections = [… "tarf" …]` em rs e sc; o campo `prompt_tarf` |
| Scripts | `build-packs.sh`, `deploy-frontend.sh`, `tools/mcp-smoke.sh`, `tools/update-rs-*.sh`, `tools/rs-do-zero.sh`, `tools/gen-frontend-entities.mjs` | argumento `tarf`, mensagens e o smoke do MCP |

### 3.2 Dados em disco (fora do git)

| Caminho | Conteúdo |
| --- | --- |
| `data/rs/docs/tarf/`, `data/sc/docs/tarf/` | 4.713 + 3.599 `.md` |
| `data/{rs,sc}/packs/<id>-tarf.json` | 69 MB + o de SC. **Cada record grava o nome três vezes:** `id` = `docs/tarf/<slug>.md`, `doc_path` idem e `"kind":"tarf"` no documento |
| `data/{rs,sc}/packs/<id>.manifest.json` | `collections[].kind = "tarf"`, `file = "<id>-tarf.json"`, `docs_hashes["tarf"]` |
| `data/{rs,sc}/raw/<id>-tarf-index.json` | o índice da aba |
| `data/rs/raw/tarf-anomalias.txt`, `data/rs/raw/cache/tarf/` | anomalias e cache do scraper do RS |
| `data/rs/arquivo/rs-tarf-2005-2019.tar.gz` | os 17.802 `.md` arquivados (D-TARF-9). **Apagado em 06/12/2026** a pedido do user (nota no §5, item 6) |
| `data/rs/arquivo/packs-bge-m3-q-int8/rs-tarf.json` | backup do pack INT8 |

### 3.3 Superfícies públicas — o que um cliente de fora enxerga

| Superfície | Hoje | Efeito da troca |
| --- | --- | --- |
| MCP `buscar_pareceres` / `obter_parecer` | `colecao: "tarf"` (e as instruções do servidor MCP citam `'tarf'`) | IAs já configuradas mandam `"tarf"`: sem alias, passam a receber erro |
| MCP `listar_entidades` | "… 4712 tarf …" | só o texto muda |
| HTTP `GET /v1/{kind}/list` | `/v1/tarf/list` | quebra quem chama pela URL antiga (o frontend não chama) |
| Site estático | `public/<id>/<id>-tarf-index.json` | o deploy publica o nome novo; o frontend publicado junto lê o novo |
| Downloads | pasta `tarf/` dentro de `<id>.zip` | quem baixou tem a pasta antiga; o próximo zip vem com `acordaos/` |
| Log de Q&A | rótulo `tarf` do tipo de consulta | log antigo fica com `tarf`; quem analisa logs precisa aceitar os dois |

**Não mudam:** o tipo de consulta do chat é o **número** `"3"` (o `localStorage` grava `"3"`, e o
histórico do chat também), e as abas persistem ids de entidade, não de coleção. Nenhum dado do
navegador do usuário quebra.

## 4. Opções

| | O que muda | A favor | Contra |
| --- | --- | --- | --- |
| **A. Só o diretório** | `docs/tarf` → `docs/acordaos`; o resto segue `tarf` | diff pequeno | quebra a doutrina do `Kind`: precisa de um `Kind::dir()` separado do `as_str()`, e o pack passa a ter `id = docs/acordaos/…` com `"kind":"tarf"` — dois nomes para a mesma coisa, o defeito que o enum veio matar |
| **B. A coleção inteira** | `Kind::Tarf` → `Kind::Acordaos` (`as_str = "acordaos"`), em todos os papéis do §3 | um nome só, de novo | quebra clientes externos de uma vez (MCP, rota) |
| **C. B + alias na borda** (recomendada) | B, e a borda pública **aceita** `tarf` por uma transição: `Kind::parse("tarf")` → `Acordaos` só na entrada do MCP e da rota; `serde(alias = "tarf")` para ler packs antigos; `prompt_tarf` aceito como alias de `prompt_acordaos` no registry | ninguém de fora quebra; o nome interno é um só | o alias precisa de data para sair (D-ACO-2) |

## 5. Migração dos dados (opção B/C)

A ordem importa: a árvore muda o `docs_hash`, e o boot recusa até o `build-packs` rodar (como em
qualquer mexida na árvore). **Não reiniciar o servidor no meio.**

1. Merge do código (o binário novo só lê `docs/acordaos/` e o pack `<id>-acordaos.json`).
2. Por entidade com a coleção (rs, sc):
   - `mv data/<id>/docs/tarf data/<id>/docs/acordaos`;
   - `mv data/<id>/raw/<id>-tarf-index.json …-acordaos-index.json` (ou deixar o `build-packs`
     derivar de novo);
   - no RS, `raw/tarf-anomalias.txt` → `acordaos-anomalias.txt` e `raw/cache/tarf` →
     `raw/cache/acordaos`, se o scraper mudar o namespace do cache (D-ACO-4).
3. **Vetores (D-ACO-3):**
   - **(a) revetorizar:** `scripts/build-packs.sh <id>` — a rodada **COMPLETA**, não a parcial
     `<id> acordaos`. A parcial preserva verbatim as entradas do manifesto que não rodaram
     (`mesclar_parcial`, D-DH-3), e a entrada antiga `tarf` — com o hash de uma `docs/tarf/` que
     já não existe — ficaria lá e faria o boot recusar. A completa reescreve o manifesto do zero; as
     outras coleções reaproveitam os vetores e passam rápido. Sem ferramenta nova. Custo medido
     em 05/12: SC levou 18 min para 3.599 (~3,3/s), então RS ~24 min, **~42 min no total**. Mesmo
     modelo (BGE-M3 FP32, PR #219) e mesmo texto, então os vetores saem iguais aos de hoje.
   - **(b) reescrever os caminhos no pack e reaproveitar:** um script de uma vez reescreve em cada
     record `id`/`doc_path` (`docs/tarf/` → `docs/acordaos/`) e `"kind"`, e renomeia o arquivo. O
     `auli update` casa por `(id, key_hash)` (`update.rs`, `vetores_reaproveitaveis`): com o `id`
     novo, **reaproveita os 8.312 vetores**, e o `build-packs` só regrava o manifesto (~1 min).
     Custa escrever e testar o script, que não serve para mais nada depois.
4. Apagar os órfãos: `data/<id>/packs/<id>-tarf.json` e `data/<id>/raw/<id>-tarf-index.json` (o
   `build-frontend-public.sh` refaz `public/<id>/` copiando tudo de `raw/`, então um índice antigo
   esquecido ali voltaria ao site).
5. Reiniciar o servidor (`./start_server.sh`) e publicar o site (`scripts/deploy-frontend.sh`: o
   índice e o zip com o nome novo).
6. **Arquivo:** o `rs-tarf-2005-2019.tar.gz` fica como está (é histórico); restaurar dele exige
   trocar o prefixo na extração (`tar --transform 's|docs/tarf/|docs/acordaos/|'`), o que vale
   anotar no próprio `docs/auli_operations.md`. O backup INT8 `packs-bge-m3-q-int8/rs-tarf.json` é
   de um modelo aposentado e não precisa migrar.

   > **Nota (06/12/2026):** o `rs-tarf-2005-2019.tar.gz` foi **apagado** a pedido do user, depois
   > da migração em produção. Não há mais cópia local dos 17.802 acórdãos de 2005–2019; recuperá-los
   > é recoletar do portal do TARF, baixando o `ANO_MINIMO` do `auli-scraper-rs/src/tarf.rs` (sem
   > passo de LLM: o `## resumo` nasce na coleta). Na conferência antes de apagar, os `.md` estavam na
   > raiz do tar (`acordao-004-19.md`), sem o prefixo `docs/tarf/` que o parágrafo acima supunha. No
   > mesmo dia foram apagados também os packs e índices pré-rename guardados em
   > `data/<id>/arquivo/tarf-pre-rename-20261205/`.

## 6. Riscos

- **Boot recusando** se o servidor reiniciar entre o `mv` e o `build-packs` — o mesmo risco de toda
  coleta, com a mesma regra.
- **Clientes do MCP** com `colecao: "tarf"` gravado em prompt ou configuração: o alias (opção C)
  existe para eles.
- **O `id: "tarf"` da seção** ancora `tab-tarf`/`tabpanel-tarf`, e o registro avisa "o id NÃO muda".
  Ninguém persiste esse id, mas se algum teste e2e ou link externo usar a âncora, ele muda junto
  (D-ACO-4).
- **Testes que hoje recusam `"acordaos"`** (`kind.rs`, `mcp.rs`) viram o contrário: o nome passa a
  ser o válido, e `"tarf"` vira o alias (ou o erro, depois da transição).
- **Documentação:** 35 arquivos de `docs/` citam `tarf`. Os vivos (`auli_operations.md`,
  `auli_features.md`, `auli_code.md`, `DESCRIPTION.md`, `SCRAPERS.md`, `scripts/README.md`) mudam;
  os estudos, registros e relatórios antigos ficam como estão, porque descrevem o que era verdade
  quando foram escritos.

## 7. Decisões para o user

| ID | Pergunta | Recomendação |
| --- | --- | --- |
| D-ACO-1 | Escopo: só o diretório (A), a coleção inteira (B) ou B com alias na borda (C)? | **C** |
| D-ACO-2 | Por quanto tempo o alias `tarf` fica aceito no MCP, na rota e no registry? | até a próxima revisão do MCP, com aviso no `listar_entidades`; sai num PR próprio |
| D-ACO-3 | Vetores: revetorizar (~42 min, sem ferramenta) ou reescrever os caminhos no pack (~1 min, script de uma vez)? | **revetorizar**: o custo é de uma vez, e não deixa ferramenta órfã |
| D-ACO-4 | Até onde vai o nome novo: o `id` da seção do frontend, o componente `TarfList`, os arquivos de prompt `<id>-tarf.txt`, o argumento dos scrapers (`auli-scraper-rs tarf`, `auli-scraper-sc tat`), o cache do RS? | trocar tudo o que é identificador (seção, componente, campo `prompt_acordaos`, arquivos de prompt) **e o argumento dos scrapers** (§9) |

## 8. Plano de implementação (depois das decisões)

1. **PR de código** (um só, porque o nome é um só):
   - `Kind::Acordaos` e alias;
   - corpus, update, MCP, rota, rag, bundle, índice, scrapers (`DOCS_DIR`), registry
     (`collections`, `prompt_acordaos`), prompts, frontend (`Collection`, seção, tipo `"3"`,
     componente, `gen-frontend-entities`) e scripts;
   - os testes que recusavam `"acordaos"` passam a recusar outro nome inválido;
   - verificação por mutação do alias: sem ele, o teste de `colecao: "tarf"` falha.
2. **Migração** (§5), logo depois do merge, com o servidor parado ou sem reiniciar no meio.
3. **Verificação:**
   - `listar_entidades` mostra `acordaos` em rs e sc;
   - `buscar_pareceres` responde com `colecao: "acordaos"` e também com `"tarf"`;
   - a aba "Acórdãos" carrega nos dois estados;
   - o zip traz a pasta `acordaos/`;
   - `grep -r "docs/tarf" data/*/packs` vazio.

## 9. O argumento dos scrapers: nome da coleção, não do tribunal

Hoje "tarf" faz dois papéis: é a **sigla do tribunal** do RS (a fonte) e o **nome da coleção** (o
destino, `docs/tarf/`). No argumento dos scrapers, os dois se misturam:

```bash
auli-scraper-rs faqs        # coleta FAQs      → data/rs/docs/faqs/
auli-scraper-rs servicos    # coleta serviços  → data/rs/docs/servicos/
auli-scraper-rs pareceres   # coleta pareceres → data/rs/docs/pareceres/
auli-scraper-rs tarf        # coleta acórdãos  → data/rs/docs/tarf/    (coleção ou tribunal?)
auli-scraper-sc tat         # coleta acórdãos  → data/sc/docs/tarf/    (tribunal: foge do padrão)
```

Depois do rename, duas convenções são possíveis:

| | RS | SC | A favor | Contra |
| --- | --- | --- | --- | --- |
| **(1) argumento = coleção** (recomendada) | `auli-scraper-rs acordaos` | `auli-scraper-sc acordaos` | um nome só do começo ao fim: coleta `acordaos`, vetoriza `acordaos` (`build-packs.sh <id> acordaos`), grava em `acordaos/` — como `faqs`, `servicos` e `pareceres`. Cada scraper já sabe qual tribunal visita | muda o hábito de quem roda os comandos |
| (2) argumento = tribunal | `auli-scraper-rs tarf` | `auli-scraper-sc tat` | lê bem ("coletar o TARF") | a coleção fica com três nomes (`tarf`, `tat`, `acordaos`), e o argumento quer dizer coisas diferentes nos dois scrapers |

Na (1), `tarf` e `tat` podem seguir aceitos como **apelidos** do argumento por um tempo, como o
alias do MCP (D-ACO-2), para não quebrar o hábito de quem roda os scripts.
