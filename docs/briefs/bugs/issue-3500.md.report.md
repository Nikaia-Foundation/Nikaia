Result: partial: items left: ADR-367 D4 (versioned fold), which 1BRC's sum needs; k = 999 is now worked out, but 999 * 2^60 / 5 does not fit an i64, so D3 alone cannot prove it
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/fold_bound.nika crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/fold_bound.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/bounds.rs crates/nikaia/src/fold_bound.rs tests/compiler/tests/a_fold_counter_grows_by_what_the_folded_rule_is_proved_within.nika tests/compiler/tests/a_fold_counter_grows_by_what_the_folded_rule_is_proved_within.stdout
Commit: A fold's counter grows by what the folded rule is proved within (ADR-367 D3)
Body: bp_item_ranges works out, per grammar rule, the interval of the whole number it hands back, or of each whole-number field of the struct it hands back (bounds_action_field_range, the join over its alternatives). fb_fold_counters hands it to the step's item parameter. FbWalk keeps those ranges through fields (`m.level`), casts, negations and the parameters of calls and methods (D10/D11), dropping any name the body rebinds or writes. A counter's growth k comes from that range when it is not a literal. WALK_VERSION is now 12.1. Rust plumbing for #557/#125: bounds.rs and fold_bound.rs pass the map to fb_fold_counters (two lines).
Part: #3500
Tests: new tests/compiler/tests/a_fold_counter_grows_by_what_the_folded_rule_is_proved_within passes --both-settings; on the old binary (target/release, before the change) it FAILED (`acc.total += m.level` and `acc.down -= n` checked); probes /tmp/s3500/t/s.nika, tally.nika, lf2.nika proved now, checked before; tests/compiler --filter fold 17 ok, --filter bounds 59 ok; it fold_counters:: 10 ok, bounds_report:: grammar_bounds:: 6 ok; clippy, cargo fmt, nikaia fmt clean; lower-std fixpoint holds (second run changed no lowered file)
Gate: green
Deviation: 1BRC's sum still checked: TENTHS is -999..=999 (proved, probe tn.nika), so `stats.add(m.temp)` gets k = 999, but ADR-367 D4 (versioned fold, length compared once before the fold) is not built anywhere in fold_bound.nika, and D3 alone cannot hold 999 * 2^60 / 5
Found: none
Needs: supervisor: an issue to build ADR-367 D4 (the versioned fold: the lowering's copy of step and merge below a length L) so 1BRC's sum is proved
Changelog: A `fold`'s counter that adds what a grammar rule hands back is proved where every alternative of that rule is proved within a bound: the step grows the counter by at most that bound, through a field of the rule's struct, a cast and a method's parameter (ADR-367 D3, ADR-prover-stated-facts-v1 D1).
Issue: broke I7: "the rule result's bound in the action walk" was already built (bp_rule_ranges / bp_given, commit 02eb620ce, ADR-306 D30); broke I5: "1BRC's sum reaching D4 is the test" names a D4 nothing has built, so Done when cannot hold
Owner: none
Comment: none
Friction: two grammars in one file, one with `impl Tally { fn add(mut self ..) { self.total += level } }`, made another grammar's fold `acc.total += 4` checked ("a field no rule of its type bounds"), on the old binary too; I gave the test distinct field names (pre-existing, not chased)
Disk freed: none; target/nikaia-project-tests 2.0G, / 18G free of 252G; no new cache entry over 100 MB; packages/parser-generator/nikaia.proofs is left modified, not committed (only pruned proof lines, probably from lower-std; not clearly mine)
Reviewed: acf8ca23a744b7ea0492d0df48fcf52b57141fb5a2b66944067ffdbb60a5e9a9
Pushed: local 03b1bbd26db95e5a788a66ef8f069e4da502eaa6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9

Supervisor: 2026-12-20: accepted (D3 built; the remaining ADR-367 D4 is filed as #4420; the Friction, a field of the same name in another grammar's struct, is filed as #4421; I7/I5: #3500 closes with this commit, D4 moves to #4420)
