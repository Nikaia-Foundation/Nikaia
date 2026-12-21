Result: done
Files: docs/solver-research.md
Commit: solver-research: the crafted-cec file the two modes lost is path luck, not a regression
Body: Closed as by design: a satisfiable file's solve time in `sv_sat.nika` `solve` hangs on the search path, not on the two modes. Probe `compare --sat --timeout 60 --files target/satcomp/crafted-cec/0876c518e5653369e20fb1ee0bb8db40.cnf` on c0ae8c232 (target/fast built from HEAD): `ours timeout 61009ms`. On a `git archive` copy of 47e13fdfc's packages and scripts with today's binary: `ours sat 45037ms` (Luby unit 100); with `restart_unit: 110` `sat 30610ms`; with `restart_unit: 90` `timeout 121017ms` at `--timeout 120`. On a copy of c0ae8c232 with `mode_init: 1000000000000` (focused mode only, so `pick` never reads `target`): `timeout 61010ms`. With 47e13fdfc's Luby-100 restarts and saved phases put back on top of that copy: `timeout 151017ms` at `--timeout 150`. So the old search loses the file when its restart unit moves 10 %, and today's search loses it with the old restart policy too. No ADR or Part I-III section asks for this file to be solved. The commit corrects section 7 of docs/solver-research.md, which called the loss "likely a real loss of the new search", and records these figures there.
Fixes: #4471
Tests: `nikaia run scripts/pre-push.nika` green with the doc staged (index, fmt, adr-refs, version); no code changed, so no tests ran
Gate: green
Deviation: no known-defect test was written, because the issue is closed as by design and no program shows a defect
Found: none
Needs: none
Changelog: none
Issue: wrong I7: neither suspect is the cause. The focused mode alone, which never decides by `target`, times out (61010 ms), and the old Luby-100 restarts on today's tree time out too (151017 ms at 150 s); the old search itself flips from sat in 30.6 s to a timeout past 120 s when its restart unit moves from 110 to 90; broke I5: the expected result "it should stay solved" cites no ADR or section and rests on one run of a satisfiable file
Comment: #4434 The crafted-cec file 0876c518 that the two modes lost is path luck, not a regression: 47e13fdfc's search solves it in 45.0 s with Luby unit 100 and 30.6 s with 110, but runs past 120 s with 90 (#4471)
Friction: `compare --sat` refuses a symlinked `target/satcomp` in a `git archive` copy ("the name leaves the root it was given"), so the file has to be copied in
Disk freed: scratch copies removed; target/nikaia-project-tests 430M, / 52G free, no new cache entry over 100 MB
Reviewed: c0e49e567a07ff3b0591a84a2476652825b454941b1ab33ae4ea0289245a977b
Pushed: local 2b6a279df0924f943e28972b26d880fd5a679c0c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdMobXXsAux3BCrrzj
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
