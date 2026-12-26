1. **Most time.** The experiments themselves: each rod build plus a 60–150 s run took about 2 minutes, and there were six. Two were wasted:
   - My first scratch copy symlinked `target/satcomp`, and `compare --sat` refused it as leaving its root.
   - I started the restart_unit 90 variant with `(... &)` in the background. Its output was lost, so I waited 100 s for nothing and ran it again in the foreground.
2. **Looked up.** How to run `solver.nika` from a `git archive` copy. `$NIKAIA` must be a relative path, and the instance has to be copied into the copy, not linked. I also needed the rod's arguments: it has no conflict budget for `.cnf`, so `--stats` gives no counters on a timeout. And I found the research doc's paragraph on the lost file by grep.
3. **Checks.** The probe on HEAD was needed. So were the four variants: focused only, old policy on the tip, and restart units 90 and 110 at 47e13fdfc. Pre-push on the doc was needed too. The wasted ones were the symlink attempt and the lost background run.
4. **One change.** For a heuristic regression on a single satisfiable file, the brief should first order a sensitivity check: perturb one constant of the old search by ±10 %. If the result flips, the issue is closed as path luck. That would have settled it in three runs.
5. **What the issue lacked.**
   - `broke I5`: "It should stay solved" cites no ADR and rests on one run of a satisfiable file.
   - `wrong I7`: the focused mode alone and the old Luby restarts both time out on today's tree, so neither suspect is the cause.
   - `rules-gap`: no rule says a sat-instance timeout from one run must show it is robust before it is filed as a defect.
   - `knowledge: Core | compare --sat in a git archive copy needs the .cnf copied (not symlinked) under the copy's target/ and a relative $NIKAIA.`
6. **Traps for the next builder.**
   - Fact: Core | `solver.nika compare` refuses a file reached through a symlink out of the repository ("the name leaves the root it was given"), so copy the instance into the scratch tree.
   - Fact: Core | A `(cmd > file &)` subshell inside a tool call can lose its output when the call ends, so run each experiment in the foreground or with `run_in_background`.
7. **For the next builder on the SAT search.**
   - Fact: SAT search | Files: `packages/logic/src/sv_sat.nika` (`solve`, `search`, `switch_mode`, `rephase`, `keep_phases`) and the results log in section 7 of `docs/solver-research.md`.
   - Fact: SAT search | Measure: `nikaia run scripts/solver.nika -- compare --sat --timeout 60 --files target/satcomp/FAMILY/F.cnf`, from a `git archive` copy with `NIKAIA=<relative path to target/fast/nikaia>` for variants.
   - Fact: SAT search | 2026-12-21: `crafted-cec/0876c518` ran at 47e13fdfc with the c0ae8c232 binary. Restart unit 100 solved it in 45.0 s, 110 in 30.6 s, and 90 timed out past 120 s. Single satisfiable files flip by luck.
   - Fact: SAT search | 2026-12-21, c0ae8c232: that file times out in the default two modes (61,009 ms), in the focused mode alone (61,010 ms), and with the old Luby-100 restarts (past 150 s).
