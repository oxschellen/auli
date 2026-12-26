# ESTUDO — Soluções de Consulta da Receita do Distrito Federal (coleção `consultas` da entidade `df`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**, salvo a parte da
D-DFCON-9 sobre nomes de pessoa; o mantenedor pediu para seguir sem perguntas, e a implementação as adota até ele revisar.
**Órgão:** a COTRI (Coordenação de Tributação) da Secretaria de Estado de Economia do Distrito Federal responde às
consultas dos contribuintes. A Gerência de Esclarecimento de Normas escreve o parecer, e o coordenador o aprova. A resposta
sai com um de três nomes: **Solução de Consulta**, **Declaração de Ineficácia** ou **Declaração de Inadmissibilidade**,
cada um com a sua numeração por ano. Faz no DF o papel da GEOT em Goiás. Como o DF também cobra os impostos municipais,
há consultas de ISS e de ITBI.
**Hoje a `df` tem** `servicos`, `faqs` e `acordaos`, sem consultas.

**Como foi feito:** 26 respostas guardadas do `ww1.receita.fazenda.df.gov.br`, pedidas em 24 e 25/12/2026 com um nome de
cliente genérico (`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas, e 1 aperto de mão TLS para ver a
cadeia. Dois pedidos da triagem deram 503 e vieram na segunda tentativa. São as listas de 2020 a 2026 de todos os tipos
e só das soluções, cinco amostras dos tipos sem filtro de ano, os tipos, a página, o código do site, o `robots.txt`, a
página de um documento e dois testes de documento avulso. Houve ainda 1 pedido ao `robots.txt` do SINJ-DF (404). Como a
lista já traz o texto, **os 564 documentos de 2020 em diante foram lidos por script, inteiros**; de algumas dezenas
foram lidos trechos. O AuliBot não foi testado neste endereço (§8). Nada foi gravado em `data/`.

> **TL;DR: a fonte mais simples da frota: 14 pedidos trazem tudo, com o texto inteiro. Dá para implementar agora, com 297
> documentos: 157 soluções e 140 declarações de ineficácia.**
>
> - **Uma API pública em JSON,** a do próprio site da Receita, devolve por tipo e ano a lista com o texto completo de cada
>   documento. Sem login, sem desafio, cadeia TLS completa.
> - **As declarações de ineficácia entram** (proposta): apesar do nome, respondem à pergunta. A consulta é "ineficaz"
>   porque a lei já dá a resposta, e o parecer explica qual é. Só não protegem quem consultou.
> - **As de inadmissibilidade ficam de fora** (260): são consultas que não cumprem os requisitos, sem resposta sobre o
>   imposto.
> - **5 registros estão trocados na própria fonte** (§4.2): 1 solução com o texto de uma ineficácia e 4 ineficácias com o
>   texto de uma inadmissibilidade. Ficam de fora.
> - **Quem consultou não aparece:** o campo existe na API e está vazio em todos os 564. No texto, o CNPJ escapou em 2.
> - **O link abre a página do documento** no site da Receita, a partir do tipo, do número e do ano.

## 1. Decisões (propostas)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-DFCON-1** | **As Soluções de Consulta de 2020 em diante entram na coleção `consultas` da `df`, num PR só** (scraper, registry, prompt, aba e MCP), como em GO. São 157. Os documentos de antes de 2020 ficam de fora, pelo corte do SP e do RS. | precedente |
| **D-DFCON-2** | **As Declarações de Ineficácia de 2020 em diante também entram.** São 140. Motivo: 133 das 140 trazem resposta escrita à pergunta, com a mesma estrutura das soluções e ~10 mil caracteres. Em 126 o fundamento é que o fato está "definido ou declarado em disposição literal da legislação" (Decreto nº 33.269/2011, art. 77, I, "a"): a Receita aponta a norma e diz como se aplica. O título, a trilha e o prompt deixam claro que não têm eficácia normativa. A alternativa é ficar só com as 157 soluções. | a decidir |
| **D-DFCON-3** | **As Declarações de Inadmissibilidade ficam de fora** (260, mais 2 "Pareceres de Inadmissibilidade", que são cópias delas ou do mesmo gênero). São consultas recusadas por não cumprirem os requisitos: dúvida de procedimento, discordância de cobrança, pedido de parcelamento, matéria já em fiscalização. Não dizem como o imposto se aplica e poriam quase tantos documentos sem resposta quanto os com resposta. | medição |
| **D-DFCON-4** | **Fonte:** `POST https://ww1.receita.fazenda.df.gov.br/WPI/api/informacoes-tributarias/informacoes-tributarias-consulta`, com `{"CodigoTipo":24,"Ano":"2026","OpcaoPesquisa":"Documento"}`: tipos 24 (solução) e 23 (ineficácia), de 2020 ao ano corrente, 14 pedidos hoje. AuliBot, 1 s entre eles e até 5 tentativas no 503, com espera de 5, 10, 20 e 40 s. Tudo sempre da rede, inteiro, em toda rodada; só se grava o que não tem `.md`. A API corta a resposta em 200 linhas: uma lista com 200 é erro, e a rodada para. Param também a lista vazia de um ano fechado e a que traz outro tipo ou ano. | medição |
| **D-DFCON-5** | **Identidade = (tipo, número, ano) dos campos da API, conferida com o título no texto.** O tipo do título tem de ser o da API; senão, o documento fica de fora com aviso (os 5 da §4.2). O número e o ano batem em 296 dos 297; o que não bate é a ineficácia 4/2023, cujo título diz "04/2022" mas é outro documento, publicado em 2023. Vale o da API. | medição |
| **D-DFCON-6** | **Título `Solução de Consulta COTRI nº 24/2026`** e **`Declaração de Ineficácia COTRI nº 3/2024`**, sem zeros à esquerda. O mesmo número existe nos dois tipos, e o título os separa. O `indice.rs` já lê (2026, 24), pela mesma regra do `Parecer GEOT nº 124/2023`; só ganha os dois casos de teste. | precedente |
| **D-DFCON-7** | **Texto gravado:** `ementa` = o texto entre as linhas do alto (título, processo e publicação) e o "I – Relatório", em geral um parágrafo. `## resumo` = sinopse do LLM, como nas outras consultas. `## corpo` = a linha da publicação no DODF, o aviso de revogação ou de recurso que vier no alto (§4.3), o texto do "Relatório" até antes do "À consideração de V.S.ª", e o parágrafo do coordenador ("Aprovo o Parecer supra e assim decido, …"), com os itens e a revogação de outra solução, quando houver. Esse parágrafo é curto (237 caracteres na mediana) e às vezes limita a resposta: na 16/2026, ele diz que uma das perguntas não foi conhecida. Saem o número do processo, os nomes, os cargos e as frases de praxe do fim. | medição |
| **D-DFCON-8** | **`trilha` = o primeiro tributo citado na ementa** (`ICMS`, `ISS`, `ITBI`, `ITCD`, `Simples Nacional`), com "ISSQN" escrito `ISS`. Os 297 têm um. Ajuda a separar o ISS, que nos outros estados é do município. A alternativa é a trilha vazia, como em SC e no RJ. | a decidir |
| **D-DFCON-9** | **O CNPJ, a inscrição no CF/DF, o número de processo e o do protocolo de atendimento viram "(...)"** na ementa e no corpo, como na D-GOCON-7. Do processo judicial, só o do mandado de segurança, que às vezes é de quem consultou; o número dos outros julgados citados fica. O CNPJ escapou em 2 dos 297, sempre na transcrição da pergunta. O nome de empresa que aparece na mesma transcrição (menos de 10 documentos) fica: não há como achá-lo com segurança, e a Receita o publicou. **O nome de pessoa, a placa de veículo e o CPF** seguem a regra do DF (D-TARFDF-9, no kit `pessoais`): viram "[NOME OMITIDO]", "[PLACA OMITIDA]" e "[CPF omitido]" na ementa e no corpo; ministros, relatores e autores citados ficam. **Aprovada pelo mantenedor em 25/12/2026** quanto aos nomes de pessoa. | precedente |
| **D-DFCON-10** | **`link` = a página do documento no site da Receita:** `https://ww1.receita.fazenda.df.gov.br/informacoes-tributarias/visualizar-informacoes-tributarias?CodigoTipo=24&Numero=24&Ano=2026`. É o endereço que o próprio site monta quando o leitor copia o link. | medição |
| **D-DFCON-11** | **Registry:** `prompt_consultas = "prompts/df-consultas.txt"`, `rotulo_consulta = "Consulta"` e `consultas` em `collections`. O prompt diz que a resposta é da COTRI, com a legislação da época; que a ineficácia responde pela letra da lei, sem eficácia normativa; que a solução podia ser objeto de recurso ao Secretário; e como citar cada tipo, com o link. O rótulo é o neutro porque acompanha cada documento no contexto do chat, e 140 dos 297 são ineficácias: "Solução de Consulta" as apresentaria com a eficácia que não têm. | precedente |

## 2. Fontes avaliadas

| Fonte | Situação | Observação |
| --- | --- | --- |
| **"Informações Tributárias" da Receita** (`ww1.receita.fazenda.df.gov.br/informacoes-tributarias/informacoes-tributarias-consulta`) | **usada** | Página do Portal de Serviços da Receita. A busca chama a API da D-DFCON-4, que devolve o texto. |
| SINJ-DF (`www.sinj.df.gov.br`) | não usada | O estudo dos acórdãos (24/12) o citava como candidato. Com a API da própria Receita, não é preciso. |
| Diário Oficial do DF | não usada | É onde a decisão sai. Serviria para achar o texto dos 5 trocados (§4.2). |

Os tipos que a API lista (`lista-tipos`):

| Código | Tipo | De 2020 em diante |
| ---: | --- | ---: |
| 24 | Solução de Consulta | 158 |
| 23 | Declaração de Ineficácia | 144 |
| 22 | Declaração de Inadmissibilidade | 260 |
| 14 | Parecer de Inadmissibilidade | 2 |
| 28 | Declaração de Inadmissibilidade e Ineficácia | 0 (9 de 2012 e 2013) |
| 1 | Consulta Externa | 0 (de 1984 a 2011) |
| | **Total** | **564** |

## 3. Acesso

- **Sem login nem desafio.** O código do site traz chaves de captcha para outros serviços; esta API não o pede. O
  `robots.txt` só veta a área restrita, o login e o logout.
- **TLS 1.3 e a cadeia completa:** a folha `ww1.receita.fazenda.df.gov.br`, a Let's Encrypt YE2, a Root YE e as raízes
  ISRG X2 e X1. Não precisa de âncora embutida.
- **É outro servidor que o dos serviços, das FAQs e dos acórdãos da `df`** (`www.receita.fazenda.df.gov.br`), que derruba a
  conexão do `ureq` e obriga a usar o `curl`. O `ww1` aceita o `ureq` (testado em 25/12 com o nome genérico).
- **503 passageiro:** apareceu em 2 pedidos e sumiu na repetição. Na implementação, durou mais de um minuto (4 pedidos
  seguidos) e passou sozinho.
- **O ano sem documentos responde `[]`,** com 200.
- **O filtro por ano é obrigatório** para ler tudo: sem ele, a resposta para em 200 linhas. Por tipo e ano, a maior lista
  tem 36 documentos.
- **Custo:** 14 pedidos e ~17 MB, menos de 1 minuto (estimativa; um documento avulso levou 0,55 s). A rodada de atualização
  custa o mesmo, porque o texto vem junto com a lista. São ~40 documentos novos por ano.

## 4. O acervo

### 4.1 A contagem

Pelo tipo que a API diz e, em "entram", depois de tirar os trocados:

| Ano | Soluções | Entram | Ineficácias | Entram | Inadmissibilidades (fora) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2020 | 17 | 16 | 12 | 12 | 8 |
| 2021 | 8 | 8 | 12 | 12 | 71 |
| 2022 | 30 | 30 | 36 | 33 | 63 |
| 2023 | 21 | 21 | 21 | 21 | 35 |
| 2024 | 35 | 35 | 30 | 30 | 32 |
| 2025 | 23 | 23 | 12 | 12 | 26 |
| 2026 (até 25/12) | 24 | 24 | 21 | 20 | 25 |
| **Total** | **158** | **157** | **144** | **140** | **260** |

- **A numeração quase não tem falhas:** nas soluções falta só a 34/2024; nas ineficácias, a 7/2020, a 15/2022, a 21/2023 e
  a 11/2024. Nenhum número se repete dentro do tipo. O que a COTRI decide, ela publica.
- **A mais nova é a solução 24/2026, publicada em 04/12/2026;** a ineficácia mais nova é a 21/2026, de 23/11/2026.
- **Por tributo:** soluções, 117 de ICMS, 37 de ISS e 1 de cada um destes: ITBI, ITCD e Simples Nacional. Ineficácias, 111 de
  ICMS, 27 de ISS, 1 de ITBI e 1 de ITCD.

### 4.2 Os registros trocados

Em 5 registros o texto é de outro documento, igual ao que está no lugar certo:

| Registro na API | O texto que vem | Falta |
| --- | --- | --- |
| Solução 2/2020 | a Declaração de Ineficácia 2/2020 | a solução 2/2020 (a API a data de 27/02/2020) |
| Ineficácias 27, 28 e 29/2022 | as Inadmissibilidades 27, 28 e 29/2022 | as três ineficácias |
| Ineficácia 17/2026 | a Inadmissibilidade 17/2026 | a ineficácia 17/2026 |

O coletor os reconhece pelo título (D-DFCON-5) e os lista a cada rodada; se a Receita corrigir, entram sozinhos.

### 4.3 Outros defeitos pequenos da fonte

- **A data da API difere da data escrita no texto em 6** dos 284 em que as duas se comparam (soluções 22/2022, 9/2023 e
  16/2026; ineficácias 4/2023, 2/2025 e 11/2026). O corpo leva a linha do texto; nos 4 em que ela falta, leva a data da API.
- **Dois saíram no DODF no ano seguinte ao do número:** a ineficácia 13/2020 e a solução 21/2023. Vale o ano do número.
- **A solução 2/2025 foi aprovada "declarando a ineficácia"**, embora o título e a API digam solução. Fica como solução, e o
  parágrafo do coordenador, que vai no corpo, mostra a ressalva.
- **A solução 9/2023 foi revogada:** a linha "REVOGADA PELA SC 10/2023, …" vem no alto, antes da ementa, e nenhum campo da
  API a traz. A 4/2020 tem, no mesmo lugar, "RECURSO VOLUNTÁRIO (vide final desta Solução de Consulta)". As duas linhas vão
  para o corpo, logo depois da publicação.
- **A ineficácia 12/2022 foi aprovada "declarando a inadmissibilidade"**, embora o título e a conclusão digam ineficácia.
  Fica, com a frase do coordenador no corpo.
- **O campo "Observação" está preenchido em 3 dos 297.** Num deles informa que "houve recurso voluntário", indeferido por
  intempestividade (solução 4/2020). O coletor a põe no fim do corpo.

## 5. O documento

### 5.1 A estrutura

Contagem sobre os 297 que entram:

1. **As linhas do alto,** em ordem que varia: "SOLUÇÃO DE CONSULTA Nº 17/2020", "PROCESSO SEI Nº …" (292) e "PUBLICADO NO
   DODF Nº 241, DE 23/12/2020, PG 5, 6 E 7." (293). O título aparece em maiúsculas ou não, com "nº", "n.º" ou "Nº:".
2. **A ementa** (297): 336 caracteres na mediana, de 70 a 2.631. Quase sempre um parágrafo só, que começa pelo tributo;
   em 6 são de dois a quatro. Em 37 há outra linha no meio: a base legal ("De acordo com Lei Ordinária distrital nº
   4.567/2011", 28), o tributo e o assunto que 4 ineficácias de 2026 repetem, a nota de republicação. Essas saem.
3. **"I – Relatório"** (297; numa delas, "I. NOTAS PRELIMINARES E RELATÓRIO"): "Pessoa jurídica de direito privado,
   estabelecida nesta unidade federada, formula consulta …", e as perguntas, muitas vezes transcritas.
4. **"II – Análise"** ou "Fundamentação" (295), com a legislação transcrita em parágrafos numerados.
5. **"III – Conclusão"** ou "Resposta" (295). É aqui que a resposta está por extenso. Na ineficácia, a conclusão responde
   e depois diz: "a presente Consulta é ineficaz, nos termos do disposto na alínea 'a' do inciso I do art. 77 do Decreto nº
   33.269".
6. **"À consideração de V.S.ª."** (ou "superior"), a data e o nome do auditor (285; em 15 deles, com número de parágrafo ou
   outra frase). Nos outros 12 vem direto a data, o "Ao Coordenador" ou o "Encaminhamos à aprovação". É onde o corpo
   termina. Em 14, as notas de rodapé vêm depois da assinatura e saem com ela.
7. **"De acordo."** e o nome da gerente.
8. **"Aprovo o Parecer supra e assim decido, …"** (297), do coordenador, e as frases de praxe: a eficácia normativa
   depois do trânsito em julgado, o prazo de recurso e a ordem de publicação.

**Tamanho do corpo** (do relatório até "À consideração"): 11.648 caracteres na mediana, de 3.486 a 47.139; 90% ficam abaixo
de ~22 mil. As soluções têm 12.792 na mediana e as ineficácias, ~9.950.

### 5.2 O que a ineficácia quer dizer

- **Na solução,** o coordenador reconhece "os efeitos que são próprios da consulta eficaz, especialmente previstos nos
  artigos 81 e 82" do Decreto nº 33.269/2011, e diz que a decisão "terá eficácia normativa, após seu trânsito em
  julgado". A expressão "eficácia normativa" está em 154 das 157, e o aviso de recurso, em 154.
- **Na ineficácia,** a expressão aparece em 3 das 140 e o aviso de recurso em 1. O parecer responde, mas a resposta só
  informa o que a norma já diz.
- **O leitor do Auli precisa das duas coisas:** o conteúdo, que é o mesmo tipo de explicação, e a ressalva, que o prompt
  dá.
- **A inadmissibilidade é diferente:** o parecer explica por que a consulta não pode ser recebida e manda o contribuinte ao
  atendimento. Uma parte menor (59 das 260, numa conta por palavras) traz alguma orientação de passagem.

### 5.3 A leitura do HTML

- **O campo `DescricaoDocumento` é uma página inteira exportada do Word,** com folha de estilo dentro. O
  `kit::html::html_para_texto` serve, depois de tirar o `<head>`.
- **Os sinais especiais vêm no código errado:** aspas curvas, travessões e apóstrofos chegam como os caracteres de
  controle U+0080 a U+009F, que são os números deles no Windows-1252. Acontece em 296 dos 297. O coletor os troca antes de
  ler o HTML; sem isso, viram caracteres invisíveis.
- **Há espaços de largura zero** (U+200B) antes de alguns títulos, que impedem reconhecer "I - Relatório". Saem também.
- **Tabelas em 67 dos 297,** 55 delas no corpo: listas de produtos e de códigos NCM. Viram linhas com as células separadas
  por ` | `; duas têm outra tabela dentro.
- **Texto tachado em 3:** a redação revogada, ou declarada inconstitucional, da lei transcrita (na 10/2025, sobre o ITCD,
  em 8 trechos). Vai para o corpo como `[tachado: …]`; sem a marca, seria lido como vigente.
- **Links em 220,** 1.220 ao todo: âncoras de lei, páginas internas do SEI e até caminhos do computador de quem escreveu.
  Fica o texto, e o endereço sai.
- **Nenhuma imagem.**

### 5.4 Dados pessoais

- **O campo "Consulente" da API está vazio nos 564.** O texto diz "pessoa jurídica de direito privado" ou "o Consulente".
- **O que escapou, sempre dentro da pergunta transcrita:** o CNPJ em 2 soluções, com o nome da empresa ao lado, e
  algum nome de empresa em 9 documentos ao todo (nem sempre o de quem consultou). CPF, nenhum nos 297 (há 1 entre as inadmissibilidades, que ficam de fora).
- **Nome de pessoa que consultou ou é sócia, nenhum nos 297.** Os que há são de ministros, desembargadores, autores
  citados e quem assina a norma transcrita. Ficam também os de dois advogados, na ata do STF transcrita na solução 11/2023
  ("pelo *amicus curiae* …, o Dr. …"): a regra não tira quem vem só com "Dr.".
- **O número do processo SEI** está no alto de 292, e no corpo de 11. Sai dos dois lugares.
- **Auditores, gerente e coordenador** aparecem só depois do "À consideração", que sai.

## 6. Encaixe no Auli

- **Coleção `consultas`, sem `Kind` novo:** a mesma dos outros estados. O `buscar_consultas` do MCP passa a aceitar a
  `df`, e a aba Consultas aparece para o Distrito Federal.
- **Registry e prompt:** os da D-DFCON-11. O `entities.ts` é regerado pelo `gen-frontend-entities.mjs`.
- **Índice da aba:** a leitura dos dois títulos foi conferida no código do `indice.rs`; faltam só os testes. No mesmo
  número e ano, os dois tipos ficam juntos na lista.
- **Kit:** o `ureq` é aceito no `ww1`, e basta o `kit::http::post_json`. O kit não muda.
- **Sinopse:** `auli-collections df sinopse`, depois `build-packs.sh df consultas`.
- **Manuais:** o Distrito Federal entra na tabela de consultas do `manuais/README.md`.

## 7. Plano

1. **PR único** (D-DFCON-1): `consultas.rs` no `auli-scraper-df`, com o subcomando `consultas`, fora do `all`. O coletor
   faz os 14 pedidos, confere o tipo, o número e o ano com o título (D-DFCON-5), corrige os sinais, lê o HTML, recorta a
   ementa e o corpo (D-DFCON-7) e troca o CNPJ (D-DFCON-9). O que não reconhece vai para uma lista, com o motivo. Testes com
   documentos reais curtos e mutação. Mais o registry, o prompt, a aba, o MCP e a documentação.
2. **1ª coleta numa pasta de teste**, com o AuliBot (~1 min). Conferir contra os números deste estudo: 297 documentos e 5
   de fora.
3. **Depois do merge:** coleta em `data/df`, `auli-collections df sinopse`, `scripts/build-packs.sh df consultas`, restart
   e deploy pelo mantenedor, e os manuais.

## 8. Riscos e pendências

- **As decisões 2 e 8 pedem o olhar do mantenedor.** Se as ineficácias saírem, a coleção cai de 297 para 157, sem mudar o
  resto.
- **O AuliBot não foi testado no `ww1`.** O `ureq` foi, com o nome genérico (§10). Se o servidor recusar o AuliBot, a 1ª
  coleta para na primeira lista, sem gravar nada.
- **O link não foi aberto num navegador.** Conferiu-se, no código do site, que essa página lê os três parâmetros e faz a
  busca, e que a API devolve o documento certo com eles. Abrir um é tarefa de um minuto na 1ª coleta.
- **A decisão pode ter mudado em recurso.** A solução podia ser levada ao Secretário, e a API não tem um campo para isso:
  só a "Observação", quase sempre vazia. O prompt avisa.
- **O documento corrigido não é visto,** porque o `.md` gravado não é regravado (regra da frota). Como o texto vem na lista
  em toda rodada, comparar seria barato, se um dia fizer falta. **O caso que pesa é a revogação:** a Receita a escreve no
  alto da solução antiga (§4.3), e a que já tem `.md` continuaria no acervo sem o aviso. A solução que revoga traz a ordem no
  corpo ("Determino a revogação da Solução de Consulta …"), mas nada liga as duas. **A decidir pelo mantenedor.**
- **As respostas envelhecem:** 239 dos 297 dizem que podem ser modificadas "a qualquer tempo, em decorrência de alteração
  superveniente na legislação". O corpo leva a data, e o prompt manda citá-la.

## 9. Achados laterais (fora do escopo)

- **O estudo dos acórdãos do DF** (`ESTUDO-DF-Acordaos.md`, §9) dizia que faltava achar a fonte oficial das soluções. É a
  API deste estudo; vale uma linha apontando para cá.
- **Documentos antigos na mesma API:** as "Consultas Externas" de 1984 a 2011 e as declarações de 2012 a 2019, se o corte
  de 2020 um dia mudar.
- **As Declarações de Inadmissibilidade** mostram as dúvidas de procedimento mais comuns (malha fiscal, REFIS, IPTU). Não são
  consultas respondidas, mas podem inspirar perguntas frequentes.

## 10. Implementação (25/12/2026)

**O que foi feito,** na árvore de trabalho `auli-novos-estados`, sem commit: `consultas.rs` no `auli-scraper-df`, com o
subcomando `consultas` fora do `all`, e o prompt `config/prompts/df-consultas.txt`. O registry, a aba, o MCP e a
documentação comum ficam para a integração. Um `.md` por documento em `data/df/docs/consultas/`, pendente de sinopse.

**A rede foi tocada só para três dúvidas,** com o nome genérico: o `ureq` completa o TLS e recebe a lista de 2021 do
mesmo tamanho da guardada (577.241 bytes em 0,6 s); o ano sem documentos responde `[]`; e o 503 pode durar mais de um minuto. O coletor não
rodou contra o site.

**Resultado sem rede,** sobre as respostas guardadas de 2020 a 2026:

| | |
| --- | ---: |
| Documentos nas 14 listas (158 soluções e 144 ineficácias) | 302 |
| Gravados (157 e 140) | **297** |
| Fora, com o motivo: os 5 da §4.2 | 5 |
| Sem ementa, trilha, link ou corpo | 0 |
| Gravados na 2ª rodada | 0 |

- **A conferência foi nos 297, não numa amostra:** a ementa, o parecer e a decisão de cada `.md` são trechos contínuos do
  texto original (salvo as marcas "(...)" e `[tachado: …]`), lido por outro programa (Python), e o que vem logo depois do corte é sempre o fecho do parecer.
- **Tamanho do corpo:** 11.945 caracteres na mediana, de 3.739 a 47.427.
- **Sobras:** nenhum sinal de controle, tag ou entidade; nenhum CNPJ, CPF ou inscrição com pontuação; nenhum nome de quem
  assina. Os nomes de empresa da D-DFCON-9 ficaram.
- **Trilhas:** as da §4.1. A única divergência entre o número do título e o da API é a da ineficácia 4/2023.

**O que mudou em relação ao estudo** (as seções acima já estão corrigidas):

1. **O fim do parecer** não é só o "À consideração de V.S.ª." seguido da data: a frase varia e, em 12, falta. Nas
   soluções 8, 9 e 19/2024, as notas de rodapé entre a assinatura e o "De acordo" deixavam o nome do auditor no corpo. O corte passou a ser no "À
   consideração" e, só sem ele, no último grupo de linhas do fecho. Se um cargo de auditor sobrar no corpo, o documento
   fica de fora.
2. **O alto tem mais do que título, processo e publicação** (§5.1): sem tratar essas linhas, 32 ementas começariam pela base
   legal ou pelo rótulo do assunto, e a revogação da 9/2023 iria para a ementa.
3. **O texto tachado e os links** (§5.3) não estavam no estudo.
4. **O rótulo no registry é "Consulta"**, e não "Solução de Consulta" (D-DFCON-11).
5. **O protocolo de atendimento, o processo no formato antigo e o mandado de segurança** entraram na D-DFCON-9.

**A revisão independente (26/12/2026)** releu os 297 com outro leitor de HTML: a ementa, o parecer e a decisão batem com o
original **caractere a caractere**, e o que o coletor deixa de fora é só o alto, o fecho, as notas de rodapé e as frases de
praxe. O que ela mudou, sem alterar nenhum dos 297:

1. **A regra dos nomes** (D-DFCON-9), pelo kit. Não há quem trocar hoje: o campo "Consulente" está vazio nos 302, e a busca
   por nomes próprios nos 297, mais a leitura de todos os nomes próprios de 15 corpos sorteados, não achou consulente, sócio nem
   auditor. CPF, e-mail, telefone, endereço e placa: nenhum.
2. **A linha do título tem de acabar no número.** Um "– REVOGADA PELA SC …" na mesma linha sumiria sem aviso; agora o
   documento fica de fora, com o motivo.
3. **O número repetido na lista** é dito a cada rodada: os dois registros disputariam o mesmo arquivo, e o segundo sumiria
   calado. Hoje nenhum se repete.
4. **O prompt** manda dizer quando a decisão declara a ineficácia numa Solução de Consulta (a 2/2025 e, em parte, a
   17/2026).

**Testes:** 18 no `consultas.rs` (62 no crate; os da regra dos nomes foram para o kit), com um documento no HTML do Word encurtado, de nomes e números trocados, e
linhas curtas nas formas da fonte. **34 defeitos reintroduzidos de propósito, um por vez:** 32 pegos, um deles
só depois de uma conferência a mais no teste do título. Os outros 2 eram regras sem efeito (o zero à esquerda no título e a
busca do último "Aprovo"), e saíram do código. Na revisão, mais 9, todos pegos. `clippy` sem aviso,
`rustfmt` e a fronteira dos scrapers conferidos.

**A 1ª coleta (26/12/2026)** rodou contra o site com o AuliBot em 33 segundos, com um 503 no começo, vencido na 2ª tentativa: 158 e
144 nas listas, **297 documentos, 5 de fora** e o aviso da ineficácia 4/2023. A conferência dos 297 contra as respostas, com outro
leitor de HTML, não achou nada a corrigir: o que ficou de fora do `.md` é só o alto, o fecho, as notas de rodapé e as frases de
praxe; o número e o ano são os do próprio documento; nenhum nome foi trocado, e os que ficam são de autores,
ministros e autoridades. Os 5 de fora trazem mesmo o texto de outro documento (o da solução 2/2020 é, letra por letra, o da
ineficácia 2/2020), e não devem entrar. Faltam `auli-collections df sinopse` e `scripts/build-packs.sh df consultas`, sem
reiniciar o servidor no meio.
