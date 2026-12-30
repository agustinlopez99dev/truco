//! MCCFR con muestreo externo y descuento lineal, para juegos de dos jugadores
//! de suma cero.

use rand::{rngs::SmallRng, Rng, SeedableRng};
use rustc_hash::FxHashMap;

pub mod kuhn;

pub const MAX_ACCIONES: usize = 8;

pub trait Juego: Clone {
    /// Estado inicial con el azar ya sorteado.
    fn repartir(rng: &mut SmallRng) -> Self;
    /// Jugador que decide, o `None` si terminó.
    fn turno(&self) -> Option<usize>;
    fn cantidad_acciones(&self) -> usize;
    /// Aplica la acción número `i` entre las legales.
    fn aplicar(&mut self, i: usize);
    /// Ganancia del jugador en un estado terminado.
    fn utilidad(&self, jugador: usize) -> f32;
    /// Todo lo que el jugador sabe en este momento, comprimido.
    fn clave(&self, jugador: usize) -> u64;
}

#[derive(Clone, Copy, Default)]
struct Nodo {
    arrepentimiento: [f32; MAX_ACCIONES],
    suma: [f32; MAX_ACCIONES],
}

/// Juega en proporción al arrepentimiento positivo.
fn estrategia(arrepentimiento: &[f32; MAX_ACCIONES], n: usize) -> [f32; MAX_ACCIONES] {
    let mut s = [0.0; MAX_ACCIONES];
    let total: f32 = arrepentimiento[..n].iter().map(|r| r.max(0.0)).sum();
    for a in 0..n {
        s[a] = if total > 0.0 {
            arrepentimiento[a].max(0.0) / total
        } else {
            1.0 / n as f32
        };
    }
    s
}

fn sortear(probabilidades: &[f32], rng: &mut SmallRng) -> usize {
    let mut resto = rng.random::<f32>();
    for (i, p) in probabilidades.iter().enumerate() {
        resto -= p;
        if resto < 0.0 {
            return i;
        }
    }
    probabilidades.len() - 1
}

pub struct Entrenador {
    indice: FxHashMap<u64, u32>,
    nodos: Vec<Nodo>,
    rng: SmallRng,
    iteraciones: u64,
    /// Cada cuántas iteraciones se descuenta lo acumulado.
    periodo: u64,
}

impl Entrenador {
    pub fn nuevo(semilla: u64, periodo: u64) -> Entrenador {
        Entrenador {
            indice: FxHashMap::default(),
            nodos: Vec::new(),
            rng: SmallRng::seed_from_u64(semilla),
            iteraciones: 0,
            periodo,
        }
    }

    pub fn situaciones(&self) -> usize {
        self.nodos.len()
    }

    pub fn entrenar<J: Juego>(&mut self, iteraciones: u64) {
        for _ in 0..iteraciones {
            for jugador in 0..2 {
                let inicial = J::repartir(&mut self.rng);
                self.recorrer(inicial, jugador);
            }
            self.iteraciones += 1;
            if self.iteraciones % self.periodo == 0 {
                self.descontar();
            }
        }
    }

    /// Descuento lineal (Brown y Sandholm): tras el período n se multiplica por n/(n+1).
    fn descontar(&mut self) {
        let n = (self.iteraciones / self.periodo) as f32;
        let factor = n / (n + 1.0);
        for nodo in &mut self.nodos {
            nodo.arrepentimiento.iter_mut().for_each(|x| *x *= factor);
            nodo.suma.iter_mut().for_each(|x| *x *= factor);
        }
    }

    fn nodo(&mut self, clave: u64) -> usize {
        let nuevo = self.nodos.len() as u32;
        let i = *self.indice.entry(clave).or_insert(nuevo);
        if i == nuevo {
            self.nodos.push(Nodo::default());
        }
        i as usize
    }

    fn recorrer<J: Juego>(&mut self, mut estado: J, yo: usize) -> f32 {
        let Some(jugador) = estado.turno() else {
            return estado.utilidad(yo);
        };
        let n = estado.cantidad_acciones();
        if n == 1 {
            estado.aplicar(0);
            return self.recorrer(estado, yo);
        }
        let i = self.nodo(estado.clave(jugador));
        let sigma = estrategia(&self.nodos[i].arrepentimiento, n);

        if jugador == yo {
            // Se exploran todas las opciones propias.
            let mut valores = [0.0; MAX_ACCIONES];
            let mut valor = 0.0;
            for a in 0..n {
                let mut hijo = estado.clone();
                hijo.aplicar(a);
                valores[a] = self.recorrer(hijo, yo);
                valor += sigma[a] * valores[a];
            }
            for a in 0..n {
                self.nodos[i].arrepentimiento[a] += valores[a] - valor;
            }
            valor
        } else {
            // Del rival se muestrea una sola.
            for a in 0..n {
                self.nodos[i].suma[a] += sigma[a];
            }
            estado.aplicar(sortear(&sigma[..n], &mut self.rng));
            self.recorrer(estado, yo)
        }
    }

    /// Estrategia promedio: la que converge al equilibrio. Uniforme si no se visitó.
    pub fn consultar(&self, clave: u64, n: usize) -> [f32; MAX_ACCIONES] {
        match self.indice.get(&clave) {
            Some(&i) => estrategia(&self.nodos[i as usize].suma, n),
            None => estrategia(&[0.0; MAX_ACCIONES], n),
        }
    }
}
