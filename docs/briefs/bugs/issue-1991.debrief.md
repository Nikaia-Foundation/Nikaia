1. **Most cost:** working out why the clean shape (`takes("lit")`, or `m.len()`) compiled while `takes(String())` was refused. I chased a re-check pass, the facts and `lent_text_views` through several files. The trigger turned out to be simpler: `m` is refused only when it goes to a parameter that also gets owned text. My first probe, `a.nika`, also cost turns: it had an unrelated NK1146, and any other error makes NK2106 show in shapes that otherwise pass.
2. **Looked up:** where the let gate lives (`check_core_stmt_let` near line 1110, the `a_lent_text_place` exemption), `a_place_of_a_lent_parameter` in `check_boundary.nika`, `lent_here` in `check_takes.nika`, and that the NK2106 text comes from `check_values.nika:330` through `hands_over_path_of`. All of this could have been one *Locations* line.
3. **Checks run:**
   - The probe matrix on the old and the new binary.
   - The new test, once on `$NIKAIA_OLD` and once `--both-settings`.
   - The tests/compiler filters `lent`, `view`, `text_field`, `for_` and the three NK2106 `.stderr` tests.
   - A scratch build of the logic package and its non-linear lemma test.
   - The lower-std cycle with its fixpoint, `cargo fmt`, clippy and pre-push.

   **Wasted:** my hand-written wait loop after the cycle (it hit the 600 s limit for nothing), and reading `check/mod.rs` and `check_walked` while hunting for a second pass.
4. **Change that would save the most:** builder.md should say plainly that `nikaia run FILE` inside `tests/compiler` refuses (not the entry point), so a test is run on the old binary from a scratch copy.
5. **What the issue lacked:**
   - `wrong I7`: "the same over a ref parameter compiles" holds only when the callee's parameter is an either parameter. The repro needs `takes(String())` somewhere, and the issue did not say so.
   - `broke I4`: no minimal probe; the shape had to be cut down from `sv_lemma.nika`.
6. Two facts:
   - `Fact: Core | A probe that draws any other error also shows NK2106 in let shapes that otherwise pass, so clear every unrelated error from a probe before reading its ownership refusals.`
   - `Fact: Views | The let gate's exemption from NK2106 (check_core_stmt_let, a_lent_text_place / a_place_of_a_lent_let) covers only String places; a non-text struct field of a ref parameter or lent let is still refused, consistently in both forms.`
7. `Fact: none`
