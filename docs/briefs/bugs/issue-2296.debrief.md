1. **What cost the most:** four uncached `lower-std` runs, about 4 minutes each, on a `git archive` copy. I needed them because the Found's shape only exists inside std's own files. One more run failed at once: I had archived only `crates`, and `lower-std --sysroot` also reads `packages/json`.
2. **What I looked up:** where `crate_name` lives (`manifest.nika`); where the #2233 run used `crate_word` (`describe.nika` and `signature.nika`); and how the checker resolves a name (`check_core_expr_variable` in `check_core_expr.nika`, which reads local names before functions). The brief could have named that function as the place where a name is resolved.
3. **Checks:**
   - Useful: the two-file scratch package; the uncached `lower-std` copy runs; grepping the lowered `ledger_text.rs`; the new test with `--both-settings`; `pre-push`; the commit dry run.
   - Partly wasted: the 3rd and 4th `lower-std` runs. The `sync` and `pub` variants could have gone into the first batch.
   - Wasted: the `git log` search for a fix by checker commits. Too many merges to read.
4. **One change:** the issue template could say that when a Found comes from another run's uncommitted draft, the driver attaches that draft's diff or the exact function text. Without it, rebuilding the shape is guesswork.
5. **What the issue lacked:**
   - `broke I5`: there is no runnable probe, only one line of a draft that no longer exists.
   - `broke I5`: it names neither the binary nor the commit the line was run on.
   - `wrong I7`: the suspected cause ("per-file std scope lookup taking package functions before parameters") is false. `check_core_expr_variable` asks `state.lookup` before `function_as_a_value`.
   - `rules-gap`: no rule asks a Found from a draft to keep the draft (or the function it was in) somewhere that survives the run.
6. Traps the next builder will meet:
   - Fact: Lowering and lower-std | `lower-std --sysroot COPY/crates` also reads `COPY/packages`, so the `git archive HEAD` copy needs `crates packages` both, or it stops at once with "reading …/packages/json/src".
   - Fact: Probes | A shape that only exists inside std is probed by appending throwaway functions to the `.nika` of a `git archive` copy and running all variants in one uncached `lower-std` (about 4 min, 2026-11-22, 6a790ae8a); one batch, not one run per variant.
7. Fact: none
