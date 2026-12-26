1. **Most time:** three build and `lower-std` cycles of about 10 minutes each. One cycle was lost because my first `??` rule passed "viewed" into the left side, which held `cli::args()`, and then `nth` could not borrow the held local mutably. My test didn't include the issue's exact `cli::args().nth(..)` shape yet, so only the issue's own probe caught it. Waiting cost turns too: `pgrep -f <task-id>` matches nothing, and one wait hit the 600 s tool limit. The interruption meant one more `lower-std` on the merged tree.
2. **Looked up:** where the rule that stores a call's result in a local lives (`emit_core_reads.nika`: `emit_core_hold_owned_receiver` / `emit_core_hold_chain_base`), the `VIEWS`/`ELEMENTS` lists in `tiers.nika`, and that `??` is `Expr::Coalesce` in `ast.nika`. A grep for `__nikaia_held_` found them in one turn; the issue could have named the file.
3. **Checks:**
   - Useful: each shape on `$NIKAIA_OLD` before the fix; reading the lowered diffs after the first cycle, which showed six tool files rewritten for plain views, so I narrowed the rule to `??` values that start from a call; the 63 related tests; the fixpoint `cmp` of `lowered.rs`; pre-push.
   - Wasted: the first related-test loop, cut short by the `nth` break, and one cycle run before the test held the issue's exact shape.
4. **One change:** builder.md should say that the new test holds every shape of the issue's Found, copied whole, before the first build.
5. **What the issue lacked:**
   - `broke I5`: the second probe lacks `use std::cli` and stops at NK1117 as written.
   - `wrong I7`: the cause is not a temporary under `??` in general. It is the hold rule in `emit_core_hold_chain_base`, which knew neither list element reads nor `??`.
   - `knowledge: Lowering and lower-std | a view of a call's result kept in a let is held by emit_core_hold_chain_base in emit_core_reads.nika`.
6. Facts for the next builder:
   - Fact: Lowering and lower-std | rustc E0716 "temporary value dropped while borrowed" on a `let` means `emit_core_hold_chain_base` (`emit_core_reads.nika`) does not know the method or expression kind that views the call's result.
   - Fact: Lowering and lower-std | A wider hold rule rewrites tool files that use the shape (six on 2026-11-22, run of #2391), so read the lowered diff after the first cycle and narrow the rule before the fixpoint build.
   - Fact: Core | To wait on a background cycle in one call, use `timeout 590 tail --pid=$(pgrep -of '<text unique to the command>') -f /dev/null`; the task id is not in the process's command line.
7. Fact: none
