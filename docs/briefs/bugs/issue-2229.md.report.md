Result: done
Files: crates/nikaia-std/src/compiler/check_program.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_program.rs tests/compiler/tests/lower_std_test_block_grown_literal.nika tests/compiler/tests/lower_std_test_block_grown_literal.stdout
Commit: check: a test block lower-std checks in place asks its body's grown, kept, mixed and lone names
Body: Cause traced: lower-std checks a std file with its `test` blocks still in it (sysroot.rs turns them into functions only afterwards), through check_program_body (check_program.nika), which walked the block without setting state.flow.grown_text, kept_names, mixed_text and lone_texts, the sets check_function_fn computes for each function body. With grown_text empty, `let mut key = "Station"` stayed a view, and `key = key + "0"` was NK1105 (owned_text_into_a_literal_binding). User projects turn test blocks into functions before checking (modules.rs), so `nikaia test` never reached this path. check_program_body now computes the four sets for the block and restores them after, as check_function_fn does. Probe: a HEAD copy whose runtime/hash.nika gets `test "probe 2229" { let mut key = "Station"; key = key + "0"; assert(key.len() == 8) }`, `NIKAIA_LOWER_CACHE_SALT=p2229a nikaia lower-std --sysroot COPY/crates` gave `error[NK1105]: You're giving \`key\` text of its own, but it started as a literal, so it can only hold a view of text.` at hash.nika:249:5; after the fix, no refusal. ADR-282 D31 says the literal is owned where the binding is changed.
Fixes: #2229
Tests: new tests/compiler/tests/lower_std_test_block_grown_literal (lower-std of a one-file sysroot whose test block grows a literal) failed on the unfixed binary (exit 1, NK1105) and passes --both-settings; nikaia_test_std ok; lower-std fixpoint stable (second build plus lower-std, same diff); the issue's probe on the HEAD copy lowers clean; cargo fmt, clippy -D warnings and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `test` block in a std file that grows a literal (`let mut k = "a"; k = k + "b"`) no longer stops lower-std with NK1105: it is checked as a function body is.
Issue: complete
Friction: none
Disk freed: none (cache 725M, 11G free; scratch HEAD copy deleted)
Reviewed: e2eada2090564c8536c3b833f740451a8b023fc96fe395ed3e08c960d1112d1e
Pushed: local c1cede66b6081e0dd8b7ab618ca95e307f60aa54
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
