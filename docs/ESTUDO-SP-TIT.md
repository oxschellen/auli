# ESTUDO — Acórdãos do TIT de São Paulo

O TIT (Tribunal de Impostos e Taxas) é a segunda instância administrativa da SEFAZ-SP. Julga os
recursos contra autos de infração de ICMS, ITCMD e IPVA, nas Câmaras Julgadoras e na Câmara
Superior, e faz em SP o papel que o TARF tem no RS, o TAT em SC e o CCRF no PR. Este estudo mapeia de
onde tirar os acórdãos dele, mede o acervo e propõe as decisões. Descoberta feita em 07/12/2026, sem
código.

## 1. Decisões

Todas **aprovadas pelo user em 07/12/2026**, como escritas.

| ID | Proposta | Base |
| --- | --- | --- |
| **D-TIT-1** | **Fonte = a Consulta de Acórdãos do TIT** (`www.fazenda.sp.gov.br/VDTIT/ConsultarVotos.aspx?instancia=2`), o serviço "Jurisprudência – Inteiro Teor dos Acórdãos do TIT (a partir de 2005)" do catálogo de SP. Lista por data de publicação, sem CAPTCHA, com a ementa na grade e o inteiro teor em PDF (§2, §3). | medição |
| **D-TIT-2** | **Recorte: publicados de 2020 em diante** (15.784 linhas), o mesmo corte do TARF (D-TARF-9), do TAT (D-TAT-2) e do CCRF (D-CCRF-2). | user, 07/12 |
| **D-TIT-3** | **Ficam de fora** as linhas que não são acórdão de mérito (~1.920, 12%): conversão do julgamento em diligência, avisos de interrupção do contencioso por pagamento ou parcelamento, recurso indeferido na admissibilidade, e os tipos `DEFESA` e `PETIÇÃO`, que são despacho ou decisão de primeira instância (§4). | user, 07/12 |
| **D-TIT-4** | **Processos físicos** (~3%, PDF escaneado, sem texto) **entram só com a ementa da grade**, com um aviso no corpo de que o inteiro teor está só no PDF da consulta. Sem ementa (~50), ficam de fora. A alternativa, OCR, está no §8. | user, 07/12 |
| **D-TIT-5** | Coleção `acordaos`, sem `Kind` novo, com `tribunal = "TIT"` e `tribunal_nome = "Tribunal de Impostos e Taxas"` no registry, como D-TAT-4 e D-CCRF-4. | user, 07/12 |
| **D-TIT-6** | **Identidade = (AIIM, recurso, data de publicação)**, todos da grade. O TIT não numera acórdãos. Título no molde `ACÓRDÃO AIIM 4103484-3 RECURSO ORDINÁRIO 04/11/2026`; arquivo = slug do título (§6). | user, 07/12 |
| **D-TIT-7** | **Link = a consulta filtrada pelo processo**: `ConsultarVotos.aspx?instancia=2&processo=<processo>`. Abre por GET a grade com **todos os acórdãos daquele processo**; o PDF sai de lá com um clique (§3). Não existe URL por acórdão. | user, 07/12 |
| **D-TIT-8** | `## resumo` = a ementa inteira, sem LLM (como D-CCRF-6). Vem da grade e, quando ela traz aviso, vazio ou `¿`, do bloco `Ementa:` do PDF. `## corpo` = o texto do PDF, do cabeçalho até o resultado da `DECISÃO DA CÂMARA`, sem a lista de juízes e sem a folha final do autuado, que traz IE e CNPJ (§5). | user, 07/12 |
| **D-TIT-9** | **O cache guarda o texto extraído, não o PDF**: ~350 MB em vez de ~2–3 GB (§3). | user, 07/12 |

## 2. Fontes avaliadas

| Fonte | Veredito | Por quê |
| --- | --- | --- |
| **Consulta de Acórdãos do TIT**, `VDTIT/ConsultarVotos.aspx?instancia=2` | **escolhida** | Lista por data de publicação, sem CAPTCHA, e cada linha traz data, recurso, DRT, processo, ano, AIIM, a **ementa** e o **PDF do inteiro teor**. Está em dia: tem acórdãos publicados em 02/12/2026. |
| Diário Eletrônico, `DiarioEletronico/ConsultaPublica.aspx` | não precisa | Publica as intimações dos acórdãos; o inteiro teor está na consulta acima. |
| Extrato do processo (ePAT), `epat/extratoprocesso/PesquisarExtrato.aspx` | não precisa | Formulário por AIIM ou processo, sem CAPTCHA. Mostra o andamento, não o acórdão. |
| Portal do ePAT, `ePAT/portal/` | **descartada** | Exige certificado digital ou senha. Nunca autenticar. |
| Página do TIT no portal, `portal.fazenda.sp.gov.br/servicos/tit` | não serve | SharePoint com atos e avisos; os serviços vêm da mesma lista que o scraper de serviços de SP já lê. |

## 3. Acesso

- **Host:** `www.fazenda.sp.gov.br`, IIS 10 com ASP.NET 4 WebForms (sessão `ASP.NET_SessionId`). A
  cadeia TLS vem completa (GlobalSign Atlas R46 → Root R46) e valida sem anchor embutido. Responde
  em 0,2–0,5 s.
- **Formulário:** GET da página → POST com `__VIEWSTATE`, `__EVENTVALIDATION` e os filtros (data
  inicial e final de publicação, recurso, AIIM, DRT, processo, ano, trecho da ementa). Os dois
  `select` mandam `0` para "Selecione": vazio faz o `__EVENTVALIDATION` recusar o POST, e a resposta
  é a página genérica de erro. O RS pareceres (`auli-scraper-rs/src/pareceres.rs`) já faz
  postback de WebForms e é o molde.
- **Grade:** **6 linhas por página**, paginador numérico de 10 em 10 com `...` (postback
  `__doPostBack('…gdvEntidade','Page$N')`). **A grade não vem ordenada por data**: o ano de 2026
  começa em 25/02 e termina em 16/09, mas a soma dos 12 meses (1.971) fecha com o ano. Não há teto
  de linhas.
- **PDF:** postback do `lnkArquivo` da linha, a partir da página em que ela está. A resposta é o
  próprio PDF (`200`, `application/pdf`, `attachment;filename=<processo>.pdf`), sem redirect. Por
  isso não existe URL por acórdão.
- **Link por processo:** `ConsultarVotos.aspx?instancia=2&processo=<processo>` filtra por **GET** e
  devolve a grade com todos os acórdãos daquele processo (o `4103484` traz 5, de 2018 a 2026). O
  parâmetro `AIIM` não filtra; `processo` filtra. É o link proposto (D-TIT-7).
- **Custo da 1ª rodada:** ~2.630 páginas de grade + ~14.000 PDFs, cada pedido com 1 s de cortesia →
  **~6–7 h**. As seguintes listam só uma janela recente (§6) e baixam os novos: minutos.
- **Cache:** os PDFs medem de 80 KB (2026, gerados pelo ePAT/iText) a ~300 KB (2020–2021). Os
  ~14.000 dariam 2–3 GB. O texto extraído tem mediana de 19 mil caracteres, ~350 MB ao todo
  (D-TIT-9).
- **UA e cortesia:** os de sempre da frota (AuliBot, ≥ 1 s, nunca autenticar). As sondagens deste
  estudo usaram o UA padrão do curl e do Python, um pedido por vez.

## 4. O acervo

Linhas por ano de publicação (varredura de 07/12/2026, contando a última página de cada ano):

| Ano | Linhas |
| --- | ---: |
| 2020 | 2.018 |
| 2021 | 3.550 |
| 2022 | 1.728 |
| 2023 | 2.610 |
| 2024 | 1.809 |
| 2025 | 2.098 |
| 2026 (até 07/12) | 1.971 |
| **Total** | **15.784** |

O que as linhas são, numa amostra de 1.587 (um mês de cada ano: 08/2020, 06/2021 a 06/2025 e
09/2026), extrapolado para o recorte:

| Categoria | Amostra | % | Recorte (~) | Proposta |
| --- | ---: | ---: | ---: | --- |
| Eletrônico, ementa da grade | 1.257 | 79,2% | 12.500 | entra |
| Eletrônico, grade com aviso "Ficam as partes intimadas… retorno dos autos" (anulação) | 89 | 5,6% | 885 | entra, ementa do PDF |
| Físico, PDF escaneado, com ementa na grade | 48 | 3,0% | 475 | entra só com a ementa (D-TIT-4) |
| Conversão do julgamento em diligência | 181 | 11,4% | 1.800 | fora |
| Aviso sem acórdão (interrupção por pagamento, admissibilidade, DTJ) | 7 | 0,4% | 70 | fora |
| Físico sem ementa | 5 | 0,3% | 50 | fora |

**Entram ~13.860 acórdãos**, mais que os 10.906 dos três tribunais de hoje somados.

- **Recurso:** ordinário 640, especial 580 (Câmara Superior), ordinário/ofício 178, retificação
  112, ofício 65, `DEFESA` 10, reforma 1, `PETIÇÃO` 1. Os `DEFESA` e `PETIÇÃO` são despacho ou
  decisão de primeira instância que aparecem nesta lista (D-TIT-3).
- **Físico x eletrônico:** no físico, o número do processo é o da DRT (`26251/2009`) e difere do
  AIIM (`3107964-7`). No eletrônico, o processo é o AIIM sem o dígito. Os físicos são quase zero em
  2020–2023 e sobem a 7–17% em 2024–2026, o estoque antigo chegando a julgamento. Um AIIM da série
  3 com processo igual ao AIIM é eletrônico e tem texto.
- **Tributo** (pelo começo da ementa): ICMS 1.120, ITCMD 33, o resto sem prefixo.
- **Identidade:** (AIIM, recurso, data) não se repete nas 1.587 linhas. O AIIM sozinho se repete
  (71 AIIMs com mais de uma linha), porque o mesmo auto passa por ordinário, especial e
  retificação.

## 5. Estrutura do documento

Amostra: 25 PDFs eletrônicos (2020, 2021, 2025, 2026, todos os tipos de recurso) e 3 físicos.

1. **Cabeçalho:** `DRT | Número | Ano | AIIM | Câmara` (ex.: `SEGUNDA CÂMARA JULGADORA`, `CÂMARA
   SUPERIOR`), `Tipo de Impugnação`, `Recorrente`, `Recorrido`, `Responsáveis Solidários`,
   `Relator`, `Sustentação Oral Requerida`.
2. **Voto:** `VOTO INICIAL DO RELATOR - Juiz: <nome>`, `Ementa:`, `Relatório e Voto:` (com
   `RELATÓRIO` e `VOTO`). Há acórdãos com mais de um voto (relator substituído, `VOTO DE VISTA`,
   `VOTO DE PREFERÊNCIA`), cada um com sua ementa.
3. **Decisão:** `DECISÃO DA CÂMARA` com o resultado por recurso
   (`RECURSO ORDINÁRIO: Conhecido Integralmente. Parcialmente Provido.`), o voto vencedor e
   `JUÍZES QUE ACOMPANHARAM O VOTO DO RELATOR`, ausentes e impedidos, e a data.
4. **Folha final:** `AUTUADO`, nome, **IE, CNPJ e localidade**, e o carimbo
   `JULGAMENTO NA CÂMARA DO TIT COM CERTIFICADO DIGITAL`.

O layout do texto é o mesmo de 2020 a 2026, embora o gerador do PDF varie (nenhum declarado em
2020–2021, PDFium em 2025, ePAT/iText em 2026). O cabeçalho
institucional aparece três vezes (início, decisão, folha final), e não por página.

**Tamanho:** de 5 a 124 mil caracteres de texto (`pdftotext -layout`), mediana 19 mil; de 4 a 47
páginas. O vetor das coleções de jurisprudência é título + ementa + resumo (`auli-contract`), então
o corpo longo pesa no disco e no `obter_acordao`, não na vetorização.

**Ementa da grade x PDF:** a grade traz a ementa publicada. Ela falha em três casos, e aí vale o
bloco `Ementa:` do PDF:
- aviso no lugar da ementa (`Ficam as partes intimadas de que foi proferida decisão pela Câmara…
  determinando o retorno dos autos…`): o PDF tem a ementa de verdade (ex.: `ICMS. Defesa
  intempestiva… Anulada a decisão anterior.`);
- ementa vazia;
- `¿` no lugar do travessão (`ICMS ¿ I.1 ¿ Crédito indevido…`), visto em processos físicos.

**Processo físico:** o PDF é imagem (2 a 10 páginas, nenhuma fonte, `pdftotext` devolve vazio). O
`tesseract` não está instalado.

**Dados pessoais:** o cabeçalho traz recorrente e responsáveis (empresas e, no ITCMD, pessoas
físicas). O corpo cita CPF de responsáveis solidários e advogados (3 de 25 PDFs da amostra). É o
caso do TARF (183 acórdãos com CPF) e do TAT (319): o acervo fica como publicado, e o `auli-anon`
anonimiza no caminho até o LLM (`docs/ESTUDO-SC-TAT.md` §6). A folha final com IE e CNPJ sai do
corpo por não acrescentar nada (D-TIT-8).

## 6. Encaixe no Auli

- **Registry** (`config/registry.toml`, entidade `sp`): `collections` ganha `acordaos`, com
  `tribunal = "TIT"`, `tribunal_nome` e `prompt_acordaos = "prompts/sp-acordaos.txt"`. UI, MCP
  (`buscar_acordaos` com `uf = "SP"`) e chat passam a enxergar a coleção sem código novo.
- **Scraper:** módulo `acordaos.rs` no `auli-scraper-sp`, subcomando `auli-scraper-sp acordaos`.
  UA e cortesia vêm de `crate::pareceres`, a cortesia só conta depois de ir à rede, e vale "existe ⇒
  pula". Para cada janela de datas: GET + POST de busca, página a página; em cada página, baixa o
  PDF das linhas que entram e ainda não têm `.md`; `kit::pdf::extrair` dá o texto.
- **Janela:** a 1ª rodada varre mês a mês de 01/2020 até hoje. As seguintes varrem só os últimos
  ~90 dias, **sempre ao vivo** (a lição do SC #248 e do SP/PR #251), com uma opção `--desde` para
  repetir a varredura completa.
- **Guardas:** resposta do `lnkArquivo` tem de ser `application/pdf` começando com `%PDF`; o
  cabeçalho do PDF tem de casar com a linha (AIIM) e trazer uma câmara do TIT; identidade
  repetida na mesma rodada aborta; mínimo de `.md` depois da rodada completa (`MIN = 12.500`).
- **Saída:** `data/sp/docs/acordaos/<slug>.md`, com o mesmo `DocHeader` do RS, de SC e do PR:
  - `titulo`: `ACÓRDÃO AIIM 4103484-3 RECURSO ORDINÁRIO 04/11/2026`;
  - `trilha`: vazia (`mddoc::cabecalho_jurisprudencia`);
  - `ementa`: a ementa até ~300 caracteres, cortada no fim de uma frase. A do TIT é um parágrafo
    só e costuma começar por `ICMS.`, então a 1ª frase sozinha (o molde do CCRF) não diria nada;
  - `link`: `…/VDTIT/ConsultarVotos.aspx?instancia=2&processo=4103484`.
- **Packs:** `scripts/build-packs.sh sp acordaos`. ~13.860 registros vetorizam em ~1 h (a migração
  de 38.000 levou 2 h 35 min).

## 7. Plano

1. **Scraper:** busca, paginação, PDF, extração e gravação do `.md`. Testes de unidade sobre HTML e
   texto fixos:
   - a grade (6 colunas úteis, ementa com quebras de linha, `linha_grid` e `linha_grid_alt`);
   - o paginador com `...` dos dois lados;
   - as regras de exclusão (diligência, avisos, `DEFESA`, `PETIÇÃO`);
   - ementa da grade x PDF (aviso, vazia, `¿`);
   - o recorte do corpo (sem juízes, sem a folha do autuado) com um e com vários votos;
   - processo físico só com ementa.
2. **Coleta real** (o user roda, ~6–7 h): verificar ~13.860 `.md`, zero identidades repetidas,
   zero PDFs sem texto entre os eletrônicos e zero `¿` restantes.
3. **Registry + packs + boot de laboratório** (porta 3999).
4. **Ponta a ponta:** `buscar_acordaos` com `uf = "SP"` e a aba "Acórdãos" de SP.
5. **Docs:** este estudo (resultado), `auli_operations.md`, manuais (a lista de tribunais e os
   totais).

## 8. Riscos e pendências

- **Sem URL por acórdão.** O link leva à lista do processo, não ao acórdão. Para um processo com
  vários acórdãos, quem chega escolhe o certo pela data e pelo recurso, que estão no título.
- **Processo físico com número repetido.** O número da DRT (`26251`) pode se repetir entre anos e
  DRTs; o link por processo traria acórdãos de outro auto. Não apareceu na amostra (o `26251` só
  traz o AIIM 3107964-7). Os físicos são ~3% e entram só com a ementa.
- **OCR dos físicos.** Daria o inteiro teor de ~475 acórdãos, mas pede `tesseract` (pacote novo na
  máquina e na doc de operação) e revisão da qualidade. Fica para depois, se fizer falta.
- **A grade não vem por data.** A paginação dentro de uma janela é estável entre pedidos da mesma
  sessão (a soma mensal fecha com o ano), mas a ordem pode mudar entre rodadas. A identidade não
  depende dela.
- **`¿` na grade.** Visto só em físicos, que não têm PDF legível. Proposta: trocar ` ¿ ` por ` – `,
  que é o que o contexto mostra em todos os casos vistos.
- **Volume.** O maior acervo de acórdãos do Auli, ~27% maior que os outros três somados. A aba
  "Acórdãos" de SP lista ~13.860 itens; o índice do frontend (`sp-acordaos-index.json`) deve ficar
  perto de 18 MB (1,3 KB por item, como o do PR, que tem 3,4 MB).

## 9. Achados laterais (fora do escopo)

- **Decisões das DTJs** (primeira instância): `ConsultarVotos.aspx?instancia=1`, o serviço
  "Jurisprudência – Inteiro Teor das Decisões das DTJs" do catálogo de SP. Mesma ferramenta, outra
  instância.
- **Pauta de julgamentos** (`pauta/pages/ConsultaPauta.aspx`), por câmara.
- A amostra deste estudo (linhas da grade de 7 meses e as contagens) está em
  `data/sp/arquivo/estudo-tit-2026-12-07/`, fora do git.

## 10. Implementação (07/12, janela 09–12/2026)

Rodada curta `auli-scraper-sp acordaos --desde 2026-09`, antes da coleta completa:

- **Contagem:** 814 linhas, 666 entram (10 só com a ementa) e 148 ficam de fora:
  - 130 conversões em diligência;
  - 13 processos físicos sem ementa;
  - 2 despachos de admissibilidade (ver abaixo);
  - 2 de primeira instância;
  - 1 aviso sem acórdão.
- **Resultado:** 665 `.md` e 1 falha. Setembro bate linha a linha com a amostra do §4: 283 linhas, 236 entram, 43 diligências.
- **Ritmo:** ~47 acórdãos por minuto com a cortesia de 1 s, o que dá ~5 h para os ~13.860.

O que o estudo não tinha visto:

1. **PDF composto.** O mesmo arquivo junta mais de um julgamento do recurso: o voto de vista e uma decisão, depois o voto do relator e outra decisão. Foram 7 dos 655 PDFs.
   - Um deles (4063524-7) abre pelo voto de vista, e a tabela `DRT Número Ano AIIM Câmara` só aparece na linha 246.
   - Por isso a guarda confere o AIIM e a câmara na linha de dados da 1ª tabela, onde quer que ela esteja.
   - O corpo vai até a última linha `AUTUADO` e limpa cada página de decisão: as listas de juízes e a data que fecha a decisão.
2. **Decisão citada no voto.** Votos de retificação e de recurso especial transcrevem a decisão anterior. Foram 6 citações em 5 PDFs.
   - Na página de decisão do TIT, o título `DECISÃO DA CÂMARA` vem centrado. Na citação, vem rente à margem, ou com texto na mesma linha.
   - Só o título centrado abre a limpeza. Tratar a citação como decisão comia o texto do voto que vinha depois da lista de juízes (10 linhas em 2 PDFs).
   - Um voto também pode ter uma seção `AUTUADO` (4046667-0), por isso o corte é na última.
   - Todos os 655 PDFs têm a página de decisão centrada.
3. **Despacho de admissibilidade.** A grade traz `Intimação de Despacho. Defiro o processamento do Recurso Especial…` no lugar da ementa.
   - Foram 2 casos em 11/2026, ambos físicos, e nenhum na amostra do §4.
   - Não é acórdão, então fica de fora (D-TIT-3).
4. **PDF de outro AIIM.** A linha do 4077086-2 (27/11/2026, arquivo `4077086.pdf`) serve o acórdão do 4077080-1, da Câmara Superior.
   - É erro da fonte. A guarda recusa, e a linha conta como falha.
   - O texto sai do cache, para que a próxima rodada baixe o arquivo de novo caso o TIT o corrija.

**Qualidade dos 665 `.md`:**

- Nenhum `¿`, nenhuma ementa ou resumo vazio e nenhuma folha do autuado.
- `JUÍZES QUE ACOMPANHARAM` sobra em 5 corpos, sempre em decisão citada num voto, que é texto do voto.
- 14 corpos terminam em `Converter o julgamento em diligência`. É o voto vencido de quem propôs a diligência; a decisão é de mérito.
- CNPJs aparecem no relatório de 3 acórdãos, como publicados (§5).
- O corpo tem mediana de 25 mil caracteres e máximo de 463 mil. O maior é o 4046667-0, que transcreve o processo; a amostra do §5 ia até 124 mil.

**Laboratório:** `AULI_DATA_DIR` numa cópia de `data/sp`, com os binários da main e o registry do branch.

- `auli update --kind acordaos` vetorizou os 665 em 2 min 36 s (~4,3 por segundo, ~54 min para 13.860).
- O índice ficou com 790 KB, 1,2 KB por item, ~16,5 MB no recorte.
- O boot validou o manifesto.
- Com `uf = "SP"`, responderam `listar_entidades`, `buscar_acordaos`, `obter_acordao`, `buscar_pareceres` com `colecao = "acordaos"` e `/v1/acordaos/list?entity=sp`.

A coleta completa está no §11.

## 11. Coleta completa (08/12, `--desde 2020-01`)

A 1ª passada levou 4 h 45 min. As três seguintes (~55 min cada, a paginação inteira e só as falhas
baixadas de novo) foram para os achados abaixo, corrigidos entre uma e outra.

- **Contagem:** 15.785 linhas (o §4 contou 15.784; 1 publicada em 08/12). Entram 13.820 e ficam de fora 1.965:
  - 1.803 conversões em diligência;
  - 89 processos físicos sem ementa;
  - 45 de primeira instância;
  - 19 avisos sem acórdão;
  - 9 despachos de admissibilidade.
- **Resultado:** 13.760 `.md` (99,6% dos que entram) e 60 falhas.
  - Por ano: 2020 1.694, 2021 3.155, 2022 1.549, 2023 2.256, 2024 1.634, 2025 1.839, 2026 1.633.
  - Só com a ementa: 199, sendo 158 processos físicos e 41 PDFs sem texto legível (achado 6).
  - O §4 estimava 475 físicos com ementa; a amostra de 1 mês por ano superestimou.

O que a coleta completa mostrou:

5. **PDF sem `ToUnicode`.** Na 1ª passada, 210 PDFs falharam na guarda: 28 de 2020, 92 de 2021, 72 de 2022 e poucos depois.
   - São do PDFCreator, com fontes TrueType sem a tabela `ToUnicode`, e o `pdftotext` devolve o número do glifo no lugar da letra: `'57 1~PHUR $QR $,,0 &kPDUD` é `DRT Número Ano AIIM Câmara`. O Ghostscript devolve o mesmo.
   - As fontes (Arial, Times New Roman, Verdana) seguem a ordem padrão do Macintosh: do espaço ao til, letra = glifo + 29; acima, uma tabela das letras e sinais do português, conferida no `cmap` das dez variantes instaladas, que concordam.
   - O texto decodificado sai limpo. Perdem-se o `(`, o `)` e o apóstrofo, que o `pdftotext` descarta (são os glifos 10–12, controles), e o `=` (glifo 32) vira espaço.
   - A decodificação só roda quando o texto cru falha na guarda, e o texto decodificado tem de passar nela.
   - Entraram 124 na 2ª passada e mais 17 na 3ª: estes pediam 7 glifos raros (Ü, è, ñ, ´, ‹, ¸, e o · do glifo 257) ou tinham invisíveis no meio da palavra (glifos 894 e 3.033), que saem do texto.
6. **Corpo noutra fonte.** Em 58 desses PDFs, o voto está numa fonte de outra ordem de glifos (Calibri, pelo padrão: minúsculas acima de 256, maiúsculas dentro da faixa ASCII com outro sentido). Não se lê assim, e a fonte embutida não traz `cmap` nem `post`.
   - Critério: mais de 1 glifo ilegível por mil letras. Os 17 legíveis do achado 5 têm no máximo 0,005%; os 58, de 0,3% a 700%.
   - A grade desses 58 traz só o aviso "Ficam as partes intimadas…", não a ementa.
   - 41 têm a seção "Ementa:" em Arial, que se lê inteira: entram só com ela e o aviso de que o inteiro teor está no PDF (como o físico, D-TIT-4).
   - Nos outros 17, a ementa também está na fonte ilegível (`L/a{¤ C![Ç!` é `ICMS`), e ficam como falha.
7. **PDF digitalizado de processo eletrônico.** 32, sem texto. Nenhum tem ementa na grade: 31 ficam como falha.
   - O 32º trazia na grade `Intimação de Julgamento.`, um aviso sem acórdão, que passou a ficar de fora.
8. **Câmara com nome longo.** `DÉCIMA SEGUNDA CÂMARA` quebra a linha antes de `JULGADORA` (4101261-6): a guarda aceita a linha de dados que termina em `CÂMARA`.

**As 60 falhas**, que se repetem a cada `--desde 2020-01`, todas por causa conhecida:

| Causa | Quantos |
| --- | ---: |
| PDF digitalizado, sem ementa na grade (achado 7) | 31 |
| Corpo e ementa na fonte ilegível (achado 6) | 17 |
| PDF de outro AIIM: 4007427-4 (serve o 4098304-3), 4146766-8 (4146765-6), 4140568-7 (4138576-7), 4124556-8 (4124555-6), 4077086-2 (4077080-1) | 5 |
| Despacho ou decisão de primeira instância (DTJ) servido como acórdão: 4136385-1, 5010983-2, 5022887-0, 5059339-0 | 4 |
| Texto sem conserto: codificação própria do subconjunto (4077127-1, 4139467-7) e OCR ruim (4000114-3) | 3 |

O OCR do §8 recuperaria parte dos 48 primeiros.

**Qualidade dos 13.760 `.md`:**

- Nenhum título repetido, nenhuma ementa ou resumo vazio e nenhum glifo ilegível (`U+FFFD`) ou controle no texto.
- Um `¿` (4129970-0) está no texto do próprio PDF, como publicado.
- Uma linha `AUTUADO` aparece no meio de 11 corpos: é o título de seção de um voto (as alegações do autuado), não a folha final.
- O corpo tem mediana de 19,9 mil caracteres. 15 passam de 300 KB, e o maior (4124680-9) tem 1,1 MB: o voto transcreve o processo. O vetor é título, ementa e resumo, sem o corpo.
- 6 ementas dizem que o julgamento foi convertido em diligência com outras palavras ("JULGAMENTO CONVERTIDO EM DILIGÊNCIA.", "Diligência à Presidência…"). Passam pelo filtro, que só conhece a frase exata da grade, e ficam: são decisões do TIT com texto.
- A árvore ocupa 421 MB.

**Falta:** os packs (`scripts/build-packs.sh sp acordaos`, ~1 h para 13.760) depois do merge, e os manuais.
