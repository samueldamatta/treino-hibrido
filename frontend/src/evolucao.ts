// Sem carga anterior não há o que bater: a primeira carga não é destacada.
export function bateRecorde(kg: number | null, recorde: number | null): boolean {
  return kg !== null && recorde !== null && kg > recorde;
}

export function posicoes(kgs: number[]): { x: number; y: number }[] {
  const min = Math.min(...kgs);
  const faixa = Math.max(...kgs) - min;
  return kgs.map((kg, i) => ({
    x: kgs.length === 1 ? 0.5 : i / (kgs.length - 1),
    y: faixa === 0 ? 0.5 : (kg - min) / faixa,
  }));
}
