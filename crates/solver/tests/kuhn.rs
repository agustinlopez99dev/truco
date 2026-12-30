use solver::kuhn::{explotabilidad, valor_de_la_tabla, Kuhn};
use solver::Entrenador;

#[test]
fn mccfr_llega_a_la_solucion_conocida() {
    let mut t = Entrenador::nuevo(3, 1_000);
    let inicial = explotabilidad(&t);
    let mut hechas = 0;
    for hasta in [1_000u64, 10_000, 100_000, 1_000_000] {
        t.entrenar::<Kuhn>(hasta - hechas);
        hechas = hasta;
        println!(
            "{hasta:>9} iteraciones: valor {:+.4}, explotabilidad {:.4}",
            valor_de_la_tabla(&t),
            explotabilidad(&t)
        );
    }
    assert_eq!(t.situaciones(), 12);
    assert!(inicial > 0.3, "la tabla vacía debería ser explotable");
    assert!(explotabilidad(&t) < 0.01);
    assert!((valor_de_la_tabla(&t) + 1.0 / 18.0).abs() < 0.005);
}
