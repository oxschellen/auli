#!/usr/bin/env bash
# check-dados-pessoais.sh — guarda a regra única de CPF e CNPJ (docs/auli_pendencias.md §47).
#
# Quem acha e marca CPF, CNPJ e chave de nota é o `auli_anon::documentos`, no chat e nos coletores. Uma cópia da
# regra num coletor envelhece sozinha, e a busca pela marca antiga não acha mais nada: nos dois casos um dado
# pessoal fica no texto.
#
# SÓ NESTA MÁQUINA (decisão do mantenedor, 27/12/2026): nenhum workflow o chama, nem o `check-scraper-boundary.sh`.
# Rodar antes de cada PR que mexa num coletor ou no `auli-anon`, junto com `cargo test -p auli-anon`.
#
# Lê o que está no git e o arquivo novo ainda não ignorado; menos de 1 s, sem compilar. NÃO vê: a cópia escrita sem
# "cpf" nem "cnpj" no nome e com um padrão que fuja das formas de NUMERO; o CPF dentro de PDF, docx ou zip.
set -euo pipefail

cd "$(dirname "$(readlink -f "$0")")/../.."

python3 - <<'PY'
import os, re, subprocess, sys

MODULO = "auli-server/crates/auli-anon/"
COLETORES = "auli-server/crates/scrapers/"

# Um algarismo num padrão, repetido: `\d{3}`, `[0-9]{3}`, e `\d{{3}}` dentro de um `format!`.
D = r"(?:\\d|\[0-9\]|\[\\d[^]]*\])"
def vezes(n): return D + r"\{+" + n + r"\}+"
NUMERO = re.compile(
    rf"{vezes('3')}.{{0,14}}{vezes('3')}.{{0,14}}(?:{vezes('[234]')}|/)"  # com pontuação
    rf"|{vezes('(?:9|11|14)')}"  # corrido
    rf"|\)\{{+3\}}+.{{0,12}}{vezes('2')}"  # `(?:\d{3}\.?){3}-\d{2}`
)
FUNCAO = re.compile(r"\bfn \w*(?:cpf|cnpj)\w*(?:<.*>)?\((?!\))")  # sem argumento, é teste
CONTA = re.compile(r"%\s*11\b")
MARCA_ANTIGA = re.compile(r"(?i)C(?:PF|NPJ)[ _]omitido|CPF \\\(")

# (arquivo, trecho da linha): o que parece cópia e não é.
EXCECOES = [
    # O CNPJ da própria secretaria, na linha de endereço que sai do parecer.
    ("auli-scraper-es/src/consultas.rs", r"cnpj\d{14}"),
    # O parecer com o CPF de uma pessoa não é gravado (D-ESCON-4): decide pela forma, e não tira nada.
    ("auli-scraper-es/src/consultas.rs", r"\b\d{3}\.\d{3}\.\d{3}\s*-\s*\d{2}\b"),
    # A inscrição no CF/DF, que tem uma filial de três algarismos.
    ("auli-scraper-df/src/consultas.rs", r"\d{2}\.\d{3}\.\d{3}/\d{3}-\d{2}"),
    # O CNPJ depois de um nome diz que ele é de empresa, e fica.
    ("auli-scraper-ba/src/acordaos.rs", r"(?:CNPJ|\d{2,3}\.\d{3}\.\d{3}/"),
    # A linha "NOME:CPF" do carimbo da assinatura sai inteira.
    ("auli-scraper-ro/src/acordaos.rs", r":\d{11}\b"),
    # O nome do microempreendedor, que termina no CPF dele.
    ("auli-scraper-kit/src/pessoais.rs", r"\b{nome}\b(?:\s+\d{{11}}\b)?"),
    # O CPF que o próprio CERF publicou com asteriscos.
    ("auli-scraper-es/src/acordaos.rs", "[CPF omitido]"),
]

# Os números com os dígitos certos que podem estar no repositório: inventados para os testes, ou que nem são CPF.
FICTICIOS = {
    "52998224725", "11144477735", "12345678909", "01234567890", "10020030088", "00000000191",  # dos testes
    "98760005351", "51998765032",  # RG com telefone e telefone, inventados
    "00000520195",  # número de processo antigo da PB
    "84256714006",  # pedaço do código de uma página do portal de MT
}
CPF = re.compile(r"(?<!\d)\d{3}[.\s]?\d{3}[.\s]?\d{3}(?:\s*[-‐‑–−./]\s*|\s?)\d{2}(?!\d)", re.ASCII)


def e_cpf(numero):
    d = [int(c) for c in numero]
    digito = lambda n: sum(k * (n + 1 - i) for i, k in enumerate(d[:n])) * 10 % 11 % 10
    return len(set(d)) > 1 and [digito(9), digito(10)] == d[9:]


def arquivos(*onde):
    saida = subprocess.run(
        ["git", "ls-files", "-coz", "--exclude-standard", "--", *onde], check=True, capture_output=True, text=True
    ).stdout
    for nome in saida.split("\0"):
        if os.path.isfile(nome):
            with open(nome, encoding="utf-8", errors="replace") as f:
                yield nome, f.read()


def linhas(padroes, onde, fora=()):
    for nome, texto in arquivos(onde):
        if nome.startswith(tuple(fora)):
            continue
        for n, linha in enumerate(texto.split("\n"), 1):
            if any(p.search(linha) for p in padroes) and not any(
                nome.endswith(a) and trecho in linha for a, trecho in EXCECOES
            ):
                yield f"{nome}:{n}: {linha.strip()[:160]}"


def numeros():
    for nome, texto in arquivos("."):
        for m in CPF.finditer(texto):
            numero = re.sub(r"\D", "", m[0])
            if numero not in FICTICIOS and e_cpf(numero):
                yield f"{nome}:{texto.count(chr(10), 0, m.start()) + 1}: {numero[:3]}…{numero[-2:]}"


manifesto = open(MODULO + "Cargo.toml", encoding="utf-8").read().split("\n")
falhou = False
for certo, errado, achados in [
    (
        "o auli-anon não depende de outro crate do Auli.",
        "o auli-anon voltou a depender de outro crate do Auli; ele tem de poder sair daqui sozinho:",
        [l for l in manifesto if re.search(r"auli-|\bpath\s*=", l) and l != 'name = "auli-anon"'],
    ),
    (
        "nenhuma cópia da regra de CPF e CNPJ fora do auli-anon.",
        "regra de CPF ou CNPJ fora do auli-anon. Use as `Marcas` (SCRAPERS.md); se não for cópia, ponha em EXCECOES:",
        list(linhas([NUMERO, FUNCAO, CONTA], "*.rs", [MODULO])),
    ),
    (
        "nenhum coletor escreve nem procura a marca antiga.",
        "coletor com a marca antiga. Hoje ela é `[CPF 1]`: a busca antiga não acha nada, e o dado ao lado fica no texto:",
        list(linhas([MARCA_ANTIGA], COLETORES + "*.rs")),
    ),
    (
        "nenhum CPF válido no repositório, fora os fictícios.",
        "CPF com os dígitos certos no repositório, que é público. Troque por um fictício, como 529.982.247-25:",
        list(numeros()),
    ),
]:
    print(f"❌ {errado}" if achados else f"✅ {certo}")
    for a in achados:
        print(f"   {a}")
    falhou |= bool(achados)
sys.exit(falhou)
PY
