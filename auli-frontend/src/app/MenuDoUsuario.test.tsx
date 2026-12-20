// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";
import axios from "axios";
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { esquecerCodigo, guardarCodigo } from "../contexto/usuario";
import { renderWithProvider } from "../test/render";
import { MenuDoUsuario } from "./MenuDoUsuario";

vi.mock("axios", () => ({ default: { post: vi.fn(), isCancel: vi.fn(() => false) } }));
const post = vi.mocked(axios.post);

const icone = () => screen.getByRole("button", { name: /abrir o menu de ingresso/ });
const abrir = (item: string) => {
  fireEvent.click(icone());
  fireEvent.click(screen.getByRole("button", { name: item }));
  return within(screen.getByRole("dialog"));
};
const digitar = (texto: string) =>
  fireEvent.change(screen.getByRole("textbox"), { target: { value: texto } });

beforeEach(() => {
  post.mockReset().mockResolvedValue({ data: { ok: true } });
  act(() => esquecerCodigo());
});

describe("MenuDoUsuario", () => {
  it("cria o código: avisa que não há recuperação, normaliza e guarda", async () => {
    renderWithProvider(<MenuDoUsuario entityId="rs" />);
    expect(icone()).toHaveAccessibleName(/Usuário padrão/);
    const tela = abrir("Criar meu código");
    expect(tela.getByText(/não há como recuperá-lo/)).toBeInTheDocument();

    digitar("MeuCodigo10");
    fireEvent.click(tela.getByRole("button", { name: "Criar meu código" }));
    await waitFor(() => expect(localStorage.getItem("auli.codigo")).toBe("meucodigo10"));
    expect(post.mock.calls[0][0]).toMatch(/\/v1\/usuario\/criar$/);
    expect(post.mock.calls[0][1]).toStrictEqual({ codigo: "meucodigo10", entity: "rs" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(icone()).toHaveAccessibleName(/Usuário com código/);
  });

  it("só aceita de 10 a 12 letras sem acento e números", () => {
    renderWithProvider(<MenuDoUsuario entityId="rs" />);
    const botao = abrir("Criar meu código").getByRole("button", { name: "Criar meu código" });
    for (const ruim of ["", "curto1234", "1234567890123", "com espaco1", "codigoação1"]) {
      digitar(ruim);
      expect(botao, ruim).toBeDisabled();
    }
    // Os óbvios entram (D-USR-7).
    for (const bom of ["1234567890", "123456789012"]) {
      digitar(bom);
      expect(botao, bom).toBeEnabled();
    }
  });

  it("código recusado: mostra o motivo do servidor e não guarda nada", async () => {
    post.mockRejectedValue({ response: { data: { error: "Escolha outro código." } } });
    renderWithProvider(<MenuDoUsuario entityId="rs" />);
    const tela = abrir("Criar meu código");
    digitar("1234567890");
    fireEvent.click(tela.getByRole("button", { name: "Criar meu código" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Escolha outro código.");
    expect(localStorage.getItem("auli.codigo")).toBeNull();
    expect(screen.getByRole("textbox")).toHaveValue("1234567890");
  });

  it("quem já tem código entra por outra rota, sem criar", async () => {
    renderWithProvider(<MenuDoUsuario entityId="rs" />);
    const tela = abrir("Já tenho código");
    digitar("1234567890");
    fireEvent.click(tela.getByRole("button", { name: "Entrar" }));
    await waitFor(() => expect(localStorage.getItem("auli.codigo")).toBe("1234567890"));
    expect(post.mock.calls[0][0]).toMatch(/\/v1\/usuario\/entrar$/);
  });

  it("com código, o menu só tem Sair, que o apaga do navegador", () => {
    act(() => guardarCodigo("1234567890"));
    renderWithProvider(<MenuDoUsuario entityId="rs" />);
    fireEvent.click(icone());
    expect(within(screen.getByRole("dialog")).getAllByRole("button")).toHaveLength(1);
    fireEvent.click(screen.getByRole("button", { name: "Sair" }));
    expect(localStorage.getItem("auli.codigo")).toBeNull();
    expect(icone()).toHaveAccessibleName(/Usuário padrão/);
  });
});
