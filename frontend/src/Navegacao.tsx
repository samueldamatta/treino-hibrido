import { useEffect, useState } from "react";
import { ErroApi, Programa, api } from "./api";
import ExercicioTela from "./ExercicioTela";
import { useRota } from "./rota";
import SemanaTela from "./SemanaTela";
import TreinoTela from "./TreinoTela";

export default function Navegacao() {
  const rota = useRota();
  const [programa, setPrograma] = useState<Programa | null>(null);
  const [erro, setErro] = useState<string | null>(null);

  // Recarrega ao voltar para a Semana: concluir um Treino muda o status dela.
  const naSemana = rota.tela === "inicio" || rota.tela === "semana";
  useEffect(() => {
    if (!naSemana) return;
    api
      .programa()
      .then((p) => (setPrograma(p), setErro(null)))
      .catch((e) =>
        setErro(
          e instanceof ErroApi && e.status === 404
            ? "Nenhum Programa importado ainda."
            : "Sem conexão com o servidor.",
        ),
      );
  }, [naSemana, rota]);

  if (rota.tela === "treino") return <TreinoTela id={rota.id} />;
  if (rota.tela === "exercicio") return <ExercicioTela id={rota.id} treino={rota.treino} />;
  if (erro) return <p className="erro" role="alert">{erro}</p>;
  if (!programa) return <p className="status">Carregando…</p>;

  const numero =
    rota.tela === "semana"
      ? rota.numero
      : (programa.semanas.find((s) => !s.concluida) ?? programa.semanas[programa.semanas.length - 1]).numero;
  return <SemanaTela programa={programa} numero={numero} />;
}
