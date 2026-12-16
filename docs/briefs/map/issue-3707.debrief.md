1. **Most time:** finding how the checker knows that a name is a `comptime`, and then checking the roughly 15 readers of `without_mut` before changing the model. The build cycle and the touched tests were waiting time, not turns.
2. **Looked up that the brief could have handed me:**
   - ADR-287 D7: "a `comptime` is a value, not a place".
   - NK1139's spec row, which already covers `raw::address_mut`.
   - `check_core_comptime_binding` (`check_core_comptime.nika`), where the binding is made.
   - `a_changed_binding_says_mut` (`check_reports.nika`), where the refusal is written.
3. **Checks run:** the probe on the old binary, six shapes before and after, the fails-before run on `$NIKAIA_OLD`, the bless, the touched filters (61 tests), clippy and `pre-push`. All were useful except two: the `NK1331`/spec-table greps, which a pointer to ADR-287 D7 would have made unnecessary, and the first `nikaia fmt` of `check_core_stmt.nika`, which pulled in formatting of code that was already unformatted at HEAD and had to be undone.
4. **One change that saves the most:** a line in builder.md: "a new kind of refusal first checks whether an existing NK row already covers it (`The same code refuses…`) before treating it as needing a new code".
5. **What the issue lacked:**
   - `wrong I5`: the probe does not compile as written (`m.is_null()` is NK1171), so it never reaches NK1343.
   - `rules-gap`: the issue named one shape, while the same cause silently accepts four others (assignment, `mut` hand-over, `for mut`, a local `comptime`).
   - `knowledge: Core | ADR-287 D7 already says a comptime has no address and no mut form, so a change to one is a checker refusal under the existing NK1139.`
6. Traps the next builder will meet:
   - Fact: Core | `nikaia fmt` on `check_core_stmt.nika` also rewrites lines that were unformatted at HEAD (around `check_core_place_params`), so restore the file and reapply only your own hunk.
   - Fact: Core | `scripts/probe.nika --file` refuses a path outside the checkout, so copy the probe below `target/` first.
7. Work area: checker, mutability.
   - Fact: Checker mutability | Every "may this name change" decision reads `CheckLocal.without_mut` (`CheckImmutable { at, kind }`): `null` means a `mut` place, and `a_changed_binding_says_mut` in `check_reports.nika` writes NK1138/NK1139/NK1331 by `kind`. Added `CheckKind::Comptime` (06c2f960, 2026-12-13).
   - Fact: Checker mutability | Comptimes from another file of the package (`host.constants_beside()` in `check_defaults.nika`) are still bound with `without_mut: null`, so a change to one is untested and probably still accepted (2026-12-13, 06c2f960).
