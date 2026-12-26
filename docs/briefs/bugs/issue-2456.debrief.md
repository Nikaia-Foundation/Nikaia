1. **What cost the most:** a wasted first gdb run. `nikaia check` needs a FILE, and the issue didn't name one, so I had to dig `src/main.nika` and "copy without `target/`" out of the #2451 commit message. My first timing script also failed, because gdb's `finish` inside a Python breakpoint doesn't work; `FinishBreakpoint` does.
2. **What I looked up:** the fixing commit (3ca6b0dce, under #2684), the call path `proven_for_lowering` → `proven_taken` in `bounds.rs`, and that `panics_worth` keeps some units out of the ledger's proof.
3. **Checks run:** `git log --grep`, gdb counts of the proof calls on a clean copy of packages/logic, gdb timing of the lowering's own walks, and the pinning test in both settings. Wasted: the first gdb run (no FILE) and the first timing attempt (`finish`). I skipped callgrind: it would have run for about 30 minutes and gdb answered the question.
4. **One change that would save the most:** builder.md could say: before reproducing a Found, run `git log -400 --grep` on the function the Found names (`proven_taken`, `summaries`), not only on `#N`.
5. **What the issue lacked:**
   - `broke I5`: it names no command. `nikaia check` on a package needs a file (`src/main.nika`) and a copy without `target/`.
   - `rules-gap`: the *Done when* ("hits on all 29 units") doesn't allow for units the ledger never proves (`panics_worth`).
   - **Correction to my report:** its `Issue:` line is wrong on two counts:
     - The "filed after the fix" claim (`broke I13`) is backwards: #2456 is older than #2684, so the fix came after the filing.
     - The `wrong I7` claim is also unfounded: the cause was true when filed and is only out of date now.
   
   Both should be dropped.
6. Fact: Core | `nikaia check` takes a FILE, never a package; a package-wide measure is `nikaia check src/main.nika` from the package directory, on a copy without `target/`.
   Fact: Probes | gdb with breakpoints on `nikaia::bounds::*` counts the proof takes in about 1 minute; for timing, use `gdb.FinishBreakpoint`, because `finish` inside `stop()` does nothing.
7. Fact: Ledger and bounds proofs | The ledger proves a unit in `contracts/panics.rs` (`proven_for_lowering`, only units `panics_worth` lists) and the lowering takes that proof in `bounds.rs` `proven_taken`, keyed by `question_of`.
   Fact: Ledger and bounds proofs | On packages/logic (2026-12-12, c0db999fd), `check src/main.nika`: 30 units, 24 ledger proofs all taken, 6 lowering-only walks of at most 0.01 s each, 61.9 s total under gdb.
