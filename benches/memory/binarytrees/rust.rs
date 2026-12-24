// binary-trees, sequential: each node its own `Box`, as `main.nika`, so that
// the allocator calls compare one for one.
enum Tree {
    Leaf,
    Node(Box<Tree>, Box<Tree>),
}

fn bottom_up(depth: i64) -> Tree {
    if depth == 0 {
        return Tree::Leaf;
    }
    Tree::Node(
        Box::new(bottom_up(depth - 1)),
        Box::new(bottom_up(depth - 1)),
    )
}

fn check(tree: &Tree) -> i64 {
    match tree {
        Tree::Leaf => 1,
        Tree::Node(l, r) => 1 + check(l) + check(r),
    }
}

fn main() {
    let n: i64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(10);
    let min_depth = 4;
    let max_depth = n.max(min_depth + 2);
    let stretch = max_depth + 1;
    println!(
        "stretch tree of depth {}\t check: {}",
        stretch,
        check(&bottom_up(stretch))
    );
    let long_lived = bottom_up(max_depth);
    let mut depth = min_depth;
    while depth <= max_depth {
        let iterations = 1i64 << (max_depth - depth + min_depth);
        let mut sum = 0;
        for _ in 0..iterations {
            sum += check(&bottom_up(depth));
        }
        println!("{}\t trees of depth {}\t check: {}", iterations, depth, sum);
        depth += 2;
    }
    println!(
        "long lived tree of depth {}\t check: {}",
        max_depth,
        check(&long_lived)
    );
}
