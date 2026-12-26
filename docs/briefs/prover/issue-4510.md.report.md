Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/fold_bound.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/fold_bound.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/bounds.rs crates/nikaia/src/fold_bound.rs tests/compiler/tests/a_fold_counter_grows_by_the_folded_rules_proved_range.nika tests/compiler/tests/a_fold_counter_grows_by_the_folded_rules_proved_range.stdout tests/compiler/tests/a_fold_counter_grows_by_the_folded_rules_proved_range.bounds
Commit: A fold counter grows by the folded rule's proved range (ADR-367 D3 widening)
Body: bounds_proven hands each grammar's rule ranges and the field ranges of a rule's struct result (bp_rule_values) to the fold walk; FbWalk::write and struct literals take an amount that is that result, a field of it or a cast of it, carried through calls and methods as FbGiven, as k = max(|lo|,|hi|) instead of poisoning it; the Rust in crates/nikaia/src/{fold_bound,bounds}.rs only passes the map through (for #557/#125); WALK_VERSION 10.6 -> 10.7 (proves more only)
Fixes: #4510
Tests: new a_fold_counter_grows_by_the_folded_rules_proved_range passes --both-settings (sum proved below an input of 18465209282992546 bytes), fails on the old binary (D11 reading); a_fold_counter_that_fits_only_below_a_length and an_inner_scan_from_a_named_start pass; examples/1brc.nika:109 sum reads proved below an input of 23081511603740685 bytes (walked afresh); ledgers --check current, clippy, warnings, pre-push green
Gate: green
Deviation: WALK_VERSION raised 10.6 -> 10.7: a kept walk (~/.cache/nikaia/walks, keyed by x only) still showed 1brc's old reading until walked afresh
Found: none
Needs: none
Changelog: Fold counters: a counter that adds the folded rule's result (or a field or cast of it) grows by that rule's proved range, so 1brc's sum is proved below an input length (ADR-367 D3, D4)
Issue: good: probe, places and Done when held; it left out that 1brc's result is a struct (Reading.temp), which needed field ranges of the rule's action
Owner: none
Comment: #4420 #4510 is built: examples/1brc.nika:109 self.sum now reads "proved below an input of 23081511603740685 bytes (ADR-367 D4)"
Friction: a kept walk in ~/.cache/nikaia/walks hid the new result for the relative path examples/1brc.nika (key unchanged until WALK_VERSION moves); NIKAIA_FRESH_WALKS=1 shows the fresh walk
Disk freed: none (project-tests cache 1.4G, 15G free on /, no new entry over 100 MB)
Reviewed: 9039a24d005f639960f353ff24e1543b7d5339837d701727a686fecd682cb6fe
Pushed: local a26acdd004f2294dacf385451bef5797a7231af5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
