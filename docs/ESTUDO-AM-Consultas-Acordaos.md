# ESTUDO — Acórdãos do CRF do Amazonas e consultas publicadas no Diário Oficial da SEFAZ-AM (coleções `acordaos` e `consultas` da entidade `am`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, salvo a dos nomes
(D-CRFAM-10), aprovada em 25/12/2026; o mantenedor pediu para seguir sem perguntas, e a implementação as adota até ele
revisar. O coletor dos acórdãos está pronto, sem PR
(§10); o das consultas não foi feito.
**Órgãos:** o CRF/AM (Conselho de Recursos Fiscais, da SEFAZ-AM) julga em 2ª instância os autos de infração (AINF) e os
pedidos de restituição, em Câmaras e no Conselho Pleno. A 1ª instância é a Auditoria Tributária. Faz no AM o papel do
TARF no RS e no DF, do TAT em SC e no MS, do CCRF no PR, do TIT em SP, do CCMG em MG, do TATE em PE, do CCMT em MT, do
CERF no ES e do CONSEF na BA. As consultas dos contribuintes foram respondidas pela própria Auditoria Tributária
("CONSULTA Nº: 021/2024-AT") até 2025 e, em 2026, pelo Departamento de Tributação ("CONSULTA Nº: 036/2026 –
DETRI/SEFAZ").
**Hoje a `am` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** 142 requisições ao `sistemas.sefaz.am.gov.br` (o CRF) e 231 ao `online.sefaz.am.gov.br` (o Diário
Oficial da SEFAZ), em 24 e 25/12/2026, com um nome de cliente genérico (`estudo-probe/1.0`), uma por vez em cada
endereço e com 1 s ou mais entre elas, e 1 aperto de mão TLS em cada um. Nenhuma foi recusada. Mais 4 edições do Diário
tinham sido baixadas na triagem de 24/12. **Lido inteiro:** a lista do CRF, com os 882 acórdãos. **Por amostra:** 118
PDFs do CRF (92 sorteados, até 5 por ano e órgão; 13 escolhidos entre os tipos raros; e os 13 que faltavam de 2020 e do
Pleno de 2022), mais os 12 acórdãos do sistema antigo. Do Diário foram baixadas as 122 edições que quatro buscas
acharam, onde estão as 230 consultas, e 54 edições fora das buscas, sorteadas para saber o que elas perdem. Os textos
foram lidos por programas que procuram os marcadores do §5 e, a olho, cerca de 15 em parte. O AuliBot não foi testado
nestes endereços, porque o UA dele leva um e-mail que a sessão do Claude não envia. Nada foi gravado em `data/`.

> **TL;DR: os acórdãos são uma das fontes mais simples da frota (uma lista em JSON e um PDF por acórdão, com o inteiro
> teor). As consultas só existem dentro do Diário Oficial, mas dá para recortá-las: 230 achadas, das quais 109 trazem
> resposta. A proposta é fazer os acórdãos primeiro e as consultas depois, em outro PR.**
>
> - **Acórdãos: 882 de agosto de 2020 a 05/10/2026**, em 9 requisições de lista. A 1ª coleta são ~890 requisições,
>   ~720 MB e ~35 min (estimativa). Sem login, sem desafio, cadeia TLS completa.
> - **O resultado sobre a cobrança está escrito na decisão** ("e julgar improcedente a ação fiscal") sempre que o
>   recurso é conhecido. O padrão foi lido em 107 de 108 textos, e a ementa concorda em todos. Não é preciso traduzir
>   "provido" (D-CRFAM-6).
> - **O PDF parte palavras depois da letra C** ("REC URSO", "C ONHEC IDO") em todos os 93 medidos. A distância entre as
>   palavras resolve (D-CRFAM-8).
> - **Cerca de 1 em 12 PDFs da amostra é imagem** (10 de 118): esses entram com a ementa, que a lista traz inteira.
> - **Consultas: 230 diferentes, de 2020 a 2026**, em 65 edições do Diário. A numeração está quase completa até 2025
>   (221 de 227); de 2026 só apareceram 9 de 36.
> - **Mais da metade não responde:** 121 das 230 terminam com "rejeito a Inicial (…), deixando de responder a consulta
>   formulada". A proposta é ficar com as 109 que respondem (D-AMCON-3), e é **a decisão que o mantenedor mais precisa
>   olhar**.
> - **Nas consultas o Diário publica o nome, o CNPJ e o endereço de quem perguntou** (D-AMCON-7).

## 1. Decisões (propostas)

"Medição" quer dizer que a proposta saiu dos números do estudo; "precedente", que repete uma decisão já tomada em outro
estado; "a decidir", que a escolha é do mantenedor.

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CRFAM-1** | **Os acórdãos do CRF/AM de 2020 em diante que estão no sistema atual entram na coleção `acordaos` da `am`, num PR só** (scraper, registry, prompt, aba e MCP), como o TARF/DF e o CONSEF/BA. São 882. | precedente |
| **D-CRFAM-2** | **Os 12 acórdãos de janeiro a março de 2020 do sistema antigo ficam de fora.** São páginas exportadas do Word, com outro texto e outra ordem (§4.3), e pediriam um leitor só para eles; o sistema antigo não recebe mais nada. A alternativa é incluí-los: 13 requisições e um segundo leitor, para 1,3% do acervo. | a decidir |
| **D-CRFAM-3** | **Fonte:** `POST https://sistemas.sefaz.am.gov.br/crf/rest/site/decisoes`, em formulário, com `draw=1`, `start`, `length=100`, `ordem=recentes`, `dtSessaoInicio=20200101`, sem os outros filtros (sem o `dtSessaoFim`, os 882 são os mesmos); e um `GET` por acórdão em `/crf/consultas/decisao/documento/<cdVerificadorAcordao>`. Sem o `draw` a API responde 400. **A lista vai à rede inteira em toda rodada** (9 requisições, ~820 KB), porque o acórdão entra na lista semanas ou meses depois da sessão (§4.1); só se baixa o PDF do que não tem `.md`. A soma das páginas tem de bater com o `recordsTotal`; se não bater, é erro. AuliBot do coletor da `am`, 1 s entre pedidos. | medição |
| **D-CRFAM-4** | **Identidade = (órgão, número, ano) do campo `nrAcordao`** ("068/2026-1ªC", "005/2021-PLENO"), conferida com a linha "ACÓRDÃO N°:" do PDF; se não bater, o acórdão fica de fora, com o motivo na saída. A numeração é de cada órgão. Os 882 têm números diferentes, todos nesse formato, e nos 108 PDFs com texto o número e o processo batem com a lista. | medição |
| **D-CRFAM-5** | **Título `Acórdão CRF/AM 1ª Câmara nº 68/2026`, `Acórdão CRF/AM Pleno nº 5/2021`**, sem zeros à esquerda, como o `Acórdão TARF/DF 1ª Câmara nº 173/2024`. O índice da aba já lê (2026, 68) sem mudar o `indice.rs`, que ganha os casos de teste. | precedente |
| **D-CRFAM-6** | **O resultado por extenso sai do parágrafo da decisão** ("acordam os membros da 1ª Câmara (…) para reformar a decisão de Primeira Instância e **julgar improcedente a ação fiscal**"), nunca do "provido". "Procedente a ação fiscal" vira "cobrança mantida"; "parcialmente procedente", "cobrança mantida em parte"; "improcedente", "cobrança cancelada"; "nulo", "nula" ou "nulidade", "cobrança anulada", com "sem refazimento" ou "com refazimento" quando a decisão o diz ("sem prejuízo do refazimento" quer dizer que o Fisco pode refazer: "com refazimento"). Se o objeto é "a restituição", o resumo diz "restituição concedida", "concedida em parte" ou "negada". "Não conhecer o recurso" vira "recurso não conhecido", sem dizer a cobrança. O que não couber nisso (a anulação da decisão de 1ª instância ou de um acórdão anterior) é repetido com as palavras da decisão. Sem o parágrafo da decisão, o resultado sai da ementa. | medição, precedente |
| **D-CRFAM-7** | **Texto gravado:** `ementa` = a ementa do PDF, que é toda em maiúsculas e em itens numerados. `## resumo` = uma linha com o resultado, o tipo do recurso, o tipo do processo (auto de infração ou restituição), a votação e a data da sessão, e depois a ementa; sem LLM, como o CERF, o TAT/MS e o CONSEF. `## corpo` = o cabeçalho (processo, recorrente, recorrida, interessada, relator), a ementa, o relatório, o voto (e o voto vencido, quando há) e a decisão, até "que passa a fazer parte deste julgado". Saem a lista de quem participou, o local e a data, as assinaturas, a assinatura digital da margem e o rodapé (endereço, telefone, "Folha:", redes sociais, autenticidade). Quando a ementa da lista e a do PDF diferem (27 de 108, na maioria em uma palavra ou na numeração dos itens), vale a do PDF, que é o documento assinado; quando só os espaços diferem, a da lista, que não tem palavra partida. | medição, precedente |
| **D-CRFAM-8** | **O leitor do PDF junta as palavras partidas pela distância.** O texto sai pelo `pdftotext -bbox-layout`, que dá a posição de cada palavra. Numa linha, o vão depois de uma palavra terminada em "C" menor que 0,7 do vão comum daquela linha é falso, e as duas partes são unidas ("REC" + "URSO"). Na linha com menos de dois vãos para comparar, vale 0,22 da altura dela. A assinatura digital é a linha com mais de 30 pontos de altura (está na vertical), e o rodapé, o que começa abaixo de 0,87 da altura da página: os dois saem pela posição. Nos 167 textos não sobra nenhuma linha de assinatura nem de rodapé, e a palavra partida só resta em um, dentro de uma tabela (§10). | medição |
| **D-CRFAM-9** | **O PDF que é imagem entra com o que a lista tem:** o título, o cabeçalho, a ementa e o resultado que a ementa disser, com o aviso de que o inteiro teor é imagem e está só no PDF. São 11 dos 178 PDFs lidos, e as 11 ementas estão inteiras na lista. É o que a D-PECON-11 fez em PE. Ler essas imagens pediria um programa de OCR, que a máquina não tem. | medição, precedente |
| **D-CRFAM-10** | **Os nomes das partes não são gravados, nem de pessoa nem de empresa** (a regra da D-TARFDF-9, **aprovada pelo mantenedor em 25/12/2026** para todo coletor novo; substitui a proposta de deixar a parte como publicada). RECORRENTE, RECORRIDA, INTERESSADA e a abertura da decisão ("em que é interessada a empresa …") dizem "o contribuinte" ou o órgão ("AUDITORIA TRIBUTÁRIA", "PRODACE"), também nos acórdãos que o voto transcreve; o nome que não é o da interessada nem o de um órgão vira "[NOME OMITIDO]". O nome de pessoa que a ementa e o corpo repetem vira "[NOME OMITIDO]"; a placa, "[PLACA OMITIDA]"; o CPF, "[CPF omitido]" (`kit::pessoais`). O nome de empresa no meio do texto fica, e o do relator, o dos conselheiros, o dos procuradores e o dos auditores também. O link e o título não trazem nome. Das 882 entradas, 798 (90%) têm no nome uma marca de empresa; as outras 84 são quase todas pessoas físicas (58 em casos de ITCMD, o imposto da herança e da doação). O CPF aparece em 6 dos 108 textos, e não há dado de saúde na amostra. | **aprovada pelo mantenedor em 25/12/2026** |
| **D-CRFAM-11** | **`link` = o PDF do acórdão** (`…/crf/consultas/decisao/documento/<verificador>`): endereço próprio, sem login, que abre dentro do navegador (`Content-Disposition: inline`). | medição |
| **D-CRFAM-12** | **Registry:** `tribunal = "CRF"`, `tribunal_nome = "Conselho de Recursos Fiscais do Amazonas"`, `prompt_acordaos = "prompts/am-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o AINF, os seis tipos de recurso e quem recorre em cada um (§5.3), que a "recorrida" é a Fazenda até quando quem recorre é a 1ª instância, e como ler o resultado. O texto do MCP passa a citar o "CRF no AM". | precedente |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-AMCON-1** | **As consultas entram na coleção `consultas` da `am`, num PR próprio, depois dos acórdãos.** O recorte funciona (§6.3), mas são 109 documentos contra 882, e o trabalho é maior por documento: busca, recorte do Diário e classificação. O corte é o ano do número, de 2020 em diante. A alternativa é não fazer agora e reavaliar quando o DETRI publicar mais respostas. | a decidir |
| **D-AMCON-2** | **Fonte: o Diário Oficial Eletrônico da SEFAZ, pela busca de texto do próprio site.** Duas buscas, `pesqPublicacao.asp?texto=CONSULTA%20N` e `?texto=CONSULTA:`, com `&numPagina=`, até passar de janeiro de 2020 (10 páginas), e um `GET` por edição nova em `toPdf.asp?idPublicacao=<id>`. As duas juntas acham as 65 edições que têm consulta de 2020 em diante; a primeira sozinha perde 5. São 76 edições e ~23 MB. As buscas vão à rede em toda rodada. A alternativa é baixar todas as edições (2.268 de 2020 a 23/12/2026): numa amostra de 54 fora das buscas, nenhuma tinha consulta. | medição |
| **D-AMCON-3** | **Entram só as consultas respondidas: 109 das 230.** Ficam de fora as 121 que fecham com "rejeito a Inicial (…), deixando de responder a consulta formulada" ou frase igual. Quem decide é o **fecho**, não a ementa: em 51 a ementa diz "CONSULTA REJEITADA" ou parecido, mas o texto aponta a norma, diz como se aplica e não rejeita no fim (12 delas lidas a olho), e em 14 é o contrário. Precedente: PE e DF deixam de fora as consultas que o Estado não acolheu (D-PECON-3, D-DFCON-3). **O custo:** 64 das 121 citam outras normas além das do rito e chegam a explicar a regra antes de rejeitar. A alternativa é incluir também essas, com o aviso "a SEFAZ rejeitou esta consulta" na 1ª linha. | a decidir |
| **D-AMCON-4** | **Identidade = (órgão, número, ano) do cabeçalho "CONSULTA Nº: 021/2024-AT".** O mesmo número em duas edições é republicação e vira um documento, com a 1ª publicação (5 casos). Um erro de digitação da fonte entra numa lista de correções no código: a "001/2021-AT" da edição de 07/04/2022, assinada em 03/01/2022, é a 1/2022. | medição |
| **D-AMCON-5** | **Título `Consulta AT nº 21/2024` e `Consulta DETRI nº 36/2026`**, sem zeros à esquerda e sem o nome do consulente. O índice lê (2024, 21) pela mesma regra do `Parecer GEOT nº 124/2023`. | precedente |
| **D-AMCON-6** | **Texto gravado:** `ementa` = o trecho entre "EMENTA" e "RELATÓRIO". `## resumo` = sinopse do LLM, como nas consultas dos outros estados. `## corpo` = da EMENTA até antes da frase de encerramento, que começa por "Na forma da Lei" ou "Na forma da legislação" (228 de 230; nas outras 2, até a linha do local e da data). Saem o cabeçalho, o cabeçalho e o rodapé das páginas do Diário, que caem no meio das frases, o local, a data e a assinatura. A data do documento é a da edição do Diário: em 5, a data lida na assinatura não combina com o número ou com a edição. | medição |
| **D-AMCON-7** | **O nome, o CNPJ, a inscrição estadual (CCA) e o endereço do consulente saem com o cabeçalho.** O Diário os publica em todas as 230 (o CNPJ em 225), mas não ajudam a achar a tese. No corpo, o nome se repete em 21 das 230, e fica; o CNPJ e o CPF (4 documentos) viram "(...)", como na D-GOCON-7. A alternativa é a de MG e PE: gravar o cabeçalho como publicado. | a decidir |
| **D-AMCON-8** | **`link` = o PDF da edição do Diário** (`toPdf.asp?idPublicacao=<id>`), que o navegador baixa em vez de abrir. Como a edição tem até 103 páginas, a 1ª linha do corpo diz onde procurar: "Publicada no Diário Oficial Eletrônico da SEFAZ-AM nº 260, de 10/10/2024, página 5" (exemplo inventado). | medição |
| **D-AMCON-9** | **Registry:** `prompt_consultas = "prompts/am-consultas.txt"`, `rotulo_consulta = "Consulta"` e `consultas` em `collections`. O prompt diz quem respondia em cada época (Auditoria Tributária até 2025, DETRI em 2026), que as rejeitadas não estão no acervo, que a resposta vale para o fato e a lei da época e como citar. | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Consulta de Decisões do CRF** (`sistemas.sefaz.am.gov.br/crf/consultas/decisoes`) | a lista de 882 acórdãos por uma API em JSON, com o começo da ementa, e o PDF de cada um | **a fonte dos acórdãos** |
| Decisões do sistema legado (`…/crf/consultas/decisoes-sistema-legado`) | os acórdãos anteriores, em páginas exportadas do Word; de 2020, 12 | fora (D-CRFAM-2) |
| **Diário Oficial Eletrônico da SEFAZ** (`online.sefaz.am.gov.br/doe/`) | as consultas inteiras, as ementas da 1ª instância e outros atos, em PDF com texto | **a fonte das consultas** |
| Portal da legislação (SILT) | constituição, leis, decretos, resoluções, portarias | sem consultas |
| Regimento interno do CRF (`…/crf/estatico/documentos/`) | os recursos e quem os interpõe; prevê súmulas | só leitura (§5.3) |

Não há página própria das consultas: o Diário é o único lugar em que foram achadas.

## 3. Acesso

- **CRF:** nginx, sem cookie, sem desafio e sem login. A lista responde em JSON (~93 KB por página de 100). O PDF leva
  1,15 s em média e tem 842 KB em média (de 189 KB a 2 MB).
- **Diário:** IIS 10 com ASP. A lista por mês responde em 0,5 s; a busca de texto, em 7 a 8 s. A edição leva 0,85 s em
  média. As páginas são em ISO-8859-1 e o termo da busca sem acento é o que funciona: "RESPOSTA À CONSULTA" não devolve
  nada, embora a frase esteja nos PDFs.
- **TLS 1.2, cadeia completa nos dois:** a folha, a Let's Encrypt YR2, a Root YR e a assinatura cruzada da ISRG Root
  X1. É a mesma cadeia de GO e do MS. Não precisa de ajuste.
- **`robots.txt`:** o do CRF redireciona e o do Diário dá 404. Vale a regra geral D-FROTA-ROBOTS.
- **Custo da 1ª coleta (estimativa):** acórdãos, 891 requisições, ~720 MB e ~35 min; consultas, 86 requisições, ~23 MB e
  ~4 min.
- **Custo da atualização:** as 9 páginas da lista e os PDFs novos (de 146 a 174 por ano de 2022 em diante), e as 10
  páginas de busca com as edições novas.

## 4. Acórdãos: o acervo

### 4.1 A contagem

| Ano | 1ª Câmara | 2ª Câmara | 3ª Câmara | Pleno | Total | Soma dos maiores números | Sessões de… a… |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 2020 | 7 | — | — | — | 7 | 63 | 10/08 a 04/11 |
| 2021 | 62 | 1 | — | 4 | 67 | 178 | 01/02 a 22/12 |
| 2022 | 85 | 75 | — | 14 | 174 | 199 | 03/02 a 22/12 |
| 2023 | 60 | 65 | — | 35 | 160 | 175 | 26/01 a 20/12 |
| 2024 | 67 | 56 | — | 32 | 155 | 167 | 01/02 a 23/12 |
| 2025 | 55 | 61 | — | 30 | 146 | 172 | 27/01 a 22/12 |
| 2026 | 64 | 74 | 16 | 19 | 173 | 191 | 26/01 a 05/10 |
| **Total** | **400** | **332** | **16** | **134** | **882** | | |

- **De 2022 em diante estão na lista 808 dos 904 números (89%).** Os que faltam vêm em sequência (o 46 a 49 e o 51 a 56
  da 1ª Câmara de 2025, por exemplo), o que faz pensar em acórdãos ainda não assinados ou não liberados.
- **2020 e 2021 estão quase vazios:** de 2020 só há 7 da 1ª Câmara, a partir do nº 44, e da 2ª Câmara de 2021 só o
  70. Os números 11 a 43 da 1ª Câmara de 2020 não estão nem no sistema atual nem no antigo.
- **A lista demora:** da sessão à última assinatura digital vão 41 dias na mediana (175 no p90, em 118 PDFs). A sessão
  mais nova na lista, em 25/12/2026, é de 05/10/2026. Por isso a D-CRFAM-3 lê a lista inteira em toda rodada.
- **60 processos aparecem duas vezes:** a Câmara e depois o Pleno, ou dois recursos.

### 4.2 Os tipos e os tributos

| Tipo do recurso | Acórdãos |
| --- | ---: |
| Voluntário | 349 |
| De ofício | 346 |
| Revista | 77 |
| Revisão de ofício | 73 |
| Voluntário e de ofício juntos | 30 |
| Extraordinário | 7 |

- **Tipo do processo:** ação fiscal (auto de infração) em 802, restituição em 80.
- **Tributo:** ICMS em 725 ementas, ITCMD em 59, IPVA em 3. Há casos só de obrigação acessória (82) e do FTI, o fundo
  estadual de fomento (6).
- **Votação:** quase tudo é unânime. A lista traz "maioria" ou "desempate" em 9 ementas, e 3 dos 108 textos têm voto
  vencido.

### 4.3 O sistema antigo

A busca do sistema legado devolve 12 acórdãos de 2020 (10 da 1ª Câmara, 2 da 2ª), de 27/01 a 04/03/2020, e nenhum de
2021. São páginas de 69 a 142 KB exportadas do Word, com 4,8 a 20,3 mil caracteres de texto. Os 12 têm a ementa, o
relatório e o "Vistos, relatados e discutidos", mas o número vem escrito de vários jeitos ("001/2020", "004 /2020"), em
5 a palavra "VOTO" não foi achada pelo programa, e a frase da decisão muda.

## 5. Acórdãos: o documento

### 5.1 A estrutura

Dos 118 PDFs, 108 têm texto e 10 são imagem. Os 108 têm sempre a mesma ordem, de 2 a 12 páginas (5 na mediana):

1. **Cabeçalho:** "ACÓRDÃO N°: 004/2021 - PLENO", "PROCESSO N°:", "RECORRENTE:", "RECORRIDA: FAZENDA PÚBLICA ESTADUAL",
   "INTERESSADA:" (em 61 dos 108), "RELATOR:".
2. **EMENTA**, em maiúsculas e em itens numerados que seguem uma ordem: "1- ICMS. 2- AÇÃO FISCAL. 3- (o tema). 4- (a
   tese). 5- RECURSO DE OFÍCIO CONHECIDO E IMPROVIDO. 6- IMPROCEDENTE. 7- DECISÃO UNÂNIME." De 230 a 899 caracteres,
   387 na mediana.
3. **RELATÓRIO**, com a acusação, a defesa, a decisão da Auditoria Tributária e o parecer da Representação Fiscal.
4. **VOTO** (e, em 3, o voto divergente ou vencido).
5. **ACÓRDÃO:** "Vistos, relatados e discutidos os autos (…), acordam os membros da 1ª Câmara do Conselho de Recursos
   Fiscais, por unanimidade, em conhecer o recurso de ofício e dar-lhe provimento, para reformar a decisão de Primeira
   Instância e julgar parcialmente procedente a ação fiscal que deu origem ao presente processo, nos termos do voto
   (…), que passa a fazer parte deste julgado."
6. **"Participaram do julgamento os Conselheiros:"**, o local e a data ("Sala de reunião do Pleno…, em Manaus, 28 de
   Abril de 2021.") e as assinaturas.

Conferido nos 108: as quatro seções na ordem EMENTA, RELATÓRIO, VOTO e ACÓRDÃO; o número e o processo iguais aos da
lista; e a data da sessão igual à da lista nos 105 em que o programa a leu. Num dos 108 (o 27/2024 do Pleno) a fonte
repetiu o voto no lugar da decisão, e não há o "acordam os membros": o resultado desse sai da ementa.

**O texto inteiro, limpo,** tem 9.782 caracteres na mediana, 22.234 no p90 e no máximo 29.438.

### 5.2 A leitura do PDF

- **A letra C parte as palavras.** O gerador do PDF deixa um vão depois do "C", que os leitores tomam por espaço:
  "DEC RETO", "C UMULATIVIDADE", "C onselho". Acontece em todos os 93 PDFs medidos, 1.238 vezes. O modo `-layout`, o do
  `kit::pdf`, é o pior; o modo `-raw` acerta a maior parte, mas ainda erra em 51 de 67.
- **A distância separa os dois casos sem sobreposição:** dividido pelo vão comum da mesma linha, o vão falso fica
  abaixo de 0,6 e o espaço de verdade ("LC 19/97", "SELIC para") em 0,8 ou mais. Daí o limite de 0,7 da D-CRFAM-8. Com
  ele, a ementa do PDF fica igual à da lista em 81 dos 108; nos outros 27, em 20 a diferença é pequena e em 7 a ementa do
  PDF foi mesmo redigida de outro jeito.
- **A assinatura digital é escrita na vertical, na margem,** e entra no meio das frases em qualquer modo de texto. Sai
  pela posição (D-CRFAM-8): 1.758 linhas nos 108.
- **O rodapé mudou no fim de 2024:** além do endereço, passou a ter as redes sociais, "A autenticidade deste documento
  pode ser conferida no site https://edoc…", o código verificador e o CRC.

### 5.3 O que o resultado quer dizer

Quando o recurso é conhecido, a decisão diz o que ficou da cobrança. Nos 107 textos em que o padrão casou:

| Tipo do recurso | Provido | Negado | Não conhecido |
| --- | --- | --- | --- |
| Voluntário | cancelada 6, em parte 4, anulada 4, restituição 2 | mantida 18, restituição negada 1 | — |
| De ofício | cancelada 4, mantida 3, em parte 2, anulada 2, decisão anterior nula 2 | cancelada 7, anulada 2, restituição 5 | 1 |
| Revisão de ofício | cancelada 6, anulada 3, em parte 2, restituição 4, decisão anterior nula 1 | — | 1 |
| Revista | anulada 1 | mantida 1 | 17 |
| Extraordinário | — | — | 5 |
| Voluntário e de ofício | em parte 2 | anulada 1 | — |

- **O mesmo "provido" tem resultados opostos.** O recurso de ofício é o da 1ª instância contra a própria decisão, que
  tinha favorecido o contribuinte; mesmo assim, provido, ele cancelou a cobrança em 4 casos e a manteve em 3.
- **A revisão de ofício é pedida pelo próprio Estado:** a procuradoria da dívida ativa (PRODACE/PGE) em 10 dos 17 lidos e
  a Secretaria Executiva da Receita em 6. O regimento (art. 69) a prevê para corrigir a irregularidade que geraria
  controvérsia na execução. Por isso, dos 16 providos, 11 favorecem o contribuinte por inteiro ou em parte na cobrança
  e 4 concedem a restituição.
- **A ementa concorda com a decisão nos 107.** Nas 882 ementas da lista, o resultado está escrito em 742 (improcedente
  266, procedente 228, nulidade 141, parcialmente procedente 107); das outras 140, 73 dizem "não conhecido", 66 estão
  cortadas em 600 caracteres e 1 não diz.

### 5.4 Os PDFs que são imagem

São 10 dos 118: 5 dos 14 do Pleno de 2022 (os nº 16 a 19 e o 21), 1 dos 7 de 2020, o único da 2ª Câmara de
2021 e 3 avulsos, da 2ª Câmara de 2022, da 2ª Câmara de 2023 e do Pleno de 2024. Nos 83 sorteados dos outros grupos não
apareceu nenhum. **A estimativa é de 10 a 40 em 882.** A coleta os reconhece porque o PDF devolve menos de 300
caracteres além da assinatura. As 10 ementas estão inteiras na lista, com o resultado em 4 e "não conhecido" nas outras
6.

### 5.5 Dados pessoais

- **A interessada:** 798 das 882 entradas trazem no nome uma marca de empresa. As outras 84 têm 74 nomes diferentes,
  cerca de 60 deles de pessoas físicas; o resto parece firma individual.
- **CPF** em 6 dos 108 textos, no relatório. CNPJ em 9. Advogado com OAB em 1.
- **Nenhum dado de saúde** nos 108.
- Os conselheiros e o representante fiscal aparecem só nas assinaturas e na lista de participantes, que saem
  (D-CRFAM-7); o relator fica no cabeçalho.
- **Os nomes saem do texto gravado** (D-CRFAM-10): o que a rodada tirou e o que escapa estão no §10.

## 6. Consultas

### 6.1 O acervo

O Diário numera as edições por ano: 172 em 2020, 290 em 2021, 275 em 2022, 323 em 2023, 343 em 2024, 405 em 2025 e 460
em 2026 (até 23/12), 2.268 no total. As consultas de 2020 em diante estão em 65 delas, várias por edição (35 na de
07/04/2022).

| Ano do número | Consultas achadas | Maior número | Não achadas | Com resposta | Rejeitadas no fecho |
| --- | ---: | ---: | --- | ---: | ---: |
| 2020 | 26 | 28 | 12 e 27 | 14 | 12 |
| 2021 | 6 | 7 | 4 | 1 | 5 |
| 2022 | 80 | 80 | — | 30 | 50 |
| 2023 | 45 | 46 | 37 | 27 | 18 |
| 2024 | 36 | 36 | — | 20 | 16 |
| 2025 | 28 | 30 | 1 e 19 | 8 | 20 |
| 2026 | 9 | 36 | 27 números | 9 | 0 |
| **Total** | **230** | | | **109** | **121** |

- **A busca é confiável.** Além das duas da D-AMCON-2, foram testadas "Consulta formulada" e "DETRI": trouxeram mais
  46 edições, nenhuma com consulta. Das 54 sorteadas fora de todas as buscas, 40 delas de 2026, nenhuma tinha.
- **Em 2026 a consulta mudou de mão:** só 9 das 36 foram publicadas até 22/12, todas do DETRI e todas com resposta. As
  outras 27 podem ainda sair ou não ter sido publicadas; não há como saber de fora.
- **Da assinatura à publicação vão 28 dias na mediana** e 108 no p90.
- Outras 13 consultas de 2018 e 2019 saíram no Diário depois de 2020; ficam fora pelo corte.

### 6.2 O documento

"CONSULTA Nº: 021/2024-AT", o processo, o interessado, o CNPJ, a inscrição e às vezes o endereço; EMENTA, em itens
numerados como a do CRF; RELATÓRIO, com a pergunta; RESPOSTA À CONSULTA; o encerramento, "Na forma da Lei, dê-se
ciência ao interessado e arquive-se o presente processo." ou outra frase do gênero; o local e a data; e quem assina.

- **O cabeçalho tem poucas variantes:** "CONSULTA Nº: 9/9999-AT" em 4 de cada 5, "CONSULTA: 9/9999-AT", "CONSULTA
  9/9999-AT", "CONSULTA Nº: 9/9999 – DETRI/SEFAZ" e, em 6, o número em outra linha, porque o cabeçalho é uma tabela.
- **Tamanho** (as 109 com resposta): 8.592 caracteres na mediana, de 3.545 a 35.235, com 17.173 no p90.
- **Tributo na ementa:** ICMS em 203 das 230, a taxa em 5, o FTI em 4 e o ITCMD em 2.

### 6.3 O recorte

O Diário é impresso em duas colunas, e a consulta passa de uma para a outra e de uma página para a outra.

- **O modo comum do `pdftotext` troca a ordem** em parte das páginas: só 182 de 225 consultas saem com a ementa, o
  relatório, a resposta e o fecho na ordem certa.
- **Lendo coluna por coluna, pela posição das palavras, são 227 de 233** (com as repetidas). As 6 que sobram estão
  inteiras: 3 não têm o rótulo "RELATÓRIO" e 3 usam outro no lugar de "RESPOSTA À CONSULTA".
- **O leitor é o do kit:** o `kit::pdf::texto_em_duas_colunas` chega a 218 de 225. Falha numa edição (a de 08/06/2022,
  id 1559), em que o poppler junta as duas colunas num bloco só, e o `texto_em_faixas`, que trata a linha, pode
  resolver. Uma edição (id 1108) está em uma coluna só e precisa do modo comum. A escolha tem de ser por página, e é a
  parte a testar primeiro na implementação.
- **O fim de cada consulta** é a linha "Auditoria Tributária, em Manaus, 9 de julho de 2020" ou "Departamento de
  Tributação - DETRI, em Manaus, …": achada em todas as 230. Nenhuma traz o cabeçalho de outro ato do
  Diário.

### 6.4 Respondida ou rejeitada

A lei (LC nº 19/97, art. 276) manda rejeitar a consulta sobre "disposição claramente expressa na legislação". A
Auditoria Tributária usou muito essa regra. A ementa e o fecho nem sempre concordam:

| Ementa | Fecho | Consultas | O que é |
| --- | --- | ---: | --- |
| não fala em rejeição | responde | 58 | resposta comum |
| diz "rejeitada" ou "não respondida" | responde | 51 | aponta a norma e diz como se aplica, sem rejeitar no fim |
| diz "rejeitada" ou "não respondida" | rejeita | 107 | "rejeito a Inicial (…), deixando de responder" |
| não fala em rejeição | rejeita | 14 | a ementa foi impressa cortada ou não traz a recusa |

Das 121 com o fecho de rejeição, 57 só citam as normas do próprio rito (falta da taxa, pergunta genérica, falta de fato
concreto) e 64 citam outras, muitas vezes com a explicação da regra antes da recusa. É a zona cinzenta da D-AMCON-3.

### 6.5 Dados pessoais

Ao contrário de GO, do MT e do PI, **o Amazonas não esconde o consulente:** o nome está nas 230, o CNPJ no cabeçalho de
225 e o endereço em cerca de metade. No corpo, o nome se repete em 21 e há CPF em 4. A maioria é de empresas.

## 7. Encaixe no Auli

- **Dois coletores novos na `am`,** fora do `all`: `auli-scraper-am acordaos` e, no 2º PR, `auli-scraper-am consultas`,
  com um `.md` por documento em `data/am/docs/<coleção>/`. Sem `Kind` novo.
- **O que o kit não tem:** a leitura com a junta das palavras partidas (D-CRFAM-8). O `kit::pdf` já roda o
  `-bbox-layout` e lê as coordenadas; falta a função que monta as linhas e olha o vão. Pode ficar no coletor da `am` até
  outro estado precisar.
- **Registry, prompts, aba e MCP** como o TAT/MS e a GEOT/GO; o `entities.ts` regerado; no `indice.rs`, só os casos de
  teste `Acórdão CRF/AM 1ª Câmara nº 68/2026` → (2026, 68) e `Consulta AT nº 21/2024` → (2024, 21).
- **Sinopse por LLM** só nas consultas (109).
- **Pipeline:** `auli-scraper-am acordaos` → `scripts/build-packs.sh am acordaos` → restart e deploy.

## 8. Plano

1. **PR do `auli-scraper-am acordaos`** (D-CRFAM-1..12): a lista, o leitor do PDF, o resultado, o texto e os PDFs que
   são imagem, com o registry, o prompt, a aba e o MCP. Testes com acórdãos reais pequenos, com nomes e números trocados
   por fictícios, e os defeitos reintroduzidos de propósito.
2. **Validação sem rede** sobre os 118 PDFs e as 9 páginas da lista deste estudo: 108 textos com as quatro seções, 107
   ou mais resultados lidos, 10 pela lista, e a rodada seguinte sem gravar nada.
3. **1ª coleta** com o AuliBot (~35 min), o pack, o restart e o deploy pelo mantenedor, e os manuais.
4. **PR do `auli-scraper-am consultas`** (D-AMCON-1..9), se o mantenedor confirmar a D-AMCON-3 e a D-AMCON-7: validação
   sobre as edições já baixadas (230 recortadas, 109 gravadas).

## 9. Riscos e pendências

- **O AuliBot não foi testado** no CRF nem no Diário. O coletor da `am` já o usa em `www.sefaz.am.gov.br`, que é outro
  endereço.
- **A amostra dos acórdãos é de 13%.** O padrão da decisão falhou em 1 de 108; na coleta inteira podem aparecer outras
  redações. O resumo sem o padrão repete a decisão, sem traduzir.
- **A ementa cortada:** em 81 das 882 a lista traz só os primeiros 600 caracteres. Se um PDF em imagem cair numa delas, o
  acórdão entra com a ementa incompleta e o aviso.
- **O PDF novo de um acórdão já gravado não é relido,** como em toda a frota.
- **As consultas dependem da busca do Diário,** que leva 7 a 8 s por página e pode mudar. A guarda é a numeração: um
  número acima do maior conhecido, com buracos antes dele, aparece no aviso da rodada.
- **A classificação das consultas pelo fecho** é uma regra de texto: as 14 e as 51 do §6.4 têm de ser conferidas a olho
  na 1ª coleta.

## 10. Implementação (25/12/2026)

**O que foi feito:** `auli-scraper-am acordaos` (`src/acordaos.rs`, fora do `all`), com as decisões D-CRFAM-1..12, e o prompt
`config/prompts/am-acordaos.txt`. Está no worktree dos novos estados, sem commit nem PR. As consultas (D-AMCON-1..9) ficam
para depois. O `ureq` completou o TLS com o CRF, a lista e um PDF, com um nome de cliente genérico; o AuliBot segue sem
teste neste endereço.

**A rodada sem rede,** sobre as 9 páginas da lista e 178 PDFs: os 118 deste estudo e mais 60, sorteados entre os que ele não
tinha visto e baixados para esta conferência.

| | Dos 118 | Dos 60 novos | Total |
| --- | ---: | ---: | ---: |
| Lidos com texto | 108 | 59 | 167 |
| PDF em imagem, com a ementa da lista | 10 | 1 | 11 |
| Fora por não ter as marcas do acórdão | 0 | 0 | 0 |

- **O resultado saiu nos 178.** Nos 167 textos: cobrança cancelada em 41, mantida em 37, mantida em parte em 18, anulada em
  21; restituição concedida em 15, em parte em 2, negada em 2; recurso não conhecido em 27; e 4 com as palavras da decisão,
  que anulou a da 1ª instância ou um acórdão anterior. Só o 27/2024 do Pleno o tirou da ementa, e em nenhum a ementa
  contradisse a decisão.
- **O texto foi comparado com o original** nos 167, do relatório à decisão, por contagem de letras. Em 107 dos 108 da
  amostra é igual à leitura do estudo, fora os CPFs; no outro (o 27/2024 do Pleno) a diferença são as assinaturas. Nos 59
  novos, contra o `pdftotext -raw`, nada no corpo falta no PDF, e o que sobra no PDF tem o tamanho das assinaturas da
  margem, que não foram conferidas uma a uma. A ordem muda só nas chamadas das notas e nos marcadores de lista.
- **Os outros 704 números da lista** não têm PDF baixado, e a rodada os tratou como imagem, para exercitar a lista inteira.
- **A segunda rodada não gravou nada.**

**O que mudou em relação ao estudo:**

1. **O rodapé sai pela posição, e não pelas palavras.** A lista de palavras deixava passar o "Manaus-AM" sozinho do rodapé
   de 2026: 96 linhas no meio de 16 textos. Nos 178 PDFs, o texto vai até 0,845 da altura da página e o rodapé começa em
   0,890.
2. **A assinatura sai pela altura da linha,** e não pela faixa da direita.
3. **A palavra partida** só resta no 1/2026 do Pleno, que compara três acórdãos numa tabela de quatro colunas com letras
   espaçadas. A tabela inteira sai com as colunas misturadas, linha a linha.
4. **O número que não confere** tira o acórdão da rodada, com o motivo, em vez de pará-la. A rodada para, sem gravar, se
   mais de 2% da lista (17 acórdãos) ficarem de fora.
5. **Os PDFs em imagem** são menos do que a amostra sugeria: 1 em 60 dos novos. A estimativa passa a ~25 em 882, ainda
   dentro dos 10 a 40 do §5.4.
6. **O voto pode contradizer a decisão:** no 39/2022 da 1ª Câmara, o voto conclui "julgando procedente o AINF" e a decisão
   julga improcedente, como a ementa. Vale a decisão, e o prompt avisa.

**Guardas:** param sem gravar nada a lista com menos de 850 acórdãos, sem um ano, com uma linha repetida ou com total que não
bate; mais de 2% da lista de fora; e mais de 10% em imagem, sinal de que o `pdftotext` deixou de ler. Ficam de fora, com o
motivo, o PDF que não se lê, a linha da lista fora do formato e o número que está em duas linhas. Depois de 5 PDFs seguidos
que não baixam, a rodada grava os já lidos e termina em erro; o que não baixou volta na seguinte.

**Revisão independente (26/12/2026).** Rodada de novo numa cópia: os 882 `.md` saíram iguais aos da implementação. A decisão
dos 167 textos foi lida por outro programa e comparada com a linha do resultado, e os 882 finais de ementa também. O que se
corrigiu:

1. **Um resultado estava ao contrário:** a decisão do 28/2024 da 2ª Câmara julga "nulo, sem prejuízo do refazimento da ação
   fiscal", e a linha dizia "sem refazimento". Os outros 166 conferem.
2. **Frases que a amostra não tem davam resultado errado:** "reformar a decisão que julgou procedente a ação fiscal e
   cancelar o AINF" virava "cobrança mantida"; "julgar improcedente a preliminar" (ou "o recurso") virava "cobrança
   cancelada"; "procedente, em parte", "parcialmente nula" e dois resultados na mesma decisão ficavam com um só. Agora saem
   certas ou ficam com as palavras da decisão, com um aviso na rodada. Os 882 resultados lidos das ementas não mudaram.
3. **A rodada parava por pouco:** um número mal digitado ou repetido na fonte, ou um campo nulo, barrava a lista inteira; e 5
   PDFs quebrados na fonte barrariam os novos para sempre.
4. **O cache guardava o que não presta:** o XHTML pela metade de uma rodada interrompida, o PDF cortado perto do fim (que o
   `pdftotext` aceita sem erro) e o PDF que não se lê.

**Os nomes (D-CRFAM-10).** As 882 entradas têm 372 interessadas diferentes; 96 não têm LTDA, S/A, EIRELI nem CIA no nome.
Procuradas todas em todos os 882 textos gravados (os 178 de PDF baixado e 704 montados sobre um modelo, com o nome
verdadeiro da parte), 83 não aparecem mais em nenhum. As outras 13 são empresas com outra palavra de empresa no nome, e
ficam no meio do texto; duas são firmas com as iniciais ou o sobrenome do dono. Nos 178 houve 26 trocas de nome, em 15
textos, 7 de CPF e 5 de placa. Quinze corpos foram lidos a olho, quase inteiros, e os nomes próprios que sobram nos 178
foram listados: são de conselheiros, julgadores, procuradores, auditores e ministros.

- **O que escapa:** a firma com o nome ou as iniciais do dono e uma palavra de empresa, no meio do texto ("FULANA DE TAL
  EIRELI"; 3 em 178); o RENAVAM (3 textos) e o chassi (1); o e-mail funcional de um auditor (1); o endereço do imóvel doado
  (1).
- **O que sai a mais:** 3 servidores cujo cargo não está ao lado do nome.

**Testes:** 32, com dois PDFs reais reduzidos, de nomes e números fictícios. Sobre o código revisado foram reintroduzidos 65
defeitos de propósito: 33 dos da implementação (os outros eram da máscara do CPF, que agora é a do kit) e 32 da revisão.
Todos são pegos, 3 deles só depois de um caso novo. `clippy`, `rustfmt` e a guarda da fronteira do kit sem avisos.

**A 1ª coleta (26/12/2026):** 891 pedidos e **882 documentos, nenhum de fora**: 847 com o texto do PDF e 35 de PDF em imagem,
só com a ementa da lista (em 3 deles ela vem cortada, e não há resultado). O cache, o XHTML do `pdftotext`, tem 228 MB.

**A conferência da coleta inteira (26/12/2026):** foram lidas as 131 formas diferentes da decisão, que cobrem os 846 acórdãos que
a trazem, e o resultado foi comparado com a ementa e com a conclusão do voto. O que mudou, em 12 documentos:

1. **Um resultado estava errado por um erro da fonte:** no 27/2024 da 1ª Câmara, a decisão diz "julgar procedente a ação
   fiscal", mas o voto, unânime, e a ementa dizem improcedente (a cobrança era em duplicidade). Quando a ementa diz outro
   resultado, o resumo agora repete a decisão, sem traduzir. O outro caso é o 61/2022 da 1ª Câmara, em que o erro é da ementa.
2. **Mais duas decisões traduzidas:** "julgar em Instância Única pela improcedência da ação fiscal" (2/2025 do Pleno) e "julgar
   o AINF Nulo, com a possibilidade de refazimento" (16/2023 da 2ª Câmara).
3. **Os nomes:** saem também o espólio, o falecido, a cedente, a viúva, os herdeiros, os doadores e o representante que o texto
   nomeia sem tratamento, em 8 documentos, metade deles de ITCMD. São 210 trocas, em 87 documentos.

| Resultado | Acórdãos |
| --- | ---: |
| Cobrança cancelada / mantida / mantida em parte | 265 / 193 / 109 |
| Cobrança anulada: sem dizer do refazimento / com ele / sem ele | 93 / 32 / 22 |
| Restituição concedida / em parte / negada | 49 / 8 / 15 |
| Recurso não conhecido | 83 |
| Com as palavras da decisão (8 anulam a decisão anterior ou não dizem o resultado; 2 em que a ementa a desmente) | 10 |
| PDF em imagem com a ementa cortada, sem resultado | 3 |

**O que escapa ou sai a mais:** em 2 textos, "o Inventário do Estoque Inicial e Final" perde "Estoque Inicial e Final", que o kit
toma por uma pessoa; seis servidores e uma conselheira, quase todos tratados por "Sr." ou "Sra.", saem; fica o e-mail funcional de um
auditor (1).

**Testes:** mais 2, e 16 defeitos reintroduzidos de propósito, todos pegos.

## 11. Achados laterais (fora do escopo)

- **As decisões da 1ª instância** (Auditoria Tributária) saem no mesmo Diário, só com a ementa ("ACÓRDÃO:
  000.042/2026-3ªT"). São muitas e repetem temas do CRF.
- **O regimento do CRF prevê súmulas** (o Pleno as aprova), mas nenhuma está publicada na página do Conselho e nenhum
  dos 108 textos cita uma.
- **O sistema legado do CRF** tem os acórdãos de antes de 2020, para o caso de o corte mudar.
- **A busca por processo do CRF** (`/crf/`) não foi usada: pede o número do processo.
