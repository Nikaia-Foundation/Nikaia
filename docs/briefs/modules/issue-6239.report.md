Result: done
Tests: `nikaia test --known --filter an_error_of_a_dependencys` failed before the fix (NK1343, module `rows` is private) and passed after it, and moved the test into `tests/`; the 20 `tests/compiler` programs that use `directory_packages` or `directory_kinds` passed with `--both-settings`; clippy finished without errors; the second `lower-std` changed nothing
Gate: green
Deviation: the app still writes `lib::rows::Low`, not `lib::model::rows::Low` as the Found line expects, because checker and ledger name a directory by that one word throughout, so the crate root now offers the word with `pub use`; the fix commit also corrects the known defect's fixture and expected output, whose `two(0)` failed in `rows` before it reached the second directory's error
Found: in a dependency `lib` with `src/left/cells/` and `src/right/cells/`, `use right::cells` and `pub fn back(n: i64) -> i64 throws { return cells::load(n) }` in `src/lib.nika` pass `nikaia check` in `lib`, but `nikaia run` of an app that uses it says `error[NK1245]: The compiler can't tell what type `cells::load(n)` is.`; the same `use` in a program's own package runs, and so does `use right::cells as right_cells` in the dependency
Found: `lib::go(0) catch { match error { lib::rows::Low { n } => { n } } }`, where `rows::Low` of the nested directory is the only error, says `error[NK1151]: This `match` doesn't handle `else`.`; with an `else` arm it runs but warns `Unreachable pattern.`; with the error in the dependency's root the `match` needs no `else`
Found: `use lib::model::rows` is refused with NK1337 and the help `Write `use lib`, and `lib::model::rows` where you need it.`, but `lib::model::rows::load(1)` then says `error[NK1245]: The compiler can't tell what type `lib::model::rows::load(1)` is.`, while the checker accepts `lib::rows::load(1)`
Needs: supervisor decision: by which name does a program reach a directory of a dependency, `lib::rows` as the checker takes it or `lib::model::rows` as the help of NK1337 says? I found no answer in ADR-286 D37-D40
Changelog: A program that uses a package whose nested directory declares an error type now builds when that error reaches it, instead of stopping with an internal compiler error (NK1343).
Issue: broke I5, the Found gave no probe, only a description; its expected name `lib::model::rows::Low` is not one the checker accepts
Owner: none
Comment: #6138, the word of a nested directory (`rows` for `model::rows`) is now a `pub use` in its crate's root, so a using crate can name it; the three Found lines above concern its directory packages too
Friction: running `nikaia fmt` on `modules.nika` reflowed a hunk that was not mine, seen only after the first `lower-std` had started, so I stopped that cycle and started it again
Pushed: local 7e722bf5f2cb94618e89c8d046cadc75d560a91b
Commit: A nested directory's word is a public name of its crate (Fixes #6239)
Files: tests/compiler/directory_packages/nested_error/app/nikaia.toml tests/compiler/directory_packages/nested_error/app/src/main.nika tests/compiler/directory_packages/nested_error/lib/nikaia.toml tests/compiler/directory_packages/nested_error/lib/src/left/cells/cells.nika tests/compiler/directory_packages/nested_error/lib/src/lib.nika tests/compiler/directory_packages/nested_error/lib/src/model/model.nika tests/compiler/directory_packages/nested_error/lib/src/model/rows/rows.nika tests/compiler/directory_packages/nested_error/lib/src/right/cells/cells.nika tests/compiler/tests/known/an_error_of_a_dependencys_nested_directory_reaches_main.nika tests/compiler/tests/known/an_error_of_a_dependencys_nested_directory_reaches_main.stdout crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/modules.nika tests/compiler/tests/an_error_of_a_dependencys_nested_directory_reaches_main.nika tests/compiler/tests/an_error_of_a_dependencys_nested_directory_reaches_main.stdout
Fixes: #6239

> An error type declared in a dependency's nested directory (`lib/src/model/rows/`) now reaches the app's `main` without the internal compiler error. The issue is finished in two local commits, the known defect alone and then the fix with `Fixes #6239`.
> 
> **Cause:** the app writes `lib::rows::Low` because a package's ledger names a directory by one word: `rows` for `model::rows`, or `left_cells` where two directories are both called `cells`. The dependency's crate root had that word only as a private `use`, so rustc refused it.
> 
> **Fix:** that import in the crate root is now `pub use` (`modules_nested_named` in `modules.nika`). The imports inside each directory's own module stay private.
> 
> **How I checked it:**
> - The new test `an_error_of_a_dependencys_nested_directory_reaches_main` failed before the fix with this NK1343 and passes now; `nikaia test --known` moved it into `tests/`. It covers one error, a set of two errors from two directories, and two directories with the same last name.
> - All 20 tests that use the directory fixtures pass under both settings.
> - Clippy and pre-push are green, including the 1501 expectation tests. A second `lower-std` changed nothing.
> 
> **Different from the issue:** the app still writes `lib::rows::Low`, not `lib::model::rows::Low`. The checker and ledger use the short word throughout, so I made that name reachable instead of changing the scheme. In the fix commit I also corrected my fixture and its expected output, because its second case never reached the second error.
> 
> **Also broken, not touched:**
> 1. **Second-level name clash in a dependency:** with `src/left/cells/` and `src/right/cells/` in `lib`, this is refused with NK1245 when an app builds it, though `nikaia check` in `lib` accepts it. The same code in a program's own package works, and so does `use right::cells as right_cells`.
>    ```
>    use right::cells
>    pub fn back(n: i64) -> i64 throws { return cells::load(n) }
>    ```
> 2. **`match` on such an error wants a needless `else`:** where `Low` is the only error, this gets NK1151. Adding `else` then brings rustc's "Unreachable pattern" warning. If the error sits in the dependency's root, no `else` is needed.
>    ```
>    lib::go(0) catch { match error { lib::rows::Low { n } => { n } } }
>    ```
> 3. **NK1337 gives advice that doesn't work:** for `use lib::model::rows` it says to write `use lib` and then `lib::model::rows`, but `lib::model::rows::load(1)` is refused with NK1245. The checker accepts `lib::rows::load(1)`. I found nothing in ADR-286 D37–D40 on how a program names a dependency's directory, so that may need a decision.
