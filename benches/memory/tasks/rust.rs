//! `tasks` in tuned Rust: the same 64 parts as `main.nika`, each on a thread
//! of a scope that borrows the table of names. A part reserves its list of
//! labels at its length and writes each label into a string of its own.

use std::fmt::Write;

fn next(state: u64) -> u64 {
    let mut z = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn part(k: u64, each: usize, names: &[String]) -> usize {
    let mut labels: Vec<String> = Vec::with_capacity(each);
    let mut state = k;
    for i in 0..each {
        state = next(state);
        let name = &names[(state % 1000) as usize];
        let mut label = String::with_capacity(name.len() + 8);
        let _ = write!(label, "{name}-{i}");
        labels.push(label);
    }
    labels.iter().map(String::len).sum()
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(1_000_000);
    let names: Vec<String> = (0..1000).map(|i| format!("name{i}")).collect();
    let each = n / 64;
    let sizes: Vec<usize> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..64u64)
            .map(|k| {
                let names = &names;
                s.spawn(move || part(k, each, names))
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let total: usize = sizes.iter().sum();
    println!("{} parts, {total} bytes", sizes.len());
}
