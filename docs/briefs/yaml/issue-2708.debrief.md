1. **Most cost:** three build cycles of 7–10 minutes each. One fixed an `EmitOut?` `.clone()` refusal (NK1125). One added the error-sum fix. One undid the `walk.async_pausing` guard: it silently sent the benchmark's `main` (which pauses on `fs::read`) back to the thread path, and that only showed after a callgrind run. Chasing "unused mut" warnings that turned out to be yaml's own, mapped onto the test's lines, cost about 8 turns.
2. **Looked up:** where the `for`, stream-call and `return` lowerings live (`emit_stmt_for`, `emit_core_grammar_entry`, `emit_call_grammar`, `emit_core_return`). The engine's `slice_each` signature in the winnow-grammar checkout. That Part I 3.3 refuses loop labels. The benchmark settings and the stream program from issue-2433's report.
3. **Checks:** the yaml package, the 29 `@stream`/sum programs, the fails-before run, fmt, clippy, pre-push and the fixpoint all paid off. Wasted: the first "after" callgrind, because the program's gen file was stale and then the async guard skipped the push. The hand cargo build to read raw rustc warnings.
4. **One change:** in builder.md, "a package test hides stderr on success, and on failure shows the dependency's rustc warnings mapped onto the test file", plus a probe command that prints a program's generated Rust.
5. **The issue:**
   - `wrong I3`: item 2 and item 5 ask for labelled `break`/`continue`, but Part I 3.3 refuses labels.
   - `broke I5`: "as the generated Rust shows" names no command that shows it.
   - `rules-gap`: item 3 doesn't say that the checker's grammar-call typing sits outside the moved Nikaia parts, so its size was unknown.
   - `knowledge: Measuring | the "stream vs in memory" program and the benchmark settings are only in docs/briefs/yaml/issue-2433 and benches/yaml/bench.nika`.
6. Facts:
   - `Fact: Core | commit.nika refuses any lowered/*.rs without lowered.rs (LOWERED_DIGEST), so a defect fix and a feature that both change lowered files cannot be two commits.`
   - `Fact: Tests and the gate | a package test's rustc warnings from the dependency's lowered code are mapped onto the test file's lines; build target/nikaia/build with the bench/yaml Cargo.toml paths pointed at gen/*.rs to see the real source.`
   - `Fact: Lowering | walk.async_pausing is true for any function that pauses anywhere (fs::read in main); guard a closure on its own written text (".await"), not on the function.`
7. Facts for the next builder here:
   - `Fact: Grammar streams | push lowering: emit_stmt_for_each in emit_stmt.nika, emit_core_grammar_each in emit_core_leaves.nika, __nikaia_each_ in emit_grammar.nika emit_stream_walk; return via EmitFlow::returns_out.`
   - `Fact: Grammar streams | measure: build a project with yaml as a path dependency and [build.x86_64-linux] opt-level 3, lto, codegen-units 1, using RUSTFLAGS='-C overflow-checks=off' nikaia build, then valgrind --tool=callgrind BIN target/yaml-bench/inputs/deep.yaml.`
   - `Fact: Grammar streams | 2026-11-22, commit 642a07ad: on deep.yaml the stream walk counts 176.05M after (188.76M before) against 157.69M in memory; most of what is left is the Event clone per item and the engine's EmitSink.`
