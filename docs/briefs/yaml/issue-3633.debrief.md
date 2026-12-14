1. **Most cost:** deciding how to keep the result without copying the view arm. `EitherText` can't go into a `Keep` (`Viewed` needs `'static`), and I had to read about 10 places across buffers, the emitter and the ADR to see that. The second most was writing the test, which took three runs: a `test` block in a program test never runs, and my first expected `.stdout` was wrong.
2. **Looked up:** ADR-text-representation-v2 D7 and D14 (copies, `EitherText`), the emitter fact `facts.mixed_choices`, the keep's `put_viewed` signature in `crates/unsafe/tether`, and that a parameter's buffer `Local` has `text: false`.
3. **Checks:** three build cycles (one lost to an NK1148 name clash with `check_lambdas.nika`); probes of six shapes; seven test filters; clippy; pre-push. Wasted: the first cycle, and the run with a `test` block that did nothing.
4. **One change:** builder.md should say that `test "…"` blocks in `tests/compiler/tests/*.nika` are not run, and the program's `main` output is what gets checked.
5. **Issue judged:**
   - `knowledge: Lowering and lower-std | a let the keep must hold whose value is a choice of both text kinds is EitherText, which no Keep can hold, so it needs its owned part put on its own.`
   - `rules-gap: the Found gave the shape only as prose (named_kind/main "same as the other probe"), not as a whole runnable snippet; I5 asks for one, but the driver copied the line as it was.`
6. Traps for the next builder:
   - `Fact: Core | A test block in a tests/compiler/tests program never runs (a false expect still passes), so put checks in main's printed output.`
   - `Fact: Lowering and lower-std | Every top-level fn name is shared across the compiler package, so a new helper in buffers.nika can clash with another file's (NK1148 on the first lower-std).`
   - `Fact: Lowering and lower-std | In buffers.nika a parameter's Local has text: false and only ty says it is text.`
7. `Fact: none`
