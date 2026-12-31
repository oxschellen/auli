import type { Collection, Entity } from "../../../contexto/entities";
import { hasCollection } from "../../../contexto/entities";

/**
 * O tipo de consulta enviado com a pergunta do chat: "1" = Serviços+FAQs (padrão), "2" = Consultas Formais,
 * "3" = Acórdãos (TARF no RS, TAT em SC), "4" = Legislação, "5" = Geral (todas as fontes numa
 * resposta só).
 *
 * Os valores são **contrato com o backend** (`QueryType::from_code` no `rag.rs`) e não podem ser
 * reordenados: "2" é a coleção das consultas (que se chamava `pareceres` até 12/12/2026) desde a
 * primeira versão da tab do auditor.
 */
export type QuestionType = "1" | "2" | "3" | "4" | "5";

export const DEFAULT_TYPE: QuestionType = "1";

/**
 * A coleção que cada tipo consulta — `null` para o tipo padrão, que é serviços+FAQs e existe em toda
 * entidade (a parte ausente simplesmente sai vazia do contexto, tolerância antiga do chat).
 *
 * É esta tabela que liga o seletor ao `registry.toml`: entidade sem a coleção não vê a opção. Sem
 * isso, escolher "Acórdãos" em SP mandaria uma pergunta que só pode voltar como "não está
 * disponível para esta entidade" — um caminho que a interface não deveria oferecer.
 */
const COLECAO_DO_TIPO: Record<Exclude<QuestionType, "5">, Collection | null> = {
  "1": null,
  "2": "consultas",
  "3": "acordaos",
  "4": "legislacao",
};

/** A ordem do menu (D-GER-13). Escrita à mão porque o `Object.keys` devolve as chaves numéricas em
 *  ordem crescente, e a Geral, que é o "5", vem primeiro. */
const ORDEM: QuestionType[] = ["5", "1", "2", "3", "4"];

/** Os tipos que fazem sentido para esta entidade, na ordem de exibição. A Geral não é de UMA coleção:
 *  quem a liga é o `prompt_geral` do registry (D-GER-9). */
export function tiposDisponiveis(entity: Entity): QuestionType[] {
  return ORDEM.filter((tipo) => {
    if (tipo === "5") return entity.geral;
    const colecao = COLECAO_DO_TIPO[tipo];
    return colecao === null || hasCollection(entity, colecao);
  });
}

export function isQuestionType(value: string | null): value is QuestionType {
  return ORDEM.includes(value as QuestionType);
}
