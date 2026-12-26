# ESTUDO — Acórdãos do TATE e pareceres da GETRI de Rondônia (coleções `acordaos` e `consultas` da entidade `ro`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, menos a
D-TATERO-12, **aprovada pelo mantenedor em 25/12/2026**; ele pediu para seguir sem perguntas, e a implementação (§10) as
adota até ele revisar.
**Órgãos:** o TATE/RO (Tribunal Administrativo de Tributos Estaduais) julga os autos de infração da SEFIN-RO. A 2ª
instância são a 1ª e a 2ª Câmara e a Câmara Plena. Faz em Rondônia o papel do TARF no RS, do TAT em SC e no MS e do
TATE em PE, com quem divide a sigla. A GETRI (Gerência de Tributação) da SEFIN-RO escreve os pareceres sobre a
legislação, como a GEOT em Goiás.
**Hoje a `ro` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** cerca de 370 requisições em 24 e 25/12/2026, com um nome de cliente genérico (`estudo-probe/1.0`),
uma por vez e com 1 s ou mais entre elas: cerca de 295 ao `tate.sefin.ro.gov.br`, 38 ao `legislacao.sefin.ro.gov.br` e
33 ao `www.sefin.ro.gov.br`, contando as da triagem de 24/12, e 3 apertos de mão TLS para ver a cadeia. As
contagens são de programas que leem os marcadores do §5; a olho, poucas folhas de cada tipo. **Lidos inteiros:** os 165 posts do TATE, os 4 arquivos anuais de ementas de 2020 a 2023 (3.212 folhas de acórdão), as 7
súmulas, os 10 enunciados e os 19 pareceres de 2020 em diante. O arquivo de ementas de 2019 também foi aberto, só para
conferir o formato. **Por amostra:** os PDFs dos acórdãos, 231 lidos: 190 sorteados com cota por ano e órgão, 38
sorteados entre os processos mais antigos julgados de 2024 em diante e 3 escolhidos porque não tinham folha no arquivo
do ano; mais 5 para conferir o número a olho. O AuliBot não foi testado nestes endereços, porque o UA dele leva um
e-mail que a sessão do Claude não envia; o coletor da `ro` já o usa em outro endereço da SEFIN. Nada foi gravado em
`data/`.

> **TL;DR: os acórdãos dão uma boa coleção, com ~4.130 de 2020 a julho de 2026. De 2020 a 2023 o texto vem de 4
> arquivos anuais; de 2024 em diante, do PDF de cada caso. Os pareceres são só 19, quase todos respostas a unidades da
> própria SEFIN.**
>
> - **Nenhum caso escaneado de 2020 a 2023 se perde.** Os PDFs desses anos são quase sempre imagem (os 12 da amostra de
>   2021, 12 de 15 de 2022, 9 de 19 de 2023), mas os 4 arquivos anuais trazem a folha de cada acórdão em texto:
>   cabeçalho, ementa e decisão. Cruzados com os posts, cobrem todos os casos (§4.1).
> - **De 2024 em diante não há arquivo anual.** São 1.013 PDFs, e os 124 da amostra com processo aberto de 2021 em
>   diante têm texto. Os processos antigos, de papel, são imagem em 37 de 47: ~105 dos 1.013 (estimativa). Esses entram
>   só com a ementa curta da lista (D-TATERO-9).
> - **O resultado sobre a cobrança está escrito em todos:** a decisão diz "mantendo a decisão de 1ª instância de
>   procedente" ou "reformando de procedente para improcedente" (§5.2). "Desprovido" quer dizer cobrança mantida em
>   1.131 recursos voluntários e cobrança cancelada em 415 recursos de ofício.
> - **O número se repete.** Cada câmara tem a sua numeração, e a folha às vezes traz a câmara ou o ano errado: 83 números
>   estão em dois ou mais casos (D-TATERO-4).
> - **17 súmulas e enunciados** entram junto (D-TATERO-10).
> - **Pareceres:** 3 respondem a consulta de fora da SEFIN, 1 é normativo e 15 respondem a unidades internas. Nenhum é
>   de 2025. São 20 requisições; o mantenedor decide se vale a aba (D-ROCON-1).

## 1. Decisões (propostas)

"Medição" quer dizer que a proposta saiu dos números do estudo; "precedente", que segue o que outro estado já faz; "a
decidir", que o mantenedor deve olhar com atenção.

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-TATERO-1** | **Os acórdãos da 2ª instância do TATE de 2020 em diante entram na coleção `acordaos` da `ro`, num PR só** (scraper, registry, prompt, aba e MCP), como o TAT/MS e o CONSEF/BA. São ~4.130: 3.119 de 2020 a 2023 e 1.013 de 2024 a julho de 2026. Entram a 1ª e a 2ª Câmara e a Câmara Plena. Ficam de fora a 1ª instância (2.879 casos nos mesmos posts) e o que é de antes de 2020. | precedente |
| **D-TATERO-2** | **Duas fontes, divididas pelo ano.** De 2020 a 2023, a folha de cada acórdão nos 4 arquivos anuais da página "Consultar Ementas" (`2020-EMENTAS.docx`, `2021-EMENTAS.docx`, `EMENTAS-2022.pdf` e `2023-EMENTAS-6.pdf`). De 2024 em diante, o PDF de cada caso, pelos links dos posts do WordPress. Os posts de julho de 2021 a 2023 servem para dar o link do PDF a cada folha (D-TATERO-11). | medição |
| **D-TATERO-3** | **Os votos de 2023 vêm dos PDFs; os de 2020 a 2022 não.** Para as Câmaras de 2023 (585 casos, ~460 MB), o coletor baixa também o PDF: com texto (10 de 19 na amostra), o documento ganha o relatório e o voto; sem texto, vale a folha do arquivo anual. Para 2022 seriam ~880 PDFs e ~1,5 GB para ganhar ~170 votos (3 de 15); para 2021, ~2,6 GB para ganhar nenhum; e a Câmara Plena de 2022 e 2023 é imagem nos 12 vistos. A alternativa é ficar só com a folha até 2023, e gastar 585 pedidos a menos. | a decidir |
| **D-TATERO-4** | **Identidade = (órgão, número, ano) como a folha os escreve, mais o PAT (número do processo) quando outro caso já tem os mesmos três.** **Título `Acórdão TATE/RO 1ª Câmara nº 246/2020`, `Acórdão TATE/RO Câmara Plena nº 4/2026`** e, na repetição, `Acórdão TATE/RO 1ª Câmara nº 224/2022 (PAT 20182900100001)`. O ano de 2 dígitos vira 4, e saem os zeros à esquerda. O primeiro caso, pela data da sessão, fica sem o PAT; os seguintes levam. O "/RO" separa do TATE de PE. O `indice.rs` já lê (2020, 246) e (2022, 224) e ganha os casos de teste. O coletor não corrige a câmara nem o ano da folha, porque é assim que o acórdão é citado (§4.1). Quando a folha não traz a câmara (5), vale a da linha "RELATÓRIO". | medição |
| **D-TATERO-5** | **Folha que não foi julgada fica de fora:** 90 folhas dos arquivos anuais têm o carimbo "RETIRADO DE PAUTA" ou "JULGAMENTO SUSPENSO" e um número que quase sempre foi para outro caso. No Word o carimbo é uma caixa de texto; no PDF de 2022, uma linha. As 6 folhas copiadas (mesmo caso, mesmo número, texto 99,8% igual ou mais) viram uma cada. | medição |
| **D-TATERO-6** | **Entram todos os tipos:** voluntário, de ofício, os dois juntos, retificação de julgado, revisional, especial e representação (§4.1). O tipo vai para o resumo. | medição |
| **D-TATERO-7** | **Resultado por extenso, tirado da decisão** ("Vistos, relatados e discutidos estes autos, ACORDAM…"), nunca de "provido": o que a 2ª instância deixou de pé, isto é, o termo mantido ("mantendo a decisão … PROCEDENTE") ou o segundo termo da reforma ("de procedente para IMPROCEDENTE"). Procedente → "cobrança mantida"; improcedente → "cobrança cancelada"; parcial procedente → "cobrança mantida em parte"; nulo → "auto de infração anulado". Sem ele na decisão (25 folhas), vale o da ementa, que usa as mesmas frases. Se a decisão e a ementa divergirem (3 de 3.125 no coletor), o resumo não traduz: repete a decisão, e a rodada avisa. | medição, precedente |
| **D-TATERO-8** | **Texto gravado:** `ementa` = a manchete em maiúsculas depois de "EMENTA", até a 1ª frase em texto corrido. `## resumo` = o resultado (D-TATERO-7), o tipo do recurso, o órgão, a votação, a data da sessão, os valores do crédito tributário quando a folha os traz, a ementa inteira e a decisão, sem LLM. `## corpo` = o cabeçalho (processo, recurso, recorrente e recorrida sem o nome, D-TATERO-12), o relatório e o voto quando o PDF tem texto, a ementa e a decisão. Saem os cabeçalhos e rodapés repetidos em cada página, "Participaram do julgamento…", as assinaturas e o "Termo de assinatura do acórdão". **O número e a data nunca são lidos do Termo:** em 23 de 27 ele traz outro número e outra data (§5.1). | medição, precedente |
| **D-TATERO-9** | **O acórdão de 2024 em diante com o PDF escaneado entra com a ementa curta da lista** e um aviso no corpo de que o inteiro teor está só no PDF, que é uma imagem. A lista não dá o número, só o processo e o mês: o título é `Acórdão TATE/RO – PAT nº 20192900400001 (sessão de 09/2025)`. São ~105 (estimativa); a 1ª rodada conta e lista. É a regra do SP TIT (D-TIT-4) e, em parte, a do PE (D-TATE-8). As alternativas são deixá-los de fora, só listados, ou o OCR (§8). | a decidir |
| **D-TATERO-10** | **As 7 súmulas e os 10 enunciados do TATE entram na mesma coleção**, dos 17 PDFs das páginas "SÚMULAS DO TATE-RO" e "ENUNCIADOS TATE-RO" (todos com texto): `Súmula TATE/RO nº 7/2023` e `Enunciado TATE/RO nº 6`. As súmulas 1 a 3 (2016 e 2019) e os enunciados não têm ano no número e ficam no fim da lista da aba. A Súmula 5/2021 entra com o aviso da suspensão de 01/05 a 31/12/2023, que está no próprio PDF. Fora do corte de ano, como no ES e no MS. | medição, precedente |
| **D-TATERO-11** | **`link` = o PDF do caso**, que abre no navegador. As folhas sem PDF (as de 2020, as de janeiro a junho de 2021 e umas 160 das outras) levam ao arquivo do ano: o `.docx` de 2020 e de 2021, que baixa, ou o PDF de 2022 e de 2023 com a página (`…/EMENTAS-2022.pdf#page=40`). | medição |
| **D-TATERO-12** | **Dados pessoais: os nomes das partes não são gravados, nem de pessoa nem de empresa, como no DF (D-TARFDF-9).** A linha da parte diz o papel ("o contribuinte", "o responsável solidário", "a Fazenda Pública Estadual"), e saem com ela o advogado, o CNPJ, a inscrição e o endereço. O nome de pessoa que a ementa, a decisão ou o voto repetem vira "[NOME OMITIDO]", e a placa de veículo, "[PLACA OMITIDA]". O nome de empresa no meio do texto fica, e o de quem julga ou fala pela Fazenda também. **CPF e CNPJ viram "(...)"**: o TATE está trocando os PDFs por versões "MASCARADO" sem eles, e o texto gravado não deve guardar o que ele tirou. A assinatura digital, que traz o CPF do julgador, sai com as assinaturas. **Registry:** `tribunal = "TATE"`, `tribunal_nome = "Tribunal Administrativo de Tributos Estaduais de Rondônia"`, `prompt_acordaos = "prompts/ro-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o resultado, a retificação de julgado, que até 2022 só há ementa e decisão, que os nomes saíram de propósito e que o TATE de PE é outro tribunal. | **aprovada pelo mantenedor em 25/12/2026** |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-ROCON-1** | **Os 19 pareceres da GETRI de 2020 em diante entram na coleção `consultas` da `ro`, num segundo PR, pequeno.** A favor: são a interpretação oficial da SEFIN sobre DIFAL, combustíveis, crédito do ativo imobilizado, Simples Nacional e transporte, e custam 20 requisições. Contra: 15 respondem a unidades internas, só 3 a quem consulta de fora, nenhum é de 2025, e uma aba com 19 documentos diz pouco. A alternativa é não abrir a coleção. | a decidir |
| **D-ROCON-2** | **Fonte: a API da busca de legislação.** A lista é `GET https://legislacao.sefin.ro.gov.br/pesquisar_lei?page=1&leis=&q=&categories=128,124,121&year=2020,…,2026&status=&sort_by=2&por_pagina=100` (Pareceres, Pareceres Normativos e Informações Fiscais). O texto é `GET /pesquisar_detalhe_lei/<lei>`, campo `texto_html`, com os parágrafos e as tabelas; o campo `texto` da lista vem numa linha só. Toda rodada lê a lista inteira e só busca o detalhe dos novos. | medição |
| **D-ROCON-3** | **Nunca usar nem linkar os PDFs do portal antigo** (`www.sefin.ro.gov.br/lista.jsp?tipo=lei&formato=120`): em 10 dos 19, eles mostram o que a API esconde com `***`. | medição |
| **D-ROCON-4** | **Identidade = (categoria, número, ano) do campo `identificador`** ("PARECER 26/2024"), conferida com o número do texto quando ele o traz (13 de 13 iguais). **Título `Parecer GETRI nº 26/2024` e `Parecer Normativo GETRI nº 46/2026`**. O `indice.rs` já lê (2024, 26), como no GO. | medição |
| **D-ROCON-5** | **Texto gravado:** `ementa` = o campo `titulo` da API (19 de 19). `## resumo` = sinopse do LLM, como nas consultas dos outros estados. `## corpo` = da "EMENTA" ou do "RELATÓRIO" até o local e a data; saem o cabeçalho do órgão e, em 3, a assinatura e a linha da autenticidade do SEI. A linha "Assunto" do cabeçalho, que em 3 conta de onde veio a pergunta, fica no começo do corpo. | medição, precedente |
| **D-ROCON-6** | **Data = a do fim do texto** ("Porto Velho - RO, 12 de novembro de 2024"; 17 de 19) e, sem ela, `publicacaodoe`, que em 5 dos 17 vem de 1 a 23 dias depois. O campo `publicacao` não serve: é o dia em que o texto entrou no sistema, quase sempre novembro ou dezembro de 2025. | medição |
| **D-ROCON-7** | **O que a API esconde fica escondido:** `***` e `XXXX` ficam como estão (15 dos 19 têm um dos dois). Nenhum CPF nem CNPJ no texto da API. O nome de pessoa que ela deixar passar vira "[NOME OMITIDO]" (a regra da D-TATERO-12; nenhum caso nos 19); o de empresa fica. | precedente |
| **D-ROCON-8** | **O Parecer 348/2020 entra só com a ementa** e o aviso de que o texto não está na API (103 caracteres). O PDF dele é uma imagem e mostra o nome de quem perguntou. | medição |
| **D-ROCON-9** | **`link` = `https://legislacao.sefin.ro.gov.br/normas/<lei>`**, a página do próprio site, que carrega o texto por JavaScript. **Registry:** `rotulo_consulta = "Parecer"`, `prompt_consultas = "prompts/ro-consultas.txt"` e `consultas` em `collections`. O prompt diz que muitos pareceres respondem a unidades da SEFIN, que só o normativo foi feito para uniformizar o entendimento, e que o 26/2024 mudou o 188/2022 (DIFAL). | medição |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Arquivos anuais** (`tate.sefin.ro.gov.br/consultar-ementas/`) | 5 arquivos, de 2019 a 2023: 2019 a 2021 em Word, 2022 e 2023 em PDF com texto. Uma folha por acórdão, com cabeçalho, ementa e decisão | **acórdãos de 2020 a 2023** |
| **Posts do TATE** (`/wp-json/wp/v2/posts`) | 165 posts, um por mês e instância. Cada um é uma tabela com o processo, a ementa curta e o link do PDF, de julho de 2021 a julho de 2026 na 2ª instância | **acórdãos de 2024 em diante** e links |
| **Súmulas e enunciados** (`/sumulas-do-tate-ro/` e `/enunciados-tate-ro/`) | 17 PDFs com texto | **entram** (D-TATERO-10) |
| Portal antigo da SEFIN (`conteudo.jsp?idCategoria=533`) | ementários mês a mês em `.doc`, de 2016 a dezembro de 2021 | não usado: os arquivos anuais têm o mesmo |
| **Busca de legislação** (`legislacao.sefin.ro.gov.br`) | leis, decretos e 200 pareceres, com uma API em JSON | **consultas** |
| Lista de pareceres do portal antigo (`lista.jsp?tipo=lei&formato=120`) | 230 pareceres em PDF, de 1998 a 2026; os mesmos 19 de 2020 em diante | só conferência (D-ROCON-3) |

A página "Ementário" do TATE está vazia, e a "Câmara Plena 2025" também.

## 3. Acesso

- **Sem login, sem desafio, sem recusa.** De 232 links de PDF pedidos na amostra, 1 deu 404; todo o resto respondeu 200.
- **TLS 1.2 e cadeia completa** nos três endereços: `sefin.ro.gov.br` ← Sectigo OV R36 ← Sectigo Root R46 ← USERTrust
  RSA. Verificada sem ajuste; não precisa de âncora embutida nem de `native-tls`.
- **`robots.txt`:** o do TATE só fecha `/wp-admin/`; o da legislação dá 404. De todo modo vale a D-FROTA-ROBOTS.
- **O WordPress do TATE entrega os posts inteiros:** 2 pedidos de 100 posts (3,15 MB) trazem todas as listas. A página
  de cada ano só repete os links dos posts.
- **Custo da 1ª coleta dos acórdãos:** 2 pedidos de posts, 3 páginas, 4 arquivos anuais (38,8 MB), 17 súmulas e
  enunciados, 1.013 PDFs de 2024 em diante (~480 MB) e 585 de 2023 (~460 MB). São ~1.625 requisições, ~1 GB e cerca de
  1 hora com 1 s entre elas (cada PDF leva 1,2 s em média). Os tamanhos são estimativas pela média da amostra: 0,47 MB
  por PDF em 2024 e 2025, 0,51 MB em 2026 e 0,79 MB em 2023.
- **Rodada de atualização dos acórdãos:** os 2 pedidos de posts, as 2 páginas de súmulas e enunciados, a "Consultar
  Ementas" e os PDFs novos, de 15 a 50 por mês. Novo é o (processo, órgão, mês da sessão) que ainda não tem PDF no
  cache. Os 4 arquivos anuais são de anos fechados e só voltam à rede se o link mudar.
- **Custo dos pareceres:** 1 pedido da lista (335 KB) e 19 do texto (1,4 MB), menos de 1 minuto. Depois, só a lista.

## 4. O acervo

### 4.1 Acórdãos

| Ano | 1ª Câmara | 2ª Câmara | Plena | Total | Sessões | De onde vem o texto |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 2020 | 280 | 282 | 5 | 567 | 03/02 a 16/12 | arquivo anual |
| 2021 | 465 | 474 | 21 | 960 | 01/02 a 17/12 | arquivo anual |
| 2022 | 456 | 471 | 23 | 950 | 14/02 a 16/12 | arquivo anual |
| 2023 | 304 | 308 | 36 | 648 | 06/02 a 15/12 | arquivo anual e PDF |
| 2024 | | | 13 | 415 | fevereiro a dezembro | PDF |
| 2025 | | | — | 421 | fevereiro a dezembro | PDF |
| 2026 | | | — | 177 | fevereiro a julho | PDF |

De 2020 a 2023 são as folhas julgadas, com a câmara escrita na folha. São 3.125 e viram **3.119 documentos** sem as 6
cópias (o programa do estudo contou 3.122 e 3.116; ver §10). De 2024 em diante são os casos diferentes por (processo, órgão, mês) na lista: **1.013**, e a lista não separa a
1ª da 2ª Câmara. Os posts de 2026 misturam as Câmaras e a Plena.

**Os arquivos anuais cobrem todos os casos de julho de 2021 a 2023.** Dos casos com PDF nos posts desse período, só 15
não têm no arquivo anual uma folha com o mesmo número de processo, e os 15 foram achados:

- 2 estão numa folha que julga três processos juntos (27 folhas têm mais de um processo na linha);
- 1 é um acórdão de junho de 2024 posto também no mês errado (dezembro de 2023), e o PDF tem texto;
- 12 têm no arquivo anual uma folha com o processo digitado errado (um dígito a menos ou trocado). Em 6 o número do
  acórdão foi conferido a olho no PDF ou pelo texto dele; nos outros 6, pelo mês, pela ementa e pelo processo quase
  igual.

Ao contrário, 120 folhas de julho de 2021 a 2023 não têm PDF nos posts, e as 566 de 2020 e quase todas as 359 de
janeiro a junho de 2021 também não: a folha é o único texto.

**Onde o arquivo anual e o PDF podem ser comparados, eles são iguais:** nos 14 PDFs de 2022 e 2023 com texto, o número,
a câmara, a data e o resultado batem com os da folha.

**Os números repetidos.** A folha traz o número por câmara ("ACÓRDÃO Nº 170/2022/2ª CÂMARA/TATE/SEFIN"). Lidos como
estão escritos, 89 números aparecem em mais de uma folha: 6 são cópias e 83 são casos diferentes. A causa é a digitação:
70 folhas trazem uma câmara que não é a do dia da sessão (a 1ª se reúne às segundas e quartas, a 2ª às terças e
quintas), 5 não trazem câmara, e 18 trazem um ano que não é o do arquivo. Trocar a câmara pelo dia da semana e o ano pelo do arquivo deixa só 29
repetidos, mas dá ao acórdão um número que ele não tem no papel. Por isso a D-TATERO-4 mantém o que está escrito e usa o
processo para desempatar. Na amostra de 2024 em diante, 2 números de 134 também se repetem.

**Os tipos** (2020 a 2023): voluntário 1.909, de ofício 872, voluntário e de ofício 167, retificação de julgado 106,
revisional 48, especial 17 e representação 3. **A votação:** unânime em 3.022, por maioria em 83, por desempate em 9; 8
sem nenhuma das palavras. **O tributo** é quase sempre o ICMS; 9 folhas são de ITCD e nenhuma de IPVA.

**De 2024 em diante:**

- **A lista atrasa:** o post sai 85 dias depois do fim do mês da sessão, na mediana. O mais novo é o de julho de 2026,
  posto em 03/11/2026.
- **O mesmo processo volta** em 40 casos, 26 deles no post de julho de 2026: na amostra são retificações de julgado e
  acórdãos da Câmara Plena sobre um acórdão anterior, e cada um é um documento.
- **O mesmo acórdão tem dois PDFs** em 41 casos, porque o arquivo foi posto de novo: vale o do post mais novo.
- **Faltam alguns de 2025:** os maiores números vistos na amostra são o 258 na 1ª Câmara e o 215 na 2ª, 473 ao todo,
  contra 421 na lista.
- **Os posts mudam depois de publicados:** 29 dos 165 foram editados em 19/11/2026, e 118 dos 1.013 PDFs têm
  "MASCARADO" no nome (111 de 2026).

**Os escaneados.** A regra é a idade do processo: os de papel são imagem.

| PDFs de 2024 em diante, na amostra | Com texto | Imagem |
| --- | ---: | ---: |
| Processo aberto de 2021 em diante | 124 | 0 |
| Processo de 2020 ou antes, sessão até maio de 2025 | 8 | 7 |
| Processo de 2020 ou antes, sessão de junho de 2025 em diante | 2 | 30 |

Nos 1.013 há 137 processos de 2020 ou antes, 50 no primeiro grupo e 87 no segundo: ~105 escaneados (estimativa). Quase
todos são sessões de agosto a novembro de 2025.

### 4.2 Consultas

| Ano | Pareceres | Quais |
| --- | ---: | --- |
| 2020 | 2 | 348 e 442 |
| 2021 | 3 | 11, 51 e 54 |
| 2022 | 5 | 34, 129, 188, 192 e 197 |
| 2023 | 3 | 93, 99 e 154 |
| 2024 | 5 | 4, 7, 14, 22 e 26 |
| 2025 | 0 | |
| 2026 | 1 | 46 (normativo) |
| **Total** | **19** | |

- **São respostas a consulta ou opiniões normativas?** As duas coisas, mas quase nunca a um contribuinte:
  - **15 respondem a uma unidade ou a um servidor da SEFIN:** a Gerência de Fiscalização, as delegacias regionais, os
    postos fiscais, a agência de renda, a gerência do incentivo tributário. Dizem "consulta interna", ou citam o
    memorando que perguntou.
  - **3 respondem a quem consultou pelo rito do RICMS** (4/2024, 22/2024 e 93/2023): o texto fala em "a consulente", com
    o nome escondido. No 93/2023 não dá para saber se é uma empresa.
  - **1 é o Parecer Normativo 46/2026**, feito "objetivando a vinculação, unificação e uniformização do entendimento"
    sobre a redução de base de cálculo dos veículos híbridos e elétricos.
- **Só uma pequena parte é publicada:** a numeração chega a 442 em 2020 e a 197 em 2022.
- **A API tem 200 pareceres de todos os anos; a lista do portal antigo, 230.** De 2020 em diante são os mesmos 19 nas
  duas. A categoria "Informações Fiscais" (121) não tem nenhuma de 2020 em diante.

## 5. O documento

### 5.1 O acórdão

**A folha do acórdão** é igual nos arquivos anuais e no fim de cada PDF:

1. "GOVERNO DO ESTADO DE RONDÔNIA / SECRETARIA DE ESTADO DE FINANÇAS / TRIBUNAL ADMINISTRATIVO DE TRIBUTOS ESTADUAIS".
2. O cabeçalho em linhas com dois-pontos: PROCESSO (o PAT, 14 dígitos), RECURSO ("VOLUNTÁRIO Nº 454/19"), RECORRENTE,
   RECORRIDA, RELATOR e RELATÓRIO.
3. **"ACÓRDÃO Nº 246/20/1ª CÂMARA/TATE/SEFIN"**, com o ano de 2 ou 4 dígitos e zeros à esquerda às vezes.
4. **"EMENTA"**: a manchete em maiúsculas, em todas as folhas e PDFs ("ICMS – ADQUIRIR MERCADORIAS COM SITUAÇÃO CADASTRAL IRREGULAR –
   INOCORRÊNCIA –") e a tese em texto corrido, que fecha com o resultado e o recurso.
5. **"Vistos, relatados e discutidos estes autos, ACORDAM os membros…"**: a decisão e quem participou.
6. "CRÉDITO TRIBUTÁRIO ORIGINAL" e "PROCEDENTE", com os valores em reais (em 1.823 das 3.122 folhas).
7. **"TATE, Sala de Sessões, 18 de novembro de 2020."** e as assinaturas.

| Marcador | Folhas anuais (3.122) | PDFs com texto (148) |
| --- | ---: | ---: |
| Número do acórdão | 3.122 | 148 |
| Câmara escrita | 3.117 | 148 |
| Ementa | 3.121 | 148 |
| "Vistos, relatados… ACORDAM" | 3.122 | 148 |
| Data da sessão (as outras 18, com erro de digitação) | 3.104 | 148 |
| Resultado sobre a cobrança | 3.122 | 148 |

**O PDF do caso** traz antes o relatório e o voto do relator e termina na folha. O texto inteiro tem 12,5 mil caracteres
na mediana (37,6 mil no p90, 80 mil no maior). A ementa tem 731 caracteres na mediana nas folhas anuais, e a folha
inteira, 1,9 mil: é pouco texto para um resumo por LLM. O que o leitor do PDF precisa saber:

- **Vale a última folha:** o voto às vezes transcreve outros acórdãos (um PDF tem 11 linhas "ACÓRDÃO Nº"). O começo
  certo é o último "ACÓRDÃO Nº" antes do último "Vistos, relatados", o que dá a folha completa nos 148.
- **O "Termo de assinatura do acórdão"** (27 de 148, 22 deles de 2024) fala de um "ACÓRDÃO" com a numeração e a data
  de outro sistema: diferentes da folha em 23 de 27. O resultado é o mesmo.
- **Os títulos perdem os espaços** em 3 PDFs de 2024 ("GOVERNODOESTADODERONDÔNIA"), só nas linhas em negrito. Os
  marcadores têm de aceitar a palavra colada.
- **Páginas em imagem no meio do texto:** 2 PDFs têm 2 e 13 páginas em imagem, com a folha legível. Entram com o que
  há, e o corpo avisa quantas páginas faltam. Outros 4 têm só páginas quase vazias, com o cabeçalho.
- **O Word de 2020 e 2021** tem a folha em parágrafos e, em 77 folhas, em tabela; o leitor do kit já escreve as células
  com ` | `. As 87 caixas de texto (os carimbos) não estão dentro de tabela, o que o kit recusaria.
- **Datas digitadas errado:** 16 folhas têm o ano da sessão diferente do ano do arquivo: vale o do arquivo. Em 18 falta um
  "de" ou sobra uma letra ("10 fevereiro de 2020", "24 de junho 2020"): a data está lá, e o coletor a lê.

### 5.2 O que o resultado quer dizer

- **A decisão diz sempre o que ficou da cobrança.** Duas formas cobrem tudo: "mantendo-se a decisão de Primeira
  Instância de PROCEDENTE do auto de infração" (1.991 folhas) e "reformando-se a decisão… de procedente para
  IMPROCEDENTE" (1.106). Nas 25 que faltam, a mesma frase está na ementa. Um programa com meia dúzia de regras leu
  o resultado nas 3.122 folhas e nos 148 PDFs. Onde a decisão e a ementa o dizem as duas (2.684 folhas), divergem em 4.
- **O que ficou, de 2020 a 2023** (nas 4 que divergem, contado pela decisão): cobrança mantida em 1.271, cancelada em
  992, mantida em parte em 670 e auto anulado em 189. Na amostra de 2024 em diante (134), 43, 46, 36 e 9.
- **"Desprovido" muda de sentido com quem recorreu.** No voluntário, recorre o contribuinte: desprovido é cobrança
  mantida em 1.131. No de ofício, a 1ª instância sobe a própria decisão contrária à Fazenda: desprovido é cobrança
  cancelada em 415, mantida em parte em 101 e auto anulado em 75.
- **Na retificação de julgado e no revisional**, o que se mantém ou reforma é um acórdão anterior do próprio TATE. A
  frase é a mesma; o resumo diz o tipo para o leitor saber que há um acórdão antes.

### 5.3 O parecer

O texto da API é o parecer inteiro, de 4,4 mil a 62 mil caracteres (13,9 mil na mediana), menos no 348/2020. Traz
"EMENTA" em 14 de 19, "RELATÓRIO" e "CONCLUSÃO" em 16, o fecho "É o parecer" em 13 e o local e a data em 17. Em 6 falta o
número no texto: a identidade tem de vir do campo `identificador`. O `texto_html` tem de 16 a 171 parágrafos, tabelas em
4 e o brasão em imagem, que sai.

### 5.4 Dados pessoais

- **A parte no acórdão:** nas folhas de 2020 a 2023, ~2.300 nomeiam uma empresa e ~240 uma pessoa, em geral produtor
  rural ou transportador (estimativa pelas palavras do nome); o resto são retificações e recursos em que só órgãos
  aparecem no cabeçalho.
- **CPF** em 14 das 3.122 folhas e em 7 dos 148 PDFs; **CNPJ** em 4 folhas e 11 PDFs. A assinatura digital traz o CPF
  do julgador em 31 PDFs.
- **Os PDFs "MASCARADO"** (25 na amostra) não têm CPF nem CNPJ, mas mantêm o nome da parte no cabeçalho. Em pelo menos
  um escaneado de 2025 o nome de uma pessoa foi apagado.
- **Nenhum dado de saúde:** não há isenção de IPVA por deficiência. Os nomes das partes saem mesmo assim, pela regra de
  todos os estados (D-TATERO-12); o que ela alcançou está no §10.
- **Os pareceres:** a API esconde o consulente e os servidores com `***`; os PDFs do portal antigo, em 10 dos 19, não
  (D-ROCON-3).

## 6. Encaixe no Auli

- **Sem `Kind` novo.** O `auli-scraper-ro` ganha `acordaos` e `consultas`, fora do `all`.
- **O kit já lê tudo:** `kit::docx` para 2020 e 2021 (com as caixas de texto), `kit::pdf` para os outros anos e para os
  casos, `kit::html::html_para_texto` para os posts e os pareceres. A conferir antes: o Word declara uma numeração
  automática no formato `none`, que o `kit::docx` recusa se algum parágrafo a usar.
- **O resumo dos acórdãos já sai montado,** sem LLM. O dos 18 pareceres com texto passa pela sinopse do LLM.
- **Pipeline:** `auli-scraper-ro acordaos` → `scripts/build-packs.sh ro acordaos` → restart e deploy; o mesmo com
  `consultas`.
- **Prompts, aba e MCP** como o MS e o GO; o `entities.ts` regerado; os títulos novos no teste do `indice.rs`. O texto
  do MCP passa a citar o "TATE em RO", ao lado do TATE de PE.

## 7. Plano

1. **PR do `auli-scraper-ro acordaos`** (D-TATERO-1..12). O leitor da folha é um só para os arquivos anuais e para os
   PDFs, o que permite conferir um pelo outro. Testes com folhas pequenas de nomes e números fictícios: a comum, a de
   ofício, a retificação, a retirada de pauta, a repetida, o PDF com transcrição, com o Termo e com os títulos colados;
   os defeitos reintroduzidos de propósito, um por regra.
2. **Validação sem rede** sobre o que este estudo baixou: 3.212 folhas → 3.122 julgadas → 3.116 documentos, o resultado
   em todos, os 14 PDFs de 2022 e 2023 iguais à folha; a rodada seguinte não grava nada.
3. **A 1ª coleta** (~1.625 requisições, cerca de 1 hora), que conta os escaneados de 2024 em diante; o pack; o restart e
   o deploy pelo mantenedor; os manuais.
4. **PR do `auli-scraper-ro consultas`** (D-ROCON-1..9), se o mantenedor quiser a aba: 20 requisições, 19 sinopses.

## 8. Riscos e pendências

- **O OCR.** Nenhum programa de OCR está instalado, e instalar um é decisão do mantenedor (`tesseract` com o idioma
  `por`). Ele serviria para dois fins:
  - **o número, o resultado e o texto dos ~105 escaneados de 2024 em diante,** os únicos sem folha em texto. As imagens
    são limpas (as 37 vistas têm 300 dpi, preto e branco e 3 páginas na mediana), e a folha é a última página: são ~105
    páginas para o essencial. É aqui que o OCR vale mais.
  - **os votos de 2021 a 2023,** que a folha não traz: ~1.600 PDFs (estimativa) com 7 páginas na mediana.
- **Pode sair um arquivo de ementas de 2024 ou de 2025.** Ele daria a folha dos escaneados sem OCR. A rodada olha a
  página "Consultar Ementas" e avisa quando houver arquivo novo. O de 2023 saiu em maio de 2024.
- **O `.md` gravado não é regravado** (como em toda a frota). Se o TATE trocar um PDF por uma versão corrigida, fica o
  texto antigo. Os CPFs e CNPJs que a troca esconde já saem na gravação (D-TATERO-12).
- **O link do PDF pode quebrar** quando o TATE troca o arquivo: 1 de 232 já dá 404. O caso segue com a folha anual, e a
  rodada lista os quebrados.
- **Os rótulos dos posts têm erros:** um post de dezembro de 2021 está em "Sem categoria" e repete outro; o "Pautas
  2022" está na 2ª instância e é de pautas; um post de maio de 2025 é uma tabela sem links; em 23 linhas o processo
  escrito não é o do arquivo, e vale o do arquivo. 11 processos estão na lista sem PDF nenhum: 10 têm a folha
  anual, e 1, de abril de 2026, só a ementa curta.
- **A folha repetida de 2024 em diante** só se resolve depois de baixar o PDF. A ordem pela data da sessão deixa o
  título igual em toda rodada; um acórdão antigo que entre depois leva o PAT, mesmo que seja o primeiro pela data.
- **Os pareceres podem se contradizer:** o 26/2024 mudou o 188/2022. O corte de ano deixa de fora 181 anteriores a 2020,
  que o texto dos novos às vezes cita.

## 9. Achados laterais (fora do escopo)

- **A 1ª instância do TATE** está nos mesmos posts: 2.879 casos de julho de 2021 a novembro de 2026.
- **O arquivo de ementas de 2019** e os ementários mensais desde 2016 no portal antigo, no mesmo formato, para o caso de
  o corte de 2020 mudar.
- **A API da legislação** tem as leis, os decretos e as instruções normativas de Rondônia em texto, sem login: serve se
  um dia o Auli guardar legislação.
- **As pautas de julgamento** (2021 a 2026) e a composição do TATE.

## 10. Implementação (25/12/2026)

**O que foi feito.** `auli-scraper-ro acordaos` (`src/acordaos.rs`) e `auli-scraper-ro consultas` (`src/consultas.rs`), fora
do `all`, com os prompts `ro-acordaos.txt` e `ro-consultas.txt`. Nada foi coletado do portal com o coletor, e nada foi
gravado em `data/`. O registry, o MCP, a aba, os testes do `indice.rs` e os documentos da frota ficam para a integração. Dos
dois endereços novos, o `ureq` leu uma página de cada com sucesso.

**Validação sem rede,** com o que o estudo baixou:

| | Entraram | Saíram |
| --- | --- | --- |
| Arquivos anuais | 3.215 folhas | 3.125 julgadas, 90 retiradas de pauta ou suspensas; 3.119 documentos sem as 6 cópias |
| PDFs de 2024 em diante | 171 de 1.013 baixados | 134 com texto, todos lidos; 37 em imagem, com a ementa da lista |
| PDFs das Câmaras de 2023 | 20 de 589 | 10 deram o relatório e o voto; 9 são imagem; 1 não tem folha com o mesmo processo |
| Súmulas e enunciados | 17 | 17 |
| Pareceres | 19 | 19 (18 com o texto) |

- **Os 842 PDFs de 2024 em diante que o estudo não baixou** entraram no teste como se fossem imagem, só para rodar a lista
  inteira. A árvore do teste tem 4.149 documentos, mas a parte deles não diz nada sobre a 1ª coleta.
- **Um caso fica de fora:** o de abril de 2026 que a lista traz sem PDF.
- **O resultado sobre a cobrança** está por extenso em 3.250 dos 3.253 acórdãos: mantida em 1.310, cancelada em 1.037,
  mantida em parte em 707 e auto anulado em 196. Nos outros 3 a decisão e a ementa divergem, e a rodada avisa.
- **Título com o processo** por causa do número repetido: 90.
- **Nenhum campo vazio;** nenhum timbre, rodapé, Termo ou CPF e CNPJ no texto gravado. Em 2 dos 145 PDFs com texto sobra
  o nome do julgador, porque o carimbo cai em cima da linha da data ou o PDF junta dois votos.
- **Comparação com os originais:** por programa, todas as linhas das 3.125 folhas e dos PDFs com texto; a olho, 16
  documentos. No texto gravado só falta o que devia sair.
- **A segunda rodada não gravou nada** nas duas coleções.

**O que mudou em relação ao estudo:**

- **3 folhas a mais.** O programa do estudo não viu a 415/2022 e a 416/2022, da 1ª Câmara, nem a 28/2020, também da 1ª: a
  folha seguinte a esta, retirada de pauta, tem os rótulos do cabeçalho todos numa célula do Word, e as duas viravam uma.
- **O `kit::docx` recusa mesmo a numeração `none`** (§6): o coletor a neutraliza antes de ler, com o `zip` como dependência
  nova do crate.
- **O resultado difere do que o estudo leu em 6 folhas:** em 3 o coletor está certo ("PALCIAL PROCEDENTE", "julgou nulo
  para PARCIAL PROCEDENTE"), e em 3 não traduz, porque a decisão e a ementa divergem. As 6 que o programa do estudo deixou
  sem resultado agora o têm.
- **O valor também está em "VALOR DA AUTUAÇÃO ORIGINAL"** e "VALOR DO CRÉDITO TRIBUTÁRIO", em 13 folhas (§5.1 só cita
  "CRÉDITO TRIBUTÁRIO ORIGINAL").
- **O voto vencido fica** (D-TATERO-8): em 21 folhas a frase dele vem junto de "Participaram do julgamento", e só ela é
  guardada, com o nome do julgador.
- **As súmulas de 2021 em diante não têm local e data** antes da assinatura: o texto acaba na linha que fecha as aspas.
- **Os PDFs da Câmara Plena de 2023 não são pedidos** (D-TATERO-3): são 32, e os vistos são imagem.
- **O número do parecer** (D-ROCON-4) é conferido nos que o trazem no cabeçalho, e todos batem.
- **O texto de um parecer é pedido de novo enquanto ele não está na árvore** (D-ROCON-2). Só o 348/2020 pode ter só a
  ementa: o texto vazio de outro é erro, e o parecer fica para a rodada seguinte.

**A revisão (25 e 26/12/2026)** refez a coleta numa pasta limpa, sem rede, e comparou os 4.149 acórdãos e os 19 pareceres
com os originais. Corrigiu:

- **Os nomes** (D-TATERO-12). Nos 3.252 acórdãos em que o cabeçalho nomeava a parte, ele diz agora o papel. "[NOME OMITIDO]"
  está em 79 documentos (281 vezes), e "[PLACA OMITIDA]", em 6 (13 vezes). Os ~180 nomes das linhas das partes sem palavra
  de empresa, de 352 acórdãos, foram procurados em todos os documentos: resta 1 pessoa, num só, com o primeiro e o último
  nome. Quinze inteiros teores lidos do começo ao fim mostraram o primeiro nome solto ("o sujeito passivo (Sr. Fulano)"),
  corrigido nos 3 em que aparece, e o vendedor de um, que o texto não apresenta; por busca, o comprador de outro. São 3
  nomes que passaram, em 3 documentos. Ficam também um telefone, o endereço de 4 estabelecimentos, uma inscrição estadual e
  o número da OAB em 1. Nenhum nome de parte nos títulos, nos arquivos nem nos links.
- **A data da sessão** em 18 folhas, que diziam não a ter (§5.1); 13 delas ganharam com isso o link do PDF do caso.
- **O tipo do recurso** em 36: a linha "RECURSO" diz um, e a decisão e a ementa, as duas, outro. Vale o delas.
- **A votação** em 40: a decisão e a ementa divergem ("à unanimidade", "por desempate"), e o resumo não a diz mais.
- **O resultado:** nenhum errado nos 3.253. Frases que ainda não apareceram, mas são comuns ("nulidade da decisão de
  Primeira Instância", "improcedente a impugnação", "o acórdão que manteve…"), seriam lidas ao contrário: agora o resumo não
  traduz.

**Testes:** 54 novos, com 2 fixtures reduzidas de documentos reais, de nomes e números fictícios. **82 defeitos
reintroduzidos de propósito,** um de cada vez (45 na implementação e 37 na revisão): 75 pegos de saída e 7 só depois de o
teste melhorar. Um dos testes achou um defeito verdadeiro: a conferência do número do parecer nunca casava, porque o `º`
conta como letra para o `\W`.

**A 1ª coleta (26/12/2026)** gravou 4.138 documentos na `acordaos` e 19 na `consultas`:

| Acórdãos do TATE | |
| --- | ---: |
| Com a folha (2019: 4; 2020: 579; 2021: 944; 2022: 950; 2023: 647; 2024: 378; 2025: 327; 2026: 177) | 4.006 |
| PDF escaneado, só com a ementa da lista | 115 |
| Súmulas e enunciados | 17 |
| **Documentos** | **4.138** |

- **O resultado:** cobrança mantida em 1.586, cancelada em 1.223, mantida em parte em 950 e auto anulado em 239. Em 8 o
  resumo não o diz (em 7 a decisão e a ementa divergem). Um segundo leitor comparou os 4.006 com a decisão, e os 307 de
  redação rara foram lidos: nenhum errado.
- **Os nomes:** "[NOME OMITIDO]" 1.150 vezes em 252 documentos, e "[PLACA OMITIDA]" 35 vezes em 13. Os 289 textos trocados
  foram lidos. O kit toma por pessoa algumas empresas sem palavra que ele conheça ("… FOODS", "… CAFÉ E CEREAIS",
  "PANIFICADORA …") e um julgador. Restam nomes de pessoa em cerca de 20 documentos, sem nada antes que os apresente.
- **O que a conferência corrigiu,** em 41 documentos: a linha "RESPONSÁVEIS :" do cabeçalho; o nome depois de
  "responsabilização de", "empresário", "gerente", "SR" e "CPF (...) de"; "Sr. Fiscal" e "Sr. Auditor", que não são nomes; o
  CPF e o CNPJ partidos no fim da linha; o e-mail e o telefone; o marcador de lista do PDF; "DE OF. E VOL.", que são dois
  recursos; e a votação "unânime" com um voto vencido.
- **Ficaram de fora 4 casos de 2024 em diante:** o de abril de 2026 sem PDF; um de novembro de 2024 cujo PDF só traz o voto;
  e dois (PAT 20222906300669 e 20232700200050) com a folha completa e o número por preencher ("Nº XXXX/2023"). Estes dois
  podem entrar com o processo no título, como os escaneados: falta decidir.
- **Três folhas de abril de 2023** (a 101, a 102 e a 103/2023, da 1ª Câmara) têm o link do PDF quebrado (404) e entram com o
  link do arquivo anual. O 404 não fica no cache: uma árvore refeita com `--usecache` perde as três, e só a rodada com rede
  as traz de volta. Na de 26/12 elas foram copiadas da árvore anterior.
- **Testes:** 55 nas duas coleções; mais 18 defeitos reintroduzidos de propósito, todos pegos.
