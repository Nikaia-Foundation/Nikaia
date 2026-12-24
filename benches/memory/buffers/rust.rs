//! `buffers` in tuned Rust: the same rounds as `main.nika`. Both lists are
//! kept across rounds and cleared, so they grow to the largest round once and
//! are written again after that; the first is reserved at its size.

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn main() {
    let rounds: i64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(2000);
    let mut state: u64 = 11;
    let mut kept: usize = 0;
    let mut sum: u64 = 0;
    let mut all: Vec<u64> = Vec::new();
    let mut thirds: Vec<u64> = Vec::new();
    for _ in 0..rounds {
        let size = next(&mut state) % 65_536;
        all.clear();
        all.reserve(size as usize);
        for _ in 0..size {
            all.push(next(&mut state));
        }
        thirds.clear();
        thirds.extend(all.iter().copied().filter(|x| x % 3 == 0));
        kept += thirds.len();
        for &x in &thirds {
            sum ^= x;
        }
    }
    println!("{} kept, checksum {}", kept, sum);
}
