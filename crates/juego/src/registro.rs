//! Historial de manos y notas, en la carpeta `registros/` del proyecto.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

pub struct Registro {
    carpeta: PathBuf,
}

/// Decodifica `%XX` de una ruta.
fn decodificar(texto: &str) -> String {
    let b = texto.as_bytes();
    let (mut salida, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        let hex = (b[i] == b'%')
            .then(|| texto.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        salida.push(hex.unwrap_or(b[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&salida).into_owned()
}

fn texto_json(t: &str) -> String {
    let mut s = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            c if c.is_control() => s.push(' '),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

impl Registro {
    pub fn abrir() -> Registro {
        let carpeta = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../registros"));
        if let Err(e) = fs::create_dir_all(&carpeta) {
            eprintln!("No se va a guardar el historial: {e}");
        }
        Registro { carpeta }
    }

    fn agregar(&self, archivo: &str, linea: &str) {
        let resultado = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.carpeta.join(archivo))
            .and_then(|mut f| writeln!(f, "{linea}"));
        if let Err(e) = resultado {
            eprintln!("No pude guardar en {archivo}: {e}");
        }
    }

    pub fn guardar_mano(&self, linea: &str) {
        self.agregar("manos.jsonl", linea);
    }

    /// `resto` es `ID/nota`, con la nota codificada como en una dirección web.
    pub fn marcar(&self, resto: &str) {
        let (id, nota) = resto.split_once('/').unwrap_or((resto, ""));
        if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) {
            let nota = texto_json(&decodificar(nota));
            self.agregar("marcas.jsonl", &format!("{{\"id\":{id},\"nota\":{nota}}}"));
        }
    }

    /// El historial completo como un solo JSON.
    pub fn todo(&self) -> String {
        let lista = |archivo: &str| {
            let t = fs::read_to_string(self.carpeta.join(archivo)).unwrap_or_default();
            // Una línea cortada a medias (cierre brusco) se descarta.
            let lineas: Vec<&str> = t.lines().filter(|l| l.ends_with('}')).collect();
            lineas.join(",")
        };
        format!(
            "{{\"manos\":[{}],\"marcas\":[{}]}}",
            lista("manos.jsonl"),
            lista("marcas.jsonl")
        )
    }

    pub fn guardar_tanteador(&self, (m, mano): ([u8; 2], usize)) {
        let _ = fs::write(
            self.carpeta.join("tanteador.txt"),
            format!("{} {} {mano}\n", m[0], m[1]),
        );
    }

    pub fn tanteador(&self) -> Option<([u8; 2], usize)> {
        let t = fs::read_to_string(self.carpeta.join("tanteador.txt")).ok()?;
        let n: Vec<u8> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        match n[..] {
            [yo, ia, mano] if yo < 30 && ia < 30 && mano < 2 => Some(([yo, ia], mano as usize)),
            _ => None,
        }
    }
}
