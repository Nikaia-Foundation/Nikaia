Result: done
Files: packages/logic/src/logic_lia.nika packages/logic/src/logic_normal.nika packages/logic/src/logic_search.nika packages/logic/src/prover_arena.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_alethe.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_lia.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_normal.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_search.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/prover_arena.rs
Commit: logic: Fourier-Motzkin eliminates on rank forms, takes its atoms by view and pre-sizes its vectors
Part: #2382
Changelog: The integer solver's elimination works on the bounds' rank forms (no LgLin rebuilt per pair), reads the branch's atoms by view instead of cloning them, moves names it no longer needs and pre-sizes its vectors; `lg_add` takes its first operand by value. Allocator Ir of a check 912M -> 693M, total 2,583M -> 2,224M, output unchanged.
Reviewed: d31ca5136b985f4704fefcbe486b8a4caa573bb8327ff9c5f0e52f29aef5ded9
Pushed: local dae91bdbbc8bf39e6766b7cb2a14e262b457cab4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
