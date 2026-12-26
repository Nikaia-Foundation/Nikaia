Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_rule_literal_inside_a_list_or_tuple_literal_is_proved.nika tests/compiler/tests/a_rule_literal_inside_a_list_or_tuple_literal_is_proved.stdout tests/compiler/tests/a_false_rule_literal_inside_a_list_literal_is_refused.nika tests/compiler/tests/a_false_rule_literal_inside_a_list_literal_is_refused.stderr
Commit: A rule literal inside a list, tuple, struct literal or `with` is proved where it is built (ADR-369 D2)
Body: Traced cause: `prover_blocks_in` (prover_walk.nika) reached the blocks of calls, `if`, `match` and `try` but not the parts of a literal. So the `{ assert(rule); Slot { … } }` block that `tr_checked_literal` (type_rules.nika) writes for a rule literal was never walked when it stood inside `[…]`, `(…)`, another struct literal or a `with`. `hold_unreached` then gave it NK1300 "stands somewhere the prover doesn't look yet". The fix adds an arm over those four literal forms, using a new helper `prover_literal_parts`. Probe `let all: Vec[Slot] = [Slot { len: 0, name: v }]` (the issue's own snippet): before NK1300, now prints 1. `[Slot { len: 5, name: v }]` with `v.len()` 2: before NK1300, now NK1207 "false every time it is reached", as ADR-369 D2 checks it at construction. The proof cache `nikaia.proofs` gains one line from this lowering.
Fixes: #3064
Tests: new a_rule_literal_inside_a_list_or_tuple_literal_is_proved (list, list assigned to a `let mut`, tuple, nested struct literal, `with`) and a_false_rule_literal_inside_a_list_literal_is_refused (NK1207), both green under --both-settings; on $NIKAIA_OLD (94ed97e66) the first fails with 6 NK1300 and the second gives NK1300 instead of NK1207; filters rule (54), proved (65), claim (8), literal (100) all green; new binary's lower-std is a fixpoint (same lowered diff twice); clippy on nikaia-std --features compiler clean; pre-push green except adr-refs red on ADR-views-v4 D37 in view_changes.nika and a_list_keeping_a_lent_field_views_its_source.nika (neither file is mine)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A rule literal inside a list, tuple, struct literal or `with` is proved where it is built: `[Slot { len: 0, name: v }]` no longer stops at NK1300, and one that breaks the rule is NK1207 (ADR-369 D2).
Issue: complete
Owner: none
Comment: none
Friction: scripts/probe.nika --file refuses a file in the scratchpad ("not a relative path below the working directory"), although the facts send probes to the scratchpad; ran `nikaia run` there instead
Disk freed: none (target/nikaia-project-tests 2.7G, / 8.6G free, no new cache entry over 100 MB)
Reviewed: c1b2fe2dec32e9a8d3007eab03e889d01535ad94717dee2b19c0fc9d6149c16c
Pushed: local 1a9990a174a0a5c8b6f7d29817f37cf40f5f4ffd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
