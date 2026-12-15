Result: partial
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/bounds_matched.nika crates/nikaia-std/src/compiler/ty.nika crates/nikaia-std/std.contracts crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/bounds_matched.rs benches/brc/scan.nika tests/compiler/tests/a_counter_over_find_all_is_bounded_by_the_bytes.nika tests/compiler/tests/a_counter_over_find_all_is_bounded_by_the_bytes.stdout tests/compiler/tests/a_counter_over_find_all_is_bounded_by_the_bytes.bounds
Commit: bounds: a counter over Bytes::find_all is bounded by the turns, which stay below the bytes' length
Body: `ensures_each` gains `turn` (the number of elements before one); `find_all` states `turn <= item`; `bounding_for` ties a sequence's elements to its turn `t` when that ledger names `turn`, so `n += k` per turn gets `n - n@ <= k*t < k*len` (ADR-361 D13); brc `scan.nika`'s counter is an `i64` and now lowers to `proven::add`.
Part: #432
Pushed: local 21ad1678d16bd2918953c25fb073889bb4c7f6b7
Tests: new test program a_counter_over_find_all_is_bounded_by_the_bytes (FAILED on the old binary, all 3 operations checked; ok now, 2 proved); nikaia test --both-settings filters bound 67 ok, found 18 ok, each 36 ok; clippy clean; lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: ADR-367 D4 (a fold versioned by input length below a limit L: method copies without the field checks, a second hidden entry rule, a length dispatch at the parse call in emit_core_calls.nika:792 / emit_core_leaves.nika:566) not built, left for the next run
Changelog: Bounds - a counter raised once per element of `Bytes::find_all` is proved without its overflow check, since the positions rise and the loop turns fewer times than the bytes are long (#432).
Issue: broke I8: no Done when; broke I9: the To build steps are spread over comments, not in the body
Comment: #432 Built: the find_all turn bound (`ensures_each` `turn`, ADR-361 D13), brc scan's counter is now proven::add. Left: ADR-367 D4, the version of a fold dispatched by input length.
Friction: a test's `.bounds` cannot be written by `nikaia test --bless` (it writes `.stdout` only), and `check --bounds tests/X.nika` in a project reports every src file too; the file was written by hand with the header cut before " - written without"
Disk freed: old binary copy (35 MB) deleted; project-tests cache 856M, / 14G free, no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-18: accepted partial: the find_all turn bound is pushed; ADR-367 D4 (the fold versioned by input length) stays open in #432 for the next run.
Reviewed: 71ce9a54e2d8bfdbef6d8a76e6e04d38d57764fbc09c068105bb1d6ad0676da2
