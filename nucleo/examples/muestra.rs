//! Datos inventados, solo para ver el panel mientras se diseña.
use chrono::{Days, NaiveDate};
use samay_nucleo::{datos::*, resumen::resumir, sitios::Red};
fn main() {
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let mut d = Datos { observar_desde: Some(hoy - Days::new(16)), ..Default::default() };
    let mut s: u32 = 7;
    let mut azar = move |n: u32| { s = s.wrapping_mul(1103515245).wrapping_add(12345); (s >> 16) % n };
    for k in (0..30u64).rev() {
        if k == 11 { continue }
        let dia = hoy - Days::new(k);
        let escala = if k > 9 { 100 } else { 62 };
        for h in [8u8, 11, 14, 15, 16, 19, 22, 23] {
            let t = dia.and_hms_opt(h as u32, 0, 0).unwrap();
            d.sumar(t, h, 900 + azar(1800), None);
            for (r, m) in [(Red::Youtube, 420), (Red::Instagram, 500), (Red::X, 260), (Red::Tiktok, 120)] {
                let peso = if (14..=16).contains(&h) || h >= 22 { 2 } else { 1 };
                let v = azar(m * peso * escala / 100 + 1);
                let uso = [Uso::Elegido, Uso::Enganche, Uso::Zapping][azar(3) as usize];
                d.sumar(t, h, v, Some((r, uso)));
            }
        }
        for (h, m) in [(15, Motivo::Postergar), (22, Motivo::Descansar), (14, Motivo::Costumbre)] {
            if azar(3) > 0 { d.motivos.push(Respuesta { cuando: dia.and_hms_opt(h, 9, 0).unwrap(), red: Red::X, motivo: m }) }
        }
    }
    let r: Vec<_> = [1, 7, 30].iter().map(|n| (n.to_string(), serde_json::to_value(resumir(&d, hoy, *n)).unwrap())).collect();
    println!("{}", serde_json::to_string(&r.into_iter().collect::<serde_json::Map<_, _>>()).unwrap());
}
