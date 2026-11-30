import { Campos, TipoBloco } from "./api";

// Em Bi-set/Super-set a rodada só termina na Série do último Exercício.
export function disparaIntervalo(tipo: TipoBloco, indice: number, total: number): boolean {
  const emRodada = tipo === "bi_set" || tipo === "super_set";
  return !emRodada || indice === total - 1;
}

export function serieCompleta(c: Campos, { comCarga, dupla }: { comCarga: boolean; dupla: boolean }): boolean {
  const pedidos: (keyof Campos)[] = ["repeticoes"];
  if (comCarga) pedidos.push("kg");
  if (dupla) pedidos.push("repeticoes_leve");
  if (dupla && comCarga) pedidos.push("kg_leve");
  return pedidos.every((campo) => c[campo] !== null);
}
