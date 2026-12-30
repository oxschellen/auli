# REGISTRO — RICMS/RS (Decreto 37.699/1997) — entrega 4

**Data:** 29/12/2026. **Pares:** 44. **Escopo:** Livro II, arts. 1º a 37, 44, 44-A e 60: inscrição estadual, regras gerais dos documentos, nota fiscal, NF-e, NFC-e, nota do produtor, dispensas e venda fora do estabelecimento.

Fonte, corte e convenções: `REGISTRO-ricms-entrega1.md`.

## Decisões

- **Pasta própria:** `Decreto 37699-1997 — RICMS, Livro II (Obrigações acessórias)`, com sentinela (001).
- **Escopo maior que o do plano** (que ia até o art. 34): entraram a nota do produtor (35 a 37), as dispensas (44 e 44-A) e a venda ambulante (60), porque respondem às mesmas perguntas do atendimento.
- **44 pares, e não os ~105 do plano.** O grosso do trecho descreve a nota em papel: vias, tamanho, séries, impressão, AIDF, nota modelo 2. Quem emite documento eletrônico não usa nada disso. Ficaram fora os arts. 14 a 17, 19, 21, 23, 24, 30, 31 e 34 e as indicações do art. 29.
- **Inscrição:** a Lei 8.820 já tem 13 pares (169 a 181). Aqui entrou o que o decreto detalha: motivos, prazos de defesa, MEI, contabilista, inscrição de quem é de outro Estado.
- **O que depende de instrução normativa é dito no par.** Exemplo: o prazo para cancelar NF-e não está no decreto, e o par remete à IN DRP 045/1998 em vez de dar um número.

## Mudanças de 2026 que os pares já trazem

- **Talão do produtor (modelo 4):** proibido para todos desde 1º/05/2026.
- **DANFE em papel:** dispensado nas operações internas desde 1º/10/2026.
- **Contranota:** dispensada para insumos agropecuários e milho desde 16/03/2026.
- **Contabilista responsável:** prazo final para inscrições antigas em 1º/07/2026.
- **NF-e de vendedor de outro Estado com DIFAL irregular:** pode ser rejeitada desde 15/10/2026.
- **Registro de passagem** (art. 13, IX): nova regra desde 1º/11/2026.
- **NFGas** (modelo 76): incluída em 3/11/2026.

## Verificações

- 44/44 lidos pelo `parse_doc` real e idênticos no round-trip; nomes canônicos sem colisão; a sentinela abre o grupo.
- Todo dispositivo citado existe e não está revogado; datas, valores e prazos conferidos no texto. Os três alertas do conferidor são falsos: o ano do Protocolo ICMS 48/2012, os 3,5% do restaurante (que estão no Livro I) e a citação dupla "26-A … e 26-C".
- Simulação lexical com 30 perguntas: 26 entre os três primeiros e 29 entre os dez. Dos 1.114 pares anteriores, um da Lei 8.820 ("Quem precisa de inscrição estadual no RS?") perdeu o 1º lugar para o par sobre quem **não** precisa.
- **Correções, busca com o BGE-M3, chat e aba:** §14 do `Estudo-ricms-rag.md`.

## Notas além do texto do decreto

| Par | Nota | Origem |
|---|---|---|
| Prazo de cancelamento da NF-e | remissão à IN DRP 045/1998 | o art. 20-A remete às "instruções baixadas" |
| MEI | "mercadoria não viaja sem documento" | conclusão dos arts. 9º e 44, XV, "b" |
| Mercadoria já entregue | caminhos em vez do cancelamento | arts. 10 e 26, I, "h" |

## Mapa

001 art. 1º: Escopo do acervo | 002–003 art. 1º: Quem se inscreve | 004–006 art. 1º-A: Como se inscreve | 007 art. 5º: Alterações | 008 art. 6º: Cancelamento | 009 art. 7º: Baixa de ofício | 010 art. 7º-A: Combustíveis | 011–014 art. 7º-B: Suspensão | 015–017 arts. 8º e 9º: Regras gerais | 018 art. 10: Nota complementar | 019 arts. 12 e 12-A: Benefícios na nota | 020–021 art. 13: Documento inidôneo | 022 art. 18: Guia junto da nota | 023 art. 20-A: Cancelamento | 024 art. 22: Guarda de documentos | 025–028 art. 25: Nota nas saídas | 029–031 art. 26: Nota de entrada | 032–033 art. 26-A: NF-e | 034 art. 35: Nota do produtor | 035 art. 26-B: DANFE | 036–037 art. 26-C: NFC-e | 038 art. 29: Local de entrega | 039–040 art. 35: Nota do produtor | 041–043 art. 44: Dispensa de nota | 044 art. 60: Venda fora do estabelecimento
