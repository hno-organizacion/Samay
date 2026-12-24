# Samay (demo 0.2.0)

Detecta el scroll automático en redes y pregunta si querés seguir. No bloquea, no usa internet y guarda todo en tu computadora.

## Carpetas

- `nucleo/`: las reglas (qué es zapping o enganche, cuándo avisar, qué se resume). No depende de Windows.
- `app/`: la app de Tauri. `app/src/win.rs` es lo único propio de Windows.
- `ui/`: las pantallas, en React. Los consejos y los datos de los avisos están en `ui/src/textos.ts`.
- `ui/src/temas.css`: los cinco temas. Para sumar otro, agregá sus colores ahí, su nombre en `textos.ts` y en `Tema` (`nucleo/src/datos.rs`).
- `instalador/`: el instalador para Windows.

## Trabajar en el código desde Windows

Hacen falta Node.js, Rust y las «Herramientas de compilación de C++» de Visual Studio. En PowerShell, dentro de esta carpeta:

    npm --prefix ui install

(Descarga lo que necesitan las pantallas. `--prefix ui` indica que trabaje en la carpeta `ui`; `install` lee `package.json` e instala lo que figura ahí.)

    cargo install tauri-cli --version "^2" --locked

(Instala la herramienta de Tauri. `install` descarga y compila un programa; `--version "^2"` pide la última versión 2; `--locked` usa las versiones exactas que probaron sus autores.)

    cd app

(Entra en la carpeta `app`. `cd` es «cambiar de carpeta».)

    cargo tauri dev

(Abre Samay en modo desarrollo. `tauri` llama a la herramienta anterior; `dev` recarga las pantallas cuando guardás un cambio.)

    cargo test -p samay-nucleo

(Corre las pruebas de las reglas. `test` ejecuta las pruebas; `-p samay-nucleo` elige solo ese paquete.)
