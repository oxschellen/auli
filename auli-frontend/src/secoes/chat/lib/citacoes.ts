import { DIACRITICOS } from "../../../lib/textSearch";

/**
 * Citações por afirmação (`[Serviço 2]`, `[Parecer 6]`, `[Acórdão TARF 1]` — D-SF-7, D-GER-10) viram
 * selos clicáveis (D-UI-7).
 *
 * O texto do modelo é markdown; a citação crua é um "link de referência" sem definição, que o
 * react-markdown desenha como texto com colchetes. Aqui ela vira um link de verdade para uma âncora
 * `#fonte-servico-2`, e o `SystemMessage` troca esse link pelo selo.
 *
 * O que é citação quem diz é a LISTA DE FONTES da própria resposta (D-GER-14), e não uma lista de
 * palavras daqui: o rótulo muda com a entidade ("Acórdão TARF" no RS, "Acórdão TAT" em SC), e
 * colchete que não é fonte (`[CPF 1]`, `[nota]`) fica como está.
 */
const ENTRE_COLCHETES = /\[([^\][()]{3,120})\](?!\()/g;

/** A forma de comparar rótulos, que é também a da âncora: sem acento, sem caixa e com hífen no lugar
 *  de qualquer espaço. O modelo escreve "Servico 2", e às vezes um espaço estreito (U+202F) ou um
 *  caractere invisível (U+200B) — os mesmos do `protegerMarcas`. */
const chave = (rotulo: string) =>
  rotulo
    .normalize("NFD")
    .replace(DIACRITICOS, "")
    .replace(/\u200b/g, "")
    .toLowerCase()
    .trim()
    .replace(/\s+/g, "-");

const porChave = (rotulos: string[]) => new Map(rotulos.map((r) => [chave(r), r]));

/** Os rótulos de um colchete, na grafia da lista: um só, ou vários (`[Serviço 2, FAQ 4]`). `null` se
 *  algum deles não é fonte desta resposta. */
function rotulosDe(miolo: string, fontes: Map<string, string>): string[] | null {
  const achados = miolo.split(/\s*[,;]\s*|\s+e\s+/).map((parte) => fontes.get(chave(parte)));
  return achados.every((r) => r !== undefined) ? achados : null;
}

/** "Serviço 2" → "fonte-servico-2" (sem acento nem espaço: vale como id de elemento e como URL). */
export function ancora(rotulo: string): string {
  return "fonte-" + chave(rotulo);
}

/** O inverso de `ancora`, a partir do href do link: "#fonte-servico-2" → "Serviço 2". */
export function rotuloDoHref(href: string | undefined, rotulos: string[]): string | null {
  return rotulos.find((r) => `#${ancora(r)}` === href) ?? null;
}

/** Troca cada citação por um link para a âncora da fonte. Citação já seguida de `(` é link do
 *  próprio modelo e fica como está. */
export function marcarCitacoes(md: string, rotulos: string[]): string {
  const fontes = porChave(rotulos);
  return md.replace(ENTRE_COLCHETES, (inteiro, miolo: string) => {
    const achados = rotulosDe(miolo, fontes);
    return achados ? achados.map((r) => `[${r}](#${ancora(r)})`).join(" ") : inteiro;
  });
}

/** Os rótulos citados no texto, na grafia da lista. */
export function rotulosCitados(md: string, rotulos: string[]): Set<string> {
  const fontes = porChave(rotulos);
  const vistos = new Set<string>();
  for (const m of md.matchAll(ENTRE_COLCHETES))
    rotulosDe(m[1], fontes)?.forEach((r) => vistos.add(r));
  return vistos;
}
