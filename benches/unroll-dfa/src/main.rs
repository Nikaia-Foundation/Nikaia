//! Issue #2535: one DFA three ways, counted with callgrind before the
//! `@unroll` lowering of ADR-specialization-1 is shaped.
//!
//! The pattern is `[0-9]{4}-[0-9]{2}-[0-9]{2}`, searched unanchored in each
//! line, stopping at the first match (an `is_match` that also gives the end).
//! Its DFA has eleven states over three byte classes (digit, `-`, other);
//! state `k` has matched `k` symbols of the pattern, state 10 is the match.
//!
//! * `chain`: the form the `@unroll` lowering would emit, a loop over the
//!   bytes with an `if s == k` chain, one arm per state, each arm's
//!   transitions decided while building (comparisons on the byte);
//! * `table`: the same DFA as a 256-wide table per state, `s = T[s][b]`;
//! * `automata`: `regex-automata`'s dense DFA of the same pattern.
//!
//! `unroll-dfa PROGRAM LINES` prints `matched M scanned B`: the lines with a
//! date and the bytes read up to each line's first match (its whole length
//! without one). Every program must print the same line.

use regex_automata::dfa::{Automaton, StartKind, dense};
use regex_automata::{Input, util::syntax};

const PATTERN: &str = "[0-9]{4}-[0-9]{2}-[0-9]{2}";
const MATCH: u8 = 10;

/// The transitions: `NEXT[state][class]`, classes digit, `-`, other.
const NEXT: [[u8; 3]; 11] = [
    [1, 0, 0],
    [2, 0, 0],
    [3, 0, 0],
    [4, 0, 0],
    [4, 5, 0],
    [6, 0, 0],
    [7, 0, 0],
    [3, 8, 0],
    [9, 0, 0],
    [10, 0, 0],
    [10, 10, 10],
];

/// The unrolled form: one `if s == k` arm per state, in state order, each
/// arm's byte tests written out as the lowering would after deciding
/// `NEXT[k]` while building.
#[inline(never)]
fn chain(line: &[u8]) -> Option<usize> {
    let mut s: u8 = 0;
    for (i, &b) in line.iter().enumerate() {
        if s == 0 {
            if b.is_ascii_digit() { s = 1 } else { s = 0 }
        } else if s == 1 {
            if b.is_ascii_digit() { s = 2 } else { s = 0 }
        } else if s == 2 {
            if b.is_ascii_digit() { s = 3 } else { s = 0 }
        } else if s == 3 {
            if b.is_ascii_digit() { s = 4 } else { s = 0 }
        } else if s == 4 {
            if b.is_ascii_digit() {
                s = 4
            } else if b == b'-' {
                s = 5
            } else {
                s = 0
            }
        } else if s == 5 {
            if b.is_ascii_digit() { s = 6 } else { s = 0 }
        } else if s == 6 {
            if b.is_ascii_digit() { s = 7 } else { s = 0 }
        } else if s == 7 {
            if b.is_ascii_digit() {
                s = 3
            } else if b == b'-' {
                s = 8
            } else {
                s = 0
            }
        } else if s == 8 {
            if b.is_ascii_digit() { s = 9 } else { s = 0 }
        } else if s == 9 {
            if b.is_ascii_digit() { s = 10 } else { s = 0 }
        }
        if s == MATCH {
            return Some(i + 1);
        }
    }
    None
}

type Table = [[u8; 256]; 11];

fn table_of() -> Box<Table> {
    let mut t = Box::new([[0u8; 256]; 11]);
    for (s, row) in t.iter_mut().enumerate() {
        for (b, next) in row.iter_mut().enumerate() {
            let class = match b as u8 {
                b'0'..=b'9' => 0,
                b'-' => 1,
                _ => 2,
            };
            *next = NEXT[s][class];
        }
    }
    t
}

/// The table loop over the same DFA.
#[inline(never)]
fn table(t: &Table, line: &[u8]) -> Option<usize> {
    let mut s: u8 = 0;
    for (i, &b) in line.iter().enumerate() {
        s = t[s as usize][b as usize];
        if s == MATCH {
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

/// The input: lines of 64 to 191 bytes, three fifths digits, one in seven a
/// `-`, the rest letters, from splitmix64, so roughly one line in twenty
/// holds a date.
fn lines(count: usize) -> Vec<Vec<u8>> {
    let mut x: u64 = 0x2535;
    let mut next = move || {
        x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: unroll-dfa chain|table|automata LINES");
        std::process::exit(2)
    }
    let count: usize = args[2].parse().expect("LINES is a number");
    let input = lines(count);
    let ends: Vec<Option<usize>> = match args[1].as_str() {
        "chain" => input.iter().map(|l| chain(l)).collect(),
        "table" => {
            let t = table_of();
            input.iter().map(|l| table(&t, l)).collect()
        }
        "automata" => {
            let dfa = dense::Builder::new()
                .syntax(syntax::Config::new().unicode(false).utf8(false))
                .configure(dense::Config::new().start_kind(StartKind::Unanchored))
                .build(PATTERN)
                .expect("the pattern builds");
            input.iter().map(|l| automata(&dfa, l)).collect()
        }
        other => {
            eprintln!("unroll-dfa: no program `{other}`");
            std::process::exit(2)
        }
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
