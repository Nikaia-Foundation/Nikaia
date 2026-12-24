// rbtree-ck in tuned Rust: the persistent red-black tree with every fifth
// version kept. Nodes are `Rc`, so a kept tree shares its nodes with the next
// one; an insert rebuilds a node in place where its count is one
// (`Rc::try_unwrap`) and copies only that node where it is shared, as Koka
// and Lean do.
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
enum Color {
    Red,
    Black,
}

#[derive(Clone)]
struct Node {
    color: Color,
    left: Tree,
    key: i64,
    val: bool,
    right: Tree,
}

type Tree = Option<Rc<Node>>;

fn node(color: Color, left: Tree, key: i64, val: bool, right: Tree) -> Tree {
    Some(Rc::new(Node {
        color,
        left,
        key,
        val,
        right,
    }))
}

fn own(t: Rc<Node>) -> Node {
    Rc::try_unwrap(t).unwrap_or_else(|rc| (*rc).clone())
}

fn is_red(t: &Tree) -> bool {
    matches!(t, Some(n) if n.color == Color::Red)
}

fn balance_left(l: Tree, k: i64, v: bool, r: Tree) -> Tree {
    let l = own(l.unwrap());
    if is_red(&l.left) {
        let ll = own(l.left.unwrap());
        return node(
            Color::Red,
            node(Color::Black, ll.left, ll.key, ll.val, ll.right),
            l.key,
            l.val,
            node(Color::Black, l.right, k, v, r),
        );
    }
    if is_red(&l.right) {
        let lr = own(l.right.unwrap());
        return node(
            Color::Red,
            node(Color::Black, l.left, l.key, l.val, lr.left),
            lr.key,
            lr.val,
            node(Color::Black, lr.right, k, v, r),
        );
    }
    node(
        Color::Black,
        node(Color::Red, l.left, l.key, l.val, l.right),
        k,
        v,
        r,
    )
}

fn balance_right(l: Tree, k: i64, v: bool, r: Tree) -> Tree {
    let r = own(r.unwrap());
    if is_red(&r.left) {
        let rl = own(r.left.unwrap());
        return node(
            Color::Red,
            node(Color::Black, l, k, v, rl.left),
            rl.key,
            rl.val,
            node(Color::Black, rl.right, r.key, r.val, r.right),
        );
    }
    if is_red(&r.right) {
        let rr = own(r.right.unwrap());
        return node(
            Color::Red,
            node(Color::Black, l, k, v, r.left),
            r.key,
            r.val,
            node(Color::Black, rr.left, rr.key, rr.val, rr.right),
        );
    }
    node(
        Color::Black,
        l,
        k,
        v,
        node(Color::Red, r.left, r.key, r.val, r.right),
    )
}

fn ins(t: Tree, k: i64, v: bool) -> Tree {
    let Some(rc) = t else {
        return node(Color::Red, None, k, v, None);
    };
    let mut n = own(rc);
    if n.color == Color::Red {
        if k < n.key {
            n.left = ins(n.left.take(), k, v);
        } else if k > n.key {
            n.right = ins(n.right.take(), k, v);
        } else {
            n.key = k;
            n.val = v;
        }
        return Some(Rc::new(n));
    }
    if k < n.key {
        if is_red(&n.left) {
            return balance_left(ins(n.left.take(), k, v), n.key, n.val, n.right);
        }
        n.left = ins(n.left.take(), k, v);
    } else if k > n.key {
        if is_red(&n.right) {
            return balance_right(n.left, n.key, n.val, ins(n.right.take(), k, v));
        }
        n.right = ins(n.right.take(), k, v);
    } else {
        n.key = k;
        n.val = v;
    }
    Some(Rc::new(n))
}

fn insert(t: Tree, k: i64, v: bool) -> Tree {
    let t = ins(t, k, v);
    let mut n = own(t.unwrap());
    n.color = Color::Black;
    Some(Rc::new(n))
}

fn count_true(t: &Tree, acc: i64) -> i64 {
    match t {
        Some(n) => count_true(&n.right, count_true(&n.left, acc) + n.val as i64),
        None => acc,
    }
}

fn main() {
    let n: i64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(20000);
    let mut kept: Vec<Tree> = Vec::new();
    let mut t: Tree = None;
    let mut i = n;
    while i > 0 {
        t = insert(t, i, i % 10 == 0);
        if i % 5 == 0 {
            kept.push(t.clone());
        }
        i -= 1;
    }
    println!("{}", count_true(&t, 0));
    std::hint::black_box(&kept);
}
