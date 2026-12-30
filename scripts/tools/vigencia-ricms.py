#!/usr/bin/env python3
"""Aponta os pares do RICMS/RS que precisam de revisão depois de um decreto novo.

O texto consolidado da SEFAZ-RS anota, em cada dispositivo, o número da última alteração
("Alteração 6989"). O `mapa-nomes.csv` da entrega guarda, por par, os dispositivos que ele usa.
Este script compara dois downloads do texto e lista:

  1. pares cujo dispositivo mudou (texto ou número de alteração) — REVER;
  2. pares que só remetem a um dispositivo que mudou — CONFERIR;
  3. dispositivos novos nos artigos já cobertos, ainda sem par — AVALIAR;
  4. prazos escritos nos pares que já venceram ou vencem em breve — PRAZO.

Só lê arquivos e imprime um relatório em Markdown. Não altera nada.

Uso:
  R=data/rs/ref/ricms
  scripts/tools/vigencia-ricms.py --antigo $R/ricms-2026-12-28.txt --novo $R/ricms-AAAA-MM-DD.txt \
      --mapa $R/ricms-mapa-e1.csv [--mapa … até o e6] [--pares DIR] [--hoje AAAA-MM-DD] [--dias 60]

O texto é o que sai de "selecionar tudo e copiar" na página do RICMS (inpKey=109362), salvo em
UTF-8. Guarde cada download em `data/rs/ref/ricms/`: ele é o `--antigo` da próxima vez. Direto em
`data/rs/ref/`, o `build-frontend-public.sh` o copiaria para o site.
"""
import argparse
import csv
import datetime
import re
import sys
from pathlib import Path

ROMANO = r"[IVXLC]+"
ANOTACAO = re.compile(
    r"\((?:Reda[çc][ãa]o|Acres?centad|Revogad|Renumerad|Renomead|Restabelecid|Reintroduzid|Prorrogad|Retificad"
    r"|Transformad|Substitu[ií]d|Suprimid|Numera[çc])[^()]*(?:\([^()]*(?:\([^()]*\)[^()]*)*\)[^()]*)*\)"
)
ORDEM = {"art": 0, "par": 1, "inc": 2, "ali": 3, "num": 4}
MESES = "janeiro fevereiro março abril maio junho julho agosto setembro outubro novembro dezembro".split()


def seguinte(tipo, rotulo):
    """O rótulo que vem depois: b → c, z → aa, 9 → 10."""
    if tipo == "num":
        m = re.match(r"^(.*?)(\d+)$", rotulo)
        return m[1] + str(int(m[2]) + 1) if m else None
    n = 0
    for c in rotulo:
        n = n * 26 + ord(c) - 96
    n += 1
    s = ""
    while n:
        n, k = divmod(n - 1, 26)
        s = chr(97 + k) + s
    return s


def fecho(texto):
    """Último caractere do texto, sem as anotações: ':' abre lista, '.' encerra."""
    s = ANOTACAO.sub("", texto).strip()
    return s[-1:]


def ler(caminho):
    """Texto oficial → {chave do dispositivo: texto}. Chave: ('I', 'art 23', 'inc II', 'nota 04', 'ali b')."""
    linhas = [re.sub(r"[ \t\u00a0]+", " ", x).strip() for x in Path(caminho).read_text(encoding="utf-8").splitlines()]
    nos, pilha, livro, apendice = [], [], None, None
    base = next((x for x in linhas if "Atualizado até o Decreto" in x), "")
    base = re.search(r"Atualizado até o Decreto [^)]*", base)

    def abrir(tipo, rotulo, resto):
        nonlocal pilha
        i = next((k for k, x in enumerate(pilha) if x[0] == "nota"), None)
        if tipo == "nota":
            pilha = pilha[:i] if i is not None else pilha
        else:
            if i is not None:
                if tipo in ("ali", "num"):
                    cauda, fim = pilha[i + 1 :], fecho(nos[-1][1])
                    irmao = next((k for k in range(len(cauda) - 1, -1, -1) if cauda[k][0] == tipo), None)
                    pai = [x for x in pilha[:i] if x[0] == tipo]
                    pai_espera = bool(pai) and seguinte(tipo, pai[-1][1]) == rotulo
                    dentro = False
                    if irmao is not None and seguinte(tipo, cauda[irmao][1]) == rotulo:
                        dentro = not (pai_espera and fim == ".")
                        cauda = cauda[:irmao] if dentro else cauda
                    elif rotulo in ("a", "1") and fim == ":":
                        dentro = True
                    elif irmao is not None and not pai_espera and fim != ".":
                        dentro, cauda = True, cauda[:irmao]
                    if dentro:
                        pilha = pilha[: i + 1] + cauda + [(tipo, rotulo)]
                        nos.append([(livro, *pilha), resto])
                        return
                pilha = pilha[:i]
            while pilha and ORDEM[pilha[-1][0]] >= ORDEM[tipo]:
                pilha.pop()
        pilha = pilha + [(tipo, rotulo)]
        nos.append([(livro, *pilha), resto])

    regras = [
        ("art", re.compile(r"Art\. ?(\d+)[º°o]?(?: ?- ?([A-Z])\b)? ?-?$|Art\. ?(\d+)[º°o]?(?:-([A-Z])\b)? ?- ?")),
        ("par", re.compile(r"§ ?(\d+)[º°o]?(?:-([A-Z])\b)? ?-? ?")),
        ("unico", re.compile(r"Par[áa]grafo [úu]nico ?-? ?")),
        ("nota", re.compile(r"NOTA ?(\d+)?(?:-([A-Z]))? ?- ?")),
        ("inc", re.compile(rf"({ROMANO})(?:-([A-Z]))? ?-(?: |$)")),
        ("ali", re.compile(r"([a-z]{1,2})\)(?: |$)")),
        ("num", re.compile(r"(\d+(?:\.\d+)*(?:-[A-Z])?) ?-(?: |$)")),
    ]
    for x in linhas:
        if not x:
            continue
        m = re.fullmatch(r"LIVRO (I|II|III|IV|V)", x)
        if m:
            livro, apendice, pilha = m[1], None, []
            continue
        m = re.fullmatch(rf"AP[ÊE]NDICE ({ROMANO})(?:-([A-Z]))?", x)
        if m:
            apendice = m[1] + (f"-{m[2]}" if m[2] else "")
            nos.append([("Ap", ("ap", apendice)), ""])
            continue
        if apendice:
            nos[-1][1] += "\n" + x
            continue
        if not livro:
            continue
        if re.fullmatch(rf"(?:T[íi]tulo|Cap[íi]tulo|Se[çc][ãa]o|Subse[çc][ãa]o) {ROMANO}(?:-[A-Z])?", x, re.I):
            pilha = []
            continue
        for tipo, rx in regras:
            m = rx.match(x)
            if not m or (tipo != "art" and not pilha):
                continue
            if tipo == "unico":
                abrir("par", "único", x[m.end() :])
            else:
                g = [k for k in m.groups() if k]
                abrir(tipo, "-".join(g), x[m.end() :])
            break
        else:
            if pilha and nos:
                nos[-1][1] += " " + x
    # A mesma chave pode aparecer mais de uma vez (redações revogadas ao lado da nova): junta tudo.
    d = {}
    for chave, texto in nos:
        k = (chave[0],) + tuple(f"{t} {r}".strip() for t, r in chave[1:])
        d[k] = (d[k] + "\n" + texto) if k in d else texto
    return d, (base[0] if base else "data-base não encontrada")


def alteracao(texto):
    v = [int(x.replace(".", "")) for x in re.findall(r"Altera[çc][ãa]o (\d[\d.]*)", texto)]
    return max(v, default=0)


def chave_de(codigo):
    """'I/23/II/a' → ('I', 'art 23', 'inc II', 'ali a'); 'Ap/IV' → ('Ap', 'ap IV'); 'I/29/§único' idem.

    'I/23/caput' é só o texto do caput, sem o que vem abaixo dele (ver `sob`).
    """
    p = [x for x in codigo.split("/") if x != "caput"]
    if p[0] == "Ap":
        return ("Ap", f"ap {p[1]}")
    k = [p[0], f"art {p[1]}"]
    for x in p[2:]:
        k.append(f"par {x[1:]}" if x.startswith("§") else f"inc {x}" if re.fullmatch(ROMANO, x) else f"ali {x}")
    return tuple(k)


def sob(d, codigo):
    """O dispositivo e tudo o que está abaixo dele."""
    chave = chave_de(codigo)
    if codigo.endswith("/caput"):
        return {chave: d[chave]} if chave in d else {}
    return {k: v for k, v in d.items() if k[: len(chave)] == chave}


def limpo(t):
    return re.sub(r"\s+", " ", ANOTACAO.sub("", t)).strip()


def nome(chave):
    if chave[0] == "Ap":
        return "Apêndice " + chave[1][3:]
    troca = [("art ", "art. "), ("par ", "§ "), ("inc ", ""), ("ali ", ""), ("num ", "")]
    partes = []
    for p in chave[1:]:
        for a, b in troca:
            if p.startswith(a):
                p = b + p[len(a) :]
                break
        partes.append(p)
    return f"Livro {chave[0]}, " + ", ".join(partes)


def diferencas(antigo, novo, codigo):
    a, b = sob(antigo, codigo), sob(novo, codigo)
    out = []
    for k in list(dict.fromkeys([*a, *b])):
        va, vb = a.get(k), b.get(k)
        if va == vb:
            continue
        tipo = "novo" if va is None else "saiu do texto" if vb is None else "revogado" if limpo(va) and not limpo(vb) else "só a anotação" if limpo(va) == limpo(vb) else "texto"
        out.append((k, tipo, alteracao(va or ""), alteracao(vb or ""), limpo(va or ""), limpo(vb or "")))
    return out


def trecho(a, b, n=160):
    """Os dois textos a partir do primeiro ponto em que diferem."""
    i = next((k for k, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
    i = max(0, i - 40)
    return a[i : i + n], b[i : i + n]


def prazos(pasta, hoje, dias):
    fim = hoje + datetime.timedelta(days=dias)
    for f in sorted(Path(pasta).rglob("*.md")):
        corpo = f.read_text(encoding="utf-8").split("## corpo", 1)[-1]
        ds = {datetime.date(int(m[3]), int(m[2]), int(m[1])) for m in re.finditer(r"\b(?:até|a) \**(\d{1,2})/(\d\d)/(20\d\d)", corpo, re.I)}
        for d in sorted(ds):
            if d <= fim:
                yield f.name, d, "vencido" if d < hoje else "vence em breve"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--antigo", required=True)
    ap.add_argument("--novo", required=True)
    ap.add_argument("--mapa", required=True, action="append", help="pode repetir, um por entrega")
    ap.add_argument("--pares", help="pasta com os .md dos pares, para conferir prazos")
    ap.add_argument("--hoje", type=datetime.date.fromisoformat, default=datetime.date.today())
    ap.add_argument("--dias", type=int, default=60)
    o = ap.parse_args()

    antigo, base_a = ler(o.antigo)
    novo, base_n = ler(o.novo)
    linhas = [x for m in o.mapa for x in csv.DictReader(open(m, encoding="utf-8"))]
    print(f"# Vigência do RICMS/RS\n\n- **Antes:** {base_a} ({len(antigo)} dispositivos)\n- **Agora:** {base_n} ({len(novo)} dispositivos)\n- **Pares conferidos:** {len(linhas)}")
    if min(len(antigo), len(novo)) < 10000:
        sys.exit("\nERRO: um dos textos tem menos de 10.000 dispositivos. O download está incompleto ou o formato mudou.")

    vistos = set()
    for titulo, coluna in (("REVER: o dispositivo do par mudou", "dispositivos"), ("CONFERIR: mudou um dispositivo citado no par", "remissoes")):
        blocos = []
        for x in linhas:
            if coluna == "remissoes" and x["nome_canonico"] in vistos:
                continue
            dif = [d for c in x[coluna].split(";") if c for d in diferencas(antigo, novo, c)]
            if not dif:
                continue
            vistos.add(x["nome_canonico"])
            b = [f"### {x['pergunta']}", f"`{x['nome_canonico']}` · {x['ementa']}", ""]
            for k, tipo, na, nb, ta, tb in dif[:12]:
                b.append(f"- **{nome(k)}** ({tipo}; alteração {na or '—'} → {nb or '—'})")
                if tipo in ("revogado", "saiu do texto"):
                    b.append(f"  - era: {ta[:200]}")
                elif tipo == "texto":
                    p, q = trecho(ta, tb)
                    b += [f"  - antes: …{p}…", f"  - agora: …{q}…"]
                elif tipo == "novo":
                    b.append(f"  - {tb[:200]}")
            if len(dif) > 12:
                b.append(f"- … e mais {len(dif) - 12} pontos")
            blocos.append("\n".join(b))
        print(f"\n## {titulo} ({len(blocos)})\n")
        print("\n\n".join(blocos) or "Nada.")

    cobertos = {chave_de(c)[:2] for x in linhas for c in x["dispositivos"].split(";") if c and not c.startswith("Ap/")}
    com_par = {chave_de(c) for x in linhas for c in x["dispositivos"].split(";") if c}
    sem = [k for k in novo if k not in antigo and len(k) == 3 and k[:2] in cobertos and k not in com_par and len(limpo(novo[k])) > 3]
    print(f"\n## AVALIAR: dispositivo novo sem par ({len(sem)})\n")
    print("\n".join(f"- **{nome(k)}:** {limpo(novo[k])[:240]}" for k in sem) or "Nada.")

    if o.pares:
        ps = list(prazos(o.pares, o.hoje, o.dias))
        print(f"\n## PRAZO: datas-limite até {(o.hoje + datetime.timedelta(days=o.dias)):%d/%m/%Y} ({len(ps)})\n")
        print("\n".join(f"- {d:%d/%m/%Y} ({s}): `{n}`" for n, d, s in ps) or "Nada.")


if __name__ == "__main__":
    main()
