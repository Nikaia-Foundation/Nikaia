1. **Most cost:** probing the optional-field shape variants one at a time (`ve`, `vn`, `vb`, `vc`, `vg`, `vm`, `vi`, `vo`, `vl`) before I found the real split. Function forms fail because the keep plan reads only `Ty::Named`. Grammar actions fail because they have no keep at all. A failed first build cycle (I wrote `_ =>` instead of `else`) and losing context to a summary also cost turns.
2. **Looked up:** how `buffers.nika` picks keep origins (`struct_made_by`, `held_text_field`, `lent_origins`), that `emit_keeps.nika`'s `KeepAt` is only Param, Frame or Task, and the issue text again after the summary. The brief could have named `buffers.nika` and the fact that grammar actions get no tether plan.
3. **Checks run:** the new test on both binaries, `nikaia test` filters keep, kept, lent, held and tethers (all green), the `lower-std` fixpoint, pre-push (expectations included) and the commit dry run. Wasted: filters `text_field` and `struct_made`, which matched no test, and a `nikaia run` on a file in a folder with no `nikaia.toml`.
4. **One change:** the brief should say up front that a `nikaia run` of a single file needs no project, and that a test program runs only through `nikaia test --filter`. Also: say that a grammar action has no keep, so a fix of a view that leaves an action is a design question.
5. **What the issue lacked:**
   - `rules-gap`: the issue offered "refuse or run" without saying which, and that choice is a decision.
   - `knowledge: Lowering | grammar action bodies get no keep plan (`--tethers` lists none), so a view of an action's local can never leave it today.`
   - My report's `Issue: broke I7` was wrong. The issue did mark its cause `suspected`, and my check showed that cause false: the view checks of `return` were not the gap, the missing keep in grammar actions is. The line should have been `wrong I7: <what the check showed>`.
   - The report itself has 22 lines, over the brief's limit of 15, mostly from the two Found probes.
6. `Fact: Core | the catch-all arm of a Nikaia match is \`else =>\`; \`_ =>\` is refused by lower-std and costs a cycle.`
   `Fact: Lowering | \`nikaia check --tethers F.nika\` shows the keep plan per function and lists nothing for grammar actions.`
7. `Fact: none`
