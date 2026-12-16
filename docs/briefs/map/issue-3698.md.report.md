Result: done
Files: crates/nikaia-std/src/compiler/emit_function.nika crates/nikaia-std/src/compiler/emit_holes.nika crates/nikaia-std/src/compiler/nikaia.proofs docs/specification/adr/adr-370.md tests/compiler/tests/a_body_with_a_loop_one_call_below_a_loop_is_inlined.nika tests/compiler/tests/a_body_with_a_loop_one_call_below_a_loop_is_inlined.stdout crates/nikaia-std/src/compiler/lowered.rs
Commit: emit: a body with a loop, called once by a function a loop calls, is written #[inline(always)] (ADR-370 D2, third case)
Body: emit_holes_loop_callees now also hints a name one call below a loop: its body holds a loop (nested allowed), it is called at no more than two places of the file, never inside a loop, not by itself, and exactly once in the body of a function that a loop of the file calls (a name defined twice counts as no once-caller). The is_public/pausing gates in emit_function stay. The rule needs a loop in the callee because hinting `fixed` (loopless) by hand made churn worse (21,235,614 Ir). In lower-std, 409 compiler functions get the hint, and `check --bounds scripts/gate.nika` goes from 928,054,038 Ir ($NIKAIA_OLD, 6c3c8f04) to 821,595,732 Ir. The ADR-370 D2 third case is written with the figures and rustc 1.97.
Fixes: #3698
Tests: new a_body_with_a_loop_one_call_below_a_loop_is_inlined passes --both-settings and FAILED on $NIKAIA_OLD (probe written inline(always): 0); a_call_in_a_loop and nested_loops tests pass; clippy nikaia-std clean; pre-push green incl. expectations (828); bench callgrind (opt-level 3, 1 codegen unit, debug line-tables): churn 20,991,589 -> 19,075,399, knuc 205,039,698 -> 178,844,687, brc 257,763,068 unchanged with the hand-marked variant
Gate: green
Deviation: the Done-when figures do not match this tree: churn drops by 1.92 M Ir, not 2.3 M, and knuc drops by 26.2 M instead of staying the same. Hand-marking both find_or_insert_index and fixed gives exactly the same counts (19,073,116 / 178,842,376 without debug info), so the shortfall comes from the issue's baseline (knuc 195.77 M there, 205.04 M here), not from the rule
Found: none
Needs: none
Changelog: Inlining: a function whose body holds a loop and that a loop's direct callee calls once is now written #[inline(always)] (ADR-370 D2, third case). In the map reference, churn drops from 21.0 M to 19.1 M instructions and knuc from 205.0 M to 178.8 M; the compiler's own check --bounds of gate.nika drops 11.5 %.
Issue: wrong I5: knuc is said to stay the same because rustc already inlines there, but at 6c3c8f04 find_or_insert_index is out of line in knuc too (73.8 M Ir inclusive) and knuc drops 26.2 M; broke I7: the issue says add calls fixed, but fixed is called inside find_or_insert_index's loop, and the rule as written ("called once in that method's body", with no loop condition) would also hint fixed and reserve_rehash, and fixed alone measured worse
Friction: none
Disk freed: scratch builds removed; target/nikaia-project-tests 2.4G, disk 34G free, no new cache entry over 100 MB
Reviewed: 7218c6ce1364695e870157f2c0c07322a119ca9f26b386917011b99d316fd10e
Pushed: local 341c740622a5dcb3df6a39ac851c33817b3c7350
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
