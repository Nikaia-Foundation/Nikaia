Result: done
Files: crates/nikaia/src/bounds_report.rs crates/nikaia-compiler/src/bounds_rules.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_rules.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_bounds_trace_line_leaves_the_verdicts.nika tests/compiler/tests/a_bounds_trace_line_leaves_the_verdicts.stdout
Commit: bounds: a --bounds-trace line only prints, the verdicts come from the walk without it (ADR-prover-graph-v1 D4)
Body: Cause: with a trace target inside a body, rules_settle skipped the book's kept rule set and searched unseeded with the trace, so that body walked with more rules and proved more (sv_simplex 2834 and 1670 turned proved only when traced; a stale book plus `--bounds-trace 1` did the same in a small program). Now rules_settle runs the traced unseeded search on copies that feed only the lost-rule rows, and the body walks with the rules it has untraced. report_checked always takes its verdict from the kept or untraced walk, and walks again only for the trace rows. WALK_VERSION 9.3 -> 10.0 (x: a traced walk a cache kept may have proved too much). Commit 2a0b82ef (local, before this one) regenerated packages/logic/nikaia.proofs (+4588 questions, rebuilt twice to the same file, same verdicts as the old book). A stale seed after a method edit is by design (ADR-369 D4 amendment), so it is not filed as a Found.
Fixes: #4340
Tests: new a_bounds_trace_line_leaves_the_verdicts (both settings) prints "the same: false" twice on the old binary, true on the new; packages/logic check --bounds: sv_simplex 229 proved plain, at :2834 and at :1670 (was 230/235); pre-push all green (area-tests bounds_ prover_, expectations 974); clippy clean; cycle fixpoint
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: `check --bounds-trace` no longer changes the bounds verdicts; a trace inside a body walked with an unseeded rule search and could prove sites the plain check left checked (#4340)
Issue: wrong I7: the cause was the trace path in rules_settle/report_checked, not the walk's order, as the supervisor's comment already said
Friction: `nikaia fmt` of bounds_rules.nika rewrites about 760 lines of HEAD's text (pre-push fmt passes anyway), so I put back my own hunks by hand on top of HEAD's text
Disk freed: scratch probes in /tmp/claude/issue-4340 removed; target/nikaia-project-tests 2.2G, / 25G free, no new cache entry over 100 MB
Owner: none
Comment: none
Reviewed: 8795a157f41f9f426cdd730959b10308b4787ea5d896a2d8c76f194b2b80925d
Pushed: local 8874046a52f9f60d0c9ed51ce4321862e7ff5d78
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
