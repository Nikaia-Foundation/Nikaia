Result: partial
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs
Commit: buffers: a shed path is pushed in place, not onto a copy of its list
Body: check.chain was over (driver +2.08 %) from about 1.7 % drift already there plus 0.34 % from 7fffe2c0f (mostly one list regrowing in buffer_plans). `shed` cloned the root's list of paths, pushed and inserted it back; it now pushes through `entry(..).or_insert([])`. check.chain -3.47 % by hand, output digest unchanged; no new test, the perf gate measures it. brc.nikaia stays red: it was red before this batch.
Pushed: local 090833fa62830ed9294e5405656f640d7cbeba83
Tests: perfgate brc/gate/chain (by hand): gate -3.33, chain -3.47, brc +1.99 (red, limit 1 %); tests/compiler --both-settings buffer, frame_keep, shed, hull, tether ok; it tether/keeps/held_across 67 ok; lower-std fixpoint, clippy, fmt, pre-push green (expectations 979)
Gate: red
Deviation: Gate is red for brc.nikaia only; no baseline was touched
Found: perf gate row brc.nikaia (x86 callgrind) is over its 1 % on the tree before this batch and at HEAD, no decision yet: `nikaia run scripts/perfgate.nika -- --only brc.nikaia` prints `PERF brc.nikaia 32927644 32240962 +2.13 over 1%` by hand at 11c27d930 (driver: +2.29). brc built with the compiler and std of 4f7398c01's sources counts 16,476,308 Ir per process (the gate sums `summary:` and `totals:`, so twice that) against 16,463,822 and 16,496,495 at HEAD; with winnow-grammar put back to 6dfda8e, the pin at the record 894bf892a, still 16,449,677 against the recorded 16,120,481. std is unchanged since 894bf892a and 1brc.nika uses none of the grammar changes, so the recorded figure does not reproduce on this machine (cause unknown; suspected another machine or tree at the re-record). CI skips the x86 perf job (`suite / perf` skipped in run 50985132076), so only the driver sees this row.
Needs: owner decision: brc.nikaia's x86 baseline 32240962 does not reproduce (32.9 M before and after the batch) and no agent may raise it
Changelog: none
Issue: complete
Owner: may the x86 brc.nikaia baseline be re-recorded at what this machine counts (about 32.93 M by hand, 32.98 M in the driver, recorded 32.24 M)? The batch did not move it.
Friction: the perf gate's x86 rows are only run by the driver (CI skips the job), so drift shows up as a batch's red; the QA input gave no before-batch figure
Disk freed: none (target/nikaia-project-tests 2.2G, / 42G free; no new entry over 100 MB)
Reviewed: cf37e6e196298a70f14f925e42094e9e40d08e317c83db59b80631352e702542
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
Supervisor: 2026-12-22: accepted. The owner decided on 2026-12-22 that the brc.nikaia baseline is not raised (#4592); the excess was the container's environment variables, counted at program start, fixed in a3c3ec96b (part of #4593): all quick rows green, brc.nikaia +0.35 %. Rebased onto red/next, Pushed names the new commit.
