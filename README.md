# Samay

**Una app gratuita para Windows que nota cuando el scroll se vuelve automático y te pregunta si querés seguir.**

No bloquea nada, no pide cuenta y no usa internet. *Samay* significa «descansar» y «respirar» en quechua.

> **Demo en desarrollo (0.2.0).** Todavía falta probarla a fondo en distintas computadoras con Windows y en distintos navegadores.

![Los temas Clásico, Terminal, Papel y Dulce, con datos de ejemplo](docs/temas.png)

## Descargar

### [⬇ Descargar Samay para Windows](https://github.com/hno-organizacion/Samay/releases/latest/download/Instalar-Samay.exe)

Abrí `Instalar-Samay.exe` cuando termine. No hace falta ser administrador.

El instalador todavía no tiene firma digital, así que Windows puede mostrar una advertencia. Si lo bajaste de este repositorio, elegí **Más información → Ejecutar de todas formas**. También podés ver [todas las versiones](https://github.com/hno-organizacion/Samay/releases).

## Qué hace

- **Detecta el doomscrolling** en YouTube Shorts, Instagram, Facebook, X y TikTok, desde el navegador.
- **Reconoce dos patrones:** el *zapping* (saltar cada 1 a 3 segundos) y ver una cosa tras otra sin cortar.
- **Avisa con una tarjeta chica** en la esquina, con un consejo y un dato con su fuente. Vos decidís si seguís.
- **Cuida el tiempo de pantalla:** recuerda descansar, avisa al llegar a tu límite diario en redes y a la hora que elijas para dejar la computadora.
- **Te ayuda a entender el hábito:** muestra cuándo, dónde y por qué pasa, sin puntajes ni culpa.
- **Trae cinco temas:** Samay, Clásico, Terminal, Papel y Dulce.

## Privacidad

Para detectar el scroll, Samay escucha la rueda del mouse y el teclado, y lee la dirección del navegador. Lo usa en el momento y no lo guarda.

| Guarda | Nunca guarda |
| --- | --- |
| Cuánto tiempo, en qué red y a qué hora | Lo que escribís |
| Si el uso pareció automático | Las páginas o publicaciones que ves |
| Tus ajustes y las respuestas que elijas dar | Datos en un servidor |

Todo queda cifrado en tu computadora, con tu cuenta de Windows. Podés borrarlo completo o por partes desde **Ajustes → Tus datos**.

## Cómo probarla

1. [Descargá](#descargar), instalá y abrí Samay.
2. Entrá en **Ajustes → Probar** y activá **Tiempos cortos**. Así avisa a los 15 o 30 segundos.
3. Abrí una de las redes en el navegador y bajá con la rueda, la flecha abajo o AvPág. El espacio también cuenta, salvo en los videos, donde es pausa.
4. Si no avisa, mirá **Qué está detectando** en esa misma pantalla. Esa información sirve para reportar el problema.

## Lo que todavía no hace

- No detecta el touchpad ni la pantalla táctil.
- No detecta redes instaladas como aplicación, solo en el navegador.
- No está disponible para Android. Es la próxima plataforma prevista.

## Desarrollo

Está hecha con [Tauri 2](https://tauri.app), Rust, React y TypeScript.

### Qué necesitás

- [Node.js](https://nodejs.org)
- [Rust](https://rustup.rs)
- En Windows, las «Herramientas de compilación de C++» de Visual Studio

### Abrirla en modo desarrollo

Desde la carpeta del proyecto:

```bash
npm --prefix ui install
```

(Descarga lo que necesitan las pantallas. `--prefix ui` indica que trabaje en la carpeta `ui`; `install` instala lo que figura en su `package.json`.)

```bash
npx @tauri-apps/cli@2 dev
```

(Abre Samay y actualiza las pantallas cuando guardás un cambio. `npx` ejecuta una herramienta sin instalarla de forma permanente; `@tauri-apps/cli@2` es la herramienta de Tauri, versión 2; `dev` es el modo desarrollo.)

### Correr las pruebas

```bash
cargo test -p samay-nucleo
```

(Comprueba las reglas de detección y de avisos. `test` corre las pruebas; `-p samay-nucleo` elige solo ese paquete.)

### Carpetas

| Carpeta | Qué tiene |
| --- | --- |
| `nucleo/` | Las reglas: qué es zapping, cuándo avisar y qué se resume. No depende de Windows. |
| `app/` | La app de Tauri. Lo propio de Windows está en `app/src/win.rs`. |
| `ui/` | Las pantallas. Los temas están en `ui/src/temas.css` y los consejos, en `ui/src/textos.ts`. |
| `instalador/` | El script del instalador para Windows. |

## Herramientas, no amos

Samay es la primera app de este framework, que busca que la tecnología nos sirva a nosotros y no al revés. Sus compromisos:

- **Gratis de verdad:** sin versión paga, anuncios ni datos a cambio.
- **La persona manda:** la app pregunta, nunca bloquea.
- **Cuidar sin culpar:** no reta, no asusta y no exagera la evidencia.
- **Ser cada vez menos necesaria:** el éxito es que necesites menos avisos.

## Aclaración

Samay no es un producto médico ni hace diagnósticos. Si el uso de pantallas te afecta el sueño, el trabajo o los vínculos, hablá con un profesional de la salud.

## Licencia

Todavía no está definida.
