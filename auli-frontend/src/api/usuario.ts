import axios from "axios";
import { API_URL } from "./chat";

/**
 * As chamadas de Minhas Notas (D-USR-*). Todas lançam `Error` com a mensagem que a tela mostra — a do
 * servidor quando ele respondeu, uma daqui quando não.
 *
 * O código vai sempre no CORPO, nunca na URL, onde pararia no histórico e nos logs de acesso.
 */

/** Uma nota, como o servidor a guarda. Mora aqui porque é contrato dele. */
export interface Nota {
  id: string;
  pergunta: string;
  resposta: string;
  /** Dia da última gravação, `AAAA-MM-DD`. */
  em: string;
}

/** Derivada do `API_URL` pelo mesmo motivo do log: duas constantes divergiriam em staging. */
const BASE = API_URL.replace(/\/question$/, "");
const LIMITE_MS = 20_000;

async function chamar<T>(rota: string, corpo: object): Promise<T> {
  try {
    const { data } = await axios.post<T>(`${BASE}/${rota}`, corpo, { timeout: LIMITE_MS });
    return data;
  } catch (e) {
    const r = (e as { response?: { data?: { error?: string } } }).response;
    throw new Error(r?.data?.error || "O Servidor Auli não está disponível. Tente novamente.");
  }
}

export const criarCodigo = (codigo: string, entity: string) =>
  chamar<unknown>("usuario/criar", { codigo, entity });

export const entrarComCodigo = (codigo: string) => chamar<unknown>("usuario/entrar", { codigo });

type Lista = { notas: Nota[] };

export const listarNotas = async (codigo: string, entity: string) =>
  (await chamar<Lista>("notas/listar", { codigo, entity })).notas;

/** Sem `id`, cria. Devolve a lista atualizada. */
export const salvarNota = async (
  codigo: string,
  entity: string,
  nota: { id?: string; pergunta: string; resposta: string },
) => (await chamar<Lista>("notas/salvar", { codigo, entity, ...nota })).notas;

/** Devolve a lista atualizada. */
export const apagarNota = async (codigo: string, entity: string, id: string) =>
  (await chamar<Lista>("notas/apagar", { codigo, entity, id })).notas;
