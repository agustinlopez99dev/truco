//! Rivales de referencia. Solo ven lo que vería una persona (`Vista`).

use motor::{Accion, Baza, Carta, Vista};
use rand::{rngs::SmallRng, Rng};

pub trait Bot: Sync {
    fn nombre(&self) -> &'static str;
    fn elegir(&self, v: &Vista, rng: &mut SmallRng) -> Accion;
}

/// Elige cualquier acción legal.
pub struct Azar;

impl Bot for Azar {
    fn nombre(&self) -> &'static str {
        "azar"
    }
    fn elegir(&self, v: &Vista, rng: &mut SmallRng) -> Accion {
        let a = v.acciones();
        a.iter().nth(rng.random_range(0..a.cantidad())).unwrap()
    }
}

/// Quiere todo, nunca canta. Sirve para detectar un rival que miente de más.
pub struct Pagador;

impl Bot for Pagador {
    fn nombre(&self) -> &'static str {
        "paga todo"
    }
    fn elegir(&self, v: &Vista, _: &mut SmallRng) -> Accion {
        if v.acciones().contiene(Accion::Quiero) {
            Accion::Quiero
        } else {
            jugar_carta(v)
        }
    }
}

/// Canta todo lo que puede. Sirve para detectar un rival que se achica.
pub struct Cantor;

impl Bot for Cantor {
    fn nombre(&self) -> &'static str {
        "canta todo"
    }
    fn elegir(&self, v: &Vista, _: &mut SmallRng) -> Accion {
        use Accion::*;
        let a = v.acciones();
        for canto in [Envido, RealEnvido, Truco, Retruco, ValeCuatro, Quiero] {
            if a.contiene(canto) {
                return canto;
            }
        }
        jugar_carta(v)
    }
}

/// Heurística parecida a la de un jugador principiante prolijo.
pub struct Reglas;

impl Bot for Reglas {
    fn nombre(&self) -> &'static str {
        "reglas"
    }

    fn elegir(&self, v: &Vista, rng: &mut SmallRng) -> Accion {
        use Accion::*;
        let a = v.acciones();
        let tantos = v.mis_tantos();

        if v.envido_pendiente() {
            if a.contiene(FaltaEnvido) && tantos >= 32 {
                return FaltaEnvido;
            }
            if a.contiene(RealEnvido) && tantos >= 31 {
                return RealEnvido;
            }
            let minimo = match v.envido_ultimo() {
                Some(FaltaEnvido) => 31,
                Some(RealEnvido) => 29,
                _ => 27,
            };
            return if tantos >= minimo { Quiero } else { NoQuiero };
        }

        // Como pie, con el mano sin haber cantado, alcanza con menos.
        let minimo_para_cantar = if v.soy_mano() { 27 } else { 25 };
        if a.contiene(Envido) && tantos >= minimo_para_cantar {
            return if tantos >= 31 { RealEnvido } else { Envido };
        }

        let poder = poder(v);
        let subida = [Truco, Retruco, ValeCuatro]
            .into_iter()
            .find(|&s| a.contiene(s));

        if v.truco_pendiente() {
            if let Some(s) = subida {
                if poder >= 0.95 {
                    return s;
                }
            }
            let minimo = 0.55 + 0.08 * f32::from(v.truco_nivel() - 1);
            return if poder >= minimo { Quiero } else { NoQuiero };
        }

        if let Some(s) = subida {
            let mentira = rng.random::<f32>() < 0.04;
            if poder >= 0.80 || mentira {
                return s;
            }
        }
        jugar_carta(v)
    }
}

/// Estimación gruesa, de 0 a 1, de qué tan bien viene la mano para el truco.
fn poder(v: &Vista) -> f32 {
    let yo = v.jugador() as u8;
    let mut ganadas = 0;
    let mut perdidas = 0;
    let mut pardas = 0;
    for i in 0..v.baza() {
        match v.resultado_baza(i) {
            Some(Baza::Gana(g)) if g == yo => ganadas += 1,
            Some(Baza::Gana(_)) => perdidas += 1,
            Some(Baza::Parda) => pardas += 1,
            None => {}
        }
    }
    let mut fuerzas: Vec<f32> = v
        .en_mano()
        .map(|(_, c)| f32::from(c.fuerza()) / 14.0)
        .collect();
    fuerzas.sort_by(|a, b| b.total_cmp(a));
    let mejor = fuerzas.first().copied().unwrap_or(0.0);
    let segunda = fuerzas.get(1).copied().unwrap_or(0.0);

    if ganadas > perdidas {
        (mejor + 0.3).min(1.0)
    } else if perdidas > ganadas {
        // Hay que ganar las dos que faltan.
        segunda * 0.9
    } else if pardas > 0 || ganadas > 0 {
        mejor
    } else {
        (mejor + segunda) / 2.0
    }
}

/// Carta a jugar: la más barata que gana; si sale primero, según la baza.
fn jugar_carta(v: &Vista) -> Accion {
    let mut cartas: Vec<(usize, Carta)> = v.en_mano().collect();
    cartas.sort_by_key(|(_, c)| c.fuerza());
    let (baja, alta) = (cartas[0], cartas[cartas.len() - 1]);

    let elegida = match v.carta_rival_en_mesa() {
        Some(rival) => cartas
            .iter()
            .find(|(_, c)| c.fuerza() > rival.fuerza())
            .copied()
            .unwrap_or(baja),
        None => match (v.baza(), v.resultado_baza(0)) {
            // Primera: la del medio.
            (0, _) => cartas[cartas.len() / 2],
            // Habiendo ganado la primera, se guarda la mejor.
            (1, Some(Baza::Gana(g))) if g as usize == v.jugador() => baja,
            _ => alta,
        },
    };
    Accion::carta(elegida.0)
}
