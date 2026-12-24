import { useEffect, useState } from "react";
import { pedir, type Ajustes, type Borrado, type Lector, type VistaAjustes } from "./api";
import { REDES } from "./textos";
import { CampoActividades, CampoRedes, CampoSensibilidad, CampoTema, CampoTiempos } from "./Campos";

const BORRADOS: [string, Borrado, string][] = [
  ["Borrar lo de hoy", { que: "dias", dias: 1 }, "Se borran los tiempos y las respuestas de hoy."],
  ["Borrar los últimos 7 días", { que: "dias", dias: 7 }, "Se borran los tiempos y las respuestas de los últimos 7 días."],
  ["Borrar solo las respuestas", { que: "motivos" }, "Se borra todo lo que respondiste sobre qué buscabas. Los tiempos quedan."],
  ["Borrar todo el registro", { que: "todo" }, "Se borran todos los tiempos, las respuestas y la semana de observación. Tus ajustes quedan."],
];

const GRUPOS = [["avisos", "Avisos"], ["tiempo", "Tiempo"], ["tema", "Apariencia"], ["datos", "Tus datos"], ["probar", "Probar"]] as const;
const EJEMPLOS = [["scroll", "Scroll"], ["descanso", "Descanso"], ["limite", "Límite diario"], ["noche", "Hora de dormir"]];

export function Ajustar({ v, recargar }: { v: VistaAjustes; recargar: () => void }) {
  const [a, setA] = useState(v.ajustes);
  const [grupo, setGrupo] = useState<(typeof GRUPOS)[number][0]>((new URLSearchParams(location.search).get("grupo") as "avisos") ?? "avisos");
  const [estado, setEstado] = useState("");
  const [confirmar, setConfirmar] = useState<number | null>(null);
  useEffect(() => {
    if (!estado) return;
    const t = setTimeout(() => setEstado(""), 3500);
    return () => clearTimeout(t);
  }, [estado]);
  const hacer = (p: Promise<unknown>, bien: string) => p.then(() => { setEstado(bien); recargar(); }, (e) => setEstado(`No se pudo: ${e}`));
  const cambiar = (c: Partial<Ajustes>) => {
    const n = { ...a, ...c };
    if (!n.redes.length) return setEstado("Dejá al menos una red elegida.");
    setA(n);
    hacer(pedir("guardar_ajustes", { ajustes: n }), "Guardado");
  };
  return (
    <div className="ajustes">
      <nav className="indice" aria-label="Ajustes">
        {GRUPOS.map(([id, t]) => <button key={id} aria-current={grupo === id ? "true" : undefined} onClick={() => { setGrupo(id); setConfirmar(null); }}>{t}</button>)}
      </nav>
      <div className="grupo-ajustes">
        {grupo === "avisos" && (
          <>
            <section><h2>¿Cuándo te aviso?</h2><CampoSensibilidad a={a} cambiar={cambiar} />
              {v.paciencia && <p className="ayuda">En las redes donde marcaste «No era eso» espero un poco más. <button className="suave" onClick={() => hacer(pedir("olvidar_correcciones"), "Volvió al tiempo original")}>Volver al tiempo original</button></p>}
            </section>
            <section><h2>Redes que cuido</h2><CampoRedes a={a} cambiar={cambiar} /></section>
            <section className="opciones columna-op">
              <label className="tilde"><input type="checkbox" checked={a.preguntar_motivo} onChange={(e) => cambiar({ preguntar_motivo: e.target.checked })} /><span>A veces, preguntarme qué estaba buscando</span></label>
              <label className="tilde"><input type="checkbox" checked={v.inicio_automatico} onChange={(e) => hacer(pedir("inicio_automatico", { si: e.target.checked }), "Guardado")} /><span>Abrir Samay al encender la computadora</span></label>
            </section>
            <section>
              <h2>Semana de observación</h2>
              <p>Samay mide 7 días sin avisarte. Con eso puede estimar después cuánto tiempo recuperaste.</p>
              <div className="fila">
                <button onClick={() => hacer(pedir("observar", { si: true }), "Empezó la observación: 7 días sin avisos")}>Empezar una semana</button>
                <button onClick={() => hacer(pedir("observar", { si: false }), "Los avisos están activos")}>Cancelar la observación</button>
              </div>
            </section>
          </>
        )}
        {grupo === "tiempo" && (
          <>
            <section><h2>Tiempo en pantalla</h2><CampoTiempos a={a} cambiar={cambiar} /></section>
            <section><h2>Lo que te gustaría hacer más</h2><p>Se usa para mostrarte a qué equivale el tiempo en automático.</p><CampoActividades a={a} cambiar={cambiar} /></section>
          </>
        )}
        {grupo === "tema" && <section><h2>Tema</h2><p>Cambia esta ventana y los avisos.</p><CampoTema a={a} cambiar={cambiar} /></section>}
        {grupo === "datos" && (
          <section>
            <h2>Tus datos</h2>
            <p>Están cifrados en esta computadora y no salen de acá. Lo que tenga más de un año se borra solo.</p>
            {confirmar === null ? (
              <div className="lista-botones">{BORRADOS.map(([t], i) => <button key={t} onClick={() => setConfirmar(i)}>{t}</button>)}</div>
            ) : (
              <div className="confirmar" role="alertdialog" aria-label={BORRADOS[confirmar][0]}>
                <p>{BORRADOS[confirmar][2]} No se puede recuperar.</p>
                <div className="fila">
                  <button className="fuerte" onClick={() => { hacer(pedir("borrar", { pedido: BORRADOS[confirmar][1] }), "Borrado"); setConfirmar(null); }}>{BORRADOS[confirmar][0]}</button>
                  <button autoFocus onClick={() => setConfirmar(null)}>Cancelar</button>
                </div>
              </div>
            )}
          </section>
        )}
        {grupo === "probar" && (
          <>
            <section><h2>Ver un aviso de ejemplo</h2><div className="fila">{EJEMPLOS.map(([tipo, t]) => <button key={tipo} onClick={() => pedir("aviso_ejemplo", { tipo })}>{t}</button>)}</div></section>
            <section><h2>Probarlo de verdad</h2>
              <label className="tilde"><input type="checkbox" checked={a.modo_prueba} onChange={(e) => cambiar({ modo_prueba: e.target.checked })} /><span>Tiempos cortos<small>Avisa a los 15 o 30 segundos. Apagalo cuando termines.</small></span></label>
            </section>
            <section><h2>Qué está detectando</h2><Leer /></section>
          </>
        )}
      </div>
      <p role="status" className="guardado">{estado}</p>
    </div>
  );
}

/** Para comprobar la detección en cada computadora: se deja a la vista mientras se usa el navegador. */
function Leer() {
  const [l, setL] = useState<Lector | null>(null);
  useEffect(() => {
    const leer = () => { pedir<Lector>("lector").then(setL); };
    leer();
    const t = setInterval(leer, 1000);
    return () => clearInterval(t);
  }, []);
  if (!l) return null;
  return (
    <dl className="lector">
      <dt>Gestos detectados</dt><dd>{l.gestos}</dd>
      <dt>Navegador</dt><dd>{!l.navegador ? "Todavía no se vio ninguno" : l.barra ? "Se lee la dirección" : "Se ve, pero no se pudo leer la dirección"}</dd>
      <dt>Última red</dt><dd>{l.red ? `${REDES[l.red]}, hace ${l.hace_seg} s` : "Ninguna"}</dd>
      <dt>Último patrón</dt><dd>{l.patron === "zapping" ? "Zapping" : l.patron === "enganche" ? "Enganche" : "Ninguno"}</dd>
    </dl>
  );
}
