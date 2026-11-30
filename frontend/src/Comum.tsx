import { ReactNode, useEffect, useRef } from "react";
import { ETAPAS, Etapa, Semana } from "./api";
import jacareBranco from "./assets/jacare-branco.png";
import jacareEscuro from "./assets/jacare-escuro.png";
import Icone from "./Icone";
import { Tema } from "./tema";

export function Jacare({ tema, className }: { tema: Tema; className?: string }) {
  return <img src={tema === "dark" ? jacareBranco : jacareEscuro} alt="" className={className} />;
}

export function Topo({ tema, onTrocarTema }: { tema: Tema; onTrocarTema: () => void }) {
  return (
    <header className="topo">
      <a className="marca" href="#/">
        <Jacare tema={tema} />
        <span>Treino Híbrido</span>
      </a>
      <button
        className="th-btn icon"
        onClick={onTrocarTema}
        aria-label={tema === "dark" ? "Usar tema claro" : "Usar tema escuro"}
      >
        <Icone nome={tema === "dark" ? "sol" : "lua"} />
      </button>
    </header>
  );
}

export function Progresso({ rotulo, feitos, total }: { rotulo: string; feitos: number; total: number }) {
  const pct = total === 0 ? 0 : Math.round((100 * feitos) / total);
  return (
    <div className="progresso">
      <div className="linha">
        <span className="th-label">{rotulo}</span>
        <span className="conta">
          {feitos} de {total}
        </span>
      </div>
      <div className="trilho" role="progressbar" aria-label={rotulo} aria-valuemin={0} aria-valuemax={total} aria-valuenow={feitos}>
        <i style={{ width: `${pct}%` }} />
      </div>
    </div>
  );
}

const ORDEM_ETAPAS: Etapa[] = ["base", "consolidacao", "alvo"];

export function SeletorSemanas({ semanas, atual, vertical }: { semanas: Semana[]; atual: number; vertical?: boolean }) {
  const ref = useRef<HTMLElement>(null);
  // No celular a faixa rola na horizontal: abre já mostrando a Semana aberta.
  useEffect(() => {
    if (vertical) return;
    const chip = ref.current?.querySelector<HTMLElement>('[aria-current="page"]');
    if (chip && ref.current) ref.current.scrollLeft = chip.offsetLeft - ref.current.clientWidth / 2 + chip.clientWidth / 2;
  }, [atual, vertical]);

  return (
    <nav ref={ref} className={`th-weeks${vertical ? " vertical" : ""}`} aria-label="Semanas do Programa">
      {ORDEM_ETAPAS.map((etapa) => {
        const doGrupo = semanas.filter((s) => s.etapa === etapa);
        if (doGrupo.length === 0) return null;
        return (
          <div key={etapa} className="th-etapa">
            <span className="th-label">{ETAPAS[etapa]}</span>
            <div className="chips">
              {doGrupo.map((s) => {
                const aberta = s.numero === atual;
                return (
                  <a
                    key={s.numero}
                    href={`#/semana/${s.numero}`}
                    className={`th-chip${aberta ? " current" : s.concluida ? " done" : ""}`}
                    aria-current={aberta ? "page" : undefined}
                    aria-label={`Semana ${s.numero}${s.concluida ? ", concluída" : ""}`}
                  >
                    {s.numero}
                  </a>
                );
              })}
            </div>
          </div>
        );
      })}
    </nav>
  );
}

export function SemConexao({ onTentar, mensagem = "Sem conexão com o servidor." }: { onTentar?: () => void; mensagem?: string }) {
  return (
    <div className="th-banner offline" role="alert">
      <Icone nome="semConexao" />
      <span>{mensagem}</span>
      {onTentar && (
        <button className="th-btn secondary" onClick={onTentar}>
          Tentar de novo
        </button>
      )}
    </div>
  );
}

export function Vazio({ icone, titulo, children }: { icone: "upload" | "grafico"; titulo: string; children?: ReactNode }) {
  return (
    <section className="th-card th-empty">
      <Icone nome={icone} />
      <div className="ttl">{titulo}</div>
      {children}
    </section>
  );
}

const Skel = ({ h, w = "100%" }: { h: number; w?: string }) => <div className="th-skel" style={{ height: h, width: w }} />;

// Esqueleto no formato do conteúdo que vai chegar, em vez de um spinner de tela cheia.
export function Carregando({ texto = "Carregando…" }: { texto?: string }) {
  return (
    <div className="esqueleto" aria-busy="true">
      <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 10 }}>
        <Skel h={14} w="110px" />
        <Skel h={44} w="200px" />
      </div>
      <Skel h={8} />
      {[0, 1, 2].map((i) => (
        <div key={i} className="th-card" style={{ padding: 16, display: "grid", gridTemplateColumns: "72px 1fr", gap: 16, alignItems: "center" }}>
          <Skel h={56} w="56px" />
          <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            <Skel h={18} w="80%" />
            <Skel h={28} w="120px" />
          </div>
        </div>
      ))}
      <p role="status" style={{ textAlign: "center", font: "500 14px/20px var(--font-body)", color: "var(--ink-muted)" }}>
        {texto}
      </p>
    </div>
  );
}
