Result: done
Files: tests/compiler/tests/bigint_small_values.nika tests/compiler/tests/bigint_small_values.stdout
Commit: tests/compiler: bigint_small_values, BigInt across the one-digit line
Body: 0, 1, -1, the i64 bounds and u64::MAX, and add, sub, mul, div_rem, gcd, compare, to_text and the consuming forms each crossing from one digit to two and back; recorded on the representation before #2824's change and passing on it (rebuilt from branch ccr-06fe0ddf-s3vbn5).
Part: #2824
Reviewed: b9ce369b432d8688efd45277afdf9f34f09915cdf077e223503b36da17f4f959
Pushed: local d7495f42c08b988d594e89ba3d1b50752ed2d53a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
