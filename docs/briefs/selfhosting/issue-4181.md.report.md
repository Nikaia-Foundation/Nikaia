Result: partial
Files: crates/nikaia/contracts/crate.contracts crates/nikaia/src/cache.nika crates/nikaia/src/main.rs crates/nikaia/src/lib.rs crates/nikaia/src/lowered/cache.rs crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/parsed.rs
Commit: crates/nikaia calls the build cache through crate.contracts: nikaia cache prune moves to cache.nika (ADR-294 D23, ADR-platform-layer-v1)
Body: m6 of #4181: crate.contracts describes orchestrator::cache (Layout, limit, parse_size, show_size, sha256_hex, Pruned with fields, prune, use_entry, touch, settle; all pub = false), and the Rust cache_prune in main.rs (27 lines) becomes cache.nika, lowered to lowered/cache.rs; main.rs maps its Thrown<IoError> to anyhow. lib.rs allows the three emitter lints the lowered file draws (needless_borrow, redundant_closure, unnecessary_unwrap), as the compiler crate does. lowered/parsed.rs is what this compiler lowers today (the stale throws enum dropped; the drift test passes).
Part: #4181
Tests: cache_prune_counts_a_rust_library_cargo_directory ok (--both-settings); it sysroot::the_committed_rust_is_what_this_compiler_lowers ok; clippy -p nikaia --all-targets -D warnings clean; lower-std fixpoint unchanged; pre-push green
Gate: green
Deviation: m5 not built: `process::exit(code)` at the end of main already ends the program with that code (ADR-345), so main returning an exit code has no gap to fill
Found: m1 build-time constant, no decision yet: `comptime` cannot read the environment (NK1152), and it runs during lower-std, not when cargo builds crates/nikaia, so no std function can see build.rs's NIKAIA_HOST_TRIPLE or NIKAIA_RUSTC_VERSION; it needs either a call that takes only a literal and is lowered to option_env! (module name, null when unset or a build error, an NK code for a non-literal) or, under D5, a Rust accessor in crates/nikaia described in crate.contracts
Found: m3 own process group, no decision yet: process::run(within:) already spawns in its own group (crates/nikaia-std/src/process.rs, run, `command.process_group(0)`), but process::spawn has no group option, and the issue forbids changing spawn's signature; it needs a decision between a named option on spawn and a new fn, plus whether Child::kill kills the group
Needs: supervisor decision (m1 env form, m3 process-group form, m2 stack_bytes: Vec::par_iter already takes limit: for threads, ADR-235/ADR-async-v7 D27, and a stack size is a new knob on that walk, not a new par_map)
Changelog: crates/nikaia reads the build cache through its contracts: `nikaia cache prune` is now Nikaia (cache.nika) and calls orchestrator::cache, described in crate.contracts (#4181 m6)
Issue: broke I3: m4 (subcommands in std::cli) is ADR-cli-v1 D9-D12's Command[...] compiler feature (NK1273/1356-1358, not built yet), not a platform primitive, and m2 overlaps par_iter(limit:); the issue mixes a compiler feature with platform calls
Friction: `nikaia check` on crates/nikaia/src fails (dependency by path resolves to nikaia-compiler/src/src), and a scratch copy draws NK1117 for orchestrator:: because the own-Rust heads exist only under lower-std, so every check of the move costs a full lower-std cycle
Reviewed: 83d922ec9a36da2491e15f705a08753b00d6dbbf95d6a519ebcec8d1c710fa30
Pushed: local 157a36f6b340ab262289e109cf559b35abe2df8c
Disk freed: scratch demo target removed; target/nikaia-project-tests 1.8G, / 34G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-20: accepted partial; m1-m3 decided in ADR-host-primitives-v1 (amendment in #4181), m4 moved to #2640/#2641 in this lane, m5 needs nothing (ADR-343).
