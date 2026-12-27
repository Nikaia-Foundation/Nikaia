1. **What cost the most:** waiting on the one build cycle (old binary's `lower-std`, build, new `lower-std`), about 10 minutes. After that, three turns of probing the String accumulator, which turned out to be a separate bug that also fails on the old binary.
2. **What I had to look up:** Part II 12.6 and ADR-372 D2 on what `init` may be. I also had to find `tests/accepted/704_fold_struct_start.nika`, which shows plain-value inits are accepted on purpose (#704 item 7). And I had to find where a fold is checked (`check_defaults_fold` in `check_defaults.nika`) and emitted (`emit_fold` in `emit_fold.nika`). None of this was in the issue.
3. **Checks run:**
   - Useful: the issue's probe and its variants on the old binary, the cycle plus a fixpoint rebuild, the new test, 3 neighbouring fold tests, the #704 program, the `packages/yaml` build, fmt, clippy and pre-push.
   - Wasted: the first `scripts/probe.nika --file` call (it refuses a file outside the checkout), a `syntax.nika -- capture` lookup that found nothing, and one probe that used a `$(…)` grammar syntax that doesn't exist.
4. **One change that would have saved the most:** have the brief say which Found claims to check against accepted tests ("a plain value as init is accepted, #704 item 7") before choosing between refusing and supporting a form.
5. **What the issue lacked:**
   - `wrong I6`: the expected result "the checker should refuse it" contradicts the accepted behaviour of #704 item 7, which takes a plain value as the starting value.
   - `broke I7`: the cause was marked suspected in `check_grammar`. It actually lives in `check_defaults.nika` `check_defaults_fold` and `emit_fold.nika` `emit_fold`.
   - `knowledge: Probes | scripts/probe.nika --file takes only a path relative to the checkout; scratchpad files are run with target/fast/nikaia run directly.`
6. Traps the next builder will meet:
   - `Fact: Core | A grammar fold's init is checked in check_defaults.nika check_defaults_fold and written in emit_fold.nika emit_fold; a plain value init (literal, struct, binding) is wrapped as a closure there (#704 item 7, #2423).`
   - `Fact: Probes | Grammar text capture is s:until("x") (or a rule returning String); there is no $(...) capture syntax.`
7. `Fact: none`
