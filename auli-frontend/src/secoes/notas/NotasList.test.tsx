// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";
import axios from "axios";
import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { SWRConfig } from "swr";
import type { Nota } from "../../api/usuario";
import { EntityProvider } from "../../contexto/EntityContext";
import { getEntity } from "../../contexto/entities";
import { guardarCodigo } from "../../contexto/usuario";
import { renderWithProvider } from "../../test/render";
import { NotasList } from "./NotasList";

vi.mock("axios", () => ({ default: { post: vi.fn(), isCancel: vi.fn(() => false) } }));
const post = vi.mocked(axios.post);

const CODIGO = "1234567890";
const nota = (id: string, pergunta: string, resposta: string): Nota => ({
  id,
  pergunta,
  resposta,
  em: "2026-12-19",
});
const DUAS = [
  nota("n2", "Como reativar o parcelamento?", "Peça em até 30 dias."),
  nota("n1", "Isenção de IPVA", "Só com laudo."),
];

/** O servidor de mentira: cada rota responde com a sua lista (ou lança). */
const servidor = (rotas: Record<string, Nota[] | Error>) =>
  post.mockImplementation(async (url) => {
    const r = rotas[String(url).split("/").pop()!];
    if (r instanceof Error) throw { response: { data: { error: r.message } } };
    return { data: { notas: r } };
  });
const chamadas = (rota: string) =>
  post.mock.calls.filter(([url]) => String(url).endsWith(`/notas/${rota}`)).map(([, c]) => c);

const montar = () =>
  renderWithProvider(
    <SWRConfig value={{ provider: () => new Map() }}>
      <EntityProvider entity={getEntity("rs")!}>
        <NotasList />
      </EntityProvider>
    </SWRConfig>,
  );
const escrever = (campo: string, texto: string) =>
  fireEvent.change(screen.getByRole("textbox", { name: campo }), { target: { value: texto } });

beforeEach(() => {
  post.mockReset();
  act(() => guardarCodigo(CODIGO));
});

describe("Minhas Notas", () => {
  it("lista as notas do usuário neste estado", async () => {
    servidor({ listar: DUAS });
    montar();
    expect(await screen.findByText("Isenção de IPVA")).toBeInTheDocument();
    expect(screen.getByText(/2 notas em SEFAZ-RS/)).toBeInTheDocument();
    expect(chamadas("listar")).toStrictEqual([{ codigo: CODIGO, entity: "rs" }]);
  });

  it("cria uma nota pelo formulário e mostra a lista que o servidor devolveu", async () => {
    servidor({ listar: [], salvar: [DUAS[1]] });
    montar();
    fireEvent.click(await screen.findByRole("button", { name: "Nova nota" }));
    expect(screen.getByText("Não inclua dados de contribuintes.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Salvar" })).toBeDisabled();
    escrever("Pergunta", "Isenção de IPVA");
    escrever("Resposta", "Só com laudo.");
    fireEvent.click(screen.getByRole("button", { name: "Salvar" }));
    expect(await screen.findByText("Isenção de IPVA")).toBeInTheDocument();
    expect(screen.queryByRole("form")).toBeNull();
    expect(chamadas("salvar")).toStrictEqual([
      { codigo: CODIGO, entity: "rs", pergunta: "Isenção de IPVA", resposta: "Só com laudo." },
    ]);
  });

  it("se salvar falhar, o texto fica no formulário", async () => {
    servidor({ listar: [], salvar: new Error("Falhou.") });
    montar();
    fireEvent.click(await screen.findByRole("button", { name: "Nova nota" }));
    escrever("Pergunta", "P");
    escrever("Resposta", "Texto longo que não pode sumir");
    fireEvent.click(screen.getByRole("button", { name: "Salvar" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Falhou.");
    expect(screen.getByRole("textbox", { name: "Resposta" })).toHaveValue(
      "Texto longo que não pode sumir",
    );
  });

  it("editar manda o id da nota", async () => {
    servidor({ listar: DUAS, salvar: DUAS });
    montar();
    await screen.findByText("Isenção de IPVA");
    fireEvent.click(screen.getAllByRole("button", { name: "Editar a nota" })[1]);
    expect(screen.getByRole("textbox", { name: "Resposta" })).toHaveValue("Só com laudo.");
    escrever("Resposta", "Com laudo do ano.");
    fireEvent.click(screen.getByRole("button", { name: "Salvar" }));
    await waitFor(() =>
      expect(chamadas("salvar")).toStrictEqual([
        {
          codigo: CODIGO,
          entity: "rs",
          id: "n1",
          pergunta: "Isenção de IPVA",
          resposta: "Com laudo do ano.",
        },
      ]),
    );
  });

  it("apagar só depois de confirmar", async () => {
    servidor({ listar: DUAS, apagar: [DUAS[0]] });
    const confirmar = vi.spyOn(window, "confirm").mockReturnValue(false);
    montar();
    await screen.findByText("Isenção de IPVA");
    const apagar = () =>
      fireEvent.click(screen.getAllByRole("button", { name: "Apagar a nota" })[1]);
    apagar();
    expect(chamadas("apagar")).toHaveLength(0);
    confirmar.mockReturnValue(true);
    apagar();
    await waitFor(() => expect(screen.queryByText("Isenção de IPVA")).toBeNull());
    expect(chamadas("apagar")).toStrictEqual([{ codigo: CODIGO, entity: "rs", id: "n1" }]);
  });

  it("a busca olha a pergunta e a resposta, sem acento", async () => {
    servidor({ listar: DUAS });
    montar();
    await screen.findByText("Isenção de IPVA");
    fireEvent.change(screen.getByPlaceholderText("Pesquisar nas minhas notas..."), {
      target: { value: "isencao laudo" },
    });
    await waitFor(() => expect(screen.getByText(/1 de 2 notas/)).toBeInTheDocument());
    expect(screen.queryByText(/parcelamento/)).toBeNull();
  });
});
