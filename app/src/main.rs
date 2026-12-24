#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod guardado;
#[cfg(not(windows))]
#[path = "simulado.rs"]
mod sistema;
#[cfg(windows)]
#[path = "win.rs"]
mod sistema;

use chrono::{Days, Local, NaiveDate, Timelike};
use guardado::Archivo;
use samay_nucleo::avisos::{Avisador, Aviso, Decision, Estado};
use samay_nucleo::datos::{Ajustes, Datos, Motivo, Respuesta, Tema, Uso};
use samay_nucleo::detector::{Detector, Patron};
use samay_nucleo::pantalla::Pantalla;
use samay_nucleo::resumen::{resumir, Resumen};
use samay_nucleo::sitios::{Lugar, Red};
use serde::{Deserialize, Serialize};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};
use tauri_plugin_autostart::ManagerExt;

const ANCHO: f64 = 372.0;
const ALTO: f64 = 272.0;
const ALTO_BREVE: f64 = 196.0;
/// No se pregunta el motivo en cada aviso: como mucho, una vez cada dos horas.
const ENTRE_MOTIVOS: Duration = Duration::from_secs(2 * 3600);

struct Motor {
    detector: Detector,
    pantalla: Pantalla,
    avisador: Avisador,
    lugar: Option<Lugar>,
    seguido_seg: u64,
    /// Patrón ya contado en las estadísticas para la sesión en curso.
    clasificado: bool,
    pausado_hasta: Option<Instant>,
    aviso: Option<(Aviso, bool)>,
    ultimo_motivo: Option<Instant>,
    lector: Lector,
}

/// Lo último que se detectó, solo en memoria.
#[derive(Default)]
struct Lector {
    gestos: u64,
    leyo: Option<bool>,
    red: Option<(Red, Instant)>,
    patron: Option<Patron>,
}

struct App {
    inicio: Instant,
    datos: Mutex<Datos>,
    motor: Mutex<Motor>,
    archivo: Archivo,
    ilegible: bool,
}

fn abrir<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl App {
    fn ms(&self) -> u64 {
        // Arranca lejos de cero para que las restas iniciales sean válidas.
        self.inicio.elapsed().as_millis() as u64 + 1
    }
    fn guardar(&self) -> Result<(), String> {
        let copia = abrir(&self.datos).clone();
        self.archivo.guardar(&copia)
    }
}

// ---------- Vigilancia ----------

fn vigilar(app: AppHandle) {
    let gestos = app.clone();
    sistema::escuchar(move |que, escribiendo| {
        let a = gestos.state::<App>();
        let ahora = a.ms();
        // Orden fijo de los candados: primero datos, después motor.
        let d = abrir(&a.datos);
        let mut m = abrir(&a.motor);
        m.lector.gestos += 1;
        if m.pausado_hasta.is_none() {
            if let Some(l) = m.lugar {
                let u = d.ajustes.umbrales(d.paciencia_de(l.red));
                m.detector.entrada(ahora, que, Some(l), escribiendo, &u);
            }
        }
    });

    std::thread::spawn(move || {
        let mut sonda = sistema::Sonda::nueva();
        let mut guardado = Instant::now();
        let mut sin_ventana = 0;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let a = app.state::<App>();
            let lugar = sonda.lugar();
            abrir(&a.motor).lector.leyo = sonda.leyo;
            // Si la ventana del aviso falló, no deja la app muda.
            let huerfano = app.get_webview_window("aviso").is_none() && abrir(&a.motor).aviso.is_some();
            sin_ventana = if huerfano { sin_ventana + 1 } else { 0 };
            if sin_ventana > 10 {
                abrir(&a.motor).aviso = None;
            }
            if let Some(aviso) = latido(&a, lugar) {
                mostrar_aviso(&app, aviso, false);
            }
            if guardado.elapsed() > Duration::from_secs(60) {
                guardado = Instant::now();
                if let Err(e) = a.guardar() {
                    eprintln!("No se pudo guardar: {e}");
                }
            }
        }
    });
}

/// Una vez por segundo: mide, clasifica y decide si corresponde avisar.
fn latido(a: &App, lugar: Option<Lugar>) -> Option<Aviso> {
    let ahora = a.ms();
    let local = Local::now().naive_local();
    let mut d = abrir(&a.datos);
    let mut m = abrir(&a.motor);
    let m = &mut *m;

    if m.pausado_hasta.is_some_and(|t| Instant::now() < t) || !d.ajustes.bienvenida_hecha {
        m.lugar = None;
        m.pantalla = Pantalla::default();
        return None;
    }
    m.pausado_hasta = None;

    let lugar = lugar.filter(|l| d.ajustes.redes.contains(&l.red));
    m.lugar = lugar;
    if let Some(l) = lugar {
        m.lector.red = Some((l.red, Instant::now()));
    }
    let lectura = m.pantalla.leer(ahora, sistema::quieto_seg(), sistema::hay_video());
    m.seguido_seg = lectura.seguido_seg;

    let u = d.ajustes.umbrales(lugar.map_or(1.0, |l| d.paciencia_de(l.red)));
    let patron = m.detector.patron(ahora, &u);
    let hora = local.hour() as u8;
    if let Some((_, p, _)) = patron {
        m.lector.patron = Some(p);
    }
    match patron {
        Some((red, p, seg)) if !m.clasificado => {
            m.clasificado = true;
            d.reclasificar(local, hora, red, p.into(), seg as u32);
        }
        None => m.clasificado = false,
        _ => {}
    }
    if lectura.delta > 0 {
        let red = lugar.map(|l| (l.red, patron.filter(|p| p.0 == l.red).map_or(Uso::Elegido, |p| p.1.into())));
        d.sumar(local, hora, lectura.delta as u32, red);
    }
    if m.aviso.is_some() || d.observando(local.date()) {
        return None;
    }
    let estado = Estado {
        ahora_ms: ahora,
        local,
        patron,
        seguido_seg: lectura.seguido_seg,
        redes_hoy_seg: d.redes_en(local.date()),
        en_red: lugar.is_some(),
        activa: lectura.activa,
    };
    let aviso = m.avisador.evaluar(&estado, &d.ajustes)?;
    m.aviso = Some((aviso, false));
    Some(aviso)
}

// ---------- Ventanas ----------

fn mostrar_aviso(app: &AppHandle, aviso: Aviso, ejemplo: bool) {
    abrir(&app.state::<App>().motor).aviso = Some((aviso, ejemplo));
    let hecho = (|| -> tauri::Result<()> {
        let alto = if matches!(aviso, Aviso::Scroll { .. }) { ALTO } else { ALTO_BREVE };
        if let Some(v) = app.get_webview_window("aviso") {
            v.set_size(LogicalSize::new(ANCHO, alto))?;
            ubicar(app, &v, alto)?;
            v.emit("aviso", ())?;
            return Ok(());
        }
        let v = WebviewWindowBuilder::new(app, "aviso", WebviewUrl::default())
            .title("Samay")
            .inner_size(ANCHO, alto)
            .decorations(false)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            // No le saca el foco a lo que la persona esté haciendo.
            .focused(false)
            .focusable(false)
            .visible(false)
            .build()?;
        ubicar(app, &v, alto)?;
        v.show()
    })();
    if let Err(e) = hecho {
        eprintln!("No se pudo mostrar el aviso: {e}");
        abrir(&app.state::<App>().motor).aviso = None;
    }
}

/// Abajo a la derecha, en la pantalla donde está el mouse y sin tapar la barra de tareas.
fn ubicar(app: &AppHandle, v: &WebviewWindow, alto: f64) -> tauri::Result<()> {
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or(app.primary_monitor()?);
    if let Some(m) = monitor {
        let (z, e) = (m.work_area(), m.scale_factor());
        let borde = 16.0 * e;
        v.set_position(PhysicalPosition::new(
            z.position.x as f64 + z.size.width as f64 - ANCHO * e - borde,
            z.position.y as f64 + z.size.height as f64 - alto * e - borde,
        ))?;
    }
    Ok(())
}

fn abrir_panel(app: &AppHandle) {
    if let Some(v) = app.get_webview_window("panel") {
        let _ = v.unminimize();
        let _ = v.show();
        let _ = v.set_focus();
        return;
    }
    let app = app.clone();
    // En Windows, crear una ventana desde el hilo principal puede trabarlo.
    std::thread::spawn(move || {
        let r = WebviewWindowBuilder::new(&app, "panel", WebviewUrl::default())
            .title("Samay")
            .inner_size(1040.0, 760.0)
            .min_inner_size(640.0, 520.0)
            .center()
            .build();
        if let Err(e) = r {
            eprintln!("No se pudo abrir el panel: {e}");
        }
    });
}

// ---------- Lo que piden las pantallas ----------

#[derive(Serialize)]
struct VistaAviso {
    aviso: Aviso,
    tema: Tema,
}

#[tauri::command]
fn aviso_actual(a: State<App>) -> Option<VistaAviso> {
    let d = abrir(&a.datos);
    let m = abrir(&a.motor);
    m.aviso.map(|(aviso, _)| VistaAviso { aviso, tema: d.ajustes.tema })
}

/// Devuelve si corresponde preguntar "¿qué estabas buscando?".
#[tauri::command]
fn responder(a: State<App>, decision: Decision) -> bool {
    let ahora = a.ms();
    let mut d = abrir(&a.datos);
    let mut m = abrir(&a.motor);
    let m = &mut *m;
    let Some((aviso, ejemplo)) = m.aviso else { return false };
    let preguntar = matches!(aviso, Aviso::Scroll { .. })
        && matches!(decision, Decision::Corto | Decision::Sigo)
        && d.ajustes.preguntar_motivo
        && (ejemplo || m.ultimo_motivo.is_none_or(|t| t.elapsed() > ENTRE_MOTIVOS));
    if ejemplo {
        return preguntar;
    }
    m.avisador.respondio(&aviso, decision, ahora, m.seguido_seg, &d.ajustes);
    if let (Aviso::Scroll { red, .. }, Decision::NoEra) = (aviso, decision) {
        d.no_era(red);
        m.detector.reiniciar();
    }
    if decision == Decision::Corto {
        m.detector.reiniciar();
    }
    preguntar
}

#[tauri::command]
fn contar_motivo(a: State<App>, motivo: Motivo) {
    let mut d = abrir(&a.datos);
    let mut m = abrir(&a.motor);
    if let Some((Aviso::Scroll { red, .. }, false)) = m.aviso {
        m.ultimo_motivo = Some(Instant::now());
        d.motivos.push(Respuesta { cuando: Local::now().naive_local(), red, motivo });
    }
}

#[tauri::command]
async fn cerrar_aviso(app: AppHandle) {
    if let Some(v) = app.get_webview_window("aviso") {
        let _ = v.destroy();
    }
    abrir(&app.state::<App>().motor).aviso = None;
}

#[tauri::command]
async fn aviso_ejemplo(app: AppHandle, tipo: String) {
    let aviso = match tipo.as_str() {
        "descanso" => Aviso::Descanso { minutos: 60 },
        "limite" => Aviso::Limite { minutos: 60 },
        "noche" => Aviso::Noche,
        _ => Aviso::Scroll { red: Red::Youtube, patron: Patron::Enganche, minutos: 2 },
    };
    mostrar_aviso(&app, aviso, true);
}

#[tauri::command]
fn resumen(a: State<App>, dias: u64) -> Resumen {
    resumir(&abrir(&a.datos), Local::now().date_naive(), dias)
}

#[derive(Serialize)]
struct VistaAjustes {
    ajustes: Ajustes,
    inicio_automatico: bool,
    paciencia: bool,
    ilegible: bool,
    pausado: bool,
}

#[tauri::command]
fn leer_ajustes(app: AppHandle, a: State<App>) -> VistaAjustes {
    let d = abrir(&a.datos);
    let pausado = abrir(&a.motor).pausado_hasta.is_some_and(|t| Instant::now() < t);
    VistaAjustes {
        ajustes: d.ajustes.clone(),
        inicio_automatico: app.autolaunch().is_enabled().unwrap_or(false),
        paciencia: !d.paciencia.is_empty(),
        ilegible: a.ilegible,
        pausado,
    }
}

#[tauri::command]
fn guardar_ajustes(a: State<App>, ajustes: Ajustes) -> Result<Ajustes, String> {
    let limpios = ajustes.sanear();
    abrir(&a.datos).ajustes = limpios.clone();
    a.guardar()?;
    Ok(limpios)
}

#[tauri::command]
fn terminar_bienvenida(a: State<App>, ajustes: Ajustes, observar: bool) -> Result<(), String> {
    {
        let mut d = abrir(&a.datos);
        d.ajustes = Ajustes { bienvenida_hecha: true, ..ajustes.sanear() };
        d.observar_desde = observar.then(|| Local::now().date_naive());
    }
    a.guardar()
}

/// Empieza o corta la semana de observación.
#[tauri::command]
fn observar(a: State<App>, si: bool) -> Result<(), String> {
    abrir(&a.datos).observar_desde = si.then(|| Local::now().date_naive());
    a.guardar()
}

#[tauri::command]
fn inicio_automatico(app: AppHandle, si: bool) -> Result<bool, String> {
    let l = app.autolaunch();
    if si { l.enable() } else { l.disable() }.map_err(|e| e.to_string())?;
    l.is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn olvidar_correcciones(a: State<App>) -> Result<(), String> {
    abrir(&a.datos).paciencia.clear();
    a.guardar()
}

#[derive(Deserialize)]
#[serde(tag = "que", rename_all = "lowercase")]
enum Borrado {
    Todo,
    Motivos,
    Dias { dias: u64 },
}

#[tauri::command]
fn borrar(a: State<App>, pedido: Borrado) -> Result<(), String> {
    let hoy = Local::now().date_naive();
    {
        let mut d = abrir(&a.datos);
        match pedido {
            Borrado::Todo => {
                d.borrar_todo();
                a.archivo.borrar_ilegible();
            }
            Borrado::Motivos => d.borrar_motivos(),
            Borrado::Dias { dias } => {
                let desde = hoy.checked_sub_days(Days::new(dias.saturating_sub(1))).unwrap_or(NaiveDate::MIN);
                d.borrar_periodo(desde, hoy)
            }
        }
    }
    a.guardar()
}

/// Guarda en Descargas el texto que la persona ya vio en pantalla.
#[tauri::command]
fn exportar(app: AppHandle, texto: String) -> Result<String, String> {
    let carpeta = app.path().download_dir().map_err(|e| e.to_string())?;
    let base = format!("Resumen de Samay {}", Local::now().format("%Y-%m-%d"));
    let ruta = (1..100)
        .map(|n| carpeta.join(if n == 1 { format!("{base}.txt") } else { format!("{base} {n}.txt") }))
        .find(|r| !r.exists())
        .ok_or("hay demasiados resúmenes en Descargas")?;
    std::fs::write(&ruta, texto).map_err(|e| e.to_string())?;
    Ok(ruta.file_name().unwrap_or_default().to_string_lossy().into())
}

struct ItemPausa(MenuItem<Wry>);

fn alternar_pausa(app: &AppHandle) {
    let a = app.state::<App>();
    let mut m = abrir(&a.motor);
    let pausado = m.pausado_hasta.is_some_and(|t| Instant::now() < t);
    m.pausado_hasta = (!pausado).then(|| Instant::now() + Duration::from_secs(3600));
    m.detector.reiniciar();
    m.pantalla.reiniciar();
}

/// El texto del menú sigue al estado real, también cuando la hora de pausa vence sola.
fn sincronizar_menu(app: AppHandle) {
    std::thread::spawn(move || {
        let mut antes = false;
        loop {
            std::thread::sleep(Duration::from_millis(700));
            let ahora = abrir(&app.state::<App>().motor).pausado_hasta.is_some_and(|t| Instant::now() < t);
            if ahora != antes {
                antes = ahora;
                let _ = app.state::<ItemPausa>().0.set_text(if ahora { "Reanudar" } else { "Pausar por 1 hora" });
                let _ = app.emit("estado", ());
            }
        }
    });
}

#[derive(Serialize)]
struct VistaLector {
    gestos: u64,
    navegador: bool,
    barra: bool,
    red: Option<Red>,
    hace_seg: Option<u64>,
    patron: Option<Patron>,
}

#[tauri::command]
fn lector(a: State<App>) -> VistaLector {
    let l = &abrir(&a.motor).lector;
    VistaLector {
        gestos: l.gestos,
        navegador: l.leyo.is_some(),
        barra: l.leyo == Some(true),
        red: l.red.map(|r| r.0),
        hace_seg: l.red.map(|r| r.1.elapsed().as_secs()),
        patron: l.patron,
    }
}

#[tauri::command]
fn pausar(app: AppHandle) {
    alternar_pausa(&app);
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| abrir_panel(app)))
        .plugin(tauri_plugin_autostart::init(Default::default(), Some(vec!["--segundo-plano"])))
        .invoke_handler(tauri::generate_handler![
            aviso_actual, responder, contar_motivo, cerrar_aviso, aviso_ejemplo, resumen, leer_ajustes, guardar_ajustes,
            terminar_bienvenida, observar, inicio_automatico, olvidar_correcciones, borrar, exportar, pausar, lector
        ])
        .setup(|app| {
            let archivo = Archivo::en(&app.path().app_local_data_dir()?);
            let (mut datos, ilegible) = archivo.leer();
            datos.podar(Local::now().date_naive());
            let bienvenida = !datos.ajustes.bienvenida_hecha;
            app.manage(App {
                inicio: Instant::now(),
                datos: Mutex::new(datos),
                motor: Mutex::new(Motor {
                    detector: Detector::default(),
                    pantalla: Pantalla::default(),
                    avisador: Avisador::default(),
                    lugar: None,
                    seguido_seg: 0,
                    clasificado: false,
                    pausado_hasta: None,
                    aviso: None,
                    ultimo_motivo: None,
                    lector: Lector::default(),
                }),
                archivo,
                ilegible,
            });

            let pausa = MenuItemBuilder::with_id("pausar", "Pausar por 1 hora").build(app)?;
            let menu = MenuBuilder::new(app)
                .text("abrir", "Abrir Samay")
                .item(&pausa)
                .separator()
                .text("salir", "Salir")
                .build()?;
            app.manage(ItemPausa(pausa));
            TrayIconBuilder::with_id("samay")
                .icon(app.default_window_icon().cloned().ok_or("falta el ícono")?)
                .tooltip("Samay")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "abrir" => abrir_panel(app),
                    "pausar" => alternar_pausa(app),
                    "salir" => {
                        let _ = app.state::<App>().guardar();
                        app.exit(0)
                    }
                    _ => {}
                })
                .on_tray_icon_event(|t, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        abrir_panel(t.app_handle())
                    }
                })
                .build(app)?;

            if bienvenida || !std::env::args().any(|x| x == "--segundo-plano") {
                abrir_panel(app.handle());
            }
            sincronizar_menu(app.handle().clone());
            vigilar(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Samay no pudo iniciar")
        .run(|app, e| match e {
            // Cerrar el panel no cierra Samay: sigue en la bandeja.
            tauri::RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
            tauri::RunEvent::Exit => {
                let _ = app.state::<App>().guardar();
            }
            _ => {}
        });
}
