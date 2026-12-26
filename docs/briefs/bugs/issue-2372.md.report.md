Result: done
Files: crates/nikaia-std/src/compiler/check_reads.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/check_arguments.rs crates/nikaia-std/src/compiler/lowered/check_reads.rs crates/nikaia-std/src/compiler/lowered/claim_names.rs crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered/type_rules.rs tests/compiler/tests/a_coalesce_looked_up_in_a_map_lends_its_left_side.nika tests/compiler/tests/a_coalesce_looked_up_in_a_map_lends_its_left_side.stdout
Commit: A `??` looked up in a map or a set lends its left side
Body: check_reads.nika a_lookup_key_lent now resolves a pending `??` used as a map/set lookup key as lent (ADR-279 D5), so it lowers to `index::or(o.as_deref(), || "")` and the option stays the caller's; before, the checker treated it as handed over (NK2105 in straight code, rustc E0382 in the issue's shape). A list's `contains` (wants `&T`) is left out. Six tool files re-lowered: `&index::or(x, || "".into())` became `index::or(x.as_deref(), || "")`.
Fixes: #2372
Pushed: local d5a209250b28c397a9035a6b821e06a6f1fb7d7c
Tests: new test a_coalesce_looked_up_in_a_map_lends_its_left_side --both-settings ok (on the old binary it drew NK2105 at lines 49-53); the issue's probe now prints `false false` with no E0382; lower-std fixpoint stable; cargo fmt, clippy, pre-push run
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `??` used as a map or set lookup key (`m.contains_key(s ?? "")`, `get`, `remove`, set `contains`) only lends its option, so the option can be used again afterwards (#2372).
Issue: wrong I7: the cause is the checker (check_reads.nika a_lookup_key_lent never lent a pending `??` lookup key), not the lowering's last-use choice
Owner: none
Comment: none
Friction: scripts/probe.nika refuses a probe file outside the working directory; ran nikaia run in the scratch directory instead
Disk freed: 0 (cache 3.5G kept, 15G free on /; new entry over 100 MB: rlib/df8bcfe6 581 MB)
Reviewed: 2f0abc1e25fbd3e903f60bddb9826c11824e0a7a58937c2c8187677fb5a5a684
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
