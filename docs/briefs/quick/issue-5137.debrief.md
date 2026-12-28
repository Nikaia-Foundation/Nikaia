1. **Most time:** waiting on builds and checks. That was two lowering cycles (about 10 and 6 minutes, plus a first `lower-std` of 4m18s), two `pre-push` runs with clippy (over 10 minutes and up to 9), and about 15 minutes of filtered tests. Most turns went into finding every place that writes an `async` closure and probing shapes.
2. **Looked up:** the two emission paths (`emit_arg_future`, `emit_core_flow`), how `mut` parameters differ below from lambda `mut` parameters (`scope.changed`), and where a change is noted (`a_change_noted`).
3. **Checks:** shape matrix against `sync` twins, filtered tests in both settings, clippy, `pre-push`, fixpoint. Wasted: the first `lower-std`, run on files `nikaia fmt` had reformatted whole; the first clippy run, cut off by `head`; and a round of probes with a missing `use std::`.
4. **One change:** `builder.md` should say to run `nikaia fmt` on a scratch copy of a compiler `.nika` and carry over only your own hunks. In place, it rewrote hundreds of lines of `emit_core_flow.nika` and cost me a lowering.
5. **Issue:** `broke I7`: it named only the f-string hole, while a comparison, an argument, `.clone()` and a list failed by the same cause. Its suspected cause was right.
   - `knowledge: Lowering and lower-std | An async closure is written in two places, emit_arg_future (emit_core_args.nika) for the program's own code parameters and emit_core_flow.nika for std entries such as sort_by_key.`
6. Traps:
   - `Fact: Lowering and lower-std | A function's mut parameter is read bare as s (a &mut) unless it copies, while a lambda's mut parameter and a for mut element are written *s at every mention (scope.changed).`
   - `Fact: Lowering and lower-std | In an async closure that changes a captured &mut, a bare read of the name captures the reference itself and rustc says "lifetime may not live long enough"; let s = &mut *s; at the body's head fixes every shape.`
   - `Fact: Core | nikaia test --bless reports FAILED and writes nothing for a new refused test until an empty NAME.stderr stands beside it.`
   - `Fact: Probes | A probe of a lambda that may pause has a twin with run: fn(i64) sync, whose output is the expected one, except where std chooses the call order (sort_by_key).`
7. `Fact: none` (the brief named no topic section, and I measured no performance figure).
