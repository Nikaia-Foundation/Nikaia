Result: done
Files: packages/logic/src/logic_normal.nika crates/nikaia-std/src/compiler/proofs_answers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_normal.rs crates/nikaia-std/src/compiler/lowered/proofs_answers.rs
Commit: Prover keys: the written terms and the normal form's text start with room, not empty
Part: #2382
Changelog: `lg_written`, `LgNormal::text` and `proofs_written` pre-size their text, so a key is written without a chain of reallocations; allocator Ir of a check 693M -> 678M, total 2,224M -> 2,190M, output unchanged.
Reviewed: ce3244c9c96c966cf2e0d4bc2d6f5eb83505c6d55a748d641dbc04339759ef49
Pushed: local 13e0ea10bb1d7cfea21f90f29f4490a39c5de45e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
