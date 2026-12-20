import { Box, Button, Flex, Text } from "@chakra-ui/react";
import { MdCopyAll } from "react-icons/md";
import type { Nota } from "../../api/usuario";
import { editLinks } from "../../lib/linkify";
import { dataBr } from "../../ui/AtualizadoEm";
import { utilsCopyTextToClipboard } from "../../ui/copiar";

/**
 * A resposta do próprio usuário, no topo da resposta do chat (D-USR-*). Sai EXATAMENTE como ele a
 * escreveu: vem do arquivo dele, não do modelo, e por isso é texto puro, sem markdown.
 */
export const NotaDoUsuario = ({ nota }: { nota: Nota }) => (
  <Box
    as="section"
    aria-label="Sua resposta"
    border="1px solid"
    borderColor="accent"
    borderRadius="12px"
    px={{ base: 3.5, md: 4.5 }}
    pt={3}
    pb={2}
  >
    <Text fontSize="12px" fontWeight="700" letterSpacing="0.08em" color="accent.strong" mb={1}>
      SUA RESPOSTA
    </Text>
    <Text fontSize="14px" color="fg.muted" lineHeight="1.4" mb={1.5}>
      {nota.pergunta}
    </Text>
    <Text whiteSpace="pre-wrap" fontSize="16px" lineHeight="1.6" color="fg">
      {editLinks(nota.resposta)}
    </Text>
    <Flex align="center" justify="space-between" mt={1}>
      <Text fontSize="13px" color="fg.muted">
        {dataBr(nota.em)}
      </Text>
      <Button
        borderRadius="8px"
        size="xs"
        h="32px"
        px={2.5}
        gap={1.5}
        fontSize="13px"
        fontWeight="normal"
        color="fg.muted"
        bg="transparent"
        _hover={{ bg: "bg.overlay" }}
        onClick={() =>
          utilsCopyTextToClipboard(
            nota.resposta,
            "A sua resposta foi copiada para a área de transferência",
          )
        }
      >
        <MdCopyAll size={16} />
        Copiar minha resposta
      </Button>
    </Flex>
  </Box>
);
