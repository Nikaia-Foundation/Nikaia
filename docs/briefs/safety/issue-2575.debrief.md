1. **Most cost:** working out the task-block Miri failure. My first wildcard fix moved the error rather than fixing it, and the async bisect (b1–b6) took about 8 turns before I read "weakly protected" as a `Box` argument. Second: my first emitter branch never fired, because the checker marks the call before its argument's index is typed. That cost one full build cycle.
2. **Looked up:** the issue's comments don't say that items 1–10 are all built; I had to rebuild that from `git log` (item 8 under #3868, item 10 under #3851). I also looked up the `stage.yml` layout, how a lowered `.rs` becomes a runnable crate, and `nikaia lower -o`.
3. **Checks:** the Miri runs (5), the two crate checks, two `nikaia test` filter runs, pre-push three times, one clippy run. Wasted: the first Miri run printed the last 40 lines and cut off Miri's message, and one `m1.sh` bisect was refused by NK2110 (an `async` with nothing beside it).
4. **Brief change:** for a run that resumes a block, list which *To build* items are already done and by which commits. Comments that each say "left: …" made me check all ten.
5. Issue lacks:
   - `broke I9`: *Done when* asks for a Miri job green on `develop`, but such a job lives in Stage and only Actions can show it.
   - `rules-gap`: item 11 doesn't say how a Nikaia program becomes something Miri can run (lower it, then build it against `nikaia-std` as its own crate).
   - `knowledge: Core | A lowered program runs under Miri as src/bin/NAME.rs of a crate with nikaia-std = { path, default-features = false, features = ["reentrancy-check"] }, run with MIRIFLAGS=-Zmiri-disable-isolation.`
6. Traps:
   - `Fact: Checker and views | A fact read from an argument's sub-expression inside check_core_call_names (e.g. list_indices of args[0]'s base) is not filled yet; mark the call there and test the argument's fact in the emitter.`
   - `Fact: Core | sh scripts/check-unsafe-crates.sh rewrites crates/unsafe/task-block/Cargo.lock and leaves crates/unsafe/<crate>/target (529 MB); restore the lock and delete the target before committing.`
   - `Fact: Core | cargo clippy -D warnings is red on develop from lowered/view_changes.rs:357 vc_names_in_stmt never used (2026-12-20, after 09845a42c).`
7. Work area (CI, and the pointer programs under Miri):
   - `Fact: CI and caches | nikaia run scripts/miri-pointers.nika runs 34 pointer programs under Stacked and Tree Borrows in about 45 s warm; 0 failed, 1 stopped at fdopen (2026-12-20, 42316d28c).`
   - `Fact: CI and caches | Miri's "weakly protected" in task-block give() means a Box being dropped; write the free-list link through the caller's pointer, not a wildcard (d87e0aff6).`
