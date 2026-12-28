// @vitest-environment jsdom
import { describe, it, expect, vi } from "vitest";
import { fireEvent, screen, waitFor } from "@testing-library/react";
import { renderWithProvider } from "../test/render";
import { ColorModeButton } from "./color-mode";

describe("ColorModeProvider", () => {
  // Vem primeiro no arquivo: o React dá este aviso uma vez só, no primeiro `<script>` que encontra.
  it("não faz o React avisar do <script> que o next-themes desenha", () => {
    const erro = vi.spyOn(console, "error").mockImplementation(() => {});
    renderWithProvider(<ColorModeButton />);
    expect(erro).not.toHaveBeenCalled();
    erro.mockRestore();
  });
});

describe("ColorModeButton", () => {
  it("é um <button type=button> com rótulo, e alterna o tema da página ao clicar", async () => {
    renderWithProvider(<ColorModeButton />);
    const botao = screen.getByRole("button", { name: /Ativar modo/ });
    // `type="button"`: dentro de um <form>, um <button> sem tipo enviaria o formulário.
    expect(botao.tagName).toBe("BUTTON");
    expect(botao).toHaveAttribute("type", "button");

    const escuroAntes = document.documentElement.classList.contains("dark");
    fireEvent.click(botao);
    await waitFor(() =>
      expect(document.documentElement.classList.contains("dark")).toBe(!escuroAntes),
    );
  });
});
