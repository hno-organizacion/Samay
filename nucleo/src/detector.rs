//! Convierte gestos sueltos en una sesión y reconoce dos patrones:
//! zapping (saltos rápidos) y enganche (una cosa tras otra, más lento).
use crate::sitios::{Formato, Lugar, Red};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entrada {
    Rueda,
    FlechaAbajo,
    AvPag,
    Espacio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Patron {
    Zapping,
    Enganche,
}

#[derive(Debug, Clone, Copy)]
pub struct Umbrales {
    pub zapping_seg: u64,
    pub enganche_seg: u64,
    /// Sin gestos durante este tiempo, la sesión termina.
    pub corte_seg: u64,
    pub gestos_min: u32,
}

/// Entradas separadas por menos que esto son un mismo gesto (un giro largo de rueda, una tecla mantenida).
const UNIR_MS: u64 = 550;
const GESTO_MAX_MS: u64 = 3_000;
/// "Si no me engancha en 1 a 3 segundos, paso al siguiente".
const SALTO_MS: u64 = 3_000;

struct Sesion {
    red: Red,
    formato: Formato,
    inicio: u64,
    gesto_inicio: u64,
    ultima: u64,
    gestos: u32,
    /// (momento, fue un salto rápido)
    recientes: VecDeque<(u64, bool)>,
}

#[derive(Default)]
pub struct Detector {
    sesion: Option<Sesion>,
}

impl Detector {
    pub fn entrada(&mut self, ahora: u64, que: Entrada, lugar: Option<Lugar>, escribiendo: bool, u: &Umbrales) {
        let Some(lugar) = lugar else { return };
        if que != Entrada::Rueda && escribiendo {
            return;
        }
        // En los videos, espacio es pausa.
        if que == Entrada::Espacio && lugar.formato == Formato::Video {
            return;
        }
        self.vencer(ahora, u);
        match &mut self.sesion {
            Some(s) if s.red == lugar.red => {
                s.formato = lugar.formato;
                let quieto = ahora.saturating_sub(s.ultima);
                if quieto < UNIR_MS && ahora.saturating_sub(s.gesto_inicio) < GESTO_MAX_MS {
                    s.ultima = ahora;
                    return;
                }
                s.gestos += 1;
                s.recientes.push_back((ahora, quieto <= SALTO_MS));
                s.gesto_inicio = ahora;
                s.ultima = ahora;
            }
            _ => {
                self.sesion = Some(Sesion {
                    red: lugar.red,
                    formato: lugar.formato,
                    inicio: ahora,
                    gesto_inicio: ahora,
                    ultima: ahora,
                    gestos: 1,
                    recientes: VecDeque::new(),
                })
            }
        }
    }

    fn vencer(&mut self, ahora: u64, u: &Umbrales) {
        if self.sesion.as_ref().is_some_and(|s| ahora.saturating_sub(s.ultima) > u.corte_seg * 1000) {
            self.sesion = None;
        }
    }

    /// Patrón vigente en este instante, si lo hay, con los segundos que lleva la sesión.
    pub fn patron(&mut self, ahora: u64, u: &Umbrales) -> Option<(Red, Patron, u64)> {
        self.vencer(ahora, u);
        let s = self.sesion.as_mut()?;
        let edad = ahora.saturating_sub(s.inicio);
        let ventana = u.zapping_seg * 1000;
        while s.recientes.front().is_some_and(|(t, _)| ahora.saturating_sub(*t) > ventana) {
            s.recientes.pop_front();
        }
        let total = s.recientes.len();
        let rapidos = s.recientes.iter().filter(|(_, r)| *r).count();
        // Leer un muro también pide mover la rueda seguido: ahí se exige más ritmo.
        let cada_seg = if s.formato == Formato::Video { 6 } else { 4 };
        let minimo = (u.zapping_seg / cada_seg).max(3) as usize;
        if edad >= ventana && rapidos >= minimo && rapidos * 10 >= total * 7 {
            return Some((s.red, Patron::Zapping, edad / 1000));
        }
        if edad >= u.enganche_seg * 1000 && s.gestos >= u.gestos_min {
            return Some((s.red, Patron::Enganche, edad / 1000));
        }
        None
    }

    pub fn reiniciar(&mut self) {
        self.sesion = None;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const U: Umbrales = Umbrales { zapping_seg: 60, enganche_seg: 120, corte_seg: 60, gestos_min: 5 };
    const SHORTS: Option<Lugar> = Some(Lugar { red: Red::Youtube, formato: Formato::Video });
    const MURO: Option<Lugar> = Some(Lugar { red: Red::X, formato: Formato::Muro });

    /// Hace un gesto cada `cada` ms hasta `hasta` y devuelve cuándo apareció el primer patrón.
    fn correr(que: Entrada, lugar: Option<Lugar>, cada: u64, hasta: u64, escribiendo: bool) -> Option<(u64, Patron)> {
        let mut d = Detector::default();
        let mut t = 0;
        while t <= hasta {
            if t % cada == 0 {
                for k in 0..4 {
                    d.entrada(t + k * 20, que, lugar, escribiendo, &U);
                }
            }
            if let Some((_, p, _)) = d.patron(t + 90, &U) {
                return Some((t / 1000, p));
            }
            t += 100;
        }
        None
    }

    #[test]
    fn zapping_avisa_al_minuto() {
        let (s, p) = correr(Entrada::Rueda, SHORTS, 2_000, 200_000, false).unwrap();
        assert_eq!(p, Patron::Zapping);
        assert!((60..=62).contains(&s), "{s}");
    }

    #[test]
    fn mirar_shorts_enteros_es_enganche_a_los_dos_minutos() {
        let (s, p) = correr(Entrada::FlechaAbajo, SHORTS, 20_000, 300_000, false).unwrap();
        assert_eq!(p, Patron::Enganche);
        assert!((120..=122).contains(&s), "{s}");
    }

    #[test]
    fn publicaciones_e_hilos() {
        assert_eq!(correr(Entrada::Rueda, MURO, 8_000, 300_000, false).unwrap().1, Patron::Enganche);
        assert_eq!(correr(Entrada::Espacio, MURO, 2_500, 300_000, false).unwrap().1, Patron::Zapping);
        assert_eq!(correr(Entrada::AvPag, MURO, 10_000, 300_000, false).unwrap().1, Patron::Enganche);
    }

    #[test]
    fn no_molesta_cuando_no_corresponde() {
        assert_eq!(correr(Entrada::Rueda, None, 1_000, 600_000, false), None, "otra página");
        assert_eq!(correr(Entrada::Espacio, SHORTS, 5_000, 600_000, false), None, "pausar un video");
        assert_eq!(correr(Entrada::Espacio, MURO, 1_000, 600_000, true), None, "escribir un mensaje");
        assert_eq!(correr(Entrada::Rueda, SHORTS, 70_000, 900_000, false), None, "uso muy espaciado");
    }

    #[test]
    fn pocos_gestos_no_alcanzan() {
        assert_eq!(correr(Entrada::Rueda, MURO, 45_000, 170_000, false), None);
    }

    #[test]
    fn una_rueda_continua_es_un_solo_gesto() {
        let mut d = Detector::default();
        for k in 0..20 {
            d.entrada(k * 50, Entrada::Rueda, MURO, false, &U);
        }
        assert_eq!(d.sesion.unwrap().gestos, 1);
    }

    #[test]
    fn cambiar_de_red_empieza_de_nuevo() {
        let mut d = Detector::default();
        for k in 0..50 {
            d.entrada(k * 2000, Entrada::Rueda, SHORTS, false, &U);
        }
        assert!(d.patron(100_000, &U).is_some());
        d.entrada(101_000, Entrada::Rueda, MURO, false, &U);
        assert!(d.patron(101_500, &U).is_none());
    }
}
