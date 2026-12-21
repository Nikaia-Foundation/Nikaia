1. **What cost the most.** Waiting cost the most time. A wait loop of mine used `pgrep -f "cargo clippy"`, which matched its own command line, so it never ended (about 10 minutes lost). Next came one extra build cycle: I changed `helped` to start a new `= help:` at every `\n`. That changed two existing view expectations, which only `pre-push` (expectations) caught. Two more cycles went on the `iter_mut()` refusal and a clippy `manual find`.
2. **What I looked up.** Four things the brief could have handed me:
   - how the std ledger follows the build's settings (`std_ledger` variants keyed in `contracts/mod.rs`, set from `Settings::of`, saved and restored in `build_time_tree`);
   - that NK2202 has two separate paths (the sync walk through `render.nika` `paused`, and the checker through `check_pauses.nika`);
   - that `String` in `contracts/mod.rs` is `Text` (`to_text()`);
   - that a map is mutated in place with `for (_, mut v) in m`.
3. **Checks.**
   - Ran: the issue probe on the old binary, the native probe, three build cycles, clippy twice, the new test on old and new binaries, `sync_`/`fs_`/`wasm_` (254, 19 and 18 tests, green), the unit tests for `contracts::` and `project::`, and `pre-push` twice.
   - Wasted: the first `sync_`/`fs_`/`wasm_` run, which I had to trust again after the help change. Running `pre-push` expectations earlier would have caught the multi-line help regression one cycle sooner.
4. **One change.** builder.md should say that a change to shared rendering (`render.nika` `helped`/`said`) runs `pre-push` expectations before the touched-area tests.
5. **What the issue lacked.**
   - `knowledge: Ledger and bounds proofs | the std ledger a build reads is a variant of std_ledger() keyed by settings statics set in Settings::of; a per-build ledger change adds a key there and a save/restore in build_time_tree.`
   - `knowledge: Core | NK2202 for a library call in a sync fn is rendered by render.nika paused (the sync walk), not check_pauses.nika.`
   - `rules-gap`: the issue listed nine fs entries without saying why `fs::canonical` (also `sync`, one syscall) is left out.
6. **Traps the next builder will meet.**
   - `Fact: Core | pgrep -f PATTERN inside a wait loop matches the loop's own command line; wait on the task's output file instead.`
   - `Fact: Lowering | a Shown help containing "\n" renders as continuation lines that existing expectations rely on; a second "= help:" line needs its own marker (render.nika now splits on "\nhelp: ").`
   - `Fact: Lowering | a BTreeMap has no iter_mut in Nikaia; write for (_, mut v) in m, which lowers to values_mut().`
7. **For the next builder in this area.**
   - `Fact: Ledger and bounds proofs | pauses-on lives in FnContract.pauses_on/pauses_here (ty.nika), read in ledger.nika function_key, applied by ledger_paused_on from contracts/mod.rs std_ledger (BUILD_TARGET), commit 356a16a2, 2026-12-20.`
   - `Fact: Ledger and bounds proofs | target levels for D5 hints are emit_build.nika target_levels (wasm32-unknown -> wasm32-unknown-v2), commit 356a16a2, 2026-12-20.`
