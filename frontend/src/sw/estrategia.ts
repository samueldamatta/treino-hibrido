export type Estrategia = "cache-primeiro" | "rede-primeiro" | "ignorar";

type Pedido = { url: string; method: string; mode: string };

// Registrar Série exige internet (sem fila offline): a API e escritas nunca passam pelo cache.
export function estrategia(pedido: Pedido, origem: string): Estrategia {
  const url = new URL(pedido.url);
  if (pedido.method !== "GET" || url.origin !== origem || url.pathname.startsWith("/api/")) {
    return "ignorar";
  }
  // Os nomes em /assets levam hash do conteúdo, então nunca ficam velhos.
  if (url.pathname.startsWith("/assets/")) return "cache-primeiro";
  if (pedido.mode === "navigate") return "rede-primeiro";
  return "ignorar";
}
