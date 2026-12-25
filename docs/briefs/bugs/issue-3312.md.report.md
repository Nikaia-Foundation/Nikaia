Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/boundaries.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/an_element_handed_back_keeps_its_lists_ends.nika tests/compiler/tests/an_element_handed_back_keeps_its_lists_ends.stdout tests/compiler/tests/an_element_handed_back_keeps_its_lists_ends.bounds
Commit: bounds: an element a function hands back keeps its list's ends in the callee's found relations
Body: Cause, traced: bounding_return_relations (D8) and bounding_returned_value (D4) lost the D1/D2 end facts of an element read out of a list and handed back (`return in_the_file[0]`, the_boundary in boundaries.nika), so the caller held `at >= -1` and no upper bound. bounding_let already added these facts. Fix: the new bounding_returned_read adds bounding_end_facts for `returned#` when the value read out has assumed ends, and both return paths ask with those facts. Probe `nikaia check --bounds crates/nikaia-std/src/compiler/boundaries.nika`: before, `67 boundaries[at] checked: a value a call returns, with no bound found against a length (ADR-prover-found-facts-v1 D4, D8)`; now `4 indexes, 4 proved`. The compiler's book was refreshed with `lower-std --search-unproved` (NIKAIA_LOWER_CACHE_SALT fresh), as ADR-270 D19 (amended 2026-11-30) says after a prover change; without the refresh the stored trace adopts the old walk. lowered/boundaries.rs:67 is now written unchecked.
Fixes: #3312
Tests: new tests/compiler/tests/an_element_handed_back_keeps_its_lists_ends (.stdout, .bounds; 6/6 indexes proved): fails on the unfixed binary, where lines 39 and 43 `xs[at]` are checked; green with --both-settings. `nikaia test --both-settings --project tests/compiler --filter returned` 31 passed, `--filter found_fact` 6 passed. lower-std fixpoint unchanged, cargo fmt clean, pre-push green (staged). No Rust changed, so no clippy run.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An element a function hands back from a list keeps that list's bounds, so the caller's index with the result proves (boundaries.nika:67 now proved)
Issue: wrong I7: D8 was proposed (`at >= -1` was held); what was lost was the list end bound of the returned element `in_the_file[0]`, in bounding_return_relations and bounding_returned_value. The figure of 142 sites was not re-counted.
Owner: none
Comment: none
Friction: copying the compiler package to scratch to compare cost 3 runs of 7 min and pointed the wrong way: the copy lacked nikaia.proofs.d, so the book dropped all its traces and searched. A plain `lower-std --search-unproved` printed "unchanged" and refreshed nothing until NIKAIA_LOWER_CACHE_SALT was set fresh. `check --search-unproved` on one file did not refresh the stale walk either.
Disk freed: none; cache target/nikaia-project-tests 1.2G, / 6.8G free (83%), no new entry over 100 MB
Reviewed: 3e98b9a7e9cb7a6c55c3a0a04c00da7bf84a104a26c67727f3d7446584a67e73
Pushed: local 85275bfde174d76ba4217085e66bd4b745b2f5bb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
