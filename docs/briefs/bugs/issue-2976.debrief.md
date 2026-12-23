1. **What cost the most:** waiting. There were two `lower-std` + build cycles of several minutes each, the `--filter fmt` run (15 tests, including the `fmt_holds_over_*` tests) and clippy. The first cycle could have been skipped: the hand-written `if` in `emit` was over 100 columns, and running `nikaia fmt` on `fmt.nika` showed it only after the build. A second cycle was then needed after formatting.
2. **What I looked up:** the issue named `fmt.nika` and the place to look (`indent_of`/`print`, the `inner` frame). I only had to read `emit` and `fmt_shape`. One thing I had to find out: whether the `fmt_holds_over_*` tests require the repository's files to already be formatted. They don't; they only check that formatting twice changes nothing.
3. **Checks:**
   - Useful: the probe on the old binary, the new test blessed on `$NIKAIA_OLD` to record the before output, the cycle with a fixpoint md5 check, `--filter fmt`, clippy and pre-push.
   - Wasted: the first test draft's `} else if` case. That head is never broken (a separate defect), so I rewrote the test without it.
4. **One change that would save the most:** builder.md should say to run `nikaia fmt` on a scratch copy of a changed compiler `.nika` before the first cycle, so a format change doesn't cost a second build.
5. **What the issue lacked:**
   - The issue was mostly complete. It had the probe, the expected shape (in the comment) and a suspected cause, which was close: the cause was in `emit`'s frame push, not in `indent_of`.
   - `wrong I7`: the suspected place was `indent_of`/`print`; the real cause is `FmtPrinter.emit`, which pushes `{` at the line's indent + 1.
   - `rules-gap`: the issue did not say that changing the style leaves about 1064 existing lines in 171 files in the old shape. Nothing says whether to reformat them in the same run.
6. Fact: Core | A change to `fmt.nika`'s style does not turn `fmt_holds_over_*` red (they only check that formatting twice changes nothing), but it leaves already-formatted files in the old shape until someone next runs `nikaia fmt` on them.
   Fact: Core | Run `nikaia fmt` on your own edit of a compiler `.nika` before the first `lower-std` cycle, because a line over 100 columns forces a second cycle.
7. Fact: fmt | `fmt_shape` gives every token after a line's leading `}` depth -1, so depth-0 checks (`fmt_closed_head`, `fmt_loosest`, the new `head` flag in `emit`) skip `} else if` lines (2026-12-14, 074fd901).
   Fact: fmt | `nikaia test --filter fmt` in `tests/compiler` runs all 15 `fmt` tests in one go, including the 8 `fmt_holds_over_*` tests (2026-12-14, 074fd901).
