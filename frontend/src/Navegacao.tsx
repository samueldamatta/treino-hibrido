import { useCallback, useEffect, useState } from "react";
import { ErroApi, Programa, api } from "./api";
import { Carregando, SemConexao, Vazio } from "./Comum";
import ExercicioTela from "./ExercicioTela";
import { useRota } from "./rota";
import SemanaTela from "./SemanaTela";
import TreinoTela from "./TreinoTela";

type Erro = "sem-programa" | "sem-conexao";

export default function Navegacao() {
  const rota = useRota();
  const [programa, setPrograma] = useState<Programa | null>(null);
  const [erro, setErro] = useState<Erro | null>(null);

  const carregar = useCallback(
    () =>
      api
        .programa()
        .then((p) => (setPrograma(p), setErro(null)))
        .catch((e) => setErro(e instanceof ErroApi && e.status === 404 ? "sem-programa" : "sem-conexao")),
    [],
  );

  // Recarrega ao voltar para a Semana: concluir um Treino muda o status dela.
  const naSemana = rota.tela === "inicio" || rota.tela === "semana";
  useEffect(() => {
    if (naSemana) void carregar();
  }, [naSemana, rota, carregar]);

  if (rota.tela === "treino") return <TreinoTela id={rota.id} />;
  if (rota.tela === "exercicio") return <ExercicioTela id={rota.id} treino={rota.treino} />;
  if (erro === "sem-programa")
    return (
      <div className="estado-cheio pagina" style={{ maxWidth: 560 }}>
        <Vazio icone="upload" titulo="Nenhum Programa importado ainda.">
          <p>O Programa de 12 semanas entra pelo terminal, com a stack no ar:</p>
          <code>docker compose exec -T app /app/treino-hibrido import - &lt; seed/programa.json</code>
        </Vazio>
      </div>
    );
  if (erro && !programa)
    return (
      <div className="estado-cheio">
        <SemConexao onTentar={() => (setErro(null), void carregar())} />
      </div>
    );
  if (!programa) return <Carregando texto="Carregando a Semana…" />;

  const numero =
    rota.tela === "semana"
      ? rota.numero
      : (programa.semanas.find((s) => !s.concluida) ?? programa.semanas[programa.semanas.length - 1]).numero;
  return (
    <>
      {erro && (
        <div className="estado-cheio" style={{ paddingBottom: 0 }}>
          <SemConexao onTentar={() => void carregar()} />
        </div>
      )}
      <SemanaTela programa={programa} numero={numero} />
    </>
  );
}
