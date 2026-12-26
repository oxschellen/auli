# ESTUDO — Pareceres da UNATRI e acórdãos do TARF do Piauí (coleções `consultas` e `acordaos` da entidade `pi`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, salvo a dos nomes
(D-TARFPI-8 e, nas consultas, a D-PICON-6), **aprovada em 25/12/2026**; o mantenedor pediu para seguir sem perguntas, e a
implementação as adota até ele revisar. O código está pronto, revisado por outro agente e validado sem rede (§10); nada
foi coletado.
**Órgãos:** o TARF (Tribunal Administrativo de Recursos Fiscais) da Secretaria da Fazenda do Piauí julga em 2ª instância
os autos de infração, em duas Câmaras Recursais e no Tribunal Pleno. A 1ª instância é o Corpo de Julgadores (COJUL). Faz
no PI o papel do TARF no RS e no DF, do TAT em SC e no MS, do CCRF no PR, do TIT em SP, do CCMG em MG, do TATE em PE, do
CCMT em MT, do CERF no ES e do CONSEF na BA. Em 8 dos 76 textos lidos ele aparece também como "Conselho de Contribuintes
do Estado do Piauí", quase sempre quando a 1ª instância recorre de ofício. As consultas dos contribuintes são respondidas
em pareceres da UNATRI, a unidade de administração tributária ("PARECER SEFAZ-PI/SUPREC/UNATRI/GETRI Nº 263/2023").
**Hoje a `pi` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** 230 requisições em 24 e 25/12/2026 ao `portaldalegislacao.sefaz.pi.gov.br`, com um nome de cliente
genérico (`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas, e 1 aperto de mão TLS para ver a cadeia; todas
responderam 200. Outras cerca de 40 são da triagem de 24/12. A lista de 2020 em diante foi lida inteira: os 2.177
acórdãos e os 82 pareceres, com a ementa de cada um. Os 82 pareceres foram todos baixados e lidos por um programa que
procura os marcadores do §4.3; a olho, 1 inteiro e 3 em parte. Dos acórdãos foram baixados 101 PDFs: 63
sorteados (3 por ano em cada Câmara e no Pleno), os 27 que pareciam estranhos na lista e 11 de números repetidos.
Desses, 76 têm texto e 25 são imagem; as contagens "de 73" deixam de fora 3 cópias, baixadas no fim só para comparar. O AuliBot não foi testado
neste endereço, porque o UA dele leva um e-mail que a sessão do Claude não envia; o coletor da `pi` já o usa nas FAQs,
em outro endereço da SEFAZ. Nada foi gravado em `data/`.

> **TL;DR: uma busca só, aberta, dá os dois acervos: 2.177 entradas de acórdão, com o inteiro teor, e 82 pareceres. Os
> acórdãos valem o trabalho; os pareceres são poucos e param em janeiro de 2025.**
>
> - **A lista inteira sai em 25 requisições** (~8 MB): a busca do Portal da Legislação mostra até 200 resultados por
>   pedido, e cada um traz o número, a data, a ementa e o link do PDF. Sem login, sem desafio, cadeia TLS completa.
> - **Acórdãos: 2.149 diferentes, de janeiro de 2020 a 03/12/2026.** São 82% dos números; o resto não está no portal.
>   Em 2026 só a metade está lá.
> - **O resultado sobre a cobrança está escrito na ementa em 89%:** "considerar o Auto de Infração IMPROCEDENTE". Não é
>   preciso traduzir "provido" (D-TARFPI-6).
> - **O PDF é muito regular:** nos 73 com texto, a ementa, o relatório e a decisão estão sempre no mesmo lugar. Só 25 dos
>   2.157 arquivos são imagem, e 20 entradas não têm arquivo: esses entram com a ementa da lista (D-TARFPI-9).
> - **As assinaturas digitais mostram o CPF dos conselheiros** (13 de 73). Elas ficam fora do trecho
>   gravado.
> - **O nome da parte está no título, no texto e no endereço do PDF.** Em cerca de 280 entradas (13%) é o nome de uma
>   pessoa. Pela D-TARFPI-8 (a regra do DF, aprovada), o nome da parte não é gravado, e o link desses acórdãos é a busca.
> - **Pareceres: o consulente já vem escondido**, mas escapou em 2 de 82 (D-PICON-6).
> - **A 1ª coleta leva ~75 min**, quase tudo nos PDFs dos acórdãos (~2,5 GB, estimativa).

## 1. Decisões (propostas)

"Medição" quer dizer que a proposta saiu dos números do estudo; "precedente", que repete uma decisão já tomada em outro
estado; "a decidir", que a escolha é do mantenedor.

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-TARFPI-1** | **Os acórdãos do TARF/PI de 2020 em diante entram na coleção `acordaos` da `pi`**, no mesmo PR das consultas, porque a fonte e o leitor da lista são os mesmos. São 2.149. Os 866 de 2017 a 2019 ficam de fora, como o corte de 2020 dos outros tribunais. Vale o ano do número, não o da data. | precedente |
| **D-TARFPI-2** | **Fonte = a busca do Portal da Legislação**, um `GET` por janela de 4 meses: `https://portaldalegislacao.sefaz.pi.gov.br/vivisimo/cgi-bin/query-meta?v:project=Legislacao&num=200&render.list-show=200&query=tipo:Acórdão AND data_publicacao:[2020-01-01..2020-04-30]` (codificado). A janela que diz ter mais resultados do que mostra é partida ao meio (só a de janeiro a abril de 2023, com 211). Todas as janelas vão à rede em toda rodada. A API JSON do portal pede credencial (401): **não é usada**. | medição |
| **D-TARFPI-3** | **Identidade = (número, ano) da linha "ACÓRDÃO Nº 159/2020" do PDF**, conferida com o título da lista. Se divergem, vale o do PDF, com aviso (1 em 76: a lista diz 346/2023 e o PDF é o 405/2023). A exceção, posta na implementação: o número do PDF que já é, na lista, de outro julgamento, ou é de antes de 2020, é erro do PDF, e vale o da lista. Dois arquivos com o mesmo número e o mesmo auto de infração (ou a mesma parte, quando falta o texto de um) são cópias: fica o que tem o número certo também na lista, depois o que tem texto, depois o que tem arquivo e, no empate, o da pasta de menor número. Sem PDF legível, vale o título da lista, que escreve o ano com 2 dígitos em 2 casos. | medição |
| **D-TARFPI-4** | **Título `Acórdão TARF/PI nº 159/2020`**, sem zeros à esquerda e sem o nome da parte, que a lista põe no título. O "/PI" separa do TARF do RS e do DF. **Quando o tribunal dá o mesmo número a dois julgamentos diferentes, entram os dois**, e o de data mais nova leva o órgão: `Acórdão TARF/PI nº 213/2024 (Tribunal Pleno)`. É o único caso. O `indice.rs` já lê (2020, 159) e (2024, 213), pela leitura do código; ganha os dois casos de teste. | medição, precedente |
| **D-TARFPI-5** | **Entram todos os tipos:** recurso voluntário, de ofício, os dois juntos e de revista. O tipo, o órgão, a data da sessão e a votação vão para o resumo. **Quem recorre não vai** (corrigido na revisão): o campo "RECORRENTE" erra em todos os tipos. 5 de 85 recursos voluntários têm nele a Fazenda, 4 de 4 recursos de ofício, a empresa, e nos 5 recursos de revista dos textos lidos que o dão à Fazenda o relatório mostra que quem recorreu foi o contribuinte. | medição |
| **D-TARFPI-6** | **Resultado por extenso, sobre a cobrança, só quando o texto fala do auto:** "considerar o Auto de Infração PROCEDENTE" vira "cobrança mantida"; "PROCEDENTE EM PARTE", "cobrança mantida em parte"; "IMPROCEDENTE", "cobrança cancelada"; "NULO", "cobrança anulada". Lê-se primeiro a ementa (1.941 de 2.177, 89%) e, se ela não diz, o parágrafo da DECISÃO. Sem isso, o resumo começa por "Decisão:" e repete as palavras do tribunal. "Provido" nunca é traduzido sozinho, e "anular a decisão de 1ª instância" não é resultado sobre a cobrança: o processo volta para novo julgamento. Quando o recurso desmente o resultado ("Recurso Voluntário não provido … Auto de Infração IMPROCEDENTE", 4 acórdãos) ou a ementa e a decisão dizem coisas diferentes, o texto original tem um erro: o resumo repete as palavras, sem traduzir. | medição, precedente |
| **D-TARFPI-7** | **Texto gravado:** `ementa` = os temas em maiúsculas, até o item "I.". `## resumo` = o resultado, o tipo do recurso, o órgão, a data da sessão, a votação e a ementa inteira, sem LLM. `## corpo` = da identificação do processo que vem antes de "ACÓRDÃO Nº" até a decisão: ementa, relatório, voto e o parágrafo da DECISÃO. Saem o cabeçalho e o número de cada página, "Participaram do julgamento…", o local e as assinaturas. A ementa vem da lista, que não traz o cabeçalho das páginas no meio dela; se ela não está dentro do texto do PDF (2 em 76: o de título errado da D-TARFPI-3 e uma cópia), vale a do PDF. | medição, precedente |
| **D-TARFPI-8** | **Os nomes das partes não são gravados**, de pessoa ou de empresa: as linhas "RECORRENTE" e "RECORRIDA" dizem o papel ("o contribuinte", "a Fazenda Pública Estadual"), e o que vier com o nome (o advogado, o CNPJ, a inscrição, o endereço) sai junto. O nome de pessoa que a ementa e o texto repetem vira "[NOME OMITIDO]", a placa de um veículo, "[PLACA OMITIDA]", e o CPF, "[CPF omitido]". O nome de empresa no meio do texto fica, e o dos conselheiros, procuradores e auditores também. É a regra do DF (D-TARFDF-9), pelo módulo comum do kit. Quando a parte é uma pessoa ou o endereço do PDF traz o nome de uma pessoa da lista ("FULANO DE TAL LTDA" também), o `link` é a busca pelo número (D-TARFPI-10). | **aprovada pelo mantenedor em 25/12/2026** |
| **D-TARFPI-9** | **Os 25 arquivos em imagem e as 19 decisões sem arquivo entram só com a ementa e a data da lista**, com um aviso no corpo de que o inteiro teor não está em texto. É o que o SP TIT e o TATE/PE fazem com os escaneados. Não é preciso reconhecimento de texto (OCR). As 3 entradas sem ementa na lista têm PDF com texto (conferido na implementação), e a ementa sai dele. | medição, precedente |
| **D-TARFPI-10** | **`link` = o endereço do PDF que a lista dá**, que responde com o PDF, sem login. As decisões sem arquivo, e as que têm o nome de uma pessoa no endereço (D-TARFPI-8), levam à busca pelo número (`…/query-meta?v:project=Legislacao&query=tipo:Acórdão AND "294/2025"`, que deu 1 resultado no teste). O portal não tem página própria por documento. | medição |
| **D-TARFPI-11** | **O cache guarda o texto de cada PDF, pelo número da pasta** no endereço (`…/ARQUIVO_PRINCIPAL_LEGISLACAO/<pasta>/…`), que não se repete em 2.157 arquivos. A rodada de atualização lê a lista e só baixa as pastas novas. O PDF não é guardado: seriam ~2,5 GB. | medição |
| **D-TARFPI-12** | **Registry:** `tribunal = "TARF"`, `tribunal_nome = "Tribunal Administrativo de Recursos Fiscais do Estado do Piauí"`, `prompt_acordaos = "prompts/pi-acordaos.txt"` e `acordaos` em `collections`. O prompt explica o resultado (D-TARFPI-6), o outro nome do tribunal ("Conselho de Contribuintes"), o recurso de ofício (da decisão contra a Fazenda) e o de revista (de um acórdão das Câmaras), e diz que nem todos os números estão no portal. | precedente |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-PICON-1** | **Os 82 pareceres de 2022 a 2025 entram na coleção `consultas` da `pi`**, no PR dos acórdãos. É tudo o que o portal tem de 2020 em diante. A favor: o texto é completo e responde a dúvidas do RICMS novo (Decreto nº 21.866/2023), e o custo é pequeno. Contra: a seleção é curta e não recebe nada desde 22/01/2025; a aba precisa dizer isso. Os 589 de 2001 a 2014 ficam de fora. | a decidir |
| **D-PICON-2** | **Fonte = a mesma busca**, uma requisição: `query=tipo:Consulta AND data_publicacao:[2020-01-01..<hoje>]`. Se passar de 200 resultados, parte a janela como a D-TARFPI-2. Vai à rede em toda rodada. | medição |
| **D-PICON-3** | **Identidade = (número, ano) da linha "PARECER SEFAZ-PI/SUPREC/UNATRI/GETRI Nº 263/2023"**, conferida com o título da lista ("Consulta n. 263/2023"). Os dois batem em 82 de 82, sem repetição. Se divergirem, o coletor avisa e não grava. | medição |
| **D-PICON-4** | **Título `Parecer UNATRI nº 263/2023`.** O texto se chama de parecer; "Consulta" é só o nome do tipo no portal. O `indice.rs` já lê (2023, 263), pela leitura do código; ganha o caso de teste. | precedente |
| **D-PICON-5** | **Texto gravado:** `ementa` = o "ASSUNTO:" (ou "ASSUNTOS:") da lista, sem o rótulo. `## resumo` = sinopse do LLM, como nas consultas dos outros estados. `## corpo` = da linha "PARECER … Nº" até "É o parecer" ("É a informação" em 1), presente em 82 de 82; sai o "À consideração superior" e o número da página. O texto não tem data nem assinatura. A data da lista não é gravada: 26 dos 28 de 2022 trazem 31/12/2022, que não é a data do parecer. | medição |
| **D-PICON-6** | **O consulente continua escondido.** O Estado já o troca por "acima qualificada" ou por "XXXX". Em 2 de 82 escaparam o nome e a inscrição estadual (CAGEP). O coletor troca por "XXXX" a inscrição (`19.000.000-0`) e o nome que vem ligado a ela ("empresa …, inscrita no CAGEP sob o nº …" e "(… – 19.000.000-0)"). O número do processo, que está em 2, sai também, como em Goiás (D-GOCON-7). CPF e CNPJ, nenhum; se aparecerem, também saem. O nome de pessoa que o texto apresente vira "[NOME OMITIDO]", pela mesma regra dos acórdãos (nenhum nos 82); o de empresa fica. | medição, precedente; os nomes de pessoas, **aprovada pelo mantenedor em 25/12/2026** |
| **D-PICON-7** | **`link` = o endereço do PDF** (`…/ARQUIVO_PRINCIPAL_LEGISLACAO/<pasta>/Consulta_n_<número>_<ano>.pdf`), que abre no navegador e não traz nome. | medição |
| **D-PICON-8** | **Registry:** `prompt_consultas = "prompts/pi-consultas.txt"`, `rotulo_consulta = "Parecer"` e `consultas` em `collections`. O prompt diz que são 82 pareceres de 2022 a janeiro de 2025, que só parte é publicada, que o parecer aplica a legislação da época, e que alguns declaram a consulta sem efeito por falta de requisito e dão só a orientação geral. | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Busca do Portal da Legislação** (`/vivisimo/cgi-bin/query-meta`) | 6.901 documentos de 16 tipos; 3.043 acórdãos (2017 a 2026) e 671 consultas (2001 a 2025), com a ementa e o link do PDF | **a fonte dos dois** |
| PDFs (`/Arquivos/ARQUIVOS_CHRONUS/ARQUIVO_PRINCIPAL_LEGISLACAO/<pasta>/…`) | o inteiro teor | **a fonte do texto** |
| API JSON do portal (`/legislacao/api/legislacoes`) | os mesmos documentos | **não usar:** responde 401 sem credencial, e a busca não precisa dela |
| Páginas do portal novo (`/inicio`, `/content`, `/search-results`) | a tela do site, que chama a API e mostra a busca acima numa moldura | só navegação; não há página por documento |
| Site antigo (`webas.sefaz.pi.gov.br/legislacao/`) | redireciona para o portal novo | descartado |

Entre os 16 tipos da busca não há súmulas do TARF, e nenhum dos 73 textos lidos cita uma.

## 3. Acesso

- Apache no servidor, um cookie de balanceamento (`PORTALLEGID`) que não é preciso devolver. Sem desafio, sem login. As
  páginas da lista (184 a 593 KB) levaram de 1,0 a 2,1 s; os PDFs, 0,9 s em média.
- TLS 1.3, cadeia completa: `*.sefaz.pi.gov.br` ← GlobalSign GCC R46 AlphaSSL CA 2025 ← GlobalSign Root R46, verificada
  sem ajuste. A raiz está no `webpki-roots` que a frota já usa.
- `robots.txt`: não existe; o endereço devolve a página inicial do site. De todo modo vale a regra geral D-FROTA-ROBOTS.
- **O teto é de 200 resultados por consulta**, mesmo paginando. Os parâmetros `num=200` e `render.list-show=200` juntos
  mostram os 200 numa página só; `num` sozinho não muda nada.

| Passo | Requisições | Tamanho | Tempo |
| --- | --- | --- | --- |
| Lista dos acórdãos (21 janelas, uma delas partida em 2) | 23 | 7,9 MB | ~1 min |
| Total do período, para conferir a soma (§8) | 1 | 0,2 MB | 2 s |
| Lista das consultas | 1 | 0,3 MB | 3 s |
| PDFs dos acórdãos | 2.157 | ~2,5 GB (estimativa) | ~70 min |
| PDFs dos pareceres | 82 | 11,2 MB | ~3 min |
| Rodada de atualização | 25 + as novidades | ~8 MB + as novidades | ~1 min |

O tamanho dos acórdãos é uma estimativa pelos 63 sorteados, com o peso de cada ano e órgão. A mediana é de 230 KB, mas
um em cada cinco ou seis passa de 2,5 MB, e o maior tem 19 MB para 6 páginas.

## 4. Consultas

### 4.1 O acervo

| Ano do número | Pareceres | Maior número |
| --- | --- | --- |
| 2020 e 2021 | 0 | |
| 2022 | 28 | 430 |
| 2023 | 26 | 372 |
| 2024 | 25 | 383 |
| 2025 | 3 | 4 |
| **Total** | **82** | |

- **É uma seleção.** A numeração é dos pareceres da unidade em geral, e só de 25 a 28 por ano estão no portal.
- **Parou em 22/01/2025**, com o parecer 4/2025. Nada de 2026.
- 52 trazem "Situação: VIGENTE" (os de 2024 e 2025 e parte dos outros); os outros 30 não trazem nada. Nenhum "REVOGADO".
- 2 pareceres respondem a um diretor da própria SEFAZ, e não a um contribuinte. Entram como os outros.

### 4.2 O documento

Todos os 82 são PDF com texto, gerados pelo mesmo programa, de 1 a 5 páginas (mediana 2) e de 3,7 mil a 24 mil caracteres
(mediana 8,7 mil). A ordem é sempre a mesma:

1. **"PARECER SEFAZ-PI/SUPREC/UNATRI/GETRI Nº 263/2023"**; em 1, a linha seguinte traz a referência do processo.
2. **"ASSUNTO:"**, com os temas, e **"CONCLUSÃO:"**, que quase nunca diz a resposta ("Na forma do parecer." em 63 dos 74
   que escrevem o rótulo em maiúsculas).
3. **O relato** ("A empresa acima qualificada… formula consulta sobre…"), as perguntas, a legislação transcrita, a análise
   e a resposta, em parágrafos separados por linha em branco.
4. **"É o parecer. À consideração superior."**, sem data, nome nem assinatura.

### 4.3 Os marcadores

| Marcador | Pareceres |
| --- | --- |
| Linha "PARECER … Nº n/aaaa", igual ao título da lista | 82 de 82 |
| "ASSUNTO:" 80, "ASSUNTOS:" 2 | 82 de 82 |
| "É o parecer" ou "É a informação" no fim | 82 de 82 |
| "CONCLUSÃO:" em maiúsculas | 74 de 82 |
| O assunto da lista está no PDF | 81 de 82 |

O assunto é genérico demais em 3 ("ICMS."): aí a sinopse carrega a busca. Em outros 3, a conclusão diz "Ausência de alguns
requisitos do Processo de Consulta" (a taxa não foi paga, por exemplo): o parecer declara a consulta sem efeito e, mesmo
assim, dá as normas gerais.

### 4.4 Dados pessoais

- **O consulente aparece como "acima qualificado(a)", "acima identificado(a)" ou parecido em 77 de 82**, e 27 têm trechos
  cobertos com "XXXX" ou "***" pela própria SEFAZ.
- **Escapou em 2:** o nome da empresa com a inscrição estadual, no meio do texto (D-PICON-6). Outros 2 citam empresas que
  não são o consulente (as associadas de uma entidade e uma empresa cindida), sem inscrição; ficam.
- **O número do processo** aparece em 2 (na referência de um, no relato do outro).
- Nenhum CPF, nenhum CNPJ, e nenhum nome de servidor no fim do texto.

## 5. Acórdãos

### 5.1 O acervo

| Ano do número | Entradas na lista | Números diferentes | Maior número | Faltam | Sem arquivo | Em imagem |
| --- | --- | --- | --- | --- | --- | --- |
| 2020 | 360 | 358 | 372 | 14 | — | — |
| 2021 | 217 | 216 | 346 | 130 | — | — |
| 2022 | 361 | 361 | 443 | 82 | — | — |
| 2023 | 474 | 471 | 480 | 9 | — | 1 |
| 2024 | 402 | 380 | 432 | 52 | 3 | 5 |
| 2025 | 259 | 258 | 340 | 82 | 15 | 12 |
| 2026 | 104 | 104 | 203 | 99 | 2 | 7 |
| **Total** | **2.177** | **2.148** | | **468** | **20** | **25** |

- **2.149 acórdãos:** os 2.148 números mais o segundo 213/2024 (§5.2).
- **A numeração falha em 18%.** As falhas vêm em blocos (em 2021 faltam todos do 35 ao 56), e em 2026 falta quase a
  metade. Não há como saber se foram publicados em outro lugar.
- **O maior número de 2025 deve ser erro de digitação:** depois do 295 só há o 340, de março. Sem ele, faltariam 38.
- **Publicação:** a "Data de Publicação" da lista é a data da sessão em 69 dos 73 textos; em 2 a diferença é de poucos
  dias e em outros 2 de meses (243 e 541 dias). O resumo leva a data da sessão, do PDF.
- **O portal recebe acórdãos antigos com atraso:** pela ordem das pastas, uns de 2024 entraram junto com os de
  2025. Por isso a rodada relê todas as janelas (D-TARFPI-2).
- **O órgão**, pelo começo do texto que a lista mostra: 1ª Câmara 1.057, 2ª Câmara 914, Pleno 159; 47 não dizem ali (os
  sem texto ou sem arquivo e uns poucos de outro formato).
- **O tipo**, do mesmo trecho: voluntário 1.771, de ofício 142, os dois 126, de revista 91; 47 sem tipo no trecho.

### 5.2 Os números repetidos

29 números aparecem duas vezes:

- **27 são da mesma parte.** Nos 3 pares desses que foram baixados, os dois PDFs têm o mesmo texto. Em 8 dos 27,
  a segunda cópia entrou com data de 2025.
- **1 é título errado na lista:** a entrada diz 346/2023 e traz a ementa do 346, mas o PDF é o 405/2023, que também está
  na lista com o título certo e o mesmo texto.
- **1 é do próprio tribunal:** o 213/2024 é de um julgamento da 2ª Câmara (14/05/2024) e de outro do Pleno (03/06/2024),
  com autos de infração e partes diferentes, e os dois PDFs dizem "ACÓRDÃO Nº 213/2024".

### 5.3 O documento

De 3 a 25 páginas nos 73 com texto (mediana 7) e de 5,2 mil a 59,5 mil caracteres (mediana 13 mil):

1. **Cabeçalho**, repetido em todas as páginas: "SECRETARIA DA FAZENDA", "TRIBUNAL ADMINISTRATIVO DE RECURSOS FISCAIS –
   TARF" e o órgão. Embaixo, só o número da página.
2. **Identificação:** o tipo e o número do recurso, "AUTO DE INFRAÇÃO:", "RECORRENTE:", "RECORRIDA:", "RELATOR:" e "Sessão
   realizada em 3 de novembro de 2026.".
3. **"ACÓRDÃO Nº 156/2026"** e a **"EMENTA:"**: os temas em maiúsculas e os itens "I. Recurso Voluntário conhecido e
   provido para modificar a Decisão de Primeira Instância e considerar o Auto de Infração IMPROCEDENTE." e "II. Decisão
   por unanimidade.".
4. **"RELATÓRIO"** e o **voto**, que muitas vezes é uma lista de parágrafos numerados.
5. **"DECISÃO"**, um parágrafo: "A Segunda Câmara Recursal do Tribunal Administrativo de Recursos Fiscais, em sessão
   realizada no dia…, decidiu, por unanimidade, pelo conhecimento e não provimento do Recurso…".
6. **"Participaram do julgamento os Conselheiros:…"**, o local e a data, e as assinaturas.

| Marcador, nos 73 com texto | Quantos |
| --- | --- |
| "ACÓRDÃO Nº n/aaaa" antes da ementa | 73 |
| "EMENTA", depois "RELATÓRIO" | 73 |
| "VOTO" depois do relatório | 72 |
| "DECISÃO" sozinha numa linha, uma vez só | 73 |
| "Participaram do julgamento" depois dela | 73 |
| Data da sessão no cabeçalho | 73 |

Cortado antes de "Participaram" e sem o cabeçalho das páginas, o corpo tem de 4,1 mil a 56,1 mil caracteres (mediana
10,9 mil). A ementa da lista tem de 154 a 3.322 caracteres (mediana 421).

**O que foge do padrão**, na lista inteira: 25 arquivos em imagem, sem nada ou só com a assinatura digital e o logotipo
em texto. E 1 PDF começa por uma página de formulário (o demonstrativo do débito e a ciência do contribuinte, com
assinaturas digitais) e traz o acórdão inteiro depois dela; por isso o corpo começa na identificação do processo, e não na
1ª página (D-TARFPI-7).

### 5.4 O que o resultado quer dizer

| O que a ementa diz do auto de infração | Entradas | O resumo diz |
| --- | --- | --- |
| PROCEDENTE | 729 | cobrança mantida |
| IMPROCEDENTE | 655 | cobrança cancelada |
| PROCEDENTE EM PARTE | 527 | cobrança mantida em parte |
| NULO | 30 | cobrança anulada |
| não diz | 236 | "Decisão:" e as palavras do tribunal |

- **"Provido" não serve:** nos recursos só de ofício, que sobem quando a 1ª instância decide contra a Fazenda, o auto
  termina improcedente em 83 dos 142 e procedente em 2. "Não provido" ali quer dizer que a cobrança **continua
  cancelada**.
- **Os 236 que não dizem** são de quatro tipos: o recurso não conhecido (82, dos quais 58 de revista no Pleno: "manter o
  teor do acórdão…"); a anulação, quase sempre da decisão de 1ª instância, que volta a ser julgada (59); o recurso
  provido ou não provido sem falar do auto (66: em 28 a impugnação fora do prazo, em 19 um pedido de restituição ou um
  parecer da UNATRI); e os demais, como o crédito extinto e a remessa a outro setor (29).
- **A redação varia.** Cerca de 14 dos 59 anulam o próprio auto com outras palavras ("declarado NULO por vício formal… o
  auto de infração", "a NULIDADE do auto de infração"). O coletor deve cobrir essas formas: o "NULO" passa de 30 para
  perto de 44.
- **A ementa e a decisão concordam:** nos 73 textos, dizem o mesmo resultado em 57, nenhuma diz em 13 e só a decisão diz
  em 2. O único desacordo é o do título errado (§5.2).
- **Votação** na ementa: unanimidade 2.050, maioria 112, voto de qualidade 6; 9 não dizem.

### 5.5 Dados pessoais

- **A parte** está no título da lista (sempre), no cabeçalho, às vezes no relatório e no voto (16 de 73) e no nome
  do arquivo. Pelo nome, cerca de 280 entradas são de pessoa ou firma individual sem sufixo de empresa (81 nomes
  diferentes); 272 delas têm arquivo, e 252 trazem o nome no endereço do PDF.
- **O CPF dos conselheiros e do procurador** aparece na assinatura digital em 13 dos 73 textos. Em 12 está sempre depois
  de "Participaram"; no outro está na página de formulário do §5.3. Nos dois casos, fora do que é gravado.
- **O CNPJ** da empresa aparece no corpo em 3 dos 73. Fica, como a inscrição estadual.
- **Saúde:** nenhuma das 2.174 ementas fala de deficiência ou doença, e nos 73 textos "deficiência" só fala da prova ou da
  defesa. Advogado aparece em 1.

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit.** O texto sai do `kit::pdf::extrair` (`pdftotext -layout`, poppler), que as
  FAQs do PI já usam. A lista é HTML, lida com a `scraper`, que o crate já tem.
- **Dois comandos novos no `auli-scraper-pi`**, `acordaos` e `consultas`, fora do `all`, com o leitor da busca em comum
  (janelas, teto de 200, campos do resultado).
- **Acórdãos:** `auli-scraper-pi acordaos` → `scripts/build-packs.sh pi acordaos`. O resumo sai pronto do coletor.
- **Consultas:** `auli-scraper-pi consultas` → `auli-collections pi sinopse` → `scripts/build-packs.sh pi consultas`.
- **Registry, prompts, abas e MCP** (D-TARFPI-12 e D-PICON-8); o `entities.ts` regerado; os títulos novos no teste do
  `indice.rs`.

## 7. Plano

1. **PR do `auli-scraper-pi`** com as duas coleções: a busca, a lista, a identidade, o resultado, o corte do texto, o
   registry, os prompts, as abas e o MCP. Testes com um resultado de busca e textos pequenos tirados dos documentos, com
   nomes e números trocados por fictícios; os defeitos reintroduzidos de propósito, um por regra.
2. **Validação sem rede** sobre a lista e os arquivos desta medição: 2.177 entradas, 2.149 identidades e 82 pareceres; os
   101 PDFs de acórdão e os 82 de parecer sem nenhum fora sem motivo; a rodada seguinte não grava nada.
3. **Depois do merge:** a 1ª coleta com o AuliBot (~75 min), a sinopse dos 82 pareceres, os packs, um restart e o deploy
   pelo mantenedor, e os manuais.

## 8. Riscos e pendências

- **A lista pode perder documentos calada.** A soma das janelas precisa bater com o total que a busca diz para o período
  inteiro (2.177 nos dois jeitos); se não bater, a rodada é erro. Uma janela com mais de 200 é partida, nunca cortada.
- **Só ~6% dos PDFs foram lidos** (139 de 2.157, com os 38 da implementação). A coleta inteira deve achar outros
  cabeçalhos e outras redações do resultado: dos 38 novos, 1 fugiu do padrão (§10). O PDF com texto, mas sem "EMENTA" ou sem "DECISÃO", fica de fora com o
  motivo, para ser visto.
- **Um PDF em imagem que ganhar texto depois**, ou uma decisão que ganhar o arquivo, não muda o `.md` já gravado, como em
  toda a frota. A rodada pode avisar; são 44 casos.
- **O AuliBot não foi testado neste endereço.** Se o site o recusar, a decisão volta ao mantenedor.
- **Os pareceres podem não crescer mais.** Se continuarem parados em 2027, vale rever se a aba ajuda.
- **O nome de pessoas** (D-TARFPI-8): a regra do kit não alcança quem o texto cita sem apresentar. Nos 110 textos sobrou 1
  pessoa, a de uma "procuração com poderes de gestão a …". A inscrição estadual e o endereço ao lado do nome omitido
  ficam no relatório (13 dos 16 documentos com nome omitido) e permitem achar quem é: o mantenedor pode querer tirá-los.

## 9. Achados laterais (fora do escopo)

- **A mesma busca tem os atos normativos:** 1.082 decretos, 839 atos normativos da UNATRI, 735 portarias, 171 leis,
  127 comunicados, 48 instruções normativas e 23 atos declaratórios. É um bom ponto de partida se um dia houver
  legislação do Piauí. O conteúdo deles não foi conferido.
- **O Guia prático da EFD e as regras de pós-validação** (3 documentos de cada) estão ali também, perto das FAQs atuais.
- **Acórdãos de 2017 a 2019** (866) e **consultas de 2001 a 2014** (589), para o caso de o corte de 2020 mudar.

## 10. Implementação (25/12/2026)

**O que foi feito**, no `auli-scraper-pi`, com dois comandos fora do `all`:

- `busca.rs`: a busca do portal, comum aos dois (janelas, partição por meses, leitura dos resultados, texto dos PDFs no
  cache pelo número da pasta).
- `acordaos.rs` (`auli-scraper-pi acordaos`): identidade, cópias, resultado, resumo e corpo.
- `consultas.rs` (`auli-scraper-pi consultas`): os pareceres, pendentes de sinopse.
- Os prompts `pi-acordaos.txt` e `pi-consultas.txt`.

Os números desta seção são de antes da 1ª coleta; os da coleta inteira estão no fim dela.

O `ureq` da frota completa o TLS do portal e recebe a busca e um PDF (2 pedidos, com o cliente genérico). A busca do
período inteiro diz 2.177, igual à soma das janelas. O AuliBot continua sem teste neste endereço.

**Validação sem rede**, com as 23 páginas de acórdãos e a de pareceres salvas, e o total do período:

| | Acórdãos | Pareceres |
| --- | --- | --- |
| Entradas na lista | 2.177 | 82 |
| Documentos | **2.149** | **82** |
| Fora | 0 | 0 |
| 2ª rodada | 0 novos | 0 novos |

- **PDFs de acórdão lidos: 139.** São os 101 da medição e 38 baixados na implementação (as 3 entradas sem ementa e 5
  sorteadas por ano), para testar o leitor em textos que ele não conhecia. 114 têm texto e 25 são imagem; tiradas as
  cópias, dão 110 documentos com o inteiro teor. Os outros 2.018 PDFs, não baixados, entraram no teste como se fossem
  imagem, para conferir a identidade e o resultado pela ementa da lista.
- **Os 110 corpos foram comparados com o PDF palavra a palavra:** a diferença é só o cabeçalho das páginas, o zero à
  esquerda do número e duas repetições de digitação. Nenhum tem CPF, assinatura, cabeçalho ou número de página.
- **Os 82 pareceres também:** a única diferença são os trechos cobertos da D-PICON-6, em 4.
- **Resultado:** cobrança mantida 724, cancelada 651, mantida em parte 524, anulada 40; 208 com "Decisão:" e as palavras
  do tribunal; 2 sem nada (a ementa não diz, e o PDF não foi baixado). Conferido com a classificação do §5.4, difere em
  22: 18 que ela não pegava ("IMPROCEDÊNTE", "anular o auto de infração") e 4 que a nova não deduz, como em "reformar a
  Decisão de Primeira Instância que considerou o Auto de Infração PROCEDENTE EM PARTE", que não diz o novo resultado.
  Depois da revisão: 723, 648, 524 e 40, com 212 em "Decisão:" (a diferença são os 4 da D-TARFPI-6 que se contradizem).

**O que mudou em relação ao estudo:**

- D-TARFPI-3 e D-TARFPI-5, como está no §1.
- **Os 38 textos novos trouxeram variações:** ",DECISÃO", com uma vírgula solta (o 38/2026, que ficava de fora),
  "EMENTA: EMENTA:" e "CONTRIBUINTE:" no lugar de "RECORRENTE:". O leitor aceita as três.
- **O limite de PDFs sem as marcas é de 5 em 100**, e não os 2 da BA: com 1 em 38 fora do padrão antes do ajuste, 2
  parariam a 1ª coleta à toa.
- **Os itens da ementa** às vezes não têm numeral, ou só a votação o tem; aí começam na frase do recurso.
- **A rodada avisa** quando um `.md` gravado só com a ementa já tem o texto no portal (§8).
- **Dois julgamentos com o mesmo número esperam** se o PDF de um deles não baixou, porque a ordem decide o título.

**Revisão independente (26/12/2026)**, sobre a mesma lista e os mesmos PDFs:

- **As 110 decisões com texto foram lidas ao lado do resultado:** todas concordam. Os 110 corpos foram comparados de novo
  com o PDF, palavra a palavra (203 mil): só faltam os nomes omitidos. Quinze textos foram lidos por inteiro: fora o
  caso do §8, só há nome de conselheiro e de auditor.
- **O resultado ficou mais estrito.** De 52 frases comuns em tribunais que a amostra não tem, o leitor errava cerca de 30 ("cassar a
  decisão que julgou o auto PROCEDENTE", "vencido o Conselheiro, que considerava o auto IMPROCEDENTE", "superada a nulidade
  do auto"). Agora só valem as formas conhecidas, e na dúvida ele cala; nenhum resultado certo se perdeu na lista.
- **Quem recorreu saiu do resumo** (D-TARFPI-5): os 5 "Recurso de Revista da Fazenda Pública Estadual" eram do
  contribuinte.
- **"Decisão:" começa no que o tribunal decidiu**, e não na tese do item I (6 acórdãos).
- **Nomes** (D-TARFPI-8): 466 acórdãos passaram a ter a busca por link, e 19 já a tinham, por não terem arquivo. São mais
  que as ~280 entradas de pessoa porque a firma com nome de pessoa ("FULANO DE TAL E CIA LTDA", "… EIRELI") e a empresa sem
  palavra de empresa também contam. Nos 110 textos, 16 documentos têm "[NOME OMITIDO]" (20 vezes). A procura de cada nome
  de pessoa da lista em todos os 2.149 documentos não achou nenhum, no texto nem no link; sobrou 1 pessoa que não é parte
  (§8). Os PDFs não baixados ainda não passaram pela regra.
- **PDF cortado no meio** é falha, e não vai para o cache: os 221 PDFs salvos acabam todos em `%%EOF`. A busca não pagina,
  e por isso não repete o defeito de Goiás; ainda assim, a rodada avisa se um PDF vier duas vezes na lista.

**Testes da implementação:** 40 novos (69 no crate), com 4 textos pequenos, de nomes e números fictícios. De 26 defeitos reintroduzidos,
os testes pegaram 23; por um dos outros 3 entrou um teste, e os outros 2 estavam em código que não fazia falta, e saiu. **Depois da revisão:** 77 no crate; dos 24 defeitos novos
reintroduzidos, os testes pegaram 21, e os outros 3 depois de reforçados.

**A 1ª coleta e a conferência (26/12/2026).** 2.177 entradas na lista, 2.176 lidas (25 PDFs em imagem e 20 decisões sem
arquivo entram só com a ementa) → **2.148 acórdãos**; 1 fora. **82 pareceres.** Resultado: cobrança mantida 736, cancelada
670, mantida em parte 533, anulada 40; 169 com "Decisão:" e as palavras do tribunal. 485 têm a busca por link, e 352, algum
"[NOME OMITIDO]".

- **Na primeira passada 26 ficaram de fora, todos acórdãos de verdade**, por um detalhe de forma que o leitor não
  aceitava: a ementa sem o rótulo "EMENTA:" (13), o rótulo "I. EMENTA:" (7), o número escrito "149/25" ou "258//2021" (4),
  o relatório sem o título (o 23/2023) e o título que falta (o 345/2021). O leitor aceita agora os quatro primeiros casos,
  e entraram 25. O 345/2021 continua fora: o PDF não diz o número em lugar nenhum.
- **As frases de decisão raras foram lidas ao lado do resultado** (178 redações): três discordavam, o 242, o 243 e o
  244/2023, que dizem "PROCEDENTE EM PARTE" e mandam o processo para novo julgamento. O resumo repete agora as palavras.
- **Nomes:** lidas as 123 formas trocadas. São pessoas ou firmas com nome de pessoa, salvo umas 13 empresas sem "Ltda" no
  trecho e duas expressões. Ficaram 3 nomes em 6 acórdãos ("do produtor FULANO", "a contribuinte FULANA", "Sr FULANO", sem
  o ponto), que são regra do kit. Nenhum CPF, e-mail ou telefone.
- **Texto:** o marcador de lista da fonte Wingdings, que não aparece na tela, virou "•" (83 acórdãos).

**Testes:** 79 no crate; os 10 defeitos reintroduzidos são pegos, um deles depois de o caso ficar mais estrito.
