# ESTUDO — Pareceres CECON e resoluções do CONAT do Ceará (coleções `consultas` e `acordaos` da entidade `ce`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar.
**Órgãos:** a CECON (a célula de consultas da SEFAZ-CE) responde às consultas dos contribuintes com um parecer numerado
por ano ("Parecer CECON nº 1.075/2023"). Faz no CE o papel da COPAT em SC, da Consultoria Tributária em SP e da GEOT em
GO. O CONAT (Contencioso Administrativo Tributário) julga os autos de infração; a 2ª instância é o Conselho de Recursos
Tributários, com quatro Câmaras de Julgamento e a Câmara Superior, e as decisões se chamam **resoluções**. Faz o papel do
TARF no RS e no DF, do TAT em SC e no MS, do CCRF no PR, do TIT em SP, do CCMG em MG, do TATE em PE, do CCMT em MT, do
CERF no ES e do CONSEF na BA.
**Hoje a `ce` tem** `servicos` e `faqs`, sem consultas nem acórdãos.

**Como foi feito:** 75 requisições ao `www.ce.gov.br` (os 15 Informativos do CONAT, as 58 atas de 2026, uma consulta à
biblioteca de mídia e o `robots.txt`) e 4 ao `portalservicos.sefaz.ce.gov.br` (o `robots.txt`, o mapa do site, um
endereço que não existe e um teste da API sem credencial), em 24 e 25/12/2026, com um nome de cliente genérico
(`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas, e 1 aperto de mão TLS. A triagem de 24/12 já tinha
aberto as páginas do CONAT, da legislação e do SefazLegis. **Lido inteiro, por programa:** as 389 entradas dos 15
Informativos (225 resoluções diferentes) e as atas. **A lista dos pareceres** é a que o coletor das FAQs da `ce` guardou
em 03/11/2026 (44 páginas, 428 conteúdos). **O texto dos 81 pareceres não foi lido:** a API do portal só o entrega com
a credencial anônima que a própria página traz, e a sessão do Claude não usa credencial tirada do código de um site. O
coletor da `ce` já a usa nas FAQs e nos serviços (D-CE1), e vai lê-los na primeira rodada. Por isso o §5 dos pareceres é
curto, e as decisões que dependem do texto estão marcadas. Nada foi gravado em `data/`.

> **TL;DR: dá para ter as duas coleções, mas as duas são uma seleção feita pela SEFAZ-CE: 81 pareceres e 225 resoluções
> resumidas. Os acervos completos existem e estão atrás de um captcha, que o Auli não contorna.**
>
> - **Consultas: 81 Pareceres de 2022 a 2026** no mesmo catálogo aberto de onde vêm as FAQs. São ~125 requisições e ~1
>   min. É cerca de 1% do que a numeração indica.
> - **Acórdãos: 225 resoluções de 2023 a 2025** nos 14 Informativos do CONAT, cada uma com ementa, tese fixada, resumo,
>   relator e data. São 15 requisições e 7 MB, com texto digital. É cerca de 7% do que a numeração indica.
> - **O Informativo é bom para pergunta e resposta:** a "tese fixada" diz em uma frase o que o CONAT decidiu, e o fim
>   do resumo diz o que aconteceu com a autuação em 218 das 225. O texto não nomeia as partes.
> - **O inteiro teor está no Conat Juris e no SefazLegis**, que pedem um reCAPTCHA na busca e no download. Fora.
> - **As 58 atas de 2026 ficam de fora por enquanto:** trazem a decisão de ~830 processos, mas sem ementa e sem o número
>   da resolução (D-CONAT-9).

## 1. Decisões (propostas)

### Consultas

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CECON-1** | **Os pareceres de 2020 em diante do catálogo `conteudo-geral` entram na coleção `consultas` da `ce`.** São 81 (1 de 2022, 16 de 2023, 29 de 2024, 16 de 2025 e 19 de 2026). Fica de fora o 276/2009, como o corte de 2020 das outras coleções. São poucos, e uma busca que volta vazia pode parecer que a SEFAZ não respondeu: o prompt avisa que é uma seleção. A alternativa é esperar pelo acervo completo. | medição, **a decidir** |
| **D-CECON-2** | **Fonte e transporte:** os das FAQs da `ce`. `getChildren` sobre o `conteudo-geral` (44 páginas em 03/11) e `getItem` por parecer, com o AuliBot, 400 ms entre pedidos e a credencial anônima da página, renovada a cada rodada (D-CE1, D-CEFAQ-3 e D-CEFAQ-8). A listagem vai sempre à rede, inteira. | precedente |
| **D-CECON-3** | **Seleção pelo nome:** começa por "Parecer" e traz "nº número/ano". Pega os 81 e o de 2009, e nenhum dos outros 346 conteúdos. Um nome que comece por "Parecer" sem número lido para a rodada com aviso. | medição |
| **D-CECON-4** | **Identidade = (número, ano) do nome.** Nenhum se repete. O número vem com ponto de milhar em 32 dos 81 ("1.075/2023"). | medição |
| **D-CECON-5** | **Título = o nome até o ano:** `Parecer CECON nº 1.075/2023`, com um espaço só depois do "nº". São 77 "Parecer CECON", 3 só "Parecer" e 1 "Parecer COTRI", e cada um fica como a SEFAZ o escreve. O `indice.rs` lê (2023, 1075) sem mudar, porque já tira o ponto de milhar; ganha o caso de teste. | medição, precedente |
| **D-CECON-6** | **Texto gravado:** `ementa` = a descrição curta do catálogo, que é o assunto ("Operações de venda à ordem"; presente nos 81, 29 caracteres na mediana). `## resumo` = sinopse do LLM, como nas consultas dos outros estados. `## corpo` = o texto do artigo pelo `kit::html`. O que cortar no começo e no fim se decide depois de ler os 81. | precedente, **a confirmar no texto** |
| **D-CECON-7** | **Quem perguntou fica escondido se a SEFAZ o esconde.** CNPJ ou CPF que escapar vira "(...)", como na D-GOCON-7. Se os pareceres nomearem a empresa abertamente, a decisão volta ao mantenedor antes da coleta em `data/`. | precedente, **a confirmar no texto** |
| **D-CECON-8** | **O parecer que reconsidera outro entra com o seu número.** O 1.005/2025 reconsidera o 808/2025, que não está no catálogo. O nome diz isso, e ele vai inteiro para a ementa. | medição |
| **D-CECON-9** | **`link` = a página do artigo no portal:** `https://portalservicos.sefaz.ce.gov.br/conteudo-geral+<identificador>+<id>`, com os dois campos da listagem. Abre no navegador (testado com um); sem JavaScript, só o título aparece. | medição |
| **D-CECON-10** | **Registry:** `prompt_consultas = "prompts/ce-consultas.txt"`, `rotulo_consulta = "Parecer"` e `consultas` em `collections`. O prompt diz que só parte dos pareceres é publicada, que cada um vale para a legislação da sua data e como citar. | precedente |

### Acórdãos

| ID | Decisão | Base |
| --- | --- | --- |
| **D-CONAT-1** | **As resoluções dos Informativos do CONAT entram na coleção `acordaos` da `ce`.** São 225, julgadas de fevereiro de 2023 a outubro de 2025. É a seleção que o próprio CONAT faz, com um resumo escrito por ele, e não o inteiro teor. Todas são de 2ª instância. | medição, **a decidir** |
| **D-CONAT-2** | **Fonte:** a página "Informativo Conat" (`www.ce.gov.br/sefaz/o-conat/informativo-conat/`) e as edições numeradas, uma requisição por PDF. **A Edição Especial 2023-2024 não é baixada:** as 164 entradas dela são as mesmas das edições 1 a 10. Os links da página apontam para `ww16.ce.gov.br`, que dá erro 500; o coletor troca por `www.ce.gov.br`, onde o mesmo caminho funciona. | medição |
| **D-CONAT-3** | **Identidade = (órgão, número, ano)**, com o órgão tirado do título da seção ("Câmara Superior", "2ª Câmara de Julgamento"). Cada órgão tem a sua numeração: 21 pares de número e ano aparecem em mais de um. | medição |
| **D-CONAT-4** | **O número sai do título da entrada e é conferido com a linha final** ("Resolução nº 119/2025, Conselheiro(a) Relator(a): …"). As duas batem em 221 das 225. Nas 3 em que só o ano diverge, vale o ano que combina com a data do julgamento. Na que diverge no número (26 contra 28/2023, na edição 3), vale o do título, porque o 28/2023 é outra resolução. | medição |
| **D-CONAT-5** | **Título `Resolução CONAT/CE 1ª Câmara nº 119/2025`** e `Resolução CONAT/CE Câmara Superior nº 43/2025`, sem zeros à esquerda, na forma do TARF/DF. O `indice.rs` lê (2025, 119) sem mudar e ganha os casos de teste. | precedente |
| **D-CONAT-6** | **Resultado por extenso, sobre a cobrança, quando o fim do resumo o diz:** "julgando procedente a acusação fiscal" vira "cobrança mantida" (32), "parcialmente procedente" vira "cobrança mantida em parte" (58), "improcedente" vira "cobrança cancelada" (61), "nulidade" vira "auto de infração anulado" (63) e "extinção" vira "processo extinto" (4). São 218 de 225. Nas 7 restantes o resumo repete a frase do CONAT. Nem "provimento" nem o fim da ementa são traduzidos (§5.2). | medição, precedente |
| **D-CONAT-7** | **Texto gravado:** `ementa` = as linhas em maiúsculas depois do título. `## resumo` = o resultado (D-CONAT-6), a **tese fixada**, o tipo de recurso e a data do julgamento, sem LLM. `## corpo` = a ementa, a tese, o resumo do CONAT, a linha final com o processo, o relator e a data, e os precedentes. Sai a linha "Edição 14" do alto das páginas. | medição, precedente |
| **D-CONAT-8** | **`link` = o PDF da edição, na página da resolução:** `…/Informativo-Conat-14.pdf#page=N`. O número da página vem da leitura do PDF. Os navegadores abrem o PDF nessa página. | medição |
| **D-CONAT-9** | **As atas das sessões ficam de fora por enquanto** (§4.3). Trazem 2026, que os Informativos ainda não cobrem, mas sem ementa, sem tese e sem o número da resolução: não dá para juntá-las com o Informativo depois, e a mesma decisão entraria duas vezes. A alternativa é uma 2ª etapa só com os processos já decididos, identificados pelo processo e pela data da sessão. | medição, **a decidir** |
| **D-CONAT-10** | **O captcha não é contornado.** O Conat Juris e o SefazLegis ficam registrados como fonte bloqueada. O caminho é pedir à SEFAZ-CE uma via aberta, ou a Lei de Acesso à Informação, por decisão do mantenedor. | regra do projeto |
| **D-CONAT-11** | **Registry:** `tribunal = "CONAT"`, `tribunal_nome = "Conselho de Recursos Tributários do CONAT, Ceará"`, `prompt_acordaos = "prompts/ce-acordaos.txt"` e `acordaos` em `collections`. O prompt diz que o texto é o resumo do Informativo e não a resolução, que só uma parte é publicada, e que a falta de uma decisão não quer dizer que ela não exista. O texto do MCP passa a citar o "CONAT no CE". | precedente |

## 2. Fontes avaliadas

### 2.1 Consultas

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Catálogo `conteudo-geral` do Portal de Serviços** (Sydle) | 82 pareceres entre 428 conteúdos | **a fonte** |
| SefazLegis (`sefazlegis.sefaz.ce.gov.br/portal`) | o tipo "Parecer de Consulta Tributária"; é onde deve estar o acervo completo | **bloqueada:** reCAPTCHA na busca e na abertura do arquivo. Os destaques, que abrem sem captcha, têm 14 itens; os 10 vistos são uma lei e nove decretos |
| Mapa do site do portal (`sitemap.xml`) | 760 endereços, só 47 com "parecer" e nenhum posterior a 25/02/2025 | não usada: velha |
| Site da SEFAZ (`www.ce.gov.br/sefaz`) | nenhuma lista de pareceres; a biblioteca de mídia não tem nenhum "parecer" | fora |
| Sites jurídicos particulares | republicam pareceres da CECON | fora: não são fonte oficial |

Não foi achada nenhuma lista oficial completa e sem captcha.

### 2.2 Acórdãos

| Fonte | O que tem | Uso |
| --- | --- | --- |
| **Informativo Conat** (15 PDFs) | 225 resoluções de 2023 a 2025, com ementa, tese, resumo, relator e data | **a fonte** |
| Conat Juris (`conatjuris.sefaz.ce.gov.br`) | a busca das resoluções, com o inteiro teor, por câmara, resultado, data, número e relator | **bloqueada:** reCAPTCHA na busca e no arquivo |
| Atas das sessões de 2026 (58 PDFs) | a decisão de cada processo, sem ementa e sem o número da resolução | fora por enquanto (D-CONAT-9) |
| Atas de anos anteriores | não estão na página; a biblioteca de mídia mostra 45 arquivos de 2020 a 2025 com "ata" no nome (triagem) | fora: poucas e irregulares |

## 3. Acesso

- **`portalservicos.sefaz.ce.gov.br`:** o mesmo das FAQs e dos serviços da `ce`. Sem a credencial anônima, o `getItem`
  responde `authentication_error` (401). O `robots.txt` permite tudo, menos `/my-panel/` e `/t/`.
- **`www.ce.gov.br`:** WordPress, com a API de mídia aberta. **A cadeia TLS vem incompleta:** o servidor manda só o
  próprio certificado (`*.ce.gov.br`) e falta o intermediário **Amazon RSA 2048 M01**
  (`http://crt.r2m01.amazontrust.com/r2m01.cer`). O coletor o embute como âncora, como fazem os do AC e do MA. As
  requisições do estudo a esse endereço foram sem verificação. O `robots.txt` responde 403.
- **Custo da 1ª coleta:** consultas, ~125 requisições (44 de lista e 81 de texto), ~1 min; acórdãos, 15 (a página e 14
  PDFs), 7 MB, menos de 1 min.
- **A atualização:** a listagem do catálogo e a página dos Informativos, inteiras, e só o que for novo. O CONAT publicou
  14 edições de agosto de 2023 a janeiro de 2026.

## 4. O acervo

### 4.1 Pareceres CECON

| Ano | No catálogo | Maior número |
| --- | ---: | ---: |
| 2022 | 1 | 1.782 |
| 2023 | 16 | 2.027 |
| 2024 | 29 | 1.763 |
| 2025 | 16 | 1.085 |
| 2026 (até 03/11) | 19 | 865 |
| **Total** | **81** | |

- **É cerca de 1% dos pareceres:** de 2023 a 2026 há 80 no catálogo, e os maiores números somam 5.740.
- **O catálogo cresce devagar.** Tinha 428 conteúdos em 03/11/2026. Dos 81 pareceres, 59 têm a mesma data de alteração
  (29/07/2026), que parece uma regravação em massa. Ela é da página, **não do parecer**, cuja data só deve estar no
  texto.
- **Os nomes já trazem o assunto:** "Parecer CECON nº 1.815/2023 - Remessa com fim específico de exportação".

### 4.2 Resoluções nos Informativos

| Órgão | 2023 | 2024 | 2025 | Total |
| --- | ---: | ---: | ---: | ---: |
| Câmara Superior | 20 | 14 | 19 | 53 |
| 1ª Câmara | 14 | 15 | 13 | 42 |
| 2ª Câmara | 13 | 18 | 12 | 43 |
| 3ª Câmara | 13 | 16 | 13 | 42 |
| 4ª Câmara | 13 | 18 | 14 | 45 |
| **Total** | **73** | **81** | **71** | **225** |

- **É cerca de 7% das resoluções:** os maiores números citados, somados por órgão e ano, dão 3.125.
- **Por edição** são de 10 a 24, em 16 a 28 páginas. As 14 edições somam 293 páginas.
- **Os tipos de recurso:** ordinário 127, extraordinário 55, reexame necessário 39 e 4 com outra grafia ou sem o tipo.
- **O ano do número pode não ser o do julgamento:** há resoluções de 2025 julgadas em 2024.
- **2026 ainda não apareceu.** A última edição (a 14) subiu em 29/01/2026. A 15 foi anunciada em 17/03/2026 (triagem) e
  não está nem na página nem na biblioteca de mídia.

### 4.3 As atas de 2026

- **58 PDFs, 56 MB:** 40 das Câmaras, uma por mês de março a dezembro; 13 da Câmara Superior; e 5 plenárias, que não
  julgam processos.
- **~830 processos anunciados.** Pela leitura por palavras (estimativa), ~470 trazem o desfecho da autuação, ~190
  convertem o julgamento em diligência ou devolvem o processo, ~65 são adiados ou têm pedido de vista, e o resto não
  foi classificado.
- **Nenhum cita o número da resolução que resultou dele.** As partes e os advogados vêm nomeados, e 1 trecho traz um
  CPF.
- **5 arquivos com problema de texto:** 2 são imagem (a sessão da Câmara Superior de 09/10 e a plenária de 08/12), e 3
  da 1ª Câmara (agosto, setembro e dezembro) têm letras que o PDF não identifica ("Tribu?ários").

## 5. O documento

### 5.1 O parecer

O `getItem` devolve, nas FAQs da `ce`, o nome, a descrição, a data da última alteração, o formato (`HTML` ou markdown) e
o conteúdo. Os pareceres são do mesmo tipo de artigo no catálogo. **O texto não foi lido** (ver o começo): a forma, o
tamanho, o tratamento do consulente e a presença de anexos se medem na primeira rodada, antes de fechar a D-CECON-6 e a
D-CECON-7.

### 5.2 A resolução no Informativo

Cada entrada segue sempre a mesma ordem:

1. **O título:** "1.1 – RESOLUÇÃO Nº 119/2025" (225 de 225), dentro da seção do órgão.
2. **A ementa,** em maiúsculas: os temas e, às vezes, o desfecho ("ICMS. SUBSTITUIÇÃO TRIBUTÁRIA. OMISSÃO DE COMPRAS. …
   NULIDADE MATERIAL.").
3. **"TESE FIXADA:"** (225), de uma a três frases.
4. **"RESUMO:"** (225): o que foi autuado, o que o colegiado decidiu e por quê. O último parágrafo dá o resultado: "a
   Câmara Superior negou provimento ao recurso extraordinário do contribuinte, julgando parcial procedente a acusação
   fiscal, em conformidade com a manifestação do representante da Procuradoria-Geral do Estado".
5. **A linha final:** o tipo e o número do processo, a resolução, o relator e a data do julgamento (lida em 224; numa
   delas falta uma barra, "24 02/2023"). Às vezes, os precedentes.

| Trecho (caracteres) | Mediana | Mínimo | Máximo |
| --- | ---: | ---: | ---: |
| A ementa | 100 | 26 | 200 |
| A tese fixada | 239 | 82 | 678 |
| O resumo e a linha final | 1.130 | 779 | 2.892 |

- **"Provimento" sozinho engana.** O recurso ordinário e o extraordinário podem ser do contribuinte ou do Estado, e o
  reexame necessário sobe sozinho quando o Estado perde. Num deles, o CONAT "deu provimento ao reexame necessário, para
  confirmar a decisão singular de parcial procedência". O que vale é a frase sobre a acusação fiscal (D-CONAT-6).
- **A frase da 1ª instância também aparece no resumo** ("reformou a decisão de procedência da autuação, declarando a
  nulidade"). O leitor usa a última menção ao resultado antes da linha final. Conferido a olho em 20 entradas sorteadas,
  todas certas. Nas 7 sem resultado, 5 confirmam a decisão anterior e 2 mandam julgar de novo.
- **O fim da ementa não serve:** só 118 das 225 o trazem.
- **O texto do PDF é digital e limpo.** O único cuidado é a palavra partida no fim da linha ("confor-midade").

### 5.3 Dados pessoais

- **Os Informativos não nomeiam a empresa autuada** em nenhuma das 225: escrevem "o contribuinte". Nenhum CPF nem CNPJ.
  O número do processo está na linha final.
- **O relator** é um conselheiro, em função pública, e fica.
- **Os pareceres:** a conferir (D-CECON-7).

## 6. Encaixe no Auli

- **Sem `Kind` novo e sem leitor novo no kit.** Os pareceres usam o `kit::sydle` e o `kit::html`, como as FAQs da `ce`;
  as resoluções usam o `kit::pdf`.
- **Dois subcomandos novos na `ce`:** `auli-scraper-ce consultas` (`consultas.rs`), com sinopse por LLM, e
  `auli-scraper-ce acordaos` (`acordaos.rs`), com o `## resumo` já montado. Os dois fora do `all`.
- **Registry, prompts, aba e MCP** (D-CECON-10 e D-CONAT-11), e os casos `Parecer CECON nº 1.075/2023` → (2023, 1075) e
  `Resolução CONAT/CE 1ª Câmara nº 119/2025` → (2025, 119) no teste do `indice.rs`.

## 7. Plano

1. **PR dos acórdãos** (D-CONAT-1 a 11), que não depende de nada: os 14 PDFs já foram lidos, e a validação sem rede deve
   dar 225.
2. **Leitura dos 81 pareceres pelo coletor**, numa pasta de teste, com o OK do mantenedor. Medir a forma, o tamanho, o
   consulente e os anexos, e fechar a D-CECON-6 e a D-CECON-7 neste estudo.
3. **PR das consultas** (D-CECON-1 a 10).
4. **Depois do merge:** as coletas em `data/ce`, a sinopse das consultas, os packs, o restart e o deploy pelo
   mantenedor, e os manuais.

## 8. Riscos e pendências

- **As duas coleções são pequenas e escolhidas pela SEFAZ-CE.** Quem pergunta pode ler a falta de resultado como falta de
  decisão. Os prompts e os manuais precisam dizer isso.
- **A lista dos pareceres é de 03/11/2026.** Pode ter crescido desde então.
- **O texto dos pareceres não foi lido** (§5.1). É a maior incerteza deste estudo.
- **O Informativo pode parar.** Nenhuma edição nova apareceu desde janeiro de 2026.
- **O Informativo muda de arquivo:** a edição 13 teve cinco versões na biblioteca de mídia, de 30/10 a 08/12/2025. O
  coletor segue o link da página, que é a última.
- **O AuliBot não foi testado no `www.ce.gov.br`.**

## 9. Achados laterais (fora do escopo)

- **O resto do catálogo `conteudo-geral`:** 71 Comunicados COTRI e 38 Notas Explicativas, que explicam a legislação e
  podem servir às FAQs ou a uma coleção própria (D-CEFAQ-7, item 18 das pendências).
- **"Por Dentro da Legislação":** um boletim quinzenal da SEFAZ-CE com as leis e os decretos novos comentados.
- **O endereço `www.ce.gov.br/sefaz` responde hoje.** O estudo das FAQs o deixou de fora por falta de resposta; pode
  valer olhar de novo as perguntas frequentes de lá.
