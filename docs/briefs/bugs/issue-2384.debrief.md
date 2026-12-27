1. **What cost the most.** Finding where a std method's arguments are checked for views. That meant reading check_core_call_on.nika, check_arguments.nika, check_values.nika, check_widen.nika, ty.nika and keeps.nika before I reached `a_view_kept_in_a_tuple_part`, which handled only tuple literals. One extra build-and-`lower-std` cycle came from editing the help text after the build had started.

2. **What I looked up.** I had to find:
   - where method arguments are checked against the type the receiver binds (ADR-282 D19);
   - that the copy of a tuple of views has parts of its own (ADR-293 D24);
   - that `let t: (u32, ref String) = (1, name)` only became legal with #2346 (commit 83c592ef1).

   I also guessed wrong about how to run one test program: I passed its name as a plain argument, but it takes `--filter NAME`.

3. **Checks.**
   - Useful: the probe matrix (a–y) on the old and new binaries, the cycle until `lower-std` stopped changing files, the new test with `--both-settings` on the new binary and on `$NIKAIA_OLD`, 10 neighbouring tuple/view tests, and pre-push.
   - Wasted: two `nikaia test` calls with the name as a plain argument, and the cycle rerun after the mid-cycle edit.

4. **One change to save the most.** builder.md's line on new tests should give the exact command for one program: `nikaia test --project tests/compiler --bless-stderr --filter NAME`. It names `--both-settings --project tests/compiler`, but not `--filter`.

5. **What the issue lacked.**
   - `knowledge: Ledger and bounds proofs | a std call's kept argument is checked for views in check_arm_leaves.nika (a_view_kept_in_a_tuple_part, a_view_kept_where_the_receiver_says_text), not in check_arguments.nika.`
   - `rules-gap`: the issue did not name the commit (#2346) that made the shape legal, which would have pointed at the new path at once.
   - The suspected cause was right.

6. **Traps.**
   - `Fact: Tests and the gate | nikaia test takes a program's name only through --filter NAME; a plain argument is refused with "unexpected argument".`
   - `Fact: Core | after a .nika edit made mid-cycle, run the build and lower-std again before probing, or the probes test the old text.`

7. **Work area.**
   - `Fact: Ledger and bounds proofs | a tuple of views kept by push/insert is refused in check_arm_leaves.nika a_tuple_of_views_kept (2026-11-22, 2b0fe71f1); an element read out of a ref Vec[(u32, String)] or a ref Vec[(u32, u32)] and pushed still gives NK1343 (reported as Found).`
