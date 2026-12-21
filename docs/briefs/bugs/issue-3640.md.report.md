Result: done
Files: crates/nikaia-compiler/src/check_arith.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_items.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arith.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_items.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/std.contracts docs/specification/30-nikaia-tooling.md tests/compiler/tests/std_types_take_only_their_arithmetic.stderr tests/compiler/tests/an_instant_minus_an_instant_is_a_duration.nika tests/compiler/tests/an_instant_minus_an_instant_is_a_duration.stdout tests/compiler/tests/known/an_instant_minus_an_instant_is_a_duration.nika tests/compiler/tests/known/an_instant_minus_an_instant_is_a_duration.stdout
Commit: An instant minus an instant is a duration: a library operator's result comes from its ledger entry
Body: The checker typed `a op b` on library types as "both sides the same, else unknown", so `time::now() - earlier` was a `time::Instant` and `instant + 2.seconds()` was unknown (no NK1103 on a wrong `let`). Cause traced: check_core_ops.nika check_core_ops_same had no reading of the ledger's `operators`. Now arith_library_result (check_arith.nika) gives the listing type for an operand entry (`+ time::Duration` on Instant is an Instant, `u32 *` on Duration a Duration) or the type an entry names after `->`; std.contracts writes `"- time::Instant -> time::Duration"` (Rust's `Sub<Instant> for Instant`), and the spec row of `operators` (30-nikaia-tooling.md) says so. library_type_without and the NK1191 note read the 4-part entry; std_types_take_only_their_arithmetic.stderr re-recorded for the note's new ", giving a `time::Duration`". Probe before: `let x: bool = b; let y: bool = c` (b = a + 2.seconds(), c = b - a) gave 1 error, `time::Instant` for y; now NK1103 for x (Instant) and y (Duration).
Fixes: #3640
Tests: an_instant_minus_an_instant_is_a_duration (known on dc3005b7, failed with 2 NK1103 on $NIKAIA_OLD, moved by nikaia test --known, prints 2/1/2); std_types_take_only_their_arithmetic --both-settings green after bless; probe matrix of 6 shapes (Instant±Duration, Instant-Instant, Duration*u32, u32*Duration, Duration-Duration) right; lower-std fixpoint clean; clippy nikaia-compiler clean; pre-push green (expectations 947)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An instant minus an instant is a `time::Duration`, and an instant moved by a span stays an instant: the checker now types a library operator's result from its ledger entry (`operators` may name a result after `->`).
Issue: complete
Friction: check_core_ops.nika, check_arith.nika and check_items.nika at HEAD are not in nikaia fmt's style (fmt rewrites about 200 lines of continuation indents), so only my hunks were kept unformatted-around
Disk freed: none (target/nikaia-project-tests 754M, 43G free on /, no new cache entry over 100 MB)
Reviewed: 14aecf6a9940b0e169ae665c8ddbeb345b24b794218723f6a9b07d4b5cbb68c5
Pushed: local 52d34a28eaf369b896f2485e67afe8e691fd7f92
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
