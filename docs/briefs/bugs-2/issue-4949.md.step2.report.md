Result: done
Files: crates/nikaia-compiler/src/check_numbers4.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_lambda_whose_value_is_a_plain_literal_is_summed.nika tests/compiler/tests/known/a_lambda_whose_value_is_a_plain_literal_is_summed.stdout tests/compiler/tests/a_lambda_whose_value_is_a_plain_literal_is_summed.nika tests/compiler/tests/a_lambda_whose_value_is_a_plain_literal_is_summed.stdout tests/compiler/tests/a_lambda_literal_past_the_sums_type_is_refused.nika tests/compiler/tests/a_lambda_literal_past_the_sums_type_is_refused.stderr
Commit: check: a lambda whose value is written in literals only walks an open number, so its sum is typed
Body: `map(fn(x) { 1 })` handed on no open number, since `open_lambda_value` (check_numbers4.nika) knew only a value made of one. A value of literals only now gets an entry of its own, as a receiver written in literals has (`literals_placed`, shared with `open_receiver_placed`). No Rust written by hand.
Fixes: #4949
Tests: see the run's report
Gate: green
Changelog: Fixed: a sum over a lambda whose value is a plain literal | `xs.iter().map(fn(x) { 1 }).sum()`, and the same with an `if`, a `match`, `zip`, `par_iter()` or a range, no longer ends in an internal compiler error; a literal that does not fit the type the sum is asked for is NK1116.
Reviewed: 7dfd819ff856398f4bb63df692490aa80ed99cbf8dd4cbdd5daa8ac2e6984e51
Pushed: local 7d4281446e00331bb2038a211223b4baedb4df2e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
