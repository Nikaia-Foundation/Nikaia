Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia/src/bounds.rs crates/nikaia/src/bounds_report.rs tests/compiler/tests/opened_walk_once_per_file_and_seeded.nika tests/compiler/tests/opened_walk_once_per_file_and_seeded.stdout packages/logic/nikaia.proofs packages/yaml/nikaia.proofs benches/lowering/nikaia.proofs
Commit: The opened walk runs once per file, keeps its rule seeds in the book and skips a file no body of which takes an opened type
Body: proven_opened (bounds.rs) no longer runs in proofs::apart: it asks in the open book, not through loops, memoized per unit (the question digest plus whether a book is open), so report_checked and unproved read one walk. bounds_proven.nika gives the opened walk the rule phases opened-found / opened-proven, returns none for a file where no fn or method takes a type with an opened field (bp_opened_reached: self of the owner, or a parameter of it, the only rule roots), and logs it as `WORK <file> opened walks ...`. Books of logic, yaml, benches/lowering refreshed (only additions).
Fixes: #4221
Tests: new opened_walk_once_per_file_and_seeded (both settings) passes and failed on the old binary (no opened WORK line, no opened-* phase in the book); 8 NK1316/opened-row tests pass both settings; lower-std --bounds old vs new byte-identical (9304 lines); logic NK1316 with --unproved-checks=warn: 0 sites old and new
Gate: green
Deviation: item 3 is built per file, not per body: a body-level skip needs the closed walk's derived facts handed to the opened walk, which the prover does not keep; the file skip is exact (opened rows come only from bodies whose roots are an owner type)
Deviation: through_loops=false serves both readers (NK1316 must not change, ADR-prover-loops-v1 D10); on logic's --bounds report 4 rows of sv_simplex.nika (1645/1647/1650/1653) that only a through-loops opened walk found now say `an if or match value (#1053)` instead of `a rule over SvSimplex.resumed would prove it`; none was proved before
Found:
Needs:
Changelog: Faster unproved-checks: the walk with `pub` fields opened runs once per file, only where a body takes such a type, and keeps its rules in `nikaia.proofs` (#4221)
Issue: met I1-I13
Owner:
Comment: #4012 Fact: Ledger and bounds proofs | packages/logic check --bounds src/sv_simplex.nika cold (NIKAIA_NO_CACHE, empty XDG), 2026-12-20, old bbc71adfc vs this commit: total 239 s -> 136 s on the 5004c9db8 book (opened walks ~183 s -> ~80 s, closed-only 56 s), 62 s with the refreshed book (opened ~5 s over 57 s closed)
Friction: check writes no nikaia.proofs (only a lowering does), so the test drives `nikaia build` of a rust-library; found after a blessed run showed no opened phase
Disk freed: scratch copies and two temp binaries removed (about 0.3 GB); target/nikaia-project-tests 768M, / 36G free of 252G, no new cache entry over 100 MB
Reviewed: 3375d2b56936aefbc4c780650c61df3e39f493f66639ba7e22c905a1122e42ca
Pushed: local c7d898cea428a5e4232359e371e7d8e265e6e61d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-20: accepted: per-file skip and through_loops=false; the opened walk is down to ~5 s with the refreshed book, a body-level skip is not worth it now.
