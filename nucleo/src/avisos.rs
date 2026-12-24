//! Cuándo hablar y cuándo callarse. Todos los avisos comparten un mismo tope.
use crate::datos::Ajustes;
use crate::detector::Patron;
use crate::sitios::Red;
use chrono::{Days, NaiveDate, NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "lowercase")]
pub enum Aviso {
    Scroll { red: Red, patron: Patron, minutos: u64 },
    Descanso { minutos: u64 },
    Limite { minutos: u64 },
    Noche,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Corto,
    Sigo,
    NoEra,
    SinRespuesta,
}

pub struct Estado {
    pub ahora_ms: u64,
    pub local: NaiveDateTime,
    pub patron: Option<(Red, Patron, u64)>,
    pub seguido_seg: u64,
    pub redes_hoy_seg: u32,
    pub en_red: bool,
    pub activa: bool,
}

#[derive(Default)]
pub struct Avisador {
    ultimo: Option<u64>,
    ultima_hora: VecDeque<u64>,
    silencio_scroll: u64,
    proximo_descanso_seg: Option<u64>,
    limite_avisado: Option<NaiveDate>,
    noche_avisada: Option<NaiveDate>,
}

const TOPE_POR_HORA: usize = 6;

impl Avisador {
    fn separacion(a: &Ajustes) -> u64 {
        if a.modo_prueba { 20_000 } else { 300_000 }
    }

    pub fn evaluar(&mut self, e: &Estado, a: &Ajustes) -> Option<Aviso> {
        if e.seguido_seg == 0 {
            self.proximo_descanso_seg = None;
        }
        while self.ultima_hora.front().is_some_and(|t| e.ahora_ms.saturating_sub(*t) > 3_600_000) {
            self.ultima_hora.pop_front();
        }
        if !e.activa
            || self.ultimo.is_some_and(|u| e.ahora_ms.saturating_sub(u) < Self::separacion(a))
            || (!a.modo_prueba && self.ultima_hora.len() >= TOPE_POR_HORA)
        {
            return None;
        }
        let aviso = self.elegir(e, a)?;
        self.ultimo = Some(e.ahora_ms);
        self.ultima_hora.push_back(e.ahora_ms);
        Some(aviso)
    }

    fn elegir(&mut self, e: &Estado, a: &Ajustes) -> Option<Aviso> {
        if let Some((red, patron, seg)) = e.patron {
            if e.en_red && e.ahora_ms >= self.silencio_scroll {
                return Some(Aviso::Scroll { red, patron, minutos: (seg / 60).max(1) });
            }
        }
        let hoy = e.local.date();
        if a.limite_min > 0 && e.en_red && e.redes_hoy_seg >= a.limite_min * 60 && self.limite_avisado != Some(hoy) {
            self.limite_avisado = Some(hoy);
            return Some(Aviso::Limite { minutos: a.limite_min as u64 });
        }
        if let Some(noche) = noche_de(e.local, a) {
            if self.noche_avisada != Some(noche) {
                self.noche_avisada = Some(noche);
                return Some(Aviso::Noche);
            }
        }
        if a.pausa_min > 0 {
            let cada = a.pausa_min as u64 * 60;
            let meta = self.proximo_descanso_seg.unwrap_or(cada);
            if e.seguido_seg >= meta {
                self.proximo_descanso_seg = Some(e.seguido_seg + cada);
                return Some(Aviso::Descanso { minutos: e.seguido_seg / 60 });
            }
        }
        None
    }

    pub fn respondio(&mut self, aviso: &Aviso, d: Decision, ahora_ms: u64, seguido_seg: u64, a: &Ajustes) {
        let min = |m: u64| if a.modo_prueba { m * 5_000 } else { m * 60_000 };
        self.ultimo = Some(ahora_ms);
        match (aviso, d) {
            (Aviso::Scroll { .. }, Decision::NoEra) => self.silencio_scroll = ahora_ms + min(15),
            (Aviso::Scroll { .. }, _) => self.silencio_scroll = ahora_ms + min(5),
            (Aviso::Descanso { .. }, Decision::Sigo) => self.proximo_descanso_seg = Some(seguido_seg + 600),
            _ => {}
        }
    }
}

/// La noche va desde la hora elegida hasta las 5, y pertenece al día en que empezó.
fn noche_de(t: NaiveDateTime, a: &Ajustes) -> Option<NaiveDate> {
    if !a.noche_activa {
        return None;
    }
    let m = t.hour() * 60 + t.minute();
    const FIN: u32 = 5 * 60;
    if a.noche_desde < FIN {
        return (m >= a.noche_desde && m < FIN).then(|| t.date());
    }
    if m >= a.noche_desde {
        Some(t.date())
    } else if m < FIN {
        t.date().checked_sub_days(Days::new(1))
    } else {
        None
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn estado(seg: u64, hora: &str) -> Estado {
        Estado {
            ahora_ms: seg * 1000,
            local: format!("2026-12-24T{hora}").parse().unwrap(),
            patron: None,
            seguido_seg: seg,
            redes_hoy_seg: 0,
            en_red: true,
            activa: true,
        }
    }
    const ZAP: Option<(Red, Patron, u64)> = Some((Red::X, Patron::Zapping, 61));

    #[test]
    fn separa_los_avisos_y_respeta_el_tope() {
        let a = Ajustes { pausa_min: 0, limite_min: 0, ..Default::default() };
        let mut v = Avisador::default();
        let avisos: Vec<u64> = (1..3600)
            .filter(|s| v.evaluar(&Estado { patron: ZAP, ..estado(*s, "15:00:00") }, &a).is_some())
            .collect();
        assert_eq!(avisos.len(), TOPE_POR_HORA);
        assert!(avisos.windows(2).all(|w| w[1] - w[0] >= 300));
    }

    #[test]
    fn no_era_da_mas_aire() {
        let a = Ajustes { pausa_min: 0, limite_min: 0, ..Default::default() };
        let mut v = Avisador::default();
        let av = v.evaluar(&Estado { patron: ZAP, ..estado(10, "15:00:00") }, &a).unwrap();
        v.respondio(&av, Decision::NoEra, 10_000, 10, &a);
        assert!(v.evaluar(&Estado { patron: ZAP, ..estado(800, "15:00:00") }, &a).is_none());
        assert!(v.evaluar(&Estado { patron: ZAP, ..estado(911, "15:00:00") }, &a).is_some());
    }

    #[test]
    fn descanso_a_la_hora_y_diez_minutos_mas() {
        let a = Ajustes { limite_min: 0, ..Default::default() };
        let mut v = Avisador::default();
        assert!(v.evaluar(&estado(3599, "15:00:00"), &a).is_none());
        let av = v.evaluar(&estado(3600, "15:00:00"), &a).unwrap();
        assert_eq!(av, Aviso::Descanso { minutos: 60 });
        v.respondio(&av, Decision::Sigo, 3_600_000, 3600, &a);
        assert!(v.evaluar(&estado(4100, "15:00:00"), &a).is_none());
        assert!(v.evaluar(&estado(4200, "15:00:00"), &a).is_some());
    }

    #[test]
    fn limite_una_vez_por_dia_y_solo_en_redes() {
        let a = Ajustes { pausa_min: 0, ..Default::default() };
        let mut v = Avisador::default();
        let e = |s, en_red| Estado { redes_hoy_seg: 3600, en_red, ..estado(s, "15:00:00") };
        assert!(v.evaluar(&e(1, false), &a).is_none());
        assert_eq!(v.evaluar(&e(2, true), &a), Some(Aviso::Limite { minutos: 60 }));
        assert!(v.evaluar(&e(5000, true), &a).is_none());
    }

    #[test]
    fn noche_una_vez_aunque_cruce_la_medianoche() {
        let a = Ajustes { pausa_min: 0, limite_min: 0, ..Default::default() };
        let mut v = Avisador::default();
        assert!(v.evaluar(&estado(1, "23:29:00"), &a).is_none());
        assert_eq!(v.evaluar(&estado(2, "23:30:00"), &a), Some(Aviso::Noche));
        let mut e = estado(3000, "00:40:00");
        e.local = "2026-12-25T00:40:00".parse().unwrap();
        assert!(v.evaluar(&e, &a).is_none());
        assert!(noche_de("2026-12-25T05:00:00".parse().unwrap(), &a).is_none());
    }
}
