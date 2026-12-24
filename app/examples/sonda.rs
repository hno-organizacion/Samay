//! Comprueba en Windows (o Wine) la parte nativa sin abrir ventanas:
//! simula gestos y verifica que se detecten, y que el cifrado vaya y vuelva.
#[cfg(windows)]
#[allow(dead_code)]
#[path = "../src/win.rs"]
mod win;

#[cfg(windows)]
fn main() {
    use std::sync::{Arc, Mutex};
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let v = Arc::new(Mutex::new(vec![]));
    let w = v.clone();
    win::escuchar(move |e, escribiendo| w.lock().unwrap().push((e, escribiendo)));
    let pausa = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
    pausa(800);
    let rueda = |d: i32| unsafe {
        let i = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { mouseData: d as u32, dwFlags: MOUSEEVENTF_WHEEL, ..Default::default() } } };
        SendInput(&[i], std::mem::size_of::<INPUT>() as i32)
    };
    let tecla = |k: VIRTUAL_KEY| unsafe {
        for f in [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP] {
            let i = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: f, ..Default::default() } } };
            SendInput(&[i], std::mem::size_of::<INPUT>() as i32);
        }
    };
    rueda(-120); rueda(120); tecla(VK_DOWN); tecla(VK_NEXT); tecla(VK_SPACE); tecla(VK_UP);
    pausa(300);
    tecla(VK_A); pausa(50); tecla(VK_SPACE);
    pausa(500);
    println!("gestos: {:?}", v.lock().unwrap());
    let c = win::cifrar(b"hola").expect("cifrar");
    println!("cifrado: distinto={} vuelve={}", c != b"hola", win::descifrar(&c).as_deref() == Some(b"hola"));
    println!("quieto: {} s, video: {}", win::quieto_seg(), win::hay_video());
    let mut s = win::Sonda::nueva();
    println!("lugar sin navegador: {:?}, leyo: {:?}", s.lugar(), s.leyo);
}
#[cfg(not(windows))]
fn main() {}
