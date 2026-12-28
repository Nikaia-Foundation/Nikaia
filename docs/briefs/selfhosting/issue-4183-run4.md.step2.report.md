Result: done
Files: crates/nikaia/contracts/crate.contracts crates/nikaia/src/check/host.rs crates/nikaia/src/contracts/keep.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/contracts/order.rs crates/nikaia/src/contracts/send.rs crates/nikaia/src/contracts/sharing.rs crates/nikaia/src/contracts/tether.rs crates/nikaia/src/emit/host.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/ledger_columns.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/ledger_columns.rs crates/nikaia/src/nikaia.proofs crates/nikaia/src/project.rs crates/nikaia/src/testing.rs crates/nikaia/src/traits.rs crates/nikaia/src/views.rs crates/nikaia/src/lib.rs
Commit: contracts/order, sharing and tether leave the Rust for ledger_columns.nika (#4183 item 1)
Part: #4183
Changelog: The order, sharing and tether columns' adapters and the ledger's empty value and version are Nikaia (ledger_columns.nika); outputs unchanged.
Tests: it sharing/tether/order/bytes/contracts/keep 345 ok, 1 red on HEAD too (text_bytes::s_bytes_through_a_let_is_copied_where_it_is_kept, NK1104 on 02d8a69a1); lib 37 ok; tests/compiler tether 8, shar 51, order 36 ok, keep 271 ok + a_moving_field_taken_out_of_a_parameter_still_keeps_it red on HEAD
Gate: green
Reviewed: 96c3d769defde0c0332315558155d45e94aa8730bcafdd587cfeb7eccc1283a2
Pushed: local f3166c7e927450d40ce49f50c564fd8deb360d48
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
