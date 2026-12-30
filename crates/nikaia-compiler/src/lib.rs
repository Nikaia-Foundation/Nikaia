//! **The compiler's Nikaia** (ADR-294, #3660): every `.nika` in this
//! directory is one package, which `nikaia lower-std` lowers into
//! `lowered.rs` and `lowered/`. A crate of its own, depending on `nikaia-std`
//! and never the other way round (ADR-002 D4): a program's `std` neither holds
//! nor compiles it, and only `crates/nikaia` depends on it.
//!
//! **Nothing in here is offered to a program**: `std.contracts` does not name
//! it, and the compiler - which is Rust - reaches it as an ordinary Rust crate
//! (ADR-rust-boundary-1 D16). That is the whole interface: a call. `use
//! std::compiler` in a Nikaia program is a toolchain name (NK1186's note).
//!
//! **Clippy reads what the emitter wrote**, and one lint is allowed here
//! because the Rust it would ask for is not one Nikaia can say:
//! `explicit_counter_loop` (Rust 1.98) wants a counter kept beside a `for`
//! written as `(start..).zip(…)`, and a Nikaia `for` walks one sequence while a
//! `let mut` counts - which the emitter lowers as written, correctly
//! (`template.nika`'s `here`). Every other lint still holds the lowered code,
//! and has moved a `.nika` to a better line before (`ref Array` for a list only
//! read, 0.0.252).
//!
//! **And `clone_on_copy`, for as long as ADR-294 D9.1 is half built.** A type
//! whose every part is a copy derives `Copy` (0.0.264), and the language does
//! not yet read its values as copies: a `.nika` that keeps one past a move
//! writes `.clone()` (`template.nika`'s `at.clone()`), as it must, and the Rust
//! below calls that a clone of a copy. When the checker reads the copy, the
//! `.clone()` is not written and this goes.
//!
//! **And `manual_map`, for a `?.` on a method**
//! ([ADR-278](../../../docs/specification/adr/adr-278.md)): the reach is a
//! `match` below because a method may pause or fail, and neither an `.await`
//! nor a `?` works inside the closure `.map` takes. Where the method does
//! neither, the `match` is the same thing written longer, which is what the
//! lint says (`ty.nika`'s `result?.text()`, ADR-294).
//!
//! **And eight that say how the lowering writes, not what it does**
//! (`ledger.nika`'s reader, ADR-294 step (c)): a written `return` at a
//! function's end, `Ok(f()?)` where a failure passes through unchanged, a
//! closure around a constructor for `??`'s fallback, a `match` over a
//! reach that a `?` would say shorter, and a `ref Vec[T]` parameter that
//! `Vec::contains` is described on, and `c >= 'a' && c <= 'z'`, which is how
//! the language writes a range test, a copied binding handed straight back
//! (`Ty::Named { view, .. } => view` is `let view = *view; view`), and a
//! `match` with one pattern beside an empty `else`, which is how the language
//! writes what Rust calls `if let` (`ty.nika`'s walks, ADR-294 step (d)). Each
//! is the same machine code as the shorter spelling. So is `&*value` where the
//! grammar's input is already a view (`grammar::parse`, 0.0.297): the
//! lowering writes one form for owned text, a mapping and a view alike.
//!
//! **And two rustc lints about code the author wrote and the lowering kept**
//! (#565): `let mut s = init` followed by branches that always assign `s`
//! (`unused_assignments`), and a `while true { … return … }` followed by the
//! `return` that ends the function (`unreachable_code`). Both are valid
//! Nikaia, so a move should not have to write around them.
//!
//! **And `unused_mut`**, for a list whose `drain()` is its last use: Nikaia
//! asks for `let mut` there, and the lowering writes `into_iter()`, which needs
//! none (`keeps.nika`'s `bodies`).
//!
//! **And `unreachable_patterns`**, for the `else` a `match` over a struct's one
//! pattern must still write (`emit_core_below.nika`'s `SelectArm`).
//!
//! **And `unused_variables`** for the parameters every `emit_core_*` method
//! takes alike (`world`, `scope`, ..., E9) whether or not its body reads them.
//!
//! **And `never_loop`**, a lint that denies by default: `for b in text.bytes()
//! { …; break }` reads the first element: valid Nikaia, lowered as written,
//! and the loop is what the author wrote (#586).
//!
//! **And `unnecessary_unwrap`**: a local a `null` test proved is read as
//! `.as_ref().unwrap()` after the test (ADR-382, Consequences), which rustc
//! checks again; the test is the program's, the unwrap the lowering's.
//!
//! **And `map_clone`**: `.map(fn(x) { x.clone() })` lowers as written, the
//! house style of `tools/*.nika` (P5d's `project_check_check`).
//!
//! **And `dropping_references`**: `match table { null => {}, table => … }`
//! gives the arm's `table` the name of the one matched on, and the early free
//! of the outer one is written there, on the arm's view (`modules.nika`'s
//! `modules_uses`). It frees nothing; the value goes at the end of its scope.
//!
//! **And `needless_as_bytes`**: `text.bytes.len()` lowers as
//! `text.as_bytes().len()` (`sysroot_package.nika`, S1).
//!
//! **And `map_identity`**: `.map(fn(w) { w.to_string() })` into a list the
//! tiers decide is of views lowers its body to `w` (`view_changes.nika`'s
//! `vc_part_of`, #942).
//!
//! **And `unnecessary_cast`**: `for (at, arg) in args.iter().enumerate()`
//! then `sources.push(at as i64)` lowers the `as i64` over an `i64` already
//! (`text_tiers.nika`, ADR-views-v5 D15).
//!
//! **And `unused_parens`**: `let code = read.code ?? return ..` over a `let`
//! of a `Type` lowers to `match (*read.code) { .. }` (`declared.nika`'s
//! `written_ty`, ADR-views-v5 D14).
//!
//! **And `manual_is_multiple_of` and `manual_clear`**: the solver's
//! `l % 2 == 0` (a literal's sign) and `watch.truncate(0)` lower as written
//! (`sv_sat.nika`, `sv_check.nika`, #1285).
//!
//! **And `no_effect`, `eq_op` and `collapsible_if`**: `packages/json`, lowered
//! into `compiler::json` (#1163), keeps a `()` statement and its finite test
//! `x - x != 0.0`; an `if` whose whole body is an `if` lowers as written
//! (`bounds_rules.nika`'s `rules_exit`, #1330).
//!
//! **And `get_first`**: `args.get(0) ?? return null` lowers as written
//! (`trust.nika`'s `first_literal`, #2216); `.first()` there lowers a
//! `ref` binding Rust refuses under a reference.
//!
//! **And `manual_unwrap_or`**: `fs::exists(p) catch { false }` lowers as a
//! `match` (`project_members.nika`'s `project_members_rust_file`, #2233).
//!
//! **And `result_large_err`**: an error enum a `.nika` throws holds its values
//! in place, and Nikaia has no `Box` to write around a large one
//! (`modules.nika`'s `ModulesRefusal::Found`, which carries a `Finding`, #1364).
//!
//! **And `blocks_in_conditions`**: `high.narrowing_div_rem(low, d) ?? return
//! null` lowers the call as a block (it names the wide value once) inside the
//! `match` of `??` (`sv_num.nika`, #2013).
//!
//! **And `match_single_binding`**: a text formatted only to be compared
//! (`p.starts_with(f"{a}[")`) is checked in place in a one-arm `match` that
//! keeps a formatted hole's temporary alive, which a `let` would drop
//! (`bounds_walk.nika`'s `bounding_in_elements`, #2405).
//!
//! **And `if_same_then_else`**: the two `else if` arms of `views.nika`'s
//! source scan push the same name for different conditions, each with its
//! own comment (#2478).
//!
//! **And `unused_unsafe`**: a proven sum whose operand is a proven read
//! (`start += lines[line].len()` once the walk bounds an inner list's length,
//! `lsp.nika`, #3285) lowers as an `unsafe` block inside another.
//!
//! **And `unit_arg`**: `self.stream?.take(self.steps)` calls a method that
//! returns nothing and lowers as `Some(…)` around that call (`sv_proof.nika`).

// **No `unsafe` here** (ADR-218): each lowered file's module takes
// `#[allow(unsafe_code)]` for the emitter's `nikaia_std::proven` calls at a
// proved site (ADR-218 D5); hand-written Rust here stays under the `deny`.
// The rules of `parser_grammar.nika` call one another deeper than the default
// 128 instantiations, as the Rust grammar's do in `nikaia` (#4032).
#![recursion_limit = "512"]
#![deny(unsafe_code)]
#![allow(
    unused_unsafe,
    dropping_references,
    clippy::if_same_then_else,
    clippy::needless_bool,
    clippy::match_single_binding,
    clippy::blocks_in_conditions,
    clippy::get_first,
    clippy::result_large_err,
    clippy::no_effect,
    clippy::eq_op,
    clippy::op_ref,
    clippy::collapsible_if,
    clippy::possible_missing_else,
    clippy::map_identity,
    clippy::manual_is_multiple_of,
    clippy::manual_clear,
    unused_parens,
    clippy::unnecessary_operation,
    unused_assignments,
    unused_mut,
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
    clippy::manual_find,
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
    clippy::iter_nth,
    clippy::len_without_is_empty,
    clippy::unit_arg,
    // A `catch` that only jumps lowers to `if let Ok(_) = … {} else`.
    clippy::redundant_pattern_matching,
    // The same with an empty handler: `else { }`.
    clippy::needless_else,
    clippy::manual_swap,
    clippy::while_immutable_condition,
    clippy::unneeded_wildcard_pattern,
    clippy::let_unit_value,
    clippy::identity_op,
    clippy::unnecessary_cast,
    // A `??` over a call's view: `.unwrap_or_else(|| fallback)`.
    clippy::unnecessary_lazy_evaluations,
    clippy::vec_init_then_push,
    clippy::manual_split_once,
    clippy::cmp_owned,
    clippy::should_implement_trait,
    clippy::deref_addrof,
    clippy::needless_lifetimes,
    // An option of a view of a list is written `.map(|run| &run[..])` whether
    // it holds a `&Vec<T>` or a `&[T]` (#5498).
    clippy::redundant_slicing,
    // A Nikaia type has no `Default`; its `new` is the only way to one.
    clippy::new_without_default,
    // A `match` of truth values stays the `match` it was written as.
    clippy::match_like_matches_macro,
    unreachable_patterns
)]

// **One package** ([ADR-294](../../../docs/specification/adr/adr-294.md)):
// every `.nika` in `src` shares one namespace, as the files of a
// package do, and `nikaia lower-std` lowers them into `lowered.rs`. At its
// end stands one module per file - `nikaia_compiler::ty`, `::ledger` - naming
// what that file offers, so a Rust caller still says which file a name is
// in. What follows the `include!` is the Rust that Nikaia cannot say, by
// the file it serves; `SYSROOT_PACKAGE_HAND_WRITTEN` puts its names in that
// file's module.
include!("lowered.rs");

/// The text tiers' conversions, which a lowered `String` local reassigned
/// from a view calls (`rest = rest.strip_prefix(..).into_either()`), and a
/// list of texts collected from views (`.either_items()`, #1396): a
/// program gets them from its own prelude, a tool has none (#563).
#[allow(unused_imports)]
use nikaia_std::either_text::{EitherItems, EitherPairs, IntoEither, IntoEitherMaybe};

/// `scalar`, which the lowered files write for one character (ADR-320).
#[allow(unused_imports)]
use nikaia_std::prelude::scalar;

/// `s.quoted()`, Rust's `{:?}` of a text (#804): a tool has no prelude.
#[allow(unused_imports)]
use nikaia_std::text::TextQuoted;

/// How a false `assert` of a `test` block prints its operands (#1147): the
/// lowering writes `.shown()`, and a tool has no prelude to bring it.
#[allow(unused_imports)]
use nikaia_std::abort::{ShownByDebug as _, ShownByNothing as _};
/// What a function that calls a grammar's entry throws, by the bare name the
/// lowering writes: a program's prelude brings it.
#[allow(unused_imports)]
use nikaia_std::grammar::{Expected, ParseError};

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
/// The error is [`nikaia_std::grammar::ParseError`], already rendered: a
/// headline, the line with a caret under it, and what else was possible
/// there.
pub fn file(
    text: &str,
) -> Result<nikaia_std::block::List<RustItem<'_>>, nikaia_std::grammar::ParseError> {
    use winnow::Parser;
    let mut stream = winnow_grammar::ParseInput::<()> {
        state: winnow_grammar::ParseContext::<()>::default(),
        input: winnow::stream::LocatingSlice::new(text),
    };
    Rust::parse_file()
        .parse_next(&mut stream)
        .map_err(|error| nikaia_std::grammar::failed(error.render(text), error))
}
