# ESTUDO — Soluções de consulta da SEFAZ-AL e acórdãos do TATE/AL (coleções `consultas` e `acordaos` da entidade `al`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar (só a regra dos nomes, na D-ALCON-7, já está aprovada). O coletor das consultas está pronto e validado sem
rede (§10); o dos acórdãos fica para depois.
**Órgão:** a Gerência de Tributação (GTR) da SEFAZ-AL escreve o parecer que responde à consulta fiscal, e a
Superintendência Especial da Receita Estadual (SURE) homologa a solução (arts. 56 a 59 da Lei nº 6.771/2006). O TATE
(Tribunal Administrativo de Tributos Estaduais, até 2023 o CTE, Conselho Tributário Estadual) julga em 2ª instância os
lançamentos, em duas câmaras e no Pleno. Faz em Alagoas o papel do TARF no RS, do TAT em SC e no MS e do TATE em PE.
**Hoje a `al` tem** só `servicos`. As FAQs foram adiadas em 06/11/2026, porque o site institucional está em manutenção.

**Como foi feito:** cerca de 350 requisições em 24 e 25/12/2026, com um nome de cliente genérico (`estudo-probe/1.0`),
uma por vez em cada endereço e com 1 s ou mais entre elas. Foram ~180 ao `gcs2.sefaz.al.gov.br` (as 165 consultas, o
`robots.txt` e um link aberto num navegador de verdade, identificado com o mesmo nome) e ~170 ao
`diario.imprensaoficial.al.gov.br` (132 buscas e 38 edições), além das 17 páginas da lista de consultas e de 5 edições
baixadas na triagem de 24/12. **As 165 consultas foram baixadas todas**: os números dos §4.1 e §5.1 são contagens. **Dos
acórdãos, foram lidas 40 edições do Diário Oficial de 2021 a 2026, com 208 acórdãos**: 30 sorteadas com espaço igual
dentro de cada ano (5 por ano), a mais cheia de cada ano e 4 da triagem; mais 3 edições de 2020, à parte. Os números dos
§4.2 e §5.2 são dessa amostra, e os totais do acervo são estimativas. O AuliBot não foi testado nestes endereços,
porque o UA dele leva um e-mail que a sessão do Claude não envia. Nada foi gravado em `data/`.

> **TL;DR: as duas fontes servem, e nenhuma pede OCR. As consultas são simples e pequenas; os acórdãos só existem dentro
> do Diário Oficial, mas dá para recortá-los com segurança.**
>
> - **Consultas: 165 de 2020 em diante**, numa API aberta em JSON, com o parecer inteiro em PDF com texto (163), em
>   HTML (1) ou só a ementa (1). A 1ª coleta são ~182 requisições, ~47 MB e ~8 min.
> - **O link da consulta abre no navegador** (conferido): baixa o PDF e fecha a aba sozinho 2 s depois (D-ALCON-8).
> - **O consulente vem escondido com "XXXX"**, mas o CNPJ escapou em 7 das 165, e em 1 o nome da empresa também.
> - **A numeração mudou no fim de 2024:** antes era a ordem de publicação no ano; desde 30/12/2024 é o número da
>   "Ementa SURE". A lista tem 2 erros, que o nome do arquivo corrige (D-ALCON-3).
> - **Acórdãos: ~1.500 a 1.700 com número de 2020 em diante (estimativa)**, publicados como avisos no Diário Oficial, com
>   a ementa e a decisão. O relatório e o voto não são publicados. O recorte achou **208 de 208** avisos com um número só,
>   uma ementa e uma decisão cada um, salvo 1 partido e 1 com outra redação.
> - **O custo é o Diário inteiro:** 597 edições, ~4,5 GB e ~1h50 na 1ª coleta (estimativa); depois, ~6 edições por mês.
> - **O texto das edições de 2024 em diante perde a letra "f" antes de "i" e "l"** ("iscal", "ica") em 60 dos 97 avisos
>   desses anos. Uma lista de palavras a repõe (D-TATEAL-8).
> - **Recomendação:** as consultas agora, num PR; os acórdãos depois, em outro PR.

## 1. Decisões (propostas)

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-ALCON-1** | **As soluções de consulta de 2020 em diante entram na coleção `consultas` da `al`, num PR só** (scraper, registry, prompt, aba e MCP). São 165. Entram também as 14 consultas internas (de outro setor da SEFAZ), que o portal publica na mesma lista. Ficam de fora as 139 de 2005 a 2019, como o corte de 2020 dos outros estados. | precedente |
| **D-ALCON-2** | **Fonte:** a API do GCS, o sistema de legislação da SEFAZ-AL. `POST https://gcs2.sefaz.al.gov.br/sfz-gcs-api/api/administrativo/documento/consultar?pagina=N` com `{"especieLegislativa":"TIP114","codigoCategoria":"CAT001","periodoInicial":"2020-01-01T00:00:00.000-0300","periodoFinal":"…"}` (10 por página, da mais nova para a mais velha, até vir uma vazia; hoje 17 e a vazia), e um `GET /sfz-gcs-api/api/documentos/visualizarDocumento?acess=1&key=<chave codificada duas vezes>` por consulta, que devolve o PDF em base64. **A lista vai sempre inteira à rede**; o texto do PDF fica em `cache/consultas/`, e a rodada só baixa a chave que ainda não tem `.md`. | medição |
| **D-ALCON-3** | **Identidade = (número, ano) da lista: `numeroDocumento` e o ano de `dataPublicacao`.** Os 165 são distintos. O PDF não serve para conferir, porque em 140 de 163 o número vem apagado ("PARECER GTR Nº XXXX"). O nome do arquivo corrige 2 casos: a "Consulta 011" de 2022, que a lista chama de 622 (o número do parecer), é a **11/2022**; e a "SURE N.º 292-25", publicada em 01/01/2026, é a **292/2025**. As regras: nome que começa por "Consulta NNN" vale para o número; nome com o ano anterior vale para o ano só quando a publicação é de janeiro. Outros 3 nomes trazem "-24" em abril de 2025, no meio da sequência de 2025: são erro do nome, e fica 2025. | medição |
| **D-ALCON-4** | **Título `Solução de Consulta nº 349/2026`**, sem zeros à esquerda. É o nome que o portal dá ("Solução de Consultas") no singular. O `indice.rs` já o lê como (2026, 349), conferido com a função de hoje; só ganha o caso de teste. | medição |
| **D-ALCON-5** | **Texto gravado:** `ementa` = a do PDF, achada pela ementa da lista (que em 40 vem cortada, com "..." ou "(...)", e em 56 troca traço e aspas por "¿"). `## resumo` = sinopse do LLM, como nos outros estados. `## corpo` = do fim da ementa até a linha da data ou a primeira marca de assinatura ("De acordo:", "Documento assinado eletronicamente"), sem elas. Sai o cabeçalho (processo, interessado, CNPJ, número do parecer: quase tudo "XXXX") e saem os nomes dos auditores. As notas, que em 10 vêm depois das assinaturas ("[1] …" em 8, "1 …" em 2), voltam ao fim do corpo. As linhas do PDF são juntadas em parágrafos. | medição |
| **D-ALCON-6** | **As 2 sem PDF entram:** a 7/2022 tem o parecer inteiro em HTML na própria resposta (`listaParticaoDocumento`), lido pelo `kit::html`; a 6/2022 só tem a ementa, que vira também o corpo. Outra que venha só com a ementa fica na lista de fora e é pedida de novo na rodada seguinte, porque o arquivo pode ainda não ter subido. As duas têm o mesmo link. | medição |
| **D-ALCON-7** | **O CNPJ e a inscrição estadual no texto viram "XXXX"**, a marca que o próprio texto usa, como a D-GOCON-7. O CNPJ escapou em 6 PDFs e no HTML da 7/2022, e a inscrição em 5 PDFs. Na 7/2022 o nome da empresa também está aberto na linha "INTERESSADO:": o coletor o troca por "XXXX" no texto todo. Nenhum CPF no parecer; o de um servidor aparece no rodapé do editor na 12/2021, que sai com as assinaturas. O nome do arquivo não vai para o `.md`, porque um deles traz o nome da empresa. **Nome de pessoa e placa de veículo saem** pela regra da D-TARFDF-9, com o módulo `kit::pessoais`: viram "[NOME OMITIDO]" e "[PLACA OMITIDA]" na ementa e no corpo, e a pessoa que aparecer aberta na linha "INTERESSADO:" sai também do texto. O nome de empresa no meio do texto fica, e o de quem fala pelo Estado (auditor, secretário, ministro) também. | medição, precedente; nomes: **aprovada pelo mantenedor em 25/12/2026** |
| **D-ALCON-8** | **`link` = `https://gcs2.sefaz.al.gov.br/#/documentos/visualizar-documento?acess=1&key=<chave codificada uma vez>`**, a página que o próprio portal abre. Conferido num navegador: ela baixa o PDF, idêntico ao da API, e fecha a aba 2 s depois. O leitor recebe o arquivo, como nos pareceres de Goiás (D-GOCON-8). O endereço da API não serve: mostra o JSON. A chave tem de ir com `+`, `/` e `=` codificados (`%2B`, `%2F`, `%3D`). | medição |
| **D-ALCON-9** | **As duas publicações do mesmo parecer ficam** (a 8/2024 e a 11/2024, textos 99,5% iguais): o portal deu um número a cada uma, e juntar pediria uma regra para um caso só. | a decidir |
| **D-ALCON-10** | **Registry:** `prompt_consultas = "prompts/al-consultas.txt"`, `rotulo_consulta = "Solução de Consulta"` e `consultas` em `collections`. O prompt diz que o parecer é da Gerência de Tributação, que a SURE o homologa, que ele se baseia na legislação da época (Lei nº 5.900/1996, RICMS/AL, Lei nº 6.771/2006), que até 2024 o número é a ordem de publicação, e como citar. | precedente |
| **D-ALCON-11** | **O aviso de nulidade fica.** A 5/2026 traz no alto do PDF, junto do cabeçalho que sai, "PARECER NULO CONFORME SOLUÇÃO DE CONSULTA N.º 60/2026, PUBLICADA NO DOEAL EM 16/03/2026." O coletor põe a frase no começo da ementa e do corpo, e o prompt manda dizer que o entendimento foi anulado. A lista não tem campo para isso. **A 280/2026 também foi anulada, e o PDF dela não o diz:** quem diz é a ementa da 296/2026 ("NULIDADE DO PARECER GTR N.º 219/2026"). O coletor acha a anulada pelo número do parecer no nome do arquivo e lhe põe o mesmo aviso, com o número da que a anulou. | medição |

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-TATEAL-1** | **Os acórdãos do TATE entram na coleção `acordaos` da `al`, num PR próprio, depois do das consultas.** O recorte é seguro (§5.2); o que pesa é a 1ª coleta, de ~4,5 GB de Diário Oficial. A alternativa é esperar o site da SEFAZ-AL voltar, sem saber se ele terá os acórdãos. | a decidir |
| **D-TATEAL-2** | **Recorte: o ano do número, de 2020 em diante** (168 dos 208 da amostra, 81%). Os outros 40 têm número de 2013 a 2019 e saíram no Diário de 2021 a 2026, com até 10 anos de atraso. O corte pela publicação os traria (300 a 400, estimativa), mas são julgados antigos, que os outros tribunais também deixam de fora. | a decidir |
| **D-TATEAL-3** | **Fonte: a busca do Diário Oficial, que indexa página por página**, e a edição em PDF. `POST …/apinova/api/editions/searchES?page=N&bucket_size=15`, com duas frases exatas: "dar conhecimento sobre acórdão proferido" (1.135 páginas) e "acordam os membros" (pega o aviso com outra redação: 3 edições de 2023 e 2024). Depois, um `GET …/editions/viewPdf/<edição>` por edição. A rodada de atualização busca dos 60 dias antes da última edição lida até hoje, e só baixa edição nova. O cache guarda o texto dos avisos, não o PDF. | medição |
| **D-TATEAL-4** | **Identidade = (órgão, número, ano)**, com o órgão entre 1ª Câmara, 2ª Câmara e Pleno: cada um tem a sua numeração (o 14/2022 existe na 1ª e na 2ª). O órgão vem do título do aviso ou, quando falta ("ACÓRDÃO Nº 66/2025", "DA CÂMARA DO CTE", 25 de 208), do "ACORDAM os membros da…". Aviso repetido com o mesmo texto conta uma vez (2 na amostra). O mesmo número com processos diferentes (2 na amostra) são dois acórdãos: o segundo a ser publicado leva `-A` depois do ano, como a retificação da BA. | medição |
| **D-TATEAL-5** | **Título `Acórdão TATE/AL 1ª Câmara nº 165/2026` e `Acórdão TATE/AL Pleno nº 120/2024`**, sem zeros à esquerda. O "/AL" separa do TATE de Pernambuco. Os do antigo CTE levam o mesmo título. O `indice.rs` já lê (2026, 165) e (2024, 120), conferido com a função de hoje; só ganha os casos de teste. | medição, precedente |
| **D-TATEAL-6** | **Resultado por extenso, sobre a cobrança, só quando a ementa ou a decisão o diz do lançamento:** "LANÇAMENTO PROCEDENTE" vira "cobrança mantida", "IMPROCEDENTE" vira "cobrança cancelada", "PROCEDENTE EM PARTE" vira "cobrança mantida em parte" "LANÇAMENTO NULO" vira "cobrança anulada" e "CRÉDITO EXTINTO" fica como está. Vale a ementa; a decisão só quando a ementa não diz. São 160 de 208 (77%). Nos outros, o resumo repete a decisão ("conhecer do reexame necessário e negar-lhe provimento"); "provido" nunca é traduzido sozinho, porque mais da metade dos recursos é o reexame necessário, da decisão contra a Fazenda (§5.2). | medição, precedente |
| **D-TATEAL-7** | **Texto gravado:** `ementa` = a do aviso. `## resumo` montado, sem LLM: o resultado (D-TATEAL-6), o tipo do recurso, a votação, a data da sessão e a da publicação. `## corpo` = o cabeçalho (processo, auto de infração, autuado, relator, sessão), a ementa e a decisão. Saem a abertura ("O TRIBUNAL… vem dar conhecimento…"), os julgadores presentes, as assinaturas, a linha da Secretaria e o "Protocolo". A data da sessão importa: 5 dos 167 com número de 2020 em diante e data lida são de sessões de 2011 a 2019. | medição, precedente |
| **D-TATEAL-8** | **A letra "f" perdida é reposta por uma lista de palavras.** Numa das fontes do Diário, o "fi" e o "fl" juntos saem do PDF sem o "f" ("iscal", "ica", "lexibilização"). O coletor só mexe em palavra que não existe, quando existe a mesma com um "f" antes do "i" ou do "l" (273 trocas em 60 avisos na medição, nenhuma com duas saídas). "Im", "inal" e "ins", que existem dos dois jeitos, ficam com uma lista curta. | medição |
| **D-TATEAL-9** | **Os nomes das partes não são gravados**, pela regra do DF (D-TARFDF-9), que o mantenedor estendeu em 25/12/2026 a todo coletor novo (antes, a proposta era deixar como publicado): a linha da parte diz o papel, e o CNPJ (121 de 208 avisos) sai com ela; **o CPF inteiro é apagado** (6 de 208). | mantenedor, 25/12/2026 |
| **D-TATEAL-10** | **`link` = a edição na página do acórdão:** `https://diario.imprensaoficial.al.gov.br/apinova/api/editions/viewPdf/52106#page=16`. É o endereço que o próprio Diário usa nos resultados da busca; o PDF abre no navegador, na página. A página lida no PDF bate com a da busca em 208 de 208 (na mesma ou na seguinte). | medição |
| **D-TATEAL-11** | **Registry:** `tribunal = "TATE"`, `tribunal_nome = "Tribunal Administrativo de Tributos Estaduais de Alagoas"`, `prompt_acordaos = "prompts/al-acordaos.txt"` e `acordaos` em `collections`. O prompt lê o resultado no corpo (a lição do PR #291), explica o reexame necessário e diz que só a ementa e a decisão são publicadas e que até 2023 o tribunal se chamava CTE. | precedente |

## 2. Fontes avaliadas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **GCS** (`gcs2.sefaz.al.gov.br`), tipo "Solução de Consultas" | 304 consultas de 2005 a 2026, 165 de 2020 em diante, com o parecer | **a fonte das consultas** |
| Diário Oficial, "Ementa SURE" | a homologação de cada consulta, com a ementa e o nome da empresa: 685 páginas de 2021 a 2026, a maior parte de outros pedidos | fora: só a ementa, e abre o nome que o portal esconde |
| **Diário Oficial** (`diario.imprensaoficial.al.gov.br`), avisos do TATE e do CTE | a ementa e a decisão de cada acórdão | **a fonte dos acórdãos** |
| Diário Oficial, "EDITAL CTE" | em 476 páginas de 2020 a 2025, o resultado e o número do acórdão, sem ementa | fora |
| GCS, os outros 11 tipos | leis, decretos, instruções, boletins; nenhum de acórdão ou súmula | — |
| Site da SEFAZ-AL (`www.sefaz.al.gov.br`) | fechou a conexão TLS em 24 e 25/12 | fora do ar |

Nas edições lidas há 6 homologações de consulta. As 5 que dá para ligar pelo número (3 de 2024 e 2 de 2026) estão no
portal; a 6ª é de 2023, quando ele ainda não citava o número da SURE. É pouco para provar que o portal está completo, mas
não apareceu nenhuma falta.

## 3. Acesso

**Consultas (`gcs2`).** API por trás de uma página em Angular. Sem login, captcha ou cookie. TLS 1.3, cadeia
completa: a folha, a Let's Encrypt YE1, a Root YE e a ISRG Root X2 assinada pela X1. O `robots.txt` só fecha caminhos
de administração. As 165 responderam 200, em 1,8 s em média. A lista só traz o total quando se tira o `pagina` do
endereço; a data tem de ser ISO, e `dd/mm/aaaa` dá 400.

**Acórdãos (Diário Oficial).** API por trás de uma página em Vue, também sem login. TLS 1.3, cadeia completa (YR2,
Root YR, ISRG Root X1). O limite anunciado é de 120 pedidos por janela (`X-RateLimit-Limit`), que a cadência de 1 por
segundo não alcança. Não há `robots.txt`: o endereço devolve a página do site. A busca responde 404 quando não acha nada,
e isso não é erro. Cada edição tem de 12 a 364 páginas; as 38 baixadas vieram em 9,8 s em média, com ~7 MB cada.

| | Requisições | Volume | Tempo |
| --- | ---: | ---: | ---: |
| 1ª coleta das consultas | ~183 | ~47 MB | ~8 min |
| Atualização das consultas | 18 + as novas | < 1 MB | < 1 min |
| 1ª coleta dos acórdãos (estimativa) | ~750 | ~4,5 GB | ~1h50 |
| Atualização dos acórdãos, por mês (estimativa) | ~10 | ~30 MB | ~2 min |

## 4. O acervo

### 4.1 Consultas

| Ano | Consultas | Números | O que o número é |
| --- | ---: | --- | --- |
| 2020 | 4 | 1 a 4 | a ordem de publicação no ano |
| 2021 | 15 | 1 a 15 | " |
| 2022 | 15 | 1 a 15 (a 11 está como 622) | " |
| 2023 | 23 | 1 a 23 | " |
| 2024 | 44 | 1 a 43, e a 271 | a 271, de 30/12/2024, já é a "Ementa SURE" |
| 2025 | 38 (39 com a 292) | 9 a 284 (292) | o número da "Ementa SURE" |
| 2026 (até 22/12) | 26 (25 sem a 292) | 5 a 350 | " |
| **Total** | **165** | | |

- **De 2020 a 2024 a sequência é completa**, sem buraco. De 2025 em diante os números pulam porque a série da SURE inclui
  regimes especiais, benefícios e outros pedidos: das 47 "Ementas SURE" das edições lidas, só 6 são de consulta.
- **A mais nova é de 22/12/2026** (349 e 350), o mesmo dia em que a homologação saiu no Diário.
- **Campos da lista:** número, data, ementa e a chave do documento. Setor, data do documento e gênero vêm vazios.
- **Os temas** (pela ementa e pelo nome do arquivo): substituição tributária em 48, importação em 17, PRODESIN em 16,
  FECOEP em 15, diferencial de alíquotas em 10, ITCD em 3, IPVA em 1. Em 12 a ementa diz que o pedido não foi conhecido,
  foi indeferido ou não tem efeito de consulta.

### 4.2 Acórdãos

| Ano da publicação | Edições com aviso | Páginas | Avisos na amostra | Com número de 2020 em diante |
| --- | ---: | ---: | ---: | ---: |
| 2021 (desde 18/03) | 76 | 185 | 51 | 29 |
| 2022 | 142 | 304 | 36 | 19 |
| 2023 | 122 | 173 | 24 | 24 |
| 2024 | 106 | 137 | 15 | 15 |
| 2025 | 76 | 155 | 28 | 28 |
| 2026 (até 23/12) | 75 | 181 | 54 | 53 |
| **Total** | **597** | **1.135** | **208** | **168** |

- **O total é uma estimativa:** pela razão entre avisos e páginas, ~1.900 avisos, dos quais ~1.500 com número de 2020 em
  diante; só com as 30 edições sorteadas, ~2.000 e ~1.700. A triagem tinha falado em ~2.000 avisos.
- **2020 rende quase nada:** o Diário desse ano publicava sobretudo editais só com o resultado, e os 5 acórdãos com
  ementa das edições lidas têm número de 2015 a 2019. A segunda frase da busca os acha (33 páginas).
- **A busca pega tudo o que a segunda frase conhece:** das páginas de 2023 a 2026 com "acordam os membros" que se
  conferiram (593), só 3 edições do tribunal não estavam na lista da primeira frase. As outras fora dela são do Conselho
  de Segurança Pública, que usa a mesma fórmula, e o coletor as recusa por não citarem o TATE nem o CTE.
- **Por órgão:** 86 da 1ª Câmara, 88 da 2ª e 34 do Pleno.
- **Da sessão ao Diário vão 88 dias na mediana** (20 no p10 e 693 no p90, nos de número de 2020 em diante). Os
  acórdãos de número de 2026 devem seguir saindo em 2027 e depois.
- **Nem todo número tem aviso achado:** somados os maiores números vistos em cada órgão e ano, são ~3.200 de 2020 a
  2026, o dobro da estimativa. A 1ª coleta vai dizer quais faltam.

## 5. O documento

### 5.1 Consultas

Os 163 PDFs têm texto, de 2 a 11 páginas (a maioria de 3 a 5) e ~215 KB em média. O texto inteiro tem 11.452 caracteres
na mediana, de 4.269 a 41.223; o corpo recortado, 8.771 (16.685 no p90). A ordem:

1. **Cabeçalho** da SEFAZ e da Gerência de Tributação, na 1ª página (161 de 163); em 6 ele se repete em todas, em 5 deles
   com um rodapé que traz o processo ou o nome do auditor.
2. **Processo, interessado, CNPJ e inscrição**, em "XXXX" (160 de 163 têm a marca). Nas internas, o setor que perguntou.
3. **"PARECER GTR Nº XXXX"** (161), às vezes depois da ementa; também "GET", "GETRI" e "GRT".
4. **"EMENTA:"** (157; nas outras 6 falta o rótulo).
5. **O relatório, a análise e a conclusão.** "RELATÓRIO" aparece como título em 116 e "CONCLUSÃO" em 100; nas outras o
   texto é corrido, às vezes com cada pergunta seguida de "R:". Por isso o coletor não depende desses títulos.
6. **"É o parecer", a data e as assinaturas:** "Maceió/AL, na data da assinatura." (49), a data por extenso, o "De
   acordo" do chefe e da gerente (145) e a assinatura eletrônica (51).

**O que um leitor consegue, medido nas 163:**

| Trecho | Regra | Resultado |
| --- | --- | --- |
| Ementa | achar no PDF o texto da ementa da lista, comparando só letras e números | 160 de 163 |
| Ementa, os 3 que faltam (3/2022, 5/2021 e 4/2020) | a ementa da lista é outro texto: grava a da lista, e o corpo começa depois do cabeçalho | 3 |
| Fim do corpo | a data ou a 1ª marca de assinatura | 161 de 163 |
| Fim do corpo, os 2 que faltam (5/2021 e 4/2020) | a data quebra em duas linhas ("8 de fevereiro de / 2021") | 2 |
| Sobra | nomes sem "De acordo" antes: cortar também na linha "É o parecer/entendimento… superior…" seguida de um nome | 3 (349/2026, 177/2026 e 2/2024) |

**Quem responde e com que força:** o parecer "opina", e a Superintendente homologa ("homologou a solução do parecer
elaborado pela Gerência de Tributação referente à consulta fiscal"). O portal publica o parecer, sem a homologação.

**Dados pessoais:**

- Nenhum CPF no parecer. O CNPJ aparece em 6 PDFs, entre eles uma empresa pública que é a consulente, um cliente da
  consulente, uma empresa incorporada e um fundo público; em 2 ele usa outro hífen (U+2010). Também está no HTML da 7/2022, com o nome da empresa.
- Nomes de empresas no meio do texto em mais 2 ou 3 pareceres, um deles provavelmente da consulente. Não há marca que
  permita achá-los com segurança; ficam como publicados.
- Os auditores saem com as assinaturas (D-ALCON-5).

### 5.2 Acórdãos

O Diário é um PDF com texto, em **duas colunas**. Cada aviso do TATE tem a mesma forma:

1. **Abertura:** "SECRETARIA DE ESTADO DA FAZENDA / TRIBUNAL ADMINISTRATIVO DE TRIBUTOS ESTADUAIS / O TRIBUNAL… vem dar
   conhecimento sobre acórdão proferido pela 1ª CÂMARA DE JULGAMENTO…" (208 de 208).
2. **Cabeçalho:** processo (208), auto de infração (206), autuado (208), inscrição (156), CNPJ (121), tipo do recurso
   (205), relator (208) e a sessão com a data (207).
3. **Número:** "ACÓRDÃO DA 2ª CÂMARA DO TATE Nº 149/2026", com 37 grafias na amostra ("ACORDÃO", "CTE-2C Nº 278/2018",
   "ACÓRDÃO E-PAT 1ª CÂMARA…", "ACÓRDÃO Nº 66/2025"). Todas são a linha que começa por "ACÓRDÃO" e acaba em
   `número/ano`.
4. **"EMENTA:"** (201; nas outras 7 sem o rótulo), 821 caracteres na mediana.
5. **"Vistos, relatados e discutidos… ACORDAM os membros…"** (206; os outros 2 são o aviso partido e um com outra
   redação), com o que foi decidido. O valor em reais aparece em 123.
6. **"Secretaria do TATE, Maceió, em…"**, as assinaturas e **"Protocolo 1144050"**, que fecha todo aviso do Diário.

**O recorte.** De um "Protocolo" ao seguinte, começando na última abertura antes do número. Nas 40 edições saíram 211
trechos: 208 com exatamente um número; 2 termos de retificação de acórdãos de antes de 2020, que ficam de fora com aviso;
e 1 pedaço: um aviso partido ao meio por uma tabela de outro órgão, com o "Protocolo" dela, que ficou sem a decisão. O
aviso assim (tem ementa e não tem decisão) vai para a lista do coletor, sem ser gravado. O aviso inteiro tem ~2.800 caracteres na mediana e ~8.000 no máximo.

**A leitura das colunas.** O `pdftotext -raw` põe as colunas na ordem, mas gruda palavras do texto justificado
("DECLARADANADECISÃO"). Cortar a página ao meio e ler cada metade com `-layout` resolve: 3 s por edição de 364 páginas, e
nenhuma palavra grudada no trecho conferido. O kit já tem um leitor de duas colunas (`texto_em_duas_colunas`, do TAT/SC),
que não foi testado aqui. O alto da página (até ~45 pontos) tem de sair, senão entra no meio de 71 dos 208 avisos.

**A letra perdida.** 60 dos 208 avisos vêm sem o "f" de "fi" e "fl": 6 de 15 em 2024, 22 de 28 em 2025 e 32 de 54 em
2026; nenhum antes. O PDF desenha as duas letras num sinal só e não diz que letras são. Com as palavras dos avisos bons e
das 163 consultas, 273 ocorrências se resolveram sem dúvida; uma lista de português maior cobre as que faltaram ("inirmado",
"falsiicadas"). Uma das 163 consultas também usa o sinal, mas ali ele vem certo.

**O resultado.**

| O que o texto diz do lançamento | Avisos |
| --- | ---: |
| Procedente em parte | 64 |
| Procedente | 37 |
| Nulo | 32 |
| Improcedente | 16 |
| Crédito extinto | 11 |
| Não diz | 48 |

- **Quem recorre muda tudo.** O tipo é reexame necessário em 97, recurso ordinário em 61, os dois em 19 e recurso
  especial em 17. "Reexame necessário não provido" quer dizer que a decisão contra a Fazenda continua: dos 97, 21 acabam
  negados com o lançamento nulo e 10 negados com o lançamento improcedente.
- **A leitura automática da ementa e a da decisão deram resultados diferentes em 13 dos 77 avisos que o trazem nas
  duas.** Nos 8 casos lidos, a decisão quase sempre fala também da 1ª instância, da preliminar ou da cobrança que se
  segue, e a ementa fecha com o resultado final. Por isso vale a ementa. O PR confere os 13 um por um.
- **Votação:** unanimidade em 137, maioria em 34; o resto não diz ou decide por voto de qualidade.

**Dados pessoais:** a parte é empresa em ~184 dos 208; 16 cabeçalhos têm o campo CPF e 6 trazem um CPF inteiro. Nenhum
advogado no cabeçalho. Os julgadores saem com as assinaturas.

## 6. Encaixe no Auli

- **Sem `Kind` novo.** Os dois títulos já são lidos pelo `indice.rs`.
- **Dois subcomandos no `auli-scraper-al`,** fora do `all`: `consultas` (JSON, base64 e `kit::pdf`) e `acordaos` (a busca,
  as edições e o recorte). O coletor de serviços da `al` já usa o `kit` e o seu cache.
- **Registry e prompts:** D-ALCON-10 e D-TATEAL-11; o `entities.ts` regerado pelo `gen-frontend-entities.mjs`. O MCP passa
  a aceitar a `al` em `buscar_consultas` e, depois, em `buscar_acordaos`.
- **Pipeline das consultas:** `auli-scraper-al consultas` → `auli-collections al sinopse` → `build-packs.sh al consultas`.
- **Pipeline dos acórdãos:** `auli-scraper-al acordaos` → `build-packs.sh al acordaos`, sem sinopse por LLM.

## 7. Plano

1. **PR das consultas** (D-ALCON-1..11): o coletor, o registry, o prompt, a aba e o MCP. Testes com trechos pequenos e
   dados trocados por fictícios: um parecer comum, um sem "RELATÓRIO", o HTML da 7/2022, a só com ementa, as notas depois
   das assinaturas, os 2 números corrigidos e o CNPJ. Cada regra com o defeito posto de volta.
2. **Validação sem rede** sobre os 165 arquivos deste estudo: 165 documentos, e nenhum na rodada seguinte.
3. **Coleta, sinopse e pack**; restart, deploy e manuais pelo mantenedor.
4. **PR dos acórdãos** (D-TATEAL-1..11), se o mantenedor aprovar o custo: primeiro sobre as 40 edições deste estudo (208
   avisos, que são 206 acórdãos sem as 2 repetições, 166 deles com número de 2020 em diante), depois a 1ª coleta, de
   ~1h50, em 2º plano.

## 8. Riscos e pendências

- **O AuliBot não foi testado** no `gcs2` nem no Diário Oficial. Se um deles o barrar, a decisão volta ao mantenedor.
- **O link das consultas fecha a aba** depois de baixar o PDF. É o comportamento do portal, e pode estranhar a quem espera
  ver uma página.
- **A chave do documento** é um código do portal. Se ele mudar o esquema, os links gravados quebram.
- **O número das consultas pode mudar de sentido outra vez**, como no fim de 2024. Duas consultas com o mesmo número e ano
  têm de parar a rodada, com a lista.
- **Consulta corrigida depois de publicada** não é regravada, como em toda a frota. O mesmo vale para o aviso de nulidade
  (D-ALCON-11) posto depois da coleta: a consulta que anula entra, mas o `.md` da anulada fica sem o aviso. Quando a ementa
  da que anula cita o parecer, a rodada o diz.
- **Acórdãos: 168 lidos de ~1.500 a 1.700.** Outras grafias vão aparecer. O coletor lista o trecho que não reconheceu, sem
  adivinhar, e compara os números achados com os que faltam (§4.2).
- **O Diário é pesado para 1 ou 2 páginas de interesse por edição.** O servidor aceita pedir só um pedaço do arquivo, mas
  isso exigiria ler a estrutura do PDF por partes; não vale o código por uma coleta única.
- **Título e decisão discordam do órgão em 3 de 208.** Vale o título, com aviso.

## 9. Achados laterais (fora do escopo)

- **FAQs da `al`:** o site da SEFAZ-AL, que em novembro mostrava "Site em manutenção", agora fecha a conexão. O gatilho de
  retomada das FAQs continua sem disparar.
- **O GCS tem a legislação inteira de Alagoas** (o RICMS e os anexos, decretos, instruções normativas e boletins) na mesma
  API, útil se um dia o Auli guardar legislação.
- **As pautas do TATE** e os editais do CTE também saem no Diário Oficial.
- **Súmulas do TATE:** a busca por quatro redações não achou nenhuma.

## 10. Implementação (25/12/2026) e 1ª coleta (26/12/2026)

Só as consultas (D-ALCON-1..11); os acórdãos (D-TATEAL) ficam para outro PR.

**O que foi feito.** `auli-scraper-al consultas`, fora do `all` (módulo `consultas.rs`), e o prompt `al-consultas.txt`. A lista
vai sempre à rede, até a página vazia; a consulta cujo link já está num `.md` nem baixa. O `cache/consultas/` guarda as páginas
da lista e, por consulta, o texto do PDF com o nome do arquivo. Param a rodada antes de gravar: a lista vazia ou sem os campos
esperados, e duas consultas da lista com o mesmo número e ano. O `ureq` completou o TLS do `gcs2` (testado com
`estudo-probe/1.0`), e a página 18, depois da última, devolve `"documentos":[]`.

**Resultado sem rede**, sobre as 165 respostas salvas (a leitura do JSON, do base64 e do PDF incluída): **165 documentos,
nenhum fora**; a rodada seguinte não grava nada, e apagar um `.md` traz só ele de volta.

| Medida | Valor |
| --- | --- |
| Corpo | 8.875 caracteres na mediana, 16.275 no p90, de 2.683 (fora a 6/2022, com 430) a 30.085 |
| Ementa do PDF / da lista | 160 (com a 7/2022, em HTML) / 5 (3/2022, 5/2021, 4/2020, 12/2022 e 6/2022) |
| Com o aviso de nulidade | 2 (5/2026, do próprio PDF; 280/2026, pela ementa da 296/2026) |
| Campos vazios, ementa cortada, "¿" | 0 |
| CNPJ, CPF ou inscrição estadual no texto | 0 |
| Cabeçalho, data, cargo ou assinatura que sobrou | 0 |
| Corpo igual, letra por letra, a um trecho contínuo do PDF | 138 de 163; nos outros 25 a diferença é só a máscara (8), a moldura (7), as notas (9) ou o aviso (1); a 280/2026 ganhou o seu depois desta conta |
| Linhas dos 163 PDFs que não foram para a ementa nem para o corpo | só cabeçalho, moldura de página, despacho de "De acordo" e assinaturas (conferidas uma a uma) |

**O que difere do estudo original** (já corrigido nos §1 e §5):

- **O aviso de nulidade da 5/2026** ficava no cabeçalho, que sairia inteiro: virou a D-ALCON-11.
- **A lista corta 40 ementas, não 32:** 8 acabam em "(...)". A ementa vai então até o fim do parágrafo do PDF.
- **Na 12/2022 a ementa é parte de uma frase do relatório** ("vem solicitar esclarecimentos sobre…"): vale a da lista, e o corpo
  leva a frase inteira.
- **Em 7 PDFs há uma moldura em todas as páginas** (o cabeçalho, o número da página, o processo ou o nome do auditor). Sai a
  linha que, com os algarismos trocados, está em todas as páginas, no alto ou no pé.
- **O CNPJ escapou em 6 PDFs, não em 4,** e as notas depois das assinaturas estão em 10, não em 7.
- **O fim sem data nem "De acordo"** (349/2026, 177/2026 e 2/2024) é o nome antes do primeiro cargo, regra mais geral que a linha
  "É o parecer… superior" do estudo.
- **As linhas do PDF viram parágrafos,** e a palavra partida no hífen é emendada quando existe inteira no texto.

**Defeito conhecido:** no PDF da 15/2022 a fonte perde o "ti" ("Ques onamento", "norma vo"), em ~70 palavras. O texto fica assim,
porque repor a letra pediria um dicionário para um documento só.

**Testes:** 27 do módulo (22 da implementação, 4 da revisão e 1 da conferência da 1ª coleta), com trechos dos pareceres e dados fictícios. **33 defeitos postos de
volta na implementação, um por vez: 31 pegos na 1ª vez.** Dos 2 que passaram, um pediu um caso a mais no teste, e o outro mostrou
uma conferência sobrando (o `%PDF`, que o `pdftotext` já faz), que saiu. Na revisão, mais 20: 17 pegos na 1ª vez, e os outros 3
depois de corrigir o teste ou a própria mutação.

**Revisão independente (26/12/2026).** Outro programa comparou, palavra por palavra, os 163 PDFs com os `.md`: nada falta no corpo
além do cabeçalho, da moldura, da data, das assinaturas e dos despachos, e as notas estão todas lá. Mudanças:

- **Nomes de pessoa e placas** (D-ALCON-7): a regra do kit entrou e não troca nada nas 165, porque não há pessoa física como parte
  nem apresentada no texto. Ficam, por falarem pelo Estado, uma auditora (13/2021) e um Secretário de Estado (23/2024), além dos
  ministros, do desembargador e dos autores citados. O kit tomava por pessoa o Fundo de Arrendamento Residencial (23/2024, 9
  trechos), e o coletor o protege.
- **O corpo cortado antes da hora** por uma linha que comece com "documento assinado eletronicamente" ou "De acordo," sairia sem
  aviso. Agora, mais de 2.000 caracteres depois das assinaturas põem a consulta na lista de fora (o máximo hoje é ~1.060).
- **O cache não guarda para sempre a resposta sem texto** nem a gravada pela metade: com rede, são pedidas de novo.
- **A lista que anda durante a leitura** repete uma consulta e pode esconder outra: agora há um aviso. A ordem da lista é firme (a
  data e, no mesmo dia, o número, em 29 empates de 29), e por isso não há a perda de linhas vista em Goiás.
- **Parágrafos e hífens** em 8 consultas (3/2022, 9/2022, 4/2021, 29/2024, 43/2024, 108/2025, 281/2025 e 350/2026): "juros de /
  mora)" não quebra mais a linha, "NF-" / "e" fica "NF-e", e a ementa também emenda a palavra partida.
- **A inscrição estadual no fim do parágrafo** levava junto o número do item seguinte; nenhuma das 165 tinha o caso.

**A 1ª coleta (26/12/2026)** levou 6 minutos, com o AuliBot aceito: 183 pedidos, **165 consultas, nenhuma de fora**. A conferência das
165 contra os textos guardados:

- **A 280/2026 estava sem aviso, embora anulada pela 296/2026** (D-ALCON-11). A resposta final das duas é a mesma, mas os
  fundamentos da 280 não valem mais. Corrigido: é o único documento que mudou. Nenhuma outra ementa anula parecer do acervo.
  6 defeitos repostos: 4 pegos, 1 pego depois de corrigir o teste, e 1 numa regra sem efeito, que saiu.
- **Número, ano e nome do arquivo** batem nas 165, salvo os 5 casos que a rodada lista (a 11/2022, a 292/2025 e as três "-24" de
  abril de 2025).
- **O portal publicou o mesmo parecer duas vezes**, como 8/2024 e 11/2024 (PAR 113-24). As duas entram, como no portal.
- **Nada cortado, trocado ou identificado:** o que não foi para o `.md` é o cabeçalho, a moldura, a data, as assinaturas e os
  despachos. Nenhum nome foi trocado, e os que ficam são de autores e ministros. Na 108/2025, 8 palavras seguem partidas no hífen.
