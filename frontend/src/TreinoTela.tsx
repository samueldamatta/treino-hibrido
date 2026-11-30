import { FormEvent, useCallback, useEffect, useState } from "react";
import { ErroApi, Exercicio, Prescricao, TIPOS, TipoBloco, Treino, api, formatarData, textoIntervalo, textoPrescricao } from "./api";
import RegistroSeries from "./Series";
import { disparaIntervalo } from "./disparo";
import { Timer, iniciar } from "./intervalo";
import TimerIntervalo from "./TimerIntervalo";

export default function TreinoTela({ id }: { id: number }) {
  const [treino, setTreino] = useState<Treino | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [salvando, setSalvando] = useState(false);
  const [timer, setTimer] = useState<Timer | null>(null);

  const carregar = useCallback(
    () =>
      api
        .treino(id)
        .then((t) => (setTreino(t), setErro(null)))
        .catch((e) => setErro(e instanceof ErroApi && e.status === 404 ? "Treino não encontrado." : "Sem conexão com o servidor.")),
    [id],
  );
  useEffect(() => void carregar(), [carregar]);

  async function salvar(acao: () => Promise<unknown>): Promise<boolean> {
    setSalvando(true);
    setErro(null);
    try {
      await acao();
      await carregar();
      return true;
    } catch (e) {
      setErro(
        e instanceof ErroApi && e.status === 422
          ? "Esse link não é de um vídeo do YouTube."
          : "Não foi possível salvar. Tente de novo.",
      );
      return false;
    } finally {
      setSalvando(false);
    }
  }

  if (!treino) return erro ? <p className="erro" role="alert">{erro}</p> : <p className="status">Carregando…</p>;
  const concluido = treino.concluido_em !== null;

  return (
    <section>
      <a className="voltar" href={`#/semana/${treino.semana}`}>
        ‹ Semana {treino.semana}
      </a>
      <h2>
        Treino {treino.letra} – {treino.grupo}
      </h2>
      {erro && <p className="erro" role="alert">{erro}</p>}

      <ol className="blocos">
        {treino.blocos.map((b, i) => (
          <li key={i} className="bloco">
            <header>
              <span className="tipo">{TIPOS[b.tipo]}</span>
              <span className="intervalo">Intervalo {textoIntervalo(b.intervalo_seg)}</span>
            </header>
            {b.prescricoes.map((p, j) => (
              <LinhaPrescricao
                key={p.id}
                p={p}
                treino={treino.id}
                tipo={b.tipo}
                onSerieCompleta={
                  b.intervalo_seg > 0 && disparaIntervalo(b.tipo, j, b.prescricoes.length)
                    ? () => setTimer(iniciar(b.intervalo_seg, Date.now()))
                    : undefined
                }
                desabilitado={salvando}
                onCheck={(feito) => salvar(() => api.concluirExercicio(p.id, feito))}
                onVideo={(video) => salvar(() => api.trocarVideo(p.exercicio.id, video))}
              />
            ))}
          </li>
        ))}
      </ol>

      <div className="rodape">
        {concluido && <p className="status">Concluído em {formatarData(treino.concluido_em!)}</p>}
        <button
          className={concluido ? "secundario" : "principal"}
          disabled={salvando}
          onClick={() => salvar(() => api.concluirTreino(treino.id, !concluido))}
        >
          {concluido ? "Reabrir treino" : "Concluir treino"}
        </button>
      </div>
      <TimerIntervalo timer={timer} onMudar={setTimer} />
    </section>
  );
}

function LinhaPrescricao({
  p,
  treino,
  tipo,
  desabilitado,
  onSerieCompleta,
  onCheck,
  onVideo,
}: {
  p: Prescricao;
  treino: number;
  tipo: TipoBloco;
  desabilitado: boolean;
  onSerieCompleta?: () => void;
  onCheck: (feito: boolean) => void;
  onVideo: (video: string | null) => Promise<boolean>;
}) {
  const [editando, setEditando] = useState(false);
  const texto = textoPrescricao(p);
  const pulado = p.estado === "pulado";

  return (
    <div className={`prescricao ${p.estado}`}>
      <label className="check">
        <input
          type="checkbox"
          checked={p.estado === "concluido"}
          disabled={desabilitado}
          onChange={(e) => onCheck(e.target.checked)}
        />
        <span>
          <span className="nome">{p.exercicio.nome}</span>
          {(texto || pulado) && (
            <span className="texto-prescricao">
              {texto}
              {pulado && <span className="pulado"> · pulado</span>}
            </span>
          )}
        </span>
      </label>
      <div className="acoes">
        {p.exercicio.com_carga && (
          <a className="evolucao" href={`#/exercicio/${encodeURIComponent(p.exercicio.id)}/${treino}`}>
            Evolução
          </a>
        )}
        {p.exercicio.video && (
          <a className="video" href={p.exercicio.video} target="_blank" rel="noopener noreferrer">
            ▶ Vídeo
          </a>
        )}
        <button className="editar" onClick={() => setEditando(!editando)} aria-expanded={editando}>
          {p.exercicio.video ? "Editar" : "+ Vídeo"}
        </button>
      </div>
      {editando && (
        <EditarVideo exercicio={p.exercicio} onSalvar={(v) => onVideo(v).then((ok) => ok && setEditando(false))} />
      )}
      <RegistroSeries p={p} tipo={tipo} onSerieCompleta={onSerieCompleta} />
    </div>
  );
}

function EditarVideo({ exercicio, onSalvar }: { exercicio: Exercicio; onSalvar: (v: string | null) => void }) {
  const [link, setLink] = useState(exercicio.video ?? "");

  function enviar(e: FormEvent) {
    e.preventDefault();
    onSalvar(link.trim() || null);
  }

  return (
    <form className="editar-video" onSubmit={enviar}>
      <input
        type="url"
        inputMode="url"
        placeholder="Link do YouTube"
        aria-label={`Vídeo de ${exercicio.nome}`}
        value={link}
        onChange={(e) => setLink(e.target.value)}
        autoFocus
      />
      <button type="submit">Salvar</button>
    </form>
  );
}
