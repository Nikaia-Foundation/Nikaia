1. **What cost the most time:** the self-check, `nikaia check crates/nikaia-std/src/compiler/project_drive.nika`. Each run took 4–5 minutes and I ran it three times. The cycle (`lower-std`, build, fixpoint) took about 15 minutes more. Turns went to proving the issue's premises wrong: that `CARGO_TARGET_DIR` reaches rustc, and that dep-info paths lie under `NIKAIA_GEN_DIR`.
2. **What I looked up that the brief could have handed me:** D11–D17 of ADR-raw-sinks-1. Also that the target dir reaches Cargo as `--target-dir` (`orchestrator/src/project.rs:474`). Also that `Layout::resolve` walks upward looking for `nikaia.toml`, and that `rustc_runs_once_on_the_same_rust` is the store's existing test.
3. **Checks run, and which were wasted:**
   - Run: the item-1 probe and two negative probes; the wrapper-env experiment with Cargo; the test on the old binary (fails-before); one cycle and the fixpoint build; two tests; pre-push; the self-check three times.
   - Wasted: the second self-check, which died on a `??` type error I could have caught with a probe. The third one only repeated what the second had already shown.
4. **The one change that would have saved the most:** a builder.md note on how slow the self-check is. Put new code in a scratch probe first, and run the slow self-check once, at the end.
5. **What the issue lacked:**
   - `wrong I7`: item 2 assumes every dep-info and record path lies below `NIKAIA_GEN_DIR`. The outer #1750 record lists `std`'s sources and the program's `.nika` sources.
   - `wrong I7`: item 3 assumes the wrapper sees `CARGO_TARGET_DIR`. Cargo never passes it, and the default build uses `--target-dir`.
   - `rules-gap`: item 4 places a `nikaia.toml` where project discovery (`Layout::resolve`) picks it up. No rule asks an issue to check what a new manifest's place does to discovery.
   - `knowledge: Core | The compiler's own emitter writes no include!, so a program crate's rustc dep-info names only generated files; to test a store input outside them, plant a line in an entry's kept/inputs.`
6. **Traps the next builder will meet:**
   - `Fact: Core | nikaia check of one crates/nikaia-std/src/compiler/*.nika file checks the whole compiler module set and takes 4-5 minutes, so try forms in a scratch probe first and self-check once.`
   - `Fact: Core | Cargo sets no CARGO_TARGET_DIR for rustc or a RUSTC_WRAPPER, and nikaia's default build passes --target-dir, so a wrapper cannot learn the target dir from the environment.`
   - `Fact: Core | A nikaia.toml anywhere above a file makes it a project member (Layout::resolve walks up), so never add one under crates/.`
