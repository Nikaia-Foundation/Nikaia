1. **Most cost:** tracing why the let form still gives NK1343 after the return-form fix. The checker (check_takes `an_element_given_away` skipping a "bound to" taking, check_arm_leaves `hands_over_read_at` returning early for text choices) and the emitter disagree, across three files. On top of that, my first fix falsely refused `Vec[i64?]`, which cost two extra build cycles.
2. **Looked up:** where the lent-element give-away check lives (check_core_leaves `check_core_a_lent_place_given_away`), `state.facts.list_indices`, `takes_away`/`copied` vs `does_not_copy` (which excludes String), ADR-text-representation-v2 D13, the #2902 `for` path, and whether #979 is decided.
3. **Checks:** the probe on HEAD, a neighbour matrix (return / if / match / let, String? / Q? / i64?), the new tests on both binaries, `--known`, pre-push with expectations. Wasted: one build with `does_not_copy`, which `takes_away` would have avoided. Also a `nikaia fmt` whose output I had to throw away.
4. **Change:** builder.md should say that `nikaia fmt` on a compiler `.nika` may re-indent HEAD's `&& ... {` continuation blocks. Keep only your own hunks; pre-push fmt is green without them.
5. **What the issue lacked:**
   - `broke I7`: no suspected file or function; the cause sits in check_core_leaves / check_takes / check_arm_leaves.
   - `rules-gap`: no neighbour shapes. `return v[j]` and `let n = v[j]` fail for separate causes, and `Vec[Q]` with a non-optional struct fails the same way.
   - `knowledge: Lowering | a nullable element was skipped in check_core_a_lent_place_given_away as a map read, so list options escaped NK1131.`
6. `Fact: Core | nikaia fmt on a compiler .nika re-indents HEAD's multi-line && conditions; commit only your own hunk (pre-push fmt passes without it).`
   `Fact: Lowering | state.does_not_copy(world, String) is false; to ask "does this type move" use !state.takes_away(world, T) || state.copied(world, T).`
   `Fact: Lowering | a let of a lent list's element or of a match arm yielding one ("bound to") is not checked for taking (#979 comment in check_takes.nika), so such shapes reach rustc as NK1343.`
7. `Fact: none`
