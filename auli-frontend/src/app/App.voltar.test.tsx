// @vitest-environment jsdom
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import App from "./App";
import { getEntity } from "../contexto/entities";

vi.mock("axios", () => ({
  default: {
    get: vi.fn(() => new Promise(() => {})),
    post: vi.fn(() => new Promise(() => {})),
    isCancel: vi.fn(() => false),
  },
}));

const MANUAL_CHATGPT = "manual-auli-mcp-chatgpt.md";

/** O tempo de uma volta no histórico, que o jsdom faz fora do turno, como o navegador. */
const assentar = () => act(() => new Promise<void>((pronto) => setTimeout(pronto, 5)));
const voltar = async () => {
  history.back();
  await assentar();
};

const faixa = () => within(screen.getByRole("tablist", { name: "Estados abertos" }));
const estado = () => faixa().getByRole("tab", { selected: true }).getAttribute("aria-label");
const irAoEstado = (nome: string) => fireEvent.click(faixa().getByRole("tab", { name: nome }));
const botaoDeFechar = (nome: string) =>
  faixa().getByRole("tab", { name: nome }).querySelector('[title="Fechar (Delete)"]')!;
const fechar = (nome: string) => fireEvent.click(botaoDeFechar(nome));
const escolherNoMapa = (id: string) => {
  const e = getEntity(id)!;
  fireEvent.click(screen.getByRole("button", { name: `Selecionar ${e.name} (${e.state})` }));
};

/** A seção à vista, pelo painel dela na aba de estado ativa. */
const secao = () =>
  document
    .querySelector('[role="tabpanel"]:not([hidden]) [role="tabpanel"]:not([hidden])')
    ?.id.split("-tabpanel-")[1];
const irASecao = (id: string, uf = "rs") =>
  fireEvent.click(document.getElementById(`${uf}-tab-${id}`)!);

const abrirMenu = () => fireEvent.click(screen.getByLabelText("Abrir menu de seções"));
const menuAberto = () => screen.queryByLabelText("Abrir menu de seções") === null;

const tipoDeConsulta = () => screen.getByRole("button", { name: /^Tipo de consulta/ });
const tipoAberto = () => tipoDeConsulta().getAttribute("aria-expanded") === "true";

/** Um toque como o do navegador: `mousedown` e `click` seguidos, com as microtarefas entre eles. */
const tocar = async (el: Element) => {
  fireEvent.mouseDown(el);
  await act(async () => {});
  fireEvent.click(el);
  await assentar();
};

describe("o botão Voltar", () => {
  beforeEach(() => {
    localStorage.clear();
    localStorage.setItem("auli.abas", JSON.stringify({ abas: ["rs"], ativa: "rs" }));
  });

  it("volta pelas seções, na ordem, e o Avançar refaz", async () => {
    render(<App />);
    irASecao("servicos");
    irASecao("faqs");

    await voltar();
    expect(secao()).toBe("servicos");
    await voltar();
    expect(secao()).toBe("chat");

    history.forward();
    await assentar();
    expect(secao()).toBe("servicos");
  });

  it("na primeira tela não segura ninguém: abrir o app não cria entrada", () => {
    const antes = history.length;
    render(<App />);
    expect(history.length).toBe(antes);
  });

  it("volta ao estado anterior, cada um com a sua seção", async () => {
    localStorage.setItem("auli.abas", JSON.stringify({ abas: ["rs", "sp"], ativa: "rs" }));
    render(<App />);
    irASecao("faqs");
    irAoEstado("SEFAZ-SP");
    irASecao("servicos", "sp");

    await voltar();
    expect([estado(), secao()]).toEqual(["SEFAZ-SP", "chat"]);
    await voltar();
    expect([estado(), secao()]).toEqual(["SEFAZ-RS", "faqs"]);
    await voltar();
    expect([estado(), secao()]).toEqual(["SEFAZ-RS", "chat"]);
  });

  it("do primeiro estado escolhido, volta ao mapa", async () => {
    localStorage.clear();
    render(<App />);
    escolherNoMapa("rs");
    expect(estado()).toBe("SEFAZ-RS");

    await voltar();
    expect(estado()).toBe("Novo estado");
    expect(screen.getByRole("group", { name: /Mapa do Brasil/ })).toBeInTheDocument();
  });

  it("passa reto por um estado já fechado", async () => {
    localStorage.setItem("auli.abas", JSON.stringify({ abas: ["rs", "sp", "mg"], ativa: "rs" }));
    render(<App />);
    irAoEstado("SEFAZ-SP");
    irAoEstado("SEF-MG");
    fechar("SEFAZ-SP");

    await voltar();
    await assentar();
    expect(estado()).toBe("SEFAZ-RS");
  });

  it("recarregar a página fica na seção em que ela estava", () => {
    // O navegador guarda o estado da entrada; aqui, o que ele teria guardado.
    history.replaceState({ aba: "rs", "secao.rs": "faqs" }, "");
    render(<App />);
    expect(secao()).toBe("faqs");
  });

  it("um estado fechado e reaberto começa no Chat", async () => {
    render(<App />);
    irASecao("faqs");
    fechar("SEFAZ-RS");
    escolherNoMapa("rs");
    expect(secao()).toBe("chat");
  });

  it("fecha o menu de seções, sem sair da seção", async () => {
    render(<App />);
    irASecao("faqs");
    abrirMenu();

    await voltar();
    expect(menuAberto()).toBe(false);
    expect(secao()).toBe("faqs");

    await voltar();
    expect(secao()).toBe("chat");
  });

  it("da seção escolhida no menu, volta à anterior, e não ao menu", async () => {
    render(<App />);
    irASecao("servicos");
    abrirMenu();
    fireEvent.click(document.getElementById("rs-tabm-faqs")!);
    await assentar();
    expect(secao()).toBe("faqs");

    await voltar();
    expect(secao()).toBe("servicos");
    expect(menuAberto()).toBe(false);
    await voltar(); // o menu não ficou no histórico: cada Voltar muda a tela
    expect(secao()).toBe("chat");
  });

  it("a camada fechada pelo Esc não gasta um Voltar", async () => {
    render(<App />);
    irASecao("faqs");
    abrirMenu();
    fireEvent.keyDown(document, { key: "Escape" });
    await assentar();
    expect(secao()).toBe("faqs");

    await voltar();
    expect(secao()).toBe("chat");
  });

  it("uma camada que abre outra (menu do usuário → código) fecha com um Voltar", async () => {
    render(<App />);
    irASecao("faqs");
    fireEvent.click(screen.getByRole("button", { name: /abrir o menu de ingresso/ }));
    fireEvent.click(screen.getByRole("button", { name: "Criar meu código" }));
    await assentar();
    expect(screen.getByRole("dialog", { name: "Escolha seu código" })).toBeInTheDocument();

    await voltar();
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(secao()).toBe("faqs");
  });

  it("fecha a lista do tipo de consulta, sem sair da tela", async () => {
    render(<App />);
    fireEvent.click(tipoDeConsulta());
    expect(tipoAberto()).toBe(true);

    await voltar();
    expect(tipoAberto()).toBe(false);
    expect(secao()).toBe("chat");
  });

  it("com a lista aberta, um toque fora fecha a lista e vale para o que foi tocado", async () => {
    render(<App />);
    fireEvent.click(tipoDeConsulta());
    await tocar(document.getElementById("rs-tab-faqs")!);
    expect(secao()).toBe("faqs");

    await voltar();
    expect(secao()).toBe("chat");
    fireEvent.click(tipoDeConsulta());
    await tocar(screen.getByLabelText("Abrir menu de seções"));
    expect(menuAberto()).toBe(true);
    expect(tipoAberto()).toBe(false);
  });

  it("com a lista aberta, fechar outro estado pelo × também fecha a lista", async () => {
    localStorage.setItem("auli.abas", JSON.stringify({ abas: ["rs", "sp"], ativa: "rs" }));
    render(<App />);
    fireEvent.click(tipoDeConsulta());
    await tocar(botaoDeFechar("SEFAZ-SP"));
    expect(tipoAberto()).toBe(false);
    expect(estado()).toBe("SEFAZ-RS");
  });

  it("a lista só fecha depois de o clique terminar", async () => {
    // Fechada durante o clique, no Chromium o Voltar dela desfaz o que o clique escolheu. O jsdom não
    // reproduz essa corrida (não roda microtarefas entre os ouvintes); aqui fica a ordem que a evita.
    render(<App />);
    fireEvent.click(tipoDeConsulta());
    fireEvent.click(document.getElementById("rs-tab-chat")!);
    expect(tipoAberto()).toBe(true);
    await assentar();
    expect(tipoAberto()).toBe(false);
  });

  it("no leitor de um manual, volta à lista dos manuais, e o menu não o fecha", async () => {
    render(<App />);
    irASecao("mcp");
    fireEvent.click(screen.getByRole("button", { name: "Ler o manual do ChatGPT" }));
    const lendo = () => screen.queryByRole("button", { name: "Voltar aos manuais" }) !== null;
    expect(lendo()).toBe(true);
    abrirMenu();
    fireEvent.keyDown(document, { key: "Escape" });
    await assentar();
    expect(lendo()).toBe(true);

    await voltar();
    expect([secao(), lendo()]).toEqual(["mcp", false]);
    await voltar();
    expect(secao()).toBe("chat");
  });

  it("recarregar a página fica no manual que estava aberto", () => {
    history.replaceState({ aba: "rs", "secao.rs": "mcp", "manual.rs": MANUAL_CHATGPT }, "");
    render(<App />);
    expect(screen.getByRole("button", { name: "Voltar aos manuais" })).toBeInTheDocument();
  });

  it("Alt+← é o Voltar do teclado: não troca de seção nem de estado", () => {
    localStorage.setItem("auli.abas", JSON.stringify({ abas: ["rs", "sp"], ativa: "rs" }));
    render(<App />);
    irASecao("faqs");
    const altSeta = { key: "ArrowLeft", altKey: true };
    // `fireEvent` devolve `false` a quem chamou `preventDefault`, o que tiraria a tecla do navegador.
    expect(fireEvent.keyDown(document.getElementById("rs-tab-faqs")!, altSeta)).toBe(true);
    expect(fireEvent.keyDown(faixa().getByRole("tab", { name: "SEFAZ-RS" }), altSeta)).toBe(true);
    expect([estado(), secao()]).toEqual(["SEFAZ-RS", "faqs"]);
  });

  it("no StrictMode, que monta tudo duas vezes, a camada abre e fica aberta", async () => {
    render(
      <StrictMode>
        <App />
      </StrictMode>,
    );
    abrirMenu();
    await assentar();
    expect(menuAberto()).toBe(true);
    await voltar();
    expect(menuAberto()).toBe(false);
    expect(estado()).toBe("SEFAZ-RS");
  });
});
