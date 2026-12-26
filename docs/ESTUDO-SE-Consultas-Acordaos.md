# ESTUDO — Acórdãos do Conselho de Contribuintes e pareceres da SEFAZ de Sergipe (coleções `acordaos` e `consultas` da entidade `se`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar. Os nomes de pessoa (D-CCSE-9 e parte da
D-SECON-7) ele já decidiu, em 25/12/2026. **Implementado em 25/12/2026, sem commit e sem
coleta (§10);** o que a implementação corrigiu está marcado no texto.
**Órgãos:** o Conselho de Contribuintes do Estado de Sergipe (CONTRIB/SE) julga em 2ª instância os autos de infração da
SEFAZ-SE, em três Câmaras de Recursos Fiscais e no Pleno, que os acórdãos mais novos chamam também de "Conselho Superior
de Recursos Fiscais". Faz em Sergipe o papel do TARF no RS e do TAT no MS. A Gerência de Tributação Estadual da SEFAZ-SE
responde às consultas dos contribuintes com o "Parecer Consultivo", como a GEOT em Goiás.
**Hoje a `se` tem** só `servicos`: nem consultas, nem acórdãos, nem FAQs.

**Como foi feito:** 448 requisições em 24 e 25/12/2026 ao `legislacaoonline.sefaz.se.gov.br`, com um nome de cliente
genérico (`estudo-probe/1.0`), uma por vez e com 1 s entre elas, e 1 aperto de mão TLS para ver a cadeia. Foram o
`robots.txt`, 1 teste da lista em XML, 228 páginas da lista de acórdãos, 143 PDFs de pareceres e 75 de acórdãos. A
triagem de 24/12 tinha feito cerca de 60 antes (estimativa), entre elas as 8 páginas da lista de pareceres usadas aqui.
**Lidos inteiros:** a lista de acórdãos de 2020 em diante (6.665 arquivos) e todos os pareceres de 2020 em diante (140
arquivos). **Por amostra:** os PDFs dos acórdãos, 69 sorteados com cota por ano e órgão e 6 escolhidos porque repetem o
número. O AuliBot não foi testado neste endereço, porque o UA dele leva um e-mail que a sessão do Claude não envia. O
coletor de serviços da `se` também não o usa: vai com o UA de navegador do kit, em outro endereço da SEFAZ. Nada foi
gravado em `data/`.

> **TL;DR: duas bibliotecas abertas no mesmo SharePoint, com 6.660 acórdãos e 128 pareceres de 2020 a 2026, todos em
> PDF com texto. O acórdão diz o resultado sobre a cobrança por extenso, mas o voto publicado às vezes é o do relator
> vencido.**
>
> - **Acórdãos:** uma lista única de 30 em 30, sem login nem desafio. A 1ª coleta são ~6.900 requisições, ~680 MB e
>   ~3 h; depois, a 1ª página da lista já mostra os novos.
> - **O inteiro teor:** a certidão com a decisão e, depois, a ementa, o relatório, a fundamentação e o voto. A mediana é
>   de ~7,2 mil caracteres.
> - **O resultado está escrito na certidão em 71 de 73:** "julgar PROCEDENTE TOTAL / EM PARTE / IMPROCEDENTE / NULO o
>   auto de infração". Não é preciso deduzir de "provido" (D-CCSE-6).
> - **O cuidado principal:** em 7 de 73 o PDF traz a ementa e o voto do relator, e a certidão decide outra coisa. Vale a
>   certidão, e o texto gravado avisa (D-CCSE-7).
> - **2026 está pela metade no site:** 273 publicados, com a numeração já em 165, 88 e 212 nas três séries.
> - **Pareceres:** 126 consultivos e deliberativos e 2 normativos. O consulente vem escondido como "[...]", mas o CNPJ, a
>   inscrição estadual, o CPF ou o nome escapam em alguns (D-SECON-7). A 1ª coleta leva ~5 min.

## 1. Decisões (propostas)

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CCSE-1** | **Os acórdãos do CONTRIB/SE de 2020 em diante entram na coleção `acordaos` da `se`**, das três Câmaras e do Pleno: 6.665 arquivos com 6.660 números na lista, que são 6.661 acórdãos (§4.1). O ano é o do número do acórdão. Os anteriores (a biblioteca tem pastas desde 2014) ficam de fora, como o corte de 2020 dos outros tribunais. | precedente |
| **D-CCSE-2** | **Fonte:** a biblioteca "Conselho de Contribuinte" na visão plana: `GET /Conselho%20de%20Contribuinte/Forms/AllItems.aspx?RootFolder=*&FilterField1=DocIcon&FilterValue1=pdf&SortField=ID&SortDir=Desc`, 30 linhas por página, seguindo o link "Paged=TRUE&p_ID=…" que a própria página traz, e um `GET` por PDF. **A ordem é por ID decrescente** (o mais novo primeiro), porque o ID só cresce. A 1ª coleta para na 2ª página seguida só com arquivos criados antes de 2020; a atualização para na 1ª página em que todos os IDs já estão na lista guardada no cache (e não num `.md`: o PDF que falhou ou que repete um número nunca teria `.md`, e a lista seria relida inteira). A lista só é guardada quando chega ao fim. Ela vai sempre à rede. O texto do PDF fica em cache, e não o arquivo (são ~650 MB), como no TIT/SP. 1 s entre pedidos, com o UA que o crate já tem (§10.4). | medição |
| **D-CCSE-3** | **Identidade = o número da certidão ("ACÓRDÃO Nº 202530041"), lido do PDF e conferido com a coluna da lista.** São 4 dígitos do ano, 1 da série (1 = 1ª Câmara, 2 = 2ª Câmara, 3 = Pleno e 3ª Câmara juntos) e 4 da ordem. Batem em 74 de 75; no que não bate, a lista repete o 202020005 e o PDF diz 202020019, número que falta na lista: vale o PDF. O nome do arquivo é o número do auto de infração, que se repete quando o mesmo auto volta ao Pleno (269 autos com mais de um acórdão), e não serve de identidade. **Dois arquivos com o mesmo número no texto:** fica o de ID maior, e a rodada avisa; os 2 pares lidos são o mesmo texto publicado de novo (99,9% iguais). | medição |
| **D-CCSE-4** | **Título `Acórdão CONTRIB/SE nº 202530041`**, com o número como o tribunal o escreve, para quem cita ou procura achar o mesmo. **O `indice.rs` não lê este formato hoje** (a barra de "/SE" o faz procurar o ano logo depois dela, e o documento fica sem data): precisa de um ramo novo, **antes do ramo da barra**, para 9 dígitos no fim do título, `20AA` + série de 1 a 3 + 4 dígitos → (2025, 41), como o ramo do TAT/SC. As três séries se misturam na ordem do ano, o que é aceitável. A alternativa, sem mexer no índice, é `Acórdão CONTRIB/SE Pleno nº 41/2025`, que não é o número que a fonte usa. | a decidir |
| **D-CCSE-5** | **Entram todos os tipos:** reexame necessário, recurso voluntário, pedido de reconsideração e recurso especial. O tipo vem da linha entre as partes e o "Certificamos" ("REEXAME NECESSÁRIO") e vai para o resumo. | medição |
| **D-CCSE-6** | **Resultado por extenso, lido da certidão:** o 1º resultado depois de "acordaram os membros". "PROCEDENTE TOTAL", "PROCEDENTE" ou "Procedência" vira "cobrança mantida"; "PROCEDENTE EM PARTE", "Procedência Parcial" ou "em Parte" vira "cobrança mantida em parte"; "IMPROCEDENTE" ou "Improcedência" vira "cobrança cancelada"; "NULO" ou "Nulidade" do auto vira "auto de infração anulado". **"Nulidade da Decisão Singular" não é a nulidade do auto:** vira "decisão recorrida anulada, e o processo volta para novo julgamento" (1 de 73). Sem nenhuma dessas, o resumo repete a decisão e não traduz (1 de 73). "Provido" nunca é traduzido sozinho (D-CERF-6, D-TATMS-6). | medição, precedente |
| **D-CCSE-7** | **Quando o voto publicado diz um resultado diferente do da certidão, o texto gravado avisa.** O coletor compara a certidão com a seção "VOTO"; se divergem (7 de 73), a `ementa` ganha no fim "[Ementa de voto que propõe outro resultado. Decisão do colegiado: cobrança mantida.]", o resumo traz o aviso e o `## corpo` o repete entre a certidão e o voto. O texto não diz que o voto é "do relator", porque num dos lidos (202430179) não é; e não há aviso quando a ementa já diz o resultado da certidão. O aviso precisa estar na `ementa` e no corpo, porque o chat não recebe o resumo. As alternativas são gravar sem aviso, o que põe a tese perdedora na resposta como se fosse a do Conselho, ou deixar esses acórdãos de fora. | a decidir |
| **D-CCSE-8** | **Texto gravado:** `ementa` = a ementa inteira, que é curta e toda em maiúsculas (mediana de 260 caracteres, máximo de 607). Alguns acórdãos não têm ementa (3 em 192, §10.2): nesses, `ementa` = "Acórdão publicado sem ementa. Decisão: …". `## resumo` = montado, sem LLM: o resultado, o tipo do recurso, o órgão, a votação, a data, a frase da decisão e a ementa. `## corpo` = a certidão (o número, o auto, o papel das partes, o tipo, a decisão e a data) e depois a ementa, o relatório, a fundamentação e o voto. Saem a lista "CONSELHEIROS", o nome do presidente e a assinatura do relator. São ~6.660 textos: um resumo por LLM custaria muito, e a decisão e a ementa já dizem o essencial. | medição, precedente |
| **D-CCSE-9** | **O nome das partes não é gravado (a regra da D-TARFDF-9).** As linhas "RECORRENTE" e "RECORRIDA" dizem o papel: "o contribuinte" ou "a Fazenda Pública Estadual". O nome de pessoa que a ementa, a decisão ou o voto repete vira "[NOME OMITIDO]", e a placa de veículo, "[PLACA OMITIDA]", pelo `kit::pessoais`; a firma individual conta como pessoa, e o advogado e os parentes citados saem também. **Ficam** o nome de empresa no meio do texto, com o CNPJ e a inscrição estadual que o voto cita, e o de conselheiros, julgadores e auditores. **O CPF vira "[CPF omitido]".** O link não traz nome: é o número do auto. | **aprovada pelo mantenedor em 25/12/2026** |
| **D-CCSE-10** | **Data = a da certidão** ("Aracaju, 25 de Março de 2025.", nos 75), que é também o dia em que o arquivo entrou no site (mediana de 0 dia, máximo de 142). A data da sessão só está em 29 de 75, e a coluna "homologação" da lista é, em 5.955 de 6.665, o próprio dia do cadastro. | medição |
| **D-CCSE-11** | **`link` = o endereço do PDF, codificado:** `https://legislacaoonline.sefaz.se.gov.br/Conselho%20de%20Contribuinte/Pleno/2025/03/<auto>.pdf`. O servidor manda `application/pdf` sem forçar o download, e o navegador abre o arquivo. | medição |
| **D-CCSE-12** | **Registry:** `tribunal = "CONTRIB"`, `tribunal_nome = "Conselho de Contribuintes do Estado de Sergipe"`, `prompt_acordaos = "prompts/se-acordaos.txt"` e `acordaos` em `collections`. O prompt explica que vale a certidão, o que é o reexame necessário, o aviso da D-CCSE-7 e que a publicação de 2026 está incompleta. | precedente |

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-SECON-1** | **Os pareceres da SEFAZ-SE de 2020 em diante entram na coleção `consultas` da `se`**: 128 documentos em 140 arquivos. São 125 consultivos, 1 deliberativo e 2 normativos. **Os 2 normativos (de 2026) entram**, embora não respondam a um contribuinte: valem para todos, e a SEFAZ os publica na mesma biblioteca. | a decidir |
| **D-SECON-2** | **Fonte:** a biblioteca "Pareceres Tributários" na mesma visão plana (`/Pareceres%20Tributrios/Forms/AllItems.aspx?RootFolder=*&…`; o endereço é assim, sem o "á"), com o mesmo leitor da D-CCSE-2. A biblioteca é pequena (392 PDFs em 14 páginas, o maior ID é 501): a lista é lida inteira em toda rodada. O PDF só é baixado quando o nome do arquivo não traz um ano anterior a 2020 e o link ainda não está num `.md`. | medição |
| **D-SECON-3** | **Identidade = (espécie, número, ano) do título no PDF** ("PARECER CONSULTIVO SEFAZ/SE Nº 013/2026"). A espécie é necessária: há um Consultivo e um Normativo nº 1/2026, e outro par nº 2/2026. O título e o nome do arquivo batem nos 140. O `parecer-174.pdf`, que a lista chama de 174-2025, é de 2013 e fica de fora: o ano do texto decide. A coluna da lista é digitada à mão (3 erradas e 8 sem ano em 140) e não é usada. | medição |
| **D-SECON-4** | **O mesmo parecer em dois assuntos é um documento só** (12 em dois). Entre as duas cópias, **fica a que esconde o consulente:** em 4 dos 12 pares, uma traz o bloco "REQUERENTE / CNPJ / ENDEREÇO" e a outra não. Se as duas escondem, fica a de ID maior. | medição |
| **D-SECON-5** | **Título `Parecer Consultivo SEFAZ/SE nº 13/2026`** (ou `Parecer Normativo…`, `Parecer Deliberativo…`), sem zeros à esquerda, como a D-GOCON-4. O `indice.rs` já lê (2026, 13), porque o ano é o que vem depois da última barra; ganha só o caso de teste. | precedente |
| **D-SECON-6** | **Texto gravado:** `ementa` = do título até "RELATÓRIO" ou "I – DOS FATOS" (127 de 128; no outro, o 19/2021, até a linha em que o texto volta à margem esquerda), sem o rótulo "EMENTA:" e sem o bloco de processo. `## resumo` = sinopse do LLM, como nas consultas dos outros estados. `## corpo` = do "RELATÓRIO" até a data, inclusive ("Aracaju, 15 de maio de 2026.", nos 128). Saem o cabeçalho e o rodapé repetidos em cada página, as linhas do certificado digital, os nomes e cargos do fim ("VISTO", "HOMOLOGO") e a página "Protocolo de Assinatura(s)" (80 de 128). | medição, precedente |
| **D-SECON-7** | **O nome de pessoa que escapou do anonimato vira "[NOME OMITIDO]"**, pelo `kit::pessoais` (**aprovada pelo mantenedor em 25/12/2026**): 7 em 7 dos 128. **O resto que escapou vira "[...]"**, a marca que a própria SEFAZ usa em 2025 e 2026: o CNPJ (7 de 128), a inscrição estadual (5), o CPF (1), o número da OAB (2), o e-mail particular (1) e as linhas do bloco "REQUERENTE / ENDEREÇO" (1 na cópia escolhida). **Nome de empresa solto no texto** (em cerca de 8) não se acha por regra: o coletor lista os trechos com "LTDA" e "S/A" sem a marca, e o mantenedor confere uma vez. Precedente: D-GOCON-7. | nomes de pessoa: aprovada; empresas: a decidir |
| **D-SECON-8** | **`trilha` = os assuntos (as pastas) em que o parecer aparece**, separados por ` · `, como na D-MTCON-8. São 34 pastas, contando a dos normativos. | precedente |
| **D-SECON-9** | **`link` = o endereço do PDF da cópia escolhida na D-SECON-4**, codificado. Nos 4 pares em que uma cópia mostra o consulente, o link leva à que o esconde. | medição |
| **D-SECON-10** | **Registry:** `prompt_consultas = "prompts/se-consultas.txt"`, `rotulo_consulta = "Parecer"` e `consultas` em `collections`. O prompt diz que o parecer se baseia no RICMS/SE da época, que só parte é publicada e como citar. | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Biblioteca "Conselho de Contribuinte"** (`legislacaoonline.sefaz.se.gov.br`) | o PDF de cada acórdão, em pastas por órgão, ano e mês, desde 2014 | **a fonte dos acórdãos** |
| **Biblioteca "Pareceres Tributários"** (mesmo endereço) | o PDF de cada parecer, em pastas por assunto | **a fonte das consultas** |
| Página dos Conselhos (`www.sefaz.se.gov.br/SitePages/conselhos.aspx`) | os links "Decisões", "Pautas de Julgamento" e "Atas das Sessões" de cada órgão | só navegação; as atas são achado lateral (§9) |
| RSS de cada biblioteca (`/_layouts/15/listfeed.aspx`) | os 23 itens mais novos dos acórdãos | dispensado: a 1ª página da lista mostra 30 |
| API do SharePoint (`/_api`) | — | responde 401 ao visitante anônimo; não se usa |
| Lista em XML (`/_vti_bin/owssvr.dll`) | — | não devolveu a lista |

Não se achou coletânea de súmulas do Conselho na página dos Conselhos.

## 3. Acesso

- **SharePoint 2013 (15.0) em IIS 7.5**, aberto ao visitante anônimo pelas páginas e pelos arquivos. Sem login, sem
  desafio, e nenhuma recusa nas 448 requisições. É a mesma família do portal que o coletor de serviços da `se` lê.
- **TLS 1.2, cadeia completa:** `*.sefaz.se.gov.br` ← Sectigo OV R36 ← Sectigo R46 ← USERTrust. O servidor manda ainda
  um certificado da ICP-Brasil que não faz parte da cadeia, sem efeito. Verificada sem ajuste.
- **`robots.txt`:** fecha `/_layouts/`, `/_vti_bin/` e `/_catalogs/`. As páginas da lista e os PDFs estão fora deles.
- **A página da lista** tem ~128 KB e levou 0,97 s em média. Cada linha traz o ID (`iid="…"`), o link, o nome, o número,
  a data de homologação, a de criação e a de modificação. O endereço da próxima página está no `onclick` do botão
  (`RefreshPageTo(event, "…")`), com `&amp;` no lugar do `&`; deve ser o que tem o `p_ID` igual ao da última linha,
  porque a página traz também o da anterior. Na última página ele não existe.
- **Só há PDF:** a mesma lista filtrada por `docx` e por `doc` volta vazia.

**Custo da 1ª coleta** (com 1 s de pausa mais o tempo da resposta):

| | Requisições | Volume | Tempo |
| --- | ---: | ---: | ---: |
| Acórdãos: lista | ~223 | 29 MB | ~7 min |
| Acórdãos: PDFs (0,61 s e 98 KB em média na amostra) | 6.665 | ~650 MB (estimativa) | ~3 h |
| Pareceres: lista | 14 | ~2 MB | menos de 1 min |
| Pareceres: PDFs (0,83 s em média) | 141 | 49 MB | ~4 min |

**A atualização** é barata: 1 página da lista de acórdãos cobre 30 novos, e a de pareceres cabe em menos de 1 minuto.

## 4. O acervo

### 4.1 Acórdãos

A lista de 2020 em diante tem **6.665 arquivos e 6.660 números diferentes**. Por série, os números publicados e o maior
deles:

| Ano | 1ª Câmara (série 1) | 2ª Câmara (série 2) | Pleno e 3ª Câmara (série 3) | Total | Faltam |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2020 | 500 de 557 | 408 de 427 | 96 de 117 | 1.004 | 97 |
| 2021 | 441 de 462 | 320 de 368 | 112 de 118 | 873 | 75 |
| 2022 | 564 de 569 | 466 de 472 | 160 de 160 | 1.190 | 11 |
| 2023 | 436 de 460 | 523 de 537 | 148 de 148 | 1.107 | 38 |
| 2024 | 751 de 809 | 711 de 711 | 229 de 230 | 1.691 | 59 |
| 2025 | 150 de 174 | 193 de 196 | 179 de 179 | 522 | 27 |
| 2026 | 88 de 165 | 60 de 88 | 125 de 212 | 273 | 192 |
| **Total** | **2.930** | **2.681** | **1.049** | **6.660** | **499** |

- **O mais novo** é o 202620088, de 15/12/2026, da 2ª Câmara.
- **A 3ª Câmara** só aparece de 2024 em diante (99 arquivos em 2024, 107 em 2025 e 63 em 2026) e usa a série do Pleno.
- **2026 está incompleto no site:** faltam 192 dos 465 números já usados, e nenhum arquivo entrou de setembro a
  novembro; em dezembro entraram 20. Os que faltam podem aparecer depois, com números antigos no meio: por isso a
  atualização segue o ID, e não o número (D-CCSE-2).
- **Julgado num ano, publicado no outro:** 148 arquivos foram criados num ano posterior ao do número, 124 deles em
  janeiro ou fevereiro; alguns de 2022 só entraram em 2024 e 2025.
- **5 números com dois arquivos:** 202010461, 202020005, 202410688, 202420605 e 202520149. Em 4 é o mesmo auto,
  publicado de novo de um a três meses depois; no 202020005 são autos diferentes, e um deles é o
  202020019, que a lista não mostra (D-CCSE-3). São, portanto, 6.661 acórdãos.
- **Depois de publicado, o arquivo quase não muda:** só 2 de 6.665 têm a modificação num dia posterior ao da criação.

### 4.2 Consultas

| Ano | Publicados | Maior número (consultivo ou deliberativo) |
| --- | ---: | ---: |
| 2020 | 9 | 69 |
| 2021 | 13 | 29 |
| 2022 | 5 | 44 |
| 2023 | 1 | 10 |
| 2024 | 20 | 68 |
| 2025 | 64 | 67 |
| 2026 | 14 e 2 normativos | 17 |
| **Total** | **128** | |

- **Até 2024 só parte é publicada; de 2025 em diante, quase tudo:** 64 dos 67 números de 2025 e 14 dos 17 de 2026.
- **O mais novo** é o Parecer Normativo nº 2/2026, de 04/12/2026; o consultivo mais novo é o nº 17/2026, de 26/06/2026.
- **140 arquivos para 128 pareceres:** 12 estão em dois assuntos. Em 7 pares o texto é idêntico; em 4, uma cópia traz o
  bloco do requerente e a outra o esconde; no último, a diferença é de poucas palavras.
- **Os assuntos maiores:** Crédito fiscal (16), Outros assuntos não especificados (13), Benefício fiscal (9), Crédito
  Presumido (9), Regime especial (8), Substituição tributária (7) e PSDI (7, o programa de incentivo à indústria).
- **2 datas não batem com o ano do número:** o 35/2024 termina em "30 de julho de 2023", e o 17/2021, em "julho de
  2020". O ano do título vem do número, e a data fica no corpo como está escrita.

## 5. O documento

### 5.1 O acórdão

Os 75 PDFs têm texto (nenhum é imagem), de 3 a 13 páginas (mediana de 4) e de 2.784 a 42.679 caracteres (mediana de
7.215, com 90% até ~14 mil). A forma é uma só, gerada pelo sistema da SEFAZ:

1. **A certidão, na 1ª página:** "CERTIDÃO", o órgão ("CONSELHO PLENO"), "ACÓRDÃO Nº 202530041", "AUTO DE INFRAÇÃO Nº …",
   "RECORRENTE", "RECORRIDA", o tipo do recurso e "Certificamos que, … acordaram os membros do CONSELHO PLENO, por
   Unanimidade de Votos, em conhecer do Pedido de Reconsideração, para provimento parcial e julgar PROCEDENTE EM PARTE o
   auto de infração …, confirmando o julgamento anterior". Tudo isso está nos 75. Depois vêm a lista "CONSELHEIROS" (74),
   a data e o presidente (75).
2. **O voto, da 2ª página em diante:** "PROCESSO Nº", as partes e "VOTO DO RELATOR" (75); "EMENTA:" (74; no outro, o texto
   em maiúsculas vem sem o rótulo); "RELATÓRIO" (70; nos outros 5 o relatório vem sem o título, e a ementa acaba na 1ª
   linha que não está em maiúsculas); "FUNDAMENTAÇÃO" (75); "VOTO" (75); e o nome do relator.

**A leitura:** o `pdftotext` lê os 75, e as marcas acima aparecem o mesmo número de vezes com o `-layout`, que o
`kit::pdf` usa, e sem ele. A ementa tem mediana de 260 caracteres, e do "VOTO DO RELATOR" ao fim são 5.575 na mediana e
40.965 no máximo.

**O tipo, na amostra:** reexame necessário em 45, pedido de reconsideração em 12, recurso especial em 9 e recurso
voluntário em 9. A amostra puxa para o Pleno de propósito. Nas Câmaras o reexame é a regra (45 de 54): quem sobe o
processo é a própria 1ª instância, quando decidiu contra a Fazenda.

### 5.2 O que o resultado quer dizer

A certidão fala do auto de infração, e não só do recurso. O resultado dos 73 acórdãos lidos (os 75 arquivos menos 2
repetidos):

| Resultado na certidão | Acórdãos |
| --- | ---: |
| cobrança cancelada (improcedente) | 38 |
| cobrança mantida em parte | 16 |
| cobrança mantida (procedente, procedente total) | 15 |
| auto de infração anulado | 2 |
| decisão de 1ª instância anulada, o processo volta | 1 |
| não diz ("mantendo a decisão de piso em sua integralidade") | 1 |

- **"Negar provimento" quer dizer coisas opostas.** No reexame necessário, 33 dos 39 arquivos com "negar-lhe provimento"
  têm a cobrança **cancelada**; no recurso voluntário, 4 de 5 têm a cobrança **mantida**. Por isso a D-CCSE-6 lê o
  resultado do auto, e nunca o do recurso.
- **A certidão se contradiz às vezes no resto da frase:** "não conhecer do Recurso Especial, para negar-lhe provimento
  e julgar PROCEDENTE TOTAL", ou "negar-lhe provimento… reformando o julgamento anterior" (2 de 75). O resumo repete a
  frase como está, depois do resultado.

**O voto publicado nem sempre é o que venceu.** Comparados o resultado da certidão e o da seção "VOTO", nos 73:

| | Acórdãos |
| --- | ---: |
| dizem o mesmo | 63 |
| **dizem coisas diferentes** | **7** |
| o voto só não conhece o recurso, sem dizer o resultado | 3 |

- São 4 do Pleno (em 21) e 3 da 2ª Câmara (em 24); nenhum na 1ª (em 22) nem na 3ª (em 6). Quando um conselheiro abre
  divergência e vence, o PDF continua com a ementa e o voto do relator, e só a certidão conta: "Aprovado o voto em
  separado apresentado pela conselheira …". Em 6 dos 7 a certidão fala de outro voto; no 7º, de 2026, não há menção
  nenhuma, e o voto pede a improcedência que a certidão nega.
- A amostra é pequena para uma taxa. Aplicada aos 6.660, a ordem de grandeza é de algumas centenas (estimativa).
- É o maior risco deste acervo: a ementa diz "IMPROCEDÊNCIA DO AUTO DE INFRAÇÃO", e o Conselho manteve a cobrança. Daí o
  aviso da D-CCSE-7.

### 5.3 O parecer

Os 140 PDFs têm texto, de 4 a 22 páginas. O corpo, de "RELATÓRIO" até a data, tem mediana de ~11.500 caracteres, de
5.240 a 39.855, com 90% até ~19.600. A ordem, nos 128:

1. **O cabeçalho**, repetido em cada página: a Secretaria, a Superintendência, a Gerência e o título com o número. O
   título varia: "PARECER CONSULTIVO SEFAZ/SE Nº" (108), "PARECER CONSULTIVO/SE Nº" (15), "PARECER CONSULTIVO Nº" (2),
   "PARECER NORMATIVO SEFAZ/SE Nº" (2) e "PARECER DELIBERATIVO SEFAZ/SE Nº" (1).
2. **A ementa**, numa coluna estreita à direita, com rótulo em 24: os temas em maiúsculas e a resposta em texto corrido.
   A mediana é de ~810 caracteres, de 339 a 1.543. A mesma ementa está numa coluna da lista.
3. **"RELATÓRIO"** (111) ou **"I – DOS FATOS"** (16), "FUNDAMENTAÇÃO" ou "II – DOS FUNDAMENTOS JURÍDICOS" (128) e
   "CONCLUSÃO" (128).
4. **"É o parecer"** (128), a data (128), o nome do auditor, "VISTO E DE ACORDO COM O PARECER" e "HOMOLOGO O PARECER" com
   os nomes e cargos (128), e a página "Protocolo de Assinatura(s)" (80, quase todos de 2025 em diante).

**O que atrapalha a leitura:** o cabeçalho e o rodapé caem no meio das frases, na virada de página, e há três rodapés
diferentes: o número da página, "Página 1 de 6" e "1/6" (este em 12). Um filtro por linha, com essas formas, limpou os
128. Em 36 sobra um hífen de quebra dentro da palavra ("sepa- ração"); o coletor o junta no fim e no meio da linha, e
guarda o hífen da palavra composta pelo vocabulário dos próprios pareceres.

### 5.4 Dados pessoais

**Nos acórdãos**, a fonte não esconde nada. Nos 75: a parte é pessoa física ou firma individual em 4; CPF completo em 1;
CNPJ em 14; inscrição estadual em 7; endereço em 3; o nome de uma parente do autuado em 1. Nenhum traz advogado com OAB
nem dado de saúde. Os conselheiros aparecem na certidão e na assinatura.

**Nos pareceres**, a fonte esconde o consulente e quem assina por ele, com "[...]", "(...)" ou uma fila de pontos, em 126
de 128; os outros 2 dizem só "a sociedade empresária acima identificada". O que escapou:

| O que | Pareceres (de 128) |
| --- | ---: |
| CNPJ | 7 |
| Inscrição estadual | 5 |
| Nome de empresa, da consulente ou de terceiro ligado ao caso | cerca de 8 |
| Nome de pessoa depois de "Senhor" ou "Senhora" | 3 |
| CPF | 1 |
| Bloco "REQUERENTE / ENDEREÇO" | 1 (a consulta interna de uma auditora) |

Um dos 7 CNPJs é o do próprio Estado de Sergipe. Há ainda um número de processo com a mesma forma de um CNPJ
(`…/2026-19`, no normativo nº 2/2026), que a troca não pode apagar. Fora da cópia escolhida, 4 arquivos têm o bloco
inteiro do requerente (D-SECON-4). Alguns pareceres respondem a auditores da própria SEFAZ, e não a um contribuinte;
entram do mesmo jeito.

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit:** o texto vem do `kit::pdf` (poppler). A lista do SharePoint é lida por um
  módulo da própria `se`, usado pelas duas coleções.
- **Dois subcomandos no `auli-scraper-se`,** hoje só com `servicos`: `acordaos` e `consultas`, um `.md` por documento em
  `data/se/docs/`.
- **Índice da aba:** o ramo novo da D-CCSE-4 no `indice.rs`, com o caso `Acórdão CONTRIB/SE nº 202530041` → (2025, 41), e
  o caso `Parecer Consultivo SEFAZ/SE nº 13/2026` → (2026, 13).
- **Registry, prompts, aba e MCP** pelas D-CCSE-12 e D-SECON-10; o `entities.ts` regerado.
- **Pipeline:** `auli-scraper-se acordaos` → `scripts/build-packs.sh se acordaos`; `auli-scraper-se consultas` →
  `auli-collections se sinopse` → `scripts/build-packs.sh se consultas`. Um só restart e deploy no fim, porque uma pasta
  nova em `docs/` sem pack barra a subida do servidor.

## 7. Plano

1. **PR 1, as consultas:** o leitor da lista do SharePoint, o subcomando `consultas`, o registry, o prompt, a aba e o MCP.
   São poucos documentos, todos já lidos neste estudo, e provam o leitor da lista.
2. **PR 2, os acórdãos:** o subcomando `acordaos`, a leitura da certidão e do voto, o aviso da D-CCSE-7 e o ramo do
   `indice.rs`.
3. **Testes** com documentos pequenos tirados desta medição, com nomes e números trocados por fictícios: o reexame com a
   cobrança cancelada, o voluntário mantido, a nulidade só da decisão, o voto vencido, o relatório sem título, o parecer
   com o bloco do requerente e os três rodapés. Os defeitos reintroduzidos de propósito, um por regra.
4. **Validação sem rede** sobre os 140 pareceres (128 documentos), a lista de acórdãos (6.665 arquivos) e os 75 PDFs.
5. **1ª coleta:** os pareceres (~5 min) e depois os acórdãos (~3 h, em segundo plano, com retomada pelo
   cache). Conferir a lista de recusados antes do pack, e os manuais depois do deploy.

## 8. Riscos e pendências

- **~6.470 PDFs de acórdãos não foram lidos** (194 foram, com os 119 do §10). A forma foi uma só nos 75, mas os outros
  119 já trouxeram variações novas (§10.3), e mais vão aparecer. O que o leitor não reconhecer fica sem resultado
  traduzido e entra na lista da rodada, sem adivinhar.
- **O voto vencido (D-CCSE-7)** só é percebido quando a certidão e o voto dizem resultados diferentes. Se o relator
  vence no resultado e perde nos fundamentos, nada avisa: um dos lidos diz "confirmando o julgamento singular, porém
  discordando dos motivos".
- **A publicação de 2026 está atrasada** (§4.1). O prompt diz que a falta de um acórdão não quer dizer que não houve
  julgamento.
- **O `.md` gravado não é regravado.** Um acórdão publicado de novo com outro link é avisado e ignorado; hoje são 4 em
  6.660.
- **O nome de empresa solto num parecer** depende de uma conferência à mão (D-SECON-7), que se repete quando entrarem
  novos.
- **O UA não foi testado no `legislacaoonline`,** nem o do crate, que é o de navegador, nem o AuliBot. As medições foram
  todas com `estudo-probe/1.0`, e nenhuma foi recusada.
- **O SharePoint 2013 é antigo** e pode ser trocado; se a lista mudar de forma, o coletor para com erro quando a 1ª página
  vier sem linhas.

## 9. Achados laterais (fora do escopo)

- **As atas e as pautas das sessões** de cada Câmara e do Pleno, com link na página dos Conselhos. As atas podem dizer o
  que o PDF do acórdão não diz (quem venceu na divergência). Não foram abertas.
- **O CRAFI**, com pauta, ata e decreto próprios (Decreto 28.833) na mesma página, é outro conselho. Não foi avaliado.
- **Acórdãos de 2014 a 2019 e pareceres anteriores a 2020**, nas mesmas bibliotecas, para o caso de o corte mudar.
- **O endereço `legislacaoonline`** abriga também a legislação do Estado, que pode interessar à coleção de legislação.

## 10. Implementação (25/12/2026)

Feita no `auli-scraper-se` como o §7 propõe, com as duas coleções juntas, numa árvore à parte e sem commit. Os §10.1 a
§10.5 são de antes da 1ª coleta, sobre os arquivos salvos; **os números da coleta inteira estão no §10.6**.

### 10.1 O que existe

- **`biblioteca.rs`**: a lista do SharePoint (as páginas, o link da próxima, a lista guardada no cache), o PDF como texto
  com 3 tentativas e 1 s entre pedidos. As duas coleções o usam. O CPF, os nomes de pessoa e a placa são do
  `kit::pessoais`.
- **`acordaos.rs`** e **`consultas.rs`**: `auli-scraper-se acordaos` e `auli-scraper-se consultas`, fora do `all`, com
  `--usecache` para rodar sem rede. O PDF é pedido uma vez, e o `.md` que existe não é regravado.
- **O que para a rodada antes de gravar:** uma página da lista sem linhas ou fora da ordem dos IDs; menos de 6.500
  acórdãos ou de 135 pareceres na lista; 5 PDFs seguidos que não baixam; mais de 2% dos acórdãos sem leitura.
- **Os prompts** `se-acordaos.txt` e `se-consultas.txt`.

### 10.2 A validação sem rede

A implementação pediu mais 135 arquivos, com `estudo-probe/1.0` e 1 s entre eles: as 14 páginas da lista de pareceres,
119 acórdãos novos sorteados por ano e órgão e 2 pedidos com o `ureq`, que abre o endereço sem precisar do `curl`.

| | Acórdãos | Pareceres |
| --- | ---: | ---: |
| Linhas da lista lidas das páginas salvas | 6.780 (226 páginas) | 392 (14 páginas) |
| PDFs lidos | 194 | 141 |
| Fora | 0 | 1 (o `parecer-174.pdf`, de 2013) |
| Repetidos | 2 | 12 |
| **Documentos gravados** | **192** | **128** |
| 2ª rodada | 0 novos, nada muda | 0 novos, nada muda |

- **As duas listas** saem iguais às de um segundo leitor, feito à parte. A atualização simulada lê 1 página e para.
- **Os textos** foram comparados palavra por palavra com os originais, os 194 e os 128: só falta o que a regra tira (o
  cabeçalho, o rodapé, as assinaturas, os conselheiros, os nomes e o que foi escondido). Não sobra CPF em nenhum documento, nem
  CNPJ ou inscrição estadual nos pareceres.
- **Resultado dos 192 acórdãos:** 115 cobranças canceladas, 35 mantidas em parte, 30 mantidas, 9 autos anulados, 2
  decisões anuladas e 1 que não diz (o 202510172).
- **O aviso da D-CCSE-7** entra em 14 dos 192: 7 dos 73 do estudo, os mesmos, e 7 dos 119 novos.
- **Nome de empresa solto (D-SECON-7):** 14 trechos em 12 pareceres, que a rodada mostra. São para o mantenedor conferir:
  25/2021 (3 trechos), 9/2024, 2, 16, 22, 34, 53, 54, 60, 61 e 62/2025 e 11/2026.

### 10.3 O que foi diferente do estudo

Os 119 acórdãos de fora da amostra mostraram o que os 75 não tinham:

- **O acórdão sem ementa** (3 em 192): dois eram recusados, e o terceiro ganhava "VOTO EM SEPARADO" como ementa.
- **"Procedente parcialmente"** era lido como "procedente"; o título "Relatório" vem também em minúsculas; e o sistema
  da SEFAZ corta "PEDIDO DE RECONSIDERAÇÃO" em "PEDIDO DE".
- **O voto que conta o voto do outro** ("que votou pela improcedência") escondia uma divergência: o resultado depois de
  "que" não conta.

As outras correções estão no próprio texto: a parada da atualização (D-CCSE-2), a redação do aviso (D-CCSE-7), a ementa
do 19/2021 (D-SECON-6), o link da próxima página (§3) e o UA.

**Restos conhecidos nos pareceres:** ~3 palavras compostas que perdem o hífen e 1 nota de margem no meio do 43/2025.

### 10.4 Testes e o que falta

**34 testes,** 30 deles novos, com 3 arquivos de exemplo de nomes e números fictícios. **41 defeitos reintroduzidos, um por
vez:** 39 pegos na 1ª passada; os 2 que passaram (o título repetido no meio da página e o hífen de um item, "IV-
vendedor") ganharam o seu caso, e os 41 são pegos. A revisão reintroduziu mais 34 (§10.5). `clippy` sem avisos, `rustfmt` e a guarda de fronteira em ordem.

**Falta, fora do crate:** o registry, o ramo do `indice.rs` (D-CCSE-4), os textos do MCP e os documentos gerais. O ramo
foi testado numa cópia: lê o 202530041 como (2025, 41) e não muda os 52 casos que o índice já testa.

**Para o mantenedor decidir:** as D-CCSE-4, D-CCSE-7 e D-SECON-1, os nomes de empresa da D-SECON-7 e o UA. O crate usa o de
navegador, herdado dos serviços; a regra da frota é o AuliBot, e a troca é de uma linha no `main.rs`, antes da 1ª coleta.

**A 1ª coleta:** `auli-scraper-se consultas` (~155 pedidos, ~5 min) e `auli-scraper-se acordaos` (~6.900, ~3 h; se parar,
continua do cache). Antes do pack, ler na saída os recusados, os sem resultado, a quantidade de avisos e os nomes de
empresa. Se uma regra de leitura mudar, apagar os `.md` afetados e rodar de novo com `--usecache`.

### 10.5 A revisão (25/12/2026)

Outro agente reviu o código, com leitores próprios, sobre os mesmos 194 PDFs de acórdãos e 141 de pareceres.

**O conteúdo.** Lidas as 192 certidões e comparadas com o resultado gravado: nenhuma discorda. Os 14 avisos conferem com
o voto, e nenhum voto que diz outro resultado do auto ficou sem aviso; o 202110257 publica um voto por diligência, que o
aviso não alcança. O corpo traz o texto inteiro dos originais nos 320 documentos; no
parecer 13/2025 saem as duas ilustrações em anexo, que vêm depois da data.

**O que mudou na leitura do resultado.** Só o 202130027 estava errado: o resumo dizia "por maioria", que era a votação do
conhecimento, e o mérito foi unânime. As outras mudanças são para frases que a amostra não tem e que o leitor erraria:

- "PROCEDENTE, em parte", "PROCEDENTE o auto nº 1, em parte" e "IMPROCEDENTE em parte" são "mantida em parte";
- a palavra que fala de outra coisa ("improcedência das alegações", "nulidade da intimação") não conta, e "nulidade
  absoluta da decisão" é a da decisão;
- "a decisão que havia julgado procedente", "reformando a decisão singular pela improcedência" e, depois da 1ª frase, "o
  voto divergente pela improcedência" são de outro, e não contam;
- "rejeito a preliminar de nulidade" no voto não gera o aviso da D-CCSE-7.

Na dúvida o leitor cala, e a rodada lista o acórdão. A linha "Decisão" do resumo vai agora até a frase do resultado (mudou
em 2: o 202130005 e o 202130027).

**Os nomes (D-CCSE-9, D-SECON-7).** Das 192 partes, 27 são pessoa física ou firma individual. Procurado cada nome no
documento gravado: nenhum ficou. Nos acórdãos saíram 50 menções em 23 documentos e 1 placa; nos pareceres, 7 em 7. Lidos
16 corpos inteiros, quase todos de pessoa física, e procurados nomes próprios em todos os documentos: as falhas achadas
(o nome solto antes da ementa, a firma individual com o ramo no nome, a tia, a irmã e uma herdeira) foram corrigidas.

**O que a regra não alcança:**

- a inscrição estadual e o CNPJ que o voto cita (o endereço da casa sai desde a conferência do §10.6);
- o número da OAB do advogado, em 1 acórdão;
- o sobrenome que a própria SEFAZ deixou depois da fila de pontos, em 4 pareceres;
- a empresa sem "Ltda" ou "S/A" no nome sai como se fosse pessoa (1 em 192);
- a empresa com nome de pessoa e "Ltda" ou "EIRELI" fica, como a regra manda.

**34 defeitos reintroduzidos:** 32 pegos de primeira e 1 depois de um caso novo; o outro mostrou uma regra que não fazia
nada, e ela saiu. Na última volta, com os testes verdes antes, os 33 são pegos.

### 10.6 A 1ª coleta e a conferência (26/12/2026)

**6.655 acórdãos** (6.665 arquivos na lista, 6.659 lidos, 4 números repetidos) e **128 pareceres**. A conferência leu as
frases de decisão raras, comparou os documentos com os originais e regravou os acórdãos do cache: 226 mudaram e 1 entrou.

| Resultado na certidão | Acórdãos |
| --- | ---: |
| Cobrança cancelada | 4.463 |
| Mantida | 863 |
| Mantida em parte | 705 |
| Auto anulado | 515 |
| Decisão anulada, volta para novo julgamento | 68 |
| Não diz (o resumo repete a decisão) | 41 |

**O que estava errado, e foi corrigido no leitor:**

- **3 resultados:** o 202030054 ("acordaram os demais membros"), o 202030103 (empate decidido pelo presidente, sem o
  "acordaram") e o 202510052 ("procedente o lançamento …, o que enseja a procedência parcial").
- **47 acórdãos calados que diziam o resultado** ("decidir Procedência", "julgando-se", "julgar TOTALMENTE PROCEDENTE").
- **O aviso da D-CCSE-7** está em 316: faltava em 21 e sobrava em 2. Quando o voto não diz o resultado, vale agora o do fim
  da ementa, se fala do auto ou da decisão.
- **Texto:** as letras publicadas como entidade ("FUNDAMENTAC&#807;A&#771;O", 62 acórdãos); o rótulo solto no lugar da
  ementa ("DO RELATOR", 13). São 83 os acórdãos sem ementa.
- **Dados pessoais:** saem agora o e-mail que não é do Estado (13), o telefone (10), o endereço da casa ou do imóvel
  herdado (30 documentos) e o nome de quem deixou, doou ou recebeu os bens. São 752 documentos com "[NOME OMITIDO]".

**Fora, 6 acórdãos e 1 parecer.** Três PDFs só têm o voto do relator, sem certidão nem número (os autos 201110036,
201578220 e 201725181). Outros três são acórdãos de 2012 a 2015 no modelo antigo, sem o "Certificamos" (201221330,
201214432 e 201100059): caberiam, mas pedem um segundo leitor para três documentos. O parecer é o `parecer-174.pdf`.

**Restos conhecidos:** cerca de 70 empresas sem "Ltda" ou "S/A" saem como se fossem pessoa; ao menos 12 documentos perdem uma
expressão comum depois de "em nome do" ou "pessoa física", regra que é do kit; poucos nomes de pessoa ficam ("autuou
FULANO DE TAL", com grafia diferente da linha da parte); em 5 acórdãos só a ementa diverge da certidão, e o voto não.

**Testes:** 39 no crate; 36 defeitos reintroduzidos, um por vez, todos pegos (2 depois de o caso ficar mais estrito).
