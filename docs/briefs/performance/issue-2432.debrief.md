1. **Most cost:** one wasted test round (about 1.5 min). My fake LOWER ended its `if` block with `false`, so it went on with `; {lower}` and passed. That made the new case pass from their side and hid the third way. The fix was `exit 1`.
2. **Looked up:** where the merge regeneration lives (`drive_merge_regenerate`), and that `drive_tree_exe` and `drive_merge_lower` share the binary path `target/ledger-target/fast/nikaia`. That shared path is why the LOWER string can stay as it is. I also had to find that the #2253 test sits in `drive_relower`, not `drive_pull`. The brief could have named all three.
3. **Checks:** `drive_relower` four times (two needed, plus the fails-before run on a `git archive` copy) and pre-push. None of them was wasted. I skipped the build and the clippy run, since there was no Rust and no tools change.
4. **Brief/builder.md change:** for a change to `scripts/*.nika`, say "find the test by grepping the function name and the message words in `tests/compiler/tests/*.stdout`". `grep "trying ours"` found the right test at once.
5. **What the issue lacked:**
   - `wrong I5`: *To build* 3 names the `--pull` form, but the stub BUILD/LOWER cases for this path are in `drive_relower` (`--merge-fetched`).
   - `knowledge: Scripts | drive_tree_exe builds into the same tree target whose binary drive_merge_lower's LOWER runs, so building their tree swaps the compiler LOWER uses without changing the command.`
   - `knowledge: Scripts | a drive test whose path can reach drive_tree_exe needs a stub cargo on PATH, or the real cargo prints a temp path into .stdout.`
6. **Traps for the next builder:**
   - `Fact: Scripts | a stub shell command passed as LOWER/BUILD to drive.nika must fail with exit 1, not false inside an if, since the driver appends more commands and only the last status counts.`
   - `Fact: Scripts | a new fallback in drive_merge_regenerate changes the escalation text of drive_relower's failing cases, so bless that test and review all its hunks, not only the new case.`
