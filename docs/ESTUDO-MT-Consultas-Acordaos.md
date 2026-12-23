# ESTUDO — Consultas tributárias da SEFAZ-MT e ementas do Conselho de Contribuintes (coleções `consultas` e `acordaos` da entidade `mt`)

**Data:** 2026-12-21. **Estado:** as decisões do §1 foram aprovadas pelo mantenedor em 21/12/2026. As consultas estão
em produção desde 23/12/2026 (§10); as ementas estão implementadas no segundo PR (§11).
**Órgãos:** a UDCR/UNERC (Unidade de Divulgação e Consultoria de Normas da Receita Pública) responde às consultas
desde 2023; antes, a resposta saía de três áreas diferentes (§4.2). O Conselho de Contribuintes julga o recurso
voluntário e faz em MT o papel do TARF no RS, do TAT em SC, do CCRF no PR, do TIT em SP, do CCMG em MG e do TATE em PE.
**Hoje a `mt` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** cerca de 340 requisições em 21/12/2026, 128 delas ao Google Drive, com um nome de cliente genérico
(`estudo-probe/1.0`) e 1 s ou mais entre elas em cada site; só na triagem inicial houve algumas em paralelo. A lista
de consultas e a de ementas foram lidas inteiras, com os 126 arquivos das ementas. Das consultas foram lidas 163
páginas: 14 sorteadas por ano, todas as de número fora do padrão, os pares repetidos e as mais recentes. O AuliBot não
foi testado nestes endereços, porque o UA dele leva um e-mail que a sessão do Claude não envia. Nada foi gravado em
`data/`. Os serviços e as FAQs da `mt` não foram revisados.

> **TL;DR: as consultas são uma fonte excelente. Dos acórdãos, MT publica só a ementa, e são poucos.**
>
> - **Consultas: 1.529 de 2020 a 2026, com o texto inteiro**, numa base Domino pública (`respostaconsulta.nsf`), sem
>   login. A lista completa sai em 7 requisições, e cada consulta é uma página HTML de cerca de 13 mil caracteres. A
>   última é de 30/11/2026.
> - **O nome do consulente já vem trocado por "..."** no texto. Mas a base tem uma segunda lista, por interessado, com
>   o nome e o CNPJ ao lado do número da consulta. **O scraper não pode ler essa lista** (D-MTCON-2).
> - **O número sozinho não identifica a consulta:** até 2023, as áreas numeravam em paralelo, e 117 números se repetem
>   no mesmo ano. A identidade precisa da área (D-MTCON-4).
> - **Acórdãos: 126 ementas**, de 04/12/2025 a 15/12/2026, cerca de 10 por mês. O relatório e o voto não são
>   publicados. A ementa é longa (mediana de 4 mil caracteres) e traz o caso, a questão, as razões e a tese.
> - **"Procedente" quer dizer que o contribuinte perdeu.** O resultado se refere ao lançamento, não ao recurso (§5.3).
>   Lido ao contrário, ele inverte a resposta do chat. O texto gravado precisa dizer isso por extenso (D-CCMT-6).
> - **Decidido (D-CCMT-1):** as consultas entram primeiro; as 126 ementas, num segundo PR, com o aviso de que são só ementa.

## 1. Decisões (aprovadas em 21/12/2026)

"Medição" quer dizer que a proposta saiu dos números do estudo. "User" quer dizer que a escolha é do mantenedor.

### Consultas

| ID | Decisão | Origem |
| --- | --- | --- |
| **D-MTCON-1** | **Fonte = a base Domino `respostaconsulta.nsf`**, pela view `ConsultaData` em XML (`?ReadViewEntries`). A view dá a data, os assuntos, o número e o identificador (UNID) de cada documento; o texto vem da página de cada um. | medição |
| **D-MTCON-2** | **A view `ConsultaInteressado` nunca é lida.** Ela junta o nome e o CNPJ ou a inscrição do consulente ao número da consulta, que o texto publicado esconde. | user |
| **D-MTCON-3** | **Recorte: número de 2020 em diante, 1.529 consultas**, o mesmo corte da frota. Vale o ano do número, não o da data de aprovação, que tem erros de digitação (§4.3). Entram as respostas de todas as áreas. As 2.520 páginas de número anterior a 2020 ficam fora. | user |
| **D-MTCON-4** | **Identidade = (área, número, sufixo, ano).** **Título = o nome que o documento usa, com a área antes do número:** `Informação UDCR/UNERC nº 099/2026` e, de outubro de 2026 em diante, `Solução de Consulta UDCR/UNERC nº 207/2026`. O texto escreve `Nº 207/2026 - UDCR/UNERC`, mas nessa ordem o índice do Auli não acha o ano (§6). | user |
| **D-MTCON-5** | **O número da view é conferido com o do título do documento.** Quando a view está malformada (`137`, `068/202-…`, `UCDCR/UNERC`), vale o do documento. Quando só o ano diverge, vale o que bate com a data de aprovação. O que não se resolver por essas duas regras fica fora e é listado. | medição |
| **D-MTCON-6** | **Os 4 pares repetidos viram um documento cada** (183/2020, 201/2020, 026/2021 e 057/2023): os textos são quase idênticos (98,8% ou mais). Fica o que tem a data coerente com o ano do número e, no empate, o primeiro da view. | medição |
| **D-MTCON-7** | **`ementa` = a do texto, quando existe** (regra a partir de maio de 2023); antes, fica vazia. `## resumo` = sinopse do LLM, como nas consultas dos outros estados. `## corpo` = do título até o fim da resposta, sem as assinaturas nem os nomes dos servidores. A imagem no meio do texto vira o endereço dela, como o `kit::html` já faz. | user |
| **D-MTCON-8** | **`trilha` = os assuntos da view**, separados por ` · `, na ordem em que vêm, como na D-PECON-8. O vocabulário é irregular (§4.5) e entra como publicado. A alternativa é a trilha vazia. | user |
| **D-MTCON-9** | **`link` = `https://app1.sefaz.mt.gov.br/sistema/legislacao/respostaconsulta.nsf/0/<UNID>?OpenDocument`**, que abre sem login e não depende da view. | medição |
| **D-MTCON-10** | Registry: `rotulo_consulta = "Solução de Consulta"`, o nome que MT passou a usar, e `prompt_consultas = "prompts/mt-consultas.txt"`. | user |

### Acórdãos

| ID | Decisão | Origem |
| --- | --- | --- |
| **D-CCMT-1** | **As ementas entram na coleção `acordaos`, com o aviso de que MT só publica a ementa**, depois das consultas, num segundo PR. A favor: a coleta custa 15 requisições, o texto traz as razões e a tese, e a coleção cresce sozinha. Contra: são 126 documentos, e o menor tribunal do Auli hoje tem 2.594. A alternativa é começar só com as consultas e voltar aos acórdãos quando houver mais. | user |
| **D-CCMT-2** | **Fonte = a "Consulta de ementas" da Plenária Virtual** (`conecta.sefaz.mt.gov.br/plenarias?id=consulta_ementas`), pela sessão anônima que o site dá a qualquer visitante, no molde do MG (`csm.rs`). | medição |
| **D-CCMT-3** | **Recorte: tudo o que o site publica** (126, desde 04/12/2025). Todas as páginas são lidas em toda rodada. | medição |
| **D-CCMT-4** | Sem `Kind` novo. `tribunal = "CCMT"`, `tribunal_nome = "Conselho de Contribuintes do Estado de Mato Grosso"` e `prompt_acordaos = "prompts/mt-acordaos.txt"`. As ementas não usam sigla nenhuma; "CCMT" segue o "CCMG". | user |
| **D-CCMT-5** | **Identidade = o número do processo** (126 de 126 distintos), porque o site não publica número de acórdão. **Título = `Acórdão CCMT – Processo nº 51521148/2026`.** | user |
| **D-CCMT-6** | **O resultado é gravado por extenso, sempre em relação ao lançamento** (§5.3): `Procedente` → "lançamento mantido"; `Improcedente` → "lançamento cancelado"; `Procedente Parcial` → "lançamento mantido em parte". O termo do site vem junto, entre parênteses. O prompt repete a explicação e manda seguir o dispositivo, porque num caso o site diz "Procedente" e a multa foi reduzida. | medição |
| **D-CCMT-7** | `ementa` = o cabeçalho, até "I. CASO EM EXAME". `## resumo` = o resultado, a data de publicação e o cabeçalho com o dispositivo e a tese, sem LLM. `## corpo` = o texto inteiro da ementa, depois do aviso de que o voto não é publicado. | user |
| **D-CCMT-8** | **O arquivo não é lido, só linkado:** o texto vem do site. Os 126 arquivos foram comparados com ele, e nenhum traz relatório ou voto (§5.4). Um é de outro processo, um não tem texto legível e alguns trazem o CPF do conselheiro na assinatura digital. | medição |
| **D-CCMT-9** | **`link` = o arquivo da ementa no Google Drive**, na forma `https://drive.google.com/file/d/<id>/view`, que abre sem login e sem baixar. O site usa 8 formas de endereço para o mesmo tipo de arquivo; todas trazem o id. | user |

## 2. Fontes avaliadas

| Fonte | Veredito | Por quê |
| --- | --- | --- |
| **`respostaconsulta.nsf`, view `ConsultaData`** | **escolhida para as consultas** | É a "Ferramenta de Busca: Consultas Tributárias" do Portal da Legislação da SEFAZ-MT. Tem 4.053 páginas, de 1990 a 30/11/2026, com o texto inteiro. |
| `respostaconsulta.nsf`, view `ConsultaInteressado` | **não ler** | São os mesmos documentos, com o nome e o CNPJ do consulente (D-MTCON-2). |
| "Ementário: Consultas Tributárias" (`www.sefaz.mt.gov.br/legislacao/SubIndice.aspx?ID=403`) | não lido | O servidor fechou a conexão nas 2 tentativas. Pode ter ementas das consultas anteriores a 2023. Não faz falta: o texto inteiro está na base. |
| **"Consulta de ementas" da Plenária Virtual** (`conecta.sefaz.mt.gov.br`) | **escolhida para os acórdãos** | A página "Recurso voluntário" do site da SEFAZ manda o contribuinte consultar o resultado do julgamento ali. |
| Arquivos no Google Drive | só o link | Um por ementa, com o nome `<processo>_ementa.pdf` (§5.4). |
| Acórdãos anteriores a 12/2025 | não encontrados | O Conselho julga há mais tempo, mas o Portal da Legislação e o site da SEFAZ não têm lista deles. A Plenária Virtual é de 31/07/2025 (Decreto nº 1.590/2025). |
| Sites de terceiros (Normas Brasil, LegisWeb) | descartados | Não são fonte oficial. |

## 3. Acesso

- **`app1.sefaz.mt.gov.br`** (consultas): servidor HCL Domino, HTML e XML gerados no servidor, sem login. Não tem
  `robots.txt` (404). O TLS valida sem âncora embutida. As 171 requisições do estudo levaram 0,5 s em média e 1 s no
  máximo, sem nenhuma falha.
- **A view em XML:** `ConsultaData?ReadViewEntries&ExpandView&Count=1000&Start=<posição>`. Cada resposta traz até 1.000
  linhas, entre as de data (categoria) e as de documento. A rodada seguinte começa na última posição lida. São 7
  requisições e 1,8 MB para a base inteira.
- **`conecta.sefaz.mt.gov.br`** (ementas): portal ServiceNow, como o `atendimento2` do MG. O `robots.txt` diz
  `Disallow: /`, o que não barra a coleta (D-FROTA-ROBOTS). A lista vem em três passos: a página HTML dá o cookie e o
  token `g_ck`; `GET /api/now/sp/page?id=consulta_ementas` dá o widget e a 1ª página; `POST
  /api/now/sp/rectangle/<rectangle_id>?id=consulta_ementas`, com `{"currentPage": n}` e os filtros vazios, dá cada
  página, com 10 ementas. O POST responde **201**, não 200.
- **O AuliBot pode não receber o texto no `conecta`:** no MG, o mesmo sistema marca o AuliBot como robô e omite o texto
  do artigo (`auli_pendencias.md` §42). O nome genérico do estudo recebeu tudo. A 1ª rodada testa o AuliBot; se o texto
  faltar, a saída do MG (o UA do kit) precisa do ok do mantenedor.
- **Custo de uma rodada:**
  - **Consultas:** na 1ª, 7 requisições da lista e 1.533 páginas, cerca de 40 min. Depois, a lista e as inéditas (de 11
    a 32 por mês em 2026).
  - **Sinopse:** 1.529 chamadas ao LLM, cerca de 1 h 10 min pelo ritmo do MG (1.180 em cerca de 55 min).
  - **Ementas:** 15 requisições, menos de 1 min.

## 4. Consultas

### 4.1 O acervo

Contagem pelo ano do número, já sem os 4 repetidos:

| Ano | Consultas | Áreas que responderam |
| --- | --- | --- |
| 2020 | 127 | CRDI/SUNOR 113, CDDF/SUIRP 14 |
| 2021 | 200 | CDCR/SUCOR 161, CDDF/SUIRP 34, CRDI/SUNOR 4, CCAD/SUIRP 1 |
| 2022 | 280 | CDCR/SUCOR 205, CDDF/SUIRP 75 |
| 2023 | 183 | UDCR/UNERC 124, CDCR/SUCOR 46, CDDF/SUIRP 13 |
| 2024 | 273 | UDCR/UNERC |
| 2025 | 266 | UDCR/UNERC |
| 2026 | 200 | UDCR/UNERC, até 30/11 |
| **Total** | **1.529** | |

### 4.2 Numeração e completude

- **Até o começo de 2023, três áreas respondiam**, cada uma com a sua numeração: a CRDI/SUNOR e depois a CDCR/SUCOR,
  sobre o imposto, e a CDDF/SUIRP, sobre obrigações acessórias. Por isso, 117 números aparecem em mais de uma área no
  mesmo ano. Em 2023, por exemplo, a UDCR/UNERC recomeçou do 001, e o 046/2023 existe em três áreas.
- **De 2024 em diante, a série é única e quase completa:** 273 de 289 em 2024, 266 de 276 em 2025 e 200 de 208 em
  2026. As 34 lacunas não têm explicação no site; podem ser consultas não acolhidas ou ainda não publicadas.
- **De 2020 a 2022 as lacunas são muitas** (em 2020, 120 números distintos até o 295). A base não publica todas as
  respostas desses anos, ou os números cobrem outros documentos da área.
- **O nome do documento mudou em outubro de 2026:** até o nº 182/2026 (20/10), na amostra, é "INFORMAÇÃO"; do nº
  186/2026 (também 20/10) em diante, "SOLUÇÃO DE CONSULTA". A série é a mesma.

### 4.3 Erros de digitação da fonte

- **Número da view malformado:** 11 casos entre os 163 lidos, com o número certo no texto. O pior é o `137`, que é a
  Informação nº 120/2022 - CDCR/SUCOR. Os outros são o ano incompleto (`027/202`, `068/202`, `077/202`), a área trocada
  ou invertida (`CDCR/SUNOR`, `DCR/UNERC`, `UCDCR/UNERC`, `UNERC/UDCR`) e a área ausente (`017/2021`).
- **Ano errado no texto:** 161/2026 (o texto diz 2025) e 184/2025 (o texto diz 2024). Aqui a view está certa.
- **Data de aprovação:** em 24 documentos o ano da data não é o do número. Alguns são respostas aprovadas no ano
  seguinte; outros, erro claro (a segunda cópia da 183/2020 está em 25/08/2023, e a primeira, em 25/08/2020).
- **A data da view vem no formato americano** na página do documento (`11/30/2026`). No XML ela vem como `20261130`, sem
  ambiguidade.

### 4.4 O documento

- **Cabeçalho da base:** categoria ("Informações em Processos de Consulta" em todas), número, data da aprovação e uma
  nota fixa ("Os documentos contidos nesta base de dados têm caráter meramente informativo…"), igual nas 163.
- **Texto:** o título, a ementa (quando há), o relatório, os fundamentos e a conclusão ou a resposta aos
  questionamentos. Em 2025 e 2026 as seções são numeradas ("I - RELATÓRIO", "II - FUNDAMENTOS", "III - CONCLUSÃO");
  antes, os títulos variam muito. O corpo não deve depender deles.
- **Ementa:** rara até o começo de 2023 (4 das 42 sorteadas de 2020 a 2022). Da criação da UDCR/UNERC em diante está em
  83 das 84 lidas; a exceção é a 053/2023.
- **Tamanho:** de 2.933 a 47.137 caracteres, com mediana de 12.808. Nenhuma página veio vazia.
- **Imagens e tabelas:** 11 das 163 têm imagem dentro do texto (não foram abertas), que só vira um
  endereço. As tabelas em HTML são lidas pelo `kit::html`, com as células de cada linha separadas por espaço.
- **Uma página pode trazer duas informações:** a 030/2021 (CDCR/SUCOR) diz "Vide abaixo a Informação n° 132/2022 -
  CDDF/SUIRP", e a resposta da outra área vem em seguida, com título e assinaturas próprios. Acontece em 5 das 163
  lidas, de 2020 a 2022. A segunda não tem página própria na base.

### 4.5 Os assuntos

Cada consulta tem em média 3,8 assuntos, separados por ";" na view. São 648 termos distintos, 251 deles usados uma vez
só, com variações do mesmo termo ("Diferencial Alíquota", "Diferencial Alíquotas", "Diferencial de Alíquota"). Os mais
comuns são genéricos ("Obrigação Principal/Acessória", 432 vezes). Servem para situar a consulta, não para navegar por
uma árvore.

### 4.6 Dados pessoais

- **O consulente vem oculto na origem:** "..., empresa estabelecida em .../MT, inscrita no CNPJ sob o n° ...", ou "A
  empresa acima indicada", sem o nome. Nas 163 páginas não há CNPJ nem CPF. Uma, a 180/2021, cita a razão social e a
  inscrição de uma empresa incorporada pelo consulente. Na coleta inteira, 4 das 1.529 trazem o CNPJ de uma empresa
  (§10.1).
- **Os nomes que ficam são os dos servidores que assinam.** Eles saem com o bloco de assinaturas (D-MTCON-7).
- **A view por interessado desfaz a ocultação** (D-MTCON-2). Uma página dela foi aberta no estudo, só para saber o que
  traz; a cópia foi apagada. Vale avisar a SEFAZ-MT, se o mantenedor quiser.

## 5. Ementas do Conselho de Contribuintes

### 5.1 O acervo

- **126 ementas**, publicadas de 04/12/2025 a 15/12/2026, da mais nova para a mais antiga: 1 em 2025 e 125 em 2026, de 2
  a 18 por mês. Todas têm processo, data de publicação, resultado, ementa e arquivo.
- **O ano do processo não é o do julgamento:** 76 são de 2025, 24 de 2024, 18 de 2026, 4 de 2022, 3 de 2023 e 1 de 2020.
- **Só chega ao Conselho o recurso de 300 UPF/MT ou mais.** Abaixo disso, a decisão de 1ª instância é definitiva
  (página "Recurso voluntário" da SEFAZ).
- Quase todas são de ICMS; 10 tratam de ITCD.

### 5.2 O texto

- De 1.764 a 9.046 caracteres, com mediana de 4.049. É mais que uma ementa comum: segue o padrão "I. Caso em exame, II.
  Questão em discussão, III. Razões de decidir, IV. Dispositivo e tese", e no fim lista os dispositivos citados.
- **125 de 126 têm as quatro seções.** A exceção é a do processo 51514971/2026, em texto corrido.
- **O começo varia:** algumas trazem antes o número do processo ("E-Process nº …") e o rótulo "EMENTA", com grafias
  diferentes. As duas linhas saem do texto gravado.
- **10 têm quebra de linha no meio da frase**, herdada do PDF. O kit não tem função para
  juntar essas linhas; entra uma pequena no scraper.

### 5.3 O que o resultado quer dizer

O campo "Resultado" fala do **lançamento** (a cobrança), não do recurso do contribuinte. Conferido com o dispositivo das
126 ementas:

| Resultado no site | Quantas | O que aconteceu com o recurso |
| --- | --- | --- |
| Procedente | 72 | negado em 71; provido em parte em 1 (51391273/2025), que reduziu a multa e manteve o resto |
| Improcedente | 42 | provido em 42: a cobrança caiu |
| Procedente Parcial | 12 | provido em parte em 9; negado em 3, com a decisão de 1ª instância, já parcial, mantida |

Por isso a D-CCMT-6 descreve só o lançamento, e o resumo leva junto o dispositivo, que é o que vale. Dizer "recurso
negado" ou "recurso provido em parte" a partir do campo estaria errado em 4 dos 126.

### 5.4 Os arquivos

Os 126 arquivos foram baixados e comparados com o texto do site:

- **Nenhum tem relatório nem voto.** O arquivo é a mesma ementa, com o timbre do Conselho. O próprio nome diz isso:
  `<processo>_ementa.pdf`.
- **Um só acrescenta conteúdo:** o do processo 51428759/2025 tem um "Resumo" de cerca de 2 mil caracteres que não está
  no site.
- **Quatro não serviriam como fonte:** o do 51431829/2025 é a ementa de outro processo; o do 51439769/2025 é imagem, sem
  texto; o do 51448304/2025 tem a fonte embaralhada; e o do 51420710/2025 é um arquivo assinado (`.p7s`), não um PDF.
- **A assinatura digital de alguns traz o CPF do conselheiro.** É mais um motivo para não guardar esse texto.

### 5.5 Dados pessoais

As ementas chamam a parte de "recorrente" ou "contribuinte". A busca por razão social, CNPJ e CPF achou um caso: a do
processo 51366106/2025 cita o nome de uma empresa. O `auli-anon` anonimiza no caminho até o LLM, como nos outros
tribunais. Os arquivos no Drive trazem assinaturas (§5.4); o texto do site, não.

## 6. Encaixe no Auli

- **Consultas:** um `.md` por consulta em `data/mt/docs/consultas/`. O caminho é `auli-scraper-mt consultas`, depois
  `auli-collections mt sinopse` e depois `scripts/build-packs.sh mt consultas`.
- **Acórdãos:** um `.md` por processo em `data/mt/docs/acordaos/`, depois `scripts/build-packs.sh mt acordaos`, sem
  sinopse.
- **A ordem da lista sai do título** (`chave_cronologica`, em `auli-collections/src/indice.rs`): o ano é o que vem
  depois da última barra. Com `… nº 207/2026 - UDCR/UNERC`, a última barra é a da área, o ano não é achado e a
  consulta vai para o fim da lista. Com a área antes do número (D-MTCON-4), o código atual serve, como nos acórdãos do
  TATE.
- **Nos acórdãos, a lista fica pelo ano do processo**, não pelo do julgamento, porque é o número que o título tem. A
  data de publicação aparece no resumo (D-CCMT-7).
- **Registry, abas e MCP:** a `mt` ganha as coleções em `config/registry.toml` e em `entities.ts`, os prompts e a
  menção ao CCMT nos textos do MCP. **O registry precisa estar na main antes do restart:** sem `tribunal`, os acórdãos
  aparecem no chat como "TARF", o nome padrão.

## 7. Plano

1. **PR 1, consultas:** `consultas.rs` no `auli-scraper-mt` (subcomando `consultas`, fora do `all`), registry, prompt,
   aba e textos do MCP.
2. **1ª coleta das consultas**, sinopse e pack. Conferência de uma amostra de `.md` contra o site.
3. **PR 2, ementas:** `acordaos.rs`, com a sessão anônima no molde do `csm.rs` do MG.
4. **Restart e deploy** pelo mantenedor, conferência em produção e, por fim, as contagens nos manuais.

**Guardas**, todas antes de gravar:

- a view tem menos documentos de 2020 em diante do que na rodada anterior;
- uma página da view não emenda com a anterior (a posição inicial não é a última lida);
- o documento veio sem texto, ou o número dele não se resolve pela D-MTCON-5;
- duas páginas com a mesma identidade e textos diferentes;
- a soma das páginas de ementas não bate com o total de páginas informado, ou um processo se repete;
- um resultado diferente dos três conhecidos;
- uma ementa vazia, que é o sinal de que o portal omitiu o texto (§3).

**Fixtures:** um trecho da view com uma virada de página, uma consulta de 2020 sem ementa, uma "Informação" e uma
"Solução de Consulta" de 2026, a `137` e uma página de ementas, com nomes sintéticos.

**Rodadas seguintes:** a lista é sempre lida da rede e inteira (SC #248, SP/PR #251), porque a data de aprovação tem
erros e uma consulta nova pode não estar no topo. Só a página inédita, pelo UNID, é baixada. Cada requisição usa o
AuliBot, uma de cada vez, com 1 s antes.

## 8. Riscos e pendências

- **Os acórdãos são poucos, e só a ementa.** Quem procurar jurisprudência antiga de MT não vai achar. O aviso no
  documento e o prompt precisam dizer isso.
- **A consulta republicada no mesmo endereço não é percebida:** a view não traz data de modificação. Reler tudo custa 40
  min; uma releitura por ano resolve.
- **Os links do Google Drive parecem colados à mão** (8 formas de endereço). Um arquivo pode sumir ou estar trocado, como
  o do 51431829/2025, e sem ler o arquivo o scraper não percebe. O texto não se perde, porque vem do site; o link, sim.
  O plano B é apontar para a página da consulta de ementas.
- **O AuliBot no `conecta` não foi testado** (§3).
- **As lacunas de 2020 a 2022** (§4.2) não têm explicação. O Ementário, que não abriu, talvez ajude; basta abri-lo no
  navegador.
- **O texto das consultas cita a legislação da época.** O regulamento do ICMS (Decreto nº 2.212/2014) muda com
  frequência; o prompt deve pedir que a resposta diga o ano da consulta.

## 9. Achados laterais (fora do escopo)

- **Consultas de 1990 a 2019:** 2.520 páginas na mesma base, prontas para entrar se o corte de 2020 mudar.
- **`legislacaotribut.nsf`**, no mesmo servidor, tem a legislação tributária de MT. É a candidata natural à coleção
  `legislacao` da `mt`, com a mesma forma de leitura.
- **Decisões Normativas** (001 e 002/2023 do CSRP e 01/2021 da UPTE): três documentos no Portal da Legislação, fora da
  base de consultas.
- **Outros estados vistos na triagem de 21/12** (contagens rápidas, de 2020 em diante):
  - **Espírito Santo:** 5.534 acórdãos do CERF com texto inteiro, listados num JSON aberto
    (`www3.sefaz.es.gov.br/cerf/api/menu`). As consultas não abriram: o endereço do sistema não existe no DNS público.
  - **Goiás:** 693 pareceres em Word e 3.586 acórdãos em dois PDFs de 8.803 e 10.993 páginas, só de 2021 e 2023.
  - **Mato Grosso do Sul:** pelo menos 1.737 acórdãos de 2023 a 2026, com ementa e decisão, sem o voto. Consultas não
    encontradas.

## 10. Implementação das consultas (21/12/2026)

`auli-scraper-mt consultas` (`consultas.rs`), com o registry, o prompt, a aba e os textos do MCP. Rodado sem rede nas 163
páginas guardadas do estudo: **159 consultas, as 4 repetidas puladas e nenhuma página fora**; a segunda rodada não
grava nada. O que saiu do texto foi conferido linha a linha: só as assinaturas.

O que a implementação precisou sobre o §1:

- **A área sai da primeira sigla** (D-MTCON-4). "CDCR/SUNOR" e "UDCR/UERC" são erros da segunda, e a primeira nunca se
  repete entre áreas.
- **A página com duas informações é um documento só**, com o número da primeira (§4.4). O número da segunda aparece no
  corpo, não na lista.
- **A repetida é reconhecida pelo texto** (D-MTCON-6): 95% das palavras em comum. As 4 têm 98,8% ou mais; entre consultas
  diferentes, o máximo na amostra foi 87%.
- **A completude da lista é conferida com a própria view**, que anuncia quantas datas e quantos documentos tem.
- **As imagens que só calçam o recuo** (`/icons/ecblank.gif`) saem; as do texto viram o endereço delas.

### 10.1 A 1ª coleta (21/12/2026)

Com o AuliBot, em cerca de 30 min: as 1.533 páginas de 2020 em diante, com 3 falhas passageiras (conexão resetada,
timeout) refeitas na 2ª tentativa. Saíram 1.472 consultas, as 4 repetidas puladas e **57 páginas fora**, todas por
grafias que as 163 do estudo não tinham. Corrigidas pelo cache:

- **O nome do título sem as primeiras letras** ("NFORMAÇÃO", 13; "FORMAÇÃO", 5), com "Â", sem o til ou no plural. É
  como a página publicada escreve.
- **O número colado ao ano** ("Nº 1842026", 5) e **o ano cortado** ("168/202", 2). O ano cortado só a view completa.
- **A primeira sigla errada ou as duas trocadas** ("GDDF/SUIRP", "UCDCR/UNERC", "UNERC/UDCR", 4): uma tabela das
  grafias, ao lado da das áreas.
- **A área renomeada.** A CRDI/SUNOR virou CDCR/SUCOR em 2021, e a view guarda o nome antigo em 4 informações de 2021
  (056, 091, 134 e 135) cujo título já traz o novo. A numeração da CDCR/SUCOR de 2021 tem exatamente essas 4 lacunas:
  vale o título.
- **O título com ponto no fim ou com a nota "Retificada pela Informação nº 175/2025"** (2).
- **Restos do rótulo "Texto" colados no campo** ("xto", "exto", "Texto"; numa, com a "Nota Explicativa" da base
  antes, 4).
- **A página sem título** (11): começa pela ementa (6, de 2025) ou pelo relato (5, de 2021 e 2022). Entra com o número
  da view e o nome "Informação", o único antes da primeira Solução de Consulta (a 186/2026). De 2026 em diante, ou com
  um título em outra linha, fica fora. Nenhum campo da página diz o tipo: a "Categoria" é a mesma nas 1.533.
- **As assinaturas sem "De acordo" nem "Aprovada"** (5, da CDDF/SUIRP de 2021 a 2023): depois da data, basta que todas
  as linhas sejam nome e cargo.
- **A ementa com o rótulo "ASSUNTO:"** (5 da UDCR/UNERC, que entravam sem ementa).

Rodada de novo sem rede: **1.529 consultas, as 4 repetidas puladas e nenhuma página fora**. Das 1.472 da 1ª rodada,
1.467 saem iguais byte a byte e 5 ganham a ementa; a rodada seguinte não grava nada. 14 testes; os 33 defeitos
reintroduzidos (15 do 1º commit e 18 das grafias novas) são pegos.

**Dados pessoais na coleta inteira:** nenhum CPF. 4 consultas trazem o CNPJ de uma empresa que a fonte não ocultou
(098/2026, 194/2025, 082/2023 e 197/2021), duas com a razão social. Ficam como publicados, como os CNPJs e CPFs do TARF,
do TAT e do TIT; o `auli-anon` os mascara no chat e no MCP.

## 11. Implementação das ementas (23/12/2026)

O `auli-scraper-mt acordaos` (`acordaos.rs`) segue o §3: o GET da página abre a sessão anônima, e um POST por página
traz 10 ementas, a 1ª página também. Para escrever o leitor, a lista inteira foi baixada em 23/12 com o nome genérico
do estudo (14 pedidos): 126 ementas em 13 páginas, as mesmas de 21/12, a mais nova de 15/12/2026.

O texto mostrou mais do que o §5.2 descreve:

- **Uma ementa numa linha só** (51439648/2025), com as seções no meio do texto.
- **O local, a data e a assinatura no fim de 5**, com o nome, o cargo e a matrícula de quem assina; numa, na mesma
  linha do dispositivo. Saem a partir do local, como as assinaturas do CCMG.
- **O timbre do PDF no meio de uma frase** e 8 números de parágrafo sozinhos na linha, numa ementa (51362333/2025).
- **As 10 ementas com a linha quebrada** (§5.2) são emendadas quando a linha seguinte continua em minúscula ou em
  algarismo que não abre parágrafo. Fica uma quebra: "art. 47-E" perdeu o hífen e virou "47" / "E, IV".
- **Uma seção V, "Teses de julgamento"**, em 13; ela entra no resumo com o dispositivo.
- **Um processo de 7 dígitos** (5838446/2020).

Rodado sem rede sobre a lista baixada: **126 ementas, nenhuma fora**. O resumo de 125 traz o dispositivo; o da
51514971/2026, em texto corrido, traz o resultado e o cabeçalho.

**A 1ª coleta com o AuliBot (23/12/2026)** respondeu à pergunta do §3: o portal mandou o texto inteiro. Foram 14
pedidos, em menos de 1 min, e as 126 ementas saíram iguais, byte a byte, às da rodada sem rede. Ficou numa pasta de
teste, fora de `data/mt`.
