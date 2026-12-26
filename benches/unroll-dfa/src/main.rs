//! Issues #2535 and #4077: a DFA as code against a table loop and
//! `regex-automata`, counted with callgrind before the `@unroll` lowering of
//! ADR-specialization-1 is shaped.
//!
//! `build.rs` writes every pattern of `src/patterns.rs` as code (`chain`,
//! `matched`, `loops`, `skip`, see there) and as a 256-wide table; this file
//! adds the table loop, `regex-automata`'s dense DFA with and without its
//! state acceleration, and the inputs.
//!
//! `unroll-dfa PATTERN INPUT PROGRAM LINES` prints `matched M scanned B`: the
//! lines with a match and the bytes read up to each line's first match (its
//! whole length without one). Every program must print the same line.
//! `unroll-dfa states` prints each pattern's name and number of states.

use regex_automata::dfa::{Automaton, StartKind, dense};
use regex_automata::{Input, util::syntax};

include!(concat!(env!("OUT_DIR"), "/automata.rs"));

type Search = fn(&[u8]) -> Option<usize>;

pub struct Pattern {
    name: &'static str,
    pattern: &'static str,
    sample: &'static str,
    table: &'static [[u8; 256]],
    chain: Search,
    matched: Search,
    loops: Search,
    skip: Search,
}

/// The first index from `i` whose byte lies in one of `ranges`, else the
/// line's length: 16 bytes at a time with SSE2 (`x - lo <= hi - lo`,
/// unsigned), the rest byte by byte. The `ByteSet` skip of ADR-regex-v2 D6 S2.
#[inline(always)]
fn scan<const K: usize>(line: &[u8], mut i: usize, ranges: [(u8, u8); K]) -> usize {
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::*;
        while i + 16 <= line.len() {
            // SAFETY: `i + 16 <= line.len()`, an unaligned load; SSE2 is in
            // the x86-64 baseline.
            let bits = unsafe {
                let x = _mm_loadu_si128(line.as_ptr().add(i) as *const __m128i);
                let mut hit = _mm_setzero_si128();
                for (lo, hi) in ranges {
                    let d = _mm_sub_epi8(x, _mm_set1_epi8(lo as i8));
                    let w = _mm_set1_epi8((hi - lo) as i8);
                    hit = _mm_or_si128(hit, _mm_cmpeq_epi8(_mm_min_epu8(d, w), d));
                }
                _mm_movemask_epi8(hit) as u32
            };
            if bits != 0 {
                return i + bits.trailing_zeros() as usize;
            }
            i += 16;
        }
    }
    while i < line.len() {
        let b = line[i];
        if ranges.iter().any(|&(lo, hi)| b.wrapping_sub(lo) <= hi - lo) {
            return i;
        }
        i += 1;
    }
    line.len()
}

/// The table loop: `s = T[s][b]`.
#[inline(never)]
fn table(t: &[[u8; 256]], line: &[u8]) -> Option<usize> {
    let accept = (t.len() - 1) as u8;
    let mut s: u8 = 0;
    for (i, &b) in line.iter().enumerate() {
        s = t[s as usize][b as usize];
        if s == accept {
            return Some(i + 1);
        }
    }
    None
}

#[inline(never)]
fn automata(dfa: &dense::DFA<Vec<u32>>, line: &[u8]) -> Option<usize> {
    let input = Input::new(line).earliest(true);
    dfa.try_search_fwd(&input)
        .expect("no quit bytes")
        .map(|m| m.offset())
}

fn splitmix(seed: u64) -> impl FnMut() -> u64 {
    let mut x = seed;
    move || {
        x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// `mix`, #2535's input: lines of 64 to 191 bytes, three fifths digits, one
/// in seven a `-`, the rest letters `a` to `i`, from splitmix64.
fn mix(count: usize) -> Vec<Vec<u8>> {
    let mut next = splitmix(0x2535);
    (0..count)
        .map(|_| {
            let len = 64 + (next() % 128) as usize;
            (0..len)
                .map(|_| {
                    let r = next() % 35;
                    match r {
                        0..=20 => b'0' + (r % 10) as u8,
                        21..=25 => b'-',
                        _ => b'a' + (r - 26) as u8,
                    }
                })
                .collect()
        })
        .collect()
}

/// `rare` and `near`: lines of 64 to 191 bytes of text (letters, spaces,
/// digits, punctuation) without the bytes that leave the start state, so
/// the automaton stays there; one line in 24 gets the pattern's sample.
/// `near` puts a proper prefix of the sample, ended by a `.` (which leaves
/// every pattern's automaton for its start), at about every sixth byte.
fn text(p: &Pattern, count: usize, near: bool) -> Vec<Vec<u8>> {
    let alphabet: Vec<u8> =
        b"abcdefghijklmnopqrstuvwxyz abcdefghijklmnopqrstuvwxyz  0123456789-@.,"
            .iter()
            .copied()
            .filter(|&b| p.table[0][b as usize] == 0)
            .collect();
    let sample = p.sample.as_bytes();
    let mut next = splitmix(0x4077);
    (0..count)
        .map(|_| {
            let len = 64 + (next() % 128) as usize;
            let mut line: Vec<u8> = Vec::with_capacity(len + sample.len());
            while line.len() < len {
                if near && next().is_multiple_of(6) {
                    let k = 1 + (next() % (sample.len() as u64 - 1)) as usize;
                    line.extend_from_slice(&sample[..k]);
                    line.push(b'.');
                }
                line.push(alphabet[(next() % alphabet.len() as u64) as usize]);
            }
            line.truncate(len);
            if next().is_multiple_of(24) && len > sample.len() {
                let at = (next() % (len - sample.len()) as u64) as usize;
                line[at..at + sample.len()].copy_from_slice(sample);
            }
            line
        })
        .collect()
}

fn dfa(p: &Pattern, accelerate: bool) -> dense::DFA<Vec<u32>> {
    dense::Builder::new()
        .syntax(syntax::Config::new().unicode(false).utf8(false))
        .configure(
            dense::Config::new()
                .start_kind(StartKind::Unanchored)
                .accelerate(accelerate),
        )
        .build(p.pattern)
        .expect("the pattern builds")
}

fn fail(message: &str) -> ! {
    eprintln!("unroll-dfa: {message}");
    std::process::exit(2)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && args[1] == "states" {
        for p in ALL {
            println!("{} {}", p.name, p.table.len());
        }
        return;
    }
    if args.len() != 5 {
        fail(
            "usage: unroll-dfa PATTERN mix|rare|near chain|matched|loops|skip|table|automata|noaccel LINES",
        )
    }
    let Some(p) = ALL.iter().find(|p| p.name == args[1]) else {
        fail(&format!("no pattern `{}`", args[1]))
    };
    let count: usize = args[4].parse().expect("LINES is a number");
    let input = match args[2].as_str() {
        "mix" => mix(count),
        "rare" => text(p, count, false),
        "near" => text(p, count, true),
        other => fail(&format!("no input `{other}`")),
    };
    let ends: Vec<Option<usize>> = match args[3].as_str() {
        "chain" => input.iter().map(|l| (p.chain)(l)).collect(),
        "matched" => input.iter().map(|l| (p.matched)(l)).collect(),
        "loops" => input.iter().map(|l| (p.loops)(l)).collect(),
        "skip" => input.iter().map(|l| (p.skip)(l)).collect(),
        "table" => input.iter().map(|l| table(p.table, l)).collect(),
        "automata" | "noaccel" => {
            let d = dfa(p, args[3] == "automata");
            input.iter().map(|l| automata(&d, l)).collect()
        }
        other => fail(&format!("no program `{other}`")),
    };
    let mut matched = 0;
    let mut scanned = 0;
    for (line, end) in input.iter().zip(&ends) {
        match end {
            Some(e) => {
                matched += 1;
                scanned += e;
            }
            None => scanned += line.len(),
        }
    }
    println!("matched {matched} scanned {scanned}");
}
