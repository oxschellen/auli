# ESTUDO — Pareceres da Gerência de Orientação Tributária de Goiás (coleção `consultas` da entidade `go`)

**Data:** 2026-12-23. **Estado:** as decisões do §1 foram aprovadas pelo mantenedor em 23/12/2026 e estão implementadas no PR do
`auli-scraper-go consultas` (§10). A 1ª coleta reviu a D-GOCON-3 e a D-GOCON-5 (§11).
**Órgão:** a GEOT (Gerência de Orientação Tributária) da Secretaria de Estado da Economia de Goiás responde às
consultas dos contribuintes com um parecer numerado por ano ("PARECER ECONOMIA/GEOT-15962 Nº 124/2023"). Faz em Goiás o
papel da COPAT em SC e da Consultoria Tributária em SP.
**Hoje a `go` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** 51 requisições em 23/12/2026 aos sites da Economia de Goiás, com um nome de cliente genérico
(`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas, e 1 aperto de mão TLS para ver a cadeia. Foram 44 ao
`appasp.economia.go.gov.br` (a página da árvore, o `robots.txt`, 40 downloads e 2 `HEAD`), 3 à biblioteca antiga do
SharePoint, 3 ao site novo da Orientação Tributária e 1 à página da Economia no `goias.gov.br`. A árvore foi lida
inteira (é uma página só) e, dos pareceres, 36 de 2020 a 2026: 32 sorteados com cota por ano (4, 5, 5, 6, 6, 5 e o
único de 2026) e o primeiro e o último de 2022 e de 2024. Mais 2 cópias do mesmo parecer em assuntos diferentes e 2
testes de codificação do endereço. A triagem de 21/12 (estudo do MT, §9) tinha contado 693 pareceres em Word. O
AuliBot não foi testado neste endereço, porque o UA dele leva um e-mail que a sessão do Claude não envia; o coletor da
`go` já o usa nas FAQs. Nada foi gravado em `data/`.

> **TL;DR: fonte aberta e simples, com 695 pareceres de 2020 a 2026, todos em Word (`.docx`). O texto é o parecer
> inteiro, com o consulente escondido.**
>
> - **Uma página só lista tudo:** `appasp.economia.go.gov.br/pareceres/`, uma árvore de 48 assuntos com 1.206 links
>   para 885 arquivos de 2015 a 2026. Sem login, sem desafio, cadeia TLS completa. O site novo da Orientação
>   Tributária aponta para ela.
> - **695 de 2020 em diante, todos `.docx` com o sufixo `_SEI`** (~22 KB, 0,30 s). Os 190 de 2015 a 2019 são quase
>   todos `.doc` antigo, que só o LibreOffice lê. A biblioteca do SharePoint que as FAQs usam é o arquivo de 2000 a
>   2019.
> - **O número e o ano batem** entre o nome do arquivo e a linha "PARECER … Nº n/aaaa" do texto (36 de 36; na coleta,
>   7 de 695 não batem, §11). O mesmo
>   parecer aparece em até 7 assuntos (194 dos 695 em mais de um); as cópias são o mesmo arquivo.
> - **O texto é o parecer inteiro:** assunto, relatório, fundamentação e conclusão. A mediana é de ~11 mil caracteres,
>   de 4 mil a 32 mil, porque o parecer transcreve a legislação.
> - **O consulente vem escondido como "(...)"** (35 de 36), mas o CNPJ escapou em 2 de 36 (D-GOCON-7).
> - **Só parte é publicada, e cada vez menos:** de 24% a 62% dos números de 2020 a 2025, e de 2026 só o nº 62. A 1ª
>   coleta leva ~15 min.
> - **Primeiro `.docx` da frota:** o leitor novo do kit lê o zip e o XML do Word, sem LibreOffice (§6).

## 1. Decisões (aprovadas em 23/12/2026)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-GOCON-1** | **Os pareceres da GEOT de 2020 em diante entram na coleção `consultas` da `go`, num PR só** (scraper, leitor de `.docx` no kit, registry, prompt, aba e MCP), como as consultas do MT e do PE. São 695. Ficam de fora os 190 de 2015 a 2019 da árvore (185 em `.doc`) e os 1.243 de 2000 a 2019 do SharePoint, como o corte de 2020 do SP e do RS. | user |
| **D-GOCON-2** | **Fonte:** `GET https://appasp.economia.go.gov.br/pareceres/` (a árvore inteira, 553 KB, ISO-8859-1) e um `GET` por parecer no caminho do link, com as barras invertidas trocadas por `/` e cada parte codificada em UTF-8 (`%C3%A9`). AuliBot do coletor da `go` e 1 s entre as requisições. A árvore vai sempre à rede, inteira (a lição do SC, PR #248); o `.docx` fica em `cache/consultas/`, e a rodada de atualização só baixa os (número, ano) que ainda não têm `.md`. | medição |
| **D-GOCON-3** | **Identidade = (número, ano), lida da linha "PARECER … Nº n/aaaa" do texto** e conferida com o nome do arquivo (`P_124_2023_SEI.docx`, `P_ 015_2020_SEI.docx`). Na amostra os dois batem nos 36. Se divergirem, o coletor lista o caso e não grava, sem adivinhar. O mesmo (número, ano) em vários assuntos é um documento só, baixado uma vez. **Revista na 1ª coleta (§11):** vale o número do texto, e o nome só propõe; 5 nomes traziam outro número, e 2 arquivos eram cópia de outro. Entre dois arquivos com o mesmo número no texto, fica o que o tem também no nome; o outro fica de fora, com aviso. | medição |
| **D-GOCON-4** | **Título `Parecer GEOT nº 124/2023`**, com o número como o texto o escreve, sem zeros à esquerda (`Parecer GEOT nº 9/2025`). O código da unidade no SEI (`ECONOMIA/GEOT-15962`) sai do título. O índice da aba lê (2023, 124) sem mudar o `indice.rs`, que ganha o caso de teste. | user |
| **D-GOCON-5** | **Texto gravado:** `ementa` = a linha "Assunto:" do começo, sem o rótulo (35 de 36; vazia no que não tem). `## resumo` = sinopse do LLM, como nas consultas dos outros estados. `## corpo` = da linha "PARECER … Nº" até a data, inclusive. Sai o cabeçalho de cima (Estado, Secretaria, Gerência, o processo e o assunto, que já está na ementa) e, de baixo, o nome e o cargo digitados, as assinaturas eletrônicas, a linha da autenticidade e a "Referência: Processo nº". Da data sai o trecho de modelo não preenchido `<< Cargo do Titular >> do (a)` (6 de 36). **Revista na 1ª coleta (§11):** sem a data (1 de 695), o corpo vai até o "É o parecer."; o modelo sai também como `<< Cargo do Titular >> da` (1). | medição |
| **D-GOCON-6** | **`trilha` = os assuntos da árvore em que o parecer aparece**, com os níveis separados por ` \| ` (como nas FAQs da `go`) e os assuntos por ` · ` (como na D-MTCON-8), na ordem da página: `Benefício Fiscal \| Isenção concedida por Prazo Indeterminado - Art. 6º \| CXXXII · Benefício Fiscal \| …`. A alternativa é só o primeiro assunto. | user |
| **D-GOCON-7** | **O CNPJ no texto vira "(...)"**, a marca que o próprio texto usa para esconder o consulente. Na amostra, o CNPJ escapou do anonimato em 2 de 36 ("recolhido sob o CNPJ nº …", "unidade industrial de …, CNPJ nº …"), e ele identifica a empresa que o Estado quis esconder. O número do processo SEI fica fora com o cabeçalho (D-GOCON-5). A alternativa é gravar como publicado, que é o que se faz com as partes nos acórdãos, onde o tribunal não as esconde. | user |
| **D-GOCON-8** | **`link` = o endereço do arquivo no primeiro assunto em que aparece**, codificado: `https://appasp.economia.go.gov.br/pareceres/arquivos/Armaz%C3%A9m%20Geral/Opera%C3%A7%C3%B5es%20Interestaduais/P_100_2025_SEI.docx`. Abre o download do Word; não há página HTML do parecer. | medição |
| **D-GOCON-9** | **Registry:** `prompt_consultas = "prompts/go-consultas.txt"`, `rotulo_consulta = "Parecer"` e `consultas` em `collections`. O prompt diz que o parecer é da GEOT, que se baseia no CTE e no RCTE-GO da época, que só parte dos pareceres é publicada, e como citar (`Parecer GEOT nº 124/2023`, com o link). | user |

## 2. Fontes avaliadas

| Fonte | Situação | Observação |
| --- | --- | --- |
| Árvore de pareceres (`appasp.economia.go.gov.br/pareceres/`) | **usada** | Uma página ASP com todos os links, por assunto. O menu "Pareceres" do site novo aponta para ela. |
| Busca da mesma página (`busca/default.asp?s=`) | não usada | A árvore já lista tudo. Não foi testada. |
| Biblioteca "Pareceres" do SharePoint antigo (`orientacaotributaria.sefaz.go.gov.br`) | fora (arquivo) | 1.243 itens visíveis de 1.266, criados em 2018 e 2019, de consultas de 2000 a 2019 (842 `.doc`, 399 `.docx`, 2 PDF). De 2020 em diante só o `P_ 260_2022.pdf`, que também está na árvore. O último item entrou em 2023. É a mesma API anônima que o coletor das FAQs da `go` usa. |
| Site novo da Orientação Tributária (`orientacaotributaria.economia.go.gov.br/spo-web/site`) | entrada | O endereço que a página da Economia no `goias.gov.br` dá hoje. Os pareceres levam à árvore; as FAQs são um sistema novo (§9). |

## 3. Acesso

- **Sem login nem desafio.** O `robots.txt` do `appasp` dá 404 (página de erro do IIS); vale a D-FROTA-ROBOTS.
- **IIS 10 com ASP clássico, atrás de um F5 BigIP** (cookie `BIGipServer…`) e com o agente do Dynatrace na página.
- **TLS 1.2 com ECDHE-RSA-AES128-GCM e a cadeia completa:** a folha `appasp.economia.go.gov.br`, a Let's Encrypt YR2,
  a Root YR e a assinatura cruzada da ISRG Root X1. Não precisa de âncora embutida nem de `native-tls`.
- **A árvore tem 553 KB, em ISO-8859-1.** Os links vêm como `href='\pareceres\arquivos\<assunto>\<sub>\<arquivo>'`,
  com barras invertidas e aspas simples, dentro de `li class='Pergunta'`. O caminho codificado em UTF-8 e em latin-1
  baixa os mesmos bytes; o coletor usa UTF-8.
- **Cada `.docx` tem ~22 KB e veio em 0,30 s em média; os 40 responderam 200.** O servidor manda `Last-Modified` e
  `ETag`.
- **Custo:** a 1ª coleta são ~696 requisições, ~15 min com 1 s entre elas, e ~15 MB. Depois, a árvore e os novos, que
  hoje são raros (§4.1).

## 4. O acervo

### 4.1 A contagem

A árvore tem 885 arquivos (699 `.docx`, 185 `.doc` e 1 PDF) em 1.206 links. Por ano do número, de 2020 em diante,
contra o maior número publicado de cada ano:

| Ano | Publicados | Maior número | Parte publicada |
| --- | ---: | ---: | ---: |
| 2020 | 53 | 194 | 27% |
| 2021 | 79 | 278 | 28% |
| 2022 | 179 | 388 | 46% |
| 2023 | 176 | 282 | 62% |
| 2024 | 147 | 263 | 56% |
| 2025 | 60 | 248 | 24% |
| 2026 (até 23/12) | 1 | 62 | — |
| **Total** | **695** | | |

- **Os 695 são `.docx` com o sufixo `_SEI`**: o parecer exportado do SEI. Os 4 de 2020 que destoam só têm um espaço
  depois do `P_` (`P_ 015_2020_SEI.docx`, 069, 134 e 135).
- **Nenhum (número, ano) aparece com dois nomes de arquivo diferentes**, e os 27 números repetidos do SharePoint são
  todos de antes de 2020.
- **A publicação está ficando para trás:** o arquivo do `P_100_2025` é de 24/11/2025, e o único de 2026 (o nº
  62, de 11/03/2026) entrou em 15/05/2026. Os números vão a 248 em 2025, mas só 60 estão na árvore. A numeração inclui
  respostas a pedidos internos da Secretaria, que também aparecem publicadas (o nº 125/2020 responde a um grupo de
  trabalho da própria Economia).
- **De 2015 a 2019 são 190** (10, 14, 5, 115 e 46), quase todos `.doc`.

### 4.2 Os assuntos

- **48 assuntos de 1º nível, 46 com pareceres de 2020 em diante, até 3 níveis.** Os 695 aparecem em 958 links: 267 num
  assunto de 1 nível, 408 de 2 e 283 de 3.
- **194 dos 695 estão em mais de um assunto**, até 7: o 51/2023 está em sete ramos de Benefício Fiscal (crédito
  outorgado do art. 12, isenções dos arts. 6º e 7º e reduções de base do art. 8º). As duas cópias baixadas dele são idênticas byte a byte.
- **Os maiores, contando cada parecer uma vez por assunto de 1º nível:** Benefício Fiscal 210, Documentos Fiscais 65,
  Crédito de ICMS 54, Decreto nº 4.852-97 - RCTE - Informações Gerais 47, PróGoiás 37, Programa Produzir 37,
  Substituição pela Operação Anterior 27, Transferências - mesmo contribuinte 26, EFD 23 e DIFAL - SIMPLES NACIONAL 23.

## 5. O documento

### 5.1 A estrutura

Os 36 da amostra seguem a mesma ordem:

1. **O cabeçalho:** "ESTADO DE GOIÁS / SECRETARIA DE ESTADO DA ECONOMIA / GERÊNCIA DE ORIENTAÇÃO TRIBUTÁRIA" (32 de 36;
   os 4 sem ele são de 2021 e começam no processo).
2. **O processo SEI:** "Processo: 2023…" ou "Referência: Processo nº 2023…", 15 dígitos (26 de 36).
3. **O assunto,** que funciona como ementa: o tributo, o tema e os dispositivos ("Assunto: ICMS. FOMENTAR. Redução de
   ociosidade da capacidade produtiva da unidade industrial. Necessidade de Auditoria para comprovação de
   investimentos fixos.") (35 de 36).
4. **A linha do número:** "PARECER ECONOMIA/GEOT-15962 Nº 124/2023" de 2022 em diante e "PARECER GEOT- 15962 Nº
   146/2020" antes (36 de 36). O 15962 é o código da unidade no SEI.
5. **"I – RELATÓRIO", "II – FUNDAMENTAÇÃO" (ou "ANÁLISE") e "III – CONCLUSÃO" (ou "RESPOSTA")** (34, 35 e 35 de 36;
   com algarismos romanos em 31). O relatório começa com o consulente escondido: "(...), solicita esclarecimentos
   acerca do recolhimento da contribuição devida ao Fundo Estadual de Infraestrutura – FUNDEINFRA". As perguntas vêm
   numeradas, e a conclusão responde na mesma ordem.
6. **"É o parecer."** (28 de 36).
7. **O local e a data** (36 de 36): "GERÊNCIA DE ORIENTAÇÃO TRIBUTÁRIA DO (A) SECRETARIA DE ESTADO DA ECONOMIA, ao(s)
   19 dia(s) do mês de maio de 2023." ou "GOIANIA, 16 de janeiro de 2025.". Em 6 de 36 o modelo do SEI ficou sem
   preencher: `Gabinete do << Cargo do Titular >> do (a) SECRETARIA DE ESTADO DA ECONOMIA, aos 03 dias …`.
8. **A assinatura:** às vezes o nome e o cargo digitados (8 de 36 com o marcador `[Cargo/função do usuário]` no lugar
   do cargo), depois as assinaturas eletrônicas (2 em 34, 1 em 1, nenhuma no único de 2026), a linha "A autenticidade
   do documento pode ser conferida no site http://sei.go.gov.br/…" com o código verificador e, em alguns, a
   "Referência: Processo nº …" como rodapé.

### 5.2 O tamanho

Do "PARECER … Nº" até a data, a mediana é de ~11 mil caracteres: 9.459 em 2020, 15.915 em 2021, 9.905 em 2022, 13.226
em 2023, 9.698 em 2024 e 10.673 em 2025 (o de 2026 tem 7.232). O menor tem ~4.300 e o maior ~32 mil; 90% ficam abaixo
de ~24 mil. O volume vem da legislação transcrita: o 124/2023 copia os artigos do RCTE-GO e dos Anexos VIII e IX que
cita.

### 5.3 A leitura do `.docx`

- **O texto está no `word/document.xml` do zip:** os parágrafos (`w:p`), as tabelas (`w:tbl`) e, dentro deles, o
  texto (`w:t`), a tabulação (`w:tab`) e a quebra de linha (`w:br`). Um leitor de 28 linhas em Python, só com a
  biblioteca padrão, leu os 36.
- **Tabelas no corpo em 4 de 36**, além da tabela das assinaturas. Viram linhas com as células separadas por ` | `.
- **Numeração automática do Word em 4 parágrafos de 1 documento**, decimal (o único formato declarado). O número não
  está no texto; o leitor o escreve ("1.", "2.", …) contando por lista e nível.
- **Nenhum dos 36 tem cabeçalho, rodapé ou nota de rodapé**; 1 tem uma imagem, que não se lê.

### 5.4 Dados pessoais

- **O consulente vem escondido como "(...)"** em 35 de 36. O 36º é um pedido sem consulente nomeado ("Trata-se de
  solicitação para orientação sobre a legalidade da aplicação da Instrução Normativa nº 1.571/2023 …").
- **O CNPJ escapou em 2 de 36:** num, como o CNPJ em que o imposto foi recolhido; no outro, ao lado da cidade da
  fábrica, num parecer que esconde o nome da empresa. A D-GOCON-7 o troca por "(...)". CPF, nenhum.
- **O número do processo SEI** está no cabeçalho de 26 de 36. Sai com ele (D-GOCON-5).
- **Os auditores e o gerente** aparecem no nome digitado e nas assinaturas. Saem com elas (D-GOCON-5).

## 6. Encaixe no Auli

- **Coleção `consultas`, sem `Kind` novo:** a mesma dos outros oito estados. O `buscar_consultas` do MCP passa a
  aceitar a `go`, e a aba Consultas aparece para Goiás.
- **Registry e prompt:** os da D-GOCON-9. O `entities.ts` é regerado pelo `gen-frontend-entities.mjs`.
- **Índice da aba:** o título da D-GOCON-4 ordena por (ano, número) sem mudar o `indice.rs`, que ganha o caso
  `Parecer GEOT nº 124/2023` → (2023, 124).
- **Leitor novo no kit, `kit::docx`:** o zip pelo crate `zip`, que o workspace já usa no `auli-cli` (8.6, só
  `deflate`), e o XML pelo `roxmltree`, dependência nova (§10). Devolve o texto em linhas, com as tabelas e a numeração
  da §5.3. Fica no kit, como o `kit::pdf`, para o próximo estado que publicar em Word.
- **Sinopse:** `auli-collections go sinopse`, depois `build-packs.sh go consultas`.
- **Manuais:** Goiás entra na tabela de consultas do `manuais/README.md`.

## 7. Plano

1. **PR único** (D-GOCON-1): `consultas.rs` no `auli-scraper-go`, com o subcomando `consultas`, e o `kit::docx`. O
   coletor lê a árvore, junta os assuntos por (número, ano) (D-GOCON-6), baixa com cache, lê o `.docx`, confere a
   identidade (D-GOCON-3), monta o texto (D-GOCON-5) e troca o CNPJ (D-GOCON-7). Testes com pareceres reais pequenos
   e mutação. Mais o registry, o prompt, a aba, o MCP, a documentação e o caso do `indice.rs`.
2. **1ª coleta numa pasta de teste**, com o AuliBot e o OK do mantenedor (~15 min). Conferir contra a amostra deste
   estudo e listar o que a rodada recusar.
3. **Depois do merge:** coleta em `data/go`, `auli-collections go sinopse`, `scripts/build-packs.sh go consultas`,
   restart e deploy pelo mantenedor, e os manuais.

## 8. Riscos e pendências

- **O AuliBot não foi testado no `appasp`.** O SharePoint das FAQs o aceita; se o `appasp` barrar, a decisão volta ao
  mantenedor.
- **659 pareceres não foram lidos.** Outras grafias da linha do número, da data ou do assunto podem aparecer. O
  coletor para com uma lista clara do que não reconheceu, sem adivinhar.
- **Só parte dos pareceres é publicada, e a publicação de 2025 e 2026 está atrasada** (§4.1). A aba vai parecer vazia
  nos anos recentes. O prompt diz que a ausência de um parecer não quer dizer que a GEOT não respondeu.
- **O link é o de um assunto.** Se a GEOT tirar o arquivo desse assunto, o link do `.md` quebra, e ele não é
  regravado: só se conserta apagando o `.md` e coletando de novo. O mesmo vale para um parecer substituído com o mesmo
  nome.
- **O ASP clássico pode sair do ar.** O site novo (`spo-web`) já tem FAQs próprias; se os pareceres mudarem para ele,
  a fonte muda.
- **O CNPJ trocado pode ser de terceiro**, não do consulente (um fornecedor, um órgão público). A troca vale para
  todos: na amostra, os 2 eram da empresa escondida.

## 9. Achados laterais (fora do escopo)

- **FAQs novas de Goiás:** o site novo tem um sistema de perguntas frequentes (`/spo-web/perguntasfrequentes`, com
  `listarPerguntas/` e `perguntafrequente/<id>`). As FAQs da `go` vêm hoje do SharePoint antigo e param em 2022 (a
  trilha diz "Orientação Tributária (até 2022)"). Candidato a estudo próprio.
- **O arquivo de 2000 a 2019:** os 1.243 do SharePoint e os 190 da árvore, se o corte de 2020 um dia mudar. Quase todos
  são `.doc`, que pedem LibreOffice.
- **Acórdãos de Goiás:** a triagem de 21/12 achou 3.586 em dois PDFs de 8.803 e 10.993 páginas, só de 2021 e 2023.
  Fora deste estudo.

## 10. Implementação (23/12/2026)

- **`kit::docx`** (`auli-scraper-kit/src/docx.rs`): o `word/document.xml` e o `word/numbering.xml` do zip, lidos com o
  `roxmltree` e não com o `quick-xml` da §6. O `roxmltree` monta a árvore do XML, como o leitor em Python do estudo, e
  resolve as entidades; o `quick-xml` 0.38 as entrega como eventos à parte. Um parágrafo por linha; a linha de tabela
  numa linha só, células por ` | `; `w:br` vira linha nova e `w:tab`, tabulação, só dentro do texto (não as paradas
  de tabulação do parágrafo). A numeração automática decimal é escrita contando por lista e nível, com o início e o
  `startOverride` do `numbering.xml`. Outro formato, caixa de texto e tabela dentro de tabela são erro.
- **`auli-scraper-go consultas`** (`consultas.rs`), fora do `all`: a árvore sempre da rede, o texto de cada `.docx` em
  `cache/consultas/` (o texto, não o arquivo, como os PDFs do TIT/SP), e um `.md` por parecer que ainda não tem
  arquivo, pendente de sinopse. O parecer que o leitor não reconhece (número diferente, sem a data, o `.docx` que o
  kit recusa) fica fora da rodada com o motivo; a resposta que não é `.docx` é falha, e cinco falhas seguidas param a
  rodada.
- **Registry** (D-GOCON-9): `prompt_consultas = "prompts/go-consultas.txt"`, `rotulo_consulta = "Parecer"` e `consultas`
  em `collections`; o `entities.ts` regerado. O prompt diz que só parte é publicada e que o link baixa o Word.
- **Validação:** o leitor em Rust deu o mesmo texto do Python nos 36 `.docx` da amostra, com a numeração automática a
  mais (o 104/2022) e as células de vários parágrafos numa linha. A rodada sem rede sobre a árvore cortada nos 36 (51
  links) gravou 36 documentos, nenhum fora; a seguinte, nenhum. 10 testes; 21 defeitos reintroduzidos de propósito,
  todos pegos.
- **A 1ª coleta:** §11.

## 11. A 1ª coleta (23/12/2026)

A rodada com o AuliBot levou ~14 min, sem falha de rede. A árvore bateu com a do estudo: 1.206 links, 696 pareceres,
695 de 2020 em diante. Gravou 683 e deixou 12 de fora, cada um com o motivo, casos que a amostra de 36 não tinha. Seis
saíram sem "Assunto:" (95/2021, 73/2021, 208/2022, 11/2021, 146/2020 e 1/2021; o 73/2021 tem o rótulo vazio).

| Caso | Pareceres | A correção |
| --- | --- | --- |
| O nome traz outro número | `P_100_2025` (é o 102/2025), `P_38_2025` (39/2025), `P_277_2023` (278/2023), `P_197_2023` (198/2023), `P_251_2024` (252/2024) | D-GOCON-3: vale o número do texto. Nenhum dos 5 tem outro arquivo na árvore. |
| Cópia de outro arquivo | `P_104_2021` (= 104/2020) e `P_173_2023` (= 171/2023): o mesmo processo e a mesma data, o texto a ~20 caracteres do original | D-GOCON-3: fica o arquivo que tem o número também no nome; a cópia fica de fora, com aviso. |
| Caixa de texto | 3/2020, 4/2020 e 5/2020: as assinaturas e a "Referência" do SEI estão em caixas ancoradas depois da data | `kit::docx`: a caixa vira linhas logo depois do parágrafo, sem a cópia que o Word guarda no `mc:Fallback`. Como vêm depois da data, saem do corpo. |
| Numeração romana e por letra | 4/2020 (`upperRoman`, `lowerLetter` e o decimal "%1-") e 209/2022 (o "I." do RELATÓRIO e da FUNDAMENTAÇÃO) | `kit::docx`: romano e letra, maiúsculos e minúsculos; o marcador sai como o símbolo dele. O ordinal e os outros seguem erro. |
| Sem a data | 93/2021, que termina em "É o parecer." e nas assinaturas | D-GOCON-5: sem a data, o corpo vai até o último "É o parecer." antes das assinaturas. |

E um entrou com sobra: o 196/2022 traz o modelo como `<< Cargo do Titular >> da`, que o estudo só tinha visto como
`do (a)`. O `.md` dele foi apagado antes da sinopse; a correção tira as duas formas (D-GOCON-5).

**O incremental.** O arquivo de nome errado grava o `.md` do número do texto, e o `.md` do número do nome nunca existe.
Para não baixar e ler de novo esses 5 a cada rodada, o coletor pula também o arquivo cujo link já está num `.md` da
árvore. E o número do texto que já tem `.md` vindo de outro arquivo é cópia (o 104/2020, quando o `P_104_2021` é lido
numa rodada posterior): fica de fora, com o aviso. As 2 cópias são lidas do cache a cada rodada, sem rede.

**Validação.** Rodadas sem rede sobre o cache da coleta, de dois pontos de partida. Com os 682 (os 683 menos o
196/2022), a rodada grava os 11 que faltam (os 5 de nome errado, 3/2020, 4/2020, 5/2020, 209/2022, 93/2021 e
196/2022) e avisa as 2 cópias. Com a pasta vazia, grava os mesmos 693, byte a byte. A rodada seguinte não grava nada nos
dois casos. **693 documentos = 695 − 2 cópias.** Para o que o kit antigo já lia, o novo dá o mesmo texto: ele só lê o
que antes era erro, e por isso o cache da coleta segue válido. 16 testes (7 no kit, 9 no coletor); 15 defeitos
reintroduzidos de propósito, todos pegos. Sem o pulo pelo link, a rodada seguinte relê os 5 de nome errado e os chama
de cópia.
