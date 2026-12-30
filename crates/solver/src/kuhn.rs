//! Kuhn poker: 3 cartas, una para cada jugador, pasar o apostar 1.
//! Tiene solución conocida: el primer jugador pierde 1/18 por mano.

use crate::{Entrenador, Juego};
use rand::{rngs::SmallRng, Rng};

const PASAR: u8 = 0;
const APOSTAR: u8 = 1;

#[derive(Clone)]
pub struct Kuhn {
    cartas: [u8; 2],
    historia: Vec<u8>,
}

impl Kuhn {
    fn con(cartas: [u8; 2]) -> Kuhn {
        Kuhn {
            cartas,
            historia: Vec::new(),
        }
    }
}

impl Juego for Kuhn {
    fn repartir(rng: &mut SmallRng) -> Self {
        let a = rng.random_range(0..3u8);
        let b = (a + rng.random_range(1..3u8)) % 3;
        Kuhn::con([a, b])
    }

    fn turno(&self) -> Option<usize> {
        match self.historia.as_slice() {
            [] | [PASAR, APOSTAR] => Some(0),
            [_] => Some(1),
            _ => None,
        }
    }

    fn cantidad_acciones(&self) -> usize {
        2
    }

    fn aplicar(&mut self, i: usize) {
        self.historia.push(i as u8);
    }

    fn utilidad(&self, jugador: usize) -> f32 {
        let gana_0 = if self.cartas[0] > self.cartas[1] {
            1.0
        } else {
            -1.0
        };
        let para_0 = match self.historia.as_slice() {
            [PASAR, PASAR] => gana_0,
            [PASAR, APOSTAR, PASAR] => -1.0,
            [APOSTAR, PASAR] => 1.0,
            [PASAR, APOSTAR, APOSTAR] | [APOSTAR, APOSTAR] => 2.0 * gana_0,
            _ => unreachable!("la mano no terminó"),
        };
        if jugador == 0 {
            para_0
        } else {
            -para_0
        }
    }

    fn clave(&self, jugador: usize) -> u64 {
        // El 1 inicial distingue historias de distinto largo.
        let historia = self.historia.iter().fold(1u64, |k, &a| k * 2 + u64::from(a));
        historia * 3 + u64::from(self.cartas[jugador])
    }
}

/// Probabilidad de cada acción según quién juega y la situación.
type Politica<'a> = dyn Fn(usize, &Kuhn) -> [f32; 2] + 'a;

fn valor(e: Kuhn, para: usize, politica: &Politica) -> f32 {
    let Some(j) = e.turno() else {
        return e.utilidad(para);
    };
    let p = politica(j, &e);
    (0..2)
        .map(|a| {
            let mut hijo = e.clone();
            hijo.aplicar(a);
            p[a] * valor(hijo, para, politica)
        })
        .sum()
}

fn promedio(para: usize, politica: &Politica) -> f32 {
    let mut total = 0.0;
    for a in 0..3 {
        for b in (0..3).filter(|&b| b != a) {
            total += valor(Kuhn::con([a, b]), para, politica);
        }
    }
    total / 6.0
}

fn de_la_tabla(t: &Entrenador, j: usize, e: &Kuhn) -> [f32; 2] {
    let s = t.consultar(e.clave(j), 2);
    [s[0], s[1]]
}

/// Valor del juego para el jugador 0 cuando los dos siguen la tabla.
pub fn valor_de_la_tabla(t: &Entrenador) -> f32 {
    promedio(0, &|j, e| de_la_tabla(t, j, e))
}

/// Cuánto gana en promedio un rival perfecto contra la tabla (0 = equilibrio).
pub fn explotabilidad(t: &Entrenador) -> f32 {
    let mejor_respuesta = |yo: usize| {
        // Las 64 estrategias fijas posibles: 6 situaciones con 2 opciones.
        (0..64u32)
            .map(|plan| {
                promedio(yo, &|j, e| {
                    if j != yo {
                        return de_la_tabla(t, j, e);
                    }
                    let situacion = u32::from(e.cartas[j]) * 2 + u32::from(e.historia.len() > 1 || (j == 1 && e.historia[0] == APOSTAR));
                    if plan >> situacion & 1 == 0 {
                        [1.0, 0.0]
                    } else {
                        [0.0, 1.0]
                    }
                })
            })
            .fold(f32::MIN, f32::max)
    };
    (mejor_respuesta(0) + mejor_respuesta(1)) / 2.0
}
