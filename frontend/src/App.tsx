import { useEffect, useState } from "react";
import Login from "./Login";

type Health = "verificando" | "ok" | "fora do ar";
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
      <h1>Treino Híbrido</h1>
      {sessao === "ausente" && <Login onLogin={() => setSessao("ativa")} />}
      {sessao === "ativa" && <Status />}
      {sessao === "erro" && (
        <p className="erro" role="alert">
          Servidor fora do ar. <button onClick={verificar}>Tentar de novo</button>
        </p>
      )}
    </main>
  );
}

function Status() {
  const [health, setHealth] = useState<Health>("verificando");

  useEffect(() => {
    fetch("/api/health")
      .then((res) => setHealth(res.ok ? "ok" : "fora do ar"))
      .catch(() => setHealth("fora do ar"));
  }, []);

  return <p className="status">Servidor: {health}</p>;
}
