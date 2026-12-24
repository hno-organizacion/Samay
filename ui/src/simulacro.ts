import muestra from "./muestra.json";
import type { Ajustes } from "./api";
const q = new URLSearchParams(location.search);
let ajustes: Ajustes = {
  bienvenida_hecha: !q.has("nuevo"), tema: (q.get("tema") ?? "samay") as Ajustes["tema"], redes: ["youtube", "instagram", "facebook", "x", "tiktok"], zapping_seg: 60, enganche_seg: 120,
  pausa_min: 60, limite_min: 60, noche_activa: true, noche_desde: 1410, preguntar_motivo: true, modo_prueba: false,
  actividades: [{ nombre: "Caminar", minutos: 30 }, { nombre: "Tocar la guitarra", minutos: 45 }],
};
export function simular(orden: string, d?: Record<string, any>): unknown {
  switch (orden) {
    case "resumen": {
      const r = structuredClone((muestra as any)[String(d!.dias)]);
      if (q.has("vacio")) Object.assign(r, { uso: [0, 0, 0], pantalla: 0, redes: [], motivos: {}, habito: null, comparacion: null, horas: r.horas.map(() => [0, 0, 0]), dias: r.dias.map((x: any) => ({ ...x, uso: [0, 0, 0], hay_datos: false })) });
      return r;
    }
    case "leer_ajustes": return { ajustes, inicio_automatico: false, paciencia: true, ilegible: false, pausado: q.has("pausado") };
    case "guardar_ajustes": case "terminar_bienvenida": return (ajustes = { ...d!.ajustes, bienvenida_hecha: true });
    case "aviso_actual": {
      const t = q.get("tipo") ?? "scroll";
      return { aviso: t === "scroll" ? { tipo: t, red: "youtube", patron: q.get("patron") ?? "zapping", minutos: 2 } : { tipo: t, minutos: 60 }, tema: ajustes.tema };
    }
    case "responder": return d!.decision !== "noera";
    case "inicio_automatico": return d!.si;
    case "lector": return { gestos: 128, navegador: true, barra: true, red: "youtube", hace_seg: 4, patron: "zapping" };
    case "exportar": return "Resumen de Samay 2026-12-24.txt";
  }
}
