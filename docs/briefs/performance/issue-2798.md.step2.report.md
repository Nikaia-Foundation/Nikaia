Result: done
Files: crates/nikaia-std/src/bigint.nika crates/nikaia-std/src/bigint.rs tests/compiler/tests/perf_bigint_sized.nika tests/compiler/tests/perf_bigint_sized.stdout
Commit: std::bigint sizes its digit buffers up front with Vec(capacity: n)
Body: add, sub, mul, shifted_up/down, div_digit, the long division's quotient and its low part build their buffer with Vec(capacity: BOUND) (max+1, a.len, a.len+b.len, a.len+1, a.len, a.len, m+1, n); to_text's chunks stays [] since it lives in the task block and Vec(capacity:) would move it to the heap. perf_bigint_sized (1, 2, 40, 41 digits: carries, borrows, one-digit quotients) prints the same before and after. Measured on perf_bigint_spigot (300 digits) built with opt-level 3, no LTO, callgrind, io-method blocking: 68,278,874 Ir and 56,384 __rust_realloc calls before; 32,870,591 Ir (-51.9 %) and 13 after, same output.
Fixes: #2798
Reviewed: 6e41f6f43bb58dcc31e63a46a0dd1fd5316deb2d0e387877cb10d202d6537a92
Pushed: local a7f95797a8823262537a864237c4bd80ff0d6dbe
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
