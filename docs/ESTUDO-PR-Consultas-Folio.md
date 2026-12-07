# ESTUDO — Pareceres do PR pela infobase Folio `CONSULTAS_PESQ`

Hoje os pareceres do PR (2.072 consultas, de 2007 a 2026) saem dos **PDFs anuais** do Setor
Consultivo: um PDF por ano, cortado em consultas pelo marcador `CONSULTA Nº: NN, de <data>`
(`auli-scraper-pr/src/pareceres.rs`). Por isso o `link` de toda consulta aponta para o PDF do ano
inteiro.

O estudo dos acórdãos do CCRF ([ESTUDO-PR-CCRF.md](ESTUDO-PR-CCRF.md), §9) achou, no mesmo sistema
Folio da SEFA, a infobase `CONSULTAS_PESQ`, com as consultas de 1989 a 2026, uma por documento. Este
estudo mede se ela pode substituir os PDFs. Feito em 06/12/2026, comparando as duas fontes consulta a
consulta, com o texto inteiro.

**Resposta curta: pode, e corrige o acervo de hoje.**

- **Mesmas consultas:** em 2007–2026, o Folio tem as mesmas consultas que os PDFs (§3).
- **Conteúdo:** o texto bate em 1.994 das 2.064 consultas em comum (§5).
- **Defeitos do PDF:** o corte do PDF estraga ~3% do acervo de hoje (§4):
  - 7 consultas falsas;
  - 17 consultas reais trocadas pelo texto de uma consulta antiga citada;
  - 30 truncadas;
  - 6 fundidas em outra;
  - 2 avisos de cancelamento ou exclusão tratados como consulta.
- **Mais:** o Folio dá um link por consulta, chega antes que o PDF e diz quais consultas foram
  revogadas.
- **Migração:** aproveita o resumo do LLM e o vetor de ~2.000 consultas. Só ~60 vão de novo à
  sinopse (§7).

## 1. Decisões

| ID | Decisão | Quem |
| --- | --- | --- |
| **D-PRC-1** | A fonte dos pareceres do PR passa a ser a infobase **`CONSULTAS_PESQ`**. Os PDFs anuais saem do scraper. | user, 06/12 |
| **D-PRC-2** | O recorte segue **2007 em diante**, como hoje. As 4.273 consultas de 1989–2006 ficam fora: cada uma custaria uma sinopse do LLM, e a frota corta para trás, não para frente (SP e TARF em 2020). | user, 06/12 |
| **D-PRC-3** | A migração **preserva o `## resumo`** de quem tem o mesmo conteúdo. A identidade (ano, número) e o slug não mudam, e o `.md` troca só `link` e `## corpo`. O vetor é reaproveitado, porque a key de pareceres é título + ementa + resumo e não inclui link nem corpo. | user, 06/12 |
| **D-PRC-4** | Os defeitos do §4 se corrigem na migração. As 7 falsas, a cancelada e a excluída saem por `auli remover`. As 17 trocadas, as 30 truncadas e as 6 hospedeiras de fusão são regravadas e vão de novo à sinopse. | user, 06/12 |

## 2. Acesso e estrutura

É o mesmo host e o mesmo visualizador dos acórdãos ([ESTUDO-PR-CCRF.md](ESTUDO-PR-CCRF.md), §3): o
`www.legislacaotributaria.pr.gov.br` com o Folio LivePublish. Valem as mesmas regras:

- `robots` liberado;
- texto em Windows-1252;
- paginação do sumário de 20 em 20, com o `start` inclusivo (dedup por caminho);
- documento entre `<body bgcolor="#ffffff">` e `<FORM NAME="LPHitCountForm">`.

**A árvore:** `SETOR CONSULTIVO / ANO: AAAA / CONSULTA Nº: NNN, de <data> / <filhos>`. O nó
`ANO: 2008` aparece duas vezes no sumário, apontando para o mesmo nó (`7a81`), e o dedup por caminho
resolve.

**O texto de uma consulta = o documento do nó dela + os documentos de todos os filhos.** Isso tem
três consequências:

- **O documento do nó mostra só até o próximo título do sumário.** Na maioria das consultas há um
  filho só, a `SÚMULA`, e o corpo vem dentro dele. Mas em 2009 (67 consultas) e em casos soltos de
  outros anos, o corpo virou outro filho (`SUMULA` / `A consulente…` / `-`). Aí o documento do nó
  tem 8 a 26 palavras, e o corpo inteiro está nos filhos.
- **Concatenar nó e filhos, sem repetir parágrafo, recompõe o texto.** A consulta 45/2009 vai de 8
  para 1.913 palavras, com semelhança de 0,998 com o PDF.
- **Só se desce em nó expansível.** Pedir o sumário de uma folha devolve a lista do pai (o ano
  inteiro). Aconteceu com a 74/2010 no teste.

Na amostra de 100 consultas, 97 têm um filho. O custo é de 2 a 3 pedidos por consulta.

**Os rótulos** (6.395 documentos distintos em 1989–2026):

- O formato dominante é `CONSULTA Nº: NNN, de <data>` (6.054).
- As variantes são `N°` com o sinal de grau (594), `Nº NNN` sem dois-pontos (146), `Nº.` com ponto,
  `NNN/AAAA` (14), vírgula faltando ou colada (`044,19 de setembro`), sufixo `-A` (5) e `de`
  faltando.
- O padrão `CONSULTA\s*:?\s+N\s*[º°o.]*\s*[º°]?\s*\.?\s*:?\s*0*(\d+)` lê todos os de 2007 em diante.
  O ano sai do nó `ANO: AAAA`.
- **Marcas no rótulo:**
  - **Não é consulta:** `(excluída)` (74/2010), `INUTILIZADA` e `sem efeito` (16, todas antes de
    2007). Um registro de 2012 tem o rótulo vazio (`CONSULTA Nº:`, só um protocolo).
  - **Revogação:** `(Revogada pela Consulta n. 80/2009)` e `Revogada parcialmente pela Consulta n.
    48/2009` aparecem em 5 consultas de 2007 em diante. **O PDF não tem essa informação.**

**O link:** `/sefacre/lpext.dll/CONSULTAS_PESQ/<ano>/<consulta>?fn=document-frame.htm&f=templates&2.0`.
A página abre sozinha no navegador, sem `onload` e sem JavaScript que rode ao carregar. O risco de
estabilidade dos ids é o mesmo dos acórdãos: os sinais são bons, mas não foi medido no tempo
([ESTUDO-PR-CCRF.md](ESTUDO-PR-CCRF.md), §8).

**Custo:** o sumário de 2007 em diante são ~125 pedidos (~2,5 min). Cada consulta custa de 2 a 3
pedidos: o sumário do nó e os documentos. A 1ª rodada fica em ~5.000 pedidos, ~1h40 com a cortesia
de 1 s. As seguintes baixam o sumário e as consultas novas. Hoje o scraper baixa 20 PDFs (o maior,
o de 2007, tem 613 páginas) e roda o `pdftotext`.

## 3. Cobertura: Folio × PDF, 2007–2026

Consultas distintas por (ano, número). As inutilizadas ficam fora da conta.

| Ano | Folio | PDF (hoje) | nos dois | só Folio | só PDF |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2007 | 131 | 132 | 130 | 1 | 2 |
| 2008 | 153 | 153 | 153 | 0 | 0 |
| 2009 | 129 | 129 | 129 | 0 | 0 |
| 2010 | 110 | 110 | 110 | 0 | 0 |
| 2011 | 91 | 90 | 90 | 1 | 0 |
| 2012 | 116 | 116 | 116 | 0 | 0 |
| 2013 | 126 | 126 | 126 | 0 | 0 |
| 2014 | 140 | 139 | 139 | 1 | 0 |
| 2015 | 145 | 146 | 145 | 0 | 1 |
| 2016 | 178 | 180 | 178 | 0 | 2 |
| 2017 | 99 | 98 | 98 | 1 | 0 |
| 2018 | 66 | 66 | 66 | 0 | 0 |
| 2019 | 81 | 81 | 81 | 0 | 0 |
| 2020 | 89 | 88 | 88 | 1 | 0 |
| 2021 | 79 | 79 | 79 | 0 | 0 |
| 2022 | 99 | 102 | 99 | 0 | 3 |
| 2023 | 60 | 60 | 60 | 0 | 0 |
| 2024 | 53 | 52 | 52 | 1 | 0 |
| 2025 | 72 | 72 | 72 | 0 | 0 |
| 2026 | 56 | 53 | 53 | 3 | 0 |
| **Total** | **2.073** | **2.072** | **2.064** | **9** | **8** |

Antes de 2007, o Folio tem mais 4.273 consultas (1989–2006).

## 4. Os defeitos do corte do PDF

A causa é uma só. O marcador `CONSULTA Nº: NN, de <data>` é uma heurística sobre texto corrido, e o
PDF tem duas coisas que o enganam:

- **Consultas antigas citadas na margem.** Em várias consultas, sobretudo de 2007 e 2008, o Setor
  Consultivo anexou o texto integral das consultas antigas que cita. Por exemplo, a 33/2007 traz a
  130/2006 inteira. O marcador casa com o cabeçalho do anexo e abre ali uma consulta nova, do ano do
  PDF.
- **Marcadores fora do padrão.** Sem a vírgula, sem o `de`, `Nº.` com ponto ou `/2007` no número,
  a consulta não é reconhecida e cai dentro da anterior.

O dedup do scraper, por (ano, número) e ficando com a 1ª ocorrência, decide o que sobra.

| Defeito | Quantas | O que acontece | Exemplos |
| --- | ---: | --- | --- |
| **Consulta falsa** | 7 | Um anexo citado vira uma consulta com número que não existe no ano. Tem ementa e resumo do LLM sobre um fragmento. | 165, 178 e 251/2022 (são a 165/1995, a 178/1997 e a 251/1995), 167/2015, 43 e 213/2016, 156/2007 |
| **Consulta trocada** | 17 | O número citado existe no ano e o anexo vem **antes** da consulta real no PDF. O `.md` guarda a consulta antiga, e a real **some do acervo**. | `consulta-no-91-2007` é a 91/2003; `-130-2007` é a 130/2006; `-59-2008` é a 59/1989 |
| **Consulta truncada** | 30 | A hospedeira do anexo perde tudo dali para a frente (foi para a falsa ou para a trocada, ou o dedup descartou). | a 33/2007 tem 1.001 palavras no PDF e 2.846 no Folio |
| **Consulta fundida** | 6 | O marcador fora do padrão some, e a consulta vira o fim da anterior. Não dá para achá-la pelo número, e o resumo da hospedeira mistura as duas. | 48/2020 em 47/2020 (falta a vírgula), 31/2014 em 30/2014 (`Nº.`), 82/2011, 28/2017, 44/2024 (falta o `de`), 117/2007 em 116/2007 (`117/2007,`) |
| **Aviso tratado como consulta** | 2 | `32/2007 (cancelado)` virou documento com resumo do LLM. A `74/2010 (excluída)` foi trocada pelo texto da 74/2007 citada. | — |
| **Atraso** | 3 | O PDF de 2026 baixado hoje termina na 53 (27/08/2026). O Folio vai até a 56 (13/10/2026). | 54, 55 e 56/2026 |

Esses defeitos não se corrigem no scraper de PDF sem uma lista de exceções. O Folio tira a pergunta
do caminho, porque cada consulta é um documento.

## 5. O texto

As 2.064 consultas em comum foram comparadas palavra a palavra: o corpo do `.md` de hoje contra o
texto do Folio, nó + filhos (§2). As 1.773 que já batiam só com o nó foram conferidas numa amostra
de 100, refeita com os filhos: 95 seguem ≥ 0,98, 4 com diferenças locais e 1 parcial.

| Resultado | Consultas | O que é |
| --- | ---: | --- |
| Iguais (semelhança ≥ 0,98) | 1.842 | 1.773 na 1ª passada + 69 que só batem com os filhos, quase todas de 2009 |
| Mesmo texto, diferenças locais | 152 | A linha `CONSULTA Nº …`, que no Folio está no rótulo e não no corpo, e **tabelas**: o `pdftotext` embaralha ou perde as células, e o Folio as mantém em HTML |
| Diferenças maiores de formatação | 13 | Tabelas e notas. Conferir uma a uma na migração. |
| Folio tem mais | 30 | As truncadas do §4 |
| Outro documento | 18 | As 17 trocadas e a 74/2010 excluída |
| PDF tem mais | 9 | 6 hospedeiras de fusão; a 99/2011 (notas de fim, que no Folio ficam em janelas flutuantes, fora do corpo); a 53/2019 (lixo de uma tabela girada no PDF); a 62/2011 (os dois lados só têm súmula e protocolo) |

**O texto do Folio é melhor:** um parágrafo por linha, sem a quebra de linha do PDF, sem a
hifenização, sem cabeçalho de página e com as tabelas inteiras. A perda conhecida são as notas de
fim em janela flutuante. Foi 1 caso nas 391 consultas recomparadas.

## 6. O que muda para quem usa

- **Link por consulta:** hoje, quem clica no link de uma consulta citada pelo chat cai num PDF de
  até 613 páginas e precisa procurar o número. Com o Folio, cai na consulta.
- **Acervo correto:** saem 9 documentos que não são consultas (7 falsas, a cancelada e a excluída).
  Voltam 17 consultas reais que tinham sumido, 30 truncadas ficam inteiras, e 6 fundidas ganham
  documento próprio.
- **Atualização:** o Folio já tem 3 consultas de 2026 que o PDF ainda não tem, cerca de 1,5 mês à
  frente.
- **Revogação:** o rótulo diz quando uma consulta foi revogada. Não está no escopo, mas é a 1ª fonte
  da frota a dizer isso de forma estruturada. Poderia ir para a `trilha` ou para um aviso no chat.

## 7. Migração

1. **Scraper:** o `pareceres.rs` do PR passa a ler o sumário do Folio, sempre da rede, com dedup por
   caminho e descendo só em nó expansível.
   - O texto da consulta é nó + filhos, sem repetir parágrafo, convertido pelo
     `kit::html::html_para_texto` (tabelas).
   - Pula rótulos com `(excluída)`, `INUTILIZADA`, `sem efeito` e o rótulo vazio, e lista cada um no
     log.
   - Cache por documento. "Existe ⇒ pula", como hoje. O identificador continua
     `consulta-no-<n>-<ano>`.
2. **Uma rodada de migração**, com um subcomando à parte, para o acervo que já existe:
   - **Iguais, com diferenças locais ou de formatação, e as 3 em que o PDF só tem ruído a mais**
     (99/2011, 53/2019, 62/2011), ~2.010 ao todo: troca `link` e `## corpo` e **mantém** `titulo`,
     `ementa` e `## resumo`. A key não muda, então nem a sinopse nem o vetor
     são refeitos.
   - **Trocadas, truncadas e hospedeiras de fusão** (53): regrava o `.md` inteiro a partir do
     Folio, **sem** o resumo, e o `auli-collections pr sinopse` refaz só essas.
   - **Falsas, cancelada e excluída** (9): listadas para o `auli remover`, que segue manual.
   - **Novas** (6 fundidas e 3 de 2026): entram como inéditas, pela coleta normal, e vão à sinopse.

   No total são ~62 chamadas de sinopse.
3. **Packs:** `scripts/build-packs.sh pr pareceres`. Verificação:
   - 2.072 − 9 + 9 = **2.072** `.md`;
   - zero `link` apontando para `SEFADOCUMENTOS/*.pdf`;
   - "reaproveitados" ≈ 2.010.
4. **Índice e UI:** o índice de pareceres é derivado no `build-packs`, então a aba do PR passa a
   abrir a consulta.

## 8. Riscos

- **Ids do Folio** (§2): o mesmo risco dos acórdãos. A árvore de hoje fica em
  `data/pr/arquivo/estudo-consultas-arvore-2026-12-06.tsv` (fora do git), para a 1ª coleta comparar.
- **Uma fonte em vez de duas:** se o Folio sair do ar, o PDF anual continua existindo. O código
  antigo fica no histórico do git, e o retorno é reverter o commit.
- **Notas de fim:** as notas em janela flutuante não entram no corpo. Pegá-las custaria um pedido
  por nota. Fica para depois, se fizer falta.
- **Estrutura irregular:** a infobase foi montada à mão ao longo de 37 anos. O caso de 2009 (corpo
  num filho) só apareceu na comparação. O subcomando de migração deve rodar a mesma comparação e
  recusar trocar o corpo quando a semelhança ficar abaixo do limiar sem explicação conhecida.

## 9. Resultado (06/12/2026)

A migração rodou dentro do próprio `auli-scraper-pr pareceres`, sem subcomando à parte (§7, item 2):
o `.md` que ainda aponta para o PDF anual é migrado na coleta normal, e quem já veio do Folio é
pulado. Backup do acervo do PDF: `data/pr/arquivo/pr-pareceres-pdf-2026-12-06.tar.gz` (fora do git).

| | Previsto (§7) | Medido |
| --- | ---: | ---: |
| `.md` na árvore | 2.072 | 2.072 |
| `link` apontando para `SEFADOCUMENTOS` | 0 | 0 |
| Migradas com o resumo | ~2.010 | 1.999 |
| Regravadas sem o resumo | 53 | 64 |
| Novas | 9 | 9 |
| Fora do Folio, removidas por `auli remover` | 9 | 9 |
| Chamadas de sinopse | ~62 | 73, sem falha |

- **Regravadas (64):** 17 trocadas, 6 hospedeiras de fusão, 29 truncadas e 12 com diferença de
  formatação ou de tabela abaixo do limiar de 0,9 (entre elas a 99/2011 e a 53/2019, que o §7
  previa manter). Essas 12 ganham resumo novo, feito sobre o texto do Folio.
- **Novas (9):** as 6 fundidas (117/2007, 82/2011, 31/2014, 28/2017, 48/2020, 44/2024) e as
  54–56/2026.
- **Removidas (9):** as 7 falsas, a 32/2007 (não existe no Folio) e a 74/2010 (excluída).
- **Defeito achado na rodada:** em 2 folhas (139/2008 e 77/2009, só rótulo e protocolo), o
  documento do nó já abre com o rótulo, que saía repetido no corpo. A duplicação também as mandava
  para a regravação. Corrigido no scraper: o rótulo entra uma vez só. As duas foram restauradas do
  backup e migradas de novo, com o resumo.
- **Packs:** 1.999 vetores reaproveitados e 73 novos. O índice da aba tem 2.072 consultas, todas
  com o link do Folio.
- **Rede:** uma rodada caiu por falha de DNS no meio, e a seguinte retomou do ponto, porque a coleta
  pula o que já veio do Folio e lê o resto do cache.
