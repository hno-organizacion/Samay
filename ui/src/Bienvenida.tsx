import { useState } from "react";
import { pedir, type Ajustes } from "./api";
import { ponerTema } from "./tema";
import { CampoRedes, CampoSensibilidad, CampoTema } from "./Campos";

const PASOS = 3;

export function Bienvenida({ inicial, listo }: { inicial: Ajustes; listo: () => void }) {
  const [a, setA] = useState(inicial);
  const [paso, setPaso] = useState(Number(new URLSearchParams(location.search).get("paso") ?? 1));
  const [observar, setObservar] = useState(false);
  const [inicio, setInicio] = useState(false);
  const [error, setError] = useState("");
  const cambiar = (c: Partial<Ajustes>) => { if (c.tema) ponerTema(c.tema); setA({ ...a, ...c }); };
  const ir = (n: number) => { setPaso(n); scrollTo(0, 0); };
  const empezar = async () => {
    try {
      if (inicio) await pedir("inicio_automatico", { si: true });
      await pedir("terminar_bienvenida", { ajustes: a, observar });
      listo();
    } catch (e) { setError(`No se pudo guardar: ${e}`); }
  };
  return (
    <main className="hoja bienvenida">
      <p className="paso">Paso {paso} de {PASOS}</p>
      {paso === 1 && (
        <>
          <h1>Que las redes te sirvan a vos</h1>
          <p className="bajada">Samay nota cuando bajás y bajás sin darte cuenta, y te pregunta si querés seguir. No bloquea nada, es gratis y no pide cuenta.</p>
          <section><h2>¿Qué redes querés cuidar?</h2><CampoRedes a={a} cambiar={cambiar} /></section>
        </>
      )}
      {paso === 2 && (
        <>
          <h1>¿Cuándo querés que te avise?</h1>
          <section><CampoSensibilidad a={a} cambiar={cambiar} /></section>
          <section className="opciones columna-op">
            <label className="tilde"><input type="checkbox" checked={observar} onChange={(e) => setObservar(e.target.checked)} /><span>Primero observar una semana, sin avisos<small>Sirve para estimar después cuánto tiempo recuperás.</small></span></label>
            <label className="tilde"><input type="checkbox" checked={inicio} onChange={(e) => setInicio(e.target.checked)} /><span>Abrir Samay al encender la computadora</span></label>
          </section>
          <p className="ayuda">También te recuerda descansar cada hora y a las 23:30. Todo se cambia en Ajustes.</p>
        </>
      )}
      {paso === 3 && (
        <>
          <h1>Elegí cómo se ve</h1>
          <section><CampoTema a={a} cambiar={cambiar} /></section>
          <section className="privado">
            <h2>Tu privacidad</h2>
            <p>Para detectar el scroll, Samay escucha la rueda y el teclado, y mira la dirección del navegador. <b>Nunca guarda lo que escribís ni las páginas que visitás.</b> Guarda cuánto tiempo, en qué red y a qué hora, cifrado en esta computadora.</p>
          </section>
        </>
      )}
      <div className="fila pie">
        {paso > 1 && <button onClick={() => ir(paso - 1)}>Atrás</button>}
        {paso < PASOS
          ? <button className="fuerte" disabled={!a.redes.length} onClick={() => ir(paso + 1)}>Siguiente</button>
          : <button className="fuerte" onClick={empezar}>Empezar</button>}
        {!a.redes.length && <span role="status">Elegí al menos una red.</span>}
      </div>
      {error && <p role="alert">{error}</p>}
    </main>
  );
}
