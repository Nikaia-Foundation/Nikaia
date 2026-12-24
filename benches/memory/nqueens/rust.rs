// nqueens: a partial solution is shared by the solutions that extend it
// (`Rc`), where `main.nika` copies it (`.clone()` is deep, ADR-005 §3).
use std::rc::Rc;

enum List {
    Nil,
    Cons(i64, Rc<List>),
}

fn safe(queen: i64, mut diag: i64, mut xs: &List) -> bool {
    while let List::Cons(q, qs) = xs {
        if queen == *q || queen == q + diag || queen == q - diag {
            return false;
        }
        diag += 1;
        xs = qs;
    }
    true
}

fn find_solutions(n: i64, queen: i64) -> Vec<Rc<List>> {
    if queen == 0 {
        return vec![Rc::new(List::Nil)];
    }
    let mut out = Vec::new();
    for xs in find_solutions(n, queen - 1) {
        let mut q = n;
        while q > 0 {
            if safe(q, 1, &xs) {
                out.push(Rc::new(List::Cons(q, xs.clone())));
            }
            q -= 1;
        }
    }
    out
}

fn main() {
    let n: i64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(13);
    println!("{}", find_solutions(n, n).len());
}
