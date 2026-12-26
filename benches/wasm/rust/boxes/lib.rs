// `binary-trees` in Rust with a `Box` per node (#4750): the Nikaia program's
// own algorithm over the target's system allocator, the control that says
// what of a difference is the allocator's (docs/measuring.md).
include!("../abi.rs");
include!("../lines.rs");

enum Tree {
    Leaf,
    Node(Box<Tree>, Box<Tree>),
}

fn bottom_up(depth: i64) -> Tree {
    if depth == 0 {
        return Tree::Leaf;
    }
    Tree::Node(Box::new(bottom_up(depth - 1)), Box::new(bottom_up(depth - 1)))
}

fn check(tree: &Tree) -> i64 {
    match tree {
        Tree::Leaf => 1,
        Tree::Node(left, right) => 1 + check(left) + check(right),
    }
}

fn short(depth: i64) -> i64 {
    check(&bottom_up(depth))
}

fn long(depth: i64, inner: impl FnOnce()) -> i64 {
    let tree = bottom_up(depth);
    inner();
    check(&tree)
}
