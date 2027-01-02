// crates/nikaia/src/lib.rs
//
// The compiler front-end as a library, so integration tests (and later other
// tools) can drive it. The binary in `main.rs` is the CLI on top of this.
//
// **The parser's combinators are instantiated deeper than rustc's default
// limit of 128 allows** since the ledger inference and the bounds walk read
// conditions back through `parse_to_ast` (ADR-prover-stated-facts-v1 D3). At the `dev` profile
// (`opt-level = 1`) rustc 1.97 needs more than 256 for the grammar's closure
// (`parser_grammar.nika`); the depth is finite (512 builds), so this is a limit, not
// a cycle: release and `fast` build at 256 too.
#![recursion_limit = "512"]
// **What the lowered files below may write** (ADR-294 D23): the lints the
// emitter's shapes draw, allowed for the whole crate as the compiler crate
// allows them.
#![allow(
    clippy::borrow_deref_ref,
    clippy::clone_on_copy,
    clippy::collapsible_match,
    clippy::deref_addrof,
    clippy::double_parens,
    clippy::explicit_auto_deref,
    clippy::explicit_counter_loop,
    clippy::for_kv_map,
    clippy::let_and_return,
    clippy::manual_map,
    clippy::manual_ok_err,
    clippy::manual_unwrap_or_default,
    clippy::map_clone,
    clippy::match_single_binding,
    clippy::needless_borrow,
    clippy::needless_borrows_for_generic_args,
    clippy::new_without_default,
    clippy::question_mark,
    clippy::redundant_closure,
    clippy::single_match,
    clippy::type_complexity,
    clippy::unnecessary_cast,
    clippy::unnecessary_lazy_evaluations,
    clippy::unnecessary_unwrap,
    clippy::useless_conversion,
    unused_mut,
    unused_parens
)]

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

pub mod assets;
pub mod ast;
pub mod bounds;
pub mod bounds_report;
pub mod build_env;
pub mod build_eval_host;
pub mod build_state;
pub mod cexport;
pub mod comptime_run;
pub mod describe;
pub mod diagnostics;
pub mod emit;
pub mod fixed;
pub mod fmt;
pub mod fold;
pub mod fold_bound;
pub mod foreign;
pub mod grammar_run;
pub mod interpreter;
pub mod manifest;
pub mod migrate;
pub mod modules;
pub(crate) mod one_variant;
pub mod parser;
pub mod project;
pub mod proofs;
pub mod prove;
pub mod recursion_report;
pub(crate) mod run_fast;
pub mod specbook;
pub mod sysroot;
pub mod testing;
pub mod text_tiers;
pub mod type_rules;
pub mod views;

// **The crate's own Nikaia** (ADR-294 D23): what `lower-std` writes from
// `src/*.nika`, calling the Rust beside it plainly (ADR-rust-boundary-1 D24).
// A lint in a lowered file is allowed at the crate's top, as in the
// compiler crate's `lib.rs`, not fixed in the file.
include!("lowered.rs");

/// **This compiler's identity for its caches** (ADR-021 D3, #801, #1610):
/// the fingerprint `build.rs` takes of the sources it can read safely (the
/// compiler's Rust, the `.nika` files, the ledgers, rustc, `Cargo.lock`)
/// together with the digests `lower-std` wrote into the lowered sets this
/// binary was compiled from (the compiler's and this crate's `LOWERED_DIGEST`). The lowered files are not
/// read by `build.rs`: in a shared checkout they can change between its run
/// and nikaia-std's compile, and the binary would be named after code it does
/// not hold.
pub fn compiler_identity() -> &'static str {
    static IDENTITY: std::sync::OnceLock<std::string::String> = std::sync::OnceLock::new();
    IDENTITY.get_or_init(|| {
        orchestrator::cache::sha256_hex(
            format!(
                "{}\n{}\n{}",
                env!("NIKAIA_COMPILER"),
                nikaia_compiler::LOWERED_DIGEST,
                LOWERED_DIGEST
            )
            .as_bytes(),
        )
    })
}
