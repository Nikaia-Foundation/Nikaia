//! Writes each pattern of `src/patterns.rs` as code (#4077): the DFA
//! `regex-automata` builds for it, minimised, turned into the forms the
//! `@unroll` lowering could emit. `$OUT_DIR/automata.rs` holds one module per
//! pattern:
//!
//! * `TABLE`: the 256-wide table per state, the last state the match;
//! * `chain`: a loop over the bytes, an `if s == k` chain, one arm per state,
//!   each arm's transitions written out as byte-range tests (#2535's form);
//! * `matched`: the same arms under `match s`;
//! * `loops`: the re2c shape, one inner loop per state that stays in it while
//!   the byte keeps it there, so the dispatch runs once per state change;
//! * `skip`: `loops` where a state keeps most bytes: its exit bytes found
//!   with `memchr` (at most three) or a 16-byte SSE2 range scan (at most three
//!   ranges), the `ByteSet` skip ADR-regex-v2 D6 S2 names.
//!
//! The search reports the end of the first match (`earliest`), as
//! `regex-automata` does: state `s` after `i` bytes accepts when the match
//! ends there.

use regex_automata::dfa::{Automaton, StartKind, dense};
use regex_automata::util::primitives::StateID;
use regex_automata::{Anchored, Input, util::syntax};
use std::collections::HashMap;
use std::fmt::Write as _;

include!("src/patterns.rs");

/// A DFA over bytes: `next[s][b]`, state 0 the start, the last state the
/// match (which stays there).
struct Dfa {
    next: Vec<[usize; 256]>,
}

impl Dfa {
    fn accept(&self) -> usize {
        self.next.len() - 1
    }
}

fn dfa_of(pattern: &str) -> Dfa {
    let dfa = dense::Builder::new()
        .syntax(syntax::Config::new().unicode(false).utf8(false))
        .configure(
            dense::Config::new()
                .start_kind(StartKind::Unanchored)
                .minimize(true),
        )
        .build(pattern)
        .expect("the pattern builds");
    let start = dfa
        .start_state_forward(&Input::new(&b""[..]).anchored(Anchored::No))
        .expect("a start state");
    let accepting = |id: StateID| dfa.is_match_state(dfa.next_eoi_state(id));
    // breadth first from the start; accepting states end the search, so all
    // of them become the one match state
    let mut ids: HashMap<StateID, usize> = HashMap::new();
    let mut order = vec![start];
    ids.insert(start, 0);
    let mut raw: Vec<[Option<StateID>; 256]> = Vec::new();
    let mut k = 0;
    while k < order.len() {
        let id = order[k];
        k += 1;
        let mut row = [None; 256];
        for b in 0..=255u8 {
            let t = dfa.next_state(id, b);
            assert!(!dfa.is_dead_state(t) && !dfa.is_quit_state(t));
            assert!(!dfa.is_match_state(t), "a match one byte late");
            if !accepting(t) && !ids.contains_key(&t) {
                ids.insert(t, order.len());
                order.push(t);
            }
            row[b as usize] = if accepting(t) { None } else { Some(t) };
        }
        raw.push(row);
    }
    let accept = order.len();
    let mut next: Vec<[usize; 256]> = raw
        .iter()
        .map(|row| row.map(|t| t.map_or(accept, |t| ids[&t])))
        .collect();
    next.push([accept; 256]);
    minimise(next)
}

/// Moore's refinement: states with the same class of target on every byte
/// are one; then numbered breadth first from the start again.
fn minimise(next: Vec<[usize; 256]>) -> Dfa {
    let n = next.len();
    let mut class: Vec<usize> = (0..n).map(|s| usize::from(s == n - 1)).collect();
    loop {
        let mut keys: HashMap<Vec<usize>, usize> = HashMap::new();
        let mut fresh = vec![0; n];
        for s in 0..n {
            let mut key = vec![class[s]];
            key.extend(next[s].iter().map(|&t| class[t]));
            let size = keys.len();
            fresh[s] = *keys.entry(key).or_insert(size);
        }
        let before = class.iter().collect::<std::collections::HashSet<_>>().len();
        class = fresh;
        if keys.len() == before {
            break;
        }
    }
    // renumber: breadth first, the match class last
    let accept_class = class[n - 1];
    let mut id: HashMap<usize, usize> = HashMap::new();
    let mut order = vec![0usize];
    id.insert(class[0], 0);
    let mut k = 0;
    while k < order.len() {
        let s = order[k];
        k += 1;
        for &t in next[s].iter() {
            let c = class[t];
            if c != accept_class && !id.contains_key(&c) {
                id.insert(c, order.len());
                order.push(t);
            }
        }
    }
    let accept = order.len();
    let mut out: Vec<[usize; 256]> = order
        .iter()
        .map(|&s| {
            next[s].map(|t| {
                if class[t] == accept_class {
                    accept
                } else {
                    id[&class[t]]
                }
            })
        })
        .collect();
    out.push([accept; 256]);
    Dfa { next: out }
}

/// `lo..=hi | b | ...` for a sorted set of bytes.
fn ranges(bytes: &[u8]) -> Vec<(u8, u8)> {
    let mut out: Vec<(u8, u8)> = Vec::new();
    for &b in bytes {
        match out.last_mut() {
            Some((_, hi)) if *hi as u16 + 1 == b as u16 => *hi = b,
            _ => out.push((b, b)),
        }
    }
    out
}

fn pattern_of(bytes: &[u8]) -> String {
    ranges(bytes)
        .iter()
        .map(|&(lo, hi)| {
            if lo == hi {
                format!("{lo}")
            } else {
                format!("{lo}..={hi}")
            }
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// The transitions of state `s` on the bytes in `among`, grouped by target,
/// the largest group first.
fn groups(dfa: &Dfa, s: usize, among: &[u8]) -> Vec<(usize, Vec<u8>)> {
    let mut by: Vec<(usize, Vec<u8>)> = Vec::new();
    for &b in among {
        let t = dfa.next[s][b as usize];
        match by.iter_mut().find(|(x, _)| *x == t) {
            Some((_, v)) => v.push(b),
            None => by.push((t, vec![b])),
        }
    }
    by.sort_by_key(|(t, v)| (std::cmp::Reverse(v.len()), *t));
    by
}

/// `s = ...` for the bytes in `among`: a range test per target, the largest
/// group the `else`, as the lowering would write it after deciding the arm.
fn assign(dfa: &Dfa, s: usize, among: &[u8]) -> String {
    let by = groups(dfa, s, among);
    let (default, _) = by[0];
    let mut code = String::new();
    for (t, bytes) in &by[1..] {
        write!(
            code,
            "if matches!(b, {}) {{ s = {t} }} else ",
            pattern_of(bytes)
        )
        .unwrap();
    }
    if by.len() == 1 {
        write!(code, "s = {default};").unwrap();
    } else {
        write!(code, "{{ s = {default} }}").unwrap();
    }
    code
}

fn all() -> Vec<u8> {
    (0..=255).collect()
}

fn self_and_exits(dfa: &Dfa, s: usize) -> (Vec<u8>, Vec<u8>) {
    all()
        .into_iter()
        .partition(|&b| dfa.next[s][b as usize] == s)
}

/// The test that keeps state `s`: on its own bytes or not on its exits,
/// whichever has fewer ranges.
fn stays(own: &[u8], exits: &[u8]) -> String {
    if ranges(own).len() <= ranges(exits).len() {
        format!("matches!(b, {})", pattern_of(own))
    } else {
        format!("!matches!(b, {})", pattern_of(exits))
    }
}

/// One state of `loops` / `skip`: consume bytes until one leaves the state.
fn state_loop(dfa: &Dfa, s: usize, skip: bool) -> String {
    let (own, exits) = self_and_exits(dfa, s);
    let mut code = String::new();
    if own.is_empty() {
        write!(
            code,
            "{{ if i == n {{ return None }} let b = line[i]; i += 1; {} }}",
            assign(dfa, s, &all())
        )
        .unwrap();
        return code;
    }
    let skipping = skip && own.len() >= 128;
    let exit_ranges = ranges(&exits);
    if skipping && exits.len() <= 3 {
        let found = match exits.len() {
            1 => format!("memchr::memchr({}, &line[i..])", exits[0]),
            2 => format!("memchr::memchr2({}, {}, &line[i..])", exits[0], exits[1]),
            _ => format!(
                "memchr::memchr3({}, {}, {}, &line[i..])",
                exits[0], exits[1], exits[2]
            ),
        };
        write!(
            code,
            "{{ match {found} {{ None => return None, Some(k) => i += k }} let b = line[i]; i += 1; {} }}",
            assign(dfa, s, &exits)
        )
        .unwrap();
    } else if skipping && exit_ranges.len() <= 3 {
        let list = exit_ranges
            .iter()
            .map(|(lo, hi)| format!("({lo}, {hi})"))
            .collect::<Vec<_>>()
            .join(", ");
        write!(
            code,
            "{{ i = super::scan(line, i, [{list}]); if i == n {{ return None }} let b = line[i]; i += 1; {} }}",
            assign(dfa, s, &exits)
        )
        .unwrap();
    } else {
        write!(
            code,
            "loop {{ if i == n {{ return None }} let b = line[i]; i += 1; if {} {{ continue }} {} break }}",
            stays(&own, &exits),
            assign(dfa, s, &exits)
        )
        .unwrap();
    }
    code
}

fn module(name: &str, dfa: &Dfa) -> String {
    let n = dfa.next.len();
    assert!(n <= 256, "{name}: {n} states do not fit a u8");
    let accept = dfa.accept();
    let mut m = String::new();
    writeln!(
        m,
        "#[allow(unused_variables, clippy::all)]\npub mod p_{name} {{"
    )
    .unwrap();
    writeln!(m, "pub const STATES: usize = {n};").unwrap();
    writeln!(m, "pub const MATCH: u8 = {accept};").unwrap();
    writeln!(m, "pub static TABLE: [[u8; 256]; {n}] = [").unwrap();
    for row in &dfa.next {
        let cells: Vec<String> = row.iter().map(|t| t.to_string()).collect();
        writeln!(m, "[{}],", cells.join(",")).unwrap();
    }
    writeln!(m, "];").unwrap();
    // chain and match
    for (f, chain) in [("chain", true), ("matched", false)] {
        writeln!(
            m,
            "#[inline(never)] pub fn {f}(line: &[u8]) -> Option<usize> {{"
        )
        .unwrap();
        writeln!(m, "let mut s: u8 = 0;").unwrap();
        writeln!(m, "for (i, &b) in line.iter().enumerate() {{").unwrap();
        if !chain {
            writeln!(m, "match s {{").unwrap();
        }
        for k in 0..accept {
            let a = assign(dfa, k, &all());
            if chain {
                writeln!(m, "if s == {k} {{ {a} }} else").unwrap();
            } else {
                writeln!(m, "{k} => {{ {a} }}").unwrap();
            }
        }
        writeln!(m, "{}", if chain { "{}" } else { "_ => {} }" }).unwrap();
        writeln!(m, "if s == MATCH {{ return Some(i + 1) }} }} None }}").unwrap();
    }
    // loops and skip
    for (f, skip) in [("loops", false), ("skip", true)] {
        writeln!(
            m,
            "#[inline(never)] pub fn {f}(line: &[u8]) -> Option<usize> {{"
        )
        .unwrap();
        writeln!(m, "let n = line.len(); let mut i = 0; let mut s: u8 = 0;").unwrap();
        writeln!(m, "loop {{ match s {{").unwrap();
        for k in 0..accept {
            writeln!(m, "{k} => {}", state_loop(dfa, k, skip)).unwrap();
        }
        writeln!(m, "_ => {{}} }}").unwrap();
        writeln!(m, "if s == MATCH {{ return Some(i) }} }} }}").unwrap();
    }
    writeln!(m, "}}").unwrap();
    m
}

fn main() {
    println!("cargo::rerun-if-changed=src/patterns.rs");
    println!("cargo::rerun-if-changed=build.rs");
    let mut out = String::new();
    let mut list = String::from("pub static ALL: &[Pattern] = &[\n");
    for &(name, pattern, sample) in PATTERNS {
        let dfa = dfa_of(pattern);
        out.push_str(&module(name, &dfa));
        writeln!(
            list,
            "Pattern {{ name: {name:?}, pattern: {pattern:?}, sample: {sample:?}, table: &p_{name}::TABLE, \
             chain: p_{name}::chain, matched: p_{name}::matched, loops: p_{name}::loops, skip: p_{name}::skip }},"
        )
        .unwrap();
    }
    list.push_str("];\n");
    out.push_str(&list);
    let dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    std::fs::write(format!("{dir}/automata.rs"), out).expect("write automata.rs");
}
