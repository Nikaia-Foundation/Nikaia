1. **Most time:** three build and `lower-std` cycles with their filtered test runs, the longest about 19 minutes. The third only undid one needless `Coalesce` arm in `vc_stored_in`. Clippy ran twice: my `| head` hid the exit code, and the kernel killed a process for lack of memory during that run.
2. **Looked up:** the hook that runs before a choice is walked (`check_core_kept_choice` and its call sites), how a `match` is lent (`lent_scrutinees`), and the three passes behind a lent field (`view_changes.nika`, `buffers.nika`, `keeps.nika`). The commits for #5055 and #5212 showed most of it.
3. **Checks:** about 70 probes, `lower-std` to its fixpoint, `nikaia test --filter` on 11 words, clippy, `unproved`, `warnings`, pre-push. Wasted: the first clippy run, and several filter runs that overlapped each other and pre-push's 1293 expectations.
4. **One change:** have `builder.md` say to run only the new tests per cycle, then pre-push's `expectations` once, and the name filters only on the final build.
5. **Issue:**
   - `wrong I7`: `names_what_stands_here` was only half the cause; `check_core_flow_match` also took `o` apart.
   - `broke I7`: the cause's other forms (`with`, a variant's part, an assigned field, a declared `let`, a returned struct) were not named.
   - `knowledge: Lowering and lower-std | A field that holds a view is decided in four places: check_arm_leaves.nika lends it, view_changes.nika watches it, buffers.nika keeps a returned local, keeps.nika marks parameters.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A match over a place is lent by putting its subject into facts.lent_scrutinees before the arms are walked; its arms then bind views, and the emitter writes match &place.`
   - `Fact: Probes | Assigning a whole variable while a view of it is used is accepted by design (ADR-views-v5 D9, a new binding), so probe NK2305 with a field assignment or a push.`
   - `Fact: Core | Send clippy's output to a file and print its exit code; piping it through head hides both errors and the exit code.`
7. **Same area next:**
   - `Fact: Views in fields | Start from lent_choice_viewed and parts_a_view_keeps (check_arm_leaves.nika), vc_lent_ways (view_changes.nika), untethered_places (buffers.nika) and keep_field_value (keeps.nika).`
   - `Fact: Views in fields | Still failing at caac9af3 (2026-12-27): a parameter assigned to a view field or given by with counts as kept (NK2105); [] or null given to a viewed place, and a view of a block's own local, are NK1343.`
