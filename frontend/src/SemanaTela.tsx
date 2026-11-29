import { ETAPAS, Programa, formatarData } from "./api";
import { ir } from "./rota";

export default function SemanaTela({ programa, numero }: { programa: Programa; numero: number }) {
  const semanas = programa.semanas;
  const i = Math.max(0, semanas.findIndex((s) => s.numero === numero));
  const semana = semanas[i];
  const anterior = semanas[i - 1];
  const proxima = semanas[i + 1];

  return (
    <section>
      <nav className="semanas" aria-label="Semanas">
        {semanas.map((s) => (
          <a
            key={s.numero}
            href={`#/semana/${s.numero}`}
            className={`chip${s.concluida ? " feita" : ""}`}
            aria-current={s.numero === semana.numero ? "page" : undefined}
          >
            {s.numero}
          </a>
        ))}
      </nav>

      <header className="cabecalho-semana">
        <button disabled={!anterior} onClick={() => ir(`#/semana/${anterior.numero}`)} aria-label="Semana anterior">
          ‹
        </button>
        <div>
          <h2>Semana {semana.numero}</h2>
          <p className="etapa">
            {ETAPAS[semana.etapa]}
            {semana.concluida && <span className="selo">Semana concluída</span>}
          </p>
        </div>
        <button disabled={!proxima} onClick={() => ir(`#/semana/${proxima.numero}`)} aria-label="Próxima semana">
          ›
        </button>
      </header>

      <ul className="treinos">
        {semana.treinos.map((t) => (
          <li key={t.id}>
            <a href={`#/treino/${t.id}`} className={`card${t.concluido_em ? " feita" : ""}`}>
              <span className="letra">{t.letra}</span>
              <span className="grupo">{t.grupo}</span>
              <span className="status">
                {t.concluido_em ? `Concluído em ${formatarData(t.concluido_em)}` : "Pendente"}
              </span>
            </a>
          </li>
        ))}
      </ul>
    </section>
  );
}
