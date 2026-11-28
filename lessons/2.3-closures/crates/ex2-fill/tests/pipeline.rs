use clo_fill::{Pipeline, prefix};

#[test]
fn runs_in_order() {
    let p = Pipeline::new()
        .step(|s| s.trim().to_string())
        .step(prefix("[ANA] ".to_string()))
        .step(|s| s.to_uppercase());
    assert_eq!(p.run("  hola  "), "[ANA] HOLA");
}

#[test]
fn order_matters() {
    let p = Pipeline::new()
        .step(prefix("  ".to_string()))
        .step(|s| s.trim().to_string());
    assert_eq!(p.run("adiós"), "adiós");
}

#[test]
fn empty_pipeline() {
    assert_eq!(Pipeline::new().run("sin cambios"), "sin cambios");
}

#[test]
fn prefix_alone() {
    let tag = String::from("- ");
    let step = prefix(tag);
    assert_eq!(step("sí"), "- sí");
    assert_eq!(step("no"), "- no");
}
