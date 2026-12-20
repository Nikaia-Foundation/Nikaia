Result: done
Files: crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_field_writer_reading_a_field_found_later_is_walked_again.nika tests/compiler/tests/a_field_writer_reading_a_field_found_later_is_walked_again.stdout tests/compiler/tests/a_field_writer_reading_a_field_found_later_is_walked_again.bounds
Commit: bounds_fields: a writer body is walked again only where a field bound, callee return or rule it read changed
Body: fields_round keeps per body (FieldsWalked) the field bounds its walk asked for (walk.assumed_read, with those absent), rules_returns_read and walk.rules after rules_settle; a later round with all equal takes that walk's fields, fields_lost and questions instead of bounds_rounds_settled; rules_settle still runs each round, so held/checked stay fresh; off under --bounds-trace, as ReturnsWalked (ADR-prover-graph-v1 D1a, D3 wake). Measured before (adf235fe0, logic `check --bounds src/sv_simplex.nika`, cold, NIKAIA_NO_CACHE=1, empty XDG_CACHE_HOME, per-walk Instant timing): closed walks 19.6 s = returns body walks 6.5 + length walks 4.3 + fields 7.8 (rules 0.7) + rules_settle in returns 1.0; reusable at grain read about 4.3 s (fields with unchanged reads 3.4, returns kinds not read about 0.7, rules carry at most 0.6), above a sixth. After: closed fields 7.8 -> 4.6 s (139 walks with unchanged reads 3.4 -> 0.19 s), closed walks 19.6 -> 16.4 s, a cut of 3.2 s against a target of 2.2 s.
Fixes: #4041
Tests: new a_field_writer_reading_a_field_found_later_is_walked_again (--both-settings ok; passes on the old compiler too, being a time-only change: it guards that a body whose read field bound changed between rounds is walked again, `names[self.picks[k]]` proved); `nikaia test --filter field` 301 ok; `--filter found` 44 ok, 1 failed a_types_found_rules_are_kept_in_the_book (opened-found/opened-proven rows missing from its .stdout), fails identically on the old binary from adf235fe0, not mine; logic `check --bounds src/sv_simplex.nika` identical to before (4136 lines, cmp); `lower-std --bounds` old vs new identical (9318 lines); lower-std fixpoint ok; clippy -D warnings clean; ledgers --check current; pre-push ok
Gate: green
Deviation: To build items 2 (returns wake at the grain of a callee's kinds) and 4 (rules carried across rounds) not built: measured worth about 0.7 s and at most 0.6 s of closed walks, the field wake alone met Done when; a callee's `pending` is read at almost every read site (bounds_walk.nika ~11 sites), so the kind grain rarely skips a walk
Found: none
Needs: none
Changelog: The prover's field-bounds rounds walk a writer body again only where something it read changed (#4041): closed walks on logic 19.6 -> 16.4 s
Issue: wrong premise: the issue says the opened walk now costs about 5 s, but on adf235fe0 (with #4221) logic's opened phase still costs about 78 s of 162 s, almost all rules_settle (returns 42.6 s, fields 29.6 s); a field wake hit there still pays 9.0 s of rules_settle for 165 bodies, so the next gain is a rules_settle carry in the opened phase, not the walks
Comment: #4012 Measured on logic (adf235fe0, cold): the opened-found phase costs about 78 s, of it rules_settle 42.6 s in bounds_returns (C 11.5, S 5.8, W 25.3) and 29.6 s in bounds_fields; the walks themselves about 6 s. #4041's field wake cut closed walks 19.6 -> 16.4 s; the opened phase needs rules_settle reused across rounds and bodies.
Friction: the earlier instrumented binary read NIKAIA_W41, the later W41, and /usr/bin/time is not installed: two 10-minute logic timing runs wasted
Disk freed: 537M of scratch (logic copy target, two instrumented binaries); target/nikaia-project-tests 862M, / 36G free of 252G, no new cache entry over 100 MB
Reviewed: 47fdebe8e1a46ffe06f0eeec93236aa2bc661f1ac21056568d7dd33d6d8ab126
Pushed: local 6116acf82877096c28166e8f672c8b5da4dc58af
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
