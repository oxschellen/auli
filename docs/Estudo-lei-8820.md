# Estudo — Lei 8.820/1989 (ICMS-RS) na coleção de legislação

**Data:** 29/12/2026. **Para:** Claude Code, com revisão do mantenedor. **Base:** `main` em `91cfd22`, coleção com 638 pares em 8 normas.

## 1. Resumo

A lei gaúcha do ICMS está pronta em **204 pares**, com texto de referência e registro. Integrada, a coleção vai a **842 pares em 9 normas**. Não há mudança de código, de fórmula de embed nem de formato de pack.

O risco principal não é de formato, é de busca: a Lei Kandir e a 8.820 tratam dos mesmos temas e disputam as mesmas dez vagas do retrieve. A §5 traz o teste que decide se o recorte funcionou.

## 2. O que vem no pacote

| Item | Destino |
|---|---|
| `pares/Lei 8820-1989 — ICMS-RS/` (204 `.md`) | `data/rs/docs/legislacao/Lei 8820-1989 — ICMS-RS/` |
| `ref/rs-lei-8820-1989-texto-vigente.md` | `data/rs/ref/` |
| `mapa-nomes.csv` | uso único, no rename |
| `REGISTRO-lei8820-entrega-unica.md` | `docs/` |
| `Estudo-lei-8820.md` | `docs/` |

## 3. Decisões tomadas na geração

Foram tomadas sem consulta, pelo caminho mais fácil de desfazer. Todas são revisáveis.

- **D-8820-1 — Pasta** `Lei 8820-1989 — ICMS-RS`. Mudar o nome obriga a trocar o 1º segmento da trilha nos 204 arquivos e revetoriza a lei. O nome canônico dos arquivos não muda.
- **D-8820-2 — Regra do espelho.** Onde a lei repete a Kandir, um par resumido com remissão. Onde acrescenta, pares completos.
- **D-8820-3 — Lei inteira de uma vez**, em seis blocos dentro de uma entrega, no lugar das seis entregas do plano inicial.
- **D-8820-4 — Apêndices agrupados por tema**, ancorados no artigo que os usa. Os 108 itens do diferimento viraram nove pares, com o número de cada item. Um par por item encheria a coleção de respostas quase iguais.
- **D-8820-5 — Dispositivos exauridos sem par.** A lista está no REGISTRO. Exceção: o par 078, sobre as alíquotas de 2021 a 2023, porque ainda há fiscalização daquele período.
- **D-8820-6 — Letra da lei com aviso** nas alíquotas de energia, combustíveis e comunicação, que a LC 194/2022 limitou.
- **D-8820-7 — Sem corte de reforma**, com sentinela, como nas outras leis estaduais.

## 4. Integração

### Fase 0 — antes de mexer

- Abrir a página `inpKey=109360` e conferir a linha **"Atualizado até a Lei 16.496"**. Se houver lei mais nova, **parar** e avisar o mantenedor.
- `find data/rs/docs/legislacao -name '*.md' | wc -l` deve dar **638**.
- A pasta `Lei 8820-1989 — ICMS-RS` não pode existir.

### Fase 1 — pares e ref

Copiar já com o nome canônico, a partir da raiz do repositório, com `PACOTE` apontando para a pasta extraída:

```bash
python3 - "$PACOTE" <<'E'
import csv, pathlib, shutil, sys
pac = pathlib.Path(sys.argv[1])
lei = "Lei 8820-1989 — ICMS-RS"
dst = pathlib.Path("data/rs/docs/legislacao") / lei
dst.mkdir(parents=True)          # falha se já existir, de propósito
n = 0
with open(pac / "mapa-nomes.csv", encoding="utf-8", newline="") as f:
    for r in csv.DictReader(f):
        alvo = dst / r["nome_canonico"]
        assert not alvo.exists(), alvo
        shutil.copy(pac / "pares" / lei / r["arquivo_provisorio"], alvo)
        n += 1
ref = "rs-lei-8820-1989-texto-vigente.md"
shutil.copy(pac / "ref" / ref, pathlib.Path("data/rs/ref") / ref)
print(n, "pares")
E
```

O `mapa-nomes.csv` vale enquanto **pergunta e link** não mudarem, porque os dois entram no hash. Se a revisão alterar uma pergunta, recalcular o nome com `nome_faq_de`. A guarda do D-LEG-4 acusa nome errado.

**Portão 1:** 204 arquivos na pasta e 842 na coleção.

### Fase 2 — vetorizar e indexar

```bash
scripts/build-packs.sh rs legislacao
```

**Portão 2**, na saída do script:

- `a vetorizar` igual a **204** (os 638 são reaproveitados);
- índice com **842 perguntas** e **9 leis**;
- nenhum aviso de "sem dispositivo reconhecível";
- nenhum aviso de "Árvores fora do filtro divergentes".

No `rs-legislacao-index.json`, a primeira linha do grupo da 8.820 deve ser "Este acervo da Lei nº 8.820/1989 considera a reforma tributária?".

### Fase 3 — servidor, teste de busca e publicação

1. Reiniciar com `./start_server.sh --no-build`.
2. Rodar o teste da §5. **Portão 3, humano:** o mantenedor decide se segue.
3. `scripts/build-frontend-public.sh` e conferir que `ls public/rs/ | grep texto-vigente` vem **vazio**.
4. Deploy do frontend.
5. PR com o REGISTRO, este estudo e as mudanças da §6.

**Para desfazer:** apagar a pasta da lei, rodar `build-packs.sh rs legislacao` e reiniciar.

## 5. Teste de busca

### 5.1 Perguntas com resposta na 8.820

Usar `/v1/retrieve` ou a ferramenta `buscar_legislacao`. O esperado é o par entre os **três primeiros**.

| Pergunta | Par | Dispositivo |
|---|---|---|
| qual a alíquota do ICMS no Rio Grande do Sul? | 075 | Art. 12, II, j |
| alíquota de ICMS de carro novo | 072 | Art. 12, II, d, 37 |
| compra de outro estado paga imposto de fronteira no RS? | 123 | Art. 24, § 8º |
| venda no cartão maior que a nota emitida | 013 | Art. 3º-A, VIII |
| comprei mercadoria sem nota, quem paga o ICMS? | 034 | Art. 7º, IV e V |
| marketplace é responsável pelo ICMS do vendedor? | 042 | Art. 8º, XII e XIII |
| cesta básica gaúcha quais produtos | 052 | Art. 10, § 10, e Apêndice I |
| como funciona o diferimento do ICMS | 133 | Art. 31, caput |
| sucata tem diferimento? | 138 | Art. 31 e Apêndice II, Seção I (sucata) |
| ROT ST | 165 | Art. 36-A, §§ 2º e 3º |
| inscrição estadual suspensa, como me defender? | 179 | Art. 41-B, §§ 2º a 7º |
| por quanto tempo guardar documentos fiscais | 186 | Art. 45, VII |
| transferir saldo credor de ICMS para fornecedor | 110 a 118 | Art. 23 |
| produto importado 4% conteúdo de importação | 061 | Art. 12, I, c |

### 5.2 Disputa com a Lei Kandir

Aqui importa a **composição** dos dez resultados. Para cada pergunta, anotar quantos vêm da Kandir, da 8.820 e da CF.

| Pergunta | Resultado bom |
|---|---|
| Qual o fato gerador do ICMS e quando ele ocorre? | Kandir na frente, com o par 021 entre os dez |
| transferência entre filiais paga ICMS? | as duas leis entre os cinco primeiros |
| quem é contribuinte do ICMS? | as duas leis entre os cinco primeiros |
| como calcular o ICMS-ST? | Kandir (art. 8º) e par 159 |
| comprar máquina dá crédito de ICMS? | Kandir (art. 20, § 5º) e par 088 |

**Antes da integração**, a primeira pergunta trazia dez pares da Kandir e nenhum da CF.

### 5.3 O que a simulação já mostrou

Sem o BGE-M3 no ambiente de geração, foi feita uma simulação só **lexical** (TF-IDF) com os 638 pares publicados e os 204 novos. Ela serve para achar conflito de redação, não para prever a posição real.

- Na primeira rodada, dois pares não apareceram entre os dez (021, fato gerador, e 024, transferência entre filiais), e o 123 veio em 8º para "imposto de fronteira". As perguntas do 024 e do 123 foram reescritas.
- Na segunda, **29 de 30** perguntas trouxeram o par certo entre os três primeiros. A exceção é "Qual o fato gerador do ICMS e quando ele ocorre?", em que a Kandir ocupou sete das dez vagas.

### 5.4 Se a disputa atrapalhar

Em ordem de custo:

1. **Reescrever a pergunta** do par que não aparece. Muda só um arquivo.
2. **Subir o `n_results`** da legislação de 10 para 15 (`corpus::LEGISLACAO`). Aumenta o contexto do chat.
3. **Limitar resultados por lei** no retrieve, para nenhuma norma ocupar as dez vagas. É mudança de código, e o RICMS deve torná-la mais necessária.

## 6. Textos para o `REGISTRO-legislacao-perguntas.md`

**Nova §2.8:**

```markdown
### 2.8 Lei 8.820/1989 (ICMS-RS)

Lei inteira, 204 pares, arts. 1º a 62 e Apêndices I a VI, em entrega única. Detalhe em
`REGISTRO-lei8820-entrega-unica.md`; o que diverge das convenções gerais:

- **Fonte** — texto consolidado da SEFAZ-RS (`inpKey=109360`), por upload, atualizado até a
  Lei 16.496 (DOE de 09/04/2026). Pares e ref saem da mesma página (D-LEG-17).
- **Sem corte de reforma**, como no ITCD e no IPVA. A lei não menciona IBS nem CBS.
- **Regra do espelho** — onde a lei repete a Kandir, um par resumido com remissão à LC 87;
  onde acrescenta, pares completos. As duas disputam as mesmas vagas do retrieve.
- **Apêndices ancorados no artigo que os usa** (`Art. 31 e Apêndice II, Seção I (…)`): ementa
  que comece por "Apêndice" não ganha chave (§3.2, regra 6).
- **Letra da lei com aviso** — as alíquotas de energia, combustíveis e comunicação seguem em
  25% no texto, e os pares avisam do limite da LC 194/2022.
```

**§2.3:** a linha "Leis estaduais RS" passa a "RICMS/RS (Decreto 37.699/1997)".

**§4:** trocar a contagem para **842 pares** em **9 normas** e acrescentar a linha:

```markdown
| Lei 8.820/1989 (ICMS-RS) | `Lei 8820-1989 — ICMS-RS` | §2.8 deste documento e `REGISTRO-lei8820-entrega-unica.md` |
```

## 7. Revisão do mantenedor

Sugestão de ordem, pelo que mais aparece no atendimento e pelo que mais pode envelhecer:

1. **060 a 078 — alíquotas.** Conferir contra o que o RICMS pratica hoje, sobretudo 064 a 066.
2. **123 e 122 — antecipação na entrada.**
3. **010 a 020 — presunção de omissão de vendas.**
4. **133 a 146 — diferimento.** Ver se o agrupamento dos itens ajuda.
5. **108 a 118 — transferência de saldo credor.** É o trecho mais denso da lei.
6. **164 e 165 — complementação e ROT ST.**

## 8. Depois desta lei: o RICMS

Observações que a 8.820 deixou, sem decisão:

- **O método do RITCD e do RIPVA volta a valer:** o que o decreto repetir da 8.820 vira remissão, e agora há para onde remeter.
- **O RICMS responde o que a lei não responde:** alíquota praticada, lista de ST em vigor, cesta básica definida, prazos de pagamento e exceções da antecipação.
- **O tamanho pesa mais que o formato.** Só o art. 32 do Livro I passa do inciso CCX. O resultado da §5.2 deve orientar quantos pares ele comporta e se o limite por lei (§5.4) vem antes.
- **O piloto já sugerido** (Livro I, arts. 16 a 24) continua adequado: texto corrido e lista de benefícios no mesmo lote.
