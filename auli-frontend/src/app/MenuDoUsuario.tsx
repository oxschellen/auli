import { useRef, useState } from "react";
import type { FormEvent } from "react";
import { Box, Button, Flex, Input, Text, chakra } from "@chakra-ui/react";
import { MdAccountCircle, MdOutlineAccountCircle, MdWarningAmber } from "react-icons/md";
import { criarCodigo, entrarComCodigo } from "../api/usuario";
import {
  codigoValido,
  esquecerCodigo,
  guardarCodigo,
  normalizarCodigo,
  useCodigo,
} from "../contexto/usuario";
import { Sobreposicao } from "../ui/Sobreposicao";
import { HEADER_HEIGHT } from "../ui/layout";
import { toaster } from "../ui/toaster";

type Modo = "criar" | "entrar";

const TEXTOS = {
  criar: { titulo: "Escolha seu código", botao: "Criar meu código", pronto: "Código criado." },
  entrar: { titulo: "Já tenho código", botao: "Entrar", pronto: "Você entrou." },
} as const;

const ItemDoMenu = chakra("button", {
  base: {
    display: "block",
    w: "100%",
    px: "14px",
    py: "9px",
    textAlign: "left",
    fontSize: "0.9rem",
    color: "fg",
    borderRadius: "8px",
    cursor: "pointer",
    _hover: { bg: "bg.subtle" },
  },
});

/**
 * O ícone do usuário, no cabeçalho, e o menu de ingresso (D-USR-*).
 *
 * Contorno = usuário padrão; preenchido = entrou com código. O ingresso não pede nome, e-mail nem
 * senha: o código que a pessoa escolhe é tudo o que a identifica, e não há como recuperá-lo.
 */
export const MenuDoUsuario = ({ entityId }: { entityId: string }) => {
  const codigo = useCodigo();
  const [aberto, setAberto] = useState<null | "menu" | Modo>(null);
  const botaoRef = useRef<HTMLButtonElement>(null);
  const fechar = () => setAberto(null);
  const rotulo = codigo ? "Usuário com código" : "Usuário padrão";

  return (
    <>
      <chakra.button
        ref={botaoRef}
        type="button"
        aria-label={`${rotulo}: abrir o menu de ingresso`}
        title={rotulo}
        aria-haspopup="dialog"
        aria-expanded={aberto !== null}
        onClick={() => setAberto("menu")}
        display="flex"
        alignItems="center"
        justifyContent="center"
        boxSize="36px"
        flexShrink={0}
        borderRadius="8px"
        color={codigo ? "accent" : "fg.muted"}
        cursor="pointer"
        _hover={{ bg: "bg.overlay" }}
      >
        {codigo ? <MdAccountCircle size={22} /> : <MdOutlineAccountCircle size={22} />}
      </chakra.button>

      {aberto === "menu" && (
        <Sobreposicao onFechar={fechar} devolverFocoA={botaoRef} fundo="transparent">
          <Box
            position="absolute"
            top={`calc(${HEADER_HEIGHT} + 4px)`}
            right={2}
            minW="200px"
            p="6px"
            bg="bg.canvas"
            border="1px solid"
            borderColor="border"
            borderRadius="12px"
            boxShadow="popover"
            role="dialog"
            aria-modal="true"
            aria-label="Menu de ingresso"
          >
            {codigo ? (
              <ItemDoMenu
                type="button"
                onClick={() => {
                  esquecerCodigo();
                  fechar();
                }}
              >
                Sair
              </ItemDoMenu>
            ) : (
              <>
                <ItemDoMenu type="button" onClick={() => setAberto("criar")}>
                  Criar meu código
                </ItemDoMenu>
                <ItemDoMenu type="button" onClick={() => setAberto("entrar")}>
                  Já tenho código
                </ItemDoMenu>
              </>
            )}
          </Box>
        </Sobreposicao>
      )}

      {(aberto === "criar" || aberto === "entrar") && (
        <Sobreposicao onFechar={fechar} devolverFocoA={botaoRef}>
          <FormularioDoCodigo modo={aberto} entityId={entityId} onFechar={fechar} />
        </Sobreposicao>
      )}
    </>
  );
};

const FormularioDoCodigo = ({
  modo,
  entityId,
  onFechar,
}: {
  modo: Modo;
  entityId: string;
  onFechar: () => void;
}) => {
  const [texto, setTexto] = useState("");
  const [enviando, setEnviando] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const t = TEXTOS[modo];

  const enviar = async (e: FormEvent) => {
    e.preventDefault();
    if (enviando || !codigoValido(texto)) return;
    setEnviando(true);
    setErro(null);
    const codigo = normalizarCodigo(texto);
    try {
      await (modo === "criar" ? criarCodigo(codigo, entityId) : entrarComCodigo(codigo));
      guardarCodigo(codigo);
      toaster.create({
        description: `${t.pronto} Minhas Notas está liberada no menu.`,
        type: "success",
        duration: 4000,
      });
      onFechar();
    } catch (falha) {
      setErro((falha as Error).message);
      setEnviando(false);
    }
  };

  return (
    <Box
      position="absolute"
      top="50%"
      left="50%"
      transform="translate(-50%, -50%)"
      w="min(400px, 94vw)"
      maxH="90dvh"
      overflowY="auto"
      p={5}
      bg="bg.canvas"
      color="fg"
      border="1px solid"
      borderColor="border"
      borderRadius="12px"
      role="dialog"
      aria-modal="true"
      aria-label={t.titulo}
    >
      <form onSubmit={enviar}>
        <Text asChild fontWeight="600" fontSize="1.05rem">
          <label htmlFor="codigo-do-usuario">{t.titulo}</label>
        </Text>
        {/* Texto à vista, e não bolinhas: sem recuperação, um erro de digitação na criação
            deixaria a pessoa de fora das próprias notas. */}
        <Input
          id="codigo-do-usuario"
          mt={3}
          value={texto}
          onChange={(e) => setTexto(e.target.value)}
          maxLength={12}
          autoComplete="off"
          autoCapitalize="none"
          spellCheck={false}
          fontFamily="mono"
          fontSize="1.1rem"
          aria-describedby="codigo-regra"
          aria-invalid={erro !== null || undefined}
        />
        <Flex id="codigo-regra" justify="space-between" mt={1.5} fontSize="0.8rem" color="fg.muted">
          <span>Só letras sem acento e números, de 10 a 12.</span>
          <span>{texto.trim().length} de 12</span>
        </Flex>

        {modo === "criar" && (
          <Flex
            gap={2}
            mt={4}
            p={3}
            borderRadius="8px"
            bg="condicional.bg"
            color="condicional.fg"
            fontSize="0.85rem"
            lineHeight="1.5"
          >
            <Box flexShrink={0} pt="2px">
              <MdWarningAmber size={18} aria-hidden="true" />
            </Box>
            <Box>
              <Text>
                Use um código seguro, difícil de adivinhar. Quem souber o código pode ver e alterar
                suas notas.
              </Text>
              <Text mt={2} fontWeight="600">
                Anote-o agora. Depois de criado, não há como recuperá-lo.
              </Text>
            </Box>
          </Flex>
        )}

        {erro && (
          <Text role="alert" mt={3} fontSize="0.9rem" fontWeight="600" color="fg.error">
            {erro}
          </Text>
        )}

        <Flex justify="flex-end" gap={2} mt={5}>
          <Button type="button" size="sm" variant="ghost" onClick={onFechar}>
            Cancelar
          </Button>
          <Button
            type="submit"
            size="sm"
            bg="accent"
            color="accent.fg"
            loading={enviando}
            disabled={!codigoValido(texto)}
          >
            {t.botao}
          </Button>
        </Flex>
      </form>
    </Box>
  );
};
