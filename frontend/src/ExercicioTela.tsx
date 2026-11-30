import { useEffect, useState } from "react";
import { ErroApi, Evolucao, PontoSemana, api, formatarKg } from "./api";
import { Carregando, SemConexao, Vazio } from "./Comum";
import { escalaKg } from "./evolucao";
import Icone from "./Icone";
import { useLargo } from "./tema";

export default function ExercicioTela({ id, treino }: { id: string; treino?: number }) {
  const [evolucao, setEvolucao] = useState<Evolucao | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [tentativa, setTentativa] = useState(0);

  useEffect(() => {
    api
      .evolucao(id)
      .then((e) => (setEvolucao(e), setErro(null)))
      .catch((e) =>
        setErro(e instanceof ErroApi && e.status === 404 ? "Exercício não encontrado." : "Sem conexão com o servidor."),
      );
  }, [id, tentativa]);

  const voltar = treino === undefined ? "#/" : `#/treino/${treino}`;
  if (!evolucao)
    return erro ? (
      <div className="estado-cheio">
        <SemConexao mensagem={erro} onTentar={() => setTentativa((n) => n + 1)} />
      </div>
    ) : (
      <Carregando texto="Carregando a evolução…" />
    );

  const { semanas, recorde } = evolucao;
  const variosProgramas = new Set(semanas.map((s) => s.programa)).size > 1;
  const rotulo = (s: PontoSemana) => (variosProgramas ? `P${s.programa} · S${s.semana}` : `Semana ${s.semana}`);
  const curto = (s: PontoSemana) => (variosProgramas ? `P${s.programa}·S${s.semana}` : `S${s.semana}`);
  // Só a Semana mais recente com a carga do recorde leva o destaque.
  const indiceRecorde = recorde === null ? -1 : semanas.map((s) => s.kg).lastIndexOf(recorde);

  return (
    <div className="evolucao pagina">
      <div className="conteudo">
        <header style={{ display: "flex", flexDirection: "column", gap: 10 }}>
          <a className="th-btn ghost voltar" href={voltar}>
            <Icone nome="esquerda" />
            {treino === undefined ? "Início" : "Treino"}
          </a>
          <span className="th-label">Evolução do Exercício</span>
          <h1 className="titulo-tela" style={{ fontSize: 40 }}>
            {evolucao.exercicio.nome}
          </h1>
        </header>

        {semanas.length === 0 ? (
          <Vazio icone="grafico" titulo="Nenhuma carga registrada ainda.">
            <p>Registre a primeira Série deste Exercício e a evolução aparece aqui.</p>
            <a className="th-btn secondary" href={voltar}>
              Voltar
            </a>
          </Vazio>
        ) : (
          <div className="evolucao-colunas">
            <section className="th-card grafico-cartao">
              <div className="th-label" style={{ padding: "4px 4px 8px" }}>
                Carga máxima por Semana (kg)
              </div>
              <Grafico semanas={semanas} indiceRecorde={indiceRecorde} rotulo={curto} />
            </section>
            <aside>
              {recorde !== null && (
                <div className="th-record-pop">
                  <Icone nome="trofeu" />
                  <span>Recorde pessoal</span>
                  <b className="num">{formatarKg(recorde)} kg</b>
                </div>
              )}
              <section style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                <h2 className="th-label">Semana a Semana</h2>
                <ol className="semanas-evolucao" reversed>
                  {[...semanas].reverse().map((s, i) => {
                    const ehRecorde = semanas.length - 1 - i === indiceRecorde;
                    return (
                      <li key={`${s.programa}-${s.semana}`} className={ehRecorde ? "recorde" : undefined}>
                        <span className="rotulo">{rotulo(s)}</span>
                        {ehRecorde && (
                          <span className="th-badge record" style={{ height: 24 }}>
                            <Icone nome="trofeu" pequeno />
                            Recorde
                          </span>
                        )}
                        <span className="kg">{formatarKg(s.kg)} kg</span>
                      </li>
                    );
                  })}
                </ol>
              </section>
            </aside>
          </div>
        )}
      </div>
    </div>
  );
}

// O viewBox acompanha a largura real para o texto do gráfico não encolher no celular.
const TAMANHO = { celular: { LARGURA: 360, ALTURA: 230 }, desktop: { LARGURA: 900, ALTURA: 360 } };
const ESQ = 40;
const DIR = 16;
const TOPO = 16;
const BASE = 32;

function Grafico({
  semanas,
  indiceRecorde,
  rotulo,
}: {
  semanas: PontoSemana[];
  indiceRecorde: number;
  rotulo: (s: PontoSemana) => string;
}) {
  const { LARGURA, ALTURA } = TAMANHO[useLargo() ? "desktop" : "celular"];
  const { min, max, marcas } = escalaKg(semanas.map((s) => s.kg));
  const x = (i: number) => (semanas.length === 1 ? (ESQ + LARGURA - DIR) / 2 : ESQ + (i * (LARGURA - ESQ - DIR)) / (semanas.length - 1));
  const y = (kg: number) => TOPO + ((max - kg) * (ALTURA - TOPO - BASE)) / (max - min);
  // Com muitas Semanas os rótulos de baixo se atropelam: mostra um a cada `passo`.
  const passo = Math.ceil(semanas.length / (LARGURA < 500 ? 5 : 10));
  const pontos = semanas.map((s, i) => `${x(i).toFixed(1)},${y(s.kg).toFixed(1)}`).join(" ");

  return (
    <svg viewBox={`0 0 ${LARGURA} ${ALTURA}`} role="img" aria-label="Carga máxima por Semana">
      {marcas.map((m) => (
        <g key={m}>
          <line className="grade" x1={ESQ} x2={LARGURA - 8} y1={y(m)} y2={y(m)} />
          <text className="eixo" x={ESQ - 8} y={y(m) + 4} textAnchor="end">
            {formatarKg(m)}
          </text>
        </g>
      ))}
      <polyline className="linha" points={pontos} />
      {semanas.map((s, i) =>
        i === indiceRecorde ? (
          <g key={i}>
            <circle className="halo" cx={x(i)} cy={y(s.kg)} r={13} />
            <circle className="ponto-recorde" cx={x(i)} cy={y(s.kg)} r={8} />
          </g>
        ) : (
          <circle key={i} className="ponto" cx={x(i)} cy={y(s.kg)} r={5} />
        ),
      )}
      {semanas.map((s, i) =>
        i % passo === 0 || i === semanas.length - 1 ? (
          <text key={i} className="eixo-x" x={x(i)} y={ALTURA - 8} textAnchor="middle">
            {rotulo(s)}
          </text>
        ) : null,
      )}
    </svg>
  );
}
