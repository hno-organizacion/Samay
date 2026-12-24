//! Un solo archivo local y cifrado. Samay no tiene ninguna función que use internet.
use crate::sistema;
use samay_nucleo::datos::Datos;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Archivo(PathBuf);

impl Archivo {
    pub fn en(carpeta: &Path) -> Self {
        let _ = fs::create_dir_all(carpeta);
        // La primera demo se llamaba Pausa: se conserva su registro.
        let anterior = carpeta.with_file_name("ar.pausa.app").join("datos.pausa");
        let actual = carpeta.join("datos.samay");
        if !actual.exists() && anterior.exists() {
            let _ = fs::rename(&anterior, &actual);
        }
        Self(actual)
    }

    /// Devuelve los datos y si hubo que empezar de cero porque el archivo no se pudo leer.
    pub fn leer(&self) -> (Datos, bool) {
        let Ok(crudo) = fs::read(&self.0) else { return (Datos::default(), false) };
        match sistema::descifrar(&crudo).and_then(|d| serde_json::from_slice(&d).ok()) {
            Some(d) => (d, false),
            None => {
                let _ = fs::rename(&self.0, self.0.with_extension("ilegible"));
                (Datos::default(), true)
            }
        }
    }

    /// Escribe aparte y reemplaza, para no dejar un archivo a medias si se corta la luz.
    pub fn guardar(&self, d: &Datos) -> Result<(), String> {
        let json = serde_json::to_vec(d).map_err(|e| e.to_string())?;
        let cifrado = sistema::cifrar(&json).ok_or("no se pudo cifrar")?;
        let nuevo = self.0.with_extension("nuevo");
        fs::write(&nuevo, cifrado).and_then(|_| fs::rename(&nuevo, &self.0)).map_err(|e| e.to_string())
    }

    pub fn borrar_ilegible(&self) {
        let _ = fs::remove_file(self.0.with_extension("ilegible"));
    }
}
