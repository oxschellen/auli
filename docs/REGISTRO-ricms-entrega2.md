# REGISTRO — RICMS/RS (Decreto 37.699/1997) — entrega 2

**Data:** 29/12/2026. **Pares:** 82. **Escopo:** Livro III, arts. 1º a 53-F: diferimento e regras gerais da substituição tributária (ST).

Fonte, corte e convenções são os da entrega 1 (`REGISTRO-ricms-entrega1.md`). Aqui está só o que é próprio desta.

## Decisões

- **Pasta própria:** `Decreto 37699-1997 — RICMS, Livro III (Substituição tributária)`, com sentinela própria (001).
- **82 pares, e não os ~130 do plano.** A Lei 8.820 já tem 39 pares sobre diferimento, ST e inscrição (133 a 171). Aqui entrou só o que o decreto acrescenta: prazos, documentos, fórmulas, percentuais, suspensões e o ROT ST.
- **Perguntas parecidas com as da 8.820 foram reescritas**, para as duas normas aparecerem juntas na busca em vez de disputarem a mesma vaga.
- **Diferimento por mercadoria (Apêndice II, Seção I):** um panorama e cinco pares dos casos mais comuns no atendimento (remessa com retorno, arroz, insumos agropecuários, energia rural, sucata). Os mais de 100 itens **não** viraram pares: é lista, e a decisão 2 do plano deixa listas só no ref.
- **Mercadorias em ST:** um par com os segmentos que estão na lista em 1º/01/2027, sem NCM nem CEST.
- **Regras por mercadoria (arts. 54 a 252): fora.** A sentinela e os pares das exceções dizem isso.
- **Prazos da ST** (Apêndice III, Seção II) entraram aqui, porque a pergunta "quando pago a ST" pertence a este assunto.
- **Exauridos sem par:** o ajuste do art. 25-A (até 31/12/2020), os períodos antigos do ROT ST, o art. 53-F (abril a julho de 2024) e o art. 1º-A, XXIX (até 31/03/2022).

## Novidades de 2027 que os pares já trazem

- **Pneus, câmaras de ar e protetores saíram da ST em 1º/01/2027** (Decreto 58.937/2026). Há dois pares: o que mudou e como recuperar o imposto do estoque de 31/12/2026 (Livro V, art. 61). A NF-e do crédito tem de ser emitida até **31/01/2027**. É o tema mais quente de janeiro.
- **Art. 1º-K, parágrafo único, VII:** a exclusão das mercadorias de 25% só vale a partir de **1º/07/2027**. O par diz a data.
- **Embalagens para o AGREGAR-RS CARNES** (art. 1º-J, IV): em vigor desde 11/12/2026.

## Verificações

- 82/82 lidos pelo `parse_doc` real e idênticos no round-trip; 82 nomes canônicos sem colisão; a sentinela abre o grupo.
- Todo dispositivo citado foi localizado no texto e não está revogado. Três citações são achadas em outro lugar da estrutura e foram conferidas à mão: as notas 05 e 06 da Subseção IV-A, que ficam antes do art. 25-A, e a nota 05 do art. 53-A.
- Todo percentual, data, prazo em dias e código está no texto dos artigos ou Apêndices citados, menos os dois exemplos de cálculo, marcados como ilustrativos.
- Simulação lexical com 45 perguntas: escritas, 23 de 31 entre os três primeiros e 30 entre os dez; de FAQ, 12 de 14 e 13 de 14. Dos 956 pares anteriores, 3 perderam o 1º lugar para um par do RICMS sobre o mesmo assunto. **Não é o BGE-M3.**
- **Correções, busca com o BGE-M3, chat e aba:** §14 do `Estudo-ricms-rag.md`.

## Notas além do texto do decreto

| Par | Nota | Origem |
|---|---|---|
| Pneus e autopeças | "As perguntas frequentes da Receita Estadual explicam o cálculo" | FAQ publicada em 17/12/2026 |
| MVA e ICMS-ST | dois exemplos numéricos | cálculo próprio, marcado como ilustrativo |
| ROT ST e Simples | "não precisa optar" | conclusão da nota 06 da Subseção IV-A: o Simples não é obrigado ao ajuste que o ROT ST substitui |

## Armadilhas

- **Isenções CLXIV e CCXXXIII:** o art. 24-A ainda as cita, mas terminaram. O par avisa.
- **Art. 3º, III, "j"** (suínos): remete a isenções vencidas, então ficou fora do par.
- **Art. 9º, nota 08, "c", 3:** exige percentual de itens que já saíram da lista (XVIII e XXXV). O par cita só as condições que se sustentam sozinhas.
- **Insumos agropecuários:** o diferimento está suspenso, e as exceções vão até **31/12/2027**.
- **Arroz em casca:** diferimento suspenso, salvo CONAB ou Termo de Acordo.

## Mapa

001 art. 1º: Escopo do acervo | 002–010 art. 1º: Diferimento nas mercadorias | 011 art. 1º-K: Diferimento parcial geral | 012 art. 1º-A: Insumos para indústrias específicas | 013 art. 1º-C: Central de Negócios | 014 art. 1º-A: Insumos para indústrias específicas | 015 art. 1º-F: Diferimento parcial acima de 7% | 016 art. 1º-A: Insumos para indústrias específicas | 017–019 art. 1º-J: Diferimento parcial de importados e aços | 020–023 art. 1º-K: Diferimento parcial geral | 024 art. 1º-J: Diferimento parcial de importados e aços | 025 art. 2º: Diferimento no frete | 026–027 art. 3º: Exclusão da responsabilidade | 028 art. 4º: Cálculo do imposto diferido | 029 art. 5º: Venda para outro Estado | 030–031 Apêndice II: Mercadorias em ST | 032 art. 9º: Quem é o substituto | 033 art. 11: Responsabilidade do substituído | 034–037 art. 9º: Quem é o substituto | 038 art. 10: Quando não há ST | 039 art. 11: Responsabilidade do substituído | 040 art. 12: Responsabilidade do substituto | 041–044 art. 15: Cálculo da ST | 045–049 arts. 16 a 19: MVA e preço de referência | 050 art. 21: Prazo de pagamento | 051 art. 22: Venda que não aconteceu | 052 art. 23: Crédito da ST já paga | 053 art. 24-A: Vendas isentas | 054 art. 23: Crédito da ST já paga | 055 Apêndice II: Mercadorias em ST | 056 art. 23: Crédito da ST já paga | 057 art. 24: Ressarcimento | 058 art. 25: Devolução | 059–062 art. 25-B: Ajuste da ST | 063–067 art. 25-E: ROT ST | 068 art. 28: Nota fiscal com ST | 069 arts. 29 a 32: Escrituração | 070–071 art. 34: ST em compras de outro Estado | 072 art. 37: Cálculo na operação interestadual | 073–074 art. 45: Pagamento pelo substituto de fora | 075 arts. 46 a 49: Restituição entre Estados | 076–077 art. 50: Inscrição e obrigações do substituto de fora | 078–080 art. 53-A: Entrada sem ST | 081 art. 53-C: Importação | 082 art. 53-E: Regime especial de pagamento
