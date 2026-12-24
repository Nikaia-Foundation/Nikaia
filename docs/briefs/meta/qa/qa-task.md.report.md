Result: done
Files: crates/nikaia-compiler/src/build_eval.nika crates/nikaia-compiler/src/ledger_items.nika crates/nikaia-compiler/src/source_place.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/build_eval.rs crates/nikaia-compiler/src/lowered/ledger_items.rs crates/nikaia-compiler/src/lowered/source_place.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: meta::here and meta::package add no unproved check to the compiler
Body: The unproved ratchet grew by 4 index and 3 overflow checks in fc94d0b49c; they are guarded with `get` and saturating adds, and the unproved ledger is unchanged. Also 361d919b: std.contracts `time::HostInstant::minus` gets `touches = []`, since a call to `panic` no longer makes a touch set unknown (40a9189034).
Pushed: local c4cbb357f7cb57b623dcdcd52f5dae952ef1ff72
Tests: unproved --check current (all three packages); it contracts:: 58 ok; tests/compiler filters here 68, meta, place 71, option_default 2 at both settings ok; lower-std fixpoint, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: 0; target/nikaia-project-tests 2.9G, 43G free
Reviewed: fa9a36cdb633ef14331f076a48991d135124ec5d162b881480710d158e5d8e41
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
