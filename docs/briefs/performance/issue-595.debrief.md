1. **Most turns:** finding how the checker's facts get to the emitter. Method facts are keyed by the receiver (`on_node = node_key(receiver)`), not by the call. I keyed by the call, so `len` came out as `.count()` on a `List`, which rustc refused. That cost one extra build cycle. Before that, the test draft took three rounds on the old binary: NK2605, NK2110 and NK2606.
2. **Looked up:**
   - which check decides "touches nothing / pure" (`check_not_pure_because`, `stored_frames`);
   - that `not_pure_in` refuses every closure;
   - that `list::ListExt::map` is eager and has a twin for the block `List`;
   - the `pausing_lambdas` pattern for passing a fact from checker to emitter;
   - the crash-catching shape with two `async` calls.
3. **Checks:**
   - Useful: the build cycle twice, `nikaia lower` to read the emitted Rust, the new test on the new and old binaries, filtered `tests/compiler` runs, `nikaia-std --lib`, clippy, fmt, pre-push.
   - Wasted: `nikaia-std --lib compiler::`, whose filter matched no tests, and the first build, lost to an NK2105 that a check of the one file on the old binary would have shown in seconds.
4. **Change that would have saved the most:** a builder.md line saying "in the emitter, a method call's facts are keyed by `node_key(receiver)` (`on_node`); the checker's `id_of(expr)` in `check_core_method` is the call's key".
5. **What the issue lacked:**
   - `broke I8` | no *Done when*, so D3, D4 and D5 have no observable check.
   - `rules-gap` | no note that fusing `map.map` into a kept list needs a collect that keeps the list's kind, a design choice still open.
   - `knowledge: Lowering | rustc refuses an immediately-called closure whose body calls a method with E0282, so inlining g(f(v)) into one closure is not an option.`
   - `broke I5` | no probe of the emitted Rust (`.map(f).map(g)` written on the eager `ListExt`).
6. **Traps for the next builder:**
   - Fact: Lowering | in `emit_core_method_call_body`, `on_node` is the key of the receiver, not of the call; a fact keyed by the call is looked up with `node_key(node)` in the `MethodCall` arm of `emit_core_calls.nika`.
   - Fact: Core | a `.nika` test whose lambda in `map` prints draws NK2606, and an `async` call awaited right away draws NK2110; use `println(..) catch {}` in a helper and two `async` calls side by side.
   - Fact: Core | `commit.nika --dry-run` writes `Reviewed:` after the `Attribution:` lines, so it goes into the commit message.
