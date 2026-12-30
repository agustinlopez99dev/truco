//! Motor de Truco Argentino 1 contra 1, a 30 puntos y sin flor.

mod cartas;
mod estado;

pub use cartas::{repartir, tantos, Carta, Palo};
pub use estado::{Accion, Acciones, Baza, Estado, Suceso, Vista, PUNTOS_PARTIDO};
