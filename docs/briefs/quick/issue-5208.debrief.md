1. **Most time:** five full cycles (`lower-std`, build, `lower-std`) of roughly 10 minutes each. One failed in rustc on a use after move the checker had accepted. Three more came from shapes I probed only after building: an element base, a `ref T?` field, and a copy handed back.
2. **Looked up:** how `vc_view_of`, `vc_stored_in` and `vc_lent_parts` split the work, what `view_holders`, `copied_apart` and `lent_fields` mean, and `untethered_struct` in `buffers.nika`. The known defects #4865, #4866, #4942 and #4982 touch the same area, and the brief named none.
3. **Checks:** probes, 1502 filtered programs, `test --known`, unproved, warnings, clippy, pre-push, and 80 Rust tests, all green at the end. Wasted: the Rust tests ran twice because `head` cut off the result line, one `.stderr` was recorded from inside `tests/compiler` and was wrong, and the separate warnings run repeated pre-push.
4. **One change:** have `builder.md` ask for a "handed back from a function" probe whenever a change makes the checker accept a new lent form. That would have saved two cycles.
5. **Issue lacked:**
   - `rules-gap`: the neighbouring shapes that fail the same way without `with` (`h = g`, `o.h`, a branch, two places).
   - `rules-gap`: the known defects in the same area, above all #4865, which the same fix closed.
   - `knowledge: Lowering and lower-std | A view watched by the change walk comes from two places in view_changes.nika: vc_view_of for what a value views, vc_stored_views for parts lent into ref fields.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A form the checker newly lends into a ref field also needs untethered_struct and untethered_let in buffers.nika, or handing the struct back is NK1343.`
   - `Fact: Probes | Record a known defect's .stderr from a scratch directory with the file under tests/, since a check inside tests/compiler reads the sibling files.`
   - `Fact: Core | a = f(a) ?? a passes the checker and fails in rustc (2026-12-26, reported as a Found), so a clean lower-std does not rule out a use after move.`
7. **For the next builder here:**
   - `Fact: Views and changes | Key files: view_changes.nika (the walk), check_copies.nika (holds_views_itself, a_field_of_views_taken), check_core_places.nika (check_core_places_lent_to), buffers.nika (untethered_struct).`
   - `Fact: Views and changes | Still NK1343 at 637f4ee3 (2026-12-26): a struct of views put into a tuple, a list literal or push, then its source changed.`
   - `Fact: Views and changes | nikaia test in tests/compiler with 11 filters (view, struct, with_, watch, chang, lent, lend, kept, field, borrow, assign) ran 1502 programs, all green, 2026-12-26, on the tree of 637f4ee3.`
