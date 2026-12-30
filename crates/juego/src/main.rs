//! Servidor local para jugar contra la IA: `cargo run --release -p juego`.
//! Solo escucha en esta computadora (127.0.0.1).

mod partida;
mod registro;

use arena::solucion::Solucion;
use partida::Partida;
use registro::Registro;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::time::Duration;

const PAGINA: &str = include_str!("pagina.html");
const HISTORIAL: &str = include_str!("historial.html");
const SONIDO: &str = include_str!("sonido.js");
/// Baraja de Basquetteur, CC BY-SA 3.0: ver `cartas/LICENCIA.md`.
const BARAJA: &[u8] = include_bytes!("../cartas/baraja.png");
const PUERTO: u16 = 8787;
/// Estrategia precalculada, dentro del proyecto.
const DATOS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/tabla");

struct Pedido {
    metodo: String,
    ruta: String,
    conexion: TcpStream,
}

/// Lee el pedido; descarta lo que no venga de la propia página.
fn leer(conexion: TcpStream) -> Option<Pedido> {
    conexion.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut lector = BufReader::new(conexion.try_clone().ok()?).take(8 * 1024);
    let mut primera = String::new();
    lector.read_line(&mut primera).ok()?;
    let mut partes = primera.split_whitespace();
    let (metodo, ruta) = (partes.next()?.to_string(), partes.next()?.to_string());

    let (mut local, mut propio) = (false, false);
    loop {
        let mut linea = String::new();
        if lector.read_line(&mut linea).ok()? == 0 || linea.trim().is_empty() {
            break;
        }
        let linea = linea.to_ascii_lowercase();
        if let Some(host) = linea.strip_prefix("host:") {
            let host = host.trim();
            local = host == format!("127.0.0.1:{PUERTO}") || host == format!("localhost:{PUERTO}");
        }
        propio |= linea.starts_with("x-truco:");
    }
    if !local || (metodo == "POST" && !propio) {
        return None;
    }
    Some(Pedido {
        metodo,
        ruta,
        conexion,
    })
}

fn responder(conexion: &mut TcpStream, estado: &str, tipo: &str, cuerpo: &[u8]) {
    // Solo la imagen se puede guardar; lo demás cambia con cada jugada.
    let cache = if tipo == "image/png" {
        "max-age=3600"
    } else {
        "no-store"
    };
    let cabecera = format!(
        "HTTP/1.1 {estado}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\n\
         Cache-Control: {cache}\r\nConnection: close\r\n\r\n",
        cuerpo.len()
    );
    let _ = conexion
        .write_all(cabecera.as_bytes())
        .and_then(|_| conexion.write_all(cuerpo));
}

fn main() {
    let carpeta = std::env::args().nth(1).unwrap_or_else(|| DATOS.into());
    let ia = Solucion {
        cerebro: cerebro::Cerebro::abrir(&carpeta).unwrap_or_else(|e| {
            eprintln!("No pude abrir la estrategia: {e}\nLos archivos van en {carpeta}");
            std::process::exit(1);
        }),
        esfuerzo: 1.0,
        limite: Some(Duration::from_secs(6)),
        cuentas: Default::default(),
    };
    let escucha = TcpListener::bind(("127.0.0.1", PUERTO)).unwrap_or_else(|e| {
        eprintln!("No pude usar el puerto {PUERTO}: {e}");
        std::process::exit(1);
    });
    println!("Listo: abrí http://127.0.0.1:{PUERTO}");

    // Cada conexión se lee aparte; la partida la maneja un solo hilo.
    let (enviar, recibir) = mpsc::channel();
    std::thread::spawn(move || {
        for conexion in escucha.incoming().flatten() {
            let enviar = enviar.clone();
            std::thread::spawn(move || {
                if let Some(pedido) = leer(conexion) {
                    let _ = enviar.send(pedido);
                }
            });
        }
    });

    let registro = Registro::abrir();
    let mut partida = match registro.tanteador() {
        Some((marcador, mano)) => Partida::retomar(marcador, mano),
        None => Partida::nueva(),
    };
    for mut p in recibir {
        match (p.metodo.as_str(), p.ruta.as_str()) {
            ("GET", "/") => {
                responder(
                    &mut p.conexion,
                    "200 OK",
                    "text/html; charset=utf-8",
                    PAGINA.as_bytes(),
                );
                continue;
            }
            // Sonido temporal para las pruebas.
            ("GET", "/sonido.js") => {
                responder(
                    &mut p.conexion,
                    "200 OK",
                    "text/javascript; charset=utf-8",
                    SONIDO.as_bytes(),
                );
                continue;
            }
            ("GET", "/baraja.png") => {
                responder(&mut p.conexion, "200 OK", "image/png", BARAJA);
                continue;
            }
            ("GET", "/historial" | "/historial.html") => {
                responder(
                    &mut p.conexion,
                    "200 OK",
                    "text/html; charset=utf-8",
                    HISTORIAL.as_bytes(),
                );
                continue;
            }
            ("GET", "/historial.json") => {
                responder(
                    &mut p.conexion,
                    "200 OK",
                    "application/json; charset=utf-8",
                    registro.todo().as_bytes(),
                );
                continue;
            }
            ("GET", "/estado") => {}
            ("POST", ruta) if ruta.starts_with("/marcar/") => registro.marcar(&ruta[8..]),
            ("POST", "/ia") => partida.jugar_ia(|v, rng| ia.decidir(v, rng)),
            ("POST", "/siguiente") => partida.siguiente_mano(),
            ("POST", "/nueva") => partida = Partida::nueva(),
            ("POST", ruta) if ruta.starts_with("/jugar/") => partida.jugar(&ruta[7..]),
            _ => {
                responder(
                    &mut p.conexion,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"no existe",
                );
                continue;
            }
        }
        if let Some(linea) = partida.tomar_historial() {
            registro.guardar_mano(&linea);
        }
        registro.guardar_tanteador(partida.para_retomar());
        responder(
            &mut p.conexion,
            "200 OK",
            "application/json; charset=utf-8",
            partida.json().as_bytes(),
        );
    }
}
