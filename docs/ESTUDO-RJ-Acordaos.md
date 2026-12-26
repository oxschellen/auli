# ESTUDO — Acórdãos do Conselho de Contribuintes do Rio de Janeiro (coleção `acordaos` da entidade `rj`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, salvo a dos nomes; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar.
**Órgão:** o CCERJ (Conselho de Contribuintes do Estado do Rio de Janeiro) julga em 2ª instância os autos de infração da
SEFAZ-RJ, com as Câmaras (quatro até 2026, e uma Quinta que aparece em outubro de 2026) e o Conselho Pleno, acima delas.
A 1ª instância é a Junta de Revisão Fiscal. Faz no RJ o papel do TARF no RS e no DF, do TAT em SC e no MS, do CCRF no
PR, do TIT em SP, do CCMG em MG, do TATE em PE, do CCMT em MT, do CERF no ES e do CONSEF na BA.
**Hoje a `rj` tem** `servicos`, `faqs` e `consultas`, sem acórdãos.

**Como foi feito:** 287 requisições ao `www.ioerj.com.br` em 24 e 25/12/2026, com um nome de cliente genérico
(`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas. Foram o calendário das edições, a busca do Diário
Oficial mês a mês de 2020 a 2026 e as páginas de **31 datas, 4 ou mais por ano** (28 sorteadas e 3 escolhidas: a
primeira, a última e a de 11/12/2026; 56 páginas em PDF, 20 MB). Os números do §4.2 e do §5 vêm dos **430 recursos**
lidos nessas páginas, com 498 números de acórdão. O portal da SEFAZ-RJ não foi tocado neste estudo: a triagem de 24/12
já o tinha encontrado atrás da página de bloqueio. O AuliBot não foi testado no `ioerj.com.br`, porque o UA dele leva um
e-mail que a sessão do Claude não envia. Nada foi gravado em `data/`.

> **TL;DR: dá para ter os acórdãos do CCERJ pelo Diário Oficial, que é aberto e traz o número, a decisão e a ementa de
> cada um. O portal do Conselho, com o texto inteiro, segue atrás do firewall.**
>
> - **São cerca de 14 mil acórdãos de 2020 a 2026 (estimativa), ~2.000 por ano**, e não os 2.500 a 3.000 da triagem.
>   Cada câmara tem a **própria numeração**, na mesma faixa das outras: o nº 20.558 existe na 3ª Câmara (2024) e na 4ª
>   (2025). O número sozinho não identifica o acórdão (D-CCERJ-3).
> - **O texto sai limpo das colunas:** 426 dos 430 recursos têm o número, a decisão, a ementa e a data da sessão; os 4
>   que faltam são da redação do Diário, não do corte.
> - **A busca do próprio Diário dá a lista:** a data, a página e o número de cada matéria, mês a mês. A coleta inteira são
>   ~2.600 requisições, ~1 h e ~0,5 GB de PDF (estimativa), uma vez só.
> - **37% das ementas não dizem nada** além de "confirmada a decisão do julgador de Primeira Instância". A proposta é
>   deixá-las de fora (D-CCERJ-5): sobram ~9 mil.
> - **Recomendação:** implementar, começando por um ano para conferir o volume e o corte antes da coleta inteira.

## 1. Decisões (propostas)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CCERJ-1** | **Os acórdãos do CCERJ das sessões de 2020 em diante entram na coleção `acordaos` da `rj`, lidos do Diário Oficial (DOERJ, Parte I)**, num PR só (scraper, registry, prompt, aba e MCP). Só a 2ª instância: a Junta de Revisão Fiscal fica de fora, como nos outros tribunais. São ~14 mil (estimativa, §4.1). O corte é pela data da sessão: 6 dos 430 da amostra são de sessões de 2019 publicadas em 2020 e 2021. | medição, precedente |
| **D-CCERJ-2** | **Rota: a busca do Diário, mês a mês → as edições e as páginas que ela aponta.** Duas consultas por mês com o nome do órgão, uma com "acórdão" e outra com "ementa": nas 20 matérias de decisão que começam e acabam na mesma coluna, a primeira acha 19 e a segunda traz a que falta (§4.3). **Sem filtrar pelo tipo:** o Diário classifica algumas decisões como "Aviso" ou "Pauta". A lista de matérias da busca serve também ao corte: é por ela que se reconhece a caixa de outro órgão no meio de uma matéria do Conselho (§5.1). A alternativa, abrir as 1.710 edições pelo Sumário do visor, custa o dobro ou mais e fica como conferência de um ano. | medição |
| **D-CCERJ-3** | **Identidade = (câmara, número).** Cada câmara e o Pleno têm uma série própria, e as quatro câmaras andam na mesma faixa (17.700 a 21.330). Nos 498 números da amostra há 497 pares diferentes. O repetido são **dois recursos diferentes** da 2ª Câmara com o mesmo nº 18.200, na mesma matéria: erro do Diário. Por isso, o mesmo par com o mesmo recurso é republicação e vale a mais recente; com recurso diferente, entram os dois, o segundo com o nº do recurso no título, e a rodada avisa. | medição |
| **D-CCERJ-4** | **Título `Acórdão CCERJ 4ª Câmara nº 20.368/2025`, e `Acórdão CCERJ Pleno nº 12.307/2026`.** O número oficial não tem ano; o do título é o da sessão, que está em 430 de 430. Sem o ano, o índice da aba não lê "nº 20.946" e lê "nº 20946" como o 946 de 2020 (testado com uma cópia do `chave_cronologica`); com ele, lê (2025, 20368) sem mudar o `indice.rs`. A série nova ("5C-2026-00017") vira `Acórdão CCERJ 5ª Câmara nº 17/2026`, com o número como publicado no corpo. | medição, precedente |
| **D-CCERJ-5** | **Ficam de fora os acórdãos cuja ementa só confirma a 1ª instância** ("Confirmada a decisão do julgador de Primeira Instância, pelos seus próprios motivos e fundamentos."): 159 de 428 (37%), 126 deles em recurso de ofício. Não trazem tese nem matéria, e ~5 mil textos quase iguais atrapalham a busca. A rodada conta quantos deixou. Sobram ~9 mil. **Muda o precedente:** o MS grava todos (D-TATMS-5). A alternativa é gravar todos aqui também. | **a decidir** |
| **D-CCERJ-6** | **O resultado sobre a cobrança só quando a ementa o diz:** "Auto de infração PROCEDENTE" vira "cobrança mantida", "IMPROCEDENTE" ou "NULO" vira "cobrança cancelada", "PARCIALMENTE PROCEDENTE" vira "cobrança mantida em parte". São 133 de 428 (31%). No resto, o resumo repete a decisão com o tipo do recurso ao lado e não traduz "provido" nem "desprovido" (D-CERF-6 e D-TATMS-6): no recurso de ofício, "desprovido" deixa de pé a decisão contra a Fazenda. | medição, precedente |
| **D-CCERJ-7** | **Texto gravado:** `ementa` = o texto depois de "EMENTA:". `## resumo` = a linha do resultado, o tipo do recurso (de ofício, do contribuinte, da Fazenda), a câmara, a sessão, a votação e a data do Diário, sem LLM. `## corpo` = o recurso, o processo, a decisão, o número e a ementa. Saem o relator, o representante da Fazenda e a nota de rodapé da matéria. O texto inteiro do acórdão não é publicado no Diário. | medição, precedente |
| **D-CCERJ-8** | **Os nomes das partes não são gravados:** viram "o contribuinte" ou "a Fazenda Estadual", como na D-TARFDF-9. O Diário traz o nome no cabeçalho de cada recurso; em 361 de 430 ele tem marca de empresa e em 32 (7%) não tem, em geral pessoa. Os 28 recursos do ITD, o imposto sobre herança e doação, tratam de famílias. CPF, CNPJ e número da OAB: nenhum. | **aprovada pelo mantenedor em 25/12/2026** |
| **D-CCERJ-9** | **`link` = o visor do Diário aberto na página da matéria** (`mostra_edicao.php?session=<edição>&p=<página>`), a forma para a qual o próprio site redireciona. Não há arquivo por acórdão. | medição |
| **D-CCERJ-10** | **Registry:** `tribunal = "CCERJ"`, `tribunal_nome = "Conselho de Contribuintes do Estado do Rio de Janeiro"`, `prompt_acordaos = "prompts/rj-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o recurso de ofício, o resultado (D-CCERJ-6) e que só a decisão e a ementa são publicadas. | precedente |
| **D-CCERJ-11** | **O portal do Conselho fica de fora, e a D-RJ-WAF não se estende a ele agora** (§3.2). O Diário não precisa de navegador. Se o mantenedor quiser o texto inteiro, o primeiro passo é uma sonda de uma página, com decisão própria. | precedente, **a decidir** |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Diário Oficial do RJ, Parte I** (`www.ioerj.com.br`) | as decisões de cada sessão, com recurso, processo, decisão, número e ementa; edições de 2020 a 23/12/2026 | **a fonte** |
| Busca do Diário (`busca_do.php`) | a matéria, a página, o tipo e um trecho; até 100 por consulta | **a lista** (D-CCERJ-2) |
| Portal do Conselho (`portal.fazenda.rj.gov.br/conselho-de-contribuintes/`) | segundo o Diário, o acórdão inteiro em dois dias úteis; pautas e súmulas, por resultados de busca na web | bloqueado (§3.2) |
| Planilhas da Junta de Revisão Fiscal (`portal2.`) | decisões da 1ª instância por ano, por resultados de busca na web | fora: 1ª instância, e atrás do mesmo bloqueio |

## 3. Acesso

### 3.1 O Diário Oficial

- Sem login, sem captcha, atrás da Cloudflare, que serviu todas as 287 requisições. O `robots.txt` libera tudo, menos
  três endereços que não interessam.
- **O calendário** (`do_seleciona_data.php`, 1,6 MB) traz o link de cada data: 1.710 de 2020 em diante, a última em
  23/12/2026. Cada data leva à lista das partes da edição, e a Parte I ao visor.
- **O visor** traz o Sumário (cada título com a sua página) e o identificador da edição. O botão "baixar" do próprio
  visor monta o endereço da página com esse identificador, uma letra e o número da página: `mostra_edicao.php?k=…7`
  devolve a página 7 num PDF. O identificador é da edição, igual para qualquer visitante, e não uma credencial.
- **O PDF da página** tem texto digital em 56 de 56, com 352 KB na média.
- **A busca** aceita data e texto exato e mostra no máximo 100 resultados; não achei a segunda página. Mês a mês nenhuma
  consulta chegou ao limite.

### 3.2 O portal do Conselho e a D-RJ-WAF

O portal responde 200 com a página "IP bloqueado" de 1.605 bytes, em toda a família `fazenda.rj.gov.br`. A exceção do
navegador headless (D-RJ-WAF, item 4 do [auli_scraper_pendências.md](auli_scraper_pendências.md)) foi aprovada uso a
uso: o catálogo, a sonda, três páginas de FAQ, o índice das consultas e os PDFs delas.

- **O que ela já permite:** nada do Conselho. O comando `auli-scraper-rj sonda <URL>` abriria uma página, mas cada uso
  novo até hoje teve decisão própria, e quem roda é o mantenedor.
- **O que uma extensão permitiria:** ver se existe uma lista dos acórdãos por ano e se os PDFs têm texto. Bastariam 2
  páginas.
- **O que ela não permitiria:** resolver captcha, se o portal passar a pedir, nem contornar o bloqueio quando ele vier
  de dentro do navegador. Foi o que houve em 12/12, depois de ~550 PDFs das consultas. Os ~14 mil acórdãos são 25 vezes
  isso: a coleta do acervo inteiro por ali não é realista. No máximo os novos de cada mês (~170).

## 4. O acervo

### 4.1 Quantos são

Cada câmara numera os seus acórdãos em ordem, na mesma faixa das outras. A estimativa é a reta entre a data da sessão e
o número, câmara a câmara, de 01/01/2020 a 18/12/2026:

| Série | Números na amostra | Menor e maior vistos | Por ano (estimativa) | 2020 a 2026 (estimativa) |
| --- | --- | --- | --- | --- |
| 1ª Câmara | 82 | 18.486 a 20.963 | 405 | 2.819 |
| 2ª Câmara | 135 | 17.707 a 20.701 | 408 | 2.846 |
| 3ª Câmara | 53 | 18.341 a 21.201 | 397 | 2.765 |
| 4ª Câmara | 104 | 18.014 a 21.125 | 446 | 3.107 |
| Conselho Pleno | 107 | 9.853 a 12.307 | 361 | 2.516 |
| 5ª Câmara (série nova) | 17 | 5C-2026-00008 a 00037 | — | ~40 |
| **Total** | **498** | | **~2.000** | **~14.100** |

- **Uma segunda conta, independente, dá a mesma ordem:** a busca mostra 2.119 matérias de decisão do Conselho em 856
  datas, e as 61 delas que caíram na amostra têm 397 recursos (6,5 cada). São ~13.800 recursos, com 1,16 número cada.
- **A busca do Diário confirma as séries.** De 8 números sorteados na faixa que as quatro câmaras já passaram, 6
  aparecem nas quatro e 2 em três (30 de 32), sempre na mesma ordem: a 3ª Câmara primeiro, a 2ª por último. Dos 5
  sorteados do Pleno, 4 aparecem.
- **A triagem estimou 2.500 a 3.000** porque leu os números das câmaras como uma série só.
- Dois números maiores que os da amostra já saíram: o 21.330 da 3ª Câmara (21/10/2026) e o 12.360 do Pleno (08/12/2026).

### 4.2 A sessão e a publicação

- Da sessão ao Diário vão **52 dias na mediana** (10 no p10, 160 no p90, 1.016 no máximo; 7 de 430 passam de um ano). Um
  acórdão de 2024 pode sair em 2026: a atualização lê as edições novas, e não a numeração.
- A matéria mais recente achada é a de 18/12/2026, com sessões até 15/12/2026.
- De abril a junho de 2020 não há nenhuma matéria do Conselho, nos meses em que a pandemia parou as sessões.

### 4.3 O que a busca acha

- **Pela matéria:** 20 decisões da amostra começam e fecham na mesma coluna, onde o "Id" não deixa dúvida. A busca mensal
  por "Conselho de Contribuintes" e "acórdão" traz 19; a outra, de 07/01/2020, veio na busca com "ementa".
- **Pelo número:** dos 37 acórdãos que os números sorteados deviam mostrar (§4.1), a busca acha 34 (92%). Os 3 que faltam
  podem não ter saído, ou ter saído com outra grafia; não dá para saber daqui.
- **Pelo tipo:** 2 desses 34 estão em matérias do tipo "Aviso", e uma matéria da 2ª Câmara com decisão é do tipo "Pauta".
- **O Sumário do visor** aponta a página do Conselho nas 5 edições em que o abri (2020, 2022, 2024, 2025 e 2026). Serve de
  conferência independente da busca.

## 5. O documento

### 5.1 A página e o corte

A página tem três colunas, com início em torno de x = 50, 290 e 530 pontos. O corte lê o `pdftotext -bbox-layout`, põe
cada linha na sua coluna, parte pelas palavras a linha que atravessa duas, segue de uma coluna (e de uma página) para a
seguinte e fecha a matéria no "Id: 2777777" que o Diário imprime no fim.

**A armadilha é a caixa de outro órgão:** o Diário encaixa matérias pequenas no alto de uma coluna, no meio de uma matéria
do Conselho que vem da coluna anterior. Quem fecha a matéria no primeiro "Id" que encontra corta o Conselho ali e perde o
resto. Aconteceu 37 vezes nas 56 páginas (contando as pautas), e um primeiro corte, mais simples, errou por isso. O
remédio é a lista da busca: o "Id" que não está nela fecha a caixa, e não a matéria do Conselho.

Com isso saíram 64 matérias, 60 delas com os 430 recursos. Das outras 4, 3 são correções e 1 tem um recurso que esta
leitura não pegou, porque o Diário o marca com asterisco ("*Recurso nº"): o coletor tem de aceitar a marca. Procurei nas
428 ementas o cabeçalho, o "Id:" e o começo de outras matérias, e não achei nenhum.

### 5.2 A matéria

1. **Cabeçalho:** "SECRETARIA DE ESTADO DE FAZENDA / CONSELHO DE CONTRIBUINTES / QUARTA CÂMARA / Decisões proferidas na
   Sessão Ordinária do dia …". Uma matéria pode ter mais de uma sessão.
2. **Cada recurso**, num parágrafo: "Recurso nº 77.777 - Processo nº E-04/… - Recorrente: … - Recorrida: … -
   Relator: … - DECISÃO: Por unanimidade de votos, foi negado provimento ao recurso … - Acórdão nº 18.888 -
   EMENTA: ICMS - …".
3. **A nota final:** as decisões publicadas "não produzem efeitos jurídicos de ciência do ato", e os acórdãos vão ao
   portal do Conselho em dois dias úteis.
4. **Às vezes, uma correção** de matéria anterior ("Onde se lê: … Leia-se: …"), em 3 das matérias da amostra.

Os 4 recursos incompletos: 1 sem número, 1 com a decisão sem o rótulo, 1 sem o rótulo da ementa e 1 com a ementa em
branco. **20 recursos trazem mais de um número** (até 24), quando um julgamento resolve vários processos: cada número
vira um acórdão, com o mesmo texto.

### 5.3 O tamanho e o que dizem

| Trecho | Mediana | p90 | Máximo |
| --- | --- | --- | --- |
| O recurso inteiro | 809 | 1.786 | 3.804 |
| A ementa | 406 | 1.181 | 3.140 |

(caracteres)

- **Quem recorre:** o contribuinte em 225, o recurso de ofício em 145, a Fazenda em 51, os dois em 8, 1 não lido.
- **Votação:** unanimidade 354, maioria 46, voto de qualidade 28, 2 sem a palavra.
- **Imposto na ementa:** ICMS em 350 e ITD em 27; os outros não o nomeiam ou tratam do processo.
- **O desfecho do recurso** está em maiúsculas na ementa em 356 de 428; o da cobrança, em 133: procedente 75,
  improcedente 29, em parte 18, nulo 11.
- **As grafias do número:** "20.558" e "20558" (em 2022, 2025 e 2026), "10 922" com espaço, "2C-2024-19.889" com um
  prefixo que não abre série nova (é o 19.889 da 2ª Câmara) e "200684", um erro (a sequência pede 20.684). Um número
  fora da faixa da câmara é aviso.

## 6. Encaixe no Auli

- **Sem `Kind` novo.** O `kit::pdf` já lê duas colunas pelo `pdftotext -bbox-layout` (`texto_em_duas_colunas`); falta a
  versão de três colunas, com a linha que atravessa duas.
- **Um coletor novo na `rj`:** `auli-scraper-rj acordaos`, fora do `all`, um `.md` por acórdão em
  `data/rj/docs/acordaos/`, com o `## resumo` já montado: sem sinopse por LLM. Não passa pelo Chromium: o host é outro.
- **Cache:** o texto com as posições de cada página (~0,35 MB) e as listas da busca. As edições não mudam depois de publicadas,
  então a rodada só pede as datas novas.
- **Pipeline:** `auli-scraper-rj acordaos` → `scripts/build-packs.sh rj acordaos` → restart e deploy.

## 7. Plano

1. **Mantenedor:** as D-CCERJ-5, 8 e 11.
2. **PR do `auli-scraper-rj acordaos`:** o corte com testes sobre páginas pequenas, com nomes e números fictícios; os
   defeitos reintroduzidos de propósito, um por regra. Validação sem rede sobre as 56 páginas desta medição: 430
   recursos.
3. **Uma rodada de um ano (2025, 134 datas):** ~400 requisições, ~10 min. O critério é a sequência de cada câmara: o
   total deve ficar perto de 2.000, e os números que faltam vão para uma lista. Se faltarem muitos, abrir pelo Sumário as
   edições do ano que a busca não apontou.
4. **O resto do acervo:** ~2.600 requisições no total, ~1 h, ~0,5 GB de PDF baixado (estimativa: 168 buscas, 1 pedido para
   cada uma das 856 datas e 1,8 página por data). Depois o pack e a atualização mensal, ~40 requisições.

## 8. Riscos e pendências

- **O volume é estimado.** A sequência por câmara dá a conferência: se a coleta de 2025 trouxer menos de 80% dos números
  da faixa, a rota tem um furo.
- **Só a ementa:** o Diário não publica o voto. O chat responde com a tese e o desfecho, e manda ao portal para o texto.
- **As correções** ("Onde se lê… Leia-se…") mudam um acórdão já publicado: a leitura não pode tomar esse trecho por um
  recurso novo, e a rodada avisa. Corrigir o `.md` à mão, enquanto forem poucas.
- **O endereço da página** é montado pelo JavaScript do visor. Se o site mudar o visor, a rodada para com erro.
- **O link** (D-CCERJ-9) não foi aberto num navegador; conferir antes do PR.
- **O corte depende da lista da busca.** Uma matéria do Conselho que a busca não traga seria tomada por caixa de outro
  órgão e sumiria sem aviso. O PR precisa de um aviso: página com o cabeçalho do Conselho cujo "Id" não está na lista.

## 9. Achados laterais (fora do escopo)

- **As pautas de julgamento** saem no mesmo Diário, com o mesmo formato.
- **O Diário traz também a Junta de Revisão Fiscal e a legislação da SEFAZ-RJ**, cujo site está bloqueado.
- **As súmulas do CCERJ** aparecem em resultados de busca na web, numa página do portal bloqueado. Podem ter saído no
  Diário; não procurei.
