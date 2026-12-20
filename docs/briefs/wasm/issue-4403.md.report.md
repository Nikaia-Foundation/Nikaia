Result: done
Files: crates/nikaia-compiler/src/ty.nika crates/nikaia-compiler/src/ledger.nika crates/nikaia-compiler/src/ledger_text.nika crates/nikaia-compiler/src/emit_build.nika crates/nikaia-compiler/src/sync.nika crates/nikaia-compiler/src/render.nika crates/nikaia-compiler/src/check_pauses.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_pauses.rs crates/nikaia-compiler/src/lowered/emit_build.rs crates/nikaia-compiler/src/lowered/ledger.rs crates/nikaia-compiler/src/lowered/ledger_text.rs crates/nikaia-compiler/src/lowered/render.rs crates/nikaia-compiler/src/lowered/sync.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-std/std.contracts crates/nikaia/src/contracts/mod.rs crates/nikaia/src/diagnostics/mod.rs crates/nikaia/src/project.rs docs/specification/adr/README.md tests/compiler/tests/wasm_a_sync_function_may_not_call_a_file_call_that_pauses_there.nika tests/compiler/tests/wasm_a_sync_function_may_not_call_a_file_call_that_pauses_there.stdout
Commit: sync per target: pauses-on narrows sync = true, NK2202 names the target (ADR-blocking-calls-v1 D4-D6)
Body: ledger.nika reads `pauses-on` into FnContract (refused on an entry not `sync = true`); the std ledger of a build for a target an entry names reads it as `Sync::No` with `pauses_here` (std_ledger variant keyed by the target, set in Settings::of); NK2202 (sync walk and checker) and NK2209 say "can pause on `<target>`" with both ways out (`helped` renders a help line that starts `help: ` as its own `= help:`); nine fs entries carry `pauses-on = ["wasm32-unknown"]`. Rust added for #557/#125: BUILD_TARGET static + setter/getter in contracts/mod.rs, its key in std_ledger, the setter call and save/restore in project.rs, two fields in diagnostics/mod.rs. The emitter reads the narrowed ledger too, so a wasm build would `.await` these calls; NK1404 refuses them in entry points until the runtime issue.
Fixes: #4403
Tests: new test fails on unfixed d8df800a1 (exit 0 instead of NK2202), passes now; nikaia test --filter sync_ 254 ok, fs_ 19 ok, wasm_ 18 ok; clippy, cargo fmt, lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Sync per target: a `sync` function that calls a file call is refused with NK2202 on `wasm32-unknown`, which names the target and suggests `wasm32-unknown-v2` (ADR-blocking-calls-v1 D4, D6).
Issue: met docs/issues.md; probe, decision and locations held
Owner: none
Friction: a wait loop of mine whose `pgrep -f "cargo clippy"` matched its own command line never ended (600 s lost)
Disk freed: none needed (cache 1.8G, 20G free on /, no new entry over 100 MB)
Reviewed: cb83ec2db52b5781eead2222a807b26dd588a6bed4cbb067a050d70aba6445df
Pushed: local 356a16a2d343fdcfa65b496b6310628b27f078df
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
