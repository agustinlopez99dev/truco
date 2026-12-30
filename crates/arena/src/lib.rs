//! Comparador de bots con repartos repetidos y lugares cambiados.

pub mod bots;
pub mod solucion;

use bots::Bot;
use motor::{repartir, Estado, PUNTOS_PARTIDO};
use rand::{rngs::SmallRng, SeedableRng};
use rayon::prelude::*;

/// Promedio y margen de error del 95%.
#[derive(Clone, Copy, Debug)]
pub struct Medida {
    pub media: f64,
    pub margen: f64,
}

fn medir(muestras: &[f64]) -> Medida {
    let n = muestras.len() as f64;
    let media = muestras.iter().sum::<f64>() / n;
    let varianza = muestras.iter().map(|x| (x - media).powi(2)).sum::<f64>() / (n - 1.0);
    Medida {
        media,
        margen: 1.96 * (varianza / n).sqrt(),
    }
}

/// Juega una mano; `asientos[j]` es el bot que ocupa el lugar `j`.
fn jugar_mano(
    asientos: [&dyn Bot; 2],
    cartas_rng: &mut SmallRng,
    mano: usize,
    marcador: [u8; 2],
    semilla_bots: u64,
) -> Estado {
    let mut e = Estado::nuevo(repartir(cartas_rng), mano, marcador);
    let mut rngs = [
        SmallRng::seed_from_u64(semilla_bots),
        SmallRng::seed_from_u64(semilla_bots ^ 0x9E37_79B9_7F4A_7C15),
    ];
    while let Some(j) = e.turno() {
        let accion = asientos[j].elegir(&e.vista(j), &mut rngs[j]);
        e.aplicar(accion);
    }
    e
}

fn asientos<'a>(a: &'a dyn Bot, b: &'a dyn Bot, lugar_de_a: usize) -> [&'a dyn Bot; 2] {
    if lugar_de_a == 0 {
        [a, b]
    } else {
        [b, a]
    }
}

/// Puntos netos por mano de `a` contra `b`, con el tanteador fijo en 15 a 15.
pub fn puntos_por_mano(a: &dyn Bot, b: &dyn Bot, repartos: u64, semilla: u64) -> Medida {
    let muestras: Vec<f64> = (0..repartos)
        .into_par_iter()
        .map(|i| {
            let mut neto = 0.0;
            for lugar in 0..2 {
                let mut cartas = SmallRng::seed_from_u64(semilla.wrapping_add(i));
                let e = jugar_mano(
                    asientos(a, b, lugar),
                    &mut cartas,
                    (i % 2) as usize,
                    [15, 15],
                    i * 2 + lugar as u64,
                );
                let (v, t) = (e.puntos_envido(), e.puntos_truco());
                let de = |j: usize| f64::from(v[j] + t[j]);
                neto += de(lugar) - de(1 - lugar);
            }
            neto / 2.0
        })
        .collect();
    medir(&muestras)
}

/// Fracción de partidos a 30 que gana `a` contra `b`.
pub fn partidos(a: &dyn Bot, b: &dyn Bot, pares: u64, semilla: u64) -> Medida {
    let muestras: Vec<f64> = (0..pares)
        .into_par_iter()
        .map(|i| {
            let mut ganados = 0.0;
            for lugar in 0..2 {
                // La misma secuencia de repartos para los dos lugares.
                let mut cartas = SmallRng::seed_from_u64(semilla.wrapping_add(i));
                if jugar_partido(asientos(a, b, lugar), &mut cartas, i) == lugar {
                    ganados += 0.5;
                }
            }
            ganados
        })
        .collect();
    medir(&muestras)
}

fn jugar_partido(asientos: [&dyn Bot; 2], cartas: &mut SmallRng, partido: u64) -> usize {
    let mut marcador = [0u8; 2];
    for n in 0.. {
        let e = jugar_mano(
            asientos,
            cartas,
            (n % 2) as usize,
            marcador,
            (partido << 16) + n,
        );
        // El envido se anota antes que el truco.
        for puntos in [e.puntos_envido(), e.puntos_truco()] {
            for j in 0..2 {
                marcador[j] += puntos[j];
                if marcador[j] >= PUNTOS_PARTIDO {
                    return j;
                }
            }
        }
    }
    unreachable!()
}
