# ESTUDO — Acórdãos do TARF e soluções de consulta do Maranhão (coleções `acordaos` e `consultas` da entidade `ma`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, salvo a dos nomes
(D-TARFMA-9), que o mantenedor aprovou no mesmo dia. Ele pediu para seguir sem perguntas, e a implementação (§10) adota as
outras até ele revisar. O §1 já está corrigido pelo que ela mostrou.
**Órgãos:** o TARF/MA (Tribunal Administrativo de Recursos Fiscais), da SEFAZ-MA, julga em 2ª instância os recursos
contra os autos de infração e as notificações de lançamento, em três Câmaras Julgadoras e no Tribunal Pleno. Faz no MA
o papel do TARF no RS e no DF, do TAT em SC e no MS, do CCRF no PR, do TIT em SP, do CCMG em MG, do TATE em PE, do CCMT
em MT, do CERF no ES e do CONSEF na BA. As consultas dos contribuintes são respondidas pelo Corpo Técnico para a
Tributação (CEGAT/COTET), com uma **solução de consulta** numerada por ano. Faz o papel da COPAT em SC e da GEOT em GO.
**Hoje a `ma` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** 245 requisições ao `www.diariooficial.ma.gov.br` (o Diário Oficial do Estado), em 25/12/2026: 35
buscas, 206 downloads de edições e 4 de navegação. Foram feitas com um nome de cliente genérico (`estudo-probe/1.0`),
uma por vez e com 1 s ou mais entre elas. A triagem de 24/12 já tinha aberto a busca e algumas edições. **Lido inteiro,
por programa:** as 203 edições de 2020 a 2026 em que a busca acha um acórdão do TARF, e as 7 com soluções de consulta. Os
números do §4 e do §5 são contagens dos 2.591 acórdãos e das 65 soluções, não de uma amostra; a olho foram lidos cerca
de 15 textos. O portal da SEFAZ-MA não foi consultado: a API dele pede a credencial anônima que a própria página traz,
e a sessão do Claude não usa credencial tirada do código de um site. O AuliBot não foi testado no Diário, porque o UA
dele leva um e-mail que a sessão não envia. Nada foi gravado em `data/`.

> **TL;DR: as duas coleções saem do Diário Oficial do Maranhão, em texto, e estão prontas para implementar: 2.590
> acórdãos de 2020 a 2026 e 65 soluções de consulta de 2023 a 2025.**
>
> - **A busca do Diário acha as edições.** A frase "ACORDAM os membros do Tribunal Administrativo de Recursos Fiscais",
>   um ano por vez, devolve 203 edições. São 7 pedidos, sem login e sem captcha.
> - **O recorte sai inteiro nos 2.590:** cabeçalho, ementa, fundamento, decisão e data. A numeração confirma que quase
>   nada se perde: faltam 6 números em sete anos.
> - **A 1ª coleta são 243 requisições, ~415 MB e ~14 min**, as duas coleções. O coletor guarda só o texto. Depois, ~4
>   edições por mês.
> - **É o acórdão como sai no Diário**, curto (1.374 caracteres na mediana), sem o relatório e o voto.
> - **O resultado sobre a cobrança está escrito em 45%**, mas em 82% dos de 2025 e em 98% dos de 2026 (D-TARFMA-6).
> - **As consultas são poucas:** o Diário só publica o texto a partir de 2023, em lotes. De 2020 a 2022 há só
>   intimações, sem a resposta.

## 1. Decisões (propostas)

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-TARFMA-1** | **Os acórdãos do TARF/MA de 2020 em diante entram na coleção `acordaos` da `ma`.** São 2.590. Ficam de fora os 50 números de 2019 que o Diário publicou depois da virada do ano, como o corte de 2020 dos outros tribunais. | medição, precedente |
| **D-TARFMA-2** | **Fonte: o Diário Oficial do Estado, caderno do Executivo.** `GET /ajax.busca.php?termo="ACORDAM os membros do Tribunal Administrativo de Recursos Fiscais"&datai=AAAA-01-01&dataf=AAAA-12-31`, um pedido por ano, devolve em JSON o código das edições (`EX20261222`). Cada edição vem de `GET /download.php?arqv=1&arq=<código>`. As 7 buscas vão sempre à rede; a edição baixada não muda e fica no cache como texto. AuliBot, 1 s entre pedidos. | medição |
| **D-TARFMA-3** | **Identidade = (série, número, ano).** O número de seis algarismos já separa as séries: `000050/2026-TARF-PAF-e` é do processo eletrônico, `600001/2026-TARF` é do processo em papel, e o 1º algarismo repete o fim do ano. À parte há os 9 "Dossiê Anterior", numerados `001/2022`: 8 teriam o mesmo título de um acórdão comum quando os zeros caem, e por isso o dossiê entra na identidade e no título. Os 11 primeiros de 2022 do processo eletrônico saíram sem o "PAF-e", o que não muda a série. | medição |
| **D-TARFMA-4** | **A republicação substitui a publicação anterior.** 56 números saíram mais de uma vez (29 com a nota "Republicado por incorreção"): vale a edição mais recente. Um saiu com o número errado e foi republicado com o certo (o dossiê `000/2025`, depois `002/2025`): o do número errado sai. Quando os dois textos trazem processos diferentes sem a nota, a rodada avisa: hoje não há nenhum. O `.md` já gravado não é trocado sozinho: a rodada lista os que foram republicados depois, para apagar e rodar de novo. | medição |
| **D-TARFMA-5** | **O ano é conferido com o número e com a data da sessão.** O cabeçalho erra ou corta o ano em 10 publicações ("200136/202", ou "000084/2024" num acórdão de 2025). Vale o último ano, até o da edição, que acaba no 1º algarismo do número; no número que começa em 0, o da sessão. O resumo diz como o Diário imprimiu. | medição |
| **D-TARFMA-6** | **Resultado por extenso, sobre a cobrança, só quando o texto o diz.** A decisão recente termina em "para manter a decisão de Primeira Instância que declarou a procedência do lançamento". Procedência mantida ou declarada vira "cobrança mantida" (586), improcedência vira "cobrança cancelada" (329), procedência parcial vira "cobrança mantida em parte" (144) e nulidade vira "lançamento anulado" (105). São 1.164 de 2.590. A decisão é lida primeiro; se ela não disser, a ementa ("Lançamento improcedente."). Quando o acórdão **reforma** uma decisão "que declarou" algo, esse algo não vale como resultado. Nos demais, o resumo repete a decisão, e "provido" nunca é traduzido sozinho (D-CERF-6, D-TATMS-6). | medição, precedente |
| **D-TARFMA-7** | **Título `Acórdão TARF/MA nº 50/2026`**, sem zeros à esquerda, e `Acórdão TARF/MA nº 1/2022 (Dossiê anterior)`. O "/MA" separa dos TARF do RS, do DF e do PA. O `indice.rs` já lê `<número>/<ano>` e ganha os casos de teste. | precedente |
| **D-TARFMA-8** | **Texto gravado:** `ementa` = o parágrafo da ementa. `## resumo` = o resultado (D-TARFMA-6), o tipo de recurso, o órgão julgador, a votação, a data da sessão e a edição do Diário, sem LLM. `## corpo` = o cabeçalho (processo, auto ou notificação, partes, decisão de 1ª instância, procedência, relator), a ementa, os "Considerando" e a decisão. Saem as assinaturas, a lista de presentes e o alto das páginas. | medição, precedente |
| **D-TARFMA-9** | **Os nomes das partes não são gravados, como no DF (D-TARFDF-9).** No lugar deles vai o papel ("o contribuinte", "a Fazenda Pública Estadual"), no cabeçalho e no "Vistos", com o advogado, a inscrição e o CNPJ do cabeçalho fora. O nome de uma pessoa que a ementa, os fundamentos ou a decisão repetem vira "[NOME OMITIDO]", e a placa de um veículo, "[PLACA OMITIDA]"; o nome de empresa solto no texto fica. A regra está no `kit::pessoais`. Quase todas as partes são empresas; dos 1.351 nomes distintos, 216 não têm marca de empresa (LTDA, S/A, ME e parecidos) e podem ser de pessoa ou firma individual. Nenhum dos 1.351 ficou nos textos gravados (§10.3). Nenhum CPF nos 2.591. | **aprovada pelo mantenedor em 25/12/2026** |
| **D-TARFMA-10** | **`link` = a edição do Diário, na página do acórdão:** `https://www.diariooficial.ma.gov.br/download.php?arqv=1&arq=EX20261222#page=N`. O servidor manda o PDF como `inline`, e o navegador o abre em vez de salvar. | medição |
| **D-TARFMA-11** | **Registry:** `tribunal = "TARF"`, `tribunal_nome = "Tribunal Administrativo de Recursos Fiscais do Maranhão"`, `prompt_acordaos = "prompts/ma-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o recurso de ofício, o resultado e a falta do relatório e do voto. O texto do MCP passa a citar o "TARF no MA". | precedente |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-MACON-1** | **As 65 soluções de consulta publicadas no Diário entram na coleção `consultas` da `ma`:** 10 de 2023, 30 de 2024 e 25 de 2025. São poucas, e uma busca que volta vazia pode parecer que a SEFAZ não respondeu: o prompt avisa que é só o que o Diário publicou. | medição |
| **D-MACON-2** | **Fonte: a mesma busca do Diário**, com duas frases, "Solução de Consulta" e "Corpo Técnico para a Tributação", um pedido por ano para cada uma (14), só no caderno do Executivo: são 19 edições. A primeira frase sozinha perde a edição de 12/04/2023, com as de nº 2 a 8/2023. O caderno de Terceiros também aparece, mas com soluções da Receita Federal citadas em balanços. As edições sem o texto da solução (só a intimação do contribuinte) são ignoradas. | medição |
| **D-MACON-3** | **As de nº 1 a 8 de 2023 saíram como "Edital de Intimação nº 0N/2023"** e entram com o título de solução de consulta. O texto e a forma são os mesmos, e a numeração segue direto na "Solução de Consulta nº 09/2023". O corpo guarda o nome de edital e o número do parecer; o resumo é da sinopse. Edital só vale como solução em 2023. | medição, **a decidir** |
| **D-MACON-4** | **Título `Solução de Consulta SEFAZ/MA nº 22/2025`**, sem zeros à esquerda. Identidade = (número, ano). | precedente |
| **D-MACON-5** | **Texto gravado:** `ementa` = o parágrafo da ementa, achado nas 65 (na 22 e na 23/2025 falta a palavra "EMENTA", e valem as linhas em maiúsculas antes do 1º item). `## corpo` = o título, a abertura, a ementa, os itens da resposta, os "Dispositivos legais" e a data, sem a assinatura. O nome de pessoa e o CPF sairiam pelo `kit::pessoais` (não há nenhum hoje); o da empresa que perguntou fica (1 caso). `## resumo` = a sinopse por LLM, como nas outras consultas. | medição, precedente |
| **D-MACON-6** | **`link` = a edição do Diário na página da solução**, como a D-TARFMA-10. | medição |
| **D-MACON-7** | **A biblioteca de legislação do portal da SEFAZ fica para uma 2ª etapa.** O coletor da `ma` já usa a credencial anônima da página nos serviços e nas FAQs (D-MA-AUTH); a mesma API tem uma área `LEGISLACAO`, que pode ter as soluções de 2020 a 2022 e o texto completo. Um teste do mantenedor com o coletor responde. | **a decidir** |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Diário Oficial do Estado** (`www.diariooficial.ma.gov.br`), caderno do Executivo | os acórdãos do TARF (cabeçalho, ementa, fundamento e decisão) e as soluções de consulta desde 2023 | **a fonte das duas** |
| Portal da SEFAZ, área de legislação (`portal-sgc.sefaz.ma.gov.br/portal/legislacao`) | uma biblioteca de arquivos; a API responde 401 sem a credencial anônima da página | 2ª etapa (D-MACON-7) |
| Portal da SEFAZ, página do TARF | só as pautas de julgamento, na cópia que o projeto guardou | fora (§9) |
| Páginas antigas da SEFAZ (`sistemas1.sefaz.ma.gov.br/portalsefaz/…`) | redirecionam para o portal novo; uma delas se chamava "Solução de Consulta 2023" | não existem mais |
| Informativo trimestral da SEFAZ | segundo notícias, resume pareceres e julgamentos do TARF; nenhuma edição foi aberta | §9 |

Não se achou, em nenhum endereço oficial, uma página do TARF com os acórdãos ou com o inteiro teor.

## 3. Acesso

- Apache, sem cookie, sem desafio e sem login. O `robots.txt` não existe (404). A cadeia TLS foi verificada sem ajuste.
- **A busca** responde em JSON, com um pedaço de HTML dentro: o caderno, a página, o código da edição e o trecho. O
  `total` conta as edições e o `totalFragmentos` os trechos; um pedido traz no máximo 100
  edições, e nas buscas usadas elas vieram todas (o ano com mais, 2026, tem 50). O termo entre aspas é uma frase exata, e os acentos contam.
- **Os downloads:** 206 arquivos, 384 MB, 2,4 s cada um em média; o maior tem 8,8 MB. O PDF tem camada de texto.
- **A frase certa importa.** "Câmara Julgadora" acha 397 edições, com pautas e nomeações no meio; a frase da decisão
  acha 203, e toda edição em que a busca por "TARF" mostrou um acórdão está entre elas.

## 4. O acervo

### 4.1 Os acórdãos

| Ano do número | Acórdãos | Processo em papel | PAF-e | Dossiê anterior | Faltam na numeração |
| --- | --- | --- | --- | --- | --- |
| 2020 | 235 | 235 | — | — | — |
| 2021 | 315 | 314 | — | 1 | — |
| 2022 | 438 | 436 | — | 2 | 200092, 200185 e 200187 |
| 2023 | 240 | 175 | 62 | 3 | 300163 |
| 2024 | 464 | 57 | 406 | 1 | — |
| 2025 | 492 | 12 | 478 | 2 | — |
| 2026 | 406 | 6 | 400 | — | 000266 e 000317 |
| **Total** | **2.590** | **1.235** | **1.346** | **9** | **6** |

- **A numeração prova a cobertura:** dentro de cada série, os números vão de 1 ao maior quase sem buraco. Os 6 que
  faltam podem estar numa edição que a busca não achou, ou nunca ter saído.
- **As publicações são 2.649** para 2.590 acórdãos, por causa das republicações (D-TARFMA-4).
- **As edições:** 199 com acórdãos de 2020 em diante: 11 em 2020, 18, 38, 20, 23, 39 e 50 em 2026. Cada uma traz 10
  acórdãos na mediana, e 69 no máximo. As outras 4 só têm números de 2019.
- **Da sessão ao Diário vão 36 dias na mediana** (16 no p10, 105 no p90; o máximo foi 625). A edição mais recente é a de
  22/12/2026, e a sessão mais recente é de 02/12/2026.

### 4.2 Os tipos e os órgãos

| Tipo (cabeçalho) | Acórdãos |
| --- | --- |
| Recurso voluntário | 1.855 |
| Recurso de ofício | 563 |
| Os dois juntos | 108 |
| Recurso de revista (no Pleno) | 44 |
| Cabeçalho não lido | 21 |

- **Órgão julgador:** Segunda Câmara 872, Primeira 871, Terceira 803, Tribunal Pleno 44, 1 sem leitura.
- **Votação:** unanimidade em 2.520 e maioria em 70.
- **O recurso:** o voluntário é negado em 1.146, não conhecido em 437, provido em 141 e provido em parte em 106; os
  outros 25 têm outra redação. O de ofício é negado em 511 de 563.

### 4.3 As soluções de consulta

| Edição | Soluções | Forma |
| --- | --- | --- |
| 23/02/2023 | nº 1/2023 | Edital de Intimação |
| 12/04/2023 | nº 2 a 8/2023 | Edital de Intimação |
| 12/09/2023 | nº 9 e 10/2023 | Solução de Consulta |
| 07/06/2024 | nº 1 a 15/2024 | Solução de Consulta |
| 21/11/2024 | nº 16 a 30/2024 | Solução de Consulta |
| 09/10/2025 | nº 1 a 16/2025 | Solução de Consulta |
| 30/12/2025 | nº 17 a 25/2025 | Solução de Consulta |

- **Sem buraco de 2023 a 2025:** 10 + 30 + 25 = 65.
- **2026 não tem nenhuma** no Diário até 24/12. Como os lotes de 2024 e 2025 saíram de uma a três vezes por ano, a
  próxima pode vir a qualquer momento.
- **De 2020 a 2022, só intimações:** o Diário chama o contribuinte para "tomar ciência da Solução de Consulta", sem o
  texto. Uma delas cita o nº 53/2020: a SEFAZ respondia mais do que publica.

## 5. O documento

### 5.1 O acórdão

1. **Título:** "ACÓRDÃO Nº 000050/2026 -TARF-PAF-e". A grafia varia: "ACORDÃO" em 823 das 2.699 publicações lidas,
   "TARF-PAFe", e a nota "(Republicado por incorreção)" na mesma linha.
2. **Cabeçalho, antes do título:** o tipo de recurso, o processo, o auto de infração ou a notificação, o recorrente, a
   decisão de 1ª instância, a procedência (o município) e o relator.
3. **Ementa:** o tributo, a infração, o período e os artigos, fechando em "Recurso Voluntário conhecido e não provido."
   em 2.386 dos 2.591.
4. **"Vistos, relatados e discutidos os autos…"** e um ou mais "Considerando que…": o fundamento, em geral uma frase.
5. **"ACORDAM os membros do Tribunal…"**, com a câmara, a votação e a decisão.
6. **Local e data** ("São Luís (MA), 15 de outubro de 2026.") e as assinaturas.

| Trecho | Mediana | p90 | Máximo |
| --- | --- | --- | --- |
| O acórdão inteiro | 1.374 | 1.553 | 1.949 |
| A ementa | 319 | 447 | 787 |
| O fundamento ("Vistos" até "ACORDAM") | 352 | 440 | 653 |
| A decisão | 366 | 437 | 914 |

(caracteres). É pouco texto para um resumo por LLM: o resumo montado (D-TARFMA-8) basta.

### 5.2 O teste do recorte

- **No leitor do estudo, 2.561 dos 2.591 saíam inteiros.** Nos outros 30 faltava uma parte só: o cabeçalho em 21, a data
  em 7, a ementa em 1 e a decisão em 1. Eram grafias que ele não previa; no coletor saem os 2.591 (§10.1).
- **As duas colunas:** o Diário mistura trechos de página inteira com trechos em colunas. A leitura que funcionou é a
  do `kit::pdf::ordenar_em_faixas`, já usada na Bahia. Com ela nenhum texto tem palavras grudadas; 11 cabeçalhos têm
  "PrimeiraInstância" sem o espaço, que é do próprio PDF.
- **O alto da página** (caderno, dia da semana e número) cai no meio do acórdão que passa de uma página para a outra e
  é tirado por uma lista curta de formas.
- **O hífen de fim de linha** é desfeito ("Opera-" + "ções", "SUBS-" + "TITUIÇÃO") e fica quando é da palavra ("negar-lhe",
  "MVA-ST", "321-M").

### 5.3 O que o resultado quer dizer

- **"Provido" e "não provido" falam do recurso.** No de ofício, quem recorre é a própria 1ª instância que decidiu contra
  a Fazenda: "recurso de ofício não provido" quer dizer que a cobrança **continua cancelada ou reduzida**.
- **A SEFAZ mudou a redação.** Até 2024 a decisão parava em "para manter a decisão de Primeira Instância", sem dizer
  qual era. Desde 2025 ela acrescenta "que declarou a procedência do lançamento". O resultado por extenso
  existe em 23% dos acórdãos de 2020, 19%, 11%, 22% e 32% dos anos até 2024, 82% dos de 2025 e 98% dos de 2026.
- **Conferência:** em 404 acórdãos a ementa e a decisão dizem as duas o resultado, e batem em 403. No outro (130/2025) vale
  a decisão.
- **Recurso não conhecido** são 519, e 404 deles citam a intempestividade ou o prazo: a decisão de 1ª instância fica
  de pé, sem novo julgamento da cobrança.

### 5.4 A solução de consulta

O texto publicado é a resposta, não o parecer inteiro: a abertura, a ementa em frases curtas, de 2 a 8 itens em
algarismos romanos e os "Dispositivos legais". Tem 2.172 caracteres na mediana, de 1.212 a 5.054. As 65 têm data e
dispositivos; 62 têm a ementa no lugar esperado (as outras são a 15/2024, a 22/2025 e a 23/2025). Em 2 editais de 2023
o PDF perde espaços ("Trata-se deconsulta").

### 5.5 Dados pessoais

- **Acórdãos:** o recorrente está no cabeçalho e no "Vistos". Nenhum CPF. O relator é citado pelo nome.
- **Consultas:** só 1 das 65 nomeia a empresa que perguntou; as outras falam em "a consulente" ou descrevem a atividade.
- **As intimações de 2020** trazem nome e CPF de contribuintes, em outras edições: não entram (D-MACON-2).

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit.** O PDF vai pelo `kit::pdf` (poppler), com o `ordenar_em_faixas`.
- **Um coletor novo na `ma`, com dois comandos fora do `all`:** `auli-scraper-ma acordaos` e `auli-scraper-ma
  consultas`. Os dois dividem a busca e o download do Diário (`diario.rs`). O cache guarda o texto extraído, não o PDF.
- **Registry, prompts, abas e MCP** como o TAT/MS e a GEOT; o `entities.ts` regerado.
- **Pipeline:** `auli-scraper-ma acordaos` → `scripts/build-packs.sh ma acordaos`; `auli-scraper-ma consultas` →
  sinopse das 65 → `scripts/build-packs.sh ma consultas`; um só restart e deploy.

## 7. Plano

1. **PR dos acórdãos** (D-TARFMA-1..11): a busca, o download, o recorte, a identidade, o resultado, o registry, o
   prompt, a aba e o MCP. Testes com acórdãos pequenos tirados do Diário, com nomes e números trocados por fictícios.
2. **Validação sem rede** sobre as edições já baixadas: feita (§10).
3. **PR das consultas** (D-MACON-1..6), no mesmo módulo do Diário: 65 soluções das 7 edições.
4. **Depois do merge:** a 1ª coleta (243 requisições, ~415 MB, ~14 min), a sinopse das 65, os packs, um restart e um
   deploy pelo mantenedor, e os manuais.
5. **2ª etapa, opcional:** olhar a biblioteca de legislação do portal com o coletor (D-MACON-7).

**Recomendação: implementar já, os acórdãos primeiro.** É a melhor relação entre custo e volume das fontes por diário
desta série.

## 8. Riscos e pendências

- **A busca é a porta única.** Se ela mudar ou parar de achar a frase, o coletor deixaria de ver acórdãos sem erro. As
  guardas são o total de edições que a própria busca declara, um mínimo de edições, uma edição ao menos por ano e a
  numeração. O Diário publica fora de ordem: buracos de até 63 números abrem e fecham sozinhos (o mais lento levou 209
  dias). Por isso só para a rodada o buraco de mais de 5 números aberto há mais de 240 dias; os outros viram aviso.
- **Uma edição pode sair com texto ruim** (imagem no lugar do texto). Nenhuma das 203 é assim; se vier, a edição
  devolvida pela busca sem nenhum acórdão lido vira aviso.
- **O `.md` gravado não é regravado** (como em toda a frota): a republicação que vier depois da coleta precisa trocar o
  arquivo (D-TARFMA-4). São 57 em 2.590 até hoje.
- **O 200064/2022 está resolvido.** A publicação de 19/04/2022 traz a nota "(Republicado por incorreção)" na linha de
  baixo do título, e a de 08/04 tinha impresso o texto do 200063/2022: vale a segunda.
- **As consultas crescem em lotes,** com meses de atraso. A aba pode parecer parada.

## 9. Achados laterais (fora do escopo)

- **As pautas de julgamento do TARF,** no portal da SEFAZ e no Diário.
- **O informativo trimestral da SEFAZ,** que segundo notícias resume pareceres e julgamentos.
- **Acórdãos anteriores a 2020** no mesmo Diário, para o caso de o corte mudar; não foram contados.
- **As intimações do Diário** com o nº das soluções de 2020 a 2022, que dariam uma lista do que pedir pela Lei de Acesso
  à Informação.

## 10. Implementação (25/12/2026)

### 10.1 O que foi feito

- **Três arquivos novos no `auli-scraper-ma`:** `diario.rs` (a busca, o download, o cache e a limpeza do texto),
  `acordaos.rs` e `consultas.rs`. Os comandos `acordaos` e `consultas` ficam fora do `all`. A única dependência nova é a
  `regex`. O kit não mudou: o crate usa o `kit::pdf` e o `kit::pessoais`.
- **Os prompts** `config/prompts/ma-acordaos.txt` e `ma-consultas.txt`. O chat recebe o corpo, e não o `## resumo`: o
  prompt manda ler o resultado na decisão e na ementa.
- **As grafias que o leitor do estudo perdia:** "SACORDAM os", "CORDAM os" e "ACORDAMos"; "13 maio de 2026"; "Recorrente"
  sem os dois-pontos; rótulos colados na linha de cima; "Processo Nº".

### 10.2 A rodada sem rede

Com o binário e `--usecache`, sobre as 221 edições e as 21 buscas baixadas (203 edições dos acórdãos e 19 das consultas,
com uma em comum):

| | Acórdãos | Consultas |
| --- | --- | --- |
| Edições | 203 | 19 (7 com soluções) |
| Lido | 2.699 publicações | 65 soluções |
| De antes de 2020 | 50 publicações | — |
| Sem leitura | 0 | 0 |
| **Gravados** | **2.590** (2.591 até a conferência, §10.8) | **65** (10 de 2023, 30 de 2024 e 25 de 2025) |
| Faltam na numeração | os 6 do §4.1 | nenhum |
| A 2ª rodada | 0 novos | 0 novos |

- **Contra os originais:** nos 2.590 acórdãos a ementa e o fundamento são iguais ao Diário (fora espaços e hífens de
  linha, e os nomes); a decisão é igual em 2.588, e nas outras 2 a diferença é o nome do advogado omitido. Os 65 corpos
  das consultas batem com as edições. A olho foram lidos 15 corpos inteiros.
- **Avisos:** 10 publicações com o ano errado no Diário (4 dos acórdãos que valem) e os 6 números que faltam.
- **O tipo do recurso:** voluntário 1.872, de ofício 564, os dois 108, de revista 43 e 3 com outra forma.
- **Votação:** unanimidade 2.520, maioria 54 e maioria com voto de desempate 16.
- **Defeitos do Diário que ficam como saíram:** "Auro de Infração"; o nome do procurador colado na linha da relatora (1); a
  câmara colada na linha do relator (1); "A L I - MENTARANIMAL" na ementa da consulta 3/2023, que o
  Diário compôs com as letras espaçadas.

### 10.3 Os nomes

- **Procurados os 1.351 nomes distintos** das linhas das partes dos originais, dos quais 216 sem marca de empresa, em
  todos os textos gravados: **nenhum ficou**. Os nomes sem marca de empresa também foram procurados por pares de palavras
  seguidas: só apareceram dois conselheiros e dois municípios.
- **"[NOME OMITIDO]" está em 2 acórdãos** (4/2020 e 8/2020), os dois por causa do advogado. Nenhuma placa e nenhum CPF.
- **O advogado sai da decisão** com ou sem o "Dr.", quando o nome vem logo depois da parte, do "representante legal" ou do
  "advogado".
- **Quem um trecho apresenta** ("o sócio Fulano") sai também dos outros trechos do mesmo documento, pela regra do kit. Hoje
  não há nenhum caso além do advogado.
- **O limite da prova:** ela acha quem é parte. Uma pessoa citada só no meio do texto, sem cargo nem apresentação, passaria;
  a busca por palavras seguidas em maiúscula e a leitura dos 15 corpos não acharam nenhuma.
- **Consultas:** nenhum nome de pessoa, CPF ou CNPJ. Uma empresa é nomeada, e fica.

### 10.4 O que mudou em relação ao estudo

- O resultado por extenso em 1.164, e não em 1.060 (D-TARFMA-6): "Lançamento improcedente." na ementa também o diz.
- A regra do ano (D-TARFMA-5), o 200064/2022, que não é uma dúvida, e o dossiê nº 0/2025, que é o 2/2025 com o número errado
  (D-TARFMA-4).
- A guarda da numeração (§8): "um buraco novo de mais de 5 números" pararia rodadas boas.
- A segunda frase da busca das consultas (D-MACON-2) e a ementa achada nas 65 (D-MACON-5).

### 10.5 Testes

50 testes no crate, 26 deles novos (52 e 28 depois da revisão, §10.6; 54 e 30 depois da conferência, §10.8), com recortes do Diário de nomes e números fictícios. Foram postos de volta 26
defeitos, um por vez (o "ACORDAM" só na grafia certa, o ano impresso no lugar do número, o rótulo sem os dois-pontos, os
nomes das partes no texto, o advogado, a edição mais antiga, a busca que não confere o total, o buraco que para cedo ou
nunca, o edital de outro ano, os hífens). Na primeira passada, com 24, caíram 20 e 4 sobreviveram: 3
ganharam teste e caem; o quarto não mudava a saída, e foi trocado por outro defeito no mesmo trecho, que também ganhou
teste e cai. Os 2 últimos são do nome que um trecho apresenta e outro repete. No fim os 26 caem.

### 10.6 A revisão (26/12/2026)

Outro agente conferiu os 2.591 acórdãos e as 65 soluções contra uma segunda leitura dos PDFs (`pdftotext -raw`): o título, o
processo e o auto do cabeçalho, a página do link, a ementa, o fundamento e a decisão são do mesmo acórdão, e as 2.699 decisões
do Diário estão todas lidas. Leu cada redação distinta da decisão contra o resultado escrito: nenhum resultado errado. O que
estava errado, e foi corrigido:

- **Linhas de tabela de outra matéria da página no meio do texto,** em 4 documentos: a ementa do acórdão 6/2023 levava 23
  linhas com o telefone e o e-mail de servidores; a do 210/2024, "AGENTE DA RECEITA ESTADUAL 14/12/2022"; as consultas 1/2025 e
  17/2024, uma data e um setor. `linhas` tira essas formas; outra que apareça entraria sem aviso.
- **A busca cortada não seria notada:** o `totalFragmentos` conta só o que veio (uma busca de teste com 691 edições trouxe 100, e
  os dois números batiam). A guarda agora compara as edições com o `total`.
- **O resultado lido ao contrário** em frases que o Diário ainda não usou: "rejeitar a preliminar de nulidade do lançamento",
  "anular a decisão que declarou a procedência", "Nulidade do lançamento não configurada", "não procedente o lançamento".
  Agora ele se cala, e o resumo repete a decisão.
- **O hífen:** "lan- çamento", partido no meio da linha (3 acórdãos; o 234/2026 ganhou o resultado), e "refere-se", que saía
  "referese" (3 consultas).

São 52 testes no crate, e cada correção foi conferida pondo o defeito de volta (15, e os 15 caem). Fora essas mudanças, em 10
documentos, os textos gravados são os mesmos.

### 10.7 O que não foi verificado

- **As edições que a busca do Diário não acha.** Os 6 números que faltam não estão em nenhuma das 221 baixadas.

### 10.8 A 1ª coleta e a conferência dela (26/12/2026)

O coletor, com o AuliBot, fez 242 requisições (221 edições e 21 buscas) em 9 minutos, sem nenhuma falha, e a árvore saiu igual, byte a byte, à da
revisão. Foi conferida de novo, inteira, por programas novos:

- **O resultado:** as 468 combinações de resultado e redação da decisão foram lidas, e o resultado foi cruzado com o tipo do
  recurso, a ementa e o fundamento. **Nenhum resultado errado.** Um fica com ressalva, porque o Diário se contradiz: no 198/2020
  a ementa diz nulidade (o que vale) e o fundamento, improcedência. Em 89 recursos de ofício a ementa traz só
  "Nulidade.", sem dizer de quê, e o resumo repete a decisão.
- **Os nomes:** nenhuma das partes dos originais ficou, e nenhuma frase, lei ou autoridade foi apagada.
- **O recorte:** as partes de cada acórdão e de cada solução estão seguidas na outra leitura do PDF. Dois números têm o mesmo
  texto porque o Diário os imprimiu assim na mesma edição, sem republicar (62 e 63/2024).

O que estava errado, e foi corrigido:

- **O acórdão que não existe:** o dossiê 0/2025 (02/03/2026) saiu de novo uma semana depois como 2/2025, "Republicado por
  incorreção", e ficavam os dois. A republicação que traz o mesmo processo, sessão, ementa e decisão com outro número agora tira
  a anterior, com aviso. São 2.590.
- **O hífen opcional (U+00AD)** no fim da linha deixava "seguran ça" no 241 e no 242/2026.
- **O rótulo no meio do "Vistos"** ("e Interessada: Fulana Ltda") saía "Interessadao contribuinte" em 2 acórdãos.

São 54 testes no crate; os 7 defeitos postos de volta caem (um sobreviveu na 1ª passada e ganhou teste). Fora essas 5 mudanças,
os textos são os mesmos.
