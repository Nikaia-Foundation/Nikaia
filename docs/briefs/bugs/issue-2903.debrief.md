1. **Most cost:** two build cycles instead of one. My first draft took over D23's `mut self` take (`over_part == 2`). The expectations step caught it, but only after the build. If I had probed the existing tests about `let` over a field (`a_field_of_mut_self_…`, `let_moved_ref_parameter`) on paper first, I would have seen it before the first cycle.
2. **Looked up:** where NK2106's "bound to … by a `let`" message is built (`check_core_stmt_let`); the helpers `a_place_of_a_lent_parameter`, `a_place_of_a_lent_let` and `check_core_stmt_lent_let`; and that a `let` over a local's field is already a view (#1997, test `a_let_over_a_field_of_a_local_is_a_view`). The issue's suspect (`check_core_stmt_element_view` / `read_viewed`) was the neighbouring code, not the gate itself.
3. **Checks:**
   - Useful: the probe matrix on the old binary, three `lower-std` runs plus builds, the new test with `--both-settings`, fails-before on `$NIKAIA_OLD`, and `pre-push` with expectations.
   - Wasted: one `--only expectations` run against stale staged files. It checks what is staged, and I had not re-staged the fix or the re-record.
   - Wasted: one `commit.nika --dry-run` call whose output my own grep filtered away.
4. **Change to the brief or builder.md:** "Before the first build, list the tests whose `.stderr` holds the NK code you remove (`grep -l NKxxxx tests/compiler/tests/*.stderr`) and read each one: those are the expectations your change moves."
5. **What the issue lacked:**
   - `wrong I7`: the suspected gate was `check_core_stmt_element_view` / `read_viewed`. The real one is the text-only `a_lent_text_place` condition in the last `else if` branch of `check_core_stmt_let`.
   - `broke I5`: the probe gave only the tuple form. It did not say that `p.data` on a `ref` parameter, in a `for`, and through a lent `let` fail the same way.
   - `rules-gap`: the issue did not say that `let_moved_ref_parameter.stderr` pins the old NK2106 and has to be re-recorded under the decision.
6. **Facts:**
   - Fact: Core | `pre-push --only expectations` checks the staged tree, so stage the fix and every re-recorded `.stderr` before you trust its verdict.
   - Fact: Core | `nikaia fmt` on `check_core_stmt.nika` still rewraps five HEAD hunks (`check_core_place_params`, `check_core_params_turn`); restore HEAD and apply only your hunk.
   - Fact: Lowering and lower-std | A checker rule that lends a `let` must exclude `over_part != 0` (ADR-views-v5 D23), or it turns a `mut self` field take into a view (NK1104 instead of NK2108).
7. **Fact: none**
