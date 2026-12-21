Result: done
Files: packages/logic/src/sv_lattice.nika packages/logic/src/sv_simplex.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_strategy.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs docs/solver-research.md
Commit: solver: split on the equalities' LLL-reduced directions first (market split)
Body: New sv_lattice.nika: integral LLL (BigInt, δ=3/4) with a mirrored inverse, the kernel of the unit equalities from LLL on the embedding (eᵢ, 10⁵·Aᵢ), and one Extend(Wⱼ·x, 1) per reduced kernel vector whose column the simplex splits on before its own (SvSimplex.lattice). The pick sets `lattice` on a conjunction with a coefficient ≥ 10 (`lattice_coefficient`); where the stage finds directions the order encoding is left out. Tests: LLL on a textbook basis, dependent vectors refused, the equalities read, a two-row market split refuted with 1 split (103 without), a changed extension rejected by sv_check. The branch-depth expectation in sv_smt.nika drops from work 902 to 10. Parameters sv-params-9 (new `lattice`, `lattice_coefficient`).
Fixes: #4019
Pushed: local 888261fbc3298f19dd0034e38a3f177e4aa0c2a2
Tests: logic package `nikaia test` 106/106 (sv_smt branch-depth expectation updated, 902 → 10); market split 12/12 proved and checked with the stage vs 8/12 without it, z3 8, cvc5 8 (docs/solver-research.md §3.4); QF_LIA 581 files at 10 s: the same answer on every file with and without the stage (525 solved, 0 wrong).
Gate: green
Deviation: The substitution is Extend-only (λⱼ = Wⱼ·x as new columns, split first), not x = x0 + Q·λ through a Combine chain: over the polyhedron it is the same relaxation and needs no x0; the kernel comes from LLL on the embedding instead of the #4017 Hermite form, which leaves i64 on two 10-column market rows.
Found:
Needs:
Changelog: Lattice directions for equality knapsacks: the solver splits on the LLL-reduced kernel directions of the equalities first, each a checked `Extend` of the proof log; all twelve market-split files proved (4x30 in 3 to 9 s, where z3 and cvc5 time out at 10 s).
Issue: good
Friction: `join` in the shell runs benches/overlap's Rust binary (a profile alias), which panicked on text input; `solver.nika run --engine` accepts no `new:name=value`, so the on/off rows needed a shell loop over the rod binary.
Reviewed: e865abb91a488794f350fb2dd6961829e80dad41abfabeec5dfa673155196754
Disk freed: none needed; target/nikaia-project-tests 569M, / 43G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-19: accepted; Extend-only columns over the same polyhedron give the same relaxation, each step is a checked Extend, and LLL replaces the #4017 Hermite form because that form overflows i64 on the 10-column market rows.
