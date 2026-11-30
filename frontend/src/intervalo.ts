// Correndo guarda o instante do fim (não um contador), para seguir certo com a tela em segundo plano.
export type Timer = { fim: number; pausadoMs?: undefined } | { pausadoMs: number; fim?: undefined };

const faltaMs = (t: Timer, agora: number) => Math.max(0, t.pausadoMs ?? t.fim! - agora);

export function iniciar(segundos: number, agora: number): Timer {
  return { fim: agora + segundos * 1000 };
}

export function restante(t: Timer, agora: number): number {
  return Math.ceil(faltaMs(t, agora) / 1000);
}

export function ajustar(t: Timer, segundos: number, agora: number): Timer {
  const ms = Math.max(0, faltaMs(t, agora) + segundos * 1000);
  return t.pausadoMs !== undefined ? { pausadoMs: ms } : { fim: agora + ms };
}

export function pausar(t: Timer, agora: number): Timer {
  return { pausadoMs: faltaMs(t, agora) };
}

export function retomar(t: Timer, agora: number): Timer {
  return { fim: agora + faltaMs(t, agora) };
}
