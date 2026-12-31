import { useMemo } from "react";
import type { QuestionType } from "./tipoDeConsulta";
import type { Entity } from "../../../contexto/entities";
import { useEntidadeOuNull } from "../../../contexto/EntityContext";

/**
 * O texto de cada tipo de consulta, num lugar só (D-UI-9): rótulo do seletor, descrição do menu,
 * apresentação do estado inicial, texto de exemplo do campo e as perguntas de exemplo.
 *
 * **Texto editorial**: as perguntas de exemplo são sugestões genéricas, não frases do portal —
 * revisar antes de cada mudança, porque é a primeira coisa que quem chega lê.
 */
export interface TextoDoTipo {
  rotulo: string;
  descricao: string;
  apresentacao: string;
  placeholder: string;
  exemplos: string[];
}

type Tribunal = Entity["tribunal"];

/** O tribunal do tipo "3" quando não há entidade: o TARF do RS, o primeiro com acórdãos. */
const TARF: Tribunal = { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" };

/** O tipo "3" é o único que muda de entidade para entidade: os acórdãos são do tribunal dela
 *  (TARF no RS, TAT em SC — D-TAT-4, docs/ESTUDO-SC-TAT.md). O rótulo é só "Acórdãos", como no
 *  menu; o tribunal é nomeado na descrição, na apresentação, no placeholder e nos exemplos. */
function textoDoTribunal({ sigla, nome }: Tribunal): TextoDoTipo {
  return {
    rotulo: "Acórdãos",
    descricao: `Decisões do ${nome}`,
    apresentacao: `procura nos acórdãos do ${nome}.`,
    placeholder: `Pergunte como o ${sigla} tem decidido…`,
    exemplos: [
      `Como o ${sigla} decide sobre multa por falta de emissão de nota fiscal?`,
      "Há acórdãos sobre glosa de crédito presumido?",
      `O que o ${sigla} entende sobre decadência no lançamento por homologação?`,
    ],
  };
}

export const TIPOS: Record<QuestionType, TextoDoTipo> = {
  "1": {
    rotulo: "Serviços + FAQs",
    descricao: "Qual serviço do portal se aplica ao caso",
    apresentacao:
      "procura nos serviços e nas perguntas frequentes do portal e indica qual se aplica ao caso — cada afirmação vem com a fonte.",
    placeholder: "Pergunte sobre serviços e FAQs do portal…",
    exemplos: [
      "Empresa nova: como apurar e recolher o ICMS?",
      "Como solicitar isenção de IPVA para pessoa com deficiência?",
      "Como emitir a certidão de situação fiscal?",
    ],
  },
  "2": {
    rotulo: "Consultas Formais",
    descricao: "Respostas oficiais a consultas tributárias",
    apresentacao:
      "procura nas consultas formais — as respostas oficiais a dúvidas sobre a legislação tributária.",
    placeholder: "Pergunte sobre o entendimento das consultas formais…",
    exemplos: [
      "Incide ICMS na transferência de mercadoria entre estabelecimentos do mesmo titular?",
      "Como fica o crédito de ICMS na aquisição de energia elétrica?",
      "Qual o tratamento do diferencial de alíquota na compra para uso e consumo?",
    ],
  },
  "3": textoDoTribunal(TARF),
  "4": {
    rotulo: "Legislação",
    descricao: "Leis e regulamentos, em perguntas e respostas",
    apresentacao: "procura nas leis e regulamentos, organizados em perguntas e respostas.",
    placeholder: "Pergunte sobre leis e regulamentos…",
    exemplos: [
      "Quais as hipóteses de isenção do ITCD?",
      "O que a Lei Complementar 123 define como microempresa?",
      "Quais penalidades se aplicam à falta de recolhimento do ICMS?",
    ],
  },
  // As cinco fontes são nomeadas aqui: entidade sem uma delas pede texto próprio (há teste).
  "5": {
    rotulo: "Geral",
    descricao: "Todas as fontes numa resposta fundamentada",
    apresentacao:
      "procura na legislação, nas consultas formais, nos acórdãos, nos serviços e nas FAQs, e responde em duas versões: simplificada e completa.",
    placeholder: "Pergunte a todas as fontes de uma vez…",
    exemplos: [
      "Incide ICMS na transferência de mercadoria entre filiais, e como fica o crédito?",
      "Qual a base de cálculo do ITCD na doação com reserva de usufruto?",
      "O que acontece com a empresa do Simples que passa do sublimite?",
    ],
  },
};

/** Os textos com o tribunal de uma entidade no tipo "3". */
export function tiposDo(tribunal: Tribunal): Record<QuestionType, TextoDoTipo> {
  return { ...TIPOS, "3": textoDoTribunal(tribunal) };
}

/** Os textos da aba em que o componente está; fora de uma aba, os do TARF ([`TIPOS`]). */
export function useTipos(): Record<QuestionType, TextoDoTipo> {
  const tribunal = useEntidadeOuNull()?.tribunal;
  return useMemo(() => (tribunal ? tiposDo(tribunal) : TIPOS), [tribunal]);
}
