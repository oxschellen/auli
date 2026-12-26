# ESTUDO — Acórdãos do Conselho Administrativo Tributário de Goiás (coleção `acordaos` da entidade `go`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026**; o mantenedor já aprovou a dos nomes
(D-CATGO-9), e as outras esperam a revisão dele, com a implementação já feita sobre elas. O coletor está escrito, revisado
e validado sem rede (§10); falta a 1ª coleta.
**Órgão:** o CAT (Conselho Administrativo Tributário), da Secretaria de Estado da Economia de Goiás, julga os autos de
infração do ICMS, do IPVA e do ITCD. A 1ª instância dá uma sentença; a 2ª dá os acórdãos, em quatro Câmaras e, acima
delas, no Conselho Superior (CONSUP). Faz em Goiás o papel do TARF no RS e no DF, do TAT em SC e no MS, do CCRF no PR,
do TIT em SP, do CCMG em MG, do TATE em PE, do CCMT em MT, do CERF no ES e do CONSEF na BA.
**Hoje a `go` tem** `servicos`, `faqs` e `consultas` (os pareceres da GEOT), sem acórdãos.

**Como foi feito:** cerca de 310 requisições em 24 e 25/12/2026, com um nome de cliente genérico (`estudo-probe/1.0`),
uma por vez e com 2 s entre elas, e 1 aperto de mão TLS. Foram 254 ao `www.sefaz.go.gov.br` (a busca, 124 páginas de
lista, 67 fichas de processo, 60 votos em Word e o `robots.txt`), ~48 ao `pat.sefaz.go.gov.br` (a lista das atas de
sessão e 12 atas) e 7 ao `goias.gov.br`. **O que foi lido inteiro:** a lista de 28 dos 84 meses de 2020 a 2026 (3 ou 4
meses por ano, e 2026 de janeiro a julho, onde a busca acaba), com 3.049 acórdãos, mais dezembro de 2019, com 153: são
as 3.202 ementas citadas abaixo. **O que foi amostra:** 64 fichas de processo (2 por mês medido e 8 escolhidas por serem
diferentes), que trazem 83 acórdãos de 2020 em diante, e o voto de 60 deles. Os totais por ano vêm do levantamento de
24/12, que leu o número da última linha da busca de cada ano. O AuliBot não foi testado neste endereço, porque o UA dele
leva um e-mail que a sessão do Claude não envia. Nada foi gravado em `data/`.

> **TL;DR: fonte aberta, com ~9.700 acórdãos julgados de 2020 a abril de 2026. A lista traz a ementa inteira; a decisão
> está na ficha do processo; o voto, num Word antigo à parte.**
>
> - **A lista sozinha não basta.** Ela dá número, ementa, data, autor do voto e processo, mas não a decisão, o tipo do
>   recurso, a câmara nem as partes. A ficha do processo dá tudo isso, em HTML, numa requisição (§5.1).
> - **A decisão diz o que aconteceu com a cobrança em 66 de 83** ("confirmar a sentença singular que considerou
>   procedente o auto de infração"), e em mais 6 o destino do pedido de restituição. "Provido" nunca precisa ser
>   traduzido sozinho (D-CATGO-6).
> - **A fonte quase parou:** as sessões a partir de 17/04/2026 foram para o PAT-e, o sistema eletrônico novo, que
>   publica só a ata. Depois de abril de 2026 a busca tem 4 acórdãos (§4.3).
> - **O voto fica para depois (D-CATGO-8, a decidir):** o texto do `.doc` se lê bem (58 de 58), mas seriam mais ~9.700
>   arquivos (~600 MB).
> - **1ª coleta: ~9.600 requisições, ~190 MB, ~6 h** com 2 s entre os pedidos, porque o servidor já respondeu 503 a
>   buscas de um ano inteiro.

## 1. Decisões (propostas)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CATGO-1** | **Os acórdãos do CAT julgados de 01/01/2020 em diante entram na coleção `acordaos` da `go`, num PR só** (scraper, registry, prompt, aba e MCP): os das quatro Câmaras e os do Conselho Superior, de todos os tipos de recurso. São ~9.700 (estimativa: 9.867 linhas menos 1,6% de repetidas). O corte é pela **data do julgamento**, o filtro da busca, e não pelo ano do número: os julgados no fim de 2019 que saíram com número de 2020 (135 só em dezembro) ficam de fora. As sentenças de 1ª instância ficam de fora. | medição, precedente |
| **D-CATGO-2** | **A lista:** `GET 000AppBehind.asp?zion.SystemAction=PautaProcesso.listarProcessos()` com `PautaProcesso.DataInicial`, `PautaProcesso.DataFinal`, `PautaProcesso.Fase=99` (só acórdãos) e `page=N`, **uma janela por mês**, 30 linhas por página. A última página é a que não tem o link `fPage(N+1)`; nunca se pede além dela, porque o site repete a última. **Toda a lista vai à rede em toda rodada** (~370 pedidos, ~15 min): um acórdão recebe o número até 3 anos depois do julgamento (§4.2), e aparece num mês antigo. | medição |
| **D-CATGO-3** | **A ficha:** `GET 000AppBehind.asp?zion.SystemAction=PautaProcesso.consultarProcesso()&PautaProcesso.NumeroProcesso=<processo>`, uma por processo que tenha acórdão ainda sem `.md`. A ficha traz todos os julgamentos do processo, e entram os blocos com "Nº do Acórdão" e data de 2020 em diante. Quando um número novo aparece num processo já lido, a ficha é pedida de novo. **2 s entre os pedidos** neste endereço, e a rodada retoma de onde parou pelo cache das fichas. | medição |
| **D-CATGO-4** | **Identidade = (número, ano) do "Nº do Acórdão"** (`00012/26` → 12 de 2026). O número é único: nos 3.202 lidos, as 53 linhas repetidas são cópias iguais do mesmo acórdão, do mesmo processo e da mesma data, e viram uma. Se o mesmo número vier de dois processos, a rodada avisa e não grava o segundo. | medição |
| **D-CATGO-5** | **Título `Acórdão CAT/GO nº 12/2026`**, sem zeros à esquerda e com o ano por extenso, como a D-TATMS-4. O índice da aba já lê essa forma: o teste do `indice.rs` cobre `Acórdão TAT/MS nº 1/2026` → (2026, 1); entra o caso do CAT. | precedente |
| **D-CATGO-6** | **Resultado por extenso, sobre a cobrança, só quando a decisão o diz:** "procedente o auto de infração" (ou "o lançamento") vira "cobrança mantida"; "parcialmente procedente" ou "procedente em parte" vira "cobrança mantida em parte"; "improcedente" vira "cobrança cancelada"; "nulo 'ab initio' o processo" vira "cobrança cancelada: o processo foi declarado nulo". No pedido de restituição, "restituição deferida" ou "indeferida". Vale para as frases que abrem com considerar, julgar, manter ou confirmar, **depois de tirar as frases dos votos vencidos** ("Vencidos os Conselheiros … que votaram …"), que em 3 de 83 dizem um resultado diferente do verdadeiro (§5.3). O estado que uma decisão de baixo deu ("a sentença que considerou nulo o auto") só conta quando esta a confirma, mantém ou restabelece. Sem nenhuma dessas frases, com duas que dizem resultados diferentes, com o estado de uma parte só ("improcedente … em relação ao solidário") ou com "procedente" depois de uma decadência acolhida, o resumo repete a decisão e não traduz nada. | medição, precedente |
| **D-CATGO-7** | **Texto gravado:** `ementa` = o começo da ementa (§5.2: até 500 caracteres, frases inteiras). `## resumo` = a linha do resultado (D-CATGO-6), o tipo do recurso, o órgão, a votação e a data do julgamento, e depois a ementa inteira, sem LLM, como o CERF, o TAT/MS e o TARF/DF. `## corpo` = o cabeçalho (processo, recurso, órgão, o papel das partes, relator, outros acórdãos do mesmo processo), a ementa e a decisão. Saem da decisão a abertura "Certificamos que, conforme anotação na pauta de julgamento…", as frases "Participaram do julgamento os Conselheiros…" (75 de 83; a que diz o que cada um votou, em 1, fica, e também a que segue pelo mérito sem ponto final) e o link do vídeo da sessão (41 de 83). | medição, precedente |
| **D-CATGO-8** | **O voto não entra na 1ª versão.** O MS, o DF e o ES também ficam na ementa e na decisão. A ficha a que o link leva tem o botão "Clique aqui para ver a íntegra do Voto", e o leitor chega a ele. Uma 2ª fase traria o relatório e a fundamentação (mediana de ~13,7 mil caracteres) com um leitor de Word 97 no kit (§5.4). | a decidir |
| **D-CATGO-9** | **Os nomes das partes não são gravados** (a regra do DF, D-TARFDF-9, com o `kit::pessoais`), empresa ou pessoa: o sujeito passivo vira "o contribuinte", com "e responsável(is) solidário(s)" quando a ficha os traz, e a linha do advogado sai. O nome de pessoa que a ementa ou a decisão repetem vira "[NOME OMITIDO]", a placa, "[PLACA OMITIDA]", e o CPF, "[CPF omitido]". O nome de empresa no meio do texto fica, e também o dos conselheiros. A base: o sujeito passivo é pessoa em 16 de 83, e 41 de 83 trazem solidários, quase sempre pessoas (§5.5). O link leva à ficha pelo número do processo, sem nome nenhum. | **aprovada pelo mantenedor em 25/12/2026** |
| **D-CATGO-10** | **`link` = a ficha do processo, com um fragmento de texto que leva ao acórdão:** `…/000AppBehind.asp?zion.SystemAction=PautaProcesso.consultarProcesso%28%29&PautaProcesso.NumeroProcesso=<processo>#:~:text=00012%2F26`. Abre por GET, sem sessão, também com os parênteses codificados. Em 83 de 83, a 1ª ocorrência do número na página é o campo "Nº do Acórdão". O navegador que não entende o fragmento abre o topo da ficha. | medição, precedente |
| **D-CATGO-11** | **As 14 súmulas vigentes do CAT entram na mesma coleção**, lidas da página de súmulas (`goias.gov.br/economia/sumulas/`, 1 pedido; o enunciado inteiro está na tabela da página), com o título `Súmula CAT/GO nº 3`, como as do CERF e do TAT/MS. A nº 9 está cancelada e fica de fora, mas o prompt diz que foi cancelada, porque ~480 dos 3.049 acórdãos lidos a citam. A linha do resumo diz quais têm efeito vinculante para a Receita estadual (7, pela Portaria nº 200/25). | medição, precedente |
| **D-CATGO-12** | **Registry:** `tribunal = "CAT"`, `tribunal_nome = "Conselho Administrativo Tributário do Estado de Goiás"`, `prompt_acordaos = "prompts/go-acordaos.txt"` e `acordaos` em `collections`; o `rotulo_consulta = "Parecer"` não muda. O prompt explica as Câmaras e o Conselho Superior, o que "procedente o auto" quer dizer, a súmula 9 e que o voto não está no texto. O texto do MCP passa a citar o "CAT em GO". | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Busca de decisões do CAT** (`www.sefaz.go.gov.br/CAT/Processos/consultarProcesso/`, a "Busca Avançada" da página oficial) | lista por data, com a ementa, e a ficha do processo, com a decisão e o link do voto | **a fonte** |
| Votos em Word (`/cat/pautajulgamento/pautas/votos/Voto processo <processo> (<n>).doc`) | o relatório e o voto do relator, sem cabeçalho nem assinatura | 2ª fase (D-CATGO-8) |
| Súmulas (`goias.gov.br/economia/sumulas/`) | 15 enunciados, 1 cancelado | as súmulas (D-CATGO-11) |
| Atas de sessão no PAT-e (`pat.sefaz.go.gov.br/pat/manifestacao/consulta-publica-processo/ata-sessao`) | desde 24/04/2026, uma ata em PDF por sessão, com a decisão de cada processo | fora: sem ementa e sem número de acórdão (§4.3) |
| "Seleção de Acórdãos" 2021–2022 e 2023–2024 (2 PDFs, de 56 e 44 MB) | acórdãos escolhidos, em livro | fora: são parte do mesmo acervo |
| Processos no PAT-e (portal) | o processo inteiro | exige login; fora |

## 3. Acesso

- **ASP clássico num IIS 10**, sem login, sem desafio e sem token. O servidor dá cookies de sessão, mas a lista e a
  ficha respondem sem eles, por POST (como a página faz) ou por GET.
- **A lista leva ~0,40 s e ~49 KB por página; a ficha, ~0,37 s e ~17 KB** (medianas). Nas 254 requisições desta medição,
  com 2 s entre elas, 251 responderam 200 e 3 deram 404 (o `robots.txt` e 2 votos), nenhum 503. O levantamento de 24/12
  recebeu 503 depois de uma série de buscas de um ano inteiro; passou sozinho. Daí a janela por mês e os 2 s.
- **TLS 1.2, cadeia completa:** `www.sefaz.go.gov.br` ← Let's Encrypt YR2 ← ISRG Root YR ← ISRG Root X1, verificada sem
  ajuste, a mesma família dos pareceres da GEOT.
- **`robots.txt`:** 404, não existe. De todo modo vale a regra geral D-FROTA-ROBOTS.
- **As páginas vêm em Windows-1252** (o cabeçalho diz ISO-8859-1), e o HTML tem linhas inteiras comentadas, com a mesma
  classe e o mesmo `fReport('')` das linhas de verdade. Os comentários saem antes da leitura.

## 4. O acervo

### 4.1 A contagem

| Julgados em | Linhas na busca | Meses lidos inteiros | Linhas lidas | Acórdãos distintos |
| --- | --- | --- | --- | --- |
| 2020 | 1.616 | jan, mai, set, dez | 540 | 527 |
| 2021 | 1.772 | mar, jul, nov | 471 | 465 |
| 2022 | 1.751 | fev, jun, out | 466 | 459 |
| 2023 | 1.551 | jan, mai, set, dez | 457 | 453 |
| 2024 | 1.420 | abr, ago, nov | 379 | 373 |
| 2025 | 1.454 | fev, jun, out, dez | 482 | 475 |
| 2026 | 303 | jan a jul | 303 | 297 |
| **Total** | **9.867** | **28 meses** | **3.098** | **3.049** |

- **As linhas repetidas** são 49 em 3.098 (1,6%), cópias iguais na mesma janela. Daí os ~9.700 acórdãos (estimativa).
- **Cada mês tem de 73 a 205 linhas**, até março de 2026, e a numeração das linhas ("N") vai de 1 ao fim sem salto nos
  meses lidos. Serve de guarda: um salto é página perdida.
- **Os 3.049 acórdãos vêm de 2.889 processos.** No acervo inteiro são até ~9.200 fichas (estimativa); serão menos,
  porque o acórdão da Câmara e o do Conselho Superior do mesmo processo costumam cair em meses diferentes: na amostra,
  19 de 64 fichas têm mais de um acórdão de 2020 em diante.
- **A busca cobre quase toda a numeração.** Os maiores números vistos em cada ano somam 10.423; os ~9.700 da busca, mais
  os de dezembro de 2019 com número de 2020, são perto de 94% disso (estimativa).

### 4.2 O número sai depois do julgamento

- O ano do número é o do julgamento em 2.273 de 3.049, o seguinte em 752 (25%), dois anos depois em 23 e três em 1. Um
  acórdão julgado em abril de 2024 tem número de 2026. É por isso que cada rodada relê todos os meses (D-CATGO-2).
- **A "Data de Publicação na Internet" da ficha não é a do acórdão:** é anterior ao julgamento em 83 de 83 (a da pauta).
  Não é gravada.
- **A "Data efetiva do Julgamento"** aparece em 24 de 83, quando houve vista ou adiamento e o julgamento terminou noutra
  sessão. Quando existe, é a data do acórdão no resumo; a da lista segue no filtro.
- **Um número estranho:** o 12350/24, quando os outros números de 2024 vão até 1.489. Fica como está, e a aba o põe no
  topo de 2024.

### 4.3 A fonte quase parou

A página oficial das atas diz que as sessões **a partir de 17/04/2026** estão no PAT-e, o processo eletrônico em
funcionamento desde julho de 2024. A busca acompanha: em 2026 são 101 acórdãos em janeiro, 71 em fevereiro, 78 em março,
43 em abril, 2 em maio, nenhum em junho e 2 em julho. Os 2 de julho são pedidos de restituição.

No PAT-e, a consulta pública dá só as atas: 692, de sessões entre 24/04 e 18/12/2026. As 12 lidas têm camada de texto e
de 2 a 19 processos cada, e escrevem a decisão com as mesmas frases da ficha; nenhuma traz a ementa nem o número do
acórdão. O processo em si pede login. A busca antiga ainda recebe alguma coisa do Conselho Superior: na amostra, 4
decisões de sessões de março a agosto de 2026 já estão na ficha, à espera do número. **Na prática, a coleção da `go`
seria um acervo de 2020 a abril de 2026**, com poucos acréscimos, até o CAT voltar a publicar os acórdãos.

### 4.4 Os tipos e os órgãos

Na amostra de 83 acórdãos (os dos processos sorteados, não uma proporção exata do acervo):

| Recurso | Acórdãos |
| --- | --- |
| Recurso Voluntário (do contribuinte, da sentença para a Câmara) | 39 |
| Recurso do Contribuinte para o Conselho Superior | 16 |
| Pedido de Restituição | 7 |
| Pedido de Revisão Extraordinária | 6 |
| Impugnação em Segunda Instância | 6 |
| Recurso da Fazenda Pública e do Contribuinte para o Conselho Superior | 4 |
| Recurso Ex-Officio e Voluntário | 3 |
| Recurso da Fazenda Pública para o Conselho Superior | 2 |

- **Órgão:** Conselho Superior 35; 1ª Câmara 12, 2ª 16, 3ª 8 e 4ª 12.
- **Votação:** a decisão vota ponto por ponto; 75 têm algum ponto por unanimidade, 27 algum por maioria e 16 um voto de
  desempate. Nenhuma fica sem as duas palavras.
- **O tributo, nas 3.202 ementas:** 2.123 falam em ICMS, 93 em ITCD e 92 em IPVA; as outras, em geral, só dizem
  "obrigação principal" ou "multa formal".

## 5. O documento

### 5.1 A estrutura

A **linha da lista** tem o número, a ementa inteira, a data do julgamento e o autor do voto, e abre a ficha pelo número
do processo. As 3.255 linhas lidas têm ementa, a menor com 123 caracteres.

A **ficha do processo** é uma tabela por julgamento, do mais novo ao mais antigo, com os da 1ª instância no fim. Cada
bloco da 2ª instância tem:

1. **Data do Julgamento** (e às vezes a "Data efetiva do Julgamento"), Processo, Sujeito Passivo (e "SOLIDÁRIOS: …"),
   Recurso com o número próprio, Órgão Julgador, Advogado, Conselheiro Relator, Representante Fazendário e, quando o
   voto vencedor não é do relator, "Autor do Voto" (16 de 83).
2. **Nº do Acórdão** e **Ementa**.
3. **Decisão/Resolução:** "Certificamos que, conforme anotação na pauta de julgamento e nos termos da ata da sessão hoje
   realizada, a Primeira Câmara … decidiu, por unanimidade de votos, rejeitar a preliminar de … Quanto ao mérito, …
   conhecer do recurso, negar-lhe provimento para confirmar a sentença singular que considerou procedente o auto de
   infração. Participaram do julgamento os Conselheiros …".
4. **Voto:** o link do `.doc`.

**A lista e a ficha dizem o mesmo:** nos 64 acórdãos comparados, a ementa, a data e o autor do voto batem em todos. Os
83 têm ementa, decisão, relator e link do voto.

**Os blocos sem número** são 41 na amostra, de 2020 em diante: despachos de vista, conversão em diligência e
adiamentos, e 4 decisões que ainda esperam o número. O filtro da D-CATGO-3 os deixa de fora.

### 5.2 O tamanho

| Trecho | Mediana | p90 | Máximo |
| --- | --- | --- | --- |
| A ementa (3.049) | 836 | 1.952 | 5.234 |
| A decisão (83) | 1.037 | 1.742 | 2.954 |
| A ementa e a decisão juntas (83) | 2.136 | 3.976 | 7.354 |
| O voto (58) | 13.726 | 27.538 | 65.910 |

(caracteres). A ementa e a decisão são pouco texto para um resumo por LLM: o resumo montado leva quase tudo.

**A ementa abre com os temas em frases curtas** ("Processual. ICMS. Obrigação principal. Omissão de pagamento.
Procedência.") e segue com a tese, em itens numerados em 2.060 de 3.202. Só 18 vêm quase toda em maiúsculas, e a regra
da manchete do MS não serve. O campo `ementa` do `.md` é o texto antes do 1º item numerado ou da 1ª quebra de linha, em
frases inteiras até 500 caracteres; se isso der menos de 20 ("ICMS."), a conta segue pela ementa. O ponto seguido de
minúscula ou de número não fecha a frase: sem isso, 22 acabavam em "… do art.". Testada nas 3.202: de 25 a 500
caracteres, mediana de 255, 7 com menos de 40 e 1 cortada numa palavra (uma frase só, mais longa que o limite).

### 5.3 O que o resultado quer dizer

A decisão termina quase sempre no estado final da cobrança, quem quer que tenha recorrido:

| O que a decisão diz | Acórdãos (de 83) |
| --- | --- |
| procedente o auto de infração: cobrança mantida | 38 |
| procedente em parte: cobrança mantida em parte | 20 |
| improcedente: cobrança cancelada | 5 |
| nulo "ab initio" o processo: cobrança cancelada | 3 |
| restituição deferida / indeferida | 3 / 3 |
| devolve à 1ª instância para novo julgamento | 2 |
| aplica o art. 11-B do regimento (o contribuinte pagou ou parcelou: desistência) | 2 |
| nenhuma dessas | 7 |

- **"Provido" sozinho engana:** no Conselho Superior também recorre a Fazenda, e "dar-lhe provimento para … considerar
  totalmente procedente o auto" é o contribuinte perdendo. A frase inteira da decisão resolve.
- **Não conhecer do recurso também mantém:** dos 16 recursos do contribuinte ao Conselho Superior, 13 não foram
  admitidos, e em 12 deles a decisão diz o que ficou: "acolher a preliminar de inadmissibilidade do recurso …, mantendo
  a decisão cameral que considerou procedente o auto de infração".
- **O voto vencido confunde:** com as frases "Vencidos os Conselheiros … que votaram pela improcedência" dentro da
  conta, 3 dos 83 ganhariam um segundo resultado, diferente do verdadeiro. A quebra das frases tem de aceitar um número
  antes do ponto ("Decreto n.º 6.930/09. Vencidos …").
- **As 7 sem resultado:** 2 recursos ou pedidos não admitidos sem mais, 3 que só tiram ou põem alguém na lide, 1
  processo de instância única e 1 crédito extinto por remissão. O resumo repete a decisão.
- **A ementa sozinha não bastaria:** só 1.993 das 3.049 (65%) têm a palavra procedente, improcedente, procedência ou
  improcedência, e parte delas falando da sentença ou de outra coisa. É mais um motivo para ler a ficha.

### 5.4 O voto em Word

- **60 links pedidos: 58 deram o arquivo e 2 deram 404**, os dois acórdãos de julho de 2026. De 2020 a abril de 2026,
  58 de 58. Os arquivos têm ~40 KB na mediana e 61 KB na média.
- **O texto se lê de modo confiável sem LibreOffice**, que não abriu os arquivos tentados no levantamento. Um `.doc` é
  um arquivo composto (OLE) com o fluxo `WordDocument`, e a tabela de peças (`Clx`, no fluxo `0Table` ou `1Table`) diz
  onde está cada trecho e se ele vem em 1 ou 2 bytes por letra. Um leitor de ~60 linhas em Python abriu 58 de 58, todos
  do Word 97 e com uma peça só, com o português perfeito; sobra a marca de nota de rodapé em 1. Em Rust, seria um
  módulo novo do kit, do porte do `kit::docx`.
- **O conteúdo é o relatório e o voto,** sem cabeçalho nem assinatura. Uma linha só com "VOTO" separa os dois em 58 de
  58, mais ou menos no meio do texto.
- **Custo da 2ª fase:** ~9.700 pedidos, ~600 MB e ~6 h (estimativa).

### 5.5 Dados pessoais

- **O sujeito passivo** é empresa em 67 de 83 e pessoa física em 16. **Os solidários** aparecem em 41 de 83, quase sempre
  pessoas. O advogado, em 57 de 83, sem o número da OAB.
- **O nome de uma parte se repete na decisão** em 19 de 83, em geral o de um solidário ("excluir da lide o solidário
  …"), e na ementa em 1.
- **CPF:** nenhum nas 64 fichas e nenhum nas 3.202 ementas. O levantamento de 24/12 viu uma ficha com o CPF de uma
  pessoa, e por isso a D-CATGO-9 mascara. **CNPJ:** em 2 ementas.
- **Nos votos** (que não entram na 1ª versão): CPF em 4 de 58 e o nome da parte em 36 de 58. A 2ª fase precisa da
  máscara.
- **Dado de saúde:** 1 em 3.202 ementas (a compra de um carro com isenção para pessoa com deficiência, com laudo
  falso), sem o nome. Não é o caso do DF, onde 8% eram pedidos de isenção por deficiência. **Placa de veículo:** em 2
  ementas.

### 5.6 As súmulas

A página tem uma tabela com o número, o enunciado inteiro, o extrato, o acórdão de origem e o efeito vinculante. São 15,
de 1998 a 2026; a 9 (o uso da taxa Selic no lugar da correção e dos juros) foi cancelada em 2025. 528 das 3.049 ementas
citam uma súmula do CAT: a 9 em ~480, a 2 e a 3 em menos de 40 cada, a 4 em 8 e as outras em 4 ou menos.

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit.** O texto vem do HTML, com a decodificação de Windows-1252 que o CERF/ES
  já usa (`encoding_rs`) e o `kit::html::html_para_texto` em cada campo.
- **Um coletor novo na `go`:** `auli-scraper-go acordaos` (`acordaos.rs`), fora do `all`, um `.md` por acórdão em
  `data/go/docs/acordaos/`, com o `## resumo` já montado: sem sinopse por LLM.
- **Registry, prompt, aba e MCP** (D-CATGO-12); o `entities.ts` regerado; o caso `Acórdão CAT/GO nº 12/2026` →
  (2026, 12) no teste do `indice.rs`. A `go` passa a ter as duas coleções de jurisprudência, como MG, MT e PE.
- **Pipeline:** `auli-scraper-go acordaos` → `scripts/build-packs.sh go acordaos` → restart e deploy.

## 7. Plano

1. **PR do `auli-scraper-go acordaos`** (D-CATGO-1..12): a lista por mês, a ficha, a identidade, o resultado, o texto
   e as súmulas; o registry, o prompt, a aba e o MCP. Testes com fichas pequenas, com nomes, processos e números
   trocados por fictícios: a comum, a do Conselho Superior que não conhece o recurso, a com voto vencido, a nula, a
   restituição e a sem resultado; os defeitos reintroduzidos de propósito, um por regra.
2. **Validação sem rede** sobre os 28 meses e as 64 fichas desta medição: 3.049 acórdãos na lista e 83 nas fichas, com
   os resultados do §5.3.
3. **A 1ª coleta:** ~370 páginas de lista e até ~9.200 fichas, ~190 MB. Com 2 s entre os pedidos são ~6 h, e com 1 s
   seriam ~3,6 h. Pode ser dividida em noites. Depois, o pack, o restart e o deploy pelo mantenedor, e os manuais.
4. **As rodadas seguintes:** a lista inteira (~15 min) e só as fichas dos números novos. Com a fonte quase parada, uma
   por trimestre basta.

## 8. Riscos e pendências

- **A coleção nasce com o fim marcado** em abril de 2026 (§4.3). O prompt e o manual têm de dizer até quando vai o
  acervo, para a falta de decisões recentes não parecer jurisprudência estável. As decisões novas, só com as atas do
  PAT-e.
- **O acórdão da Câmara pode ter sido reformado** pelo Conselho Superior. A ficha traz os dois, e o cabeçalho do corpo
  lista os outros acórdãos do processo (D-CATGO-7). Mas o `.md` gravado não é regravado: um recurso julgado depois da
  coleta não entra no da Câmara.
- **O 503:** se voltar, a rodada espera e retoma do cache; nunca aumenta o ritmo.
- **O AuliBot não foi testado** neste endereço; o `ureq`, sim (§10), com o nome genérico. O filtro por impressão TLS
  conhecido na `go` é só o do `api.go.gov.br` (serviços), e a 1ª página do coletor confirma.
- **As regras do resultado foram medidas em 83 acórdãos**, menos de 1% do acervo. A 1ª coleta deve contar quantos ficam
  sem resultado: muito mais que ~15% é sinal de uma frase que a amostra não mostrou.
- **A guarda de encolhimento:** um salto na numeração das linhas é erro; um acórdão já gravado cujo número não está mais
  na lista é avisado, e o `.md` fica.
- **O que o mantenedor deve olhar:** o voto (D-CATGO-8) e se um acervo parado em abril de 2026 vale a coleta agora.
  A recomendação é coletar: são ~9.700 decisões recentes, já maduras, sem captcha.

## 9. Achados laterais (fora do escopo)

- **As atas do PAT-e** (692 desde 24/04/2026): uma lista paginada, sem login, e um PDF com texto por sessão, de 2 a 5
  MB. A decisão de cada processo sai com as mesmas frases, e daria um documento "Decisão CAT/GO, processo …, sessão de
  …", sem ementa. É o caminho para o que vem depois de abril de 2026, se o CAT não voltar a publicar.
- **As sentenças de 1ª instância** na mesma busca (sem o filtro `Fase=99`), com um PDF cada: ~47 mil de 2020 a 2025
  (levantamento de 24/12).
- **Os acórdãos de antes de 2020:** dezembro de 2019 tem 153 no mesmo formato, para o caso de o corte de 2020 mudar.
- **As seleções de acórdãos** em PDF, de 2006 a 2024, na página do CAT.

## 10. Implementação (25/12/2026)

O `auli-scraper-go acordaos` (`acordaos.rs`, fora do `all`) e o `config/prompts/go-acordaos.txt`. Nenhuma dependência nova. O registry, os testes do `indice.rs`, os textos do MCP e a documentação geral ficam para
a integração. A 1ª coleta foi em 26/12/2026 (no fim desta seção); os números até lá são das páginas salvas na medição.

**A rodada:** lê a lista inteira, mês a mês, e a página das súmulas; pede as fichas dos processos com acórdão sem `.md`, só
quando a do cache não traz o número; grava no fim. Um registro com problema é listado e não para os outros. O que faltou
por causa da rede (um mês, uma ficha) é falha: o resto é gravado, a rodada termina em erro, e a seguinte continua do
cache. 5 falhas seguidas param os pedidos. Cada pedido tem 4 tentativas, com 30 s, 1 min e 2 min de espera.

**Sem rede, sobre os 28 meses e as 64 fichas:**

| Medida | Resultado |
| --- | --- |
| Linhas da lista / acórdãos / processos | 3.098 / 3.049 / 2.889, como no §4.1 |
| Acórdãos gravados | 83 de 83, nenhum campo vazio, e 14 súmulas (a 9, cancelada, fora) |
| Resultado traduzido | 72 de 83 (66 da cobrança e 6 de restituição); 11 repetem a decisão |
| Comparação com a ficha, por um leitor independente em Python | 83 de 83: a ementa é igual, e da decisão só saíram a abertura, os participantes e o vídeo |
| Nomes das partes (66 pessoas) e dos advogados (75) no texto | nenhum; 38 omissões, em 18 dos 83 |
| CPF, e-mail, telefone, placa, marcação HTML, link de vídeo ou abertura no texto | nenhum |
| Tamanho do resumo e do corpo, somados | mediana de 3.346 caracteres, máximo de 12.556 |
| 2ª rodada | 0 novos, nenhum arquivo tocado |

As outras 2.825 fichas não foram baixadas na medição e aparecem como falha nessa rodada, o que é o esperado. **Um segundo
teste do resultado:** as 50 decisões das 12 atas do PAT-e (§4.3), que usam as mesmas frases, deram 42 traduzidas e 8
repetidas; 1 das 8 só porque o rodapé da página da ata caiu no meio da frase.

**O que mudou em relação ao estudo** (já corrigido acima):

- A regra da `ementa` cortava 22 das 3.202 em "do art." (§5.2).
- "Nulo o processo" só vira "cobrança cancelada" com o "ab initio": anulado a partir de uma folha, ele volta.
- Uma frase de participantes diz o que cada um votou, e fica (D-CATGO-7).
- Em vez de contar as linhas de cada mês, a guarda confere se o número de cada `.md` ainda está na lista (§8).
- O `ureq` completa o TLS de `www.sefaz.go.gov.br` e de `goias.gov.br` (2 pedidos, com o nome genérico): a lista de julho
  de 2026 veio com os mesmos 6.750 bytes do `curl`.

**A revisão (25/12/2026, por outro agente):** os 83 resultados conferem com a leitura das 83 decisões, uma a uma, e os
textos, com um leitor próprio. Ela mudou:

- **Os nomes** (D-CATGO-9). O campo das partes corta o nome comprido, a partir de 39 caracteres, às vezes no meio da
  palavra: por isso valem as grafias de todos os julgamentos da ficha, e o resto do nome cortado também sai do texto. Nas
  3.202 ementas, sem a linha das partes para ajudar, a regra do kit tirou 200 nomes de 111 ementas e deixou ~25, quase todos
  de sujeitos passivos ("o sujeito passivo Fulano de Tal"), que na coleta a ficha nomeia. O que escapa é o nome de um
  terceiro que o texto não apresenta, ou o da parte escrito com outras letras.
- **O resultado** (D-CATGO-6). Frases que a amostra não tem davam um resultado errado: "anular a sentença que considerou
  procedente o auto", "julgar procedente a impugnação ao auto", "rejeitar o pedido de julgar improcedente o auto",
  "improcedente o auto em relação ao solidário". Hoje o resumo repete a decisão. Nada mudou nos 83, nem nas 51 decisões
  das atas.
- **A ficha do cache** só serve inteira e com a ementa e a decisão do acórdão pedido. Antes, a que ficasse cortada numa
  queda, ou a baixada antes de o site preencher os campos, deixava o acórdão de fora para sempre.
- **O mês que vem vazio** é avisado: de 2020 a abril de 2026 todo mês tem acórdãos, e um vazio falso esconderia ~120.

**A 1ª coleta (26/12/2026):** 744 páginas de lista e 8.259 fichas, 183 MB: **9.872 documentos, 9.858 acórdãos** julgados de
07/01/2020 a 07/07/2026 e as 14 súmulas. Ficaram de fora 9, todos com o motivo na rodada:

- 3 com o ano errado na fonte (827/27, 916/27 e 549/29), de propósito;
- "00001/2021" e "00002/2021", dois pedidos de restituição numerados à parte: o 1/2021 e o 2/2021 são de outros processos;
- o 601/2020, sem a decisão, e o 1068/2020, sem a ementa (nulidade parcial: os autos voltam à Câmara);
- **o 01013/20 e o 01014/20, que deviam entrar.** O CAT deu os mesmos números, com 4 algarismos, à aprovação das Súmulas 3 e
  4, e ficou a que a lista traz primeiro. O texto das duas súmulas já está na coleção. Para trocar, `donos` tem de preferir o
  número de 5 algarismos, os dois `.md` têm de sair, e a ficha do 01014/20 ainda não foi baixada.

**A lista muda de ordem entre os pedidos.** O site desempata os julgados do mesmo dia de um jeito a cada pedido: um acórdão
sai em duas páginas, e outro, em nenhuma. Na primeira passada foram 115 linhas repetidas em 9.867, e outras tantas em falta.
A linha repetida denuncia a que falta, e o mês é lido de novo, até 8 vezes, até a conta fechar; fechou em todos.

**A conferência da coleta inteira (26/12/2026):** as decisões foram agrupadas pela redação e comparadas com o resultado, com
a leitura de todas as formas raras. Nenhum resultado estava ao contrário. O que mudou, em 442 documentos:

- **Traduzidas mais 332 decisões** que ficavam caladas: "reconhecer a extinção do crédito tributário" (a remissão da Lei
  21.410/22) e a decadência total, que viram "cobrança extinta" (277); "ficando mantida a procedência do auto"; "parcial
  procedente"; "nulo 'ab initio' o presente processo"; "tornando improcedente".
- **Caladas 21 que diziam "cobrança mantida"** quando a mesma frase deu provimento parcial ao recurso e baixou o valor ou a
  multa.
- **Os nomes.** O site corta a lista comprida de solidários com " - .", e quem ficava de fora dela aparecia na decisão, no meio
  das empresas. Saem agora também os nomes dessas listas, os espólios e quem a ementa ou a decisão apresenta: 3.981 trocas em
  1.976 documentos (eram 3.773 em 1.955). O "de R" de "R$" já não é tomado pelo resto do nome cortado.
- O link do vídeo com erro ("htps://") ou vazio também sai.

| Resultado | Acórdãos |
| --- | ---: |
| Cobrança mantida / em parte | 3.964 / 2.244 |
| Cobrança cancelada (improcedente) / processo ou auto nulo / extinta | 975 / 275 / 277 |
| Restituição deferida / em parte / indeferida | 359 / 18 / 100 |
| Repete a decisão (questão lateral: exclusão de solidário, desistência, inadmissão, retorno dos autos) | 1.646 (17%) |

**O que escapa:** terceiros que o texto cita sem apresentar, em poucos acórdãos, e empresas sem LTDA nem S/A tomadas por
pessoa.

**Testes:** 21, com uma lista, uma ficha de 6 julgamentos e a tabela das súmulas, reduzidas e com nomes, processos e
números fictícios. 32 defeitos reintroduzidos de propósito na 1ª versão, 27 na revisão e 28 na conferência da coleta, um
por vez, todos pegos.

**Depois da coleta:** `scripts/build-packs.sh go acordaos`, sem reiniciar o servidor entre os dois.
