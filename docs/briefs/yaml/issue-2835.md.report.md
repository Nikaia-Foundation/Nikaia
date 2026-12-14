Result: done
Files: crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/grammar_stream_emit_item_views.nika tests/compiler/tests/grammar_stream_emit_item_views.stdout
Commit: The item rule of an emitting @stream entry names its result at the grammar's 'a, so an item type that can view the input compiles
Body: probe (struct Item { word: String } made view-holding by `fn view(w: String) -> Item`, `@stream entry rule items -> Item = group*`, `rule group = until(";") ";" -> { emit Item { word: "one" } }`) gave NK1343 "Rustc output: missing lifetime specifier" twice at the entry on HEAD 7e55fa065 ($NIKAIA_OLD), lowered `rule __wg_items_item -> ::std::option::Option<Item<'_>>`; should print `ab;c;`/`one`/`one` (ADR-grammar-typed-read-v1 D7: an item views its input and may be emitted). Cause traced as the issue says: emit_grammar.nika `emit_stream_rule` wrote `folded` (the fold closure's `'_` type) on the item rule; it now writes `Option<{item}>` with the grammar's `'a`. The closure keeps `'_`.
Fixes: #2835
Tests: new grammar_stream_emit_item_views fails on $NIKAIA_OLD (NK1343 missing lifetime specifier), passes --both-settings on the new build; --filter grammar_stream (12) and grammar_emit (7) green; lower-std fixpoint stable (lowered.rs digest unchanged on second run); pre-push lowered-digest red only from another agent's uncommitted buffers.rs in the digest (commit.nika rewrites the digest of the committed set)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An emitting `@stream` entry whose item type can view the input no longer fails rustc with "missing lifetime specifier" on its item rule.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 3.6G, / 7.3G free; no new cache entry over 100 MB checked by hand)
Reviewed: 0e8937f8718af63b4bd5f424ba85b78340e8a1a9bc0c40cc40ad169790ce0517
Pushed: local d1dc120521f67165c877e302bb514ca9db316a26
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
