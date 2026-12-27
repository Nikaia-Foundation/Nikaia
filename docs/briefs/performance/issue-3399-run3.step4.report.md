Result: done
Files: packages/logic/src/sv_ask.nika packages/logic/src/sv_cnf.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_ask.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_cnf.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: logic: the cheap tier builds no clause past the first its fast paths do not read
Body: Where Fourier-Motzkin gives up, sv_ask_cheap built all clauses of a question (sv_cnf_euf, 47 G of the 660 G Ir of packages/logic's `ledger panics` at d07daa782), and sv_fast_applies then refused most for a choice or a wide row. sv_cnf_units stops at the first such clause; the answers are the same.
Part: #3399
Changelog: The solver's cheap tier stops at the first clause its fast paths cannot read
Tests: packages/logic tests
Gate: green
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
