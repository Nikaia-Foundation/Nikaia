1. **Most turns:** the sync rules. `fs::write` and `fs::read_to_string` may pause, while `fs::read_dir`, `fs::exists` and `fs::metadata` don't. `process::run` isn't sync either, so the sweep, `make_cargo` and `project_drive_rust_library` all lost `sync`, and that only showed up at lower-std. After that came the clippy `unit_arg` defect in the lowering of a dropped `catch`, which took about 10 turns to trace to `emit_core_flow.nika`.
2. **Looked up:**
   - which `fs` calls are sync;
   - that `Path::to_text` can fail in compiler code but lowers to an infallible `text_of` in a plain program;
   - that `Vec` in `project.rs` is `nikaia_std::block::List`, so `to_vec()` doesn't fit;
   - that `fs::Path("…")` isn't a constructor and `fs::Path::is_dir` doesn't exist;
   - that `Layout::where_tools_start` and `user_cache_dir` live in `orchestrator/src/cache.rs`;
   - that the test syntax is `enum` plus `impl Error`, not `error X {}`.
3. **Checks:** run were cycles ×3, fixpoint, the new tests both settings, `project_fresh_roots` and `project_target_dir_env`, the 20 `catch` tests, orchestrator and nikaia `--lib`, clippy, fmt, pre-push, and the old-binary runs. Wasted: the first fails-before of `project_target_dir_choice`, since a move passes on the old binary by design. Also one `nikaia run` on a test file, which `nikaia` refuses.
4. **One change to builder.md:** say that `commit.nika` requires `lowered.rs` (the digest of the whole set) in every commit that touches `lowered/`. A lowering fix met mid-move can't be its own commit after the fact, so commit it before starting the move. That would also have saved a refused commit and a rewritten report.
5. **What the issue lacked:**
   - `broke I3` (my guess at the number; I didn't check `docs/issues.md`): *Done when* asks for "only primitives", but *To build* moves only three things, leaving 25 deciding methods.
   - `rules-gap`: the issue didn't say whether the deleted Rust sweep test must move to Nikaia.
   - `knowledge: Core | process::run is not sync, so a function that runs Cargo cannot be sync and neither can its callers.`
6. **Traps:**
   - Fact: Syntax gaps | `fs::write` and `fs::read_to_string` are not sync, while `fs::read_dir`, `fs::exists` and `fs::metadata` are; a sync function may use only the latter.
   - Fact: Lowering | In `crates/nikaia/src/project.rs`, `Vec` is `nikaia_std::block::List`, so a host method returning `Vec[String]` builds it with `.iter().cloned().collect()`, not `.to_vec()`.
   - Fact: Core | `commit.nika` refuses a commit that touches `lowered/` without `lowered.rs`, whose `LOWERED_DIGEST` covers the whole set.
   - Fact: Lowering | `fs::Path::to_text` can fail in the compiler's block types but lowers to infallible `text_of` in a plain program, so a probe outside `std` hides NK2605.
7. **Work area (outer build):**
   - Fact: Outer build | The Cargo command line, target-dir choice and shared-tree sweep live in `project_drive.nika` (`project_drive_make_cargo`, `_target_dir`, `_sweep_programs`, `_cargo_messages`, `_cargo_run`), tested by `tests/compiler/tests/project_target_dir_choice.nika` with a shim cargo (b343cca97, 2026-11-22).
   - Fact: Outer build | 25 `ProjectDriveHost` methods still decide in Rust, listed in the body of b343cca97 (2026-11-22).
