import { ChangeEvent, useEffect, useRef, useState } from "react";
import { Campos, Prescricao, Serie, TipoBloco, api, formatarKg, textoPrescricao } from "./api";
import { serieCompleta } from "./disparo";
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

export default function RegistroSeries({
  p,
  tipo,
  onSerieCompleta,
}: {
  p: Prescricao;
  tipo: TipoBloco;
  onSerieCompleta?: () => void;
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
  // Séries já completas não disparam o Intervalo de novo ao serem corrigidas.
  const completas = useRef(
    new Set(p.series_feitas.filter((s) => serieCompleta(s, { comCarga, dupla })).map((s) => s.numero)),
  );

  function salvar(numero: number, rascunho: Rascunho, saindo = false) {
    const pendente = pendentes.current.get(numero);
    if (pendente) clearTimeout(pendente.timer);
    pendentes.current.delete(numero);
    const campos = paraCampos(rascunho);
    const marcar = (s: Situacao) => setSituacoes((atual) => ({ ...atual, [numero]: s }));
    if (!campos) return marcar("invalido");
    if (serieCompleta(campos, { comCarga, dupla }) && !completas.current.has(numero) && !saindo) {
      completas.current.add(numero);
      onSerieCompleta?.();
    }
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
    if (imediato) return salvar(numero, rascunho);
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

  function confirmarSugestao(numero: number) {
    if (!sugestao) return;
    const r = rascunhos[numero];
    const kg_leve = dupla && r.kg_leve === "" && sugestao.kg_leve !== null ? formatarKg(sugestao.kg_leve) : r.kg_leve;
    editar(numero, { ...r, kg: formatarKg(sugestao.kg), kg_leve }, true);
  }

  const referencia = sugestao?.referencia ? textoPrescricao(sugestao.referencia) : null;

  return (
    <div className="series">
      {sugestao && (
        <p className="sugestao">
          Carga sugerida: {formatarKg(sugestao.kg)} kg
          {dupla && sugestao.kg_leve !== null && ` / ${formatarKg(sugestao.kg_leve)} kg`}
          {referencia && <span className="referencia"> · referência: {referencia}</span>}
        </p>
      )}
      {Array.from({ length: total }, (_, i) => i + 1).map((numero) => {
        const r = rascunhos[numero];
        const situacao = situacoes[numero];
        const mudar = (c: Campo) => (e: ChangeEvent<HTMLInputElement>) => editar(numero, { ...r, [c]: e.target.value });
        const entrada = (c: Campo, rotulo: string, sugerido?: number | null) => (
          <input
            className={c.startsWith("kg") ? "kg" : "reps"}
            inputMode={c.startsWith("kg") ? "decimal" : "numeric"}
            aria-label={`${rotulo}, série ${numero} de ${p.exercicio.nome}`}
            placeholder={sugerido != null ? formatarKg(sugerido) : c.startsWith("kg") ? "kg" : "reps"}
            value={r[c]}
            onChange={mudar(c)}
            onBlur={() => descarregar(numero)}
          />
        );
        const podeConfirmar = sugestao !== null && r.kg === "";
        // Uma Série anterior desta Prescrição que já bateu o recorde vira o novo alvo.
        const anteriores = Array.from({ length: numero - 1 }, (_, i) => paraCampos(rascunhos[i + 1])?.kg ?? null);
        const alvo = p.recorde === null ? null : Math.max(p.recorde, ...anteriores.filter((kg) => kg !== null));
        const recorde = comCarga && bateRecorde(paraCampos(r)?.kg ?? null, alvo);
        return (
          <div key={numero} className={`serie ${situacao ?? ""}${recorde ? " recorde" : ""}`}>
            <span className="numero">{numero}</span>
            <div className="partes">
              {recorde && <span className="selo-recorde">Recorde pessoal!</span>}
              <div className="parte">
                {dupla && <span className="rotulo-parte">pesada</span>}
                {comCarga && entrada("kg", "kg", sugestao?.kg)}
                {comCarga && <span className="unidade">kg</span>}
                {entrada("repeticoes", "repetições")}
                <span className="unidade">reps</span>
              </div>
              {dupla && (
                <div className="parte">
                  <span className="rotulo-parte">leve</span>
                  {comCarga && entrada("kg_leve", "kg leve", sugestao?.kg_leve)}
                  {comCarga && <span className="unidade">kg</span>}
                  {entrada("repeticoes_leve", "repetições leve")}
                  <span className="unidade">reps</span>
                </div>
              )}
            </div>
            <span className="situacao">
              {podeConfirmar ? (
                <button className="confirmar" onClick={() => confirmarSugestao(numero)} aria-label={`Usar carga sugerida na série ${numero}`}>
                  ✓
                </button>
              ) : (
                situacao && SITUACAO[situacao]
              )}
            </span>
          </div>
        );
      })}
    </div>
  );
}

const SITUACAO: Record<Situacao, string> = {
  salvando: "…",
  salvo: "salvo",
  invalido: "número inválido",
  erro: "não salvou",
};
