//! `wordfreq` in tuned Rust: the same words and counts as `main.nika`, with
//! std's `HashMap` (keyed SipHash, as Nikaia's `Keyed`). One buffer is
//! written again for every word; a word is copied into a `String` of its own
//! only when it is new.
use std::collections::HashMap;
use std::fmt::Write;

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn main() {
    let n: i64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(1_000_000);
    let mut counts: HashMap<String, i64> = HashMap::new();
    let mut state: u64 = 7;
    let mut word = String::with_capacity(16);
    for _ in 0..n {
        word.clear();
        write!(word, "w{}", next(&mut state) % 50_000).unwrap();
        match counts.get_mut(word.as_str()) {
            Some(c) => *c += 1,
            None => {
                counts.insert(word.clone(), 1);
            }
        }
    }
    let mut most = 0;
    let mut bytes = 0;
    for (w, c) in &counts {
        most = most.max(*c);
        bytes += w.len();
    }
    println!("{} words, most {}, {} bytes", counts.len(), most, bytes);
}
