import { describe, expect, it } from "vitest";
import { bateRecorde, posicoes } from "./evolucao";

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

describe("posição dos pontos no gráfico (0 a 1, y para cima)", () => {
  it("espalha as Semanas na horizontal e a carga entre a menor e a maior", () => {
    expect(posicoes([30, 40, 35])).toEqual([
      { x: 0, y: 0 },
      { x: 0.5, y: 1 },
      { x: 1, y: 0.5 },
    ]);
  });

  it("uma Semana só, ou a mesma carga em todas, fica no meio", () => {
    expect(posicoes([40])).toEqual([{ x: 0.5, y: 0.5 }]);
    expect(posicoes([40, 40])).toEqual([
      { x: 0, y: 0.5 },
      { x: 1, y: 0.5 },
    ]);
  });
});
