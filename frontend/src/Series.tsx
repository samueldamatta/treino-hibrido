import { ChangeEvent, useEffect, useReducer, useRef, useState } from "react";
import { Campos, Prescricao, Serie, TipoBloco, api, formatarKg, textoPrescricao } from "./api";
import Icone from "./Icone";
import { cargaRegistrada } from "./disparo";
import { bateRecorde } from "./evolucao";

type Campo = keyof Campos;
type Rascunho = Record<Campo, string>;
type Situacao = "salvando" | "salvo" | "invalido" | "erro";

const CAMPOS: Campo[] = ["kg", "repeticoes", "kg_leve", "repeticoes_leve"];
const ESPERA_MS = 700;

function paraRascunho(s?: Serie): Rascunho {
  const texto = (v: number | null | undefined) => (v == null ? "" : String(v).replace(".", ","));
  return { kg: texto(s?.kg), repeticoes: texto(s?.repeticoes), kg_leve: texto(s?.kg_leve), repeticoes_leve: texto(s?.repeticoes_leve) };
}

// null quando algum campo não é número válido.
function paraCampos(r: Rascunho): Campos | null {
  const campos = {} as Campos;
  for (const c of CAMPOS) {
    const texto = r[c].trim().replace(",", ".");
    if (texto === "") {
      campos[c] = null;
      continue;
    }
    const n = Number(texto);
    const inteiro = c.startsWith("repeticoes");
    if (!Number.isFinite(n) || n < 0 || (inteiro && !Number.isInteger(n))) return null;
    campos[c] = n;
  }
  return campos;
}

function campoValido(c: Campo, texto: string): boolean {
  const t = texto.trim().replace(",", ".");
  if (t === "") return true;
  const n = Number(t);
  return Number.isFinite(n) && n >= 0 && (!c.startsWith("repeticoes") || Number.isInteger(n));
}

export default function RegistroSeries({
  p,
  tipo,
  onSerieCompleta,
  onTodasCompletas,
}: {
  p: Prescricao;
  tipo: TipoBloco;
  // numero: a Série que acabou de ser feita (Carga registrada ou check marcado).
  onSerieCompleta?: (numero: number) => void;
  onTodasCompletas?: () => void;
}) {
  const total = tipo === "aquecimento" ? 0 : (p.series ?? 0);
  const dupla = tipo === "drop_set" || tipo === "seis_pesada_doze_leve";
  const comCarga = p.exercicio.com_carga;
  const sugestao = comCarga ? p.sugestao : null;

  const [rascunhos, setRascunhos] = useState<Record<number, Rascunho>>(() =>
    Object.fromEntries(
      Array.from({ length: total }, (_, i) => [i + 1, paraRascunho(p.series_feitas.find((s) => s.numero === i + 1))]),
    ),
  );
  const [situacoes, setSituacoes] = useState<Record<number, Situacao>>({});
  const pendentes = useRef(new Map<number, { timer: number; rascunho: Rascunho }>());
  // Uma fila por Série: um envio antigo nunca chega depois do novo.
  const filas = useRef(new Map<number, Promise<unknown>>());
  const versoes = useRef(new Map<number, number>());
  // Séries já feitas não disparam o Intervalo de novo ao serem corrigidas.
  const feitas = useRef(
    new Set(p.series_feitas.filter((s) => cargaRegistrada(s, { comCarga, dupla })).map((s) => s.numero)),
  );
  const [, redesenhar] = useReducer((n: number) => n + 1, 0);

  function marcarFeita(numero: number) {
    if (feitas.current.has(numero)) return;
    feitas.current.add(numero);
    redesenhar();
    onSerieCompleta?.(numero);
    if (feitas.current.size >= total) onTodasCompletas?.();
  }

  function alternarCheck(numero: number) {
    if (!feitas.current.has(numero)) return marcarFeita(numero);
    feitas.current.delete(numero);
    redesenhar();
  }

  // disparar: false quando a Carga veio da sugestão, não de uma Série feita.
  function salvar(numero: number, rascunho: Rascunho, saindo = false, disparar = true) {
    const pendente = pendentes.current.get(numero);
    if (pendente) clearTimeout(pendente.timer);
    pendentes.current.delete(numero);
    const campos = paraCampos(rascunho);
    const marcar = (s: Situacao) => setSituacoes((atual) => ({ ...atual, [numero]: s }));
    if (!campos) return marcar("invalido");
    if (disparar && !saindo && cargaRegistrada(campos, { comCarga, dupla })) marcarFeita(numero);
    const versao = (versoes.current.get(numero) ?? 0) + 1;
    versoes.current.set(numero, versao);
    const atual = () => versoes.current.get(numero) === versao;
    marcar("salvando");
    const enviar = () =>
      api.registrarSerie(p.id, numero, campos).then(
        () => atual() && marcar("salvo"),
        () => atual() && marcar("erro"),
      );
    // Saindo da página não dá para esperar a fila: envia já.
    const envio = saindo ? enviar() : (filas.current.get(numero) ?? Promise.resolve()).then(enviar);
    filas.current.set(numero, envio);
  }

  function editar(numero: number, rascunho: Rascunho, imediato = false) {
    setRascunhos((atual) => ({ ...atual, [numero]: rascunho }));
    const anterior = pendentes.current.get(numero);
    if (anterior) clearTimeout(anterior.timer);
    if (imediato) return salvar(numero, rascunho, false, false);
    const timer = window.setTimeout(() => salvar(numero, rascunho), ESPERA_MS);
    pendentes.current.set(numero, { timer, rascunho });
  }

  function descarregar(numero?: number) {
    const saindo = numero === undefined;
    for (const [n, { rascunho }] of [...pendentes.current]) if (saindo || n === numero) salvar(n, rascunho, saindo);
  }

  // Ao sair da tela ou fechar a página, salva o que ainda estava esperando.
  const descarregarRef = useRef(descarregar);
  descarregarRef.current = descarregar;
  useEffect(() => {
    const sair = () => descarregarRef.current();
    window.addEventListener("pagehide", sair);
    return () => (window.removeEventListener("pagehide", sair), sair());
  }, []);

  if (total === 0) return null;

  // Um toque preenche a Carga sugerida em todas as Séries ainda sem kg.
  function usarSugestao() {
    if (!sugestao) return;
    for (let numero = 1; numero <= total; numero++) {
      const r = rascunhos[numero];
      if (r.kg !== "") continue;
      const kg_leve = dupla && r.kg_leve === "" && sugestao.kg_leve !== null ? formatarKg(sugestao.kg_leve) : r.kg_leve;
      editar(numero, { ...r, kg: formatarKg(sugestao.kg), kg_leve }, true);
    }
  }

  const referencia = sugestao?.referencia ? textoPrescricao(sugestao.referencia) : null;
  const faltaKg = Array.from({ length: total }, (_, i) => rascunhos[i + 1]).some((r) => r.kg === "");
  const textoSugestao = sugestao
    ? `${formatarKg(sugestao.kg)} kg${dupla && sugestao.kg_leve !== null ? ` / ${formatarKg(sugestao.kg_leve)} kg` : ""}`
    : "";

  return (
    <div className="th-series">
      {sugestao &&
        (faltaKg ? (
          <div className="th-sugerida">
            <span className="txt">
              Carga sugerida: <b>{textoSugestao}</b>
              {referencia && <span className="referencia">referência: {referencia}</span>}
            </span>
            <button className="th-btn" onClick={usarSugestao}>
              <Icone nome="check" pequeno />
              Usar {formatarKg(sugestao.kg)} kg
            </button>
          </div>
        ) : (
          <div className="th-sugerida aplicada">
            <span className="txt">
              Carga sugerida: <b>{textoSugestao}</b>
            </span>
            <span className="th-badge done">
              <Icone nome="check" pequeno />
              Aplicada
            </span>
          </div>
        ))}
      {!dupla && (
        <div className={`th-series-head${comCarga ? "" : " so-reps"}`} aria-hidden="true">
          <span>Série</span>
          {comCarga && <span>Carga</span>}
          <span>Repetições</span>
          <span />
          <span />
        </div>
      )}
      {Array.from({ length: total }, (_, i) => i + 1).map((numero) => {
        const r = rascunhos[numero];
        const situacao = situacoes[numero];
        const mudar = (c: Campo) => (e: ChangeEvent<HTMLInputElement>) => editar(numero, { ...r, [c]: e.target.value });
        const campo = (c: Campo, rotulo: string, sugerido?: number | null) => {
          const kg = c.startsWith("kg");
          return (
            <label className={`th-field${campoValido(c, r[c]) ? "" : " invalid"}`}>
              <input
                className="num-input"
                inputMode={kg ? "decimal" : "numeric"}
                aria-label={`${rotulo}, série ${numero} de ${p.exercicio.nome}`}
                aria-invalid={campoValido(c, r[c]) ? undefined : true}
                placeholder={sugerido != null ? formatarKg(sugerido) : "0"}
                value={r[c]}
                onChange={mudar(c)}
                onBlur={() => descarregar(numero)}
              />
              <span className="u">{kg ? "kg" : "reps"}</span>
            </label>
          );
        };
        // Uma Série anterior desta Prescrição que já bateu o recorde vira o novo alvo.
        const anteriores = Array.from({ length: numero - 1 }, (_, i) => paraCampos(rascunhos[i + 1])?.kg ?? null);
        const alvo = p.recorde === null ? null : Math.max(p.recorde, ...anteriores.filter((kg) => kg !== null));
        const kgAtual = paraCampos(r)?.kg ?? null;
        const recorde = comCarga && bateRecorde(kgAtual, alvo);
        const feita = feitas.current.has(numero);
        const classes = `${feita ? " done" : ""}${recorde ? " record" : ""}`;
        const indicador = (
          <>
            <Indicador situacao={situacao} />
            <button
              className={`th-check${feita ? " on" : ""}`}
              role="checkbox"
              aria-checked={feita}
              aria-label={`Série ${numero} de ${p.exercicio.nome} feita`}
              onClick={() => alternarCheck(numero)}
            >
              {feita && <Icone nome="check" pequeno />}
            </button>
          </>
        );
        return (
          <div key={numero} className="serie-grupo">
            {dupla ? (
              <div className={`th-serie-dual${classes}${comCarga ? "" : " so-reps"}`}>
                <span className="n">{numero}</span>
                <div className="parts">
                  <div className="th-part">
                    <span className="tag">Pesada</span>
                    {comCarga && campo("kg", "kg", sugestao?.kg)}
                    {campo("repeticoes", "repetições")}
                  </div>
                  <div className="th-part">
                    <span className="tag">Leve</span>
                    {comCarga && campo("kg_leve", "kg leve", sugestao?.kg_leve)}
                    {campo("repeticoes_leve", "repetições leve")}
                  </div>
                </div>
                {indicador}
              </div>
            ) : (
              <div className={`th-serie${classes}${comCarga ? "" : " reps-only"}`}>
                <span className="n">{numero}</span>
                {comCarga && campo("kg", "kg", sugestao?.kg)}
                {campo("repeticoes", "repetições")}
                {indicador}
              </div>
            )}
            {situacao === "invalido" && (
              <p className="th-msg" role="alert">
                <Icone nome="alerta" pequeno />
                Use só números. Ex.: 17,5
              </p>
            )}
            {situacao === "erro" && (
              <button className="th-msg" onClick={() => salvar(numero, r)}>
                <Icone nome="alerta" pequeno />
                Não salvou. Toque para tentar de novo.
              </button>
            )}
            {recorde && kgAtual !== null && (
              <div className="th-record-pop" role="status">
                <Icone nome="trofeu" />
                <span>Recorde pessoal</span>
                <b className="num" style={{ marginLeft: "auto" }}>
                  {formatarKg(kgAtual)} kg
                </b>
              </div>
            )}
          </div>
        );
      })}
    </div>
  );
}

const SITUACAO: Record<Situacao, { icone: "girando" | "salvo" | "alerta"; texto: string }> = {
  salvando: { icone: "girando", texto: "Salvando" },
  salvo: { icone: "salvo", texto: "Salvo" },
  invalido: { icone: "alerta", texto: "Valor inválido" },
  erro: { icone: "alerta", texto: "Erro ao salvar" },
};

const CLASSE: Record<Situacao, string> = { salvando: "saving", salvo: "saved", invalido: "invalid", erro: "error" };

function Indicador({ situacao }: { situacao?: Situacao }) {
  if (!situacao) return <span className="th-save" aria-hidden="true" />;
  const { icone, texto } = SITUACAO[situacao];
  return (
    <span className={`th-save ${CLASSE[situacao]}`} role="status" aria-label={texto} title={texto}>
      <Icone nome={icone} />
    </span>
  );
}
