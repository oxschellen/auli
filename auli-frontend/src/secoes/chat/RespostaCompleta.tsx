import { Box, chakra } from "@chakra-ui/react";
import { useState } from "react";
import type { ReactNode } from "react";
import { MdChevronRight, MdExpandMore } from "react-icons/md";

/**
 * A segunda resposta da consulta Geral, fechada até alguém pedir (D-GER-15). A simplificada, logo
 * acima, responde sozinha; a completa pode passar de 900 palavras, e aberta empurraria as fontes para
 * longe da vista.
 */
export const RespostaCompleta = ({ children }: { children: ReactNode }) => {
  const [aberta, setAberta] = useState(false);
  return (
    <Box as="section" aria-label="Resposta completa">
      <chakra.button
        type="button"
        aria-expanded={aberta}
        onClick={() => setAberta((v) => !v)}
        display="flex"
        alignItems="center"
        gap={1}
        minH="40px"
        pl={2.5}
        pr={3.5}
        mb={aberta ? 3 : 0}
        border="1px solid"
        borderColor="border"
        borderRadius="10px"
        color="accent"
        fontSize="15px"
        fontWeight="600"
        cursor="pointer"
        _hover={{ bg: "bg.overlay" }}
      >
        {aberta ? <MdExpandMore size={20} /> : <MdChevronRight size={20} />}
        {aberta ? "Recolher resposta completa" : "Ver resposta completa"}
      </chakra.button>
      {aberta && children}
    </Box>
  );
};
