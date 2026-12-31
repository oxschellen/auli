import { Flex, Button, Box, Heading, Text } from "@chakra-ui/react";
import { useCallback, useEffect, useMemo, useState } from "react";
import type { ReactNode } from "react";
import { Tooltip } from "../../ui/tooltip";
import { MdCopyAll, MdReceiptLong } from "react-icons/md";
import ReactMarkdown from "react-markdown";
import type { Components } from "react-markdown";
import { utilsCopyTextToClipboard } from "../../ui/copiar";
import {
  compactMarkdownComponents,
  markdownPlugins,
  MarkdownLink,
  protegerMarcas,
} from "../../lib/markdown";
import { LogModal } from "./LogModal";
import { Fontes } from "./Fontes";
import { CitacaoSelo } from "./CitacaoSelo";
import { RespostaCompleta } from "./RespostaCompleta";
import { dividirSecoes, soltarTitulos } from "./lib/secoes";
import { comFontesCitadas } from "./lib/fontes";
import { ancora, marcarCitacoes, rotuloDoHref, rotulosCitados } from "./lib/citacoes";
import { useTipos } from "./lib/textoDosTipos";
import type { QuestionType } from "./lib/tipoDeConsulta";
import type { Fonte } from "../../api/chat";
import type { Nota } from "../../api/usuario";
import { NotaDoUsuario } from "./NotaDoUsuario";

interface SystemMessageProps {
  /** Id da mensagem: prefixa os ids das fontes (o mesmo rótulo existe em toda resposta) e é o
   *  alvo da rolagem do `Chat` quando a resposta chega. */
  id?: string;
  messageText: string;
  /** A resposta é o cartão com as ações; o erro, um balão simples (ver `Natureza`). */
  natureza?: "resposta" | "erro";
  /** Quando presente, oferece o ícone que abre o registro de auditoria desta resposta. */
  logId?: string;
  /** Lista de fontes recuperadas (D-SF-10); ausente ou vazia = nada é desenhado. */
  fontes?: Fonte[];
  /** A nota do usuário (D-USR-*): vai no topo, e o texto abaixo é a resposta mista. */
  nota?: Nota;
  /** Tipo de consulta e duração — a linha de contexto no topo da resposta (D-UI-9). */
  tipo?: QuestionType;
  duracaoMs?: number;
}

/** Quanto tempo o realce da fonte clicada dura. */
const REALCE_MS = 2500;

const Markdown = ({ children, components }: { children: string; components: Components }) => (
  <Box fontSize="16px" lineHeight="1.6" color="fg" fontFamily="body">
    <ReactMarkdown remarkPlugins={markdownPlugins} components={components}>
      {protegerMarcas(children)}
    </ReactMarkdown>
  </Box>
);

const Secao = ({ rotulo, children }: { rotulo: string; children: ReactNode }) => (
  <Box as="section" aria-label={rotulo}>
    <Heading as="h3" fontSize="15px" fontWeight="700" mb={1.5}>
      {rotulo}
    </Heading>
    {children}
  </Box>
);

/** Um botão do pé da resposta: o log e os de copiar. */
const Acao = ({
  dica,
  rotulo,
  icone,
  onClick,
  children,
}: {
  dica: string;
  rotulo: string;
  icone: ReactNode;
  onClick: () => void;
  children: ReactNode;
}) => (
  <Tooltip content={dica}>
    <Button
      borderRadius="8px"
      aria-label={rotulo}
      size="xs"
      h="32px"
      px={2.5}
      gap={1.5}
      fontSize="13px"
      fontWeight="normal"
      color="fg.muted"
      bg="transparent"
      _hover={{ bg: "bg.overlay" }}
      onClick={onClick}
    >
      {icone}
      {children}
    </Button>
  </Tooltip>
);

export const SystemMessage = ({
  id,
  messageText,
  natureza = "resposta",
  logId,
  fontes,
  nota,
  tipo,
  duracaoMs,
}: SystemMessageProps) => {
  const tipos = useTipos();
  const [logAberto, setLogAberto] = useState(false);
  const [destaque, setDestaque] = useState<string | null>(null);
  const idBase = `msg-${id ?? "saudacao"}`;
  const comFontes = natureza === "resposta" && !!fontes && fontes.length > 0;

  // Citações só viram selos quando há lista de fontes para onde levar (D-UI-7).
  const rotulos = useMemo(
    () => (comFontes ? fontes!.map((f) => f.rotulo) : []),
    [comFontes, fontes],
  );
  const texto = useMemo(() => marcarCitacoes(messageText, rotulos), [messageText, rotulos]);
  const citados = useMemo(() => rotulosCitados(messageText, rotulos), [messageText, rotulos]);
  const secoes = useMemo(() => dividirSecoes(texto), [texto]);
  const titulos = useMemo(() => new Map((fontes ?? []).map((f) => [f.rotulo, f.titulo])), [fontes]);

  const citar = useCallback(
    (rotulo: string) => {
      setDestaque(rotulo);
      document
        .getElementById(`${idBase}-${ancora(rotulo)}`)
        ?.scrollIntoView({ behavior: "smooth", block: "center" });
    },
    [idBase],
  );
  useEffect(() => {
    if (!destaque) return;
    const t = setTimeout(() => setDestaque(null), REALCE_MS);
    return () => clearTimeout(t);
  }, [destaque]);

  const components = useMemo<Components>(
    () => ({
      ...compactMarkdownComponents,
      a: ({ href, children }) => {
        const rotulo = rotuloDoHref(href, rotulos);
        if (rotulo) {
          return (
            <CitacaoSelo
              rotulo={rotulo}
              titulo={titulos.get(rotulo)}
              onClick={() => citar(rotulo)}
            />
          );
        }
        return <MarkdownLink href={href}>{children}</MarkdownLink>;
      },
    }),
    [rotulos, titulos, citar],
  );

  // O erro (tempo esgotado, servidor fora, limite) é um balão simples: não há o que copiar nem
  // registro para abrir. A resposta ocupa a coluna, com as ações.
  if (natureza === "erro") {
    return (
      <Flex px={3} py={2} w="100%">
        <Box
          bg="bg.canvas"
          border="1px solid"
          borderColor="border"
          borderRadius="16px"
          px={4}
          py={3}
          maxW="85%"
        >
          <Markdown components={compactMarkdownComponents}>{messageText}</Markdown>
        </Box>
      </Flex>
    );
  }

  // A Geral responde em duas versões. Se o modelo escreveu uma só, o cartão é o de sempre.
  const geral = tipo === "5";
  const duasRespostas = geral && !!secoes.resumo && !!secoes.detalhes;
  const nomeDoResumo = geral ? "Resposta simplificada" : "Resumo";
  const detalhes = secoes.detalhes !== null && (
    <Markdown components={components}>
      {geral ? soltarTitulos(secoes.detalhes) : secoes.detalhes}
    </Markdown>
  );
  // Do texto CRU, e não de `secoes`, que já traz as citações trocadas por links.
  const copiarVersao = (secao: "resumo" | "detalhes", aviso: string) =>
    utilsCopyTextToClipboard(
      comFontesCitadas(dividirSecoes(messageText)[secao] ?? "", fontes ?? []),
      aviso,
    );

  return (
    <Flex id={idBase} px={3} py={2} w="100%" scrollMarginTop="72px">
      <Flex
        as="article"
        direction="column"
        gap={4}
        w="100%"
        bg="bg.canvas"
        color="fg"
        borderRadius="16px"
        border="1px solid"
        borderColor="border"
        px={{ base: 4, md: 6 }}
        pt={{ base: 4, md: 5 }}
        pb={2}
      >
        {tipo && (
          <Flex align="center" gap={2} fontSize="13px" color="fg.muted">
            <Text
              as="span"
              px={2}
              lineHeight="22px"
              borderRadius="6px"
              bg="bg.subtle"
              color="fg"
              fontWeight="600"
            >
              {tipos[tipo].rotulo}
            </Text>
            {duracaoMs !== undefined && (
              <Text as="span">respondida em {Math.max(1, Math.round(duracaoMs / 1000))} s</Text>
            )}
          </Flex>
        )}

        {nota && (
          <>
            <NotaDoUsuario nota={nota} />
            <Text fontSize="12px" fontWeight="700" letterSpacing="0.08em" color="fg.muted">
              AULI + VOCÊ
            </Text>
          </>
        )}

        {secoes.antes && <Markdown components={components}>{secoes.antes}</Markdown>}

        {secoes.resumo !== null && (
          <Box
            as="section"
            aria-label={nomeDoResumo}
            bg="bg.resumo"
            borderRadius="12px"
            px={{ base: 3.5, md: 4.5 }}
            pt={3}
            pb={1.5}
          >
            <Text
              fontSize="12px"
              fontWeight="700"
              letterSpacing="0.08em"
              color="accent.strong"
              textTransform="uppercase"
              mb={1}
            >
              {nomeDoResumo}
            </Text>
            <Markdown components={components}>{secoes.resumo}</Markdown>
          </Box>
        )}

        {detalhes &&
          (duasRespostas ? (
            <RespostaCompleta>{detalhes}</RespostaCompleta>
          ) : (
            <Secao rotulo={geral ? "Resposta completa" : "Detalhes"}>{detalhes}</Secao>
          ))}

        {comFontes && (
          <Fontes fontes={fontes!} citados={citados} idBase={idBase} destaque={destaque} />
        )}

        <Flex
          justify="flex-end"
          wrap="wrap"
          gap={1}
          pt={2}
          borderTop="1px solid"
          borderColor="border"
        >
          {/* Só existe quando o backend devolveu `log_id` — sem registro gravado não há o que
              abrir, e o botão some em vez de levar a um 404. */}
          {logId && (
            <Acao
              dica="Ver o log desta resposta"
              rotulo="Ver o log de auditoria desta resposta"
              icone={<MdReceiptLong size={16} color="var(--chakra-colors-fg-muted)" />}
              onClick={() => setLogAberto(true)}
            >
              Log da consulta
            </Acao>
          )}
          {duasRespostas ? (
            <>
              <Acao
                dica="Copiar a resposta simplificada, com as fontes citadas"
                rotulo="Copiar a resposta simplificada para a área de transferência"
                icone={<MdCopyAll size={16} color="var(--chakra-colors-fg-muted)" />}
                onClick={() =>
                  copiarVersao(
                    "resumo",
                    "A resposta simplificada foi copiada para a área de transferência",
                  )
                }
              >
                Copiar simplificada
              </Acao>
              <Acao
                dica="Copiar a resposta completa, com as fontes citadas"
                rotulo="Copiar a resposta completa para a área de transferência"
                icone={<MdCopyAll size={16} color="var(--chakra-colors-fg-muted)" />}
                onClick={() =>
                  copiarVersao(
                    "detalhes",
                    "A resposta completa foi copiada para a área de transferência",
                  )
                }
              >
                Copiar completa
              </Acao>
            </>
          ) : (
            <Acao
              dica="Copiar resposta"
              rotulo="Copiar resposta para a área de transferência"
              icone={<MdCopyAll size={16} color="var(--chakra-colors-fg-muted)" />}
              onClick={() =>
                utilsCopyTextToClipboard(
                  messageText,
                  "A resposta foi copiada para a área de transferência",
                )
              }
            >
              Copiar resposta
            </Acao>
          )}
        </Flex>
      </Flex>

      {logAberto && logId && <LogModal logId={logId} onClose={() => setLogAberto(false)} />}
    </Flex>
  );
};
