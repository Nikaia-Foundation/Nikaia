Result: done
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_shared_field_handed_to_a_lent_number_is_copied_out.nika tests/compiler/tests/a_shared_field_handed_to_a_lent_number_is_copied_out.stdout
Commit: check: a Shared field handed to a parameter of its number is copied out of it
Body: Traced: the copy-out of #3334 in `check_arguments` was gated on `check_arguments_a_variable`, so `peek(s.c)` with `c: Shared[i64]` drew NK1102; the new `check_arguments_a_place` also takes a field path (`s.c`, `o.inner.c`), and the emitter's existing `copied_args` path writes `*s.c`. A second cause showed for `peek(self.c)` in a method: `check_core_a_field_of_a_borrowed_subject_given` refused it with NK1131 (giving away a piece of `self`); `check_core_args_other` now counts a shared field of a borrowed `self` that is copied out to the parameter's word as lent. The extra walk is limited to a field of `self`: on every argument it walked a `??` twice and drew a false NK2105 in proofs_answers.nika. Probe: `struct Box { c: Shared[i64], }` `fn peek(c: i64) -> bool { c > 2 }` `fn main() throws { let s = Box { c: Shared(3 as i64) }; println(peek(s.c)) }` printed NK1102 before and prints `true` now (Part I 6.2).
Fixes: #3521
Pushed: local 078838c2d02b17ba68847ca7446c24c4cad9833c
Tests: new a_shared_field_handed_to_a_lent_number_is_copied_out (field, bool field, nested field, self field) failed on $NIKAIA_OLD (NK1102 x4, NK1131 on self.c) and passes --both-settings; --filter shared (37), copied_out (6), open_number (18) green; lower-std at fixpoint with no refusals; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `Shared` field of a number, `bool` or `char` (`s.c`, `self.c`, `o.inner.c`) handed to a parameter of that type is copied out of it, as a name already was (Part I 6.2).
Issue: complete
Friction: `nikaia fmt` on check_arguments.nika and check_core_args.nika rewrites lines outside the change (HEAD's text is not in the current fmt style, e.g. `args.iter().any(fn(arg) { ... })` broken over three lines), so I reapplied the change onto HEAD's text unformatted
Disk freed: none (target/nikaia-project-tests 447M, / 51G free, no new entry over 100 MB)
Reviewed: f4d4e2ba2447248452dd2db28fcc5140bc7b66536257aea7bac933b33393cd75
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
