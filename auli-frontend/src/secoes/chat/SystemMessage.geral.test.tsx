// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, screen } from "@testing-library/react";
import { renderWithProvider } from "../../test/render";
import { SystemMessage } from "./SystemMessage";
import type { Fonte } from "../../api/chat";

/** A resposta da consulta Geral (tipo "5"): duas versões num texto só, e fontes de cinco coleções. */
const fontes: Fonte[] = [
  { rotulo: "Legislação 1", titulo: "RICMS, Livro I · Art. 4º, § 2º", link: "https://l/1" },
  { rotulo: "Parecer 6", titulo: "PARECER Nº 25091", link: "https://p/6" },
  {
    rotulo: "Acórdão TARF 1",
    titulo: "153/25",
    link: "https://a/1",
    detalhe: "ACORDAM em negar provimento.",
  },
];
const resposta = [
  "**Resposta simplificada**",
  "Não incide ICMS [Legislação 1].",
  "",
  "**Resposta completa**",
  "**Como a Receita interpreta**",
  "A opção vale para todo o país [Parecer 6].",
].join("\n");

const copiado = vi.fn(() => Promise.resolve());
beforeEach(() => {
  copiado.mockClear();
  vi.stubGlobal("navigator", { ...navigator, clipboard: { writeText: copiado } });
});

const montar = (messageText: string, tipo: "1" | "5" = "5") =>
  renderWithProvider(
    <SystemMessage id="m" messageText={messageText} tipo={tipo} fontes={fontes} />,
  );

describe("resposta da consulta Geral", () => {
  it("a simplificada à vista, a completa atrás do botão", () => {
    montar(resposta);
    expect(screen.getByRole("region", { name: "Resposta simplificada" })).toHaveTextContent(
      "Não incide ICMS",
    );
    expect(screen.queryByText(/A opção vale para todo o país/)).toBeNull();
    const botao = screen.getByRole("button", { name: "Ver resposta completa" });
    expect(botao).toHaveAttribute("aria-expanded", "false");
    fireEvent.click(botao);
    expect(screen.getByText(/A opção vale para todo o país/)).toBeInTheDocument();
    expect(botao).toHaveAttribute("aria-expanded", "true");
    expect(botao).toHaveTextContent("Recolher resposta completa");
  });

  it("o título de um bloco da completa não cola no texto de baixo", () => {
    montar(resposta);
    fireEvent.click(screen.getByRole("button", { name: "Ver resposta completa" }));
    expect(screen.getByText("Como a Receita interpreta").closest("p")!.textContent).toBe(
      "Como a Receita interpreta",
    );
  });

  it("citação de qualquer uma das fontes vira selo, e a citada só na completa já aparece na lista", () => {
    montar(resposta);
    expect(
      screen.getByRole("button", {
        name: "Legislação 1: RICMS, Livro I · Art. 4º, § 2º. Ver nas fontes",
      }),
    ).toBeInTheDocument();
    expect(screen.getByText("PARECER Nº 25091").closest("a")).toHaveAttribute(
      "href",
      "https://p/6",
    );
    expect(
      screen.getByRole("button", { name: "1 acórdão, com a decisão do tribunal" }),
    ).toBeInTheDocument();
  });

  it("cada botão copia a sua versão, com as fontes que ELA cita", () => {
    montar(resposta);
    fireEvent.click(screen.getByRole("button", { name: /^Copiar a resposta simplificada/ }));
    expect(copiado).toHaveBeenLastCalledWith(
      "Não incide ICMS [Legislação 1].\n\nFontes citadas:\n" +
        "- Legislação 1: RICMS, Livro I · Art. 4º, § 2º — https://l/1",
    );
    fireEvent.click(screen.getByRole("button", { name: /^Copiar a resposta completa/ }));
    expect(copiado).toHaveBeenLastCalledWith(
      "**Como a Receita interpreta**\nA opção vale para todo o país [Parecer 6].\n\n" +
        "Fontes citadas:\n- Parecer 6: PARECER Nº 25091 — https://p/6",
    );
  });

  it("só com a simplificada (nada nas fontes): sem botão da completa e um copiar só", () => {
    montar("**Resposta simplificada**\nNão há resposta nas fontes disponíveis.");
    expect(screen.queryByRole("button", { name: /resposta completa/ })).toBeNull();
    expect(screen.getAllByRole("button", { name: /^Copiar/ })).toHaveLength(1);
  });

  it("só com a completa: ela aparece aberta, sem nada escondido", () => {
    montar("**Resposta completa**\nA opção vale para todo o país [Parecer 6].");
    expect(screen.getByRole("region", { name: "Resposta completa" })).toHaveTextContent(
      "A opção vale para todo o país",
    );
  });

  it("o aviso de demora do servidor sai como texto, com a lista de fontes aberta", () => {
    montar("A redação demorou mais que o esperado. As fontes encontradas estão na lista abaixo.");
    expect(screen.getByText(/A redação demorou/)).toBeInTheDocument();
    expect(screen.getByText("PARECER Nº 25091")).toBeInTheDocument();
  });

  it("nos outros tipos nada muda: Resumo e Detalhes à vista, um copiar só", () => {
    montar("**Resumo**\nUse a GA.\n\n**Detalhes**\n- item", "1");
    expect(screen.getByRole("region", { name: "Resumo" })).toBeInTheDocument();
    expect(screen.getByRole("region", { name: "Detalhes" })).toHaveTextContent("item");
    expect(screen.getAllByRole("button", { name: /^Copiar/ })).toHaveLength(1);
  });
});
