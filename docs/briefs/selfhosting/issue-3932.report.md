Result: partial, `error.rs` is not started; of `state.rs`, `StateOf` and `InternerOf` are missing; `collect` lacks its `VecDeque` case; a cache's table is not handed on to the next cache. The frame, `ascii`, `span`, the interner, its trait, its cache and `collect` are committed locally (79ec45b320, 81dee279ac, 56a9414d57, 7839fac7cb, f5753f3aea)
Tests: `nikaia test --std --filter parser_runtime::` 33 passed, 0 failed; the five new programs in `tests/compiler/tests` passed at both settings, and on the old compiler they failed (NK1129, NK1343 twice) or hung (two); filters tail 10, recursion 16, rust_trait 12, hasher 11, seeded 10, all passed; run on the final state only, not on each commit in between; no full suite
Gate: green
Deviation: the tests are `test` blocks in the runtime files, not `.nika` programs with `.stdout`, because they reach private items
Deviation: the package is one commit, not one per step, because its lowered index and proofs cover all its files together
Deviation: the interner has its own table and an ordered map instead of lasso, stores each text twice, and `Symbol` has no spare value that packs `Option<Symbol>`
Deviation: new Rust for #557 / #125: `len` and `is_empty` on `List` in `crates/unsafe/task-block/src/list.rs`, wiring and allowed lints in `crates/nikaia-std/src/lib.rs`, wiring in `crates/nikaia/src/main.rs` and `sysroot.rs`
Deviation: wiring went beyond `nikaia.toml` and the README, into scripts, CI, cache keys and two docs, because they must know the new directory; `scripts/competition.nika` also got an option check, because its five older NK1308 warnings turned pre-push red once the file was touched
Found: for a `Copy` type a trait's method that calls the type's own of its name still reaches itself: `impl Table { fn resolve(self, at: i64) -> i64 sync { return self.base + at } }  impl Names for Table { fn resolve(self, at: i64) -> i64 sync { return self.resolve(at) } }` with `struct Table { base: i64, }` ends in `thread 'main' has overflowed its stack`
Found: `set` of a value over 64 KB on a shared value ends the program with exit 101 and no message, in a program that starts a task: `let kept: Locked[Vec[i64]] = Locked([])`, then `kept.set(table)` with 65 536 numbers
Found: a program's trait takes over a `std` type's own method: `trait Up { fn to_uppercase(self) -> i64 sync }` implemented for `String`, then `s.to_uppercase()` gives NK1343
Found: `trait Made { fn empty() -> Self }  fn make[C: Made]() -> C { return C::empty() }` is refused with NK1245
Found: `pub struct Taken { numbers: collections::HashMap[String, i64], }  impl Taken { pub fn new(keep numbers: collections::HashMap[String, i64]) -> Taken { return Taken { numbers: numbers } } }` gives NK1343
Found: `X() with { bits: self.bits }` gives NK1343 where `X` has an `impl Drop`
Found: `let known = m.access fn(n) { n[text]?.clone() }`, then `known ?? f()`, is refused with NK1185 though the value is cloned; `known?.clone() ?? f()` works
Found: NK1308 depends on how a path is written: `let p = dir.join("x")` then `tree(p)` warns, `tree(dir.join("x"))` does not
Found: `scripts/where.nika` run outside the repository fails with `the name leaves the root it was given: .`
Needs: supervisor decision, how does Nikaia say what `error.rs` and `state.rs` need: a written box for a pointer-sized `ParseError`, a constant in a trait, `-> ref mut T` (NK1158), `impl Store[T] for T` (NK1135) and `VecDeque` (NK1171); and may a shared value ask for more than the 64 KB of ADR-327 D5?
Changelog: A trait's method that calls the type's own method of the same name no longer loops forever (`Copy` types excepted), and three programs that failed with NK1129 or NK1343 now build.
Issue: rules-gap, the issue asks for `error.rs` and `state.rs` item for item, but they need forms Nikaia lacks: a written box, a constant and default bodies in a trait, `-> ref mut T`, `impl Store[T] for T`
Owner: none
Comment: #3931, step 6 needs `C::empty()` through a bound, refused today with NK1245; `error.rs` and `StateOf`/`InternerOf` are still missing from step 1, and an interner's cache table is not reused by the next cache
Friction: the table handed on between caches was built, then taken out because of the 64 KB budget, whose failure prints no message; pre-push takes over ten minutes when a compiler file is staged and found the new warnings only at the end
Pushed: local f5753f3aeae6a972219e732019b7169bb9d63ed8
Commit: The parser generator's runtime in Nikaia: frame, ascii, spans, interner, collect (#3932)
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/modules.nika tests/compiler/tests/an_impl_of_a_rust_trait_calls_another_through_a_bound.nika tests/compiler/tests/an_impl_of_a_rust_trait_calls_another_through_a_bound.stdout crates/nikaia-compiler/src/emit_below.nika crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/emit_seeds.nika crates/nikaia-compiler/src/lowered/emit_below.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/emit_seeds.rs tests/compiler/tests/a_made_struct_with_a_private_map_names_its_hasher.nika tests/compiler/tests/a_made_struct_with_a_private_map_names_its_hasher.stdout crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/lowered/project_tests.rs tests/compiler/tests/a_text_s_bytes_beside_lent_bytes_compare.nika tests/compiler/tests/a_text_s_bytes_beside_lent_bytes_compare.stdout crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered/tail_calls.rs crates/nikaia-compiler/src/tail_calls.nika crates/nikaia/src/check.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/check.rs crates/unsafe/task-block/src/list.rs tests/compiler/tests/a_list_keeps_its_own_length_beside_a_trait_s.nika tests/compiler/tests/a_list_keeps_its_own_length_beside_a_trait_s.stdout tests/compiler/tests/a_trait_s_method_hands_over_to_the_type_s_own_of_its_name.nika tests/compiler/tests/a_trait_s_method_hands_over_to_the_type_s_own_of_its_name.stdout .github/workflows/suite.yml crates/nikaia-compiler/src/comptime_bundle.nika crates/nikaia-compiler/src/lowered/comptime_bundle.rs crates/nikaia-compiler/src/lowered/project_test_runs.rs crates/nikaia-compiler/src/lowered/sysroot_cache.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/project_test_runs.nika crates/nikaia-compiler/src/sysroot_cache.nika crates/nikaia-std/src/lib.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.unproved crates/nikaia/src/main.rs crates/nikaia/src/sysroot.rs crates/nikaia/tests/common/mod.rs crates/unsafe/proven-index/src/lib.rs docs/bootstrap.md docs/specification/30-nikaia-tooling.md packages/parser-generator/README.md packages/parser-generator/runtime/ascii.nika packages/parser-generator/runtime/collect.nika packages/parser-generator/runtime/intern_cache.nika packages/parser-generator/runtime/interner.nika packages/parser-generator/runtime/interner_trait.nika packages/parser-generator/runtime/lowered.rs packages/parser-generator/runtime/lowered/ascii.rs packages/parser-generator/runtime/lowered/collect.rs packages/parser-generator/runtime/lowered/intern_cache.rs packages/parser-generator/runtime/lowered/interner.rs packages/parser-generator/runtime/lowered/interner_trait.rs packages/parser-generator/runtime/lowered/span.rs packages/parser-generator/runtime/nikaia.proofs packages/parser-generator/runtime/nikaia.toml packages/parser-generator/runtime/nikaia.unproved packages/parser-generator/runtime/span.nika scripts/ci-changes.sh scripts/commit.nika scripts/competition.nika scripts/drive.nika scripts/pre-push.nika scripts/unproved.nika

> **Issue #3932 is not finished.** The frame, `ascii`, `span`, the interner, its trait, its cache and `collect` are built and committed. `error.rs` and part of `state.rs` are still missing. There are five local commits, none pushed, and none says `Fixes`.
> 
> ## What works now
> - **The frame:** `packages/parser-generator/runtime/` is lowered by `lower-std` and reachable as `nikaia_std::parser_runtime`. Nothing uses it yet, as planned.
> - **Caret display:** an error without a line number now gets the blank gutter that winnow-grammar's `main` has.
> - **Four compiler fixes**, three with one test program and the last with two; all failed or hung on the old compiler:
>   - An impl of a Rust trait can call another through a bound (was NK1129).
>   - A struct whose constructor makes a map for a private field now builds (was NK1343).
>   - `s.bytes() == b` with lent bytes now builds (was NK1343).
>   - A trait's method that calls the type's own method of the same name was compiled into an endless loop. It is fixed, except for `Copy` types (see below).
> 
> **Checks on the final build:**
> - The 33 runtime tests pass, and so do the five new test programs at both settings, along with the neighbouring tests I ran.
> - A second lowering changes nothing, and clippy and pre-push are green.
> - I did not run the full suite, and I tested only the final state, not each commit in between.
> 
> ## What is left, and why
> - **`error.rs`, not started:**
>   - `ParseError` must be pointer-sized, and Nikaia has no written box for that (ADR-246 boxes only types that hold themselves).
>   - `Diagnostics` needs a constant in a trait, for which I found no ADR, and default method bodies, which the specification refuses.
>   - Excerpts, positions, priorities, merging and rendering don't depend on this and can be built next.
> - **`state.rs`:** `StateOf` and `InternerOf` need `-> ref mut T` (NK1158) and `impl Store[T] for T` (NK1135).
> - **`collect`:** the `VecDeque` case is missing, because `std` has no such type (NK1171).
> - **Reusing a cache's table for the next cache:** I built this and took it out. A table can reach 2 MB, but a shared value has 64 KB (ADR-327 D5) and no way to ask for more. The program ends with exit code 101 and no message:
> 
> ```nika
> fn child() -> i64 { return 1 }
> fn main() throws {
>   let kept: Locked[Vec[i64]] = Locked([])
>   let table: Vec[i64] = (0..<65_536).map fn(i) { i as i64 }.collect()
>   kept.set(table)              // ends here, silently
>   let h = async child()
>   println(f"{h}")
> }
> ```
> 
> **These need a supervisor decision:** a written box, constants in traits, the two `state.rs` forms, `VecDeque`, and room for large shared values.
> 
> ## Built differently from the issue
> - The tests are `test` blocks inside the runtime files, not programs with `.stdout`, because they reach private items. `nikaia test --std` runs them.
> - The interner has its own table and an ordered map instead of lasso. It stores each text twice, and `Option<Symbol>` is not packed into the size of a `Symbol`.
> - The whole package is one commit, not one per step.
> - **Rust added (for #557 / #125):** `len` and `is_empty` on `List`, plus wiring in `nikaia-std/src/lib.rs` (including more allowed lints for the lowered code), `main.rs` and `sysroot.rs`.
> - The scripts, CI and cache keys also had to learn the new directory. In `scripts/competition.nika` I added an option check, because five older NK1308 warnings turned pre-push red once I changed that file.
> 
> ## Other things I saw broken
> - **`Copy` types still call the trait's method.** This overflows the stack; before my fix it hung. The test notes that it doesn't cover this:
> ```nika
> trait Names { fn resolve(self, at: i64) -> i64 sync }
> struct Table { base: i64, }
> impl Table { fn resolve(self, at: i64) -> i64 sync { return self.base + at } }
> impl Names for Table { fn resolve(self, at: i64) -> i64 sync { return self.resolve(at) } }
> fn ask[N: Names](names: N, at: i64) -> i64 sync { return names.resolve(at) }
> fn main() throws { println(f"{ask(Table { base: 40 }, 2)}") }
> ```
> - **A program's trait can take over a `std` type's method.** With `trait Up { fn to_uppercase(self) -> i64 sync }` implemented for `String`, `s.to_uppercase()` fails with NK1343.
> - **`Self` from a bound is refused (NK1245).** Step 6 of #3931 needs this: `trait Made { fn empty() -> Self }  fn make[C: Made]() -> C { return C::empty() }`
> - **A constructor that takes a map for a private field fails with NK1343:**
> ```nika
> pub struct Taken { numbers: collections::HashMap[String, i64], }
> impl Taken { pub fn new(keep numbers: collections::HashMap[String, i64]) -> Taken { return Taken { numbers: numbers } } }
> ```
> - **`X() with { bits: self.bits }`** fails with NK1343 when `X` has an `impl Drop`.
> - **A cloned value is refused with NK1185:** `let known = m.access fn(n) { n[text]?.clone() }`, then `known ?? f()`. Writing `known?.clone() ?? f()` works.
> - **NK1308 depends on how the path is written:** `let p = dir.join("x")` followed by `tree(p)` warns, but `tree(dir.join("x"))` does not.
> - **`scripts/where.nika` fails outside the repository** with "the name leaves the root it was given: .".
