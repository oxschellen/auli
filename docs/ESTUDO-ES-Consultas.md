# ESTUDO — Pareceres da Gerência Tributária do Espírito Santo (coleção `consultas` da entidade `es`)

**Data:** 2026-12-25; revisão independente em 26/12/2026 (§10). **Estado:** a decisão sobre os nomes (D-ESCON-7) foi
**aprovada pelo mantenedor em 25/12/2026**; as outras do §1 estão **propostas, ainda não aprovadas**: o mantenedor pediu
para seguir sem perguntas, e a implementação (§10) as adota até ele revisar. As que a implementação ou a revisão corrigiram
dizem "revista".
**Órgão:** a GETRI (Gerência Tributária) da Secretaria de Estado da Fazenda do Espírito Santo responde às consultas dos
contribuintes com um parecer numerado por ano ("PARECER Nº 853/2026"). Quem redige é a subgerência de julgamento de
processos e orientação tributária (SUJUP); quem aprova é o Gerente Tributário. Faz no Espírito Santo o papel da GEOT em
Goiás.
**Hoje a `es` tem** `servicos`, `faqs` e `acordaos`, sem consultas.

**Como foi feito:** 415 requisições em 24 e 25/12/2026 ao `s1-internet.sefaz.es.gov.br`, com um nome de cliente genérico
(`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas, e 1 aperto de mão TLS para ver a cadeia. Foram a página
de entrada, o `robots.txt`, 20 páginas da lista (500 linhas, até 2017), 384 pedidos de PDF na passada principal e 9 testes
de endereço. A lista de 2020 em diante foi lida inteira, e **os 380 PDFs foram baixados e lidos por script**; de uns 20
foram lidos trechos, para entender as variantes. O AuliBot não foi testado neste caminho, mas o coletor das FAQs
da `es` já o usa neste mesmo servidor. Nada foi gravado em `data/`.

> **TL;DR: fonte aberta e simples, com 380 pareceres de 2020 a 2026, todos em PDF com texto. O parecer é inteiro.
> Implementado (§10), com 376.**
>
> - **Corrige o estudo dos acórdãos (23/12),** que dizia que as consultas do ES não eram públicas: o sistema antigo não
>   existe no DNS público, mas o site de serviços da SEFAZ publica a mesma base ("Pareceres Tributários" no menu).
> - **Uma lista paginada** (25 por página, do mais novo para o mais antigo) traz número, ementa e o link do PDF. São 16
>   pedidos para chegar a 2020. Sem login, sem desafio, cadeia TLS completa.
> - **4 dos 380 ficam de fora:** um PDF trocado (o do 21/2020 é o 21/2021), uma consulta indeferida sem resposta, um
>   parecer sobre a herança de uma família, com nomes e CPF, e um PDF que o site não entrega pelo próprio link.
> - **A ementa da lista vem cortada em 1.024 caracteres** em ~60 casos. A boa é a do PDF.
> - **Até 2023, 92 pareceres trazem o nome de quem consultou no cabeçalho,** muitos com CNPJ e endereço. Depois disso,
>   nenhum. Esses dados não são gravados (D-ESCON-7).
> - **Há dois tipos com efeito diferente:** o consultivo vincula o consulente; o informativo não produz esse efeito
>   (D-ESCON-6).
> - **1ª coleta: ~398 requisições, ~154 MB, ~10 min.**

## 1. Decisões

| ID | Decisão | Base |
| --- | --- | --- |
| **D-ESCON-1** | **Os pareceres da GETRI de 2020 em diante entram na coleção `consultas` da `es`, num PR só** (scraper, registry, prompt, aba e MCP), como em GO. São 376 dos 380 publicados: ficam de fora os quatro da D-ESCON-4. Os de antes de 2020 também ficam de fora, pelo corte do SP e do RS. | precedente |
| **D-ESCON-2** | **Fonte:** `POST …/site-internet/informacoes/tributacao/pareceres/procurar`, com `{"ementa":"","rotaPaginacao":null}` na 1ª página e, nas seguintes, o endereço de paginação que a própria página traz (termina em `?offset=25`, `50`, …). Para quando a página só tem pareceres de antes de 2020 (16 pedidos hoje). Depois, um `GET` por PDF no link da linha. AuliBot e 1 s entre as requisições. A lista vai sempre à rede, inteira; o texto do PDF fica em `cache/consultas/`, e a rodada de atualização só baixa os que ainda não têm `.md`. O texto que deixou o parecer de fora (D-ESCON-4) é baixado de novo em toda rodada, porque o site pode corrigir o arquivo sem mudar o endereço (revista na revisão: ficava no cache para sempre). | medição |
| **D-ESCON-3** | **Identidade = (número, ano) do texto do parecer**, conferida com a lista. Bate em 377 dos 380; só o 38/2022 não traz o número no alto do texto e vale pela lista (revista na implementação: o 440 e o 604/2022, "PARECER DE ORIENTAÇÃO INTERNA", e o 1099/2024, "Nº 1.099/2024", trazem). Os 2 que divergem têm regras diferentes: o "1339/2022" da lista é o **79/2022** (o número está no título e na aprovação; o 79/2022 não está na lista; e os vizinhos 81 e 90/2022 foram assinados na mesma semana de dezembro), e grava-se com o número do texto, como na D-GOCON-3; o "21/2020" é o caso da D-ESCON-4. O coletor pula também o arquivo cujo link já está num `.md`, para não reler o 1339 a cada rodada. | medição e precedente |
| **D-ESCON-4** | **Ficam de fora, com aviso em toda rodada:** (a) o **21/2020**, porque o PDF é outra versão do 21/2021, com a mesma data, e a ementa da lista (doação entre cônjuges) é de um parecer que o site não entrega; (b) o **459/2022**, porque a consulta foi indeferida por falta de legitimidade, sem resposta; (c) o **837/2026**, porque o link do site dá 404 (§4.3); (d) o **24/2020** (acrescentado na implementação), porque é o caso particular de uma família: a herança de um imóvel, com o nome de cinco pessoas ou mais, CPF, endereço, valores e guias pagas, e o próprio parecer diz que não produz efeitos. As regras são gerais: número do texto que já existe em outro arquivo da lista; ementa que diz "INDEFIRO a presente consulta"; PDF que não vem; texto do parecer que traz um CPF; e linha da lista sem o link ou com o número fora do formato (nenhuma hoje; na revisão, deixou de parar a coleta das outras). | a decidir |
| **D-ESCON-5** | **Título `Parecer GETRI nº 853/2026`**, sem zeros à esquerda e sem o tipo, que 14 não trazem. O `indice.rs` já lê (2026, 853), porque a forma é a do `Parecer GEOT nº 124/2023`; só ganha o caso de teste. | precedente |
| **D-ESCON-6** | **`trilha` = `Parecer Consultivo` ou `Parecer Informativo`** (274 e 88 dos 376), vazia nos 14 sem o tipo. O tipo vem de `TIPO:`, de `ASSUNTO:` ou do título, conforme a época. Importa ao leitor: o consultivo produz os efeitos dos arts. 848 e 849 do RICMS/ES para quem consultou; o informativo, não (§5.3). A alternativa é deixar a trilha vazia e só falar disso no prompt. | a decidir |
| **D-ESCON-7** | **Os dados de quem consultou não são gravados, nem o nome de nenhuma pessoa** (**aprovada pelo mantenedor em 25/12/2026**: a regra do DF, D-TARFDF-9, para as pessoas; a das empresas é a que já estava aqui). Saem do cabeçalho as linhas `CONSULENTE`, `REQUERENTE`, `INTERESSADO`, `CNPJ`, `INSCRIÇÃO ESTADUAL`, `ENDEREÇO` e `PROCESSO`. No texto, o nome da empresa que consultou (tirado do cabeçalho), o CNPJ, a inscrição estadual e o e-mail viram "(...)", a marca que os pareceres novos já usam. O nome de pessoa, seja o de quem consultou ou o de quem o parecer apresenta ("o sócio Fulano de Tal"), vira "[NOME OMITIDO]"; a placa, "[PLACA OMITIDA]"; e o CPF que restar, "[CPF omitido]", pelo `kit::pessoais`. Ficam o nome do órgão público e o da associação que consultou, porque são também os de quem decide ou é citado na lei; o de outra empresa no meio do texto; e os autores e as autoridades citados. Nenhum título, arquivo ou link traz nome de pessoa (os PDFs novos trazem só as iniciais do auditor). | mantenedor |
| **D-ESCON-8** | **Texto gravado:** `ementa` = a do PDF, do rótulo "EMENTA:" até o "RELATÓRIO" (370 de 380); nos outros 10, a da lista, sem o prefixo "EMENTA:". `## resumo` = sinopse do LLM, como nas outras consultas. `## corpo` = as linhas "Assunto:" (quando não é só o tipo) e "Dispositivos interpretados:", e o texto do "RELATÓRIO" até o local e a data do parecer, inclusive. A data é a última antes da primeira assinatura, e não a última do texto, que em 36 é a do despacho de aprovação (revista na implementação). Ficam de fora o cabeçalho e o rodapé de página (§5.4) e tudo depois da data: nomes, cargos, assinaturas e a página do e-Docs. As notas de rodapé da última página, que ficam embaixo das assinaturas, também (§8). | medição |
| **D-ESCON-9** | **O despacho de aprovação sai, menos quando cancela outro parecer ou faz uma ressalva.** Em 19 pareceres o despacho cancela ou revoga outros pelo número, e em 9 só ele diz isso (revista na implementação: eram 11 e 2). A frase entra no fim do corpo, nos 19: "Despacho de aprovação: cancelo o Parecer Consultivo nº 309/2024." O **196/2022** foi aprovado "com ressalva": o despacho troca a resposta à pergunta 2, e o texto dele entra no fim do corpo do mesmo jeito (revista na revisão: sem ele, o corpo trazia só a resposta que não vale). Vale para a aprovação parcial e para a recusa, que a amostra não tem. | medição |
| **D-ESCON-10** | **O parecer que some da lista é avisado.** O ES tira do ar o parecer cancelado: dos 19 cancelados ou revogados pelos despachos de 2020 em diante, nenhum está na lista. Cada rodada compara os `.md` com a lista e escreve os que sumiram; apagar é decisão do mantenedor, pelo `auli remover`. | medição |
| **D-ESCON-11** | **`link` = o endereço do PDF que respondeu 200**, com os espaços codificados: `https://s1-internet.sefaz.es.gov.br/site-internet/informacoes/tributacao/pareceres/download/Parecer_853_2026_Parecer%20853-2026%20ACP.pdf`. Abre o PDF no navegador. Não há página HTML por parecer. | medição |
| **D-ESCON-12** | **Registry:** `prompt_consultas = "prompts/es-consultas.txt"`, `rotulo_consulta = "Parecer"` e `consultas` em `collections`. O prompt diz que o parecer é da GETRI, que se baseia na Lei nº 7.000/2001 e no RICMS/ES da época, a diferença entre os dois tipos, que só parte dos pareceres é publicada, e como citar (`Parecer GETRI nº 853/2026`, com o link). | precedente |

## 2. Fontes avaliadas

| Fonte | Situação | Observação |
| --- | --- | --- |
| **"Pareceres Tributários"** (`s1-internet.sefaz.es.gov.br/site-internet/informacoes/tributacao/pareceres`) | **usada** | Busca por palavra da ementa, lista paginada e PDF. O menu do `sefaz.es.gov.br` aponta para ela. |
| Sistema interno (`apex.sefaz.es.gov.br`) | não acessível | Não existe no DNS público. A página acima faz o pedido a ele e devolve a resposta; é por isso que o endereço de paginação cita esse nome. |
| Página antiga (`internet.sefaz.es.gov.br/informacoes/tributacao/pareceres.php`) | não usada | Citada no rodapé de muitos PDFs. O estudo dos acórdãos já tinha visto uma página vizinha sem resposta. |
| Informativos da GETRI (`sefaz.es.gov.br/informativos-da-gerencia-tributaria`) | fora | PDFs mensais que comentam alguns pareceres. Com a fonte acima, perdem o interesse. |
| Pareceres normativos (`www3.sefaz.es.gov.br/legislacao`) | fora | Atos normativos, não consultas. |

## 3. Acesso

- **Sem login nem desafio.** O `robots.txt` dá 404 (página de erro do IIS); vale a D-FROTA-ROBOTS.
- **IIS 10 com ASP.NET, em HTTP/2.** Nenhum pedido foi recusado por excesso.
- **TLS 1.2 com ECDHE-RSA-AES256-GCM e a cadeia completa:** a folha `*.sefaz.es.gov.br` e a Sectigo Public Server
  Authentication CA OV R36. Não precisa de âncora embutida nem de `native-tls`. É o servidor das FAQs da `es`
  (`ureq` com rustls e AuliBot).
- **A página da lista tem ~59 KB e veio em 0,36 s em média:** um trecho de HTML com uma tabela de três colunas (número,
  ementa e link), 25 linhas por página. **Não há coluna de data:** a data sai do PDF.
- **Cada PDF tem ~328 KB (mediana; o maior, 1,3 MB) e veio em 0,46 s em média.** O servidor só aceita `GET` (o `HEAD` dá
  405) e não manda `ETag` nem `Last-Modified` na lista.
- **O arquivo que falta responde 404 com um texto curto** ("Não foi possível obter o arquivo."). O coletor confere o
  começo `%PDF` antes de guardar.
- **Custo:** a 1ª coleta são 16 pedidos de lista e 382 de PDF (os dois links com o ponto repetido são tentados duas vezes), ~154 MB e ~10 min com 1 s entre eles. Depois, os 16 da
  lista (~22 s), os 5 dos que ficaram de fora e os PDFs novos, que foram 63 em 2026.

## 4. O acervo

### 4.1 A contagem

A lista vem ordenada por ano e número, do maior para o menor, sem número repetido. De 2020 em diante, todas as linhas
têm ementa e link.

| Ano | Na lista | Entram | Maior número |
| --- | ---: | ---: | ---: |
| 2020 | 28 | 26 | 184 |
| 2021 | 28 | 28 | 103 |
| 2022 | 80 | 79 | 1303 |
| 2023 | 66 | 66 | 682 |
| 2024 | 62 | 62 | 1099 |
| 2025 | 53 | 53 | 942 |
| 2026 (até 25/12) | 63 | 62 | 853 |
| **Total** | **380** | **376** | |

- **O maior número de 2022 é o 1303**, sem contar o "1339" da D-ESCON-3, que é o 79.
- **Só parte da numeração é publicada:** em 2026, 63 de 853. Não dá para saber se os outros números são pareceres não
  publicados ou outros documentos que usam a mesma sequência. O prompt diz que a falta de um parecer não quer dizer que a
  GETRI não respondeu.
- **O mais novo é o 853/2026, de 18/12/2026**: uma semana entre a data e este estudo.
- **De 2019 para trás** a lista segue (57 em 2019, 40 em 2018), fora do corte.

### 4.2 Os assuntos

É quase tudo ICMS: 354 das 380 ementas começam por ele. São 6 de ITCMD, 1 de Simples Nacional e 19 que não dizem o
tributo no começo (vários são de ICMS: energia elétrica, ativo imobilizado, obrigações acessórias). A lista não tem
campo de assunto; o próprio parecer traz o tema em "ASSUNTO:" (265 de 380) e, a partir de 2023, os artigos em
"DISPOSITIVOS INTERPRETADOS:".

### 4.3 Os links

- **264 arquivos antigos** seguem um nome regular (`ParecerLegado_2022_0421.pdf`), de 2020 a 2024.
- **116 novos, de 2025 em diante,** trazem o nome que o auditor deu (`Parecer_853_2026_Parecer 853-2026 ACP.pdf`), com
  16 formas de nome. Por isso o link sai sempre da lista, nunca montado a partir do número.
- **Dois links da lista dão 404, os dois com o ponto repetido antes de "pdf":**
  - O 706/2026 (`… JANS..pdf`) baixa com um ponto só. O coletor tenta essa forma quando o ponto vem repetido.
  - O 837/2026 (`… ACP ret..pdf`) não baixa com um ponto só. Baixa sem o "ret", com a mesma ementa, mas "ret" parece ser
    de "retificado", e o arquivo que vem pode ser a versão anterior. Fica de fora até o site corrigir (D-ESCON-4).

## 5. O documento

### 5.1 A estrutura

Contagem sobre os 380 PDFs. Todos têm texto (nenhum é imagem), com 8 páginas na mediana, de 2 a 34.

1. **O cabeçalho da página,** repetido em todas: Governo do Estado, Secretaria, Gerência e, conforme a época,
   Subgerência.
2. **O número:** "PARECER Nº 853/2026", "PARECER CONSULTIVO Nº 093/2022", com ou sem zeros (376 de 380).
3. **"TIPO:"** (221) e **"ASSUNTO:"** (375). O assunto é o tema em 265; nos outros é só o tipo ("PARECER
   CONSULTIVO"), quase sempre nos mais antigos.
4. **Os dados de quem consultou** (92, só até 2023; §5.5).
5. **"DISPOSITIVOS INTERPRETADOS:"** (221 trazem a linha).
6. **"EMENTA:"** (375). Os 5 sem o rótulo são de 2026 e trazem a ementa logo depois dos dispositivos.
7. **"1. RELATÓRIO"** (375). Os 5 sem ele são os que cancelam um parecer antigo (329/2022, 330/2022, 447/2022, 307/2023 e
   455/2023) e vão da ementa ao texto corrido.
8. **"PRELIMINAR"** (96, os mais novos) e **"APRECIAÇÃO"**, "FUNDAMENTAÇÃO", "ANÁLISE" ou "MÉRITO" (356).
9. **"CONCLUSÃO"** (206) e **"RESPOSTAS"** (357), que repete as perguntas e responde uma a uma. É aqui que a resposta
   está escrita por extenso; o coletor não precisa traduzir resultado nenhum.
10. **"É o parecer."** (292) e **o local e a data** (379 de 380): "Vitória/ES, 05 de julho de 2022." ou "Vitória,
    06/03/2020.". No único sem data reconhecida (199/2024), o corpo termina no "É o parecer.".
11. **As assinaturas e a aprovação** ("Aprovo o Parecer Consultivo nº 421/2022. Comunique a consulente."). Em 118 a
    aprovação diz que "ficam revogados os pareceres com orientação divergente", sem dizer quais.

O ano da data difere do ano do número em 5: o 21/2020 (o PDF trocado), o 99/2021 (assinado em janeiro de 2022) e três
com erro de digitação na data (81/2022, 159/2024 e 226/2025). Vale o ano do número.

### 5.2 O tamanho e a ementa

- **Corpo:** 13.263 caracteres na mediana, de 2.401 a 80.401; 90% ficam abaixo de ~28 mil. Por ano, a mediana vai de
  10.762 (2020) a 16.193 (2025). O volume vem da legislação e da jurisprudência transcritas.
- **Ementa do PDF:** 745 caracteres na mediana, de 69 a 3.650.
- **Ementa da lista:** 51 têm exatamente 1.024 caracteres e 9 têm 1.023, cortadas no meio da frase. Em 69 a do PDF é
  maior. Nas demais, os dois textos são o mesmo: em 338 das 370 comparadas a semelhança é de 95% ou mais.

### 5.3 Consultivo e informativo

A diferença está escrita nos pareceres: "este parecer deve ser emitido em caráter informativo, não produzindo os efeitos do
artigo 848". O consultivo diz o contrário e dá dez dias para o consulente adotar o entendimento (art. 849 do RICMS/ES). O
informativo aparece quando a consulta não cumpre algum requisito, como já haver parecer sobre a matéria; a resposta vem
do mesmo jeito. Dos marcados como informativos no cabeçalho, 9 em cada 10 dizem que não produzem os efeitos.

**O cabeçalho e o texto se contradizem em 4:** o 264 e o 806/2026 são consultivos no cabeçalho e na aprovação, mas o texto
diz que o parecer é informativo; o 42/2022 e o 85/2021 são o contrário. A `trilha` segue o cabeçalho. O chat recebe o
número, a ementa e o corpo, e não a `trilha`: em 4 dos 88 informativos (os dois últimos, o 57/2020 e o 8/2022, que só o diz
no despacho) nada no corpo lhe diz o tipo.

### 5.4 A leitura do PDF

- **`pdftotext -layout` leu os 380**, sem letras espaçadas nem caracteres trocados.
- **O que sai em cada página:** as linhas do órgão, "Página N de N", o endereço da Secretaria, a linha
  `https://internet.sefaz.es.gov.br/informacoes/tributacao/pareceres.php` (mais de 1.500 vezes) e, em 25 pareceres, um
  rodapé de três linhas com "CNPJ:", "Parecer nº" e "Processo nº". **Esse CNPJ é o mesmo nos 25, o da própria
  Secretaria**, e o rodapé cai no meio das frases: precisa sair antes da troca da D-ESCON-7.
- **O cabeçalho às vezes quebra uma palavra** ("ORIENTA ÇÃ O"). A comparação é feita sem espaços, acentos e pontuação.
- **A quebra de linha do PDF não é fim de parágrafo.** O parágrafo novo é a linha recuada depois de linha em branco; o
  coletor junta as demais, como nos outros coletores que leem PDF.

### 5.5 Dados pessoais

- **92 pareceres trazem o nome de quem consultou no cabeçalho:** 23 de 2020, 25 de 2021, 39 de 2022 e 5 de 2023. O último
  é o 218/2023. São quase todos empresas e órgãos públicos; 4 são pessoas físicas.
- **No mesmo cabeçalho:** CNPJ em 72, endereço em 44, número do processo em 61 e inscrição estadual em 9.
- **CPF em 4 pareceres,** todos anteriores a 2023 (um deles sem pontuação, na razão social de um microempreendedor).
- **No corpo,** o nome do cabeçalho reaparece em até 19 (a conta é por palavra e inclui algumas coincidências), e há CNPJ
  de empresa em 4, todos até 2022 (um 5º número com o mesmo desenho é de um processo). E-mail em 2.
- **De 2023 em diante o Estado escreve só "a consulente"**, com a atividade da empresa. A D-ESCON-7 estende isso aos
  antigos.
- **Dado de saúde:** a busca por termos de saúde achou só 2 pareceres, e nenhum fala de quem consultou (a atividade de
  uma entidade e uma súmula sobre "fundamentação deficiente").
- **Os auditores e o gerente** aparecem nas assinaturas, que saem com elas (D-ESCON-8).

## 6. Encaixe no Auli

- **Coleção `consultas`, sem `Kind` novo:** a mesma dos outros estados. O `buscar_consultas` do MCP passa a aceitar a
  `es`, e a aba Consultas aparece para o Espírito Santo.
- **Registry e prompt:** os da D-ESCON-12. O `entities.ts` é regerado pelo `gen-frontend-entities.mjs`.
- **Índice da aba:** a leitura do título foi conferida no código do `indice.rs`; falta só o teste com
  `Parecer GETRI nº 853/2026` → (2026, 853).
- **Kit:** nada novo. O `kit::http::post_json` faz a lista, e o `kit::pdf` já é usado por outros coletores.
- **Sinopse:** `auli-collections es sinopse`, depois `build-packs.sh es consultas`.
- **Manuais:** o Espírito Santo entra na tabela de consultas do `manuais/README.md`.

## 7. Plano

1. **PR único** (D-ESCON-1): `consultas.rs` no `auli-scraper-es`, com o subcomando `consultas`, fora do `all`. O coletor
   lê a lista, confere a identidade (D-ESCON-3), baixa os PDFs que faltam, tira os rodapés, recorta a ementa e o corpo
   (D-ESCON-8), tira os dados de quem consultou (D-ESCON-7) e avisa os que sumiram (D-ESCON-10). Testes com pareceres
   reais curtos, com os nomes trocados por inventados, e mutação. Mais o registry, o prompt, a aba, o MCP e a
   documentação.
2. **1ª coleta numa pasta de teste**, com o AuliBot (~10 min). Conferir contra os números do §10: 376 documentos, 4
   de fora com o motivo.
3. **Depois do merge:** coleta em `data/es`, `auli-collections es sinopse`, `scripts/build-packs.sh es consultas`,
   restart e deploy pelo mantenedor, e os manuais.

## 8. Riscos e pendências

- **As decisões 4 e 6 pedem o olhar do mantenedor** (na 4, o 24/2020: a alternativa é gravá-lo com os nomes
  trocados, mas o endereço e as guias continuariam no texto).
- **As notas de rodapé da última página se perdem** quando o PDF as põe embaixo das assinaturas: são 6 pareceres, com um
  link ou a transcrição de um artigo (375 e 418/2022, 296 e 307/2023, 519/2024 e 416/2025).
- **A ordem da lista é parte da regra de parada.** O número é único e a lista veio em ordem decrescente nas 500 linhas da
  medição, o que deixa a paginação estável. Se a ordem mudar, a rodada para sem gravar.
- **O nome de quem consultou pode escapar no corpo** quando está abreviado de outro jeito (a marca de uma empresa
  conhecida no 56/2020). O endereço de uma empresa ficou no texto do 243/2022. São no máximo 90 pareceres; a coleta lista os que tiveram o nome trocado, para conferência.
- **Um parecer pode estar superado sem aviso.** A revogação genérica dos "pareceres com orientação divergente" (118) não
  diz quais caíram. O prompt manda preferir o mais recente e citar a data.
- **O parecer corrigido com o mesmo nome não é visto,** porque o `.md` gravado não é regravado (regra da frota) e a lista
  não tem data.
- **O endereço de paginação passa pelo sistema interno.** Se a SEFAZ mudar esse nome, o coletor continua, porque copia o
  endereço que a página traz.
- **O nome do arquivo novo é livre.** Outros links quebrados como os dois da §4.3 podem aparecer; ficam de fora com aviso.

## 9. Achados laterais (fora do escopo)

- **O estudo dos acórdãos do ES** (`ESTUDO-ES-Acordaos.md`, TL;DR e §2) ainda diz que as consultas formais não são
  públicas. Vale uma linha apontando para este estudo.
- **Os pareceres de 2016 a 2019** estão na mesma lista, em PDF, se o corte de 2020 um dia mudar.
- **O menu do mesmo site** (`/site-internet/informacoes/tributacao/`) pode ter outras páginas com a mesma tecnologia; não
  foi percorrido.

## 10. Implementação (25/12/2026), revisão e 1ª coleta (26/12/2026)

**O que foi feito**, na árvore `novos-acordaos-consultas`, sem commit: `auli-scraper-es/src/consultas.rs`, o subcomando
`consultas` (fora do `all`) e o prompt `config/prompts/es-consultas.txt`. O registry, o MCP, o teste do `indice.rs` e a
documentação estão descritos nas notas de integração e ainda não foram aplicados. Nenhuma dependência nova.

**Validação sem rede.** O coletor rodou com `--usecache` sobre as 20 páginas da lista e os 379 PDFs salvos na medição (o
837/2026 fica de fora, porque o PDF salvo veio de um nome alterado à mão):

| Resultado | Quantos |
| --- | ---: |
| Pareceres de 2020 em diante na lista | 380 |
| Documentos gravados | 376 |
| De fora: 21/2020, 24/2020, 459/2022 e 837/2026 | 4 |
| Sem ementa | 0 |
| Que acabam na data do parecer | 376 |
| `Parecer Consultivo` / `Parecer Informativo` / sem tipo | 274 / 88 / 14 |
| Com "Assunto:" / com "Dispositivos interpretados:" | 261 / 219 |
| Com a frase do despacho que cancela outro parecer | 19 |

- **O corpo** tem 13.171 caracteres na mediana e 27.881 no percentil 90; o menor tem ~2.700, o maior ~78.600.
- **O que falta em relação ao PDF,** do relatório até a data, é só a moldura das páginas, os carimbos do e-Docs, as
  assinaturas dos 6 pareceres datados depois delas e os dados trocados. Dois scripts independentes compararam linha a linha;
  o da revisão achou 17 linhas que o primeiro não viu (abaixo).
- **Nada sobrou:** nenhum cabeçalho, rodapé, assinatura, CNPJ, CPF ou e-mail. Do nome no cabeçalho (90 pareceres), só
  aparecem no texto o de órgãos públicos, de uma federação e de uma empresa pública.
- **O texto está na ordem do original:** outro script procurou cada trecho dos 376 no texto do PDF. 99% estão lá
  literalmente; no resto, as diferenças conferidas são a moldura da página que caía no meio da frase.
- **Trechos de quinze documentos foram lidos,** entre eles os casos raros (sem relatório, sem o rótulo da ementa, sem
  número, com a data depois da assinatura).
- **A segunda rodada não gravou nada** (0 novos, 376 já existentes, os arquivos idênticos).

**O que mudou em relação ao estudo:**

1. **O fim do parecer.** O estudo usava a última data do texto. Em 36 pareceres ela é a do despacho de aprovação, e o corpo
   levaria o nome do auditor e as assinaturas. Vale a última data antes da primeira marca "(assinado digitalmente)".
2. **O 24/2020 fica de fora** (D-ESCON-4), e o total passa de 377 para 376.
3. **O nome da empresa vira "(...)"**, não "a consulente" (2 pareceres), e o de pessoa, "[NOME OMITIDO]" (1), pela D-ESCON-7.
4. **Os cancelamentos no despacho são 19**, não 2 (D-ESCON-9).
5. **O tipo do 307/2023** fica vazio: o "consultivo" que o estudo contava é o do parecer que ele cancela.
6. **O carimbo do e-Docs** (46 pareceres), que o estudo não citava, sai do meio das páginas.
7. **As sílabas separadas no fim da linha** ("merca-" / "doria"), em pareceres de 2020 e 2021, voltam a ser uma palavra
   quando ela aparece inteira noutro ponto do texto.
8. **A lista cortada para a rodada:** se ela acaba antes de chegar a um parecer de 2019, nada é gravado.

**A revisão independente** rodou o coletor de novo sobre os mesmos arquivos (376 documentos, idênticos) e corrigiu:

1. **A resposta trocada pelo despacho** do 196/2022 não estava no documento (D-ESCON-9).
2. **17 linhas do texto saíam como se fossem moldura,** por estarem no alto ou no pé de uma página: 14 só de números (o "R$
   19.559,67?" do 1013/2024, o "17% = 70.006,00" do 407/2025, uma linha de NCMs do 101/2022) e 3 títulos de pareceres
   transcritos ("Parecer Consultivo n.º 421/2022", no 18/2023). A linha só de números agora só sai se for o número da
   página, e a do número de um parecer, se outra página a repetir.
3. **As sílabas separadas em maiúsculas** ("SUBS-TITUIÇÃO"), em 5 pareceres, a maior parte na ementa.
4. **O texto de um arquivo errado ficava no cache para sempre** (D-ESCON-2).
5. **Uma linha ilegível da lista, ou 5 links quebrados seguidos, paravam a coleta** de todos os outros.
6. **A lista fora de ordem** passava sem aviso, e a regra de parada depende dela.
7. **O segundo arquivo com o mesmo número,** na mesma rodada, sumia sem aviso.

Com isso, mudaram 24 dos 376 documentos, todos conferidos. **Os nomes:** 4 pareceres têm uma pessoa física como quem
consultou; 2 deles estão fora, e nos outros 2 o nome saiu do único lugar em que aparecia (94/2022). O nome de nenhuma das 4
está em algum dos 376 documentos. Um script listou todos os nomes próprios dos 376: os que ficaram são de autores,
autoridades, relatores e lugares. E 15 corpos foram lidos (8 inteiros, 7 em parte), sem achar outra pessoa. Também não há
CPF, e-mail, telefone, CNPJ, placa nem assinatura.

**Testes:** 29 no `consultas.rs`, com 4 textos curtos de nomes e números inventados; os 70 do crate passam, com o `clippy`
e o `rustfmt` limpos. A implementação repôs 29 defeitos, a revisão, outros 28, e a conferência da 1ª coleta, 2, um por vez:
todos foram pegos.

**A 1ª coleta (26/12/2026)** rodou contra o site com o AuliBot e levou 10 minutos: **380 na lista, 376 documentos e os mesmos 4 de
fora**. A conferência dos 376 contra o texto dos PDFs:

- **Número, ano e ementa** são os do próprio documento em todos; a única diferença com a lista é a do 79/2022.
- **Nenhum parecer cancelado está no acervo:** todos os números que os textos e os despachos cancelam ou revogam faltam na lista, e
  todos estão no `.md` de quem os cancelou.
- **Os 4 de fora:** o 459/2022 só diz que o contabilista não podia consultar em nome próprio, sem resposta; o 21/2020 traz o
  texto do 21/2021; o 24/2020 é o caso de uma pessoa, com o CPF dela; o 837/2026 dá 404. Nenhum deve entrar como está.
- **O marcador e o traço da fonte Symbol** vinham como um caractere sem desenho em 5 pareceres (112 e 124/2020, 14/2021, 24 e
  255/2022): viram "•" e "–". São os únicos documentos que mudaram.
- **Fica assim:** 77 palavras partidas no hífen ("conce-dido"), em 9 pareceres de 2020 e 2021, porque a palavra inteira não aparece no
  mesmo texto.
