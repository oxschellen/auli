# REGISTRO — RICMS/RS (Decreto 37.699/1997) — entrega 6

**Data:** 29/12/2026. **Pares:** 122. **Escopo:** Livro I, arts. 9º e 10: isenções.

Fonte, corte e convenções: `REGISTRO-ricms-entrega1.md`.

## Decisões

- **Mesma pasta do Livro I.** A sentinela "Onde consultar a lista de isenções…" (002 da entrega 1) **sai**. No lugar entra o par "Guia das isenções", que diz em que inciso está cada tema.
- **122 pares, e não os ~190 do plano.** O art. 9º tem 232 incisos não revogados: 189 em vigor em 1º/01/2027 e 43 com prazo vencido (o último, CCXLIV, em 31/12/2026). Foram reunidos os incisos do mesmo assunto quando a pergunta é uma só: doações, REPETRO, medicamentos por doença, portos, importação por órgão público.
- **Correção sobre o plano:** o CCIV (migração para o REPETRO-SPED) estava na lista de vencidos porque cita "31 de dezembro de 2017". A data é da admissão do bem, e não do benefício. Está em vigor.
- **Carro de pessoa com deficiência (XL): quatro pares.** Quem tem direito, valor, pedido e condutores, venda. É o inciso mais longo e o mais procurado pelo cidadão.
- **Seis pares transversais:** guia, condições federais em 2027, desconto no preço, falta de similar, encerradas e casos únicos.
- **Casos únicos** (uma licitação, um guindaste, uma edição dos Jogos) ficam em um par só, para não ocupar vagas na busca com regra que ninguém mais usa.
- **Art. 10:** quatro pares próprios. Telecomunicação de templos, consulados e órgãos estaduais ficou junto com a energia do art. 9º, porque a pergunta é a mesma.
- **Listas de NCM e de medicamentos:** fora, com aviso no par. Entram só os nomes mais procurados.
- **Dois pares da entrega 1 mudam** (`pares-atualizados/`): alimentos e insumos com base reduzida. Diziam que o art. 9º não estava no acervo.

## Atenção à data

- **Condições de PIS, Cofins e IPI em 2027:** o Livro V, art. 62, considera atendida a condição que a operação cumpria em **31/12/2026**. O art. 60 faz o mesmo para os cortes da LC 224/2025, de 2026 a 2028. Os pares de cada benefício remetem a esses artigos.
- **Terminam em 31/12/2027:** insumos agropecuários (VIII e IX), pessoa com deficiência (XL), táxi (LXXIX), transporte escolar (CXLI), saúde (XCVIII, CXIV, CXV) e outros, 21 no total.
- **Terminam em 31/12/2028:** 45 incisos, e mais quatro do art. 10, inclusive o frete dentro do RS.
- **Novo em 1º/01/2027:** medicamentos de laboratórios públicos (CCXLVII) e tenecteplase (CXIV, "q").
- **Milho em grão:** a isenção deixou de valer em **1º/01/2026** (IX, "b").

## Verificações

- 122/122 lidos pelo `parse_doc` real e idênticos no round-trip; nenhuma ementa sem chave; nenhum nome canônico repetido entre as seis entregas.
- **Cobertura:** todos os 232 incisos não revogados do art. 9º e os 14 do art. 10 estão em algum par.
- **Números conferidos inciso por inciso.** Sobraram sete alertas, todos vistos: são prazos escritos por extenso no decreto ("trinta dias"), os anos das enchentes e uma data grafada de outra forma.
- **Segunda leitura:** todos os trechos do art. 9º que tinham sido abreviados na primeira leitura foram relidos por inteiro. Isso achou uma condição que faltava: pão francês é isento só até **500 g**.
- Conferido por programa se cada par cita o prazo, a falta de similar, a condição federal e o pedido prévio, quando o inciso os exige. Isso achou um inciso sem par (Itaipu, CXC), já escrito.
- Simulação lexical com 42 perguntas: 38 entre os três primeiros e 41 entre os dez. A que falhou ("fruta paga ICMS na venda no RS?") é curta e tem o par equivalente da Lei 8.820. Com cinco perguntas de FAQ: quatro entre os três primeiros e todas entre os dez.
- Dos 1.279 pares anteriores, **um** perdeu o 1º lugar pelo próprio título.
- **Correções, busca com o BGE-M3, chat e aba:** §14 do `Estudo-ricms-rag.md`.

## FAQs e serviços com prazo antigo

Consultei as FAQs e os serviços do RS que já estão no Auli. O conteúdo bate com os pares (R$ 70 mil e R$ 120 mil, 4 anos, tomador inscrito). Três textos da própria Receita ainda trazem o **prazo antigo**:

| Texto | Diz | Texto vigente |
|---|---|---|
| FAQ 13, transporte (panel-3281) | frete intermunicipal isento até 30/04/2026 | **31/12/2028** (art. 10, IX) |
| FAQ 18, isenções de veículos (panel-2984) | inciso XL até 30/04/2026 | **31/12/2027** |
| Serviço 2050, bombeiros voluntários | até 31/12/2026 | **31/12/2027** (LXXIII) |

O Auli pode receber os dois prazos no mesmo contexto, um da FAQ e outro da legislação. Não mexi nas FAQs, porque são cópia do site. **Vale avisar quem cuida delas.**

## Notas além do texto do decreto

| Par | Nota | Origem |
|---|---|---|
| Rações | "ração de cão e gato não é insumo da pecuária" | leitura da condição "exclusivamente ao uso na pecuária" (VIII, "c", 3) |
| Diesel da pesca | a isenção não alcança o diesel monofásico | nota 06 do LXXXVIII, somada ao art. 62 |
| Leite | a venda do laticínio ao mercado não é a consumidor final | consequência do texto |
| Frete no RS | transportador autônomo ou de outro Estado também vale | ausência de restrição no texto, confirmada na FAQ 13 (panel-3281) |
| Táxi | "não cita motorista de aplicativo" | ausência no texto |
| Templos | salão alugado, loja ou escola ficam fora | exemplos da nota 01 ("exclusivamente a práticas religiosas") |
| Placa solar | o inversor comum não aparece na lista | leitura da lista do LXXXV |
| Venda ao Estado e carro PCD | contas em reais | exemplos ilustrativos |

## Armadilhas

- **Isenção da lei e do regulamento.** A Lei 8.820 (art. 55) trata de poucos casos. O regulamento tem a lista completa, com as condições. Os títulos daqui evitam repetir os da lei.
- **"Internas" e "saídas":** muitas isenções só valem dentro do RS. Os pares dizem quando.
- **Condição do Imposto de Importação:** não entra no art. 62 do Livro V.
- **O parser do texto** cola as alíneas "d" e "e" do inciso VIII às definições da nota 01 da alínea "c". Os pares seguem o texto oficial.

## Mapa por tema

- **medicamentos e saúde pública** (13): 010, 035, 041, 044, 048, 053, 074, 078, 079, 089, 110, 112, 113
- **importação** (11): 026, 042, 043, 045, 046, 050, 064, 068, 069, 072, 092
- **insumos agropecuários** (9): 012, 013, 014, 015, 016, 017, 034, 066, 111
- **alimentos** (9): 021, 022, 023, 024, 025, 084, 085, 090, 102
- **energia e combustíveis** (8): 059, 063, 065, 087, 104, 105, 108, 114
- **doações e entidades sociais** (7): 047, 055, 057, 070, 077, 080, 109
- **regras gerais** (6): 001, 002, 003, 004, 005, 006
- **embalagens, garantia, feiras e leasing** (5): 011, 020, 076, 096, 098
- **produtor rural e agronegócio** (5): 018, 067, 094, 115, 116
- **resíduos e reciclagem** (5): 030, 075, 088, 095, 100
- **equipamentos de saúde** (5): 036, 049, 054, 062, 071
- **animais e aquicultura** (4): 007, 008, 009, 019
- **exportação e áreas de livre comércio** (4): 027, 028, 029, 032
- **veículos: pessoa com deficiência** (4): 037, 038, 039, 040
- **administração pública** (4): 052, 073, 099, 106
- **portos, trens e petróleo** (4): 083, 093, 101, 107
- **produtos industriais** (3): 031, 086, 091
- **compras do Estado** (3): 051, 056, 082
- **máquinas e DIFAL** (3): 081, 103, 118
- **arte e eventos** (2): 033, 117
- **veículos: transporte escolar e bombeiros** (2): 058, 097
- **veículos: táxi** (2): 060, 061
- **art. 10, transporte** (2): 121, 122
- **art. 10, visão geral** (1): 119
- **art. 10, comunicação** (1): 120
