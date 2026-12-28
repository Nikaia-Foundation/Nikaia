Result: done
Tests: the known defect printed lowered Rust for all five unlabelled guard shapes on the old binary and passes after the fix (`nikaia test --known` moved it into `tests/`); 61 selected `tests/compiler` programs (grammars with guards, plus `lowered_digest_names_its_set`) passed with `--both-settings`; `nikaia grammars` gave 57 files with the same tree, 0 that differ; a throwaway two-package project printed ``expected `below(d as T as i64, LIMIT)` `` (not pinned by a test)
Gate: green
Deviation: the fix is in `node_numbers.nika`, not in the suspected `emit_grammar.nika`, because there the condition still has its span and no copy has yet put a type or package path into it; it needed one new argument in Rust (`crates/nikaia/src/parser/mod.rs`), which hands the source to that pass
Found: `written_expression` (`crates/nikaia-compiler/src/written.nika`) writes a cast as `…`, so `assert(s == "a\"b\n" || c == '\'' && x as i64 > 3)` is reported as ``error[NK1300]: `assert(s == "a\"b\n" || c == '\'' && (…) > 3)` is not proved``; the `[…]` and `(…)` entries in many `.bounds` files probably come from the same gap (not checked)
Needs: none
Changelog: A grammar guard without a text, `if(cond)`, now names its condition as you wrote it in the parse error, not the Rust it is lowered to.
Issue: wrong I7, the suspected place `emit_grammar.nika` is not where guards are written: that is `emit_pattern.nika`, and the fix belongs in the numbering pass
Owner: none
Comment: none
Friction: weighing three places for the text (`written_expression`, the parser, a cut by span in the emitter) before finding that the numbering pass has both the spans and the uncopied condition
Pushed: local 7ad5eb2a58561aa0b6a139059cd6cfe7cf860552
Commit: A guard without a text names its condition as written in the parse error (Fixes #4897)
Files: tests/compiler/tests/known/a_guard_without_a_text_names_its_condition_as_written.nika tests/compiler/tests/known/a_guard_without_a_text_names_its_condition_as_written.stdout crates/nikaia-compiler/src/ast.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/node_numbers.rs crates/nikaia-compiler/src/lowered/parser_compare.rs crates/nikaia-compiler/src/lowered/parser_grammar.rs crates/nikaia-compiler/src/lowered/toml.rs crates/nikaia-compiler/src/node_numbers.nika crates/nikaia-compiler/src/parser_compare.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/ip_address.rs crates/nikaia/src/parser/mod.rs tests/compiler/tests/a_guard_without_a_text_names_its_condition_as_written.nika tests/compiler/tests/a_guard_without_a_text_names_its_condition_as_written.stdout

> A guard without a text now names its condition as you wrote it in the parse error (#4897). The issue's probe prints ``expected `s.bytes.len() > 2` `` instead of `s.as_bytes().len() > 2`. Nothing is left to do on the issue.
> 
> **Cause and fix**
> - The emitter passed such a guard on without a text, so the grammar engine printed the Rust condition it had been given.
> - The numbering pass in `node_numbers.nika` runs right after parsing. It now takes the condition's own source text and stores it as what the guard expects.
> - This happens before a rule is copied for a type or into another package, so the message says `d as T < 5 as T`, not the copy's `i64`. A condition spread over several lines is shown on one line.
> - The only Rust change is one extra argument in `parser/mod.rs`, which hands the source text to that pass.
> 
> **How I checked it**
> - I committed the known defect first; the old compiler printed the wrong text for all five unlabelled guard shapes in it. After the fix, `nikaia test --known` moved it into `tests/` as `a_guard_without_a_text_names_its_condition_as_written`. It covers a property, a cast in a typed rule, a lambda, a condition over two lines, and input as `Bytes`.
> - All 61 selected tests pass at both settings: the programs whose grammars use guards, plus the lowered-digest check.
> - The Rust and Nikaia grammars still build the same trees for 57 files.
> - A throwaway two-package project also printed the condition as written. That case is not pinned by a test.
> - Clippy, pre-push and the unproved check are green.
> 
> **Also seen, not fixed:** `written_expression` in `written.nika`, which writes the condition into `assert` messages, prints `…` for a cast. For example, `assert(s == "a\"b\n" || c == '\'' && x as i64 > 3)` is reported with `(…) > 3`. The `[…]` entries in many `.bounds` files probably come from the same gap. Fixing it would probably change those pinned files, so it needs its own issue.
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
