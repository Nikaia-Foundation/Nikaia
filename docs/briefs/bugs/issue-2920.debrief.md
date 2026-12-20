1. **Most cost:** one wasted build cycle, about 15 minutes. I followed the issue's suspected cause (the walk-copy step, `open_walk_copied_params`) and built that fix. `access_hands_back_its_view` then failed, because the `*` added for an `access` block that ends in its parameter (#1454) clashed with the new `|&c|`. Reading `git log --grep='#2615'` before the first edit would have shown at once that #2615 had left out the unknown content on purpose.
2. **Looked up:** commit 244c1f5b0, which added the #2615 door rule (`check_core_call_on_door_copies`). Also the `open_hulls` fact (#2690), the #1454 `door_copies` path and `is_a_hull_type`. The issue named the open-number files instead.
3. **Checks:**
   - Useful: the probes on the old binary, the hull and `.access` tests, the fails-before run, clippy, pre-push.
   - Wasted: the first cycle on the wrong hypothesis.
   - Partly wasted: running the hull tests with `--both-settings` before the `.access` sweep, which found the real breakage.
4. **Change that would have saved the most:** in builder.md, before building on a suspected cause, run `git log -400 --grep` on the issue that filed the Found (here #2615) and read its diff. A Found from a fix run often marks the exact case that fix left out.
5. **What the issue lacked:**
   - `wrong I7: the suspected cause (open_walk_copied_params sees items == null) is not where the fix belongs; check_core_call_on_door_copies (#2615) excluded content.is_unknown() on purpose.` My report said `Issue: complete`, which was wrong; it should say this.
   - `knowledge: Lowering | the #1454 door_copies "*" and copied_item_params "|&x|" must agree for an access block, or rustc refuses "{integer} cannot be dereferenced".`
6. **Traps the next builder will meet:**
   - Fact: Core | An incremental `lower-std` can rewrite `crates/nikaia-std/src/compiler/nikaia.proofs` and drop tens of thousands of lines; leave it out of the commit and put HEAD's copy back.
   - Fact: Probes | A lock of an open number (`SharedMut(3)`) is `SharedMut[?]` in `open_hulls`, not in `open_elements`; a lock of a list (`SharedMut([5, 6])`) is in `open_elements` (#2689).
7. **Next builder in this area:**
   - Fact: Lowering | Number fixes for lock doors live in `check_core_call_on_door_copies` (check_core_call_on.nika), `door_views_handed_back` (check_core_args.nika, check_core_method.nika) and `an_open_hull` (check_numbers4.nika); test them with `access_hands_back_its_view`, `a_door_over_a_copy_hands_the_value` and `hull_access_open_number` (2026-12-02, dab5a13a).
