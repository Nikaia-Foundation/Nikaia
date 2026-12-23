Result: blocked
Files: none
Commit: none
Body: Reproduced on HEAD 602011cb0 (fresh fast build): alternating `NIKAIA_WRAPPER_TRACE=$T target/fast/nikaia run scripts/slot.nika -- B true` and `... run $PWD/scripts/slot.nika -- B true` writes `slot_e610388cf78b9045 lowered` + `slot_e610388cf78b9045 rustc reused` on every run (0.26-0.31 s); the same spelling twice in a row writes nothing (0.05 s, the cargo-fresh path). Cause traced: the ADR-300 D9 abort table `__NIKAIA_PLACES` in the generated `target/nikaia/gen/slot/slot.rs` holds the entry under the spelling the user typed (`(90, "scripts/slot.nika", 23)` against `(90, "/home/user/Nikaia/scripts/slot.nika", 23)`, 38 lines differ, nothing else does). `nikaia run` hands that spelling to the wrapper as `NIKAIA_SHOWN_AS` (`project_drive_cargo_env`, read in `project_drive_wrapper`), so every switch rewrites slot.rs, which the dep-info lists. Cargo then runs the wrapper again and the rustc store keeps one entry per spelling (two entries under ~/.cache/nikaia/rustc with identical .d files). The kept project dir and the lowering are keyed canonically; only the shown name differs.
Fixes: none
Pushed: none
Tests: probe above run on a fresh `cargo build --profile fast -p nikaia` of HEAD; nothing built, so no tests run
Gate: green
Deviation: none
Found: `nikaia run` builds a loose file again whenever it is called by a different spelling of its path (`nikaia run scripts/slot.nika -- B true`, then `nikaia run $PWD/scripts/slot.nika -- B true`, alternated, traces `slot_e610388cf78b9045 lowered` + `rustc reused` on every run, 0.28 s against 0.05 s). Traced cause: the ADR-300 D9 table `__NIKAIA_PLACES` bakes the entry's shown spelling (`NIKAIA_SHOWN_AS`, `project_drive_cargo_env` in project_drive.nika) into the generated Rust. No decision yet: making the generated Rust independent of the spelling needs one of (a) the table holds the canonical path and `nikaia run` passes the spelling to the running program, so the panic hook in `crates/nikaia-std/src/abort.rs` (Rust runtime, new Rust) prints it, which keeps today's output; (b) the table always holds the canonical path, so a loose file aborts as `/abs/path.nika:N`, against the relative `src/main.nika:2` of ADR-300 D10's example; (c) by design, one relink per spelling switch. Expected: one build per canonical file (#2038) and the abort line still as given.
Needs: supervisor decision
Changelog: none
Issue: wrong I7: the lowering cache key does not hold the spelling. The kept dir and the lowering are canonical; the shown spelling reaches the generated Rust through the ADR-300 D9 abort table, and the wrapper's `lowered` trace is written on every invocation, cache hit or not
Owner: none
Comment: none
Friction: `NIKAIA_WRAPPER_TRACE` takes a file path to append to, not a switch (`=1` writes the file `./1`); neither the issue nor the facts say so
Disk freed: none; target/nikaia-project-tests 989M, / 7.3G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #2449
