# Estudo-RS-Servicos-Scraper-update — a ficha inteira na descrição dos serviços do RS

**Data:** 31/12/2026 · **Status:** em produção desde 31/12/2026 (PR #345, `a22f54f`), com o
conserto do prazo no mesmo dia (PR #346, `5ce2339`). O resultado está na §11.
**Base:** `main` em `c3f6ece`. **Páginas:** as 593 do cache da coleta de 21/12/2026; a do serviço 1705
foi baixada de novo em 31/12 e está igual.
**Leitura prévia:** `auli-server/crates/scrapers/auli-scraper-rs/src/servicos/extrair_descricoes.rs`,
`auli-scraper-kit/src/html.rs`, `scripts/tools/update-rs-servicos.sh` e
[Estudo-servicos-descricao.md](Estudo-servicos-descricao.md) (o acordeão da aba Serviços).

> O código da §6 **foi compilado e testado** numa cópia descartável, e os números vêm dele, rodando sobre as
> 593 páginas. As respostas são do modelo de produção, com os dados novos numa cópia privada. A §4 é a revisão dos
> 427 serviços, **lidos um a um**, atrás do que ainda pode sair.

---

## 1. O pedido e a resposta curta

Hoje a coleta guarda só a seção "Descrição" da ficha de cada serviço. O pedido: guardar **todo o texto da
página**, menos três seções de contato e acompanhamento, para **todos** os serviços do RS.

**Dá para fazer, é uma mudança pequena, e o ganho no chat é grande.** Público, etapas, documentos, prazo e
legislação estão no HTML da mesma página que a coleta já baixa. Mudam **dois arquivos** do scraper (234 linhas
entram e 104 saem, com os testes). Contrato, servidor, site e scripts não mudam.

O exemplo que resume o estudo, com o mesmo modelo e a mesma pergunta:

> **"Quanto tempo demora o pedido de devolução de IPVA?"**
> **Hoje:** "O portal não traz informação sobre o prazo de conclusão do pedido de devolução de IPVA."
> **Com a ficha inteira:** "A restituição do IPVA pode levar até 6 meses para ser concluída, e a Receita informa
> o status do protocolo em até 5 dias úteis após o envio."

O preço é o contexto maior. A ficha inteira, sozinha, custaria **53% mais tokens** por pergunta em Serviços +
FAQs. Com os descartes da §4, o acréscimo cai para **34%**, sem perder informação:

1. **juntar o serviço repetido** em Cidadãos e Empresas: 593 fichas viram 427. É o descarte que mais rende;
2. **tirar dois avisos genéricos** do protocolo eletrônico, iguais em mais de 200 fichas;
3. **tirar o endereço do botão** quando ele já está no texto.

E um cuidado: **programa encerrado não se descarta, se marca** (§4.3). Sem a marca, a ficha inteira faz o chat
oferecer um programa que acabou em 2024.

## 2. Por que falta texto hoje

`build_descricao` começa a copiar na linha "Descrição" e **para no primeiro** de sete títulos (Público, Etapas
para realização do serviço, Documentos Necessários, Prazo e outros). Tudo o que vem depois é descartado. Essa
lista de parada tem outros dois defeitos:

- **Está incompleta.** Pré-Requisitos, "Onde Fazer?" e "Link para maiores informações" não estão nela. Em 10
  páginas o texto de outra seção entra colado na descrição, sem título; num deles (1356) entram até as seções
  que o pedido manda deixar de fora.
- **Perde links.** A regra só reconhece `https` e link sem formatação dentro. Em 38 serviços some ao menos um
  endereço da própria "Descrição". Além disso, parágrafos separados na página saem grudados na mesma linha.

## 3. O que os dados dizem

### 3.1 A página

As 593 páginas (427 serviços; 158 aparecem em mais de um público) têm o mesmo desenho: um bloco
`div.ficha-carta-servico`, com as seções separadas por `<h4>`. Não há outro título dentro do conteúdo, e nenhum
se repete na mesma página. São 17 títulos:

| Entram | Páginas | Entram | Páginas |
| --- | --- | --- | --- |
| Descrição | 593 | Onde Fazer? | 47 |
| Etapas para realização do serviço | 506 | Quanto custa? | 41 |
| Prazo | 491 | Onde pagar? | 29 |
| Público | 457 | Período de Prestação | 12 |
| Legislação Aplicada | 414 | Link para maiores informações | 10 |
| Documentos Necessários | 376 | Prioridades de Atendimento | 1 |
| Pré-Requisitos | 96 | Link - Vídeo de Informações | 1 |

| **Ficam de fora** (o pedido) | Páginas |
| --- | --- |
| Procedimentos para Receber e Responder as Manifestações | 544 |
| Mecanismos de Consulta sobre o Andamento do Serviço e Manifestação | 543 |
| Mecanismos de Comunicação | 533 |

As três somam perto de 1 milhão de letras, contra 826 mil de tudo o que entra de novo, sem contar os endereços:
deixá-las de fora evita mais que dobrar o acréscimo. Em **394** páginas são
exatamente o texto colado no pedido. Nas outras é uma versão mais antiga do mesmo texto, ou só "--". Em **41**
páginas (36 serviços) há algo próprio, quase sempre o nome da fila: "Fale Conosco - Prefeituras",
"Fale Conosco - IPVA e Veículos". É o assunto da D-RSSV-2.

### 3.2 O tamanho

| Letras por serviço | Mediana | p90 | p95 | Máximo | Soma | Endereços |
| --- | --- | --- | --- | --- | --- | --- |
| Hoje | 445 | 1.374 | 1.939 | 5.077 | 379.495 | 501 |
| Com a ficha inteira (593) | 2.366 | 4.943 | 5.798 | 13.144 | 1.515.157 | 4.240 |
| **Proposta**, com os descartes da §4 (427) | 2.124 | 4.677 | 5.465 | 12.839 | 1.043.019 | 2.585 |

Não é um tamanho novo para o Auli: os serviços de MG já têm mediana de 3.475 letras e máximo de 15.904.

**Nada se perde.** Conferi por um segundo caminho, sem usar o código novo, se cada palavra das seções que entram
está no resultado: está, nas 593. As únicas diferenças, em 13 páginas, são palavras que o portal parte ao meio
no negrito ("D ownload") e que o código novo junta. Nenhum endereço de hoje some, e nenhuma etiqueta HTML sobra.

**Dados pessoais.** Nenhum CPF ou CNPJ formatado e nenhum nome novo de pessoa. Entram 13 endereços de e-mail a
mais (setores da Fazenda e modelos como `nome@município.gov.br`) e dois telefones de setor, todos já públicos
na ficha.

### 3.3 A busca do chat

A busca usa o público, a classe, o título e os **300 primeiros caracteres** da descrição. Essa fórmula vale para
todos os estados e não muda aqui. Por isso a "Descrição" continua vindo primeiro.

O texto que a busca lê fica idêntico em 198 serviços. Nos outros 395 muda: ora só a quebra de linha, ora porque a
descrição é curta e o Público e as Etapas completam as 300 letras. O efeito, medido nos dois servidores:

| O serviço certo aparece… | Hoje | Ficha inteira | Proposta |
| --- | --- | --- | --- |
| 427 títulos: em 1º | 414 | 414 | 414 |
| 427 títulos: entre os 5 | 425 | 425 | 425 |
| 60 perguntas de contribuinte: em 1º | 46 | 46 | 45 |
| 60 perguntas de contribuinte: entre os 5 | 57 | 58 | 58 |
| Serviços **diferentes** entre os 5, em média | 3,6 | 3,7 | **5,0** |

A busca acha o mesmo que hoje. O que muda é que as cinco vagas passam a trazer cinco serviços, e não o mesmo duas
vezes.

### 3.4 As respostas

Doze perguntas ao modelo de produção, com os dados de hoje e com a ficha inteira, uma vez cada:

| Pergunta | Hoje | Com a ficha inteira |
| --- | --- | --- |
| Quanto tempo demora a devolução de IPVA? | "não traz informação" | 5 dias úteis e até 6 meses |
| Que documentos para isenção de IPVA de táxi? | "o formulário e a documentação restante" | a lista, com o link do formulário |
| Que documentos para isenção de pessoa com deficiência? | "consulte a Carta de Serviços" | a lista, com o laudo por tipo de deficiência |
| Que documentos para baixar a inscrição? | "consulte a Carta de Serviços" | a lista por perfil; para sócio e contador, nenhum |
| Quem pode pedir a troca do contador? | "contribuinte ou contador" | titular, participante ou responsável legal |
| Onde consulto os débitos parcelados? Quero o link | o link da ficha | o link direto da consulta |
| Como credenciar para emitir NF-e? | manda ao serviço e à FAQ | o endereço do pedido e o prazo de 2 dias úteis |
| Como desistir de uma impugnação? | só o nome do serviço | portal, menu, documentos |
| Como peço cópia de processo? | só o nome do serviço | portal, menu, o que informar |

Nas outras três (débitos por advogado, inscrição suspensa, avaliação no inventário) a resposta já era boa e
continuou equivalente. Três deslizes a vigiar:

- na dos débitos parcelados, o título do serviço nos Detalhes saiu com o link direto no lugar do link da ficha.
  A lista de fontes continua certa. Com os dados de hoje houve um caso do mesmo tipo, numa FAQ;
- na da inscrição suspensa, "10 dias" virou "10 dias úteis";
- na da baixa, a lista certa está lá, mas a resposta passou de 101 para 422 palavras e abre pela regularização de
  baixa **de ofício**, que não é o que se perguntou. Com mais texto à mão, o modelo às vezes responde demais.

Repeti as doze com o serviço repetido já junto e os avisos fora. As respostas ficaram iguais ou melhores: a da baixa
passou a responder só o que se perguntou, e sumiu a falsa escolha entre "empresa" e "cidadão", que era a mesma ficha
duas vezes. Uma saiu confusa: a do prazo para contestar a avaliação misturou os 20 dias do contribuinte com os 20
dias de análise. Tratei isso como detalhe, e era o sinal de um erro grave (§11.2).

### 3.5 O custo

| Serviços + FAQs, por pergunta | Hoje | Ficha inteira | Com os descartes |
| --- | --- | --- | --- |
| **Tokens, com a saída, mediana** | **10.342** | **15.794** (+53%) | **13.820** (+34%) |
| Perguntas por minuto no limite do provedor | 24 | 15 | 18 |
| Palavras da resposta, mediana | 141 | 243 | 209 |

O limite do provedor é de 250 mil tokens por minuto, e a janela do modelo (131 mil) fica longe. O tempo de resposta
quase não muda (4,1 s para 4,5 s). Na opção **Geral**, que também leva cinco serviços, o pedido cresce 30% na mediana
com a ficha inteira; com os descartes não medi. O MCP devolve o mesmo bloco de serviços, que cresce junto.

No site, o arquivo da aba Empresas passa de 79 kB para 197 kB compactado, e o da aba Cidadãos, de 41 kB para 98 kB.
Abri a ficha 1705 com o texto novo no site: legível no computador e no celular, sem estourar a largura.

**A busca da aba Serviços fica mais larga**, porque ela procura também na descrição. Entre os 353 serviços de
Empresas:

| Termo | Hoje | Ficha inteira | Termo | Hoje | Ficha inteira |
| --- | --- | --- | --- | --- | --- |
| ipva | 39 | 45 | certidão | 15 | 39 |
| parcelamento | 20 | 25 | e-cac | 66 | 240 |
| itcd | 14 | 16 | procuração | 3 | 177 |

Assunto específico quase não muda; palavra de procedimento passa a achar metade da lista (D-RSSV-8).

## 4. O que mais dá para descartar

Os 427 serviços têm, com a ficha inteira, 1,12 milhão de letras. Três quartos são Documentos (26%), Etapas
(25%) e Descrição (24%); a Legislação leva 10%, e mais da metade dela são endereços.

### 4.1 Sai por regra

| O quê | Onde | Efeito | Por que não faz falta |
| --- | --- | --- | --- |
| **O mesmo serviço em dois públicos** | 158 serviços | 593 → 427 fichas | O texto é idêntico. O serviço continua nas duas abas do site, com as mesmas contagens |
| "Os documentos devem ser anexados no Protocolo Eletrônico nos locais e formatos indicados dentro do próprio serviço" | 254 linhas | 30,7 mil letras | Não diz nada que o próprio formulário não mostre |
| "Assinatura Eletrônica, PDF, P7S e solução de erros - saiba mais aqui" | 237 linhas | 29,6 mil letras | É só um link, e 32 FAQs tratam de assinatura e de P7S |
| O endereço do botão "Acessar o serviço", se já está no texto | 203 de 286 | 17,6 mil letras | Repetição. Nos outros 83 ele entra no fim |

Só sai a linha que é **inteira** o aviso. Em três fichas (1899, 1906 e 1912) ela continua com "A declaração do item 4
acima deve ser assinada digitalmente", e essa fica.

Os dois avisos e o botão rendem pouco (7% do texto); quem baixa a conta é juntar o serviço repetido.

### 4.2 Não sai

- **"Após a análise dos documentos … acessível pelo menu Acompanhamento de Protocolo Eletrônico"** (186 fichas, 37 mil
  letras). Parece texto-padrão, mas, sem as três seções do pedido, é o único lugar que diz onde acompanhar o pedido.
  Só duas FAQs falam disso, e nenhuma em geral.
- **Público, "Sem custo", Legislação e "Comprovante da capacidade de representação".** Repetem-se muito e respondem
  perguntas comuns: quem pode, quanto custa, com base em quê, que documento.
- **Qualquer linha só por se repetir.** Testei apagar toda frase que aparece em muitas fichas. Estraga: "Pessoa Física:",
  "Produtor Rural:" e "Até 3 (três) dias úteis" se repetem justamente porque importam.

### 4.3 Programa encerrado: marcar, e não tirar

Nove fichas são de programa ou benefício que já acabou, e só uma avisa no título. Fiz seis perguntas ao modelo de produção com três
versões dos dados:

| Versão | Resultado |
| --- | --- |
| Ficha inteira, sem marca | Oferece o Plano Rio Grande (encerrado em 13/12/2024) como opção para parcelar hoje, em **3 de 3** vezes. Com os dados de hoje, dizia que acabou |
| Sem as nove fichas | "O Portal não traz informação" sobre o Plano Rio Grande e sobre o prazo do edital |
| Com "(encerrado)" no título | **Certo nas 6**, com a data do fim. Repetida três vezes na versão final, a pergunta do parcelamento não ofereceu mais o Plano |

A marca é a que o portal já usa nas FAQs, e o prompt do chat já explica ao modelo o que ela quer dizer.

**Há um erro no ar que isto conserta.** Hoje, a quem pergunta se pode aderir ao Refaz Óticas, o chat responde que sim. O
prazo terminou em 30/11/2026, e está numa seção que a coleta joga fora.

Tentei reconhecer o fim do prazo pelo texto. A regra deixou escapar o edital 3/26 e, mais frouxa, marcaria programa
aberto. Por isso a lista é feita à mão (D-RSSV-12).

### 4.4 Sobras de fichas isoladas

Há perto de 190 trechos dispensáveis em 150 fichas, 2,4% do texto. O maior é o 1999, com 4,9 mil letras de notícia. Os
outros são frase repetida em duas seções, descrição que só repete o título e restos de página ("Clique no botão
abaixo"). Cada um pediria uma regra só para si, que quebraria quando o portal mexesse na ficha. **Não compensa.**

Duas informações vencidas ficam à vista e só o portal pode corrigir: "restrito durante a pandemia" (1500) e uma
autorização até 13/12/2023 (1743).

### 4.5 O que falta: tabelas coladas como figura

As fichas têm 39 figuras. Quase todas são telas de sistema, mas cinco serviços têm **tabelas que não existem em
texto** na ficha:

- **1701 e 1815:** os descontos na multa (50% até o 30º dia, 30% depois);
- **1701:** o número de parcelas, a entrada e a garantia por tipo de débito;
- **2977, 4485 e 4548:** os descontos dos três Refaz, já encerrados.

Transcrevi as duas primeiras na cópia e perguntei. Só **1 de 3** respostas melhorou: nas outras duas a busca nem traz o
1701. Sem elas, o chat ainda erra ao dizer que o ICMS da GIA nunca se parcela sem garantia. Pela tabela, pode em até 12
vezes. O conserto pede outro caminho, provavelmente uma FAQ ou um par de legislação, e fica para depois (D-RSSV-14).

## 5. As decisões

| | O quê | Por quê |
| --- | --- | --- |
| **D-RSSV-1** | Entra tudo, menos as três seções do pedido, reconhecidas pelo título | É o pedido. É uma lista do que **sai**, e não do que entra: se o portal criar uma seção, ela aparece em vez de sumir |
| **D-RSSV-2** | As três saem **sempre**, também nas 41 páginas com contato próprio | É a leitura direta do pedido. Quase todas só dizem o nome da fila do Fale Conosco, e distinguir exigiria manter a lista das versões do texto-padrão |
| **D-RSSV-3** | A "Descrição" vem primeiro e sem título; as outras, como `Prazo:` e o texto embaixo, com uma linha em branco entre elas | Preserva o começo que a busca lê. O site mostra texto puro, então `##` apareceria como está |
| **D-RSSV-4** | O texto sai pelo `html_para_texto` do kit, sem `quebras_do_fonte` | É o conversor que as FAQs de vários estados já usam: um item por linha e todos os links. Com `quebras_do_fonte`, só 33 páginas mudam, e em parte delas a frase quebra no meio |
| **D-RSSV-5** | O endereço do botão "Acessar o serviço" entra no **fim**, e só se ainda não estiver no texto | Entra em 83 serviços e se repetiria em 203. No começo, atrapalharia a busca |
| **D-RSSV-6** | Seção vazia ("--", ".") e imagem ficam de fora | A seção vazia não diz nada. A imagem não tem texto que se possa ler na coleta; o link em volta dela fica |
| **D-RSSV-7** | Sem teto de tamanho | O maior tem 13 mil letras e cabe com folga. Cortar tiraria justamente documentos e prazos, que ficam no fim |
| **D-RSSV-8** | A busca da aba Serviços não muda nesta entrega | Achar "laudo" ou "CRC" nos documentos é útil. Se incomodar, limita-se ao título e à primeira parte, só no site |
| **D-RSSV-9** | Página sem a ficha é **erro**, e não descrição vazia | O serviço vai para a lista de falhas, e a guarda do `update-rs-servicos.sh` para a rodada quando o total encolhe |
| **D-RSSV-10** | Saem os dois avisos genéricos do protocolo eletrônico | São 491 linhas que não ajudam a responder nada (§4.1) |
| **D-RSSV-11** | O mesmo serviço em dois públicos vira **um**, que aparece nas duas abas | Devolve uma das cinco vagas do chat e um terço das fichas. O link mostrado é o do primeiro público que o lista; a página é a mesma |
| **D-RSSV-12** | Programa encerrado fica, com "(encerrado)" no título, por uma lista conferida à mão | Tirar faz o chat dizer que não sabe; deixar sem marca faz oferecer o que acabou. O preço: programa que terminar depois pede uma linha nova na lista |
| **D-RSSV-13** | Não há limpeza ficha a ficha | 2,4% do texto, à custa de uma regra por caso (§4.4) |
| **D-RSSV-14** | As tabelas em figura não são transcritas aqui | O teste ajudou 1 de 3 perguntas. Merece um conserto próprio (§4.5) |
| **D-RSSV-15** | O "Prazo" que é só um tempo solto vira "Prazo de atendimento", com uma linha dizendo que é o tempo do órgão | Sem isso, o chat o lê como prazo do contribuinte (§11.2). O prazo que conta da ciência do contribuinte fica como no portal |
| **D-RSSV-16** | A tabela de parcelas do 1701 é digitada no lugar da figura, com uma frase de abertura, e só vale para a figura de 31/12/2026 | Pergunta sobre parcelar se responde por essa página, e ela não chegava ao chat (§11.4). Revê a D-RSSV-14 só nessa tabela |

As catorze primeiras foram aprovadas como estão em 31/12/2026, incluindo a **D-RSSV-2** (contatos próprios), a
**D-RSSV-11** (juntar os públicos) e a **D-RSSV-12** (a lista dos encerrados), que muda o título que o portal dá.
A **D-RSSV-15** veio depois, da conferência no ar, e entrou com o PR #346.

## 6. O desenho

Este é o desenho do PR #345. A `main` tem também a função `secao_prazo`, da D-RSSV-15 (§11.2).

Em `extrair_descricoes.rs` saem `build_descricao`, `clean_text`, `extract_and_replace_links`,
`extract_selector_content` e `LINK_REGEX`. Entra:

```rust
/// As seções que ficam fora da descrição: os canais de contato e de acompanhamento da Receita, texto-padrão que
/// se repete palavra por palavra em 394 das 593 páginas (21/12/2026) e tomaria o lugar do serviço no contexto.
const SECOES_FORA: [&str; 3] = [
    "Mecanismos de Comunicação",
    "Procedimentos para Receber e Responder as Manifestações",
    "Mecanismos de Consulta sobre o Andamento do Serviço e Manifestação",
];

/// As linhas que são SÓ um aviso genérico do protocolo eletrônico, iguais em mais de 200 serviços. A que traz
/// algo mais na mesma linha fica (no 1899: "A declaração do item 4 acima deve ser assinada digitalmente").
fn aviso_generico(linha: &str) -> bool {
    linha
        .trim_end_matches(['.', ';'])
        .ends_with("nos locais e formatos indicados dentro do próprio serviço")
        || linha.starts_with("Assinatura Eletrônica, PDF, P7S e solução de erros")
}

fn descricao_da_ficha(html: &str) -> Option<String> {
    let doc = Html::parse_document(html);
    // A imagem sai e o link em volta dela fica. Quase todas são telas e botões; as poucas tabelas coladas como
    // figura (1701, 1815, 2977, 4485, 4548) não têm texto que se possa ler aqui.
    let ficha = doc.select(&FICHA).next()?.html();
    let ficha = IMG.replace_all(&ficha, "");
    let texto = |h: &str| {
        let opcoes = Opcoes {
            base: Some(SERVICOS_API_BASE),
            quebras_do_fonte: false,
        };
        html_para_texto(h, opcoes)
            .lines()
            .filter(|l| !aviso_generico(l))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (botao, secoes) = ficha.split_once("<h4>")?;
    let mut partes: Vec<String> = secoes
        .split("<h4>")
        .filter_map(|secao| {
            let (titulo, corpo) = secao.split_once("</h4>")?;
            let (titulo, corpo) = (texto(titulo), texto(corpo));
            let vazia = !corpo.contains(char::is_alphanumeric);
            if vazia || SECOES_FORA.contains(&titulo.as_str()) {
                None
            } else if titulo == "Descrição" {
                Some(corpo)
            } else if titulo.ends_with('?') {
                Some(format!("{titulo}\n{corpo}"))
            } else {
                Some(format!("{titulo}:\n{corpo}"))
            }
        })
        .collect();
    partes.retain(|p| !p.is_empty());
    let mut ficha = partes.join("\n\n");
    // Do topo (o botão e os links dos aplicativos) só entra a linha com endereço que o texto ainda não tem.
    for linha in texto(botao).lines() {
        let mut urls = linha.split('"').skip(1).step_by(2);
        if urls.any(|u| !ficha.contains(u.trim_end_matches('/'))) {
            ficha.push_str("\n\n");
            ficha.push_str(linha);
        }
    }
    Some(ficha)
}
```

Em `servicos/mod.rs`, depois de ler os arquivos de cada público e antes de agregar, `um_link_por_servico` e depois
`marcar_encerrados`. A agregação do kit já junta por link e guarda uma ocorrência por público: basta o link ser um só.

```rust
/// Programas com prazo de adesão vencido que continuam no portal sem aviso no título (conferidos em 31/12/2026).
/// Lista à mão: a data do fim vem escrita de um jeito em cada ficha, e marcar um programa aberto seria pior.
const ENCERRADOS: [&str; 8] = [
    "2163", // dispensa do ajuste ST, 2º semestre de 2022
    "2226", // Plano Rio Grande, 13/12/2024
    "2243", // isenção de caminhões e ônibus (enchentes), 31/03/2025
    "2977", // Refaz Frigoríficos, 29/05/2026
    "3149", // edital 2/25, 30/04/2026
    "4404", // edital 3/26, 18/12/2026
    "4485", // Refaz Óticas, 30/11/2026
    "4548", // Refaz Cervejarias, 30/11/2026
];

/// Põe no título a marca que o portal usa nas FAQs e que os prompts do chat já explicam ao modelo. Sem ela, a
/// ficha inteira esconde o prazo, e o chat oferece o programa como opção para parcelar hoje.
fn marcar_encerrados(inputs: &mut PerPublicoServicos) {
    for s in inputs.iter_mut().flat_map(|(_, servicos)| servicos) {
        let id = s.link.rsplit_once("servico=").map_or("", |(_, id)| id);
        if ENCERRADOS.contains(&id) && !s.titulo.contains("encerrado") {
            s.titulo = format!("{} (encerrado)", s.titulo.trim_end());
        }
    }
}

/// O portal dá ao mesmo serviço um endereço por público (`/servicos-ao-cidadao/servicos?servico=1705` e
/// `/servicos-a-empresas/servicos?servico=1705`), com a mesma ficha. Fica o do primeiro público que o lista, e a
/// agregação, que junta por link, vê um serviço só, com uma ocorrência em cada público.
fn um_link_por_servico(inputs: &mut PerPublicoServicos) {
    let mut primeiro = std::collections::HashMap::new();
    for s in inputs.iter_mut().flat_map(|(_, servicos)| servicos) {
        if let Some((_, id)) = s.link.rsplit_once("servico=") {
            s.link = primeiro
                .entry(id.to_string())
                .or_insert_with(|| s.link.clone())
                .clone();
        }
    }
}
```

As três linhas de cabeçalho (tipo, classe, título) que o `aggregate_servicos` retira continuam sendo escritas por
quem chama, então nada muda dali em diante.

**Como fica o serviço 1705** (começo e fim; o meio tem as etapas, com 15 endereços):

```text
Nesta consulta é possível consultar todos os pagamentos de tributos realizados pelo contribuinte e os débitos que
ainda se encontram em parcelamento ou em cobrança.
Pelo código principal da arrecadação pode-se verificar a que tipo de arrecadação refere-se, […]

Público:
Sócio, responsável legal ou contador com acesso ao e-CAC da empresa.

Etapas para realização do serviço:
Pessoa Jurídica
Consulta de Pagamentos Realizados em Débitos em Cobrança [e-CAC] "https://www.sefaz.rs.gov.br/Cobranca/credito/…"
[…]

Prazo:
Imediato.

Legislação Aplicada:
INSTRUÇÃO NORMATIVA DRP Nº 045/98 "http://www.legislacao.sefaz.rs.gov.br/…", TÍTULO III, Capítulo XIII.
```

**Testes.** São cinco: uma ficha com tudo o que as páginas têm (botão, link com negrito dentro, `http`, link sem o
domínio, lista, imagem, seção vazia, seção desconhecida e as três de fora); os avisos e o botão repetido; uma página
sem ficha; o mesmo serviço em dois públicos; e a marca de encerrado. Pus doze defeitos de volta, um por vez, e os
testes pegaram os doze. Conferi também que, dos descartes, nenhum endereço some das 427 fichas, a não ser o do link do
aviso de assinatura.

## 7. Passo a passo

1. **PR do scraper**, com o código e os testes da §6. Verificar: testes, `fmt`, `clippy`, as guardas e
   `check-dados-pessoais.sh`.
2. **Merge** e `main` atualizada nesta máquina.
3. **Guardar o estado de hoje:** cópia de `data/rs/rs-servicos-snapshot.json` fora de `data/`. O script apaga a
   cópia dele quando a coleta dá certo.
4. **Recoletar**, em terminal próprio: `scripts/tools/update-rs-servicos.sh --no-serve`. Baixa as páginas de novo.
   **Na primeira vez ele vai parar** com "o snapshot ENCOLHEU (593 → 427)": é a guarda contra serviço perdido, e aqui a
   queda é a junção dos públicos. Conferir que são 427 ou mais, que nenhuma página falhou e que a mediana está perto
   de 2.100 letras. Só então apagar a cópia `.anterior` e repetir com `--keep-cache`, como a mensagem explica.
5. **Reiniciar o servidor e publicar o site.** Entre o começo do passo 4 e o fim dos pacotes o servidor não pode
   ser reiniciado: ele recusa subir com documento novo sem pacote.
6. **Conferir no ar:** as doze perguntas da §3.4 e as seis dos programas encerrados, três vezes cada, mais a ficha
   1705 nas abas Empresas e Cidadãos.

**Desfazer:** devolver a cópia do passo 3, rodar `auli-collections rs` e `build-packs.sh rs servicos`, reiniciar e
publicar. Não é preciso desfazer o código.

## 8. Portões humanos

1. As decisões da §5. **Aprovadas em 31/12/2026.**
2. O merge do PR. **Feito em 31/12/2026.**
3. A recoleta (passo 4), que muda os dados do RS. **Feita em 31/12/2026.**
4. O reinício e a publicação. **Feitos em 31/12/2026**, e de novo depois do conserto do prazo.

## 9. Fora de escopo

- **As tabelas em figura** (§4.5). A de descontos também falta na FAQ "Existem descontos para pagamento ou para
  parcelamento?".
- **A fórmula da busca** (os 300 caracteres). Mudou depois deste estudo, à parte: o serviço passou a entrar inteiro
  no índice, nos 27 estados.
- **O mapa de sistemas e temas** (`auli-collections extrair-servicos`), feito das descrições antigas. Continua
  valendo; refazê-lo é outra rodada de modelo.
- **Os outros estados.** Cada portal tem o seu desenho.

## 10. O que este estudo não mediu

- As doze perguntas foram feitas uma vez em cada versão, e as dos programas encerrados, de uma a três. O modelo varia
  de uma vez para outra; por isso o passo 6 repete.
- As doze rodaram com a versão junta e limpa, antes da marca de "(encerrado)". A marca só muda oito títulos.
- Na opção Geral medi só o tamanho do pedido, não a qualidade das respostas.
- O tempo da recoleta com as 593 páginas vindas da rede.

## 11. O que aconteceu no ar

### 11.1 A recoleta

As páginas vieram todas, sem falha: 427 serviços, nenhum a mais nem a menos que os do estudo, e nove
avisando no título que acabaram. Só duas fichas tinham mudado no portal desde 21/12.

No chat, Refaz Óticas e Plano Rio Grande passaram a ser dados como encerrados, com a data. A devolução de IPVA ganhou
o prazo, e a baixa de inscrição, os documentos. Na aba Serviços, a ficha 1705 aparece inteira no computador e no
celular.

### 11.2 O erro que a ficha inteira trouxe

A seção "Prazo" é quanto o **órgão** leva para atender, mas a página não diz isso. O chat a leu como prazo do
**contribuinte**:

| Pergunta | Resposta no ar, antes do conserto | O certo |
| --- | --- | --- |
| Qual o prazo para recorrer ao TARF? | "até 300 dias" | 15 dias no recurso voluntário (Lei 6.537/73, art. 45); a ficha não informa |
| A mesma, na opção Geral | 15 dias, mais "até 300 dias para a entrega da petição" | só os 15 dias |
| Qual o prazo para impugnar um auto de lançamento? | 30 dias, mais um "até 1 ano" | só os 30 dias |

Antes da ficha inteira, o chat dizia que o portal não informa o prazo para recorrer. O erro ficou no ar das 2h45 às
10h28 de 31/12/2026.

**O conserto (D-RSSV-15).** Em 168 das 427 fichas, o texto passa a ser:

```text
Prazo de atendimento:
Até 300 (trezentos) dias.
Esse é o tempo que o órgão leva para concluir, e não o prazo para pedir ou recorrer.
```

Nada mais mudou nas fichas. Com o conserto no ar, fiz onze perguntas em Serviços e na opção Geral, dez delas de prazo ou
de tempo de atendimento, e nenhuma resposta confundiu os dois.

**A lição:** ao pôr um campo novo no contexto do chat, perguntar por ele do jeito que o contribuinte perguntaria, antes
de publicar. As doze perguntas da §3.4 não tinham nenhuma sobre o prazo para recorrer.

### 11.3 O que ficou em aberto

- **O prazo para contestar a avaliação do ITCD.** Serviços responde com os 20 dias da segunda etapa, contados do parecer.
  A primeira etapa também tem 20 dias, mas contados da ciência da avaliação (Lei 8.821/89, art. 14), e nenhuma
  ficha do portal diz isso.
- **As tabelas em figura** (§4.5) continuam fora.
- **A conferência foi menor que a do passo 6.** Em vez das dezoito perguntas três vezes cada, foram oito depois da
  recoleta e onze depois do conserto, uma vez cada.

### 11.4 A página dos parcelamentos (D-RSSV-16)

"Em quantas vezes posso parcelar o ICMS declarado em GIA sem dar garantia?" tinha como resposta que não se pode. A página
"Parcelamentos - Informações Gerais" (1701) traz a regra, 12 parcelas, mas por duas razões ela não ajudava:

- **A busca não a achava.** Em 12 perguntas sobre parcelar, a ficha ficou entre as cinco do chat em 4. O começo do texto,
  que é o que a busca lê, não fala em ICMS nem em GIA.
- **A regra está numa figura.** No teste da §4.5 a tabela foi só para o texto, sem mexer no que a busca lê, e ajudou uma
  pergunta em três.

Com a frase de abertura e a tabela digitada, a ficha fica entre as três primeiras nas 12 perguntas, e nenhum outro serviço
perde lugar na busca pelo próprio título (425 de 427, antes e depois). Se o portal trocar a figura, a tabela sai do
texto e a coleta avisa.

Um campo de resumo escrito por modelo, como o das consultas, foi medido nos 427 serviços e não resolve: sem a tabela no
texto, o resumo também não fala da GIA, e a ficha continuou em 4 das 12.
