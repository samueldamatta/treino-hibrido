export type Etapa = "base" | "consolidacao" | "alvo";
export type TipoBloco =
  | "aquecimento"
  | "meta_de_repeticao"
  | "bi_set"
  | "super_set"
  | "drop_set"
  | "seis_pesada_doze_leve";
export type Estado = "pendente" | "concluido" | "pulado";

export type ResumoTreino = { id: number; letra: string; grupo: string; concluido_em: string | null };
export type Semana = { numero: number; etapa: Etapa; concluida: boolean; treinos: ResumoTreino[] };
export type Programa = { semanas: Semana[] };

export type Exercicio = { id: string; nome: string; video: string | null; com_carga: boolean };
export type Campos = {
  kg: number | null;
  repeticoes: number | null;
  kg_leve: number | null;
  repeticoes_leve: number | null;
};
export type Serie = Campos & { numero: number };
export type Alvo = { series: number | null; repeticoes: string | null };
// referencia: Prescrição de onde veio a carga quando as repetições-alvo são outras.
export type Sugestao = { kg: number; kg_leve: number | null; referencia: Alvo | null };
export type Prescricao = Alvo & {
  id: number;
  estado: Estado;
  exercicio: Exercicio;
  series_feitas: Serie[];
  sugestao: Sugestao | null;
  // Maior carga do Exercício fora desta Prescrição.
  recorde: number | null;
};
export type Bloco = { tipo: TipoBloco; intervalo_seg: number; prescricoes: Prescricao[] };
export type Treino = {
  id: number;
  semana: number;
  letra: string;
  grupo: string;
  concluido_em: string | null;
  blocos: Bloco[];
};

// programa: ordem de import, para não misturar a Semana 1 de Programas diferentes.
export type PontoSemana = { programa: number; semana: number; kg: number };
export type Evolucao = {
  exercicio: { id: string; nome: string };
  recorde: number | null;
  semanas: PontoSemana[];
};

export class ErroApi extends Error {
  constructor(public status: number) {
    super(`HTTP ${status}`);
  }
}

async function enviar(metodo: string, url: string, corpo?: unknown): Promise<Response> {
  const res = await fetch(url, {
    method: metodo,
    // Termina de salvar mesmo se a página for fechada ou recarregada.
    keepalive: metodo !== "GET",
    headers: corpo === undefined ? undefined : { "Content-Type": "application/json" },
    body: corpo === undefined ? undefined : JSON.stringify(corpo),
  });
  // Sessão de login expirou: recarregar cai na tela de login.
  if (res.status === 401) location.reload();
  if (!res.ok) throw new ErroApi(res.status);
  return res;
}

export const api = {
  programa: () => enviar("GET", "/api/programa").then((r) => r.json() as Promise<Programa>),
  treino: (id: number) => enviar("GET", `/api/treinos/${id}`).then((r) => r.json() as Promise<Treino>),
  concluirTreino: (id: number, feito: boolean) =>
    enviar(feito ? "PUT" : "DELETE", `/api/treinos/${id}/conclusao`),
  concluirExercicio: (prescricao: number, feito: boolean) =>
    enviar(feito ? "PUT" : "DELETE", `/api/prescricoes/${prescricao}/conclusao`),
  trocarVideo: (exercicio: string, video: string | null) =>
    enviar("PUT", `/api/exercicios/${exercicio}/video`, { video }),
  evolucao: (exercicio: string) =>
    enviar("GET", `/api/exercicios/${encodeURIComponent(exercicio)}/evolucao`).then((r) => r.json() as Promise<Evolucao>),
  registrarSerie: (prescricao: number, numero: number, serie: Campos) =>
    enviar("PUT", `/api/prescricoes/${prescricao}/series/${numero}`, serie),
};

export const ETAPAS: Record<Etapa, string> = { base: "Base", consolidacao: "Consolidação", alvo: "Alvo" };

export const TIPOS: Record<TipoBloco, string> = {
  aquecimento: "Aquecimento",
  meta_de_repeticao: "Meta de repetição",
  bi_set: "Bi-set",
  super_set: "Super-set",
  drop_set: "Drop-set",
  seis_pesada_doze_leve: "6 pesada/12 leve",
};

export function textoPrescricao(p: Alvo): string | null {
  if (p.series === null || p.repeticoes === null) return null;
  return `${p.series} × ${p.repeticoes === "falha" ? "até a falha" : p.repeticoes}`;
}

export function formatarKg(kg: number): string {
  return kg.toLocaleString("pt-BR", { maximumFractionDigits: 2, useGrouping: false });
}

export function textoIntervalo(seg: number): string {
  return seg >= 120 && seg % 60 === 0 ? `${seg / 60} min` : `${seg} s`;
}

export function formatarData(iso: string): string {
  return new Date(iso).toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit" });
}
