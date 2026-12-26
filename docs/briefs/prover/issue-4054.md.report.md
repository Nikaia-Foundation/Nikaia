Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/prover_walk.nika tests/compiler/tests/known/a_with_copy_is_checked_against_its_types_rule.nika tests/compiler/tests/known/a_with_copy_is_checked_against_its_types_rule.stderr tests/compiler/tests/a_with_copy_is_checked_against_its_types_rule.nika tests/compiler/tests/a_with_copy_is_checked_against_its_types_rule.stderr tests/compiler/tests/a_with_copy_of_a_literal_bound_by_let_is_proved.nika tests/compiler/tests/a_with_copy_of_a_literal_bound_by_let_is_proved.stdout
Commit: prover: a with copy of the program's own ruled type is checked against its rule
Body: prover_rule_with asked a type's rule only for another package's type (#714); prover_ruled_type hands back null for a struct the program declares, leaving it to type_rules, which cannot see a copy's type, so the copy went unchecked (ADR-369 D2). New prover_own_ruled_type reads the struct's written rules and fields, so the copy is proved, refused (NK1207/NK1300) or checked at run time under unproved-claims = "warn" (probe: items is 9, mask is 3, exit 101). A plain let of a ruled literal (the checked block of tr_checked_literal) was not read through its fields, only a let mut's (8cd05a5d9); it now is (prover_built_literal), else a correct copy of it was refused. WALK_VERSION 4.1 -> 5.0: kept walks never asked the copy's claim.
Fixes: #4054
Changelog: A with copy of a type with a rule is checked against the rule in the type's own package (ADR-369 D2), as a literal is: proved, refused, or checked when the program runs.
Reviewed: 143a4cd18809cb685455277ea8d8b290e2cf6b18b4dd60d1a35d15598c00ee05
Pushed: local 2547bf76a4a694b073904193f8fa80b7b9dcd448
Tests: tests/compiler a_with_copy_is_checked_against_its_types_rule (FAILED on $NIKAIA_OLD 6d15ffc6f: printed 9, no refusal; green now, moved from known/ by nikaia test --known) and a_with_copy_of_a_literal_bound_by_let_is_proved, --both-settings; --filter rule 94, literal 131, fact 24, type_rule 9, tests/language with 22, all green; probes: issue probe NK1300, with --unproved-claims warn stops "items is 9, mask is 3" exit 101; a self with in a method, a generic Box2[V] and a literal-bound let mut base all checked; a type without a rule unchanged; lower-std fixpoint clean; clippy -p nikaia-compiler clean; pre-push green (expectations 931, walk-version)
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Comment: #3674 a `with` copy of a ruled type is now checked against its rule in its own package (prover_rule_with with prover_own_ruled_type, #4054); while tr_changed_outside still marks the type for any `with`, a copy whose rule reads a field of an unread base (`let s = give(); s with { items: 2 }`) is NK1300 by default, which the rule as a fact would prove
Friction: none
Owner: none
Disk freed: none; target/nikaia-project-tests 447M, / 49G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
