1. **Most time:** finding where the `.await` decision is made. The issue's suspect (`a_call_that_may_pause` in `check_core_call.nika`) only records the pause. The `.await` itself comes from `scope.awaited` in the emitter's `emit_call_awaits_a_parameter`, which only parameters fill. That took about six greps. The rest went quickly.
2. **Looked up:** how `let`-bound lambdas are tracked: `let_lambdas` is keyed by the binding id from `a_new_binding`, and `run_lambdas` by the closure's node key. I also looked up how the facts struct is initialised and how `nikaia test --known` moves a test. A one-line pointer from the issue to `emit_call_awaits_a_parameter` would have saved most of this.
3. **Checks run:**
   - the probe, before and after the fix
   - `nikaia lower` to read the generated Rust
   - the neighbouring shapes (inside another function, in a loop, in an `if`, a `sync` parameter, a call inside another lambda)
   - the full cycle: `lower-std` with the old binary, build, `lower-std` with the new one
   - `--known` on the one test
   - `--filter lambda` with both settings
   - clippy, pre-push

   **Wasted or short:** I took no checksums of the lowered files before the second `lower-std`, so I needed an extra (no-op) build to confirm the fixpoint. `nikaia fmt` on `emit_core_calls.nika` reformatted the whole file and I had to restore it. I ran clippy on `-p nikaia-compiler` only, not `--all-targets`.
4. **One change:** in builder.md's cycle line, print a checksum of `lowered/` between the two `lower-std` runs, so the fixpoint is seen without an extra build.
5. **What the issue lacked:**
   - `wrong I7`: its suspect was the checker's call path, but the `.await` is decided in `emit_core_calls.nika`'s `emit_call_awaits_a_parameter` from `scope.awaited`, which holds only parameters.
   - `knowledge: Lowering and lower-std | A call through code is awaited only if the name is in scope.awaited (parameters whose type does not say sync), so a let-bound async closure needs its own fact.`
6. Two traps the next builder will meet:
   - Fact: Lowering and lower-std | `state.facts.let_lambdas` maps a binding's local id (`state.binding(name)?.id`) to its closure, and `run_lambdas` holds that closure's `node_key`, so together they tell whether a called name is a `let`-bound async closure.
   - Fact: Core | `nikaia fmt` on `emit_core_calls.nika` rewrites the whole file (pre-#2976 shapes), so copy the file before running fmt and restore it if fmt changes more than your hunk.
7. Fact: none
