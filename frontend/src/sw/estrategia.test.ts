import { describe, expect, it } from "vitest";
import { estrategia } from "./estrategia";

const ORIGEM = "https://treinohibridoapp.com.br";

function pedido(caminho: string, opcoes: { method?: string; mode?: string } = {}) {
  return {
    url: caminho.startsWith("http") ? caminho : ORIGEM + caminho,
    method: opcoes.method ?? "GET",
    mode: opcoes.mode ?? "cors",
  };
}

describe("estrategia do service worker", () => {
  it("assets estáticos saem do cache primeiro", () => {
    expect(estrategia(pedido("/assets/index-a1b2c3.js"), ORIGEM)).toBe("cache-primeiro");
  });

  it("abrir uma tela busca na rede e cai no cache sem internet", () => {
    expect(estrategia(pedido("/semana/3", { mode: "navigate" }), ORIGEM)).toBe("rede-primeiro");
  });

  it("a API nunca passa pelo cache, nem numa navegação", () => {
    expect(estrategia(pedido("/api/programa"), ORIGEM)).toBe("ignorar");
    expect(estrategia(pedido("/api/sessao", { mode: "navigate" }), ORIGEM)).toBe("ignorar");
  });

  it("registrar uma Série (PUT) não é interceptado", () => {
    expect(estrategia(pedido("/assets/x.js", { method: "PUT" }), ORIGEM)).toBe("ignorar");
    expect(estrategia(pedido("/api/prescricoes/1/series/2", { method: "PUT" }), ORIGEM)).toBe(
      "ignorar",
    );
  });

  it("outras origens (vídeos, fontes externas) não são interceptadas", () => {
    expect(estrategia(pedido("https://www.youtube.com/embed/abc"), ORIGEM)).toBe("ignorar");
  });
});
