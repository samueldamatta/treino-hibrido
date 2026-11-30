// Sem carga anterior não há o que bater: a primeira carga não é destacada.
export function bateRecorde(kg: number | null, recorde: number | null): boolean {
  return kg !== null && recorde !== null && kg > recorde;
}

const PASSOS = [1, 2.5, 5, 10, 20, 25, 50, 100];

// Eixo de kg do gráfico: limites redondos e no máximo 5 linhas de grade.
export function escalaKg(kgs: number[]): { min: number; max: number; marcas: number[] } {
  const menor = Math.min(...kgs);
  const maior = Math.max(...kgs);
  const passo = PASSOS.find((p) => Math.ceil(maior / p) - Math.floor(menor / p) <= 4) ?? PASSOS[PASSOS.length - 1];
  let min = Math.floor(menor / passo) * passo;
  let max = Math.ceil(maior / passo) * passo;
  // Uma carga só (ou todas iguais) fica no meio do gráfico.
  if (min === max) (min -= passo), (max += passo);
  min = Math.max(0, min);
  const marcas: number[] = [];
  for (let m = min; m <= max + 1e-9; m += passo) marcas.push(Math.round(m * 100) / 100);
  return { min, max, marcas };
}
