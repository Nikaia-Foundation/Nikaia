1. **What cost the most:** the step-2 detour (the out-of-range literal reaching rustc). It took a full build cycle plus a revert-and-re-lower cycle and fixed nothing. Before that, two compile slips in my first draft each cost a cycle: NK2105 for `literal` used after `??`, then E0382 for `handled` moved by the `??`. The first background cycle was also cut off by a timeout and had to be rerun.
2. **What I looked up:** where a catch's fallback is checked (`check_core_flow_try_catch`), where literal text becomes owned text (`text_literal` in check_texts.nika), and how `number_asked` works (check_numbers4.nika). The brief could have named the first two.
3. **Checks run:**
   - Useful: the old-binary run of the test (5× NK1103), `--filter catch` (53 passed), the touched tuple tests run singly, pre-push, the fixpoint.
   - Wasted: the batch `--filter tuple` run (6 "settings disagree" failures that passed singly), and the whole step-2 build.
4. **One change to builder.md:** "A defect met off your path whose cause isn't found in one cycle goes to `Found:`; don't build a guess." That would have saved the step-2 cycles.
5. **What the issue lacked:**
   - `wrong I7`: it suggested an async or catch view check. The cause was `text_literal`'s rule that a tuple builds its text only when every part is text, and any call's catch with a mixed tuple was refused.
   - `broke I5`: it had no non-async probe (`pair(n) catch { ("z", 7) }`), which would have shown the cause is not async.
6. Traps the next builder will meet:
   - `Fact: Core | ` In Nikaia, `let v = a ?? b` moves both `a` and `b`, so test `a == null` and work out any value derived from `b` before the `??`, never after (NK2105, or E0382 in the lowered Rust).
   - `Fact: Lowering | ` A catch fallback's tuple literal goes through `text_literal`, which builds owned text only when every part is text; mixed tuples now go through `tuple_text_parts` (check_texts.nika).
   - `Fact: Core | ` An out-of-range literal inside a tuple (`let t: (i64, u8) = (1, 300)`) is not refused by the checker; rustc reports it as NK1343, while `let x: u8 = 300` gets NK1116.
7. `Fact: none`
