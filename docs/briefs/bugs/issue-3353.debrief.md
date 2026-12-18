1. **What cost the most time:** the lower-std and build cycles, about 25 minutes in all. One cycle was lost to an NK1105 in my own change. I had run `nikaia fmt` on prover_walk.nika, which rewrote about 500 lines that were not mine. Getting back to HEAD plus only my hunks took a patch round and one hunk applied by hand.
2. **What I had to look up:**
   - the D18.1 decision text, which after compaction I could find only in the transcript;
   - the #2773 carried-site mechanism (`RawCarriedSite`, `RawCarriedCall`, `RawCarriedRelay`);
   - the meaning of #3131's `raw_sink_picked_element`;
   - how a test feeds outside data: a `.stdin` file and `--bless`.
3. **Checks I ran:**
   - the probe matrix on the old and new binaries;
   - the new test on both, and the 180 raw-sink tests;
   - `nikaia check` of the scripts that call `process::run`;
   - pre-push and `cargo fmt`.

   Wasted: the first cycle, which the NK1105 refusal made useless after the build, and the matrix run with a relative binary path in `N=`.
4. **One change:** builder.md should say "never `nikaia fmt` a compiler `.nika` you edit; fmt only the new hunks", or note which files are not yet fmt-clean.
5. **What the issue lacked:**
   - `wrong I7`: the suspected `!function.texts[index]` branch was stale. After #3131, `raw_sink_picked_element` dropped the sink, so the element went unchecked rather than the whole list being checked.
   - `rules-gap`: the issue did not say that D18.1 makes argv[0] count wherever it really reaches the sink. The #3131 test's `paired` hands it to `process::run`, so that test had to change.
   - `knowledge: Lowering | in lower-std, a `-> String` function returning a literal, assigned to an owned `let mut`, draws NK1105, while the inline literal is accepted.`
6. Traps the next builder will meet:
   - Fact: Core | prover_walk.nika at HEAD is not in `nikaia fmt` style, so fmt of the whole file rewrites about 500 foreign lines; keep only your hunks.
   - Fact: Lowering | a `fn f() -> String { return "lit" }` assigned to an owned `let mut` String draws NK1105 in lower-std; inline the literal.
7. Facts for the next builder in this area:
   - Fact: Raw sinks | carried sinks to callers are `ParamSink` in prover_walk.nika (`raw_sink_part`, `raw_sink_through`). Run-time checks in a callee go through `raw_sink_carried_checks` (#2773); the `element` kind is new as of d4cce691 (2026-12-14).
   - Fact: Raw sinks | the test for that kind is tests/compiler/tests/an_element_of_a_list_parameter_is_checked_where_it_reaches_process_run.nika (`.stdin` feeds the words). The 180 tests that name a sink, NK1308 or process_run ran in one `nikaia test --project tests/compiler` with one `--filter` each, all green at d4cce691, 2026-12-14.
