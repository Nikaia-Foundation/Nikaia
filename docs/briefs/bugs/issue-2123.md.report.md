Result: done
Files: crates/nikaia-std/src/compiler/check_compare.nika crates/nikaia-std/src/compiler/check_crossings.nika crates/nikaia-std/src/compiler/check_core_ops.nika crates/nikaia-std/src/compiler/lowered/check_compare.rs crates/nikaia-std/src/compiler/lowered/check_crossings.rs crates/nikaia-std/src/compiler/lowered/check_core_ops.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/std.contracts docs/specification/30-nikaia-tooling.md tests/compiler/tests/an_order_on_a_type_without_one_is_refused.nika tests/compiler/tests/an_order_on_a_type_without_one_is_refused.stderr tests/compiler/tests/an_order_on_a_type_with_one_runs.nika tests/compiler/tests/an_order_on_a_type_with_one_runs.stdout
Commit: Refuse `<` on a type with no order in the checker (NK1188)
Body: Probe on HEAD f51cf7e21: `struct P { x: i64 }` with `a < b`, and `target::Instruction::Crc32c < target::Instruction::Bmi2`, both gave NK1343 (rustc: `<` cannot be applied / no `PartialOrd`); Part I *`Eq` and `Ord`* says a declared struct or enum is `Ord` only through `impl Ord`. Cause traced: the ordering branch of `check_core_ops_outcome` (check_core_ops.nika) asked only `an_operator_needs_a_bound` (type parameters), while `==` also asks `check_crossings_a_type_that_does_not_compare`; nothing asked whether a concrete type orders. Fix: new `CompareStrength::Ranks` in check_compare.nika (`Ord` with the floats let in, i.e. Rust's `PartialOrd`), `CheckComparable::ranks`, `compare_order_refusal`, and `check_crossings_a_type_with_no_order` called from the ordering branch (type parameters left to NK1248). `time::Duration` and `time::Instant` get `orders = true` in std.contracts (Rust `Ord`; `elapsed() >= 30.millis()` is used by tests). Now: NK1188 "You can't order two `P` values with `<`." for P, a declared enum and `target::Instruction`.
Fixes: #2123
Pushed: local 1fdfe344d6192a3f06b73b082738a7b222742d6b
Tests: new an_order_on_a_type_without_one_is_refused (failed on $NIKAIA_OLD: NK1343, passes now) and an_order_on_a_type_with_one_runs, both --both-settings green; tests/compiler filters order (14), compar (34), sort (12), time (51) green; new binary's lower-std refuses nothing; cargo fmt, clippy
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `<`, `<=`, `>`, `>=` on a type with no order (a struct or enum without `impl Ord`, a library type whose ledger lacks `orders`) is now refused by the checker with NK1188 instead of reaching rustc; floats keep `<`; `time::Duration` and `time::Instant` are ordered. NK1188's row in the code table now covers ordering too (no new code taken).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 560M, 17G free, no new entry over 100 MB)
Reviewed: f5615a4892d4b5bd0da7250fffb0cb4369a2af06c4e87def50ceb6a14de8280c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
