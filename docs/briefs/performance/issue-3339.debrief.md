1. **Most cost:** building a Nikaia program against a different winnow-grammar rev. `NIKAIA_SYSROOT` and a project `.cargo/config.toml` `[patch]` both did nothing, and I lost several build cycles before finding why. The compiler bakes the rev in (`NIKAIA_RUNTIME_WINNOW_GRAMMAR`), and cargo runs from the cache's `tools` directory. After that, I chased a fixed +1–4k Ir. It turned out to be glibc reading `/proc/self/maps` at startup, plus `callgrind_annotate` showing `???` names for one binary.
2. **Lookups the brief could have handed me:**
   - how a member build pins winnow-grammar (project.rs:5480);
   - where cargo's working directory is (`cache.rs` `where_tools_start`);
   - that winnow-grammar main (3a1f20e) does not build with the current compiler (NK1343);
   - how to build the bench inputs (bench.nika has no CLI to write them).
3. **Checks:**
   - Useful: callgrind on the events/load × off/on × 5 inputs, winnow-grammar's own tests, fmt and clippy.
   - Wasted: the sys-b build against main, the project-dir `[patch]` builds, the plain `cargo build` in `target/nikaia/build`, and the `#[inline(never)]` rebuild.
4. **One change:** the brief for a change in an external crate should give the recipe to measure an unmerged rev. That is a `CARGO_HOME` with a `config.toml` `[patch]` that links in `~/.cargo/registry` and `~/.cargo/git`.
5. **What the issue lacked:**
   - `broke I5`: no measure command and no reference figures (bench command, inputs, settings).
   - `wrong I7`: it says the sink is "grown afresh per document". It is grown per parse; the bench parses once per file.
   - `rules-gap`: "No case may get slower" gives no threshold. Startup noise (about 2.4k Ir, glibc reading `/proc/self/maps`) is larger than the change's own cost (about 30 Ir).
   - `knowledge: Core | the winnow-grammar rev of a member build is baked into the compiler at build time, so NIKAIA_SYSROOT cannot change it`.
6. Facts:
   - Fact: Core | cargo for a Nikaia build runs in `$XDG_CACHE_HOME/nikaia/tools`, so a project `.cargo/config.toml` is ignored; a `[patch]` goes in `$CARGO_HOME/config.toml` (writing under `.cargo/` needs a permission prompt).
   - Fact: Core | callgrind counts of two binaries differ by about 2.4k Ir in glibc's per-process `/proc/self/maps` read (`pthread_getattr_np`); subtract its inclusive cost before comparing.
   - Fact: Core | `callgrind_annotate` can show `???` for a binary's own functions; copying the binary to a new path and running again gives the names back.
7. Topic facts:
   - Fact: yaml bench | measure: build `benches/yaml/{events,load}` with opt-level 3, lto, codegen-units 1, `RUSTFLAGS=-C overflow-checks=on|off`; run callgrind from the repo root, because the suite case paths are relative.
   - Fact: yaml bench | events, suite of 308 files, without the maps read, 2026-12-07: 8fdaf9c gives 6,347,860 Ir off and 7,411,314 on; winnow-grammar 8ea6cc9 gives 6,186,210 off and 7,244,169 on.
   - Fact: yaml bench | load does not grow its sink across parses: with the kept room (8ea6cc9 vs 8fdaf9c, 2026-12-07), its suite figure stays at 7.11M Ir checks off.
