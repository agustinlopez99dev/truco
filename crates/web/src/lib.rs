//! El juego dentro del navegador: las mismas reglas, partida e IA que el
//! servidor local. La página le habla por texto a través de la memoria.
#![cfg(target_arch = "wasm32")]
#![allow(static_mut_refs)]

#[path = "../../juego/src/partida.rs"]
mod partida;

use arena::solucion::Solucion;
use partida::Partida;
use std::time::Duration;

struct App {
    ia: Solucion,
    partida: Partida,
    salida: String,
}

// Todo corre en un solo hilo (un worker).
static mut APP: Option<App> = None;

fn app() -> &'static mut App {
    unsafe { APP.as_mut().expect("falta truco_abrir") }
}

/// Números al azar para barajar y para sortear la jugada de la IA.
#[no_mangle]
unsafe extern "Rust" fn __getrandom_v03_custom(
    destino: *mut u8,
    largo: usize,
) -> Result<(), getrandom::Error> {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn aleatorio(destino: *mut u8, largo: usize);
    }
    aleatorio(destino, largo);
    Ok(())
}

#[no_mangle]
pub extern "C" fn truco_reservar(largo: usize) -> *mut u8 {
    Box::leak(vec![0u8; largo].into_boxed_slice()).as_mut_ptr()
}

fn tomar(en: *mut u8, largo: usize) -> Vec<u8> {
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(en, largo)) }.into_vec()
}

/// Empieza, retomando el tanteador guardado (0 a 0 si no hay ninguno).
#[no_mangle]
pub extern "C" fn truco_abrir(en: *mut u8, largo: usize, yo: u8, ia: u8, mano: usize) {
    let equity = tomar(en, largo);
    let partida = if yo < 30 && ia < 30 && mano < 2 {
        Partida::retomar([yo, ia], mano)
    } else {
        Partida::nueva()
    };
    unsafe {
        APP = Some(App {
            ia: Solucion {
                cerebro: cerebro::Cerebro::en_memoria(&equity),
                esfuerzo: 1.0,
                limite: Some(Duration::from_secs(6)),
                cuentas: Default::default(),
            },
            partida,
            salida: String::new(),
        });
    }
}

/// Carga la estrategia de un tanteador. Devuelve 1 si el archivo está bien.
#[no_mangle]
pub extern "C" fn truco_cargar(en: *mut u8, largo: usize, mano: u8, pie: u8) -> u32 {
    let bytes = tomar(en, largo);
    u32::from(app().ia.cerebro.cargar([mano, pie], &bytes).is_ok())
}

/// Las mismas rutas que atiende el servidor local.
#[no_mangle]
pub extern "C" fn truco_pedir(en: *mut u8, largo: usize) {
    let ruta = String::from_utf8(tomar(en, largo)).unwrap_or_default();
    let a = app();
    match ruta.as_str() {
        "/ia" => {
            let ia = &a.ia;
            a.partida.jugar_ia(|v, rng| ia.decidir(v, rng));
        }
        "/siguiente" => a.partida.siguiente_mano(),
        "/nueva" => a.partida = Partida::nueva(),
        r => {
            if let Some(jugada) = r.strip_prefix("/jugar/") {
                a.partida.jugar(jugada);
            }
        }
    }
    let historial = a.partida.tomar_historial().unwrap_or_else(|| "null".into());
    let ([yo, ia], mano) = a.partida.para_retomar();
    a.salida = format!(
        "{{\"estado\":{},\"historial\":{historial},\"tanteador\":[{yo},{ia},{mano}]}}",
        a.partida.json()
    );
}

#[no_mangle]
pub extern "C" fn truco_resultado() -> *const u8 {
    app().salida.as_ptr()
}

#[no_mangle]
pub extern "C" fn truco_resultado_largo() -> usize {
    app().salida.len()
}
