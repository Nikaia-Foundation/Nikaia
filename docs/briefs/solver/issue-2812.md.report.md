Result: done
Files: crates/nikaia-std/src/bigint.nika crates/nikaia-std/src/bigint.rs crates/nikaia-std/std.contracts tests/compiler/tests/bigint_parse.nika tests/compiler/tests/bigint_parse.stdout
Commit: std::bigint: BigInt::parse reads back the decimal text to_text writes (Part I 2.2)
Body: BigInt::parse in bigint.nika reads an optional sign and at least one ASCII digit, nineteen digits per u64 chunk folded in with magnitude_mul_digit and magnitude_add_digit_in, and gives null for anything else; std.contracts gets its hand-written entry (the checker reads signatures from it, the_shipped_std_ledger_agrees_with_its_nikaia_sources checks it against the source).
Fixes: #2812
Pushed: local 004ac7e8b6264f15a061da626ed3e4eb10a56bff
Tests: bigint_parse new, fails before (the build without parse refused it with NK1245 at both parse calls), green after; nikaia test --filter bigint 10 passed; it contracts::the_shipped_std_ledger_agrees_with_its_nikaia_sources ok; the issue's probe prints 123456789012345678901234567890, exit 0; second lower-std changed nothing; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: std::bigint: `BigInt::parse(text) -> BigInt?` reads back the decimal text `to_text` writes, as `text::parse_i64` reads it but with any number of digits, and gives `null` where the text writes no number (#2812).
Issue: rules-gap: the To build named only bigint.nika and lower-std, but a new std function also needs its entry in crates/nikaia-std/std.contracts and a compiler rebuild, or every call draws NK1245
Comment: #2749 BigInt::parse (#2812) is built: `bigint::BigInt::parse(text) -> BigInt?`, null where the text writes no number.
Friction: none
Disk freed: none
Reviewed: 3b4c74712ca905bae02bc20ad53e36d670c73fce4aeb638d806e9e46f30a4972
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
