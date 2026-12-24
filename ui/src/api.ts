import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Red = "youtube" | "instagram" | "facebook" | "x" | "tiktok";
export type Motivo = "descansar" | "aburrimiento" | "postergar" | "compania" | "informarme" | "costumbre";
export type Decision = "corto" | "sigo" | "noera" | "sinrespuesta";
/** Segundos: [elegido, enganche, zapping] */
export type PorUso = [number, number, number];
export type Tema = "samay" | "clasico" | "terminal" | "papel" | "dulce";
export type Actividad = { nombre: string; minutos: number };
export type Aviso =
  | { tipo: "scroll"; red: Red; patron: "zapping" | "enganche"; minutos: number }
  | { tipo: "descanso" | "limite"; minutos: number }
  | { tipo: "noche" };
export type Ajustes = {
  bienvenida_hecha: boolean; tema: Tema; redes: Red[]; zapping_seg: number; enganche_seg: number;
  pausa_min: number; limite_min: number; noche_activa: boolean; noche_desde: number;
  preguntar_motivo: boolean; modo_prueba: boolean; actividades: Actividad[];
};
export type VistaAjustes = { ajustes: Ajustes; inicio_automatico: boolean; paciencia: boolean; ilegible: boolean; pausado: boolean };
export type Resumen = {
  desde: string; hasta: string; uso: PorUso; pantalla: number;
  dias: { fecha: string; uso: PorUso; pantalla: number; hay_datos: boolean }[];
  redes: { red: Red; uso: PorUso }[];
  horas: PorUso[];
  comparacion: { antes: number; ahora: number; dias: number; diferencia_total: number } | null;
  observando: number | null;
  motivos: Partial<Record<Motivo, number>>;
  habito: { motivo: Motivo; desde: number; hasta: number; veces: number; de: number } | null;
};
export type Lector = { gestos: number; navegador: boolean; barra: boolean; red: Red | null; hace_seg: number | null; patron: "zapping" | "enganche" | null };
export type Borrado = { que: "todo" | "motivos" } | { que: "dias"; dias: number };

export const enApp = "__TAURI_INTERNALS__" in window;
export const vista: string = enApp
  ? (window as any).__TAURI_INTERNALS__.metadata.currentWindow.label
  : new URLSearchParams(location.search).get("vista") ?? "panel";

export async function pedir<T>(orden: string, datos?: Record<string, unknown>): Promise<T> {
  if (enApp) return invoke<T>(orden, datos);
  if (import.meta.env.DEV) return (await import("./simulacro")).simular(orden, datos) as T;
  throw new Error("Abrí Samay desde su ícono.");
}
export function alAvisar(evento: string, f: () => void): () => void {
  if (!enApp) return () => {};
  const p = listen(evento, f);
  return () => void p.then((soltar) => soltar());
}
