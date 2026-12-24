1. Nothing cost much. The longest steps were the background check run (`lower-std`, pre-push with 1090 expectation tests, clippy, `it` filters) and one 59 s build. The known-defect test took three tries: `nikaia run` on a file inside `tests/compiler`, then a text cut with brackets (NK1214).
2. I looked up the `async_expr` arms in `parser/mod.rs`, how the `@=` wrapper rules call `ast::spanned`, and which lambdas become `Closure` steps.
3. Checks run: the probe before and after, `nikaia test --known`, `check_walk` with `--bless`, `lower-std`, pre-push, clippy, `it` with parser/async/lambda filters, and the new test with `--both-settings`. `lower-std` changed no file, but the parser feeds it, so it was worth running. Dumping the whole `tests/` listing for "walk" was wasted output.
4. In `builder.md`, say how to run a draft in `tests/known/`: copy it to the scratchpad and `nikaia run` the copy, since `nikaia test` skips that directory and `nikaia run` refuses the file.
5. What the issue lacked:
   - `rules-gap`: it named one shape only. The block of `async(on: s) { … }` had the same gap from a separate arm of `async_expr`, so fixing only the suspected rule would have left it.
   - `rules-gap`: it did not say that `tests/compiler/tests/check_walk.stdout` had recorded the wrong place and needed a re-record.
   - The suspected cause was right.
6. Traps:
   - Fact: Probes | A draft in `tests/compiler/tests/known/` is refused by `nikaia run` there; run a scratchpad copy, and `nikaia test --known` after the fix.
   - Fact: Probes | A text is cut with `line.between(p, q)`, `before` or `after`, never `line[a..<b]` (NK1214).
7. For the next builder on `check --walk` (new topic section):
   - Fact: Check walk | A step's place comes from `check_steps_enter` in `check_steps.nika`: the parser's span for the node, else the statement's span, so a step showing a whole statement points to a grammar rule without `ast::spanned`.
   - Fact: Check walk | Not every lambda is a `Closure` step: in probes on 2026-12-24 (binary of 7e3e6d2376) those of `async(handle) fn`, `.map fn` and `twice fn { 3 }` gave none.
   - Fact: Check walk | The tests are `check_walk.nika` and `the_lambda_after_async_has_its_own_place.nika`; run them with `nikaia test --project tests/compiler --filter NAME`.
