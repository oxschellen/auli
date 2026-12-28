import { describe, expect, it } from "vitest";
import { system } from "./system";

const cores = system.tokens.allTokens.filter((t) => t.name.startsWith("colors."));

describe("tokens de cor", () => {
  // O tema padrão do Chakra declara `fg`, `border`, `bg.subtle`… com `_light`, e o merge junta as
  // chaves: um `base` nosso fica ao lado do `_light` dele e perde no modo claro, sem erro nenhum.
  it("nenhum token tem `base` e `_light` juntos (o `_light` do Chakra venceria o nosso `base`)", () => {
    const disputados = cores
      .filter((t) => {
        const condicoes = t.extensions.conditions ?? {};
        return "base" in condicoes && "_light" in condicoes;
      })
      .map((t) => t.name);
    expect([...new Set(disputados)]).toEqual([]);
  });
});
