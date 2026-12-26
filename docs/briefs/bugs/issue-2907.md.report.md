Result: done
Files: crates/nikaia-std/src/compiler/ledger.nika crates/nikaia-std/src/compiler/ledger_text.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/ledger.rs crates/nikaia-std/src/compiler/lowered/ledger_text.rs crates/nikaia/tests/it/describing.rs crates/nikaia/tests/it/ledger_spelling.rs crates/nikaia/tests/it/result_source.rs tests/compiler/nikaia.contracts tests/compiler/tests/a_pub_keeps_or_source_change_warns.stdout tests/compiler/tests/describe_reads_a_slice_parameter.stdout tests/compiler/tests/describe_reads_a_tuple_parameter.stdout
Commit: The ledger writes a whole result's sources `from a | b` and a kept parameter `keep`
Body: `spell` (ledger.nika) now writes `-> T from a | b` when the whole result is one view and `keep p` / `keep self` for each name in `keeps`. `spelled_signature` reads both back: `from` turns into the internal `ref(a | b) T`, and `keep` is merged into `keeps`, so the old `ref(...)` spelling (std.contracts) still reads. Nested views (`Seq[ref(s) String]`) and the `returns = "left: ref(a)"` path key keep `ref(...)`. The describer's output now reads `keep` too. The committed ledgers are rewritten by the driver's ledger refresh. The 3 Rust `it` assertions and 2 describe .stdout files that held the old spelling were updated. nikaia.proofs (lower-std proof-cache drift) is left out for the driver.
Fixes: #2907
Tests: a_pub_keeps_or_source_change_warns fails on the unfixed binary 676f5db6494c and passes --both-settings; describe_reads_* pass --both-settings (2); it: describing ledger_spelling keeps send result_source text_views typecheck described_entries + 7 more modules pass (361); lower-std reached a fixpoint; clippy and pre-push green
Gate: green
Deviation: none
Found: the `returns` path key is still written `left: ref(a), right: ref(b)` (ledger_spelling.rs each_view_of_a_result_is_written_by_its_path), but Part III row 370 spells it `from a`; emit_function.nika:416/1478, keeps.nika:510 and views.nika:3172 read the `ref(` form, suspected to need moving with it; no decision yet on whether the key keeps the internal spelling
Needs: none
Changelog: The ledger spells a result's sources the way the source does: `-> String from a | b`, and a kept parameter `keep s: String`
Issue: meets I1-I13; the probe and the expected spelling came with Part III rows and ADR-views-v4 D10/D14
Owner: none
Comment: none
Friction: none
Disk freed: none; cache 2.1G, / 7.6G free; new entry over 100 MB: build-time/df8bcfe6 435 MB
Reviewed: c628962db9a871bc4705491c4257c2ab72e0c479b7173a38cdde9fcd02610a7c
Pushed: local 76dc3e99804993f9054b4c6629b34209d99c86fa
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
