//! `frecuencias CARPETA_DE_DATOS`: cada cuánto canta la IA, según tantos y tanteador.

use cerebro::Cerebro;
use motor::{repartir, Accion, Estado};
use rand::{rngs::SmallRng, Rng, SeedableRng};
use rayon::prelude::*;

const REPARTOS: u64 = 4000;
const BANDAS: [(&str, u8, u8); 4] = [
    ("0-7", 0, 7),
    ("20-26", 20, 26),
    ("27-29", 27, 29),
    ("30-33", 30, 33),
];

#[derive(Clone, Copy)]
enum Momento {
    Abre,
    PieAbre,
    AnteEnvido,
    AnteFalta,
}

/// Por reparto: tantos de quien decide y la probabilidad de cada acción.
/// `marcador` es `[de quien decide, del rival]`.
fn muestrear(c: &Cerebro, marcador: [u8; 2], momento: Momento) -> Vec<(u8, Vec<(Accion, f32)>)> {
    (0..REPARTOS)
        .into_par_iter()
        .filter_map(|i| {
            let mut rng = SmallRng::seed_from_u64(i);
            // Decide el asiento 0 (mano) al abrir como mano; si no, el 1.
            let asientos = match momento {
                Momento::Abre => marcador,
                _ => [marcador[1], marcador[0]],
            };
            let mut e = Estado::nuevo(repartir(&mut rng), 0, asientos);
            match momento {
                Momento::Abre => {}
                Momento::PieAbre => e.aplicar(Accion::carta(rng.random_range(0..3))),
                Momento::AnteEnvido => e.aplicar(Accion::Envido),
                Momento::AnteFalta => e.aplicar(Accion::FaltaEnvido),
            }
            let j = e.turno()?;
            let v = e.vista(j);
            let opciones = c.consultar(&v, 1.0, None).expect("consulta")?;
            Some((v.mis_tantos(), opciones.opciones))
        })
        .collect()
}

fn imprimir(titulo: &str, datos: &[(u8, Vec<(Accion, f32)>)], acciones: &[(&str, Accion)]) {
    println!("\n  {titulo}");
    print!("    {:<8}", "tantos");
    for (nombre, _) in acciones {
        print!("{nombre:>14}");
    }
    println!();
    for (banda, desde, hasta) in BANDAS.iter().copied().chain([("todos", 0, 33)]) {
        let grupo: Vec<_> = datos
            .iter()
            .filter(|(t, _)| (desde..=hasta).contains(t))
            .collect();
        print!("    {banda:<8}");
        for &(_, accion) in acciones {
            let suma: f32 = grupo
                .iter()
                .flat_map(|(_, o)| o.iter().filter(|x| x.0 == accion).map(|x| x.1))
                .sum();
            print!("{:>13.1}%", 100.0 * suma / grupo.len().max(1) as f32);
        }
        println!();
    }
}

fn main() {
    let carpeta = std::env::args()
        .nth(1)
        .expect("falta la carpeta de datos");
    let c = Cerebro::abrir(carpeta).expect("no pude abrir los datos");
    let apertura = [
        ("envido", Accion::Envido),
        ("real", Accion::RealEnvido),
        ("falta", Accion::FaltaEnvido),
    ];
    for marcador in [0, 10, 20, 27] {
        println!("\n=== Tanteador {marcador} a {marcador} ===");
        let marcador = [marcador; 2];
        imprimir(
            "Abre como mano",
            &muestrear(&c, marcador, Momento::Abre),
            &apertura,
        );
        imprimir(
            "Abre como pie (el mano jugó sin cantar)",
            &muestrear(&c, marcador, Momento::PieAbre),
            &apertura,
        );
        imprimir(
            "Le cantan envido",
            &muestrear(&c, marcador, Momento::AnteEnvido),
            &[("quiero", Accion::Quiero), ("sube a falta", Accion::FaltaEnvido)],
        );
        imprimir(
            "Le cantan falta envido",
            &muestrear(&c, marcador, Momento::AnteFalta),
            &[("quiero", Accion::Quiero)],
        );
    }

    println!("\n=== Falta envido con tanteador desparejo (promedio de todas las manos) ===");
    println!("    IA - vos   la falta vale   abre como mano   abre como pie   sube ante envido");
    for (ia, rival) in [(0, 0), (5, 20), (20, 5), (10, 25), (25, 10)] {
        let falta = |momento| {
            let datos = muestrear(&c, [ia, rival], momento);
            let suma: f32 = datos
                .iter()
                .flat_map(|(_, o)| o.iter().filter(|x| x.0 == Accion::FaltaEnvido).map(|x| x.1))
                .sum();
            100.0 * suma / datos.len().max(1) as f32
        };
        println!(
            "    {ia:>2} - {rival:<2}   {:>13}   {:>13.1}%   {:>12.1}%   {:>15.1}%",
            30 - ia.max(rival),
            falta(Momento::Abre),
            falta(Momento::PieAbre),
            falta(Momento::AnteEnvido)
        );
    }
}
