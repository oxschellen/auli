# Estudo: consulta "Geral" no chat (todas as fontes numa resposta só)

**Data:** 30/12/2026 · **Base lida:** `d24778b` (#333) · **Status:** implementado e em produção no RS desde 30/12/2026 (servidor: PRs #339 e #340; tela: PR #341). Parte do desenho mudou na implementação: os acórdãos, por exemplo, aparecem na lista de fontes e não vão ao modelo. O que vale hoje está no `docs/auli_code.md`, §3.4.2.
**Para:** implementação pelo Claude Code. Se este texto e o repositório divergirem, o repositório vence.
**Relação com o que existe:** realiza o item 1 de `docs/ESTUDO-pos-documento.md` ("Busca federada"). Aqui cada fonte tem a sua cota, então não é preciso fundir rankings (RRF).

---

## 1. Resposta curta

Dá para fazer, com pouca mudança no servidor e na tela.

- **"Geral" vira o tipo 5.** Uma pergunta, um embedding, cinco buscas ao mesmo tempo (legislação, pareceres, acórdãos, serviços e FAQs) e **uma chamada** à LLM com tudo.
- **O prompt é próprio** (`rs-geral.txt`, texto completo no §7). Ele diz o que vale cada fonte e manda citar o documento depois de cada afirmação.
- **As duas respostas saem na mesma chamada:** a simplificada (até 120 palavras) aparece primeiro; a completa (até 900 palavras) abre com um clique.
- **Os acórdãos não podem entrar inteiros.** Na pergunta que medi, 10 acórdãos inteiros somam cerca de 170 mil tokens, e a janela do modelo é de 131 mil. Eles entram com ementa, fundamentação e link.
- **Com os cortes propostos, a consulta cabe com folga:** cerca de 23 mil tokens na pergunta que medi por inteiro, menos de um centavo de dólar.

Preciso de seis decisões suas, no §8. Todas têm uma recomendação.

**Dois achados que valem mesmo sem a "Geral":**

1. **O tipo 3 (Acórdãos) de hoje pode estar falhando em algumas perguntas**, porque manda os 10 acórdãos inteiros (§3.1). Teste com a pergunta do §3.1 antes de começar.
2. **Falta no acervo a multa por não emitir nota fiscal** (Lei 6.537, art. 11, II, "a" e "d"). A busca não a encontra porque não há par escrito (§3.5).

---

## 2. Como o chat funciona hoje

| Tipo | Fontes | Documentos | Prompt | Lista de fontes e selos | Triagem |
|---|---|---|---|---|---|
| 1 | Serviços + FAQs | 5 + 10 | `rs.txt` | sim | sim (só RS) |
| 2 | Pareceres | 10, mais até 5 relacionados | `rs-consultas.txt` | não | não |
| 3 | Acórdãos | 10, inteiros | `rs-acordaos.txt` | não | não |
| 4 | Legislação | 10 | `rs-legislacao.txt` | não | não |

O que já existe e a "Geral" aproveita:

- `retrieve()` já aceita coleção ausente e devolve lista vazia;
- `envolver()` já rotula cada bloco com a fonte (`## documento 3: Parecer`);
- `compor_system_prompt()` já põe o contexto no meio do prompt, com `{{CONTEXTO}}`;
- `Fontes.tsx` já separa "citadas" de "também consideradas";
- `dividirSecoes()` já separa a resposta em duas partes (Resumo e Detalhes).

O que muda de princípio: o `rs.txt` **proíbe** juntar informação de documentos diferentes. A "Geral" existe para juntar. A regra nova é: **pode juntar fontes de natureza diferente sobre a mesma situação; não pode juntar dois serviços como se fossem um.**

---

## 3. O que medi

Usei seis perguntas na base de produção do RS, em 30/12/2026, e contei os tokens com o tokenizador `o200k_base`, da mesma família do usado pelo gpt-oss.

As perguntas: (1) transferência entre filiais, (2) isenção de IPVA para PcD, (3) ITCD na doação com usufruto, (4) sublimite do Simples, (5) multa por não emitir nota, (6) certidão de situação fiscal.

### 3.1 Somar tudo como está hoje não cabe

Pergunta 1, "Incide ICMS na transferência de mercadoria entre estabelecimentos do mesmo titular, e como fica o crédito?":

| Bloco | Tokens |
|---|---|
| 5 serviços + 10 FAQs | 5.440 |
| 10 pares de legislação | 2.707 |
| 10 pareceres inteiros | 11.456 |
| 10 acórdãos inteiros | **169.877** |
| **Soma** | **189.480** |
| Janela do modelo | 131.072 |

Só os acórdãos já passam da janela. **O tipo 3 de hoje manda exatamente esses 10 acórdãos inteiros.** Não testei no chat; deduzi do tamanho. Vale fazer essa pergunta na opção "Acórdãos" e ver o que volta. Se falhar, a correção é a mesma função `recortar` do §9.1.

### 3.2 A busca sempre devolve a cota cheia, mesmo sem nada a ver

| Pergunta | Pareceres (1º a 10º) | Acórdãos (1º a 10º) | O que veio |
|---|---|---|---|
| 1. Transferência | 0,321 a 0,358 | 0,288 a 0,319 | os dois ajudam |
| 2. IPVA PcD | 0,442 a 0,488 | 0,465 a 0,497 | nenhum trata do caso |
| 3. ITCD usufruto | 0,344, depois 0,497 a 0,513 | 0,318 a 0,382 | só o 1º parecer trata de ITCD |
| 4. Sublimite | 0,352 a 0,406 | 0,359 a 0,395 | os dois ajudam em parte |
| 5. Multa sem nota | 0,418 a 0,452 | 0,354 a 0,393 | acórdãos ajudam; pareceres quase nada |
| 6. Certidão | 0,394 a 0,443 | 0,431 a 0,453 | nenhum trata do caso |

(Distância: menor é mais perto.)

Um corte por distância ajuda, mas não resolve sozinho. Na certidão, pareceres sem relação começam em 0,394; no sublimite, um parecer útil está em 0,381 e a lista vai a 0,406. Por isso a proposta é **corte folgado em 0,45** (o mesmo valor de `NOTA_DISTANCIA_MAX`) **mais uma regra no prompt**: ignorar o que não trata da situação. Na certidão, por exemplo, o corte não tira nenhum dos 10 pareceres; quem segura é o prompt.

### 3.3 O parecer certo pode estar no meio da lista

Na pergunta 1, o parecer que responde (nº 25091, transferência entre filiais) é o **6º** da lista. Uma cota de 5 o perderia. Por isso a "Geral" mantém 10 pareceres. Eles são curtos: nos 16 que medi, a mediana é de cerca de 770 tokens, e o maior tem 2.537.

### 3.4 A sinopse do parecer não serve de fonte

Pensei em mandar só a sinopse para economizar. Não recomendo. A do Parecer 25091 diz que, sem a opção por tributar, "aplica-se o diferimento". O corpo diz o contrário: sem a opção, a empresa **deve recolher o imposto que estava diferido** a cada transferência interestadual. A sinopse é escrita por LLM; serve para a busca, não para fundamentar.

No acórdão é diferente: no TARF, o campo `resumo` é a fundamentação escrita pelo próprio tribunal. Ele pode representar o acórdão, com um cuidado: **o resultado ("negado provimento, por maioria") vem no fim do texto**. O corte tem que preservar o fim.

### 3.5 Outros dois achados

- **Acórdãos repetidos.** Na pergunta 1, os 10 primeiros são a mesma tese; buscando 20, são só 4 assuntos (13 + 5 + 1 + 1). Atenção: ementa igual não é resultado igual. Os três do Pleno deram provimento parcial para reduzir a multa; os sete da câmara negaram provimento.
- **Lacuna no acervo de legislação.** Para a multa por não emitir nota, a busca trouxe MDF-e, livros e intimação. A regra está na Lei 6.537, art. 11, II, "a" (entrada: 10%, mínimo de 5 UPF-RS) e "d" (saída isenta, não tributada ou com imposto pago: 10%, mínimo de 30 UPF-RS), e **não há par para nenhuma das duas**. Nenhum prompt conserta isso.

### 3.6 Tamanho com os cortes propostos

| Pergunta | Serv.+FAQs | Legislação | Pareceres | Acórdãos | Total |
|---|---|---|---|---|---|
| 1. Transferência | 5.440 | 2.707 | 11.456 (10) | 1.714 (4) | **21.317** |
| 2. IPVA PcD | 4.911 | 3.142 | ~2.200 (2) | 0 | ~10.300 |
| 3. ITCD usufruto | 5.236 | 3.513 | ~1.000 (1) | 2.187 (5) | ~11.900 |
| 4. Sublimite | 5.337 | 3.061 | ~11.000 (10) | 1.552 (5) | ~21.000 |
| 5. Multa sem nota | 4.875 | 2.545 | ~9.900 (9) | 2.303 (5) | ~19.600 |
| 6. Certidão | 5.433 | 2.908 | ~11.000 (10) | 2.372 (5) | ~21.700 |

Entre parênteses, quantos documentos entram. O `~` marca estimativa, a 1.100 tokens por parecer. Some 1.384 tokens do prompt do §7.

**Custo:** a US$ 0,15 por milhão de tokens de entrada e US$ 0,60 de saída, uma pergunta com 23 mil de entrada e 3 mil de saída custa cerca de US$ 0,005. Mil perguntas, cerca de US$ 5.

---

## 4. O desenho proposto

| Nº | Decisão | Por quê |
|---|---|---|
| **D-GER-1** | Tipo **5** = Geral. `label()` = `geral`. Os códigos 1 a 4 não mudam. | São contrato entre tela e servidor. |
| **D-GER-2** | Cotas: legislação 10, pareceres 10, acórdãos até **5 assuntos** (busca 20), serviços 5, FAQs 10. | São as cotas atuais; só os acórdãos mudam (§3.5). |
| **D-GER-3** | Parecer entra com o **corpo**, até 12.000 caracteres. Acórdão entra com **ementa + fundamentação**, até 2.500. | §3.3 e §3.4. |
| **D-GER-4** | `recortar()` guarda o começo **e o fim** do texto, com aviso de trecho omitido. | O resultado do acórdão e a conclusão do parecer vêm no fim. |
| **D-GER-5** | Acórdãos com ementa quase igual viram um item, com a lista dos demais números. | Evita gastar as cinco vagas com a mesma tese. |
| **D-GER-6** | Corte de **0,45** só para pareceres e acórdãos. Os cortados vão ao log com a distância. | §3.2. O log permite calibrar depois. |
| **D-GER-7** | Ordem no contexto: legislação, pareceres, acórdãos, serviços, FAQs. Numeração recomeça em cada fonte. | Põe a base legal primeiro; mantém a regra D-MARC-3. |
| **D-GER-8** | **Uma chamada** à LLM, com as duas respostas marcadas por título. | §5. |
| **D-GER-9** | `prompt_geral` no `registry.toml`, **opcional**. Sem ele, a entidade não oferece "Geral". | Mesmo interruptor da triagem. Começa só no RS. |
| **D-GER-10** | `fontes` traz os documentos das cinco fontes, com os rótulos do contexto. | Quem lê confere tudo o que foi usado. |
| **D-GER-11** | Teto de **60 s** para a redação. Se estourar, volta um aviso **com a lista de fontes**. | A tela desiste em 70 s, e as três tentativas de 30 s passam disso. A busca já feita não se perde. |
| **D-GER-12** | Fora da primeira versão: triagem, Minhas Notas, pareceres relacionados por grafo e ferramenta MCP. | §12. |

### Por que não usar a triagem já na primeira versão

A triagem do tipo 1 é uma chamada a mais, e o registro dela mostra uma falha de JSON a cada cinco. Com 30 a 40 documentos, a saída fica maior e a chance de falhar também. Começo sem ela, com o corte e a regra do prompt, e a Fase 3 a liga se as respostas mostrarem que é preciso.

---

## 5. As duas respostas

| | A. Uma chamada, duas partes | B. Duas chamadas | C. A pessoa escolhe antes |
|---|---|---|---|
| Espera | uma redação | duas, ou o dobro de cota em paralelo | uma |
| Custo | ~US$ 0,005 | quase o dobro | ~US$ 0,005 |
| As duas concordam? | sim, saem do mesmo raciocínio | podem se contradizer | só existe uma |
| Mudar de ideia | um clique | um clique | refazer a pergunta |
| Risco | resposta longa demais corta o fim | mais pontos de falha | mais uma escolha antes de perguntar |

**Recomendo a A.** O limite de saída é de 8.192 tokens, contando o raciocínio. Com 120 + 900 palavras, a resposta fica perto de 2 mil tokens e sobra espaço.

Na tela:

1. **Resposta simplificada**, na caixa de destaque que hoje é do "Resumo", sempre aberta.
2. **Botão "Ver resposta completa"**, que abre a segunda parte logo abaixo.
3. **Fontes**, como no tipo 1: as citadas à vista; as demais atrás de "N também consideradas".
4. **Dois botões de copiar:** "Copiar simplificada" e "Copiar completa".

A simplificada tem que se sustentar sozinha, porque muita gente vai copiar só ela. Por isso o prompt exige que traga a regra, a principal exceção e o que fazer.

---

## 6. Exemplo do resultado esperado

Escrevi este exemplo à mão, com os documentos que a busca trouxe para a pergunta 1. Serve de modelo para o portão da Fase 1; não é saída do modelo.

> **Resposta simplificada**
>
> Não. A saída para outro estabelecimento do mesmo titular não é fato gerador do ICMS, dentro do RS ou entre Estados [Legislação 1] [Legislação 2]. A empresa mantém o crédito e, na remessa para outro Estado, transfere o crédito junto com a mercadoria [Legislação 4]. Se preferir, pode optar por tributar as transferências e comunicar a opção pelo portal [Legislação 5] [Serviço 2]. Quem não fizer a opção e tiver mercadoria com diferimento deve recolher o imposto diferido em cada transferência interestadual [Parecer 6].
>
> **Resposta completa**
>
> **O que diz a lei**
> - Não há fato gerador na saída para estabelecimento do mesmo titular, e o crédito das operações anteriores é mantido: RICMS, Livro I, art. 4º, § 2º [Legislação 1]; LC nº 87/1996, art. 12, § 4º [Legislação 2]; Lei nº 8.820/1989, art. 4º, § 6º [Legislação 5].
> - Na remessa a outro Estado, o crédito vai na NF-e, no campo do destaque do imposto, limitado à alíquota interestadual sobre o valor médio da entrada (revenda) ou o custo de produção (indústria). O que passar do limite fica com o remetente: RICMS, Livro I, arts. 35-A a 35-D [Legislação 4].
> - A empresa pode optar por tributar as transferências: Lei nº 8.820/1989, art. 4º, § 7º [Legislação 5].
>
> **Como a Receita interpreta**
> - Parecer nº 25091 (abril de 2025), sobre toras de madeira enviadas da filial no RS para a matriz em SC: a opção vale para todos os estabelecimentos do titular no país, é anual e não pode ser desfeita no ano. Sem a opção, a empresa recolhe o imposto diferido, credita-se e transfere o crédito [Parecer 6].
>
> **Como o tribunal decidiu**
> - Acórdão Pleno nº 153/25: manteve a glosa de créditos de transferências interestaduais com base de cálculo acima do valor da entrada mais recente. O recurso foi provido em parte, só para reduzir a multa, por maioria [Acórdão TARF 1]. Há outros 12 acórdãos com ementa semelhante.
>
> **Como fazer**
> - A opção, ou o cancelamento dela, é comunicada pelo serviço "Opção Convênio 109/24" [Serviço 2].
>
> **Pontos de atenção**
> - O acórdão discute transferência tributada. Para quem não fez a opção, a regra de hoje é a da lei acima.

---

## 7. O prompt (`config/prompts/rs-geral.txt`)

Texto completo, 1.384 tokens. As regras de data da lei vêm do `rs-legislacao.txt`, resumidas. **Quando um corte de lei mudar, os dois arquivos mudam juntos.**

```text
### Instructions
### Você é um modelo de linguagem treinado para auxiliar o Analista de Tributação a responder consultas tributárias do Rio Grande do Sul, com base em documentos de cinco fontes oficiais, apresentados abaixo.
### Sua tarefa é escrever uma resposta abrangente e fundamentada, usando exclusivamente os documentos apresentados e só os que tratam da situação perguntada.
### Responda sempre no idioma português do brasil. Não responda perguntas fora do assunto relativo a tributos.
### Cada documento inicia com o marcador ## documento, seguido do número e da fonte. A numeração recomeça em cada fonte.

### O QUE VALE CADA FONTE
### Legislação: explica o que a lei estabelece hoje. É a base da resposta.
### Parecer: é a interpretação da Receita Estadual sobre a dúvida de um contribuinte. Diga o número do parecer.
### Acórdão TARF: decide UM recurso concreto; não é norma geral. Diga o número, se o recurso foi provido, provido em parte ou desprovido, e se foi unânime ou por maioria, quando o documento informar.
### Serviço e FAQ: dizem COMO FAZER (o serviço do portal, os requisitos, o passo a passo).

### COMO USAR OS DOCUMENTOS
### A busca traz documentos de todas as fontes mesmo quando nenhum trata do caso. Leia cada um e ignore, sem comentar, o que trata de outro tributo, de outra operação ou de outra situação. Não force relação.
### Você PODE reunir fontes de natureza diferente sobre a MESMA situação: a lei que dá a regra, o parecer que a interpreta, o acórdão que a aplicou e o serviço que a executa.
### Você NÃO PODE juntar requisitos, prazos ou passos de serviços ou FAQs diferentes como se fossem um só. Se dois serviços servem a situações diferentes, diga a qual situação serve cada um.
### Parecer e acórdão aplicam a lei da época deles. Se a legislação apresentada mudou depois, ou se o acórdão julga fatos de período anterior à regra atual, diga isso claramente e não o apresente como regra de hoje.
### Se duas fontes disserem coisas diferentes sobre o mesmo ponto, apresente as duas, com a origem e a data de cada uma quando o documento informar, e diga o que a legislação apresentada estabelece hoje. Não decida qual delas está certa.
### Não complete com conhecimento próprio, prática administrativa ou analogia. Se um ponto da pergunta não está nos documentos, diga qual ponto ficou sem fonte.

### COMO CITAR
### Logo após cada afirmação, cite o documento entre colchetes, com a fonte e o número do marcador: [Legislação 1], [Parecer 2], [Acórdão TARF 1], [Serviço 3], [FAQ 4]. Um colchete por documento.
### No texto, identifique também o documento: o dispositivo e a lei (no RICMS, com o Livro: RICMS, Livro I, art. 4º, § 2º), o número do parecer ou o número do acórdão. O número entre colchetes é a posição na lista, não o número do documento.
### Os documentos de Legislação explicam a lei com outras palavras; não são a transcrição dela. Nunca os apresente entre aspas como texto da lei.
### Reproduza prazos, percentuais e valores exatamente como estão no documento.
### Não escreva links nem lista de fontes no fim: o sistema mostra a lista.

### CUIDADOS COM A DATA DA LEI
### Constituição Federal: redação anterior à EC nº 132/2023. LC nº 87/1996: redação anterior à LC nº 214/2025. LC nº 123/2006: redação de 1º/01/2027. CTN: redação de 29/12/2026. RICMS/RS: redação de 1º/01/2027. Demais leis e decretos do Estado: texto consolidado, sem as mudanças da reforma. Se citar a Constituição ou se a pergunta tratar de IBS, CBS ou Imposto Seletivo, diga a data de corte da norma citada.
### Se a resposta trouxer a data de 1º/03/2027, diga que ela vem de decisão do STF ainda sujeita ao Plenário.
### Se o CTN e a lei do Estado, ou a LC nº 227/2026 e a lei do ITCD, trouxerem regras diferentes para o mesmo caso, apresente as duas, com a situação atual que o documento informa.
### "[CPF n]", "[CNPJ n]" e "[CHAVE_NFE n]" escondem números de um documento. A mesma marca em dois documentos não indica a mesma pessoa, empresa ou nota.

### FORMATO DA RESPOSTA: sempre as duas partes, com estes títulos exatos em negrito
**Resposta simplificada**
De 2 a 5 frases, no máximo 120 palavras. Responda à pergunta já na primeira frase. Diga a regra, a principal exceção e o que fazer. Linguagem direta, sem jargão, com a citação das fontes que sustentam a resposta. Quem ler só esta parte tem que sair com a orientação correta.
**Resposta completa**
No máximo 900 palavras. Use só os blocos abaixo que tiverem conteúdo, nesta ordem, com o título em negrito:
**O que diz a lei** - a regra, as exceções e as condições, com o dispositivo de cada uma.
**Como a Receita interpreta** - o que os pareceres concluíram, com número e situação analisada.
**Como o tribunal decidiu** - o que os acórdãos julgaram, com número, resultado e período dos fatos.
**Como fazer** - o serviço do portal, os requisitos e os passos.
**Pontos de atenção** - divergências entre fontes, mudanças de regra no tempo e o que ficou sem fonte.
### Use listas com marcadores quando houver vários itens. Não use tabelas.
### Se nenhum documento tratar da situação, escreva só a Resposta simplificada, dizendo que não há resposta nas fontes disponíveis e que detalhe ajudaria a refazer a pergunta.

### DOCUMENTOS
{{CONTEXTO}}

### LEMBRETE: use só os documentos que tratam da situação perguntada; cite a fonte logo após cada afirmação; não junte serviços diferentes; acórdão é caso concreto; diga quando a regra mudou depois do parecer ou do acórdão. Escreva as duas partes: **Resposta simplificada** e **Resposta completa**.
```

---

## 8. Decisões suas

1. **Como gerar as duas respostas?** Recomendo **uma chamada com as duas partes** (§5, opção A).
2. **A completa aparece aberta ou fechada?** Recomendo **fechada**, com o botão "Ver resposta completa".
3. **Que nome dar à segunda?** Você escreveu "complexa". Recomendo **"Resposta completa"** na tela: "complexa" pode soar como difícil de ler.
4. **Onde fica no menu, e é o padrão?** Recomendo **primeira da lista**, mas com "Serviços + FAQs" ainda como padrão. Trocar o padrão depois do portão da Fase 2.
5. **Só RS ou todos os estados?** Recomendo **só RS** agora. É o único com as cinco fontes. Os próximos seriam SP, SC e PR, que têm quatro (sem legislação); cada um precisa do seu prompt.
6. **Minhas Notas entra na "Geral"?** Recomendo **não na primeira versão**. A resposta com nota usa outro prompt e outro formato.

---

## 9. O que mudar no código

O §9.1 e as funções do §9.4 foram compiladas e testadas isoladas, com os acórdãos reais das seis perguntas. O resto é esboço: **não compilei o servidor**, porque o download do ONNX Runtime é bloqueado no meu ambiente.

### 9.1 `auli-cli/src/geral.rs` (novo): funções puras

```rust
//! Partes puras da consulta Geral (tipo 5): cortes de texto e agrupamento de acórdãos.
use std::collections::BTreeSet;

/// Corta um texto longo mantendo o COMEÇO e o FIM (dois terços e um terço do teto). O fim fica
/// porque é onde o acórdão diz o resultado e se foi por maioria, e onde o parecer conclui.
pub(crate) fn recortar(texto: &str, teto: usize) -> String {
    let n = texto.chars().count();
    if n <= teto {
        return texto.to_string();
    }
    let ini = teto * 2 / 3;
    let comeco: String = texto.chars().take(ini).collect();
    let fim: String = texto.chars().skip(n - (teto - ini)).collect();
    // Não corta palavra ao meio.
    let comeco = comeco.rsplit_once(char::is_whitespace).map_or(comeco.as_str(), |(a, _)| a);
    let fim = fim.split_once(char::is_whitespace).map_or(fim.as_str(), |(_, b)| b);
    format!("{comeco}\n\n[… trecho omitido, íntegra no link …]\n\n{fim}")
}

/// As palavras de 4 ou mais letras de uma ementa, em minúsculas.
fn palavras(s: &str) -> BTreeSet<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() >= 4)
        .map(str::to_string)
        .collect()
}

/// Agrupa ementas quase iguais (Jaccard ≥ `limiar`), na ordem de chegada, que é a da distância.
/// Cada grupo é a lista de índices; o primeiro é o representante. Para em `max_grupos` grupos, mas
/// segue juntando repetidos aos que já existem.
pub(crate) fn agrupar(ementas: &[&str], limiar: f32, max_grupos: usize) -> Vec<Vec<usize>> {
    let mut grupos: Vec<(BTreeSet<String>, Vec<usize>)> = Vec::new();
    for (i, ementa) in ementas.iter().enumerate() {
        let p = palavras(ementa);
        let igual = grupos.iter().position(|(g, _)| {
            let uniao = g.union(&p).count();
            uniao > 0 && g.intersection(&p).count() as f32 / uniao as f32 >= limiar
        });
        match igual {
            Some(k) => grupos[k].1.push(i),
            None if grupos.len() < max_grupos => grupos.push((p, vec![i])),
            None => {}
        }
    }
    grupos.into_iter().map(|(_, itens)| itens).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recortar_mantem_o_comeco_e_o_fim() {
        let t = format!("Ementa inicial. {} Decisão por maioria.", "meio ".repeat(1000));
        let r = recortar(&t, 300);
        assert!(r.starts_with("Ementa inicial."));
        assert!(r.ends_with("Decisão por maioria."));
        assert!(r.contains("trecho omitido"));
        assert!(r.chars().count() <= 360);
        assert_eq!(recortar("curto", 300), "curto");
    }

    #[test]
    fn recortar_nao_quebra_acento() {
        let t = "ção ".repeat(500);
        recortar(&t, 101);
    }

    #[test]
    fn agrupar_junta_repetidos_e_respeita_o_teto() {
        let a = "ICMS. GLOSA DE CRÉDITOS FISCAIS. TRANSFERÊNCIAS INTERESTADUAIS";
        let b = "Icms. Glosa de créditos fiscais. Transferências interestaduais.";
        let c = "ITCD. DOAÇÃO DE COTAS. BASE DE CÁLCULO.";
        let d = "IPVA. ISENÇÃO. TÁXI.";
        assert_eq!(agrupar(&[a, b, c, a], 0.7, 5), vec![vec![0, 1, 3], vec![2]]);
        assert_eq!(agrupar(&[a, c, d, b], 0.7, 2), vec![vec![0, 3], vec![1]]);
        assert!(agrupar(&[], 0.7, 5).is_empty());
    }
}
```

### 9.2 `auli-cli/src/rag.rs`

```rust
pub enum QueryType { ServicosFaqs, ColecaoUnica(Kind), Geral }

// from_code:  Some(5) => QueryType::Geral,
// label:      QueryType::Geral => "geral",

const GERAL_DISTANCIA_MAX: f32 = 0.45;           // só pareceres e acórdãos
const GERAL_ACORDAOS_BUSCA: usize = 20;
const GERAL_ACORDAOS_ASSUNTOS: usize = 5;
const GERAL_EMENTA_IGUAL: f32 = 0.7;             // Jaccard das palavras da ementa
const GERAL_TETO_PARECER: usize = 12_000;        // caracteres
const GERAL_TETO_ACORDAO: usize = 2_500;
const GERAL_REDACAO_MAX: Duration = Duration::from_secs(60);
```

O braço novo do `match query_type`:

```rust
QueryType::Geral => {
    // Interruptor da entidade (D-GER-9). Antes de buscar: sem prompt, não há o que redigir.
    if cfg.geral_prompt.is_none() {
        return Ok(RespostaChat::so_texto(
            "A consulta Geral ainda não está disponível para esta entidade.".to_string(),
        ));
    }
    let buscar = |kind: Kind, etiqueta: &'static str, n: usize| {
        retrieve(engine.clone(), cfg.collection(kind.as_str()), etiqueta,
                 embedding.clone(), n, 0, f32::INFINITY)
    };
    let (leg, con, aco, svc, faq) = tokio::try_join!(
        buscar(Kind::Legislacao, "leg", LEGISLACAO.n_results),
        buscar(Kind::Consultas, "con", CONSULTAS.n_results),
        buscar(Kind::Acordaos, "aco", GERAL_ACORDAOS_BUSCA),
        buscar(Kind::Servicos, "svc", SERVICES.n_results),
        buscar(Kind::Faqs, "faq", FAQS.n_results),
    )?;
    let g = montar_geral(cfg, engine.docs_root(), leg, con, aco, svc, faq);
    if g.fontes.is_empty() {
        return Ok(RespostaChat::so_texto(
            "Nenhuma fonte desta entidade está disponível para a consulta.".to_string(),
        ));
    }
    itens_aderencia.extend(g.aderencia);
    fontes = g.fontes;
    g.rag
}
```

O que `montar_geral` faz, na ordem da D-GER-7:

1. separa pareceres e acórdãos acima de 0,45; eles vão só para a ADERÊNCIA do log, com o rótulo `consulta fora do corte` ou `acórdão fora do corte`;
2. agrupa os acórdãos com `agrupar()` e fica com o primeiro de cada grupo;
3. monta cada bloco:
   - legislação, serviços e FAQs: `bloco_documento()`, como hoje;
   - parecer: `bloco(&p, &recortar(&corpo, GERAL_TETO_PARECER))`; se o corpo não puder ser lido, `conteudo_indisponivel(&p)`;
   - acórdão: `bloco(&p, &recortar(&p.resumo, GERAL_TETO_ACORDAO))`, sem ler o disco. Se houver repetidos, acrescenta a linha `Outros acórdãos com ementa semelhante (resultado não conferido): …`;
4. numera com `render(…, |i, d| envolver(&cfg.rotulo(kind), i, d))`;
5. gera uma `Fonte` por bloco, com o **mesmo rótulo**: `Legislação 1`, `Parecer 6`, `Acórdão TARF 1`. Generalizar o corpo de `fontes_servicos_faqs` para `fontes_de(rotulo, payloads)`.

**Atenção ao título de cada fonte.** "Parecer 6" é a posição na lista, e pode ser lido como o número do parecer. O que a lista precisa mostrar:

- parecer e acórdão: o número (já é o `titulo` do pack) **e a ementa** ("PARECER Nº 25091 — Remessa interna e interestadual…");
- legislação: a norma e o dispositivo (primeiro trecho da `trilha` e a `ementa`) **antes** da pergunta ("Decreto 37699-1997 — RICMS, Livro I · Art. 4º, § 2º · Na transferência entre filiais…").

Na escolha do prompt e do teto:

```rust
(None, QueryType::Geral) => compor_system_prompt(
    cfg.geral_prompt.as_deref().unwrap_or_default(), &rag_resposta),

let teto = match query_type {
    QueryType::Geral => Some(GERAL_REDACAO_MAX),
    _ => nota.is_some().then_some(RESPOSTA_MISTA_MAX),
};
```

`resposta_ou_aviso` hoje devolve um texto sobre a nota do usuário. Precisa receber o aviso como parâmetro. O da "Geral": *"A redação demorou mais que o esperado. As fontes encontradas estão na lista abaixo."*

### 9.3 Configuração

- `registry.toml`, entidade `rs`: `prompt_geral = "prompts/rs-geral.txt"`.
- `entities.rs`: campo `geral_prompt: Option<String>`, lido com `load_prompt_opcional`.
- `gen-frontend-entities.mjs`: novo campo `geral: boolean` em `Entity`, com `Boolean(e.prompt_geral)`. Regerar `entities.ts`; o `check-registry-sync.sh` confere.
- `api/dto.rs` e `handlers/question.rs`: conferir se há validação ou comentário que liste os tipos.

### 9.4 Tela (`auli-frontend/src/secoes/chat/`)

**`lib/tipoDeConsulta.ts`.** O `Object.keys` põe chaves numéricas em ordem crescente, então "5" ficaria por último. A ordem precisa ser explícita:

```ts
export type QuestionType = "1" | "2" | "3" | "4" | "5";
const ORDEM: QuestionType[] = ["5", "1", "2", "3", "4"];

export function tiposDisponiveis(entity: Entity): QuestionType[] {
  return ORDEM.filter((tipo) => {
    if (tipo === "5") return entity.geral;
    const colecao = COLECAO_DO_TIPO[tipo];
    return colecao === null || hasCollection(entity, colecao);
  });
}
export const isQuestionType = (v: string | null): v is QuestionType =>
  ORDEM.includes(v as QuestionType);
```

**`lib/textoDosTipos.ts`:**

```ts
"5": {
  rotulo: "Geral",
  descricao: "Todas as fontes numa resposta fundamentada",
  apresentacao:
    "procura na legislação, nos pareceres, nos acórdãos, nos serviços e nas FAQs, e responde em duas versões: simplificada e completa.",
  placeholder: "Pergunte sobre qualquer tema tributário…",
  exemplos: [
    "Incide ICMS na transferência de mercadoria entre filiais, e como fica o crédito?",
    "Qual a base de cálculo do ITCD na doação com reserva de usufruto?",
    "O que acontece com a empresa do Simples que passa do sublimite?",
  ],
},
```

**`lib/citacoes.ts`.** Hoje só reconhece Serviço e FAQ. Passa a usar os rótulos que vieram em `fontes`, então serve a qualquer tribunal ("Acórdão TAT" em SC). Também aceita `[Serviço 2, FAQ 4]`:

```ts
const chave = (s: string) =>
  s.normalize("NFD").replace(DIACRITICOS, "").toLowerCase().trim().replace(/\s+/g, "-");
export const ancora = (rotulo: string) => "fonte-" + chave(rotulo);

const ENTRE_COLCHETES = /\[([^\][()]{3,120})\](?!\()/g;
const indice = (rotulos: string[]) => new Map(rotulos.map((r) => [chave(r), r]));

/** Os rótulos de uma citação, na grafia da lista; `null` se algum não for fonte. */
function rotulosDe(miolo: string, porChave: Map<string, string>): string[] | null {
  const achados = miolo.split(/\s*[,;]\s*|\s+e\s+/).map((p) => porChave.get(chave(p)));
  return achados.every((r): r is string => !!r) ? achados : null;
}

export function marcarCitacoes(md: string, rotulos: string[]): string {
  const porChave = indice(rotulos);
  return md.replace(ENTRE_COLCHETES, (inteiro, miolo: string) => {
    const achados = rotulosDe(miolo, porChave);
    return achados ? achados.map((r) => `[${r}](#${ancora(r)})`).join(" ") : inteiro;
  });
}

export function rotulosCitados(md: string, rotulos: string[]): Set<string> {
  const porChave = indice(rotulos);
  const vistos = new Set<string>();
  for (const m of md.matchAll(ENTRE_COLCHETES))
    rotulosDe(m[1], porChave)?.forEach((r) => vistos.add(r));
  return vistos;
}

export function rotuloDoHref(href: string | undefined, rotulos: string[]): string | null {
  return rotulos.find((r) => `#${ancora(r)}` === href) ?? null;
}
```

Mudança de comportamento: um rótulo que não está na lista (`[Serviço 9]`) hoje vira selo; aqui fica como texto.

**`lib/secoes.ts`.** Só muda a expressão e a tabela de nomes; o resto da função fica igual:

```ts
const ROTULO =
  /^[ \t]*(#{1,6}[ \t]*)?(\*\*|__)?[ \t]*(resumo|detalhes|resposta simplificada|resposta completa)[ \t]*(:)?[ \t]*(\*\*|__)?[ \t]*(:)?[ \t]*(.*)$/i;
const SECAO: Record<string, Nome> = {
  resumo: "resumo",
  detalhes: "detalhes",
  "resposta simplificada": "resumo",
  "resposta completa": "detalhes",
};
// dentro do laço:  const nome = SECAO[palavra.toLowerCase()];
```

**`SystemMessage.tsx`**, quando `tipo === "5"`:

- título da caixa: "RESPOSTA SIMPLIFICADA";
- `Secao` "Resposta completa" fechada, com o botão;
- clicar num selo rola até a fonte, como hoje;
- dois botões de copiar; se a resposta não vier com as duas partes, um só, com o texto inteiro.

Ao copiar, os selos vão como texto: `[Legislação 1]`. Quem recebe não tem a lista. Por isso "Copiar completa" acrescenta no fim as fontes citadas, com título e link.

**Outros ajustes:** `Fontes.tsx` tem 64 px para o rótulo, pouco para "Acórdão TARF 3" (usar 112 px); o comentário do `Pensando.tsx` fala em quatro tipos; `useConversa.ts` continua mandando `codigo` só no tipo 1; `historico.ts` aceita o "5" pelo `isQuestionType`.

---

## 10. Fases, com portão humano em cada uma

**Fase 0 — Antes de começar.**
- Fazer a pergunta 1 na opção "Acórdãos" de hoje. Se falhar, aplicar `recortar(corpo, 30_000)` no tipo 3 num PR separado (10 × 30 mil caracteres ficam perto de 67 mil tokens).
- Conferir a cota de tokens por minuto da conta na Groq, com o `curl` que já está em `docs/auli_operations.md` (cabeçalhos `x-ratelimit-*-tokens`). No plano gratuito, usuários relatam limite de 8 mil por minuto para este modelo; a "Geral" não caberia.
- **Portão:** cota de pelo menos 50 mil tokens por minuto (duas perguntas) e o tipo 3 respondendo.

**Fase 1 — Servidor e prompt, sem tela.**
- §9.1 a §9.3, com o tipo 5 chamado por `curl` (`"type": 5`).
- Rodar as 6 perguntas do §3 e mais 10 suas, reais.
- **Portão:** você lê as 16 respostas ao lado do log e marca cada uma com os critérios do §11.

**Fase 2 — Tela.**
- §9.4. Liga a opção no RS.
- **Portão:** uma semana de uso seu. Depois, decidir se "Geral" vira o padrão.

**Fase 3 — Ajustes, só se a medição pedir.**
- Triagem nas cinco fontes, se documento sem relação aparecer em 2 ou mais das 16 respostas. Antes, ligar o modo JSON (pendência do §40 de `auli_pendencias.md`) e ensinar os rótulos novos ao `normalizar` de `triagem.rs`.
- Calibrar o corte de 0,45 com as distâncias do log.
- Levar a lista de fontes e os selos aos tipos 2, 3 e 4, que passam a caber sem código novo na tela.

---

## 11. Testes e critérios

**Automáticos**
- `from_code(Some(5))` é `Geral`; 1 a 4 e valor desconhecido não mudam; `label()` é `geral`.
- `recortar` guarda começo e fim e não quebra acento; `agrupar` junta repetidos e respeita o teto (testes no §9.1).
- Contexto: ordem das fontes, numeração por fonte e rótulos iguais aos de `fontes`, um a um.
- Coleção ausente: os outros blocos saem e nada falha. Entidade sem `prompt_geral`: aviso, sem chamar a LLM.
- Teto estourado: resposta com aviso **e** lista de fontes.
- Tela: "Geral" só aparece com `geral: true`; vem primeiro; "Resumo/Detalhes" continuam funcionando; `[CPF 1]` não vira selo.
- As guardas de `scripts/tools/` passam (termos proibidos e `check-registry-sync.sh`).

**De leitura, por resposta (portão da Fase 1)**

| Critério | Passa se |
|---|---|
| A simplificada responde sozinha | a orientação está certa sem abrir a completa |
| Toda afirmação tem citação, e a citação confere | abrir 3 ao acaso e achar a informação |
| Nenhum documento sem relação foi usado | zero |
| Acórdão tratado como caso concreto | traz resultado e não vira regra |
| Mudança de regra no tempo foi avisada | quando existir |
| Serviços diferentes não se misturaram | zero |
| Tempo | até 20 s |

**O que esperar das seis perguntas**

| Pergunta | A resposta deve |
|---|---|
| 1. Transferência | ser parecida com o §6 e citar o Parecer 25091 |
| 2. IPVA PcD | usar serviço, FAQ e legislação; **não citar parecer nem acórdão** |
| 3. ITCD usufruto | usar legislação e acórdãos de ITCD; mostrar a lei do Estado e a LC 227/2026, se a nota vier |
| 4. Sublimite | citar legislação e o Parecer 23223 |
| 5. Multa sem nota | dizer que a multa do art. 11, II, "a" e "d", não está nas fontes, **até o par ser escrito** |
| 6. Certidão | ficar no serviço e nas FAQs, sem parecer nem acórdão |

---

## 12. Fora da primeira versão

- **Pareceres relacionados por grafo:** somam até 5 documentos inteiros e já há 10.
- **Ferramenta MCP "geral":** quem usa o MCP já combina as cinco ferramentas, com um modelo próprio.
- **Busca híbrida:** estudo separado (`docs/Estudo-rag-dense.md`). Melhora todas as fontes e entra depois sem mudar este desenho.
- **Resposta aparecendo aos poucos (streaming):** reduziria a espera percebida; hoje o chat não tem.

---

## 13. Riscos e o que não verifiquei

- **Não chamei a LLM com este prompt.** A qualidade das respostas é a pergunta da Fase 1.
- **Tempo:** estimo de 8 a 15 s, a partir dos 3 a 4 s por chamada medidos em outubro com contexto menor. A Fase 1 mede.
- **Seis perguntas são poucas** para fixar 0,45. É ponto de partida.
- **Mais texto, mais chance de citação trocada.** O selo clicável e a leitura das 16 respostas são a defesa.
- **Falha do tipo 3:** deduzida do tamanho, não testada.
- **Plano da sua conta na Groq:** não sei qual é.
- **Outros estados:** não medi. Em SC, o `resumo` do acórdão é a ementa inteira, e pode não trazer o resultado no fim.
- **Uso institucional:** a resposta completa cita pareceres e acórdãos na mesma tela do serviço. Continua sendo apoio a quem atende, com revisão humana antes de qualquer envio.

---

## Fontes externas

- Janela de 131.072 tokens e saída máxima de 65.536: [Groq, GPT-OSS 120B](https://console.groq.com/docs/model/openai/gpt-oss-120b)
- Preço de US$ 0,15 e US$ 0,60 por milhão: [Future AGI, com dados do LiteLLM de 22/10/2026](https://futureagi.com/models/groq/openai-gpt-oss-120b/)
- Limite de 8 mil tokens por minuto no plano gratuito: [relato de usuário no fórum do Discourse](https://meta.discourse.org/t/ai-exceeds-llm-token-thresholds-randomly-and-unpredictably/402334/4?tl=en)
