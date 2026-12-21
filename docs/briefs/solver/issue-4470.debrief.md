1. **Most turns:** working out that `switch_mode` isn't on `develop`. A search of `packages/logic/src` found nothing. Then `git branch -a --contains eacf3a6f9` showed the commit only on `origin/queue/sat-search`. That took about four turns, and it was cheap.
2. **Could have been handed to me:** which branch holds the code the issue tunes (`queue/sat-search`, not `develop`), and where kissat's source is. I found an earlier run's copy, kissat 4.0.5, in a scratchpad by chance.
3. **Checks run:** a grep for `switch_mode`, `git merge-base --is-ancestor`, and `git log --grep='Fixes #4434'`. None were wasted. No build, test or `solver.nika` run, which was right for a blocked run.
4. **One change:** when an issue is "Found while #N" and its probe names a commit, the driver should check `git merge-base --is-ancestor <commit> HEAD` before it starts a builder. If the brief said "this lane's HEAD lacks eacf3a6f9", the run would have ended in one turn.
5. **What the issue lacked:**
   - `broke I4`: no `Needs #4434` line, although `switch_mode` comes from #4434's unmerged commit.
   - `broke I5`: the probe's commit eacf3a6f9 isn't an ancestor of the lane's HEAD, so the probe doesn't run on the day's code, and the issue doesn't say so.
   - `rules-gap`: no rule asks an issue to name the branch or queue its code lives on when it builds on work not yet merged.
   - `knowledge: Measuring | the kissat 4.0.5 source sat in an earlier run's scratchpad (kissat/src/src/mode.c), not in the repository or target/`.
6. Facts for the next builder:
   - `Fact: Core | before planning, run git merge-base --is-ancestor <the commit the issue's probe names> HEAD; if it fails, the code lives on a queue/* branch and the run is blocked on the issue that commit builds.`
   - `Fact: Core | a function the issue names that grep can't find on HEAD is often on origin/queue/<lane>; git branch -a --contains <sha> shows where it is.`
7. Facts for the same work area:
   - `Fact: SAT search | the mode switching (switch_mode, stable/focused modes, rephasing) is in packages/logic/src/sv_sat.nika on origin/queue/sat-search from eacf3a6f9 (2026-12-21), not yet on develop 7c3d351fd.`
   - `Fact: SAT search | measure with nikaia run scripts/solver.nika -- compare --sat --timeout 60 --jobs 3 --files target/satcomp; the issue reports 25 of 128 solved at eacf3a6f9 (not re-measured in this run).`
