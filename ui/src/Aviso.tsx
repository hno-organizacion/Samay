import { useEffect, useMemo, useRef, useState } from "react";
import { alAvisar, pedir, type Aviso as TAviso, type Decision, type Motivo, type Tema } from "./api";
import { ponerTema } from "./tema";
import { azar, CONSECUENCIAS, CONSEJOS, CONSEJOS_DESCANSO, MOTIVOS, REDES } from "./textos";

type Vista = { aviso: TAviso; tema: Tema };
const SE_VA_SOLO_MS = 30_000;

function contenido(a: TAviso) {
  switch (a.tipo) {
    case "scroll":
      return {
        titulo: "¿Estás haciendo doomscrolling?",
        texto: a.patron === "zapping"
          ? `Venís saltando rápido en ${REDES[a.red]}.`
          : `Llevás ${a.minutos} min pasando de una cosa a otra en ${REDES[a.red]}.`,
        corto: "Corto acá", sigo: "5 minutos más",
      };
    case "descanso":
      return { titulo: "¿Hacemos una pausa?", texto: `Llevás ${a.minutos} min seguidos frente a la pantalla.`, corto: "Hago una pausa", sigo: "10 minutos más" };
    case "limite":
      return { titulo: "Llegaste a lo que te propusiste", texto: `Hoy sumaste ${a.minutos} min en redes. ¿Seguís o lo dejás acá?`, corto: "Lo dejo acá", sigo: "Hoy sigo" };
    case "noche":
      return { titulo: "Ya es la hora que elegiste", texto: "Te habías propuesto dejar la pantalla a esta hora.", corto: "Voy cerrando", sigo: "Hoy sigo" };
  }
}

export function Aviso() {
  const [v, setV] = useState<Vista | null>(null);
  const [paso, setPaso] = useState<"pregunta" | "motivo">("pregunta");
  const encima = useRef(false);
  const elegido = useMemo(() => ({ consejo: azar(CONSEJOS), descanso: azar(CONSEJOS_DESCANSO), dato: azar(CONSECUENCIAS) }), [v]);

  useEffect(() => {
    const cargar = () => pedir<Vista | null>("aviso_actual").then((x) => { if (x) ponerTema(x.tema); setPaso("pregunta"); setV(x); });
    cargar();
    return alAvisar("aviso", cargar);
  }, []);

  const cerrar = () => pedir("cerrar_aviso");
  const responder = async (decision: Decision) => {
    const preguntar = await pedir<boolean>("responder", { decision });
    preguntar ? setPaso("motivo") : cerrar();
  };

  // Si nadie lo toca, se va solo. Mientras el mouse está encima, espera.
  useEffect(() => {
    if (!v) return;
    let t: number;
    const programar = () => {
      t = window.setTimeout(async () => {
        if (encima.current) return programar();
        if (paso === "pregunta") await pedir("responder", { decision: "sinrespuesta" });
        cerrar();
      }, SE_VA_SOLO_MS);
    };
    programar();
    return () => clearTimeout(t);
  }, [v, paso]);

  if (!v) return null;
  const c = contenido(v.aviso);
  const scroll = v.aviso.tipo === "scroll";
  return (
    <main className="aviso" onMouseEnter={() => (encima.current = true)} onMouseLeave={() => (encima.current = false)}>
      <header><span>Samay</span><button aria-label="Cerrar" onClick={async () => { if (paso === "pregunta") await pedir("responder", { decision: "sinrespuesta" }); cerrar(); }}>×</button></header>
      <div className="aviso-cuerpo">
      {paso === "pregunta" ? (
        <>
          <h1>{c.titulo}</h1>
          <p className="aviso-texto">{c.texto}</p>
          <p className="consejo">{scroll ? elegido.consejo : elegido.descanso}</p>
          {scroll && <p className="dato">{elegido.dato.texto} <cite>{elegido.dato.fuente}</cite></p>}
          <div className="aviso-botones">
            <button className="fuerte" onClick={() => responder("corto")}>{c.corto}</button>
            <button onClick={() => responder("sigo")}>{c.sigo}</button>
            {scroll && <button className="suave" onClick={() => responder("noera")}>No era eso</button>}
          </div>
        </>
      ) : (
        <>
          <h1>¿Qué estabas buscando?</h1>
          <p className="aviso-texto">Para entender tu hábito. Queda solo en tu computadora.</p>
          <div className="motivos">
            {(Object.keys(MOTIVOS) as Motivo[]).map((m) => (
              <button key={m} onClick={async () => { await pedir("contar_motivo", { motivo: m }); cerrar(); }}>{MOTIVOS[m]}</button>
            ))}
          </div>
          <button className="suave" onClick={cerrar}>Prefiero no responder</button>
        </>
      )}
      </div>
    </main>
  );
}
