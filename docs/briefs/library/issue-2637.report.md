Result: blocked, on calling a trait function without `self` through a type parameter's bound (`T::from_word(word)` under `[T: Word]`); step 1 is committed as 8cfb98b7, steps 2 (`Words`, `Word`) and 3 (delete `cli.rs`) are left
Tests: `nikaia test --both-settings` with the `cli_` filter and six more filters: 14 passed, 0 failed, expected files untouched; `nikaia test --std`: 338 passed, two of them new; `it` tests `contracts::` and two `sysroot::` tests on the final state: 60 passed; full `contracts:: sysroot:: touch_sets::` only on an earlier draft: 99 passed, 1 failed (`the_tools_lower_the_same_on_one_thread_as_on_every_core`, passes on the final state, cause not found); help, usage and exit codes of one program on eight command lines byte-identical to HEAD's `std`; not run: `tests/compiler/grammar_beside` and the two programs in `tests/accepted` whose `main` takes words
Gate: green
Deviation: the code stands in `crates/nikaia-std/src/runtime/cli.nika`, not `src/cli.nika`, because `cli::args` carries a hand-written `provenance` the ledger test refuses in a loose module and `src/cli.nika` would lower onto `src/cli.rs`; one new Rust platform primitive, `env::words()` (ADR-platform-layer-v1, for #557 and #125), although the issue says no new Rust; a non-Unicode argument read through `cli::args()` still ends with status 101 but with a new message
Found: `trait Make { fn make() -> Self? sync }` with an `impl` passes the checker and stops with `error[NK1343]: Internal compiler error.` and `Rustc output: the size for values of type `Self` cannot be known at compilation time.`
Found: `NK1261` says "`ref` is redundant here: a field written `ref String` says what `String` already says." on a field of `runtime/cli.nika` that only compiler-written Rust fills; without the `ref` the field lowers to owned text and `cli.rs` fails with "expected `&str`, found `Text`"
Found: `nikaia check crates/nikaia-std/src/runtime/cli.nika` reported nothing for `assert(args.nth(-1) == null)` in a `test` block, while `lower-std` refused it with "error[NK1194]: An `assert` condition can't change anything."
Needs: supervisor decision: may `T::f(…)` be called through a bound for a trait function without `self`, with its type and `sync` read off the trait; how does an option of type `i32?` read its word, since `T??` does not parse and no `impl … for T?` I tried worked; and may `std` get a platform primitive that ends the program with a status without throwing, for `Words::read`
Changelog: A program that reads an argument that is not Unicode through `cli::args()` now stops with a message that names the argument's position.
Issue: wrong I-number not checked, I did not read docs/issues.md: the issue names `src/cli.nika` as the target, which collides with `src/cli.rs` when lowered and fails the ledger test over `provenance`; it also lacks that `args` and `Words::read` need platform primitives
Owner: none
Comment: #449, the interface types, usage and help are now in `runtime/cli.nika`, while the parsing of the words (`Words`, `Word`) is still Rust and waits for the decision on #2637
Friction: repeated lower-and-build cycles: `cli.rs` was switched before its Nikaia half was lowered, the old compiler did not know the new `std.contracts` entry, and one cycle ran on after `lower-std` had already refused the file
Pushed: local 8cfb98b7e84e04136d8349e8fa96415a092fcd4c
Commit: std::cli's interface, usage, help and args() are written in Nikaia (Part of #2637)
Files: crates/nikaia-std/src/cli.rs crates/nikaia-std/src/env.rs crates/nikaia-std/src/runtime/cli.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/cli.rs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/std.contracts

> **Result: blocked after step 1.** Step 1 is committed as `8cfb98b7`, "std::cli's interface, usage, help and args() are written in Nikaia (Part of #2637)". Steps 2 and 3 need a form Nikaia doesn't have, so `cli.rs` still exists and I left out `Fixes #2637`.
> 
> ## What works now
> `Interface`, `Param`, `Kind`, `Stop`, `usage`, `help`, `args()` and `Args` are Nikaia, and `cli.rs` re-exports them. The Rust that `emit_entry` writes compiles unchanged.
> 
> How I checked it:
> - **Tests:** the four `cli_*` tests named in the issue pass with their expected output untouched. So do ten more that filter in, at both settings. I didn't run `grammar_beside`, whose `main` also takes words, or the two such programs in `tests/accepted`.
> - **Against HEAD's `std`:** one program run with eight command lines (help, missing, wrong and extra words, broken preconditions) gives byte-identical output and exit codes.
> - **New tests:** two `test` blocks in `cli.nika` cover the help text and reading the arguments.
> - **Other checks:** `lower-std` reproduces the lowered files; clippy, pre-push and the unproved-checks census are green.
> - **One unexplained failure:** `the_tools_lower_the_same_on_one_thread_as_on_every_core` failed once on an earlier draft. It passes on the committed state; I didn't find out why it failed.
> 
> ## What stopped me
> **Found:** a trait function without `self` can't be called through a type parameter's bound. `Words::subject[T: Word]` and the other reads need exactly this call.
> 
> ```nika
> trait Word { fn from_word(word: String) -> Self? sync }
> impl Word for i64 { fn from_word(word: String) -> i64? sync { return 4 } }
> fn read[T: Word](w: String) -> T? sync { return T::from_word(w) }
> ```
> 
> This gives `NK1245` (can't tell what type `T::from_word(w)` is) and `NK2202` (it can pause). I found no ADR that refuses it. ADR-295 only covers members reached on a value; ADR-grammar-typed-read-v2 D17 decides `T::from_text(s)`, but only for rules.
> 
> **Needs: supervisor decision** on three points:
> 1. May `T::f(…)` be called through a bound?
> 2. How does an option of type `i32?` read its word? The Rust has `impl Word for Option<T>`. In Nikaia, `T??` doesn't parse, and I couldn't get an `impl … for T?` to work.
> 3. `Words::read` must end the program with status 0 or 2 without throwing, but `process::exit` throws. This probably needs a small platform primitive.
> 
> ## Built differently from the issue
> - **Location:** the code is in `src/runtime/cli.nika`, not `src/cli.nika`. `cli::args` carries a hand-written `provenance`, which the ledger test refuses in a loose module. `src/cli.nika` would also lower onto `cli.rs` itself.
> - **One new Rust primitive:** `env::words()` returns the raw arguments (ADR-platform-layer-v1; list it for #557 and #125).
> - **One changed message:** a non-Unicode argument read through `cli::args()` still ends with status 101, but now says `the program's argument 1 is not Unicode` instead of Rust's `unwrap` text.
> 
> ## Also broken
> - **`-> Self?` in a trait:** the checker accepts it, then rustc refuses it (`NK1343`, `Self` has no known size). Step 2 needs this fixed too:
>   ```nika
>   trait Make { fn make() -> Self? sync }
>   struct A { n: i64 }
>   impl Make for A { fn make() -> A? sync { return A { n: 3 } } }
>   fn main() throws { let a = A::make() ?? return
>     println(a.n) }
>   ```
> - **`NK1261` can mislead:** it calls `ref` redundant on a `ref String` field that only compiler-written Rust fills. Removing it turns the field into owned text, and `std` no longer compiles.
> - **`nikaia check` on a runtime file** reports nothing for a changing call inside an `assert` in a `test` block (`assert(args.nth(-1) == null)`); `lower-std` refuses it with `NK1194`.
