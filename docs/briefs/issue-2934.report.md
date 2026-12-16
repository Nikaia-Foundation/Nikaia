Result: done
Gate: green
Tests: new tests/compiler/tests/a_with_on_a_part_of_a_tuple_of_views_is_refused.nika with its .stderr (NK1173), --both-settings ok; on the HEAD binary (4fea020c6) the same probe drew NK1343 (rustc: mismatched types); --filter with 233 ok, tuple 107 ok, view 415 ok, match 97 ok, pattern 23 ok, kept 157 ok, lambda 93 ok, step 58 ok, sum 47 ok, collect 27 ok, number 84 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings, pre-push (expectations 917) green
Deviation: none
Found: none
Needs: none
Changelog: A name a tuple pattern binds out of a view is a view: `match (e, d) { (E::A(p), E::B) => p with { x: 2 }, ... }` over two `ref E` is refused with NK1173, as the same `with` over `match e` is, instead of failing in rustc
Issue: fits I1-I13; cause traced: check_core_flow_parts made an arm's names views only where the whole subject was a view, and a tuple of views is no view itself
Friction: `nikaia fmt` of check_core_flow.nika rewrites about 40 lines outside the change (indent of a body under a broken `if` condition, the file predates the current fmt style); left unformatted, only the new lines are in fmt's style
Body: check_core_flow_parts (check_core_flow.nika) asks check_core_flow_viewed_names which names a pattern binds out of a view: all of them over a view, and over a tuple subject the names of each part whose place holds a view (recursively, with `..` as bind_positional reads it). Those not copied become views. Side effect in lowered/check_arms.rs: a match over a tuple of two `ref Ty` now compares `x != y` instead of `*x != *y`. nikaia.proofs: the two index proofs of the new loop. No new Rust: the .rs changes are lower-std output; lowered.rs carries the digest of this commit's lowered set.
Files: crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_arms.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_with_on_a_part_of_a_tuple_of_views_is_refused.nika tests/compiler/tests/a_with_on_a_part_of_a_tuple_of_views_is_refused.stderr
Commit: A name a tuple pattern binds out of a view is a view, and with on it is NK1173
Fixes: #2934
Reviewed: c94fd479082e23165d6ed1cd66ee1bdcfc9d1e3c66ceae6650f6cddd40e27d60
Pushed: local d8b100014e899e53c07f9f3fec61996be632701f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
