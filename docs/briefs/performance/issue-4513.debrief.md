1. **Most time:** the one `game.nika -- k-nucleotide` run (73 s) and its output, which is mostly NK1308 warnings about `game.nika` itself. The rest was small.
2. **Looked up:**
   - Whether integers have `.min` (one probe).
   - Where `game.nika` leaves its callgrind file (`target/game-bench/out/bin-k-nucleotide-safe.x86-64-v3.callgrind.out`).
   - That the README holds no figures, which took `git log` back to e709478e8.
   - Whether a capacity test already existed. An `i64`-keyed one did (`a_map_built_in_the_block_grows_there`), but none with a `u64` key.
3. **Checks run:** `check`, the game bench, `callgrind_annotate` on its output, the new test with `--both-settings`, a negative run of the test without the capacity, pre-push and the commit dry run. None was wasted. The `syntax.nika -- min` lookup was: it returned `std::thread`.
4. **One change:** the brief should say where `game.nika` writes the callgrind output, so a builder can grep a function's cost straight after the run.
5. **What the issue lacked:**
   - `wrong I3`: *Done when* asks for "the k-nucleotide row of README shows the new figure", but the README has kept no figures since they moved to the performance page. I did not check that I3 is the right rule number. The report says `wrong I3`, so the supervisor should match it against `docs/issues.md`.
   - The rest was complete: the spec line, the runtime function, the test condition and what was ruled out were all there and true.
6. Fact: Measuring | `game.nika -- PROBLEM` leaves the Nikaia program's profile in `target/game-bench/out/bin-PROBLEM-safe.x86-64-v3.callgrind.out`, so one function's cost is `callgrind_annotate --inclusive=yes FILE | grep NAME`, with no second valgrind run.
   Fact: Core | `benches/game/README.md` holds no instruction figures (they are on the performance page since e709478e8), so an issue asking for a README figure asks for the wrong place.
7. Fact: Measuring | k-nucleotide, `nikaia run benches/game/game.nika -- k-nucleotide` (73 s wall), 2026-12-21, commit 0a64d887: Nikaia 271.5 instructions a letter (339.4M total, `count` 318.9M), Rust #3 293.3, ratio 0.93; no `reserve_rehash` left. The counting loop in `count` is now about 94 % of the run.
