import useSWR from "swr";
import { entityPath, jsonFetcher, SWR_OPTS } from "../api/estaticos";
import { useSelectedEntity } from "../contexto/EntityContext";
import type { Collection } from "../contexto/entities";

/**
 * `public/<id>/<id>-atualizacoes.json`: coleção → `AAAA-MM-DD` em que o conteúdo dela mudou pela
 * última vez. Sai do `atualizado_em` do manifesto dos packs (D-ATU-1), copiado pelo
 * `scripts/build-frontend-public.sh`; uma coleta que não acha nada novo não muda a data.
 */
export type Atualizacoes = Partial<Record<Collection, string>>;

/** `"2026-12-05"` → `"05/12/2026"`, sem passar por `Date` (que deslocaria o dia pelo fuso). */
export function dataBr(iso: string): string | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso);
  return m ? `${m[3]}/${m[2]}/${m[1]}` : null;
}

/**
 * " · atualizado em 05/12/2026", para ir depois da contagem da barra de busca de cada coleção.
 * Nada enquanto carrega, sem o arquivo (deploy anterior a 06/12/2026) ou sem data para a coleção:
 * a contagem fica sozinha, como sempre foi.
 */
export function AtualizadoEm({ colecao }: { colecao: Collection }) {
  const entity = useSelectedEntity();
  const { data } = useSWR<Atualizacoes>(
    entityPath(entity.id, "atualizacoes.json"),
    jsonFetcher,
    SWR_OPTS,
  );
  const data_br = data?.[colecao] ? dataBr(data[colecao]) : null;
  return data_br ? <> · atualizado em {data_br}</> : null;
}
