import type { Fonte } from "../../../api/chat";
import { rotulosCitados } from "./citacoes";

/**
 * A lista de fontes em grupos (D-UI-8), na ordem do contexto dentro de cada um:
 *
 * - **citadas**: as que o texto cita — o que sustenta a resposta;
 * - **consideradas**: chegaram à redação mas não foram citadas — inclui as `condicional`, que são
 *   justamente a alternativa que o texto às vezes omite (REGISTRO-triagem §7);
 * - **acordaos**: os da Geral. O modelo não os lê (D-GER-3), então não são "considerados": a busca os
 *   achou, e a resposta manda procurá-los aqui (D-GER-22);
 * - **descartadas**: a triagem tirou da redação (e o texto não cita).
 */
export interface FontesAgrupadas {
  citadas: Fonte[];
  consideradas: Fonte[];
  acordaos: Fonte[];
  descartadas: Fonte[];
}

export function agruparFontes(fontes: Fonte[], citados: Set<string>): FontesAgrupadas {
  const g: FontesAgrupadas = { citadas: [], consideradas: [], acordaos: [], descartadas: [] };
  for (const f of fontes) {
    if (citados.has(f.rotulo)) g.citadas.push(f);
    else if (f.triagem === "descarta") g.descartadas.push(f);
    else if (f.rotulo.startsWith("Acórdão ")) g.acordaos.push(f);
    else g.consideradas.push(f);
  }
  return g;
}

/**
 * O texto a copiar, com as fontes que ELE cita no fim (D-GER-16). Fora do Auli, `[Legislação 1]` é a
 * posição numa lista que quem recebe não tem.
 */
export function comFontesCitadas(texto: string, fontes: Fonte[]): string {
  const citados = rotulosCitados(
    texto,
    fontes.map((f) => f.rotulo),
  );
  const linhas = fontes
    .filter((f) => citados.has(f.rotulo))
    .map((f) => `- ${f.rotulo}: ${f.titulo}${f.link && ` — ${f.link}`}`);
  return linhas.length > 0 ? `${texto}\n\nFontes citadas:\n${linhas.join("\n")}` : texto;
}
