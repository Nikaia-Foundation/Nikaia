1. **Cost:** little overall; the longest step was the one `logic` program test (2m30s), followed by the pre-push run.
2. **Looked up:** only the guard's rule, in `crates/nikaia/tests/it/range_spelling.rs`; the failing line in `suite.log` already named the file and lines.
3. **Checks:** `range_spelling::`, the `logic` program test and pre-push were all useful. The `cargo build` was a no-op (0.09s), and clippy and `fmt` were not needed for a `.nika`-only loop-head edit.
4. **One change:** the builders' short checks, or pre-push, should run `range_spelling::` when a `.nika` file is staged, so this never reaches QA.
5. **Issue:** `complete`.
6. `Fact: Core | A `for` head in any tree `.nika` may not use `..` (it `range_spelling` refuses it even where inclusive is meant): write `a..<b + 1`, and pre-push does not catch this.`
7. `Fact: none`
