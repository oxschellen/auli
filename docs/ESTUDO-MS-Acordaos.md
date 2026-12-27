# ESTUDO — Acórdãos do Tribunal Administrativo Tributário de Mato Grosso do Sul (coleção `acordaos` da entidade `ms`)

**Data:** 2026-12-24. **Estado:** as decisões do §1 foram aprovadas pelo mantenedor em 24/12/2026 e estão
implementadas no PR do `auli-scraper-ms acordaos` (§10). A D-TATMS-8 foi trocada pela D-TATMS-12 em 26/12/2026: os nomes
das partes não são mais gravados (§11).
**Órgão:** o TAT/MS (Tribunal Administrativo Tributário do Estado de Mato Grosso do Sul) julga em 2ª instância os
lançamentos da SEFAZ-MS: o recurso voluntário do contribuinte, o reexame necessário da decisão de 1ª instância
contrária à Fazenda, o pedido de esclarecimento, o recurso especial e o ato de revisão do lançamento. Faz no MS o papel
do TARF no RS, do TAT em SC, do CCRF no PR, do TIT em SP, do CCMG em MG, do TATE em PE, do CCMT em MT e do CERF no ES.
**Hoje a `ms` tem** `servicos` e `faqs`, sem consultas nem acórdãos. A triagem de 21/12 (estudo do MT, §9) não achou
consultas públicas do MS.

**Como foi feito:** 16 requisições em 24/12/2026 ao `www.sefaz.ms.gov.br`, com um nome de cliente genérico
(`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas, e 1 aperto de mão TLS para ver a cadeia. Foram o
`robots.txt`, a página do TAT, a "Pesquisa de Acórdãos" (as páginas dos 7 anos de 2020 a 2026 e 3 pedidos para
entender a paginação), 2 buscas na legislação e 2 PDFs de resoluções do TAT. As páginas dos anos foram lidas inteiras:
os números do §4 e do §5 são contagens dos 2.826 acórdãos, não de uma amostra. O AuliBot não foi testado neste
endereço, porque o UA dele leva um e-mail que a sessão do Claude não envia; o coletor da `ms` já o usa nas FAQs. Nada
foi gravado em `data/`.

> **TL;DR: fonte aberta e simples, com 2.826 acórdãos de 2020 a 2026 em 7 páginas, uma por ano. O texto é a
> publicação no DOE: cabeçalho, ementa e decisão, sem o relatório e o voto.**
>
> - **Uma página por ano** (`/pesquisa-de-acordaos/?post_id=<id>`, de 1,2 a 2,6 MB) traz o texto de todos os
>   acórdãos do ano, em ordem. A coleta inteira são 8 requisições (~13 MB). Sem login, sem desafio, cadeia TLS
>   completa.
> - **197 em 2020, 603 em 2025 e 606 em 2026**, sem buracos na numeração salvo 2 números. A página do ano continua a
>   crescer até fevereiro do ano seguinte, quando saem no DOE os últimos julgados do ano.
> - **Sem arquivo por acórdão:** o link leva à página do ano. A proposta é ir direto ao acórdão por um fragmento de
>   texto no endereço (D-TATMS-10).
> - **O resultado sobre a cobrança está escrito em 58%:** a manchete da ementa fecha com "EXIGÊNCIA FISCAL
>   PROCEDENTE/IMPROCEDENTE/PROCEDENTE EM PARTE". O resto fecha só no recurso ("RECURSO VOLUNTÁRIO DESPROVIDO"), que
>   lido sem saber quem recorreu inverte a resposta (D-TATMS-6).
> - **17 súmulas vigentes** numa resolução de consolidação, citadas em 109 acórdãos: entram junto (D-TATMS-9).

## 1. Decisões (aprovadas em 24/12/2026)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-TATMS-1** | **Os acórdãos do TAT/MS de 2020 em diante entram na coleção `acordaos` da `ms`, num PR só** (scraper, registry, prompt, aba e MCP), como o CERF/ES. São 2.826. As páginas de 2017 a 2019 (e as de antes, na 2ª página do menu) ficam de fora, como o corte de 2020 dos outros tribunais. | precedente |
| **D-TATMS-2** | **Fonte:** a "Pesquisa de Acórdãos" (`https://www.sefaz.ms.gov.br/pesquisa-de-acordaos/`). A página sem parâmetro traz o menu dos anos (rótulo "Acórdãos TAT 2026" → `post_id=17732`) e o conteúdo do ano corrente; um `GET` por ano de 2020 em diante (`?post_id=<id>`). **Todas as páginas vão à rede em toda rodada** (8 requisições): o ano corrente cresce, o anterior recebe acórdãos até fevereiro, e uma republicação pode cair em qualquer ano. O cache guarda a última cópia de cada página, para o `--usecache`. AuliBot do coletor, 1 s entre pedidos. | medição |
| **D-TATMS-3** | **Identidade = (número, ano) da linha de cabeçalho "ACÓRDÃO n. 001/2026 –"** (o "n." falta em 128). As 3 entradas repetidas na mesma página são cópias idênticas e viram uma (193/2026, 463/2025, 386/2024). Entre duas entradas do mesmo número com textos diferentes, vale a de publicação mais recente, e a rodada avisa: o 328/2023 volta na página de 2025, republicado no DOE de 20/03/2025 com o nome da parte corrigido. | medição |
| **D-TATMS-4** | **Título `Acórdão TAT/MS nº 1/2026`**, sem zeros à esquerda (o site escreve `001/2026` em 2026 e `1/2025` em 2025), como a D-GOCON-4. O "/MS" separa do TAT de SC, que também é "TAT" no registry. O índice da aba lê (2026, 1) sem mudar o `indice.rs`, que ganha o caso de teste. | precedente |
| **D-TATMS-5** | **Entram todos os tipos:** recurso voluntário (1.865), reexame necessário (409), os dois juntos (202), pedido de esclarecimento (181), ato de revisão (121), recurso especial (45) e agravo (3). O tipo e a decisão de 1ª instância vão para o resumo. | medição |
| **D-TATMS-6** | **Resultado por extenso, sobre a cobrança, só quando a manchete o diz:** "EXIGÊNCIA FISCAL PROCEDENTE" vira "cobrança mantida", "IMPROCEDENTE" vira "cobrança cancelada" e "PROCEDENTE EM PARTE" / "PARCIALMENTE PROCEDENTE" vira "cobrança mantida em parte", com o escopo quando a manchete o traz ("na parte recorrida", "na parte reexaminada": 308). São 1.645 de 2.826 (58%). Logo depois vem a decisão de 1ª instância, porque a manchete às vezes fala só da parte recorrida (§5.3). Sem a linha, o resumo não traduz nada e repete a decisão ("pelo conhecimento e desprovimento do recurso voluntário"); "provido" nunca é traduzido sozinho (D-CERF-6). A alternativa, deduzir o resultado da 1ª instância e do recurso, diverge da manchete em 282 dos 1.243 casos em que as duas existem (§5.3). | medição, precedente |
| **D-TATMS-7** | **Texto gravado:** `ementa` = a manchete em maiúsculas depois de "EMENTA:". `## resumo` = a linha do resultado (D-TATMS-6), o tipo do recurso e a decisão de 1ª instância, a votação, a data de publicação no DOE e os parágrafos da ementa, sem LLM, como o CERF e o CCMT. `## corpo` = o cabeçalho (processo, ALIM, recurso, partes, decisão de 1ª instância), a ementa inteira e a decisão ("Vistos, relatados e discutidos… acordam…"). Saem as linhas de publicação no DOE (que vão para o resumo), o local e a data, as assinaturas e a lista de quem tomou parte no julgamento, como no CERF. | medição, precedente |
| **D-TATMS-8** | **Os dados das partes ficam como publicados:** o nome do recorrente (empresa ou pessoa: ~446 nomeiam uma pessoa), a inscrição estadual, o município e os advogados com a OAB (2.014 de 2.826). Nenhum CPF no texto. Precedente: D-CERF-8. **Trocada pela D-TATMS-12 em 26/12/2026.** | precedente |
| **D-TATMS-9** | **As 17 súmulas vigentes do TAT entram na mesma coleção**, lidas da Resolução/TAT/MS nº 8/2022 (consolidação, PDF de 4 páginas, 1 requisição), com o título `Súmula TAT/MS nº 14` e o link para o PDF. As 5 revogadas (5, 6, 8, 9 e 13) ficam de fora. Estão fora do corte de ano, como as do CERF (D-CERF-9). O título não tem ano, e a aba as põe no fim da lista. | medição, precedente |
| **D-TATMS-10** | **`link` = a página do ano com um fragmento de texto que leva ao cabeçalho:** `…/pesquisa-de-acordaos/?post_id=17732#:~:text=AC%C3%93RD%C3%83O%20n.%20001%2F2026`, com o cabeçalho como o site o escreve. Chrome, Edge, Safari 16.1+ e Firefox 131+ rolam até o acórdão; o navegador que não entende o fragmento abre o topo da página, onde a caixa "Buscar no conteúdo" do site acha o número. Em 2.824 de 2.826 a 1ª ocorrência do texto na página é o próprio cabeçalho; nos 2 outros, uma menção anterior ao mesmo número (uma nota de republicação e um pedido de esclarecimento), e o link para nela, num acórdão anterior da mesma página. | medição |
| **D-TATMS-11** | **Registry:** `tribunal = "TAT"`, `tribunal_nome = "Tribunal Administrativo Tributário do Estado de Mato Grosso do Sul"`, `prompt_acordaos = "prompts/ms-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o resultado (D-TATMS-6), o reexame necessário e que só a ementa e a decisão são publicadas. O texto do MCP passa a citar o "TAT em MS". | precedente |
| **D-TATMS-12** | **Os nomes das partes e dos advogados não são gravados** (26/12/2026, a regra do DF, D-TARFDF-9): o cabeçalho diz o papel e o município; a inscrição estadual e os advogados saem; o nome de pessoa no texto vira "[NOME OMITIDO]". A empresa citada no texto e os conselheiros ficam (§11). | user |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Pesquisa de Acórdãos** (`/pesquisa-de-acordaos/?post_id=<id>`) | o texto publicado no DOE de cada acórdão, por ano, de 2007 (2ª página do menu) a 2026 | **a fonte** |
| Página do TAT (`/unidade-administrativa/tribunal-administrativo-tributario/`) | links para a composição, as resoluções, as pautas e a pesquisa | só navegação |
| Legislação, busca "resolução tat" | 8 resoluções do TAT; a nº 8/2022 consolida as súmulas | as súmulas (D-TATMS-9) |
| Pautas de julgamento (`/informativo/pautas-de-julgamentos/`) | as pautas das sessões | fora (§9) |

Nenhum acórdão tem arquivo próprio: os únicos links dentro do conteúdo são os do rodapé do site.

## 3. Acesso

- WordPress (o `link` do cabeçalho aponta a `/wp-json/`), atrás de um Envoy (`x-envoy-upstream-service-time`). Sem
  cookie, sem desafio, sem login. As páginas de 1,2 a 2,6 MB levaram de 0,8 s a 3,4 s.
- TLS 1.2, cadeia completa: `www.sefaz.ms.gov.br` ← Let's Encrypt YR1 ← ISRG Root YR ← ISRG Root X1 (assinatura
  cruzada), verificada sem ajuste. É a mesma família de cadeia do GO (YR2).
- `robots.txt`: `Disallow: /wp-admin/` e mais nada. De todo modo vale a regra geral D-FROTA-ROBOTS.
- **A paginação é do menu, não do conteúdo:** `?paged=2` redireciona (301) para `/page/2/`, que mostra o mesmo
  conteúdo e a 2ª página do menu de anos (2016 a 2007). O conteúdo do ano vem inteiro na 1ª página.

## 4. O acervo

### 4.1 A contagem

| Ano | `post_id` | Página | Acórdãos | Faltam na numeração | Publicados no DOE de… a… |
| --- | --- | --- | --- | --- | --- |
| 2020 | 14934 | 1,19 MB | 197 | — | 28/02/2020 a 18/12/2020 |
| 2021 | 14932 | 1,55 MB | 308 | — | 12/03/2021 a 16/02/2022 |
| 2022 | 14930 | 1,60 MB | 314 | — | 08/03/2022 a 09/02/2023 |
| 2023 | 14928 | 1,80 MB | 391 | — | 09/02/2023 a 24/01/2024 |
| 2024 | 14926 | 1,79 MB | 407 | o 75 | 29/01/2024 a 17/02/2025 |
| 2025 | 14924 | 2,41 MB | 603 | o 348 | 17/02/2025 a 19/12/2025 |
| 2026 | 17732 | 2,64 MB | 606 | — | 30/01/2026 a 18/12/2026 |
| **Total** | | **12,98 MB** | **2.826** | | |

- O número é a ordem no ano, de 1 em diante, e a página segue essa ordem (2 inversões).
- **Da sessão ao DOE vão 28 dias na mediana** (15 no p10, 48 no p90, em 2.655 com as duas datas): os julgados de
  dezembro saem em janeiro e fevereiro do ano seguinte, na página do ano do número. Por isso a página de 2026 vai
  crescer até ~fevereiro de 2027 (D-TATMS-2).
- **Um acórdão aparece em duas páginas:** o 328/2023 está na de 2023 (DOE de 16/11/2023) e de novo na de 2025, entre o
  78 e o 79/2025, republicado em 20/03/2025 com o nome da parte corrigido (D-TATMS-3). É o único fora do ano da página.
- 2017 a 2019 estão na 1ª página do menu (`post_id` 14939, 14941 e 14943) e 2007 a 2016 na 2ª; não foram contados.

### 4.2 Os tipos e as decisões

| Tipo (cabeçalho) | Acórdãos |
| --- | --- |
| Recurso voluntário | 1.865 |
| Reexame necessário (um escrito "REXAME") | 409 |
| Reexame necessário e recurso voluntário | 202 |
| Pedido de esclarecimento (de um acórdão anterior) | 181 |
| Ato submetido ao TAT: Termo de Revisão | 121 |
| Recurso especial | 45 |
| Agravo | 3 |

- **Decisão de 1ª instância** no cabeçalho: procedente 1.199, procedente em parte 863, improcedente 345, nulo 77; os 342
  restantes não a trazem (pedido de esclarecimento, ato de revisão, recurso especial).
- **Votação:** unanimidade 2.518, maioria 274; 34 sem nenhuma das duas palavras (voto de desempate, homologação).
- **A decisão tem 475 redações** diferentes. As mais comuns: "pelo conhecimento e desprovimento do recurso voluntário"
  e "pelo conhecimento parcial do recurso voluntário e, na parte conhecida, pelo seu desprovimento".
- **Desistência tácita:** 337 acórdãos não conhecem o recurso porque o contribuinte pagou ou parcelou o débito depois
  de recorrer; a manchete diz "PAGAMENTO DO DÉBITO FISCAL APÓS A INTERPOSIÇÃO DE RECURSO ADMINISTRATIVO – DESISTÊNCIA
  TÁCITA" ou "PEDIDO DE PARCELAMENTO…".

### 4.3 O que foge do padrão

- **128 cabeçalhos sem o "n."** ("ACÓRDÃO 594/2026 –"), 124 deles em 2026. Uma leitura que exija o "n." perde um em
  cada cinco acórdãos de 2026.
- **O rótulo da ementa:** "EMENTA:" em 2.800, "EMENTA." em 24 e nenhum rótulo em 2 (o 82/2021 e o 170/2020, em que a
  manchete vem logo depois do cabeçalho).
- **A linha de publicação** varia: "PUBLICADO NO DOE n. 12.062, de 30/1/2026, p. 12.", "PUBLICADA…", "PUBLICADO NO
  D.O.E. 10.102 EM 28/2/2020, PÁG. 8/9."; 34 têm também "REPUBLICADO" e 18 "RETIFICADO", com o texto já corrigido.
- **O fim do conteúdo:** depois do último acórdão vem a frase "Nenhum resultado encontrado para essa busca." (da caixa
  de busca da página) e o rodapé do site. Sem cortar ali, o último acórdão de cada ano leva o rodapé junto.

## 5. O documento

### 5.1 A estrutura

Cada acórdão é uma sequência de parágrafos `<p>` no `div.entry-content`, com `<br>` dentro do cabeçalho:

1. **Publicação**, em negrito: "PUBLICADO NO DOE n. …, de …, p. …" (e "REPUBLICADO…" ou "RETIFICADO…").
2. **Cabeçalho**, numa linha: "ACÓRDÃO n. 001/2026 – PROCESSO n. 11/0…/2022 (ALIM n. …) – RECURSO VOLUNTÁRIO n.
   95/2023 – RECORRENTE: (empresa) – I.E. n. … – (município)-MS – ADVOGADOS: (nomes e OAB) – DECISÃO DE 1ª INSTÂNCIA:
   Procedente." No ato de revisão: "ATO SUBMETIDO AO TAT: Termo de Revisão … – Sujeito Passivo: … – ATO DE REVISÃO:
   Procedente em Parte."
3. **Ementa:** "EMENTA:" e a manchete em maiúsculas (os temas separados por " – ", e no fim o desfecho: "EXIGÊNCIA
   FISCAL PROCEDENTE. RECURSO VOLUNTÁRIO DESPROVIDO."), seguida de 1 a 12 parágrafos com a tese em texto corrido
   (dois terços com 1 ou 2).
4. **Decisão:** a linha "ACÓRDÃO" e o parágrafo "Vistos, relatados e discutidos os autos …, acordam os membros do
   Tribunal Administrativo Tributário …, por unanimidade, pelo conhecimento e desprovimento do recurso voluntário …".
5. **Local e data** ("Campo Grande-MS, 26 de janeiro de 2026."; falta em 26), **assinaturas** do presidente e do
   relator, e **"Tomaram parte no julgamento, na sessão de …"** com os conselheiros (em todos menos 1).

O relatório e o voto não são publicados nesta página, nem em outra que se tenha achado.

### 5.2 O tamanho

| Trecho | Mediana | p90 | Máximo |
| --- | --- | --- | --- |
| O acórdão inteiro | 2.303 | 3.792 | 7.811 |
| A manchete | 407 | 822 | 2.052 |
| Os parágrafos da ementa | 722 | 1.747 | 5.294 |

(caracteres). É pouco texto para um resumo por LLM: o resumo montado (D-TATMS-7) leva quase tudo.

### 5.3 O que o resultado quer dizer

- **"Provido" e "desprovido" falam do recurso, e o recurso pode ser de qualquer lado.** No voluntário, quem recorre é
  o contribuinte; no reexame necessário, a decisão de 1ª instância contra a Fazenda sobe de ofício. "Reexame
  necessário desprovido" quer dizer que a cobrança **continua cancelada**. Lido sem saber o tipo, inverte a resposta.
- **A manchete diz o resultado sobre a cobrança em 1.645 de 2.826:** "EXIGÊNCIA FISCAL PROCEDENTE" em 885,
  "IMPROCEDENTE" em 486 e "PROCEDENTE EM PARTE" ou "PARCIALMENTE PROCEDENTE" em 274; 308 deles com o escopo "na parte
  recorrida" ou "na parte reexaminada".
- **A manchete às vezes fala só da parte que subiu.** A 1ª instância julgou procedente em parte, o contribuinte
  recorreu da parte mantida, o TAT negou o recurso, e a manchete diz "EXIGÊNCIA FISCAL PROCEDENTE NA PARTE
  RECORRIDA": a cobrança ficou mantida **em parte**. Deduzir o resultado da 1ª instância e do recurso diverge da
  manchete em 282 dos 1.243 casos em que as duas existem: 211 por esse escopo, 71 em que a manchete diz só
  "PROCEDENTE" do mesmo jeito. Por isso a D-TATMS-6 traduz a manchete como ela está e põe a decisão de 1ª instância ao
  lado, em vez de deduzir.
- **Os outros 1.181** fecham no recurso ("RECURSO VOLUNTÁRIO DESPROVIDO", "PREJUDICADO – NÃO CONHECIMENTO", "PEDIDO DE
  ESCLARECIMENTO… INDEFERIMENTO", "ATO DE REVISÃO HOMOLOGADO") ou numa nulidade, sem dizer a cobrança. O resumo traz
  a decisão como está.

### 5.4 Dados pessoais

- **A parte:** empresa em ~2.140 acórdãos, pessoa em ~446 (em geral produtor rural com inscrição estadual), a
  Fazenda Pública como parte em 229 (reexame, recurso especial); 11 sem parte nomeada.
- **Os advogados**, com o número da OAB, em 2.014.
- **Nenhum CPF** no texto. O número do processo e do ALIM estão no cabeçalho.
- Os conselheiros (nome e cargo) aparecem nas assinaturas e no "Tomaram parte", que saem do corpo (D-TATMS-7).

### 5.5 As súmulas

A Resolução/TAT/MS nº 8/2022 (DOE de 13/09/2022, retificada em 28/09/2022) consolida 22 súmulas, das quais 5 estão
revogadas. Cada uma tem o enunciado e a "Referência" (a lei e os acórdãos que a originaram). Os acórdãos de 2020 em
diante citam 12 delas, 109 vezes; a 14 (motivação do ALIM) sozinha em 57 e a 22 em 22. As outras 7 resoluções da busca
tratam das câmaras, das sessões e do julgamento em lote (a nº 21/2026); nenhuma cria súmula depois de 2022, e os
acórdãos não citam súmula acima da 22.

## 6. Encaixe no Auli

- **Sem `Kind` novo, sem leitor novo no kit.** O texto vem do HTML, pelo `kit::html::html_para_texto` sobre o
  `div.entry-content`, e as súmulas pelo `kit::pdf` (poppler, como as FAQs do PI e da BA).
- **Um coletor novo na `ms`:** `auli-scraper-ms acordaos` (`acordaos.rs`), fora do `all`, um `.md` por acórdão em
  `data/ms/docs/acordaos/`, com o `## resumo` já montado: sem sinopse por LLM.
- **Registry, prompt, aba e MCP** como o CERF (D-TATMS-11); o `entities.ts` regerado; o caso `Acórdão TAT/MS nº
  1/2026` → (2026, 1) no teste do `indice.rs`.
- **Pipeline:** `auli-scraper-ms acordaos` → `scripts/build-packs.sh ms acordaos` → restart e deploy.

## 7. Plano

1. **PR do `auli-scraper-ms acordaos`** (D-TATMS-1..11): a leitura do menu de anos, das páginas e da resolução das
   súmulas; a identidade, o resultado e o texto; o registry, o prompt, a aba e o MCP. Testes com acórdãos pequenos
   tirados das páginas, com nomes e números trocados por fictícios; os defeitos reintroduzidos de propósito, um por
   regra.
2. **Validação sem rede** sobre as 7 páginas e o PDF desta medição: 2.826 acórdãos + 17 súmulas, nenhum fora; a
   rodada seguinte não grava nada.
3. **Depois do merge:** a 1ª coleta com o AuliBot (8 requisições, menos de 1 min), o pack, o restart e o deploy pelo
   mantenedor, e os manuais (o TAT/MS na tabela dos tribunais).

## 8. Riscos e pendências

- **O `.md` gravado não é regravado** (como em toda a frota): um acórdão republicado depois da coleta fica com o texto
  antigo. Hoje são 52 republicações ou retificações em 2.826, quase sempre logo depois da 1ª publicação; a do 328/2023 veio
  16 meses depois, em outra página (D-TATMS-3). A rodada
  pode avisar quando a linha de publicação de um acórdão já gravado mudar; fica para medir na 2ª coleta.
- **A página única cresce:** 2,6 MB em 2026, com 606 acórdãos. Se o site passar a paginar o conteúdo, o coletor quebra
  em vez de perder acórdãos: uma página de ano com menos acórdãos que o maior número dela é erro.
- **O fragmento de texto (D-TATMS-10)** depende do navegador e do texto exato do cabeçalho; se o site mudar a grafia
  ("n." ↔ "nº"), o link abre o topo da página, sem quebrar.
- **Os números que faltam** (75/2024 e 348/2025) não foram publicados; não há o que coletar.

## 9. Achados laterais (fora do escopo)

- **Acórdãos de 2007 a 2019** na mesma pesquisa, com o mesmo formato, para o caso de o corte de 2020 mudar.
- **As pautas de julgamento** (`/informativo/pautas-de-julgamentos/`) e a **composição do TAT**.
- **As resoluções do TAT** (regimento das câmaras, julgamento em lote, sessões) na busca da legislação.

## 10. Implementação (24/12/2026)

O `auli-scraper-ms acordaos` (`acordaos.rs`) segue o §3 e as decisões do §1. Nenhum pedido novo ao site: o leitor foi
escrito e conferido sobre as 7 páginas e o PDF desta medição.

Rodado sem rede sobre elas: **2.826 acórdãos e 17 súmulas**, as 3 cópias iguais juntadas, o 328/2023 com a versão da
página de 2025 (publicada em 20/03/2025) e o aviso; a rodada seguinte não grava nada. O texto mostrou o que a medição
do §4 e do §5 tinha contado de outro jeito:

- **Os tipos (D-TATMS-5):** 178 pedidos de esclarecimento e 48 recursos especiais, e não 181 e 45. O cabeçalho escreve
  o especial também como "RECURSO: Especial n. 14/2025" e "RECURSOS ESPECIAIS n. 1/2025 e n. 2/2025", e a contagem do
  estudo tinha posto 3 deles entre os pedidos de esclarecimento.
- **O resultado (D-TATMS-6):** a manchete escreve também "EXIGÊNCIA FISCAL INTEGRALMENTE PROCEDENTE",
  "INTEGRALMENTE IMPROCEDENTE", "PARCIALMENTE IMPROCEDENTE" e "IMPROCEDENTE EM PARTE" (12 vezes), que dizem a mesma
  coisa com outras palavras e são traduzidos do mesmo jeito. São **1.652** acórdãos com o resultado por extenso
  (58%): 888 com a cobrança mantida, 485 cancelada e 279 mantida em parte, pelo 1º resultado da manchete. A manchete
  traz **mais de um resultado em 34** (a parte recorrida e a reexaminada, ou duas infrações): o resumo traz todos, na
  ordem, cada um com o escopo como está escrito ("na parte recorrida", "nessa parte", "quanto à parte recorrida").
  Os outros 1.174 começam por "Decisão:" e repetem a decisão depois da votação.
- **A votação:** a decisão escreve também "à unanimidade" e "por unanimidade de votos". Com elas, só 5 acórdãos ficam
  sem a votação, e não 34, como os que convertem o julgamento em diligência.
- **A data de publicação:** o dia 1 vem como "1º/9/2021" em 67 linhas de publicação. Com isso, todos os 2.826 têm a
  data.
- **A decisão de 1ª instância:** 11 cabeçalhos não têm o campo (o agravo, alguns atos de revisão, um "DECISÃO:" sem a
  instância); o resumo fica sem ela.

A guarda da página que perde acórdãos (§8) aceita até 5 números faltando na página de um ano, porque em 2024 e em 2025
falta um (o 75 e o 348), que não saiu no DOE. A página vazia é problema, menos a do ano mais novo, que o site pode abrir
em janeiro antes da 1ª publicação. O menu mostra 10 anos por página: em 2030 o 2020 passa para a 2ª, e a rodada para,
porque o menu não traz um dos anos de 2020 em diante.

Testes: 7 acórdãos reais (o comum, o reexame com o cabeçalho sem "n.", o pedido de esclarecimento, o ato de revisão,
a manchete com dois resultados, o cabeçalho em duas linhas e a manchete sem o rótulo), com os nomes das partes, dos
advogados e dos conselheiros e os números do processo, do ALIM, da inscrição e da OAB trocados por fictícios; o menu;
o PDF das súmulas até a 9; e as guardas da rodada. 24 testes; 39 defeitos reintroduzidos de propósito, todos pegos.

## 11. Os nomes das partes (26/12/2026)

O mantenedor estendeu ao MS a regra do DF, e a D-TATMS-12 tomou o lugar da D-TATMS-8. O coletor usa o `kit::pessoais`, como
o DF, SE e PI, sobre um leitor do cabeçalho do TAT, que é um parágrafo só:

- **O campo da parte diz o papel,** para empresa e para pessoa: "RECORRENTE: o contribuinte – Campo Grande-MS". São oito
  rótulos ("RECORRENTE", "RECORRIDA(O)", "INTERESSADOS", "Sujeito Passivo", "CONTRIBUINTE", "AGRAVANTE", "REQUERENTE" e
  "CORRESPONSÁVEL/RECORRENTE", que vira "o responsável solidário"), e num cabeçalho a parte vem sem rótulo nenhum. O Estado
  fica como publicado: "Fazenda Pública Estadual (Representante da Procuradoria Geral do Estado)", "Órgão Julgador de 2ª
  Instância".
- **Saem** os advogados com a OAB, com ou sem o rótulo, e a inscrição estadual (e o único CNPJ), porque ela leva ao nome. O
  município fica.
- **Quem recorre contra o contribuinte em nome próprio** vira "[NOME OMITIDO]" (2 cabeçalhos): chamar de "o contribuinte"
  inverteria os lados, e o cabeçalho não diz quem é.
- **No texto,** sai a pessoa que é parte ou que a decisão nomeia ao julgar mais de um recurso ("do recurso voluntário
  interposto por…", "relativos a…"). Ficam a empresa e os conselheiros do voto e da votação.
- **O resultado, o título, o número, as datas e as votações não mudam:** o tipo do recurso e a decisão de 1ª instância são
  lidos do cabeçalho publicado, antes de os nomes saírem.
- **O que não se reconhece para a rodada:** o cabeçalho sem nenhuma parte, ou com um trecho desconhecido antes dela, que
  pode ser um nome (um rótulo novo, por exemplo).

**A rodada sem rede, comparada documento por documento com o acervo em produção:** 2.843 documentos com os mesmos nomes de
arquivo, 18 iguais (as 17 súmulas e 1 acórdão entre dois órgãos do Estado) e 2.825 diferentes. Nenhum título, ementa, link
ou resumo mudou.

| O que mudou | Acórdãos |
| --- | --- |
| O papel no lugar do nome, no cabeçalho | 2.825 |
| A inscrição estadual saiu | 2.821 |
| Os advogados saíram | 2.018 (2 sem o rótulo) |
| Nome de pessoa na decisão | 4 (9 trechos) |

**O que ficou à vista.** A busca dos nomes que saíram, em todos os documentos novos, não acha nenhuma parte nem advogado. Os
nomes que restam são de 30 conselheiros, em 303 acórdãos. Não há CPF, placa, e-mail, telefone nem número da OAB. O link abre
a página do TAT, que publica os nomes.

**O acervo já gravado não se corrige sozinho:** a rodada não regrava um `.md` que existe. Para valer em produção, a pasta
`data/ms/docs/acordaos` é refeita com `--usecache`, e depois vem o `scripts/build-packs.sh ms acordaos`.

Três testes novos, com nomes fictícios, cobrem as formas do cabeçalho, os acórdãos de exemplo e o texto; 47 defeitos
reintroduzidos de propósito, e mais 34 na revisão, todos pegos.
