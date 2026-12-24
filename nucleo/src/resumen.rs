//! Lo que muestra el panel. Describe; no puntúa ni diagnostica.
use crate::datos::{Datos, Motivo, PorUso, DIAS_OBSERVACION};
use crate::sitios::Red;
use chrono::{Days, NaiveDate, Timelike};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub struct Dia {
    pub fecha: NaiveDate,
    pub uso: PorUso,
    pub pantalla: u32,
    /// Falso si Samay no estuvo abierta ese día: no es lo mismo que cero.
    pub hay_datos: bool,
}

#[derive(Serialize)]
pub struct PorRed {
    pub red: Red,
    pub uso: PorUso,
}

#[derive(Serialize)]
pub struct Comparacion {
    /// Promedio diario en segundos durante la observación y ahora.
    pub antes: u32,
    pub ahora: u32,
    pub dias: u32,
    /// Positivo si bajó.
    pub diferencia_total: i64,
}

#[derive(Serialize)]
pub struct Habito {
    pub motivo: Motivo,
    pub desde: u32,
    pub hasta: u32,
    pub veces: u32,
    pub de: u32,
}

#[derive(Serialize)]
pub struct Resumen {
    pub desde: NaiveDate,
    pub hasta: NaiveDate,
    pub uso: PorUso,
    pub pantalla: u32,
    pub dias: Vec<Dia>,
    pub redes: Vec<PorRed>,
    pub horas: Vec<PorUso>,
    pub comparacion: Option<Comparacion>,
    pub observando: Option<u32>,
    pub motivos: BTreeMap<Motivo, u32>,
    pub habito: Option<Habito>,
}

const VENTANA_H: u32 = 3;

pub fn resumir(d: &Datos, hoy: NaiveDate, cuantos: u64) -> Resumen {
    let desde = hoy - Days::new(cuantos.clamp(1, 366) - 1);
    let mut horas = vec![[0u32; 3]; 24];
    let mut redes: BTreeMap<Red, PorUso> = BTreeMap::new();
    let mut dias = Vec::new();
    let (mut uso, mut pantalla) = ([0u32; 3], 0);

    let mut fecha = desde;
    while fecha <= hoy {
        let mut dia = Dia { fecha, uso: [0; 3], pantalla: 0, hay_datos: false };
        for (h, hora) in d.dias.get(&fecha).into_iter().flatten() {
            dia.hay_datos = true;
            dia.pantalla += hora.pantalla;
            for (red, v) in &hora.redes {
                for i in 0..3 {
                    dia.uso[i] += v[i];
                    redes.entry(*red).or_default()[i] += v[i];
                    if let Some(x) = horas.get_mut(*h as usize) {
                        x[i] += v[i];
                    }
                }
            }
        }
        for i in 0..3 {
            uso[i] += dia.uso[i];
        }
        pantalla += dia.pantalla;
        dias.push(dia);
        fecha = fecha + Days::new(1);
    }
    let mut redes: Vec<PorRed> = redes.into_iter().map(|(red, uso)| PorRed { red, uso }).collect();
    redes.retain(|r| r.uso.iter().sum::<u32>() > 0);
    redes.sort_by_key(|r| std::cmp::Reverse(r.uso.iter().sum::<u32>()));

    let mut motivos = BTreeMap::new();
    for m in d.motivos.iter().filter(|m| m.cuando.date() >= desde && m.cuando.date() <= hoy) {
        *motivos.entry(m.motivo).or_insert(0) += 1;
    }
    let observando = d
        .observando(hoy)
        .then(|| (hoy - d.observar_desde.unwrap()).num_days() as u32 + 1);

    Resumen {
        desde,
        hasta: hoy,
        uso,
        pantalla,
        dias,
        redes,
        horas,
        comparacion: comparar(d, hoy),
        observando,
        habito: habito(d, desde, hoy),
        motivos,
    }
}

/// Últimos días completos (hasta 7) contra la semana de observación.
fn comparar(d: &Datos, hoy: NaiveDate) -> Option<Comparacion> {
    let ini = d.observar_desde?;
    let fin = ini + Days::new(DIAS_OBSERVACION);
    let base: Vec<u32> = d.dias.range(ini..fin).map(|(f, _)| d.redes_en(*f)).collect();
    if hoy <= fin || base.len() < 3 {
        return None;
    }
    let ahora: Vec<u32> = d.dias.range(fin..hoy).rev().take(7).map(|(f, _)| d.redes_en(*f)).collect();
    if ahora.len() < 3 {
        return None;
    }
    let prom = |v: &[u32]| (v.iter().map(|x| *x as u64).sum::<u64>() / v.len() as u64) as u32;
    let (a, b) = (prom(&base), prom(&ahora));
    Some(Comparacion {
        antes: a,
        ahora: b,
        dias: ahora.len() as u32,
        diferencia_total: (a as i64 - b as i64) * ahora.len() as i64,
    })
}

/// "Casi siempre que marcaste X fue entre tal y tal hora": pide 5 respuestas y 70 % en 3 horas.
fn habito(d: &Datos, desde: NaiveDate, hoy: NaiveDate) -> Option<Habito> {
    let mut por: BTreeMap<Motivo, [u32; 24]> = BTreeMap::new();
    for m in d.motivos.iter().filter(|m| m.cuando.date() >= desde && m.cuando.date() <= hoy) {
        por.entry(m.motivo).or_insert([0; 24])[m.cuando.hour() as usize] += 1;
    }
    por.into_iter()
        .filter_map(|(motivo, h)| {
            let de: u32 = h.iter().sum();
            let (ini, veces) = (0..24u32)
                .map(|i| (i, (0..VENTANA_H).map(|k| h[((i + k) % 24) as usize]).sum::<u32>()))
                .max_by_key(|(i, v)| (*v, std::cmp::Reverse(*i)))?;
            if de < 5 || veces * 10 < de * 7 {
                return None;
            }
            // Recorta los bordes vacíos: "entre las 14 y las 15" dice más que "entre las 12 y las 15".
            let con: Vec<u32> = (0..VENTANA_H).filter(|k| h[((ini + k) % 24) as usize] > 0).collect();
            let (a, b) = (*con.first()?, *con.last()?);
            Some(Habito { motivo, desde: (ini + a) % 24, hasta: (ini + b + 1) % 24, veces, de })
        })
        .max_by_key(|h| h.veces)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::datos::{Respuesta, Uso};

    fn dia(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, n).unwrap()
    }
    fn con(d: &mut Datos, n: u32, seg: u32) {
        d.sumar(dia(n).and_hms_opt(15, 0, 0).unwrap(), 15, seg, Some((Red::X, Uso::Enganche)));
    }

    #[test]
    fn totales() {
        let mut d = Datos::default();
        con(&mut d, 20, 100);
        con(&mut d, 24, 50);
        con(&mut d, 1, 999);
        let r = resumir(&d, dia(24), 7);
        assert_eq!((r.dias.len(), r.uso, r.horas[15]), (7, [0, 150, 0], [0, 150, 0]));
        assert!(r.dias[6].hay_datos && !r.dias[5].hay_datos);
        assert!(r.comparacion.is_none(), "sin observación no se inventa un ahorro");
    }

    #[test]
    fn comparacion_puede_subir_o_bajar() {
        let mut d = Datos { observar_desde: Some(dia(1)), ..Default::default() };
        for n in 1..=7 {
            con(&mut d, n, 3600);
        }
        for n in 8..=10 {
            con(&mut d, n, 1800);
        }
        con(&mut d, 11, 9000);
        assert!(resumir(&d, dia(10), 7).comparacion.is_none(), "faltan días");
        let c = resumir(&d, dia(11), 7).comparacion.unwrap();
        assert_eq!((c.antes, c.ahora, c.dias, c.diferencia_total), (3600, 1800, 3, 5400));
        for n in 11..=17 {
            con(&mut d, n, 7200);
        }
        assert!(resumir(&d, dia(18), 7).comparacion.unwrap().diferencia_total < 0);
    }

    #[test]
    fn habito_solo_con_evidencia() {
        let mut d = Datos::default();
        let mut marcar = |n: u32, h: u32| {
            d.motivos.push(Respuesta { cuando: dia(n).and_hms_opt(h, 5, 0).unwrap(), red: Red::X, motivo: Motivo::Postergar });
            habito(&d, dia(1), dia(24)).map(|h| (h.desde, h.veces, h.de))
        };
        assert_eq!(marcar(20, 14), None);
        marcar(21, 15);
        marcar(22, 14);
        assert_eq!(marcar(23, 16), None, "cuatro respuestas no alcanzan");
        assert_eq!(marcar(24, 9), Some((14, 4, 5)));
        marcar(24, 3);
        assert_eq!(marcar(24, 22), None, "disperso");
    }
}
