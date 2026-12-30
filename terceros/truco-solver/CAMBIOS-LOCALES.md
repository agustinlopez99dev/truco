# Cambios locales sobre ivoelbert/truco-solver (MIT, ver LICENSE)

Solo para compilar con Rust 1.87; no cambian el comportamiento:

- `wide` 1.8 -> 0.7 (`from_array` -> `new`, `simd_gt`/`select` -> `cmp_gt`/`blend`).
- `as_chunks` / `as_chunks_mut` -> `blocks` / `blocks_mut` (`src/compat.rs`).

Con Rust 1.90 o posterior se pueden descartar.
