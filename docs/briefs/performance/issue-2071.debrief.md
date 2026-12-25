1. **Most time:** the bench. My first `game.nika -- json` run printed nothing because I didn't set `NIKAIA`. The second failed on the v3 callgrind (valgrind brk overflow, a log from another run). I then had to build my own before-binary and run callgrind by hand.
2. **Looked up:** how `game.nika` builds and feeds the json bench (project layout, stdin, `runtime.toml`). Also that json is lowered into `lowered/json/` and needs a `lower-std` cycle. The brief could have named both.
3. **Checks run:** json package tests, callgrind before/after, build plus the `lower-std` fixpoint, pre-push. Wasted: both `game.nika` runs.
4. **One change:** for a perf issue on a bench, give the one-binary callgrind command (bench binary, input path, env) rather than the whole `game.nika` run.
5. **Issue:**
   - `broke I5`: it gives an estimate ("about 1.27x") and no property to check, such as "no `text::format` on a successful read".
   - `rules-gap`: a package's perf issue doesn't say that a behaviour-preserving change can't have a fails-before test, so its *Done when* (a test that failed before) can't hold as written.
   - `knowledge: Lowering and lower-std | packages/json is lowered into std (lowered/json/), so editing it needs lower-std, a build and its fixpoint like a tools file.`
6. Traps for the next builder:
   - `Fact: Measuring | game.nika's callgrind of json-large can fail on valgrind's brk segment overflow; callgrind target/game-bench/bin/json-large.x86-64.off < target/game-bench/out/json-large.input with NIKAIA_RUNTIME_CONFIG=target/game-bench/json-large/runtime.toml directly.`
   - `Fact: Measuring | A before-binary for a package change is a copy of target/game-bench/<game>/ whose nikaia.toml points the dependency at a scratch copy of the old package, built with the same RUSTFLAGS and --cpu.`
