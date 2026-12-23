// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from "vitest";
import { act, fireEvent, screen } from "@testing-library/react";
import { renderWithProvider } from "../../test/render";
import { EntityProvider } from "../../contexto/EntityContext";
import { getEntity } from "../../contexto/entities";
import { esquecerCodigo, guardarCodigo } from "../../contexto/usuario";
import { Home } from "./Home";

// Minhas Notas busca a lista ao montar; aqui ela nunca chega.
vi.mock("axios", () => ({
  default: {
    post: vi.fn(() => new Promise(() => {})),
    get: vi.fn(() => new Promise(() => {})),
    isCancel: vi.fn(() => false),
  },
}));

/** O Home exige uma entidade: a da aba de estado em que ele estaria. */
const RS = getEntity("rs")!;

const abrirDrawer = () => fireEvent.click(screen.getByLabelText("Abrir menu de seções"));

const montar = () =>
  renderWithProvider(
    <EntityProvider entity={RS}>
      <Home />
    </EntityProvider>,
  );

describe("drawer de seções (mobile)", () => {
  // Em jsdom o `hideBelow`/`hideFrom` não recorta nada — as duas listas renderizam. É justamente
  // o cenário que interessa aqui: é assim que elas coexistem no navegador real com o drawer aberto.
  it("Esc fecha o drawer e devolve o foco ao botão que o abriu", () => {
    montar();
    const botao = screen.getByLabelText("Abrir menu de seções");
    expect(screen.getAllByRole("tablist")).toHaveLength(1);

    abrirDrawer();
    expect(screen.getAllByRole("tablist")).toHaveLength(2);

    // O Esc é ouvido no documento; o foco, que ao abrir foi para dentro do drawer, volta ao botão.
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.getAllByRole("tablist")).toHaveLength(1);
    expect(document.activeElement).toBe(botao);
  });

  it("as duas listas não repetem nenhum id com o drawer aberto", () => {
    // A razão de a lista do drawer usar o prefixo `tabm`: sem isso haveria dois `id="tab-chat"`.
    const { container } = montar();
    abrirDrawer();
    const ids = [...container.querySelectorAll("[id]")].map((e) => e.id);
    expect(new Set(ids).size).toBe(ids.length);
  });

  it("do tablist até cada tab só há elementos presentacionais no caminho", () => {
    // O `tablist` exige `tab` como filhos possuídos, e o agrupamento visual mete um div (o
    // invólucro) e um p (o título) no meio. Os dois levam `role="none"`. A descida para no `tab` — o que está DENTRO do botão (ícone, span) é
    // conteúdo dele, não filho do tablist.
    montar();
    const intrusos = (el: Element): string[] =>
      [...el.children].flatMap((filho) => {
        const papel = filho.getAttribute("role") ?? "";
        if (papel === "tab") return [];
        if (papel !== "none") return [filho.tagName.toLowerCase()];
        return intrusos(filho);
      });

    const lista = screen.getAllByRole("tablist")[0];
    expect(intrusos(lista)).toEqual([]);
    // Contagem literal de propósito: é o que pega uma aba entrando ou saindo sem intenção. Foi 9
    // até ago/2026, quando "Acórdãos TARF" entrou no grupo Acervo, 10 até "Legislação" entrar no
    // mesmo grupo (D-LEG-13, auli_code.md §3.13.1), 11 até o grupo "Tributum" entrar com as suas
    // quatro (D-TRIB-3/4) — o primeiro grupo cujas abas NÃO dependem da entidade —, 15 até a aba
    // "Critérios" entrar como a quinta dele (D-TRIB-10), 16 até "Livros" entrar como a sexta
    // (D-TRIB-22) e 17 até o grupo inteiro sair do site (dez/2026, tag `tributum-aposentado`).
    expect(lista.querySelectorAll('[role="tab"]')).toHaveLength(11);
  });
});

describe("grupos da sidebar", () => {
  it("o Sobre fecha o grupo Acervo, logo depois de Conteúdos", () => {
    // Antes ele ficava sozinho no pé da sidebar, e em tela de notebook (768 px) caía abaixo da
    // dobra. O grupo é o invólucro cujo título é "Acervo".
    montar();
    const lista = screen.getAllByRole("tablist")[0];
    const titulo = [...lista.querySelectorAll("p")].find((p) => p.textContent === "Acervo");
    const abas = [...(titulo?.parentElement?.querySelectorAll('[role="tab"]') ?? [])].map(
      (aba) => aba.textContent,
    );
    expect(abas.slice(-2)).toEqual(["Conteúdos", "Sobre"]);
  });
});

describe("Minhas Notas e o usuário (D-USR-5)", () => {
  afterEach(() => act(() => esquecerCodigo()));

  it("inerte para o usuário padrão; com código, abre; ao sair, volta ao chat e desmonta", () => {
    montar();
    const aba = () => screen.getByRole("tab", { name: "Minhas Notas" });
    expect(aba()).toHaveAttribute("aria-disabled", "true");
    fireEvent.click(aba());
    expect(screen.getByRole("tabpanel", { name: "Chat" })).toBeInTheDocument();

    act(() => guardarCodigo("1234567890"));
    fireEvent.click(aba());
    expect(screen.getByRole("tabpanel", { name: "Minhas Notas" })).toBeInTheDocument();
    const busca = () => screen.getByPlaceholderText("Pesquisar nas minhas notas...");
    fireEvent.change(busca(), { target: { value: "termo de quem saiu" } });

    act(() => esquecerCodigo());
    expect(screen.getByRole("tabpanel", { name: "Chat" })).toBeInTheDocument();
    expect(screen.queryByPlaceholderText("Pesquisar nas minhas notas...")).toBeNull();

    // Quem entra depois, no mesmo navegador, não herda nada da tela de quem saiu.
    act(() => guardarCodigo("0987654321"));
    fireEvent.click(aba());
    expect(busca()).toHaveValue("");
  });
});
