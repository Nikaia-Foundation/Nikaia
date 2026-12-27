1. **Most turns:** the edge shapes I found only after the first build: a loop variable over a borrowed list (NK1102), a second view of the local still read after the push (rustc refused the move), and two cuts of one local pushed (only a copy, as `EitherText`). That meant three extra lower-std/build cycles. Before that, the issue's example did not compile, and finding a shape that really gives cost probes.
2. **Looked up:** the late pass in `text_tiers.nika` (`TierLate`, `late_argument`, `late_read`, `params_from`/`params_upto`, `viewers`), the `viewed_arms` plumbing path, how run 7 emits and checks a given cut (`given_cuts`, `cut_gives`, `emit_stmt`), and where `nikaia run` keeps its built binary (`~/.cache/nikaia/run/*/target/nikaia/fast/main`).
3. **Checks:** the cycle five times, the new test and run 7's in both settings, test filters (given, cut, keep, push, view, text, tier), lib unit tests, clippy, fmt, pre-push, dhat and callgrind. Wasted: the first fails-before run straight from the scratchpad (no such file `target/fast/nikaia`, since the test's toolchain lookup needs `nikaia test`); the "tether" filter matched nothing.
4. **Change:** have the probe matrix in builder.md name, for text-tier work, the shapes "loop variable over a borrowed list", "a view of the local still read after", and "two cuts of one local". All three showed up only after a build.
5. **Issue lacked:**
   - `broke I5`: the example was refused (NK1138, NK1102, NK2105), and even fixed it holds no local that could give.
   - `broke I7`: no cause or entry point named (the late pass in `text_tiers.nika`, the `put_viewed` emission).
   - `wrong I8`: "against run 7's figure" compares a different shape (a keep parameter, not a push into the caller's list).
6. **Traps:**
   - Fact: Lowering | A new `ref` field on `ParsedView` or `BufferAsk` adds a lifetime parameter, so the hand-written `ParsedView<'_, …>` in `check/mod.rs` and `contracts/mod.rs` needs one more `'_`.
   - Fact: Core | A program's built binary from `nikaia run` sits at `~/.cache/nikaia/run/<name>-<hash>/target/nikaia/fast/main`, and the next run of a file with the same path overwrites it, so copy it out before measuring.
   - Fact: Lowering | A Nikaia struct value is moved by a field assignment (`walk.x = found.args`), so read `found.args` before you assign it, or you get NK2105.
