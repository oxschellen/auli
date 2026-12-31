/**
 * GERADO de config/registry.toml por scripts/tools/gen-frontend-entities.mjs — NÃO EDITE À MÃO.
 * Rode `node scripts/tools/gen-frontend-entities.mjs` após mudar o registry.
 *
 * Cada entidade é uma secretaria estadual da fazenda. Cada aba de estado do app é escopo de uma
 * entidade, escolhida no mapa de seleção; as abas abertas são persistidas por `abas.ts`. Os dados
 * são servidos por entidade de `public/<id>/…` (ver `entityPath` em `api/estaticos`).
 */

/** As abas de coleção que uma entidade pode ter. `chat` está sempre disponível. */
export type Collection = "acordaos" | "consultas" | "conteudos" | "faqs" | "legislacao" | "servicos";

export interface Entity {
  /** Id estável; também a pasta `public/<id>/` e a chave de tenant no backend. */
  id: string;
  /** Nome completo exibido no header / seletor (ex.: "SEFAZ-RS"). */
  name: string;
  /** Sigla curta para UI compacta (ex.: "RS"). */
  uf: string;
  /** Nome do estado por extenso (ex.: "Rio Grande do Sul"). */
  state: string;
  /** Quais coleções esta entidade tem dados hoje. */
  collections: Collection[];
  /** O tribunal administrativo cujos acórdãos estão na coleção `acordaos` (D-TAT-4): dá
   *  nome à descrição, ao placeholder e aos exemplos do tipo "3" do chat (a aba e o seletor dizem
   *  só "Acórdãos"). Default do registry: o TARF do RS. */
  tribunal: { sigla: string; nome: string };
  /** Se o chat oferece a consulta Geral (tipo "5"): a entidade tem `prompt_geral` no registry
   *  (D-GER-9). Sem ele, o servidor não tem com que redigir a resposta. */
  geral: boolean;
}

export const ENTITIES: Entity[] = [
  {
    id: "rs",
    name: "SEFAZ-RS",
    uf: "RS",
    state: "Rio Grande do Sul",
    collections: ["servicos", "faqs", "consultas", "conteudos", "acordaos", "legislacao"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
    geral: false,
  },
  {
    id: "sc",
    name: "SEF-SC",
    uf: "SC",
    state: "Santa Catarina",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "TAT", nome: "Tribunal Administrativo Tributário" },
    geral: false,
  },
  {
    id: "pr",
    name: "SEFA-PR",
    uf: "PR",
    state: "Paraná",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "CCRF", nome: "Conselho de Contribuintes e Recursos Fiscais" },
    geral: false,
  },
  {
    id: "sp",
    name: "SEFAZ-SP",
    uf: "SP",
    state: "São Paulo",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "TIT", nome: "Tribunal de Impostos e Taxas" },
    geral: false,
  },
  {
    id: "mg",
    name: "SEF-MG",
    uf: "MG",
    state: "Minas Gerais",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "CCMG", nome: "Conselho de Contribuintes do Estado de Minas Gerais" },
    geral: false,
  },
  {
    id: "pe",
    name: "SEFAZ-PE",
    uf: "PE",
    state: "Pernambuco",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "TATE", nome: "Tribunal Administrativo Tributário do Estado de Pernambuco" },
    geral: false,
  },
  {
    id: "ba",
    name: "SEFAZ-BA",
    uf: "BA",
    state: "Bahia",
    collections: ["servicos", "faqs", "acordaos"],
    tribunal: { sigla: "CONSEF", nome: "Conselho de Fazenda Estadual da Bahia" },
    geral: false,
  },
  {
    id: "rj",
    name: "SEFAZ-RJ",
    uf: "RJ",
    state: "Rio de Janeiro",
    collections: ["servicos", "faqs", "consultas"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
    geral: false,
  },
  {
    id: "ce",
    name: "SEFAZ-CE",
    uf: "CE",
    state: "Ceará",
    collections: ["servicos", "faqs"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
    geral: false,
  },
  {
    id: "ms",
    name: "SEFAZ-MS",
    uf: "MS",
    state: "Mato Grosso do Sul",
    collections: ["servicos", "faqs", "acordaos"],
    tribunal: { sigla: "TAT", nome: "Tribunal Administrativo Tributário do Estado de Mato Grosso do Sul" },
    geral: false,
  },
  {
    id: "mt",
    name: "SEFAZ-MT",
    uf: "MT",
    state: "Mato Grosso",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "CCMT", nome: "Conselho de Contribuintes do Estado de Mato Grosso" },
    geral: false,
  },
  {
    id: "go",
    name: "SEFAZ-GO",
    uf: "GO",
    state: "Goiás",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "CAT", nome: "Conselho Administrativo Tributário do Estado de Goiás" },
    geral: false,
  },
  {
    id: "pi",
    name: "SEFAZ-PI",
    uf: "PI",
    state: "Piauí",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais do Estado do Piauí" },
    geral: false,
  },
  {
    id: "am",
    name: "SEFAZ-AM",
    uf: "AM",
    state: "Amazonas",
    collections: ["servicos", "faqs", "acordaos"],
    tribunal: { sigla: "CRF", nome: "Conselho de Recursos Fiscais do Amazonas" },
    geral: false,
  },
  {
    id: "pa",
    name: "SEFA-PA",
    uf: "PA",
    state: "Pará",
    collections: ["servicos", "faqs"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
    geral: false,
  },
  {
    id: "es",
    name: "SEFAZ-ES",
    uf: "ES",
    state: "Espírito Santo",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "CERF", nome: "Conselho Estadual de Recursos Fiscais do Espírito Santo" },
    geral: false,
  },
  {
    id: "ro",
    name: "SEFIN-RO",
    uf: "RO",
    state: "Rondônia",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "TATE", nome: "Tribunal Administrativo de Tributos Estaduais de Rondônia" },
    geral: false,
  },
  {
    id: "to",
    name: "SEFAZ-TO",
    uf: "TO",
    state: "Tocantins",
    collections: ["servicos"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
    geral: false,
  },
  {
    id: "ma",
    name: "SEFAZ-MA",
    uf: "MA",
    state: "Maranhão",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais do Maranhão" },
    geral: false,
  },
  {
    id: "ap",
    name: "SEFAZ-AP",
    uf: "AP",
    state: "Amapá",
    collections: ["servicos", "acordaos"],
    tribunal: { sigla: "CERF", nome: "Conselho Estadual de Recursos Fiscais do Amapá" },
    geral: false,
  },
  {
    id: "ac",
    name: "SEFAZ-AC",
    uf: "AC",
    state: "Acre",
    collections: ["servicos", "faqs"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
    geral: false,
  },
  {
    id: "df",
    name: "SEFAZ-DF",
    uf: "DF",
    state: "Distrito Federal",
    collections: ["servicos", "faqs", "consultas", "acordaos"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais do Distrito Federal" },
    geral: false,
  },
  {
    id: "rn",
    name: "SEFAZ-RN",
    uf: "RN",
    state: "Rio Grande do Norte",
    collections: ["servicos", "faqs"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
    geral: false,
  },
  {
    id: "pb",
    name: "SEFAZ-PB",
    uf: "PB",
    state: "Paraíba",
    collections: ["servicos", "faqs", "acordaos"],
    tribunal: { sigla: "CRF", nome: "Conselho de Recursos Fiscais da Paraíba" },
    geral: false,
  },
  {
    id: "al",
    name: "SEFAZ-AL",
    uf: "AL",
    state: "Alagoas",
    collections: ["servicos", "consultas"],
    tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
    geral: false,
  },
  {
    id: "se",
    name: "SEFAZ-SE",
    uf: "SE",
    state: "Sergipe",
    collections: ["servicos", "consultas", "acordaos"],
    tribunal: { sigla: "CONTRIB", nome: "Conselho de Contribuintes do Estado de Sergipe" },
    geral: false,
  },
  {
    id: "rr",
    name: "SEFAZ-RR",
    uf: "RR",
    state: "Roraima",
    collections: ["servicos", "consultas", "acordaos"],
    tribunal: { sigla: "CRF", nome: "Conselho de Recursos Fiscais do Estado de Roraima" },
    geral: false,
  },
];

export function getEntity(id: string | null | undefined): Entity | undefined {
  return ENTITIES.find((e) => e.id === id);
}

/** Entidade cujo estado é a UF dada (ex.: "RS"), se houver. Usado pelo mapa do Brasil. */
export function getEntityByUf(uf: string): Entity | undefined {
  return ENTITIES.find((e) => e.uf === uf);
}

/** Se uma entidade tem dados para uma coleção (dirige o estado vazio das abas). */
export function hasCollection(entity: Entity, collection: Collection): boolean {
  return entity.collections.includes(collection);
}
