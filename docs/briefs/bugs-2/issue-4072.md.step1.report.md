Result: done
Files: crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_lambda_whose_last_statement_leaves_is_its_returns_type.nika tests/compiler/tests/a_lambda_whose_last_statement_leaves_is_its_returns_type.stdout tests/compiler/tests/a_lambda_that_returns_text_and_a_number_is_refused.nika tests/compiler/tests/a_lambda_that_returns_text_and_a_number_is_refused.stderr
Commit: A lambda whose last statement leaves is of its `return`s' type
Body: Met while probing the neighbours of #4072. Traced: `check_core_lambda_leave` (check_core_leaves.nika) knew only a literal last `return` as an end that hands nothing back, so a `never` tail stood against the `return`s; and `check_core_flow_else` (check_core_flow.nika) gave an `if` whose branches both leave no jump's type, as a `match` has. An `if` that leaves in both branches is now `never` (Part I 7.1, ADR-276 D20) and a `never` tail beside a `return` is no result. In the same check, an open number literal beside text or a `bool` no longer agrees with it.
Part: #4072
Tests: fails before: the two lambda tests and the `match` body of the new detached test fail on the before binary (NK1104, NK1245), the issue's own probe passes there; now `nikaia test --both-settings` by filter lambda, never, leave, return, unreachable, detached, _if_, match, jump, panic, branch all green; `it` modules jump_expressions, never_ends, assert, typecheck, nullable, generics, text_tiers and five more: 331 passed; clippy green, lower-std at its fixpoint, pre-push green (expectations 1100 tests)
Gate: green
Changelog: Fixed: a lambda or task whose last statement is an `if` or `match` with a `return` in every branch, or a `panic` after a `return`, takes the type of its `return`s; it was typed `never` (NK1104, NK1245 or an internal error). A lambda that returns text or a `bool` in one place and a number literal in another is NK1104, not an internal error.
Reviewed: e1ee0ed5c895bce2a79b703b52e98d9efb05fb97cac96345045d0f00f209b514
Pushed: local 3d7a27b00203b32d08b2ae756c647da2f819d977
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
