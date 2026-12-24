1. **Time:** the rebuild and ratchet cycle (`lower-std`, build, `lower-std`, `unproved.nika --check`), with the check itself at 12 minutes, plus another full `nikaia check --unproved-checks=error` just to find the two sites. The earlier warnings round also spent long waits on `logic-sound`.
2. **Lookups:** which lines the grown `view_changes.nika` overflow sites were on, since `suite.log` gives only the count; and in the earlier round, that `std` methods taking a lambda have no `touches` line (ADR-touch-kinds-v1 §6).
3. **Checks:** useful were the ratchet check, `pre-push` and the three #4745 test programs. Wasted was one `check` call stopped by my own 110 s timeout.
4. **Best change:** `unproved.nika --check` should print each new site's file, line and expression when the ledger grows, so `suite.log` carries them.
5. **Issue gaps** (the work order was the QA input, not an issue):
   - `knowledge: Ledger and bounds proofs | The unproved ratchet's red output gives only per-file counts; the sites come from a separate nikaia check --unproved-checks=error run.`
6. **Traps:**
   - `Fact: Core | A resumed QA session may find qa-task.md and qa-input.txt rewritten for a new red step, so read both again before continuing.`
   - `Fact: Core | A new std method call with a lambda inside a pure function drops its touches = [] ledger line, so an assert over its callers is refused with NK1194.`
7. **Work area:**
   - `Fact: Ledger and bounds proofs | nikaia run scripts/unproved.nika -- --check took 12m01s wall on a changed compiler source, including the lower-std and build cycle before it (2026-12-24, commit 1881b2b9).`
   - `Fact: Ledger and bounds proofs | The compiler's unproved ledger stands at index 984, overflow 1005, division 3 (2026-12-24, commit 1881b2b9).`
