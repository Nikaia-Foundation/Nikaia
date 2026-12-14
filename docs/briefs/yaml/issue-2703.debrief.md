1. **Most cost:** the build-and-test cycles, about 15 minutes each, which I ran twice. The first full run showed `grammar_stream_emit_reads_a_bound_text` failing. That test was added after run 1, so run 1's patch did not cover it. The root `Cargo.lock` hunk of the patch no longer applied, and `cargo update` pulled in unrelated `windows-sys` changes, which I then had to undo.
2. **Looked up:** the `Ctx` trait in winnow-grammar a310181 (whether `ParseContext` implements it) and how its macros now bind `_state` (`codegen/fixed.rs:583`). I also read commit 8fdcfce68, which added the `_state` line after a bound `text(p)`.
3. **Checks:** the build cycle twice, `packages/yaml` twice, the stream and grammar filters at both settings, the task-block check, clippy, the nikaia-std `grammar::` unit tests and pre-push. Wasted: the nikaia-std `--lib grammar::` run, which has 0 tests. The full grammar filter also gave three transient setting disagreements that I had to rerun.
4. **One change:** a rerun from a saved patch should start with the probe and the stream/grammar tests added since the patch was made (`git log <patch date>.. -- tests/compiler/tests/*stream*`). That shows new breaks before the first cycle.
5. **Issue judgement:**
   - `broke I7`: the issue suspects the extern rule and the stream API users, unmarked; the real breaks were the `grammar.rs` helpers, the emitted `same_line` rule and the emitted `_state` line.
   - `broke I5`: "the parse benchmark" names no command or file.
   - `knowledge: Core | a lock-file bump is done by editing the git source lines; cargo update also moves unrelated crates (windows-sys), and cargo metadata --locked checks the edit.`
6. **Traps:**
   - `Fact: Core | after a winnow-grammar pin bump, any Rust the emitter writes that touches input.state goes through ::winnow_grammar::Ctx::cx_mut, because in a @stream grammar the state is the generic C.`
   - `Fact: Core | nikaia test --filter over many programs at both settings can report "the settings disagree" while another agent prunes the shared cache; rerun the program alone before treating it as real.`
7. **Grammar engine pin:**
   - `Fact: Grammar engine pin | pinned at a310181 (commit 4e20e599, 2026-11-23); helpers in crates/nikaia-std/src/grammar.rs, emitter emit_grammar.nika (emit_same_line_function, the action prelude); consumer check: nikaia test in packages/yaml, 38/38.`
   - `Fact: Grammar engine pin | callgrind run 1, 2026-11-22, HEAD 461aad79: deep.yaml 187.7M→187.8M, 20 000 short @stream parses 3101.4M→397.6M, parse_unrefined on bounds_walk.nika 2674.0M→2656.0M.`
