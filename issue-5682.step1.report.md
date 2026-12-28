Result: partial
Files: crates/nikaia-compiler/src/bounds_basic.nika crates/nikaia-compiler/src/bounds_frame.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_shape.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_basic.rs crates/nikaia-compiler/src/lowered/bounds_frame.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_shape.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_write_through_a_cut_forgets_the_elements_of_its_list.nika tests/compiler/tests/a_write_through_a_cut_forgets_the_elements_of_its_list.bounds tests/compiler/tests/a_write_through_a_cut_forgets_the_elements_of_its_list.stdout tests/compiler/tests/an_assert_of_an_element_ends_at_a_write_through_a_cut.nika tests/compiler/tests/an_assert_of_an_element_ends_at_a_write_through_a_cut.stderr
Commit: A write through a cut of a list forgets what the prover knew of the list's elements
Body: The bounds prover kept its facts of `xs[0]` and a type's rule of `self.items`, and `assert` its proved claims, across a write through a cut: `xs[a..<b].fill(v)`/`sort`/`reverse`/`swap`, `let mut c = xs[a..<b]` (also held in a literal, an if, a cut of a cut) and what c writes, `xs[a..<b][i] = v`; for `assert` also `for mut x in xs` and a cut handed to a `mut` parameter. An index was then read without its check and gave garbage from outside the list, and `assert(xs[0] == 1)` was proved where 99 stood. items_place, items_moved and items_lent (bounds_basic.nika) name the items such a write changes, and the walk, the loop heads, the frames, the D7 field scan and the claims prover ask them. WALK_VERSION 64.0: a kept walk may hold a wrong proof.
Part: #5682
Tests: the two new test programs; on the unfixed compiler all 11 indexes are proved and the 4 asserts pass (99 printed). Every .bounds table is the same before and after.
Gate: green
Changelog: Writing through a cut of a list ends what was proved of the list's elements | After `xs[0..<2].fill(99)`, `let mut c = xs[0..<2]` or `xs[0..<2][0] = 99` an index by `xs[0]` lost its check although the test before no longer held, and an `assert` about `xs[0]` was proved falsely. Both are checked or refused now.
Issue: complete
Reviewed: e3a53152a520234797ae7cb2b7dfbd15d1cedf5cf3b8331f47063063b4266f33
Pushed: local 4a4f35b149d38598f3c32ffa95aac35bd6e6b398
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
