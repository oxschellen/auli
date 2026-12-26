# ESTUDO — Respostas de consultas da SEFAZ-RN e acórdãos do Conselho de Recursos Fiscais (coleções `consultas` e `acordaos` da entidade `rn`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, salvo a dos nomes; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar.
**Órgãos:** o CRF (Conselho de Recursos Fiscais) julga em 2ª instância os autos de infração da SEFAZ-RN: o recurso
voluntário do contribuinte, o recurso *ex officio* contra a decisão de 1ª instância favorável a ele e os embargos de
declaração. Faz no RN o papel do TARF no RS, do TAT em SC e no MS, do CCRF no PR e do CERF no ES. As consultas são
respondidas pela área de tributação da SEFAZ-RN e publicadas na seção do PAT (Processo Administrativo Tributário).
**Hoje a `rn` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** cerca de 490 requisições em 24 e 25/12/2026, com um nome de cliente genérico
(`estudo-probe/1.0`), uma por vez em cada site e com 1 s ou mais entre elas: 96 ao portal (`www.sefaz.rn.gov.br`), 12 à
nuvem de arquivos (`drive.rn.gov.br`), 129 às edições em PDF do Diário Oficial (`webdisk.diariooficial.rn.gov.br`), 244
à busca antiga do Diário e aos atos dela (`www.diariooficial.rn.gov.br`), 5 à busca nova
(`sigdoe.diariooficial.rn.gov.br`) e 2 a um endereço que não respondeu. As 58 consultas e os 867 PDFs de acórdãos foram
baixados e medidos todos; nada aqui é amostra, salvo onde está dito. O texto dos acórdãos digitalizados foi procurado no
Diário, em 153 atos e 123 edições (outras 2 vêm vazias). As datas dos carimbos foram lidas a olho, nas imagens. Uma
segunda contagem, com outro leitor, achou 6 acórdãos que a primeira dava por perdidos, 4 PDFs de 2019 guardados na pasta
de 2021 e 3 textos trocados; os números abaixo são os dela. O AuliBot não foi testado nestes endereços novos, porque o
UA dele leva um e-mail que a sessão do Claude não envia; os serviços da `rn` já o usam no portal. Nada foi gravado em
`data/`.

> **TL;DR: as consultas são poucas e simples. Dos 863 acórdãos do portal, 756 são imagem, mas o Diário Oficial tem o
> texto de 750 deles: a coleção sai quase inteira sem OCR.**
>
> - **Consultas: 58** (35 de 2023 e 23 de 2024), com o texto inteiro, em 2 pacotes. A página de 2025 diz "Em breve".
>   Metade (29) é consulta **não aceita**, 27 delas sem nenhuma resposta ao mérito (D-RNCON-5).
> - **Acórdãos no portal: 863 de 2020 a 2026** (e mais 4 de 2019, postos na pasta de 2021), um PDF por acórdão, em
>   regra com o cabeçalho, a ementa e a decisão, sem o relatório e o voto. Só 107 têm texto: 1 de 2020, 44 de 2025 e os
>   62 de 2026. **De 101/2025 em diante todos têm**, e o problema da imagem é só do passado.
> - **O Diário Oficial publica o mesmo texto**, em HTML por ato até 17/11/2022 e em PDF com texto depois. Nele estão
>   750 dos 756 digitalizados e mais 21 que o portal não tem. Ficam faltando 6 (o 1 ao 6/2023).
> - **O dia da publicação está no carimbo da imagem**, à mão. O estudo já leu os que faltavam: são 129 atos e 96
>   edições, uma lista fechada que entra no código (D-CRFRN-3).
> - **O Diário erra números:** em 4 casos o texto de um acórdão saiu com o número de outro. A lista fechada diz qual vale,
>   porque a regra "vale a última publicação" poria o texto errado em 3 deles (D-CRFRN-4).
> - **O resultado sobre a cobrança está escrito em 86%** ("julgando o auto de infração procedente em parte"). "Provido"
>   sozinho engana: em 58 acórdãos o recurso foi provido e a cobrança ficou mantida (§5.2.3).

## 1. Decisões (propostas)

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-RNCON-1** | **As 58 respostas de 2023 e 2024 entram na coleção `consultas` da `rn`, no primeiro PR**, separado dos acórdãos: é a coleta mais curta da frota e não depende do Diário. Não há nada de 2020 a 2022. | medição |
| **D-RNCON-2** | **Fonte:** as páginas `https://www.sefaz.rn.gov.br/postagem/respostas-de-consultas-<ano>/` (2023 em diante, uma por ano), que trazem número, processo, data, CNAE, assunto, admissibilidade, ementa e o link do arquivo. Um `GET` por página e um por arquivo novo. As páginas vão à rede em toda rodada, com a do ano corrente e a do seguinte à última com respostas; "Em breve" ou 404 não é erro. | medição |
| **D-RNCON-3** | **Identidade = (número, ano) da linha "RESPOSTA À CONSULTA Nº 004/2024" do arquivo**, conferida com o nome dele (`RESPOSTA CONSULTA 004_2024.pdf`). Batem nos 58. Se divergirem, o coletor avisa e não grava. | medição |
| **D-RNCON-4** | **Título `Resposta à Consulta nº 4/2024`**, sem zeros à esquerda, como a D-GOCON-4. O `indice.rs` já o lê como (2024, 4); ganha o caso de teste. `rotulo_consulta = "Resposta à Consulta"`. | precedente |
| **D-RNCON-5** | **As 29 não aceitas entram também, marcadas:** o `## resumo` começa por "Consulta não aceita: a SEFAZ não respondeu ao mérito.", e o prompt manda não citá-las como posição da SEFAZ. Em 27 delas a resposta é só "declaramos ineficaz a consulta". As outras duas (2/2024 e 3/2024) não têm essa frase e orientam o contribuinte mesmo assim: o resumo delas começa por "Consulta não aceita, com orientação da SEFAZ.". A alternativa é deixar de fora as 27 e ficar com 31 documentos. | a decidir |
| **D-RNCON-6** | **Texto gravado:** `ementa` = o bloco "EMENTA:" até a linha "A fundamentação se baseia…". `## resumo` = a linha da admissibilidade (D-RNCON-5) e a sinopse do LLM, como nas consultas dos outros estados. `## corpo` = do "Relato" até o fim, com a linha da fundamentação antes dele. O cabeçalho (processo SEI, CNAE) sai; a data vai para o campo próprio. | medição, precedente |
| **D-RNCON-7** | **O CNPJ e a inscrição estadual viram "(...)"**, como na D-GOCON-7: a SEFAZ-RN esconde o consulente ("O Interessado é pessoa jurídica…"), e eles escaparam em 4 dos 58. O nome da própria parte escapou em 2, a 30/2023 e a 2/2024; o coletor o troca nesses dois, pelo número da consulta. | medição, precedente |
| **D-RNCON-8** | **`link` = o arquivo na nuvem pública do Estado** (`https://drive.rn.gov.br/index.php/s/SEFAZ-GOVRN/download?path=…&files=RESPOSTA%20CONSULTA%20004_2024.pdf`), o mesmo que a página usa. O de 2024 é PDF; o de 2023 baixa um Word de 1,6 MB. | medição |
| **D-RNCON-9** | **Registry:** `prompt_consultas = "prompts/rn-consultas.txt"` e `consultas` em `collections`. O prompt diz que só há respostas de 2023 e 2024, que a base é o RICMS/RN da época e o que é uma consulta não aceita. | precedente |

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CRFRN-1** | **Os acórdãos do CRF de 2020 em diante entram na coleção `acordaos` da `rn`, num segundo PR.** São 878 com texto: 107 pelo PDF do portal, 750 pelo Diário Oficial e 21 que só estão no Diário. Os 6 que só existem como imagem (1 a 6/2023) ficam de fora, com aviso (D-CRFRN-10), e os 4 PDFs de 2019 da pasta de 2021 também (154, 155, 156 e 158/2019). | medição |
| **D-CRFRN-2** | **A lista é a do portal** (`/documentos/PAT/Acórdãos/<ano>/?pagina=N`, 25 por página). O texto vem do PDF do portal quando ele tem camada de texto; senão, do Diário Oficial. Nenhum OCR. | medição |
| **D-CRFRN-3** | **O passado digitalizado (2020 a 100/2025) vem de uma lista fechada no código:** os 129 atos em HTML e as 96 edições em PDF que trazem os 771 acórdãos. Cada item diz a data, o endereço e os números que ele traz (e como o número está escrito, quando está errado), e o coletor exige achar o cabeçalho de cada número ali. A lista não cresce: de 101/2025 em diante os PDFs têm texto. A alternativa sem lista, varrer todas as edições de 2020 a 2025, são cerca de 1.500 PDFs de 1 a 26 MB (estimativa). | medição |
| **D-CRFRN-4** | **Identidade = (número, ano) do nome do arquivo no portal** (`035.pdf` na pasta de 2024), ou do cabeçalho do Diário nos 21 que o portal não tem. Quando o PDF tem texto, o cabeçalho dele confere o nome (batem nos 107); se divergir, o coletor avisa e não grava. **A lista da D-CRFRN-3 resolve os erros de número do Diário** (§5.2.2). Quando o mesmo acórdão saiu em mais de um dia (32 casos), vale a última publicação, que é a corrigida; quando o processo é outro (4 casos), vale a que tem o processo do PDF (e a data do carimbo, quando há). | medição |
| **D-CRFRN-5** | **Título `Acórdão CRF/RN nº 35/2024`**, sem zeros à esquerda, como o `TAT/MS`. O `indice.rs` já o lê como (2024, 35); ganha o caso de teste. | precedente |
| **D-CRFRN-6** | **Entram todos os tipos:** recurso voluntário, *ex officio*, os dois juntos e embargos de declaração. O tipo vai para o resumo, com o que ele quer dizer. | medição |
| **D-CRFRN-7** | **Resultado por extenso, sobre a cobrança, só quando o texto o diz:** "auto de infração procedente" vira "cobrança mantida", "procedente em parte" vira "cobrança mantida em parte", "improcedente" vira "cobrança cancelada" e "nulo" vira "lançamento anulado". Vale a decisão ("Vistos, relatados e discutidos…"); sem ela, o fim da ementa. São 756 de 877 (86%). Nos outros, o resumo repete a decisão sem traduzir. "Provido" nunca é traduzido (D-CERF-6). | medição, precedente |
| **D-CRFRN-8** | **Texto gravado:** `ementa` = os temas em maiúsculas depois de "EMENTA:". `## resumo` = a linha do resultado, o tipo do recurso, a votação, a data de publicação no Diário e os itens numerados da ementa, sem LLM, como o CERF e o TAT/MS. `## corpo` = o cabeçalho (processo, PAT, recurso, partes), a ementa inteira e a decisão. Saem o relator, o local, a data e as assinaturas. O corpo termina na decisão: 3 PDFs de 2026 trazem depois dela uma página solta do relatório. Em cerca de 50 acórdãos, 42 deles de 2020, o Diário só publicou a ementa: o corpo fica sem a decisão, e o resumo avisa. | medição, precedente |
| **D-CRFRN-9** | **Os nomes das partes não são gravados, como no DF (D-TARFDF-9).** No lugar deles vai o papel ("o contribuinte", "a Fazenda Pública Estadual"), e o advogado sai. O nome de uma pessoa que o texto repete vira "[NOME OMITIDO]"; o de empresa solto no texto fica. A parte é empresa em ~85% dos acórdãos. O CPF, achado em 2 de 877, vira "(...)"; nos dois ele vem sem pontos, colado ao nome da firma individual, e a máscara precisa pegar 11 algarismos seguidos no campo da parte. O CNPJ da parte, achado em 1, sai com ela. | **aprovada pelo mantenedor em 25/12/2026** |
| **D-CRFRN-10** | **`link` = o PDF no portal** (`https://www.sefaz.rn.gov.br/wp-json/nextcloud/v1/download?filePath=…%2F2026%2F073.pdf`), também quando o texto veio do Diário: o leitor vê o acórdão assinado. Nos 21 que o portal não tem, o link é o do Diário. A rodada lista os 6 sem texto e qualquer PDF novo que venha como imagem. | medição |
| **D-CRFRN-11** | **As 10 súmulas do CRF entram na mesma coleção**, da página `https://www.sefaz.rn.gov.br/postagem/pat-sumulas/` (1 requisição), com o título `Súmula CRF/RN nº 4`, como no ES e no MS. Ao menos uma é citada em 291 de 877 acórdãos; só a 4 (o CRF não examina a constitucionalidade de norma estadual), em 227. | medição, precedente |
| **D-CRFRN-12** | **Registry:** `tribunal = "CRF"`, `tribunal_nome = "Conselho de Recursos Fiscais do Estado do Rio Grande do Norte"`, `prompt_acordaos = "prompts/rn-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o resultado, o recurso *ex officio* e que o texto da coleção é só a ementa e a decisão. | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| Páginas "Respostas de Consultas" 2023 e 2024 | os dados e o link de cada resposta | **a fonte das consultas** |
| Pasta "Acórdãos" do portal | 867 PDFs, um por acórdão (4 são de 2019); 107 com texto | **a lista e os links dos acórdãos** |
| Diário Oficial, atos em HTML (`www.diariooficial.rn.gov.br/dei/dorn3/`) | cada resenha de sessão do CRF numa página, com texto limpo, até 17/11/2022 | **o texto de 2020 a 2022** |
| Diário Oficial, edições em PDF (`webdisk…/Jornal/1AAAA-MM-DD.pdf`) | a edição inteira do dia, com texto | **o texto de parte de 09 a 11/2020 e de 11/2022 a 09/2025** |
| Busca do Diário "até 19-12-26" (`deirn.sdoe.com.br`) | busca de 11/2022 a 12/2026 | não respondeu em 2 tentativas |
| Busca nova do Diário (`sigdoe.diariooficial.rn.gov.br`) | edições desde 12/2026, com busca pública em JSON | candidata a fonte das novidades (§8) |
| Página das súmulas | 10 enunciados | as súmulas (D-CRFRN-11) |

## 3. Acesso

- **Sem login nem desafio** em nenhum dos sites usados. O `robots.txt` do portal só fecha o `/wp-admin/`; de todo modo
  vale a regra geral D-FROTA-ROBOTS.
- **O portal é um WordPress** que mostra as pastas de uma nuvem Nextcloud pública (`drive.rn.gov.br`). Cada página de
  lista tem ~277 KB e 25 arquivos, e leva ~2 s. São 38 páginas de 2020 a 2026 (10,5 MB).
- **A nuvem entrega a pasta de um ano inteiro num pacote só** (`…/download?path=PAT%2FAcórdãos&files=2025`): 7 pedidos
  trazem os 867 PDFs (543 MB), a 5 a 10 MB por segundo. Bom para uma medição ou para um OCR futuro; o coletor não
  precisa dele, porque só 107 PDFs (43 MB) têm texto.
- **O Diário tem três sistemas.** Os atos em HTML abrem direto por
  `…/dei/dorn3/documentos/00000001/<AAAAMMDD>/<id>.htm`. As edições em PDF têm de 1 a 26 MB. As de 21 e 23/03/2023
  respondem 200 com zero byte, em três tentativas ao longo de 25/12.
- **Duas armadilhas da busca antiga do Diário** (`buscamaterias.aspx`): uma data final que não existe (31/09) devolve
  zero resultado, sem erro; e a página mostra no máximo 10 resultados.
- **TLS:** a cadeia chega completa na nuvem (Let's Encrypt YE2) e no Diário (Google Trust Services, atrás do
  Cloudflare). O portal é o mesmo dos serviços da `rn`, e a verificação passou sem ajuste.

| Coleta | Requisições | Bytes | Tempo a 1 s |
| --- | ---: | ---: | --- |
| Consultas, a primeira | ~61 | ~61 MB (os 35 Word levam 59) | ~2 min |
| Acórdãos, a primeira | 371 (38 páginas, 107 PDFs, 129 atos, 96 edições, súmulas) | ~740 MB | ~12 min |
| Atualização | 3 páginas de consultas; as páginas de 2 anos de acórdãos (até ~12) e os PDFs novos | ~4 MB | < 1 min |

## 4. O acervo

### 4.1 Consultas

| Ano | Respostas | Maior número | Faltam | Datas | Aceitas | Não aceitas | Arquivo |
| --- | ---: | ---: | --- | --- | ---: | ---: | --- |
| 2023 | 35 | 35 | — | 07/03/2023 a 02/02/2024 | 17 | 18 | Word (`.docx`) |
| 2024 | 23 | 26 | 10, 24 e 25 | 17/01/2024 a 20/12/2024 | 12 | 11 | PDF com texto |
| **Total** | **58** | | | | **29** | **29** | |

- Os 58 números da página e os 58 arquivos são os mesmos. A data bate em 57 (a 18/2023 está como 08/07 na página e
  18/07 no arquivo; vale o arquivo) e a admissibilidade nos 58.
- **Assuntos:** benefício, isenção, redução ou crédito em 14, DIFAL em 9, substituição tributária em 8 (contagem pelas
  palavras da linha "ASSUNTO"; uma consulta pode estar em mais de um). Outras 30 não citam nenhum dos três.
- **A publicação parou:** a resposta mais nova é de 20/12/2024.

### 4.2 Acórdãos

| Ano | No portal | Maior número | Faltam na numeração | Com texto no PDF | Só imagem | Texto no Diário | Sem texto |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 2020 | 147 | 156 | 9 | 1 | 146 | 146 | — |
| 2021 | 131 | 136 | 5 | 0 | 131 | 131 | — |
| 2022 | 112 | 112 | 0 | 0 | 112 | 112 | — |
| 2023 | 128 | 128 | 0 | 0 | 128 | 122 | 1 a 6 |
| 2024 | 147 | 150 | 3 | 0 | 147 | 147 | — |
| 2025 | 136 | 141 | 5 | 44 | 92 | 92 | — |
| 2026 | 62 | 73 | 11 | 62 | 0 | — | — |
| **Total** | **863** | | **33** | **107** | **756** | **750** | **6** |

- **A pasta de 2021 tem mais 4 PDFs, que são de 2019:** o `154.pdf`, o `155.pdf`, o `156.pdf` e o `158.pdf` trazem na
  imagem "Acórdão nº 0154/2019", e assim por diante, com o carimbo de fevereiro de 2020. Pelo nome do arquivo virariam
  acórdãos de 2021, que não existem. Ficam numa lista de exceções do código.
- **Quando a imagem acabou:** em 2025 têm texto o 20, o 95, o 96, o 97 e todos de 101 em diante; em 2026, todos.
- **21 acórdãos estão no Diário e não no portal:** 31 a 33 e 138 a 143 de 2020; 16, 34, 35, 37 e 92 de 2021; 45, 77 e 121
  de 2024; 61 a 64 de 2025. Com eles, 2020, 2021, 2022 e 2024 ficam completos, e os números que faltam caem de 33 para
  12: o 118/2025 e 11 de 2026.
- **O leitor do estudo separou 770 dos 771 textos do Diário.** No que falta, o 79/2020, a diagramação pôs o cabeçalho no
  meio do parágrafo da decisão do vizinho.
- **O portal corre atrás do Diário:** o 73/2026, o mais novo, foi julgado em 23/06, saiu no Diário em 12/08 e entrou no
  portal em 25/09. A edição de 20/08/2026 já trazia do 89 ao 104. Em 2026 o portal recebeu arquivos em 4 dias.
- **Os 6 primeiros de 2023** saíram nas duas edições que o Diário entrega vazias. Se o site as consertar, entram.

| Tipo de recurso (877 textos lidos) | Acórdãos |
| --- | ---: |
| Voluntário (do contribuinte) | 490 |
| *Ex officio* (a decisão de 1ª instância favorável ao contribuinte sobe sozinha) | 164 |
| Voluntário e *ex officio* | 141 |
| Embargos de declaração | 71 |
| Cabeçalho não lido pela medição | 11 |

Votação: unanimidade em 762, maioria em 13; nos outros a palavra não aparece (48) ou a medição só achou a ementa (54).

## 5. O documento

### 5.1 Consultas

Os 58 seguem o mesmo modelo, sem exceção:

1. **Cabeçalho:** "RESPOSTA À CONSULTA Nº 002/2023", "PROCESSO SEI Nº …", "DATA:", "CNAE PRINCIPAL:" (falta numa
   consulta interna da própria SEFAZ), "ASSUNTO:" e "ADMISSIBILIDADE: ACEITA" ou "NÃO ACEITA".
2. **"EMENTA:"**, em maiúsculas, e a frase "A fundamentação se baseia no Convênio…" (56 de 58).
3. **"Relato"** (58 de 58): o caso, com o consulente chamado de "o Interessado" ou "a Consulente".
4. **"PRESSUPOSTOS DE ADMISSIBILIDADE"**, sobretudo nas não aceitas: por que a consulta não atende ao RPAT/RN.
5. **"RESPOSTA À CONSULTA"** (58 de 58): a resposta, até o fim do arquivo. **Não há assinatura** nem nome de servidor.

- **Tamanho:** mediana de 5.449 caracteres, de 2.022 a 16.085. As aceitas têm mediana de 6.677 e as não aceitas, 4.432;
  nas não aceitas a resposta em si tem só ~130, salvo em três (a 27/2023, que explica o motivo, a 2/2024 e a 3/2024).
- **Leitura:** o PDF de 2024 sai pelo `kit::pdf`. O Word de 2023 é pesado só pelas duas fontes embutidas; não tem caixa
  de texto, nota nem cabeçalho de página, e a numeração automática é decimal nos 35, que o `kit::docx` já lê.
- **Dados pessoais:** nenhum CPF. CNPJ em 2 e inscrição estadual em 3, num total de 4 respostas; 4 citam uma empresa
  pelo nome, em 2 delas a própria parte (D-RNCON-7).

### 5.2 Acórdãos

#### 5.2.1 A estrutura

A mesma no PDF e no Diário:

1. **Cabeçalho:** "PROCESSO Nº" (ou "PROTOCOLO Nº"), "PAT Nº" com a unidade, "RECURSO", "RECORRENTE", "RECORRIDO" e
   "RELATOR"; às vezes "ADVOGADO".
2. **"ACÓRDÃO Nº 0047/2022 – CRF"**, com 2 a 6 dígitos ("000049/2021"), com ou sem o "Nº" e o "– CRF"; um é "ACÓRDÃO
   VOTO VISTA Nº 0038/2022". Um leitor que só aceite 4 dígitos perde 4 acórdãos.
3. **"EMENTA:"** os temas em maiúsculas, fechando com o desfecho, e de 1 a 6 itens numerados com a tese. O último
   costuma dizer "Recurso voluntário conhecido e não provido. Manutenção da decisão singular. Auto de infração
   procedente."
4. **A decisão:** "Vistos, relatados e discutidos estes autos, ACORDAM os membros do Conselho de Recursos Fiscais …, por
   unanimidade de votos, … em conhecer e negar provimento …, mantendo a decisão singular e julgando o auto de infração
   procedente."
5. Local, data e assinaturas, que na resenha do Diário aparecem uma vez só, para a sessão inteira.

O texto tem mediana de ~2.500 caracteres (~1.500 no p10, ~4.500 no p90, ~8.700 no maior). **O Diário nunca publica o
relatório e o voto.** No portal, 21 PDFs em imagem têm 5 páginas ou mais (14 deles de 2024) e parecem trazer o acórdão
inteiro: os 3 abertos (6/2022, 27/2023 e 15/2024) têm o relatório. São a única parte do acervo em que um OCR
acrescentaria conteúdo.

#### 5.2.2 A leitura no Diário

- **Nas edições em PDF, o `pdftotext` sem `-layout` dá a ordem certa** das colunas. O bloco de cada acórdão vai do
  "PROCESSO Nº" anterior ao cabeçalho até o fim do parágrafo "Vistos…".
- **Em 11 edições de 25/09 a 22/10/2020 o Diário publicou só a ementa**, sem o parágrafo da decisão. Por isso a busca
  por "ACORDAM os membros do Conselho de Recursos Fiscais" não acha essas resenhas. O desfecho está no fim da ementa.
- **36 números aparecem em mais de um dia.** Em 32 é o mesmo acórdão, quase sempre "republicado por incorreção" (em 12 o
  número do processo foi corrigido). **Em 4 é outro acórdão, com o número errado**, e o carimbo e o processo do PDF do
  portal dizem qual vale:

| Número | Vale | Não vale |
| --- | --- | --- |
| 52/2020 | 01/10/2020 | 29/06/2021: é o 52/2021, publicado de novo com o número certo em 02/07/2021 |
| 46/2021 | 15/07/2021 | 28/07/2022: é o 46/2022, escrito "0046/2021" |
| 15/2023 | 13/05/2023 | 08/12/2023: é o 115/2023, escrito "0015/2023" |
| 86/2025 | 02/09/2025 | 22/08/2025: outro processo, de número certo não identificado |

- **Outros números errados sem repetição:** o 54/2020 saiu como "0054/2019" e o 54/2022 como "0054/20222".

#### 5.2.3 O que o resultado quer dizer

- **"Procedente" fala do auto de infração, não do recurso:** auto procedente é cobrança mantida.
- **O texto diz o resultado em 756 de 877:** mantida 318, mantida em parte 305, cancelada 78, anulada 55. Em 704 está na
  decisão e em 52 só na ementa. Onde os dois dizem, concordam em 659 e divergem em 22 (vale a decisão).
- **Os outros 121:** 65 são embargos, que mantêm ou esclarecem o acórdão anterior; o resto é conversão em diligência,
  anulação da decisão de 1ª instância ou redação que a medição não pegou.
- **"Provido" inverte a resposta se for lido sozinho.** Dos 179 acórdãos em que a medição leu "dar provimento" e o
  resultado, a cobrança ficou mantida em 58, mantida em parte em 78, cancelada em 26 e anulada em 17. O recurso *ex
  officio* provido, por exemplo, **restaura** a cobrança que a 1ª instância tinha cancelado.

#### 5.2.4 Dados pessoais

Empresa em 744 dos 877; em 109 a parte não tem marca de empresa no nome (pessoa ou firma individual); 24 não lidas. O CPF
aparece em 2, sem pontos, colado ao nome da parte; o CNPJ da parte, em 1. Advogado em 19.

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit:** `kit::pdf`, `kit::docx` e `kit::html::html_para_texto` bastam.
- **Dois subcomandos na `rn`:** `auli-scraper-rn consultas` e `auli-scraper-rn acordaos`, fora do `all`, um `.md` por
  documento em `data/rn/docs/consultas/` e `data/rn/docs/acordaos/`.
- **A lista da D-CRFRN-3** entra como uma tabela no crate, gerada uma vez a partir desta medição, com um teste que
  confere a contagem (750 + 21 números) e os 4 números trocados do §5.2.2.
- **Registry, prompts, aba e MCP** como nos outros estados; o `entities.ts` regerado; os casos `Resposta à Consulta nº
  4/2024` → (2024, 4), `Acórdão CRF/RN nº 35/2024` → (2024, 35) e `Súmula CRF/RN nº 4` no teste do `indice.rs`.
- **Pipeline:** `auli-scraper-rn consultas` → `auli-collections rn sinopse` → `scripts/build-packs.sh rn consultas`; e
  `auli-scraper-rn acordaos` → `scripts/build-packs.sh rn acordaos`.

## 7. Plano

1. **PR das consultas** (D-RNCON-1..9). Validação sem rede sobre os 58 arquivos: 58 gravadas, nenhuma fora.
2. **PR dos acórdãos** (D-CRFRN-1..12). Validação sobre os 107 PDFs, os 129 atos e as 96 edições: 878 acórdãos e
   10 súmulas, 6 listados como sem texto; a rodada seguinte não grava nada. Testes com textos pequenos, nomes e números
   trocados por fictícios, e os defeitos reintroduzidos de propósito, um por regra.
3. **Depois de cada merge:** a 1ª coleta com o AuliBot, o pack, o restart e o deploy pelo mantenedor, e os manuais.

## 8. Riscos e pendências

- **O AuliBot não foi testado no Diário nem na nuvem.** O Diário está atrás do Cloudflare; se barrar, a decisão volta ao
  mantenedor.
- **O carimbo é manuscrito**, e a lista foi lida a olho. O risco é pequeno: o texto da edição confirma o número. Mas o
  número do Diário também erra (§5.2.2). Como fora os 6 não sobra número sem texto nem com dois processos em aberto, só
  uma troca entre dois acórdãos passaria sem aviso.
- **Os 6 sem texto (1 a 6/2023) pedem OCR**, que não está instalado, a digitação da ementa a partir da imagem, que é
  legível, ou que o Diário conserte as duas edições vazias. São menos de 1% do acervo.
- **As novidades de 2026 dependem do portal**, que se atrasa meses. A busca nova do Diário (`/api/public/busca`, pública,
  em JSON) pode encurtar isso, mas em 25/12/2026 ela só tinha edições de dezembro e nenhum acórdão do CRF. Rever quando
  a primeira resenha sair ali.
- **As consultas podem não voltar.** Se a página de 2025 continuar em "Em breve", a coleção fica nas 58.
- **Outro PDF em pasta errada** só é notado quando tem texto, como os de agora em diante (D-CRFRN-4).

## 9. Achados laterais (fora do escopo)

- **Acórdãos anteriores a 2020** têm pasta no mesmo portal, e o Diário na internet começa em 2007. Não foram contados.
- **As pautas de julgamento** e as **resoluções do CRF** têm pasta própria no portal.
- **A nuvem pública** (`drive.rn.gov.br/index.php/s/SEFAZ-GOVRN`) serve pastas inteiras num pedido só, o que serve para
  qualquer outra coleção que a SEFAZ-RN publique ali.
