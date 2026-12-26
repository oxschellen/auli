# ESTUDO — Acórdãos do Conselho Estadual de Recursos Fiscais do Amapá, e as consultas que não são publicadas (coleção `acordaos` da entidade `ap`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar. Os nomes (D-CERFAP-9) ele já decidiu, em
25/12/2026. **Implementado e coletado em 26/12/2026 (§10);** o que a implementação corrigiu está marcado no texto.
**Órgão:** o CERF/AP (Conselho Estadual de Recursos Fiscais) julga em 2ª instância os lançamentos da SEFAZ-AP: o recurso
voluntário do contribuinte e o recurso de ofício da decisão da JUPAF (a Junta de Julgamento, 1ª instância) contrária à
Fazenda. Faz no Amapá o papel do CERF no ES e do TAT no MS. As consultas dos contribuintes são respondidas pela COTRI
(Coordenadoria de Tributação) com um Parecer Fiscal, que não é publicado.
**Hoje a `ap` tem** `servicos`, sem consultas nem acórdãos.

**Como foi feito:** cerca de 470 requisições em 24 e 25/12/2026 ao `sigdoc.ap.gov.br` e ao portal da SEFAZ-AP, contando
a triagem, com um nome de cliente genérico (`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas. As pastas dos
7 anos foram lidas inteiras e **dos 208 PDFs só um não veio (o site responde erro): os números deste estudo são do
acervo todo, não de uma amostra**. O texto saiu do `pdftotext`, com as colunas ordenadas pelas coordenadas. O AuliBot
não foi testado neste endereço, porque o UA dele leva um e-mail que a sessão do Claude não envia; o coletor da `ap` já o
usa nos serviços. Nada foi gravado em `data/`.

> **TL;DR: fonte aberta e pequena: 208 acórdãos de 2020 a 2026, um PDF por acórdão. O texto é a publicação no Diário
> Oficial: cabeçalho, ementa e decisão, sem o relatório e o voto. Consultas, não há.**
>
> - **203 dos 208 são legíveis e dão o acórdão certo.** Os outros 5: um que o site não entrega, um em imagem, dois com a
>   página errada do Diário e uma cópia de 2020 na pasta de 2021.
> - **O PDF é a página inteira do Diário Oficial** em 170 deles, em duas colunas, com portarias e outros acórdãos ao
>   lado (118 trazem mais de um). O corte pelo número do próprio arquivo funciona nos 203; 1 vem cortado na origem.
> - **O resultado sobre a cobrança está claro em 102 de 204:** "mantendo a Decisão … que julgou a ação fiscal
>   improcedente". Em 24 o CERF anula o julgamento da JUPAF e devolve o processo, sem decidir a cobrança.
> - **"Provido" engana:** o recurso mais comum (90 de 202) é o de ofício, em que "negar provimento" mantém a cobrança
>   **cancelada**.
> - **4 acórdãos dizem a deficiência ou a doença da pessoa** que pediu isenção (D-CERFAP-9).
> - **O servidor não manda o certificado intermediário** (Sectigo DV R36): o coletor precisa embuti-lo, como o do AC.
> - **A 1ª coleta** são ~426 requisições, ~50 MB e ~15 min.

## 1. Decisões (propostas)

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CERFAP-1** | **Os acórdãos do CERF/AP das pastas de 2020 a 2026 entram na coleção `acordaos` da `ap`, num PR só** (scraper, registry, prompt, aba e MCP), como o CERF/ES. São 204. O ano é o do número: 9 deles foram julgados entre 2016 e 2019 e publicados depois, e entram. As pastas de 2011 a 2019 ficam de fora. | precedente |
| **D-CERFAP-2** | **Fonte:** a pasta pública "Acórdãos" do SIGDoc, que a página do CERF no portal da SEFAZ aponta: página do CERF → pasta "Acórdãos" → "POR ANO" → a pasta de cada ano (`verPasta.jsf?token=…&tid=…`). O `token` é o identificador público da pasta e está no link da página do CERF: o coletor o lê de lá, sem escrevê-lo no código. Cada arquivo pede 2 requisições: a página dele (`verArquivo.jsf`), que traz o endereço do PDF, e o PDF (`/public/arquivo/<uuid>/download`). As pastas vão à rede em toda rodada (10 requisições); a página e o PDF, só dos arquivos novos. AuliBot do coletor da `ap`, 1 s entre pedidos. | medição |
| **D-CERFAP-3** | **TLS:** o `sigdoc.ap.gov.br` manda só o certificado da ponta. O emissor, "Sectigo Public Server Authentication CA DV R36" (válido até 2036), vai embutido no código como âncora do rustls, como o Soluti no coletor da `ap` e o Sectigo OV no do AC. Com ele a conexão é verificada (testado). | medição, precedente |
| **D-CERFAP-4** | **Leitura:** a página do Diário Oficial (170 de 207) pelo `kit::pdf::texto_em_duas_colunas`, que lê a coluna da esquerda inteira e depois a da direita; o documento avulso (37), pelo texto comum. O que distingue é o cabeçalho "Diário Oficial" ou a linha "Protocolo". Nos PDFs de 2022, "Oficial" vem com a letra dupla "ﬁ" num caractere só, que o coletor desfaz antes de comparar. **Corrigido na implementação:** em 3 (1/2024, 3/2024 e 33/2022) a leitura por colunas separa o cabeçalho do acórdão, e a página dele vem pelo `kit::pdf::texto_em_faixas`; as outras páginas ficam por colunas. | medição |
| **D-CERFAP-5** | **Corte:** o acórdão vai da linha "ACÓRDÃO: 042/2026" com o número do arquivo até o primeiro destes: a marca de fim da publicação (`<#E.G.B#…/>` ou "Protocolo 94382", em 151 arquivos; a marca sem a barra abre um ato, e não fecha este), a linha de cabeçalho de outro acórdão, ou "Presidente do CERF/AP". A linha tem de terminar no ano: "ACÓRDÃO Nº 022/2022 - CERF" no meio do texto é citação e não corta. Os vizinhos na mesma página são ignorados: cada um tem o arquivo dele. | medição |
| **D-CERFAP-6** | **Identidade = (número, sufixo, ano) da linha do cabeçalho, conferida com o nome do arquivo.** Batem em 203 de 207; há um "25-A/2023". Se o número do arquivo não está no texto, o acórdão não é gravado e a rodada diz por quê, sem adivinhar. **Hoje são 5:** 14/2021 (o site responde erro, duas vezes), 1/2026 (página em imagem), 7/2024 e 23/2025 (página do Diário com outros acórdãos) e o arquivo 001/2021, que é cópia exata do 1/2020. **Na revisão:** o 23/2025 está inteiro no arquivo do 22/2025 e entra com o link dele; ficam 4 (§10.6). | medição |
| **D-CERFAP-7** | **Título `Acórdão CERF/AP nº 42/2026`**, sem zeros à esquerda. O "/AP" separa do CERF do ES, que tem a mesma sigla. O `indice.rs` já lê essa forma como (2026, 42), igual ao `Acórdão TAT/MS nº 1/2026` do teste; ganha só o caso novo. | precedente |
| **D-CERFAP-8** | **Resultado por extenso só em três casos, lidos da frase da decisão:** (a) nega provimento e mantém a decisão da JUPAF "que julgou a ação fiscal improcedente / procedente / parcialmente procedente / nula": "cobrança cancelada", "mantida", "mantida em parte" ou "anulada"; (b) o próprio CERF declara o auto ou a notificação improcedente, procedente em parte ou nulo; (c) anula o julgamento: "decisão de 1ª instância anulada; o processo volta à JUPAF". **O "que julgou" depois de "reformando a Decisão" é o resultado antigo e não vale.** A nulidade só conta para a cobrança se for do auto, da ação fiscal ou do lançamento. O "dar parcial provimento … decretando a improcedência … relativamente a" também não vale: cancela uma parte. No resto (**78 de 204**), e quando a ementa diz que ficou só uma parte da cobrança e a decisão não (2, com aviso; §10.6), o resumo repete a decisão como está. "Provido" nunca é traduzido sozinho. | medição, precedente |
| **D-CERFAP-9** | **Os nomes das partes não são gravados, como no DF (D-TARFDF-9).** No lugar deles vai o papel ("o contribuinte", "a Fazenda Pública Estadual"). O nome de uma pessoa que a ementa ou a decisão repetem vira "[NOME OMITIDO]", e a placa de um veículo, "[PLACA OMITIDA]"; o nome de empresa solto no texto fica. O CPF (2 de 202) é mascarado. A regra está no `kit::pessoais`. **Nos 4 acórdãos de isenção para pessoa com deficiência ou doença, o código da doença (CID) também sai:** o acórdão se lê sem ele. | nomes: **aprovada pelo mantenedor em 25/12/2026**; CID: a decidir |
| **D-CERFAP-10** | **Texto gravado:** `ementa` = o trecho em maiúsculas depois de "EMENTA:" ou, nos 11 sem o rótulo, depois do cabeçalho. `## resumo` = a linha do resultado, o tipo do recurso, a votação (153 por unanimidade, 46 por maioria), a data do julgamento e a ementa, sem LLM, como no MS. `## corpo` = o cabeçalho, a ementa inteira e a decisão ("Vistos, relatados e discutidos…"). Saem o "Participaram do julgamento", a "Sala das sessões", as assinaturas e as linhas do Diário que caem no meio do texto (o número da edição, a data, a página). O cortado na origem (17/2023) entra com o aviso de que o texto está incompleto; o 32/2024, que o estudo dava como cortado, está inteiro (§10.3). | medição, precedente |
| **D-CERFAP-11** | **`link` = a página do arquivo no SIGDoc** (`verArquivo.jsf?token=…&tid=…`), que mostra o PDF no navegador e tem o botão de baixar. O endereço direto só baixa. | medição |
| **D-CERFAP-12** | **Registry:** `tribunal = "CERF"`, `tribunal_nome = "Conselho Estadual de Recursos Fiscais do Amapá"`, `prompt_acordaos = "prompts/ap-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o recurso de ofício, a JUPAF, o caso (c) da D-CERFAP-8, que só a ementa e a decisão são publicadas, e que o CERF/AP não é o CERF do ES. O texto do MCP passa a citar o "CERF no AP". | precedente |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-APCON-1** | **A `ap` não ganha a coleção `consultas`:** os pareceres da COTRI não são publicados. O `buscar_consultas` do MCP segue recusando a `ap`, com a lista dos estados que têm. | medição |
| **D-APCON-2** | **O "Ementário de Pareceres" não entra.** São 6 tabelas (2020 a 2022) com empresa, número, ato declaratório, validade e uma linha de assunto: concessões de regime especial e benefício, e não respostas a consultas. Se a COTRI passar a publicar os pareceres, o estudo é refeito. | medição |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **SIGDoc, pasta "Acórdãos" → "POR ANO"** | um PDF por acórdão, de 2011 a 2026 | **a fonte** |
| Página do CERF no portal (`sefaz.portal.ap.gov.br/conteudo/institucional/conselho-estadual-de-recursos-fiscais-cerf`) | a apresentação e o link da pasta | o ponto de partida |
| Página e pasta da JUPAF | as decisões de 1ª instância, de 2021 a 2026 | fora: a coleção é da 2ª (§9) |
| Página da COTRI e pastas de legislação ligadas a ela | leis, instruções, portarias, regulamentos, formulários | nenhuma resposta a consulta |
| "Ementário de Pareceres" (página de renúncias e benefícios) | 6 tabelas anuais de atos declaratórios | fora (D-APCON-2) |
| Diário Oficial do Estado | a edição inteira | desnecessário: a pasta já traz a página |

## 3. Acesso

- **SIGDoc** (sistema de documentos da ESIG, em JSF). A pasta pública abre sem login, sem cookie e sem desafio. A página
  de um arquivo tem um formulário de "Assinar Documento" com login, que não se usa.
- **As páginas trazem um `jsessionid` no meio dos endereços;** sem ele o endereço funciona igual. O `tid` de um arquivo
  baixado num dia valeu no outro.
- **Sem paginação:** a pasta de 2023 mostra os 47 arquivos numa página só.
- **TLS 1.2, cadeia incompleta** (D-CERFAP-3): "unable to verify the first certificate". As medições usaram `curl -k` só
  nessas páginas públicas; com o intermediário baixado do endereço que o próprio certificado indica, a verificação
  passa. Os navegadores buscam o intermediário sozinhos.
- `robots.txt`: redireciona para a página do sistema. Vale a regra geral D-FROTA-ROBOTS.
- **Custo da 1ª coleta:** 10 páginas de pasta, 208 páginas de arquivo (3,5 MB) e 208 PDFs (46,2 MB), ~426 requisições. A
  página veio em 0,9 s e o PDF em 1,2 s em média: ~15 min com 1 s entre pedidos.
- **Atualização:** 10 requisições e mais 2 por acórdão novo. Em 2026 saíram 41, menos de 1 por semana.

## 4. O acervo

| Ano | Arquivos | Faltam na numeração | Legíveis | Página do Diário | Caracteres do PDF (mediana) |
| --- | ---: | --- | ---: | ---: | ---: |
| 2020 | 8 | — | 8 | 3 | 2.268 |
| 2021 | 18 | 7, 9 e 12 | 16 | 1 | 1.696 |
| 2022 | 31 | 9 e 14 | 31 | 16 | 2.660 |
| 2023 | 47 | 16 | 47 | 47 | 4.086 |
| 2024 | 36 | — | 35 | 36 | 3.887 |
| 2025 | 27 | — | 26 | 27 | 4.024 |
| 2026 | 41 | 39 | 40 | 40 | 4.429 |
| **Total** | **208** | **7 números** | **203** | **170** | |

(caracteres sem os espaços, da página inteira, com os vizinhos.)

- **Mais um arquivo na pasta de 2026 é uma imagem `.jpg`** solta, sem número no nome. O coletor pula o que não é PDF.
  Dois acórdãos de 2026 têm o nome sem ".pdf" e são PDF: o tipo se confere no conteúdo, não no nome.
- **Os mais novos:** o 41/2026, julgado em 06/11/2026, e o 42/2026, de 21/10/2026, publicados em novembro.
- **O nome do arquivo** traz o número, o ano, a parte e às vezes o processo, com muitas grafias ("001-2020- …", "Ac.
  002-2021 …", "ACORDÃO - 06 - 202 1 …", com o ano partido).
- **Os tipos de recurso nos 202 números lidos** (o 25 e o 25-A/2023 contam uma vez): de ofício 90, voluntário 65, os
  dois juntos 25, embargos de declaração e pedidos de reconsideração 13, outros 9 (hierárquico, agravo, sem a linha do
  recurso).
- **Quase tudo é ICMS** (193 de 202): substituição tributária em 59, DIFAL em 43, decadência em 28.
- **As súmulas do CERF/AP** são citadas em 44 acórdãos (a 2 em 27, a 3 e a 4 em 8 cada, a 1 em 2). O texto delas não
  está nas páginas vistas; só aparece transcrito dentro de alguns acórdãos.

## 5. O documento

### 5.1 A estrutura

1. **O cabeçalho:** "ACORDÃO: 006/2025", o recurso e o número, o PROCESSO, o A. I., a recorrente, a recorrida ou
   interessada, o CAD/ICMS, às vezes o CNPJ, o RELATOR, "DECISÃO: CERF-PLENO" e a DATA DO JULGAMENTO.
2. **"EMENTA:"** com a manchete em maiúsculas ("ICMS SUBSTITUIÇÃO TRIBUTÁRIA. DECADÊNCIA. AÇÃO FISCAL IMPROCEDENTE.") e,
   na maioria, a tese em texto corrido.
3. **"ACÓRDÃO"** e um parágrafo: "Vistos, relatados e discutidos os presentes autos, o Conselho Estadual de Recursos
   Fiscais - CERF/AP, por unanimidade de votos de seus membros presentes, conheceu do recurso de ofício …, para no
   mérito, negar-lhe provimento, mantendo a Decisão nº 019/2019-JUPAF que julgou a ação fiscal improcedente."
4. **"Participaram do julgamento …"**, a sala, a data e as assinaturas do relator e do presidente.

O relatório e o voto não são publicados. O que um leitor simples achou nos 202:

| Marca | Achada | Marca | Achada |
| --- | ---: | --- | ---: |
| PROCESSO | 199 | "EMENTA" no começo da linha | 191 |
| DATA DO JULGAMENTO | 195 | "ACÓRDÃO" sozinho na linha | 195 |
| RELATOR | 185 | "Vistos" | 198 |
| CAD/ICMS | 128 | "Participaram do julgamento" | 199 |

O cabeçalho escreve o número de muitas formas: "ACÓRDÃO: Nº 042/2026", "ACORDÃO N°: 018/2021", "ACÓRDÃO: 0014/2024" (4
algarismos), "ACÓRDÃO’: 035/2023". O recurso vem como "RECURSO VOLUTÁRIO", "RECURSO DE OFI/VOL." ou "RECURSO VOL./OFI.".

### 5.2 O tamanho

O acórdão tem 2,1 mil caracteres na mediana, 3,1 mil no p90 e 5,8 mil no maior. É pouco para um resumo por LLM: o resumo
montado (D-CERFAP-10) leva quase tudo.

### 5.3 O que o resultado quer dizer

- **No recurso de ofício quem perde na 1ª instância é o Estado.** "Negar provimento" deixa a cobrança como a JUPAF a
  deixou: cancelada, anulada ou reduzida. Dos recursos só de ofício, cerca de 3 em 4 são negados.
- **A regra da D-CERFAP-8, casos (a) e (b), achou um resultado em 95 de 202:** 32 com a cobrança cancelada, 29 anulada,
  26 mantida em parte e 8 mantida. Em 22 conferidos à mão, 2 estavam errados: num, "a Decisão que declarou procedente"
  era a que o CERF estava anulando; noutro, a nulidade era do julgamento, não do auto. A regra da tabela já exclui os
  dois casos. A implementação, com as 203 decisões lidas uma a uma, chegou a **104**: 36 anuladas, 32 canceladas, 28
  mantidas em parte e 8 mantidas; a revisão tirou 2, em que a ementa desmente a decisão (§10.6).
- **O caso (c), a nulidade do julgamento, aparece em 24**, quase todos de 2023 em diante. Em 23 há uma diligência no
  meio, em geral um resultado de que a parte não foi avisada, e o processo volta à JUPAF.
- **O resultado antigo no texto:** em 10 a frase é "reformando a Decisão … que julgou a ação fiscal parcialmente
  procedente", e o que vale vem depois ou não é dito.
- **Os outros** dizem só "negar-lhe provimento, mantendo a Decisão nº 041/2018-JUPAF em todos os seus termos", tratam de
  um Parecer da COTRI sobre estorno ou restituição, ou são embargos.

### 5.4 Dados pessoais

- **A parte** está nomeada em 186 de 202. Em 38 o nome não tem marca de empresa (contagem aproximada, que junta firmas e
  pessoas). O CNPJ aparece em 84, o CPF em 2 e uma conta bancária em 3. Nenhum e-mail, nenhum advogado.
- **Dado de saúde em 4:** pedidos de isenção de ICMS ou IPVA para pessoa com deficiência, dois deles com o código da
  doença (D-CERFAP-9).
- **Os conselheiros e procuradores** aparecem no "Participaram do julgamento" e nas assinaturas, que saem.
- **As portarias vizinhas** da mesma página citam servidores; o corte (D-CERFAP-5) as deixa de fora. Sem a marca de fim,
  em 11 dos 202 sobrou texto de outro órgão depois das assinaturas: é o "Presidente do CERF/AP" que fecha esses.

### 5.5 As consultas

A página da COTRI diz que a consulta do contribuinte recebe um Parecer Fiscal, aprovado pelo secretário, informado ao
contribuinte e depois arquivado. Não fala em publicação. A página do CERF, a da JUPAF, as de orientação e transparência,
5 pastas de legislação e uma busca nos sites oficiais não têm respostas. Os pareceres existem: 23 dos 202 acórdãos citam
a COTRI. O caminho seria um pedido pela Lei de Acesso à Informação, que é decisão do mantenedor.

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit:** as duas colunas já são lidas para o TAT/SC (`texto_em_duas_colunas`).
- **Um coletor novo na `ap`:** `auli-scraper-ap acordaos` (`acordaos.rs`), fora do `all`, um `.md` por acórdão em
  `data/ap/docs/acordaos/`, com o `## resumo` já montado: sem sinopse por LLM.
- **Registry, prompt, aba e MCP** como na D-CERFAP-12; o `entities.ts` regerado; o caso `Acórdão CERF/AP nº 42/2026` →
  (2026, 42) no teste do `indice.rs`.
- **Pipeline:** `auli-scraper-ap acordaos` → `scripts/build-packs.sh ap acordaos` → restart e deploy pelo mantenedor.

## 7. Plano

1. **PR do `auli-scraper-ap acordaos`** (D-CERFAP-1..12). Testes com páginas pequenas, de nomes e números trocados por
   fictícios: o documento avulso, a página de duas colunas com três acórdãos, a citação que parece cabeçalho, o acórdão
   que passa para a outra coluna, a cópia, a página errada, o resultado reformado, o julgamento anulado e o da pessoa
   com deficiência. Os defeitos reintroduzidos de propósito, um por regra.
2. **Validação sem rede** sobre os 207 PDFs desta medição: 203 gravados, 4 recusados com o motivo.
3. **Depois do merge:** a 1ª coleta (~15 min), o pack, o restart e o deploy pelo mantenedor, e os manuais.

## 8. Riscos e pendências

- **O SIGDoc é um sistema de terceiros:** se a pasta mudar de `token` ou de `tid`, os links gravados quebram. O coletor
  acha o endereço novo pela página do CERF, mas o `.md` já gravado não é regravado.
- **A página errada pode ser trocada:** o 7/2024 e o 23/2025 voltam a ser lidos a cada rodada, para o caso de o CERF
  corrigir o arquivo. São 2 pedidos a mais.
- **O texto cortado na origem** (17/2023): a continuação está na página seguinte do Diário, que não foi anexada.
- **O 1/2026 é nítido, mas é imagem.** OCR para um documento não se justifica.
- **A âncora do TLS é uma só** (D-CERFAP-3): se o portal da SEFAZ ou o SIGDoc trocarem de emissor, a rodada para na
  primeira página, sem gravar nada, e o certificado embutido tem de ser trocado.
- **O que está para decidir:** o código da doença (CID) nos acórdãos de isenção (D-CERFAP-9). O nome já sai; o texto
  ainda diz a deficiência, que é o assunto do caso, e o número do processo.

## 9. Achados laterais

- **Decisões da JUPAF** (1ª instância), de 2021 a 2026, na mesma estrutura de pastas.
- **Acórdãos de 2011 a 2019** na mesma pasta, para o caso de o corte de 2020 mudar.
- **Leis, instruções normativas, portarias e um "Índice Legislação Geral"** no SIGDoc, ligados às páginas da SEFAZ-AP.

## 10. Implementação (25/12/2026)

Feita no `auli-scraper-ap` como o §7 propõe, numa árvore à parte e sem commit. A validação do §10.2 foi sobre os 208
arquivos salvos, antes da coleta. Terminada em 26/12/2026.

**Atualizado em 26/12/2026 com a 1ª coleta e a revisão do acervo inteiro (§10.6): 204 acórdãos, e 4 fora.**

### 10.1 O que existe

- **`acordaos.rs`**, com o subcomando `auli-scraper-ap acordaos`, fora do padrão (`servicos`), e `--usecache` para rodar
  sem rede. A página do CERF e as pastas vão à rede em toda rodada; o arquivo pede a página dele e o PDF uma vez, e o
  cache guarda o texto. O `.md` que existe não é regravado.
- **O arquivo sem o próprio acórdão** (a página errada, a cópia, a imagem, o erro do site) fica fora com o motivo e volta
  a ser pedido na rodada seguinte: hoje são 5, cerca de 10 pedidos a mais. Se a página de outro arquivo traz o acórdão
  inteiro, ele entra com o link dela: é o caso do 23/2025, que está no arquivo do 22/2025.
- **O que para a rodada antes de gravar:** uma pasta que não se acha; menos de 203 arquivos; 5 seguidos que não vêm; mais
  de 10 sem o próprio acórdão.
- **TLS:** o `ureq` com o Sectigo DV R36 embutido abre o SIGDoc e o portal da SEFAZ; com as raízes comuns, o SIGDoc dá
  "UnknownIssuer". Conferido em 2 endereços, com `estudo-probe/1.0`.
- **O prompt** `ap-acordaos.txt`. Nenhuma dependência nova; no `ap.rs`, só a constante do UA ficou visível no crate.

### 10.2 A validação sem rede

| | Quantos |
| --- | ---: |
| Arquivos nas 7 pastas | 208, mais a imagem solta de 2026 |
| Fora, com o motivo | 4: 1/2021, 14/2021, 7/2024 e 1/2026 |
| **Documentos gravados** | **204** (203 do próprio arquivo e o 23/2025, do arquivo do 22/2025) |
| Com o aviso de texto incompleto | 1 (17/2023) |
| 2ª rodada | 0 novos, nada muda |

- **O texto** dos 203 foi comparado com outra leitura do mesmo PDF (`pdftotext -raw`), em trechos de 30 letras: 5
  documentos têm algum trecho diferente, e os 5 são a virada de coluna ou de página ou a palavra que o PDF escreve de
  outro jeito. Nenhum pedaço do ato vizinho sobrou.
- **Campos:** nenhum título, ementa, link, resumo ou corpo vazio; a data em 204, o tipo do recurso em 202 e a votação em
  203 (o 17/2023 acaba antes dela).
- **Resultado dos 204:** 36 cobranças anuladas, 31 canceladas, 28 mantidas em parte, 7 mantidas, 24 julgamentos da JUPAF
  anulados e 78 com as palavras da decisão (recursos contra parecer da COTRI, embargos, "manter a Decisão em todos os
  seus termos", o crédito extinto pelo pagamento). As 204 decisões foram lidas contra o resultado dado, e o
  resultado foi comparado com a ementa (§10.6).
- **Os nomes:** 142 nomes distintos (as partes sem marca de empresa, as firmas individuais e os nomes dos arquivos)
  procurados nos 203 documentos, aos pares de palavras: nenhum de pessoa sobrou. O texto só repetia um, o de uma firma
  individual, trocado por "[NOME OMITIDO]". Ficam dois nomes de empresa soltos no texto (14/2025 e 35/2026), como a regra
  manda. Lidos 15 corpos inteiros e as palavras em maiúsculas que só um documento tem: nenhuma pessoa além dos
  conselheiros do cabeçalho. Nenhuma placa, CPF, CNPJ, e-mail ou inscrição estadual. O link é o endereço da página do
  arquivo, sem nome.
- **O código da doença** sai de 3 acórdãos (8/2025, 17/2026 e 33/2026).

### 10.3 O que foi diferente do estudo

- **O 32/2024 está inteiro:** a marca que abre outro ato cai no meio do cabeçalho dele, e o estudo a tomou pelo fim.
- **O 33/2022** tem o cabeçalho numa página de uma coluna só, que a leitura por colunas punha antes do título; o 22/2024
  tinha um "DE" do nome da parte no começo da ementa; o 31/2022 tem uma linha para cada recurso.
- **O 29/2026 não tem o "Vistos":** a decisão começa depois do "ACÓRDÃO".
- **A votação:** 157 por unanimidade (três escrevem "uninamidade") e 46 por maioria, contra 152 e 31 do leitor simples.
- **O CID** está em 3 dos 4 acórdãos com dado de saúde, e não em 2.
- **O cache guarda o texto do PDF,** e não o PDF, como na `ba`.

### 10.4 Testes

**29 testes** dos acórdãos (24 da implementação e 5 da revisão), com 3 exemplos cortados de documentos reais, de nomes e
números fictícios. **36 defeitos reintroduzidos, um por vez:** 35 pegos na 1ª passada; o que passou (o ato vizinho
depois do fim da publicação) ganhou o seu teste, e os 36 são pegos. Na revisão, mais 26: 22 pegos de primeira; dos 4 que
passaram, 3 ganharam teste, e o último (valer a primeira, e não a última, das coisas que o CERF declara) não muda nenhum
documento. `clippy` sem avisos, `rustfmt` e a guarda de fronteira em ordem.

### 10.5 O que falta

A revisão das decisões, o que está fora do crate (registry, `indice.rs`, MCP, aba e documentos), o pack (sem restart entre
a coleta e o pack), o restart e o deploy, e os manuais.

### 10.6 A 1ª coleta e a revisão do acervo inteiro (26/12/2026)

**A coleta** levou 11 minutos (426 requisições, com o AuliBot, sem bloqueio) e gravou os mesmos 203 documentos da validação,
byte a byte. Os endereços dos 209 arquivos e o `token` da pasta são os mesmos de dois dias antes: o `token` está no link
"Acórdãos" da página pública do CERF, e o `jsessionid`, que é o da sessão, não vai no documento.

**A revisão**, por quem não escreveu o coletor, leu as decisões todas, comparou cada documento com o PDF e procurou cada
número nos outros arquivos (115 acórdãos aparecem em mais de um). O que ela achou:

- **O 18/2023 tinha o resultado errado:** a decisão diz que a JUPAF julgou a ação improcedente, e a ementa, que o pagamento
  extinguiu só uma parte e que há "imposto remanescente". O CERF **republicou** o acórdão em 14/07/2023, com a data do
  julgamento corrigida (26/04/2023, e não 02/08/2023, que é depois da 1ª publicação); a republicação está no arquivo do
  25-A/2023, mas a página acaba no "negar-lhe". O 23/2022 tem a mesma dúvida (cobrança "procedente" e imposto
  remanescente). **Regra nova:** quando a decisão dá a cobrança inteira por mantida ou cancelada e a ementa diz que ficou
  uma parte, o resumo traz as palavras da decisão, e o resumo e o corpo avisam. A data do 18/2023 fica como a pasta a
  publica.
- **O 23/2025 não estava perdido:** está inteiro no arquivo do 22/2025, e agora entra (§10.1).
- **O rótulo da parte no meio de outra linha** ("AI N° …/2020-RECORRENTE:", 18/2023) escaparia da troca pelo papel. Ali era
  a Fazenda; nenhum nome saiu.
- **Os 4 de fora:** o 1/2021 é a cópia do 1/2020; o 14/2021 tem a página, mas o PDF dá erro do servidor (500 em 24/12, 412
  em 26/12); o 7/2024 traz a página do 34 e do 35/2024 e não está em nenhum outro arquivo; o 1/2026 é imagem, um acórdão
  legível (recurso de ofício negado, auto nulo por erro formal) que só o OCR traria.
- **A imagem solta de 2026** não foi aberta. Pode ser o 39/2026, o único número que falta naquele ano: vale abrir à mão.
- **Defeitos da publicação, que ficam:** em 6 (11/2022, 25-A/2023, 47/2023, 30/2024, 19/2025 e 26/2025) o cabeçalho diz um
  tipo de recurso e a decisão, outro; vale o do cabeçalho. O 1 e o 2/2020 têm a mesma decisão, e o 15 e o 37/2026 também. O
  27/2022 tem palavras coladas no próprio PDF.
