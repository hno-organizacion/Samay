//! Tiempo seguido frente a la computadora.
#[derive(Default)]
pub struct Pantalla {
    seguido: u64,
    ultimo: Option<u64>,
}

/// Sin tocar nada durante este tiempo, y sin video, cuenta como pausa.
pub const PAUSA_SEG: u64 = 300;
/// Con un video puesto se sigue contando, pero no para siempre (puede haber quedado solo).
const VIDEO_MAX_SEG: u64 = 2 * 3600;

pub struct Lectura {
    pub activa: bool,
    pub seguido_seg: u64,
    /// Segundos a sumar desde la lectura anterior.
    pub delta: u64,
}

impl Pantalla {
    pub fn leer(&mut self, ahora_ms: u64, quieto_seg: u64, video: bool) -> Lectura {
        let paso = self.ultimo.map_or(0, |u| ahora_ms.saturating_sub(u) / 1000);
        if paso > 0 || self.ultimo.is_none() {
            // Conserva los milisegundos sobrantes para no perder tiempo de a poco.
            self.ultimo = Some(self.ultimo.map_or(ahora_ms, |u| u + paso * 1000));
        }
        if paso > 120 {
            // La computadora estuvo suspendida.
            self.seguido = 0;
            return Lectura { activa: false, seguido_seg: 0, delta: 0 };
        }
        let activa = quieto_seg < PAUSA_SEG || (video && quieto_seg < VIDEO_MAX_SEG);
        if activa {
            self.seguido += paso;
        } else {
            self.seguido = 0;
        }
        Lectura { activa, seguido_seg: self.seguido, delta: if activa { paso } else { 0 } }
    }

    pub fn reiniciar(&mut self) {
        self.seguido = 0;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cuenta_y_se_reinicia_con_una_pausa() {
        let mut p = Pantalla::default();
        for s in 0..=600 {
            p.leer(s * 1000, 0, false);
        }
        assert_eq!(p.leer(601_000, 0, false).seguido_seg, 601);
        assert!(p.leer(602_000, 200, true).activa);
        assert!(p.leer(603_000, 400, true).activa, "mirando un video");
        assert_eq!(p.leer(604_000, 400, false).seguido_seg, 0);
    }

    #[test]
    fn suspender_no_suma() {
        let mut p = Pantalla::default();
        p.leer(0, 0, false);
        let l = p.leer(8 * 3600 * 1000, 0, false);
        assert_eq!((l.delta, l.seguido_seg), (0, 0));
    }

    #[test]
    fn no_pierde_milisegundos() {
        let mut p = Pantalla::default();
        let total: u64 = (0..=1000).map(|k| p.leer(k * 1100, 0, false).delta).sum();
        assert_eq!(total, 1100);
    }
}
