//! Lo único que Samay guarda: segundos por hora, red y tipo de uso, más las respuestas
//! que la persona elige dar. Nunca direcciones, textos ni teclas.
use crate::detector::{Patron, Umbrales};
use crate::sitios::Red;
use chrono::{Days, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tema {
    Clasico,
    Terminal,
    Papel,
    Dulce,
    /// También el que se usa si el archivo trae un tema que esta versión no conoce.
    #[default]
    #[serde(other)]
    Samay,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Actividad {
    pub nombre: String,
    pub minutos: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub bienvenida_hecha: bool,
    pub tema: Tema,
    pub redes: BTreeSet<Red>,
    pub zapping_seg: u64,
    pub enganche_seg: u64,
    /// 0 desactiva cada uno de estos.
    pub pausa_min: u32,
    pub limite_min: u32,
    pub noche_activa: bool,
    /// Minutos desde medianoche.
    pub noche_desde: u32,
    pub preguntar_motivo: bool,
    pub modo_prueba: bool,
    pub actividades: Vec<Actividad>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            bienvenida_hecha: false,
            tema: Tema::Samay,
            redes: Red::TODAS.into(),
            zapping_seg: 60,
            enganche_seg: 120,
            pausa_min: 60,
            limite_min: 60,
            noche_activa: true,
            noche_desde: 23 * 60 + 30,
            preguntar_motivo: true,
            modo_prueba: false,
            actividades: vec![Actividad { nombre: "Caminar".into(), minutos: 30 }],
        }
    }
}

impl Ajustes {
    /// Mantiene los valores dentro de lo razonable, vengan de donde vengan.
    pub fn sanear(mut self) -> Self {
        self.zapping_seg = self.zapping_seg.clamp(30, 1800);
        self.enganche_seg = self.enganche_seg.clamp(60, 3600);
        self.pausa_min = self.pausa_min.min(480);
        self.limite_min = self.limite_min.min(1440);
        self.noche_desde = self.noche_desde.min(1439);
        self.actividades.retain(|a| !a.nombre.trim().is_empty() && a.minutos > 0);
        self.actividades.truncate(5);
        for a in &mut self.actividades {
            a.nombre = a.nombre.trim().chars().take(40).collect();
            a.minutos = a.minutos.min(1440);
        }
        self
    }

    /// `paciencia` crece cuando la persona marca "no era doomscrolling" en esa red.
    pub fn umbrales(&self, paciencia: f32) -> Umbrales {
        if self.modo_prueba {
            return Umbrales { zapping_seg: 15, enganche_seg: 30, corte_seg: 60, gestos_min: 3 };
        }
        let x = |s: u64| (s as f32 * paciencia) as u64;
        Umbrales { zapping_seg: x(self.zapping_seg), enganche_seg: x(self.enganche_seg), corte_seg: 60, gestos_min: 5 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motivo {
    Descansar,
    Aburrimiento,
    Postergar,
    Compania,
    Informarme,
    Costumbre,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Uso {
    Elegido,
    Enganche,
    Zapping,
}

impl From<Patron> for Uso {
    fn from(p: Patron) -> Self {
        match p {
            Patron::Zapping => Uso::Zapping,
            Patron::Enganche => Uso::Enganche,
        }
    }
}

/// Segundos por tipo de uso, en el orden de `Uso`.
pub type PorUso = [u32; 3];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Hora {
    pub pantalla: u32,
    pub redes: BTreeMap<Red, PorUso>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Respuesta {
    pub cuando: NaiveDateTime,
    pub red: Red,
    pub motivo: Motivo,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Datos {
    pub ajustes: Ajustes,
    pub dias: BTreeMap<NaiveDate, BTreeMap<u8, Hora>>,
    pub motivos: Vec<Respuesta>,
    pub paciencia: BTreeMap<Red, f32>,
    /// Primer día de la semana de observación, si la persona la eligió.
    pub observar_desde: Option<NaiveDate>,
}

pub const DIAS_OBSERVACION: u64 = 7;
/// Se conserva un año; lo anterior se borra solo.
const CONSERVAR_DIAS: u64 = 366;

impl Datos {
    pub fn sumar(&mut self, cuando: NaiveDateTime, hora: u8, delta: u32, red: Option<(Red, Uso)>) {
        let h = self.dias.entry(cuando.date()).or_default().entry(hora).or_default();
        h.pantalla += delta;
        if let Some((red, uso)) = red {
            h.redes.entry(red).or_default()[uso as usize] += delta;
        }
    }

    /// Un patrón se reconoce recién al minuto o a los dos minutos: pasa ese tramo a su tipo real.
    pub fn reclasificar(&mut self, cuando: NaiveDateTime, hora: u8, red: Red, uso: Uso, mut seg: u32) {
        let mut mover = |fecha: NaiveDate, hora: u8| {
            if let Some(v) = self.dias.get_mut(&fecha).and_then(|d| d.get_mut(&hora)).and_then(|h| h.redes.get_mut(&red)) {
                let m = seg.min(v[0]);
                v[0] -= m;
                v[uso as usize] += m;
                seg -= m;
            }
        };
        mover(cuando.date(), hora);
        if hora > 0 {
            mover(cuando.date(), hora - 1);
        }
    }

    pub fn redes_en(&self, fecha: NaiveDate) -> u32 {
        self.dias.get(&fecha).map_or(0, |d| d.values().flat_map(|h| h.redes.values()).flatten().sum())
    }

    pub fn observando(&self, hoy: NaiveDate) -> bool {
        self.observar_desde.is_some_and(|d| hoy >= d && (hoy - d).num_days() < DIAS_OBSERVACION as i64)
    }

    pub fn paciencia_de(&self, red: Red) -> f32 {
        self.paciencia.get(&red).copied().unwrap_or(1.0)
    }

    pub fn no_era(&mut self, red: Red) {
        let p = (self.paciencia_de(red) * 1.25).min(3.0);
        self.paciencia.insert(red, p);
    }

    pub fn podar(&mut self, hoy: NaiveDate) {
        if let Some(limite) = hoy.checked_sub_days(Days::new(CONSERVAR_DIAS)) {
            self.dias.retain(|d, _| *d >= limite);
            self.motivos.retain(|m| m.cuando.date() >= limite);
        }
    }

    pub fn borrar_todo(&mut self) {
        self.dias.clear();
        self.motivos.clear();
        self.paciencia.clear();
        self.observar_desde = None;
    }

    pub fn borrar_motivos(&mut self) {
        self.motivos.clear();
    }

    /// Borra desde `desde` hasta `hasta`, ambos incluidos.
    pub fn borrar_periodo(&mut self, desde: NaiveDate, hasta: NaiveDate) {
        self.dias.retain(|d, _| *d < desde || *d > hasta);
        self.motivos.retain(|m| m.cuando.date() < desde || m.cuando.date() > hasta);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn f(s: &str) -> NaiveDateTime {
        s.parse().unwrap()
    }

    #[test]
    fn suma_y_reclasifica_incluso_entre_horas() {
        let mut d = Datos::default();
        let t = f("2026-12-24T15:59:00");
        d.sumar(t, 15, 40, Some((Red::X, Uso::Elegido)));
        d.sumar(t, 16, 30, Some((Red::X, Uso::Elegido)));
        d.reclasificar(t, 16, Red::X, Uso::Zapping, 60);
        let dia = &d.dias[&t.date()];
        assert_eq!(dia[&16].redes[&Red::X], [0, 0, 30]);
        assert_eq!(dia[&15].redes[&Red::X], [10, 0, 30]);
        assert_eq!(d.redes_en(t.date()), 70);
    }

    #[test]
    fn borrar_es_borrar() {
        let mut d = Datos::default();
        for dia in 20..=24 {
            let t = f(&format!("2026-12-{dia}T10:00:00"));
            d.sumar(t, 10, 60, Some((Red::X, Uso::Elegido)));
            d.motivos.push(Respuesta { cuando: t, red: Red::X, motivo: Motivo::Costumbre });
        }
        d.borrar_periodo("2026-12-23".parse().unwrap(), "2026-12-24".parse().unwrap());
        assert_eq!((d.dias.len(), d.motivos.len()), (3, 3));
        d.borrar_motivos();
        assert_eq!((d.dias.len(), d.motivos.len()), (3, 0));
        d.borrar_todo();
        assert!(d.dias.is_empty());
    }

    #[test]
    fn observacion_dura_siete_dias() {
        let mut d = Datos::default();
        let ini: NaiveDate = "2026-12-01".parse().unwrap();
        assert!(!d.observando(ini));
        d.observar_desde = Some(ini);
        assert!(d.observando("2026-12-07".parse().unwrap()));
        assert!(!d.observando("2026-12-08".parse().unwrap()));
    }

    #[test]
    fn datos_viejos_o_incompletos_se_leen_igual() {
        let d: Datos = serde_json::from_str(r#"{"ajustes":{"limite_min":30}}"#).unwrap();
        assert_eq!((d.ajustes.limite_min, d.ajustes.pausa_min), (30, 60));
        let ida = serde_json::to_string(&d).unwrap();
        assert!(serde_json::from_str::<Datos>(&ida).is_ok());
        let t = |s: &str| serde_json::from_str::<Datos>(&format!(r#"{{"ajustes":{{"tema":"{s}"}}}}"#)).unwrap().ajustes.tema;
        assert_eq!((t("dulce"), t("samay"), t("inventado")), (Tema::Dulce, Tema::Samay, Tema::Samay));
    }
}
