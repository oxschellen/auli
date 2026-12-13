import { parseQuery, buildHaystack, haystackMatches, normalizeText } from "../../lib/textSearch";
import { findHighlightRanges } from "../../lib/highlight";

/** A Serviços tab: the label shown on the button and the JSON file it loads. */
export interface TipoServico {
  tipo: string;
  filename: string;
}

/** A single service entry as stored in the per-tipo servicos JSON files. */
export interface Servico {
  id: string | number;
  classe: string;
  titulo: string;
  link: string;
  /** O corpo limpo do snapshot (D-S5), em texto puro. Opcional: JSON de deploy antigo não o traz. */
  descricao?: string;
}

/**
 * Há o que mostrar no acordeão do serviço? Descrição vazia, ou que só repete o título, não conta, e
 * o serviço fica sendo o link de antes (D-SVC-4 do docs/Estudo-servicos-descricao.md). Em 14/11
 * eram 834 das 6.203 entradas: MS, RJ e PE inteiros, e as que repetem o título no AM, CE e RO.
 * "Repete" usa a régua da busca (`normalizeText`: caixa, acentos e espaços).
 */
export function temDescricao(s: Servico): boolean {
  const d = normalizeText(s.descricao ?? "");
  return d.length > 0 && d !== normalizeText(s.titulo);
}

/** A class heading paired with its (possibly filtered) services. */
export type ServicoGroup = [string, Servico[]];

/**
 * Quantos serviços DISTINTOS a entidade tem, somando as abas de público.
 *
 * Somar `length` das abas conta duas vezes quem atende mais de um público — no RS são 41 serviços
 * (627 entradas para 586 serviços), no SP a diferença passa de 600. A chave de identidade é o par
 * `(titulo, link)`, não o `link` sozinho: medido contra a árvore de documentos das 27 entidades, o
 * link isolado erra em duas (RJ conta 87 para 91; SP conta 373 para 518, porque o portal repete a
 * mesma URL de formulário em serviços diferentes), e o par bate em todas.
 *
 * Não é coincidência: esse par É o `doc_path` da coleção (`slug(titulo)` + hash do `link`), então o
 * número exibido é exatamente o número de documentos que a entidade tem no acervo.
 */
export function contarServicosDistintos(abas: Servico[][]): number {
  const vistos = new Set<string>();
  for (const aba of abas) {
    // Separador NUL: não ocorre em título nem em URL, então nenhum par diferente colide na
    // concatenação (com um espaço, "A B"+"C" e "A"+"B C" viram a mesma chave).
    for (const s of aba) vistos.add(`${s.titulo}\u0000${s.link}`);
  }
  return vistos.size;
}

/** Os campos de busca do serviço, já normalizados: o título e a descrição. */
function camposDeBusca(s: Servico): string[] {
  return buildHaystack([s.titulo, s.descricao]);
}

/**
 * Pré-normaliza os campos de busca de cada serviço da aba, **uma vez por aba, não por tecla**, como o
 * `buildJurisprudenciaIndex`. Com só o título era irrelevante; com a descrição, a maior aba (MG ›
 * Empresas, 161 serviços) são 628 mil caracteres. Chave pelo próprio objeto: o `id` recomeça em
 * cada arquivo de público.
 */
export function buildServicosIndex(servicos: Servico[]): Map<Servico, string[]> {
  return new Map(servicos.map((s) => [s, camposDeBusca(s)]));
}

/** A classe casa a busca? Então o grupo inteiro entra, e nenhum serviço dele precisa de trecho. */
export function classeCasa(classe: string, terms: readonly string[]): boolean {
  return terms.length > 0 && haystackMatches(buildHaystack([classe]), terms);
}

/**
 * Filtra os grupos pela query, preservando a regra da lista: se a **classe** casa, o grupo inteiro
 * entra (sem filtrar itens); senão, entram só os itens cujo **título ou descrição** casa. Busca via
 * `textSearch` (acentos + multi-termo, E entre termos, OU entre campos: um termo no título e outro
 * na descrição bastam). Query vazia devolve `grouped` intacto (mesma referência).
 *
 * `index` é a saída de `buildServicosIndex` para a aba. Omitido, o haystack é construído na hora —
 * cômodo para testes, caro nas abas de descrição longa. Helper puro (mesmo idioma de
 * `searchNodes`/`searchCategories`) para ser testável sem montar o componente.
 */
export function filterServicoGroups(
  grouped: ServicoGroup[],
  query: string,
  index?: Map<Servico, string[]>,
): ServicoGroup[] {
  const terms = parseQuery(query);
  if (terms.length === 0) return grouped;
  const result: ServicoGroup[] = [];
  for (const [classe, items] of grouped) {
    if (classeCasa(classe, terms)) {
      result.push([classe, items]);
    } else {
      const matching = items.filter((s) =>
        haystackMatches(index?.get(s) ?? camposDeBusca(s), terms),
      );
      if (matching.length > 0) result.push([classe, matching]);
    }
  }
  return result;
}

/** Quanto do texto o trecho mostra antes e depois do termo, em caracteres. */
const TRECHO_ANTES = 40;
const TRECHO_DEPOIS = 80;

/**
 * O pedaço da descrição que explica por que o serviço entrou na busca, para a linha mostrar sob o
 * título. `null` quando não há busca, quando não há descrição ou quando o título já tem todos os
 * termos — aí o realce do título basta. A classe é regra do chamador (`classeCasa`): no grupo que
 * entrou pela classe, ninguém precisa de trecho.
 *
 * O trecho começa no primeiro termo que **falta** no título, porque é ele que a descrição explica.
 * Corta em fronteira de palavra, junta as quebras de linha num espaço e marca os cortes com "…".
 */
export function trechoDaDescricao(s: Servico, terms: readonly string[]): string | null {
  if (terms.length === 0 || !temDescricao(s)) return null;
  const titulo = normalizeText(s.titulo);
  const faltam = terms.filter((t) => !titulo.includes(t));
  if (faltam.length === 0) return null;

  const texto = s.descricao ?? "";
  const primeiro = findHighlightRanges(texto, faltam)[0];
  if (!primeiro) return null;
  const [inicioTermo, fimTermo] = primeiro;

  let ini = Math.max(0, inicioTermo - TRECHO_ANTES);
  if (ini > 0) {
    const espaco = texto.slice(ini, inicioTermo).search(/\s/);
    ini = espaco === -1 ? inicioTermo : ini + espaco + 1;
  }
  let fim = Math.min(texto.length, fimTermo + TRECHO_DEPOIS);
  if (fim < texto.length) {
    const espaco = texto.slice(fimTermo, fim).search(/\s\S*$/);
    if (espaco !== -1) fim = fimTermo + espaco;
  }
  const meio = texto.slice(ini, fim).replace(/\s+/g, " ").trim();
  return `${ini > 0 ? "…" : ""}${meio}${fim < texto.length ? "…" : ""}`;
}

/**
 * Rótulos que designam a audiência **empresa** nos 27 índices: `Empresa` (13 entidades), `Empresas`
 * (mg/pe/rs) e `Pessoa Jurídica` — o nome que o AM usa para a mesma audiência (o índice dele é
 * `Pessoa Física | Pessoa Jurídica | Órgãos Públicos`).
 *
 * Lista explícita, não regex: `/empresa/i` deixaria o AM de fora e pegaria por acidente qualquer
 * rótulo futuro que contivesse a palavra. Rótulo novo entra aqui à mão, de propósito.
 */
const PUBLICOS_EMPRESA = ["Empresa", "Empresas", "Pessoa Jurídica"];

/**
 * Põe a aba de empresa na FRENTE, preservando a ordem original das demais.
 *
 * **Só apresentação.** A ordem do dado (`publicos_ordem` no snapshot → `<id>-servicos-index.json`)
 * fica intocada, e é de propósito: no `auli-collections` essa mesma ordem decide a ocorrência
 * PRIMÁRIA de cada serviço, que vira o frontmatter do `docs/servicos/*.md` e a chave de embedding.
 * Mexer lá trocaria o `tipo` primário de 585 serviços e exigiria re-vetorizar 16 entidades. Aqui a
 * inversão acontece na leitura, depois do fetch — zero efeito sobre packs, chat e `docs_hash`.
 *
 * **Também define a aba inicial**, por consequência e por decisão: o `ServicosList` usa `[0]` como
 * padrão enquanto nada foi clicado, então a audiência de empresa passa a ser a entrada.
 *
 * A partição é **estável**, então as demais mantêm a sequência de chegada — o `pr` segue
 * `… | Município | Produtor rural | Receita/PR | Programas | Legislação` logo após o Empresa.
 * Entidade de público único (`Serviços`, `Cidadãos`) ou já começando com empresa sai equivalente.
 */
export function empresaPrimeiro(tipos: TipoServico[]): TipoServico[] {
  const ehEmpresa = (t: TipoServico) => PUBLICOS_EMPRESA.includes(t.tipo);
  return [...tipos.filter(ehEmpresa), ...tipos.filter((t) => !ehEmpresa(t))];
}

/**
 * Fallback audience tabs, used when `servicos-index.json` is absent (older deploys / RS-only data).
 * The scraper now emits `servicos-index.json` (`{ tipo, filename }[]`) so the tabs match whichever
 * entity's data was built — see the `useSWR` of `servicos-index.json` in `ServicosList`.
 */
export function getDefaultTipoServicos(): TipoServico[] {
  // Order mirrors the RS scraper / `servicos-index.json` (Cidadãos first) so the fallback tabs match
  // the real audience order when the index is absent. A ordem EXIBIDA não é esta: o chamador passa
  // o resultado por `empresaPrimeiro`, então "Empresas" aparece na frente — aqui fica a ordem do
  // dado, para o fallback continuar espelhando o índice real.
  return [
    { tipo: "Cidadãos", filename: "servicos-ao-cidadao" },
    { tipo: "Empresas", filename: "servicos-a-empresas" },
    { tipo: "Fornecedores", filename: "servicos-a-fornecedores" },
    { tipo: "Agentes", filename: "servicos-a-agentes-publicos" },
    { tipo: "Servidores", filename: "servicos-a-servidores-publicos" },
  ];
}
