//! La estrategia de truco-solver jugando como un bot más.

use crate::bots::{Bot, Reglas};
use cerebro::{reloj, Cerebro};
use motor::{Accion, Vista};
use rand::{rngs::SmallRng, Rng};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Duration;

#[derive(Default)]
pub struct Cuentas {
    pub decisiones: AtomicU64,
    pub microsegundos: AtomicU64,
    pub peor_microsegundos: AtomicU64,
    /// Situaciones que la solución no cubre.
    pub sin_respuesta: AtomicU64,
    pub errores: AtomicU64,
}

pub struct Solucion {
    pub cerebro: Cerebro,
    pub esfuerzo: f32,
    /// Tiempo máximo por decisión, para cuando hay alguien esperando.
    pub limite: Option<Duration>,
    pub cuentas: Cuentas,
}

/// Lo que eligió la IA y por qué, para poder revisarlo después.
pub struct Decision {
    pub accion: Accion,
    /// Probabilidad de cada acción; vacío si el solver no respondió y decidió
    /// el bot de reglas.
    pub opciones: Vec<(Accion, f32)>,
    pub completa: bool,
    pub microsegundos: u64,
}

impl Solucion {
    pub fn decidir(&self, v: &Vista, rng: &mut SmallRng) -> Decision {
        let inicio = reloj::ms();
        let respuesta = self.cerebro.consultar(v, self.esfuerzo, self.limite);
        let microsegundos = ((reloj::ms() - inicio) * 1000.0) as u64;
        self.cuentas.decisiones.fetch_add(1, Relaxed);
        self.cuentas
            .microsegundos
            .fetch_add(microsegundos, Relaxed);
        self.cuentas
            .peor_microsegundos
            .fetch_max(microsegundos, Relaxed);

        let respuesta = match respuesta {
            Ok(Some(r)) => Some(r),
            Ok(None) => {
                self.cuentas.sin_respuesta.fetch_add(1, Relaxed);
                None
            }
            Err(e) => {
                if self.cuentas.errores.fetch_add(1, Relaxed) < 5 {
                    eprintln!("error: {e}\n  sucesos: {:?}", v.sucesos());
                }
                None
            }
        };
        match respuesta {
            Some(r) => {
                let mut resto = rng.random::<f32>();
                let mut accion = r.opciones[r.opciones.len() - 1].0;
                for &(a, p) in &r.opciones {
                    resto -= p;
                    if resto < 0.0 {
                        accion = a;
                        break;
                    }
                }
                Decision {
                    accion,
                    opciones: r.opciones,
                    completa: r.completa,
                    microsegundos,
                }
            }
            // Sin respuesta, juega como el bot de reglas.
            None => Decision {
                accion: Reglas.elegir(v, rng),
                opciones: Vec::new(),
                completa: false,
                microsegundos,
            },
        }
    }
}

impl Bot for Solucion {
    fn nombre(&self) -> &'static str {
        "truco-solver"
    }

    fn elegir(&self, v: &Vista, rng: &mut SmallRng) -> Accion {
        self.decidir(v, rng).accion
    }
}
