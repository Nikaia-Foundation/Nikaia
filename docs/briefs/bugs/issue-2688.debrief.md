1. **Most time:** waiting on the build cycle, not searching. The first `lower-std` with `$NIKAIA_OLD` took about 6 minutes, then the build plus the second `lower-std`, then clippy and pre-push. I found the cause in about 12 turns.
2. **Looked up:** how a `std` method's owned text is judged (`text_by_every_method`), its `std.contracts` entries, and where `Text: Viewed` lives (`crates/unsafe/task-block/src/text.rs`). The brief could have pointed to `made_here` in `buffers.nika` rather than `decide`/`plan_of`.
3. **Checks run:** the probes on the old and new binary, the new test both before and after the fix, the `kept`/`buffer`/`trim` filters (132 programs), clippy and pre-push. None was wasted; clippy over all targets after a change to one lowered file was the costliest for the least it could catch.
4. **Change that would save the most:** builder.md could say that the first `lower-std` after a change to `buffers.nika` takes about 6 minutes, not "seconds", so it should start in the background right away.
5. **What the issue lacked:**
   - `wrong I5`: the expected `(sat)` is false; the program prints `(sat`.
   - `wrong I7`: `decide`/`plan_of` were suspected, but the cause was `made_here` → `text_by_every_method`.
   - `rules-gap`: the issue named only `replace`; a probe matrix of the other `std` methods that make text (`to_uppercase`, `repeat`, `join`) would have shown the scope, and `join` stays open.
6. **Traps:**
   - Fact: Lowering and lower-std | `buffers.nika` `text_by_every_method` judges every method of that name in the package's and `std`'s ledgers together, so a name `std` also uses for a non-text result (`join` on `fs::Path`, `TaskHandle`) is never kept as a buffer of the frame.
   - Fact: Probes | Work out an issue's expected output yourself rather than copying it from the Found: #2688's `(sat)` came from a form without `replace`.
7. **Work area:**
   - Fact: Lowering and lower-std | After an edit to `buffers.nika`, the first `$NIKAIA_OLD lower-std` took 5m51s real (2026-11-29, HEAD 5351fd19d), not seconds.
   - Fact: none for a topic section.
