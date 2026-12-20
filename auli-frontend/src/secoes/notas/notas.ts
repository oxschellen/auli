import type { Nota } from "../../api/usuario";
import { buildHaystack, haystackMatches } from "../../lib/textSearch";

/** Filtra por pergunta ou resposta (acentos + vários termos, E entre eles), como as outras listas.
 *  Sem termos, a lista inteira. No máximo 500 notas: dispensa índice pré-calculado. */
export function filtrarNotas(notas: Nota[], termos: string[]): Nota[] {
  if (termos.length === 0) return notas;
  return notas.filter((n) => haystackMatches(buildHaystack([n.pergunta, n.resposta]), termos));
}
