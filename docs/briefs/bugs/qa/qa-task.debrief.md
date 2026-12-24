1. **Cost:** reproducing a red that never reproduced: the pair alone, the pair from a copied compiler, then the driver's whole batch (539 passed; the driver's own run took 475 s). The tests dropped the child's stderr, so the log held only `exit 101`.
2. **Looked up:** how the driver runs its batch (`drive_tests_run` and `drive_tests_once` in `scripts/drive.nika`), and that its filter list is the last `LOCAL tests` line of the lane's `drive.log`.
3. **Checks:** the batch run, the two tests after the edit and `pre-push` were useful. The copied-compiler run added little, as the batch run covered it. `nikaia fmt` on the two test files was wasted: it rewrapped older lines, which I then reverted.
4. **Brief change:** have `qa-input.txt` or the QA template give the command that reruns the red batch exactly (filters, compiler copy, directory).
5. **Missing from the input:**
   - `rules-gap`: the failed programs' stderr.
   - `knowledge: Scripts | A red short-check batch is rerun with the names on the last "LOCAL tests" line of the lane's drive.log, one --filter each, from tests/compiler.`
6. Fact: Scripts | A test program that runs `nikaia run` through `process::command` should print `out.stderr` when `!out.ok`, or a red one in the suite shows only `exit 101`.
7. Fact: none
