// @vitest-environment jsdom
import { describe, it, expect, vi } from "vitest";
import { SWRConfig } from "swr";
import { renderWithProvider, screen } from "../test/render";
import { EntityProvider } from "../contexto/EntityContext";
import { getEntity } from "../contexto/entities";
import { AtualizadoEm, dataBr } from "./AtualizadoEm";

const jsonFetcher = vi.hoisted(() => vi.fn());
vi.mock("../api/estaticos", async (orig) => ({
  ...(await orig<typeof import("../api/estaticos")>()),
  jsonFetcher,
}));

/** Cache do SWR novo por render: sem isso, um teste herdaria o arquivo do anterior. */
function renderiza(colecao: "pareceres" | "faqs") {
  const rs = getEntity("rs");
  if (!rs) throw new Error("rs fora do registry");
  return renderWithProvider(
    <SWRConfig value={{ provider: () => new Map() }}>
      <EntityProvider entity={rs}>
        <span data-testid="linha">
          387 pareceres
          <AtualizadoEm colecao={colecao} />
        </span>
      </EntityProvider>
    </SWRConfig>,
  );
}

describe("AtualizadoEm", () => {
  it("põe a data da coleção depois da contagem, lida do arquivo da UF", async () => {
    jsonFetcher.mockResolvedValue({ pareceres: "2026-12-05", faqs: "2026-12-06" });
    renderiza("pareceres");
    expect(await screen.findByText(/atualizado em 05\/12\/2026/)).toBeInTheDocument();
    expect(screen.getByTestId("linha")).toHaveTextContent(
      "387 pareceres · atualizado em 05/12/2026",
    );
    expect(jsonFetcher.mock.calls[0][0]).toMatch(/^\/rs\/rs-atualizacoes\.json/);
  });

  it("sem data para a coleção, ou sem o arquivo, a contagem fica sozinha", async () => {
    jsonFetcher.mockResolvedValue({ faqs: "2026-12-06" });
    renderiza("pareceres");
    await vi.waitFor(() => expect(jsonFetcher).toHaveBeenCalled());
    expect(screen.getByTestId("linha")).toHaveTextContent(/^387 pareceres$/);

    jsonFetcher.mockReset();
    jsonFetcher.mockRejectedValue(new Error("Resposta inválida (esperado JSON)"));
    renderiza("faqs");
    await vi.waitFor(() => expect(jsonFetcher).toHaveBeenCalled());
    expect(screen.getAllByTestId("linha").at(-1)).toHaveTextContent(/^387 pareceres$/);
  });

  it("dataBr converte sem fuso e recusa o que não é AAAA-MM-DD", () => {
    expect(dataBr("2026-12-05")).toBe("05/12/2026");
    expect(dataBr("2026-01-01")).toBe("01/01/2026");
    expect(dataBr("05/12/2026")).toBeNull();
    expect(dataBr("2026-12-05T18:34:40Z")).toBeNull();
  });
});
