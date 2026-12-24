Result: done
Files: crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/grammar_decode.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/grammar_decode.rs crates/nikaia-std/src/runtime/line_breaks.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/line_breaks.rs crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/comptime_grammar_cuts_its_end.nika tests/compiler/tests/comptime_grammar_cuts_its_end.stdout
Commit: grammar: a comptime parse hands the parser its whitespace record, and the end cut's indexes are proved
Body: faf96fe3db gave a grammar that cuts a `text`/`span` end `state LineBreaks`, but the program of a `comptime` parse (`gr_main`) still parsed with `()` (NK1178 over E0277, tests/build-time). `emit_cut_ends` and `LineBreaks::cut` also added unproved index and overflow checks; both now guard their bounds.
Pushed: local 0a0a4de9899aa89e37701e693b75969b32d1149b
Tests: comptime_grammar_cuts_its_end (new; failed with E0277 on the unfixed binary); --filter span 12/12; it grammar 94/94; unproved --check green; ledgers --refresh green, nothing refreshed; clippy green; pre-push green. ledgers --check and the work gate not run (the driver's).
Gate: green
Deviation: none
Found: a grammar entry refuses trailing whitespace its `WS` would skip when the last part is an absent optional inside `text(..)`, no decision yet: `grammar T {\n\trule WS = multispace0 -> { }\n\tentry rule one -> f64 = n:dec[f64](text(digit+ ("." digit+)?)) -> { n }\n}\n\nfn main() throws {\n\tprintln(f"{T::one("7 ")}")\n}` gives ``Error: unexpected end of input, expected one of: `.`, a digit at line 1, column 3``; expected `7`, as the same rule with `text(digit+)` prints; same on binaries 8de78bcc5d and e75edffb44 (before faf96fe3db); cause unknown.
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: the suite.log tail of `ledgers.nika -- --refresh` showed only NK1261 warnings and not the failed build's error, so the build was repeated by hand to see it.
Disk freed: none
Reviewed: e84f3c15f9cfee392f5f925234bb09a1679ae79e25674adf40a6d0132dfd776c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
