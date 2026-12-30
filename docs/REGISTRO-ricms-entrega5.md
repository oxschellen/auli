# REGISTRO — RICMS/RS (Decreto 37.699/1997) — entrega 5

**Data:** 29/12/2026. **Pares:** 123. **Escopo:** Livro I, art. 32: créditos presumidos.

Fonte, corte e convenções: `REGISTRO-ricms-entrega1.md`.

## Decisões

- **Mesma pasta do Livro I.** A sentinela "Onde consultar os créditos presumidos…" (114 da entrega 1) **sai**: a lista agora está no acervo.
- **123 pares, e não os ~175 do plano.** O art. 32 tem 181 incisos não revogados: 151 em vigor (um deles, o LXXIII, com vigência duvidosa), 1 suspenso, 28 vencidos antes de 2027 e 1 que termina em 31/12/2026. Incisos do mesmo produto ou do mesmo tipo foram reunidos quando a pergunta do contribuinte é uma só. Exemplos: conservas, frango e suíno, patrocínio de cultura e esporte, obras rodoviárias.
- **Um inciso, dois pares** quando a pergunta se divide: calçados (CLXXXII) e importador (CXCIII) têm um par para a carga e outro para as condições.
- **Trilha com tema**, como no art. 23: `Art. 32 — Crédito presumido: alimentos e bebidas`, `… leite e derivados` etc.
- **O par diz sempre quatro coisas:** quem pode, quanto, em que operação, com que condição. Regras repetidas em quase todos (limite, dívida ativa, registro na EFD) ficam no par 001.
- **Códigos NCM:** só quando são poucos. Listas longas ficam no texto oficial, com aviso no par.
- **Tabelas em UPF-RS por tonelada** (aços, VII e XCI): fora dos pares. Mudam o cálculo, mas não a resposta sobre ter direito.

## Atenção à data

- **Arroz (CCXXX):** voltou em 1º/08/2026 e termina em **28/02/2027**.
- **Telecomunicações (CXXXVI):** termina em **31/12/2026**. Está no par dos encerrados.
- **Terminam em 31/12/2027:** CLV, CXC, CXCVI, CCXIV, CCXV, CCXXXVIII e CCXL.
- **Terminam em 31/12/2028:** 19 incisos, inclusive e-commerce, PISEG, cultura, esporte, cosméticos e cerveja.
- **Novo em 1º/01/2027:** açúcar (CCXLI) e as obras da ERS-135 (CCXL).

## Verificações

- 123/123 lidos pelo `parse_doc` real e idênticos no round-trip; nomes canônicos sem colisão com as entregas 1 e 3; nenhuma ementa sem chave.
- **Cobertura:** os 181 incisos não revogados estão em algum par.
- **Números conferidos inciso por inciso:** cada percentual, data, código e quantidade de um par foi procurado só no texto dos incisos que ele cita, e não no artigo inteiro. Sobraram quatro alertas, todos vistos: três são formatos ou remissões a outros dispositivos, e um é o crédito de 10% citado como alternativa.
- Conferido por programa se cada par diz o mesmo que o inciso sobre operação interna ou interestadual, Termo de Acordo, Protocolo e prazo final. Isso achou uma falha (CLXXXV, Termo de Acordo desde 1º/04/2026), já corrigida.
- Simulação lexical com 35 perguntas: 32 entre os três primeiros e 34 entre os dez. Dos 1.157 pares anteriores, um perdeu o 1º lugar para o par irmão sobre máquinas importadas.
- **Correções, busca com o BGE-M3, chat e aba:** §14 do `Estudo-ricms-rag.md`.

## Notas além do texto do decreto

| Par | Nota | Origem |
|---|---|---|
| Regras gerais | "em regra, crédito presumido não gera saldo credor" | consequência da nota 02 |
| Calçados | carga de 3% em todas as alíquotas | conta: 17% × (1 − 82,352%), 12% × 25% e 7% × (1 − 57,142%) |
| E-commerce | "o DIFAL não faz parte deste cálculo" | o inciso trata da carga da operação própria |

## Armadilhas

- **Notas do *caput* e notas do inciso** usam a mesma numeração. "Nota 02 do *caput*" é o limite geral; "nota 02" dentro do inciso é outra coisa. Os pares citam a nota do inciso, salvo o 001.
- **Contribuição a fundo** (2%, 2,5%, 3% ou 4,5% da exoneração): em vários incisos, a falta de pagamento no dia 12 suspende o benefício sem aviso.
- **LXXXII e CC, CXXVI:** frango vendido para outro Estado (7%), temperado no RS (7%) e fresco no RS (5,5%) são três créditos diferentes.
- **Transporte (XXI):** exclui todos os outros créditos, inclusive o do diesel monofásico (art. 31, I, "a", nota 05).

## Mapa por tema

- **alimentos e bebidas** (34): 003, 007, 009, 015, 018, 022, 024, 028, 029, 031, 034, 035, 036, 037, 038, 039, 053, 054, 055, 070, 073, 078, 083, 095, 096, 099, 103, 107, 109, 114, 116, 119, 120, 123
- **leite e derivados** (11): 012, 016, 047, 061, 069, 077, 079, 101, 102, 110, 115
- **química e plásticos** (11): 042, 044, 048, 056, 064, 067, 092, 098, 104, 111, 121
- **programas e projetos** (10): 013, 021, 033, 045, 068, 080, 086, 087, 097, 117
- **outros setores industriais** (9): 005, 020, 040, 050, 057, 071, 074, 075, 084
- **agro, madeira e papel** (8): 017, 019, 023, 026, 032, 043, 049, 058
- **aços e metais** (6): 004, 041, 059, 076, 085, 118
- **máquinas e equipamentos** (5): 006, 046, 052, 063, 065
- **vestuário, calçados e lã** (5): 008, 060, 062, 081, 082
- **construção e móveis** (5): 025, 027, 088, 106, 112
- **energia, combustíveis e comunicação** (4): 093, 094, 100, 105
- **regras gerais** (3): 001, 002, 122
- **medicamentos e saúde** (3): 014, 051, 066
- **importação** (3): 072, 090, 091
- **transporte** (2): 010, 011
- **veículos e autopeças** (2): 030, 113
- **comércio** (2): 089, 108
