//! **The same tasks for every allocator**: many short tasks, each reading a
//! request and writing a response, as a server's are. Each binary includes
//! this file and differs from the others only in its `#[global_allocator]`,
//! so a count's difference is the allocator's.
//!
//! The arguments: the request count, then `long` (all requests one task, a
//! request one loop turn) and the kind of turn: `http` (default), `keep10` and
//! `keep50` (that share of a request's allocations outlives its turn, held for
//! 16 turns; long only), `spill` (a request that also allocates 1 000 small
//! strings and their 24 KB vector, more than a turn's region holds) and `tree`
//! (a complete binary tree of boxed nodes, depth 4, 6, ..., 16 in turn, built,
//! walked and dropped whole, as `benches/game/binary-trees`).

/// What a binary's allocator is told around each task, each loop turn, and
/// the allocations that outlive the turn.
pub trait Tasks {
    fn begin(&self);
    fn end(&self);
    fn turn_begin(&self) {}
    fn turn_end(&self) {}
    fn keep_begin(&self) {}
    fn keep_end(&self) {}
    /// Whether a value dropped now is freed whole with its region, so its
    /// drop need not walk it (option F's region; a bump block).
    fn whole(&self) -> bool {
        false
    }
}

/// One request: a request line, headers, a body.
fn request(n: u64) -> String {
    let mut text = format!("GET /items/{n}?page={} HTTP/1.1\r\n", n % 17);
    for (name, value) in [
        ("Host", "example.org"),
        ("User-Agent", "bench/1.0"),
        ("Accept", "application/json"),
        ("Accept-Language", "de, en;q=0.8"),
        ("Cookie", "session=4f2a9c; theme=dark"),
        ("X-Request-Id", "7d1e"),
    ] {
        text.push_str(name);
        text.push_str(": ");
        text.push_str(value);
        text.push_str("\r\n");
    }
    text.push_str("\r\n");
    text
}

/// Parse it into owned parts and answer it. The first `keep` headers'
/// strings, and the method with `keep_method`, are allocated as outliving the
/// turn and handed to `kept`.
fn answer(
    text: &str,
    keep: usize,
    keep_method: bool,
    kept: &mut Vec<String>,
    around: &dyn Tasks,
) -> String {
    let mut lines = text.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut parts = first.split(' ');
    let method = if keep_method {
        around.keep_begin();
        let method = parts.next().unwrap_or("").to_string();
        around.keep_end();
        method
    } else {
        parts.next().unwrap_or("").to_string()
    };
    let target = parts.next().unwrap_or("").to_string();
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(": ") {
            if headers.len() < keep {
                around.keep_begin();
                headers.push((name.to_ascii_lowercase(), value.to_string()));
                around.keep_end();
            } else {
                headers.push((name.to_ascii_lowercase(), value.to_string()));
            }
        }
    }
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    let segments: Vec<String> = path
        .split('/')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    let mut body = String::from("{\"method\":\"");
    body.push_str(&method);
    body.push_str("\",\"segments\":[");
    for (at, segment) in segments.iter().enumerate() {
        if at > 0 {
            body.push(',');
        }
        body.push('"');
        body.push_str(segment);
        body.push('"');
    }
    body.push_str("],\"query\":\"");
    body.push_str(query);
    body.push_str("\",\"headers\":");
    body.push_str(&headers.len().to_string());
    body.push('}');
    let mut response = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n", body.len());
    for (name, value) in &headers {
        if name == "x-request-id" {
            response.push_str("X-Request-Id: ");
            response.push_str(value);
            response.push_str("\r\n");
        }
    }
    response.push_str("\r\n");
    response.push_str(&body);
    if keep > 0 {
        for (name, value) in headers.drain(..keep) {
            kept.push(name);
            kept.push(value);
        }
    }
    if keep_method {
        kept.push(method);
    }
    response
}

/// A node of the tree turn.
struct Node {
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

fn tree(depth: u32) -> Box<Node> {
    if depth == 0 {
        Box::new(Node {
            left: None,
            right: None,
        })
    } else {
        Box::new(Node {
            left: Some(tree(depth - 1)),
            right: Some(tree(depth - 1)),
        })
    }
}

fn check(node: &Node) -> u64 {
    1 + node.left.as_deref().map_or(0, check) + node.right.as_deref().map_or(0, check)
}

/// Run `tasks` requests and print what they came to, the same bytes whatever
/// the allocator. Each request is a short task of its own, or, with `long`,
/// all of them are one long task (a connection loop, `main`) whose loop turns
/// free each request's memory and allocate the next's.
pub fn run(tasks: u64, around: &dyn Tasks) {
    let words: Vec<String> = std::env::args().skip(2).collect();
    let long = words.iter().any(|w| w == "long");
    let kind = words
        .iter()
        .find(|w| *w != "long")
        .map_or("http", String::as_str)
        .to_string();
    drop(words);
    let (keep, keep_method) = match kind.as_str() {
        "keep10" => (1, false),
        "keep50" => (5, true),
        _ => (0, false),
    };
    assert!(
        long || keep == 0,
        "values that outlive a turn need the long task"
    );
    let mut sum: u64 = 0;
    let mut bytes: u64 = 0;
    if long {
        around.begin();
    }
    // The values that outlive their turn, each held for 16 turns.
    let mut ring: Vec<Vec<String>> = if keep > 0 {
        (0..16).map(|_| Vec::with_capacity(11)).collect()
    } else {
        Vec::new()
    };
    let mut slot = Vec::new();
    for n in 0..tasks {
        if !long {
            around.begin();
        }
        around.turn_begin();
        if kind == "tree" {
            let depth = 4 + 2 * (n % 7) as u32;
            let root = tree(depth);
            let count = check(&root);
            if around.whole() {
                std::mem::forget(root);
            } else {
                drop(root);
            }
            bytes += count;
            sum = sum.wrapping_mul(31).wrapping_add(count);
        } else {
            let kept = if keep > 0 {
                let kept = &mut ring[(n % 16) as usize];
                kept.clear();
                kept
            } else {
                &mut slot
            };
            let response = answer(&request(n), keep, keep_method, kept, around);
            bytes += response.len() as u64;
            sum = response
                .bytes()
                .fold(sum, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u64));
            drop(response);
            if kind == "spill" {
                let extra: Vec<String> = (0..1000u64).map(|i| (n ^ i).to_string()).collect();
                sum = extra.iter().fold(sum, |acc, s| {
                    acc.wrapping_mul(31).wrapping_add(s.len() as u64)
                });
            }
        }
        around.turn_end();
        if !long {
            around.end();
        }
    }
    drop(ring);
    if long {
        around.end();
    }
    let unit = if kind == "tree" { "nodes" } else { "bytes" };
    println!("{tasks} tasks, {bytes} {unit}, checksum {sum:016x}");
}

/// The task count from the first argument.
pub fn tasks() -> u64 {
    std::env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(100_000)
}
