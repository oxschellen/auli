import { useMemo, useState } from "react";
import { Box, Button, Flex, Text } from "@chakra-ui/react";
import { MdAdd } from "react-icons/md";
import useSWR from "swr";
import { SWR_OPTS } from "../../api/estaticos";
import { apagarNota, listarNotas, salvarNota } from "../../api/usuario";
import { useSelectedEntity } from "../../contexto/EntityContext";
import { useCodigo } from "../../contexto/usuario";
import { AsyncContent } from "../../ui/AsyncContent";
import { BarraDeBusca, SemResultados, useBusca } from "../../ui/busca";
import { toaster } from "../../ui/toaster";
import { NotaForm } from "./NotaForm";
import { NotaItem } from "./NotaItem";
import { filtrarNotas } from "./notas";

/**
 * Minhas Notas (D-USR-*): as perguntas e respostas que o usuário escreveu neste estado. Só existe com
 * código — sem ele, a aba fica inerte no menu (`exigeCodigo`, no registro) e o `Home` a desmonta.
 */
export const NotasList = () => {
  const entity = useSelectedEntity();
  const codigo = useCodigo();
  const {
    data: notas = [],
    error,
    isLoading,
    mutate,
  } = useSWR(
    codigo ? ["notas", codigo, entity.id] : null,
    ([, c, e]) => listarNotas(c, e),
    SWR_OPTS,
  );
  /** O formulário aberto: o de nota nova, ou o da nota com este id. */
  const [editando, setEditando] = useState<null | "nova" | { id: string }>(null);
  const busca = useBusca();
  const visiveis = useMemo(() => filtrarNotas(notas, busca.termos), [notas, busca.termos]);

  if (!codigo) return null;

  const salvar = async (nota: { id?: string; pergunta: string; resposta: string }) => {
    const atualizadas = await salvarNota(codigo, entity.id, nota);
    await mutate(atualizadas, { revalidate: false });
    setEditando(null);
  };

  const apagar = async (id: string) => {
    if (!window.confirm("Apagar esta nota? Não há como desfazer.")) return;
    try {
      await mutate(await apagarNota(codigo, entity.id, id), { revalidate: false });
    } catch (falha) {
      toaster.create({ description: (falha as Error).message, type: "error" });
    }
  };

  return (
    <Flex direction="column" flex={1} w="100%" bg="bg.app">
      <BarraDeBusca busca={busca} placeholder="Pesquisar nas minhas notas...">
        {!isLoading && !error && (
          <>
            {busca.buscando ? `${visiveis.length} de ` : ""}
            {notas.length} {notas.length === 1 ? "nota" : "notas"} em {entity.name}
          </>
        )}
      </BarraDeBusca>

      <Box w="100%" maxW="900px" px={4} pt={3} pb={6}>
        <AsyncContent
          loading={isLoading}
          error={error}
          loadingText="Aguarde enquanto as suas notas são carregadas…"
          errorTitle="Erro ao carregar as suas notas"
          errorDescription={error instanceof Error ? error.message : undefined}
        >
          {editando === "nova" ? (
            <NotaForm onSalvar={salvar} onCancelar={() => setEditando(null)} />
          ) : (
            <Button
              size="sm"
              mb={3}
              bg="accent"
              color="accent.fg"
              onClick={() => setEditando("nova")}
            >
              <MdAdd size={18} aria-hidden="true" />
              Nova nota
            </Button>
          )}

          {notas.length === 0 && editando === null && (
            <Text color="fg.muted" fontSize="0.95rem" lineHeight="1.6">
              Escreva aqui as suas perguntas e respostas, com as suas palavras. Quando você
              perguntar algo parecido no chat, a sua resposta aparece primeiro.
            </Text>
          )}
          {notas.length > 0 && visiveis.length === 0 && <SemResultados consulta={busca.adiado} />}

          <Box as="ul" listStyleType="none">
            {visiveis.map((nota) =>
              typeof editando === "object" && editando?.id === nota.id ? (
                <li key={nota.id}>
                  <NotaForm
                    inicial={nota}
                    onSalvar={(texto) => salvar({ id: nota.id, ...texto })}
                    onCancelar={() => setEditando(null)}
                  />
                </li>
              ) : (
                <NotaItem
                  key={nota.id}
                  nota={nota}
                  termos={busca.termos}
                  onEditar={() => setEditando({ id: nota.id })}
                  onApagar={() => void apagar(nota.id)}
                />
              ),
            )}
          </Box>
        </AsyncContent>
      </Box>
    </Flex>
  );
};
