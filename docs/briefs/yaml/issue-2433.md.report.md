Result: partial
Files: crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/emit_core_leaves.nika crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/compiler/lowered/emit_core_leaves.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_stream_walk_hands_items_over_in_batches.nika tests/compiler/tests/a_stream_walk_hands_items_over_in_batches.stdout
Commit: A walk of a @stream entry over a String or Bytes hands its items over in batches of 256
Body: Both walks over a String/Bytes (emit_stream_walk in emit_grammar.nika, the walk in emit_core_leaves.nika) now collect items on the parser's thread into a Vec of up to 256 (emit_stream_each with batched), send each full batch through sync_channel(1), then the rest plus the error at the end (emit_stream_batched_start/_end); the iterator is `__wg_rx.into_iter().flatten()`. The Rust user's reader (emit_stream_reader) keeps sync_channel(0) and its signature. Callgrind, bench settings (opt 3, lto, codegen-units 1, overflow checks off), stream program `for e in yaml::Yaml::events(input) { out.push_str(yaml::event_line(e)) ... }` against `yaml::events(yaml::documents(input))`: deep.yaml 239.6M before, 212.2M after, in-memory 157.6M; scalars.yaml 134.9M before, 132.9M after, in-memory 133.8M. Outputs byte-identical to the in-memory program on small, scalars, deep, large. The walk thread's each closure now costs 8.9M inclusive on deep (the channel was about 40M before). lower-std fixpoint holds.
Part: #2433
Pushed: local efed1d2df3b064dd2d48e34a7d68eab3473fbcb0
Tests: `nikaia test --both-settings --project tests/compiler --filter stream` 19 passed (new binary); new test a_stream_walk_hands_items_over_in_batches passes on the unfixed binary too, with the same output: it pins D7's order, break and error-after-items rules under batching, and the batching does not change them; lower-std fixpoint (second run changed no lowered file)
Gate: green
Deviation: none
Found: On deep.yaml the stream program (`for e in yaml::Yaml::events(input) { out.push_str(yaml::event_line(e)); out.push_str("\n") }`, bench settings) still costs 212.2M against 157.6M for `yaml::events(yaml::documents(input))` after the batched handoff, with outputs identical. The channel is no longer the cost: the walk's each closure is 8.9M inclusive. Callgrind of the walk thread shows the engine's `winnow_grammar::EmitSink::push::<Option<yaml::Event>>` at 14.9M inclusive, plus `drop_glue::<yaml::Event>` at 3.1M for the clone `Ok(__wg_one.clone())` that `parse_<rule>_slice_each`'s `each: FnMut(&Item)` forces (it hands each item by reference), and malloc/free/memcpy about 20M more than in-memory. Traced to the winnow-grammar engine's emit path (winnow-grammar-macros codegen/stream.rs, `each(&#item)`). Handing items by value or skipping the sink needs an engine change in the pinned external crate: no decision yet
Needs: none
Changelog: A walk of a `@stream` entry over a `String` or `Bytes` hands its items from the parser's thread in batches of 256 instead of one at a time: deep.yaml's stream program falls from 239.6M to 212.2M instructions, with the same output, the same order and the same errors
Issue: broke I5: the Done when "costs about what the in-memory program costs" assumed the whole gap was the handoff, but the Found's own figures (send 22.9M, recv 11.7M, memcpy 4.9M, EmitSink::push 14.9M = 54.4M) explain only part of the 96M gap, and EmitSink::push is the engine's emit sink, not the channel
Owner: none
Comment: none
Friction: none
Disk freed: scratch project targets removed; target/nikaia-project-tests 5.2G, / 7.2G free; new cache entry over 100 MB: rust-library-user/c6d3f4bf (1050 MB)
Reviewed: 4f2004f55c32e2acfbd6969914b40394be91ace2db7bbda0c14bbe32acbecc7d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-11-20: auto-accepted (Result/Deviation as written)
Supervisor: 2026-11-20: accepted (partial); the Found is #2435 (winnow-grammar emit path, supervisor session), #2433 closed
