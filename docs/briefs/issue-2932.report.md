Result: done
Gate: green
Tests: new tests/compiler/tests/chains_over_lines_pushed_from_two_sites_are_one_enum.nika (the issue's probe, `take(1)` and `skip(1)` pushed from two sites, then a list made by a literal and a push inside an `if`, the block's second list; .stdin `ab cde f`, .stdout `1 0 2`), --both-settings ok, and a_chain_over_lines_kept_in_a_list_is_a_state still ok; on the unfixed binary (cb4c1796a) the probe drew NK1343 (rustc: mismatched types); --filter lines/chain/sum/fold/pause/paus/seq/walk/fail/push/enum/stream 465 ok, iter/map/list/if 697 ok, test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings clean
Deviation: the lists are found by name in the `let`'s block and the blocks below it (a list bound by `let` to a literal, empty or not, and pushed into by that name); a list handed in as a parameter or held in a field keeps a state per push site
Found: none
Needs: none
Changelog: Chains over `io::lines()` pushed into one list from several push sites are one enum of their states, as the elements of one list literal are; each push site was a state of its own and rustc refused the list (NK1343)
Issue: fits I1-I13; I7 confirmed: emit_stream_variants saw only the elements of one ListLit, and each push wrote its own `__NikaiaChain`
Friction: none
Body: emit_stream_pushed, called where a block's statements are written (emit_stmt_block_written, and emit_function_body for a `throws` body), finds each `let` of a list whose literal and later `push`es (emit_stream_pushes_into, over check_visit_stmt and check_visit_stmt_blocks) hand it two chains over a stream or more, tells each chain its variant as the literal's are, and writes the enum's declaration as an item of the block, which every push below sees. A block's second such list has an enum of its own name (`__NikaiaOneOf1`, ...) beside the first's traits: emit_stream_enum_named, emit_stream_variants_named, the walk's `stream_enums` and the `one_of` of emit_stream_state. Telling is idempotent, for a block written again. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_state.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/emit_function_body.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_state.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/emit_function_body.rs tests/compiler/tests/chains_over_lines_pushed_from_two_sites_are_one_enum.nika tests/compiler/tests/chains_over_lines_pushed_from_two_sites_are_one_enum.stdin tests/compiler/tests/chains_over_lines_pushed_from_two_sites_are_one_enum.stdout
Commit: Chains over io::lines() pushed into one list from several sites are one enum of their states
Fixes: #2932
Reviewed: 502375bab746fba66fe03a551efcfea6b18f31dde7d007c051af3a52e5c94bd5
Pushed: local e79b81ecad06bae4ee2f068360ca7da97e5568e5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
