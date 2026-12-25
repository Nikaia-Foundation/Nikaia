Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia-compiler/src/project_members.nika crates/nikaia-compiler/src/project_settings.nika crates/nikaia-std/std.contracts crates/nikaia/src/project.rs tests/compiler/tests/a_scalar_says_whether_it_is_an_ascii_letter_or_digit.nika tests/compiler/tests/a_scalar_says_whether_it_is_an_ascii_letter_or_digit.stdout tests/compiler/tests/a_walk_goes_on_into_another.nika tests/compiler/tests/a_walk_goes_on_into_another.stdout
Commit: std: scalar::is_ascii_alphabetic and is_ascii_alphanumeric; the symbol prefix's check moves into Nikaia
Body: std.contracts gains the two entries beside is_ascii_digit. With them `symbol_prefix` (ADR-284 D13) moves from project.rs into project_settings.nika with the same message, called from the same place in `Settings::of`. project_members.nika builds a package's reachable names with `keys.iter().chain(foreign.iter())`. `Seq.chain` itself was in std already (0.0.1263); it gets a test of its own.
Fixes: #924
Tests: New a_scalar_says_whether_it_is_an_ascii_letter_or_digit (ASCII letters, a digit, a non-ASCII letter and digit, `_`): fails on $NIKAIA_OLD with NK1171, green now with --both-settings. New a_walk_goes_on_into_another (chain, also with an empty side): green on $NIKAIA_OLD too, since chain existed. Green: std_contracts_hand_entries_agree_with_rust; it c_library:: (6, among them a_prefix_that_is_no_c_identifier_is_refused); nikaia --lib project:: (10); clippy; lower-std fixpoint; pre-push (expectations 990 tests).
Gate: green
Deviation: Steps 1 and 2b ask for Part III text; none was written. Part III lists no `Seq` or `scalar` method one by one, so each entry's description is its comment in std.contracts, as for is_ascii_hexdigit (#1185).
Found: none
Needs: none
Changelog: Added: `scalar::is_ascii_alphabetic` and `scalar::is_ascii_alphanumeric`, whether a character is an ASCII letter, or an ASCII letter or digit; `is_alphabetic` and `is_alphanumeric` count Unicode's.
Issue: wrong I7: Locations name a Part III section on `Seq` methods that does not exist, and crates/nikaia-std/src/tools/project_members.nika, which is now crates/nikaia-compiler/src/project_members.nika
Owner: none
Friction: `nikaia test` and the c_library tests rewrote the `toolchain` line of tests/compiler/nikaia.lock and examples/c-library/nikaia.lock (committed with rustc 1.97.0, this container has 1.100.1); both were restored by hand.
Disk freed: none; target/nikaia-project-tests 1.1 GB, / 31 GB free, one new cache entry over 100 MB (rlib/4f5e82b2, 787 MB)
Reviewed: 3c99a6c98fa4a485ca5f7ddd6ff212fc9b23e68dacd5a6108a039ab41835918f
Pushed: local 00e432c51735e9693095db9ca3a2fc214cf32329
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
Supervisor: 2026-12-22: auto-accepted (Result/Deviation as written)
