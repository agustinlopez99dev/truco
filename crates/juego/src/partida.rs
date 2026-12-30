//! Un partido entre la persona (jugador 0) y la IA (jugador 1).

use arena::solucion::Decision;
use motor::{repartir, Accion, Baza, Carta, Estado, Palo, Vista, PUNTOS_PARTIDO};
use rand::{rngs::SmallRng, SeedableRng};

pub const YO: usize = 0;
pub const IA: usize = 1;
const NOMBRES: [&str; 2] = ["Vos", "IA"];

pub struct Partida {
    estado: Estado,
    marcador: [u8; 2],
    mano: usize,
    ganador: Option<usize>,
    mesa: [[Option<Carta>; 2]; 3],
    /// Lo que se dijo y jugó en la mano.
    registro: Vec<Paso>,
    /// Identifica la mano: milisegundos al repartirla.
    id: u128,
    /// Línea del historial de la mano recién terminada, todavía sin guardar.
    terminada_sin_guardar: Option<String>,
    cartas: SmallRng,
    azar_ia: SmallRng,
}

struct Paso {
    /// 0 la persona, 1 la IA, 2 el resumen de puntos.
    de: usize,
    texto: String,
    /// Detalle de la decisión de la IA, en JSON.
    ia: Option<String>,
}

fn ahora() -> u128 {
    cerebro::reloj::ms() as u128
}

fn carta_json(c: Carta) -> String {
    let palo = match c.palo() {
        Palo::Espada => "espada",
        Palo::Basto => "basto",
        Palo::Copa => "copa",
        Palo::Oro => "oro",
    };
    format!("{{\"n\":{},\"p\":\"{palo}\"}}", c.numero())
}

fn opcional(c: Option<Carta>) -> String {
    c.map_or("null".into(), carta_json)
}

fn quien(j: Option<usize>) -> &'static str {
    match j {
        Some(YO) => "\"yo\"",
        Some(_) => "\"ia\"",
        None => "null",
    }
}

pub fn nombre_accion(a: Accion) -> &'static str {
    match a {
        Accion::Carta0 => "carta0",
        Accion::Carta1 => "carta1",
        Accion::Carta2 => "carta2",
        Accion::Envido => "envido",
        Accion::RealEnvido => "real",
        Accion::FaltaEnvido => "falta",
        Accion::Truco => "truco",
        Accion::Retruco => "retruco",
        Accion::ValeCuatro => "vale4",
        Accion::Quiero => "quiero",
        Accion::NoQuiero => "noquiero",
        Accion::Mazo => "mazo",
    }
}

fn frase(a: Accion) -> &'static str {
    match a {
        Accion::Envido => "¡Envido!",
        Accion::RealEnvido => "¡Real envido!",
        Accion::FaltaEnvido => "¡Falta envido!",
        Accion::Truco => "¡Truco!",
        Accion::Retruco => "¡Quiero retruco!",
        Accion::ValeCuatro => "¡Quiero vale cuatro!",
        Accion::Quiero => "Quiero",
        Accion::NoQuiero => "No quiero",
        Accion::Mazo => "Me voy al mazo",
        Accion::Carta0 | Accion::Carta1 | Accion::Carta2 => "",
    }
}

impl Partida {
    pub fn nueva() -> Partida {
        Partida::retomar([0, 0], YO)
    }

    /// Sigue un partido desde un tanteador, repartiendo de nuevo.
    pub fn retomar(marcador: [u8; 2], mano: usize) -> Partida {
        let mut cartas = SmallRng::from_os_rng();
        let estado = Estado::nuevo(repartir(&mut cartas), mano, marcador);
        Partida {
            estado,
            marcador,
            mano,
            ganador: None,
            mesa: [[None; 2]; 3],
            registro: Vec::new(),
            id: ahora(),
            terminada_sin_guardar: None,
            cartas,
            azar_ia: SmallRng::from_os_rng(),
        }
    }

    pub fn siguiente_mano(&mut self) {
        if !self.estado.terminada() || self.ganador.is_some() {
            return;
        }
        self.mano = 1 - self.mano;
        self.estado = Estado::nuevo(repartir(&mut self.cartas), self.mano, self.marcador);
        self.mesa = [[None; 2]; 3];
        self.registro.clear();
        self.id = ahora();
    }

    /// Tanteador y mano con los que seguir si el programa se cierra ahora.
    pub fn para_retomar(&self) -> ([u8; 2], usize) {
        match (self.ganador, self.estado.terminada()) {
            (Some(_), _) => ([0, 0], YO),
            (None, true) => (self.marcador, 1 - self.mano),
            (None, false) => (self.marcador, self.mano),
        }
    }

    pub fn tomar_historial(&mut self) -> Option<String> {
        self.terminada_sin_guardar.take()
    }

    /// Jugada de la persona, por nombre. Se ignora si no es legal.
    pub fn jugar(&mut self, nombre: &str) {
        if self.estado.turno() != Some(YO) {
            return;
        }
        // Al mazo se puede ir también con un canto sin responder.
        if nombre == "mazo" {
            return self.aplicar(Accion::Mazo, None);
        }
        let legales = self.estado.acciones();
        if let Some(a) = legales.iter().find(|&a| nombre_accion(a) == nombre) {
            self.aplicar(a, None);
        }
    }

    pub fn jugar_ia(&mut self, decidir: impl FnOnce(&Vista, &mut SmallRng) -> Decision) {
        if self.estado.turno() != Some(IA) {
            return;
        }
        let d = decidir(&self.estado.vista(IA), &mut self.azar_ia);
        let detalle = self.detalle(&d);
        self.aplicar(d.accion, Some(detalle));
    }

    /// Las opciones que tenía la IA, con nombres que se puedan leer.
    fn detalle(&self, d: &Decision) -> String {
        let opciones: Vec<String> = d
            .opciones
            .iter()
            .map(|&(a, p)| {
                let nombre = match a {
                    Accion::Carta0 | Accion::Carta1 | Accion::Carta2 => {
                        self.estado.cartas(IA)[a as usize].to_string()
                    }
                    _ => frase(a).into(),
                };
                format!("[\"{nombre}\",{p:.4}]")
            })
            .collect();
        format!(
            "{{\"p\":[{}],\"ms\":{},\"completa\":{}}}",
            opciones.join(","),
            d.microsegundos / 1000,
            d.completa
        )
    }

    fn anotar_paso(&mut self, de: usize, texto: String) {
        self.registro.push(Paso { de, texto, ia: None });
    }

    fn aplicar(&mut self, a: Accion, ia: Option<String>) {
        let Some(j) = self.estado.turno() else {
            return;
        };
        let tantos_antes = self.estado.vista(YO).tantos_publicos();
        let texto = match a {
            Accion::Carta0 | Accion::Carta1 | Accion::Carta2 => {
                let c = self.estado.cartas(j)[a as usize];
                self.mesa[self.estado.vista(j).baza()][j] = Some(c);
                format!("juega el {c}")
            }
            _ => frase(a).into(),
        };
        self.registro.push(Paso { de: j, texto, ia });
        if a == Accion::Mazo {
            self.estado.irse_al_mazo();
        } else {
            self.estado.aplicar(a);
        }

        let tantos = self.estado.vista(YO).tantos_publicos();
        if tantos != tantos_antes {
            let mano = self.mano;
            if let Some(t) = tantos[mano] {
                self.anotar_paso(mano, format!("Tengo {t}"));
            }
            let pie = 1 - mano;
            self.anotar_paso(
                pie,
                tantos[pie].map_or("Son buenas".into(), |t| format!("{t} son mejores")),
            );
        }
        if self.estado.terminada() {
            self.anotar();
        }
    }

    /// Suma los puntos de la mano: primero el envido, después el truco.
    fn anotar(&mut self) {
        let grupos = [
            ("envido", self.estado.puntos_envido()),
            ("truco", self.estado.puntos_truco()),
        ];
        for (que, puntos) in grupos {
            for j in 0..2 {
                if puntos[j] == 0 || self.ganador.is_some() {
                    continue;
                }
                self.marcador[j] = (self.marcador[j] + puntos[j]).min(PUNTOS_PARTIDO);
                let plural = if puntos[j] == 1 { "punto" } else { "puntos" };
                self.anotar_paso(
                    2,
                    format!("{}: +{} {plural} de {que}", NOMBRES[j], puntos[j]),
                );
                if self.marcador[j] >= PUNTOS_PARTIDO {
                    self.ganador = Some(j);
                }
            }
        }
        self.terminada_sin_guardar = Some(self.historial());
    }

    fn cartas_json(&self, j: usize) -> String {
        let c: Vec<String> = self.estado.cartas(j).map(carta_json).to_vec();
        format!("[{}]", c.join(","))
    }

    fn pasos_json(&self) -> String {
        let pasos: Vec<String> = self
            .registro
            .iter()
            .map(|p| {
                let ia = p.ia.as_deref().unwrap_or("null");
                format!(
                    "{{\"de\":{},\"texto\":\"{}\",\"ia\":{ia}}}",
                    p.de, p.texto
                )
            })
            .collect();
        format!("[{}]", pasos.join(","))
    }

    /// Todo lo de la mano terminada, en una línea de JSON.
    fn historial(&self) -> String {
        let antes = self.estado.marcador();
        format!(
            "{{\"id\":{},\"antes\":[{},{}],\"despues\":[{},{}],\"mano\":{},\"ganador\":{},\
             \"yo\":{},\"ia\":{},\"pasos\":{}}}",
            self.id,
            antes[YO],
            antes[IA],
            self.marcador[YO],
            self.marcador[IA],
            quien(Some(self.mano)),
            quien(self.ganador),
            self.cartas_json(YO),
            self.cartas_json(IA),
            self.pasos_json()
        )
    }

    pub fn json(&self) -> String {
        let vista = self.estado.vista(YO);
        let terminada = self.estado.terminada();
        let turno = self.estado.turno();

        let en_mano: Vec<usize> = vista.en_mano().map(|(i, _)| i).collect();
        let mias: Vec<String> = vista
            .mis_cartas()
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                format!(
                    "{{\"carta\":{},\"usada\":{}}}",
                    carta_json(c),
                    !en_mano.contains(&i)
                )
            })
            .collect();

        let jugadas_ia = self.mesa.iter().filter(|b| b[IA].is_some()).count();
        // Las cartas de la IA solo se mandan cuando la mano terminó.
        let cartas_ia = if terminada {
            self.cartas_json(IA)
        } else {
            "null".into()
        };

        let bazas: Vec<String> = (0..3)
            .map(|i| {
                let resultado = match vista.resultado_baza(i) {
                    Some(Baza::Gana(g)) => quien(Some(g as usize)),
                    Some(Baza::Parda) => "\"parda\"",
                    None => "null",
                };
                format!(
                    "{{\"yo\":{},\"ia\":{},\"gana\":{resultado}}}",
                    opcional(self.mesa[i][YO]),
                    opcional(self.mesa[i][IA])
                )
            })
            .collect();

        let mut acciones: Vec<String> = vista
            .acciones()
            .iter()
            .map(|a| format!("\"{}\"", nombre_accion(a)))
            .collect();
        if turno == Some(YO) && !acciones.iter().any(|a| a == "\"mazo\"") {
            acciones.push("\"mazo\"".into());
        }

        format!(
            "{{\"marcador\":[{},{}],\"soyMano\":{},\"turno\":{},\"terminada\":{terminada},\"ganador\":{},\
             \"mias\":[{}],\"restanIA\":{},\"cartasIA\":{cartas_ia},\"bazas\":[{}],\"acciones\":[{}],\
             \"trucoPendiente\":{},\"trucoNivel\":{},\"misTantos\":{},\"registro\":{},\"id\":{}}}",
            self.marcador[YO],
            self.marcador[IA],
            self.mano == YO,
            quien(turno),
            quien(self.ganador),
            mias.join(","),
            3 - jugadas_ia,
            bazas.join(","),
            acciones.join(","),
            vista.truco_pendiente(),
            vista.truco_nivel(),
            vista.mis_tantos(),
            self.pasos_json(),
            self.id
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arena::bots::{Azar, Bot, Cantor};

    fn sin_detalle(accion: Accion) -> Decision {
        Decision {
            accion,
            opciones: vec![(accion, 1.0)],
            completa: true,
            microsegundos: 0,
        }
    }

    /// Partidos completos con bots en los dos lugares: siempre terminan en 30
    /// y cada mano deja su línea en el historial.
    #[test]
    fn los_partidos_terminan() {
        for _ in 0..200 {
            let mut p = Partida::nueva();
            let (mut manos, mut lineas) = (1, 0);
            for _ in 0..10_000 {
                if let Some(l) = p.tomar_historial() {
                    assert!(l.starts_with('{') && l.ends_with('}') && !l.contains('\n'));
                    lineas += 1;
                }
                if p.ganador.is_some() {
                    break;
                }
                match p.estado.turno() {
                    Some(YO) => {
                        let a = Azar.elegir(&p.estado.vista(YO), &mut p.azar_ia);
                        p.jugar(nombre_accion(a));
                    }
                    Some(_) => p.jugar_ia(|v, r| sin_detalle(Cantor.elegir(v, r))),
                    None => {
                        p.siguiente_mano();
                        manos += 1;
                    }
                }
                assert!(p.json().starts_with('{'));
            }
            let g = p.ganador.expect("el partido no terminó");
            assert_eq!(p.marcador[g], PUNTOS_PARTIDO);
            assert_eq!(lineas, manos);
            assert_eq!(p.para_retomar(), ([0, 0], YO));
        }
    }
}
