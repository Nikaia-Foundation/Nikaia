//! **What only Rust can answer the file's proof** (`bounds_run.nika`,
//! ADR-prover-checks-v2): the counters of the run and the hashes of Rust's
//! own hasher. The walks are `bounds_proven.nika`'s.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::parser::Parsed;

/// What happens to an index or overflow check the walk proved (ADR-prover-checks-v2
/// D9): `emit_build.nika`. The default of both is `Kept`.
pub use nikaia_compiler::emit_build::{BoundsChecks, OverflowChecks};

/// What the walk proved, and where a body stands (`bounds_proven.nika`).
pub use nikaia_compiler::bounds_proven::{BoundsAllProven as Proven, bounds_body_key as body_key};

/// The units walked through loops, which `NIKAIA_PROVER_COUNTS` prints: once
/// each where the lowering takes the ledger's proof (#3091).
static WALKED: AtomicUsize = AtomicUsize::new(0);

/// How many units were walked through loops so far.
pub fn walked_through_loops() -> usize {
    WALKED.load(Ordering::Relaxed)
}

pub(crate) fn count_walk() {
    WALKED.fetch_add(1, Ordering::Relaxed);
}

/// Whether this run walks every file afresh (`bounds_walks_read`).
static AFRESH: AtomicBool = AtomicBool::new(false);

/// Every file of this run walked afresh, none taken from the user cache that
/// another walker may have kept.
pub fn walk_afresh() {
    AFRESH.store(true, Ordering::Relaxed);
}

pub(crate) fn walks_afresh() -> bool {
    AFRESH.load(Ordering::Relaxed)
}

/// **The walker this compiler holds** (`walker_digest.nika`,
/// ADR-prover-loops-v1 D19, #4715), said by a `lower-std` that writes.
static WALKER: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The walks of this run are kept, and taken, under `walker` too.
pub fn walk_as(walker: String) {
    let _ = WALKER.set(walker);
}

pub(crate) fn walker() -> Option<String> {
    WALKER.get().cloned()
}

/// What each file of a package says to its walks (`Parsed::walk_read`), in
/// order, each on a thread of its own.
pub(crate) fn trees(units: &[&Parsed]) -> String {
    let order: Vec<usize> = (0..units.len()).collect();
    crate::sysroot::in_parallel(&order, None, |at| {
        units[at].walk_read(units[at].interner.len() as u32)
    })
    .concat()
    .into()
}

/// A unit by its items, which stand where they are as long as its tree lives.
pub(crate) fn unit_of(parsed: &Parsed) -> i64 {
    parsed.program.items.as_ptr() as i64
}

/// What a walk reads of `std`'s ledger, worked out once (`BoundsStd`);
/// `None` for any other ledger.
pub(crate) fn std_hashed(ledger: &crate::contracts::Ledger) -> Option<&crate::BoundsStd> {
    static STD: std::sync::OnceLock<crate::BoundsStd> = std::sync::OnceLock::new();
    std::ptr::eq(ledger, crate::contracts::std_ledger())
        .then(|| STD.get_or_init(|| crate::BoundsStd::of(ledger)))
}

/// `text` hashed plain and twice salted: the salts follow the text, each
/// into a copy of the hasher that read it once.
pub(crate) fn hashed_thrice(text: &str) -> (u64, u64, u64) {
    use std::hash::Hasher as _;
    let mut out = std::hash::DefaultHasher::new();
    out.write(text.as_bytes());
    let salted = |salt: &[u8]| {
        let mut copy = out.clone();
        copy.write(salt);
        copy.finish()
    };
    (out.finish(), salted(b"one"), salted(b"two"))
}
