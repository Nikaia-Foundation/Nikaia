1. **Most cost:** the lifetime defect my own emitter code ran into in lowered std (`'r` and `'a` unrelated). I had to reproduce it, fix it, and set the catch change aside for a separate cycle, so it took two cold cycles. Before that, finding out that the issue's probe passes unless `load` returns text of both kinds.
2. **Looked up:** where `catch` is emitted (`emit_core_try_catch` in emit_core_flow.nika), how `either_result` and `owned_either_arms` (#1993/#2417) make text owned, and how emit_function picks lifetimes. One facts line would have pointed at each.
3. **Checks run:**
   - the probe matrix on the old binary
   - two cycles (old binary's `lower-std`, build, new binary's `lower-std`) plus a fixpoint build
   - both new tests `--both-settings`, and each on the old binary
   - `tests/compiler --filter catch` (43 passed)
   - a probe of a function returning the caught text
   - `cargo fmt --all` and pre-push

   Wasted: the first build, which failed on the lifetime defect, and the `m` test case, which a checker refusal blocks on both binaries.
4. **Biggest saving:** in builder.md, *Lowering*: "new std code that keeps views (a `Vec[ref T]` parameter beside a `ref` result) can hit a lowering-lifetime defect; build the smallest form of the new function first."
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, the async-group emitter, is false. A plain `load("a") catch { "x" }` fails too; the fault is the general catch emitter's `Ok` arm.
   - `broke I5`: the probe passes as written. It only fails when `load` returns text of both kinds (name or name + "!").
   - `knowledge: Lowering | a catch lowers to match Ok(value) => value / Err => fallback in emit_core_try_catch, and its arms get no either-to-owned conversion.`
6. Fact lines:
   - `Fact: Lowering | emit_function lowers a fn that returns a ref parameter and also stores a view into a mut Vec[ref T] parameter as unrelated 'r and 'a; fixed in 39c524af with 'r: 'a.`
   - `Fact: Core | scripts/probe.nika refuses a path in the scratchpad; run target/fast/nikaia run main.nika in the scratch directory instead.`
7. `Fact: none`
