# ESTUDO — Pareceres tributários da Bahia (coleção `consultas` da entidade `ba`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar.
**Órgão:** a GECOT (Gerência de Consulta e Orientação Tributária, da Diretoria de Tributação da SEFAZ-BA) responde às
consultas dos contribuintes com um parecer numerado por ano ("Parecer nº 03303/2017"). Faz na BA o papel da COPAT em SC,
da Consultoria Tributária em SP e da GEOT em GO.
**Hoje a `ba` tem** `servicos` e `faqs`; os acórdãos do CONSEF têm estudo e coletor próprios
([ESTUDO-BA-Acordaos.md](ESTUDO-BA-Acordaos.md)).

**Como foi feito:** 172 requisições ao `portal.sefaz.ba.gov.br` em 24 e 25/12/2026, com um nome de cliente genérico
(`estudo-probe/1.0`), uma por vez e com 1 s ou mais entre elas: o menu, **as 62 páginas de assunto, todas**, e 5 PDFs de
2013 a 2017. Várias foram em pedaços (§3). As contagens são de todas as páginas, não de uma amostra. O
`mbusca.sefaz.ba.gov.br`, onde roda a coleta do CONSEF, não foi tocado. Nada foi gravado em `data/`.

> **TL;DR: a Bahia tem uma coleção oficial de pareceres, bem organizada, mas parada. São ~530 pareceres, 84% de 2013; o
> mais novo é de fevereiro de 2017. De 2020 em diante não há nenhum.**
>
> - **A triagem tinha aberto 3 dos 62 assuntos.** Agora foram os 62: a coleção acaba em 2017, e não em 2013.
> - **A GECOT segue respondendo** (há um parecer de 2021 no site de uma associação), mas a resposta vai para o domicílio
>   eletrônico do contribuinte, e a SEFAZ-BA não a publica.
> - **Recomendação:** não implementar. Uma interpretação de 2013 sobre um regulamento que mudou desde então responde
>   errado com cara de oficial.

## 1. Decisões (propostas)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-BACON-1** | **A `ba` fica sem a coleção `consultas`.** Nenhum dos ~530 pareceres publicados é de 2020 em diante, o corte dos outros estados. O mais novo é o 03303/2017, de 07/02/2017. | medição, precedente |
| **D-BACON-2** | **Não baixar o corte de ano para a BA.** Os pareceres interpretam o RICMS/BA e decretos de 2013 a 2017, e a página não diz quais ainda valem. O chat não teria como avisar. A alternativa é gravá-los com um aviso de época no título e no prompt; custa ~2.300 requisições em pedaços, ~50 min (estimativa). | precedente, **a decidir** |
| **D-BACON-3** | **Os pareceres que terceiros republicam não entram:** o Auli só coleta da fonte oficial. | precedente |
| **D-BACON-4** | **Reconferir uma vez por ano** o menu e a página dos últimos pareceres (2 requisições). Se a data das páginas mudar, ler os assuntos de novo. | a decidir |

## 2. Fontes avaliadas

| Fonte | O que tem | Resultado |
| --- | --- | --- |
| **"Pareceres Tributários"** (`portal.sefaz.ba.gov.br/contribuinte/tributacao/pareceres.htm`) | 62 assuntos, com número, ano, ementa e PDF de cada parecer | oficial, parada em 2017 |
| Menu da legislação no site atual (`www.sefaz.ba.gov.br/legislacao/`) | perguntas e respostas, textos legais, consulta formal, regime especial, novidades | não leva aos pareceres |
| Página do serviço (`servicos.ba.gov.br/detalhe/servico/1662`) | como consultar | a resposta vai para o DT-e, com login |
| Sites de terceiros (triagem) | pareceres da GECOT até 2017, e um de 2021 (nº 4878/2021) | não oficial: fora |

## 3. Acesso

- Sem login, sem captcha, certificado aceito sem ajuste. As páginas são HTML antigo, em Latin-1.
- **O servidor quebra a conexão TLS nas respostas maiores:** 21 pedidos de página inteira falharam. Em pedaços de 12 a 14
  mil bytes (`Range`) vieram todos: 24 dos 62 assuntos e os 5 PDFs. Um coletor teria de fazer o mesmo.
- **A data das páginas:** as 4 que conferi, entre elas o menu e a dos últimos pareceres, trazem `Last-Modified` de
  27/08/2023, todas no mesmo quarto de hora: parece a data de uma cópia do site, e não de uma atualização.

## 4. O acervo

| Ano do parecer | Pareceres |
| --- | --- |
| 2013 | 446 |
| 2014 | 34 |
| 2015 | 45 |
| 2016 | 4 |
| 2017 | 1 |
| 2018 em diante | 0 |

- O ano é o do rótulo do link ("PARECER 03303/2017"), lido em 530 rótulos, com 527 números diferentes. São 533 arquivos
  ligados nas páginas; um deles é de 2010.
- **46 assuntos têm pareceres e 16 estão vazios** (IPVA, biodiesel, taxas e outros). Os maiores: substituição tributária
  (108), crédito fiscal (31), documentos fiscais (30) e alíquotas (26).
- Os 6 de 2016 e 2017 estão na pasta de 2015: a pasta não serve para achar o ano.

## 5. O documento

- **O PDF** tem texto digital e 2 ou 3 páginas (5 de 5): o cabeçalho da gerência, "PARECER Nº 03303/2017 DATA:
  07/02/2017", a ementa, o relato, as perguntas e a resposta.
- **A ementa** está também na página do assunto, com 305 caracteres na mediana.
- **O consulente** aparece como "A Consulente", com a atividade e sem o nome, nos 5. Um
  deles cita pelo nome uma empresa terceira, a distribuidora de água.

## 6. Encaixe no Auli

Nada muda se a D-BACON-1 for aprovada. Se o mantenedor preferir gravar o acervo antigo, a coleção `consultas` serve como
está: o título `Parecer GECOT nº 3303/2017` é lido pelo índice da aba como (2017, 3303), testado com uma cópia do
`chave_cronologica`.

## 7. Plano

1. Nenhum PR agora.
2. **Em dezembro de 2027:** abrir o menu e a página dos últimos pareceres e comparar com esta contagem.
3. **Outro caminho, só do mantenedor:** pedir à SEFAZ-BA, pela Lei de Acesso à Informação, os pareceres de 2020 em diante
   sem o nome do consulente. É um pedido em nome de uma pessoa, e a sessão do Claude não o faz.

## 8. Riscos e pendências

- **O `mbusca.sefaz.ba.gov.br` não foi olhado:** é o host da coleta do CONSEF. O estudo dos acórdãos já leu a listagem
  dele, e ela é só do CONSEF. Se houver pareceres em outra pasta, este estudo não os viu.
- **A página "Consulta Formal"** do site atual não abriu na triagem (3 tentativas); pode ter um link que não conheço.
- O Diário Oficial da Bahia não foi pesquisado.

## 9. Achados laterais (fora do escopo)

- **As "Perguntas e Respostas" da BA** já estão nas FAQs da `ba`.
- **"Novidades Tributárias"**, no menu da legislação, não foi avaliada.
