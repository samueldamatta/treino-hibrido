import { Bloco, Campos, TipoBloco } from "./api";

// Em Bi-set/Super-set a rodada só termina na Série do último Exercício.
export function disparaIntervalo(tipo: TipoBloco, indice: number, total: number): boolean {
  const emRodada = tipo === "bi_set" || tipo === "super_set";
  return !emRodada || indice === total - 1;
}

// A Carga é o último campo da Série: com parte leve, a Carga leve; sem carga, as repetições.
export function cargaRegistrada(c: Campos, { comCarga, dupla }: { comCarga: boolean; dupla: boolean }): boolean {
  const campo: keyof Campos = dupla ? (comCarga ? "kg_leve" : "repeticoes_leve") : comCarga ? "kg" : "repeticoes";
  return c[campo] !== null;
}

// O que vem depois do Intervalo, para não precisar rolar a tela para descobrir.
export function textoProxima(blocos: Bloco[], indice: number, numero: number): string | null {
  const primeira = blocos[indice].prescricoes[0];
  if (numero < (primeira.series ?? 0)) return `Próxima: Série ${numero + 1} · ${primeira.exercicio.nome}`;
  const seguinte = blocos[indice + 1];
  return seguinte ? `Próximo Bloco: ${seguinte.prescricoes[0].exercicio.nome}` : "Último Bloco do Treino";
}
