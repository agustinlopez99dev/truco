use rand::Rng;
use std::fmt;

const NUMEROS: [u8; 10] = [1, 2, 3, 4, 5, 6, 7, 10, 11, 12];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Palo {
    Espada,
    Basto,
    Copa,
    Oro,
}

/// Carta de la baraja de 40: índice = palo * 10 + posición del número.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Carta(u8);

impl Carta {
    pub fn nueva(numero: u8, palo: Palo) -> Carta {
        let pos = NUMEROS
            .iter()
            .position(|&n| n == numero)
            .expect("número inexistente en la baraja");
        Carta(palo as u8 * 10 + pos as u8)
    }

    pub fn numero(self) -> u8 {
        NUMEROS[(self.0 % 10) as usize]
    }

    pub fn palo(self) -> Palo {
        [Palo::Espada, Palo::Basto, Palo::Copa, Palo::Oro][(self.0 / 10) as usize]
    }

    /// Jerarquía del truco: 14 (ancho de espada) a 1 (los cuatros).
    pub fn fuerza(self) -> u8 {
        match (self.numero(), self.palo()) {
            (1, Palo::Espada) => 14,
            (1, Palo::Basto) => 13,
            (7, Palo::Espada) => 12,
            (7, Palo::Oro) => 11,
            (3, _) => 10,
            (2, _) => 9,
            (1, _) => 8,
            (12, _) => 7,
            (11, _) => 6,
            (10, _) => 5,
            (7, _) => 4,
            (6, _) => 3,
            (5, _) => 2,
            _ => 1,
        }
    }

    fn valor_envido(self) -> u8 {
        if self.numero() < 10 {
            self.numero()
        } else {
            0
        }
    }
}

impl fmt::Display for Carta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let palo = match self.palo() {
            Palo::Espada => "espada",
            Palo::Basto => "basto",
            Palo::Copa => "copa",
            Palo::Oro => "oro",
        };
        write!(f, "{} de {}", self.numero(), palo)
    }
}

/// Tantos del envido de una mano de 3 cartas.
pub fn tantos(cartas: &[Carta; 3]) -> u8 {
    let mut mejor = cartas.iter().map(|c| c.valor_envido()).max().unwrap_or(0);
    for (i, j) in [(0, 1), (0, 2), (1, 2)] {
        if cartas[i].palo() == cartas[j].palo() {
            mejor = mejor.max(20 + cartas[i].valor_envido() + cartas[j].valor_envido());
        }
    }
    mejor
}

/// Reparte 3 cartas distintas a cada jugador.
pub fn repartir<R: Rng + ?Sized>(rng: &mut R) -> [[Carta; 3]; 2] {
    let mut mazo: [u8; 40] = std::array::from_fn(|i| i as u8);
    for i in 0..6 {
        let j = rng.random_range(i..40);
        mazo.swap(i, j);
    }
    std::array::from_fn(|jugador| std::array::from_fn(|k| Carta(mazo[jugador * 3 + k])))
}
