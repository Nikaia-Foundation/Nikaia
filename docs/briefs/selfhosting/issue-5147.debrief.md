1. **Most turns:** the `for` step that fails inside a caught block and skipped its `catch`. My first guard change also made the `io::lines()` form NK1343, so the fix grew to `caught_steps`, `breaks_to` and more test rounds. My context was compacted before the commit, so this ranking comes from my summary, not a turn count.
2. **Lookups the brief could have handed over:** which files decide "may this fail" (`check_fallible`, `check_may_fail`, `check_takes`, `ledger_items`) and which emit the exit (`emit_stmt`, `emit_misc`, `emit_core_leaves`, `emit_grammar`).
3. **Checks:** filtered `nikaia test --both-settings` (10 filters), new tests on the unfixed compiler, fmt, clippy, warnings and pre-push; all green at the end.
   - **Partly wasted:** the filters overlap (`catch`/`loop_catch`, `stream`/`a_failing_step_`), and I ran the commit dry run again after fixing the `Attribution:` layout.
   - **Slip:** my last disk command did not export `NIKAIA_CACHE_LIMIT=2G`; the cache stands at 4.3G.
4. **One change:** have the brief ask for a matrix of `for` forms before the first build: `@stream` walk and `io::lines()`, each with a loop `catch`, an enclosing `catch`, in a lambda, and with a part moved out.
5. **Issue lacked:**
   - `broke I7`: the cause was not run in its sibling forms; the enclosing-`catch` form failed too. My report says `Issue: ok`, which this corrects.
   - `knowledge: Lowering | A @stream call only makes the walk; its steps fail, so fallibility belongs to the for, not to the call.`
6. **Traps:**
   - `Fact: Core | nikaia fmt on a compiler source can reindent many lines you did not touch; format a scratch copy and keep only your own hunks.`
   - `Fact: Core | In a commit report, Attribution: stands alone on its line, with the trailer lines below it.`
   - `Fact: Lowering | A failing for step leaves to the enclosing catch through facts.caught_steps and flow.breaks_to; a change to the fallibility guard must also be tested with for over io::lines().`
7. **Next builder, same area:**
   - `Fact: Streams and catch | Start in check_fallible.nika, check_may_fail.nika and emit_stmt.nika; the forms are covered by the a_failing_step_* tests.`
   - `Fact: Streams and catch | Check with nikaia test --both-settings --project tests/compiler --filter stream (75 passed), then --filter catch (86 passed), 2026-12-25, a2127936.`
