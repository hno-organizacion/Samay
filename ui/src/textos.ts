import type { Motivo, Red, Tema } from "./api";

export const REDES: Record<Red, string> = { youtube: "YouTube Shorts", instagram: "Instagram", facebook: "Facebook", x: "X (Twitter)", tiktok: "TikTok" };
export const MOTIVOS: Record<Motivo, string> = {
  descansar: "Descansar", aburrimiento: "Pasar el aburrimiento", postergar: "Postergar algo",
  compania: "Sentir compañía", informarme: "Informarme", costumbre: "Fue costumbre",
};
export const USOS = [
  { nombre: "A propósito", detalle: "Entraste, miraste y nada indicó piloto automático." },
  { nombre: "Uno tras otro", detalle: "Seguiste bajando sin cortar." },
  { nombre: "Zapping", detalle: "Saltaste cada 1 a 3 segundos, buscando algo mejor." },
] as const;

export const CONSEJOS = [
  "Levantá la vista y mirá algo que esté lejos durante unos segundos.",
  "Parate y serví un vaso de agua. El video puede esperar.",
  "Preguntate: ¿a qué había entrado? Si ya está, podés salir.",
  "Escribile a una persona en vez de mirar a muchas.",
  "Cerrá la pestaña ahora. Si era importante, la vas a volver a buscar.",
  "Elegí uno para terminar de ver y que sea el último.",
  "Dejá las manos quietas un momento y respirá hondo tres veces.",
  "Anotá lo que estabas por hacer antes de entrar. Empezá por lo más chico.",
];
export const CONSEJOS_DESCANSO = [
  "Parate, estirá la espalda y caminá un poco.",
  "Mirá por la ventana hasta encontrar algo que no habías notado.",
  "Serví agua y tomala lejos de la pantalla.",
];

/** Solo asociaciones publicadas, dichas como asociaciones. */
const NGUYEN = "Nguyen y otros, Psychological Bulletin, 2025";
const TANG = "Tang y otros, JMIR, 2026";
export const CONSECUENCIAS = [
  { texto: "Quienes ven más videos cortos tienden a sostener peor la atención.", fuente: NGUYEN },
  { texto: "Un mayor consumo de videos cortos se asocia con más dificultad para frenar impulsos.", fuente: NGUYEN },
  { texto: "Más uso de videos cortos aparece junto con más estrés.", fuente: NGUYEN },
  { texto: "El uso de videos cortos se asocia, de forma leve, con más ansiedad.", fuente: TANG },
];

export const TEMAS: { id: Tema; nombre: string; detalle: string }[] = [
  { id: "samay", nombre: "Samay", detalle: "Limpio y sereno. Sigue el modo claro u oscuro de Windows." },
  { id: "clasico", nombre: "Clásico", detalle: "Ventanas grises y barra azul." },
  { id: "terminal", nombre: "Terminal", detalle: "Letras verdes sobre negro." },
  { id: "papel", nombre: "Papel", detalle: "Cuadrícula celeste y colores cálidos." },
  { id: "dulce", nombre: "Dulce", detalle: "Rosas, lilas y estrellas de píxeles." },
];

export function duracion(seg: number): string {
  const m = Math.round(seg / 60);
  if (seg > 0 && m === 0) return "menos de 1 min";
  if (m < 60) return `${m}\u00a0min`;
  return m % 60 ? `${Math.floor(m / 60)}\u00a0h\u00a0${m % 60}\u00a0min` : `${m / 60}\u00a0h`;
}
export const suma = (u: readonly number[]) => u.reduce((a, b) => a + b, 0);
export const hora = (h: number) => `${h} h`;
export const reloj = (min: number) => `${String(Math.floor(min / 60)).padStart(2, "0")}:${String(min % 60).padStart(2, "0")}`;
export const fecha = (iso: string, o: Intl.DateTimeFormatOptions) => new Date(`${iso}T12:00:00`).toLocaleDateString("es-AR", o);
export const azar = <T,>(l: readonly T[]): T => l[Math.floor(Math.random() * l.length)];
