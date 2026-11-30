import { ETAPAS, Programa, formatarData } from "./api";
import { Progresso, SeletorSemanas } from "./Comum";
import Icone from "./Icone";

export default function SemanaTela({ programa, numero }: { programa: Programa; numero: number }) {
  const semanas = programa.semanas;
  const i = Math.max(0, semanas.findIndex((s) => s.numero === numero));
  const semana = semanas[i];
  const anterior = semanas[i - 1];
  const proxima = semanas[i + 1];
  const feitos = semana.treinos.filter((t) => t.concluido_em).length;
  const treinosDoPrograma = semanas.flatMap((s) => s.treinos);

  const seta = (alvo: typeof anterior, nome: "esquerda" | "direita", rotulo: string) =>
    alvo ? (
      <a className="th-btn icon" href={`#/semana/${alvo.numero}`} aria-label={rotulo}>
        <Icone nome={nome} />
      </a>
    ) : (
      <span className="th-btn icon" aria-disabled="true" aria-label={rotulo} role="link">
        <Icone nome={nome} />
      </span>
    );

  return (
    <div className="semana pagina">
      <SeletorSemanas semanas={semanas} atual={semana.numero} />
      <aside className="semana-lado">
        <span className="th-label">Programa · {semanas.length} semanas</span>
        <SeletorSemanas semanas={semanas} atual={semana.numero} vertical />
        <div className="th-card cartao-progresso">
          <Progresso
            rotulo="Treinos do Programa"
            feitos={treinosDoPrograma.filter((t) => t.concluido_em).length}
            total={treinosDoPrograma.length}
          />
          <Progresso rotulo="Semanas concluídas" feitos={semanas.filter((s) => s.concluida).length} total={semanas.length} />
          <div className="etapa-atual">
            <span>Etapa</span>
            <b>{ETAPAS[semana.etapa]}</b>
          </div>
        </div>
      </aside>

      <section className="conteudo">
        <header className="cabecalho-semana">
          {seta(anterior, "esquerda", "Semana anterior")}
          <div className="meio">
            <span className="th-label etapa">{ETAPAS[semana.etapa]}</span>
            <h1 className="titulo-tela">Semana {semana.numero}</h1>
            {semana.concluida && (
              <span className="th-badge week">
                <Icone nome="trofeu" pequeno />
                Semana concluída
              </span>
            )}
          </div>
          {seta(proxima, "direita", "Próxima semana")}
        </header>

        <Progresso rotulo="Treinos da Semana" feitos={feitos} total={semana.treinos.length} />

        <ul className="lista-treinos">
          {semana.treinos.map((t) => (
            <li key={t.id}>
              <a href={`#/treino/${t.id}`} className={`th-card th-treino${t.concluido_em ? " done" : ""}`}>
                <span className="letra">{t.letra}</span>
                <div>
                  <div className="grupo">{t.grupo}</div>
                  <div className="meta">
                    {t.concluido_em ? (
                      <span className="th-badge done">
                        <Icone nome="check" pequeno />
                        Concluído em {formatarData(t.concluido_em)}
                      </span>
                    ) : (
                      <span className="th-badge pending">Pendente</span>
                    )}
                  </div>
                </div>
                <svg className="i chev" viewBox="0 0 24 24" aria-hidden="true">
                  <path d="M9 5l7 7-7 7" />
                </svg>
              </a>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}
