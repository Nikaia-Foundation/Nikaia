// deriv: sub-expressions shared (`Rc`), where `main.nika` copies them
// (`.clone()` is deep, ADR-005 §3); the same simplification rules.
use std::rc::Rc;

enum Expr {
    Val(i64),
    Var(String),
    Add(E, E),
    Mul(E, E),
    Pow(E, E),
    Ln(E),
}
type E = Rc<Expr>;
use Expr::*;

fn val(n: i64) -> E {
    Rc::new(Val(n))
}

fn pown(a: i64, b: i64) -> i64 {
    if b < 0 {
        return 0;
    }
    let mut r: i64 = 1;
    for _ in 0..b {
        r = r.wrapping_mul(a);
    }
    r
}

fn first_val(e: &E) -> Option<i64> {
    match **e {
        Val(n) => Some(n),
        _ => None,
    }
}

fn add(n0: E, m0: E) -> E {
    match (&*n0, &*m0) {
        (Val(n), Val(m)) => val(n + m),
        (Val(0), _) => m0,
        (_, Val(0)) => n0,
        (_, Val(n)) => add(val(*n), n0),
        (Val(n), Add(x, f)) if first_val(x).is_some() => {
            add(val(n + first_val(x).unwrap()), f.clone())
        }
        (_, Add(x, g)) if first_val(x).is_some() => add(x.clone(), add(n0.clone(), g.clone())),
        (Add(f, g), _) => add(f.clone(), add(g.clone(), m0)),
        _ => Rc::new(Add(n0, m0)),
    }
}

fn mul(n0: E, m0: E) -> E {
    match (&*n0, &*m0) {
        (Val(n), Val(m)) => val(n * m),
        (Val(0), _) => val(0),
        (_, Val(0)) => val(0),
        (Val(1), _) => m0,
        (_, Val(1)) => n0,
        (_, Val(n)) => mul(val(*n), n0),
        (Val(n), Mul(x, f)) if first_val(x).is_some() => {
            mul(val(n * first_val(x).unwrap()), f.clone())
        }
        (_, Mul(x, g)) if first_val(x).is_some() => mul(x.clone(), mul(n0.clone(), g.clone())),
        (Mul(f, g), _) => mul(f.clone(), mul(g.clone(), m0)),
        _ => Rc::new(Mul(n0, m0)),
    }
}

fn powr(m0: E, n0: E) -> E {
    match (&*m0, &*n0) {
        (Val(m), Val(n)) => val(pown(*m, *n)),
        (_, Val(0)) => val(1),
        (_, Val(1)) => m0,
        (Val(0), _) => val(0),
        _ => Rc::new(Pow(m0, n0)),
    }
}

fn ln(n: E) -> E {
    match *n {
        Val(1) => val(0),
        _ => Rc::new(Ln(n)),
    }
}

fn d(x: &str, e: &E) -> E {
    match &**e {
        Val(_) => val(0),
        Var(y) => val(if x == y { 1 } else { 0 }),
        Add(f, g) => add(d(x, f), d(x, g)),
        Mul(f, g) => add(mul(f.clone(), d(x, g)), mul(g.clone(), d(x, f))),
        Pow(f, g) => mul(
            powr(f.clone(), g.clone()),
            add(
                mul(mul(g.clone(), d(x, f)), powr(f.clone(), val(-1))),
                mul(ln(f.clone()), d(x, g)),
            ),
        ),
        Ln(f) => mul(d(x, f), powr(f.clone(), val(-1))),
    }
}

fn count(e: &Expr) -> i64 {
    match e {
        Val(_) | Var(_) => 1,
        Add(f, g) | Mul(f, g) | Pow(f, g) => count(f) + count(g),
        Ln(f) => count(f),
    }
}

fn main() {
    let n: i64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(10);
    let mut e = powr(Rc::new(Var("x".to_string())), Rc::new(Var("x".to_string())));
    for i in 0..n {
        e = d("x", &e);
        println!("{} count: {}", i + 1, count(&e));
    }
    println!("done");
}
