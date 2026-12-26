1. **Most cost:** the Rust glue in `project.rs`. That file imports Nikaia's `String` and `format` (which make `Text`), lowered functions are `async` and need `block_on`, and `source_paths` is a trait method. Each of these cost a build round. Before that, two turns went on proving item 1's cause wrong.
2. **Looked up:** I had to find these myself:
   - where a file outside a project is kept (`project_drive_kept_for_file`);
   - the record pattern (`project_drive_fresh` / `project_drive_record`, #1750);
   - that `comptime_run::rustc_version` holds a stamp (#2151);
   - how ADR-300 D8 settles the replay question;
   - that `host_target()` gives back a `Target` with `.triple()`.
3. **Checks:**
   - Useful: strace of the hit, the new test, the old binary on the test, clippy (it caught `.into()`), `cargo check` before the cycle, pre-push.
   - Wasted: the search for `run_by_relative_and_absolute_path_compiles_once`, which does not exist. Also the earlier `drive.nika -- --help` probe, which started a driver.
4. **One change:** builder facts *Core* should say that in `crates/nikaia/src/*.rs`, `String` and `format!` are Nikaia's `Text`, and that a lowered function may be `async` (call it inside `block_on`). That would have saved two build cycles.
5. **What the issue lacked:**
   - `wrong I7`: the doubled warning is two processes (`pre-push.nika` re-runs itself by its absolute path), not a path key.
   - `broke I5`: *Done when* points to a test that is not in the tree.
   - `rules-gap`: the issue did not say that the kept copy can show whether a run parsed.
   - `knowledge: Lowering | a lowered pub fn that reads files is async; Rust callers wrap it in nikaia_std::rt::exec::block_on`.
6. **Traps for the next builder:**
   - Fact: Core | In `crates/nikaia/src/project.rs`, `String` and `format!` are Nikaia's `Text`; for a `std::string::String`, write `std::format!` and the full path.
   - Fact: Lowering | A new `pub fn` in a compiler `.nika` also changes `lowered.rs` (its re-export list and `LOWERED_DIGEST`); commit both with the lowered file.
   - Fact: Core | Do not run `scripts/drive.nika` with `--help`: it starts a driver.
