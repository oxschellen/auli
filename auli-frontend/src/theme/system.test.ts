import { describe, expect, it } from "vitest";
import { system } from "./system";

type Modo = "_light" | "_dark";

/** O hex de um token num modo, seguindo as referências (`{colors.ink}`) até o primitivo. */
const hex = (nome: string, modo: Modo): string => {
  const token = system.tokens.getByName(`colors.${nome}`);
  const valor: string = token?.extensions.conditions?.[modo] ?? token?.originalValue;
  return valor.startsWith("{") ? hex(valor.slice("{colors.".length, -1), modo) : valor;
};

/** Luminância relativa e razão de contraste da WCAG 2.x. */
const luminancia = (cor: string) => {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(cor.slice(i, i + 2), 16) / 255)
    .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const contraste = (a: string, b: string) => {
  const [claro, escuro] = [luminancia(a), luminancia(b)].sort((x, y) => y - x);
  return (claro + 0.05) / (escuro + 0.05);
};

describe("tokens de cor", () => {
  // O tema padrão do Chakra declara `fg`, `border`, `bg.subtle`… com `_light`, e o merge junta as
  // chaves: um `base` nosso fica ao lado do `_light` dele e perde no modo claro, sem erro nenhum.
  it("nenhum token tem `base` e `_light` juntos (o `_light` do Chakra venceria o nosso `base`)", () => {
    const disputados = system.tokens.allTokens
      .filter((t) => {
        const condicoes = t.extensions.conditions ?? {};
        return t.name.startsWith("colors.") && "base" in condicoes && "_light" in condicoes;
      })
      .map((t) => t.name);
    expect([...new Set(disputados)]).toEqual([]);
  });

  // [cor, fundo, mínimo]: os pares que o app usa de fato. Texto pede 4,5:1 (WCAG 1.4.3); desenho
  // que informa, 3:1 (1.4.11).
  const PARES: [string, string, number][] = [
    ["fg", "bg.app", 4.5],
    ["fg", "bubble.user", 4.5],
    ["fg.muted", "bg.app", 4.5],
    ["fg.muted", "bg.canvas", 4.5],
    ["fg.muted", "bg.subtle", 4.5],
    ["fg.muted", "bg.resumo", 4.5],
    ["accent", "bg.app", 4.5],
    ["accent", "bg.canvas", 4.5],
    ["accent", "bg.resumo", 4.5],
    ["accent.fg", "accent", 4.5],
    ["accent.fg", "accent.strong", 4.5],
    ["accent.strong", "bg.resumo", 4.5],
    ["accent.strong", "bg.navActive", 4.5],
    ["fg.mapLabel", "bg.mapActiveHover", 4.5],
    ["bg.mapActive", "bg.canvas", 3],
    ["fg.marca", "bg.canvas", 3],
  ];

  it.each(PARES)("%s sobre %s passa de %d:1 nos dois modos", (cor, fundo, minimo) => {
    for (const modo of ["_light", "_dark"] as const) {
      expect(contraste(hex(cor, modo), hex(fundo, modo)), modo).toBeGreaterThanOrEqual(minimo);
    }
  });
});
