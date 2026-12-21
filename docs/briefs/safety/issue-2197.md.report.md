Result: done
Files: crates/nikaia-std/src/compiler/check_members.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_members.rs crates/nikaia-std/src/lib.rs crates/nikaia-std/src/process.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/raw_sinks.rs crates/nikaia-std/src/runtime/lowered/shell.rs crates/nikaia-std/src/runtime/raw_sinks.nika crates/nikaia-std/src/runtime/shell.nika crates/nikaia-std/std.contracts tests/compiler/tests/process_shell.nika tests/compiler/tests/process_shell.stdout tests/compiler/tests/process_shell.stderr tests/compiler/tests/raw_sink_predicates.nika tests/compiler/tests/raw_sink_predicates.stdout
Commit: std runs no shell: process::shell and process::is_word leave std, a call is refused with NK1314 (ADR-raw-sinks-1 D9)
Body: removed runtime/shell.nika, is_word from runtime/raw_sinks.nika (is_plain kept), the two re-exports in process.rs and both std.contracts entries, re-lowered; a_member_is_refused in check_members.nika refuses `process::shell(...)` with NK1314 and the process::run help before the NK1171 nearest-name answer; process_shell test now pins the refusal (.stderr), raw_sink_predicates drops its is_word lines; the `untrusted-shell` manifest key stays (D9.3 keeps it for a shell library); guide/website name neither (rechecked).
Fixes: #2197
Tests: process_shell (new .stderr, fails on the before binary with NK1343 instead of NK1314), raw_sink_predicates, raw_sinks_manifest_keys pass --both-settings; probe of the issue refused NK1314 with the help; nikaia-std --lib process:: ok; clippy -D warnings clean; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: std runs no shell (ADR-raw-sinks-1 D9): `process::shell` and `process::is_word` are gone from std, and a call to `process::shell` is refused with NK1314, whose help writes the command as `process::run("PROGRAM", ["ARG", ...])`.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 349M, / 13G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: 7650be789a23b4292e49539e1348e74b0405a234f4af12d5e946ddf5ba6af9f5
Pushed: local 866034884abae17ae8e841d62e0524fb12d2256f
