# Estudo — CTN (Lei nº 5.172/1966) na coleção de legislação

**Data:** 29/12/2026. **Para:** Claude Code, com revisão do mantenedor. **Base:** `main` em `f97387b`.

## 1. Resumo

O CTN está pronto em **164 pares**, com texto de referência e registro. Não há mudança de código, de fórmula de embed nem de formato de pack. Só o **prompt** precisa de dois acréscimos (§4).

A coleção tinha 1.401 pares quando o CTN ficou pronto para entrar. Vai a **1.567**: os 164 do CTN e dois novos da Lei 6.537 (§6).

**Dois pontos pediam decisão antes de publicar** (detalhe no REGISTRO):

1. A LC nº 236/2026 mudou o CTN e **conflita com pares da Lei nº 6.537/1973** que estão no ar: denúncia espontânea, descontos de multa, prazo de impugnação, recesso. Os pares do CTN mostram as duas regras. Os da 6.537 ainda não. **Continua aberto.**
2. Um par da 6.537 (art. 8º, I) estava **vencido desde abril de 2024**. **Resolvido:** a lei inteira foi relida e corrigida (§6).

## 2. O que vem no pacote

| Item | Destino |
|---|---|
| `pares/Lei 5172-1966 — Código Tributário Nacional (CTN)/` (164 `.md`) | `data/rs/docs/legislacao/` |
| `ref/rs-lei-5172-1966-texto-vigente.md` | `data/rs/ref/` |
| `mapa-nomes.csv` | usado pelo script, no rename |
| `testes-ctn.csv` | teste de busca (§5) |
| `scripts/integra-ctn.py` e `scripts/ajusta-prompt.py` | uso único |
| `REGISTRO-ctn-entrega-unica.md`, `Estudo-ctn.md` | `docs/` |
| `trecho-registro-perguntas.md` | textos para `docs/REGISTRO-legislacao-perguntas.md` |

## 3. Decisões tomadas na geração

- **D-CTN-1 — Corte próprio:** redação vigente em 29/12/2026, com a LC 236/2026. É a principal diferença em relação à LC 123 e à Kandir.
- **D-CTN-2 — Pasta** `Lei 5172-1966 — Código Tributário Nacional (CTN)`. Trocar o nome obriga a mudar a trilha dos 164 arquivos e a revetorizar.
- **D-CTN-3 — Lei inteira numa entrega**, com o peso no Livro II. O Livro I tem 26 pares.
- **D-CTN-4 — Nota sobre o RS** em 22 pares, sem decidir qual regra prevalece.
- **D-CTN-5 — Um par comparativo** sobre decadência (art. 150, § 4º, e art. 173). São, depois do art. 106, os artigos do CTN mais citados nas ementas do TARF: 131 e 144 vezes.

## 4. Integração

> Plano original do pacote. A entrada usa um carregador próprio, fora do repositório, com os textos corrigidos (§6): o `integra-ctn.py` copia os de antes da conferência.

### Fase 0 — antes de mexer

- Abrir o compilado no Planalto e procurar lei posterior à **LC nº 236, de 2026**. Se houver, parar.
- Ler a tabela de conflitos do REGISTRO.

### Fase 1 — pares, ref e prompt

A partir da raiz do repositório, com `PACOTE` apontando para a pasta extraída:

```bash
python3 "$PACOTE/scripts/integra-ctn.py" "$PACOTE"             # simula
python3 "$PACOTE/scripts/integra-ctn.py" "$PACOTE" --aplicar
python3 "$PACOTE/scripts/ajusta-prompt.py"                     # simula
python3 "$PACOTE/scripts/ajusta-prompt.py" --aplicar
```

O script do prompt acrescenta o corte do CTN e uma regra: quando o CTN e a lei do Estado trouxerem prazos ou multas diferentes, apresentar os dois. Funciona com ou sem o patch do RICMS.

**Portão 1:** 164 arquivos na pasta do CTN.

### Fase 2 — vetorizar e indexar

```bash
scripts/build-packs.sh rs legislacao
```

**Portão 2:** `a vetorizar` igual a **164**; uma lei a mais no índice; nenhum "sem dispositivo reconhecível". A primeira linha do grupo do CTN deve ser "Este acervo do CTN já traz a LC 236/2026 e a reforma tributária?".

### Fase 3 — servidor, teste e publicação

1. Reiniciar com `./start_server.sh --no-build`.
2. Rodar o teste da §5. **Portão 3, humano.**
3. `scripts/build-frontend-public.sh` e conferir que `ls public/rs/ | grep texto-vigente` vem vazio.
4. Deploy do frontend e PR com o REGISTRO e o trecho do registro geral.

**Para desfazer:** apagar a pasta do CTN, reverter o prompt, rodar `build-packs.sh rs legislacao` e reiniciar.

## 5. Teste de busca

O `testes-ctn.csv` traz 50 perguntas e o dispositivo esperado. A meta é o par entre os **três primeiros** em pelo menos 85%.

**Simulação lexical** (TF-IDF, sem o BGE-M3):

| Coleção | Entre os 3 primeiros | Entre os 10 |
|---|---|---|
| 802 pares | 46 de 50 | 50 |
| 1.565 pares | 44 de 50 | 49 |

- **Leia com reserva:** ajustei oito títulos depois da primeira rodada, que deu 41 e 40 acertos entre os três primeiros. As perguntas não são mais um teste cego.
- As 239 perguntas do RICMS quase não mudam: 198 entre os três primeiros, antes e depois; de 218 para 217 entre os dez.
- Fica fora dos três primeiros nos dois casos "compensação de precatório com débito de ICMS". Os arts. 134 e 135 da Lei 6.537, que pareciam a melhor resposta, foram revogados em 2005: vale a Lei 8.820, art. 27, e o RICMS, Livro I, art. 60.

**Perguntas para testar no chat**, porque juntam o CTN e a lei gaúcha:

1. Fiz denúncia espontânea. Pago multa de mora?
2. Qual o prazo para impugnar um Auto de Lançamento no RS?
3. O prazo está suspenso entre o Natal e 20 de janeiro?
4. Que desconto tenho na multa se parcelar em 24 vezes?

Resposta boa: apresenta o CTN **e** a Lei 6.537, com o artigo de cada uma, e não escolhe.

## 6. Conferência e teste antes de entrar

Feitos em 29/12/2026, numa cópia da coleção, com o embedder e o modelo de chat de produção.

### Conferência

- **CTN:** o texto de referência é idêntico ao do Planalto, e os 164 pares foram lidos contra ele. Oito mudaram, todos no que diziam da lei gaúcha (lista no REGISTRO).
- **Lei 6.537:** os 134 pares foram lidos contra o texto oficial da SEFAZ-RS. **45 foram corrigidos** e já estão no ar: 27 tinham só o número do artigo errado, e 18 mudaram de conteúdo.
- **Dois pares novos da 6.537**, para perguntas que ficavam sem resposta: a multa por crédito indevido de ICMS, e o imóvel alugado oferecido em dação.

### Busca com o BGE-M3

| Medida | Meta | Resultado |
|---|---|---|
| Par certo entre os três primeiros, nas 50 perguntas do CTN | 85% | 50 (100%), 45 deles em 1º |
| Par certo entre os três primeiros, nas 255 perguntas do RICMS | não cair | 229, igual a antes |
| Pares que não são o 1º pelo próprio título | não subir | 22 de 1.567; eram 21 de 1.401 |

### Chat

- **As duas regras aparecem.** Em denúncia espontânea, prazo de impugnação e recesso de fim de ano, a resposta traz o CTN e a 6.537, cada um com o seu artigo.
- **O chat ainda conclui.** Na impugnação, ele apresentou os dois prazos e disse que o do RS continua valendo, embora o prompt peça para não escolher.
- **O desconto do parcelamento vem só da lei gaúcha.** Nas 24 parcelas, ele não citou o mínimo do CTN (art. 142, § 5º). Os Estados têm até 04/09/2028 para se adaptar.
- **A regra que muda a resposta vai na abertura.** No imóvel alugado, o chat dizia "sim" enquanto o limite de 1999 ficava no meio do par.

### Em aberto

- Decidir se os pares da 6.537 ganham nota sobre os conflitos com o CTN.
- Os três pares com orientação prática (030, 151 e 153) esperam a revisão do mantenedor.
