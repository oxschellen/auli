#!/usr/bin/env python3
"""Migração de uma entidade da coleção `pareceres` para `consultas` (docs/ESTUDO-Pareceres-Rename.md §7).

Uso:  python3 scripts/tools/migrar-pareceres-consultas.py <id> [--data <raiz>] [--downloads <arq>]
      (<raiz> = a pasta que contém data/<id>/; padrão: data/ na raiz do repo;
       <arq> = o downloads.json do último deploy; padrão: auli-frontend/public/downloads/downloads.json)

Faz, para UMA entidade, só o que é mecânico e local — nada de rede, nada de LLM, nada de embedding:

  1. `docs/pareceres/`        → `docs/consultas/`        (a árvore; o binário novo só lê esta)
  2. `raw/cache/pareceres/`   → `raw/cache/consultas/`   (o namespace do cache dos scrapers)
  3. `packs/<id>-pareceres.json` → `packs/<id>-consultas.json`, com o `id` de cada registro trocado de
     `docs/pareceres/…` para `docs/consultas/…` — e SÓ isso (D-CON-4).
  4. As duas datas de "atualizado em" ficam as de antes do rename (decisão do user, 12/12/2026):
     - a da aba, `atualizado_em` do `packs/<id>.manifest.json` (D-ATU-1). O `auli update` só mantém a
       data de uma coleção quando o hash da árvore dela (`hash_docs_map`, auli-core/src/manifest.rs)
       é o do manifesto anterior — e esse hash leva o caminho de cada arquivo, que vira
       `consultas/…`. O script grava no manifesto, sob a chave `consultas`, o hash que a árvore
       renomeada vai dar e a data que a `pareceres` tinha;
     - a do zip do estado, `atualizado_em` do `downloads.json`, pelo mesmo motivo (`hash_fontes`,
       auli-cli/src/bundle.rs). O script troca o `conteudo_sha256` do estado pelo que o
       `auli bundle` do próximo deploy vai calcular com a pasta nova.
     Os dois hashes são réplicas em Python do Rust, e a réplica se confere sozinha: o hash da árvore
     de HOJE tem de bater com o gravado antes de o novo ser escrito. Não bateu — a árvore andou
     depois do último build-packs/deploy, e então a data de hoje é a certa, ou a réplica divergiu do
     Rust — e aquela data fica como está (vai para o dia da migração), com aviso. Nenhum hash que
     não conferiu é gravado.

Por que o passo 3 basta para reaproveitar os vetores: o `auli update` casa cada documento da árvore
com o pack anterior por `(doc_path, key_hash)`. O `key_hash` é o hash do `text_to_embed`, que não leva
o nome da coleção; o `doc_path` é o `id` reescrito aqui. O payload (`document`) é sempre reconstruído
da árvore, então o `"kind":"pareceres"` dentro dele não precisa ser tocado.

Depois deste script, para a mesma entidade:
  - `scripts/build-packs.sh <id>` — a rodada COMPLETA, não a parcial; conferir a linha
    `🔢 consultas: N registros — N reaproveitados, 0 a vetorizar` (algo a vetorizar = id esquecido)
    e, na `📅 Atualizado em:`, a data de `consultas` igual à que este script anunciou;
  - apagar `raw/<id>-pareceres-index.json` (o `build-frontend-public.sh` copia tudo de `raw/`).
O servidor em execução lê os corpos de `docs/pareceres/`: entre o passo 1 e o reinício com o binário
novo, as consultas dele saem degradadas. Rodar o build logo em seguida e reiniciar.

Recusa (sem mexer em nada) se a entidade já tiver `docs/consultas/` ou `packs/<id>-consultas.json`.
"""

import argparse
import hashlib
import json
import os
import sys
from pathlib import Path

ANTIGO = "pareceres"
NOVO = "consultas"

FNV_BASE, FNV_PRIMO, MASCARA_64 = 0xCBF29CE484222325, 0x100000001B3, (1 << 64) - 1


def falha(msg: str) -> None:
    print(f"❌ {msg}", file=sys.stderr)
    sys.exit(1)


def reescrever_pack(origem: Path, destino: Path) -> int:
    """Reescreve os `id` de `docs/pareceres/` para `docs/consultas/`; devolve quantos registros.

    A troca é no TEXTO do arquivo, não por json.load/dump: assim os embeddings saem byte a byte
    iguais. A conferência depois lê o resultado como JSON e exige que TODO id tenha o prefixo novo.
    """
    texto = origem.read_text(encoding="utf-8")
    velho, novo = f'"id":"docs/{ANTIGO}/', f'"id":"docs/{NOVO}/'
    trocas = texto.count(velho)
    saida = texto.replace(velho, novo)

    registros = json.loads(saida)["records"]
    ids_fora = [r["id"] for r in registros if not r["id"].startswith(f"docs/{NOVO}/")]
    if ids_fora:
        falha(f"{len(ids_fora)} id(s) sem o prefixo novo depois da troca, ex.: {ids_fora[:3]}")
    if trocas != len(registros):
        falha(f"{trocas} trocas para {len(registros)} registros em {origem}")

    tmp = destino.with_name(destino.name + ".tmp")
    tmp.write_text(saida, encoding="utf-8")
    os.replace(tmp, destino)
    return len(registros)


def fnv(acc: int, dados: bytes) -> int:
    """O `fnv_acc` de auli-core/src/manifest.rs: FNV-1a 64 continuando de `acc`."""
    for b in dados:
        acc = ((acc ^ b) * FNV_PRIMO) & MASCARA_64
    return acc


def hashes_da_arvore(docs: Path) -> tuple[str, str]:
    """O `hash_docs_map` de `docs/pareceres/`: com o caminho de hoje e com o de depois do rename.

    Réplica de auli-core/src/manifest.rs: FNV-1a 64 sobre (caminho relativo a `docs/`, bytes) de cada
    arquivo, na ordem do `PathBuf::sort` (componente a componente). Os dois numa passada só: o
    conteúdo é o mesmo, só muda o 1º componente do caminho, e a ordem dos arquivos não muda com ele.
    """
    antes = depois = FNV_BASE
    sub = docs / ANTIGO
    arquivos = sorted((p for p in sub.rglob("*") if p.is_file()), key=lambda p: p.relative_to(sub).parts)
    for p in arquivos:
        rel = p.relative_to(sub).as_posix()
        conteudo = p.read_bytes()
        antes = fnv(fnv(antes, os.fsencode(f"{ANTIGO}/{rel}")), conteudo)
        depois = fnv(fnv(depois, os.fsencode(f"{NOVO}/{rel}")), conteudo)
    return f"{antes:016x}", f"{depois:016x}"


def hash_do_zip(docs: Path, renomeada: bool) -> str:
    """O `hash_fontes` do estado, com a pasta `pareceres` como está ou já como `consultas`.

    Réplica de `descobrir` + `hash_fontes` (auli-cli/src/bundle.rs, com `KINDS_SEGURADOS` vazio):
    sha256 sobre (`<pasta>/<caminho>`, bytes) de cada `.md`, as pastas em ordem de nome — que o rename
    muda: `consultas` vem antes de `faqs` — e os arquivos em ordem de caminho.
    """
    h = hashlib.sha256()
    pastas = sorted((NOVO if renomeada and d.name == ANTIGO else d.name, d) for d in docs.iterdir() if d.is_dir())
    for nome, d in pastas:
        for p in sorted((p for p in d.rglob("*.md") if p.is_file()), key=lambda p: p.relative_to(d).parts):
            h.update(os.fsencode(f"{nome}/{p.relative_to(d).as_posix()}") + b"\0")
            h.update(p.read_bytes() + b"\0")
    return h.hexdigest()


def plano_manifesto(caminho: Path, docs: Path) -> dict | None:
    """O manifesto com o hash e a data das consultas já sob a chave nova, ou None se não há o que manter."""
    if not caminho.is_file():
        print(f"ℹ️  sem {caminho.name} — a data das consultas vai para o dia do build-packs")
        return None
    m = json.loads(caminho.read_text(encoding="utf-8"))
    hashes, datas = m.get("docs_hashes") or {}, m.get("atualizado_em") or {}
    if ANTIGO not in hashes or ANTIGO not in datas:
        print(f"ℹ️  {caminho.name} sem hash ou data de `{ANTIGO}` — a data vai para o dia do build-packs")
        return None
    antes, depois = hashes_da_arvore(docs)
    if antes != hashes[ANTIGO]:
        print(f"⚠️  {caminho.name}: o hash de docs/{ANTIGO}/ ({antes}) não é o gravado ({hashes[ANTIGO]}) — "
              f"a data das consultas vai para o dia do build-packs")
        return None
    del hashes[ANTIGO]
    hashes[NOVO] = depois
    datas[NOVO] = datas.pop(ANTIGO)
    m["docs_hashes"] = dict(sorted(hashes.items()))
    m["atualizado_em"] = dict(sorted(datas.items()))
    return m


def plano_downloads(caminho: Path, entidade: str, docs: Path) -> list | None:
    """O `downloads.json` com o `conteudo_sha256` do estado já com a pasta nova, ou None."""
    if not caminho.is_file():
        print(f"ℹ️  sem {caminho} — a data do zip vai para o dia do próximo deploy")
        return None
    lista = json.loads(caminho.read_text(encoding="utf-8"))
    entrada = next((e for e in lista if e.get("estado") == entidade), None)
    if entrada is None:
        print(f"ℹ️  {caminho.name} sem o zip de {entidade} — nada a manter")
        return None
    if hash_do_zip(docs, renomeada=False) != entrada.get("conteudo_sha256"):
        print(f"⚠️  {caminho.name}: o acervo de {entidade} andou depois do último deploy — "
              f"a data do zip vai para o dia do próximo deploy")
        return None
    entrada["conteudo_sha256"] = hash_do_zip(docs, renomeada=True)
    return lista


def gravar_json(caminho: Path, dados) -> None:
    tmp = caminho.with_name(caminho.name + ".tmp")
    tmp.write_text(json.dumps(dados, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    os.replace(tmp, caminho)


def main() -> None:
    raiz_repo = Path(__file__).resolve().parents[2]
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("id")
    ap.add_argument("--data", type=Path, default=raiz_repo / "data")
    ap.add_argument("--downloads", type=Path,
                    default=raiz_repo / "auli-frontend" / "public" / "downloads" / "downloads.json")
    args = ap.parse_args()

    base = args.data / args.id
    docs_velho, docs_novo = base / "docs" / ANTIGO, base / "docs" / NOVO
    cache_velho, cache_novo = base / "raw" / "cache" / ANTIGO, base / "raw" / "cache" / NOVO
    pack_velho = base / "packs" / f"{args.id}-{ANTIGO}.json"
    pack_novo = base / "packs" / f"{args.id}-{NOVO}.json"

    # Todas as recusas antes de qualquer escrita: a migração ou roda inteira, ou não começa.
    if not docs_velho.is_dir():
        falha(f"não existe {docs_velho} — nada a migrar (já migrada, ou a entidade não tem a coleção)")
    for alvo in (docs_novo, cache_novo, pack_novo):
        if alvo.exists():
            falha(f"{alvo} já existe — migração pela metade? Conferir à mão antes de rodar de novo")

    n_md = sum(1 for _ in docs_velho.glob("*.md"))

    # Os planos das datas só LEEM (a árvore ainda com o nome antigo): o que eles gravam vai por último.
    caminho_manifesto = base / "packs" / f"{args.id}.manifest.json"
    manifesto = plano_manifesto(caminho_manifesto, base / "docs")
    downloads = plano_downloads(args.downloads, args.id, base / "docs")

    # O pack primeiro: é o único passo que pode falhar na conferência, e falhar aqui não deixa a
    # árvore movida para trás.
    if pack_velho.is_file():
        n = reescrever_pack(pack_velho, pack_novo)
        pack_velho.unlink()
        print(f"📦 {pack_velho.name} → {pack_novo.name}: {n} registros, ids em docs/{NOVO}/")
    else:
        print(f"ℹ️  sem {pack_velho.name} — o build-packs vai vetorizar tudo")

    docs_velho.rename(docs_novo)
    print(f"🌳 docs/{ANTIGO}/ → docs/{NOVO}/ ({n_md} .md)")

    if cache_velho.is_dir():
        cache_velho.rename(cache_novo)
        print(f"🗄️  raw/cache/{ANTIGO}/ → raw/cache/{NOVO}/")

    # Depois da árvore: se algo acima falhou, o manifesto e o downloads.json ficam intactos e as datas
    # só andam para o dia da migração — a falha barata.
    if manifesto is not None:
        gravar_json(caminho_manifesto, manifesto)
        print(f"📅 {caminho_manifesto.name}: {NOVO} segue em {manifesto['atualizado_em'][NOVO]}")
    if downloads is not None:
        gravar_json(args.downloads, downloads)
        data_zip = next(e["atualizado_em"] for e in downloads if e.get("estado") == args.id)
        print(f"📅 {args.downloads.name}: o zip de {args.id} segue em {data_zip}")

    print(f"✅ {args.id}: agora rode `scripts/build-packs.sh {args.id}` e confira "
          f"'🔢 {NOVO}: … 0 a vetorizar'; depois apague raw/{args.id}-{ANTIGO}-index.json")


if __name__ == "__main__":
    main()
