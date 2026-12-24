import { createRoot } from "react-dom/client";
import "@fontsource-variable/bricolage-grotesque/wght.css";
import "@fontsource-variable/atkinson-hyperlegible-next/wght.css";
import "@fontsource-variable/pixelify-sans/wght.css";
import "@fontsource/jersey-15/400.css";
import "@fontsource/vt323/400.css";
import "./estilo.css";
import "./temas.css";
import { vista } from "./api";
import { temaRecordado } from "./tema";
import { Aviso } from "./Aviso";
import { Principal } from "./Principal";

temaRecordado();
document.body.dataset.vista = vista;
createRoot(document.getElementById("raiz")!).render(vista === "aviso" ? <Aviso /> : <Principal />);
