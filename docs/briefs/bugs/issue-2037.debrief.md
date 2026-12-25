1. **Most cost:** reproducing the issue. The issue's probe, `java_binding.nika`, ran about 5 minutes per run and then skipped, because this host has javac 21 and the script needs 22. I also first set `NIKAIA_WRAPPER_TRACE=1`, but the variable takes a file path: no trace came out, and a stray file named `1` was written into the repository root. The `lower-std` and build cycle took about 10 minutes and was needed.
2. **Looked up:** the existing store test (`rustc_runs_once_on_the_same_rust`, a model for the new one); how the trace is written (`project_settings_trace`, which appends to the path the variable names); ADR-021 D14's text from 2026-11-18. The brief could have named all three.
3. **Checks:**
   - Useful: the new test on `$NIKAIA_OLD` (fails as expected); one cycle plus a fixpoint check; the three store tests; the new test under `--both-settings`; the c-library build twice; pre-push.
   - Wasted: both `java_binding` runs. Also my first `twice.sh`, which used the wrong trace setting.
4. **One change:** an issue whose probe is a script should say what that script needs on the host (javac ≥ 22) and give a fallback command that does not need it, e.g. `nikaia build` of `examples/c-library` twice with `NIKAIA_WRAPPER_TRACE=<file>`.
5. **What the issue lacked:**
   - broke I5: the probe depends on a host tool (javac 22) and the issue gives no command that runs without it.
   - knowledge: Core | `NIKAIA_WRAPPER_TRACE` is the path of a file the wrapper appends `<crate> <verdict>` lines to, not an on/off flag.
6. **Traps for the next builder:**
   - Fact: Core | `NIKAIA_WRAPPER_TRACE=1` writes a trace file named `1` into the current directory; give it a scratchpad path.
   - Fact: Scripts | `scripts/java_binding.nika` prints `skipped:` and passes on a host with javac below 22, so it proves nothing about a build there.
7. **Next builder in this area (CI and caches):**
   - Fact: CI and caches | The rustc store (ADR-021 D14) lives in `project_drive.nika`: `project_drive_rustc_store`, `_outputs`, `_linked`, `_through`, `_record`; its tests are `rustc_runs_once_on_the_same_rust`, `rustc_store_reads_only_below_the_generated_sources` and `rustc_store_records_a_c_library`.
   - Fact: CI and caches | A store hit is checked with two `nikaia build`s of the same project, a different compiler faked between them by rewriting the last line of `target/nikaia/gen/switches` and deleting `cargo-fresh`, then `grep ' rustc '` in the trace file; the second build of a c-library traced `rustc reused` (2026-11-21, commit 789592d7).
