import { useEffect, useState } from "react";

export type Tema = "dark" | "light";
const CHAVE = "treino-hibrido:tema";
// Cor da barra do navegador no celular, igual ao `bg` de cada tema.
const COR_BARRA: Record<Tema, string> = { dark: "#0b0f0a", light: "#f3f5ec" };

function lerSalvo(): Tema {
  try {
    return localStorage.getItem(CHAVE) === "light" ? "light" : "dark";
  } catch {
    return "dark";
  }
}

// Escuro é o padrão: o app é usado na academia, muitas vezes com pouca luz.
export function useTema(): [Tema, () => void] {
  const [tema, setTema] = useState<Tema>(lerSalvo);
  useEffect(() => {
    document.documentElement.dataset.theme = tema;
    document.querySelector('meta[name="theme-color"]')?.setAttribute("content", COR_BARRA[tema]);
    try {
      localStorage.setItem(CHAVE, tema);
    } catch {
      // Sem localStorage (aba anônima restrita): o tema vale só nesta visita.
    }
  }, [tema]);
  return [tema, () => setTema((t) => (t === "dark" ? "light" : "dark"))];
}

const LARGO = "(min-width: 1024px)";

// Desktop: duas colunas e o timer no painel lateral em vez da barra flutuante.
export function useLargo(): boolean {
  const [largo, setLargo] = useState(() => window.matchMedia(LARGO).matches);
  useEffect(() => {
    const mq = window.matchMedia(LARGO);
    const mudou = () => setLargo(mq.matches);
    mq.addEventListener("change", mudou);
    return () => mq.removeEventListener("change", mudou);
  }, []);
  return largo;
}
