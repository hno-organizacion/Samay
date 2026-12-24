//! Todo lo que depende de Windows: gestos, dirección del navegador, inactividad y cifrado.
use samay_nucleo::detector::Entrada;
use samay_nucleo::sitios::{reconocer, Lugar};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use windows::core::{w, Interface, Result, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{CallNtPowerInformation, SystemExecutionState};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;

// ---------- Gestos ----------

type AlEntrar = Box<dyn Fn(Entrada, bool) + Send + Sync>;
static AL_ENTRAR: OnceLock<AlEntrar> = OnceLock::new();
/// Momento en que se tocó por última vez una tecla de escritura. Nunca cuál fue.
static ESCRIBIO: AtomicU32 = AtomicU32::new(0);

/// Escucha la rueda, la flecha abajo, AvPág y espacio aunque Samay no esté al frente.
/// El segundo parámetro indica si la persona parece estar escribiendo.
pub fn escuchar(f: impl Fn(Entrada, bool) + Send + Sync + 'static) {
    if AL_ENTRAR.set(Box::new(f)).is_err() {
        return;
    }
    std::thread::spawn(|| {
        if let Err(e) = unsafe { bucle_de_gestos() } {
            eprintln!("No se pudieron escuchar los gestos: {e}");
        }
    });
}

unsafe fn bucle_de_gestos() -> Result<()> {
    let modulo: HINSTANCE = GetModuleHandleW(None)?.into();
    let clase = WNDCLASSW { lpfnWndProc: Some(ventana), hInstance: modulo, lpszClassName: w!("SamayGestos"), ..Default::default() };
    RegisterClassW(&clase);
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(0), w!("SamayGestos"), PCWSTR::null(), WINDOW_STYLE(0), 0, 0, 0, 0,
        Some(HWND_MESSAGE), None, Some(modulo), None,
    )?;
    let dispositivo = |uso| RAWINPUTDEVICE { usUsagePage: 1, usUsage: uso, dwFlags: RIDEV_INPUTSINK, hwndTarget: hwnd };
    RegisterRawInputDevices(&[dispositivo(2), dispositivo(6)], size_of::<RAWINPUTDEVICE>() as u32)?;
    let mut m = MSG::default();
    while GetMessageW(&mut m, None, 0, 0).0 > 0 {
        DispatchMessageW(&m);
    }
    Ok(())
}

unsafe extern "system" fn ventana(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_INPUT {
        let mut crudo = RAWINPUT::default();
        let mut tam = size_of::<RAWINPUT>() as u32;
        let leidos = GetRawInputData(
            HRAWINPUT(l.0 as *mut c_void), RID_INPUT, Some(&mut crudo as *mut _ as *mut c_void), &mut tam,
            size_of::<RAWINPUTHEADER>() as u32,
        );
        if leidos != u32::MAX && leidos > 0 {
            if let Some(e) = interpretar(&crudo) {
                let hace = GetTickCount().wrapping_sub(ESCRIBIO.load(Ordering::Relaxed));
                if let Some(f) = AL_ENTRAR.get() {
                    f(e, hace < 3_000);
                }
            }
        }
    }
    DefWindowProcW(h, msg, w, l)
}

unsafe fn interpretar(r: &RAWINPUT) -> Option<Entrada> {
    if r.header.dwType == RIM_TYPEMOUSE.0 {
        let b = r.data.mouse.Anonymous.Anonymous;
        let abajo = b.usButtonFlags as u32 & RI_MOUSE_WHEEL != 0 && (b.usButtonData as i16) < 0;
        // Ctrl + rueda es zoom.
        return (abajo && GetAsyncKeyState(VK_CONTROL.0 as i32) >= 0).then_some(Entrada::Rueda);
    }
    if r.header.dwType != RIM_TYPEKEYBOARD.0 {
        return None;
    }
    let k = r.data.keyboard;
    if k.Flags as u32 & RI_KEY_BREAK != 0 {
        return None;
    }
    match VIRTUAL_KEY(k.VKey) {
        VK_DOWN => Some(Entrada::FlechaAbajo),
        VK_NEXT => Some(Entrada::AvPag),
        VK_SPACE => Some(Entrada::Espacio),
        VIRTUAL_KEY(0x08 | 0x30..=0x5A | 0xBA..=0xE2) => {
            ESCRIBIO.store(GetTickCount(), Ordering::Relaxed);
            None
        }
        _ => None,
    }
}

// ---------- En qué red está ----------

const NAVEGADORES: [&str; 7] =
    ["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "vivaldi.exe", "chromium.exe"];

pub struct Sonda {
    uia: Option<(IUIAutomation, IUIAutomationTreeWalker)>,
    /// Barra de direcciones ya encontrada, para no buscarla cada segundo.
    barra: Option<(isize, IUIAutomationElement)>,
    ultimo: Option<(isize, Vec<u16>, Option<Lugar>)>,
    reintentar: Option<(isize, Instant)>,
    /// Para el lector de Ajustes: `Some(true)` si se pudo leer la dirección del último navegador visto.
    pub leyo: Option<bool>,
}

impl Sonda {
    /// Se crea y se usa siempre en el mismo hilo.
    pub fn nueva() -> Self {
        let uia = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)
                .and_then(|u| {
                    if let Ok(u2) = u.cast::<IUIAutomation2>() {
                        let _ = u2.SetConnectionTimeout(1_500);
                        let _ = u2.SetTransactionTimeout(1_500);
                    }
                    let w = u.ControlViewWalker()?;
                    Ok((u, w))
                })
                .ok()
        };
        Self { uia, barra: None, ultimo: None, reintentar: None, leyo: None }
    }

    pub fn lugar(&mut self) -> Option<Lugar> {
        unsafe {
            let h = GetForegroundWindow();
            if h.is_invalid() || !es_navegador(h) {
                return None;
            }
            let id = h.0 as isize;
            let titulo = titulo(h);
            let d = self.direccion(h);
            self.leyo = Some(!matches!(d, Direccion::NoSeVe));
            match d {
                Direccion::Vale(l) => {
                    self.ultimo = Some((id, titulo, l));
                    l
                }
                // Está escribiendo en la barra: sigue donde estaba hasta que cambie la página.
                Direccion::Editando => self.ultimo.as_ref().filter(|u| u.0 == id && u.1 == titulo).and_then(|u| u.2),
                // En pantalla completa la barra desaparece.
                Direccion::NoSeVe if pantalla_completa(h) => self.ultimo.as_ref().filter(|u| u.0 == id).and_then(|u| u.2),
                Direccion::NoSeVe => None,
            }
        }
    }

    unsafe fn direccion(&mut self, h: HWND) -> Direccion {
        let id = h.0 as isize;
        if let Some((de, e)) = &self.barra {
            if *de == id {
                if let Some(v) = valor(e) {
                    if e.CurrentHasKeyboardFocus().is_ok_and(|b| b.as_bool()) {
                        return Direccion::Editando;
                    }
                    return Direccion::Vale(reconocer(&v));
                }
            }
            self.barra = None;
        }
        if self.reintentar.is_some_and(|(de, t)| de == id && Instant::now() < t) {
            return Direccion::NoSeVe;
        }
        match self.buscar(h) {
            Some((e, v)) => {
                self.barra = Some((id, e));
                self.reintentar = None;
                Direccion::Vale(reconocer(&v))
            }
            None => {
                self.reintentar = Some((id, Instant::now() + Duration::from_secs(4)));
                Direccion::NoSeVe
            }
        }
    }

    /// Recorre solo la interfaz del navegador. No entra en el contenido de la página.
    unsafe fn buscar(&self, h: HWND) -> Option<(IUIAutomationElement, String)> {
        let (uia, w) = self.uia.as_ref()?;
        let mut cola = VecDeque::from([(uia.ElementFromHandle(h).ok()?, 0)]);
        let mut vistos = 0;
        while let Some((e, nivel)) = cola.pop_front() {
            vistos += 1;
            if vistos > 500 {
                return None;
            }
            let tipo = e.CurrentControlType().unwrap_or_default();
            if tipo == UIA_DocumentControlTypeId {
                continue;
            }
            if tipo == UIA_EditControlTypeId {
                if let Some(v) = valor(&e).filter(|v| parece_direccion(v)) {
                    return Some((e, v));
                }
                continue;
            }
            if nivel < 14 {
                let mut hijo = w.GetFirstChildElement(&e).ok();
                while let Some(x) = hijo {
                    hijo = w.GetNextSiblingElement(&x).ok();
                    cola.push_back((x, nivel + 1));
                }
            }
        }
        None
    }
}

enum Direccion {
    Vale(Option<Lugar>),
    Editando,
    NoSeVe,
}

fn parece_direccion(v: &str) -> bool {
    !v.is_empty() && !v.contains(' ') && (v.contains('.') || v.contains("://"))
}

unsafe fn valor(e: &IUIAutomationElement) -> Option<String> {
    let p: IUIAutomationValuePattern = e.GetCurrentPatternAs(UIA_ValuePatternId).ok()?;
    p.CurrentValue().ok().map(|b| b.to_string())
}

unsafe fn titulo(h: HWND) -> Vec<u16> {
    let mut b = [0u16; 256];
    let n = GetWindowTextW(h, &mut b).max(0) as usize;
    b[..n].to_vec()
}

unsafe fn es_navegador(h: HWND) -> bool {
    let mut pid = 0;
    GetWindowThreadProcessId(h, Some(&mut pid));
    let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
    let mut b = [0u16; 1024];
    let mut n = b.len() as u32;
    let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
    let _ = CloseHandle(p);
    let ruta = String::from_utf16_lossy(&b[..n as usize]).to_lowercase();
    ok && ruta.rsplit('\\').next().is_some_and(|x| NAVEGADORES.contains(&x))
}

unsafe fn pantalla_completa(h: HWND) -> bool {
    let mut r = RECT::default();
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    GetWindowRect(h, &mut r).is_ok()
        && GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m).as_bool()
        && r == m.rcMonitor
}

// ---------- Inactividad y video ----------

pub fn quieto_seg() -> u64 {
    unsafe {
        let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if !GetLastInputInfo(&mut i).as_bool() {
            return 0;
        }
        GetTickCount().wrapping_sub(i.dwTime) as u64 / 1000
    }
}

/// Mientras se reproduce un video, el reproductor le pide a Windows que no apague la pantalla.
pub fn hay_video() -> bool {
    const PANTALLA_PEDIDA: u32 = 2;
    let mut e = 0u32;
    let r = unsafe { CallNtPowerInformation(SystemExecutionState, None, 0, Some(&mut e as *mut _ as *mut c_void), 4) };
    r.is_ok() && e & PANTALLA_PEDIDA != 0
}

// ---------- Cifrado con la cuenta de Windows de la persona ----------

unsafe fn tomar(b: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    let v = std::slice::from_raw_parts(b.pbData, b.cbData as usize).to_vec();
    let _ = LocalFree(Some(HLOCAL(b.pbData as *mut c_void)));
    v
}

fn blob(d: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: d.len() as u32, pbData: d.as_ptr() as *mut u8 }
}

pub fn cifrar(d: &[u8]) -> Option<Vec<u8>> {
    let mut s = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(&blob(d), PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut s).ok()?;
        Some(tomar(s))
    }
}

pub fn descifrar(d: &[u8]) -> Option<Vec<u8>> {
    let mut s = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(&blob(d), None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut s).ok()?;
        Some(tomar(s))
    }
}

