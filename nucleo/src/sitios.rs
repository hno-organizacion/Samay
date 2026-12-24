//! Reconoce en qué red está la persona a partir de la dirección del navegador.
//! La dirección se usa en el momento y nunca se guarda.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Red {
    Youtube,
    Instagram,
    Facebook,
    X,
    Tiktok,
}

impl Red {
    pub const TODAS: [Red; 5] = [Red::Youtube, Red::Instagram, Red::Facebook, Red::X, Red::Tiktok];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    /// Videos cortos: cada gesto salta al siguiente.
    Video,
    /// Publicaciones e hilos.
    Muro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lugar {
    pub red: Red,
    pub formato: Formato,
}

/// `None` significa "no vigilar": otra página, mensajes privados, ajustes, etc.
pub fn reconocer(direccion: &str) -> Option<Lugar> {
    let d = direccion.trim().to_ascii_lowercase();
    let d = d.strip_prefix("https://").or_else(|| d.strip_prefix("http://")).unwrap_or(&d);
    let fin = d.find(['/', '?', '#']).unwrap_or(d.len());
    let (host, resto) = d.split_at(fin);
    let host = host.split(':').next().unwrap_or(host);
    let ruta = resto.split(['?', '#']).next().unwrap_or("");
    let primero = ruta.trim_start_matches('/').split('/').next().unwrap_or("");
    let es = |dominio: &str| host == dominio || host.strip_suffix(dominio).is_some_and(|p| p.ends_with('.'));

    let (red, formato) = if es("youtube.com") {
        if primero != "shorts" {
            return None;
        }
        (Red::Youtube, Formato::Video)
    } else if es("instagram.com") {
        match primero {
            "direct" | "accounts" => return None,
            "reels" | "reel" => (Red::Instagram, Formato::Video),
            _ => (Red::Instagram, Formato::Muro),
        }
    } else if es("facebook.com") {
        match primero {
            "messages" | "marketplace" | "settings" | "business" | "login" => return None,
            "reel" | "reels" | "watch" => (Red::Facebook, Formato::Video),
            _ if host.starts_with("business.") || host.starts_with("developers.") || host.starts_with("adsmanager.") => return None,
            _ => (Red::Facebook, Formato::Muro),
        }
    } else if es("x.com") || es("twitter.com") {
        match primero {
            "messages" | "settings" | "compose" | "i" | "login" => return None,
            _ => (Red::X, Formato::Muro),
        }
    } else if es("tiktok.com") {
        match primero {
            "messages" | "upload" | "tiktokstudio" | "setting" | "login" => return None,
            _ => (Red::Tiktok, Formato::Video),
        }
    } else {
        return None;
    };
    Some(Lugar { red, formato })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn r(u: &str) -> Option<(Red, Formato)> {
        reconocer(u).map(|l| (l.red, l.formato))
    }

    #[test]
    fn redes_vigiladas() {
        assert_eq!(r("youtube.com/shorts/abc123"), Some((Red::Youtube, Formato::Video)));
        assert_eq!(r("https://www.instagram.com/reels/xyz/"), Some((Red::Instagram, Formato::Video)));
        assert_eq!(r("https://www.instagram.com/"), Some((Red::Instagram, Formato::Muro)));
        assert_eq!(r("x.com/home"), Some((Red::X, Formato::Muro)));
        assert_eq!(r("https://x.com/alguien/status/123?s=20"), Some((Red::X, Formato::Muro)));
        assert_eq!(r("facebook.com"), Some((Red::Facebook, Formato::Muro)));
        assert_eq!(r("facebook.com/reel/1"), Some((Red::Facebook, Formato::Video)));
        assert_eq!(r("tiktok.com/foryou"), Some((Red::Tiktok, Formato::Video)));
    }

    #[test]
    fn lo_demas_no_se_vigila() {
        for u in [
            "youtube.com/watch?v=1", "youtube.com", "instagram.com/direct/inbox", "x.com/messages",
            "facebook.com/messages/t/1", "business.facebook.com/latest", "netflix.com/browse", "notx.com/home", "ex.com",
            "google.com/search?q=youtube.com/shorts", "", "buscar algo", "tiktok.com/messages",
        ] {
            assert_eq!(r(u), None, "{u}");
        }
    }
}
