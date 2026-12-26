// The game's lines for the largest depth `n`, and the handle around them, for
// `trees` and `boxes`: each gives `short(depth)`, the nodes of a tree built,
// counted and dropped, and `long(depth, inner)`, the nodes of a tree that
// lives while `inner` runs.
fn lines(n: i64) -> String {
    use std::fmt::Write;
    let min_depth = 4;
    let max_depth = n.max(min_depth + 2);
    let stretch = max_depth + 1;
    let mut out = String::new();
    let _ = writeln!(out, "stretch tree of depth {stretch}\t check: {}", short(stretch));
    let kept = long(max_depth, || {
        let mut depth = min_depth;
        while depth <= max_depth {
            let iterations = 1i64 << (max_depth - depth + min_depth);
            let sum: i64 = (0..iterations).map(|_| short(depth)).sum();
            let _ = writeln!(out, "{iterations}\t trees of depth {depth}\t check: {sum}");
            depth += 2;
        }
    });
    let _ = writeln!(out, "long lived tree of depth {max_depth}\t check: {kept}");
    out
}

pub struct Bench {
    depth: i64,
}

impl Bench {
    fn new() -> Bench {
        Bench { depth: 0 }
    }

    fn feed(&mut self, chunk: &[u8]) {
        for b in chunk.iter().filter(|b| b.is_ascii_digit()) {
            self.depth = self.depth * 10 + i64::from(b - b'0');
        }
    }

    fn report(&mut self) -> String {
        lines(self.depth)
    }
}
