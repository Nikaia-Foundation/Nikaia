Result: done
Files: crates/nikaia/src/parser/mod.rs tests/compiler/tests/a_struct_pattern_takes_a_trailing_comma.nika tests/compiler/tests/a_struct_pattern_takes_a_trailing_comma.stdout
Commit: parser: a struct pattern takes a trailing comma, as `nikaia fmt` writes one broken over lines
Body: `nikaia fmt` breaks a struct pattern longer than 100 columns over lines with a trailing comma (`Stmt::Assign {\n target: ..,\n value: ..,\n } =>`), and the parser refused it ("Expected `..` or identifier here, but found `}`"), so fmt refused its own output ("the formatted file does not parse"). The named-pattern rule in crates/nikaia/src/parser/mod.rs takes an optional `,` before `}`, as the tuple-pattern rule (`match_part_list`) already did. Met on the way to #4386 (the first draft of its rule in bounds_reasons.nika). Test a_struct_pattern_takes_a_trailing_comma fails on the unfixed binary ($NIKAIA_OLD: "Expected `..` or identifier here, but found `}`") and passes after it.
Changelog: A struct pattern written over several lines may end in a comma, as `nikaia fmt` writes it.
Tests: a_struct_pattern_takes_a_trailing_comma --both-settings ok (failed on $NIKAIA_OLD); cargo test -p nikaia --lib parser:: (no unit tests match); clippy; cargo fmt --all
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Reviewed: 81d648a16be3eee7aa1a57b31d7fd23fcb10653d2bc19e7934f54c06433852f6
Pushed: local bb6a016176d6172e48c88fc488b9493dc6f2df72
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
