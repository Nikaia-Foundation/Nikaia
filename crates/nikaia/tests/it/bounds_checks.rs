//! **`--checks=proven-bounds-checks`** ([ADR-prover-checks-v2](../../../../docs/specification/adr/adr-prover-checks-v2.md)):
//! an index's check is dropped where it is proved inside, and only there.
//!
//! Every program here is lowered at each level, compiled and run, and prints
//! the same at all of them (D2). Where the proof would be wrong, the program
//! still stops at the index with the language's own message - the cases that
//! guard against a proof that says more than the code does. The programs are
//! compiled without `-O`, so a wrong proof that slipped through would stop at
//! `proven-index`'s debug assertion rather than read past the end.

use crate::common;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::process::Command;

use nikaia::testing::bounds::BoundsChecks;
use nikaia::testing::emit::{Build, emit_program};
use nikaia::testing::parser::parse_to_ast;

fn lowered(source: &str, level: BoundsChecks) -> String {
    let parsed = parse_to_ast(source).expect("the source parses");
    let how = Build {
        bounds: level,
        ..Build::default()
    };
    emit_program(&parsed, how).expect("it lowers").rust
}

/// How many reads and writes are written without their check.
fn unchecked(rust: &str) -> usize {
    rust.matches("nikaia_std::proven::read(").count()
        + rust.matches("nikaia_std::proven::write(").count()
}

/// The program at `level`: whether it ran to the end, what it printed, and
/// what it said on stderr.
fn run(purpose: &str, source: &str, level: BoundsChecks) -> (bool, String, String) {
    let rust = lowered(source, level);
    let dir = common::scratch_dir(&format!("bounds-{purpose}-{}", level.name()));
    let path = dir.join("program.rs");
    std::fs::write(&path, &rust).expect("write the Rust");
    let binary = dir.join("program");
    let compiled = common::compile(
        &path,
        &[
            "--crate-type",
            "bin",
            "-C",
            "overflow-checks=on",
            "-o",
            &binary.to_string_lossy(),
        ],
    );
    assert!(
        compiled.status.success(),
        "{purpose} did not compile at {level:?}:\n{}\n--- emitted ---\n{rust}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let out = Command::new(&binary).output().expect("run it");
    std::fs::remove_dir_all(&dir).ok();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_text(),
        String::from_utf8_lossy(&out.stderr).to_text(),
    )
}

const LEVELS: [BoundsChecks; 2] = [BoundsChecks::Kept, BoundsChecks::Removed];

/// The same output at every level.
fn prints(purpose: &str, source: &str, expected: &str) {
    for level in LEVELS {
        let (ok, out, err) = run(purpose, source, level);
        assert!(ok, "{purpose} failed at {level:?}:\n{err}");
        assert_eq!(out, expected, "{purpose} at {level:?}");
    }
}

/// At every level, the program stops at an index out of bounds, with the
/// language's message and not a debug assertion of a wrong proof.
fn stops_at_the_index(purpose: &str, source: &str) {
    for level in LEVELS {
        let (ok, _, err) = run(purpose, source, level);
        assert!(!ok, "{purpose} ran to the end at {level:?}");
        assert!(
            !err.contains("a proved index is outside"),
            "{purpose}: a check was dropped that did not hold at {level:?}:\n{err}"
        );
        assert!(err.contains("index"), "{purpose} at {level:?}:\n{err}");
    }
}

const OVER_ITS_LENGTH: &str = "\
fn total(xs: Vec[i64]) -> i64 {
    let mut sum = 0
    for i in 0..<xs.len() {
        sum += xs[i]
    }
    return sum
}

fn main() throws {
    println(f\"{total([1, 2, 3])}\")
}
";

/// D3: the loop over a list's own length, proved without a solver.
#[test]
fn a_loop_over_the_lists_own_length_is_proved() {
    assert_eq!(unchecked(&lowered(OVER_ITS_LENGTH, BoundsChecks::Kept)), 0);
    assert_eq!(
        unchecked(&lowered(OVER_ITS_LENGTH, BoundsChecks::Removed)),
        1
    );
    prints("over-its-length", OVER_ITS_LENGTH, "6\n");
}

/// A list that shrinks inside the loop: the range was read once, so the last
/// turns are outside. Neither level may drop the check.
#[test]
fn a_list_that_shrinks_in_the_loop_keeps_its_check() {
    let source = "\
fn main() throws {
    let mut xs = [1, 2, 3]
    let mut sum = 0
    for i in 0..<xs.len() {
        sum += xs[i]
        xs.pop()
    }
    println(f\"{sum}\")
}
";
    for level in LEVELS {
        assert_eq!(unchecked(&lowered(source, level)), 0, "{level:?}");
    }
    stops_at_the_index("shrinks", source);
}

/// D4: a guard that leaves is a fact for what follows it - `aggressive` only.
#[test]
fn a_guard_that_leaves_proves_the_index_after_it() {
    let source = "\
fn pick(xs: Vec[i64], i: i64) -> i64 {
    if i < 0 || i >= xs.len() {
        return 0
    }
    return xs[i]
}

fn main() throws {
    let xs = [10, 20, 30]
    println(f\"{pick(xs, 1)} {pick(xs, 3)} {pick(xs, 0 - 1)}\")
}
";
    assert_eq!(unchecked(&lowered(source, BoundsChecks::Kept)), 0);
    assert_eq!(unchecked(&lowered(source, BoundsChecks::Removed)), 1);
    prints("guard", source, "20 0 0\n");
}

/// **What `a || (b && c)` false says**: `a` false, and nothing of `b` alone.
/// Read as `b` it would prove `xs[i]` here, and the program would read past
/// the end; it stops instead.
#[test]
fn a_conjunction_denied_says_nothing_of_one_half() {
    let source = "\
fn pick(xs: Vec[i64], i: i64, j: i64, wide: bool) -> i64 {
    if j >= 1 || (i < xs.len() && wide) {
        return 0
    }
    return xs[i]
}

fn main() throws {
    let xs = [10, 20, 30]
    println(f\"{pick(xs, 5, 0, false)}\")
}
";
    for level in LEVELS {
        assert_eq!(unchecked(&lowered(source, level)), 0, "{level:?}");
    }
    stops_at_the_index("denied-conjunction", source);
}

/// The sparse-row merge of `benches/solver-kernels.nika`: two counters walk
/// two lists under a `while` whose condition, and the branch taken, say which
/// one is inside.
#[test]
fn a_merge_of_two_lists_is_proved_from_its_conditions() {
    let source = "\
fn merge(a: Vec[i64], b: Vec[i64], mut out: Vec[i64]) {
    let mut i = 0
    let mut j = 0
    while i < a.len() || j < b.len() {
        if j >= b.len() || (i < a.len() && a[i] < b[j]) {
            out.push(a[i])
            i += 1
        } else {
            out.push(b[j])
            j += 1
        }
    }
}

fn main() throws {
    let mut out: Vec[i64] = []
    merge([1, 4, 9], [2, 3, 10, 11], out)
    println(f\"{out.len()} {out[0]} {out[6]}\")
}
";
    let rust = lowered(source, BoundsChecks::Removed);
    // `a[i]` and `b[j]` in the condition, `a[i]` and `b[j]` in the branches.
    assert_eq!(unchecked(&rust), 4, "{rust}");
    prints("merge", source, "7 1 11\n");
}

/// The big-integer product: a list resized to the sum of two lengths, and
/// both loops over the factors' lengths, so `out[i + j]` is inside.
#[test]
fn a_list_resized_to_a_sum_of_lengths_is_proved_inside() {
    let source = "\
fn multiply(x: ref Vec[u32], y: ref Vec[u32], mut out: Vec[u32]) {
    out.resize(x.len() + y.len(), 0)
    for i in 0..<x.len() {
        let mut carry: u64 = 0
        let xi = x[i] as u64
        for j in 0..<y.len() {
            let t = xi * (y[j] as u64) + (out[i + j] as u64) + carry
            out[i + j] = t.truncating_u32()
            carry = t >> 32
        }
        out[i + y.len()] = carry.truncating_u32()
    }
}

fn main() throws {
    let x: Vec[u32] = [4294967295, 7]
    let y: Vec[u32] = [3, 1]
    let mut out: Vec[u32] = []
    multiply(x, y, out)
    println(f\"{out[0]} {out[1]} {out[2]} {out[3]}\")
}
";
    let rust = lowered(source, BoundsChecks::Removed);
    assert_eq!(unchecked(&rust), 5, "{rust}");
    prints("multiply", source, "4294967293 22 8 0\n");
}

/// A counter changed inside the loop loses what was known of it at the head,
/// so an index past a `+= 2` is not proved from the first turn's bound.
#[test]
fn a_counter_changed_in_the_body_is_not_trusted_past_the_change() {
    let source = "\
fn main() throws {
    let xs = [1, 2, 3]
    let mut i = 0
    let mut sum = 0
    while i < xs.len() {
        i += 2
        sum += xs[i]
    }
    println(f\"{sum}\")
}
";
    assert_eq!(unchecked(&lowered(source, BoundsChecks::Removed)), 0);
    stops_at_the_index("counter", source);
}

/// D15: the words are `remove` and `keep`, a later one wins, and the old
/// names and levels are refused with the words they now are.
#[test]
fn the_option_is_read_and_a_wrong_word_is_refused() {
    use nikaia::testing::project::{optimizations, proven_checks};
    let bounds = |words: &str| proven_checks(words).unwrap().0;
    // ADR-prover-checks-v2 D11: a name the words leave out is `remove`.
    assert_eq!(bounds(""), BoundsChecks::Removed);
    assert_eq!(
        proven_checks("proven-bounds-checks:keep").unwrap().1,
        nikaia::testing::bounds::OverflowChecks::Removed
    );
    assert_eq!(bounds("proven-bounds-checks:keep"), BoundsChecks::Kept);
    assert_eq!(bounds("proven-bounds-checks:remove"), BoundsChecks::Removed);
    assert_eq!(
        bounds("proven-bounds-checks:remove, proven-bounds-checks:keep"),
        BoundsChecks::Kept
    );
    let level = proven_checks("proven-bounds-checks:all").unwrap_err();
    assert!(level.to_text().contains("`remove` or `keep`"), "{level}");
    let old = proven_checks("proven-bounds-checks:off").unwrap_err();
    assert!(old.to_text().contains("now `keep`"), "{old}");
    let name = proven_checks("inline:aggressive").unwrap_err();
    assert!(name.to_text().contains("proven-bounds-checks"));
    assert!(name.to_text().contains("proven-overflow-checks"));
    let bare = proven_checks("proven-bounds-checks").unwrap_err();
    assert!(bare.to_text().contains("needs `remove` or `keep`"));
    let moved = optimizations("remove-bounds-checks:off").unwrap_err();
    assert!(
        moved.to_text().contains("proven-bounds-checks:keep"),
        "{moved}"
    );
}

/// D15 on the command line: `--checks` reaches the lowering, and a word
/// it does not know stops the build before anything is read.
#[test]
fn the_command_line_carries_the_option_to_the_lowering() {
    let dir = common::scratch_dir("bounds-cli");
    let file = dir.join("total.nika");
    std::fs::write(&file, OVER_ITS_LENGTH).expect("write the source");
    let lower = |flag: &str| {
        Command::new(env!("CARGO_BIN_EXE_nikaia"))
            .arg(flag)
            .arg("lower")
            .arg(&file)
            .current_dir(&dir)
            .output()
            .expect("run nikaia")
    };
    let done = lower("--checks=proven-bounds-checks:remove");
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    let rust = std::fs::read_to_string(dir.join("total.rs")).expect("the lowered file");
    assert_eq!(unchecked(&rust), 1, "{rust}");

    let refused = lower("--checks=proven-bounds-checks:everything");
    assert!(!refused.status.success());
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("`remove` or `keep`"),
        "{}",
        String::from_utf8_lossy(&refused.stderr)
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// **The value is written before the index is reached**: `xs[2] = …` with a
/// value that shrinks `xs` to two elements writes outside, though `xs` had
/// three when the statement began.
#[test]
fn a_value_that_shrinks_the_list_is_reached_before_the_write() {
    let source = "\
fn main() throws {
    let mut xs = [1, 2, 3]
    xs[2] = xs.pop() ?? 0
    println(f\"{xs.len()}\")
}
";
    for level in LEVELS {
        assert_eq!(unchecked(&lowered(source, level)), 0, "{level:?}");
    }
    stops_at_the_index("shrinking-value", source);
}

/// **A pattern hides an outer name**: what was known of the outer `i` says
/// nothing of the `i` an arm binds.
#[test]
fn a_name_a_pattern_binds_is_not_the_outer_one() {
    let source = "\
fn pick(xs: Vec[i64], k: i64) -> i64 {
    let i = 0
    if i < xs.len() {
        let picked = match k {
            0 => { 0 }
            i => { xs[i] }
        }
        return picked
    }
    return 0
}

fn main() throws {
    println(f\"{pick([1, 2], 7)}\")
}
";
    for level in LEVELS {
        assert_eq!(unchecked(&lowered(source, level)), 0, "{level:?}");
    }
    stops_at_the_index("pattern", source);
}

const BYTES_READ: &str = "\
fn ld(t: String, i: i64) -> u64 {
    let b = t.bytes
    if i >= 0 && i + 2 <= b.len() { return (b[i] as u64) | ((b[i + 1] as u64) << 8) }
    return 0
}

fn eight(t: String, i: i64) -> i64 {
    let b = t.bytes
    if i >= 0 && i + 8 <= b.len() { return b[i..<i + 8].len() }
    return 0
}

fn main() throws {
    println(f\"{ld(\"abc\", 1)} {ld(\"abc\", 2)} {eight(\"abcdefghij\", 2)} {eight(\"abc\", 0)}\")
}
";

/// #698: a `Bytes` read and a `Bytes` cut are proved as a list's read is
/// (ADR-320 D7, ADR-prover-walk-v1 D1), and written through `proven`.
#[test]
fn a_bytes_read_and_cut_under_a_guard_are_proved() {
    assert_eq!(unchecked(&lowered(BYTES_READ, BoundsChecks::Kept)), 0);
    let rust = lowered(BYTES_READ, BoundsChecks::Removed);
    assert_eq!(unchecked(&rust), 2, "{rust}");
    assert_eq!(
        rust.matches("nikaia_std::proven::cut(").count(),
        1,
        "{rust}"
    );
    prints("bytes-read", BYTES_READ, "25442 0 8 0\n");
}

/// #698: a `Bytes` read nothing guards keeps its check, and stops the program
/// at the index.
#[test]
fn an_unguarded_bytes_read_keeps_its_check() {
    let source = "\
fn at(t: String, i: i64) -> u8 {
    let b = t.bytes
    return b[i]
}

fn main() throws {
    println(f\"{at(\"abc\", 3)}\")
}
";
    let rust = lowered(source, BoundsChecks::Removed);
    assert_eq!(unchecked(&rust), 0, "{rust}");
    stops_at_the_index("bytes-unguarded", source);
}

const BYTES_WORD: &str = "\
fn word(t: String, i: i64) -> u64 {
    let b = t.bytes
    if i >= 0 && i + 8 <= b.len() { return b.u64_le(i) }
    return 0
}

fn half(t: String, i: i64) -> u32 {
    let b = t.bytes
    if i >= 0 && i + 4 <= b.len() { return b.u32_be(i) }
    return 0
}

fn main() throws {
    println(f\"{word(\"abcdefghij\", 2)} {word(\"abcdefghij\", 3)} {half(\"abcd\", 0)} {half(\"abcd\", 1)}\")
}
";

/// #709: a word read of a `Bytes` under the guard its cut needs is proved
/// (ADR-320 D12, ADR-prover-walk-v1 D1) and read through `proven::array`, without a
/// check; one ending exactly at the end is inside.
#[test]
fn a_bytes_word_under_a_guard_is_proved() {
    let kept = lowered(BYTES_WORD, BoundsChecks::Kept);
    assert_eq!(
        kept.matches("nikaia_std::proven::array").count(),
        0,
        "{kept}"
    );
    let rust = lowered(BYTES_WORD, BoundsChecks::Removed);
    assert_eq!(
        rust.matches("u64::from_le_bytes(*unsafe { nikaia_std::proven::array::<u8, 8>(")
            .count(),
        1,
        "{rust}"
    );
    assert_eq!(
        rust.matches("u32::from_be_bytes(*unsafe { nikaia_std::proven::array::<u8, 4>(")
            .count(),
        1,
        "{rust}"
    );
    assert!(
        !rust.contains(".u64_le(") && !rust.contains(".u32_be("),
        "{rust}"
    );
    prints(
        "bytes-word",
        BYTES_WORD,
        &format!(
            "{} {} {} 0\n",
            u64::from_le_bytes(*b"cdefghij"),
            0,
            u32::from_be_bytes(*b"abcd")
        ),
    );
}

/// #709: a word read nothing guards keeps its check: ending exactly at the
/// end it reads, one byte past it stops the program with the cut's message.
#[test]
fn an_unguarded_bytes_word_keeps_its_check() {
    let inside = "\
fn at(t: String, i: i64) -> u64 {
    let b = t.bytes
    return b.u64_le(i)
}

fn main() throws {
    println(f\"{at(\"abcdefghij\", 2)}\")
}
";
    let rust = lowered(inside, BoundsChecks::Removed);
    assert!(!rust.contains("proven::array"), "{rust}");
    prints(
        "bytes-word-end",
        inside,
        &format!("{}\n", u64::from_le_bytes(*b"cdefghij")),
    );
    let past = inside.replace("\"abcdefghij\", 2", "\"abcdefghij\", 3");
    stops_at_the_index("bytes-word-past", &past);
    let (_, _, err) = run("bytes-word-past-message", &past, BoundsChecks::Removed);
    assert!(
        err.contains("range end index 11 out of range for slice of length 10"),
        "{err}"
    );
}

/// ADR-prover-checks-v2 D4: a field of an element is written through the element's place,
/// and a position proved inside is that place without its check, as it is
/// read - a local list and a `mut` parameter alike. One nothing proves keeps
/// its check, and stops at the index: `put` is `pub`, so its callers bound
/// nothing (ADR-prover-found-facts-v1 D11).
#[test]
fn a_field_of_an_element_proved_inside_is_written_without_its_check() {
    let source = "\
struct Cell {
    n: i64,
}

fn bump(mut cs: Vec[Cell]) {
    for i in 0..<cs.len() { cs[i].n = cs[i].n + 1 }
}

pub fn put(mut cs: Vec[Cell], i: i64) {
    cs[i].n = 7
}

fn main() throws {
    let mut cs: Vec[Cell] = [Cell { n: 1 }, Cell { n: 2 }]
    for i in 0..<cs.len() { cs[i].n += 10 }
    bump(cs)
    put(cs, 1)
    println(f\"{cs[0].n} {cs[1].n}\")
}
";
    let removed = lowered(source, BoundsChecks::Removed);
    assert_eq!(
        removed.matches("nikaia_std::proven::slot(").count(),
        2,
        "{removed}"
    );
    assert!(
        removed.contains("nikaia_std::proven::slot(&mut *cs"),
        "{removed}"
    );
    assert!(
        removed.contains("cs[nikaia_std::index::at(i)].n = 7"),
        "{removed}"
    );
    let kept = lowered(source, BoundsChecks::Kept);
    assert!(!kept.contains("nikaia_std::proven::slot("), "{kept}");
    prints("element-field-write", source, "12 7\n");
    stops_at_the_index(
        "element-field-write-past",
        &source.replace("put(cs, 1)", "put(cs, 2)"),
    );
}
