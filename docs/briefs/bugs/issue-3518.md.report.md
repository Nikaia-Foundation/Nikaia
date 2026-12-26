Result: done
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/check_expect.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_overflow.nika crates/nikaia-compiler/src/check_references.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_expect.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_overflow.rs crates/nikaia-compiler/src/lowered/check_references.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_list_widened_only_inside_is_refused.nika tests/compiler/tests/a_list_widened_only_inside_is_refused.stderr tests/compiler/tests/a_list_written_out_for_nullables_wraps_each_item.nika tests/compiler/tests/a_list_written_out_for_nullables_wraps_each_item.stdout
Commit: Refuse a place widened only inside a type argument (Vec[C] for Vec[C?])
Body: `Ty::fits` lets `Vec[C]` fit `Vec[C?]`, but Part I 2.3 widens only a whole value; a place has no `Some` to write, so rustc refused it (NK1343). `check_widened_slot` now marks such a value (`check_overflow_widened_inside`: plain or open-number parts under a `T?` inside Vec/Array/tuple/named args; literals and collects are wrapped item by item as before), and the position's fit (`expect_type`, the argument fit, the lent path of `the_compiler_writes_the_reference`) refuses it with its own code (NK1102 argument, NK1103 let, NK1104 return, NK1105 assign, NK1106 field).
Fixes: #3518
Tests: new a_list_widened_only_inside_is_refused (NK1343 ICE on unfixed db9242a44, NK1102 now) and a_list_written_out_for_nullables_wraps_each_item, both green --both-settings; filters nullable/widen/option/_list/some 524 green; pre-push and --only expectations green; probes: free/method call NK1102, let NK1103, return NK1104, assign NK1105, field NK1106, typed lets and literals print
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A list of plain values handed where a list of `T?` is wanted (`Vec[C]` for `Vec[C?]`, a nested one, an argument, `let`, return, field) is refused with the position's mismatch code instead of an internal compiler error (NK1343); a list written out there still wraps each item.
Issue: wrong I7: the `??` let lowering is right (the probe with `let fs: Vec[Vec[C?]] = ...` prints 1); the checker accepted `Vec[Vec[C]]` for `ref Vec[Vec[C?]]` at `pick(fs, 0)` via the covariant `Ty::fits`
Friction: `nikaia fmt` of check_arguments/check_overflow/check_expect rewrites the whole file on HEAD (not fmt-stable with HEAD's fmt), so the edits were hand-formatted
Reviewed: 056f952d360e5ce3efccf67056c6450bdeff003fb54f14397e328485516b6b4a
Pushed: local 54f7f1433b491a4a3a29399f05dda9a74b5db222
Disk freed: none (cache dir absent, / 51G free of 252G; no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
