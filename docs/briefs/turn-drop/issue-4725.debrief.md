1. **Cost:** getting three tests of my own right (two miscounted segments, one budget too small), and the mutation runs: one replacement hit `give_chunks` instead of `Drop for Block`, so item 9 first looked unguarded. The longest waits were the check script (run twice) and root clippy (about 2 min).
2. **Looked up:** how the budget counts (the turn space counts on top of the segments), chunk sizes, the spares, and how the pool gets its memory under Miri. All of it was in the crate's source.
3. **Checks:** native tests, the crate's check script, 22 mutations, a print in each of the 19 functions, one mutation under Miri, root clippy, fmt, pre-push. Wasted: the first check script run, because I edited `lib.rs` while it ran, and a second root clippy, because my `tail` had cut off the first one's result.
4. **One change:** `builder.md` could say that where *Done when* asks for mutations, they run from one script on a scratch copy, before the long check, and the script prints the diff of each.
5. **Issue lacked:**
   - `wrong I7 (built)`: item 9 says Miri reports what a dropped block leaves over as a leak; it reported only the lost runs, not a lost one-segment chunk.
   - `knowledge: Core | A turn's space (16 KiB) counts against a task-block budget on top of the segments, so a budget of N segments does not hold N segments once a turn is open.`
6. **Traps:**
   - `Fact: Core | Do not edit a crate while scripts/check-unsafe-crates.sh runs on it: its later steps compile the new text, so the run proves neither version.`
   - `Fact: Core | A mutation made by text replacement is checked by its diff first: a repeated line such as give_chunk(start, segments) is easily hit in the wrong function, and a surviving mutation then misleads.`
7. **Next builder (new topic, Unsafe crates and Miri):**
   - `Fact: Unsafe crates and Miri | task-block: code and tests are in crates/unsafe/task-block/src/lib.rs; measure with sh scripts/check-unsafe-crates.sh crates/unsafe/task-block.`
   - `Fact: Unsafe crates and Miri | task-block's 47 tests take about 41 s of Miri test time per aliasing model (2026-12-23, 684da76a); 30 tests took 34 s under Stacked Borrows before (2026-12-23, 2db5d3937c).`
   - `Fact: Unsafe crates and Miri | Miri does not report a lost one-segment chunk of task-block, since the static pool still reaches it; compare SPARE on a fresh thread instead (2026-12-23, mutation run on the text of 684da76a).`
