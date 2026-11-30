import { useEffect, useState } from "react";
import { ErroApi, Evolucao, PontoSemana, api, formatarKg } from "./api";
import { posicoes } from "./evolucao";

export default function ExercicioTela({ id, treino }: { id: string; treino?: number }) {
  const [evolucao, setEvolucao] = useState<Evolucao | null>(null);
  const [erro, setErro] = useState<string | null>(null);

  useEffect(() => {
    api
      .evolucao(id)
      .then((e) => (setEvolucao(e), setErro(null)))
      .catch((e) =>
        setErro(e instanceof ErroApi && e.status === 404 ? "Exercício não encontrado." : "Sem conexão com o servidor."),
      );
  }, [id]);

  const voltar = treino === undefined ? "#/" : `#/treino/${treino}`;
  if (!evolucao) return erro ? <p className="erro" role="alert">{erro}</p> : <p className="status">Carregando…</p>;
  const { semanas, recorde } = evolucao;
  const variosProgramas = new Set(semanas.map((s) => s.programa)).size > 1;
  const rotulo = (s: PontoSemana) => (variosProgramas ? `P${s.programa} · S${s.semana}` : `Semana ${s.semana}`);

  return (
    <section>
      <a className="voltar" href={voltar}>
        ‹ {treino === undefined ? "Início" : "Treino"}
      </a>
      <h2>{evolucao.exercicio.nome}</h2>
      {recorde !== null && <p className="recorde-pessoal">Recorde pessoal: {formatarKg(recorde)} kg</p>}
      {semanas.length === 0 ? (
        <p className="status">Nenhuma carga registrada ainda.</p>
      ) : (
        <>
          <Grafico semanas={semanas} recorde={recorde} />
          <ol className="evolucao-semanas">
            {semanas.map((s) => (
              <li key={`${s.programa}-${s.semana}`} className={s.kg === recorde ? "recorde" : undefined}>
                <span>{rotulo(s)}</span>
                <span className="kg">{formatarKg(s.kg)} kg</span>
              </li>
            ))}
          </ol>
        </>
      )}
    </section>
  );
}

const LARGURA = 320;
const ALTURA = 160;
const MARGEM = 16;

function Grafico({ semanas, recorde }: { semanas: PontoSemana[]; recorde: number | null }) {
  const pontos = posicoes(semanas.map((s) => s.kg)).map((p) => ({
    x: MARGEM + p.x * (LARGURA - 2 * MARGEM),
    y: ALTURA - MARGEM - p.y * (ALTURA - 2 * MARGEM),
  }));
  return (
    <svg
      className="grafico"
      viewBox={`0 0 ${LARGURA} ${ALTURA}`}
      role="img"
      aria-label="Carga máxima por Semana"
    >
      <polyline points={pontos.map((p) => `${p.x},${p.y}`).join(" ")} />
      {pontos.map((p, i) => (
        <circle key={i} cx={p.x} cy={p.y} r={4} className={semanas[i].kg === recorde ? "recorde" : undefined} />
      ))}
    </svg>
  );
}
