1. **Most turns:** a missing refusal: inside a `comptime?` function, `four(n)` was accepted. Checking a call's `comptime` argument left a local of the parameter's name in the caller's scope. That local hid the caller's `n`, and my `comptime?` read check then missed it. I found the cause only when a probe renamed `four`'s parameter; I had spent turns on wider probes first. The old #906 defect also hid a plain `n` (`x.nika` printed 16). Second most: one 10-minute background run of the whole `it` binary, killed by the time limit.
2. **Looked up:** I read the emitter route (`emit_program_value_copies`, `comptime_skipped`) and `check_core_value_copies` myself. I also found that `self` is a `Receiver`, not an `FnArg`, so `comptime? self` does not fit the same path. The brief could have named the #906 commit (d6d4a2686) and those functions.
3. **Checks:** run: the lower-std/build/lower-std cycle and a fixpoint check, fmt on scratch copies, the tests filtered on `comptime` with both settings (37 passed), the new tests against `$NIKAIA_OLD`, clippy, parser `it` tests, pre-push. Wasted: the whole `it` run (killed), `pre-push` on nothing staged (expectations skipped), and an `add -N` I then had to undo.
4. **Change:** in builder.md, for a parser grammar change, say to run only `it -- parser:: parse_error::`, never the whole binary.
5. **What the issue lacked:**
   - `rules-gap`: the issue names `self` and the ledger, but #906's base has neither for `comptime`. It should say which of its *To build* items the base cannot carry yet.
   - `knowledge: Lowering | #906's comptime copies are same-file only (check_core_call.nika gates on !key.contains("::")).`
   - `knowledge: Core | a comptime parameter is no build-time value in its own body (comptime m = n * 2 gives NK1127), so a copy's body cannot use its value at check time.`
6. **Traps:**
   - `Fact: Core | nikaia test --bless writes no .stderr for a new refused test until an empty NAME.stderr exists.`
   - `Fact: Core | nikaia run FILE refuses a file under tests/compiler/tests (not the project entry): use nikaia check FILE or nikaia test --filter.`
   - `Fact: Core | pre-push.nika checks only what is staged, so before commit.nika its expectations step is skipped; never git add -N in the shared index to feed it.`
7. **Same area:**
   - `Fact: none`
   - Without a `Fact:` line: the next builder on comptime copies should start from `check_core_value_copies` (check_core_comptime.nika) and `emit_program_value_copies` / `emit_bound_slots_of` (emit_program.nika, emit_misc.nika); commit 9f1941d2, 2026-12-19.

The report has more than the brief's 15 lines (about 19 fields); the supervisor may want it cut.
