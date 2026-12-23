# Como consultar o acervo do Auli no Claude (web)

Manual para quem nunca configurou um conector. Leva uns três minutos — menos que no ChatGPT,
porque aqui não é preciso ligar modo desenvolvedor nenhum.

## O que você vai conseguir fazer

Depois de configurar, você pergunta em português normal — *"o que a SEFAZ de Santa Catarina já
respondeu sobre crédito de ICMS na energia elétrica?"* — e o Claude consulta o acervo de consultas
formais das secretarias estaduais da fazenda, com o link oficial de cada documento.

Hoje o acervo tem **15.267 consultas formais** de oito estados:

| Estado | Secretaria | Consultas |
|---|---|---|
| São Paulo | SEFAZ-SP | 7.455 |
| Paraná | SEFA-PR | 2.072 |
| Santa Catarina | SEF-SC | 1.761 |
| Mato Grosso | SEFAZ-MT | 1.529 |
| Minas Gerais | SEF-MG | 1.194 |
| Rio de Janeiro | SEFAZ-RJ | 541 |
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
(*"o que o TARF do RS já decidiu sobre..."*); por baixo, o Claude usa `buscar_acordaos`. São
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

Você precisa de um plano **Pro** ou **Max**. No plano gratuito não é possível adicionar conectores
personalizados.

**Se sua conta for Team ou Enterprise**, você não faz isso sozinho: um *Owner* da organização
precisa cadastrar o conector primeiro, em Configurações da Organização → Conectores → Adicionar →
Personalizado → Web. Depois disso cada pessoa conecta a sua conta.

Não precisa instalar nada, nem criar login, nem senha. O acervo é público.

## Passo a passo

**1.** Abra <https://claude.ai> no navegador do computador.

**2.** Vá em **Customize** (ou *Personalizar*, se a interface estiver em português) e escolha
**Connectors** / **Conectores**.

**3.** Clique no botão **+** e escolha **Add custom connector** / *Adicionar conector personalizado*.

**4.** Cole a URL do servidor:

```text
https://api.auli.com.br/mcp
```

**5.** **Não preencha as configurações avançadas.** Existe ali um campo de *OAuth Client ID* e
*Client Secret* — o Auli não usa autenticação, então deixe em branco.

**6.** Salve. O Claude vai mostrar um aviso de que conectores personalizados não são verificados
pela Anthropic. Isso é o padrão para qualquer servidor que não venha do diretório oficial dele.

**7.** Abra uma conversa nova. No canto inferior esquerdo, clique no **+**, escolha **Connectors**
e **ligue a chave do Auli**.

**8.** No seletor de modelo, escolha **Claude Fable 5**.

Pronto. Vale saber que o modelo e o conector são independentes: o conector funciona em qualquer
modelo, e trocar de modelo não desliga o conector.

## Teste se funcionou

Numa conversa nova, com o conector ligado, escreva:

> Quais estados têm consultas formais no Auli?

A resposta deve listar os oito estados com as quantidades da tabela acima. Se listou, está
funcionando.

## As sete ferramentas, e como pedi-las

Você não chama ferramenta nenhuma: pergunta em português e o Claude escolhe qual usar. Mas ajuda
saber o que existe por baixo — são sete, e a frase certa leva à ferramenta certa. Diga sempre **o
estado**: seis das sete ferramentas exigem a UF, e sem ela o Claude tem de escolher uma por conta
ou perguntar qual.

[//]: # (manter em sincronia com auli-frontend/src/pages/mcplist/McpList.tsx — FERRAMENTAS)

| Ferramenta | O que faz | Diga, por exemplo |
|---|---|---|
| `listar_entidades` | Quais estados têm acervo e o que cada um tem, com os totais. Sem parâmetros. | *"Quais estados têm acervo no Auli, e o que cada um tem?"* |
| `buscar_consultas` | Busca por sentido nas **consultas formais** de uma UF — a resposta da Receita à dúvida de um contribuinte sobre a legislação. Devolve número, assunto, sinopse e link — **sem o corpo**. Aceita `top_k` (1 a 20, padrão 5). | *"Em Santa Catarina, o que já foi respondido sobre crédito de ICMS na energia elétrica?"* Quer mais? *"Traga os 15 mais próximos."* |
| `obter_consulta` | O texto integral de **uma** consulta, pelo número exato que o `buscar_consultas` devolveu. O Claude só a usa se você pedir o texto completo. | *"Me mostre o texto completo do mais relevante."* — ou *"Abra a íntegra do segundo da lista."* |
| `buscar_acordaos` | Busca por sentido nos **acórdãos** do tribunal administrativo (TARF no RS, TAT em SC, CCRF no PR, TIT em SP, CCMG em MG, TATE em PE, CCMT em MT): decisões caso a caso, que não valem como norma geral. Aceita `top_k`. | *"O que o TAT de Santa Catarina já decidiu sobre crédito presumido?"* |
| `obter_acordao` | O texto integral de **um** acórdão, pelo número exato que o `buscar_acordaos` devolveu. | *"Abra a íntegra do primeiro acórdão."* |
| `consultar_servicos_faqs` | Para dúvidas de **como fazer**: até 5 serviços e 10 FAQs da UF mais próximos da pergunta, num bloco só. | *"No Rio Grande do Sul, como faço para emitir a segunda via da guia do IPVA?"* |
| `buscar_legislacao` | Para o que a **lei** diz: pares pergunta/resposta com o dispositivo citado e o link oficial. Disponível só onde `listar_entidades` o reporta. | *"O que a lei do RS exige de uma locadora para pagar a alíquota menor de IPVA?"* |

O encadeamento típico é `listar_entidades` → `buscar_consultas` → `obter_consulta` (ou
`buscar_acordaos` → `obter_acordao`, nos acórdãos): o Claude descobre o que existe, busca, e só então
abre a íntegra do que você escolheu.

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

- **Diga o estado.** É um parâmetro obrigatório da busca; sem ele o Claude tem de escolher um por
  conta ou perguntar qual.
- **Peça o texto integral** quando quiser ler o documento. A busca devolve só o resumo; o texto
  completo vem por outra ferramenta, e o Claude só a usa se você pedir.

## O que ele não faz

**Consultas só dos oito estados da tabela.** Se você pedir uma consulta da Bahia, não há.

**Cada frente cobre estados diferentes.** Os serviços de atendimento existem em quase todas as
secretarias; as perguntas frequentes, na maioria delas; a legislação, hoje, só no Rio Grande do Sul. Pergunte
*"quais estados têm acervo no Auli, e o que cada um tem?"* — o Claude consulta isso na hora, em vez
de você conferir numa lista que envelhece.

**Não é consultoria.** São documentos públicos, com o link oficial. Confira sempre no link antes
de usar em algo que importa — e lembre que consulta tem data: regra citada em 2014 pode ter mudado.

## Quando a resposta parecer estranha

**Vieram consultas de assunto totalmente diferente.** Isso normalmente significa que **não existe
consulta sobre o que você perguntou**. A busca é por proximidade de sentido e devolve sempre os mais
próximos que encontrar — mesmo quando nenhum é bom. Se os resultados fogem do tema, desconfie que o
acervo não cobre aquilo, em vez de insistir na mesma pergunta.

**O conector não aparece na conversa.** Ele precisa ser ligado em cada conversa nova, no **+** ao
lado do campo de digitar.

**Deu erro de conexão.** O Claude acessa o servidor **pela nuvem da Anthropic**, não pelo seu
computador — então não adianta estar na mesma rede. Se o serviço estiver fora do ar, espere e
tente de novo; se persistir, avise quem passou este manual.

**Não encontro o menu Conectores.** Os nomes mudam de tempo em tempo e variam por plano e idioma.
Procure por *Connectors*, *Conectores* ou *MCP* nas configurações; o que você precisa é do campo
onde se cola a URL do servidor. Em conta Team ou Enterprise, o menu só aparece para o Owner.

## Resumo para colar

- URL: `https://api.auli.com.br/mcp`
- Autenticação: nenhuma (deixe as configurações avançadas em branco)
- Onde: claude.ai → Customize → Connectors → + → Add custom connector
- Ligar: **+** na conversa → Connectors → chave do Auli
