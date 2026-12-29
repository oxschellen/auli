// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from "vitest";
import { ErrorBoundary } from "./ErrorBoundary";
import { fireEvent, renderWithProvider, screen } from "../test/render";

const Quebra = () => {
  throw new Error("quebrou");
};

describe("ErrorBoundary", () => {
  afterEach(() => vi.restoreAllMocks());

  it("Recarregar não volta à tela que quebrou", () => {
    // O erro que o React relata no console.
    vi.spyOn(console, "error").mockImplementation(() => {});
    history.replaceState({ aba: "rs", "secao.rs": "faqs" }, "");
    renderWithProvider(
      <ErrorBoundary>
        <Quebra />
      </ErrorBoundary>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Recarregar" }));
    expect(history.state).toBeNull();
  });
});
