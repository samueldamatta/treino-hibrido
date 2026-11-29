import { useEffect, useState } from "react";
import Login from "./Login";
import Navegacao from "./Navegacao";

type Sessao = "verificando" | "ativa" | "ausente" | "erro";

export default function App() {
  const [sessao, setSessao] = useState<Sessao>("verificando");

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

  return (
    <main className="app">
      <h1>
        <a href="#/">Treino Híbrido</a>
      </h1>
      {sessao === "ausente" && <Login onLogin={() => setSessao("ativa")} />}
      {sessao === "ativa" && <Navegacao />}
      {sessao === "erro" && (
        <p className="erro" role="alert">
          Servidor fora do ar. <button onClick={verificar}>Tentar de novo</button>
        </p>
      )}
    </main>
  );
}
