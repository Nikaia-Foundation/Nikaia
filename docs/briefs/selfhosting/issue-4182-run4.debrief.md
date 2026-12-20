1. **What cost the most:** the old binary lowered `Parsed::view` with `'static` lifetimes, so rustc refused the crate build (NK1343). Tracing that to `package_borrowing_types` in views.nika, which skipped a dependency's types that hold views, took most of the turns. After that, `nikaia fmt` rewrote all of views.nika (a 200-line diff), and I had to rebuild the file as HEAD plus only my hunk. Then the killed driver cut off the first pre-push, which takes about 10 minutes.
2. **What I looked up that the brief could have handed me:** how a `compiler::` type in crates/nikaia lowers (ADR-toolchain-package-reach-v1), and which `Parsed` fields `ParsedView` reads. I also had to grep for the 13 `parsed_view_of` call sites; one `where.nika` line in the brief would have saved that.
3. **Checks:**
   - Useful: the two-package probe on the old and new binary, the lower-std fixpoint, the it filters (89 and 117 ok), the `handed_back` filter, the lib tests and clippy.
   - Wasted: the first pre-push, lost when the run was interrupted, and the 200-line fmt diff, which I had to undo.
4. **Change that would save the most:** builder.md should say to run pre-push with `run_in_background` (it takes about 10 minutes and is lost if the run is cut off). It should also say that `nikaia fmt` on an unformatted compiler `.nika` (#4100) is checked on a copy, and only your own hunk is kept.
5. **What the issue lacked:**
   - knowledge: Lowering | A dependency's record of views returned from a `ref self` method needs the views pass to count library types with `tethered` fields, or the result is widened to `'static` (fixed in fde21304).
   - rules-gap: the issue's *Done when* still names "the *Ops traits" while the supervisor's comment defers LedgerOps to #4183. Nothing asks for *Done when* to be updated when a comment changes the scope.
6. **Traps:**
   - Fact: Core | `nikaia fmt` on a compiler `.nika` reformats the whole file while #4100 is open; commit HEAD's text plus your own hunk only.
   - Fact: Lowering | A Nikaia method in crates/nikaia that returns `compiler::ParsedView` lowers to `ParsedView<'_, …>` only on a binary that has fde21304; an older binary writes `'static`, so hand-patch the lowered line once to bootstrap.
7. **Work area (self-hosting block B0):**
   - Fact: Self-hosting block moves | `Parsed::view` (crates/nikaia/src/parsed.nika) replaces `check::parsed_view_of`; net hand-written Rust +28 −98 (2026-12-20, 2a800628).
   - Fact: Self-hosting block moves | pre-push on develop has 2 programs red before this change: let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it (975 passed, 2 failed; 2026-12-20, 2a800628).
