import { describe, it, expect } from "vitest";
import { agruparFontes, comFontesCitadas } from "./fontes";
import type { Fonte } from "../../../api/chat";

const f = (rotulo: string, triagem?: Fonte["triagem"]): Fonte => ({
  rotulo,
  titulo: rotulo,
  link: "",
  triagem,
});

describe("agruparFontes", () => {
  it("separa citadas, consideradas e descartadas, preservando a ordem", () => {
    const fontes = [
      f("Serviço 1", "aplica"),
      f("Serviço 2", "condicional"),
      f("Serviço 3", "descarta"),
      f("FAQ 1"),
      f("FAQ 2", "aplica"),
    ];
    const g = agruparFontes(fontes, new Set(["FAQ 2", "Serviço 1"]));
    expect(g.citadas.map((x) => x.rotulo)).toEqual(["Serviço 1", "FAQ 2"]);
    expect(g.consideradas.map((x) => x.rotulo)).toEqual(["Serviço 2", "FAQ 1"]);
    expect(g.descartadas.map((x) => x.rotulo)).toEqual(["Serviço 3"]);
  });

  it("os acórdãos não são 'considerados': o modelo não os lê", () => {
    const g = agruparFontes(
      [f("Parecer 1"), f("Acórdão TARF 1"), f("Acórdão TAT 2"), f("FAQ 1")],
      new Set(["FAQ 1"]),
    );
    expect(g.acordaos.map((x) => x.rotulo)).toEqual(["Acórdão TARF 1", "Acórdão TAT 2"]);
    expect(g.consideradas.map((x) => x.rotulo)).toEqual(["Parecer 1"]);
  });

  it("citada vence descartada (não deveria acontecer, mas o texto é a verdade do que foi dito)", () => {
    const g = agruparFontes([f("Serviço 1", "descarta")], new Set(["Serviço 1"]));
    expect(g.citadas).toHaveLength(1);
    expect(g.descartadas).toHaveLength(0);
  });
});

describe("comFontesCitadas", () => {
  const fontes: Fonte[] = [
    { rotulo: "Legislação 1", titulo: "Art. 4º", link: "https://l/1" },
    { rotulo: "Legislação 2", titulo: "Art. 12", link: "https://l/2" },
    { rotulo: "Parecer 6", titulo: "PARECER Nº 25091", link: "" },
  ];

  it("acrescenta só as fontes que o texto cita, na ordem da lista", () => {
    expect(comFontesCitadas("Não incide [Parecer 6] [Legislação 1].", fontes)).toBe(
      "Não incide [Parecer 6] [Legislação 1].\n\nFontes citadas:\n" +
        "- Legislação 1: Art. 4º — https://l/1\n- Parecer 6: PARECER Nº 25091",
    );
  });

  it("sem citação, o texto sai como está", () => {
    expect(comFontesCitadas("Não há resposta.", fontes)).toBe("Não há resposta.");
  });
});
