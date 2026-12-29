# REGISTRO — Lei 8.820/1989 (ICMS-RS) — entrega única

**Data:** 29/12/2026. **Pares:** 1–204 (numeração própria da lei). **Escopo:** lei inteira, arts. 1º a 62 e Apêndices I a VI, em seis blocos.

## Fonte

- Texto consolidado da SEFAZ-RS (`inpKey=109360`), recebido por upload do mantenedor (rota RITCD: a SEFAZ bloqueia leitura automática). Documento gerado em **10/04/2026**, atualizado até a **Lei nº 16.496** (DOE de 09/04/2026, 3ª ed.).
- Por ser a própria página da SEFAZ, atende à D-LEG-17: pares e ref saem da mesma fonte.
- Link dos pares: `http://www.legislacao.sefaz.rs.gov.br/Site/Document.aspx?inpKey=109360`, no mesmo formato dos pares do IPVA e do ITCD. A página não tem âncora por artigo.
- **O texto tem oito meses.** Busca feita em 29/12/2026 não achou lei posterior que altere a 8.820, mas não é exaustiva. Conferir a linha "Atualizado até a Lei" na página antes de integrar.

## Corte

Nenhum, como no ITCD e no IPVA. Censo no texto e nos apêndices: zero menções a IBS, CBS, Imposto Seletivo, EC 132 ou LC 214. As alterações de 2024 a 2026 (Leis 16.109, 16.357 e 16.496) não são da reforma e entram. O par 001 avisa que o calendário da reforma está em normas federais.

## Convenções

- Pasta (D-LEG-4a): **`Lei 8820-1989 — ICMS-RS`** — nome proposto.
- Trilha de 3 níveis: lei | Título e Capítulo | artigo com o tema. O Título aparece porque os capítulos recomeçam em cada um.
- **Regra do espelho:** onde a lei repete a Lei Kandir, há **um par resumido por tema**, com remissão à LC 87. Onde ela acrescenta, os pares são completos. Motivo: em 29/12, a pergunta "Qual o fato gerador do ICMS e quando ele ocorre?" já trazia dez resultados da Kandir.
- **Apêndices** entram pelo artigo que os usa: `Art. 10, § 10, e Apêndice I`, `Art. 31 e Apêndice II, Seção I (…)`. Sem isso, a ementa não teria chave de ordenação (§3.2, regra 6).
- Os nove pares do Apêndice II, Seção I, empatam com `Art. 31, caput` na chave. Na aba, a ordem entre eles é a do nome do arquivo.
- Nomes de arquivo provisórios (`NNN-slug`). Os canônicos, calculados pelo `nome_faq_de` real, estão em `mapa-nomes.csv`.

## Verificações feitas

- 204/204 lidos pelo `parse_doc` real (`auli-contract`, commit `91cfd22`) e idênticos no round-trip com `render_doc`.
- 204 nomes canônicos sem colisão; 1º segmento da trilha igual ao nome da pasta.
- Ordem pela `chave_dispositivo` real igual à da entrega; a sentinela abre o grupo; nenhuma ementa sem chave.
- Todos os dispositivos citados nas ementas e nos corpos existem no texto e não estão revogados.
- Percentuais conferidos contra o artigo da ementa. Os do par 123 são exemplos rotulados, com alíquotas do art. 12.
- Leis citadas como origem de redação conferidas contra as anotações do próprio artigo.
- Tabela das cooperativas (par 057): 19 faixas iguais à fonte, por comparação de código.
- Cobertura do Apêndice II, Seção I: os 108 itens aparecem em algum par.
- Ref: sequência de caracteres idêntica à do upload, descontados espaços e marcação.
- **Na integração (29/12/2026):** a página da SEFAZ, lida no mesmo dia, ainda dizia "Atualizado até a Lei 16.496", e o ref é idêntico a ela. 204 vetorizados, 638 reaproveitados, 842 pares em 9 normas, sem avisos.
- **Busca com o BGE-M3:** as 14 perguntas da §5.1 do Estudo trazem o par certo, 13 em 1º e uma em 3º. Nas cinco da §5.2, a composição saiu como esperado: em "Qual o fato gerador do ICMS e quando ele ocorre?", o par 021 é o 2º. Nenhuma medida da §5.4 foi necessária.

## Notas além do texto legal — conferidas em 29/12/2026

| Par | Nota | Onde foi conferida |
|---|---|---|
| 001 | LC 87, art. 31-A; ADCT, art. 129 | pares e registros da Kandir |
| 024 | Convênio ICMS 109/2024 | par da Kandir no ar (art. 12, § 4º) |
| 036 | ADI 4.845 (tese) | ibet.com.br |
| 039 | Súmula 430 STJ | scon.stj.jus.br |
| 042 | Tema 1413 STF, sem mérito localizado | jota.info, lhlaw.com.br e jusbrasil.com.br (set/2026) |
| 047 | Súmula 431 STJ | par da Kandir no ar |
| 064 a 066 | LC 194/2022 e LC 192/2022 | pares da Kandir no ar (art. 32-A) |
| 083 | Uso e consumo a partir de 1º/01/2033 | par da Kandir no ar (art. 33) |
| 091 e 193 | RICMS/RS, Livro I, arts. 32 e 9º | fazenda.rs.gov.br (serviço 2179) e legisweb.com.br |
| 095 | Súmula 509 STJ | par da Kandir no ar |
| 122 | Tema 456 STF (RE 598.677, do RS) | conjur.com.br e migalhas.com.br |
| 165 | Nome "ROT ST" no RICMS/RS | estado.rs.gov.br (Decreto 54.938) |

## Armadilhas

- **Energia, combustíveis e comunicação (062 e 064 a 066):** a lei gaúcha ainda traz 25%, mas a LC 194/2022 proíbe alíquota acima da geral. Os pares dão a letra da lei e o aviso. A alíquota praticada está no RICMS. **Na integração, os pares 064 a 066 foram reordenados, com os mesmos fatos: o que vale hoje vem primeiro.** Na ordem original, o chat respondia 25% para a gasolina e 12% para o diesel, que têm alíquota fixa por unidade desde a LC 192/2022.
- **Adicional do AMPARA sobre TV por assinatura (081):** o par da Kandir (art. 32-A) registra decisão do STF de março de 2026 sobre adicional de fundo de pobreza em telecomunicações, com efeitos a partir de 2027. O par 081 só remete a ele. **Reconferir em janeiro** se atinge a TV por assinatura no RS.
- **Art. 4º, XIV e XV:** ordem trocada em relação ao art. 12 da Kandir. Quem cita o inciso de uma lei pela outra erra.
- **Antecipação na entrada (123):** a exceção é por diferença de alíquota **igual ou inferior a 6%**. O RICMS pode ter outras exceções.
- **Listas do Apêndice II, Seções II e III (148 e 149):** autorizam a ST, não dizem o que está em ST hoje.
- **Alíquotas do art. 12:** o § 13 permite redução por decreto até 12%. A do RICMS pode ser menor que a da lei.
- **Art. 12, II, "g" e "h":** prazo vencido no texto (2005 e 2006), mas prorrogável por decreto (§§ 9º e 12). Não conferi se houve prorrogação.
- **Códigos antigos:** itens 14 e 18 a 21 do art. 12, II, "d", a Seção III do Apêndice II e o Apêndice III usam a NBM/SH de dez dígitos.
- **Remissões da lei a dispositivos revogados:** art. 42, § 1º (ao art. 39); art. 25, § 2º, "b" (ao inciso II); art. 44, §§ 1º e 2º (ao art. 15, §§ 12 e 13); art. 21, § 9º (ao art. 23, § 7º, "a", 3, e § 8º).
- **Erros da fonte mantidos no ref:** "no último do dia" (art. 3º-A, § 5º), aspas soltas no art. 4º, § 7º, II, e item CXXXIX do Apêndice III numerado como CXXIX.

## Sem par próprio, de propósito

- **Exauridos:** art. 10, §§ 14, 18, 19 e 25; art. 12, II, "b", "f", "g" e "h", e §§ 2º, 6º, 8º a 12 e 19; art. 23, II, "b" e "c"; art. 44, I, e §§ 1º a 3º (ECF); art. 55, IV e § 2º (estádios, citados no 193).
- **Só na Kandir, por remissão:** art. 5º, §§ 2º e 6º; art. 10, VI a VIII.
- **Muito específicos:** art. 21, § 9º (montadora da Lei 11.085/1998); art. 23, § 10 (usina geradora).
- **Sem conteúdo para consulta:** arts. 11 (remissão), 54 (competências), 61 e 62 (vigência e revogação; a data está no 002); art. 24-A, § 4º; art. 42, § 1º.
- **Revogados:** arts. 39, 50 a 52, 57, 59 e 60, e os dispositivos marcados como revogados no ref.

## Pares para reconferir

- **042** (Tema 1413) e **081** (AMPARA em telecomunicações), quando houver decisão.
- **064 a 066**, se a lei gaúcha for adaptada à LC 194/2022.
- **115 e 072**, que dependem de regulamento ou são novos em 2026.

## Mapa dos pares

**Bloco 1 — incidência e sujeito passivo (1–43):** 1–2 art. 1º | 3–8 art. 2º | 9 art. 3º | 10–20 art. 3º-A | 21–24 art. 4º | 25–28 art. 5º | 29–30 art. 6º | 31–35 art. 7º | 36–42 art. 8º | 43 art. 9º

**Bloco 2 — base de cálculo e alíquota (44–82):** 44–59 art. 10 e Apêndices I, III e VI | 60–78 art. 12 e Apêndice V | 79–80 art. 13 | 81–82 art. 13-A

**Bloco 3 — crédito (83–101):** 83–89 arts. 14 e 15 | 90–94 art. 15 (presumidos) | 95 art. 15-A | 96–97 art. 16 | 98 art. 16-A | 99–100 art. 17 | 101 art. 18

**Bloco 4 — apuração, pagamento e benefícios (102–131):** 102–107 arts. 19 a 21 | 108–118 arts. 22 e 23 | 119–123 art. 24 | 124 art. 24-A | 125 art. 25 | 126 art. 26 | 127 art. 27 | 128–129 art. 28 | 130–131 art. 28-A

**Bloco 5 — substituição tributária (132–168):** 132 arts. 29 e 30 | 133–146 arts. 31 e 32 e Apêndice II, Seção I | 147–158 art. 33 e Apêndice II, Seções II e III | 159–161 art. 34 | 162 art. 35 | 163 art. 36 | 164–165 art. 36-A | 166–168 art. 37

**Bloco 6 — obrigações e disposições finais (169–204):** 169–171 arts. 38 e 38-A | 172 art. 40 | 173–175 art. 41 | 176 art. 41-A | 177–179 art. 41-B | 180–181 art. 41-C | 182–183 arts. 42 e 43 | 184 art. 44 | 185–186 arts. 45 e 46 | 187–189 arts. 47 e 47-A | 190 art. 48 | 191 art. 49 | 192 art. 53 | 193–201 art. 55 | 202–203 arts. 56 e 58 | 204 arts. 60-A e 60-B
