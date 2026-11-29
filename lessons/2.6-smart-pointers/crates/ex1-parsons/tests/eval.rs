use smart_parsons::Expr;

#[test]
fn a_number_is_itself() {
    assert_eq!(Expr::Ms(1_500).eval(), 1_500);
}

#[test]
fn nested_parts_evaluate() {
    let e = Expr::plus(Expr::Ms(1_000), Expr::times(Expr::Ms(250), 4));
    assert_eq!(e.eval(), 2_000);
    let m = Expr::longest(Expr::Ms(300), Expr::plus(Expr::Ms(100), Expr::Ms(150)));
    assert_eq!(m.eval(), 300);
}

#[test]
fn deep_nesting() {
    let mut e = Expr::Ms(1);
    for _ in 0..10 {
        e = Expr::times(e, 2);
    }
    assert_eq!(e.eval(), 1_024);
}
