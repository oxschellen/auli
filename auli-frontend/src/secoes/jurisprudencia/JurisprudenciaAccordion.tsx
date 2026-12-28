import { useEffect, useMemo, useRef, useState } from "react";
import { Box, Flex, Text } from "@chakra-ui/react";
import { comoBotao, PainelRevelado } from "../../ui/Acordeao";
import { MdExpandMore, MdExpandLess } from "react-icons/md";
import ReactMarkdown from "react-markdown";
import type { Documento } from "./jurisprudencia";
import { compactMarkdownComRealce, markdownPlugins, protegerMarcas } from "../../lib/markdown";
import { LinkExterno } from "../../ui/LinkExterno";
import { Highlight } from "../../lib/highlight";
import { parseQuery } from "../../lib/textSearch";
import { rehypeHighlight } from "../../lib/rehypeHighlight";

/** Uma linha de documento: cabeçalho (número + assunto) que abre para a sinopse + link do portal. */
function DocumentoItem({ p, terms }: { p: Documento; terms: string[] }) {
  const [isOpen, setIsOpen] = useState(false);
  // Sem termos o plugin é um no-op, mas evitamos até instanciá-lo no caso comum (sem busca).
  const rehypePlugins = useMemo(() => (terms.length ? [rehypeHighlight(terms)] : []), [terms]);

  return (
    <Box borderBottom="1px solid var(--chakra-colors-border)">
      <Flex
        align="center"
        justify="space-between"
        gap={2}
        py={2}
        px={4}
        bg={isOpen ? "bg.app" : "bg.canvas"}
        cursor="pointer"
        _hover={{ bg: isOpen ? "bg.app" : "bg.subtle" }}
        style={{ transition: "background 0.15s ease" }}
        {...comoBotao(() => setIsOpen((o) => !o))}
        aria-expanded={isOpen}
      >
        <Box flex={1} minW={0}>
          <Text fontSize="0.95rem" fontWeight="600" color="fg" lineHeight="1.25">
            <Highlight text={p.numero} terms={terms} />
          </Text>
          {p.assunto && (
            <Text fontSize="0.85rem" color="fg.muted" lineHeight="1.35" mt={0.5}>
              <Highlight text={p.assunto} terms={terms} />
            </Text>
          )}
        </Box>
        <Box color="fg.muted" display="flex" flexShrink={0}>
          {isOpen ? <MdExpandLess size={20} /> : <MdExpandMore size={20} />}
        </Box>
      </Flex>

      <PainelRevelado aberto={isOpen}>
        <Box bg="bg.app" px={4} py={3}>
          {p.link && (
            <Box mb={2}>
              <LinkExterno
                href={p.link}
                rotulo="Abrir no portal"
                ariaLabel={`Abrir ${p.numero} no portal oficial`}
              />
            </Box>
          )}
          {p.resumo ? (
            <Box color="fg" fontSize="0.9rem" lineHeight="1.7">
              <ReactMarkdown
                remarkPlugins={markdownPlugins}
                rehypePlugins={rehypePlugins}
                components={compactMarkdownComRealce}
              >
                {protegerMarcas(p.resumo)}
              </ReactMarkdown>
            </Box>
          ) : (
            // A árvore permite documento sem sinopse (pendente); o índice o traz assim mesmo,
            // para não sumir da listagem. O link acima continua sendo o caminho da íntegra.
            <Text color="fg.muted" fontSize="0.85rem" fontStyle="italic">
              Sinopse ainda não disponível — abra no portal para o texto integral.
            </Text>
          )}
        </Box>
      </PainelRevelado>
    </Box>
  );
}

/**
 * Quantas linhas entram por vez. Cada linha custa ~9 elementos de DOM, então o acervo do SP (15,6
 * mil) montava ~140 mil elementos num render síncrono — segundos de thread principal travada, com a
 * barra de busca sem aceitar foco. Renderizamos um lote e crescemos conforme o scroll chega perto do
 * fim: o que o usuário vê é idêntico, o custo inicial vira uma fração.
 */
const LOTE = 100;

export function JurisprudenciaAccordion({
  documentos,
  searchQuery,
}: {
  documentos: Documento[];
  searchQuery: string;
}) {
  // Uma vez por query, não por documento: `parseQuery` devolve array novo a cada chamada.
  const terms = useMemo(() => parseQuery(searchQuery), [searchQuery]);

  const [limite, setLimite] = useState(LOTE);
  const sentinela = useRef<HTMLDivElement>(null);

  // Lista nova (a busca mudou) volta ao primeiro lote — senão uma busca larga herdaria o limite alto
  // que o scroll anterior acumulou. Ajuste durante o render, não em effect: um `setState` em effect
  // provoca render em cascata (e a regra `react-hooks/set-state-in-effect` reclama, com razão).
  const [listaAnterior, setListaAnterior] = useState(documentos);
  if (listaAnterior !== documentos) {
    setListaAnterior(documentos);
    setLimite(LOTE);
  }

  // Sem IntersectionObserver (jsdom, navegador antigo) degrada para renderizar tudo: melhor lento
  // que truncado — documento fora do DOM E fora do alcance do scroll seria documento inacessível.
  // Derivado, não sincronizado por effect, pelo mesmo motivo acima.
  const suportaIO = typeof IntersectionObserver !== "undefined";
  const visiveis = suportaIO ? Math.min(limite, documentos.length) : documentos.length;

  useEffect(() => {
    if (!suportaIO || visiveis >= documentos.length) return;
    const alvo = sentinela.current;
    if (!alvo) return;
    const obs = new IntersectionObserver(
      ([entrada]) => {
        if (entrada.isIntersecting) setLimite((l) => Math.min(l + LOTE, documentos.length));
      },
      { rootMargin: "600px" }, // carrega antes de o usuário chegar ao fim
    );
    obs.observe(alvo);
    return () => obs.disconnect();
  }, [suportaIO, visiveis, documentos.length]);

  return (
    <Box border="1px solid var(--chakra-colors-border)" borderRadius="6px" overflow="hidden">
      {documentos.slice(0, visiveis).map((p) => (
        <DocumentoItem key={p.numero} p={p} terms={terms} />
      ))}
      {visiveis < documentos.length && <Box ref={sentinela} h="1px" />}
    </Box>
  );
}
