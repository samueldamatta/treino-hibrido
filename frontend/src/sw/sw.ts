/// <reference lib="webworker" />
import { estrategia } from "./estrategia";

const sw = self as unknown as ServiceWorkerGlobalScope;
const CACHE = "treino-hibrido-v1";
// Toda tela do app é o mesmo index.html, guardado sob esta chave.
const PAGINA = "/";

sw.addEventListener("install", (evento) => {
  evento.waitUntil(caches.open(CACHE).then((c) => c.add(PAGINA)).then(() => sw.skipWaiting()));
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
  const { request } = evento;
  switch (estrategia(request, sw.location.origin)) {
    case "cache-primeiro":
      evento.respondWith(cachePrimeiro(request));
      break;
    case "rede-primeiro":
      evento.respondWith(redePrimeiro(request));
      break;
  }
});

async function cachePrimeiro(request: Request): Promise<Response> {
  const cache = await caches.open(CACHE);
  const guardada = await cache.match(request);
  if (guardada) return guardada;
  const resposta = await fetch(request);
  if (resposta.ok) await cache.put(request, resposta.clone());
  return resposta;
}

async function redePrimeiro(request: Request): Promise<Response> {
  const cache = await caches.open(CACHE);
  try {
    const resposta = await fetch(request);
    if (resposta.ok) await cache.put(PAGINA, resposta.clone());
    return resposta;
  } catch (erro) {
    const guardada = await cache.match(PAGINA);
    if (guardada) return guardada;
    throw erro;
  }
}
