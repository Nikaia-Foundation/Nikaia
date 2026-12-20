Result: done
Files: none
Commit: none
Body: Closed as by design: `bp_pre_walks` (crates/nikaia-compiler/src/bounds_proven.nika) never runs its search pass on a cold logic check. Its guard `keep(.., BP_NOTHING_HELD)` (`proofs_nothing_held`, proofs_answers.nika) skips the book-alone pass only when the book holds no trace. Logic's nikaia.proofs holds traces, and every book-alone pass was adopted (`proofs_trace_adopted`). Checked with a temporary eprintln trace in the lowered bounds_proven.rs (reverted, binary rebuilt from HEAD 5004c9db8), on a git-archive copy of packages/logic, `NIKAIA_NO_CACHE=1 XDG_CACHE_HOME=<empty> check --bounds src/sv_simplex.nika`: 124 calls, 124 `alone` + `adopted`, 0 searching passes. The repeat the issue saw (unit 33; 33 and 118 in my numbering, 42.0 s and 39.6 s) is two walks by `proven_opened` (crates/nikaia/src/bounds.rs) of sv_simplex.nika, called from `bounds_report::report_checked` (through_loops on) and `bounds_report::unproved` (through_loops off). Each runs `bp_pre_walks` again inside `proofs::apart` with no rule seeds, so it searches from every candidate (unseeded=true). The same file's seeded `bounds_found` walk took 3.1 s.
Fixes: #4216
Pushed: none
Tests: no code changed, so no tests run; the trace runs above were the check; target/fast/nikaia rebuilt from HEAD (no T4216 strings in it)
Gate: green
Deviation: To build items 2 and 3 (start the second pass from the first's results, measure again) not built: their premise, a repeated second pass, does not occur
Found: Cold `check --bounds` of packages/logic (HEAD 5004c9db8, git-archive copy, NIKAIA_NO_CACHE=1, empty XDG_CACHE_HOME, `check --bounds src/sv_simplex.nika`, 236 s wall) spends 147.1 s in 14 `bp_pre_walks` calls made by `proven_opened`. The 35 `bounds_found` calls take 26.3 s, and the 75 unhanded `bounds::proven` calls 0.0 s. traced: crates/nikaia/src/bounds_report.rs `report_checked` (line 211) and `unproved` (line 316) each call `bounds::proven_opened` for the same file, which runs `bounds_proven(opened=true)` inside `crate::proofs::apart`. There `file_here()`/`rules_here()` are empty, so no rule seeds. sv_simplex.nika's opened pre-walks search from every candidate (42.0 s and 39.6 s; its seeded found walk takes 3.1 s). sv_ask-sized file 30 items: opened walk 35.9 s gives the very same field_bounds, returning, returns and questions (hash-equal) as its found walk (12.4 s). The two opened walks of one file differ in `returns` (through_loops). Expected: an opened walk whose fields and returns its opened `pub` fields do not change reuses what `bounds_found` found (ADR-prover-graph-v1 D3: re-run only where a read narrowed), and the opened search starts from rules the book keeps. ADR-369 D4 (amended 2026-12-16) keys seeds by the candidates' digest, and an opened walk's candidates differ, so the book never holds them. no decision yet: whether the opened walk keeps its rule sets in the book under its own phase, and whether `report_checked` and `unproved` share one opened walk.
Needs: none
Changelog: none
Issue: wrong I7: on logic cold, bp_pre_walks ran 124 times and every time adopted its book-alone pass (logic's nikaia.proofs holds traces, and proofs_nothing_held skips the first pass only for a book without traces), so no second pass ran; units 33/122 are two `proven_opened` walks of sv_simplex.nika (from bounds_report::report_checked and ::unproved), each a fresh unseeded pre-walk inside proofs::apart
Owner: none
Comment: #4041 Of the 177 s returns+fields time on logic cold (5004c9db8), 147.1 s wall goes to the pre-walks that `proven_opened` repeats: 14 calls, apart from the book and unseeded, two per file (report_checked and unproved), e.g. sv_simplex 42.0 s + 39.6 s against 3.1 s for its seeded bounds_found walk. Items 2-4's upper bound should be re-judged against this.
Friction: none
Disk freed: scratch 0 MB left; target/nikaia-project-tests 768M; / 38G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-20: accepted as by design; the build is #4221.
