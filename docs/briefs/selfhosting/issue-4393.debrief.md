1. **What cost the most:** about 40 turns bisecting an NK2105 that `lower-std` raised against the compiler's own `check_core_call_on.nika`. Nothing shows which callee's keeps entry marked a parameter as kept, so each guess cost a 1–2 minute `lower-std`. A smaller cost: `nikaia fmt` reshaped many unrelated pre-#2976 `if` heads, and I had to rebuild two files from HEAD by hand.
2. **What I looked up that the brief could have given:**
   - Where `copied_views` is turned into `*name` (`emit_expr.nika` ~1676).
   - That `lends_with` lends a package's own copying enum, and why.
   - The choice-leaf helpers in `check_arm_leaves.nika`.
   - How keeps is worked out: `keeps.nika` builds the graph, `lends.nika` `keeps_its` reads each callee's entry, by position.
3. **Checks run:**
   - The probe matrix on the old binary, which paid off: it gave 5 failing and 3 working shapes before any build.
   - The known test against the old compiler.
   - About 12 `$NIKAIA_OLD lower-std` bisect runs, the uncached-salt run, and one run with a temporary `.clone()` plus a diff of the lowered output, which was the most telling.
   - Wasted: the first fmt pass, the `Ty::Named { view, args }` hypothesis, and the method-to-free-function move (the same failure).
4. **One change that would have saved the most:** a debug switch, documented in builder-facts, that makes `lower-std` print the chain of kept parameters behind an NK2105 (callee, position, evidence). Second best, a rule: "an NK2105 in the compiler's own sources after your change: rerun with `.clone()` at that call and diff the lowered signatures first."
5. **What the issue lacked:**
   - `wrong I7`: it suspected the emitter's arm output. The emitter already handles `copied_views`; the missing part is in the checker.
   - `knowledge: Lowering` | A package's own `Copy` enum parameter is lent as `&T`, because `a_ledger_copies` reads only the library and described ledgers.
   - `rules-gap`: nothing in the issue said the fix might touch code that keeps inference reaches across the whole compiler.
6. **Traps for the next builder:**
   - Fact: Core | Running `nikaia fmt` on a whole compiler `.nika` file reshapes about 116 files' old `if` heads, so apply your edits to a HEAD copy and keep only your hunks.
   - Fact: Lowering | When `lower-std` refuses the compiler's own sources with NK2105 after an unrelated edit, add `.clone()` at the reported call, rerun, and `git diff lowered/`: the parameters that changed from `&T` to `T` show which keeps entry moved.
   - Fact: Lowering | Reaching `CheckState::value_leaves` from `check_core_flow_if`/`check_core_flow_match` makes `check_core_call_on`'s `on` kept (NK2105 at `check_core_call_on.nika:3662`), as of 2026-12-21 on aba1556a9.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Keeps inference is in `keeps.nika` (graph, `keeps_callees_first`, Tarjan components, `keeps_of_unit`) and `lends.nika` `keeps_its`/`keeps_at`, where an unknown callee or position counts as kept (`?? return true`).
   - Fact: Ledger and bounds proofs | `$NIKAIA_OLD lower-std` with one `.nika` changed takes about 1 minute per bisect step, measured 2026-12-21 on aba1556a9.
