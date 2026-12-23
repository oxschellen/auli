# Como consultar o acervo do Auli dentro do ChatGPT

Manual para quem nunca configurou um conector. Leva uns cinco minutos.

## O que você vai conseguir fazer

Depois de configurar, você pergunta em português normal no ChatGPT — *"o que a SEFAZ de Santa
Catarina já respondeu sobre crédito de ICMS na energia elétrica?"* — e ele consulta o acervo de
consultas formais das secretarias estaduais da fazenda, com o link oficial de cada documento.

Hoje o acervo tem **15.286 consultas formais** de oito estados:

| Estado | Secretaria | Consultas |
|---|---|---|
| São Paulo | SEFAZ-SP | 7.455 |
| Paraná | SEFA-PR | 2.072 |
| Santa Catarina | SEF-SC | 1.761 |
| Mato Grosso | SEFAZ-MT | 1.529 |
| Minas Gerais | SEF-MG | 1.194 |
| Rio de Janeiro | SEFAZ-RJ | 560 |
| Rio Grande do Sul | SEFAZ-RS | 387 |
| Pernambuco | SEFAZ-PE | 328 |

Além das consultas, há os **acórdãos** dos tribunais administrativos estaduais — o TARF
(Tribunal Administrativo de Recursos Fiscais) no RS, com 4.746, o TAT (Tribunal Administrativo
Tributário) em SC, com 3.599, o CCRF (Conselho de Contribuintes e Recursos Fiscais) no PR, com
2.594, o TIT (Tribunal de Impostos e Taxas) em SP, com 13.760, o CCMG (Conselho de Contribuintes
do Estado de Minas Gerais) em MG, com 6.879, e o TATE (Tribunal Administrativo Tributário do Estado
de Pernambuco) em PE, com 3.938, todos de 2020 em diante. Desde dezembro de 2025, há também os do
CCMT (Conselho de Contribuintes do Estado de Mato Grosso) em MT, com 126. Para consultá-los, peça em
português mesmo
(*"o que o TARF do RS já decidiu sobre..."*); por baixo, o ChatGPT usa `buscar_acordaos`. São
decisões de casos concretos, não interpretação normativa. Os do CCRF trazem o que o Diário Oficial
publica, a ementa e a decisão, sem o voto do relator. Os do TIT não têm número: cada um se identifica
pelo AIIM (o auto de infração), pelo tipo de recurso e pela data de publicação, e alguns trazem só a
ementa (o inteiro teor fica no PDF da consulta do TIT). O número dos do CCMG termina no colegiado que
julgou: 1ª, 2ª ou 3ª Câmara de Julgamento, ou CE, a Câmara Especial (ex.: Acórdão 25.293/26/1ª).
O número dos do TATE traz o colegiado que julgou: o Pleno ou uma das cinco Turmas Julgadoras (ex.:
Acórdão 3ª TJ nº 0119/2026). Alguns do TATE, quase todos de 2020 a 2022, trazem só a ementa e o
dispositivo, porque o inteiro teor é imagem escaneada. Os do CCMT trazem só a ementa, a única parte
que o Conselho publica, e se identificam pelo número do processo (ex.: Acórdão CCMT – Processo nº
51521148/2026). Neles, o resultado fala da cobrança: "Procedente" quer dizer que ela foi mantida.

> **Mudanças de nome.** Até 12/12/2026 as ferramentas das consultas se chamavam `buscar_pareceres`
> e `obter_parecer`; hoje são `buscar_consultas` e `obter_consulta`, e os acórdãos têm as suas,
> `buscar_acordaos` e `obter_acordao`. Os nomes antigos — as duas ferramentas e os valores
> `"pareceres"` e `"tarf"` do parâmetro `colecao` delas — seguem aceitos, com o mesmo resultado, até
> **31/03/2027**, e cada chamada com eles recebe um aviso da troca; depois dessa data, serão
> recusados. Se você os escreveu em instruções ou configuração, troque pelos novos.

Há também a **legislação**: o texto da lei em pares pergunta/resposta, cada resposta com o
dispositivo citado (*"Art. 18-A, § 2º"*) e o link para a norma na fonte oficial. São **509 pares**
de sete normas, hoje só do Rio Grande do Sul:

| Norma | O que cobre |
|---|---|
| Constituição Federal | A parte tributária — competência, princípios, imunidades, ICMS, ITCMD e IPVA |
| Lei 6.537/1973 | Processo tributário administrativo do RS: infração, multa, impugnação, recurso, dívida ativa |
| Lei Complementar 123/2006 | Simples Nacional e MEI |
| Lei 8.821/1989 e Decreto 33.156/1989 | ITCD — o imposto sobre herança e doação — e o regulamento dele |
| Lei 8.115/1985 e Decreto 32.144/1985 | IPVA e o regulamento dele |

A distinção entre as três frentes é o que decide qual delas responde à sua pergunta: a
**legislação** diz o que a norma determina; as **consultas** dizem como a Receita interpreta a
norma num caso concreto; os **serviços e perguntas frequentes** dizem como fazer a coisa no portal.

## Antes de começar

Você precisa de uma **conta paga do ChatGPT** (Plus, Pro, Business ou Enterprise). No plano
gratuito não é possível adicionar conectores.

Não precisa instalar nada, nem criar login, nem senha. O acervo é público.

## Passo a passo

**1.** Abra o ChatGPT no navegador do computador: <https://chatgpt.com>

O celular não serve para *configurar* — mas depois de configurado, funciona no celular também.

**2.** Clique na sua foto/inicial no canto superior direito e escolha **Configurações**.

**3.** No menu lateral, procure **Conectores** (em algumas versões aparece como *Aplicativos e
conectores*).

**4.** Procure a opção de **modo desenvolvedor** — costuma estar em *Avançado* ou como uma chave
no fim da página — e **ligue**. É o que libera adicionar um conector próprio.

**5.** Volte para Conectores e clique em **Criar** (ou *Adicionar conector personalizado*).

**6.** Preencha assim:

- **Nome:** `Auli`
- **Descrição:** `Consultas formais, acórdãos e legislação tributária das secretarias estaduais da fazenda`
- **URL do servidor MCP:**

  ```text
  https://api.auli.com.br/mcp
  ```

- **Autenticação:** escolha **Nenhuma** (ou *No authentication*). Não há usuário nem senha.

**7.** Salve. Se aparecer um aviso pedindo para você confirmar que confia no servidor, aceite — é
o padrão do ChatGPT para qualquer conector que não seja da própria OpenAI.

**8.** Abra uma conversa nova. Perto do campo de digitar, no botão de **+** ou de ferramentas,
ative o conector **Auli**.

Pronto.

## Teste se funcionou

Numa conversa nova, com o conector ligado, escreva:

> Quais estados têm consultas formais no Auli?

A resposta deve listar os oito estados com as quantidades da tabela acima. Se listou, está
funcionando.

## Como perguntar bem

São três frentes — a **legislação**, as **consultas formais** (pareceres e consultas tributárias) e os **serviços de
atendimento e perguntas frequentes** dos portais —, e a busca funciona melhor quando você diz **o
estado** e **o tema**.

Bons exemplos:

> Em Santa Catarina, o que já foi decidido sobre crédito de ICMS na energia elétrica usada na
> industrialização?

> Procure consultas de São Paulo sobre substituição tributária em autopeças.

> No Rio Grande do Sul, há parecer sobre isenção de ICMS no transporte de cargas? Me mostre o
> texto completo do mais relevante.

> Em Minas Gerais, como faço para emitir a segunda via da guia do IPVA?

> O que a lei do Rio Grande do Sul exige de uma locadora para ela pagar a alíquota menor de IPVA?

Duas dicas que mudam muito o resultado:

- **Diga o estado.** Sem isso o ChatGPT pode escolher um por conta ou perguntar qual.
- **Peça o texto integral** quando quiser ler o documento. A busca devolve só o resumo; o texto
  completo vem por outra ferramenta, e o ChatGPT só a usa se você pedir.

## O que ele não faz

**Consultas só dos oito estados da tabela.** Se você pedir uma consulta da Bahia, não há.

**Cada frente cobre estados diferentes.** Os serviços de atendimento existem em quase todas as
secretarias; as perguntas frequentes, na maioria delas; a legislação, hoje, só no Rio Grande do Sul. Pergunte
*"quais estados têm acervo no Auli, e o que cada um tem?"* — o ChatGPT consulta isso na hora, em vez
de você conferir numa lista que envelhece.

**Não é consultoria.** São documentos públicos, com o link oficial. Confira sempre no link antes
de usar em algo que importa — e lembre que consulta tem data: regra citada em 2014 pode ter mudado.

## Quando a resposta parecer estranha

**Vieram consultas de assunto totalmente diferente.** Isso normalmente significa que **não existe
consulta sobre o que você perguntou**. A busca é por proximidade de sentido e devolve sempre os
mais próximos que encontrar — mesmo quando nenhum é bom. Se os resultados fogem do tema,
desconfie que o acervo não cobre aquilo, em vez de insistir na mesma pergunta.

**O conector não aparece na conversa.** Ele precisa ser ativado em cada conversa nova, no botão de
ferramentas ao lado do campo de digitar.

**Deu erro de conexão.** O serviço pode estar fora do ar no momento. Espere e tente de novo; se
persistir, avise quem passou este manual.

**Não encontro "modo desenvolvedor".** Os nomes dos menus do ChatGPT mudam de tempo em tempo e
variam por plano. Procure por *Conectores*, *Conectores personalizados* ou *MCP* nas Configurações;
o que você precisa é do campo onde se cola a URL do servidor.

## Resumo para colar

- URL: `https://api.auli.com.br/mcp`
- Autenticação: nenhuma
- Onde: ChatGPT → Configurações → Conectores → modo desenvolvedor → Criar
