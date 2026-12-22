Result: done
Files: crates/nikaia-compiler/src/bounds_derived.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_derived.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs tests/compiler/tests/a_callee_of_a_function_in_a_recursion_cycle_keeps_its_derived_precondition.bounds
Commit: The first derived settle may add a claim its sites prove once their types' rules are held (ADR-prover-graph-v1 D4), walk version 13.0
Body: Cause 93fd0ca2e: a callee's entry was taken from walks made before the types' rules were held, and removal-only settling never gave the claim back (five tests lost proofs). Only the first settle may add; later ones only remove. Walk version 13.0 so walks kept by the faulty binary are walked again. The recursion-cycle expectation is re-recorded: HEAD already proved the extra `0 < names.len()` claims (greatest fixed point, D4; main passes two names and block its own).
Pushed: local daa9d62692ce0c7b8a6d372ea8603195da21d101
Tests: the six red programs pass; check --bounds/--asserts of all 331 tests with expectations, old against new, differ only in the five fixed; cargo it specification 6 passed; pre-push green (expectations 976, area-tests bounds_ prover_); cold callgrind check --bounds scripts/drive.nika 38,081,792,166 Ir before, 38,082,052,250 after, same output
Gate: green
Deviation: tests/compiler --both-settings was stopped unfinished (3928 programs, load 12), so it did not run whole; an earlier form that assumed every claim at entry cost +3.0 % (39,228,356,473 Ir) and was dropped
Found: none
Needs: none
Changelog: A derived precondition that only a type's later-found rule proves at its calls is derived again (ADR-prover-graph-v1 D4).
Issue: complete
Owner: none
Comment: #4044 93fd0ca2e lost derived preconditions that need a type's rules at the call (five bounds tests); fixed in QA by letting the first settle add claims, walk version 13.0, no extra cost on check --bounds scripts/drive.nika.
Friction: the short checks' log did not say which of the batch's commits broke the tests; the full tests/compiler package does not fit a QA run
Disk freed: none; target/nikaia-project-tests 7.3G, / 24G free
Reviewed: a5f2198800cba100f4b071bc406225e62f27943d6fff73b7f444ddfd5a340c3f
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
