// `binary-trees` in Rust as a library (#4750): the trees of the game's
// fastest Rust entry (`benches/game/binary-trees/rust-5.rs`), each in a
// bumpalo arena freed whole, without rayon, since wasm32-unknown-unknown has
// no threads.
include!("../abi.rs");
include!("../lines.rs");

use bumpalo::Bump;

struct Tree<'a> {
    left: Option<&'a Tree<'a>>,
    right: Option<&'a Tree<'a>>,
}

fn check(tree: &Tree) -> i64 {
    if let (Some(left), Some(right)) = (tree.left, tree.right) {
        1 + check(right) + check(left)
    } else {
        1
    }
}

fn bottom_up<'r>(arena: &'r Bump, depth: i64) -> &'r Tree<'r> {
    let tree = arena.alloc(Tree {
        left: None,
        right: None,
    });
    if depth > 0 {
        tree.right = Some(bottom_up(arena, depth - 1));
        tree.left = Some(bottom_up(arena, depth - 1));
    }
    tree
}

fn short(depth: i64) -> i64 {
    let arena = Bump::new();
    check(bottom_up(&arena, depth))
}

fn long(depth: i64, inner: impl FnOnce()) -> i64 {
    let arena = Bump::new();
    let tree = bottom_up(&arena, depth);
    inner();
    check(tree)
}
