1. **Most time:** working out that the red was stale, by matching `check-result.txt`, `drive.log` and HEAD, then checking that the half-open merge in `target/check-tree` would be cleared.
2. **Lookups the brief could have held:** that the check for the mark runs in `target/check-tree`, the date and tested commit of the red, and whether HEAD had moved past it.
3. **Checks:** one `cargo build --profile fast` (already up to date, so it added little beyond `drive.log`'s green short checks). No tests rerun; the E0609/E0063 errors were not reproduced.
4. **One change:** the driver should not start QA on a red check when HEAD has moved past the checked commit and is green, or `qa-input.txt` should say so on its first line.
5. **What the input lacked:**
   - `rules-gap`: the checked commit's age against HEAD and the later green `SUITE` line.
   - `knowledge: Core | The check for the mark merges develop in target/check-tree, so its "shared checkout" ESCALATE can mean that tree, and drive_check_at's forced checkout clears its open merge.`
6. Fact: Core | A QA input's red can predate HEAD: compare the sha in `check-result.txt` with HEAD and look in `drive.log` for a later `SUITE <sha> short checks green` before reading errors.
7. Fact: none
