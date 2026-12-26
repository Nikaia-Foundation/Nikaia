// cfold: `Box` children, moved, and a node's box reused where the shape
// stays (append, the folds), as a Rust programmer writes it.
#[allow(dead_code)]
enum Expr {
    Var(i64),
    Val(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}
use Expr::*;

fn mk_expr(n: i64, v: i64) -> Expr {
    if n == 0 {
        return if v == 0 { Var(1) } else { Val(v) };
    }
    let w = if v > 1 { v - 1 } else { 0 };
    Add(Box::new(mk_expr(n - 1, v + 1)), Box::new(mk_expr(n - 1, w)))
}

fn append_add(e0: Expr, e3: Box<Expr>) -> Expr {
    match e0 {
        Add(e1, mut e2) => {
            *e2 = append_add(std::mem::replace(&mut *e2, Val(0)), e3);
            Add(e1, e2)
        }
        e => Add(Box::new(e), e3),
    }
}

fn append_mul(e0: Expr, e3: Box<Expr>) -> Expr {
    match e0 {
        Mul(e1, mut e2) => {
            *e2 = append_mul(std::mem::replace(&mut *e2, Val(0)), e3);
            Mul(e1, e2)
        }
        e => Mul(Box::new(e), e3),
    }
}

fn reassoc(e: Expr) -> Expr {
    match e {
        Add(e1, mut e2) => {
            *e2 = reassoc(std::mem::replace(&mut *e2, Val(0)));
            append_add(reassoc(*e1), e2)
        }
        Mul(e1, mut e2) => {
            *e2 = reassoc(std::mem::replace(&mut *e2, Val(0)));
            append_mul(reassoc(*e1), e2)
        }
        other => other,
    }
}

fn cfold(e: Expr) -> Expr {
    match e {
        Add(mut e1, mut e2) => {
            *e1 = cfold(std::mem::replace(&mut *e1, Val(0)));
            *e2 = cfold(std::mem::replace(&mut *e2, Val(0)));
            match (&*e1, &mut *e2) {
                (Val(x), Val(y)) => Val(*x + *y),
                (Val(x), Add(f, g)) if matches!(**g, Val(_)) => {
                    let Val(y) = **g else { unreachable!() };
                    **g = Val(x + y);
                    std::mem::swap(f, g);
                    // e2 is now Add(Val(x+y), f): reuse it.
                    *e2
                }
                (Val(x), Add(g, _)) if matches!(**g, Val(_)) => {
                    let Val(y) = **g else { unreachable!() };
                    **g = Val(x + y);
                    *e2
                }
                _ => Add(e1, e2),
            }
        }
        Mul(mut e1, mut e2) => {
            *e1 = cfold(std::mem::replace(&mut *e1, Val(0)));
            *e2 = cfold(std::mem::replace(&mut *e2, Val(0)));
            match (&*e1, &mut *e2) {
                (Val(x), Val(y)) => Val(*x * *y),
                (Val(x), Mul(f, g)) if matches!(**g, Val(_)) => {
                    let Val(y) = **g else { unreachable!() };
                    **g = Val(x * y);
                    std::mem::swap(f, g);
                    *e2
                }
                (Val(x), Mul(g, _)) if matches!(**g, Val(_)) => {
                    let Val(y) = **g else { unreachable!() };
                    **g = Val(x * y);
                    *e2
                }
                _ => Mul(e1, e2),
            }
        }
        other => other,
    }
}

fn eval(e: &Expr) -> i64 {
    match e {
        Var(_) => 0,
        Val(v) => *v,
        Add(l, r) => eval(l) + eval(r),
        Mul(l, r) => eval(l) * eval(r),
    }
}

fn main() {
    let n: i64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(20);
    let e = mk_expr(n, 1);
    println!("{}", eval(&e));
    println!("{}", eval(&cfold(reassoc(e))));
}
