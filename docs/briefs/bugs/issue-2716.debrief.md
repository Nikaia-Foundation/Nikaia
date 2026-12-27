1. **What cost the most time:** waiting on the build cycle. The old binary's `lower-std` ran for over 10 minutes. My `pgrep` wait loop also hit the 600 s foreground limit and was moved to the background. After that came the cross-package side. Finding that `__nikaia_walk_`/`__nikaia_each_` are emitted in `emit_grammar.nika` but called from `emit_core_calls.nika` took several reads, and so did choosing a `Result<text, bytes>` parameter as the either for them.
2. **What I looked up that the brief could have given:**
   - The winnow-grammar signatures: `parse_<rule>_str_each(&str)` sets checked=true, `_slice_each` sets checked=false.
   - That `ParseError::render` takes `AsRef<[u8]>`.
   - That `fs::Mapped` implements only `AsRef<[u8]>`.
   - That the checker records argument facts (`bytes_entries`) in `check_core_grammar_call`.
3. **Checks run:**
   - Worth running: the probe on the old binary, the new test's fails-before run on the old binary, bless plus a re-run, four stream `--filter` runs, clippy, `cargo fmt`, pre-push, and the commit dry run.
   - Wasted: the fixpoint rebuild (a no-op, 0.07 s) and the timed-out wait loop.
4. **One change that would have saved the most:** builder.md could say that a cycle whose first `lower-std` runs on the old binary needs `run_in_background` and one wake-up, never a foreground wait loop. A foreground wait is capped at 600 s, and this cycle runs longer.
5. **What the issue lacked:**
   - The issue named both emitters but not the cross-package call site: `broke I3`.
   - The cause was unmarked; I checked it and it was true: `broke I7`.
   - `knowledge: Lowering | A cross-package stream walk spans three files: emit_grammar.nika emits the hidden fns, emit_core_calls.nika calls them, and check_core_pilot.nika records the argument's facts.`
6. **Traps the next builder will meet:**
   - `Fact: Core | A test written through a generator must not escape braces as \{; Nikaia plain strings take { literally.`
   - `Fact: Lowering | Items of a thread stream walk are plain values, so it?.field ?? "" draws NK1217 and a remove-?? warning.`
   - `Fact: Core | ref String on a parameter draws the NK1261 warning, which then shows up in a cross-package test's captured output.`
7. **Topic section:** `Fact: none`
