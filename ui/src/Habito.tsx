import { useCallback, useEffect, useState } from "react";
import { pedir, type Actividad, type Motivo, type Resumen } from "./api";
import { duracion, fecha, hora, MOTIVOS, REDES, suma, USOS } from "./textos";
import { Cinta, Columnas } from "./Graficos";
import { Exportar } from "./Exportar";

const PERIODOS = [[1, "Hoy"], [7, "7 días"], [30, "30 días"]] as const;
const FRASE: Record<number, string> = { 1: "Hoy", 7: "En 7 días", 30: "En 30 días" };
const VISTAS = [["cuando", "Cuándo"], ["donde", "Dónde"], ["porque", "Por qué"], ["cambio", "Qué cambió"]] as const;

export function useResumen(dias: number) {
  const [r, setR] = useState<Resumen | null>(null);
  const cargar = useCallback(() => { pedir<Resumen>("resumen", { dias }).then(setR); }, [dias]);
  useEffect(() => {
    cargar();
    const t = setInterval(cargar, 30_000);
    addEventListener("focus", cargar);
    return () => { clearInterval(t); removeEventListener("focus", cargar); };
  }, [cargar]);
  return r;
}

export function Habito({ actividades }: { actividades: Actividad[] }) {
  const [dias, setDias] = useState(7);
  const [ver, setVer] = useState<(typeof VISTAS)[number][0]>((new URLSearchParams(location.search).get("ver") as "cuando") ?? "cuando");
  const [exportar, setExportar] = useState(false);
  const r = useResumen(dias);
  if (!r) return null;

  const total = suma(r.uso);
  const automatico = r.uso[1] + r.uso[2];
  return (
    <>
      <div className="grupo" role="group" aria-label="Período">
        {PERIODOS.map(([n, t]) => <button key={n} aria-pressed={dias === n} onClick={() => setDias(n)}>{t}</button>)}
      </div>

      <section className="apertura">
        {total === 0 ? (
          <>
            <h1>Todavía no hay nada para mostrar.</h1>
            <p>Usá el navegador como siempre. Tu tiempo en redes va a aparecer acá solo.</p>
          </>
        ) : (
          <>
            <h1>{FRASE[dias]}: {duracion(total)} en redes{automatico > 0 && <>, {duracion(automatico)} en automático</>}</h1>
            <Cinta uso={r.uso} />
          </>
        )}
      </section>

      {total > 0 && (
        <section>
          <div className="solapas" role="tablist" aria-label="Detalle">
            {VISTAS.map(([id, t]) => <button key={id} role="tab" id={`t-${id}`} aria-selected={ver === id} aria-controls="detalle" onClick={() => setVer(id)}>{t}</button>)}
          </div>
          <div className="solapa" role="tabpanel" id="detalle" aria-labelledby={`t-${ver}`}>
            {ver === "cuando" && <><PorHora r={r} />{dias > 1 && <PorDia r={r} />}</>}
            {ver === "donde" && <div className="dos"><PorRed r={r} /><Equivale seg={automatico} actividades={actividades} /></div>}
            {ver === "porque" && <><Origen r={r} /><Acompanar /></>}
            {ver === "cambio" && <Recuperado r={r} />}
          </div>
        </section>
      )}

      {total > 0 && (
        <section>
          {exportar ? <><h2>Resumen para compartir</h2><Exportar r={r} cerrar={() => setExportar(false)} /></>
            : <p className="fila"><button onClick={() => setExportar(true)}>Preparar un resumen para compartir</button><small>Samay no lo envía a ningún lado.</small></p>}
        </section>
      )}
    </>
  );
}

function PorDia({ r }: { r: Resumen }) {
  const cada = r.dias.length > 10 ? 5 : 1;
  return (
    <section>
      <h2>Día por día</h2>
      <Columnas nombre="Día" datos={r.dias.map((d, i) => ({
        clave: d.fecha, uso: d.uso, falta: !d.hay_datos,
        corta: (r.dias.length - 1 - i) % cada ? "" : fecha(d.fecha, cada > 1 ? { day: "numeric", month: "numeric" } : { weekday: "short", day: "numeric" }),
        larga: fecha(d.fecha, { weekday: "long", day: "numeric", month: "long" }),
      }))} />
    </section>
  );
}

function PorHora({ r }: { r: Resumen }) {
  return (
    <section>
      <h2>A qué hora</h2>
      <Columnas nombre="Hora" datos={r.horas.map((uso, h) => ({ clave: String(h), uso, corta: h % 3 ? "" : hora(h), larga: `De ${h} a ${(h + 1) % 24} h` }))} />
    </section>
  );
}

function PorRed({ r }: { r: Resumen }) {
  const max = Math.max(...r.redes.map((x) => suma(x.uso)));
  return (
    <section>
      <h2>En qué red</h2>
      <ul className="redes">
        {r.redes.map(({ red, uso }) => (
          <li key={red} title={USOS.map((u, i) => `${u.nombre}: ${duracion(uso[i])}`).join("\n")}>
            <span>{REDES[red]}</span><b>{duracion(suma(uso))}</b>
            <div className="barra-red" style={{ width: `${(suma(uso) / max) * 100}%` }}>{uso.map((v, i) => v > 0 && <span key={i} className={`u${i}`} style={{ flexGrow: v }} />)}</div>
          </li>
        ))}
      </ul>
    </section>
  );
}

function Equivale({ seg, actividades }: { seg: number; actividades: Actividad[] }) {
  const lista = actividades.map((a) => ({ ...a, veces: Math.floor(seg / 60 / a.minutos) })).filter((a) => a.veces > 0);
  return (
    <section>
      <h2>A qué equivale</h2>
      {lista.length ? (
        <>
          <p>En {duracion(seg)} de uso automático entran, por ejemplo:</p>
          <ul className="equivale">{lista.map((a) => <li key={a.nombre}><b>{a.veces}</b> {a.veces === 1 ? "vez" : "veces"} {a.nombre.toLocaleLowerCase("es")}<small>{a.minutos} min cada una</small></li>)}</ul>
        </>
      ) : <p>{actividades.length ? "El tiempo en automático todavía no alcanza para ninguna de tus actividades." : "Agregá en Ajustes las actividades que te gustaría hacer más."}</p>}
    </section>
  );
}

function Recuperado({ r }: { r: Resumen }) {
  const c = r.comparacion;
  return (
    <section>
      <h2>Tiempo recuperado</h2>
      {c ? (
        <>
          <p className="grande">{c.diferencia_total > 60 ? `Cerca de ${duracion(c.diferencia_total)} menos` : c.diferencia_total < -60 ? `Cerca de ${duracion(-c.diferencia_total)} más` : "Casi igual que antes"}</p>
          <p>Es una estimación. Compara tus últimos {c.dias} días con registro ({duracion(c.ahora)} por día en redes) con tu semana de observación ({duracion(c.antes)} por día).</p>
          {c.diferencia_total < -60 && <p>Hay semanas así. Puede ayudarte mirar a qué hora se concentró.</p>}
        </>
      ) : <p>{r.observando ? "Va a aparecer unos días después de terminar la semana de observación." : "Para estimarlo hace falta una semana de observación con la que comparar, y al menos tres días después. Podés empezarla en Ajustes, en «Avisos»."}</p>}
    </section>
  );
}

function Origen({ r }: { r: Resumen }) {
  const lista = (Object.entries(r.motivos) as [Motivo, number][]).sort((a, b) => b[1] - a[1]);
  const max = lista[0]?.[1] ?? 1;
  return (
    <section>
      <h2>Qué estabas buscando</h2>
      {lista.length ? (
        <>
          {r.habito && <p className="grande">Cuando marcaste «{MOTIVOS[r.habito.motivo].toLocaleLowerCase("es")}», casi siempre fue entre las {r.habito.desde} y las {r.habito.hasta} h.</p>}
          <ul className="origen">{lista.map(([m, n]) => <li key={m}><span>{MOTIVOS[m]}</span><b>{n}</b><i style={{ width: `${(n / max) * 100}%` }} /></li>)}</ul>
          <p>Son tus respuestas, contadas. Qué significan lo sabés vos.</p>
        </>
      ) : <p>A veces, después de un aviso, Samay te pregunta qué buscabas. Responder es opcional, y con el tiempo ayuda a ver de dónde sale el hábito.</p>}
    </section>
  );
}

function Acompanar() {
  return (
    <section>
      <details className="guia">
        <summary>Cómo acompañar a alguien con el mismo hábito</summary>
        <ul>
          <li>Contale tu experiencia antes de opinar sobre la suya.</li>
          <li>Preguntale qué encuentra ahí y qué le gustaría cambiar. Escuchá sin corregir.</li>
          <li>Proponele algo para hacer juntos, en vez de pedirle que deje el teléfono.</li>
          <li>Si el uso de pantallas le afecta el sueño, el trabajo o los vínculos, sugerile hablar con un profesional de la salud.</li>
        </ul>
      </details>
    </section>
  );
}
