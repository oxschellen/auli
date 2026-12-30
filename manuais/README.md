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

Esta seção é o único lugar com os números do acervo; os manuais não os repetem, e o `listar_entidades` dá os
de cada momento. Documentos públicos, cada resultado com o link da fonte oficial, que prevalece sobre a cópia.

**17.164 consultas formais** — pareceres e consultas tributárias — de dezessete secretarias estaduais da fazenda:

| Estado | Secretaria | Consultas |
|---|---|---|
| São Paulo | SEFAZ-SP | 7.455 |
| Paraná | SEFA-PR | 2.072 |
| Santa Catarina | SEF-SC | 1.761 |
| Mato Grosso | SEFAZ-MT | 1.529 |
| Minas Gerais | SEF-MG | 1.194 |
| Goiás | SEFAZ-GO | 693 |
| Rio de Janeiro | SEFAZ-RJ | 560 |
| Rio Grande do Sul | SEFAZ-RS | 387 |
| Espírito Santo | SEFAZ-ES | 376 |
| Pernambuco | SEFAZ-PE | 328 |
| Distrito Federal | SEFAZ-DF | 297 |
| Alagoas | SEFAZ-AL | 165 |
| Sergipe | SEFAZ-SE | 128 |
| Piauí | SEFAZ-PI | 82 |
| Maranhão | SEFAZ-MA | 65 |
| Roraima | SEFAZ-RR | 53 |
| Rondônia | SEFIN-RO | 19 |

Sete ferramentas: `listar_entidades` (o que cada UF tem), `buscar_consultas` (busca por assunto,
exige a UF), `obter_consulta` (texto integral, pelo número), `buscar_acordaos` e `obter_acordao` (as
mesmas duas para os acórdãos), `consultar_servicos_faqs` (serviços de
atendimento e perguntas frequentes de uma UF, para dúvidas de "como fazer") e `buscar_legislacao`
(o texto da LEI em pares pergunta/resposta, com o dispositivo citado e o link oficial).

A divisão entre as três de conteúdo é a que o assistente precisa entender para escolher: a
**legislação** diz o que a norma determina; as **consultas** dizem como a Receita interpreta a norma
num caso concreto; os **serviços/FAQs** dizem como fazer a coisa no portal.

As **consultas** são a interpretação da legislação pela Receita Estadual, em resposta à dúvida de um
contribuinte; os **acórdãos** são as decisões dos tribunais administrativos em recursos de contribuintes, caso a
caso, que não valem como norma geral:

| Tribunal | Estado | Acórdãos | Desde |
|---|---|---|---|
| TIT — Tribunal de Impostos e Taxas | SP | 13.760 | 2020 |
| CAT — Conselho Administrativo Tributário do Estado de Goiás | GO | 9.858 | 2020 |
| CCMG — Conselho de Contribuintes do Estado de Minas Gerais | MG | 6.879 | 2020 |
| CONTRIB — Conselho de Contribuintes do Estado de Sergipe | SE | 6.655 | 2020 |
| CONSEF — Conselho de Fazenda Estadual da Bahia | BA | 5.357 | 2020 |
| TARF — Tribunal Administrativo de Recursos Fiscais | RS | 4.746 | 2020 |
| CERF — Conselho Estadual de Recursos Fiscais | ES | 4.519 | 2020 |
| CRF — Conselho de Recursos Fiscais da Paraíba | PB | 4.423 | 2020 |
| TATE — Tribunal Administrativo de Tributos Estaduais de Rondônia | RO | 4.121 | 2020 |
| TARF — Tribunal Administrativo de Recursos Fiscais do Distrito Federal | DF | 4.039 | 2020 |
| TATE — Tribunal Administrativo Tributário do Estado de Pernambuco | PE | 3.938 | 2020 |
| TAT — Tribunal Administrativo Tributário | SC | 3.599 | 2020 |
| TAT — Tribunal Administrativo Tributário do Estado de Mato Grosso do Sul | MS | 2.826 | 2020 |
| CCRF — Conselho de Contribuintes e Recursos Fiscais | PR | 2.594 | 2020 |
| TARF — Tribunal Administrativo de Recursos Fiscais do Maranhão | MA | 2.590 | 2020 |
| TARF — Tribunal Administrativo de Recursos Fiscais do Estado do Piauí | PI | 2.148 | 2020 |
| CRF — Conselho de Recursos Fiscais do Estado de Roraima | RR | 1.155 | 2020, só as resoluções com texto |
| CRF — Conselho de Recursos Fiscais do Amazonas | AM | 882 | 2020 |
| CERF — Conselho Estadual de Recursos Fiscais do Amapá | AP | 204 | 2020 |
| CCMT — Conselho de Contribuintes do Estado de Mato Grosso | MT | 126 | dezembro de 2025, só a ementa |

Os do CCRF trazem o que o Diário Oficial publica, a ementa e a decisão, sem o voto do relator.
Os do TIT não têm número: cada um se identifica
pelo AIIM (o auto de infração), pelo tipo de recurso e pela data de publicação, e alguns trazem só a
ementa (o inteiro teor fica no PDF da consulta do TIT). O número dos do CCMG termina no colegiado que
julgou: 1ª, 2ª ou 3ª Câmara de Julgamento, ou CE, a Câmara Especial (ex.: Acórdão 25.293/26/1ª).
O número dos do TATE traz o colegiado que julgou: o Pleno ou uma das cinco Turmas Julgadoras (ex.:
Acórdão 3ª TJ nº 0119/2026). Alguns do TATE, quase todos de 2020 a 2022, trazem só a ementa e o
dispositivo, porque o inteiro teor é imagem escaneada. Os do CCMT trazem só a ementa, a única parte
que o Conselho publica, e se identificam pelo número do processo (ex.: Acórdão CCMT – Processo nº
51521148/2026). Neles, o resultado fala da cobrança: "Procedente" quer dizer que ela foi mantida.
Os do CERF trazem a ementa e a decisão. O número traz o colegiado: a 1ª ou a 2ª Câmara, que numeram a
partir do 1 a cada ano, ou o Pleno, que numera à parte os recursos de revista e os voluntários (ex.:
Acórdão CERF Pleno (Revista) nº 003/2026). Vêm junto as 5 súmulas do Conselho, de 2005 a 2017.
Os do TAT de Mato Grosso do Sul e os do TARF do Distrito Federal também trazem a ementa e a decisão, sem o voto (ex.:
Acórdão TAT/MS nº 606/2026, Acórdão TARF/DF Pleno nº 280/2026), e vêm com as súmulas vigentes de cada um: 17 e 9. Os
do CONSEF são os das duas Câmaras de Julgamento Fiscal, com o inteiro teor; o número traz a câmara e o ano: em "Acórdão
CJF nº 0120-11/23", 11 é a 1ª Câmara (12 é a 2ª) e 23 é 2023. Nos do CERF, do TAT/MS, do DF e do CONSEF, o nome das
partes não aparece.

Nos nove tribunais que entraram em 26 e 27/12/2026 (GO, SE, PB, RO, MA, PI, RR, AM e AP), o nome das partes também não
aparece. Os de GO, MA e AP trazem a ementa e a decisão, sem o voto; os de SE, PB, PI, RR e AM, o voto também, salvo os
que a fonte só tem em imagem; os de RO, quando a fonte o publica. Em Roraima a decisão se chama resolução (ex.:
Resolução CRF/RR nº 153/2025). Em Rondônia e no Amazonas o número traz o colegiado, porque cada câmara numera a partir
do 1 (ex.: Acórdão TATE/RO 1ª Câmara nº 103/2024). Em Sergipe ele é corrido: em "Acórdão CONTRIB/SE nº 202530041",
2025 é o ano. Vêm junto as 14 súmulas vigentes de Goiás, as 4 da Paraíba e as 7 súmulas e os 10 enunciados de
Rondônia.

Nomes antigos, aceitos até **31/03/2027** com um aviso da troca em cada chamada: as ferramentas `buscar_pareceres`/`obter_parecer` (hoje `buscar_consultas`/`obter_consulta`), e os valores `"pareceres"` e `"tarf"` do parâmetro `colecao` delas (hoje coleções `consultas` e `acordaos`). A data é a mesma do `PRAZO_APELIDOS` em `auli-server/crates/auli-contract/src/kind.rs` e em `auli-frontend/src/secoes/mcp/McpList.tsx`.

A legislação são **1.606 pares pergunta/resposta**, em doze normas, hoje todas do Rio Grande do Sul:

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

Ela não tem total por norma aqui de propósito, pela mesma razão de `docs/REGISTRO-legislacao-perguntas.md`: manter doze contagens à mão em cinco arquivos é garantir que uma delas fique errada. O agregado se confere com `find data/rs/docs/legislacao -name '*.md' | wc -l`.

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
