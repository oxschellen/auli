// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import type { ReactNode } from "react";
import { renderHook } from "@testing-library/react";
import { EntityProvider } from "../../../contexto/EntityContext";
import { ENTITIES, getEntity } from "../../../contexto/entities";
import { TIPOS, useTipos } from "./textoDosTipos";

const naAba = (id: string) => {
  const achada = getEntity(id);
  if (!achada) throw new Error(`entidade ${id} fora do registry`);
  // Num `const` próprio: a função de dentro não herda o estreitamento de `achada`.
  const entity = achada;
  function Aba({ children }: { children: ReactNode }) {
    return <EntityProvider entity={entity}>{children}</EntityProvider>;
  }
  return Aba;
};

describe("textos dos tipos de consulta — o tribunal do tipo 3 (D-TAT-4)", () => {
  it('o padrão é o TARF; o rótulo é só "Acórdãos"', () => {
    expect(TIPOS["3"]).toEqual({
      rotulo: "Acórdãos",
      descricao: "Decisões do Tribunal Administrativo de Recursos Fiscais",
      apresentacao: "procura nos acórdãos do Tribunal Administrativo de Recursos Fiscais.",
      placeholder: "Pergunte como o TARF tem decidido…",
      exemplos: [
        "Como o TARF decide sobre multa por falta de emissão de nota fiscal?",
        "Há acórdãos sobre glosa de crédito presumido?",
        "O que o TARF entende sobre decadência no lançamento por homologação?",
      ],
    });
  });

  it("na aba de SC o tipo 3 é o TAT; os outros tipos não mudam", () => {
    const { result } = renderHook(() => useTipos(), { wrapper: naAba("sc") });
    expect(result.current["3"].rotulo).toBe("Acórdãos");
    expect(result.current["3"].descricao).toBe("Decisões do Tribunal Administrativo Tributário");
    expect(result.current["3"].placeholder).toBe("Pergunte como o TAT tem decidido…");
    expect(result.current["2"]).toBe(TIPOS["2"]);
  });

  it("na aba do RS e fora de uma aba, o TARF", () => {
    expect(renderHook(() => useTipos(), { wrapper: naAba("rs") }).result.current["3"]).toEqual(
      TIPOS["3"],
    );
    expect(renderHook(() => useTipos()).result.current).toBe(TIPOS);
  });
});

describe("o texto da Geral", () => {
  it("nomeia as cinco fontes: entidade sem uma delas precisa de texto próprio antes de ligar", () => {
    const fontes = ["legislacao", "consultas", "acordaos", "servicos", "faqs"] as const;
    const incompletas = ENTITIES.filter(
      (e) => e.geral && !fontes.every((c) => e.collections.includes(c)),
    );
    expect(incompletas.map((e) => e.id)).toEqual([]);
  });
});
