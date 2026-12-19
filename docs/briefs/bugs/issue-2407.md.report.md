Result: done
Files: crates/orchestrator/src/cache.rs tests/compiler/tests/run_takes_no_empty_manifest_above_as_the_project.nika tests/compiler/tests/run_takes_no_empty_manifest_above_as_the_project.stdout
Commit: The project lookup skips a nikaia.toml that names nothing, with a warning, so an empty /nikaia.toml no longer captures every script below it
Body: Layout::resolve (crates/orchestrator, Rust: that crate cannot call nikaia-std) walks past a nikaia.toml holding no table and no key, warning once per process; one that does not parse still stops the walk and is refused when read. Where the empty /nikaia.toml of 2026-11-20 came from, traced by reading be3d15ca6 (last commit before 07:38): a_stream_reader_of_a_non_send_item_is_refused.nika:21 wrote fs::write(f"{tmp}/nikaia.toml", fs::Root::Anywhere, ...) with tmp = mktemp -d's stdout, so an empty tmp (mktemp failing, e.g. a full disk, which also explains 0 bytes) makes it /nikaia.toml; a_stream_entry_of_another_package_is_walked.nika:19/21 and a_stream_entry_with_values_of_another_package.nika had the same shape one directory down. The issue's suspected root() guess (repo = /) wrote nothing to / (its writes went under tmp). Since 342a1fd17 these tests use fs::scratch(), and strace -f of all 27 --filter stream tests today shows no file created outside /tmp, /root/.cache and the checkout. The earlier commit of this run moved the last nine test programs off /proc/$PPID.
Fixes: #2407
Tests: new run_takes_no_empty_manifest_above_as_the_project passes (empty, comment-only, and [package] manifest above a script) and FAILED on $NIKAIA_OLD (exit 1 "not the entry point of the project at TMP"); lsp_definition lsp_diagnostics lsp_diagnostics_unopened lsp_diagnostics_unsaved lsp_inlay_hints lsp_lifecycle nikaia_test_std ok; packages/yaml bounds and facade ok; 27 stream tests ok under strace; cargo test -p orchestrator --lib cache:: 23 ok; clippy -D warnings clean; pre-push green
Gate: green
Deviation: the third To build item (strace the stream tests) could not catch the old line: those tests moved to fs::scratch() in 342a1fd17, so the line was traced by reading the old source and today's strace shows only that nothing writes into / any more
Found: none
Needs: none
Changelog: An empty `nikaia.toml` (no table, no key) is no longer taken as a project's manifest: `nikaia run` and `nikaia build` warn and search on above it, so a stray empty `/nikaia.toml` no longer makes every script "not the entry point of the project at /". Test programs find the toolchain and the repository through `env::current_exe` / `env::current_main`, never `/proc/$PPID`.
Issue: wrong I7: the suspected root() guess through /proc/$PPID (repo = /) writes nothing into /; the creator was f"{tmp}/nikaia.toml" with an empty mktemp result in a_stream_reader_of_a_non_send_item_is_refused.nika:21; broke I3: To build item 1 was already mostly built (env::current_exe / current_main, ADR-program-path-1) before the run, the issue was not updated
Friction: every nikaia run of scripts/pre-push.nika and scripts/commit.nika prints pages of NK1308 raw-sink warnings (cli::args reaching process::run) that bury the result lines
Disk freed: none (target/nikaia-project-tests 3.4G, / 9.7G free; new entries yaml-facade/debug 897 MB, rust-library-user/bf282bab 806 MB)
Reviewed: 71e2bc3a786caffadb7db7dfd5ed8a030876e7f4b2fd90085e905f5a8de7f776
Pushed: local 2d14ef689c1cfb01649f72734479d79d09247799
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
