**(1) Cost:** little overall. The main work was establishing that the red result was stale, by comparing `check.log`'s time, `drive.log` and the ancestry of `a111a993`.

**(2) Lookups:** whether the red merge already held the previous QA run's fix, and what `drive.log` recorded after it. The brief could have said both.

**(3) Checks:** ancestry, the log and a diff against `origin/develop`, with no tests or build. The `merge-tree` run showed conflicts in lowered files that I did not resolve or build, so it settled nothing.

**(4) One change:** before starting QA, the driver should drop a red mark whose commit lacks a later commit that already passed the short checks, or at least print both SHAs and their times at the top of `qa-input.txt`.

**(5) Issue:**
- `knowledge: Core | After a driver restart, qa-input.txt can repeat an old red mark, so first run git merge-base --is-ancestor <last fix> <red sha> and search drive.log for a later "SUITE <sha> ... green".`

**(6) Traps:**
- `Fact: Core | check.log can be older than qa-input.txt, so compare its modification time and the red merge's SHA with HEAD before diagnosing.`

**(7) Work area:**
- `Fact: none`
