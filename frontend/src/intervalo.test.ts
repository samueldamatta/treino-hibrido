import { describe, expect, it } from "vitest";
import { ajustar, iniciar, pausar, restante, retomar } from "./intervalo";

describe("timer de Intervalo", () => {
  it("conta o Intervalo a partir do início", () => {
    const t = iniciar(90, 1_000);
    expect(restante(t, 1_000)).toBe(90);
    expect(restante(t, 31_000)).toBe(60);
  });

  it("ajusta ±15 s sem passar de zero", () => {
    const t = iniciar(90, 0);
    expect(restante(ajustar(t, 15, 0), 0)).toBe(105);
    expect(restante(ajustar(t, -15, 0), 0)).toBe(75);
    expect(restante(ajustar(t, -15, 80_000), 80_000)).toBe(0);
    expect(restante(ajustar(ajustar(t, -15, 80_000), 15, 80_000), 80_000)).toBe(15);
  });

  it("pausado não corre e retoma de onde parou", () => {
    const pausado = pausar(iniciar(90, 0), 30_000);
    expect(restante(pausado, 500_000)).toBe(60);
    const retomado = retomar(pausado, 500_000);
    expect(restante(retomado, 510_000)).toBe(50);
  });

  it("ajusta também com o timer pausado", () => {
    const pausado = pausar(iniciar(90, 0), 30_000);
    expect(restante(ajustar(pausado, 15, 99_000), 99_000)).toBe(75);
  });
});
