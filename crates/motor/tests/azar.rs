//! Un millón de manos jugadas al azar, revisando que nunca se rompa una regla.

use motor::{repartir, Accion, Estado, PUNTOS_PARTIDO};
use rand::{rngs::SmallRng, Rng, SeedableRng};

#[test]
fn un_millon_de_manos_al_azar() {
    let mut rng = SmallRng::seed_from_u64(1);
    let mut largo_maximo = 0;
    let mut usos = [0u64; 12];

    for n in 0..1_000_000u32 {
        let cartas = repartir(&mut rng);
        let todas: std::collections::HashSet<String> =
            cartas.iter().flatten().map(|c| c.to_string()).collect();
        assert_eq!(todas.len(), 6, "cartas repetidas");

        let marcador = [
            rng.random_range(0..PUNTOS_PARTIDO),
            rng.random_range(0..PUNTOS_PARTIDO),
        ];
        let mut e = Estado::nuevo(cartas, n as usize % 2, marcador);
        let mut pasos = 0;
        while let Some(jugador) = e.turno() {
            let acciones = e.acciones();
            assert!(acciones.cantidad() >= 2, "sin decisiones para {jugador}");
            assert!(acciones.cantidad() <= 8, "más de 8 acciones");
            assert_eq!(e.vista(1 - jugador).acciones().cantidad(), 0);
            let elegida: Accion = acciones
                .iter()
                .nth(rng.random_range(0..acciones.cantidad()))
                .unwrap();
            usos[elegida as usize] += 1;
            e.aplicar(elegida);
            pasos += 1;
            assert!(pasos <= 20, "la mano no termina");
        }
        largo_maximo = largo_maximo.max(pasos);

        assert!(e.acciones().cantidad() == 0);
        let [t0, t1] = e.puntos_truco();
        assert!(t0 == 0 || t1 == 0, "dos ganadores del truco");
        let [v0, v1] = e.puntos_envido();
        // Si el envido llega a 30 el partido termina ahí y el truco no suma.
        let cierra = marcador[0] + v0 >= PUNTOS_PARTIDO || marcador[1] + v1 >= PUNTOS_PARTIDO;
        assert!(
            (1..=4).contains(&(t0 + t1)) || (cierra && t0 + t1 == 0),
            "puntos de truco fuera de rango"
        );
        assert!(v0 == 0 || v1 == 0, "dos ganadores del envido");
        assert!(v0 + v1 <= PUNTOS_PARTIDO);
    }

    assert!(usos.iter().all(|&u| u > 0), "hay acciones que nunca se usan: {usos:?}");
    println!("decisiones máximas en una mano: {largo_maximo}");
}
