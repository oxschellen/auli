# REGISTRO — Coleção Legislação: datasets de perguntas e respostas

Documenta as **fontes** dos textos legais e as **convenções** usadas na geração dos
datasets P/R da coleção `legislacao` do Auli — o **conteúdo**. A implantação no
código está na §3.13 do [auli_code.md](auli_code.md), com as decisões `D-LEG-*` na
§3.13.1 (vieram da `TAREFA-LEGISLACAO.md`, que morreu executada em 20/08/2026).

Última atualização: 20/08/2026 — o IPVA entrou com lei e regulamento (§§2.5 e
2.6) e a parte tributária da CF está **fechada**: o art. 195 e o ADCT ficaram
fora por decisão (§2.2-g).

---

## 1. Escopo temporal — regra pré-reforma

O acervo é especialista no regime **anterior à reforma tributária**. Regra geral,
decidida em 13/08/2026:

> **Redação vigente = última redação anterior à EC 132/2023.**

Consequências práticas:

- Alterações da EC 132 (IBS, CBS, transição, ITCMD progressivo, IPVA sobre
  embarcações/aeronaves etc.) **não entram** nos pares.
- Cada lei (ou artigo-piloto) recebe **1 par sentinela** explicitando o corte
  temporal ao usuário do chat.
- Fica documentada em cada dataset qual foi a última emenda/lei alteradora
  considerada.

**Exceção:** a LC 123/2006 está na redação em vigor em 1º/01/2027, já com a reforma (LC 214/2025,
227/2026 e 238/2026). Decisão de 29/12/2026, em `REGISTRO-lc123-redacao-2027.md`.

**Calendário da reforma:** a pasta `Emenda Constitucional 132-2023 — Calendário da reforma tributária (2026 a 2033)`
traz as regras de transição na posição de 29/12/2026. É exceção ao corte anterior à EC 132/2023, que continua para a
Constituição. Decisão em `REGISTRO-calendario-reforma.md`.

**ITCD:** os pares seguem a lei do Estado, que ainda não foi adaptada à LC 227/2026. Onde as duas diferem, uma nota diz
o que a lei complementar prevê. Decisão em `REGISTRO-itcd-lc227.md`.

## 2. Fontes por lei

### 2.1 Lei 6.537/1973 (procedimento tributário administrativo — RS)

- **Fonte:** texto compilado no site da SEFAZ-RS (`inpKey=109403`), usado como
  `link` de todos os pares.
- **Texto integral de referência:** `data/rs/ref/rs-lei-6537-1973-texto-vigente.md`
  (fora de `docs/`; ver §3.7).
- **Status:** 134 pares implantados (PR #149); quatro novos em 29/12/2026: multa por crédito
  indevido, imóvel alugado em dação, pedido de reconsideração ao TARF (art. 60) e multa da declaração
  mensal do ICMS no Simples Nacional (art. 11, IV, "i").
- **Conferência de 29/12/2026:** os 134 pares foram relidos contra a página oficial, atualizada até a
  Lei 16.109/2024, e 45 foram corrigidos. Em 27, só o número do artigo: o ref de onde saíram numera
  parte da lei com um artigo a menos. Em 18, o conteúdo: multa de 40%, alínea "j" do art. 8º, I,
  compensação e isenção revogadas, SELIC na restituição, prazo do recurso voluntário e as regras que
  o STF derrubou (ADI 2.405).
- **Segunda revisão, no mesmo dia:** mais 7 textos e 6 capítulos do caminho corrigidos. O depósito só
  libera a mercadoria apreendida pela própria operação (arts. 85 e 91), a multa das parcelas vale
  também para o imposto declarado (art. 71, § 2º, par com título novo) e a lista de infrações
  qualificadas ficou completa (art. 8º, I). Fora desta lei, o art. 34 da LC 123 passou a citar a Lei
  8.820, art. 3º-A, e os pares de compensação citam a Lei 15.038/2017 (precatórios).
- **30/12/2026:** o par da apreensão diz que o leilão só vale para o art. 81, I (art. 85, § 2º), e o do art. 16
  ganhou título em linguagem comum, porque a busca não o achava por "ação fiscal".
- **Notas da LC 236/2026, no mesmo dia:** 21 pares passaram a dizer o que mudou no CTN: multa de mora na
  denúncia espontânea, limite de 75% para a multa, descontos mínimos, prazos em dias úteis e recursos. A
  lei gaúcha ainda não mudou; onde o CTN dá prazo ao Estado (04/09/2028), a nota diz. Vinte pares só
  ganharam nota no fim. Rever quando o Estado adaptar a lei ou a Receita Estadual orientar.
- **O par do crédito indevido (art. 9º, II e III) lista os casos de propósito:** ele abria com "em regra,
  60%", e o chat parava ali até para a nota sem operação efetiva, que é 100% mesmo com boa-fé (arts. 7º, I,
  e 8º, I, "a"). Nota no fim do par não corrigia.
- **O par da multa por atraso (art. 71) cita o ICMS no título**, porque a busca não o achava por "ICMS com
  atraso". Achado por mais perguntas, ele precisou listar também a Dívida Ativa (25%) e o Auto de
  Lançamento (multas do art. 9º); sem isso, o chat dizia "até 20%" para quem foi autuado.
- **Contestar o Auto de Lançamento tem par próprio, em linguagem comum** ("Fui autuado pela Receita
  Estadual…", arts. 24 e 28), porque a busca não achava o do art. 28 por "onde impugno um auto de
  lançamento de ITCD" nem por "como me defender". Os nomes dos portais e do serviço vêm da Carta de
  Serviços da Receita, e não da lei: reconferir de tempos em tempos. O par do prazo diz que o protocolo é
  eletrônico (IN DRP 45/98, Título V, Capítulo XIII, item 1.2), e o do art. 17 diz "GIA". Sem isso, o chat
  negava o protocolo pela internet e dizia que o ICMS declarado pode ser impugnado.
- **A multa do ITCD em atraso (Lei 8.821, art. 28) usa os percentuais desta lei, sem os 25% da Dívida
  Ativa, de propósito:** essa regra é do IPVA e do imposto declarado em guia informativa (art. 9º, § 2º). A
  Receita Estadual diz que o cálculo feito na DIT não é o lançamento do ITCD.
- **A multa do Simples é um par próprio de propósito:** somada ao par da guia informativa, o chat
  respondia 30 UPF-RS para a GIA de qualquer empresa, e não 120.
- **A falta de nota fiscal tem dois pares, de 30/12/2026:** o da venda (art. 11, II, "d") e o da compra ou
  nota de entrada ("a"). Sem eles, o chat respondia com a multa do MDF-e ou dizia que não havia regra. Os
  dois separam "com prejuízo ao Estado" (100% do imposto, art. 8º, I, "h" e "d") de "sem prejuízo" (10%)
  de propósito: com "imposto pago" e "imposto não pago", o chat trocava um pelo outro. O CT-e tem frase
  própria com as duas multas, e a do ISS evita a multa do ICMS na nota de serviço. O limite do STF
  (Tema 487) e a frase do consumidor final não estão nesta lei.
- **O ref ainda é o antigo**, com os mesmos erros. Para conferir a 6.537, use a página oficial.

### 2.2 Constituição Federal — art. 155 (piloto da parte tributária)

- **Link oficial dos pares:** compilado do Planalto —
  `https://www.planalto.gov.br/ccivil_03/constituicao/constituicao.htm`
- **Base textual da consolidação pré-EC 132:**
  1. PDF do Senado com o art. 155 integral (retrato já com EC 3/1993, EC 33/2001
     e EC 42/2003): `https://legis.senado.leg.br/sdleg-getter/documento?dm=4345148&disposition=inline`
  2. **+ EC 87/2015** aplicada por cima: nova redação do § 2º, VII e VIII
     (alíneas "a" e "b" do VII revogadas), conferida no texto da própria emenda
     (`ccivil_03/constituicao/emendas/emc/emc87.htm`).
  3. Após a EC 87/2015 não houve alteração no art. 155 até a EC 132/2023.
- **Texto consolidado de referência:** `ref/cf-art-155-redacao-pre-ec132.md`
  (neste pacote), com anotação de emenda dispositivo a dispositivo.
- **Ferramenta de conferência para os próximos artigos:** o `normas.leg.br`
  aceita consolidação **por data** na URL — ex.
  `https://normas.leg.br/?1988@2023-12-19!art145` devolve a redação vigente
  em 19/12/2023 (véspera da EC 132). Usar como segunda fonte ao consolidar
  os arts. 145–154, 156–162.
- **Status:** 41 pares gerados em 14/08/2026 (blocos 1–8), aguardando revisão
  do mantenedor no site do Auli.

### 2.2-b Constituição Federal — arts. 150 a 152 (limitações ao poder de tributar)

- **Link oficial dos pares:** o mesmo compilado do Planalto.
- **Base textual da consolidação pré-EC 132:** texto original de 1988 + EC 3/1993
  (art. 150, §§ 6º e 7º) + EC 42/2003 (art. 150, III, "c", e § 1º) + EC 75/2013
  (art. 150, VI, "e"). Última alteração antes da EC 132: **EC 75/2013**.
  Arts. 151 e 152 permanecem na redação original.
- **Armadilhas pré-EC 132 identificadas** (mudanças da EC 132 que NÃO entram):
  1. art. 150, VI, "b" — vale **"templos de qualquer culto"** (a menção a
     entidades religiosas e suas organizações assistenciais é da EC 132);
  2. art. 150, § 2º — **sem** a empresa pública prestadora de serviço postal
     (inclusão da EC 132; antes, a proteção da ECT era jurisprudencial —
     RE 601.392, anotado no par correspondente).
- **Texto consolidado de referência:** `ref/cf-arts-150-152-redacao-pre-ec132.md`.
- **Status:** 23 pares gerados em 14/08/2026 (blocos 9–12).

### 2.2-c Constituição Federal — arts. 145 a 149-A (princípios gerais)

- **Link oficial dos pares:** o mesmo compilado do Planalto.
- **Base textual da consolidação pré-EC 132:** texto original de 1988 + EC 33/2001
  (art. 149, §§ 2º–4º) + EC 39/2002 (art. 149-A) + EC 42/2003 (art. 146, III, "d",
  e parágrafo único; art. 146-A; art. 149, § 2º, II) + EC 103/2019 (art. 149,
  §§ 1º e 1º-A a 1º-C). Última alteração antes da EC 132: **EC 103/2019** —
  que ENTRA no corte (reforma da previdência é anterior à reforma tributária).
- **Armadilhas pré-EC 132 identificadas**:
  1. art. 145 — os **§§ 3º e 4º** (simplicidade, transparência, justiça tributária,
     cooperação, meio ambiente; atenuação de regressividade) são da EC 132:
     não existem neste corte;
  2. art. 146 — a EC 132 deu nova redação ao III, "d", e transformou o
     **parágrafo único em § 1º**: aqui valem a redação da EC 42 e o
     "parágrafo único".
- **Texto consolidado de referência:** `ref/cf-arts-145-149a-redacao-pre-ec132.md`.
- **Status:** 16 pares gerados em 14/08/2026 (blocos 13–16).

### 2.2-d Constituição Federal — arts. 153 e 154 (impostos da União)

- **Link oficial dos pares:** o mesmo compilado do Planalto.
- **Base textual da consolidação pré-EC 132:** texto original de 1988 + EC 20/1998
  (revogação do art. 153, § 2º, II) + EC 42/2003 (art. 153, § 3º, IV, e § 4º).
  Última alteração antes da EC 132: **EC 42/2003**. Art. 154 nunca alterado.
- **Armadilhas pré-EC 132 identificadas**: o inciso VIII do art. 153 (Imposto
  Seletivo) e o § 6º são da EC 132 — não existem neste corte (nota no par
  do caput).
- **Texto consolidado de referência:** `ref/cf-arts-153-154-redacao-pre-ec132.md`.
- **Status:** 12 pares gerados em 14/08/2026 (blocos 17–19).

### 2.2-e Constituição Federal — art. 156 (impostos dos Municípios)

- **Link oficial dos pares:** o mesmo compilado do Planalto.
- **Base textual da consolidação pré-EC 132:** texto original de 1988 + EC 3/1993
  (inciso III; revogações do IV e do § 4º) + EC 29/2000 (§ 1º) + EC 37/2002
  (§ 3º, I e III). Última alteração antes da EC 132: **EC 37/2002**.
- **Armadilhas pré-EC 132 identificadas**: o inciso III do § 1º (atualização da
  base de cálculo do IPTU pelo Executivo) é da EC 132 — não existe no corte,
  em que a majoração da base acima da correção monetária exige lei (Súmula 160
  do STJ, anotada no par); os arts. 156-A/156-B (IBS) também são da EC 132.
- **Texto consolidado de referência:** `ref/cf-art-156-redacao-pre-ec132.md`.
- **Status:** 8 pares gerados em 14/08/2026 (bloco 20).

### 2.2-f Constituição Federal — arts. 157 a 162 (repartição das receitas tributárias)

- **Link oficial dos pares:** o mesmo compilado do Planalto.
- **Base textual da consolidação pré-EC 132:** texto original de 1988 + EC 3/1993 e
  EC 29/2000 (art. 160) + EC 42/2003 (158, II; 159, III e § 4º) + EC 44/2004
  (159, III — 29%) + EC 55/2007 (159, I, "d") + EC 84/2014 (159, I, "e") +
  EC 108/2020 (158, parágrafo único, I e II) + EC 112/2021 (159, I — 50% e
  alínea "f") + EC 113/2021 (160, §§ 1º e 2º). Última alteração antes da
  EC 132: **EC 113/2021**.
- **Linha do tempo do art. 159, I** (verificada — fonte de erro comum):
  47% original → 48% (EC 55, +1% dez) → 49% (EC 84, +1% jul) → 50%
  (EC 112, +1% set). Alíneas d/e/f = dezembro/julho/setembro.
- **Armadilhas pré-EC 132 identificadas**: a EC 132 incluiu o imposto do
  art. 153, VIII na base dos incisos I e II do art. 159 (no corte, a base é
  só IR+IPI — nota no par do IPI-exportação); renumerou o parágrafo único do
  art. 158 para § 1º; e criou os arts. 159-A/159-B (FNDR) — nada disso existe
  no corte.
- **Texto consolidado de referência:** `ref/cf-arts-157-162-redacao-pre-ec132.md`.
- **Status:** 12 pares gerados em 14/08/2026 (blocos 21–23).

### 2.2-g Fronteiras da CF — art. 195 e ADCT ficam FORA (decisão de 20/08/2026)

Decisão do mantenedor: **o art. 195 (contribuições da seguridade social) e os
dispositivos tributários do ADCT não entram no acervo.** Não é adiamento — é
recorte.

Com isso a Constituição Federal está **fechada** no acervo, nos 112 pares das
Seções I a VI do Capítulo I do Título VI. O nome da pasta já antecipava esta
possibilidade: o D-LEG-4b recorta o 1º segmento pela parte que entra
(`Constituição Federal — Sistema Tributário Nacional`), justamente para que outra
parte da CF, se um dia entrasse, virasse outra pasta. Ela não virá.

Quem revisar o acervo procurando contribuições sociais não vai achar, e é isso
que este parágrafo existe para dizer — a ausência é escolha, não lacuna.

### 2.4 LC 123/2006 (Simples Nacional) — redação de 1º/01/2027

Lei nos arts. 1º a 41 e Anexos I a V e VII, 152 pares. Detalhe em `REGISTRO-lc123-redacao-2027.md`. Os
`REGISTRO-lc123-entrega1..9.md` descrevem a versão anterior, de 130 pares, e ficam como histórico.

- **Corte próprio** — redação em vigor em 1º/01/2027. Ficam fora as regras que só valem em 2033 (LC 214, arts. 518
  e 543).
- **Janeiro e fevereiro de 2027** — o DAS é calculado como em 2026 (Resolução CGSN 200/2026). Os pares que tratam de
  IBS e CBS trazem as duas regras, com a data de cada uma. Rever em março.
- **Fonte** — compilado do Planalto, com as alterações de 2027 aplicadas por código. Em 29/12/2026 a página só
  indicava "Vide". Ela abre inteira em navegador; o truncamento no art. 18, § 15-A, é do fetch.
- **Ref único** — `rs-lc-123-2006-texto-vigente.md`, no lugar dos refs por bloco.
- **Anexos I a V** — dez pares em lista, com link para a LC 214/2025.
- **Art. 37** — continua sem par próprio; está no par 144.

### 2.5 Lei 8.115/1985 (IPVA — RS)

Entrega única, 40 pares, arts. 1º a 20. Detalhe em `REGISTRO-ipva-entrega-unica.md`;
o que diverge das convenções gerais:

- **Os pares vieram do PDF da AL-RS; o ref, da SEFAZ.** Os 40 pares foram escritos
  sobre o PDF compilado do Gabinete de Consultoria Legislativa da **AL-RS**
  (`repLegisComp`), que chegou por upload manual porque a AL-RS bloqueia fetch por
  robots. Em 20/08/2026 o ref foi **refeito** a partir do
  `DocumentView.aspx?inpKey=109693` da SEFAZ — a mesma página que os `link` dos
  pares apontam —, e a troca corrigiu dois pontos: o **art. 1º**, que no PDF
  aparecia na redação original de 1985 sem a sigla, e o **art. 4º, § 7º**, que
  estava parafraseado. Os outros 110 dispositivos conferiam palavra a palavra.
  **O host só atende em `http`** — `https` não tem resposta, e é por isso que a
  família inteira dos links gaúchos é `http`.
- **Por que a troca de fonte do ref.** O PDF marca as redações superadas com
  tachado, que a camada de texto não preserva — a separação entre vigente e
  revogado foi feita a olho, pelas imagens das páginas. A página da SEFAZ serve só
  o vigente, com um `<div>` por dispositivo, o tipo na classe e a atribuição de
  alteração em campo próprio: extração determinística, sem leitura a fazer.
- **Regra a partir daqui (D-LEG-17):** para lei estadual do RS o ref sai da página
  da SEFAZ, e onde ela divergir de outra compilação, prevalece a SEFAZ — inclusive
  contra o texto que originou os pares. A troca de fonte e a correção do par são
  movimentos SEPARADOS (D-LEG-17a): o ref é trocado, a divergência fica anotada, e
  o par volta para revisão de conteúdo.
- **Art. 12: metade do artigo é inconstitucional.** O texto da SEFAZ traz uma
  anotação que o PDF não tinha — a parte final (os 50% ao DAER, com 70% em
  investimentos e 30% em custeio) foi **declarada inconstitucional** na
  Representação n.º 1.342-1/RS, STF, julgada em 17/12/1986 (DJ de 20/03/1987). O
  par sobre repartição da receita descreve essa parte como vigente e menciona só o
  veto mantido pela Assembleia. **Pendente de revisão de conteúdo.**
- **Sem corte de reforma**, como no ITCD: a EC 132/2023 mexeu no IPVA
  constitucional (veículos aquáticos e aéreos, alíquota por impacto ambiental) e
  nada disso foi internalizado na lei gaúcha. A sentinela avisa.
- **Trilha de 2 níveis** — a lei não tem títulos nem capítulos, então o 2º segmento
  é o artigo com o tema (`Art. 4.º — Isenções`).

### 2.6 Decreto 32.144/1985 (RIPVA — regulamento do IPVA)

Entrega única, 27 pares, arts. 1º a 21. Detalhe em `REGISTRO-ripva.md`; o que
diverge:

- **Fonte** — texto consolidado da SEFAZ-RS, atualizado até o Decreto 58.571 (DOE
  de 30/12/2025). Link dos pares:
  `http://www.legislacao.sefaz.rs.gov.br/Site/Document.aspx?inpKey=109694`.
- **Só o que o decreto ACRESCENTA à lei** — método do RITCD. Dispositivo que
  espelha a Lei 8.115 não vira par; vira remissão ao par da lei (fato gerador,
  rol de isenções, alíquotas nominais, base "valor médio de mercado"). A
  sentinela é dedicada a essa fronteira lei × regulamento.
- **Um par com validade de um ano** — o art. 14, I traz o calendário do exercício
  **2026** e é reescrito todo dezembro. O par avisa disso no corpo, mas ele
  precisa de revisão anual; é o primeiro dispositivo do acervo com essa natureza.
- **Ref gerado da própria SEFAZ em 20/08/2026**, fechando a pendência 3 da entrega:
  `rs-dec-32144-1985-texto-vigente.md`, extraído do `DocumentView.aspx?inpKey=109694`
  — a mesma página que os `link` dos pares apontam. Confirma as armadilhas do
  REGISTRO contra a fonte: o calendário de 2026 no art. 14, I (Alteração 133), o
  inciso II e o § 13 do art. 14 revogados, e o § 10 do art. 4º revogado em 09/25.

### 2.7 Lei Complementar 87/1996 (Lei Kandir — ICMS)

Lei inteira, 129 pares, arts. 1º a 36, em três entregas. Detalhe em
`REGISTRO-lc87-entrega{1,2,3}.md`; o que diverge das convenções gerais:

- **Fonte** — compilado do Planalto (`lcp87.htm`), lido em navegador em 28/12/2026. A
  página **não trunca**, ao contrário da `lcp123.htm`, e o tachado foi lido do próprio
  HTML: separar o vigente do superado não dependeu de leitura a olho.
- **Corte próprio**: última redação anterior à **LC 214/2025**. Com o
  corte da EC 132 ficaria de fora a LC 204/2023 (transferência entre filiais), que não é
  da reforma.
- **Uma exceção ao corte**: o art. 13, § 1º, III (LC 227/2026, Imposto Seletivo na base
  do ICMS) entrou com par próprio, porque muda o ICMS de hoje. O art. 31-A (redução das
  alíquotas de 2029 a 2032) fica só na sentinela.
- **Trilha de 2 níveis**, como no IPVA: a lei não tem títulos nem capítulos.
- **Uma nota fora do corte**: os três pares do art. 33 que citam 2033 (I, uso e consumo;
  II, energia; IV, comunicação) avisam que o ICMS é extinto naquele mesmo ano. O rótulo é
  próprio, `*Nota (reforma tributária):*`, e só esses três o usam.
- **Três pares com data para reconferir**: art. 3º, X (TUSD/TUST, ADI 7.195), art. 13,
  § 1º, III (Imposto Seletivo) e art. 32-A (adicionais sobre telecomunicações).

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
- **O que vale hoje antes da letra da lei** — as alíquotas de energia, combustíveis e
  comunicação seguem em 25% no texto. Os pares começam pelo limite da LC 194/2022 e pela
  alíquota fixa da LC 192/2022, porque o chat repete o primeiro número que encontra.

### 2.9 RICMS/RS (Decreto 37.699/1997)

559 pares: Livro I (arts. 1º a 62), Livro II (arts. 1º a 37, 44, 44-A e 60) e Livro III (arts. 1º a
53-F). Foram 561 em seis entregas; duas sentinelas saíram quando as listas que elas anunciavam
entraram. Fonte, corte e armadilhas vivem nos `REGISTRO-ricms-entrega1..6.md`; as decisões, a
conferência e o teste, no `Estudo-ricms-rag.md` (§§ 11 e 14). O que diverge das convenções gerais:

- **Uma pasta por Livro** — a numeração dos artigos recomeça em cada um dos cinco Livros.
- **Corte próprio** — redação que vale em 1º/01/2027 (texto até o Decreto 59.158).
- **Listas de benefícios** (arts. 9º, 23 e 32) — todo inciso não revogado está em algum par; os
  vencidos, num par só por artigo.
- **Listas de NCM, CEST e CFOP** — fora dos pares, só no ref.
- **A exceção que muda a resposta vai na abertura do par** — no teste, o chat ignorava a que ficava
  na última linha.
- **Vigência** — `scripts/tools/vigencia-ricms.py` compara dois downloads e aponta os pares a rever.
  Os downloads e os mapas ficam em `data/rs/ref/ricms/`: tudo o que está direto em `data/rs/ref/`,
  menos os `*-texto-vigente.md`, vai para o site.

### 2.10 Lei 5.172/1966 (Código Tributário Nacional)

Lei inteira, 164 pares, arts. 1º a 218, em uma entrega. Detalhe em `REGISTRO-ctn-entrega-unica.md`;
o teste, no `Estudo-ctn.md` (§6). O que diverge das convenções gerais:

- **Fonte** — compilado do Planalto (`l5172compilado.htm`), lido em navegador em 29/12/2026. A página
  **não tem âncora por artigo**: todos os pares usam o mesmo link.
- **Corte próprio** — redação vigente em 29/12/2026, com a **LC 236/2026**, que mudou multas, denúncia
  espontânea, prescrição e processo administrativo e não é da reforma. O corte da Kandir
  deixaria regra revogada no acervo.
- **Conflito com a Lei 6.537/1973** — 22 pares trazem nota sobre o RS. A tabela dos pares da 6.537
  afetados está no registro da entrega.
- **Trilha de 3 níveis**, com Livro, Título e Capítulo num só segmento, porque os capítulos recomeçam
  em cada título.

### 2.11 Calendário da reforma tributária (EC 132/2023)

15 pares: ADCT, arts. 124 a 135, com os trechos de transição da LC 214/2025 e da LC 227/2026. Detalhe em
`REGISTRO-calendario-reforma.md`. O que diverge das convenções gerais:

- **Pasta própria**, fora da Constituição, porque o corte dela é anterior à EC 132/2023.
- **Ref** — `rs-emc-132-2023-transicao-texto-vigente.md`, só com os trechos usados.
- **Início em 1º/03/2027** — vem de decisão do relator no STF, ainda sujeita ao Plenário.

### 2.3 Próximas (planejadas, ordem do geral ao específico)

- CF: **encerrada** — parte tributária completa (Seções I a VI, 112 pares), e as
  fronteiras decididas contra a inclusão (§2.2-g). Não há próxima entrega da CF.
- LC 123/2006: **encerrada** nos arts. 1º a 41 e Anexos, na redação de 2027 (§2.4).

## 3. Convenções do dataset

### 3.1 Estrutura de pastas

- Uma **subpasta por lei** dentro de `docs/legislacao/` (diretório sem acento).
- Nome da subpasta para leis numeradas (convenção D-LEG-4):
  `Lei {número, barra→hífen} — {nome}`. Ex.: a pasta da 6.537.
- Para a CF, que não segue o padrão "Lei nº", a subpasta é **descritiva**:
  `Constituição Federal — Sistema Tributário Nacional`
  (só a parte tributária entra no acervo; se um dia entrar outra parte da CF,
  vira outra pasta). *Registrado no TAREFA como **D-LEG-4b**.*

### 3.2 Frontmatter (vocabulário unificado)

- `titulo` = **a pergunta**, em linguagem natural de balcão.
- `trilha` = hierárquica, separador ` | `; **1º segmento = nome da subpasta**
  (invariante do doc_path, guardada por teste). Para a CF, os segmentos
  seguintes são Título/Capítulo/Seção do texto constitucional.
- `ementa` = **o dispositivo** ("Art. 155, § 2º, XII, g"). É o campo que o
  `chave_dispositivo` do índice usa para ordenar, e ele desce até o item da alínea:
  `(artigo, sufixo, parágrafo, sufixo do parágrafo, inciso, alínea, item)` —
  D-LEG-12a, estendido na #151 quando a LC 123 chegou. Seis regras que quem escreve
  a ementa precisa saber, porque governam a posição do par na aba:
  1. Chaveia pelo **1º de cada nível que estiver escrito**. Plural e faixa valem
     pelo primeiro: "Arts. 85 a 89" → art. 85; "§§ 5º a 9º" → § 5º;
     "§ 1º, IV; § 2º, IV e V" → § 1º, IV.
  2. **Ausência de subdispositivo, ou a palavra `caput`, vale o menor valor** —
     "Art. 155", "Art. 155, caput" e "Art. 155 (escopo do acervo)" empatam no topo
     do artigo. O empate entre elas é aceito de propósito.
  3. Os níveis são separados por **vírgula, nunca por espaço**. Em "Art. 138, II, e"
     o `e` é a **alínea**; em "Art. 155, III e § 6º" o mesmo `e` é **conjunção**. Só
     a pontuação os distingue — a vírgula certa é o que põe o par no lugar certo.
  4. **Sufixo de letra** conta em dois níveis. No artigo ("Art. 17-A"): 17 < 17-A <
     18. No parágrafo ("§ 5º-M"): o sufixo vem **depois** do número e **antes** do
     inciso, porque no texto legal os incisos do § 1º vêm antes do § 1º-A, que é
     parágrafo próprio. O `º` é opcional antes do hífen — de 10 em diante a lei
     escreve "§ 15-A", sem ordinal.
  5. **Item dentro da alínea** ("XIII, g.1") ordena dentro da letra dele:
     a < b < g.1 < g.2. Sem o ponto e o dígito, "g.1" não é lido como alínea nenhuma.
  6. Ementa que não comece por artigo reconhecível **não ganha chave** e vai para o
     fim do grupo da lei, sem posição inventada.
- `link` = fonte oficial do texto compilado (SEFAZ para lei estadual,
  Planalto para norma federal).

### 3.3 Corpo

- Apenas `## corpo` (sem `## resumo`) — pares P/R funcionam como as FAQs.
- Resposta autocontida, citando sempre o dispositivo e, quando relevante,
  a emenda que deu a redação ("redação da EC nº 87/2015").
- **Negrito** nos elementos decisórios da resposta (quem, quanto, condição).
- Listas com alíneas/incisos quando o dispositivo é enumerativo.

### 3.4 Notas além do texto legal

Permitidas com parcimônia, **sempre rotuladas** e curtas (1–2 linhas):

- `*Nota (jurisprudência):*` — só teses consolidadas (repercussão geral,
  precedente clássico). Ex.: Tema 825 no ITCMD-exterior; RE 134.509/RE 379.572
  no IPVA de embarcações e aeronaves.
- `*Nota (infraconstitucional):*` — a norma que concretiza o dispositivo
  (Resolução do Senado 9/1992, LC 24/1975, LC 87/1996, LC 192/2022).
- Remissões cruzadas a outros dispositivos são permitidas quando ajudam a
  resposta (aprovado na revisão do bloco 1 do art. 155).

### 3.5 Par sentinela

- 1 por lei/corte temporal; `ementa` = `Art. NNN (escopo do acervo)` — o rótulo
  entre parênteses não atrapalha o `chave_dispositivo`, que lê o artigo do começo,
  então a sentinela abre o grupo. **Sem exceção**: ementa fora da fórmula não ganha
  chave (regra 6 do §3.2), cai no fim do grupo e o derivador avisa a cada rodada.
- **O `NNN` é o PRIMEIRO artigo coberto pelo grupo, e ele envelhece.** Esta é a
  parte que o formato sozinho não garante, e que já falhou duas vezes: a sentinela
  da CF nasceu como `Art. 155` quando o grupo era só aquele artigo, e afundou para
  a posição **52 de 112** quando as entregas 2 a 6 trouxeram os arts. 145 a 154 por
  cima. A mesma coisa aconteceria com a LC 123, cuja âncora proposta era o art. 12
  do bloco piloto, depois de a 2ª entrega trazer os arts. 1º a 3º-B.

  **Toda entrega que estenda uma lei PARA TRÁS obriga a reconferir a âncora da
  sentinela dela.** É um campo, e a conferência é barata: a sentinela tem de ser a
  1ª linha do grupo no `<id>-legislacao-index.json`.

- Estado em 19/08/2026: as quatro sentinelas do acervo abrem seus grupos —
  CF (`Art. 145`), LC 123 (`Art. 1º`), Lei 8.821 (`Art. 1º`) e RITCD (`Art. 1º`).
  O Calendário da reforma, de 30/12/2026, tem a sua em `Art. 124`.
  A Lei 6.537 **não tem sentinela, e está certo**: é a única norma do acervo sem
  corte temporal a declarar. A ausência é decisão, não esquecimento.

### 3.6 Nomes de arquivo

- Nesta entrega, nomes **provisórios** com prefixo numérico de revisão
  (`01-…`, `02-…`) para leitura na ordem dos blocos.
- Nomes **canônicos** são aplicados na ingestão via `nome_faq_de`
  (pergunta ~60 chars + hash8), como na Fase 0 da 6.537 — os provisórios
  são descartáveis.

### 3.7 Texto integral de referência

- O texto consolidado da lei **não entra** em `docs/` (não é vetorizado):
  vai para `data/<id>/ref/` seguindo a família `<id>-*-texto-vigente.md`,
  que o `copy_ref` do `build-frontend-public.sh` sabe pular.
- **O prefixo `<id>-` é parte da família, não enfeite.** O padrão de exclusão é
  `"$id"-*-texto-vigente.md`; um arquivo sem o prefixo passa pelo filtro e é
  copiado para `public/` em todo deploy, sem erro nenhum. Aconteceu na integração
  do IPVA, onde o ref veio nomeado `lei-8115-1985-texto-vigente.md` — 22,7 KB que
  iriam junto em cada publicação. A conferência é uma linha: depois de rodar o
  `build-frontend-public.sh`, `ls public/<id>/ | grep texto-vigente` tem de vir
  vazio.
- Para consolidações reconstruídas (caso da CF pré-EC 132), o arquivo de
  referência anota **emenda a emenda** a origem de cada redação, para
  auditoria.

### 3.8 Embed

- Fórmula da coleção: `compose_legislacao_text_to_embed` — pergunta no slot
  do título + **dispositivo no slot da ementa** (é a diferença para a key
  das FAQs; sem dispositivo, a key coincide com a da FAQ — asserção em teste).

## 4. Inventário

**1.610 pares** na coleção `legislacao` do `rs`, em 12 normas e 14 pastas, porque o RICMS tem uma
por Livro.

Este é o **único total declarado** em todo o acervo de documentos, e a regra vem de
ter errado duas vezes: enquanto esta seção mantinha uma contagem por lei e os
`REGISTRO-lc123-*` mantinham outra, cada entrega deixava um dos dois desatualizado
— e quem lesse não tinha como saber qual. O detalhe por entrega (fonte, corte,
armadilhas, mapa dos pares) vive nos documentos apontados abaixo; aqui fica só o
agregado.

| Lei | Pasta em `docs/legislacao/` | Onde está o detalhe |
|---|---|---|
| Lei 6.537/1973 (RS) | `Lei 6.537-1973 — Processo Tributário Administrativo` | §2.1 deste documento |
| Constituição Federal (parte tributária) | `Constituição Federal — Sistema Tributário Nacional` | §§ 2.2 a 2.2-f deste documento |
| Lei 5.172/1966 (CTN) | `Lei 5172-1966 — Código Tributário Nacional (CTN)` | §2.10 deste documento e `REGISTRO-ctn-entrega-unica.md` |
| LC 123/2006 (Simples Nacional) | `Lei Complementar 123-2006 — Simples Nacional` | §2.4 deste documento e `REGISTRO-lc123-redacao-2027.md` (histórico: `REGISTRO-lc123-entrega1..9.md`) |
| EC 132/2023 (Calendário da reforma) | `Emenda Constitucional 132-2023 — Calendário da reforma tributária (2026 a 2033)` | §2.11 deste documento e `REGISTRO-calendario-reforma.md` |
| LC 87/1996 (Lei Kandir) | `Lei Complementar 87-1996 — Lei Kandir (ICMS)` | §2.7 deste documento e `REGISTRO-lc87-entrega1..3.md` |
| Lei 8.820/1989 (ICMS-RS) | `Lei 8820-1989 — ICMS-RS` | §2.8 deste documento e `REGISTRO-lei8820-entrega-unica.md` |
| RICMS/RS, Livro I (Decreto 37.699/1997) | `Decreto 37699-1997 — RICMS, Livro I (Obrigação principal)` | §2.9 deste documento e `REGISTRO-ricms-entrega{1,3,5,6}.md` |
| RICMS/RS, Livro II | `Decreto 37699-1997 — RICMS, Livro II (Obrigações acessórias)` | §2.9 deste documento e `REGISTRO-ricms-entrega4.md` |
| RICMS/RS, Livro III | `Decreto 37699-1997 — RICMS, Livro III (Substituição tributária)` | §2.9 deste documento e `REGISTRO-ricms-entrega2.md` |
| Decreto 32.144/1985 (RIPVA) | `Decreto 32144-1985 — Regulamento do IPVA` | §2.6 deste documento e `REGISTRO-ripva.md` |
| Lei 8.115/1985 (IPVA) | `Lei 8115-1985 — Imposto sobre a Propriedade de Veículos Automotores (IPVA)` | §2.5 deste documento e `REGISTRO-ipva-entrega-unica.md` |
| Lei 8.821/1989 (ITCD) | `Lei 8821-1989 — ITCD` | `REGISTRO-lei8821-entrega1..3.md` e `REGISTRO-itcd-lc227.md` |
| Decreto 33.156/1989 (RITCD) | `Decreto 33156-1989 — Regulamento do ITCD` | `REGISTRO-ritcd-entrega1..3.md` e `REGISTRO-itcd-lc227.md` |

**O total acima é derivado, não mantido à mão** — confira em um segundo, em vez de
confiar nele:

```bash
find data/rs/docs/legislacao -name '*.md' | wc -l
```

O `auli-collections rs indice legislacao` também imprime `N perguntas de legislação,
M leis` e lista as leis pelo nome — é a conferência que já roda em toda integração.

**Não há total por lei aqui de propósito.** Se precisar de um, derive:

```bash
for d in "data/rs/docs/legislacao"/*/; do printf '%4d  %s\n' "$(ls "$d"*.md | wc -l)" "$(basename "$d")"; done
```

## 5. Divisão em blocos do art. 155 (para rastreio da revisão)

1. Caput + I–III + sentinela — pares 01–05
2. § 1º (ITCMD) — pares 06–10
3. § 2º, I–VI — pares 11–18
4. § 2º, VII–VIII (DIFAL, EC 87) — pares 19–22
5. § 2º, IX–XI — pares 23–28
6. § 2º, XII (lei complementar) — pares 29–33
7. §§ 3º–5º (monofásico, EC 33) — pares 34–38
8. § 6º (IPVA) — pares 39–41

<!-- markdownlint-disable MD029 -->
<!-- A numeração dos blocos é CONTÍNUA entre as seções 5-b a 5-f de propósito: o bloco é a
     unidade de rastreio da revisão, e as seções 2.2-b a 2.2-f remetem a ele por número
     ("blocos 9–12", "13–16", "17–19", "20", "21–23"). O `--fix` do MD029 renumeraria cada
     seção a partir de 1 e quebraria essas remissões. Desligada daqui até o fim do arquivo. -->

## 5-b. Divisão em blocos dos arts. 150–152

9. Art. 150, caput, I–V e § 1º (princípios) — pares 42–50
10. Art. 150, VI e §§ 2º–4º (imunidades) — pares 51–57
11. Art. 150, §§ 5º–7º — pares 58–60
12. Arts. 151–152 — pares 61–64

## 5-c. Divisão em blocos dos arts. 145–149-A

13. Art. 145 (espécies, capacidade contributiva, taxas) — pares 65–68
14. Arts. 146, 146-A e 147 (lei complementar, concorrência, Territórios/DF) — pares 69–73
15. Arts. 148 e 149 (empréstimos compulsórios e contribuições) — pares 74–78
16. Art. 149-A (COSIP) — pares 79–80

## 5-d. Divisão em blocos dos arts. 153–154

17. Art. 153, caput e §§ 1º–2º (competências, extrafiscais, IR, IGF) — pares 81–84
18. Art. 153, §§ 3º–5º (IPI, ITR, ouro-IOF) — pares 85–90
19. Art. 154 (residual e extraordinários) — pares 91–92

## 5-e. Divisão em blocos do art. 156

20. Art. 156 (IPTU, ITBI, ISS) — pares 93–100

## 5-f. Divisão em blocos dos arts. 157–162

21. Arts. 157–158 (receitas pertencentes) — pares 101–105
22. Art. 159 (FPE/FPM, IPI-exportação, CIDE) — pares 106–108
23. Arts. 160–162 (vedação de retenção, LC, TCU, transparência) — pares 109–112
