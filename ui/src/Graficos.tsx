import { useState } from "react";
import type { PorUso } from "./api";
import { duracion, suma, USOS } from "./textos";

export function Cinta({ uso }: { uso: PorUso }) {
  const total = suma(uso);
  return (
    <div className="cinta-caja">
      <div className="cinta" aria-hidden="true">
        {uso.map((v, i) => v > 0 && <span key={i} className={`u${i}`} style={{ flexGrow: v }} />)}
      </div>
      <dl className="leyenda">
        {USOS.map((u, i) => (
          <div key={u.nombre}>
            <dt><i className={`u${i}`} />{u.nombre}</dt>
            <dd>{duracion(uso[i])}<small>{Math.round((uso[i] / total) * 100)} %</small></dd>
            <dd className="detalle">{u.detalle}</dd>
          </div>
        ))}
      </dl>
    </div>
  );
}

type Columna = { clave: string; corta: string; larga: string; uso: PorUso; falta?: boolean };

/** Eje en pasos redondos, con hasta cuatro divisiones. */
function eje(max: number) {
  const pasos = [60, 300, 600, 900, 1800, 3600, 7200, 14400, 28800, 86400, 172800];
  const paso = pasos.find((p) => max / p <= 4) ?? Math.ceil(max / 4 / 86400) * 86400;
  const n = Math.max(1, Math.ceil(max / paso));
  return { tope: n * paso, marcas: Array.from({ length: n + 1 }, (_, i) => i * paso) };
}

export function Columnas({ datos, nombre }: { datos: Columna[]; nombre: string }) {
  const { tope, marcas } = eje(Math.max(...datos.map((d) => suma(d.uso)), 1));
  const [i, setI] = useState<number | null>(null);
  const d = i === null ? null : datos[i];
  return (
    <figure className="grafico">
      <div className="area" onMouseLeave={() => setI(null)}>
        {marcas.map((m) => <span key={m} className="marca-eje" style={{ bottom: `${(m / tope) * 100}%` }}><b>{m === 0 ? "0" : duracion(m)}</b></span>)}
        <div className="columnas">
          {datos.map((c, k) => (
            <div key={c.clave} className="columna" tabIndex={0} role="img" onMouseEnter={() => setI(k)} onFocus={() => setI(k)} onBlur={() => setI(null)}
              aria-label={`${c.larga}: ${c.falta ? "sin datos" : duracion(suma(c.uso))}`}>
              {[2, 1, 0].map((u) => c.uso[u] > 0 && <span key={u} className={`u${u}`} style={{ height: `${(c.uso[u] / tope) * 100}%` }} />)}
            </div>
          ))}
        </div>
        {d && i !== null && (
          <div className="globo" style={{ left: `${((i + 0.5) / datos.length) * 100}%` }} data-lado={i > datos.length / 2 ? "izq" : "der"}>
            <strong>{d.larga}</strong>
            {d.falta ? <span>Samay no estuvo abierta</span> : USOS.map((u, k) => <span key={k}><i className={`u${k}`} />{u.nombre} <b>{duracion(d.uso[k])}</b></span>)}
          </div>
        )}
      </div>
      <div className="etiquetas" aria-hidden="true">{datos.map((c) => <span key={c.clave}>{c.corta}</span>)}</div>
      <details>
        <summary>Ver los números</summary>
        <table>
          <thead><tr><th>{nombre}</th>{USOS.map((u) => <th key={u.nombre}>{u.nombre}</th>)}</tr></thead>
          <tbody>{datos.filter((c) => c.falta || suma(c.uso) > 0).map((c) => (
            <tr key={c.clave}><th>{c.larga}</th>{c.falta ? <td colSpan={3}>Sin datos</td> : c.uso.map((v, k) => <td key={k}>{duracion(v)}</td>)}</tr>
          ))}</tbody>
        </table>
      </details>
    </figure>
  );
}

