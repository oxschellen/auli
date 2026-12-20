import { useState } from "react";
import { Box, Flex, Text, chakra } from "@chakra-ui/react";
import {
  MdContentCopy,
  MdDeleteOutline,
  MdExpandLess,
  MdExpandMore,
  MdOutlineEdit,
} from "react-icons/md";
import type { Nota } from "../../api/usuario";
import { Highlight } from "../../lib/highlight";
import { editLinks } from "../../lib/linkify";
import { comoBotao, PainelRevelado } from "../../ui/Acordeao";
import { dataBr } from "../../ui/AtualizadoEm";
import { utilsCopyTextToClipboard } from "../../ui/copiar";

const Acao = chakra("button", {
  base: {
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    flex: "none",
    boxSize: "32px",
    borderRadius: "8px",
    color: "fg.muted",
    cursor: "pointer",
    _hover: { bg: "bg.overlay", color: "fg" },
  },
});

/** Uma nota: a pergunta, que abre para a resposta como foi escrita — texto puro, sem markdown. */
export const NotaItem = ({
  nota,
  termos,
  onEditar,
  onApagar,
}: {
  nota: Nota;
  termos: string[];
  onEditar: () => void;
  onApagar: () => void;
}) => {
  const [aberta, setAberta] = useState(false);
  return (
    <Box as="li" borderBottom="1px solid" borderColor="border">
      <Flex align="center" gap={1} pr={2} bg={aberta ? "bg.app" : "bg.canvas"}>
        <Flex
          flex={1}
          minW={0}
          align="center"
          gap={2}
          py={2.5}
          pl={4}
          cursor="pointer"
          {...comoBotao(() => setAberta((a) => !a))}
          aria-expanded={aberta}
        >
          <Box color="fg.muted" flexShrink={0}>
            {aberta ? <MdExpandLess size={20} /> : <MdExpandMore size={20} />}
          </Box>
          <Text fontSize="1rem" color="fg" lineHeight="1.35">
            <Highlight text={nota.pergunta} terms={termos} />
          </Text>
        </Flex>
        <Acao
          type="button"
          aria-label="Copiar a resposta"
          title="Copiar a resposta"
          onClick={() =>
            utilsCopyTextToClipboard(
              nota.resposta,
              "A resposta foi copiada para a área de transferência",
            )
          }
        >
          <MdContentCopy size={15} />
        </Acao>
        <Acao type="button" aria-label="Editar a nota" title="Editar a nota" onClick={onEditar}>
          <MdOutlineEdit size={17} />
        </Acao>
        <Acao type="button" aria-label="Apagar a nota" title="Apagar a nota" onClick={onApagar}>
          <MdDeleteOutline size={17} />
        </Acao>
      </Flex>
      <PainelRevelado aberto={aberta}>
        <Box bg="bg.app" px={4} pl="44px" pb={4} pt={1}>
          <Text whiteSpace="pre-wrap" fontSize="0.95rem" lineHeight="1.6" color="fg">
            {editLinks(nota.resposta, termos)}
          </Text>
          <Text mt={2} fontSize="0.75rem" color="fg.muted">
            {dataBr(nota.em)}
          </Text>
        </Box>
      </PainelRevelado>
    </Box>
  );
};
