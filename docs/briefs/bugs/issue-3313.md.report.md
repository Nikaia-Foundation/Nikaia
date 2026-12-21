Result: done
Files: crates/nikaia-std/src/compiler/bounds_reasons.nika crates/nikaia-std/src/compiler/lowered/bounds_reasons.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_guarded_field_index_lacks_its_floor.nika tests/compiler/tests/a_guarded_field_index_lacks_its_floor.stdout tests/compiler/tests/a_guarded_field_index_lacks_its_floor.bounds
Commit: bounds report: a field index under its loop's guard names the missing floor, not a rule between two fields
Fixes: #3313
Body: The issue's probe (`pub struct Cursor { pub at: i64, pub items: Vec[i64] }`, `self.items[self.at]` with no guard) is bounds_reason_groups' pinned case of #3284 and correct by design: no method compares `at` with `items.len()`, so ADR-369 D4's field-pair rule (#1681, private fields a method compares) cannot be found. The loop sites are different. `nikaia check --bounds --bounds-trace sv_sat.nika:386 packages/logic/src/sv_sat.nika` shows the goal `self.head >= 0 && self.head < self.trail.len()` open with `self.head < self.trail.len()` among its facts and no `floor head` rule. `lower-std --bounds --bounds-trace fmt.nika:57` shows `self.at < self.c.len()` held and only `FmtLexer: floor next`. So the walk has the upper half from the guard, and what is missing is the field's floor (`self.at = self.ends[self.next]`: `ends` is a parameter of the pub `fmt_source`, so its values have no found bound, ADR-prover-found-facts-v1 D2/D14). The reason text pointed at the wrong half. Fix in `blocked_index` (bounds_reasons.nika): a field index inside a `while` whose condition holds `index < list.len()`, both written as at the site, now gives "...its loop's guard bounds below the list's length and no rule of its type keeps at or above 0: a found floor of the field (ADR-369 D4) would". Unguarded field indexes keep the old reason. This changes the reason at fmt.nika:57 and sv_sat.nika:386 (checked), and at the other guarded sites.
Pushed: local 8fa2f73a9676c9ff15c0a3ec796cb84841a13171
Tests: new a_guarded_field_index_lacks_its_floor (--both-settings) green, FAILED on $NIKAIA_OLD (old reason at line 16); bounds_reason_groups, type_rules_asserts_broken, a_cursor_left_past_a_pop_keeps_its_check, a_found_rule_drops_a_field_written_beside, a_found_rule_over_pub_fields(_library) green; lower-std fixpoint stable; clippy clean
Gate: green
Deviation: none
Found: why `floor head` is not found for logic's SvSat: `nikaia check --bounds --bounds-trace sv_sat.nika:386 packages/logic/src/sv_sat.nika` gives rules `SvSat: floor bump, ascending limits, capped limits trail, ...` but no `floor head`, so `self.trail[self.head]` (line 386) stays checked. A 35-line copy of the shape (fields trail/limits/head; head written by `+= 1` under the guard, `= self.trail.len()`, and `= self.limits[target]` after `truncate`) finds `Sat: floor head` and proves the read. It should be proved, since every write of head is >= 0 (construction 0, `+= 1`, `trail.len()`, an element of `limits`, which only ever gets `trail.len()` pushed). Suspected: `rules_*` candidate drop in bounds_rules.nika (floor dropped at `self.head = start` without an element floor of `limits`); cause unknown
Needs: none
Changelog: bounds report: a field index under a `while index < list.len()` guard names the missing floor of the field (ADR-369 D4), not a rule between two fields (#3313)
Issue: wrong I7: the guard already gives `index < list.len()`, and the missing fact at the loop sites is the field's floor `0 <= at`; the issue's probe has no guard and is by design (ADR-369 D4, #1681)
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.2G, / 4.8G free of 252G; no new entries over 100 MB)
Reviewed: 529e6bfe6f6a44f0f54880ac9019db0e9e251b2e81d80f7cfdc8be2c58fa6cb4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
