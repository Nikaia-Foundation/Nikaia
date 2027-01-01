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
// The custom backend of `getrandom` on `wasm32-unknown` (#276): nothing here
// names it, so the crate is linked by this line, and the linker resolves
// getrandom's `__getrandom_v03_custom` from it.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
extern crate host_random;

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
// What fails here is the engine's own error, handed on by value as its runtime
// does (see `parser_runtime` below); it is made once per parse, not per rule.
#[allow(clippy::result_large_err)]
pub mod grammar;
pub mod graphemes;
pub mod hash;
pub mod hint;
pub mod index;
pub mod io;
pub mod kind;
pub mod list;
pub mod lock;
pub mod map;
pub mod mem;
#[cfg(feature = "async-io")]
pub mod net;
/// Without `async-io` (the build-time bundle, #2152) `net` is only its
/// primitives, which the runtime's Nikaia names in both builds
/// (ADR-net-syscalls-v1 D1).
#[cfg(not(feature = "async-io"))]
pub mod net {
    pub use crate::net_raw as raw;
    pub use crate::runtime::IpAddr;
}
#[cfg(not(feature = "async-io"))]
#[doc(hidden)]
pub mod net_raw;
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
/// **A thread's task queue lent to a stand-in while the thread blocks**
/// (ADR-blocking-calls-v1 D1, #4402): the generated `main` calls
/// [`rt::exec::licensed_by_main`] once, which grants the licence here, so the
/// emitted program writes no `unsafe` of its own (ADR-378).
pub use stand_in;
/// `std::time`: its platform half is Rust (`time_platform.rs`), its clocks
/// Nikaia (`time.nika`, lowered to `time.rs`, ADR-steps-v1 D7, D9).
#[path = "time_platform.rs"]
pub mod time;

/// `std::parsing`: the table of names a grammar fills, a name in it, and the
/// places a parse error is given in.
pub mod parsing {
    pub use crate::parser_runtime::{InternerContext, Positions, Symbol};
}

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
        // The block-placed `String` a lowered program's header brings in
        // (#3568): `escape_control` answers the text a program's `String`
        // is, as `bigint`'s `to_text` does.
        #[allow(unused_imports)]
        use crate::block::names::String;
        include!("text.rs");
    }
    pub use lowered::*;
    include!("text_float.rs");
    include!("text_utf8.rs");
    include!("text_normal.rs");
    include!("text_pos.rs");
    /// The bytes a grammar's `span(p)` covered (ADR-grammar-syntax-v1 D16).
    pub use crate::grammar::Span;
    /// Text the build fixed, a view of the program's own constants: what a
    /// `meta::Place` and a `meta::Package` hold (ADR-source-place-v1).
    pub type Fixed = &'static str;
    /// One match of a search, a view of the searched text (ADR-text-positions-v3, without
    /// its positions until that is built): what `std::regex` hands back.
    pub use crate::regex::Match;
    /// **`t.lines()`, std's own line search** (#3949), written in
    /// `runtime/text_lines.nika`.
    pub use crate::runtime::{TextLines, text_lines};
}

/// **`std::meta`, what a program may keep of reflection at run time**
/// ([ADR-type-kinds-v1](../../../docs/specification/adr/adr-type-kinds-v1.md) D8): `Access`, how a
/// value is reached, and `Place` and `Package`, what `meta::here()` and
/// `meta::package()` are (ADR-source-place-v1), written in `runtime/meta.nika`. `meta::Type` stays at
/// build time (D6) and has no Rust here.
pub mod meta {
    pub use crate::runtime::{Access, Package, Place};

    use crate::text::Fixed;

    /// What the lowering writes for `meta::here()` (ADR-source-place-v1 D1):
    /// a `const fn`, so a `comptime` holds one.
    impl Place {
        #[doc(hidden)]
        pub const fn new(
            file: Fixed,
            line: i64,
            column: i64,
            function: Fixed,
            module: Fixed,
            package: Fixed,
        ) -> Place {
            Place {
                file,
                line,
                column,
                function,
                module,
                package,
            }
        }
    }

    /// What the lowering writes for `meta::package()` (D4).
    impl Package {
        #[doc(hidden)]
        pub const fn new(name: Fixed, version: Fixed) -> Package {
            Package { name, version }
        }
    }
}

/// **`std`'s own Nikaia, which every program runs** (#723): one package in
/// `src/runtime`, lowered by `nikaia lower-std` into its `lowered.rs` (one file per `.nika` beside it) the way
/// the tools are, and kept apart from them because a program compiles this
/// half and never the compiler's. Unpublished: `std.contracts` does not list
/// it, and `std`'s Rust is its only caller:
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
/// `should_implement_trait`, as in `crates/nikaia-compiler`: an `impl Iterator` is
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
    // A `?.` on a method is a `match` below (ADR-278), the same thing as a
    // `.map` where the method neither pauses nor fails
    // (`parser_runtime`'s `span.nika`, `rfind('\n')?.end?.bytes()`, #3933).
    clippy::manual_map,
    // A branch weight (ADR-370 D3) is a block in its condition that calls
    // the empty cold function on the rare side (`runtime/table.nika`'s
    // `@likely`, #3920).
    clippy::blocks_in_conditions,
    // A local a `null` test proved is read as `.as_ref().unwrap()` after the
    // test (ADR-382, Consequences), which rustc checks again: the test is the
    // program's, the unwrap the lowering's (`runtime/env.nika`'s
    // `invalid_entries`, #2044), as in the compiler crate's list.
    clippy::unnecessary_unwrap,
    // A `catch { fallback }` on a call is lowered a `match` with an `Err`
    // arm that hands back the fallback (`runtime/net.nika`'s tests, #4136).
    clippy::manual_unwrap_or,
    // A literal of a type with rules (ADR-contracts-v1) is bound to the type's name,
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
}

/// **The runtime a generated parser calls** (#3931): a second package of
/// `std`'s own Nikaia, whose sources stand with the parser generator in
/// `packages/parser-generator/runtime` and are lowered there by
/// `nikaia lower-std`. Unpublished, as `runtime` is. The allowances are
/// `runtime`'s, for the same forms of the lowering.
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
    clippy::useless_conversion,
    clippy::needless_borrow,
    clippy::match_single_binding,
    clippy::manual_map,
    clippy::blocks_in_conditions,
    clippy::unnecessary_unwrap,
    clippy::manual_unwrap_or,
    clippy::type_complexity,
    clippy::borrow_deref_ref,
    clippy::needless_as_bytes,
    clippy::double_parens,
    clippy::precedence,
    clippy::deref_addrof,
    unused_unsafe,
    // A type's anonymous constructor is lowered to `new`, and no `Default`
    // is written that the source does not write (`InternCache`).
    clippy::new_without_default,
    // An `if` inside a `match` arm is lowered as it is written (`error.nika`'s
    // `found_width`), as in the compiler crate's list.
    clippy::collapsible_match,
    // `context.nika`: what a field held is taken out through the lowering's
    // `mem::replace`, and a `return` at the end of a body stays written.
    clippy::mem_replace_option_with_none,
    clippy::needless_return,
    // A lifetime the emitter names for a view, a lambda it writes around one
    // call, and a `*` it writes on a place that is reached through a `ref`.
    clippy::needless_lifetimes,
    clippy::redundant_closure,
    clippy::explicit_auto_deref,
    // A function that fails with a parse error says its type, no box (#5899):
    // the error holds what a report needs, and a parser fails with it by value.
    clippy::large_enum_variant,
    clippy::result_large_err,
    // A `return` of a call that may fail is lowered `Ok(call()?)`, the
    // propagation as it is everywhere else (`basic.nika`'s `none_of`).
    clippy::needless_question_mark,
    // A call that may wait and fail is lowered in parentheses, and a function
    // names a type's bounds both beside it and in its `where` (`bytes.nika`'s
    // rules over a pattern).
    unused_parens,
    clippy::multiple_bound_locations,
    // A caught error whose method comes from a bound is bound `mut`, as the
    // lowering cannot say that the method leaves it alone (`basic.nika`'s
    // `alt`); the compiler crate's list allows it too.
    unused_mut,
    // A number bound in a `match` arm is read out of the view and is the arm's
    // whole value (`stream.nika`'s `Pending.start`).
    // A search for one byte lists it (`Few([b'\n'])`), as the call does.
    clippy::byte_char_slices,
    clippy::let_and_return,
    // A `catch {}` lowers to `if let Ok(_) = … {} else { }`, and a lambda
    // without a value to a `let` of its last statement (`rt.nika`'s tests);
    // all three are on the compiler crate's list.
    clippy::redundant_pattern_matching,
    clippy::needless_else,
    clippy::let_unit_value,
    // A code parameter handed on is lent again, `&mut &*merge` (`rt.nika`'s
    // parallel repetition); the runtime above allows it too.
    clippy::needless_borrows_for_generic_args,
    // A type is lowered with the methods its source has (`texts.nika`'s `len`),
    // and an arm's value nobody takes stays a statement (`reader.nika`'s tests).
    clippy::len_without_is_empty,
    path_statements,
    // A `match error` over handed code ends in an `else` that throws it on,
    // also where rustc sees every variant named (`bytes.nika`).
    unreachable_patterns,
    // A type's conversion is named as its source names it, and takes the
    // receiver the source gives it (`Diagnostics::from_parse_error`).
    clippy::wrong_self_convention,
    // A `let mut` a loop sets first is written with a value, as every `let` is
    // (`walks.nika`'s `run`); the compiler crate's list allows it too.
    unused_assignments,
    // A value whose type has a rule is held under the type's name while the
    // rule is asked (`input.nika`'s `parseBytesOf`).
    non_snake_case
)]
pub mod parser_runtime {
    include!("../../../packages/parser-generator/runtime/lowered.rs");

    #[allow(unused_imports)]
    use crate::either_text::{IntoEither, IntoEitherMaybe};
    #[allow(unused_imports)]
    use crate::prelude::scalar;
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
    // ([ADR-contracts-v1](../../../docs/specification/adr/adr-contracts-v1.md) D1): the emitter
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
    // `hint::here` (ADR-hint-here-v1).
    pub use crate::hint;
    // `parsing::Symbol`, `parsing::InternerContext`: a grammar's names.
    pub use crate::parsing;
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
    // (ADR-testing-v1).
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
    // ([ADR-c-boundary-v2](../../../docs/specification/adr/adr-c-boundary-v2.md) D8): a program
    // that declares `fn getenv(name: &[u8]) -> CStr` has to be able to name
    // it, and until [ADR-313](../../../docs/specification/adr/adr-313.md)
    // decides what the prelude is, this is how a name reaches a program.
    pub use crate::foreign::CStr;
    pub use crate::fs;
    // **The socket `std` lends** (ADR-net-serve-v1 D1). Here for `fs`'s reason: a module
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
    // **A pattern searched** (ADR-regex-v2). Here for `net`'s reason: a module
    // reached through its prefix has to be in scope in the generated file.
    pub use crate::regex;
    // **A value set once and read by view**, `lock::Once[T]`
    // ([ADR-once-field-v1](../../../docs/specification/adr/adr-once-field-v1.md)).
    // Here for `net`'s reason: a module reached through its prefix has to be in
    // scope in the generated file.
    pub use crate::lock;
    // **What a parse fails with**
    // ([ADR-grammar-actions-v1](../../../docs/specification/adr/adr-grammar-actions-v1.md) D4): written bare,
    // like `Overtaken`, because a program never writes a path to it — it
    // arrives in a `catch`, and the generated file has to find it there
    // without a `use` the program did not write.
    pub use crate::fixed::Fixed;
    // **How `Ord`'s `compare` answers** (ADR-traits-order-v1 D1): the standard library's
    // own, bare, so `Ordering::Less` resolves where the program wrote it.
    pub use crate::grammar::{Expected, ParseError};
    pub use crate::hash::{TrustedMap, TrustedSet};
    // `bigint::BigInt::of(7)` after `use std::bigint` (Part I 2.2, #2706).
    pub use crate::bigint;
    // `path::is_component(name)` (ADR-raw-sinks-1 D14). Here for `net`'s
    // reason: a module reached through its prefix has to be in scope in the
    // generated file.
    pub use crate::path;
    pub use std::cmp::Ordering;
    // **What an `impl Hash`'s `hash` feeds** (ADR-010 D12): any hasher of the
    // standard library's, behind the `mut` reference the parameter lowers to.
    pub type Hasher<'a> = dyn std::hash::Hasher + 'a;
    // `hash::crc32c` (ADR-371 D5).
    pub use crate::hash;
    // `target::has(target::Instruction::Crc32c)` (ADR-371 D6).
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
