Result: done
Files: crates/nikaia-std/src/num.rs docs/generated-code.md tests/compiler/tests/a_number_read_past_a_jump_is_the_number.nika tests/compiler/tests/a_number_read_past_a_jump_is_the_number.stdout
Commit: A number read out of its view costs at opt-level 0 nearly what *x costs: num::value is inlined always
Body: The +12 Ir at opt-level 0 was the call chain a plain #[inline] leaves at 0 (num::value, <&T as Value>::value, <i64 as Value>::value), not only the missing type fact #3808 names: the same finding as #3771 and #3773. value and every Value step are now #[inline(always)]; the emitter is unchanged and the #3808 decision to keep the helper at a compared number, a jump read and a tuple's part holds. One-file callgrind kernel, rustc 1.100.1, overflow checks on, 10^6 reads of a &i64: opt-level 0 helper 55.7 M before, 45.7 M after, plain *x 38.7 M; opt-level 3 2.20 M for all three. The new test runs a jump read (`xs.get(x) ?? continue`, lowered to `Some(__nikaia_value) => nikaia_std::num::value(__nikaia_value)`), a cast and a tuple's part out of a loop's views; it passes before the change too, since this is a cost fix with no change in output.
Fixes: #3772
Tests: tests/compiler a_number_read_past_a_jump_is_the_number --both-settings ok (passes before too: cost only); cargo clippy -p nikaia-std --all-targets -D warnings clean; cargo fmt --all clean; kernel figures above
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Faster number reads out of a view at opt-level 0: num::value is inlined (-10 instructions a read)
Issue: broke I7: the Found's traced cause ("emit writes num::value where that is not known") was only part of it; most of the cost was the uninlined call chain at opt-level 0
Friction: none
Disk freed: none (cache 236K, disk 49G free; no new entry over 100 MB)
Reviewed: d492e8111d352ca5a9a3f451be01585e4c799c7a33df913645c61be07f13d955
Pushed: local 6bbda3e957a9ec473f3fe745cdbd401bcf64c281
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
