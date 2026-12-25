Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/turn_region_no_walk.nika tests/compiler/tests/turn_region_no_walk.stdout
Commit: A turn value built whole in the turn is not dropped (ADR-327 D18)
Body: The checker finds, by D17's fixed point, the functions whose result is built whole in a loop turn (each part from the function's own turn site, a copied value or a call that builds whole) and of a type holding only memory (no Drop, no Cleanup, no list or text); a call to one lent as an argument inside a turn is written as &*ManuallyDrop::new(f(..)), so the turn's region frees it with no walk.
Part: #3551
Reviewed: b4b50fc279d662918dcede84b0e5a30ffffa138c406c58edc7f46a13aed750bc
Pushed: local 3a5b34256dfcb1545a4b5fa3be049af4ced5a780
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
