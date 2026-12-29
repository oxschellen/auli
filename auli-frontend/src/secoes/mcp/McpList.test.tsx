// @vitest-environment jsdom
import { describe, it, expect, vi } from "vitest";
import { renderWithProvider, screen, within, fireEvent } from "../../test/render";
import { McpList, PRAZO_APELIDOS } from "./McpList";
import { EntityProvider } from "../../contexto/EntityContext";
import { getEntity } from "../../contexto/entities";

// O leitor busca o .md por axios; sem servidor no jsdom, fica pendente em vez de dar erro de rede.
vi.mock("../../api/estaticos", async (orig) => ({
  ...(await orig<typeof import("../../api/estaticos")>()),
  textFetcher: () => new Promise<string>(() => {}),
}));

const abrir = () =>
  renderWithProvider(
    <EntityProvider entity={getEntity("rs")!}>
      <McpList />
    </EntityProvider>,
  );

const BLOCO = { name: "O que dá para pedir" };

describe("McpList — O que dá para pedir", () => {
  it("lista as sete ferramentas, na ordem", () => {
    abrir();
    expect(screen.getByRole("heading", BLOCO)).toBeInTheDocument();
    // Escopo na tabela: três dos nomes também aparecem no texto do bloco, e um `getAllByText`
    // continuaria passando com uma linha a menos.
    const tabela = screen.getByRole("table", { name: "Ferramentas do servidor MCP" });
    const nomes = within(tabela)
      .getAllByRole("row")
      .slice(1)
      .map((linha) => within(linha).getAllByRole("cell")[0].textContent);
    expect(nomes).toEqual([
      "listar_entidades",
      "buscar_consultas",
      "obter_consulta",
      "buscar_acordaos",
      "obter_acordao",
      "consultar_servicos_faqs",
      "buscar_legislacao",
    ]);
  });

  it("avisa das trocas de nome (pareceres e tarf), com o prazo dos nomes antigos", () => {
    abrir();
    const nota = screen.getByRole("note", {
      name: "Mudanças de nome: pareceres para consultas, tarf para acordaos",
    });
    expect(nota).toHaveTextContent("buscar_consultas e obter_consulta");
    expect(nota).toHaveTextContent('colecao: "pareceres"');
    expect(nota).toHaveTextContent('colecao: "tarf"');
    expect(nota).toHaveTextContent(`até ${PRAZO_APELIDOS}`);
    expect(PRAZO_APELIDOS).toBe("31/03/2027");
  });

  it("não toca a tabela de manuais e some no leitor", () => {
    abrir();
    expect(screen.getAllByRole("button", { name: /^Ler o manual do / })).toHaveLength(4);
    fireEvent.click(screen.getByRole("button", { name: "Ler o manual do Claude (web)" }));
    expect(screen.queryByRole("heading", BLOCO)).toBeNull();
  });
});
