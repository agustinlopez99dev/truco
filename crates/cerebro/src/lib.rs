//! Conecta nuestro motor con la estrategia publicada de truco-solver
//! (MIT, © ivoelbert, ver `terceros/truco-solver/LICENSE`).
//!
//! Recibe lo que ve un jugador (`Vista`) y devuelve con qué probabilidad
//! conviene cada acción. Esa distribución es la base sobre la que después se
//! aplican los perfiles.

use motor::{Accion, Carta, Palo, Suceso, Vista};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use truco_solver::advisor::{Answer, Book, Event, Move, Question, Session};
use truco_solver::first_trick::Shared;
use truco_solver::public::Equity;

/// Hora en milisegundos desde 1970.
pub mod reloj {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ms() -> f64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
    }

    /// En el navegador no hay reloj del sistema: la hora la da la página.
    #[cfg(target_arch = "wasm32")]
    pub fn ms() -> f64 {
        #[link(wasm_import_module = "env")]
        extern "C" {
            fn ahora_ms() -> f64;
        }
        unsafe { ahora_ms() }
    }
}

thread_local! {
    // Tablas auxiliares del solver: no se pueden compartir entre hilos. Se crean
    // una vez por hilo y viven lo que dura el programa.
    static COMPARTIDO: OnceCell<&'static Shared> = const { OnceCell::new() };
    // Lo calculado para la mano en curso, para no repetirlo en cada jugada.
    static SESION: RefCell<Option<Session<'static>>> = const { RefCell::new(None) };
}

/// Qué conviene hacer, con la probabilidad de cada acción.
pub struct Respuesta {
    pub opciones: Vec<(Accion, f32)>,
    /// `false` si se cortó por tiempo y es el cálculo preliminar.
    pub completa: bool,
}

pub struct Cerebro {
    /// `None` si los archivos se cargan a mano con `cargar`.
    carpeta: Option<PathBuf>,
    equity: Arc<Equity>,
    /// Uno por tanteador (900 como mucho); quedan cargados hasta cerrar.
    libros: Mutex<HashMap<[u8; 2], &'static Book>>,
}

fn carta(c: Carta) -> truco_solver::cards::Card {
    let palo = match c.palo() {
        Palo::Espada => 'e',
        Palo::Basto => 'b',
        Palo::Copa => 'c',
        Palo::Oro => 'o',
    };
    format!("{}{palo}", c.numero())
        .parse()
        .expect("carta que el solver no reconoce")
}

fn evento(s: Suceso) -> Event {
    match s {
        Suceso::Juega(c) => Event::Play(carta(c)),
        Suceso::Tantos(mano, pie) => Event::Declare(mano, pie),
        Suceso::Canta(a) => match a {
            Accion::Envido => Event::Envido,
            Accion::RealEnvido => Event::Real,
            Accion::FaltaEnvido => Event::Falta,
            Accion::Truco | Accion::Retruco | Accion::ValeCuatro => Event::Truco,
            Accion::Quiero => Event::Quiero,
            Accion::NoQuiero => Event::NoQuiero,
            otra => unreachable!("después de {otra:?} no hay nada que decidir"),
        },
    }
}

impl Cerebro {
    /// `carpeta` contiene `equity.bin` y un `M-P.bin` por tanteador.
    pub fn abrir(carpeta: impl Into<PathBuf>) -> Result<Cerebro, String> {
        let carpeta = carpeta.into();
        if !carpeta.join("equity.bin").is_file() {
            return Err(format!("no están los datos en {}", carpeta.display()));
        }
        let equity = Arc::new(truco_solver::sweep::load_equity(&carpeta)?);
        Ok(Cerebro {
            carpeta: Some(carpeta),
            equity,
            libros: Mutex::new(HashMap::new()),
        })
    }

    /// Sin carpeta, para el navegador: recibe el contenido de `equity.bin`.
    pub fn en_memoria(equity: &[u8]) -> Cerebro {
        let valores = equity
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
        Cerebro {
            carpeta: None,
            equity: Arc::new(Equity(valores.collect())),
            libros: Mutex::new(HashMap::new()),
        }
    }

    /// Guarda el archivo `M-P.bin` de un tanteador (mano, pie).
    pub fn cargar(&self, tanteador: [u8; 2], bytes: &[u8]) -> Result<&'static Book, String> {
        let libro: &'static Book = Box::leak(Box::new(
            Book::parse(bytes).ok_or("archivo de estrategia dañado")?,
        ));
        self.libros.lock().unwrap().insert(tanteador, libro);
        Ok(libro)
    }

    fn libro(&self, tanteador: [u8; 2]) -> Result<&'static Book, String> {
        if let Some(l) = self.libros.lock().unwrap().get(&tanteador) {
            return Ok(l);
        }
        let carpeta = self.carpeta.as_ref().ok_or("falta cargar el tanteador")?;
        let ruta = truco_solver::sweep::file(carpeta, tanteador);
        let bytes = std::fs::read(&ruta).map_err(|e| format!("{}: {e}", ruta.display()))?;
        self.cargar(tanteador, &bytes)
    }

    /// Probabilidad de cada acción legal para quien mira. `Ok(None)` si la
    /// solución no cubre la situación. `esfuerzo` 1 es el cálculo normal; con
    /// `limite`, pasado ese tiempo responde con lo que lleve calculado.
    pub fn consultar(
        &self,
        v: &Vista,
        esfuerzo: f32,
        limite: Option<Duration>,
    ) -> Result<Option<Respuesta>, String> {
        let inicio = reloj::ms();
        let yo = v.jugador();
        let mano = if v.soy_mano() { yo } else { 1 - yo };
        let marcador = v.marcador();
        let pregunta = Question {
            score: [marcador[mano], marcador[1 - mano]],
            me: usize::from(!v.soy_mano()),
            hand: v.mis_cartas().map(carta),
            events: v.sucesos().iter().map(|&s| evento(s)).collect(),
        };
        let libro = self.libro(pregunta.score)?;
        let compartido = COMPARTIDO.with(|c| *c.get_or_init(|| Box::leak(Box::new(Shared::new()))));

        let (respuesta, completa) = SESION.with(|celda| {
            let mut celda = celda.borrow_mut();
            // Si es la continuación de la misma mano, se aprovecha lo ya calculado.
            let sigue = celda.as_mut().is_some_and(|s| s.go_on(&pregunta));
            if !sigue {
                *celda = None;
                let mut nueva =
                    Session::new(compartido, self.equity.clone(), libro, pregunta, esfuerzo)?;
                nueva.think_ahead();
                *celda = Some(nueva);
            }
            let sesion = celda.as_mut().expect("recién creada");
            while sesion.work() < 1.0 {
                if limite.is_some_and(|l| reloj::ms() - inicio >= l.as_secs_f64() * 1000.0) {
                    if let Some(parcial) = sesion.preview() {
                        return Ok::<_, String>((Some(parcial), false));
                    }
                }
            }
            Ok((sesion.answer().cloned(), true))
        })?;
        let Some(Answer::Moves(jugadas)) = respuesta else {
            return Ok(None);
        };

        let legales = v.acciones();
        let mut salida: Vec<(Accion, f32)> = Vec::new();
        for (jugada, p, _costo) in jugadas {
            let accion = match jugada {
                Move::Card(iguales) => v
                    .en_mano()
                    .find(|&(_, c)| iguales.contains(&carta(c)))
                    .map(|(i, _)| Accion::carta(i)),
                Move::Envido => Some(Accion::Envido),
                Move::Real => Some(Accion::RealEnvido),
                Move::Falta => Some(Accion::FaltaEnvido),
                Move::Truco => [Accion::Truco, Accion::Retruco, Accion::ValeCuatro]
                    .into_iter()
                    .find(|&a| legales.contiene(a)),
                Move::Quiero => Some(Accion::Quiero),
                Move::NoQuiero => Some(Accion::NoQuiero),
            };
            match accion {
                Some(a) if legales.contiene(a) => salida.push((a, p)),
                _ if p < 0.005 => {}
                _ => return Err(format!("el solver propone algo ilegal para el motor ({p:.2})")),
            }
        }
        let total: f32 = salida.iter().map(|&(_, p)| p).sum();
        if total <= 0.0 {
            return Ok(None);
        }
        salida.iter_mut().for_each(|(_, p)| *p /= total);
        Ok(Some(Respuesta {
            opciones: salida,
            completa,
        }))
    }
}
