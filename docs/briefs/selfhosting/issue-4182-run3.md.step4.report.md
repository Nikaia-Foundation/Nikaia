Result: partial
Files: crates/nikaia/src/check/host.rs crates/nikaia/src/check/mod.rs crates/nikaia/src/comptime_run.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/contracts/send.rs crates/nikaia/src/contracts/sharing.rs crates/nikaia/src/contracts/trust.rs crates/nikaia/src/contracts/ty.rs crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/parsed.rs crates/nikaia/src/parsed.nika crates/nikaia/src/testing.rs crates/nikaia/tests/it/channels.rs crates/nikaia/tests/it/contracts.rs crates/nikaia/tests/it/fixed_size_array.rs crates/nikaia/tests/it/foreign_pointers.rs crates/nikaia/tests/it/function_types.rs crates/nikaia/tests/it/held_across_a_pause.rs crates/nikaia/tests/it/mut_bindings.rs crates/nikaia/tests/it/nullable.rs crates/nikaia/tests/it/pausing_steps.rs crates/nikaia/tests/it/send.rs crates/nikaia/tests/it/sequence_shapes.rs crates/nikaia/tests/it/sequences.rs 
Commit: The Ty, Sync, Variant and Signature extension traits leave the Rust (#4182 item 4)
Body: TyOps, SyncOps, VariantOps and SignatureOps were one-line doors into Nikaia functions; their callers now call contracts_sync_from, contracts_arguments, signature_of, a_named_ty and parse directly, and Ty::from_ast is Parsed::written_ty in parsed.nika. The it tests reach the same functions through nikaia::testing. Net Rust in crates/nikaia/src -88 lines.
Part: #4182
Reviewed: be01e5ef46ae7879ea36051c4cd78082cc18307312d77b1c38d281386de12abe
Pushed: local f847ad1e356bfb4cc12c0130bbc6621ec9d4928a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
