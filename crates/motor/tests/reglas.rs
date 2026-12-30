use motor::{tantos, Accion, Accion::*, Carta, Estado, Palo, Palo::*};

fn c(numero: u8, palo: Palo) -> Carta {
    Carta::nueva(numero, palo)
}

/// Jugador 0: 30 de envido. Jugador 1: 25 de envido.
fn mesa() -> [[Carta; 3]; 2] {
    [
        [c(7, Copa), c(3, Copa), c(4, Oro)],
        [c(1, Espada), c(5, Basto), c(12, Basto)],
    ]
}

fn jugar(estado: &mut Estado, acciones: &[Accion]) {
    for &a in acciones {
        estado.aplicar(a);
    }
}

fn mano(cartas: [[Carta; 3]; 2], acciones: &[Accion]) -> Estado {
    let mut e = Estado::nuevo(cartas, 0, [0, 0]);
    jugar(&mut e, acciones);
    e
}

#[test]
fn jerarquia_del_truco() {
    let orden = [
        c(1, Espada),
        c(1, Basto),
        c(7, Espada),
        c(7, Oro),
        c(3, Oro),
        c(2, Oro),
        c(1, Oro),
        c(12, Oro),
        c(11, Oro),
        c(10, Oro),
        c(7, Copa),
        c(6, Oro),
        c(5, Oro),
        c(4, Oro),
    ];
    for par in orden.windows(2) {
        assert!(par[0].fuerza() > par[1].fuerza(), "{} vs {}", par[0], par[1]);
    }
    assert_eq!(c(3, Oro).fuerza(), c(3, Copa).fuerza());
}

#[test]
fn tantos_del_envido() {
    assert_eq!(tantos(&[c(7, Copa), c(6, Copa), c(1, Oro)]), 33);
    assert_eq!(tantos(&[c(12, Copa), c(11, Copa), c(4, Oro)]), 20);
    assert_eq!(tantos(&[c(12, Copa), c(5, Basto), c(4, Oro)]), 5);
    assert_eq!(tantos(&[c(2, Copa), c(6, Copa), c(7, Copa)]), 33);
}

#[test]
fn puntos_de_cada_cadena_de_envido_querida() {
    let casos: [(&[Accion], u8); 7] = [
        (&[Envido, Quiero], 2),
        (&[Envido, Envido, Quiero], 4),
        (&[RealEnvido, Quiero], 3),
        (&[Envido, RealEnvido, Quiero], 5),
        (&[Envido, Envido, RealEnvido, Quiero], 7),
        (&[FaltaEnvido, Quiero], 30),
        (&[Envido, FaltaEnvido, Quiero], 30),
    ];
    for (cantos, puntos) in casos {
        let e = mano(mesa(), cantos);
        assert_eq!(e.puntos_envido(), [puntos, 0], "{cantos:?}");
    }
}

#[test]
fn puntos_de_cada_cadena_no_querida() {
    let casos: [(&[Accion], [u8; 2]); 6] = [
        (&[Envido, NoQuiero], [1, 0]),
        (&[RealEnvido, NoQuiero], [1, 0]),
        (&[FaltaEnvido, NoQuiero], [1, 0]),
        (&[Envido, Envido, NoQuiero], [0, 2]),
        (&[Envido, RealEnvido, NoQuiero], [0, 2]),
        (&[Envido, Envido, RealEnvido, NoQuiero], [4, 0]),
    ];
    for (cantos, puntos) in casos {
        let e = mano(mesa(), cantos);
        assert_eq!(e.puntos_envido(), puntos, "{cantos:?}");
    }
}

#[test]
fn la_falta_es_lo_que_le_falta_al_puntero() {
    let mut e = Estado::nuevo(mesa(), 0, [21, 12]);
    jugar(&mut e, &[FaltaEnvido, Quiero]);
    assert_eq!(e.puntos_envido(), [9, 0]);
}

#[test]
fn el_pie_solo_revela_sus_tantos_si_gana() {
    let gana_mano = mano(mesa(), &[Envido, Quiero]);
    assert_eq!(gana_mano.vista(0).tantos_publicos(), [Some(30), None]);

    let mut gana_pie = Estado::nuevo(mesa(), 1, [0, 0]);
    jugar(&mut gana_pie, &[Envido, Quiero]);
    assert_eq!(gana_pie.vista(0).tantos_publicos(), [Some(30), Some(25)]);
}

#[test]
fn no_quiero_y_mazo_en_el_truco() {
    assert_eq!(mano(mesa(), &[Truco, NoQuiero]).puntos_truco(), [1, 0]);
    assert_eq!(mano(mesa(), &[Truco, Retruco, NoQuiero]).puntos_truco(), [0, 2]);
    assert_eq!(
        mano(mesa(), &[Truco, Retruco, ValeCuatro, NoQuiero]).puntos_truco(),
        [3, 0]
    );
    // El mano se va sin cantos: 1 por el truco y 1 por el envido.
    assert_eq!(mano(mesa(), &[Mazo]).puntos_truco(), [0, 2]);
    // El pie se va cuando el mano ya jugó: el envido ya no estaba en juego para él.
    assert_eq!(mano(mesa(), &[Carta0, Mazo]).puntos_truco(), [1, 0]);
    assert_eq!(mano(mesa(), &[Truco, Quiero, Mazo]).puntos_truco(), [0, 2]);
}

#[test]
fn solo_sube_quien_tiene_el_quiero() {
    // Canta el 0 y quiere el 1: el 0 ya no puede subir, el 1 sí.
    let mut e = mano(mesa(), &[Truco, Quiero]);
    assert_eq!(e.turno(), Some(0));
    assert!(!e.acciones().contiene(Retruco));
    assert!(!e.acciones().contiene(Truco));
    e.aplicar(Carta0);
    assert!(e.acciones().contiene(Retruco));
}

#[test]
fn el_envido_va_primero() {
    let mut e = mano(mesa(), &[Truco]);
    assert!(e.acciones().contiene(Envido));
    jugar(&mut e, &[Envido, Quiero]);
    assert_eq!(e.puntos_envido(), [2, 0]);
    // Después del envido sigue pendiente la respuesta al truco.
    assert_eq!(e.turno(), Some(1));
    assert!(e.acciones().contiene(Quiero));
    assert!(!e.acciones().contiene(Envido));
}

#[test]
fn se_cierra_el_envido() {
    // Truco querido.
    assert!(!mano(mesa(), &[Truco, Quiero]).acciones().contiene(Envido));
    // Retruco como respuesta.
    assert!(!mano(mesa(), &[Truco, Retruco]).acciones().contiene(Envido));
    // El mano ya jugó su carta y el pie canta truco.
    assert!(!mano(mesa(), &[Carta0, Truco]).acciones().contiene(Envido));
    // El pie todavía no jugó: puede cantarlo.
    assert!(mano(mesa(), &[Carta0]).acciones().contiene(Envido));
}

/// Fuerzas enfrentadas por posición, para armar pardas.
fn pardas(a: [(u8, Palo); 3], b: [(u8, Palo); 3]) -> [[Carta; 3]; 2] {
    [a.map(|(n, p)| c(n, p)), b.map(|(n, p)| c(n, p))]
}

#[test]
fn resolucion_de_pardas() {
    // Primera parda, gana la segunda.
    let e = mano(
        pardas(
            [(3, Oro), (4, Oro), (5, Oro)],
            [(3, Copa), (6, Copa), (5, Copa)],
        ),
        &[Carta0, Carta0, Carta1, Carta1],
    );
    assert_eq!(e.puntos_truco(), [0, 1]);

    // Segunda parda, gana quien ganó la primera.
    let e = mano(
        pardas(
            [(2, Oro), (4, Oro), (5, Oro)],
            [(6, Copa), (4, Copa), (5, Copa)],
        ),
        &[Carta0, Carta0, Carta1, Carta1],
    );
    assert_eq!(e.puntos_truco(), [1, 0]);

    // Una cada uno y tercera parda: gana quien ganó la primera.
    let e = mano(
        pardas(
            [(2, Oro), (4, Oro), (5, Oro)],
            [(6, Copa), (7, Copa), (5, Copa)],
        ),
        &[Carta0, Carta0, Carta1, Carta1, Carta2, Carta2],
    );
    assert_eq!(e.puntos_truco(), [1, 0]);

    // Tres pardas: gana el mano.
    let iguales = pardas(
        [(3, Oro), (4, Oro), (5, Oro)],
        [(3, Copa), (4, Copa), (5, Copa)],
    );
    for empieza in 0..2 {
        let mut e = Estado::nuevo(iguales, empieza, [0, 0]);
        jugar(&mut e, &[Carta0, Carta0, Carta1, Carta1, Carta2, Carta2]);
        assert_eq!(e.puntos_truco()[empieza], 1);
        assert_eq!(e.puntos_truco()[1 - empieza], 0);
    }
}

fn al_mazo(acciones: &[Accion]) -> Estado {
    let mut e = mano(mesa(), acciones);
    e.irse_al_mazo();
    assert!(e.terminada());
    e
}

#[test]
fn irse_al_mazo_ante_un_truco_es_no_querer() {
    for cantos in [
        &[Truco][..],
        &[Truco, Retruco],
        &[Truco, Retruco, ValeCuatro],
    ] {
        let mut no_quiero = mano(mesa(), cantos);
        no_quiero.aplicar(NoQuiero);
        assert_eq!(al_mazo(cantos).puntos_truco(), no_quiero.puntos_truco());
    }
}

#[test]
fn irse_al_mazo_ante_un_envido_entrega_tambien_la_mano() {
    let e = al_mazo(&[Envido]);
    assert_eq!((e.puntos_envido(), e.puntos_truco()), ([1, 0], [1, 0]));

    let e = al_mazo(&[Envido, RealEnvido]);
    assert_eq!((e.puntos_envido(), e.puntos_truco()), ([0, 2], [0, 1]));

    // Con un truco cantado antes (el envido va primero).
    let e = al_mazo(&[Truco, Envido]);
    assert_eq!((e.puntos_envido(), e.puntos_truco()), ([0, 1], [0, 1]));
}

#[test]
fn irse_al_mazo_no_borra_el_envido_ya_querido() {
    let e = al_mazo(&[Envido, Quiero]);
    assert_eq!((e.puntos_envido(), e.puntos_truco()), ([2, 0], [0, 1]));
}

/// Recorre todas las cadenas de envido que el motor permite.
fn cadenas(e: Estado, hechas: Vec<Accion>, salida: &mut Vec<(Vec<Accion>, u8, u8)>) {
    for canto in [Envido, RealEnvido, FaltaEnvido] {
        if !e.acciones().contiene(canto) {
            continue;
        }
        let mut hijo = e;
        hijo.aplicar(canto);
        let mut nueva = hechas.clone();
        nueva.push(canto);
        let [mut querido, mut no_querido] = [hijo, hijo];
        querido.aplicar(Quiero);
        no_querido.aplicar(NoQuiero);
        let total = |x: &Estado| x.puntos_envido().iter().sum::<u8>();
        salida.push((nueva.clone(), total(&querido), total(&no_querido)));
        cadenas(hijo, nueva, salida);
    }
}

#[test]
fn todas_las_cadenas_de_envido() {
    let mut salida = Vec::new();
    cadenas(Estado::nuevo(mesa(), 0, [0, 0]), Vec::new(), &mut salida);
    let (e, r, f) = (Envido, RealEnvido, FaltaEnvido);
    // Con el tanteador en 0 a 0, la falta vale 30.
    let esperado = vec![
        (vec![e], 2, 1),
        (vec![e, e], 4, 2),
        (vec![e, e, r], 7, 4),
        (vec![e, e, r, f], 30, 7),
        (vec![e, e, f], 30, 4),
        (vec![e, r], 5, 2),
        (vec![e, r, f], 30, 5),
        (vec![e, f], 30, 2),
        (vec![r], 3, 1),
        (vec![r, f], 30, 3),
        (vec![f], 30, 1),
    ];
    assert_eq!(salida, esperado);
}

#[test]
fn el_envido_que_llega_a_30_corta_la_mano() {
    // Jugador 0 tiene 30 de envido y está a 2 puntos de ganar.
    let mut e = Estado::nuevo(mesa(), 0, [28, 0]);
    jugar(&mut e, &[Envido, Quiero]);
    assert!(e.terminada());
    assert_eq!(e.puntos_envido(), [2, 0]);
    assert_eq!(e.puntos_truco(), [0, 0]);

    // No querido: con 1 punto ya alcanza.
    let mut e = Estado::nuevo(mesa(), 0, [29, 0]);
    jugar(&mut e, &[Envido, NoQuiero]);
    assert!(e.terminada());

    // Si no alcanza, la mano sigue.
    let mut e = Estado::nuevo(mesa(), 0, [27, 0]);
    jugar(&mut e, &[Envido, Quiero]);
    assert!(!e.terminada());
}
