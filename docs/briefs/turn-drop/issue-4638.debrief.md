1. **Cost:** waiting for `lower-std` cycles (5 to 14 minutes each) and `nikaia check` of `emit_stmt.nika` (8 minutes). After that, getting a true "before" for the page counts. My context was compacted once, so this comes from my notes, not a turn count.
2. **Looked up:** how to count pages reliably, how to build a true "before", and that the emitter's state sits in `emit_state.nika`.
3. **Checks:** page counts, callgrind, Miri, `lower-std` fixpoint, clippy, fmt, pre-push, and the touched test filters in both settings. Wasted: `taskblock.sh 20000` (it can't see the crate), `nikaia-std --lib block` (0 tests), and `turn`/`tree` run before re-blessing the `.sharing` record.
4. **One change:** have the brief give a ready page-count and before/after script, in place of `taskblock.sh`.
5. **Issue lacked:**
   - `wrong I8`: `taskblock.sh` counts its own mirrors and does not link `task-block`, so that part of *Done when* checks nothing.
   - `broke I11`: `emit_state.nika` is missing from the files.
   - `knowledge: Core | An old compiler binary still links the working tree's nikaia-std, so a true "before" needs HEAD's crates exported with git archive.`
6. **Traps:**
   - `Fact: Core | A page count needs transparent huge pages off and posix_spawn instead of fork, or large folios and fork's own faults distort it.`
   - `Fact: Core | A cargo run in crates/unsafe/task-block rewrites its own Cargo.lock when the winnow-grammar pin in the manifest has moved, so check git status afterwards.`
7. **Next builder (new section, Task block and turns):**
   - `Fact: Task block and turns | Key files: crates/unsafe/task-block/src/lib.rs (region, region_reset, Lives), check_core_regions_of in check_core_stmt.nika, emit_stmt_takes_regions and emit_stmt_region_resets in emit_stmt.nika.`
   - `Fact: Task block and turns | Measure: nikaia build --release --cpu=x86-64-v3, then count page faults with huge pages off; #4638's program touches 4,209 pages (2026-12-23, 2db5d393).`
   - `Fact: Task block and turns | A one-tree turn, make(18) over 4 turns, costs 124,122,575 callgrind instructions, 124,112,234 before (2026-12-23, #4638's run).`
   - `Fact: Task block and turns | The regions have no test in the crate's own suite, only tests/compiler programs; the Miri test of them in #4638's run was a throwaway (2026-12-23).`
