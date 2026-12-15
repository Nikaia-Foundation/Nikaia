Result: done
Files: crates/nikaia-std/src/compiler/prover_claims.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_claims.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_pub_assert_on_a_raw_sink_predicate_is_its_precondition.nika tests/compiler/tests/a_pub_assert_on_a_raw_sink_predicate_is_its_precondition.stderr tests/compiler/tests/a_pub_assert_on_a_raw_sink_predicate_is_its_precondition.stdout tests/compiler/tests/a_pub_raw_sink_precondition_asks_the_caller.nika tests/compiler/tests/a_pub_raw_sink_precondition_asks_the_caller.stderr
Commit: A pub function's assert on a raw sink's predicate is asked at its callers (ADR-raw-sinks-1 D6)
Body: ParamSink gains `stated`: in a pub free function, a parameter that reaches a raw sink and is proved there only by the function's own leading `assert(guard(p))` is carried to callers as the sink, and the call no longer asks that claim as an NK1300 precondition. An unguarded outside value at a call is NK1308 there, with two notes (the stated precondition; no run-time check, so `raw-sinks = "warn"` refuses it too, added to raw_sink_unchecked_notes). A literal or a guarded caller builds. Private functions are unchanged.
Fixes: #2522
Tests: new a_pub_assert_on_a_raw_sink_predicate_is_its_precondition (builds, prints both cards) and a_pub_raw_sink_precondition_asks_the_caller (NK1308 at the call), --both-settings ok, both drew NK1300 at the assert on the old binary (01d10d299e1b); filters raw_sink/markup/html/precondition/path_/outside (161) and the 34 other NK1300/NK1308 .stderr tests ok; pre-push green incl. expectations (793)
Gate: green
Deviation: none
Changelog: A pub function's assert on a raw-sink predicate is its precondition: an `assert(html::is_plain(p))` leading a pub function whose `p` reaches `html::Raw` is asked at each call as the sink, so an unguarded outside value is NK1308 at the call (refused under `raw-sinks = "warn"` too) and a literal or a guarded caller builds (ADR-raw-sinks-1 D6, #2522).
Issue: met I1-I13
Friction: none
Reviewed: 3ca1217ff6d4ddfe5a530dbf71207f98a2e4ebe36fca2a61005ab168ce6f7fe5
Pushed: local 58022ab60dadc97fea42f99102fc3a85b2f45405
Disk freed: none (cache 534M, / 14G free of 252G, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
