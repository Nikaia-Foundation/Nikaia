1. **Most cost:** the callgrind matrix for D1, D3 and D4. It was roughly 30 variants, all written by hand in one Rust scratch file, because no rule says which shapes count as "the form". After that, one wasted build cycle on NK2105 (`walked` reused after `check_core_method_deadline`). I also started the cycle twice by accident and had to kill the second one.
2. **Looked up:** ADR-342 is archived and its successor is ADR-chain-loop-v2. Also where D1 fusion lives (`fused_maps`, `on_fused`, `emit_list_root`, `copied_walks`) and the profile programs are built with (opt-level 3, overflow-checks on, baseline target-cpu). The brief could have named all three.
3. **Checks:** the lower-std, build and fixpoint cycle, the 3 new tests with `--both-settings`, and the new fusion test run once on the unfixed binary (it failed there, as it should). Also the filters map, float, len, filter, sum and chain, plus clippy, fmt, `nikaia-std --lib` and pre-push. Wasted: `nikaia-std --lib` ran 0 tests, and the duplicate cycle.
4. **One change:** builder.md should say that `--bless` writes no `.stderr` for a program that panics, so a test that pins a panic's line needs its `.stderr` written by hand. Otherwise the panic order goes unchecked.
5. **What the issue lacked:**
   - rules-gap: the issue did not say what to emit when a measured form loses (D5). I settled on "emit nothing, pin today's behaviour with a test" without a rule.
   - broke I3: no file locations for the existing D1 fusion (`check_core_method.nika`, `emit_core_calls.nika` `emit_list_root`).
   - knowledge: Lowering | A list `map` walked by `.iter()` was eager (`xs.map(f).iter().copied()`), while `for` and `len` were already fused.
6. **Facts for the next builder:**
   - Fact: Core | `nikaia test --bless` writes `.stdout` only; a program that panics in a task needs its `.stderr` (`tests/NAME.nika:LINE: a task stopped: ...`) written by hand, and it is compared once it exists.
   - Fact: Lowering | A value passed to `check_core_method_deadline` is kept (NK2105), so compute anything you need from `walked` before that call.
   - Fact: Lowering | The line in a chain's overflow message is the statement's line, not the lambda's; only the operation word (add, multiply) tells which step failed.
7. **Performance figures** (callgrind `--branch-sim=yes`, rustc `-O3` with overflow-checks, N=2^20 i64, 2026-12-08, base 91454eca1, built in 84400056):
   - Fact: Performance | D3 overflow flags lose everywhere: map(x*3+1).sum() today 8.39 M Ir, flags 12.58 M, per run of 256 12.66 M.
   - Fact: Performance | D4: `&` and `&&` compile to identical code (LLVM joins them). Branch-free filters into collect cost 9.44 M (unsafe write) or 10.49 M (safe) against 9.43 M for `&&`.
   - Fact: Performance | D1 fused against two passes: integer map 14.16 M vs 23.07 M; sqrt then integer 19.92 M vs 25.17 M; float then branchy float 14.16 M vs 10.62 M, so float-yielding maps keep their own pass (`CheckFacts.float_maps`).
