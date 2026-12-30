# REGISTRO — LC 123/2006 na redação de 1º/01/2027

**Data:** 29/12/2026, revisto em 30/12/2026. **Antes:** 130 pares, na redação anterior à LC nº 214/2025. **Depois:** 152 pares: 74 alterados, 25 novos e 53 iguais. Três foram retirados.

**Entrada:** o mantenedor decidiu, em 29/12/2026, não esperar 1º/01/2027. Entra junto com o Calendário da reforma (`REGISTRO-calendario-reforma.md`), que trata das mesmas datas.

> **O pacote foi corrigido antes de entrar: 96 trocas em 57 dos 152 pares.** A maior causa é a **Resolução CGSN nº 200/2026**, publicada depois que ele foi escrito. O detalhe está na seção 9. As seções 1 a 8 já refletem as correções.

## 1. O novo corte

Em agosto, a LC 123 foi escrita na redação **anterior** à LC nº 214/2025. Essa redação deixa de valer em 1º/01/2027, e mais da metade dos 130 pares ficaria errada ou incompleta. O corte passa a ser a **redação em vigor em 1º/01/2027**.

| Entra | Fica fora |
|---|---|
| LC nº 214/2025, arts. 517, 519 e 520, revogações do art. 542 e Anexos XVIII a XXIII | LC nº 214/2025, arts. 518 e 543 (só valem em 2033) |
| LC nº 216/2025 (90 dias para regularizar débito) | Normas gerais do IBS e da CBS (LC nº 214/2025) |
| LC nº 227/2026, arts. 168, 169 e 181 | Regulamento do IBS |
| LC nº 238/2026 (MEI e remissão) | Textos anteriores a 2027, salvo menção curta |

**Consequência:** o acervo não responde mais sobre a regra antiga. Para fatos até 31/12/2026, o par 001 e o prompt avisam. Os pares antigos ficam no backup e no `antes.json`.

## 1-A. O adiamento para 1º/03/2027

O acordo (ADIs 8.053 e 8.071) mantém PIS, Cofins, IPI e IOF-Seguros até 28/02/2027 e leva para 1º/03/2027 a cobrança da CBS, das novas alíquotas do IBS e do Imposto Seletivo. A decisão é do relator, já vale e ainda vai ao Plenário, sem data. Fonte: comunicado conjunto da Receita Federal e do Comitê Gestor do IBS, de 23/12/2026, publicado também pela SEFAZ-RS. **Não li a decisão**: o portal do STF não abriu.

- **22 pares** citam a nova data: 001, 021, 024, 025, 037, 054, 055, 056, 057, 058, 061, 062, 063, 064, 065, 069, 072, 093, 095, 114, 122, 126. O 025 é novo e responde só a isso.
- **DAS de janeiro e fevereiro:** é calculado **como em 2026**. É o que diz a **Resolução CGSN nº 200, de 28/12/2026** (DOU de 29/12/2026, edição 244-B, p. 19). Ela suspende, de 1º/01 a 28/02/2027, as regras ligadas ao IBS e à CBS e mantém os Anexos, a apuração, a repartição, a janela de 12 meses e a indústria no Anexo II. No MEI, não há a parcela de R$ 1,00. Citam a resolução 27 pares: 001, 006, 021, 024, 025, 037, 053, 054, 055, 056, 057, 058, 059, 061, 062, 063, 064, 065, 068, 069, 078, 080, 081, 082, 088, 093, 095.
- **O que não é IBS nem CBS** (limite do MEI, opção em setembro, fim do regime de caixa, declaração mensal) ficou em 1º/01/2027. A Resolução nº 200 confirma o fim do regime de caixa, a opção feita em 2026 e o sublimite único.
- **Resolução CGSN nº 199/2026** (DOU 22/12): trouxe novas tabelas dos Anexos I (2029) e V. As alíquotas dos pares batem com o resumo que li em site especializado. A repartição por tributo do Anexo V eu não pude comparar.
- **LC nº 242/2026**, art. 2º: recursos de fomento cultural fora da receita bruta desde 1º/01/2027. Entrou no par 006.

## 2. Fonte e limites

- **A página do Planalto ainda não traz 2027 dentro do texto.** Ela só indica "Vide". Consolidei por código: compilado do Planalto, mais as alterações das três leis, menos as revogações. O resultado está em `ref/rs-lc-123-2006-texto-vigente.md`, com cada mudança marcada.
- **O link dos pares leva a uma página com o texto antigo** em vários artigos. O par 001 diz onde está a redação nova. Quando o Planalto atualizar a página, compare-a com o ref.
- **Resoluções do CGSN:** 15 pares as citam. Li as de 2026 em sites de legislação (LegisWeb, Normas Legais) e em análises de escritório, não no portal da Receita. A nº 200 foi lida no texto do Diário Oficial.

## 3. O que mudou nos 74 pares alterados

O `mudancas-lc123.csv` traz a lista completa, com dispositivo e pergunta, antes e depois.

| Tema | Pares | Mudança |
|---|---|---|
| IBS e CBS no lugar de PIS e Cofins | 021, 026, 060, 079, 080, 084, 092, 115, 120, 150, 152 | DAS com oito tributos; exportação, isenções, repasses, consultas e ações judiciais ajustados. O ISS retido usa a alíquota do mês da prestação, e o excesso do teto de 5% vai também para o IBS. |
| Sublimite único de R$ 3,6 milhões | 005, 007, 013, 015, 038, 039, 111, 133, 139, 140 | Arts. 19 e 20 revogados. O impedimento e o excesso agora incluem o IBS. |
| Fim das alíquotas máximas sobre o excesso | 016, 081, 082 | O excesso de limite e de sublimite passa a seguir a alíquota efetiva. |
| Opção, exclusão e débitos | 042, 044, 046, 047, 136, 138 | Opção em setembro; saída só para o ano seguinte; 90 dias para regularizar débito. |
| Cálculo do DAS | 053, 059, 067, 068, 069, 070, 076, 078, 088 | Janela de 12 meses recua um mês; fim do regime de caixa; indústria no Anexo I, em regra. |
| MEI | 089, 091, 093, 097, 098, 107, 110, 129 | Limite de R$ 110 mil em 2027 e de R$ 140 mil depois; dois empregados; valores do Anexo VII; documento fiscal em todas as vendas. |
| Declarações e multas | 125, 126, 130, 145, 146, 147 | Declaração mensal como confissão; fim da Defis; arts. 38 e 38-A reescritos; redução de 60% para ME e EPP. |
| Fiscalização, julgamento e cobrança | 141, 148, 149, 151 | Município também fiscaliza; recurso do IBS no CGIBS; omissão de receita sem origem. |
| Restituição e créditos | 116, 121 | Restituição de IBS e CBS condicionada; crédito de ICMS pelo mês da operação. |
| Definições e vedações | 001, 002, 004, 006, 009, 010, 020, 051, 112 | Receita bruta, sócio administrador de fato, filial no exterior, locação de imóveis próprios. |
| Notas atualizadas | 028, 040, 041 | Convênio ICMS 142/2018; retenção de 10% sobre lucros acima de R$ 50 mil no mês (Lei nº 15.270/2025). |
| Erros que não vinham da reforma | 045, 142, 143 | Ver abaixo. |

**Erros que não vinham da reforma:**

- **045** (art. 17): dizia que a Empresa Simples de Crédito era admitida no Simples. Ela é **vedada** (inciso I, LC nº 167/2019).
- **142** (art. 34): as presunções de omissão do ICMS gaúcho estão na **Lei nº 8.820/1989, art. 3º-A**, e não na Lei nº 6.537.
- **143** (art. 35): a multa de ofício em caso de fraude é de **100%**, e de 150% na reincidência (Lei nº 9.430/1996, art. 44). O par falava em 75% "dobrável".

**Retirados:** os antigos 092, 093 e 095. Tratavam dos arts. 19 e 20, revogados. O que resta da regra está nos pares 038, 039 e 111.

**Perguntas reescritas** (10): 015, 038, 039, 042, 081, 082, 111, 126, 140, 145. O nome do arquivo delas muda, e também o do 125, cujo link passou do art. 18 para o art. 25.

## 4. Os 25 pares novos

| Par | Dispositivo | Pergunta |
|---|---|---|
| 017 | Art. 3º, § 19 | MEI que também tem outro CNPJ ou trabalha como autônomo soma as receitas no limite? |
| 024 | Art. 13, IX e X | O que muda no Simples Nacional em 2027 com a reforma tributária? |
| 025 | Art. 13, IX e X (início em 1º/03/2027) | O IBS e a CBS do Simples Nacional começam em janeiro ou em março de 2027? Como fica o DAS de janeiro e fevereiro? |
| 037 | Art. 13, §§ 9º a 11 | Empresa do Simples Nacional pode pagar o IBS e a CBS fora do DAS, pelo regime regular? |
| 054 | Art. 18, caput (Anexo I) | Quais são as alíquotas do Anexo I do Simples Nacional (comércio e indústria em geral) em 2027? |
| 055 | Art. 18, caput (Anexo II) | Quais são as alíquotas do Anexo II do Simples Nacional (indústria com IPI) em 2027? |
| 056 | Art. 18, caput (Anexo III) | Quais são as alíquotas do Anexo III do Simples Nacional (serviços e locação de bens móveis) em 2027? |
| 057 | Art. 18, caput (Anexo IV) | Quais são as alíquotas do Anexo IV do Simples Nacional (construção, vigilância, limpeza e advocacia) em 2027? |
| 058 | Art. 18, caput (Anexo V) | Quais são as alíquotas do Anexo V do Simples Nacional (serviços intelectuais) em 2027? |
| 061 | Art. 18, § 1º-B (Anexo I) | Quanto do DAS do comércio (Anexo I) é ICMS, IBS e CBS em 2027? |
| 062 | Art. 18, § 1º-B (Anexo II) | Quanto do DAS da indústria (Anexo II) é ICMS, IBS e CBS em 2027? |
| 063 | Art. 18, § 1º-B (Anexo III) | Quanto do DAS dos serviços do Anexo III é ISS, IBS e CBS em 2027? |
| 064 | Art. 18, § 1º-B (Anexo IV) | Quanto do DAS dos serviços do Anexo IV é ISS, IBS e CBS em 2027? |
| 065 | Art. 18, § 1º-B (Anexo V) | Quanto do DAS dos serviços do Anexo V é ISS, IBS e CBS em 2027? |
| 066 | Art. 18, § 1º-B (Anexo I, de 2029 a 2033) | Como a parcela do ICMS no DAS diminui de 2029 a 2033? |
| 072 | Art. 18, § 4º, VIII e IX | Qual Anexo vale para a receita que paga IBS e CBS, mas não paga ICMS nem ISS? |
| 090 | Art. 18-A, § 1º | Qual é o limite de faturamento do MEI em 2027 e em 2028? |
| 094 | Art. 18-A, § 3º, V, a (remissão da LC 238/2026) | As dívidas do MEI foram perdoadas pela LC 238/2026? |
| 095 | Art. 18-A, § 3º, V, d e e (Anexo VII) | Quanto o MEI paga de ICMS, ISS, IBS e CBS por mês, de 2027 a 2033? |
| 099 | Art. 18-A, § 7º, III e IV (transição de 2026 para 2027) | Passei do limite do MEI em 2026: continuo como MEI em 2027? |
| 114 | Art. 21, § 3º-A | O IBS e a CBS da empresa do Simples podem ser recolhidos na hora do pagamento (split payment)? |
| 122 | Art. 23, § 1º-A | Quem compra de empresa do Simples Nacional tem direito a crédito de IBS e CBS? |
| 127 | Art. 25, §§ 6º a 9º | O que é a declaração assistida do Simples Nacional, e o que acontece se a empresa não responder? |
| 128 | Art. 25-B | Que declaração anual o MEI deve apresentar? |
| 131 | Art. 26, § 6º, II | O MEI precisa emitir nota fiscal para pessoa física em 2027? |

## 5. Decisões

- **D-LC123-27-1 — Um só corte, e não dois.** Manter as duas redações dobraria os pares e deixaria a busca trazer a regra velha ao lado da nova.
- **D-LC123-27-2 — Anexos I a V em lista, um par por tabela.** São dez pares: cinco de alíquotas e cinco de repartição. O prompt proíbe tabela, e cada pergunta costuma ser sobre um Anexo. Números extraídos por código. Cada repartição soma 100%.
- **D-LC123-27-3 — Só a tabela de 2027 e 2028.** Os Anexos mudam todo ano a partir de 2029. Para esse período há dois pares de visão geral: ICMS no Anexo I e valores do MEI.
- **D-LC123-27-4 — Link dos Anexos na LC nº 214/2025**, onde eles estão. O par da remissão aponta para a LC nº 238/2026.
- **D-LC123-27-5 — Transição do MEI e remissão entram**, embora sejam temporárias. São perguntas prováveis em janeiro.
- **D-LC123-27-6 — Prompt:** a LC 123 sai da frase "redação anterior à LC nº 214/2025". As demais normas ficam como estão.

**Em aberto:** os pares 040 e 041 dizem que a Receita Federal exige a retenção de 10% sobre lucros acima de R$ 50 mil por mês também no Simples, e que há decisões contrárias. O texto da Lei nº 15.270/2025 foi conferido. A posição da Receita e as decisões vêm de análises de escritórios, até novembro de 2026. O par 040 traz a regra na abertura, porque o chat ignorava a nota do fim.

## 6. Verificações

- 152/152 lidos pelo `parse_doc` real e idênticos no round-trip. Nomes sem colisão. A sentinela abre o grupo.
- Cada artigo, parágrafo, inciso e alínea citado existe no texto consolidado. Nenhum está revogado, salvo onde o par diz isso.
- Valores, percentuais e prazos conferidos por código contra os artigos citados. Os exemplos numéricos foram recalculados.
- Os 53 pares sem mudança foram relidos. Os dois que citam artigo alterado (071 e 102) continuam certos.
- Ref: todo o texto não tachado do Planalto está lá, salvo o que foi substituído ou revogado.
- Troca ensaiada em cópia, partindo de cada uma das duas versões: simulação, troca com backup, segunda execução e par editado. Prompt ensaiado nas duas situações e com os ajustes do RICMS, do CTN, do ITCD e do calendário.

**Simulação lexical do pacote original** com 32 perguntas (TF-IDF, sem o BGE-M3). Reescrevi seis títulos depois da primeira rodada, e as mesmas perguntas serviram ao ajuste e à medida. Parte delas é sobre assunto que não existia no acervo, e por isso o "antes" é baixo. O teste que vale é o do BGE-M3, na seção 9.

| Coleção | Três primeiros, antes | Depois | Dez primeiros, antes | Depois |
|---|---|---|---|---|
| servidor hoje (842) | 15 | 26 | 18 | 31 |
| com RICMS, CTN e 6.537 corrigida | 15 | 23 | 16 | 31 |

## 7. Integração

Os scripts do pacote não são usados: eles carregariam os pares sem as correções. A carga é uma só, com o calendário e dois ajustes da Lei nº 6.537, por um script que confere, copia, vetoriza e desfaz sozinho se algo falhar. A mudança do prompt vai no mesmo PR deste registro.

| Conferência | Valor |
|---|---|
| Coleção | de 1.569 para **1.606** pares: 67 trocados, 52 entram, 15 saem |
| `a vetorizar` | **119** |
| Ref | `rs-lc-123-2006-texto-vigente.md` no lugar dos nove refs por bloco |

**Ordem:** prompt no `main`, carga, reinício do servidor e publicação do site. O servidor não pode ser reiniciado entre a cópia dos pares e o fim da vetorização.

## 8. Quando rever

- O Planalto publicar o texto de 2027 na página da LC 123.
- **Já em janeiro:** o julgamento do Plenário do STF. Os pares da seção 1-A mudam com ele.
- **Março de 2027:** retirar as frases sobre janeiro e fevereiro, com as tabelas de 2026 dos pares 061 a 065.
- Nova resolução do CGSN sobre prazos, MEI ou nota fiscal.
- **Janeiro de 2028:** limite do MEI de R$ 140 mil (pares 089, 098, 110 e os novos sobre o limite).
- **Fim de 2028:** repartição dos Anexos e valores do MEI de 2029.
- As leis orçamentárias de 2027 a 2029: o aumento do limite do MEI depende delas (LC nº 238/2026, art. 3º).

## 9. Conferência e correções de 30/12/2026

Dos 99 pares novos ou alterados, 87 foram relidos contra a lei consolidada e as resoluções do CGSN. Os outros 12 são os de tabela (054 a 058, 061 a 066 e 095), conferidos por código contra os Anexos.

### O que foi corrigido

- **Janeiro e fevereiro de 2027.** Cerca de vinte pares diziam que faltava ato do CGSN. A Resolução nº 200 resolveu o ponto, e eles agora trazem a regra. Os pares 061 a 065 trazem também a repartição de 2026.
- **051:** a administração de imóveis de terceiros depende do fator r: Anexo III ou V.
- **080:** o ISS devido a outro Município continua no DAS.
- **094:** a remissão alcança só a contribuição do próprio MEI, e não a dos empregados.
- **128 e 145:** não há multa própria por erro na declaração do MEI. A de 2% é por atraso ou falta.
- **138:** a exclusão por débito vale a partir do ano seguinte.
- **140:** a CPP entra no DAS, menos no Anexo IV.
- **150 e 151:** exceções do IBS na consulta e na cobrança judicial.
- **130:** a data da regra anterior.
- **040, 041, 099, 122 e 127:** detalhes de alcance e de prazo.

### O teste

Numa cópia da coleção, com o BGE-M3 e o chat reais.

| Perguntas | 1º lugar, antes | Depois | Dez primeiros, antes | Depois |
|---|---|---|---|---|
| LC 123 (32) | 11 | 23 | 18 | 31 |
| Calendário (16) | 1 | 14 | 1 | 15 |
| RICMS (255) | 177 | 174 | 245 | 245 |
| CTN (50) | 46 | 46 | 50 | 50 |
| Lei 6.537 (25) | 18 | 18 | 23 | 23 |

- As três do RICMS que perderam o 1º lugar continuam entre as dez primeiras.
- **No chat**, 24 perguntas novas, duas vezes cada, e 13 antigas. As antigas não pioraram, e a do sublimite no RS passou a ter resposta.
- **O teste mudou textos.** O chat errava quando a regra que decide vinha no meio ou no fim do par. Por isso mudou a abertura dos pares 021, 040, 099, 145 e 151, o R$ 1,00 do par 093 e o ICMS e o ISS dos pares 061 a 065.

### O que ficou em dúvida

- **081 e 082:** a Resolução nº 200 não diz se a alíquota máxima sobre o excesso vale em janeiro e fevereiro. Os pares avisam.
- **051:** a Resolução nº 190/2026 mantém o salão de festas no Anexo III, embora a lei agora vede a locação de imóvel próprio. O par manda confirmar com a Receita Federal.
- **069:** o alcance da regra da indústria na Zona Franca de Manaus.
- **090 e 098:** a passagem do limite do MEI de 2027 para 2028.
