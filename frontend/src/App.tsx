import { useEffect, useState } from "react";
import Login from "./Login";

type Health = "verificando" | "ok" | "fora do ar";
type Sessao = "verificando" | "ativa" | "ausente";

export default function App() {
  const [sessao, setSessao] = useState<Sessao>("verificando");

  useEffect(() => {
    fetch("/api/sessao")
      .then((res) => setSessao(res.ok ? "ativa" : "ausente"))
      .catch(() => setSessao("ausente"));
  }, []);

  return (
    <main className="app">
      <h1>Treino Híbrido</h1>
      {sessao === "ausente" && <Login onLogin={() => setSessao("ativa")} />}
      {sessao === "ativa" && <Status />}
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
