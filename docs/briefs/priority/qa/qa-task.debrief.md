1. **Most time:** `a_rejected_loop_guess_leaves_no_entry`. I spent about 15 turns on it with no cause found. I rebuilt the binary, ran the test on the two saved binaries, ran the build by hand to compare counts, and read `proofs_answers.nika`. The six `.len()` fixes took about 5 turns.

2. **Could have been handed:**
   - Which tests were red on `origin/develop` before the batch. Without that I couldn't separate a develop failure from a batch regression.
   - How `NIKAIA_DUMP_QUERIES` relates to the book: whether a question answered from the trail is dumped.
   - That `.bytes.len()` is the NK1383 spelling inside strings that tests write into a scratch project.
   - That a `target/bins/<sha>/` binary exists for each commit of the batch.

3. **Checks:**
   - Useful: grepping `len()` in the seven tests, then `nikaia test --both-settings --filter` on each.
   - Useful: the manual build reproduction in `/tmp/qa`.
   - Wasted: the `stat` and `git log` look at binary age, and the history searches for `a_rejected` (its grep matched a commit message that had nothing to do with the test).
   - Not run: `pre-push.nika`. No Rust changed.

4. **One change:** `qa-input.txt` should state, for each failing test, whether it also failed on the previous green `develop` commit. The driver can run a failing test on the base binary and print the result, which would have settled the last test in one call.

5. **Issue gaps:**
   - Failures with no probe or baseline: `rules-gap`. QA input has no rule asking for these.
   - The sweep commit's claim that it swept the repository: `wrong I7`. It missed six tests whose source is inside strings.

6. **Traps:**
   - Fact: Core | An NK1383 sweep by grep misses `.len()` on text inside source strings that tests write into a scratch project, so grep `tests/compiler/tests` for `\.len()` inside quoted source too.
   - Fact: Core | `target/bins/<sha>/nikaia` holds the driver's binary for each batch commit, so a test can be run on an older batch commit but not on `origin/develop`.

7. **Topic (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | `a_rejected_loop_guess_leaves_no_entry` at b64d445e0, 2026-12-19: the second `--no-cache` build dumps 33 questions while `nikaia.proofs` holds 154 result lines (139 proved, 12 refuted, 3 unknown). The test expects the two counts to be equal. I did not trace the cause.
   - Fact: Ledger and bounds proofs | `proofs_dump` is called only from `proofs_ask_normal` in `proofs_answers.nika` (3 sites). A question answered by its written text through `t.known` or the trail is never dumped.
