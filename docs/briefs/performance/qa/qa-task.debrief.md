1. **Most cost.** The first `nikaia check` of one file timed out at 110 s. Its second run was the full `assets.nika --unproved-checks=error` check, which prints about 40k lines of output. Finding the single new site (line 2784) in that output took several greps.

2. **Look-ups the brief could have handed me.**
   - The red step is a ratchet over a package. `scripts/unproved.nika --check` names only the file (`project_drive.nika overflow 5 (ledger 4)`), not the line.
   - `nikaia.unproved` is the per-file ledger.
   - The command that lists the sites is `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error`. It needs a background run or a long timeout, and the output needs filtering to NK1313 lines.
   - The batch commit that added the site is the one to look at first. `git log` on the file gave it at once.

3. **Checks.**
   - Ran: the full unproved check (once before the fix and once after), `lower-std`, `unproved.nika --check`, and the commit dry run.
   - Wasted: the first 110 s check on a single file, which timed out.
   - Skipped: `pre-push.nika`, the touched tests, and the cache cleanup. I did not run a test that exercises `project_drive_static_libc`.

4. **One brief change.** For a red `unproved --check`, tell the QA agent to run the full `assets.nika --unproved-checks=error` command in the background, filter it with `grep -A1 'error\[NK1313\]' | grep -o 'FILE:[0-9]*'`, and diff the lines against the batch's changed hunks.

5. **Issue gaps.** `complete`. This is a QA brief, and the failing step and the unpushed commits were enough.

6. **Traps.**
   - Fact: Ledger and bounds proofs | A `while k + 1 < n` loop gives an unproved overflow on `k + 1`. Writing `for k in 1..<n` and reading `a[k - 1]`, `a[k]` is proved and keeps the same meaning.
   - Fact: Ledger and bounds proofs | After editing a `.nika` of the compiler package, `lower-std` rewrites `nikaia.proofs`, and that file belongs in `Files:` of the commit.

7. **Next builder in the work area.**
   - Fact: Ledger and bounds proofs | The check is `nikaia run scripts/unproved.nika -- --check`. On 2026-12-22, after commit 8cfd1a3b, `crates/nikaia-compiler/src` read index 1004, overflow 1006, division 3. `crates/nikaia-std/src` read index 10, overflow 52, division 6. `crates/nikaia-std/src/runtime` read index 9, overflow 64, division 1.
   - Fact: Ledger and bounds proofs | A full-package `--unproved-checks=error` check takes several minutes. It printed 2013 NK1313 errors on 2026-12-22.
