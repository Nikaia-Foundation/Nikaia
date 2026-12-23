1. **Most cost:** getting a "before" build on an older winnow-grammar version. The `NIKAIA_SYSROOT` copy with an edited `Cargo.toml` failed with NK1343 (two winnow-grammar versions). The project's `.cargo/config.toml` `[patch]` was silently ignored and gave an identical count. Only a `CARGO_HOME` of my own worked. That was about 6 turns and 3 builds.
2. **Looked up:** the bench build settings in `benches/brc/brc.nika` (the `nikaia.toml`, `one-thread.toml`, the input path `target/brc-bench/`). I also looked up where #83 lives (`dec_word` in `winnow-grammar-macros/src/codegen/fixed.rs`) and that 97dad3c isolates #83. The brief could have handed me all three.
3. **Checks:** fast build, the test with `--bless` and with `--both-settings`, `fmt --check`, pre-push, and three callgrind counts. Wasted: the failed sysroot build and the unpatched "before" count, which repeated the "after" figure.
4. **One change:** the issue's last comment should have named the measure recipe (CARGO_HOME `[patch]` for an older rev) and the baseline the threshold is judged against.
5. **What the issue lacked:**
   - `rules-gap`: *Done when* sets "at least 5 Ir fewer" without a baseline. #83 alone is 4.98 Ir; the whole pin move is 9.53 Ir.
   - `wrong I7`: item 2 placed the change in a Nikaia lowering. The comments of 2026-12-11 and 2026-12-13 had already corrected this, but the *To build* list was never rewritten.
   - `knowledge: Measuring | a project build of an older winnow-grammar rev needs CARGO_HOME=<dir with registry/git symlinks and a config.toml [patch]>`.
6. **Traps for the next builder:**
   - Fact: Measuring | `nikaia build` runs cargo from the tools cache dir, so a project's `.cargo/config.toml` is never read; only `$CARGO_HOME/config.toml` applies.
   - Fact: Measuring | the program manifest takes the winnow-grammar rev from the compiler, so `NIKAIA_SYSROOT` with an edited `Cargo.toml` mixes two versions and fails with NK1343.
7. **For the next builder in this area:**
   - Fact: Measuring | `examples/1brc.nika`, 1M rows, cu1, one thread, bench toml, callgrind `--branch-sim=yes` (2026-12-20, HEAD fb04b9cb8): pin 9562bd0 151,523,338 Ir / 1,018,864 mispredicts; 97dad3c 146,974,941 / 1,019,668; da60154 141,994,343 / 782,045.
   - Fact: Measuring | the 1M-row input is `target/brc-bench/measurements-1000000.txt`; the build settings are `nikaia_toml()` in `benches/brc/brc.nika`.
