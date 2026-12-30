//! Estado de una mano: qué se puede hacer, quién juega y cuántos puntos deja.

use crate::cartas::{tantos, Carta};

pub const PUNTOS_PARTIDO: u8 = 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accion {
    /// Jugar la carta en la posición 0, 1 o 2 del reparto.
    Carta0,
    Carta1,
    Carta2,
    Envido,
    RealEnvido,
    FaltaEnvido,
    Truco,
    Retruco,
    ValeCuatro,
    Quiero,
    NoQuiero,
    Mazo,
}

impl Accion {
    pub const TODAS: [Accion; 12] = [
        Accion::Carta0,
        Accion::Carta1,
        Accion::Carta2,
        Accion::Envido,
        Accion::RealEnvido,
        Accion::FaltaEnvido,
        Accion::Truco,
        Accion::Retruco,
        Accion::ValeCuatro,
        Accion::Quiero,
        Accion::NoQuiero,
        Accion::Mazo,
    ];

    pub fn carta(posicion: usize) -> Accion {
        Accion::TODAS[posicion]
    }
}

/// Conjunto de acciones legales, sin pedir memoria.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Acciones(u16);

impl Acciones {
    fn agregar(&mut self, a: Accion) {
        self.0 |= 1 << a as u16;
    }
    pub fn contiene(self, a: Accion) -> bool {
        self.0 & (1 << a as u16) != 0
    }
    pub fn cantidad(self) -> usize {
        self.0.count_ones() as usize
    }
    pub fn iter(self) -> impl Iterator<Item = Accion> {
        Accion::TODAS.into_iter().filter(move |&a| self.contiene(a))
    }
}

/// Resultado de una baza: `Parda` o el jugador que la ganó.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Baza {
    Gana(u8),
    Parda,
}

/// Algo que pasó en la mano y que los dos jugadores vieron.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Suceso {
    Juega(Carta),
    Canta(Accion),
    /// Tantos dichos tras un envido querido: los del mano y, si gana, los del pie.
    Tantos(u8, Option<u8>),
}

const MAX_SUCESOS: usize = 24;

#[derive(Clone, Copy, Debug)]
pub struct Estado {
    mano: u8,
    marcador: [u8; 2],
    cartas: [[Carta; 3]; 2],
    usadas: [u8; 2],
    mesa: [[Option<Carta>; 2]; 3],
    bazas: [Option<Baza>; 3],
    baza: u8,
    turno_carta: u8,

    truco_nivel: u8,
    truco_pendiente: bool,
    truco_cantor: u8,
    quiero_de: Option<u8>,

    envido_ultimo: Option<Accion>,
    envido_cerrado: bool,
    envido_querido: u8,
    envido_no_querido: u8,
    envido_turno: u8,
    tantos_publicos: [Option<u8>; 2],

    puntos_envido: [u8; 2],
    puntos_truco: [u8; 2],
    terminada: bool,
    sucesos: [Suceso; MAX_SUCESOS],
    cantidad_sucesos: u8,
}

impl Estado {
    /// `mano` es el jugador que empieza (0 o 1).
    pub fn nuevo(cartas: [[Carta; 3]; 2], mano: usize, marcador: [u8; 2]) -> Estado {
        assert!(mano < 2);
        assert!(marcador.iter().all(|&p| p < PUNTOS_PARTIDO));
        Estado {
            mano: mano as u8,
            marcador,
            cartas,
            usadas: [0; 2],
            mesa: [[None; 2]; 3],
            bazas: [None; 3],
            baza: 0,
            turno_carta: mano as u8,
            truco_nivel: 1,
            truco_pendiente: false,
            truco_cantor: 0,
            quiero_de: None,
            envido_ultimo: None,
            envido_cerrado: false,
            envido_querido: 0,
            envido_no_querido: 0,
            envido_turno: 0,
            tantos_publicos: [None; 2],
            puntos_envido: [0; 2],
            puntos_truco: [0; 2],
            terminada: false,
            sucesos: [Suceso::Canta(Accion::Mazo); MAX_SUCESOS],
            cantidad_sucesos: 0,
        }
    }

    pub fn terminada(&self) -> bool {
        self.terminada
    }
    pub fn puntos_envido(&self) -> [u8; 2] {
        self.puntos_envido
    }
    pub fn puntos_truco(&self) -> [u8; 2] {
        self.puntos_truco
    }
    pub fn cartas(&self, jugador: usize) -> [Carta; 3] {
        self.cartas[jugador]
    }

    pub fn marcador(&self) -> [u8; 2] {
        self.marcador
    }
    pub fn mano(&self) -> usize {
        self.mano as usize
    }
    /// Todo lo que pasó, en orden.
    pub fn sucesos(&self) -> &[Suceso] {
        &self.sucesos[..self.cantidad_sucesos as usize]
    }

    fn anotar(&mut self, suceso: Suceso) {
        self.sucesos[self.cantidad_sucesos as usize] = suceso;
        self.cantidad_sucesos += 1;
    }

    fn envido_pendiente(&self) -> bool {
        self.envido_ultimo.is_some() && !self.envido_cerrado
    }

    /// Jugador que debe decidir ahora, o `None` si la mano terminó.
    pub fn turno(&self) -> Option<usize> {
        if self.terminada {
            None
        } else if self.envido_pendiente() {
            Some(self.envido_turno as usize)
        } else if self.truco_pendiente {
            Some(1 - self.truco_cantor as usize)
        } else {
            Some(self.turno_carta as usize)
        }
    }

    /// El envido solo se canta en la primera baza, antes de jugar la carta propia
    /// y mientras no se haya querido un truco.
    fn puede_abrir_envido(&self, jugador: usize) -> bool {
        !self.envido_cerrado
            && self.baza == 0
            && self.truco_nivel == 1
            && self.mesa[0][jugador].is_none()
    }

    fn subida_truco(nivel_actual: u8) -> Option<Accion> {
        match nivel_actual {
            1 => Some(Accion::Truco),
            2 => Some(Accion::Retruco),
            3 => Some(Accion::ValeCuatro),
            _ => None,
        }
    }

    pub fn acciones(&self) -> Acciones {
        let mut a = Acciones::default();
        let Some(jugador) = self.turno() else {
            return a;
        };

        if self.envido_pendiente() {
            a.agregar(Accion::Quiero);
            a.agregar(Accion::NoQuiero);
            match self.envido_ultimo {
                Some(Accion::Envido) => {
                    if self.envido_querido == 2 {
                        a.agregar(Accion::Envido);
                    }
                    a.agregar(Accion::RealEnvido);
                    a.agregar(Accion::FaltaEnvido);
                }
                Some(Accion::RealEnvido) => a.agregar(Accion::FaltaEnvido),
                _ => {}
            }
            return a;
        }

        if self.truco_pendiente {
            a.agregar(Accion::Quiero);
            a.agregar(Accion::NoQuiero);
            // El nivel ofrecido es truco_nivel + 1; se puede subir sobre ese.
            if let Some(subida) = Self::subida_truco(self.truco_nivel + 1) {
                a.agregar(subida);
            }
        } else {
            for i in 0..3 {
                if self.usadas[jugador] & (1 << i) == 0 {
                    a.agregar(Accion::carta(i));
                }
            }
            a.agregar(Accion::Mazo);
            let tiene_la_palabra =
                self.truco_nivel == 1 || self.quiero_de == Some(jugador as u8);
            if tiene_la_palabra {
                if let Some(subida) = Self::subida_truco(self.truco_nivel) {
                    a.agregar(subida);
                }
            }
        }

        if self.puede_abrir_envido(jugador) {
            a.agregar(Accion::Envido);
            a.agregar(Accion::RealEnvido);
            a.agregar(Accion::FaltaEnvido);
        }
        a
    }

    pub fn aplicar(&mut self, accion: Accion) {
        assert!(
            self.acciones().contiene(accion),
            "acción ilegal: {accion:?}"
        );
        let jugador = self.turno().expect("la mano ya terminó");
        match accion {
            Accion::Carta0 | Accion::Carta1 | Accion::Carta2 => {
                self.anotar(Suceso::Juega(self.cartas[jugador][accion as usize]))
            }
            Accion::Mazo => {}
            canto => self.anotar(Suceso::Canta(canto)),
        }
        match accion {
            Accion::Carta0 | Accion::Carta1 | Accion::Carta2 => {
                self.jugar_carta(jugador, accion as usize)
            }
            Accion::Envido | Accion::RealEnvido | Accion::FaltaEnvido => {
                self.cantar_envido(jugador, accion)
            }
            Accion::Truco | Accion::Retruco | Accion::ValeCuatro => {
                // Subir como respuesta implica querer el canto anterior.
                if self.truco_pendiente {
                    self.truco_nivel += 1;
                }
                self.truco_pendiente = true;
                self.truco_cantor = jugador as u8;
            }
            Accion::Quiero => {
                if self.envido_pendiente() {
                    self.querer_envido();
                } else {
                    self.truco_nivel += 1;
                    self.truco_pendiente = false;
                    self.quiero_de = Some(jugador as u8);
                }
            }
            Accion::NoQuiero => {
                if self.envido_pendiente() {
                    self.puntos_envido[1 - jugador] = self.envido_no_querido;
                    self.envido_cerrado = true;
                    self.cortar_si_llego_a_30(1 - jugador);
                } else {
                    self.puntos_truco[self.truco_cantor as usize] = self.truco_nivel;
                    self.terminada = true;
                }
            }
            Accion::Mazo => self.irse_al_mazo(),
        }
    }

    /// «Me voy al mazo», dicho por quien tiene que decidir. Vale también con un
    /// canto sin responder: es no querer ese canto y abandonar la mano.
    ///
    /// Con un canto pendiente no figura en `acciones()`, porque los puntos son
    /// los mismos que no querer y después irse: la IA no necesita aprenderlo.
    pub fn irse_al_mazo(&mut self) {
        let rival = 1 - self.turno().expect("la mano ya terminó");
        let sin_cantos = !self.truco_pendiente && self.envido_ultimo.is_none();
        self.anotar(Suceso::Canta(Accion::Mazo));
        if self.envido_pendiente() {
            self.puntos_envido[rival] = self.envido_no_querido;
            self.envido_cerrado = true;
        }
        // Irse sin cantos cuando el rival todavía podía cantar envido cuesta 2:
        // un punto por el truco y otro por el envido que no se llegó a cantar.
        self.puntos_truco[rival] = if sin_cantos && self.puede_abrir_envido(rival) {
            2
        } else {
            self.truco_nivel
        };
        self.terminada = true;
    }

    fn cantar_envido(&mut self, jugador: usize, canto: Accion) {
        self.envido_no_querido = if self.envido_ultimo.is_none() {
            1
        } else {
            self.envido_querido
        };
        self.envido_querido += match canto {
            Accion::Envido => 2,
            Accion::RealEnvido => 3,
            _ => 0, // la falta se calcula al querer
        };
        self.envido_ultimo = Some(canto);
        self.envido_turno = 1 - jugador as u8;
    }

    fn querer_envido(&mut self) {
        let mano = self.mano as usize;
        let pie = 1 - mano;
        let t = [tantos(&self.cartas[0]), tantos(&self.cartas[1])];
        // Empate: gana el mano. El pie solo dice sus tantos si gana.
        let ganador = if t[pie] > t[mano] { pie } else { mano };
        self.tantos_publicos[mano] = Some(t[mano]);
        if ganador == pie {
            self.tantos_publicos[pie] = Some(t[pie]);
        }
        self.puntos_envido[ganador] = if self.envido_ultimo == Some(Accion::FaltaEnvido) {
            PUNTOS_PARTIDO - self.marcador[0].max(self.marcador[1])
        } else {
            self.envido_querido
        };
        self.envido_cerrado = true;
        self.anotar(Suceso::Tantos(t[mano], self.tantos_publicos[pie]));
        self.cortar_si_llego_a_30(ganador);
    }

    /// El partido termina en cuanto alguien llega a 30: si el envido alcanza,
    /// la mano no se sigue jugando y el truco no suma.
    fn cortar_si_llego_a_30(&mut self, ganador: usize) {
        if self.marcador[ganador] + self.puntos_envido[ganador] >= PUNTOS_PARTIDO {
            self.terminada = true;
        }
    }

    fn jugar_carta(&mut self, jugador: usize, posicion: usize) {
        let b = self.baza as usize;
        self.usadas[jugador] |= 1 << posicion;
        self.mesa[b][jugador] = Some(self.cartas[jugador][posicion]);

        let (Some(c0), Some(c1)) = (self.mesa[b][0], self.mesa[b][1]) else {
            self.turno_carta = 1 - jugador as u8;
            return;
        };
        let resultado = match c0.fuerza().cmp(&c1.fuerza()) {
            std::cmp::Ordering::Greater => Baza::Gana(0),
            std::cmp::Ordering::Less => Baza::Gana(1),
            std::cmp::Ordering::Equal => Baza::Parda,
        };
        self.bazas[b] = Some(resultado);

        if let Some(ganador) = self.ganador_de_la_mano() {
            self.puntos_truco[ganador as usize] = self.truco_nivel;
            self.terminada = true;
            return;
        }
        self.baza += 1;
        self.turno_carta = match resultado {
            Baza::Gana(g) => g,
            Baza::Parda => self.mano,
        };
    }

    fn ganador_de_la_mano(&self) -> Option<u8> {
        use Baza::{Gana, Parda};
        match self.bazas {
            [Some(Gana(a)), Some(Gana(b)), None] if a == b => Some(a),
            [Some(Parda), Some(Gana(g)), None] => Some(g),
            [Some(Gana(g)), Some(Parda), None] => Some(g),
            [Some(_), Some(_), Some(Gana(g))] => Some(g),
            // Tercera parda: gana quien ganó la primera.
            [Some(Gana(g)), Some(_), Some(Parda)] => Some(g),
            [Some(Parda), Some(Parda), Some(Parda)] => Some(self.mano),
            _ => None,
        }
    }

    pub fn vista(&self, jugador: usize) -> Vista<'_> {
        Vista {
            estado: self,
            jugador,
        }
    }
}

/// Lo que un jugador puede saber: sus cartas y lo que está a la vista.
#[derive(Clone, Copy)]
pub struct Vista<'a> {
    estado: &'a Estado,
    jugador: usize,
}

impl Vista<'_> {
    pub fn jugador(&self) -> usize {
        self.jugador
    }
    pub fn sucesos(&self) -> &[Suceso] {
        self.estado.sucesos()
    }
    pub fn soy_mano(&self) -> bool {
        self.estado.mano as usize == self.jugador
    }
    pub fn marcador(&self) -> [u8; 2] {
        self.estado.marcador
    }
    pub fn mis_cartas(&self) -> [Carta; 3] {
        self.estado.cartas[self.jugador]
    }
    /// Cartas que todavía tengo en la mano, con su posición.
    pub fn en_mano(&self) -> impl Iterator<Item = (usize, Carta)> + '_ {
        let usadas = self.estado.usadas[self.jugador];
        self.mis_cartas()
            .into_iter()
            .enumerate()
            .filter(move |(i, _)| usadas & (1 << i) == 0)
    }
    pub fn mis_tantos(&self) -> u8 {
        tantos(&self.estado.cartas[self.jugador])
    }
    pub fn acciones(&self) -> Acciones {
        if self.estado.turno() == Some(self.jugador) {
            self.estado.acciones()
        } else {
            Acciones::default()
        }
    }
    pub fn baza(&self) -> usize {
        self.estado.baza as usize
    }
    pub fn resultado_baza(&self, i: usize) -> Option<Baza> {
        self.estado.bazas[i]
    }
    pub fn carta_rival_en_mesa(&self) -> Option<Carta> {
        self.estado.mesa[self.baza()][1 - self.jugador]
    }
    pub fn truco_nivel(&self) -> u8 {
        self.estado.truco_nivel
    }
    pub fn truco_pendiente(&self) -> bool {
        self.estado.truco_pendiente
    }
    pub fn envido_pendiente(&self) -> bool {
        self.estado.envido_pendiente()
    }
    pub fn envido_ultimo(&self) -> Option<Accion> {
        self.estado.envido_ultimo
    }
    pub fn tantos_publicos(&self) -> [Option<u8>; 2] {
        self.estado.tantos_publicos
    }
}
