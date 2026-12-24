1. **Most turns or time:** the two build cycles (`lower-std`, build, `lower-std`), about 8 minutes each. The second one was only needed because I first gave the `.clone()` help unchanged. Probing `b.clone()` on the old binary before the first build would have shown NK1125 and saved that cycle. Finding where the NK1102 text is built also cost about 6 greps: the sentence is put together by `spoken()` in `ty.nika`, so grepping for its words finds nothing.
2. **Looked up:** where views kept by `std` keepers are refused (`a_view_of_what_does_not_copy` in `check_values.nika`, called from `check_arm_leaves.nika` and `check_core_call.nika`). Also that `Bytes([1u8])` does not parse, and that the issue's probes had no `main`.
3. **Checks:** the probe matrix (a–h) was useful, and so was the fails-before run on `$NIKAIA_OLD`. `--bless` was wasted: it does not write a `.stderr` for a new test. The `nullable` and `option` filters were cheap and worth running.
4. **Change that would save the most:** builder.md should say to probe the help a refusal will print, as code, on the old binary before the first build.
5. **What the issue lacked:**
   - `wrong I7: the cause is not Ty::fits in check_references/check_arguments; check_values.nika a_view_of_what_does_not_copy matches only Ty::Named { view } and never looks inside Ty::Nullable.`
   - `wrong I5: the issue expects ".clone() as the help", but .clone() on a T? is NK1125; ?.clone() is the help that works (Part I 6.5).`
   - `broke I5: the probe was a signature, not a whole runnable program.`
6. Traps the next builder will meet:
   - `Fact: Core | "nikaia test --filter NAME --bless" writes no .stderr for a new test program; record it with "nikaia check tests/NAME.nika 2> tests/NAME.stderr" from tests/compiler.`
   - `Fact: Core | NK1102 messages are put together by spoken()/spoken_in() in ty.nika ("of its own", "a view of a"), so grep for the "expects ... here" format string, not the words you see.`
   - `Fact: Probes | Bytes([1u8]) does not parse (NK: a "," is missing); write Bytes([1]).`
7. `Fact: none`
