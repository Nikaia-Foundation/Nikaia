Result: done
Files: docs/solver-research.md
Commit: The SAT search's local walk measured: it loses files and stays off (#4496)
Body: The walk itself is in a2e98df5 (`sv_probsat.nika`, `xor:walk=N`, default 0). With kissat 4.0.5's bound (`walk=50`) the sample solves 18 files, 0 wrong, against 23 and 22 without it; on 17 files run side by side the bounds 50, 500 and 5000 solve 11, 10 and 11, against 14 without the walk. So the issue's own fallback holds: out of the cycle by default, the measurement in §7.9.
Fixes: #4496
Pushed: local ac599cfdcd36e4b4f1c6768c90b7e76803f73bf4
Tests: `nikaia test --project packages/logic` 214 passed, 0 failed, then one line of `rephase` re-wrapped by fmt and `--filter rephas` 3 passed; pre-push green for a2e98df5 (it runs no lowering: lowered `logic` not refreshed, as the brief says)
Gate: green
Deviation: the whole sample ran once at `walk=50`, not repeated, and 500 and 5000 ran on 17 files only, mostly ones the search solves without the walk (which favours no walk): 150 min did not hold more. The machine carried other builds (load 8 to 19), so 18 against 23 is part load; the side-by-side runs show set-covering/0ccb0f85 is the load's loss, the other five are the walk's
Found: none
Needs: none
Changelog: The SAT core has a ProbSAT local walk for its stable mode's rephasing (`walk=N`), off by default because it solves fewer files of the sample
Issue: complete
Comment: #4074 The local walk (#4496) is built and measured, and stays off by default: `walk=50` solves 18 of 128 against 23 and 22 without it, and larger bounds do not help on the 17 files tried (docs/solver-research.md §7.9). Not tried: kissat's warm-up before the walk, and a walk that sees native XORs
Friction: other agents' builds on the measuring machine made times unusable for a before/after from another run; only side-by-side runs in one queue could be read
Disk freed: none (31 GB free, no target/nikaia-project-tests)
Reviewed: 62db2ad981b190074a8b052d9247f6119f7c0b63282c2872670134ce6348a1f1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
Supervisor: 2026-12-24: auto-accepted (Result/Deviation as written)
