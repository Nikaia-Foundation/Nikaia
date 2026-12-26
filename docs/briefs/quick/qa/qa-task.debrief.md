1. **Time:** finding where the red came from (reading `drive.log`, `check.log` and the lowered files), before the 11:07 hand merge made it moot; after that, one background run of checks.
2. **Lookups:** what `merge-develop` does (`scripts/drive.nika`, about line 5680), and which `develop` commit the red check had merged, which I never established.
3. **Checks:** build, `lower-std`, fmt, clippy, 8 compiler tests, `unproved --check` and ADR refs, all green; the separate build and `lower-std` pass only confirmed what the merger had already built.
4. **One change:** `qa-input.txt` should name the `develop` sha the check merged, and say whether HEAD or `develop` has moved since the red.
5. - `rules-gap`: the input lacked the merged `develop` sha.
   - `rules-gap`: a resumed QA run is not told that someone else has since merged by hand (a66d77efc4).
   - `knowledge: Core | A resumed QA run checks git log for a hand merge of develop before looking for the cause of a merge-develop red.`
6. Fact: Shared checkout | A merge-develop red may already be cleared on HEAD by a hand merge made while QA was interrupted, so run `git log -1` and compare with the sha in `qa-input.txt` first.
7. Fact: none
