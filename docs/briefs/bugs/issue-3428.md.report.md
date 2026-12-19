Result: done
Files: crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/prover_let_mut_literal_fields.nika tests/compiler/tests/prover_let_mut_literal_fields.stdout
Commit: A let mut of a struct literal is read through its fields, which start at what is written and follow each write (ADR-prover-walk-v1 D3, D15)
Body: Probe `struct P { n: i64 }` `fn main() throws { let mut p = P { n: 1 }` `if p.n > 0 { assert(p.n > 0) }` `println(p.n) }` gave NK1300 "`p.n` is not a whole number the prover reads" at HEAD 0ac8a8ca5; now it runs (exit 0). Cause traced: prover_walk.nika `prover_follow_mutables` handed only a `let mut` of a call to `prover_mutable_fields` (#3651), so a struct literal's fields were names only through `prover_mutable_literal`'s "no later statement changes it" scan, which `println(p.n)` or any write defeated. Now a struct literal's fields are followed mutables too (type from the literal's name), start at the written value (`prover_mutable_literal`, `loose` dropped where the value is a term), take the written value after `p.n = 5` / `p.m += p.n`, and go unknown after a changing call (`bump(p)` then `assert(p.n > 0)` stays NK1300) or `p = P { .. }`; a false claim after a write is NK1207.
Fixes: #3428
Pushed: local d86de4327dcc02a6d9c0b4393b8cff23f03b8b65
Tests: new prover_let_mut_literal_fields (--both-settings) fails before (4x NK1300 on target/fast/nikaia at HEAD), passes after; --filter mutable 18 ok, --filter literal 119 ok; pre-push green incl. expectations (876 tests); clippy -p nikaia-compiler --all-targets clean; lower-std fixpoint stable.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `let mut` bound to a struct literal has its whole-number fields followed by the prover: `assert(p.n > 0)` after `let mut p = P { n: 1 }`, or after `p.n = 5`, is proved.
Issue: complete
Friction: `nikaia fmt` of HEAD's prover_walk.nika rewrites 410 lines (continuation indents of multi-line conditions), so the file is not in fmt's style despite the 2026-12-04 fact; committed only my hunks unformatted-around.
Disk freed: none (target/nikaia-project-tests 1.8G, 4.6G free)
Reviewed: b08c9a8534bfd8ad13140053edfff998f3501f4af8d0bd94cb56447ba12abeae
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
