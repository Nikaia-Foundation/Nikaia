1. **Most time:** the build cycle (two `lower-std` runs and a build, about 15 minutes) and the measurements (binary-trees, the whole game suite and `regions.sh`, about 30 minutes, run side by side). Before the summary, most turns went into designing the D17 walk's new encodings (`*f`, `~key`) in `check_core_stmt.nika`.
2. **Looked up:** where lent arguments are emitted (`emit_core_args.nika`, the lend branch at about line 1350), and that the opening of `held`/`how` and its closing are about 90 lines apart. I also had to find where the last game counts live (`benches/game/README.md`, the table at line 98) and the json program's path (`benches/game/json/tree/src/main.nika`). The brief could have named all of these.
3. **Checks:**
   - Ran: build cycle plus fixpoint, `nikaia fmt`, `cargo fmt`, clippy, `pre-push`, five test filters, the new test on the old binary, binary-trees, the game suite and `regions.sh`.
   - Wasted: my grep of `nikaia lower` stdout over the game programs. It read nothing and left 24 files in `benches/game`. A second wasted check was the extra "box" reruns of an unrelated, unreliable test.
4. **One change:** builder.md should say how to check whether a change touches a benchmark: grep `target/game-bench/*/target/nikaia/gen/*/*.rs` after one `game.nika` run. It should also say that `nikaia lower` writes `FILE.rs` beside its source. Knowing both would have saved the wasted grep and the cleanup.
5. **What the issue lacked:**
   - `broke I5`: "game suite vs last daily count" gave no place to read that count and no date. The README table is from 2026-12-08, `b78aa57ed`.
   - `knowledge: Lowering | a call result lent as an argument becomes a temporary that lives to the end of the statement, so &*ManuallyDrop::new(f(..)) skips its drop and still lends it`.
6. **Traps:**
   - `Fact: Core | nikaia lower FILE writes FILE.rs, nikaia.contracts and nikaia.derived beside the source and prints nothing to stdout; lower a copy under target/<scratch>/.`
   - `Fact: Core | a_coalesce_over_a_boxed_part_handed_on_takes_it failed once with "the settings disagree" under load and passed on three reruns (2026-12-10, 3a5b34256).`
7. **Facts for the next builder (performance):**
   - `Fact: Performance | binary-trees 16 is 76.0 instructions/node and 0.447 mispredicted, Rust #5 43.3 (1.76×); callgrind, 2026-12-10, 3a5b34256; measured with NIKAIA=$PWD/target/fast/nikaia target/fast/nikaia run benches/game/game.nika -- binary-trees.`
   - `Fact: Performance | game suite on 2026-12-10, 3a5b34256: json-deep 187.6 and json-large 83.0 instructions, against 184.4 and 82.2 on b78aa57ed (2026-12-08); the cause is not traced, and json's generated Rust has no turn.`
   - `Fact: Performance | benches/taskblock/regions.sh run on 2026-12-10 matches the Option F table (tree regions 56.2/node); the turn's no-drop fact is unwalked_in_turn, set in check_core_place_returned and read in emit_core_args.nika.`
