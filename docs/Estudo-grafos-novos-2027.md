# Estudo: índice geral por assunto (grafos novos, 2027)

**Data:** 31/12/2026 · **Base lida:** `db5b593` (#347) · **Status:** Fases 1 e 2 feitas em 31/12/2026 (#350); Fase 3 feita em 01/01/2027, com quatro assuntos novos: são 34. Fase 4 medida em 01/01/2027, com a recomendação de **parar**: o índice não vai ao chat, e as Fases 5 e 6 não começam. Falta o portão da Fase 2: a conferência das 60 ligações pelo mantenedor. O servidor não lê o índice, e o chat não mudou.
**Para:** implementação pelo Claude Code. Se este texto e o repositório divergirem, o repositório vence.
**Relação com o que existe:** realiza por outro caminho o item 6 do `docs/ESTUDO-pos-documento.md` ("Grafo de citações cross-coleção"). Não mexe no `canonizar`, no `grafo` nem nas consultas relacionadas do chat.

---

## 1. Resposta curta

O acervo do RS tem cinco coleções sobre o mesmo assunto, tributos, e nenhuma sabe da outra. A proposta é um **índice remissivo**: a entrada é o assunto ("ROT ST"), e ela aponta para a lei, os pareceres, os acórdãos, as FAQs e os serviços que tratam dele.

- **Um arcabouço nacional, uma ficha por estado.** Os assuntos são os mesmos no país. A norma, o nome local e os documentos mudam, e ficam na ficha.
- **A máquina liga os documentos; as pessoas cuidam só da lista de assuntos.** O índice é gerado por regras, sem LLM, e guarda o trecho que prova cada ligação.
- **Começa com 30 assuntos do RS**, escolhidos a partir dos documentos e aprovados pelo mantenedor (§3.4). O log acrescentou quatro (Fase 3). Depois, os mesmos em SP, PR e SC.
- **O chat não muda.** A medição da Fase 4 não aprovou a ligação: o índice acha documento que faltava, mas cerca de 2 em cada 3 dos que acrescenta não ajudam. A busca híbrida do PR #243, medida junto, também não passou.

O que o código já faz: `auli-collections rs assuntos` lê as cinco árvores e grava `data/rs/extracao/assuntos-index.json`. Leva 11 segundos nos 9.306 documentos do RS.

---

## 2. O problema

### 2.1 O assunto se perde na busca

Busquei "ROT-ST regime optativo de tributação da substituição tributária" na base de produção do RS, em 31/12/2026. Todos estes documentos falam do ROT ST ou citam o artigo dele:

| Documento | Posição na busca vetorial | O chat lê (tipos 2 e 3) |
|---|---|---|
| Parecer 21156 | 1º | sim |
| Parecer 22175, com "ROT ST" no título | 15º | não |
| Parecer 20093, que cita o art. 25-E | fora dos 20 primeiros | não |
| Acórdão 456/23 | 12º | não |
| Acórdão 324/21 | 14º | não |

À frente deles vieram documentos sobre substituição tributária em geral.

### 2.2 O que o RS já tem

| Busca | Função | Onde vale |
|---|---|---|
| Vetorial | `search_embedded` | as cinco coleções, uma de cada vez |
| Por dispositivo em comum | `consultas_relacionadas`, sobre o `dispositivos-index.json` | só Consultas, só no chat, só no RS |

A segunda mostra que ligar pelo dispositivo funciona. O `grafo.json` serve apenas ao visualizador de `tools/grafo/`; o servidor não o lê.

---

## 3. O desenho

### 3.1 Três arquivos

| Arquivo | O que é | Quem mantém | No git? |
|---|---|---|---|
| `config/assuntos.toml` | o arcabouço nacional: assuntos, nomes comuns, tributos, aspectos | pessoas | sim |
| `config/assuntos/<id>.toml` | a ficha do estado: apelidos das normas, nomes locais, dispositivos | pessoas | sim |
| `data/<id>/extracao/assuntos-index.json` | o índice: assunto → documentos de cada coleção | a máquina | não |

Uma entrada do arcabouço e a ficha dela no RS:

```toml
# config/assuntos.toml
[[assunto]]
id = "rot-st"
nome = "Regime optativo de tributação da substituição tributária"
tributos = ["icms"]
aspectos = ["responsavel", "base-de-calculo", "restituicao"]
nomes = ["ROT ST", "regime optativo de tributação"]
relacionados = ["ajuste-st"]

# config/assuntos/rs.toml
secoes_largas = ["LEGISLAÇÃO ICMS (Convênios, Compensação e Transferência de Saldo Credor, Diferimento etc.)"]

[assunto.rot-st]
dispositivos = ["ricms-rs:lIII:art25-E", "lei:8820/89:art36-A"]
nomes = ["definitividade da ST"]
```

### 3.2 Os três sinais

Um documento entra num assunto por um destes sinais, e o índice guarda qual foi:

| Sinal | Quando | Força |
|---|---|---|
| `titulo` | um nome do assunto está no título, na ementa ou na trilha | forte |
| `dispositivo` | o documento cita um dispositivo do assunto; guarda o trecho | forte |
| `texto` | o nome só aparece no meio do texto | fraco: fica no índice, não vai ao chat |

Duas exceções, que o acervo completo mostrou serem necessárias:

- **Acórdão:** a citação só é forte na ementa ou no resumo. O corpo transcreve o que as partes alegaram, e só metade das ligações tiradas dele tratava do assunto. No corpo, ela vale como `texto`.
- **Seção larga do portal:** a ficha lista as seções que juntam vários assuntos, e o nome delas não conta. Sem isso, 141 FAQs de "LEGISLAÇÃO ICMS (…)" entrariam em transferência de saldo credor.

**Palavra que só vale na pergunta.** Quem pergunta "como parcelar?" fala do parcelamento, mas um documento com "parcelar" no meio pode tratar de outra coisa. O campo `so_na_pergunta`, no arcabouço e na ficha, guarda essas palavras. Elas não ligam documento. O índice junta os nomes e elas no campo `na_pergunta`, que é o que a Fase 5 vai procurar.

A comparação de nomes usa o `mddoc::slug`, que já ignora caixa, acento e pontuação: "ROT ST", "ROT-ST" e "rot‑st" são o mesmo nome.

### 3.3 A chave do dispositivo

É a gramática do `canonizar`: `ricms-rs:lI:art23:incXXXV`. O módulo é novo (`citacoes.rs`) porque o trabalho é outro: o `canonizar` recebe a citação já recortada pela LLM, e aqui o texto é o do documento inteiro.

| Caso | `canonizar` | `citacoes` |
|---|---|---|
| "art. 23, XXXV" sem a palavra "inciso" | perde o inciso | reconhece |
| "Decreto 37.699/97", que é o RICMS | outra norma | a mesma, pelo apelido da ficha |
| `6.537/73` e `6.537/1973` | duas chaves | uma |
| "incisos XIV e XXXV do art. 23" | perde os dois | reconhece os dois |
| RICMS sem o Livro | chave ambígua: há um art. 23 em cada Livro | descarta, não chuta |

### 3.4 Como os 30 assuntos foram escolhidos

O log de perguntas ainda é pequeno. A escolha partiu dos documentos, que também registram perguntas: uma FAQ, um serviço ou um parecer existe porque alguém precisou dele.

1. **Nome:** vem das seções das FAQs (173) e das classes dos serviços (30).
2. **Cobertura:** sinal forte em pelo menos 3 das 5 coleções. Sem isso, não há o que ligar.
3. **Procura:** quantas FAQs, serviços e consultas tratam do assunto. Os acórdãos ficam fora, porque medem conflito, e não dúvida.
4. **Cota:** IPVA, ITCMD e Simples têm lugar reservado, embora tenham poucos documentos.

Testei cerca de 50 candidatos. Ficaram fora os largos demais (importação, GIA e EFD, energia) e os que só aparecem em acórdão (decadência, documento inidôneo). O mantenedor aprovou os 30 em 31/12/2026.

**O limite do método:** ele mostra o que o portal publicou, não o que mais chega ao atendimento. A Fase 3 conferiu isso com o log e acrescentou quatro assuntos.

### 3.5 Decisões

**Definidas pelo mantenedor em 31/12/2026:**

| Nº | Decisão | Por quê |
|---|---|---|
| **D-GRF-1** | Um índice geral que serve às cinco coleções, com o **assunto** como entrada. Nome, artigo ou documento: qualquer um leva à mesma entrada | Quem atende pensa por assunto, não por tipo de documento |
| **D-GRF-2** | O arcabouço é nacional e de alto nível. O que é do estado fica na ficha | O trabalho feito uma vez serve a todos os estados |
| **D-GRF-3** | Começar pelos 30 assuntos do RS da §4.1, escolhidos a partir dos documentos; depois SP, PR e SC | Descobrir cedo, e barato, se funciona |

**Propostas por mim, já no patch:**

| Nº | Decisão | Por quê |
|---|---|---|
| **D-GRF-4** | Aspecto (isenção, base de cálculo, restituição) é **etiqueta**, não gaveta: um assunto pode ter vários. A lista é curta e provisória | O ROT ST é responsável, base de cálculo e restituição ao mesmo tempo. Numa árvore, seria preciso escolher um lugar só |
| **D-GRF-5** | O catálogo fica em `config/`; o índice, em `data/<id>/extracao/` | É a divisão que o repositório já tem entre configuração e dado. `extracao/` fica fora de `docs/`, então o `docs_hashes` e o boot não mudam |
| **D-GRF-6** | Três sinais, com a força registrada | Sem isso, uma menção de passagem pesaria como um parecer inteiro sobre o tema |
| **D-GRF-7** | Determinístico: sem LLM e sem rede. A mesma árvore dá o mesmo arquivo | Roda a cada atualização, de graça, e o resultado se confere por diff |
| **D-GRF-8** | A chave vai até o inciso e a alínea. O assunto vale para o dispositivo dele e tudo o que está abaixo | O art. 9º do Livro I trata de veículo para pessoa com deficiência, stents e hortaliças. No nível do artigo, tudo se misturaria |
| **D-GRF-9** | O `canonizar.rs` e o `dispositivos-index.json` ficam como estão | Mudar as chaves deles muda as consultas relacionadas, que estão em produção (pendência 45) |
| **D-GRF-10** | Nenhuma mudança no servidor antes da Fase 4 | Se não melhorar as respostas, não se paga |
| **D-GRF-11** | No acórdão, a citação que só está no corpo é sinal fraco | De 28 conferidas, 14 tratavam do assunto; na ementa e no resumo, 24 de 30 |
| **D-GRF-12** | A ficha lista as `secoes_largas` do portal. Se uma delas sumir das trilhas, a ferramenta avisa | O portal renomeia seções, e o nome novo voltaria a contar em silêncio |

**Aprovadas pelo mantenedor em 01/01/2027, depois da contagem do log (Fase 3):**

| Nº | Decisão | Por quê |
|---|---|---|
| **D-GRF-13** | Quatro assuntos novos: `guia-pagamento`, `nfe`, `remessa-retorno` e `frete`. Nenhum dos 30 sai | São os temas fora da lista que mais aparecem no log e que têm base na legislação e documentos em pelo menos quatro coleções |
| **D-GRF-14** | O campo `so_na_pergunta` guarda a palavra que diz o assunto numa pergunta e não liga documento | Como nome, "auto de lançamento" traria 85 acórdãos, e "cesta básica" traria de volta a cesta de medicamentos |

---

## 4. O que medi

Rodei o código sobre o **pacote público do RS** (`auli.com.br/downloads/rs.zip`, de 31/12/2026, sha256 conferido): 9.306 documentos.

### 4.1 Os 34 assuntos

Documentos com sinal forte em cada coleção, já com as correções da Fase 2 e os quatro assuntos da Fase 3 (`frete`, `nfe`, `remessa-retorno` e `guia-pagamento`):

| Grupo | Assunto | Serviços | FAQs | Legislação | Consultas | Acórdãos |
|---|---|---|---|---|---|---|
| ICMS: a regra | `difal` | 1 | 61 | 32 | 24 | 48 |
| ICMS: a regra | `diferimento-parcial` | 0 | 24 | 16 | 10 | 8 |
| ICMS: a regra | `antecipacao-fronteira` | 1 | 9 | 6 | 11 | 8 |
| ICMS: a regra | `bares-restaurantes` | 1 | 27 | 5 | 18 | 1 |
| ICMS: a regra | `cesta-basica` | 0 | 0 | 4 | 27 | 20 |
| ICMS: a regra | `credito-presumido-importacao` | 2 | 51 | 2 | 4 | 0 |
| ICMS: a regra | `transferencia-mesmo-titular` | 1 | 6 | 6 | 1 | 40 |
| ICMS: a regra | `adicional-pobreza` | 0 | 16 | 5 | 3 | 19 |
| ICMS: a regra | `credito-ativo-uso-consumo` | 1 | 7 | 13 | 6 | 53 |
| ICMS: a regra | `frete` | 8 | 79 | 25 | 18 | 15 |
| ICMS-ST | `rot-st` | 2 | 1 | 6 | 6 | 3 |
| ICMS-ST | `ajuste-st` | 2 | 10 | 6 | 10 | 99 |
| ICMS-ST | `calculo-st-mva` | 0 | 15 | 14 | 14 | 37 |
| ICMS-ST | `recuperacao-st` | 0 | 43 | 12 | 23 | 13 |
| ICMS-ST | `saida-de-produtos-da-st` | 0 | 90 | 2 | 1 | 4 |
| Cumprimento | `inscricao-estadual` | 11 | 108 | 23 | 11 | 2 |
| Cumprimento | `nfce` | 5 | 78 | 2 | 3 | 2 |
| Cumprimento | `nota-produtor-rural` | 1 | 114 | 3 | 0 | 1 |
| Cumprimento | `nfe` | 17 | 245 | 6 | 5 | 10 |
| Cumprimento | `remessa-retorno` | 0 | 5 | 10 | 20 | 34 |
| Cumprimento | `guia-pagamento` | 8 | 37 | 1 | 2 | 3 |
| Cumprimento | `transferencia-saldo-credor` | 4 | 9 | 15 | 7 | 5 |
| Cumprimento | `repeticao-indebito` | 11 | 14 | 5 | 8 | 131 |
| Cumprimento | `parcelamento` | 9 | 39 | 6 | 0 | 3 |
| Cumprimento | `certidao-situacao-fiscal` | 2 | 14 | 4 | 0 | 0 |
| Cumprimento | `divida-ativa-protesto` | 6 | 20 | 12 | 1 | 24 |
| Simples | `mei` | 5 | 59 | 32 | 1 | 5 |
| Simples | `exclusao-simples` | 0 | 12 | 9 | 1 | 168 |
| Simples | `sublimite-simples` | 2 | 2 | 5 | 1 | 3 |
| IPVA e ITCMD | `ipva-pagamento` | 6 | 9 | 19 | 0 | 0 |
| IPVA e ITCMD | `veiculo-pcd` | 3 | 5 | 8 | 0 | 0 |
| IPVA e ITCMD | `itcmd-aliquota` | 1 | 1 | 3 | 0 | 3 |
| IPVA e ITCMD | `itcmd-base-calculo` | 1 | 1 | 10 | 0 | 42 |
| Conflito | `impugnacao-lancamento` | 1 | 1 | 4 | 0 | 42 |

São 17 assuntos nas cinco coleções, 13 em quatro e 4 em três. Juntos, alcançam 2.479 documentos distintos do acervo; os 30 primeiros alcançavam 2.018.

### 4.2 Quantos documentos citam um dispositivo

| Coleção | Com dispositivo | Parte |
|---|---|---|
| Legislação | 1.610 de 1.610 | 100% |
| Acórdãos | 4.539 de 4.746 | 96% |
| Consultas | 362 de 387 | 94% |
| Serviços | 223 de 427 | 52% |
| FAQs | 500 de 2.136 | 23% |

Três em cada quatro FAQs não citam artigo. Por isso o nome do assunto é um sinal próprio, e os nomes do catálogo pesam tanto quanto os dispositivos.

### 4.3 Acerto

Conferi lendo a ementa, a trilha e o trecho, sem ler cada documento inteiro. A amostra das ligações traz uma por assunto e coleção, fora a legislação.

| O que conferi | Antes das correções | Versão do patch |
|---|---|---|
| Ligações fortes no assunto certo | 85 de 103 (83%) | 92 de 101 (91%) |
| Só os acórdãos | 17 de 28 (61%) | 22 de 26 (85%) |
| Chaves de dispositivo certas | 59 de 60 | o erro encontrado foi corrigido |

As duas amostras de ligações são sorteios diferentes. As correções foram quatro: o corpo do acórdão, as seções largas, nomes e dispositivos amplos demais no catálogo e o inciso em lista de artigos ("arts. 124 e 135, III" dava o inciso III também ao 124; eram 165 casos em 48.549 citações).

**O que ainda erra:** documento que cita o artigo de passagem ao tratar de um vizinho. Exemplo: o parecer sobre o regime de bares e restaurantes que menciona o ROT ST.

### 4.4 Outras medidas

- **O caso da §2.1:** o índice acha os cinco documentos do ROT ST, todos com sinal forte.
- **Nome largo atrapalha.** "Cesta básica" trazia a cesta de medicamentos; "cesta básica de alimentos" não traz.
- **Dispositivo largo também.** A LC 87/96, art. 8º inteiro, levava dezenas de acórdãos do Ajuste ST para o assunto do cálculo. Com os incisos e parágrafos certos, os acórdãos fortes caíram de 90 para 37.
- **Outro estado, mesmo código.** Com 25 documentos de SP e uma ficha de sete linhas, o `rot-st` achou 9 das 10 consultas buscadas, sem mudar uma linha de Rust.
- **Parecer retificado: não vale a pena agora.** Achei 11 pareceres do RS que se apresentam como retificação, reformulação ou esclarecimento de outro. Em só 2 casos encontrei o parecer antigo no acervo, e neles a busca já traz os dois lado a lado.
- **Tempo:** 11 segundos em `--release`.

---

## 5. As fases

Cada fase termina num portão humano. Trabalhe numa worktree: o `start_server.sh` compila o que estiver no checkout de produção.

### Fase 1 — Aplicar o patch (feita)

```bash
git worktree add -b indice-assuntos ../auli-indice-assuntos main && cd ../auli-indice-assuntos
cp <este arquivo> docs/
awk '/^````diff$/{f=1;next} /^````$/{f=0} f' docs/Estudo-grafos-novos-2027.md > /tmp/assuntos.patch
git apply --check /tmp/assuntos.patch && git apply /tmp/assuntos.patch
cd auli-server && cargo fmt --all --check && cargo clippy -p auli-collections --all-targets && cargo test -p auli-collections
cd .. && bash scripts/tools/check-sem-navi.sh
```

**Pronto quando:** tudo passa, com 9 testes novos (81 no crate).

O catálogo dos 30 assuntos já vem no patch: `config/assuntos.toml` e `config/assuntos/rs.toml`.

### Fase 2 — Rodar na árvore de produção e conferir (feita; falta o portão)

O subcomando lê `../data`, e a worktree não tem `data/`. Aponte um link para a de produção. O comando só escreve em `data/rs/extracao/assuntos-index.json`, que hoje não existe. **Não commite o link:** o `.gitignore` cobre `/data/*`, e não um link chamado `data`.

```bash
ln -s <raiz de produção>/data data
cd auli-server && cargo run --release -p auli-collections -- rs assuntos
```

1. Compare a tabela impressa com a da §4.1. Diferença pequena é atualização do acervo; diferença grande, investigue.
2. Trate os avisos `⚠️`. Hoje não há nenhum. "Nenhum documento cita" quase sempre é chave mal escrita na ficha; "nenhuma trilha tem a seção larga" é seção renomeada no portal.
3. Sorteie 60 ligações fortes (documento, assunto e trecho) e mostre ao mantenedor. A conferência da §4.3 foi minha; esta é a de quem conhece a matéria. **Meta:** 90% corretas.
4. Todo erro que vier de uma regra vira um caso de teste antes da correção.
5. Se um nome ou um dispositivo trouxer documento de outro assunto, troque-o no catálogo, não a regra no código.

**Resultado, em 31/12/2026.** Com o patch puro, a tabela saiu idêntica à da §4.1 original, sem avisos. Mas o primeiro sorteio de 60 ligações teve 51 certas, 3 duvidosas e 6 erradas: 85%, abaixo da meta. A causa estava em poucas entradas, e a conferência passou a ser por **motivo**: todas as ligações que um mesmo nome ou artigo traz, lidas juntas.

**Um erro de regra.** Em "arts. 212, IV e V do Livro II e arts. 1º; 3º, 4º, I e III do Livro IV", o corte no `;` separava o art. 1º do Livro dele. Ele ia para o Livro II, e 4 serviços de autorregularização entravam em `inscricao-estadual`. O teste veio antes da correção.

**No catálogo:**

| Assunto | O que trazia documento de outro assunto | Como ficou |
|---|---|---|
| `recuperacao-st` | "restituição do ICMS-ST": 23 acórdãos do Pleno sobre a base efetiva | saiu; eles estão em `ajuste-st`, por "complementação do ICMS-ST" |
| `rot-st` | o art. 36-A da Lei 8.820/89 inteiro | só o § 2º, que é a opção; o artigo é de `ajuste-st` |
| `credito-ativo-uso-consumo` | "uso e consumo" solto: DIFAL e ST | "bens", "material" ou "materiais" de uso e consumo |
| `inscricao-estadual` | "CGC/TE" solto: acórdãos de ST com remetente não inscrito | "inscrição no CGC/TE", "dados cadastrais do CGC/TE" e outros |
| `impugnacao-lancamento` | o art. 28 da Lei 6.537/73, que os acórdãos citam ao falar de prova | saiu; entraram "indeferimento da inicial" e "intempestividade da impugnação" |
| `bares-restaurantes` | o art. 23, VI, do RICMS: acórdãos sobre o que é bebida | só o art. 38-A |
| `ipva-pagamento` | o art. 2º da lei do IPVA: serviços de isenção | saiu; entraram "pagar IPVA", "pagamento de IPVA" e outros |
| `nfce` e `transferencia-mesmo-titular` | duas seções da legislação que juntam vários assuntos | entraram nas `secoes_largas` |

O total quase não mudou: 2.201 ligações fortes antes, 2.189 depois. Os 30 assuntos continuam em pelo menos três coleções.

**Acerto depois das correções**, na minha leitura, em dois sorteios sem nenhuma ligação do primeiro:

| Sorteio | Certas | Duvidosas | Erradas |
|---|---|---|---|
| Duas por assunto, em coleções diferentes | 53 | 4 | 3 |
| 60 ao acaso, entre todas | 55 | 4 | 1 |

Contando a dúvida como erro, são 88% e 92%: em torno da meta, sem folga. O primeiro destes dois sorteios é o que vai ao mantenedor.

**Limites conhecidos, que ficaram como estão:**

- **Citação de passagem.** Um acórdão do Ajuste ST que diz ser "inaplicável" o art. 38-A entra em `bares-restaurantes`; o serviço de isenção de IPVA para táxi entra em `mei`, porque cita o art. 18-A da LC 123.
- **Intervalo dá só as pontas.** "Arts. 25-A a 25-E" dá o 25-A e o 25-E, e o acórdão entra em `rot-st`.
- **Lista de parágrafos dá só o primeiro.** "§§ 2º e 3º" dá o § 2º.
- **"Art. 23 - A restituição…"** é lido como art. 23-A. São 28 chaves em 46.449, e nenhuma muda uma ligação. Escrevi a correção, medi e tirei: 25 linhas para nenhum efeito.

### Fase 3 — Conferir a lista com o log (feita)

Os 30 saíram dos documentos. O log diz se são os que mais chegam ao atendimento.

1. Um script local lê **só a seção `PERGUNTA (ANONIMIZADA)`** dos logs e conta em quantas perguntas aparece o nome de cada assunto. Grava em `data/eval/`, que está fora do git.
2. Mostre ao mantenedor a contagem e, no terminal, as perguntas sem assunto. Ele decide se algum entra ou sai.
3. **Não copie pergunta do log para `docs/`, commit, PR ou resposta:** o log tem dado pessoal (`auli_operations.md`, §7.0), e a anonimização pode falhar.
4. Para assunto novo, proponha os nomes e os dispositivos a partir da coleção `legislacao`, com o par que os fundamenta. O mantenedor aprova.

Com o log pequeno, a ausência de um assunto não prova nada. Não tire assunto só por isso.

**Resultado, em 01/01/2027.** Contei as perguntas do RS de julho a dezembro de 2026, sem as de teste e sem repetir pergunta igual. Os scripts imprimem só números, e quem leu as perguntas foi o mantenedor. O chat e o MCP são contados à parte, porque no MCP quem escreve é o assistente, e não o contribuinte.

Parte das perguntas que traz algum assunto:

| Catálogo | Chat | MCP |
|---|---|---|
| Os 30 assuntos, só pelos nomes | 23% | 24% |
| Os 30, com as palavras `so_na_pergunta` | 40% | 32% |
| Os 34, só pelos nomes | 30% | 37% |
| **Os 34, com as palavras** | **51%** | **49%** |

**Entraram quatro assuntos**, cada um com o par da `legislacao` que o fundamenta:

| Assunto | O par | Dispositivo na ficha |
|---|---|---|
| `guia-pagamento` | "Como pagar o ICMS no RS: GA, GNRE ou autoatendimento?" | nenhum |
| `nfe` | "Quem é obrigado a emitir NF-e no RS?" e "Até quando posso cancelar uma NF-e no RS?" | RICMS, Livro II, arts. 20-A e 26-A |
| `remessa-retorno` | "Remessa para industrialização ou conserto em outro Estado tem suspensão do ICMS no RS?" | RICMS, Livro I, art. 55 |
| `frete` | "O frete dentro do RS é isento de ICMS para empresa inscrita?" | RICMS, Livro I, art. 10, IX |

**Três trocas em relação ao que o mantenedor viu na proposta**, porque a entrada trazia documento de outro assunto:

- O art. 40 do Livro I saiu de `guia-pagamento`. Fora o par da lei, que entra pelo nome, só trazia um serviço sobre fiscalização e uma FAQ sobre transporte.
- O art. 7º do Livro I saiu de `frete`. Trazia uma FAQ de importação. No lugar dele entrou o art. 10, IX, a isenção do frete.
- A seção "Documentos Fiscais / Nota Fiscal Eletrônica" entrou nas `secoes_largas`. Ela levava para `nfe` 36 serviços só pela seção, como os de CT-e, de cupom fiscal e de gráficas.

**As palavras `so_na_pergunta`.** Cada uma foi conferida nos títulos públicos das FAQs e dos serviços, que também são perguntas. Ela entra se a maioria dos títulos com ela trata do assunto; sem título que sirva de prova, entra se o sentido não deixa dúvida. Por essa regra ficaram fora "transporte", "remessa", "filial", "IPVA" sozinho, "consumidor final", "produtor rural" e "parcelas".

Quatro entraram sem passar limpo por essa regra, e a Fase 4 dirá se atrapalham:

- **"Auto de lançamento":** só quatro títulos a trazem, e nenhum é sobre impugnação. Mas, no log, quase nenhuma pergunta com ela fala em pagar.
- **"Guia":** os títulos falam também da guia de liberação (GLME) e da de informação (GIA). No log, é quase sempre a de pagamento.
- **"Restituição":** metade dos títulos é da restituição do ICMS-ST, que tem assuntos próprios.
- **"Industrialização":** os dois títulos são de importação. Entrou pelos pareceres e pela legislação: 13 dos 19 com ela na ementa ou no título são do assunto.

**Acerto dos quatro novos**, na minha leitura de 60 ligações sorteadas fora da legislação: 59 certas e 1 duvidosa. Os 30 antigos ficaram com os mesmos documentos.

**O que continua fora:**

- **Certidão de quitação do ITCD** (decisão 2 da §9): uma única pergunta no chat.
- **GIA, consulta de débitos, andamento de processo e DeSTDA:** têm procura, mas as FAQs e os serviços já os respondem juntos. Nenhum par da `legislacao` explica a GIA.
- **Perguntas gerais sobre o ITCD:** "ITCD" sozinho não diz se a dúvida é da alíquota ou da base de cálculo, que são dois assuntos.

**Limites:** antes de 18/11/2026 não dá para separar as perguntas de teste das reais. E a contagem mostra que a palavra está na pergunta, não que o assunto está certo: isso é da Fase 4.

### Fase 4 — Medir antes de ligar (portão: seguir ou parar)

**O gabarito.** Uma pergunta por assunto (são 34 desde a Fase 3, e o critério abaixo foi escrito para 30): do log quando houver, e, quando não houver, escrita pelo mantenedor como o contribuinte perguntaria. Não use título de FAQ como pergunta: a busca acharia a própria FAQ. Para cada uma, o mantenedor marca os documentos que deveriam aparecer, **sem olhar o índice**. Se olhar, a medição só confirma o que o índice já diz.

**As três colunas:**

| Coluna | O que é |
|---|---|
| A | a consulta Geral de hoje |
| B | A + o índice de assuntos, pela regra da §6 |
| C | A + a busca híbrida do PR #243 |

**O que contar:** quantos documentos do gabarito cada coluna encontra, e quantos dos acrescentados não têm a ver com a pergunta.

**Critério proposto para seguir com a B:** ela acha documento que faltava em pelo menos 10 das 30 perguntas, e no máximo 1 em cada 4 documentos acrescentados é irrelevante. **Se a C resolver o mesmo, prefira a C:** é mais barata e não tem catálogo para manter. O caso da §2.1, sozinho, a C talvez resolva, porque o nome está no título.

Faça a medição como módulo `#[cfg(test)]` com testes `#[ignore]`, no molde do `fase0_hibrida.rs` do PR #243. Nenhum caminho de produção muda.

**Resultado, em 01/01/2027: nenhuma coluna passa no critério.** A recomendação é parar.

**Como foi medido, e o que mudou em relação ao texto acima.** As mudanças foram feitas antes de julgar qualquer documento:

- **As perguntas** são 34, uma por assunto (Anexo B). Foram escritas pelo Claude, como o contribuinte perguntaria, e o mantenedor mandou usá-las como estão. Nenhuma veio do log, e nenhuma é título de documento.
- **Uma quarta coluna, a D:** A mais os documentos seguintes da mesma busca. É o controle, e diz se bastaria mostrar mais do mesmo. B, C e D acrescentam até 3 documentos por coleção.
- **O gabarito** é feito só dos documentos que alguma coluna acrescenta, e não do acervo inteiro. São 1.110, e cada rodada sorteia um por coluna em cada pergunta. Quem julga vê os documentos embaralhados, sem saber de qual coluna vieram.
- **O critério** virou 11 de 34 perguntas e no máximo 25% que não ajudam. Dúvida conta como não ajuda. Se mais de uma coluna passar, vale a mais simples: D, depois C, depois B. Faixa de 90% toda acima de 25% já reprova; se ficar no meio, faz-se outra rodada, até três.

**As duas leituras dos 98 documentos da primeira rodada:**

- **O mantenedor** mandou considerar todos úteis, sem marcar um a um. Assim as três colunas passam com 100%, e a regra escolheria a D. Essa marcação não separa uma coluna da outra.
- **O Claude** leu os 98 às cegas e fechou as marcas antes de ver a origem: 17 ajudam, 9 são dúvida e 72 não ajudam. É a leitura da tabela:

| Coluna | Julgados | Não ajudam (faixa de 90%) | Perguntas com documento útil que faltava | Critério |
|---|---|---|---|---|
| B, índice por assunto | 31 | 67% (52 a 81) | 11 de 34 | não passa |
| C, busca híbrida | 34 | 92% (83 a 97) | 3 de 34 | não passa |
| D, mais do mesmo | 34 | 91% (82 a 97) | 3 de 34 | não passa |

As perguntas da quarta coluna da tabela são um mínimo, porque só um documento por pergunta foi julgado. Contar a dúvida como ajuda não muda o resultado: 60%, 86% e 76% não ajudam. Tirar os acórdãos também não.

**O que isso diz:**

- **O índice acha o que a busca não acha.** Cerca de 1 em cada 3 documentos dele ajuda, contra menos de 1 em 10 nas outras duas. Mas dois que não ajudam para cada um que ajuda atrapalhariam a resposta.
- **Aumentar a cota da consulta Geral não serve.** O que vem depois do que ela já mostra quase nunca ajuda.
- **Achar o assunto não é o problema.** A regra achou o assunto esperado em 27 das 34 perguntas, e nenhum assunto em 3. O problema é escolher, dentro do assunto, o documento que responde.
- **As duas leituras levam ao mesmo lugar:** nenhuma manda ligar o índice ao chat.

**O que fica para depois.** O índice continua no repositório, sem uso pelo servidor. Uma regra mais estreita pode valer outra medição: na amostra, os acertos da B vieram da legislação (6 de 11), dos acórdãos (3 de 6) e das consultas (2 de 6), e nenhum das FAQs e dos serviços (0 de 8). É só uma pista, com poucos documentos, e testá-la pede **perguntas novas**: com estas, a conta só confirmaria o que já se viu.

**Limites:**

- **Quem julgou não é neutro nem da área.** O Claude escreveu as perguntas e montou o índice, e leu só o começo de cada documento. Esse viés deveria favorecer a B, que mesmo assim não passou.
- **A C foi medida só como acréscimo à consulta Geral.** O resultado não diz nada da busca híbrida no lugar da de hoje, nem na busca por número, que foi onde ela se saiu melhor na Fase 0 do PR #243.
- **Medi os documentos achados, não as respostas do chat.**
- **As quatro palavras em dúvida da Fase 3** continuam em dúvida: uma pergunta por assunto não basta para dizer se atrapalham.

**A ferramenta** é o `auli-cli/src/geral/fase4.rs`, só em `cfg(test)`. Usa a busca e os cortes da própria consulta Geral e confere a lista da coluna A contra o que ela mostra de verdade. Tem quatro testes, e as sete mutações feitas foram pegas. O `auli-core/src/sparse.rs` veio do PR #243 sem mudança. A página de julgar e a conta ficaram fora do git.

### Fase 5 — Ligar à consulta Geral (não começa: a Fase 4 não aprovou)

Está na §6. Entra junto o passo `assuntos` no `scripts/build-packs.sh`, ao lado do laço do `indice` e só para a entidade que tiver ficha. Sem isso, a árvore muda e o índice fica velho.

### Fase 6 — SP, PR e SC (não começa sem decisão do mantenedor)

Um arquivo novo por estado (`config/assuntos/sp.toml`), sem código. Se um estado exigir mudança no Rust, pare e descreva o caso. Esses três não têm a coleção `legislacao`: o dispositivo sai das consultas, e a coluna da lei fica vazia.

---

## 6. A regra do chat (Fase 5)

É a regra que a Fase 4 mediu e não aprovou. Fica aqui como registro do que foi testado.

A função fica no `auli-retrieval`, ao lado de `consultas_relacionadas`, com a mesma regra de degradação: **índice ausente ou ilegível devolve vazio**, e a entidade sem ficha se comporta como hoje.

```rust
/// Os documentos do assunto da pergunta que a busca vetorial não trouxe.
/// `ranking` = por coleção, todos os doc_path, do mais próximo da pergunta ao mais distante, e quantos
/// deles já vieram.
pub fn documentos_do_assunto(
    docs_root: &Path,
    entity_id: &str,
    pergunta: &str,
    ranking: &[(Kind, Vec<String>, usize)],
) -> Vec<(Kind, String)>
```

**Como descobrir o assunto da pergunta:**

1. Um item do campo `na_pergunta` do índice, nome ou palavra, está na pergunta (mesma comparação do índice). Se dois casarem, vale o mais longo.
2. Se nenhum casar: o assunto a que pertencem, por sinal forte, documentos de **pelo menos duas coleções** entre os 3 primeiros de cada uma.
3. No máximo 2 assuntos. Sem assunto, nada muda.

**O que acrescentar:** até 3 documentos por coleção, só de sinal forte, que ainda não vieram: **os mais próximos da pergunta**. A ordem do índice não basta, porque alguns assuntos têm mais de cem documentos fortes. O `query_scored` do `vector-store`, chamado com `len()`, já devolve a coleção inteira em ordem.

**Onde entram:**

- Legislação, consultas, serviços e FAQs vão ao contexto, no fim de cada coleção, com a numeração corrida. O corte de 0,40 das consultas (D-GER-6) não se aplica a eles, porque quem os escolheu foi o assunto; a distância só os ordena.
- **Acórdãos vão só à lista de fontes** (D-GER-3).
- Na ADERÊNCIA do log, a distância e o assunto: `consulta (pelo assunto rot-st)`.
- FAQ de programa encerrado continua de fora (D-GER-21).

**Quando algo falha:** `doc_path` que não está no pack é ignorado, com um `warn!`. O índice pode estar um passo atrás da árvore, e isso não derruba a pergunta.

**Testes:** pergunta com o nome; pergunta sem o nome, com o assunto vindo de duas coleções; só uma coleção (não ativa); documento já achado (não repete); índice ausente (saída idêntica à de hoje). Confirme cada um por mutação.

---

## 7. O que já foi verificado

| Verificação | Resultado |
|---|---|
| `cargo test -p auli-collections` | 83 passam (11 novos) |
| `cargo clippy` e `cargo fmt --check` no crate | sem avisos |
| Rodar no acervo público completo | 9.306 documentos, sem aviso; 9.307 na árvore de produção, idem |
| Mutação, em 17 defeitos | os testes pegam os 17 (2 testes precisaram de reforço) |
| Rodar duas vezes | o mesmo arquivo, byte a byte |
| Patch extraído deste arquivo e aplicado sobre `db5b593` e `f5cf36c` | aplica e passa |

As mutações: aceitar "LC" como número romano; ignorar o parêntese da norma; dar chave ao RICMS sem o Livro; cortar o período em "inc."; casar o inciso X com o XL; comparar nomes sem fronteira de palavra. A sétima era da retificação de pareceres, que saiu do patch. As seis novas: contar a seção larga; tratar o corpo do acórdão como sinal forte; ignorar a citação dele; calar o aviso de seção larga; dar o inciso a todos os artigos da lista; dar ao último o inciso que vem antes dela. As quatro da Fase 3: a palavra `so_na_pergunta` ligar documento, no arcabouço e na ficha; o índice perder as palavras de um ou da outra.

---

## 8. Fora da primeira versão

- **Pareceres retificados** (§4). Vale rever em SP, que tem 7.455 consultas; não medi.
- **Índice na tela** (uma aba "Assuntos"). Depois que o conteúdo estiver bom.
- **Artigo na pergunta** ("o que trata do art. 23, XXXV?"). O `citacoes.rs` já sabe ler; falta levá-lo a um crate que o servidor enxergue.
- **IN DRP 45/98, convênios e Apêndices sem artigo.** Os serviços citam muito a IN, mas ela não está no acervo.
- **Ferramenta MCP por assunto.**
- **Grafo desenhado com os assuntos.** O `assuntos-index.json` já tem nós e arestas para isso.
- **LLM para as FAQs sem artigo nem nome.** Só se a Fase 4 mostrar que elas fazem falta.
- **Vocabulários públicos.** O [tesauro do STJ](https://arquivocidadao.stj.jus.br/index.php/direito-tributario) e a tabela de assuntos do CNJ podem ajudar a nomear assuntos. Foram feitos para processos judiciais, e não conferi se cobrem cadastro, nota fiscal e guia.

---

## 9. Decisões suas

| Nº | Pergunta | Minha recomendação |
|---|---|---|
| 1 | As decisões D-GRF-4 a D-GRF-12 estão certas? | Sim, como estão |
| 2 | Certidão de quitação do ITCD, que estava na semente e não entrou nos 30, volta? | Não volta: o log trouxe uma única pergunta (Fase 3). Tem 2 serviços e 1 par de legislação |
| 3 | O critério da Fase 4 (10 de 30 perguntas; no máximo 1 irrelevante em 4) | Mantido: com 34 assuntos, 11 de 34 e no máximo 25% que não ajudam, fixado antes de medir |
| 4 | Quem mantém o catálogo depois dos 30? | Uma pessoa por vez, com mudança por PR |
| 5 | Parar aqui, sem ligar o índice ao chat? | Sim. As Fases 5 e 6 só voltam com uma regra mais estreita, medida com perguntas novas |

---

## 10. Riscos e o que não verifiquei

- **A conferência é minha, não de quem conhece a matéria.** Li a ementa e o trecho, não o documento inteiro. O portão da Fase 2 refaz isso com o mantenedor.
- **O log ainda é pequeno.** Metade das perguntas do chat continua sem assunto, e uma parte delas não é de nenhum tema que se repita (Fase 3).
- **Não medi se as respostas do chat melhoram.** A Fase 4 mediu os documentos achados, e pela leitura do Claude.
- **O acórdão aplica a lei da época dos fatos**, e a `legislacao` traz a redação de 2027 em parte das normas. O mesmo artigo pode ter mudado. O índice liga pelo número do artigo e não sabe disso; o `rs-geral.txt` já avisa o modelo.
- **Trecho com muitas normas confunde a regra.** O erro que conheço vem de "RICMS (art. 108-B Livro II, art. 33 Livro I, inc. II art. 26 Livro II, inc. I art. 60 …)".
- **O catálogo pode envelhecer.** Assunto novo só entra se alguém o escrever. Trinta e quatro são fáceis de manter; trezentos, não.

---

## Anexo A — o patch

O patch saiu deste documento ao ser aplicado: o código e o catálogo estão no git, nos três primeiros commits da branch `indice-assuntos`. O primeiro é o patch como veio; os outros dois são as correções da Fase 2.

## Anexo B — as perguntas da Fase 4 e as marcas

As marcas são da leitura do Claude, às cegas, de um documento sorteado por coluna. O traço diz que a coluna não acrescentou nada, porque a regra não achou assunto.

| Assunto | Pergunta | B | C | D |
|---|---|---|---|---|
| `adicional-pobreza` | Vendo perfumes e cosméticos no RS. Tenho que pagar algum adicional além do ICMS normal? | — | não | não |
| `ajuste-st` | Vendi a mercadoria por um preço maior do que o usado no cálculo da ST. Preciso pagar a diferença para o Estado? | não | não | não |
| `antecipacao-fronteira` | Minha loja é do Simples e compra mercadoria de Santa Catarina para revender. Preciso pagar ICMS quando ela entra no RS? | não | não | não |
| `bares-restaurantes` | Tenho um restaurante que não é do Simples. Existe um jeito de pagar menos ICMS sobre as refeições? | ajuda | não | ajuda |
| `calculo-st-mva` | Como calculo o ICMS-ST de uma mercadoria que comprei de outro estado com alíquota de 4%? | não | não | não |
| `certidao-situacao-fiscal` | Preciso de uma certidão negativa para participar de uma licitação. Como tiro? | não | não | não |
| `cesta-basica` | Quais produtos da cesta básica pagam menos ICMS no RS? | ajuda | não | dúvida |
| `credito-ativo-uso-consumo` | Comprei uma máquina para a fábrica. Posso aproveitar o ICMS que veio na nota? | — | não | não |
| `credito-presumido-importacao` | Importo mercadorias pelo porto de Rio Grande para revender. Existe algum benefício de ICMS para isso? | não | não | ajuda |
| `difal` | Uma loja de São Paulo vende pela internet para pessoa física aqui no RS. Quem paga o DIFAL? | dúvida | ajuda | não |
| `diferimento-parcial` | Vendo para uma indústria aqui do estado. Posso destacar só 12% de ICMS na nota? | não | não | não |
| `divida-ativa-protesto` | Minha empresa está em dívida ativa e o nome foi para o Serasa. O que faço para limpar? | não | não | não |
| `exclusao-simples` | Recebi um aviso de que minha empresa vai sair do Simples por causa de dívida. Como evito? | dúvida | não | dúvida |
| `frete` | Sou caminhoneiro autônomo e vou levar uma carga para o Paraná. Tenho que pagar o ICMS do frete antes de sair? | não | não | não |
| `guia-pagamento` | Perdi a guia do ICMS. Onde emito outra para pagar? | não | não | não |
| `impugnacao-lancamento` | Recebi um auto de lançamento e não concordo com o valor. Qual é o prazo e como contesto? | ajuda | não | não |
| `inscricao-estadual` | Vou abrir uma loja. Como tiro a inscrição estadual? | não | não | não |
| `ipva-pagamento` | Comprei um carro usado que tem IPVA antigo em aberto. Quem tem que pagar? | não | ajuda | não |
| `itcmd-aliquota` | Vou receber um apartamento de herança. Quantos por cento de imposto vou pagar? | não | não | não |
| `itcmd-base-calculo` | O Estado avaliou a casa do inventário acima do preço de mercado. Como esse valor é calculado? | não | não | não |
| `mei` | Sou MEI e vendo artesanato. Preciso de inscrição estadual e de emitir nota? | não | não | não |
| `nfce` | Minha loja vende direto para o consumidor. Que nota preciso emitir e que programa eu uso? | ajuda | não | não |
| `nfe` | Emiti uma NF-e com o endereço do cliente errado. Dá para corrigir ou tenho que cancelar? | não | não | não |
| `nota-produtor-rural` | Planto soja e vendo para uma cerealista. Ainda posso usar o talão de papel? | — | não | não |
| `parcelamento` | Devo três meses de ICMS e não consigo pagar à vista. Em quantas vezes posso parcelar? | não | não | não |
| `recuperacao-st` | Comprei mercadoria com a ST já paga e vendi para outro estado. Como recupero o imposto? | ajuda | não | não |
| `remessa-retorno` | Vou mandar uma máquina para consertar em Santa Catarina. Que nota eu faço, e tem ICMS? | ajuda | não | não |
| `repeticao-indebito` | Paguei o mesmo ICMS duas vezes. Como peço a restituição? | ajuda | dúvida | ajuda |
| `rot-st` | Vale a pena aderir ao ROT ST? O que muda se eu entrar, e até quando vale? | ajuda | não | não |
| `saida-de-produtos-da-st` | Um produto que eu vendo saiu da substituição tributária. O que faço com o estoque? | ajuda | dúvida | dúvida |
| `sublimite-simples` | Minha empresa é do Simples e passou de R$ 3,6 milhões este ano. O ICMS muda? | ajuda | não | não |
| `transferencia-mesmo-titular` | Vou passar mercadoria da matriz para a filial em outro estado. Paga ICMS? | ajuda | não | não |
| `transferencia-saldo-credor` | Tenho saldo credor de ICMS por causa de exportação. Posso passar para um fornecedor? | não | ajuda | dúvida |
| `veiculo-pcd` | Meu filho é autista. Consigo comprar um carro sem ICMS e sem IPVA? | dúvida | não | dúvida |
