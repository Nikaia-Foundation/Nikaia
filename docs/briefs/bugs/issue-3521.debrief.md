1. **What cost the most:** three build cycles, about 10 minutes each. The second cycle showed that my first fix for `peek(self.c)` walked every argument twice. That drew a false NK2105 in `proofs_answers.nika`, which I had not touched, and a third cycle was needed. The `nikaia fmt` detour cost two turns: it reformatted whole files, so I had to put my edits back onto HEAD's text.
2. **What I looked up that the brief could have given:** where NK1131's "this method only borrows `self`" check lives (`check_core_leaves.nika`, called from `check_core_args_other`). Also that the emitter's `copied_args` path already writes `*` before a field base.
3. **Checks run, and which were wasted:**
   - Useful: the probe on `$NIKAIA_OLD`, the cycle with its fixpoint, the filtered program tests (shared, copied_out, open_number) and `pre-push` with the expectations step.
   - Wasted: the first cycle's test run. It used a probe file that already showed the `self.c` failure before the build, and I did not act on it then.
4. **The one change that would have saved the most:** builder.md should say that a new `check_core_expr` call on an argument that is already checked is not free of side effects. It records moves, so a `??` walked twice draws NK2105. That rule would have saved one whole cycle.
5. **What the issue lacked:**
   - `rules-gap`: the Found named only the `s.c` shape. The method shape `self.c` has a second, separate cause (NK1131 in `check_core_a_field_of_a_borrowed_subject_given`), and no rule asks a Found to try the `self` form of a field path.
   - `knowledge: Core | nikaia fmt on check_arguments.nika or check_core_args.nika rewrites lines outside the change, because HEAD is not in the current fmt style.`
6. **Traps for the next builder:**
   - Fact: Lowering and lower-std | Calling `check_core_expr` a second time on a call argument records its moves again, so a `??` argument draws a false NK2105 in some other compiler file; gate the extra walk to the shape you need, such as `check_core_field_of_self`.
   - Fact: Core | Some compiler `.nika` files are not in `fmt` style at HEAD (`check_arguments.nika`, `check_core_args.nika` on 2026-12-18, 18743fc8c), so run `fmt` on a scratch copy of HEAD first to see whether it would reformat the whole file.
7. **For the next builder in this area:**
   - Fact: Checker arguments | Copying a `Shared` of a copying word out to a parameter is decided in `check_arguments.nika` (`copied_args`, gated by `check_arguments_a_place`), and the emitter writes it in `emit_core_args.nika` (`*` + `emit_core_postfix_base`) (078838c2, 2026-12-18).
   - Fact: Checker arguments | A field of `self` handed as an argument also passes `check_core_a_field_of_a_borrowed_subject_given` (NK1131), so a new copy-out rule must set `lends` in `check_core_args_other` as well (078838c2, 2026-12-18).
