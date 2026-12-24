import { useState } from "react";
import { pedir, type Motivo, type Resumen } from "./api";
import { duracion, fecha, MOTIVOS, REDES, suma, USOS } from "./textos";

function armar(r: Resumen, conMotivos: boolean) {
  const f = (s: string) => fecha(s, { day: "numeric", month: "long", year: "numeric" });
  const l = [
    "Resumen de Samay", r.desde === r.hasta ? f(r.hasta) : `Del ${f(r.desde)} al ${f(r.hasta)}`, "",
    `Tiempo en redes: ${duracion(suma(r.uso))}`, ...USOS.map((u, i) => `  ${u.nombre}: ${duracion(r.uso[i])}`),
    `Tiempo frente a la computadora: ${duracion(r.pantalla)}`, "", "Por red", ...r.redes.map((x) => `  ${REDES[x.red]}: ${duracion(suma(x.uso))}`),
  ];
  if (conMotivos) l.push("", "Qué estaba buscando", ...(Object.entries(r.motivos) as [Motivo, number][]).map(([m, n]) => `  ${MOTIVOS[m]}: ${n}`));
  l.push("", "Los tiempos salen de los gestos y la página abierta en el navegador. Son aproximados y no son un diagnóstico.");
  return l.join("\r\n").replaceAll("\u00a0", " ");
}

export function Exportar({ r, cerrar }: { r: Resumen; cerrar: () => void }) {
  const [motivos, setMotivos] = useState(false);
  const [estado, setEstado] = useState("");
  const texto = armar(r, motivos);
  return (
    <div className="exportar">
      <p>Esto es exactamente lo que se va a guardar:</p>
      <pre tabIndex={0}>{texto}</pre>
      <label className="tilde"><input type="checkbox" checked={motivos} onChange={(e) => { setMotivos(e.target.checked); setEstado(""); }} /> Incluir qué estaba buscando</label>
      <div className="fila">
        <button className="fuerte" onClick={() => pedir<string>("exportar", { texto }).then((n) => setEstado(`Guardado en Descargas como «${n}».`), (e) => setEstado(`No se pudo guardar: ${e}`))}>Guardar en Descargas</button>
        <button onClick={cerrar}>Cerrar</button>
      </div>
      <p role="status">{estado}</p>
    </div>
  );
}
