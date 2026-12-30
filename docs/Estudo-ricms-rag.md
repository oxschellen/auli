# Estudo: o RICMS/RS na coleção `legislacao`

Versão 5, de 29/12/2026: as seis entregas estão conferidas, testadas (§14) e no ar, com três correções feitas depois da entrada (§15). Contra o `main` em `f97387b` (#328) e o texto enviado pelo mantenedor (`ricms-rs.txt`).

**Natureza:** plano aprovado, com o andamento (§13) e **todas as decisões** (§11). O detalhe de cada entrega está no `REGISTRO-ricms-entrega{N}.md`.

**Norma:** Decreto 37.699/1997, consolidado até o Decreto 59.158 (DOE 28/12/2026). Link oficial com `inpKey=109362`.

## 1. O que ficou pronto

1. **561 pares em seis entregas**, no formato das normas anteriores. A coleção vai de **842 para 1.401** (saem duas sentinelas que perderam o sentido).
2. **Três pastas**, uma por Livro, porque a numeração dos artigos recomeça em cada um.
3. **Listas de NCM, CEST e CFOP** ficam no arquivo de referência. O par diz qual Apêndice consultar.
4. **O prompt** entra junto com os pares. O teto por norma ficou de fora, porque o teste não o pediu (§14).
5. **Conferência contra o decreto e teste** com o BGE-M3, o chat e a aba (§14). Falta a revisão de um analista.

**Ordem:** a Lei 8.820 entrou antes, em 29/12/2026. As seis entregas entram de uma vez: a E1 sozinha piora respostas que hoje saem certas (§14).

## 2. O tamanho do problema

| | Caracteres |
|---|---|
| Arquivo bruto | 4,47 milhões |
| Texto dos cinco Livros, sem as anotações de alteração | 1,88 milhão |
| Apêndices | 0,72 milhão |
| Lei 8.820, para comparar | 0,23 milhão (204 pares) |

Três artigos do Livro I concentram 39% do texto dos Livros:

| Artigo | Conteúdo | Incisos não revogados | Com prazo vencido | Caracteres |
|---|---|---|---|---|
| 32 | crédito presumido | 181 | 28 | 399 mil |
| 9º | isenções | 232 | 42 | 235 mil |
| 23 | base de cálculo reduzida | 83 | 19 | 108 mil |

Outros cinco incisos terminam em 31/12/2026: um no art. 9º, três no art. 23 e um no art. 32. As versões anteriores contavam 29 e depois 90 vencidos, porque a leitura automática errava parte das datas.

Na densidade da 8.820, os Livros inteiros dariam cerca de 1.600 pares. A coleção toda, antes da 8.820, tinha 638.

## 3. O que as pessoas citam

Contei, por leitura automática, os documentos públicos do RS que citam livro e artigo do RICMS: 388 FAQs (11 repetidas no índice), 324 consultas e 582 acórdãos, 1.294 ao todo. A leitura é aproximada: das consultas e dos acórdãos só vi assunto e resumo.

- **Só 196 dos 608 artigos com texto aparecem** em algum documento.
- Nas FAQs, a fonte mais próxima do atendimento, os mais citados são: Livro I, art. 32 (75 documentos); Livro III, art. 23 (37); Livro II, art. 26 (28); Livro III, art. 1º-K (23).
- No art. 32, um único inciso domina: o CXCIII, dos importadores.
- Dos 496 incisos não revogados dos arts. 9º, 23 e 32, 109 são citados.

**O vazio de hoje é real.** Perguntei ao servidor quais mercadorias da cesta básica têm base reduzida. Vieram dez pares da Lei Kandir e da LC 123, e nenhum responde. Os pares da 8.820 também não fecham a questão: remetem à lista "em vigor no RICMS/RS".

## 4. Tratamento por tipo de conteúdo

| Conteúdo | Tratamento |
|---|---|
| **Texto corrido** | Pares por assunto, só com o que o decreto acrescenta à 8.820. O que repete a lei vira remissão. A repetição literal vai de 1% a 40%, conforme o bloco. |
| **Listas de benefícios** (arts. 9º, 23 e 32) | Todo inciso vivo em algum par, em molde fixo: quem, qual operação, quanto, condições, validade. Os maiores são divididos; os do mesmo produto, reunidos. Mais alguns pares de panorama. |
| **Listas curtas dos Apêndices** (alíquotas, cestas básicas, prazos) | Dentro dos pares. |
| **Listas longas** (CFOP, NCM, CEST, máquinas, fármacos) | Só no arquivo de referência. O par diz qual Apêndice consultar e dá o link. |
| **Revogados e benefícios com prazo vencido** | Sem par próprio. Um par por artigo lista os vencidos, para o chat poder dizer que acabaram. São 89 nos três artigos, mais cinco que terminam em 31/12/2026. |
| **Anexos** (modelos de formulário) | Fora. |

**Por que cobrir todos os incisos de uma lista, e não só os citados:** a pergunta típica é "existe benefício para o produto X?". Com a lista pela metade, o chat responderia "não" sem saber. Até a lista entrar, um par avisa que ela não está no acervo e manda ao link.

**Por que os códigos ficam fora:** a busca vetorial é fraca para número exato, e dois NCMs vizinhos são quase iguais para ela. Uma consulta exata por NCM, CEST ou CFOP seria outra ferramenta, com estudo próprio.

**Alternativa descartada:** cortar o decreto automaticamente em trechos. Seria mais rápido e completo. Mas o texto legal não usa as palavras de quem pergunta, e o prompt da coleção espera explicação, não transcrição.

## 5. Numeração repetida entre os Livros

Existe art. 32 nos Livros I, II, III e V. A ordenação lê só o artigo na `ementa`, e o chat cita o que estiver na trilha. Com pastas separadas, os dois problemas somem sem mudar código:

- `Decreto 37699-1997 — RICMS, Livro I (Obrigação principal)`
- `Decreto 37699-1997 — RICMS, Livro II (Obrigações acessórias)`
- `Decreto 37699-1997 — RICMS, Livro III (Substituição tributária)`

A `ementa` continua começando por "Art.", porque sem isso o par perde a chave de ordenação. A **resposta** sempre diz o Livro: "RICMS, Livro I, art. 23, II". Cada pasta tem seu par sentinela, com o que está e o que não está coberto.

## 6. As entregas

| | Conteúdo | Pares | FAQs | Consultas | Acórdãos | Alcance acumulado |
|---|---|---|---|---|---|---|
| **E1** | Livro I, arts. 16–29: base de cálculo, base reduzida, alíquotas; Apêndices I, IV e V | 114 | 44 | 117 | 150 | 24% |
| **E2** | Livro III, arts. 1º–53-F: diferimento e regras gerais da ST; pneus (Livro V, art. 61) | 82 | 110 | 69 | 151 | 47% |
| **E3** | Livro I, arts. 1º–8º, 11–15, 30, 31 e 33–62: fato gerador, crédito, apuração, pagamento | 76 | 84 | 115 | 135 | 66% |
| **E4** | Livro II, arts. 1º–37, 44, 44-A e 60: inscrição, NF-e, NFC-e, nota do produtor | 44 | 69 | 43 | 31 | 73% |
| **E5** | Livro I, art. 32: crédito presumido | 123 | 75 | 39 | 112 | 88% |
| **E6** | Livro I, arts. 9º e 10: isenções | 122 | 15 | 23 | 23 | 90% |
| **Total** | | **561** | | | | |

- **FAQs, Consultas e Acórdãos** contam os documentos que citam algum artigo da entrega.
- **Alcance** é a parte dos 1.294 documentos que cita ao menos um artigo já entregue. Contando só os que têm **todos** os artigos citados cobertos, o final é 84%.

**Por que 561, e não 900.** A estimativa supunha um par por inciso nas listas e a densidade da 8.820 no texto corrido. Ao escrever, três coisas reduziram a conta: o que o decreto repete da lei virou remissão; incisos do mesmo produto foram reunidos; dispositivos de procedimento interno ficaram fora, com aviso na sentinela. **A cobertura não caiu:** todos os incisos não revogados dos arts. 9º, 23 e 32 estão em algum par.

**Fica de fora:** Livro II a partir do art. 38 (CT-e, livros fiscais, EFD e GIA), Livro III arts. 54 a 252 (regras por mercadoria), Livro IV e Livro V, salvo quando citados. As sentinelas dizem isso ao chat.

## 7. O risco principal: a disputa pelas dez vagas

A busca devolve dez pares. Com a 8.820 e as seis entregas, a coleção vai a 1.401, com dois problemas diferentes:

- **Lei contra regulamento:** Kandir, 8.820 e RICMS tratam do mesmo tema.
- **Irmãos na mesma lista:** os créditos presumidos se parecem, e as isenções também. É o caso que levou os Serviços e as FAQs a menos resultados (D-SF-3): o chat fundia regras que se excluem.

**O que foi feito na escrita:** o produto e o beneficiário vão na pergunta; o decreto não repete a lei; as perguntas do RICMS têm palavras diferentes das perguntas da 8.820 e da Kandir.

**O que a simulação lexical mostra** (TF-IDF, coleção inteira, 239 perguntas de teste):

| Medida | Resultado |
|---|---|
| Par certo entre os três primeiros | 198 (83%) |
| Par certo entre os dez | 218 (91%) |
| Par que é o 1º para o próprio título | 1.388 de 1.401 |
| Perguntas em que uma norma só toma 7 vagas ou mais | 85 |

É um piso, não uma previsão: a simulação só casa palavras. O BGE-M3 casa sentido e deve ir melhor nas perguntas em que as palavras não coincidem.

**O teto por norma não mudou o acerto** (198 e 217). Por isso ele ficou como patch opcional, fora do repositório.

### Teste depois de cada entrega

| Teste | Como | Passa se |
|---|---|---|
| **Não piorou** | cada par já existente, perguntado pelo próprio título, antes e depois | no máximo 5% perdem o 1º lugar |
| **Pergunta de contribuinte** | o CSV de cada entrega | 85% com o par certo entre os três primeiros |
| **Pergunta de FAQ** | as marcadas como `faq` no CSV | referência, sem meta |
| **Composição** | de quais normas vêm os dez resultados | sem meta; serve para decidir o teto |

Os limites de 5% e 85% são propostas minhas.

## 8. Validade e manutenção

O RICMS muda muito mais que as normas já integradas: **78 decretos em 2026**, entre 75 e 102 por ano desde 2021. Dos cerca de 695 artigos e incisos das seis entregas, uns 160 foram mexidos em 2026, metade deles no art. 9º, em boa parte por prorrogação de prazo.

**Data de corte.** O arquivo já traz a redação que vale em **1º/01/2027**: 226 trechos começam nesse dia. É o corte adotado. Vinte trechos começam depois, até julho, e o par deles diz a data.

**Prompt.** `config/prompts/rs-legislacao.txt` diz que os decretos do Estado estão "sem as mudanças da reforma". Para o RICMS isso não é exato: o Livro V, art. 62, já adapta os benefícios que dependiam de PIS/COFINS e IPI, e a isenção do Livro I, art. 9º, CCXLVII, já menciona CBS e IBS. O `01-prompt-ricms.patch` corrige essa linha.

**Rotina de atualização:**

1. O `mapa-nomes.csv` ganha a coluna `alteracao`, com o número da última alteração do dispositivo. O texto oficial traz esse número em cada anotação; hoje o maior é 6989.
2. Você baixa o texto de novo, e um script lista os dispositivos com número maior que o registrado.
3. Só esses pares são revistos, e o `build-packs.sh rs legislacao` revetoriza só o que mudou.

O script (`vigencia-ricms.py`) vai junto com a E1. Sugiro rodar uma vez por mês, e sempre na virada do ano. Os benefícios (E5 e E6) são a parte que mais envelhece. **Se a rotina não for viável, é melhor integrar só até a E4.**

## 9. Duas amostras

As duas passaram pelo leitor de `.md` e pela chave de ordenação do próprio Auli.

**Lista de benefícios (E1):**

```markdown
---
titulo: Quais produtos da cesta básica têm base reduzida e pagam 7% de ICMS no RS?
trilha: Decreto 37699-1997 — RICMS, Livro I (Obrigação principal) | Título V, Capítulo II — Da base de cálculo reduzida | Art. 23 — Base reduzida: cesta básica de alimentos
ementa: Art. 23, II, e Apêndice IV
link: http://www.legislacao.sefaz.rs.gov.br/Site/Document.aspx?inpKey=109362
---

## corpo
Os produtos da **cesta básica de alimentos do RS** têm a base reduzida nas **saídas internas**, para uma carga de **7%** (RICMS, Livro I, art. 23, II, e Apêndice IV). São eles:

- **grãos, farinhas e massas:** arroz beneficiado; feijão, exceto soja; farinhas de trigo, arroz, mandioca e milho; massas da subposição 1902.1, exceto refrigeradas; pão; misturas para pães (1901.20.00);
- **carnes, peixes e ovos:** produtos do abate de frangos, suínos (exceto javalis), bovinos, ovinos e bufalinos; banha suína; peixe não enlatado nem cozido, exceto adoque, bacalhau, merluza, pirarucu e salmão; ovos frescos;
- **leite e gorduras:** leite fluido; margarina e cremes vegetais; óleos vegetais refinados, exceto de oliva;
- **hortifrúti:** batata; cebola; hortaliças, verduras e frutas frescas, exceto amêndoas, avelãs, castanhas e nozes;
- **outros:** açúcar; café torrado e moído, exceto em cápsulas; conservas de frutas frescas, exceto daquelas quatro; sal.

**Não vale para:**

- açúcar vendido a estabelecimento **industrial**, a partir de 1º/01/2027 (nota 04, "b");
- óleos vegetais refinados de quem firmou Termo de Acordo para o crédito presumido do art. 32, CCII (nota 02, "c"), salvo a parcela do ICMS-ST (nota 03).

O benefício depende do cumprimento das obrigações acessórias (nota 02, "b") e não exclui outros (nota 02, "a").
```

**Texto corrido (E2):**

```markdown
---
titulo: Que operações não podem ter o diferimento parcial do art. 1º-K no RS?
trilha: Decreto 37699-1997 — RICMS, Livro III (Substituição tributária) | Título I — Do diferimento parcial | Art. 1º-K — Diferimento parcial geral
ementa: Art. 1º-K, parágrafo único
link: http://www.legislacao.sefaz.rs.gov.br/Site/Document.aspx?inpKey=109362
---

## corpo
As saídas (RICMS, Livro III, art. 1º-K, parágrafo único):

- com **base de cálculo reduzida** pelo Livro I, art. 23 (I);
- para estabelecimento inscrito como **produtor** (II);
- de **aços** listados, como bobinas, chapas, tiras e tubos sem costura (III);
- de **energia elétrica** (IV);
- promovidas por optante pelo **Simples Nacional** (V);
- de certos **circuitos impressos** montados com peças importadas com diferimento (VI).

**A partir de 1º/07/2027**, também ficam fora as mercadorias com alíquota de **25%** do Livro I, art. 27, I (VII).

A venda para **uso, consumo ou ativo** do comprador também não entra, porque a regra exige destino a industrialização ou comercialização.
```

## 10. O que cada entrega contém

O mesmo pacote da 8.820:

- os pares, com nomes provisórios, e o `mapa-nomes.csv`;
- o registro da entrega e as perguntas de teste com o par esperado;
- na E1, também `data/rs/ref/rs-decreto-37699-1997-texto-vigente.md`, com o texto completo e os Apêndices, sem vetorizar, e o script da §8.

**Conferências antes do envio:** todo dispositivo citado existe e não está revogado; todo percentual, valor e data do par está no texto do dispositivo; nomes sem colisão; ordem correta.

## 11. Decisões

### Aprovadas por você em 29/12/2026

| | Tema | Decisão |
|---|---|---|
| **1** | Pastas | uma por Livro |
| **2** | Alcance | E1 a E6; o resto só sob demanda |
| **3** | Listas de NCM, CEST e CFOP | fora dos pares, no arquivo de referência |
| **4** | Data de corte | redação de 1º/01/2027 |
| **5** | Ordem | a E1 podia ser escrita já; as outras esperariam o teste |

### Tomadas por mim depois do "faça o trabalho completo"

| | Tema | Decisão | Por quê |
|---|---|---|---|
| **6** | Ordem | as seis foram **escritas** sem esperar teste; a **integração** continua em ordem, com parada em qualquer uma | você pediu o trabalho completo; cada pacote confere a contagem antes de copiar |
| **7** | Repositório | **nada foi enviado**: nem commit, nem branch, nem PR | integração e publicação são suas |
| **8** | Código e prompt | em dois patches separados, testados numa cópia | o prompt é necessário; o teto, só se o teste pedir |
| **9** | Teto por norma | 30 buscados, 10 devolvidos, 6 por norma, e a vaga que sobra volta para os melhores | sem a devolução, pergunta de uma norma só perderia contexto |
| **10** | Agrupamento | incisos do mesmo produto ou da mesma pergunta num par só | menos irmãos quase iguais disputando vaga |
| **11** | Benefício vencido | um par por artigo diz quais acabaram | o chat precisa saber dizer "acabou" |
| **12** | Sentinelas | uma por Livro; a do Livro I é atualizada em cada entrega; as duas de lista (arts. 9º e 32) saem quando a lista entra | o aviso não pode sobreviver ao que ele anuncia |
| **13** | Lei ou regulamento | o par do RICMS só traz o que o decreto acrescenta | evita dois pares com a mesma resposta |
| **14** | Tema na trilha | arts. 9º, 23 e 32 levam o tema no 3º nível ("Crédito presumido: leite e derivados") | separa os irmãos na busca e no índice |
| **15** | Contas | sempre marcadas como "Exemplo ilustrativo" | o número não está no decreto |
| **16** | Dúvida de vigência | o par diz a dúvida ou o dispositivo fica fora, nunca um palpite | ver a lista abaixo |

### Para você decidir

| | Ponto | Onde |
|---|---|---|
| **a** | **PROCENS** (art. 32, LXXIII) e **telefonia de *call center*** (art. 24, V): o texto diz "reinstituído até 31/12/2018" e não esclarece se continua. O primeiro tem par com aviso; o segundo ficou sem par. | consulta interna |
| **b** | **Combustíveis monofásicos** (art. 62): o texto oficial já mostra a redação de 1º/03/2027 e não a que vale até 28/02/2027. | consulta interna |
| **c** | **Diesel da pesca** (art. 9º, LXXXVIII): o par diz que a isenção não alcança o combustível monofásico. | consulta interna |
| **d** | **FAQs com prazo antigo:** frete dentro do RS e carro de pessoa com deficiência (até 30/04/2026) e bombeiros voluntários (até 31/12/2026). O texto atual vai a 31/12/2028 e 31/12/2027. O chat pode receber os dois. | avisar quem cuida das FAQs |
| **e** | **Rotina mensal de vigência** (§8). Sem ela, melhor integrar só até a E4. | sua agenda |
| **f** | **Teto por norma:** aplicar ou não. | o teste não o pediu (§14) |

### Datas próximas

- **31/01/2027:** nota fiscal do crédito do estoque de **pneus**, que saíram da ST, e prazo de adesão ao **ROT ST**.
- **28/02/2027:** fim do crédito presumido do **arroz** (art. 32, CCXXX).
- **1º/03/2027:** nova redação do art. 62.
- **1º/07/2027:** mudanças no diferimento parcial (Livro III, art. 1º-K, parágrafo único, VII) e nas embalagens de vidro (Livro I, art. 53, VII).

## 12. O que não medi

Lista de antes do teste. A busca, o chat e a aba foram medidos depois (§14).

- **A busca real.** O BGE-M3 não está acessível no meu ambiente. Tudo o que digo sobre busca vem da simulação lexical.
- **A resposta do chat** com o prompt novo.
- **A tela.** A aba Legislação com 1.401 pares e 12 normas não foi aberta.
- **O conteúdo, por quem atende.** Cada par foi conferido contra o texto do decreto, por programa e por leitura. Isso não substitui a revisão de um analista. Os estudos de cada entrega, que ficaram no pacote, sugerem por onde começar.

## 13. Andamento

| | Escrita | Conferida | Ensaio da cópia | Vetorizada | Testada | Revisada por você |
|---|---|---|---|---|---|---|
| Lei 8.820 | sim | sim | sim | sim | sim | — |
| E1 a E6 | sim | sim | sim | sim | sim | — |
| Prompt | sim | sim | sim | não precisa | sim | — |

**O `integra-tudo.py` do pacote copia os textos de antes da conferência.** O que entra na coleção é o conjunto corrigido (§14), por um carregador de uso único, fora do repositório.

## 14. Conferência e teste antes de entrar

Feitos em 29/12/2026, numa cópia da coleção, com o embedder e o modelo de chat de produção.

### Conferência contra o decreto

Os 561 pares foram lidos contra o texto do decreto, e os percentuais, valores e datas, por programa. **103 correções em 100 pares**, um deles da Lei 8.820:

| Origem | Correções | Exemplo |
|---|---|---|
| Teste da E1 | 5 | carro usado: faltava a alíquota de 17%, e o chat calculava com os 12% do carro novo |
| Conferência das seis entregas | 93 | 14 informavam errado, 52 omitiam uma condição que muda a resposta, 27 eram detalhe ou citação |
| Teste no chat | 5 | a regra que o chat ignorava foi para a abertura do par |

Um par mudou de título: o do Apêndice XIV é de aparelhos de som, rádio, TV e antenas, e não de informática.

### Busca com o BGE-M3

| Medida | Meta | Resultado |
|---|---|---|
| Par certo entre os três primeiros, nas 255 perguntas dos CSV | 85% | 229 (90%) |
| Par certo entre os dez | — | 245 (96%) |
| Dos 842 pares anteriores, perdem o 1º lugar pelo próprio título | até 5% | 6 (0,7%) |

Por entrega, a E2 é a mais fraca: 37 de 45 entre os três primeiros. Uma norma sozinha toma sete vagas ou mais em cerca de metade das perguntas, mas isso não tirou o par certo da lista. **O teto por norma não foi aplicado.**

### Chat

- **A E1 sozinha piora o chat.** Sem os arts. 9º e 32 a 35, ele nega isenção e crédito presumido que existem e erra o estorno com base reduzida. Com as seis juntas, isso some.
- **O chat ignora a exceção que fica no fim do par.** A regra que muda a resposta tem de estar na abertura.
- **Uma correção pode mexer na resposta de outro par.** Com as 93, o frango passou de 7% para 12% em 10 de 21 respostas, sem que o par dele tivesse mudado. Com a abertura nova, 0 de 15. Por isso, toda leva de correções pede a repetição das perguntas antigas.
- **Seguem oscilando, com ou sem as correções:** a alíquota do restaurante no regime geral (12% ou 17%), a isenção do leite cru vendido pelo produtor e o preservativo ("Não… é isento").

### Tela

A aba Legislação abre com 12 grupos e 1.401 pares, no computador e no celular, sem erro e sem rolagem lateral. O grupo maior, o Livro I, tem 433 pares e abre em cerca de 0,3 s.

## 15. Correções depois da entrada no ar

As seis entregas entraram no ar em 29/12/2026. No mesmo dia, perguntas novas ao chat de produção mostraram duas respostas erradas, e três pares foram reescritos. Título, link e nome de arquivo não mudaram.

| Par | O que acontecia | O que mudou |
|---|---|---|
| Equipamento enviado ao **exterior** para conserto (Livro I, art. 16, III, nota 04) | só o título dizia "exterior", e o chat aplicava a regra ao conserto em outro Estado | abre com "Conserto fora do Brasil" e remete ao art. 55, I |
| Remessa para industrialização ou conserto em **outro Estado** (Livro I, art. 55, I e II) | ficava fora dos dez primeiros em quatro de cinco perguntas sobre o assunto | abre dizendo que não se paga ICMS ao enviar, se a mercadoria voltar em até 180 dias, e cita o bem do ativo imobilizado (art. 11, XV) |
| Qual **documento fiscal eletrônico** usar (Livro II, art. 8º, agora também art. 108-D) | dava só o modelo do MDF-e, e o chat o dizia obrigatório em qualquer transporte | traz a obrigação entre municípios e entre Estados, e as dispensas (MEI, não inscrito e produtor rural) |

**Medido na cópia, antes e depois:**

- as 255 perguntas dos CSV e a busca pelo título dos 1.401 pares deram o mesmo resultado;
- nas dez perguntas sobre conserto em outro Estado e MDF-e, o par certo ficou em 1º ou 2º lugar;
- no chat, as respostas passaram a trazer a regra certa. Depois da troca, 18 perguntas em produção confirmaram.

**O que o MDF-e ensinou sobre a redação:**

- **A resposta afirmativa vem primeiro.** Com a frase sobre o transporte "dentro do mesmo município" em destaque, o chat entendia "dentro do RS" como dentro de uma cidade e respondia "não".
- **Uma dispensa por item de lista.** Numa frase só, o chat lia as dispensas como condições somadas.

Os mapas da rotina mensal (§8) passaram a citar os dispositivos novos desses pares.

**Em aberto:**

- **Bem do ativo imobilizado enviado para conserto:** o art. 11, XV, remete a instruções da Receita Estadual, que não foram consultadas. Falta um analista confirmar a frase do par.
- **Trator usado** (art. 23, I): a base é de 5% para veículos e de 20% para máquinas, e o chat respondeu que não há redução. Falta decidir em qual das duas o trator entra, para o par dizer.
