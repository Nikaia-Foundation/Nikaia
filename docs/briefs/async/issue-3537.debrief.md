1. **What cost the most turns.** `std.contracts` did. After the build, the type checker still refused `Load.started`, because the checker reads the `Load` fields from `std.contracts`, not from `task.nika`. I then had to find the ledger drift test and write an exact entry for each new private fn, getting the `panics` column right by trial (two rounds). The second cost was the 10 000-task loop test: its queue measurement always read 0, which took two strategy rewrites to understand.
2. **What I had to look up.** Three things the brief could have handed me:
   - `std.contracts` holds `task::Load`/`Adaptive` and every `task.nika` fn.
   - `contracts::the_shipped_std_ledger_agrees_with_its_nikaia_sources` checks it, and its test binary can be rerun directly.
   - The `user-pool=1` child-process test pattern (`rt_one_worker_*`).
3. **Checks run.**
   - Useful: lower-std cycles, the drift test, clippy (it caught collapsible-if and needless-borrow lints in lowered `task.rs`), the touched tests with `--both-settings` and at `user-pool=1`, `pre-push`, and the new tests on the old binary.
   - Wasted:
     - One full build cycle before the contracts were known.
     - `cargo test -p nikaia-std --lib task::`, which has 0 tests.
     - The first two loop-test variants, whose queue measurement always read 0.
4. **One change.** builder-facts should say: "A new field or fn in a `std` `.nika` needs its `std.contracts` entry in the same change; run the drift test binary directly."
5. **What the issue lacked.**
   - `broke I3`: the files to change did not name `std.contracts`, nor the existing tests that construct `task::Load` or expect D50/the forward fix's "all at once" (`adaptive_window_opens_as_tasks_end`, `a_pausing_par_iter_step_starts_as_its_admission_says`, `async_admission_tiny_descriptor_ceiling_waits`).
   - `rules-gap`: it did not say that the #3517 shape and the 10 000-task loop already pass since 416cd294b, so those tests cannot fail on the old binary.
   - `rules-gap`: D51 names the beat T, but no rule asks an issue to say how the runtime re-asks a strategy that started none (`Decision` has no "ask again at" field).
6. **Traps for the next builder.**
   - Fact: Core | The type checker reads `std` types' fields from `crates/nikaia-std/std.contracts`, so a new `pub` field in a `std` `.nika` is refused (NK1107) until its `fields = [...]` line there is updated and the compiler rebuilt.
   - Fact: Lowering | A lowered `std` file can draw clippy lints (needless_borrow on a by-value `Copy` struct, collapsible_if); fix the shape in the `.nika`, or allow the lint on the `mod lowered` that includes the file.
7. **For the next builder in this area.**
   - Fact: Ledger and bounds proofs | `target/fast/deps/it-<hash> contracts::the_shipped_std_ledger` rereads `std.contracts` from disk with no rebuild; its assert shows the shipped contract on the left and the inferred one on the right (checked 2026-12-13, c3f99a11).
   - Fact: Async admission | `crates/nikaia-std/src/task/gate.rs` (counters, `granted`, `withheld` re-ask), `par.rs` `fanned` and `task.nika` `Adaptive` hold D51; at 10 000 tasks with a strategy allowing two at once, at most 2 ran and the loop's measured queue was 0 (2026-12-13, c3f99a11).
