1. **Most turns:** finding every place a wait is checked in the 8,750-line `drive.nika`: `drive_queue_prune` (two places), `drive_queue_issues` and the `--queue-plan` subcommand. Setting up the probe repository's sha placeholders also cost a re-bless: my first try took `solver~1`, which is the wrong commit.
2. **Looked up:** how a driver test builds a throwaway git repository (`drive_relower.nika`), `drive_integrates` and `drive_queue_lane`, and where `docs/supervisor.md` holds the queue and pin rules. The issue named the functions, which helped.
3. **Checks:** `nikaia check scripts/drive.nika` (needed), the new test plus `--bless` (needed), the `drive_queue` filter (6 passed), `pre-push` (green) and the fails-before run of HEAD's script. Wasted: a `fmt` diff of `drive.nika`. Scripts are not in `fmt` style, and I ruled that out only after reading the diff.
4. **Change that would have saved most:** a builder-facts line saying `scripts/*.nika` is not held to `fmt` style, and pointing to the template for a temp-repo driver test (`drive_relower.nika`'s `sh`/`setup`).
5. **Issue judgement:**
   - `rules-gap`: item 4 asks for collected integration but names no way to mark a ref as handed over, while the red session's watcher still wakes on every new queue tip.
   - `rules-gap`: item 2 says only the lane's own ref counts, but does not say the integrator's HEAD holds the other lanes' queues. I added that exclusion myself.
   - `wrong I7`: none. Otherwise the issue was complete.
6. **Traps:**
   - `Fact: Scripts | A driver test that needs git state builds a bare origin.git and a work clone under fs::scratch() and runs {repo}/scripts/drive.nika with dir: set to the clone, as drive_relower.nika and drive_queue_met.nika do.`
   - `Fact: Scripts | scripts/drive.nika is not in nikaia fmt style (fmt --check lists it on HEAD), so its fmt diff says nothing about your change.`
7. **Work area:**
   - `Fact: Scripts | A lane's waits are filtered in drive_queue_prune (report waits and body waits) and drive_queue_issues by drive_issue_open, then drive_not_fixed_on_develop, then drive_not_met_on_queue (#4277, dbd266b9, 2026-12-20).`

One note on the file: the on-disk change to `drive_queue_met.nika` is my own `sed` (`solver~1` → `HEAD~2`), made before the re-bless, so the committed test and its `.stdout` match.
