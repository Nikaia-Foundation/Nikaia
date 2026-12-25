Result: done
Files: crates/nikaia/src/ledger_columns.nika crates/nikaia/src/lowered/ledger_columns.rs crates/nikaia/src/lowered.rs crates/nikaia/src/nikaia.proofs crates/nikaia/contracts/crate.contracts crates/nikaia/src/contracts/throws.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/contracts/panics.rs crates/nikaia/src/contracts/sync.rs crates/nikaia/src/emit/host.rs
Commit: contracts/throws.rs leaves the Rust for ledger_columns.nika (#4183 item 1)
Body: `throws_infer` and its contributions (a task's crash, a call's errors, `from(param)`) are Nikaia over `throws.nika`; `check::Checked` and `contracts::raw_sinks_are_warn` are declared in crate.contracts; `panics::task_facts` and sync.rs's unused `reached` go with it.
Part: #4183
Tests: it contracts:: error_types:: function_value_errors:: std_errors:: process_exit:: foreign_declarations:: package_graph:: 140 ok; --lib contracts:: ok; tests/compiler --filter throw 66 ok, crash 13 ok; clippy clean; pre-push: let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it red, as with HEAD 708796da5 binary
Changelog: none
Reviewed: 7008c5a5eee57be8dd71647f8f9c0966520b45a05c0ac2099fe83ccf6f8acf89
Pushed: local 02d8a69a1ba2c546f39dd150c1064488394dacba
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
