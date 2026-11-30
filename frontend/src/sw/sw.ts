/// <reference lib="webworker" />
import { estrategia } from "./estrategia";

const sw = self as unknown as ServiceWorkerGlobalScope;
const CACHE = "treino-hibrido-v1";
// Toda tela do app é o mesmo index.html, guardado sob esta chave.
const PAGINA = "/";
// Rede lenta na academia: depois disso abre a versão guardada.
const ESPERA_REDE_MS = 3000;

sw.addEventListener("install", (evento) => {
  evento.waitUntil(guardarPagina().then(() => sw.skipWaiting()));
});

sw.addEventListener("activate", (evento) => {
  evento.waitUntil(
    caches
      .keys()
      .then((nomes) => Promise.all(nomes.filter((n) => n !== CACHE).map((n) => caches.delete(n))))
      .then(() => sw.clients.claim()),
  );
});

sw.addEventListener("fetch", (evento) => {
  const pedido = evento.request;
  switch (estrategia(pedido, sw.location.origin)) {
    case "cache-primeiro":
      evento.respondWith(cachePrimeiro(pedido));
      break;
    case "rede-primeiro":
      evento.respondWith(redePrimeiro(pedido));
      break;
  }
});

// Na primeira visita a página carrega antes do SW existir; guarda já o JS e o CSS dela.
async function guardarPagina(): Promise<void> {
  const cache = await caches.open(CACHE);
  const resposta = await fetch(PAGINA);
  if (!guardavel(resposta)) return;
  const html = await resposta.clone().text();
  await cache.put(PAGINA, resposta);
  const assets = [...new Set(html.match(/\/assets\/[^"']+/g) ?? [])];
  await cache.addAll(assets);
}

async function cachePrimeiro(pedido: Request): Promise<Response> {
  const cache = await caches.open(CACHE);
  const guardada = await cache.match(pedido);
  if (guardada) return guardada;
  const resposta = await fetch(pedido);
  if (guardavel(resposta)) await cache.put(pedido, resposta.clone());
  return resposta;
}

async function redePrimeiro(pedido: Request): Promise<Response> {
  const cache = await caches.open(CACHE);
  const rede = fetch(pedido).then(async (resposta) => {
    if (guardavel(resposta)) await cache.put(PAGINA, resposta.clone());
    return resposta;
  });
  const limite = new Promise<undefined>((ok) => setTimeout(ok, ESPERA_REDE_MS));
  try {
    const resposta = await Promise.race([rede, limite]);
    if (resposta) return resposta;
  } catch {
    // Sem internet: cai no cache abaixo.
  }
  return (await cache.match(PAGINA)) ?? rede;
}

// Safari recusa servir numa navegação uma resposta que veio de redirect.
function guardavel(resposta: Response): boolean {
  return resposta.ok && !resposta.redirected;
}
