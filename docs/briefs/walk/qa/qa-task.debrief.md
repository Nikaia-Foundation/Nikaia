1. **Time:** the `--unproved-checks=error` run (about 5 minutes), then the reruns of the two script tests (single, with the driver's env, 51, 63, cold cache), none of which reproduced the failure.
2. **Looked up:** `drive.log` for the earlier autostash conflict and the second round's steps, `drive_tests_run` and `drive_cleanup` in `scripts/drive.nika`, and `ps` to see whether the #5131 builder was still alive.
3. **Checks:** useful were `git status` with the diff, and the unproved listing, which pinned line 3046. The cold-cache and 63-test reruns added nothing. No build, clippy or pre-push ran, since nothing changed.
4. **One change:** `qa-input.txt` should include `git status --short`, say whether a builder is still running, and give the failed tests' stderr.
5. **Missing from the brief:**
   - `rules-gap`: the QA task assumes an unpushed commit caused the red, and says nothing about a dead builder's uncommitted work.
   - `rules-gap`: no rule asks the input to carry a failed script test's stderr, so exit 101 came with no message.
   - `knowledge: Core | The driver's short checks, unproved.nika included, read the working tree, so uncommitted work can turn committed code red.`
6. Traps:
   - `Fact: Core | When a short check is red, run git status first: an interrupted builder's uncommitted .nika files are checked along with the commits.`
   - `Fact: Scripts | nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error lists each unproved site with its file and line in about 5 minutes (2026-12-25, HEAD 4a90dfa6).`
7. `Fact: none`
