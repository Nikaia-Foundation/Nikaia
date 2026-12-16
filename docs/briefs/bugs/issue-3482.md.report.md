Result: done
Files: crates/nikaia-compiler/src/ledger_items.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/ledger_items.rs tests/compiler/tests/a_struct_default_is_written_whole_in_the_ledger.nika tests/compiler/tests/a_struct_default_is_written_whole_in_the_ledger.stdout packages/yaml/nikaia.contracts benches/lowering/nikaia.contracts
Commit: A grammar entry's computed option default is written whole in the ledger
Body: The item loop wrote only literal defaults and handed the rest to ledger_evaluate_defaults, but only for `fn` items: an `entry` rule's option with a struct literal or a call as its default (yaml's `Yaml::events(limits: Limits = default_limits())`) stayed `limits: Limits =`. New grammar_computed_defaults queues each entry rule's non-literal option (method = the rule's place) and ledger_computed_default computes it as a function's. The four `fn` signatures the issue shows are already whole on today's develop (build and check of packages/yaml leave them unchanged); the empty default left in the committed ledger was the `@stream entry rule events` one, now filled in packages/yaml and benches/lowering (a copy of it).
Fixes: #3482
Pushed: local 374121a394203e7456629ee8d7935c136f962233
Tests: new a_struct_default_is_written_whole_in_the_ledger (--both-settings) green, failed before on the unfixed binary (Digits::given/called signatures `limits: Limits =`); a_stream_entry_with_values_of_another_package, grammar_stream_takes_values, grammar_emit_takes_values, grammar_an_entry_takes_values green; packages/yaml and benches/lowering built twice, ledger stable; pre-push green (expectations 894 tests); lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A grammar's `entry` rule whose option defaults to a struct literal or a call now publishes that default in the package's ledger, as a function does, instead of an empty `limits: Limits =`.
Issue: wrong I7: the signature writer was not the cause, and the issue's four `fn` signatures stay whole on today's develop; the empty default came from grammar entry rules, whose non-literal option defaults were never queued for evaluation (ledger_items.nika declare_items)
Friction: none
Disk freed: probe target removed; target/nikaia-project-tests 2.0G, / 4.3G free, no new entry over 100 MB
Reviewed: f139ea11b5c1bf66a08a69e5deb2c4beab7e671dc78293c3c7ec41c11ffd3919
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
