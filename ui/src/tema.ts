import type { Tema } from "./api";
/** Aplica el tema y lo recuerda, para que la ventana no parpadee con otro al abrir. */
export function ponerTema(t: Tema) {
  document.documentElement.dataset.tema = t;
  try { localStorage.setItem("tema", t); } catch { /* sin memoria, se aplica al cargar */ }
}
export function temaRecordado() {
  try { const t = localStorage.getItem("tema"); if (t) document.documentElement.dataset.tema = t; } catch { /* nada */ }
}
