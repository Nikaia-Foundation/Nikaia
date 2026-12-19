Result: done
Files: crates/nikaia-std/src/compiler/check_core_places.nika crates/nikaia-std/src/compiler/emit_core_reads.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_places.rs crates/nikaia-std/src/compiler/lowered/emit_core_reads.rs tests/compiler/tests/a_counter_compared_with_a_length_that_is_already_an_i64_runs.nika tests/compiler/tests/a_counter_compared_with_a_length_that_is_already_an_i64_runs.stdout tests/compiler/tests/an_index_of_cli_args_by_an_open_number_is_refused.nika tests/compiler/tests/an_index_of_cli_args_by_an_open_number_is_refused.stderr
Commit: An index of cli::args() by an open number is refused, and an i64 len is not cast
Body: check_core_index no longer lets an open-number index (`let at = 0`) hide NK1245 of the read (`args[at]` over `cli::Args` is refused as `args[0]` is); emit_core_against_a_length strips ` as i64` and casts the counter to usize only for a len in the checker's std_lengths (ADR-306 D4), so `at < x.len()` on a user type, `cli::Args` or `fs::Metadata` (len -> i64) no longer reaches rustc as NK1343.
Fixes: #1952
Tests: both new programs pass --both-settings on target/fast; on the unfixed binary (target/bins/ef014ee08df4) both draw NK1343; probes: user len -> i64 loop 3, fs::metadata len compare true, Vec loop 2; cargo fmt, clippy -D warnings clean; lower-std fixpoint unchanged
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: indexing `cli::args()` by a counter is refused with NK1245 at check time instead of failing in rustc, and a counter compared with a `len()` that already returns `i64` (a program's own type, `cli::Args`, `fs::Metadata`) compiles
Issue: wrong I7: the checker types `cli::args()` as `cli::Args` (std.contracts), not a list; the causes were the open-number index resetting NK1245's said-count in check_core_index and emit_core_against_a_length casting to usize for every len
Friction: `nikaia test --bless` does not write a refused program's .stderr; it needs `--bless-stderr` (one rerun)
Disk freed: none; target/nikaia-project-tests 557M, / 20G free (50%), no new cache entry over 100 MB
Reviewed: 44abd6bea31d6ef9c4753c9b737272c0b814ebfd430a2590787ee56300e4dcd4
Pushed: local 7c1fe6a4ca3654af984d0fc41c6f117bef04eeb0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
