Result: done
Files: benches/game/fannkuch-redux/speed.nika
Commit: fannkuch-redux speed.nika: the counts are i8 lanes compared signed, 67.6 instructions a permutation at x86-64-v3 (#4372)
Body: Three commits. 1) the known-defect tests (an i64 into i8/u16/i16 lanes converts; 300 into i8 lanes stops the program; a literal beyond the lane range is NK1116), all three NK1343 on the old compiler. 2) the fix: check_core_splat_narrowed records simd::splat(x) of a typed i64 into i8, u16 or i16 lanes as FactNarrowing::IntoLanes(lane); bounding_conversion proves it within the lane type's range as a cast (WALK_VERSION 9.3 -> 9.4, y: only proves more); emit_core_call_body writes simd::splat(x as i8) where proved, else i8::try_from(x) that stops the program (emit_core_cast_into split out of emit_core_cast); a literal splatted into such lanes is marked and measured (a_number_that_does_not_fit knows i8, u16, i16); `nikaia test --known` moved the tests into tests/. 3) speed.nika: the digit counts are Fixed[i8, 16] beside a signed rank, level = simd::splat(i) proved (emitted `i as i8`), so `rank.lt(level)` and `digits.lt(rank)` compare signed.
Fixes: #4372
Tests: known tests red on $NIKAIA_OLD (NK1343 rustc type mismatch / literal out of range), green after the fix under --both-settings; tests/compiler filters simd 28, lane 14, narrow 29, conver 8, fit 13 passed; it simd:: value_bounds:: 30 passed; pre-push green (expectations 979, area-tests bounds_ prover_, walk-version after the raise); lower-std fixpoint; clippy clean. Callgrind, `fannkuch-redux 10`, opt-level 3, overflow checks off, 2026-12-20, HEAD 5db88c830 against this tree: x86-64-v3 252,630,692 -> 245,351,774 Ir (69.61 -> 67.61 a permutation, the 2.0 named), x86-64 623,930,856 -> 623,920,594 (171.93 both; the bytes path is untouched).
Gate: green
Deviation: the x86-64 bar of the comment (not above 170.2) is not met as a figure: HEAD itself counts 171.93 at x86-64 under the same harness (a project built as game.nika's build_nikaia does, valgrind on `game 10`), and this change leaves that path unchanged (623,930,856 -> 623,920,594 Ir); the v3 figure is 67.61, 67.6 at the bar's one decimal.
Found: none
Needs: none
Changelog: `simd::splat(x)` of an `i64` into `i8`, `u16` or `i16` lanes converts it as a narrowing cast does, without a check where the prover keeps it in the lane type's range (ADR-377 D7); a number written out beyond that range is NK1116. fannkuch-redux `speed.nika` compares its counts signed: 67.6 instructions a permutation at x86-64-v3 (was 69.6).
Issue: complete
Comment: #4302 fannkuch-redux speed.nika now compares its counts signed through the i8 splat of #4372: 67.61 instructions a permutation at x86-64-v3 (69.61 at 5db88c830), callgrind on `fannkuch-redux 10`, 2026-12-20.
Friction: the walk-version pre-push step surfaced only after a full 9-minute pre-push, so one more 10-minute lower-std cycle for a one-line WALK_VERSION raise; the facts do not say that a change to bounds_*.nika needs it.
Disk freed: scratch measure builds removed; target/nikaia-project-tests 1.3G, / 41G free of 252G, no new cache entry over 100 MB
Reviewed: a4588aaf3b36446286e4f6e130335dde0470892b87264e3d633148a99f0056a4
Pushed: local adeaedb3169ed70d3396f10a087aae1881007fc5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
