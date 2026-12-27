Result: done
Files: crates/nikaia-std/src/process.rs crates/nikaia-std/src/lib.rs crates/nikaia-std/src/runtime/env.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/env.rs crates/nikaia-std/src/runtime/nikaia.proofs
Commit: std: the environment entries no platform accepts (invalid_entries) decided in runtime/env.nika
Body: `invalid_entries` and a private `name_fault` move from process.rs to runtime/env.nika; names are quoted with `String::quoted()` (Part I: Rust's `{:?}` text), so the messages are unchanged. process.rs re-exports `crate::runtime::invalid_entries` and calls it on the program's `block::List`s before they become Rust `Vec`s (the lowered signature takes `&[(Text, Text)]`). nikaia-std's runtime module allows `clippy::unnecessary_unwrap`, as the compiler crate already does (ADR-382: a null test then `.as_ref().unwrap()`).
Fixes: #2044
Pushed: local 1129c847bd5a6c61d8545fa3d3e8a3f31fe227a0
Tests: process_a_childs_environment_is_cleared_removed_then_set (already holds the moved Rust tests' case: empty name, `=`, NUL in value, NUL in env_remove; text unchanged) and std_process_spawn_takes_run_options pass --both-settings; cargo test -p nikaia-std --lib process:: ok; clippy -D warnings clean; lower-std fixpoint stable; pre-push green (expectations 928)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: std: which environment entries no platform accepts (ADR-243 D7) is decided in Nikaia, `runtime/env.nika`'s `invalid_entries`; the error text is unchanged.
Issue: wrong I3: the Rust tests at process.rs 855-870 no longer exist; #2082 had already moved them into tests/compiler/tests/process_a_childs_environment_is_cleared_removed_then_set.nika; rules-gap: the issue does not say that process.rs needs a two-phase bootstrap (the runtime fn must be lowered before process.rs can name it)
Owner: none
Comment: none
Friction: the first cycle failed with E0432 because process.rs referenced crate::runtime::invalid_entries before lower-std had written it; it was fixed by lowering once with HEAD's process.rs
Disk freed: none (target/nikaia-project-tests absent, 53G free of 252G, no new cache entry over 100 MB)
Reviewed: ccf79faec58f084fe4c7ea05ce1a7b4a48f867d48cdaab5e77e836a677a8edee
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
