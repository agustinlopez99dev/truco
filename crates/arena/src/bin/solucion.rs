//! `solucion CARPETA_DE_DATOS [pares] [esfuerzo] [límite]`: partidos contra los bots.

use arena::bots::{Azar, Bot, Cantor, Pagador, Reglas};
use arena::partidos;
use arena::solucion::Solucion;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let carpeta = args.first().expect("falta la carpeta de datos");
    let pares: u64 = args.get(1).map_or(2, |x| x.parse().expect("pares"));
    let esfuerzo: f32 = args.get(2).map_or(1.0, |x| x.parse().expect("esfuerzo"));
    let limite = args
        .get(3)
        .map(|x| Duration::from_secs_f64(x.parse().expect("límite en segundos")));
    let bot = Solucion {
        cerebro: cerebro::Cerebro::abrir(carpeta).expect("no pude abrir los datos"),
        esfuerzo,
        limite,
        cuentas: Default::default(),
    };
    println!(
        "{pares} pares de partidos por rival, esfuerzo {esfuerzo}, límite {limite:?} (margen del 95%)"
    );
    let rivales: [&dyn Bot; 4] = [&Azar, &Pagador, &Cantor, &Reglas];
    for rival in rivales {
        let inicio = Instant::now();
        let g = partidos(&bot, rival, pares, 11);
        println!(
            "vs {:<12} {:>5.1}% ± {:.1}   ({} partidos en {:.0?})",
            rival.nombre(),
            g.media * 100.0,
            g.margen * 100.0,
            pares * 2,
            inicio.elapsed()
        );
    }
    let c = &bot.cuentas;
    let n = c.decisiones.load(Relaxed);
    println!(
        "{n} decisiones, {:.0} ms en promedio, peor {:.1} s, sin respuesta {}, errores {}",
        c.microsegundos.load(Relaxed) as f64 / n.max(1) as f64 / 1e3,
        c.peor_microsegundos.load(Relaxed) as f64 / 1e6,
        c.sin_respuesta.load(Relaxed),
        c.errores.load(Relaxed)
    );
}
