Result: done
Files: Cargo.lock Cargo.toml crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/grammar.rs crates/unsafe/task-block/Cargo.lock crates/unsafe/task-block/Cargo.toml
Commit: Pin winnow-grammar to a310181: grammar.rs helpers and the emitted same_line rule and _state re-take generic over the stream context (Ctx)
Body: Applied run 1's docs/briefs/yaml/issue-2703.patch on top of the recursion-limit fix (#2714): both manifests at rev a310181; both locks' three winnow-grammar crates moved to a310181ac by editing their source lines only (cargo update also moved windows-sys in the root lock, so that was dropped; `cargo metadata --locked` accepts it); nikaia-std grammar.rs covered/position/matched/covered_bytes/covered_raw generic over `C: winnow_grammar::Ctx`, reading the origin through `Ctx::cx`; emit_grammar.nika writes the `same_line` extern rule generic over C in a grammar with a @stream entry. New in this run: the action prelude that takes `_state` again after reading a bound text(p)/span(p) (the fix for #2254, landed after run 1) now takes it as `::winnow_grammar::Ctx::cx_mut(&mut input.state)`, the backend's own form (codegen/fixed.rs:583), since on a310181 `input.state` is the generic `C` in a @stream grammar; without it grammar_stream_emit_reads_a_bound_text fails rustc ("no method named `emit` found for `&mut __WgC`"). Ctx is implemented for ParseContext, so non-stream grammars are unchanged. Callgrind (run 1, 2026-11-22, HEAD 461aad79, bench settings opt 3 + lto + one codegen unit, same output md5 both sides): deep.yaml stream 187,723,201 before / 187,840,427 after (+0.06 %); 20 000 short @stream parses 3,101,427,071 / 397,596,558 (-87.2 %); parse_unrefined on bounds_walk.nika (`nikaia fmt --check`) 2,673,994,527 / 2,656,013,343 (-0.67 %).
Fixes: #2703
Tests: packages/yaml 38/38 (0/36 before #2714 on this pin); tests/compiler --both-settings --filter stream 27/27, --filter grammar 93/93 (three disagreed once in a full filter run and passed alone, shared-cache contention suspected); grammar_stream_emit_reads_a_bound_text failed on the pin without the cx_mut re-take (the rustc error above) and passes with it; task-block `cargo check --features collect` green; clippy --all-targets green; nikaia-std --lib grammar:: 0 tests; lower-std fixpoint unchanged; pre-push green
Gate: green
Deviation: the callgrind figures are run 1's (2026-11-22, same patch, HEAD 461aad79), not re-measured: since then only #2714's recursion_limit attribute (no runtime effect) and the `_state` re-take (an inline identity `cx_mut`) changed the measured code
Deviation: To build 4 (`_str` / `_str_each` entry for an in-memory @stream parse) not built: both walks (emit_core_leaves.nika in-file, emit_grammar.nika emit_stream_walk) copy the input to a Vec<u8> and render errors against bytes, more than a one-line choice; the supervisor filed it as its own issue
Found: none
Needs: none
Changelog: Grammar engine pinned to winnow-grammar a310181: a stream lends its context to each step and short streams allocate less; 20 000 short `@stream` parses take 87 % fewer instructions, deep.yaml as before (+0.06 %), the compiler's parser 0.67 % fewer.
Issue: broke I7: the issue names the extern rule and the stream API users as the likely breaks, unmarked; the real breaks were nikaia-std grammar.rs's covered/position/matched helpers, the emitted same_line rule and the emitted `_state` re-take; broke I5: "the parse benchmark" names no command or file
Owner: none
Comment: none
Friction: none
Disk freed: nothing deleted (above 3 GB free); target/nikaia-project-tests 2.8G, / 3.5G free; entries over 100 MB touched this run: yaml-facade/debug 1015 MB, rust-library-user/bff714c0… 895 MB, rust-library-user/d4450aa2… 895 MB
Reviewed: c4e1f6ae46d4385f9b1be2a60c25c21409c43953c05cbd11320b3a7ea9083e07
Pushed: local 4e20e599fa7ab9fcec84e8ddad5fb88f71b265b9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-11-23: auto-accepted (Result/Deviation as written)
