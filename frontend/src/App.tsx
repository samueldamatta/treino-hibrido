import { useEffect, useState } from "react";

type Health = "verificando" | "ok" | "fora do ar";

export default function App() {
  const [health, setHealth] = useState<Health>("verificando");

  useEffect(() => {
    fetch("/api/health")
      .then((res) => setHealth(res.ok ? "ok" : "fora do ar"))
      .catch(() => setHealth("fora do ar"));
  }, []);

  return (
    <main className="app">
      <h1>Treino Híbrido</h1>
      <p className="status">Servidor: {health}</p>
    </main>
  );
}
