//! Cambio local (proyecto Truco): `as_chunks` llegó en Rust 1.88.
pub(crate) trait Blocks<T> {
    /// El arreglo visto como bloques de `N`; lo que sobra queda afuera.
    fn blocks<const N: usize>(&self) -> &[[T; N]];
    fn blocks_mut<const N: usize>(&mut self) -> &mut [[T; N]];
}

impl<T> Blocks<T> for [T] {
    fn blocks<const N: usize>(&self) -> &[[T; N]] {
        assert!(N > 0);
        // SAFETY: `[T; N]` es N valores `T` seguidos, y solo se toman bloques completos.
        unsafe { std::slice::from_raw_parts(self.as_ptr().cast(), self.len() / N) }
    }
    fn blocks_mut<const N: usize>(&mut self) -> &mut [[T; N]] {
        assert!(N > 0);
        let n = self.len() / N;
        // SAFETY: igual que arriba, con acceso exclusivo heredado de `self`.
        unsafe { std::slice::from_raw_parts_mut(self.as_mut_ptr().cast(), n) }
    }
}
