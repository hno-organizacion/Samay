//! Reemplazo de `win` para desarrollar fuera de Windows: simula a alguien haciendo zapping en Shorts.
use samay_nucleo::detector::Entrada;
use samay_nucleo::sitios::{reconocer, Lugar};

pub fn escuchar(f: impl Fn(Entrada, bool) + Send + Sync + 'static) {
    if std::env::var_os("SAMAY_SIMULAR").is_none() {
        return;
    }
    std::thread::spawn(move || loop {
        f(Entrada::Rueda, false);
        std::thread::sleep(std::time::Duration::from_millis(2_000));
    });
}

pub struct Sonda {
    pub leyo: Option<bool>,
}
impl Sonda {
    pub fn nueva() -> Self {
        Sonda { leyo: Some(true) }
    }
    pub fn lugar(&mut self) -> Option<Lugar> {
        std::env::var("SAMAY_SIMULAR").ok().and_then(|u| reconocer(&u))
    }
}
pub fn quieto_seg() -> u64 {
    0
}
pub fn hay_video() -> bool {
    false
}
pub fn cifrar(d: &[u8]) -> Option<Vec<u8>> {
    Some(d.to_vec())
}
pub fn descifrar(d: &[u8]) -> Option<Vec<u8>> {
    Some(d.to_vec())
}
