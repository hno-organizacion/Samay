import { useState } from "react";
import type { Actividad, Ajustes, Red } from "./api";
import { REDES, reloj, TEMAS } from "./textos";

type P = { a: Ajustes; cambiar: (c: Partial<Ajustes>) => void };

export function CampoRedes({ a, cambiar }: P) {
  return (
    <div className="opciones">
      {(Object.keys(REDES) as Red[]).map((r) => (
        <label key={r} className="tilde"><input type="checkbox" checked={a.redes.includes(r)}
          onChange={(e) => cambiar({ redes: e.target.checked ? [...a.redes, r] : a.redes.filter((x) => x !== r) })} /> {REDES[r]}</label>
      ))}
    </div>
  );
}

export function Elegir({ id, texto, ayuda, valor, opciones, alCambiar }: { id: string; texto: string; ayuda?: string; valor: number; opciones: [number, string][]; alCambiar: (n: number) => void }) {
  const lista = opciones.some(([n]) => n === valor) ? opciones : [...opciones, [valor, String(valor)] as [number, string]];
  return (
    <div className="campo">
      <label htmlFor={id}>{texto}{ayuda && <small>{ayuda}</small>}</label>
      <select id={id} value={valor} onChange={(e) => alCambiar(Number(e.target.value))}>{lista.map(([n, t]) => <option key={n} value={n}>{t}</option>)}</select>
    </div>
  );
}

const MIN = (l: number[], cero = "Sin aviso"): [number, string][] => [[0, cero], ...l.map((n): [number, string] => [n, n < 60 ? `${n} min` : n % 60 ? `${Math.floor(n / 60)} h ${n % 60} min` : `${n / 60} h`])];

export function CampoTiempos({ a, cambiar }: P) {
  return (
    <>
      <Elegir id="limite" texto="Límite diario en redes" ayuda="Un aviso al llegar. No bloquea nada." valor={a.limite_min} opciones={MIN([15, 30, 45, 60, 90, 120, 180])} alCambiar={(n) => cambiar({ limite_min: n })} />
      <Elegir id="pausa" texto="Recordarme descansar cada" ayuda="Cuenta el tiempo seguido en la computadora." valor={a.pausa_min} opciones={MIN([30, 45, 60, 90, 120])} alCambiar={(n) => cambiar({ pausa_min: n })} />
      <div className="campo">
        <label htmlFor="noche">Hora de dejar la pantalla<small>Un aviso por noche.</small></label>
        <span className="fila">
          <input id="noche" type="time" value={reloj(a.noche_desde)} disabled={!a.noche_activa}
            onChange={(e) => { const [h, m] = e.target.value.split(":").map(Number); if (!Number.isNaN(h + m)) cambiar({ noche_desde: h * 60 + m }); }} />
          <label className="tilde"><input type="checkbox" checked={a.noche_activa} onChange={(e) => cambiar({ noche_activa: e.target.checked })} /> Avisar</label>
        </span>
      </div>
    </>
  );
}

export function CampoActividades({ a, cambiar }: P) {
  const [nombre, setNombre] = useState("");
  const [minutos, setMinutos] = useState(30);
  const poner = (actividades: Actividad[]) => cambiar({ actividades });
  const agregar = () => {
    if (!nombre.trim() || !(minutos > 0)) return;
    poner([...a.actividades, { nombre: nombre.trim(), minutos }]);
    setNombre("");
  };
  return (
    <>
      <ul className="actividades">
        {a.actividades.map((x, i) => (
          <li key={i}>{x.nombre}, {x.minutos} min <button className="suave" aria-label={`Quitar ${x.nombre}`} onClick={() => poner(a.actividades.filter((_, k) => k !== i))}>Quitar</button></li>
        ))}
      </ul>
      {a.actividades.length < 5 && (
        <form className="fila" onSubmit={(e) => { e.preventDefault(); agregar(); }}>
          <input aria-label="Actividad" placeholder="Leer, cocinar, ver a alguien" maxLength={40} value={nombre} onChange={(e) => setNombre(e.target.value)} />
          <input aria-label="Minutos" type="number" min={1} max={1440} value={minutos || ""} onChange={(e) => setMinutos(Math.floor(Number(e.target.value)))} /> <span>min</span>
          <button>Agregar</button>
        </form>
      )}
    </>
  );
}

/** Tres niveles en lugar de dos listas de segundos. */
export const SENSIBILIDAD = [
  { nombre: "Suave", zapping_seg: 180, enganche_seg: 300, detalle: "Avisa a los 3 a 5 minutos." },
  { nombre: "Equilibrado", zapping_seg: 60, enganche_seg: 120, detalle: "Avisa al minuto o a los 2 minutos." },
  { nombre: "Atento", zapping_seg: 30, enganche_seg: 60, detalle: "Avisa a los 30 segundos o al minuto." },
];

export function CampoSensibilidad({ a, cambiar }: P) {
  const actual = SENSIBILIDAD.find((s) => s.zapping_seg === a.zapping_seg && s.enganche_seg === a.enganche_seg);
  return (
    <div className="tarjetas" role="radiogroup" aria-label="Cuándo avisar">
      {SENSIBILIDAD.map((s) => (
        <label key={s.nombre} className="tarjeta" data-si={s === actual || undefined}>
          <input type="radio" name="sensibilidad" checked={s === actual} onChange={() => cambiar({ zapping_seg: s.zapping_seg, enganche_seg: s.enganche_seg })} />
          <span><b>{s.nombre}</b><small>{s.detalle}</small></span>
        </label>
      ))}
    </div>
  );
}

export function CampoTema({ a, cambiar }: P) {
  return (
    <div className="tarjetas temas" role="radiogroup" aria-label="Tema">
      {TEMAS.map((t) => (
        <label key={t.id} className="tarjeta" data-si={a.tema === t.id || undefined}>
          <span className="muestra" data-tema={t.id} aria-hidden="true"><i /><b>Aa</b><em /><em /><em /></span>
          <input type="radio" name="tema" checked={a.tema === t.id} onChange={() => cambiar({ tema: t.id })} />
          <span><b>{t.nombre}</b><small>{t.detalle}</small></span>
        </label>
      ))}
    </div>
  );
}
