use arena::bots::{Azar, Bot, Cantor, Pagador, Reglas};
use arena::{partidos, puntos_por_mano};

fn main() {
    let repartos = 100_000;
    let pares = 5_000;
    let cruces: [(&dyn Bot, &dyn Bot); 5] = [
        (&Azar, &Azar),
        (&Reglas, &Azar),
        (&Reglas, &Pagador),
        (&Reglas, &Cantor),
        (&Reglas, &Reglas),
    ];
    println!("{repartos} repartos y {pares} pares de partidos por cruce (margen del 95%)\n");
    println!("{:<24} {:>22} {:>20}", "cruce", "puntos por mano", "partidos ganados");
    for (a, b) in cruces {
        let p = puntos_por_mano(a, b, repartos, 7);
        let g = partidos(a, b, pares, 11);
        println!(
            "{:<24} {:>13.3} ± {:.3} {:>12.1}% ± {:.1}",
            format!("{} vs {}", a.nombre(), b.nombre()),
            p.media,
            p.margen,
            g.media * 100.0,
            g.margen * 100.0
        );
    }
}
