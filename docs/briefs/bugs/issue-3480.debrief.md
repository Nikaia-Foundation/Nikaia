1. **What cost the most turns:** my neighbour probes. Four turns went to a single-task `catch` and a second `std` error type, and each stopped on an unrelated refusal (NK2110, NK2605, NK1117, NK1102). None of them told me anything. Reading `Carried`, `crossed` and the emitted `reopened::<IoError>` in `p.rs` found the cause in about five turns.
2. **What I looked up that the brief could have given me:** that a task's error crosses the pool as `Carried` (`crates/nikaia-std/src/tasks.rs`). I also had to find that only the program's own error types are registered to cross as themselves, by `crossing_registrations` in `emit_entry.nika`. That fact alone would have pointed me at the cause straight away.
3. **Checks run:**
   - Useful: the issue's probe, `nikaia lower` to read the catch arm, `cargo check -p nikaia-std`, the new test under `--both-settings`, the fails-before run with HEAD's `tasks.rs`, 34 neighbour tests, clippy on `nikaia-std` and `pre-push`.
   - Wasted: the p2 and p3 probes, and `cargo test --lib tasks::`, which matched 0 tests.
   - Not run: a probe for the other four `std` types I registered. For those I only know they are `Send` and compile.
4. **One change that would have saved the most:** builder.md could say that a fix inside the `crates/nikaia-std` runtime needs no compiler build. Programs build against the workspace `std`, so the probe shows the fix at once. I relied on that fact from the Core, and putting it next to the cycle would stop builders planning a full cycle for such a fix.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the emitter's group-catch arm. The real cause was the error losing its type when it crossed the pool thread.
   - `knowledge: Core | only the program's own error types are registered to cross threads as themselves; std error types used to cross as their message alone, so a typed catch at a join could not find them (STD_CROSSING since 0d7f25ee).`
   - The known-defect test named in the comment helped; it was ready to move into `tests/`.
6. Traps the next builder will meet:
   - `Fact: Probes | a task whose binding is awaited in the very next statement draws NK2110, and its catch then needs a statement in between, so probe a task's catch inside an async { … } group instead.`
   - `Fact: Tests and the gate | a known-defect test that a fix turns green is moved with git mv into tests/compiler/tests/, and commit.nika takes all four paths under Files:.`
7. Work area (async errors):
   - `Fact: Async errors | a task's error crosses the pool as Carried, built by from_box and crossed() in crates/nikaia-std/src/tasks.rs, and a typed catch finds it only if its type is in STD_CROSSING or registered by main (emit_entry.nika crossing_registrations); 2026-12-15, 0d7f25ee.`
   - `Fact: Async errors | error::reopened and error::opened in crates/nikaia-std/src/error.rs panic with "the emitter asked holds first" whenever the box lacks the type, so that panic means the error lost its type on the way, not that a holds call is missing; 2026-12-15, 0d7f25ee.`
