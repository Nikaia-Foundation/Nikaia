Result: done
Pushed: local efde4f903eee946b1bd1ff5570f4664494cc5c3b
Gate: green
Tests: tests/compiler --both-settings: a_lambda_over_zips_pairs 1, zip 4, lines 40, tuple 107, lambda 94, range 20, sum 48, chain 40, number 84 passed; nikaia test --std --filter grammar_ 21 passed; the probe on the unfixed binary (417571883) failed with NK1343 (rustc: type annotations needed, `Sum<i32>`; the NK1245 of the issue was gone already); lower-std fixpoint holds; cargo fmt, clippy -D warnings, pre-push green
Deviation: none
Found: none
Needs: none
Changelog: A lambda over zip's pairs of open numbers reads the pair: a walk of `zip` over two walks of unannotated numbers hands each part's number to the lambda's tuple parameter, a step that hands the item on (`filter`) hands the pairs on, and a lambda value made of the parts is a walk of that number, so `xs.iter().zip(ys.iter()).map(fn(p) { p.0 + p.1 }).sum()` writes the sum's type (ADR-285 D34).
Issue: wrong I7: the probe no longer gave NK1245 at 417571883 but NK1343 (the sum got no type, since the open-number walk tracking stopped at `zip`, whose item is a tuple); traced to check_numbers4.nika `open_walk_result`, which returned at a tuple item
Friction: none
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_notes.nika crates/nikaia-compiler/src/check_numbers4.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_notes.rs crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_lambda_over_zips_pairs_reads_the_pair.nika tests/compiler/tests/known/a_lambda_over_zips_pairs_reads_the_pair.stdout tests/compiler/tests/a_lambda_over_zips_pairs_reads_the_pair.nika tests/compiler/tests/a_lambda_over_zips_pairs_reads_the_pair.stdout
Commit: A lambda over zip's pairs of open numbers reads the pair, and the sum is of their type
Fixes: #2942
Reviewed: 4684c52d1a775774decd053eb1b3b63b56b47b26ea6584a5a141f86db3f3d410
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
