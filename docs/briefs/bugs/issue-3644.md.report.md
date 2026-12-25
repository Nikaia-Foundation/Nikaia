Result: done
Files: crates/nikaia-compiler/src/check_arith.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arith.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_span_times_a_literal_above_i32_takes_the_ledgers_u32.nika tests/compiler/tests/a_span_times_a_literal_above_i32_takes_the_ledgers_u32.nika tests/compiler/tests/known/a_span_times_a_literal_above_i32_takes_the_ledgers_u32.stdout tests/compiler/tests/a_span_times_a_literal_above_i32_takes_the_ledgers_u32.stdout tests/compiler/tests/known/a_span_times_a_literal_above_u32_is_refused.nika tests/compiler/tests/a_span_times_a_literal_above_u32_is_refused.nika tests/compiler/tests/known/a_span_times_a_literal_above_u32_is_refused.stderr tests/compiler/tests/a_span_times_a_literal_above_u32_is_refused.stderr
Commit: An open number beside a library type is the number its ledger asks
Body: `span * 4000000000` lowered its literal as `4000000000i64` (rustc NK1343) and `span * 5000000000` passed the checker: the literal was measured and typed against `time::Duration`, never against the ledger's `* u32`. New `arith_library_number_asked` (check_arith.nika) gives that number type; `check_core_ops_binary` and `check_core_stmt_assign` (compound) ask the literal or open name for it, so it is written `u32` or refused NK1116 (Part I 2.4). Shapes: `a * L`, `L * a`, `a / L`, `a *= L`, `let n = L; a * n`.
Fixes: #3644
Changelog: A span times or divided by a literal above an i32 (`d * 4000000000`) builds as the ledger's u32, and one above a u32 is refused with NK1116 instead of an internal compiler error.
Reviewed: 0f45c7aea973eec1b70f1338bfcadf6f5f2abf5442ab15550c4c3dffe9a99416
Pushed: local 5b61b24bd47d360d731b801478534fd61688e75f
Tests: probes a*4e9, 4e9*a, a/4e9, a*=4e9, let n=4e9; a*n print the spans and a*5e9, 5e9*a, a*=5e9, let n=5e9 refuse NK1116 (all NK1343 or accepted on $NIKAIA_OLD); both new tests failed on HEAD (known/) and passed after (nikaia test --known moved them); --filter span/literal/compound/duration/ledger/operator green except parser_grammar_literals (fails on $NIKAIA_OLD too, red on develop) and drive_ledgers_tree (failed once under load, green on rerun); cargo fmt, clippy -p nikaia-compiler, pre-push incl. expectations (965) green
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 766M, / 44G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
