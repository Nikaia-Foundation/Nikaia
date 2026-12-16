Result: done
Gate: green
Tests: new tests/compiler/tests/a_match_of_text_bytes_and_lent_bytes_is_a_view.nika (.stdout `3 2 0 2 3 0 3 2`: the issue's `pick` with `return match`, the arms swapped as the body's last value, and `-> ref Bytes` with `if { s.bytes } else { b }`), --both-settings ok; on the pre-fix binary (4b40c32bd) all three shapes drew NK1104 at `s.bytes` (scratch probes before the change, no stash: shared checkout); --filter bytes 69 ok, match 97 ok, view 410 ok, text 348 ok, return 83 ok, arm 89 ok (--both-settings); test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings clean
Deviation: the commit carries `nikaia fmt`'s re-indent of ten unrelated `} else if` / `return` blocks of check_arm_leaves.nika, which was not in fmt's style at ef34b9b43 (pre-push checks the staged file whole), kept in the one commit as asked rather than a format-only commit of its own
Found: none
Needs: none
Changelog: A `match` or `if` handed back as a view whose arms are a text's own bytes `s.bytes` and a lent `Bytes` (with or without a `null` arm) is accepted and hands back either as the view, as `return s.bytes` alone is (was NK1104)
Issue: wrong I7: `check_core_places_a_named_field` typing `s.bytes` as `Bytes` with a `text_bytes` fact is ADR-320 D11's design and `return s.bytes` alone is accepted; the refusal came from `expect_kept_asked` (check_arm_leaves.nika), which asks disagreeing arms one by one with their own types, so the lent arm `s.bytes` was asked as an owned `Bytes` against the view, and from `lend_choice_beside_null` / `lent_arms_handed_back`, which counted the arm that is already a view (`b`) as one they cannot lend
Friction: none
Body: check_arm_leaves.nika: lend_choice_beside_null skips an arm whose type is a view already (it goes in as it is), lent_arms_handed_back counts such an arm as a view where the result is one, and expect_kept_asked asks an arm those lent (lent_tail_leaves / lent_reads) under a `return` of a view or a `T?` of views as the view of its type. No new Rust: the .rs changes are lower-std output (lowered/check_arm_leaves.rs, lowered.rs digest, nikaia.proofs cache).
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_match_of_text_bytes_and_lent_bytes_is_a_view.nika tests/compiler/tests/a_match_of_text_bytes_and_lent_bytes_is_a_view.stdout
Commit: A match joining s.bytes and a lent Bytes hands back the view
Fixes: #3580
Reviewed: 5253662218516c853cce9b344c628da03397f653563682b1c98a7d4e4a406c22
Pushed: local 2d578b6e43d54fbe82a89560584ad963c55a5b1f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
