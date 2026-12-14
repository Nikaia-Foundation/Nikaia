1. **Most time:** waiting for the single `lower-std` → build → `lower-std` cycle. Very few turns went to anything else, because the earlier fix (b97af6785, its code in commit bb7372f6e) showed exactly where to change things.
2. **Looked up:** the outline of `keeps.nika` and the code of the earlier fix for #3822. That fix's commit message was the best map I had. The brief could have named `keeps_lent_into_views` as the second place to change, next to `classify`.
3. **Checks:**
   - Useful: the probe matrix on the old binary, the cycle, `nikaia test --known`, the filtered `--both-settings` run (246 passed), the fails-before run with `$NIKAIA_OLD`, and `pre-push`.
   - Wasted: one call, because `probe.nika --file` refused a path under `/tmp` and I had to copy the probe below the working directory.
   - Barely needed: one extra `cargo build` after the cycle, run only to confirm the second `lower-std` had changed nothing.
4. **Change that would save the most:** Core should say that `probe.nika --file` takes only a path relative to the checkout, so a probe goes in `target/<brief>/`, not the scratchpad.
5. **What the issue lacked:**
   - Its "or a cut of them" claim: `wrong I7: a slice bound first (let bs = t.bytes[1..<3]) is a view and draws NK1106 when put in a Bytes field, so only plain t.bytes applies`.
   - Otherwise `complete`: the probe, the cause and the check that settles it were all right.
6. Traps the next builder will meet:
   - `Fact: Core | scripts/probe.nika --file refuses a path outside the working directory; put the probe under target/<brief>/.`
   - `Fact: Core | A report line appended after Attribution: breaks the trailer; insert every field before it.`
7. Work-area facts (keeps):
   - `Fact: Keeps (views lane) | crates/nikaia-std/src/compiler/keeps.nika: a struct literal's fields are judged in classify (what is kept) and in keeps_lent_into_views (what the struct carries along where it leaves); a new lending form needs both, and KeepsWalk maps such as literals and bytes_of carry what a let bound (2026-12-14, 26a19fe1).`
   - `Fact: Keeps (views lane) | The cycle after a keeps.nika body change finished in one background run with no fixpoint rebuild needed (2026-12-14, 26a19fe1).`
