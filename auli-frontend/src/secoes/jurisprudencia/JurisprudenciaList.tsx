import { useMemo } from "react";
import { Box, Flex } from "@chakra-ui/react";
import useSWR from "swr";
import { JurisprudenciaAccordion } from "./JurisprudenciaAccordion";
import { buildJurisprudenciaIndex, searchJurisprudencia, type Documento } from "./jurisprudencia";
import { jsonFetcher, SWR_OPTS, entityPath } from "../../api/estaticos";
import { BarraDeBusca, SemResultados, useBusca } from "../../ui/busca";
import { AsyncContent } from "../../ui/AsyncContent";
import { useSelectedEntity } from "../../contexto/EntityContext";
import { hasCollection, type Collection } from "../../contexto/entities";
import { CollectionEmpty } from "../../ui/CollectionEmpty";
import { AtualizadoEm } from "../../ui/AtualizadoEm";

/**
 * O vocabulário de UMA coleção de jurisprudência. É tudo o que difere entre as listas — o resto
 * (busca, índice preguiçoso, acordeão, estados de carga) é idêntico, porque o `.md` de origem tem o
 * mesmo formato desde a unificação do vocabulário das árvores.
 */
export interface Jurisprudencia {
  /** Coleção no registry: decide se a aba está disponível E o nome do índice a buscar. */
  colecao: Collection;
  /** Rótulo humano, para o estado vazio e as mensagens de carga/erro. */
  titulo: string;
  /** Como um documento é chamado ("consulta formal", "acórdão"). */
  singular: string;
  /** O plural ("consultas formais", "acórdãos") — não derivável do singular em português. */
  plural: string;
}

/**
 * Lista de uma coleção de jurisprudência: busca no topo, acordeão embaixo.
 *
 * Genérica porque as duas coleções (consultas e acórdãos) consomem o MESMO artefato — o
 * `<id>-<colecao>-index.json` derivado por `auli-collections <id> indice <colecao>` — com o mesmo
 * shape. Duplicar a componente significaria manter duas cópias da lógica de busca e da renderização
 * progressiva, que é onde moram os cuidados de desempenho.
 */
export const JurisprudenciaList = ({ colecao, titulo, singular, plural }: Jurisprudencia) => {
  const entity = useSelectedEntity();
  const available = hasCollection(entity, colecao);
  const {
    data: documentos = [],
    error,
    isLoading,
  } = useSWR<Documento[]>(
    available ? entityPath(entity.id, `${colecao}-index.json`) : null,
    jsonFetcher,
    SWR_OPTS,
  );

  const busca = useBusca();

  // Índice de busca pré-normalizado, construído na PRIMEIRA busca e reusado nas teclas seguintes.
  // Preguiçoso de propósito: quem só folheia a lista nunca paga os ~400 ms do acervo do SP, e quem
  // busca paga uma vez em vez de a cada letra. Vale ainda mais no TARF, que é o maior acervo
  // (22,5 mil acórdãos) e cujo `resumo` é a fundamentação inteira, não uma sinopse curta.
  const searchIndex = useMemo(
    () => (busca.buscando ? buildJurisprudenciaIndex(documentos) : undefined),
    [documentos, busca.buscando],
  );

  const filtered = useMemo(
    () => searchJurisprudencia(documentos, busca.adiado, searchIndex),
    [documentos, busca.adiado, searchIndex],
  );

  if (!available) return <CollectionEmpty entity={entity} label={titulo} />;

  return (
    <Flex direction="column" flex={1} w="100%" bg="bg.app">
      <BarraDeBusca busca={busca} placeholder={`Pesquisar ${plural}...`}>
        {documentos.length > 0 && (
          <>
            {filtered.length} {filtered.length !== 1 ? plural : singular}
            {busca.buscando ? ` de ${documentos.length}` : ""}
            <AtualizadoEm colecao={colecao} />
          </>
        )}
      </BarraDeBusca>

      {/* Scrollable content */}
      <Box px={4} pt={3} pb={6}>
        <AsyncContent
          loading={isLoading}
          error={error}
          loadingText={`Aguarde enquanto os ${titulo} são carregados…`}
          errorTitle={`Erro ao carregar ${plural}`}
          errorDescription={error instanceof Error ? error.message : undefined}
        >
          {busca.buscando && filtered.length === 0 ? (
            <SemResultados consulta={busca.adiado} />
          ) : (
            <JurisprudenciaAccordion documentos={filtered} searchQuery={busca.adiado} />
          )}
        </AsyncContent>
      </Box>
    </Flex>
  );
};
