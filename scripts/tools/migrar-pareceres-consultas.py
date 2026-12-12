#!/usr/bin/env python3
"""Migração de uma entidade da coleção `pareceres` para `consultas` (docs/ESTUDO-Pareceres-Rename.md §7).

Uso:  python3 scripts/tools/migrar-pareceres-consultas.py <id> [--data <raiz>]
      (<raiz> = a pasta que contém data/<id>/; padrão: data/ na raiz do repo)

Faz, para UMA entidade, só o que é mecânico e local — nada de rede, nada de LLM, nada de embedding:

  1. `docs/pareceres/`        → `docs/consultas/`        (a árvore; o binário novo só lê esta)
  2. `raw/cache/pareceres/`   → `raw/cache/consultas/`   (o namespace do cache dos scrapers)
  3. `packs/<id>-pareceres.json` → `packs/<id>-consultas.json`, com o `id` de cada registro trocado de
     `docs/pareceres/…` para `docs/consultas/…` — e SÓ isso (D-CON-4).

Por que o passo 3 basta para reaproveitar os vetores: o `auli update` casa cada documento da árvore
com o pack anterior por `(doc_path, key_hash)`. O `key_hash` é o hash do `text_to_embed`, que não leva
o nome da coleção; o `doc_path` é o `id` reescrito aqui. O payload (`document`) é sempre reconstruído
da árvore, então o `"kind":"pareceres"` dentro dele não precisa ser tocado.

Depois deste script, para a mesma entidade:
  - `scripts/build-packs.sh <id>` — a rodada COMPLETA, não a parcial; conferir a linha
    `🔢 consultas: N registros — N reaproveitados, 0 a vetorizar` (algo a vetorizar = id esquecido);
  - apagar `raw/<id>-pareceres-index.json` (o `build-frontend-public.sh` copia tudo de `raw/`).
O servidor em execução lê os corpos de `docs/pareceres/`: entre o passo 1 e o reinício com o binário
novo, as consultas dele saem degradadas. Rodar o build logo em seguida e reiniciar.

Recusa (sem mexer em nada) se a entidade já tiver `docs/consultas/` ou `packs/<id>-consultas.json`.
"""

import argparse
import json
import os
import sys
from pathlib import Path

ANTIGO = "pareceres"
NOVO = "consultas"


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


def main() -> None:
    raiz_repo = Path(__file__).resolve().parents[2]
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("id")
    ap.add_argument("--data", type=Path, default=raiz_repo / "data")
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

    print(f"✅ {args.id}: agora rode `scripts/build-packs.sh {args.id}` e confira "
          f"'🔢 {NOVO}: … 0 a vetorizar'; depois apague raw/{args.id}-{ANTIGO}-index.json")


if __name__ == "__main__":
    main()
