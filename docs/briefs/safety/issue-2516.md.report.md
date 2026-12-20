Result: done
Files: crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/lowered/comptime_tree.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia/src/comptime_run.rs crates/nikaia/src/parser/mod.rs crates/nikaia/src/modules.rs crates/nikaia/src/project.rs tests/compiler/tests/a_dependency_whose_shipped_ledger_lies_runs_nothing_at_build_time.nika tests/compiler/tests/a_dependency_whose_shipped_ledger_lies_runs_nothing_at_build_time.stdout
Commit: A dependency whose shipped ledger disagrees with its sources is refused before its code runs at build time (ADR-321 D8)
Body: comptime_computed (comptime_tree.nika) now compares, for each Nikaia package in the build-time run, every function the build derives against the package's shipped nikaia.contracts (pause and touches); a missing entry, an unreadable ledger or a differing answer is NK1152 naming package::function and both answers; a package without a shipped file is skipped; the whole package is compared, not only the reached functions, since the run compiles all its modules. Rust plumbing for #557 / #125: ComputeHost::shipped_ledger/trace (comptime_run.rs), Parsed::package_root set in modules.rs, SettingsHost pub(crate); the value cache key now includes each package's shipped ledger so a later edit is re-checked.
Fixes: #2516
Tests: new a_dependency_whose_shipped_ledger_lies_runs_nothing_at_build_time passes --both-settings and failed on the unfixed compiler (8654e8dddc66: stricter and no-entry ledgers ran, printing 42); a_package_by_version_is_found_through_cargo, a_comptime_value* pass; clippy, fmt, lower-std fixpoint, pre-push green; nikaia --lib comptime_run/modules have no unit tests
Gate: green
Deviation: To build 2 (4b) struck: a dependency with a ledger and no sources never reaches a build-time run; by version ADR-286 D26 refuses it ("is not a Nikaia package: it has no `.nika` sources in `src/`"), by path the build refuses "src has no `.nika` files, so there's nothing to build"
Found: a path dependency whose src/ directory is missing prints a raw `Error: cannot read …/src` with a Rust stack backtrace instead of an NK refusal (probe: nikaia.toml `[dependencies] demo = { path = "../demo" }`, demo with nikaia.toml and nikaia.contracts, no src/, `nikaia run` in the app); should be the same refusal as an empty src/; cause suspected in the package source reader of modules.rs (modules_package_at), not traced
Supervisor: 2026-11-22: accepted; 4b struck rightly (ADR-286 D26 and the empty-src refusal keep a sourceless dependency out of every build-time run); the missing-src backtrace is filed as #2760 (bug lane).
Needs:
Changelog: A Nikaia dependency's shipped ledger is compared with the entries this build derives from its sources before any of its functions run at build time; a disagreement is NK1152 naming the package, the function and both entries (ADR-321 D8).
Issue: good: probe, Done when and tests named; 4b settled by existing refusals
Owner:
Comment:
Friction: a Python slice edit garbled the new test file once; rewritten whole
Disk freed: none; target/nikaia-project-tests 1.6G, / 14G free of 252G, no new cache entry over 100 MB
Reviewed: a0daa675908cd876f6e1cb7fcae2be28692c41477cd725fa5754af66b1ac4d93
Pushed: local bf9dd47d6f5e19b481564f77e9321f11eaf596f4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
