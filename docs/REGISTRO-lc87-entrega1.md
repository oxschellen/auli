# REGISTRO — LC 87/1996 (Lei Kandir) — 1ª entrega (arts. 1º a 10)

**Data:** 28/12/2026. **Pares:** 1–42 (numeração própria da lei).

## Fonte

- Compilado do Planalto: `https://www.planalto.gov.br/ccivil_03/leis/lcp/lcp87.htm`, lido em 28/12/2026 em navegador. A página **não trunca** (diferente da `lcp123.htm`): 36 artigos e o Anexo.
- **Tachado preservado.** A extração leu o DOM e marcou cada trecho com `line-through`, então a separação entre vigente e superado é determinística, não a olho.
- Links dos pares: âncoras do Planalto por artigo (`#art1` … `#art10`), conferidas na página. A sentinela aponta para a lei, sem âncora.

## Corte

- **Corte próprio: última redação anterior à LC 214/2025**, como na LC 123, e não a EC 132/2023 do §1. Com o corte da EC 132 cairia fora a LC 204/2023 (28/12/2023), que não é da reforma e é regra vigente do ICMS.
- Censo na lei inteira (`214|215|216|227|2025|2026`): só dois dispositivos pós-corte, ambos fora dos arts. 1º a 10:
  1. **art. 13, § 1º, III** (LC 227/2026) — Imposto Seletivo na base do ICMS a partir de 1º/1/2027;
  2. **art. 31-A** (LC 214/2025) — redução das alíquotas do ICMS de 2029 a 2032.
- Os dois mudam o próprio ICMS. A **sentinela informa o conteúdo deles**. Ver "Decisão tomada depois desta entrega".

## Convenções

- Pasta (D-LEG-4): **`Lei Complementar 87-1996 — Lei Kandir (ICMS)`** — nome proposto, decisão do mantenedor.
- Trilha de 2 níveis, como no IPVA: a lei não tem títulos nem capítulos.
- Os panoramas dos arts. 2º e 3º usam `caput` na ementa, para abrir o artigo antes do inciso I.
- Sentinela ancorada no `Art. 1º`; é a 1ª linha do grupo pela chave do índice.
- Nomes de arquivo provisórios (`NNN-slug`), até o rename por `nome_faq_de`.

## Verificações feitas

- 42/42 lidos pelo `parse_doc` real (`auli-contract`) e idênticos no round-trip com `render_doc`.
- 42 nomes canônicos (`nome_faq_de`) sem colisão entre si.
- Ordem pela `chave_dispositivo` real igual à ordem da entrega; nenhuma ementa sem chave.
- Cobertura: todos os artigos, parágrafos e incisos dos arts. 1º a 10 têm par.
- Ref: 36 artigos presentes; texto pós-corte ausente. Dos trechos tachados com mais de 60 caracteres, um aparece no ref (art. 31, § 2º), porque a LC 115/2002 repetiu a mesma frase.
- **Não rodado:** indexação, retrieve e a aba Legislação. Dependem da integração.

## Notas além do texto legal — conferidas em 28/12/2026

| Par | Nota | Onde foi conferida |
|---|---|---|
| 004 | Súmula 163 STJ | scon.stj.jus.br |
| 008 | Tema 1094 STF | tjdft.jus.br (tese) e contabeis.com.br |
| 013 e 021 | Súmulas Vinculantes 57 e 32 | portal.stf.jus.br |
| 014 | Súmula 649 STJ | scon.stj.jus.br |
| 015 | Tema 689 STF | ibet.com.br (tese transcrita) |
| 020 | Tema 297 STF | modeloinicial.com.br (tese transcrita) |
| 022 | ADI 7.195 (cautelar) e Tema 986 STJ | juris.damasio.com.br (Informativo 1085), stj.jus.br e conjur.com.br |
| 023 | Convênio ICMS 84/2009 | normasbrasil.com.br |
| 026 | Tema 1266 STF | portal.stf.jus.br e migalhas.com.br |
| 030 e 039 | Convênio ICMS 142/2018 | normaslegais.com.br |
| 038 | Súmula 431 STJ | arquivocidadao.stj.jus.br |
| 041 | Tema 201 STF | tjmg.jus.br |

**Sem conferência nesta data** (conhecimento geral, a validar na revisão): LC 116/2003, art. 1º, § 2º e item 16 (pares 005 e 007); CF, art. 155, § 2º, X, "d" (006), art. 150, VI, "d" (013) e art. 153, § 5º (016), que podem ser checados nos pares da CF; LC 192/2022 (040); Lei 8.820/1989 como instituidora do ICMS-RS (002).

## Armadilhas

- **Art. 3º, X (TUSD/TUST)**: está no texto vigente, mas com efeitos suspensos na ADI 7.195. O par responde pelo efeito prático, não pela letra. **Reconferir** quando o mérito for julgado. Não localizei julgamento de mérito até 28/12/2026.
- **Art. 3º, III × Tema 689**: a letra sugere que a indústria não paga; o STF decidiu que o consumidor final industrial paga ao Estado de destino.
- **Art. 3º, IX × Súmula Vinculante 32**: são etapas diferentes (transferência **para** a seguradora e venda **pela** seguradora).
- **Art. 10**: a lei só fala em fato gerador que não se realiza; a venda por valor menor vem do Tema 201.
- **Par 037** usa alíquotas e MVA hipotéticas, rotuladas como tal.

## Mapa dos pares

1 sentinela | 2 art. 1º | 3–11 art. 2º | 12–23 art. 3º | 24–26 art. 4º | 27 art. 5º | 28–30 art. 6º | 31 art. 7º | 32–38 art. 8º | 39–40 art. 9º | 41–42 art. 10.

## Texto de referência

`ref/rs-lc-87-1996-texto-vigente.md` traz a **lei inteira**, já com o corte aplicado; serve às próximas entregas. Destino: `data/rs/ref/`.

## Próximas entregas propostas

- **2ª:** arts. 11 a 18 (local da operação, fato gerador, base de cálculo). Inclui a LC 190/2022 e a LC 204/2023.
- **3ª:** arts. 19 a 36 (crédito, estorno, apuração, prazos de uso e consumo, essencialidade). O art. 31 e o Anexo (repasses da União de 2003 a 2006) estão exauridos: sugestão de um par só, ou nenhum.

## Decisão tomada depois desta entrega

O art. 13, § 1º, III ganhou par próprio (085) na 2ª entrega, e a sentinela foi refeita. O art. 31-A segue só na sentinela. Ver `REGISTRO-lc87-entrega2.md`.
