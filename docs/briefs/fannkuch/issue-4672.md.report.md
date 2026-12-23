Result: done
Files: crates/unsafe/register-hint/src/lib.rs tests/compiler/tests/hint_here_of_a_float_costs_no_instruction.nika tests/compiler/tests/hint_here_of_a_float_costs_no_instruction.stdout
Commit: tests: hint::here of a float adds no instruction, counted against the same function without it
Body: The defect was already fixed on this lane when the run started, by "hint::here: a float stays in its vector register, ADR-hint-here-v1 D2 amended" (b3cdc0610): `xmm_reg` on x86-64, `vreg` on aarch64, D2 amended with it. No test pinned it: the four hint_here tests print values, which are the same with `reg`. The new test builds a program and counts each hinted function's instructions against its twin without the hint, for f64 and f32. The doc comment of `Word` in register-hint still said a float takes a general register; corrected (comment only).
Fixes: #4672
Tests: the five hint_here programs pass at both settings; the new one FAILS on a copy of HEAD with the fix reverted (`f32: reg, f64: reg` on x86-64, NIKAIA_SYSROOT): `f64: 1 instructions more`, `f32: 1 instructions more`; run on x86-64 only, not on aarch64; check-unsafe-crates.sh on register-hint green (Miri), clippy on that crate, fmt and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I13: the issue was filed and queued as open work after b3cdc0610 had fixed it on the same lane, whose commit message names no issue number for it
Owner: none
Friction: none
Disk freed: the scratch copy of HEAD; target/nikaia-project-tests 3.8G, / 11G free of 252G; no new cache entry over 100 MB
Reviewed: 6c9649758693f0bc5e85aa0d7c1cb89d8018bd56a1a16f77bf1b6dab1f051f8e
Pushed: local 22371256d9bd4b9e67b0ee817f5511c0a3283936
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
