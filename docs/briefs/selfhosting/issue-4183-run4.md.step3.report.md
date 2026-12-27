Result: done
Files: crates/nikaia/contracts/crate.contracts crates/nikaia/src/check/host.rs crates/nikaia/src/check/mod.rs crates/nikaia/src/contracts/keep.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/ledger_columns.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/ledger_columns.rs crates/nikaia/src/nikaia.proofs crates/nikaia/src/testing.rs
Commit: contracts/keep.rs leaves the Rust for ledger_columns.nika (#4183 item 1)
Part: #4183
Changelog: The keep fixpoint, the package's keep context and the buffer plans' adapter are Nikaia (ledger_columns.nika: keep_infer, keep_beside, keep_buffer_plans); the Rust copies of the plan types are gone; outputs unchanged.
Tests: it sharing/tether/order/bytes/contracts/keep/result_source/buffer/view 509 ok, 1 red on HEAD too (text_bytes::s_bytes_through_a_let_is_copied_where_it_is_kept); lib 37 ok; tests/compiler tether 8, buffer 29 ok, keep 271 ok + a_moving_field_taken_out_of_a_parameter_still_keeps_it red on HEAD
Gate: green
Reviewed: 971d0bb0bb046c719ef9cdce02628f36356127239a9e4f1b6b5733da60036d9e
Pushed: local a10a1b684bb0c8c88b2738be10682fba261ff1ec
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
