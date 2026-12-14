//! Nikaia's `std`, as far as Stage 0 needs it.
//!
//! A transpiler has to answer "what is `fs::map`" somewhere, and the two places
//! it could are a table inside the emitter or a crate the generated program
//! links against. This is the second, because it makes the answer readable: the
//! semantics of `std::fs` are code with tests, not string substitutions in a
//! printer (ADR-013).
//!
//! What is here is exactly what `examples/1brc.nika` reaches for, and nothing
//! is stubbed: every function does what the specification says it does, or it
//! is not here at all.
//!
//! Some of it is written in Nikaia (ADR-014 D1). The `.nika` source is the one
//! to edit; the `.rs` beside it is what the Stage 0 compiler lowered it to, is
//! committed, and is what the modules below include. **This crate has no build
//! dependency on the compiler** and must not grow one: building `std` needs
//! nothing but `rustc` (ADR-002 D4). `nikaia lower-std` regenerates the `.rs`,
//! and `crates/nikaia/tests/sysroot.rs` fails if what is committed has drifted
//! from what the compiler produces.

// **No `unsafe` here** (ADR-218): what safe Rust cannot say lives in a small
// crate of its own under `crates/unsafe/`, with its argument and its own
// checks, and this crate uses it through a safe API. The one exception is the
// lowered code (ADR-218 D5): the emitter's `unsafe` around a
// `nikaia_std::proven` call at a proved site (ADR-prover-checks-v2 D12, ADR-378). Each
// lowered file's module takes `#[allow(unsafe_code)]`, which a `forbid` would
// refuse; hand-written Rust here stays under the `deny`.
#![deny(unsafe_code)]

// **A lowered `.nika` names this crate the way a program does**: the emitter
// writes `nikaia_std::index::get(…)`, and a module lowered into this crate
// itself (`tools/spelling.nika` was the first to index a list, 0.0.238) needs
// that path to resolve here too. Rust's own idiom for it, so the lowering
// needs no second spelling for code that lives in `std`.
extern crate self as nikaia_std;

pub mod abort;
pub mod arm;
pub mod block;
pub mod boxed;
pub mod build_time;
pub mod bytes;
pub mod byteset;
pub mod channel;
pub mod cleanup;
pub mod cli;
pub mod concat;
pub mod count;
pub mod either_text;
pub mod env;
pub mod error;
pub mod fixed;
pub mod foreign;
pub mod fs;
pub mod func;
pub mod grammar;
pub mod graphemes;
pub mod hash;
pub mod html;
pub mod http1;
pub mod index;
pub mod io;
pub mod kind;
pub mod list;
pub mod lock;
pub mod map;
pub mod mem;
#[cfg(feature = "async-io")]
pub mod net;
pub mod never;
pub use never::Never;
pub mod node_id;
pub mod num;
pub mod par;
/// `std::path`: a path from outside proved by a property of its own
/// (ADR-raw-sinks-1 D14), written in Nikaia, `runtime/paths.nika`.
pub mod path {
    pub use crate::runtime::{is_below, is_component};
}
pub mod process;
pub mod range;
pub mod raw;
pub mod regex;
pub mod rt;
// A program's view of its tasks (ADR-tasks-view-v1), where its
// `[build] task-view` is `yes`.
pub mod search;
pub mod simd;
/// `std::supervisor`: the runtime in Rust, `supervision.rs`, which includes
/// `src/supervisor.nika` lowered to `src/supervisor.rs` - the policy's trait
/// and the types it speaks in (ADR-328 D5).
#[path = "supervision.rs"]
pub mod supervisor;
pub mod target;
/// `std::task`: the runtime in Rust, `tasks.rs`, which includes `src/task.nika`
/// lowered to `src/task.rs` - the admission strategy's types and `std`'s
/// strategy (ADR-async-v7 D18, D51).
#[path = "tasks.rs"]
pub mod task;
#[cfg(feature = "task-view")]
pub mod task_view;
pub mod tether;
pub mod thread;
#[cfg(feature = "async-io")]
mod tls;
/// **What a library's entry point reads from C and writes back to it**
/// ([ADR-284](../../../docs/specification/adr/adr-284.md) D5-D7): the wrapper
/// the compiler writes calls into here for every raw pointer it is handed.
pub use c_boundary;
/// **A bound task's body with the lifetime of what it borrows erased**
/// ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D8,
/// ADR-218 D4): the generated code calls `joined::erase` inside `unsafe` at
/// the start of a task whose rest a [`task::Rest`] keeps, where the checker's
/// D8 window refuses every main-line change or move of what the task names
/// until its join, and nowhere else.
pub use joined_borrow as joined;
/// **The hand-over of a pausing task that shares nothing to the pool**
/// (ADR-async-v7 D45, #1232): the lowering writes `unsafe {
/// nikaia_std::moved_task::hand_over(..) }` as the licence passed to
/// [`task::moved`], at a task the checker proved shares nothing
/// (`async_pooled`), and nowhere else.
pub use moved_task;
/// **An index the compiler proved inside**, read and written without its
/// check: `--checks=proven-bounds-checks`
/// ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md) D4). The generated code
/// calls it inside `unsafe`, at an index its proof covers, and nowhere else.
pub use proven_index as proven;
/// `std::time`: its platform half is Rust (`time_platform.rs`), its clocks
/// Nikaia (`time.nika`, lowered to `time.rs`, ADR-steps-v1 D7, D9).
#[path = "time_platform.rs"]
pub mod time;

/// The parser backend a generated program's grammars run on.
pub use winnow_grammar;

/// `std::bigint`: an exact signed integer of any size (Part I 2.2, #2706),
/// `src/bigint.nika` lowered to `src/bigint.rs`, wired in as `text` is below.
///
/// The lints allowed are the lowering's, as on `tools` below: the parentheses
/// and casts `Wide::of` lowers to, the `&` of a slice read, the `match` of a
/// `?? return` in a condition, a shift by `64 - by`, `x = x | y` and a swap
/// through a `let`.
#[allow(
    clippy::question_mark,
    clippy::double_parens,
    clippy::needless_borrow,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    clippy::blocks_in_conditions,
    clippy::precedence,
    clippy::assign_op_pattern,
    clippy::manual_swap,
    clippy::deref_addrof
)]
pub mod bigint {
    /// The names a lowered program's header brings in, which the lowered file
    /// writes: `Ordering`, and the block-placed `Vec` and `String`.
    #[allow(unused_imports)]
    use crate::block::names::{CopyOwned, String, Vec};
    #[allow(unused_imports)]
    use crate::prelude::*;
    /// The lowered half, in a module of its own for the reason `text`'s is.
    #[allow(unsafe_code, unused_parens)]
    mod lowered {
        #[allow(unused_imports)]
        use super::*;
        #[allow(unused_imports)]
        use crate::block::names::{format, vec};
        include!("bigint.rs");
    }
    pub use lowered::*;
}

/// `std::text`, and the first module here that is Nikaia rather than Rust:
/// `src/text.nika`, lowered to `src/text.rs` by the Stage 0 compiler.
///
/// `include!` rather than `mod text;` so that the file keeps reading as what it
/// is - the compiler's output, committed - rather than as something written by
/// hand here.
///
/// `question_mark` is allowed for the reason it is in `tools` below: `?? return
/// null` is lowered as a `match`, which is how the language writes a `?`;
/// `needless_borrow` because the lowering writes a text cut of a `ref String`
/// parameter (`text::decoded`) as `&raw`, as it writes one of text of its own.
#[allow(clippy::question_mark, clippy::needless_borrow)]
pub mod text {
    /// The language's word for one character, which the lowered file writes.
    #[allow(unused_imports)]
    use crate::prelude::scalar;
    /// The lowered half, in a module of its own so that only it lifts the
    /// crate's `deny(unsafe_code)` for the emitter's `proven` calls (ADR-218
    /// D5): a lint attribute on the `include!` itself is ignored.
    #[allow(unsafe_code)]
    mod lowered {
        #[allow(unused_imports)]
        use super::*;
        include!("text.rs");
    }
    pub use lowered::*;
    include!("text_float.rs");
    include!("text_utf8.rs");
    include!("text_normal.rs");
    include!("text_pos.rs");
    /// The bytes a grammar's `span(p)` covered (ADR-grammar-syntax-v1 D16).
    pub use crate::grammar::Span;
    /// One match of a search, a view of the searched text (ADR-text-positions-v3, without
    /// its positions until that is built): what `std::regex` hands back.
    pub use crate::regex::Match;
}

/// **`std::meta`, what a program may keep of reflection at run time**
/// ([ADR-type-kinds-v1](../../../docs/specification/adr/adr-type-kinds-v1.md) D8): `Access`, how a
/// value is reached, written in `runtime/meta.nika`. `meta::Type` stays at
/// build time (D6) and has no Rust here.
pub mod meta {
    pub use crate::runtime::Access;
}

/// **`std`'s own Nikaia, which every program runs** (#723): one package in
/// `src/runtime`, lowered by `nikaia lower-std` into its `lowered.rs` (one file per `.nika` beside it) the way
/// the tools are, and kept apart from them because a program compiles this
/// half and never the compiler's. Unpublished: `std.contracts` does not list
/// it, and `std`'s Rust is its only caller: `http1.rs` calls it, and
/// `env.rs` re-exports `vars` as `env::vars`, whose entry `std.contracts`
/// writes by hand for its provenance (#1601).
///
/// `unnecessary_cast`, as in `tools` below: a proved index at a literal is
/// lowered `proven::read(&xs, (0) as usize)` (ADR-prover-checks-v2 D12). `too_many_arguments`
/// and `useless_conversion`, as there too: a `?? default` is lowered
/// `index::or(x, || d.into())` (#1253).
/// `needless_borrow`, as there too: a `Bytes` local is lowered a `&[u8]` and
/// still handed on and indexed as `&b` (`text_float.nika`, #2024).
/// `question_mark` and `comparison_to_empty`, as there too: `?? return null`
/// is lowered a `match` that returns `None`, and `s == ""` stays a comparison
/// (`run_config.nika`, #2211).
/// `explicit_counter_loop` and `manual_range_contains`, as there too: a
/// counter beside a `for` and `c >= 'a' && c <= 'z'` stay as written
/// (`paths.nika`, #2300).
/// `no_effect` and `clone_on_copy`: a function's precondition (an `assert` at
/// its top) is lowered a checked wrapper that clones its operands and an
/// unchecked body that starts with `();` (`hash.nika`'s `sha256_be32`, #2957).
/// `match_single_binding`, as in `compiler` below: a chain over a list is a
/// loop over `match LIST.iter() { __nikaia_cursor => ... }`, so a list a call
/// made lives as long as the loop (ADR-chain-loop-v2 D6, #2927).
/// `should_implement_trait`, as in `compiler` below: an `impl Iterator` is
/// lowered an inherent `next` that says its failure and the trait's `next`
/// that calls it (`bytes.nika`'s `ByteStream`, #3457).
#[doc(hidden)]
#[allow(
    clippy::should_implement_trait,
    clippy::question_mark,
    clippy::comparison_to_empty,
    clippy::explicit_counter_loop,
    clippy::manual_range_contains,
    clippy::no_effect,
    clippy::clone_on_copy,
    clippy::unnecessary_cast,
    clippy::too_many_arguments,
    clippy::useless_conversion,
    clippy::needless_borrow,
    clippy::type_complexity,
    clippy::borrow_deref_ref,
    clippy::match_single_binding,
    // A kind test's arms, each a constant once folded (ADR-type-kinds-v1
    // D11): `Text => true, Bytes => true`, and a text read as its bytes.
    clippy::if_same_then_else,
    clippy::needless_bool,
    clippy::needless_as_bytes,
    // `fs::metadata(&path.join(name), ..)`: the lowering lends every argument
    // (`runtime/paths.nika`'s `tree_size`, #3609).
    clippy::needless_borrows_for_generic_args,
    // The map table (`runtime/table.nika`, #3754): the emitter writes each
    // pointer operation inside its own `unsafe`, nested in the program's, a
    // pointer's offset in parentheses, `&` beside `+` as Nikaia binds them,
    // `return` where the source says it, and `len` with no `is_empty`.
    unused_unsafe,
    unused_parens,
    clippy::double_parens,
    clippy::int_plus_one,
    clippy::len_without_is_empty,
    clippy::needless_return,
    clippy::precedence,
    // A proved read of a control byte is `*(&ctrl[i])`, the emitter's form
    // of an element read through a view (the map table, #3754).
    clippy::deref_addrof,
    // A literal of a type with rules (ADR-369) is bound to the type's name,
    // its first letter small, which a failure shows (`mapTable`).
    non_snake_case
)]
pub mod runtime {
    include!("runtime/lowered.rs");

    /// The text tiers' conversions, which a lowered `String` local reassigned
    /// from a view calls (`rest = rest.strip_prefix(..).into_either()`): a
    /// program gets them from its own prelude, a tool has none (#563).
    #[allow(unused_imports)]
    use crate::either_text::{IntoEither, IntoEitherMaybe};

    /// `scalar`, which the lowered files write for one character (ADR-320).
    #[allow(unused_imports)]
    use crate::prelude::scalar;

    // --- http1.nika ---

    /// **The one call a Rust caller makes into the grammar**, for
    /// `rust::file`'s reason: the generated `Http1::parse_head()` hands
    /// back a parser rather than a result, and a Rust caller has no
    /// emitter to write the four lines that turn one into the other.
    pub fn written(text: &str) -> Result<Written<'_, '_>, crate::grammar::ParseError> {
        use winnow::Parser;
        let mut stream = winnow_grammar::ParseInput::<()> {
            state: winnow_grammar::ParseContext::<()>::default(),
            input: winnow::stream::LocatingSlice::new(text),
        };
        Http1::parse_head()
            .parse_next(&mut stream)
            .map_err(|error| crate::grammar::ParseError::of(error.render(text)))
    }
}

/// **Nikaia that the toolchain - or `std` itself, below its surface - uses and
/// `std` does not publish.** `http1` is the second kind: the text half of
/// `crate::http1`, which a program reaches through that module and never here.
///
/// A directory of its own, because a `.nika` beside `lib.rs` means something:
/// that `std` offers it, and that `std.contracts` has to carry every `pub`
/// thing it declares (`crates/nikaia/tests/contracts.rs`). Nothing in here is
/// offered, nothing below re-exports it, and `std.contracts` must **not** name
/// it.
///
/// It lives in this crate anyway because this is where `nikaia lower-std`
/// already looks for `.nika` sources (ADR-002 D4, ADR-rust-boundary-1 D12), and because the
/// compiler - which is Rust - reaches what is in here as an ordinary Rust
/// module (ADR-rust-boundary-1 D16). That is the whole interface: a call.
///
/// **What none of it is, is *refused***, and that is a defect rather than a
/// decision: `use std::compiler` in a Nikaia program lowers, and `rustc` is what
/// complains, about a file nobody wrote. issue #146 carries it, and it
/// is older than this module - `use std::<anything>` has always been accepted.
///
/// **Clippy reads what the emitter wrote**, and one lint is allowed here
/// because the Rust it would ask for is not one Nikaia can say:
/// `explicit_counter_loop` (Rust 1.98) wants a counter kept beside a `for`
/// written as `(start..).zip(…)`, and a Nikaia `for` walks one sequence while a
/// `let mut` counts - which the emitter lowers as written, correctly
/// (`template.nika`'s `here`). Every other lint still holds the lowered code,
/// and has moved a `.nika` to a better line before (`ref Array` for a list only
/// read, 0.0.252).
///
/// **And `clone_on_copy`, for as long as ADR-294 D9.1 is half built.** A type
/// whose every part is a copy derives `Copy` (0.0.264), and the language does
/// not yet read its values as copies: a `.nika` that keeps one past a move
/// writes `.clone()` (`template.nika`'s `at.clone()`), as it must, and the Rust
/// below calls that a clone of a copy. When the checker reads the copy, the
/// `.clone()` is not written and this goes.
///
/// **And `manual_map`, for a `?.` on a method**
/// ([ADR-278](../../../docs/specification/adr/adr-278.md)): the reach is a
/// `match` below because a method may pause or fail, and neither an `.await`
/// nor a `?` works inside the closure `.map` takes. Where the method does
/// neither, the `match` is the same thing written longer, which is what the
/// lint says (`ty.nika`'s `result?.text()`, ADR-294).
///
/// **And eight that say how the lowering writes, not what it does**
/// (`ledger.nika`'s reader, ADR-294 step (c)): a written `return` at a
/// function's end, `Ok(f()?)` where a failure passes through unchanged, a
/// closure around a constructor for `??`'s fallback, a `match` over a
/// reach that a `?` would say shorter, and a `ref Vec[T]` parameter that
/// `Vec::contains` is described on, and `c >= 'a' && c <= 'z'`, which is how
/// the language writes a range test, a copied binding handed straight back
/// (`Ty::Named { view, .. } => view` is `let view = *view; view`), and a
/// `match` with one pattern beside an empty `else`, which is how the language
/// writes what Rust calls `if let` (`ty.nika`'s walks, ADR-294 step (d)). Each
/// is the same machine code as the shorter spelling. So is `&*value` where the
/// grammar's input is already a view (`grammar::parse`, 0.0.297): the
/// lowering writes one form for owned text, a mapping and a view alike.
///
/// **And two rustc lints about code the author wrote and the lowering kept**
/// (#565): `let mut s = init` followed by branches that always assign `s`
/// (`unused_assignments`), and a `while true { … return … }` followed by the
/// `return` that ends the function (`unreachable_code`). Both are valid
/// Nikaia, so a move should not have to write around them.
///
/// **And `unreachable_patterns`**, for the `else` a `match` over a struct's one
/// pattern must still write (`emit_core_below.nika`'s `SelectArm`).
///
/// **And `unused_variables`** for the parameters every `emit_core_*` method
/// takes alike (`world`, `scope`, ..., E9) whether or not its body reads them.
///
/// **And `never_loop`**, a lint that denies by default: `for b in text.bytes()
/// { …; break }` reads the first element: valid Nikaia, lowered as written,
/// and the loop is what the author wrote (#586).
///
/// **And `unnecessary_unwrap`**: a local a `null` test proved is read as
/// `.as_ref().unwrap()` after the test (ADR-382, Consequences), which rustc
/// checks again; the test is the program's, the unwrap the lowering's.
///
/// **And `map_clone`**: `.map(fn(x) { x.clone() })` lowers as written, the
/// house style of `tools/*.nika` (P5d's `project_check_check`).
///
/// **And `needless_as_bytes`**: `text.bytes.len()` lowers as
/// `text.as_bytes().len()` (`sysroot_package.nika`, S1).
///
/// **And `map_identity`**: `.map(fn(w) { w.to_string() })` into a list the
/// tiers decide is of views lowers its body to `w` (`view_changes.nika`'s
/// `vc_part_of`, #942).
///
/// **And `unnecessary_cast`**: `for (at, arg) in args.iter().enumerate()`
/// then `sources.push(at as i64)` lowers the `as i64` over an `i64` already
/// (`text_tiers.nika`, ADR-views-v5 D15).
///
/// **And `unused_parens`**: `let code = read.code ?? return ..` over a `let`
/// of a `Type` lowers to `match (*read.code) { .. }` (`declared.nika`'s
/// `written_ty`, ADR-views-v5 D14).
///
/// **And `manual_is_multiple_of` and `manual_clear`**: the solver's
/// `l % 2 == 0` (a literal's sign) and `watch.truncate(0)` lower as written
/// (`sv_sat.nika`, `sv_check.nika`, #1285).
///
/// **And `no_effect`, `eq_op` and `collapsible_if`**: `packages/json`, lowered
/// into `compiler::json` (#1163), keeps a `()` statement and its finite test
/// `x - x != 0.0`; an `if` whose whole body is an `if` lowers as written
/// (`bounds_rules.nika`'s `rules_exit`, #1330).
///
/// **And `get_first`**: `args.get(0) ?? return null` lowers as written
/// (`trust.nika`'s `first_literal`, #2216); `.first()` there lowers a
/// `ref` binding Rust refuses under a reference.
///
/// **And `manual_unwrap_or`**: `fs::exists(p) catch { false }` lowers as a
/// `match` (`project_members.nika`'s `project_members_rust_file`, #2233).
///
/// **And `result_large_err`**: an error enum a `.nika` throws holds its values
/// in place, and Nikaia has no `Box` to write around a large one
/// (`modules.nika`'s `ModulesRefusal::Found`, which carries a `Finding`, #1364).
///
/// **And `blocks_in_conditions`**: `high.narrowing_div_rem(low, d) ?? return
/// null` lowers the call as a block (it names the wide value once) inside the
/// `match` of `??` (`sv_num.nika`, #2013).
///
/// **And `match_single_binding`**: a text formatted only to be compared
/// (`p.starts_with(f"{a}[")`) is checked in place in a one-arm `match` that
/// keeps a formatted hole's temporary alive, which a `let` would drop
/// (`bounds_walk.nika`'s `bounding_in_elements`, #2405).
///
/// **And `if_same_then_else`**: the two `else if` arms of `views.nika`'s
/// source scan push the same name for different conditions, each with its
/// own comment (#2478).
///
/// **And `unused_unsafe`**: a proven sum whose operand is a proven read
/// (`start += lines[line].len()` once the walk bounds an inner list's length,
/// `lsp.nika`, #3285) lowers as an `unsafe` block inside another.
#[allow(
    unused_unsafe,
    clippy::if_same_then_else,
    clippy::match_single_binding,
    clippy::blocks_in_conditions,
    clippy::get_first,
    clippy::result_large_err,
    clippy::no_effect,
    clippy::eq_op,
    clippy::collapsible_if,
    clippy::map_identity,
    clippy::manual_is_multiple_of,
    clippy::manual_clear,
    unused_parens,
    clippy::unnecessary_operation,
    unused_assignments,
    clippy::unnecessary_unwrap,
    clippy::never_loop,
    unused_variables,
    unreachable_code,
    clippy::borrow_deref_ref,
    clippy::type_complexity,
    clippy::explicit_counter_loop,
    clippy::clone_on_copy,
    clippy::redundant_closure_call,
    clippy::unwrap_or_default,
    clippy::manual_map,
    clippy::needless_return,
    clippy::needless_question_mark,
    clippy::redundant_closure,
    clippy::question_mark,
    clippy::ptr_arg,
    clippy::manual_range_contains,
    clippy::let_and_return,
    clippy::single_match,
    clippy::useless_conversion,
    clippy::for_kv_map,
    clippy::needless_borrow,
    clippy::needless_option_as_deref,
    clippy::assign_op_pattern,
    clippy::single_char_add_str,
    clippy::useless_vec,
    clippy::unnecessary_to_owned,
    clippy::explicit_auto_deref,
    clippy::same_item_push,
    clippy::redundant_field_names,
    clippy::unnecessary_get_then_check,
    clippy::collapsible_match,
    clippy::comparison_to_empty,
    clippy::only_used_in_recursion,
    clippy::too_many_arguments,
    clippy::useless_format,
    clippy::map_entry,
    clippy::large_enum_variant,
    clippy::double_ended_iterator_last,
    clippy::double_parens,
    clippy::precedence,
    clippy::manual_unwrap_or_default,
    clippy::manual_unwrap_or,
    clippy::needless_borrows_for_generic_args,
    clippy::manual_ok_err,
    clippy::map_clone,
    clippy::extend_with_drain,
    clippy::needless_as_bytes,
    clippy::while_let_loop,
    clippy::iter_cloned_collect,
    clippy::unneeded_wildcard_pattern,
    clippy::let_unit_value,
    clippy::identity_op,
    clippy::unnecessary_cast,
    clippy::vec_init_then_push,
    clippy::manual_split_once,
    clippy::cmp_owned,
    clippy::should_implement_trait,
    clippy::deref_addrof,
    unreachable_patterns
)]
/// **The compiler's Nikaia** (ADR-294), behind the `compiler` feature (#723):
/// only `crates/nikaia` turns it on, so a program's `std` does not compile it.
#[cfg(feature = "compiler")]
pub mod compiler {
    // **One package** ([ADR-294](../../../docs/specification/adr/adr-294.md)):
    // every `.nika` in `src/compiler` shares one namespace, as the files of a
    // package do, and `nikaia lower-std` lowers them into `package.rs`. At its
    // end stands one module per file - `compiler::ty`, `compiler::ledger` - naming
    // what that file offers, so a Rust caller still says which file a name is
    // in. What follows the `include!` is the Rust that Nikaia cannot say, by
    // the file it serves; `sysroot::HAND_WRITTEN` puts its names in that
    // file's module.
    include!("compiler/lowered.rs");

    /// The text tiers' conversions, which a lowered `String` local reassigned
    /// from a view calls (`rest = rest.strip_prefix(..).into_either()`), and a
    /// list of texts collected from views (`.either_items()`, #1396): a
    /// program gets them from its own prelude, a tool has none (#563).
    #[allow(unused_imports)]
    use crate::either_text::{EitherItems, EitherPairs, IntoEither, IntoEitherMaybe};

    /// `scalar`, which the lowered files write for one character (ADR-320).
    #[allow(unused_imports)]
    use crate::prelude::scalar;

    /// `s.quoted()`, Rust's `{:?}` of a text (#804): a tool has no prelude.
    #[allow(unused_imports)]
    use crate::text::TextQuoted;

    /// How a false `assert` of a `test` block prints its operands (#1147): the
    /// lowering writes `.shown()`, and a tool has no prelude to bring it.
    #[allow(unused_imports)]
    use crate::abort::{ShownByDebug as _, ShownByNothing as _};

    // --- ast.nika ---

    /// The longest source the compiler reads: a `Span` holds a byte offset
    /// in a `u32` (ADR-294 D7).
    pub const LONGEST_SOURCE: usize = u32::MAX as usize;

    /// A byte offset as a `Span` holds it. The 4 GiB refusal in
    /// `parser::parse` is what makes this total.
    pub fn offset(at: usize) -> u32 {
        u32::try_from(at).expect("a source is at most 4 GiB (ADR-294 D7)")
    }

    impl Span {
        /// The span from byte `start` to byte `end`.
        pub fn new(start: usize, end: usize) -> Span {
            Span {
                start: offset(start),
                end: offset(end),
            }
        }

        /// The bytes it covers, to slice the source with.
        pub fn bytes(self) -> std::ops::Range<usize> {
            self.start as usize..self.end as usize
        }

        /// The byte it starts at, which is the key the checker files its
        /// answers under (ADR-288).
        pub fn at(self) -> usize {
            self.start as usize
        }

        /// The byte after its last.
        pub fn stop(self) -> usize {
            self.end as usize
        }

        /// Whether byte `offset` is inside it.
        pub fn contains(self, offset: usize) -> bool {
            self.bytes().contains(&offset)
        }
    }

    impl From<std::ops::Range<usize>> for Span {
        fn from(range: std::ops::Range<usize>) -> Span {
            Span::new(range.start, range.end)
        }
    }

    /// Lets a rule written `-> Spanned<T> @=` wrap its value without an
    /// action.
    impl<T> winnow_grammar::WithSpan<T> for Spanned<T> {
        fn with_span(node: T, span: std::ops::Range<usize>) -> Self {
            Spanned::new(node, Span::from(span))
        }
    }

    // --- ty.nika ---

    /// A type prints as its text, which is the one thing a `Display` of
    /// it can say. The language has no `Display` of its own to write this
    /// in, so it is the one line of Rust beside the declaration.
    impl std::fmt::Display for Ty {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(&text(self))
        }
    }

    // --- rust.nika ---

    /// **The one call a Rust caller makes**, and the only hand-written Rust
    /// in this module.
    ///
    /// The generated `Rust::parse_file()` hands back a parser rather than a
    /// result; what turns one into the other is four lines the emitter
    /// writes at every call site in a Nikaia program, and a Rust caller has
    /// no emitter. So they are written once, here, beside the thing they
    /// are about - which is the same argument ADR-013 makes for `std` being
    /// a crate rather than a table inside the printer.
    ///
    /// The error is [`crate::grammar::ParseError`], already rendered: a
    /// headline, the line with a caret under it, and what else was possible
    /// there.
    pub fn file(
        text: &str,
    ) -> Result<crate::block::List<RustItem<'_>>, crate::grammar::ParseError> {
        use winnow::Parser;
        let mut stream = winnow_grammar::ParseInput::<()> {
            state: winnow_grammar::ParseContext::<()>::default(),
            input: winnow::stream::LocatingSlice::new(text),
        };
        Rust::parse_file()
            .parse_next(&mut stream)
            .map_err(|error| crate::grammar::ParseError::of(error.render(text)))
    }
}

/// What a `use std::…` in a Nikaia program brings into scope.
pub mod prelude {
    pub use crate::channel;
    pub use crate::channel::{Receiver, Sender};
    // **The one shared buffer**
    // ([ADR-tether-v1](../../../docs/specification/adr/adr-tether-v1.md) D19): `Bytes` is a
    // language type, written bare, so the generated Rust has to find it
    // without a `use` the program did not write.
    // **`panic`** ([Part III A.2](../../../docs/specification/30-nikaia-tooling.md),
    // Part I 1.3's list): written bare, because it is on that list and because
    // a program that reaches a state it has no answer for should not need an
    // import to say so.
    pub use crate::abort::panic;
    // **How a false `assert` prints its operands**
    // ([ADR-269](../../../docs/specification/adr/adr-269.md) D2): the emitter
    // writes `.shown()` on each, and a method needs its trait in scope.
    pub use crate::abort::{ShownByDebug as _, ShownByNothing as _};
    // **A pause of a gated group's main line** (ADR-async-v7 D37): the
    // emitter writes `.on_line(&line)` on the future it awaits.
    pub use crate::bytes::Bytes;
    pub use crate::task::OnLine as _;
    // **The place before a pause** (ADR-tasks-view-v1 D3): the emitter
    // writes `.waits_at(&place)` where the program keeps a view of its tasks.
    #[cfg(feature = "task-view")]
    pub use crate::task_view::WaitsAt as _;
    // **Its failure waits for the group's tasks** (ADR-async-v7 D21): the
    // emitter writes `.settled_on(&line)` on what a paused call hands back.
    pub use crate::task::SettledOn as _;
    // `bytes::ByteSet` and its searches (ADR-375).
    pub use crate::bytes;
    // The reads of a `Bytes` on a `&[u8]` (ADR-320 D11).
    pub use crate::bytes::ByteReads as _;
    // `simd::Lanes`, `simd::Fixed`, `simd::Mask` and their operations (ADR-377).
    pub use crate::simd;
    // `raw::Pointer`, `raw::PointerMut` and `raw::alloc` (ADR-pointers-v1).
    pub use crate::raw;
    // `p.to_address()` of a raw pointer (ADR-pointers-v1 D2).
    pub use crate::raw::Address as _;
    // A copy of bytes, from a `Bytes` or a `&[u8]` (ADR-320 D11).
    pub use crate::bytes::ByteCopy as _;
    // A text's graphemes, `s.graphemes` (ADR-320 D9).
    pub use crate::cli;
    pub use crate::collections;
    pub use crate::env;
    // The calling thread's memory, `mem::allocations()` and `mem::usage()`
    // (ADR-400).
    pub use crate::graphemes::TextGraphemes as _;
    pub use crate::mem;
    // A text in a normalisation form, `s.normalized(form)` (ADR-320 D10).
    pub use crate::text::TextNormalized as _;
    // A text between quotes as Rust's `{:?}` writes it, `s.quoted()` (#804).
    pub use crate::text::TextQuoted as _;
    // A text's own positions and the cuts at them, `s.before(p)` (ADR-text-positions-v3).
    pub use crate::text::TextPositions as _;
    // **How a value goes into text both kinds flow into**
    // ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D5): the tier
    // pass writes `value.into_either()` (and `into_either_maybe`,
    // `either_items`) into the program, and a method needs its trait in scope.
    pub use crate::either_text::{EitherItems, EitherPairs, IntoEither, IntoEitherMaybe};
    pub use crate::error::Full;
    // **The C boundary's one `std` type**
    // ([ADR-c-boundary-v1](../../../docs/specification/adr/adr-c-boundary-v1.md) D8): a program
    // that declares `fn getenv(name: &[u8]) -> CStr` has to be able to name
    // it, and until [ADR-313](../../../docs/specification/adr/adr-313.md)
    // decides what the prelude is, this is how a name reaches a program.
    pub use crate::foreign::CStr;
    pub use crate::fs;
    // **The socket `std` lends** (ADR-289 D6). Here for `fs`'s reason: a module
    // a program reaches through its prefix has to be in scope in the generated
    // file, and nothing a program writes says where it comes from.
    #[cfg(feature = "async-io")]
    pub use crate::net;
    // **`par::Order` and a fold's default `order:`**
    // ([ADR-372](../../../docs/specification/adr/adr-372.md) D5), and the fold
    // of three a list's own walk has at `user-pool = 1` (D7).
    pub use crate::par;
    pub use crate::par::SeqFold as _;
    // **Another program, started and waited for** (ADR-243). Here for `net`'s
    // reason: a module reached through its prefix has to be in scope in the
    // generated file.
    pub use crate::process;
    // **A pattern searched** (ADR-regex-1). Here for `net`'s reason: a module
    // reached through its prefix has to be in scope in the generated file.
    pub use crate::regex;
    // **What a parse fails with**
    // ([ADR-grammar-actions-v1](../../../docs/specification/adr/adr-grammar-actions-v1.md) D4): written bare,
    // like `Overtaken`, because a program never writes a path to it — it
    // arrives in a `catch`, and the generated file has to find it there
    // without a `use` the program did not write.
    pub use crate::fixed::Fixed;
    // **How `Ord`'s `compare` answers** (ADR-traits-order-v1 D1): the standard library's
    // own, bare, so `Ordering::Less` resolves where the program wrote it.
    pub use crate::grammar::ParseError;
    pub use crate::hash::{TrustedMap, TrustedSet};
    // `bigint::BigInt::of(7)` after `use std::bigint` (Part I 2.2, #2706).
    pub use crate::bigint;
    pub use crate::html;
    // `path::is_component(name)` (ADR-raw-sinks-1 D14). Here for `net`'s
    // reason: a module reached through its prefix has to be in scope in the
    // generated file.
    pub use crate::path;
    pub use std::cmp::Ordering;
    // **What an `impl Hash`'s `hash` feeds** (ADR-010 D12): any hasher of the
    // standard library's, behind the `mut` reference the parameter lowers to.
    pub type Hasher<'a> = dyn std::hash::Hasher + 'a;
    // **HTTP/1.1's text half** ([ADR-289](../../../docs/specification/adr/adr-289.md)
    // D5), which the `http` package calls. **Not named `http`**: a program
    // reaches a *package* by that word, and a `std` module of the same name
    // would make `http::Response` mean two things.
    // `hash::crc32c` (ADR-371 D5).
    pub use crate::hash;
    // `target::has(target::Instruction::Crc32c)` (ADR-371 D6).
    pub use crate::http1;
    pub use crate::io;
    pub use crate::list::ListExt;
    // `meta::Access::Owned`, what `T::access` is (ADR-type-kinds-v1 D8).
    pub use crate::meta;
    pub use crate::target;
    // `x.low_bits(n)` on `u8`, `u32` and `u64` (Part I): a method needs its
    // trait in scope.
    pub use crate::num::LowBits as _;
    pub use crate::supervisor;
    pub use crate::task;
    // The calling thread's name, `thread::id()` (ADR-401).
    pub use crate::thread;
    // **A duration and the call that waits one out**
    // ([ADR-150](../../../docs/specification/adr/adr-150.md) D1, D2). The type
    // so that `let deadline: Duration = 2.minutes()` can be written, the
    // extension because `5.seconds()` is a method call and a trait has to be
    // in scope for one, its mirror `timeout.in_seconds()` (D5) for the same
    // reason, `b.since(a)` (ADR-368 D1) for the same reason again, and
    // `sleep` because Part II 12.4 writes it bare — the same way
    // `digit_value` is written bare.
    pub use crate::time;
    pub use crate::time::{Duration, DurationExt, DurationIn, InstantSince, sleep};
    // `rt` is in the prelude so that the `fn main` the emitter writes can name
    // `rt::start` without a `use` the program did not ask for. Nothing in a
    // `.nika` file reaches it: ADR-303 D3's whole point is that a program says
    // `fs::read_to_string(p)` and the runtime is invisible.
    pub use crate::rt;
    pub use crate::text::digit_value;
    // **`scalar`, one Unicode scalar value** (ADR-320, #453 step 1): the
    // language's word for what the language below calls `char`, so that a
    // type the compiler writes as `scalar` is one here.
    #[allow(non_camel_case_types)]
    pub type scalar = char;
    pub use crate::hash::HashMap;

    // **The modules a `.nika` file reaches through a prefix**
    // ([ADR-313](../../../docs/specification/adr/adr-313.md) D3, D8): `use
    // std::text` then `text::digit_value`, and the same for the rest. They are
    // here because the generated Rust writes the prefix the source wrote — the
    // **emitter's** prelude is not the program's list, and this is the half
    // that answers *what the generated file needs to compile*.
    pub use crate::foreign;
    pub use crate::text;
}

/// **What `use std::collections` reaches**
/// ([ADR-313](../../../docs/specification/adr/adr-313.md) D3).
///
/// A module of this crate and not a re-export of the language below's, because
/// one name in it is **ours**: which hash a map gets follows the provenance of
/// the program's input ([ADR-010](../../../docs/specification/adr/adr-010.md)
/// D5), so `collections::HashMap` in a trusted program is written
/// `collections::TrustedMap` and has to resolve.
pub mod collections {
    pub use crate::hash::{HashMap, TrustedMap, TrustedSet};
    pub use std::collections::{BTreeMap, BTreeSet, HashSet};
}
