1. **Most turns:** finding out why the fix's first version still failed the test. My fact keyed on `Ty::Named`, but a user `Iterator`'s loop is checked as `Ty::Seq { fails }`. That cost a whole `lower-std` → build → `lower-std` cycle (about 10 minutes). The second biggest cost was `ReadFailed` living in `net`, which only exists with `async-io`. std without that feature broke until I moved it to `io`.
2. **Looked up:**
   - how `error::holds` finds a sum (`member_of` → `sum_probes`, which `main` fills through `error::sum::<T>()`);
   - where the loop catch is emitted (`emit_stmt.nika`, about line 2993, box or own sum);
   - `check_core_stmt_declared_walk`;
   - ADR-external-waits-v1 D4 and ADR-loop-failure-v2 D8;
   - probe syntax (`100.millis()`; `time::ms` does not exist).
3. **Checks:**
   - Run: the new test (`--both-settings`), the stdin walk test, the `loop_catch` / `within` / `timed_out` filters, clippy (all targets, and nikaia-std with `--no-default-features`), `cargo fmt`, `pre-push`, and the new test on the unfixed compiler (it failed with NK1343).
   - Wasted: the cycle built on the `Named`-only fact, and `cargo test -p nikaia-std --lib -- error:: io:: net::`, which matched 0 tests.
4. **Change that would save most:** builder-facts should say that a user `Iterator`'s loop reaches the checker as `Ty::Seq` (not `Named`), and that `net` exists only with `async-io` while `src/runtime` is always compiled.
5. **What the issue lacked:**
   - `wrong I7`: it put the fault in `error::holds`. The actual gap was that the emitter never opened the step's sum as the box for a user iterator's loop. `holds` only had to see std's own runtime sum.
   - `broke I7`: it did not say that `ReadFailed` sits in feature-gated `net`, which blocks moving the timed read into always-built `runtime`.
   - `knowledge: Lowering | A std .nika sum (__NikaiaThrows_…) is not registered by any main, so error::sum_probes must list it itself.`
6. Facts:
   - `Fact: Core | A user Iterator's for loop is checked as Ty::Seq { fails } (check_core_stmt_declared_walk), not Ty::Named, so a loop fact keyed on Named misses it.`
   - `Fact: Lowering | Rust code in crates/nikaia-std/src/runtime is always compiled, but net.rs only with async-io, so a runtime .nika may not name nikaia_std::net::*; check with cargo check -p nikaia-std --no-default-features.`
   - `Fact: Core | User code cannot declare resumes on an impl Iterator, so a test of a loop catch over a user iterator can only check arms that end the loop.` (Taken from my report's Deviation line; I did not run that probe again before writing this.)
7. `Fact: none`
