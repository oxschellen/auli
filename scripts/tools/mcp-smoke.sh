#!/usr/bin/env bash
# Smoke do endpoint MCP (streamable HTTP): initialize → initialized → tools/list → tools/call.
#
# Valida a camada de PROTOCOLO: handshake, sessão, schemas das ferramentas e chamadas reais.
# É o degrau 1 da verificação do G4 (os degraus 2 e 3 usam clientes MCP de verdade — Claude Code
# em localhost e o conector remoto via tunnel).
#
# Uso: ./scripts/tools/mcp-smoke.sh [http://localhost:3000/mcp]
set -euo pipefail
URL="${1:-http://localhost:3000/mcp}"
H=(-H 'Content-Type: application/json' -H 'Accept: application/json, text/event-stream')
HDRS=$(mktemp)
trap 'rm -f "$HDRS"' EXIT

# Com streamable HTTP a resposta chega como SSE — e o stream começa com um `data:` VAZIO antes do
# frame real, então não basta pegar a primeira linha `data:`. Aceita também JSON puro.
extrai_json() {
  sed -n 's/^data: //p' | grep -v '^[[:space:]]*$' | tail -1
}

rpc() { # rpc <json-body>
  curl -s "${H[@]}" -H "Mcp-Session-Id: $SID" "$URL" -d "$1" | extrai_json
}

echo "== initialize =="
curl -s -D "$HDRS" "${H[@]}" "$URL" -d '{
  "jsonrpc":"2.0","id":1,"method":"initialize",
  "params":{"protocolVersion":"2025-03-26","capabilities":{},
            "clientInfo":{"name":"mcp-smoke","version":"0.1"}}}' \
  | extrai_json | python3 -m json.tool 2>/dev/null | head -20

SID=$(grep -i '^mcp-session-id:' "$HDRS" | tr -d '\r' | awk '{print $2}')
if [ -z "$SID" ]; then
  echo "FALHA: servidor não devolveu Mcp-Session-Id. Se veio 406, confira o header Accept duplo." >&2
  exit 1
fi
echo "session: $SID"

echo
echo "== notifications/initialized =="
curl -s "${H[@]}" -H "Mcp-Session-Id: $SID" "$URL" \
  -d '{"jsonrpc":"2.0","method":"notifications/initialized"}' >/dev/null
echo "ok"

echo
echo "== tools/list =="
rpc '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  | python3 -c 'import sys,json
ts = json.load(sys.stdin)["result"]["tools"]
print(len(ts), "ferramentas:")
for t in ts:
    nome = t["name"]
    desc = t["description"][:80]
    args = sorted((t.get("inputSchema") or {}).get("properties", {}).keys())
    print("  -", nome + ":", desc + "...")
    print("    args:", args)'

echo
echo "== tools/call listar_entidades =="
rpc '{"jsonrpc":"2.0","id":3,"method":"tools/call",
      "params":{"name":"listar_entidades","arguments":{}}}' \
  | python3 -c 'import sys,json
print(json.load(sys.stdin)["result"]["content"][0]["text"])' \
  | head -20

echo
echo "== tools/call buscar_consultas (sc) =="
rpc '{"jsonrpc":"2.0","id":4,"method":"tools/call",
      "params":{"name":"buscar_consultas","arguments":{
        "uf":"sc","pergunta":"crédito de ICMS na aquisição de energia elétrica","top_k":3}}}' \
  | python3 -c 'import sys,json
c = json.load(sys.stdin)["result"]["content"]
ps = json.loads(c[0]["text"])
print(len(ps), "consultas:")
for p in ps:
    print("  - [%.4f] %s" % (p["score"], p["numero"]))
    assert "corpo" not in p, "corpo NUNCA vai na busca"
assert len(c) == 1, "a ferramenta nova não traz aviso"
print("ok: nenhum corpo no resultado da busca")'

echo
echo "== tools/call obter_consulta (corpo integral) =="
rpc '{"jsonrpc":"2.0","id":5,"method":"tools/call",
      "params":{"name":"obter_consulta","arguments":{
        "uf":"sc","numero":"CONSULTA COPAT nº 0091/17"}}}' \
  | python3 -c 'import sys,json
p = json.loads(json.load(sys.stdin)["result"]["content"][0]["text"])
corpo = p.get("corpo") or ""
print("numero:", p["numero"])
print("corpo: ", len(corpo), "chars —", repr(corpo[:90]))'

echo
echo "== tools/call buscar_pareceres (sc) — a ferramenta obsoleta, com aviso até 31/03/2027 =="
# D-CON-2/3 (12/12/2026): `buscar_pareceres`/`obter_parecer` seguem aceitas até 31/03/2027, com o
# MESMO resultado de `buscar_consultas`/`obter_consulta` no 1º bloco e o aviso num 2º, em toda chamada.
rpc '{"jsonrpc":"2.0","id":12,"method":"tools/call",
      "params":{"name":"buscar_pareceres","arguments":{
        "uf":"sc","pergunta":"crédito de ICMS na aquisição de energia elétrica","top_k":3}}}' \
  | python3 -c 'import sys,json
c = json.load(sys.stdin)["result"]["content"]
ps = json.loads(c[0]["text"])
print(len(ps), "consultas pela ferramenta antiga")
assert ps, "a ferramenta antiga tem de devolver as consultas"
assert len(c) == 2 and c[1]["text"].startswith("AVISO:"), "falta o aviso de transição"
assert "buscar_consultas" in c[1]["text"] and "31/03/2027" in c[1]["text"], c[1]["text"]
print(c[1]["text"])'

echo
echo "== tools/call buscar_pareceres (colecao=tarf) — dois nomes antigos, os dois avisos =="
# D-ACO-2 (06/12/2026): `tarf` segue aceito até 31/03/2027, com o MESMO resultado de "acordaos" no
# 1º bloco. Pela ferramenta obsoleta, o 2º bloco traz os dois avisos: o da ferramenta (que aponta
# `buscar_acordaos`) e o da coleção.
rpc '{"jsonrpc":"2.0","id":9,"method":"tools/call",
      "params":{"name":"buscar_pareceres","arguments":{
        "uf":"rs","colecao":"tarf","pergunta":"glosa de créditos de ICMS","top_k":3}}}' \
  | python3 -c 'import sys,json
c = json.load(sys.stdin)["result"]["content"]
ps = json.loads(c[0]["text"])
print(len(ps), "acórdãos pelos nomes antigos")
assert ps, "o apelido tem de devolver os acórdãos"
for p in ps:
    assert "corpo" not in p, "corpo NUNCA vai na busca"
assert len(c) == 2 and c[1]["text"].startswith("AVISO:"), "falta o aviso de transição"
t = c[1]["text"]
assert "buscar_acordaos" in t and "\"acordaos\"" in t and "31/03/2027" in t, t
print(t)'

echo
echo "== tools/call buscar_acordaos + obter_acordao — os acórdãos, sem colecao =="
# A coleção é outra — caminho distinto no servidor —, então precisa de smoke próprio: sem isto, um
# erro que só afetasse os acórdãos passaria com os degraus das consultas verdes.
NUM=$(rpc '{"jsonrpc":"2.0","id":10,"method":"tools/call",
      "params":{"name":"buscar_acordaos","arguments":{
        "uf":"rs","pergunta":"glosa de créditos de ICMS","top_k":3}}}' \
  | python3 -c 'import sys,json
c = json.load(sys.stdin)["result"]["content"]
ps = json.loads(c[0]["text"])
assert ps and len(c) == 1, "acórdãos, sem aviso"
assert all(p["numero"].startswith("ACÓRDÃO") for p in ps), [p["numero"] for p in ps]
print(ps[0]["numero"])')
echo "1º: $NUM"
rpc "{\"jsonrpc\":\"2.0\",\"id\":11,\"method\":\"tools/call\",
      \"params\":{\"name\":\"obter_acordao\",\"arguments\":{\"uf\":\"rs\",\"numero\":\"$NUM\"}}}" \
  | python3 -c 'import sys,json
p = json.loads(json.load(sys.stdin)["result"]["content"][0]["text"])
corpo = p.get("corpo") or ""
assert corpo, "obter_acordao sem corpo"
print("obter_acordao:", p["numero"], "—", len(corpo), "chars")'

echo
echo "== tools/call consultar_servicos_faqs (rs) =="
# Entrou na #115 e ficou fora deste smoke até 09/08/2026: era a única das quatro ferramentas sem
# cobertura de protocolo aqui.
rpc '{"jsonrpc":"2.0","id":8,"method":"tools/call",
      "params":{"name":"consultar_servicos_faqs","arguments":{
        "uf":"rs","pergunta":"como emitir certidão negativa","top_k":3}}}' \
  | python3 -c 'import sys,json
r = json.load(sys.stdin)["result"]["content"][0]["text"]
print(r[:300].replace(chr(10), " | "))
assert r.strip(), "resposta vazia"'

echo
echo "== tools/call buscar_consultas (UF sem acervo) — erro guiando ao listar_entidades =="
rpc '{"jsonrpc":"2.0","id":6,"method":"tools/call",
      "params":{"name":"buscar_consultas","arguments":{"uf":"zz","pergunta":"x"}}}' \
  | python3 -c 'import sys,json
e = json.load(sys.stdin)["error"]
print("code", e["code"], "-", e["message"])'

echo
echo "✅ smoke MCP concluído"
