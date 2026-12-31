import { describe, it, expect } from "vitest";
import { ancora, marcarCitacoes, rotuloDoHref, rotulosCitados } from "./citacoes";

const FONTES = [
  "Legislação 1",
  "Legislação 2",
  "Parecer 6",
  "Acórdão TARF 1",
  "Serviço 1",
  "Serviço 2",
  "FAQ 4",
];

describe("citações", () => {
  it("vira link para a âncora da fonte, com o rótulo da lista", () => {
    expect(marcarCitacoes("Use a GA [Serviço 1] e veja [FAQ 4].", FONTES)).toBe(
      "Use a GA [Serviço 1](#fonte-servico-1) e veja [FAQ 4](#fonte-faq-4).",
    );
    expect(marcarCitacoes("[Servico 2]", FONTES)).toBe("[Serviço 2](#fonte-servico-2)");
  });

  it("vale para o rótulo de qualquer fonte, o tribunal incluído", () => {
    expect(marcarCitacoes("[Parecer 6] [Acórdão TARF 1]", FONTES)).toBe(
      "[Parecer 6](#fonte-parecer-6) [Acórdão TARF 1](#fonte-acordao-tarf-1)",
    );
    expect(marcarCitacoes("[Acórdão TAT 3]", ["Acórdão TAT 3"])).toBe(
      "[Acórdão TAT 3](#fonte-acordao-tat-3)",
    );
  });

  it("aceita o espaço estreito e o caractere invisível que o modelo às vezes escreve", () => {
    expect(marcarCitacoes("[Legislação\u202f1]", FONTES)).toBe(
      "[Legislação 1](#fonte-legislacao-1)",
    );
    expect(marcarCitacoes("[\u200bFAQ\u202f4]", FONTES)).toBe("[FAQ 4](#fonte-faq-4)");
  });

  it("várias fontes num colchete só viram um link cada", () => {
    const links = "[Serviço 2](#fonte-servico-2) [FAQ 4](#fonte-faq-4)";
    expect(marcarCitacoes("[Serviço 2, FAQ 4]", FONTES)).toBe(links);
    expect(marcarCitacoes("[Serviço 2 e FAQ 4]", FONTES)).toBe(links);
  });

  it("não mexe em link que o modelo já escreveu nem em colchete que não é fonte", () => {
    const md = "[Serviço 1](https://portal/x), [nota], [CPF 1], [Serviço 9] e [Serviço 2, nota]";
    expect(marcarCitacoes(md, FONTES)).toBe(md);
  });

  it("âncora e href fazem o caminho de ida e volta", () => {
    expect(ancora("Serviço 12")).toBe("fonte-servico-12");
    expect(rotuloDoHref("#fonte-acordao-tarf-1", FONTES)).toBe("Acórdão TARF 1");
    expect(rotuloDoHref("#fonte-faq-9", FONTES)).toBeNull();
    expect(rotuloDoHref("https://portal", FONTES)).toBeNull();
    expect(rotuloDoHref(undefined, FONTES)).toBeNull();
  });

  it("lista os rótulos citados, sem repetição", () => {
    const md = "[Serviço 1] [FAQ 4] [Serviço 1] [CPF 1] [Legislação 1, Legislação 2]";
    expect([...rotulosCitados(md, FONTES)]).toEqual([
      "Serviço 1",
      "FAQ 4",
      "Legislação 1",
      "Legislação 2",
    ]);
  });
});
