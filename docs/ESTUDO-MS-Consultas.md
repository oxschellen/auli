# ESTUDO — Consultas tributárias de Mato Grosso do Sul (coleção `consultas` da entidade `ms`)

**Data:** 2026-12-25. **Estado:** decisões do §1 **propostas em 25/12/2026, ainda não aprovadas**; o mantenedor pediu
para seguir sem perguntas, e a implementação as adota até ele revisar.
**Órgão:** a UCJUL (Unidade de Consultas e Julgamento, da Superintendência de Administração Tributária da SEFAZ-MS)
responde às consultas dos contribuintes e julga os autos de infração em 1ª instância. Na parte das consultas, faz no MS o
papel da COPAT em SC, da Consultoria Tributária em SP e da GEOT em GO.
**Hoje a `ms` tem** `servicos` e `faqs`; os acórdãos do TAT/MS têm estudo e coletor próprios
([ESTUDO-MS-Acordaos.md](ESTUDO-MS-Acordaos.md)).

**Como foi feito:** a triagem de 24/12/2026 abriu o banco da legislação (`aacpdappls.net.ms.gov.br`), a página da
legislação e a busca do site da SEFAZ-MS, e fez buscas na web. Em 25/12 foram 25 requisições ao Diário Oficial
(`www.diariooficial.ms.gov.br`): a página inicial, o `robots.txt`, **15 buscas no texto do Diário de 01/01/2020 a
25/12/2026** e as páginas de três edições. Mais 33 ao servidor de arquivos dele, só para ler o JavaScript e achar o
endereço da busca. Nome de cliente genérico (`estudo-probe/1.0`), uma por vez, 1 s ou mais entre elas. Nada foi gravado
em `data/`.

> **TL;DR: o MS responde às consultas, mas não publica as respostas em nenhum dos lugares procurados. Não há o que
> coletar.**
>
> - **O banco da legislação não tem um tipo para as respostas.** A visão "Consulta Formal" traz 7 páginas de 2012 sobre
>   como consultar.
> - **O Diário Oficial também não as traz:** 15 buscas de 2020 a 2026 acham a UCJUL em regimentos, designações de
>   servidores e intimações, e nenhuma resposta.
> - **O contribuinte lê a resposta no ICMS Transparente**, com login.
> - **Recomendação:** não implementar, e repetir as buscas uma vez por ano (~5 minutos).

## 1. Decisões (propostas)

| ID | Decisão | Base |
| --- | --- | --- |
| **D-MSCON-1** | **A `ms` fica sem a coleção `consultas`.** Nenhuma resposta publicada foi achada no banco da legislação, no site da SEFAZ-MS nem no Diário Oficial de 2020 a 2026. | medição |
| **D-MSCON-2** | **As 7 páginas da "Consulta Formal" não entram como consultas.** São de 2012 e explicam quem pode consultar, os efeitos e o prazo. Se servirem, é como FAQ, em outro estudo. | medição |
| **D-MSCON-3** | **A visão "Comunicados" do banco da legislação, que pede senha, não é aberta.** O Auli não usa login. | precedente |
| **D-MSCON-4** | **Reconferir uma vez por ano**, em dezembro, com as 4 buscas do §7. Se aparecer uma resposta com número e ementa, o estudo é reaberto. | a decidir |

## 2. Fontes avaliadas

| Fonte | O que tem | Resultado |
| --- | --- | --- |
| Banco da legislação (`…/serc/legato.nsf`, Lotus Domino) | anexos, atos do CONFAZ, atos declaratórios, código tributário, comunicados (com senha), decretos, instruções normativas, leis, portarias, regulamentos, resoluções e outros atos | nenhum tipo para as respostas |
| Visão "Consulta Formal" do mesmo banco | 7 páginas de 2012: quem pode consultar, efeitos, prazo | só o procedimento |
| Visão "Outros Atos" (parte lida: 2023 a 2025) | atos declaratórios do CIDEC e termos do MEI | nenhuma resposta |
| Busca do site da SEFAZ-MS ("solução de consulta", "consulta tributária") | a página do serviço e ferramentas de consulta de outra natureza | nenhuma resposta |
| **Diário Oficial do Estado** | o texto de todas as edições desde 2007, com busca | nenhuma resposta (§4) |
| ICMS Transparente | a resposta de cada contribuinte, segundo a descrição do serviço | exige login: fora |

## 3. Acesso

- **O Diário Oficial é aberto:** sem login e sem captcha. A busca da página inicial é um `GET` em
  `/api/diarios/busca-diarios` com o texto, as datas e o tipo (1 = busca exata), e devolve a edição, a página e o trecho.
  A página avulsa vem em PDF por `/api/diarios/baixar-pagina`.
- O `robots.txt` do Diário não existe (404).
- **A busca funciona:** "EXIGÊNCIA FISCAL PROCEDENTE", que é como fecham as ementas do TAT/MS, acha 987 páginas no mesmo
  período. Se as respostas às consultas saíssem no Diário, ela as acharia.

## 4. O que o Diário mostra

Busca exata, de 01/01/2020 a 25/12/2026; o total é de páginas do Diário.

| Texto buscado | Páginas | O que são |
| --- | --- | --- |
| UCJUL | 11 | regimentos, normas de procedimento e duas designações de substituto por férias |
| Unidade de Consultas e Julgamentos | 18 | designações e lotação de servidores, o regimento e uma intimação de auto de infração |
| consulta tributária | 5 | regimentos |
| consultas tributárias | 7 | regimentos |
| resposta à consulta | 10 | regimentos; o resto é de outros órgãos |
| solução de consulta | 5 | soluções da Receita Federal citadas em pareceres e balanços |
| processo de consulta | 9 | quase todas de consulta pública ou popular |
| consulente | 28 | pareceres da Procuradoria-Geral sobre pessoal, normas de outros órgãos |
| consulta formal | 3 | outros órgãos |
| interpretação da legislação tributária | 2 | atribuições de cargo |
| consulta fiscal; orientação tributária | 1 cada | citações |
| parecer tributário; ementa da consulta | 0 | — |

- Li os trechos de cada resultado (nas buscas maiores, os 12 primeiros diferentes) e três páginas inteiras.
- **O regimento da SEFAZ-MS de 01/11/2024** (art. 23) dá à UCJUL a tarefa de "responder às consultas formuladas a
  respeito da correta aplicação da legislação tributária". O artigo não fala em publicar a resposta. O da CIDEC prevê
  pareceres que fundamentam respostas sobre benefícios fiscais, também sem falar em publicação.

## 5. O documento

Não há documento para descrever: nenhuma resposta da UCJUL foi vista.

## 6. Encaixe no Auli

Nada muda no registry, na aba nem no MCP. Quem pergunta pela interpretação da lei no MS tem os acórdãos do TAT/MS, que
trazem a tese de cada julgamento, e as FAQs.

## 7. Plano

1. Nenhum PR agora.
2. **Em dezembro de 2027:** repetir no Diário as buscas "UCJUL", "consulta tributária", "resposta à consulta" e "solução
   de consulta", e olhar se o menu do banco da legislação ganhou um tipo novo.
3. **Outro caminho, só do mantenedor:** pedir à SEFAZ-MS, pela Lei de Acesso à Informação, as ementas das respostas de
   2020 em diante, sem o nome do consulente. É um pedido em nome de uma pessoa, e a sessão do Claude não o faz.

## 8. Riscos e pendências

- **"Não achei" não é "não existe".** Fica sem ver a visão "Comunicados", com senha, e uma página que o site não ligue a
  nenhum menu.
- A busca do Diário é por palavra exata: uma resposta publicada sem nenhuma dessas expressões passaria.

## 9. Achados laterais (fora do escopo)

- **A busca do Diário serve de conferência para o TAT/MS:** a API é aberta e dá a edição e a página de cada acórdão.
- **Decisões da UCJUL em 1ª instância** aparecem no Diário só como intimação, com o nome da parte: fora, como nos outros
  estados.
