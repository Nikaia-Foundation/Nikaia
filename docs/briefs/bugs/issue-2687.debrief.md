1. **What cost the most:** the build cycle itself (about 10 minutes) plus one extra build and `lower-std` to confirm the fixpoint. The cycle's `git status` line always shows `lowered/` as changed after any `.nika` edit, because it compares with HEAD. So it cannot tell whether the *second* `lower-std` changed anything. I hashed `git diff` before and after a rebuild to settle it.
2. **What I looked up:** where a `for` element's binding type is decided. It is `check_core_stmt_for`'s binding loop (`lent`, `lent_by_a_call`, `bound = view_of_type`). The emitter writes `&` from that type. The issue pointed at `emit_stmt_for`, so two reads of `emit_stmt.nika` went for nothing.
3. **Checks:**
   - Useful: the issue's probe and `nikaia lower` (the lowered line showed `&name` at once), a neighbour probe (a call returning a view, which failed the same way), the fails-before run on `$NIKAIA_OLD`, the `a_for_over` tests in both settings, the `loop` tests, and pre-push.
   - Wasted: reading the 300 lines of `emit_stmt_for`, and the extra fixpoint build, which a clearer cycle rule would have made unnecessary.
4. **One change to builder.md:** in the cycle, say "save `git diff lowered/ | md5sum` after the first `lower-std` and compare it after the second". Today it says "if the second `lower-std` changed a lowered file", which the `git status` line cannot show.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, `emit_stmt_for` writing `contains_key(&name)`, is not the cause. It is the checker's `for` binding in `check_core_stmt.nika`, which treats the element as owned when the loop does not walk a variable or field directly.
   - `rules-gap`: the Found named only the `??` form. The call form (`for x in names(t)`, where `names` returns `ref Vec[String]`) fails the same way, and no rule asks for the nearby forms to be probed when a Found is filed without a traced cause.
   - The *To build* item asking for an uncached `lower-std` of a `git archive` copy was not needed here: `nikaia lower` on the probe was enough.
6. Fact: Core | After any `.nika` edit, the cycle's `git status` of `lowered/` is never empty, so judge the fixpoint by comparing `git diff crates/nikaia-std/src/compiler/lowered | md5sum` before and after the extra build and `lower-std`.
   Fact: Lowering | Whether a `for` element is a view (and so whether a call argument gets `&`) is decided in `check_core_stmt_for` (`bound = view_of_type(element)`), not in the emitter. A loop over something that is a view but not a variable or field is `lent_by_a_call`.
7. Fact: none
