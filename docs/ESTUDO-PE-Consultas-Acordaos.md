# ESTUDO — Resoluções de Consulta da SEFAZ-PE e acórdãos do TATE (coleções `consultas` e `acordaos` da entidade `pe`)

**Data:** 2026-12-14. **Estado:** proposta. As decisões do §1 aguardam o mantenedor, e nada foi implementado.
**Órgãos:** a DLO (Diretoria de Legislação e Orientação Tributárias) responde às consultas; a resolução mais antiga
que o site publica é de janeiro de 2022. O TATE (Tribunal Administrativo Tributário do Estado), dentro do CATE
(Contencioso Administrativo-Tributário do Estado), julga o contencioso administrativo e faz em PE o papel do TARF no
RS, do TAT em SC, do CCRF no PR, do TIT em SP e do CCMG em MG. Até 2021, o Pleno do TATE também julgava as consultas.
**Hoje a `pe` tem** `servicos` (35) e `faqs` (59), sem consultas nem acórdãos. Antes do estudo, as duas coleções
foram conferidas contra o portal (§0).

**Como foi feito:** cerca de 560 requisições em 14/12/2026, sempre uma de cada vez, com 1 s ou mais entre elas e um
nome de cliente genérico (`estudo-probe/1.0`). A maior parte foi a listagem das bibliotecas do TATE, 30 documentos por
página (§3). O AuliBot não foi testado nos endereços novos, porque o UA dele leva um e-mail que a sessão do Claude não
envia; o scraper da `pe` já o usa no mesmo host desde 06/11. Uma amostra de PDFs foi baixada e lida com o
`pdftotext` (§4.4 e §5.5). Nada foi gravado em `data/`.

> **TL;DR: as duas coleções saem do próprio `www.sefaz.pe.gov.br` (SharePoint 2013), sem API e sem login.**
>
> - **Consultas:** o item "Resoluções de Consulta" do menu do site é um PDF consolidado de 143 páginas (versão de
>   10/12/2026), que a DLO regrava a cada publicação. Ele traz a ementa de cada resolução, o link do inteiro teor e
>   um índice por assunto. Os links levam a **387 Resoluções de Consulta de 2022 a 2026**, numeradas sem lacuna.
>   **328 são respostas de mérito**: as outras 59, todas de 2022, são despachos de não acolhimento, que a partir de
>   2023 ganharam série própria (CNA, 202). **Antes de 2022, quem julgava a consulta era o Pleno do TATE, por
>   acórdão**: as consultas de 2020 e 2021 (cerca de 140) estão entre os acórdãos do Pleno (D-PECON-10).
> - **O inteiro teor** é um PDF por resolução, impresso do SEI, com texto: cabeçalho com a ementa, RELATÓRIO, MÉRITO
>   e RESPOSTA. O molde é o do MG: índice, documento e sinopse do LLM.
> - **O índice por assunto do PDF consolidado classifica as 328 resoluções de mérito** em cerca de 150 assuntos. É a
>   candidata a `trilha` (D-PECON-8).
> - **Acórdãos do TATE de 2020 em diante: 3.955**, de dois tipos de colegiado: as Turmas Julgadoras (2.750, da 1ª à
>   5ª) e o Pleno (1.205). Estão em cinco bibliotecas de documentos do site, por período (2015–2020, 2021–2024 e 2025
>   em diante) e por colegiado. A view `Forms/AllItems.aspx` de cada biblioteca pagina 30 por vez e dá a lista
>   inteira, com o ano de cada arquivo. Ordenada por data de modificação, ela dá as novidades na 1ª página. O `_api`,
>   o `listdata.svc` e o `owssvr.dll` respondem 403.
> - **As Decisões de 1ª instância** (7.023 de 2021 a 2026) ficam fora, no precedente do TAT de SC (D-TATE-3).
> - **Três formatos de PDF:** o dossiê do e-Fisco (acórdão, relatório, voto e trecho de ata), o texto no padrão do DOE
>   seguido do relatório e do voto, e o PDF escaneado, sem texto. **O escaneado é 2020 inteiro e o 1º semestre de
>   2021**, de 270 a 320 acórdãos (cerca de 7%). Para eles, a ementa e o dispositivo estão nos Ementários do TATE,
>   que têm texto (D-TATE-8).
> - **O nome do arquivo é digitado à mão** (`2ªTJ`, `Nº0035`, `_20224`, `2021911)`, `REPUBLICADO pdf.pdf`). O número sai
>   dele, com um parse tolerante, e o colegiado e o ano saem das colunas da view.
> - **O host dá 502 e 504 em rajadas.** Na revisão das FAQs, três 502 seguidos pararam a rodada. No estudo foram mais
>   7 falhas, até 2 seguidas, e todas passaram ao repetir, em até 45 s.

## 0. Antes do estudo: revisão de serviços e FAQs (14/12/2026)

A rodada foi feita com o binário de release do `auli-scraper-pe` (`all`), numa cópia de rascunho de `data/pe`, e
comparada com os snapshots em produção, ambos de 06/11.

- **Serviços (35):** o menu `#menu_servicos` da home segue com 40 entradas nos três públicos (9, 22 e 9), que dão os
  mesmos 35 serviços. O snapshot novo é idêntico ao de produção, tirando o `coletado_em`.
- **FAQs (59):** as duas páginas "Perguntas e Respostas" (IPVA 40 e ITCMD 19) dão o mesmo texto. O snapshot novo é
  idêntico ao de produção, tirando o `coletado_em`.
- **Uma falha passageira:** na 1ª rodada, a página do IPVA deu HTTP 502 nas três tentativas do kit, e a rodada parou
  sem gravar, como deve. Uma sonda 2 s depois deu 200 nas duas páginas, e a 2ª rodada passou. O mesmo host deu 502 e
  504 durante o estudo (§3). Não há o que corrigir nas FAQs: a rodada que falha deixa os arquivos anteriores intactos.
- **Código:** não há nada a corrigir na `pe`. O scraper de serviços usa 400 ms de cortesia, abaixo do 1 s da
  D-FROTA-ROBOTS; é o mesmo ponto da frota que o estudo do MG registrou (§0 de `ESTUDO-MG-Consultas-Acordaos.md`).
- **Como foi feito:** a rodada usa o AuliBot do scraper. As sondas avulsas usaram o nome genérico. Nada foi gravado em
  `data/` nem no cache de produção.

## 1. Decisões propostas

"Medição" quer dizer que a proposta saiu dos números do estudo. "User" quer dizer que a escolha é do mantenedor.

### Consultas

| ID | Decisão | Origem |
| --- | --- | --- |
| **D-PECON-1** | **Fonte = o PDF consolidado "Resolução de Consultas.pdf"** do menu do site (§4.1). As anotações de link dão a lista (`…/Resoluções de Consulta/<ano>/RC<NNN>_<ano>.pdf`), e o texto dá a seção de cada resolução e a data do DOE. O inteiro teor vem do PDF de cada resolução. | medição |
| **D-PECON-2** | **Recorte: tudo o que o site publica, de 2022 em diante.** É o corte de 2020 da frota, sem nada a cortar: a pasta das resoluções no site só tem os anos de 2022 a 2026 (§4.2). | medição |
| **D-PECON-3** | **Entram só as resoluções de mérito: 328** (108 de 2022, 77 de 2023, 60 de 2024, 44 de 2025 e 39 de 2026). Ficam fora os 261 despachos de não acolhimento (os 59 de 2022, numerados como resolução, e os 202 da série CNA), que são texto-padrão ("não ter sido demonstrada dúvida razoável") sem resposta, e a lista das "consultas acolhidas", que são processos ainda sem resposta (§4.3). A seção do PDF consolidado decide; o texto do PDF ("resolve não acolher") confere. | user |
| **D-PECON-4** | **O Despacho DLO nº 001/2024 entra**, com esse título. É o único "despacho especial": a DLO responde a uma consulta da DPC (a diretoria de fiscalização) sobre a redução de multa da LC 520/2023, em seis itens, e o PDF consolidado o publica com as resoluções. A alternativa é deixá-lo fora, por não ser consulta de contribuinte. | user |
| **D-PECON-5** | **Identidade = (número, ano)**, tirados do nome do arquivo (`RC<NNN>_<ano>`, 387 de 387). **Título = `Resolução de Consulta nº NN/AAAA`**, como o texto escreve ("Nº 01/2022", "N° 39/2026"), **sem o nome do consulente**, como na D-MGCON-5. O corpo fica como publicado, com o cabeçalho (processo, consulente, CNPJ ou inscrição, representante); o `auli-anon` anonimiza no caminho até o LLM. O nome do arquivo não traz o consulente. | user |
| **D-PECON-6** | `ementa` = o trecho de "EMENTA:" até "A Diretoria de Legislação…" no parágrafo de cabeçalho. `## resumo` = sinopse do LLM, como nas outras consultas. `## corpo` = do título ("RESOLUÇÃO DE CONSULTA" ou, em 2022, "CONSULTA FISCAL") até o fim da RESPOSTA, sem as assinaturas, sem o bloco de assinatura eletrônica do SEI e sem o cabeçalho e o rodapé que o navegador imprimiu em cada página (data e hora, "SEI/GOVPE - <nº> - SEFAZ - <tipo>", a URL do SEI e "n/m"). | user |
| **D-PECON-7** | **`link` = a URL do PDF da resolução**, a que o PDF consolidado aponta. | medição |
| **D-PECON-8** | **`trilha` = os assuntos do índice por assunto** (§4.5), separados por ` · `, na ordem do índice, como na D-CCMG-9. As 328 resoluções de mérito estão no índice. O índice é lido coluna por coluna (o texto corrido mistura as duas colunas). A alternativa é a trilha vazia, como nas consultas dos outros estados. | user |
| **D-PECON-9** | Registry: `rotulo_consulta = "Resolução de Consulta"` e `prompt_consultas = "prompts/pe-consultas.txt"`. | user |
| **D-PECON-10** | **As consultas julgadas pelo Pleno do TATE até 2021 ficam na coleção `acordaos`**, como os acórdãos do Pleno que são (§4.2); a coleção `consultas` começa em 2022, com a DLO. Isso evita o mesmo documento em duas coleções. O prompt das consultas diz que, antes de 2022, a consulta de PE está nos acórdãos do Pleno. A alternativa é copiá-las para `consultas`. | user |

### Acórdãos

| ID | Decisão | Origem |
| --- | --- | --- |
| **D-TATE-1** | **Fonte = as bibliotecas de inteiro teor do site** (§5.1), listadas pela view `Forms/AllItems.aspx` paginada. As colunas de cada linha dão o ano e o colegiado: "Turma/Ano" ("Turma 1/2025") nas Turmas, "Ano" no Pleno e "Instância/Ano" ("Turma 2/2020", "Pleno/2020", "1ª Inst.2020") na biblioteca de 2015–2020. Na 1ª rodada, a lista inteira; depois, a view ordenada por "Modificado" (decrescente), até a 1ª linha mais velha que a rodada anterior. | medição |
| **D-TATE-2** | **Recorte: 2020 em diante** (3.955 acórdãos), o mesmo corte do TARF, do TAT, do CCRF, do TIT e do CCMG. 2020 (65) está na biblioteca de 2015–2020. | user |
| **D-TATE-3** | **Só acórdãos: Turmas Julgadoras e Pleno.** As Decisões de 1ª instância (do julgador singular, "Decisão JT", 7.023 de 2021 a 2026) ficam fora, como na D-TAT-3 do SC. | user |
| **D-TATE-4** | Coleção `acordaos`, sem `Kind` novo, com `tribunal = "TATE"`, `tribunal_nome = "Tribunal Administrativo Tributário do Estado de Pernambuco"` e `prompt_acordaos = "prompts/pe-acordaos.txt"`, como D-TAT-4, D-CCRF-4, D-TIT-5 e D-CCMG-4. A árvore é colegiado → ano, como a do CCRF. | user |
| **D-TATE-5** | **Identidade = (colegiado, número, sufixo, ano).** O colegiado e o ano vêm das colunas da view (D-TATE-1); o número e o sufixo "-A" vêm do nome do arquivo, com um parse tolerante (§5.3). **Título sem a cadeira, com o número em 4 algarismos:** `Acórdão 1ª TJ nº 0084/2025`, `Acórdão Pleno nº 0001/2026`, `Acórdão 2ª TJ nº 0001-A/2025`. | user |
| **D-TATE-6** | **A republicação substitui a original** (§5.4): entra um documento, com o texto e o link do arquivo republicado. As 5 cópias do Pleno de 2026 que estão nas duas bibliotecas viram um documento, com o link da biblioteca de 2025 em diante. O arquivo "OBSERVAÇÃO ACÓRDÃOS 128 e 129 PLENO" fica fora. | user |
| **D-TATE-7** | `## resumo` = a ementa com o dispositivo, sem LLM (D-CCMG-6, D-TIT-8): no dossiê do e-Fisco, o "Conteúdo do Acórdão"; no padrão do DOE, da ementa (depois do relator; nem sempre há o rótulo "EMENTA:") até o fim do dispositivo, com a data do julgamento. `ementa` = o trecho em caixa alta do início da ementa, até o último ponto antes do texto corrido. `## corpo` = relatório e voto, sem as folhas de rosto do e-Fisco ("Documento inserido como arquivo…"), sem as assinaturas e sem o rodapé de validação. | user |
| **D-TATE-8** | **O acórdão escaneado entra com a ementa e o dispositivo do Ementário do TATE** (§5.7), com um aviso no corpo de que o inteiro teor está só no PDF, como os processos físicos do SP TIT (D-TIT-4). São 2020 inteiro e o 1º semestre de 2021, de 270 a 320 acórdãos. O Ementário tem texto e cobre 2020 e 2021. O que estiver escaneado e fora do Ementário fica de fora e é listado. A alternativa é o OCR (`tesseract` com o idioma `por`), a dependência nova que o SP TIT e o RJ deixaram de lado; aqui a imagem é limpa (200 dpi, preto e branco). | user |
| **D-TATE-9** | **O cache guarda o texto extraído, não o PDF** (D-TIT-9, D-CCMG-7). | user |
| **D-TATE-10** | **`link` = a URL do PDF na biblioteca**, como a view publica. | medição |

## 2. Fontes avaliadas

| Fonte | Veredito | Por quê |
| --- | --- | --- |
| **PDF consolidado "Resolução de Consultas.pdf"**, `/Legislacao/Tributaria/Documents/Legislacao/Resoluções de Consulta/` | **escolhida para as consultas** | É o que o menu "Resoluções de Consulta" do site abre. Lista as resoluções, os não acolhimentos, as consultas acolhidas e o despacho especial, de 2022 a 2026, com a ementa e o link de cada uma. Está em dia: a versão lida é de 10/12/2026 e traz a 39/2026, publicada no DOE de 28/11/2026. |
| Biblioteca "Resoluções de Consulta" (`/Legislacao/Tributaria/Resolues de Consulta/`, página `Paginas/Resolucoes-de-Consulta.aspx`) | parada em 2025 | 7 PDFs anuais: as resoluções de 2022, 2023 e 2024, os não acolhimentos de 2023, 2024 e 2025 e os despachos da DLO de 2024. São compilações do mesmo texto do PDF consolidado, sem as resoluções de 2025 e 2026. |
| **Bibliotecas de inteiro teor do TATE** (§5.1) | **escolhidas para os acórdãos** | São a publicação do inteiro teor no site, com a ementa, o relatório e o voto. A view de cada biblioteca lista tudo, sem login. |
| **Ementários do TATE** (1998–2012, 2013–2024, 2025–) | **escolhidos só para os escaneados** (D-TATE-8) | São PDFs do Word, com texto, que juntam as publicações do DOE por sessão: o de 2013–2024 vem em três arquivos (Pleno, 2.192 páginas, 9 MB; Turmas, 5.263 páginas, 34 MB; 1ª instância de 2019–2024). Trazem o parágrafo publicado de cada acórdão (processo, partes, número, relator, ementa e dispositivo), sem relatório nem voto. O de 2025 em diante tem 3 PDFs (não lidos). |
| Informativos de Jurisprudência do TATE | fora | 19 PDFs mensais, de julho de 2023 em diante (não lidos). São seleção, e os acórdãos já entram por inteiro. |
| Súmulas do TATE (8 PDFs, em "Súmulas e Atos Normativos") | fora | São 8 enunciados. O acórdão cita a súmula pelo número e, às vezes, transcreve o texto. |
| `_api`, `_vti_bin/listdata.svc` e `_vti_bin/owssvr.dll` | 403 | O mesmo bloqueio que o estudo das FAQs viu no `_api` (§1 de `docs/faqs/ESTUDO-PE-Faqs.md`). |
| Expandir um grupo da view (`ExpCollGroup`) | não precisa | A view agrupada abre com os grupos fechados, e abrir um grupo pede uma chamada do `inplview.aspx`. A view `AllItems` da biblioteca dá as mesmas linhas, sem grupo, em páginas de 30. |
| Portal de Atendimento (consulta formal, protocolo digital) e "Consulta Andamento de Processos" do TATE | fora | São serviços transacionais, por processo. |
| Sites de terceiros (Normas Brasil, LegisWeb) | descartados | Não são fonte oficial. |

## 3. Acesso

- **`www.sefaz.pe.gov.br`:** SharePoint 2013 on-premises atrás do Cloudflare, o mesmo host dos serviços e das FAQs.
  O `robots.txt` libera `*` (§1 de `docs/faqs/ESTUDO-PE-Faqs.md`), e o TLS valida sem âncora embutida. Cada página
  HTML do site tem de 630 a 740 KB, porque leva o menu inteiro.
- **A view `Forms/AllItems.aspx`:** cada biblioteca de documentos tem a sua, renderizada no servidor (XSLT, sem o
  JSON `ListData`). A página traz 30 linhas, com as colunas Tipo, Nome, Modificado, Modificado por, Descrição (vazia)
  e as de agrupamento ("Turma/Ano", "Ano", "Instância/Ano"), e o link da página seguinte:
  `?Paged=TRUE&p_SortBehavior=0&p_FileLeafRef=<último nome>&p_ID=<último id>&PageFirstRow=<n>&View={<view>}`. A
  ordem é a do nome do arquivo. Com `?SortField=Modified&SortDir=Desc`, a ordem passa a ser a da modificação, a mais
  recente primeiro, e o link da página seguinte leva a ordem junto (`p_Modified=…&SortField=Modified&SortDir=Desc`).
  As cinco bibliotecas de acórdãos foram percorridas até o fim, e os totais batem com os contadores dos grupos das
  páginas do TATE.
- **Tempo:** a página da view levou de 1 a 10 s. As bibliotecas de 2021–2024 são as mais lentas.
- **Falhas:** além dos três 502 seguidos da revisão das FAQs (§0), o estudo teve 7 falhas: 502 nas páginas do Pleno
  e da 1ª instância de 2021–2024, 504 no meio das listagens do Pleno de 2021–2024 e de 2015–2020 (o script ainda não
  repetia) e três 502 nas listagens refeitas, dois deles seguidos. Todas passaram ao repetir, em até 45 s.
- **Os PDFs** são servidos pelo próprio SharePoint, sem redirecionamento, como `application/pdf`. O caminho tem
  espaço, acento e "º" e vai percent-encoded.
- **Custo de uma rodada:**
  - **Consultas:** o índice é 1 GET (2,1 MB). A 1ª rodada são 329 PDFs de 160 a 270 KB (cerca de 8 min). Depois, por
    rodada, o índice e as resoluções inéditas: de 3 a 5 por mês.
  - **Acórdãos:** na 1ª rodada, a lista são cerca de 300 páginas da view (de 1 a 10 s cada, uns 40 min) e os PDFs
    são 3.955, de 540 KB de mediana (cerca de 2,2 GB e de 3 a 4 h com a cortesia), mais os dois Ementários de
    2013–2024 (43 MB, uma vez só). Depois, por rodada, a 1ª página da view de cada biblioteca, ordenada por
    "Modificado", e os acórdãos inéditos: cerca de 45 por mês.

## 4. Resoluções de Consulta da DLO

### 4.1 O índice: um PDF consolidado

O item "Resoluções de Consulta" do menu do site abre
`/Legislacao/Tributaria/Documents/Legislacao/Resoluções de Consulta/Resolução de Consultas.pdf`, um PDF de 143
páginas, do Word, que a DLO regrava a cada publicação. A versão lida é de 10/12/2026. Ele tem:

- uma tabela "Acesse aqui pelo ano de resposta" (2022 a 2026), com links internos para as seções;
- um **índice por assunto**, em duas colunas (§4.5);
- por ano, as seções **Resoluções de Consultas** (o parágrafo de cabeçalho de cada resolução, com a ementa, o link
  "Veja o inteiro teor" e "Publicado no DOE de dd.mm.aaaa"), **Consultas acolhidas** (processo e consulente das
  consultas em análise, sem resposta) e **Consultas não acolhidas** (os despachos de não acolhimento) e, em 2024,
  **Despachos especiais – DLO** (1).

Os links são anotações `/URI` do PDF: 590 distintas, todas para `…/Resoluções de Consulta/<ano>/<série><NNN>_<ano>.pdf`.

| Ano | RC (resolução) | CNA (não acolhimento) | DESP (despacho especial) |
| --- | --- | --- | --- |
| 2022 | 167 | — | — |
| 2023 | 77 | 48 | — |
| 2024 | 60 | 44 | 1 |
| 2025 | 44 | 51 | — |
| 2026 | 39 | 59 | — |
| **Total** | **387** | **202** | **1** |

Cada série vai de 1 ao maior número, sem lacuna, nos cinco anos. O ritmo caiu de 108 respostas de mérito em 2022 para
39 em 2026 (até novembro), ou de 3 a 9 por mês.

### 4.2 Completude

- **A numeração é contínua** nas três séries, e o texto do PDF consolidado tem uma entrada para cada link.
- **Antes de 2022 não há nada no site.** A pasta `…/Documents/Legislacao/Resoluções de Consulta/` tem o PDF
  consolidado e as subpastas de 2022 a 2026, e nada mais. A RC 001/2022 é de 20/01/2022, sobre um processo de 2021.
  Onde estão as respostas anteriores a 2022, o estudo não achou; o site não as publica.
- **As pastas de ano batem com os links.** Listadas pela view da biblioteca (`?RootFolder=…/<ano>`), as cinco pastas
  têm exatamente os 590 arquivos para os quais o PDF consolidado aponta, mais a compilação antiga "Resoluções de
  Consulta 2022.pdf" na pasta de 2022.
- **Até 2021, a consulta era julgada pelo Pleno do TATE**, por acórdão: no Ementário do Pleno, a entrada começa por
  "CONSULTA SF Nº …", traz o consulente e termina com "O Pleno do TATE … ACORDA …". Pela contagem aproximada no
  Ementário, são cerca de 20 em 2020 e 120 em 2021, admitidas ou não, e nenhuma de 2022 em diante. Elas entram na
  coleção `acordaos` como acórdãos do Pleno (D-PECON-10).

### 4.3 Resolução de mérito e não acolhimento

Em 2022, o não acolhimento saía como "Resolução de Consulta", na mesma série: das 167 de 2022, 59 estão na seção
"Consultas não acolhidas" do PDF consolidado e dizem "resolve não acolher a consulta". A partir de 2023 ele virou o
"Despacho nº NN/AAAA", série CNA. Por seção:

| Ano | Resoluções de mérito | Não acolhimentos | Consultas acolhidas (sem resposta) |
| --- | --- | --- | --- |
| 2022 | 108 | 59 (RC) | 35 |
| 2023 | 77 | 48 (CNA) | 59 |
| 2024 | 60 | 44 (CNA) | 45 |
| 2025 | 44 | 51 (CNA) | 39 |
| 2026 | 39 | 59 (CNA) | 42 |
| **Total** | **328** | **261** | **220** |

O despacho de não acolhimento é texto-padrão: cita o art. 57 ou o art. 60, § 3º, da Lei nº 10.654/1991 ("não ter sido
demonstrada dúvida razoável", "não atende aos requisitos legais") e remete ao Portal de Atendimento. Não responde à
pergunta (D-PECON-3).

### 4.4 O documento

O PDF de cada resolução é a página do SEI impressa pelo Chrome ("Skia/PDF"), com texto e fontes com tabela Unicode. Na
amostra, a resolução tem de 3 a 7 páginas e de 6,5 mil a 19 mil caracteres. As seções:

```text
DIRETORIA DE LEGISLAÇÃO E ORIENTAÇÃO TRIBUTÁRIAS – DLO
[GERÊNCIA DE ORIENTAÇÃO TRIBUTÁRIA - GEOT]                    (2022)
RESOLUÇÃO DE CONSULTA                                         ("CONSULTA FISCAL" em 2022)
RESOLUÇÃO DE CONSULTA N° 35/2024. PROCESSO N° …. CONSULENTE: <razão social>, INSCRIÇÃO ESTADUAL: ….
  [REPRESENTANTE: … | ADV: …, OAB/PE …]. EMENTA: ICMS. <tema>. <tema>. [A Diretoria de Legislação e Orientação
  Tributárias - DLO, no exame do processo acima identificado, responde à consulta nos seguintes termos: <a resposta
  em um parágrafo>]
RELATÓRIO
1. A Consulente é …
É o relatório.
MÉRITO                                                        ("DO MÉRITO" em 2022)
…
RESPOSTA
14. Que se responda à Consulente que …
<auditor, chefe de processos e diretor, com "De acordo,">
Documento assinado eletronicamente por …
A autenticidade deste documento pode ser conferida no site http://sei.pe.gov.br/…
```

- Em 2022 o parágrafo de cabeçalho começa por "CONSULTA PROCESSO Nº …" e põe o número da resolução no meio.
- A resposta em um parágrafo, no fim do cabeçalho, está nas amostras de 2022 e de 2024, mas não na de 2026. O PDF
  consolidado a traz em todas as entradas.
- Cada página traz o cabeçalho e o rodapé da impressão do navegador, que precisam sair do corpo (D-PECON-6).

### 4.5 O índice por assunto

As 13 primeiras páginas do PDF consolidado são um índice em duas colunas: o assunto em caixa alta ("ABASTECIMENTO DE
EMBARCAÇÃO EM TRÁFEGO INTERNACIONAL", "ANTECIPAÇÃO TRIBUTÁRIA NA AQUISIÇÃO DE MERCADORIA EM OUTRA UF", "VEÍCULOS
NOVOS") e, embaixo, as resoluções (`RC 2024/058`). O `pdftotext` corrido mistura as colunas; lido coluna por coluna
(cada página cortada ao meio), ele dá:

- **330 resoluções com assunto:** as 328 de mérito e 2 de 2022 que estão na seção de não acolhidas (96 e 140). Os
  outros 57 não acolhimentos de 2022 não estão no índice.
- **Cerca de 150 assuntos**, de 1 a 5 por resolução.
- O título "ÍNDICE POR ASSUNTO" cruza o meio da página e precisa sair antes do corte.

### 4.6 Dados pessoais

- O cabeçalho de todas as resoluções traz o consulente, o CNPJ ou a inscrição estadual e, em muitas, o nome do
  representante ou do advogado, com a OAB. Pelo PDF consolidado, cerca de 9 dos 391 consulentes não têm marca de
  pessoa jurídica (cerca de 2%, como no MG), e 5 trazem CPF. O estudo não reproduz nenhum.
- O nome do arquivo e o título proposto não trazem o consulente (D-PECON-5). O corpo fica como publicado, com o
  `auli-anon` no caminho até o LLM, como no MG.

## 5. Acórdãos do TATE

### 5.1 As bibliotecas

O menu do TATE tem "Inteiro Teor de Decisões" em três períodos. Cada período é uma página com a view agrupada de uma
biblioteca de documentos, e os de 2021 em diante são subsites com três bibliotecas, uma por instância:

| Período | Biblioteca (caminho no site) | Grupos da view | Arquivos |
| --- | --- | --- | --- |
| 2015–2020 | `/Servicos/TATE/Acordo Inteiro Teor` | "Instância/Ano": Turma 1 a 5 e Pleno | 4.997, dos quais 3.653 acórdãos de 2015 a 2020 e 1.344 decisões de 1ª instância de 2019 a 2021 (fora) |
| 2021–2024 | `/Servicos/TATE/AcórdaosInteiroTeor_a_partir_2021/Acrdos de Turmas` | "Turma/Ano": Turma 1 a 4 | 1.890 |
| 2021–2024 | `…/AcórdaosInteiroTeor_a_partir_2021/Acrdos do Pleno` | Ano | 917 |
| 2021–2024 | `…/AcórdaosInteiroTeor_a_partir_2021/Decises de Primeira Instncia` | Ano | 5.035 (fora) |
| 2025– | `/Servicos/TATE/AcordaosInteiroTeor_a_partir_2025/acordaos_do_turma_2025` | "Turma/Ano": Turma 1 a 3 | 829 |
| 2025– | `…/AcordaosInteiroTeor_a_partir_2025/acordaos_do_pleno_2025` | Ano | 265 |
| 2025– | `…/AcordaosInteiroTeor_a_partir_2025/decises_de_primeira_instancia_2025` | Ano | 1.988 (fora) |

Os nomes das pastas são os do SharePoint, com as letras acentuadas cortadas ("Acrdos", "Decises", "Instncia"). As
bibliotecas de acórdãos foram percorridas até o fim pela view `AllItems`; as de 1ª instância de 2021 em diante foram
contadas pelos contadores dos grupos.

A biblioteca de 2015–2020 guarda mais do que a página mostra: a página filtra os acórdãos e exibe só os 30 primeiros
grupos (até "Pleno/2016"), e a view `AllItems` dá também as decisões de 1ª instância de 2019 a 2021 e um acórdão de
2008.

### 5.2 O acervo de 2020 em diante

Por identidade (D-TATE-5), sem as republicações em dobro nem as cópias (§5.4):

| Ano | Turmas | Pleno | Total |
| --- | --- | --- | --- |
| 2020 | 35 | 30 | 65 |
| 2021 | 370 | 253 | 623 |
| 2022 | 542 | 250 | 792 |
| 2023 | 547 | 232 | 779 |
| 2024 | 427 | 176 | 603 |
| 2025 | 407 | 141 | 548 |
| 2026 | 422 | 123 | 545 |
| **2020–2026** | **2.750** | **1.205** | **3.955** |

- **2020 tem só 65 acórdãos**, todos na biblioteca de 2015–2020: 2ª TJ 32, 4ª TJ 1, 5ª TJ 2 e Pleno 30, cada série
  numerada de 1 ao total, sem lacuna. Não falta nada: o ano é que foi pequeno.
- **As Turmas:** quatro em 2021–2024 (a 4ª com só 7 acórdãos) e três em 2025–2026. A 3ª Turma caiu de 193 acórdãos em
  2022 para 5 em 2025 e voltou a 142 em 2026.
- **A série "-A":** em 2024 e 2025, as Turmas e o Pleno têm acórdãos com o sufixo "-A" (1ª TJ 2024: 36; 2ª TJ
  2024: 22; 1ª TJ 2025: 28; 2ª TJ 2025: 32; Pleno 2025: 6). Em 2024 eles repetem números da série sem sufixo (1ª TJ:
  93 a 128; 2ª TJ: 144 a 165), e em 2025 a série "-A" recomeça do 1. São acórdãos distintos, e o texto escreve o
  sufixo no número ("ACÓRDÃO 1ª TJ Nº 0001-A/2025(06)"), então ele faz parte da identidade. Na amostra, o "-A" de
  2025 está no padrão do DOE, e o número sem sufixo, no dossiê do e-Fisco.
- **O número entre parênteses é a cadeira do relator** ("(08)" no nome, "CADEIRA Nº 08" no relatório). Ele não entra
  no título (D-TATE-5).
- **Lacunas: 46 números**, sem contar a série "-A". 25 estão no fim de 2026, entre os últimos números de cada Turma
  (1ª TJ: 220 e 222 a 226; 2ª TJ: 56, 57, 58, 60, 63 e 64; 3ª TJ: 13 entre o 137 e o 152), e devem ser acórdãos ainda
  não publicados. As outras 21 estão espalhadas: 1ª TJ 2025 (6) e 2026 (o 47), 2ª TJ 2021 (o 71) e 2025 (3), Pleno
  2022 (o 9), 2024 (128 e 129), 2025 (17 a 20, 93 e 113) e 2026 (o 18). As duas do Pleno de 2024 são as da
  "OBSERVAÇÃO" (§5.5): os números não existem. As outras não foram conferidas, porque o nome do arquivo não se
  adivinha.

### 5.3 O nome do arquivo

O nome é digitado à mão, e a grafia varia entre bibliotecas e anos:

- `ACÓRDÃO 1ª TJ Nº 0001_2025(08).pdf`, `ACÓRDÃO 1ª TJ Nº 001_2023(15).pdf`, `Acórdão 1ª TJ  0001_2018(15).pdf`;
- `ACÓRDÃO PLENO Nº 0001.2025(10).pdf`, `ACÓRDÃO PLENO Nº 0071_2026(01).pdf`, `ACÓRDÃO PLENO Nº 0105A.2025(02).pdf`,
  `ACÓRDÃO PLENO Nº 0016-A.2025(08).pdf`;
- erros de digitação: `ACÓRDÃO 2ª TJ nº 0144-A_20224(02).pdf` (22 arquivos da 2ª TJ, todos de 2024 pela coluna
  "Turma/Ano"), `ACÓRDÃO 1ª TJ Nº0046_2021911).pdf`, `ACÓRDÃO 2ª TJ Nº0013_2021(02_.pdf`, `ACORDAO`, `2ªTJ`, `Nº0035`;
- marcas de republicação no fim: `REP`, `Rep`, `REPUB`, `REPUBL`, `. REPUBL`, `.Repub`, `(republicado)`,
  `REPUBLICADO pdf.pdf`, `COM ERRATA`.

Um parse tolerante (o colegiado, o número com o sufixo, um separador e o ano) leu 3.898 dos 3.901 nomes de 2021 em
diante. Os outros três são os dois arquivos "OBSERVAÇÃO" e o `0046_2021911)`, cujo ano a coluna "Turma/Ano" dá. O
colegiado e o ano vêm das colunas da view (D-TATE-1), e o nome só dá o número e o sufixo (D-TATE-5).

### 5.4 Republicações e cópias

- **41 identidades têm arquivo republicado:** 37 só com o republicado e 4 com o original e o republicado lado a lado
  (2ª TJ 35/2021, 7/2022, 8/2022 e 41/2022). A republicação corrige erro material (na amostra, o valor do crédito) e
  sai de novo no DOE, com a nota "REPUBLICAÇÃO DO ACÓRDÃO … EM RAZÃO DO ERRO MATERIAL…". Ela substitui a original
  (D-TATE-6).
- **5 acórdãos do Pleno de 2026** (0099 a 0103) estão nas bibliotecas de 2021–2024 e de 2025 em diante, com o mesmo
  nome.
- **"OBSERVAÇÃO ACÓRDÃOS 128 e 129 PLENO"** aparece duas vezes na biblioteca do Pleno de 2021–2024. Não é acórdão.

### 5.5 O documento

Foram baixados 172 PDFs: uma amostra de 4 por colegiado e ano de 2020 a 2026 (57), os 65 de 2020, 40 sorteados de
2021 e 10 escolhidos à mão (entre eles uma republicação, o par 093/2024 e 093-A/2024, uma decisão de 1ª instância e
a "OBSERVAÇÃO"). O PDF tem mediana de 7 páginas e 540 KB, e o texto, mediana de 10 mil caracteres. São três
formatos:

| Formato | Onde aparece na amostra | Como começa |
| --- | --- | --- |
| **Escaneado, sem texto** (PaperStream, 200 dpi, preto e branco) | 2020 inteiro (65 de 65); 2021 até o meio do ano (Pleno 15 de 24, Turmas 5 de 24) | — |
| **Padrão do DOE** (iLovePDF, texto) | de meados de 2021 a 2024; a série "-A" de 2025; as republicações | o parágrafo publicado no DOE: recurso, processo, interessado, advogado, "ACÓRDÃO 1ª TJ Nº 093/2024(06)", relator, EMENTA, o dispositivo ("A 1ª Turma Julgadora … ACORDA …") e a data do julgamento ("(d.j. 24.09.24)"); depois o relatório e o voto |
| **Dossiê do e-Fisco** (iLovePDF, texto) | 2025 e 2026 (Turmas 8 de 8, Pleno 7 de 8); a série "-A" de 2024 | uma folha "ACÓRDÃO", com o protocolo, o número do processo e o "Conteúdo do Acórdão:" (ementa e dispositivo), sem o número do acórdão; depois, para cada peça, uma folha de rosto ("Documento inserido como arquivo. Visualize o seu conteúdo na página seguinte.") e a peça: relatório, voto e trecho da ata da sessão |

- **No escaneado de 2021, a fronteira é o número:** no Pleno, os da amostra até o nº 149 são escaneados e os do nº
  153 em diante têm texto; nas Turmas, só números baixos (até o 67) vêm escaneados. Pela amostra, de 2021 seriam
  cerca de 150 do Pleno e de 50 a 100 das Turmas, que com os 65 de 2020 dão de 270 a 320 acórdãos sem texto, cerca
  de 7% do acervo. O número exato sai da 1ª rodada, que conta e lista os sem texto.
- **O padrão do DOE nem sempre escreve "EMENTA:"**: na amostra, um vem "EMENT A:" e outro (1ª TJ 063/2024) passa do
  relator direto para a ementa. O que não falta é o dispositivo com "ACORDA" e, quase sempre, a data do julgamento
  entre parênteses. O texto traz ligaduras ("ﬁ", "ﬂ"), que a normalização NFKC desfaz.
- **No dossiê do e-Fisco, o número do acórdão não está no texto** da folha "ACÓRDÃO": só no nome do arquivo e, às
  vezes, no trecho da ata. O nome do relator, impresso sob o "Conteúdo do Acórdão", às vezes sai truncado pela
  fonte; ele não entra no resumo.
- **De 2022 em diante, todos os 47 acórdãos baixados têm texto.**
- **A "OBSERVAÇÃO ACÓRDÃOS 128 e 129 PLENO"** diz que os acórdãos 128/2024 e 129/2024 do Pleno "não existem devido a
  um erro no sistema". São as duas lacunas do Pleno de 2024 (§5.2).

### 5.6 Dados pessoais

- O acórdão traz o nome do contribuinte (razão social; nas firmas individuais, o nome da pessoa), o CNPJ ou a
  inscrição estadual, o advogado com a OAB e o nome dos julgadores. É o que o TARF, o TAT, o CCRF, o TIT e o CCMG
  também publicam. O título proposto não traz nenhum deles (D-TATE-5), e o `auli-anon` anonimiza no caminho até o
  LLM.
- A coluna "Modificado por" da view traz o nome de servidores. Ela não é lida.

### 5.7 Os Ementários e os escaneados

O Ementário de 2013–2024 junta, por sessão, o parágrafo que o DOE publicou de cada acórdão: tipo de recurso, processo
SF e TATE, partes com CNPJ ou inscrição, advogado, "ACÓRDÃO PLENO Nº0252/2021(08)", relator, EMENTA, o dispositivo
("O Pleno do TATE … ACORDA …") e a data do julgamento ("(dj 15/12/2021)"). É o mesmo parágrafo que abre o PDF no
padrão do DOE (§5.5). Os dois arquivos que importam aqui são o do Pleno (2.192 páginas, de 23/12/2024) e o das Turmas
(5.263 páginas, de 04/09/2026).

- **Cobertura dos escaneados:** um parse simples do número acha no Ementário os 30 do Pleno e os 35 das Turmas de
  2020, e quase todos os de 2021 (do Pleno até o nº 150, faltam 2; das Turmas até o nº 70, faltam 8 da 3ª TJ e o
  único da 4ª TJ). As faltas podem ser grafias que o parse não pegou; a 1ª rodada conta as que ficarem sem ementa.
- **Uso proposto (D-TATE-8):** o Ementário é lido uma vez, e só para os escaneados. O `.md` do escaneado leva o
  parágrafo do Ementário como `## resumo` e, no `## corpo`, o aviso de que o inteiro teor está só no PDF do link.
- **Fica de fora:** o Ementário não substitui as bibliotecas nos outros anos, porque não tem relatório nem voto e
  para em 2024 (o de 2025 em diante tem 3 arquivos).

## 6. Encaixe no Auli

- **Consultas:** um `.md` por resolução em `data/pe/docs/consultas/` (o nome é o slug do título), com `titulo` = o
  número (D-PECON-5), a `trilha` dos assuntos (D-PECON-8), `ementa`, `link`, `## resumo` da sinopse e `## corpo`. O
  pipeline é `auli-scraper-pe consultas`, depois `auli-collections pe sinopse` e depois `scripts/build-packs.sh pe
  consultas`. No registry, a `pe` ganha `consultas` com o rótulo e o prompt da D-PECON-9.
- **Acórdãos:** um `.md` por acórdão em `data/pe/docs/acordaos/`, mais a árvore colegiado → ano. O pipeline é
  `auli-scraper-pe acordaos` e depois `scripts/build-packs.sh pe acordaos`, sem sinopse. No registry, entram os campos
  da D-TATE-4.
- **Um crate só:** o `auli-scraper-pe` ganha dois subcomandos (`consultas` e `acordaos`), ao lado de `servicos`,
  `faqs` e `all`.

## 7. Plano

1. **`consultas.rs`:** o PDF consolidado (1 GET), os links pelo `pdfinfo -url` (uma função nova no `kit::pdf`, ao lado
   do `extrair`), o texto pelo `kit::pdf::extrair` e o índice por assunto pelo `kit::pdf::texto_em_duas_colunas`, que
   já lê as Publicações Eletrônicas do TAT/SC. Cada resolução inédita: o PDF pelo `kit::pdf::extrair`, sem as linhas
   da impressão do navegador.
2. **`acordaos.rs`:** as cinco bibliotecas pela view `Forms/AllItems.aspx`, página a página, com as colunas de ano e
   colegiado; o PDF inédito, convertido em texto, e o cache do texto (D-TATE-9). Os três formatos do §5.5 viram o
   mesmo `.md`. Para o escaneado, o parágrafo do Ementário (D-TATE-8), lido uma vez dos dois PDFs de 2013–2024.
3. **Guardas** (todas antes de gravar):
   - o PDF consolidado perdeu links de um ano em relação à rodada anterior, ou uma resolução de mérito ficou sem
     seção ou sem ementa;
   - na 1ª rodada, as linhas da view de uma biblioteca de 2021 em diante não batem com os contadores dos grupos da
     página do TATE (na de 2015–2020 a página mostra só os 30 primeiros grupos); em qualquer rodada, o total de um
     colegiado num ano caiu;
   - o nome do arquivo não deu número (fica fora e é listado);
   - dois arquivos com a mesma identidade que não são republicação nem a cópia conhecida do Pleno de 2026;
   - documento sem as marcas (cabeçalho, RELATÓRIO e RESPOSTA; "Conteúdo do Acórdão" ou EMENTA) é listado e fica
     fora.
4. **Fixtures:** uma resolução de 2022 e uma de 2026, o PDF consolidado reduzido a algumas páginas (com o índice por
   assunto), uma página da view, um acórdão de cada formato e uma republicação, com os nomes e documentos trocados por
   sintéticos (CPF 000.000.000-00).
5. **Rodadas incrementais** com o índice sempre da rede (SC #248, SP/PR #251). Só o documento inédito é baixado. O
   arquivo republicado com o mesmo nome se reconhece pela coluna "Modificado" da view, que muda.
6. **Rede:** o AuliBot (D-FROTA-UA), 1 s antes de cada requisição, uma de cada vez, e 4 tentativas com espera
   crescente (15, 30 e 45 s), por causa das rajadas de 502 e 504 (§3).
7. **Ordem:** as consultas primeiro (menores, cerca de 10 min), depois os acórdãos.

## 8. Riscos e pendências

- **O PDF consolidado é feito à mão.** Uma mudança no título das seções ou no formato do link para a rodada pelas
  guardas do §7. Se ele parar de ser atualizado, a biblioteca de PDFs por ano ainda existe, mas não tem índice
  próprio: o plano B seria sondar `RC<NNN>_<ano>.pdf` em sequência até o 1º 404.
- **O host falha em rajadas** (§3). A rodada que falha grava o que veio e para; a seguinte retoma pelo que falta.
- **O nome do arquivo do TATE é digitado à mão** (§5.3). Um erro novo deixa o acórdão fora até a correção do parse,
  mas a guarda o lista.
- **A view do SharePoint pagina pelo último item lido** (nome ou data de modificação). Um arquivo novo no meio da
  rodada não se perde: entra na rodada seguinte, pela data de modificação. A biblioteca de 2015–2020 não muda desde
  15/02/2023 (o item mais recente dela).
- **A 1ª rodada dos acórdãos é longa:** 3.955 PDFs de 540 KB de mediana, uns 2,2 GB, numa view que leva até 10 s por
  página.
- **A série "-A"** (§5.2) não está explicada no site. A identidade com o sufixo mantém os dois acórdãos.

## 9. Achados laterais (fora do escopo)

- **Decisões de 1ª instância do TATE** (julgador singular, "Decisão JT"): 7.023 de 2021 a 2026, mais 1.306 de 2019 a
  2021 na biblioteca antiga, todas com ementa e dispositivo. Ficam fora pela D-TATE-3; se um dia entrarem, a fonte e
  o formato são os mesmos dos acórdãos.
- **Informativos de Jurisprudência do TATE** (19, desde julho de 2023) e **Súmulas** (8): fora (§2).
- **Despachos de não acolhimento da DLO** (261) e **consultas acolhidas** (220 processos à espera de resposta): fora
  (D-PECON-3). A lista das acolhidas diz quantas resoluções devem vir.
- **"Orientação Tributária/Informativos Fiscais"** (cerca de 86 PDFs): seguem como a candidata da D-PEFAQ-2 a uma
  coleção própria (`docs/faqs/ESTUDO-PE-Faqs.md`). O serviço TeleSefaz manda o contribuinte lê-los antes de pedir
  atendimento.
- **A biblioteca "Resoluções de Consulta"** da área de Legislação (7 compilações anuais, §2) parou em 2025 e não traz
  as resoluções de 2025 e 2026. Só o PDF consolidado está em dia.
- **A view `AllItems.aspx` paginada contorna o `_api` bloqueado** em qualquer biblioteca de documentos do site. Vale
  para uma eventual coleção dos Informativos Fiscais.

