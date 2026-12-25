Result: done
Files: crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_value_taken_in_one_match_arm_is_read_in_another.nika tests/compiler/tests/a_value_taken_in_one_match_arm_is_read_in_another.stdout tests/compiler/tests/a_value_taken_in_a_match_arm_is_not_read_after_it.nika tests/compiler/tests/a_value_taken_in_a_match_arm_is_not_read_after_it.stderr
Commit: A value handed over as one arm of a `match` may be read in another arm of it (ADR-collections-v4 D41)
Body: `let s = match n { 2 => q, else => both(q) }` was NK2105, though no run reaches both arms; the same `if` passed. Cause traced: a `match`'s arms are read at the statement's own position, and the taking is written down after the `match`, on the branch outside it, so `first_read_after` (check_takes.nika) counted a read in another arm as a later one. It now asks the arm the value that was taken was read in (`read_in_another_arm`). A read after the `match` is refused as before. Met while building #3810, whose code writes the shape.
Part: #3810
Changelog: A value handed over as one arm of a `match` (`let s = match n { 2 => list, else => both(list) }`) may be read in another arm; it was refused as used again.
Tests: a_value_taken_in_one_match_arm_is_read_in_another fails on $NIKAIA_OLD (NK2105 twice)
Gate: green
Reviewed: 7b68954101b0c062af10762f36690777e9dcd309ce5d5c5fa3cb2b4db9387644
Pushed: local b6c0e08ee6189e3217c5b978610792a2d16639d9
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
