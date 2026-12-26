1. **Cost:** little overall. The one long step was rerunning clippy alone (1m44s). The input file and `drive.log` were quick to read.
2. **Lookups:** whether the rerun fix `16796ac68c` was in HEAD, and whether the running driver predated it (`ps` start time against commit date).
3. **Checks:** `cargo clippy --all-targets -- -D warnings` alone was needed. I skipped `fmt`, `pre-push` and tests because nothing changed, so none were wasted.
4. **One change:** `qa-task.md` should say that a step ending in `signal: 9, SIGKILL` is rerun alone first, and if it is then green, the report is `done` with no commit.
5. **Missing from the input:**
   - `knowledge: Scripts | A running driver keeps the drive.nika it was started with until it restarts, so a driver fix committed later does not apply to its current round.`
6. `Fact: Scripts | A short check red with "(signal: 9, SIGKILL" is a memory kill, not a lint: rerun it alone, and compare the driver's start time (ps -o lstart) with the commit date of any driver fix.`
7. `Fact: CI and caches | cargo clippy --all-targets -- -D warnings alone takes 1:44 and is green, but was killed at 1707 s beside the other short checks (2026-12-26, 72459d7e29).`
