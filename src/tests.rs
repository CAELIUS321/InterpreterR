#[cfg(test)]
use crate::Expr;
#[test]
fn test_1() {
    let s = Expr::from_string("1");
    assert_eq!(s.to_string(), "1");
}
#[test]
fn test_2() {
    let s = Expr::from_string("1+2");
    assert_eq!(s.to_string(), "(+ 1 2)");
}
#[test]
fn test_3() {
    let s = Expr::from_string("1+2*3");
    assert_eq!(s.to_string(), "(+ 1 (* 2 3))");
}
#[test]
fn test_4() {
    let s = Expr::from_string("(1+2)*3");
    assert_eq!(s.to_string(), "(* (+ 1 2) 3)");
}
