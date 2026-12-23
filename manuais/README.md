# Manuais — como consultar o acervo do Auli em cada assistente

Todos apontam para o mesmo servidor, sem autenticação:

```text
https://api.auli.com.br/mcp
```

O que muda de um assistente para outro é **quem configura**: em alguns o próprio usuário resolve em
minutos; em outros, só a área de TI consegue.

| Manual | Para quem | Quem configura |
|---|---|---|
| [ChatGPT](manual-auli-mcp-chatgpt.md) | Usuário final | O próprio usuário — precisa de conta paga e do modo desenvolvedor ligado |
| [Claude (web)](manual-auli-mcp-claude.md) | Usuário final | O próprio usuário — plano Pro ou Max; em conta Team/Enterprise, um Owner cadastra antes |
| [GitHub Copilot](manual-auli-mcp-copilot.md) | Quem usa VS Code | O próprio usuário — só funciona no chat em modo Agente |
| [Microsoft 365 Copilot](manual-auli-mcp-copilot-studio.md) | Usuário do Copilot no Edge | **A TI.** Não existe caminho para o usuário — é preciso construir um agente no Copilot Studio e ter aprovação de administrador |

## Os dois "Copilot"

É a confusão mais comum, e vale checar antes de escolher o manual:

- **GitHub Copilot** — vive no editor de código. Aceita servidor MCP direto, você mesmo configura.
- **Microsoft 365 Copilot** — abre no Edge, com o login do trabalho e o aviso de dados protegidos da
  empresa. Não tem tela para colar URL de servidor; depende da TI.

Mesmo nome, empresas relacionadas, produtos diferentes.

## O que o acervo é, em qualquer um deles

15.267 consultas formais — pareceres e consultas tributárias — de oito secretarias estaduais da
fazenda — SEFAZ-SP, SEFA-PR, SEF-SC, SEFAZ-MT, SEF-MG, SEFAZ-RJ, SEFAZ-RS e SEFAZ-PE. Documentos públicos, cada resultado com o link da fonte oficial, que
prevalece sobre a cópia.

Sete ferramentas: `listar_entidades` (o que cada UF tem), `buscar_consultas` (busca por assunto,
exige a UF), `obter_consulta` (texto integral, pelo número), `buscar_acordaos` e `obter_acordao` (as
mesmas duas para os acórdãos), `consultar_servicos_faqs` (serviços de
atendimento e perguntas frequentes de uma UF, para dúvidas de "como fazer") e `buscar_legislacao`
(o texto da LEI em pares pergunta/resposta, com o dispositivo citado e o link oficial).

A divisão entre as três de conteúdo é a que o assistente precisa entender para escolher: a
**legislação** diz o que a norma determina; as **consultas** dizem como a Receita interpreta a norma
num caso concreto; os **serviços/FAQs** dizem como fazer a coisa no portal.

As **consultas** são a interpretação da legislação pela Receita Estadual, em resposta à dúvida de um contribuinte; os **acórdãos** são as decisões dos tribunais administrativos — o TARF no RS, o TAT em SC, o CCRF no PR, o TIT em SP, o CCMG em MG, o TATE em PE e o CCMT em MT — em recursos de contribuintes, caso a caso, que não valem como norma geral. São 4.746 acórdãos do RS, 3.599 de SC, 2.594 do PR, 13.760 de SP, 6.879 de MG e 3.938 de PE, de 2020 em diante, e 126 de MT, de dezembro de 2025 em diante, só com a ementa.

Nomes antigos, aceitos até **31/03/2027** com um aviso da troca em cada chamada: as ferramentas `buscar_pareceres`/`obter_parecer` (hoje `buscar_consultas`/`obter_consulta`), e os valores `"pareceres"` e `"tarf"` do parâmetro `colecao` delas (hoje coleções `consultas` e `acordaos`). A data é a mesma do `PRAZO_APELIDOS` em `auli-server/crates/auli-contract/src/kind.rs` e em `auli-frontend/src/secoes/mcp/McpList.tsx`.

A legislação são **509 pares pergunta/resposta**, em sete normas, hoje todas do Rio Grande do Sul:

| Norma | O que cobre |
|---|---|
| Constituição Federal | A parte tributária — competência, princípios, imunidades, ICMS, ITCMD e IPVA |
| Lei 6.537/1973 | Processo tributário administrativo do RS: infração, multa, impugnação, recurso, dívida ativa |
| Lei Complementar 123/2006 | Simples Nacional e MEI |
| Lei 8.821/1989 e Decreto 33.156/1989 | ITCD — o imposto sobre herança e doação — e o regulamento dele |
| Lei 8.115/1985 e Decreto 32.144/1985 | IPVA e o regulamento dele |

Ela não tem total por norma aqui de propósito, pela mesma razão de `docs/REGISTRO-legislacao-perguntas.md`: manter sete contagens à mão em cinco arquivos é garantir que uma delas fique errada. O agregado se confere com `find data/rs/docs/legislacao -name '*.md' | wc -l`.

**Os totais acima são mantidos à mão nos quatro manuais.** Quando entrar um estado novo com acervo
de consultas, todos precisam ser atualizados juntos — e o mesmo vale para a tabela das normas, que
aparece nos quatro e ganha uma linha a cada lei integrada. O total do TARF ficou de fora enquanto a
coleta corria — publicar um número que muda toda semana seria pior do que omiti-lo. Com a coleta
encerrada, ele entra na mesma regra dos demais: número exato, mantido à mão.

## Quando nenhum caminho estiver disponível

Duas alternativas que não dependem de configuração nenhuma:

- **<https://auli.com.br>** — a consulta direto no navegador.
- **A aba Downloads** do portal — o `.zip` do estado, com um `.md` por documento, que qualquer IA
  que aceite anexo consegue ler.
