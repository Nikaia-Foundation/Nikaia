Result: partial
Pushed: local c975446f (9 commits: f2f91653 bf193aee 1eaa24d5 16b59516 1eff1f3b f5c8b762 86fd4b49 c26f7432 c975446f)
Body: Built items 3 (envs, env_removes; 1eff1f3b makes them keep their list, as run's env did), 3a (pipe/and/or: Nikaia decides pipefail, code, stderr order, whether next runs; Rust platform call process::command_join opens/joins the pipes, ADR-platform-layer-v1, Rust added for #557/#125), 4 (prover: program/argument sinks at process::command naming the call, Input::File/Stream::Append/Tee path sinks, WALK_VERSION 10.0), 5 (tools/process-command.nika), 6 for scripts/ (558 calls) and tools/+packages/ (7). Fix in my lane path: 86fd4b49, a list moved into a method call's receiver was dropped again (E0382), found moving drive.nika.
Tests: process_command_links/endings/join, process_command_tool, the four process_command_a_* raw-sink tests and a_list_moved_into_a_receiver_of_a_call_is_not_dropped_again pass; each new test fails on the binary before; the 107 tests naming the moved scripts pass; red on HEAD's binary too, not mine: a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again, packages/yaml tests/bounds (109 operations vs 107)
Gate: green
Deviation: spawn of a joined command (D3 on a pipe/and/or value) is not built: it throws IoError "a joined command is not spawned yet"; a Child holding several processes is left for the next run
Deviation: NK1286 (an invalid environment entry written as a literal) is still keyed on process::run's `env:` option only (check_arith.nika an_environment_entry_invalid), not on the `.env(name, value)` link
Found: none
Needs: none
Changelog: process::Command gains .envs/.env_removes and .pipe/.and/.or (pipefail, stderr in step order, a SIGPIPE'd step is no failure, within over every step); the raw-sink checks hold at process::command and at Input::File/Stream::Append/Tee; tools/process-command.nika moves process::run/spawn calls; scripts, tools and packages use process::command.
Issue: rules-gap: step 6's "every expected output stays byte for byte" cannot hold for a .stderr test (it prints the moved source line, and a raw-sink message names the call); broke I8: the To build does not say that the tests' child programs written as string literals hold process::run calls the tool cannot see as code (counted as left), nor that scripts/scratch-root.nika matches the text `process::run(` of the idioms it checks
Comment: #4274 Built 3, 3a (without spawn of a joined value), 4, 5, and 6 for scripts/, tools/, packages/. Left: 6 for crates/nikaia-compiler/src (8 files; their calls go through the tool as is, then a lower-std cycle) and tests/compiler/tests (1887 sites in 707 files, many inside child-program strings, which the tool leaves and reports), scripts/scratch-root.nika's text patterns, spawn of a joined command, NK1286 at the .env link, and step 7.
Friction: my filter `grep -v 'moved, 0 left'` hid the tool's `N moved, 0 left` lines for crates/nikaia-compiler/src, so 8 files were rewritten unseen; put back to HEAD's text before the end
Disk freed: target/nikaia-project-tests 1.4G after the run, 48G free; new entry over 100 MB: yaml-facade/debug 981 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
