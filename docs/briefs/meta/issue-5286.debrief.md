1. **Most cost:** the shape matrix (about 55 small programs) and the regressions of my first version: three existing tests (two text/tuple `catch` tests, one struct-literal receiver) broke and cost a further build and test round. In wall time, pre-push took over 10 minutes with 39 files staged. My summary covers the first part of the run, so I can't give exact turn counts.
2. **Looked up:** where a `?` is written (`emit_core_calls.nika`, `emit_core_reads.nika`, `emit_expr.nika`, `emit_core_flow.nika`), and how `scope.channel`, `walk.async_pausing` and `host.overlaps_user_code()` decide the boxed case.
3. **Checks:** probe, matrix, `lower-std` fixpoint, eight test filters in both settings, clippy, `cargo fmt`, pre-push. Wasted: `kept_` and `parameter` ran on a binary I was about to replace, and one clippy run stopped at `needless_else`. The `units::throws:: units::emit` filter ran only one test, so it showed little. After adding the `needless_else` allow to `lib.rs` I ran clippy and pre-push, but did not rebuild the fast binary or rerun the tests.
4. **One change:** builder.md should say that a change to how `catch` or `?` is lowered runs the `catch`, `throw` and `collect` filters right after the first build, before new tests are written.
5. **Issue:** `complete`; it left the cause to be traced, and said so.
   - `knowledge: Lowering | Rust keeps what a `?` opens to the end of the statement, so a `Box<dyn Error>` there makes the future not `Send` when a later call in the same statement pauses.`
6. **Traps:**
   - `Fact: Lowering | A `match`, `if` or `catch` written at the start of a Rust statement needs parentheses when an operator or conversion follows it, and a struct literal in a `match` head needs them too.`
   - `Fact: Lowering | A new clippy lint in a lowered file goes on the allow list in crates/nikaia-compiler/src/lib.rs, so run clippy right after the first build.`
   - `Fact: Core | Run pre-push in the background: with 39 files staged it outlived a 600 s foreground call (2026-12-25, #5286).`
7. **Same area next (new section, Async failures):**
   - `Fact: Async failures | Key places are `emit_call_leaves` and `emit_call_holds_a_box` (emit_core_calls.nika), `emit_expr_break_close` (emit_expr.nika), `emit_core_try_catch` and `emit_catch_value` (emit_core_flow.nika).`
   - `Fact: Async failures | Still open: a handler that reads `error` and then calls code handed in draws NK1343 (2026-12-25, 8a269bb0), because the box lives in the arm across the pause.`
   - `Fact: Async failures | Measure with `nikaia test --both-settings --project tests/compiler --filter catch` (85 passed) and `--filter throw` (86 passed), 2026-12-25, on the build committed as 8a269bb0.`
