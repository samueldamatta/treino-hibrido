import { useEffect, useState } from "react";
import { Timer, ajustar, pausar, restante, retomar } from "./intervalo";

const PASSO_S = 15;
const AVISO_MS = 5000;

function relogio(s: number): string {
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

export default function TimerIntervalo({ timer, onMudar }: { timer: Timer | null; onMudar: (t: Timer | null) => void }) {
  const [, setTique] = useState(0);
  const agora = Date.now();
  const falta = timer ? restante(timer, agora) : 0;
  const acabou = timer !== null && falta === 0;

  useEffect(() => {
    if (!timer || acabou) return;
    const id = window.setInterval(() => setTique((n) => n + 1), 250);
    return () => clearInterval(id);
  }, [timer, acabou]);

  useEffect(() => {
    if (!acabou) return;
    navigator.vibrate?.([300, 150, 300]);
    const id = window.setTimeout(() => onMudar(null), AVISO_MS);
    return () => clearTimeout(id);
  }, [acabou, onMudar]);

  if (!timer) return null;
  const pausado = timer.pausadoMs !== undefined;
  const mudar = (f: (t: Timer, agora: number) => Timer) => onMudar(f(timer, Date.now()));

  return (
    <div className={`timer ${acabou ? "acabou" : ""}`} role="timer" aria-live={acabou ? "assertive" : "off"}>
      {acabou ? (
        <span className="tempo">Fim do Intervalo</span>
      ) : (
        <>
          <button onClick={() => mudar((t, a) => ajustar(t, -PASSO_S, a))} aria-label="Menos 15 segundos">
            −15
          </button>
          <span className="tempo">{relogio(falta)}</span>
          <button onClick={() => mudar((t, a) => ajustar(t, PASSO_S, a))} aria-label="Mais 15 segundos">
            +15
          </button>
          <button onClick={() => mudar(pausado ? retomar : pausar)}>{pausado ? "Retomar" : "Pausar"}</button>
        </>
      )}
      <button onClick={() => onMudar(null)}>{acabou ? "Fechar" : "Pular"}</button>
    </div>
  );
}
