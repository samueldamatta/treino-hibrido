import { useEffect, useState } from "react";
import { Carregando, SemConexao, Topo } from "./Comum";
import Login from "./Login";
import Navegacao from "./Navegacao";
import { useTema } from "./tema";

type Sessao = "verificando" | "ativa" | "ausente" | "erro";

export default function App() {
  const [sessao, setSessao] = useState<Sessao>("verificando");
  const [tema, trocarTema] = useTema();

  function verificar() {
    setSessao("verificando");
    fetch("/api/sessao")
      .then((res) => {
        if (res.ok) setSessao("ativa");
        else setSessao(res.status === 401 ? "ausente" : "erro");
      })
      .catch(() => setSessao("erro"));
  }

  useEffect(verificar, []);

  if (sessao === "ausente") return <Login tema={tema} onLogin={() => setSessao("ativa")} />;

  return (
    <div className="th">
      <Topo tema={tema} onTrocarTema={trocarTema} />
      {sessao === "verificando" && <Carregando />}
      {sessao === "ativa" && <Navegacao />}
      {sessao === "erro" && (
        <div className="estado-cheio">
          <SemConexao onTentar={verificar} />
        </div>
      )}
    </div>
  );
}
