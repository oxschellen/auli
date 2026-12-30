# REGISTRO — RICMS/RS (Decreto 37.699/1997) — entrega 1

**Data:** 29/12/2026. **Pares:** 114. **Escopo:** Livro I, arts. 16 a 29, e Apêndices I, IV e V. É o piloto aprovado no `Estudo-ricms-rag.md`.

## Fonte

- Texto consolidado da SEFAZ-RS (`inpKey=109362`), recebido por upload do mantenedor. Documento gerado em **28/12/2026**, atualizado até o **Decreto 59.158** (DOE de 28/12/2026). Pares e ref saem da mesma página (D-LEG-17).
- O download bruto fica em `data/rs/ref/ricms/ricms-2026-12-28.txt`, porque é ele que o script de vigência compara. O ref em Markdown não serve para isso.

## Corte

- **Redação que vale em 1º/01/2027** (decisão do mantenedor, 29/12/2026).
- O texto oficial já troca a redação antiga pela futura. Cerca de vinte trechos trazem regra que só vale a partir de fevereiro, março ou julho de 2027, e a redação em vigor até lá **não aparece**. Nenhum está nesta entrega. Estão no Livro I, art. 62, no Livro III (arts. 1º-K, 143-B a 143-E e 202) e no Apêndice II.
- O RICMS **não** está "sem as mudanças da reforma": o Livro V, arts. 60 e 62, adapta condições ligadas a PIS/COFINS e IPI, e o art. 9º, CCXLVII, cita CBS e IBS.

## Convenções

- **Uma pasta por Livro** (decisão do mantenedor): `Decreto 37699-1997 — RICMS, Livro I (Obrigação principal)`. A numeração dos artigos recomeça em cada Livro.
- **Toda resposta diz o Livro**: "RICMS, Livro I, art. 23, II". Exceção: os pares de índice, que dizem "Livro I" no texto.
- **Trilha com tema** no art. 23: `Art. 23 — Base reduzida: alimentos`, `… construção civil` etc. São 82 pares no mesmo artigo, e o tema ajuda a separar os irmãos na busca.
- **Regra do espelho:** o que o decreto repete da Lei 8.820 vira remissão. Dois pares de índice (003 e 106) dizem em que artigo está cada regra.
- **Três sentinelas:** 001 (o que está no acervo), 002 (isenções do art. 9º) e 114 (crédito presumido do art. 32). As duas últimas impedem que "não achei" vire "não existe". **Saem** quando as entregas 5 e 6 entrarem.
- **Base reduzida "para"**: os pares dizem sempre para quanto a base é reduzida, como no decreto. O par 021 explica a diferença.
- Listas de NCM ficam fora, salvo quando são curtas e estão no próprio inciso.

## Mudou em relação ao plano

- **O piloto ficou com 114 pares, e não 140.** O plano contava 2 incisos vencidos no art. 23. São **19**, mais **3** que terminam em 31/12/2026. O mesmo erro afetava os arts. 9º e 32, e o plano foi corrigido (versão 2).
- **As FAQs não servem de gabarito automático.** Muitas perguntas só fazem sentido dentro da página ("Da alíquota"). Escolhi 16 à mão, e o teste tem 56 perguntas.

## Verificações feitas

- 114/114 lidos pelo `parse_doc` real (`auli-contract`, commit `91cfd22`) e idênticos no round-trip com `render_doc`.
- 114 nomes canônicos sem colisão; 1º segmento da trilha igual ao nome da pasta; nenhuma ementa sem chave; a sentinela abre o grupo.
- Todo dispositivo citado, em qualquer Livro, existe e não está revogado.
- Todo percentual, valor, data e código NCM está no texto dos artigos ou Apêndices citados. Exceções: os exemplos de cálculo dos pares 021 e 030.
- Em cada inciso do art. 23, conferidos o tipo de operação, quem vende, a quem se destina e o prazo final.
- Os 83 incisos não revogados do art. 23 estão cobertos: 60 vigentes com par, 19 vencidos no par 045, 3 no par 054 e o XII só citado no 020.
- Tabela de IPI (par 013): 46 alíquotas × 3 percentuais, copiados do texto por programa.
- Ref: sequência de caracteres idêntica à do upload, descontados espaços e marcação.
- Script de vigência: contra um texto com seis mudanças fictícias, achou as seis; contra o mesmo texto, nenhuma.
- **Correções, busca com o BGE-M3, chat e aba:** §14 do `Estudo-ricms-rag.md`.

## Notas além do texto do decreto

| Par | Nota | Onde foi conferida |
|---|---|---|
| 018 | Súmula 391 STJ | scon.stj.jus.br, 29/12/2026 |
| 054 | Finalidade das reduções ligadas a PIS/COFINS | inferida da nota 02 do inciso XXIX ("base de cálculo com dedução do PIS COFINS") |
| 097 | Simples usa a redução só no ICMS-ST | FAQ 5.10 das microcervejarias, no portal da Receita Estadual |
| 109 | Alíquota fixa por unidade de medida nos combustíveis | par da Kandir no ar (art. 32-A) |

## Armadilhas

- **Cesta básica, item IX:** o texto oficial mostra só "...". Pelo Parecer 08210, era a **erva-mate**. Hoje ela tem redução própria (LX), e o par 027 não a lista.
- **Insumos:** o art. 23, IX e X, só reduz a base nas saídas **interestaduais**. Nas internas, a regra é a isenção do art. 9º, VIII e IX, que vai até 31/12/2027 e só entra na entrega 6.
- **Energia e comunicação:** o decreto mantém os 25%, suspensos por nota. O que se pratica é 17%.
- **Gasolina e etanol anidro:** seguem a tributação monofásica (Livro I, art. 62), e não os 17%.
- **Reduções XXIX, XXXII e XXXIII:** terminam em 31/12/2026. Se sair prorrogação em janeiro, o par 054 muda.
- **Faturamento direto de veículos (art. 16, IX):** a sequência de percentuais por IPI não é decrescente no texto oficial (6% dá mais que 5,5%). Foi mantida.
- **Art. 27, nota revogada em 25/05/2026** (venda presencial a pessoa física de outro Estado): sem par. A FAQ da Receita diz que o entendimento não mudou.

## Sem par próprio, de propósito

- **Exauridos:** art. 23, XII (BEFIEX, projetos até 31/12/1989); art. 24, IV e VIII; art. 27, II, VI, "b" a "g", "i" e "j", VII, VIII e IX; convalidações do art. 16, IX, notas 04 a 06.
- **Duvidoso:** art. 24, V (telefonia para *call center*). A nota 02 diz que a redução foi "reinstituída, até 31 de dezembro de 2018". O texto não diz se continua. **Vale uma consulta interna.**
- **Só na 8.820 ou na Kandir, por remissão:** art. 16, I, "b" a "e", II e V; art. 18; art. 19, I e II; art. 22; art. 29, I a VII.

## Mapa dos pares

001 sentinela | 002 art. 9º | 003–015 art. 16 | 016–017 art. 17 | 018 art. 19 | 019 arts. 20 e 21 | 020–101 art. 23 | 102–105 art. 24 | 106–108 art. 26 | 109–111 art. 27 | 112 art. 28 | 113 art. 29 | 114 art. 32

**Índices e panoramas:** 003 base de cálculo | 020 art. 23 inteiro | 022 crédito mantido | 025 alimentos | 033 insumos | 041 máquinas | 045 reduções vencidas | 047 construção | 106 alíquotas
