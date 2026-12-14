1. **Most time:** waiting on the build cycle. The old binary's `lower-std`, the build and the new `lower-std` took about 8 minutes, the fixpoint build about 8 more, then the yaml package tests, pre-push and clippy. I lost two turns to `nikaia fmt`, which reformats about 80 lines of `check_takes.nika` that were already unformatted in HEAD, and one rerun of my edit script. Finding the cause took about 6 turns.
2. **Looked up:** the text of ADR-views-v5 D34 and its "does not decide" list, and where D34 is decided (`check_core_stmt_a_whole_list_owned` and `a_walked_name_handed_whole` in `check_takes.nika`). The brief could have pointed to `a_name_handed_on` directly.
3. **Checks run:** probes on `$NIKAIA_OLD` and the new binary, the cycle with its fixpoint, the yaml package tests, `--known`, three `--filter` groups, pre-push with expectations, and clippy. None was wasted. Clippy was needed because 16 lowered files changed.
4. **Change that would save most:** builder.md could say that when `nikaia fmt` shows a whole-file diff on a compiler `.nika`, you edit HEAD's copy by hand and keep only your own lines, unless the brief orders a format commit.
5. **What the issue lacked:**
   - `wrong I7`: the cause it suspected (the list coming from a call that views `input`, `CheckLastWalk.made`) was false. The real gate was `a_name_handed_on`, which counted only whole names. Its "one-file shape passes" claim was also false: on today's binary the one-file shape fails too.
   - `broke I5`: the probe was described in prose, not given as a runnable snippet with its output.
6. **Traps for the next builder:**
   - Fact: Lowering and lower-std | A change to the D34 take rule (`a_name_handed_on`) also changes how the compiler's own loops lower (16 files this time), so plan on a fixpoint build and on clippy.
   - Fact: Core | `check_takes.nika` at 9012ddcc9 is not in `nikaia fmt`'s style (80 continuation lines), so `fmt` on it gives a whole-file diff; keep only your own hunks.
7. **Work area:**
   - Fact: Views D34 | Whether a `for` takes its elements is decided by `check_core_stmt_a_whole_list_owned` and `check_core_stmt_a_name_handed_whole` (check_core_stmt.nika), which call `a_name_handed_on` / `walked_one_of` in check_takes.nika; text elements go through `a_taking_text_walk` instead.
   - Fact: Views D34 | Still open after 508e716f: the two remaining `.drain()` sites (threads.nika:439, yaml tests/merge.nika:46) hand the element to a by-value parameter that does not keep it, which D34 leaves lending.
