Result: partial
Files: crates/nikaia-std/src/compiler/type_rules.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/check_scope.nika crates/nikaia-std/src/compiler/check_references.nika crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/check_reads.nika crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/type_rules.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered/check_scope.rs crates/nikaia-std/src/compiler/lowered/check_references.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered/check_reads.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/nikaia.proofs
Commit: The compiler allocates less: one list for the type-rule walk, an else-less if copies no scope, binding views
Body: callgrind `check --bounds scripts/gate.nika` (target/fast, 2026-12-08): __rust_alloc 1,206,855 -> 1,154,389 calls, Ir 837.2M -> 822.7M. The tr_in_* walkers fill one list handed down (`_into`, 18k allocations at base), prover_if and prover_blocks_in copy the else side of the scope only where an else exists or the join reads it (prover_without_else), and CheckState::binding_view (`-> ref CheckLocal? from self`) replaces the cloning `binding` in lookup and six readers that only read the id or a flag. Output of check --bounds on gate.nika, drive.nika and libraries.nika is byte-identical to the old binary.
Part: #2382
Tests: nikaia test --both-settings --project tests/compiler --filter else (6), _if_ (21), rule (64), lends (40), mut_view (7): all passed; pre-push green; check --bounds output byte-identical old vs new on scripts/gate.nika, scripts/drive.nika, compiler/libraries.nika
Gate: green
Deviation: none
Found: ProverScope clones stay the largest allocation site of `check --bounds scripts/gate.nika` (2026-12-08, after this commit): 1,074 clones x about 52 allocations = about 56k of 1,154,389 (prover_expr_stmt 600 via the inlined prover_if then-side `scope.clone()` at prover_walk.nika:4016, prover_for 138, prover_without_else 114, prover_calls_in 180); each clone copies about 20 BTreeSet[String]/BTreeMap fields (clone_subtree<Text,()> 97k, <Text,Text> 26k, <Text,i64> 33k calls in total); the then side needs its own scope, so the cut is shared or copy-on-write sets (or interned names) in ProverScope, which the issue names a design change; no decision yet
Needs: supervisor decision on shared or copy-on-write sets in ProverScope, whose 1,074 clones cost about 56k allocations on check --bounds scripts/gate.nika; without it the 1,100,000 bound is not reached
Changelog: The compiler allocates 4 % less on a bounds check: the type-rule walk fills one list, an `if` without `else` copies no scope for the side it does not read, and the checker reads bindings as views.
Issue: met I1-I13; the target 1,100,000 needs about 54k more, which is about the ProverScope copies the issue itself calls a design change
Owner: none
Comment: #2382 run 5: 1,206,855 -> 1,154,389 allocations on check --bounds scripts/gate.nika; the rest is ProverScope set copies (about 56k), filed as a decision; other sites left are diffuse: Ty::unseen 12.6k over 119 call sites, Ledger::clone 16k in Rust (nikaia::project::base_library x2, emit_module_body_at, project_lower_made), std_library 7.8k, prove_with_published 0.8k
Friction: none
Disk freed: none (cache 2.8G kept, / 7.7G free of 252G, no new entry over 100 MB)
Reviewed: 6be3cbe2fc02989fbdba00f4b731165108cae2b27971be6b2cda4b544eb8b251
Pushed: local 9b54d8e85aa628c2be64b8f002b4c6e0f84bc961
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: accepted (2026-12-08). The ProverScope copies stay under the decision in "The prover's scope copies at if and match arms (about 1 % of the gate check): left as they are for now" (#3329, option 3); #3502 is closed as that decision. #2382 is closed at 1,154,389 (from 1,469,141): its Done when lets the design-change site be a decision, and the bound of 1,100,000 rested on that site.
