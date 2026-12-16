Result: done
Gate: green
Tests: new tests/compiler/tests/a_small_copy_of_views_takes_self_by_value.nika --both-settings ok; on the binary without this commit (d64ece463's build, 2026-12-16) it printed `fn count(&self)` where `fn count(self)` is expected; tests/compiler --filter copy 43 passed, --filter view 398 passed, --filter a_small_copys_self 1 passed; nikaia test --std --filter grammar_ 21 passed; lower-std fixpoint reached; cargo fmt clean; cargo clippy --all-targets -D warnings clean
Tests: callgrind, harness of #3933 (IDENT run + run_not over 100 KB, rustc release, 2026-12-16): winnow-grammar-rt 2,580,094 Ir, Nikaia's grammar_ascii 2,580,094 Ir (before, #3933's run on 9db5441a5 and unchanged through 8bfb43979: 2,588,094), so the scan takes no more than Rust's; AsciiClass's contains, out_mask, run, run_words, run_not and run_or_wide now take `self`
Tests: step 1 (8bfb43979, a small copy's read-only self by value): probe shape P { a: i64, b: i64 } callee 2 Ir by value against 3 by reference; compiler cost +0.02 % on its test file (see that commit's report)
Deviation: `copy_layout` counts a shared view 8 bytes where it points at a number or a type the program declares, 16 otherwise (a run, text, a `std` type, `ref Array[T, N]`), an upper bound of Rust's; a nullable view counts its tag (24), more than Rust's niche, so it stays by reference
Deviation: a method whose result is a view, or a copy holding one (`copy_holds_a_view`, added with #3938), keeps `&self`: the result could view the by-value self (AsciiClass's `first(self) -> ref Array[..]` and `again(self) -> Class` in the test)
Found: none
Changelog: A small copy of views passes its self by value | A struct of shared views of at most 16 bytes (std's `AsciiClass`, a `ref Array[(u8, u8)]`) takes its read-only `self` by value, so `AsciiClass::run` and `run_not` scan in as many instructions as winnow-grammar-rt's (2,580,094 against 2,580,094 over 100 KB)
Issue: ok by I1-I13
Files: crates/nikaia-compiler/src/check_copies.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_copies.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/grammar_ascii.rs docs/builder-facts-lookup.md tests/compiler/tests/a_small_copy_of_views_takes_self_by_value.nika tests/compiler/tests/a_small_copy_of_views_takes_self_by_value.stdout
Commit: A small copy of views passes its self by value
Fixes: #3939
Reviewed: dbe545174717471cffa63e2c9e7cd43941dd4c1c87efea7540f7eb62d5e34a81
Pushed: local 1cc2baf55a33c4b4af2ab03085ccef32b638931d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
