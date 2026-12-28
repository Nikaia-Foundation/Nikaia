Result: done
Files: crates/nikaia-compiler/src/ledger_items.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/ledger_items.rs crates/nikaia-compiler/src/nikaia.proofs benches/lowering/nikaia.contracts packages/yaml/nikaia.contracts tests/compiler/nikaia.contracts tests/compiler/nikaia.derived tests/compiler/nikaia.lock tests/compiler/src/stream_beside_caller.nika tests/compiler/tests/a_stream_entry_beside_its_caller_is_walked.nika tests/compiler/tests/a_stream_entry_beside_its_caller_is_walked.stdout tests/compiler/tests/a_stream_entry_walk_is_collected_and_mapped.nika tests/compiler/tests/a_stream_entry_walk_is_collected_and_mapped.stdout tests/compiler/tests/known/a_stream_entry_walk_is_collected_and_mapped.nika tests/compiler/tests/known/a_stream_entry_walk_is_collected_and_mapped.stdout
Commit: A `@stream` entry's walk is collected, mapped and combined as any sequence (#5148)
Body: The declared sequence of a `@stream` entry never said that its elements are `Result`s (`declared_grammar` in `ledger_items.nika`), so the emitter wrote the walk's steps for plain items. It now says so, and its ledger entry names the step's failure (`step_throws`), so another package reads it too.
Fixes: #5148
Pushed: local ec3a1aeeab7f8beee04db4e305f438770e925b23
Tests: known defect failed with NK1343 on the unfixed binary, passes now and moved by `nikaia test --known`; 225 stream/grammar/parse_error/emit programs green at both settings; it units::project, sequences::, contracts:: 82 green; --std --filter ledger 3 green; clippy and fmt green; hand probes green: sum, count, max, any, fold, filter, take, zip, enumerate, held, catch, io::Stream, another package's entry, a package with its own ParseError; packages/yaml 37 of 38, `bounds` red with the same output on the unfixed binary; pre-push.nika green
Gate: green
Deviation: none
Found: `nikaia test --project packages/yaml` is red on b53a4e1f3c, before this change: `bounds` prints "109 operations, 84 proved" where its .stdout says "107 operations, 83 proved", and one more row, "2249  at_column += 1  checked: a counter the loop on line 2235 changes, with no bound tied to its turns or to another counter (ADR-prover-loops-v1 D13, #1634)" (`offset_of` in packages/yaml/src/main.nika); expected: the committed tests/bounds.stdout; cause unknown, not traced
Needs: none
Changelog: The walk of a grammar's `@stream` entry can be collected, mapped, filtered, summed, zipped and held like any other sequence; the `ParseError` of a step fails the call that ends the walk. Before, each was an internal error (NK1343).
Issue: complete
Owner: none
Friction: the it test build was killed for lack of memory beside the driver's own builds and ran again with CARGO_BUILD_JOBS=1; I ran a stray `git reset -q -- /nonexistent`, against the shared checkout's rule: no reflog entry, nothing staged or lost
Disk freed: none
Reviewed: 6572370c679d9ed6566f6ec149ad1149dc5b70bcc4bf4a618fe07ece0375223f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
