import { describe, expect, it } from "vitest";
import type { Entity } from "../contexto/entities";
import { GRUPOS, SECOES, secoesDe } from "./registro";

/** Uma entidade fictícia, para o teste não depender do que o registry declara hoje. */
const so = (...collections: Entity["collections"]): Entity => ({
  id: "xx",
  name: "SEFAZ-XX",
  uf: "XX",
  state: "Estado XX",
  collections,
  tribunal: { sigla: "TARF", nome: "Tribunal Administrativo de Recursos Fiscais" },
});

describe("registro das seções", () => {
  it("os ids são únicos (ancoram tab- e tabpanel-) e todo grupo usado tem título na sidebar", () => {
    const ids = SECOES.map((s) => s.id);
    expect(new Set(ids).size).toBe(ids.length);
    const grupos = new Set(GRUPOS.map((g) => g.id));
    expect(SECOES.every((s) => grupos.has(s.grupo))).toBe(true);
  });

  it("todas as seções aparecem; as de coleção que a entidade não tem ficam desativadas", () => {
    const secoes = secoesDe(so("servicos"));
    expect(secoes.map((s) => s.id)).toEqual(SECOES.map((s) => s.id));
    const desativadas = secoes.filter((s) => s.disabled).map((s) => s.id);
    expect(desativadas).toEqual(["faqs", "pareceres", "tarf", "legislacao", "notas", "conteudos"]);
  });

  it("a aba dos acórdãos leva a sigla do tribunal da entidade (D-TAT-4)", () => {
    const rotulo = (e: Entity) => secoesDe(e).find((s) => s.id === "tarf")?.label;
    expect(rotulo(so("tarf"))).toBe("Acórdãos TARF");
    const sc = {
      ...so("tarf"),
      tribunal: { sigla: "TAT", nome: "Tribunal Administrativo Tributário" },
    };
    expect(rotulo(sc)).toBe("Acórdãos TAT");
    // As outras seções não mudam de rótulo com o tribunal.
    expect(secoesDe(sc).find((s) => s.id === "pareceres")?.label).toBe("Pareceres");
  });

  it("as seções sem coleção valem para qualquer entidade, mesmo sem coleção nenhuma", () => {
    const sempre = secoesDe(so())
      .filter((s) => !s.disabled)
      .map((s) => s.id);
    expect(sempre).toEqual(SECOES.filter((s) => s.collection === null).map((s) => s.id));
    expect(sempre).toContain("chat");
    expect(sempre).toContain("about");
  });
});
