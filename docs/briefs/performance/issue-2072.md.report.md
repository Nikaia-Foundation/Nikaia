Result: done
Files: packages/json/src/main.nika packages/json/tests/a_test_reaches_private_names.nika packages/json/tests/strings.nika packages/json/tests/strings.stdout packages/json/nikaia.contracts packages/json/nikaia.derived packages/json/nikaia.lock packages/json/nikaia.proofs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/json/lowered.rs crates/nikaia-std/src/compiler/lowered/json/lowered/main.rs
Commit: json reads the input's bytes in place and cuts numbers and strings from it
Body: Cause checked (I7) on HEAD (37bfb72c5, the fix for #2071 in): callgrind of the json-large bench program (x86-64, overflow checks off, NIKAIA_RUNTIME_CONFIG=target/game-bench/io-blocking.toml, stdin target/game-bench/out/json-large.input) showed nikaia_std::list::scalars 109.7 M Ir (the `text.scalars.collect()` of `parse`) and Text::push_slow 110.4 M from json::string (406,652 calls), as the Found said. `Reader` now holds `bs: ref Bytes`, a view of the input's own bytes (lowered `&'a [u8]`, `parse(text: &str)`, no copy), and a byte offset; `string` takes each run between escapes as one cut (`cut`, `Bytes` slice `text_lossy`, every cut at an ASCII byte so nothing is replaced) and `number` its whole text as one cut; `fail` counts columns by scalar first bytes, so error positions are unchanged. Before 1,383,838,632 Ir, after 1,217,254,593 Ir (-12.0 %), output md5 4bfb653c... identical; push_slow from json is 3.4 M, scalars gone. What is left of the cut is the owned `String` of each value (Text::from_str_in 257 M, needed while `Value::Str`/`Number` own their text) and UTF-8 validation (String::from_utf8_lossy 96 M); `.text()` instead of `text_lossy` saved 1.5 % more but adds a failure branch that cannot run, so not taken; a cut by positions (`s.start().forward(bytes: n)`, ADR-374) draws NK1171 `String has no method called start` today. An owned `bs: Bytes` field built from `text.bytes` in a file that writes `keep` draws NK2302 (`parse keeps text`) and lowers to a copy `Bytes::from(text.as_bytes())`; the author wrote an owning field, so read as by design, not filed.
Fixes: #2072
Tests: json package `nikaia test` 9 passed (old and new binary); strings.nika gains four lines (runs of longer scalars around escapes, an object, an error column after non-ASCII, a control character after non-ASCII), output recorded from HEAD's json, where it passes too (the change keeps behaviour; the fails-before check of a cost change is the callgrind figure above); a_test_reaches_private_names builds Reader from `" \n42".bytes`; lower-std fixpoint (lowered.rs md5 stable over two runs); cargo fmt --check, clippy --all-targets -D warnings, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: json: reading walks the input's bytes in place and takes a number or an escape-free string run as one cut instead of collecting the text into scalars (json-large -12 % instructions)
Issue: complete
Friction: callgrind of a game-bench binary run outside its bench directory waits for ever (#1874's io_uring wait) unless NIKAIA_RUNTIME_CONFIG names target/game-bench/io-blocking.toml; two 10-minute timeouts were spent before finding it in game.nika
Disk freed: scratch bench builds deleted; target/nikaia-project-tests 2.1G, / 11G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 7c2ae00023a19eaf801d158088b15ce081cbacccd7b86693d39f9c7bfdac52de
Pushed: local 5f26a483fc33505b2ee2ddf8bd4e12ad0f786016
