import { useCallback, useEffect, useState } from "react";
import { alAvisar, pedir, type VistaAjustes } from "./api";
import { ponerTema } from "./tema";
import { Bienvenida } from "./Bienvenida";
import { Inicio } from "./Inicio";
import { Habito } from "./Habito";
import { Ajustar } from "./Ajustar";

const PAGINAS = [["inicio", "Inicio"], ["habito", "Estadísticas"], ["ajustes", "Ajustes"]] as const;
type Pagina = (typeof PAGINAS)[number][0];

export function Principal() {
  const [v, setV] = useState<VistaAjustes | null>(null);
  const [en, setEn] = useState<Pagina>((new URLSearchParams(location.search).get("pagina") as Pagina) ?? "inicio");
  const [error, setError] = useState("");
  const cargar = useCallback(() => { pedir<VistaAjustes>("leer_ajustes").then(setV, (e) => setError(String(e.message ?? e))); }, []);
  useEffect(() => { cargar(); return alAvisar("estado", cargar); }, [cargar]);
  useEffect(() => { if (v) ponerTema(v.ajustes.tema); }, [v]);

  if (error) return <p className="hoja">{error}</p>;
  if (!v) return null;
  if (!v.ajustes.bienvenida_hecha) return <Bienvenida inicial={v.ajustes} listo={cargar} />;
  return (
    <>
      <header className="barra">
        <span className="marca">Samay</span>
        <nav aria-label="Secciones">
          {PAGINAS.map(([id, t]) => <button key={id} aria-current={en === id ? "page" : undefined} onClick={() => { setEn(id); scrollTo(0, 0); }}>{t}</button>)}
        </nav>
      </header>
      <main className="hoja">
        {v.ilegible && <p className="nota">No se pudieron leer los datos anteriores, así que el registro empezó de nuevo. El archivo viejo se conservó aparte.</p>}
        {en === "inicio" && <Inicio v={v} verMas={() => setEn("habito")} recargar={cargar} />}
        {en === "habito" && <Habito actividades={v.ajustes.actividades} />}
        {en === "ajustes" && <Ajustar v={v} recargar={cargar} />}
      </main>
    </>
  );
}
