import { describe, expect, it } from "vitest";
import { bateRecorde, escalaKg } from "./evolucao";

describe("bater o Recorde pessoal", () => {
  it("só quando a carga passa do recorde", () => {
    expect(bateRecorde(42.5, 40)).toBe(true);
    expect(bateRecorde(40, 40)).toBe(false);
    expect(bateRecorde(35, 40)).toBe(false);
  });

  it("sem carga anterior ou sem carga digitada, não há recorde", () => {
    expect(bateRecorde(40, null)).toBe(false);
    expect(bateRecorde(null, 40)).toBe(false);
  });
});

describe("eixo de kg do gráfico", () => {
  it("arredonda os limites para um passo redondo", () => {
    expect(escalaKg([50, 52.5, 57.5, 60, 62.5])).toEqual({ min: 50, max: 65, marcas: [50, 55, 60, 65] });
    expect(escalaKg([12, 14, 16])).toEqual({ min: 12, max: 16, marcas: [12, 13, 14, 15, 16] });
  });

  it("uma carga só fica no meio, com um passo para cada lado", () => {
    expect(escalaKg([40])).toEqual({ min: 39, max: 41, marcas: [39, 40, 41] });
  });

  it("nunca desce abaixo de zero", () => {
    expect(escalaKg([0, 0]).min).toBe(0);
  });
});
