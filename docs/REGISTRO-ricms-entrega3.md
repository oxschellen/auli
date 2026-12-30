# REGISTRO — RICMS/RS (Decreto 37.699/1997) — entrega 3

**Data:** 29/12/2026. **Pares:** 76. **Escopo:** Livro I, o que faltava fora dos benefícios: arts. 1º a 8º, 11 a 15, 30, 31 e 33 a 62, e os prazos do Apêndice III, Seção I.

Fonte, corte e convenções: `REGISTRO-ricms-entrega1.md`.

## Decisões

- **Mesma pasta da entrega 1** (Livro I). A numeração `NNN-` dos arquivos provisórios recomeça em 001, mas o nome que vai para o repositório é o canônico, e não há colisão.
- **76 pares, e não os ~180 do plano.** Os arts. 2º, 3º, 3º-A, 13 e 14 repetem a Lei 8.820, que já tem 40 pares sobre fato gerador, presunções e responsáveis. Viraram dois pares de índice. A conta do plano era por artigo; a escrita mostrou que só o acréscimo do decreto merece par.
- **Arts. 9º e 10 (isenções) e 32 (crédito presumido):** entregas 6 e 5.
- **Art. 35 (manutenção do crédito):** um panorama e um par das perdas por eventos climáticos. Os mais de 50 incisos não têm pares próprios, porque a informação "o crédito é mantido" já está em cada par de redução (entrega 1) e estará em cada isenção (entrega 6).
- **Art. 59, II (transferência de saldo credor):** um par com as hipóteses principais. As cerca de 30 alíneas têm condições próprias e poucos usuários; a Lei 8.820 já tem pares das mais comuns.
- **Prazos (Apêndice III):** entram, porque "que dia vence?" é das perguntas mais frequentes.
- **Exauridos sem par:** art. 38, § 5º (dezembro de 2018); art. 50-A (enchentes de 2024); art. 31, § 6º (ônibus e caminhões até março de 2025); art. 39, "a"; arts. 51 e 52 (revogados).

## Atenção à data

- **Art. 62 (combustíveis monofásicos):** o texto oficial já traz a redação com efeitos a partir de **1º/03/2027** e não mostra a que vale até 28/02/2027. O par diz isso e remete aos convênios. **Vale uma conferência interna.**
- **Art. 53, VII, nota 04:** a suspensão das condições de desembaraço e desembarque no RS acabou em **31/12/2026**. A partir de 1º/01/2027 elas voltam.
- **Art. 53, VII, nota 02, "b":** embalagens de vidro saem do diferimento em 1º/07/2027.
- **Uso e consumo, energia do comércio e comunicação:** crédito só em **1º/01/2033**.

## Verificações

- 76/76 lidos pelo `parse_doc` real e idênticos no round-trip; nomes canônicos sem colisão, inclusive com os da entrega 1; nenhuma ementa sem chave.
- Todo dispositivo citado existe e não está revogado; percentuais, datas e prazos conferidos no texto. Os alertas do conferidor foram vistos um a um: convênios citados com ano de quatro dígitos, os percentuais de exemplo do par da antecipação e "48 meses", que o decreto escreve por extenso.
- Simulação lexical com 42 perguntas: 36 entre os três primeiros e 41 entre os dez. Dos 1.038 pares anteriores, um da Lei 8.820 perdeu o 1º lugar para o par do RICMS sobre o mesmo tema.
- **Correções, busca com o BGE-M3, chat e aba:** §14 do `Estudo-ricms-rag.md`.

## Notas além do texto do decreto

| Par | Nota | Origem |
|---|---|---|
| Antecipação na compra de outro Estado | exemplos de 17%, 12%, 4% e 25% | cálculo próprio a partir da nota 05, "b"; bate com o par 123 da Lei 8.820 |
| Crédito do ativo | "conhecida como CIAP" | nome de uso corrente da planilha |
| Importação por conta de terceiro | tese do STF no Tema 520 | citada pelo próprio decreto, art. 6º, nota 02 |
| Software | RE 688.223 | citado pelo próprio decreto, art. 11, XVI |

## Mapa

001–003 art. 1º: Conceitos | 004 arts. 2º a 8º: Índice | 005 art. 4º: Fato gerador | 006–007 art. 4º: Transferência entre filiais | 008 art. 7º: Transporte e comunicação | 009–010 art. 6º: Local da operação | 011 art. 11: Não incidência | 012 art. 11: Exportação | 013–015 art. 11: Não incidência | 016–017 art. 11: Exportação | 018 art. 12: Contribuinte | 019 arts. 13 e 14: Responsáveis | 020–025 art. 31: Direito ao crédito | 026–028 art. 31, § 4º: Crédito do ativo imobilizado | 029–031 art. 33: Créditos não admitidos | 032 art. 34: Estorno | 033–034 art. 35: Manutenção do crédito | 035 arts. 35-A a 35-D: Transferência de crédito entre filiais | 036–037 art. 37: Apuração | 038 art. 38: Período de apuração | 039–041 art. 38-A: Restaurantes: 3,5% da receita | 042 art. 43: Prazos de pagamento | 043 art. 40: Pagamento | 044–046 art. 43: Prazos de pagamento | 047–049 art. 46: Pagamento a cada operação | 050–052 art. 46, § 4º: Imposto de fronteira | 053–054 art. 47: Importação | 055 art. 48: Gado e carne | 056 art. 49: Guia no trânsito | 057 art. 50: Sistema especial de pagamento | 058 art. 52-A: Venda de veículo antes de 12 meses | 059–062 art. 53: Diferimento sem substituição | 063 art. 54: Imposto diferido que não se paga | 064–067 art. 55: Suspensão | 068–069 arts. 56 e 57: Saldo credor: condições | 070 art. 58: Saldo credor de exportação | 071 art. 59: Demais saldos credores | 072–073 art. 60: ICMS pago a mais | 074 art. 61: Restituição | 075–076 art. 62: Combustíveis monofásicos
