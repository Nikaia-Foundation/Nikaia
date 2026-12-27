1. **Most time:** waiting. Pre-push took over 10 minutes (the `warnings` check re-lowers `std`), the seven `--both-settings` filters about as long, and each build cycle about 5 minutes. **Most turns:** probing neighbours of the cut (about 45 probe programs), then sorting my own gaps from older defects. Undoing `fmt` churn cost a few more.
2. **Looked up:** how a lent argument gets its `&`, its keep and its `.as_str()` (`check_arguments.nika` facts, read by `emit_core_args.nika`), and that #1498 had already solved the same case for text.
3. **Checks:** probes on old and new binary, the new test, `test --known`, seven filters, `it` units, clippy, `cargo fmt`, pre-push. Wasted: a polling loop that ran into its 10-minute limit, and the broad `lent_` filter (209 programs) for little extra signal. The new test failed twice on my own slips before it passed. `a_received_text_is_printed_as_its_bytes` is red, also on the unfixed binary.
4. **One change:** `builder.md` should say to run `nikaia fmt --check` or a scratch-copy `fmt` on the HEAD file first, and to run pre-push in the background with a long timeout.
5. **Issue lacked:**
   - `rules-gap`: no pointer to the solved text twin (#1498, `lent_text_views`), which was the pattern to extend.
   - `knowledge: Lowering | A bare type variable's lent argument is decided in check_arguments.nika (lent_args, lent_runs, lent_text_views) and written in emit_core_args.nika.`
6. **Traps:**
   - `Fact: Core | nikaia fmt rewrites a whole file, and buffers.nika and check_core_method.nika were not in fmt style on 2026-12-26, so format a scratch copy and keep only your hunks.`
   - `Fact: Core | Pre-push with compiler .nika files staged can exceed the 600 s foreground limit, so start it with run_in_background and a long timeout.`
   - `Fact: Lowering | made_in_the_call decides whether a lent argument goes into a keep, and a view put into a keep can draw "does not live long enough ... 'static".`
   - `Fact: Syntax gaps | A call writes no mut on its argument: changed(own), not changed(mut own).`
7. **Same area next:**
   - `Fact: Type variables and views | Key files: check_arguments.nika, check_core_call.nika (check_core_call_a_run_read), check_core_method.nika, emit_core_args.nika; test a_run_of_elements_binds_a_type_variable.`
   - `Fact: Type variables and views | A T the function keeps (return if c { x } else { y }), given a view and an owned value, still draws NK1343 mismatched types, for text and lists (2026-12-26, 799e99e4).`
