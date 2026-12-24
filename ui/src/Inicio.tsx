import { pedir, type VistaAjustes } from "./api";
import { useResumen } from "./Habito";
import { duracion, suma } from "./textos";

export function Inicio({ v, verMas, recargar }: { v: VistaAjustes; verMas: () => void; recargar: () => void }) {
  const hoy = useResumen(1);
  const semana = useResumen(7);
  if (!hoy || !semana) return null;
  const total = suma(hoy.uso);
  const auto = hoy.uso[1] + hoy.uso[2];
  const limite = v.ajustes.limite_min * 60;
  const estado = v.pausado ? "pausa" : hoy.observando ? "observa" : "activo";

  // La franja de 3 horas con más uso automático de la semana, si hay suficiente para decir algo.
  const porHora = semana.horas.map((h) => h[1] + h[2]);
  const franjas = porHora.map((_, i) => [0, 1, 2].reduce((s, k) => s + (porHora[i + k] ?? 0), 0)).slice(0, 22);
  const pico = franjas.indexOf(Math.max(...franjas));
  const hayPico = franjas[pico] >= 900;
  const act = v.ajustes.actividades.find((a) => auto / 60 >= a.minutos);

  return (
    <>
      <div className="estado-caja" data-estado={estado}>
        <i aria-hidden="true" />
        <p><b>{{ activo: "Samay está atento", observa: `Observando, día ${hoy.observando} de 7`, pausa: "Samay está en pausa" }[estado]}</b>
          <small>{{ activo: "Te avisa si el scroll se vuelve automático.", observa: "Mide sin avisarte, para comparar después.", pausa: "No mide ni avisa. Vuelve solo cuando pase la hora." }[estado]}</small></p>
        <button className={v.pausado ? "fuerte" : ""} onClick={() => pedir("pausar").then(recargar)}>{v.pausado ? "Reanudar" : "Pausar 1 hora"}</button>
      </div>

      <section className="apertura">
        <h1>{total === 0 ? "Hoy todavía no pasaste por las redes" : <>Hoy: {duracion(total)} en redes</>}</h1>
        {limite > 0 && total > 0 && (
          <div className="medidor">
            <div className="medidor-barra" role="meter" aria-label="Tiempo en redes hoy" aria-valuemin={0} aria-valuemax={limite} aria-valuenow={Math.min(total, limite)} aria-valuetext={`${duracion(total)} de ${duracion(limite)}`}>
              <span style={{ width: `${Math.min(100, (total / limite) * 100)}%` }} />
            </div>
            <p>{total <= limite ? <>Te quedan {duracion(limite - total)} de lo que elegiste ({duracion(limite)}).</> : <>Pasaste por {duracion(total - limite)} lo que elegiste ({duracion(limite)}).</>}</p>
          </div>
        )}
      </section>

      <dl className="cifras">
        <div><dt>En automático hoy</dt><dd>{duracion(auto)}</dd></div>
        <div><dt>En la computadora hoy</dt><dd>{duracion(hoy.pantalla)}</dd></div>
        <div><dt>En redes, 7 días</dt><dd>{duracion(suma(semana.uso))}</dd></div>
      </dl>

      {(hayPico || act) && (
        <section className="idea">
          <h2>Para tener en cuenta</h2>
          {hayPico && <p>Esta semana, el scroll automático se juntó entre las {pico} y las {pico + 3} h.</p>}
          {act && <p>En lo que fue automático hoy entraba: {act.nombre.toLocaleLowerCase("es")} ({act.minutos} min).</p>}
        </section>
      )}
      <p className="mas"><button onClick={verMas}>Ver mis estadísticas</button></p>
    </>
  );
}
