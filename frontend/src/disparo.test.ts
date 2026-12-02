import { describe, expect, it } from "vitest";
import { Bloco } from "./api";
import { cargaRegistrada, disparaIntervalo, textoProxima } from "./disparo";

describe("qual Exercício do Bloco dispara o Intervalo", () => {
  it("em Bi-set e Super-set, só o segundo Exercício", () => {
    for (const tipo of ["bi_set", "super_set"] as const) {
      expect(disparaIntervalo(tipo, 0, 2)).toBe(false);
      expect(disparaIntervalo(tipo, 1, 2)).toBe(true);
    }
  });

  it("nos outros Blocos, qualquer Exercício", () => {
    expect(disparaIntervalo("meta_de_repeticao", 0, 1)).toBe(true);
    expect(disparaIntervalo("drop_set", 0, 1)).toBe(true);
  });
});

describe("Carga registrada", () => {
  const vazia = { kg: null, repeticoes: null, kg_leve: null, repeticoes_leve: null };

  it("basta a carga, sem esperar as repetições", () => {
    const simples = { comCarga: true, dupla: false };
    expect(cargaRegistrada({ ...vazia, repeticoes: 12 }, simples)).toBe(false);
    expect(cargaRegistrada({ ...vazia, kg: 40 }, simples)).toBe(true);
  });

  it("sem carga, as repetições", () => {
    expect(cargaRegistrada({ ...vazia, repeticoes: 15 }, { comCarga: false, dupla: false })).toBe(true);
  });

  it("com parte leve, a carga leve", () => {
    const dupla = { comCarga: true, dupla: true };
    expect(cargaRegistrada({ ...vazia, kg: 40, repeticoes: 6 }, dupla)).toBe(false);
    expect(cargaRegistrada({ ...vazia, kg: 40, kg_leve: 20 }, dupla)).toBe(true);
  });
});

describe("o que vem depois do Intervalo", () => {
  const bloco = (nome: string, series: number): Bloco => ({
    tipo: "meta_de_repeticao",
    intervalo_seg: 90,
    prescricoes: [
      {
        id: 1,
        series,
        repeticoes: "8",
        estado: "pendente",
        exercicio: { id: nome, nome, video: null, com_carga: true },
        series_feitas: [],
        sugestao: null,
        recorde: null,
      },
    ],
  });
  const blocos = [bloco("Supino reto", 4), bloco("Crucifixo", 3)];

  it("a próxima Série do mesmo Bloco", () => {
    expect(textoProxima(blocos, 0, 2)).toBe("Próxima: Série 3 · Supino reto");
  });

  it("na última Série, o próximo Bloco", () => {
    expect(textoProxima(blocos, 0, 4)).toBe("Próximo Bloco: Crucifixo");
  });

  it("no último Bloco, avisa que acabou", () => {
    expect(textoProxima(blocos, 1, 3)).toBe("Último Bloco do Treino");
  });
});
