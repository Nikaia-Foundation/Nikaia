1. **Time:** the slow part was `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error`. It takes more than 2 minutes, and I ran it three times (a foreground call that timed out, then two in the background). I also spent probes working out that a guard literal of 2^62 does not prove but 2^60 does.
2. **Look-ups:**
   - Where the ledger lives (`nikaia.unproved`).
   - That `unproved.nika` names files by basename (`declared.nika`, not `check_declared.nika`).
   - That the brief's input is `docs/briefs/bugs/qa-input.txt`.
   - What the walk accepts as a guard.
3. **Checks:**
   - Run: `unproved.nika --check`, the full `check` listing, scratch probes in `/tmp/qa/p`, the `fold` tests in both settings, `commit.nika --dry-run`.
   - Skipped: `pre-push.nika` and clippy.
   - Wasted: the first `check` run, which I read with the wrong grep, and a `fmt` run on a scratch copy that showed no diff.
4. **Brief change:** state the command that lists the new unproved sites per file, and the guard bound that works. Add one line to the facts: "a literal guard past ±2^60 is not used by the walk; use ±2^60".
5. **Issue lacked:** `complete`. The QA input named the files and counts. The commits behind them were identifiable.
6. **Facts:**
   - Fact: Core | `nikaia check <pkg file> --unproved-checks=error` on the compiler package takes more than 2 minutes: run it once in the background and grep the output file for the `NK1313` lines of your files.
   - Fact: Core | The unproved walk proves `lo + 1` and `-x` after a guard like `x < -2^60 || x > 2^60 { return null }`, even for a local read from a struct's `i64?` field via `??`. A 2^62 bound does not prove.
   - Fact: Core | `lower-std` also rewrites `nikaia.proofs`; leave it out of a QA commit.
   - Fact: Core | `commit.nika` stages `LOWERED_DIGEST` itself in `lowered.rs`, and another agent's staged test files stay staged.
7. **Fact:** Ledger and bounds proofs | On 2026-12-22 (commit 67dbc0e9), the compiler package `nikaia.unproved` check was index 1006, overflow 1005, division 3 ("fell"). The ledger was not refreshed.
