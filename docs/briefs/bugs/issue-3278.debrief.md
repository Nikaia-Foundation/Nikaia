1. **What cost the most:** three `lower-std` + build cycles, about 10 to 15 minutes each, plus one cycle lost to the interruption. My first edit called `state.text_literal(...)` inside `match state.emitting { item => ... }`. The Nikaia checker accepted it, then rustc refused the lowered file with E0502. My second edit wrote `state.emitting.clone()` and drew NK1125; it needed `?.clone()`. A probe of the edited `.nika` through `check` on the old binary would have caught the NK1125 before the build, but not the E0502.
2. **Looked up:** `CheckState::text_literal` in `check_texts.nika` (the helper every place that wants a `String` uses), the `?.clone()` form for `state.emitting` (already used in `check_function.nika`), and Part II's `@stream` body rule (NK1349) next to `grammar_stream_refused`.
3. **Checks:** the probe on the old binary, the fails-before run, the new test with `--both-settings`, 11 neighbouring emit tests, the second-`lower-std` fixpoint, `cargo fmt`, clippy, `pre-push`. None was wasted. The two failed build cycles were the waste.
4. **One change:** a facts line saying that a match binding over a field of `state` must not be held across a mutating `state.` call. Clone the field out first (`let x: T? = state.f?.clone()`), because the checker misses this and only rustc refuses it.
5. **What the issue lacked:**
   - `wrong I5`: the probe's body `Close eof` is a shape the emitter refuses (Part II requires a repetition), so "the probe prints `close`" could not hold. A working body was `Close* eof` with `rule Close = "c"`.
   - `knowledge: Core | text_literal(world, want, value, true) is how a checker site accepts a text literal where a String is wanted.`
   - `rules-gap`: no rule asks the issue to run its probe body through the emitter as well as the checker.
6. Traps:
   - `Fact: Lowering | A `match state.f { x => state.mutating(x) }` passes the checker but fails rustc with E0502: clone the field out first with `let x: T? = state.f?.clone()`.`
   - `Fact: Lowering | `.clone()` on a `T?` field is NK1125; write `field?.clone()`.`
   - `Fact: Core | An emitting `@stream` entry with no repetition passes the checker but stops in the emitter (`folds != 1`, `emit_grammar.nika`); give a test entry `item*`.`
7. `Fact: none`
