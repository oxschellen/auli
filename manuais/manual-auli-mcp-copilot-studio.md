# Auli no Microsoft 365 Copilot — manual para a TI

Este manual **não é para o usuário final**. É para quem tem acesso ao Copilot Studio e ao centro de
administração do Microsoft 365, porque no Microsoft 365 Copilot não existe — e provavelmente nunca
vai existir — uma tela onde o usuário cola a URL de um servidor MCP e sai usando.

No ChatGPT e no Claude, o próprio usuário configura o conector em cinco minutos. Aqui não: a
extensão do Copilot passa obrigatoriamente por um **agente publicado no tenant**, que alguém precisa
construir, submeter e ter aprovado. Os manuais dos outros dois assistentes estão em
[manual-auli-mcp-chatgpt.md](manual-auli-mcp-chatgpt.md) e
[manual-auli-mcp-claude.md](manual-auli-mcp-claude.md).

O resultado final, para o usuário, é um agente **Auli** que ele chama por `@` dentro do mesmo chat do
Copilot que já usa no Edge.

## Ficha técnica do servidor

| | |
|---|---|
| URL | `https://api.auli.com.br/mcp` |
| Transporte | **Streamable HTTP** — é o único que o Copilot Studio aceita (SSE saiu de cena em 2025) |
| Autenticação | **Nenhuma**. Não há chave, não há OAuth, não há usuário |
| Acervo | Consultas formais (pareceres e consultas tributárias) e acórdãos dos tribunais administrativos de vários estados; quais, e quantos de cada um, o `listar_entidades` dá na hora e o [README.md](README.md) lista |
| Legislação | Pares pergunta/resposta do texto da lei, em doze normas — hoje só do RS (tabela abaixo) |
| Origem dos dados | Documentos públicos das secretarias estaduais da fazenda, com link oficial em cada resultado |

Sete ferramentas são expostas (até 31/03/2027, também as obsoletas `buscar_pareceres` e
`obter_parecer`, os nomes antigos de `buscar_consultas` e `obter_consulta`, com o mesmo resultado e
um aviso da troca em cada chamada; os valores `"pareceres"` e `"tarf"` do parâmetro `colecao` delas
valem até a mesma data):

| Ferramenta | O que faz |
|---|---|
| `listar_entidades` | Lista as UFs com acervo e, para cada uma, o que tem indexado (consultas, acórdãos, legislação, serviços, FAQs) e os totais |
| `buscar_consultas` | Busca semântica nas consultas formais de uma UF (a interpretação da legislação pela Receita, em resposta à dúvida de um contribuinte). Devolve número, ementa, sinopse, link oficial e score — **não** devolve o corpo |
| `obter_consulta` | Devolve o corpo integral de uma consulta, dado a UF e o número exato devolvido por `buscar_consultas` |
| `buscar_acordaos` | Busca semântica nos acórdãos do tribunal administrativo do estado: decisões caso a caso, que não valem como norma geral. Mesmo retorno, sem o corpo |
| `obter_acordao` | Devolve o corpo integral de um acórdão, dado a UF e o número exato devolvido por `buscar_acordaos` |
| `consultar_servicos_faqs` | Serviços de atendimento e perguntas frequentes de uma UF, num único bloco de texto. Para dúvidas de "como fazer" (guias, cadastros, certidões, parcelamentos) |
| `buscar_legislacao` | O texto da LEI de uma UF em pares pergunta/resposta, com o dispositivo citado (ex.: "Art. 18-A, § 2º") e o link oficial. Para o que a norma DETERMINA — alíquota, prazo, isenção, obrigação, definição legal |

A legislação indexada, hoje toda do Rio Grande do Sul:

| Norma | O que cobre |
|---|---|
| Constituição Federal | A parte tributária — competência, princípios, imunidades, ICMS, ITCMD e IPVA |
| Lei 6.537/1973 | Processo tributário administrativo do RS: infração, multa, impugnação, recurso, dívida ativa |
| Lei 5.172/1966 (CTN) | Normas gerais: lançamento, responsabilidade, prescrição, decadência, multas, dívida ativa e processo administrativo, já com a LC 236/2026 |
| Lei Complementar 123/2006 | Simples Nacional e MEI, na redação de 1º/01/2027, já com a reforma tributária |
| Emenda Constitucional 132/2023 | Calendário da reforma tributária de 2026 a 2033: IBS, CBS, Imposto Seletivo e o fim do ICMS |
| Lei Complementar 87/1996 (Lei Kandir) | ICMS: incidência, contribuinte, substituição tributária, DIFAL, base de cálculo e crédito |
| Lei 8.820/1989 | ICMS do RS: alíquotas, benefícios, crédito, diferimento, substituição tributária e obrigações |
| Decreto 37.699/1997 (RICMS) | O regulamento do ICMS do RS, na redação de 1º/01/2027: isenções, base reduzida, crédito presumido, diferimento, substituição tributária, prazos, inscrição e nota fiscal |
| Lei 8.821/1989 e Decreto 33.156/1989 | ITCD — o imposto sobre herança e doação — e o regulamento dele |
| Lei 8.115/1985 e Decreto 32.144/1985 | IPVA e o regulamento dele |

**O que trafega para fora do tenant:** o texto da pergunta e a sigla da UF. Nada mais — não há
upload de documento, não há contexto do Microsoft 365, não há identificação do usuário.

**O que o servidor registra em log:** a pergunta, o horário e o que foi devolvido. **Não é
registrado nada que identifique quem perguntou** — sem nome, sem endereço IP, sem sessão, sem
usuário. Isso é regra do código, não configuração: o IP existe apenas em memória, para o limite de
requisições, e nunca chega ao disco.

O registro serve para auditar a qualidade das respostas e o mascaramento automático de dados
pessoais. Vale saber que **se o usuário digitar um dado pessoal na própria pergunta** (um CNPJ, por
exemplo), ele fica gravado — o registro guarda a pergunta original **e** a versão mascarada, lado a
lado, justamente para permitir conferir o que o mascaramento deixou passar. Os arquivos ficam com
permissão restrita ao usuário do serviço e nunca saem do servidor.

## Pré-requisitos

1. **Licença de criador do Copilot Studio** para quem vai montar o agente.
2. **Orquestração generativa ligada** no agente. Sem ela o MCP simplesmente não funciona — é
   requisito explícito da Microsoft, não recomendação.
3. **Política de DLP do Power Platform que permita o conector.** Este é o portão de verdade. O
   Copilot Studio conecta em servidores MCP **através de conectores do Power Platform**, então
   qualquer política de dados que classifique conectores também governa este acesso. Em tenant de
   órgão público, conectores para fora costumam estar no grupo bloqueado por padrão.

O item 3 é o que costuma travar tudo, e não se resolve no Copilot Studio: resolve-se no *Power
Platform admin center*, em Políticas de dados.

## Caminho A — assistente de MCP no Copilot Studio

O caminho normal, e o mais rápido.

**1.** Em <https://copilotstudio.microsoft.com>, abra o agente (ou crie um novo).

**2.** Vá em **Tools** → **Add a tool** → **New tool** → **Model Context Protocol**.

**3.** Preencha:

- **Server name:** `Auli`
- **Server URL:** `https://api.auli.com.br/mcp`
- **Server description:** este campo **não é decorativo** — é com ele que o orquestrador decide se
  chama o servidor. Sugestão:

  > Acervo de consultas formais (pareceres e consultas tributárias) das secretarias estaduais da fazenda do Brasil
  > (SP, PR, SC, MT, MG, RJ, RS e PE) e do texto da legislação tributária estadual em pares pergunta/resposta
  > (RS). Use para perguntas sobre o que a lei estadual determina e sobre o entendimento do fisco
  > estadual em ICMS, ITCMD, IPVA, Simples Nacional e processo tributário administrativo. Cada
  > resultado traz o link do documento oficial. A busca exige a UF.

**4.** Em autenticação, escolha **None** e clique em **Create**.

**5.** Em **Add tool**, escolha **Create a new connection** e depois **Add to agent**.

**6.** Confirme que a **orquestração generativa** está ligada nas configurações do agente.

**7.** Teste no painel lateral: *"Quais estados têm consultas formais no Auli?"* — a resposta
deve listar as sete UFs com as quantidades da ficha técnica acima.

### Publicar para a organização

**8.** **Publish** no agente (é preciso publicar ao menos uma vez antes de conectar canais).

**9.** Conecte os canais **Teams e Microsoft 365 Copilot**.

**10.** Escolha **Show to everyone in my org** e **Submit for admin approval**. O formulário que
aparece alimenta a entrada no catálogo da organização.

**11.** Um administrador aprova em **Integrated apps**, no centro de administração do Microsoft 365.
Aprovado, o agente aparece na coleção *Built by your org* do Agent Store, e o usuário passa a chamar
`@Auli` no chat do Copilot.

## Caminho B — registrar o servidor no tenant (BYO MCP, preview)

Se a TI preferir governar o servidor centralmente — com aprovação formal, bloqueio a qualquer
momento e telemetria no Defender — existe o **Bring Your Own MCP server** do Agent 365. Duas
ressalvas antes: está **em preview**, e **não é suportado em agentes declarativos** do Microsoft 365
Copilot (só Copilot Studio, VS Code, Claude Code e GitHub Copilot CLI). Ou seja: mesmo por este
caminho, quem entrega a experiência ao usuário final continua sendo um agente do Copilot Studio.

O registro é feito por um desenvolvedor, com a CLI do Agent 365:

```bash
a365 develop-mcp register-external-mcp-server \
  --server-name "Auli" \
  --server-url "https://api.auli.com.br/mcp" \
  --publisher "Auli" \
  --description "Consultas formais, acórdãos, legislação, serviços de atendimento e perguntas frequentes das secretarias estaduais da fazenda" \
  --auth-type "NoAuth" \
  --tools "listar_entidades,buscar_consultas,obter_consulta,buscar_acordaos,obter_acordao,consultar_servicos_faqs,buscar_legislacao"
```

Depois disso, um **AI admin** ou **Global admin** revisa em **Agents → Tools → Requests** no centro
de administração, aprova, e concede o consentimento do Entra. Só então o servidor aparece no
registro — e pode levar até 30 minutos para propagar em todos os ambientes do Copilot Studio.

Vale saber que a Microsoft **não suporta excluir** um servidor BYO depois de registrado; o que existe
é bloquear.

## Caminho C — conector personalizado, se a DLP exigir

Alguns tenants exigem que todo acesso externo passe por um conector personalizado revisado, em vez
do assistente. Nesse caso, importe este OpenAPI no Power Apps (**Custom connectors** → *New custom
connector* → *Import OpenAPI file*):

```yaml
swagger: '2.0'
info:
  title: Auli
  description: Consultas formais, acórdãos, legislação, serviços de atendimento e perguntas frequentes das secretarias estaduais da fazenda
  version: 1.0.0
host: api.auli.com.br
basePath: /
schemes:
  - https
paths:
  /mcp:
    post:
      summary: Auli MCP Server
      x-ms-agentic-protocol: mcp-streamable-1.0
      operationId: InvokeMCP
      responses:
        '200':
          description: Success
```

A linha que importa é `x-ms-agentic-protocol: mcp-streamable-1.0` — é ela que diz ao Power Platform
que o endpoint fala MCP por transporte streamable.

## Texto sugerido para o pedido à TI

> Solicito a liberação de um servidor MCP externo para uso no Microsoft 365 Copilot.
>
> **Endereço:** `https://api.auli.com.br/mcp` — **Autenticação:** nenhuma — **Transporte:**
> streamable HTTP.
>
> **O que é:** acervo de consulta às consultas formais (pareceres e consultas tributárias) publicadas pelas
> secretarias estaduais da fazenda, ao texto da legislação tributária do RS em
> pares pergunta/resposta e aos serviços de atendimento dos portais. Todo o conteúdo é público e
> cada resultado devolve o link do documento na fonte oficial.
>
> **Sentido do fluxo:** apenas leitura. O servidor não recebe documento, não acessa dados do
> Microsoft 365 e não identifica o usuário. O que sai do tenant é o texto da pergunta e a sigla da
> UF consultada.
>
> **Registro do lado do servidor:** a pergunta, o horário e o conteúdo devolvido, **sem qualquer
> identificação de quem perguntou** — sem nome, sem IP, sem sessão. O registro fica em arquivo de
> acesso restrito no servidor, não é compartilhado com terceiros e serve para auditar a qualidade
> das respostas e o mascaramento automático de dados pessoais. Dado pessoal que o próprio usuário
> escreva na pergunta é gravado, junto da versão mascarada correspondente.
>
> **O que peço:** (a) liberar o conector correspondente na política de dados do Power Platform e
> (b) aprovar, em Integrated apps, o agente que será submetido pelo Copilot Studio.

## Quando não funcionar

**O agente responde sem consultar nada.** Quase sempre é a orquestração generativa desligada, ou a
descrição do servidor genérica demais para o orquestrador escolhê-lo. Melhore a descrição antes de
mexer em qualquer outra coisa.

**Erro de conexão ou o conector nem aparece.** Suspeite da política de DLP antes de suspeitar do
servidor. Para separar as duas coisas, teste o mesmo endereço no ChatGPT ou no Claude, seguindo os
manuais ao lado: se lá funciona, o servidor está de pé e o problema é de política.

**Aprovado, mas não aparece no Copilot Studio.** Propagação leva até 30 minutos.

**Vieram consultas de assunto totalmente diferente.** Não é defeito de configuração: normalmente
significa que não existe consulta sobre aquilo. A busca é por proximidade de sentido e sempre devolve
os mais próximos que encontrar, mesmo quando nenhum é bom.

## Enquanto isso não anda

O usuário não precisa esperar a aprovação para usar o acervo. Duas coisas funcionam hoje, sem
depender de ninguém:

- **<https://auli.com.br>** — a consulta direto no navegador.
- **A aba Downloads** do portal — o `.zip` do estado, com um `.md` por documento, que qualquer IA
  que aceite anexo consegue ler.

## Resumo para colar

- URL: `https://api.auli.com.br/mcp` · Transporte: streamable HTTP · Autenticação: nenhuma
- Ferramentas: `listar_entidades`, `buscar_consultas`, `obter_consulta`, `buscar_acordaos`, `obter_acordao`, `consultar_servicos_faqs`, `buscar_legislacao`
- Onde: Copilot Studio → Tools → Add a tool → New tool → Model Context Protocol
- Obrigatório: orquestração generativa ligada + conector liberado na DLP do Power Platform
- Publicação: Publish → canais Teams e Microsoft 365 Copilot → Show to everyone in my org →
  Submit for admin approval → aprovação em Integrated apps
