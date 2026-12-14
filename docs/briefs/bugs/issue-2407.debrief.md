1. **Most time:** the two long background runs, the yaml `bounds`/`facade` tests (about 2 min) and strace over all 27 stream tests. Second was tracing which old test line created the file: I had to read the source from before 2026-11-20 07:38, because today's tests already use `fs::scratch()`.
2. **Looked up:** where the upward manifest search lives (`Layout::resolve` in `crates/orchestrator/src/cache.rs`, its only site). Also that `env::current_exe`/`current_main` exist (ADR-program-path-1), and which tests still read `/proc/$PPID` (7 in `tests/compiler`, 2 in `packages/yaml/tests`).
3. **Checks:** the new test passed on the new binary and failed on `$NIKAIA_OLD`. The 7 edited tests, the yaml `bounds`/`facade` tests, orchestrator `cache::` unit tests, clippy and pre-push all passed. The strace run was partly wasted: it can only show today's tests are clean, not catch the old line.
4. **Most useful change:** the brief should run `git log -S` on the issue's key line (here the `/proc/$PPID` root guess) and say which *To build* items commits already finished. Item 1 was mostly built by 342a1fd17.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause was false. The root guess (repo = `/`) wrote nothing into `/`. The creator was `f"{tmp}/nikaia.toml"` with an empty `mktemp -d` result.
   - `broke I3`: item 1 was already mostly built before the run, and the issue did not say so.
   - `broke I5`: there was no probe snippet for the manifest lookup.
   - `knowledge: Core | Layout::resolve in crates/orchestrator/src/cache.rs is the single upward nikaia.toml search behind run, build and Manifest::find; orchestrator cannot call nikaia-std, so a fix there stays Rust.`
6. **Traps the next builder will meet:**
   - `Fact: Tests and the gate | A test program finds the repository as env::current_main()?.parent()?.parent()?.parent()?.parent() (tests/compiler/tests/X.nika or packages/P/tests/X.nika) and the toolchain as env::current_exe(); never /proc/$PPID.`
   - `Fact: Scripts | nikaia run scripts/pre-push.nika and commit.nika print pages of NK1308 raw-sink warnings before their result; read only the last lines (tail).`
   - `Fact: Core | An old test-file line naming a cause is checked against git log -S first: the test may already have been rewritten (here by 342a1fd17), so strace of today's tests cannot show the old line.`
7. **Same work area (no `Facts:` section named):**
   - `Fact: CI and caches | 2026-11-22, commit 2d14ef68: running packages/yaml tests bounds+facade took 1m53s and left target/nikaia-project-tests/yaml-facade/debug at 897 MB.`
