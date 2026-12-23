import type { ComponentType } from "react";
import type { IconType } from "react-icons";
import {
  MdOutlineChat,
  MdOutlineWorkOutline,
  MdHelpOutline,
  MdOutlineGavel,
  MdOutlineBalance,
  MdOutlineStickyNote2,
  MdOutlineLibraryBooks,
  MdOutlineMenuBook,
  MdOutlineFileDownload,
  MdOutlinePower,
  MdInfoOutline,
} from "react-icons/md";
import { Chat } from "./chat/Chat";
import { ServicosList } from "./servicos/ServicosList";
import { FaqsList } from "./faqs/FaqsList";
import { ConsultasList } from "./jurisprudencia/ConsultasList";
import { AcordaosList } from "./jurisprudencia/AcordaosList";
import { LegislacaoList } from "./legislacao/LegislacaoList";
import { NotasList } from "./notas/NotasList";
import { ConteudosList } from "./conteudos/ConteudosList";
import { DownloadsList } from "./downloads/DownloadsList";
import { McpList } from "./mcp/McpList";
import { About } from "./sobre/About";
import { hasCollection } from "../contexto/entities";
import type { Collection, Entity } from "../contexto/entities";

/**
 * O registro das seções (I7 do docs/ESTUDO-frontend-organizacao.md): quais existem, com rótulo,
 * ícone, componente, coleção exigida e grupo. É dado, e mora fora do `Home`, que só o desenha.
 */

/** Grupo de navegação. `null` = topo (sem título). */
export type Grupo = null | "acervo" | "integracoes";

/** Uma seção da sidebar. O `id` ancora os ids `tab-` e `tabpanel-`: não muda. */
export interface Secao {
  id: string;
  label: string;
  Component: ComponentType;
  collection: Collection | null;
  grupo: Grupo;
  Icone: IconType;
  /** Só para quem entrou com código (D-USR-*): para o usuário padrão, a seção fica inerte. */
  exigeCodigo?: true;
}

/** As seções, agrupadas para a sidebar. `collection: null` = sempre disponível
 *  (`chat` fala com o RAG da entidade, `about` é estático, `downloads` lista TODOS os
 *  estados, `mcp` são manuais globais); as demais dependem de a entidade ter
 *  a coleção. O rótulo de `mcp` virou "Conectar sua IA" — o id NÃO muda (ancora tab-/tabpanel-). */
export const SECOES: Secao[] = [
  {
    id: "chat",
    label: "Chat",
    Component: Chat,
    collection: null,
    grupo: null,
    Icone: MdOutlineChat,
  },
  {
    id: "servicos",
    label: "Serviços",
    Component: ServicosList,
    collection: "servicos",
    grupo: "acervo",
    Icone: MdOutlineWorkOutline,
  },
  {
    id: "faqs",
    label: "FAQs",
    Component: FaqsList,
    collection: "faqs",
    grupo: "acervo",
    Icone: MdHelpOutline,
  },
  {
    id: "consultas",
    label: "Consultas Formais",
    Component: ConsultasList,
    collection: "consultas",
    grupo: "acervo",
    Icone: MdOutlineGavel,
  },
  {
    id: "acordaos",
    // Só "Acórdãos": o tribunal muda de estado para estado (TARF no RS, TAT em SC — D-TAT-4).
    label: "Acórdãos",
    Component: AcordaosList,
    collection: "acordaos",
    grupo: "acervo",
    Icone: MdOutlineBalance,
  },
  {
    id: "legislacao",
    label: "Legislação",
    Component: LegislacaoList,
    collection: "legislacao",
    grupo: "acervo",
    Icone: MdOutlineMenuBook,
  },
  {
    id: "notas",
    label: "Minhas Notas",
    Component: NotasList,
    collection: null,
    grupo: "acervo",
    Icone: MdOutlineStickyNote2,
    exigeCodigo: true,
  },
  {
    id: "conteudos",
    label: "Conteúdos",
    Component: ConteudosList,
    collection: "conteudos",
    grupo: "acervo",
    Icone: MdOutlineLibraryBooks,
  },
  // O Sobre fechava a sidebar, colado no pé; com o grupo Tributum ela passou da altura de tela de
  // notebook (768 px) e ele ficava abaixo da dobra, sem pista de que a lista rolava.
  {
    id: "about",
    label: "Sobre",
    Component: About,
    collection: null,
    grupo: "acervo",
    Icone: MdInfoOutline,
  },
  {
    id: "mcp",
    label: "Conectar sua IA",
    Component: McpList,
    collection: null,
    grupo: "integracoes",
    Icone: MdOutlinePower,
  },
  {
    id: "downloads",
    label: "Downloads",
    Component: DownloadsList,
    collection: null,
    grupo: "integracoes",
    Icone: MdOutlineFileDownload,
  },
];

/** Títulos e ordem dos grupos na sidebar. */
export const GRUPOS: { id: Grupo; titulo: string | null }[] = [
  { id: null, titulo: null },
  { id: "acervo", titulo: "Acervo" },
  { id: "integracoes", titulo: "Integrações" },
];

/**
 * As seções como a entidade as vê. Todas continuam VISÍVEIS — a que a entidade não tem fica inerte,
 * não desaparece: some com a seção e o usuário não sabe que ela existe; apagada, ele vê que existe
 * e não vale aqui. O mesmo vale para a que exige código, diante do usuário padrão. 23 das 27 entidades declaram só `servicos`, então isso desativa 4 das 7 na maioria.
 */
export const secoesDe = (entity: Entity, temCodigo: boolean) =>
  SECOES.map((s) => ({
    ...s,
    disabled:
      (s.collection !== null && !hasCollection(entity, s.collection)) ||
      (s.exigeCodigo === true && !temCodigo),
  }));
