1. **Cost:** seven build/`lower-std` cycles of about 10-20 minutes each. Two came from my own slips: I read `last_resolved` after `check_core_method_resolved` had cleared it, and I marked `either_items` in the wrong function. One more was forced by the merge of `develop` during the interruption.
2. **Looked up:** how `view_changes.nika` fits together (`vc_view_of`, `vc_receiver_lent`, `vc_loop_view`), the places a new checker fact has to be passed through, and what `.collect()` gives on text.
3. **Checks:** 45 shapes on the old binary first (worth it), nine `--both-settings` filters, 1113 expectations, clippy, four unit modules, `lower-std` fixpoint. Wasted: a unit filter that matched 0 tests, a package sweep without a file argument, `--only expectations` with nothing staged, and `fmt` on whole files.
4. **One change:** `builder.md` should say to trace a new checker fact on one probe per call path (named method, field, text-pass step) before the first full cycle.
5. **Issue lacked:**
   - `wrong I7`: the cause was unknown, and the defect held for every walk, `let` and `for`, not only `extend` over another element.
   - `rules-gap`: a decision that dictates help text should have that help run once. The bare `.collect()` it named draws NK1343 on text.
   - `knowledge: Probes | A .collect() of a text walk is a list of views of the source; .cloned().collect() copies, and split/lines need .map(fn(x) { x.clone() }).collect().`
6. **Traps:**
   - Fact: Lowering and lower-std | `check_core_method_resolved` sets `state.flow.last_resolved` to null, so later code must use the local `resolved`.
   - Fact: Lowering and lower-std | The text pass's `either_items` and its kin return early in `check_core_method_walked`, before `check_core_method_called`, so a fact about walks must be recorded there too.
   - Fact: Lowering and lower-std | After a merge of `develop`, `target/bins` may hold no binary that lowers the tree; add your generated hunk to the lowered `.rs` by hand, build, then run the new binary's `lower-std` to its fixpoint.
   - Fact: Core | Stop only your own process by PID; `pkill -f "nikaia lower-std"` can also hit the driver's check.
7. **Next builder:**
   - Fact: Views and borrows | NK2305 is decided in `view_changes.nika`; a new checker fact for it goes through `check_facts`, `check_walked`, `emit_contracts`, `ledger_columns.nika`, `view_changes.rs` and `check/host.rs`.
   - Fact: Views and borrows | Still not followed at 1cf95be4 (2026-12-25): a lambda bound to a name, a `let` of several names, a `collect` of text views, and a bare cut handed to `extend` (#4923).
