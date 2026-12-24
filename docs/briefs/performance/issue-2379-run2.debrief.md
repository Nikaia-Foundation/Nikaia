1. **What cost the most.** The two long background waits: the `pre-push` expectations step (about 10 minutes) and the 73 budget tests. Item 5's first design also cost a test round. I had moved the block-own tallies onto the mark, which put a second cell update on the in-block hot path. I replaced that with a separate `counted` cell.
2. **What I looked up that the brief could have handed me.** The ledger's `reaches` column (`panics.nika`), and `main_reaches` / `runtime_installs` in `emit_entry.nika`, the existing call closure the decision needed. The run-bundle flavours in `comptime_bundle.nika` and where `run_fast.rs` blanks the allocator. The other `tally()` sites in task-block that count in-block cuts.
3. **Checks run, and which were wasted.**
   - Run: the probe matrix (plain, counts, async, `par_iter`, admission, a test block); the new tests and 73 budget tests on both settings; one `it` test; task-block `cargo test` and Miri; clippy; `pre-push` twice; callgrind on four binaries.
   - Wasted: the first `pre-push`, which went red only on `cargo fmt` after a late edit to `process_exit.rs`.
   - Not mine: two expectations, `let_moved_read_again` and `a_moving_field_taken_out_of_a_parameter_still_keeps_it`, are red on `develop` too.
4. **One change that would have saved the most.** In builder.md: "run `cargo fmt --all` after every Rust edit, right before `pre-push`".
5. **What the issue lacked.**
   - `knowledge: Core | main's ledger `reaches` column (panics.nika, read by emit_entry.nika main_reaches) is the closure of called functions; a new decision on "what the closure reaches" extends that column.`
   - `rules-gap: item 4 did not say that a plain variant means a third bundle flavour, built once more per machine.`
   - `broke I7: item 5's "count before the call so malloc is a tail call" was unmarked, and for alloc it is false: counting first would overcount usage on a failed try_reserve.`
6. **Traps the next builder will meet too.**
   - `Fact: Lowering | task-block's tally() is also called for in-block cuts, so TALLY.usage is not "global allocator only"; outside counting needs its own cell.`
   - `Fact: Probes | a value set into a SharedMut larger than one 64 KiB segment ends main silently with exit 101 (does_not_fit's String payload is not printed by rt::main_body).`
   - Correction to my report: its `Files:` line has prose and `|` in it, not bare paths. The commits are already in, but `release.nika` may misparse that line.
7. **First facts for the next builder in this area (Measuring).**
   - `Fact: Measuring | 2026-12-20, m-plain (2000×rows(100) f-strings, nikaia build --release): Counting 101,094,734 Ir at HEAD 3b7478165; plain Classes 95,092,314 at 3065b8f4.`
   - `Fact: Measuring | 2026-12-20, a6e9e6cc: the counting path costs 13 Ir per alloc and 6 per free over plain Classes (17 and 12 before); per-call Ir is __rust_alloc / __rust_dealloc Ir from callgrind_annotate --tree=caller, divided by the calls.`
