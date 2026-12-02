import { FormEvent, useCallback, useEffect, useState } from "react";
import {
  Bloco,
  ErroApi,
  Exercicio,
  Prescricao,
  TIPOS,
  TipoBloco,
  Treino,
  api,
  formatarData,
  textoIntervalo,
  textoPrescricao,
} from "./api";
import { Carregando, Progresso, SemConexao } from "./Comum";
import { disparaIntervalo, textoProxima } from "./disparo";
import Icone from "./Icone";
import { Timer, iniciar } from "./intervalo";
import RegistroSeries from "./Series";
import { useLargo } from "./tema";
import TimerIntervalo from "./TimerIntervalo";

type Intervalo = { timer: Timer; total: number; proxima: string | null };

export default function TreinoTela({ id }: { id: number }) {
  const [treino, setTreino] = useState<Treino | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [salvando, setSalvando] = useState(false);
  const [intervalo, setIntervalo] = useState<Intervalo | null>(null);
  const largo = useLargo();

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

  if (!treino)
    return erro ? (
      <div className="estado-cheio">
        <SemConexao mensagem={erro} onTentar={() => void carregar()} />
      </div>
    ) : (
      <Carregando texto="Carregando o Treino…" />
    );

  const concluido = treino.concluido_em !== null;
  const prescricoes = treino.blocos.flatMap((b) => b.prescricoes);
  const feitos = prescricoes.filter((p) => p.estado === "concluido").length;

  const timer = intervalo && (
    <TimerIntervalo
      timer={intervalo.timer}
      total={intervalo.total}
      proxima={intervalo.proxima}
      onMudar={(t) => setIntervalo(t && { ...intervalo, timer: t })}
    />
  );

  const botaoConclusao = (
    <button
      className={`th-btn block ${concluido ? "secondary" : "primary"}`}
      disabled={salvando}
      onClick={async () => {
        const ok = await salvar(() => api.concluirTreino(treino.id, !concluido));
        if (ok && !concluido) location.hash = `#/semana/${treino.semana}`;
      }}
    >
      {concluido && <Icone nome="desfazer" pequeno />}
      {concluido ? "Reabrir treino" : "Concluir treino"}
    </button>
  );
  const concluidoEm = concluido && (
    <p className="concluido-em">
      <Icone nome="check" />
      Concluído em {formatarData(treino.concluido_em!)}
    </p>
  );

  return (
    <div className={`treino pagina${intervalo && !largo ? " com-timer" : ""}`}>
      <div className="principal">
        <header className="treino-cabecalho">
          <a className="th-btn ghost voltar" href={`#/semana/${treino.semana}`}>
            <Icone nome="esquerda" />
            Semana {treino.semana}
          </a>
          <h1>
            Treino {treino.letra} – {treino.grupo}
          </h1>
          <div className="linha">
            {concluido ? (
              <span className="th-badge done">
                <Icone nome="check" pequeno />
                Concluído em {formatarData(treino.concluido_em!)}
              </span>
            ) : (
              <span className="th-badge pending">Em andamento</span>
            )}
            <span>Semana {treino.semana}</span>
          </div>
        </header>

        <div className="conteudo">
          {erro && <SemConexao mensagem={erro} />}
          {!largo && <Progresso rotulo="Exercícios concluídos" feitos={feitos} total={prescricoes.length} />}
          <ol className="lista-blocos">
            {treino.blocos.map((b, i) => (
              <li key={i} id={`bloco-${i + 1}`}>
                <BlocoCartao
                  bloco={b}
                  ordem={i + 1}
                  treino={treino.id}
                  desabilitado={salvando}
                  onSerieCompleta={(j, numero) => {
                    if (b.intervalo_seg > 0 && disparaIntervalo(b.tipo, j, b.prescricoes.length))
                      setIntervalo({
                        timer: iniciar(b.intervalo_seg, Date.now()),
                        total: b.intervalo_seg,
                        proxima: textoProxima(treino.blocos, i, numero),
                      });
                  }}
                  onCheck={(p, feito) => salvar(() => api.concluirExercicio(p.id, feito))}
                  onVideo={(p, video) => salvar(() => api.trocarVideo(p.exercicio.id, video))}
                />
              </li>
            ))}
          </ol>
        </div>
      </div>

      {largo ? (
        <aside className="treino-painel">
          {timer ?? (
            <div className="th-card painel-vazio">
              <Icone nome="relogio" />
              O Intervalo começa aqui quando você registra a Carga ou marca a Série.
            </div>
          )}
          <div className="th-card" style={{ padding: 16, display: "flex", flexDirection: "column", gap: 16 }}>
            <Progresso rotulo="Exercícios concluídos" feitos={feitos} total={prescricoes.length} />
          </div>
          <nav className="th-card nav-blocos" aria-label="Blocos do Treino">
            {treino.blocos.map((b, i) => (
              <button
                key={i}
                onClick={() => document.getElementById(`bloco-${i + 1}`)?.scrollIntoView({ behavior: "smooth", block: "start" })}
              >
                <span className="ord">{String(i + 1).padStart(2, "0")}</span>
                {TIPOS[b.tipo]}
                {b.prescricoes.every((p) => p.estado !== "pendente") && (
                  <span className="feito" aria-label="concluído">
                    <Icone nome="check" pequeno />
                  </span>
                )}
              </button>
            ))}
          </nav>
          {concluidoEm}
          {botaoConclusao}
        </aside>
      ) : intervalo ? (
        <div className="timer-flutuante">{timer}</div>
      ) : (
        <div className="rodape-fixo">
          {concluidoEm}
          {botaoConclusao}
        </div>
      )}
    </div>
  );
}

function BlocoCartao({
  bloco,
  ordem,
  treino,
  desabilitado,
  onSerieCompleta,
  onCheck,
  onVideo,
}: {
  bloco: Bloco;
  ordem: number;
  treino: number;
  desabilitado: boolean;
  onSerieCompleta: (indice: number, numero: number) => void;
  onCheck: (p: Prescricao, feito: boolean) => void;
  onVideo: (p: Prescricao, video: string | null) => Promise<boolean>;
}) {
  const ligados = bloco.prescricoes.length > 1;
  const exercicios = bloco.prescricoes.map((p, j) => (
    <LinhaPrescricao
      key={p.id}
      p={p}
      treino={treino}
      tipo={bloco.tipo}
      desabilitado={desabilitado}
      onSerieCompleta={(numero) => onSerieCompleta(j, numero)}
      onCheck={(feito) => onCheck(p, feito)}
      onVideo={(video) => onVideo(p, video)}
    />
  ));
  return (
    <section className="th-card th-bloco" aria-label={`Bloco ${ordem}: ${TIPOS[bloco.tipo]}`}>
      <header className="th-bloco-head">
        <div className="tipo">
          <span className="ord">{String(ordem).padStart(2, "0")}</span>
          <span className="th-label">{TIPOS[bloco.tipo]}</span>
        </div>
        {bloco.intervalo_seg > 0 && (
          <span className="th-intervalo">
            <Icone nome="relogio" pequeno />
            Intervalo {textoIntervalo(bloco.intervalo_seg)}
          </span>
        )}
      </header>
      {/* Bi-set e Super-set: os dois Exercícios em sequência, ligados pelo trilho. */}
      {ligados ? <div className="th-link">{exercicios}</div> : exercicios}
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
  onSerieCompleta?: (numero: number) => void;
  onCheck: (feito: boolean) => void;
  onVideo: (video: string | null) => Promise<boolean>;
}) {
  const [editando, setEditando] = useState(false);
  const texto = textoPrescricao(p);
  const pulado = p.estado === "pulado";
  const feito = p.estado === "concluido";
  const nome = p.exercicio.com_carga ? (
    <a className="th-ex-name" href={`#/exercicio/${encodeURIComponent(p.exercicio.id)}/${treino}`}>
      {p.exercicio.nome}
      <Icone nome="direita" pequeno />
    </a>
  ) : (
    <span className="th-ex-name">{p.exercicio.nome}</span>
  );

  return (
    <div className={`th-ex${feito ? " done" : ""}${pulado ? " skipped" : ""}`}>
      <div className="th-ex-head">
        <button
          className={`th-check${feito ? " on" : ""}`}
          role="checkbox"
          aria-checked={feito}
          aria-label={`${p.exercicio.nome} concluído`}
          disabled={desabilitado}
          onClick={() => onCheck(!feito)}
        >
          {feito && <Icone nome="check" />}
        </button>
        <div>
          {nome}
          <div className="th-ex-sub">
            {texto && <span className="th-presc">{texto}</span>}
            {pulado && <span className="th-badge skipped">Pulado</span>}
          </div>
          <div className="th-ex-tools">
            {p.exercicio.video && (
              <a className="th-btn ghost" href={p.exercicio.video} target="_blank" rel="noopener noreferrer">
                <Icone nome="play" pequeno />
                Vídeo
              </a>
            )}
            <button
              className="th-btn ghost"
              style={p.exercicio.video ? { color: "var(--ink-muted)" } : undefined}
              onClick={() => setEditando(!editando)}
              aria-expanded={editando}
            >
              <Icone nome={p.exercicio.video ? "lapis" : "mais"} pequeno />
              {p.exercicio.video ? "Editar" : "Adicionar vídeo"}
            </button>
          </div>
        </div>
      </div>
      {editando && (
        <EditarVideo exercicio={p.exercicio} onSalvar={(v) => onVideo(v).then((ok) => ok && setEditando(false))} />
      )}
      {/* Pulado sem nada registrado não mostra as Séries. */}
      {!(pulado && p.series_feitas.length === 0) && (
        <RegistroSeries
          p={p}
          tipo={tipo}
          onSerieCompleta={onSerieCompleta}
          onTodasCompletas={() => !feito && onCheck(true)}
        />
      )}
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
      <label className="th-field">
        <input
          type="url"
          inputMode="url"
          placeholder="Link do YouTube"
          aria-label={`Vídeo de ${exercicio.nome}`}
          value={link}
          onChange={(e) => setLink(e.target.value)}
          autoFocus
        />
      </label>
      <button type="submit" className="th-btn secondary">
        Salvar
      </button>
    </form>
  );
}
