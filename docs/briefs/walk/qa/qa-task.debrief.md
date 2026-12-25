1. **Most time:** finding where the three extra warnings came from. The same `drive.nika` draws 13 or 16 depending on which compiler binary checks it, so my first comparison of script versions with one binary showed nothing.
2. **Lookups:** that the census depends on the compiler, how to run `warnings.nika` on one file (it takes file paths; `scripts` alone counted 0 files), and which saved `target/bins/<sha>` binary predated the last `develop` merge.
3. **Checks:** `drive_issue_check` and `drive_queue*` (7 passed), `warnings.nika` and pre-push were useful. The `check` over 14 old versions of `drive.nika` was wasted, as was `nikaia fmt` on the script, which reflowed the whole file and had to be undone.
4. **Best change:** have `qa-input.txt` say whether each red step is also red on `origin/develop`, built with `develop`'s compiler.
5. **Missing from the input:**
   - `rules-gap`: which of the 16 warnings are the new three; `warnings.nika` lists all 16.
   - `knowledge: Scripts | A compiler change can raise NK1308 counts in scripts/*.nika without touching them, so diff the per-line warnings of a target/bins binary from before the change against HEAD's.`
6. `Fact: Scripts | nikaia fmt on scripts/drive.nika rewrites about 2,400 lines, so do not run it on that file for a small fix.`
   `Fact: Core | A new compiler warning in scripts/ is not counted when only a compiler .nika changes, so develop can sit above docs/warnings.baseline until a lane edits a script.`
7. `Fact: none`
