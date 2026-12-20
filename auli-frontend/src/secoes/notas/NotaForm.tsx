import { useState } from "react";
import type { FormEvent } from "react";
import { Box, Button, Flex, Input, Text, Textarea } from "@chakra-ui/react";

interface NotaFormProps {
  /** Ausente = nota nova. */
  inicial?: { pergunta: string; resposta: string };
  /** Lança com a mensagem a mostrar. Fechar o formulário é de quem chama, quando dá certo. */
  onSalvar: (nota: { pergunta: string; resposta: string }) => Promise<void>;
  onCancelar: () => void;
}

/** O formulário da nota (D-USR-*). Se salvar falhar, o texto FICA: é o único lugar onde ele existe. */
export const NotaForm = ({ inicial, onSalvar, onCancelar }: NotaFormProps) => {
  const [pergunta, setPergunta] = useState(inicial?.pergunta ?? "");
  const [resposta, setResposta] = useState(inicial?.resposta ?? "");
  const [salvando, setSalvando] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const completa = pergunta.trim() !== "" && resposta.trim() !== "";

  const enviar = async (e: FormEvent) => {
    e.preventDefault();
    if (salvando || !completa) return;
    setSalvando(true);
    setErro(null);
    try {
      await onSalvar({ pergunta, resposta });
    } catch (falha) {
      setErro((falha as Error).message);
      setSalvando(false);
    }
  };

  return (
    <Box
      asChild
      p={4}
      mb={3}
      bg="bg.canvas"
      border="1px solid"
      borderColor="border"
      borderRadius="8px"
    >
      <form onSubmit={enviar} aria-label={inicial ? "Editar nota" : "Nova nota"}>
        <Input
          aria-label="Pergunta"
          placeholder="Pergunta"
          value={pergunta}
          onChange={(e) => setPergunta(e.target.value)}
          maxLength={500}
          autoFocus
        />
        <Textarea
          aria-label="Resposta"
          placeholder="Resposta, com as suas palavras"
          mt={2}
          value={resposta}
          onChange={(e) => setResposta(e.target.value)}
          maxLength={10_000}
          rows={6}
          resize="vertical"
        />
        <Text mt={2} fontSize="0.8rem" color="fg.muted">
          Não inclua dados de contribuintes.
        </Text>
        {erro && (
          <Text role="alert" mt={2} fontSize="0.9rem" fontWeight="600" color="fg.error">
            {erro}
          </Text>
        )}
        <Flex justify="flex-end" gap={2} mt={3}>
          <Button type="button" size="sm" variant="ghost" onClick={onCancelar}>
            Cancelar
          </Button>
          <Button
            type="submit"
            size="sm"
            bg="accent"
            color="accent.fg"
            loading={salvando}
            disabled={!completa}
          >
            Salvar
          </Button>
        </Flex>
      </form>
    </Box>
  );
};
