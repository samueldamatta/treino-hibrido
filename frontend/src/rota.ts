import { useEffect, useState } from "react";

// Navegação pelo hash: o botão voltar do celular funciona sem servidor saber das rotas.
export type Rota = { tela: "inicio" } | { tela: "semana"; numero: number } | { tela: "treino"; id: number };

function ler(): Rota {
  const [, tela, valor] = location.hash.split("/");
  const n = Number(valor);
  if (tela === "semana" && Number.isInteger(n)) return { tela, numero: n };
  if (tela === "treino" && Number.isInteger(n)) return { tela, id: n };
  return { tela: "inicio" };
}

export function useRota(): Rota {
  const [rota, setRota] = useState(ler);
  useEffect(() => {
    const mudou = () => {
      setRota(ler());
      window.scrollTo(0, 0);
    };
    window.addEventListener("hashchange", mudou);
    return () => window.removeEventListener("hashchange", mudou);
  }, []);
  return rota;
}

export function ir(hash: string) {
  location.hash = hash;
}
