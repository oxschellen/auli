# ESTUDO — Acórdãos do TARF e soluções de consulta do Pará (coleções `acordaos` e `consultas` da entidade `pa`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar.
**Órgãos:** o TARF/PA (Tribunal Administrativo de Recursos Fazendários), da SEFA-PA, julga em 2ª instância os recursos
contra os autos de infração (AINF), em duas Câmaras Permanentes de Julgamento (1ª e 2ª CPJ) e no Pleno. Faz no PA o
papel do TARF no RS, no DF e no MA, do TAT em SC e no MS, do CCRF no PR, do TIT em SP, do CCMG em MG, do TATE em PE, do
CCMT em MT, do CERF no ES e do CONSEF na BA. As consultas dos contribuintes são respondidas pela Diretoria de
Tributação da SEFA, com uma **solução de consulta** ou um **parecer técnico**.
**Hoje a `pa` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** 183 requisições ao `www.ioepa.com.br` (a Imprensa Oficial do Estado, que publica o Diário Oficial)
e 9 tentativas ao site da SEFA-PA, em 25/12/2026, com um nome de cliente genérico (`estudo-probe/1.0`), uma por vez em
cada endereço e com 1 s ou mais entre elas. **O site da SEFA não respondeu a nenhuma** (`www`, `antigo` e o WordPress
novo), nem às da triagem de 24/12. Do Diário foram lidas, por programa, **106 edições de 2020 a 2026**: 41 sorteadas
(uma a cada dois meses), 44 seguidas entre 20/01 e 20/03/2020 e outras escolhidas por data; mais 13 edições extras
sorteadas. **Os números do §4 e do §5 são dessa amostra**, 553 acórdãos em 42 edições, e os totais são **estimativas**.
A listagem dos arquivos do Diário foi lida inteira. O AuliBot não foi testado no Diário, porque o UA dele leva um
e-mail que a sessão do Claude não envia. Nada foi gravado em `data/`.

> **TL;DR: os acórdãos dá para coletar pelo Diário Oficial, mas é caro: ~3.700 a 3.850 acórdãos (estimativa) espalhados
> em 1.735 edições, 13,6 GB e ~3 h de download. As consultas estão bloqueadas: a única fonte conhecida é o site da
> SEFA, que não responde a esta máquina.**
>
> - **O recorte funciona:** dos 553 acórdãos da amostra, 541 (98%) saem inteiros, com a ementa, a decisão, a sessão e a
>   data. Não há relatório nem voto, e as partes não são nomeadas.
> - **Falta um índice.** A busca do Diário dá erro 500, e é preciso abrir todas as edições. Uma em cada três tem
>   acórdão (13 das 41 sorteadas).
> - **O sumário da 1ª página ajuda a ler, não a baixar:** nas 40 edições inteiras com acórdãos, eles estão da página da
>   SEFA em diante, até 11 páginas depois.
> - **Se o site da SEFA voltar, ele vem antes:** a triagem achou indícios de uma página por acórdão, até 2021.
> - **Recomendação:** acórdãos depois do Maranhão, com o aval do mantenedor para os 13,6 GB. Consultas só depois de um
>   teste com o coletor do projeto, que em novembro de 2026 acessava o site da SEFA.

## 1. Decisões (propostas)

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-TARFPA-1** | **Os acórdãos do TARF/PA de 2020 em diante entram na coleção `acordaos` da `pa`, pelo Diário Oficial.** São ~3.700 a 3.850 (estimativa pela numeração, §4.2). O custo é alto para o volume: a 1ª coleta baixa 13,6 GB para guardar ~3 MB de texto. A alternativa mais barata é começar por 2024 a 2026: 742 edições, 6,3 GB, ~1 h 25 min. | medição, **a decidir** |
| **D-TARFPA-2** | **Antes de coletar pelo Diário, o mantenedor testa o site da SEFA com o coletor.** O endereço a olhar é a seção antiga `/contencioso/tarf/pesquisa-de-acordaos/camara-numero/` (`1cpj`, `2cpj` e `tribunal-pleno`), que a triagem achou por buscas. Se ela responder e cobrir 2020 em diante, a fonte muda e o Diário completa o que faltar. | **a decidir** |
| **D-TARFPA-3** | **Fonte e enumeração:** a listagem aberta `https://www.ioepa.com.br/arquivos/<ano>/`, uma por ano, e os arquivos `AAAA.MM.DD.DOE.pdf`. São 1.735 de 2020 a 2026. A listagem vai sempre à rede. A edição baixada não muda: o cache guarda só o texto das páginas com acórdão e a marca de "já lida", e o PDF é apagado. AuliBot, 1 s entre pedidos. | medição |
| **D-TARFPA-4** | **As 1.068 edições extras e as 19 cópias ou variantes (`_OLD`, `_LOA`), 2,8 GB, ficam de fora.** Nas 13 extras sorteadas não há nenhum acórdão do TARF. | medição |
| **D-TARFPA-5** | **Recorte:** começa no título "ACÓRDÃO N. 10.199 – 1ª CPJ" (ou 2ª CPJ, ou PLENO) e fecha na linha "DATA DO ACÓRDÃO", com nada depois dela. Sem a linha de fechamento, o texto não é gravado e a rodada avisa. As intimações do TARF, logo ao lado, citam os mesmos números com o nome e o CPF ou o CNPJ do contribuinte: como não têm "JULGADO NA SESSÃO" nem o fecho, ficam de fora. Separar pela caixa do título não serve: 9 dos 553 acórdãos escrevem "Acórdão" em minúsculas. | medição |
| **D-TARFPA-6** | **Acórdãos com uma ementa só viram um documento cada um.** O Diário às vezes lista vários números seguidos e um só bloco de ementa e decisão: são 76 dos 553, em 10 edições. Cada um recebe o seu número, recurso e AINF, e o texto comum. | medição |
| **D-TARFPA-7** | **Identidade = (órgão, número).** O Pleno tem numeração própria. As duas câmaras dividem uma série em blocos, mas em agosto de 2021 oito números (7957 a 7964) saíram nas duas com textos diferentes. A republicação do mesmo órgão e número substitui a anterior. | medição |
| **D-TARFPA-8** | **Título `Acórdão TARF/PA 1ª CPJ nº 10199/2026`** e `Acórdão TARF/PA Pleno nº 1008/2026`, na forma do TARF/DF. O TARF/PA não escreve o ano: ele vem da data do acórdão, e serve para a ordem da aba e para não confundir com o de outro estado. O resumo traz o número como o Diário o escreve. O `indice.rs` já lê a forma. | precedente, **a decidir** |
| **D-TARFPA-9** | **Resultado por extenso, sobre a cobrança, só quando a manchete o diz:** "PROCEDÊNCIA" vira "cobrança mantida" (41) e "IMPROCEDÊNCIA" vira "cobrança cancelada" (54). São 95 de 553 (17%). Nos demais, o resumo repete a última frase da ementa ("Recurso conhecido e improvido.") e diz quem recorreu, sem traduzir. O prompt explica o recurso de ofício e a revisão de ofício (§5.3). Precedentes: D-TATMS-6 e D-CERF-6. | medição, precedente |
| **D-TARFPA-10** | **Texto gravado:** `ementa` = o título em maiúsculas da ementa, até o item 1. `## resumo` = o órgão, o tipo de recurso, a votação, a data, a edição e os itens numerados da ementa, sem LLM. `## corpo` = o bloco inteiro. A ligadura "fi" separada pelo PDF ("fi scal", "confi sco") é juntada: aparece em 168 dos 553, todos de 2020 e 2021. | medição, precedente |
| **D-TARFPA-11** | **`link` = a edição do Diário, na página do acórdão:** `https://www.ioepa.com.br/arquivos/2026/2026.11.09.DOE.pdf#page=N`. | medição |
| **D-TARFPA-12** | **Registry:** `tribunal = "TARF"`, `tribunal_nome = "Tribunal Administrativo de Recursos Fazendários do Pará"`, `prompt_acordaos = "prompts/pa-acordaos.txt"` e `acordaos` em `collections`. O prompt diz que só a ementa e a decisão são publicadas. O texto do MCP passa a citar o "TARF no PA". | precedente |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-PACON-1** | **Não implementar agora.** Nenhum documento foi lido, e o Diário não serve: nas 106 edições não há nenhuma "solução de consulta". Escrever um leitor sem ver o texto seria adivinhar. | medição |
| **D-PACON-2** | **O próximo passo é um teste do mantenedor com o coletor da `pa`,** que já lê o `antigo.sefa.pa.gov.br` (FAQs) e o WordPress novo (serviços): o índice `/8-legislacao/7666-pag-inicial-parecer` no site antigo e a busca por "parecer" e "solução de consulta" no WordPress. São ~5 requisições. Se responder, as páginas guardadas bastam para completar este estudo. | **a decidir** |
| **D-PACON-3** | **Se a fonte abrir,** entram as soluções de consulta e os pareceres técnicos de 2020 em diante, com a identidade (tipo, número, ano) e o título `Solução de Consulta SEFA/PA nº 6/2026`. O volume seria pequeno: ~100 (estimativa da triagem, por numerações citadas em sites de terceiros). | precedente, **a decidir** |
| **D-PACON-4** | **Cópias de terceiros não são fonte.** Republicadores mostram algumas soluções de 2024 a 2026, mas a coleção leva ao documento oficial. | regra do projeto |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Diário Oficial do Estado**, listagem por ano (`www.ioepa.com.br/arquivos/<ano>/`) | todas as edições em PDF com texto; os acórdãos do TARF com ementa e decisão | **a fonte dos acórdãos** |
| Diário, uma página por PDF (`/pages/<ano>/<mês>/<dia>/…DOE_19.pdf`) | as mesmas edições, página a página; só de 2025 em diante | alternativa (§3) |
| Diário, busca por texto (`/pesquisa/`) | um formulário; responde erro 500 a toda busca | não funciona |
| Site antigo da SEFA, pesquisa de acórdãos do TARF | segundo buscadores, uma página por acórdão, de 2018 a abril de 2021 | não abriu (D-TARFPA-2) |
| Site antigo da SEFA, "Acervo de pareceres técnicos" | segundo buscadores, os pareceres por assunto, com resumo | não abriu (D-PACON-2) |
| WordPress novo da SEFA | os serviços que a `pa` já coleta; pode ter as consultas novas | não abriu (D-PACON-2) |

## 3. Acesso

- **O Diário:** Cloudflare na frente, sem desafio, sem cookie e sem login; a cadeia TLS foi verificada sem ajuste. O
  `robots.txt` só tem o texto padrão da Cloudflare sobre "content signals", em comentário, sem nenhuma regra ativa. De
  todo modo vale a regra geral D-FROTA-ROBOTS.
- **A busca do Diário está quebrada:** 6 envios do formulário, com e sem datas, deram erro 500, o último às 11h12 de
  25/12. Se voltar, a coleta cai de 1.735 edições para ~1/3 disso. Vale tentar de novo antes da 1ª coleta.
- **A velocidade:** 1,4 MB/s nos 106 arquivos inteiros baixados. Os 13,6 GB levam ~3 h, já com a pausa de 1 s.
- **A via página a página** economiza banda em 2025 e 2026: a 1ª página (o sumário) e ~5 páginas da SEFA, de 0,15 MB
  cada, no lugar de 8 MB por edição. São ~3,5 GB a menos, mas pedem seis vezes mais requisições nesses anos e um
  segundo caminho no coletor. A proposta é ficar só com a edição inteira.
- **O site da SEFA:** nas 9 tentativas, ou a conexão não abre, ou abre e nenhum byte chega em 60 s. O estudo não sabe se
  é uma queda ou um bloqueio desta máquina. O coletor do projeto leu esses endereços em novembro de 2026.

## 4. O acervo

### 4.1 As edições

| Ano | Edições | GB | Extras (fora) | Lidas | Com acórdão | Acórdãos lidos | Inteiros |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2020 | 256 | 0,38 | 125 | 49 | 17 | 259 | 258 |
| 2021 | 247 | 1,01 | 123 | 7 | 4 | 73 | 73 |
| 2022 | 249 | 2,11 | 174 | 11 | 3 | 19 | 16 |
| 2023 | 241 | 3,86 | 183 | 9 | 6 | 50 | 50 |
| 2024 | 251 | 2,28 | 174 | 12 | 4 | 50 | 50 |
| 2025 | 245 | 1,75 | 155 | 7 | 2 | 28 | 20 |
| 2026 | 246 | 2,23 | 153 | 11 | 6 | 74 | 74 |
| **Total** | **1.735** | **13,62** | **1.087** | **106** | **42** | **553** | **541** |

- As "extras" da tabela contam as 1.068 edições extras e as 19 cópias ou variantes do nome (`_OLD`, `_LOA`).
- **Só a amostra sorteada** (41 edições) serve para a frequência: 13 com acórdão (32%). As outras foram escolhidas.
- **As edições mudaram de tamanho:** de 1,5 MB em média em 2020 a 16 MB em 2023. A edição típica tem 104 páginas.
- **Do acórdão ao Diário vão 28 dias na mediana** (10 no p10, 77 no p90, 116 no máximo).

### 4.2 Quantos são

- **As câmaras:** do nº 6978 (sessão de janeiro de 2020) ao 10412 (Diário de 01/12/2026), são 3.435 números.
- **O Pleno:** do 646 ao 1061 (Diário de 12/11/2026), são 416.
- **Quase todos existem:** nas 44 edições seguidas de janeiro a março de 2020 apareceram 203 dos 210 números entre o
  6978 e o 7187 (97%).
- **Total: ~3.700 a 3.850 (estimativa)**, entre os 97% dos 3.851 números e todos eles. A amostra já leu 553, ou ~14%.

### 4.3 Os tipos

| Tipo | Na amostra |
| --- | --- |
| Recurso voluntário | 314 |
| Recurso de ofício | 162 |
| Revisão de ofício | 70 |
| Pedido de reconsideração | 7 |

- **Órgão:** 1ª CPJ 293, 2ª CPJ 194, Pleno 66.
- **Votação:** unanimidade em 488 e maioria em 32; nos outros 33 a palavra não foi lida.

## 5. O documento

### 5.1 A estrutura

Um parágrafo só, sempre na mesma ordem:

1. **Título:** "ACÓRDÃO N. 10.199 – 1ª CPJ". A grafia varia: "N.7150- 2ª. CPJ.", com e sem ponto de milhar.
2. **Recurso:** "RECURSO N. 23.589 – DE OFÍCIO (PROCESSO / AINF N. …)", e o relator.
3. **Ementa:** o tributo e o tema em maiúsculas e de 1 a 8 itens numerados. O último é o destino do recurso.
4. **"DECISÃO: UNÂNIME."** ou "POR MAIORIA DE VOTOS", às vezes com o voto contrário.
5. **"JULGADO NA SESSÃO DO DIA: 29/06/2026. DATA DO ACÓRDÃO: 29/06/2026."**

O bloco inteiro tem 728 caracteres na mediana e 1.333 no p90; a ementa, 511 e 1.156. Não há relatório nem voto.

### 5.2 O teste do recorte

- **541 de 553 inteiros.** Todos têm ementa e data; em 12 a linha "DECISÃO" não foi lida: 8 numa edição de 2025, 3 do
  Pleno em 2022 e 1 em 2020. A implementação começa por elas.
- **A leitura em colunas** é a do `kit::pdf::ordenar_colunas`, sem ajuste.
- **O sumário da 1ª página** diz onde começa a SEFA em 86 das 88 edições inteiras guardadas. Os acórdãos estão sempre
  dessa página em diante: em 34 das 40 com acórdão, até 5 páginas depois, e no máximo 11. Serve de conferência.
- **19 menções a "Acórdão n. …" são de intimações,** e não de acórdãos. As 19 ficaram de fora pela falta do "JULGADO".
- **13 blocos da medição levaram junto texto que vinha depois do fecho,** um deles com 24 mil caracteres e dados de
  terceiros. É a razão da regra de fechamento da D-TARFPA-5.
- **Outros tribunais** (o de recursos ambientais, por exemplo) publicam acórdãos no mesmo Diário. O "CPJ" ou "PLENO" no
  título os separa.

### 5.3 O que o resultado quer dizer

- **"Improvido" fala do recurso.** É o fecho mais comum: "Recurso conhecido e improvido." em 304 de 553, sem contar as
  variações. No voluntário, a cobrança continua. No de ofício, continua a decisão de 1ª instância que cancelou ou
  reduziu a cobrança.
- **A revisão de ofício pode inverter o fecho.** Em 17 da amostra o recurso é negado ou não é conhecido, e a mesma frase
  segue: "para, em revisão de ofício, reconhecer a improcedência do AINF", ou a nulidade. Quem lê só "improvido"
  responde o contrário.
- **A manchete, quando fala, é clara:** "IMPROCEDÊNCIA DO AINF" ou "PROCEDÊNCIA", em 95 de 553. Os casos se dividem como
  se espera: 35 recursos de ofício negados com improcedência e 32 voluntários negados com procedência.

### 5.4 Dados pessoais

- **O acórdão não nomeia a parte:** traz o número do recurso e o do AINF. Aparecem os nomes do relator e, às vezes, do
  conselheiro vencido. Na amostra, 2 blocos com CPF ou CNPJ, os dois depois do fecho, no texto vizinho (§5.2).
- **As intimações ao lado** têm nome, CPF e CNPJ. O coletor não guarda a página inteira, só o bloco (D-TARFPA-5).

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit.** O `kit::pdf` com o `ordenar_colunas`.
- **Um coletor novo na `pa`:** `auli-scraper-pa acordaos`, fora do `all`, com o PDF apagado depois de lido. A 1ª coleta
  é de ~3 h e precisa retomar de onde parou: a marca de edição lida resolve.
- **Registry, prompt, aba e MCP** como o TARF/DF; o `entities.ts` regerado.
- **A atualização é barata:** 1 listagem e ~20 edições por mês (~180 MB).

## 7. Plano

1. **O mantenedor testa o site da SEFA** com o coletor (D-TARFPA-2 e D-PACON-2): menos de 10 requisições.
2. **O mantenedor decide o recorte de anos** do Diário (D-TARFPA-1): 2020 a 2026 (13,6 GB) ou 2024 a 2026 (6,3 GB).
3. **PR do `auli-scraper-pa acordaos`** (D-TARFPA-3..12), com testes de blocos pequenos do Diário e nomes e números
   trocados por fictícios: o comum, o do Pleno, o grupo com uma ementa só, a intimação vizinha e o bloco sem fecho.
4. **Validação sem rede** sobre as 106 edições já baixadas: 553 acórdãos, nenhuma intimação.
5. **A 1ª coleta em segundo plano** (~3 h), o pack, o restart, o deploy e os manuais, pelo mantenedor.

**Recomendação:** fazer depois do Maranhão, que rende 2.591 acórdãos com 390 MB. As consultas ficam em espera.

## 8. Riscos e pendências

- **O total é estimado.** Só a coleta diz quantos são; a numeração das câmaras e do Pleno serve de conferência no fim.
- **Uma edição sem acórdão e uma edição mal lida são parecidas.** A guarda é o sumário: se ele cita a SEFA e a página
  dela tem "ACÓRDÃO" e "CPJ" sem nenhum bloco lido, a rodada avisa.
- **Edições extras com acórdão** são possíveis (só 13 de 1.068 foram vistas). Um buraco grande na numeração é o sinal.
- **O Diário pode barrar o volume.** 183 pedidos passaram sem desafio; 1.735 seguidos não foram testados.
- **As consultas podem continuar fechadas.** Aí o caminho é a Lei de Acesso à Informação, por decisão do mantenedor.

## 9. Achados laterais (fora do escopo)

- **As intimações do TARF** no Diário, com dados pessoais: não coletar.
- **Outros atos da SEFA** (portarias, instruções normativas) nas mesmas páginas.
- **As edições anteriores a 2020** na mesma listagem, para o caso de o corte mudar; não foram abertas.
