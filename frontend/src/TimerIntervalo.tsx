import { useEffect, useState } from "react";
import Icone from "./Icone";
import { Timer, ajustar, pausar, restante, retomar } from "./intervalo";

const PASSO_S = 15;

function relogio(s: number): string {
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

// Bipe curto no fim do Intervalo. O navegador pode bloquear o som sem um toque recente: aí fica só a vibração.
function bipe() {
  try {
    const ctx = new AudioContext();
    const osc = ctx.createOscillator();
    const ganho = ctx.createGain();
    osc.frequency.value = 880;
    ganho.gain.setValueAtTime(0.2, ctx.currentTime);
    ganho.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.35);
    osc.connect(ganho).connect(ctx.destination);
    osc.start();
    osc.stop(ctx.currentTime + 0.35);
    osc.onended = () => void ctx.close();
  } catch {
    // Sem áudio disponível.
  }
}

export default function TimerIntervalo({
  timer,
  total,
  proxima,
  onMudar,
}: {
  timer: Timer;
  // Duração do Intervalo em segundos, para a barra de progresso.
  total: number;
  proxima: string | null;
  onMudar: (t: Timer | null) => void;
}) {
  const [, setTique] = useState(0);
  const falta = restante(timer, Date.now());
  const acabou = falta === 0;
  const pausado = timer.pausadoMs !== undefined;

  useEffect(() => {
    if (acabou || pausado) return;
    const id = window.setInterval(() => setTique((n) => n + 1), 250);
    return () => clearInterval(id);
  }, [timer, acabou, pausado]);

  useEffect(() => {
    if (!acabou) return;
    navigator.vibrate?.([300, 150, 300]);
    bipe();
  }, [acabou]);

  const mudar = (f: (t: Timer, agora: number) => Timer) => onMudar(f(timer, Date.now()));

  if (acabou)
    return (
      <div className="th-timer done" role="alert">
        <div>
          <div className="end">Fim do Intervalo</div>
          {proxima && <div className="sub">{proxima}</div>}
        </div>
        <button className="th-btn block" onClick={() => onMudar(null)}>
          Fechar
        </button>
      </div>
    );

  const pct = Math.min(100, Math.round((100 * falta) / Math.max(total, falta, 1)));
  return (
    <div className={`th-timer${pausado ? " paused" : ""}`} role="timer" aria-live="off">
      <div className="row">
        <span className="clock num" aria-label={`${falta} segundos`}>
          {relogio(falta)}
        </span>
        <div className="ctx">
          <span className="th-label">{pausado ? "Intervalo pausado" : "Intervalo"}</span>
          {proxima && <div className="next">{proxima}</div>}
        </div>
      </div>
      <div className="bar">
        <i style={{ width: `${pct}%` }} />
      </div>
      <div className="ctrls">
        <button className="th-btn" onClick={() => mudar((t, a) => ajustar(t, -PASSO_S, a))} aria-label={`Menos ${PASSO_S} segundos`}>
          −{PASSO_S}
        </button>
        <button className="th-btn" onClick={() => mudar((t, a) => ajustar(t, PASSO_S, a))} aria-label={`Mais ${PASSO_S} segundos`}>
          +{PASSO_S}
        </button>
        <button className="th-btn main" onClick={() => mudar(pausado ? retomar : pausar)}>
          <Icone nome={pausado ? "play" : "pausa"} pequeno />
          {pausado ? "Retomar" : "Pausar"}
        </button>
        <button className="th-btn" onClick={() => onMudar(null)}>
          <Icone nome="pular" pequeno />
          Pular
        </button>
      </div>
    </div>
  );
}
