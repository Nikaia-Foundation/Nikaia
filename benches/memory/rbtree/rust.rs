// rbtree: the same balancing as `main.nika`, each node a `Box` that an insert
// changes in place: a rebuilt node takes the box of the node it replaces, and
// a child that stays keeps its box.
#[derive(Clone, Copy, PartialEq)]
enum Color {
    Red,
    Black,
}
use Color::*;

struct Node {
    color: Color,
    left: Tree,
    key: i64,
    val: bool,
    right: Tree,
}
type Tree = Option<Box<Node>>;

fn is_red(t: &Tree) -> bool {
    matches!(t, Some(n) if n.color == Red)
}

// `n` is the black parent whose left child was taken out and inserted into.
fn balance_left(l: Tree, mut n: Box<Node>) -> Tree {
    let mut lb = l?;
    if is_red(&lb.left) {
        let mut ll = lb.left.take().unwrap();
        ll.color = Black;
        n.left = lb.right.take();
        n.color = Black;
        lb.left = Some(ll);
        lb.right = Some(n);
        lb.color = Red;
        return Some(lb);
    }
    if is_red(&lb.right) {
        let mut rb = lb.right.take().unwrap();
        lb.right = rb.left.take();
        lb.color = Black;
        n.left = rb.right.take();
        n.color = Black;
        rb.left = Some(lb);
        rb.right = Some(n);
        rb.color = Red;
        return Some(rb);
    }
    lb.color = Red;
    n.left = Some(lb);
    n.color = Black;
    Some(n)
}

fn balance_right(mut n: Box<Node>, r: Tree) -> Tree {
    let mut rb = r?;
    if is_red(&rb.left) {
        let mut rl = rb.left.take().unwrap();
        n.right = rl.left.take();
        n.color = Black;
        rb.left = rl.right.take();
        rb.color = Black;
        rl.left = Some(n);
        rl.right = Some(rb);
        rl.color = Red;
        return Some(rl);
    }
    if is_red(&rb.right) {
        let mut rr = rb.right.take().unwrap();
        rr.color = Black;
        n.right = rb.left.take();
        n.color = Black;
        rb.left = Some(n);
        rb.right = Some(rr);
        rb.color = Red;
        return Some(rb);
    }
    rb.color = Red;
    n.right = Some(rb);
    n.color = Black;
    Some(n)
}

fn ins(t: Tree, k: i64, v: bool) -> Tree {
    let mut n = match t {
        None => {
            return Some(Box::new(Node {
                color: Red,
                left: None,
                key: k,
                val: v,
                right: None,
            }))
        }
        Some(n) => n,
    };
    if k < n.key {
        if n.color == Black && is_red(&n.left) {
            let l = ins(n.left.take(), k, v);
            return balance_left(l, n);
        }
        n.left = ins(n.left.take(), k, v);
    } else if k > n.key {
        if n.color == Black && is_red(&n.right) {
            let r = ins(n.right.take(), k, v);
            return balance_right(n, r);
        }
        n.right = ins(n.right.take(), k, v);
    } else {
        n.key = k;
        n.val = v;
    }
    Some(n)
}

fn insert(t: Tree, k: i64, v: bool) -> Tree {
    let mut t = ins(t, k, v);
    if let Some(n) = &mut t {
        n.color = Black;
    }
    t
}

fn count_true(t: &Tree, acc: i64) -> i64 {
    match t {
        Some(n) => {
            let left = count_true(&n.left, acc);
            count_true(&n.right, if n.val { left + 1 } else { left })
        }
        None => acc,
    }
}

fn main() {
    let n: i64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(4200000);
    let mut t: Tree = None;
    let mut i = n;
    while i > 0 {
        i -= 1;
        t = insert(t, i, i % 10 == 0);
    }
    println!("{}", count_true(&t, 0));
}
