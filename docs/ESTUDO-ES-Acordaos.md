# ESTUDO — Acórdãos do Conselho Estadual de Recursos Fiscais do Espírito Santo (coleção `acordaos` da entidade `es`)

**Data:** 2026-12-23. **Estado:** as decisões do §1 foram aprovadas pelo mantenedor em 23/12/2026 e estão implementadas no PR do
`auli-scraper-es acordaos` (§10). A 1ª coleta mostrou formas que a amostra não tinha, e a D-CERF-3 e a D-CERF-6 foram
revistas no PR #282 (§11). A D-CERF-8 foi revista em 26/12/2026: os nomes das partes não são mais gravados (§12).
**Órgão:** o CERF (Conselho Estadual de Recursos Fiscais) julga em 2ª instância os autos de infração da SEFAZ-ES, em
duas Câmaras de Julgamento e no Pleno. A 1ª instância são as Turmas de Julgamento da SUJUP/GETRI. O CERF faz no ES o
papel do TARF no RS, do TAT em SC, do CCRF no PR, do TIT em SP, do CCMG em MG, do TATE em PE e do CCMT em MT.
**Hoje a `es` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** 45 requisições em 23/12/2026 aos sites da SEFAZ-ES, 43 delas ao `www3.sefaz.es.gov.br`, com um
nome de cliente genérico (`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas, e 2 apertos de mão TLS para
ver a cadeia. A lista foi lida inteira (é uma requisição só) e, dos acórdãos, 38 de 2020 a 2026: um sorteado por ano
e órgão, o último de cada Câmara em 2020, 2023 e 2026, e todos os casos fora do padrão que a lista mostra. A triagem
de 21/12 (estudo do MT, §9) já tinha contado 5.534 de 2020 em diante na mesma lista. O AuliBot não foi testado neste
endereço, porque o UA dele leva um e-mail que a sessão do Claude não envia; o coletor da `es` já o usa no Portal ES.
Nada foi gravado em `data/`.

> **TL;DR: fonte limpa e aberta, com 4.529 acórdãos de 2020 a 2026. O que se publica é a ementa e a decisão.**
>
> - **4.529 acórdãos de 2020 a 2026**, listados num JSON aberto (`/cerf/api/menu`, 1,6 MB) e com um HTML por
>   acórdão (Word, Windows-1252, ~15 KB, 0,27 s). Sem login, sem desafio, cadeia TLS completa.
> - **O 5.534 da triagem estava inflado:** a pasta de 2020 traz duas cópias de 2021 (730 e 275 arquivos). Sem elas,
>   2020 tem 478.
> - **O texto publicado é a ementa e a decisão, sem o relatório e o voto** (34 de 34 na amostra). A mediana é de 3 mil
>   caracteres e cresce de ~2.400 em 2020 para ~4.300 em 2026.
> - **O número se repete no mesmo ano:** cada Câmara numera do 1, e o Pleno numera à parte o recurso de revista e o
>   voluntário. A identidade precisa do órgão (D-CERF-3).
> - **Todas as fontes do número erram às vezes:** a linha "Publica Acórdão nº NNN/AAAA" que abre cada acórdão, o
>   título do bloco, o nome do arquivo, a pasta e o rótulo da lista. A identidade sai da combinação delas (D-CERF-3,
>   revista no §11).
> - **"Provido" não diz quem ganhou:** depende de quem recorreu. Quem diz é "ação fiscal procedente / improcedente /
>   parcialmente procedente", presente em 32 de 34. O texto gravado diz isso por extenso (D-CERF-6).
> - **~4.520 documentos** depois de tirar as erratas avulsas e as cópias. A 1ª coleta leva ~1 h 40 min; depois,
>   ~45 por mês.
> - **As consultas formais do ES não são públicas:** o sistema (`apex.sefaz.es.gov.br`) não existe no DNS público.
>   (Corrigido em 25/12/2026: os pareceres da GETRI são públicos, noutro endereço; ver
>   [ESTUDO-ES-Consultas.md](ESTUDO-ES-Consultas.md).)

## 1. Decisões (aprovadas em 23/12/2026)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CERF-1** | **Os acórdãos do CERF de 2020 em diante entram na coleção `acordaos` da `es`, num PR só** (scraper, registry, prompt, aba e MCP), como o CCRF/PR e o TIT/SP. São ~4.520. Os 10.095 de 1999 a 2019 ficam de fora, como o corte de 2020 do SP e do RS. | user |
| **D-CERF-2** | **Fonte:** `GET /cerf/api/menu` (a árvore inteira) e um `GET` por acórdão em `/cerf/doc/ACÓRDÃOS/<pasta do ano>/<caminho>`, com o caminho codificado inteiro, barras incluídas (`%2F`), como faz o `menu.js` do site. AuliBot do coletor da `es` e 1 s entre as requisições. O HTML fica em cache por endereço; a rodada de atualização só baixa os endereços novos. | medição |
| **D-CERF-3** | **Identidade = (ano, órgão, tipo no Pleno, número), lida da linha "Publica Acórdão nº NNN/AAAA, da <órgão>"** da instrução de serviço que abre o texto. A pasta, o nome do arquivo e o rótulo da lista servem só de conferência: na amostra, 2 títulos internos com o ano errado, 1 rótulo com o número errado e 2 arquivos na pasta de outro ano (§4.3). No Pleno, o tipo vem da subpasta e é conferido com a 1ª linha do bloco ("RECURSO DE REVISTA" ou "RECURSO VOLUNTÁRIO"). A mesma identidade duas vezes: com texto igual, fica um documento; com texto diferente, a rodada para, salvo os dois casos da D-CERF-4. **Revista na 1ª coleta (§11):** a linha "Publica" errou em 23 dos 4.523 arquivos, copiada do arquivo anterior ou digitada errado, e o título do bloco errou em 4, com o nome do arquivo junto em 2. O número e o ano saem de três fontes: a linha "Publica" e o título do bloco propõem, o nome do arquivo só confirma; vale a leitura com o ano da pasta e, entre elas, a mais repetida; o empate é problema. O órgão sai do título do bloco e é conferido com a pasta. | medição |
| **D-CERF-4** | **Ficam de fora** as subpastas `2021` e `2021 - Copia` dentro de 2020 (cópias: 729 e 274 arquivos têm o mesmo nome na pasta de 2021) e os 6 arquivos "Errata" avulsos, que corrigem um campo de outro acórdão (a inscrição, o número ou os apensos). Quando existe a versão corrigida do acórdão (`AC049_2020-ERRATA.htm` ao lado de `AC049_2020.htm`), fica a corrigida. O arquivo "parte 02" (`AC140_2021-parte 02.htm`, os votos do 140/2021) entra no fim do corpo do acórdão 140/2021. | medição |
| **D-CERF-5** | **Título `Acórdão CERF <órgão> nº NNN/AAAA`:** `Acórdão CERF 1ª Câmara nº 260/2020`, `Acórdão CERF 2ª Câmara nº 288/2026`, `Acórdão CERF Pleno (Revista) nº 001/2026`, `Acórdão CERF Pleno (Voluntário) nº 003/2025`. O órgão vem antes do número, como no TATE (`Acórdão 1ª TJ nº 0084/2025`), e o índice da aba lê (ano, número) sem mudar o `indice.rs`, que ganha só os casos de teste. | medição, precedente |
| **D-CERF-6** | **Resultado por extenso, sobre a cobrança:** "ação fiscal procedente" vira "cobrança mantida", "improcedente" vira "cobrança cancelada" e "parcialmente procedente" vira "cobrança mantida em parte". Lido da decisão ("julgou", "julgando" ou "julgar … a ação fiscal") ou, se ela não diz, da manchete da ementa; onde há as duas, concordam (31 de 31). Sem nenhuma (anulação, diligência: 2 de 34), o resumo diz "sem decisão sobre a cobrança" e repete o começo da decisão. **Revista na 1ª coleta (§11):** a manchete diz outra coisa que a decisão em 9 dos 4.519; a decisão manda, e, com mais de uma votação, vale a última. A votação também vai por extenso: unanimidade, maioria ou voto de desempate do presidente (9 de 34 não foram unânimes). "Provido" nunca é traduzido sozinho. | precedente (D-CCMT-6) |
| **D-CERF-7** | **Texto gravado:** `ementa` = a manchete em maiúsculas da EMENTA. `## resumo` = a linha do resultado, a votação, a data de publicação no DIO/ES e os parágrafos da ementa, sem LLM, como nas ementas do CCMT. `## corpo` = do tipo do recurso ("RECURSO VOLUNTÁRIO") até o fim da decisão. Saem a instrução de serviço do começo (fórmula de publicação) e, do fim, a lista de quem participou da sessão, o local e a data e as assinaturas, como no CCMT e no CCMG. | medição, precedente |
| **D-CERF-8** | **Os dados das partes ficam como publicados:** o nome do recorrente (empresa ou pessoa), a inscrição estadual e o advogado (19 de 34). Precedente: RS, SP, MG e PE guardam a parte, e PE guarda o advogado. O CPF de pessoa física aparece (1 de 34); o `auli-anon` o mascara no chat e no MCP, não no `.md`. A alternativa é tirar a linha do advogado e mascarar o CPF no `.md`. **Revista em 26/12/2026 (§12):** vale aqui a regra do DF (D-TARFDF-9). As linhas das partes dizem o papel ("o contribuinte" ou "a Fazenda Pública Estadual"), a do advogado sai, o nome de pessoa no texto vira "[NOME OMITIDO]" e o CPF, "[CPF omitido]". A inscrição estadual e o CNPJ ficam. | user |
| **D-CERF-9** | **As 5 súmulas do CERF (2005 a 2017) entram na mesma coleção**, com o título `Súmula CERF nº 004/2015`, fora do corte de ano: estão em vigor e os acórdãos as citam (a 04/2015 e a 02/2010 na amostra). São 5 requisições. O formato delas não foi lido; se não couber, ficam de fora. A alternativa é deixá-las de fora já. | user |
| **D-CERF-10** | **Registry:** `tribunal = "CERF"`, `tribunal_nome = "Conselho Estadual de Recursos Fiscais do Espírito Santo"`, `prompt_acordaos = "prompts/es-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o resultado (D-CERF-6), que o texto é a ementa e a decisão, e o caminho do processo: Turma da SUJUP/GETRI, depois Câmara do CERF, e o Pleno pelo recurso de revista ou pelo voluntário ao Pleno. | precedente |

## 2. Fontes avaliadas

| Fonte | Situação | Observação |
| --- | --- | --- |
| Consulta On-line aos Acórdãos (`www3.sefaz.es.gov.br/cerf/`) | **usada** | A lista em JSON e um HTML por acórdão. O site de entrada (`sefaz.es.gov.br`, menu do CERF, "Acórdãos e Pautas") aponta para ela. |
| Súmulas, na mesma árvore | **usada** (D-CERF-9) | 5 arquivos, de 2005 a 2017. |
| Pautas, na mesma árvore (2014 a 2027) | fora | Pauta das sessões, não decisão. |
| Consultas formais da GETRI | **não publicadas** (corrigido em 25/12/2026, ver o resumo acima) | O sistema citado nos Informativos GETRI (`apex.sefaz.es.gov.br`) não existe no DNS público (21/12 e 23/12). A página `internet.sefaz.es.gov.br/informacoes/getri/consulta.php` não respondeu em 20 s, e `sefaz.es.gov.br/consulta-tributaria` dá 404. |
| Informativos GETRI (PDFs mensais) | não lidos | Trazem exemplos de pareceres, não o acervo. Candidato a estudo próprio. |
| Pareceres normativos (`www3.sefaz.es.gov.br/legislacao/api/menu`) | fora | Atos normativos, não consultas; mesma tecnologia de lista em JSON. |

## 3. Acesso

- **Sem login nem desafio.** O `robots.txt` do `www3` redireciona (302) para o site principal; vale a D-FROTA-ROBOTS.
- **TLS 1.2 com ECDHE-RSA-AES128-GCM e a cadeia completa:** a folha `*.sefaz.es.gov.br`, a Sectigo OV R36, a R46 e a
  USERTrust RSA. Não precisa de âncora embutida nem de `native-tls`.
- **A lista tem 1,6 MB e veio em 1,3 s.** Cada acórdão regular tem de 8 a 21 KB (15 KB em média, com o "parte 02" de
  144 KB) e veio em 0,27 s em média; os 38 responderam 200.
- **O cabeçalho declara dois charsets** (`text/html; charset=windows-1252; charset=utf-8`), e o corpo é Windows-1252
  nos 38, salvo pelo Word ("Microsoft Word 15 (filtered)"). O coletor decodifica sempre como Windows-1252.
- **O endereço:** o `menu.js` monta `/cerf/doc/<categoria>/<ano>/<caminho>` com `encodeURIComponent` em cada parte,
  então as barras do caminho viram `%2F`. Com as barras normais, o endereço dá 404, que foi o que a triagem de 21/12
  encontrou.
- **Custo:** a 1ª coleta são ~4.525 requisições, ~1 h 40 min com 1 s entre elas, e ~68 MB. Depois, a lista e os
  novos: em 2026, ~45 por mês.

## 4. O acervo

### 4.1 A contagem

De 2020 a 2026, sem as duas cópias de 2021 que estão na pasta de 2020:

| Ano | 1ª Câmara | 2ª Câmara | Pleno | Total |
| --- | ---: | ---: | ---: | ---: |
| 2020 | 263 | 215 | 0 | 478 |
| 2021 | 411 | 403 | 31 | 845 |
| 2022 | 384 | 539 | 16 | 939 |
| 2023 | 287 | 333 | 3 | 623 |
| 2024 | 250 | 264 | 24 | 538 |
| 2025 | 266 | 279 | 12 | 557 |
| 2026 (até 23/12) | 253 | 288 | 8 | 549 |
| **Total** | **2.114** | **2.321** | **94** | **4.529** |

- No Pleno, 33 são recursos de revista e 61 são recursos voluntários ao Pleno.
- A árvore inteira tem 15.629 arquivos de acórdãos, de 1999 a 2026; 10.095 são de antes de 2020.
- Dos 4.529, 6 são erratas avulsas, 1 é a versão original de um acórdão que tem a corrigida ao lado, 1 é o "parte 02"
  e 1 é cópia na pasta de outro ano: sobram **~4.520 documentos**.

### 4.2 A numeração

- **Cada Câmara numera do 1 a cada ano, e o Pleno numera à parte a revista e o voluntário.** O 001/2023 existe no
  Pleno duas vezes, um de cada tipo, e o número 100 de 2025 existe nas duas Câmaras.
- **As sequências estão quase completas.** De 2020 a 2026 faltam só 2 números, os dois na 2ª Câmara (o 059/2021 e o
  144/2023), e só 3 se repetem na mesma Câmara: o 049/2020 (original e versão corrigida), o 140/2021 (o "parte 02") e o 193 da
  2ª Câmara na pasta de 2024 (a cópia do 193/2026).

### 4.3 O que a amostra mostrou fora do padrão

| Caso | Arquivo | O que é | Tratamento |
| --- | --- | --- | --- |
| Cópias de 2021 na pasta de 2020 | `2020/2021/…` (730), `2020/2021 - Copia/…` (275) | O mesmo nome de arquivo existe na pasta de 2021 (729 e 274) | fora (D-CERF-4) |
| Errata avulsa | `Errata AC049-2020.htm` e mais 5 | "Onde se lê … leia-se …", um campo de outro acórdão, 245 a 710 caracteres | fora (D-CERF-4) |
| Versão corrigida | `AC049_2020-ERRATA.htm` ao lado de `AC049_2020.htm` | O acórdão inteiro com a inscrição estadual corrigida e a data da errata | fica a corrigida (D-CERF-4) |
| Parte 2 | `AC140_2021-parte 02.htm` | 55 mil caracteres: o voto do relator e o voto de desempate do 140/2021 | entra no corpo do 140/2021 (D-CERF-4) |
| Ano errado no título interno | `2025/…/AC035_2024 V Hudson.htm` e `AC036_…` | A instrução de serviço diz "Publica Acórdão nº 035/2025", de 24/02/2025; o título do bloco diz "035/2024" | identidade pela instrução (D-CERF-3) |
| Pasta de outro ano | `2024/Segunda Câmara/AC193_2026 O Marco OK.htm` | O 193/2026, que também está na pasta de 2026 | uma cópia; guarda de identidade (D-CERF-3) |
| Rótulo errado na lista | `2023/Primeira Câmara/AC227_2023.htm` | A lista diz "ACÓRDÃO N.º 226/2023"; o texto e o arquivo dizem 227 | identidade pelo texto (D-CERF-3) |

- **O nome do arquivo carrega o fluxo interno do Conselho:** prenomes de conselheiros e letras ("V Luiz", "O
  Bismarck", "rep", "OK"). Pode mudar entre uma rodada e outra. Por isso a identidade nunca sai dele: um arquivo
  renomeado custa um download a mais, e a guarda de identidade impede o documento repetido. Os 32 arquivos que terminam
  em "rep" não repetem número na lista.

## 5. O documento

### 5.1 A estrutura

Os 34 acórdãos regulares da amostra (sem as 3 erratas e o "parte 02") seguem a mesma ordem:

1. A **instrução de serviço** do presidente do CERF: "Publica Acórdão nº NNN/AAAA, da <órgão>" e a fórmula
   "Art. 1.º Publicar o Acórdão …".
2. O **tipo do recurso** ("RECURSO VOLUNTÁRIO", "RECURSO DE REVISTA") e o **cabeçalho**: número e órgão, processo e
   apensos, auto de infração, inscrição estadual, recorrente, recorrida (a decisão de 1ª instância ou o acórdão da
   Câmara) e, em 19 de 34, o advogado.
3. A **EMENTA:** uma manchete em maiúsculas, com o resultado no fim (no 001/2026: "… ILICITUDE CARACTERIZADA – AÇÃO
   FISCAL PROCEDENTE – RECURSO DE REVISTA CONHECIDO E PROVIDO – ACÓRDÃO Nº 017/2025 DA SEGUNDA CÂMARA DE JULGAMENTO
   REFORMADO."), e os parágrafos com as razões.
4. A **DECISÃO:** "ACORDA a Primeira Câmara de Julgamento … em conhecer do recurso e, à unanimidade, negar-lhe
   provimento, para manter a decisão de primeira instância, que julgou procedente a ação fiscal …". Termina com "de
   conformidade com o relatório e voto do conselheiro relator, que ficam fazendo parte integrante do presente julgado".
5. **Quem participou da sessão, o local e a data, as assinaturas e "DIO/ES: dd/mm/aaaa"**, a data da publicação no
   Diário Oficial (34 de 34).

**O relatório e o voto não são publicados** (34 de 34), embora a decisão diga que fazem parte do julgado. A exceção é o
"parte 02" do 140/2021.

### 5.2 O tamanho

A mediana é de 3.065 caracteres de texto e cresce com os anos: 2.412 em 2020, 2.567 em 2021, 2.479 em 2022, 3.031 em
2023, 3.221 em 2024, 3.432 em 2025 e 4.324 em 2026. O menor regular tem 1.963 e o maior, 5.508.

### 5.3 O que o resultado quer dizer

- **"Provido" e "improvido" falam do recurso, e o recurso pode ser de qualquer lado.** No voluntário, quem recorre é o
  contribuinte; na revista, muitas vezes a Fazenda (o 001/2026: "recorrente: Fazenda Pública", provido, "julgando
  procedente a ação fiscal"). Lido sem saber quem recorreu, "provido" inverte a resposta.
- **"Ação fiscal procedente" diz quem ganhou:** a cobrança foi mantida. Está na manchete da ementa em 32 de 34 e na
  decisão em 31; onde há as duas, concordam.
- **Na amostra:** 20 procedentes, 7 parcialmente procedentes, 4 improcedentes, 1 só com a manchete e 2 sem decisão
  sobre a cobrança (uma anulação de acórdão e um julgamento suspenso para diligência).
- **9 de 34 não foram unânimes:** por maioria ou pelo voto de desempate do presidente. Às vezes há duas votações, uma
  da preliminar e outra do mérito.

### 5.4 Dados pessoais

- **O recorrente** é quase sempre empresa. Na amostra, 1 de 34 é pessoa física, com o CPF no cabeçalho; outros são
  firmas individuais com o nome do titular ("… EPP").
- **O advogado** aparece em 19 de 34.
- **Os conselheiros, o presidente e o representante da Fazenda** aparecem na lista de quem participou e nas
  assinaturas. Saem com elas (D-CERF-7).
- **O precedente** é guardar a parte como publicada (D-CERF-8): RS, SP, MG e PE fazem isso, e PE guarda o advogado.
  Deixou de valer aqui em 26/12/2026 (§12).

## 6. Encaixe no Auli

- **Coleção `acordaos`, sem `Kind` novo:** a mesma dos outros oito tribunais. O `buscar_acordaos` do MCP passa a aceitar
  a `es`, e a aba Acórdãos aparece para o ES.
- **Registry e prompt:** os da D-CERF-10. O `entities.ts` é regerado pelo `gen-frontend-entities.mjs`.
- **Índice da aba:** o título da D-CERF-5 ordena por (ano, número) sem mudar o `indice.rs`, que ganha casos de teste
  (`Acórdão CERF 2ª Câmara nº 288/2026` → (2026, 288); `Acórdão CERF Pleno (Revista) nº 001/2026` → (2026, 1)).
- **Resumo sem LLM** (D-CERF-7): o pack sai do `build-packs.sh es acordaos`, sem `auli-collections es sinopse`.
- **Manuais:** o CERF entra na lista de tribunais, com o número de acórdãos.

## 7. Plano

1. **PR único** (D-CERF-1): `acordaos.rs` no `auli-scraper-es`, com o subcomando `acordaos`. Ele lê a lista, aplica os
   filtros da D-CERF-4, baixa com cache, lê a identidade (D-CERF-3), monta o texto (D-CERF-7) e o resultado
   (D-CERF-6). Testes com acórdãos reais pequenos, com os nomes trocados, e mutação. Mais o registry, o prompt, a aba,
   o MCP, a documentação e os casos do `indice.rs`.
2. **1ª coleta numa pasta de teste**, com o AuliBot e o OK do mantenedor (~1 h 40 min). Conferir contra a amostra deste
   estudo e listar o que a rodada recusar.
3. **Depois do merge:** coleta em `data/es`, `scripts/build-packs.sh es acordaos`, restart e deploy pelo mantenedor, e
   os manuais.

## 8. Riscos e pendências

- **O AuliBot não foi testado no `www3`.** O Portal ES o aceita; se o `www3` barrar, a decisão volta ao mantenedor.
- **4.491 acórdãos não foram lidos.** Outras grafias do cabeçalho, da decisão ou da manchete podem aparecer. O coletor
  para com uma lista clara do que não reconheceu, sem adivinhar.
- **O nome do arquivo muda com o fluxo interno.** O cache por endereço refaz o download, e a guarda de identidade
  impede o repetido.
- **Errata publicada depois da coleta:** a avulsa fica de fora (D-CERF-4), então a correção não chega ao `.md`. A versão
  corrigida, num endereço novo, fica no lugar da original na rodada, mas o `.md` que já existe não é regravado: a
  correção só chega se o arquivo for apagado e coletado de novo.
- **Sem o relatório e o voto**, a fundamentação completa não está no acervo. O prompt deixa isso claro.

## 9. Achados laterais (fora do escopo)

- **Pautas das sessões** (2014 a 2027) na mesma árvore.
- **Pareceres normativos** na árvore da legislação (`/legislacao/api/menu`), com a mesma tecnologia.
- **Informativos GETRI:** os PDFs mensais citam pareceres das consultas; podem render um estudo próprio se as consultas
  continuarem fechadas.
- **O acervo de 1999 a 2019** (10.095 arquivos) está na mesma lista, se o corte de 2020 um dia mudar.

## 10. Implementação (23/12/2026)

O `auli-scraper-es acordaos` (`acordaos.rs`) segue o §3 e as decisões do §1. Para escrever o leitor, além dos 38
acórdãos do estudo, foram baixados com o nome genérico as 5 súmulas e o acórdão 258/2020, que a lista marca como NULO
(6 pedidos; 51 no total).

O texto mostrou quatro coisas que o estudo não tinha:

- **O acórdão anulado.** O 258/2020 (rótulo "ACÓRDÃO N.º 258/2020-NULO", 1 dos 4.529) traz, depois do DIO,
  "Acórdão258/2020 NULO" e "EDITAL 08.04.2021". Fica de fora: um acórdão nulo não é jurisprudência.
- **A ação fiscal procedente com o auto de infração parcialmente subsistente** (3 de 34, todos de 2026): a infração
  ficou, e a multa foi limitada por retroatividade benigna. "Cobrança mantida" seria falso; o resultado diz "cobrança
  mantida em parte (ação fiscal procedente; auto de infração parcialmente subsistente)". É um refinamento da D-CERF-6,
  que lê o resultado da ação fiscal; o resto dela fica como aprovado.
- **O formato das súmulas** (D-CERF-9): o timbre, a linha "SÚMULA N.º 001 DO CONSELHO …, APROVADA, À UNANIMIDADE, EM
  SESSÃO PLENÁRIA REALIZADA NO DIA 18/02/2005", às vezes o processo, o ENUNCIADO e as assinaturas. Cabe: `ementa` = o
  enunciado, o resumo diz a data da aprovação, e o corpo vai da linha da súmula ao fim do enunciado.
- **A intimação depois da decisão** (2 de 34, de 2020): "Fica o sujeito passivo intimado …". Sai do corpo com a sessão.

Rodado sem rede sobre a amostra (36 arquivos de acórdãos e as 5 súmulas; as 3 erratas avulsas da amostra ficam de fora
sem baixar): **33 acórdãos e 5 súmulas**, o nulo fora, o 049/2020 com a versão corrigida e as duas datas, o "parte 02"
no fim do 140/2021. Os resultados: 16 cobranças mantidas, 3 mantidas em parte com o auto parcialmente subsistente, 8
mantidas em parte, 4 canceladas e 2 sem decisão sobre a cobrança (a anulação do 001/2024 e a diligência do 140/2021).

## 11. A 1ª coleta e o leitor refeito (23/12/2026)

A 1ª coleta, com o AuliBot, baixou as 4.528 páginas da lista em 1 h 23 min, sem nenhum aviso de rede, e parou na
guarda: **86 arquivos não reconhecidos, nada gravado**. A amostra de 38 do estudo não tinha nenhum deles. Com o HTML
todo em cache, o leitor foi refeito sobre os 4.523 arquivos, sem rede:

| O que o texto tinha | Arquivos | O leitor agora |
| --- | --- | --- |
| A mesma identidade duas vezes, com textos diferentes | 21 pares | a identidade de três fontes (abaixo) |
| O rótulo EMENTA sozinho na linha, e a manchete na seguinte | 19 | a manchete é a linha seguinte |
| A decisão e a manchete com resultados diferentes | 14 | a decisão manda (abaixo) |
| Sobra do Word antes da lista da sessão (".Participaram", "P Participaram", "PParticiparam", "Par Participaram"), ou nenhuma lista | 12 | o fim aceita a sobra e, sem a lista, o "Vitória, <data>" |
| Sem o rótulo DECISÃO: a decisão abre direto no "ACORDA" | 9 | a decisão começa no "ACORDA" |
| A linha "Publica" grudada no fim da anterior ("… DE 2021.6Publica"), ou sem a barra ("1812023") | 4 | a "Publica" vale em qualquer ponto da linha e é só uma das fontes |
| Sem o rótulo EMENTA (3), ou com sobra na frente (".EMENTA:", 1) | 4 | sem o rótulo, a manchete é a linha em maiúsculas, com tópicos separados por travessão, entre um campo do cabeçalho e as razões |
| O tipo do recurso grudado no "Art. 1.º", ou sem o R ("ECURSO VOLUNTÁRIO") | 2 | o tipo é a linha antes do título do bloco, ou o fim dela depois de ":" |
| O "Art. 1.º" engolido por uma nota de rodapé | 1 | o bloco começa no título "ACÓRDÃO N.º …", e não no "Art. 1.º" |

**A identidade (D-CERF-3, revista).** As 21 identidades repetidas eram a linha "Publica" copiada do arquivo anterior:
o título do bloco e o nome do arquivo diziam o número certo, e o vizinho tinha o mesmo número em todas as fontes. Na
lista inteira, a "Publica" e o título do bloco divergem em 27 arquivos. Em 23, o título e o nome do arquivo concordam,
e quem erra é a "Publica" (copiada, ou "13" por 163, "1490" por 149, "726" por 276). Nos outros 4, quem erra é o
título: o "013/2010" num acórdão de 2021, o "004/2025" no voluntário ao Pleno 004/2026 e os "035/2024" e "036/2024"
da pasta de 2025, que também estão no nome do arquivo (o modelo de 2024). Estes dois são o 035 e o 036 de 2025,
publicados em 26/02/2025, entre o 034/2025 e o 037/2025; os de 2024 existem, com outros processos. Nenhuma fonte
sozinha acerta todos os casos. A regra que acerta: **a "Publica" e o título do bloco propõem o número e o ano, e o
nome do arquivo só confirma uma das propostas; vale a leitura com o ano da pasta e, entre elas, a mais repetida; o
empate é problema.** O órgão sai do título do bloco e é conferido com a pasta. 24 acórdãos saem com um número
diferente do da "Publica": os 23 em que ela erra e o 181/2023, em que ela vem sem a barra. Cada Câmara fica com a
numeração de cada ano completa, menos o 258/2020 (o nulo) e o 059/2021 e o 144/2023 da 2ª Câmara, que não estão na
lista do site.

**O resultado (D-CERF-6, revista).** Dos 14 ambíguos, 3 tinham duas votações ("1) Em primeira votação – recurso de
ofício … 2) Em segunda votação – recurso voluntário"), cada uma com o seu resultado, e o da última é o da manchete. 2
tinham o erro de digitação "julgando parcialmente a procedente a ação fiscal". Nos 9 restantes, a manchete diz outra
coisa que a decisão: "AÇÃO FISCAL PROCEDENTE" na manchete e "julgou parcialmente procedente a ação fiscal e
parcialmente subsistente o auto de infração" na decisão, ou o contrário. A decisão é a parte que decide; a manchete é
o resumo do relator. **A decisão manda; com mais de uma votação, vale a última; a manchete só conta quando a decisão
não fala da ação fiscal.** Dois resultados numa decisão sem "segunda votação" continuam problema: um deles pode ser o
da primeira instância, citado de passagem.

**A manchete sem o rótulo** foi conferida nos 4.500 acórdãos que têm o rótulo: tirado o rótulo, a regra acha a mesma
linha em 4.269 e nenhuma nos outros 231, que parariam a rodada. Nunca acha uma linha errada.

**A rodada sem rede:** **4.524 documentos**, 4.519 acórdãos e as 5 súmulas, o nulo fora e nenhum problema. Comparado
arquivo por arquivo com o leitor do PR #281: 4.432 documentos iguais, 65 que ele não reconhecia, 23 com o título
corrigido e 1 com o corpo diferente. O 232/2025 da 2ª Câmara tem duas linhas de tipo, e o corpo começa agora pela
certa, "RECURSOS DE OFÍCIO E VOLUNTÁRIO". Os resultados: 1.998 cobranças mantidas, 1.360 mantidas em parte, 727
canceladas e 434 sem decisão sobre a cobrança. Os testes passaram a 13, com as formas acima; 17 defeitos reintroduzidos
de propósito, todos pegos.

## 12. Os nomes das partes (26/12/2026)

O mantenedor estendeu ao ES a regra do DF (D-TARFDF-9), e a D-CERF-8 mudou: o nome não ajuda a achar a tese, e o acervo
nomeava pessoas físicas, algumas com o CPF. O coletor usa o `kit::pessoais`, como o DF, SE e PI, sobre um leitor do
cabeçalho do CERF:

- **As linhas das partes dizem o papel.** "SUJEITO PASSIVO", "RECORRENTE(S)" e "RECORRIDA(O)" trazem "o contribuinte" ou "a
  Fazenda Pública Estadual", para empresa e para pessoa. A Turma que recorre de ofício e a decisão recorrida ficam como
  publicadas ("RECORRENTES: QUINTA TURMA DE JULGAMENTO DA SUJUP/GETRI e o contribuinte"). Nenhum cabeçalho traz
  responsável solidário.
- **Saem** a linha do advogado, com a OAB e também nos votos do "parte 02", e a "NOVA RAZÃO SOCIAL". O CPF vira "[CPF omitido]", também o que o CERF já mascarava pela
  metade e o que vem com o rótulo "CNPJ".
- **No texto,** o nome de pessoa vira "[NOME OMITIDO]": o da parte repetido e o de quem o texto apresenta. O kit procura
  "Sr.", "sócio", "Advogado:" e o nome seguido do CPF ou da OAB. O ES tem três formas a mais: "os bens deixados por FULANO
  DE TAL", "emitida por FULANO DE TAL – ME" e "Assistência: FULANO DE TAL e BELTRANO DE TAL".
- **Ficam** a inscrição estadual, o CNPJ, a empresa citada no meio do texto, e quem julga, relata um precedente ou fala
  pelo Estado.
- **O resultado, o título, o número, as datas e as votações não mudam:** o resultado é lido do texto publicado, antes de os
  nomes saírem.
- **A linha do cabeçalho sem um campo conhecido para a rodada.** O CERF erra a digitação dos rótulos ("SUUJEITO PASSIVO",
  "SUJEIRTO PASSIVO"), e um erro novo ("RECORENTE: FULANO DE TAL") deixaria o nome passar. O acórdão vai para a lista dos
  não reconhecidos, nada é gravado, e a forma nova entra no coletor. Nenhum dos 4.519 de hoje cai nela.

**A rodada sem rede, comparada documento por documento com o acervo em produção:** 4.524 documentos com os mesmos nomes de
arquivo; as 5 súmulas iguais e os 4.519 acórdãos com o cabeçalho novo. Nenhum título, link ou linha de resultado mudou.

| O que mudou | Acórdãos |
| --- | --- |
| O papel no lugar do nome, em uma ou mais linhas do cabeçalho | 4.519 |
| A linha do advogado saiu | 2.799 (1 sem o rótulo) |
| O CPF mascarado | 93 |
| A "NOVA RAZÃO SOCIAL" saiu | 2 |
| Nome de pessoa no texto | 5 (7 trechos, 5 pessoas) |

**O que ficou à vista.** As buscas no acervo novo (as palavras dos nomes que saíram, os tratamentos, "sócio", "advogado" e
"herdeiro", os números com forma de CPF) não acham pessoa particular. Não há placa, e-mail, telefone nem endereço de
pessoa. Restam a inscrição estadual (4.391 acórdãos) e o CNPJ (32). O nome do arquivo, no link, só traz o prenome de
conselheiros. O link abre a página do CERF, que publica os nomes.

**O acervo já gravado não se corrige sozinho:** a rodada não regrava um `.md` que existe. Para valer em produção, a pasta
`data/es/docs/acordaos` é refeita com `--usecache`, e depois vem o `scripts/build-packs.sh es acordaos`.

**A revisão independente achou quatro defeitos,** corrigidos: o número da OAB que restava nos votos do "parte 02"; a linha
do cabeçalho com o rótulo errado, que passava calada; o nome com algarismo na linha "RECORRIDO", tomado por uma resolução; e
a Turma que recorre junto com uma pessoa, que ia para a lista dos nomes e sairia do texto. Só o primeiro aparecia no acervo.

Cinco testes novos, com nomes fictícios, cobrem cada forma do cabeçalho, a linha não reconhecida, a Turma no texto, as
pessoas do texto e os votos do "parte 02"; 42 defeitos reintroduzidos de propósito na 1ª versão e 24 na revisão, todos
pegos.
