1. **Most turns:** writing the probe matrix. Three shapes failed for reasons unrelated to the defect:
   - `fn(w: String) -> String throws { … }` drew a parse error; a typed `let f: fn(String) -> String throws = fn(w) { … }` was needed.
   - Passing a view to a keeping `String` parameter drew NK1102.
   - Calling a fn-typed local, or a lambda with `return`, inside a group is refused ("can't translate `async { … }` yet where it holds a `return` or a pause").

   The `nikaia fmt` whole-file rewrite also cost a restore and re-apply round.
2. **Looked up:** the six `emit_async_settle` sites and their `if paused` guards, `walk.async_gates` as the existing "main line" marker, and that `emit_core_closure` is reached only from `emit_expr.nika`. The issue named one site, giving a line number that was off by about 130.
3. **Checks run:** the probe matrix on `$NIKAIA_OLD` and on the new binary; one cycle plus a no-op fixpoint build; the new test with `--both-settings`; the two #3267 tests; the group/task/async/lambda filters; pre-push including expectations; clippy on `nikaia-compiler` (not `--all-targets`, only lowered Rust changed). Wasted: the first `nikaia fmt` pass, which I had to undo.
4. **One change:** builder-facts *Core* should say that `nikaia fmt` currently rewrites HEAD's `emit_*.nika` beyond your own lines, and that this drift is not committed by a builder. As written, the rule "fmt every changed `.nika`" contradicts the tree.
5. **What the issue lacked:**
   - `broke I7`: it named one `?` site, but the defect has four guarded sites (`emit_core_calls.nika` ×3, `emit_core_reads.nika` ×1).
   - `wrong I7`: the "needs a new marker on EmitWalk/Flow" suspicion is false. Clearing `walk.async_gates` around `Expr::Closure` is enough.
   - `knowledge: Probes` | a typed lambda is `let f: fn(String) -> String throws = fn(w) { … }`, and `fn(w: String) -> T { … }` does not parse.
6. Fact lines:
   - `Fact: Core` | `nikaia fmt` (HEAD's binary too, 2026-12-15, 56fa81666) re-indents about 140 unchanged lines of `emit_expr.nika` and also rewrites `emit_core_calls.nika`, `emit_core_reads.nika` and `emit_core_args.nika`, so keep your edits in the file's present style and do not commit the drift.
   - `Fact: Lowering and lower-std` | `walk.async_gates` empty means "not on a gated group's main line": task bodies and (since f086d0bd) lambda bodies clear it, so `emit_async_settle` is safe to write at any `?`.
   - `Fact: Probes` | inside an `async { }` group, a `return` (even in a lambda) or a call of a fn-typed local is refused today, so probe lambdas there through a std method (`.map(fn(w) { … }).collect()`).
7. `Fact: none`. My brief named no topic section, and I measured no figures.
