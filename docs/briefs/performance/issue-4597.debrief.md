1. **Cost:** about seven build cycles of 5-10 minutes. Four went on the checker defect (`xs[i].field ?? other`, NK1343) that my own code hit: first version, too broad for jumps, too broad for whole elements, one redundant `ref`. The link change took the rest, one of them for replacing `process::run` with a host primitive.
2. **Looked up:** the wrapper's flow in `project_drive.nika`, ADR-raw-sinks-1 D17/D18, ADR-279 D12, and the emitter's silent `.clone()` before a jumping `??`.
3. **Checks:** probes on old and new binaries, filtered `tests/compiler` runs, `it` (18 passed), clippy, pre-push, `lower-std` fixpoint. Wasted: one test round on a stale binary after a failed build, and a non-PIC archive probe that showed nothing. `it` ran before the last edit of the wrapper and was not repeated.
4. **One change:** builder.md should say to run `scripts/warnings.nika` and clippy right after the first green build, not before the commit; both reds came late and cost a cycle each.
5. **Issue lacked:**
   - `knowledge: Scripts | The rustc wrapper may not start rustc with process::run (NK1308, ADR-raw-sinks-1 D17, D18); it goes through a ProjectDriveWrapperHost method.`
   - Otherwise `complete`.
6. **Traps:**
   - `Fact: Lowering and lower-std | The emitter clones xs[i].field before a ?? whose fallback jumps, fails or pauses, so a checker refusal of that place must leave those fallbacks out.`
   - `Fact: Core | After a failed build target/fast/nikaia is still the old binary, so read the cycle's build output before running probes or tests.`
   - `Fact: Lowering and lower-std | A checker rule that refuses a new shape needs its neighbours (a jump, a call, a whole element, a lent root) run on $NIKAIA_OLD first, since some build today.`
7. **Static link area:**
   - `Fact: Static link | Key files: libraries.nika (archives, linker text, NK1266), project_drive.nika (project_drive_drive_to, project_drive_rustc_linking), project.rs (run_held).`
   - `Fact: Static link | Check with nikaia test --filter a_library and --filter libraries_flags in tests/compiler: 13 and 1 passed, 2026-12-22, b33a88c3.`
   - `Fact: Static link | A whole nikaia build through GNU ld is untested; only its message text is pinned, in libraries_flags (2026-12-22, b33a88c3).`
