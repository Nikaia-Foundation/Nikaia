1. **Most cost:** the fails-before run. The old `drive.nika` hard-codes `scripts/issue-check.nika`, so my first try just ran the real script and proved nothing. I had to copy HEAD's file into the scratchpad and sed the path to the broken script. That cost two turns.
2. **Looked up:** how `process::run` takes `env:` and `stdin:` (I grepped the `drive_*` tests and `release.nika`), and that `drive.nika` already has `use std::env` and `use std::io`. The brief could have named one call site of each.
3. **Checks:** `drive_issue_check` three times (each step needs its own bless), `drive_queue_waits` once, `pre-push` per step, `commit.nika --dry-run` per step. None of these were wasted. One first dry-run grep printed nothing because my filter was wrong, so I ran it again.
4. **Change that would have saved most:** a rule in builder.md: for a fix in `scripts/X.nika`, run the fails-before as `git show HEAD:scripts/X.nika > $S/old/scripts/X.nika`, started from the checkout. That is the script-side twin of the `$NIKAIA_OLD` rule.
5. **What the issue lacked:**
   - `broke I8`: *Done when* asks for `--body -` "without an NK1308 warning", but I11 keeps `--body FILE`. NK1308 is raised when the script is built, from that branch, so the two can't both hold.
   - `rules-gap`: the issue didn't say whether a check failure should also get the label swap and comment of a refused issue. I chose "held back only", since a broken script would otherwise relabel every ready issue.
   - `knowledge: Scripts | a compile-time warning (NK1308, NK1385) is printed on stderr on every nikaia run of a script, whatever branch the arguments take.`
6. Facts for the next builder:
   - Fact: Scripts | `drive_issue_check` reads `NIKAIA_DRIVE_ISSUE_CHECK` as the script path, so a test reaches a broken check script without a repo copy (#2466).
   - Fact: Tests and the gate | a fails-before run of a `scripts/*.nika` change is HEAD's script from `git show HEAD:scripts/X.nika`, run from the checkout so its relative paths still resolve.
7. Work-area facts:
   - Fact: Scripts | the driver's form check is `drive_issue_check` and `drive_check_failure` in `scripts/drive.nika`; its test is `tests/compiler/tests/drive_issue_check.nika` (about 1 min alone; 2026-11-22, a2286213).
