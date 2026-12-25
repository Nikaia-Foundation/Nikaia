1. **Most cost:** the build cycles (lower-std, build, fixpoint) and then the measurement. My first callgrind run, a whole `nikaia check` with the old and new binaries, told me nothing, and the driver interrupted the run while it was going.
2. **Looked up:**
   - How `Expr::LitInterpolated` and its parts are shaped, and how the checker's holes are excluded (`escaped_holes`, `hole_wraps`, `path_holes`).
   - That `method_callees` tells a `str::contains` apart from a set's `contains`.
   - Where `nikaia run` puts the program it builds (`~/.cache/nikaia/run/main-*/target/nikaia/fast/main`).
   - Where emitter lints are allowed (lib.rs, the compiler module's `#[allow]` list).
3. **Checks run:**
   - The fixpoint build, the 6 new tests with `--both-settings`, `cargo fmt`, clippy (red once, on `match_single_binding`), pre-push, and the commit dry run.
   - The micro-benchmark under memcheck and callgrind (350,045 → 43 allocations).
   - Wasted: the whole-file callgrind (`bounding_in_elements` is inlined, and `$S/old` predated HEAD).
4. **One change:** a *Measure* rule in builder.md: "Count one function by copying it into a small `nikaia run` program and running it under valgrind; a whole `check` mixes in everything else and inlines the function."
5. **What the issue lacked:**
   - `rules-gap`: the issue names "count `bounding_in_elements`" but no method. That function is inlined, so it has no callgrind symbol.
   - `knowledge: Lowering | A lowering that binds a temporary must use a one-arm match (a let drops the temporary), which clippy calls match_single_binding; it is allowed in the compiler module's #[allow] list in crates/nikaia-std/src/lib.rs.`
6. **Traps:**
   - `Fact: Core | The binary nikaia run builds for one file is at ~/.cache/nikaia/run/<name>-<hash>/target/nikaia/fast/<name>, and the old and new compiler share it, so copy it after each build.`
   - `Fact: Core | $S/old/nikaia, copied at the start of a run, may predate HEAD; whole-program figures against it are not before/after figures.`
