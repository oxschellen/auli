// @vitest-environment jsdom
import { describe, it, expect, afterEach } from "vitest";
import { fireEvent, renderWithProvider, screen } from "../../test/render";
import { JurisprudenciaAccordion } from "./JurisprudenciaAccordion";
import type { Documento } from "./jurisprudencia";

const gerar = (n: number): Documento[] =>
  Array.from({ length: n }, (_, i) => ({
    numero: `PARECER Nº ${1000 + i}`,
    assunto: `Assunto ${i}`,
    resumo: `Sinopse do documento ${i}`,
    link: `http://legislacao/${i}`,
  }));

/** Quantas linhas de documento estão no DOM (uma por `aria-expanded`, o cabeçalho clicável). */
const linhasRenderizadas = () => document.querySelectorAll("[aria-expanded]").length;

/** Instala um IntersectionObserver que nunca dispara — simula o navegador antes de qualquer scroll. */
function stubIntersectionObserver() {
  class IOStub {
    observe() {}
    unobserve() {}
    disconnect() {}
  }
  (globalThis as unknown as { IntersectionObserver: unknown }).IntersectionObserver = IOStub;
}

afterEach(() => {
  delete (globalThis as unknown as { IntersectionObserver?: unknown }).IntersectionObserver;
});

describe("JurisprudenciaAccordion — render progressivo", () => {
  it("renderiza só o primeiro lote quando a lista é grande", () => {
    // O acervo do SP são 15,6 mil linhas a ~9 elementos de DOM cada: montar tudo de uma vez trava a
    // thread principal por segundos e a barra de busca não aceita foco. Aqui entram 100 por vez.
    stubIntersectionObserver();
    renderWithProvider(<JurisprudenciaAccordion documentos={gerar(2500)} searchQuery="" />);
    expect(linhasRenderizadas()).toBe(100);
  });

  it("lista menor que o lote entra inteira, sem sentinela", () => {
    stubIntersectionObserver();
    renderWithProvider(<JurisprudenciaAccordion documentos={gerar(30)} searchQuery="" />);
    expect(linhasRenderizadas()).toBe(30);
  });

  it("sem IntersectionObserver, degrada para renderizar tudo (nunca trunca o acervo)", () => {
    // Melhor lento que inacessível: um documento fora do DOM e fora do alcance do scroll seria um
    // documento que o usuário não tem como abrir.
    renderWithProvider(<JurisprudenciaAccordion documentos={gerar(250)} searchQuery="" />);
    expect(linhasRenderizadas()).toBe(250);
  });

  it("o primeiro lote é o começo da lista, na ordem", () => {
    stubIntersectionObserver();
    renderWithProvider(<JurisprudenciaAccordion documentos={gerar(2500)} searchQuery="" />);
    expect(document.body.textContent).toContain("PARECER Nº 1000");
    expect(document.body.textContent).toContain("PARECER Nº 1099");
    expect(document.body.textContent).not.toContain("PARECER Nº 1100");
  });

  it("aberto, o documento leva ao portal por um link com nome próprio", () => {
    renderWithProvider(<JurisprudenciaAccordion documentos={gerar(1)} searchQuery="" />);
    fireEvent.click(screen.getByRole("button", { expanded: false }));
    const link = screen.getByRole("link", { name: "Abrir PARECER Nº 1000 no portal oficial" });
    expect(link).toHaveAttribute("href", "http://legislacao/0");
    expect(link).toHaveAttribute("rel", "noopener noreferrer");
  });

  it("a marca de um CPF ou CNPJ seguida de dois-pontos não some do resumo", () => {
    const resumo = "[CNPJ 1]: remetente";
    renderWithProvider(
      <JurisprudenciaAccordion documentos={[{ ...gerar(1)[0], resumo }]} searchQuery="" />,
    );
    fireEvent.click(screen.getByRole("button", { expanded: false }));
    expect(screen.getByText(resumo)).toBeInTheDocument();
  });
});
