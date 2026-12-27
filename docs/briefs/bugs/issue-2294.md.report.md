Result: done
Files: crates/nikaia-std/src/compiler/check_host.nika crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_host.rs crates/nikaia-std/src/compiler/lowered/comptime_tree.rs crates/nikaia/src/check/host.rs crates/nikaia/src/comptime_run.rs tests/compiler/tests/comptime_default_beside_refused_stream.nika tests/compiler/tests/comptime_default_beside_refused_stream.stderr
Commit: A build-time default whose program the emitter refuses says the emitter's refusal, not NK1127
Body: comptime_driven asks the host for the emitter's refusal (new ComptimeComputeHost::lowering_refused, ComptimeDriven::Refused, CheckComputed::Refused). A refusal in the program's own file is reported as a codeless finding at the refusal's byte, the shape of diagnostics::render_refusal (ADR-171 D2), so walls_a_refusal_explains drops the NOT_LOWERED NK1127. A refusal in another file stays NK1127 with the emitter's words in its note. Rust added (adapter glue for #557 / #125): comptime_run.rs keeps the EmitRefused that lowered_alone/lowered_units dropped with .ok() (refusal_of, refused cells), and check/host.rs has the new variant's arms.
Fixes: #2294
Tests: the new test comptime_default_beside_refused_stream passes on --both-settings and failed on the unfixed binary 499549e62 (NK1127 at count's default); tests/compiler --filter comptime 27 passed; cargo test --lib comptime_run:: ok; clippy clean; pre-push green
Gate: green
Deviation: the checker's tally now ends "1 other error" where the emitter alone printed none (project_check_summary counts a codeless finding as other)
Found: none
Needs: none
Changelog: Fixed: a `@stream` entry the emitter refuses is refused with the emitter's words, not as NK1127 at another function's build-time default (#2294)
Issue: wrong I7: the cause was not comptime_bundle/CheckWall::DidNotBuild; it was ComptimeDriven::NotLowered, reached because the host's lowered_alone/lowered_units in comptime_run.rs dropped the emitter's EmitRefused with .ok(), so the checker never saw the refusal
Friction: scripts/probe.nika --file refuses a scratchpad path outside the working directory, so probes ran directly with target/fast/nikaia; `nikaia test --bless` does not write a .stderr for a refused program, it needs --bless-stderr
Reviewed: 50d7ea3db603b14f62d51235b80d33308eebdb0e84654b5fedf4acde9f6c5578
Pushed: local 6a790ae8ad67d82dd8309a741b2e1fb4104c5f09
Disk freed: none; cache target/nikaia-project-tests 2.4G, / 6.7G free; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
