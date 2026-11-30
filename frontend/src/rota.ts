import { useEffect, useState } from "react";

// Navegação pelo hash: o botão voltar do celular funciona sem servidor saber das rotas.
export type Rota =
  | { tela: "inicio" }
  | { tela: "semana"; numero: number }
  | { tela: "treino"; id: number }
  // treino: de onde se veio, para o voltar.
  | { tela: "exercicio"; id: string; treino?: number };

function ler(): Rota {
  const [, tela, valor, origem] = location.hash.split("/");
  const n = Number(valor);
  if (tela === "semana" && Number.isInteger(n)) return { tela, numero: n };
  if (tela === "treino" && Number.isInteger(n)) return { tela, id: n };
  if (tela === "exercicio" && valor) {
    const treino = Number(origem);
    try {
      return { tela, id: decodeURIComponent(valor), treino: origem && Number.isInteger(treino) ? treino : undefined };
    } catch {
      return { tela: "inicio" };
    }
  }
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
